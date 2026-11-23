#!/usr/bin/env bash
# Construit une AppImage : ./scripts/build-appimage.sh
set -euo pipefail

cd "$(dirname "$0")/.."
NOM=volets
ARCH="${ARCH:-$(uname -m)}"
BUILD=build
APPDIR="$BUILD/$NOM.AppDir"
TOOL="$BUILD/appimagetool-$ARCH.AppImage"

cargo build --release

rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/bin"
cp "target/release/$NOM" "$APPDIR/usr/bin/$NOM"
cp "packaging/$NOM.desktop" "$APPDIR/$NOM.desktop"
cp "packaging/$NOM.svg" "$APPDIR/$NOM.svg"
ln -sf "usr/bin/$NOM" "$APPDIR/AppRun"

if [ ! -x "$TOOL" ]; then
    mkdir -p "$BUILD"
    curl -L -o "$TOOL" \
        "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-$ARCH.AppImage"
    chmod +x "$TOOL"
fi

# --appimage-extract-and-run : évite d'avoir besoin de FUSE
ARCH="$ARCH" "$TOOL" --appimage-extract-and-run "$APPDIR" "$BUILD/Volets-$ARCH.AppImage"
echo "AppImage créée : $BUILD/Volets-$ARCH.AppImage"
