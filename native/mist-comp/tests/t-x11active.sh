#!/bin/sh
# _NET_ACTIVE_WINDOW names the focused X11 window, also after a switch between two of them, and nothing once a
# Wayland window has the keyboard. Smithay leaves the root window there, Wine then drops a game's clicks.
D=$(dirname "$0"); cd $D; ./unnest.sh >/dev/null 2>&1
[ -x ../../target/release/examples/lockptr ] || (cd ../.. && cargo build -q --release -p mist-comp --example lockptr)
MIST_COMP_XWAYLAND=1 ./nest.sh >/dev/null
timeout 10 sh -c "until grep -q 'xwayland ready' comp.log; do sleep 0.2; done" || { echo "FAIL no xwayland"; ./unnest.sh; exit 1; }
export DISPLAY=$(grep -m1 '^DISPLAY=' comp.log | cut -d= -f2) S=$(cat sock)
active() { xprop -root _NET_ACTIVE_WINDOW | sed 's/.*# //'; }
clients() { xprop -root _NET_CLIENT_LIST | sed 's/.*# //' | tr -d ' ' | tr ',' '\n' | grep -v '^0x0$'; }
# settled: Smithay's own write comes after ours
is() { i=0; while [ $i -lt 25 ]; do [ "$(active)" = "$2" ] && { sleep 0.3; [ "$(active)" = "$2" ] && { echo "ok   $1"; return; }; }; i=$((i + 1)); sleep 0.2; done; echo "FAIL $1: $(active), wanted $2"; }
WAYLAND_DISPLAY= setsid glxgears >gears.log 2>&1 & echo $! > client.pid
timeout 10 sh -c "until ./cc.sh focus | grep -qi gears; do sleep 0.2; done"
a=$(clients | head -1)
is "first X11 window" "$a"
WAYLAND_DISPLAY= setsid glxgears >>gears.log 2>&1 & echo $! > client2.pid
i=0; b=; while [ -z "$b" ] && [ $i -lt 50 ]; do b=$(clients | grep -vx "$a" | head -1); i=$((i + 1)); sleep 0.2; done
is "second X11 window" "$b"
kill $(cat client2.pid)
is "back to the first" "$a"
DISPLAY= WAYLAND_DISPLAY=$S setsid ../../target/release/examples/lockptr >/dev/null 2>&1 & echo $! > client2.pid
is "Wayland window: none" "0x0"
grep -q panicked comp.log && echo "FAIL PANIC"
./unnest.sh >/dev/null 2>&1
