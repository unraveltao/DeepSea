# DeepSea 构建与验证记录 · 2026-12-26

基线为 Wireshark v5.0.1，提交 `a9589dc5ca5dbe3c524ebb524f58e861b0afe4fc`。采用隔离的 Ubuntu 26.04.1 WSLg、GCC 15.2、Qt 6.10.2、CMake 4.2.3、Ninja 和 ccache。Release 使用 -O1 降低首次编译开销。缺失的可选项包括 iLBC、CUPS、zlib-ng 和部分文档工具，使用经典 Minizip。不同平台需要分别建立基线。

| 范围 | 结果 | 证据和限制 |
|---|---|---|
| Linux 原版 | 通过 | 编译、GUI 启动、WSLg 离线查看、TShark 解析和隔离网络命名空间内的 3 个自发 UDP 回环包。原版重建与留存 GUI 可执行文件 SHA-256 一致，为 `a564804b2534a39b326206d52d2a99af3a477aa09653640b6b9c635fa1ebdaa0`。 |
| 原版 Qt 测试 | 通过 | 5 组共 111 项，含 26 个对话框的打开和关闭、菜单、过滤、选包、右键、字段及字节关联。未逐项验证每个对话框内部功能。 |
| 原版功能点 | 部分完成 | 空闲时 563 个动作，载入样例后 553 个。3,250 个协议，3,039 个解析器，295,217 个注册字段，30 条插件记录。数字随环境变化。 |
| 原版 pytest | 通过并有跳过 | 主题 2,617 通过、155 跳过。显示过滤与文件格式 555 通过、2 跳过。 |
| 早期仅主题版本 | 通过并有跳过 | 主题首次 4 项失败，修正后 2,831 通过、173 跳过。过滤和文件格式 555 通过、2 跳过。此结果不覆盖后续工作台改动。 |
| 原版扩展 pytest | 未通过 | 459 通过、38 失败。全局 WIRESHARK_CONFIG_DIR 干扰测试 profile。撤销变量后抽查 8 项通过，完整重跑仍待执行。 |
| 原版核心探针 | 未通过 | 37 项中 35 项有效。`encapsulations` 的 editcap -T 输出预期和 `pcap-bytes` 的文件往返逐字节比较仍须排查，保留两项失败。 |
| 当前 UI | 暂停 | Linux 增量构建本轮止于 115/764，部分源码随后有更新。需以分支为准重新同步并构建，未验证最终菜单、UI、性能或功能等价。 |
| Windows | 暂停 | VS 2019、Windows SDK 10.0.19041、Qt 6.7.3、CMake 3.31.10、Ninja。原版已配置，编译日志止于 751/2761。尚未运行 GUI 或验证 Npcap。 |

[原版自动检查摘要](baseline/upstream-checks.json)只包含可公开的状态和统计。原始日志、原件、二进制和实机截图保存在本地。

## 在具备依赖的 Linux 环境复现

在仓库根目录运行。设置 BASE_SRC 指向另一份未修改的 v5.0.1 源码，OUT 指向仓库外的独立空目录。先按上游文档核对依赖和磁盘余量。不得直接以 root 启动 GUI。以下是接手后复现步骤。

```bash
set -eu
: "${BASE_SRC:?set original source path}" "${OUT:?set absolute output path}"
test "$(git -C "$BASE_SRC" rev-parse HEAD)" = a9589dc5ca5dbe3c524ebb524f58e861b0afe4fc
unset WIRESHARK_CONFIG_DIR
export QT_QPA_PLATFORM=offscreen WIRESHARK_RUN_FROM_BUILD_DIRECTORY=1 LC_ALL=C.UTF-8
for name in upstream candidate; do
    src="$BASE_SRC"
    if [ "$name" = candidate ]; then src="$PWD"; fi
    cmake -S "$src" -B "$OUT/$name" -G Ninja -DCMAKE_BUILD_TYPE=Release \
        -DCMAKE_C_FLAGS_RELEASE="-O1 -DNDEBUG" -DCMAKE_CXX_FLAGS_RELEASE="-O1 -DNDEBUG" -DENABLE_CCACHE=ON
    cmake --build "$OUT/$name" --parallel 1
done
cmake -S tools/deepsea-qt -B "$OUT/probe" -G Ninja
cmake --build "$OUT/probe" --parallel 1
python3 tools/deepsea-check-ui.py --plugin "$OUT/probe" --captures "$BASE_SRC/test/captures" \
    --bin "$OUT/upstream/run" --output "$OUT/qt-base"
for pair in deepsea-light deepsea-dark wireshark-light; do
    python3 tools/deepsea-check-ui.py --plugin "$OUT/probe" --captures "$BASE_SRC/test/captures" \
        --bin "$OUT/candidate/run" --output "$OUT/qt-$pair" --reference "$OUT/qt-base" \
        --theme "${pair%-*}" --mode "${pair#*-}" --dialog-images
done
```

在对应源码目录分别运行下列测试，BIN 指向各自绝对路径下的 run 目录。不要为 pytest 全局设置 WIRESHARK_CONFIG_DIR。对比输出应区分失败、平台条件跳过和未运行。

```bash
unset WIRESHARK_CONFIG_DIR
python3 -m pytest -n 0 -q --program-path="$BIN" test/suite_theme.py test/suite_dfilter test/suite_fileformats.py
python3 -m pytest -n 0 -q --program-path="$BIN" test/suite_coloring_rules.py test/suite_profile_inherit.py \
    test/suite_follow{,_dccp,_multistream}.py test/suite_outputformats.py test/suite_io.py test/suite_mergecap.py \
    test/suite_text2pcap.py test/suite_dissection.py test/suite_wslua.py
```

核心探针从开发分支运行 `python3 tools/deepsea-check-core.py --bin "$OUT/upstream/run" --captures "$BASE_SRC/test/captures" --output "$OUT/core-base"`。先解释两处原版失败，再用候选 run 目录、另一空输出目录及 `--reference "$OUT/core-base"` 对照。不要用早期输出覆盖本轮证据。
