# 阶段 4 现状（v4 tick451 内存数值 gate）

更新：2026-12-25（Round 669 合并后；base `3da25509`，本文档单独提交）。口径：只比对内存顶点/管线字段，不用图片/MAE；present 报告单列（§4），不参与 gate 判定。`nfs4-align` 未改。交接见 [HANDOFF_2026-12-21_ROUND669.md](HANDOFF_2026-12-21_ROUND669.md)。

**一句话**：default gate（R505 oracle）顶层与 R668 相同：8 条 in-scope pipeline 中仍 **6 条 numeric PASS**（P327/P328/P447/P448/P537/P538）、**5 条 raw-bit PASS**（P327/P328/P448/P537/P538）、pending 仍 **P207/P208**（P207 composite 956/1008，未 grant）。**w2880 + hud_opponents** 下 P207 **composite 1008/1008 granted → numeric PASS**：numeric PASS 7 条、pending 只剩 **P208**，raw-bit PASS 仍 5 条、raw-bit pending **P207/P447**。P447 改读 **HILLS TR.FRD chunk6** → raw **343→1470/1536**（z **1493** / rhw **1473** / uv **1500**）；run8 专题 gate 上 P328 raw **5262/5262**（per-run K）、P207 hud_main **868/868**（`hud_map_mode=1` north-up）；P208 余 1 顶点 1 ULP，零售代码级 emulation 反给引擎值。`overall=stage4_v4_gate PARTIAL_NOT_READY`、`ready=false`，阶段 4 未收口。

## 1. tick451 v4 gate（Round 669 合并后）

- default：`build/recon/round669/lead_gate_truedefault.json`；trace `lead_actual_truedefault.bin`；state `lead_state_truedefault.json`（sim_tick 451、lap 1/2、position 8/8、countdown 0.953125 s）；gate log `lead_run_truedefault.gatelog`、运行 log `lead_run_truedefault.log`（overlay=`build/recon/agent_round507/p4_rival/v6d_state_overlay.json`）。
- W2880 + hud_opponents：`build/recon/round669/lead_gate_w2880.json`；trace `lead_actual_w2880.bin`（`lead_state_w2880.json` 同 tick451）；运行 log 记录 overlay=`build/recon/round666/tick451_state_overlay.json`（`hud_canvas_width=2880` + `hud_opponents` 8 行）；gate log `lead_run_w2880.gatelog`、运行 log `lead_run_w2880.log`。
- v4 oracle（R505，未改）：VB `build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin`，meta `build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl`。阈值逐字来自 `tools/memory_recon/stage4_dense_gate.py`（未放宽）；Round 665 的 layer-budget pairing tie-break 保留；**Round 669 未改 gate 阈值/配对/raw 判据**。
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
| P447 | 169 / 1536 / 512 | 512/512 | 1.0 / 0 | **1493 / 1473 / 1536 / 1500** | **1470/1536** | PASS | NOT_EXACT |
| P448 | 14 / 84 / 28 | 28/28 | 1.0 / 0 | 84 / 84 / 84 / 84 | 84/84 | PASS | PASS |
| P537 | 2 / 102 / 34 | 34/34 | 1.0 / 0 | 102 / 102 / 102 / 102 | 102/102 | PASS | PASS |
| P538 | 1 / 6 / 2 | 2/2 | 1.0 / 0 | 6 / 6 / 6 / 6 | 6/6 | PASS | PASS |

P327/P328/P448/P537/P538 的 `failed_checks=[]`、`z_abs_mean=max=0`、`rhw_abs_mean=max=0`；P537/P538 的 raw-bit 不含 x/y：x/y NDC exact 为 54/102、3/6（1–2 ULP 表示差）。P447 的 z/rhw 仍有容差内小数差（z mean 2.44e-8 / max 3.87e-6，rhw mean 3.06e-8 / max 4.83e-6，uv max 0.0596）；`MAPPED_FULL_NUMERIC_PASS` + raw `NOT_EXACT`。P447 归因见 §1.2，P207 见 §1.1，P208 见 §1.3。

### 1.1 P207 composite / sky（Round 669）

composite_full 口径（Round 668 起，未改）：P207 35 个 v4 draws / 3024 v / 1008 tris 按 RenderDoc draw 号分三块——hud_main 14d/2604v/868t、sky 20d/396v/132t、fade 1d/24v/8t；每块用同一 `full_candidate_stats()`（阈值/配对/raw 判据不变）；**当且仅当三块都 numeric PASS 且覆盖 1008/1008（matched_vertices 3024、三个 engine group hash 互异、无重无漏）**才 `numeric_gate_scope=composite_full` 并把 P207 计入 numeric_pass_pipelines。

| 配置 | hud_main | sky | fade | composite matched tris | composite matched v | composite raw exact | granted |
|---|---:|---:|---:|---:|---:|---:|---|
| default（R505 oracle） | 816/868 FAIL | **132/132 PASS** | 8/8 PASS | 956/1008 | 2868 | 2592/2868 | false |
| **w2880 + hud_opponents** | **868/868 PASS** | **132/132 PASS** | 8/8 PASS | **1008/1008** | **3024** | **2826/3024** | **true** |

- w2880 P207 subset 明细：hud_main 868/868、matched_vertices 2604，z/rhw/color/uv(1e-6)/raw 全 2604（raw-bit PASS）；sky 132/132、z 396、color 396、rhw 198/396（mean 4.05e-10 / max 1.80e-9，阈值内）、uv 338/396、raw 198/396 → numeric PASS / raw NOT_EXACT；fade 8/8、24 v 全字段 raw PASS。三块合计 1008/1008、`composite_scope_granted=true`、`not_granted_reasons=[]`；P207 条目 `status=MAPPED_COMPOSITE_FULL_NUMERIC_PASS`、`numeric_gate_scope=composite_full`、`raw_bit_exact_status=NOT_EXACT`。
- default P207：hud_main 仍 **816/868 FAIL**（matched_vertices 2448；color 2370、uv 2418、z 2448、rhw 2448、raw 2370、pair_bad 104）；sky 130→**132/132 PASS**（raw 198/396）；fade 8/8；composite 954→**956/1008**（matched_vertices 2868、raw 2592/2868）、`composite_scope_granted=false`、top-level pending 仍 `[P207,P208]`。
- **s4-sky2 根因/改动**：upper strip 是唯一还走 canonical S-H 的层；retail `sub_456C00` 的顶点遍历是 `cur=[n-1,0,1,…]` / `prev=[0,1,…]`，裁后多边形的起点（→ fan 对角线）取决于输入三角形起点。upper 对角线三角形 `(q0,q2,q3)` → **`(q3,q0,q2)`**，upper 也用 `retail_clip=true`（`cloud_clip_triangle_retail_cloudvert`）。Unicorn 直接跑零售 456C00 验证；新单测 `sky::tests::upper_clipped_fans_follow_retail_sub456c00_order`。sky **130→132/132**（upper 余 2 tris 关闭），P207 raw-exact 顶点数没降（2826/3024，scope 从 hud_main_subset 变成 composite）。
- 仍 caveat：W2880 的 `hud_canvas_width=2880` 只来自 env / overlay 字段（default 仍 3840，无 raw 853A98 证据）；`hud_opponents` 仍是 R505 专属。P551 是 fullscreen presentation blit，不在 primary HUD buffer，`UNTRACKED_NOT_COMPARED`、out of scope。

### 1.2 P447 FRD chunk6（Round 669 markfrd）

- 合并后 gate：matched 512/512 tris、1536/1536 v、v4_only=engine_only=0、coverage 1.0、pair_bad 0、`MAPPED_FULL_NUMERIC_PASS`；z **1392→1493**、rhw **346→1473**、color 1536、uv(1e-6) **1481→1500**、raw **343→1470/1536**。按 v4 image 拆（gate 662/665 tie-break）：

| v4 image | 含义 | n | z | rhw | color | uv | raw |
|---|---|---:|---:|---:|---:|---:|---:|
| 6258 | slot1 边线 16×16 | 981 | 981 | 981 | 981 | 981 | 981 |
| 6288 | slot7 中心线 16×16 | 489 | 489 | 489 | 489 | 489 | 489 |
| 4120 | slot11 阴影 64×64 | 66 | 23 | 3 | 66 | 30 | 0 |
| 合计 | | 1536 | 1493 | 1473 | 1536 | 1500 | 1470 |

- 改（commit `20782713`→合并 `e7326dc1`）：TrackAssets 保留 HILLS TR.FRD chunk6 tex2048/2054 polygons（**2296**：1544 edge / 752 centre，texflags=0）；`retail_markings::build_frd_lines` 用 raw FRD f32 顶点，`sub_434690` descriptor 序 (n1,n0,n3,n2) → index `[1,0,3,1,3,2]`；UV `off_5B036C` table 0x00（`frd_static_local_uv`）；color=`block.shading`。quads 进 `static_frd_quads`，由既有 sector/chunk gate（sub_434690 exact selector）决定；FRD markings active 时禁用 procedural window / strip-cull；回退 `NFS4_FRD_MARKINGS=0`。
- `static_frd_quads` 18579→20875（batch 679→681）；engine tests 253。余 66/66 raw miss = slot11 shadow image 4120（30 个 FCE 车影 quad 顶点 + 36 个两段半路 strip 顶点；uv 仍是拟合 tiled 公式）；tex2053（46 个 chunk6 marking）不在 v4 P447 scope。

### 1.3 P208 最后 1 ULP（s4-p208last；无代码改动）

- baseline gate `baseline_gate_p208.json`（round668 `actual_p208bits.bin` + run8 oracle 重跑）：matched 106/106、318 v；rhw **317/318**（abs max 2.328e-10）、uv 318/318（abs max 4.768e-7）、z/color 318、raw **317/318**；numeric PASS / raw NOT_EXACT。仍 pending。
- 用 Unicorn 直接跑零售 `sub_454E60`+`sub_456C00`，喂 run8 cell(6,4) 投影顶点 (82,95,96,83) 的 T2 [82,96,83]：输出 `rhw=0x3b140d52`（= 引擎值），oracle 是 `0x3b140d53`；FPCW 0x027F / 0x037F 同。→ 对已知输入，零售剪裁/lerp/平面序本身给 52，不是引擎 arithmetic 的 1 ULP 错。
- x87 逐指令重算 169 grid 点：P=53 与 P=64 都 0/169 差（24 会 57/169 错）→ cloud 投影精度无问题。
- 单 ULP 扰动：只有 4 个点/字段可把 rhw 变成 318/318；grid 点 96 的 x/y 有 v4 tri56 unclipped 见证（排除），83（i=6,j=5）是唯一没有 unclipped 见证的。v4 tri54 是混合体（y/rhw = cell(6,5) T1，u = forward T2 scratch u_pre × inv）；reversed winding 也给不出它的 final u（v4 `0x40d7c57d` vs 引擎 `0x40d7c57e`，被 1e-6 uv 容差掩盖）。
- 定论还需同 run8 tick451 现场的 `sub_456C00` 中间 vertex pool（`unk_67F3C8+36k` / `dword_67F2B0` / `byte_680F20`）或逐指令 trace；或查 THRASH driver 是否改写过 tri54。本轮未改代码/阈值/配对。

### 1.4 run8 自身 state + oracle（Round 669 的两份专题 gate）

Round 669 合并时的 run8 结论来自两份独立 gate（都在 round668 的 run8 state/oracle 上各加一个 state 字段；Round 669 handoff 没有一份 gate 同时应用 K、`hud_map_mode`、sky2、markfrd）：

- **s4-run8p328**（`run8p328_gate_k.json`，trace `run8p328_actual_k.bin`）：`run8_state_overlay_k.json` = round668 overlay + `rival_primary_k`（7 floats，spawn index 0..6）；`crates/nfs4/src/main.rs` 读 overlay → `NFS4_CAPTURED_PRIMARY_K`（旧 overlay 行为不变）。P328 color **1353→5262/5262**（z/rhw/uv/spec 也 5262）→ **numeric PASS + raw PASS**；matched 1754/1754、5262 v、failed_checks=[]。该 gate top-level：numeric PASS `[P208,P327,P328,P447,P448,P537,P538]`、raw PASS `[P327,P328,P448,P537,P538]`、pending `[P207]`、raw pending `[P208,P447]`（P447 还是 round668 的 343/1536；该 gate 未含 markfrd）。
  - **Caveat**：K 是从 run8 自己的 v4 P328 两色簇反推的 per-run state（`round(base_dark*k)` 四通道可行区间中点，与 R505 K 同法），不是 raw_ad4 字段（raw_ad4 全 offset 扫描 0 命中；同 hsv/model 可不同 K）；retail paint→206 dark formula 仍 UNKNOWN，不写 verified。
- **s4-run8p207head**（`run8head_gate_v2.json`，trace `run8head_actual_v2.bin`）：`run8_state_overlay.json` = round668 overlay + `hud_map_mode: 1`。state 源 = HUD slot-0 record dword+19（`sub_4CEE80(0)` → `&unk_7C3D68` byte +0x4C）→ `sub_4DDF90` 的 a3；`sub_4DE2C0` cycle：0=small heading-up、**1=small north-up**、2=large heading-up、3=large north-up。run8 = mode 1 → **north-up, heading 0°**（更正 R668 的 2θ5=248.797° 读法：map builder 有 y 翻转 `M(h)=[[c,−s],[−s,−c]]`，M²=I）。改：minimap cos/sin 参数化 `minimap_north_up(mode)`；`Engine.hud_map_mode`+setter；main.rs 读 overlay `hud_map_mode`；新 test。P207 hud_main **578→868/868 numeric PASS**（draw477 310/310、478 16/16、487 402/402），matched_vertices 2604，z/rhw/color/spec 2604；raw **2592/2604 NOT_EXACT**——12 差全在 draw487：run8 v4 lap-time text `1:33.8?` vs engine 快照 `1:33.18`（2 个 glyph quad 的 UV 不同；XY/color/z/rhw exact）。该 gate 的 P207 仍是 `hud_main_subset`（composite 1006/1008，sky 130/132，sky2 不在这个 branch）→ top-level pending 仍 `[P207]`；numeric PASS `[P208,P327,P328,P447,P448,P537,P538]`，raw PASS `[P327,P448,P537,P538]`，raw pending `[P208,P328,P447]`（K 不在这个 gate 里）。

## 2. Round 669 变动摘要

| 项 | 结果 | 报告 / 工件（`build/recon/round669/`） |
|---|---|---|
| s4-sky2 | upper strip 的 retail clip 三角形起点改 `(q3,q0,q2)`、upper 也走 `cloud_clip_triangle_retail_cloudvert` → sky **130→132/132**；w2880 composite **1006→1008/1008 granted**、P207 numeric PASS、pending 只剩 P208；default composite 954→**956/1008**、granted=false。新单测 1 个；engine tests 253。 | `s4_sky2_REPORT.md`、`gate_sky2_w2880.json`、`gate_sky2_truedefault.json`、`actual_sky2_w2880.bin`、`actual_sky2_truedefault.bin` |
| s4-markfrd | P447 改读 FRD chunk6 原顶点 → raw **343→1470/1536**（z 1493 / rhw 1473 / uv 1500）；余 66 = slot11 image 4120。static_frd_quads 18579→20875（batches 679→681）；新单测。 | `s4_markfrd_REPORT.md`、`gate_frdmark_tick451.json`、`gate_frdmark_off_tick451.json`、`actual_frdmark.bin` |
| s4-run8p328 | run8 overlay 加 `rival_primary_k` → P328 color **1353→5262/5262**、raw PASS；run8 gate raw PASS `[P327,P328,P448,P537,P538]`、raw pending `[P208,P447]`（K 是 v4 颜色反推的 per-run state，paint→206 公式 UNKNOWN）。 | `s4_run8p328_REPORT.md`、`run8_state_overlay_k.json`、`run8p328_gate_k.json`、`run8p328_actual_k.bin`、`run8_primary_k_evidence.json` |
| s4-run8p207head | overlay 加 `hud_map_mode: 1`（north-up）→ P207 hud_main **578→868/868** numeric PASS（raw 2592/2604，只差 draw487 计时 glyph UV）；该 gate 仍 hud_main_subset、composite 1006/1008。 | `s4_run8p207head_REPORT.md`、`run8_state_overlay.json`、`run8head_gate_v2.json`、`run8head_actual_v2.bin` |
| s4-p208last | 无代码改动；Unicorn 真零售 454E60+456C00 对 run8 cell(6,4) 输出 `0x3b140d52`（引擎值，oracle 0x…53）；x87 P53/64 0/169 差；仍 raw 317/318、numeric PASS。 | `s4_p208last_REPORT.md`、`s4_p208last_evidence.json`、`baseline_gate_p208.json` |
| s1-gap669 | **Stage1**：fields 526→**543**、covered 2699→**2815**、unknown 809→**693**、gaps 43→**41**、instance unknown 6388→**5460**。Racer 387→**404** fields、covered 1991→**2107/2772 (76.01%)**、unknown 781→**665**、gaps 36→**34**（17 字段 116 B，见 §5）。 | `s1_gap669_REPORT.md`、`s1_gap669_quant.json`、`s1_gap669_gap_ledger_after_round669.json` |
| s4-statusdoc670 | `docs/STAGE4_STATUS.md` 刷到 Round 669 合并后（base `3da25509`）；只改这一份文档。报告在 `build/recon/round670/s4_statusdoc670_REPORT.md`（gitignored）。 | `build/recon/round670/s4_statusdoc670_REPORT.md` |

合并后的 landed commits：`f5d9390a`（sky2）、`e7326dc1`（markfrd）、`a7eb7aaf`（run8p328）、`2e0e012c`（run8p207head）、`9a5267ab`（gap669）、`6e1a3e19`（statusdoc669）、`3da25509`（handoff）。Round 669 lead 校验（`lead_test_libs.log`，`cargo test -p nfs4-engine -p nfs4-assets -p nfs4-gfx -p nfs4-memory --lib`）：**381 passed / 1 ignored / 0 failed**（44+255+23+59）；`lead_build_nfs4.log` 构建成功；handoff 记录 `dump_state --check` 两个 golden OK、inventory **verified 5618 / partial 0**、policy/doc links OK。s1-gap669 自检 27/27、unittest 125 OK (8 skipped)。

## 3. 多帧复核（Round 666 `s4-multi666`；Round 667–669 未重跑）

| tick | P327 numeric/raw | P327 matched tris | P328 numeric/raw | P328 matched tris |
|---:|---|---:|---|---:|
| 451, 453, 459, 460, 461, 462 | PASS / PASS | 6555/6555（19665/19665 v） | PASS / PASS | 1805/1805（5415/5415 v） |

6/6 tick 的 z/rhw/color/uv/raw 全 exact、`failed_checks=[]`、`z_abs_max=rhw_abs_max=0`；P537/P538 也是 6/6 numeric+raw PASS。该运行 base `6c1d9296`（早于 minimapw/textorder 合并），HUD width 默认 3840，因此其中 P207 为旧 518/868，不当作本轮 default gate 的 P207 数字。6 个 tick 的 v4 buffer 来自同一张 R505 capture，只有 tick451 有 RenderDoc meta（其余 5 个 tick 沿用 tick451 的 draw 列表）。工件：`build/recon/round666/s4_frames/s4_multi666_results.json`、`gate_tick*.json`、`s4_multi666_REPORT.md`。

## 4. Present 报告（report-only，不是阶段 4 验收）

Round 667–669 未重跑；仍为 Round 664 的 `build/recon/round664/s4_present2_REPORT.md`。oracle `build/recon/journals/pairfinal.rdc_4k.png` 是旧 `nfs4-thrash` replay 的 present 图，**不是 retail 真值**；不用于调参或 gate。

| 对比 | RGB MAE (8-bit) | PSNR RGB | diff px / % | max |
|---|---:|---:|---:|---:|
| **(A) 默认 state 4K vs pairfinal**（主结果） | **0.004764500** | 56.901990 dB | 18,866 / 0.227455% | 106 |
| **(B) truedefault tick451 4K vs tick451 retail PNG** | **1.259704499** | 29.526925 dB | 889,312 / 10.721836% | 255 |

- (A) RGBA MAE 0.003573375、alpha-only diff 0；HUD MAE **0.000800** / err share **3.32%**、scene 0.006903 / 93.20%、sky 0.001044 / 3.48%。
- Round663 的 3.976645 / 17.513% 作废（worktree 找不到 snapshot 纹理而静默 fallback HUD）；(B) 的 1.2597 是 tick451 与 pairfinal 快照的 state 差异，不是验证通过。
- legacy `scripts/check_stage4_dense.sh --mode target` 打印 PASS 是读 2026-12-20 的旧 `build/recon/dense_audit_results.json`（round308 旧 dump），不等于当前 HEAD 重新数值通过。现代 v4 gate 见 §1。

## 5. 阶段 1（s1-gap669 合并后）

| 项 | Round 663 | Round 664 | Round 666 | Round 667 | Round 668 | Round 669（当前） |
|---|---:|---:|---:|---:|---:|---:|
| fields | 382 | 412 | 480 | 492 | 526 | **543** |
| covered B | 2069 | 2177 | 2472 | 2511 | 2699 | **2815** |
| unknown B | 1439 | 1331 | 1036 | 997 | 809 | **693** |
| gaps | 43 | 48 | 44 | 44 | 43 | **41** |
| instance unknown B | 11416 | 10552 | 8204 | 7892 | 6388 | **5460** |

Racer 子集：**404 fields**、covered **2107/2772 = 76.01%**、unknown **665**、gaps **34**。本轮 Racer +17 inferred 字段 / 116 B：`wheel_extent_0..3`（f32x3）、`glow_a_source_color` / `glow_a_source_color_secondary`、`part_effect_flag_0_3`..`part_effect_flag_12_15`、`spinout_smoke_offset`、`part_visibility_mode`、`ai_target_delta`、`ai_special_state_deadline_tick` / `ai_special_state_active`、`ai_stuck_counter`、`ai_leader_racer_ptr`。余下最大 Racer gap：`0x774..0x7F8` (132 B)、`0x23C..0x2A4` (104 B)、`0xA84..0xAC4` (64 B)；`0xA07` 1 B 仍未知。Round663 的 4 个 capture campaign（C664-A..D，基于 43-gap ledger）尚未按 Round664/666/667/668/669 的 48/44/44/43/41-gap ledger 重算，仍见 `build/recon/round664/s1_captureplan_REPORT.md`。

## 6. 复现与工件

```bash
# Round 669 合并后 default gate（pending 未清，exit 1 是预期）
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round669/lead_actual_truedefault.bin \
  --v4-vb build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin \
  --meta build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl \
  --out-json build/recon/round670/gate_summary_repro.json

# w2880 + hud_opponents：同命令，--trace 换 build/recon/round669/lead_actual_w2880.bin
# （trace 由 overlay build/recon/round666/tick451_state_overlay.json 产生，见 lead_run_w2880.log）

# run8p328（+rival_primary_k；run8 oracle）
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round669/run8p328_actual_k.bin \
  --v4-vb build/recon/round666/s4_locator/run8/hud_buffers/primary_seq3720_tick451.bin \
  --meta build/recon/round667/run8_oracle_meta.jsonl \
  --out-json build/recon/round670/gate_run8p328_repro.json

# run8head（+hud_map_mode；run8 oracle）
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round669/run8head_actual_v2.bin \
  --v4-vb build/recon/round666/s4_locator/run8/hud_buffers/primary_seq3720_tick451.bin \
  --meta build/recon/round667/run8_oracle_meta.jsonl \
  --out-json build/recon/round670/gate_run8head_repro.json

# P208 baseline（同 run8 oracle，round668 p208bits trace）
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round668/actual_p208bits.bin \
  --v4-vb build/recon/round666/s4_locator/run8/hud_buffers/primary_seq3720_tick451.bin \
  --meta build/recon/round667/run8_oracle_meta.jsonl \
  --out-json build/recon/round670/gate_p208_repro.json

python scripts/check_doc_links.py
```

- gate 工件（`build/recon/round669/`）：`lead_gate_truedefault.json`、`lead_gate_w2880.json`、`lead_run_truedefault.gatelog` / `.log`、`lead_run_w2880.gatelog` / `.log`、`lead_actual_truedefault.bin`、`lead_actual_w2880.bin`、`lead_state_truedefault.json`、`lead_state_w2880.json`、`lead_test_libs.log`、`lead_build_nfs4.log`；sky2：`gate_sky2_w2880.json`、`gate_sky2_truedefault.json`、`actual_sky2_w2880.bin`、`actual_sky2_truedefault.bin`；markfrd：`gate_frdmark_tick451.json`、`gate_frdmark_off_tick451.json`、`actual_frdmark.bin`；run8：`run8p328_gate_k.json`、`run8p328_actual_k.bin`、`run8_state_overlay_k.json`、`run8_primary_k_evidence.json`、`run8head_gate_v2.json`、`run8head_actual_v2.bin`、`run8_state_overlay.json`；P208：`baseline_gate_p208.json`、`s4_p208last_evidence.json`。
- 各专题：`s4_sky2_REPORT.md`、`s4_markfrd_REPORT.md`、`s4_run8p328_REPORT.md`、`s4_run8p207head_REPORT.md`、`s4_p208last_REPORT.md`、`s1_gap669_REPORT.md`（+ 同名证据/quant/ledger）。本文件的报告：`build/recon/round670/s4_statusdoc670_REPORT.md`。
- `build/` 被 gitignore，不提交。

## 7. 未闭环

- `ready=false`：default gate pending P207/P208（numeric 6/8）；w2880 pending 只剩 P208（numeric 7/8），但 raw-bit pending P207/P447 → 仍 `PARTIAL_NOT_READY`。
- **P207**：w2880 numeric PASS（composite **1008/1008 granted**），raw NOT_EXACT **2826/3024**（hud_main raw PASS 2604/2604；sky 198/396；fade 24/24）。default hud_main 仍 **816/868 FAIL** → composite **956/1008** 未 grant（pending P207）。run8 hud_main 868/868 numeric PASS，raw **2592/2604**（draw487 lap-time text `1:33.8?` vs `1:33.18`，2 glyph quad UV 不同）。w2880 的 width / hud_opponents 仍是 overlay/env 派生；P551 out-of-scope。
- **P208**：run8 numeric PASS 106/106，raw **317/318**（1 顶点 1 ULP）。真零售 454E60+456C00 对已知输入给引擎值 52；需要同 run8 tick451 的 `sub_456C00` 中间 pool / 逐指令 trace / THRASH driver 是否改写。default gate 仍 `UNTRACKED_NOT_COMPARED`（best overlap 5/106）。
- **P447**：numeric PASS；raw **1470/1536**，余 66 全 slot11 shadow image 4120（z 23 / rhw 3 / color 66 / uv 30 / raw 0）；tex2048/2054 的 1470 个 marking 顶点 raw 已全 exact。
- **P328**：run8 numeric PASS + raw PASS，K 是 run8 v4 颜色反推的 per-run state（paint→206 公式仍 UNKNOWN）；default gate 的 P328 raw PASS 保持（R505 K）。
- **run8 state** 仍部分 oracle-derived（`rival_primary_k`、`hud_opponents`、`hud_map_mode`）；run8 的 K / map_mode 专题 gate 没有合并成一份总表。
- 阶段 1：**41 gap**（Racer 34），`0xA07` 1 B 仍未知。
- 阶段 4 exit / 阶段 5 未开始。
