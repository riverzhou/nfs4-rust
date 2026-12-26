# 当前状态（2026-12-26，可玩 Demo 里程碑 + 平台审计修复）

> 权威渲染验收基准：[docs/gold_standard/](gold_standard/) 的 tick451 / tick640 双帧。
> 旧的参考图 MAE 验收（R374/R529/R560 等数字）已是历史阶段，见 [docs/README.md](README.md) 的“历史文档”。

> **当前里程碑 tag**：`playable-demo-2026-12-26`。交接见
> [HANDOFF_2026-12-26_PLAYABLE_DEMO.md](HANDOFF_2026-12-26_PLAYABLE_DEMO.md)。

## 一页纸

| 项 | 状态 |
|---|---|
| **tick451 倒计时** | **0 diff / exact_equal**：8,294,400 / 8,294,400 像素 RGBA8 完全一致，max Δ 0 |
| **tick640 发车后 2 s** | **1 px known issue**：8,294,399 / 8,294,400 一致，唯一 `(1517,144)` blue 1 LSB；max Δ 1，MAE RGB 4.0187757e-8 |
| 唯一残差归因 | NVIDIA 对 naga FS 模块的 FMix/Pow codegen 差（输入/顶点/NDC/depth/sample 逐位相同；retail glslang FS 注入诊断可 0 diff，但不可提交） |
| 状态输入 | 标准 `gold_state/tick451|640`（14 JSON + 113 FSH（两帧共 226 FSH））；manifest 全量校验；`check_gold_state.py` 通过（清理后 960 / 958 checks；可选的旧源 PNG 存在时 1044 / 1042） |
| 标准工具 | `nfs4-state-render`（渲染+对比）、`nfs4-state-dump`（capture/convert） |
| 当前分支 | `master` 唯一；旧分支 tip 归档在 tag `archive/pre-branch-cleanup-2026-12-26` |
| 全内存 dump 对照代码 | 保留：`nfs4-memory`、`memjournal`、`memory_replay` / `frame_replay` / `journal_extract` / `dump_state` 等 |
| 编译门 | x64 workspace、32 位 driver/host、Linux ARM64 core/tools 均以 `RUSTFLAGS=-D warnings` 0 warnings；WSL 上 aarch64 整个 workspace（除 `nfs4-align`）`--all-targets` 也 0 warnings；driver 64 位 114 / 32 位 128 tests |
| 核心测试（本轮） | engine 318、assets 59 (+1 ignored)、memory 59、staterender 25+8、vfs 5、gfx 24 通过；driver 64-bit 114、32-bit 128，32/64 host 冒烟通过 |
| 原版游戏 Vulkan 驱动 | `nfs4-thrash-driver` → **`vulkan.dll`**（32 位，48 个导出）；`THRASH_DRIVERNAME` 选择，不覆盖 `vulkana.dll`；见 [THRASH_DLL.md](THRASH_DLL.md) |
| 性能 / 缓存 | WGSL 离线 naga→SPIR-V；持久化 `VkPipelineCache` 默认 `cache/pipeline_cache.bin`，`NFS4_PIPELINE_CACHE` 可改/关闭；见 [PIPELINE_CACHE.md](PIPELINE_CACHE.md)（Snapdragon 870 未实机验证） |
| **可玩 Demo 流程（里程碑）** | ✅ **用户 2026-12-26 实机手动确认能进入赛道**；自动走查覆盖 标题卡 → 主菜单 → 比赛类型 → 单场设置 → 选车 → 选赛道 → 读盘 → 8 s 倒计时 → GO → 驾驶 → 成绩 → 再来一局；原版 `SETUP.MNU`/`MAIN.MNU` 标签、车/赛道目录、幻灯片与 `fedata` 规格；tag `playable-demo-2026-12-26`；见 [PLAYABLE_DEMO.md](PLAYABLE_DEMO.md) |
| 平台抽象审计（2026-12-26 晚） | ✅ `b53aefea` 复审修 3 个回归（Windows FSE 新 HWND / `readrect` 回退 / 非 Windows load-slide 清屏）；WSL 全 workspace aarch64 `--all-targets` check 0 warning；最终复审 NO_FINDINGS；见 [PLATFORM_VERIFICATION.md](PLATFORM_VERIFICATION.md) |
| 清理/审计 | 689 本地 branches、235 origin branches、6 worktree 已清理；修复与回归见 [REPO_CLEANUP_2026-12-26.md](REPO_CLEANUP_2026-12-26.md) |

## 2026-12-26 可玩 Demo 里程碑（用户实测）

- **用户实机手动确认**：`nfs4 --demo` 能从标题卡经菜单进入赛道（2026-12-26）。
- 自动帧脚本走查覆盖：标题卡 → 主菜单 → 比赛类型 → 单场设置 → 选车 → 选赛道 → 读盘 → 倒计时 → GO →
  驾驶 → 暂停/成绩页 → `Race Again` / `Change Setup` / `Main Menu` / `Quit`；截图在
  [docs/images/demo](images/demo/)，说明见 [PLAYABLE_DEMO.md](PLAYABLE_DEMO.md)。
- 里程碑 tag：`playable-demo-2026-12-26`（已推 origin + gitlab）。
- 平台审计与 ARM64 交叉检查：见 [PLATFORM_VERIFICATION.md](PLATFORM_VERIFICATION.md) 的「2026-12-26 复核」。
- 新会话交接：[HANDOFF_2026-12-26_PLAYABLE_DEMO.md](HANDOFF_2026-12-26_PLAYABLE_DEMO.md)。

## 里程碑证据

- 对比图：[`gold_compare_tick451.png`](images/gold_compare_tick451.png)、
  [`gold_compare_tick640.png`](images/gold_compare_tick640.png)。
- 逐像素报告：[`gold_standard/verification/tick451.compare.json`](gold_standard/verification/tick451.compare.json)、
  [`tick640.compare.json`](gold_standard/verification/tick640.compare.json)。
- 复现：

```bash
cargo build -p nfs4 -p nfs4-staterender
./target/debug/nfs4-state-render tick451   # exit 0
./target/debug/nfs4-state-render tick640   # exit 4: 1 px known issue
python scripts/check_gold_standard.py
python scripts/check_doc_links.py
```

## 已知问题 / 边界（不掩盖）

1. tick640 的 1 px 是已接受的 known issue（用户 2026-12-26 确认）；不是“双帧 100% 完成”，
   不把它写成 exact_equal。
2. 金标准只覆盖两张 captured-state 4K 帧；通用可玩路径、菜单、音频、平台（Linux/macOS）仍需各自复验。
3. 旧抓帧 oracle 与历史 MAE 数字已经作废；保留的 `memory_replay` 代码用于全内存 dump 对照，
   不代表当前双帧验收。
4. 全量 `cargo test --workspace` 会跑 `nfs4-align` 的 ~1M 行语料，有 OOM 风险；按 crate 运行即可。
5. **可玩 Demo 的边界**：片头 FMV（`NFSTITLE.MAD` 等）未解码，标题卡用原版 TITLE 美术代替；
   Career/Split Screen/Hot Pursuit/Knockout/Tournament/Options/Load/Credits 只提示未包含；
   选车/设置/暂停/成绩页是自绘 Demo 布局，并非零售像素布局；玩法仍是现有引擎的预览级物理/AI；
   其它平台仅编译检查，未实机。
