#!/usr/bin/env bash
# Build a native Debian package with Cargo and dpkg-deb.
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION="2.0.0~alpha.1"
case "$(uname -m)" in
    x86_64) ARCH=amd64 ;;
    aarch64) ARCH=arm64 ;;
    *) echo "Unsupported build host" >&2; exit 1 ;;
esac
[[ "${1:-$ARCH}" == "$ARCH" ]] || { echo "Build on a $1 host" >&2; exit 1; }
cargo build --release --locked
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

install -Dm755 target/release/whatsapp "$PKGROOT/usr/bin/whatsapp"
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
Depends: libc6, google-chrome-stable | chromium | chromium-browser, zenity
Maintainer: Bintang Azhar <bintangazhar444@gmail.com>
Homepage: https://github.com/bintangazhar/whatsapp-client-linux
Installed-Size: $SIZE_KB
Description: WhatsApp for Linux (unofficial native client)
 Rust launcher for WhatsApp Web with isolated Chrome or Chromium profiles.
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
