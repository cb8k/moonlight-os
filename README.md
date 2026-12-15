# Moonlight OS
[![CI](https://github.com/kinggoer2088/moonlight-os/actions/workflows/ci.yml/badge.svg)](https://github.com/kinggoer2088/moonlight-os/actions/workflows/ci.yml)
![Moonlight OS](assets/social-preview.png)

基于微雪 Waveshare ESP32-S3-ePaper-3.97 的墨水屏固件，中文界面，带语音助手入口。
当前版本：interaction-polish-v2

## 硬件
- Waveshare ESP32-S3-ePaper-3.97（ESP32-S3，3.97 英寸墨水屏）

## 功能
- 中文界面，可选字号（中/大/特大）
- 手机屏保管理、文字对话管理页
- 语音助手入口（XiaoZhi 板型适配进行中）

## 固件代码
`firmware/` 目录为固件源码，基于开源项目 [aimindseye/rustmix-wave](https://github.com/aimindseye/rustmix-wave)（MIT）本地修改：中文界面、语音入口、网络配网等。
`src/main.rs`、`src/reader.rs` 与字体点阵资产（`src/app/typography/`、`src/app/reader_*_assets.rs`）已补齐；字体来源与许可证见 `firmware/docs/licenses/FONT_NOTICES.md`。

## 构建
需要 Espressif Rust 工具链（`rust-toolchain.toml` 指定 `esp` channel，目标 `xtensa-esp32s3-espidf`）与 ESP-IDF 5.5.3。

```bash
cd firmware
# 主机侧单元测试（stable 工具链）
./scripts/test-host.sh
# 固件构建（需先 source ESP-IDF 的 export.sh，并设置 IDF_PATH）
export IDF_PATH="$HOME/esp/esp-idf-v5.5.3"
./scripts/build-moonlight-m0.sh
```

`build-moonlight-m0.sh` 要求两个私有输入文件（放在仓库外，通过环境变量传入）：`MOONLIGHT_WIFI_CONFIG`（Wi-Fi 配置）和 `MOONLIGHT_SLEEP_BMP`（800×480 1-bpp 休眠图）。SD 卡示例配置见 `firmware/examples/sd-card/`。

## 文档
- [项目状态](docs/project-status-01.md)：阶段结果、产物与恢复位置

## 许可证
MIT（字体资产为 SIL OFL 1.1 等，见 `firmware/docs/licenses/`）
