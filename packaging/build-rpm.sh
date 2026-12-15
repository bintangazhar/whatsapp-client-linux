#!/usr/bin/env bash
# Build whatsapp-1.1.0-1.fc45.noarch.rpm with rpmbuild.
set -euo pipefail
cd "$(dirname "$0")/.."

TOP="$HOME/rpmbuild"
STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT
PKG="whatsapp-1.1.0"
mkdir -p "$STAGE/$PKG/data" "$TOP/SOURCES" "$TOP/RPMS/noarch" "$TOP/SRPMS"

cp whatsapp LICENSE README.md "$STAGE/$PKG/"
cp data/com.whatsapp.desktop \
   data/com.whatsapp.desktop.metainfo.xml \
   data/com.whatsapp.desktop.svg \
   data/com.whatsapp.desktop-symbolic.svg \
   data/com.whatsapp.desktop.png \
   "$STAGE/$PKG/data/"

tar -czf "$TOP/SOURCES/$PKG.tar.gz" -C "$STAGE" "$PKG"

rpmbuild -bb packaging/whatsapp.spec \
    --define "_topdir $TOP"

echo
echo "Built:"
ls -1 "$TOP/RPMS/noarch"/whatsapp-*.noarch.rpm
echo
echo "Install with:  sudo dnf install $TOP/RPMS/noarch/whatsapp-1.1.0-1.fc45.noarch.rpm"
