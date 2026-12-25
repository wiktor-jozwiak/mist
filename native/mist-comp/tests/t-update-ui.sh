#!/bin/bash
# Settings > Updates: a click on Update installs a made-up release (t-update.sh has the script's own cases), a
# click on Restart opens Settings again from the new binary. Own HOME and PID namespace: "restart the shell"
# must not find the real one. Headless mist-comp, no network.
D=$(cd "$(dirname "$0")" && pwd); cd $D; ./unnest.sh >/dev/null 2>&1
unshare -Up --map-current-user --fork --mount-proc true 2>/dev/null || { echo "skipped: no user namespaces here"; exit 0; }
SRC=$(cd ../../.. && pwd); UI=$SRC/native/target/release/mist-ui; RT=$XDG_RUNTIME_DIR
W=$(mktemp -d /tmp/mist-updui.XXXX); H=$W/home; B=$H/.local/bin; S=$H/.local/share/mist/shell; N=mist-v9.9.9-x86_64
mkdir -p $W/rt $W/rel $B $S/native $S/scripts $W/$N/bin $W/$N/share/mist/native $W/$N/share/mist/scripts $H/.config/mist $H/.local/share/fonts
cp $UI $B/mist-ui-bin; cp -r $SRC/native/assets $S/native/; cp $SRC/scripts/update.sh $S/scripts/
cp -r $S/native/assets $W/$N/share/mist/native/; cp $S/scripts/update.sh $W/$N/share/mist/scripts/
cp $UI $W/$N/bin/mist-ui-bin; for b in mist-ui mist-wall-bin mist-comp mistd mist-try; do cp "$(type -P true)" $W/$N/bin/$b; done
(cd $W && tar czf rel/$N.tar.gz $N && cd rel && sha256sum $N.tar.gz >$N.tar.gz.sha256)
OUT=DP-3 SIZE=1280x800 ./nest.sh >/dev/null; export HYPRLAND_INSTANCE_SIGNATURE=$(cat sig)
env HOME=$H XDG_DATA_HOME= MIST_DIR= MIST_LANG=pl MIST_LATEST=9.9.9 MIST_UPDATE_BASE=file://$W/rel WAYLAND_DISPLAY=$RT/$(cat sock) XDG_RUNTIME_DIR=$W/rt \
  setsid unshare -Up --map-current-user --fork --kill-child --mount-proc sh -c "$B/mist-ui-bin settings updates; sleep 8" >client.log 2>&1 & echo $! >client.pid
timeout 8 sh -c "until hyprctl clients -j | jq -e '.[0].address' >/dev/null; do sleep 0.2; done" || { echo "FAIL no window"; ./cc.sh windows; ./unnest.sh >/dev/null 2>&1; rm -rf $W; exit 1; }
sleep 1.5
R=0; ino=$(stat -c %i $B/mist-ui-bin)
# the window's corner; the row's button is 110 px from its right edge, 281 px down
eval "$(hyprctl clients -j | jq -r '.[0] | "X=\(.at[0]) Y=\(.at[1]) P=\(.address)"')"; echo "at $X,$Y"
click() { ./cc.sh motion $((X + 1010)) $((Y + 281)) >/dev/null; ./cc.sh button left press >/dev/null; ./cc.sh button left release >/dev/null; }
click
timeout 15 sh -c "until [ -d $S.prev ] && [ -x $B/mistd ]; do sleep 0.2; done"; sleep 0.7
[ "$(stat -c %i $B/mist-ui-bin)" != "$ino" ] && [ -x $B/mistd ] && echo "ok   Update installed the release" || { echo "FAIL nothing installed"; R=1; }
click
timeout 10 bash -c "until a=\$(hyprctl clients -j | jq -r '.[0].address // empty') && [ -n \"\$a\" ] && [ \"\$a\" != $P ]; do sleep 0.2; done" \
  && echo "ok   Restart opened Settings again" || { echo "FAIL no new Settings window"; R=1; }
grep -q panicked comp.log client.log && { echo PANIC; R=1; }
./unnest.sh >/dev/null 2>&1; rm -rf $W
exit $R
