# PORUMBEL

<p align="center"><img src="docs/img/panel-ro.png" alt="PORUMBEL panel" width="320"></p>

[English](README.md) · **Română** · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md)

Un porumbel-curier pentru scanările tale: duce pozele făcute cu **Open Camera** de pe telefon în
folderul de pe calculator, **automat**, câte un subfolder pentru fiecare sesiune de fotografiere, și
deschide fiecare sesiune încheiată în **[LegatorOCR](https://github.com/chiuta/LegatorOCR)**
(împărțire → îndreptare → tăiere → PDF cu OCR).

Un singur program mic, **fără biblioteci externe**, pentru Windows / macOS / Linux. Fără cont, fără cloud,
nimic nu iese din rețeaua ta — în afară de cazul în care scrii `porumbel check-update`, care întreabă
`api.github.com` dacă există o versiune mai nouă (GitHub vede atunci adresa ta IP) și nu descarcă nimic.

```
 telefon (Open Camera)                      calculator
 ┌──────────────┐   ① Wi-Fi: WebDAV / pagină de încărcare ─┐
 │ DCIM/Open…   │   ② USB sau Wi-Fi: adb                   ├─► PORUMBEL ─► inbox/2026-11-14_13-55-01/ ─► LegatorOCR
 └──────────────┘   ③ folder sincronizat (Syncthing…)     ─┘            (un folder pe sesiune)
```

> **Atenție: HTTP necriptat.** Modul Wi-Fi trimite tokenul și pozele necriptat prin rețeaua locală. Folosiți-l doar într-o rețea de încredere (acasă, hotspot propriu), niciodată pe Wi-Fi public; altfel folosiți modul ADB, un folder sincronizat sau `bind = 127.0.0.1`.

## Pornire rapidă

1. Rulați `porumbel` o dată. Creează fișierul de setări (calea se afișează) cu un token de acces aleator și
   pornește serverul local. LegatorOCR este găsit automat dacă `legatorocr-gui` se află lângă PORUMBEL sau în
   `PATH` (altfel setați `launch =`).
2. Alegeți **o** cale de transfer (pot funcționa toate trei deodată):

   | | Cum | Ce trebuie pe telefon | Potrivit pentru |
   |---|---|---|---|
   | ① **Wi-Fi** | `porumbel qr` → scanați codul → alegeți pozele în browser, **sau** lăsați o aplicație de sincronizare să trimită folderul camerei la adresa WebDAV | un browser sau o aplicație de sincronizare cu WebDAV (FolderSync, Round Sync, …) | fără cablu, fără configurare pe calculator |
   | ② **ADB** | `porumbel --adb` — ia pozele noi direct din folderul camerei, la câteva secunde | depanare USB activată, Android 6+ | cel mai rapid, complet automat, fără rețea |
   | ③ **Folder sincronizat** | `porumbel --watch ~/Syncthing/OpenCamera` | orice aplicație care sincronizează un folder cu calculatorul (Syncthing-Fork, …) | complet automat, pe Wi-Fi |

   Pașii pentru fiecare variantă, cu setările din Open Camera: [docs/SETUP.ro.md](docs/SETUP.ro.md) (și în en, fr, it, es, pt, de, hu).
   Ceva nu merge? `porumbel doctor` verifică folderul, portul, rețeaua, LegatorOCR și (cu `--adb`) telefonul.
3. Fotografiați paginile. Când vă opriți 90 de secunde (setarea `session_gap`), sesiunea se încheie și
   LegatorOCR se deschide cu folderul deja încărcat. Ordinea paginilor = ordinea fișierelor = ordinea fotografierii.

Panou de control (stare, cod QR, sesiuni, butoane „Deschide în LegatorOCR”, încărcare din browser):
`http://localhost:8750/?t=TOKENUL_DUMNEAVOASTRĂ` — adresa se afișează la pornire.

**Versiuni Linux** (pagina de release): `linux-x86_64`, `linux-aarch64`, `linux-i686`, `linux-armv7`, `linux-riscv64` — toate legate static, deci rulează și pe distribuții vechi, fără o versiune anume de glibc. Plus Windows și macOS (Apple silicon și Intel).

## Sesiuni și LegatorOCR

Pozele făcute la mai puțin de `session_gap` secunde una de alta ajung în același folder, numit după ora
primei poze (Open Camera numește fișierele `IMG_20261114_135501.jpg`; pentru alte nume se folosește ora UTC).
La încheierea sesiunii, PORUMBEL rulează `legatorocr-gui <folderul sesiunii>`, care încarcă toate imaginile din el.
LegatorOCR nu are o interfață prin care să adaugi fișiere într-o fereastră deja deschisă, deci fiecare sesiune
se deschide în fereastra ei; cu `open = manual` apăsați voi butonul din panou (sau `porumbel open-last`).
Dacă LegatorOCR nu este găsit, se deschide folderul în managerul de fișiere.

Pozele deja primite sunt ținute minte (nume + dimensiune): o aplicație de sincronizare care retrimite aceeași
poză primește „ok”, fără dubluri. `porumbel forget` șterge această memorie.

La prima rulare, modul ADB și urmărirea de folder lasă în pace pozele care **există deja** (`--adb-all` /
`--watch-all` le importă).

## Setări

Un fișier simplu `cheie = valoare`; parametrii din linia de comandă, cu aceleași nume, au prioritate
(`porumbel --help`). Tabelul cheilor este în [README.md](README.md#settings) (aceleași nume).

Fișierul de setări se caută lângă program (`porumbel.conf`, util pentru o copie portabilă), apoi în
`~/.config/porumbel/` (Linux), `~/Library/Application Support/porumbel/` (macOS) sau `%APPDATA%\porumbel\` (Windows).

## Securitate

Lista completă: [SECURITY.md](SECURITY.md) (în engleză). Pe scurt:

* Serverul folosește HTTP simplu în rețeaua locală. Totul cere tokenul (parametrul `t`, antetul
  `X-Porumbel-Token` sau parola de la HTTP Basic). Tokenul și pozele circulă necriptat — folosiți o rețea Wi-Fi de
  încredere, modul ADB sau `bind = 127.0.0.1`. **Nu** expuneți portul pe internet.
* Se păstrează doar imagini reale (extensia și primii octeți trebuie să se potrivească), cu nume simple, cu limită de
  mărime, scrise într-un fișier temporar și mutate la loc abia când sunt complete.
* Butoanele din panou care schimbă ceva cer tokenul în adresă sau antet, nu doar Basic.
* Modul ADB doar citește folderul camerei; `adb_delete` șterge o poză de pe telefon numai după ce copia are aceeași
  dimensiune. Foldere sincronizate: legăturile simbolice nu sunt urmate.

## Compilare și teste

```
cargo build --release          # target/release/porumbel  (Rust 1.75+)
cargo test                     # teste unitare, de integrare și adversariale (intrări ostile, concurență, telefon simulat)
node tools/check-panel.mjs     # sintaxa panoului și cheile de traducere
python3 tools/check-qr.py      # codul QR față de un cititor independent (pip install zxing-cpp pillow)
```

## Limite, spuse deschis

* Încă neîncercat cu un telefon real: partea de protocol e testată cu `curl` și socket-uri brute, ADB cu un
  script care ține locul lui `adb`. Aplicațiile de sincronizare diferă în felul în care vorbesc WebDAV; sunt
  acceptate cele care încarcă sub un nume temporar și apoi fac `MOVE`; `DELETE` nu este acceptat (`LOCK` primește un token nesemnificativ).
* Modul ADB cere Android 6 sau mai nou (folosește `find` și `stat` pe telefon).
* Căile de cod pentru Windows și macOS sunt verificate de workflow-ul CI, nu pe calculatorul autorului.
* `porumbel qr` desenează codul cu caractere-bloc; într-un terminal închis la culoare apare inversat și unele aplicații de scanare îl refuză — folosiți atunci imaginea QR din panou.
* Panoul vorbește aceleași opt limbi ca LegatorOCR; ghidul de configurare pas cu pas există doar în română și engleză.

<!-- fff:quality:start -->
## Calitate și securitate

- **Raportarea vulnerabilităților:** vezi `SECURITY.md`.
- **Actualizări ale dependențelor:** Dependabot este activat (`.github/dependabot.yml`).

Detaliile ultimelor verificări (formatare, linting, teste, audit al dependențelor) se găsesc în README-ul principal.
<!-- fff:quality:end -->

## Licență

Apache-2.0 — vezi [LICENSE](LICENSE). © 2026 Alexio.


## Funcționare automată

→ [docs/AUTOMATION.ro.md](docs/AUTOMATION.ro.md)
