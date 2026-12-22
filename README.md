# Combox

Agregador desktop multiplataforma de aplicativos de comunicação feito em **Rust + Tauri 2**, usando o **WebView nativo do sistema** (`WebKitGTK` no Linux, `WKWebView` no macOS, `WebView2` no Windows).

## Pré-requisitos (Ubuntu 24.04)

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

## Toolchain Rust via `mise`

```bash
mise install
```

Verifique:

```bash
mise exec -- rustc --version
mise exec -- cargo --version
```

## Rodar em desenvolvimento

```bash
cd src-tauri
mise exec -- cargo run
```

## Build e desenvolvimento com `Taskfile`

O repositório inclui um `Taskfile.yml` (para [`go-task`](https://taskfile.dev/)) que funciona igual em Linux, macOS e Windows:

```bash
task dev            # roda em modo dev no SO atual
task dev:wsl        # roda no WSLg sem erro de DMA-BUF/EGL
task check          # valida compilação Rust
task tools:tauri-cli # instala o tauri-cli v2
task build          # gera instalador para o SO atual
task build:linux    # .deb e .AppImage (no Linux)
task build:windows  # .msi e .exe (no Windows)
task build:macos    # .dmg e .app (no macOS)
```

Como o **Tauri 2** compila instaladores nativos em cada SO (principalmente macOS `.dmg` e Linux WebKitGTK), o build completo para os três sistemas é automatizado em `.github/workflows/release.yml` via **GitHub Actions** (disparo manual ou ao criar uma tag `v*`).

## Configuração de serviços

O Combox inicia **vazio** na primeira execução e exibe a tela para adicionar aplicativos (presets prontos para WhatsApp, Telegram, Slack, Discord, Teams e Google Chat, além de URL personalizada).

Os serviços escolhidos ficam salvos em `~/.config/combox/config.json`, cada um com:

- `data_directory` isolado em `~/.config/combox/sessions/<id>` (permite múltiplas contas do mesmo app);
- `hibernate_after_minutes: null` (permanecem ativos para receber notificações continuamente);
- links externos abertos no navegador padrão do sistema.
