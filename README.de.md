# PORUMBEL

<p align="center"><img src="docs/img/panel-de.png" alt="PORUMBEL panel" width="320"></p>

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · **Deutsch** · [Magyar](README.hu.md)

*Eine Brieftaube für Ihre Scans.*

Bringt Fotos, die mit **Open Camera** auf dem Telefon entstehen, automatisch in einen Ordner auf dem Computer – ein Unterordner pro Aufnahmesitzung – und öffnet jede abgeschlossene Sitzung in **[LegatorOCR](https://github.com/chiuta/LegatorOCR)**. Ein einziges kleines Programm, **ohne externe Bibliotheken**, für Windows / macOS / Linux. Kein Konto, keine Cloud. Ob es eine neuere Version gibt, zeigt `porumbel check-update`: Nur dann geht PORUMBEL ins Internet (`api.github.com`, dort ist Ihre IP-Adresse sichtbar), und es wird nichts heruntergeladen.

> **Achtung: unverschlüsseltes HTTP.** Der WLAN-Modus sendet Token und Fotos unverschlüsselt durchs lokale Netz. Nur in einem vertrauenswürdigen Netz nutzen, nie in öffentlichem WLAN; sonst ADB-Modus, synchronisierter Ordner oder `bind = 127.0.0.1`.

## Schnellstart

1. Starten Sie `porumbel` einmal: Es legt die Einstellungsdatei an (der Pfad wird angezeigt), mit einem zufälligen Token, und startet den lokalen Server. LegatorOCR wird automatisch gefunden, wenn `legatorocr-gui` neben PORUMBEL oder im `PATH` liegt (sonst `launch =`).
2. Wählen Sie einen Übertragungsweg (alle drei können zusammen laufen):
   * **WLAN**: `porumbel qr`, Code scannen, Fotos im Browser auswählen – oder eine Sync-App schickt den Kameraordner an die WebDAV-Adresse.
   * **ADB**: `porumbel --adb` holt neue Fotos direkt aus dem Kameraordner (USB-Debugging an, Android 6+).
   * **Synchronisierter Ordner**: `porumbel --watch ~/Syncthing/OpenCamera` (Syncthing usw.).
3. Fotografieren Sie die Seiten. Nach 90 Sekunden Pause (`session_gap`) ist die Sitzung abgeschlossen und LegatorOCR öffnet sich mit dem geladenen Ordner.

## Sicherheit

Der Server spricht einfaches HTTP im lokalen Netz; alles verlangt das Token. Nutzen Sie ein vertrauenswürdiges WLAN, den ADB-Modus oder `bind = 127.0.0.1`, und setzen Sie den Port nie dem Internet aus. Gespeichert werden nur Bilder mit zugelassenen Endungen unter einem schlichten Dateinamen.

Alle Einstellungen, Grenzen und Schritt-für-Schritt-Anleitungen: [README.md](README.md) und [docs/SETUP.de.md](docs/SETUP.de.md) · [EN](docs/SETUP.md) · [RO](docs/SETUP.ro.md).

<!-- fff:quality:start -->
## Qualität und Sicherheit

- **Schwachstellen melden:** siehe `SECURITY.md`.
- **Abhängigkeits-Updates:** Dependabot ist aktiviert (`.github/dependabot.yml`).

Details zu den letzten Prüfungen (Formatierung, Linting, Tests, Abhängigkeitsprüfung) stehen in der Haupt-README.
<!-- fff:quality:end -->

## Lizenz

Apache-2.0 — [LICENSE](LICENSE). © 2026 Alexio.


## Automatischer Betrieb

→ [docs/AUTOMATION.de.md](docs/AUTOMATION.de.md)
