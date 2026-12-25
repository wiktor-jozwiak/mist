#!/bin/sh
# title bars: an app that asks to draw its own gets no Mist bar (and rounded corners, being square), one that
# asks for the compositor's gets it, a terminal that asks but has no buttons keeps it; `titlebar on|off APP` in
# comp.conf wins and applies on reload
D=$(dirname "$0"); export KITTY_CONFIG_DIRECTORY=$(cd $D && pwd)/kittycfg; cd $D; ./unnest.sh >/dev/null 2>&1
B=$(cd ../../target/release && pwd)/examples/busy
CONF=$(mktemp); printf "output HDMI-A-1 0 0\ntitlebar off mist-forced\n" > $CONF
MIST_COMP_CONFIG=$CONF ./nest.sh >/dev/null; S=$(cat sock); T=$XDG_RUNTIME_DIR/mist-ownbar.ppm; P=; L=$(mktemp -d)
bad=0
win() { WAYLAND_DISPLAY=$S BUSY_FRAME=1 BUSY_SIZE=300x200 BUSY_ID=$1 BUSY_DECO=$2 $B > $L/$1.log 2>&1 & P="$P $!"; }
check() { if [ "$2" = "$3" ]; then echo "ok    $1: $2"; else echo "FAIL  $1: $2, want $3"; bad=1; fi; }
bar() {
    timeout 5 sh -c "until ./cc.sh windows | grep -q '^$1 '; do sleep 0.1; done"; sleep 0.2
    ./cc.sh windows | grep "^$1 " | grep -q ' bar' && echo bar || echo none
}
win mist-own client;    check "asks for its own" "$(bar mist-own)" none
g=$(./cc.sh windows | grep '^mist-own ' | grep -oE '[-0-9]+,[-0-9]+' | head -1); X=${g%,*} Y=${g#*,}
sleep 0.4; ./cc.sh shot $T >/dev/null
px() { magick $T -format "%[pixel:p{$1,$2}]" info:; }
[ "$(px $((X + 1)) $((Y + 1)))" != "$(px $((X + 150)) $((Y + 100)))" ] && c=round || c=square
check "its corner" $c round
win mist-ours server;   check "asks for Mist's" "$(bar mist-ours)" bar
win mist-forced server; check "titlebar off" "$(bar mist-forced)" none
WAYLAND_DISPLAY=$S kitty --class mist-term -o hide_window_decorations=yes >/dev/null 2>&1 & P="$P $!"
check "terminal without buttons" "$(bar mist-term)" bar
check "told to the app" "$(grep -h ^deco $L/mist-own.log $L/mist-ours.log $L/mist-forced.log | tr '\n' ' ')" "deco ClientSide deco ServerSide deco ClientSide "
printf "output HDMI-A-1 0 0\ntitlebar on mist-own\n" > $CONF; ./cc.sh action reload >/dev/null; sleep 0.3
check "titlebar on, reload" "$(bar mist-own)" bar
check "titlebar line gone" "$(bar mist-forced)" bar
grep -q panicked comp.log && { echo PANIC; bad=1; }
[ $bad = 0 ] && echo "result: ok" || echo "result: failed"
kill $P 2>/dev/null; ./unnest.sh >/dev/null 2>&1; rm -rf $CONF $T $L
exit $bad
