#!/bin/sh
# clicks on the island: the pill opens its own card (never the calendar), a drag off it does nothing,
# the calendar opens from the glance's button only, a pointer passing over the pill opens nothing
D=$(dirname "$0"); cd $D; ./unnest.sh >/dev/null 2>&1
BIN=${MIST_UI_BIN:-$PWD/../../target/release/mist-ui}
M=$XDG_RUNTIME_DIR/t-island; mkdir -p $M/mist $M/hypr; chmod 700 $M
OUT=DP-3 SIZE=1920x1080 ./nest.sh >/dev/null; S=$(cat sock); export HYPRLAND_INSTANCE_SIGNATURE=$(cat sig)
ln -sfn $XDG_RUNTIME_DIR/hypr/$HYPRLAND_INSTANCE_SIGNATURE $M/hypr/
R=$XDG_RUNTIME_DIR; XDG_RUNTIME_DIR=$M WAYLAND_DISPLAY=$R/$S MIST_UI_SOCK=$M/ui.sock MIST_UI_NO_SERVICES=1 MIST_UI_NO_WALL=1 setsid $BIN >$M/ui.log 2>&1 & echo $! > client.pid
timeout 10 sh -c "until ./cc.sh layers | grep -q mist-island; do sleep 0.2; done"; sleep 4
c() { ./cc.sh "$@" >/dev/null; }
u() { MIST_UI_SOCK=$M/ui.sock $BIN msg "$@"; }
mode() { u island state | grep -o '"mode": *"[a-z]*"' | grep -o '[a-z]*"$' | tr -d '"'; }
pane() { ./cc.sh layers | grep -qE 'mist-(pane|popup|panel|calendar)' && echo open || echo none; }
click() { c button ${1:-left} press; c button ${1:-left} release; }
away() { c motion 960 700; sleep 0.8; }
bad=0
check() { if [ "$2" = "$3" ]; then echo "ok    $1: $2"; else echo "FAIL  $1: $2, want $3"; bad=1; fi; }
# music playing on this machine may show a track toast (shared session bus): the card's state, not the mode
card() { u island state | grep -qE '"expanded": *true' && echo open || echo closed; }
st() { echo "$(mode) $(pane)"; }
[ -n "$LAYERS" ] && ./cc.sh layers
away; check "at rest" "$(card) $(pane)" "closed none"
c motion 960 20; click; sleep 0.15; check "click on the pill" "$(st)" "glance none"
[ -n "$SHOT" ] && { sleep 0.6; WAYLAND_DISPLAY=$S grim -g "640,0 640x160" $SHOT; }
away; c motion 960 20; click; click; sleep 0.6; check "double click" "$(st | cut -d' ' -f2)" none
away; c motion 960 20; c button left press; c motion 960 600; c button left release; sleep 0.4; check "dragged off" "$(card) $(pane)" "closed none"
away; for x in 920 930 940 950 960 970 980 990 1000; do c motion $x 20; sleep 0.05; done; c motion 960 700; sleep 0.4; check "passing over" "$(card) $(pane)" "closed none"
away; c motion 960 20; sleep 0.9; check "resting" "$(st)" "glance none"
c motion 1155 43; sleep 0.1; click; sleep 0.6; check "calendar button" "$(card) $(pane)" "closed open"
c motion 960 20; click; sleep 0.6; check "pill while the calendar is open" "$(pane)" none
grep -q panicked $M/ui.log && { echo PANIC; bad=1; }
kill $(cat client.pid) 2>/dev/null; ./unnest.sh >/dev/null 2>&1
exit $bad
