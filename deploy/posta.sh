#!/bin/bash
# Sends one mail from this computer by the service in deploy/site.env, to
# see that its key and its domain work before the sites are given them.
#
#   bash deploy/posta.sh ada@example.com

set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
. "$here/site.env"
[ -n "${1:-}" ] || { echo "To whom: bash deploy/posta.sh <address>"; exit 1; }
[ -n "${MAIL_PASS:-}" ] || { echo "site.env has no MAIL_PASS yet."; exit 1; }
cd "$here/.."
flock ~/.cache/dactile-team/build.lock cargo build -q -p dactile-server
DACTILE_MAIL_URL=$MAIL_URL DACTILE_MAIL_USER=$MAIL_USER DACTILE_MAIL_PASS=$MAIL_PASS DACTILE_MAIL_FROM=$MAIL_FROM \
  target/debug/dactile-gate try-mail "$1"
