# Nastavení krok za krokem

[English](SETUP.md) · [Română](SETUP.ro.md) · [Français](SETUP.fr.md) · [Italiano](SETUP.it.md) · [Español](SETUP.es.md) · [Português](SETUP.pt.md) · [Deutsch](SETUP.de.md) · [Magyar](SETUP.hu.md) · [Українська](SETUP.uk.md) · [Romani čhib](SETUP.rmy.md) · [Türkçe](SETUP.tr.md) · [Qırımtatarca](SETUP.crh.md) · [Русский](SETUP.ru.md) · [Српски](SETUP.sr.md) · [Slovenčina](SETUP.sk.md) · [Български](SETUP.bg.md) · [Hrvatski](SETUP.hr.md) · [Ελληνικά](SETUP.el.md) · [ייִדיש](SETUP.yi.md) · **Čeština** · [Polski](SETUP.pl.md) · [Հայերեն](SETUP.hy.md) · [Русиньскый язык](SETUP.rue.md) · [Shqip](SETUP.sq.md) · [Македонски](SETUP.mk.md) · [Esperanto](SETUP.eo.md) · [Latina](SETUP.la.md)

## 0. Na telefonu: Open Camera

Open Camera ukládá fotky do `DCIM/OpenCamera`, pokud to nezměníte (Nastavení → hledejte *Umístění uložení*;
přesné znění se mezi verzemi liší). Při skenování knih pomáhají dva zvyky:

* Fotografujte jako JPEG v plném rozlišení fotoaparátu, při rovnoměrném světle a bez blesku — LegatorOCR čte JPEG, PNG,
  TIFF a BMP. Fotky v jiných formátech (WebP, HEIC, RAW/DNG) se záměrně nezpracovávají.
* Chcete-li, mějte pro skenovací práci jednu složku (např. `DCIM/Carti`). Pak PORUMBEL sdělte, kde je:
  `phone_dir = /sdcard/DCIM/Carti` (potřebuje to jen režim ADB; ostatní dva sledují, co pošle synchronizační aplikace).

## 1. Na počítači

```
porumbel            # first run creates the settings file and prints its path
porumbel qr         # QR code + address for the phone
```

Když se systém zeptá, povolte program ve firewallu pro *soukromé* sítě (port 8750).
Otevřete panel na adrese vypsané při spuštění (`http://localhost:8750/?t=…`).

Nejste si jisti, že je vše na místě? `porumbel doctor` zkontroluje složku, port, síťovou adresu,
LegatorOCR a — s `--adb` — telefon a řekne, co opravit.

## 2. Vyberte způsob přenosu fotek

### ①a Wi-Fi, z prohlížeče v telefonu (nic se neinstaluje)

Telefon a počítač ve stejné síti Wi-Fi (ne v hostovské síti, která izoluje zařízení). Naskenujte QR kód, klepněte na
*Vybrat fotky*, vyberte stránky. Názvy se zachovají, takže složka relace dostane čas pořízení.
Vhodné pro hrstku stránek; pro celou knihu použijte ② nebo ③.

### ①b Wi-Fi, synchronizační aplikace posílá složku fotoaparátu (automaticky)

Libovolná aplikace, která umí nahrát složku na server WebDAV:

* adresa: `http://COMPUTER-IP:8750/dav/` (přesnou adresu zobrazí panel)
* uživatelské jméno: cokoli; **heslo: token** ze souboru nastavení
* složka k odeslání: složka Open Camera; směr: **jen nahrávání**, nemazat ani nezrcadlit mazání;
  spouštět u nových souborů (nebo každých pár minut).
* aplikace musí mít povoleno používat prosté `http://` v místní síti.

Fungují i aplikace, které nejdřív nahrávají pod dočasným názvem (`.tmp`, `.part`) a poté přejmenují (`MOVE`).
*Se skutečnou aplikací zatím neověřeno — napište prosím, co zjistíte.*

### ② ADB (kabel nebo ladění přes Wi-Fi) — nejrychlejší

1. Nainstalujte Android *platform-tools* (`adb`) a dejte je do `PATH` (nebo nastavte `adb_path`).
2. V telefonu: Nastavení → O telefonu → sedmkrát klepněte na *Číslo sestavení* → Možnosti pro vývojáře → **Ladění přes USB**.
3. Připojte kabel, potvrďte dotaz „Povolit ladění přes USB?“ a pak `adb devices` musí ukázat `device`.
   (Android 11+: *Bezdrátové ladění* s `adb pair` / `adb connect` funguje stejně.)
4. `porumbel --adb` — nebo dejte `adb = true` do souboru nastavení. První spuštění nechá už existující
   fotky na pokoji (přidejte `--adb-all`, chcete-li je importovat); poté se každá nová fotka zkopíruje hned,
   jakmile ji Open Camera dopíše.
5. Volitelně: `adb_delete = true` odstraní každou fotku z telefonu poté, co byla kopie ověřena podle velikosti.

### ③ Složka udržovaná v synchronizaci (Syncthing a podobné)

1. Telefon: sdílejte složku Open Camera jako *jen odesílat* (například Syncthing-Fork).
2. Počítač: přijměte ji do složky, např. `~/Syncthing/OpenCamera`.
3. `porumbel --watch ~/Syncthing/OpenCamera` (řádek `watch = …` lze opakovat pro více složek).
   Soubory, které se ještě synchronizují (`.syncthing.*.tmp`, skryté soubory), se ignorují; soubor se zkopíruje, jakmile se
   jeho velikost a čas přestanou měnit. U složek jen pro příjem nechte `watch_move` vypnuté.

## 3. Fotografujte

Pokračujte; stránky přicházejí v pořadí. Když na `session_gap` sekund (výchozí 90) přestanete, složka je
kompletní a otevře se v ní LegatorOCR. Dřívější relace zůstávají v `inbox/` a v seznamu panelu.

## Spuštění s počítačem

Hotové soubory jsou v `contrib/`:

* **Windows:** `powershell -ExecutionPolicy Bypass -File contrib\windows-autostart.ps1 "C:\Tools\porumbel.exe"`
  (úloha při přihlášení, bez práv správce) — nebo `Win+R` → `shell:startup` a vložte tam zástupce.
* **Linux (systemd, na uživatele):** zkopírujte `contrib/porumbel.service` do `~/.config/systemd/user/`, pak
  `systemctl --user enable --now porumbel` (binárka se očekává v `~/bin`; jinak upravte `ExecStart`).
* **macOS:** zkopírujte `contrib/ro.trom.porumbel.plist` do `~/Library/LaunchAgents/` (upravte cestu), pak
  ho načtěte přes `launchctl load` — nebo přidejte `porumbel` v *Nastavení systému → Obecné → Položky při přihlášení*.

## Potíže

| Příznak | Zkontrolujte |
|---|---|
| Telefon neotevře adresu | stejná Wi-Fi? hostovská síť? odpovězeno na dotaz firewallu? `porumbel qr` ukáže první nalezenou adresu — pokud jich má počítač víc, použijte tu v síti telefonu |
| `401` / žádost o heslo | token musí odpovídat tokenu v souboru nastavení |
| ADB: *phone not authorised* | potvrďte dotaz v telefonu; odpojte/připojte kabel |
| ADB: *no such file or directory* | `phone_dir` neodpovídá složce Open Camera |
| LegatorOCR se neotevře, složka ano | nastavte `launch = /path/to/legatorocr-gui` (nebo ho dejte vedle `porumbel`) |
| Chybí fotka | přijímá se jen `jpg, jpeg, png, tif, tiff, bmp` (`extensions`); viz záznam v panelu |
| Smazané fotky se vrací / nevracejí | přijaté fotky se pamatují podle jména+velikosti: `porumbel forget` |
