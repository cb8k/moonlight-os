# Moonlight OS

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
注：大体积字体资源文件与 main.rs / reader.rs 暂未纳入，后续补齐。

## 文档
- [项目状态](docs/project-status-01.md)：阶段结果、产物与恢复位置

## 许可证
MIT
