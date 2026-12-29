#!/bin/bash
# A site's plays and settings, kept as they were every hour: a Git
# repository in its own folder, on this machine. It answers "how was this
# play yesterday", not "the machine is gone": what leaves the machine is
# deploy/yedek/yedekle.py's, closed, and once a week the owner's own computer
# takes a copy of this history (deploy/yedek/cek.sh).
#
# How it went is left in cache/backup, for the server to say on the start
# screen while there is no other backup.

set -uo pipefail
data=${DACTILE_DATA:-$HOME/data}
cd "$data" || exit 1
error=
said() {
  mkdir -p cache
  {
    [ -n "$error" ] || echo "ok=$(date +%s)"
    [ -z "$error" ] || grep -s '^ok=' cache/backup
    echo "away=0"
    echo "error=$error"
  } > cache/backup.new && mv cache/backup.new cache/backup
}
trap said EXIT

if [ ! -d .git ]; then
  git init -q -b main
  git config user.name "Dactile"
  git config user.email "dactile@localhost"
fi
# Made again from the plays at will, or not the plays at all. The plays'
# earlier versions are left out too: this repository keeps them itself. Each
# is named from the top: a play called "Home" is a play.
{
  for at in "" "/people/*"; do
    for d in cache home uploads share/Trash share/dactile/history share/dactile/dict; do
      echo "$at/$d/"
    done
  done
  cat <<'EOF'
/gate/secret/
*.aux
*.log
*.out
*.toc
*.pdf
*.synctex.gz
*.xdv
*.lock
*-lock
EOF
} > .gitignore

git add -A || error="git add"
git diff --cached --quiet || git commit -q -m "Yedek $(date '+%Y-%m-%d %H:%M')" || error="git commit"
