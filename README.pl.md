# PORUMBEL

<p align="center"><img src="docs/img/panel-en.png" alt="Panel PORUMBEL" width="320"></p>

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · **Polski** · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

*Porumbel* to po rumuńsku „gołąb” — gołąb pocztowy dla Twoich skanów.

Pobiera zdjęcia robione aplikacją **Open Camera** na telefonie, **automatycznie** umieszcza je w folderze na
komputerze, po jednym podfolderze na sesję fotografowania, i otwiera każdą zakończoną sesję w
**[LegatorOCR](https://github.com/chiuta/LegatorOCR)** (podział → prostowanie → kadrowanie → PDF z OCR).

Jeden mały program, **bez zewnętrznych crate’ów**, dla Windows / macOS / Linux. Trade-free: bez konta, bez chmury,
nic nie opuszcza Twojej sieci.

```
 phone (Open Camera)                       computer
 ┌──────────────┐   ① Wi-Fi: WebDAV / upload page ─┐
 │ DCIM/Open…   │   ② USB or Wi-Fi: adb            ├─► PORUMBEL ─► inbox/2026-11-14_13-55-01/ ─► LegatorOCR
 └──────────────┘   ③ synced folder (Syncthing…)  ─┘            (one folder per session)
```

## Szybki start

1. Uruchom `porumbel` raz. Utworzy plik ustawień (ścieżka zostanie wypisana) z losowym tokenem dostępu
   i uruchomi lokalny serwer. LegatorOCR zostanie znaleziony automatycznie, gdy `legatorocr-gui` leży obok
   PORUMBEL lub w `PATH` (w przeciwnym razie ustaw `launch =`).
2. Wybierz **jeden** sposób przenoszenia zdjęć (wszystkie trzy mogą działać razem):

   | | Jak | Czego potrzeba na telefonie | Dobre do |
   |---|---|---|---|
   | ① **Wi-Fi** | `porumbel qr` → zeskanuj kod → wybierz zdjęcia w przeglądarce, **albo** pozwól aplikacji synchronizującej wysyłać folder aparatu na adres WebDAV | przeglądarka lub aplikacja synchronizująca obsługująca WebDAV (FolderSync, Round Sync, …) | bez kabla, bez konfiguracji na komputerze |
   | ② **ADB** | `porumbel --adb` — pobiera nowe zdjęcia prosto z folderu aparatu, co kilka sekund | włączone debugowanie USB, Android 6+ | najszybsze, w pełni automatyczne, bez sieci |
   | ③ **Zsynchronizowany folder** | `porumbel --watch ~/Syncthing/OpenCamera` | dowolna aplikacja synchronizująca folder z komputerem (Syncthing-Fork, …) | w pełni automatyczne, Wi-Fi |

   Krok po kroku dla każdego sposobu, z ustawieniami Open Camera: [docs/SETUP.md](docs/SETUP.md) (także po rumuńsku, francusku, włosku, hiszpańsku, portugalsku, niemiecku i węgiersku).
   Coś nie działa? `porumbel doctor` sprawdza folder, port, sieć, LegatorOCR i (z `--adb`) telefon.
3. Fotografuj strony. Gdy przerwiesz na 90 sekund (ustawienie `session_gap`), sesja zostaje zamknięta, a
   LegatorOCR otwiera się z już załadowanym tym folderem. Kolejność stron = kolejność plików = kolejność fotografowania.

Panel sterowania (stan, kod QR, sesje, przyciski „otwórz w LegatorOCR”, wysyłanie z przeglądarki):
`http://localhost:8750/?t=YOUR_TOKEN` — adres jest wypisywany przy starcie.

**Wersje dla Linuksa** (strona wydań): `linux-x86_64`, `linux-aarch64`, `linux-i686`, `linux-armv7`, `linux-riscv64` — wszystkie linkowane statycznie, więc działają na starych dystrybucjach i nie wymagają konkretnej wersji glibc. Także Windows i macOS (Apple silicon i Intel).

## Sesje i LegatorOCR

Zdjęcia zrobione w odstępie krótszym niż `session_gap` sekund trafiają do tego samego folderu, nazwanego według znacznika czasu
pierwszego zdjęcia (Open Camera nazywa pliki `IMG_20261114_135501.jpg`; inne nazwy dostają czas UTC).
Gdy sesja się kończy, PORUMBEL uruchamia `legatorocr-gui <session folder>`, który wczytuje wszystkie obrazy z folderu.
LegatorOCR nie ma interfejsu „dodaj do działającego okna”, więc każda sesja otwiera się we własnym oknie; użyj
`open = manual`, jeśli wolisz sam nacisnąć przycisk w panelu (lub uruchomić `porumbel open-last`).
Jeśli nie można znaleźć LegatorOCR, folder zostaje otwarty w menedżerze plików.

Już odebrane zdjęcia są zapamiętywane (nazwa + rozmiar): aplikacja synchronizująca, która wyśle to samo zdjęcie ponownie,
dostaje odpowiedź „ok” i nic się nie dubluje. `porumbel forget` czyści tę pamięć.

Przy pierwszym uruchomieniu tryb ADB i obserwowanie folderu zostawiają w spokoju zdjęcia, które **już tam są**
(importują je `--adb-all` / `--watch-all`).

## Ustawienia

Zwykły plik `key = value`; flagi wiersza poleceń o tych samych nazwach go nadpisują (`porumbel --help`).

| klucz | domyślnie | znaczenie |
|---|---|---|
| `inbox` | `~/PORUMBEL` | folder docelowy |
| `token` | losowy | hasło do wszystkiego, co robi serwer |
| `serve`, `bind`, `port` | `true`, `0.0.0.0`, `8750` | serwer w sieci lokalnej (użyj `bind = 127.0.0.1` tylko lokalnie) |
| `max_upload_mb` | `300` | największe akceptowane zdjęcie |
| `adb`, `adb_path`, `adb_serial`, `phone_dir` | wyłączone, `adb`, dowolny, `/sdcard/DCIM/OpenCamera` | transport ADB |
| `adb_interval`, `adb_all`, `adb_delete` | `3`, wyłączone, wyłączone | sekundy między sprawdzeniami; import starych zdjęć; usunięcie z telefonu po zweryfikowanej kopii |
| `watch` (powtarzalne), `watch_move`, `watch_all`, `watch_interval` | – | transport przez zsynchronizowany folder |
| `session_gap` | `90` | sekundy bezczynności kończące sesję |
| `open`, `launch`, `launch_args` | `auto`, autowykrywanie | kiedy/jak uruchamiany jest LegatorOCR |
| `extensions` | `jpg, jpeg, png, tif, tiff, bmp` | akceptowane typy obrazów (te, które czyta LegatorOCR) |
| `verify_content` | `true` | odrzucaj pliki, których pierwsze bajty nie pasują do rozszerzenia |
| `adb_timeout` | `60` | sekundy, po których zawieszone polecenie `adb` jest ubijane |

Plik ustawień jest szukany obok programu (`porumbel.conf`, wygodne dla kopii przenośnej), a w razie braku w
`~/.config/porumbel/` (Linux), `~/Library/Application Support/porumbel/` (macOS) lub `%APPDATA%\porumbel\` (Windows).

## Bezpieczeństwo

Pełna lista w [SECURITY.md](SECURITY.md). W skrócie:

* Serwer mówi zwykłym HTTP w Twojej sieci lokalnej. Wszystko wymaga tokenu (parametr zapytania `t`, nagłówek
  `X-Porumbel-Token` lub hasło HTTP Basic). Token i zdjęcia podróżują niezaszyfrowane — używaj Wi-Fi, któremu
  ufasz, trybu ADB lub `bind = 127.0.0.1`. **Nie** wystawiaj portu do internetu.
* Zapisywane są tylko prawdziwe obrazy (rozszerzenie i pierwsze bajty muszą się zgadzać), pod zwykłymi nazwami plików, z limitem rozmiaru,
  zapisane do pliku tymczasowego i przenoszone na miejsce dopiero po zakończeniu.
* Przyciski w panelu, które coś zmieniają, wymagają tokenu w zapytaniu lub nagłówku, a nie tylko uwierzytelnienia Basic.
* Tryb ADB tylko czyta folder aparatu; `adb_delete` usuwa zdjęcie z telefonu dopiero wtedy, gdy kopia na
  komputerze ma ten sam rozmiar. Zsynchronizowane foldery: dowiązania symboliczne nie są śledzone.

## Budowanie i testy

```
cargo build --release          # target/release/porumbel  (Rust 1.75+)
cargo test                     # unit, integration and adversarial tests (hostile input, races, fake phone)
node tools/check-panel.mjs     # panel script syntax and translation keys
python3 tools/check-qr.py      # QR encoder against an independent reader (pip install zxing-cpp pillow)
```

Testy integracyjne sterują prawdziwym serwerem przez TCP (WebDAV, wysyłanie we fragmentach, reguły tokenu), uruchamiają transport ADB
względem zastępczego skryptu `adb`, obserwator folderu względem folderu tymczasowego, a program uruchamiający
względem zastępczego `legatorocr-gui`.

## Uczciwe ograniczenia

* Jeszcze nie próbowano z prawdziwym telefonem: strona protokołu jest testowana za pomocą `curl` i surowych gniazd, ADB zastępczym
  skryptem. Aplikacje synchronizujące różnią się sposobem mówienia WebDAV; klienci wysyłający przez tymczasową nazwę, a
  potem robiący `MOVE`, są obsługiwani, `DELETE` nie (na `LOCK` odpowiadamy nieszkodliwym tokenem).
* Tryb ADB wymaga Androida 6 lub nowszego (używa `find` i `stat` na telefonie).
* Ścieżki kodu dla Windows i macOS sprawdza workflow CI, a nie komputer tego autora.
* `porumbel qr` rysuje kod znakami blokowymi; na ciemnym terminalu wygląda na odwrócony i niektóre skanery go odrzucają — użyj wtedy obrazu QR w panelu.
* Panel mówi tymi samymi ośmioma językami co LegatorOCR; przewodnik konfiguracji krok po kroku istnieje tylko po rumuńsku i angielsku.

## Licencja

MIT — zobacz [LICENSE](LICENSE). © 2026 Alexio.


## Praca automatyczna

→ [docs/AUTOMATION.en.md](docs/AUTOMATION.en.md)
