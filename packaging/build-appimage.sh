#!/usr/bin/env bash
# Package the Rust launcher. Chrome or Chromium runs on the host.
set -euo pipefail
cd "$(dirname "$0")/.."

[[ "$(uname -m)" == x86_64 ]] || exit 1
cargo build --release --locked
VERSION="2.0.0"
OUT="$PWD/WhatsApp-${VERSION}-x86_64.AppImage"
STAGE="$(mktemp -d)"
APPDIR="$STAGE/AppDir"
trap 'rm -rf "$STAGE"' EXIT
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/lib" "$APPDIR/usr/share/applications"

echo "==> AppDir layout"
install -Dm755 target/release/whatsapp "$APPDIR/usr/bin/whatsapp"
ln -s usr/bin/whatsapp "$APPDIR/AppRun"
cp data/com.whatsapp.desktop "$APPDIR/"
cp data/com.whatsapp.desktop.svg "$APPDIR/"
cp data/com.whatsapp.desktop.png "$APPDIR/"
cp data/com.whatsapp.desktop.png "$APPDIR/.DirIcon"
cp data/com.whatsapp.desktop "$APPDIR/usr/share/applications/"
mkdir -p "$APPDIR/usr/share/icons/hicolor/scalable/apps" \
         "$APPDIR/usr/share/icons/hicolor/256x256/apps" \
         "$APPDIR/usr/share/metainfo"
cp data/com.whatsapp.desktop.svg "$APPDIR/usr/share/icons/hicolor/scalable/apps/"
cp data/com.whatsapp.desktop-symbolic.svg "$APPDIR/usr/share/icons/hicolor/scalable/apps/"
cp data/com.whatsapp.desktop.png "$APPDIR/usr/share/icons/hicolor/256x256/apps/"
cp data/com.whatsapp.desktop.metainfo.xml "$APPDIR/usr/share/metainfo/"

echo "==> appimagetool"
TOOL="$STAGE/appimagetool-x86_64.AppImage"
if command -v appimagetool >/dev/null 2>&1; then
    TOOL="$(command -v appimagetool)"
else
    # Keep the mutable upstream `continuous` tag from silently changing the
    # build tool. Update this digest deliberately when upgrading appimagetool.
    APPIMAGETOOL_SHA256="e8c1169c4af66c3184d7ee110713d4be04befe671fa358e2c1591ee840553b03"
    curl --location --fail --silent --show-error -o "$TOOL" \
        "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage"
    if ! printf '%s  %s\n' "$APPIMAGETOOL_SHA256" "$TOOL" | sha256sum --check --status; then
        rm -f "$TOOL"
        echo "Downloaded appimagetool does not match the pinned SHA-256" >&2
        exit 1
    fi
    chmod +x "$TOOL"
fi
rm -f "$OUT"
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$TOOL" "$APPDIR" "$OUT" >/dev/null
chmod +x "$OUT"
echo
echo "Built: $OUT ($(du -h "$OUT" | cut -f1))"
echo "Run it with:  $OUT"
