<p align="center">
  <a href="https://handsfree.one">
    <img src="assets/banner.jpg" alt="HandsFree — Control your Mac by voice, offline by default" width="100%" />
  </a>
</p>

<p align="center">
  <a href="https://handsfree.one"><strong>handsfree.one</strong></a>
  &nbsp;·&nbsp;
  <a href="https://github.com/mostly-media-apps/handsfree-app/issues/new?template=bug.yml">Report a bug</a>
  &nbsp;·&nbsp;
  <a href="https://github.com/mostly-media-apps/handsfree-app/issues/new?template=feature.yml">Request a feature</a>
  &nbsp;·&nbsp;
  <a href="https://github.com/mostly-media-apps/handsfree-app/discussions">Discussions</a>
  &nbsp;·&nbsp;
  <a href="https://handsfree.one/rewards">Bug rewards</a>
</p>

---

Public feedback and bug tracker for **HandsFree** (voice control for Apple Silicon Macs on macOS 26+). The app's source code is private; this repository is where you report bugs, request features, and follow fixes.

> [!TIP]
> **Help fix a bug, give a friend HandsFree.**
> If your report helps us fix a bug or a crash, we send you a free HandsFree licence to give to a friend. [How it works →](https://handsfree.one/rewards)

## How it works

Everything below runs on your Mac. No audio, screenshots or text are sent to a server, and it keeps working with Wi-Fi off.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-dark.png">
    <img src="assets/how-it-works-light.png" alt="How HandsFree works: you say it after the wake word, speech becomes text on your Mac, HandsFree reads the screen and picks what to press with an instant match or a local model, then presses it and checks the result, trying again on the fresh screen if it missed. It asks before anything you can't undo." width="100%">
  </picture>
</p>


1. **Hear.** HandsFree listens for its wake word, then turns your words into text with on-device speech recognition.
2. **Read.** It reads the window in front through macOS Accessibility: button names, fields, menus and links. With Screen Recording on, it can also read text drawn on screen.
3. **Decide.** Common commands like "scroll down", "open Safari" or "press Send" match instantly. Anything else goes to a small model that runs on your Mac and picks what to press.
4. **Act and check.** It presses the control through Accessibility, or clicks, types and scrolls like you would, then looks at the screen again to confirm it worked. It asks before anything you can't undo, like sending or deleting.

## Where to report

| What you need | Best place |
|---|---|
| **Crash or bug with logs** | In HandsFree, choose **Settings → General → Report a problem** (opens an email draft to `bugs@handsfree.one` with the last 24 hours of logs and crash reports — you see everything before pressing Send). |
| **Public bug report** | [Open a bug report](https://github.com/mostly-media-apps/handsfree-app/issues/new?template=bug.yml) here so others can follow the fix. |
| **Feature request or idea** | [Request a feature](https://github.com/mostly-media-apps/handsfree-app/issues/new?template=feature.yml) or join [Discussions](https://github.com/mostly-media-apps/handsfree-app/discussions). |
| **Licences, refunds, or anything private** | Email [support@handsfree.one](mailto:support@handsfree.one). Never post a licence key in a public issue. |

## Before posting logs publicly

Issues here are public. Check any log snippet before pasting it so it does not include private window titles, contact names, or licence keys. For anything private, use the in-app **Report a problem** email draft instead.

## Requirements

- Apple Silicon Mac (M1 or newer)
- macOS 26 or newer
- One-time licence for up to 3 personal Macs — [handsfree.one](https://handsfree.one)

## Community Linux & Windows ports (Rust, Apache-2.0)

Want voice control on Linux or Windows? We maintain open-source **Apache-2.0 Rust app skeletons** on separate branches so the community can build native ports right away — complete with a runnable desktop UI, pluggable STT (Whisper HTTP / local CLI), pluggable Vision & Action models (Ollama, LM Studio, llama.cpp, OpenRouter, OpenAI), a live Screen Inspector, and a typed OS driver protocol:

- **[`linux` branch](https://github.com/mostly-media-apps/handsfree-app/tree/linux)** — Rust workspace + starter driver for **AT-SPI2 / Wayland / X11**
- **[`windows` branch](https://github.com/mostly-media-apps/handsfree-app/tree/windows)** — Rust workspace + starter driver for **Windows UI Automation / SendInput / WGC**

The macOS app ([handsfree.one](https://handsfree.one)) and its private voice/decision engine remain closed source; everything on the `linux` and `windows` branches is Apache-2.0.
