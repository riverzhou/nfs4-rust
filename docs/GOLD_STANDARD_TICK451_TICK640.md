# 金标准（最高准则）：tick451 / tick640 双帧 — 原版 Vulkan 4K 同帧数据

> **用户 2026-12-26 指定**：这两套（帧 A 倒计时 tick451、帧 B 发车后 2s tick640）是本阶段
> **唯一金标准**。任何像素/渲染对齐验收都必须以它们为准；之前抓的内存/vulkan 数据
> （R505/R723/R722/R724… 的 same_run、oracle PNG、state）只作参考，已作废（将删）。
> 本页是最高准则；[AGENTS.md](../AGENTS.md) 顶部有指针。

> **已知问题确认（2026-12-26）**：tick640 的 `(1517,144)` 1 px（blue 1 LSB）是已确认的 known issue；
> 当前验收记录保持 A 0 diff / B 1 px，不写成“双帧 100% 完成”。最新对比图与逐像素报告见
> [images/gold_compare_tick640.png](images/gold_compare_tick640.png)、
> [images/gold_compare_tick451.png](images/gold_compare_tick451.png)、
> [gold_standard/verification/](gold_standard/verification/)；README 根页已嵌入最新发车对比图。

> **当前终态（Round 744，2026-12-26）**：**tick451 = 0 diff（exact_equal）**；
> **tick640 = 1 px**（8,294,399 / 8,294,400 像素一致；max=1，MAE 4.0187757201646094e-08，gt16=0）：
> 唯一残差 `(1517,144)` 是 R741 已归因的 NVIDIA 对 naga FS 模块 FMix/Pow 的 SASS codegen 差
> （retail glslang FS SPIR-V 注入诊断 → both 0 exact，不可提交）。R743 的 13 个 AA-edge px 已由 R744
> 的纯 Rust f64 中间量修掉（`p.y−cam.y` 不先落 f32；x87 FPCW=0x027F 是 53-bit，与硬件 f64 等价；
> 无 asm、无软浮点）。过程与证据见 §6。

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
- **RDC 已入库（用户 2026-12-26 授权）**：`same_run.rdc` 内嵌原版 GPU 资源（纹理 / 顶点缓冲）；
  manifest 的 `rdc.items` 记路径、大小、sha256、Present ev、actions（A：3,864,101 B
  `ae7d47f8…`；B：3,605,828 B `a21a268c…`）。
- **R725 全套已入库**：`build/recon/round725/` 的 overlay / grid / VB full / raw cdb dumps / summary /
  报告 / 4K PNG 以及 `gold_state/` 全量（JSON + 226 FSH）现已 tracked（用户 2026-12-26 授权；
  manifest 的 `rdc.items` / `related_local_evidence` 仍记路径、大小与 sha256）。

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

> **tracked 依赖（2026-12-26）**：`gold_state/shared/pairfinal_journal_textures/` 保存金标准
> countdown/HUD 所需 220 张 journal HUD 阴影 PNG（1.6 MB，用户授权测试证据）。引擎优先从
> `NFS4_GOLD_STATE_DIR/../shared/...` 读取；**新克隆无需 `pairfinal.full.bin` 或
> `build/recon/extracted/` 即可复现**。清理旧 `build/recon` 时不要删除这组 tracked 数据。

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

> 本节是 R737 时点的历史记录（当时 B=24）；R738–R740 之后已到 B=1 px，见 §6。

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
- 附带 x87 精度对照（默认关闭，env 开；**R743 已全部删除**）：R737 曾用 `NFS4_R737_X87_BASIS=1`
  把 R731 look-at basis 的 f64 近似换成真 x87 80-bit（fsqrt / fdivrp / fsin / fcos / 80-bit 乘加），
  用 `NFS4_R737_X87_VIEW=1` 再把 RetailView 的 translation dot、camera_space 4 项点积、1/z、投影尾部
  换成 x87 80-bit。结果：两帧 basis 的 9 个 f32 位型与 f64 完全相同，A/B PNG 仍逐字节相同，B 仍 24 px
  —— 当时 14 px AA 边缘没有消掉。按用户「内嵌 asm 不进正式路径」的硬要求，R743 删除了这两个 env
  开关、全部 x87 内嵌汇编 helper 与 `camera::r737_x87_probe` 单测；正式路径只保留 f64 写法。
- 结论：**不是 64/32 位宽问题，也不是 basis 的 f64↔x87 舍入**（至少 80-bit x87 数学在 f32 存储点上
  给出逐位相同的结果）。B=24（10 px draw 序 + 14 px AA coverage）不变，本轮未结案。
  复现命令与二进制 sha 见 `build/recon/round737/s4_bits737_REPORT.md`（本地、gitignored）。

## 6. 当前状态（Round 744，g744-s4-fprec，2026-12-26）：**A = 0 diff，B = 1 px / max 1**

> 本节是当前状态的权威摘要；上面 §5 是 R737 时点的历史记录（当时 B=24）。
> R744 口径 = 正式路径纯 Rust、只用硬件 f64（f32 只用于 retail 也存 f32 的字段 / 最终 store）的结果。
> R743 的 13 px 不是「x87 80-bit 不能用 f64 表达」，而是 `cloud_project` 把 `p.y−cam.y` 先存成 f32；
> 改为 f64 中间量后，x/y/rhw 与 retail 逐位一致，B 14→1（R743 的 x87 asm 已删，本轮未重新引入）。

### 6.1 当前数字（4K / MSAA 8 / `--frames 2`，标准 `gold_state`）

| 项 | A：tick451 | B：tick640 |
|---|---:|---:|
| changed_pixels | **0** | **1**（`(1517,144)` = R741 NV FS codegen 残差） |
| exact_equal | **true** | false |
| max_channel_diff | 0 | **1** |
| MAE RGB | 0 | **4.0187757201646094e-08** |
| 逐像素一致 | 8,294,400 / 8,294,400 | **8,294,399 / 8,294,400** |
| 残差组成 | — | 1 px `(1517,144)` = R741 的 NV FS codegen（ours `(63,64,44)` vs gold `(63,64,45)`，仅 blue −1 LSB） |
| engine PNG sha256 | `95ff128fcf405c42…` | `437c87eded8f0457…` |

- 验收口径仍是 §2 的「逐像素 100% 一致（0 diff）」：**A 已 exact_equal；B 不是 0 diff** →
  **双金标准 100% 尚未达成**，差额只剩 1 px（已知 NV FS codegen 残差）；R744 之前那 13 px 的 f64 中间量差已闭环。
- B 的 `(1517,144)` 8 个 sample：ours `(63,63,45)×7 + s6 (65,75,40)`，gold `(63,63,46)×7 + s6 (65,75,40)`；
  resolve 后 ours 44.375→44，gold 45.25→45（最终 RGBA8 平均后恰是 1 LSB blue）。
- R744 当前残差全表只有 `(1517,144)` 1 px（max channel diff 1，`pixels_gt_1=0`，`diff_bbox=[1517,144,1517,144]`）。
  这同时证实 R743 的另外 13 px（`(1299,637)`、`(1310,638)`、`(1208,640)`、`(1191,646)`、`(1467,646)`、
  `(1225,649)`、`(1142,650)`、`(1105,653)`、`(1150,659)`、`(1514,662)`、`(1515,662)`、`(1302,665)`、
  `(1224,668)`）已由 f64 中间量修复。A 的 PNG sha 与 R743 完全相同（`95ff128f…`，逐字节不变）。
- 数据落盘：`build/recon/round744/r744_{A_tick451,B_tick640}.compare.json`（engine PNG sha 见上表；
  `--nfs4-bin build/recon/round744/nfs4_r744_fprec.exe`）。R743 的 B=14 px 数据在
  `build/recon/round743/r743_*.compare.json`，只作历史。

### 6.2 过程（R733 → R743）

| 轮 | landed commit | 做了什么 | A tick451 | B tick640 |
|---|---|---|---:|---:|
| R733 | `c4533651` | slot-11 阴影层组成：tick451 = 1 strip + 6 quads；tick640 replay 跳过 slot-11 | 168 → **1** | 1,801 → **1,227** |
| R734 | `573c9307` | cutout / prop record 按 view-z 排序（批内 + 全局记录） | 1 → **0** | 1,227 → **24** |
| R735 | `f09800cd` | LMP1 object billboard 顶点序对齐 retail record order（probe：oracle sample 级深度） | 0 | 24（不变） |
| R736 | `cdfdd0c2` + `2cb25e89` | 引擎直接读 `gold_state` geometry JSON + FSH；MSAA per-sample depth/colour probe（env-gated）→ 证明是 draw 顺序，不是 depth 插值 | 0 | 24（不变） |
| R737 | `8cdb7039` + `9a81c83f` | i686/x87 专项（i686 PNG 与 x64 逐字节同，仍 24）；`sub_523520` 4000 深度桶 + FIFO 插入序（fistp round；a2 = 0/10/6/0） | 0 | 24 → **18** |
| R738 | `246f369e` | `sub_4CA9F0` sky cloud up-dot 用 x87 80-bit（`p.y−cam.y` 不落 f32） | 0 | 单独 24 → 11；叠 R737 后 18 → **5**（13 px） |
| R739 | `2d57464c` | 同桶 tie 序改 block-table-first（oracle ev948/ev950 数据验证） | 0 | 5（不变，PNG sha 相同） |
| R740 | `16012af0` | 去掉道路标线 ZR 批次的 state-24 NDC 深度偏置 12/32768（oracle ev600 `depthBiasRaw=0`） | 0 | 5 → **1** |
| R741 | **0 commit** | 最后 1 px 归因 = FS 模块 codegen（见 §6.3） | 0 | **1** |
| R743 | `d29fea4c` | 删除 R737 x87 basis/view env 探针（`NFS4_R737_X87_BASIS` / `NFS4_R737_X87_VIEW`）与 R738 sky `cloud_dot_up_x87` inline asm；sky up-dot 换回纯 Rust `cloud_dot_up_f64`（f64 fallback） | 0 | **14**（1 → 14；+13 为 `d[1]` 仍先 f32 存） |
| R744 | `cd5fff42` | `cloud_project` v13/v14/v15 的 `d` 全用 f64（`p.y−cam.y` 不先落 f32）；look-at / strip 归一化按 `sub_547600`/`sub_547090` 的 y,x,z 次序与 1/len 乘法；sector viewport h/v 用 `sub_453F10` f64 tan | 0 | 14 → **1**（13 px AA-edge 全部消失） |

- 中间数字均可从 `build/recon/round733/r733_final_*.compare.json` … `round741/r741_base_*.compare.json`
  以及 `round743/r743_{A_tick451,B_tick640}.compare.json` 复核（gitignored）。R735/R736 是探针/建模轮，
  像素不变；R739 只改 tie 序（oracle 数据对齐，像素不变）。
- R737 的 x87 basis/view 探测（默认关闭）两帧 PNG 与 base 逐字节相同；i686 默认 feature
  `host-gamma-state` 下与 x86_64 逐字节相同（当时 A=0，B=24）。R738–R740 之后未重测 i686。
  R743 已把这两个 x87 探针整体删除（正式路径只留 f64）。
- **R743 纯粹性**：x64 正式路径（`nfs4-engine` / `nfs4` / `nfs4-staterender`）grep 无任何 `asm!` /
  `global_asm!` / `naked_asm!` / x87 内嵌汇编；`NFS4_R737_X87_BASIS`、`NFS4_R737_X87_VIEW`、
  `cloud_dot_up_x87`、`retail_look_at_view_basis_x87`、`x87_view_enabled` 全删。`crates/nfs4-thrash-driver/` 的 32-bit retail 钩子 asm 也已清（R743 s4-driver743，commit 0b5457bd → `688370ff`）：54 行 asm → 等价纯 Rust stub（x86code/entry_stubs），i686 check 通过、测试 129 passed → **全仓库 `asm!` grep = 0**。

### 6.3 残差归因：旧 1 px（R741 NV FS codegen）与 R743 的 13 px（x87 精度，known acceptable）

- 输入逐位相同：uv_rhw / uv / texColor `_210` / rgb0 `_330` / visibility `_391` 全等；差异只在
  **FMix** 与 **Pow** 的 f32 舍入：
  - blue after FMix：ours GPU `0x3e3c3920`（== `fc + a*(rgb−fc)`）vs oracle DebugPixel
    `0x3e3c3922`（== `fc*(1−a) + rgb*a`），−2 ULP；
  - blue after Pow：ours `0x3e36bffc` vs oracle 软 `0x3e36bffe`，−2 ULP。
- NVIDIA 的 f32→UNORM8 翻点实测是 **`0x3e36c000` = 11696/65536**（不是 45.5/255 的
  `0x3e36b6b7`）；ours out.b 在翻点下 4 ULP，所以只出 45；oracle GPU sample=46 ⇒ ≥ 翻点。
- **诊断级模块对照**：把 retail glslang 的 FS SPIR-V（`build/recon/round717/retail_frag_split.spv`）
  注入同一 VS / varying / 描述符 / blend / depth → **A 0 diff、B 0 diff（both exact_equal）**。
  这证明剩余差异**只在 FS 模块 codegen**。retail SPIR-V 是游戏数据派生 → **不可提交**。
- naga-only 的 WGSL 变体无效：V1 显式 mix 算术（两 tick 44 px，更差）；V2 exp2/log2 gamma；
  V3 去 tint 乘；V4 去 max —— 后三个都与 base 逐字节同（B 仍 1 px）。R720 在旧 tick451 上的
  7 个 naga-only 变体也都无效。
- 结论：**NVIDIA 对 naga FS 模块与 glslang retail FS 模块的 FMix/Pow SASS 降级不同**；
  当前源码级（WGSL）无解，属已知 **NV driver codegen 残差 / UNKNOWN**（不是几何、深度、coverage、
  采样、绘制顺序或 f32 输入差）。是否 acceptable 由 lead 决定；若必须 0 diff，只剩 SASS 级
  （`VK_KHR_pipeline_binary` 对比 / SPIR-V 等价改写，未尝试）或零售 FS 模块（不可提交，仅诊断）。

- **R744 修掉 R743 的 13 px（不是「x87 80-bit 不能用 f64 表达」）**：R738 的 up-dot 之所以有效，是因为它让
  `p.y - cam.y` 留在 x87 栈上、不先落 f32，而不是需要 64-bit 尾数——Round414 已用 Unicorn 证实 retail 的
  FPCW=0x027F 是 **53-bit precision control**，与硬件 f64 相同。R743 的 `cloud_dot_up_f64` 只把最后 dot
  用 f64，`d[1] = p[1]-cam[1]` 仍先 f32 存 → 12 个 tick640 云格顶点 y 高 1 ULP。R744 让 v13/v14/v15 三个
  dot 的 `dx/dy/dz` 全在 f64 里（v14 按 asm 的 y,x,z 次序），f64→f32 仅最后 `fstp` 一次；
  `sky::tests::round744_f64_up_dot_matches_the_x87_oracle` 的五个 bit pattern 现在直接等于 R738 x87 oracle。
  另按 retail helper 的原始次序/写法校正 look-at 归一化（`sub_547600` y²+x²+z²、`sub_547090` 1/len 乘）、
  strip normalise 的求和次序、sector culling viewport 的 `sub_453F10` f64 tan（都只是 f64 中间量；无 asm、
  无软浮点，性能不降）。修后 A 仍 0、B 14→1，唯一 1 px 即 R741 的 NV FS codegen 残差。
  详见 `build/recon/round744/s4_fprec744_REPORT.md`。

### 6.4 证据 / 复现（全部本地、gitignored）

| 轮 | 报告 |
|---|---|
| R733 | `build/recon/round733/s4_gold733_REPORT.md` |
| R734 | `build/recon/round734/s4_gold734_REPORT.md` |
| R735 | `build/recon/round735/s4_gold735_REPORT.md` |
| R736 | `build/recon/round736/s4_gold736_REPORT.md`、`s4_decouple736_REPORT.md`、`s4_usability736_REPORT.md` |
| R737 | `build/recon/round737/s4_order737_REPORT.md`、`s4_bits737_REPORT.md` |
| R738 | `build/recon/round738/s4_edge738_REPORT.md`、`s4_resort738_REPORT.md` |
| R739 | `build/recon/round739/s4_sortfix739_REPORT.md` |
| R740 | `build/recon/round740/s4_gold740_REPORT.md` |
| R741 | `build/recon/round741/s4_gold741_REPORT.md` |
| R743 | `build/recon/round743/s4_purity743_REPORT.md`（x87 内嵌汇编清除 + A/B 14 px 复核） |
| R744 | `build/recon/round744/s4_fprec744_REPORT.md`（全 engine 浮点精度审计 + f64 中间量修复 + A/B 1 px 复核） |

- 一键复核（只读脚本）：`python build/recon/round741/analysis/s4_gold741_verify.py` → `RESULT: ALL OK`
  （R741 的 B=1 px 历史口径；R743 用上表 `round743/r743_*.compare.json`）。
- 重跑（标准工具，`cargo run -p nfs4-staterender --` 或固定 `--nfs4-bin`；见 STATE_TOOLS_MANUAL）：
  `nfs4-state-render tick451` → exit 0；`nfs4-state-render tick640` → exit 4（1 px，R744 当前预期；
  `--allow-diff` 可 exit 0，报告仍 `passed=false`）。
- Round 742 的 docs 同步只改文档（未跑 cargo / 未重跑 gate）：`docs/HANDOFF_2026-12-21_ROUND742.md`。
- Round 743：删 x87 inline asm + 重跑 A/B + `cargo test -p nfs4-engine --lib`（303 passed）；数字见 §6.1。
- Round 744：sky cloud `d` 全 f64 + look-at / strip normalize / sector viewport 的 helper 次序校正；重跑 A/B
  （A 0 / B 1）+ `cargo test -p nfs4-engine --lib`（304 passed）；数字见 §6.1，审计见 round744 报告。

**R742 修正（s4-sass742）**：不是「编译器 naga vs glslang」本身——naga WGSL→GLSL 450→glslangValidator→SPIR-V 后注入仍 1 px 同值。真因是 **SPIR-V 模块形态**：retail FS = PushConstants + function-call CFG；naga FS = UBO struct + SSA → NVIDIA 对 FMix/Pow 的降级不同（retail FS SPIR-V 注入 → both 0 exact 仍成立）。VK_KHR_pipeline_binary 拿到的只是 NVVM/NVGL IR（非 SASS，mnemonic 0），Nsight 不可用 → SASS 指令级 UNKNOWN。
