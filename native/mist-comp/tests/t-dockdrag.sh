#!/bin/bash
# dock icons dragged with the mouse: a new order in apps.json, a click is still a click, the other keys of the file
# stay. Own HOME and PID namespace, headless mist-comp. SHOT=dir keeps a picture taken mid-drag.
D=$(cd "$(dirname "$0")" && pwd); cd $D; ./unnest.sh >/dev/null 2>&1
unshare -Up --map-current-user --fork --mount-proc true 2>/dev/null || { echo "skipped: no user namespaces here"; exit 0; }
SRC=$(cd ../../.. && pwd); RT=$XDG_RUNTIME_DIR; BIN=${MIST_UI_BIN:-$SRC/native/target/release/mist-ui}
W=$(mktemp -d /tmp/mist-dock.XXXX); H=$W/home; S=$H/.local/share/mist/shell
mkdir -p $W/rt/mist $W/rt/hypr $S/native $H/.config/mist $H/.local/share/applications; chmod 700 $W/rt; cp -r $SRC/native/assets $S/native/
for a in one two three; do
  printf '[Desktop Entry]\nType=Application\nName=T %s\nExec=touch %s/ran-%s\nIcon=mist-files\n' $a $W $a >$H/.local/share/applications/t-$a.desktop
done
echo '{"dock":["t-one","t-gone","t-two","t-three"],"groups":[{"name":"G","apps":["t-one"]}]}' >$H/.config/mist/apps.json
echo '{"lang":"en","primary":"DP-3","welcomed":true}' >$H/.config/mist/settings.json
OUT=DP-3 SIZE=1400x900 ./nest.sh >/dev/null; export HYPRLAND_INSTANCE_SIGNATURE=$(cat sig)
ln -sfn $RT/hypr/$HYPRLAND_INSTANCE_SIGNATURE $W/rt/hypr/
env HOME=$H XDG_DATA_HOME=$H/.local/share XDG_CONFIG_HOME= MIST_DIR= WAYLAND_DISPLAY=$RT/$(cat sock) XDG_RUNTIME_DIR=$W/rt MIST_UI_SOCK=$W/ui.sock \
  MIST_UI_NO_SERVICES=1 MIST_UI_NO_WALL=1 setsid unshare -Up --map-current-user --fork --kill-child --mount-proc $BIN >client.log 2>&1 & echo $! >client.pid
R=0
timeout 10 sh -c "until ./cc.sh layers | grep -q mist-dock; do sleep 0.2; done" || { echo "FAIL no dock"; tail -5 client.log; R=1; }
sleep 3
c() { ./cc.sh "$@" >/dev/null; }
is() { [ "$2" = "$3" ] && echo "ok   $1" || { echo "FAIL $1: $2, wanted $3"; R=1; }; }
dock() { jq -c .dock $H/.config/mist/apps.json; }
# three apps, Start and the bin: the slab is 5*46 + 2*1 + 6*8 + 2*8 = 296 wide, its centre at 700
A=$((700 - 148 + 8 + 46 + 8 + 1 + 8 + 23)); Y=860
c motion $A $Y; sleep 0.4; c button left press
for x in 10 30 50 70 90 108; do c motion $((A + x)) $Y; sleep 0.03; done
sleep 0.3; [ -n "$SHOT" ] && WAYLAND_DISPLAY=$RT/$(cat sock) grim -g "400,700 600x200" "$SHOT/dockdrag.png"
c button left release; sleep 0.6
is "first icon dragged to the end" "$(dock)" '["t-gone","t-two","t-three","t-one"]'
is "groups kept" "$(jq -c '.groups[0].apps' $H/.config/mist/apps.json)" '["t-one"]'
is "a drag starts nothing" "$(ls $W | grep -c ran-)" 0
c motion $A $Y; sleep 0.2; c button left press; c motion $((A + 2)) $Y; c button left release; sleep 0.8
is "a click starts the app now first" "$(ls $W | grep ran-)" ran-two
c motion $((A + 108)) $Y; c button left press; c motion $((A + 60)) $((Y - 300)); c motion $((A + 54)) $((Y - 300)); c button left release; sleep 0.6
is "dropped above the dock" "$(dock)" '["t-gone","t-two","t-one","t-three"]'
grep -q panicked comp.log client.log && { echo PANIC; R=1; }
./unnest.sh >/dev/null 2>&1; rm -rf $W; exit $R
