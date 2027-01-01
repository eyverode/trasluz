#!/usr/bin/env bash
# The buttons of macOS in Telegram and the round ones of the title bars, on the desktop that run.sh has installed, which calls this.
set -Eeuo pipefail
here=$(cd "$(dirname "$0")" && pwd)
. "$here/end.sh"
(( $(gnome-shell --version | grep -oE '[0-9]+' | head -1) >= 45 )) || exit 0 # they are part of our extension
sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends python3-gi python3-gi-cairo gir1.2-gtk-4.0 gir1.2-gdkpixbuf-2.0 </dev/null >/dev/null
systemctl --user mask --runtime --now xdg-desktop-portal xdg-desktop-portal-gnome xdg-desktop-portal-gtk 2>/dev/null || true
export XDG_CURRENT_DESKTOP=ubuntu:GNOME
gnome-shell --headless --unsafe-mode --wayland-display=wayland-lights --virtual-monitor 1920x1080 >/out/lights.log 2>&1 & pid=$!
bad=0
WAYLAND_DISPLAY=wayland-lights timeout 100 python3 "$here/lights.py" || bad=1
WAYLAND_DISPLAY=wayland-lights timeout 30 python3 "$here/headers.py" || { echo "FAIL: buttons of a title bar that are not round"; bad=1; }
end "$pid" || bad=1
if grep -A12 -E 'JS ERROR.*[Ll]ights|lights\.js' /out/lights.log | head -40; then bad=1; fi
(( bad == 0 )) || { echo "FAIL: the buttons of macOS, see above" >&2; exit 1; }
