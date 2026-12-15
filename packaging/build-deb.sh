#!/usr/bin/env bash
# Build whatsapp_1.0.0_<arch>.deb for Debian/Ubuntu-family distributions.
# Usage: build-deb.sh [amd64|arm64|armhf|...]   (default: amd64)
# The package contents are architecture-independent (Python script plus
# data files), so any Debian architecture can be built on any host.
# Requires dpkg-deb (Debian/Ubuntu: apt install dpkg-dev; Fedora: dnf install dpkg).
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION="1.0.0"
ARCH="${1:-amd64}"
OUT="$PWD/whatsapp_${VERSION}_${ARCH}.deb"
STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT
PKGROOT="$STAGE/pkg"
mkdir -p "$PKGROOT/DEBIAN" \
         "$PKGROOT/usr/bin" \
         "$PKGROOT/usr/share/applications" \
         "$PKGROOT/usr/share/metainfo" \
         "$PKGROOT/usr/share/icons/hicolor/scalable/apps" \
         "$PKGROOT/usr/share/icons/hicolor/256x256/apps" \
         "$PKGROOT/usr/share/doc/whatsapp"

install -Dm755 whatsapp "$PKGROOT/usr/bin/whatsapp"
install -Dm644 data/com.whatsapp.desktop \
    "$PKGROOT/usr/share/applications/com.whatsapp.desktop"
install -Dm644 data/com.whatsapp.desktop.metainfo.xml \
    "$PKGROOT/usr/share/metainfo/com.whatsapp.desktop.metainfo.xml"
install -Dm644 data/com.whatsapp.desktop.svg \
    "$PKGROOT/usr/share/icons/hicolor/scalable/apps/com.whatsapp.desktop.svg"
install -Dm644 data/com.whatsapp.desktop-symbolic.svg \
    "$PKGROOT/usr/share/icons/hicolor/scalable/apps/com.whatsapp.desktop-symbolic.svg"
install -Dm644 data/com.whatsapp.desktop.png \
    "$PKGROOT/usr/share/icons/hicolor/256x256/apps/com.whatsapp.desktop.png"
install -Dm644 README.md "$PKGROOT/usr/share/doc/whatsapp/README.md"
{
    echo "Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/"
    echo "Upstream-Name: WhatsApp for Linux"
    echo "Source: https://github.com/bintangazhar/whatsapp-client-linux"
    echo "License: MIT"
    echo
    echo "Files: *"
    echo "Copyright: 2026 Bintang Azhar"
    echo "License: MIT"
    echo " (see /usr/share/doc/whatsapp/copyright for the full license text)"
} > "$PKGROOT/usr/share/doc/whatsapp/copyright"
cat LICENSE >> "$PKGROOT/usr/share/doc/whatsapp/copyright"

SIZE_KB="$(du -sk "$PKGROOT" | cut -f1)"
cat > "$PKGROOT/DEBIAN/control" <<EOF
Package: whatsapp
Version: $VERSION
Section: net
Priority: optional
Architecture: $ARCH
Depends: python3 (>= 3.11), python3-gi, gir1.2-gtk-4.0, gir1.2-adw-1, gir1.2-webkit2-6.0, gir1.2-gstreamer-1.0, gstreamer1.0-plugins-base, gstreamer1.0-plugins-good, libadwaita-1-0, adwaita-icon-theme
Maintainer: Bintang Azhar <bintangazhar444@gmail.com>
Homepage: https://github.com/bintangazhar/whatsapp-client-linux
Installed-Size: $SIZE_KB
Description: WhatsApp for Linux (unofficial native client)
 A native GTK 4 + libadwaita + WebKitGTK 6 wrapper around WhatsApp Web:
 persistent multi-account logins, system tray, borderless mode, and
 system dark/light support. No Electron, no bundled Chromium.
 .
 This is an unofficial community project, not affiliated with Meta.
EOF
chmod 644 "$PKGROOT/DEBIAN/control"
find "$PKGROOT" -type d -exec chmod 755 {} +

command -v dpkg-deb >/dev/null || {
    echo "dpkg-deb not found. Install it (Debian/Ubuntu: sudo apt install dpkg-dev; Fedora: sudo dnf install dpkg)" >&2
    exit 1
}
rm -f "$OUT"
dpkg-deb --root-owner-group --build "$PKGROOT" "$OUT" >/dev/null
echo "Built: $OUT ($(du -h "$OUT" | cut -f1))"
echo "Install with:  sudo apt install ./$(basename "$OUT")"
