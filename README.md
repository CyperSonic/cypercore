# Widgets

A Linux desktop widget application written in Rust with GTK4. Early development.

## Features

- Digital, analog and flip clocks that sit on the desktop, below normal windows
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

Rust 1.93 or newer (install with [rustup](https://rustup.rs)) and the GTK4 libraries.

Arch:

    sudo pacman -S --needed base-devel gtk4 gtk4-layer-shell

Fedora:

    sudo dnf install gcc pkgconf-pkg-config gtk4-devel gtk4-layer-shell-devel

Debian 13+ / Ubuntu 25.04+:

    sudo apt install build-essential pkg-config libgtk-4-dev libgtk4-layer-shell-dev

## Build and run

Run from the project folder:

    cargo run --release

Quit from the right-click menu. Run the tests with `cargo test`.

## Installation

### Arch Linux /  Linux

Install the dependencies:

```bash
sudo pacman -S --needed base-devel git rustup gtk4 gtk4-layer-shell
```

Set Rust stable as the default toolchain:

```bash
rustup default stable
```

Clone the repository:

```bash
git clone https://github.com/harshcodespaces/Widgets.git
cd Widgets
```

Run the installer:

```bash
./install.sh
```


### Start at login

On desktops that support standard autostart (such as KDE Plasma):

    ./install.sh --autostart

On Hyprland, add this to `~/.config/hypr/hyprland.lua`:

    hl.on("hyprland.start", function()
        hl.exec_cmd(os.getenv("HOME") .. "/.local/bin/desktop-widgets")
    end)

On Sway, add this to `~/.config/sway/config`:

    exec ~/.local/bin/desktop-widgets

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

More widget types, multi-monitor support,
X11, autostart, packaging.

## License

[MIT](LICENSE)