# Combox

A lightweight, cross-platform desktop aggregator for web-based messaging apps (WhatsApp, Telegram, Slack, Discord, Teams, Google Chat, or any custom URL), built with **Rust + Tauri 2** using the operating system's **native WebView** (`WebView2` on Windows, `WebKitGTK` on Linux, `WKWebView` on macOS).

## Features

- **Starts clean:** no apps are pre-installed — add only the services you use (presets included for WhatsApp, Telegram, Slack, Discord, Microsoft Teams, Google Chat, plus custom URLs).
- **Low overhead:** native Rust shell with a vanilla HTML/CSS/JS UI and a **shared WebView2 environment** by default (only duplicate accounts on the same domain get an isolated `data_directory`).
- **Two layouts:** compact **top tab bar** (default, preserving full horizontal width) or classic **side rail**, switchable live at any time.
- **Split View (`Ctrl+\`):** view two messaging apps side by side.
- **Quick-switch palette (`Ctrl+K`):** jump between apps, toggle Do Not Disturb, switch layout, toggle Split View, or reload active services.
- **Keyboard shortcuts:** `Ctrl+1..9` to switch apps, `Ctrl+R` to reload, `Ctrl+K` for quick search, `Ctrl+\` for Split View.
- **Notifications & privacy:**
  - Unread badges on tabs/sidebar, tray tooltip, and taskbar/dock overlay.
  - Native **WebView2 `NotificationReceived` bridge** forwarding real sender titles, message previews, and locally cached sender avatars to OS toasts.
  - Per-service **hide message preview**, **mute notifications**, **mute audio**, **badge toggle**, **in-app links**, and **optional auto-hibernation**.
  - Global **Do Not Disturb** mode (in the panel and tray menu).
- **Deep links & single instance:** handles `whatsapp://`, `tg://`, `slack://`, and `combox://`, and routes `wa.me` / `t.me` links across apps inside Combox.
- **Edit & reorder services:** update names, shortcuts, URLs, User-Agent, and per-app preferences without losing your session.

## Prerequisites

### Ubuntu 24.04 (Linux)

```bash
sudo apt update && sudo apt install -y \
  libwebkit2gtk-4.1-dev \
  build-essential \
  curl \
  wget \
  file \
  libxdo-dev \
  libssl-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev
```

### Windows

- Visual Studio Build Tools (C++ Desktop Development workload)
- Rust toolchain (`rustup` or `mise`)
- WebView2 Runtime (pre-installed on Windows 11)

### macOS

- Xcode Command Line Tools
- Rust toolchain (`rustup` or `mise`)

## Development

Install Rust via [`mise`](https://mise.jdx.dev/) (optional — `rustup` works as well):

```bash
mise install
```

Using [`Taskfile`](https://taskfile.dev/) (works identically on Windows, Linux, and macOS):

```bash
task dev             # run in development mode on the current OS
task dev:wsl         # run on WSLg with WEBKIT_DISABLE_DMABUF_RENDERER=1
task check           # run cargo check
task tools:tauri-cli # install tauri-cli v2
task build           # build installer for the current OS
task build:linux     # .deb and .AppImage (run on Linux)
task build:windows   # .msi and .exe (run on Windows)
task build:macos     # .dmg and .app (run on macOS)
```

Or run directly with Cargo:

```bash
cd src-tauri
cargo run
```

## Releases & CI/CD

- **CI (`.github/workflows/ci.yml`):** runs `cargo check` across `ubuntu-24.04`, `windows-latest`, and `macos-latest` on every push to `main` and pull request.
- **Release (`.github/workflows/release.yml`):** triggered on `v*` tags (or manually via `workflow_dispatch`), builds native installers for Linux (`.deb`, `.AppImage`), Windows (`.msi`, `.exe`), and macOS (`.dmg`, `.app`, generating `icon.icns` automatically), and creates a draft GitHub Release.

## Auto-update setup

Combox includes `tauri-plugin-updater` pointing at:

```text
https://github.com/inaciocorrea/combox/releases/latest/download/latest.json
```

To enable signed auto-updates in production:

1. Generate a signing keypair: `cargo tauri signer generate -w ~/.tauri/combox.key`
2. Paste the generated public key into `plugins.updater.pubkey` in `src-tauri/tauri.conf.json`.
3. Add `TAURI_SIGNING_PRIVATE_KEY` (and optional `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`) as GitHub repository secrets.
4. Set `includeUpdaterJson: true` in `.github/workflows/release.yml`.

## Configuration

Services and preferences are stored in `config.json` inside your OS config directory (e.g. `~/.config/combox/` on Linux or `%APPDATA%\combox\` on Windows):

- **Shared session by default** (`isolated_session: false`) to minimize browser process overhead.
- **Automatic isolation** (`isolated_session: true`) when adding a second account on the same domain, storing its session in `sessions/<id>/`.
- Cached notification avatars are saved in `notif-cache/`.

## Privacy & Security

- **Local-only:** Combox collects no telemetry and sends no data to any Combox server. Sessions, cookies, and configuration stay strictly on your machine.
- **Unsigned binaries:** pre-built releases are not code-signed yet, so Windows SmartScreen or macOS Gatekeeper may display an "unverified developer" prompt on first launch (on Windows, click **More info → Run anyway**; on macOS, right-click the app → **Open**).

## Contributing

Contributions — bug fixes, features, documentation, and translations — are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Disclaimer

WhatsApp, Telegram, Slack, Discord, Microsoft Teams, and Google Chat are trademarks of their respective owners. Combox is an independent open-source project and is not affiliated with or endorsed by any of those services.

## License

Released under the [MIT License](LICENSE).
