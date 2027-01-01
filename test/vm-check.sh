#!/bin/bash
set -eu
export LC_ALL=C.UTF-8
fail=0
check() { if "$@"; then echo "PASS $*"; else echo "FAIL $*"; fail=1; fi; }
key() { gsettings get "$1" "$2" | grep -F -- "$3"; }
int=org.gnome.desktop.interface
check key "$int" gtk-theme MacTahoe-Dark-solid
check key "$int" icon-theme MacTahoe-dark
check key "$int" cursor-theme macOS27-GoldenGate
check key "$int" font-name 'SF Pro Display'
check key "$int" monospace-font-name 'SF Mono'
check key org.gnome.desktop.wm.preferences button-layout 'close,minimize,maximize:'
check key org.gnome.desktop.background picture-uri-dark 'macos27-dark.jpg'
check key org.gnome.desktop.background picture-uri macos27-light.jpg
check key "$int" color-scheme prefer-dark
check key "$int" accent-color blue
check key org.gnome.shell favorite-apps org.gnome.Nautilus
check test -s "$HOME/.config/gtk-4.0/gtk.css"
check systemctl --user is-active macos27-style.service
gnome-extensions list --active | sort > /tmp/active
cat /tmp/active
check test "$(wc -l < "$HOME/.local/share/macos27/last/extensions")" -eq 19
while read -r ext; do
  if [[ $ext == macos27-lock@eyverode ]]; then
    check key org.gnome.shell enabled-extensions "$ext"
    if grep -Fx "$ext" /tmp/active; then fail=1; fi
  else
    check grep -Fx "$ext" /tmp/active
  fi
done < "$HOME/.local/share/macos27/last/extensions"
for uuid in gnome-ui-tune@itstime.tech space-bar@luchrioh Vitals@CoreCoding.com compiz-windows-effect@hermes83.github.com; do
  check grep -Fx "$uuid" /tmp/active
done
check sudo apt-get check
for app in vlc google-chrome-stable gnome-terminal; do check command -v "$app"; done
for mime in image/png image/jpeg image/webp image/bmp image/tiff; do
  check grep -F ': io.github.eyverode.macos27.Photos.desktop' <(LC_ALL=C.UTF-8 gio mime "$mime" | head -1)
done
check diff -u <(tail -n 1 "$HOME/.viewers") <(LC_ALL=C.UTF-8 gio mime image/gif | head -1)
# Check what is actually installed, independent of the installer's exit status.
sums=dist
if [[ $1 == public ]]; then sums=native; fi
asset() {
  local sum
  read -r sum _ < "$sums/macos27-$1-x86_64.sha256" || return 1
  printf '%s  %s\n' "$sum" "$2" | sha256sum -c -
}
check asset notes /usr/local/share/macos27-notes/macos27-notes
check asset photos /usr/local/share/macos27-photos/macos27-photos
check asset setup "$HOME/.local/share/macos27/macos27-setup"
check asset scroll /usr/local/libexec/macos27-scroll
check asset files /usr/lib/*/nautilus/extensions-4/libmacos27-files.so
check asset appearance /usr/local/lib/macos27/settings/libmacos27-appearance.so
exit "$fail"
