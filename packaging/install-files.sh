#!/bin/sh
# Copies a finished release build into place. Packages and install.sh both use this.
# Usage: install-files.sh [destdir]
set -eu
cd "$(dirname "$0")/.."
dest="${1:-}"
bin="${CARGO_TARGET_DIR:-target}/release"
id=io.github.yeeboein.sulfur
install -Dm755 "$bin/sulfur" "$dest/usr/bin/sulfur"
install -Dm755 "$bin/sulfur-cli" "$dest/usr/bin/sulfur-cli"
install -Dm755 "$bin/sulfur-helper" "$dest/usr/lib/sulfur/sulfur-helper"
install -Dm644 "packaging/$id.desktop" "$dest/usr/share/applications/$id.desktop"
install -Dm644 "packaging/$id.svg" "$dest/usr/share/icons/hicolor/scalable/apps/$id.svg"
install -Dm644 "packaging/$id.metainfo.xml" "$dest/usr/share/metainfo/$id.metainfo.xml"
install -Dm644 "packaging/$id.policy" "$dest/usr/share/polkit-1/actions/$id.policy"
install -Dm644 LICENSE "$dest/usr/share/licenses/sulfur/LICENSE"
