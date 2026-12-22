<p align="center"><img src="packaging/io.github.yeeboein.sulfur.svg" width="96" alt=""></p>
<h1 align="center">Sulfur</h1>
<p align="center">Customise your whole KDE Plasma desktop from one app, with preview and undo.</p>

Sulfur has 142 tools with 567 options, covering things Plasma spreads over dozens of settings pages, and many it only keeps in config files.

It's named after the element that takes more forms than any other.

| | |
| --- | --- |
| ![Home page with suggested tools](docs/screenshots/home.png) | ![The Looks category in dark mode](docs/screenshots/looks-dark.png) |
| ![Title bar settings with a live preview](docs/screenshots/title-bar-dark.png) | ![Reviewing a change before applying it](docs/screenshots/review.png) |

## What you can change

| | |
| --- | --- |
| **Look** | Global themes, colours, accent, icons, cursors, fonts, font rendering, Plasma style, wallpaper and slideshows |
| **Windows** | Title bars, buttons, shadows, snapping, focus, placement, tiling, Alt+Tab, virtual desktops |
| **Effects** | Blur, wobbly windows, open, close and minimise animations, desktop switching, dimming, zoom and more |
| **Panels** | Size, position, floating, hiding, transparency, task bar, launcher, clock, tray |
| **Input** | Mouse, touchpad, key repeat, Caps Lock remapping, shortcuts, accessibility |
| **Terminal** | Konsole, plus prompt, history, aliases and navigation for bash, zsh and fish |
| **System** | Lock and login screens, boot menu and splash, power, performance, privacy, services, logs |

[See every tool, and how each was tested](docs/TOOLS.md).

- **Search** everything, browse by category, and keep favourites
- **Keyboard**: Ctrl+F searches, Ctrl+Enter reviews and applies, Ctrl+Z undoes
- **Profiles** save your setup, switch between setups, and share them as a file

## Staying safe

- You see exactly what will change, and where, before anything happens.
- Your old settings are backed up first. Undo any single change, restore one tool's defaults, or put everything back.
- The few buttons that delete something for good, such as clearing clipboard history, ask first.
- If one part of a change fails, all of it is rolled back.
- Risky tools explain the risk first, and anything that could stop your computer starting tells you how to recover without Sulfur.
- Sulfur never runs as root. Only changes to system files ask for your password, through a small helper that accepts nothing but its own list of settings.

## Install

You need Plasma 6. Sulfur is built for Arch, Fedora and Debian 13, and should work on distros based on them that have Rust 1.85 or newer.

```sh
git clone https://github.com/yeeboein/sulfur
cd sulfur
./install.sh
```

This installs what Sulfur needs from your distro, builds it and installs it. To remove it, run `./install.sh --uninstall`.

To build a proper package for your distro instead, run `sh packaging/build.sh` and install the file it puts in `dist`. That needs your distro's packaging tools: `base-devel` on Arch, `rpm-build` on Fedora, or `build-essential debhelper` on Debian.

On other distros, install Rust, a C++ compiler, LLD, Qt 6 (Base and Declarative), KColorScheme, KConfig, KGuiAddons, Kirigami, KDeclarative and qqc2-desktop-style, then run `cargo build --release --workspace` and `sudo sh packaging/install-files.sh`.

## Command line

```sh
sulfur blur                      # open the app at a tool
sulfur blur/strength=8           # and fill in a change, ready to review
sulfur-cli search transparency
sulfur-cli set blur strength 8
sulfur-cli undo
```

## Known limits

- All but 6 options have been tested in virtual Plasma sessions, but **none on a real computer yet**. The [tool list](docs/TOOLS.md) says how far each option was checked. Boot, login screen, touchpad, battery and sleep tools need real hardware to test properly, so be careful with those first.
- Plasma 6.8 has no X11 session. X11 is supported on older Plasma 6 releases.
- The app is in English only.
- Mouse and touchpad settings apply to devices you haven't set up separately in System Settings.
- Options your version of Plasma doesn't have are greyed out.

## Contributing

[How Sulfur is built, and how to add a tool](docs/ARCHITECTURE.md). A new tool is usually a few lines of TOML, and the tests check it against KDE's own list of settings.

## Licence

[GPL-3.0](LICENSE)
