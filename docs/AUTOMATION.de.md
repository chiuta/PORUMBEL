# Automatischer Betrieb

Führe einmal `porumbel install` aus: Start bei der Anmeldung im Hintergrund; das Telefon wird ohne IP gefunden (UDP-Beacon 8751 + mDNS `porumbel.local`).

- **Android-App** (`android/`, APK aus der CI): Tippe auf dem Telefon im Panel auf den Link „Kopplung“; die App lädt jedes neue Foto hoch.
- **ADB**: erkennt den Open-Camera-Ordner selbst, verbindet per WLAN neu (`adb_connect`), meldet Fehlübertragungen.
- System-**Benachrichtigungen** (`notify = true`, `--no-notify`), automatische **Archivierung** (`cleanup_days`), rotierendes Protokoll (`log_file`).
- **LegatorOCR**: `launch_mode = reuse` (braucht ein LegatorOCR neuer als pre.79) öffnet die Sitzung in der laufenden Instanz.
- `porumbel uninstall` entfernt den Autostart.
