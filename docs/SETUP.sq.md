# Konfigurimi, hap pas hapi

[English](SETUP.md) · [Română](SETUP.ro.md) · [Français](SETUP.fr.md) · [Italiano](SETUP.it.md) · [Español](SETUP.es.md) · [Português](SETUP.pt.md) · [Deutsch](SETUP.de.md) · [Magyar](SETUP.hu.md) · [Українська](SETUP.uk.md) · [Romani čhib](SETUP.rmy.md) · [Türkçe](SETUP.tr.md) · [Qırımtatarca](SETUP.crh.md) · [Русский](SETUP.ru.md) · [Српски](SETUP.sr.md) · [Slovenčina](SETUP.sk.md) · [Български](SETUP.bg.md) · [Hrvatski](SETUP.hr.md) · [Ελληνικά](SETUP.el.md) · [ייִדיש](SETUP.yi.md) · [Čeština](SETUP.cs.md) · [Polski](SETUP.pl.md) · [Հայերեն](SETUP.hy.md) · [Русиньскый язык](SETUP.rue.md) · **Shqip** · [Македонски](SETUP.mk.md) · [Esperanto](SETUP.eo.md) · [Latina](SETUP.la.md)

## 0. Në telefon: Open Camera

Open Camera i ruan fotot në `DCIM/OpenCamera` përveçse nëse e ndryshoni (Settings → kërkoni *Save location*;
formulimi i saktë ndryshon mes versioneve). Dy zakone ndihmojnë për skanimin e librave:

* Fotografoni si JPEG me rezolucionin e plotë të kamerës, me dritë të njëtrajtshme dhe pa blic — LegatorOCR lexon JPEG, PNG,
  TIFF dhe BMP. Fotot në formate të tjera (WebP, HEIC, RAW/DNG) nuk merren qëllimisht.
* Mbani një dosje për punën e skanimit nëse dëshironi (p.sh. `DCIM/Carti`). Pastaj tregojini PORUMBEL ku është:
  `phone_dir = /sdcard/DCIM/Carti` (vetëm modaliteti ADB e kërkon; dy të tjerët ndjekin çfarëdo që dërgon aplikacioni i sinkronizimit).

## 1. Në kompjuter

```
porumbel            # first run creates the settings file and prints its path
porumbel qr         # QR code + address for the phone
```

Lejojeni programin përmes firewall-it për rrjetet *private* kur sistemi pyet (porta 8750).
Hapni panelin te adresa e printuar në nisje (`http://localhost:8750/?t=…`).

Nuk jeni të sigurt që gjithçka është në vend? `porumbel doctor` kontrollon dosjen, portën, adresën e rrjetit,
LegatorOCR dhe — me `--adb` — telefonin, dhe tregon çfarë të rregulloni.

## 2. Zgjidhni një mënyrë për të kaluar fotot

### ①a Wi-Fi, nga shfletuesi i telefonit (nuk instalohet asgjë)

Telefoni dhe kompjuteri në të njëjtin Wi-Fi (jo një rrjet mysafirësh që izolon pajisjet). Skanoni kodin QR, prekni
*Choose photos*, zgjidhni faqet. Emrat ruhen, kështu dosja e seancës merr kohën e fotografimit.
E mirë për pak faqe; për një libër të tërë përdorni ② ose ③.

### ①b Wi-Fi, një aplikacion sinkronizimi shtyn dosjen e kamerës (automatik)

Çdo aplikacion që mund të ngarkojë një dosje te një server WebDAV:

* adresa: `http://COMPUTER-IP:8750/dav/` (paneli tregon adresën e saktë)
* emri i përdoruesit: çfarëdo; **fjalëkalimi: token-i** nga skedari i cilësimeve
* dosja për dërgim: dosja e Open Camera; drejtimi: **vetëm ngarkim**, mos fshini dhe mos pasqyroni fshirjet;
  ekzekutoni te skedarët e rinj (ose çdo disa minuta).
* aplikacionit i duhet lejuar të përdorë `http://` të thjeshtë në rrjetin lokal.

Aplikacionet që fillimisht ngarkojnë me një emër të përkohshëm (`.tmp`, `.part`) dhe pastaj riemërtojnë (`MOVE`) funksionojnë gjithashtu.
*Ende nuk është verifikuar me një aplikacion real — ju lutemi raportoni çfarë gjeni.*

### ② ADB (kabllo ose debugging me Wi-Fi) — më i shpejti

1. Instaloni Android *platform-tools* (`adb`) dhe vendoseni në `PATH` (ose caktoni `adb_path`).
2. Në telefon: Settings → About phone → prekni *Build number* shtatë herë → Developer options → **USB debugging**.
3. Lidhni kabllon, pranoni kërkesën "Allow USB debugging?", pastaj `adb devices` duhet të tregojë `device`.
   (Android 11+: *Wireless debugging* me `adb pair` / `adb connect` funksionon njësoj.)
4. `porumbel --adb` — ose vendosni `adb = true` në skedarin e cilësimeve. Ekzekutimi i parë i lë të paprekura fotot që
   ekzistojnë tashmë (shtoni `--adb-all` për t'i importuar); pas kësaj çdo foto e re kopjohet sapo
   Open Camera ka mbaruar së shkruari.
5. Opsionale: `adb_delete = true` e heq çdo foto nga telefoni pasi kopjimi është verifikuar sipas madhësisë.

### ③ Një dosje e mbajtur e sinkronizuar (Syncthing e të ngjashme)

1. Telefoni: ndani dosjen e Open Camera si *send only* (p.sh. Syncthing-Fork).
2. Kompjuteri: pranojeni në një dosje, p.sh. `~/Syncthing/OpenCamera`.
3. `porumbel --watch ~/Syncthing/OpenCamera` (rreshti `watch = …` mund të përsëritet për disa dosje).
   Skedarët që ende sinkronizohen (`.syncthing.*.tmp`, skedarët e fshehur) injorohen; një skedar kopjohet sapo madhësia
   dhe koha e tij pushojnë së ndryshuari. Lëreni `watch_move` joaktiv për dosjet vetëm-marrje.

## 3. Fotografoni

Vazhdoni; faqet mmbërrijnë me radhë. Kur bëni pauzë për `session_gap` sekonda (parazgjedhje 90) dosja është
e plotë dhe LegatorOCR hapet me të. Seancat e mëparshme qëndrojnë në `inbox/` dhe në listën e panelit.

## Nisja me kompjuterin

Skedarë të gatshëm ndodhen në `contrib/`:

* **Windows:** `powershell -ExecutionPolicy Bypass -File contrib\windows-autostart.ps1 "C:\Tools\porumbel.exe"`
  (një detyrë në hyrje, pa të drejta administratori) — ose `Win+R` → `shell:startup` dhe hidhni një shkurtore atje.
* **Linux (systemd, për përdorues):** kopjoni `contrib/porumbel.service` te `~/.config/systemd/user/`, pastaj
  `systemctl --user enable --now porumbel` (binari pritet në `~/bin`; përndryshe ndryshoni `ExecStart`).
* **macOS:** kopjoni `contrib/ro.trom.porumbel.plist` te `~/Library/LaunchAgents/` (ndryshoni shtegun), pastaj
  `launchctl load` — ose shtoni `porumbel` te *System Settings → General → Login Items*.

## Probleme

| Simptoma | Kontrolloni |
|---|---|
| Telefoni nuk e hap adresën | i njëjti Wi-Fi? rrjet mysafirësh? u përgjigj kërkesa e firewall-it? `porumbel qr` tregon adresën e parë të gjetur — nëse kompjuteri ka disa, përdorni atë në rrjetin e telefonit |
| `401` / kërkohet fjalëkalim | token-i duhet të përputhet me atë në skedarin e cilësimeve |
| ADB: *phone not authorised* | pranoni kërkesën në telefon; shkëputni/rilidhni |
| ADB: *no such file or directory* | `phone_dir` nuk përputhet me dosjen e Open Camera |
| LegatorOCR nuk hapet, dosja po | caktoni `launch = /path/to/legatorocr-gui` (ose vendoseni pranë `porumbel`) |
| Mungon një foto | merren vetëm `jpg, jpeg, png, tif, tiff, bmp` (`extensions`); shihni regjistrin në panel |
| Fotot që fshirët kthehen / nuk kthehen | fotot e marra mbahen mend sipas emrit+madhësisë: `porumbel forget` |
