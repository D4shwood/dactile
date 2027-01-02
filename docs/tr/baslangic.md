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
  cevap verir. Bildiğin gibi yazarsın, öğrenilecek işaret yoktur. Takılırsan
  **Benim yerime yap** çıkar. Yarıda bırakırsan kaldığı yerden sürer; **Eğitimi bırak**
  dersen bir daha sorulmaz.
- **Yeni bir oyuna başla:** Boş bir sayfa. İlk oyununda sırayla adını, sahneyi ve ilk
  sözleri sorar; **Atla** ile geçersin.
- **Word ya da PDF'ten getir:** Elindeki oyun. Birkaç soru sorar, gerisini kendi yapar.
  Altındaki **örnek Word** ve **örnek PDF** ile önce deneyebilirsin.

![Başlangıç ekranı](../start.png)

## İlk oyun

Word'de nasıl yazıyorsan öyle yaz. Dactile ne olduğunu anlar ve dizer:

1. Oyunun adını yaz, Enter'a bas.
2. `Sahne 1` yaz, Enter'a bas, yerini yaz. `2. Sahne: Bahçe` ve `1. Perde` de olur.
3. `Deniz: Uyumadın mı?` yaz: söz Deniz'indir ve Deniz kişilere eklenir. Yanlış anladıysa
   yanındaki **Geri al**'a bas. Adı ayrı satırda, büyük harfle yazmak da olur.
4. Enter sözü karşısındakine verir, Tab konuşanı değiştirir.
5. Birinin yaptığını parantez içinde yaz: `(Kapı çalar.)`

Word'den kopyaladığın bir oyunu da sayfaya yapıştırabilirsin.

Sayfa dolunca şöyle bir oyun olur; dosyada sahnenin başında `##` durur:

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

Sayfanın üstündeki düğmeler de aynı işi yapar (telefonda altta dururlar). Adsız bir satır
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
