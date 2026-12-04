# PORUMBEL

<p align="center"><img src="docs/img/panel-en.png" alt="Panelo PORUMBEL" width="320"></p>

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · **Romani čhib** · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

*Porumbel* si rumunikane „porumbo" (golumbo) — jek golumbo-posta le skenurenge.

Lel le fotografiji save keres le **Open Camera** pe telefono, thol len **korkoro** ando jek fascikli pe
kompjutero, jek tel-fascikli vash sa sesiuno fotografimaske, hem putrel sa gata sesiuno ando
**[LegatorOCR](https://github.com/chiuta/LegatorOCR)** (xuteripe → ispravkeripe → tachipe → PDF le OCR-esa).

Jek cino programo, **bi trito krateski**, Windows / macOS / Linux. Trade-free (bi bikinipe): bi akaunto, bi oblako,
khanchi na iklel avri andar i tiri rjeca.

```
 phone (Open Camera)                       computer
 ┌──────────────┐   ① Wi-Fi: WebDAV / upload page ─┐
 │ DCIM/Open…   │   ② USB or Wi-Fi: adb            ├─► PORUMBEL ─► inbox/2026-11-14_13-55-01/ ─► LegatorOCR
 └──────────────┘   ③ synced folder (Syncthing…)  ─┘            (one folder per session)
```

## Zuralo ladipe

1. Ladin `porumbel` jek data. Kerel peskiro fisio le ladipenge (o drom si ramome) le jek tokeno
   le ghelimaske kerdo sar kamel, hem putrel o lokalno servero. LegatorOCR arakhel pes korkoro te `legatorocr-gui` si paš o
   PORUMBEL vaj ando `PATH` (naj te thos `launch =`).
2. Alosar **jek** drom te mukhes le fotografiji (sa o trin šaj kererpe jekhetane):

   | | Sar | So trebul pe telefono | Lašo vash |
   |---|---|---|---|
   | ① **Wi-Fi** | `porumbel qr` → skenisar o kodo → alosar le fotografiji ando brauzero, **vaj** mukh jek aplikacia sinkronizarimaski te bičhavel o fascikli le kamerako pe adresa WebDAV | jek brauzero, vaj jek aplikacia sinkronizarimaski save džanel WebDAV (FolderSync, Round Sync, …) | bi kabluri, bi kerdipe pe kompjutero |
   | ② **ADB** | `porumbel --adb` — lel le neve fotografiji direkto andar o fascikli le kamerako, vaš sa nesave sekundi | USB debugging phandlo, Android 6+ | o maj zuralo, sa korkoro, bi rjeca |
   | ③ **Sinkronizarimasko fascikli** | `porumbel --watch ~/Syncthing/OpenCamera` | vaikoni aplikacia save sinkronizarel jek fascikli pe kompjutero (Syncthing-Fork, …) | sa korkoro, Wi-Fi |

   Jek pas jek vash sako drom, le kerdipenca le Open Camera: [docs/SETUP.md](docs/SETUP.md) (hem ando Română, Français, Italiano, Español, Português, Deutsch, Magyar).
   Vareso na kerel buti? `porumbel doctor` dikhel o fascikli, o port, i rjeca, o LegatorOCR hem (le `--adb`) o telefono.
3. Fotografin ti pagina. Kana ačhes 90 sekundi (o kerdipe `session_gap`), o sesiuno phandlol
   hem o LegatorOCR putrel le fascikliesa dija ladime. Rjadipe le paginengo = rjadipe le fajlengo = rjadipe le fotografimasko.

Panelo le rodimaske (stari, QR kodo, sesiuni, butonuri „putr ando LegatorOCR", ladipe andar brauzero):
`http://localhost:8750/?t=YOUR_TOKEN` — i adresa si ramome kana ladil.

**Linux ladimata** (rig le ladimatengi): `linux-x86_64`, `linux-aarch64`, `linux-i686`, `linux-armv7`, `linux-riscv64` — sa statik phandle, vaš oleske kerenpe buti pe purane distribucii hem na trebun varesavi glibc. Hem Windows hem macOS (Apple silicon hem Intel).

## Sesiuni hem LegatorOCR

Le fotografiji save si keride maškar ma sar `session_gap` sekundi džan ando jek fascikli, kerdo anav le časosa le
properune fotografijako (Open Camera dela anav le fajlurenge `IMG_20261114_135501.jpg`; le avre anava lan o UTC časo).
Kana agorisarel o sesiuno, PORUMBEL ladil `legatorocr-gui <fascikli le sesiunesko>`, save ladil sa le fotografiji andar leste.
LegatorOCR naj les interfejso „thov ando putrdo prozoro", vaš oleske sako sesiuno putrel ando peskiro prozoro; ker
`open = manual` te kames maj lačhe te našles o buton ando panelo (vaj te ladis `porumbel open-last`).
Te na arakhelpe o LegatorOCR, o fascikli putrel ando menadžero le fajlengo.

Le fotografiji save si primime dija džanenpe (anav + baripe): jek aplikacia sinkronizarimaski save bičhavel palpale i ista fotografija
lel pale „ok" hem khanchi na dubliril. `porumbel forget` čhindil kodoja džanipe.

Ando angluno ladipe, o ADB hem o dikhipe le fascikliskoro mukhen e fotografiji save si **dija odothe** ekhe
(`--adb-all` / `--watch-all` len import).

## Kerdipe

Jek fisio sade `ključo = valja`; le bučharimata andar i komanda save si le istene anava khelen maj but (`porumbel --help`).

| ključo | pe mukhipe | so phenel |
|---|---|---|
| `inbox` | `~/PORUMBEL` | fascikli kaj džan |
| `token` | sar kamel | parola vash sa so kerel o servero |
| `serve`, `bind`, `port` | `true`, `0.0.0.0`, `8750` | servero LAN (ker `bind = 127.0.0.1` vash numa lokalno) |
| `max_upload_mb` | `300` | o maj bari fotografija save lel |
| `adb`, `adb_path`, `adb_serial`, `phone_dir` | phandlo, `adb`, vaikon, `/sdcard/DCIM/OpenCamera` | transporto ADB |
| `adb_interval`, `adb_all`, `adb_delete` | `3`, phandlo, phandlo | sekundi maškar dikhipe; import le purane fotografijengo; thov avri andar o telefono palo dikhlo kopirimos |
| `watch` (te kerel but data), `watch_move`, `watch_all`, `watch_interval` | – | transporto le sinkronizarime fascikliesko |
| `session_gap` | `90` | sekundi bi buti save agorisaren o sesiuno |
| `open`, `launch`, `launch_args` | `auto`, korkoro arakhipe | kana/sar ladil o LegatorOCR |
| `extensions` | `jpg, jpeg, png, tif, tiff, bmp` | sorte le fotografijengi save si primime (save genel o LegatorOCR) |
| `verify_content` | `true` | na le fajluria save le properune bajti na si sar o lungipe |
| `adb_timeout` | `60` | sekundi angla te ucidol jek komanda `adb` save ačili |

O fisio le kerdipengo rodelpe paš o programo (`porumbel.conf`, lačho vash jek portabilno kopiji), aver ando
`~/.config/porumbel/` (Linux), `~/Library/Application Support/porumbel/` (macOS) vaj `%APPDATA%\porumbel\` (Windows).

## Surakhipe

Dik [SECURITY.md](SECURITY.md) vash i sari lista. Pe sikavipe:

* O servero vorbil sade HTTP pe i tiri lokalno rjeca. Sa trebul o tokeno (rodipe `t`, headeri
  `X-Porumbel-Token`, vaj i parola le HTTP Basic). O tokeno hem le fotografiji džan bi šifrimos — hasnisar jek Wi-Fi ande save
  patias, o ADB, vaj `bind = 127.0.0.1`. **Na** putr o port ando internet.
* Rakhenpe numa čače fotografiji (o lungipe hem le properune bajti si te kerenpe jekh), le sade anava le fajlengere, le limita baripeskiri,
  ramonpe ando vremenutno fajli hem mukhenpe ando than numa kana si sa kerdo.
* Le butonuri andar o panelo save paruvkeren vareso trebun o tokeno ando rodipe vaj ando header, na numa Basic auth.
* O ADB dikhel numa o fascikli le kamerako; `adb_delete` thovel avri e fotografija andar o telefono numa palo so
  i kopija pe kompjutero si o iste baripe. Sinkronizarime fascikli: le simbolikune ligaturi na džan palal.

## Kerdipe hem proba

```
cargo build --release          # target/release/porumbel  (Rust 1.75+)
cargo test                     # unit, integration and adversarial tests (hostile input, races, fake phone)
node tools/check-panel.mjs     # panel script syntax and translation keys
python3 tools/check-qr.py      # QR encoder against an independent reader (pip install zxing-cpp pillow)
```

Le probi integraciaskere vodin o čačo servero pe TCP (WebDAV, ladipe pe kotora, le rjeca le tokenoskere), vodin o transporto ADB
le jek falšo skripto `adb`, o dikhipe le fascikliskoro pe jek vremenutno fascikli, hem o ladipe
le jek falšo `legatorocr-gui`.

## Čače limiti

* Na probime ma pe čačo telefono: i rig le protokoloskiri si probime le `curl` hem le sirovo socketsa, o ADB le
  jek falšo skripto. Le aplikacii sinkronizarimaske vorbin WebDAV pe aver sikavipe; le klienturi save ladin le vremenutno anavesa hem
  paš `MOVE` si sprijinime, `DELETE` na (`LOCK` primel jek lačho tokeno save na kerel bišukar).
* O ADB trebul Android 6 vaj maj neve (hasnil `find` hem `stat` pe telefono).
* Le drumurja le kodoskere vash Windows hem macOS si dikhle le CI workflow, na pe kompjutero le autoreskoro.
* `porumbel qr` kerel o kodo le blokurenca; pe jek kalo terminalo dikhelpe paruvdo hem varesave skenuria na lel les — ke ladin o QR imaž andar o panelo.
* O panelo vorbil le iste oxto čhiba sar o LegatorOCR; o ghid pas-pas vash o kerdipe si numa ando Română hem English.

## Licenca

MIT — dik [LICENSE](LICENSE). © 2026 Alexio.


## Korkoro buti

→ [docs/AUTOMATION.en.md](docs/AUTOMATION.en.md)
