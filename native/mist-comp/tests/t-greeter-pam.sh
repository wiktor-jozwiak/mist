#!/bin/sh
# login screen against fake greetd (password pw123): 1) typing ahead while a wrong password is being checked
# (1.5 s, like pam_faildelay) is kept and Enter pressed meanwhile tries it: logs in; 2) a locked account
# (pam_faillock) says so instead of "wrong password" (greeter-locked.png)
D=$(cd $(dirname "$0") && pwd); cd $D; ./unnest.sh >/dev/null 2>&1
UI=$D/../../target/release/mist-ui
S=$XDG_RUNTIME_DIR/mist-fake-greetd.sock
k() { for c in "$@"; do ./cc.sh key $c press >/dev/null 2>&1; ./cc.sh key $c release >/dev/null 2>&1; done; }
w() { timeout $1 tail -f /dev/null; }
start() {
  rm -f $S; env "$@" python3 $D/fake-greetd.py $S & echo $! > fake.pid
  timeout 5 sh -c "until [ -S $S ]; do sleep 0.1; done"
  env GREETD_SOCK=$S MIST_COMP_CONFIG=$D/greeter-comp.conf MIST_COMP_OUTPUT=DP-3 MIST_COMP_SIZE=1280x800 RUST_LOG=warn,mist_comp=info MIST_LOCK_MS=1 \
    setsid ../../target/release/mist-comp --headless --session "$UI greeter $D/greeter.json" >comp.log 2>&1 & echo $! > comp.pid
  timeout 10 sh -c "until grep -q '^WAYLAND_DISPLAY=' comp.log; do sleep 0.1; done"; grep -m1 '^WAYLAND_DISPLAY=' comp.log | cut -d= -f2 > sock
  timeout 10 sh -c "until grep -q 'lock: .* draw ' comp.log; do sleep 0.05; done"
}
stop() { kill $(cat fake.pid) 2>/dev/null; ./unnest.sh >/dev/null 2>&1; }
# 1) x y z Return, then at once p w 1 2 3 Return while the answer takes 1.5 s
start FAKE_DELAY=1.5
k 45 21 44 28; w 0.2; k 25 17 2 3 4 28
timeout 6 sh -c "while kill -0 $(cat comp.pid) 2>/dev/null; do sleep 0.1; done"
echo "type-ahead: comp alive after: $(kill -0 $(cat comp.pid) 2>/dev/null && echo yes || echo no) (no = logged in)"
echo "  greetd saw: $(grep -c post_auth fake-greetd.log) passwords, $(grep -c start_session fake-greetd.log) start_session"
stop
# 2) one wrong password locks; the right one then reads "Konto zablokowane..."
start FAKE_LOCK_AFTER=1
k 45 21 44 28; w 0.5; k 25 17 2 3 4 28; w 1
./cc.sh shot $D/greeter-locked.ppm >/dev/null; w 0.4; magick greeter-locked.ppm -crop 1280x330+0+470 greeter-locked.png; rm -f greeter-locked.ppm
echo "locked: still on the login screen: $(./cc.sh locked)"
grep -q panicked comp.log && echo PANIC
stop
