#!/usr/bin/env bash
# Per-user install to ~/.local (no sudo). Use build-rpm.sh for a system RPM.
set -euo pipefail
cd "$(dirname "$0")"

cargo build --locked --release
# Keep the terminal command and GNOME launcher on the same backend.
desktop=data/com.whatsapp.desktop
if /usr/bin/env python3 -c 'import gi
for name, version in [("Gtk", "4.0"), ("Adw", "1"), ("WebKit", "6.0")]:
    gi.require_version(name, version)
from gi.repository import Gtk, Adw, WebKit' 2>/dev/null; then
    install -Dm755 target/release/whatsapp "$HOME/.local/bin/whatsapp-chrome"
    install -Dm755 legacy/whatsapp "$HOME/.local/bin/whatsapp"
    ln -sfn whatsapp "$HOME/.local/bin/whatsapp-gtk"
    desktop=legacy/com.whatsapp.desktop
else
    echo "GTK runtime unavailable. Using the Chromium desktop window." >&2
    install -Dm755 target/release/whatsapp "$HOME/.local/bin/whatsapp"
fi
install -Dm644 "$desktop" \
    "$HOME/.local/share/applications/com.whatsapp.desktop"
install -Dm644 data/com.whatsapp.desktop.svg \
    "$HOME/.local/share/icons/hicolor/scalable/apps/com.whatsapp.desktop.svg"
install -Dm644 data/com.whatsapp.desktop-symbolic.svg \
    "$HOME/.local/share/icons/hicolor/scalable/apps/com.whatsapp.desktop-symbolic.svg"
install -Dm644 data/com.whatsapp.desktop.png \
    "$HOME/.local/share/icons/hicolor/256x256/apps/com.whatsapp.desktop.png"
install -Dm644 data/com.whatsapp.desktop.metainfo.xml \
    "$HOME/.local/share/metainfo/com.whatsapp.desktop.metainfo.xml"

update-desktop-database "$HOME/.local/share/applications" 2>/dev/null || true
gtk-update-icon-cache -f -t "$HOME/.local/share/icons/hicolor" 2>/dev/null || true

echo "Installed. Launch with:  whatsapp   (or find 'WhatsApp' in Activities)"
