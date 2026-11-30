# PORUMBEL

<p align="center"><img src="docs/img/panel-en.png" alt="PORUMBEL ploča" width="320"></p>

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · **Hrvatski** · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

*Porumbel* na rumunjskom znači „golub” — golub pismonoša za vaše skenove.

Preuzima fotografije koje snimite aplikacijom **Open Camera** na telefonu, **automatski** ih sprema u mapu na
računalu, jednu podmapu po sesiji snimanja, i svaku dovršenu sesiju otvara u
**[LegatorOCR](https://github.com/chiuta/LegatorOCR)** (razdvajanje → ispravljanje nagiba → obrezivanje → PDF s OCR-om).

Jedan mali program, **bez vanjskih biblioteka (crates)**, za Windows / macOS / Linux. Bez trgovine (trade-free): bez računa, bez oblaka,
ništa ne napušta vašu mrežu.

```
 phone (Open Camera)                       computer
 ┌──────────────┐   ① Wi-Fi: WebDAV / upload page ─┐
 │ DCIM/Open…   │   ② USB or Wi-Fi: adb            ├─► PORUMBEL ─► inbox/2026-11-14_13-55-01/ ─► LegatorOCR
 └──────────────┘   ③ synced folder (Syncthing…)  ─┘            (one folder per session)
```

## Brzi početak

1. Jednom pokrenite `porumbel`. Stvorit će datoteku postavki (putanja se ispisuje) sa slučajnim pristupnim tokenom
   i pokrenuti lokalni poslužitelj. LegatorOCR se pronalazi automatski ako se `legatorocr-gui` nalazi pored
   PORUMBEL-a ili na `PATH`-u (inače postavite `launch =`).
2. Odaberite **jedan** način prijenosa fotografija (sva tri mogu raditi istodobno):

   | | Kako | Što treba na telefonu | Dobro za |
   |---|---|---|---|
   | ① **Wi-Fi** | `porumbel qr` → skenirajte kod → odaberite fotografije u pregledniku, **ili** neka aplikacija za sinkronizaciju šalje mapu kamere na WebDAV adresu | preglednik ili aplikacija za sinkronizaciju s podrškom za WebDAV (FolderSync, Round Sync, …) | bez kabela, bez postavljanja na računalu |
   | ② **ADB** | `porumbel --adb` — povlači nove fotografije izravno iz mape kamere, svakih nekoliko sekundi | uključeno USB otklanjanje pogrešaka, Android 6+ | najbrže, potpuno automatski, bez mreže |
   | ③ **Sinkronizirana mapa** | `porumbel --watch ~/Syncthing/OpenCamera` | bilo koja aplikacija koja sinkronizira mapu na računalo (Syncthing-Fork, …) | potpuno automatski, Wi-Fi |

   Korak po korak za svaki način, s postavkama aplikacije Open Camera: [docs/SETUP.md](docs/SETUP.md) (također na rumunjskom, francuskom, talijanskom, španjolskom, portugalskom, njemačkom, mađarskom).
   Nešto ne radi? `porumbel doctor` provjerava mapu, port, mrežu, LegatorOCR i (uz `--adb`) telefon.
3. Snimajte stranice. Kad stanete na 90 sekundi (postavka `session_gap`), sesija se zatvara i
   LegatorOCR se otvara s već učitanom tom mapom. Redoslijed stranica = redoslijed datoteka = redoslijed snimanja.

Upravljačka ploča (stanje, QR kôd, sesije, gumbi „otvori u LegatorOCR-u”, prijenos iz preglednika):
`http://localhost:8750/?t=YOUR_TOKEN` — adresa se ispisuje pri pokretanju.

**Linux inačice** (stranica izdanja): `linux-x86_64`, `linux-aarch64`, `linux-i686`, `linux-armv7`, `linux-riscv64` — sve su statički povezane, pa rade na starim distribucijama i ne trebaju posebnu verziju glibc-a. Također Windows i macOS (Apple silicon i Intel).

## Sesije i LegatorOCR

Fotografije snimljene u razmaku kraćem od `session_gap` sekundi idu u istu mapu, nazvanu prema vremenskoj oznaci
prve fotografije (Open Camera imenuje datoteke `IMG_20261114_135501.jpg`; ostala imena dobivaju UTC vrijeme).
Kad sesija završi, PORUMBEL pokreće `legatorocr-gui <session folder>`, koji učitava sve slike u njoj.
LegatorOCR nema sučelje za „dodavanje u prozor koji je već pokrenut”, pa se svaka sesija otvara u vlastitom prozoru; koristite
`open = manual` ako radije sami pritisnete gumb na ploči (ili pokrenete `porumbel open-last`).
Ako se LegatorOCR ne može pronaći, mapa se umjesto toga otvara u upravitelju datoteka.

Već primljene fotografije pamte se (ime + veličina): aplikaciji za sinkronizaciju koja ponovno pošalje istu sliku
odgovara se „ok” i ništa se ne udvostručuje. `porumbel forget` briše to pamćenje.

Pri prvom pokretanju ADB način i praćenje mape ostavljaju fotografije koje **već postoje** netaknutima
(`--adb-all` / `--watch-all` ih uvoze).

## Postavke

Obična datoteka oblika `key = value`; zastavice naredbenog retka istih naziva nadjačavaju je (`porumbel --help`).

| ključ | zadano | značenje |
|---|---|---|
| `inbox` | `~/PORUMBEL` | odredišna mapa |
| `token` | slučajan | lozinka za sve što poslužitelj radi |
| `serve`, `bind`, `port` | `true`, `0.0.0.0`, `8750` | poslužitelj u lokalnoj mreži (za samo lokalni pristup koristite `bind = 127.0.0.1`) |
| `max_upload_mb` | `300` | najveća prihvaćena fotografija |
| `adb`, `adb_path`, `adb_serial`, `phone_dir` | isključeno, `adb`, bilo koji, `/sdcard/DCIM/OpenCamera` | ADB prijenos |
| `adb_interval`, `adb_all`, `adb_delete` | `3`, isključeno, isključeno | sekunde između provjera; uvoz starih fotografija; uklanjanje s telefona nakon provjerene kopije |
| `watch` (ponovljiv), `watch_move`, `watch_all`, `watch_interval` | – | prijenos preko sinkronizirane mape |
| `session_gap` | `90` | sekunde mirovanja koje završavaju sesiju |
| `open`, `launch`, `launch_args` | `auto`, automatsko otkrivanje | kada/kako se pokreće LegatorOCR |
| `extensions` | `jpg, jpeg, png, tif, tiff, bmp` | prihvaćene vrste slika (one koje LegatorOCR čita) |
| `verify_content` | `true` | odbij datoteke čiji prvi bajtovi ne odgovaraju njihovoj ekstenziji |
| `adb_timeout` | `60` | sekunde nakon kojih se zaglavljena `adb` naredba prekida |

Datoteka postavki traži se pored programa (`porumbel.conf`, zgodno za prijenosnu kopiju), inače u
`~/.config/porumbel/` (Linux), `~/Library/Application Support/porumbel/` (macOS) ili `%APPDATA%\porumbel\` (Windows).

## Sigurnost

Cjelovit popis nalazi se u [SECURITY.md](SECURITY.md). Ukratko:

* Poslužitelj govori običan HTTP u vašoj lokalnoj mreži. Za sve je potreban token (parametar upita `t`, zaglavlje
  `X-Porumbel-Token` ili lozinka HTTP Basic). Token i fotografije putuju nešifrirano — koristite Wi-Fi kojem
  vjerujete, ADB način ili `bind = 127.0.0.1`. **Ne** izlažite port internetu.
* Pohranjuju se samo prave slike (ekstenzija i prvi bajtovi moraju se podudarati), pod običnim imenima datoteka, s ograničenjem veličine,
  zapisane u privremenu datoteku i premještene na mjesto tek kad su potpune.
* Gumbi na ploči koji nešto mijenjaju trebaju token u upitu ili zaglavlju, a ne samo Basic autentifikaciju.
* ADB način samo čita mapu kamere; `adb_delete` uklanja fotografiju s telefona tek kad kopija na
  računalu ima istu veličinu. Sinkronizirane mape: simboličke veze se ne prate.

## Izgradnja i testiranje

```
cargo build --release          # target/release/porumbel  (Rust 1.75+)
cargo test                     # unit, integration and adversarial tests (hostile input, races, fake phone)
node tools/check-panel.mjs     # panel script syntax and translation keys
python3 tools/check-qr.py      # QR encoder against an independent reader (pip install zxing-cpp pillow)
```

Integracijski testovi upravljaju stvarnim poslužiteljem preko TCP-a (WebDAV, prijenosi u dijelovima, pravila tokena), pokreću ADB
prijenos protiv zamjenske `adb` skripte, praćenje mape protiv privremene mape, a pokretač
protiv zamjenskog `legatorocr-gui`.

## Iskrena ograničenja

* Još nije isprobano sa stvarnim telefonom: strana protokola testirana je pomoću `curl`-a i sirovih utičnica (sockets), ADB zamjenskom
  skriptom. Aplikacije za sinkronizaciju razlikuju se u načinu govorenja WebDAV-a; podržani su klijenti koji šalju preko privremenog imena i
  zatim `MOVE`, `DELETE` nije podržan (na `LOCK` se odgovara bezopasnim tokenom).
* ADB način treba Android 6 ili noviji (koristi `find` i `stat` na telefonu).
* Putanje koda za Windows i macOS provjerava CI radni tijek, a ne računalo ovog autora.
* `porumbel qr` crta kôd blok-znakovima; na tamnom terminalu izgleda invertirano i neki ga skeneri odbijaju — tada koristite QR sliku na ploči.
* Ploča govori istih osam jezika kao LegatorOCR; vodič za postavljanje korak po korak postoji samo na rumunjskom i engleskom.

## Licenca

MIT — vidi [LICENSE](LICENSE). © 2026 Alexio.


## Automatski rad

→ [docs/AUTOMATION.en.md](docs/AUTOMATION.en.md)
