# PORUMBEL

<p align="center"><img src="docs/img/panel-en.png" alt="Tabula PORUMBEL" width="320"></p>

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · **Latina**

*Porumbel* Romanice significat „columba” — columba tabellaria pro tuis imaginibus scrutatis.

Imagines, quas **Open Camera** in telephono tuo capis, **sponte** in plicam (folder) in
computatro tuo reponit, unam subplicam pro unaquaque sessione photographandi, et omnem sessionem perfectam aperit in
**[LegatorOCR](https://github.com/chiuta/LegatorOCR)** (divisio → rectificatio inclinationis → decurtatio → PDF cum OCR).

Unum parvum programma, **sine bibliothecis (crates) alienis**, pro Windows / macOS / Linux. Trade-free: sine ratione, sine nube,
nihil rete tuum relinquit.

```
 phone (Open Camera)                       computer
 ┌──────────────┐   ① Wi-Fi: WebDAV / upload page ─┐
 │ DCIM/Open…   │   ② USB or Wi-Fi: adb            ├─► PORUMBEL ─► inbox/2026-11-14_13-55-01/ ─► LegatorOCR
 └──────────────┘   ③ synced folder (Syncthing…)  ─┘            (one folder per session)
```

## Initium celere

1. Semel `porumbel` curre. Plicam configurationis suae creat (via imprimitur) cum tessera accessus fortuita
   et servitorem localem incipit. LegatorOCR sponte invenitur, si `legatorocr-gui` iuxta
   PORUMBEL vel in `PATH` situm est (aliter `launch =` statue).
2. Elige **unam** viam ad imagines transferendas (omnes tres simul operari possunt):

   | | Quomodo | Quid in telephono requiratur | Aptum ad |
   |---|---|---|---|
   | ① **Wi-Fi** | `porumbel qr` → codicem lege → imagines in navigatro elige, **vel** applicationem synchronizationis plicam camerae ad inscriptionem WebDAV mittere sine | navigatrum, aut applicatio synchronizationis WebDAV capax (FolderSync, Round Sync, …) | sine fune, sine configuratione in computatro |
   | ② **ADB** | `porumbel --adb` — novas imagines directe ex plica camerae trahit, singulis paucis secundis | USB debugging activum, Android 6+ | celerrimum, plene automaticum, sine rete |
   | ③ **Plica synchronizata** | `porumbel --watch ~/Syncthing/OpenCamera` | quaelibet applicatio quae plicam ad computatrum synchronizat (Syncthing-Fork, …) | plene automaticum, Wi-Fi |

   Gradatim pro unaquaque via, cum configurationibus Open Camera: [docs/SETUP.md](docs/SETUP.md) (etiam Romanice, Gallice, Italice, Hispanice, Lusitanice, Germanice, Hungarice).
   Aliquid non operatur? `porumbel doctor` plicam, portum, rete, LegatorOCR et (cum `--adb`) telephonum examinat.
3. Paginas tuas photographa. Cum per 90 secunda cessas (configuratio `session_gap`), sessio clauditur et
   LegatorOCR aperitur cum illa plica iam onerata. Ordo paginarum = ordo plicarum = ordo photographandi.

Tabula regendi (status, codex QR, sessiones, claves „aperi in LegatorOCR”, oneratio ex navigatro):
`http://localhost:8750/?t=YOUR_TOKEN` — inscriptio in initio imprimitur.

**Aedificationes Linux** (pagina editionum): `linux-x86_64`, `linux-aarch64`, `linux-i686`, `linux-armv7`, `linux-riscv64` — omnes statice conexae, ita ut in distributionibus veteribus currant nec ullam glibc certam requirant. Etiam Windows et macOS (Apple silicon et Intel).

## Sessiones et LegatorOCR

Imagines minus quam `session_gap` secundis inter se captae in eandem plicam eunt, ex nota temporis
primae imaginis nominatam (Open Camera plicas `IMG_20261114_135501.jpg` appellat; alia nomina tempus UTC accipiunt).
Cum sessio finitur, PORUMBEL `legatorocr-gui <session folder>` exsequitur, quod omnes imagines in ea onerat.
LegatorOCR nullum interfaciem „adde ad fenestram currentem” habet, itaque quaeque sessio in sua fenestra aperitur; utere
`open = manual`, si malis clavem in tabula ipse premere (aut `porumbel open-last` currere).
Si LegatorOCR inveniri non potest, plica in administratore plicarum aperitur.

Imagines iam receptae memoriae mandantur (nomen + magnitudo): applicatio synchronizationis quae eandem imaginem iterum onerat
responsum „ok” accipit et nihil duplicatur. `porumbel forget` illam memoriam delet.

In primo cursu, modus ADB et observatio plicae imagines, quae **iam adsunt**, intactas relinquunt
(`--adb-all` / `--watch-all` eas important).

## Configurationes

Plica simplex `key = value`; vexilla lineae imperii eodem nomine eam superant (`porumbel --help`).

| clavis | praefinitum | significatio |
|---|---|---|
| `inbox` | `~/PORUMBEL` | plica destinationis |
| `token` | fortuitum | tessera pro omnibus quae servitor facit |
| `serve`, `bind`, `port` | `true`, `0.0.0.0`, `8750` | servitor retis localis (utere `bind = 127.0.0.1` ad usum solum localem) |
| `max_upload_mb` | `300` | maxima imago accepta |
| `adb`, `adb_path`, `adb_serial`, `phone_dir` | inactivum, `adb`, quodlibet, `/sdcard/DCIM/OpenCamera` | transportatio ADB |
| `adb_interval`, `adb_all`, `adb_delete` | `3`, inactivum, inactivum | secunda inter inquisitiones; importatio imaginum veterum; remotio e telephono post exemplar probatum |
| `watch` (iterabile), `watch_move`, `watch_all`, `watch_interval` | – | transportatio per plicam synchronizatam |
| `session_gap` | `90` | secunda otii quae sessionem finiunt |
| `open`, `launch`, `launch_args` | `auto`, detectio automatica | quando/quomodo LegatorOCR incipiatur |
| `extensions` | `jpg, jpeg, png, tif, tiff, bmp` | genera imaginum accepta (ea quae LegatorOCR legit) |
| `verify_content` | `true` | plicas recusa quarum primi bytes cum extensione non congruunt |
| `adb_timeout` | `60` | secunda post quae mandatum `adb` haerens interficitur |

Plica configurationis iuxta programma quaeritur (`porumbel.conf`, utile pro exemplari portabili), alioquin in
`~/.config/porumbel/` (Linux), `~/Library/Application Support/porumbel/` (macOS) vel `%APPDATA%\porumbel\` (Windows).

## Securitas

Vide [SECURITY.md](SECURITY.md) pro indice pleno. Breviter:

* Servitor HTTP simplex in rete tua locali loquitur. Omnia tesseram requirunt (quaestionis parametrum `t`, caput
  `X-Porumbel-Token`, aut tesseram HTTP Basic). Tessera et imagines non cryptatae iter faciunt — utere Wi-Fi cui
  confidis, modo ADB, aut `bind = 127.0.0.1`. Portum ad interreti **noli** exponere.
* Solae imagines verae reponuntur (extensio et primi bytes congruere debent), sub nominibus plicarum simplicibus, magnitudine limitatae,
  in plicam temporariam scriptae et in locum motae tantum cum perfectae sunt.
* Claves in tabula quae aliquid mutant tesseram in quaestione vel capite requirunt, non solum authentificationem Basic.
* Modus ADB solum plicam camerae legit; `adb_delete` imaginem e telephono removet tantum postquam exemplar in
  computatro eandem magnitudinem habet. Plicae synchronizatae: nexus symbolici non sequuntur.

## Aedificatio et probatio

```
cargo build --release          # target/release/porumbel  (Rust 1.75+)
cargo test                     # unit, integration and adversarial tests (hostile input, races, fake phone)
node tools/check-panel.mjs     # panel script syntax and translation keys
python3 tools/check-qr.py      # QR encoder against an independent reader (pip install zxing-cpp pillow)
```

Probationes integrationis servitorem verum per TCP gubernant (WebDAV, onerationes in partibus, regulae tesserae), transportationem
ADB contra scriptum `adb` vicarium currunt, observatorem plicae contra plicam temporariam, et initiatorem
contra `legatorocr-gui` vicarium.

## Limites sincerae

* Nondum cum telephono vero temptatum: pars protocolli per `curl` et crudas conexiones (sockets) probata est, ADB per scriptum
  vicarium. Applicationes synchronizationis differunt in modo quo WebDAV loquuntur; clientes qui sub nomine temporario onerant et
  deinde `MOVE` faciunt supportantur, `DELETE` non (ad `LOCK` tessera innoxia respondetur).
* Modus ADB Android 6 vel recentius requirit (`find` et `stat` in telephono utitur).
* Viae codicis pro Windows et macOS a fluxu laboris CI examinantur, non in machina huius auctoris.
* `porumbel qr` codicem signis quadratis pingit; in terminali obscuro inversus apparet et quidam lectores eum recusant — tunc imaginem QR in tabula utere.
* Tabula easdem octo linguas quas LegatorOCR loquitur; ductus configurationis gradatim solum Romanice et Anglice exstat.

## Licentia

MIT — vide [LICENSE](LICENSE). © 2026 Alexio.


## Operatio automatica

→ [docs/AUTOMATION.en.md](docs/AUTOMATION.en.md)
