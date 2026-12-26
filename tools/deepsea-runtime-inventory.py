#!/usr/bin/env python3
"""Collect comparison evidence from a built Wireshark/DeepSea in a clean profile."""
import argparse
import hashlib
import json
import os
import subprocess
from pathlib import Path

REPORTS = (
    "protocols", "dissectors", "dissector-tables", "heuristic-decodes",
    "decodes", "plugins", "column-formats", "fieldcount", "defaultprefs",
)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin", required=True, type=Path)
    parser.add_argument("--capture", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    root = args.output.resolve()
    root.mkdir(parents=True, exist_ok=True)
    profile = root / "profile"
    profile.mkdir(exist_ok=True)
    env = dict(os.environ, WIRESHARK_CONFIG_DIR=str(profile), WIRESHARK_RUN_FROM_BUILD_DIRECTORY="1")
    records = []

    def run(name, executable, command, required=True):
        binary = args.bin.resolve() / executable
        if os.name == "nt":
            binary = binary.with_suffix(".exe")
        result = subprocess.run(
            [str(binary), *command], env=env, capture_output=True,
            timeout=120, check=False,
        )
        (root / f"{name}.txt").write_bytes(result.stdout)
        (root / f"{name}.stderr.txt").write_bytes(result.stderr)
        records.append({
            "name": name, "command": [executable, *command],
            "returncode": result.returncode, "required": required,
            "lines": len(result.stdout.splitlines()),
            "sha256": hashlib.sha256(result.stdout).hexdigest(),
        })
        print(name, result.returncode, len(result.stdout.splitlines()), flush=True)

    for executable in ("wireshark", "tshark", "dumpcap"):
        run(f"{executable}-version", executable, ["--version"])
    for report in REPORTS:
        run(report, "tshark", ["-G", report])
    run("statistics-help", "tshark", ["-z", "help"], required=False)
    capture = str(args.capture.resolve())
    run("offline-packets", "tshark", ["-n", "-r", capture])
    run("offline-filter-dns", "tshark", [
        "-n", "-r", capture, "-Y", "dns", "-T", "fields",
        "-e", "frame.number", "-e", "dns.qry.name",
    ])
    run("offline-hierarchy", "tshark", ["-n", "-r", capture, "-q", "-z", "io,phs"])
    manifest = {
        "capture_sha256": hashlib.sha256(args.capture.read_bytes()).hexdigest(),
        "results": records,
    }
    (root / "manifest.json").write_text(
        json.dumps(manifest, indent=2), encoding="utf-8"
    )
    if any(r["required"] and r["returncode"] != 0 for r in records):
        raise SystemExit("Required baseline command failed")


if __name__ == "__main__":
    main()
