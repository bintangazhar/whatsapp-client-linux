#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -n "${WA_NATIVE_TARGET:-}" ]]; then export CARGO_TARGET_DIR="$WA_NATIVE_TARGET"; fi
cargo build --locked
src="${CARGO_TARGET_DIR:-target}/debug"
dest="$HOME/.local/lib/whatsapp-native"
install -d "$dest/locales"
# Install the matching CEF runtime next to the executable for $ORIGIN.
for file in "$src"/*; do
    [[ -f "$file" ]] || continue
    case "${file##*/}" in
        *.so|*.so.*|*.pak|*.bin|*.json|*.dat|*.txt|LICENSE*) install -m644 "$file" "$dest/" ;;
        chrome-sandbox|chrome_sandbox) install -m755 "$file" "$dest/" ;;
    esac
done
install -m644 "$src"/locales/*.pak "$dest/locales/"
install -m755 "$src/whatsapp-native" "$dest/whatsapp-native"
