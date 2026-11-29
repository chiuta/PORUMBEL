# PORUMBEL

<p align="center"><img src="docs/img/panel-en.png" alt="Panel PORUMBEL" width="320"></p>

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · **Slovenčina** · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

*Porumbel* je po rumunsky „holub" — poštový holub pre vaše skeny.

Preberá fotografie, ktoré nasnímate aplikáciou **Open Camera** na telefóne, **automaticky** ich ukladá do priečinka na
počítači, jeden podpriečinok na každú snímaciu reláciu, a každú dokončenú reláciu otvorí v
**[LegatorOCR](https://github.com/chiuta/LegatorOCR)** (rozdelenie → narovnanie → orezanie → PDF s OCR).

Jediný malý program, **bez knižníc tretích strán (crates)**, Windows / macOS / Linux. Trade-free (bez obchodovania): bez účtu, bez cloudu,
nič neopúšťa vašu sieť.

```
 phone (Open Camera)                       computer
 ┌──────────────┐   ① Wi-Fi: WebDAV / upload page ─┐
 │ DCIM/Open…   │   ② USB or Wi-Fi: adb            ├─► PORUMBEL ─► inbox/2026-11-14_13-55-01/ ─► LegatorOCR
 └──────────────┘   ③ synced folder (Syncthing…)  ─┘            (one folder per session)
```

## Rýchly štart

1. Spustite `porumbel` raz. Vytvorí súbor s nastaveniami (cesta sa vypíše) s náhodným prístupovým tokenom
   a spustí lokálny server. LegatorOCR sa nájde automaticky, ak `legatorocr-gui` leží vedľa
   PORUMBEL alebo v `PATH` (inak nastavte `launch =`).
2. Vyberte **jeden** spôsob prenosu fotografií (všetky tri môžu bežať spolu):

   | | Ako | Čo treba na telefóne | Vhodné pre |
   |---|---|---|---|
   | ① **Wi-Fi** | `porumbel qr` → naskenujte kód → vyberte fotografie v prehliadači, **alebo** nechajte synchronizačnú aplikáciu posielať priečinok fotoaparátu na adresu WebDAV | prehliadač alebo synchronizačná aplikácia s podporou WebDAV (FolderSync, Round Sync, …) | bez kábla, bez nastavovania na počítači |
   | ② **ADB** | `porumbel --adb` — preberá nové fotografie priamo z priečinka fotoaparátu, každých pár sekúnd | zapnuté ladenie cez USB, Android 6+ | najrýchlejšie, plne automaticky, bez siete |
   | ③ **Synchronizovaný priečinok** | `porumbel --watch ~/Syncthing/OpenCamera` | ľubovoľná aplikácia, ktorá synchronizuje priečinok do počítača (Syncthing-Fork, …) | plne automaticky, Wi-Fi |

   Postup krok za krokom pre každý spôsob s nastaveniami Open Camera: [docs/SETUP.md](docs/SETUP.md) (aj v jazykoch Română, Français, Italiano, Español, Português, Deutsch, Magyar).
   Niečo nefunguje? `porumbel doctor` skontroluje priečinok, port, sieť, LegatorOCR a (s `--adb`) telefón.
3. Fotografujte svoje stránky. Keď sa zastavíte na 90 sekúnd (nastavenie `session_gap`), relácia sa uzavrie
   a LegatorOCR sa otvorí s už načítaným priečinkom. Poradie strán = poradie súborov = poradie snímania.

Ovládací panel (stav, QR kód, relácie, tlačidlá „otvoriť v LegatorOCR", nahrávanie z prehliadača):
`http://localhost:8750/?t=YOUR_TOKEN` — adresa sa vypíše pri štarte.

**Zostavenia pre Linux** (stránka vydaní): `linux-x86_64`, `linux-aarch64`, `linux-i686`, `linux-armv7`, `linux-riscv64` — všetky sú staticky prepojené, takže bežia na starých distribúciách a nevyžadujú konkrétnu verziu glibc. Ďalej Windows a macOS (Apple silicon aj Intel).

## Relácie a LegatorOCR

Fotografie nasnímané s odstupom menším než `session_gap` sekúnd idú do toho istého priečinka, pomenovaného podľa časovej pečiatky
prvej fotografie (Open Camera pomenúva súbory `IMG_20261114_135501.jpg`; ostatné názvy dostanú čas UTC).
Keď sa relácia skončí, PORUMBEL spustí `legatorocr-gui <priečinok relácie>`, ktorý načíta všetky obrázky v ňom.
LegatorOCR nemá rozhranie „pridať do bežiaceho okna", preto sa každá relácia otvorí vo vlastnom okne; použite
`open = manual`, ak radšej stlačíte tlačidlo v paneli (alebo spustíte `porumbel open-last`).
Ak sa LegatorOCR nenájde, priečinok sa namiesto toho otvorí v správcovi súborov.

Už prijaté fotografie sa pamätajú (názov + veľkosť): synchronizačnej aplikácii, ktorá nahrá ten istý obrázok znova,
sa odpovie „ok" a nič sa nezduplikuje. `porumbel forget` túto pamäť vymaže.

Pri prvom spustení režim ADB a sledovanie priečinka nechávajú fotografie, ktoré tam **už sú**, na pokoji
(`--adb-all` / `--watch-all` ich importujú).

## Nastavenia

Obyčajný súbor `kľúč = hodnota`; rovnomenné príznaky príkazového riadka ho prepíšu (`porumbel --help`).

| kľúč | predvolené | význam |
|---|---|---|
| `inbox` | `~/PORUMBEL` | cieľový priečinok |
| `token` | náhodný | heslo pre všetko, čo server robí |
| `serve`, `bind`, `port` | `true`, `0.0.0.0`, `8750` | server v lokálnej sieti (pre iba lokálny prístup použite `bind = 127.0.0.1`) |
| `max_upload_mb` | `300` | najväčšia prijatá fotografia |
| `adb`, `adb_path`, `adb_serial`, `phone_dir` | vyp., `adb`, ľubovoľný, `/sdcard/DCIM/OpenCamera` | prenos cez ADB |
| `adb_interval`, `adb_all`, `adb_delete` | `3`, vyp., vyp. | sekundy medzi kontrolami; import starých fotografií; odstránenie z telefónu po overenej kópii |
| `watch` (opakovateľný), `watch_move`, `watch_all`, `watch_interval` | – | prenos cez synchronizovaný priečinok |
| `session_gap` | `90` | sekundy nečinnosti, ktoré ukončia reláciu |
| `open`, `launch`, `launch_args` | `auto`, automatická detekcia | kedy/ako sa spustí LegatorOCR |
| `extensions` | `jpg, jpeg, png, tif, tiff, bmp` | prijímané typy obrázkov (tie, ktoré LegatorOCR číta) |
| `verify_content` | `true` | odmietnuť súbory, ktorých prvé bajty nezodpovedajú prípone |
| `adb_timeout` | `60` | sekundy, po ktorých sa zaseknutý príkaz `adb` ukončí |

Súbor s nastaveniami sa hľadá vedľa programu (`porumbel.conf`, praktické pre prenosnú kópiu), inak v
`~/.config/porumbel/` (Linux), `~/Library/Application Support/porumbel/` (macOS) alebo `%APPDATA%\porumbel\` (Windows).

## Bezpečnosť

Úplný zoznam nájdete v [SECURITY.md](SECURITY.md). V skratke:

* Server hovorí nešifrovaným HTTP vo vašej lokálnej sieti. Všetko vyžaduje token (parameter dopytu `t`, hlavička
  `X-Porumbel-Token` alebo heslo HTTP Basic). Token a fotografie putujú nešifrované — používajte Wi-Fi, ktorej
  dôverujete, režim ADB alebo `bind = 127.0.0.1`. Port **nevystavujte** do internetu.
* Ukladajú sa iba skutočné obrázky (prípona a prvé bajty sa musia zhodovať), pod jednoduchými názvami súborov, s obmedzenou veľkosťou,
  zapisujú sa do dočasného súboru a na miesto sa presunú až po dokončení.
* Tlačidlá v paneli, ktoré niečo menia, vyžadujú token v dopyte alebo hlavičke, nielen autentifikáciu Basic.
* Režim ADB iba číta priečinok fotoaparátu; `adb_delete` odstráni fotografiu z telefónu až potom, čo kópia na
  počítači má rovnakú veľkosť. Synchronizované priečinky: symbolické odkazy sa nenasledujú.

## Zostavenie a testovanie

```
cargo build --release          # target/release/porumbel  (Rust 1.75+)
cargo test                     # unit, integration and adversarial tests (hostile input, races, fake phone)
node tools/check-panel.mjs     # panel script syntax and translation keys
python3 tools/check-qr.py      # QR encoder against an independent reader (pip install zxing-cpp pillow)
```

Integračné testy ovládajú skutočný server cez TCP (WebDAV, nahrávanie po častiach, pravidlá tokenu), spúšťajú prenos cez ADB
proti náhradnému skriptu `adb`, sledovanie priečinka proti dočasnému priečinku a spúšťač
proti náhradnému `legatorocr-gui`.

## Úprimné obmedzenia

* Zatiaľ nevyskúšané so skutočným telefónom: protokolová stránka je otestovaná pomocou `curl` a surových soketov, ADB pomocou
  náhradného skriptu. Synchronizačné aplikácie sa v tom, ako hovoria WebDAV, líšia; klienty, ktoré nahrávajú pod dočasným názvom a potom
  urobia `MOVE`, sú podporované, `DELETE` nie (na `LOCK` sa odpovedá neškodným tokenom).
* Režim ADB vyžaduje Android 6 alebo novší (používa `find` a `stat` na telefóne).
* Cesty kódu pre Windows a macOS kontroluje pracovný postup CI, nie počítač tohto autora.
* `porumbel qr` kreslí kód blokovými znakmi; na tmavom termináli sa zobrazí invertovaný a niektoré skenery ho odmietnu — vtedy použite obrázok QR v paneli.
* Panel hovorí rovnakými ôsmimi jazykmi ako LegatorOCR; podrobný návod na nastavenie existuje iba v rumunčine a angličtine.

## Licencia

MIT — pozri [LICENSE](LICENSE). © 2026 Alexio.


## Automatická prevádzka

→ [docs/AUTOMATION.en.md](docs/AUTOMATION.en.md)
