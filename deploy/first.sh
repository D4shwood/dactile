#!/bin/bash
# The owner's one command, from their own computer, the one time:
#
#   bash deploy/first.sh
#
# Sends setup.sh to the new machine and runs it there with sudo, signed in
# with the owner's own Oracle key. Reads deploy/site.env (not in git):
#   IP=...          the machine's reserved public IP
#   DOMAIN=...      e.g. ornek.duckdns.org
#   PBE_DOMAIN=...  the test site's, e.g. ornek-pbe.duckdns.org; optional
#   OLD_DOMAIN=...  the one the site had before DOMAIN; optional
#   OWNER_KEY=...   the private key Oracle was given for the machine
#   OWNER=ubuntu    the image's own user
#   YEDEK_DEPO=...  git@github.com:<user>/<private repository>.git, for the
#                   backup; optional
# It can be run again: that is how the backup (deploy/yedek/) is added.

set -euo pipefail
here=$(dirname "$0")
. "$here/site.env"
key=$HOME/.ssh/dactile_oracle
[ -f "$key.pub" ] || ssh-keygen -q -t ed25519 -N "" -C dactile-deploy -f "$key"

to="${OWNER:-ubuntu}@$IP"
opts=(-i "$OWNER_KEY" -o StrictHostKeyChecking=accept-new)
# Everything in a folder only the owner can write, there and gone after.
box=$(mktemp -d)
cp "$here/setup.sh" "$key.pub" "$box/"
public=$HOME/.config/dactile-release/yedek.pub
if [ -s "$public" ]; then
  cp -r "$here/yedek" "$box/yedek"
  cp "$public" "$box/yedek/yedek.pub"
else
  echo "(no backup keys yet: bash deploy/yedek/anahtar.sh)"
fi
there=$(ssh "${opts[@]}" "$to" 'mktemp -d')
scp -q -r "${opts[@]}" "$box/." "$to:$there/"
rm -r -- "$box"
ssh -t "${opts[@]}" "$to" "sudo bash $there/setup.sh '$DOMAIN' $there/dactile_oracle.pub '${PBE_DOMAIN:-}' '${YEDEK_DEPO:-}' '${OLD_DOMAIN:-}'; done=\$?; rm -r $there; exit \$done"
