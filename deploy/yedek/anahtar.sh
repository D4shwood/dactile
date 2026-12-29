#!/bin/bash
# The backup's two keys, made on the owner's own computer, once:
#
#   bash deploy/yedek/anahtar.sh
#
# Either opens the whole backup by itself. The server gets the public halves
# alone (first.sh sends them), so it can close files and never open one.

set -euo pipefail
umask 077
command -v age-keygen >/dev/null || { echo "Önce age gerekli:  sudo pacman -S age"; exit 1; }
to=$HOME/Dactile-yedek/anahtarlar
public=$HOME/.config/dactile-release/yedek.pub
# The classic kind, which every age opens: a newer age makes post-quantum ones
# by itself, and the server's (Ubuntu 24.04) doesn't know those.
if [ -s "$public" ] && grep -q '^age1pq1' "$public"; then
  echo "Eski anahtarlar sunucunun tanımadığı türden: kenara alındı, yenileri yapılıyor."
  aside=$to/kullanilmayan-$(date +%s)
  mkdir -p "$aside"
  mv "$to"/anahtar-?.txt "$aside/"
  mv "$public" "$aside/"
fi
if [ -s "$public" ]; then
  echo "Anahtarlar zaten var (açık olanları $public içinde). Yenileri yapılmadı."
  exit 0
fi
mkdir -p "$to" "$(dirname "$public")"
for n in 1 2; do
  age-keygen -pq=false -o "$to/anahtar-$n.txt" 2>/dev/null || age-keygen -o "$to/anahtar-$n.txt" 2>/dev/null
done
for n in 1 2; do age-keygen -y "$to/anahtar-$n.txt"; done > "$public.yeni"
mv "$public.yeni" "$public"
cat <<EOF

İki anahtar hazır:

  $to/anahtar-1.txt   -> parola yöneticine kaydet
  $to/anahtar-2.txt   -> kâğıda yaz ya da güvendiğin birine ver

Her birinde "AGE-SECRET-KEY-" ile başlayan satır anahtarın kendisidir.
İkisini de yerine koyduktan ve geri yükleme denendikten sonra bu iki dosyayı
bilgisayarından sil. Anahtarları hiçbir sohbete yapıştırma.
EOF
