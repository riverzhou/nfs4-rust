# Round 703 交接（goal tick451 收尾）：**225>16 px 归零 — 根因 = FLG 旗帜多边形动画帧被硬编码 FLG3，tick451 实际是 FLG1（animflags=43 → (451/5)%3=0 → 59）**；4K MAE 0.718199→0.717470；非云 gt16 = 0

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。BASE 前 `7c7521dd`。

## 1. R703 FLG 动画（`50013486`→`d51a66e9`，+155/−46）
- **根因**：FLG 旗帜多边形是动画纹理。`sub_434690`：`animflags != 0 && texflags & 0x20 == 0` 时 `material = raw + (dword_853B5C / (animflags>>3)) % (animflags&7)`。HILLS 只有 2 个 animflags=43 的多边形（block0 chunk7 poly1、block1 chunk7 poly20，raw tex 59，texflags 0x8000）→ step 5 / count 3。tick451 → (451/5)%3 = 0 → 59 = **FLG1**（不是旧的 Round309 特例 61 = FLG3，那来自 pairfinal journal slot106）。
- 证据：qrenderdoc 从 same_run.rdc event1474 dump image 1036（32×32）与 HILLS TR0.QFS FSH entry 59（FLG1）1024/1024 texel 完全相等（含 alpha）；FLG3(61) 差 353 texel。225 px 是这两个 FLG 四边形的全部可见区域。
- 修：`nfs4-assets/track.rs` 新增 `TextureAnim{raw,step,count}`（frame(tick)/content_at(tick)）→ `TrackBatch.anim`；删 59→61 硬编码；`emit_polygon` 带动画元数据。`nfs4-engine`：`Batch.anim`；draw loop 用 `sim_clock.ticks()`（=零售 dword_853B5C，captured 冻结 451）解析 `tex_key="tr:{content_at(tick)}"`；Mesh::append 透传。
- **结果**：4K MAE **0.717470060**、band y720–960 mean 0.0112359、diff 16,658、**>16 0**、>64 0、band max|Δ| 6；全帧 gt16 115,460 全在天空带（云 per-run）；**非云 gt16=0、gt8=0、gt4=8**。gate 7/7 numeric+raw PASS 不变 pending [P208]。tests 44 + 275 passed。
- 未闭环 note（诚实）：把 dump tick 直接代入公式时 5 个旧 journal 帧有 3 个对上（466/468→slot104、674→106），pairfinal 559 与 inputlive 669 需 tick 差 ~5 才解释（dump 耗时/draw list 缓存时点差一帧，无 per-draw tick 戳）；不影响 tick451（RDC 纹理+公式+像素三点一致）。

## 2. R703 后剩余（lead 算）
- 非云 diff px 52,474：diff 级 hist **1→50,987**、2→923、3→303、4→253、5→3、6→5；max 6；bbox 全宽（系统性 1-level 差）。
- band share：top 0–240 0.013%、r2 720–960 0.174%、car 960–1200 0.112%、r4 1200–1440 0.075%、r5 0.005%、hud1 0.011%、hud2 0.0%。
- 已派 Round 704（s4-diff1）：归因/消除这些 ≤1 级差（gamma/blend/fog/MSAA resolve/texture filter/interpolation rounding 候选）。
- 已派 docs 子代把 R702/R703 写进 TICK451_PRESENT_BASELINE 等（R703 基准）。

## 3. 下一步
1. Round 704 diff1 归因 → 修到 0 或解释。
2. doc sync。
3. 清理 `build/tmp/wt_g703_flg3`。
