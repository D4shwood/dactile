# Başlangıç

Dactile sahne oyunu yazmak için bir uygulamadır. İki biçimi vardır:

| | Komut | Nasıl çalışır |
|---|---|---|
| **Dactile** | `dactile` | Uygulamanın kendisi: masaüstünde ve tarayıcıda |
| **Dactile Light** | `dactile-light` | Aynı yazıcının terminal sürümü; emekli, artık değişmiyor |

İkisi de aynı oyunları, aynı ayarları kullanır. Oyun her zaman düz bir `.tex`
dosyasıdır: başka bir TeX düzenleyicisinde de açılır, XeLaTeX ile derlenir.

## Kurulum

Linux'ta [Releases](https://github.com/D4shwood/dactile/releases) sayfasından
AppImage'ı indir:

```sh
chmod +x Dactile-*-x86_64.AppImage
./Dactile-*-x86_64.AppImage
```

Arch'ta AUR'daki `dactile-bin` paketi `dactile` komutunu, menü kaydını ve
Dactile Light'ı kurar.

Dactile Light için:

```sh
tar xzf dactile-light-*-x86_64-linux.tar.gz
cd dactile-light-*-x86_64-linux
./dactile-light install
```

`dactile-light uninstall` kurulanları kaldırır; oyunlar ve ayarlar kalır.

**İsteğe bağlı olanlar:**

- **XeLaTeX:** `texlive-xetex` ve `texlive-latexextra`, ya da tam TeX Live. Masaüstünde
  PDF için gerekmez; oyuncu kopyaları, notlu kopyalar ve kitaplar için gerekir.
- **Yazım denetimi için Türkçe Hunspell sözlüğü:** Arch'ta `paru -S hunspell-tr`.
  Sözlük yoksa geri kalan her şey çalışır.

![Başlangıç ekranı](../start.png)

## İlk açılış

Henüz oyunun yoksa üç yol var: **Üç dakikada öğren** kısa bir oyun açar; sen
bir satır yazarsın, karakterler cevap verir, oyun birlikte biter; **Yeni bir oyuna
başla**; elindekini **İçe aktar**. Provayı yarıda bırakırsan kaldığı yerden sürer;
Ayarlar › Yardım'dan yine açılır. Oyunların klasörü, adın ve
dil de Ayarlar'dadır.

## İlk oyun

1. **Yeni oyun**'u seç: boş bir sayfa ya da hazır bir iskelet.
2. Bir kişi ekle. Tanımlı olmayan bir kısaltma yazınca, örneğin `\se ` (ters
   bölü, kısaltma, boşluk), yeni kişi formu açılır.
3. `#sahne` yaz, yanına da yeri ve zamanı.
4. Yazmaya başla. Enter sözü karşıdakine verir, Tab konuşanı değiştirir:

```latex
#sahne İç, Değirmen — Akşam

\se Amca, yine mi taş durdu?
\oz Durdu kızım. \ic{elini taşa koyar} Soğuk her şeyi durdurur.
```

Dactile kendiliğinden kaydeder. Eski sürümleri de saklar.

## İlk PDF

**F5** PDF'i oyunun yanına derler ve yazının yanında gösterir.
Dactile Light'ta komut satırından:

```sh
dactile-light pdf oyun.tex --open
```

Word belgesi için Dactile'da **Daha › Word'e aktar ve aç**, Dactile Light'ta Ctrl+P
ile "Word'e aktar ve aç", komut satırında `dactile-light docx oyun.tex`. Belge oyunun
yanına yazılır; başkasının aynı adlı belgesi ezilmez. Dipnotlar köşeli parantezle
metinde kalır.

Hata çıkarsa [Sorun giderme](sorun-giderme.md) sayfasına bak.

## Sonra

- [Yazmak](yazmak.md): yazarken işe yarayan her şey
- [İçe aktarma](ice-aktarma.md): başka yerde yazılmış bir oyunu getirmek
- [examples/ornek-oyun.tex](../../examples/ornek-oyun.tex): bütün özellikleri gösteren uydurma bir oyun
