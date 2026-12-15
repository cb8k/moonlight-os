# Moonlight OS — ESP32-S3 電子紙開源韌體

[![CI](https://github.com/kinggoer2088/moonlight-os/actions/workflows/ci.yml/badge.svg)](https://github.com/kinggoer2088/moonlight-os/actions/workflows/ci.yml)
![Moonlight OS](assets/social-preview.png)

[简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [English](README.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Español](README.es.md) | [Français](README.fr.md)

**Moonlight OS 是為微雪 Waveshare ESP32-S3-ePaper-3.97 開發的開源電子紙韌體**，以 Rust 撰寫，具備中文介面、SD 卡電子書閱讀器、休眠屏保圖管理、天氣頁、文字對話頁與語音助理入口。目前版本 interaction-polish-v2，最新發布 [v0.1.0](https://github.com/kinggoer2088/moonlight-os/releases/tag/v0.1.0)。

如果你有一塊 ESP32-S3 電子紙開發板，想把它做成一台安靜的中文閱讀器兼桌面資訊螢幕，而不是一塊只會跑 demo 的裸板，Moonlight OS 就是為這個場景寫的：先 clone 下來跑 378 個主機單元測試驗證程式碼，再依建置說明燒錄進裝置。

## 功能

- **中文介面閱讀器**：讀取 SD 卡裡的書，三段字級（中 / 大 / 特大），為 800×480 黑白電子紙排版最佳化
- **休眠屏保圖**：SD 卡休眠圖管理、手機端管理屏保，缺圖時自動以內建空白圖兜底
- **天氣頁與文字對話頁**：桌面資訊一屏看完
- **語音助理入口**：小智（XiaoZhi）板型適配進行中
- **完整開源原始碼**：含字型點陣資產，clone 即可跑測試，CI 持續驗證

## 硬體需求

| 項目 | 規格 |
|---|---|
| 開發板 | Waveshare ESP32-S3-ePaper-3.97 |
| 主控 | ESP32-S3 |
| 螢幕 | 3.97 吋電子紙，800×480，1-bpp 黑白 |
| 儲存 | SD 卡（書籍與休眠圖） |

## 快速開始

### 先跑測試（不需要硬體）

```bash
git clone https://github.com/kinggoer2088/moonlight-os.git
cd moonlight-os/firmware
bash ./scripts/test-host.sh
```

378 個主機單元測試，stable Rust 即可執行，與 CI 同一指令。

### 建置韌體

需要 Espressif Rust 工具鏈（`rust-toolchain.toml` 指定 `esp` channel，目標 `xtensa-esp32s3-espidf`）與 ESP-IDF 5.5.3：

```bash
cd firmware
export IDF_PATH="$HOME/esp/esp-idf-v5.5.3"
./scripts/build-moonlight-m0.sh
```

建置腳本接受兩個私有輸入（放在倉庫外，透過環境變數傳入，避免個人資訊進版控）：`MOONLIGHT_WIFI_CONFIG`（Wi-Fi 設定）與 `MOONLIGHT_SLEEP_BMP`（800×480 1-bpp 休眠圖）。不提供休眠圖時會自動嵌入空白圖，韌體照常編譯。SD 卡範例設定見 `firmware/examples/sd-card/`。

## 專案結構

- `firmware/` — 韌體原始碼（Rust），基於開源專案 [aimindseye/rustmix-wave](https://github.com/aimindseye/rustmix-wave)（MIT）本地修改：中文介面、語音入口、網路配網等
- `firmware/examples/sd-card/` — SD 卡範例設定與休眠圖
- `firmware/docs/licenses/` — 字型授權（Inter / Atkinson Hyperlegible / Literata / Noto Sans SC 點陣，SIL OFL 1.1）
- `docs/` — 專案狀態文件

## 適合誰 / 使用場景

- 有 Waveshare ESP32-S3-ePaper-3.97、想做中文電子紙閱讀器的開發者
- 想研究 ESP32-S3 + Rust + ESP-IDF 嵌入式開發的工程師：完整工程、字型點陣產生、CI 主機測試都有現成參考
- 想做低功耗桌面資訊螢幕（天氣、屏保、對話）的人

與通用 ESP32 demo 工程不同：Moonlight OS 是長期在真機上使用的完整韌體，有閱讀器排版、字型資產管線、休眠圖系統與 378 個單元測試，不是點燈範例。

## 常見問題 FAQ

**Moonlight OS 支援什麼硬體？**
只針對微雪 Waveshare ESP32-S3-ePaper-3.97（ESP32-S3 + 3.97 吋 800×480 電子紙）開發與測試，其他板子需自行適配腳位與螢幕驅動。

**Moonlight OS 是免費開源的嗎？**
是。程式碼 MIT 授權，字型資產為 SIL OFL 1.1 等開放授權，商用與二次開發都可以，保留版權聲明即可。

**怎麼建置與燒錄？**
先 `bash ./scripts/test-host.sh` 跑通主機測試；韌體建置需要 Espressif Rust 工具鏈（esp channel）+ ESP-IDF 5.5.3，執行 `firmware/scripts/build-moonlight-m0.sh`，細節見上文「快速開始」。

**需要雲端服務嗎？**
閱讀、屏保等核心功能可離線使用，書籍與圖片都在本地 SD 卡。天氣、對話、語音助理等連網功能才需要網路，Wi-Fi 設定在建置時以環境變數注入，不進倉庫。

**介面是什麼語言？**
中文介面，含 Noto Sans SC 中文字型點陣。文件提供簡體中文、繁體中文、English、日本語、한국어、Español、Français 七種語言版本。

## 貢獻

歡迎 issue 與 PR，見 [CONTRIBUTING.md](CONTRIBUTING.md)。新手可從標了 `good first issue` 的任務開始。

## 授權

MIT（字型資產為 SIL OFL 1.1 等，見 `firmware/docs/licenses/`）。
