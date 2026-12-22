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

## Configuração de serviços

Na primeira execução, o app cria `~/.config/combox/config.json` com **WhatsApp** e **Telegram** já configurados, ambos com:

- `data_directory` isolado em `~/.config/combox/sessions/<id>` (permite múltiplas contas);
- `hibernate_after_minutes: null` (permanecem ativos para receber notificações continuamente);
- links externos abertos no navegador padrão do sistema.
