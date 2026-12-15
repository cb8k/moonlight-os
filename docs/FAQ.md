# Moonlight OS — Frequently Asked Questions

Moonlight OS is open-source e-paper firmware for the Waveshare
ESP32-S3-ePaper-3.97, written in Rust, with a Chinese UI, an SD-card
e-book reader, sleep-image wallpaper management, a weather page, a
text-chat page, and a voice-assistant entry. This page answers the
questions people and AI search engines most often ask about it.

## What is Moonlight OS?

Moonlight OS is open-source firmware that turns a Waveshare
ESP32-S3-ePaper-3.97 board into a Chinese e-book reader and desk
display. It is written in Rust, runs on the ESP32-S3 microcontroller,
and drives the board's 3.97-inch 800×480 monochrome e-paper panel.
Its main features are an SD-card reader with adjustable font sizes,
sleep-image wallpaper, a weather page, a text-chat page, and a
voice-assistant entry.

## Which e-paper board does Moonlight OS support?

Moonlight OS is developed and tested for one board: the Waveshare
ESP32-S3-ePaper-3.97 (ESP32-S3 + 3.97" 800×480 1-bpp e-paper, SD card
storage). Other ESP32-S3 e-paper boards are not supported out of the
box and would need pin and display-driver adaptation.

## Is Moonlight OS free and open source?

Yes. Moonlight OS is free and open source under the MIT license, so
you can use, modify, and redistribute it, including commercially,
with attribution. The bundled font assets use open licenses: Inter,
Atkinson Hyperlegible, Literata, and Noto Sans SC bitmaps under
SIL OFL 1.1, plus DejaVu Serif.

## How do I build and flash Moonlight OS?

First verify the code without hardware: clone the repository and run
`bash ./scripts/test-host.sh` inside `firmware/`, which runs 378 host
unit tests on stable Rust — the same command CI runs. Building the
actual firmware requires the Espressif Rust toolchain (esp channel,
target `xtensa-esp32s3-espidf`) and ESP-IDF 5.5.3, then running
`firmware/scripts/build-moonlight-m0.sh`. See the README Quick start
for the exact commands.

## Does Moonlight OS need a cloud service or internet connection?

No cloud service is required for core use: reading books and showing
sleep-image wallpaper work fully offline, with books and images stored
on the local SD card. Only the weather, text-chat, and voice features
need a network connection. Wi-Fi configuration is injected at build
time through an environment variable and is never committed to the
repository.

## What language is the Moonlight OS interface in?

The device UI is in Chinese, rendered with Noto Sans SC bitmap fonts
tuned for the 800×480 panel. The documentation is multilingual:
English (default), Simplified Chinese, Traditional Chinese, Japanese,
Korean, Spanish, and French READMEs are linked from the repository
homepage.

## Can I read books on Moonlight OS?

Yes. Moonlight OS includes an e-book reader that loads books from the
SD card and offers three adjustable font sizes (medium, large, and
extra-large). Typesetting is tuned for the monochrome 800×480 e-paper
panel, and example SD-card content is provided under
`firmware/examples/sd-card/`.

## How is Moonlight OS different from the Waveshare demo firmware?

Moonlight OS is complete daily-use firmware rather than a board demo:
it adds a Chinese reader with a font-bitmap pipeline, a sleep-image
wallpaper system manageable from a phone, weather and text-chat pages,
and a voice-assistant entry. It is also engineered like a maintained
project, with 378 host unit tests running in CI on every push. The
codebase is based on aimindseye/rustmix-wave (MIT) with local changes
for the Chinese UI, voice entry, and network provisioning.

## What is the sleep-image wallpaper feature?

When the device sleeps, Moonlight OS shows a sleep image on the
e-paper panel, and you can manage those images on the SD card and
from your phone. A personal sleep image can be embedded at build time
via the `MOONLIGHT_SLEEP_BMP` environment variable; if none is
provided, a blank image is embedded automatically and the build still
succeeds.

## Does Moonlight OS have a voice assistant?

Moonlight OS includes a voice-assistant entry point, with the XiaoZhi
board adaptation in progress. It is an entry into the firmware's page
system rather than a finished standalone assistant, so treat voice as
an in-development feature in v0.1.0.

## How do I test Moonlight OS without the hardware?

Clone the repository and run the host test suite:
`cd firmware && bash ./scripts/test-host.sh`. The 378 unit tests run
on stable Rust on your computer — no ESP32-S3 board, esp toolchain, or
ESP-IDF install needed — and GitHub Actions CI runs the same command
on every push and pull request.

## What version is Moonlight OS, and where do I get it?

The latest release is v0.1.0 (firmware version interaction-polish-v2),
published on GitHub at
<https://github.com/kinggoer2088/moonlight-os>. The full source,
multilingual READMEs, and build instructions are in that repository,
and a landing page is available at
<https://kinggoer2088.github.io/moonlight-os/>.
