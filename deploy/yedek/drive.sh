#!/bin/bash
# Google Drive joined to the backup, once, by the owner:
#
#   bash deploy/yedek/drive.sh
#
# rclone on the server asks Google; its question comes through this
# connection to the owner's own browser. It is allowed the files it makes
# itself (`drive.file`), and no other on that Drive.

set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
. "$here/site.env"
echo "Birazdan bir adres yazılacak: tarayıcında aç, Google hesabını seç, izin ver."
ssh -t -L 53682:127.0.0.1:53682 -i "$OWNER_KEY" "${OWNER:-ubuntu}@$IP" \
  "sudo -u dactile-yedek env HOME=/var/lib/dactile-yedek rclone config create drive drive scope=drive.file --all=false >/dev/null &&
   sudo systemctl start dactile-yedek.service; sudo journalctl -u dactile-yedek -n 5 --no-pager -o cat"
