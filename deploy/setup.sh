#!/bin/bash
# Dactile's Oracle machine, made once, as root: everything that needs sudo is
# here, so the owner runs it one time and never again. After it, Dactile is
# put up and kept running by the `dactile` user, who has no sudo.
#
#   sudo bash setup.sh <domain> <dactile.pub> [<pbe domain>] [<backup repository>] [<old domain>]
#
# With a second domain, the machine has two sites: the live one, for the
# people who use Dactile, and the PBE (a test site) where every change goes
# first. Each has its own folder, its own accounts and its own service.
#
# With deploy/yedek/ beside it, sent by first.sh once the backup's keys are
# made (deploy/yedek/anahtar.sh), the sites are closed and sent off this
# machine every hour, by a user of its own.
#
# With an old domain, the one the site had before: its pages lead to the new
# one, and what the desktops connected to it ask for is still answered there.
#
# Ubuntu 24.04 or later on an Ampere (ARM) machine. Safe to run again.

set -euo pipefail

domain=${1:?the domain of the site, e.g. ornek.duckdns.org}
key=${2:?the public key the dactile user is reached with}
pbe=${3:-}
depot=${4:-}
old=${5:-}
here=$(cd "$(dirname "$0")" && pwd)
[ "$(id -u)" = 0 ] || { echo "run it with sudo"; exit 1; }
grep -q '^ssh-' "$key" || { echo "$key is not a public key"; exit 1; }

export DEBIAN_FRONTEND=noninteractive
apt-get update -q

# The web server, the tools to build Dactile and back it up, and what its
# PDFs, imports and OCR call on.
apt-get install -y -q --no-install-recommends \
  caddy git rsync rclone curl ca-certificates build-essential pkg-config \
  texlive-xetex texlive-latex-recommended texlive-latex-extra \
  texlive-lang-european texlive-lang-cyrillic \
  poppler-utils tesseract-ocr tesseract-ocr-tur bubblewrap \
  age python3 \
  fontconfig fonts-texgyre fonts-liberation fonts-dejavu-core fonts-dejavu-extra

# Fonts the page settings offer; one missing from this Ubuntu is no reason to
# stop.
for f in fonts-ebgaramond fonts-libertinus fonts-noto-core fonts-noto-mono fonts-jetbrains-mono; do
  apt-get install -y -q --no-install-recommends "$f" || echo "($f is not in this Ubuntu: skipped)"
done
fc-cache -f >/dev/null

# The user Dactile runs as: no sudo, reached only with the given key. Its
# folder is its own; lingering keeps its service up with no one signed in.
id dactile >/dev/null 2>&1 || useradd --create-home --shell /bin/bash dactile
chmod 700 /home/dactile
install -d -m 700 -o dactile -g dactile /home/dactile/.ssh
install -m 600 -o dactile -g dactile "$key" /home/dactile/.ssh/authorized_keys
loginctl enable-linger dactile

# Oracle's Ubuntu turns away everything but SSH in its own iptables rules,
# besides the Security List in the console: 80 and 443 open before the
# REJECT, and kept over restarts.
for port in 80 443; do
  if ! iptables -C INPUT -p tcp --dport "$port" -m state --state NEW -j ACCEPT 2>/dev/null; then
    at=$(iptables -L INPUT --line-numbers | awk '/REJECT/ { print $1; exit }')
    iptables -I INPUT "${at:-1}" -p tcp --dport "$port" -m state --state NEW -j ACCEPT
  fi
done
if command -v netfilter-persistent >/dev/null; then
  netfilter-persistent save
else
  echo "netfilter-persistent is missing: the ports close again on a restart"
fi

# XeLaTeX runs boxed in with bwrap, which needs a user namespace. Ubuntu
# 24.04 and later keep those from programs AppArmor has no profile for.
if [ "$(sysctl -n kernel.apparmor_restrict_unprivileged_userns 2>/dev/null)" = 1 ] &&
  [ ! -e /etc/apparmor.d/bwrap ] && [ ! -e /etc/apparmor.d/bwrap-userns-restrict ]; then
  cat > /etc/apparmor.d/bwrap <<'PROFILE'
abi <abi/4.0>,
include <tunables/global>

profile bwrap /usr/bin/bwrap flags=(unconfined) {
  userns,
  include if exists <local/bwrap>
}
PROFILE
  apparmor_parser -r /etc/apparmor.d/bwrap || echo "the bwrap profile didn't load: deploy.sh will stop until bwrap starts"
fi

# What went wrong is written to the machine's log, and may name a person's
# user name, a play's file or the address a request came from: it is forgotten
# after thirty days, as the site's text on privacy says.
install -d -m 755 /etc/systemd/journald.conf.d
printf '[Journal]\nMaxRetentionSec=30day\nMaxFileSec=1day\n' > /etc/systemd/journald.conf.d/dactile.conf
systemctl restart systemd-journald

# Caddy: HTTPS with its own Let's Encrypt certificate, renewed by itself, in
# front of Dactile, which listens on this machine alone.
# Each site: its domain, the port its gate listens on, any header more, and
# any other line.
site() {
  cat <<EOF
$1 {
	encode zstd gzip
	request_body {
		max_size 64MB
	}
	header {
		Strict-Transport-Security "max-age=31536000"
		X-Content-Type-Options nosniff
		X-Frame-Options SAMEORIGIN
		Referrer-Policy no-referrer
		-Server
		${3:-}
	}
	${4:-}
	reverse_proxy 127.0.0.1:$2
}
EOF
}
{
  site "$domain" 1430
  # The PBE: no search engine is to list it.
  [ -z "$pbe" ] || site "$pbe" 1431 'X-Robots-Tag "noindex, nofollow"'
  # A domain of one's own (ornek.app) is also asked for with www.
  case $domain in
    *.*.*) ;;
    *) printf 'www.%s {\n\tredir https://%s{uri} 302\n}\n' "$domain" "$domain" ;;
  esac
  # The old domain. A browser would keep a permanent answer for good, so it
  # is told each time.
  [ -z "$old" ] || site "$old" 1430 '' "@pages not path /api/* /indir/*
	redir @pages https://$domain{uri} 302"
} > /etc/caddy/Caddyfile.new
caddy validate --config /etc/caddy/Caddyfile.new --adapter caddyfile >/dev/null
mv /etc/caddy/Caddyfile.new /etc/caddy/Caddyfile
systemctl enable caddy >/dev/null
systemctl reload caddy || systemctl restart caddy

# The backup that leaves the machine: a user of its own, whose keys Dactile's
# user can't read and whose program it can't change.
if [ -s "$here/yedek/yedek.pub" ]; then
  back=/var/lib/dactile-yedek
  id dactile-yedek >/dev/null 2>&1 ||
    useradd --system --home-dir "$back" --shell /usr/sbin/nologin dactile-yedek
  install -d -m 711 -o dactile-yedek -g dactile-yedek "$back"
  # How it went is all that others read here.
  install -d -m 755 -o dactile-yedek -g dactile-yedek "$back/durum" "$back/durum/asil" "$back/durum/deneme"
  install -d -m 700 -o dactile-yedek -g dactile-yedek "$back/.ssh"
  install -d -m 755 /etc/dactile-yedek /usr/local/lib/dactile-yedek
  install -m 644 "$here/yedek/yedek.pub" /etc/dactile-yedek/anahtarlar
  {
    echo "asil /home/dactile/data"
    [ -z "$pbe" ] || echo "deneme /home/dactile/pbe/data"
  } > /etc/dactile-yedek/siteler
  install -m 644 "$here"/yedek/{yedekle.py,geri-yukle.py,OKU.txt} /usr/local/lib/dactile-yedek/
  install -m 644 "$here"/yedek/dactile-yedek.{service,timer} /etc/systemd/system/
  as() { sudo -u dactile-yedek env HOME="$back" "$@"; }
  [ -f "$back/.ssh/id_ed25519" ] || as ssh-keygen -q -t ed25519 -N "" -C dactile-yedek -f "$back/.ssh/id_ed25519"
  # GitHub's own key, as it publishes it: no one stands in for it.
  echo "github.com ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl" > "$back/.ssh/known_hosts"
  chown dactile-yedek:dactile-yedek "$back/.ssh/known_hosts"
  if [ -n "$depot" ]; then
    [ -d "$back/depo/.git" ] || as git init -q -b main "$back/depo"
    as git -C "$back/depo" config user.name Dactile
    as git -C "$back/depo" config user.email dactile@localhost
    as git -C "$back/depo" remote remove origin 2>/dev/null || true
    as git -C "$back/depo" remote add origin "$depot"
  fi
  systemctl daemon-reload
  systemctl enable --now -q dactile-yedek.timer
  systemctl start dactile-yedek.service || true
  journalctl -u dactile-yedek -n 6 --no-pager -o cat
  echo
  echo "The backup's public key, for the private repository (deploy key, with write access):"
  cat "$back/.ssh/id_ed25519.pub"
fi

echo
echo "Done. Dactile is put up from now on as the dactile user."
