#!/usr/bin/env bash
# One folder of ours in the home: a new installation, one from before it existed, an update, and what --restore leaves. In a home of its own.
set -Eeuo pipefail
here=$(cd "$(dirname "$0")" && pwd)
fail() { echo "FAIL: folder: $*" >&2; exit 1; }
# shellcheck disable=SC1090
source <(sed '$d' "$here/../install.sh")
warn() { echo "$*" >> "$HOME/../said"; }; failure() { warn "$@"; }
snap=; command() { if [[ $* == '-v snap' ]]; then [[ -n $snap ]]; else builtin command "$@"; fi; }
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
put() { mkdir -p "$(dirname "$1")"; echo "${2:-ours}" > "$1"; }

theme() { put "$HOME/.themes/MacTahoe-Light/gtk-3.0/gtk.css" "$1"; put "$HOME/.themes/MacTahoe-Dark/index.theme" "$1"; }
# shellcheck disable=SC2034 # install.sh reads these
use() { # HOME of this case, with the names that main() gives
  HOME=$tmp/$1/home; mkdir -p "$HOME"; export HOME; : > "$tmp/$1/said"
  data=$HOME/.local/share brand=other folder=$HOME/.other last=$data/macos27/last scroll_mark=X-Macos27-Scroll=true
  notes_menu=$HOME/.config/global-menu/shortcuts/apps/macos27-notes.json photos_menu=${notes_menu/notes/photos}
}
user_things() {
  put "$data/gnome-shell/extensions/mine@me/metadata.json" mine; put "$data/icons/Mine/index.theme" mine; put "$data/fonts/Mine.otf" mine
  put "$data/gnome-shell/extensions/Vitals@CoreCoding.com/metadata.json" mine; put "$data/applications/mine.desktop" mine; put "$HOME/.themes/Mine/index.theme" mine
}
install_things() { # what the steps of main() leave
  local dir=$data/gnome-shell/extensions
  rm -rf "$dir/"{kiwi@kemma,Vitals@CoreCoding.com}; put "$dir/kiwi@kemma/metadata.json"; put "$dir/Vitals@CoreCoding.com/metadata.json"
  mkdir -p "$last"; printf '%s\n' Vitals@CoreCoding.com kiwi@kemma > "$last/extensions"
  theme "${1:-ours}"; put "$data/icons/MacTahoe/apps/a.svg"; mkdir -p "$data/icons/MacTahoe-dark"; ln -sfn ../MacTahoe/apps "$data/icons/MacTahoe-dark/apps"
  put "$data/icons/hicolor/128x128/apps/macos27-settings-sound.png"; put "$data/fonts/SFMono-Bold.otf"; put "$data/backgrounds/macos27/a.jpg"
  put "$data/gnome-background-properties/macos27.xml"; put "$HOME/.config/gtk-4.0/gtk.css"; put "$notes_menu"
  put "$data/applications/org.gnome.Calculator.desktop" '# macos27 calculator'; put "$data/applications/gnome-sound-panel.desktop" X-Macos27-Icon=true
}
check() { # what every installation must be
  local hidden real
  hidden=$(cd "$HOME" && ls -A | tr '\n' ' ')
  [[ $hidden == "${1:-.config .local .other }" ]] || fail "in the home: $hidden"
  [[ -z $(find "$HOME" -xtype l) ]] || fail "broken links: $(find "$HOME" -xtype l)"
  real=$(grep -rl ours "$HOME/.local" "$HOME/.config" | grep -v '/fonts/' || true) # -r does not follow links
  [[ -z $real ]] || fail "outside our folder: $real"
  [[ -f $data/fonts/SFMono-Bold.otf && ! -L $data/fonts/SFMono-Bold.otf ]] || fail "the sandbox of WebKit cannot read the fonts"
  [[ $(<"$data/icons/MacTahoe-dark/apps/a.svg") == ours && $(<"$data/themes/MacTahoe-Light/gtk-3.0/gtk.css") == ours* ]] || fail "a link does not arrive"
  [[ $(<"$data/gnome-shell/extensions/mine@me/metadata.json") == mine && ! -L $data/gnome-shell/extensions/mine@me ]] || fail "an extension of the user was moved"
}

use new; user_things; rm -rf "$HOME/.themes" # nothing of ours before
keep_data; backup=$data/macos27/backup-1; mkdir -p "$backup"; already_there > "$backup/had"
[[ $(first_backup) == "$data/macos27/backup-1" ]] || fail "the copy is not found through the link: $(first_backup)"
install_things; put "$data/macos27-notes/notes.db" note; keep_home; check
install_things ours2; put "$data/macos27-notes/notes.db" note2; keep_home; check # an update replaces the links of the themes
[[ $(<"$data/themes/MacTahoe-Light/gtk-3.0/gtk.css") == ours2 && $(<"$folder/notes/notes.db") == note2 ]] || fail "the update kept the old files"
rm "$data/macos27-notes"; keep_data; [[ $(<"$data/macos27-notes/notes.db") == note2 ]] || fail "a lost link is not repaired"
backup=$(first_backup); rm -f "$notes_menu"; empty_folder
[[ ! -e $folder && -z $(find "$HOME" -type l) ]] || fail "after --restore: $(find "$folder" "$HOME" -type l)"
[[ $(<"$data/macos27-notes/notes.db") == note2 && -d $data/macos27/backup-1 && -d $data/gnome-shell/extensions/Vitals@CoreCoding.com && ! -L $data/macos27-notes ]] || fail "something of the user is gone"
[[ ! -e $data/gnome-shell/extensions/kiwi@kemma && ! -e $data/themes/MacTahoe-Light && ! -e $data/fonts/SFMono-Bold.otf && -e $data/fonts/Mine.otf ]] || fail "--restore leaves ours, or takes from the user"

use old; user_things; install_things; put "$data/macos27/backup-0/dconf.ini" old; put "$data/macos27-notes/notes.db" note; put "$data/macos27-photos/originals/a.jpg" photo
before=$(cd "$data" && find macos27 macos27-notes macos27-photos -type f -exec sha256sum {} + | sort)
keep_data; keep_home; check ".config .local .other .themes " # the theme of the user is in .themes
[[ $(cd "$data" && find macos27/ macos27-notes/ macos27-photos/ -type f -exec sha256sum {} + | sort) == "$before" ]] || fail "the change lost data"
backup=$(first_backup); empty_folder
[[ $(cd "$data" && find macos27 macos27-notes macos27-photos -type f -exec sha256sum {} + | sort) == "$before" && ! -e $folder ]] || fail "--restore lost data"
[[ -e $data/gnome-shell/extensions/kiwi@kemma && -e $data/themes/MacTahoe-Light ]] || fail "without a list of what there was, something was deleted"

use both; user_things; put "$data/macos27-notes/notes.db" one; put "$folder/notes/notes.db" two; keep_data
[[ $(<"$data/macos27-notes/notes.db") == one && $(<"$folder/notes/notes.db") == two ]] && grep -q 'files both in' "$tmp/both/said" || fail "two sets of notes: one was replaced"
backup=$data/macos27; empty_folder; [[ $(<"$folder/notes/notes.db") == two ]] || fail "--restore deleted notes that no link reaches"

use snap; snap=1; user_things; keep_data; install_things; keep_home
[[ ! -L $data/fonts/SFMono-Bold.otf && ! -L $data/icons/MacTahoe && -L $data/themes/MacTahoe-Dark ]] || fail "a snap could not read the fonts or the icons"
# Someone who had Bisel: the same files, under the names of now, and nothing of theirs moves.
use bisel; snap=; user_things; folder=$HOME/.bisel shared=$tmp/bisel/shared; install_things
put "$data/macos27/backup-0/dconf.ini" old; put "$data/macos27-notes/notes.db" note
for name in macos27 macos27-lock; do put "$data/gnome-shell/extensions/$name@eyvercc/metadata.json" "\"uuid\": \"$name@eyvercc\", ours"; echo "$name@eyvercc" >> "$last/extensions"; done
keep_data; keep_home; check ".bisel .config .local .themes "
before=$(cd "$data" && find macos27-notes/ macos27/backup-0 -type f -exec sha256sum {} + | sort)
put "$HOME/.config/mimeapps.list" $'[Default Applications]\ntext/plain=io.github.eyvercc.macos27.Notes.desktop\nimage/gif=mine.desktop'
for app in Notes Photos; do put "$shared/applications/io.github.eyvercc.macos27.$app.desktop" "Icon=io.github.eyvercc.macos27.$app"; put "$shared/icons/hicolor/scalable/apps/io.github.eyvercc.macos27.$app.svg"; done
declare -A shell_keys=([favorite-apps]="['io.github.eyvercc.macos27.Notes.desktop', 'mine.desktop']" [enabled-extensions]="['macos27@eyvercc', 'macos27-lock@eyvercc', 'mine@me']" [disabled-extensions]='@as []')
gsettings() { if [[ $1 == get ]]; then echo "${shell_keys[$3]}"; else shell_keys[$3]=$4; fi; }
sudo() { [[ $1 == update-desktop-database ]] || "$@"; }
folder=$HOME/.other
for _ in 1 2; do # the second time there is nothing left to do
  adopt_bisel; keep_data; keep_home; check ".config .local .other .themes "
  left=$(grep -rl eyvercc "$HOME" "$shared" || true)$(find "$HOME" "$shared" -name '*eyvercc*')
  [[ -z $left && ! -e $HOME/.bisel ]] || fail "names of Bisel are left: $left"
  [[ ${shell_keys[favorite-apps]} == "['io.github.eyverode.macos27.Notes.desktop', 'mine.desktop']" && ${shell_keys[enabled-extensions]} == "['macos27@eyverode', 'macos27-lock@eyverode', 'mine@me']" && ${shell_keys[disabled-extensions]} == '@as []' ]] || fail "the settings of Bisel: ${shell_keys[*]}"
  [[ $(cd "$data" && find macos27-notes/ macos27/backup-0 -type f -exec sha256sum {} + | sort) == "$before" && -L $data/gnome-shell/extensions/macos27-lock@eyverode && -e $shared/applications/io.github.eyverode.macos27.Photos.desktop ]] || fail "coming from Bisel lost something"
done
use twice; folder=$HOME/.bisel; put "$data/macos27-notes/notes.db" one; keep_data; folder=$HOME/.other; put "$folder/notes/notes.db" two; adopt_bisel
[[ $(<"$data/macos27-notes/notes.db") == one && $(<"$folder/notes/notes.db") == two ]] || fail "two folders: one was replaced"
echo "ok   folder"
