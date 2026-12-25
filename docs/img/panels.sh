#!/bin/sh
# Rebuilds the README's gallery (docs/img/panels/*.webp), the sheet of small apps (docs/img/apps.webp) and the
# theme sheet (docs/img/themes.webp). Every shot
# is rendered offscreen on a 1920 x 1080 monitor over the forest in the mist wallpaper and cut to the same 16:10 frame
# (1280 x 800) around what it shows, so the README's grid lines up. Demo data, an English session and a demo
# home (a made-up user, demo files): no notifications, clipboard, account or host names.
# Needs mist-ui-bin / mist-wall-bin (or $MIST_UI / $MIST_WALL), ImageMagick, rsvg-convert, poppler.
#   docs/img/panels.sh [outdir]          the gallery; the sheets go to outdir/../{apps,themes}.webp
set -eu
repo=$(cd "$(dirname "$0")/../.." && pwd)
out=${1:-$repo/docs/img/panels}
ui=${MIST_UI:-mist-ui-bin}
wall=${MIST_WALL:-mist-wall-bin}
w=$(mktemp -d)
trap 'rm -rf "$w"' EXIT
h=$w/home
mkdir -p "$out" "$h/.cache/mist/thumbs" "$h/.config/mist" "$h/.config/quickshell" "$h/.local/share/fonts" \
    "$h/.local/share/applications" "$h/Desktop" "$h/Documents" "$h/Downloads" "$h/Music" "$h/Pictures" "$h/Videos"
cp "$repo"/docs/demo/weather.json "$repo"/docs/demo/garmin.json "$repo"/docs/demo/running.json "$h/.cache/mist/"
cp "$repo/docs/demo/widgets.json" "$h/.config/mist/"
echo '{"welcomed": true}' >"$h/.config/mist/settings.json" # no first-start welcome in the Settings shot
ln -s "$repo" "$h/.config/quickshell/mist"
[ -d "$HOME/.local/share/fonts/SF-Pro" ] && ln -s "$HOME/.local/share/fonts/SF-Pro" "$h/.local/share/fonts/SF-Pro"
# Mist's own apps and their icons (installed by native/install.sh), demo favourites in Start
for e in mist-files mist-player mist-settings; do
    [ -f "$HOME/.local/share/applications/$e.desktop" ] && ln -sf "$HOME/.local/share/applications/$e.desktop" "$h/.local/share/applications/"
done
[ -d "$HOME/.local/share/icons" ] && ln -sfn "$HOME/.local/share/icons" "$h/.local/share/icons"
echo '{"pinned": ["firefox", "mist-files", "kitty", "spotify", "libreoffice-writer", "libreoffice-calc", "org.gnome.Calculator", "mist-player", "mist-settings", "com.github.wwmm.easyeffects", "mpv", "Alacritty"]}' >"$h/.config/mist/start.json"
for f in "Q3 report.pdf:180000" "Budget 2026.ods:42000" "Notes.md:2100" "Slides.odp:950000" "Invoice 0412.pdf:61000" \
    "Reading list.txt:900" "Logo.svg:12000" "Contract draft.odt:31000"; do
    head -c "${f##*:}" /dev/zero >"$h/Documents/${f%:*}"
done
export LANG=en_US.UTF-8 MIST_LANG=en USER=alex HOME="$h"

"$wall" --png "$w/bg.ppm" mist 1920 1080 >/dev/null 2>&1
"$wall" --png "$w/thumb.ppm" mist 640 360 >/dev/null 2>&1
magick "$w/thumb.ppm" "$h/.cache/mist/thumbs/live_mist.png"
echo '{"live": "mist"}' >"$h/.config/mist/wallpaper.json"
# Hyprland's blur under the glass (layer rule ignore_alpha 0.25; blur size 5, 3 passes ~ a 18 px gaussian, its
# default brightness 0.82 / contrast 0.89)
magick "$w/bg.ppm" -blur 0x18 -brightness-contrast -8x-6 "$w/bgblur.png"

# <full 1920x1080 png> <WxH+X+Y of what it shows> <out.webp>: a 16:10 frame around it ($PAD times what it
# needs, a quarter more by default, inside the monitor), 1280 x 800, rounded corners
frame() {
    set -- "$1" $(echo "$2" | sed -E 's/([0-9]+)x([0-9]+)\+([0-9]+)\+([0-9]+)/\1 \2 \3 \4/') "$3"
    geo=$(awk -v w="$2" -v h="$3" -v x="$4" -v y="$5" -v p="${PAD:-1.25}" 'BEGIN {
        fw = w * p; if (h * p * 1.6 > fw) fw = h * p * 1.6
        if (fw < 760) fw = 760; if (fw > 1728) fw = 1728; fh = fw / 1.6
        fx = x + w / 2 - fw / 2; fy = y + h / 2 - fh / 2
        if (fx < 0) fx = 0; if (fy < 0) fy = 0; if (fx + fw > 1920) fx = 1920 - fw; if (fy + fh > 1080) fy = 1080 - fh
        printf "%dx%d+%d+%d", fw, fh, fx, fy }')
    magick "$1" -crop "$geo" +repage -resize 1280x800! \
        \( +clone -alpha extract -fill black -colorize 100 -fill white -draw "roundrectangle 0,0 1279,799 22,22" \) \
        -alpha off -compose CopyOpacity -composite -strip -quality 90 "$6"
    echo "$6"
}

# <panel> [query]: a popup of the shell (alpha over $TH % counts as drawn, 3 by default)
shot() {
    f=$w/${1%%:*} # the file without the page (ImageMagick reads "settings:desk.png" as a format prefix)
    "$ui" --pane-png "$1" 1920 1080 "$f.png" ${2:+"$2"} >/dev/null 2>&1
    g=$(magick "$f.png" -alpha extract -threshold "${TH:-3}%" -format '%@' info:)
    magick "$w/bg.ppm" "$w/bgblur.png" \( "$f.png" -alpha extract -threshold 25% \) -composite "$f.png" -composite "$f.full.png"
    frame "$f.full.png" "$g" "$out/${1%%:*}.webp"
}

# <name> <window png>: an app window in the middle of the monitor, with a soft shadow
win() {
    ww=$(magick identify -format %w "$2"); wh=$(magick identify -format %h "$2")
    magick "$w/bg.ppm" \( "$2" \( +clone -background black -shadow 45x18+0+10 \) +swap -background none -layers merge +repage \) \
        -gravity center -compose over -composite "$w/$1.full.png"
    PAD=1.1 frame "$w/$1.full.png" "${ww}x${wh}+$(((1920 - ww) / 2))+$(((1080 - wh) / 2))" "$out/$1.webp"
}

shot spotlight "128*42"
shot control
shot calendar
shot emoji
TH=50 shot start # over its own dimmed screen

"$ui" settings --png "$w/settings.png" desktop 1100x690 >/dev/null 2>&1
win settings "$w/settings.png"
"$ui" files --png "$w/files.png" "$h/Documents" 1100x690 >/dev/null 2>&1
win files "$w/files.png"
# the player's controls over a frame of the aurora lake wallpaper (the video plane is under the window)
"$ui" player --png "$w/player.png" video 1100x690 >/dev/null 2>&1
"$wall" --png "$w/frame.ppm" auroralake 1100 690 >/dev/null 2>&1
magick "$w/frame.ppm" "$w/player.png" -composite \
    \( +clone -alpha extract -fill black -colorize 100 -fill white -draw "roundrectangle 0,0 1099,689 12,12" \) \
    -alpha off -compose CopyOpacity -composite "$w/player-f.png"
win player "$w/player-f.png"

# the small apps, three to a row, each scaled into the same box: demo pictures (live scenes), a demo page and note
"$wall" --png "$w/koi.ppm" koi 1600 1000 >/dev/null 2>&1
magick "$w/koi.ppm" -quality 92 "$h/Pictures/Koi pond.jpg"
magick "$w/frame.ppm" "$h/Pictures/Lake.png"
rsvg-convert -f pdf -o "$h/Documents/Autumn report.pdf" "$repo/docs/demo/page.svg"
printf 'Trip to the mountains\n\n- tickets for the morning train\n- headlamp and a spare battery\n- maps saved offline\n\nThe hut serves dinner until seven.\nCall ahead if we are late.\n' >"$h/Documents/Trip.txt"
"$ui" view --png "$w/a0.png" photos "$h/Pictures/Koi pond.jpg" >/dev/null 2>&1
"$ui" view --png "$w/a1.png" markup marks=demo "$h/Pictures/Lake.png" >/dev/null 2>&1
"$ui" view --png "$w/a2.png" docs "$h/Documents/Autumn report.pdf" >/dev/null 2>&1
"$ui" notes --png "$w/a3.png" "$h/Documents/Trip.txt" >/dev/null 2>&1
"$ui" clock --png "$w/a4.png" >/dev/null 2>&1
"$ui" calculator --png "$w/a5.png" "128×42+7" sci >/dev/null 2>&1
font=$(fc-match -f '%{file}' 'SF Pro Text:style=Medium')
i=0
set --
for t in "Mist Photos" "Mist Markup" "Mist Documents" "Mist Notes" "Mist Clock" "Mist Calculator"; do
    magick "$w/a$i.png" -resize 520x360 "$w/t.png"
    tw=$(magick identify -format %w "$w/t.png"); th=$(magick identify -format %h "$w/t.png")
    magick "$w/t.png" \( +clone -alpha extract -fill black -colorize 100 -fill white -draw "roundrectangle 0,0 $((tw - 1)),$((th - 1)) 12,12" \) \
        -alpha off -compose CopyOpacity -composite -compose over -background none -gravity center -extent 520x360 \
        -gravity north -extent 520x408 -font "$font" -pointsize 24 -fill '#8d93a5' -gravity south -annotate +0+8 "$t" "$w/ap-$i.png"
    set -- "$@" "$w/ap-$i.png"
    i=$((i + 1))
done
magick montage "$@" -background none -geometry +8+8 -tile 3x "$w/apps.png"
magick "$w/apps.png" -resize 1600x -strip -quality 90 "$out/../apps.webp"
echo "$out/../apps.webp"

# the theme sheet: the Settings window (surfaces and accent of each theme), four to a row
i=0
set --
for t in "mist:Mist" "catppuccin:Catppuccin" "nord:Nord" "gruvbox:Gruvbox" "tokyonight:Tokyo Night" "rosepine:Rosé Pine" "dracula:Dracula"; do
    MIST_THEME=${t%%:*} "$ui" settings --png "$w/t.png" personalization 1100x690 >/dev/null 2>&1
    magick "$w/t.png" -resize 620x389! \
        \( +clone -alpha extract -fill black -colorize 100 -fill white -draw "roundrectangle 0,0 619,388 12,12" \) \
        -alpha off -compose CopyOpacity -composite -compose over -background none -gravity north -extent 620x441 \
        -font "$font" -pointsize 28 -fill '#8d93a5' -gravity south -annotate +0+6 "${t#*:}" "$w/th-$i.png"
    set -- "$@" "$w/th-$i.png"
    i=$((i + 1))
done
magick montage "$@" -background none -geometry +10+10 -tile 4x "$w/sheet.png"
magick "$w/sheet.png" -resize 1600x -strip -quality 90 "$out/../themes.webp"
echo "$out/../themes.webp"
