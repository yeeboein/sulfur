#!/usr/bin/env python3
"""Rebuild data/kde-schema.json from KDE's own setting definitions.

Every KConfig key and widget option Sulfur writes is checked against this file by
`cargo test`, so a typo or a key KDE has dropped fails the build. Needs the `gh`
CLI (to list files) and network access. Usage: scripts/update_schema.py
"""
import json, re, subprocess, sys, urllib.request
import xml.etree.ElementTree as ET
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

PLASMA = ["6.0", "6.1", "6.2", "6.3", "6.4", "6.5", "6.6", "6.7", "6.8"]
GEAR = ["24.02", "24.05", "24.08", "24.12", "25.04", "25.08", "25.12", "26.04", "26.08", "26.12"]
REPOS = {r: [(v, f"Plasma/{v}") for v in PLASMA] for r in
         ("kwin", "plasma-desktop", "plasma-workspace", "breeze", "powerdevil", "kscreenlocker")}
REPOS |= {r: [(v, f"release/{v}") for v in GEAR] for r in ("dolphin", "konsole")}
APPLETS = {
    "digital-clock": "org.kde.plasma.digitalclock", "taskmanager": "org.kde.plasma.taskmanager",
    "kickoff": "org.kde.plasma.kickoff", "kicker": "org.kde.plasma.kicker",
    "systemtray": "org.kde.plasma.private.systemtray", "pager": "org.kde.plasma.pager",
    "panelspacer": "org.kde.plasma.panelspacer",
}
# Files that don't name their own config file.
DEFAULT_FILE = {"kwin": "kwinrc", "breeze": "breezerc", "powerdevil": "powerdevilrc"}


def tree(job):
    repo, version, ref = job
    out = subprocess.run(["gh", "api", f"repos/KDE/{repo}/git/trees/{ref}?recursive=1"],
                         capture_output=True, text=True, encoding="utf-8", check=True).stdout
    files = []
    for entry in json.loads(out)["tree"]:
        path = entry["path"]
        if "autotest" in path:
            continue
        if path.endswith(".kcfg"):
            files.append((repo, version, ref, path, None))
        elif path.endswith("main.xml"):
            m = re.match(r"applets/([^/]+)/", path)
            if m and m[1] in APPLETS:
                files.append((repo, version, ref, path, "applet:" + APPLETS[m[1]]))
            elif path.startswith("containments/desktop/"):
                files.append((repo, version, ref, path, "desktop"))
            elif "wallpapers/image/imagepackage" in path:
                files.append((repo, version, ref, path, "wallpaper:org.kde.image"))
            elif "wallpapers/image/slideshowpackage" in path:
                files.append((repo, version, ref, path, "wallpaper:org.kde.slideshow"))
    return files


def parse(job):
    repo, version, ref, path, owner = job
    url = f"https://raw.githubusercontent.com/KDE/{repo}/{ref}/{path}"
    with urllib.request.urlopen(url, timeout=30) as r:
        text = r.read().decode("utf-8")
    try:
        root = ET.fromstring(text)
    except ET.ParseError:
        return []
    tag = lambda e: e.tag.split("}")[-1]
    if owner is None:
        named = next((e.get("name") for e in root if tag(e) == "kcfgfile"), None)
        owner = named or DEFAULT_FILE.get(repo)
        if owner is None:
            return []
    found = []
    for group in (g for g in root if tag(g) == "group"):
        for e in (e for e in group if tag(e) == "entry"):
            info = {"type": (e.get("type") or "").lower()}
            default = next((c for c in e if tag(c) == "default"), None)
            if default is not None and not default.get("code"):
                info["default"] = (default.text or "").strip()
            choices = [c.get("value") or c.get("name") for cs in e if tag(cs) == "choices"
                       for c in cs if tag(c) == "choice"]
            if choices:
                info["choices"] = choices
            found.append((f"{owner}|{group.get('name')}|{e.get('key') or e.get('name')}", version, info))
    return found


def main():
    with ThreadPoolExecutor(16) as pool:
        jobs = [(r, v, ref) for r, refs in REPOS.items() for v, ref in refs]
        files = [f for fs in pool.map(tree, jobs) for f in fs]
        parsed = [p for ps in pool.map(parse, files) for p in ps]
    keys = {}
    for key, version, info in parsed:
        entry = keys.setdefault(key, {"versions": set()})
        entry["versions"].add(version)
        if version == max(entry["versions"], key=lambda v: [int(x) for x in v.split(".")]):
            entry.update({"default": None} | info)
    result = {}
    for key, entry in sorted(keys.items()):
        series = GEAR if key.split("|")[0] in ("dolphinrc", "konsolerc") else PLASMA
        seen = entry.pop("versions")
        have = [v for v in series if v in seen]
        entry["since"] = have[0]
        if have[-1] != series[-1]:
            entry["until"] = have[-1]
        result[key] = {k: v for k, v in entry.items() if v is not None}
    out = Path(__file__).parent.parent / "data" / "kde-schema.json"
    out.write_text("{\n" + ",\n".join(f"{json.dumps(k)}: {json.dumps(v)}" for k, v in result.items()) + "\n}\n",
                   encoding="utf-8", newline="\n")
    print(f"{len(files)} files, {len(result)} keys")


if __name__ == "__main__":
    sys.exit(main())
