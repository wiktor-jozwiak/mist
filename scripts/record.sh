#!/bin/bash
# Screen recording: record.sh [region|screen] [audio] starts wf-recorder, a second call stops it.
# The island shows a red dot while it records (msg island rec 1|0) and the file when it stops.
# Saved to $MIST_REC_DIR, else Videos/Screen recordings (XDG, "Nagrania ekranu" in Polish).
pidf="${XDG_RUNTIME_DIR:-/tmp}/mist-record.pid"
lockf="${XDG_RUNTIME_DIR:-/tmp}/mist-record.lock"
say() { mist-ui-bin msg island "$@" >/dev/null 2>&1; }

exec 9>"$lockf"
flock -n 9 || exit 0

if [ -f "$pidf" ] && kill -0 "$(cat "$pidf")" 2>/dev/null; then
    pid=$(cat "$pidf")
    kill -INT "$pid"
    # wf-recorder finishes the file on SIGINT
    for _ in $(seq 1 50); do
        kill -0 "$pid" 2>/dev/null || break
        sleep 0.1
    done
    rm -f "$pidf"
    say rec 0
    exit 0
fi
rm -f "$pidf"
command -v wf-recorder >/dev/null || { say show alert "Brak wf-recorder" "zainstaluj pakiet wf-recorder"; exit 1; }

vids=$(xdg-user-dir VIDEOS 2>/dev/null); [ -n "$vids" ] && [ "$vids" != "$HOME" ] || vids="$HOME/Videos"
case "${LANG:-}" in pl*) sub="Nagrania ekranu" word="Nagranie ekranu" at="o" ;; *) sub="Screen recordings" word="Screen recording" at="at" ;; esac
dir="${MIST_REC_DIR:-$vids/$sub}"
mkdir -p "$dir"
ts=$(date +'%Y-%m-%d_%H.%M.%S')
out="$dir/$word ${ts%%_*} $at ${ts#*_}.mp4"

args=(-r "${MIST_REC_FPS:-30}")
if ffmpeg -hide_banner -encoders 2>/dev/null | grep -q 'hevc_nvenc'; then
    args+=(-c hevc_nvenc -p rc=vbr -p "cq=${MIST_REC_CQ:-34}" -p "maxrate=${MIST_REC_MAXRATE:-2500k}" -p bufsize=5000k)
else
    args+=(-c libx264 -p "crf=${MIST_REC_CRF:-30}" -p preset=veryfast)
fi

if [ "${1:-region}" = "region" ]; then
    pkill -x slurp 2>/dev/null
    g=$(slurp -d -b '#00000040' -c '#ff453a' -s '#ffffff10' -w 1 2>/dev/null) || exit 0
    [ -n "$g" ] || exit 0
    args+=(-g "$g")
else
    mon=$(hyprctl monitors -j 2>/dev/null | jq -r '.[] | select(.focused) | .name' 2>/dev/null)
    [ -n "$mon" ] && args+=(-o "$mon")
fi
if [ "${2:-}" != "noaudio" ] && [ "${MIST_REC_AUDIO:-1}" != "0" ]; then
    if [ "${2:-}" = "mic" ]; then
        args+=(-a)
    else
        sink=$(pactl get-default-sink 2>/dev/null)
        if [ -n "$sink" ]; then
            args+=("--audio=${sink}.monitor")
        else
            args+=(-a)
        fi
    fi
fi

# setsid: the recorder outlives this script; the second call stops it through the pid file
setsid wf-recorder "${args[@]}" -f "$out" 9>&- >/dev/null 2>&1 &
echo $! > "$pidf"
sleep 0.3
if kill -0 "$(cat "$pidf")" 2>/dev/null; then
    say rec 1 "$out"
else
    rm -f "$pidf" "$out"
    say show alert "Nagrywanie nie ruszyło" "wf-recorder zakończył się błędem"
fi
