# Funzionamento automatico

Esegui una volta `porumbel install`: parte al login, in background, e trova il telefono senza IP (beacon UDP 8751 + mDNS `porumbel.local`).

- **App Android** (`android/`, APK dalla CI): tocca sul telefono il link «associazione» del pannello; l'app invia ogni nuova foto.
- **ADB**: rileva da sé la cartella di Open Camera, si riconnette via Wi-Fi (`adb_connect`), segnala i trasferimenti falliti.
- **Notifiche** di sistema (`notify = true`, `--no-notify`), **archiviazione** automatica (`cleanup_days`), log a rotazione (`log_file`).
- **LegatorOCR**: `launch_mode = reuse` (richiede un LegatorOCR più recente di pre.79) apre la sessione nell'istanza già avviata.
- `porumbel uninstall` rimuove l'avvio automatico.
