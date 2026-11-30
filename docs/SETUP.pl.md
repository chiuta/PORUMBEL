# Konfiguracja krok po kroku

[English](SETUP.md) · [Română](SETUP.ro.md) · [Français](SETUP.fr.md) · [Italiano](SETUP.it.md) · [Español](SETUP.es.md) · [Português](SETUP.pt.md) · [Deutsch](SETUP.de.md) · [Magyar](SETUP.hu.md) · [Українська](SETUP.uk.md) · [Romani čhib](SETUP.rmy.md) · [Türkçe](SETUP.tr.md) · [Qırımtatarca](SETUP.crh.md) · [Русский](SETUP.ru.md) · [Српски](SETUP.sr.md) · [Slovenčina](SETUP.sk.md) · [Български](SETUP.bg.md) · [Hrvatski](SETUP.hr.md) · [Ελληνικά](SETUP.el.md) · [ייִדיש](SETUP.yi.md) · [Čeština](SETUP.cs.md) · **Polski** · [Հայերեն](SETUP.hy.md) · [Русиньскый язык](SETUP.rue.md) · [Shqip](SETUP.sq.md) · [Македонски](SETUP.mk.md) · [Esperanto](SETUP.eo.md) · [Latina](SETUP.la.md)

## 0. Na telefonie: Open Camera

Open Camera zapisuje zdjęcia w `DCIM/OpenCamera`, dopóki tego nie zmienisz (Ustawienia → poszukaj *Lokalizacja zapisu*;
dokładne brzmienie różni się między wersjami). Dwa nawyki pomagają przy skanowaniu książek:

* Fotografuj w JPEG w pełnej rozdzielczości aparatu, przy równym świetle i bez lampy błyskowej — LegatorOCR czyta JPEG, PNG,
  TIFF i BMP. Zdjęcia w innych formatach (WebP, HEIC, RAW/DNG) nie są celowo pobierane.
* Jeśli chcesz, trzymaj jeden folder na zadanie skanowania (np. `DCIM/Carti`). Potem powiedz PORUMBEL, gdzie on jest:
  `phone_dir = /sdcard/DCIM/Carti` (potrzebuje tego tylko tryb ADB; pozostałe dwa podążają za tym, co wyśle aplikacja synchronizująca).

## 1. Na komputerze

```
porumbel            # first run creates the settings file and prints its path
porumbel qr         # QR code + address for the phone
```

Gdy system zapyta, zezwól programowi na dostęp przez zaporę dla sieci *prywatnych* (port 8750).
Otwórz panel pod adresem wypisanym przy starcie (`http://localhost:8750/?t=…`).

Nie jesteś pewien, czy wszystko jest na swoim miejscu? `porumbel doctor` sprawdza folder, port, adres sieciowy,
LegatorOCR oraz — z `--adb` — telefon, i mówi, co naprawić.

## 2. Wybierz sposób przenoszenia zdjęć

### ①a Wi-Fi, z przeglądarki telefonu (nic do instalowania)

Telefon i komputer w tej samej sieci Wi-Fi (nie w sieci gościnnej, która izoluje urządzenia). Zeskanuj kod QR, dotknij
*Wybierz zdjęcia*, zaznacz strony. Nazwy są zachowywane, więc folder sesji otrzymuje czas wykonania zdjęć.
Dobre dla kilku stron; dla całej książki użyj ② lub ③.

### ①b Wi-Fi, aplikacja synchronizująca wysyła folder aparatu (automatycznie)

Dowolna aplikacja, która potrafi wysłać folder na serwer WebDAV:

* adres: `http://COMPUTER-IP:8750/dav/` (panel pokazuje dokładny adres)
* nazwa użytkownika: dowolna; **hasło: token** z pliku ustawień
* folder do wysłania: folder Open Camera; kierunek: **tylko wysyłanie**, nie usuwaj ani nie powielaj usunięć;
  uruchamiaj przy nowych plikach (lub co kilka minut).
* aplikacja musi mieć zgodę na zwykłe `http://` w sieci lokalnej.

Działają także aplikacje, które najpierw wysyłają pod nazwą tymczasową (`.tmp`, `.part`), a potem zmieniają nazwę (`MOVE`).
*Jeszcze nie zweryfikowano z prawdziwą aplikacją — daj znać, co ustalisz.*

### ② ADB (kabel lub debugowanie przez Wi-Fi) — najszybsze

1. Zainstaluj Android *platform-tools* (`adb`) i umieść go w `PATH` (lub ustaw `adb_path`).
2. Na telefonie: Ustawienia → Informacje o telefonie → dotknij siedem razy *Numer kompilacji* → Opcje programisty → **Debugowanie USB**.
3. Podłącz kabel, zaakceptuj monit „Zezwolić na debugowanie USB?”, a potem `adb devices` musi pokazać `device`.
   (Android 11+: *Debugowanie bezprzewodowe* z `adb pair` / `adb connect` działa tak samo.)
4. `porumbel --adb` — lub wpisz `adb = true` w pliku ustawień. Pierwsze uruchomienie pozostawia w spokoju zdjęcia, które
   już istnieją (dodaj `--adb-all`, aby je zaimportować); potem każde nowe zdjęcie jest kopiowane, gdy tylko
   Open Camera skończy je zapisywać.
5. Opcjonalnie: `adb_delete = true` usuwa każde zdjęcie z telefonu po sprawdzeniu poprawności kopii według rozmiaru.

### ③ Folder utrzymywany w synchronizacji (Syncthing i podobne)

1. Telefon: udostępnij folder Open Camera jako *tylko wysyłanie* (na przykład Syncthing-Fork).
2. Komputer: zaakceptuj go do folderu, np. `~/Syncthing/OpenCamera`.
3. `porumbel --watch ~/Syncthing/OpenCamera` (wiersz `watch = …` można powtórzyć dla kilku folderów).
   Pliki jeszcze synchronizowane (`.syncthing.*.tmp`, pliki ukryte) są ignorowane; plik jest kopiowany, gdy jego rozmiar
   i czas przestają się zmieniać. Dla folderów tylko do odbioru zostaw `watch_move` wyłączone.

## 3. Fotografuj

Rób to dalej; strony napływają po kolei. Gdy zrobisz przerwę na `session_gap` sekund (domyślnie 90), folder jest
kompletny i otwiera się w nim LegatorOCR. Wcześniejsze sesje pozostają w `inbox/` i na liście w panelu.

## Uruchamianie wraz z komputerem

Gotowe pliki są w `contrib/`:

* **Windows:** `powershell -ExecutionPolicy Bypass -File contrib\windows-autostart.ps1 "C:\Tools\porumbel.exe"`
  (zadanie przy logowaniu, bez praw administratora) — albo `Win+R` → `shell:startup` i wrzuć tam skrót.
* **Linux (systemd, na użytkownika):** skopiuj `contrib/porumbel.service` do `~/.config/systemd/user/`, a potem
  `systemctl --user enable --now porumbel` (plik binarny oczekiwany w `~/bin`; w przeciwnym razie edytuj `ExecStart`).
* **macOS:** skopiuj `contrib/ro.trom.porumbel.plist` do `~/Library/LaunchAgents/` (edytuj ścieżkę), a potem
  wykonaj na nim `launchctl load` — albo dodaj `porumbel` w *Ustawienia systemowe → Ogólne → Elementy logowania*.

## Problemy

| Objaw | Sprawdź |
|---|---|
| Telefon nie może otworzyć adresu | ta sama sieć Wi-Fi? sieć gościnna? odpowiedziano na monit zapory? `porumbel qr` pokazuje pierwszy znaleziony adres — jeśli komputer ma kilka, użyj tego z sieci telefonu |
| `401` / pytanie o hasło | token musi zgadzać się z tym w pliku ustawień |
| ADB: *telefon nieautoryzowany* | zaakceptuj monit na telefonie; odepnij/podepnij ponownie |
| ADB: *no such file or directory* | `phone_dir` nie zgadza się z folderem Open Camera |
| LegatorOCR się nie otwiera, folder tak | ustaw `launch = /path/to/legatorocr-gui` (lub umieść go obok `porumbel`) |
| Brakuje zdjęcia | pobierane są tylko `jpg, jpeg, png, tif, tiff, bmp` (`extensions`); zobacz dziennik w panelu |
| Usunięte zdjęcia wracają / nie wracają | odebrane zdjęcia są pamiętane według nazwy+rozmiaru: `porumbel forget` |
