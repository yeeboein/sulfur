#!/usr/bin/env python3
"""Tries every option on a running system and checks the result without trusting Sulfur.

For each option: remember the value, change it, ask KDE (or the program concerned) what it
sees, undo, and check the old value is back. Usage: live.py wayland|x11|system results.json [part/parts]
"""

import json
import os
import re
import shutil
import subprocess
import sys
import time

KIND, OUT = sys.argv[1], sys.argv[2]
PART, PARTS = map(int, (sys.argv[3] if len(sys.argv) > 3 else "0/1").split("/"))
CLI = "sulfur-cli"


def run(*cmd, timeout=60):
    try:
        p = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)
    except FileNotFoundError:
        return 127, "", f"{cmd[0]} isn't installed"
    except subprocess.TimeoutExpired:
        return 124, "", "timed out"
    return p.returncode, p.stdout.rstrip("\n"), p.stderr.strip()


def cli(*args):
    code, out, err = run(CLI, *args)
    if code:
        raise RuntimeError(err or out)
    return out


def gdbus(service, path, method, *args):
    code, out, err = run("gdbus", "call", "--session", "-d", service, "-o", path, "-m", method, *args)
    if code:
        raise RuntimeError(err)
    return out


def script(js):
    out = gdbus("org.kde.plasmashell", "/PlasmaShell", "org.kde.PlasmaShell.evaluateScript", js)
    return re.sub(r"^\('?|'?,\)$", "", out).replace("\\n", "\n").strip()


def raw(opt, value):
    if opt["kind"] == "bool":
        return opt["on"] if (value == "true") != opt["invert"] else opt["off"]
    if opt["kind"] == "color" and not opt["hex"]:
        return ",".join(str(int(value[i:i + 2], 16)) for i in (1, 3, 5))
    if opt["scale"] != 1:
        return f"{float(value) * opt['scale']:g}"
    return value


CHOICES = {}


def sample(opt, now):
    kind = opt["kind"]
    if kind == "bool":
        return "false" if now == "true" else "true"
    if kind in ("int", "float"):
        lo, hi, step = opt["min"], opt["max"], opt["step"] or 1
        middle = lo + round((hi - lo) / 2 / step) * step
        return next(f"{v:.10g}" for v in (middle, hi, lo) if f"{v:.10g}" != now)
    if kind == "enum":
        return next(c["value"] for c in opt["choices"] if c["value"] != now)
    if kind == "color":
        return "#12ab9f"
    if kind == "font":
        return "DejaVu Sans,13,-1,5,400,0,0,0,0,0,0,0,0,0,0,1"
    if kind == "keys":
        return "Meta+F9"
    if kind == "path":
        return "/tmp/sulfur-test.png"
    if kind == "dynamic":
        source = opt["source"]
        if source not in CHOICES:
            CHOICES[source] = [c["value"] for c in json.loads(cli("choices", source))]
        return next((v for v in CHOICES[source] if v and v != now), None)
    named = {"resolution": "1920x1080", "buttons": "XIA", "size": "500M", "kernel": "quiet loglevel=3", "command": "cat"}
    return named.get(opt["pattern"], "demo")


def kread(file, group, key):
    cmd = ["kreadconfig6", "--file", file]
    for g in group.split("/"):
        cmd += ["--group", g]
    return run(*cmd, "--key", key, "--default", "<unset>")[1]


# Where the settings that go through a program end up.
STORED = {
    "global-theme": [("kdeglobals", "KDE", "LookAndFeelPackage")],
    "color-scheme": [("kdeglobals", "General", "ColorScheme")],
    "accent-color": [("kdeglobals", "General", "AccentColor")],
    "plasma-style": [("plasmarc", "Theme", "name")],
    "cursor-theme": [("kcminputrc", "Mouse", "cursorTheme")],
    "cursor-size": [("kcminputrc", "Mouse", "cursorSize")],
    "window-decoration": [("kwinrc", "org.kde.kdecoration2", "library"), ("kwinrc", "org.kde.kdecoration2", "theme")],
    "xkb-caps": [("kxkbrc", "Layout", "Options")],
    "xkb-compose": [("kxkbrc", "Layout", "Options")],
    "xkb-switch": [("kxkbrc", "Layout", "Options")],
    "default-browser": [("mimeapps.list", "Default Applications", "x-scheme-handler/https")],
}


def shell_pid():
    return run("gdbus", "call", "--session", "-d", "org.freedesktop.DBus", "-o", "/", "-m", "org.freedesktop.DBus.GetConnectionUnixProcessID", "org.kde.plasmashell")[1]


def support():
    """KWin's own report of the options it is using, lower-cased."""
    text = gdbus("org.kde.KWin", "/KWin", "org.kde.KWin.supportInformation")
    return {m[0].lower(): m[1] for m in re.findall(r"(\w+): ([^\\]*)", text)}


def observe(opt, scope):
    """What something other than Sulfur says about this setting: (level, value)."""
    kind, _, rest = opt["target"].partition(":")
    parts = rest.replace("{scope}", scope or "").split("#")
    if kind == "kconfig":
        file, group, key = parts[0], parts[1], "#".join(parts[2:])
        groups = group.split("/") if file != "mimeapps.list" else [group]
        cmd = ["kreadconfig6", "--file", file]
        for g in groups:
            cmd += ["--group", g]
        return "read", run(*cmd, "--key", key, "--default", "<unset>")[1]
    if kind == "panel":
        return "live", script(f"print(panels()[{scope}].{parts[0]})")
    if kind == "applet":
        plugins, group, key = parts
        js = f"""var r='<none>'; panels().forEach(function(p){{ p.widgets().forEach(function(w){{
            if ({json.dumps(plugins.split(','))}.indexOf(w.type)>=0) {{ w.currentConfigGroup=[{json.dumps(group)}]; r=w.readConfig({json.dumps(key)},'<unset>'); }} }}) }}); print(r)"""
        if "systemtray" in plugins:
            js = f"""var r='<none>'; panels().forEach(function(p){{ p.widgets('org.kde.plasma.systemtray').forEach(function(w){{
                w.currentConfigGroup=[]; var i=w.readConfig('SystrayContainmentId'); var t=i && desktopById(i) || w; t.currentConfigGroup=[{json.dumps(group)}];
                r=t.readConfig({json.dumps(key)},'<unset>'); }}) }}); print(r)"""
        return "live", script(js)
    if kind in ("desktop", "wallpaper"):
        if parts[0] == "@":
            return "live", script(f"print(desktops()[0].{parts[1]})")
        group = ["General"] if kind == "desktop" else ["Wallpaper", parts[0], parts[1]]
        return "live", script(f"var d=desktops()[0]; d.currentConfigGroup={json.dumps(group)}; print(d.readConfig({json.dumps(parts[-1])},'<unset>'))")
    if kind == "shortcut":
        return "live", gdbus("org.kde.kglobalaccel", "/kglobalaccel", "org.kde.KGlobalAccel.shortcutKeys", json.dumps([parts[0], parts[1], "", ""]))
    if rest in STORED:
        return "read", "\n".join(kread(*where) for where in STORED[rest])
    if kind == "konsole":
        profile = kread("konsolerc", "Desktop Entry", "DefaultProfile")
        name = "Sulfur.profile" if profile == "<unset>" else profile
        return "read", kread(os.path.expanduser(f"~/.local/share/konsole/{name}"), parts[0], parts[1])
    if kind == "env":
        # systemd's own reader, which is what sets these when you log in.
        for folder in ("/usr/lib", "/lib"):
            reader = f"{folder}/systemd/user-environment-generators/30-systemd-environment-d-generator"
            if os.path.exists(reader):
                return "live", run(reader)[1]
        return "self", None
    if rest == "wallpaper-image":
        return "live", script("var d=desktops()[0]; d.currentConfigGroup=['Wallpaper','org.kde.image','General']; print(d.wallpaperPlugin+' '+d.readConfig('Image','<unset>'))")
    if rest.endswith("-effect"):
        return "live", " ".join(e for e in ("scale", "fade", "glide", "squash", "magiclamp", "slide", "fadedesktop")
                                if "true" in gdbus("org.kde.KWin", "/Effects", "org.kde.kwin.Effects.isEffectLoaded", e))
    if kind == "fontconfig":
        return "live", run("fc-match", "-v")[1]
    if kind == "gsettings":
        return "live", run("gsettings", "get", parts[0], parts[-1])[1]
    if kind == "shell":
        texts = []
        for shell in ("bash", "zsh", "fish"):
            code, out, err = run(shell, "-ic", "alias; true")
            if code == 127:
                continue
            noise = [l for l in err.splitlines() if "job control" not in l and "ioctl" not in l and "terminal process group" not in l]
            if code or noise:
                raise RuntimeError(f"{shell} complains: {noise or code}")
            path = os.path.expanduser(f"~/.config/sulfur/shell/sulfur.{shell}")
            texts.append(out + (open(path).read() if os.path.exists(path) else ""))
        return "live", "\n".join(texts)
    if kind == "sys":
        style, path = parts[0].split(":", 1)
        if style == "sysctl":
            return "live", run("sysctl", "-n", parts[1])[1]
        if path.startswith("/etc/default/grub"):
            return ("live" if parts[1] in ("GRUB_TIMEOUT", "GRUB_CMDLINE_LINUX_DEFAULT", "GRUB_TIMEOUT_STYLE") else "read"), run("sudo", "cat", "/boot/grub/grub.cfg", path)[1]
        if "/systemd/" in path:
            name = re.sub(r"/etc/(.*)\.d/.*", r"\1", path)
            return "live", run("systemd-analyze", "cat-config", name)[1]
        return "read", open(path).read() if os.path.exists(path) else "<no file>"
    if kind == "unit":
        return "live", run("systemctl", "is-enabled", rest)[1]
    if opt["target"] == "program:hostname":
        return "live", run("hostnamectl", "hostname")[1]
    if opt["target"] == "program:ntp":
        return "live", run("timedatectl", "show", "-p", "NTP")[1]
    if opt["target"] == "program:plymouth-theme":
        return "live", os.path.realpath("/usr/share/plymouth/themes/default.plymouth") if shutil.which("update-alternatives") else run("plymouth-set-default-theme")[1]
    if opt["target"] == "program:power-profile":
        return "live", run("powerprofilesctl", "get")[1]
    return "self", None


def needs_root(opt):
    kind, _, rest = opt["target"].partition(":")
    return kind in ("sys", "unit") or rest in ("hostname", "ntp", "plymouth-theme", "charge-limit", "systemd-boot-timeout", "vacuum-journal", "trim-now")


def try_option(tool, opt, scope):
    where = [tool["id"], opt["id"]]
    if tool["id"] == "prompt" and opt["id"] != "style":
        cli("set", "prompt", "style", "full")  # the other options only matter with a style
    tail = [scope] if scope else []
    before = cli("get", *where, *tail)
    value = sample(opt, before)
    if value is None:
        return "skipped", "nothing else installed to switch to"
    level, seen_before = observe(opt, scope)
    kwin_before = support() if KIND != "system" and opt["target"].startswith("kconfig:kwinrc#") else None
    cli("set", *where, value, *tail)
    try:
        after = cli("get", *where, *tail)
        if after != value:
            return "failed", f"set {value!r} but read back {after!r}"
        _, seen = observe(opt, scope)
        kind = opt["target"].split(":")[0]
        if kind == "kconfig" and seen != raw(opt, value):
            return "failed", f"KDE reads {seen!r}, expected {raw(opt, value)!r}"
        if level != "self" and seen == seen_before:
            return "failed", f"no visible difference: {seen[:200]!r}"
        if kwin_before is not None:
            key = opt["target"].split("#")[-1].lower()
            now = support()
            if key in now and now[key] != kwin_before.get(key):
                level = "live"
            elif key.endswith("enabled") and "#Plugins#" in opt["target"]:
                effect = opt["target"].split("#")[-1][:-7]
                time.sleep(0.5)
                loaded = "true" in gdbus("org.kde.KWin", "/Effects", "org.kde.kwin.Effects.isEffectLoaded", effect)
                if loaded == (raw(opt, value) == "true"):
                    level = "live"
                elif loaded:
                    return "failed", "KWin still runs the effect after it was switched off"
    finally:
        cli("undo")
    again = cli("get", *where, *tail)
    if again != before:
        return "failed", f"undo left {again!r} instead of {before!r}"
    if level == "read" and observe(opt, scope)[1] != seen_before:
        return "failed", f"after undo, KDE reads {observe(opt, scope)[1]!r} instead of {seen_before!r}"
    return level, ""


def main():
    subprocess.run(["sh", "-c", "command -v magick >/dev/null && magick -size 64x64 xc:orange /tmp/sulfur-test.png || convert -size 64x64 xc:orange /tmp/sulfur-test.png || cp /usr/share/icons/hicolor/scalable/apps/io.github.yeeboein.sulfur.svg /tmp/sulfur-test.png"])
    catalog = json.loads(cli("catalog"))
    results = {}
    for tool in catalog["tools"][PART::PARTS]:
        problem = next((l[2:] for l in cli("show", tool["id"]).splitlines() if l.startswith("! ")), None)
        scope = {"panel": "0", "power": "AC", None: None}[tool["scope"]]
        for opt in tool["options"]:
            if needs_root(opt) != (KIND == "system"):
                continue
            name = f"{tool['id']}/{opt['id']}"
            if opt["kind"] == "action":
                level, note = "self", ""
                if name == "lock-screen/test":
                    level, note = "skipped", "would lock the test session"
                else:
                    old_pid = shell_pid() if name == "repair/plasma" else None
                    try:
                        cli("run", tool["id"], opt["id"])
                        if old_pid is not None:
                            for _ in range(60):
                                time.sleep(0.5)
                                if shell_pid() not in ("", old_pid):
                                    level = "live"
                                    break
                            else:
                                level, note = "failed", "Plasma didn't come back"
                            time.sleep(3)
                    except RuntimeError as e:
                        level, note = "failed", str(e)
            elif problem:
                level, note = "skipped", problem
            else:
                try:
                    level, note = try_option(tool, opt, scope)
                except RuntimeError as e:
                    note = str(e)
                    unavailable = any(s in note for s in ("isn't available", "needs Plasma", "Needs", "You don't have this", "don't have", "isn't on", "added in", "removed in", "isn't installed", "isn't running", "Removed after", "power-profiles-daemon"))
                    level = "skipped" if unavailable else "failed"
            results[name] = {"level": level, "note": note[:400]}
            if level == "failed":
                print(f"FAILED {name}: {note[:300]}", flush=True)
    json.dump(results, open(OUT, "w"), indent=1)
    counts = {}
    for r in results.values():
        counts[r["level"]] = counts.get(r["level"], 0) + 1
    print(KIND, counts)
    sys.exit(1 if counts.get("failed") else 0)


main()
