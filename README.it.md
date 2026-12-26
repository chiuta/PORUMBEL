# PORUMBEL

<p align="center"><img src="docs/img/panel-it.png" alt="PORUMBEL panel" width="320"></p>

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · **Italiano** · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md)

*Un piccione viaggiatore per le tue scansioni.*

Porta automaticamente le foto scattate con **Open Camera** sul telefono in una cartella del computer, una sottocartella per sessione di scatto, e apre ogni sessione conclusa in **[LegatorOCR](https://github.com/chiuta/LegatorOCR)**. Un solo piccolo programma, **senza librerie esterne**, per Windows / macOS / Linux. Nessun account, nessun cloud. Per sapere se c’è una versione più recente, digitate `porumbel check-update`: è l’unico momento in cui PORUMBEL contatta internet (`api.github.com`, che vede il vostro indirizzo IP) e non scarica nulla.

> **Attenzione: HTTP non cifrato.** La modalità Wi-Fi invia token e foto senza cifratura sulla rete locale. Usatela solo su una rete fidata, mai su Wi-Fi pubblico; altrimenti modalità ADB, cartella sincronizzata o `bind = 127.0.0.1`.

## Avvio rapido

1. Eseguite `porumbel` una volta: crea il file delle impostazioni (il percorso viene mostrato) con un token casuale e avvia il server locale. LegatorOCR viene trovato automaticamente se `legatorocr-gui` è accanto a PORUMBEL o nel `PATH` (altrimenti `launch =`).
2. Scegliete un modo di trasferimento (tutti e tre possono funzionare insieme):
   * **Wi‑Fi**: `porumbel qr`, inquadrate il codice, scegliete le foto nel browser — oppure un'app di sincronizzazione invia la cartella della fotocamera all'indirizzo WebDAV.
   * **ADB**: `porumbel --adb` preleva le foto nuove direttamente dalla cartella della fotocamera (debug USB attivo, Android 6+).
   * **Cartella sincronizzata**: `porumbel --watch ~/Syncthing/OpenCamera` (Syncthing, ecc.).
3. Fotografate le pagine. Dopo 90 secondi di pausa (`session_gap`) la sessione si chiude e LegatorOCR si apre con la cartella già caricata.

## Sicurezza

Il server usa HTTP semplice sulla rete locale; tutto richiede il token. Usate un Wi‑Fi fidato, la modalità ADB o `bind = 127.0.0.1`, e non esponete mai la porta su Internet. Si conservano solo immagini con estensioni accettate, con un nome di file semplice.

Impostazioni complete, limiti e guide passo passo: [README.md](README.md) e [docs/SETUP.it.md](docs/SETUP.it.md) · [EN](docs/SETUP.md) · [RO](docs/SETUP.ro.md).

<!-- fff:quality:start -->
## Qualità e sicurezza

- **Segnalazione delle vulnerabilità:** vedere `SECURITY.md`.
- **Aggiornamenti delle dipendenze:** Dependabot è attivo (`.github/dependabot.yml`).

I dettagli degli ultimi controlli (formattazione, linting, test, audit delle dipendenze) si trovano nel README principale.
<!-- fff:quality:end -->

## Licenza

Apache-2.0 — [LICENSE](LICENSE). © 2026 Alexio.


## Funzionamento automatico

→ [docs/AUTOMATION.it.md](docs/AUTOMATION.it.md)
