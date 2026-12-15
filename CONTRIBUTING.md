# Contributing to HandsFree Open (Linux)

Everything on the `linux` branch is licensed under **Apache-2.0**. Keep PRs small, focused on one capability at a time, and easy to verify on a real Linux desktop.

## Design rules

1. **Snapshot safety:** every `press_element` and targeted `type_text` must verify that `snapshot` matches the driver's current `stamp`, returning `ErrorCode::StaleSnapshot` if the UI moved since `read_screen`.
2. **Respect permissions:** never bypass portal or accessibility dialogs. If AT-SPI2 or Wayland portal approval is missing, return `ErrorCode::PermissionDenied` with a clear message.
3. **Keep OS dependencies clean:** gate Linux-only crates behind `[target.'cfg(target_os = "linux")'.dependencies]` when possible so `handsfree-protocol` and `handsfree-brain` stay portable.

## Linux roadmap

- [ ] `handsfree-driver-linux`: `read_screen` via AT-SPI2 over D-Bus (`atspi`)
- [ ] `handsfree-driver-linux`: `press_element` via AT-SPI2 `Action` interface
- [ ] `handsfree-driver-linux`: X11 input (`click`, `type_text`, `shortcut`, `scroll`) via XTest
- [ ] `handsfree-driver-linux`: Wayland input via `xdg-desktop-portal` RemoteDesktop + `libei`
- [ ] `handsfree-driver-linux`: `screenshot` via `xdg-desktop-portal` Screenshot (Wayland) and X11 fallback
- [ ] `handsfree-ui`: live PipeWire / `cpal` mic capture wired into `handsfree-brain` STT

## Submitting a PR

1. Target the `linux` branch.
2. Run `cargo test --workspace`.
3. Include your distro, compositor (Wayland/X11), and a short test log in your PR description.
