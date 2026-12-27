# DeepSea 正式 UI、产品行为及验收规范（Q1–Q41）

批准状态：Tom 已确认全部 41 项决策；默认简洁模式。本文是开发与验收的产品规范。现有 GPUI Windows 开发预览只代表已实测的阶段成果，功能保全仍是发布验收门槛。

## Problem Statement

DeepSea 需要交付一个精致、紧凑的原生 Windows/Linux 网络分析工作台。当前阶段 GPUI 原型尚有界面差距，原版 Wireshark v5.0.1 的全部功能、操作语义、数据格式、插件及平台条件必须得到保全。

## Solution

Rust + 官方 GPUI（固定兼容版本），复用 Wireshark 5.0.1 的 sharkd 本地 stdio、dumpcap、epan/wiretap 及窄 ABI 补缺。默认简洁模式；完整菜单与操作按需调用。批准的环形鲨鱼 02，Obsidian/Porcelain 黑白主题；A 三窗格默认，B/C/D 可选。总规范与拆分的子 issue 承担实际验收。

## User Stories

1. 作为专业分析人员，希望以完整分析能力为主并提供渐进式入门。
2. 作为用户，希望默认看到上方报文列表、左下协议树、右下字节视图。
3. 作为用户，希望选择紧凑、标准、舒适三档密度，默认紧凑。
4. 作为用户，希望普通数据黑白灰、协议低饱和彩色标签、异常红、明确成功绿、选中深海蓝，原规则可自定义。
5. 作为用户，希望默认七列 No. / Time / Source / Destination / Protocol / Length / Info 且可增删、重排、缩放和排序。
6. 作为分析人员，希望完整可展开协议树、字段名值及过滤表达式。
7. 作为分析人员，希望同步查看偏移、Hex、ASCII，并与协议字段双向定位。
8. 作为用户，希望拖动分隔、切换 A/B/C/D 布局、隐藏侧栏和窗格并记住配置。
9. 作为原版用户，希望保留全部右键及快捷键，并新增命令搜索。
10. 作为分析人员，希望虚拟滚动显示大量包，全部报文仍可搜索、排序、过滤。
11. 作为实时抓包用户，希望暂停自动滚动与停止抓包分离，保持当前选择。
12. 作为过滤器用户，希望语法校验、补全、历史、收藏及常用协议筛选，Enter/Apply 提交并显示总数与命中数。
13. 作为分析人员，希望字段搜索、复制、过滤、应用为列，保留原版操作。
14. 作为分析人员，希望专业工具支持工作台内及独立窗口。
15. 作为分析人员，希望 Protocol Hierarchy 保留精确层级统计并辅助比例条。
16. 作为分析人员，希望 Conversations 的协议标签、方向、排序、列、筛选、跟踪和图表。
17. 作为分析人员，希望 Follow Stream 双方向颜色、等宽内容、原格式、搜索、选择及保存。
18. 作为分析人员，希望 Expert Information 原等级、筛选、分组、详情并跳转报文。
19. 作为分析人员，希望 Endpoints 精确收发统计、地址解析、排序、会话联动和导出。
20. 作为分析人员，希望 I/O Graphs 上图下配置，支持全部曲线、单位、间隔、统计、筛选、缩放及导出。
21. 作为分析人员，希望 Flow Graph 时序箭头、时间、帧号、筛选及原报文跳转。
22. 作为分析人员，希望 TCP Stream Graphs 全部原类型、方向切换、精确读数与导航。
23. 作为抓包用户，希望捕获 Input/Output/Options、接口活动、多选、BPF、混杂、监控、snaplen、buffer、extcap、轮换和停止条件。
24. 作为电话分析人员，希望通话、详情、SIP 信令、关联筛选及协议专用窗口。
25. 作为 RTP 用户，希望流统计、丢包抖动、时序、波形、同步及原播放器导出。
26. 作为无线分析人员，希望 WLAN、Bluetooth Devices、HCI 及全部原平台条件功能。
27. 作为配置用户，希望可搜索设置树与完整原协议、TLS、字体、列及名称解析设置。
28. 作为配置用户，希望 profiles、着色规则顺序/预览/过滤校验、导入导出和旧配置兼容。
29. 作为文件用户，希望历史及文件属性、打开、保存、合并、重新加载、文件集。
30. 作为导出用户，希望保留报文、解析、对象、原始字节、TLS key 等全部原范围与格式。
31. 作为原版用户，希望保留 11 类菜单、顺序、分组与动态注册。
32. 作为原版用户，希望全部状态相关快捷键、Ctrl+E、Ctrl+K 原语义及新增 Ctrl+Shift+K。
33. 作为原版用户，希望列表、字段、字节、表头、图表及统计等上下文菜单完整且状态正确。
34. 作为分析人员，希望状态栏展示捕获、总数、过滤、丢包、profile、字段与任务状态。
35. 作为专业用户，希望 Decode As、Packet Diagram、SRT、专用 taps、Lua、extcap、Firewall ACL、打印、帮助和全部长尾功能。
36. 作为用户，希望未保存提示、错误、取消、焦点、缩放、HiDPI、高对比度和无障碍能力。
37. 作为验收人员，希望逐项对照原版、实际操作及相同抓包数据，获得可复现实证。
38. 作为用户，希望工具栏默认高频操作，溢出菜单按需调用且可定制。
39. 作为用户，希望菜单栏可隐藏/唤出，侧栏完整/图标/隐藏，隐藏控件不改变功能与快捷键。
40. 作为用户，希望简洁（默认）、专业和专注模式。
41. 作为用户，希望独立自定义工具栏、列、导航、布局、密度、快捷键并自动保存/恢复默认。

## Implementation Decisions

- 统一命令注册及状态，各菜单、按钮、快捷键、右键、搜索指向同一实际动作；隐藏视觉入口不禁用动作。动态和平台入口逐项处理。
- 首选将 Windows 默认标题栏和应用菜单整合为自定义紧凑顶栏（移除重复空白行），保留程序身份、拖动、双击最大化、最小化/最大化/还原/关闭、系统菜单、Snap、缩放和无障碍；平台能力不足时保留原生标题栏。确认的设计效果图为视觉基线，新品牌图形使用批准的环鲨 02；效果图示例数值及偶然生成的选项不得作为实际功能或统计语义。
- A 默认上表下左右树与 bytes，B 全宽垂直排列，C 右侧详情，D 标签抽屉；原版其他布局也保留。简洁/专业/专注预设和用户定制独立持久化。
- 数据状态单一来源，分页面、取消、过期结果保护；真实字段/字节数据；统计图精确读数和回报文。保持原版全部功能和数据语义。
- 参照已提交的 [架构 ADR](../ADR-001.md)、[原版功能矩阵](../FEATURE-PARITY.md)、[任务书](../../../../tasks/gpui-todo.md)。GPUI 标题栏实现以锁定版本实际 API 与平台行为验证为准，参考 [GPUI TitlebarOptions](https://docs.rs/gpui/latest/gpui/struct.TitlebarOptions.html) 及 [Windows 标题栏设计](https://learn.microsoft.com/en-us/windows/apps/design/basics/titlebar-design)。

## Testing Decisions

- 首选实际 Windows 原生 UI + 真实公开 pcap/pcapng、实际引擎和受控捕获作为最高验收边界；对照同上游版本、fixture、profile 和平台。通过引擎适配器的已有单元/真实 sharkd 集成测试定位差异，复用既有回归证据。不可用 mock 或截图代替功能测试。
- 逐项原菜单/动态动作/右键/快捷键/状态、读写与统计结果。10 万、100 万包记录首屏、内存、滚动、过滤和取消。Windows x64 EXE/依赖包及驱动捕获；Linux 原生构建。黑白截图对照批准效果。逐条标记 passed/failed/blocked/not verified 并链接证据。
- 交付 README（Player Notes 风格）、AGENTS、CHANGELOG、构建说明、已知限制、对应 commit 和 SHA256；原 Qt 参考单独标识。

## Out of Scope

全量重写协议解析引擎、擅自删除上游功能、未验证的新增功能/改变统计含义、默认分支合并或正式发布。

## Further Notes

Q1–Q41 已全部确认；简洁模式默认。功能拆分通过 [实施任务](../../../../tasks/gpui-ui-delivery.md) 和 GitHub 子 issue 跟踪。所有功能以实际验收为准。

## 已确认视觉参考

以下是产品设计效果图。示例标签、数据和图表数值用于表达布局；实现和验收必须读取真实引擎结果。最初黑白 28 屏可见 [Pencil 原稿](../../deepsea-ui-export.pen)、[Dark 主工作台](../../capture-dark.png)、[Light 主工作台](../../capture-light.png)。

- [Logo 配色与小尺寸](design/logo-02-palette.png)
- [环鲨 Logo 与黑白工作台、Windows 应用图标](design/logo-02-application.png)
- [A/B/C/D 抓包布局](design/workbench-layouts.png)
- [协议层级、会话、流跟踪、专家信息](design/analysis-windows.png)
- [Endpoints、I/O、Flow、TCP 图表](design/statistics-graphs.png)
- [捕获设置、VoIP、RTP、Wireless](design/capture-telephony-wireless.png)
- [Preferences、Profiles、Capture Files、Export](design/settings-files-export.png)

![黑白工作台设计基准](design/logo-02-application.png)

![四种窗格布局](design/workbench-layouts.png)
