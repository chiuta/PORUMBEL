# PORUMBEL

<p align="center"><img src="docs/img/panel-en.png" alt="Paneli i PORUMBEL" width="320"></p>

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · **Shqip** · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

*Porumbel* në rumanisht do të thotë „pëllumb” — një pëllumb postar për skanimet tuaja.

Merr fotografitë që bëni me **Open Camera** në telefonin tuaj, i vendos **automatikisht** në një dosje në
kompjuterin tuaj, një nëndosje për çdo seancë fotografimi, dhe çdo seancë të përfunduar e hap në
**[LegatorOCR](https://github.com/chiuta/LegatorOCR)** (ndarje → drejtim i anuar → prerje → PDF me OCR).

Një program i vetëm i vogël, **pa crates të jashtme**, për Windows / macOS / Linux. Trade-free: pa llogari, pa re (cloud),
asgjë nuk del nga rrjeti juaj.

```
 phone (Open Camera)                       computer
 ┌──────────────┐   ① Wi-Fi: WebDAV / upload page ─┐
 │ DCIM/Open…   │   ② USB or Wi-Fi: adb            ├─► PORUMBEL ─► inbox/2026-11-14_13-55-01/ ─► LegatorOCR
 └──────────────┘   ③ synced folder (Syncthing…)  ─┘            (one folder per session)
```

## Fillim i shpejtë

1. Ekzekutoni `porumbel` një herë. Krijon skedarin e vet të cilësimeve (rruga shtypet) me një token qasjeje të rastësishëm
   dhe nis serverin lokal. LegatorOCR gjendet automatikisht kur `legatorocr-gui` ndodhet pranë
   PORUMBEL ose në `PATH` (përndryshe vendosni `launch =`).
2. Zgjidhni **një** mënyrë për të lëvizur fotografitë (të tria mund të punojnë bashkë):

   | | Si | Çfarë duhet në telefon | E mirë për |
   |---|---|---|---|
   | ① **Wi-Fi** | `porumbel qr` → skanoni kodin → zgjidhni fotografitë në shfletues, **ose** lëreni një aplikacion sinkronizimi të dërgojë dosjen e kamerës në adresën WebDAV | një shfletues, ose një aplikacion sinkronizimi që mbështet WebDAV (FolderSync, Round Sync, …) | pa kabllo, pa konfigurim në kompjuter |
   | ② **ADB** | `porumbel --adb` — merr fotografitë e reja drejtpërdrejt nga dosja e kamerës, çdo disa sekonda | USB debugging i aktivizuar, Android 6+ | më i shpejti, plotësisht automatik, pa rrjet |
   | ③ **Dosje e sinkronizuar** | `porumbel --watch ~/Syncthing/OpenCamera` | çdo aplikacion që sinkronizon një dosje me kompjuterin (Syncthing-Fork, …) | plotësisht automatik, Wi-Fi |

   Hap pas hapi për secilën mënyrë, me cilësimet e Open Camera: [docs/SETUP.md](docs/SETUP.md) (edhe në rumanisht, frëngjisht, italisht, spanjisht, portugalisht, gjermanisht, hungarisht).
   Diçka nuk punon? `porumbel doctor` kontrollon dosjen, portën, rrjetin, LegatorOCR dhe (me `--adb`) telefonin.
3. Fotografoni faqet tuaja. Kur ndaloni për 90 sekonda (cilësimi `session_gap`), seanca mbyllet dhe
   LegatorOCR hapet me atë dosje të ngarkuar tashmë. Rendi i faqeve = rendi i skedarëve = rendi i fotografimit.

Paneli i kontrollit (gjendja, kodi QR, seancat, butonat „hap në LegatorOCR”, ngarkim nga shfletuesi):
`http://localhost:8750/?t=YOUR_TOKEN` — adresa shtypet në nisje.

**Versionet për Linux** (faqja e botimeve): `linux-x86_64`, `linux-aarch64`, `linux-i686`, `linux-armv7`, `linux-riscv64` — të gjitha të lidhura statikisht, kështu që punojnë në shpërndarje të vjetra dhe nuk kërkojnë ndonjë glibc të veçantë. Gjithashtu Windows dhe macOS (Apple silicon dhe Intel).

## Seancat dhe LegatorOCR

Fotografitë e bëra me më pak se `session_gap` sekonda ndërmjet tyre shkojnë në të njëjtën dosje, të emërtuar sipas vulës kohore
të fotografisë së parë (Open Camera i emërton skedarët `IMG_20261114_135501.jpg`; emrat e tjerë marrin kohën UTC).
Kur përfundon një seancë, PORUMBEL ekzekuton `legatorocr-gui <session folder>`, që ngarkon çdo imazh në të.
LegatorOCR nuk ka ndërfaqe „shto në dritaren që po punon”, kështu që çdo seancë hapet në dritaren e vet; përdorni
`open = manual` nëse parapëlqeni të shtypni vetë butonin në panel (ose të ekzekutoni `porumbel open-last`).
Nëse LegatorOCR nuk gjendet, dosja hapet në vend të kësaj në menaxherin e skedarëve.

Fotografitë e marra tashmë mbahen mend (emri + madhësia): një aplikacion sinkronizimi që ngarkon sërish të njëjtën fotografi
merr përgjigjen „ok” dhe asgjë nuk dyfishohet. `porumbel forget` e pastron atë kujtesë.

Në nisjen e parë, mënyra ADB dhe vëzhgimi i dosjes i lënë të paprekura fotografitë që **janë tashmë atje**
(`--adb-all` / `--watch-all` i importojnë).

## Cilësimet

Një skedar i thjeshtë `key = value`; flamujt e vijës së komandës me të njëjtët emra e mbivendosin (`porumbel --help`).

| çelësi | parazgjedhja | kuptimi |
|---|---|---|
| `inbox` | `~/PORUMBEL` | dosja e destinacionit |
| `token` | i rastësishëm | fjalëkalimi për gjithçka që bën serveri |
| `serve`, `bind`, `port` | `true`, `0.0.0.0`, `8750` | server LAN (përdorni `bind = 127.0.0.1` për vetëm lokal) |
| `max_upload_mb` | `300` | fotografia më e madhe e pranuar |
| `adb`, `adb_path`, `adb_serial`, `phone_dir` | joaktiv, `adb`, çdo, `/sdcard/DCIM/OpenCamera` | transporti ADB |
| `adb_interval`, `adb_all`, `adb_delete` | `3`, joaktiv, joaktiv | sekonda ndërmjet kontrolleve; importo fotografitë e vjetra; hiq nga telefoni pas kopjes së verifikuar |
| `watch` (i përsëritshëm), `watch_move`, `watch_all`, `watch_interval` | – | transporti me dosje të sinkronizuar |
| `session_gap` | `90` | sekondat e pasivitetit që e mbyllin një seancë |
| `open`, `launch`, `launch_args` | `auto`, zbulim automatik | kur/si niset LegatorOCR |
| `extensions` | `jpg, jpeg, png, tif, tiff, bmp` | llojet e pranuara të imazheve (ato që lexon LegatorOCR) |
| `verify_content` | `true` | refuzo skedarët bajtet e parë të të cilëve nuk përputhen me shtesën |
| `adb_timeout` | `60` | sekonda para se një komandë `adb` e bllokuar të ndërpritet |

Skedari i cilësimeve kërkohet pranë programit (`porumbel.conf`, i përshtatshëm për kopje portative), përndryshe në
`~/.config/porumbel/` (Linux), `~/Library/Application Support/porumbel/` (macOS) ose `%APPDATA%\porumbel\` (Windows).

## Siguria

Shihni [SECURITY.md](SECURITY.md) për listën e plotë. Shkurt:

* Serveri flet HTTP të thjeshtë në rrjetin tuaj lokal. Çdo gjë kërkon tokenin (parametri i kërkesës `t`, titulli
  `X-Porumbel-Token`, ose fjalëkalimi i HTTP Basic). Tokeni dhe fotografitë udhëtojnë të pashifruara — përdorni një Wi-Fi që
  i besoni, mënyrën ADB, ose `bind = 127.0.0.1`. **Mos** e ekspozoni portën në internet.
* Ruhen vetëm imazhe të vërteta (shtesa dhe bajtet e parë duhet të përputhen), me emra të thjeshtë skedarësh, me kufi madhësie,
  shkruhen në një skedar të përkohshëm dhe zhvendosen në vend vetëm kur janë të plota.
* Butonat në panel që ndryshojnë diçka kërkojnë tokenin në kërkesë ose titull, jo vetëm autentikimin Basic.
* Mënyra ADB vetëm lexon dosjen e kamerës; `adb_delete` heq një fotografi nga telefoni vetëm pasi kopja në
  kompjuter ka të njëjtën madhësi. Dosjet e sinkronizuara: lidhjet simbolike nuk ndiqen.

## Ndërtimi dhe testimi

```
cargo build --release          # target/release/porumbel  (Rust 1.75+)
cargo test                     # unit, integration and adversarial tests (hostile input, races, fake phone)
node tools/check-panel.mjs     # panel script syntax and translation keys
python3 tools/check-qr.py      # QR encoder against an independent reader (pip install zxing-cpp pillow)
```

Testet e integrimit drejtojnë serverin e vërtetë përmes TCP (WebDAV, ngarkime me copa, rregullat e tokenit), e ekzekutojnë transportin
ADB kundrejt një skripti zëvendësues `adb`, vëzhguesin e dosjes kundrejt një dosjeje të përkohshme dhe nisësin
kundrejt një `legatorocr-gui` zëvendësues.

## Kufizime të sinqerta

* Ende nuk është provuar me telefon të vërtetë: pjesa e protokollit është testuar me `curl` dhe socket-e të papërpunuara, ADB me një skript
  zëvendësues. Aplikacionet e sinkronizimit ndryshojnë në mënyrën si flasin WebDAV; klientët që ngarkojnë përmes një emri të përkohshëm dhe
  pastaj bëjnë `MOVE` mbështeten, `DELETE` jo (`LOCK` merr përgjigje me një token të padëmshëm).
* Mënyra ADB kërkon Android 6 ose më të ri (përdor `find` dhe `stat` në telefon).
* Rrugët e kodit për Windows dhe macOS kontrollohen nga rrjedha e punës CI, jo në makinën e këtij autori.
* `porumbel qr` e vizaton kodin me karaktere blloku; në një terminal të errët shfaqet i përmbysur dhe disa skanerë e refuzojnë — atëherë përdorni imazhin QR në panel.
* Paneli flet të njëjtat tetë gjuhë si LegatorOCR; udhëzuesi i konfigurimit hap pas hapi ekziston vetëm në rumanisht dhe anglisht.

## Licenca

MIT — shihni [LICENSE](LICENSE). © 2026 Alexio.


## Funksionim automatik

→ [docs/AUTOMATION.en.md](docs/AUTOMATION.en.md)
