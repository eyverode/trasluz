#!/usr/bin/env bash
# Called by macOS 27 after installing MacTahoe, before creating the launchers.
set -euo pipefail
mode=${1:-install}
case $mode in install|update) ;; *) exit 2 ;; esac
[[ ${MACOS27_SKIP_CHROME:-0} != 1 ]] || exit 0
if [[ $(uname -m) != x86_64 ]]; then
  echo "    Google Chrome for Linux needs amd64. Keeping your browser."
  exit 0
fi

declare -F apt_get >/dev/null || apt_get() { sudo DEBIAN_FRONTEND=noninteractive apt-get "$@" </dev/null; } # the one of install.sh waits for its turn

here=$(cd "$(dirname "$0")" && pwd)
state=$HOME/.local/share/macos27/chrome
setup=$HOME/.local/share/macos27/macos27-setup
if [[ $mode == update ]]; then
  # Updates do not reinstall a removed app or change someone's choice of browser.
  [[ -f $state/previous.json && -x /usr/bin/google-chrome-stable ]] || exit 0
fi
mkdir -p "$state"
install -m 644 "$here/restore.sh" "$state/"
rm -f "$state"/{desktop,system}.py # of older versions
if [[ $mode == install ]]; then
  "$setup" desktop remember
fi

if [[ ! -x /usr/bin/google-chrome-stable && -x /usr/bin/pacman ]]; then
  if command -v yay >/dev/null; then
    yay -S --needed --noconfirm --answerdiff None --answerclean None google-chrome </dev/null
  else # the same recipe of the AUR, without a helper
    work=$(mktemp -d /tmp/macos27-chrome.XXXXXXXX)
    trap 'rm -rf "$work"' EXIT
    git clone -q --depth 1 https://aur.archlinux.org/google-chrome.git "$work/google-chrome"
    (cd "$work/google-chrome" && makepkg -si --needed --noconfirm </dev/null)
  fi
elif [[ ! -x /usr/bin/google-chrome-stable ]]; then
  # Download via a signed APT index. No global apt-key trust or duplicate source.
  # Chrome's own package sets up its update channel.
  work=$(mktemp -d /tmp/macos27-chrome.XXXXXXXX)
  trap 'rm -rf "$work"' EXIT
  chmod 755 "$work"
  curl -fsSL --retry 4 --proto '=https' --proto-redir '=https' \
    https://dl.google.com/linux/linux_signing_key.pub -o "$work/google.asc"
  cat > "$work/chrome.sources" <<EOF
Types: deb
URIs: https://dl.google.com/linux/chrome/deb/
Suites: stable
Components: main
Architectures: amd64
Signed-By: $work/google.asc EB4C1BFD4F042F6DDDCCEC917721F63BD38B4796
EOF
  chmod 644 "$work/google.asc" "$work/chrome.sources"
  apt=(-o "Dir::Etc::sourcelist=$work/chrome.sources" -o Dir::Etc::sourceparts=-
    -o APT::Get::List-Cleanup=0 -o Acquire::Retries=4)
  apt_get "${apt[@]}" -o APT::Update::Error-Mode=any -qq update
  (cd "$work" && apt-get "${apt[@]}" -qq download google-chrome-stable:amd64 </dev/null)
  apt_get -y -qq --no-remove install "$work"/google-chrome-stable_*_amd64.deb
fi
"$setup" desktop "$mode"

# What a new profile starts with, and the start page. A profile that already exists is not changed:
# the page would replace its new tab, so there it needs MACOS27_CHROME_START_PAGE=1.
profile=$HOME/.config/google-chrome
page=()
if [[ $mode == install && ( ! -e "$profile/Local State" || ${MACOS27_CHROME_START_PAGE:-0} == 1 ) ]]; then
  page=(--start-page)
fi
if [[ $mode == install && ! -e "$profile/Local State" ]]; then # no welcome screen on the first start
  mkdir -p "$profile"
  echo '{"browser":{"first_run_finished":true}}' > "$profile/Local State"
fi
if [[ $mode == install || -e /usr/local/share/macos27-chrome/installed ]]; then
  command -v openssl >/dev/null || apt_get install -y -qq openssl >/dev/null
  sudo "$setup" system install "$here/start-page" "${page[@]}" </dev/null
fi
if [[ ! -e /usr/local/share/macos27-chrome/start-page.crx ]]; then
  echo "    Chrome profiles that already exist stay as they are. For the Golden Gate look: Settings > Appearance > Use GTK."
fi
