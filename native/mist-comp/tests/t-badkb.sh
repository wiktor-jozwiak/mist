#!/bin/sh
# a keyboard layout xkb does not know in comp.conf: the compositor starts with us instead of panicking
D=$(dirname "$0"); cd $D; ./unnest.sh >/dev/null 2>&1
conf=$(mktemp); echo 'keyboard (unset)' >$conf
MIST_COMP_CONFIG=$conf ./nest.sh >/dev/null
export HYPRLAND_INSTANCE_SIGNATURE=$(cat sig)
if ./cc.sh workspaces | grep -q .; then echo "started"; else echo "FAIL: not running"; fi
if grep -q 'using us' comp.log; then echo "fell back to us"; else echo "FAIL: no fallback in the log"; fi
grep -q panicked comp.log && echo PANIC
rm -f $conf; ./unnest.sh >/dev/null 2>&1
