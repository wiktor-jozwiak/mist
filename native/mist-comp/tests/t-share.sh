#!/bin/sh
# The screen sharing picker (mist-ui-bin share-picker): xdph's lists in, `[SELECTION]…` out. A click on a
# screen card + Share, Tab + Enter for a window, Esc = no answer. Headless mist-comp, own XDG_RUNTIME_DIR.
D=$(cd "$(dirname "$0")" && pwd); cd $D; ./unnest.sh >/dev/null 2>&1
B=$(cd ../../target/release && pwd)/mist-ui
T=$(mktemp -d); mkdir -p $T/hypr
./nest.sh >/dev/null; S=$XDG_RUNTIME_DIR/$(cat sock); SIG=$(cat sig)
export XDPH_OUTPUT_SHARING_LIST="8:HDMI-A-1:0:0:1280:800;9:DP-3:1280:0:2560:1440;"
export XDPH_WINDOW_SHARING_LIST="1[HC>]kitty[HT>]Terminal[HE>]0[HA>]2[HC>]zen[HT>]GitHub[HE>]0[HA>]"
R=0
run() { # name, args, keys script
  WAYLAND_DISPLAY=$S XDG_RUNTIME_DIR=$T HYPRLAND_INSTANCE_SIGNATURE=$SIG setsid $B share-picker $2 > $T/$1.out 2>$T/$1.err &
  P=$!
  timeout 10 sh -c "until ./cc.sh windows | grep -q mist-share; do sleep 0.2; done" || { echo "FAIL $1: no window"; R=1; kill $P; return; }
  sleep 0.6; eval "$3"; sleep 0.8
  kill -0 $P 2>/dev/null && { kill $P; echo "FAIL $1: still open"; R=1; return; }
  want=$4; got=$(cat $T/$1.out)
  [ "$got" = "$want" ] && echo "ok   $1: ${got:-<no answer>}" || { echo "FAIL $1: got '$got', want '$want'"; R=1; }
}
# clicks are relative to the window, wherever the compositor put it: first card, Share bottom right
click() { at=$(./cc.sh windows | grep -o 'mist-share ws[0-9]* [0-9]*,[0-9]*' | head -1); at=${at##* }
  ./cc.sh motion $((${at%,*} + $1)) $((${at#*,} + $2)) >/dev/null; ./cc.sh button left press >/dev/null; ./cc.sh button left release >/dev/null; sleep 0.3; }
key() { ./cc.sh key $1 press >/dev/null; ./cc.sh key $1 release >/dev/null; sleep 0.3; }
run click "--allow-token" 'click 140 220; click 656 518' '[SELECTION]r/screen:HDMI-A-1'
run double "" 'click 380 220; click 380 220' '[SELECTION]/screen:DP-3'
run keys "" 'key 15; key 106; key 28' '[SELECTION]/window:1'
# Enter with nothing picked (two screens, none preselected) does nothing; Esc then cancels
run empty "" 'key 28; sleep 0.8; ./cc.sh windows | grep -q mist-share || echo gone > $T/gone; key 1' ''
[ -e $T/gone ] && { echo "FAIL empty: Enter closed the picker with nothing picked"; R=1; } || echo "ok   empty: Enter with nothing picked keeps it open"
run esc "" 'click 140 220; key 1' ''
grep -q 'panicked' comp.log && { echo "FAIL mist-comp panicked"; R=1; }
./unnest.sh >/dev/null 2>&1; rm -rf $T
exit $R
