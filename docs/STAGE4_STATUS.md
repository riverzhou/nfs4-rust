# 阶段 4 现状（v4 tick451 内存数值 gate）

更新：2026-12-25（Round 667 合并后；base `af0386e8`，本文档单独提交）。口径：只比对内存顶点/管线字段，不用图片/MAE；present 报告单列（§4），不参与 gate 判定。`nfs4-align` 未改。交接见 [HANDOFF_2026-12-21_ROUND667.md](HANDOFF_2026-12-21_ROUND667.md)。

**一句话**：8 条 in-scope pipeline 中，R505 oracle 的 default gate 仍是 **6 条 numeric PASS**（P327/P328/P447/P448/P537/P538）、**5 条 raw-bit PASS**（P327/P328/P448/P537/P538）；pending 仍是 **P207**（default HUD-main subset **816/868**）与 **P208**（default gate 未比较）。Round 667 在 **run8 同 run tick451 oracle** 上得到 **P208 numeric PASS 106/106**（raw NOT_EXACT **253/318**；新 run8 meta + run8 cloud grid + 2 个 clipper 修复；gate 阈值/规则未改），这是与 default gate 并列的 run8 gate 结果，default gate 顶层列表不变。P207 的 140 个非 subset tris = **天空 132 + 淡入 8**：淡入 8/8 numeric+raw PASS，天空 matched 121/132（11 个真实几何差）；W2880 + hud_opponents overlay 的 `hud_main_subset` 仍 **868/868 numeric+raw PASS**，但 scope 不是 full，top-level `numeric_pass_pipelines` 仍不含 P207、pending 仍 `[P207,P208]`。`overall=stage4_v4_gate PARTIAL_NOT_READY`、`ready=false`，阶段 4 未收口。

## 1. tick451 v4 gate（Round 667 合并后）

- default：`build/recon/round667/lead_gate_truedefault.json`；trace `build/recon/round667/lead_actual_truedefault.bin`（`lead_state_truedefault.json`：sim_tick 451、lap 1/2、position 8/8、countdown 0.953125 s）；gate log `lead_run_truedefault.gatelog`、运行 log `lead_run_truedefault.log`；overlay `build/recon/agent_round507/p4_rival/v6d_state_overlay.json`。
- W2880 + hud_opponents：`build/recon/round667/lead_gate_w2880.json`；trace `build/recon/round667/lead_actual_w2880.bin`（`lead_state_w2880.json` 同 tick451）；`lead_run_w2880.log` 记录 overlay=`build/recon/round666/tick451_state_overlay.json`（overlay 内 `hud_canvas_width=2880` + `hud_opponents` 8 行；opponents 来自 R505 tick451 captured state）；gate log `lead_run_w2880.gatelog`、运行 log `lead_run_w2880.log`。
- v4 oracle（R505，未改）：VB `build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin`，meta `build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl`。阈值逐字来自 `tools/memory_recon/stage4_dense_gate.py`（未放宽）；Round 665 的 layer-budget pairing tie-break 保留（§1.2）；Round 667 gate 未改（无 gate commit）。
- default 顶层：numeric PASS=`[P327,P328,P447,P448,P537,P538]`、raw-bit PASS=`[P327,P328,P448,P537,P538]`、pending=`[P207,P208]`、raw-bit pending=`[P447]`、missing=`[]`、out_of_scope=`[P551]`。W2880 gate 的 raw-bit PASS 多出 P207（`[P207,P327,P328,P448,P537,P538]`），numeric / pending / raw-bit pending 列表不变。Round 667 与 Round 666 的顶层列表相同；default gate 的 engine pipeline 对象 hash 有变化，P208 best-overlap 4/106→**5/106**（3.77%→4.72%，仍 `UNTRACKED_NOT_COMPARED`），其余计数不变。
- **run8 同 run oracle gate（Round 667 新）**：`build/recon/round667/gate_run8_tick451.json`（log `gate_run8_tick451.log`）。inputs：trace `build/recon/round667/actual_p208run8.bin`、VB `build/recon/round666/s4_locator/run8/hud_buffers/primary_seq3720_tick451.bin`、meta `build/recon/round667/run8_oracle_meta.jsonl`。顶层：numeric PASS=`[P208,P448,P537,P538]`、raw-bit PASS=`[P448,P537,P538]`、pending=`[P207,P327,P328,P447]`、raw-bit pending=`[P208]`。只有 P208 是同 run 结论；P207/P327/P328/P447 的 FAIL 是 run8 v4 对 R505-state engine 的跨 run 差异，不作对齐结论。

default gate（R505 oracle）里 numeric PASS 的 6 条：

| pipeline | v4 draws/v/tris | matched tris | coverage / pair_bad | z/rhw/color/uv exact | raw-bit exact | numeric | raw-bit |
|---|---:|---:|---:|---|---:|---|---|
| P327 | 308 / 19665 / 6555 | 6555/6555 | 1.0 / 0 | 19665 / 19665 / 19665 / 19665 | 19665/19665 | PASS | PASS |
| P328 | 7 / 5415 / 1805 | 1805/1805 | 1.0 / 0 | 5415 / 5415 / 5415 / 5415 | 5415/5415 | PASS | PASS |
| P447 | 169 / 1536 / 512 | 512/512 | 1.0 / 0 | 1392 / 346 / 1536 / 1481 | 343/1536 | PASS | NOT_EXACT |
| P448 | 14 / 84 / 28 | 28/28 | 1.0 / 0 | 84 / 84 / 84 / 84 | 84/84 | PASS | PASS |
| P537 | 2 / 102 / 34 | 34/34 | 1.0 / 0 | 102 / 102 / 102 / 102 | 102/102 | PASS | PASS |
| P538 | 1 / 6 / 2 | 2/2 | 1.0 / 0 | 6 / 6 / 6 / 6 | 6/6 | PASS | PASS |

P327/P328/P448/P537/P538 的 `failed_checks=[]`、`z_abs_mean=max=0`、`rhw_abs_mean=max=0`，状态
`MAPPED_FULL_NUMERIC_PASS`。P537/P538 的 raw-bit 含义与 P327/P328 相同（z/rhw/color/uv/spec，
**不含 x/y**）：x/y NDC exact 为 54/102、3/6，误差 ≤1.19e-8（1–2 ULP 表示差）。
P447 的 raw-bit 归因见 §1.2。

run8 同 run oracle gate 的 P208（不是 default gate 的 P208）：

| pipeline | v4 draws/v/tris | matched tris | coverage / pair_bad | z/rhw/color/uv exact | raw-bit exact | numeric | raw-bit |
|---|---:|---:|---:|---|---:|---|---|
| P208 | 2 / 318 / 106 | 106/106 | 1.0 / 0 | 318 / 253 / 318 / 316 | 253/318 | PASS | NOT_EXACT |

P208（run8）：v4 2 draws / 318 v / 106 t 对 engine 59 draws（58 cloud draws + 1 mirror draw）/
318 v / 106 t；`counts_equal=False`（draw 数 2 vs 59，顶点/三角形数相等），但 `MAPPED_FULL_NUMERIC_PASS`
（gate 用 `full_candidate_stats`，未改阈值）。`failed_checks=[]`、z/color 318/318、rhw 253/318
（abs mean 5.39e-11 / max 3.03e-9）、uv 316/318（max 1.91e-6）、spec 315/318（flags=4，bit3 clear →
raw-all 忽略 spec）。raw-all **253/318 NOT_EXACT**；残差是最后 bit rhw（grid 26/250 + clipped 44/68，未追）。
run8 需要自己的 draw meta（P208=pipeline 220：draw2 312v @firstVertex 93、draw489 6v @28713；
R505 meta 的 draw489 @29097 在 run8 buffer 是别的 sprite）和同 run cloud grid（§2 s4-p208run8）。

### 1.1 Pending 清单（default gate）

| pipeline | v4 draws/v/tris | best engine 组 (d/v/t) | best overlap / all-engine union | gate status | 原因（内存数值） |
|---|---:|---:|---:|---|---|
| P207 | 35 / 3024 / 1008 | 223 / 2604 / 868 | **816/1008 (80.95%)** / 945/1008 (93.75%) | `MAPPED_SUBSET_NUMERIC_FAIL`；numeric FAIL（scope=`hud_main_subset`）；raw NOT_EXACT | HUD-main 子集（draw 475..487,534；14 draws / 2604 v / 868 tri）对等 engine 组：**matched 816/868**、matched_vertices 2448、z/rhw 2448/2448、color 2370、uv 2418、raw 2370；`failed_checks` 5 项（matched_tris、engine_only、journal_only、coverage、pair_bad=104）。**518→816 来自 minimap 线宽修复**；W2880 无 `hud_opponents` overlay 时 832/868（default 比 W2880 少 16 marker tri），加 overlay 后 868/868（36 text）。其余 21 个 v4 draw / 420 v / 140 tri 不是 HUD：**天空 132 + 全屏淡入 8**，engine 已全部画出但分 3 个 pipeline 对象；天空 121/132 matched、淡入 8/8 PASS，11 个天空几何差未闭（§1.1.1）。 |
| P208 | 2 / 318 / 106 | 59 / 318 / 106 | 5/106 (4.72%) / 5/106 (4.72%) | `UNTRACKED_NOT_COMPARED`；numeric NOT_COMPARED；raw n/a | default（R505 oracle）没有同 draw+vertex count 的 engine 组，只有背景相似，不能 PASS。**run8 同 run oracle 上已 numeric PASS 106/106**（§1.1.1、§2 s4-p208run8）；该结果不并入 default gate 列表。 |

P207 `hud_main_subset` A/B（均为 14 draws / 2604 v / 868 tri）：

| 配置 | matched tris | v4_only / engine_only | matched vertices | color / uv / z / rhw / raw exact | numeric / raw | scope |
|---|---:|---:|---:|---|---|---|
| default（`lead_gate_truedefault.json`） | 816/868 | 52 / 52 | 2448 | 2370 / 2418 / 2448 / 2448 / 2370 | FAIL / NOT_EXACT | `hud_main_subset` |
| **W2880 + hud_opponents**（`lead_gate_w2880.json`） | **868/868** | 0 / 0 | 2604 | 2604 / 2604 / 2604 / 2604 / 2604 | **PASS / PASS** | `hud_main_subset` |

W2880 gate：`P207.status=MAPPED_SUBSET_NUMERIC_PASS`、`coverage_agreement=1.0`、`pair_bad=0`；
但 `numeric_gate_scope=hud_main_subset` 且 top-level `numeric_pass_pipelines` 仍不含 P207（full
pipeline 1008 tri 未全配），所以 `ready=false` 不变。该 868/868 只对 R505 tick451 oracle 成立：
run8 同 tick 的 `hud_opponents` 不是同一份（draw487 行色 5/8 不同、marker 整组平移，§2 s4-hudglobals）。
`P551`：fullscreen presentation blit，不在 primary HUD buffer，`UNTRACKED_NOT_COMPARED`、out of scope，不参与 ready。

#### 1.1.1 P207 的 140 非 subset tris（Round 667 s4-p207full）

| 组 | draws | v / t | 对齐结果 |
|---|---|---:|---|
| 全屏淡入 quad | 0 | 24 / 8 | **8/8 matched**，z/rhw/color/uv/raw 24/24 exact → numeric PASS + raw PASS |
| 天空（主视角 + 后视镜） | 1,3,4..11,488,490,491..498（20 draws） | 396 / 132 | **matched 121/132**，v4_only 11 / engine_only 11，z 363/363、color 363/363、rhw 198/363、uv 324/363、raw 198/363；rhw mean 3.81e-10 / max 1.86e-9；numeric FAIL 仅 5 项 coverage，raw NOT_EXACT |

- 140 = **天空 132**（主视角 66 + 后视镜 66，396 v）+ **淡入 8**（24 v），不是 HUD/minimap；engine 已全部画出：
  3 个功能等价的 VkPipeline 对象分别为 HUD-main 223 draws/2604 v、天空 82 draws/396 v、淡入 1 draw/24 v
  （合计 306 draws / 3024 v）。
- 11 个几何差（0.013–0.229 NDC）：draw1 2t（quad diagonal/fan pivot）、draw3 5t（clip 边界）、draw4 2t、draw11 2t。
  后视镜天空 66t/198v 全属性 bit-exact；主视角天空 165 v rhw 差 ~1e-10、39 v uv 不同。
- 为什么仍 pending：gate 的 `_full_numeric_pass` 要求 `numeric_gate_scope=="full"`，而 `pid==207` 分支无条件
  把 scope 设为 `hud_main_subset`；且 full 分支要求单个 engine group 覆盖全部 1008 tri。要 P207 进
  `numeric_pass_pipelines` 需要先闭 11 个天空几何差，再由 lead 决定 composite scope
  （HUD-main 868 + sky 132 + fade 8 = 1008，同一 `full_candidate_stats`、阈值不动）。本轮未改 gate。
- run8 同 tick451 的 v4 marker 几何也给出 W=2880（7×45+1×63 px，两个独立 run 一致）、grid 线宽 9 px；
  但 `hud_globals.json` 没有 853A98，default 仍保持 `hud_canvas_width=3840`，2880 只由 env / overlay 显式字段给出（§2 s4-hudglobals）。

### 1.2 P447 raw-bit 归因（s4-markbit + R665 s4-tiebreak + R667 s4-marklive）

- 合并后 gate：`MAPPED_FULL_NUMERIC_PASS` + raw `NOT_EXACT`；raw-all exact **343/1536**（22.33%），
  color **1536/1536**、z **1392**、rhw **346**、uv 1481（Round 667 未改这些数字）。与 R664 比：
  color 1530→1536、z 1386→1392、rhw 345→346、raw 342→343；来自 R665 `s4-tiebreak` 给 layer signature
  加第 4 维 `texture_layer_total_vertices`（draw metadata）后改了 2 对配对，阈值与 S=400 主 key 未动。
- 根因：marking 世界坐标来自 `retail_road::row_center` 的二阶差分拟合重建 + `0.25*forward + 0.025` lift。
  80 个未裁剪 slot7 quad 的 v4 反投影 vs 引擎公式误差中位 **34.8 µm** / max **80.1 µm**、按 row 奇偶交替，
  对应 rhw ±1–5 ULP。不是裁剪算错（裁剪插值点仅 24/1536；未裁剪角点也只有 342 个 rhw-exact）。
- 诊断开关 `NFS4_HILLS_MEASURED_ROWS=1`（journal 反投影 83 行表，仅诊断、默认关）→ P447 raw 787/1536。
- Round 667 `s4-marklive` **live probe 成功**（一次受控 launch：`auto_race.py` 自动进菜单，MENU_READY 5.066 s，
  tick7@t=18.01 s；清理干净）：4 个 marking 状态（state1 4098/4104/4108/4289）共 **57,807** 次命中，全部来自
  3 个返回地址——`0x46b319` = `sub_46AFA0+0x379`（`_THRASH_drawquad@16`，**53,024 = 91.7%**）、
  `0x457ed7` = `sub_456C00+0x12D7`（`_THRASH_drawtrifan@8`，clipped 碎片）、
  `0x4552d7` = `sub_454E60+0x477`（`_THRASH_drawtri@12`，clipped 碎片）；drawquadmesh/drawtrimesh/
  drawtrifan12/drawtristrip 0 命中。反编译确认 `sub_46AFA0` 是 `sub_46C900` 的 kind-0 quad 描述子链表
  runner（从 descriptor `+24` 的 texture record 设 state1 后 drawquad），`sub_454E60`/`sub_456C00`
  只是同一 quad 的 clip 分支 → **都是通用 consumer，真 producer 仍未定位**；row 基点/半宽公式仍 UNKNOWN。
- 探针 4 个 bug 已修（commit `63b38a5c`：Frida 17 `args.length` RangeError、tick RVA/VA 混用、`WindowsPath`
  不可 JSON 化、analyzer 的 RVA/VA）。下一步：在 `sub_46C970`/`sub_510C90`/`sub_510CD0` 入口按线程记
  `(returnAddress, a2=list head)`，或 hook `sub_510B60`/`dword_828FD8` bump allocator caller 找 producer。

## 2. Round 667 变动摘要

| 项 | 结果 | 报告 / 工件（`build/recon/round667/`） |
|---|---|---|
| s4-p208run8 | **P208 numeric PASS 106/106 on run8 同 run tick451 oracle**（matched 106/106、coverage 1.0、pair_bad 0、failed_checks=[]；raw 253/318 NOT_EXACT；`MAPPED_FULL_NUMERIC_PASS`）。v4 2 draws/318v/106t vs engine 59 draws/318v/106t（`counts_equal=False`）。新 `crates/nfs4-engine/src/sky_cloud_run8.rs` + env `NFS4_CAPTURED_CLOUD_GRID_RUN8`（run8 grid + scroll_v `0.6750026941299438` = tick450 scroll_v bits `0x3f2cccfa`）；2 个 clipper 修复：clipped-quad fan 用 LEFT-MOST 顶点（min x, tie min y）、补 near-plane w>=1 裁剪（run8 cell(4,2) grid pt (4,3) w=-20.11）。新 `run8_oracle_meta.jsonl` 538 行：run8 P208=pipeline 220，draw2 312v @93、draw489 6v @28713。engine lib 251 passed（+3 tests）。 | `s4_p208run8_REPORT.md`、`gate_run8_tick451.json`、`actual_p208run8.bin`、`run8_oracle_meta.jsonl`、`run8_rdc_draws.json`、`run8_grid_evidence.json`、`p208_compare.json` |
| s4-p207full | **P207 的 140 非 subset tri = 天空 132 + 淡入 8**；不是缺内容：engine 已全画（HUD-main 223 + 天空 82 + 淡入 1 draws = 306 draws / 3024 v）。淡入 **8/8 numeric+raw PASS**；天空 **matched 121/132**（v4_only 11 / engine_only 11），z/color 363/363、rhw 198/363、uv 324/363、raw 198/363；11 个几何差（draw1 2t、draw3 5t、draw4 2t、draw11 2t，0.013–0.229 NDC）。P207 仍 pending（scope 强制 `hud_main_subset`，gate 要求 `full`）；未改 gate。 | `s4_p207full_REPORT.md`、`s4_p207full_evidence.json` |
| s4-marklive | **live markcaller 成功**（一次受控 launch；MENU_READY 5.066 s、tick7@18.01 s、清理干净）。57,807 次 target state1 命中全是通用 consumer：`sub_46AFA0+0x379`（drawquad，53,024=91.7%）、`sub_456C00+0x12D7`（drawtrifan8）、`sub_454E60+0x477`（drawtri）；`sub_46AFA0` 是 `sub_46C900` kind-0 quad 描述子链表 runner → **真 producer 仍未定位**，row/半宽公式仍 UNKNOWN；P447 raw 未动。修 4 个 probe bug（commit `63b38a5c`）。 | `s4_marklive_REPORT.md`、`markcaller/markcaller_callers.md`、`markcaller/markcaller_raw.json` |
| s4-hudglobals | run8 `hud_globals.json` 只是 7 键的 vulkana VB primary/mirror 指针+游标（tick425），**不是 HUD globals**，没有 853A98。W=2880 有第二个独立 run 的 v4 marker 几何见证（run8/R505 tick451 都是 7×45+1×63 px，grid 线宽 9 px）；`hud_opponents` 仍是 R505 专属（run8 draw487 5/8 行色不同、marker 整组平移、draw478 0/48 record 相同）。**不改 default 3840**：没有可证的 raw-memory 2880 来源，`hud_canvas_width` 仍只来自 env / overlay 字段。 | `s4_hudglobals_REPORT.md`、`s4_hudglobals_evidence.json` |
| s1-gap667 | **Stage1**：Racer `0x900..0x9CC` / `0xA00..0xA18` 静态闭合 **12 字段 / 39 B**——wheel_slip_0..3@0x9BC..0x9CC、wheel_surface_variant@0xA00、front/rear/body skid active@0xA04/A05/A06、wrong_way_counter@0xA08、wheel_impact_mask/ticks@0xA0C/0xA10、partner_racer_ptr@0xA14；`0xA07` 1B 仍未知。全 layout 480→**492** fields / 2472→**2511** covered / 1036→**997** unknown / gaps 44→**44**；instance unknown 8204→**7892**；Racer 341→**353** fields、1764→**1803**/2772 (65.04%)、unknown 1008→**969**、gaps 37→**37**。 | `s1_gap667_REPORT.md`、`s1_gap667_quant.json`、`s1_gap667_gap_ledger_after_round667.json` |

Round 667 lead 校验（`lead_test_libs.log`，`cargo test -p nfs4-engine -p nfs4-assets -p nfs4-gfx
-p nfs4-memory --lib`）：**377 passed / 1 ignored / 0 failed**；`lead_build_nfs4.log` 构建成功；
handoff 记 `dump_state --check` 两个 golden OK；policy / doc links OK。

## 3. 多帧复核（Round 666 `s4-multi666`；Round 667 未重跑）

| tick | P327 numeric/raw | P327 matched tris | P328 numeric/raw | P328 matched tris |
|---:|---|---:|---|---:|
| 451, 453, 459, 460, 461, 462 | PASS / PASS | 6555/6555（19665/19665 v） | PASS / PASS | 1805/1805（5415/5415 v） |

6/6 tick 的 z/rhw/color/uv/raw 全部 exact、`failed_checks=[]`、`z_abs_max=rhw_abs_max=0`；
P537/P538 也是 6/6 numeric+raw PASS。该运行 base `6c1d9296`（早于 minimapw/textorder 合并），
HUD width 默认 3840，因此其中 P207 为旧 518/868，不当作本轮 default gate 的 P207 数字。
6 个 tick 的 v4 buffer 来自同一张 R505 capture（`primary_seq403..408`）；只有 tick451 有 RenderDoc
meta，其余 5 个 tick 沿用 tick451 的 draw 列表（继承 + gate 反证，不是独立 capture 的 draw 列表）。
Round 667 没有新的多帧运行；本节仍是 Round 666 的 6-tick 结果。
工件：`build/recon/round666/s4_frames/s4_multi666_results.json`、`gate_tick*.json`、`s4_multi666_REPORT.md`。

## 4. Present 报告（report-only，不是阶段 4 验收）

Round 667 未重跑；仍为 Round 664 的 `build/recon/round664/s4_present2_REPORT.md`。oracle
`build/recon/journals/pairfinal.rdc_4k.png` 是旧 `nfs4-thrash` replay 的 present 图，**不是 retail 真值**；
不用于调参或 gate。

| 对比 | RGB MAE (8-bit) | PSNR RGB | diff px / % | max |
|---|---:|---:|---:|---:|
| **(A) 默认 state 4K vs pairfinal**（主结果） | **0.004764500** | 56.901990 dB | 18,866 / 0.227455% | 106 |
| **(B) truedefault tick451 4K vs tick451 retail PNG** | **1.259704499** | 29.526925 dB | 889,312 / 10.721836% | 255 |

- (A) RGBA MAE 0.003573375、alpha-only diff 0；HUD MAE **0.000800** / err share **3.32%**、
  scene 0.006903 / 93.20%、sky 0.001044 / 3.48%。
- Round663 的 3.976645 / 17.513% 作废（worktree 找不到 snapshot 纹理而静默 fallback HUD）；
  (B) 的 1.2597 是 tick451 与 pairfinal 快照的 state 差异，不是验证通过。
- legacy `scripts/check_stage4_dense.sh --mode target` 打印 PASS 是读 2026-12-20 的旧
  `build/recon/dense_audit_results.json`（round308 旧 dump），不等于当前 HEAD 重新数值通过。现代 v4 gate 见 §1。

## 5. 阶段 1（s1-gap667 合并后）

| 项 | Round 663 | Round 664 | Round 666 | Round 667（当前） |
|---|---:|---:|---:|---:|
| fields | 382 | 412 | 480 | **492** |
| covered B | 2069 | 2177 | 2472 | **2511** |
| unknown B | 1439 | 1331 | 1036 | **997** |
| gaps | 43 | 48 | 44 | **44** |
| instance unknown B | 11416 | 10552 | 8204 | **7892** |

Racer 子集：**353 fields**、covered **1803/2772 = 65.04%**、unknown 969、gaps 37
（本轮 12 字段 39 B 见 §2 s1-gap667）。余下 Racer 大 gap：`0x82C..0x83C`(16)、
`0x900..0x9BC`(188)、`0xA07..0xA08`(1)，其余 34 个 gap。`0xA07` 1B 仍未知。
Round663 的 4 个 capture campaign（C664-A..D，基于 43-gap ledger）尚未按 Round664/666/667
的 48/44/44-gap ledger 重算，仍见 `build/recon/round664/s1_captureplan_REPORT.md`。

## 6. 复现与工件

```bash
# Round667 合并后 default gate（pending 未清，exit 1 是预期）
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round667/lead_actual_truedefault.bin \
  --v4-vb build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin \
  --meta build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl \
  --out-json build/recon/round668/gate_summary_repro.json

# W2880 + hud_opponents：同命令，--trace 换 build/recon/round667/lead_actual_w2880.bin
# （trace 由 NFS4_CAPTURED_STATE_OVERLAY=build/recon/round666/tick451_state_overlay.json 产生，见 lead_run_w2880.log）

# run8 同 run oracle（看 P208；其它 pipeline 是跨 run 差异，不是结论）
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round667/actual_p208run8.bin \
  --v4-vb build/recon/round666/s4_locator/run8/hud_buffers/primary_seq3720_tick451.bin \
  --meta build/recon/round667/run8_oracle_meta.jsonl \
  --out-json build/recon/round668/gate_run8_summary_repro.json

python scripts/check_doc_links.py
```

- gate 工件（`build/recon/round667/`）：`lead_gate_truedefault.json`、`lead_gate_w2880.json`、
  `lead_run_truedefault.gatelog` / `.log`、`lead_run_w2880.gatelog` / `.log`、`lead_actual_truedefault.bin`、
  `lead_actual_w2880.bin`、`lead_state_truedefault.json`、`lead_state_w2880.json`、`lead_test_libs.log`、
  `lead_build_nfs4.log`；run8：`gate_run8_tick451.json` / `.log`、`gate_run8meta_tick451.json` / `.log`、
  `actual_p208run8.bin`、`run8_oracle_meta.jsonl`、`run8_rdc_draws.json`、`run8_grid_evidence.json`、`p208_compare.json`。
- 各专题：`s4_p208run8_REPORT.md`、`s4_p207full_REPORT.md`、`s4_marklive_REPORT.md`、
  `s4_hudglobals_REPORT.md`、`s1_gap667_REPORT.md`（+ 同名证据/脚本/quant/ledger）。
- overlay 仍为 `build/recon/round666/tick451_state_overlay.json`（W2880+hud_opponents 的 gate 输入）；
  Round 667 没有新 overlay。
- `build/` 被 gitignore，不提交。

## 7. 未闭环

- `ready=false`：default gate（R505 oracle）的 P207（`hud_main_subset` numeric FAIL **816/868**，
  scope=`hud_main_subset`；140 非 subset = sky 132 + fade 8，sky 121/132、11 个几何差）
  与 P208（`UNTRACKED_NOT_COMPARED`；default gate 无同 count engine 组）未 numeric PASS。
  W2880+hud_opponents overlay 下 P207 subset **868/868 numeric+raw PASS**，但 top-level
  `numeric_pass_pipelines` 仍不含 P207、pending 仍 `[P207,P208]`；full P207 的 1008 tri 未全配。
- **P208**：run8 同 run oracle 已 numeric PASS **106/106**，但 raw-bit NOT_EXACT **253/318**
  （最后 bit rhw：grid 26/250 + clipped 44/68，未追）；default gate（R505 oracle）仍 pending。
- P447：numeric PASS，raw-bit NOT_EXACT（**343/1536**，§1.2）；producer 未定位（markcaller live 只拿到通用 consumer）。
- P207：11 个天空几何差 + `numeric_gate_scope` 的 composite scope 政策
  （HUD-main 868 + sky 132 + fade 8 = 1008）待 lead 决定；`hud_canvas_width=2880` 仍仅 env / overlay
  字段（无 raw 853A98 证据；default 3840），`hud_opponents` 仅 R505 有效。
- 阶段 1：44 gap；Racer 最大 `0x900..0x9BC` (188 B)，`0xA07` 1 B 未知。
- 阶段 4 exit / 阶段 5 未开始。
