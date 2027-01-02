# Widgets

A Linux desktop widget application written in Rust with GTK4. Early development.

## Features

- Digital and analog clocks that sit on the desktop, below normal windows
- Multiple independent clocks: add and remove from the right-click menu
- Drag anywhere on the screen; lock a clock to prevent moving it
- Settings window: style, theme, size, 12-hour time and date
- Clicks outside the widgets pass through to the desktop
- Positions and settings are saved and restored

## Usage

Drag a clock with the left button. Right-click it for the menu.

## Supported environments

| Environment | Status |
|---|---|
| Hyprland | Dragging confirmed |
| Sway | Dragging, restore, menu and settings tested |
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
| `src/manager.rs` | Creates, updates and removes widgets |
| `src/settings_window.rs` | Settings window |
| `src/desktop.rs` | Layer Shell surface and input region |
| `src/interaction/drag.rs` | Dragging |
| `src/interaction/context_menu.rs` | Right-click menu |
| `src/config.rs` | Settings data and position calculations |
| `src/style.css` | Appearance |
| `src/storage.rs` | Loading and saving settings |
| `src/templt/clock/` | Clock widget |

## Roadmap

Flip and minimal clocks, more widget types, multi-monitor support,
X11, autostart, packaging.

## License

Not chosen yet.