# Sorun giderme

## Bir satır söz olmuyor

Yalnızca kişiler listesindekiler konuşur. Adı listeye ekle: gri görünen adın üstünde
Tab'a bas. Adla iki nokta satırın başında olmalı.

## PDF çıkmıyor

| Ne oluyor | Ne yapmalı |
|---|---|
| Oyuncu kopyası, notlu kopya ya da kitap çıkmıyor | Bunlar XeLaTeX ister: `texlive-xetex` ve `texlive-latexextra` kur |
| Eski bir `.tex` oyunda hata | Hatanın gösterdiği satıra bak ya da oyunu yeni biçime çevir |
| PDF'te boş kalan harfler | Metinde bozuk karakter (`�`) kalmıştır, çoğunlukla içe aktarmadan; harfi metinde düzelt |

## Oyun salt okunur açılıyor

Oyun başka bir Dactile penceresinde açıktır, onu kapat. Çöken bir uygulamadan kalan
kilit sorun çıkarmaz. Paylaşılan bir oyunda sana yalnızca okuma hakkı verilmiş olabilir.

## Oyunlarım görünmüyor

Listenin altındaki **Arşiv**'e, sonra Ayarlar'daki oyunlar klasörüne bak.

## Eski bir hâline dönmek

Eski hâller `~/.local/share/dactile/history` altında, oyunun adını taşıyan klasördedir.
Yalnızca metni tutarlar; notlar ve pano oyunun kendi dosyasındadır.

## Yazım denetimi çalışmıyor

`tr_TR.aff` ve `tr_TR.dic` dosyaları `~/.local/share/hunspell` ya da
`/usr/share/hunspell` altında olmalı.

## Taranmış PDF kötü okunuyor

Önizlemede **OCR ile yeniden oku** düğmesini dene. Hâlâ kötüyse bölümleri Belge
sekmesinde elle işaretle.

## Windows uyarı veriyor

İmza sertifikamız yok. **Ek bilgi › Yine de çalıştır**. Dosya 0 KB'a düşüyorsa
antivirüs karantinaya almıştır: Windows Güvenliği › Koruma geçmişi › **Geri yükle**.

## Dosyalar

| Dosya | Ne işe yarar |
|---|---|
| `oyun.dakt` | Oyunun tamamı: metin, notlar, pano, dağıtımlar, baskı ayarları |
| `oyun.pdf` | F5'in yazdığı PDF |
| `oyun-0.2.dakt` | Taslak |
| `oyun-kopyalar/` | Oyuncu kopyaları |
| `oyun-tablo.csv`, `oyun-tablo.pdf` | Sahne ve rol tablosu |
| `.oyun.dakt.dactile-lock` | Oyun açıkken duran kilit |
| `.arsiv/` | Arşivlenen oyunlar, oyunlar klasöründe |
| `~/.config/dactile/config.toml` | Ayarlar |
| `~/.config/dactile/templates` | Kendi şablonların |

`.dakt` bir zip dosyasıdır; Dactile olmadan da açılır, içindeki metin düz yazıdır.
