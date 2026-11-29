#!/bin/sh
# lock bypass: with mist-ui-bin lock holding the session, a second client's lock must get "finished" and its
# unlock_and_destroy must not unlock the session (ext-session-lock; smithay calls unlock() even for a lock
# that never locked)
T=$(cd "$(dirname "$0")/../../target/release" && pwd)
D=$(dirname "$0")
wait_for() { i=0; until eval "$1"; do i=$((i+1)); [ $i -gt 80 ] && { echo "timeout: $1"; return 1; }; sleep 0.1; done; }
[ -x $T/examples/lockjack ] || (cd $D/../.. && cargo build -q --release -p mist-comp --example lockjack)
$D/unnest.sh
$D/nest.sh
mkdir -p -m 700 $XDG_RUNTIME_DIR/mrt; ln -sfn $XDG_RUNTIME_DIR/$(cat $D/sock) $XDG_RUNTIME_DIR/mrt/$(cat $D/sock)
XDG_RUNTIME_DIR=$XDG_RUNTIME_DIR/mrt WAYLAND_DISPLAY=$(cat $D/sock) setsid ${MIST_UI_BIN:-$T/mist-ui} lock >$D/lock.log 2>&1 & echo $! > $D/lock.pid
wait_for "$D/cc.sh locked | grep -q 'true surfaces=1'"
echo "before: $($D/cc.sh locked)"
WAYLAND_DISPLAY=$(cat $D/sock) timeout 5 $T/examples/lockjack 2>&1 | tr "\n" " " | sed "s/rror/rr/g"; echo
sleep 0.3
echo "after second client: $($D/cc.sh locked)"
$D/cc.sh locked | grep -q '^true surfaces=1' && echo "result: still locked" || echo "FAIL: second client unlocked the session"
# the real lock client crashing: the session stays locked, a new lock client can take over
kill -9 $(cat $D/lock.pid); sleep 0.3
echo "lock client killed: $($D/cc.sh locked)"
$D/cc.sh locked | grep -q '^true' || echo "FAIL: killing the lock client unlocked the session"
XDG_RUNTIME_DIR=$XDG_RUNTIME_DIR/mrt WAYLAND_DISPLAY=$(cat $D/sock) setsid ${MIST_UI_BIN:-$T/mist-ui} lock >$D/lock.log 2>&1 & echo $! > $D/lock.pid
wait_for "$D/cc.sh locked | grep -q 'true surfaces=1'" && echo "relock after crash: $($D/cc.sh locked)" || echo "FAIL: no relock after a crash"
grep -q panicked $D/comp.log && echo PANIC
$D/unnest.sh >/dev/null 2>&1
