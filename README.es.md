# PORUMBEL

<p align="center"><img src="docs/img/panel-es.png" alt="PORUMBEL panel" width="320"></p>

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · **Español** · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md)

*Una paloma mensajera para sus escaneos.*

Lleva automáticamente las fotos hechas con **Open Camera** en el teléfono a una carpeta del ordenador, una subcarpeta por sesión de fotografía, y abre cada sesión terminada en **[LegatorOCR](https://github.com/chiuta/LegatorOCR)**. Un solo programa pequeño, **sin bibliotecas externas**, para Windows / macOS / Linux. Sin cuenta, sin nube. Para saber si hay una versión más reciente, escriba `porumbel check-update`: es el único momento en que PORUMBEL sale a internet (`api.github.com`, que ve su dirección IP) y no descarga nada.

> **Atención: HTTP sin cifrar.** El modo Wi-Fi envía el token y las fotos sin cifrar por la red local. Úselo solo en una red de confianza, nunca en Wi-Fi público; si no, modo ADB, carpeta sincronizada o `bind = 127.0.0.1`.

## Inicio rápido

1. Ejecute `porumbel` una vez: crea el archivo de ajustes (se muestra la ruta) con un token aleatorio e inicia el servidor local. LegatorOCR se encuentra solo si `legatorocr-gui` está junto a PORUMBEL o en el `PATH` (si no, `launch =`).
2. Elija una forma de transferencia (las tres pueden funcionar a la vez):
   * **Wi‑Fi**: `porumbel qr`, escanee el código, elija las fotos en el navegador — o una app de sincronización envía la carpeta de la cámara a la dirección WebDAV.
   * **ADB**: `porumbel --adb` toma las fotos nuevas directamente de la carpeta de la cámara (depuración USB activada, Android 6+).
   * **Carpeta sincronizada**: `porumbel --watch ~/Syncthing/OpenCamera` (Syncthing, etc.).
3. Fotografíe las páginas. Tras 90 segundos de pausa (`session_gap`) la sesión se cierra y LegatorOCR se abre con la carpeta ya cargada.

## Seguridad

El servidor usa HTTP simple en la red local; todo exige el token. Use un Wi‑Fi de confianza, el modo ADB o `bind = 127.0.0.1`, y nunca exponga el puerto a internet. Solo se guardan imágenes con extensiones admitidas, con un nombre de archivo simple.

Ajustes completos, límites y guías paso a paso: [README.md](README.md) y [docs/SETUP.es.md](docs/SETUP.es.md) · [EN](docs/SETUP.md) · [RO](docs/SETUP.ro.md).

<!-- fff:quality:start -->
## Calidad y seguridad

- **Notificación de vulnerabilidades:** véase `SECURITY.md`.
- **Actualizaciones de dependencias:** Dependabot está activado (`.github/dependabot.yml`).

Los detalles de las últimas comprobaciones (formato, linting, pruebas, auditoría de dependencias) están en el README principal.
<!-- fff:quality:end -->

## Licencia

Apache-2.0 — [LICENSE](LICENSE). © 2026 Alexio.


## Funcionamiento automático

→ [docs/AUTOMATION.es.md](docs/AUTOMATION.es.md)
