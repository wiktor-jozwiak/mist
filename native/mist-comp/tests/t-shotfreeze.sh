#!/bin/sh
# Screenshot of a region freezes the screen at the key press: `msg shot region` (what Print / Super+Shift+S call
# through scripts/screenshot.sh) opens the selection over a frozen picture, so an animating window must stop on
# screen. Baseline first: without the overlay two grabs differ. Esc closes it.
D=$(dirname "$0"); cd $D; ./unnest.sh >/dev/null 2>&1
U=$XDG_RUNTIME_DIR/mist/ui-test.sock; BIN=${MIST_UI_BIN:-$PWD/../../target/release/mist-ui}
T=$(mktemp -d)
OUT=DP-3 SIZE=1920x1080 MIST_UI_SOCK=$U MIST_UI_NO_SERVICES=1 MIST_UI_NO_WALL=1 MIST_UI_NO_DESK=1 ./nest.sh $BIN >/dev/null
timeout 10 sh -c "until grep -q mist-dock comp.log; do sleep 0.2; done"
S=$XDG_RUNTIME_DIR/$(cat sock); B=$(cd ../../target/release/examples && pwd)/busy
WAYLAND_DISPLAY=$S BUSY_ID=anim BUSY_SIZE=700x500 BUSY_FRAME=1 BUSY_PAINT=1 setsid $B >/dev/null 2>&1 &
timeout 10 sh -c "until ./cc.sh windows | grep -q anim; do sleep 0.1; done"; sleep 1
grab() { WAYLAND_DISPLAY=$S grim -o DP-3 $T/$1.ppm 2>/dev/null; md5sum < $T/$1.ppm | cut -c1-12; }
a=$(grab a); sleep 0.4; b=$(grab b)
R=0
[ "$a" != "$b" ] && echo "ok   baseline: the window animates ($a != $b)" || { echo "FAIL baseline: still picture, test is blind"; R=1; }
MIST_UI_SOCK=$U $BIN msg shot region >/dev/null; sleep 1.5
p=$(MIST_UI_SOCK=$U $BIN msg ui popup)
[ "$p" = shotsel ] && echo "ok   selection overlay open ($p)" || { echo "FAIL overlay: popup '$p'"; R=1; }
c=$(grab c); sleep 0.6; d=$(grab d)
[ "$c" = "$d" ] && echo "ok   frozen: two grabs 0.6 s apart are the same ($c)" || { echo "FAIL not frozen ($c != $d)"; R=1; }
./cc.sh key 1 press >/dev/null; ./cc.sh key 1 release >/dev/null; sleep 0.6
p=$(MIST_UI_SOCK=$U $BIN msg ui popup)
[ -z "$p" ] && echo "ok   Esc closes it" || { echo "FAIL still open: '$p'"; R=1; }
grep -q 'panicked' comp.log && { echo "FAIL mist-comp panicked"; R=1; }
./unnest.sh >/dev/null 2>&1; rm -rf $T
exit $R
