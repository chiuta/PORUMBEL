# Postavljanje, korak po korak

[English](SETUP.md) · [Română](SETUP.ro.md) · [Français](SETUP.fr.md) · [Italiano](SETUP.it.md) · [Español](SETUP.es.md) · [Português](SETUP.pt.md) · [Deutsch](SETUP.de.md) · [Magyar](SETUP.hu.md) · [Українська](SETUP.uk.md) · [Romani čhib](SETUP.rmy.md) · [Türkçe](SETUP.tr.md) · [Qırımtatarca](SETUP.crh.md) · [Русский](SETUP.ru.md) · [Српски](SETUP.sr.md) · [Slovenčina](SETUP.sk.md) · [Български](SETUP.bg.md) · **Hrvatski** · [Ελληνικά](SETUP.el.md) · [ייִדיש](SETUP.yi.md) · [Čeština](SETUP.cs.md) · [Polski](SETUP.pl.md) · [Հայերեն](SETUP.hy.md) · [Русиньскый язык](SETUP.rue.md) · [Shqip](SETUP.sq.md) · [Македонски](SETUP.mk.md) · [Esperanto](SETUP.eo.md) · [Latina](SETUP.la.md)

## 0. Na telefonu: Open Camera

Open Camera sprema svoje fotografije u `DCIM/OpenCamera` osim ako to promijenite (Settings → potražite *Save location*;
točan naziv razlikuje se među verzijama). Dvije navike pomažu pri skeniranju knjiga:

* Snimajte kao JPEG u punoj rezoluciji kamere, uz ravnomjerno svjetlo i bez bljeska — LegatorOCR čita JPEG, PNG,
  TIFF i BMP. Fotografije u drugim formatima (WebP, HEIC, RAW/DNG) namjerno se ne preuzimaju.
* Ako želite, držite jednu mapu za posao skeniranja (npr. `DCIM/Carti`). Zatim recite PORUMBEL‑u gdje je:
  `phone_dir = /sdcard/DCIM/Carti` (to treba samo ADB način; ostala dva slijede što god aplikacija za sinkronizaciju pošalje).

## 1. Na računalu

```
porumbel            # first run creates the settings file and prints its path
porumbel qr         # QR code + address for the phone
```

Dopustite programu prolaz kroz vatrozid za *privatne* mreže kad sustav to zatraži (port 8750).
Otvorite ploču na adresi ispisanoj pri pokretanju (`http://localhost:8750/?t=…`).

Niste sigurni je li sve na mjestu? `porumbel doctor` provjerava mapu, port, mrežnu adresu,
LegatorOCR i — uz `--adb` — telefon, te kaže što treba popraviti.

## 2. Odaberite način prijenosa fotografija

### ①a Wi-Fi, iz preglednika na telefonu (ništa za instalirati)

Telefon i računalo na istoj Wi-Fi mreži (ne na gostinjskoj mreži koja izolira uređaje). Skenirajte QR kôd, dodirnite
*Choose photos*, odaberite stranice. Nazivi se zadržavaju, pa mapa sesije dobiva vrijeme snimanja.
Dobro za šaku stranica; za cijelu knjigu koristite ② ili ③.

### ①b Wi-Fi, aplikacija za sinkronizaciju šalje mapu kamere (automatski)

Svaka aplikacija koja može prenijeti mapu na WebDAV poslužitelj:

* adresa: `http://COMPUTER-IP:8750/dav/` (ploča prikazuje točnu adresu)
* korisničko ime: bilo što; **lozinka: token** iz datoteke postavki
* mapa za slanje: mapa Open Camere; smjer: **samo prijenos na računalo (upload)**, ne brisati niti zrcaliti brisanja;
  pokretati na novim datotekama (ili svakih nekoliko minuta).
* aplikaciji mora biti dopušteno koristiti običan `http://` na lokalnoj mreži.

Rade i aplikacije koje prvo šalju pod privremenim imenom (`.tmp`, `.part`) i zatim preimenuju (`MOVE`).
*Još nije provjereno sa stvarnom aplikacijom — javite što ste utvrdili.*

### ② ADB (kabel ili Wi-Fi otklanjanje pogrešaka) — najbrže

1. Instalirajte Android *platform-tools* (`adb`) i stavite ga u `PATH` (ili postavite `adb_path`).
2. Na telefonu: Settings → About phone → sedam puta dodirnite *Build number* → Developer options → **USB debugging**.
3. Spojite kabel, prihvatite upit „Allow USB debugging?”, zatim `adb devices` mora prikazati `device`.
   (Android 11+: *Wireless debugging* s `adb pair` / `adb connect` radi na isti način.)
4. `porumbel --adb` — ili stavite `adb = true` u datoteku postavki. Prvo pokretanje ne dira fotografije koje
   već postoje (dodajte `--adb-all` da ih uvezete); nakon toga svaka nova fotografija kopira se čim
   ju je Open Camera dovršila zapisivati.
5. Neobvezno: `adb_delete = true` uklanja svaku fotografiju s telefona nakon što je kopija provjerena po veličini.

### ③ Mapa koja se održava sinkroniziranom (Syncthing i slični)

1. Telefon: podijelite mapu Open Camere kao *send only* (npr. Syncthing-Fork).
2. Računalo: prihvatite je u mapu, npr. `~/Syncthing/OpenCamera`.
3. `porumbel --watch ~/Syncthing/OpenCamera` (redak `watch = …` može se ponoviti za više mapa).
   Datoteke koje se još sinkroniziraju (`.syncthing.*.tmp`, skrivene datoteke) zanemaruju se; datoteka se kopira kad joj se veličina
   i vrijeme prestanu mijenjati. Ostavite `watch_move` isključen za mape samo za primanje.

## 3. Snimajte

Nastavite; stranice stižu redom. Kad stanete na `session_gap` sekundi (zadano 90), mapa je
potpuna i LegatorOCR se otvara s njom. Ranije sesije ostaju u `inbox/` i na popisu u ploči.

## Pokretanje s računalom

Gotove datoteke nalaze se u `contrib/`:

* **Windows:** `powershell -ExecutionPolicy Bypass -File contrib\windows-autostart.ps1 "C:\Tools\porumbel.exe"`
  (zadatak pri prijavi, bez administratorskih prava) — ili `Win+R` → `shell:startup` i ondje ispustite prečac.
* **Linux (systemd, po korisniku):** kopirajte `contrib/porumbel.service` u `~/.config/systemd/user/`, zatim
  `systemctl --user enable --now porumbel` (binarna datoteka očekuje se u `~/bin`; inače uredite `ExecStart`).
* **macOS:** kopirajte `contrib/ro.trom.porumbel.plist` u `~/Library/LaunchAgents/` (uredite putanju), zatim
  `launchctl load` — ili dodajte `porumbel` pod *System Settings → General → Login Items*.

## Problemi

| Simptom | Provjera |
|---|---|
| Telefon ne može otvoriti adresu | ista Wi-Fi mreža? gostinjska mreža? odgovoreno na upit vatrozida? `porumbel qr` prikazuje prvu pronađenu adresu — ako računalo ima više adresa, koristite onu na mreži telefona |
| `401` / traži se lozinka | token se mora podudarati s onim u datoteci postavki |
| ADB: *phone not authorised* | prihvatite upit na telefonu; iskopčajte/ponovno uključite |
| ADB: *no such file or directory* | `phone_dir` ne odgovara mapi Open Camere |
| LegatorOCR se ne otvara, mapa se otvara | postavite `launch = /path/to/legatorocr-gui` (ili ga stavite pokraj `porumbel`) |
| Nedostaje fotografija | preuzimaju se samo `jpg, jpeg, png, tif, tiff, bmp` (`extensions`); vidi zapisnik u ploči |
| Fotografije koje ste izbrisali vraćaju se / ne vraćaju se | primljene fotografije pamte se po imenu+veličini: `porumbel forget` |
