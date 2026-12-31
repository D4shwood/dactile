# Dactile Web

Dactile'ın tarayıcıdaki hali: kurulum gerektirmeyen bir site. Karışık bir ekip (yazar, dramaturg, yönetmen, oyuncu) aynı oyun üzerinde çalışır, oyuncu rolünü telefonda görür, herkes aynı PDF'i alır. Önce kendi ekibimize kapalı beta; herkese açık site sonra.

Masaüstü uygulaması ve Dactile Light'ın davranışı bu işten etkilenmez.

## Bugün ne var

- **`server/`**, iki program:
  - **`dactile-server`**: masaüstünün komutları (`backend/`) HTTP üzerinden, **bir süreç bir kişi**. Kişinin her şeyi tek klasörde (`DACTILE_DATA`); dosya yolları o klasörün dışına çıkamaz (`confine.rs`). Tek başına parolayla da çalışır (yerelde denemek için).
  - **`dactile-gate`** (`gate.rs`): tarayıcının konuştuğu kapı. Girişsiz ulaşılan her yol `gate/outside.rs`'te, hesabın kendisi `gate/account.rs`'te, ortak oyunlar `gate/plays.rs`'te, sahibin kişi listesi kendi denetimiyle `gate/owner.rs`'tedir. Kimin girdiğini bilir, gelen kişinin `dactile-server`'ını kendi klasörü (`people/<kimlik>/`) üzerinde başlatır, isteklerini yalnızca ikisinin bildiği bir sözle ona yollar, yirmi dakika boş kalınca durdurur. Sunucu durmuşken gelen istek onu yeniden başlatır; açık oyun kendiliğinden yeniden açılır, yazılan kaybolmaz. Kapı giderse sunucular da gider.
  - **Hesaplar:** Herkesin kullanıcı adı (klasörünün adı, değişmez), görünen adı, e-posta adresi ve parolası var; ya da parolasız, adresinin Google hesabıyla girer (`people.rs`). Kimse kendi kendine hesap açamaz: sahip e-postayla davet eder, davet edilen kullanıcı adını ve parolasını kendisi seçer. Parolalar argon2id ile, yedeğe girmeyen ayrı bir dosyada. Unutulan parola postayla gelen bir bağlantıyla (bir saat) ya da sahibin ürettiği bir bağlantıyla (yedi gün) yenilenir; parola değişince kişinin öteki oturumları kapanır. Yanlış parola hem adres hem hesap başına sayılır: beşte on beş dakika bekletir. Oturum otuz gün sürer. Hesap silme (`leave.rs`) otuz gün bekler: kişi önce bütün oyunlarını tek dosyada indirir (Ayarlar, Hesabım), indirmeden silme başlamaz; bu sürede girer, yazar, girerek ya da postadaki bağlantıyla (`/kal/<kod>`) vazgeçer. Sahibin çıkardığı kişi de otuz gün bekler, ondan yalnızca sahip vazgeçer. Süre dolunca klasörü, geçmişi ve yalnızca kendisinin yazdığı paylaşılan oyunlar silinir; başkalarının da yazdığı oyunlar onlarda kalır. `dactile-gate remove ada --now` beklemez. Yedeklerdeki kopyalar ayrıca eskir. Giriş ekranları ayrı, küçük bir Svelte sayfası (`app/web/door/`).
- **Eşleme:** Asıl siteye bağlı bir masaüstü, yazarı bir kez evet dedikten sonra bilgisayardaki `.dakt` oyunları sitedekilerle eşler (`/api/esle`; `server/src/sync.rs`, `core/src/site.rs`, `core/src/sync.rs`). Oyun dosyasındaki kimliğiyle tanınır. İki yerde birden yazıldıysa birleştirilir, iki hali de geçmişte kalır; aynı yer ikisinde farklıysa yazar yan yana görüp seçer. Bir oyun "yalnızca bu bilgisayarda" kalabilir. Arşivden kalıcı silinen oyun siteden de silinir ve kimliği unutulmaz: aylar sonra açılan bir bilgisayar onu geri getirmez. Paylaşılan oyun sitedeki odasında yazılır. Deneme sitesi eşlemez.
- **`app/web/`**: tarayıcı girişi. Arayüz masaüstününkiyle aynı dosyalar (`app/src`); `@tauri-apps/api` yerine `app/web/shim/` geçer ve sunucuyla konuşur. Dosya seçme yükleme, dosya açma indirme olur. Girişsiz gelen önce tanıtım sayfasını görür (`web/intro/`), girişi `/giris`'tedir (`web/door/`). Parolası ya da doğrulanmış adresi olmayan hesaptan bunlar, hangi sayfaya gelirse gelsin, o sayfanın üstünde istenir (`web/door/Setup.svelte`): önce parola, sonra Google hesabı ya da e-posta.
- **`web-wasm/`** (`dactile-wasm`): arka ucun yalnızca metin okuyan 23 komutu (`backend/src/commands.rs`, `TEXT_ONLY`) tarayıcı için; sıkıştırılmış yaklaşık 195 KB. Tarayıcı bunları kendisi çalıştırır: yazarken görünüm, pano, kadro ve `\` menüsü sunucuyu beklemez. Yüklenemezse ya da bozulursa aynı komutlar sunucuya gider.
- **`deploy/`**: kurulum (Ubuntu, Caddy, kullanıcı systemd'si, saatlik yedek), iki site olarak: gerçek site ve önce her şeyin gittiği deneme sitesi (PBE, `DACTILE_STAGE=pbe`). Adımlar `deploy/kurulum.md`'de.

Yerelde çalıştırma, tek kişi:

```
DACTILE_DATA=<boş klasör> DACTILE_PASSWORD=<12+ karakter> cargo run -p dactile-server
npm run dev:web        # app/ içinde; http://localhost:1421
```

Birkaç kişi (önce `cargo build -p dactile-server`, iki programı da derler):

```
export DACTILE_HOME=<boş klasör>
target/debug/dactile-gate add ada "Ada Yıldız" --owner
target/debug/dactile-gate invite ada      # /giris/... yolunu yazar
target/debug/dactile-gate                 # 1430'da dinler
```

## Mimari kararlar

1. **Yazarken tarayıcı, dosyada sunucu.** Yalnızca metin okuyan komutlar tarayıcıda WebAssembly olarak çalışır; yazarken ağ beklenmez. Kayıt, PDF, içe aktarma ve OCR sunucudadır. Vekil katman (`shim/core.ts`) komutu adına göre birine yollar; arayüz bunu bilmez. Yazarken hâlâ sunucuya gidenler: yazım denetimi (sözlük sunucuda), özetler ve notlar (oyunun yanındaki dosyalarda).
2. **Bir süreç bir kişi.** Çekirdek ayarların, önbelleğin ve çöpün yerini süreç genelinde bulur; bir oyunun kilidini de süreç tutar. Bunları sökmek yerine her kişiye kendi süreci ve klasörü verilir; öndeki kapı isteği doğru sürece yollar. Her kişinin süreci kendi `bwrap` kutusundadır (`server/src/boxed.rs`): herkesin klasörü içinden yalnızca kendininkini ve projelerininkini görür, kapının parolalarını ve öteki süreçleri hiç görmez; `confine.rs`'in denetimi bunun önündeki ilk duvardır. XeLaTeX'in kutusu onun içinde açılır. Kutularda süreç numaraları bir şey söylemediği için oyunun kilit dosyasını sistem de kilitli tutar (`core/src/file.rs`): sahibi gidince kilit de gider. Sınırı: ağ ayrılmaz, kapı sürece makinenin kendi adresinden ulaşır.
3. **PDF sunucuda, kutu içinde.** Herkes aynı yazı tipleriyle aynı sayfaları görsün diye PDF tek yerde derlenir. `DACTILE_SANDBOX=bwrap` ile XeLaTeX ağsız, yalnızca oyunun klasörünü ve sınıfı gören bir `bwrap` kutusunda çalışır (`core/src/build.rs`, `tex`; testi `core/tests/sandbox.rs`). Kurulum betiği iki kutuyu iç içe dener; açılmazlarsa hiçbir şey kurmadan durur. İçe aktarmanın araçları da aynı kutuda, yalnızca kendilerine verilen belgeyi görerek çalışır (`build::tool`).
4. **Giriş: kullanıcı adı ve parolayla, ya da Google ile; hesap davetle, ya da açılırsa herkese.** Beş yanlış parola hesabı on beş dakika bekletir; ama hesaba daha önce girilmiş tarayıcı bir çerezle tanınır ve kendi sayacı vardır, yani başkasının denemeleri kimseyi kendi tarayıcısında dışarıda bırakmaz. Davet, parola yenileme ve adres doğrulama postaları bir posta servisinin SMTP'siyle gider (`mail.rs`, sistemin `curl`'ü; parola komut satırına girmez). Posta yoksa sahip aynı bağlantıları kendisi üretip iletir. Google ile giriş (`google.rs`), siteye bir Google istemcisi tanıtılınca açılır: yalnızca bir hesabın doğrulanmış adresi olan ve Google'ın doğruladığı hesap girer. Google'a soruyu sistemin `curl`'ü sorar; sunucuya ayrı bir HTTPS kitaplığı eklenmedi. Gerçek Google'a karşı henüz denenmedi (sahte bir yanıtlayıcıya karşı testi var). Kayıt herkese ancak sahip açarsa açılır: `DACTILE_OPEN` sitenin alacağı kişi sayısıdır, verilmezse kapalıdır ve posta olmadan çalışmaz. Gizlilik ve kullanım metni (`DACTILE_TERMS`, `terms.rs`, sayfası `/gizlilik`) olmadan da çalışmaz; metin varsa her yeni hesap yaşını ve koşulları onaylar, hangi günün metnini onayladığı `people.json`'da durur. İsteyen e-postasını yazar (`/kayit`), gelen bağlantıdan hesabını açar: adres böylece baştan doğrulanmış olur, sayfa kimin hesabı olduğunu söylemez. Böyle açılan hesabın yeri 200 MB'tır; günde bir adrese üç, bir yerden on beş, toplam seksen posta gider (`gate/outside.rs`, `Asked`).
5. **Yedek üç yere.** İki site de böyle yedeklenir:
   - **Makinede** her saat bir git kaydı (`deploy/backup.sh`): dünkü hali bulmak için.
   - **Dışarıda, şifreli** (`deploy/yedek/yedekle.py`): her saat özel bir GitHub deposuna, günde bir tek bir dosya olarak Google Drive'a (son beşi kalır). Dosyalar sunucudan çıkmadan `age` ile iki açık anahtara birden kapanır; gizli anahtarlar sunucuda hiç bulunmaz, herhangi biri tek başına hepsini açar. Yalnızca değişen dosya yeniden kapanır, dosya adları hiçbir şey söylemez. Bunu yapan ayrı bir kullanıcıdır (`dactile-yedek`): siteleri okur, yazamaz; onun anahtarlarını Dactile'ın kullanıcısı okuyamaz. Yanında nasıl açılacağını anlatan bir not ve açan betik durur (`OKU.txt`, `geri-yukle.py`).
   - **Sahibin bilgisayarında, şifresiz** (`deploy/yedek/cek.sh`): haftada bir; eski kopyaları seksen gün durur. Sunucuyu ele geçiren buna ulaşamaz; iki anahtar da kaybolsa oyunlar buradan döner.
   - **Eskiyen gider:** siteden silinen bir şey bu üç yerden de en geç doksan günde çıkar. Her geçmiş, seksen gün önceki halinden başlar; ondan öncekiler atılır. GitHub'daki geçmiş bunun için haftada bir yeniden yazılıp zorla gönderilir. GitHub'ın kimsenin göstermediği şifreli eski parçaları kendi temizliğinde ne zaman attığı bilinmez.

   Oyunların oralarda da durduğu ekibe söylenir.

## Birlikte çalışma

- **Birlikte:** Yazma izni olan herkes aynı anda yazar, imleçler görünür.
- **Sırayla:** Bir "kalem" vardır; diğerleri okur ve not bırakır.
- **Geçiş her an:** Sahip ya da yazar iki biçim arasında istediği an geçer. Sıraya geçen kalemi alır; açık editörler o anda kilitlenir ya da açılır, yazılanlar kaybolmaz.
- **Yapısal işlem kilidi:** Sahne taşıma, bölme, birleştirme, karakter yeniden adlandırma kısa bir kilitle yapılır: eşitleme oyunun yapısını bilmez.
- **Geri alma** yalnızca kişinin kendi yazdığını geri alır.
- **Masaüstünden `.tex` yükleme** sitedeki metni ezmez: yeni sürüm olur, fark gösterilip onaylanır.
- **Roller:** Sahip, yazar, notçu, okur, oyuncu. Yönetmen notları ve dağıtımdaki kişi bilgileri oyunculara rol bazında gizlenir.
- **Oyuncu görünümü:** Telefona göre ayrı, küçük bir sayfa: kendi rolü vurgulu, ezber, provada not.

Herkesin oyunları kendi klasöründedir; ortak oyunlar projelerdedir (`server/src/projects.rs`). Projeyi açan yöneticisidir; üyeleri yönetici, yazar, not bırakan (`reader`) ya da okurdur (`viewer`). Kapı her kişinin sunucusunu başlatırken ona projelerini ve rollerini söyler (`DACTILE_PROJECTS`); sunucu yolları bu klasörlerle sınırlar (`confine::Roots`) ve okurun bir projede yazan komut çalıştırmasını reddeder (`confine::WRITES`, her komut ya orada ya `READS`'te). Üyelik değişince kapı o kişinin sunucusunu yeniden başlatır.

Proje oyunları canlı yazılır (`server/src/room.rs`, tarayıcıda `app/src/lib/live.ts`). Bir proje oyunu açılınca kapı onun için bir oda açar: oyun bir Yjs belgesi olarak (`yrs`) kapıda durur, tarayıcılar ona WebSocket ile (`/api/oda`) Yjs'nin kendi protokolüyle bağlanır. Kapı kimin kim olduğunu ve rolünü bildiği için oda değişikliği yalnızca yazabilenden alır: birlikte modunda her yazardan, sırayla modunda kalemi tutandan; okur canlı izler. İmleçteki ad kapının oturumundan yazılır. Kalem ilk gelen yazara verilir, bırakılınca bekleyen bir yazara geçer, sahibi 30 saniyeden uzun yoksa boşa çıkar; yönetici her an alabilir. Yönetici modu değiştirince açık odalar hemen öğrenir; sıraya geçerken kalem geçişi yapana gider. Sahne taşıma ve benzeri yapısal işlemler birlikte modunda kısa bir "yalnız" anıyla yapılır.

Oyun `.tex` olarak kalır: oda onu yazma durduktan 2 saniye sonra, Ctrl+S'te, kişinin sunucusuna bir komut gitmeden önce (PDF diskten okunur), son kişi çıkınca ve kapı kapanırken yazar. Geçmiş projenin kendi klasöründedir (`<proje>/history`, `.dactile-project` işaretiyle). Yanında `.<ad>.dactile-y` belgenin Yjs halini tutar: kapı yeniden başlayınca kopan editörler dönüp birleşir. Dosya odanın dışında değiştiyse belge yeni bir adla (epoch) baştan kurulur; eski editör birleştirmez, kopukken yazdıklarını gösterip oyunu yeniden açar. Kişilerin sunucuları proje oyunlarında kilit almaz ve onları kaydetmez. Oyun arşivlenir ya da taşınırsa oda kapanır.

## Bir oyunu paylaşmak

Yazma ekranındaki "Paylaş", tek bir oyunu paylaşır: ya kişi ekleyerek ya da "linki olan herkes" diyerek. İkisinde de ne yapacağı seçilir: okur, not bırakır, yazar.

- **Arşiv** (`core/src/archive.rs`): oyunlar klasöründe `.arsiv/`; yedeğe girer, listede görünmez, içindeki oyun açılmaz. Paylaşılan oyunu yalnızca sahibi arşivler ve arşiv projenin kendi klasöründedir: geri alınca paylaşımı ve linkiyle döner. Kalıcı silinince üyeleri, linki ve paylaşılmadan önceki kopyası da gider (`projects::sweep`). Çok oyunlu projede yazanlar arşivler, yalnızca yönetici siler. Silinen oyunun kimliği eşleme için hatırlanır.
- **Yeri:** Paylaşılan oyun, arkada tek oyunluk bir proje olur (`Project::single`). Taşımayı kapı yapar (`server/src/share.rs`): sayfa kaydedip kapatır, kişinin sunucusu durur, oyunun bir kopyası projenin yanında kalır (`paylasilmadan-once.dakt`), oyun geçmişiyle ve eski `.tex`'iyle taşınır, canlı odasında açılır. Bir adım olmazsa oyun yerinde kalır. Taslakları sahibinde kalır. Sahibinin listesinde yerinde durur, ötekilerde "Benimle paylaşılanlar"dadır.
- **Kim ne yapar:** Sahibi ve yazanlar, sitede hesabı olan birini ekler (kullanıcı adı ya da doğrulanmış adres, tam yazılır); yazan kendinden fazlasını veremez, kimseyi çıkaramaz. Linki yalnızca sahibi açar, yeniler, kapatır. Çok oyunlu bir projede link yalnızca o oyunu ve yalnızca okutur.
- **Link** (`server/src/links.rs`, sayfası `app/web/link/`): `/p/<kod>`, kapatılana kadar geçerli; `gate/secret/links.json`'da durur, yedeğe girmez. Kapanınca ya da yenilenince içeridekiler hemen çıkar. Hesabı olan, linkin rolüyle oyuna girer. Yazma ve not linkinde hesabı olmayan aynı sayfada hesap açabilir: bir link günde en çok 20 hesap açar, böyle gelenin diski 200 MB'tır ve "linkle geldi" diye görünür; link kapansa da hesabı kalır.
- **Hesabı olmayan** yalnızca okur: oyunun odasını izler, komutlara, dosyalara ve PDF'e ulaşamaz. Kimsenin gerçek adını görmez, onun için herkes bir hayvandır ("Meraklı Kirpi"); bunu açan bir ayar yoktur. Oda ona giden iletileri ayrı hazırlar, gerçek ad ve kimlik sunucudan çıkmaz. Notları ancak sahibi açarsa, onları da adsız görür. Kapakta ve metinde yazan adlar oyunun kendisidir, görünür.
- Sitede kimlerin hesabı olduğu kimseye listelenmez: `/projects/people` yalnızca birlikte çalışılanları verir, ad aramak da parola denemek gibi yavaşlatılır.

## Masaüstü siteye bağlanır

Masaüstündeki Dactile bir siteye bağlanabilir; sitedeki oyunlar ve projeler orada da açılır, canlı yazma dahil. Yerel oyunlar ve çevrimdışı yazma olduğu gibi kalır.

- **Bağlama:** Masaüstü "Çevrimiçi" bölümünde adresi alır, kapıdan bir kod ister (`POST /api/cihaz`) ve tarayıcıda `/cihaz/<kod>` sayfasını açar. Orada girişli kişi aynı kodu görüp onaylar; masaüstü bu arada yalnızca kendisinin bildiği bir sözle bekler (`GET /api/cihaz/<söz>`) ve onaydan sonra kendi anahtarını alır. Masaüstüne parola yazılmaz; Google ile girenler de bağlar.
- **Anahtar:** Bir yıl süren bir oturum, `Authorization: Bearer` ile gider; çerez gibi kendiliğinden gitmediği için başka bir site onu kullanamaz. Masaüstünde `site.toml` dosyasında, ayarların yanında ve yalnızca kişinin okuyabileceği haliyle durur. Kişi listeden çıkarılınca ya da parolası değişince biter. Ayarlar > Hesabım'da bağlı bilgisayarlar listelenir ve kaldırılır.
- **Komutlar:** Tarayıcının komutları HTTP'ye çeviren katmanı ortaktır (`app/src/lib/site/commands.ts`). Tarayıcı onu `fetch` ile, masaüstü Rust tarafından (`app/src-tauri/src/site.rs`) anahtarıyla kullanır. Bir site oyunu açıkken masaüstünün komutları siteye gider (`app/src/lib/site/desk.ts`); yalnızca metin okuyan komutlar ve ayarlar bilgisayarda kalır.
- **Canlı oda:** WebSocket anahtarı taşıyamadığı için masaüstü otuz saniyelik, tek kullanımlık bir bilet ister (`/api/oda/bilet`).
- **Sürüm:** `/api/door` ve `/api/version` sitenin sürümünü ve API numarasını söyler. Masaüstünün numarası farklıysa sitedeki oyunları açmaz, sürümlerin uyuşmadığını söyler. Numara (`API`) sunucuda ve `commands.ts`'te aynıdır; bir test bunu denetler.
- **Güncelleme:** `deploy.sh` siteyi kurarken aynı commit'in masaüstünü de derler, depo dışındaki anahtarla (`~/.config/dactile-release/updater.key`) imzalar ve sitenin `/indir/` yoluna `latest.json` ile koyar. Bağlı bir masaüstü (yalnızca AppImage) açılışta oraya bakar; sürümün `+` sonrası commit zamanıdır ve kendi zamanından yeniyse güncellemeyi önerir. İmzası tutmayan indirme kurulmaz. Açık anahtar `tauri.conf.json`'dadır.
- **Windows:** 2.1'den beri Windows'taki Dactile bilgisayardaki oyunları da açar; PDF'i Typst yapar. Orada TeX yok: Typst'e geçmemiş çıktılar (oyuncu kopyaları, notlu PDF, rol tablosu, kitap) henüz çıkmaz, taranmış PDF okunmaz. Yalnızca bir sitenin oyunlarını açan hali (`local_plays`, `app/src-tauri/src/lib.rs`) `DACTILE_SITE_ONLY` ile denenir. Kurulum `deploy.sh`'te bu bilgisayarda çapraz derlenir (cargo-xwin, NSIS), imzalanır ve `/indir/Dactile-kurulum.exe` olarak konur. Aynı `.exe` bir klasörde taşınabilir olarak da konur (`/indir/Dactile-tasinabilir.zip`, içinde `packaging/windows/OKU.txt`); sitede Ayarlar > Hesabım'daki indirme bağlantısı bunu verir: kurulum yok, antivirüsün boşa çıkaracağı kısayol yok. Kurulum kullanıcı başına kurulur, yönetici izni istemez. İkisi de kendini siteden günceller: kurulu olan kurulumu çalıştırarak, taşınabilir olan (yanında `uninstall.exe` olmayan) imzalı yeni `/indir/Dactile.exe`'yi kendi yerine koyarak (`latest.json`'da `windows-x86_64-portable`). Kod imzası sertifikası olmadığı için Windows ilk açılışta "Windows kişisel bilgisayarınızı korudu" der: "Ek bilgi", sonra "Yine de çalıştır". Testler GitHub'ın Windows makinesinde koşar (`.github/workflows/ci.yml`, `windows`). İmzalı yol Microsoft Store'dur: `packaging/windows/store/pack.sh` aynı `.exe`'den bir MSIX paketi yapar, Store onu Microsoft'un sertifikasıyla imzalar. `release.yml` paketi yapar, Windows makinesinde kurup açar (`try.ps1`) ve `store` adıyla bırakır; Partner Center'a elle yüklenir. Adı ve yayıncısı Partner Center'ın verdikleridir. Store'dan kurulan kopyayı site değil Store günceller.

## Sıra

1. **Tek kişilik kurulum.** Bugünkü haliyle bir sunucuya; kurulum betikleri gerçek makinede sınanır.
2. **Güvenlik ve yedek.** Yapılanlar: XeLaTeX kutusu, kötü giden yedeğin ana ekranda söylenmesi, yüklenen belgelerin temizliği, diskte duran süreli oturumlar, yanlış parola sınırı. Sonra eklenenler: içe aktarma araçları (`pdftotext`, `pdftoppm`, `tesseract`) da kutuda; kişi başına disk sınırı (`DACTILE_QUOTA_MB`, yüklemeyi ve yeni dosyaları durdurur, yazmayı asla; yöneticisi olduğu projeler de sayılır, bir kişi en çok 200 projenin yöneticisi olur). Her kişinin süreci kutuda, sayfaların neyi çalıştırabileceği (CSP), şifreli yedek ve ayrı kullanıcısı da yazıldı. Kalanlar: bunların sunucuda açılması, bir kez gerçek geri yükleme.
3. **Yazarken tarayıcı.** Metin komutları WebAssembly'de (yapıldı). Kalan: sözlük siteyle gelsin ki yazım denetimi de tarayıcıda çalışsın; özetler ve notlar metinle birlikte gelsin.
4. **Çok kişi.** Yapılanlar: kişi başına süreç, giriş kapısı, hesaplar (kullanıcı adı ve parola, e-postayla davet, parolamı unuttum, adres doğrulama), ana ekranda kim olduğu ve çıkış, Ayarlar'da "Hesabım" ve sahibe "Kişiler" (davet, geri alma, parola bağlantısı, çıkarma). Google girişi de yazıldı (gerçek Google'a karşı denenecek). Kalan: herkes aynı sayfa (özgür bir yazı tipi iki tarafta varsayılan, sunucuda sabit TeX Live).
5. **Ekip.** Yapılanlar: projeler ve proje başına roller (yönetici, yazar, okur), Projeler sayfası, ana ekranda proje sekmeleri, projeye yeni oyun, sırayla yazmada yazanın adı. Yapılanlar ayrıca: canlı yazma, sırayla ve birlikte arasında geçiş, okurun canlı görünümü. Kalanlar: notların canlı paylaşımı, notçu ve oyuncu rolleri, oyuncu görünümü, sürüm geçmişi ekranı.

Sonraya: herkese açık site, kendi kurulum rehberi, çevrimdışı yazma, tarayıcıda derleme, uçtan uca şifreleme.

## Denemelerden bilinenler

İlk aşamada dört şey ayrı ayrı denendi; kodları bu depoya alınmadı, bulguları şunlar:

- **Çekirdek tarayıcıda:** Görünüm çıktısı yereldekiyle birebir aynı; yaklaşık 54 KB (gzip); 100 sayfalık oyunda bir görünüm 10 ms.
- **Canlı yazma (Yjs) gerçek editörde çalışıyor:** İki yazar ve bir okurla; Türkçe harfler ve emoji iki yönde sağlam; geri alma yalnızca kişinin kendi yazdığını alıyor; sunucu kapalıyken yazılanlar dönünce birleşiyor. Kesintisiz yazarken görünüm en geç yarım saniyede tazeleniyor.
  - Kalanlar: sekme yenilenince eski imleç bir süre hayalet kalıyor; imleçteki adı sunucu denetlemiyor; süresi dolan geçişte arayüz yenisini istemeli.
- **Kutuda derleme çalışıyor:** `bwrap` içinde ağ, süreç ve kullanıcı alanları ayrı; `\input{/etc/passwd}`, ev klasörü, `/proc`, `\write18`, dışarıya yazma, sonsuz döngü, bellek ve disk doldurma denemelerinin hepsi durduruldu. 211 sayfalık oyun 22 saniyede, tepe bellek 350 MB.
  - **`openin_any=p` yeni TeX Live'da hiçbir şey yapmıyor:** okumaya karşı tek duvar kutu. Kutuya bağlanan her yer oyun tarafından okunabilir; oralarda gizli bir şey durmamalı.
  - **Ubuntu 24.04 ve sonrası `bwrap`'ı engelleyebilir** (ayrıcalıksız kullanıcı alanları AppArmor ile kısıtlı). `setup.sh` ona izin veren profili kurar.
  - `xdvipdfmx`, `/etc/paperspecs` olmadan `a4`'ü tanımıyor.
  - Yazı tipleri makineye bağlı: sunucudaki paket sabitlenmeli. Toplam bellek sınırı `cgroup` ile konmalı.

## Güvenlik notları

- Tarayıcıdan gelen her yol kişinin klasörüne göre denetlenir; dosya adı olan alanlar yalnızca düz ad olabilir. Yeni bir komut yol alıyorsa `confine.rs`'e eklenir.
- Site, sayfalarına yalnızca kendi dosyalarını yükletir ve çalıştırır (`Content-Security-Policy`, `server/src/lib.rs`). Sayfa dışarıdan bir şey isteyecekse oraya eklenir.
- Yazan her istek arayüzün kendi başlığını taşımak zorundadır; başka sitenin formu ekleyemez.
- Site sahibi oyunları teknik olarak okuyabilir; ekibe söylenir. Kayıtlara oyun metni yazılmaz.
- Gerçek ortam ile test ortamı ayrıdır. Testler yalnızca uydurma oyunlarla çalışır.
