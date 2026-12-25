# tick451 present (B) canonical-overlay 基准（Round 700，retail 逐 road-block draw order 修复后）

**定位（先读）**：本页记录的是 **present (B)**——`truedefault tick451 4K engine 截图` 对
`tick451 retail present PNG (same_run_4k.png)` 的**报告级像素基准**（report-only）。
它**不是**阶段 4/5 gate 通过，**不参与**任何 gate 判定，**不设 MAE/PSNR 门槛**，也没有用
oracle 图反推或调节任何参数、shader、默认值。数据级验收仍以
[STAGE4_FINAL.md](STAGE4_FINAL.md) / [STAGE4_STATUS.md](STAGE4_STATUS.md) 的 tick451 内存
数值 gate 为准；两者是**先后报告关系**，不是互相替代关系（见 §6）。

Round 700，**HEAD `7d89a802`**（s4 draw-order fix：worktree commit `97c25601`
→ 合入 `7d89a802`；base `a921664c`；2 files +214/−25）。本页的**当前基准**是 **R700 fix 后**的
canonical-overlay 4K PNG（`build/recon/round700/draworder700_final_4k.png`，sha256 `73ea3416…`）；
Round 698 的 roster-fix 基准（`build/recon/round698/s4_residue698_final_4k.png`，RGB MAE
0.720844184）、Round 697（0.721166651）、Round 696（0.723110653）与修前 canonical 基准
（0.795548603）作为历史对照保留在本页。s4-draworder700 做了 engine 修复 + gate/4K 重跑
（报告 `build/recon/round700/s4_draworder700_REPORT.md`）；s5-docs 只更新文档（本页 + 四份状态
文档），**未改 engine/config/gate 阈值，未跑 cargo，未按参考图调参**。

## 0. TL;DR

| 项 | R700 draw-order fix（**当前基准**，HEAD `7d89a802`） | R698 roster fix（历史，`a6999e01`） | R697 split fix（历史，`a1fab08d`） |
|---|---:|---:|---:|
| RGB MAE（8-bit） | **0.720658115** | 0.720844184 | 0.721166651 |
| PSNR RGB | **38.478524 dB** | 38.476477 dB | 38.472363 dB |
| max \|ΔRGB\| | **106** | 106 | 106 |
| 差异像素 / 占比 | **773,771 / 9.328836 %** | 773,983 / 9.331392 % | 774,214 / 9.334177 % |
| RGBA MAE | **0.540493586** | 0.540633138 | 0.540874988 |
| band y960–1200 均值 / 全局误差份额 | **0.007236 / 0.112 %** | 0.008353 / 0.129 % | 0.011253 / 0.173 % |
| band y960–1200 diff / >16 / >64 | **18,016 / 0 / 0** | 18,154 / 29 / 0 | 18,381 / 102 / 7 |
| band y720–960 均值 / 份额 / >16 | **0.039928 / 0.616 % / 689** | 0.040486 / 0.624 % / 728 | — |
| 全帧 pixel-max >16 / >64 | **116,149 / 97** | 116,217 / 103 | — |
| 4K trace | **883 draws / 10,050 tris**（base 640 / 10,050） | 640 / 10,050 | — |
| HUD 框 MAE / err share | **0.001509 / 0.0058 %** | 0.001509 / 0.0058 % | 0.001509 / 0.0058 % |

- **根因（已修）：draw order 不是“按 texture 合并 + 标线放最后”，而是 retail 的逐 road-block 表序**。
  R699 已把 R698 残余的 **29 个 >16 全部归因 draw order**（24 px 标线先/后画、5 px 先画写深度把更远层
  剔掉；`build/recon/round699/s4_residue699_REPORT.md`）。R700 从 oracle 539 条 draw 的逐三角形
  block 归属 + FRD `block[133].nbdData` 表读出规则：oracle 前段静态 draw 的 block run 是
  **`block[133].nbdData` 有效 entry 表顺序按 `view0_pass` 过滤** → **`0,1,2,3,4,5,6,133,134,135,7`**
  （不是 block index 升序：7 在 135 之后；也不是距离排序）；**每个 block 内 static 按 texture 升序**，
  之后紧跟该 block 的 **chunk-6 标线**，标线按 **FRD chunk6 polygon 顺序每 VRoad 行
  centre(slot7) → edge(slot1)**（每行 2 个 draw）。
- **修复（`97c25601` → `7d89a802`，2 files +214/−25）**：`crates/nfs4-assets/src/track.rs`
  加 `TrackBatch.block: Option<u16>`、block 的 objects 改走独立 `obj_buckets`、merge key 改为
  **每 `(block, texture)` 一个 batch**（不再按 250 m cell 跨 block 合并）；
  `crates/nfs4-engine/src/lib.rs` 新增 `build_frd_marking_rows`（chunk6 标线 per-row，
  centre→edge）、per-frame `scene_order` 按运行期 `sector_rule_neighbours[sector]` 表序过滤
  `view0_pass`、并修 TRF2 depth-sort 把 batch index 当 scene_order position 的 bug。
  规则来自运行期 sector 表 + FRD 数据，**没有 oracle draw 号硬编码、没有按参考图调参**。
- **修后数字**：R698 → R700：RGB MAE **0.720844184 → 0.720658115**（−0.000186069）、PSNR
  **38.476477 → 38.478524 dB**（+0.002047）、diff **773,983 → 773,771**（−212 px）、max 106 → 106；
  RGBA MAE 0.540633138 → **0.540493586**；band y960–1200 RGB MAE **0.008353 → 0.007236**、
  share **0.129 % → 0.112 %**、band diff px **18,154 → 18,016**、>16 **29 → 0**、>64 **0 → 0**、
  带内 pixel-max **58 → 6**、带内 abs sum **23,093 → 20,005**。全图绝对误差和 17,936,910 →
  **17,932,280**。R698→R700 的 PNG 直接差分只有 **477 px**（bbox x1686..2311, y865..1065，maxd 93；
  y720–960 337 px、y960–1200 140 px；其余 band 0 px）。
- **重要残余（必须一起读）：除 per-run 云外并非 0 差异**。**y720–960 band 仍有 689 个 >16 px**
  （band mean **0.039928**、share **0.616 %**、diff 17,706 / 1.921 %、>8 867、**>64 97**、
  pixel-max 106），bbox **x1683..2254 y864..950**，位于**起步倒计时灯区域**（4 个红/绿灯；
  见 `build/recon/round700/_dbg_band720_960_eng_top_oracle_bottom.png`），**尚未归因（UNKNOWN）**。
  R698 该带已有 728 个 >16，本轮 689（−39），不是本轮引入。R698→R700 全帧 >16 只少了
  **68**（116,217 → 116,149）：y960–1200 少 29、y720–960 少 39。全帧 >16 = **116,149 =
  y240–480 90,487 + y480–720 24,973（sky 云带 115,460）+ y720–960 689**；全帧 >64 共 97，**全部**
  在灯区。→ **不能写「除云外 0 差异」，应写「除云外非零：灯区 0.616 %」**；也不能写“残余只剩
  y960–1200”。
- **其余 band**（份额按新全图绝对误差和 **17,932,280** 重算）：y240–480 **64.308 %**、
  y480–720 **34.861 %**（云带，两者合计 **99.169 %**）、y720–960 0.616 %（灯区，如上）、
  y960–1200 **0.112 %**，其余各带合计 **0.103 %**（每个都 < 0.1 %）。这些 bands 的剩余像素都
  **没有全部归因闭合**，不能宣称“已全部解释/通过”。归因时保留
  [STAGE4_STATUS.md](STAGE4_STATUS.md) §4 的 report-only 口径，不从像素反推参数。
- **数据级 gate 未变**：同 HEAD 的 `draworder700_final_gate.json` 仍是 **numeric+raw
  PASS 7/7**、pending **[P208]**、raw pending `[]`、`ready=false` / `PARTIAL_NOT_READY`；
  **canonical gate 7/7 unchanged**（与 R698 gate 的 numeric/raw/pending top-level 逐字段相同；
  matched tris / matched vertices / color exact / raw-bit exact 逐 pipeline 不变；只有 per-process
  pipeline hash、`engine_draws`（P327 248→331、P447 3→163，来自 per-block/per-row 拆 batch）与
  layer tiebreak 计数变）。present 基准既不增加也不减少 gate 的 PASS 数（§6）。
  **中段 props 相位仍未复现** oracle 顺序（§2、§5）。

## 1. 基准数字（canonical B + R700 draw-order fix）

R700 fix 后的值由 `build/recon/round700/s5_docs700_stats.py` 对 `draworder700_final_4k.png`
与同一 oracle 只读重算（`build/recon/round700/s5_docs700_stats.json`）；口径与
`tools/memory_recon/stage4_present_compare.py` 相同，**11/11 contract checks 为 true**
（复现 `round700/draworder700_final_result.json` 的 MAE / PSNR / diff / max / band mean /
band diffpx / band >16 / band >64，并复现 R698 final 的 MAE 与 diff px）。
**`diagnostic_only=true`、`stage4_report_eligible=false` 的 report-only 定位不变。**

| 指标 | 值（R700 fix 后） |
|---|---:|
| 尺寸 / 像素数 | 3840×2160 / 8,294,400 |
| RGB MAE（8-bit channel 均值） | **0.7206581147119342** |
| RGBA MAE | 0.5404935860339506 |
| per-channel MAE R / G / B / A | 0.739503882 / 0.739112172 / 0.683358290 / 0.0 |
| RGB MSE（8-bit） | 9.230558770576131 |
| PSNR RGB | **38.47852369090894 dB** |
| max \|ΔRGB\| | **106** |
| RGB 差异像素 / 占比 | **773,771 / 9.32883632330247 %** |
| RGBA 差异像素 / alpha-only diff | 773,771 / 0 |
| rgb_exact / rgba_exact | false / false |
| pixel-max-channel diff 百分位 p50/p90/p99/p99.9/max | 0 / 0 / 18 / 25 / 106 |
| 全帧 pixel-max-channel >0/>1/>3/>7/>15/>31/>63/>127 | 773,771 / 665,044 / 568,003 / 404,183 / 138,367 / 458 / 104 / 0 |
| 全帧 pixel-max-channel **>16 / >64** | **116,149 / 97** |
| 全图 RGB 绝对误差和 | **17,932,280** |
| 差异 bbox（inclusive x0,y0,x1,y1） | [0, 14, 3839, 2057] |
| 有差异的行 / 列 | 1,583 / 3,812 |
| 240 px tile 有差异 | 127 / 144 |

Band / HUD 复核（同一只读脚本；误差份额 = 该带 RGB 绝对差之和 / 全图 RGB 绝对差之和，
按新全图绝对误差和 **17,932,280** 重算；R698 的 64.292 % / 34.852 % / 0.129 % 是相对旧总和
17,936,910 的旧份额）：

| 带（y 范围，全宽 3840） | RGB MAE | 全局误差份额 | 带内差异像素占比 | >16 px | >64 px |
|---|---:|---:|---:|---:|---:|
| y0–240 | 0.000834 | 0.013 % | 0.215 % | 0 | 0 |
| y240–480 | 4.170980 | 64.308 % | 40.260 % | 90,487 | 0 |
| y480–720（云带） | 2.261073 | 34.861 % | 37.892 % | 24,973 | 0 |
| **y720–960**（**起步倒计时灯区**） | **0.039928** | **0.616 %** | 1.921 % | **689** | **97** |
| **y960–1200**（车区） | **0.007236** | **0.112 %** | 1.955 % | **0** | **0** |
| y1200–1440 | 0.004831 | 0.074 % | 1.416 % | 0 | 0 |
| y1440–1680 | 0.000338 | 0.005 % | 0.097 % | 0 | 0 |
| y1680–1920 | 0.000680 | 0.010 % | 0.200 % | 0 | 0 |
| y1920–2160 | 0.000023 | 0.000 % | 0.004 % | 0 | 0 |
| **HUD 框 y1680–2160 × x0–480** | **0.001509** | **0.0058 %** | 0.453 % | 0 | 0 |

- **y240–480 + y480–720 云带 = 99.169 %**（sky 的 >16 像素 = 90,487 + 24,973 = **115,460**）。
  全帧 >16 **116,149** = 115,460 + 689；全帧 >64 **97** = 0 + 0 + 97。
- **y720–960 灯区残余**：>16 689、>8 867、>64 97、pixel-max 106、带内 abs sum 110,394、
  >16 bbox inclusive **[1683, 864, 2254, 950]**；对应画面是起步倒计时红/绿灯
  （`_dbg_band720_960_eng_top_oracle_bottom.png`：上 engine、下 oracle）。**本轮没有对它做
  归因或修复 ⇒ UNKNOWN**（§5）。
- **y960–1200 车区**：diff **18,016**（带内 1.955 %）、mean **0.007236**、share **0.112 %**、
  abs sum **20,005**、>8 **0**（R698 53）、>16 **0**（R698 29）、>64 **0**、pixel-max **6**
  （R698 58）。R698→R700 的 PNG 差分里该带 140 px 变化、其中 29 px 是旧的 >16（全部消失）。
- R698→R700 band 阈值计数（y960–1200）：>0 **18,154 → 18,016**、>8 **53 → 0**、
  >16 **29 → 0**、>64 **0 → 0**、pixel-max **58 → 6**。
- 历史对照（不重述全部历史表，只列本页比较过的）：
  - **R698 roster fix**（HEAD `a6999e01`）：0.7208441840277777 / RGBA 0.5406331380208333 /
    PSNR 38.476476529328224 dB / diff 773,983 / 9.331392264660494 % / max 106 /
    MSE 9.234910863554527；band mean 0.008353、abs sum 23,093、diff 18,154、>16 29、>64 0、
    pixel-max 58；y720–960 mean 0.040486、share 0.624 %、>16 728、>64 103；全帧 >16 116,217、
    >64 103；total abs 17,936,910。
  - **R697 split fix**（HEAD `a1fab08d`）：0.7211666505915638 / RGBA 0.5408749879436728 /
    PSNR 38.472362516643614 dB / diff 774,214 / 9.334177276234568 % / max 106 /
    MSE 9.243663114068930；band mean 0.011253、abs sum 31,111、diff 18,381、>16 102、>64 7。
  - **R696 s4fix**（HEAD `920309bb`）：0.723110652970679 / RGBA 0.5423329897280093 /
    PSNR 38.41131274489469 dB / diff 774,848 / 9.341820987654321 % / max 119 /
    MSE 9.374521002121913；band mean 0.028699、diff 18,976、>16 455、>64 233。
  - **修前 canonical**（历史）：RGB MAE 0.7955486030735597、RGBA MAE 0.5966614523051698、
    PSNR 37.39112514436998 dB、diff 809,939 / 9.76488956404321 %、max 206、MSE 11.856809614519033、
    p50/p90/p99/p99.9/max = 0 / 0 / 19 / 29 / 206、bbox [0,14,3839,2057]、rows/cols 1,583/3,812、
    tiles 127/144；band y960–1200 RGB MAE 0.680493、diff 53,920、>16 21,503、>64 2,468、
    band share 9.504 %。

## 2. 归因/修复：retail 逐 road-block draw order（nbdData 表序）

Round 699 已证明残余 29 个 >16 不是 MSAA/滤波/alpha test/顶点误差，而是 **draw order**（oracle 逐
road-block 交错 vs engine 按 `(texture, 250 m cell)` 合并、3 个标线 layer 放最后）。Round 700 把
road-block 相位按 retail 规则重建。**证据链（无 oracle draw 号硬编码）**：

1. **oracle↔engine 三角形配对**：用 gate 的 canonical-XY S=400 + layer signature 把 6555 个
   P327 三角形逐一配对（`draworder700_map.py`）；一个 oracle draw 的三角形常落到同一个 engine
   merged batch 的子集上 → oracle 是 engine `(texture, cell)` 合并批次的**拆分**。
2. **engine 三角形 → FRD block/polygon/chunk**：4K 带 `NFS4_RVX_DUMP` / `NFS4_FRD_QUAD_TRACE` /
   `NFS4_CLIPPED_RVX_DUMP` + `NFS4_CLIPPED_RVX_SOURCE` 跑一次，trace 三角形 → batch → 源三角形
   下标 → RVX 行 → quadtrace → **block/poly/chunk**（`draworder700_prov.py`：3728 个 RVX 三角形
   里 3042 个能按屏坐标唯一匹配 quad，686 个因裁剪新顶点未唯一匹配；后者仅用于统计 fallback，
   决胜证据是 block 级 run + texture 集合）。
3. **oracle 前段静态 block run**（`draworder700_odblocks.json`）恰好是
   **`0(16),1(14),2(14),3(11),4(14),5(8),6(13),133(8),134(7),135(8),7(7)`**（括号 = draw 数），
   每段之后紧跟该 block 的 marking 段（8/8/8/8/8/8/8/6/8/7/4 对 draw）。
   这个顺序 = **`block[133].nbdData` 的 16 个有效 entry 顺序**
   `[0,1,2,3,4,5,6,128,129,130,131,132,133,134,135,7]`，按 `view0_pass` 过滤
   （128..132 只属 view1 pass）→ **`0,1,2,3,4,5,6,133,134,135,7`**。
4. **每 block 内 static 按 texture 升序**：例 block0 的 content
   `22,65,66,67,87,88,89,97,105,106,114,120,122,123,124,151`（trace tex id +2 对应）。
   每 block 之后是该 block 的 chunk-6 标线：FRD chunk6 的 polygon 顺序是 `C E E C E E …`
   （2054=centre，2048=edge）；oracle 每个 block 后 16 个 draw = 8 行 × [centre 6288, edge 6258]。
   即 **每 VRoad 行 centre(slot7) → edge(slot1)**。
5. **后段 props 相位未复现**：oracle od294..431 还有 138 条 props draw（FNC1/INF2/TRE*/TRF*/TRB*/
   LMP*/FLG3/IGAT…）和 rival car 相位；本轮只把 **road-block 相位**（逐 block 静态 + 标线）改成
   表序，其余 batch 保持 engine 原相对顺序。

**实现落地（worktree commit `97c25601` → 合入 `7d89a802`；2 files +214/−25）**：

- `crates/nfs4-assets/src/track.rs`（+22/−4）
  - `TrackBatch.block: Option<u16>`：ordinary static batch 的源 FRD block（objects/global/procedural
    = None）；`flush_batches(..., block: Option<u16>)` 多一个参数。
  - block 循环里 `block.objects` 不再进 block 的静态 `buckets`，改走独立 `obj_buckets`
    （flush 时 block=None）：retail 的 props 在 road-block 相位之后，不再和路面 texture 合并。
  - merge key：有 `b.block` 的 batch 用 `(texture, i32::MIN + block, 0, 0)` → **每个
    `(block, texture)` 一个 batch**，不再按 250 m cell 跨 block 合并；objects/billboard 旧 key 不变。
  - `emit_trf_object_billboard` / `emit_lmp_object_billboard` 的 TrackBatch：`block: None`。
- `crates/nfs4-engine/src/lib.rs`（+192/−21）
  - 新增 `build_frd_marking_rows(FrdMarkingLayers, &[FrdMarkingPolygon])`：按 FRD `marking_polys`
    的 `(block, polygon)` 顺序、以 centre(2054) 为行首切行，从 `l.center` / `l.edges` 各抽出一个
    per-row `MarkingLayer`（quad 4 顶点 + retail 索引 `[b+1,b,b+3,b+1,b+3,b+2]`），返回
    `(is_center, layer, source_poly_indices)`。HILLS 的 FRD marking 路径逐行产 centre / edge batch
    （`frd_marking_quads` 的 `vertex_base` 用 per-row base 登记）；其它 track / 非 HILLS 回退路径仍走
    原来的 edge→center 两个大 batch。
  - per-frame `scene_order`（在 `update_default_sector_rule` 算出 outcome 之后）：
    sector = 最近 VRoad node >> 3；`block_order` = `sector_rule_neighbours[sector]` 的**表顺序**
    过滤 `outcome.view0_pass.binary_search(block)`（`view0_pass` 本身 sorted，只做成员判断）。
    `mark_q`：`static_frd_quad_debug` 中 chunk==6 的 q，`vertex_base..+4 → (block, polygon_idx)`；
    `batch_block(bi)`：slot1/slot7 batch 查 `mark_q[first_index]`，其它 batch 用
    `static_poly_sources[first_index].0`（非 u16::MAX 才有效）。
  - 对每个 block：先该 block 的非 mark batch（texture 数值升序，`tr:NN` parse），再该 block 的
    mark batch（sort by polygon_idx → 每行 centre 的 polygon 下标在 edge 前 → centre 先 edge 后）；
    其余 batch 按原相对顺序 append（`ordered.len()==n` 才替换）。条件：
    `self.frd_markings_active && self.sector_rule_outcome.is_some()`（HILLS 默认路径；其它 track /
    回退路径不变）。
  - **TRF2 depth-sort 修正**：旧代码把 **batch index 当 scene_order 的 position**（只在 identity
    排列时成立）。现在 `scene_order` 是排列：先取 trf:145 的**位置**，再按 depth 排序这些位置上
    的**batch index** 后写回位置。修这个 bug 前 v1 曾把 TRF2 复制一倍、TRF1 归零 →
    P327 6555→6564 tris；修复后 tris 回 10050。
- **没有用参考图调参**：规则来自 oracle 539 条 draw 的 block 归属 + FRD `nbdData` 表 + 运行期
  sector 表；像素只是最后回归。

## 3. 来源 / 工件 / sha256

| 工件（相对 repo root，均在 gitignored 的 `build/` 或已 tracked 的 `docs/data/`） | 大小 | sha256 |
|---|---:|---|
| **R700 final engine PNG** `build/recon/round700/draworder700_final_4k.png`（3840×2160 RGBA） | 3,670,867 B | `73ea34163333795bc1a647cfdcf19f82fb895efbe9a6fdcbe720e429f69edd03` |
| **R700 final result** `build/recon/round700/draworder700_final_result.json` | 280 B | `f03f5cc4e9069acc4f0d390476070d9e7bb83d6cc55f14f31361f3df15a7e005` |
| **R700 full stats** `build/recon/round700/s5_docs700_stats.json`（只读统计） | 10,371 B | `6f24d3ee2598d87cb011b1350db1c147f89a28ab830ede682c5af7c6c00257db` |
| R700 stats script `build/recon/round700/s5_docs700_stats.py` | 7,092 B | `d0611baa1b12991978ebd34d65a300880bf16837f4358d6fa8b80a11b22c8476` |
| **R700 gate JSON** `build/recon/round700/draworder700_final_gate.json` | 75,600 B | `92f7c41eef168ed5acec6a19bdcc252b0eb6af910424251533eae77cb0eaa642` |
| R700 gate env `build/recon/round700/draworder700_final_gate_env.json` | 6,096 B | `bcf0b120313bff1cc1f279127d4b5b3d6f2cdd3c2fbfad1df12f5a890d861799` |
| R700 gate trace `build/recon/round700/draworder700_final_gate_trace.bin`（1,070,760 B；883 draws / 10050 tris） | 1,070,760 B | `d40e1b774589dec537efcd081db254e8acee1177a1621926ad79fe46d0b0f552` |
| R700 gate run log `build/recon/round700/draworder700_final_gate_run.log` | 54,374 B | `bb1599732b52008217c1b7ac7f1ea2ac09d51e2fbf0e98056e6503e79b7da995` |
| R700 gate state `build/recon/round700/draworder700_final_gate_state.json` | 185 B | `adef8ef91d98eb31f61abe032eca7cda1b5da1ddbdb90a87c229d33dcac2e553` |
| R700 gate log `build/recon/round700/draworder700_final_gate.log` | 1,271 B | `f3debcd43d5895b6eeac77e65a60df1be3eec94c04844240bac9856a1b8a9955` |
| R700 4K trace `build/recon/round700/draworder700_final_4k_trace.bin`（1,070,760 B；883 draws / 10050 tris） | 1,070,760 B | `696967cf3a2363ab204dbf2835bb17573f993ec0eec102215b31e84671fb46e9` |
| R700 4K run log `build/recon/round700/draworder700_final_4k_run.log` | 54,777 B | `2acc9e1fd82752b98d2689cc21abc853d1dfd610285a757e29c1bd54666ac88e` |
| R700 4K state `build/recon/round700/draworder700_final_4k_state.json` | 185 B | `adef8ef91d98eb31f61abe032eca7cda1b5da1ddbdb90a87c229d33dcac2e553` |
| R700 base 4K PNG `build/recon/round700/draworder700_base_4k.png`（= R698 PNG，base 复现） | 3,670,867 B | `8d34c7e85a451e72ef3d6aa9e75534e0a26b9a99b045d1c80d68b447ce52faad` |
| R700 base 4K trace `build/recon/round700/draworder700_base_4k_trace.bin`（640 draws / 10050 tris） | 1,041,600 B | `d3d9962a32e2b9a2799617af2527ed3573b6cbf55bf7a89554af10ac8c763511` |
| **R699 residue report** `build/recon/round699/s4_residue699_REPORT.md` | — | — |
| **R700 engine test log** `build/recon/round700/lead_engine_test.log`（`cargo test -p nfs4-engine --lib`：275 passed） | 30,266 B | — |
| oracle PNG `build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png`（3840×2160 RGBA） | 5,268,624 B | `5a48141e7cd33c00a641008b871e2ab6a562d541c9c5f2c089f4ad067fb34f91` |
| `docs/data/round678_tick451_canonical_overlay.json`（50,060 B，CRLF；LF blob `3e02b530…`） | 50,060 B | `da1d1b053045531d9af104c19ee2b99a7382f32a2c85aead7ec4da5699b24555` |
| R698 roster-fix engine PNG（历史）`build/recon/round698/s4_residue698_final_4k.png` | 3,671,030 B | `8d34c7e85a451e72ef3d6aa9e75534e0a26b9a99b045d1c80d68b447ce52faad` |
| R698 roster-fix result（历史）`build/recon/round698/s4_residue698_final_result.json` | 947 B | `d77409250c29efbffe503b6d4acb42e0c758fddf54fcca12d1be78ad884fb7bc` |
| R698 gate JSON（历史）`build/recon/round698/s4_residue698_final_gate.json` | 75,600 B | `ea26fba77529683589e3323dda227e6bcaf4574d762c4624513131d79f71fcb0` |
| R697 split-fix engine PNG（历史）`build/recon/round697/s4_paletteidx697_final_4k.png` | 3,670,932 B | `363f4f1e06ccc966266a1c764ef2eb18efa77014fee8ebad5b4abe9f00a2cd4b` |
| R696 s4fix engine PNG（历史）`build/recon/round696/present_engine_4k_truedefault_canonical_s4fix.png` | 3,670,971 B | `a2ae0068676b249367fea42265dfeec0d9ce592fbc6bd0efa3afc96f110d7698` |
| 修前 canonical engine PNG（历史）`build/recon/round696/present_engine_4k_truedefault_canonical.png` | 3,667,806 B | `0dadb73e7d9983bd097dad90458b929b66fc738c422c17371a86c0328bc57eef` |

- oracle 来源：`build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png`（tick451 retail
  present；由 R505 `same_run.rdc` / `verify.json` 的 same-run 证据确定）。
- **R700 final run 状态**：`draworder700_final_4k_state.json` 是 `sim_tick 451`
  （lap 1/2、position 8、countdown 0.953125 s；gate state 同）；4K run env 是
  `round696/canonB_env.json` + overlay 重定向 + trace/batches 路径（`draworder700_final_4k_env.json`，
  sha `b79da2e4…`），gate env 是 `round692/s4_gammadef692_canon_env.json` 去
  `RIVAL_EXTRA_PARTS` / `PRIMARY_K` / `HUD_CANVAS_WIDTH`（`draworder700_final_gate_env.json`）。
  4K 用 `configs/state_bridge_grid.yaml`、3840×2160、`--frames 2`。
- gate 用同一 binary 于 960×540 重跑（`draworder700_run.py final gate`）；`draworder700_final_gate.json`
  与 R698 gate 的 diff：top-level numeric/raw/pending 相同；逐 pipeline 只有 per-process pipeline
  hash、`engine_draws`（P327 248→331、P447 3→163）、`layer_tiebreak_changed_pairs`（P327 4→0）/
  `layer_budget_tiebreak_changed_pairs`（P447 2→0）、`legacy_first_occurrence_*`（P327 19653→19665、
  P447 1530→1536）变；matched tris/verts、color/raw exact 数逐项相同。
- **trace 解析**（独立复核）：records 883（120 B header + 32 B/vertex）；10050 tris；base
  `draworder700_base_4k_trace.bin` 640 draws / 10050 tris。按 (state,flags,phase) 的三角形总数与
  base 逐项相同：P327 6555、P328 1805、P447 512、P448 28、P207 868+132+106、P537 8、P538 2。
  即只改顺序/拆分，没改三角形集合。

## 4. 复现命令

```bash
# cwd = D:/GitHub/nfs4
# 1) R700 fix 后的 4K present（worktree binary；脚本不跑 cargo）
python build/recon/round700/draworder700_run.py final 4k

# 2) R700 fix 后的 gate（960×540；canonical env）→ trace，再用 v4 gate 工具出 JSON（exit 1 同改前）
python build/recon/round700/draworder700_run.py final gate
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round700/draworder700_final_gate_trace.bin \
  --v4-vb build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin \
  --meta build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl \
  --out-json build/recon/round700/draworder700_final_gate.json

# 3) 只读重算本页 §1 的 metrics + band/HUD 表（contract_checks 11/11；old=R698 roster fix）
python build/recon/round700/s5_docs700_stats.py
```

- 不使用任何 reference image 调参；R700 fix 未改 `configs/state_bridge_grid.yaml`、compare 工具、
  gate 阈值或 raw 判据；s5-docs 未改文档之外的任何文件（除本页 + 四份状态文档 + s5 只读统计脚本）。
- 旧的 R698/R697/R696 对比图与标题数字只对应历史 PNG，保留为历史；R700 没有重新生成对比图，
  本页只记录 `s5_docs700_stats.json` 的统计数字和图片 sha256。

## 5. 差异归因

R686 旧 v6d 基准（`build/recon/round686/s5_present686_REPORT.md`）：RGB MAE **1.024205769**、
PSNR **31.335919 dB**、diff **839,740 px / 10.124180 %**、max 255；HUD 框 MAE **8.229779** /
share **22.3202 %**。

1. **R686 v6d → canonical overlay（历史，已定位）**：canonical overlay 带 `hud_opponents` 8 行；
   像素证据：HUD 框绝对误差和 **5,688,423 → 1,043**，差异像素 **29,316 → 1,043**。两张 engine PNG
   直接差分 29,804 px，全在 x∈[18,197] 的 HUD 列。归因来自 captured overlay（内存/journal 数据）。
2. **canonical 修前 → R696 s4 fix（历史，已定位并修复）**：车区 band y960–1200 主因是 rival livery
   256×256 漆面纹理用了 pairfinal 静态 per-slot 表，而 R505 tick451 的 per-run racer 顺序/HSV 不同
   → 错漆色。归因来自 R505 overlay `raw_ad4` per-racer paint HSV 与反编译链。
3. **R696 s4fix → R697 split fix（历史，已定位并修复）**：C12/mask 应从 `RacerInfo+0x6C`
   （driver id）选，而不是 `choose_palette_index`；R696 新出现的 349 个 >16 全部修好。
4. **R697 split fix → R698 roster fix（历史，已定位并修复）**：P327 的 4 个后牌照 quad
   （draw 218/215/209/206）采样 `runtime:216` 128×128 atlas，其 cell 顺序来自 pairfinal roster，
   用 captured overlay `hud_opponents` 名字重排 cell（cell0=River 固定，cell1..7=roster）。
   修前这 4 个车牌 quad 共 73 个 >16（= 7 个 >64 的全部）；修后 4 quad 216 px 内只剩 49 diff px、
   max 1 level（font raster 1-LSB）。
5. **R698 roster fix → R699 归因（只读）**：残余 29 个 >16 **全部 = draw order**：
   - **P447 24**（road markings，16²/64² 单 mip）：oracle 标线先画、P327 zwrite scene 后画（盖掉
     一部分），engine 标线最后画 → engine 更亮（comp3–6：24 px）；
   - **P327 draw 126 5**（路边灯/栅栏，64×64 tex 72）：oracle 的 126 画在较远层 157/160 之后，
     engine 126 先写深度把更远层剔掉 → engine 更暗（comp1–2：5 px）。
   oracle `PixelHistory`、pipeline state、两侧 z/cov/mask 位相等均有数值（
   `build/recon/round699/s4_residue699_REPORT.md`）；排除 MSAA/AA、texture filtering/mip/sampler、
   纹理内容、alpha test、顶点误差、z 精度、顶点顺序。
6. **R698 roster fix → R700 draw-order fix（本轮，已定位并修复）**：R698 → R700 PNG 直接差分
   **477 px**（bbox x1686..2311, y865..1065，maxd 93；y720–960 337 px、y960–1200 140 px，其余 band
   0 px）。band y960–1200：>0 **18,154 → 18,016**、>8 **53 → 0**、>16 **29 → 0**、>64 **0 → 0**、
   pixel-max **58 → 6**。根因/修复见 §2：oracle road-block run 是 `block[133].nbdData` 表序过滤
   `view0_pass`（`0,1,2,3,4,5,6,133,134,135,7`）、每 block 内 static texture 升序 + chunk6 标线
   per-row centre→edge；engine 旧实现把同 texture 的 block 合并成 250 m cell batch、3 个标线 layer
   放最后。修后 y960–1200 的 >16 = **0**（该带 pixel-max 6）。
   **但这不是“全帧只剩云”**：本轮还发现（lead 统计）**y720–960 band 689 个 >16**（0.616 % 份额，
   R698 为 728）、bbox **x1683..2254 y864..950**、**起步倒计时灯区域**（4 个红/绿灯），**UNKNOWN
   未归因**（>64 97 个亦在此带）；全帧 >16 = **116,149**（sky 115,460 + 灯区 689），全帧 >64 = 97。
7. **R700 后残余（未闭合，诚实边界）**：
   - **y720–960 灯区：689 个 >16（其中 97 个 >64），尚未归因（UNKNOWN）**。仅记录 bbox 和画面区域
     （起步倒计时红/绿灯），本轮没有做块/三角形归属或反编译归因，不做“只是 AA/滤波/顺序”的猜测，
     也未修。R698 已有 728 个 >16，本轮 689。
   - **y960–1200 车区**：diff 仍有 **18,016 / 1.955 %**（带内）、mean **0.007236**、>16 **0**、
     >64 **0**、pixel-max **6**；share **0.112 %**。剩余 >0 的 1–6 级小差未归因。
   - **云带**：y240–480 **64.308 %**、y480–720 **34.861 %**（两者 99.169 %）；云带 >16 共
     115,460，未归因闭合（按既有口径“per-run 云”）。
   - 其余 band 合计 0.103 %（各 < 0.1 %），未归因闭合。
8. **non-claim**：R700 draw-order fix 后 0.720658115 只是“report-only 像素差变小了（y960–1200
   的 29 个 >16 全部消失）”；它不是数据级 gate 通过，不是参考图门槛通过（参考图仍为 R686 的
   53.018380 / 40.629711 / 41.529386，本轮未重跑），也不是“只剩云”或“0 差异”——**除云外非零：
   灯区 0.616 %（689 个 >16）**。

## 6. 与「数据级 gate 7/7 raw PASS」的关系

- **数据级 gate（HEAD `7d89a802`，`build/recon/round700/draworder700_final_gate.json`，sha256
  `92f7c41e…`）**：`numeric_pass_pipelines` = **P207, P327, P328, P447, P448, P537, P538**（7 条）；
  `raw_bit_pass_pipelines` = **同一组 7 条**（即“numeric+raw PASS 7/7”）；`pending_pipelines`
  = **[P208]**；`raw_bit_pending_pipelines` = **[]**；`missing_in_scope_pipelines` = `[]`；
  `out_of_scope_pipelines` = `[P551]`；**`ready=false`，`status=stage4_v4_gate
  PARTIAL_NOT_READY`**。**canonical gate 7/7 unchanged**：与 R698
  `s4_residue698_final_gate.json` 的 numeric/raw/pending top-level 完全一致；matched tris/verts、
  color/raw exact 逐项相同；`engine_draws` P327 248→331、P447 3→163（draw-order 拆 batch 的预期
  结果），layer tiebreak changed pairs 0。gate 由内存派生的数值字段/管线原始位比较得出，
  **不读任何 PNG，没有 MAE/SSIM/PSNR 判据**。
- **先后关系**：present 对比工具在打开任何 PNG 之前先跑 `scripts/check_stage4_dense.sh --mode target`
  数据级检查；之后才产出 present 数字。present 报告用 `--diagnostic-only` 标成
  **`stage4_report_eligible=false`**，永远不会成为 stage-4 exit evidence。
- **不能读成**：
  - “7/7 raw PASS” = 7 条被评的 in-scope pipeline 的 numeric 与 raw-bit 均 PASS；不是 8 条，
    因为 **P208 仍是 `UNTRACKED_NOT_COMPARED`**（numeric pending `[P208]`），
    `ready=false` 不因 present 数字改善而变 true；
  - “present MAE 0.720658115 < 某阈值所以 PASS” —— **没有 MAE 门槛**；既没有定义通过线，
    也没有把像素指标拿来做参数/算法选择；
  - “legacy `scripts/check_stage4_dense.sh --mode target` 打印 PASS” ≠ 现代 `ready=true`；
    `ready=true` 要求所有 in-scope THRASH pipeline（含 P207、P208、P327、P328、P447、P448、
    P537、P538）都 present 且 numeric PASS 且 raw-bit PASS。当前 P208 未比较，所以仍是
    `PARTIAL_NOT_READY`。
- 因此本基准只是把 **tick451 present (B) 的 report-only 参考数字** 固定为 canonical overlay +
  R700 draw-order fix 版本（0.720658115）；数据级验收口径不变，gate 阈值/配对/raw 判据未动。

## 7. 相关文档

- [STAGE4_FINAL.md](STAGE4_FINAL.md) §5（present 段；Round 700 draw-order fix 后 canonical 说明）
- [STAGE4_STATUS.md](STAGE4_STATUS.md) §4（present / 参考图报告）
- [STAGE5_FINAL.md](STAGE5_FINAL.md) §1.5（同 HEAD present；Round 700 draw-order fix 后更新）
- [PHASE_STATUS.md](PHASE_STATUS.md)（阶段 5 数字索引）
- R686 旧报告（历史）：`build/recon/round686/s5_present686_REPORT.md`
- Round 696 s4 归因/修复报告：`build/recon/round696/s4_carresidue_REPORT.md`
- Round 696 s5 文档报告：`build/recon/round696/s5_docs696_REPORT.md`
- Round 697 palette-idx 归因/修复报告：`build/recon/round697/s4_paletteidx697_REPORT.md`
- Round 697 roster（name→driver id）证据报告：`build/recon/round697/s4_roster697_REPORT.md`
- Round 697 s5 文档报告：`build/recon/round697/s5_docs697_REPORT.md`
- Round 698 slot-216 plate-atlas roster 归因/修复报告：`build/recon/round698/s4_residue698_REPORT.md`
- Round 698 s5 文档报告：`build/recon/round698/s5_docs698_REPORT.md`
- Round 699 残余 29>16 draw-order 归因报告：`build/recon/round699/s4_residue699_REPORT.md`
- Round 700 retail 逐 road-block draw order 归因/修复报告：`build/recon/round700/s4_draworder700_REPORT.md`
- Round 700 s5 文档报告：`build/recon/round700/s5_docs700_REPORT.md`
