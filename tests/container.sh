#!/bin/sh
# What CI runs inside each distro's container: setup, package, session wayland|x11, or script.
set -eu
. /etc/os-release
as_tester() { runuser -u tester -- env HOME=/home/tester CARGO_HOME=/home/tester/.cargo "$@"; }

case "$1" in
setup)
    case "$ID" in
    arch)
        pacman -Syu --noconfirm --needed git base-devel python plasma-workspace plasma-desktop kwin breeze spectacle konsole dolphin xorg-xwayland \
            imagemagick zsh fish ttf-dejavu ttf-hack mesa glib2 papirus-icon-theme gsettings-desktop-schemas adwaita-cursors plasma-integration \
            kdeplasma-addons power-profiles-daemon python-gobject firefox kate alacritty oxygen kmail thunderbird ;;
    fedora)
        dnf -y install --setopt=install_weak_deps=False git rpm-build python3 plasma-workspace plasma-desktop kwin plasma-breeze spectacle konsole dolphin \
            xorg-x11-server-Xwayland ImageMagick zsh fish dejavu-sans-fonts dejavu-sans-mono-fonts mesa-dri-drivers mesa-libgbm mesa-libEGL glib2 papirus-icon-theme \
            gsettings-desktop-schemas adwaita-cursor-theme plasma-integration kf6-kconfig util-linux dbus-daemon procps-ng glibc-locale-source \
            kdeplasma-addons power-profiles-daemon firefox kate alacritty glibc-langpack-de glibc-langpack-en ;;
    debian)
        apt-get update
        DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends git ca-certificates build-essential debhelper devscripts python3 \
            plasma-workspace plasma-desktop kwin-wayland kwin-x11 kwin-style-breeze breeze kde-spectacle konsole dolphin xvfb xwayland imagemagick zsh fish \
            fonts-dejavu fonts-hack libgl1-mesa-dri libegl1 libglib2.0-bin papirus-icon-theme gsettings-desktop-schemas adwaita-icon-theme plasma-integration \
            libkf6config-bin dbus-x11 dbus-daemon locales kwin-addons plasma-widgets-addons power-profiles-daemon firefox-esr kate arc-kde xdotool foot thunderbird ;;
    esac
    deps=$(sh packaging/deps.sh)
    # shellcheck disable=SC2086 # a list of package names
    case "$ID" in
    arch) pacman -S --noconfirm --needed $deps ;;
    fedora) dnf -y install $deps ;;
    debian) DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends $deps ;;
    esac
    if [ -e /etc/locale.gen ]; then
        printf 'en_GB.UTF-8 UTF-8\nde_DE.UTF-8 UTF-8\n' >>/etc/locale.gen
        locale-gen
    fi
    # Containers can't raise priorities the way KWin's file capability asks for.
    command -v setcap >/dev/null && setcap -r /usr/bin/kwin_wayland 2>/dev/null || true
    mkdir -p /tmp/.X11-unix && chmod 1777 /tmp/.X11-unix
    useradd -m tester
    chown -R tester /home/tester /work
    as_tester git config --global --add safe.directory '*' ;;
package)
    as_tester sh packaging/build.sh
    case "$ID" in
    arch) pacman -U --noconfirm dist/*.pkg.tar.zst ;;
    fedora) dnf -y install dist/*.rpm ;;
    debian) apt-get install -y ./dist/*.deb ;;
    esac
    sulfur-cli --version ;;
script)
    # A bare image, as a new user would have. `yes` answers the package manager.
    case "$ID" in
    arch) pacman -Sy --noconfirm archlinux-keyring && pacman -Su --noconfirm ;;
    debian) apt-get update ;;
    esac
    export SULFUR_ALLOW_ROOT=1 DEBIAN_FRONTEND=noninteractive
    yes | ./install.sh
    sulfur-cli --version
    if ldd /usr/bin/sulfur | grep 'not found'; then exit 1; fi
    # Opens without a display; a missing QML module or library would stop it.
    code=0
    QT_QPA_PLATFORM=offscreen timeout 15 sulfur >/tmp/sulfur.log 2>&1 || code=$?
    cat /tmp/sulfur.log
    [ "$code" = 124 ] || { echo "sulfur stopped by itself with code $code"; exit 1; }
    if grep 'is not installed' /tmp/sulfur.log; then exit 1; fi
    ./install.sh --uninstall
    left=$(find / -xdev -path /work -prune -o -path /proc -prune -o -path /root -prune -o -path /tmp -prune -o -iname '*sulfur*' -print)
    [ -z "$left" ] || { echo "left behind: $left"; exit 1; } ;;
session)
    as_tester bash tests/session.sh "$2" "results/$2" ;;
esac
