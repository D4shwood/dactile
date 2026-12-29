# Sahneye hazırlık

Oyun bitince Dactile provaya da hazırlar.

## Pano

**Ctrl+G** panoyu açar: her sahne bir karttır.

![Pano](../board.png)

- Kartı istediğin yere sürükle. Oyundaki sıra değişmez; sahneyi oyunda taşımak için
  yazının yanındaki listede sürükle.
- Raptiyeden raptiyeye çekince ip olur. İpe tıklayınca üstüne yazar, rengini seçer,
  kartların arkasına atarsın; tutup çekince sallanır.
- Boş yere çift tıklamak ya da **+ Not** kendi notunu asar.
- Raptiyeye tıklayınca sahnenin rengi ve özeti gelir. Özet kâğıda çıkmaz.
- Karta çift tıklamak sahneye götürür.
- **Mantar** aynı panonun mantarlı, raptiyeli hâlidir.

## Dağıtım

**F9** ya da **Karakterler** kimin hangi sahnede olduğunu gösterir: sahneler
uzunluklarınca geniştir, dolu çubuk konuşur, ince çizgi sahnededir ama susar.

- Oyuncuyu kişinin adının altına yaz. Bir oyunun A ve B gibi birden çok dağıtımı
  olabilir.
- Ada tıklayınca o kişinin kendi sayfası açılır.
- Sağda herkesin repliği, süresi ve payı yazar.

Oyuncu adları oyunun PDF'inde asla görünmez.

## Oyuncu kopyaları

**Karakterler**'deki **Oyuncu kopyaları** her oyuncuya ayrı PDF üretir (`oyun-kopyalar/` klasörüne):

| | |
|---|---|
| **Tam** | Oyuncunun replikleri kalın, geri kalanı soluk, olmadığı sahneler yalnızca başlık |
| **Prova** | Ötekilerin sözleri yerine not alacak boşluk |
| **Hafif prova** | Ötekilerin her repliğinin ilk bir iki üç kelimesi |

Bu kopyalar XeLaTeX ister; sitede hazırdır.

Kapakta oyuncunun adı, sahneleri ve sayfaları ile ne kadar konuştuğu yazar.

## Ezber

Her kişinin yanındaki **Ezberle** rolün her repliğinden önceki ipuçlarını gösterir, repliği gizler.
Boşluk önce kelimelerin baş harflerini, sonra tamamını gösterir, sonra ilerler.

## Notlar

Bir atölyeden, okurdan ya da yapay zekâdan gelen notlar oyunun dosyasında durur; oyun
nereye giderse onlar da gider. Not, alıntıladığı metne bakarak yerini bulur; üstüne satır
eklemek notu kaybettirmez. Notlu satırın kenarında küçük bir nokta durur: üstüne gelince
not görünür, tıklayınca panel o notla açılır.

Paylaşılan bir oyunda notlar herkesindir. Kimin yazdığı yanında görünür, yeni not oyunu
açık olan herkese o anda gelir. Not bırakma hakkı olan kendi notunu silebilir; notu
kapatmak ve düzeltmeyi uygulamak yazanlarındır.

**Ctrl+N** notları açar, her biri kendi satırının yanında durur; **Alt+N** seçili yere
yeni not başlatır. Notun kendi düğmeleri düzeltmesini uygular (`“yanlış” → doğru`;
Ctrl+Z geri alır), cevap yazar, yapıldı der; **Daha** altında arşivler, gizler ya da
siler. **Tümünü uygula** bütün düzeltmeleri birlikte yapar. **Seç** birden çok notu
birlikte seçtirir (Ctrl ya da Shift ile tıklamak da); seçilenler birlikte yapıldı olur,
arşivlenir ya da silinir. Not listesindeyken tuşlar da
çalışır: ↑↓ notlar arasında gezer, `n` yeni not, `r` cevap, ␣ yapıldı, `u` uygula,
`h` gizle, `a` arşivle, Esc oyuna döner.

Üst satırdaki **Daha** altında:

- **Panodan** ve **Dosyadan** dışarıdan not alır; numaralı her madde bir not olur. Aynı
  dosyayı iki kez yüklemek notları ikilemez.
- **Notlu PDF**, açık notları kenarında gösteren bir kopyadır (`oyun - notlu.pdf`).
- **Notlu Word**'de açık notlar Word yorumu olarak repliklerin yanındadır (`oyun - notlu.docx`).

Notlar oyunu kendiliğinden değiştirmez.
