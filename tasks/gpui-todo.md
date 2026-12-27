# DeepSea GPUI 完整开发任务书

Tom 已批准 Rust + GPUI、环形鲨鱼 02、黑白 28 屏 Pencil 方案。上游 Wireshark 5.0.1 功能完整保留是验收条件。当前仅进入新技术迁移，Qt 的通过结果属于历史对照。每项代码采用小批量可恢复提交，同时更新功能矩阵、实际证据和剩余项。

| ID | 实施范围 | 必须实际验收 |
|---|---|---|
| GP-001 | Cargo 工程、精确 GPUI/Rust 版本、Windows/Linux 原生最小窗口、构建与测试脚本 | 固定 Cargo.lock，实际窗口及 Windows PE x64；验证工具链、依赖和许可证 |
| GP-002 | sharkd stdio 适配器、上游 engine 版本检测、真实 pcap/pcapng 加载、分页和字段数据 | 同 fixture 原版/新界面数值一致，响应 ID、错误/超时/取消、进程回收和重启 |
| GP-003 | App state、GPUI 双主题和设计 tokens、环形鲨鱼 02 原创矢量/ICO 、菜单/焦点/快捷键/辅助功能 | 16/24/32/48/64/128/256px 实测，Windows PE icon，黑白界面截图与设计，快捷键无碰撞（Ctrl+K 保留 Capture Options；命令 Ctrl+Shift+K） |
| GP-004 | Home/Start capture、接口列表活动、文件历史、打开/重载/多会话 | 同接口/文件状态、离线和错误反馈、用户 profile 保留 |
| GP-005 | dumpcap 生命周期、BPF、接口多选/缓冲/Snaplen/文件轮换/停止条件、实时更新、取消、保存、extcap | 不扩大权限；受控回环、自发数据、停止/错误/保存/权限边界，Windows Npcap 及 Linux 分别验证 |
| GP-006 | Packet list 按页虚拟化、列配置/排序/时间格式、标记/忽略/注释/冻结/多色/自定义规则 | 真实包列表、精确过滤/排序、滚动、列操作和规则兼容，10万及100万包测量 |
| GP-007 | 显示过滤器表达式/校验/自动补全/历史/宏、查找/跳转 | 同原版命中和错误信息，正确取消过期请求；快捷键与上下文动作 |
| GP-008 | 协议树/字段搜索、字段操作、HEX/ASCII 选择双向联动、重组/解密/多数据源、packet diagram | 同帧/字段/字节范围、复制/应用过滤器/应用列/协议树折叠、详情一致 |
| GP-009 | Follow stream、Decode As、启用协议、协议设置 | 相同 TCP/UDP/TLS/HTTP 等 fixture，流重组、选择/保存/解码设置 |
| GP-010 | Statistics、Conversations、Endpoints、Protocol Hierarchy、Expert、Capture File Properties | 同统计计数、方向、筛选、排序/导出及实际窗口 |
| GP-011 | I/O graphs、TCP stream graphs、flow graph、plots、Service Response Time、各协议专用 tap | 同数据和时间轴，交互、过滤、导出；非等价 API 缺口逐项设计 |
| GP-012 | VoIP、SIP、RTP、播放器、信令、WLAN/Bluetooth、无线统计 | 同上游真实 fixture/音频/信令统计，不丢平台条件与 extcap |
| GP-013 | 文件格式、合并、保存/另存、文件集、打印、导出包/解析/对象/原始字节/TLS keys | pcap/pcapng及上游格式往返、导出内容、文件完整性、失败恢复 |
| GP-014 | 首选项、profiles、继承、插件、名称解析、协议、过滤/着色规则、Help/Tools | 旧数据兼容、恢复原始设置、启用/禁用状态、安全配置、系统差异 |
| GP-015 | 上游动态动作、平台与插件功能、全部右键/菜单/快捷键、无障碍和错误恢复 | 每条矩阵逐项对应实际实现和证据，未验不能标通过 |
| GP-016 | 性能与稳定性 | 同公开 fixture 10万/100万行首屏毫秒、滚动、RSS/峰值、过滤延迟、取消响应、文件加载/退出恢复；明确硬件/版本/优化 flags |
| GP-017 | 28 画板黑白逐屏对照、真实 UI 效果 | 所有专业窗体/详情截图，标识 matched/partial/not started 并注明具体差异 |
| GP-018 | Windows 原生 GPUI EXE 与 portable ZIP、Linux 原生二进制、配置和依赖 | 真正 PE x64、运行截图、离线真实引擎、Npcap 受控抓包（驱动需授权）、所有依赖、SHA256/对应源码及许可证 |
| GP-019 | 文档/交付 | 根 AGENTS、README（Player-Notes 风格、Logo 100px、真实链接/截图、上手、快捷键、CLI、数据维护、归属）、CHANGELOG、ADR、BUILD、STATUS、功能矩阵、完整测试及限制；独立开发分支，不发布正式 Release |

## 最小真实里程碑

GP-001、GP-002 优先完成，再做 GP-003/004/006/007/008 的实际使用路径。使用同一上游引擎真实 fixture，先证明文件打开、显示过滤校验、分页列表、选包协议字段与字节范围、黑白主题、基本导航、命令搜索。其余明确待迁移，禁止虚构功能和完成数。保持所有原版入口的等价验收目标。明早如果不满足全部项目，只交付真实可运行的部分并标注限制。Qt 版本单独标识。

验证证据需要日志/测试/实际截图/commit，详见 [功能保全矩阵](../doc/deepsea/gpui/FEATURE-PARITY.md) 和 [ADR](../doc/deepsea/gpui/ADR-001.md)。

## GPUI 阶段进展（2026-12-27）

- Windows x64 `32fcc69` 范围验收已记录于 [acceptance/32fcc69/README.md](../doc/deepsea/gpui/acceptance/32fcc69/README.md)：Windows 与 Linux 每系统相同 71 项测试通过；150% DPI 下 Simple 44 px、独立 Extended Toolbar 80 px、Focus 40 px 各明暗主题六套原生截图；31 次捕获/373 条可见行观察；整体设计验收与功能保全仍未关闭，窄窗口裁切、其余 DPI、Snap、Npcap、性能与逐动作 CSV 状态未验。
- GP-001/GP-002/GP-003 的 Linux 部分已实际验证（更早构建）：Cargo 锁定、GPUI 0.3.0、真实 sharkd 适配、分页列表、协议树/字节联动、黑白主题、环形鲨鱼 02、一体标题栏与三模式双主题截图（`2f96eba`、`514f561`）。
- GP-006/GP-007/GP-008 部分实现：真实列表分页、过滤校验/应用/清除、过滤字段补全/历史/收藏（`fec8cc2`）、报文注释追加与引擎标记/忽略显示（`d926346`）、快捷过滤、协议树与 Hex/ASCII 选择联动、复制；`32fcc69` 修正共享列布局与滚轮整行对齐；列配置/排序、设置标记/忽略、注释编辑删除、着色规则、字段搜索与图示尚未完成。
- GP-017 的 Linux 双主题三模式截图属于更早构建；Windows 六套 `32fcc69` 原生截图已交付，28 屏全量对照、GP-004/005/009–GP-016、GP-018/019 的其余 Windows 包检查与性能测量仍待完成或阻塞。
- 完整逐项状态、失败/阻塞/未验项和证据提交见 [doc/deepsea/gpui/STATUS.md](../doc/deepsea/gpui/STATUS.md) 与 [功能保全矩阵](../doc/deepsea/gpui/FEATURE-PARITY.md)。
