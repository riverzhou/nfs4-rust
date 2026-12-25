# 阶段 4 现状（v4 tick451 内存数值 gate）

更新：2026-12-25（Round 670 合并后；base `cf9bb804`，本文档单独提交）。口径：只比对内存顶点/管线字段，不用图片/MAE；present 报告单列（§4），不参与 gate 判定。`nfs4-align` 未改。交接见 [HANDOFF_2026-12-21_ROUND670.md](HANDOFF_2026-12-21_ROUND670.md)。

**一句话**：default gate（R505 oracle）顶层与 R669 相同：8 条 in-scope pipeline 中仍 **6 条 numeric PASS**（P327/P328/P447/P448/P537/P538）、**5 条 raw-bit PASS**（P327/P328/P448/P537/P538）、pending 仍 **P207/P208**；P447 raw **1470→1506/1536**（z/rhw 1506、uv 1536），P207 default composite 仍 **956/1008**（raw 2592→**2627**，sky 198→233）。**w2880 + hud_opponents** 下 P207 **composite 1008/1008 granted → numeric PASS**（raw **2826→2861/3024**，sky 198→233）：numeric PASS 7 条、pending 只剩 **P208**，raw-bit PASS 仍 5 条、raw-bit pending **P207/P447**。**run8 oracle（run8final_gate_v1）numeric 8/8、pending []**；raw-bit pending [P207,P208,P447]（P207 composite raw 2814，P208 317/318，P447 1470；该 gate 在 shadow66/p207raw 之前）。P208 最后 1 顶点：THRASH driver 不改写、clip pool 不去重；tri54 是 clip 层真混合体（u=…57d vs tri65/66 …57e）。`overall=stage4_v4_gate PARTIAL_NOT_READY`、`ready=false`，阶段 4 未收口。

## 1. tick451 v4 gate（Round 670 合并后）

- default：`build/recon/round670/lead_gate_truedefault.json`；trace `lead_actual_truedefault.bin`；state `lead_state_truedefault.json`（sim_tick 451、lap 1/2、position 8/8、countdown 0.953125 s）；gate log `lead_run_truedefault.gatelog`、运行 log `lead_run_truedefault.log`（overlay=`build/recon/agent_round507/p4_rival/v6d_state_overlay.json`）。
- W2880 + hud_opponents：`build/recon/round670/lead_gate_w2880.json`；trace `lead_actual_w2880.bin`（`lead_state_w2880.json` 同 tick451）；运行 log 记录 overlay=`build/recon/round666/tick451_state_overlay.json`（`hud_canvas_width=2880` + `hud_opponents` 8 行）；gate log `lead_run_w2880.gatelog`、运行 log `lead_run_w2880.log`。
- v4 oracle（R505，未改）：VB `build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin`，meta `build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl`。阈值逐字来自 `tools/memory_recon/stage4_dense_gate.py`（未放宽）；Round 665 的 layer-budget pairing tie-break 保留；**Round 670 未改 gate 阈值/配对/raw 判据**。
- 顶层列表（`missing_in_scope_pipelines=[]`、`out_of_scope_pipelines=[P551]`；两者均 `ready=false` / `stage4_v4_gate PARTIAL_NOT_READY`）：

| 配置 | numeric PASS | pending | raw-bit PASS | raw-bit pending |
|---|---|---|---|---|
| default（R505 oracle） | P327,P328,P447,P448,P537,P538 | P207,P208 | P327,P328,P448,P537,P538 | P447 |
| w2880 + hud_opponents | **P207**,P327,P328,P447,P448,P537,P538 | **P208** | P327,P328,P448,P537,P538 | **P207**,P447 |

default gate（R505 oracle）里 numeric PASS 的 6 条（W2880 的这 6 条逐字段相同）：

| pipeline | v4 draws/v/tris | matched tris | coverage / pair_bad | z/rhw/color/uv(1e-6) exact | raw-bit exact | numeric | raw-bit |
|---|---:|---:|---:|---|---:|---|---|
| P327 | 308 / 19665 / 6555 | 6555/6555 | 1.0 / 0 | 19665 / 19665 / 19665 / 19665 | 19665/19665 | PASS | PASS |
| P328 | 7 / 5415 / 1805 | 1805/1805 | 1.0 / 0 | 5415 / 5415 / 5415 / 5415 | 5415/5415 | PASS | PASS |
| P447 | 169 / 1536 / 512 | 512/512 | 1.0 / 0 | **1506 / 1506 / 1536 / 1536** | **1506/1536** | PASS | NOT_EXACT |
| P448 | 14 / 84 / 28 | 28/28 | 1.0 / 0 | 84 / 84 / 84 / 84 | 84/84 | PASS | PASS |
| P537 | 2 / 102 / 34 | 34/34 | 1.0 / 0 | 102 / 102 / 102 / 102 | 102/102 | PASS | PASS |
| P538 | 1 / 6 / 2 | 2/2 | 1.0 / 0 | 6 / 6 / 6 / 6 | 6/6 | PASS | PASS |

P327/P328/P448/P537/P538 的 `failed_checks=[]`、`z_abs_mean=max=0`、`rhw_abs_mean=max=0`；P537/P538 的 raw-bit 不含 x/y：x/y NDC exact 为 54/102、3/6（1–2 ULP 表示差）。P447 的 z/rhw 仍有容差内小数差（z mean 2.35e-8 / max 3.87e-6，rhw mean 2.95e-8 / max 4.83e-6，uv max 2.38e-7）；`MAPPED_FULL_NUMERIC_PASS` + raw `NOT_EXACT`。P447 归因见 §1.2，P207 见 §1.1，P208 见 §1.3。

### 1.1 P207 composite / sky（Round 670）

composite_full 口径（Round 668 起，未改）：P207 35 个 v4 draws / 3024 v / 1008 tris 按 RenderDoc draw 号分三块——hud_main 14d/2604v/868t、sky 20d/396v/132t、fade 1d/24v/8t；每块用同一 `full_candidate_stats()`（阈值/配对/raw 判据不变）；**当且仅当三块都 numeric PASS 且覆盖 1008/1008（matched_vertices 3024、三个 engine group hash 互异、无重无漏）**才 `numeric_gate_scope=composite_full` 并把 P207 计入 numeric_pass_pipelines。

| 配置 | hud_main | sky | fade | composite matched tris | composite matched v | composite raw exact | granted |
|---|---:|---:|---:|---:|---:|---:|---|
| default（R505 oracle） | 816/868 FAIL | **132/132 PASS** | 8/8 PASS | 956/1008 | 2868 | 2592→**2627**/2868 | false |
| **w2880 + hud_opponents** | **868/868 PASS** | **132/132 PASS** | 8/8 PASS | **1008/1008** | **3024** | 2826→**2861**/3024 | **true** |

- w2880 P207 subset 明细：hud_main 868/868、matched_vertices 2604，z/rhw/color/uv(1e-6)/raw 全 2604（raw-bit PASS）；sky 132/132、z 396、color 396、rhw **233/396**（mean 2.22e-10 / max 1.57e-9，阈值内）、uv(1e-6) **380/396**（abs max 5.275e-6）、raw **233/396** → numeric PASS / raw NOT_EXACT；fade 8/8、24 v 全字段 raw PASS。三块合计 raw 2604+233+24=**2861**/3024、`composite_scope_granted=true`、`not_granted_reasons=[]`；P207 条目 `status=MAPPED_COMPOSITE_FULL_NUMERIC_PASS`、`numeric_gate_scope=composite_full`、`raw_bit_exact_status=NOT_EXACT`。
- default P207：hud_main 仍 **816/868 FAIL**（matched_vertices 2448；color 2370、uv 2418、z 2448、rhw 2448、raw 2370、pair_bad 104）；sky **132/132 PASS**（rhw 233/396、uv 380/396、raw 233/396）；fade 8/8；composite **956/1008**（matched_vertices 2868、raw **2627/2868**）、`composite_scope_granted=false`、top-level pending 仍 `[P207,P208]`。
- **s4-p207raw 根因/改动（commit `1c59b9d5`→合并 `759a584e`）**：旧 `sky::strip_project` 只是数值近似；retail 是 `sub_4CA730 → sub_4CB1B0 → sub_4CA930 → sub_4CA9F0` 的 x87 pipeline。新 `sky::strip_builder_rows` 逐段复刻（f64 中间量 + f32 store 点）：`atan2(fh.x,fh.z)*0.159154958`（+0.5+0.22，`sub_4E99D0` 取小数）、`frndint` RC=truncate、`8*step+frac*step`、`v27=1200*6.283180236816406*0.0625`、tangent=`cross(-fh, up−fh)` 归一、`sub_4CA9F0` 的 x87 dot 与 `v19=f32(1/v15)`；upper/lower 用 17 点行 + retail record 序/三角 `(0,1,2),(0,2,3)`（lower 循环移位）、palette `v24=trunc(phase*16)=1`、UV seeds per record。新单测 `sky::tests::strip_builder_lattice_matches_tick451_raw_bits`。结果：未裁剪 lattice 点逐位对（upper 27/31、lower 28/31）；sky raw **198→233/396**、rhw 198→233、uv(1e-6) 338→380、z/color 396；w2880 P207 raw **2826→2861**、default **2592→2627**、run8 **2814→2849**，numeric 1008/1008 / run8 8/8 均无回归。
- 逐 draw（w2880）：draw1 upper rhw 29/69、draw3 lower 6/75、draws 4..11 panorama 0/54、后视镜 198/198 不变。未闭合：upper clipped 端点（unclipped 27 全对）；lower top 行应与 upper bottom 行逐位相同，但 `a2'=f32(-1200-cam.y)` 与 upper `a2'=f32(0-cam.y)` 差 9.5e-6 world-y、端点用 `v75+v79` vs `v75+step`（draw3 只有 6/75）；draws 4..11 仍是旧 `strip_project`（`sub_4CB810` 另有 `flt_7C8B20` 缩放等），54 个主视角顶点未动。
- 仍 caveat：W2880 的 `hud_canvas_width=2880` 只来自 env / overlay 字段（default 仍 3840，无 raw 853A98 证据）；`hud_opponents` 仍是 R505 专属。P551 是 fullscreen presentation blit，不在 primary HUD buffer，`UNTRACKED_NOT_COMPARED`、out of scope。

### 1.2 P447 FRD chunk6 + shadow strips（Round 670 shadow66）

- 合并后 gate：matched 512/512 tris、1536/1536 v、v4_only=engine_only=0、coverage 1.0、pair_bad 0、`MAPPED_FULL_NUMERIC_PASS`；z **1493→1506**、rhw **1473→1506**、color 1536、uv(1e-6) **1500→1536**、raw **1470→1506/1536**。按 v4 image 拆（gate 662/665 tie-break）：

| v4 image | 含义 | n | z | rhw | color | uv | raw |
|---|---|---:|---:|---:|---:|---:|---:|
| 6258 | slot1 边线 16×16 | 981 | 981 | 981 | 981 | 981 | 981 |
| 6288 | slot7 中心线 16×16 | 489 | 489 | 489 | 489 | 489 | 489 |
| 4120 | slot11 阴影 64×64 | 66 | **36** | **36** | 66 | **66** | **36** |
| 合计 | | 1536 | 1506 | 1506 | 1536 | 1536 | 1506 |

- image 4120 的 66 顶点 = 7 draw：**5 个 6v 单 quad 车影框**（30 顶点：z 0/30、rhw 0/30，uv/color 30/30）+ **2 个 18v strip**（36 顶点，本轮 z/rhw/color/uv 全 exact）。两条 strip（draw 456 racer2/node1071、draw 461 racer1/node1068）来自 TR.FRD chunk4 tex147 的 3 个连续半幅 quad 的 **FRD 原 f32 顶点**（世界 Y +0.075）；UV 以 racer 原点为锚，u 轴=racer basis right 的 xz 单位向量，v 轴=该向量 90° 旋转；tile 用 tick451 v4 拟合值（racer1 tu=1.9997990 tv=4.9476745；racer2 tu=2.0998473 tv=4.8559198）。改 `install_retail_shadows` + `retail_markings::shadow_strip_uv` / `HILLS_SHADOW_TILE_U/V`（commit `2a63b9be`→合并 `46152d65`）；新单测 `hills_shadow_strip_uv_is_racer_anchored_planar`。
- 余 **30** 顶点 = image 4120 的 5 个 64×64 单 quad 车影框，反编译 `sub_509BE0`→`sub_5099C0`：racer+0x90/94/98 读 FCE shadow 半宽/高/半长，local 四角 `(-w,-h,+L),(+w,-h,+L),(+w,-h,-L),(-w,-h,-L)` UV (0,0),(1,0),(1,1),(0,1)；`sub_54BB90` world=f32(x87 3-product)+racer.pos；`sub_4E9A50` 重写 y（M1=racer+0xA4 9 f32、P=racer+0xC8；`out=M1*(M1^T*d)`，`y=out.y+P.y`），再世界 Y +0.075、view 投影。Python 用 x87 精确 Fraction 复刻：z **19/20**、rhw **2–3/20** exact（engine 现为 0/20、0/20）；差 1 ULP 级，**未接进 engine**。
- 基线（Round 669 markfrd，`e7326dc1`）：HILLS TR.FRD chunk6 tex2048/2054 polygons（**2296**：1544 edge / 752 centre，texflags=0）保留在 TrackAssets；`build_frd_lines` 用 raw FRD f32 顶点、descriptor 序 (n1,n0,n3,n2)→index `[1,0,3,1,3,2]`、UV `off_5B036C` table 0x00、color `block.shading`；FRD markings active 时禁用 procedural window/strip-cull，`NFS4_FRD_MARKINGS=0` 回退；`static_frd_quads` 18579→20875（batch 679→681）。tex2053（46 个 chunk6 marking）不在 v4 P447 scope。

### 1.3 P208 最后 1 ULP（Round 670 s4-p208driver；无代码改动）

- run8final gate P208：matched 106/106、318 v、106 tris；z/color 318、rhw **317/318**（abs max 2.328e-10）、uv 318/318（abs max 4.768e-7）、raw **317/318** → numeric PASS / raw NOT_EXACT，仍 raw pending。default gate 的 P208 仍 `UNTRACKED_NOT_COMPARED`（best overlap 5/106）。
- **THRASH driver 不改写**：`_THRASH_drawtrifan@8`（retail vulkana `0x1001EC30`）→`sub_1003D310`→count=1 走 `sub_1003CAE0`（count≥2 的 T1 走 `sub_1003EF40`）；逐字段展开 40B：rhw/color/spec/u/v 直接拷贝，`u_pre=f32(u*rhw)`，x/y→NDC（double），z clamp；无跨顶点合并、缓存或字段改写。v4 tri54 的 `rhw=0x3b140d53`、`u=0x40d7c57d` 在 driver 拿到 Rvx 前已是这些位。
- **`sub_456C00` clip pool 不复用/不去重**：每次调用 `v77=0`；每个新交点占 `unk_67F3C8+36*v77`，写满 9 f32 后才挂 `dword_67F2B0`；无按几何 key 的查找/哈希/跨 call 复用。Unicorn 真零售 (6,4) T2 输出 `rhw=0x3b140d52,u=0x40d7c57e`（=引擎值），(6,5) T1 输出 `0x3b140d53,u=0x40d7c57e`（= v4 tri65/66）。
- **新发现**：v4 tri54 R 是 clip 结构层真混合体：y/rhw 同 (6,5) T1 的 R（`0x438ece6e`/`0x3b140d53`），u_pre 同 (6,4) T2 的 R（`0x3c7992ce` → u `0x40d7c57d`）；tri65/66 R 的 u=`0x40d7c57e`、u_pre=`0x3c7992d0`。318 顶点聚成 77 簇、72 个多成员簇，**4 簇组内 (rhw,u) 位模式不同**（v4 自己就不 dedupe）。FPCW 10 种、bounds ±ULP、flags 变体均给不出 v4 的 (y=6e,rhw=53,u_pre=ce,u=57d,v=99e)；单 ±1 ULP 能把 rhw 变 53 的 5 个输入都仍给 u_pre=cf/u=57e；两处 ULP 组合可命中却会破坏 tri65/66 的 v196 或 96 的 unclipped 见证，不能改 clipper。
- 仍需：同 run8 tick451 现场的 `sub_456C00` 入口 3×32B Rvx 逐位值 + flags，或中间 pool（`unk_67F3C8+36k` / `dword_67F2B0` / `byte_680F20`）/ 逐指令 trace。p208driver 无 commit（worktree 干净）。

### 1.4 run8 自身 state + oracle（Round 670 run8final）

- `run8final_gate_v1.json`：trace `run8final_actual_v1.bin`；v4 vb `build/recon/round666/s4_locator/run8/hud_buffers/primary_seq3720_tick451.bin`；meta `build/recon/round667/run8_oracle_meta.jsonl`；state overlay `run8_state_overlay_full.json`（= round668 base + `rival_primary_k` 7 floats + `hud_map_mode: 1`，sha `1bcd52ff…`；`hud_canvas_width=2880`、`hud_opponents` 8 行、`rival_extra_parts` 等沿用 base）；env `NFS4_CAPTURED_CLOUD_GRID_RUN8=1`，无 R505 的 `NFS4_CAPTURED_PRIMARY_K`。state `run8final_state_v1.json` 同 tick451、lap 1/2、position 8/8、countdown 0.953125 s。
- 顶层：**numeric PASS 8/8 = [P207,P208,P327,P328,P447,P448,P537,P538]、pending []**；raw PASS [P327,P328,P448,P537,P538]、raw pending [P207,P208,P447]；missing []、out [P551]；`ready=false` / `stage4_v4_gate PARTIAL_NOT_READY`（reason 只剩 raw）。
- 数值（run8final v1，shadow66/p207raw 合并前）：P327 6478/6478 tris、19434 v 全字段 raw PASS；P328 1754/1754、5262 v raw PASS（run8 K）；P448 28/28、84 v；P537 34/34、102 v；P538 2/2、6 v 均 raw PASS。P207 **composite 1008/1008 granted**、raw **2814/3024**（hud_main 2592/2604：12 顶点 = draw487 2 个 glyph quad 的 UV，run8 v4 `1:33.8?` vs engine journal `1:33.18` → lap-time text state、FFN640 glyph x=193 缺；sky 198/396；fade 24/24）。P208 317/318；P447 z 1493、rhw 1473、uv 1500、raw **1470**/1536（shadow66 前）。
- 合并后单专题 run8 gate（都基于 run8final overlay，不是合并总表）：p207raw → `run8p207raw_gate_p207raw2.json`：P207 sky raw 198→233、composite raw **2814→2849**，hud_main 2592/2604 不变；P447 仍 1493/1473/1500/1470。文件名带 p207raw 的 `run8final_gate_p207raw.json`（trace `run8final_actual_p207raw.bin`）实际只含 shadow66（P207 sky raw 仍 198）：P447 z/rhw **1493/1473→1506/1506** 但 uv 仍 **1500**/1536 → raw **仍 1470**。→ **run8 上 shadow66 的 UV 拟合没有生效（R505 拟合 tile 不直接适用 run8），run8 的 P447 raw 未到 1506**；也没有一份 run8 gate 同时含 shadow66 + p207raw。合并后 lead 只重跑了 default 与 w2880 两份（§1）；run8 的 8/8 结论引用 run8final v1。
- caveat：run8 的 `rival_primary_k`（per-run 标量，从 run8 v4 P328 两色簇反推，非 raw_ad4；paint→206 dark 公式 UNKNOWN）、`hud_map_mode=1`（retail HUD slot0 byte+0x4C→`sub_4DDF90` a3；mode 1 = small north-up）、`hud_opponents` 名字（v4 glyph UV 反解）、`rival_extra_parts` 都是 oracle-derived。

## 2. Round 670 变动摘要

| 项 | 结果 | 报告 / 工件（`build/recon/round670/`） |
|---|---|---|
| s4-run8final | 合并 overlay（round668 base + `rival_primary_k` + `hud_map_mode=1`）→ run8 **numeric 8/8、pending []**；raw PASS [P327,P328,P448,P537,P538]、raw pending [P207,P208,P447]；P207 composite 1008/1008 granted、raw 2814；P447 1470；P208 317/318。无代码改动。 | `run8final_gate_v1.json`、`run8final_actual_v1.bin`、`run8_state_overlay_full.json`、`s4_run8final_REPORT.md` |
| s4-shadow66 | P447 raw **1470→1506**（z 1506 / rhw 1506 / uv 1536 / color 1536）；slot11 两条 18v strip 36/36 raw exact；余 30 = 5 个单 quad 车影框（z 0/30、rhw 0/30）。FRD chunk4 tex147 原 f32 顶点 + 世界 Y 0.075 + racer-anchored UV；新单测 1 个。 | `s4_shadow66_REPORT.md`、`gate_shadow66.json`、`actual_shadow66.bin` |
| s4-p207raw | sky raw **198→233/396**、uv 338→380、rhw 198→233；P207 raw：w2880 **2826→2861**、default 2592→**2627**、run8 **2814→2849**；`strip_builder_rows` 复刻 `sub_4CA730/4CB1B0/4CA930/4CA9F0`；新单测 1 个。 | `s4_p207raw_REPORT.md`、`gate_p207raw_w2880.json`、`actual_p207raw_w2880.bin`、`run8p207raw_gate_p207raw2.json` |
| s4-p208driver | 无代码改动/无 commit；THRASH driver 逐字段拷贝不改写；`sub_456C00` pool 不复用/不去重；tri54 R 的 y/rhw 同 T1、u_pre 同 T2（真混合体）；仍 raw 317/318、numeric PASS。 | `s4_p208driver_REPORT.md`、`s4_p208driver_evidence.json` |
| s1-gap670 | **Stage1**：fields 543→**556**、covered 2815→**2860**、unknown 693→**648**、gaps 41→**35**、instance unknown 5460→**5100**。Racer 404→**417** fields、covered 2107→**2152/2772 (77.63%)**、unknown 665→**620**、gaps 34→**28**（13 字段/45 B：10 inferred + 3 verified padding）。 | `s1_gap670_REPORT.md`、`s1_gap670_quant.json`、`s1_gap670_gap_ledger_after_round670.json` |
| s4-statusdoc671 | `docs/STAGE4_STATUS.md` 刷到 Round 670 合并后（base `cf9bb804`）；只改这一份文档。报告在 `build/recon/round671/s4_statusdoc671_REPORT.md`（gitignored）。 | `build/recon/round671/s4_statusdoc671_REPORT.md` |

合并后的 landed commits：`d4dabbb3`（statusdoc670，Round 669 状态）、`2394e3ab`（gap670）、`46152d65`（shadow66）、`759a584e`（p207raw）、`5c8c9511`（merge fix）、`cf9bb804`（handoff）。p208driver / run8final 无代码改动、无 commit。Round 670 lead 校验（`lead_test_libs.log`，`cargo test -p nfs4-engine -p nfs4-assets -p nfs4-gfx -p nfs4-memory --lib`）：**383 passed / 1 ignored / 0 failed**（44+257+23+59，较 Round 669 +2）；`lead_build_nfs4.log` 构建成功；handoff 记录 `dump_state --check` 两个 golden OK、inventory **verified 5618 / partial 0**、policy/doc links OK；s1-gap670 自检 30/30、unittest 128 OK (8 skipped)。merge fix `5c8c9511`：gap670 yaml 的 i16 → 新增 `FieldType::I16`（symbols.rs enum + size 2；extract.rs i16 序列化）。

## 3. 多帧复核（Round 666 `s4-multi666`；Round 667–670 未重跑）

| tick | P327 numeric/raw | P327 matched tris | P328 numeric/raw | P328 matched tris |
|---:|---|---:|---|---:|
| 451, 453, 459, 460, 461, 462 | PASS / PASS | 6555/6555（19665/19665 v） | PASS / PASS | 1805/1805（5415/5415 v） |

6/6 tick 的 z/rhw/color/uv/raw 全 exact、`failed_checks=[]`、`z_abs_max=rhw_abs_max=0`；P537/P538 也是 6/6 numeric+raw PASS。该运行 base `6c1d9296`（早于 minimapw/textorder 合并），HUD width 默认 3840，因此其中 P207 为旧 518/868，不当作本轮 default gate 的 P207 数字。6 个 tick 的 v4 buffer 来自同一张 R505 capture，只有 tick451 有 RenderDoc meta（其余 5 个 tick 沿用 tick451 的 draw 列表）。工件：`build/recon/round666/s4_frames/s4_multi666_results.json`、`gate_tick*.json`、`s4_multi666_REPORT.md`。

## 4. Present 报告（report-only，不是阶段 4 验收）

Round 667–670 未重跑；仍为 Round 664 的 `build/recon/round664/s4_present2_REPORT.md`。oracle `build/recon/journals/pairfinal.rdc_4k.png` 是旧 `nfs4-thrash` replay 的 present 图，**不是 retail 真值**；不用于调参或 gate。

| 对比 | RGB MAE (8-bit) | PSNR RGB | diff px / % | max |
|---|---:|---:|---:|---:|
| **(A) 默认 state 4K vs pairfinal**（主结果） | **0.004764500** | 56.901990 dB | 18,866 / 0.227455% | 106 |
| **(B) truedefault tick451 4K vs tick451 retail PNG** | **1.259704499** | 29.526925 dB | 889,312 / 10.721836% | 255 |

- (A) RGBA MAE 0.003573375、alpha-only diff 0；HUD MAE **0.000800** / err share **3.32%**、scene 0.006903 / 93.20%、sky 0.001044 / 3.48%。
- Round663 的 3.976645 / 17.513% 作废（worktree 找不到 snapshot 纹理而静默 fallback HUD）；(B) 的 1.2597 是 tick451 与 pairfinal 快照的 state 差异，不是验证通过。
- legacy `scripts/check_stage4_dense.sh --mode target` 打印 PASS 是读 2026-12-20 的旧 `build/recon/dense_audit_results.json`（round308 旧 dump），不等于当前 HEAD 重新数值通过。现代 v4 gate 见 §1。

## 5. 阶段 1（s1-gap670 合并后）

| 项 | Round 663 | Round 664 | Round 666 | Round 667 | Round 668 | Round 669 | Round 670（当前） |
|---|---:|---:|---:|---:|---:|---:|---:|
| fields | 382 | 412 | 480 | 492 | 526 | 543 | **556** |
| covered B | 2069 | 2177 | 2472 | 2511 | 2699 | 2815 | **2860** |
| unknown B | 1439 | 1331 | 1036 | 997 | 809 | 693 | **648** |
| gaps | 43 | 48 | 44 | 44 | 43 | 41 | **35** |
| instance unknown B | 11416 | 10552 | 8204 | 7892 | 6388 | 5460 | **5100** |

Racer 子集：**417 fields**、covered **2152/2772 = 77.63%**、unknown **620**、gaps **28**。本轮 Racer +13 字段 / 45 B（10 inferred + 3 verified padding）：`racer_state_flags` (0x5A8)、`racer_event_flags` (0x5AC)、`respawn_counter` (0x2A8)、`ai_group_candidate_racer_ptr` (0x6E8)、`ai_target_node_offset` (0x7FC)、`mirror_part_effect_flag_0_3`..`mirror_part_effect_flag_16_19`（5×u8x4，0xA84..0xA98）、3 个 verified padding `ai_target_node_offset_align_pad` (0x7FE)、`ai_special_state_align_pad` (0x82C)、`wrong_way_align_pad` (0xA07)。余下最大 Racer gap：`0x774..0x7F8` (132 B)、`0x23C..0x2A4` (104 B)、`0x67C..0x6B0` (52 B)、`0xA98..0xAC4` (44 B)。Round663 的 4 个 capture campaign（C664-A..D，基于 43-gap ledger）尚未按 Round664–670 的 48/44/44/43/41/35-gap ledger 重算，仍见 `build/recon/round664/s1_captureplan_REPORT.md`。

## 6. 复现与工件

```bash
# Round 670 合并后 default gate（pending 未清，exit 1 是预期）
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round670/lead_actual_truedefault.bin \
  --v4-vb build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin \
  --meta build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl \
  --out-json build/recon/round671/gate_summary_repro.json

# w2880 + hud_opponents：同命令，--trace 换 build/recon/round670/lead_actual_w2880.bin
# （trace 由 overlay build/recon/round666/tick451_state_overlay.json 产生，见 lead_run_w2880.log）

# run8 oracle（run8final_gate_v1：合并 overlay，run8 vb + run8 meta）
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round670/run8final_actual_v1.bin \
  --v4-vb build/recon/round666/s4_locator/run8/hud_buffers/primary_seq3720_tick451.bin \
  --meta build/recon/round667/run8_oracle_meta.jsonl \
  --out-json build/recon/round671/gate_run8final_repro.json

# s4-p207raw w2880（R505 oracle）；run8 版换 run8 vb/meta + run8p207raw_p207raw2.bin
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round670/actual_p207raw_w2880.bin \
  --v4-vb build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin \
  --meta build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl \
  --out-json build/recon/round671/gate_p207raw_repro.json

# s4-shadow66 default（R505 oracle）；run8 版用 run8final_actual_p207raw.bin + run8 vb/meta
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round670/actual_shadow66.bin \
  --v4-vb build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin \
  --meta build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl \
  --out-json build/recon/round671/gate_shadow66_repro.json

python scripts/check_doc_links.py
```

- gate 工件（`build/recon/round670/`）：`lead_gate_truedefault.json`、`lead_gate_w2880.json`、`lead_run_truedefault.gatelog` / `.log`、`lead_run_w2880.gatelog` / `.log`、`lead_actual_truedefault.bin`、`lead_actual_w2880.bin`、`lead_state_truedefault.json`、`lead_state_w2880.json`、`lead_test_libs.log`、`lead_build_nfs4.log`；shadow66：`gate_shadow66.json`、`actual_shadow66.bin`；p207raw：`gate_p207raw_w2880.json`、`actual_p207raw_w2880.bin`、`run8p207raw_gate_p207raw2.json`、`run8p207raw_p207raw2.bin`；run8final：`run8final_gate_v1.json`、`run8final_actual_v1.bin`、`run8_state_overlay_full.json`、`run8final_state_v1.json`；p208：`s4_p208driver_evidence.json`。
- 各专题：`s4_run8final_REPORT.md`、`s4_shadow66_REPORT.md`、`s4_p207raw_REPORT.md`、`s4_p208driver_REPORT.md`、`s1_gap670_REPORT.md`（+ 同名证据/quant/ledger）。本文件的报告：`build/recon/round671/s4_statusdoc671_REPORT.md`。
- `build/` 被 gitignore，不提交。

## 7. 未闭环

- `ready=false`：default pending P207/P208（numeric 6/8）；w2880 pending 只剩 P208（numeric 7/8），但 raw-bit pending P207/P447；run8 run8final numeric 8/8、pending [] 但 raw pending P207/P208/P447 → 三份都是 `PARTIAL_NOT_READY`。
- **P207**：w2880 numeric PASS（composite **1008/1008 granted**），raw NOT_EXACT **2861/3024**（hud_main 2604/2604；sky 233/396；fade 24/24）。default hud_main 仍 **816/868 FAIL** → composite **956/1008**、raw **2627/2868**、未 grant（pending P207）。run8final composite raw 2814（hud_main 2592/2604 含 12 个 lap-time 文字 UV；sky 198），p207raw 后 run8 2849（sky 233）。sky 余 163：upper clipped 端点、lower top 行、panorama 54。w2880 的 width / hud_opponents 仍是 overlay/env 派生；P551 out-of-scope。
- **P208**：run8 numeric PASS 106/106，raw **317/318**（1 顶点 1 ULP，rhw `0x3b140d52` vs `0x3b140d53`）；THRASH driver 不改写、pool 不去重，tri54 是 y/rhw=T1、u_pre=T2 的 clip 层真混合；需同 run8 tick451 的 `sub_456C00` 入口 Rvx / pool 现场 / 逐指令 trace。default gate 仍 `UNTRACKED_NOT_COMPARED`（best overlap 5/106）。
- **P447**：R505 default/w2880 numeric PASS；raw **1506/1536**，余 30 全 slot11 image 4120 的 5 个单 quad 车影框（z 0/30、rhw 0/30）；反编译 54BB90+4E9A50+world-Y 0.075 的 Python 复刻到 z 19/20、rhw 2–3/20，尚未接入。**run8 上 shadow66 只改善 z/rhw 到 1506；uv 仍 1500/1536 → raw 仍 1470**（`run8final_gate_p207raw.json`；R505 拟合 tile 不直接适用 run8）。
- **P328**：run8 numeric PASS + raw PASS（run8final：5262/5262 v），K 是 run8 v4 颜色反推的 per-run state（paint→206 公式仍 UNKNOWN）；default gate 的 P328 raw PASS 保持（R505 K）。
- **run8 state** 仍部分 oracle-derived（`rival_primary_k`、`hud_opponents`、`hud_map_mode`、`rival_extra_parts`）；合并后没有一份同时含 shadow66 + p207raw 的 run8 gate。
- 阶段 1：**35 gap**（Racer 28），最大 `0x774..0x7F8` 132 B；`0xA98..0xAC4` 44 B 仍 unknown。
- 阶段 4 exit / 阶段 5 未开始。
