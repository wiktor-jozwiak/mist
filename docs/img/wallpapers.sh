#!/bin/sh
# Rebuilds docs/img/wallpapers.webp, a sheet of nine live wallpapers. Needs a Wayland compositor (a headless
# mist-comp will do), mist-wall-bin (or $MIST_WALL) and ImageMagick.
#   docs/img/wallpapers.sh [out]
set -eu
repo=$(cd "$(dirname "$0")/../.." && pwd)
out=${1:-$repo/docs/img/wallpapers.webp}
wall=${MIST_WALL:-mist-wall-bin}
w=$(mktemp -d)
trap 'rm -rf "$w"' EXIT
mkdir -p "$w/home/.config/quickshell"
ln -s "$repo" "$w/home/.config/quickshell/mist"
magick -size 800x450 xc:black -fill white -draw "roundrectangle 0,0 799,449 18,18" "$w/mask.png"
set --
for s in ocean castle whales fox koi sakura hole synth mushrooms; do
    HOME=$w/home "$wall" --png "$w/$s.ppm" "$s" 1600 900 >/dev/null 2>&1
    magick "$w/$s.ppm" -resize 800x450 "$w/mask.png" -alpha off -compose CopyOpacity -composite "$w/$s.png"
    set -- "$@" "$w/$s.png"
done
magick montage "$@" -background none -geometry +8+8 -tile 3x "$w/sheet.png"
magick "$w/sheet.png" -resize 1600x -strip -quality 88 "$out"
echo "$out"
