# 阶段 4 现状（v4 tick451 内存数值 gate）

更新：2026-12-25（Round 671 合并后；base `b74df964`，本文档单独提交）。口径：只比对内存顶点/管线字段，不用图片/MAE；present 报告单列（§4），不参与 gate 判定。`nfs4-align` 未改。交接见 [HANDOFF_2026-12-21_ROUND671.md](HANDOFF_2026-12-21_ROUND671.md)。

**一句话**：default gate（R505 oracle）8 条 in-scope pipeline 中仍 **6 条 numeric PASS**（P327/P328/P447/P448/P537/P538）、pending 仍 **P207/P208**；**raw-bit PASS 与 numeric PASS 同为这 6 条、raw-bit pending 已清空 `[]`**（P447 raw **1506→1536/1536**，z/rhw/color/uv 全 1536）。**w2880 + hud_opponents** 下 numeric PASS **7 条**（P207 加入）、pending 只剩 **P208**；**raw-bit PASS 同为这 7 条、raw-bit pending `[]`**（P207 composite raw **3024/3024 PASS**，sky **233→396/396**）。P208 run8 仍 raw **317/318**（1 顶点 1 ULP，numeric PASS）；default P208 仍 `UNTRACKED_NOT_COMPARED`。`overall=stage4_v4_gate PARTIAL_NOT_READY`、`ready=false`，阶段 4 未收口。

## 1. tick451 v4 gate（Round 671 合并后）

- default：`build/recon/round671/lead_gate_truedefault.json`；trace `lead_actual_truedefault.bin`；state `lead_state_truedefault.json`（sim_tick 451、lap 1/2、position 8/8）；gate log `lead_run_truedefault.gatelog`、运行 log `lead_run_truedefault.log`（overlay=`build/recon/agent_round507/p4_rival/v6d_state_overlay.json`）。
- W2880 + hud_opponents：`build/recon/round671/lead_gate_w2880.json`；trace `lead_actual_w2880.bin`（`lead_state_w2880.json` 同 tick451）；运行 log 记录 overlay=`build/recon/round666/tick451_state_overlay.json`（`hud_canvas_width=2880` + `hud_opponents` 8 行）；gate log `lead_run_w2880.gatelog`、运行 log `lead_run_w2880.log`。
- v4 oracle（R505，未改）：VB `build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin`，meta `build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl`。阈值逐字来自 `tools/memory_recon/stage4_dense_gate.py`（未放宽）；Round 665 的 layer-budget pairing tie-break 保留；**Round 671 未改 gate 阈值/配对/raw 判据**。
- 顶层列表（`missing_in_scope_pipelines=[]`、`out_of_scope_pipelines=[P551]`；两者均 `ready=false` / `stage4_v4_gate PARTIAL_NOT_READY`）：

| 配置 | numeric PASS | pending | raw-bit PASS | raw-bit pending |
|---|---|---|---|---|
| default（R505 oracle） | P327,P328,P447,P448,P537,P538 | P207,P208 | P327,P328,P447,P448,P537,P538 | **[]** |
| w2880 + hud_opponents | **P207**,P327,P328,P447,P448,P537,P538 | **P208** | P207,P327,P328,P447,P448,P537,P538 | **[]** |

default gate（R505 oracle）里 numeric PASS 的 6 条（W2880 的这 6 条逐字段相同）：

| pipeline | v4 draws/v/tris | matched tris | coverage / pair_bad | z/rhw/color/uv(1e-6) exact | raw-bit exact | numeric | raw-bit |
|---|---:|---:|---:|---|---:|---|---|
| P327 | 308 / 19665 / 6555 | 6555/6555 | 1.0 / 0 | 19665 / 19665 / 19665 / 19665 | 19665/19665 | PASS | PASS |
| P328 | 7 / 5415 / 1805 | 1805/1805 | 1.0 / 0 | 5415 / 5415 / 5415 / 5415 | 5415/5415 | PASS | PASS |
| P447 | 169 / 1536 / 512 | 512/512 | 1.0 / 0 | **1536 / 1536 / 1536 / 1536** | **1536/1536** | PASS | **PASS** |
| P448 | 14 / 84 / 28 | 28/28 | 1.0 / 0 | 84 / 84 / 84 / 84 | 84/84 | PASS | PASS |
| P537 | 2 / 102 / 34 | 34/34 | 1.0 / 0 | 102 / 102 / 102 / 102 | 102/102 | PASS | PASS |
| P538 | 1 / 6 / 2 | 2/2 | 1.0 / 0 | 6 / 6 / 6 / 6 | 6/6 | PASS | PASS |

6 条的 `failed_checks=[]`、`z_abs_mean=max=0`、`rhw_abs_mean=max=0`；P537/P538 的 raw-bit 不含 x/y：x/y NDC exact 为 54/102、3/6（1–2 ULP 表示差）。P447 的 raw `NOT_EXACT` 已变 **`PASS`**（`MAPPED_FULL_NUMERIC_PASS` + raw `PASS`）：z/rhw 1536/1536 逐位相等，uv(1e-6) 1536（abs mean 2.87e-9 / max 2.38e-7），x mean/max 1.37e-9/2.78e-8、y 3.06e-9/1.99e-8；归因与改动见 §1.2。P207 见 §1.1，P208 见 §1.3。

### 1.1 P207 composite / sky（Round 671 p207sky2）

composite_full 口径（Round 668 起，未改）：P207 35 个 v4 draws / 3024 v / 1008 tris 按 RenderDoc draw 号分三块——hud_main 14d/2604v/868t、sky 20d/396v/132t、fade 1d/24v/8t；每块用同一 `full_candidate_stats()`（阈值/配对/raw 判据不变）；**当且仅当三块都 numeric PASS 且覆盖 1008/1008（matched_vertices 3024、三个 engine group hash 互异、无重无漏）**才 `numeric_gate_scope=composite_full` 并把 P207 计入 numeric_pass_pipelines。

| 配置 | hud_main | sky | fade | composite matched tris | composite matched v | composite raw exact | granted |
|---|---:|---:|---:|---:|---:|---:|---|
| default（R505 oracle） | 816/868 FAIL | **132/132 PASS** | 8/8 PASS | 956/1008 | 2868 | 2627→**2790**/2868 | false |
| **w2880 + hud_opponents** | **868/868 PASS** | **132/132 PASS** | 8/8 PASS | **1008/1008** | **3024** | 2861→**3024/3024 PASS** | **true** |

- w2880 P207 **raw-bit PASS**：hud_main 868/868、matched_vertices 2604，z/rhw/color/uv(1e-6)/raw 全 2604；sky 132/132、396 v 的 z/rhw/color/uv(1e-6)/raw **全 396**（rhw **396/396**、uv abs max **0.0**，上一轮 233/396、380/396、5.275e-6）；fade 8/8、24 v 全字段 raw PASS。三块合计 raw 2604+396+24=**3024/3024**、`all_subsets_numeric_pass=true`、`all_subsets_raw_bit_pass=true`、`composite_scope_granted=true`、`not_granted_reasons=[]`；P207 条目 `status=MAPPED_COMPOSITE_FULL_NUMERIC_PASS`、`numeric_gate_scope=composite_full`、`raw_bit_exact_status=PASS`。
- default P207：hud_main 仍 **816/868 FAIL**（matched_vertices 2448；color 2370、uv 2418、z 2448、rhw 2448、raw 2370、pair_bad 104）；sky **132/132 PASS**（396 v 全字段 raw exact，raw 396/396）；fade 8/8；composite **956/1008**（matched_vertices 2868、raw 2627→**2790/2868**）、`composite_scope_granted=false`、`raw_bit_exact_status=NOT_EXACT`、top-level pending 仍 `[P207,P208]`。
- **s4-p207sky2 根因/改动（commit `f0f50c5c`→合并 `8604225b`，只改 `crates/nfs4-engine/src/sky.rs`，+235/−167）**：
  1. **lower top row**：retail `sub_4CB1B0` 在第一次 `sub_4CA930` 之后用**调整后的** `v76/v74` 重算 `v79=v76−v74`，再 `v78=v75+v79`（round670 用了调整前 v79 → top 行 z 端点差 6 ULP）。Unicorn 下 upper/lower/pano 三个 `sub_4CB1B0` 调用 row_a/row_b 各 **51/51 f32** 全等；新单测 `lower_top_row_reuses_the_adjusted_upper_bottom_row` 钉住 `ub[5].rhw==lt[5].rhw==0x3a5c05d0`、`ub[7].y==0x4453a7c1`、`lt[7].y==0x4453a7c0`。lower top 与 upper bottom 在 17 点中 14 点逐位相同，另 3 点（i=3,7,10）因 `a2'` 的 f32 舍入差 1 ULP，v4 本来就两个版本都有。
  2. **upper clipped endpoints**：strip 层改走忠实 `sub_456C00` 算术裁剪器 `scene::clip_rvx_triangle_retail_screen`（经 `cloud_clip_triangle_retail`）替代齐次 `cloud_lerp` 路径：屏幕空间 `t`、`a−(a−b)*t`，被裁坐标**精确设为边界**（y=120 px → f32 ndc −0.888888896）；删除旧 `cloud_clip_by_plane_retail` / `cloud_clip_triangle_retail_cloudvert`。draw1 29→**69/69**、draw3 6→**75/75**。
  3. **panorama `sub_4CB810`**：`sub_4CB1B0(−80, 330)` 两行 → `flt_7C8B20=1.0`、`0.01` inset 的二次合成 → `sub_4CA9F0` 三组投影 → record `[out2[i], out3[i], out1[i+1], out1[i]]`、UV seeds `(0,0),(1,0),(1,1),(0,1)`、texture `(i+band)%8`（tick451 band=1）；draws 4..11 **54/54**。镜像 sky 198/198。
- 结果：sky raw **233→396/396**、sky rhw **233→396**、uv(1e-6) **380→396**（abs max **0.0**）；z/color 396/396 不变；w2880 P207 raw **2861→3024**、default **2627→2790**。新增/更新单测 3 个；`cargo test -p nfs4-engine --lib` **258 passed**。
- caveat：`dword_7C84A4 != 0` 的 pano 高半区支路（`[out3[i], out2[i], out1[i], out1[i+1]]`，texture `v81>7`）无 tick451 dump 证据（=0），只实现 else 支路；旧 `strip_project` 已无调用（dead-code warning，未删）。W2880 的 `hud_canvas_width=2880` 只来自 env / overlay 字段（default 仍 3840，无 raw 853A98 证据）；`hud_opponents` 仍是 R505 专属。P551 是 fullscreen presentation blit，不在 primary HUD buffer，`UNTRACKED_NOT_COMPARED`、out of scope。

### 1.2 P447 FRD chunk6 + shadow strips（Round 671 shadow30）

- 合并后 gate：matched 512/512 tris、1536/1536 v、v4_only=engine_only=0、coverage 1.0、pair_bad 0、`MAPPED_FULL_NUMERIC_PASS`；z **1506→1536**、rhw **1506→1536**、color 1536、uv(1e-6) 1536、x/y NDC 1536/1536、raw **1506→1536/1536 PASS**、`raw_bit_exact_status NOT_EXACT→PASS`。z/rhw mean=max **0.0**，x mean/max 1.37e-9/2.78e-8，y 3.06e-9/1.99e-8。按 v4 image 拆：

| v4 image | 含义 | n | z | rhw | color | uv | raw |
|---|---|---:|---:|---:|---:|---:|---:|
| 6258 | slot1 边线 16×16 | 981 | 981 | 981 | 981 | 981 | 981 |
| 6288 | slot7 中心线 16×16 | 489 | 489 | 489 | 489 | 489 | 489 |
| 4120 | slot11 阴影 64×64 | 66 | **66** | **66** | 66 | 66 | **66** |
| 合计 | | 1536 | 1536 | 1536 | 1536 | 1536 | 1536 |

- image 4120 的 66 顶点 = 7 draw：**2 个 18v strip**（36 顶点，Round 670 shadow66 已 raw exact，来自 TR.FRD chunk4 tex147 的 FRD 原 f32 顶点 + 世界 Y 0.075 + racer-anchored UV） + **5 个 6v 单 quad 车影框**（30 顶点，本轮补全 z/rhw，uv/color 原本已 exact）。
- **s4-shadow30 两处根因（commit `7462114e`→合并 `d84b6010`，6 files +245/−16）**：
  1. **Round 670 的 Python 复刻漏了 `sub_4E9A50` 的中途归零**：`xor edx,edx; mov [ebp+var_24],edx` → `tmp[1]=0`。代码路径 `v8=transpose(M1)` → `tmp= M1*d` → **tmp.y=0** → `out=M1^T*tmp` → `y=out.y+P.y`。补上后 Python 复刻 z **19/20→20/20**、rhw 2–3/20→17/20；`shadow_mat_vec`/`shadow_mat_t_vec` 按 x87 `((a+b)+c)` 结合顺序、f64 中间、一次 f32 store。
  2. **`sub_509BE0` 内联 view transform 是两段舍入**：3×3 积（x87）**先 fstp 存 f32**，再加 view translation（f32）再 fstp f32；与 `sub_454100` 的单次 f64 不同。新 `RetailView::retail_shadow_camera_space` 只供这 20 个 FCE shadow-box 顶点（新 `SceneVertex.retail_shadow_view` → `install_retail_shadows` 的 car-shadow 段）；`retail_markings.rs` 的 `ShadowCarQuad` 加 `ground_matrix: [f32;9]`（racer+0xA4）/ `ground_origin: [f32;3]`（racer+0xC8），`build_shadow_car_quads` 走 `sub_54BB90→sub_4E9A50→+0.075`（world Y）；`Rival.captured_shadow_ground` 由 overlay `raw_ad4 +0xA4/+0xC8` 写入（`main.rs`）；`projection.rs` 新函数、`scene.rs` flag。两段式后 Python z 20/20、rhw **20/20** → gate **1536/1536**。新单测 2 个（`tick451_ldia_shadow_box_uses_sub_4e9a50_ground_rewrite`、`shadow_view_stages_the_basis_product_before_translation`，后者断言 staged z `0x421831a2`、staged rhw `0x3cd74de8`）；`cargo test -p nfs4-engine --lib` **259 passed**。
- 基线（Round 670 shadow66 / markfrd）：HILLS TR.FRD chunk6 tex2048/2054 polygons（**2296**）保留在 TrackAssets，`build_frd_lines` 用 raw FRD f32 顶点 + descriptor 序/UV/color；Round 670 shadow66 已闭合 2 条 18v strip（36 顶点）。本轮未改 gate、v4 oracle、阈值；其它 pipeline 与 Round 670 lead default gate 逐字段一致（仅 engine group hash 随 shadow batch 变）。

### 1.3 P208 最后 1 ULP（Round 671 p208cap；无代码改动）

- run8 gate（run8_gate_r671 / run8final v1）：P208 matched **106/106**、318 v、106 tris；z/color 318、rhw **317/318**（abs max 2.328e-10）、uv 318/318、raw **317/318** → numeric PASS / raw NOT_EXACT，仍 raw pending。default gate 的 P208 仍 `UNTRACKED_NOT_COMPARED`（best overlap 5/106）。
- **Round 671 p208cap**（无 tracked 改动、**无 commit**）：一次受控 launch（`menu_ready_launcher` 4.5687 s + 老 `auto_race.py`，LATE ATTACH tick7）hook `nfs4.exe+0x56c00` 入口/出口：**330 次调用全部 tick450**、`errorCount=0`；20 KB hex/call 的抓取把游戏线程拖了 ~0.91 s → `byTick` **450=330，451–457 无 key，458=3300** → **tick451 的 `sub_456C00` 入口现场没拿到**（`primary_tick450.bin` 实际是 tick449 帧，scroll_v 0.67350268）。
- 抓到 tick450 帧的 cloud clip 批次 **47 calls（seq15..61）**，cloud v 偏移 **0.67500269** = run8 tick451 oracle 同帧相位。把入口 3×32 B 原始 Rvx + clip bytes 直接喂 round669/670 Python clipper mirror：**47/47 逐位一致**（23 accept 的 x,y,z,rhw,u,v 全等；24 reject 同）。**本 run 无 hybrid**：T1(6,5) 与 T2(6,4) 的 R 的 y/rhw **完全相同**（`438dbf2d`/`3b140c9e`），只 u 差 1 ULP（T2 `40d7c6d0` > T1 `40d7c6cf`）；run8 的 tri54 R（T1 y/rhw + T2 u_pre）仍无法解释。
- **pool**：slot3=0x67f434 两次调用都复用，**每次 9 个 f32 全写**（seq34 vs seq36 只 u_pre 差 1 ULP：`3c799326` vs `3c799325`），无「这次 y/rhw、上次 u_pre」的残留。
- 新字段知识：入口 Rvx **+8** 字段不总是 1/rhw（部分是 `1/rhw`、部分是被 `sub_454E60` inside-quad fallback 改过的 `1−0.8*rhw` scratch）；`sub_456C00` 平面 z 用 **rhw** 不用 +8（用 +8 会 16 bad/8 empty，用 rhw 47/47）。cloud 投影公式对新 grid 的正面点 105/105 不逐位（中位 0.09 px）、behind 分支与真实不一致——本轮 clipper 验证不依赖它，但跨 run 不能当 oracle。
- 仍需：同 run8 tick451 现场的 `sub_456C00` 入口 3×32 B Rvx + flags，或轻量 hook（JS 先按 u/v 便宜字段过滤、compact binary send、arm `[451,451]`、只 dump 活跃 slot）。Round 670 的 THRASH driver 不改写 / pool 不去重结论仍成立（见 HANDOFF R670）。

### 1.4 run8 自身 state + oracle（Round 671 run8text / p207sky2；无合并总表）

- **run8text**（commit `9e1b5245`→合并 `4867399f`）：run8 v4 draw487 row196 解码 = **`1:33.84`**；x=193 字形 = 640.FFN code 0x34 `'4'`（u0 v5 w14 h18 adv13，FFN 11B 记录 offset 252）。时间 state：retail `sub_4CFBE0` HUD slot mode2：current lap `v12 = 853B5C − racer+560`（451<512 → 0 → `0:00.00`）；best `v13 = min(7C4B28, racer+568)`；`dword_7C4B28 = sub_52C340 → sub_49A680 → 72B3EC = base+4+532*track → record 首 u32`；`E:\NFS4\SAVEDATA\RECORDS.DAT` +4 = **6006** ticks → **1:33.84**（pairfinal 5964 → 1:33.18；`sub_4D5100`: 秒=ticks>>6、百分秒=`100*(ticks%64)>>6`）。改：FFN640_GLYPHS 补 digit 4/5/6/7/9；新 `hud_time_row_draw(row,text)`；overlay `hud_best_lap_ticks: 6006`（`run8text_overlay_full.json`）；2 test。**run8 hud_main raw 2592→2604/2604 PASS**（uv abs max 0.4375→0.0）；含 sky 233 时 composite raw 2849→**2861**。
- **run8 p207sky2**（`run8_gate_r671.json`）：P207 **sky raw 233→396/396**；hud_main 仍 2592/2604（该 binary 早于 run8text）；fade 24/24；composite raw **3012/3024**。P447 在该 gate 仍 **1470/1536**（z/rhw 1506、uv 1500；Round 670 已发现 R505 拟合 strip tile 在 run8 不生效），P208 317/318。numeric PASS 8/8、pending []；raw PASS `[P327,P328,P448,P537,P538]`、raw pending `[P207,P208,P447]`。
- **没有一份 run8 gate 同时含 run8text + p207sky2 + shadow30**（shadow30 只跑了 default/w2880；run8 上 shadow30 未测）。单专题数字：`run8text_gate_v2.json`（hud_main 2604、sky 233、composite 2861）、`run8_gate_r671.json`（hud_main 2592、sky 396、composite 3012）。`run8text_overlay_full.json` = round670 run8 overlay + `hud_best_lap_ticks: 6006` + note。
- caveat：run8 的 `rival_primary_k`（per-run 标量，从 run8 v4 P328 两色簇反推，非 raw_ad4；paint→206 dark 公式 UNKNOWN）、`hud_map_mode=1`（retail HUD slot0 byte+0x4C→`sub_4DDF90` a3；mode 1 = small north-up）、`hud_opponents` 名字（v4 glyph UV 反解）、`rival_extra_parts` 都是 oracle-derived；`hud_best_lap_ticks=6006` 来自 RECORDS.DAT（+ pairfinal 全内存 record 表布局 + v4 UV 文本交叉验证），run8 没有全内存 dump 直接读 `dword_7C4B28`。

## 2. Round 671 变动摘要

| 项 | 结果 | 报告 / 工件（`build/recon/round671/`） |
|---|---|---|
| s4-shadow30 | P447 raw **1506→1536/1536 PASS**；z/rhw 1506→**1536**、uv 1536、color 1536；image 4120 66/66 raw；`sub_4E9A50` tmp.y=0 + `sub_509BE0` 两段式舍入；新单测 2 个（engine 259）。 | `s4_shadow30_REPORT.md`、`gate_shadow30.json`、`actual_shadow30.bin` |
| s4-p207sky2 | P207 **w2880 composite raw 3024/3024 PASS**；sky raw **233→396/396**、rhw 396、uv 396（abs max 0）；三修：v79 重算、忠实 `sub_456C00` 裁剪、`sub_4CB810` pano；单测 3 个（engine 258）。 | `s4_p207sky2_REPORT.md`、`gate_sky2_w2880.json`、`actual_sky2_w2880.bin`、`gate_sky2_truedefault.json`、`run8_gate_r671.json` |
| s4-run8text | run8 lap-time = RECORDS.DAT 6006 tick → **1:33.84**；640.FFN `'4'` @x193；FFN glyph 4/5/6/7/9；`hud_time_row_draw` + override `hud_best_lap_ticks`；**run8 hud_main raw 2604/2604 PASS**（uv max 0）；单测 2 个（engine 258）。 | `s4_run8text_REPORT.md`、`run8text_gate_v2.json`、`run8text_actual_v2.bin`、`run8text_overlay_full.json` |
| s4-p208cap | 无代码改动/无 commit；一次 launch，330 calls 全 tick450，cloud batch 47/47 与 mirror 逐位一致；pool slot3 每次 9 f32 全写；本 run 无 hybrid；**tick451 没抓到**（20 KB hex 拖 ~0.91 s，450→458）；P208 仍 raw 317/318。 | `s4_p208cap_REPORT.md`、`s4_p208cap_evidence.json`、`run1/clip_calls.jsonl` |
| s1-gap671 | **Stage1**：fields 556→**560**、covered 2860→**2904**、unknown 648→**604**、gaps 35→**34**、instance unknown 5100→**4748**。Racer 417→**421** fields、covered 2152→**2196/2772 (79.22%)**、unknown 620→**576**、gaps 28→**27**（4 个 verified RESERVED u8x32/u8x4 ×3，共 44 B @0xA98..0xAC4）。 | `s1_gap671_REPORT.md`、`s1_gap671_quant.json`、`s1_gap671_evidence.json` |
| s4-statusdoc672 | `docs/STAGE4_STATUS.md` 刷到 Round 671 合并后（base `b74df964`）；只改这一份文档。报告在 `build/recon/round672/s4_statusdoc672_REPORT.md`（gitignored）。 | `build/recon/round672/s4_statusdoc672_REPORT.md` |

合并后的 landed commits：`e7e4e2f8`（statusdoc671）、`0bf0863d`（gap671）、`4867399f`（run8text）、`d84b6010`（shadow30）、`8604225b`（p207sky2）、`b74df964`（handoff）。p208cap 无代码改动、无 commit。Round 671 lead 校验（`lead_test_libs.log`，`cargo test -p nfs4-engine -p nfs4-assets -p nfs4-gfx -p nfs4-memory --lib`）：**387 passed / 1 ignored / 0 failed**（44+261+23+59）；`lead_build_nfs4.log` 构建成功；handoff 记录 `dump_state --check` 两个 golden OK、inventory **verified 5618 / partial 0**、policy/doc links OK；s1-gap671 自检 41/41、unittest 131 OK (8 skipped)。

## 3. 多帧复核（Round 666 `s4-multi666`；Round 667–671 未重跑）

| tick | P327 numeric/raw | P327 matched tris | P328 numeric/raw | P328 matched tris |
|---:|---|---:|---|---:|
| 451, 453, 459, 460, 461, 462 | PASS / PASS | 6555/6555（19665/19665 v） | PASS / PASS | 1805/1805（5415/5415 v） |

6/6 tick 的 z/rhw/color/uv/raw 全 exact、`failed_checks=[]`、`z_abs_max=rhw_abs_max=0`；P537/P538 也是 6/6 numeric+raw PASS。该运行 base `6c1d9296`（早于 minimapw/textorder 合并），HUD width 默认 3840，因此其中 P207 为旧 518/868，不当作本轮 default gate 的 P207 数字。6 个 tick 的 v4 buffer 来自同一张 R505 capture，只有 tick451 有 RenderDoc meta（其余 5 个 tick 沿用 tick451 的 draw 列表）。工件：`build/recon/round666/s4_frames/s4_multi666_results.json`、`gate_tick*.json`、`s4_multi666_REPORT.md`。

## 4. Present 报告（report-only，不是阶段 4 验收）

Round 667–671 未重跑；仍为 Round 664 的 `build/recon/round664/s4_present2_REPORT.md`。oracle `build/recon/journals/pairfinal.rdc_4k.png` 是旧 `nfs4-thrash` replay 的 present 图，**不是 retail 真值**；不用于调参或 gate。

| 对比 | RGB MAE (8-bit) | PSNR RGB | diff px / % | max |
|---|---:|---:|---:|---:|
| **(A) 默认 state 4K vs pairfinal**（主结果） | **0.004764500** | 56.901990 dB | 18,866 / 0.227455% | 106 |
| **(B) truedefault tick451 4K vs tick451 retail PNG** | **1.259704499** | 29.526925 dB | 889,312 / 10.721836% | 255 |

- (A) RGBA MAE 0.003573375、alpha-only diff 0；HUD MAE **0.000800** / err share **3.32%**、scene 0.006903 / 93.20%、sky 0.001044 / 3.48%。
- Round663 的 3.976645 / 17.513% 作废（worktree 找不到 snapshot 纹理而静默 fallback HUD）；(B) 的 1.2597 是 tick451 与 pairfinal 快照的 state 差异，不是验证通过。
- legacy `scripts/check_stage4_dense.sh --mode target` 打印 PASS 是读 2026-12-20 的旧 `build/recon/dense_audit_results.json`（round308 旧 dump），不等于当前 HEAD 重新数值通过。现代 v4 gate 见 §1。

## 5. 阶段 1（s1-gap671 合并后）

| 项 | Round 663 | Round 664 | Round 666 | Round 667 | Round 668 | Round 669 | Round 670 | Round 671（当前） |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| fields | 382 | 412 | 480 | 492 | 526 | 543 | 556 | **560** |
| covered B | 2069 | 2177 | 2472 | 2511 | 2699 | 2815 | 2860 | **2904** |
| unknown B | 1439 | 1331 | 1036 | 997 | 809 | 693 | 648 | **604** |
| gaps | 43 | 48 | 44 | 44 | 43 | 41 | 35 | **34** |
| instance unknown B | 11416 | 10552 | 8204 | 7892 | 6388 | 5460 | 5100 | **4748** |

Racer 子集：**421 fields**、covered **2196/2772 = 79.22%**、unknown **576**、gaps **27**。本轮闭合 Racer 尾部 44 B（0xA98..0xAC4）：racer+0xA74..0xAC4 的 **0x50 effect-state snapshot block 的 opaque 保留尾**，4 个 **verified RESERVED（非语义）** layout 字段——`part_effect_state_reserved_0_31` (u8x32 @0xA98)、`..._32_35` (u8x4 @0xAB8)、`..._36_39` (u8x4 @0xABC)、`..._40_43` (u8x4 @0xAC0)；5 个 0x50 整块搬运/清零点、whole-exe operand scan 0 引用、5 dumps × 8 racer 全 0。两份 golden 加 4×8×2 键（全部 0）：`docs/data/pairfinal_state.json`、`docs/data/gstate_frame1435_state.json`。余下最大 Racer gap：`0x774..0x7F8` (132 B)、`0x23C..0x2A4` (104 B)、`0x67C..0x6B0` (52 B)。Round663 的 4 个 capture campaign（C664-A..D，基于 43-gap ledger）尚未按 Round664–671 的 48/44/44/43/41/35/34-gap ledger 重算，仍见 `build/recon/round664/s1_captureplan_REPORT.md`。

## 6. 复现与工件

```bash
# Round 671 合并后 default gate（pending 未清，exit 1 是预期）
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round671/lead_actual_truedefault.bin \
  --v4-vb build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin \
  --meta build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl \
  --out-json build/recon/round672/gate_summary_repro.json

# w2880 + hud_opponents：同命令，--trace 换 build/recon/round671/lead_actual_w2880.bin
# （trace 由 overlay build/recon/round666/tick451_state_overlay.json 产生，见 lead_run_w2880.log）

# run8 oracle（单专题，都在 run8 vb/meta 上跑）
#   sky2：--trace build/recon/round671/run8_actual_r671.bin（composite 3012、hud_main 2592）
#   run8text：--trace build/recon/round671/run8text_actual_v2.bin（composite 2861、sky 233）
#   两者共用：--v4-vb build/recon/round666/s4_locator/run8/hud_buffers/primary_seq3720_tick451.bin
#              --meta build/recon/round667/run8_oracle_meta.jsonl

# s4-shadow30 default（R505 oracle）
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round671/actual_shadow30.bin \
  --v4-vb build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin \
  --meta build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl \
  --out-json build/recon/round672/gate_shadow30_repro.json

# s4-p207sky2 w2880（R505 oracle）；default 版换 actual_sky2_truedefault.bin
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round671/actual_sky2_w2880.bin \
  --v4-vb build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin \
  --meta build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl \
  --out-json build/recon/round672/gate_sky2_repro.json

python scripts/check_doc_links.py
```

- gate 工件（`build/recon/round671/`）：`lead_gate_truedefault.json`、`lead_gate_w2880.json`、`lead_run_truedefault.gatelog` / `.log`、`lead_run_w2880.gatelog` / `.log`、`lead_actual_truedefault.bin`、`lead_actual_w2880.bin`、`lead_state_truedefault.json`、`lead_state_w2880.json`、`lead_test_libs.log`、`lead_build_nfs4.log`；shadow30：`gate_shadow30.json`、`actual_shadow30.bin`、`per_image_raw30.py`；p207sky2：`gate_sky2_w2880.json`、`gate_sky2_truedefault.json`、`actual_sky2_w2880.bin`、`actual_sky2_truedefault.bin`、`sky_raw_mismatch.json`、`run8_gate_r671.json`；run8text：`run8text_gate_v2.json`、`run8text_actual_v2.bin`、`run8text_overlay_full.json`、`run8text_best_lap_evidence.json`；p208cap：`s4_p208cap_evidence.json`、`run1/clip_calls.jsonl`、`run1/capture_meta.json`；s1：`s1_gap671_quant.json`、`s1_gap671_evidence.json`。
- 各专题：`s4_shadow30_REPORT.md`、`s4_p207sky2_REPORT.md`、`s4_run8text_REPORT.md`、`s4_p208cap_REPORT.md`、`s1_gap671_REPORT.md`、`s4_statusdoc671_REPORT.md`。本文件的报告：`build/recon/round672/s4_statusdoc672_REPORT.md`。
- Round 670 的 `lead_gate_truedefault.json` / `lead_gate_w2880.json` / `run8final_gate_v1.json`、`gate_shadow66.json`、`gate_p207raw_w2880.json` 等仍在 `build/recon/round670/`（历史对比用）。
- `build/` 被 gitignore，不提交。

## 7. 未闭环

- `ready=false`：default pending P207/P208（numeric 6/8），raw-bit pending `[]`；w2880 pending 只剩 P208（numeric 7/8），raw-bit pending `[]`；两者都是 `stage4_v4_gate PARTIAL_NOT_READY`。P447 的 raw 残差已清除。
- **P207**：w2880 **numeric PASS + raw-bit PASS**（composite **1008/1008 granted**、raw **3024/3024**、sky 396/396）。default 仍 **816/868 hud_main FAIL** → composite **956/1008**、raw **2790/2868**、未 grant（pending P207）。w2880 的 width / hud_opponents 仍是 overlay/env 派生；P551 out-of-scope；`dword_7C84A4!=0` pano 支路无 oracle。run8 单专题：hud_main 2604/2604（run8text）、sky 396/396（sky2）；同时含两者的 run8 gate 未跑，当前 composite 最大 3012（hud_main 2592 + sky 396 + fade 24）。
- **P208**：run8 numeric PASS 106/106，raw **317/318**（1 顶点 1 ULP，rhw `0x3b140d52` vs `0x3b140d53`）；THRASH driver 不改写、pool 不去重，tri54 是 y/rhw=T1、u_pre=T2 的 clip 层真混合；Round 671 p208cap 只拿到 tick450（同帧相位）cloud batch 47/47，本 run 无 hybrid、pool 每次全写，仍无法复现 run8 的 hybrid。需同 run8 tick451 的 `sub_456C00` 入口 Rvx / pool 现场 / 逐指令 trace（下一轮轻量 hook）。default gate 仍 `UNTRACKED_NOT_COMPARED`（best overlap 5/106）。
- **P447**：R505 default/w2880 **numeric PASS + raw PASS 1536/1536**（z/rhw/color/uv 全 1536）。run8 的最新单专题 gate 仍 **1470/1536**（z/rhw 1506、uv 1500；R505 拟合的 strip tile 在 run8 不适用）；shadow30 在 run8 上未测。
- **P328**：run8 numeric PASS + raw PASS，K 是 run8 v4 颜色反推的 per-run state（paint→206 公式仍 UNKNOWN）；default gate 的 P328 raw PASS 保持（R505 K）。
- **run8 state** 仍部分 oracle-derived（`rival_primary_k`、`hud_opponents`、`hud_map_mode`、`rival_extra_parts`）；无一份同时含 run8text + p207sky2 + shadow30 的 run8 gate。
- 阶段 1：**34 gap**（Racer 27），最大 `0x774..0x7F8` 132 B；`0xA98..0xAC4` 已按 4 个 verified RESERVED 闭合。
- 阶段 4 exit / 阶段 5 未开始。
