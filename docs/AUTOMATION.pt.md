# Funcionamento automático

Execute `porumbel install` uma vez: arranca no início de sessão, em segundo plano, e encontra o telemóvel sem IP (baliza UDP 8751 + mDNS `porumbel.local`).

- **App Android** (`android/`, APK da CI): toque no telemóvel na ligação de «emparelhamento» do painel; a app envia cada foto nova.
- **ADB**: deteta sozinho a pasta do Open Camera, volta a ligar por Wi-Fi (`adb_connect`), indica falhas.
- **Notificações** do sistema (`notify = true`, `--no-notify`), **arquivo** automático (`cleanup_days`), registo rotativo (`log_file`).
- **LegatorOCR**: `launch_mode = reuse` (requer um LegatorOCR mais recente que pre.79) abre a sessão na instância já aberta.
- `porumbel uninstall` remove o arranque automático.
