#!/bin/sh
# two monitors: a window minimized on the right one and restored by the dock (MistRestore with the workspace of
# the monitor under the pointer, the left one) comes back on the right monitor
D=$(dirname "$0"); cd $D; ./unnest.sh >/dev/null 2>&1
B=$(cd ../../target/release/examples && pwd)/busy
MIST_COMP_OUTPUTS="DP-3:1280x800,HDMI-A-1:1280x800" ./nest.sh >/dev/null
export HYPRLAND_INSTANCE_SIGNATURE=$(cat sig)
WAYLAND_DISPLAY=$(cat sock) BUSY_ID=rm-a BUSY_SIZE=300x200 BUSY_MS=200 setsid "$B" >/dev/null 2>&1 & echo $! > client.pid
timeout 10 sh -c "until ./cc.sh windows | grep -q rm-a; do sleep 0.1; done"
A=$(hyprctl clients -j | jq -r '.[] | select(.class=="rm-a") | .address')
hyprctl eval "hl.dispatch(hl.dsp.focus({ window = \"address:$A\" }))" >/dev/null
./cc.sh action movetomonitor 1 >/dev/null; sleep 0.3
X() { hyprctl clients -j | jq -r '.[] | select(.class=="rm-a") | .at[0]'; }
before=$(X)
hyprctl eval "MistMinimize('$A')" >/dev/null; sleep 0.3
./cc.sh action workspace 1 >/dev/null; sleep 0.3
hyprctl eval "MistRestore('$A', 1)" >/dev/null; sleep 0.5
after=$(X)
R=0
[ "$before" -ge 1280 ] && [ "$after" -ge 1280 ] && echo "ok   back on the right monitor (x $before -> $after)" || { echo "FAIL x $before -> $after (want >= 1280 both)"; R=1; }
grep -q panicked comp.log && { echo PANIC; R=1; }
./unnest.sh >/dev/null 2>&1
exit $R
