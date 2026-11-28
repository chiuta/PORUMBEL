# Automatic operation

Run `porumbel install` once: it starts at login, in the background, and finds the phone without an IP (UDP beacon 8751 + mDNS `porumbel.local`).

- **Android app** (`android/`, APK from CI): tap the “pairing” link of the computer panel on the phone; the app then uploads every new photo.
- **ADB**: detects the Open Camera folder itself, reconnects over Wi-Fi (`adb_connect`), reports failed pulls.
- System **notifications** (`notify = true`, `--no-notify`), automatic **archiving** (`cleanup_days`), rotating log (`log_file`).
- **LegatorOCR**: `launch_mode = reuse` (needs a LegatorOCR newer than pre.79) opens the session in the already running instance.
- `porumbel uninstall` removes the autostart.
