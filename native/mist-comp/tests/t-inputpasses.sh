#!/bin/sh
# the mouse redraws only the monitors it is on: none while a game holds the pointer (lock), both when it
# crosses from one to the other. MIST_COMP_BIN picks another build.
D=$(dirname "$0"); cd $D; ./unnest.sh >/dev/null 2>&1
[ -x ../../target/release/examples/lockptr ] || (cd ../.. && cargo build -q --release -p mist-comp --example lockptr)
# two monitors side by side, wherever the user's comp.conf puts them
CONF=$(mktemp); printf 'output HDMI-A-1 0 0\noutput DP-3 1280 0\n' > $CONF
MIST_COMP_CONFIG=$CONF MIST_COMP_OUTPUTS=HDMI-A-1:1280x800,DP-3:1280x800 ./nest.sh ../../target/release/examples/lockptr >/dev/null
timeout 10 sh -c "until ./cc.sh windows | grep -q lockptr; do sleep 0.1; done"
c() { ./cc.sh "$@" >/dev/null; }
n() { ./cc.sh passes | awk -v o=$1 '$1 == o {print $2}'; }
bad=0
# run a command, then compare the passes each monitor got: check NAME MIN MAX (HDMI-A-1) MIN MAX (DP-3) CMD...
check() {
    name=$1 a=$2 b=$3 x=$4 y=$5; shift 5
    sleep 0.6; h=$(n HDMI-A-1) d=$(n DP-3); "$@"; sleep 0.3
    h=$(( $(n HDMI-A-1) - h )) d=$(( $(n DP-3) - d ))
    r=ok; { [ $h -ge $a ] && [ $h -le $b ] && [ $d -ge $x ] && [ $d -le $y ]; } || { r=FAIL; bad=1; }
    echo "$name: HDMI-A-1 $h, DP-3 $d passes: $r"
}
moves() { i=0; while [ $i -lt 30 ]; do c $1 $(( $2 + (i % 2) * 7 )) $3; i=$((i + 1)); sleep 0.02; done; }
wiggle() { i=0; while [ $i -lt 30 ]; do c rel $(( (i % 2) * 14 - 7 )) 3; i=$((i + 1)); sleep 0.02; done; }

c motion 1000 700
check "30 moves on HDMI-A-1" 10 40 0 0 moves motion 1000 700
check "30 mouse moves on HDMI-A-1" 10 40 0 0 wiggle
check "to the other monitor" 1 5 1 5 c motion 2300 700
check "back" 1 5 1 5 c motion 1000 700
g=$(./cc.sh windows | grep lockptr | grep -oE "[-0-9]+,[-0-9]+" | head -1)
c motion $(( ${g%,*} + 150 )) $(( ${g#*,} + 100 ))
timeout 3 sh -c "until grep -q '^locked' client.log; do sleep 0.1; done" || { echo "FAIL: no pointer lock"; bad=1; }
check "30 mouse moves, pointer locked" 0 0 0 0 wiggle
grep -q panicked comp.log && { echo PANIC; bad=1; }
[ $bad = 0 ] && echo "result: ok" || echo "result: FAIL"
./unnest.sh >/dev/null 2>&1; rm -f $CONF
