# Moonlight OS — Architecture Overview

Moonlight OS is open-source Rust firmware for the Waveshare
ESP32-S3-ePaper-3.97 (ESP32-S3, 3.97" 800×480 1-bpp e-paper). This
document describes how the repository is organized and how the
firmware is built and tested, at a level that stays accurate without
mirroring every module.

## Repository layout

- `firmware/` — the Rust firmware itself: application pages (reader,
  weather, text chat, voice-assistant entry), display rendering for
  the monochrome panel, SD-card access, and network provisioning. It
  is based on aimindseye/rustmix-wave (MIT) with local changes for the
  Chinese UI, voice entry, and network provisioning.
- `firmware/examples/sd-card/` — example SD-card content (config and
  sleep image) showing what the device expects on the card.
- `firmware/docs/licenses/` — licenses for the bundled font assets.
- `firmware/scripts/` — build and test entry points, including the
  host test script and the firmware build script.
- `docs/` — project documentation, including this file, the FAQ, and
  the GitHub Pages landing page.

## Rendering and fonts

The panel is 1-bit monochrome, so text is rendered from pre-generated
bitmap font assets rather than runtime font rasterization. The
bundled families are Inter, Atkinson Hyperlegible, Literata, and
Noto Sans SC (for the Chinese UI) under SIL OFL 1.1, plus DejaVu
Serif; license texts live in `firmware/docs/licenses/`. The reader
offers three font sizes, each backed by its own bitmap set, and
typesetting logic is shared between the device build and the host
tests.

## Build-time embedded resources

A `build.rs` step embeds binary resources into the firmware image,
notably the CJK font bitmaps and the sleep image. Private inputs are
kept outside the repository and passed through environment variables
at build time — for example `MOONLIGHT_SLEEP_BMP` for a personal
800×480 1-bpp sleep image and `MOONLIGHT_WIFI_CONFIG` for Wi-Fi
configuration. When no sleep image is provided, the build embeds a
generated blank image instead, so a clean clone always builds.

## Host tests and CI

Logic that does not need the hardware — typesetting, page state,
image handling, and similar pure code — is covered by 378 host unit
tests that run on stable Rust:

```bash
cd firmware && bash ./scripts/test-host.sh
```

GitHub Actions CI runs the same command on every push and pull
request, so contributors can verify changes without owning the board.

## Firmware build

Building the flashable firmware requires the Espressif Rust toolchain
(the `esp` channel, target `xtensa-esp32s3-espidf`, pinned by
`rust-toolchain.toml`) and ESP-IDF 5.5.3:

```bash
cd firmware
export IDF_PATH="$HOME/esp/esp-idf-v5.5.3"
./scripts/build-moonlight-m0.sh
```

## Data flow at runtime

Books and sleep images live on the SD card and are read locally, so
the reader and wallpaper work fully offline. Network features —
weather, text chat, and the voice-assistant entry (XiaoZhi board
adaptation in progress) — use the Wi-Fi configuration injected at
build time. Sleep images can also be managed from a phone.
