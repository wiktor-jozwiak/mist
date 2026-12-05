#!/bin/sh
# two monitors: Win+D twice brings every window back onto its own monitor, not the one under the pointer
D=$(dirname "$0"); cd $D; ./unnest.sh >/dev/null 2>&1
B=$(cd ../../target/release/examples && pwd)/busy
MIST_COMP_OUTPUTS="DP-3:1280x800,HDMI-A-1:1280x800" ./nest.sh >/dev/null
export HYPRLAND_INSTANCE_SIGNATURE=$(cat sig)
for id in sdm-a sdm-b; do WAYLAND_DISPLAY=$(cat sock) BUSY_ID=$id BUSY_SIZE=300x200 BUSY_MS=200 setsid "$B" >/dev/null 2>&1 & echo $! >> client.pid; sleep 0.5; done
timeout 10 sh -c "until ./cc.sh windows | grep -q sdm-b; do sleep 0.1; done"
# sdm-b to the right monitor
Bw=$(hyprctl clients -j | jq -r '.[] | select(.class=="sdm-b") | .address')
hyprctl eval "hl.dispatch(hl.dsp.focus({ window = \"address:$Bw\" }))" >/dev/null
./cc.sh action movetomonitor 1 >/dev/null
mon() { hyprctl clients -j | jq -r 'sort_by(.class) | .[] | select(.class|startswith("sdm-")) | "\(.class)@ws\(.workspace.id)/x\(.at[0])"' | tr '\n' ' '; }
echo "before: $(mon)"
# pointer on the left monitor
./cc.sh action workspace 1 >/dev/null
./cc.sh action showdesktop >/dev/null
echo "hidden: $(mon)"
./cc.sh action showdesktop >/dev/null
echo "after:  $(mon)"
grep -q panicked comp.log && echo PANIC
./unnest.sh >/dev/null 2>&1
