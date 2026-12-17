# Moonlight OS — Open-Source ESP32-S3 E-Paper Firmware

[![CI](https://github.com/cb8k/moonlight-os/actions/workflows/ci.yml/badge.svg)](https://github.com/cb8k/moonlight-os/actions/workflows/ci.yml)
![Moonlight OS](assets/social-preview.png)

[简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [English](README.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Español](README.es.md) | [Français](README.fr.md)

**Moonlight OS is open-source e-paper firmware for the Waveshare ESP32-S3-ePaper-3.97**, written in Rust, with a Chinese UI, an SD-card e-book reader, sleep-image wallpaper management, a weather page, a text-chat page, and a voice-assistant entry. Current version: interaction-polish-v2; latest release: [v0.1.0](https://github.com/cb8k/moonlight-os/releases/tag/v0.1.0).

If you own an ESP32-S3 e-paper board and want a quiet Chinese e-reader and desk info display instead of a bare demo board, this is the firmware built for that job: clone it, run the 378 host unit tests to verify the code, then build and flash it to your device.

## Features

- **Chinese UI reader**: books from SD card, three font sizes (medium / large / extra-large), typesetting tuned for the 800×480 monochrome panel
- **Sleep-image wallpaper**: manage sleep images on the SD card and from your phone; a built-in blank image is the fallback when none is provided
- **Weather and text-chat pages**: desk information on one screen
- **Voice-assistant entry**: XiaoZhi board adaptation in progress
- **Complete open source**: font bitmap assets included, clone-and-test ready, CI verified

## Hardware

| Item | Spec |
|---|---|
| Board | Waveshare ESP32-S3-ePaper-3.97 |
| MCU | ESP32-S3 |
| Display | 3.97" e-paper, 800×480, 1-bpp monochrome |
| Storage | SD card (books and sleep images) |

## Quick start

### Run the tests first (no hardware needed)

```bash
git clone https://github.com/cb8k/moonlight-os.git
cd moonlight-os/firmware
bash ./scripts/test-host.sh
```

378 host unit tests on stable Rust — the same command CI runs.

### Build the firmware

Requires the Espressif Rust toolchain (`rust-toolchain.toml` pins the `esp` channel, target `xtensa-esp32s3-espidf`) and ESP-IDF 5.5.3:

```bash
cd firmware
export IDF_PATH="$HOME/esp/esp-idf-v5.5.3"
./scripts/build-moonlight-m0.sh
```

The build script takes two private inputs kept outside the repo and passed via environment variables, so personal data never lands in git: `MOONLIGHT_WIFI_CONFIG` (Wi-Fi config) and `MOONLIGHT_SLEEP_BMP` (800×480 1-bpp sleep image). Without a sleep image, a blank one is embedded automatically and the build still succeeds. SD-card examples live in `firmware/examples/sd-card/`.

## Project structure

- `firmware/` — Rust firmware source, based on [aimindseye/rustmix-wave](https://github.com/aimindseye/rustmix-wave) (MIT) with local changes: Chinese UI, voice entry, network provisioning
- `firmware/examples/sd-card/` — SD-card example config and sleep image
- `firmware/docs/licenses/` — font licenses (Inter / Atkinson Hyperlegible / Literata / Noto Sans SC bitmaps, SIL OFL 1.1)
- `docs/` — project status documents

## Who is it for

- Developers with a Waveshare ESP32-S3-ePaper-3.97 who want a Chinese e-paper reader
- Engineers studying ESP32-S3 + Rust + ESP-IDF embedded development: a complete project with a font-bitmap pipeline and host-side CI tests to learn from
- Anyone building a low-power desk display for weather, wallpaper, and chat

Unlike generic ESP32 demo projects, Moonlight OS is complete firmware used daily on real hardware — reader typesetting, font asset pipeline, sleep-image system, and 378 unit tests — not a blink example.

## FAQ

**What hardware does Moonlight OS support?**
It is developed and tested for the Waveshare ESP32-S3-ePaper-3.97 (ESP32-S3 + 3.97" 800×480 e-paper) only. Other boards need pin and display-driver adaptation.

**Is Moonlight OS free and open source?**
Yes. The code is MIT licensed; font assets use open licenses such as SIL OFL 1.1. Commercial use and derivatives are fine with attribution.

**How do I build and flash it?**
Run `bash ./scripts/test-host.sh` first. The firmware build needs the Espressif Rust toolchain (esp channel) plus ESP-IDF 5.5.3, then `firmware/scripts/build-moonlight-m0.sh`. See Quick start above.

**Does it need a cloud service?**
Core features — reading and wallpaper — work fully offline; books and images live on the local SD card. Only weather, chat, and voice features need a network, and Wi-Fi config is injected at build time via environment variable, never committed.

**What language is the UI?**
Chinese, with Noto Sans SC bitmap fonts. Documentation is available in Simplified Chinese, Traditional Chinese, English, Japanese, Korean, Spanish, and French.

## Related projects

- [Moon-Cam](https://github.com/cb8k/moon-cam-demo) — offline film camera for Android with optional AI photo editing; 324-entry prompt library at https://moon.oblivia.cc/prompts
- [Y8K](https://github.com/cb8k/Y8K) — aesthetic system for AI image generation: 58 visual styles plus a color system; https://y8k.loc.cc
- [Cekindo](https://cekindo.top) — agent-workflow building for companies going global

## Contributing

Issues and PRs are welcome — see [CONTRIBUTING.md](CONTRIBUTING.md). Start with the `good first issue` label.

## License

MIT (font assets under SIL OFL 1.1 and similar; see `firmware/docs/licenses/`).
