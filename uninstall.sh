#!/bin/sh
# Remove what install.sh added. Your settings are kept.
set -eu

ID=io.github.harshcodespaces.Widgets
DATA="${XDG_DATA_HOME:-$HOME/.local/share}"
CONFIG="${XDG_CONFIG_HOME:-$HOME/.config}"

rm -f "$HOME/.local/bin/desktop-widgets" \
      "$DATA/applications/$ID.desktop" \
      "$DATA/icons/hicolor/scalable/apps/$ID.svg" \
      "$CONFIG/autostart/$ID.desktop"

echo "Uninstalled. Settings remain in $CONFIG/desktop-widgets"