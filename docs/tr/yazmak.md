# Yazmak

Oyun, [tiyatro sınıfının](tiyatro-sinifi.md) yazımıyla yazılır. Yazdıkça
komutlar canlanır: `\se Amca` hemen `SELİN   Amca` olur.

![Yazı ekranı](../writer.png)

## Kişiler

Her kişinin bir adı ve bir kısaltması vardır:

```latex
\karakter*[Selin][Köy öğretmeni]{SELİN}{se}
\karakter[Ozan Usta][Değirmenci]{OZAN}{oz}
```

- `{SELİN}`: replik üstünde görünen ad.
- `{se}`: yazarken kullandığın kısaltma, `\se`.
- `*`: başrol; kişi tabloda vurgulanır, son sürümün kapağında görünür.

Bütün biçimler için [tiyatro sınıfı](tiyatro-sinifi.md#kişiler) sayfasına bak.

Kişileri kişiler panelinden (**Ctrl+O**) yönetmek daha kolaydır: düzenleme,
kısaltmayı her yerde değiştirme, sıralama. Üstteki **Kişiler** herkesin sahnelerini
uzunlukları kadar çizer; oradaki ada tıklayınca o kişinin kendi sayfası açılır.

![Kişiler](../cast.png)

## Replik ve yönerge

| Yaz | Sonuç |
|---|---|
| `\se ` | SELİN'in repliği; tanımsız kısaltma yeni kişi formunu açar |
| `\sedo ` | Yönerge, `(Selin …)`, bu oyunda en çok kullanılan fiilleri önerir |
| `\` | Öneri menüsü: kişiler (sahnedekiler önce), komutlar, makrolar |
| `SELİN:` satır başında | SELİN'in repliği, adın herhangi bir biçimiyle |
| Replikten sonra Enter | Cevap verenin repliği |
| Replik başında Tab | Başka bir konuşan |
| `((` | Replik içinde yönerge, `\ic{…}` |
| Satır başında Ctrl+V | Dışarıdan yapıştırılan taslak: `AD: …` replik, `(…)` yönerge, `#…` başlık olur |

Replik, altındaki satırlara boş satıra kadar devam eder; her kaynak satırı
baskıda da kendi satırıdır. Bu yüzden şiir ve şarkı için ek bir şey gerekmez.

## Başlıklar

Satır başındaki `#` başlık menüsünü açar:

| Yaz | Ne yapar |
|---|---|
| `#perde Kar Yağarken` | Perde |
| `#sahne İç, Değirmen — Akşam` | Numaralı sahne |
| `#önsahne Yer` | Numarasız ön sahne; sonraki `#sahne` yine 1 olur |
| `#önsöz` | Önsöz, kendi sayfasında |
| `#notlar` | Yönetmene notlar, kendi sayfasında |

Sahnede kim varsa başlığının altında kendiliğinden toplanır.

## Ekran

Üstte oyunun bölümleri (**Metin**, **Mantar pano**, **Kişiler**) ve yazarken
kullanılanlar durur. **Daha**, ya da tek başına Alt, bütün komutları açar; orada
arama da var.

Sahneler solda liste, sağda şerittir; şeritte her sahne uzunluğu kadar yer tutar.
Tıklayınca oraya gidersin. Listede sürüklenen sahne oyunda da taşınır, sağ tık renk
verir.

**Tek sahne** (F4) ötekileri gizler. **Ad üstte** adları sözün üstüne alır.

## Görünüm

**F6** gündüz ile gece arasında geçer. **Görünüm**'de ikisinin de temaları (üstüne
gelince denenir), Noto Sans ya da Literata, yazı boyutu, satır aralığı ve sayfa
genişliği vardır.

![Görünüm](../look.png)

**F7** A4 sayfa görünümüdür: sayfalar PDF'in kırıldığı yerde kırılır.

Dactile'ın şeritli eski görünümü de duruyor: **Daha › Eski görünüme dön** ya da
Ayarlar'ın sonu. Dönüş yolu eski görünümün ayarlarındaki "Yeni görünüme geç".

## Tuşlar

| Tuş | |
|---|---|
| Ctrl+S | Kaydet (kendiliğinden de kaydeder) |
| Alt, Ctrl+P | Bütün komutlar |
| F1 | Tuşlar |
| F2 | Bütün kaynak |
| F3, F4, F8 | Daktilo, tek sahne, geri kalanı soldur |
| F5, F12 | PDF derle; PDF yazının yanında |
| F6, F7 | Gündüz ve gece, sayfa görünümü |
| F9 | Kişiler ve dağıtım |
| Ctrl+F | Bul ve değiştir |
| Ctrl+G | Mantar pano |
| Ctrl+K | Kişi ve komut menüsü |
| Ctrl+N, Alt+N | Notlar; seçili yere not |
| Ctrl+O | Kişiler paneli |
| Alt+E | Sahnenin özeti (PDF'e girmez) |
| Alt+B, Alt+J | Sahneyi imleçte böl; sonrakiyle birleştir |
| Alt+S | Yazım önerileri |
| Ctrl + / − / 0 | Sayfayı büyüt, küçült, eski hâline getir |

## Başlangıç ekranı

Bıraktığın oyun son sözleriyle en üstte, ötekiler altında durur. Oyuna **sağ
tıklamak** şunları açar: aç, adını değiştir, kopya, yeni taslak, dosya gezgininde
göster, çöpe at. Kitap olan oyunlarda kitabın PDF'i de buradadır. **Dosyalar** her
oyunun taslaklarını, PDF'lerini ve kopyalarını gösterir.

Taslaklar oyunun yanında durur: `kar-masali-0.2.tex`.
