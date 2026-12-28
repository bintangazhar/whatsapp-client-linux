#!/usr/bin/env bash
# Per-user install to ~/.local (no sudo). Use build-rpm.sh for a system RPM.
set -euo pipefail
cd "$(dirname "$0")"

cargo build --locked --release
./native/install.sh
install -Dm755 target/release/whatsapp "$HOME/.local/bin/whatsapp"
if [[ "$(readlink "$HOME/.local/bin/whatsapp-chrome" || true)" == whatsapp ]]; then
    unlink "$HOME/.local/bin/whatsapp-chrome"
    printf '%s\n' '#!/bin/sh' 'exec "$HOME/.local/bin/whatsapp" --chrome "$@"' > "$HOME/.local/bin/whatsapp-chrome"
    chmod +x "$HOME/.local/bin/whatsapp-chrome"
fi
if [[ "$(readlink "$HOME/.local/bin/whatsapp-gtk" || true)" == whatsapp ]]; then
    unlink "$HOME/.local/bin/whatsapp-gtk"
fi
install -Dm644 data/com.whatsapp.desktop \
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
