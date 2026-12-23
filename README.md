# Prism Droid

Port Android de [Prism Download Manager](https://github.com/FortoGraphy/prism-download-manager) (MIT) :
même moteur Rust (téléchargements HTTP/FTP multi-segments, torrents, files d'attente,
planificateur, partage LocalSend), UI React/Tauri 2 compilée pour Android.

## Package

- `applicationId` : **`dev.prism.manager.droid`** (volontairement distinct de
  `dev.prism.manager` pour ne jamais entrer en conflit d'installation avec une autre app).
- Tous les builds CI sont signés avec le **même keystore** (secret du dépôt) : pas de
  mismatch de signature entre deux mises à jour.

## Build (GitHub Actions)

Le workflow [.github/workflows/android.yml](.github/workflows/android.yml) construit et signe
les APK à chaque push sur `main` (artefacts `prismdroid-aarch64.apk` et `prismdroid-armv7.apk`),
et les joint à une release pour les tags `v*`.

Secrets requis (Settings → Secrets and variables → Actions) :

| Secret | Contenu |
| --- | --- |
| `ANDROID_KEYSTORE_BASE64` | keystore de release, encodé en base64 |
| `ANDROID_KEYSTORE_PASSWORD` | mot de passe du keystore |
| `ANDROID_KEY_ALIAS` | alias de la clé (ex. `prismdroid`) |
| `ANDROID_KEY_PASSWORD` | mot de passe de la clé |

Build local :

```sh
npm ci --prefix app && npm run build --prefix app
export ANDROID_HOME=... NDK_HOME=...
npx --prefix app tauri android build --release --target aarch64-linux-android
```

## Limites de la v1

- Pas d'extension navigateur (Android n'a pas de native messaging) : on partage le lien
  vers Prism, ou on colle le lien dans l'app.
- Vidéos (yt-dlp) : les binaires yt-dlp n'existent pas encore pour Android — désactivé.
- Presse-papiers, tray, autostart, mise à jour auto : désactivés sur Android.
- Les fichiers téléchargés vont dans le dossier privé de l'app
  (`files/Download`), seul endroit où une écriture fichier classique est toujours autorisée.
