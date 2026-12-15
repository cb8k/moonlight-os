# Moonlight OS — ESP32-S3 電子ペーパー向けオープンソース・ファームウェア

[![CI](https://github.com/kinggoer2088/moonlight-os/actions/workflows/ci.yml/badge.svg)](https://github.com/kinggoer2088/moonlight-os/actions/workflows/ci.yml)
![Moonlight OS](assets/social-preview.png)

[简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [English](README.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Español](README.es.md) | [Français](README.fr.md)

**Moonlight OS は Waveshare ESP32-S3-ePaper-3.97 向けのオープンソース電子ペーパー・ファームウェア**です。Rust 製で、中国語 UI、SD カードの電子書籍リーダー、スリープ壁紙管理、天気ページ、テキストチャットページ、音声アシスタント入口を備えています。現在のバージョンは interaction-polish-v2、最新リリースは [v0.1.0](https://github.com/kinggoer2088/moonlight-os/releases/tag/v0.1.0) です。

ESP32-S3 電子ペーパーボードを持っていて、デモが動くだけの基板ではなく、静かな中国語リーダー兼デスクトップ情報画面にしたい人向けに作られています。clone して 378 件のホスト単体テストでコードを検証し、そのままビルドして実機に書き込めます。

## 機能

- **中国語 UI リーダー**：SD カードの書籍を読み込み、3 段階の文字サイズ（中 / 大 / 特大）、800×480 モノクロパネル向け組版
- **スリープ壁紙**：SD カードとスマホから壁紙を管理。画像がなければ内蔵の空白画像で代替
- **天気・テキストチャットページ**：デスク情報を 1 画面で確認
- **音声アシスタント入口**：XiaoZhi ボード対応を進行中
- **完全オープンソース**：フォントビットマップ資産込み、clone してすぐテスト可能、CI で継続検証

## ハードウェア

| 項目 | 仕様 |
|---|---|
| ボード | Waveshare ESP32-S3-ePaper-3.97 |
| MCU | ESP32-S3 |
| ディスプレイ | 3.97 インチ電子ペーパー、800×480、1-bpp モノクロ |
| ストレージ | SD カード（書籍とスリープ画像） |

## クイックスタート

### まずテスト（ハードウェア不要）

```bash
git clone https://github.com/kinggoer2088/moonlight-os.git
cd moonlight-os/firmware
bash ./scripts/test-host.sh
```

stable Rust で 378 件のホスト単体テストを実行します。CI と同じコマンドです。

### ファームウェアのビルド

Espressif Rust ツールチェーン（`rust-toolchain.toml` で `esp` チャンネル、ターゲット `xtensa-esp32s3-espidf`）と ESP-IDF 5.5.3 が必要です：

```bash
cd firmware
export IDF_PATH="$HOME/esp/esp-idf-v5.5.3"
./scripts/build-moonlight-m0.sh
```

ビルドスクリプトは、個人情報をリポジトリに入れないため、リポジトリ外に置いた 2 つのプライベート入力を環境変数で受け取ります：`MOONLIGHT_WIFI_CONFIG`（Wi-Fi 設定）と `MOONLIGHT_SLEEP_BMP`（800×480 1-bpp スリープ画像）。スリープ画像がなければ空白画像が自動で組み込まれ、ビルドはそのまま成功します。SD カードのサンプルは `firmware/examples/sd-card/` にあります。

## プロジェクト構成

- `firmware/` — Rust ファームウェア本体。[aimindseye/rustmix-wave](https://github.com/aimindseye/rustmix-wave)（MIT）をベースに、中国語 UI・音声入口・ネットワーク設定などを追加
- `firmware/examples/sd-card/` — SD カード設定サンプルとスリープ画像
- `firmware/docs/licenses/` — フォントライセンス（Inter / Atkinson Hyperlegible / Literata / Noto Sans SC ビットマップ、SIL OFL 1.1）
- `docs/` — プロジェクト状況ドキュメント

## こんな人向け

- Waveshare ESP32-S3-ePaper-3.97 で中国語電子ペーパーリーダーを作りたい開発者
- ESP32-S3 + Rust + ESP-IDF の組み込み開発を学びたいエンジニア（完全なプロジェクト、フォント生成、CI ホストテストが参考になります）
- 天気・壁紙・チャットを表示する低消費電力デスクトップ画面が欲しい人

汎用 ESP32 デモと違い、Moonlight OS は実機で日常使用されている完成ファームウェアです。リーダー組版、フォント資産パイプライン、スリープ画像システム、378 件の単体テストを備えています。

## よくある質問 FAQ

**対応ハードウェアは？**
Waveshare ESP32-S3-ePaper-3.97（ESP32-S3 + 3.97 インチ 800×480 電子ペーパー）専用に開発・テストされています。他のボードはピンと表示ドライバの移植が必要です。

**無料でオープンソースですか？**
はい。コードは MIT ライセンス、フォント資産は SIL OFL 1.1 などのオープンライセンスです。商用利用や派生開発も帰属表示で可能です。

**ビルドと書き込み方法は？**
まず `bash ./scripts/test-host.sh` でホストテストを通してください。ファームウェアのビルドには Espressif Rust ツールチェーン（esp チャンネル）と ESP-IDF 5.5.3 が必要で、`firmware/scripts/build-moonlight-m0.sh` を実行します。詳細は上記クイックスタートを参照。

**クラウドサービスは必要ですか？**
読書や壁紙などの中核機能は完全オフラインで動作し、書籍と画像はローカル SD カードにあります。天気・チャット・音声機能のみネットワークが必要で、Wi-Fi 設定はビルド時に環境変数で注入され、コミットされません。

**UI の言語は？**
中国語です（Noto Sans SC ビットマップフォント内蔵）。ドキュメントは簡体字中国語、繁体字中国語、英語、日本語、韓国語、スペイン語、フランス語の 7 言語版があります。

## コントリビューション

Issue と PR を歓迎します。[CONTRIBUTING.md](CONTRIBUTING.md) を参照してください。まずは `good first issue` ラベルからどうぞ。

## ライセンス

MIT（フォント資産は SIL OFL 1.1 など。`firmware/docs/licenses/` 参照）。
