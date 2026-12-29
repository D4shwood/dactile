# Başlangıç

Dactile tiyatro oyunu yazmak için bir uygulamadır. Bilgisayarında durur ya da
bir Dactile sitesinde, tarayıcıda açılır; ekran ikisinde de aynıdır.

## Kurulum

**Linux:** [Releases](https://github.com/D4shwood/dactile/releases) sayfasından
AppImage'ı indir, çalıştırılabilir yap, aç:

```sh
chmod +x Dactile-*-x86_64.AppImage
./Dactile-*-x86_64.AppImage
```

**Windows:** Aynı sayfadaki `Dactile-…-kurulum.exe`. Kurulum istemezsen
`…-tasinabilir.zip` dosyasını bir klasöre aç. Windows'ta Dactile şimdilik yalnızca
bir Dactile sitesindeki oyunları açar; **Çevrimiçi** bölümünden sitenin adresiyle
bağlanırsın. İmza sertifikamız olmadığı için Windows ilk açılışta uyarır:
**Ek bilgi › Yine de çalıştır**.

**Tarayıcı:** Seni çağıran kişinin gönderdiği davet linkini aç. Kurulacak bir şey
yok; tablet ve telefonda da çalışır.

Linux'ta isteğe bağlı olanlar:

- **Yazım denetimi için Türkçe Hunspell sözlüğü.** Arch'ta `paru -S hunspell-tr`.
- **XeLaTeX** (`texlive-xetex` ve `texlive-latexextra`). Oyunun PDF'i için gerekmez;
  oyuncu kopyaları, notlu kopyalar ve kitaplar için gerekir.

## İlk açılış

Henüz oyunun yoksa üç yol var:

- **Üç dakikada öğren:** Kısa bir oyun açılır. Sen bir satır yazarsın, karakterler
  cevap verir. Yarıda bırakırsan kaldığı yerden sürer.
- **Yeni bir oyuna başla:** Boş bir sayfa ya da hazır bir iskelet.
- **İçe aktar:** Elindeki Word, PDF, Markdown ya da düz metin.

![Başlangıç ekranı](../start.png)

## İlk oyun

Boş sayfada neyin nereye yazılacağı gri yazıyla söylenir. Yazınca kaybolur, kâğıda
da çıkmaz.

1. Oyunun adını yaz, Enter'a bas. Sonra yazar, sonra kişiler.
2. Kişiler listesine her satıra bir ad yaz.
3. `##` ve bir boşluk sahne açar. Yanına yeri ve zamanı yaz.
4. `ada:` yaz: söz Ada'nındır. Enter sözü karşısındakine verir, Tab konuşanı değiştirir.

```text
Kar Masalı
Yazan: Örnek Yazar

Kişiler:
ADA — Değirmenci
BARAN — Yeğeni

## Değirmen — Akşam

(Rüzgâr. Kapı aralık.)

ADA: Kapıyı kim açık bıraktı?
BARAN: (üşüyerek) Rüzgâr açtı, kar getirdi.
```

Sayfada gördüğün, dosyada olandır. Dactile kendiliğinden kaydeder ve eski hâlleri
saklar.

## İlk PDF

**F5** PDF'i oyunun yanına yazar ve yazının yanında gösterir. Word belgesi için
**Daha › Word'e aktar ve aç**.

## Sonra

- [Yazmak](yazmak.md): yazarken işe yarayan her şey
- [İçe aktarma](ice-aktarma.md): başka yerde yazılmış bir oyunu getirmek
- [Paylaşmak](paylasmak.md): başkalarıyla okumak ve yazmak
