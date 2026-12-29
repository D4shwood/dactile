# <picture><source media="(prefers-color-scheme: dark)" srcset="docs/logo/gece.svg"><img alt="Dactile" src="docs/logo/gunduz.svg" height="72"></picture>

[English](README.md)

Dactile tiyatro oyunu yazmak için bir uygulama: Linux'ta, Windows'ta ve tarayıcıda.

Düz yazı yazarsın. Adlar kenarda durur, söz tek hizada akar, sahneler kendi numarasını
alır, Enter sözü cevap verene verir. Sayfada gördüğün dosyada olandır; öğrenilecek komut
yoktur.

![Yazı ekranı](docs/writer.png)

```text
## Değirmen — Akşam

(Rüzgâr. Kapı aralık.)

ADA: Kapıyı kim açık bıraktı?
BARAN: (üşüyerek) Rüzgâr açtı, kar getirdi.
```

## Neler yapar

- **Seninle yazar.** Boş sayfada neyin nereye geleceğini gri yazı söyler; bir tanıtma
  oyunu uygulamayı üç dakikada, yazdırarak öğretir.
- **Oyunun tamamını gösterir.** Uzunluğu kadar yer tutan sahneler, kartların asıldığı bir
  pano, her karaktere bir sayfa.
- **Basar.** F5 oyunu yazının yanında PDF yapar, başka bir şey kurmak gerekmez. Word
  belgesi, oyuncu kopyaları ve notlu kopyalar da var.
- **Paylaşır.** Bir Dactile sitesinde oyun adla ya da linkle paylaşılır; birkaç kişi canlı
  okur, yazar, kenarına not düşer.
- **İçe aktarır.** Word, PDF, taranmış sayfa, Markdown, düz metin ve ciltler dolusu oyun.
- **Korur.** Kendiliğinden kaydeder, eski hâlleri saklar, silmek yerine arşivler. Bir siteye
  bağlıysa oyunlarını orada da tutar, iki yerde yazılanı birleştirir.

![Pano](docs/board.png)

## Kurulum

[Releases](https://github.com/D4shwood/dactile/releases) sayfasından:

- **Linux:** `Dactile-…-x86_64.AppImage`. Çalıştırılabilir yap (`chmod +x`), aç.
- **Windows:** `Dactile-…-kurulum.exe` ya da kurulumsuz `…-tasinabilir.zip`. İmzasız
  olduğu için Windows uyarır: **Ek bilgi › Yine de çalıştır**.
- **Tarayıcı:** Bir Dactile sitesine davetle. Kendi siteni kurmak için
  [docs/web.md](docs/web.md).

Başka bir şey gerekmez: Türkçe sözlük de PDF'leri dizen de içinde. XeLaTeX
(`texlive-xetex`, `texlive-latexextra`) yalnızca içinde kendi TeX'i olan eski `.tex`
oyunlar içindir.

## Kılavuz

[Başlangıç](docs/tr/baslangic.md) ·
[Yazmak](docs/tr/yazmak.md) ·
[Paylaşmak](docs/tr/paylasmak.md) ·
[Sahneye hazırlık](docs/tr/sahneye-hazirlik.md) ·
[İçe aktarma](docs/tr/ice-aktarma.md) ·
[Sorun giderme](docs/tr/sorun-giderme.md)

## Dosya

Bir `.dakt` oyunun tamamıdır: metni, notları, panosu, dağıtımları ve nasıl basıldığı.
İçinde düz yazı duran bir zip'tir, Dactile olmadan da okunur. 2.0'dan önce yazılan oyunlar
`.tex` dosyasıdır; onlar da açılır, sen evet deyince yeni biçime çevrilir, eski dosyaya
dokunulmaz.

Eski oyunların yazımı **tiyatro** XeLaTeX sınıfıdır: [tex/](tex/) içinde durur,
[kendi sayfası](docs/tr/tiyatro-sinifi.md) vardır. Sınıf
[tiyatro-latex](https://github.com/D4shwood/tiyatro-latex)'ten doğdu; karakterlerin komut
olması fikri Davide Fauri'nin [theatre.cls](https://github.com/DavideFauri/theatre)
sınıfından gelir, kodu burada kullanılmaz.

## Kaynaktan

Rust, Node.js ve WebKitGTK; sonra `app/` içinde `npm install` ve `npm run tauri dev`.
Kodun düzeni [CLAUDE.md](CLAUDE.md)'dedir. `mcp/` bir yapay zekânın oyunları okumasını, not
bırakmasını ve `--read-only` ile açılmadıysa değiştirmesini sağlar.

Terminal sürümü Dactile Light emekli; son sürümü
[0.3.0-beta.2](https://github.com/D4shwood/dactile/releases/tag/v0.3.0-beta.2).

## Lisans

GPL-3.0-or-later, uygulama da sınıf da. Bkz. [LICENSE](LICENSE).
