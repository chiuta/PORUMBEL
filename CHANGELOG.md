# Jurnal de modificări

## Nepublicat

- Comandă nouă: `porumbel check-update` spune dacă există o versiune mai nouă. Întreabă `api.github.com` cu `curl`-ul sistemului, numai când scrii comanda; GitHub vede adresa ta IP. Nu descarcă și nu instalează nimic.
- CI: fără secretul de semnare, APK-ul se compilează și se testează, dar nu se mai atașează la lansare (binarele de desktop se publică în continuare).
- README și SECURITY spun acum exact când iese PORUMBEL din rețeaua locală.

Versiunea rămâne 0.2.0-alpha.6: lipsind secretul `ANDROID_KEYSTORE_BASE64`, o ediție nouă ar publica un APK semnat cu o cheie temporară, peste care nu se poate actualiza.
