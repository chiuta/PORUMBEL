# Adım adım kurulum

[English](SETUP.md) · [Română](SETUP.ro.md) · [Français](SETUP.fr.md) · [Italiano](SETUP.it.md) · [Español](SETUP.es.md) · [Português](SETUP.pt.md) · [Deutsch](SETUP.de.md) · [Magyar](SETUP.hu.md) · [Українська](SETUP.uk.md) · [Romani čhib](SETUP.rmy.md) · **Türkçe** · [Qırımtatarca](SETUP.crh.md) · [Русский](SETUP.ru.md) · [Српски](SETUP.sr.md) · [Slovenčina](SETUP.sk.md) · [Български](SETUP.bg.md) · [Hrvatski](SETUP.hr.md) · [Ελληνικά](SETUP.el.md) · [ייִדיש](SETUP.yi.md) · [Čeština](SETUP.cs.md) · [Polski](SETUP.pl.md) · [Հայերեն](SETUP.hy.md) · [Русиньскый язык](SETUP.rue.md) · [Shqip](SETUP.sq.md) · [Македонски](SETUP.mk.md) · [Esperanto](SETUP.eo.md) · [Latina](SETUP.la.md)

## 0. Telefonda: Open Camera

Open Camera, siz değiştirmedikçe fotoğraflarını `DCIM/OpenCamera` içinde tutar (Ayarlar → *Kaydetme konumu* öğesini arayın;
tam ifade sürümler arasında farklıdır). Kitap taraması için iki alışkanlık yardımcı olur:

* JPEG olarak, kameranın tam çözünürlüğünde, eşit ışıkta ve flaşsız çekin — LegatorOCR JPEG, PNG,
  TIFF ve BMP okur. Diğer biçimlerdeki fotoğraflar (WebP, HEIC, RAW/DNG) bilerek alınmaz.
* İsterseniz tarama işi için tek bir klasör kullanın (örn. `DCIM/Carti`). Sonra PORUMBEL'e nerede olduğunu söyleyin:
  `phone_dir = /sdcard/DCIM/Carti` (buna yalnızca ADB modunda gerek vardır; diğer ikisi eşitleme uygulamasının gönderdiğini izler).

## 1. Bilgisayarda

```
porumbel            # first run creates the settings file and prints its path
porumbel qr         # QR code + address for the phone
```

Sistem sorduğunda programın *özel* ağlarda güvenlik duvarından geçmesine izin verin (port 8750).
Paneli, başlangıçta yazdırılan adreste açın (`http://localhost:8750/?t=…`).

Her şeyin yerinde olduğundan emin değil misiniz? `porumbel doctor` klasörü, portu, ağ adresini,
LegatorOCR'u ve — `--adb` ile — telefonu denetler ve neyin düzeltileceğini söyler.

## 2. Fotoğrafları taşımanın bir yolunu seçin

### ①a Wi-Fi, telefonun tarayıcısından (kurulacak bir şey yok)

Telefon ve bilgisayar aynı Wi-Fi ağında (cihazları yalıtan bir misafir ağında değil). QR kodunu tarayın,
*Fotoğrafları seç* düğmesine dokunun, sayfaları seçin. Adlar korunur; böylece oturum klasörü çekim zamanını alır.
Bir avuç sayfa için iyidir; bütün bir kitap için ② veya ③ kullanın.

### ①b Wi-Fi, bir eşitleme uygulaması kamera klasörünü gönderir (otomatik)

Bir klasörü bir WebDAV sunucusuna yükleyebilen herhangi bir uygulama:

* adres: `http://COMPUTER-IP:8750/dav/` (panel tam adresi gösterir)
* kullanıcı adı: herhangi biri; **parola: ayar dosyasındaki belirteç (token)**
* gönderilecek klasör: Open Camera'nın klasörü; yön: **yalnızca yükleme**, silmeyin ve silmeleri yansıtmayın;
  yeni dosyalarda (veya birkaç dakikada bir) çalıştırın.
* uygulamanın yerel ağda düz `http://` kullanmasına izin verilmelidir.

Önce geçici bir adla (`.tmp`, `.part`) yükleyip sonra yeniden adlandıran (`MOVE`) uygulamalar da çalışır.
*Henüz gerçek bir uygulamayla doğrulanmadı — lütfen bulduklarınızı bildirin.*

### ② ADB (kablo veya Wi-Fi hata ayıklama) — en hızlısı

1. Android *platform-tools* (`adb`) kurun ve `PATH` içine koyun (veya `adb_path` ayarlayın).
2. Telefonda: Ayarlar → Telefon hakkında → *Derleme numarası*na yedi kez dokunun → Geliştirici seçenekleri → **USB hata ayıklama**.
3. Kabloyu bağlayın, "USB hata ayıklamaya izin verilsin mi?" istemini kabul edin, sonra `adb devices` çıktısında `device` görünmelidir.
   (Android 11+: `adb pair` / `adb connect` ile *Kablosuz hata ayıklama* da aynı şekilde çalışır.)
4. `porumbel --adb` — veya ayar dosyasına `adb = true` yazın. İlk çalıştırma, zaten var olan
   fotoğraflara dokunmaz (içe aktarmak için `--adb-all` ekleyin); bundan sonra her yeni fotoğraf, Open Camera
   yazmayı bitirir bitirmez kopyalanır.
5. İsteğe bağlı: `adb_delete = true`, kopya boyut bakımından doğrulandıktan sonra her fotoğrafı telefondan kaldırır.

### ③ Eşitlenen bir klasör (Syncthing ve benzerleri)

1. Telefon: Open Camera'nın klasörünü *yalnızca gönder* olarak paylaşın (örneğin Syncthing-Fork).
2. Bilgisayar: bir klasöre kabul edin, örn. `~/Syncthing/OpenCamera`.
3. `porumbel --watch ~/Syncthing/OpenCamera` (`watch = …` satırı birkaç klasör için tekrarlanabilir).
   Hâlâ eşitlenmekte olan dosyalar (`.syncthing.*.tmp`, gizli dosyalar) yok sayılır; bir dosya, boyutu
   ve zamanı değişmeyi bıraktığında kopyalanır. Yalnızca alan klasörlerde `watch_move` kapalı kalsın.

## 3. Çekin

Devam edin; sayfalar sırayla gelir. `session_gap` saniye (varsayılan 90) duraklarsanız klasör
tamamlanmış sayılır ve LegatorOCR onunla açılır. Önceki oturumlar `inbox/` içinde ve panelin listesinde kalır.

## Bilgisayarla birlikte başlatın

Hazır dosyalar `contrib/` içindedir:

* **Windows:** `powershell -ExecutionPolicy Bypass -File contrib\windows-autostart.ps1 "C:\Tools\porumbel.exe"`
  (oturum açma görevi, yönetici hakkı gerekmez) — veya `Win+R` → `shell:startup` ve oraya bir kısayol bırakın.
* **Linux (systemd, kullanıcı başına):** `contrib/porumbel.service` dosyasını `~/.config/systemd/user/` içine kopyalayın, sonra
  `systemctl --user enable --now porumbel` (ikili dosyanın `~/bin` içinde olması beklenir; aksi halde `ExecStart` değerini düzenleyin).
* **macOS:** `contrib/ro.trom.porumbel.plist` dosyasını `~/Library/LaunchAgents/` içine kopyalayın (yolu düzenleyin), sonra
  `launchctl load` ile yükleyin — veya `porumbel` uygulamasını *Sistem Ayarları → Genel → Oturum Açma Öğeleri* altına ekleyin.

## Sorun giderme

| Belirti | Denetleyin |
|---|---|
| Telefon adresi açamıyor | aynı Wi-Fi mi? misafir ağı mı? güvenlik duvarı istemi yanıtlandı mı? `porumbel qr` bulunan ilk adresi gösterir — bilgisayarda birkaç tane varsa telefonun ağındakini kullanın |
| `401` / parola soruluyor | belirteç, ayar dosyasındakiyle eşleşmelidir |
| ADB: *telefon yetkilendirilmedi* | telefondaki istemi kabul edin; kabloyu çıkarıp yeniden takın |
| ADB: *böyle bir dosya veya dizin yok* | `phone_dir`, Open Camera'nın klasörüyle eşleşmiyor |
| LegatorOCR açılmıyor, klasör açılıyor | `launch = /path/to/legatorocr-gui` ayarlayın (veya `porumbel` yanına koyun) |
| Bir fotoğraf eksik | yalnızca `jpg, jpeg, png, tif, tiff, bmp` alınır (`extensions`); paneldeki günlüğe bakın |
| Sildiğiniz fotoğraflar geri geliyor / gelmiyor | alınan fotoğraflar ad+boyut ile hatırlanır: `porumbel forget` |
