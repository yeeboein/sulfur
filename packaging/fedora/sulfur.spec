%global debug_package %{nil}
Name:           sulfur
Version:        0.1.0
Release:        1%{?dist}
Summary:        Customise your whole KDE Plasma desktop, with preview and undo
License:        GPL-3.0-only
URL:            https://github.com/yeeboein/sulfur
Source0:        %{url}/archive/v%{version}/%{name}-%{version}.tar.gz

BuildRequires:  cargo rust gcc-c++ lld qt6-qtbase-devel qt6-qtdeclarative-devel
BuildRequires:  kf6-kcolorscheme-devel kf6-kconfig-devel kf6-kguiaddons-devel
Requires:       plasma-workspace kf6-kirigami kf6-kdeclarative kf6-qqc2-desktop-style polkit

%description
Sulfur brings the settings of your KDE Plasma desktop together in one place.
You see what will change before it does, your settings are backed up first,
and every change can be undone.

# Crates are downloaded while building, so mock and COPR need networking turned on.
%prep
%autosetup

%build
CARGO_TARGET_DIR=target cargo build --release --locked --workspace

%install
CARGO_TARGET_DIR=target sh packaging/install-files.sh %{buildroot}

%files
%license LICENSE
%{_bindir}/sulfur
%{_bindir}/sulfur-cli
%dir %{_prefix}/lib/sulfur
%{_prefix}/lib/sulfur/sulfur-helper
%{_datadir}/applications/io.github.yeeboein.sulfur.desktop
%{_datadir}/icons/hicolor/scalable/apps/io.github.yeeboein.sulfur.svg
%{_datadir}/metainfo/io.github.yeeboein.sulfur.metainfo.xml
%{_datadir}/polkit-1/actions/io.github.yeeboein.sulfur.policy
%{_datadir}/licenses/sulfur/LICENSE

%changelog
* Tue Dec 22 2026 yeeboein <293673435+yeeboein@users.noreply.github.com> - 0.1.0-1
- First release
