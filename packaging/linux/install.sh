#!/bin/sh
# Installs DeskFur for the current user (no sudo): ~/.local/bin/deskfur, a menu entry and
# its icon. Run it from the unpacked folder. To remove DeskFur, run it with --uninstall.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
bin="$HOME/.local/bin"
apps="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
icons="${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/256x256/apps"
if [ "${1:-}" = "--uninstall" ]; then
  rm -f "$bin/deskfur" "$apps/deskfur.desktop" "$icons/deskfur.png"
  echo "DeskFur removed. Your settings stay in ~/.config/deskfur."
  exit 0
fi
mkdir -p "$bin" "$apps" "$icons"
install -m755 "$here/deskfur" "$bin/deskfur"
install -m644 "$here/deskfur.png" "$icons/deskfur.png"
sed "s|^Exec=.*|Exec=$bin/deskfur|" "$here/deskfur.desktop" > "$apps/deskfur.desktop"
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$apps" || true
echo "DeskFur is installed. Start it from your app menu, or run: $bin/deskfur"
