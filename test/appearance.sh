#!/usr/bin/env bash
# No network, root or GNOME needed. Point the paths of the system to a copy.
set -Eeuo pipefail
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
sed '$d' install.sh > "$work/functions"
# shellcheck disable=SC1091
source "$work/functions"
sudo() { "$@"; }
failure() { failed=1; }
native_program() { echo "$payload" > "$work/$1"; [[ $payload == module ]]; }

source=$PWD
# shellcheck disable=SC2034 # the functions of install.sh read it
declare -A appearance_of
eval "$(grep -oE 'appearance_of=\(.*\)' install.sh | head -1)"
system_programs=$work/system appearance_programs=$work/bin
system_services=$work/services-system appearance_services=$work/services
appearance_module=$work/settings/libmacos27-appearance.so terminal_module=$work/terminal/libmacos27-terminal.so
mkdir "$system_programs" "$system_services"
there() { # PROGRAM NAME: starts with our module, from the menu too
  [[ -x $appearance_programs/$1 ]] && cmp "$source/appearance/launcher" "$appearance_programs/$1"
  grep -Fxq "Exec=$appearance_programs/$1 --gapplication-service" "$appearance_services/$2.service"
}
has() { printf '#!/bin/sh\n' > "$system_programs/$1"; chmod +x "$system_programs/$1"; echo "Exec=$system_programs/$1 --gapplication-service" > "$system_services/$2.service"; }
absent() { [[ ! -e $appearance_module && -z $(find "$appearance_programs" "$appearance_services" -type f 2>/dev/null) ]]; }

failed=0 payload=module
shell=46 add_appearance # neither program
absent
has gnome-control-center org.gnome.Settings
shell=42 add_appearance
absent
shell=46 add_appearance
there gnome-control-center org.gnome.Settings
[[ ! -e $appearance_programs/kgx ]]
has kgx org.gnome.Console
shell=46 add_appearance
there gnome-control-center org.gnome.Settings
there kgx org.gnome.Console
cmp "$work/macos27-appearance" "$appearance_module"
sha256sum "$appearance_programs"/* "$appearance_module" "$appearance_services"/* > "$work/before"
shell=46 add_appearance
(( failed == 0 ))
sha256sum -c --quiet "$work/before"

payload=corrupt
shell=46 add_appearance
(( failed == 1 ))
sha256sum -c --quiet "$work/before"
remove_appearance
absent
remove_appearance
absent

# The terminal has its own module and the same launcher.
failed=0 payload=module
shell=50 add_terminal
[[ ! -e $terminal_module ]]
absent
shell=51 add_terminal # without our part of Settings
there kgx org.gnome.Console
[[ ! -e $appearance_module && ! -e $appearance_programs/gnome-control-center ]]
remove_appearance
there kgx org.gnome.Console
shell=51 add_appearance
shell=51 add_terminal
(( failed == 0 ))
there kgx org.gnome.Console
cmp "$work/macos27-terminal" "$terminal_module"
payload=corrupt
shell=51 add_terminal
(( failed == 1 ))
grep -Fxq module "$terminal_module"
remove_appearance
remove_terminal
remove_terminal
absent
[[ ! -e $terminal_module ]]

# Only the terminal gets the module of the terminal.
launched() { sed 's|exec .*|sh -c '"'"'echo "$GIO_EXTRA_MODULES"'"'"'|' appearance/launcher > "$work/$1"; env -u GIO_EXTRA_MODULES sh "$work/$1"; }
[[ $(launched kgx) == /usr/local/lib/macos27/terminal:/usr/local/lib/macos27/settings ]]
[[ $(launched gnome-control-center) == /usr/local/lib/macos27/settings ]]
