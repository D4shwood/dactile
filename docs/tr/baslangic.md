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
`…-tasinabilir.zip` dosyasını bir klasöre aç. İmza sertifikamız olmadığı için Windows ilk açılışta uyarır:
**Ek bilgi › Yine de çalıştır**.

**Tarayıcı:** Seni çağıran kişinin gönderdiği davet linkini aç. Kurulacak bir şey
yok; tablet ve telefonda da çalışır.

Türkçe sözlük ve PDF'leri dizen program uygulamanın içindedir. **XeLaTeX**
(`texlive-xetex` ve `texlive-latexextra`) yalnızca içinde kendi TeX komutları olan eski
`.tex` oyunlar için gerekir.

## İlk açılış

Henüz oyunun yoksa üç yol var:

- **Üç dakikada öğren:** Kısa bir oyun açılır. Sen bir satır yazarsın, karakterler
  cevap verir. Hiçbir işaret bilmen gerekmez: kim konuşuyor, yönerge ve sahne sayfanın
  altındaki düğmelerdedir. Takılırsan **Benim yerime yap** çıkar. Yarıda bırakırsan
  kaldığı yerden sürer; **Eğitimi bırak** dersen bir daha sorulmaz.
- **Yeni bir oyuna başla:** Boş bir sayfa. İlk oyununda sırayla adı, kişileri, sahneyi
  ve ilk sözü sorar; **Atla** ile geçersin.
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

Bunları ezberlemeden de olur: sayfanın altındaki düğmeler aynı işi yapar. Adsız bir satır
yazıp bir ada basarsan söz onun olur, **Yönerge**'ye basarsan parantezini alır. Düğmeler
ilk oyununda açıktır; **Kapat** ile gider, **Ayarlar › Yazı düğmeleri** ile döner.

Sayfada gördüğün, dosyada olandır. Dactile kendiliğinden kaydeder ve eski hâlleri
saklar.

## İlk PDF

**F5** PDF'i oyunun yanına yazar ve yazının yanında gösterir. Word belgesi için
**Daha › Word'e aktar ve aç**.

## Sonra

- [Yazmak](yazmak.md): yazarken işe yarayan her şey
- [İçe aktarma](ice-aktarma.md): başka yerde yazılmış bir oyunu getirmek
- [Paylaşmak](paylasmak.md): başkalarıyla okumak ve yazmak
