#!/bin/sh
# login screen controls (dry run, password "test"): typing with a typo fixed by Backspace, Alt+F8 shows the
# password, Ctrl+A + a letter replaces it, the power menu opens on its button (its items are never clicked here:
# they run the real systemctl), Escape closes it, then "test" Return logs in. PNGs: greeter-{eye,menu}.png
D=$(cd $(dirname "$0") && pwd); cd $D; ./unnest.sh >/dev/null 2>&1
UI=$D/../../target/release/mist-ui
env -u GREETD_SOCK MIST_COMP_CONFIG=$D/greeter-comp.conf MIST_COMP_OUTPUT=DP-3 MIST_COMP_SIZE=1280x800 RUST_LOG=warn,mist_comp=info MIST_LOCK_MS=1 \
  setsid ../../target/release/mist-comp --headless --session "$UI greeter $D/greeter.json" >comp.log 2>&1 & echo $! > comp.pid
timeout 10 sh -c "until grep -q '^WAYLAND_DISPLAY=' comp.log; do sleep 0.1; done"; grep -m1 '^WAYLAND_DISPLAY=' comp.log | cut -d= -f2 > sock
timeout 10 sh -c "until ./cc.sh locked | grep -q 'true surfaces=1'; do sleep 0.1; done"; echo "greeter: $(./cc.sh locked)"
k() { for c in "$@"; do ./cc.sh key $c press >/dev/null 2>&1; ./cc.sh key $c release >/dev/null 2>&1; done; }
hold() { ./cc.sh key $1 press >/dev/null; shift; k "$@"; }
up() { ./cc.sh key $1 release >/dev/null; }
w() { timeout $1 tail -f /dev/null; }
shot() { w 0.6; ./cc.sh shot $D/$1.ppm >/dev/null; w 0.4; magick $1.ppm -crop 1280x330+0+470 $1.png; rm -f $1.ppm; }
# t e s x, Backspace, t  -> "test"; Alt+F8 shows it (DELAY: seconds to wait first)
# keys before the first frame reach no one (wl_keyboard.enter follows the first commit): wait for it
timeout 5 sh -c "until grep -q 'lock: .* draw ' comp.log; do sleep 0.05; done"; [ -n "$DELAY" ] && w $DELAY
k 20 18 31 45 14 20
hold 56 66; up 56
shot greeter-eye
# Ctrl+A, q -> "q" (replaced); Ctrl+A, Backspace -> empty
hold 29 30; up 29; k 16; hold 29 30; up 29; k 14
# the power menu: its button bottom right (radius 20, 28 from the corner)
./cc.sh motion 1232 752 >/dev/null; ./cc.sh button left press >/dev/null; ./cc.sh button left release >/dev/null
./cc.sh motion 1150 690 >/dev/null
shot greeter-menu
k 1
echo "menu closed, still locked: $(./cc.sh locked)"
k 20 18 31 20 28
timeout 5 sh -c "while kill -0 $(cat comp.pid) 2>/dev/null; do sleep 0.1; done"
echo "after test: comp alive: $(kill -0 $(cat comp.pid) 2>/dev/null && echo yes || echo no)"
grep -q panicked comp.log && echo PANIC
./unnest.sh >/dev/null 2>&1
