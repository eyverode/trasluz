#!/usr/bin/env bash
# Our part of Console (terminal/lib.rs) in a desktop of its own, without a screen and without touching yours: test/terminal.sh MODULE.so
# It needs GNOME 51 with Console, as in Arch. SHOTS=folder keeps pictures of each step.
set -Eeuo pipefail
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'fusermount3 -uz "$work/run/doc" 2>/dev/null || true; rm -rf "$work"' EXIT # the portal of documents mounts its own there
[[ -z ${SHOTS:-} ]] || mkdir -p "$SHOTS"
mkdir -p "$work"/{home,run,modules} && chmod 700 "$work/run"
cp "$1" "$work/modules/libmacos27-terminal.so"
export HOME=$work/home XDG_RUNTIME_DIR=$work/run MODULES=$work/modules SHELL=/bin/bash LANG=C.UTF-8 XDG_CURRENT_DESKTOP=GNOME XDG_SESSION_TYPE=wayland
export XDG_CONFIG_HOME=$HOME/.config XDG_DATA_HOME=$HOME/.local/share XDG_CACHE_HOME=$HOME/.cache XDG_STATE_HOME=$HOME/.local/state
unset WAYLAND_DISPLAY DISPLAY DBUS_SESSION_BUS_ADDRESS
mkdir -p "$XDG_CONFIG_HOME"
# shellcheck disable=SC2016
dbus-run-session -- bash -c '
  gsettings set org.gnome.shell welcome-dialog-last-shown-version 999 # its welcome would take the keyboard
  gsettings set org.gnome.desktop.interface enable-hot-corners false
  gnome-shell --headless --unsafe-mode --wayland-display=wayland-terminal --virtual-monitor 1366x768 >"$HOME/shell.log" 2>&1 & shell=$!
  WAYLAND_DISPLAY=wayland-terminal timeout 100 python3 "$1/terminal.py" && good=0 || good=1
  kill "$shell"; wait "$shell" 2>/dev/null
  exit $good' - "$here"
