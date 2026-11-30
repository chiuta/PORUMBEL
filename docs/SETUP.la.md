# Instructio, gradatim

[English](SETUP.md) · [Română](SETUP.ro.md) · [Français](SETUP.fr.md) · [Italiano](SETUP.it.md) · [Español](SETUP.es.md) · [Português](SETUP.pt.md) · [Deutsch](SETUP.de.md) · [Magyar](SETUP.hu.md) · [Українська](SETUP.uk.md) · [Romani čhib](SETUP.rmy.md) · [Türkçe](SETUP.tr.md) · [Qırımtatarca](SETUP.crh.md) · [Русский](SETUP.ru.md) · [Српски](SETUP.sr.md) · [Slovenčina](SETUP.sk.md) · [Български](SETUP.bg.md) · [Hrvatski](SETUP.hr.md) · [Ελληνικά](SETUP.el.md) · [ייִדיש](SETUP.yi.md) · [Čeština](SETUP.cs.md) · [Polski](SETUP.pl.md) · [Հայերեն](SETUP.hy.md) · [Русиньскый язык](SETUP.rue.md) · [Shqip](SETUP.sq.md) · [Македонски](SETUP.mk.md) · [Esperanto](SETUP.eo.md) · **Latina**

## 0. In telephono: Open Camera

Open Camera imagines suas in `DCIM/OpenCamera` servat nisi mutaveris (Optiones → quaere *Save location*;
verba exacta inter versiones differunt). Duae consuetudines ad libros scandendos iuvant:

* Imagines ut JPEG in plena resolutione cameram cape, luce aequali et sine fulgore — LegatorOCR JPEG, PNG,
  TIFF et BMP legit. Imagines aliorum formarum (WebP, HEIC, RAW/DNG) consulto non capiuntur.
* Si vis, unam plicam pro opere scandendi serva (exempli gratia `DCIM/Carti`). Deinde PORUMBEL dic ubi sit:
  `phone_dir = /sdcard/DCIM/Carti` (solum modus ADB hoc requirit; alii duo quidquid applicatio synchronizationis mittit sequuntur).

## 1. In computatro

```
porumbel            # first run creates the settings file and prints its path
porumbel qr         # QR code + address for the phone
```

Programma per murum ignitum pro retibus *privatis* permitte cum systema rogat (porta 8750).
Tabulam in inscriptione initio impressa aperi (`http://localhost:8750/?t=…`).

Dubitas an omnia parata sint? `porumbel doctor` plicam, portam, inscriptionem retis,
LegatorOCR et — cum `--adb` — telephonum inspicit, et quid corrigendum sit dicit.

## 2. Modum elige quo imagines moveantur

### ①a Wi‑Fi, ex navigatro telephoni (nihil installandum)

Telephonum et computatrum in eadem Wi‑Fi (non rete hospitum quae instrumenta separat). Codicem QR scande, tange
*Choose photos*, paginas elige. Nomina servantur, itaque plica sessionis tempus captionis accipit.
Bonum pro paucis paginis; pro toto libro ② vel ③ utere.

### ①b Wi‑Fi, applicatio synchronizationis plicam cameram impellit (automatice)

Quaevis applicatio quae plicam ad servatorem WebDAV onerare potest:

* inscriptio: `http://COMPUTER-IP:8750/dav/` (tabula inscriptionem exactam ostendit)
* nomen usoris: quodvis; **tessera: signum (token)** ex fasciculo optionum
* plica mittenda: plica Open Camera; directio: **solum onerare**, noli delere nec deletiones imitari;
  in novis fasciculis (vel omnibus paucis minutis) curre.
* applicationi `http://` simplici in rete locali uti permittendum est.

Applicationes quae prius sub nomine temporario (`.tmp`, `.part`) onerant et deinde renominant (`MOVE`) etiam operantur.
*Nondum cum applicatione vera probatum — quaeso refer quid invenias.*

### ② ADB (funis vel Wi‑Fi debugging) — celerrimum

1. *platform-tools* Android (`adb`) installa et in `PATH` pone (vel `adb_path` statue).
2. In telephono: Optiones → De telephono → septies tange *Build number* → Developer options → **USB debugging**.
3. Funem coniunge, quaestionem «Allow USB debugging?» accipe, deinde `adb devices` `device` ostendere debet.
   (Android 11+: *Wireless debugging* cum `adb pair` / `adb connect` eodem modo operatur.)
4. `porumbel --adb` — vel `adb = true` in fasciculo optionum pone. Prima currus imagines iam exstantes
   non tangit (adde `--adb-all` ut importentur); postea quaeque nova imago copiatur simulac
   Open Camera scribere finivit.
5. Optionale: `adb_delete = true` quamque imaginem a telephono removet postquam copia magnitudine verificata est.

### ③ Plica synchronizata (Syncthing et similia)

1. Telephonum: plicam Open Camera ut *send only* communica (exempli gratia Syncthing-Fork).
2. Computatrum: eam in plicam accipe, exempli gratia `~/Syncthing/OpenCamera`.
3. `porumbel --watch ~/Syncthing/OpenCamera` (linea `watch = …` pro pluribus plicis repeti potest).
   Fasciculi adhuc synchronizati (`.syncthing.*.tmp`, fasciculi occulti) ignorantur; fasciculus copiatur simulac magnitudo
   et tempus mutari desinunt. `watch_move` pro plicis receptoriis tantum exstinctum relinque.

## 3. Cape

Perge; paginae ordine perveniunt. Cum per `session_gap` secunda (praefinite 90) paueas, plica
completa est et LegatorOCR cum ea aperitur. Sessiones priores in `inbox/` et in indice tabulae manent.

## Cum computatro incipere

Fasciculi parati in `contrib/` sunt:

* **Windows:** `powershell -ExecutionPolicy Bypass -File contrib\windows-autostart.ps1 "C:\Tools\porumbel.exe"`
  (negotium ingressus, sine iuribus administratoris) — vel `Win+R` → `shell:startup` et ibi compendium pone.
* **Linux (systemd, per usorem):** `contrib/porumbel.service` in `~/.config/systemd/user/` copia, deinde
  `systemctl --user enable --now porumbel` (binarium in `~/bin` exspectatur; aliter `ExecStart` muta).
* **macOS:** `contrib/ro.trom.porumbel.plist` in `~/Library/LaunchAgents/` copia (viam muta), deinde
  `launchctl load` — vel `porumbel` sub *System Settings → General → Login Items* adde.

## Difficultates

| Signum | Inspectio |
|---|---|
| Telephonum inscriptionem aperire non potest | eadem Wi‑Fi? rete hospitum? quaestio muri igniti responsa? `porumbel qr` primam inscriptionem inventam ostendit — si computatrum plures habet, eam in rete telephoni utere |
| `401` / tessera rogata | signum (token) cum eo in fasciculo optionum congruere debet |
| ADB: *phone not authorised* | quaestionem in telephono accipe; deconnecte/reconnecte |
| ADB: *no such file or directory* | `phone_dir` cum plica Open Camera non congruit |
| LegatorOCR non aperitur, plica aperitur | `launch = /path/to/legatorocr-gui` statue (vel iuxta `porumbel` pone) |
| Imago deest | solum `jpg, jpeg, png, tif, tiff, bmp` capiuntur (`extensions`); diarium in tabula vide |
| Imagines quas delevisti redeunt / non redeunt | imagines receptae nomine+magnitudine memorantur: `porumbel forget` |
