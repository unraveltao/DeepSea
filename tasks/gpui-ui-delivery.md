# DeepSea GPUI 实施任务拆分

本清单是 Q1–Q41 [总规范](https://github.com/unraveltao/DeepSea/blob/1736816296bffba41915995552681d5a72fe08cf/doc/deepsea/gpui/spec/UI-SPEC.md) 的 GitHub Issue 映射。各任务使用真实引擎、固定依赖和原版功能矩阵验证。先交付独立可运行的增量，剩余工作继续逐项核对。

| ID | 模块 | GP 任务 | Q 决策 | 依赖 |
|---|---|---|---|---|
| UI-01 | 引擎、会话与统一命令层 | GP-001, GP-002, GP-015 | Q1, Q9, Q31–Q35, Q37 | 无 |
| UI-02 | 一体式标题栏、窗口、主题与品牌 | GP-003, GP-017 | Q1, Q3, Q4, Q36, Q38–Q40 | UI-01 |
| UI-03 | 布局、简洁与专注、扩展工具栏及个性化 | GP-003, GP-006, GP-014, GP-017 | Q2, Q3, Q8, Q38–Q41 | UI-01, UI-02 |
| UI-04 | 抓包列表、虚拟滚动、过滤器及命令搜索 | GP-006, GP-007, GP-015, GP-016 | Q4, Q5, Q9–Q12, Q32–Q34, Q38 | UI-01, UI-02 |
| UI-05 | 协议树、Hex/ASCII、字段上下文和图示 | GP-008, GP-015 | Q6, Q7, Q13, Q33, Q35 | UI-01, UI-04 |
| UI-06 | 捕获首页、接口、实时捕获与配置 | GP-004, GP-005, GP-007 | Q11, Q23, Q29, Q32, Q34 | UI-01, UI-04 |
| UI-07 | 流跟踪、Decode As、协议分析和专家信息 | GP-009, GP-010, GP-015 | Q14, Q17, Q18, Q35 | UI-01, UI-04, UI-05 |
| UI-08 | 统计、会话、端点及图表 | GP-010, GP-011, GP-015 | Q14–Q16, Q19–Q22, Q35 | UI-01, UI-04, UI-05 |
| UI-09 | 电话、RTP 与无线分析 | GP-012, GP-015 | Q24–Q26, Q35 | UI-01, UI-05, UI-07, UI-08 |
| UI-10 | 设置、Profiles、插件、名称解析与规则 | GP-003, GP-014, GP-015 | Q4, Q27, Q28, Q36, Q41 | UI-01, UI-03, UI-04 |
| UI-11 | 文件、导出、帮助、工具和全部长尾入口 | GP-013, GP-014, GP-015 | Q29–Q35 | UI-01, UI-04, UI-05 |
| UI-12 | 端到端功能保全、性能、Windows 包与工程文档 | GP-016–GP-019 | Q10, Q36, Q37, Q1–Q41 | UI-01–UI-11 |

## UI-01 · 引擎、会话与统一命令层

实际 sharkd、dumpcap 生命周期和窄 ABI 能力图；建立统一命令 ID、动态菜单、快捷键和状态注册，所有 UI 调用同一命令。

**验收** 在真实 fixture 对照 load/status/frames/frame/filter，命令的启用条件、取消、错误和崩溃恢复；原版运行时动作逐项登记。

## UI-02 · 一体式标题栏、窗口、主题与品牌

GPUI 原生窗口一体化顶栏、菜单按钮与 Alt 唤出、窗口控制、环形鲨鱼 02 矢量/ICO、黑白 tokens 与字体/高对比。

**验收** Windows 原生拖动、双击、Snap、系统菜单、缩放、焦点/无障碍及不同 DPI；Linux fallback；16–256px 图标检查、双主题实机对照。

## UI-03 · 布局、简洁与专注、扩展工具栏及个性化

A/B/C/D 和其他原版布局、splitters、菜单/工具栏/侧栏模式、密度、预设与独立自定义、保存恢复。

**验收** 切换各模式保留实际命令、窗口与选择；重启恢复布局、列、导航及快捷键；高 DPI/窄窗口无裁切，视觉参考。

## UI-04 · 抓包列表、虚拟滚动、过滤器及命令搜索

七默认列与原版所有列、列增删重排缩放排序、标记忽略注释、语义色/规则、虚拟分页缓存、过滤补全/历史/收藏/常用协议、命令搜索。

**验收** 相同 fixture 行内容和命中数、无过期结果；实际 Apply/Clear/错误、快捷键、滚动、100k/1M 性能及取消。

## UI-05 · 协议树、Hex/ASCII、字段上下文和图示

完整字段层级、多来源 bytes/重组/解密、Offset Hex ASCII、字段/字节双向定位、搜索、右键、复制/过滤/应用为列、Packet Diagram。

**验收** 实际 DNS/TLS/HTTP fixture 对照字段及字节范围，选包/字段联动、复制和命令、折叠搜索、独立窗格及图示。

## UI-06 · 捕获首页、接口、实时捕获与配置

首页历史/接口，Input/Output/Options、BPF、混杂监控、snaplen/buffer 轮换/停止条件、dumpcap 受控、extcap、停止与冻结滚动分离。

**验收** 独立命名空间回环和 Windows Npcap 受控自发流量；接口状态、权限/错误、停止、文件完整性、实时刷新和选择保持。

## UI-07 · 流跟踪、Decode As、协议分析和专家信息

Follow Stream 双方向格式、搜索/保存、Decode As、启用协议、专家等级/分组/详情/报文跳转及窗口模式。

**验收** TCP/UDP/TLS/HTTP 等上游样本，方向与原版流数据等价、筛选/保存、协议设置、专家数量与报文跳转。

## UI-08 · 统计、会话、端点及图表

Protocol Hierarchy、Conversations、Endpoints、I/O Graph、Flow Graph、TCP Stream Graph、SRT、plots、全部相关 taps 和交互。

**验收** 同 fixture 精确计数/方向/时间轴/单位，排序筛选导出，图表缩放、精确读数与报文跳转，独立及内嵌模式。

## UI-09 · 电话、RTP 与无线分析

VoIP/SIP/信令、RTP 丢包抖动/波形/播放器/导出、WLAN、Bluetooth Devices/HCI 及平台条件。

**验收** 上游公开电话/无线 fixtures 同计数与统计、播放同步与导出，条件注册及禁用状态。

## UI-10 · 设置、Profiles、插件、名称解析与规则

可搜索首选项、原协议/TLS/列/字体/解析、profiles 继承、规则顺序/预览/校验、插件、导入导出与恢复。

**验收** 旧配置数据和插件/平台兼容，标记和自定义色规则语义、导入导出失败恢复、重启加载及隔离测试。

## UI-11 · 文件、导出、帮助、工具和全部长尾入口

全部文件格式、文件集、历史、合并/保存/重载、导出解析/对象/原始 bytes/TLS keys、打印、Firewall ACL、Lua、Help/Tools 及动态长尾。

**验收** 公开 fixture 格式往返、过滤范围/输出一致性、失败安全；逐项检查菜单/右键/快捷键和原版行为。

## UI-12 · 端到端功能保全、性能、Windows 包与工程文档

维护逐行功能矩阵，Windows x64 运行包及 SHA256、Linux 构建、实拍双主题 28 屏、性能、README/AGENTS/CHANGELOG/ADR/BUILD/STATUS，阶段交付。

**验收** 同版同配置对照，逐项标记通过/失败/阻塞/未验，100k/1M 真实测量，Windows Npcap 受控抓包，完整依赖及可复现 build，所有功能实际验收。

本地或模拟截图仅供设计对照。每项实际验收须更新 [功能保全矩阵](../doc/deepsea/gpui/FEATURE-PARITY.md)、报告和对应提交。

UI-02、UI-03、UI-12 保留[早期三模式概念图](https://github.com/unraveltao/DeepSea/blob/1736816296bffba41915995552681d5a72fe08cf/doc/deepsea/gpui/spec/design/integrated-titlebar-modes.png)供追溯。按后续确认，简洁默认单行，双行由独立的 Extended Toolbar 开关控制，侧栏宽度单独设置。Professional 仅用于读取旧配置。验收覆盖简洁、简洁加扩展工具栏和专注各自的深浅主题，逐项核对窗口行为、捕获、选择与过滤状态。

## GitHub Issue 正式编号

总规范 [#1](https://github.com/unraveltao/DeepSea/issues/1)

| 模块 | GitHub Issue |
|---|---|
| UI-01 | [#2](https://github.com/unraveltao/DeepSea/issues/2) |
| UI-02 | [#3](https://github.com/unraveltao/DeepSea/issues/3) |
| UI-03 | [#4](https://github.com/unraveltao/DeepSea/issues/4) |
| UI-04 | [#5](https://github.com/unraveltao/DeepSea/issues/5) |
| UI-05 | [#6](https://github.com/unraveltao/DeepSea/issues/6) |
| UI-06 | [#7](https://github.com/unraveltao/DeepSea/issues/7) |
| UI-07 | [#8](https://github.com/unraveltao/DeepSea/issues/8) |
| UI-08 | [#9](https://github.com/unraveltao/DeepSea/issues/9) |
| UI-09 | [#10](https://github.com/unraveltao/DeepSea/issues/10) |
| UI-10 | [#11](https://github.com/unraveltao/DeepSea/issues/11) |
| UI-11 | [#12](https://github.com/unraveltao/DeepSea/issues/12) |
| UI-12 | [#13](https://github.com/unraveltao/DeepSea/issues/13) |

已启用 GitHub Issues；ready-for-agent 标签用于已确认的任务。Linear 专用团队创建因当前套餐团队数量上限阻塞，尚未开启双向同步或创建重复任务。当前以 GitHub Issues 为实施跟踪入口。

## 性能与页面对照补充

工作台界面经用户验收后，再以 [专项验收规范](https://github.com/unraveltao/DeepSea/blob/1736816296bffba41915995552681d5a72fe08cf/doc/deepsea/gpui/spec/PERFORMANCE-ACCEPTANCE.md) 为验收条件。#2/#5/#6/#7/#9 分别提交引擎与任务、列表过滤、树/字节、捕获、图表的性能及正确性证据；#13 整合原版与 GPUI 同机同状态对照、10 万/100 万公开样本原始测量记录、28 屏和六套模式截图。#3/#4 优先交付一体标题栏、模式与主题切换和实际 Windows 验收截图。

## 实施进度（2026-12-27，审阅代码冻结于 `32fcc69`）

Windows x64 范围验收记录见 [acceptance/32fcc69/README.md](../doc/deepsea/gpui/acceptance/32fcc69/README.md)：仅覆盖已测工具栏与抓包网格用例，整体设计验收与 Wireshark 功能保全仍未关闭。以下 Linux 记录属于更早构建。

| Issue | 模块 | 状态 | 证据 / 限制 |
|---|---|---|---|
| #3 | UI-02 | Linux 已交付；Windows 范围验收通过，设计待对齐 | 早前 Linux：`2f96eba`；`doc/deepsea/gpui/screenshots/` 三模式双主题、菜单与 Alt。Windows `32fcc69`：Simple 44 px（默认）、独立 Extended Toolbar 80 px（两行）、Focus 40 px，各明暗主题；右上布局/侧栏/模式控件、菜单呈现、Snap、其他 DPI、系统菜单未验 |
| #4 | UI-03 | Linux 已交付；Windows 范围验收通过，密度与设计待对齐 | 早前 Linux：`2f96eba`、`514f561`；A/B/C/D 布局、首选项持久化与重启恢复。Windows `32fcc69`：Simple/Extended/Focus 双主题；Professional 仅为旧版别名；当前行高 26/30/34，设计要求 22/26/30；其余 DPI、splitters、设计对齐未完成 |
| #5 | UI-04 | 进行中；Windows 范围验收通过已测过滤/选包/网格/滚动 | 早前 Linux：`fec8cc2`、`d926346`（字段补全/历史/收藏、注释与引擎标记显示）。Windows `32fcc69`：`dns` 命中 64/587，31 次捕获/373 条可见行观察，无半截徽章，滚轮整行对齐；窄窗口裁切、列配置/排序、设置标记/忽略、注释编辑删除、规则/虚拟滚动、逐动作 CSV 状态未验 |
| #2, #6–#12 | UI-01, UI-05–UI-11 | 进行中 | Windows `32fcc69`：每系统相同 71 项测试通过，包在构建机校验（未签名、未做干净机测试）；帧 496 字节/字段联动已抽查；捕获、统计、电话、无线、导出等多数待实现；性能与 28 屏对照未做 |

详细实测记录见 [doc/deepsea/gpui/STATUS.md](../doc/deepsea/gpui/STATUS.md)。
