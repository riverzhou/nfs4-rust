# 金标准（最高准则）：tick451 / tick640 双帧 — 原版 Vulkan 4K 同帧数据

> **用户 2026-12-26 指定**：这两套（帧 A 倒计时 tick451、帧 B 发车后 2s tick640）是本阶段
> **唯一金标准**。任何像素/渲染对齐验收都必须以它们为准；之前抓的内存/vulkan 数据
> （R505/R723/R722/R724… 的 same_run、oracle PNG、state）只作参考，已作废（将删）。
> 本页是最高准则；[AGENTS.md](../AGENTS.md) 顶部有指针。

## 0. 入库副本（R732 起 canonical）

金标准双帧已统一命名并以**普通 git blob** 入库（非 LFS；本仓库无 `.gitattributes`，
`.gitignore` 只挡 `/build`，不挡 `docs/gold_standard/`）：

| 帧 | 入库文件（canonical） | 大小 | 来源（R725，本地 `build/recon/round725/`，与入库文件同 sha256） |
|---|---|---|---|
| A 倒计时 tick451 | [gold_standard/tick451_countdown.png](gold_standard/tick451_countdown.png) | 6,277,880 B | `r725_tick451_4k.png` ← `run451/analysis/r725_t451_present_ResourceId_4910.png`（Present ev 1277） |
| B 发车后 2 s tick640 | [gold_standard/tick640_gostart+2s.png](gold_standard/tick640_gostart+2s.png) | 6,358,970 B | `r725_tick640_4k.png` ← `run640/analysis/r725_t640_present_ResourceId_4909.png`（Present ev 1262） |

- 机器可读索引：[gold_standard/manifest.json](gold_standard/manifest.json)（tick / sha256 / 来源 /
  抓取条件 / capture 判据 / 本地证据 sha）；目录说明见
  [gold_standard/README.md](gold_standard/README.md)。
- 校验：`python scripts/check_gold_standard.py`（大小 + sha256 + PNG chunk CRC/IHDR）与
  `python scripts/check_doc_links.py`。
- **RDC 已入库**：`same_run.rdc` 内嵌原版 GPU 资源（纹理 / 顶点缓冲），按 AGENTS.md §3.1 已提交游戏数据；
  manifest 的 `rdc.items` 只记本地路径、大小、sha256、Present ev、actions（A：3,864,101 B
  `ae7d47f8…`；B：3,605,828 B `a21a268c…`）。
- overlay / grid / VB / state / summary / 报告仍只在本地 `build/recon/round725/`（manifest
  `related_local_evidence` 记了 sha256），不随本目录入库。

## 1. 两帧一览

| 项 | **帧 A：倒计时（tick451）** | **帧 B：发车后 2 秒（tick640）** |
|---|---|---|
| 金标准 4K PNG（3840×2160，入库） | [gold_standard/tick451_countdown.png](gold_standard/tick451_countdown.png) | [gold_standard/tick640_gostart+2s.png](gold_standard/tick640_gostart+2s.png) |
| PNG sha256 | `039475fe6a9e3e669ad8d38c715e02d31957b5ae574c2931296767820f17d38f` | `1c20f778ea1524dc0848047719b0c94545835f23d4e096105b028fe106643e76` |
| tick（`0x853B5C`） | **451** | **640** |
| start_tick（`0x853B64`） | 512 | 512 |
| started（`0x853B58`） | 0 | 1（race.time = 2.00 s） |
| countdown | (512−451)/64 = **0.953125 s** | — |
| scroll_v bits | `0x3f2d2f48` | `0x3f75c2de` |
| scroll_u bits | `0x340d6ed5` | `0x3448b3fd` |
| camera kind（`camera_raw_190[0]`） | **3 = Heli Cam（第三人称）** | **3** |
| camera→racer0 | 5.38 m | 5.39 m |
| cloud draw ev27 | **306 index（51 格）**（vertexOffset 93, stride 40, pipeline 208, VB ResourceId::106） | **312 index（52 格）** |
| exact-lattice（对 state scroll_v） | **241 / 306**（颜色 241/241，46 cells；draw 内 min(v) == scroll） | **250 / 312**（颜色 250/250，47 cells） |
| draw 内 min(v) bits | `0x3f2d2f48`（== scroll） | `0x3f75c2dc`（比 scroll 低 2 ULP；非 lattice 的 3 条） |
| RDC | `build/recon/round725/run451/capture/same_run.rdc` 3,864,101 B sha `ae7d47f89502edf658204fc13c72a44ace383ba62820b372680c4d451ed62f87` | `…/run640/capture/same_run.rdc` 3,605,828 B sha `a21a268c1a86f262a815eb0593fa522371aab6231ff90ca687e34d11d2429a74` |
| RDC full VB（1,223,160 B） | `build/recon/round725/run451/analysis/r725_t451_rdc_vb_full.bin` sha `23a067b7293a2f2f88ecfdef034c4caace18603d48fe9d02fb6d65e06eb1fa76` == `wf_002_primary.bin` 逐字节 | `…/run640/analysis/r725_t640_rdc_vb_full.bin` sha `fb0f07e9067c401d1aa286fd3326f957f2ded1ac591bb490996a776a84187896` == `wf_002_primary.bin` 逐字节 |
| state（WinDbg `.writemem`） | `build/recon/round725/run451/windbg/win/bpt451_*` | `build/recon/round725/run640/windbg/win/bpt640_*` |
| overlay | `build/recon/round725/r725_overlay_tick451.json` sha `bfa138d6080047da4559543c3141c76bd05545f9198fcfb4eddfa5e7592bf551` | `build/recon/round725/r725_overlay_tick640.json` sha `bb4b84892b8e5ad5a8e51b26bd1485474e54a841276a70ca85ed179f0b48b022` |
| grid（4056 B） | `build/recon/round725/r725_grid_tick451.bin` sha `225c7e2520cafe372e03addf177a3852c157e39c04204f8dd6889ff405465411` | `build/recon/round725/r725_grid_tick640.bin` sha `0aba5f1ee57fbd97ddbfa5e0be53c51ffff11a1d54de70eeca0ba9e0a47c6995` |
| summary JSON | `build/recon/round725/r725_same_frame_summary.json` | 同左 |
| 报告 | `build/recon/round725/s4_windbgcap725_REPORT.md`（+ `s4_enginethird725_REPORT.md`） | |

抓取条件（两帧同）：**60 fps**（copy 的 `drivers/vulkan/vulkan.ini [Misc] UncappedFPS 1→0`，
FPSLimit=0、AntiAliasing=8 不动；`nfs4.ini NoMovies=1`；retail `vulkana.dll`）、
**第三人称**（`E:\NFS4\SAVEDATA\config.dat` sha `cd6b999f…`，camera1=5 → kind3）、
同一份 E:\NFS4（源树 sha `0c2b590e…`）。

**硬判据（已全过）**：RDC full VB == flush primary 逐字节；
exact-lattice/颜色命中（A 241/306，B 250/312）；camera kind=3；
state 是 `0x51BD7A` 断点（`incl dword ptr [0x853B5C]` 之后，条件 `dwo(0x853B5C)==0n451 / 0n640`）
冻结后 `.writemem` 的同一帧。

> 注意：帧 A 的云 draw 是 **306 index = 51 格**（比帧 B 312/52 格少 1 格）——
> 第三人称机位视锥不同导致的 culling 差异（推断；原版这一帧真实只画 51 格）。
> 所以 A 的 exact-lattice 是 241/306 而不是 250/312；按 312 窗口数仍是 241（306..311 是残留 0）。
> B 是 250/312（逐字等于历史硬判据）。grid 共 169 格，视锥内画 51 / 52 格。

## 2. 使用方式（用当前引擎复现这两帧 4K）

1) 构建：`CARGO_BUILD_JOBS=2 cargo build -p nfs4` → `target/debug/nfs4.exe`。
2) 以 `build/recon/round717/r717_final_cloud_env.json` 为 env 基底（沿用之前 4K 运行的
   canonical env），去掉 `NFS4_CAPTURED_CLOUD_TICK451` / `NFS4_CAPTURED_PRIMARY_K` 等旧键，然后设：

   | env | 帧 A | 帧 B |
   |---|---|---|
   | `NFS4_CAPTURED_STATE_OVERLAY` | `build/recon/round725/r725_overlay_tick451.json` | `build/recon/round725/r725_overlay_tick640.json` |
   | `NFS4_CAPTURED_CLOUD_GRID_FILE` | `build/recon/round725/r725_grid_tick451.bin` | `build/recon/round725/r725_grid_tick640.bin` |
   | `NFS4_CAPTURED_CLOUD_V_BITS` | `3f2d2f48` | `3f75c2de` |
   | `NFS4_MSAA` | `8`（默认） | `8` |

   （可选 `NFS4_ACTUAL_DRAW_TRACE` + `NFS4_ACTUAL_DRAW_TRACE_FRAME=1` 记录 trace。）
3) 运行：

   ```
   target/debug/nfs4.exe --config configs/state_bridge_grid.yaml \
       --width 3840 --height 2160 --frames 2 \
       --screenshot <out.png> --state-json <state.json>
   ```
4) 对比（report-only，不设阈值）：
   `python tools/memory_recon/stage4_present_compare.py <engine.png> docs/gold_standard/tick451_countdown.png --json <report.json> --diagnostic-only`
   （帧 B 换成 `docs/gold_standard/tick640_gostart+2s.png`）。逐像素 all/non-cloud/max/MAE 报告；
   **验收口径 = 逐像素 100% 一致（0 diff）**，MAE 只作报告。
5) 关键点：
   - overlay 的 `tick451_camera.kind = 3` → engine（≥ `ec3ec23a`）会读 `tick451_camera`
     （pos/right/up/forward/kind；fov_y_deg 可选）并因 kind∈3..6 在 countdown 时**显示本车**
     （`camera_kind_hides_own_car`：None/0/1/2 → hide；3..6 → show）。
   - 帧 A 的云 draw 应恰好是 51 格（306 index）；若 engine 画了 52 格 → 1 格 diff。
   - 旧 YAML/canonical overlay 的 `tick451_camera` 与 `state_bridge_grid.yaml` 的
     `countdown_camera` 逐值相同（36 个 overlay 中 35 个），新读 overlay camera 对 old canonical 恒等。

## 3. 已作废（旧数据，勿用）

用户 2026-12-26：「之前的抓内存/vulkan 的数据可以删掉了避免干扰混乱」。

- `build/recon/agent_round505/same_tick_hud_v4/`（same_run.rdc / same_run_4k.png / primary_seq403_tick451.bin / v6d meta）
- `build/recon/round666/s4_locator/run8/`（run8 same_run.rdc / primary_seq3720_tick451 / primary_seq3722_tick453 / cloud_snapshots）
- `build/recon/round722/`（run8 4K oracle 提取）、`round723/`（AA=0 oracle）、`round724/`（windbg attempt 1105）、
  以及 round67x–69x 的旧 oracle/state 快照
- 旧的 `r717_final_cloud_env.json` 只作 env 基底（仍可用）；旧数字/旧基准（TICK451_PRESENT_BASELINE 的 R719/R720 行）为历史，**不是验收口径**。

## 4. 历史文档

`docs/TICK451_PRESENT_BASELINE.md`（R719/R720，第一人称 tick451）是旧 present (B) 基准，保留作历史，
已被本页取代。数据级 gate（stage4_v4_gate）仍保留，但与 present 对比是先后报告关系，互不替代。


## 5. R737：64-bit vs 32-bit 专项（2026-12-26，engine i686 对照）

问题：B(tick640) 的 24 px 是否来自「我们的 Rust 引擎全程 x86_64，原版是 32 位」？
所有变量相同（同 worktree f09800cd / 同 gold_state / 同 canonical env / 3840×2160, frames 2, MSAA 8），
只把 `cargo build` 的 target 换成 `i686-pc-windows-msvc`（该 rustup target 已安装）。

| 引擎 | tick451 | tick640 |
|---|---:|---:|
| x86_64（同一 worktree） | **0**（PNG sha `95ff128f…`） | **24** / max 12 / MAE 7.5553e-6（PNG sha `281bebc3…`） |
| i686（`host-gamma-state` 默认开） | **0**（同 sha，PNG 逐字节相同） | **24** / max 12 / MAE 同（同 sha，PNG 逐字节相同） |
| i686 朴素（无 `host-gamma-state`） | 8,155,318 px（98.32%）不同，max 5，MAE 1.2548 | 8,235,165 px（99.29%）不同，max 10，MAE 1.2797 |

- `rustc --print cfg --target i686-pc-windows-msvc` → fxsr/sse/sse2（SSE2 浮点，f32/f64 精度与 x64 相同）。
  因此该 32 位构建测的是「指针宽度 / 32 位目标」，**不是** x87 80-bit 舍入。
- 朴素 i686 整体偏亮（全图 +1..2 LSB）不是精度差：`crates/nfs4-gfx/src/thrash.rs` 的
  `#[cfg(all(windows, target_arch = "x86"))]` 分支跳过 THRASH GAMMA state 46（32 位 retail 驱动 DLL
  的路径；独立 32 位 engine 也会走到）。R737 给 nfs4-gfx 加了默认开的 `host-gamma-state` feature：
  nfs4 的 32 位 host 与 64 位走同一 gamma 路径；`nfs4-thrash-driver`（default-features=false）保持
  retail x86 行为。打开后 i686 与 x86_64 的 A/B PNG **逐字节相同**。
- 附带 x87 精度对照（默认关闭，env 开）：`NFS4_R737_X87_BASIS=1` 把 R731 look-at basis 的 f64 近似换成
  真 x87 80-bit（fsqrt / fdivrp / fsin / fcos / 80-bit 乘加）；`NFS4_R737_X87_VIEW=1` 再把
  RetailView 的 translation dot、camera_space 4 项点积、1/z、投影尾部换成 x87 80-bit。
  结果：两帧 basis 的 9 个 f32 位型与 f64 完全相同（单测
  `camera::r737_x87_probe::r737_x87_basis_bits_equal_f64_for_gold_frames`），A/B PNG 仍逐字节相同，
  B 仍 24 px —— **14 px AA 边缘没有消掉**。
- 结论：**不是 64/32 位宽问题，也不是 basis 的 f64↔x87 舍入**（至少 80-bit x87 数学在 f32 存储点上
  给出逐位相同的结果）。B=24（10 px draw 序 + 14 px AA coverage）不变，本轮未结案。
  复现命令与二进制 sha 见 `build/recon/round737/s4_bits737_REPORT.md`（本地、gitignored）。
