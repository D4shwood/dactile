#!/bin/bash
# The Microsoft Store's package (MSIX) from a built dactile.exe:
#
#   packaging/windows/store/pack.sh <dactile.exe> <folder> [<out.msix>]
#
# <folder> is made: the package laid out, as Windows can register it for a
# try (try.ps1). With <out.msix> it is packed too, by the Windows SDK's
# makeappx: on Windows, in Git's bash. The package is not signed: the Store
# signs what is uploaded to it, with Microsoft's certificate.
#
# STORE_NAME, STORE_PUBLISHER and STORE_PUBLISHER_NAME are Partner Center's
# (the app's "Product identity"). Without them it is a package to try, which
# the Store takes for no one's.

set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../../.." && pwd)
exe=$1 folder=$2 out=${3:-}
[ ! -e "$folder" ] || { echo "$folder is already there." >&2; exit 1; }

# 2.1.0-beta.3 is 2.1.3.0 and 2.1.0 is 2.1.99.0, 2.1.1 is 2.1.199.0: the
# Store wants four numbers, the last a 0, each release above the one before.
said=${STORE_VERSION:-$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"/\1/p' "$repo/Cargo.toml")}
[[ $said =~ ^([0-9]+)\.([0-9]+)\.([0-9]+)(-beta\.([0-9]+))?$ ]] || { echo "No Store version for $said." >&2; exit 1; }
beta=${BASH_REMATCH[5]:-99}
[ -z "${BASH_REMATCH[4]}" ] || [ "$beta" -lt 99 ] || { echo "Too many betas: $said." >&2; exit 1; }
version="${BASH_REMATCH[1]}.${BASH_REMATCH[2]}.$((BASH_REMATCH[3] * 100 + beta)).0"

filled() { # a value, safe in the XML and in sed's replacement
  printf '%s' "$1" | sed -e 's/&/\&amp;/g; s/</\&lt;/g; s/"/\&quot;/g' -e 's/[&|\\]/\\&/g'
}
mkdir -p "$folder/Assets"
cp "$exe" "$folder/Dactile.exe"
cp "$here"/*.png "$folder/Assets/"
cp "$repo/LICENSE" "$folder/LICENSE.txt"
sed -e "s|@NAME@|$(filled "${STORE_NAME:-Dactile.Deneme}")|" \
  -e "s|@PUBLISHER@|$(filled "${STORE_PUBLISHER:-CN=Dactile Deneme}")|" \
  -e "s|@PUBLISHER_NAME@|$(filled "${STORE_PUBLISHER_NAME:-Dactile}")|" \
  -e "s|@VERSION@|$version|" "$here/AppxManifest.xml" > "$folder/AppxManifest.xml"
echo "Dactile $said, for the Store $version"

if [ -n "$out" ]; then
  makeappx=$(ls -d "/c/Program Files (x86)/Windows Kits/10/bin/"10.*/x64/makeappx.exe | sort -V | tail -1)
  # Git's bash would take /d and /p for paths.
  MSYS2_ARG_CONV_EXCL='*' "$makeappx" pack /o /d "$(cygpath -w "$folder")" /p "$(cygpath -w "$out")"
fi
