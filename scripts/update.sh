#!/bin/sh
# Mist's updater (Settings > Updates runs it; works from a terminal too).
#   update.sh kind               how this Mist was installed, so what `install` will do:
#       release    the release tarball in ~/.local: downloaded, checked (SHA-256) and swapped in, no root
#       git        a clean checkout on main: git pull --ff-only, then both install.sh (a build)
#       git-dirty  a checkout with local changes or on another branch: never touched
#       arch       the pacman package: packaging/arch of the new release through makepkg -si
#       other      anything else (Fedora package, no write access): only the release page helps
#   update.sh install <version>  the update (0.5.0); progress on stdout: download, verify, install, done
#   update.sh rollback           the version the last `release` update replaced
# MIST_BIN_DIR: where mist-ui-bin is. MIST_UPDATE_RESULT: a file that gets "ok" at the very end.
# MIST_UPDATE_BASE: another place of the release files (tests: file:///...).
# Everything is in functions: the script may replace its own file while it runs.
set -eu
# Settings may be closed half way: a closed stdout must not stop the installation
trap '' PIPE

repo=https://github.com/wiktor-jozwiak/mist
share=$(cd "$(dirname "$0")/.." && pwd -P)
bin=${MIST_BIN_DIR:-$(dirname "$(command -v mist-ui-bin || echo "$HOME/.local/bin/mist-ui-bin")")}
bins="mist-ui-bin mist-wall-bin mist-comp mistd mist-try"

say() { echo "$@" 2>/dev/null || :; }
die() { echo "$*" >&2 2>/dev/null || :; exit 1; }

kind() {
    if [ -e "$share/.git" ]; then
        if [ "$(git -C "$share" symbolic-ref --short -q HEAD)" = main ] &&
            [ -z "$(git -C "$share" status --porcelain --untracked-files=no 2>/dev/null || echo error)" ]; then
            echo git
        else
            echo git-dirty
        fi
    elif command -v pacman >/dev/null && pacman -Qqo "$bin/mist-ui-bin" >/dev/null 2>&1; then
        echo arch
    elif [ "$(uname -m)" = x86_64 ] && [ -f "$bin/mist-ui-bin" ] && [ -w "$bin" ] && [ -w "$share" ] &&
        [ -w "$(dirname "$share")" ] && [ "$(basename "$share")" = shell ]; then
        echo release
    else
        echo other
    fi
}

lock() {
    mkdir -p "$HOME/.cache/mist"
    exec 9>"$HOME/.cache/mist/update.lock"
    flock -n 9 || die "another update is running"
}

# puts the .prev files back over the installed ones
restore() {
    n=0
    for b in $bins; do
        [ -e "$bin/.$b.prev" ] || continue
        mv -f "$bin/.$b.prev" "$bin/$b"; n=$((n + 1))
    done
    if [ -d "$share.prev" ]; then
        rm -rf "$share.bad"
        [ ! -d "$share" ] || mv "$share" "$share.bad"
        mv "$share.prev" "$share"; rm -rf "$share.bad"; n=$((n + 1))
    fi
}

cleanup() {
    code=$?
    trap - EXIT
    [ "$swapping" = 0 ] || { restore; echo "the previous version is back" >&2 2>/dev/null || :; }
    rm -rf "$tmp"
    for b in $bins; do rm -f "$bin/.$b.new"; done
    exit "$code"
}

install_release() {
    ver=$1
    name=mist-v$ver-x86_64
    base=${MIST_UPDATE_BASE:-$repo/releases/download/v$ver}
    proto='=https'; [ -z "${MIST_UPDATE_BASE:-}" ] || proto='=https,file'
    swapping=0
    # next to the data directory: the same file system, so the swap is a rename
    tmp=$(mktemp -d "$(dirname "$share")/.update.XXXXXX")
    trap cleanup EXIT
    trap 'exit 130' INT TERM HUP

    say download
    for f in "$name.tar.gz" "$name.tar.gz.sha256"; do
        curl -fsSL --proto "$proto" --proto-redir "$proto" --retry 2 --connect-timeout 10 --speed-limit 1000 --speed-time 30 \
            -o "$tmp/$f" "$base/$f" || die "download failed: $f"
    done

    say verify
    want=$(cut -d' ' -f1 "$tmp/$name.tar.gz.sha256")
    have=$(sha256sum "$tmp/$name.tar.gz" | cut -d' ' -f1)
    [ -n "$want" ] && [ "$want" = "$have" ] || die "wrong SHA-256 of $name.tar.gz"
    tar -xzf "$tmp/$name.tar.gz" -C "$tmp" --no-same-owner
    new=$tmp/$name
    [ -d "$new/share/mist/native/assets" ] || die "incomplete release: no share/mist"
    for b in $bins; do
        [ -f "$new/bin/$b" ] || die "incomplete release: no $b"
        # a system older than the one it was built on: stop before anything is replaced
        miss=$(ldd "$new/bin/$b" 2>&1 | grep 'not found' | head -1 || :)
        [ -z "$miss" ] || die "$b does not run here: $miss"
    done

    say install
    # the examples may be the user's live Hyprland config: kept, a changed new one goes next to it as .new
    if [ -d "$share/examples" ]; then
        (cd "$share/examples" && find . -type f ! -name '*.new') | while IFS= read -r f; do
            n=$new/share/mist/examples/$f
            if [ -f "$n" ] && ! cmp -s "$n" "$share/examples/$f"; then mv "$n" "$n.new"; fi
            mkdir -p "$(dirname "$n")"
            cp -p "$share/examples/$f" "$n"
        done
    fi
    # copies first (a full disk shows here), renames after
    for b in $bins; do
        install -m 755 "$new/bin/$b" "$bin/.$b.new"
    done
    # leftovers of an older update must not come back with this one's restore
    for b in $bins; do rm -f "$bin/.$b.prev"; done
    rm -rf "$share.prev"
    for b in $bins; do
        [ ! -e "$bin/$b" ] || cp -p "$bin/$b" "$bin/.$b.prev"
    done
    swapping=1
    mv "$share" "$share.prev"
    mv "$new/share/mist" "$share"
    for b in $bins; do mv -f "$bin/.$b.new" "$bin/$b"; done
    # the guard only when missing, as native/install.sh: a local copy may carry its own fallback
    [ -e "$bin/mist-ui" ] || install -m 755 "$new/bin/mist-ui" "$bin/mist-ui"
    swapping=0
    # the apps' launchers and icons: the new version works without them, so a failure here undoes nothing
    if [ -f "$share/scripts/launchers.sh" ]; then
        MIST_BIN_DIR=$bin sh "$share/scripts/launchers.sh" || echo "the app launchers were not installed" >&2 2>/dev/null || :
    fi
}

install_git() {
    cd "$share"
    git pull --ff-only
    scripts/mistd/install.sh
    native/install.sh
}

install_arch() {
    d=$HOME/.cache/mist/pkg
    rm -rf "$d"
    git clone --depth 1 --branch "v$1" "$repo" "$d"
    cd "$d/packaging/arch"
    makepkg -si
    rm -rf "$d"
}

main() {
    case ${1:-} in
    kind) kind ;;
    install)
        ver=${2:-}; ver=${ver#v}
        case $ver in '' | *[!0-9.]*) die "usage: update.sh install <version>, e.g. 0.5.0" ;; esac
        k=$(kind)
        lock
        case $k in
        release) install_release "$ver" ;;
        git) install_git ;;
        arch) install_arch "$ver" ;;
        git-dirty) die "$share has local changes or is not on main: update it with git" ;;
        *) die "this installation cannot update itself: $repo/releases" ;;
        esac
        [ -z "${MIST_UPDATE_RESULT:-}" ] || echo ok >"$MIST_UPDATE_RESULT"
        say done
        ;;
    rollback)
        [ "$(kind)" = release ] || die "rollback is for release installs (a checkout: native/install.sh --rollback)"
        lock
        restore
        [ "$n" -gt 0 ] || die "nothing to roll back"
        ;;
    *) die "usage: update.sh kind | install <version> | rollback" ;;
    esac
}
main "$@"
exit
