# Moonlight OS — ESP32-S3 墨水屏开源固件

[![CI](https://github.com/kinggoer2088/moonlight-os/actions/workflows/ci.yml/badge.svg)](https://github.com/kinggoer2088/moonlight-os/actions/workflows/ci.yml)
![Moonlight OS](assets/social-preview.png)

[简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [English](README.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Español](README.es.md) | [Français](README.fr.md)

**Moonlight OS 是为微雪 Waveshare ESP32-S3-ePaper-3.97 开发的开源墨水屏固件**，用 Rust 编写，带中文界面、SD 卡电子书阅读器、休眠屏保图管理、天气页、文字对话页和语音助手入口。当前版本 interaction-polish-v2，最新发布 [v0.1.0](https://github.com/kinggoer2088/moonlight-os/releases/tag/v0.1.0)。

如果你有一块 ESP32-S3 墨水屏开发板，想把它做成一台安静的中文阅读器兼桌面信息屏，而不是一块只会刷 demo 的裸板，Moonlight OS 就是为这个场景写的：clone 下来先跑 378 个主机单元测试验证代码，再按构建说明刷进设备。

## 功能

- **中文界面阅读器**：读取 SD 卡里的书，三档字号（中 / 大 / 特大），为 800×480 黑白墨水屏排版优化
- **休眠屏保图**：SD 卡休眠图管理，手机端管理屏保，缺图时自动用内置空白图兜底
- **天气页与文字对话页**：桌面信息一屏看完
- **语音助手入口**：小智（XiaoZhi）板型适配进行中
- **完整开源源码**：含字体点阵资产，clone 即可跑测试，CI 持续验证

## 硬件要求

| 项目 | 规格 |
|---|---|
| 开发板 | Waveshare ESP32-S3-ePaper-3.97 |
| 主控 | ESP32-S3 |
| 屏幕 | 3.97 英寸墨水屏，800×480，1-bpp 黑白 |
| 存储 | SD 卡（书籍与休眠图） |

## 快速开始

### 先跑测试（不需要硬件）

```bash
git clone https://github.com/kinggoer2088/moonlight-os.git
cd moonlight-os/firmware
bash ./scripts/test-host.sh
```

378 个主机单元测试，stable Rust 即可运行，CI 同款命令。

### 构建固件

需要 Espressif Rust 工具链（`rust-toolchain.toml` 指定 `esp` channel，目标 `xtensa-esp32s3-espidf`）与 ESP-IDF 5.5.3：

```bash
cd firmware
export IDF_PATH="$HOME/esp/esp-idf-v5.5.3"
./scripts/build-moonlight-m0.sh
```

构建脚本接受两个私有输入（放在仓库外，通过环境变量传入，避免把个人信息提交进仓库）：`MOONLIGHT_WIFI_CONFIG`（Wi-Fi 配置）和 `MOONLIGHT_SLEEP_BMP`（800×480 1-bpp 休眠图）。不提供休眠图时，构建会自动嵌入一张空白图，固件照常编译。SD 卡示例配置见 `firmware/examples/sd-card/`。

## 项目结构

- `firmware/` — 固件源码（Rust），基于开源项目 [aimindseye/rustmix-wave](https://github.com/aimindseye/rustmix-wave)（MIT）本地修改：中文界面、语音入口、网络配网等
- `firmware/examples/sd-card/` — SD 卡示例配置与休眠图
- `firmware/docs/licenses/` — 字体许可证（Inter / Atkinson Hyperlegible / Literata / Noto Sans SC 点阵，SIL OFL 1.1）
- `docs/` — 项目状态文档

## 适合谁 / 使用场景

- 有 Waveshare ESP32-S3-ePaper-3.97、想做中文墨水屏阅读器的开发者
- 想研究 ESP32-S3 + Rust + ESP-IDF 嵌入式开发的工程师：完整工程、字体点阵生成、CI 主机测试都有现成参考
- 想做低功耗桌面信息屏（天气、屏保、对话）的人

和通用 ESP32 demo 工程的区别：Moonlight OS 是长期在真机上用的完整固件，有阅读器排版、字体资产管线、休眠图系统和 378 个单元测试，不是点灯示例。

## 常见问题 FAQ

**Moonlight OS 支持什么硬件？**
只针对微雪 Waveshare ESP32-S3-ePaper-3.97（ESP32-S3 + 3.97 英寸 800×480 墨水屏）开发和测试，其他板子需要自行适配引脚与屏幕驱动。

**Moonlight OS 是免费开源的吗？**
是。代码 MIT 许可证，字体资产为 SIL OFL 1.1 等开放许可证，商用和二次开发都可以，保留版权声明即可。

**怎么构建和刷机？**
先 `bash ./scripts/test-host.sh` 跑通主机测试；固件构建需要 Espressif Rust 工具链（esp channel）+ ESP-IDF 5.5.3，运行 `firmware/scripts/build-moonlight-m0.sh`，细节见上文「快速开始」。

**需要云服务吗？**
阅读、屏保等核心功能离线可用，书籍和图片都在本地 SD 卡。天气、对话、语音助手等联网功能才需要网络，Wi-Fi 配置通过环境变量在构建时注入，不进仓库。

**界面是什么语言？**
中文界面，含 Noto Sans SC 中文字体点阵。文档提供简体中文、繁體中文、English、日本語、한국어、Español、Français 七种语言版本。

## 贡献

欢迎 issue 和 PR，见 [CONTRIBUTING.md](CONTRIBUTING.md)。新手可以从标了 `good first issue` 的任务开始。

## 许可证

MIT（字体资产为 SIL OFL 1.1 等，见 `firmware/docs/licenses/`）。
