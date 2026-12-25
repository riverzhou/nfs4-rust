# 阶段 4 现状（v4 tick451 内存数值 gate）

更新：2026-12-25（Round 668 合并后；base `bf3c0d26`，本文档单独提交）。口径：只比对内存顶点/管线字段，不用图片/MAE；present 报告单列（§4），不参与 gate 判定。`nfs4-align` 未改。交接见 [HANDOFF_2026-12-21_ROUND668.md](HANDOFF_2026-12-21_ROUND668.md)。

**一句话**：default gate（R505 oracle）顶层与 R667 相同：8 条 in-scope pipeline 中仍 **6 条 numeric PASS**（P327/P328/P447/P448/P537/P538）、**5 条 raw-bit PASS**（P327/P328/P448/P537/P538）、pending 仍 **P207/P208**。Round 668 在 **run8 自己的 tick451 state overlay + run8 oracle** 上得到 **numeric PASS 7/8**（P208/P327/P328/P447/P448/P537/P538，pending 只剩 P207；raw-bit PASS 仍 P327/P448/P537/P538）；P208 raw rhw **284→317/318**；P207 天空 **121→130/132**、P207 **composite**（W2880+hud_opponents）**1006/1008**（default 954/1008；`composite_scope_granted=false`，差 2 sky tris）；P447 marking producer 定位为 **HILLS TR.FRD chunk6 静态多边形**（只定位，engine 未改）。`overall=stage4_v4_gate PARTIAL_NOT_READY`、`ready=false`，阶段 4 未收口。

## 1. tick451 v4 gate（Round 668 合并后）

- default：`build/recon/round668/lead_gate_truedefault.json`；trace `lead_actual_truedefault.bin`（`lead_state_truedefault.json`：sim_tick 451、lap 1/2、position 8/8、countdown 0.953125 s）；gate log `lead_run_truedefault.gatelog`、运行 log `lead_run_truedefault.log`（overlay=`build/recon/agent_round507/p4_rival/v6d_state_overlay.json`）。
- W2880 + hud_opponents：`build/recon/round668/lead_gate_w2880.json`；trace `lead_actual_w2880.bin`（`lead_state_w2880.json` 同 tick451）；运行 log 记录 overlay=`build/recon/round666/tick451_state_overlay.json`（`hud_canvas_width=2880` + `hud_opponents` 8 行）；gate log `lead_run_w2880.gatelog`、运行 log `lead_run_w2880.log`。
- v4 oracle（R505，未改）：VB `build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin`，meta `build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl`。阈值逐字来自 `tools/memory_recon/stage4_dense_gate.py`（未放宽）；Round 665 的 layer-budget pairing tie-break 保留；**Round 668 未改 gate 阈值/配对/raw 判据**，只新增 P207 composite scope（§1.2）。
- default 顶层：numeric PASS=`[P327,P328,P447,P448,P537,P538]`、raw-bit PASS=`[P327,P328,P448,P537,P538]`、pending=`[P207,P208]`、raw-bit pending=`[P447]`、missing=`[]`、out_of_scope=`[P551]`。W2880 gate 的 raw-bit PASS 多出 P207（`[P207,P327,P328,P448,P537,P538]`），numeric / pending / raw-bit pending 列表不变。P208 default best-overlap 仍 5/106（4.72%，`UNTRACKED_NOT_COMPARED`），P447 仍 343/1536 raw。Round 668 default 的 P327/P328/P447 等数值与 R667 相同。
- **run8 自身 state + run8 oracle gate（Round 668 新）**：`build/recon/round668/run8state_gate_v3.json`（log `run8state_run_v3.log`）。inputs：trace `run8state_actual_v3.bin`、VB `build/recon/round666/s4_locator/run8/hud_buffers/primary_seq3720_tick451.bin`、meta `build/recon/round667/run8_oracle_meta.jsonl`；state overlay `build/recon/round668/run8_state_overlay.json` + env `NFS4_CAPTURED_CLOUD_GRID_RUN8=1`。顶层：numeric PASS=`[P208,P327,P328,P447,P448,P537,P538]`、pending=`[P207]`、raw-bit PASS=`[P327,P448,P537,P538]`、raw-bit pending=`[P208,P328,P447]`。

default gate（R505 oracle）里 numeric PASS 的 6 条：

| pipeline | v4 draws/v/tris | matched tris | coverage / pair_bad | z/rhw/color/uv exact | raw-bit exact | numeric | raw-bit |
|---|---:|---:|---:|---|---:|---|---|
| P327 | 308 / 19665 / 6555 | 6555/6555 | 1.0 / 0 | 19665 / 19665 / 19665 / 19665 | 19665/19665 | PASS | PASS |
| P328 | 7 / 5415 / 1805 | 1805/1805 | 1.0 / 0 | 5415 / 5415 / 5415 / 5415 | 5415/5415 | PASS | PASS |
| P447 | 169 / 1536 / 512 | 512/512 | 1.0 / 0 | 1392 / 346 / 1536 / 1481 | 343/1536 | PASS | NOT_EXACT |
| P448 | 14 / 84 / 28 | 28/28 | 1.0 / 0 | 84 / 84 / 84 / 84 | 84/84 | PASS | PASS |
| P537 | 2 / 102 / 34 | 34/34 | 1.0 / 0 | 102 / 102 / 102 / 102 | 102/102 | PASS | PASS |
| P538 | 1 / 6 / 2 | 2/2 | 1.0 / 0 | 6 / 6 / 6 / 6 | 6/6 | PASS | PASS |

P327/P328/P448/P537/P538 的 `failed_checks=[]`、`z_abs_mean=max=0`、`rhw_abs_mean=max=0`。P537/P538 的 raw-bit 不含 x/y：x/y NDC exact 为 54/102、3/6（1–2 ULP 表示差）。P447 归因见 §1.3。

### 1.1 run8 自身 state + oracle（Round 668）

overlay `run8_state_overlay.json` 来自 run8 `frida_same_run.json` fullSnapshots **seq3720 tick451**：8 racer `pos`+`raw_ad4`、camera、`captured_tick 451` / `start_tick 512`、`hud_canvas_width=2880`、`hud_opponents` 8 行（rank/paint_hsv 来自 raw_ad4；names 从 run8 自己 v4 draw487 glyph UV 反解）、`rival_extra_parts`（7 段）、`v6d_models`。`crates/nfs4/src/main.rs` 只新增读取 overlay 的可选 `rival_extra_parts`（commit `3ff2f6de`；旧 overlay 行为不变）。

| pipeline | v4 draws/v/tris | matched tris | matched v | z exact | rhw exact | color exact | uv exact | raw exact | numeric | raw-bit |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| P327 | 308 / 19434 / 6478 | 6478/6478 | 19434 | 19434 | 19434 | 19434 | 19434 | 19434 | PASS | PASS |
| P328 | 7 / 5262 / 1754 | 1754/1754 | 5262 | 5262 | 5262 | **1353** | 5262 | 1353 | PASS | NOT_EXACT |
| P447 | 169 / 1536 / 512 | 512/512 | 1536 | 1392 | 346 | 1536 | 1481 | 343 | PASS | NOT_EXACT |
| P448 | 14 / 84 / 28 | 28/28 | 84 | 84 | 84 | 84 | 84 | 84 | PASS | PASS |
| P537 | 2 / 102 / 34 | 34/34 | 102 | 102 | 102 | 102 | 102 | 102 | PASS | PASS |
| P538 | 1 / 6 / 2 | 2/2 | 6 | 6 | 6 | 6 | 6 | 6 | PASS | PASS |
| P208 | 2 / 318 / 106 | 106/106 | 318 | 318 | 284 | 318 | 316 | 284 | PASS | NOT_EXACT |

- `run8state_gate_v3.json` 的 P208 是 p208bits 之前的结果（raw 284/318）。P208 在 `gate_run8_tick451.json`（trace `actual_p208bits.bin`，同一 run8 oracle，但 engine 用 R505 state overlay）重测：numeric PASS 106/106（matched 106/106、coverage 1.0、pair_bad 0、`failed_checks=[]`），v4 2 draws/318v/106t vs engine 59 draws/318v/106t（`counts_equal=False`）；**rhw 317/318**（abs mean 7.32e-13 / max 2.33e-10）、uv 318/318（max 4.77e-7）、z/color 318、spec 315/318（flags=4 bit3 clear → raw 忽略）；raw **317/318 NOT_EXACT**。该 gate 其余 pipeline 的 FAIL 是 R505-state engine 对 run8 v4 的跨 run 差异，不作对齐结论；7/8 的结论看 `run8state_gate_v3.json`。
- P208 余下 1 顶点：x=3840 边界同一几何点被两次相反方向裁剪，cell(6,5) T1 给 `0x3b140d53`、cell(6,4) T2 给 `0x3b140d52`（Δ2.33e-10，NDC y≈−0.73554）；需中间 vertex pool dump。三项修复：`sub_4CA9F0` 的 x87 dot → `f32(exact dot)`（253→278）；cloud 走 retail screen clipper `sub_456C00`（278→284）；sky focal 用 f64 公式（284→317，uv 316→318）。
- P328 raw 差在 **color 1353/5262**（z/rhw/uv/spec 全 5262）：run8 的 per-rival 车漆系数 `PRIMARY_K` / paint→rgb 公式不在 `raw_ad4` 显式字段里（R505 的 K 不适用）。P447 raw 343 与 R505 基线相同。P327/P448/P537/P538 raw 满分。
- run8 上的 **P207**：hud_main_subset **578/868**（14d/2604v；v4only=engonly=290、matched_vertices 1734、color/z/rhw 1734、uv 1722、raw 1722）。只剩 minimap 几何：draw477 route ribbon+finish bar 274/310 tris、draw478 8 个 marker 的 16 tris 全不匹配（draw487 文字 402/402 ✓）。run8 的 route/marker 几何 = R505 几何在 design 坐标再旋转 θ5=124.39857°（affine 残差 1e-7 / 4e-8，θ5=vroad node1065 heading）；**这个 map-view heading 不在 F12 dump 里（UNKNOWN）**，不能拿 v4 拟合角当 state 写死。

### 1.2 P207 subset / composite（Round 668）

P207 `hud_main_subset` A/B（均为 14 draws / 2604 v / 868 tri）：

| 配置 | matched tris | v4_only / engine_only | matched vertices | color / uv / z / rhw / raw exact | numeric / raw | scope |
|---|---:|---:|---:|---|---|---|
| default（`lead_gate_truedefault.json`） | 816/868 | 52 / 52 | 2448 | 2370 / 2418 / 2448 / 2448 / 2370 | FAIL / NOT_EXACT | `hud_main_subset` |
| **W2880 + hud_opponents**（`lead_gate_w2880.json`） | **868/868** | 0 / 0 | 2604 | 2604 / 2604 / 2604 / 2604 / 2604 | **PASS / PASS** | `hud_main_subset` |

- **composite_full（Round 668 新）**：P207 35 v4 draws 按 RenderDoc draw 号分三块——hud_main 14d/2604v/868t、sky 20d/396v/132t、fade 1d/24v/8t——每块用同一 `full_candidate_stats()`（阈值/配对/raw 判据不变）；**当且仅当三块都 numeric PASS 且覆盖 1008/1008（35d/3024v 无重无漏、三 engine group hash 互异）**才 `numeric_gate_scope=composite_full` 并把 P207 计入 numeric_pass_pipelines。**本轮 `composite_scope_granted=false`**：default composite **954/1008**（816 + 130 + 8）、W2880+hud_opponents **1006/1008**（868 + 130 + 8；matched_vertices 3018、raw 2826/3018 NOT_EXACT）。只诊断的 what-if 闭掉 11 sky tris → composite granted（1008/1008，raw 2859/3024 NOT_EXACT）。
- 天空 Round 668 `s4-sky11`：**121→130/132**（main 55→64/66、mirror 66/66、lower 25/25、panorama 18/18、upper 21/23）。根因是 `sub_456C00` 裁剪循环的顶点序：`cur=[n-1,0,1,…]`、`prev=[0,1,…,n-1]`（非 canonical S-H），每过一个 active 平面输出循环右移 1 → fan pivot/对角线不同；平面顺序 bit4 ymax → bit8 ymin → bit1 xmin → bit2 xmax。改 lower/panorama 用 retail clip，upper 保留 canonical S-H。sky subset 现在 130/132（matched_vertices 390、z/color 390、rhw 198、uv 333、raw 198）；**余 2 = v4 draw1 tri0/tri1**（upper quad0 的 6v clipped polygon 对角线）。未做 winding hack。
- W2880 gate：`P207.status=MAPPED_SUBSET_NUMERIC_PASS`、`coverage_agreement=1.0`、`pair_bad=0`；但 `numeric_gate_scope=hud_main_subset`，top-level `numeric_pass_pipelines` 仍不含 P207（composite 未 grant），`ready=false` 不变。W2880 的 `hud_canvas_width=2880` 仍只来自 env / overlay 字段（default 仍 3840，无 raw 853A98 证据），`hud_opponents` 仍是 R505 专属。`P551`：fullscreen presentation blit，不在 primary HUD buffer，`UNTRACKED_NOT_COMPARED`、out of scope。

### 1.3 P447 raw-bit 与 producer（Round 668 markcaller2）

- 合并后 gate：`MAPPED_FULL_NUMERIC_PASS` + raw `NOT_EXACT`；raw-all exact **343/1536**（color 1536、z 1392、rhw 346、uv 1481；与 R505/R667 相同）。根因仍是 marking 世界坐标：旧实现用 `retail_road::row_center` 二阶差分拟合 + `0.25*forward + 0.025` lift，80 个未裁剪 slot7 quad 的反投影误差中位 34.8 µm / max 80.1 µm → rhw ±1–5 ULP。
- Round 668 `s4-markcaller2` 找到 **producer**：不是过程式生成器，而是 **HILLS TR.FRD chunk6 静态多边形**。唯一一次受控 launch（117,803 hits 按 flush chain 归类）：4098=45,217 全部、4104=22,699 全部、4108、4289 主要来自 `sub_437770 → sub_435A30(510CD0) → sub_46C970 → sub_46C900 → sub_46AFA0`；`sub_437770` 在 `v50==4` 时调 `sub_434690(v44, layer=6)`。FRD chunk6 的 texture：2048 有 1544 个、2054 有 752 个、2053 有 46 个；`sub_434690` 把 texture 映射 `&unk_64F9D0 + 12*texture`：2048 → lin0 record `0x6559D0` → handle `0x1002`=4098，2054 → lin6 record `0x655A18` → handle `0x1008`=4104。**row 基点/半宽没有运行时公式，已在 FRD 顶点坐标里。**
- 数值：block0 chunk6 24 个 marking quad 与 round316/664 拟合公式 24/24 ≤8.4e-5 世界米（全轨 2296 中 248 <2e-4）。**建议 P447 改读 FRD chunk6 tex2048/2054 顶点，别再用拟合公式（本轮未改 engine）**。probe 工具修 `nodeReadErrors` bug；510B60 allocator 支线不是 target builder。

## 2. Round 668 变动摘要

| 项 | 结果 | 报告 / 工件（`build/recon/round668/`） |
|---|---|---|
| s4-run8state | **run8 自己的 state overlay → run8 oracle gate 7/8 numeric PASS**（pending 仅 P207；P327 6478/6478、19434/19434 全字段 exact+raw PASS；P328 1754/1754 numeric PASS、color 1353/5262；P447 512/512；P448/P537/P538 不变；P208 raw 284/318）；P207 subset 578/868，只差 minimap map-view heading（θ5=124.39857°）。overlay 踩 `hud_canvas_width=2880`、`hud_opponents`、`rival_extra_parts`、v6d models。 | `s4_run8state_REPORT.md`、`run8_state_overlay.json`、`run8state_gate_v3.json`、`run8state_actual_v3.bin`、`run8_state_overlay_evidence.json`、`p207_minimap_state_evidence.json` |
| s4-sky11 | **sky 121→130/132**（main 64/66、mirror 66/66、lower 25/25、pano 18/18、upper 21/23）；retail `sub_456C00` 顶点遍历序修 lower/panorama；余 2 = upper quad0（v4 draw1 tri0/tri1）的对角线。composite 1006/1008、`composite_scope_granted=false`。 | `s4_sky11_REPORT.md`、`gate_sky11_w2880.json`、`actual_sky11_w2880.bin`、`gate_sky11_run8.json` |
| s4-p208bits | **P208 run8 raw 253→317/318**（rhw 317/318、uv 318/318、z/color 318、spec 315/318，raw NOT_EXACT 只差 1 个顶点 1 ULP）。三项：`sub_4CA9F0` x87 dot → f32(exact dot)；cloud 走 `sub_456C00` retail screen clipper；sky focal f64 公式（sub_453F10，0x44b4da6e）。numeric PASS 106/106 不变。 | `s4_p208bits_REPORT.md`、`gate_run8_tick451.json`、`actual_p208bits.bin`、`final_mismatch.json` |
| s4-composite | **P207 composite_full scope**（hud_main+sky+fade 分块，同一 `full_candidate_stats`，不放松阈值）：该提交首测 997/1008（sky 121）；与 s4-sky11 合并后 **1006/1008、granted=false**；what-if 闭掉 11 sky tris → granted、raw 2859/3024 NOT_EXACT。其它 pipeline 字段不变。 | `s4_composite_REPORT.md`、`composite_gate_lead.json`、`composite_whatif_sky_closed.json` |
| s4-markcaller2 | **P447 marking = FRD chunk6 静态多边形**（117,803 hits flush chain、texture 2048/2054 → handle 4098/4104、434690 layer6）；block0 24 quad 与拟合公式 ≤8.4e-5 m；建议 engine 改读 FRD chunk6（未改）。 | `s4_markcaller2_REPORT.md`、`markcaller/`、`markcaller2_analyze_stdout.txt`、`frd_mark_verify.json` |
| s1-gap668 | **Stage1**：fields **492→526**、covered **2511→2699**、unknown **997→809**、gaps **44→43**、instance unknown **7892→6388**。Racer `0x900..0x9BC` **34 字段 / 188 B**（respawn_timer、detail_lod_state、visibility_score、near_camera_road_block、shake、spinout、partner render、body pose、slip angle、wheel phase/contact height、fx_phase 等，全 inferred）；Racer 353→**387** fields、1803→**1991**/2772 (71.83%)、unknown 969→**781**、gaps 37→**36**。 | `s1_gap668_REPORT.md`、`s1_gap668_quant.json`、`s1_gap668_gap_ledger_after_round668.json` |
| 合并后 merge fixes | `616b8520`：sky11 与 p208bits 同名 `cloud_clip_triangle_retail` → sky11 的改名 `cloud_clip_triangle_retail_cloudvert`（调用同步）；`FieldType::F32x9`（`symbols.rs` enum + size 36、`extract.rs` 9×f32）。`dd8f8d5f`：gstate golden `fx_phase`/`fx_phase_tick` racers1-7 **467→451**（dump truth，test 同步）。 | `git show 616b8520` / `dd8f8d5f` |

Round 668 lead 校验（`lead_test_libs.log`，`cargo test -p nfs4-engine -p nfs4-assets -p nfs4-gfx -p nfs4-memory --lib`）：**378 passed / 1 ignored / 0 failed**；`lead_build_nfs4.log` 构建成功；handoff 记 `dump_state --check` 两个 golden OK、python memory_recon unittest 122 OK、inventory verified 5618 / partial 0；policy / doc links OK。

## 3. 多帧复核（Round 666 `s4-multi666`；Round 667/668 未重跑）

| tick | P327 numeric/raw | P327 matched tris | P328 numeric/raw | P328 matched tris |
|---:|---|---:|---|---:|
| 451, 453, 459, 460, 461, 462 | PASS / PASS | 6555/6555（19665/19665 v） | PASS / PASS | 1805/1805（5415/5415 v） |

6/6 tick 的 z/rhw/color/uv/raw 全 exact、`failed_checks=[]`、`z_abs_max=rhw_abs_max=0`；P537/P538 也是 6/6 numeric+raw PASS。该运行 base `6c1d9296`（早于 minimapw/textorder 合并），HUD width 默认 3840，因此其中 P207 为旧 518/868，不当作本轮 default gate 的 P207 数字。6 个 tick 的 v4 buffer 来自同一张 R505 capture，只有 tick451 有 RenderDoc meta（其余 5 个 tick 沿用 tick451 的 draw 列表）。工件：`build/recon/round666/s4_frames/s4_multi666_results.json`、`gate_tick*.json`、`s4_multi666_REPORT.md`。

## 4. Present 报告（report-only，不是阶段 4 验收）

Round 667/668 未重跑；仍为 Round 664 的 `build/recon/round664/s4_present2_REPORT.md`。oracle `build/recon/journals/pairfinal.rdc_4k.png` 是旧 `nfs4-thrash` replay 的 present 图，**不是 retail 真值**；不用于调参或 gate。

| 对比 | RGB MAE (8-bit) | PSNR RGB | diff px / % | max |
|---|---:|---:|---:|---:|
| **(A) 默认 state 4K vs pairfinal**（主结果） | **0.004764500** | 56.901990 dB | 18,866 / 0.227455% | 106 |
| **(B) truedefault tick451 4K vs tick451 retail PNG** | **1.259704499** | 29.526925 dB | 889,312 / 10.721836% | 255 |

- (A) RGBA MAE 0.003573375、alpha-only diff 0；HUD MAE **0.000800** / err share **3.32%**、scene 0.006903 / 93.20%、sky 0.001044 / 3.48%。
- Round663 的 3.976645 / 17.513% 作废（worktree 找不到 snapshot 纹理而静默 fallback HUD）；(B) 的 1.2597 是 tick451 与 pairfinal 快照的 state 差异，不是验证通过。
- legacy `scripts/check_stage4_dense.sh --mode target` 打印 PASS 是读 2026-12-20 的旧 `build/recon/dense_audit_results.json`（round308 旧 dump），不等于当前 HEAD 重新数值通过。现代 v4 gate 见 §1。

## 5. 阶段 1（s1-gap668 合并后）

| 项 | Round 663 | Round 664 | Round 666 | Round 667 | Round 668（当前） |
|---|---:|---:|---:|---:|---:|
| fields | 382 | 412 | 480 | 492 | **526** |
| covered B | 2069 | 2177 | 2472 | 2511 | **2699** |
| unknown B | 1439 | 1331 | 1036 | 997 | **809** |
| gaps | 43 | 48 | 44 | 44 | **43** |
| instance unknown B | 11416 | 10552 | 8204 | 7892 | **6388** |

Racer 子集：**387 fields**、covered **1991/2772 = 71.83%**、unknown 781、gaps 36（本轮 34 字段 188 B 见 §2 s1-gap668）。余下最大 Racer gap：`0x774..0x7F8` (132 B)、`0x23C..0x2A4` (104 B)、`0xA6C..0xAD4` (104 B)；`0xA07` 1 B 仍未知。Round663 的 4 个 capture campaign（C664-A..D，基于 43-gap ledger）尚未按 Round664/666/667/668 的 48/44/44/43-gap ledger 重算，仍见 `build/recon/round664/s1_captureplan_REPORT.md`。

## 6. 复现与工件

```bash
# Round668 合并后 default gate（pending 未清，exit 1 是预期）
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round668/lead_actual_truedefault.bin \
  --v4-vb build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin \
  --meta build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl \
  --out-json build/recon/round669/gate_summary_repro.json

# W2880 + hud_opponents：同命令，--trace 换 build/recon/round668/lead_actual_w2880.bin
# （trace 由 overlay build/recon/round666/tick451_state_overlay.json 产生，见 lead_run_w2880.log）

# run8 自身 state + run8 oracle（7/8 numeric PASS）
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round668/run8state_actual_v3.bin \
  --v4-vb build/recon/round666/s4_locator/run8/hud_buffers/primary_seq3720_tick451.bin \
  --meta build/recon/round667/run8_oracle_meta.jsonl \
  --out-json build/recon/round669/gate_run8state_repro.json

# P208 raw 复测（同 run8 oracle，R505-state engine；只看 P208）
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round668/actual_p208bits.bin \
  --v4-vb build/recon/round666/s4_locator/run8/hud_buffers/primary_seq3720_tick451.bin \
  --meta build/recon/round667/run8_oracle_meta.jsonl \
  --out-json build/recon/round669/gate_p208bits_repro.json

python scripts/check_doc_links.py
```

- gate 工件（`build/recon/round668/`）：`lead_gate_truedefault.json`、`lead_gate_w2880.json`、`lead_run_truedefault.gatelog` / `.log`、`lead_run_w2880.gatelog` / `.log`、`lead_actual_truedefault.bin`、`lead_actual_w2880.bin`、`lead_state_truedefault.json`、`lead_state_w2880.json`、`lead_test_libs.log`、`lead_build_nfs4.log`；run8：`run8state_gate_v3.json`、`run8state_actual_v3.bin`、`run8_state_overlay.json`、`gate_run8_tick451.json`、`actual_p208bits.bin`、`gate_sky11_w2880.json`、`actual_sky11_w2880.bin`、`composite_gate_lead.json`、`composite_whatif_sky_closed.json`。
- 各专题：`s4_run8state_REPORT.md`、`s4_sky11_REPORT.md`、`s4_p208bits_REPORT.md`、`s4_composite_REPORT.md`、`s4_markcaller2_REPORT.md`、`s1_gap668_REPORT.md`（+ 同名证据/脚本/quant/ledger）。
- `build/` 被 gitignore，不提交。

## 7. 未闭环

- `ready=false`：default gate（R505 oracle）的 P207（`hud_main_subset` FAIL **816/868**；composite 954/1008；sky 130/132）与 P208（`UNTRACKED_NOT_COMPARED`，default 无同 count engine 组）未 numeric PASS；W2880+hud_opponents 下 subset **868/868 numeric+raw PASS**，composite **1006/1008** 但未 grant（top-level 仍 pending `[P207,P208]`）。
- **P207**：run8 只差 minimap map-view 变换（route ribbon+finish 274t + markers 16t；θ5=124.39857°，等效 heading 248.797°=2θ5，state 不在 F12 dump，UNKNOWN）；R505 oracle 的 sky 余 2 tris（v4 draw1 tri0/tri1，upper quad0 对角线）；composite 需三块都 PASS 且覆盖 1008 才 grant。
- **P208**：run8 同 run oracle numeric PASS **106/106**，raw **317/318**（1 顶点 1 ULP，需中间 vertex pool dump）；default gate 仍 pending。
- **P328**：run8 numeric PASS，raw color 1353/5262（缺 run8 per-rival 车漆系数/公式）。
- **P447**：numeric PASS，raw NOT_EXACT **343/1536**；producer 已定位（FRD chunk6 tex2048/2054），建议改读 FRD 顶点（未改 engine）。
- 阶段 1：43 gap，Racer 余 `0x774..0x7F8`(132 B) 等，`0xA07` 1 B 未知。
- 阶段 4 exit / 阶段 5 未开始。
