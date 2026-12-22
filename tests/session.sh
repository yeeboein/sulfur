#!/bin/bash
# Starts a real Plasma session without a screen, runs the live checks, then takes screenshots.
# Usage: session.sh wayland|x11 <output folder> [part/parts]
# With only a kind and folder, runs four sessions side by side, each doing a quarter.
set -u
kind=$1
out=$(realpath -m "$2")
here=$(dirname "$(realpath "$0")")
mkdir -p "$out"
if [ -z "${3:-}" ]; then
    code=0
    pids=()
    for part in 0 1 2 3; do
        HOME=$(mktemp -d) XDG_RUNTIME_DIR=$(mktemp -d) "$0" "$kind" "$out/part$part" "$part/4" >"$out/part$part.txt" 2>&1 &
        pids+=($!)
    done
    for pid in "${pids[@]}"; do wait "$pid" || code=1; done
    cat "$out"/part?.txt
    exit $code
fi
part=${3%/*}
export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-$(mktemp -d)}" XDG_CURRENT_DESKTOP=KDE KDE_FULL_SESSION=true KDE_SESSION_VERSION=6
# Without a real graphics card KWin turns animations off, unless told otherwise.
export KWIN_EFFECTS_FORCE_ANIMATIONS=1
export XDG_SESSION_TYPE=$kind KWIN_SCREENSHOT_NO_PERMISSION_CHECKS=1 LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1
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
    Xvfb ":7$part" -screen 0 1600x1000x24 >"$out/xvfb.log" 2>&1 &
    children+=($!)
    export LIBGL_ALWAYS_SOFTWARE=1 DISPLAY=":7$part" QT_QPA_PLATFORM=xcb
    sleep 2
    kwin_x11 --replace >"$out/kwin.log" 2>&1 &
    children+=($!)
fi
wait_for org.kde.KWin
dbus-update-activation-environment --all 2>/dev/null
for daemon in /usr/lib/kactivitymanagerd /usr/libexec/kactivitymanagerd /usr/lib/*/libexec/kactivitymanagerd; do
    [ -x "$daemon" ] && { "$daemon" >/dev/null 2>&1 & children+=($!); break; }
done
# KWin runs global shortcuts itself on Wayland, but not on X11.
if [ "$kind" = x11 ]; then
    for daemon in /usr/lib/kglobalacceld /usr/libexec/kglobalacceld /usr/lib/*/libexec/kglobalacceld; do
        [ -x "$daemon" ] && { "$daemon" >/dev/null 2>&1 & children+=($!); break; }
    done
    wait_for org.kde.kglobalaccel
fi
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
look() { # name [argument]: opens the app, takes a picture, closes it
    timeout 60 sulfur ${2:+"$2"} >>"$out/app.log" 2>&1 &
    app=$!
    sleep 5
    if kill -0 $app 2>/dev/null; then echo "$1: opened"; else echo "$1: CRASHED"; touch "$out/app-failed"; fi
    shot "$1"
    kill $app 2>/dev/null
    wait $app 2>/dev/null
}
check() { # what, expected, actual
    if [ "$2" = "$3" ]; then echo "window: $1 works"; else echo "window: $1 FAILED, expected '$2' but got '$3'"; touch "$out/app-failed"; fi
}
if [ "$part" = 0 ]; then
    look home
    for page in effects breeze-titlebar panel-shape color-scheme prompt grub-menu profiles history settings; do look "$page" "$page"; done
    plasma-apply-colorscheme BreezeDark >/dev/null
    for page in home looks panel-shape breeze-titlebar; do
        arg=$page
        [ "$page" = home ] && arg=
        look "dark-$page" "$arg"
    done
    plasma-apply-colorscheme BreezeLight >/dev/null
fi
# Use the window itself, by keyboard: review a change, apply it, undo it.
if [ "$part" = 0 ] && [ "$kind" = x11 ]; then
    before=$(sulfur-cli get animation-speed factor)
    timeout 90 sulfur animation-speed/factor=0.5 >>"$out/app.log" 2>&1 &
    app=$!
    sleep 5
    shot window-1-waiting
    xdotool key ctrl+Return && sleep 2 && shot window-2-review
    check "reviewing without applying" "$before" "$(sulfur-cli get animation-speed factor)"
    xdotool key ctrl+Return && sleep 3 && shot window-3-applied
    check applying 0.5 "$(sulfur-cli get animation-speed factor)"
    xdotool key ctrl+z && sleep 3 && shot window-4-undone
    check undo "$before" "$(sulfur-cli get animation-speed factor)"
    kill $app
    wait $app 2>/dev/null
    # Deleting for good has to ask first, so pressing Run once mustn't delete anything.
    recent=~/.local/share/RecentDocuments/keep.desktop
    mkdir -p "$(dirname "$recent")" && touch "$recent"
    timeout 60 sulfur recent-files >>"$out/app.log" 2>&1 &
    app=$!
    sleep 5
    xdotool mousemove 1240 339 click 1 && sleep 2 && shot window-5-asks-first
    check "asking before deleting" yes "$([ -e "$recent" ] && echo yes)"
    kill $app
fi
[ -e "$out/app.log" ] && sort "$out/app.log" | uniq -c | sort -rn | head -40

python3 "$here/live.py" "$kind" "$out/results.json" "$3"
code=$?
[ -e "$out/app-failed" ] && code=1
exit $code
