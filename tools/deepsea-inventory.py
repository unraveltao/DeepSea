#!/usr/bin/env python3
"""Inventory upstream UI declarations and source-level dynamic menu registrations.

Static records are discovery evidence. Runtime and platform-specific actions
must also be compared from the built applications before claiming parity.
"""

import argparse
import csv
import re
import subprocess
import xml.etree.ElementTree as ET
from collections import defaultdict
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
BASELINE = ROOT / "doc" / "deepsea" / "baseline"
REGISTRATIONS = re.compile(
    r"\b(register_(?:stat_tap_ui|stat_tap_table_ui|srt_table|rtd_table|"
    r"follow_stream|export_object|conversation_table|conversation_filter|"
    r"tap_listener|menu|stat_group)|stats_tree_register(?:_plugin)?|"
    r"funnel_register_menu)\s*\("
)
DYNAMIC_GUI = re.compile(
    r"(?:\bnew\s+QAction\s*\(|\badd(?:Action|Menu)\s*\(|"
    r"\bsetShortcut(?:s)?\s*\(|\bQShortcut\s*\()"
)


def relative(path):
    return path.relative_to(ROOT).as_posix()


def properties(node):
    return {
        prop.attrib["name"]: "".join(prop.itertext()).strip()
        for prop in node.findall("property")
    }


def label(node):
    props = properties(node)
    return props.get("title", props.get("text", node.get("name", "")))


def write_csv(path, columns, rows):
    with path.open("w", newline="", encoding="utf-8-sig") as output:
        writer = csv.DictWriter(output, columns)
        writer.writeheader()
        writer.writerows(rows)


def inventory():
    actions, forms, references = [], [], []
    for path in sorted((ROOT / "ui" / "qt").rglob("*.ui")):
        root = ET.parse(path).getroot()
        widget = root.find("widget")
        if widget is None:
            raise ValueError(f"No top-level widget: {path}")
        source = relative(path)
        forms.append({
            "source": source,
            "form": root.findtext("class", ""),
            "widget_class": widget.get("class", ""),
            "window_title": properties(widget).get("windowTitle", ""),
            "action_count": len(root.findall(".//action")),
        })

        widgets = {
            entry.get("name"): entry
            for entry in root.findall(".//widget")
            if entry.get("name")
        }
        declarations = {entry.get("name"): entry for entry in root.findall(".//action")}
        usage = defaultdict(set)

        def visit_container(container, hierarchy, ancestors):
            name = container.get("name", "")
            if name in ancestors:
                return
            ancestors = ancestors | {name}
            for reference in container.findall("addaction"):
                action_id = reference.get("name", "")
                if action_id == "separator":
                    continue
                location = " > ".join(hierarchy)
                if action_id in widgets and widgets[action_id].get("class") == "QMenu":
                    submenu = widgets[action_id]
                    visit_container(submenu, hierarchy + [label(submenu)], ancestors)
                else:
                    usage[action_id].add(location)
                    references.append({
                        "source": source,
                        "container": location,
                        "action_id": action_id,
                        "declared_in_form": str(action_id in declarations).lower(),
                    })

        for container in widgets.values():
            cls = container.get("class")
            if cls in {"QMenuBar", "QToolBar"}:
                visit_container(container, [label(container)], set())
        for entry in root.findall(".//action"):
            props = properties(entry)
            name = entry.get("name", "")
            actions.append({
                "source": source,
                "action_id": name,
                "label": props.get("text", ""),
                "shortcut": props.get("shortcut", ""),
                "tooltip": props.get("toolTip", ""),
                "status_tip": props.get("statusTip", ""),
                "checkable": props.get("checkable", "false"),
                "containers": " | ".join(sorted(usage[name])),
                "parity_status": "not_verified",
            })
    return actions, forms, references


def dynamic_sites():
    for root_name in ("ui", "epan", "plugins", "extcap", "capture"):
        for path in sorted((ROOT / root_name).rglob("*")):
            if not path.is_file() or path.suffix not in {".c", ".cpp", ".h", ".lua"}:
                continue
            for line_number, line in enumerate(
                path.read_text(encoding="utf-8", errors="replace").splitlines(), 1
            ):
                match = REGISTRATIONS.search(line)
                if match is None and root_name == "ui":
                    match = DYNAMIC_GUI.search(line)
                if match is not None:
                    yield {
                        "source": relative(path),
                        "line": line_number,
                        "registration_or_action": match.group(0).strip(),
                        "source_excerpt": line.strip(),
                        "parity_status": "not_verified",
                    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=BASELINE)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    actions, forms, references = inventory()
    sites = list(dynamic_sites())
    write_csv(args.output / "actions.csv", list(actions[0]), actions)
    write_csv(args.output / "forms.csv", list(forms[0]), forms)
    write_csv(args.output / "action-references.csv", list(references[0]), references)
    write_csv(args.output / "dynamic-sites.csv", list(sites[0]), sites)
    head = subprocess.check_output(
        ["git", "rev-parse", "HEAD"], cwd=ROOT, text=True
    ).strip()
    report = (
        f"# Static UI inventory\n\nGit HEAD: `{head}`\n\n"
        f"- Designer forms: {len(forms)}\n"
        f"- Declared Designer actions: {len(actions)}\n"
        f"- Menu/toolbar action references: {len(references)}\n"
        f"- Candidate runtime registration/action source sites: {len(sites)}\n\n"
        "These counts describe source evidence, not distinct user-visible features. "
        "Dynamic registrations include conditional code and call sites; "
        "runtime QAction enumeration and functional checks are still required.\n"
    )
    (args.output / "README.md").write_text(report, encoding="utf-8")
    print(report)


if __name__ == "__main__":
    main()
