# PORUMBEL

<p align="center"><img src="docs/img/panel-en.png" alt="Panelo de PORUMBEL" width="320"></p>

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · **Esperanto** · [Latina](README.la.md)

*Porumbel* en la rumana signifas „kolombo” — leterportanta kolombo por viaj skanaĵoj.

Ĝi prenas la fotojn, kiujn vi faras per **Open Camera** en via telefono, metas ilin **aŭtomate** en dosierujon en via
komputilo, unu subdosierujon por ĉiu foto-sesio, kaj malfermas ĉiun finitan sesion en
**[LegatorOCR](https://github.com/chiuta/LegatorOCR)** (dividi → rektigi → tondi → PDF kun OCR).

Unu malgranda programo, **sen eksteraj crates**, por Windows / macOS / Linux. Trade-free: sen konto, sen nubo,
nenio forlasas vian reton.

```
 phone (Open Camera)                       computer
 ┌──────────────┐   ① Wi-Fi: WebDAV / upload page ─┐
 │ DCIM/Open…   │   ② USB or Wi-Fi: adb            ├─► PORUMBEL ─► inbox/2026-11-14_13-55-01/ ─► LegatorOCR
 └──────────────┘   ③ synced folder (Syncthing…)  ─┘            (one folder per session)
```

## Rapida komenco

1. Ruligu `porumbel` unufoje. Ĝi kreas sian agordan dosieron (la vojo estas presata) kun hazarda alira ĵetono (token)
   kaj startigas la lokan servilon. LegatorOCR troviĝas aŭtomate, kiam `legatorocr-gui` troviĝas apud
   PORUMBEL aŭ en la `PATH` (alie agordu `launch =`).
2. Elektu **unu** manieron por transporti la fotojn (ĉiuj tri povas funkcii kune):

   | | Kiel | Kion necesas en la telefono | Taŭga por |
   |---|---|---|---|
   | ① **Wi-Fi** | `porumbel qr` → skanu la kodon → elektu fotojn en la retumilo, **aŭ** lasu sinkroniga aplikaĵo sendi la kameran dosierujon al la WebDAV-adreso | retumilo, aŭ sinkroniga aplikaĵo kapabla pri WebDAV (FolderSync, Round Sync, …) | sen kablo, sen agordado en la komputilo |
   | ② **ADB** | `porumbel --adb` — tiras novajn fotojn rekte el la kamera dosierujo, ĉiujn kelkajn sekundojn | USB-sencimigo ŝaltita, Android 6+ | plej rapida, tute aŭtomata, sen reto |
   | ③ **Sinkronigita dosierujo** | `porumbel --watch ~/Syncthing/OpenCamera` | ajna aplikaĵo, kiu sinkronigas dosierujon al la komputilo (Syncthing-Fork, …) | tute aŭtomata, Wi-Fi |

   Paŝo post paŝo por ĉiu maniero, kun la agordoj de Open Camera: [docs/SETUP.md](docs/SETUP.md) (ankaŭ en la rumana, franca, itala, hispana, portugala, germana, hungara).
   Io ne funkcias? `porumbel doctor` kontrolas dosierujon, pordon, reton, LegatorOCR kaj (kun `--adb`) la telefonon.
3. Fotu viajn paĝojn. Kiam vi paŭzas dum 90 sekundoj (agordo `session_gap`), la sesio fermiĝas kaj
   LegatorOCR malfermiĝas kun tiu dosierujo jam ŝargita. Ordo de paĝoj = ordo de dosieroj = ordo de fotado.

Kontrolpanelo (stato, QR-kodo, sesioj, butonoj „malfermi en LegatorOCR”, alŝutado el retumilo):
`http://localhost:8750/?t=YOUR_TOKEN` — la adreso estas presata ĉe la starto.

**Linuksaj eldonoj** (eldona paĝo): `linux-x86_64`, `linux-aarch64`, `linux-i686`, `linux-armv7`, `linux-riscv64` — ĉiuj statike ligitaj, do ili funkcias en malnovaj distribuoj kaj bezonas neniun apartan glibc. Ankaŭ Windows kaj macOS (Apple silicon kaj Intel).

## Sesioj kaj LegatorOCR

Fotoj faritaj malpli ol `session_gap` sekundojn unu post alia iras en la saman dosierujon, nomitan laŭ la tempostampo
de la unua foto (Open Camera nomas dosierojn `IMG_20261114_135501.jpg`; aliaj nomoj ricevas UTC-tempon).
Kiam sesio finiĝas, PORUMBEL ruligas `legatorocr-gui <session folder>`, kiu ŝargas ĉiun bildon en ĝi.
LegatorOCR ne havas interfacon „aldoni al jam funkcianta fenestro”, do ĉiu sesio malfermiĝas en sia propra fenestro; uzu
`open = manual`, se vi preferas mem premi la butonon en la panelo (aŭ ruli `porumbel open-last`).
Se LegatorOCR ne troviĝas, la dosierujo malfermiĝas anstataŭe en la dosiermanaĝero.

Jam ricevitaj fotoj estas memoritaj (nomo + grandeco): sinkroniga aplikaĵo, kiu denove alŝutas la saman bildon,
ricevas respondon „ok” kaj nenio duobliĝas. `porumbel forget` forigas tiun memoron.

Je la unua ruligo, la ADB-reĝimo kaj la dosierujo-gvatado lasas netuŝitaj la fotojn, kiuj **jam estas tie**
(`--adb-all` / `--watch-all` importas ilin).

## Agordoj

Simpla dosiero `key = value`; komandliniaj opcioj kun samaj nomoj superregas ĝin (`porumbel --help`).

| ŝlosilo | defaŭlto | signifo |
|---|---|---|
| `inbox` | `~/PORUMBEL` | cela dosierujo |
| `token` | hazarda | pasvorto por ĉio, kion la servilo faras |
| `serve`, `bind`, `port` | `true`, `0.0.0.0`, `8750` | loka reta servilo (uzu `bind = 127.0.0.1` por nur-loka) |
| `max_upload_mb` | `300` | plej granda akceptata foto |
| `adb`, `adb_path`, `adb_serial`, `phone_dir` | malŝaltita, `adb`, ajna, `/sdcard/DCIM/OpenCamera` | ADB-transporto |
| `adb_interval`, `adb_all`, `adb_delete` | `3`, malŝaltita, malŝaltita | sekundoj inter kontroloj; importi malnovajn fotojn; forigi el la telefono post kontrolita kopio |
| `watch` (ripetebla), `watch_move`, `watch_all`, `watch_interval` | – | transporto per sinkronigita dosierujo |
| `session_gap` | `90` | senaktivaj sekundoj, kiuj finas sesion |
| `open`, `launch`, `launch_args` | `auto`, aŭtomata detekto | kiam/kiel LegatorOCR estas startigita |
| `extensions` | `jpg, jpeg, png, tif, tiff, bmp` | akceptataj bildospecoj (tiuj, kiujn LegatorOCR legas) |
| `verify_content` | `true` | rifuzi dosierojn, kies unuaj bajtoj ne kongruas kun ilia finaĵo |
| `adb_timeout` | `60` | sekundoj antaŭ ol blokita `adb`-komando estas haltigita |

La agorda dosiero estas serĉata apud la programo (`porumbel.conf`, oportuna por portebla kopio), alie en
`~/.config/porumbel/` (Linux), `~/Library/Application Support/porumbel/` (macOS) aŭ `%APPDATA%\porumbel\` (Windows).

## Sekureco

Vidu [SECURITY.md](SECURITY.md) por la plena listo. Mallonge:

* La servilo parolas simplan HTTP en via loka reto. Ĉio postulas la ĵetonon (informpeto `t`, kaplinio
  `X-Porumbel-Token`, aŭ la pasvorto de HTTP Basic). La ĵetono kaj la fotoj vojaĝas nekriptitaj — uzu Wi-Fi-reton, kiun vi
  fidas, la ADB-reĝimon, aŭ `bind = 127.0.0.1`. **Ne** malfermu la pordon al la interreto.
* Nur veraj bildoj estas konservataj (finaĵo kaj unuaj bajtoj devas kongrui), sub simplaj dosiernomoj, grandeclimigitaj,
  skribitaj en provizoran dosieron kaj movitaj surloken nur kiam kompletaj.
* Butonoj en la panelo, kiuj ŝanĝas ion, bezonas la ĵetonon en la informpeto aŭ kaplinio, ne nur Basic-aŭtentigon.
* La ADB-reĝimo nur legas la kameran dosierujon; `adb_delete` forigas foton el la telefono nur post kiam la kopio en la
  komputilo havas la saman grandecon. Sinkronigitaj dosierujoj: simbolaj ligiloj ne estas sekvataj.

## Kompilado kaj testado

```
cargo build --release          # target/release/porumbel  (Rust 1.75+)
cargo test                     # unit, integration and adversarial tests (hostile input, races, fake phone)
node tools/check-panel.mjs     # panel script syntax and translation keys
python3 tools/check-qr.py      # QR encoder against an independent reader (pip install zxing-cpp pillow)
```

La integriĝaj testoj regas la veran servilon per TCP (WebDAV, dispecaj alŝutoj, ĵetonaj reguloj), ruligas la ADB-
transporton kontraŭ anstataŭa `adb`-skripto, la dosierujo-gvatanton kontraŭ provizora dosierujo, kaj la startigilon
kontraŭ anstataŭa `legatorocr-gui`.

## Honestaj limoj

* Ankoraŭ ne provita kun vera telefono: la protokola flanko estas testita per `curl` kaj krudaj ingoj (sockets), ADB per anstataŭa
  skripto. Sinkronigaj aplikaĵoj malsamas en la maniero paroli WebDAV; klientoj, kiuj alŝutas per provizora nomo kaj
  poste faras `MOVE`, estas subtenataj, `DELETE` ne (`LOCK` estas respondata per sendanĝera ĵetono).
* La ADB-reĝimo bezonas Android 6 aŭ pli novan (ĝi uzas `find` kaj `stat` en la telefono).
* La kodvojoj por Windows kaj macOS estas kontrolataj de la CI-laborfluo, ne en la maŝino de tiu ĉi aŭtoro.
* `porumbel qr` desegnas la kodon per blokaj signoj; en malhela terminalo ĝi aperas inversigita kaj kelkaj skaniloj rifuzas ĝin — uzu tiam la QR-bildon en la panelo.
* La panelo parolas la samajn ok lingvojn kiel LegatorOCR; la paŝo-post-paŝa agorda gvidilo ekzistas nur en la rumana kaj la angla.

## Licenco

MIT — vidu [LICENSE](LICENSE). © 2026 Alexio.


## Aŭtomata funkciado

→ [docs/AUTOMATION.en.md](docs/AUTOMATION.en.md)
