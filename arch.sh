#!/usr/bin/env bash
# Trasluz on Arch with GNOME: the tools (Node, Python, Obsidian...) and then the desktop. Safe to run again.
#   curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/arch.sh | bash
main() {
  set -Eeuo pipefail
  if (( EUID == 0 )); then echo "Run it as your normal user, without sudo. It asks for the password itself." >&2; exit 1; fi
  [[ -x /usr/bin/pacman ]] || { echo "This script is for Arch Linux." >&2; exit 1; }
  command -v gnome-shell >/dev/null || { echo "It needs the GNOME desktop: sudo pacman -S gnome" >&2; exit 1; }
  [[ -n ${DBUS_SESSION_BUS_ADDRESS:-} ]] || { echo "Open a terminal inside the desktop session and run it there." >&2; exit 1; }
  local here self=$$
  sudo -v
  ( while kill -0 "$self" 2>/dev/null; do sudo -n -v 2>/dev/null || true; sleep 50; done ) & # the password, only once
  keep=$! work=
  trap 'kill "$keep" 2>/dev/null || true; [[ -z $work ]] || rm -rf "$work"' EXIT
  sudo pacman -Syu --needed --noconfirm base-devel git nodejs npm python python-pip python-pipx uv obsidian github-cli \
    ripgrep jq ffmpeg yt-dlp dialog optipng resources </dev/null
  here=$(cd "$(dirname "${BASH_SOURCE[0]:-.}")" && pwd)
  if [[ ! -f $here/extension/metadata.json || ! -f $here/install.sh ]]; then # from "curl | bash"
    work=$(mktemp -d)
    git clone -q --depth 1 https://github.com/eyverode/trasluz.git "$work/macos27"
    here=$work/macos27
  fi
  bash "$here/install.sh" "$@"
}
main "$@"
