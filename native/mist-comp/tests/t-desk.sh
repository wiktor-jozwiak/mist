#!/bin/bash
# The running shell follows widgets.json (written by Settings): more cards, a free place, a look; a right click on
# the clock opens its page. Own HOME and PID namespace, headless mist-comp. SHOT=dir keeps a picture of each step.
D=$(cd "$(dirname "$0")" && pwd); cd $D; ./unnest.sh >/dev/null 2>&1
unshare -Up --map-current-user --fork --mount-proc true 2>/dev/null || { echo "skipped: no user namespaces here"; exit 0; }
SRC=$(cd ../../.. && pwd); RT=$XDG_RUNTIME_DIR; BIN=${MIST_UI_BIN:-$SRC/native/target/release/mist-ui}
W=$(mktemp -d /tmp/mist-desk.XXXX); H=$W/home; S=$H/.local/share/mist/shell; F=$H/.config/mist/widgets.json
mkdir -p $W/rt/mist $W/rt/hypr $S/native $H/.config/mist $H/.local/bin; chmod 700 $W/rt; cp -r $SRC/native/assets $S/native/; ln -s $BIN $H/.local/bin/mist-ui-bin
echo '{"lang":"en","primary":"DP-3","welcomed":true}' >$H/.config/mist/settings.json
# replaced in one go and the shell told, as Settings does
put() { echo "$1" >$F.new; mv $F.new $F; [ -S $W/ui.sock ] && MIST_UI_SOCK=$W/ui.sock $BIN msg ui settings >/dev/null; sleep 1.2; }
put '{"order":["calendar"],"desk":{"cards":1}}'
OUT=DP-3 SIZE=1600x900 ./nest.sh >/dev/null; export HYPRLAND_INSTANCE_SIGNATURE=$(cat sig)
ln -sfn $RT/hypr/$HYPRLAND_INSTANCE_SIGNATURE $W/rt/hypr/
env HOME=$H PATH=$H/.local/bin:$PATH XDG_DATA_HOME=$H/.local/share XDG_CONFIG_HOME= MIST_DIR= WAYLAND_DISPLAY=$RT/$(cat sock) XDG_RUNTIME_DIR=$W/rt MIST_UI_SOCK=$W/ui.sock \
  MIST_UI_NO_SERVICES=1 MIST_UI_NO_WALL=1 setsid unshare -Up --map-current-user --fork --kill-child --mount-proc $BIN >client.log 2>&1 & echo $! >client.pid
R=0
timeout 10 sh -c "until ./cc.sh layers | grep -q mist-dock; do sleep 0.2; done" || { echo "FAIL no shell"; tail -5 client.log; R=1; }
sleep 2.5
shot() { WAYLAND_DISPLAY=$RT/$(cat sock) grim $W/$1.png; [ -n "$SHOT" ] && cp $W/$1.png "$SHOT/desk-$1.png"; }
# how much of a part of the screen changed between two pictures, in percent
diffs() { magick $W/$1.png $W/$2.png -crop $3 +repage -compose difference -composite -colorspace gray -threshold 3% -format '%[fx:int(100*mean)]' info:; }
ok() { [ "$2" -ge "$3" ] && [ "$2" -le "$4" ] && echo "ok   $1 ($2 %)" || { echo "FAIL $1: $2 %, wanted $3 to $4"; R=1; }; }
shot 1
put '{"order":["calendar","note","time"],"desk":{"cards":3}}'; shot 2; ok "two more cards" "$(diffs 1 2 1200x300+200+300)" 10 100
put '{"order":["calendar"],"desk":{"cards":1,"arrange":"free","at":{"calendar":[60,560],"clock":[1150,80]}}}'; shot 3
ok "the card at its free place" "$(diffs 1 3 320x240+70+570)" 10 100
ok "the clock moved away" "$(diffs 1 3 340x110+635+190)" 10 100
put '{"order":["calendar"],"desk":{"cards":1,"arrange":"free","at":{"calendar":[60,560],"clock":[1150,80]},"body":"solid","tone":"#f4f1ea"}}'; shot 4
ok "a light solid card" "$(diffs 3 4 320x240+70+570)" 90 100
ok "nothing else repainted differently" "$(diffs 3 4 700x400+450+400)" 0 0
./cc.sh motion 1330 170 >/dev/null; ./cc.sh button right press >/dev/null; ./cc.sh button right release >/dev/null
timeout 8 sh -c "until ./cc.sh windows | grep -qi settings; do sleep 0.2; done" && echo "ok   right click on the clock opens Settings" || { echo "FAIL no Settings"; R=1; }
sleep 1; shot 5
grep -q panicked comp.log client.log && { echo PANIC; R=1; }
./unnest.sh >/dev/null 2>&1; rm -rf $W; exit $R
