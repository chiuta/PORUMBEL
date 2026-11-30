# Agordo, paŝo post paŝo

[English](SETUP.md) · [Română](SETUP.ro.md) · [Français](SETUP.fr.md) · [Italiano](SETUP.it.md) · [Español](SETUP.es.md) · [Português](SETUP.pt.md) · [Deutsch](SETUP.de.md) · [Magyar](SETUP.hu.md) · [Українська](SETUP.uk.md) · [Romani čhib](SETUP.rmy.md) · [Türkçe](SETUP.tr.md) · [Qırımtatarca](SETUP.crh.md) · [Русский](SETUP.ru.md) · [Српски](SETUP.sr.md) · [Slovenčina](SETUP.sk.md) · [Български](SETUP.bg.md) · [Hrvatski](SETUP.hr.md) · [Ελληνικά](SETUP.el.md) · [ייִדיש](SETUP.yi.md) · [Čeština](SETUP.cs.md) · [Polski](SETUP.pl.md) · [Հայերեն](SETUP.hy.md) · [Русиньскый язык](SETUP.rue.md) · [Shqip](SETUP.sq.md) · [Македонски](SETUP.mk.md) · **Esperanto** · [Latina](SETUP.la.md)

## 0. Sur la telefono: Open Camera

Open Camera konservas siajn fotojn en `DCIM/OpenCamera`, krom se vi ŝanĝas tion (Settings → serĉu *Save location*;
la preciza vortumo malsamas inter versioj). Du kutimoj helpas por skanado de libroj:

* Fotu kiel JPEG je la plena distingivo de la kamerao, kun egala lumo kaj sen ekbrilo — LegatorOCR legas JPEG, PNG,
  TIFF kaj BMP. Fotoj en aliaj formatoj (WebP, HEIC, RAW/DNG) estas intence ne prenataj.
* Tenu unu dosierujon por la skana tasko, se vi volas (ekz. `DCIM/Carti`). Poste diru al PORUMBEL, kie ĝi estas:
  `phone_dir = /sdcard/DCIM/Carti` (nur la ADB-reĝimo bezonas tion; la aliaj du sekvas tion, kion sendas la sinkroniga apo).

## 1. Sur la komputilo

```
porumbel            # first run creates the settings file and prints its path
porumbel qr         # QR code + address for the phone
```

Permesu la programon tra la fajroŝirmilo por *privataj* retoj, kiam la sistemo demandas (pordo 8750).
Malfermu la panelon ĉe la adreso presita je la starto (`http://localhost:8750/?t=…`).

Ĉu vi ne certas, ke ĉio estas ĝusta? `porumbel doctor` kontrolas la dosierujon, la pordon, la retan adreson,
LegatorOCR kaj — kun `--adb` — la telefonon, kaj diras, kio riparindas.

## 2. Elektu manieron por movi la fotojn

### ①a Wi-Fi, el la retumilo de la telefono (nenio instalenda)

Telefono kaj komputilo en la sama Wi-Fi (ne gasta reto, kiu izolas aparatojn). Skanu la QR-kodon, tuŝu
*Choose photos*, elektu la paĝojn. Nomoj estas konservataj, do la sesia dosierujo ricevas la foto-tempon.
Bone por manpleno da paĝoj; por tuta libro uzu ② aŭ ③.

### ①b Wi-Fi, sinkroniga apo puŝas la kameran dosierujon (aŭtomate)

Ajna apo, kiu povas alŝuti dosierujon al WebDAV-servilo:

* adreso: `http://COMPUTER-IP:8750/dav/` (la panelo montras la precizan adreson)
* uzantnomo: io ajn; **pasvorto: la ĵetono (token)** el la agorda dosiero
* dosierujo sendota: la dosierujo de Open Camera; direkto: **nur alŝuto**, ne forigu nek spegulu forigojn;
  rulu je novaj dosieroj (aŭ ĉiujn kelkajn minutojn).
* la apo devas esti permesata uzi simplan `http://` en la loka reto.

Apoj, kiuj unue alŝutas sub provizora nomo (`.tmp`, `.part`) kaj poste renomas (`MOVE`), ankaŭ funkcias.
*Ankoraŭ ne kontrolite per reala apo — bonvolu raporti, kion vi trovas.*

### ② ADB (kablo aŭ Wi-Fi-senararigo) — plej rapida

1. Instalu Android *platform-tools* (`adb`) kaj metu ĝin en la `PATH` (aŭ agordu `adb_path`).
2. Sur la telefono: Settings → About phone → tuŝu *Build number* sep fojojn → Developer options → **USB debugging**.
3. Konektu la kablon, akceptu la peton "Allow USB debugging?", poste `adb devices` devas montri `device`.
   (Android 11+: *Wireless debugging* kun `adb pair` / `adb connect` funkcias same.)
4. `porumbel --adb` — aŭ metu `adb = true` en la agordan dosieron. La unua ruligo lasas la jam
   ekzistantajn fotojn trankvilaj (aldonu `--adb-all` por importi ilin); poste ĉiu nova foto estas kopiata tuj kiam
   Open Camera finis skribi ĝin.
5. Laŭvole: `adb_delete = true` forigas ĉiun foton de la telefono post kiam la kopio estis kontrolita laŭ grandeco.

### ③ Dosierujo konservata sinkrone (Syncthing kaj similaj)

1. Telefono: dividu la dosierujon de Open Camera kiel *send only* (ekzemple Syncthing-Fork).
2. Komputilo: akceptu ĝin en dosierujon, ekz. `~/Syncthing/OpenCamera`.
3. `porumbel --watch ~/Syncthing/OpenCamera` (la linio `watch = …` povas esti ripetata por pluraj dosierujoj).
   Dosieroj ankoraŭ sinkroniĝantaj (`.syncthing.*.tmp`, kaŝitaj dosieroj) estas ignorataj; dosiero estas kopiata kiam ĝia grandeco
   kaj tempo ĉesas ŝanĝiĝi. Lasu `watch_move` malŝaltita por nur-ricevaj dosierujoj.

## 3. Fotado

Daŭrigu; paĝoj alvenas laŭorde. Kiam vi paŭzas dum `session_gap` sekundoj (defaŭlte 90), la dosierujo estas
kompleta kaj LegatorOCR malfermiĝas kun ĝi. Pli fruaj sesioj restas en `inbox/` kaj en la listo de la panelo.

## Starti kun la komputilo

Pretaj dosieroj estas en `contrib/`:

* **Windows:** `powershell -ExecutionPolicy Bypass -File contrib\windows-autostart.ps1 "C:\Tools\porumbel.exe"`
  (ensaluta tasko, sen administrantaj rajtoj) — aŭ `Win+R` → `shell:startup` kaj demetu tie ŝparvojon.
* **Linux (systemd, por uzanto):** kopiu `contrib/porumbel.service` al `~/.config/systemd/user/`, poste
  `systemctl --user enable --now porumbel` (la binaro estas atendata en `~/bin`; alie redaktu `ExecStart`).
* **macOS:** kopiu `contrib/ro.trom.porumbel.plist` al `~/Library/LaunchAgents/` (redaktu la vojon), poste
  `launchctl load` ĝin — aŭ aldonu `porumbel` sub *System Settings → General → Login Items*.

## Problemoj

| Simptomo | Kontrolu |
|---|---|
| La telefono ne povas malfermi la adreson | sama Wi-Fi? gasta reto? ĉu la fajroŝirmila peto estis respondita? `porumbel qr` montras la unuan trovitan adreson — se la komputilo havas plurajn, uzu tiun en la reto de la telefono |
| `401` / pasvorto petata | la ĵetono devas kongrui kun tiu en la agorda dosiero |
| ADB: *phone not authorised* | akceptu la peton sur la telefono; malkonektu/rekonektu |
| ADB: *no such file or directory* | `phone_dir` ne kongruas kun la dosierujo de Open Camera |
| LegatorOCR ne malfermiĝas, la dosierujo jes | agordu `launch = /path/to/legatorocr-gui` (aŭ metu ĝin apud `porumbel`) |
| Foto mankas | nur `jpg, jpeg, png, tif, tiff, bmp` estas prenataj (`extensions`); vidu la protokolon en la panelo |
| Fotoj, kiujn vi forigis, revenas / ne revenas | ricevitaj fotoj estas memorataj laŭ nomo+grandeco: `porumbel forget` |
