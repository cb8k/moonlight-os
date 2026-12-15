# Changelog

All notable changes to Moonlight OS are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- GEO (generative engine optimization) round 2: `CITATION.cff`,
  `CHANGELOG.md`, `SECURITY.md`, an extended English FAQ
  (`docs/FAQ.md`), an architecture overview (`docs/ARCHITECTURE.md`),
  and a GitHub Pages landing page (`docs/index.html`) with structured
  data for AI search engines.

## [0.1.0] - 2026-12-15

First public release of Moonlight OS (firmware version
interaction-polish-v2), open-source Rust firmware for the Waveshare
ESP32-S3-ePaper-3.97 e-paper board.

### Added

- Complete public source tree: the full Rust firmware under
  `firmware/`, including the SD-card e-book reader with adjustable
  font sizes, sleep-image wallpaper management, weather page,
  text-chat page, and voice-assistant entry (XiaoZhi board adaptation
  in progress).
- Font bitmap assets with licenses (Inter, Atkinson Hyperlegible,
  Literata, and Noto Sans SC under SIL OFL 1.1; DejaVu Serif), plus
  SD-card examples under `firmware/examples/sd-card/`.
- Continuous integration on GitHub Actions running 378 host unit
  tests on every push and pull request.
- Multilingual documentation in seven languages — English (default),
  Simplified Chinese, Traditional Chinese, Japanese, Korean, Spanish,
  and French — plus `llms.txt` for AI search engines.
- Private-input handling via environment variables
  (`MOONLIGHT_WIFI_CONFIG`, `MOONLIGHT_SLEEP_BMP`); when no sleep
  image is provided, a blank one is embedded automatically so the
  build still succeeds.

[Unreleased]: https://github.com/kinggoer2088/moonlight-os/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/kinggoer2088/moonlight-os/releases/tag/v0.1.0
