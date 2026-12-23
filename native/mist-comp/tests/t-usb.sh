#!/bin/sh
# Files and a USB stick (fake UDisks2, private bus and HOME): the unmounted volume is listed, a click mounts
# it and opens it, eject leaves the folder, unmounts and powers the drive off; a busy drive says so.
D=$(dirname "$0"); cd $D; ./unnest.sh >/dev/null 2>&1
BIN=${MIST_UI_BIN:-$PWD/../../target/release/mist-ui}
M=$XDG_RUNTIME_DIR/t-usb; rm -rf $M; mkdir -p $M/mist $M/home $M/stick; chmod 700 $M
touch $M/stick/photo.jpg
daemon() { dbus-daemon --session --fork --print-address=1 --print-pid=1; }
set -- $(daemon); SYS=$1; SPID=$2
set -- $(daemon); SES=$1; EPID=$2
DBUS_SYSTEM_BUS_ADDRESS=$SYS python3 ./mock-udisks.py $M/stick $M/busy >>$M/udisks.log 2>&1 & MPID=$!
timeout 10 sh -c "until grep -q ready $M/udisks.log; do sleep 0.1; done"
./nest.sh >/dev/null; S=$(cat sock); R=$XDG_RUNTIME_DIR
run() { env HOME=$M/home XDG_RUNTIME_DIR=$M WAYLAND_DISPLAY=$R/$S DBUS_SYSTEM_BUS_ADDRESS=$SYS DBUS_SESSION_BUS_ADDRESS=$SES MIST_LANG=pl "$@"; }
run setsid $BIN files $M/home >$M/ui.log 2>&1 & echo $! > client.pid
timeout 10 sh -c "until ./cc.sh windows | grep -q mist-files; do sleep 0.2; done"; sleep 1
t() { run $BIN files --test "$@"; sleep 0.7; }
get() { t dump; python3 -c "import json,sys; v=json.load(open('$M/mist/files-state.json')); print($1)"; }
at() { get "next((h.split(' ',1)[1] for h in v['disks'] if h.startswith('$1 ')), '')"; }
bad=0
check() { if [ "$2" = "$3" ]; then echo "ok    $1: $2"; else echo "FAIL  $1: $2, want $3"; bad=1; fi; }
check "listed, the system disk is not" "$(get "v['vols']")" "['PENDRIVE -']"
[ -n "$SHOT" ] && WAYLAND_DISPLAY=$R/$S grim $SHOT-1.png
t click $(at mount)
check "mounted and opened" "$(get "v['path']")" "$M/stick"
check "no longer offered" "$(at mount)" ""
# the fake mount has no line in /proc/self/mounts, so no drive row with a button: eject through the test hook
DRV=/org/freedesktop/UDisks2/drives/stick
calls() { grep -vx ready $M/udisks.log | tr '\n' ' '; }
: > $M/udisks.log; touch $M/busy; t eject $DRV; sleep 0.5
check "busy: nothing powered off" "$(calls)" "Unmount sdz1 "
check "busy: says why" "$(get "v['toast']")" "Nie udało się wysunąć: target is busy"
rm $M/busy; t eject $DRV; sleep 0.5
check "left the drive" "$(get "v['path']")" "$M/home"
check "safe to remove" "$(get "v['toast']")" "Można bezpiecznie wyjąć dysk"
check "unmount, eject, power off" "$(calls)" "Unmount sdz1 Unmount sdz1 Eject stick PowerOff stick "
check "offered again" "$(get "v['vols']")" "['PENDRIVE -']"
grep -q panicked $M/ui.log && { echo PANIC; bad=1; }
kill $(cat client.pid) $MPID $SPID $EPID 2>/dev/null; ./unnest.sh >/dev/null 2>&1
exit $bad
