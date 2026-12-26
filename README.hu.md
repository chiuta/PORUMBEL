# PORUMBEL

<p align="center"><img src="docs/img/panel-hu.png" alt="PORUMBEL panel" width="320"></p>

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · **Magyar**

*Postagalamb a szkenneléseihez.*

Automatikusan átviszi a telefonon az **Open Camera** alkalmazással készült fotókat a számítógép egy mappájába, fényképezési munkamenetenként egy almappába, és minden lezárt munkamenetet megnyit a **[LegatorOCR](https://github.com/chiuta/LegatorOCR)**-ben. Egyetlen kis program, **külső könyvtárak nélkül**, Windowsra / macOS-re / Linuxra. Nincs fiók, nincs felhő. Hogy van-e újabb verzió, azt a `porumbel check-update` mondja meg: csak ilyenkor lép ki a PORUMBEL az internetre (`api.github.com`, amely látja az IP-címét), és semmit sem tölt le.

> **Figyelem: titkosítatlan HTTP.** A Wi-Fi mód a tokent és a fotókat titkosítatlanul küldi a helyi hálózaton. Csak megbízható hálózaton használja, soha nyilvános Wi-Fi-n; egyébként ADB mód, szinkronizált mappa vagy `bind = 127.0.0.1`.

## Gyors kezdés

1. Futtassa egyszer a `porumbel` programot: létrehozza a beállításfájlt (az útvonalat kiírja) egy véletlenszerű tokennel, és elindítja a helyi szervert. A LegatorOCR-t automatikusan megtalálja, ha a `legatorocr-gui` a PORUMBEL mellett vagy a `PATH`-ban van (különben `launch =`).
2. Válasszon átviteli módot (mindhárom futhat egyszerre):
   * **Wi‑Fi**: `porumbel qr`, olvassa be a kódot, válassza ki a fotókat a böngészőben — vagy egy szinkronizáló alkalmazás elküldi a fényképezőgép mappáját a WebDAV-címre.
   * **ADB**: a `porumbel --adb` közvetlenül a kameramappából veszi az új fotókat (USB-hibakeresés bekapcsolva, Android 6+).
   * **Szinkronizált mappa**: `porumbel --watch ~/Syncthing/OpenCamera` (Syncthing stb.).
3. Fényképezze le az oldalakat. 90 másodperc szünet után (`session_gap`) a munkamenet lezárul, és a LegatorOCR megnyílik a már betöltött mappával.

## Biztonság

A szerver egyszerű HTTP-n beszél a helyi hálózaton; minden a tokent kéri. Használjon megbízható Wi‑Fit, ADB módot vagy `bind = 127.0.0.1` beállítást, és soha ne tegye ki a portot az internetnek. Csak az engedélyezett kiterjesztésű képek maradnak meg, egyszerű fájlnévvel.

Teljes beállítások, korlátok és lépésenkénti útmutatók: [README.md](README.md) és [docs/SETUP.hu.md](docs/SETUP.hu.md) · [EN](docs/SETUP.md) · [RO](docs/SETUP.ro.md).

<!-- fff:quality:start -->
## Minőség és biztonság

- **Sebezhetőségek jelentése:** lásd a `SECURITY.md` fájlt.
- **Függőségfrissítések:** a Dependabot be van kapcsolva (`.github/dependabot.yml`).

A legutóbbi ellenőrzések (formázás, linting, tesztek, függőségi audit) részletei a fő README-ben találhatók.
<!-- fff:quality:end -->

## Licenc

Apache-2.0 — [LICENSE](LICENSE). © 2026 Alexio.


## Automatikus működés

→ [docs/AUTOMATION.hu.md](docs/AUTOMATION.hu.md)
