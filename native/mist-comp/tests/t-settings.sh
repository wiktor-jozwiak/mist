#!/bin/bash
# Settings by hand: a page from the sidebar, a drop-down list (mouse and keys), Escape, the search that opens a
# page at a row; the desktop: free placement by dragging in the preview, a ready-made style, undo. Own HOME and PID namespace, headless mist-comp; the choices are read back from its idle.json and widgets.json.
# SHOT=dir keeps a picture of each step.
D=$(cd "$(dirname "$0")" && pwd); cd $D; ./unnest.sh >/dev/null 2>&1
unshare -Up --map-current-user --fork --mount-proc true 2>/dev/null || { echo "skipped: no user namespaces here"; exit 0; }
SRC=$(cd ../../.. && pwd); RT=$XDG_RUNTIME_DIR
W=$(mktemp -d /tmp/mist-set.XXXX); H=$W/home; S=$H/.local/share/mist/shell
mkdir -p $W/rt $S/native $H/.config/mist; cp -r $SRC/native/assets $S/native/
OUT=DP-3 SIZE=1400x900 ./nest.sh >/dev/null; export HYPRLAND_INSTANCE_SIGNATURE=$(cat sig)
env HOME=$H XDG_DATA_HOME= XDG_CONFIG_HOME= MIST_DIR= MIST_LANG=pl WAYLAND_DISPLAY=$RT/$(cat sock) XDG_RUNTIME_DIR=$W/rt \
  setsid unshare -Up --map-current-user --fork --kill-child --mount-proc $SRC/native/target/release/mist-ui settings home >client.log 2>&1 & echo $! >client.pid
end() { ./unnest.sh >/dev/null 2>&1; rm -rf $W; exit $1; }
timeout 8 sh -c "until hyprctl clients -j | jq -e '.[0].address' >/dev/null; do sleep 0.2; done" || { echo "FAIL no window"; end 1; }
sleep 1
eval "$(hyprctl clients -j | jq -r '.[0] | "X=\(.at[0]) Y=\(.at[1]) SZ=\(.size|join("x"))"')"; echo "window $SZ at $X,$Y"
R=0
click() { ./cc.sh motion $((X + $1)) $((Y + $2)) >/dev/null; ./cc.sh button left press >/dev/null; ./cc.sh button left release >/dev/null; sleep 0.4; }
key() { for k in "$@"; do ./cc.sh key $k press >/dev/null; ./cc.sh key $k release >/dev/null; done; sleep 0.4; }
shot() { [ -n "$SHOT" ] && WAYLAND_DISPLAY=$(cat sock) grim "$SHOT/$1.png"; }
idle() { v=$(jq -c "$1" $H/.config/mist/idle.json 2>/dev/null); [ "$v" = "$2" ] && echo "ok   $3" || { echo "FAIL $3: ${v:-nothing saved}, wanted $2"; R=1; }; }
click 100 376; shot 1-power                     # Zasilanie i blokada
click 1020 163; shot 2-list                     # Zablokuj po bezczynności: its list
click 1020 238; idle .lock 120 "an entry of the list, clicked"
click 1020 163; key 108 108 28; idle .lock 600 "an entry of the list, with the arrows and Enter"
click 1020 163; key 1; click 1020 163; click 500 600; idle .lock 600 "Escape and a click beside close the list"
key 25 19 44 21 46 23 18 50; shot 3-search; key 28; sleep 0.3; shot 4-row     # typed "przyciem", Enter
desk() { sleep 0.4; v=$(jq -c "$1" $H/.config/mist/widgets.json 2>/dev/null); [ "$v" = true ] && echo "ok   $2" || { echo "FAIL $2: ${v:-nothing saved}"; jq -c .desk $H/.config/mist/widgets.json; R=1; }; }
key 1; key 1; click 100 493; click 963 221; shot 5-free; desk '.desk.arrange == "free"' "free placement"
at=$(jq -c .desk.at.weather $H/.config/mist/widgets.json)
./cc.sh motion $((X + 575)) $((Y + 290)) >/dev/null; ./cc.sh button left press >/dev/null
for d in 10 40 80 110; do ./cc.sh motion $((X + 575 - d)) $((Y + 290 + d / 2)) >/dev/null; sleep 0.05; done
./cc.sh button left release >/dev/null; sleep 0.4; shot 6-dragged; desk ".desk.at.weather != $at and .desk.at.weather[0] < $(jq '.[0]' <<<"$at")" "a card dragged in the preview"
click 410 107; click 697 545; shot 7-style; desk '.desk.tone == "#0b0d12"' "a ready-made style"
./cc.sh key 29 press >/dev/null; key 44; ./cc.sh key 29 release >/dev/null; desk '(.desk.tone // "theme") == "theme" and .desk.arrange == "free"' "Ctrl+Z takes it back"
./cc.sh windows | grep -qi settings && echo "ok   still open after Escape" || { echo "FAIL window gone"; R=1; }
grep -q panicked comp.log client.log && { echo PANIC; R=1; }
end $R
