#!/usr/bin/env bash
# Build WhatsApp-1.1.0-x86_64.AppImage.
#
# Bundles: the app, a private copy of Python 3 + PyGObject (gi), the
# GObject-introspection typelibs, and the GTK/libadwaita/WebKitGTK
# shared libraries (collected with ldd). The host glibc/loader are
# used deliberately (standard AppImage practice for matching hosts);
# everything else travels inside the AppImage.
#
# Known limitation: WebKitGTK locates its helper processes
# (WebKitWebProcess etc.) via a compiled-in absolute path
# (/usr/libexec/webkitgtk-6.0/), so the host still needs WebKitGTK 6
# installed for pages to load -- on Fedora Workstation it always is.
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION="1.1.0"
OUT="$PWD/WhatsApp-${VERSION}-x86_64.AppImage"
STAGE="$(mktemp -d)"
APPDIR="$STAGE/AppDir"
trap 'rm -rf "$STAGE"' EXIT
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/lib" "$APPDIR/usr/share/applications"

echo "==> AppDir layout"
cp whatsapp "$APPDIR/usr/bin/whatsapp"
chmod +x "$APPDIR/usr/bin/whatsapp"

# --- Python interpreter (relocatable: prefix = $APPDIR/usr) ---
cp -aL "$(readlink -f "$(command -v python3)")" "$APPDIR/usr/bin/python3"

# --- Python stdlib (pure + arch), minus tests/site-packages/junk ---
for src in /usr/lib/python3.* /usr/lib64/python3.*; do
    [ -d "$src" ] || continue
    mkdir -p "$APPDIR/usr/${src#/usr/}"
    cp -a "$src"/. "$APPDIR/usr/${src#/usr/}/" 2>/dev/null || true
done
PYVER="$(basename "$(dirname "$APPDIR/usr/bin/python3")")"
PYDIR="$(echo "$APPDIR"/usr/lib/python3.* "$APPDIR"/usr/lib64/python3.* | tr ' ' '\n' | head -1)"
echo "    python dir: $PYDIR"
rm -rf "$PYDIR/test" "$PYDIR/idlelib" "$PYDIR/tkinter" "$PYDIR/venv" \
       "$PYDIR/ensurepip" "$PYDIR/site-packages"
find "$APPDIR/usr" -name __pycache__ -type d -prune -exec rm -rf {} + 2>/dev/null || true

# --- PyGObject `gi` package (whichever libdir Fedora put it in) ---
SITE="$PYDIR/site-packages"
mkdir -p "$SITE"
for d in /usr/lib/python3.*/site-packages/gi /usr/lib64/python3.*/site-packages/gi; do
    [ -d "$d" ] || continue
    cp -a "$d" "$SITE/"
done

# --- GObject introspection typelibs ---
mkdir -p "$APPDIR/usr/lib64/girepository-1.0"
cp -a /usr/lib64/girepository-1.0/. "$APPDIR/usr/lib64/girepository-1.0/"

# --- GSettings schemas + gdk-pixbuf loaders (small, helps portability) ---
mkdir -p "$APPDIR/usr/share/glib-2.0"
cp -a /usr/share/glib-2.0/schemas "$APPDIR/usr/share/glib-2.0/" 2>/dev/null || true
cp -a /usr/lib64/gdk-pixbuf-2.0 "$APPDIR/usr/lib/" 2>/dev/null || true

# --- WebKit helper processes (also used if WebKit ever gains relocation) ---
mkdir -p "$APPDIR/usr/libexec/webkitgtk-6.0"
cp -a /usr/libexec/webkitgtk-6.0/. "$APPDIR/usr/libexec/webkitgtk-6.0/" 2>/dev/null || true

echo "==> Collecting shared libraries (ldd, 3 passes)"
collect() {
    local f lib soname dest
    for f in "$@"; do
        [ -e "$f" ] || continue
        ldd "$f" 2>/dev/null | awk '/=>/{print $3} /^\//{print $1}' | sort -u | while read -r lib; do
            case "$lib" in
                */lib{c,dl,m,pthread,rt,util}.so.*|*/ld-linux*.so.*|*/ld64.so.*) continue ;;
            esac
            [ -f "$lib" ] || continue
            soname="$(readelf -d "$lib" 2>/dev/null | awk '/SONAME/{print $NF}' | tr -d '[]')" || soname=""
            [ -n "$soname" ] || soname="$(basename "$lib")"
            dest="$APPDIR/usr/lib/$soname"
            [ -e "$dest" ] || cp -aL "$lib" "$dest" 2>/dev/null || true
        done || true
    done
}
GI_SO="$(find "$SITE/gi" -maxdepth 1 -name '_gi*.so' 2>/dev/null | head -1)"
for i in 1 2 3; do
    collect "$APPDIR/usr/bin/python3" \
            "$APPDIR/usr/libexec/webkitgtk-6.0/WebKitWebProcess" \
            "$APPDIR/usr/libexec/webkitgtk-6.0/WebKitNetworkProcess" \
            ${GI_SO:+"$GI_SO"} "$APPDIR"/usr/lib/*.so*
done
# Explicit seeds for the big GUI libs (in case ldd missed a dlopen-only dep)
for lib in libwebkitgtk-6.0.so.4 libgtk-4.so.1 libadwaita-1.so.0 libgdk_pixbuf-2.0.so.0; do
    [ -f "/usr/lib64/$lib" ] && cp -aL "/usr/lib64/$lib" "$APPDIR/usr/lib/$lib" || true
done
collect "$APPDIR/usr/lib/libwebkitgtk-6.0.so.4 $APPDIR/usr/lib/libgtk-4.so.1"

echo "==> AppRun + desktop entry + icons"
cat > "$APPDIR/AppRun" <<'EOF'
#!/bin/bash
APPDIR="$(dirname "$(readlink -f "$0")")"
export LD_LIBRARY_PATH="$APPDIR/usr/lib:$APPDIR/usr/lib64${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export PYTHONHOME="$APPDIR/usr"
export GI_TYPELIBS="$APPDIR/usr/lib64/girepository-1.0${GI_TYPELIBS:+:$GI_TYPELIBS}"
[ -d "$APPDIR/usr/lib/gdk-pixbuf-2.0/2.10.0/loaders" ] && \
  export GDK_PIXBUF_MODULEDIR="$APPDIR/usr/lib/gdk-pixbuf-2.0/2.10.0/loaders"
[ -d "$APPDIR/usr/share/glib-2.0/schemas" ] && \
  export XDG_DATA_DIRS="$APPDIR/usr/share${XDG_DATA_DIRS:+:$XDG_DATA_DIRS}"
# bwrap-based sandbox helpers do not work inside the AppImage mount
export WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1
# GStreamer plugins (media/calls): use the host's plugin dir if present
[ -d /usr/lib64/gstreamer-1.0 ] && \
  export GST_PLUGIN_PATH="/usr/lib64/gstreamer-1.0${GST_PLUGIN_PATH:+:$GST_PLUGIN_PATH}"
[ -x /usr/libexec/gstreamer-1.0/gst-plugin-scanner ] && \
  export GST_PLUGIN_SCANNER=/usr/libexec/gstreamer-1.0/gst-plugin-scanner
exec "$APPDIR/usr/bin/python3" "$APPDIR/usr/bin/whatsapp" "$@"
EOF
chmod +x "$APPDIR/AppRun"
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
    curl -L --fail -o "$TOOL" \
        "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage"
    chmod +x "$TOOL"
fi
rm -f "$OUT"
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$TOOL" "$APPDIR" "$OUT" >/dev/null
chmod +x "$OUT"
echo
echo "Built: $OUT ($(du -h "$OUT" | cut -f1))"
echo "Run it with:  $OUT"
