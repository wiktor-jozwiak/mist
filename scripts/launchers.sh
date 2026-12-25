#!/bin/sh
# The launchers and icons of Mist's own apps (Files, Player, Settings, Photos and the rest) into the user's
# ~/.local/share. native/install.sh and update.sh run it; after unpacking a release by hand, run it once.
# MIST_BIN_DIR: where mist-ui-bin is, the launchers' Exec points there.
set -eu
native=$(cd "$(dirname "$0")/../native" && pwd -P)
bin=${MIST_BIN_DIR:-$HOME/.local/bin}
data=${XDG_DATA_HOME:-$HOME/.local/share}
mkdir -p "$data/applications" "$data/icons/hicolor/scalable/apps"
cp "$native"/assets/icons/hicolor/scalable/apps/mist-*.svg "$data/icons/hicolor/scalable/apps/"
# the path as sed's replacement text: \, & and the separator | taken literally
exe=$(printf '%s\n' "$bin/mist-ui-bin" | sed 's/[\\&|]/\\&/g')
for f in "$native"/dist/applications/*.desktop; do
    sed "s|^Exec=mist-ui-bin|Exec=$exe|" "$f" >"$data/applications/${f##*/}"
done
# the dock's old tiles of these apps are dropped, so it draws the new icons
rm -f "$HOME"/.cache/mist/tiles/mist-*.png
if [ -f "$data/icons/hicolor/icon-theme.cache" ] && command -v gtk-update-icon-cache >/dev/null; then
    gtk-update-icon-cache -q -f -t "$data/icons/hicolor" || :
fi
if command -v update-desktop-database >/dev/null; then update-desktop-database -q "$data/applications" || :; fi
