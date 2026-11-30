# Інсталация, крок за кроком

[English](SETUP.md) · [Română](SETUP.ro.md) · [Français](SETUP.fr.md) · [Italiano](SETUP.it.md) · [Español](SETUP.es.md) · [Português](SETUP.pt.md) · [Deutsch](SETUP.de.md) · [Magyar](SETUP.hu.md) · [Українська](SETUP.uk.md) · [Romani čhib](SETUP.rmy.md) · [Türkçe](SETUP.tr.md) · [Qırımtatarca](SETUP.crh.md) · [Русский](SETUP.ru.md) · [Српски](SETUP.sr.md) · [Slovenčina](SETUP.sk.md) · [Български](SETUP.bg.md) · [Hrvatski](SETUP.hr.md) · [Ελληνικά](SETUP.el.md) · [ייִדיש](SETUP.yi.md) · [Čeština](SETUP.cs.md) · [Polski](SETUP.pl.md) · [Հայերեն](SETUP.hy.md) · **Русиньскый язык** · [Shqip](SETUP.sq.md) · [Македонски](SETUP.mk.md) · [Esperanto](SETUP.eo.md) · [Latina](SETUP.la.md)

## 0. На телефону: Open Camera

Open Camera складує слики у `DCIM/OpenCamera`, окрем кед то змінице (Settings → глєдайце *Save location*;
точна формулациа ше розликує по верзиї). Дві звичайносци помагаю при скенованю книжкох:

* Знїмай як JPEG у пуней розличносци камери, зоз рувним сьвитлом и без блїску — LegatorOCR чита JPEG, PNG,
  TIFF и BMP. Слики у иншых форматох (WebP, HEIC, RAW/DNG) ше нарочно не берю.
* Кед хцеш, дзержи єден фолдер за роботу скенованя (пр. `DCIM/Carti`). Потим PORUMBEL-у повидз, дзе є:
  `phone_dir = /sdcard/DCIM/Carti` (потребне лєм у ADB режиму; други два слїдза цо шли апликация за синхронизацию).

## 1. На компютеру

```
porumbel            # first run creates the settings file and prints its path
porumbel qr         # QR code + address for the phone
```

Дозволце програму прейґ firewall-у за *приватни* мрежи, кед то систем пита (port 8750).
Отвор панел на адреси, хтора ше выпише при старту (`http://localhost:8750/?t=…`).

Нє сце певни же вшитко є на своїм месце? `porumbel doctor` провиря фолдер, port, мрежову адресу,
LegatorOCR и — зоз `--adb` — телефон, и гвари цо справиц.

## 2. Вибери способ преношеня слики

### ①a Wi-Fi, з прегляднїка на телефону (нїч нє треба инсталовац)

Телефон и компютер на истей Wi-Fi мрежи (нє ґосцинска мрежа, хтора ізолує уредзеня). Скенуй QR код, прицісни
*Choose photos*, вибери старонки. Мена ше задзержую, так же фолдер сесиї достава час знїманя.
Добре за векшу руку старонкох; за цалу книжку хасноц ② або ③.

### ①b Wi-Fi, апликация за синхронизацию шлє фолдер камери (автоматично)

Каждо апликация, хтора може отпрэмац фолдер на WebDAV сервер:

* адреса: `http://COMPUTER-IP:8750/dav/` (панел покаже точну адресу)
* мено кориснїка: било яке; **лозинка: token** з датотеки наставох
* фолдер за шлянє: фолдер Open Camera; напрям: **лєм отпрэмане**, нє вимазовац и нє огледало вимазаньох;
  пущай на нових датотекох (або кажди пар минутох).
* апликация мусі мац дозволене хасновац чисте `http://` на локалней мрежи.

Апликациї, хтори найперше отпрэму под привременим меном (`.tmp`, `.part`) а потим преименую (`MOVE`), теж роблю.
*Єшці нє провирене зоз правоу апликацию — приявце, цо сце найшли.*

### ② ADB (кабел або Wi-Fi debugging) — найшвидше

1. Инсталуй Android *platform-tools* (`adb`) и дай го до `PATH` (або наставь `adb_path`).
2. На телефону: Settings → About phone → седемраз прицісни *Build number* → Developer options → **USB debugging**.
3. Вежи кабел, прими питанє "Allow USB debugging?", потим `adb devices` муші покажац `device`.
   (Android 11+: *Wireless debugging* зоз `adb pair` / `adb connect` робі на тот самим способ.)
4. `porumbel --adb` — або наставь `adb = true` у датотеки наставох. При першим старту уж постоячи слики
   ше нє дотикаю (додай `--adb-all` жебы ше їх імпортовало); потим ше кажда нова слика копирує,
   кед ю Open Camera закончи писац.
5. Опцийно: `adb_delete = true` вимазує кажду слику з телефона по тим, як ше копию провири по велькосци.

### ③ Фолдер дзержани у синхронизациї (Syncthing и подобне)

1. Телефон: подзел фолдер Open Camera як *send only* (пр. Syncthing-Fork).
2. Компютер: прими го до фолдера, пр. `~/Syncthing/OpenCamera`.
3. `porumbel --watch ~/Syncthing/OpenCamera` (ряд `watch = …` мож поновиц за вецей фолдери).
   Датотеки, хтори ше єшци синхронизую (`.syncthing.*.tmp`, скрити датотеки), ше ігноруя; датотека ше копирує
   кед ше єй велькосц и час перестаню мењац. За фолдери лєм за прийом нє уключуй `watch_move`.

## 3. Знїмай

Роб далєй; старонки приходза по реду. Кед паузуєш `session_gap` секунд (по змоучаню 90), фолдер є
цали и LegatorOCR ше отвера зоз нїм. Предходни сесиї остаю у `inbox/` и у списку на панелу.

## Старт зоз компютером

Готови датотеки суть у `contrib/`:

* **Windows:** `powershell -ExecutionPolicy Bypass -File contrib\windows-autostart.ps1 "C:\Tools\porumbel.exe"`
  (задача при приявеню, без админ правох) — або `Win+R` → `shell:startup` и дай там скратенє.
* **Linux (systemd, по кориснїку):** копируй `contrib/porumbel.service` до `~/.config/systemd/user/`, потим
  `systemctl --user enable --now porumbel` (бинарка ше чека у `~/bin`; инак зміни `ExecStart`).
* **macOS:** копируй `contrib/ro.trom.porumbel.plist` до `~/Library/LaunchAgents/` (зміни путь), потим
  `launchctl load` — або додай `porumbel` под *System Settings → General → Login Items*.

## Проблеми

| Симптом | Провер |
|---|---|
| Телефон не може отворц адресу | та ама Wi-Fi? ґосцинска мрежа? одвит на firewall питанє? `porumbel qr` покаже першу найдзену адресу — кед компютер ма вецей, хасноц тоту на мрежи телефона |
| `401` / питаня лозинки | token мусі одвитовац тому у датотеки наставох |
| ADB: *phone not authorised* | прими питанє на телефону; витаргни/вежи знова |
| ADB: *no such file or directory* | `phone_dir` нє одвитує фолдеру Open Camera |
| LegatorOCR ше не отвера, фолдер ше отвера | наставь `launch = /path/to/legatorocr-gui` (або дай го коло `porumbel`) |
| Хибя єдна слика | беру ше лєм `jpg, jpeg, png, tif, tiff, bmp` (`extensions`); позри лоґ на панелу |
| Слики, хтори сце вимазали, ше враца / не враца | прияти слики ше памета по мену+велькосци: `porumbel forget` |
