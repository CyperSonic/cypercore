# Widgets

A Linux desktop widget application written in Rust with GTK4. Early development.

## Features

- Digital clock that sits on the desktop, below normal windows
- Drag it anywhere on the screen
- Clicks outside the widget pass through to the desktop
- Position is saved and restored

## Supported environments

| Environment | Status |
|---|---|
| Hyprland | Tested |
| Sway | Dragging and restore tested |
| Other Wayland compositors with Layer Shell (e.g. KDE Plasma) | Expected to work, untested |
| GNOME on Wayland | Not supported (no Layer Shell) |
| X11 | Not supported yet |

## Requirements

A recent Rust toolchain (install with [rustup](https://rustup.rs)) and the GTK4 libraries.

Arch:

    sudo pacman -S --needed base-devel gtk4 gtk4-layer-shell

Fedora:

    sudo dnf install gcc pkgconf-pkg-config gtk4-devel gtk4-layer-shell-devel

Debian 13+ / Ubuntu 25.04+:

    sudo apt install build-essential pkg-config libgtk-4-dev libgtk4-layer-shell-dev

## Build and run

Run from the project folder:

    cargo run --release

Stop it with Ctrl+C. Run the tests with `cargo test`.

## Configuration

Settings are saved in `~/.config/desktop-widgets/config.toml`
(or under `$XDG_CONFIG_HOME`). Close the app before editing it.

## Project layout

| File | Job |
|---|---|
| `src/main.rs` | Starts the application |
| `src/desktop.rs` | Layer Shell surface and input region |
| `src/interaction/drag.rs` | Dragging |
| `src/config.rs` | Settings data and position calculations |
| `src/storage.rs` | Loading and saving settings |
| `src/templt/clock/` | Clock widget |

## Roadmap

Multiple widgets, lock and context menu, clock styles and themes,
settings window, more widgets, multi-monitor, X11, packaging.

## License

Not chosen yet.