#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-2.0-or-later
"""Exercise real Qt builds in fresh profiles and compare the original actions and menus."""
import argparse
from collections import Counter
import gzip
import json
import os
from pathlib import Path
import subprocess
import tempfile

SCENARIOS = {
    "idle": None,
    "workbench": "dns_port.pcap",
    "details": "tls13-rfc8446.pcap",
    "custom": "dns_port.pcap",
    "dialogs": "dns_port.pcap",
}
ADDED_MENUS = {"actionDeepSeaCommands", "actionDeepSeaSidebar", "actionDeepSeaColors"}


def signature(action):
    return json.dumps(action, ensure_ascii=False, sort_keys=True)


def compare(base, current, deep):
    # Counters preserve duplicate IDs, empty names, and non-unique separators.
    expected = Counter(map(signature, base["actions"]))
    actual = Counter(map(signature, current["actions"]))
    missing = list((expected - actual).elements())
    extras = list((actual - expected).elements())

    def upstream_menu(items):
        cleaned = []
        for item in items:
            if deep and item["id"] in ADDED_MENUS:
                continue
            entry = item.copy()
            if "children" in item:
                entry["children"] = upstream_menu(item["children"])
            cleaned.append(entry)
        return cleaned

    menus = {
        key: value == upstream_menu(current.get(key, []))
        for key, value in base.items()
        if key == "menu_bar" or key.startswith("context_")
    }
    dialogs = {key: value == current.get(key) for key, value in base.items()
               if key.startswith("dialog_")}
    shortcuts = {shortcut for row in base["actions"] for shortcut in row["shortcuts"]}
    collisions = [extra for extra in extras if shortcuts.intersection(json.loads(extra)["shortcuts"])]
    original_checks = {key: value and current["checks"].get(key) is True
                       for key, value in base["checks"].items()}
    unchanged = {key: value == current.get(key) for key, value in base.items()
                 if key in ("field", "packet_count", "custom_background")}
    ok = (not missing and not collisions and all(menus.values()) and all(dialogs.values())
          and all(original_checks.values()) and all(unchanged.values()) and (deep or not extras))
    return {
        "passed": ok, "expected": sum(expected.values()), "actual": sum(actual.values()),
        "missing": [json.loads(value) for value in missing],
        "extra_count": len(extras), "shortcut_collisions": collisions,
        "menus": menus, "dialogs": dialogs, "fixture": unchanged,
        "original_checks": original_checks,
    }


def read_evidence(path):
    return json.loads(gzip.decompress(path.read_bytes()))


def run(args, case, capture, directory):
    profile = directory / "profile"
    profile.mkdir()
    theme = "deepsea" if args.theme == "deepsea" else "wireshark"
    (profile / "recent_common").write_text(
        f"gui.theme_name: {theme}\ngui.color_scheme: {args.mode}\n",
        encoding="utf-8",
    )
    (profile / "language").write_text("ui_language.language: en\n", encoding="utf-8")
    if case == "custom":
        rule = {"filter": "dns", "enabled": True, "foreground": "#ffffff", "background": "#41697f"}
        (profile / "coloring_rules.jsonc").write_text(json.dumps([{"DeepSea test DNS": rule}]), encoding="utf-8")
    report = directory / "actions.json"
    env = dict(os.environ, WIRESHARK_CONFIG_DIR=str(profile),
               WIRESHARK_RUN_FROM_BUILD_DIRECTORY="1", QT_QPA_PLATFORM="offscreen",
               QT_PLUGIN_PATH=str(args.plugin.resolve()), QT_QPA_GENERIC_PLUGINS="deepsea-check",
               DEEPSEA_QACTION_INVENTORY=str(report), DEEPSEA_SCENARIO=case,
               DEEPSEA_EXPECT_WORKSPACE="1" if args.theme == "deepsea" else "0",
               DEEPSEA_SCREENSHOT=str(directory / f"{case}.png"),
               LC_ALL="C.UTF-8", LANG="C.UTF-8")
    if args.dialog_images:
        env["DEEPSEA_DIALOG_SCREENSHOTS"] = "1"
    binary = args.bin.resolve() / ("wireshark.exe" if os.name == "nt" else "wireshark")
    command = [str(binary), "-o", "gui.update.enabled:FALSE"]
    if capture:
        command += ["-r", str((args.captures / capture).resolve(strict=True))]
    with (directory / "run.log").open("wb") as log:
        proc = subprocess.run(command, env=env, cwd=directory, stdout=log,
                              stderr=subprocess.STDOUT, timeout=120, check=False)
    if not report.is_file():
        raise RuntimeError(f"No Qt test report, exit {proc.returncode}. Inspect {directory / 'run.log'}")
    evidence = json.loads(report.read_bytes())
    target = args.output / f"{case}.json.gz"
    target.write_bytes(gzip.compress(json.dumps(evidence, ensure_ascii=False,
                                                 separators=(",", ":")).encode(), mtime=0))
    for screenshot in directory.glob("*.png"):
        (args.output / screenshot.name).write_bytes(screenshot.read_bytes())
    checks = evidence["checks"]
    result = {
        "passed": proc.returncode == 0 and bool(checks) and all(checks.values()),
        "exit": proc.returncode, "checks": len(checks),
        "failed": [name for name, ok in checks.items() if not ok],
        "actions": evidence["action_count"],
        "dialogs": {k: v for k, v in evidence.items() if k.startswith("dialog_")},
    }
    if args.reference:
        original = read_evidence(args.reference / target.name)
        parity = compare(original, evidence, args.theme == "deepsea")
        result["parity"] = parity
        result["passed"] &= parity["passed"]
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for field in ("bin", "plugin", "output", "captures"):
        parser.add_argument(f"--{field}", type=Path, required=True)
    parser.add_argument("--reference", type=Path)
    parser.add_argument("--theme", choices=("wireshark", "deepsea"), default="wireshark")
    parser.add_argument("--mode", choices=("light", "dark"), default="light")
    parser.add_argument("--cases", nargs="+", choices=SCENARIOS, default=list(SCENARIOS))
    parser.add_argument("--dialog-images", action="store_true")
    args = parser.parse_args()
    if args.output.exists() and any(args.output.iterdir()):
        parser.error("Use a new output directory to preserve earlier evidence.")
    args.output.mkdir(parents=True, exist_ok=True)
    scratch = Path(tempfile.mkdtemp(prefix="deepsea-qt-"))
    print(f"Scratch profiles and logs: {scratch}", flush=True)
    results = {}
    for case in args.cases:
        folder = scratch / case
        folder.mkdir()
        try:
            row = run(args, case, SCENARIOS[case], folder)
        except (OSError, RuntimeError, subprocess.TimeoutExpired) as error:
            row = {"passed": False, "error": str(error)}
        results[case] = row
        print(case, "PASS" if row["passed"] else "FAIL", row.get("checks", 0),
              row.get("failed", []), row.get("error", ""), flush=True)
        (args.output / "summary.json").write_text(
            json.dumps(results, indent=2, ensure_ascii=False), encoding="utf-8")
    if not all(row["passed"] for row in results.values()):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
