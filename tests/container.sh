#!/bin/sh
# What CI runs inside each distro's container: setup, package, or session wayland|x11.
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
session)
    as_tester bash tests/session.sh "$2" "results/$2" ;;
esac
