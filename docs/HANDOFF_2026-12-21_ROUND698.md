# Round 698 交接（goal tick451 收尾 第 3 轮）：**剩 102>16 px 根因 = 后牌照 atlas 按 pairfinal roster 顺序（名字错位）→ 按 captured roster 重排 cells → >16 102→29、>64 7→0，MAE 0.721167→0.720844**

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。BASE 前 `60ea865c`。goal 第 3 轮。

## 1. 根因（s4-residue698，`51101dca`→`a6999e01`）
- P327 draws **218/215/209/206** = 4 个后牌照（licence plate）quad，采样 `runtime:216`（128×128 2×4 plate-name atlas，trace tex 281）。
- 嵌入的 slot-216 atlas 是 **pairfinal journal GPU shadow**，cells 按 **pairfinal roster** 顺序 `[River,Ace,Bogey,Scream,Bully,Gotcha,Sleepy,Wild 1]`；本 tick451 run roster 是 `[River,Ace,Scream,Gotcha,Bully,Sleepy,Bogey,Wild 1]` → 引擎把 **BOGEY 的牌画在了 SCREAM 的位置**。
- 证据：RenderDoc 读 oracle draw457 → image 7259，128² RGBA8，mips 8，sampler 159 CLAMP；mip0 cell 顺序即 tick451 roster（permute pairfinal cells → 最大 atlas diff 1 level，原 251）。plate-quad 差：修前 167 px max 103 >16 62 → 修后 49 px max 1 >16 0。非几何/filter/AA（顶点 z/rhw/u/v/color exact；x/y ≤7.6e-6px；sampler 相同）。
- **修**：main.rs 由 overlay hud_opponents 设 `NFS4_CAPTURED_RIVAL_ROSTER_NAMES`；engine lib.rs alloc 时按 roster 重排 slot-216 atlas cells（`retail_runtime_layers::runtime_plate_atlas_for_roster()` + `RUNTIME216_PAIRFINAL_CELL_NAMES`）；缺名/未知 → 旧 static atlas（默认不变）。新 unit test；engine tests **275 passed**（lead 复核）。
- **数字**：4K present (B) MAE **0.720844184**（R697 0.721166651）、PSNR **38.476477**、diff **773,983**、max 106；band y960–1200 mean **0.008353**、share **0.129%**、diff 18,154、**>16 29**、**>64 0**（R697 102/7）。
- canonical default gate 7/7 numeric+raw PASS 不变、pending [P208]。
- 文档 sync：`pay7f56c9`→`caa57939`（TICK451_PRESENT_BASELINE + 4 docs）；doc links 497 OK。

## 2. 剩余 29 >16（UNKNOWN，未修）
- **P447 road markings 24**（draw 196 18、197 5、195 1）+ **P327 draw126 5**（roadside lamp/fence，64×64 tex72）。
- topmost 顶点也 match oracle（196 tri147 ↔ oracle 255 tri0 attrs equal；126↔399 同顶点集），16²/64² 纹理单 mip 两侧同，sampler 相同 → 疑 1-px edge texture/blend rounding，无它们对应字段的证据。
- plate quads 剩 49 px 全 ≤1 level（font raster 1-LSB between pairfinal / same_run journal snapshots）。

## 3. 下一步（goal 未完成）
1. 残余 29 px：进一步归因/或记录 UNKNOWN 收尾（当前 P447 24 + P327 5；都是 topmost 顶点 exact 的 1px 边缘）。
2. 写最终「除 per-run 云外 0 差异」收尾文档/结论。
3. 清理 `build/tmp/wt_g698_*`。
