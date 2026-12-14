# Moonlight OS 项目状态

> **2026-11-23 用户目标变更：AI 每日订阅阅读优先。** 语音助手降为可选功能，旧文档“优先语音”的排序不再执行。先交付真实来源中文样刊、舒适排版及字体切换，再验收每日同步到 TF 卡和离线阅读；CrossMux 重新成为阅读底座的首要评估候选。硬件配置、驱动、证据边界与新验收顺序见 [硬件与订阅阅读需求](HARDWARE-AND-SUBSCRIPTION-READER-2026-11-23.md)。截至 2026-11-30，已将订阅候选刷入目标设备并读回构建编号；屏幕、联网和内容同步仍需现场功能验收。

更新时间：2026-11-30（Asia/Shanghai）

## 2026-12-01 固件盘点与旧产物清理

- 旧编译镜像/ELF 清理记录及逐文件哈希：[旧固件清理记录](~/.local/share/moonlight-os/builds/crossmux-27d5481-macbook/artifacts/network-candidate/reader-release/Moonlight-Waveshare397-b0b67730cc06b158/old-firmware-cleanup-2026-12-01.md)。删除 8 个被当前版替代的旧二进制，释放约 255.8 MiB；当前固件、源码、TF 内容、两份完整 16 MiB 备份与旧槽快照保留。
- 当前版本完整功能审计：[固件功能与验证复盘](~/.local/share/moonlight-os/builds/crossmux-27d5481-macbook/artifacts/network-candidate/reader-release/Moonlight-Waveshare397-b0b67730cc06b158/firmware-review-2026-12-01.md)。结论：构建、双槽写入哈希、启动和串口构建号已验证；屏幕、Wi-Fi 实际联网、实体按键、订阅读取与图片屏保尚未在真机闭环。设备端 AI 语音/ASR/音乐播放器未实现；游戏仅默认隐藏，代码仍在。
- 状态协议缺陷：`MOONLIGHT_STATUS` 中 `largeUi:true` 是写死常量，不读取当前 UI 档位；`fontPt` 是阅读器字号，不是界面字号。详见审计报告。旧计划文档中关于“当前不自动连接/没有订阅入口”的 b902 结论已标成历史状态。

### 2026-12-01 订阅源与阅读字号补充

- 本机 Bridge 的订阅配置现启用宝玉 @dotey 个人站点、阮一峰科技爱好者周刊、量子位 AI 资讯、听说了吗？中文 AI 解读四个公开 RSS；各源均已逐条抓取并解析通过（分别 50、3、9、30 条）。量子位与“听说了吗？”地址来自 GitHub 公开订阅目录/清单。InfoQ 当前无法连接，已停用但保留配置；AIHOT、机器之心 RSSHub、我爱自然语言处理等候选分别出现 HTTP 406、无法连接或解析失败，未导入。RSSHub X 路由仍不可用；宝玉博客 RSS 不等于 X 时间线。配置主题为 AI、大模型、Agent、AI 工具，时刻 07:30 Asia/Shanghai。
- Bridge 生成状态已有 2026-12-01 EPUB（8 篇，SHA-256 `983206015e8b0b5f6a4726d2a6734d849aeace274e7791af484d0b0c9faa5ec2`），AI 摘要状态为 disabled；当前没有触发额外生成或模型请求。设备同步为 waiting，管理服务尚未收到设备回执，不能称为已显示在墨水屏。
- 阅读字号根因：固件内置阅读字号仅开放 12 pt；未装载 SD 字体包时，字号菜单确实只有一个选项。阅读菜单 → 文字设置 → 字号可找到控制项；安装带多字号的 SD 字体后才可选其他大小。
- 休眠页源码：睡眠显示由 `SleepActivity` 根据已保存的 `sleepScreen` 设置渲染；`CUSTOM` 会加载 TF 卡根目录 `/sleep.bmp`，缺失或无效时回退到默认休眠画面。固件当前默认是 `LIGHT`，且当前设备的实际设置值、SD 卡图像和是否收到远程设置均未读回。此次 Mac 未枚举设备串口、Bridge `device_sync=waiting`，因此“休眠画面改成屏保”尚未应用到设备。
- 2026-12-01 用户再次授权重新编译和刷入，并要求删除旧固件。此前 12 月 1 日清理记录中的旧编译映像/ELF 已经删除，当前固件与完整恢复备份保留。安全删除 PlatformIO 下载包缓存及 Espressif 缓存共约 0.99 GB 后，可用空间为 5.7 GiB，仍低于 15 GiB 重任务门槛。构建命令曾进入 load guard 队列但未开始编译，随后为避免空转输出而取消；Mac 也未枚举 ESP32 串口。因此本轮没有新固件、没有刷写；11 月 30 日的 `b0b67730cc06b158` 仍是最近构建。未删源码、工具链、设备备份或用户文件。

## 2026-11-30 订阅候选版

- CrossMux Waveshare 3.97 版 `b0b67730cc06b158` 已刷入；串口回报版本 `2.0.0-rc+27d5481`、build ID `b0b67730cc06b158`，MAC 与目标板及备份身份一致。写入 app0 `0x10000` 和 OTA 当前槽 app1 `0x650000`，两处写后哈希通过；启动检查 `POST_FLASH_READY=yes`。
- 新版包含 Wi-Fi 返回保活、开机重连、首页「我的订阅」、离线 EPUB、三档界面字号和佛山摄氏气温。手机网页包含生成与回执状态及照片、WAV 上传。使用方式见 [月见阅读管理](bridge/READER_SETTINGS.md)。
- 生成过真实中文来源的 3 篇样刊，保存在构建产物的 `reader-proof` 目录。手机实体、Wi-Fi 获得 IP、下载与断网阅读、屏保图像和硬件按键尚需功能验收；串口启动通过不代表这些功能已通过。
- Bridge 新增 macOS `sips` 图片转换回退，不需要在 Mac mini 安装 Pillow 即可处理 PNG/JPEG 屏保图；本机生成 480×800 灰度 BMP 已验证。Mac mini 当前 SSH 与 LAN 均超时，本轮修改尚未同步过去；本机前端 HTTPS 首页和配对页均返回 200。
- 最终固件：`Moonlight-Waveshare397-b0b67730cc06b158.bin`，SHA-256 `a5976c415deee859581ecfd1c77c28d507211f3887a2f8e5b7b5cad1262adff1`。刷写前 16 MiB 备份 SHA-256 `a570973f9457c140c5e0b11c0f6d176c9425b69757efe7b6eb661c1120ff4ea7` 保留。详细设备记录见候选目录 `device-validation-2026-11-30.md`。当前开发机磁盘剩余约 6.1 GB，未开始额外的大型构建。

## 当前结论

- **M0 当前固件构建：通过。** 2026-11-16 使用 ESP-IDF 5.5.3 Release 构建当前源码，ELF 4,717,400 字节，SHA-256 `919ec526aafb56adf6dc3dfded17250732f0c269b339ed66dac0ed2d94f26824`；包含摄氏度与在线书籍/音乐导入代码。在线功能阶段的 355 项主机测试与手机/桌面回归曾通过；温度变更后的独立主机测试未完成，当前有完整固件构建证据。此前两项源码契约历史检查仍未通过，详见阶段记录。
- **M0 实机刷写与启动：通过；功能交互待做。** 2026-11-16 重新读取到目标板 ESP32-S3、MAC `44:B1:76:A4:E0:C0`、16 MiB Flash。应用映像在 `0x10000` 的 4,615,136 字节读回与构建映像逐字节一致；分区表未变。启动检查 `POST_FLASH_READY=yes` 且命中 `rustmix-wave=product-ui-shell-start`。ESPFlash 另调整 bootloader 头字段并重算 SHA-256，未改 bootloader 代码；细节见本次刷写记录。手机真实下载、TF 卡导入、EPUB 阅读、音乐播放、屏幕目视仍待实机验收。
- **M1 官方全固件软件构建：通过。** XiaoZhi 上游 commit `a73e9a7`、版本 2.5.3，Waveshare 精确板型、`zh-CN`，ESP-IDF 6.0.2；完整应用镜像 2,680,640 字节，16 MB 合并镜像 11,289,121 字节。镜像校验通过。
- **IDF 版本边界：** 该上游 commit 的 `AGENTS.md` 建议优先使用 ESP-IDF `release/v6.1`，最低支持 6.0.1。本机 6.1 checkout 标为 dirty，因此本次用干净的 6.0.2 构建；这是最低支持线上的构建，不代表已在 6.1 验收。
- **M1 语音与实机验收：待验证。** 本轮没有配置 Wi-Fi、账号或服务会话，也没有麦克风、扬声器、断线恢复或 10 轮对话实测；当前设备刷入的是 Rustmix M0，不是 XiaoZhi 官方完整固件。不得据此宣称小智语音已接入或工作。
- **架构暂不切换。** Rustmix M0 与 XiaoZhi 官方完整固件都已有软件构建证据；运行期 heap、屏幕实拍、实际语音、TF 录音和运行稳定性仍无可比实测数据。
- **当前优先级：设备语音对话；生图后置。** Rustmix 已有本地 WAV 录音/播放和手机文字聊天，但没有设备端 XiaoZhi 会话、ASR 或 TTS。`esp_xiaozhi` 探针只注册空回调并立即释放，不能算语音验证。
- **M1 候选已核对，尚未刷入。** XiaoZhi Waveshare 完整镜像 `build/xiaozhi-full-source-a73e9a7/build/merged-binary.bin`，11,289,121 字节，SHA-256 `f540970e4c99d7edb6104e2f235dc8c16f6d8e154a13e3044635499ee48a76f6`。原设备整片备份仍在且哈希匹配：`~/.local/share/moonlight-os/device-backups/20261111-44b176a4e0c0/original-flash-16mb.bin`，16,777,216 字节，SHA-256 `80e1f538f5b986611ce9143addfdf57decaeefbcf93b707083ef1a47f7efeed8`。该候选使用不同分区布局；写入前需对这次具体镜像确认，写入后按 M1 门槛实测音频和至少 10 轮对话。

## 工作目录与恢复点

- 审计仓库：`~/CodexWorkspaces/05_Projects/moonlight-os`
- M0 原始整片备份：`~/.local/share/moonlight-os/device-backups/20261111-44b176a4e0c0/original-flash-16mb.bin`，16,777,216 字节，SHA-256 `80e1f538f5b986611ce9143addfdf57decaeefbcf93b707083ef1a47f7efeed8`。事务日志及应用启动串口日志同目录；恢复命令见本文末尾“固件备份与恢复”。
- 当前应用镜像：~/.local/share/moonlight-os/builds/20261114/moonlight-mobile-polish-private.bin，4,544,816 字节，SHA-256 2a525eb9fa3c8202da6b2900825e1ea774258c94efe67f0b57da010387a3eb1d。写入地址 0x10000；原始整片备份保留。私有 Wi-Fi 与图片不进入 Git。
- Rustmix 上游基线：`repos/rustmix-wave`，commit `6feeeb4f5941bf9b899033f713dcc5f2987e8bad`。
- 本地分支：`moonlight/m0-partitions`，基础提交 `f6e0347`。中文字库/界面改动已暂存，但没有生成新提交：该浅克隆缺少 Git promisor 对象，GitHub 请求返回空响应；未推送。
- XiaoZhi 上游：`repos/xiaozhi-esp32`，commit `a73e9a7e266e3196d1368ba46c30bee0d81f0a64`。
- XiaoZhi 原始检出当前工作树为空，Git 状态显示 1,819 个已暂存删除；本轮未改动或复原它。完整构建从该 commit 的 `git archive HEAD` 建立于忽略目录 `build/xiaozhi-full-source-a73e9a7/`；构建依赖锁副本保存在 `verification/xiaozhi-full-board/dependencies.lock`。
- 其余参考：OnlyClaws `8fb0ecc910c4fc493d4b60354a52dcc4c9a3fef4`；Chroninkle `e421df7e0f32e703f2121ab9421f340b1eafe88a`。
- 原工作区 `~/CodexWorkspaces/05_Projects/New project 3` 未改动；其中既有脏 XiaoZhi 工作区未触碰。
- `repos/`、`.toolchains/`、`build/` 和构建日志均不进入审计仓库 Git。根仓库没有配置远程，不会公开推送。

## 硬件证据

照片上的板名与 Waveshare 官方 ESP32-S3-ePaper-3.97 资料吻合。设备串口实测为 ESP32-S3 QFN56、芯片修订 v0.2、16 MB Flash、8 MB PSRAM；这没有读取 PCB 板卡版本，也不证明面板、音频、TF、RTC、温湿度计或 IMU 已正常工作。随附电池容量仍未知。官方规格为 800×480 屏、ES8311、麦克风/扬声器接口、TF 卡、RTC、SHTC3、QMI8658 与三向拨轮。

引脚来源是官方 XiaoZhi 精确板型配置以及 Rustmix 对应板级代码，尚未用实体板电气测量确认：

| 功能 | 引脚/参数 |
|---|---|
| 墨水屏 SPI3 | SCK 11、MOSI 12、CS 10、DC 9、RST 46、BUSY 3 |
| ES8311 I2S | MCLK 13、BCLK 14、WS 47、ESP→Codec DOUT 48、Codec→ESP DIN 21；官方 XiaoZhi 配置为 24 kHz |
| ES8311 控制/功放 | I2C SDA 41、SCL 42；功放使能 39 |
| TF 卡 SDMMC 4-bit | CMD 17、CLK 16、D0 15、D1 7、D2 8、D3 18；Rustmix 使用 10 MHz、1 秒命令超时 |
| 实体输入 | BOOT 0；拨轮上/中/下 4/5/6。GPIO1 在官方配置中名为 `VBAT_PWR_GPIO`，不能把它擅自当成可重映射按键 |
| RTC 闹钟 | GPIO45，低电平有效 |

引脚代码来源：[官方 Waveshare 板配置](https://github.com/78/xiaozhi-esp32/blob/a73e9a7e266e3196d1368ba46c30bee0d81f0a64/main/boards/waveshare/esp32-s3-epaper-3.97/config.h)、[Waveshare 原理图](https://files.waveshare.com/wiki/ESP32-S3-ePaper-3.97/ESP32-S3_e-Paper-3.97-schematic.pdf)。板卡版本和实际引脚响应仍待实机核对。

## M0：Rustmix 构建与功能审计

### 环境与构建

- ESP-IDF 5.5.3 与 6.0.2 均可用。Waveshare 对该板建议 IDF 5.5 或更高；Rustmix 锁定 `esp-idf-sys 0.37.2`，IDF 6.0.2 失败在 bindgen 的 Mbed TLS 头文件兼容（缺 `mbedtls/aes.h`）；IDF 5.5.3 完整构建通过。
- 隔离 Rust stable `1.99.1`，ESP Xtensa `1.97.0-nightly`；局部安装 Ninja 1.13.2 和 `ldproxy 0.3.5`，没有改全局 Homebrew Rust。
- 可复现命令：`repos/rustmix-wave/scripts/build-moonlight-m0.sh`。脚本运行前会选择本机 IDF 5.5.3（可用 `IDF_PATH` 覆盖），构建时将分区 CSV 绝对路径写入构建目录生成的 sdkconfig defaults，避免 ESP-IDF 临时 CMake 项目把相对路径解析错。
- 成功日志：`logs/m0-rustmix-idf553-partitions-build.log`；镜像检查：`logs/m0-rustmix-image-validation.log`；合并：`logs/m0-rustmix-merged-image.log`。

### 产物与资源

- ELF：`build/rustmix-idf553-ninja-target/xtensa-esp32s3-espidf/release/waveshare-epd397-rust-app`，32-bit Xtensa release。
- 应用镜像：`build/rustmix-m0-app.bin`，2,037,616 字节；esptool 校验 checksum 与 SHA-256 image digest 有效。
- 合并镜像：`build/rustmix-m0-firmware.bin`，包含 bootloader、分区表与工厂槽应用，写入基址为 `0x0`；SHA-256：`0e376e63225a25bc979c9fa374ec1e0bb0e45577f6e4b62deb0361d89c22ddb9`。
- 本地分区布局：NVS 16 KiB、OTA data 8 KiB、PHY 4 KiB、factory 5 MiB、OTA0 5 MiB、OTA1 5 MiB、预留 SPIFFS 960 KiB。工厂应用从 `0x10000` 起，和 ESP-IDF 默认 app 偏移一致。OTA 槽只是预留，Rustmix 尚无已验证的在线 OTA 流程；SPIFFS 也未验证挂载。
- 2,037,616 字节应用镜像放入最小 5 MiB app 槽后还余 3,205,264 字节（约 61%）。`xtensa-esp32-elf-size -A` 的 `.dram0.data` 24,168 字节、`.dram0.bss` 17,640 字节、`.iram0.vectors + .iram0.text` 103,135 字节。这个链接段数据不是运行时可用 heap；没有实机的内部 heap、PSRAM、任务栈水位或连续运行测量。

### 源码功能边界

- SD 录音并非只读浏览器：Rustmix 有独立 SD 流式 WAV 录音模块，16 kHz、16-bit、mono，4 KiB PCM 分块写入 `/sdcard/RUSTMIX/VOICE`，最长 30 分钟。完成时重写 WAV 头、`sync_all`，再从 `.TMP` 改名为 `.WAV`；拒绝覆盖同名旧录音。308 项主机测试包含连续录音命名、保留先前 WAV、取消和文件头验证。
- 断电边界：尚未完成的 `.TMP` 在启动时会被清除，不会尝试恢复成部分录音；已经最终提交的 WAV 会保留。写入、FAT 重命名及断电行为尚未上板验证。因此“断电不丢原录音”有代码基础，但正在录制的最后一段还没有恢复保证。
- 音频硬件在 `main.rs` 建立一个 I2S/ES8311 runtime；WAV 模块只处理分块/文件，不直接创建第二个 I2S。AI 语音和 ASR 还没有实现。
- 通用文件浏览器是只读；Voice Notes 是单独的 SD 写入路径。
- Rustmix 还已有手动启动的 Wi-Fi SD 传输网页：设备已连 Wi-Fi 后，在设置里主动打开；LAN HTTP 80 端口，六位临时码，4 KiB 分块，单文件最多 64 MiB，10 分钟无流量自动超时。路径限制在 `/RUSTMIX`、遵守 FAT 8.3，部分配置文件禁止读写；录音或播放期间拒绝启动。它可上传下载内容，但目前是明文 HTTP，临时码放在 URL 查询参数/浏览器 localStorage，源码没看到失败次数限流；只能留在可信局域网，不能映射公网。设备运行、文件传输和断线恢复均待实机测试。
- `SLEEP` 目录支持只读扫描并解码原生 800×480、1-bpp BMP；进入休眠时随机挑图并避免连续重复，最多扫描 32 个候选。配合 Wi-Fi 网页可以上传 BMP，但这是休眠图片轮播，不等于常驻桌面固定选图/即时切换；图像能力也不解决中文字体。
- `lua_runtime` 已有 SD 应用包原型，但不是通用 Lua VM：用 Rust 解析受限的 `ui.*` 绘图语句，源码上限 64 KiB、manifest 上限 4 KiB、加载任务栈 32 KiB，输入能力枚举有限；不提供脚本网络/文件系统/任意硬件 API。当前未看到签名发布和版本回滚机制，不能把它当作已满足远程受限应用的交付系统。
- 屏幕是 800×480、1-bpp、48,000 字节 framebuffer；字体资源是 printable ASCII，未覆盖 CJK，未知字符会回退为 `?`。屏幕驱动有全刷/整屏局刷接口和刷新协调，但屏幕残影与刷新周期需实机评估。
- 拨轮与 BOOT 已有固定去抖/短按/长按处理，但事件映射写在代码里，没有 JSON 热重映射；拨轮按住时轮询可能阻塞 UI 主循环直到释放。
- UI 含电子书、游戏等上游功能；目前未删除。先核查隐藏依赖再减法，避免改坏已验证路径。

### P0 现有覆盖

| P0 要求 | Rustmix 源码现状 | 结论 |
|---|---|---|
| 小智实时对话 | 无会话集成 | 未实现 |
| 独立 WAV 录音 | SD 流式录音/播放已实现，16 kHz mono | 代码已实现，实机音质/长录/TF 待测；未完成录音遇断电会丢 |
| 中文 AI 转写 | 无 ASR/摘要服务 | 未实现 |
| 中文和常驻图片 | CJK 字形无；休眠目录可放 BMP 并轮播 | 图片原型有，中文/固定桌面行为未实现 |
| 自定义按键映射 | 固定 GPIO 事件，不支持 JSON remap | 未实现 |
| Wi-Fi 与 TF 稳定操作 | Wi-Fi/SDMMC/受限文件传输代码和单测存在 | 板级稳定性待实测 |

## M1：组件探针与 XiaoZhi 官方完整固件

### XiaoZhi Waveshare 完整板型构建

- 上游源码：commit `a73e9a7e266e3196d1368ba46c30bee0d81f0a64`，项目版本 2.5.3；IDF 为干净 tag `v6.0.2`（commit `7101770d`）。构建目标为 `esp32-s3-epaper-3.97`，语言 `zh-CN`，WakeNet 模型 `wn9_nihaoxiaozhi_tts`。
- 可复现步骤：从 `repos/xiaozhi-esp32` 的该 commit 归档到 `build/xiaozhi-full-source-a73e9a7/`，把 `verification/xiaozhi-full-board/dependencies.lock` 放在源码根目录，再 source IDF 6.0.2 环境并运行：

  ```sh
  python3 scripts/build.py waveshare/esp32-s3-epaper-3.97 \
    --name esp32-s3-epaper-3.97 --language zh-CN
  ```

- 应用镜像 `build/xiaozhi-full-source-a73e9a7/build/xiaozhi.bin`：2,680,640 字节；通过 esptool checksum 与 validation hash 检查。最小 OTA app 槽为 4,128,768 字节，余 1,448,128 字节（35%）。
- 生成资产镜像：2,900,513 字节，位于 8 MiB `assets` 分区。合并镜像 `build/xiaozhi-full-source-a73e9a7/build/merged-binary.bin`：11,289,121 字节，SHA-256 `f540970e4c99d7edb6104e2f235dc8c16f6d8e154a13e3044635499ee48a76f6`。应用镜像 SHA-256 `e9e7bc2c349b3c40559479c376f82ff3c4cbbd5d50b895a2325b36a194f2939e`；资产镜像 SHA-256 `4b568805810fce8e2160ab2df83e1033db1f1d86fa3e43af80433cc11a280683`。
- XiaoZhi 分区为 NVS 16 KiB、OTA data 8 KiB、PHY 4 KiB、双 OTA app 各 4,032 KiB、assets 8 MiB；与 Rustmix 的双 5 MiB app 槽布局不同。实测 Flash 容量 16 MB；PCB 版本仍未读取。
- 配置/链接期间有上游 Kconfig 通知：`esp-sr 2.4.7` 的多个 WakeNet 默认值写作 `False`，解析器将其视作 `n`；目标模型在最终 `sdkconfig` 中明确为 `y`。另有一次“Missing kconfig option”重配置提示。完整构建仍成功，未修改上游组件；原始输出见 `logs/m1-xiaozhi-full-board-build.log`。
- 构建不证明语音服务可用，也不包含本地会话/账号验收；没有 Wi-Fi 凭据、令牌或音频数据参与。

### `esp_xiaozhi` 最小组件编译探针

- 工程：`verification/esp-xiaozhi-minimal/`；目标 `esp32s3`，IDF 5.5.3；`dependencies.lock` 固定 `esp_xiaozhi 0.1.3~1`。
- 构建成功，最小 app 镜像约 314 KB，默认 1 MiB app 槽还余约 70%。这个工程只调用组件初始化/释放并注册空音频与事件回调；未启动会话。由于链接器会裁剪未调用路径，这不是完整语音功能的 Flash 估算。
- `esp_xiaozhi` 公共头间接包含 `esp_event`，而组件声明未完整拉入该依赖；最小工程显式声明 `REQUIRES esp_event` 后编译通过。其余锁定组件包括 WebSocket、MQTT、MCP C SDK、cJSON 和 CMake utilities。
- 注册页当日显示 0.1.4，但本机 ESP-IDF component manager 对精确 0.1.4 与 `^0.1.4` 均未解析出版本，所以探针固定到可解析且成功编译的 `0.1.3~1`。0.1.4 必须后续单独验证，不能据发布页直接宣称可用。
- 此探针没有 Rust FFI、Wi-Fi 凭据、官方账号、服务会话、麦克风采集、扬声器回放或 10 轮对话；均为**待实机验证**。
- MCP SDK 是设备工具接口，不是小智语音服务器地址。会话端点、账号身份与 MCP 工具服务是不同配置面；本轮没有接入任何账号或令牌。

## 中文界面与字号

- 现有功能页的主要固定文案和可见错误提示已本地化；本轮补齐 Wi-Fi 名称、阅读章节、录音默认名称、未知时间、容量与部分文件操作错误。用户自己的书名、录音标题和文件名保留原文；技术格式名和协议字段仍保留。
- 文本绘制器按 UTF-8 字符渲染 ASCII 与 CJK 混排，嵌入 Noto Sans SC 500 的 7,447 字形，覆盖 GB2312、中文标点及源码中的 CJK 字符；未知字符回退为 `?`。
- 全局字号为“小/中/大”：中文字宽分别为 20/26/32 px；中档从 32 px 图集采样到 26 px，未额外整套载入字体。旧配置 `compact` 和 `standard` 自动映射到“小”。三个文字角色共用常规字重，不再切换粗体；未使用的细字、粗体和角色字形资源已从 UI ASCII 图集中移除。电子书阅读设置仍有独立字号档位。
- 20/32 px 的 1bpp 字形图集共 1,400,036 字节，以 `include_bytes!` 从固件 Flash 映射读取，不整套加载到 RAM。最新镜像 DROM 映射段 1,921,504 字节、初始化 DRAM 段 24,168 字节；这些静态段大小不等于运行期 heap/PSRAM 余量。
- 字体来源与 SIL OFL 许可见 Rustmix `docs/licenses/FONT_NOTICES.md` 和 `docs/licenses/NOTO-SANS-SC-OFL.txt`。固件已经刷入并命中应用启动标记；屏幕字形大小、对比度、边距和长文本排版仍为**待目视验证**。

## 按键逻辑（源码核对；物理事件待实测）

- 三向拨轮：上/中/下分别是 GPIO4/GPIO5/GPIO6，低电平有效；约 25 ms 去抖，每次按下释放只产生一个事件。按住时轮询等待释放，不会连发；长时间按住会占住按键轮询。
- 页面导航：拨轮上/下的含义随当前页面变化，通常用于移动选择或调整数值；中键确认/执行。显示设置页中，上/下选择“西文字体/界面字号”，中键循环选项；字号按“小→中→大”切换并写入 `/sdcard/RUSTMIX/DISPLAY.TXT`。
- BOOT（GPIO0）：短按由页面决定；长按至少 900 ms 返回上一级，首页无返回效果。短按示例：日历月视图打开当天日程，日程页创建事件；词典/标题输入页切换横向与纵向键盘；数独、扫雷等 Lua 游戏按当前模式切换方向或取消编辑。BOOT 没有全局双击动作。
- 机身 PWR 是 AXP2101 电源键，与 BOOT/GPIO0 是不同输入：短按打开墨水屏维护菜单，上/下选清残影或取消、中键执行；长按走休眠图片流程。没有将 PWR 的长按时长硬编码成 UI 阈值。
- 上述按键映射来自驱动和状态路由源码；没有实体按键事件采集，实际按键响应仍待实机验证。

## 验证记录

| 项目 | 结果 | 证据/限制 |
|---|---|---|
| `cargo +stable fmt --all -- --check` | 通过 | Rustmix 源码格式 |
| `cargo +stable fmt --all -- --check` | 通过 | 最新字号及页面改动 |
| `scripts/test-host.sh` | 通过 | 319 passed，0 failed，native-target isolation ok；见 `logs/moonlight-ui-zh-type-tests.log` |
| `cargo +stable clippy --target aarch64-apple-darwin --lib --tests --locked` | 通过，有警告 | 16 条库告警、27 条测试目标告警；字形路径无告警；见 `logs/moonlight-ui-zh-type-clippy.log` |
| Rustmix ESP32-S3 release | 通过 | IDF 5.5.3；见 `logs/moonlight-ui-zh-type-esp32s3-build.log` |
| 中文应用镜像/分区检查 | 通过 | app 3,414,608 字节；工厂 app 槽剩余 1,828,272 字节；checksum、validation hash 有效 |
| `scripts/validate_source_contract.sh` | 未完全通过 | 页面源代码合同通过；checkout 缺少上游 `screenshots/` 目录，未伪造截图；见 `logs/moonlight-ui-zh-type-source-contract.log` |
| esp_xiaozhi C 组件最小构建 | 通过 | v0.1.3~1，IDF 5.5.3，非会话探针 |
| XiaoZhi 官方完整板型构建 | 通过 | commit `a73e9a7`，IDF 6.0.2，`zh-CN`；完整 app/资产/合并镜像及依赖锁已记录；未在推荐的 6.1 上复验 |
| Rustmix M0 中文字号版刷写与启动 | 通过 | 仅写 `0x10000` app 分区；刷前 MAC 匹配，写后哈希验证通过，串口命中 app 启动标志 |
| 中文页面、游戏与传输网页源码覆盖 | 通过 | 319 项宿主测试通过，涵盖绘制和页面状态；没有设备屏幕照片 |
| 墨水屏实际字号/排版及实体按键 | 待目视/实机验证 | 新固件已启动；屏幕尚无照片，按键尚无物理事件记录 |
| TF、ES8311 音频、按键、Wi-Fi 与 XiaoZhi 语音 | 待实机验证 | 本轮未运行这些外围功能；XiaoZhi 官方固件未刷写、语音账号未配置 |

## 下一步可执行工作

1. 目视确认墨水屏中文字形、边距和混排效果；随后按板级文档验证 TF 挂载、实体按键、麦克风/扬声器与 Wi-Fi。
2. 若进入 XiaoZhi 语音实机验收，需先明确选择并授权替换当前固件；之后再测麦克风、扬声器、退出恢复、断线恢复和至少 10 轮对话。服务会话需要单独配置，不能把 MCP 地址当语音服务器。
3. 复用 Rustmix 的 SD WAV 路径做 TF 长录音与断电恢复实测；建立本地 Mac ASR Bridge，再实现中文逐字稿/摘要，不默认上传录音。
4. 获取首页、长文本和游戏页面的墨水屏实拍，校正 32 px 大字档的留白/换行；随后采集实体按键、TF、音频和 Wi-Fi 验收记录。

## 固件备份与恢复

原始整片备份位于仓库外的当前用户私有目录，大小与芯片容量一致（16 MiB）。确认端口与目标 MAC 后，恢复时可将完整备份写回 `0x0`：

```sh
ESP_IDF_CY_IDF_PATH=~/esp/esp-idf-v5.5.3 \
bash ~/.codex/skills/esp-idf-cy/scripts/idf-env.sh python -m esptool \
  --chip esp32s3 -p <新扫描得到的端口> -b 921600 \
  write_flash --flash_mode dio --flash_freq 80m --flash_size 16MB --verify \
  0x0 ~/.local/share/moonlight-os/device-backups/20261111-44b176a4e0c0/original-flash-16mb.bin
```

此恢复命令会覆盖整片设备 Flash；本轮没有执行恢复或擦除。

## 2026-11-12 页面排版细节迭代

### 本轮变更

- 在 `src/app/typography/mod.rs` 增加单行省略绘制：按 UTF-8 字符边界截断，超宽时显示省略号；多行内容继续沿用原来的显式排版路径。
- 页眉标题/副标题、页脚提示、状态栏和显示设置行接入宽度边界，避免特大字号挤出屏幕或相邻字段重叠。
- 特大档的主要标题仍为中文 32 px；状态、页脚和详情角色固定为 20 px，以免狭窄区域被 32 px 字形撑满。

### 最新验证结果

- 格式检查通过；宿主测试 `315 passed, 0 failed`。
- Clippy 退出码为 0；仍有 16 条库代码警告、27 条测试代码警告，数量与前一轮一致。
- 使用 `scripts/build-moonlight-m0.sh` 在 ESP-IDF 5.5.3 下完成 `xtensa-esp32s3-espidf` 发布构建。首次误用默认主机 target 的结果未作为固件；随后已用工程脚本重建并烧录正确 Xtensa 产物。
- app 镜像为 3,457,888 字节，SHA-256：`269ee7425edff8fd0712d188c450ad6810675cf98ce1403527a00fe87b9debb4`。工厂应用槽从 `0x10000` 起、容量 5 MiB，余 1,784,992 字节。静态段 `.dram0.data` 为 24,168 字节、`.dram0.bss` 为 17,640 字节、IRAM vectors/text 合计 103,135 字节；运行时 heap、PSRAM 和任务栈水位仍未测。
- 刷写前重新识别到 ESP32-S3 / MAC `44:B1:76:A4:E0:C0`。仅写 `0x10000` 应用区；esptool 写后哈希验证通过。post-flash 两阶段检查命中 `rustmix-wave=epd397-rust-app-start`，`POST_FLASH_READY=yes`。
- 实机启动已验证；屏幕上的字号、长标题省略效果和实体按键仍待目视/操作确认，没有屏幕照片或按键事件记录。
- `scripts/validate_source_contract.sh` 仍因当前 checkout 缺少 `screenshots/` 目录失败；未补造截图或放宽合同。

### 工作区注意事项

- 一次默认主机 target 构建触碰了仓库跟踪的 `target/release` 缓存；当前仍有 139 个缓存文件显示为工作区修改。自动还原触发 GitHub partial-clone lazy-fetch 并超时；已停止远程取回尝试，未改动源码或暂存区。后续恢复这些缓存前应先检查 Git 对象/远程可用性，避免重复卡住。
- 本地提交未生成：提交前的暂存差异检查因 partial clone 缺少 promisor object `20d7c319cda945dc07729797750a49b232206ab5` 失败；没有跳过该检查。代码变更仍在暂存区，当前 HEAD 为 `f6e0347`。
- 本轮日志：`logs/moonlight-detail-layout-host-tests.log`、`logs/moonlight-detail-layout-clippy.log`、`logs/moonlight-detail-layout-esp32s3-build.log`、`logs/moonlight-detail-layout-image-validation.log`、`logs/moonlight-detail-layout-flash.log`、`logs/moonlight-detail-layout-preflash-identify.log`、`logs/moonlight-detail-layout-postflash-prepare.log`、`logs/moonlight-detail-layout-postflash-verify.log`、`logs/moonlight-detail-layout-source-contract.log`。

## 2026-11-12 中文字号与残留文案修复

### 本轮变更

- 全局字号改为“小/中/大”，CJK 目标字宽为 20/26/32 px；页眉、副标题、状态栏、详情、页脚均跟随所选字号。中档复用 32 px 字图采样，不增加第二份中号图集；页眉及状态栏位置随大字档下移。
- 各文字角色改用常规字形，不再用粗体表示标题层级；旧配置 `font_size=compact|standard` 自动按“小”读取。旧的未使用细字、粗体和角色 ASCII 图集已移除。
- 显示设置页改为“西文字体”并展示小中大三行预览；预览含 `Wi-Fi` 和数字，能直接比较 Inter/Atkinson 的拉丁字形。中文字体仍是共用的 Noto Sans SC，因此切换西文字体时中文字形本身不变。
- 补齐 Wi-Fi 名称、阅读章节、录音自动标题、未知时间、空间单位和部分文件错误提示；保存的用户自定义录音名称/书名与文件名不做翻译。遗留自动标题 `VOICE NOTE 001` 在读取时转成“录音 001”。

### 最新验证结果

- `cargo +stable fmt --all -- --check` 通过；主机回归 `319 passed, 0 failed`。
- Clippy 通过；仍有 16 条库告警、27 条测试目标告警。移除未使用字形后，相关 `assets.rs` 死代码告警已消失。
- IDF 5.5.3 / Xtensa ESP32-S3 release build 通过。app 镜像 `build/rustmix-m0-app-zh-medium.bin` 为 3,414,608 字节，SHA-256：`ba23bca073bd4ecaeb23d5aa18b08a72ce6fedbfd57a081c91e767acc7b32f3b`；5 MiB 工厂槽剩余 1,828,272 字节。`.dram0.data` 24,168 字节，`.dram0.bss` 17,640 字节，flash rodata 1,872,272 字节；这些静态段不代表运行期 heap/PSRAM。
- 重新扫描并识别到 ESP32-S3 / MAC `44:B1:76:A4:E0:C0` 后，仅写 `0x10000` 应用分区。esptool 写后哈希验证通过；显式选择 IDF 5.5.3 后，post-flash 检查命中 `rustmix-wave=epd397-rust-app-start` 且 `POST_FLASH_READY=yes`。重启后的 MAC 状态按工具定义为未验证。
- 源码契约仍只因 checkout 缺少 `screenshots/` 目录未完全通过。屏幕照片、字号视觉效果、实体按键和实际中文显示均待目视/实机验证；本轮没有设备拍屏证据。
- 本地提交仍未生成：浅克隆缺少 promisor object `20d7c319cda945dc07729797750a49b232206ab5`，此前暂存差异检查失败；本轮未重试远程懒加载。相关源码保留在原有暂存区/工作区。

## 2026-11-12 中文常规字重修复

### 本轮变更

- CJK 图集源改为 Noto Sans SC 常规字重 400，锁定清单记录该字重；中文标点、标题及正文共用常规字形，不使用粗体。
- 重生成 7,447 个汉字与标点的 20/32 px 单色图集。新增“中”字墨迹密度回归范围，防止图集未来被替换成明显偏粗的笔画。
- 20 px 图集 446,820 字节，SHA-256 `639d18d16cbe32d435af8999480f915a6d801342af2af68db4cca4824b87c14e`；32 px 图集 953,216 字节，SHA-256 `8dfdb76622b4e6e49ed77dd7ddb002b5460b82043bb63502eab5fa60d002688f`。

### 验证与设备结果

- 格式检查通过；主机测试 `319 passed, 0 failed`。Clippy 通过，沿用既有 16 条库警告、27 条测试目标警告，本轮字体代码没有新增告警。
- IDF 5.5.3 / Xtensa ESP32-S3 发布构建成功。应用镜像 3,414,608 字节，5 MiB 应用槽剩余 1,828,272 字节；esptool image checksum 与验证哈希均有效。
- 刷写前重新扫描并识别为 ESP32-S3 / MAC `44:B1:76:A4:E0:C0`；保留原始整片 16 MiB 备份，只将新应用写到 `0x10000`。esptool 写后哈希通过，启动检查命中 `rustmix-wave=epd397-rust-app-start`，`POST_FLASH_READY=yes`。重启后 MAC 按检查工具定义为未再次验证。
- 没有屏幕照片；只能确认固件已构建、写入并启动，不能据此断言设备屏幕上的实际字重和笔画观感已通过目视验收。
- 本轮日志：`logs/moonlight-regular-cjk-font-fetch.log`、`logs/moonlight-regular-cjk-font-generation.log`、`logs/moonlight-regular-cjk-host-tests.log`、`logs/moonlight-regular-cjk-clippy.log`、`logs/moonlight-regular-cjk-esp32s3-build.log`、`logs/moonlight-regular-cjk-flash.log`。刷写前设备识别和 post-flash 状态见本轮终端记录。

## 2026-11-12 字号/按键/音乐/休眠图固件交付

### 本轮落实

- 可选字号为中/大/特大，中文字图目标尺寸 26/32/40 px，移除小号选项，中文字形保持常规字重。设置页及页面公共文字跟随字号档位。
- BOOT 短按返回、双击回首页、长按保留原上下文长按动作；PWR 仍为独立电源键，不改其短按维护/长按休眠行为。
- 两个 Wi-Fi 配置写入私有构建输入并打包进应用；SD 上有效的 `WIFI.TXT` 优先。密钥未进入 Git、构建日志或测试输出。当前固件未启用 Flash Encryption，固件或设备被读取时凭据可被提取。
- 用户参考照片转换为设备 800×480 单色 BMP，首次启动仅在目标文件缺失时写入 SD 的 `MOONLIGHT-REFERENCE.BMP`，不覆盖同名用户文件。此轮未挂载或改写设备 SD 卡。
- 增加音乐页及 `/RUSTMIX/MUSIC` 示例目录。当前仅支持 PCM 16-bit、单声道、16 kHz WAV；未实现 MP3/AAC。设备 SD 卡中歌曲是否可见、实际播放与音质尚未实测。
- 首页不再显示游戏入口，SD Lua 游戏样例目录移除；底层 Rust 游戏模块暂留，因为 Lua 事件桥仍直接依赖它们。设备 SD 内容未删除。
- “文鼎书苑宋”“汉仪书仿”未打包：没有提供可再分发的授权文件，厂商资料也不足以确认当前固件二进制分发许可。未制作字体商店或设备端 TTF 加载器。阅星瞳 X4 是不同的 ESP32-C3 与屏幕平台，只借鉴功能概念，未移植其代码。

### 验证与刷写

- 源码契约通过；完整主机测试 `326 passed, 0 failed`。随后修复的音乐测试告警已通过全目标 clippy 编译检查。
- `cargo clippy --target aarch64-apple-darwin --all-targets` 退出码为 0，但仍记录约 29 条既有警告；严格 `-D warnings` 检查失败于仓库既有 lint。最后一次 `cargo fmt` 调用被 Homebrew Cargo 缺失 `libgit2.1.8.dylib` 阻断；没有为此更换系统依赖。
- ESP-IDF 5.5.3 / Xtensa ESP32-S3 发布构建通过。应用二进制为 4,513,584 字节，5 MiB 槽剩余 729,296 字节。SHA-256：`a3e235f4f5cb1402ddfe2a9c22166e5403e25ac7612a42f1adedcf339894994b`。
- 用户此前确认刷写；重新只读识别到 ESP32-S3 / 16 MiB Flash 后，仅将该镜像写入应用偏移 `0x10000`。esptool 写后哈希检查及独立 `verify_flash` 回读均返回成功，校验后设备由 RTS 复位。分区表、安全启动和 Flash Encryption 未更改。整片原始备份保留于 `~/.local/share/moonlight-os/device-backups/20261111-44b176a4e0c0/original-flash-16mb.bin`。
- 设备串口启动日志、屏幕照片、按键实测、Wi-Fi 实际连接、休眠图片呈现和 WAV 播放未取证，均为待实机验收。烧录成功不等于这些功能已目视/听觉通过。
- 私有应用镜像：`~/.local/share/moonlight-os/builds/20261112/moonlight-os-esp32s3-private.bin`；刷写记录：`logs/20261112-device-flash.log`。私有 Wi-Fi 配置与用户照片不进入 Git。

### 工作区状态

- 未生成提交。原有暂存与未暂存内容均保留；仓库仍有较多源码与已跟踪 `target/` 缓存变更。
- 最后的 `git diff --check` 因浅克隆缺失对象触发 Git 等待，已停止该只读检查，没有重试远程懒加载。`cargo fmt` 当前被本机 Cargo 的动态库缺失阻断。

## 2026-11-12 启动恢复与参考休眠图复核

### 根因与修正

- 设备此前启动中止的根因是 `Asia/Shanghai` 被网络配置接受，但区域时区解析器没有该枚举项；错误通过启动流程向上传播。补齐上海时区后，串口记录证明固件能进入 UI 主循环并完成墨水屏初始化。
- BOOT 事件记录为 GPIO0、低电平有效：短按返回、双击首页、长按上下文动作；长按阈值 900 ms、双击窗口 350 ms。PWR 与 BOOT 是不同按键。
- 首次恢复构建漏传 `MOONLIGHT_WIFI_CONFIG` 和 `MOONLIGHT_SLEEP_BMP`，导致 Wi-Fi 默认配置及嵌入式图片为空。`scripts/build-moonlight-m0.sh` 已增加缺失输入即退出的保护；最终构建重新传入私有文件，并逐字节比较生成的 `wifi-config.txt`、`sleep-image.bmp` 与私有输入，照片为 48,062 字节。
- SD 卡中的图片安装标记领先于工作区固件版本，连续返回 `not-needed`。加入缺失目标文件恢复逻辑和本次请求专属的标记路径 salt，最终固件应重新写入指定的 `MOONREF.BMP`，后续启动仍保留用户自定义内容。

### 最终源码验证与固件

- 完整宿主测试：`336 passed, 0 failed`；格式检查和 `scripts/validate_source_contract.sh` 通过；Clippy 退出码为 0，记录 16 条库警告与 27 条测试目标警告。
- ESP-IDF 5.5.3 构建成功。应用镜像 4,516,864 字节，5 MiB 应用槽余 726,016 字节。`esptool image_info` 的校验和与 Validation Hash 均有效。
- 最终镜像：`~/.local/share/moonlight-os/builds/20261112/moonlight-os-sleep-photo-refresh-final-private.bin`；SHA-256：`f900222e3a7c09220940dc3a4f17581bea7d738ab719f22d5c3fb0044211799b`。
- 最终写入前识别为 ESP32-S3、16 MiB Flash；仅写应用偏移 `0x10000`，写后哈希验证成功。完整原始备份仍在 `~/.local/share/moonlight-os/device-backups/20261111-44b176a4e0c0/original-flash-16mb.bin`；没有改分区表或整片擦除。
- 设备在本次专属标记改动前的启动日志中显示 Wi-Fi 已连接、NTP 已同步、上海时区和屏幕初始化完成，boot-complete 时内部空闲堆约 207 KB、PSRAM 空闲约 8.3 MB。该日志不证明最终标记版已运行。
- 最终标记版刷写校验通过，但其后串口没有返回新启动日志；再执行只读 `flash_id` 返回 `No serial data received`。最终版启动、参考图片 `created` 状态、屏幕实物呈现和实体按键操作均待重新连接设备后验证，不能标记为通过。

### 本轮记录与工作区

- 私有日志和固件产物保存在 `~/.local/share/moonlight-os/builds/20261112/`，含 `moonlight-resume-host-tests.log`、`moonlight-resume-clippy.log`、`moonlight-resume-source-contract.log`、最终 ESP32-S3 构建/刷写日志及 UART 记录。日志和含凭据固件保持在仓库之外。
- 未生成提交；所有既有暂存、未暂存及 `target/` 缓存变化均保留。串口目前没有进程占用，但重枚举后的恢复仍需拔插 USB 后复核。

### 继续复查（2026-11-12）

- 用户要求继续后再次检查 `/dev/cu.usbmodem1101`：设备节点仍存在、没有进程占用；只读 `esptool flash_id` 仍失败，错误为 `Failed to connect to ESP32-S3: No serial data received`。本次未再次写入 Flash。
- 需要拔插 USB 让设备重新枚举后才能继续取得最终固件的启动与休眠图安装证据。当前可用磁盘空间约 8.8 GiB；未删除缓存、日志或项目文件。

## 2026-11-13 旧构建缓存清理

- 删除了 Git 忽略目录 `~/CodexWorkspaces/05_Projects/moonlight-os/build/` 下三份非默认 Rust 编译缓存：`rustmix-target`、`rustmix-host-test-target`、`rustmix-idf553-target`；当前构建脚本默认使用的 `rustmix-idf553-ninja-target` 保留。
- 删除了旧 M0 镜像变体 `rustmix-m0-app.bin`、`rustmix-m0-app-zh-all-pages.bin`、`rustmix-m0-app-max-font32.bin`、`rustmix-m0-app-detail-layout.bin`、`rustmix-m0-app-zh-medium.bin`、`rustmix-m0-firmware.bin`，以及可重建的 `rustmix-cargo-metadata.json`。
- 保留 CJK 字体版历史镜像 `build/rustmix-m0-app-cjk-regular.bin`（SHA-256 `79980c912937584f093fb48669b43913a588649e058cac325ec09f1a372250f8`；本轮曾写入，随后由下方更新的私有最终版替换）、16 MB 原厂 Flash 备份（SHA-256 仍为 `80e1f538f5b986611ce9143addfdf57decaeefbcf93b707083ef1a47f7efeed8`）、XiaoZhi 源码与构建证据、字体生成源文件和构建日志。
- 可用空间由约 8.8 GiB 增至约 11 GiB。当前仍低于 15 GiB 重任务门槛；本轮未编译、未刷写。

## 2026-11-13 最终私有固件写入

- 核对最新镜像 SHA-256 为 `f900222e3a7c09220940dc3a4f17581bea7d738ab719f22d5c3fb0044211799b`，ESP32-S3 image checksum 与 Validation Hash 均有效；此前误写的 CJK 字体版已被该最终版覆盖。
- 写入前两次确认目标为 ESP32-S3 / MAC `44:B1:76:A4:E0:C0`，与备份记录匹配；只写 `0x10000` 应用区，未擦整片、未改分区表，原始备份 SHA-256 未变。
- esptool v4.12.0 写入并完成哈希校验；post-flash `POST_FLASH_READY=yes`、应用启动标志匹配、`ROM_DOWNLOAD_MODE=no`。这证明应用启动，不证明屏幕画面、睡眠图片安装状态或实体按键已经目视验收。
- 本次刷写与启动记录保存在 `~/.local/share/moonlight-os/device-backups/20261111-44b176a4e0c0/flash-moonlight-sleep-photo-final-20261113.log`、`post-flash-prepare-sleep-photo-final-20261113.log`、`post-flash-verify-sleep-photo-final-20261113.log`。

## 2026-11-14 首屏可见修正与复刷

- 根因复盘：此前运行日志显示未找到 SD 卡 `DISPLAY.TXT`，旧固件因此使用“中”字号；源码首页仍保留原 Rustmix 仪表盘骨架，音乐页与休眠照片也不会出现在首页。之前的通用启动标记不足以区分新旧 UI。
- 修正：默认字号调整为“大”；首页改为大时钟、日期/状态条和整行功能入口；启动时额外打印唯一标记 `moonlight-ui=home-redesign-v1`。显式 SD 卡显示配置仍可覆盖默认值。
- 顺手修正字体包读取器的 `usize` 到 `u64` 类型错误，并更新过时的菜单导航测试，使其对应当前“语音与效率、音乐、阅读、工具、设置”顺序。
- 验证：主机测试 `338 passed, 0 failed`；`rustfmt --check` 与 `validate_source_contract.sh` 通过；ESP-IDF 5.5.3 Release 构建成功。镜像 checksum 与 Validation Hash 有效。Clippy 本轮未运行。
- 实机：重新确认设备 MAC 与备份相同；仅写应用区 `0x10000`，esptool 哈希校验通过；post-flash 检查匹配新 UI 专属启动标记且 `POST_FLASH_READY=yes`。控制线复位效果本身仍标为未确认；新应用的专属启动日志证明应用已启动。
- **待验证：** 用户尚未反馈本次复刷后的屏幕照片；目前不能宣称屏幕观感或按键已经通过实机验收。
- 构建日志：`~/.local/share/moonlight-os/builds/20261114/moonlight-ui-redesign-espidf-build.log`；测试日志：`~/.local/share/moonlight-os/builds/20261114/moonlight-ui-redesign-tests-attempt3.log`；刷写日志：`~/.local/share/moonlight-os/builds/20261114/moonlight-ui-redesign-flash.log`。

## 2026-11-14 手机屏保管理与 OpenCode Bridge

- 固件传输页改为中文手机管理页面，支持相册选图、本机裁切/抖动预览、原生 BMP 转换、上传并设屏保、已上传图库切换。普通文件上传、下载、新建目录、重命名和删除保留。传输仍由设备手动启用，空闲十分钟关闭。
- 新屏保保存为新的 Pxxxxxxx.BMP，不覆盖用户参考照片；ACTIVE.TXT 持久化选择。图片格式严格校验，损坏或缺失选择回退原参考图片。最多 32 张包含原有 BMP。首页背景图未实现。
- 新增 bridge/server.py：OpenCode v1 HTTP 文字通道、Bearer 认证、精确 CORS 来源、结构化脱敏日志、单请求并发、消息与会话数量限制。工具默认禁止，模型 ID 固定来自私人配置。浏览器收到回复后保存至 TF /RUSTMIX/AI/REPLY.TXT，可在文件管理阅读；设备端没有直接中文输入/实时语音通道。
- 本机 OpenCode 1.1.56 可用；本机和 Mac mini 的标准路径均未发现已连接 DeepSeek 凭证。已向用户询问账号来源与是否允许一条可能收费的测试消息，尚未收到回复；没有模型推理调用。私人 Bridge 配置已生成在 Git 外 ~/.local/share/moonlight-os/bridge/config.json，0600 权限，随机令牌未打印；allow_inference=false，尚未部署常驻服务。
- 验证：340 项固件测试、6 项 Bridge 测试通过；源码契约通过；Chrome 390px 手机与 1280px 桌面布局无横向溢出，实际 JS 转换产生 48062 字节 BMP 且方向/黑白位置正确。屏保固定选择、非法路径、损坏文件和丢失文件回退均有主机测试。
- 编译与刷写：ESP-IDF 5.5.3 构建通过，镜像校验有效，仅写 0x10000 并写后哈希验证通过。新应用日志确认实际字体为 large、屏幕初始化/首帧发送返回并打印专属标记。
- 所有本轮日志与页面预览位于 ~/.local/share/moonlight-os/builds/20261114/，以 moonlight-mobile 为日志前缀。
- 待实机：手机上传及切换屏保、图库上限、TF 写入中断、音频/录音协同。待配置：真实 DeepSeek 会话及多轮稳定性。实时语音、ASR/摘要、首页壁纸仍未完成，不能称为所有功能完整。
- 操作与接入说明：bridge/README.md。工作区原有大量暂存/未暂存改动保留，未提交或公开发布。

- 最终补充：目录扫描预算 256 项与 32 张图片上限分开，补充大量安装标记不挤掉图片的测试；最终 340 项固件测试通过。Clippy 退出 0，17 条库告警、29 条测试目标告警（17 条重复），未屏蔽告警。最终镜像已复刷且再次验证到首帧发送后的专属标记。Bridge 固定选择无工具权限的 moonlight 专用 Agent，配置模板与启动说明已提供。

## 2026-11-14 手机管理细节优化 v2

- 图片尚未选择时隐藏空白大画布；增加表单标签、当前标签状态和键盘焦点提示。文件页打开即加载，空目录和空图库有中文说明。
- 所有异步操作按钮增加防重复点击与忙碌状态；网络请求有截止时间，不自动重试修改操作。普通文件上传前验证 64 MB 上限及 FAT 短文件名。
- 选图采用序号丢弃过时解码结果，错误图片不再保留旧预览；格式错误有中文反馈。Bridge URL 本机保存，存储被禁用时仍可继续使用；令牌不持久保存。
- AI 回复与 TF 卡保存结果独立处理：保存失败保留文字，可点击重试保存，该操作不重新调用模型。更换 Bridge 地址/令牌重置会话。
- 增加 scripts/test_mobile_portal.mjs，使用实际 Chromium、模拟后端验证：390px/1280px 无横向溢出，错误验证码不发请求，防重复上传，AI 已回复时保存失败可恢复且模型只调用一次，空目录状态，请求超时，48062 字节 BMP 的黑白像素及方向。
- 本轮未改 Bridge 服务器及固件硬件逻辑；前轮 340 项固件主机测试和 6 项 Bridge 测试作为基线，不冒称本轮重跑。实际浏览器回归、源码契约、rustfmt 与完整 ESP-IDF 编译通过。
- 写后哈希校验通过，首帧发送后的 v2 专属标记匹配；实际大号字体配置已从启动日志确认。手机真实上传/切换屏保仍待操作，不把模拟后端测试当作实机测试。
- 构建/镜像/刷写/启动日志在私有 builds/20261114 下，前缀 moonlight-polish。预览为 mobile-portal.png 与 desktop-portal.png。未使用付费模型；DeepSeek 账号来源仍未确认。

## 2026-11-14 用户确认 OpenCode Zen／Go 与一条测试

- 用户明确选择 OpenCode Zen／Go 的 DeepSeek，并授权一条简短中文测试消息可能产生的小额费用。
- 官方当前模型与端点已核实。尝试通过隔离 OpenCode 1.1.56 使用 deepseek-v4.1-flash-free；元数据识别和月见 Agent 配置通过，但实际测试被免费入口以额度耗尽拒绝，没有收到模型回复。发现该版本额外触发标题生成与后台重试，已 POST abort 成功并停止自建隔离 OpenCode 服务；未调用付费模型，未充值或订阅。
- 本轮正式 Bridge 路线改为 backend=opencode-console，直接调用 OpenCode Console 官方 https://opencode.ai/inference/openai/v1/chat/completions，固定模型 deepseek-v4.1-flash。每条消息单次 HTTP 请求，无标题生成、自动重试、模型回退或编码工具。
- 新增 bridge/configure_zen.py，供用户在本机终端无回显输入既有 Console Key；仅保存至私人 console.key（0600），不发送模型请求、不购买额度。当前 key 文件仍不存在，allow_inference=false。
- Bridge 本机 LAN 服务 http://<lan-ip>:8787 已启动，认证 GET /v1/health 实测 healthy=true、inference_enabled=false。设备当前 IP 从无复位串口日志读到 <lan-ip>，CORS 仅允许该设备来源。局域网 IP 可随 DHCP 变化；尚未安装常驻自启服务。
- Bridge 单元/HTTP测试 9 项通过，含 Zen 单次请求、会话历史隔离、额度错误无重试和缺密钥拒绝。本轮没有重编译或刷写固件，当前仍是 interaction-polish-v2。
- 真实 DeepSeek 成功回复验证仍被用户密钥缺失阻塞。测试记录与隔离运行日志保存在 Git 外 ~/.local/share/moonlight-os/bridge/；不把接口准备完成当作 AI 接通成功。
- 浏览器登录工具超时/Chrome 控制不可用，无法代用户进入控制台。用户只需本机运行安全密钥输入脚本，完成后继续接通与实测。

## 2026-11-14 接入纠正：使用已有 OpenCode Go 订阅

- 用户明确确认已订阅 Go。上节 Zen 按量路线已被本节取代；免费入口失败不代表 Go 订阅额度不足。
- Bridge 源码、私人配置、示例与说明均改为 backend/provider=opencode-go，固定模型 deepseek-v4.1-flash，使用官方 Go 专用 /inference/go/openai/v1/chat/completions。自身 User-Agent 与稳定会话标识已加入；不自动回退 Zen 或免费入口，不修改账号 Extra Usage 设置。
- 密钥输入脚本改名为 bridge/configure_go.py，写入 Git 外私人 go.key，0600 权限。该文件当前不存在；allow_inference=false，未发送真实 Go 请求。订阅不会自动同步本机 API Key，无需再次购买订阅。
- 11 项 Bridge 测试通过，包括 Go 端点、会话头连续性、错误 provider 拒绝且不回退。本机 Bridge 已重启，认证健康检查通过，推理保持禁用。未改固件，不重编译、不刷写；真实 Go 回复仍待填写密钥后验证。

## 2026-11-14 Go 密钥配置与 1017 实测

- 用户提供 Go 凭证并指定 DeepSeek V4.1 Flash 1017。凭证仅保存在 Git 外 go.key，权限 0600，不记入本文、源码或测试输出。因凭证曾在聊天中出现，建议用户在控制台轮换；未自动撤销。
- 携带凭证 GET 官方 Go /openai/v1/models 返回 200，模型目录明确返回 id=deepseek-v4.1-flash、name=DeepSeek V4.1 Flash 1017；不另造带日期的调用 ID。模型目录响应不等于推理权限或额度验收。
- 私人配置 allow_inference=true，已重启本机 Bridge。按既有授权仅发送一条简短测试，约 75.3 秒后 Bridge 返回 502（上游异常或超时），没有收到回复；没有自动重试、切换模型或 Zen 回退。不能称为 AI 已接通，也不能据此判断订阅额度不足。
- 无推理连接诊断：认证 Bridge health=200；同一 Go completions 路由使用 GET 在 1.46 秒内返回 404，说明基本连接可达，GET 并非该接口的对话调用方法。POST 超时的具体上游原因尚未确定。
