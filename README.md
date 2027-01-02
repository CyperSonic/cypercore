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
| KDE (KWin 5.27) | Start, dragging, saving and menu tested; full Plasma session and Plasma 6 untested |
| Other Wayland compositors with Layer Shell | Expected to work, untested |
| GNOME on Wayland | Not supported (no Layer Shell) |
| X11 | Not supported yet |

## Installation

You need a Wayland desktop with Layer Shell (see the table above) and
Rust 1.93 or newer.

### 1. Install the libraries and tools

Arch and Arch-based distros:

    sudo pacman -S --needed base-devel git rustup gtk4 gtk4-layer-shell
    rustup default stable

Fedora:

    sudo dnf install git gcc pkgconf-pkg-config gtk4-devel gtk4-layer-shell-devel

Debian 13+ and Ubuntu 25.04+:

    sudo apt install git curl build-essential pkg-config libgtk-4-dev libgtk4-layer-shell-dev

On Fedora, Debian and Ubuntu, also install Rust with [rustup](https://rustup.rs),
then open a new terminal.

### 2. Download and install

    git clone https://github.com/harshcodespaces/Widgets.git
    cd Widgets
    ./install.sh

This installs for your user only, without `sudo`. The first build takes a
few minutes.

### 3. Open it

Open **Desktop Widgets** from your app launcher. The clock appears on the
desktop, behind your windows. Drag it to move it, and right-click it for the
menu, including **Quit**.

### Update

    cd Widgets
    git pull
    ./install.sh

Then quit the app and open it again.

### Uninstall

    ./uninstall.sh

Your settings are kept.

### Start at login

KDE Plasma (standard autostart):

    ./install.sh --autostart

Hyprland, in `~/.config/hypr/hyprland.lua`:

    hl.on("hyprland.start", function()
        hl.exec_cmd("~/.local/bin/desktop-widgets")
    end)

Sway, in `~/.config/sway/config`:

    exec ~/.local/bin/desktop-widgets

## Development

    cargo run
    cargo test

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