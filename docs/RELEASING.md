# Releasing Combox

This document is for maintainers cutting releases and configuring signed auto-updates.

## Auto-update setup

Combox includes `tauri-plugin-updater` configured in `src-tauri/tauri.conf.json` to check:

```text
https://github.com/inaciocorrea/combox/releases/latest/download/latest.json
```

To enable signed auto-updates:

1. Generate a signing keypair (keep the private key outside the repository):

   ```bash
   cargo tauri signer generate -w ~/.tauri/combox.key
   ```

2. Paste the contents of `~/.tauri/combox.key.pub` into `plugins.updater.pubkey` in `src-tauri/tauri.conf.json`.
3. Add the following GitHub repository secrets (**Settings → Secrets and variables → Actions**):
   - `TAURI_SIGNING_PRIVATE_KEY` — contents of `combox.key`
   - `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` — password chosen when generating the key (if any)
4. Ensure `.github/workflows/release.yml` passes both secrets in `env:` and sets `includeUpdaterJson: true` (already configured).

## Cutting a new release

1. Bump the version in `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json` (keep them in sync).
2. Commit the version bump, then create and push a matching tag:

   ```bash
   git tag v0.5.0
   git push origin main --tags
   ```

3. Wait for the **Release** workflow (`.github/workflows/release.yml`) to build installers for Linux (`.deb`, `.AppImage`), Windows (`.msi`, `.exe`), and macOS (`.dmg`, `.app`) and upload `latest.json`.
4. Open the created draft on GitHub Releases, add release notes, and **publish** it. Auto-update checks only see published (non-draft) releases.
