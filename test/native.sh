#!/usr/bin/env bash
# No network or root needed. Exercise both delivery paths, even before the first release.
set -Eeuo pipefail
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
source=$work/repo
mkdir -p "$source"/{dist,native}
sed '$d' install.sh > "$work/functions"
# shellcheck disable=SC1091
source "$work/functions"
uname() { echo "$cpu"; }
curl() {
  [[ $* == *"/native-v1/$asset "* ]] && cp "$work/download" "${!#}"
}
for cpu in x86_64 aarch64; do
  asset=sample-$cpu
  printf '%s' "$asset" > "$work/download"
  cp "$work/download" "$source/dist/$asset"
  sha256sum "$work/download" > "$source/native/$asset.sha256"
  cp "$source/native/$asset.sha256" "$source/dist/"
  MACOS27_SOURCE=$source native_program sample
  cmp "$work/download" "$work/sample"
  echo corrupt > "$source/dist/$asset"
  if MACOS27_SOURCE=$source native_program sample; then exit 1; fi
  MACOS27_SOURCE='' native_program sample
  cmp "$work/download" "$work/sample"
  echo corrupt > "$work/download"
  if MACOS27_SOURCE='' native_program sample; then exit 1; fi
done
cpu=unsupported
if native_program sample; then exit 1; fi
