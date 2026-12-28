#!/usr/bin/env bash
# Build a native Rust package.
set -euo pipefail
cd "$(dirname "$0")/.."

TOP="${RPM_TOPDIR:-$HOME/rpmbuild}"
STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT
PKG="whatsapp-2.0.0~alpha.1"
mkdir -p "$STAGE/$PKG/data" "$TOP/SOURCES" "$TOP/RPMS/$(uname -m)" "$TOP/SRPMS"

cp -r src Cargo.toml Cargo.lock LICENSE README.md "$STAGE/$PKG/"
mkdir -p "$STAGE/$PKG/.cargo"
cargo vendor --locked "$STAGE/$PKG/vendor" | sed "s|$STAGE/$PKG/vendor|vendor|g" > "$STAGE/$PKG/.cargo/config.toml"
cp data/com.whatsapp.desktop \
   data/com.whatsapp.desktop.metainfo.xml \
   data/com.whatsapp.desktop.svg \
   data/com.whatsapp.desktop-symbolic.svg \
   data/com.whatsapp.desktop.png \
   "$STAGE/$PKG/data/"

tar -czf "$TOP/SOURCES/$PKG.tar.gz" -C "$STAGE" "$PKG"

rpmbuild -bb packaging/whatsapp.spec \
    --define "_topdir $TOP" --define "_tmppath $STAGE"

echo
echo "Built:"
ls -1 "$TOP/RPMS/$(uname -m)"/whatsapp-*.rpm
echo
echo "Install with:  sudo dnf install $TOP/RPMS/$(uname -m)/whatsapp-2.0.0~alpha.1-*.rpm"
