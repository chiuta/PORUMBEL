# Funcionamiento automático

Ejecuta `porumbel install` una vez: arranca al iniciar sesión, en segundo plano, y encuentra el teléfono sin IP (baliza UDP 8751 + mDNS `porumbel.local`).

- **App Android** (`android/`, APK de la CI): toca en el teléfono el enlace de «emparejamiento» del panel; la app envía cada foto nueva.
- **ADB**: detecta sola la carpeta de Open Camera, se reconecta por Wi-Fi (`adb_connect`), informa de los fallos.
- **Notificaciones** del sistema (`notify = true`, `--no-notify`), **archivado** automático (`cleanup_days`), registro rotatorio (`log_file`).
- **LegatorOCR**: `launch_mode = reuse` (requiere un LegatorOCR más reciente que pre.79) abre la sesión en la instancia ya abierta.
- `porumbel uninstall` quita el inicio automático.
