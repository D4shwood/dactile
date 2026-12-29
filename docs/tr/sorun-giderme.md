# Sorun giderme

## Bir satır söz olmuyor

Yalnızca kişiler listesindekiler konuşur. Adı listeye ekle: gri görünen adın üstünde
Tab'a bas. Adla iki nokta satırın başında olmalı.

## PDF çıkmıyor

| Ne oluyor | Ne yapmalı |
|---|---|
| Eski bir `.tex` oyun XeLaTeX istiyor | İçinde kendi TeX komutları vardır: oyunu yeni biçime çevir ya da `texlive-xetex` ve `texlive-latexextra` kur |
| Eski bir `.tex` oyunda hata | Hatanın gösterdiği satıra bak ya da oyunu yeni biçime çevir |
| PDF'te boş kalan harfler | Metinde bozuk karakter (`�`) kalmıştır, çoğunlukla içe aktarmadan; harfi metinde düzelt |

## Oyun salt okunur açılıyor

Oyun başka bir Dactile penceresinde açıktır, onu kapat. Çöken bir uygulamadan kalan
kilit sorun çıkarmaz. Paylaşılan bir oyunda sana yalnızca okuma hakkı verilmiş olabilir.

## Oyunlarım görünmüyor

Listenin altındaki **Arşiv**'e, sonra Ayarlar'daki oyunlar klasörüne bak.

## Eski bir hâline dönmek

Eski hâller `~/.local/share/dactile/history` (Windows'ta `%APPDATA%\dactile\history`)
altında, oyunun adını taşıyan klasördedir. `.dakt` olanlar oyunun tamamıdır, notları ve
panosuyla. 2.1'den önce saklananlar yalnızca metindir.

## Yazım denetimi çalışmıyor

Uygulama açılınca sözlüğün yüklenmesi birkaç saniye sürer. Yalnızca Türkçe oyunlar
denetlenir. Kendi sözlüğünü kullanmak için `tr_TR.aff` ve `tr_TR.dic` dosyalarını
`~/.local/share/hunspell` altına koy.

## Oyun siteye gitmiyor

Oyunun yanındaki söze bak. "Bekliyor": site şu an yanıt vermiyor, sonra yeniden denenir.
"Eski biçimde, eşlenmiyor": oyunu yeni biçime çevir. "İkinci kopya": aynı oyunun iki
dosyası var, yalnızca biri eşlenir.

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
