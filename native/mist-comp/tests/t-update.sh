#!/bin/bash
# scripts/update.sh against a made-up release in a made-up home (no network, no compositor): the swap, the kept
# user files, a wrong checksum, a failure half way, rollback, the kinds of installation
SRC=$(cd "$(dirname "$0")/../../.." && pwd)
W=$(mktemp -d /tmp/mist-upd.XXXX); trap 'rm -rf "$W"' EXIT
unset XDG_DATA_HOME
export HOME=$W/home MIST_BIN_DIR=$W/home/.local/bin MIST_UPDATE_BASE=file://$W/rel
S=$HOME/.local/share/mist/shell; B=$MIST_BIN_DIR; bad=0
ok() { if (eval "$2"); then echo "ok   $1"; else echo "FAIL $1"; bad=1; fi; }
BINS="mist-ui-bin mist-wall-bin mist-comp mistd mist-try"

mkdir -p "$B" "$S/native/assets" "$S/scripts" "$S/examples/hyprland" "$W/rel"
for b in $BINS; do echo "old $b" >"$B/$b"; done
echo "my guard" >"$B/mist-ui"; echo old >"$S/native/assets/a"; echo "my config" >"$S/examples/hyprland/mist.lua"
cp "$SRC/scripts/update.sh" "$S/scripts/"

N=mist-v9.9.9-x86_64; R=$W/$N
mkdir -p "$R/bin" "$R/share/mist/native/assets" "$R/share/mist/scripts" "$R/share/mist/examples/hyprland"
for b in $BINS mist-ui; do cp "$(type -P true)" "$R/bin/$b"; done
echo new >"$R/share/mist/native/assets/a"; echo "new config" >"$R/share/mist/examples/hyprland/mist.lua"
cp "$SRC/scripts/update.sh" "$SRC/scripts/launchers.sh" "$R/share/mist/scripts/"
mkdir -p "$R/share/mist/native/dist" "$R/share/mist/native/assets/icons/hicolor/scalable"
cp -r "$SRC/native/dist/applications" "$R/share/mist/native/dist/"
cp -r "$SRC/native/assets/icons/hicolor/scalable/apps" "$R/share/mist/native/assets/icons/hicolor/scalable/"
pack() { (cd "$W" && tar czf rel/$N.tar.gz $N && cd rel && sha256sum $N.tar.gz >$N.tar.gz.sha256); }
clean() { [ -z "$(find "$HOME/.local" -name '*.new' ! -path '*/examples/*' -o -name '.update.*' -o -name 'shell.bad')" ]; }
U=$S/scripts/update.sh

ok "kind: release" '[ "$(sh $U kind)" = release ]'
ok "a bad version is refused" '! sh $U install "9.9;id" 2>/dev/null'

pack; echo "0000  $N.tar.gz" >"$W/rel/$N.tar.gz.sha256"
ok "a wrong checksum is refused" '! sh $U install 9.9.9 >/dev/null 2>$W/err && grep -q SHA-256 $W/err'
ok "and changes nothing" 'grep -q "old mist-comp" $B/mist-comp && grep -q old $S/native/assets/a && clean'

rm "$R/bin/mistd"; pack
ok "an incomplete release is refused" '! sh $U install 9.9.9 >/dev/null 2>&1 && grep -q "old mistd" $B/mistd && clean'
cp "$(type -P true)" "$R/bin/mistd"; pack

# the third binary's rename fails: everything has to come back
mkdir -p "$W/fake"; cat >"$W/fake/mv" <<EOF
#!/bin/sh
case "\$*" in *.mist-comp.new*) exit 1 ;; esac
exec $(type -P mv) "\$@"
EOF
chmod +x "$W/fake/mv"
ok "a rename that breaks half way stops it" '! PATH=$W/fake:$PATH sh $U install 9.9.9 >/dev/null 2>&1'
ok "and the old version is back" 'grep -q "old mist-ui-bin" $B/mist-ui-bin && grep -q "old mist-comp" $B/mist-comp && grep -q old $S/native/assets/a && clean'

ok "install" '[ "$(MIST_UPDATE_RESULT=$W/res sh $U install v9.9.9 | tr "\n" " ")" = "download verify install done " ] && grep -q ok $W/res'
ok "new binaries and data" 'for b in $BINS; do cmp -s $B/$b $R/bin/$b && [ -x $B/$b ] || exit 1; done; grep -q new $S/native/assets/a && clean'
L=$HOME/.local/share/applications
ok "launchers and icons" '[ $(ls $L/mist-*.desktop | wc -l) = $(ls $SRC/native/dist/applications/*.desktop | wc -l) ] && grep -q "^Exec=$B/mist-ui-bin settings" $L/mist-settings.desktop && [ -f $HOME/.local/share/icons/hicolor/scalable/apps/mist-files.svg ]'
ok "own guard and config kept" 'grep -q "my guard" $B/mist-ui && grep -q "my config" $S/examples/hyprland/mist.lua && grep -q "new config" $S/examples/hyprland/mist.lua.new'
ok "rollback" 'sh $U rollback && grep -q "old mistd" $B/mistd && grep -q old $S/native/assets/a'
ok "a second rollback has nothing" '! sh $U rollback 2>/dev/null'
# Settings closed half way: nobody reads the progress
sh "$U" install 9.9.9 2>/dev/null | true; sleep 1
ok "a closed stdout does not stop it" 'cmp -s $B/mistd $R/bin/mistd && clean'

G=$W/src; mkdir -p "$G/scripts"; cp "$SRC/scripts/update.sh" "$G/scripts/"
(cd "$G" && git init -q -b main && git add . && git -c user.name=t -c user.email=t@t commit -qm t)
ok "kind: git" '[ "$(sh $G/scripts/update.sh kind)" = git ]'
echo "# x" >>"$G/scripts/update.sh"
ok "kind: git-dirty, refused" '[ "$(sh $G/scripts/update.sh kind)" = git-dirty ] && ! sh $G/scripts/update.sh install 9.9.9 2>/dev/null'
exit $bad
