# DeepSea · UI 改造实施计划

已确认目标：以 Wireshark v5.0.1 为核心，按黑白主题、深蓝品牌色、红绿语义色的 Pencil 设计逐步改造桌面 UI，保留原有功能、操作习惯、配置、插件、数据格式、权限和工具链行为。

- 上游 GitHub 镜像 https://github.com/wireshark/wireshark
- 公共 Fork https://github.com/unraveltao/DeepSea
- 锁定基线 `v5.0.1`, `a9589dc5ca5dbe3c524ebb524f58e861b0afe4fc`
- 设计基准 [Pencil](../doc/deepsea/deepsea-ui-export.pen)，[黑色](../doc/deepsea/capture-dark.png)，[白色](../doc/deepsea/capture-light.png)
- 首次基线：隔离 Ubuntu 26.04 WSLg，随后 Windows 原生编译和 Npcap 验证。WSL 环境不能代替 Windows 捕获验收。

## 实施边界

1. 原版先构建、打开离线样本并验证 UI，再在独立分支逐步改造。上游标签保持可复现；任何变动先通过相同测试样本的对照。
2. 使用 v5.0.1 已有 ThemeManager、主题 JSONC 和 ThemedIcon，优先扩充主题与样式资源；保留所有 QAction、连接、菜单、快捷键、翻译、平台条件与用户设置。
3. 布局调整复用现有 PacketList、ProtoTree、ByteView、PacketDiagram、splitter、状态栏和工具栏；新增导航必须引用原 QAction。不得以新控件绕开旧处理流程。
4. UI 外观采用主题集中配置；协议着色规则独立保留。密度、导航隐藏、窗格移动、缩放、键盘、焦点和原有选项可用。
5. 迁移按功能页面和增量验收推进。上游 GPL 与署名保留；Windows 包、进程、偏好目录、文件关联及更新地址在品牌阶段明确迁移方案后再改。

## 功能保全

[设计覆盖与差距](../doc/deepsea/design-coverage.md)；[源码级静态清单](../doc/deepsea/baseline/README.md)；[动作](../doc/deepsea/baseline/actions.csv)；[窗体](../doc/deepsea/baseline/forms.csv)；[动作引用](../doc/deepsea/baseline/action-references.csv)；[动态候选位置](../doc/deepsea/baseline/dynamic-sites.csv)。

所有静态项和运行时可见项在改造版本必须有相同功能入口（或用户明确批准的新路径）。运行时枚举按平台、profile、插件、启用状态和 capture 状态生成；人工确认动态注册、右键菜单及协议专用统计。仅有静态清单不足以证明功能等价。

## 验收分支

- 上游 v5.0.1 标签：原始运行与测试基线。
- deepsea/ui-v0.1 用于开发交接，当前状态见 [HANDOFF](../HANDOFF.md) 与 [验证记录](../doc/deepsea/build-baseline.md)。
- 原版与发行候选使用等价编译配置、测试数据、功能集合比较。
- 不使用用户个人网络数据；离线采用上游 fixtures、实时只用本机受控流量。

## 任务清单

见 [todo.md](todo.md)。
