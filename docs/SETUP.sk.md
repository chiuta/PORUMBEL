# Nastavenie krok za krokom

[English](SETUP.md) · [Română](SETUP.ro.md) · [Français](SETUP.fr.md) · [Italiano](SETUP.it.md) · [Español](SETUP.es.md) · [Português](SETUP.pt.md) · [Deutsch](SETUP.de.md) · [Magyar](SETUP.hu.md) · [Українська](SETUP.uk.md) · [Romani čhib](SETUP.rmy.md) · [Türkçe](SETUP.tr.md) · [Qırımtatarca](SETUP.crh.md) · [Русский](SETUP.ru.md) · [Српски](SETUP.sr.md) · **Slovenčina** · [Български](SETUP.bg.md) · [Hrvatski](SETUP.hr.md) · [Ελληνικά](SETUP.el.md) · [ייִדיש](SETUP.yi.md) · [Čeština](SETUP.cs.md) · [Polski](SETUP.pl.md) · [Հայերեն](SETUP.hy.md) · [Русиньскый язык](SETUP.rue.md) · [Shqip](SETUP.sq.md) · [Македонски](SETUP.mk.md) · [Esperanto](SETUP.eo.md) · [Latina](SETUP.la.md)

## 0. V telefóne: Open Camera

Open Camera ukladá svoje fotografie do `DCIM/OpenCamera`, pokiaľ to nezmeníte (Nastavenia → hľadajte *Save location*;
presné znenie sa medzi verziami líši). Pri skenovaní kníh pomáhajú dva zvyky:

* Fotografujte ako JPEG v plnom rozlíšení fotoaparátu, s rovnomerným svetlom a bez blesku — LegatorOCR číta JPEG, PNG,
  TIFF a BMP. Fotografie v iných formátoch (WebP, HEIC, RAW/DNG) sa zámerne nevyberajú.
* Ak chcete, majte jeden priečinok pre skenovaciu úlohu (napr. `DCIM/Carti`). Potom povedzte PORUMBEL, kde je:
  `phone_dir = /sdcard/DCIM/Carti` (iba režim ADB to potrebuje; ostatné dva režimy sledujú to, čo pošle synchronizačná aplikácia).

## 1. V počítači

```
porumbel            # first run creates the settings file and prints its path
porumbel qr         # QR code + address for the phone
```

Keď sa systém spýta, povoľte program cez firewall pre *súkromné* siete (port 8750).
Otvorte panel na adrese vypísanej pri štarte (`http://localhost:8750/?t=…`).

Nie ste si istí, či je všetko na mieste? `porumbel doctor` skontroluje priečinok, port, sieťovú adresu,
LegatorOCR a — s `--adb` — telefón a povie, čo opraviť.

## 2. Vyberte spôsob prenosu fotografií

### ①a Wi-Fi, z prehliadača telefónu (nič sa neinštaluje)

Telefón a počítač v rovnakej sieti Wi-Fi (nie v hosťovskej sieti, ktorá izoluje zariadenia). Naskenujte QR kód, klepnite na
*Choose photos* a vyberte strany. Názvy sa zachovajú, takže priečinok relácie dostane čas fotografovania.
Vhodné pre hŕstku strán; pre celú knihu použite ② alebo ③.

### ①b Wi-Fi, synchronizačná aplikácia posiela priečinok fotoaparátu (automaticky)

Akákoľvek aplikácia, ktorá vie nahrať priečinok na server WebDAV:

* adresa: `http://COMPUTER-IP:8750/dav/` (panel zobrazí presnú adresu)
* používateľské meno: ľubovoľné; **heslo: token** zo súboru nastavení
* priečinok na odoslanie: priečinok Open Camera; smer: **iba nahrávanie**, nemazať ani nezrkadliť mazanie;
  spustiť pri nových súboroch (alebo každých pár minút).
* aplikácia musí mať povolené používať obyčajné `http://` v lokálnej sieti.

Fungujú aj aplikácie, ktoré najprv nahrávajú pod dočasným názvom (`.tmp`, `.part`) a potom premenujú (`MOVE`).
*Zatiaľ neoverené so skutočnou aplikáciou — prosím, nahláste, čo zistíte.*

### ② ADB (kábel alebo ladenie cez Wi-Fi) — najrýchlejšie

1. Nainštalujte Android *platform-tools* (`adb`) a pridajte ich do `PATH` (alebo nastavte `adb_path`).
2. V telefóne: Nastavenia → O telefóne → sedemkrát klepnite na *Build number* → Možnosti vývojára → **USB debugging**.
3. Pripojte kábel, potvrďte výzvu „Allow USB debugging?“, potom `adb devices` musí zobraziť `device`.
   (Android 11+: *Wireless debugging* s `adb pair` / `adb connect` funguje rovnako.)
4. `porumbel --adb` — alebo dajte `adb = true` do súboru nastavení. Pri prvom spustení sa fotografie, ktoré
   už existujú, ponechajú tak (pridajte `--adb-all`, aby sa importovali); potom sa každá nová fotografia skopíruje hneď,
   ako Open Camera dokončí jej zápis.
5. Voliteľné: `adb_delete = true` odstráni každú fotografiu z telefónu po overení kópie podľa veľkosti.

### ③ Priečinok udržiavaný v synchronizácii (Syncthing a podobné)

1. Telefón: zdieľajte priečinok Open Camera ako *send only* (napríklad Syncthing-Fork).
2. Počítač: prijmite ho do priečinka, napr. `~/Syncthing/OpenCamera`.
3. `porumbel --watch ~/Syncthing/OpenCamera` (riadok `watch = …` sa môže opakovať pre viac priečinkov).
   Súbory, ktoré sa ešte synchronizujú (`.syncthing.*.tmp`, skryté súbory), sa ignorujú; súbor sa skopíruje, keď sa jeho veľkosť
   a čas prestanú meniť. Pri priečinkoch len na príjem nechajte `watch_move` vypnuté.

## 3. Fotografujte

Pokračujte; strany prichádzajú v poradí. Keď sa zastavíte na `session_gap` sekúnd (predvolene 90), priečinok je
kompletný a otvorí sa v ňom LegatorOCR. Skoršie relácie zostávajú v `inbox/` a v zozname panela.

## Spustenie s počítačom

Hotové súbory sú v `contrib/`:

* **Windows:** `powershell -ExecutionPolicy Bypass -File contrib\windows-autostart.ps1 "C:\Tools\porumbel.exe"`
  (úloha pri prihlásení, bez práv správcu) — alebo `Win+R` → `shell:startup` a vložte tam odkaz.
* **Linux (systemd, pre používateľa):** skopírujte `contrib/porumbel.service` do `~/.config/systemd/user/`, potom
  `systemctl --user enable --now porumbel` (binárny súbor sa očakáva v `~/bin`; inak upravte `ExecStart`).
* **macOS:** skopírujte `contrib/ro.trom.porumbel.plist` do `~/Library/LaunchAgents/` (upravte cestu), potom
  ho načítajte cez `launchctl load` — alebo pridajte `porumbel` v *System Settings → General → Login Items*.

## Problémy

| Príznak | Čo skontrolovať |
|---|---|
| Telefón nevie otvoriť adresu | rovnaká sieť Wi-Fi? hosťovská sieť? odpovedali ste na výzvu firewallu? `porumbel qr` zobrazí prvú nájdenú adresu — ak má počítač viac adries, použite tú v sieti telefónu |
| `401` / pýta sa heslo | token musí zodpovedať tomu v súbore nastavení |
| ADB: *phone not authorised* | potvrďte výzvu v telefóne; odpojte/znovu pripojte |
| ADB: *no such file or directory* | `phone_dir` nezodpovedá priečinku Open Camera |
| LegatorOCR sa neotvorí, priečinok áno | nastavte `launch = /path/to/legatorocr-gui` (alebo ho dajte vedľa `porumbel`) |
| Chýba fotografia | preberajú sa iba `jpg, jpeg, png, tif, tiff, bmp` (`extensions`); pozrite si záznam v paneli |
| Vymazané fotografie sa vrátia / nevrátia | prijaté fotografie sa pamätajú podľa názvu+veľkosti: `porumbel forget` |
