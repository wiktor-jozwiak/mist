#!/bin/sh
# nested: a frozen client (SIGSTOP) gets no pong in, a key press pings it, 5 s later it is "notResponding"
# (j/clients + mistnotresponding event); SIGCONT, the pong clears it
D=$(dirname "$0"); export KITTY_CONFIG_DIRECTORY=$(cd $D && pwd)/kittycfg
wait_for() { i=0; until eval "$1"; do i=$((i+1)); [ $i -gt 100 ] && { echo "timeout: $1"; return 1; }; sleep 0.1; done; }
hung() { WAYLAND_DISPLAY=$(cat $D/sock) HYPRLAND_INSTANCE_SIGNATURE=$(cat $D/sig) hyprctl -j clients | python3 -c "import json,sys;print([c['notResponding'] for c in json.load(sys.stdin) if c['class']=='mist-hang'])"; }
$D/unnest.sh
$D/nest.sh kitty --class mist-hang -e sleep 60
wait_for "$D/cc.sh windows | grep -q mist-hang"
echo "start: $(hung)"
$D/cc.sh key 30 press >/dev/null; $D/cc.sh key 30 release >/dev/null
sleep 1; echo "live after ping: $(hung)"
# kitty's pid is the client (nest.sh setsid kitty): freeze it
P=$(cat $D/client.pid); kill -STOP $P
sleep 2.2   # past PONG_FRESH: the next press pings again
$D/cc.sh key 30 press >/dev/null; $D/cc.sh key 30 release >/dev/null
sleep 5.5; echo "frozen 5.5 s: $(hung)"
grep -o "not responding" $D/comp.log | head -1
kill -CONT $P
sleep 1; echo "thawed: $(hung)"
grep -o "responds again" $D/comp.log | head -1
grep -q panicked $D/comp.log && echo PANIC
$D/unnest.sh
