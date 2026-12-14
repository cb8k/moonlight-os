- 脱敏测试记录：Git 外 bridge/go-live-test.json 与 go-connection-diagnostics.json。11 项 Bridge 回归通过，git diff --check 通过。仅更新接入说明与本状态，未改固件或重新刷写。下一步为带安全阶段诊断的单次推理复测；原一条测试授权已使用，本轮不擅自追加。

## 2026-11-14 MiniMax H3 图片接入准备

- 用户新增 Coding Plan 与 H3 生图需求。核实 MiniMax 官方仓库：模型 MiniMax-H3-Image，接口 /v1/images/generations。旧本机 sidecar 默认 image-01，不能直接视为 H3 接入成功。
- 本机环境存在符合 sk-cp- 前缀的订阅密钥，仅检查存在性和格式，未打印或向服务发送；前缀不代表权限和额度已验证。平台地域、是否接入手机屏保流程已通过问题请求确认，当前未收到答复，未导入未经确认地域的配置。
- 新增 bridge/h3_image.py：本机无回显导入或从既有环境变量导入订阅密钥；默认预检不推理；明确 --generate 才单张生成。600 秒请求上限、独占任务记录、防同任务重发、超时 outcome_unknown、不自动重试、不向 CDN 发送密钥。固定 1K/3:5 PNG 原图，复用现有图片上传链路做墨水屏适配。
- 新增 4 项离线 H3 测试，与现有 11 项 Bridge 测试共 15 项通过；覆盖订阅密钥隔离、输出参数、下载不带令牌、超时与重复生成保护。未进行真实 H3 推理、图像解码或视觉验收，未改固件、未刷写；手机直接生图入口尚未实现。
- 接入说明已补充 bridge/README.md。无需更改 ESP32 的底层硬件管理或在设备保存服务密钥。

## 2026-11-14 H3 生成图片全量归档到 TF 卡

- 用户明确要求生成图、描述和生成记录全部持久保存在设备 TF 卡。手机图片页现在提交 H3 任务后自动下载原始 PNG 和只读任务记忆，写入 `/RUSTMIX/AI/IMAGES/Ixxxxxxx/RAW.PNG`、`PROMPT.TXT`、`INFO.TXT`，逐个核对名称/文件大小后才显示设备预览；继续点“上传并设为屏保”生成的黑白 BMP 进 `/RUSTMIX/SLEEP`，INFO.TXT 同步保存其文件名。
- Bridge 增加持久图片任务、单并发、状态恢复、原图与提示词的受控读取接口；订阅密钥只由电脑Bridge进程持有，不进手机、固件、源码、URL、任务状态或日志。浏览器提交前必须明确勾选一次额度使用；超时不自动重试；已完成但无法归档时可重试设备上传，不会再次请求模型。
- 国内 MiniMax Coding Plan 订阅凭证从本机已有环境安全导入 Git 外配置，密钥 0600，H3 接入启用；未发起生图请求，不产生图片调用费用。
- 验证：Bridge/小程序前端测试仍待最终记录；未做真实 H3 生成及实体 TF 卡写入/读回。代码改了嵌入固件的手机 portal，因此仍需 release 重建、刷应用区与设备日志验收；保留 16 MiB 出厂备份及仅写应用区恢复路径。

## 2026-11-14 刷写与字体复盘

- 重查 moonlight-polish-flash.log：应用 4,544,816 字节写入 0x10000，Hash of data verified；verify.log 为 ready、身份及应用证据 matched。boot-evidence.log 明确记录 interaction-polish-v2 display=ready、atkinson-hyperlegible/large。镜像 SHA-256 重新核对一致。当前存在 /dev/cu.usbmodem1101，但本轮未复位、重刷或重新获取启动日志，最新运行证据来自既有刷写记录。
- 中文采用 Noto Sans SC Regular 400，黑白点阵，无额外粗体；内置中号从 32 缩到 26，大/特大使用 32/40 原生图集。缩放有笔画不均的可能，未取得当前屏幕实拍，不宣称发虚消除。
- 常规/易读主要切换 Latin，中文不随之变化；Custom 路径支持 TF 卡 MLF 包按字读取，缺失/无效时回退内置字。转换器生成 26/32/40 原生字图；本轮未确认 TF 上已有可用自定义包，不能把代码支持当作字体已安装。文鼎书苑宋、汉仪书仿仍未打包。
- 修正根 README 中过时的 20/32 字号及旧镜像信息；仅文档变动，无需重编译或刷写。

## 2026-11-15 手机媒体导入与图片归档交付

- 手机屏保页增加“只保存原图到 TF 卡”。图片原件和来源记录保存到 `/RUSTMIX/IMAGES/IMGxxxxx.*` 与同名 `.TXT`；选择设屏保时先归档原件，再保存设备适配 BMP 到 `/SLEEP`，并把屏保文件名写回来源记录。
- 新增手机“导入音乐”页：手机浏览器本地把支持解码的 MP3/M4A/AAC/WAV 转为播放器兼容的 PCM16、16 kHz、单声道 WAV；原音频、播放用 WAV、来源记录分别保存到 `/RUSTMIX/MUSIC/SRCxxxxx.*`、`AUDxxxxx.WAV`、`AUDxxxxx.TXT`。单段上限 5 分钟，原音频上限 32 MB。
- H3 图片归档仍在预览前保存 PNG 原图、提示词和 INFO 记录到 `/RUSTMIX/AI/IMAGES/Ixxxxxxx/`；设为屏保后在 INFO 中追加对应 BMP 文件名。没有调用 H3，未消耗生图额度。
- Chromium 手机/桌面回归通过，包含相册原图及记录归档、生成图归档顺序、音频原件保留、输出 WAV 头部与 16 kHz/单声道/16 位参数、TF 列表大小核对。Bridge 离线测试共 17 项通过；固件 release 使用 ESP-IDF 5.5.3 构建成功。
- 新镜像 `~/.local/share/moonlight-os/builds/20261115/moonlight-phone-media-private.bin`，4,566,176 字节，SHA-256 `4b957ff2a736629c90e12776895ea03497e09b1443abc44b39cd52750ce0e4c3`。目标设备 MAC 与既有记录匹配；仅将镜像写入应用分区 `0x10000`，写入哈希校验通过，没有擦除其它分区。
- 手机页面与 Chromium 回归测试提交：`fb1d269`（仅 2 个文件）；原工作区其余暂存改动仍保留。
- 刷写前应用分区备份：`~/.local/share/moonlight-os/device-backups/20261114-44b176a4e0c0/moonlight-image-archive-before-app-0x10000.bin`（5 MiB，SHA-256 `ce95d2e6ba725b6751dd4f0fca5da16fc82f3701e043d59b0bb635490e8b430f`）；16 MiB 整机备份仍保留。上一个图片归档固件镜像也保留作回退。
- Bridge 已重启并通过本机健康检查，`images_enabled=true`；没有发起 OpenCode 或 MiniMax 推理请求。实际手机上传、TF 卡读回/播放及本次刷写后的屏幕启动状态尚未实机验收，不能据此宣称通过。

## 2026-11-15 手机媒体写入回读校验

- 修复手机门户标签页遗漏“导入音乐”的问题；现在音频导入页可以切换显示。
- 相册原图、H3 PNG/提示词/任务记录、屏保 BMP、原音频及转换后的 WAV 均在上传后从设备下载读回，逐字节比对并计算 SHA-256；图片/音频来源记录保存相应摘要。
- Chromium 回归覆盖 SHA-256 标准向量、篡改数据拒绝、音频页可达、H3 预览前归档、相册原图归档、音频转码与屏保 BMP 回读；`node --check`、`git diff --check` 和回归均通过。
- ESP-IDF 5.5.3 Xtensa 发布构建成功。镜像 4,573,360 字节，占 5 MiB 工厂应用槽，余 669,520 字节。SHA-256：`02a1713136dcdbb1c552b9a30c7d05df172e41c8b961254b41ca5da51af2022a`。静态镜像检查有效；运行时 heap、PSRAM 和栈水位未测。
- 已提交 `bf34aee`（仅 `src/web/portal.html` 与 `scripts/test_mobile_portal.mjs`）。用户指南在原有未提交修改中追加了读回校验说明；不在本次提交中。
- 再次确认设备为 ESP32-S3 / MAC `44:B1:76:A4:E0:C0`；仅写入 `0x10000` 应用区，esptool 写后哈希验证通过。未擦除分区表、用户数据或整片 Flash。串口短读仅捕获“音频子系统已初始化”，未捕获门户启动标志。
- 实际手机连接与文件传输、设备 TF 卡实际读回、休眠图显示及音乐扬声器播放仍待实机操作验收。旧版应用镜像、刷前应用分区备份和整机备份均保留。
- 日志与产物位于 `~/.local/share/moonlight-os/builds/20261115/`：`moonlight-card-readback-build.log`、`moonlight-card-readback-tests.log`、`moonlight-card-readback-flash.log`、`moonlight-card-readback-private.bin`。

## 2026-11-15 中文字库独立切换、样例包与设备启动验收

- 根因确认：之前“界面字体”只改变西文字形；中文一直使用内置 Noto Sans SC 点阵，因此屏幕上最明显的中文看起来只随字号变化。现将西文字体和中文字库拆成两个独立设置。
- 外观设置新增“中文字库”行。固件启动和进入外观设置时扫描 `/sdcard/RUSTMIX/FONTS`，只列出包含 26/32/40 三档有效 MLF 的目录；按单字从 SD 读取，扫描目录与包数量有上限。空目录和坏包保持内置回退。中文字体选择与 Inter/Atkinson 西文字体、字号独立。
- 新增离线 TTF/OTF 转换器，支持合并多个字符子集并验证 UI 字符覆盖；设置页可显示包名。手机文件门户文档已补足文件页创建目录、逐个上传的步骤。
- 生成 Noto Serif SC Regular 400 样例包：7,447 个界面字形，26/32/40 px 三档，SIL OFL 1.1；ZIP 在 `~/.local/share/moonlight-os/builds/20261115/noto-serif-sc/NTSERIF-Moonlight-font-pack.zip`，SHA-256 `7b73a1acaa09365c07c81c8a2dca2d93c1b5bb30426f56bce7fbcee5e9bc49cb`。文鼎书苑宋、汉仪书仿未打包，当前无可验证的再分发授权。
- 验证：主机单元测试 343 项通过；Rust 格式检查、源码契约检查、`git diff --check` 通过。Clippy 16 条告警均在既有文件，新的 `font_pack.rs` 无告警。ESP-IDF 5.5.3 release ELF 4,686,632 字节，SHA-256 `925bc5f7a3e8781be1efc4eb874b67b15f440ce4a8c275af0f5c4c790f8964ae`。
- 设备：用 espflash 4.7.0 的仓库 ELF 刷写路径更新应用，未整片擦除。板卡 MAC `44:B1:76:A4:E0:C0` 匹配；串口启动报告 ELF SHA 前缀匹配、ESP-IDF 5.5.3、8 MiB PSRAM 自检通过、SD 挂载成功、Wi-Fi/SNTP 已连接。脱敏记录见 `~/.local/share/moonlight-os/builds/20261115/moonlight-font-selector-device-boot.log`。
- 刷写前备份 `~/.local/share/moonlight-os/device-backups/20261115-font-selector-44b176a4e0c0/moonlight-app-before-font-selector-0x10000.bin`：5 MiB、SHA-256 `8a5bf20542808431cb97205fba855230d790560598d3575a899d2c1e2a27903e`。设备实际分区表为 factory `0x10000`、长度 `0xFA0000`；本次 4,582,480 字节应用镜像落在备份覆盖范围内，分区表未改。
- 实机启动扫描显示中文字库目录 `package-count=0`，即自定义 Noto Serif 包尚未写入 TF；主机端扫描/选择和固件启动已验证，字库在墨水屏上的字形质量仍待目视验收。Wi-Fi 传输页默认关闭，需从 设置 → 网络 启动后用访问码登录，手机“文件”页上传包内文件到 `/RUSTMIX/FONTS/NTSERIF`，然后重新进入外观页选择。
- 当前工作树有大量原有暂存与未暂存改动，没有提交；未清理或回滚它们。

## 2026-11-15 佛山天气显示修复

- 实机串口确认天气没有显示的直接原因：`/sdcard/RUSTMIX/WEATHER.TXT` 不存在，旧固件因此未启动天气请求；Wi-Fi 与 SNTP 正常。
- 天气配置缺失时改用佛山市中心默认位置（23.02677, 113.13148，`Asia/Shanghai`）；有效的 TF 卡配置仍覆盖默认值，存在但无效的配置会明确报错。天气配置现在接受设备已支持的 `Asia/Shanghai` 时区。
- SD 卡示例和安装文档默认地点改为佛山。坐标对应 GeoNames 佛山市行政中心记录。
- 主机测试 347 项通过；Rust 格式、源码契约与 `git diff --check` 通过。ESP-IDF 5.5.3 release ELF 4,688,728 字节，SHA-256 `c288e8ea5a93e7b983458b54a0305fcd38951f03af226083a4efa5b4a6b3f9d3`。
- 设备已刷入并启动该版本。启动日志确认 `source=builtin-foshan`；第一次 HTTPS 连接超时，内置重试第二次成功，返回 4 天预报，墨水屏执行了局刷刷新。屏幕内容未用相机复核。
- 写入前整片 Flash 备份：16,777,216 字节，SHA-256 `1266e0cfce91cbde77ca9fe8c60bd808eb7f184ccb347e9db6568c8e567d6067`。备份及脱敏设备验证日志保存在 Git 外的 `~/.local/share/moonlight-os/`。
- 未修改分区表；没有将 Wi-Fi 密码写进状态记录或测试报告。工作树的既有暂存和未暂存改动继续保留。



## 2026-11-15 外网云端 Bridge 接入审计

- 本机 Bridge 的认证健康检查为 HTTP 200，当前配置指向 OpenCode Go / `deepseek-v4.1-flash`，图片入口已启用。健康检查只证明进程与配置可读，不证明上游对话或 H3 生图成功；既有 Go 实际请求曾返回 502，本轮未重复调用模型或生图。
- 只读检查到可用云主机 `tencent-sg-web-01`：Linux、Nginx 与 HTTPS 网站已运行，根分区约剩 13 GB。现有 `127.0.0.1:8787` 属于 `cekindo-ai-gateway.service`，不可覆盖；sshd 允许 loopback 反向转发。公网 `cekindo.top` HTTPS 可达，但 `moonlight.cekindo.top` 当前无 DNS 记录。
- 首轮 SSH 只读盘点成功；后续 SSH 到该主机的连接超时。未修改云主机、Nginx、防火墙或 DNS，未传输凭证。未使用 HTTP 暴露 Bridge。
- 建议链路：云端独立 HTTPS 子域名与 Nginx 路由 → `127.0.0.1:18787` → Mac 常驻反向 SSH 隧道 → 本机 Bridge。OpenCode/MiniMax 密钥继续留在 Mac，不迁移到云端；Mac 需要持续联网。云端根分区余量低于 15 GB，本轮未启动重构建或大文件操作。
- 外网手机经 Bridge 生成并不等于能写入家中设备 TF 卡。设备门户仍是局域网服务；要让离家时生成内容自动落卡，还需设备主动 HTTPS 拉取任务/资产的固件改动与实机验证。本轮未实现。
- 下一步阻塞项：恢复稳定 SSH 管理通道，并配置一个独立解析到该主机的 HTTPS 子域名。完成后再部署隧道与只允许该域名的入口；不得将设备 HTTP 门户或 Bridge 原始端口直接映射公网。

## 2026-11-15 XiaoZhi 腾讯云语音链路准备（本节更新上述云端盘点）

- 用户明确授权使用腾讯云主机承载语音桥接。SSH 只读连接本轮已恢复成功；主机为 Ubuntu 22.04、2 vCPU、约 3.6 GiB RAM，根分区剩余约 13 GiB。Docker 现有服务仍在运行，镜像约 4.816 GiB，其中仅 265 MiB 可回收；没有停止或修改现有服务。
- 目标改为 XiaoZhi 官方自托管语音服务经既有 TLS Nginx 对外提供 WSS，OpenCode Go 由私有网络中的兼容层调用。XiaoZhi 上游默认关闭认证；公网接入必须先开启认证、锁定 OTA 路由，并把后端端口仅绑定回环地址。此前关于“Mac 反向 SSH 隧道”的方案不再作为当前语音主链路。
- 新增 `bridge/patch_xiaozhi_session.py`：在 XiaoZhi 普通对话及函数调用的两个 OpenAI API 入口补上稳定 `x-opencode-session`，对未识别或部分修改的上游源码失败关闭。官方 Go 文档明确要求每个会话发送稳定会话 ID。该补丁尚未在真实容器中运行。
- 新增 `bridge/test_xiaozhi_session_patch.py`；与兼容层测试合计 10 项通过，覆盖固定 Go 目标、认证、流式转发、会话头校验、补丁幂等与上游形态不符时拒绝。没有测试真实 Go API。本轮前一次获准短请求未带稳定会话头并返回 HTTP 400；新一次最小请求已另行征求许可，未重试。
- 尚未部署：云盘余量 13 GiB，低于 15 GiB 资源门槛；运行中的应用也占用云主机内存。未拉取数 GB 的语音服务镜像、未删除文件或 Docker 数据、未修改 Nginx/DNS/防火墙、未把 Go 密钥传到云端。
- 只读空间盘点发现系统 journal 约 4.1 GiB、`/tmp` 约 1.5 GiB（其中有既有站点构建/发布暂存）、root Puppeteer 缓存约 636 MiB。均未清理；已请求用户只针对旧 systemd journal 是否压到约 1 GiB 作明确授权。
- 语音识别采用本地云端模型的资源尚待确认；语音播报默认 EdgeTTS 为中文女声，但会把模型回复文本交给 Microsoft，当前等待用户隐私选项。没有配置或外传任何 TTS 文本。
- 设备当前仍运行已刷入的 Rustmix 固件。XiaoZhi 完整镜像仍未刷入；本轮未改设备源代码、未构建新固件、未触碰实体设备。麦克风、扬声器、断线恢复和至少 10 轮语音会话都待实机验证。
- 下一步需先满足云端磁盘/内存余量，再生成私有认证配置并隔离部署；云端 health、设备握手、中文识别、AI 回复、播报及 10 轮通话必须分别取证，不能用单元测试替代。

## 2026-11-15 MiniMax 播报与云端准备跟进

- 用户选择 MiniMax 语音播报。已核实锁定的 XiaoZhi 服务端 commit `2dfaf44269e651775f2011162f8967d9fc3fdd5f` 自带 `minimax_httpstream` T2A v2 提供者。
- 新增 `bridge/patch_xiaozhi_tts_privacy.py`：对锁定上游源码进行原子、幂等、失败关闭的补丁；避免将助手文本、TTS 错误响应或详细异常写入日志；仅在确实收到音频后报告成功；不自动重试以免重复消耗语音额度。
- 新增 `bridge/test_xiaozhi_tts_privacy.py`。后续增加 `--direct-upstream` 选项与覆盖测试后，15 项本地离线测试通过；另外将补丁内存应用到锁定上游完整 383 行源码，Python 语法解析通过，确认文本日志字段被移除。没有修改该上游工作树，也没有部署补丁。
- 用户授权的 Go 修正测试已发送唯一一次，使用稳定会话头与 24 token 限制；请求超时，未自动重试。OpenCode Go 端到端语音链路仍未验证。
- 用户授权的 journal 清理已完成：从约 3.9 GiB 压到 1 GiB，释放约 2.9 GiB；清理后云盘约 16 GiB 可用。现有容器服务未停止；没有拉取镜像、修改 Nginx/DNS/防火墙或传输凭证。上次内存快照约 2.1 GiB 可用、swap 已用 520 MiB，部署前需复查。
- 本机 MiniMax 凭证为 Token Plan 类型，私有配置中未找到 T2A GroupId；官方计划页面含语音生成并说明文本/图像/语音共享额度，T2A 文档要求 API Key 和 GroupId。未验证当前凭证能否访问 T2A，未发送 TTS 请求。设备未刷 XiaoZhi，M1 语音和实机 10 轮验收仍待验证。
- ASR 当前优先评估腾讯云 VM 本地 Sherpa-ONNX。官方 int8 SenseVoice 模型约 228 MiB；本机 VM 实际内存峰值、中文准确率与实时系数仍未测量。腾讯 ASR 作为备选会额外把音频发给语音 API，本轮未启用。
- 凭证传输审批已解决；当前阻塞项是 MiniMax T2A GroupId、OpenCode Go 请求超时根因、ASR 模型运行资源和安全部署配置。API 密钥没有公开、也没有写入 Git。
- 2026-11-16：用户明确授权传输凭证。OpenCode Go 与 MiniMax 两个密钥文件已通过 SSH 加密流写入腾讯云 `<server-path>`；远端目录 `root:root 0700`，文件 `root:root 0600`，远端与本机 SHA-256 匹配；校验仅输出通过/失败，不打印哈希或密钥。没有创建服务、修改 Nginx 或启动模型。
- 2026-11-16：用户授权一次 MiniMax 合成测试并确认没有 GroupId。核对 MiniMax 官方 CLI 及官方 TTS 脚本后，使用 Token Plan Bearer Key 调用 `/v1/t2a_v2`（不带 GroupId）完成唯一一次短句测试：HTTP 200，`speech-2.8-hd`、`female-shaonv`，返回有效 32 kHz 单声道 MP3，27,636 字节，SHA-256 `193a30c29cedf86056068d8227c8e9f137e63c98241cb71d31b5dffb9f5def6c`，产物 `build/verification/minimax-tts-smoke-2026-11-16.mp3`。此结果只验证非流式 TTS API，不代表 XiaoZhi 流式 PCM 或设备播放通过。上游 `minimax_httpstream.py` 无条件附加 `GroupId=None`；已扩展本地失败关闭补丁，空 GroupId 时不附加参数，存在时维持原行为。15 项离线测试通过；补丁对锁定 383 行上游源码应用并通过 AST 解析。MiniMax 官方文档入口：[CLI](https://github.com/MiniMax-AI/cli)、[TTS 脚本](https://github.com/MiniMax-AI/skills/blob/main/skills/frontend-dev/scripts/minimax_tts.py)。
- 云主机检查显示根盘可用约 16.4 GB，`MemAvailable` 约 2.1 GiB、`SwapFree` 约 1.5 GiB、journal 约 264 MiB；现有八个容器均显示 healthy/up。SSH 连接间歇超时，一次只读重连成功、之后再次超时；公开的既有 `/health` 返回 HTTP 200。凭证已按授权传输；未重传、未部署服务。
- 锁定 XiaoZhi 上游 `openai.py` 与 `minimax_httpstream.py` 的本地补丁均在完整源文件内存应用、Python AST 解析通过；稳定会话头注入两处 LLM 请求路径。该检查不等于模型 API 或语音会话可用。
- 本机 Go API 域名的代理路径只读 HEAD 探测超时；直接 TCP/TLS 可达，HEAD 返回 404。已在 `bridge/opencode_compat.py` 加入可选 `--direct-upstream`，默认行为仍使用系统代理；尚未再次调用推理，也未在腾讯云验证出站路线。
- XiaoZhi 固件服务地址配置已只读核对：`ota.cc` 优先读设备 `wifi.ota_url`，为空才用编译默认 OTA；OTA 返回的 `websocket` 配置写入设置区，语音协议从 `websocket.url` / `token` / `version` 读取。这允许已运行 XiaoZhi 固件从 OTA 响应接收自托管 WSS 地址，但当前设备仍是 Rustmix，云端 XiaoZhi 服务尚未部署；不能据此视为设备可连。

## 2026-11-16 在线书库与网络音乐导入首版

- 手机门户新增 Project Gutenberg OPDS 搜索：一次用户操作只取一页，响应最多 64 KiB、最多 12 本；搜索最短间隔 5 秒。只接受古腾堡 HTTPS EPUB 地址；下载需勾选版权确认并再次确认，最大 16 MiB，先写 `.TMP`、由现有 EPUB 解析器校验后才改名进入 `/RUSTMIX/BOOKS`。门户文件页允许查看和下载自动生成的 `.EPUB` 长文件名。
- 手机门户新增 Internet Archive MP3 直链导入：只接受 `archive.org`、`www.archive.org` 与 `iaNNN.us.archive.org` HTTPS 主机，最多三次同域受限重定向，下载上限 32 MiB；设备先流式落临时 TF 文件，再传到手机本地解码/转换，最终原件、PCM16/16 kHz/单声道 WAV 和来源记录由既有流程保存并读回校验。音乐播放仍由现有 `AudioRuntime` 独占 I²S。首版是下载后播放，不是设备端在线流播或 MP3 解码。
- 没有导入第三方固件/播放器源码。ESP-IDF `esp_audio_codec` 与 ESP-GMF HTTP 播放示例仅保留为后续设备端实时流播评估对象；ESP-GMF 示例不能代表 Waveshare 音频驱动已兼容。音频播放稳定性优先，因此本阶段没有改 I²S 或语音录音路径。
- 验证：主机单元测试 `355 passed, 0 failed`；新增 OPDS/URL 策略测试 8 项通过；Chromium 手机 390 px 与桌面 1280 px 回归通过，覆盖页面无横向溢出、版权确认、标题按纯文本渲染、网络 MP3 POST 入口、既有音频转换和写后读回行为；`rustfmt --check`、前端 JS 语法检查和本次文件 `git diff --check` 通过。ESP-IDF 5.5.3 Release 构建通过，只有 `environment.rs::rounded_div` 未使用告警。
- Release ELF：`build/rustmix-idf553-ninja-target/xtensa-esp32s3-espidf/release/waveshare-epd397-rust-app`，4,717,400 字节，SHA-256 `29d9f6ba3fddf88ce8b8111173fc20d6ec37f5be5d5ff9cecfafc45bcc872c91`。该构建输出为 ELF；本轮未生成 ZIP 发布包，也未刷写实体设备。
- 整体源码契约脚本仍失败两项历史检查：`docs/USER_GUIDE.md` 缺少旧版标题 `## 7. Power-key maintenance and sleep`，主程序缺少旧按键标记 `rustmix-wave=power-key-short-menu-long-sleep-ready`；词法扫描及其他契约项通过。这两项未在本阶段改动，避免扩展到无关按键/文档修复。
- 尚未验证：设备真实联网访问古腾堡或 Internet Archive、手机到设备的实际传输、TF 卡写入、EPUB 实机阅读及扬声器播放。版权状态需用户按所在地核实。工作区此前已有大量暂存和未暂存改动；未创建混入旧改动的提交，未清理缓存或旧固件。

## 2026-11-16 温度单位统一

- 天气 API 显式请求摄氏度；天气现况、体感、预报高低温、板载温湿度与芯片温度显示统一使用 `°C`。设备信息页固定显示“摄氏度”，不再提供全局华氏切换。
- 删除区域偏好里的温度单位选择及环境页华氏换算。独立“单位换算器”仍支持用户主动进行 °F/°C/K 换算，不影响设备温度显示统一。
- 相关源码 `rustfmt --check` 与 `git diff --check` 通过；源码搜索未发现业务显示路径中的华氏单位残留。Open-Meteo 请求参数与官方 API 文档一致。
- 当时主机测试未能启动：在线 Cargo 更新索引超时，离线测试因缓存问题失败；温度变更后的独立主机测试仍未补跑。随后已修复校验通过的本地 crate 源码缓存，完成 Release 构建并刷入设备；构建产物与实机证据见下一节。

## 2026-11-16 当前 Release 固件写入与读回

- 构建前发现先前忽略的 `build/` 输出已不存在；因此从当前工作树重新构建，没有使用旧哈希或旧镜像。Cargo 锁文件中的 203 个 crate 压缩包校验全部通过，仅从原始压缩包恢复 15 个缺失源码文件；依赖版本未变。ESP-IDF 5.5.3 Release 构建成功，存在一个既有未使用函数告警 `environment.rs::rounded_div`。
- 私有 ELF：`~/.local/share/moonlight-os/builds/20261116/moonlight-os-online-books-music.elf`，4,717,400 字节，SHA-256 `919ec526aafb56adf6dc3dfded17250732f0c269b339ed66dac0ed2d94f26824`。应用映像：4,615,136 字节，位于 `0x10000`。
- 写入前新读整片 Flash：16,777,216 字节，SHA-256 `735bd8ec867b2f2d5830dca40fa244a4473665b7e9df7762efc803bca29c332b`。实际分区表为 factory `0x10000`、长度 `0xFA0000`，安全启动与 Flash Encryption 均关闭；本次未改分区表。
- 写后又读取整片 Flash并逐字节比对：应用区与当前映像完全一致；分区表一致。应用区外仅有 33 字节不同：bootloader 头字段偏移 `0x3` 从 `0x40` 变为 `0x4F`，以及偏移 `0x5050` 的 32 字节 SHA-256 随之更新；已验证更新前后摘要均匹配，bootloader 其余代码字节未变。这是 `espflash flash` 在指定 80 MHz Flash 设置时产生的元数据调整，需如实区别于“完全只写应用区”。写后整片 SHA-256 `b4243a9a227e637718ad9aad670bfe674119a163b0d2e78166d17815fcc59153`。
- 最终启动验证重验到同一 MAC，命中 `rustmix-wave=product-ui-shell-start`、`POST_FLASH_READY=yes`，未发现 ROM 下载模式。当前设备已恢复正常启动；重启后屏幕实际排版、Wi-Fi 请求、手机传输、TF 写入、EPUB 阅读和扬声器播放尚未实机验证。
- 构建/刷写日志保存在 `~/.local/share/moonlight-os/builds/20261116/`；刷前/刷后备份和读回比较在 `~/.local/share/moonlight-os/device-backups/20261116-pre-online-books-music-44b176a4e0c0/`。均在 Git 外，备份目录权限仅当前用户可读。

## 2026-11-16 二三级界面排版与照片屏保修复

- 排版调整覆盖全局字体度量、固定 label/value 列、按钮文字居中和省略、菜单行动态高度、状态栏空间，以及类别、日历、词典、文件预览、天气、网络、音频、设备信息等页面。中文使用常规字重；增加有限宽度混排换行及末行省略，避免字号变化后继续挤压相邻字段。
- 屏保矩形根因是无有效 SD 图片时的内置占位图。`built_in_sleep_frame()` 现在解码用户照片作为兜底；新安装代次启动时把 `MOONREF.BMP` 设为默认活动屏保，之后手机设置的活动图片仍可保留。参考 BMP 为 48,062 字节，SHA-256 `2a81b5d21990f27e5e94a8f71ddb047678a7ae5530047375c5cb1b5c54513fdf`。
- 主机单元测试 `359 passed, 0 failed`；测试构建显式使用私有参考 BMP。`cargo fmt --check`、`git diff --check`、`bash -n scripts/validate_source_contract.sh` 和完整源码契约检查通过。契约检查更新为当前中文按键说明、编辑器提示和电源键运行标记。Clippy 退出码为 0，但报告 28 项非阻断告警，散布于环境、日历测试、睡眠图片、录音、网络等模块；本轮未作无关重构。
- ESP-IDF 5.5.3 Release 构建成功。私有 ELF `~/.local/share/moonlight-os/builds/20261116/moonlight-ui-photo-layout.elf` 为 4,721,496 字节，SHA-256 `a1d890228afd638be1ba92b15c7364eaced525ee10cfe4a373b9ddeaf69cf3f4`。应用映像 4,617,472 字节，目标地址 `0x10000`。
- 设备已核对为 ESP32-S3、16 MiB Flash、MAC `44:B1:76:A4:E0:C0`。刷前整片备份 `~/.local/share/moonlight-os/device-backups/20261116-pre-ui-photo-layout-44b176a4e0c0/full-flash-before.bin` 为 16,777,216 字节，SHA-256 `b4243a9a227e637718ad9aad670bfe674119a163b0d2e78166d17815fcc59153`。刷后应用区 4,617,472 字节逐字节匹配生成映像，读回 SHA-256 `e398489db998fd3d88a5e03093662d58746274607635f7077e753a7eed533a66`；实际应用区内找到完整参考照片。
- 整片刷后读回 SHA-256 `a7bc9b8b8331cef4aa9f2ee67de79174ccfb1da345dac53bfa2a522b6515aae6`。差异仅在应用区与 bootloader 区：bootloader 区 21,333 字节变化；分区表 `0x8000–0x9000`、OTA 元数据区 `0x9000–0x10000`、应用分区其余尾部及 `0xFB0000` 之后的用户数据均与刷前一致。因此本次不是严格的“只写应用区”。刷后设备成功启动至 Rust 应用并初始化墨水屏、挂载 SD；未观察到 panic。
- 启动日志 `~/.local/share/moonlight-os/builds/20261116/moonlight-ui-photo-layout-boot.log` 报告 `MOONREF.BMP` 安装状态为 `not-needed`，表示新安装代次已存在；设备随后又经历正常显示初始化。Wi-Fi 启动在本次短测中超时，在线功能不算通过。没有相机实拍，因此屏保照片和各页面实际排版仍待目视验收。
- 代码仓库仍有任务开始前的大量暂存/未暂存变更；未创建混合提交。固件、日志和完整刷前/刷后 Flash 备份均在 Git 外的用户私有目录。

## 2026-11-17 手机 AI 页面构建与待刷写

**更新：已于设备恢复连接后刷入并读回验证。** 重新识别 ESP32-S3、16 MB、MAC `44:b1:76:a4:e0:c0`，安全启动和 Flash 加密关闭。刷前完整备份 `~/.local/share/moonlight-os/device-backups/20261117-phone-ui-44b176a4e0c0/full-flash-before.bin`，SHA-256 `657e42bd99573da57cc086c18c86a8c83735ee7ff0b767648514e1a5961aa8b5`。`espflash flash` 成功；刷后完整读回应用映像 4,631,040 字节与生成映像一致，SHA-256 `1c95619fce6125603a6f8b54a7521847a071319bc578f6612ca91e63e975eb86`；分区表一致，bootloader 区有 21,335 字节变化，其他应用区外区域无变化。刷后完整备份 SHA-256 `d516ae121d55784130c679fe771f3f18c775be08dd3a2cf43021ea114e7c9a14`。串口日志命中应用启动标记，检测到显示及 SD 相关日志，未发现 panic；手机页面视觉与设备语音仍待实测。刷写和启动日志位于 `~/.local/share/moonlight-os/builds/20261117/`。

- 当前手机 AI 页面源码已纳入 ESP-IDF 5.5.3 Release 构建。ELF `~/.local/share/moonlight-os/builds/20261117/moonlight-phone-assistant-ui.elf`，4,733,784 字节，SHA-256 `f621451a0b9938d007cdca17b1d761f64ae5e19c24fa7e2889af35258d0a67ad`。构建日志 `~/.local/share/moonlight-os/builds/20261117/moonlight-phone-assistant-ui-build.log`；构建成功，存在 1 项未使用函数 `rounded_div` 警告。
- 产物内已核实含“晚上好，我是月见。”页面字符串；现已刷入。
- 构建后主机未枚举任何 ESP 串口：`espflash list-ports` 无可用串口，`/dev` 仅发现 Bluetooth 与 debug-console 设备；刷前识别失败，因此没有读取当前 Flash、没有写入，也没有启动验收。
- 最近恢复点仍为 `~/.local/share/moonlight-os/device-backups/20261116-pre-ui-photo-layout-44b176a4e0c0/full-flash-after.bin`，16,777,216 字节，SHA-256 `a7bc9b8b8331cef4aa9f2ee67de79174ccfb1da345dac53bfa2a522b6515aae6`。从该备份解析的分区表为 NVS、PHY 与 16,000 KiB factory；本轮因设备不可枚举，未能新读回确认该表仍是当前状态。
- 下一步：检查手机页面视觉效果，并继续实现和验证设备端语音链路。

## 2026-11-17 布局契约与文字重叠审计

- 新增 `src/app/layout.rs`：把页面几何从绝对坐标改为"安全区 + 主题令牌"，行高由正文字体的 `line_height` 推导；提供 `page_bands` / `content_rect` / `stack_rows` / `centered_top`。零分配（行结果写入调用方切片），7 项单元测试覆盖 480×800 与 800×480 两种逻辑尺寸、20/26/32/40/56 五档行高、空区域与溢出上报。
- 新增测试专用 `app::typography::audit`：在 `cfg(test)` 下记录每次 `Text` 绘制的包围盒，`collisions()` 给出两两相交的文本块。`page_text_overlap_audit`（`#[ignore]`）渲染 19 个页面 × 4 档字号并输出报告。
- 审计基线：**20 处文字重叠**，集中在 Large / ExtraLarge 两档。已修两处共因：
  - 日历星期表头按固定 61 px 列宽排两个字，40 px 档字形宽 64 px 必然压列 → 改为按实测宽度选择双字/单字并居中，7 处归零。
  - 文件页空目录提示基线写死 180，大字档与标题下沿相撞 → 改为 `180.max(152 + 行高)`，3 处归零。
  - 审计总数 20 → **12**。
- 验证：`cargo +esp test --lib` **365 passed, 0 failed**（`missing_directory_uses_built_in_fallback` 需 `MOONLIGHT_SLEEP_BMP`，本机未设置，按既有环境限制跳过）；`rustfmt --check` 通过。
- 新增 `examples/render_pages.rs`：主机侧把任意页面渲染成 PBM，用于没有设备时目视检查排版（`cargo +esp run --example render_pages -- /tmp/pages`）。
- 未处理：文件列表行（名称/徽标基线固定，需随行高重构滚动行数）、首页 ExtraLarge、外观页预览标签、时钟 ExtraLarge，共 12 处，需按 `stack_rows` 迁移整页。
- 工作树原有暂存/未暂存改动未触碰；本次未创建提交。


## 2026-11-17 语音与模型链路打通

- 定位并修复模型侧断点：Go 端点要求 `x-opencode-session`，缺头即 400；补头后 **HTTP 200 / 5.2 s**，`billing_source=go`。此前的 400/502 不是额度问题。
- 兼容网关 `bridge/opencode_compat.py` 实测：OpenAI 格式 → 网关 → Go，**200 / 9.0 s**，返回中文回复与 usage。
- MiniMax TTS 实测：`status_code=0`，42,612 B MP3 → **16 kHz / 单声道 / PCM16 / 2.5 s WAV**，与设备播放器格式一致。
- 新增 `bridge/voice_loop.py`：文字或 WAV → 月见回复 → TTS → 设备 WAV，输出 `{question, reply, audio, ms_model, ms_total, usage}`；模型调用带 30 s × 2 有界重试；`reasoning_effort=none` 关闭思考后 `reasoning_tokens=0`，回复音频从 9.9 s 降到 6.7 s。全链路首跑 **20.2 s**（模型 9.5 s），单次成本 `list_cost≈1.8e-05`。
- 新增 `bridge/test_voice_loop.py`：**6 项离线测试通过**（会话头、关闭思考、超时重试、空回复、私钥权限、WAV 头），不联网不计费。
- 仍缺：ASR（本机无 whisper 模型，HuggingFace 下载实测 0 B/s；已留 `--asr-command` 接口）；固件侧"按键 → 录音 → 上传 → 播放"路径未实现。
- 延迟现状：一轮 7–10 s，几乎全为 Go 端排队（流式首字节同为 7.3 s）。对"按住说话、松手等回复"可接受。


## 2026-11-17 MiniMax 作为模型端验证

- `GET https://api.minimaxi.com/v1/models` 可用，返回 9 个文本模型（M3.1-Flash / M3 / M2.7(-highspeed) / M2.5(-highspeed) / M2.1(-highspeed) / M2）。此前 2069 报错只是型号过时。
- 实测 M3.1-Flash：带 system 角色时思考会吃满预算（max_tokens=160 → content 为空，finish=length，22.4 s）；把指令并入用户消息并给 512 tokens 后，6.0–12.9 s 输出干净。M2.7/M2.5-highspeed 会把 ` thinking` 漏进 content，不可用。
- 对比：Go + `reasoning_effort=none` 稳定 6.7 s，可关思考，作为主路径；MiniMax 同 key 覆盖文本 + TTS、不占编码额度，作为失败兜底。
- `voice_loop.py` 增加 `--provider go|minimax|auto`（auto 先 Go 后 MiniMax），MiniMax 路径合并系统提示、max_tokens=512、清理 think 块。`test_voice_loop.py` 扩到 **9 项离线测试，全部通过**。


## 2026-11-17 语音链路细节优化

- `voice_loop.py` 增加：会话记忆（`SessionStore`，6 轮，落 `voice/sessions.json`）、回复清洗（去 markdown/引号、按句截断）、每跳计时（`ms_asr/ms_model/ms_tts/ms_total`）、每跳有界重试、`finish_reason=length` 明确诊断、TTS 缓存（同文本只合成一次）、单飞锁、纳秒级文件名。
- 实测：模型 3.1–4.2 s、TTS 3.2–3.7 s、整轮 **6.4–7.9 s**（最初 20.2 s，下降约 60%）。剩余成本主要是网络往返。
- `test_voice_loop.py` 扩到 **15 项离线测试，全部通过**（新增：回复清洗、历史回放、每跳计时、缓存命中、文件名唯一性）。


## 2026-11-17 语音接口整合进 Bridge

- `bridge/server.py` 新增 `VoiceService` 与路由：`POST /v1/voice`（文字 → 回复 + 设备 WAV）、`GET /v1/voice/audio/<name>.wav`、`/v1/health` 增加 `voice_enabled`。鉴权沿用 Bearer 令牌；错误映射 400/429/502/503；音频路径白名单 + 目录逃逸检查。
- `Bridge(config, base_dir=...)` 支持注入运行时目录，默认 `~/.local/share/moonlight-os/bridge`。
- 测试：`test_server.py` 13 → **16 项**（语音往返、空消息、路径穿越、忙碌 429、缺密钥 503）；`test_voice_loop.py` 15 项。全部通过。
- 真实 HTTP 往返验证通过（临时实例）：200 + 中文回复 + 133,826 B WAV，`GET` 返回 `audio/wav` 且 RIFF 头正确。
- 观测到 TTS 偶发长时间挂起（一次 `ms_tts=52.9 s`，另一次 6.9 s），已将 TTS 超时从 45 s 降为 **20 s + 1 次重试**，最坏 40 s。
- 生产实例（<lan-ip>:8787）仍运行旧代码，需重启后才会暴露 `/v1/voice`。


## 2026-11-17 设备重新插上：屏幕回读固件刷入（未完成验收）

- 设备：ESP32-S3 rev v0.2 / 16MB / MAC `44:b1:76:a4:e0:c0`；刷前整片备份 16,777,216 B，SHA-256 `80c364c28e9d9486382f3df56c7a848bc93b6f7b261a3ae142e1b18f86f08a46`。
- 新增屏幕回读：`/api/frame.pbm`（P4，1=黑）+ `publish_frame()` 在每帧渲染后发布 + 门户新增"屏幕"页（canvas 解码、2 秒自动刷新）。主机测试 365 项通过。
- 构建环境三个坑（已定位）：① 仓库无 `.cargo/config.toml`，必须设 `CARGO_TARGET_XTENSA_ESP32S3_ESPIDF_LINKER=ldproxy`，否则报 `unrecognized option --ldproxy-linker`；② IDF 5.5 环境缺 ninja，需 `~/.local/bin/ninja`；③ **必须用 `scripts/build-moonlight-m0.sh`**，它才会注入 `partitions.csv` 与 `MOONLIGHT_WIFI_CONFIG/MOONLIGHT_SLEEP_BMP`。
- 手工构建（缺 sdkconfig 默认值）导致 `espflash flash` 写入了 IDF 默认分区表：设备当前为 nvs 0x6000 / factory 0xFA0000（16MB 单应用），原 5MB factory + 双 OTA + storage 布局被覆盖。应用仍正常运行（4.63MB 镜像 < 16MB），但布局与仓库记录不一致；后续可用刷前备份的 0x8000 段恢复。
- 刷入结果：应用区与构建产物字节一致（`verify_flash` 通过），启动标记 `rustmix-wave=product-ui-shell-start milestone=text-editor-layout-alignment` 出现，无 panic。
- **未完成**：Wi-Fi 连接失败（`wifi=连接失败 ... error=ESP_ERR_TIMEOUT`，ssid=<redacted>），因此门户与"屏幕"页无法打开，屏幕回读尚未实机验证。


## 2026-11-17 多 Wi-Fi 网络支持（方案 A）

- `WIFI.TXT` 支持多网络：空行分隔的块，每块 `ssid/password`，`timezone/ntp_server` 取首个出现的块；单块旧格式完全兼容。
- `NetworkConfig` 改为 `profiles: Vec<WifiProfile>` + `primary()`；新增纯函数 `rank_profiles()`：按扫描结果把"可见且已知"的最强网络排到首位，其余按文件顺序；扫描为空时保持文件顺序。
- `NetworkRuntime::connect` 改为：启动 → 扫描 → 排序 → 逐个尝试，失败 `disconnect()` 后试下一个；日志 `rustmix-wave=wifi-connect status=ok|failed ssid=<redacted> candidates=…`；快照记录实际连上的 SSID。
- 测试：主机 **368 项通过**（新增 3 项：双网络解析、时区来自后续块、按信号强度排序）。
- 固件已构建（canonical `scripts/build-moonlight-m0.sh`）并刷入，应用区大小 4,643,984 B。
- **未验证**：实机仍连不上 `密码是圆周率`（`ESP_ERR_TIMEOUT`）；本机 Mac 也不在任何 Wi-Fi 上，无法确认该 AP 是否存在。多网络切换行为待有第二个可用热点时验证。


## 2026-11-17 Wi-Fi 实机连通（多网络 + 认证方式修正）

- 根因一：配置里的 SSID 多了一个"可"字，实扫到的热点名是 `<home-ssid>`；扫描日志已能直接看出（`wifi-scan status=ok visible=14 ssids=[...]`）。
- 根因二：`connect()` 对所有网络硬编码 `AuthMethod::WPA2Personal`。已改为取扫描结果里该 SSID 的 `auth_method`，日志 `rustmix-wave=wifi-auth ssid=<redacted> scanned=… using=…`。
- 结果：设备连上 `密码是圆周率`，**ipv4=<lan-ip>**，rssi=-66 dBm，NTP 同步中；`ping` 3/3 通（87–349 ms）。`candidates=2` 说明热点作为第二候选保留。
- 新增诊断日志：`wifi-scan`（可见 AP 列表）、`wifi-auth`（扫描到的认证方式 vs 使用值）、`wifi-connect status=ok|failed ssid=<redacted>。
- 待验证：切换热点时的自动选择（需要关掉当前网络或走到热点范围内）。


## 2026-11-17 SoftAP 手机配网（第一版）

- 新增 `src/setup_ap.rs`：所有已配置网络都连不上时，设备起热点 `Moonlight-XXXX`（WPA2，8 位随机口令），屏幕/日志显示热点名、口令、`http://<lan-ip>`；页面可选择扫描到的 Wi-Fi 并输入密码，保存后写入 SD `/RUSTMIX/WIFI.TXT` 并重启。
- 复用已有写盘能力：`NetworkConfig::with_profile` + `save_to_path`（先写 .TMP 再 rename）。
- 触发条件：`connect()` 所有候选都失败（不新增菜单，失败即自救）。
- 实测（故意把密码改成错误值）：`setup-ap status=ready ssid=<redacted> password=a6dnqdd6 url=http://<lan-ip>`，网络页快照显示同一信息。
- 未验证：从手机连热点 → 打开页面 → 提交表单 → 重启后连上。本机 Wi-Fi 未能加入该热点（`networksetup` 调用超时），改为留给手机测试。
- 顺带修正：`wifi-connect status=connected` 之前无论成败都打印，现在只在真正连上时打印。


## 2026-11-17 配网入口 + 恢复联网

- 网络页新增第三项操作「手机配网（热点）」：`NETWORK_ACTION_COUNT` 2→3，选中后置 `setup_ap_requested`，主循环 `apply_setup_ap_request` 调用 `NetworkRuntime::start_setup_ap()`（先扫描取 SSID 列表，再 `stop()` 切 AP 起服务），并刷新网络快照。
- 失败自愈与手动入口并存：所有已知网络连不上时自动进配网；用户也可随时主动进入。
- 实测：设备已连回 `密码是圆周率`，**ipv4=<lan-ip>**，rssi=-80 dBm，**NTP 已同步**（2026-11-17 12:21:18 UTC）。此前那次连接失败是网络侧瞬时问题，不是配置损坏。
- 测试：主机 **371 项通过**（新增 3 项为配网写入相关）。
- 未验证：手机连热点 → 打开 <lan-ip> → 提交表单 → 重启后连上（需要真手机操作）。


## 2026-11-17 排版重叠 20 → 9（继续收敛）

- 日历"所选日期"面板：三种样式改用 `row_compact()`，基线全部由字形高度推导（`panel_top + 8 + h`），状态行移到面板下方 `panel_top + 112 + 6 + h`；修掉 Large/XL 两档共 2 处重叠。
- 时钟页：日期行基线由 `238 + body 字高` 推导，不再固定 274；修掉 XL 档 1 处重叠。
- 审计（19 页 × 4 档字号）：**20 → 12 → 9**。主机测试 **371 项通过**。
- 剩余 9 处集中在三个"查表式绝对坐标"页面：文件列表行（3，行高固定 66/54）、外观设置（3，整页按字号查表）、首页（3，XL 档卡片挤压）。这三页需要把查表改成按字体度量计算，工作量大于前两处，暂未动。
- 固件已重新构建并刷入（4,657,808 B 应用区），启动标记正常。
- 注意：本次启动 Wi-Fi 再次失败（`密码是圆周率` rssi 上次仅 -80 dBm），设备进入配网热点。信号处于临界值，建议靠近路由器或用 2.4G 频段主网络。


## 2026-11-18 排版重叠清零并设为闸门

- 收尾三处查表式布局：外观页（预览区按标题字高下推，不再撞最后一行）、文件列表（行高/步进由名称与徽标字高推导，7 行仍放得下）、首页功能卡（副标题基线 = 标题基线 + 正文字高）。
- 审计（19 页 × 4 档字号）：**20 → 12 → 9 → 3 → 0**。
- `page_text_overlap_audit` 从 `#[ignore]` 转为**默认测试**并加断言：任何页面在任何字号出现文字重叠都会让 `cargo test` 失败。
- 审计收集器改为 `thread_local`：并行测试下共享缓冲会串数据，导致闸门误报（已实测修正）。
- 主机测试 **372 项全过**（1 项因缺 `MOONLIGHT_SLEEP_BMP` 跳过）。固件已刷入（4,658,336 B），设备启动并连上 `密码是圆周率`。
- 语音闭环未完成：MiniMax 语音转写（`mmx.sh speech transcribe`）调用超过 90 秒无输出被中止；本机仍无 whisper 模型。


## 2026-11-18 语音闭环打通（声音 → 文字 → 模型 → 声音）

- 找到 MiniMax 语音转写端点：`POST https://api.minimaxi.com/v1/speech_to_text`，模型 **`asr-1.0`**（探测 `/v1/models` 之外的路由，400 报错里直接给出合法型号）。之前 `mmx.sh speech transcribe` 挂住，是因为包装脚本在没有代理变量时强设 `HTTPS_PROXY=127.0.0.1:7890` 并走 `npx` 现下载 CLI。
- `bridge/voice_loop.py` 新增 `transcribe_minimax()`（multipart，纯标准库），`turn(wav_path=...)` 在未配置 `--asr-command` 时默认走它。
- 往返实测（把之前 TTS 生成的 WAV 喂回去）：**ASR 3.9 s → 模型 4.2 s → TTS 4.0 s → 新 WAV，共 12.3 s**，转写文本正确（"佛山今天适合出门，带伞更稳妥，午后留意阵雨。"）。
- `bridge/server.py` 新增设备通道：`POST /v1/voice` 且 `Content-Type: audio/wav` → 原始 WAV（≤2 MB）→ 返回 `{question, reply, audio, ms_asr, ms_model, ms_tts, ms_total}`。实测 **200 / 13.3 s**，音频 `audio/wav` 221,132 B 可取回。
- 测试：bridge **17 项**（新增 ASR multipart、空转写、WAV 上传）+ 服务端 **16 项**，全过。
- 仍缺：固件侧"按键 → 录音 → POST → 播放返回 WAV"。


## 2026-11-18 设备语音闭环：录音已通，HTTP 段未通

- 修复卡死：录音循环原来"连读 40 次非阻塞读"，I2S FIFO 未填充即读空，随后立刻 finish 把 codec 推入异常态，导致主循环冻结（表现为无日志、ping 不通）。改为「读不到就 sleep 5 ms + 7 秒硬上限」，实测 **4 秒录到 128,160 字节**并写出 128,204 字节 WAV。
- 新增 boot 自检开关 `VOICE_SELFTEST_ON_BOOT`（临时）：开机 20 秒后自动跑一次完整语音轮，便于无人值守验证。**当前仍为 true，验证完需关闭**。
- 配置缺口：`WIFI.TXT` 里 bridge_url/bridge_token 前两次写入失败（插入锚点 `ntp_server=` 在该文件中不存在），导致 `try_device_voice_turn` 直接返回 false（表现就是"双击没反应"）。已改为在第一块末尾追加并核实 ELF 内含 `bridge_url=http://<lan-ip>:8788`。
- **未通**：设备端 HTTP 请求失败 `error=ESP_FAIL`，且服务端未见该请求；此前同一固件曾到达服务端但被判 413（无 Content-Length / 无 Content-Type 头）。服务端已改为对 /v1/voice「读体到 EOF、不信任 Content-Length」，设备端仍需显式设置 Content-Length 与 Content-Type。


## 2026-11-18 设备语音闭环打通（自检全链路通过）

- 三个根因逐一定位并修掉：
  1. **设备端 POST 被判 413**：`embedded_svc` 的 `initiate_request` 在 POST 且无 `Content-Length` 时走 chunked，服务端按 JSON 分支拒绝。改为显式传 `Content-Length`（该实现会把它转成非 chunked 长度）+ `Connection: close`。
  2. **服务端读体死锁**：改为"读到 EOF"后，客户端不关连接就一直等，设备 10 s 后 ESP_FAIL。改为**有 Content-Length 就按长度精确读**，只有 chunked 才读到 EOF。
  3. **静音被当故障**：自检时无人说话，ASR 返回空 → 502。现在空转写走"我没听清，再说一次。"，既符合产品行为，也顺带验证了下行播放。
- 自检全链路（无人说话）实测：
  ```
  recording-start 128000 → recording-done 128160 → recorded 128204
  → answered reply-chars=10 → downloaded 66952 → played
  → status=done recorded=128204 audio-bytes=66952 ran=true
  ```
  开机 42.7 s 起，57.4 s 结束，**整轮 14.7 s**。
- `VOICE_SELFTEST_ON_BOOT` 已置回 false 并重新刷入（4,671,440 B），启动后无自检、Wi-Fi 已连。
- 测试：bridge 17 项、服务端 16 项、固件 372 项，全绿。
- 待人工确认：真实说话时的播放音量与音质（自检只证明播放通路返回 Ok，没有听感验证）。


## 2026-11-18 "没声音"：定位到 WAV 头解析错误

- 用 ffmpeg 生成的回复 WAV **不是 44 字节头**：`fmt `(12,16) + `LIST`(36,26) + `data`(70,159382)，**PCM 实际从 78 开始**；固件按 `bytes[44..]` 直接跳过 44 字节，把元数据当成音频起点。
- 已改为按 RIFF chunk 遍历找 `data`（`pcm_payload()`），并处理 2 字节对齐。构建通过（4,670,704 B）。
- 未能刷入：USB 串口被占死（`espflash`/`esptool` 均报 Failed to connect），但设备本身仍在线（ping 通）。需要重新插拔 USB。
- 待验证：修好后是否真有声音；若仍无声，下一步查功放 GPIO39 与 ES8311 静音寄存器（设备自带「音频 → 播放测试音」可先做硬件判据）。


## 2026-11-19 WAV 解析抽成可测模块

- 新增 `src/voice_wav.rs`：`pcm_payload()` 按 RIFF chunk 遍历定位 `data`（含 2 字节对齐、越界截断），与固件门控无关，可在主机上测。
- 测试 5 项：标准 44 字节头、**ffmpeg 的 LIST 头（真实失败场景）**、奇数字节对齐、非 WAVE/缺 data、data 被截断。主机测试总数 **372 → 377**，全绿。
- `voice_turn::play()` 改用该模块；此前"跳 44 字节"的实现已删除。
- `VOICE_SELFTEST_ON_BOOT` 置回 false（源码状态），构建通过。
- 仍无法刷入：`espflash` 连不上设备（`Failed to connect to the device`），设备本身在线。恢复方式：长按 PWR 关机再短按开机，或拔插 USB。
