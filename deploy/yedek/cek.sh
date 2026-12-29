#!/bin/bash
# The owner's own copy, on their own computer, unencrypted: whoever takes the
# server, GitHub or the Drive doesn't have this one.
#
#   bash deploy/yedek/cek.sh kur    once: a copy now, then one every week
#
# It brings the history the server keeps of each site (backup.sh) over SSH
# into ~/Dactile-yedek: `asil.git`, `deneme.git`, a tag for every copy, so
# that nothing the server does later takes an earlier one away; and beside
# them `asil/` and `deneme/`, the last copy as plain files.

set -euo pipefail
umask 077
conf=$HOME/.config/dactile-release/yedek.env
to=$HOME/Dactile-yedek

if [ "${1:-}" = kur ]; then
  . "$(dirname "$0")/../site.env"
  mkdir -p "$(dirname "$conf")" ~/.local/bin ~/.config/systemd/user
  echo "IP=$IP" > "$conf"
  install -m 700 "$0" ~/.local/bin/dactile-yedek-cek
  cat > ~/.config/systemd/user/dactile-yedek-cek.service <<'EOF'
[Unit]
Description=Dactile'ın haftalık kopyası bu bilgisayara

[Service]
Type=oneshot
ExecStart=%h/.local/bin/dactile-yedek-cek
Nice=10
EOF
  cat > ~/.config/systemd/user/dactile-yedek-cek.timer <<'EOF'
[Unit]
Description=Dactile'ın haftalık kopyası bu bilgisayara

[Timer]
OnCalendar=weekly
RandomizedDelaySec=1h
Persistent=true

[Install]
WantedBy=timers.target
EOF
  systemctl --user daemon-reload
  systemctl --user enable --now -q dactile-yedek-cek.timer
  exec ~/.local/bin/dactile-yedek-cek
fi

. "$conf"
failed=
one() {
  local name=$1 from=$2 repo=$to/$1.git
  [ -d "$repo" ] || git init -q --bare -b main "$repo"
  # What a server sends is looked at before it is kept, and no old state is
  # ever thrown away.
  GIT_SSH_COMMAND="ssh -i $HOME/.ssh/dactile_oracle -o BatchMode=yes -o ConnectTimeout=30" \
    git -C "$repo" -c transfer.fsckObjects=true fetch -q --no-tags "dactile@$IP:$from" "+main:refs/heads/main" || return 1
  git -C "$repo" tag -f "kopya-$(date +%F)" main >/dev/null
  local new
  new=$(mktemp -d "$to/.$name.XXXXXX")
  git -C "$repo" archive main | tar -x -C "$new" || return 1
  if [ -d "$to/$name" ]; then
    mv "$to/$name" "$new.eski"
  fi
  mv "$new" "$to/$name"
  case $new in "$to/.$name."*) [ ! -d "$new.eski" ] || rm -r -- "$new.eski" ;; esac
  echo "$name: $(git -C "$repo" log -1 --format=%cd --date=format:'%d.%m.%Y %H:%M' main) hali, $(find "$to/$name" -name '*.dakt' -o -name '*.tex' | wc -l) oyun dosyası"
}
mkdir -p "$to"
one asil data || failed="$failed asil"
one deneme pbe/data || failed="$failed deneme"
if [ -n "$failed" ]; then
  echo "alınamadı:$failed" >&2
  notify-send "Dactile yedeği" "Bu haftaki kopya alınamadı:$failed" 2>/dev/null || true
  exit 1
fi
