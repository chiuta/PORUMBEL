# Setup, rig pe rig

[English](SETUP.md) · [Română](SETUP.ro.md) · [Français](SETUP.fr.md) · [Italiano](SETUP.it.md) · [Español](SETUP.es.md) · [Português](SETUP.pt.md) · [Deutsch](SETUP.de.md) · [Magyar](SETUP.hu.md) · [Українська](SETUP.uk.md) · **Romani čhib** · [Türkçe](SETUP.tr.md) · [Qırımtatarca](SETUP.crh.md) · [Русский](SETUP.ru.md) · [Српски](SETUP.sr.md) · [Slovenčina](SETUP.sk.md) · [Български](SETUP.bg.md) · [Hrvatski](SETUP.hr.md) · [Ελληνικά](SETUP.el.md) · [ייִדיש](SETUP.yi.md) · [Čeština](SETUP.cs.md) · [Polski](SETUP.pl.md) · [Հայերեն](SETUP.hy.md) · [Русиньскый язык](SETUP.rue.md) · [Shqip](SETUP.sq.md) · [Македонски](SETUP.mk.md) · [Esperanto](SETUP.eo.md) · [Latina](SETUP.la.md)

## 0. Ko telefono: Open Camera

Open Camera ikerel pese fotografije ando `DCIM/OpenCamera` te na paruves les (Settings → rod *Save location*;
o čačo alav si diferento maškar e versiji). Duj lačhe pharadimata vaś o scanning le lilengo:

* Fotografin sar JPEG ko pherdo rezolucija le kameraskoro, le jekhutno svetlo thaj bi flash — LegatorOCR citil JPEG, PNG,
  TIFF thaj BMP. E fotografije ande avere formaturja (WebP, HEIC, RAW/DNG) na lel pes, ando kamipe.
* Ikerav jekh folder vaś o scan job te kames (sar `DCIM/Carti`). Pala kava phen PORUMBEL kaj si:
  `phone_dir = /sdcard/DCIM/Carti` (samo o ADB mod mangel kava; e avre duj džan pala so bičhalel o sync app).

## 1. Ko kompjuteri

```
porumbel            # first run creates the settings file and prints its path
porumbel qr         # QR code + address for the phone
```

Mukh o program prik o firewall vaś e *private* rețele kana puchel o sistemo (port 8750).
Ušťar o panelo ko adresa printime ko start (`http://localhost:8750/?t=…`).

Na sigurno kaj sa si ko than? `porumbel doctor` kontrolil o folder, o port, e network adresa,
LegatorOCR thaj — le `--adb` — o telefono, thaj phenel so te sastares.

## 2. Alav jekh drom te bičhaves e fotografije

### ①a Wi-Fi, katar o browser le telefonosko (khanči te instalines)

Telefono thaj kompjuteri ko ista Wi-Fi (na jekh guest rețea so izolil e aparaturja). Skeniin o QR code, thab
*Choose photos*, alav e pagine. E nava ačhen, aj o session folder lel o vaxt le fotografisaripaskoro.
Lačho vaś ṭhikne pagine; vaś jekh sa kniga isteminen ② vaj ③.

### ①b Wi-Fi, jekh sync app bičhalel o camera folder (automatikano)

Sa app so šaj te uploadinel jekh folder ko WebDAV server:

* adresa: `http://COMPUTER-IP:8750/dav/` (o panelo sikavel e čačo adresa)
* istemalniko nav: sa; **parola: o token** katar o settings file
* folder so te bičhalel: o folder le Open Camera-ko; direkcija: **upload only**, na našar vaj mirror deletions;
  kerel pe nevo file-urja (vaj sako nesave minutura).
* i app trebul te sas mukhli te isteminel plain `http://` ko lokalo rețea.

E app-urja so uploadin angleder tela jekh temporar nav (`.tmp`, `.part`) thaj pala kava paruven o nav (`MOVE`) kamen vi.
*Na kontrolime ankhi le čačipnaske app — mangas te phenes so arakhes.*

### ② ADB (cable vaj Wi-Fi debugging) — majsigo

1. Instalin Android *platform-tools* (`adb`) thaj thov les ko `PATH` (vaj thov `adb_path`).
2. Ko telefono: Settings → About phone → thab *Build number* efta drom → Developer options → **USB debugging**.
3. Konektin o cable, primin e puchipe "Allow USB debugging?", pala kava `adb devices` trebul te sikavel `device`.
   (Android 11+: *Wireless debugging* le `adb pair` / `adb connect` kerel buti ando ista sar.)
4. `porumbel --adb` — vaj thov `adb = true` ando settings file. O angluno start mukhel e fotografije so
   si ankhi korkore (thov `--adb-all` te importines len); pala kava sako nevi fotografija kopiil pes sar
   Open Camera agorisardas te pišinel la.
5. Opcionalno: `adb_delete = true` našavel sako fotografija katar o telefono pala so e kopija sas kontrolime le baripasa.

### ③ Jekh folder ikerdo ando sync (Syncthing thaj avre)

1. Telefono: ažutin o folder le Open Camera-ko sar *send only* (Syncthing-Fork, sar misal).
2. Kompjuteri: primin les ando jekh folder, sar `~/Syncthing/OpenCamera`.
3. `porumbel --watch ~/Syncthing/OpenCamera` (e rig `watch = …` šaj te phirel but drom vaś but foldera).
   E file-urja so si ankhi sinkronuime (`.syncthing.*.tmp`, garade file-urja) na dikhen pes; jekh file kopiil pes kana lesko baripe
   thaj vaxt na paruven pes. Na ušťar `watch_move` vaś e receive-only foldera.

## 3. Fotografin

Dža maj dur; e pagine aven ando order. Kana ačhes vaś `session_gap` sekundurja (default 90) o folder si
kompleto thaj LegatorOCR ušťarel pes le leha. E majphurane sesiji ačhen ando `inbox/` thaj ando lista le paneloskiri.

## Starto le kompjuterosa

E ready-made file-urja si ando `contrib/`:

* **Windows:** `powershell -ExecutionPolicy Bypass -File contrib\windows-autostart.ps1 "C:\Tools\porumbel.exe"`
  (jekh logon task, bi admin hakaja) — vaj `Win+R` → `shell:startup` thaj thov odoj jekh shortcut.
* **Linux (systemd, pe istemalniko):** kopiin `contrib/porumbel.service` ko `~/.config/systemd/user/`, pala kava
  `systemctl --user enable --now porumbel` (o binary trebul te si ando `~/bin`; paruv `ExecStart` te na).
* **macOS:** kopiin `contrib/ro.trom.porumbel.plist` ko `~/Library/LaunchAgents/` (paruv o path), pala kava
  `launchctl load` lesko — vaj thov `porumbel` tela *System Settings → General → Login Items*.

## Problemi

| Simptomo | Kontrolin |
|---|---|
| O telefono na šaj te ušťarel e adresa | ista Wi-Fi? guest rețea? firewall prompt dino? `porumbel qr` sikavel e angluni adresa so arakhlas — te si but ko kompjuteri, isteminen odova katar e rețea le telefonosko |
| `401` / mangel parola | o token trebul te si jekh le kodoleha ando settings file |
| ADB: *phone not authorised* | primin e puchipe ko telefono; ćhin/thov palpale o cable |
| ADB: *no such file or directory* | `phone_dir` na si jekh le folderosa le Open Camera-ko |
| LegatorOCR na ušťarel pes, o folder ušťarel pes | thov `launch = /path/to/legatorocr-gui` (vaj thov les paše katar `porumbel`) |
| Jekh fotografija našti | lel pes samo `jpg, jpeg, png, tif, tiff, bmp` (`extensions`); dikh o log ando panelo |
| E fotografije so našarde irin pes / na irin pes | e primime fotografije ikerel pes pala nav+baripe: `porumbel forget` |
