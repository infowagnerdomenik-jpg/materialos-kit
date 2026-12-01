#!/bin/sh
# Linux (development): builds the catalog app and adds it to the start menu of your own user (no root).
#   tools/install-linux.sh            build + add
#   tools/install-linux.sh --remove   remove the entry again
#
# For KDE to show it properly (taken over from the Qt calculator): the desktop file is named after the app's id
# (the app tells Qt the same name: setDesktopFileName), StartupWMClass is the id, the round icon goes to
# hicolor/scalable/apps/<id>.svg, then KDE's menu cache is rebuilt (kbuildsycoca6).
set -e
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BUILD="$ROOT/build"
APPS="$HOME/.local/share/applications"
ICONS="$HOME/.local/share/icons/hicolor/scalable/apps"
QT="${QT_ROOT:-$HOME/Qt/6.12.1}"
export PATH="$HOME/.cargo/bin:$PATH"

cmake -S "$ROOT" -B "$BUILD" -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_PREFIX_PATH="$QT/gcc_64" > /dev/null
CONFIG="$BUILD/app/catalog_config/config.cmake"
value() { sed -n "s/^set($1 \"\(.*\)\")/\1/p" "$CONFIG"; }
ID=$(value M3E_CONFIG_APP_ID)
NAME=$(value M3E_CONFIG_APP_NAME)

if [ "$1" = "--remove" ]; then
    rm -f "$APPS/$ID.desktop" "$ICONS/$ID.svg"
    command -v kbuildsycoca6 >/dev/null && kbuildsycoca6 >/dev/null 2>&1 || true
    echo "Removed: $NAME ($ID)"
    exit 0
fi

cmake --build "$BUILD"
mkdir -p "$APPS" "$ICONS"
if [ -f "$BUILD/app/catalog_config/icon/desktop.svg" ]; then
    cp "$BUILD/app/catalog_config/icon/desktop.svg" "$ICONS/$ID.svg"
fi
cat > "$APPS/$ID.desktop" <<ENTRY
[Desktop Entry]
Type=Application
Name=$NAME
Exec="$BUILD/app/catalog"
Icon=$ID
Terminal=false
Categories=Development;
StartupWMClass=$ID
ENTRY
command -v kbuildsycoca6 >/dev/null && kbuildsycoca6 >/dev/null 2>&1 || true
echo "Added to the start menu: $NAME ($ID)"
