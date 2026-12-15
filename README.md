# HandsFree Open — Windows (Rust, Apache-2.0)

Community-built Rust skeleton app for desktop voice control on **Windows 10 & 11**.

This branch gives contributors a runnable native Rust app, a live Screen Inspector, pluggable **Speech-to-Text (STT)**, pluggable **Vision & Action models** (Ollama, LM Studio, llama.cpp, OpenRouter, OpenAI), and a clean `PlatformDriver` trait ready for Windows UI Automation (`IUIAutomation`), `SendInput`, and Windows Graphics Capture PRs.

> Looking for the macOS app? See the [`main` branch](https://github.com/mostly-media-apps/handsfree-app/tree/main) or [handsfree.one](https://handsfree.one). Looking for Linux? See the [`linux` branch](https://github.com/mostly-media-apps/handsfree-app/tree/linux).

## Workspace layout

```text
├── Cargo.toml
├── LICENSE                          # Apache-2.0
├── crates/
│   ├── handsfree-protocol/          # PlatformDriver trait, JSON wire schema, MockDriver
│   ├── handsfree-driver-windows/    # Windows starter driver (UI Automation, SendInput)
│   ├── handsfree-brain/             # Pluggable STT + OpenAI-compatible LLM/Vision client
│   ├── handsfree-ui/                # Native Rust desktop UI (Control, Models & STT, Inspector)
│   └── handsfree-cli/               # Headless CLI & stdio JSON-RPC runner
```

## Quick start

Requires Rust 1.80+ with the MSVC toolchain.

```powershell
cargo test --workspace
cargo run -p handsfree-ui
cargo run -p handsfree-cli -- --driver mock --run "Click Compose"
```

## Plug in your own STT & Vision model

Open **Models & STT** inside the app:

- **Vision & Action model:** pick `Ollama`, `LM Studio`, `llama.cpp`, `OpenRouter`, `OpenAI`, or a custom OpenAI-compatible URL, click **Refresh models** to populate the dropdown from `/v1/models`, and click **Test model**.
- **Speech-to-Text (STT):** point at a local `whisper.cpp` / `faster-whisper` HTTP server, a local CLI (`whisper-cli` / `transcribe-cli`), or an OpenAI-compatible `/audio/transcriptions` endpoint.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the Windows driver checklist (`IUIAutomation` `read_screen`, `InvokePattern`, Win32 `SendInput`, Windows Graphics Capture, WASAPI audio capture).
