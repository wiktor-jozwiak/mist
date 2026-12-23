#!/bin/sh
# Bluetooth pairing sheet: the shell registers its agent with a fake BlueZ, a PIN is typed, a code confirmed
# with a click (Enter must not), a shown code closes by itself once paired. Private buses and HOME.
D=$(dirname "$0"); cd $D; ./unnest.sh >/dev/null 2>&1
BIN=${MIST_UI_BIN:-$PWD/../../target/release/mist-ui}
M=$XDG_RUNTIME_DIR/t-btagent; rm -rf $M; mkdir -p $M/mist $M/hypr $M/home; chmod 700 $M
daemon() { dbus-daemon --session --fork --print-address=1 --print-pid=1; }
set -- $(daemon); SYS=$1; SPID=$2
set -- $(daemon); SES=$1; EPID=$2
OUT=DP-3 SIZE=1920x1080 ./nest.sh >/dev/null; S=$(cat sock); export HYPRLAND_INSTANCE_SIGNATURE=$(cat sig)
ln -sfn $XDG_RUNTIME_DIR/hypr/$HYPRLAND_INSTANCE_SIGNATURE $M/hypr/
mkfifo $M/fifo
DBUS_SYSTEM_BUS_ADDRESS=$SYS python3 ./mock-bluez.py $M/fifo >$M/bluez.log 2>&1 & MPID=$!
R=$XDG_RUNTIME_DIR; env HOME=$M/home XDG_RUNTIME_DIR=$M WAYLAND_DISPLAY=$R/$S MIST_UI_SOCK=$M/ui.sock MIST_UI_NO_WALL=1 \
  DBUS_SYSTEM_BUS_ADDRESS=$SYS DBUS_SESSION_BUS_ADDRESS=$SES setsid $BIN >$M/ui.log 2>&1 & echo $! > client.pid
timeout 10 sh -c "until grep -q RequestDefaultAgent $M/bluez.log; do sleep 0.2; done"; sleep 2
c() { ./cc.sh "$@" >/dev/null; }
key() { c key $1 press; c key $1 release; }
state() { MIST_UI_SOCK=$M/ui.sock $BIN msg bt state; }
ask() { echo $1 > $M/fifo; sleep 1; }
bad=0
check() { if [ "$2" = "$3" ]; then echo "ok    $1: $2"; else echo "FAIL  $1: $2, want $3"; bad=1; fi; }
reply() { grep "^$1 ->" $M/bluez.log | tail -1 | sed 's/.*-> //'; }
check "registered" "$(grep -c Agent $M/bluez.log)" 2
ask RequestPinCode; check "PIN sheet" "$(state)" "open Pin queue 0"
[ -n "$SHOT" ] && WAYLAND_DISPLAY=$S grim $SHOT
for k in 2 3 4 5; do key $k; done; key 28; sleep 0.5
check "PIN typed" "$(reply RequestPinCode)" "('1234',)"
check "closed" "$(state)" closed
ask RequestConfirmation; key 28; sleep 0.5; check "Enter does not confirm" "$(state)" 'open Confirm("004217") queue 0'
c motion 1040 642; c button left press; c button left release; sleep 0.5
check "click allows" "$(reply RequestConfirmation)" "()"
ask RequestAuthorization; key 1; sleep 0.5
reply RequestAuthorization | grep -q org.bluez.Error.Rejected; check "Esc rejects" $? 0
ask DisplayPasskey; check "shown code" "$(state)" 'open Show("815302") queue 0'
ask Paired; check "closes once paired" "$(state)" closed
ask RequestPasskey; ask Cancel; check "BlueZ cancels" "$(state)" closed
grep -q panicked $M/ui.log && { echo PANIC; bad=1; }
kill $(cat client.pid) $MPID $SPID $EPID 2>/dev/null; ./unnest.sh >/dev/null 2>&1
exit $bad
