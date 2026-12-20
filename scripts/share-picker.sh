#!/bin/sh
# xdph's custom_picker_binary (~/.config/hypr/xdph.conf, set by start-mist): Mist's screen sharing picker.
# xdph runs it by its path alone, so the subcommand needs this wrapper.
bin=$HOME/.local/bin/mist-ui-bin
[ -x "$bin" ] || bin=$(command -v mist-ui-bin) || exit 1
exec "$bin" share-picker "$@"
