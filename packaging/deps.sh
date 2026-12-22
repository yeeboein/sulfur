#!/bin/sh
# Prints the packages needed to build and run Sulfur on this distro.
. /etc/os-release
case " $ID ${ID_LIKE:-} " in
*" arch "*)
    echo rust gcc lld pkgconf qt6-base qt6-declarative kcolorscheme kconfig kguiaddons kirigami kdeclarative qqc2-desktop-style polkit ;;
*" fedora "*)
    echo cargo rust gcc-c++ lld qt6-qtbase-devel qt6-qtdeclarative-devel kf6-kcolorscheme-devel kf6-kconfig-devel kf6-kguiaddons-devel \
        kf6-kirigami kf6-kdeclarative kf6-qqc2-desktop-style polkit ;;
*" debian "* | *" ubuntu "*)
    echo cargo rustc g++ lld pkg-config qt6-base-dev qt6-declarative-dev libkf6colorscheme-dev libkf6config-dev libkf6guiaddons-dev \
        qml6-module-org-kde-kirigami qml6-module-org-kde-kquickcontrols qml6-module-org-kde-desktop qml6-module-qtquick-controls \
        qml6-module-qtquick-dialogs qml6-module-qtquick-layouts pkexec polkitd ;;
*)
    echo "Sulfur doesn't know the package names for $ID. See the README for what it needs." >&2
    exit 1 ;;
esac
