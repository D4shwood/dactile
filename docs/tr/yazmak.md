# Yazmak

Oyunu düz yazıyla yazarsın. Adlar kenarda, söz tek hizada durur; öğrenilecek komut
yoktur, birkaç işaret yeter.

![Yazı ekranı](../writer.png)

## Söz ve yönerge

| Yaz | Sonuç |
|---|---|
| `ada:` satır başında | Ada'nın sözü; adın yazımını listeden alır |
| Adın ilk harfleri | Kişi önerileri, cevap verecek olan önce; Enter ya da Tab seçer |
| Sözden sonra Enter | Cevap verenin sözü |
| Boş sözde Enter | Konuşmadan çıkar |
| Söz başlamadan Tab | Konuşanı değiştirir |
| `(` boş satırda | Yönerge: *(Işıklar açılır.)* |
| `(` sözün içinde | Nasıl söylendiği: *(gülerek)* |
| `> … <` | Ortada duran yönerge |
| `> …` | Sağa yaslanan yönerge |

Söz, altındaki satırlarla boş satıra kadar sürer ve her satır kâğıtta da ayrı satırdır;
şiir ve şarkı için ek bir şey gerekmez. Parantez ve tırnak kendiliğinden kapanır.

Yalnızca kişiler listesindekiler konuşur. `Not: kar yağacak` yazarsan bu bir söz
değil, düz yazıdır.

## Kişiler

Oyunun başındaki `Kişiler:` satırının altında her satır bir kişidir:

```text
Kişiler:
ADA* — Değirmenci
BARAN (Baran Usta) — Yeğeni
Köylüler:
  CEM
  DENİZ — Çoban
(SES)
Diğerleri: Askerler, çocuklar
```

| Yazım | Anlamı |
|---|---|
| `ADA — Değirmenci` | Ad ve açıklama |
| `ADA*` | Başrol; son hâlin kapağında da yazar |
| `BARAN (Baran Usta)` | Kişiler sayfasında görünecek ad |
| `Köylüler:` ve altında içeriden yazılanlar | Bir grup |
| `(SES)` | Konuşur ama kişiler sayfasında yoktur |
| `Diğerleri: …` | Yalnızca topluca anılanlar |

Listede olmayan bir ad yazınca Dactile onu gri sorar; Tab kişiyi listeye ekler.

**Karakterler** herkesin sahnelerini uzunlukları kadar çizer. Bir ada tıklayınca o
kişinin kendi sayfası açılır.

![Karakterler](../cast.png)

## Başlıklar

Satır başındaki `#` ne açabileceğini gösterir.

| Yaz | Ne yapar |
|---|---|
| `## Değirmen — Akşam` | Sahne; numarası kendiliğinden gelir |
| `## [2.1] Değirmen` | Numarasını senin verdiğin sahne |
| `## Önsahne: Meydan` | Numarasız ön sahne |
| `# Kar Yağarken` | Perde |
| `# Önsöz` | Kendi sayfasında önsöz |
| `# Notlar` | Kendi sayfasında rejisöre notlar |

Sahnede kimlerin olduğunu Dactile bulur ve basarken başlığın altına yazar.

## Yazının içinde

| Yaz | Sonuç |
|---|---|
| `*italik*`, `**kalın**`, `_altı çizili_` | Ctrl+I, Ctrl+B, Ctrl+U da yapar |
| `^[dipnot]` | Dipnot |
| `===` kendi satırında | Yeni sayfa |
| `\*` | Yıldızın kendisi; her işaret için geçerli |

Bunların hepsi uygulamada da durur: **Daha › Nasıl yazılır**.

## Kapak

Başlığın altındaki satırlar kapaktır: `Yazan:`, `Düzenleyen:`, `Taslak:`, `Telif:`,
`Adres:`, `E-posta:`, `Telefon:`. Hepsi isteğe bağlıdır. Kapağın kâğıttaki görünüşü,
içindekiler sayfası ve başlıkların hizası **Daha › Kapak ve kişiler**'dedir.

## Ekran

Üstte oyunun üç bölümü (**Metin**, **Pano**, **Karakterler**) ve yazarken
kullanılanlar durur. **Daha**, ya da tek başına Alt, bütün komutları açar; orada
arama da var.

Sahneler solda liste, sağda şerittir; şeritte her sahne uzunluğu kadar yer tutar.
Tıklayınca oraya gidersin. Listede sürüklenen sahne oyunda da taşınır, sağ tık renk
verir.

- **Tek sahne** (F4) ötekileri gizler.
- **Ad üstte** adları sözün üstüne alır.
- **Daktilo** (F3) yazdığın satırı ekranın aynı yerinde tutar.
- **Soldur** (F8) bulunduğun yer dışındakileri soluklaştırır.
- **F7** A4 sayfa görünümüdür.

## Görünüm

**F6** gündüz ile gece arasında geçer. **Görünüm**'de ikisinin de temaları (üstüne
gelince denenir), yazı tipi, yazı boyutu, satır aralığı ve sayfa genişliği vardır.

![Görünüm](../look.png)

## Tablet ve telefon

Klavyenin üstünde bir yazı çubuğu durur: kimin konuşacağı (önce sahnedekiler),
**Yönerge** ve **Sahne**. Söz başlamadan konuşanın adına dokunmak konuşanı değiştirir.
Klavye yalnızca metne dokununca açılır.

## Tuşlar

| Tuş | |
|---|---|
| Alt, Ctrl+P | Bütün komutlar |
| F1 | En çok kullanılan tuşlar |
| Ctrl+S | Kaydet (kendiliğinden de kaydeder) |
| Ctrl+K | Kimin konuşacağını seç |
| Ctrl+F | Bul ve değiştir |
| F3, F4, F8 | Daktilo, tek sahne, geri kalanı soldur |
| F5, F12 | PDF derle; PDF yazının yanında |
| F6, F7 | Gündüz ve gece, sayfa görünümü |
| F9 | Karakterler ve dağıtım |
| Ctrl+G | Pano |
| Ctrl+N, Alt+N | Notlar; seçili yere not |
| Ctrl+O | Karakterler paneli |
| Alt+E | Sahnenin özeti (kâğıda çıkmaz) |
| Alt+B, Alt+J | Sahneyi imleçte böl; sonrakiyle birleştir |
| Alt+S | Yazım önerileri |
| Ctrl + / − / 0 | Sayfayı büyüt, küçült, eski hâline getir |

## Başlangıç ekranı

Bıraktığın oyun son sözleriyle en üstte, ötekiler altında durur. Oyuna **sağ
tıklayınca** aç, yeni taslak, kopya, adını değiştir, dosya gezgininde göster ve arşivle
çıkar.

**Arşivle** oyunu listeden kaldırır; silmez. Listenin altındaki **Arşiv**'den geri
alırsın ya da kalıcı silersin. Notları ve eski hâlleri de onunla gider, onunla döner.

## Eski `.tex` oyunlar

Dactile'ın önceki sürümlerinde oyunlar TeX dosyasıydı. Onlar da açılır; açılırken yeni
biçime çevrilsin mi diye bir kez sorulur. Evet dersen yanına `.dakt` dosyası yazılır,
`.tex` dosyasına dokunulmaz. Sonradan çevirmek için **Daha › Yeni biçime çevir**. Eski
yazım [tiyatro sınıfı](tiyatro-sinifi.md) sayfasındadır.
