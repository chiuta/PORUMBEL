# PORUMBEL

<p align="center"><img src="docs/img/panel-en.png" alt="PORUMBEL paneli" width="320"></p>

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · **Türkçe** · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

*Porumbel* Rumencede "güvercin" demektir — taramalarınız için bir posta güvercini.

Telefonunuzda **Open Camera** ile çektiğiniz fotoğrafları bilgisayarınızdaki bir klasöre **otomatik olarak** bırakır;
her çekim oturumu için bir alt klasör açar ve biten her oturumu
**[LegatorOCR](https://github.com/chiuta/LegatorOCR)** içinde açar (bölme → eğrilik giderme → kırpma → OCR'li PDF).

Tek, küçük bir program, **üçüncü taraf crate yok**, Windows / macOS / Linux. Trade-free (ticaretten arınmış): hesap yok, bulut yok,
hiçbir şey ağınızdan dışarı çıkmaz.

```
 phone (Open Camera)                       computer
 ┌──────────────┐   ① Wi-Fi: WebDAV / upload page ─┐
 │ DCIM/Open…   │   ② USB or Wi-Fi: adb            ├─► PORUMBEL ─► inbox/2026-11-14_13-55-01/ ─► LegatorOCR
 └──────────────┘   ③ synced folder (Syncthing…)  ─┘            (one folder per session)
```

## Hızlı başlangıç

1. `porumbel` programını bir kez çalıştırın. Rastgele bir erişim belirteciyle ayar dosyasını oluşturur (yolu yazdırılır)
   ve yerel sunucuyu başlatır. `legatorocr-gui`, PORUMBEL'in yanında ya da `PATH` içinde duruyorsa LegatorOCR
   otomatik bulunur (aksi halde `launch =` ayarını yapın).
2. Fotoğrafları taşımak için **bir** yol seçin (üçü birlikte çalışabilir):

   | | Nasıl | Telefonda gerekenler | Uygun olduğu durum |
   |---|---|---|---|
   | ① **Wi-Fi** | `porumbel qr` → kodu tarayın → tarayıcıda fotoğrafları seçin, **ya da** bir eşitleme uygulamasının kamera klasörünü WebDAV adresine göndermesini sağlayın | bir tarayıcı ya da WebDAV destekli bir eşitleme uygulaması (FolderSync, Round Sync, …) | kablosuz, bilgisayarda kurulum gerektirmez |
   | ② **ADB** | `porumbel --adb` — yeni fotoğrafları birkaç saniyede bir doğrudan kamera klasöründen çeker | USB hata ayıklama açık, Android 6+ | en hızlı, tamamen otomatik, ağ gerektirmez |
   | ③ **Eşitlenen klasör** | `porumbel --watch ~/Syncthing/OpenCamera` | bir klasörü bilgisayara eşitleyen herhangi bir uygulama (Syncthing-Fork, …) | tamamen otomatik, Wi-Fi |

   Open Camera ayarlarıyla birlikte her yol için adım adım anlatım: [docs/SETUP.md](docs/SETUP.md) (Română, Français, Italiano, Español, Português, Deutsch, Magyar dillerinde de var).
   Bir şey çalışmıyor mu? `porumbel doctor` klasörü, bağlantı noktasını, ağı, LegatorOCR'yi ve (`--adb` ile) telefonu kontrol eder.
3. Sayfalarınızı çekin. 90 saniye ara verdiğinizde (`session_gap` ayarı) oturum kapanır
   ve LegatorOCR, o klasör zaten yüklenmiş olarak açılır. Sayfa sırası = dosya sırası = çekim sırası.

Denetim paneli (durum, QR kodu, oturumlar, "LegatorOCR'de aç" düğmeleri, tarayıcıdan yükleme):
`http://localhost:8750/?t=YOUR_TOKEN` — adres başlangıçta yazdırılır.

**Linux derlemeleri** (sürümler sayfası): `linux-x86_64`, `linux-aarch64`, `linux-i686`, `linux-armv7`, `linux-riscv64` — hepsi statik olarak bağlanmıştır, bu yüzden eski dağıtımlarda çalışır ve belirli bir glibc gerektirmez. Windows ve macOS (Apple silicon ve Intel) için de var.

## Oturumlar ve LegatorOCR

Birbirinden `session_gap` saniyeden daha kısa aralıkla çekilen fotoğraflar, ilk fotoğrafın zaman damgasıyla
adlandırılan aynı klasöre girer (Open Camera dosyalara `IMG_20261114_135501.jpg` gibi ad verir; diğer adlara UTC saati verilir).
Bir oturum bittiğinde PORUMBEL, içindeki tüm görüntüleri yükleyen `legatorocr-gui <oturum klasörü>` komutunu çalıştırır.
LegatorOCR'de "çalışan pencereye ekle" arayüzü yoktur, bu yüzden her oturum kendi penceresinde açılır; düğmeye
panelden basmayı tercih ederseniz `open = manual` kullanın (ya da `porumbel open-last` çalıştırın).
LegatorOCR bulunamazsa klasör bunun yerine dosya yöneticisinde açılır.

Daha önce alınmış fotoğraflar hatırlanır (ad + boyut): aynı resmi yeniden yükleyen bir eşitleme uygulamasına
"ok" yanıtı verilir ve hiçbir şey çoğaltılmaz. `porumbel forget` bu belleği temizler.

İlk çalıştırmada ADB modu ve klasör izleme, **zaten orada olan** fotoğraflara dokunmaz
(`--adb-all` / `--watch-all` bunları içe aktarır).

## Ayarlar

Düz bir `anahtar = değer` dosyası; aynı adlı komut satırı bayrakları bunları geçersiz kılar (`porumbel --help`).

| anahtar | varsayılan | anlamı |
|---|---|---|
| `inbox` | `~/PORUMBEL` | hedef klasör |
| `token` | rastgele | sunucunun yaptığı her şey için parola |
| `serve`, `bind`, `port` | `true`, `0.0.0.0`, `8750` | LAN sunucusu (yalnızca yerel için `bind = 127.0.0.1` kullanın) |
| `max_upload_mb` | `300` | kabul edilen en büyük fotoğraf |
| `adb`, `adb_path`, `adb_serial`, `phone_dir` | kapalı, `adb`, herhangi biri, `/sdcard/DCIM/OpenCamera` | ADB aktarımı |
| `adb_interval`, `adb_all`, `adb_delete` | `3`, kapalı, kapalı | yoklama saniyesi; eski fotoğrafları içe aktar; doğrulanmış kopyadan sonra telefondan sil |
| `watch` (tekrarlanabilir), `watch_move`, `watch_all`, `watch_interval` | – | eşitlenen klasör aktarımı |
| `session_gap` | `90` | oturumu bitiren boşta kalma saniyesi |
| `open`, `launch`, `launch_args` | `auto`, otomatik algılama | LegatorOCR'nin ne zaman/nasıl başlatılacağı |
| `extensions` | `jpg, jpeg, png, tif, tiff, bmp` | kabul edilen görüntü türleri (LegatorOCR'nin okuduklarıyla aynı) |
| `verify_content` | `true` | ilk baytları uzantısıyla uyuşmayan dosyaları reddet |
| `adb_timeout` | `60` | takılan bir `adb` komutunun sonlandırılmasından önceki saniye |

Ayar dosyası önce programın yanında (`porumbel.conf`, taşınabilir kopya için kullanışlı), yoksa
`~/.config/porumbel/` (Linux), `~/Library/Application Support/porumbel/` (macOS) ya da `%APPDATA%\porumbel\` (Windows) içinde aranır.

## Güvenlik

Tam liste için [SECURITY.md](SECURITY.md) dosyasına bakın. Kısaca:

* Sunucu yerel ağınızda düz HTTP konuşur. Her şey için belirteç gerekir (sorgu `t`, başlık
  `X-Porumbel-Token` ya da HTTP Basic parolası). Belirteç ve fotoğraflar şifrelenmeden iletilir — güvendiğiniz bir Wi-Fi'yi,
  ADB modunu ya da `bind = 127.0.0.1` ayarını kullanın. Bağlantı noktasını internete **açmayın**.
* Yalnızca gerçek görüntüler saklanır (uzantı ve ilk baytlar uyuşmalıdır), düz dosya adlarıyla, boyut sınırlı olarak,
  geçici bir dosyaya yazılır ve yalnızca tamamlandığında yerine taşınır.
* Paneldeki bir şeyi değiştiren düğmeler, yalnızca Basic kimlik doğrulaması değil, sorguda ya da başlıkta belirteç de ister.
* ADB modu yalnızca kamera klasörünü okur; `adb_delete`, bir fotoğrafı telefondan ancak bilgisayardaki kopya
  aynı boyuta sahip olduktan sonra siler. Eşitlenen klasörler: sembolik bağlantılar izlenmez.

## Derleme ve test

```
cargo build --release          # target/release/porumbel  (Rust 1.75+)
cargo test                     # unit, integration and adversarial tests (hostile input, races, fake phone)
node tools/check-panel.mjs     # panel script syntax and translation keys
python3 tools/check-qr.py      # QR encoder against an independent reader (pip install zxing-cpp pillow)
```

Entegrasyon testleri gerçek sunucuyu TCP üzerinden sürer (WebDAV, parçalı yüklemeler, belirteç kuralları), ADB
aktarımını sahte bir `adb` betiğine karşı, klasör izleyiciyi geçici bir klasöre karşı ve başlatıcıyı
sahte bir `legatorocr-gui` karşısında çalıştırır.

## Dürüst sınırlar

* Henüz gerçek bir telefonla denenmedi: protokol tarafı `curl` ve ham soketlerle, ADB ise sahte
  bir betikle test edildi. Eşitleme uygulamalarının WebDAV konuşma biçimi farklıdır; geçici bir adla yükleyip ardından
  `MOVE` yapan istemciler desteklenir, `DELETE` desteklenmez (`LOCK`'a zararsız bir belirteçle yanıt verilir).
* ADB modu Android 6 ya da daha yenisini gerektirir (telefonda `find` ve `stat` kullanır).
* Windows ve macOS kod yolları, bu yazarın makinesinde değil CI iş akışında denetlenir.
* `porumbel qr` kodu blok karakterlerle çizer; koyu bir terminalde ters görünür ve bazı tarayıcılar bunu reddeder — o zaman paneldeki QR görüntüsünü kullanın.
* Panel, LegatorOCR ile aynı sekiz dili konuşur; adım adım kurulum kılavuzu yalnızca Rumence ve İngilizce olarak vardır.

## Lisans

MIT — bkz. [LICENSE](LICENSE). © 2026 Alexio.


## Otomatik çalışma

→ [docs/AUTOMATION.en.md](docs/AUTOMATION.en.md)
