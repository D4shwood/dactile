# Sahneye hazırlık

Oyun bitince Dactile provaya da hazırlar.

## Mantar pano

**Ctrl+G** mantar panoyu açar: her sahne raptiyesinde bir karttır.

![Mantar pano](../board.png)

- Kartı istediğin yere sürükle. Oyundaki sıra değişmez; sahneyi oyunda taşımak için
  yazının yanındaki listede sürükle.
- Raptiyeden raptiyeye çekince ip olur. İpe tıklayınca üstüne yazar, rengini seçer,
  kartların arkasına atarsın; tutup çekince sallanır.
- Boş yere çift tıklamak ya da **+ Not** kendi notunu asar.
- Raptiyeye tıklayınca sahnenin rengi ve özeti gelir. Özet PDF'e girmez.
- Karta çift tıklamak sahneye götürür.
- **Sade** aynı panonun mantarsız hâlidir.

## Dağıtım

**F9** ya da **Kişiler** kimin hangi sahnede olduğunu gösterir: sahneler
uzunluklarınca geniştir, dolu çubuk konuşur, ince çizgi sahnededir ama konuşmaz.

- Oyuncuyu kişinin adının altına yaz. Bir oyunun A ve B gibi birden çok dağıtımı
  olabilir.
- Ada tıklayınca o kişinin kendi sayfası açılır.
- Sağda herkesin repliği, süresi ve payı yazar.

Oyuncu adları oyunun PDF'inde asla görünmez.

## Oyuncu kopyaları

**Kişiler**'deki **Oyuncu kopyaları** her oyuncuya ayrı PDF üretir (`oyun-kopyalar/` klasörüne):

| | |
|---|---|
| **Tam** | Oyuncunun replikleri kalın, geri kalanı soluk, olmadığı sahneler yalnızca başlık |
| **Prova** | Ötekilerin sözleri yerine not alacak boşluk |
| **Hafif prova** | Ötekilerin her repliğinin ilk bir iki üç kelimesi |

Kapakta oyuncunun adı, sahneleri ve sayfaları ile ne kadar konuştuğu yazar.

## Ezber

Her kişinin yanındaki **Ezberle** rolün her repliğinden önceki ipuçlarını gösterir, repliği gizler.
Boşluk önce kelimelerin baş harflerini, sonra tamamını gösterir, sonra ilerler.

## Notlar

Bir atölyeden, okurdan ya da yapay zekâdan gelen notlar oyunun yanında
`oyun.notlar.md` dosyasında durur. Bu dosya Markdown görev listesidir, Obsidian gibi
düzenleyicilerle de açılır:

```text
## Yazım

- [ ] 139 · **Atölye** · “Gaztesi” → Gazetesi ^k2m9qa
  - **Deniz**: ikinci perdede de aynısı
- [x] 20 · **Okur** · “loş bir bir ışığın”: “bir” iki kez ^7d0xre
```

`[ ]` açık, `[x]` tamam, `[-]` gizli demektir. Not, alıntıladığı metne bakarak
yerini bulur; üstüne satır eklemek notu kaybettirmez. Sondaki `^k2m9qa` notun
kimliğidir: Obsidian onu gizler, Dactile notu onunla tanır. Elle yazılan nota
Dactile kendisi verir.

Notlu satırların kenarında küçük bir nokta durur. Üzerine gelince not görünür,
tıklayınca panel o notla açılır.

### Sitede birlikte

Bir projenin oyununda notlar herkesindir, dosya taşımaya gerek kalmaz:

- Not ve cevap, giriş yapan kişinin adıyla düşer.
- Biri not düşünce oyunu açık olan herkes anında görür. Panel kapalıysa Notlar
  düğmesinde yeni notların sayısı çıkar.
- **Okurlar** da not düşer ve cevap yazar; kendi notlarını silebilirler. Notu
  kapatmak, gizlemek, arşivlemek ve düzeltmeyi uygulamak oyunu yazanlarındır.

Dışarıdan gelen bir not dosyasını yüklemek (**Daha › Dosyadan**) notları **birleştirir**: zaten
olan not ikinci kez gelmez, yalnızca yeni cevapları eklenir. Aynı dosyayı iki
kez yüklemek bir şey bozmaz.

**Ctrl+N** notları açar, her biri kendi satırının yanında durur; **Alt+N** seçili yere
yeni not başlatır. Notun kendi düğmeleri düzeltmesini uygular (`“yanlış” → doğru`;
Ctrl+Z geri alır), cevap yazar, yapıldı der; **Daha** altında arşivler, gizler ya da
siler. **Tümünü uygula** bütün düzeltmeleri birlikte yapar. Not listesindeyken tuşlar da
çalışır: ↑↓ notlar arasında gezer, `n` yeni not, `r` cevap, ␣ yapıldı, `u` uygula,
`h` gizle, `a` arşivle, Esc oyuna döner.

Üst satırdaki **Daha** altında:

- **Panodan** ve **Dosyadan** dışarıdan not alır; numaralı her madde bir not olur.
- **Notlu PDF**, açık notları kenarında gösteren bir kopyadır (`oyun - notlu.pdf`).
- **Notlu Word**'de açık notlar Word yorumu olarak repliklerin yanındadır (`oyun - notlu.docx`).

Notlar oyunu kendiliğinden değiştirmez.
