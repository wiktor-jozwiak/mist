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

# Encoder. NVENC when the driver runs it (ffmpeg newer than the driver lists hevc_nvenc and then fails at start:
# "Driver does not support the required nvenc API version"), so a one-frame probe decides, once per boot.
# Else x265: at the same picture quality (SSIM) ~35 % smaller than x264 (measured 2026-12-20 on a 31 s desktop clip:
# x264 crf 34 5.3 MB, x265 veryfast crf 37 3.6 MB, both SSIM 0.92). MIST_REC_ENC=x264 for old players.
args=(-r "${MIST_REC_FPS:-30}")
encf="${XDG_RUNTIME_DIR:-/tmp}/mist-record.enc"
enc=${MIST_REC_ENC:-}
if [ -z "$enc" ]; then
    [ -s "$encf" ] && enc=$(cat "$encf")
    if [ -z "$enc" ]; then
        if timeout 5 ffmpeg -v quiet -f lavfi -i nullsrc=s=256x256:d=0.2 -c:v hevc_nvenc -f null - >/dev/null 2>&1; then enc=nvenc; else enc=x265; fi
        echo "$enc" > "$encf"
    fi
fi
case "$enc" in
    nvenc) args+=(-c hevc_nvenc -p rc=vbr -p "cq=${MIST_REC_CQ:-36}" -p "maxrate=${MIST_REC_MAXRATE:-1800k}" -p bufsize=3600k) ;;
    x264)  args+=(-c libx264 -p "crf=${MIST_REC_CRF:-34}" -p preset=veryfast) ;;
    *)     args+=(-c libx265 -p "crf=${MIST_REC_CRF:-37}" -p preset=veryfast) ;;
esac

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
