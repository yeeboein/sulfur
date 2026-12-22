# How Sulfur is built

```
 QML pages ──JSON──> Backend (Rust, cxx-qt) ──> sulfur-core ──┬─> your settings files and Plasma's D-Bus
                                                              └─> pkexec sulfur-helper ──> system files
```

| Folder | What it is |
| --- | --- |
| `core/tools/*.toml` | The tools. One file per category. Most new tools need nothing else |
| `core/src/catalog.rs` | Loads and checks the tool files |
| `core/src/target.rs` | Reads and writes one setting, wherever it lives |
| `core/src/engine.rs` | Preview, apply, undo, restore, and the rules for system changes |
| `core/src/program.rs` | Settings that are changed by running a program or need extra steps |
| `core/src/live.rs` | Tells Plasma to reload, over D-Bus |
| `core/src/api.rs` | Everything the window can ask for |
| `core/src/bin/helper.rs` | The only part that runs as root |
| `app/` | The Kirigami window. It has no settings logic |
| `data/kde-schema.json` | Every setting KDE publishes, and which versions have it. Made by `scripts/update_schema.py` |
| `tests/` | Checks run inside a real Plasma session |

## Adding a tool

Add an entry to a file in `core/tools`:

```toml
[[tool]]
id = "edge-snapping"
name = "Edge snapping"
summary = "How close a window gets before it snaps"
icon = "window"
keywords = ["magnet"]
options = [
  { id = "distance", label = "Distance", kind = "int", min = 0, max = 100, unit = "px", target = "kconfig:kwinrc#Windows#BorderSnapZone", default = "10" },
]
```

Then run `cargo test -p sulfur-core`. The tests check that KDE really has that setting, that the default matches KDE's, that nothing else changes it already, and that applying and undoing it leaves no trace.

Kinds: `bool`, `int`, `float`, `enum`, `color`, `font`, `text`, `path`, `dynamic` (a list of what's installed), `keys` and `action`.

Targets:

| Target | Changes |
| --- | --- |
| `kconfig:file#Group/Subgroup#Key` | A KDE config file |
| `applet:plugin#Group#key`, `panel:property`, `desktop:Group#key`, `wallpaper:plugin#Group#key` | The running Plasma shell |
| `shortcut:component#action` | A global shortcut |
| `konsole:Group#Key` | Your Konsole profile |
| `shell:id`, `env:NAME`, `fontconfig:property`, `gsettings:schema#key` | Shells, environment, font rendering, GTK apps |
| `sys:shell\|ini\|sysctl:/path#key`, `unit:name` | System files and services, as root |
| `program:name`, `action:name` | Code in `program.rs` or `action.rs` |

Tools marked `risk = "caution"` need a `warning`. `risk = "danger"` also needs `recovery` steps that work without Sulfur.

## Safety rules

1. Every value is checked before anything is written.
2. The old value and a copy of the file are saved first. If one change in a batch fails, the whole batch is rolled back.
3. Files are replaced in one step, so a crash can't leave half a file.
4. Undo restores values, not whole files, so it keeps changes other apps made in between.
5. The root helper takes only option names from its own built-in list and checks every value again. It can't be asked to write an arbitrary file or run an arbitrary command.
6. Profiles never contain system settings, and commands inside an imported profile need separate agreement.
