#!/bin/sh
# Screen and window sharing through xdph with Mist's own picker (share.rs): the real chain, one frame of each stream.
# xdg-desktop-portal + xdph on the headless mist-comp, a script for xdph's picker, one frame of each stream.
# xdph shares a window by its wlr-foreign-toplevel handle (capture_toplevel_with_wlr_toplevel_handle) and
# checks every frame's size against the dmabuf offer (none: it renegotiates forever and no frame comes).
D=$(cd "$(dirname "$0")" && pwd); cd $D; ./unnest.sh >/dev/null 2>&1
X=/usr/lib/xdg-desktop-portal-hyprland
[ -x $X ] && command -v gst-launch-1.0 >/dev/null || { echo "skip: needs xdg-desktop-portal-hyprland and gstreamer"; exit 0; }
B=$(cd ../../target/release/examples 2>/dev/null && pwd)/busy
[ -x "$B" ] || (cd ../.. && cargo build -q --release -p mist-comp --example busy)
B=$(cd ../../target/release/examples && pwd)/busy
T=$(mktemp -d); mkdir -p $T/hypr $T/xdg-desktop-portal
printf 'screencopy_dmabuf on\n' > $T/comp.conf
printf '[preferred]\ndefault=none\norg.freedesktop.impl.portal.ScreenCast=hyprland\n' > $T/xdg-desktop-portal/mist-portals.conf
# the picker: Mist's own (mist-ui-bin share-picker), answered with Enter once its window is up; the one screen
# is preselected. (t-xdph.sh answers with a script instead.)
M=$(cd ../../target/release && pwd)/mist-ui
# xdph runs the binary by its path alone: a wrapper (scripts/share-picker.sh)
printf '#!/bin/sh\nexec %s share-picker "$@"\n' $M > $T/pick.sh; chmod +x $T/pick.sh
printf 'screencopy {\n  custom_picker_binary = %s\n}\n' $T/pick.sh > $T/hypr/xdph.conf
MIST_COMP_CONFIG=$T/comp.conf ./nest.sh >/dev/null
WAYLAND_DISPLAY=$(cat sock) BUSY_ID=castme BUSY_SIZE=300x200 BUSY_MS=100 setsid "$B" >/dev/null 2>&1 & echo $! > client.pid
timeout 10 sh -c "until ./cc.sh windows | grep -q castme; do sleep 0.1; done"
R=0
for what in screen window; do
  ( timeout 30 sh -c "until ./cc.sh windows | grep -q mist-share; do sleep 0.2; done"; sleep 1.5; [ $what = window ] && { ./cc.sh key 15 press; ./cc.sh key 15 release; sleep 0.3; ./cc.sh key 106 press; ./cc.sh key 106 release; sleep 0.3; }; ./cc.sh key 28 press; ./cc.sh key 28 release ) >/dev/null 2>&1 &
  echo $what > $T/what; rm -f $T/f.raw
  WAYLAND_DISPLAY=$(cat sock) XDG_CURRENT_DESKTOP=mist XDG_CONFIG_HOME=$T \
    timeout 40 dbus-run-session -- sh -c "
      $X > $T/xdph-$what.log 2>&1 &
      sleep 0.5; /usr/lib/xdg-desktop-portal > $T/xdp.log 2>&1 &
      sleep 1; python3 -I $D/xdph-cast.py $([ $what = window ] && echo 2 || echo 1) $T/f.raw" > $T/cast.out 2>&1
  python3 - $what $T/f.raw "$(grep -m1 '^stream' $T/cast.out)" <<'P' || R=1
import sys, os
what, f, line = sys.argv[1:4]
ok = line.startswith('stream ') and os.path.exists(f)
w, h = map(int, line.split()[1].split('x')) if ok else (0, 0)
d = open(f, 'rb').read() if ok else b''
frames = len(d) // (w * h * 3) if w else 0
px = d[-w * h * 3:] if frames else b''
if what == 'window':
    # the busy client fills its buffer with 0x60 grey
    good = sum(1 for i in range(0, len(px), 3) if px[i:i+3] == b'\x60\x60\x60')
else:
    good = sum(1 for i in range(0, len(px), 3) if px[i:i+3] != b'\0\0\0')
okk = frames >= 1 and good * 10 >= w * h * (9 if what == 'window' else 1)
print(("ok  " if okk else "FAIL") + f" {what}: {line or 'no stream'}, {frames} frames, {good} of {w*h} pixels as expected")
sys.exit(0 if okk else 1)
P
  [ $R = 0 ] || { cat $T/cast.out | grep -v "^ " | tail -6; grep -E 'ERR|CRIT|Incompat' $T/xdph-$what.log | head -5; }
done
grep -q 'panicked' comp.log && { echo "FAIL mist-comp panicked"; R=1; }
cp -r $T /tmp/claude-1000/s/858603258742/scratchpad/xt 2>/dev/null; ./unnest.sh >/dev/null 2>&1; rm -rf $T
exit $R
