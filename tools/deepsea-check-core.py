#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
"""Compare registry reports and offline behavior with an unmodified build of the same platform."""
import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

REPORTS = (
    "protocols", "dissectors", "dissector-tables", "heuristic-decodes", "decodes",
    "plugins", "column-formats", "fieldcount", "defaultprefs", "fields", "ftypes",
)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for field in ("bin", "captures", "output"):
        parser.add_argument("--" + field, required=True, type=Path)
    parser.add_argument("--reference", type=Path)
    args = parser.parse_args()
    root = args.output.resolve()
    if root.exists() and any(root.iterdir()):
        parser.error("Use a fresh directory for each run.")
    root.mkdir(parents=True, exist_ok=True)
    scratch = Path(tempfile.mkdtemp(prefix="deepsea-core-"))
    profile = scratch / "profile"
    profile.mkdir()
    env = dict(os.environ, WIRESHARK_CONFIG_DIR=str(profile), WIRESHARK_RUN_FROM_BUILD_DIRECTORY="1",
               QT_QPA_PLATFORM="offscreen", LC_ALL="C.UTF-8", TZ="UTC")
    print("Isolated files:", scratch, flush=True)
    results = {}
    reference = None
    if args.reference:
        reference = json.loads((args.reference / "manifest.json").read_bytes())

    def record(name, data, command, code=0, valid=True, archive=False):
        if archive:
            (root / (name + ".txt.gz")).write_bytes(gzip.compress(data, compresslevel=4, mtime=0))
        row = {"command": command, "exit": code, "lines": data.count(b"\n"),
               "size": len(data), "sha256": digest(data), "valid": valid}
        if reference is not None:
            row["matches"] = row == reference.get(name)
        results[name] = row
        print(name, row["lines"], "OK" if valid and row.get("matches", True) else "FAIL", flush=True)

    def run(name, executable, params, *, expected=(0,), stderr=False, archive=False, contains=b""):
        exe = args.bin.resolve() / (executable + (".exe" if os.name == "nt" else ""))
        resolved = [str(args.captures.resolve() / v[1:]) if v.startswith("@") else v for v in params]
        proc = subprocess.run([str(exe), *resolved], capture_output=True, cwd=scratch, env=env,
                              stdin=subprocess.DEVNULL, timeout=150, check=False)
        data = proc.stderr if stderr else proc.stdout
        if name == "plugins":
            # Retain plugin name, version, type and relative location. The two
            # builds must reside in different directories.
            data = data.replace(str(args.bin.resolve()).encode(), b"<run>")
            data = data.replace(args.bin.resolve().as_posix().encode(), b"<run>")
        valid = proc.returncode in expected and contains in data
        if not valid:
            print(proc.stderr[:500].decode(errors="replace"), flush=True)
        record(name, data, [executable, *params], proc.returncode, valid, archive)

    for name in REPORTS:
        run(name, "tshark", ["-G", name], archive=True)
    run("statistics", "tshark", ["-z", "help"], stderr=True, archive=True, contains=b"io,phs")
    run("output-formats", "tshark", ["-F"], expected=(1, 2), stderr=True,
        archive=True, contains=b"pcapng")
    run("encapsulations", "editcap", ["-T"], expected=(1, 2), stderr=True,
        archive=True, contains=b"ether")
    for name, file, params, sample in [
        ("dns-rows", "dns_port.pcap", [], b"DNS"),
        ("dns-filter", "dns_port.pcap", ["-Y", "dns.flags.response == 1", "-T", "fields",
                                        "-e", "frame.number", "-e", "dns.qry.name"], b"pool.ntp.org"),
        ("protocol-hierarchy", "dns_port.pcap", ["-q", "-z", "io,phs"], b"dns"),
        ("conversations", "tls13-rfc8446.pcap", ["-q", "-z", "conv,tcp"], b"10.9.0.1"),
        ("endpoints", "tls13-rfc8446.pcap", ["-q", "-z", "endpoints,ip"], b"10.9.0.2"),
        ("follow-tcp", "tls13-rfc8446.pcap", ["-q", "-z", "follow,tcp,ascii,0"], b"Follow: tcp"),
        ("follow-udp", "dns_port.pcap", ["-q", "-z", "follow,udp,ascii,0"], b"Follow: udp"),
        ("io-statistics", "http-ooo.pcap", ["-q", "-z", "io,stat,0"], b"Frames"),
        ("expert-info", "http-ooo.pcap", ["-q", "-z", "expert"], b"TCP"),
        ("sip-and-rtp", "sip-rtp.pcapng", ["-q", "-z", "sip,stat", "-z", "rtp,streams"], b"RTP Streams"),
        ("bluetooth", "bt_attr.pcapng", ["-T", "fields", "-e", "frame.protocols"], b"bt"),
        ("http-reassembly", "http-ooo.pcap", ["-Y", "http", "-T", "fields", "-e", "frame.number"], b"\n"),
        ("tls-field", "tls13-rfc8446.pcap", ["-Y", "tls.handshake.type == 1", "-T", "fields",
                                            "-e", "frame.number", "-e", "tls.record.content_type"], b"22"),
        ("display-filter-expert", "http-ooo.pcap",
         ["-Y", '_ws.expert.severity == "Warning" || _ws.expert.severity == "Error"'], b""),
    ]:
        run(name, "tshark", ["-n", "-r", "@" + file, *params], contains=sample)
    for kind, marker in (("json", b'"_source"'), ("pdml", b"<pdml"), ("psml", b"<psml")):
        run("export-" + kind, "tshark", ["-n", "-r", "@dns_port.pcap", "-T", kind], contains=marker)

    # Exercise actual save, read back, conversion and merge, comparing packet
    # bytes/metadata rather than volatile pcapng producer headers.
    run("save-pcapng", "editcap", ["-F", "pcapng", "@dns_port.pcap", "converted.pcapng"])
    run("merge", "mergecap", ["-w", "merged.pcapng", "@dns_port.pcap", "converted.pcapng"])
    for name, count in (("converted", 4), ("merged", 8)):
        run("read-" + name, "tshark", ["-n", "-r", name + ".pcapng", "-T", "fields",
                                        "-e", "frame.time_epoch", "-e", "frame.len", "-e", "frame.protocols"],
            contains=b"dns")
        if results["read-" + name]["lines"] != count:
            results["read-" + name]["valid"] = False
    run("convert-back", "editcap", ["-F", "pcap", "converted.pcapng", "roundtrip.pcap"])
    if (scratch / "roundtrip.pcap").exists():
        raw = (scratch / "roundtrip.pcap").read_bytes()
        record("pcap-bytes", raw, ["compare", "roundtrip.pcap", "@dns_port.pcap"],
               valid=(raw == (args.captures / "dns_port.pcap").read_bytes()))
    (root / "manifest.json").write_text(json.dumps(results, indent=2), encoding="utf-8")
    failed = [name for name, row in results.items() if not row["valid"] or not row.get("matches", True)]
    if reference is not None:
        failed += sorted(set(reference) - set(results))
    if failed:
        raise SystemExit("Review: " + ", ".join(failed))
    print("Passed", len(results))


if __name__ == "__main__":
    main()
