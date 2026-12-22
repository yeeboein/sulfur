#!/bin/sh
# Builds a package for the distro it runs on, into ./dist.
set -eu
cd "$(dirname "$0")/.."
root=$(pwd)
mkdir -p dist
work=$(mktemp -d)
. /etc/os-release
case " $ID ${ID_LIKE:-} " in
*" arch "*)
    cp packaging/arch/PKGBUILD "$work"
    # Build this checkout rather than what's on GitHub.
    sed -i "s|git+\$url.git|sulfur::git+file://$root|" "$work/PKGBUILD"
    (cd "$work" && makepkg --nodeps --noconfirm)
    cp "$work"/*.pkg.tar.zst dist/ ;;
*" fedora "*)
    git archive --prefix=sulfur-0.1.0/ -o "$work/sulfur-0.1.0.tar.gz" HEAD
    rpmbuild -bb --define "_sourcedir $work" --define "_topdir $work/rpm" packaging/fedora/sulfur.spec
    cp "$work"/rpm/RPMS/*/*.rpm dist/ ;;
*)
    git archive --prefix=sulfur/ HEAD | tar -x -C "$work"
    cp -r packaging/debian "$work/sulfur/debian"
    chmod +x "$work/sulfur/debian/rules"
    (cd "$work/sulfur" && dpkg-buildpackage -b -us -uc)
    cp "$work"/*.deb dist/ ;;
esac
ls -l dist
