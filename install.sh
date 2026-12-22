#!/bin/sh
# Builds Sulfur from this folder and installs it. Run it as yourself, not with sudo:
# it asks for your password only when it needs to.
#   ./install.sh              build and install
#   ./install.sh --uninstall  remove it (your settings, history and profiles stay)
set -eu
cd "$(dirname "$0")"

if [ "$(id -u)" = 0 ] && [ -z "${SULFUR_ALLOW_ROOT:-}" ]; then
    echo "Please run this without sudo." >&2
    exit 1
fi
as_root() { if [ "$(id -u)" = 0 ]; then "$@"; else sudo "$@"; fi; }

if [ "${1:-}" = --uninstall ]; then
    id=io.github.yeeboein.sulfur
    as_root rm -rf /usr/lib/sulfur /usr/share/licenses/sulfur
    as_root rm -f /usr/bin/sulfur /usr/bin/sulfur-cli "/usr/share/applications/$id.desktop" \
        "/usr/share/icons/hicolor/scalable/apps/$id.svg" "/usr/share/metainfo/$id.metainfo.xml" "/usr/share/polkit-1/actions/$id.policy"
    echo "Sulfur is removed. Changes you made with it are still in place."
    exit 0
fi

deps=$(sh packaging/deps.sh)
echo "Installing what Sulfur needs: $deps"
# shellcheck disable=SC2086 # a list of package names
if command -v pacman >/dev/null; then as_root pacman -S --needed $deps
elif command -v dnf >/dev/null; then as_root dnf install $deps
else as_root apt-get install $deps; fi

cargo build --release --locked --workspace
as_root sh packaging/install-files.sh
echo "Done. Open Sulfur from your app menu, or run: sulfur"
