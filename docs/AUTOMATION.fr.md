# Fonctionnement automatique

Lancez `porumbel install` une fois : il démarre à la connexion, en arrière-plan, et trouve le téléphone sans IP (balise UDP 8751 + mDNS `porumbel.local`).

- **Appli Android** (`android/`, APK issu de la CI) : touchez le lien « association » du panneau sur le téléphone ; l'appli envoie ensuite chaque nouvelle photo.
- **ADB** : détecte seul le dossier Open Camera, se reconnecte en Wi-Fi (`adb_connect`), signale les échecs.
- **Notifications** système (`notify = true`, `--no-notify`), **archivage** automatique (`cleanup_days`), journal tournant (`log_file`).
- **LegatorOCR** : `launch_mode = reuse` (nécessite un LegatorOCR plus récent que pre.79) ouvre la session dans l'instance déjà lancée.
- `porumbel uninstall` retire le démarrage automatique.
