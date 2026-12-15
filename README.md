# HandsFree Open — Linux (Rust, Apache-2.0)

Community-built Rust skeleton app for desktop voice control on **Linux** (Wayland & X11).

This branch gives contributors a runnable native Rust app, a live Screen Inspector, pluggable **Speech-to-Text (STT)**, pluggable **Vision & Action models** (Ollama, LM Studio, llama.cpp, OpenRouter, OpenAI), and a clean `PlatformDriver` trait ready for AT-SPI2, `xdg-desktop-portal`, `libei`, and X11 PRs.

> Looking for the macOS app? See the [`main` branch](https://github.com/mostly-media-apps/handsfree-app/tree/main) or [handsfree.one](https://handsfree.one). Looking for Windows? See the [`windows` branch](https://github.com/mostly-media-apps/handsfree-app/tree/windows).

## Workspace layout

```text
├── Cargo.toml
├── LICENSE                          # Apache-2.0
├── crates/
│   ├── handsfree-protocol/          # PlatformDriver trait, JSON wire schema, MockDriver
│   ├── handsfree-driver-linux/      # Linux starter driver (AT-SPI2, Wayland / X11)
│   ├── handsfree-brain/             # Pluggable STT + OpenAI-compatible LLM/Vision client
│   ├── handsfree-ui/                # Native Rust desktop UI (Control, Models & STT, Inspector)
│   └── handsfree-cli/               # Headless CLI & stdio JSON-RPC runner
```

## Quick start

Requires Rust 1.80+. On Ubuntu/Debian, install the GUI dev headers first:

```bash
sudo apt-get install -y libxkbcommon-dev libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev
```

Run tests, launch the skeleton UI, or run the headless CLI:

```bash
cargo test --workspace
cargo run -p handsfree-ui
cargo run -p handsfree-cli -- --driver mock --run "Click Compose"
```

## Plug in your own STT & Vision model

Open **Models & STT** inside the app:

- **Vision & Action model:** pick `Ollama`, `LM Studio`, `llama.cpp`, `OpenRouter`, `OpenAI`, or a custom OpenAI-compatible URL, click **Refresh models** to populate the dropdown from `/v1/models`, and click **Test model**.
- **Speech-to-Text (STT):** point at a local `whisper.cpp` / `faster-whisper` HTTP server, a local CLI (`whisper-cli` / `transcribe-cli`), or an OpenAI-compatible `/audio/transcriptions` endpoint.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the Linux driver checklist (AT-SPI2 `read_screen`, `xdg-desktop-portal` Screenshot & RemoteDesktop, `libei`, XTest, PipeWire audio capture).
