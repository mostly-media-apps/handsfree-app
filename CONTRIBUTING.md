# Contributing to HandsFree Open (Windows)

Everything on the `windows` branch is licensed under **Apache-2.0**. Keep PRs small, focused on one capability at a time, and easy to verify on Windows 10 or 11.

## Design rules

1. **Snapshot safety:** every `press_element` and targeted `type_text` must verify that `snapshot` matches the driver's current `stamp`, returning `ErrorCode::StaleSnapshot` if the UI moved since `read_screen`.
2. **Respect UIPI & permissions:** if an administrator window blocks input injection, return `ErrorCode::PermissionDenied` with a clear message instead of failing silently.
3. **Keep OS dependencies clean:** gate Windows-only crates behind `[target.'cfg(target_os = "windows")'.dependencies]` when possible so `handsfree-protocol` and `handsfree-brain` stay portable.

## Windows roadmap

- [ ] `handsfree-driver-windows`: `read_screen` via `IUIAutomation` (`windows` crate)
- [ ] `handsfree-driver-windows`: `press_element` via `InvokePattern` / `TogglePattern` / `SelectionItemPattern`
- [ ] `handsfree-driver-windows`: `click` and `scroll` via Win32 `SendInput` (`INPUT_MOUSE`)
- [ ] `handsfree-driver-windows`: `type_text` and `shortcut` via `SendInput` (`KEYEVENTF_UNICODE`)
- [ ] `handsfree-driver-windows`: `screenshot` via Windows Graphics Capture or DXGI Desktop Duplication
- [ ] `handsfree-ui`: live WASAPI / `cpal` mic capture wired into `handsfree-brain` STT

## Submitting a PR

1. Target the `windows` branch.
2. Run `cargo test --workspace`.
3. Include your Windows version, DPI scale, and a short test log in your PR description.
