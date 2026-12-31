#!/bin/bash
# Dactile put up on the Oracle machine as the `dactile` user, with no sudo:
#
#   bash deploy/deploy.sh pbe     the trial site (PBE_DOMAIN), first
#   bash deploy/deploy.sh live    the real one (DOMAIN), with what the
#                                 trial site already runs, and nothing else
#   ... --no-desktop              without building the desktops for it
#   ... --no-windows              with Linux's desktop alone
#
# The two are apart: each its own folder, accounts, plays and service. The
# trial site lives in ~/pbe and listens on 1431; it is backed up too
# (backup-pbe.timer), and its page says it is a trial.
#
# The interface is built here; the server is built there, as the machine is
# ARM; then the service restarts. What is put up is the committed tree: with
# changes not committed yet it stops. The server put up before stays beside
# the new one as bin/dactile-server.before (and dactile-gate.before), to
# go back to.
# The desktop of the same commit is built here too, signed with the key in
# ~/.config/dactile-release/updater.key (never in the repository), and put
# in the site's /indir/: desktops linked to the site update themselves to it
# (app/src-tauri/src/site.rs, "updating"). Windows's is built here as well,
# with cargo-xwin and NSIS (deploy/kurulum.md, "Windows").
# Reads deploy/site.env (IP, DOMAIN; GOOGLE_ID and GOOGLE_SECRET if people
# are to sign in with Google; MAIL_URL, MAIL_USER, MAIL_PASS, MAIL_FROM for
# the mail service invitations and new passwords go by). People have
# accounts: the owner invites them from the site's settings, or with
# deploy/people.sh.

set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(dirname "$here")
. "$here/site.env"
case ${1:-} in
  live) home=/home/dactile; port=1430; domain=$DOMAIN; unit=dactile.service; conf=dactile-server; stage= ;;
  pbe)
    [ -n "${PBE_DOMAIN:-}" ] || { echo "site.env has no PBE_DOMAIN."; exit 1; }
    home=/home/dactile/pbe; port=1431; domain=$PBE_DOMAIN; unit=dactile-pbe.service; conf=dactile-pbe; stage=pbe ;;
  *) echo "Which site: bash deploy/deploy.sh pbe | live"; exit 1 ;;
esac
desktop=1
windows=1
for o in "${@:2}"; do
  case $o in
    --no-desktop) desktop= windows= ;;
    --no-windows) windows= ;;
    *) echo "No such option: $o" >&2; exit 1 ;;
  esac
done
# Tauri's installer is a 32-bit one: makensis with NSIS's 32-bit stubs
# (deploy/nsis-x86.sh).
nsis="$HOME/.cache/dactile-nsis/bin"
if [ -n "$windows" ] && ! { command -v cargo-xwin && [ -x "$nsis/makensis" ]; } >/dev/null; then
  echo "Windows's desktop needs cargo-xwin and deploy/nsis-x86.sh run once (deploy/kurulum.md), or add --no-windows."
  exit 1
fi
key="$HOME/.config/dactile-release/updater.key"
if [ -n "$desktop" ] && [ ! -f "$key" ]; then
  echo "No signing key at $key for the desktop: make one (npx tauri signer generate -w $key), or add --no-desktop."
  exit 1
fi
to="dactile@$IP"
ssh=(ssh -i "$HOME/.ssh/dactile_oracle" -o StrictHostKeyChecking=accept-new)
run() { "${ssh[@]}" "$to" "$@"; }
put() { rsync -a --delete -e "${ssh[*]}" "$@"; }

if ! git -C "$repo" diff --quiet HEAD; then
  echo "There are changes not committed: commit them first, or what is put up is not what git has."
  exit 1
fi
commit=$(git -C "$repo" rev-parse HEAD)
if [ "$1" = live ]; then
  tried=$(run 'cat ~/pbe/commit 2>/dev/null' || true)
  if [ "$tried" != "$commit" ]; then
    echo "The trial site doesn't run this commit: put it up there first (bash deploy/deploy.sh pbe), try it, then here."
    exit 1
  fi
fi

# The plays people write are TeX, and XeLaTeX reads what it is told to: it
# runs boxed in, or nothing is put up.
# Each person's server is in a box of its own too (server/src/boxed.rs), and
# XeLaTeX's opens inside that one: tried here as they run.
sys='--ro-bind /usr /usr --ro-bind-try /lib /lib --ro-bind-try /lib64 /lib64 --ro-bind-try /bin /bin'
if ! run "bwrap --unshare-user --unshare-pid --unshare-ipc --unshare-uts --unshare-cgroup-try --die-with-parent --new-session --cap-drop ALL $sys --dev /dev --proc /proc --tmpfs /tmp -- bwrap --unshare-all --unshare-user --disable-userns --die-with-parent --new-session --cap-drop ALL $sys --dev /dev --tmpfs /tmp /usr/bin/true"; then
  echo "bwrap doesn't start for the dactile user (or the machine doesn't answer): nothing is put up, as plays would run unboxed. Run setup.sh again, or see docs/web.md."
  exit 1
fi

echo "== interface"
(cd "$repo/app" && npm run --silent build:web -- --logLevel warn)

echo "== source"
src=$(mktemp -d /tmp/dactile-deploy.XXXXXX)
git -C "$repo" archive HEAD Cargo.lock core backend server tex examples | tar -x -C "$src"
# A workspace of the server and what it is made of: the desktop app and
# Dactile Light aren't built there.
{
  printf '[workspace]\nresolver = "3"\nmembers = ["core", "backend", "server"]\n\n'
  git -C "$repo" show HEAD:Cargo.toml | sed -n '/^\[workspace.package\]/,$p'
} > "$src/Cargo.toml"
# What was built there before stays, or every deploy builds it all again.
put --exclude /target "$src/" "$to:src/"
case $src in /tmp/dactile-deploy.*) rm -r -- "$src" ;; esac

echo "== build (the first one fetches Rust and takes a while)"
run "bin=$home/bin bash -s" <<'EOF'
set -euo pipefail
[ -x ~/.cargo/bin/cargo ] || curl -sSf https://sh.rustup.rs | sh -s -- -y -q --profile minimal
cd ~/src && ~/.cargo/bin/cargo build -q --release -p dactile-server
mkdir -p "$bin"
for program in dactile-server dactile-gate; do
  cp target/release/$program "$bin/.$program.new"
  [ ! -f "$bin/$program" ] || cp "$bin/$program" "$bin/$program.before"
  mv "$bin/.$program.new" "$bin/$program"
done
EOF

echo "== interface, dictionary, services"
run "mkdir -p ~/dict ~/bin ~/.config/systemd/user $home/web"
# The desktop handed out (indir/) is put there apart, below.
put --exclude /indir "$repo/app/dist-web/" "$to:$home/web/"
for f in /usr/share/hunspell/tr_TR.aff /usr/share/hunspell/tr_TR.dic; do
  [ -f "$f" ] && put "$f" "$to:dict/"
done
put "$here/backup.sh" "$to:bin/backup.sh"
put "$here/dactile.service" "$here/dactile-pbe.service" "$here/backup.service" "$here/backup.timer" "$here/backup-pbe.service" "$here/backup-pbe.timer" "$to:.config/systemd/user/"

if [ -n "$desktop" ]; then
  echo "== desktop (built here, signed, handed out by the site)"
  # Its version carries the commit's time: a desktop takes it when its own
  # is older (build.rs stamps each the same way).
  version=$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"/\1/p' "$repo/Cargo.toml")
  announced="$version+$(git -C "$repo" log -1 --format=%ct)"
  # A desktop takes only what was signed for the very version the site
  # announces, the time too; `tauri build` signs for the bare one.
  sign() {
    (cd "$repo/app" && TAURI_SIGNING_PRIVATE_KEY="$(cat "$key")" TAURI_SIGNING_PRIVATE_KEY_PASSWORD="" \
      npx --no-install tauri signer sign --app-version "$announced" "$1" >/dev/null)
    base64 -d "$1.sig" | grep -qP "\tversion:\Q$announced\E$" || { echo "$1 is not signed for $announced: nothing is handed out." >&2; exit 1; }
  }
  "$repo/packaging/ocr-bundle.sh" "$repo/target/ocr"
  deskconf=$(mktemp /tmp/dactile-desk.XXXXXX.json)
  # The desktop's own OCR build (tauri.ocr.json), with the signed update.
  python3 -c 'import json,sys; c=json.load(open(sys.argv[1])); c["bundle"]["createUpdaterArtifacts"]=True; print(json.dumps(c))' \
    "$repo/app/src-tauri/tauri.ocr.json" > "$deskconf"
  (cd "$repo/app" && NO_STRIP=true TAURI_SIGNING_PRIVATE_KEY="$(cat "$key")" TAURI_SIGNING_PRIVATE_KEY_PASSWORD="" \
    flock "$HOME/.cache/dactile-team/build.lock" npm run --silent tauri build -- --bundles appimage --config "$deskconf" >/dev/null)
  case $deskconf in /tmp/dactile-desk.*) rm -- "$deskconf" ;; esac
  image=$(ls -t "$repo"/target/release/bundle/appimage/*.AppImage | head -1)
  sign "$image"
  platforms=$(printf '"linux-x86_64":{"url":"https://%s/indir/Dactile.AppImage","signature":"%s"}' "$domain" "$(cat "$image.sig")")
  if [ -n "$windows" ]; then
    echo "== Windows's desktop"
    (cd "$repo/app" && PATH="$nsis:$PATH" TAURI_SIGNING_PRIVATE_KEY="$(cat "$key")" TAURI_SIGNING_PRIVATE_KEY_PASSWORD="" \
      flock "$HOME/.cache/dactile-team/build.lock" npm run --silent tauri build -- \
      --runner cargo-xwin --target x86_64-pc-windows-msvc --bundles nsis \
      --config '{"bundle":{"createUpdaterArtifacts":true}}' >/dev/null)
    setup=$(ls -t "$repo"/target/x86_64-pc-windows-msvc/release/bundle/nsis/*-setup.exe | head -1)
    sign "$setup"
    platforms+=$(printf ',"windows-x86_64":{"url":"https://%s/indir/Dactile-kurulum.exe","signature":"%s"}' "$domain" "$(cat "$setup.sig")")
    # The portable copy the site hands out: the same exe in a folder, in a
    # zip. It updates itself to the exe alone, signed here
    # (app/src-tauri/src/site.rs, "portable").
    portable=$(mktemp -d /tmp/dactile-portable.XXXXXX)
    mkdir "$portable/Dactile"
    cp "$repo/target/x86_64-pc-windows-msvc/release/dactile.exe" "$portable/Dactile.exe"
    sign "$portable/Dactile.exe"
    cp "$portable/Dactile.exe" "$repo/packaging/windows/OKU.txt" "$portable/Dactile/"
    python3 -c 'import sys, zipfile, pathlib
d = pathlib.Path(sys.argv[1])
with zipfile.ZipFile(d / "Dactile-tasinabilir.zip", "w", zipfile.ZIP_DEFLATED) as z:
    for f in ("Dactile/Dactile.exe", "Dactile/OKU.txt"):
        z.write(d / f, f)' "$portable"
    platforms+=$(printf ',"windows-x86_64-portable":{"url":"https://%s/indir/Dactile.exe","signature":"%s"}' "$domain" "$(cat "$portable/Dactile.exe.sig")")
  fi
  latest=$(mktemp /tmp/dactile-latest.XXXXXX.json)
  printf '{"version":"%s","pub_date":"%s","platforms":{%s}}\n' \
    "$announced" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$platforms" > "$latest"
  run "mkdir -p $home/web/indir"
  # The image first: the list never names one that isn't there yet.
  put "$image" "$to:$home/web/indir/Dactile.AppImage"
  if [ -n "$windows" ]; then
    put "$setup" "$to:$home/web/indir/Dactile-kurulum.exe"
    put "$portable/Dactile.exe" "$portable/Dactile-tasinabilir.zip" "$to:$home/web/indir/"
    case $portable in /tmp/dactile-portable.*) rm -r -- "$portable" ;; esac
  fi
  put "$latest" "$to:$home/web/indir/latest.json"
  case $latest in /tmp/dactile-latest.*) rm -- "$latest" ;; esac
fi

# Each person may keep two gigabytes; past that they can't upload more.
# XeLaTeX boxed in: checked above, and the server won't start without it.
box='DACTILE_SANDBOX=bwrap\n'
# How the backup went: the one that leaves the machine once it is set up
# (deploy/yedek/), before that the hourly one here.
backup=$home/data/cache/backup
sent=/var/lib/dactile-yedek/durum/$([ "$1" = live ] && echo asil || echo deneme)
! run "test -d $sent" || backup=$sent/backup
# Signing in with Google, once site.env has the OAuth client's id and secret.
google=
if [ -n "${GOOGLE_ID:-}" ] && [ -n "${GOOGLE_SECRET:-}" ]; then
  google="DACTILE_GOOGLE_ID=$GOOGLE_ID\nDACTILE_GOOGLE_SECRET=$GOOGLE_SECRET\n"
fi
# Mail for invitations and new passwords, once site.env has the service's
# SMTP: MAIL_URL (smtps://host:465), MAIL_USER, MAIL_PASS, MAIL_FROM.
# Try it first, from here: bash deploy/posta.sh <address>
mail=
if [ -n "${MAIL_URL:-}" ] && [ -n "${MAIL_PASS:-}" ]; then
  mail="DACTILE_MAIL_URL=$MAIL_URL\nDACTILE_MAIL_USER=${MAIL_USER:-}\nDACTILE_MAIL_PASS=${MAIL_PASS:-}\nDACTILE_MAIL_FROM=${MAIL_FROM:-Dactile <dactile@$domain>}\n"
fi
# Accounts anyone may open, on the real site alone: OPEN=100 lets people sign
# up until it has a hundred. It needs the mail above.
open=
if [ "$1" = live ] && [ -n "${OPEN:-}" ]; then open="DACTILE_OPEN=$OPEN\n"; fi
# The text on privacy and use, by the day it came into force
# (deploy/metin/2027-01-15.md): the owner's own, not in the repository. The
# ones put there before stay. With none, no one signs up uninvited.
terms=
if ls "$here"/metin/????-??-??.md > /dev/null 2>&1; then
  run "mkdir -p $home/metin"
  put "$here"/metin/????-??-??.md "$to:$home/metin/"
  terms="DACTILE_TERMS=$home/metin\n"
fi
trial=
[ -z "$stage" ] || trial="DACTILE_STAGE=$stage\n"
printf '%b' "$box$google$mail$open$terms$trial"'DACTILE_SITE=https://'"$domain"'\nDACTILE_HOME='"$home"'/data\nDACTILE_WEB='"$home"'/web\nDACTILE_ADDR=127.0.0.1:'"$port"'\nDACTILE_SECURE=1\nDACTILE_DICT=/home/dactile/dict\nDACTILE_BACKUP='"$backup"'\nDACTILE_QUOTA_MB=2048\n' |
  run "umask 077 && mkdir -p ~/.config/$conf && cat > ~/.config/$conf/env"

# Both sites are backed up: friends write real plays on the trial one too.
timer=backup.timer
[ "$1" = live ] || timer=backup-pbe.timer
run "systemctl --user daemon-reload && systemctl --user enable --now -q $unit $timer && systemctl --user restart $unit"
sleep 2
echo "== check"
run "systemctl --user is-active $unit"
[ "$1" = live ] || run "echo $commit > ~/pbe/commit"
code=$(curl -s -o /dev/null -w '%{http_code}' "https://$domain/api/version" || true)
echo "https://$domain/api/version: $code (401 is right: signed out)"
echo "People and their links: bash deploy/people.sh $1 people | add <id> <name> [--owner] | reset <id> | remove <id>"
