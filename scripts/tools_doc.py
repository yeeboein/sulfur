#!/usr/bin/env python3
"""Writes docs/TOOLS.md from the tool files and the results of the live tests.

Usage: tools_doc.py <folder of downloaded results-* artifacts>   (from `gh run download`)
Keeps data/test-results.json, so the list can be rebuilt without them.
"""

import json
import pathlib
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
SAVED = ROOT / "data/test-results.json"
RANK = {"failed": 4, "live": 3, "read": 2, "self": 1, "skipped": 0}
NAMES = {
    "live": "✅ Live",
    "read": "☑️ Saved and read back",
    "self": "🔹 Ran",
    "skipped": "⬜ Not tested",
    "failed": "❌ Fails",
}
ORDER = ["looks", "windows", "effects", "panels", "desktop", "input", "shortcuts", "terminal", "files", "login", "boot", "power", "performance", "privacy", "system"]


def load():
    if len(sys.argv) < 2:
        return json.loads(SAVED.read_text(encoding="utf-8"))
    runs = {}
    base = pathlib.Path(sys.argv[1])
    for path in sorted(base.rglob("results.json")):
        distro, session = path.relative_to(base).parts[:2]
        name = f"{distro.removeprefix('results-')} {session}"
        runs.setdefault(name, {}).update(json.loads(path.read_text(encoding="utf-8")))
    assert runs, "no results found"
    SAVED.write_text(json.dumps(runs, indent=1, sort_keys=True) + "\n", encoding="utf-8", newline="\n")
    return runs


def main():
    runs = load()

    def best(name):
        found = [(RANK[r[name]["level"]], r[name]["level"], r[name]["note"], run) for run, r in runs.items() if name in r]
        return max(found, default=(0, "skipped", "", ""))

    body, totals, tool_totals = [], dict.fromkeys(NAMES, 0), dict.fromkeys(NAMES, 0)
    for file in ORDER:
        data = tomllib.loads((ROOT / f"core/tools/{file}.toml").read_text(encoding="utf-8"))
        body += [f"\n## {data['category']['name']}\n", "| Tool | What it does | Options | Tested |", "| --- | --- | --- | --- |"]
        for tool in data["tool"]:
            levels = [best(f"{tool['id']}/{o['id']}") for o in tool["options"]]
            for level in levels:
                totals[level[1]] += 1
            counts = {n: sum(1 for l in levels if l[1] == n) for n in NAMES}
            parts = [f"{NAMES[n]} ({c})" if len(levels) > 1 else NAMES[n] for n, c in counts.items() if c]
            worst = max((n for n, c in counts.items() if c), key=lambda n: RANK[n] if n == "failed" else 4 - RANK[n] - 1)
            tool_totals[worst] += 1
            why = next((l[2] for l in levels if l[1] in ("skipped", "failed") and l[2]), "")
            marks = {"caution": " ⚠️", "danger": " 🛑"}.get(tool.get("risk"), "")
            body.append(f"| **{tool['name']}**{marks}<br>`{tool['id']}` | {tool['summary']} | {', '.join(o['label'] for o in tool['options'])} | "
                        + "<br>".join(parts) + (f"<br><sub>{why.replace('|', '/')[:120]}</sub>" if why else "") + " |")
    count = sum(tool_totals.values())
    head = [
        "# Every tool, and how it was tested\n",
        f"{count} tools with {sum(totals.values())} options. Made by `scripts/tools_doc.py` from the last full test run on: {', '.join(sorted(runs))}.\n",
        "| | Meaning | Options |", "| --- | --- | --- |",
        f"| {NAMES['live']} | Changed on a running system. Plasma, KWin or the program concerned reported the new value, and undo put the old one back | {totals['live']} |",
        f"| {NAMES['read']} | The change was saved, read back correctly by KDE's own config reader (or from the file), and undone. Nobody has watched the effect happen | {totals['read']} |",
        f"| {NAMES['self']} | It ran and undid without errors, but nothing independent checked the result | {totals['self']} |",
        f"| {NAMES['skipped']} | The test machines lack the hardware or software for it | {totals['skipped']} |",
        f"| {NAMES['failed']} | Known problem | {totals['failed']} |",
        "\nThe desktop tests run in containers with no real screen, battery or touchpad. System settings run on a virtual machine, which rebuilds its boot files but is never restarted. **Nothing here has been tried on real hardware yet.** ⚠️ explains a risk first, 🛑 could stop your computer starting.",
    ]
    (ROOT / "docs/TOOLS.md").write_text("\n".join(head + body) + "\n", encoding="utf-8", newline="\n")
    print(count, "tools", totals)


main()
