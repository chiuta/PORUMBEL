# Funcționare automată

Rulează `porumbel install` o dată: pornește singur la autentificare, în fundal, și caută telefonul fără IP (beacon UDP 8751 + mDNS `porumbel.local`).

- **Aplicația Android** (`android/`, APK din CI): în panoul de pe computer apasă linkul „asociere” de pe telefon; aplicația trimite automat fiecare poză nouă.
- **ADB**: detectează singur folderul Open Camera, se reconectează prin Wi-Fi (`adb_connect`), raportează pozele eșuate.
- **Notificări** de sistem (`notify = true`, `--no-notify`), **arhivare** automată (`cleanup_days`), jurnal rotativ (`log_file`).
- **LegatorOCR**: `launch_mode = reuse` (necesită un LegatorOCR mai nou decât pre.79) deschide sesiunea în instanța deja pornită.
- `porumbel uninstall` elimină pornirea automată.
