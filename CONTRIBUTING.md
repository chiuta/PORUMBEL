# Contributing

* No third-party crates: keep the program std-only (trade-free, easy to audit, builds offline).
* `cargo clippy --all-targets -- -D warnings` and `cargo test` must pass; the QR encoder has its own check (`tools/check-qr.py`).
* Commits as `Alexio <alexio@trom.tf>` for the maintainer; contributors use their own identity.
* Good first issues: more languages for the panel and docs (the panel strings are in `src/panel.html`),
  `LOCK` support for WebDAV clients that need it, an optional TLS front (reverse proxy recipe), a tray icon.

## Releasing (maintainer)

Binaries and the GitHub release come from `.github/workflows/release.yml`; nothing is built by hand.

* Either push a tag: `./release-alpha.sh` (or `git tag -a v0.1.0 -m … && git push origin v0.1.0`),
* or, without a local git: *Actions → Release → Run workflow*, type the tag (e.g. `v0.1.0-alpha.1`).
  The release step creates the tag on the selected branch.

A tag with a dash (`-alpha.1`, `-rc.1`) is published as a pre-release. Before tagging: CI on `main`
is green, `Cargo.toml` has the version, `cargo test` passes locally.

## Releases (automatic)

Raise `version` in `Cargo.toml` (and run `python3 -I scripts/sync-version.py`), then push to `main`. If
`v<version>` has no Release yet, the *Release* workflow builds every platform plus the Android APK and creates the
tag and the Release by itself (tags containing a dash are pre-releases). No local `git push` of a tag is needed.

Android signing: add the secrets `ANDROID_KEYSTORE_BASE64`, `ANDROID_KS_PASS`, `ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASS`
(`keytool -genkeypair -keystore porumbel.jks -alias porumbel -keyalg RSA -keysize 4096 -validity 10000`, then
`base64 -w0 porumbel.jks`). Without them the APK is built and tested with a temporary key, but it is not attached to the release.
