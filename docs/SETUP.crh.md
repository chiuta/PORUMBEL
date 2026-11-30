# Qurulım, adım-adım

[English](SETUP.md) · [Română](SETUP.ro.md) · [Français](SETUP.fr.md) · [Italiano](SETUP.it.md) · [Español](SETUP.es.md) · [Português](SETUP.pt.md) · [Deutsch](SETUP.de.md) · [Magyar](SETUP.hu.md) · [Українська](SETUP.uk.md) · [Romani čhib](SETUP.rmy.md) · [Türkçe](SETUP.tr.md) · **Qırımtatarca** · [Русский](SETUP.ru.md) · [Српски](SETUP.sr.md) · [Slovenčina](SETUP.sk.md) · [Български](SETUP.bg.md) · [Hrvatski](SETUP.hr.md) · [Ελληνικά](SETUP.el.md) · [ייִדיש](SETUP.yi.md) · [Čeština](SETUP.cs.md) · [Polski](SETUP.pl.md) · [Հայերեն](SETUP.hy.md) · [Русиньскый язык](SETUP.rue.md) · [Shqip](SETUP.sq.md) · [Македонски](SETUP.mk.md) · [Esperanto](SETUP.eo.md) · [Latina](SETUP.la.md)

## 0. Telefonda: Open Camera

Open Camera fotoñıznı, özgertmesañız, `DCIM/OpenCamera` içinde saqlay (Settings → *Save location* ara;
tam söz versiyalar arasında farqlı). Kitap taramaq içün eki adet fayda bere:

* Kameranıñ tam çözünürlığinde JPEG olaraq çek, tekis yaruq ile ve flaşsız — LegatorOCR JPEG, PNG,
  TIFF ve BMP oqıy. Ğayrı formattaki fotolar (WebP, HEIC, RAW/DNG) maqsadlı surette alınmay.
* Tarama işi içün bir papka tutmaq isteseñiz, tutıñız (meselâ `DCIM/Carti`). Soñra PORUMBEL'ğa onıñ nerede olğanını ayt:
  `phone_dir = /sdcard/DCIM/Carti` (bunı yalıñız ADB rejimi talap ete; ekilerisi sinhronizatsiya ilâvesi neni yibergen bolsa onı ketke).

## 1. Kompyuterde

```
porumbel            # first run creates the settings file and prints its path
porumbel qr         # QR code + address for the phone
```

Sistema sorağanda programmağa *hususiy* tarmaqlar içün firewall'dan keçmege ruhsat ber (port 8750).
Panelni başlanğanda yazdırılğan adreste aç (`http://localhost:8750/?t=…`).

Er şeyniñ yerinde olğanına emin degilsiñiz? `porumbel doctor` papkanı, portnı, tarmaq adresini,
LegatorOCR'nı ve — `--adb` ile — telefonnı tekşere ve neniñ tüzetilmesi kerek olğanını ayta.

## 2. Fotolarnı taşımaq yolunı saylañ

### ①a Wi-Fi, telefonnıñ brauzerinden (hiç bir şey qurmaq kerek degil)

Telefon ve kompyuter aynı Wi-Fi'da (cihazlarnı ayırğan qonaq tarmağında degil). QR kodnı tara, *Choose photos*
üzerine bas, saifelerni sayla. Adlar saqlana, bunıñ içün oturım papkası çekim vaqtını ala.
Bir qaç saife içün yahşı; tam kitap içün ② yaki ③ qullan.

### ①b Wi-Fi, sinhronizatsiya ilâvesi kamera papkasını yibere (avtomatik)

Papkanı WebDAV serverge yükley bilgen er hangi ilâve:

* adres: `http://COMPUTER-IP:8750/dav/` (panel tam adresni köstere)
* qullanıcı adı: er şey; **parol: sazlamalar dosyesindeki token**
* yibere cek papka: Open Camera'nıñ papkası; yönelişi: **yalıñız yükleme**, silmelerni aks ettirme;
  yañı dosyelerde (yaki er qaç daqqada bir) çalıştır.
* ilâvege yerli tarmaqta oddiy `http://` qullanmağa ruhsat berilgen olmalı.

Evel muvaqqat ad ile yükleyip (`.tmp`, `.part`), soñra adını almaştırğan (`MOVE`) ilâvelerde de çalışa.
*Aqiqiy bir ilâve ile daha tekşerilmegen — tapqanıñıznı lütfen bildiriñiz.*

### ② ADB (kabel yaki Wi-Fi debugging) — eñ tez

1. Android *platform-tools* (`adb`) qur ve onı `PATH` içine qoy (yaki `adb_path` sazla).
2. Telefonda: Settings → About phone → *Build number*'a yedi kere bas → Developer options → **USB debugging**.
3. Kabelni tak, “Allow USB debugging?” soruvını qabul et, soñra `adb devices` `device` köstermeli.
   (Android 11+: `adb pair` / `adb connect` ile *Wireless debugging* de aynı yolda çalışa.)
4. `porumbel --adb` — yaki sazlamalar dosyesine `adb = true` yaz. İlk çalıştıruv evelden bar olğan fotolarnı
   eli tutmay (olarnı içeri almaq içün `--adb-all` qoş); soñra er yañı foto Open Camera yazmanı
   bitirgenden soñ derhal köçürile.
5. İhtiyariy: `adb_delete = true` köçürmeniñ ölçüsi ile tasdıqlanğanından soñ er fotoğrafnı telefondan sile.

### ③ Sinhron tutulğan papka (Syncthing ve ögdaşları)

1. Telefon: Open Camera'nıñ papkasını *send only* olaraq paylaş (meselâ Syncthing-Fork).
2. Kompyuter: onı bir papkağa qabul et, meselâ `~/Syncthing/OpenCamera`.
3. `porumbel --watch ~/Syncthing/OpenCamera` (`watch = …` satırı birneçe papka içün tekrarlana bile).
   Daha sinhronlanıp turğan dosyeler (`.syncthing.*.tmp`, gizli dosyeler) közden qaçırıla; dosye ölçüsi
   ve vaqtı özgermeyip toqtağanda köçürile. Yalıñız-qabul papkalar içün `watch_move`'nı öçürilgen qaldır.

## 3. Çek

Devam et; saifeler sıra ile kele. `session_gap` sekund (kökten 90) toqtağanıñızda, papka
tamamlanğan sayıla ve LegatorOCR onı ile açıla. Evelki oturımlar `inbox/` içinde ve panelniñ cedvelinde qala.

## Kompyuter ile bile başla

Azır dosyeler `contrib/` içinde:

* **Windows:** `powershell -ExecutionPolicy Bypass -File contrib\windows-autostart.ps1 "C:\Tools\porumbel.exe"`
  (kirüv vazifesi, admin aqları kerek degil) — yaki `Win+R` → `shell:startup` ve oraya bir yorlıq taşla.
* **Linux (systemd, qullanıcı başına):** `contrib/porumbel.service`'ni `~/.config/systemd/user/` içine köçür, soñra
  `systemctl --user enable --now porumbel` (ikilik dosye `~/bin` içinde beklene; aksi alda `ExecStart`'nı tüzet).
* **macOS:** `contrib/ro.trom.porumbel.plist`'ni `~/Library/LaunchAgents/` içine köçür (yolnı tüzet), soñra
  `launchctl load` ile yükle — yaki `porumbel`'nı *System Settings → General → Login Items* altına qoş.

## Muammalar

| Alâmet | Tekşer |
|---|---|
| Telefon adresni aça almay | aynı Wi-Fi? qonaq tarmağı? firewall soruvına cevap berildi mi? `porumbel qr` tapılğan ilk adresni köstere — kompyuterde birneçesi olsa, telefonnıñ tarmağındakisini qullan |
| `401` / parol soralğan | token sazlamalar dosyesindeki ile tüşmeli |
| ADB: *phone not authorised* | telefondaki soruvnı qabul et; kabelni çıqarıp tekrar tak |
| ADB: *no such file or directory* | `phone_dir` Open Camera'nıñ papkası ile tüşmey |
| LegatorOCR açılmay, papka açıla | `launch = /path/to/legatorocr-gui` sazla (yaki onı `porumbel`'nıñ yanına qoy) |
| Foto yoq | yalıñız `jpg, jpeg, png, tif, tiff, bmp` alına (`extensions`); paneldeki jurnalğa bak |
| Sildigiñiz fotolar qaytalar / qaytmaylar | qabul etilgen fotolar ad+ölçü ile yadlanalar: `porumbel forget` |
