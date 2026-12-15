# Contributing to HandsFree Community Drivers

Everything under `drivers/` is licensed under **Apache-2.0**. Keep PRs small, focused on one capability at a time, and easy to verify on a real desktop session.

## Design rules

1. **Snapshot safety:** every `press_element` and targeted `type_text` must check that `snapshot` matches the driver's current `stamp`, returning `ErrorCode::StaleSnapshot` if the UI moved since `read_screen`.
2. **Explicit permissions:** never bypass OS permission prompts. If AT-SPI2, Wayland portal approval, or Windows UIA access is missing, return `ErrorCode::PermissionDenied` with a plain-English message.
3. **Zero network inside drivers:** drivers only inspect the local desktop and dispatch local input. Speech and model calls live outside the driver process.
4. **Keep dependencies lean:** gate OS-specific crates behind `[target.'cfg(target_os = "linux")'.dependencies]` or `[target.'cfg(target_os = "windows")'.dependencies]` so `cargo test` keeps passing on every platform.

## Linux roadmap (`handsfree-driver-linux`)

- [ ] `read_screen`: active window and interactive controls via AT-SPI2 over D-Bus (`atspi`)
- [ ] `press_element`: invoke AT-SPI2 `Action` interface when available
- [ ] `click` / `type_text` / `shortcut` / `scroll` on X11 via XTest
- [ ] `click` / `type_text` / `shortcut` / `scroll` on Wayland via `xdg-desktop-portal` RemoteDesktop + `libei`
- [ ] `screenshot`: `xdg-desktop-portal` Screenshot (Wayland) and X11 fallback

## Windows roadmap (`handsfree-driver-windows`)

- [ ] `read_screen`: foreground window and interactive tree via `IUIAutomation` (`windows` crate)
- [ ] `press_element`: `InvokePattern` / `TogglePattern` / `SelectionItemPattern`
- [ ] `click` / `scroll`: Win32 `SendInput` (`INPUT_MOUSE`)
- [ ] `type_text` / `shortcut`: Win32 `SendInput` (`KEYEVENTF_UNICODE` + virtual keys)
- [ ] `screenshot`: Windows Graphics Capture or DXGI Desktop Duplication

## Submitting a PR

1. Run `cargo test` from `drivers/`.
2. Include the OS, desktop environment or compositor, and a sample `--serve` JSON transcript in your PR description.
3. Open a discussion in [Discussions](https://github.com/mostly-media-apps/handsfree-app/discussions) first if you want to propose a protocol v2 change.
