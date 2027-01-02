#!/bin/sh
# Build and install for the current user only (no sudo).
#   ./install.sh              install
#   ./install.sh --autostart  also add a standard autostart entry
set -eu
cd "$(dirname "$0")"

ID=io.github.harshcodespaces.Widgets
BIN="$HOME/.local/bin"
DATA="${XDG_DATA_HOME:-$HOME/.local/share}"
CONFIG="${XDG_CONFIG_HOME:-$HOME/.config}"
ENTRY="$DATA/applications/$ID.desktop"

cargo build --release --locked

install -Dm755 target/release/desktop-widgets "$BIN/desktop-widgets"
install -Dm644 "data/$ID.svg" "$DATA/icons/hicolor/scalable/apps/$ID.svg"

# Write the full path, in case ~/.local/bin is not in the session's PATH.
mkdir -p "$DATA/applications"
sed "s|^Exec=.*|Exec=\"$BIN/desktop-widgets\"|" "data/$ID.desktop" > "$ENTRY"

if [ "${1:-}" = "--autostart" ]; then
    install -Dm644 "$ENTRY" "$CONFIG/autostart/$ID.desktop"
    echo "Autostart entry added. Hyprland and Sway need a line in their own config."
fi

echo "Installed $BIN/desktop-widgets"