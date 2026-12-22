#!/bin/bash
# Starts a real Plasma session without a screen, runs the live checks, then takes screenshots.
# Usage: session.sh wayland|x11 <output folder>
set -u
kind=$1
out=$(realpath -m "$2")
here=$(dirname "$(realpath "$0")")
mkdir -p "$out"
export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-$(mktemp -d)}" XDG_CURRENT_DESKTOP=KDE KDE_FULL_SESSION=true KDE_SESSION_VERSION=6
export XDG_SESSION_TYPE=$kind LIBGL_ALWAYS_SOFTWARE=1 KWIN_SCREENSHOT_NO_PERMISSION_CHECKS=1 LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1
chmod 700 "$XDG_RUNTIME_DIR"
if [ -z "${SULFUR_INNER:-}" ]; then
    SULFUR_INNER=1 exec dbus-run-session -- "$0" "$@"
fi

children=()
trap 'kill "${children[@]}" 2>/dev/null' EXIT
wait_for() { # name on the session bus
    for _ in $(seq 60); do
        gdbus call --session -d org.freedesktop.DBus -o / -m org.freedesktop.DBus.NameHasOwner "$1" | grep -q true && return
        sleep 0.5
    done
    echo "$1 never started" >&2
    for log in kwin plasmashell; do echo "-- $log"; tail -n 40 "$out/$log.log"; done >&2
    exit 1
}

if [ "$kind" = wayland ]; then
    export WAYLAND_DISPLAY=wayland-0
    env -u WAYLAND_DISPLAY kwin_wayland --virtual --width 1600 --height 1000 --xwayland --socket wayland-0 >"$out/kwin.log" 2>&1 &
    children+=($!)
else
    Xvfb :7 -screen 0 1600x1000x24 >"$out/xvfb.log" 2>&1 &
    children+=($!)
    export DISPLAY=:7 QT_QPA_PLATFORM=xcb
    sleep 2
    kwin_x11 --replace >"$out/kwin.log" 2>&1 &
    children+=($!)
fi
wait_for org.kde.KWin
dbus-update-activation-environment --all 2>/dev/null
for daemon in /usr/lib/kactivitymanagerd /usr/libexec/kactivitymanagerd /usr/lib/*/libexec/kactivitymanagerd; do
    [ -x "$daemon" ] && { "$daemon" >/dev/null 2>&1 & children+=($!); break; }
done
command -v kded6 >/dev/null && { kded6 >"$out/kded.log" 2>&1 & children+=($!); }
plasmashell >"$out/plasmashell.log" 2>&1 &
children+=($!)
wait_for org.kde.plasmashell
sleep 6

shot() {
    if [ "$kind" = wayland ]; then timeout 30 spectacle -b -n -f -o "$out/$1.png" >>"$out/spectacle.log" 2>&1; sleep 1
    else import -window root "$out/$1.png"; fi
}
# Screenshots first, while everything is still as it starts out.
for page in home effects breeze-titlebar panel-shape color-scheme prompt grub-menu profiles history; do
    arg=$page; [ "$page" = home ] && arg=
    timeout 60 sulfur $arg >>"$out/app.log" 2>&1 &
    app=$!
    sleep 5
    if kill -0 $app 2>/dev/null; then echo "$page: opened"; else echo "$page: CRASHED"; touch "$out/app-failed"; fi
    shot "$page"
    kill $app 2>/dev/null
    wait $app 2>/dev/null
done
grep -iE 'qml|error|sulfur' "$out/app.log" | sort | uniq -c | sort -rn | head -40

python3 "$here/live.py" "$kind" "$out/results.json"
code=$?
[ -e "$out/app-failed" ] && code=1
exit $code
