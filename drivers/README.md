# HandsFree Community Drivers (Rust, Apache-2.0)

Open-source Rust protocol and starter platform drivers for **Linux** and **Windows**, built with the community so desktop voice control can run outside macOS.

## What is open vs. private

- **Open source (Apache-2.0, this folder):** the `PlatformDriver` Rust trait, the JSON-over-stdio wire protocol (`handsfree-protocol`), the Linux and Windows starter crates, and the `handsfree-driver` CLI runner.
- **Closed source:** the native macOS app (**HandsFree** for Apple Silicon at [handsfree.one](https://handsfree.one)) and its private voice/decision engine.

Any local voice script, Ollama setup, or cloud model can talk to `handsfree-driver --serve` over stdin/stdout today.

## Workspace layout

```text
drivers/
├── Cargo.toml
├── LICENSE                          # Apache-2.0 (applies to drivers/)
├── crates/
│   ├── handsfree-protocol/          # Trait, types, validation, MockDriver
│   ├── handsfree-driver-linux/      # Linux starter (AT-SPI2, Wayland / X11)
│   ├── handsfree-driver-windows/    # Windows starter (UI Automation, SendInput)
│   └── handsfree-cli/               # `handsfree-driver` stdio JSON runner
```

## Quick start

Requires Rust 1.78+.

```bash
cd drivers
cargo test
cargo run -p handsfree-cli -- --driver mock --capabilities
cargo run -p handsfree-cli -- --driver mock --read-screen
```

### Stdio JSON-RPC loop

Send one JSON request per line on stdin and read one JSON response per line on stdout:

```bash
printf '%s\n' \
  '{"op":"read_screen"}' \
  '{"op":"press_element","snapshot":1,"element_id":2}' \
  '{"op":"type_text","text":"hello world"}' \
  | cargo run -q -p handsfree-cli -- --driver mock --serve
```

## Protocol v1 operations

| `op` | Fields | Purpose |
|---|---|---|
| `capabilities` | none | Reports platform, display session, and supported operations |
| `read_screen` | none | Returns active window metadata, interactive elements, and a monotonic `stamp` |
| `screenshot` | `max_width?` | Returns a base64 image for vision fallback |
| `click` | `x`, `y`, `button?`, `clicks?` | Clicks at screen coordinates |
| `press_element` | `snapshot`, `element_id` | Activates an element from the latest `read_screen` snapshot (rejects stale stamps) |
| `type_text` | `text`, `snapshot?`, `element_id?` | Types text into the focused control or a targeted element |
| `shortcut` | `key`, `modifiers?` | Sends a keyboard shortcut (`ctrl`, `alt`, `shift`, `meta`) |
| `scroll` | `direction`, `amount?`, `x?`, `y?` | Scrolls `up`, `down`, `left`, or `right` |

## Good first contributions

See [CONTRIBUTING.md](CONTRIBUTING.md) for the Linux (AT-SPI2, `xdg-desktop-portal` / `libei`, X11) and Windows (`IUIAutomation`, `SendInput`, Windows Graphics Capture) starter checklist.
