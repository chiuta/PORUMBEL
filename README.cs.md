# PORUMBEL

<p align="center"><img src="docs/img/panel-en.png" alt="Panel PORUMBEL" width="320"></p>

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · **Čeština** · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

*Porumbel* je rumunsky „holub“ — poštovní holub pro vaše skeny.

Přebírá fotografie, které pořídíte aplikací **Open Camera** v telefonu, **automaticky** je ukládá do složky v
počítači, jedna podsložka na každou fotografickou relaci, a každou dokončenou relaci otevře v
**[LegatorOCR](https://github.com/chiuta/LegatorOCR)** (rozdělení → vyrovnání náklonu → oříznutí → PDF s OCR).

Jediný malý program, **žádné cizí crates**, pro Windows / macOS / Linux. Trade-free: bez účtu, bez cloudu,
nic neopouští vaši síť.

```
 phone (Open Camera)                       computer
 ┌──────────────┐   ① Wi-Fi: WebDAV / upload page ─┐
 │ DCIM/Open…   │   ② USB or Wi-Fi: adb            ├─► PORUMBEL ─► inbox/2026-11-14_13-55-01/ ─► LegatorOCR
 └──────────────┘   ③ synced folder (Syncthing…)  ─┘            (one folder per session)
```

## Rychlý start

1. Spusťte jednou `porumbel`. Vytvoří svůj soubor nastavení (cesta se vypíše) s náhodným přístupovým tokenem
   a spustí místní server. LegatorOCR se najde automaticky, pokud je `legatorocr-gui` vedle
   PORUMBELu nebo v `PATH` (jinak nastavte `launch =`).
2. Zvolte **jeden** způsob přenosu fotografií (všechny tři mohou běžet současně):

   | | Jak | Co je potřeba v telefonu | Vhodné pro |
   |---|---|---|---|
   | ① **Wi-Fi** | `porumbel qr` → naskenujte kód → vyberte fotografie v prohlížeči, **nebo** nechte synchronizační aplikaci posílat složku fotoaparátu na adresu WebDAV | prohlížeč nebo synchronizační aplikace s podporou WebDAV (FolderSync, Round Sync, …) | bez kabelu, bez nastavování v počítači |
   | ② **ADB** | `porumbel --adb` — stahuje nové fotografie přímo ze složky fotoaparátu, každých pár sekund | zapnuté ladění USB, Android 6+ | nejrychlejší, plně automatické, bez sítě |
   | ③ **Synchronizovaná složka** | `porumbel --watch ~/Syncthing/OpenCamera` | jakákoli aplikace, která synchronizuje složku do počítače (Syncthing-Fork, …) | plně automatické, Wi-Fi |

   Podrobný postup pro každý způsob, včetně nastavení Open Camera: [docs/SETUP.md](docs/SETUP.md) (také v rumunštině, francouzštině, italštině, španělštině, portugalštině, němčině a maďarštině).
   Něco nefunguje? `porumbel doctor` zkontroluje složku, port, síť, LegatorOCR a (s `--adb`) telefon.
3. Fotografujte stránky. Když přestanete na 90 sekund (nastavení `session_gap`), relace se uzavře a
   LegatorOCR se otevře s již načtenou touto složkou. Pořadí stránek = pořadí souborů = pořadí focení.

Ovládací panel (stav, QR kód, relace, tlačítka „otevřít v LegatorOCR“, nahrávání z prohlížeče):
`http://localhost:8750/?t=YOUR_TOKEN` — adresa se vypíše při spuštění.

**Sestavení pro Linux** (stránka vydání): `linux-x86_64`, `linux-aarch64`, `linux-i686`, `linux-armv7`, `linux-riscv64` — všechna staticky sestavená, takže běží na starých distribucích a nevyžadují žádnou konkrétní verzi glibc. Také Windows a macOS (Apple silicon i Intel).

## Relace a LegatorOCR

Fotografie pořízené s odstupem kratším než `session_gap` sekund jdou do stejné složky, pojmenované podle časového razítka
první fotografie (Open Camera pojmenovává soubory `IMG_20261114_135501.jpg`; ostatní názvy dostanou čas UTC).
Když relace skončí, PORUMBEL spustí `legatorocr-gui <session folder>`, který načte všechny obrázky v ní.
LegatorOCR nemá rozhraní pro „přidání do běžícího okna“, takže se každá relace otevře ve vlastním okně; použijte
`open = manual`, pokud raději stisknete tlačítko v panelu (nebo spustíte `porumbel open-last`).
Pokud LegatorOCR nelze najít, otevře se místo toho složka ve správci souborů.

Již přijaté fotografie se pamatují (název + velikost): synchronizační aplikaci, která nahraje tentýž snímek znovu,
se odpoví „ok“ a nic se nezduplikuje. `porumbel forget` tuto paměť vymaže.

Při prvním spuštění režim ADB a sledování složky nechají fotografie, které **už tam jsou**, na pokoji
(`--adb-all` / `--watch-all` je naimportují).

## Nastavení

Prostý soubor `key = value`; přepínače příkazové řádky stejných názvů ho přebíjejí (`porumbel --help`).

| klíč | výchozí | význam |
|---|---|---|
| `inbox` | `~/PORUMBEL` | cílová složka |
| `token` | náhodný | heslo pro vše, co server dělá |
| `serve`, `bind`, `port` | `true`, `0.0.0.0`, `8750` | server v místní síti (pro pouze místní použití dejte `bind = 127.0.0.1`) |
| `max_upload_mb` | `300` | největší přijímaná fotografie |
| `adb`, `adb_path`, `adb_serial`, `phone_dir` | vypnuto, `adb`, jakýkoli, `/sdcard/DCIM/OpenCamera` | přenos přes ADB |
| `adb_interval`, `adb_all`, `adb_delete` | `3`, vypnuto, vypnuto | sekundy mezi dotazy; import starých fotografií; odstranění z telefonu po ověřené kopii |
| `watch` (opakovatelné), `watch_move`, `watch_all`, `watch_interval` | – | přenos přes synchronizovanou složku |
| `session_gap` | `90` | sekundy nečinnosti, které ukončí relaci |
| `open`, `launch`, `launch_args` | `auto`, automatická detekce | kdy/jak se spouští LegatorOCR |
| `extensions` | `jpg, jpeg, png, tif, tiff, bmp` | přijímané typy obrázků (ty, které LegatorOCR čte) |
| `verify_content` | `true` | odmítnout soubory, jejichž první bajty neodpovídají příponě |
| `adb_timeout` | `60` | sekundy, po kterých se zaseknutý příkaz `adb` ukončí |

Soubor nastavení se hledá vedle programu (`porumbel.conf`, praktické pro přenosnou kopii), jinak v
`~/.config/porumbel/` (Linux), `~/Library/Application Support/porumbel/` (macOS) nebo `%APPDATA%\porumbel\` (Windows).

## Zabezpečení

Úplný seznam najdete v [SECURITY.md](SECURITY.md). Stručně:

* Server mluví prostým HTTP ve vaší místní síti. Vše vyžaduje token (parametr dotazu `t`, hlavičku
  `X-Porumbel-Token` nebo heslo HTTP Basic). Token i fotografie putují nešifrovaně — používejte Wi-Fi, které
  důvěřujete, režim ADB nebo `bind = 127.0.0.1`. **Nevystavujte** port do internetu.
* Ukládají se jen skutečné obrázky (přípona a první bajty se musí shodovat), pod prostými názvy souborů, s omezenou velikostí,
  zapsané do dočasného souboru a přesunuté na místo teprve po dokončení.
* Tlačítka v panelu, která něco mění, vyžadují token v dotazu nebo hlavičce, nikoli jen autentizaci Basic.
* Režim ADB pouze čte složku fotoaparátu; `adb_delete` odstraní fotografii z telefonu teprve poté, co kopie v
  počítači má stejnou velikost. Synchronizované složky: symbolické odkazy se nesledují.

## Sestavení a testování

```
cargo build --release          # target/release/porumbel  (Rust 1.75+)
cargo test                     # unit, integration and adversarial tests (hostile input, races, fake phone)
node tools/check-panel.mjs     # panel script syntax and translation keys
python3 tools/check-qr.py      # QR encoder against an independent reader (pip install zxing-cpp pillow)
```

Integrační testy ovládají skutečný server přes TCP (WebDAV, dělené nahrávání, pravidla tokenu), spouštějí přenos ADB
proti zástupnému skriptu `adb`, sledování složky proti dočasné složce a spouštěč
proti zástupnému `legatorocr-gui`.

## Upřímná omezení

* Zatím nevyzkoušeno se skutečným telefonem: stránka protokolu je testována pomocí `curl` a surových soketů, ADB zástupným
  skriptem. Synchronizační aplikace se liší tím, jak mluví WebDAV; klienti, kteří nahrávají pod dočasným názvem a
  pak provedou `MOVE`, jsou podporováni, `DELETE` ne (na `LOCK` se odpovídá neškodným tokenem).
* Režim ADB vyžaduje Android 6 nebo novější (používá `find` a `stat` v telefonu).
* Cesty kódu pro Windows a macOS ověřuje pracovní postup CI, nikoli počítač tohoto autora.
* `porumbel qr` kreslí kód znaky bloků; na tmavém terminálu se zobrazí inverzně a některé čtečky ho odmítnou — pak použijte QR obrázek v panelu.
* Panel mluví stejnými osmi jazyky jako LegatorOCR; podrobný průvodce nastavením existuje jen v rumunštině a angličtině.

## Licence

MIT — viz [LICENSE](LICENSE). © 2026 Alexio.


## Automatický provoz

→ [docs/AUTOMATION.en.md](docs/AUTOMATION.en.md)
