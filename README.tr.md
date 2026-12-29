# <picture><source media="(prefers-color-scheme: dark)" srcset="docs/logo/gece.svg"><img alt="Dactile" src="docs/logo/gunduz.svg" height="72"></picture>

**Dynamic Stagewright**

[English](README.md)

Dactile, masaüstünde ve tarayıcıda tiyatro oyunu yazmak için bir uygulama.
Oyunu **tiyatro** XeLaTeX sınıfının sözdizimiyle yazarsın; makrolar yazarken canlanır: `\se Amca`
anında `SELİN   Amca` olur, `\sahne` yer ve zaman sorup numaralı bir sahne
açar, sahnede görünen karakterler kendiliğinden sahne başlığının altında
toplanır.

Dosya düz bir `.tex` olarak kalır ve XeLaTeX ile derlenir. Dactile'da yazılan
bir oyun her TeX düzenleyicisinde açılır, başka yerde yazılmış oyunlar da
Dactile'da açılır.

![Yazma ekranı](docs/writer.png)

> Beta. Her değişiklik metnin kendisinde bir düzenlemedir, atomik kaydedilir
> ve eski sürümler saklanır; ama uygulama yeni, değerli metinlerinin bir
> kopyasını tut.

```latex
\karakter*[Selin][Köy öğretmeni]{SELİN}{se}
\karakter[Ozan Usta][Değirmenci]{OZAN}{oz}

#perde Kar Yağarken
#sahne İç, Değirmen — Akşam

\se Amca, yine mi taş durdu?
\oz Durdu kızım. \ic{elini taşa koyar} Soğuk her şeyi durdurur.
\sedo\ozdo Birbirlerine bakarlar.
```

Tüm özellikler için: [examples/ornek-oyun.tex](examples/ornek-oyun.tex).
Bütün kılavuz: [belgeler](docs/README.md).

## Kurulum

Linux'ta, [Releases](https://github.com/D4shwood/dactile/releases) sayfasından:

```sh
chmod +x Dactile-*-x86_64.AppImage
./Dactile-*-x86_64.AppImage
```

Arch'ta AUR'daki `dactile-bin`, `dactile` komutunu ve bir menü girdisini kurar.

Kaynaktan kurmak WebKitGTK ve Node.js ister: `app/` içinde `npm install`,
ardından `npm run tauri dev`.

**Dactile Light**, aynı yazıcının terminal sürümü, emekliye ayrıldı: son
sürümü 0.3.0-beta.2, o sürümün sayfasında duruyor ve artık değişmeyecek.
Aynı oyunları açmaya devam eder. Kaynaktan: `git checkout v0.3.0-beta.2`,
`cargo install --path tui`, ardından `dactile-light install`;
`dactile-light uninstall` onu kaldırır, oyunların ve ayarların kalır.

- **Yazım denetimi** için Türkçe bir Hunspell sözlüğü (`tr_TR.aff` ve
  `tr_TR.dic`) `~/.local/share/hunspell` ya da `/usr/share/hunspell` içinde
  olmalı; Arch'ta `paru -S hunspell-tr`. Sözlük yoksa geri kalan her şey
  çalışır.
- **PDF** için masaüstünde bir şey gerekmez: F5 oyunu içindeki
  [Typst](https://typst.app) ile dizer. Typst'in karşılığını bilmediği bir TeX
  varsa F5 XeLaTeX'e geçer (`texlive-xetex` ve `texlive-latexextra` ya da tam
  bir TeX Live); o da yoksa o TeX yazıldığı gibi basılır ve adı söylenir.
  Notlu kopyalar, oyuncu kopyaları, kitaplar ve web sürümü hep XeLaTeX
  kullanır.

## Kullanım

Henüz oyunun yoksa Dactile bir prova önerir: sen yazdıkça karakterlerin cevap
verdiği, uygulamayı üç dakikada öğreten kısa bir oyun. Sonrasında başlangıç ekranı bıraktığın oyunu
gösterir: son sözleri ve uzunlukları kadar çizilmiş sahneleriyle.

![Başlangıç ekranı](docs/start.png)

Yazı ekranında üstte tek satır kelime, altında oyun durur: adlar kenarda,
sözler tek hizada, bulunduğun satır işaretli. Sahneler solda liste, sağda da
şerit hâlindedir; şeritte her sahne uzunluğu kadar yer tutar, tıklayınca
oraya gidersin.

- **Metin**, **Pano** ve **Karakterler** oyunun üç bölümüdür.
- **Daha** (ya da tek başına Alt) bütün komutları açar, aranabilir.
- **Tek sahne** (F4) ötekileri gizler. **Ad üstte** adları sözün üstüne alır.
- **Görünüm**'de gündüz ve gece temaları, yazı tipi, boyutu ve genişliği var.
- **F5** PDF'i derler ve yazının yanında gösterir; **F1** tuşları gösterir.

| Yazınca | Olan |
|---|---|
| `\se ` (kısaltma ve boşluk) | SELİN'in repliği; tanımlanmamış bir kısaltma yeni karakter formunu açar |
| Replikten sonra Enter | cevap verenin repliği; Tab konuşanı değiştirir |
| `\sedo ` | bir yönerge, `(Selin …)`; oyunda en çok kullanılan fiiller önerilir |
| `\` | öneri menüsü: karakterler (sahnedekiler önce), komutlar, makrolar |
| satır başında `#` | başlıklar: `#sahne`, `#önsahne`, `#perde`, `#önsöz`, `#notlar` (rejisöre notlar) |
| satır başında `SELİN:` | SELİN'in repliği |
| `(` boş satırda | yönerge, `\action{…}` |
| `((` | replik içinde yönerge, `\ic{…}` |

Panoda sahneler istediğin yere astığın kartlardır; yanlarına kendi
notlarını asar, raptiyeden raptiyeye ip çekersin. Oyundaki sıra değişmez.
Karakterler'de herkesin sahneleri uzunlukları kadar çizilir; ada tıklayınca o
kişinin kendi sayfası açılır.

![Pano](docs/board.png)

![Karakterler](docs/cast.png)

Gerisi kılavuzlarda: [yazmak](docs/tr/yazmak.md), Word, PDF ya da koca bir
kitabı [içe aktarmak](docs/tr/ice-aktarma.md); pano, dağıtım, oyuncu
kopyaları ve notlarla [sahneye hazırlık](docs/tr/sahneye-hazirlik.md);
[sorun giderme](docs/tr/sorun-giderme.md).

Dactile oyunun yanında `oyun.dactile.toml` (kişi sayfaları, sahne özetleri,
pano, dağıtımlar, yazım denetimi için oyunun kendi kelimeleri),
`oyun.notlar.md` (notlar) ve oyun açıkken `.oyun.tex.dactile-lock` tutar;
ikinci bir Dactile oyunu salt okunur açar. Eski sürümler
`~/.local/share/dactile/history` içine gider.

## tiyatro sınıfı

Sınıf [tex/](tex/) klasöründe; Dactile onu kendi içinde taşır.

- **Karakterler** kısaltmalarla tanımlanır:
  - `\karakter`
  - gruplar (`\karaktergrubu` ya da `\chargroup`, üyeleri `\gkarakter`)
  - kişiler tablosuna girmeyenler (`\sirkarakter`)
  - kişiler sayfasında adı geçmeyenler, listenin altında (`\digerkisiler{Köylüler, müzisyenler.}`)
  - replik ve yönergelerde dipnot: `\dipnot{…}`
  - replik içinde geçen ad (`\setinlinename`)
- **Replik** altındaki satırlara da sürer; her kaynak satır baskıda kendi
  satırında durur. Boş bir satır ya da komutla veya `#` ile başlayan bir
  satır repliği bitirir. Ad kendi sütununda durur; satır sonundaki `%`
  sonraki satırı ona ekler.
- **Yönergeler:** `\aliasdo` zincirleri, `\action`, `\stagedir`, `\middir`, `\ic`, `\beat`;
  giriş-çıkışlar, `\girer{se,oz}` → (SELİN ile OZAN girerler.), `\cikar{se}`.
- **Perdeler ve sahneler** otomatik numaralanır. Sahne başlığında o sahnede kimlerin olduğu yazar; bunun için iki derleme gerekir.
- **Başlıklar `#` satırı olarak:** `#perde Başlık`, `#sahne Yer — Zaman`,
  `#sahne[2.1] Yer`, `#önsöz`, `#notlar` (`#act`, `#scene`, `#preface`,
  `#notes` de olur). `\#` bir `#` basar; `\perde[…]` ve `\sahne[…]` eskisi
  gibi çalışır.
- **Ön sahne:** `#önsahne Yer` (ya da `\onsahne[Yer]`) numarasız bir
  "Ön Sahne" başlığı basar; ardından gelen `#sahne` yine Sahne 1 olur.
- **Önsöz** (`\onsoz`) ve **rejisöre notlar** (`\notlar`), her biri kendi
  sayfasında.
- **Kişiler tablosu** (`\kisiler`) ve kapak.
- **Taslak ve final modları:**

  | Mod | Font | Satır aralığı | Kenar | Kapak |
  |---|---|---|---|---|
  | taslak | serif | 1,15 | her repliğe ve yönergeye bir numara | "TASLAK" |
  | final | serif | tek | yok | yıldızlı karakterler |

- `\begin{document}` öncesindeki `\scenetitleflush[left]` sahne başlıklarını o
  yana alır (`right` ya da varsayılan `center`).
- **Seçenekler:** `nohash` `#`'i yeniden sıradan bir karakter yapar; `nonotes`
  rejisöre notları o kopyadan çıkarır. Bir `#` satırı kaynak satırın sonunda
  ya da üstündeki bir `%` yorumunda biter.
- **Oyuncu kopyaları**, Dactile'ın oyunun bir kopyasının önsözüne yazdığı
  komutlarla: `\tiyatrocopy{se}{Oyuncu}` o rolün repliklerini kalın yapar ve
  gerisini soldurur (`xcolor` paketi); bir yönergeden önce `\tiyatromark` onu
  kalın yapar; `\tiyatrocopycover{…}` kapağa ekler; `\tiyatrogap{n}` bir
  repliğin sözleri yerine n satırlık boşluk bırakır.
- **Notlu kopya:** önsözde `\tiyatronotes` sağ kenarı genişletir,
  `\tiyatronote{RRGGBB}{Kim}{n}{metin}` n. notu satırının yanına koyar,
  `\tiyatronoted{RRGGBB}{söz}` notun söylediği sözü boyar,
  `\tiyatronoteslist{Başlık}{…}` oyunun sonundan sonra hepsini
  `\tiyatronoteitem` ve `\tiyatronotereply` ile listeler.

```sh
xelatex oyun.tex
```

Sınıf, her sahnede kimin olduğunu (başlığın altındaki liste) ancak sahne bitince
öğrenir; bu yüzden listeleri bir sonraki geçiş için `.aux` dosyasında tutar.
Dactile onları her F5'ten önce, `.aux` varken her kayıtta da oraya yazar;
böylece tek geçiş yeter. Başka bir
yerde düzenlendiyse sınıf "Rerun to get them right" der; ikinci geçiş düzeltir.

Sınıf [tiyatro-latex](https://github.com/D4shwood/tiyatro-latex)'ten doğdu ve
Dactile için yeniden yazıldı. Karakterleri komut olarak tanımlama fikri Davide
Fauri'nin [theatre.cls](https://github.com/DavideFauri/theatre) sınıfından
geliyor; onun kodu burada kullanılmıyor.

## Yol haritası

Bir hata turu ve AUR paketiyle 1.0, sonra rol ikilemesi ve süreklilik
denetimi: bkz. [TODO.md](TODO.md).

## Lisans

Uygulama da sınıf da GPL-3.0-or-later. Bkz. [LICENSE](LICENSE).
