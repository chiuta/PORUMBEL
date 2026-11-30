# PORUMBEL

<p align="center"><img src="docs/img/panel-en.png" alt="PORUMBEL paneli" width="320"></p>

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · **Qırımtatarca** · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

*Porumbel* Rumıncada "güvercin" demektir — taramalarıñız içün bir poçta güvercini.

Telefonıñızda **Open Camera** ile çekken fotoğraflarnı kompyuteriñizdeki bir paketke **özünden-özü** taşlay,
er bir çekim oturımı içün bir alt paket açıp, bitken er oturımnı
**[LegatorOCR](https://github.com/chiuta/LegatorOCR)** içinde açar (bölüv → eğriliknen düzeltüv → kesüv → OCR ile PDF).

Bir küçük programma, **üçünci taraf crate yoq**, Windows / macOS / Linux. Trade-free (ticaretsiz): hesap yoq, bulut yoq,
hiç bir şey tarmağıñızdan çıqmay.

```
 phone (Open Camera)                       computer
 ┌──────────────┐   ① Wi-Fi: WebDAV / upload page ─┐
 │ DCIM/Open…   │   ② USB or Wi-Fi: adb            ├─► PORUMBEL ─► inbox/2026-11-14_13-55-01/ ─► LegatorOCR
 └──────────────┘   ③ synced folder (Syncthing…)  ─┘            (one folder per session)
```

## Tez başlanğıç

1. `porumbel` programmasını bir kere işletiñiz. Tesadüfiy irişim belgisi ile ayarlar dosyasını yaratır (yolu bastırıla)
   ve yerli serverni başlata. `legatorocr-gui` PORUMBEL'niñ yanında yaki `PATH` içinde olsa, LegatorOCR
   özünden-özü tapıla (aksi hâlde `launch =` ayarlañız).
2. Fotoğraflarnı taşımaq içün **bir** yol saylañız (üçü birden işleybilir):

   | | Nasıl | Telefonda kerekken | Yaraşqan |
   |---|---|---|---|
   | ① **Wi-Fi** | `porumbel qr` → kodnı tarañız → brauzerde fotoğraflarnı saylañız, **yaki** bir sinhronizatsiya ilovasını kamera paketini WebDAV adresine yollamağa tüzüñiz | bir brauzer yaki WebDAV destekleycek sinhronizatsiya ilovası (FolderSync, Round Sync, …) | kabelsiz, kompyuterde tüzetüv kerek degil |
   | ② **ADB** | `porumbel --adb` — yañı fotoğraflarnı kamera paketinden toğrudan, er birkaç saniyede alır | USB ayıklav açıq, Android 6+ | eñ tez, tamamen özünden-özü, tarmaqsız |
   | ③ **Sinhronizatsiyalanğan paket** | `porumbel --watch ~/Syncthing/OpenCamera` | paketni kompyuterge sinhronizatsiyalağan er bir ilova (Syncthing-Fork, …) | tamamen özünden-özü, Wi-Fi |

   Open Camera ayarları ile er yol içün adım-adım añlatma: [docs/SETUP.md](docs/SETUP.md) (Română, Français, Italiano, Español, Português, Deutsch, Magyar tillerinde de bar).
   Bir şey işlemey mi? `porumbel doctor` paketni, portnı, tarmaqnı, LegatorOCR'nı ve (`--adb` ile) telefonnı teşkerir.
3. Sahifelerińizni çekiñiz. 90 saniye toqtağanıñızda (`session_gap` ayarı), oturım yapıla
   ve LegatorOCR o paket evelden yüklengen alda açıla. Sahife sırası = dosya sırası = çekim sırası.

Idare paneli (alet, QR kodu, oturımlar, "LegatorOCR'da aç" töğmeleri, brauzerden yüklev):
`http://localhost:8750/?t=YOUR_TOKEN` — adres başlanğıçta bastırıla.

**Linux yığmaları** (neşirler saifesi): `linux-x86_64`, `linux-aarch64`, `linux-i686`, `linux-armv7`, `linux-riscv64` — episi statik bağlanğan, onıñ içün eski dağıtımlarda işleylerler ve belli bir glibc talap etmeyler. Windows ve macOS (Apple silicon ve Intel) de bar.

## Oturımlar ve LegatorOCR

Biri-birinden `session_gap` saniyeden az fasıla ile çekilgen fotoğraflar, ilk fotoğrafnıñ vaqıt damğası ile
adlandırılğan bir paketke tüşe (Open Camera dosyalarnı `IMG_20261114_135501.jpg` kibi adlandıra; diger adlarğa UTC vaqıtı berile).
Bir oturım bitkende PORUMBEL, içindeki bütün resimlerni yükley bergen `legatorocr-gui <oturım paketi>` komandasını işlete.
LegatorOCR'da "açıq pencerege ekle" interfeysi yoq, onıñ içün er oturım öz penceresinde açıla; töğmege
paneldeki basmağa tercih etseñiz `open = manual` qullanıñız (yaki `porumbel open-last` işletiñiz).
LegatorOCR tapılmasa, paket onıñ yerine fayl menejerinde açıla.

Evelden alınğan fotoğraflar añda saqlana (ad + büyüklik): aynı resimni tekrar yükleyken sinhronizatsiya ilovasına
"ok" cevap berile ve hiç bir şey kopiyalanmay. `porumbel forget` bu añdan temizley.

İlk işletüvde ADB rejimi ve paket közetüvi **evelden orada olğan** fotoğraflarğa tokunmay
(`--adb-all` / `--watch-all` olarnı içeri ala).

## Ayarlar

Oñay bir `açar = qıymet` dosyası; aynı adlı komanda satırı bayraqları olarnı ğalebe eter (`porumbel --help`).

| açar | ögünden | manası |
|---|---|---|
| `inbox` | `~/PORUMBEL` | maqsat paketi |
| `token` | tesadüfiy | serverniñ yapqan er şey içün parola |
| `serve`, `bind`, `port` | `true`, `0.0.0.0`, `8750` | LAN serveri (faqat yerli içün `bind = 127.0.0.1` qullanıñız) |
| `max_upload_mb` | `300` | qabul etilgen eñ büyük fotoğraf |
| `adb`, `adb_path`, `adb_serial`, `phone_dir` | qapalı, `adb`, er biri, `/sdcard/DCIM/OpenCamera` | ADB taşıması |
| `adb_interval`, `adb_all`, `adb_delete` | `3`, qapalı, qapalı | soraw saniyeleri; eski fotoğraflarnı içeri al; teşkerilgen kopiyadan soñ telefondan sil |
| `watch` (tekrarlanabilir), `watch_move`, `watch_all`, `watch_interval` | – | sinhronizatsiyalanğan paket taşıması |
| `session_gap` | `90` | oturımnı bitirgen boş saniyeler |
| `open`, `launch`, `launch_args` | `auto`, özünden-özü añlav | LegatorOCR'nıñ qaçan/nasıl başlatılğanı |
| `extensions` | `jpg, jpeg, png, tif, tiff, bmp` | qabul etilgen resim türleri (LegatorOCR'nıñ oqığanları) |
| `verify_content` | `true` | ilk baytları uzantısına uymağan dosyalarnı red et |
| `adb_timeout` | `60` | tutulıp qalğan `adb` komandası öldürilmezden evelki saniyeler |

Ayarlar dosyası programmanıñ yanında (`porumbel.conf`, taşınıcı kopiya içün qolay), aksi hâlde
`~/.config/porumbel/` (Linux), `~/Library/Application Support/porumbel/` (macOS) yaki `%APPDATA%\porumbel\` (Windows) içinde qıdırıla.

## Emniyet

Tam cedvel içün [SECURITY.md](SECURITY.md) dosyasına baqıñız. Qısqası:

* Server yerli tarmağıñızda oñay HTTP ile soylaşa. Er şey içün belgi kerek (soraw `t`, başlıq
  `X-Porumbel-Token` yaki HTTP Basic parolası). Belgi ve fotoğraflar şifrelenmeden ketelär — ışanğan bir Wi-Fi,
  ADB rejimi yaki `bind = 127.0.0.1` qullanıñız. Portnı internetke **açmañız**.
* Faqat aqiqiy resimler saqlana (uzantı ve ilk baytlar uyuşmalı), oñay dosya adları ile, büyüklik çekleneräk,
  vaqtlı bir dosyağa yazıla ve faqat tamamlanğanda yerine köçürile.
* Paneldeki bir şeyni deñiştirgen töğmeler faqat Basic tasdiqlav degil, soraw yaki başlıqta belgi de ister.
* ADB rejimi faqat kamera paketini oqıy; `adb_delete` bir fotoğrafnı telefondan ancaq kompyuterdeki kopiya
  aynı büyüklikte olğanda soñ sile. Sinhronizatsiyalanğan paketler: simvolik bağlantılar közetilmey.

## Yığma ve sınav

```
cargo build --release          # target/release/porumbel  (Rust 1.75+)
cargo test                     # unit, integration and adversarial tests (hostile input, races, fake phone)
node tools/check-panel.mjs     # panel script syntax and translation keys
python3 tools/check-qr.py      # QR encoder against an independent reader (pip install zxing-cpp pillow)
```

Entegratsiya sınavları aqiqiy serverni TCP üzerinden yüräte (WebDAV, parça-parça yüklevler, belgi qaideleri), ADB
taşımasını sahte bir `adb` skripti ile, paket közetüvini vaqtlı bir paket ile ve başlatqıçnı
sahte bir `legatorocr-gui` ile işlete.

## Dürüst çekler

* Aqiqiy telefon ile daa denelmedi: protokol tarafı `curl` ve çiy soketler ile, ADB ise sahte
  bir skript ile sınaldı. Sinhronizatsiya ilovaları WebDAV'nı farqlı soylay; vaqtlı bir ad ile yükleyip soñra
  `MOVE` yapqan müşteriler desteklene, `DELETE` desteklenmey (`LOCK`'a zararsız bir belgi ile cevap berile).
* ADB rejimi Android 6 yaki yañısını talap ete (telefonda `find` ve `stat` qullana).
* Windows ve macOS kod yolları, bu müellifniñ makinesinde degil, CI iş akışında teşkerile.
* `porumbel qr` kodnı blok işaretler ile çize; qara terminalde tersine körüne ve bazı tarağıçlar onı red eteler — o zaman paneldeki QR resiminden faydalanıñız.
* Panel LegatorOCR ile aynı sekiz tilde soyley; adım-adım tüzetüv rehberi faqat Rumın ve İngliz tillerinde bar.

## Lisenziya

MIT — baqıñız [LICENSE](LICENSE). © 2026 Alexio.


## Özünden-özü iş

→ [docs/AUTOMATION.en.md](docs/AUTOMATION.en.md)
