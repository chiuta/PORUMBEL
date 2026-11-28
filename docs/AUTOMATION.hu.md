# Automatikus működés

Futtasd egyszer a `porumbel install` parancsot: bejelentkezéskor a háttérben indul, és IP nélkül megtalálja a telefont (UDP-jelzés 8751 + mDNS `porumbel.local`).

- **Android-alkalmazás** (`android/`, APK a CI-ből): koppints a telefonon a panel „párosítás” linkjére; az app minden új fotót feltölt.
- **ADB**: magától felismeri az Open Camera mappát, Wi-Fi-n újracsatlakozik (`adb_connect`), jelzi a sikertelen másolásokat.
- Rendszer-**értesítések** (`notify = true`, `--no-notify`), automatikus **archiválás** (`cleanup_days`), forgó napló (`log_file`).
- **LegatorOCR**: a `launch_mode = reuse` (a pre.79-nél újabb LegatorOCR kell hozzá) a már futó példányban nyitja meg a munkamenetet.
- A `porumbel uninstall` eltávolítja az automatikus indítást.
