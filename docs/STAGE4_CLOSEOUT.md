# 阶段 4 closeout（Round 681；Round 689 同步到 R688 状态）：PHASE_GOALS 字面退出门槛满足（带 caveat）；内部 gate `ready=true` 仍未满足

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期：2026-12-25（Round 681 撰写；Round 687 同步到 Round 686 状态）。R681 base：`ff7dc809`；R687 同步 base：`ec2ccd25`（HEAD；worktree `build/tmp/wt_round687_docsync`，branch `round687-s4-docsync`）。R681 closeout 只写文档；R687 同步只改文档（未改代码、未 cargo、未重跑 gate/present、未启动游戏）。 R689 同步 base：`9bac83ac`（HEAD；worktree `build/tmp/wt_round689_docsync`，branch `round689-s4-docsync`）；R689 只改文档，未改代码/gate、未 cargo、未重跑 gate/present、未启动游戏。

> **Round 694 gate 工件刷新（s4-gateart，base `e8b3b166`，无 cargo/无重跑）**：committed `docs/data/round678_canonical_gate_result.json` 已从 R691–R693 的 R689 verify gate（sha256 `5702abb2…`，72,617 B）换成 Round 693 gatespec693 canonical default gate（sha256 `0f745396…` = `build/recon/round693/s4_gatespec693_canon_gate.json`，75,594 B；LF blob `8d6db8dc…`）；与旧 committed gate 的现有 numeric/boolean/status leaf 0 diff；差异仅 `/inputs/trace`（R692 trace `077a1dac…`）+ 36 个 per-process pipeline hash + 10 个 `spec_semantics` 文案 + 20 个新 `v4_specular*` leaf。本 closeout 的 R686/R688 判定与数字不变；下文凡称 committed gate 为 R686/R689 工件者，均为 Round 694 之前的状态/历史对照。manifest 刷新为 Round 694；报告 `build/recon/round694/s4_gateartifact694_REPORT.md`。

> **Round 691 gate 工件刷新（历史：Round 691–693；s4-gateart，base `76bea1e4`）**：committed `docs/data/round678_canonical_gate_result.json` 已从 R686 gate（sha256 `295e627d…`）换成 R689 post-merge verify canonical default gate（sha256 `5702abb2…` = `build/recon/round689/s4_gateverify689_canon_gate.json`）；数字/状态字段与 R686、R688 （`b37ebb47…`）逐项相同（仅 inputs 路径 + 36 个 per-process pipeline hash 不同）。本 closeout 的 R686/R688 判定与数字不变；下文凡把 committed gate 写作 `round686/overlayclean686_gate.json`（sha `295e627d…`）者，均为 Round 691 之前的状态/历史对照。R686 工件仍在 `build/recon/round686/`；当时（Round 691）committed gate LF blob sha256 `4ea9be1b…`。报告 `build/recon/round691/s4_gateartifact691_REPORT.md`。

相关文档：[PHASE_GOALS.md](PHASE_GOALS.md) 阶段 4「真正验收 / 退出门槛」、
[STAGE4_FINAL.md](STAGE4_FINAL.md)、[STAGE4_STATUS.md](STAGE4_STATUS.md)、
[STAGE5_FINAL.md](STAGE5_FINAL.md)、[Round 678 交接](HANDOFF_2026-12-21_ROUND678.md)、
[Round 680 交接](HANDOFF_2026-12-21_ROUND680.md)、
[Round 685 交接](HANDOFF_2026-12-21_ROUND685.md)、[Round 686 交接](HANDOFF_2026-12-21_ROUND686.md)。
R681 读过的证据报告（均在 gitignored 的 `build/recon/`）：
`round677/s4_exitcheck_REPORT.md`、`round672/s4_present3_REPORT.md`、
`round678/s4_oracleaudit_REPORT.md`、`round678/s4_canonoverlay_REPORT.md`、
`round673/s4_multi673_REPORT.md`。R687 同步追加读到：
`round686/s4_overlayclean686_REPORT.md`、`round686/s4_finalgate686_REPORT.md`、
`round686/s5_present686_REPORT.md`、`round686/s5_ref686_REPORT.md`、
`round683/s4_oraclemem683_REPORT.md`、`round685/s4_hsv685_REPORT.md`、
`round685/s4_marker075_REPORT.md`。

**判定一句话**：按 `docs/PHASE_GOALS.md` 阶段 4「退出门槛」的字面要求 ——「引擎独立场景路径与内存
dump / Vulkan 帧在数据级和画面级都有可复现报告，并明确哪些差异未闭环」—— **满足（带 caveat）**。
内部更严格的数值 gate `ready=true` **仍未满足**（三份 gate 都是 `stage4_v4_gate PARTIAL_NOT_READY`，
P208 pending）；本文件不声称数值全过，也不声称 state 已全内存化。**阶段 5 可以开始**（R681 时未开始；R682/R686 已执行，见 §4.6/§7）。

> **Round 687 同步（HEAD `ec2ccd25`，R686 状态）**：R681 的判定（PHASE_GOALS 字面退出门槛满足带 caveat；内部 `ready=true` 未满足）不变，下列数字刷新到 R686。canonical default = default env + `docs/data/round678_tick451_canonical_overlay.json`（50,060 B，CRLF sha256 `da1d1b05…`；**无 `hud_canvas_width`**，engine 默认物理宽 3840，保留 `hud_opponents` 8 行；不设 `NFS4_HUD_CANVAS_WIDTH`）→ `build/recon/round686/overlayclean686_gate.json` = committed `docs/data/round678_canonical_gate_result.json`（sha256 `295e627d87f94687db21e5f668e5f114979e3b93608867047ac9311860505ce7`）；trace `build/recon/round686/overlayclean686_actual.bin`（1,041,600 B，sha256 `e6404434…`）；env `build/recon/round686/overlayclean686_env.json`（sha256 `ca1dbe4b…`）。**canonical default：numeric+raw PASS 7、pending [P208]、raw pending []、ready=false；P207 composite 1008/1008、raw 3024/3024；P208 `UNTRACKED_NOT_COMPARED`（5/106）。** R686 run8 no-K：`build/recon/round686/run8_gate.json`（sha `2aafc57f…`）/ `run8_actual.bin`（sha `5f3db19d…`）/ `run8_overlay_no_k.json`（sha `7be5903f…`）→ **numeric 8/8、pending []、raw PASS 7、raw pending [P208]**（317/318），P328 1754/5262 raw PASS（R685 整数 HSV 公式）；R686 6-tick `build/recon/round686/sixtick/gate_tick{451,453,459,460,461,462}.json` → 每 tick 6 条 numeric+raw PASS、pending [P207,P208]（trace 仅 record 390..397 marker 变化，R685 0.75）。**oracle-derived 清单（R683 内存读 + R685 公式 + R686 去 width）**：`hud_canvas_width` 不再是 state（物理屏宽 3840，`dword_853A98` 直读）；`rival_primary_k` 已解（整数 HSV 公式，非 state）；`hud_opponents.name` / `hud_map_mode` / `hud_best_lap_ticks` / cloud grid 为 memory-verified（R683 同 run tick451，per-run）；**只剩 `rival_extra_parts` UNKNOWN**。**present R686（report-only）**：(A) 0.247662117（PSNR 34.164593；R682 0.220926890，+0.026735227）/ (B) 1.024205769（PSNR 31.335919；R682 1.050917286，−0.026711516）；R682→R686 差恰为 6,686 px，归因 R685 marker driver scale 0.75（7 quads 60→45、1 quad 84→63；rival_206 HSV 两帧无像素/顶点差）。**参考图 R686**：53.018380 / 40.629711 / 41.529386（s2/hud byte-identical；s1 +0.001004 为既有 sky 非确定性）；观感门槛仍未达到。**Stage1 698/3508/0/0**（Racer 552/2772/0/0）；阶段 1/2/3 closeout 后记见 §7。R681 文中旧的 R672/R678 数字作为历史保留；最新明细报告 `build/recon/round686/` 四份 REPORT + R687 文档同步报告。

> **Round 689 同步（HEAD `9bac83ac`，R688 状态）**：R681 判定（PHASE_GOALS 字面退出门槛满足带 caveat；内部 `ready=true` 未满足）不变；下列数字刷新到 R688。**R688 engine 改动**：`rival_extra_parts` 从 overlay 字段改为 **state 谓词**（`rival_extra_part_mask_from_state(depth, car_catalog_id)`；depth≤80→:OC、≤30→+:OH+:OD、`car_catalog_id==1`（FF50）→+:ODL；每帧 `depth=camera.retail_basis()[2]·(centre−camera.position)`；删 `NFS4_CAPTURED_RIVAL_EXTRA_PARTS`、旧 per-slot 表与 overlay 读取块）。**gate 数字不变**（R688 重跑）：canonical default `build/recon/round688/s4_extradepth688_canon_gate.json`（sha256 `b37ebb47…`；trace `0d5b1a1e…`；env `22d6bfb7…`）→ numeric+raw PASS 7、pending [P208]、raw pending []；run8 `build/recon/round688/s4_extradepth688_run8_gate.json`（sha256 `a36653f5…`；trace `70641fdb…`；overlay `3a1f8d5b…`；env `ff5bc4cd…`）→ numeric 8/8、pending []、raw PASS 7、raw pending [P208]（317/318）；6-tick（451..462）每 tick 6/6 numeric+raw PASS。与 R686 非 hash 字段 0 diff（canon 37 / run8 38 条 diff 全为 inputs 路径 + process hash）；trace 640/640 records、Rvx 顶点 payload 0 diff，仅 438 条 record 的 `first_index/first_vertex` 偏移（超集顶点缓冲）。`cargo test -p nfs4-engine --lib` **268 passed**；`s4_extradepth688_finalgate.json` 61/61 checks。**`:ORB/:OLB` caveat 闭合**（R688 `s4-orb688`，67/67 checks：FCE flags 0x11 → 1-sided，tick451 屏幕有符号面积 E>0 → 4/4 cull；现有 `rival_triangle_kept` 正确，不改 engine；5/5 full dump `8287C8=1`）。**oracle-derived state 清单为空**（7/7 解决：`hud_canvas_width` 非 state、`rival_primary_k` R685 整数 HSV 公式、`rival_extra_parts` R688 state 谓词、name/map/best-lap/cloud R683 memory-verified per-run）。present/参考图仍 R686 report-only 数字（R688 未重跑）：(A) 0.247662117 / (B) 1.024205769；参考 53.018380 / 40.629711 / 41.529386，观感门槛未达。**Stage1 698/3508/0/0**。正文 §0–§6 的 R681/R686 工件哈希为历史对照；当前以本 blockquote、§4.2 与 §7 Round 689 后记为准。

---

## 0. 判定与读法

### 0.1 两把尺子，不要混用

1. **PHASE_GOALS 字面退出门槛（本文件的判定对象）**：要求的是「**有可复现报告**」+「**明确哪些差异
   未闭环**」。它是报告义务，不是「所有数值一致 / 所有像素一致」。门槛句后半句的存在本身说明
   允许差异存在，只要逐项写明。
2. **内部更严格的 gate 口径（`tools/memory_recon/stage4_v4_gate.py`）**：`ready = 没有 pending、
   没有 raw_bit_pending、没有 missing`；要求每个 in-scope pipeline 都 present 且 numeric PASS 且
   raw PASS。三份 gate 均为 `ready=false`。这是更严格的验收尺子，**本轮没有把它改成 true**。

所以：
- Round 677 `s4-exitcheck` 以 `ready=true` 为门槛判 **E4 未满足**；该结论对**内部 gate 口径**继续
  成立（E1–E3 的缺口、`ready=false` 都是事实，见 §1–§4）。本文件不推翻它。
- 本文件回答的是 `PHASE_GOALS.md` 阶段 4 末尾「退出门槛」那句话：数据级（§2）与画面级（§3）都有
  可复现报告，未闭环差异已逐项列出（§4）→ **按字面满足**。
- 本文件**不是**「阶段 4 全量 PASS」「所有差异已闭合」「state 已全部来自内存」的公告。

### 0.2 三份 gate 的一页快照（R686 工件；R689 同步：R688 重跑数字不变，见 §7 Round 689 后记）

三份 R686 gate JSON 都 `status="stage4_v4_gate PARTIAL_NOT_READY"`、`ready=false`、
`missing_in_scope_pipelines=[]`、`out_of_scope_pipelines=["P551"]`、
`all_v4_pipelines_present=[207,208,327,328,447,448,537,538,551]`。

| 配置 | 当前 gate JSON / oracle | numeric PASS | numeric pending | raw-bit PASS | raw pending | ready |
|---|---|---|---|---|---|---|
| **canonical default（R694 起 committed = R693 gatespec693；R692 trace，数字同 R686/R688）** | [round678_canonical_gate_result.json](data/round678_canonical_gate_result.json)（= `build/recon/round693/s4_gatespec693_canon_gate.json`，sha `0f745396…`，75,594 B；R691–R693 为 R689 verify `5702abb2…`；R686 对照 `overlayclean686_gate.json` sha `295e627d…`）；R505 v4 oracle | **7**：P207,P327,P328,P447,P448,P537,P538 | **P208** | **7**（同左） | **[]** | false |
| w2880 + hud_opponents（历史，数字同 canonical） | `build/recon/round672/lead_gate_w2880.json`；R505 v4 oracle | 7（同左） | P208 | 7（同左） | [] | false |
| run8 oracle（R686 no-K） | `build/recon/round686/run8_gate.json`（sha `2aafc57f…`）；run8 v4 oracle | **8/8**：P207,P208,P327,P328,P447,P448,P537,P538 | **[]** | **7**：P207,P327,P328,P447,P448,P537,P538 | **[P208]** | false |
| 旧 default（v6d overlay，3840；历史对照） | `build/recon/round672/lead_gate_truedefault.json`；R505 v4 oracle | 6：P327,P328,P447,P448,P537,P538 | P207,P208 | 6（同左） | [] | false |

- **canonical default / w2880 只差 P208**（`UNTRACKED_NOT_COMPARED`，best overlap 5/106、`counts_equal=false`）；**run8 只差 P208 的 raw 1 ULP**（numeric 8/8、raw 317/318）。
- **canonical default（R686）**：overlay `docs/data/round678_tick451_canonical_overlay.json`（50,060 B，sha `da1d1b05…`）**无 `hud_canvas_width`**，engine 默认物理宽 3840；不设 `NFS4_HUD_CANVAS_WIDTH`；trace `build/recon/round686/overlayclean686_actual.bin`（sha `e6404434…`），env `build/recon/round686/overlayclean686_env.json`（sha `ca1dbe4b…`）。R678 的 2880 overlay（sha `e95c74e3…`）与 R678 gate/trace 留作历史；R686 gate 与 R678 gate 只差 `/inputs/trace` + 36 个 per-process hash（37 条），trace 仅 1280 个 8-byte pipeline-hash word 不同。
- 旧 default（3840）的 P207 numeric FAIL（hud_main 816/868、composite 956/1008、raw 2790/2868）是历史对照；Round 678 起 default gate 为 canonical 基线，R686 起无 width 的 overlay 给出同一 P207 PASS（composite 1008/1008、raw 3024/3024）。
- w2880 与 canonical 的全部非 hash / 非 inputs-path 字段相同（同一 R505 oracle、同一 tick451 state；w2880 那次由 overlay 2880 字段 + env 给出，历史）。


### 0.3 逐条对照 PHASE_GOALS

| PHASE_GOALS 条款 | 本轮判定（R681 结论；R689 同步 R688 状态） | 一句话依据 |
|---|---|---|
| 真正验收 1：用阶段 2 对齐的函数/数据独立重建发车倒计时场景（发车格、相机投影、天空、HUD、灯、倒计时状态） | **完成（带 caveat）**：独立引擎场景路径可运行、出数出图；**oracle-derived state 清单为空（R688）** | 8 条 in-scope pipeline 全部 present；R688 canonical default 与 w2880 7/8 numeric+raw PASS（pending P208），run8 numeric 8/8（raw pending P208）；oracle-derived 7 组全部解决（R683 内存回填 4 组、R685 解 K、R686 去 width、R688 `rival_extra_parts` depth 谓词；`:ORB/:OLB` cull 闭合，§1.4/§7） |
| 真正验收 2：先做 journal draw 级数值对账（覆盖像素 draw 号、顶点 Rvx/UV/color、state、纹理槽、z/rhw） | **有可复现报告；对账并非全过** | R688 三配置 tick451 gate + 6-tick 重跑，逐三角形/属性/z/rhw 数值判据在 §2；P208 与 P207 的差异见 §4；纹理槽只在「层签名」层面；oracle-derived state 清单已清空 |
| 真正验收 3：最后做 Vulkan present 对比，报告 MAE/最大差/差异像素；差异先数值对账定位，不扫图调参 | **有可复现报告；非 PASS** | R686 `s5_present686_REPORT.md` (A)/(B) 有 MAE/PSNR/max/diff px 与 marker 0.75 数值归因；present report-only，不参与 gate；§3 |
| **退出门槛**：引擎独立场景路径与内存 dump / Vulkan 帧在数据级和画面级都有可复现报告，并明确哪些差异未闭环 | **按字面满足（带 caveat）** | 数据级 §2、画面级 §3 都有命令+哈希+结果；未闭环差异逐项列在 §4；**不等于 `ready=true`** |
| 内部 gate `ready=true` | **未满足** | 三份 R688 gate 均 `PARTIAL_NOT_READY`；canonical/w2880 pending P208、run8 raw pending P208 |


---

## 1. 真正验收 1 — 独立重建倒计时场景

### 1.1 重建的是什么

三条 tick451 gate 的 state 都是同一倒计时状态（本轮只读复核 state JSON）：

- canonical default / w2880（R505）：`build/recon/round672/lead_state_truedefault.json` ——
  `sim_tick=451`、`lap=1/2`、`position=8/8`、`racers=8`、`time_s=0.0`、`best_s=93.1875`、
  `countdown_s=0.953125`、`speed_kmh=0.0`、`finished=false`。

- run8：`build/recon/round672/run8final2_state_v2.json` —— 同上，`best_s=93.84375`
  （= 6006/64，与 run8 `hud_best_lap_ticks=6006` 对应）。

R686 更新：canonical overlay 已删 `hud_canvas_width`（50,060 B，sha `da1d1b05…`），engine 默认物理宽 3840；run8 的 R686 重跑用 `build/recon/round686/run8_overlay_no_k.json`（无 `rival_primary_k`、env 无 K）。**R688 更新**：canonical env 也删掉 `NFS4_CAPTURED_RIVAL_EXTRA_PARTS`（`build/recon/round688/s4_extradepth688_canon_env.json`，sha `22d6bfb7…`）；run8 用 `build/recon/round688/s4_extradepth688_run8_overlay_no_parts.json`（无 K、无 EXTRA_PARTS；env `ff5bc4cd…`）。

这是**引擎自己的场景路径**（`--config configs/state_bridge_grid.yaml --width 960 --height 540
--frames 2` + `NFS4_CAPTURED_STATE_OVERLAY` 等输入；输出 `NFS4_ACTUAL_DRAW_TRACE` 顶点记录），
不是把 journal 的 sky/HUD/scene draws overlay 到旧引擎画面上。它覆盖：8 个发车格 racer、
相机投影（`sub_454100` 对齐的 view affine）、天空/云（P207 sky + P208 cloud）、HUD（P207 hud_main
+ fade）、倒计时灯（P537 start-light panel、P538 go glow）、阴影/路面/对手主 pass（P447/P327/P328）
等 in-scope pipeline；全部 9 个 v4 pipeline（含 P551）都 present。

**canonical default 逐 pipeline 复核（R686 数字同 R678）**（本轮从 `docs/data/round678_canonical_gate_result.json`
只读抽取；`v4 draws / tris / verts` 为 oracle 侧）：

| pipeline | v4 draws / tris / verts | matched tris / verts | z / rhw / color / uv(1e-6) / raw exact | numeric | raw-bit |
|---|---:|---:|---|---|---|
| P207（hud_main 868/868 + sky 132/132 + fade 8/8） | 35 / 1008 / 3024 | 1008 / 3024 | 3024 ×5 | PASS | PASS |
| P208（cloud grid） | 2 / 106 / 318 | 未比较（best overlap 5/106） | — | NOT_COMPARED | — |
| P327（rival main） | 308 / 6555 / 19665 | 6555 / 19665 | 19665 ×5 | PASS | PASS |
| P328（rival main / 206 dark） | 7 / 1805 / 5415 | 1805 / 5415 | 5415 ×5 | PASS | PASS |
| P447（FRD chunk6 + shadow strips） | 169 / 512 / 1536 | 512 / 1536 | 1536 ×5 | PASS | PASS |
| P448（lensflare） | 14 / 28 / 84 | 28 / 84 | 84 ×5 | PASS | PASS |
| P537（start-light panel） | 2 / 34 / 102 | 34 / 102 | 102 ×5 | PASS | PASS |
| P538（go glow） | 1 / 2 / 6 | 2 / 6 | 6 ×5 | PASS | PASS |
| P551（presentation blit） | 0 / 0 / 0 | — | — | NOT_COMPARED | out of scope |

- P207 composite `composite_scope_granted=true`、`numeric_gate_scope=composite_full`、
  `status=MAPPED_COMPOSITE_FULL_NUMERIC_PASS`、`raw_bit_exact_status=PASS`；三块
  `all_subsets_numeric_pass=true`、`all_subsets_raw_bit_pass=true`。
- run8 v2：numeric 8/8（P208 matched 106/106 tris、318/318 v、`failed_checks=[]`），
  raw PASS 7，raw pending `[P208]`（317/318）。run8 的 P327/P328 顶点数
  （19434 / 5262）与 R505（19665 / 5415）不同，是 per-run 对手车型不同，不是回归。
- **6-tick（R686 `build/recon/round686/sixtick/`；base `1c0f613c`；truedefault/R505 3840，960×540）**：tick 451/453/459/460/461/462 每 tick 的 numeric+raw PASS 都是 P327,P328,P447,P448,P537,P538；每 tick `pending=[P207,P208]`、`raw pending=[]`、`ready=false`。P328 1805/5415、P327 6555/19665（raw PASS）；P447 512/1536、P448 28/84、P537 34/102、P538 2/6。与 R673 的 6 条受检 pipeline 指标逐字段相同；trace 只差 record 390..397（8×6-vertex marker quads = R685 scale 0.75 的预期表现），其余 632/640 records 相同。这是已修 6 条 pipeline 的跨 tick 稳定性回归，**不是** 8 条全过。
- R673 首次结果 `build/recon/round673/s4_frames/s4_multi673_results.json`（sha `243a6ba4…`）仍是基线；6 个 tick 的 v4 buffer 来自同一张 R505 capture（只有 tick451 有 RenderDoc meta，其余沿用 tick451 draw list），仅覆盖 truedefault/R505/3840，未覆盖 canonical/w2880/run8。R686 重跑另见 `build/recon/round686/s4_finalgate686_REPORT.md`。

### 1.2 独立重建的依据（公式/函数层）

已对齐算法与证据的完整清单在 [STAGE4_FINAL.md](STAGE4_FINAL.md) §3（depth law `sub_456C00` /
`sub_511120` / `sub_4584F0`；view affine `sub_454100`；screen clipper `sub_4584F0` / `sub_456C00`；
sector/LOD `sub_435280` / `sub_437770` / `sub_434690`；rival main `sub_50DD60`；206 dark / 车牌 /
tint；阴影条带 `sub_5099C0` / `sub_54BB90` / `sub_4E9A50` / `sub_509BE0`；sky `sub_4CB1B0` /
`sub_4CB810`；HUD main / minimap / text / time 等）。本条只确认这些函数/数据已被独立引擎路径
调用并产出可对账的 trace——每条的具体公式证据不在此重复。

### 1.3 本条判定

**完成（带 caveat）**：独立于 journal overlay 的引擎倒计时场景路径存在、可运行、可出 trace 与
4K 图；R688 canonical default 与 w2880 的 7/8 in-scope pipeline numeric+raw PASS、run8 numeric
8/8（raw pending P208）。**oracle-derived state 清单已清空**（R688）：R683 同 run tick451 已内存回填 name / map /
best-lap / cloud，R685 解 K，R686 去 width，R688 把 `rival_extra_parts` 改为 depth+catalog_id state 谓词（§1.4、§7）。
因此「独立重建场景」成立，且不再有 oracle-derived state 缺口；per-run 值须按 run 读内存。

### 1.4 oracle-derived state 复核（Round 678 历史口径；R688 结论见下段与 §7）

`build/recon/round678/s4_oracleaudit_REPORT.md`（`verify_oracleaudit.py` 69 checks PASS）按
「**同 run、同 tick（或已证等价的一帧前快照）直接内存证据**」复核 7 组：**0 组**具备直接内存
证据；**6/7 仍为 UNKNOWN**，1 组（run8 `hud_best_lap_ticks`）是 FILE/LAYOUT（RECORDS.DAT + 记录
布局，不是 v4 反推，但缺同 run `dword_7C4B28` 直接读）。逐项：

| # | state | 当前来源 | 同 run 内存? | 结论 / 已有读点 |
|---|---|---|---|---:|---|
| 1 | `hud_canvas_width=2880` | R505/run8 v4 draw478 marker 几何反推 | 否 | **UNKNOWN**；读点 `dword_853A98`（`sub_4DDF90`）；已采内存读全是 3840 |
| 2 | `hud_opponents.name`（8 行） | v4 draw487 FFN640 glyph UV 反解 | 否 | **UNKNOWN**（可内存化，缺同 run 快照）：`*(racer+0x218)` → `0x7C4D64+0x70i`（driver record inline name，16 B） |
| 3 | `rival_primary_k`（7 个） | v4 P328 暗/亮两色簇反推 | 否 | **UNKNOWN**；raw_ad4 全 offset 扫描 0 命中；不是 retail 标量，是拟合修正 |
| 4 | `hud_map_mode=1` | run8 v4 draw477/478 几何反推 | 否 | **UNKNOWN**（可内存化，缺同 run 快照）：`0x7C3DB4`（HUD slot0 `0x7C3D68+0x4C`） |
| 5 | `rival_extra_parts`（7 段） | run8 v4 P327 per-rival counts + engine per-part probe | 否 | **UNKNOWN**；无字段，`sub_50DD60` 的 part 谓词未映射到 state |
| 6 | run8 `hud_best_lap_ticks=6006` | `RECORDS.DAT +4`（6006 ticks，64 Hz → 1:33.84）+ 532 B/record 布局 + v4 UV 文本交叉验证 | 否（`dword_7C4B28` 未读） | **FILE/LAYOUT**（不是 v4 反推）：`0x7C4B28`→`0x72B3E4` 记录表；缺同 run 直接内存读 |
| 7 | R505 tick451 cloud grid（debug `NFS4_CAPTURED_CLOUD_TICK451`） | v4 draw2 的 312v post-clip 表（debug-only） | 否 | **UNKNOWN**；per-run RNG，只能同 run 重采 `0x7C8B68` / `0x7C9354` 各 2028 B；run8 tick450 cloud grid **已是同 run 内存**（另计，不在 7 组） |

已经是内存来源（对照）：tick451 racer `pos`+`raw_ad4`（8×0xAD4）、camera、`v6d_models`
（raw_ad4 `+0x1DC`）、`hud_opponents` 的 rank/grid_slot/paint_hsv（raw_ad4 `+0x2A4`/`+0x1E8`/
`+0xA20`）、run8 cloud grid（tick450 同 run 快照）。所以准确说法是「**多数 state 来自内存，7 组
oracle-derived，0/7 已直接内存化**」，不能写成「state 已全内存化」。

**Round 688 更新（最终）**：7 组全部解决，**清单为空** —— `hud_canvas_width` 不再是 state（物理屏宽 3840，R683 `dword_853A98` 直读；marker 0.75 = R685 driver `sub_10039380` `(H/480)/(W/640)`，final `k*H/480` 与 W 无关；R686 overlay 删字段）；`rival_primary_k` 已解（R685 整数 HSV 公式，非 state）；`hud_opponents.name`、`hud_map_mode`、`hud_best_lap_ticks`、cloud grid 为 **memory-verified**（R683 同 run tick451 直读，per-run）；`rival_extra_parts` 已解（**R688** `rival_extra_part_mask_from_state(depth, car_catalog_id)`：depth≤80→:OC、≤30→+:OH+:OD、`car_catalog_id==1`→+:ODL；`depth=forward·(racer.pos−camera.pos)`；overlay/env 字段已删；R505/run8 7/7 masks 复现）。`:ORB/:OLB` cull 闭合（R688 `s4-orb688`：1-sided facing cull；四个 tri 被剔；不改 engine）。证据 `build/recon/round683/s4_oraclemem683_REPORT.md`（58/58）、`round685/s4_hsv685_REPORT.md`、`round686/s4_overlayclean686_REPORT.md`、`round688/s4_extradepth688_REPORT.md`、`round688/s4_orb688_REPORT.md`。

---

## 2. 真正验收 2 — draw 级数值对账（数据级）

### 2.1 报告/工件与哈希（Round 686 当前工件；R687 只读复算）

| 工件 | sha256（本轮复算） | 说明 |
|---|---|---|
| `docs/data/round678_canonical_gate_result.json` = `build/recon/round693/s4_gatespec693_canon_gate.json` | `0f7453960575079ec59f5984a1b53fb08a27b3104aac1ece793fc4eb89e88e82` | R694 刷新的 committed canonical default gate（现有数字/状态同 R688/R686；含 20 个 `v4_specular*` leaf + 10 个 `spec_semantics` 文案），75,594 B；R691–R693 曾为 R689 verify gate `5702abb2…`（72,617 B）；R686 源 `overlayclean686_gate.json` 仍为 `295e627d…`，72,550 B |
| `build/recon/round686/overlayclean686_actual.bin` | `e6404434f0daa4f08c842adc082f3a265b518668bb6a7e77493f12f55cdd1dd4` | R686 canonical engine trace（1,041,600 B） |
| `docs/data/round678_tick451_canonical_overlay.json` | `da1d1b053045531d9af104c19ee2b99a7382f32a2c85aead7ec4da5699b24555`（CRLF 工作文件） | R686 canonical overlay（50,060 B；无 `hud_canvas_width`；LF blob `3e02b530…`） |
| `build/recon/round686/overlayclean686_env.json` | `ca1dbe4b36888976f786a8ec2466b65d92616f3f64797e6236e7e7202dd62636` | R686 canonical env（不设 `NFS4_HUD_CANVAS_WIDTH`） |
| `build/recon/round686/run8_gate.json` | `2aafc57f625d8967ce6365c461ab9e1d2444bcc68302e3b94d1a4960131f7453` | R686 run8 no-K gate（numeric 8/8、raw pending [P208]） |
| `build/recon/round686/run8_actual.bin` | `5f3db19dfa24ba7d441cf7c1cfaca57b7e48df65abefecc499128eafb2763560` | R686 run8 no-K trace |
| `build/recon/round686/run8_overlay_no_k.json` | `7be5903fb6d5fdce44c8822c101f116120d0efb31620a43f27a9fe43374c4988` | R686 run8 overlay（删 `rival_primary_k` + note） |
| `build/recon/round686/finalgate686.json` | `ac93e9c454eda96bf754ccee96f6a7552db6dd254bcf9b8026ad684b33aae58d` | R686 合并后 finalgate 汇总（78/78 checks） |
| `build/recon/round686/sixtick/gate_tick{451,453,459,460,461,462}.json` | 6 份（见 `round686/sixtick/`） | R686 6-tick 重跑结果（6/6 numeric+raw PASS） |
| `build/recon/round686/nfs4_finalgate686.exe` | `f602c38fed61014d9f5a28ea8a99e8f9db7294e06fedda9b4cf4f65028d6b70f` | R686 重跑 binary（10,268,672 B） |
| `build/recon/round686/s5_present686_REPORT.md` / `s5_ref686_REPORT.md` | `6833574e…` / `5f77edec…` | R686 present / 参考图报告 |
| `build/recon/round672/lead_gate_w2880.json` | `48b5c96d…` | w2880 gate（历史对照，数字同 canonical） |
| `build/recon/round672/run8final2_gate_v2.json` | `b9157b32…` | R672 run8 v2 gate（历史基线，数字同 R686） |
| `build/recon/round673/s4_frames/s4_multi673_results.json` | `243a6ba4…` | R673 首次 6-tick 结果（R686 基线） |
| `tools/memory_recon/stage4_v4_gate.py` | `5b8dba50432b627be0ce8e0f786ba88029dd51fb2b9724d69c4c7d362011f3b5` | gate 工具（R672–R686 未改） |
| R505 v4 VB `build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin` | `076db852…` | R505 oracle VB |
| run8 v4 VB `build/recon/round666/s4_locator/run8/hud_buffers/primary_seq3720_tick451.bin` | `1dc1ede4…` | run8 oracle VB |

- **当前 HEAD 的引擎/门工具代码状态与 R686 gate 工件一致**：R686 finalgate 在 HEAD `1c0f613c` 构建（binary sha 上表）；`git diff --stat 1c0f613c..ec2ccd25 -- crates tools configs scripts` 为空（ec2ccd25 只在 4e3e42d0 改 docs/data overlay + handoff docs）；R686 overlayclean 的 gate 与 R678 gate JSON 仅差 `/inputs/trace` + 36 个 per-process hash（37 条），trace 仅 1280 个 8-byte pipeline-hash word 不同。
- `docs/data/round678_canonical_gate_result.json` 自 Round 694 起 = `build/recon/round693/s4_gatespec693_canon_gate.json`（sha `0f745396…`，75,594 B）；Round 691–693 为 `build/recon/round689/s4_gateverify689_canon_gate.json`（sha `5702abb2…`）；R686 当时 = `build/recon/round686/overlayclean686_gate.json`（`295e627d…`）。manifest `docs/data/round678_canonical_default_gate_manifest.json` 记录 Round 694 刷新（当前）与历史 R686/R688/R689 哈希。
- R681 当时复核的 R672/R678 哈希保留在 git 历史中（本表只列当前 + 对照）；R687 未重新执行 gate，只读复核哈希与 JSON。


### 2.2 判据（读表前必读）

- **配对**：三角形按 canonical XY 屏幕签名（S=400，`floor(v*400+0.5+1e-5)`，循环旋转、保持 winding）
  做 multiset 配对；重层按 draw-state 层签名（纹理宽高 + fragment flags + 该纹理层总顶点预算）。
  v4 与 engine 的 draw 数**不必相等**（batch 合并不同）；接受条件是 canonical triangle 全集覆盖
  与属性一致。
- **numeric PASS**：`matched_tris >= v4_tris`、`engine_only=0`、`journal_only=0`、
  `coverage_agreement>=1.0`、`pair_bad=0`，且 target 阈值 `z_mean=0.001`、`z_max=0.01`、
  `rhw_mean=0.001`、`rhw_max=0.0125`（regression 阈值 `1e-6 / 1e-4 / 1.2e-6 / 1.2e-4`）全部通过。
- **raw-all 判据**：逐顶点 `z` 位相等 ∧ `rhw` 位相等 ∧ `color` u32 相等 ∧ UV 归一化差
  `max(|Δu|,|Δv|) < 1e-6` ∧（spec 位相等，或该顶点 fragment flag bit3=0 时忽略）。
  **注意**：UV 是 1e-6 容差、不是 bitwise；x/y NDC 不在 raw 判据内（单列，如 P537 x/y exact
  54/102、P538 3/6）；spec 在 bit3 clear 时按死字段忽略；draw 数不要求相等。
- **纹理槽口径**：配对只用「层签名」（纹理宽高 + fragment flags + 顶点预算），**不是**直接比较
  texture slot ID / 纹理内容；gate 不含纹理内容比对。**state** 是 overlay/state JSON 输入，不是
  gate 对内存 state 的独立证明。
- **present 与 gate 分离**：present（§3）report-only，不参与 `ready` 判定；legacy
  `present_compare.json` 的 `stage4_report_eligible=true` / `gate.status=PASS` 读的是
  `build/recon/dense_audit_results.json`（sha `83db3cdb…`，2026-12-20T05:54:13Z，round308 旧
  dump 的 audit），**不是当前 HEAD 的验收**。

### 2.3 三配置与 6-tick 的复核状态（Round 686）

- **canonical default（R686 当前基线）**：numeric/raw PASS 7、pending P208；P207 composite 1008/1008、hud_main 868/868、sky 132/132、fade 8/8、raw 3024/3024；P208 `UNTRACKED_NOT_COMPARED`（best overlap 5/106、v4only 101、best-overlap engine-only 101、coverage 0.04717、`counts_equal=false`）。overlay 无 `hud_canvas_width`，engine 默认物理宽 3840；与 R678 gate 仅差 inputs path + per-process hash。
- **w2880**：与 canonical 全部非 hash/非 inputs-path 字段相同（7/8、pending P208；历史对照）。
- **run8（R686 no-K）**：numeric 8/8、pending []；raw PASS 7、raw pending [P208]；P208 matched 106/106、318/318 v、`z_exact=318`、`rhw_exact=317`、`color_exact=318`、`uv_exact=318`、`raw_all_exact=317/318`、`failed_checks=[]`、`numeric_gate_status=PASS`、`raw_bit_exact_status=NOT_EXACT`。唯一坏点（`run8final2_residuals_v2.json`）：`v4_idx=164 / eng_idx=163`、v4 draw 2（P208 cloud grid）；oracle `rhw=0x3b140d53` vs engine `0x3b140d52`（1 ULP，`rhw_abs_max=2.3283064365386963e-10`）；u/v 各 1 ULP（`0x40d7c57d`/`0x40d7c57e`、`0x40b5999e`/`0x40b5999f`，`uv_diff=4.76837158203125e-07` < 1e-6，uv 计数仍 318/318）；z 双方 `0x3f7f898f` exact、color exact。P328 **1754 tris / 5262 v raw PASS**（R685 整数 HSV 公式、overlay 删 K、env 无 K）；P327 6478 tris / 19434 v raw PASS。
- **6-tick（R686 `build/recon/round686/sixtick/`；base `1c0f613c`；truedefault/R505 3840）**：tick 451/453/459/460/461/462 每 tick 的 6 条 numeric+raw PASS = P327,P328,P447,P448,P537,P538；每 tick pending [P207,P208]、raw pending []、ready=false；P328 1805/5415、P327 6555/19665 raw PASS；P447 512/1536、P448 28/84、P537 34/102、P538 2/6。summary `stage4_v4_gate PARTIAL_NOT_READY`、`ready=false`。与 R673 的 6 条受检 pipeline 指标逐字段相同；trace 只差 record 390..397（8×6-vertex marker quads = R685 scale 0.75 的预期表现），其余 632/640 records 相同（仅 8 条 marker draw 变化）。R673 `s4_multi673_results.json`（sha `243a6ba4…`）仍为首次基线；6 个 tick 的 v4 buffer 来自同一张 R505 capture（只有 tick451 有 RenderDoc meta、其余沿用 tick451 draw list），范围仅 truedefault/R505/3840，未覆盖 canonical/w2880/run8。


### 2.4 复现命令（Round 686 工件；R687 未重跑，只读复核了哈希）

在仓库根执行；`ready=false` 时 gate 退出码 1 是既有行为。

```bash
# R686 canonical default gate（当前 default 基线；pending P208，exit 1 预期）
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round686/overlayclean686_actual.bin \
  --v4-vb build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin \
  --meta build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl \
  --out-json build/recon/round687/gate_canonical_default_repro.json

# R686 run8 no-K
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round686/run8_actual.bin \
  --v4-vb build/recon/round666/s4_locator/run8/hud_buffers/primary_seq3720_tick451.bin \
  --meta build/recon/round667/run8_oracle_meta.jsonl \
  --out-json build/recon/round687/gate_run8_repro.json

# 6-tick（truedefault/R505；R686 输出 build/recon/round686/sixtick/）
#   重跑脚本 build/recon/round686/run_finalgate686.py（canonical / run8 / 6-tick）
python build/recon/round686/run_finalgate686.py

python scripts/check_doc_links.py
```

gate 输入 overlay/env：canonical default 用 `docs/data/round678_tick451_canonical_overlay.json`（`NFS4_CAPTURED_STATE_OVERLAY`，不设 `NFS4_HUD_CANVAS_WIDTH`；env `build/recon/round686/overlayclean686_env.json`）；run8 用 `build/recon/round686/run8_overlay_no_k.json` + `build/recon/round686/run8_env.json`（`NFS4_CAPTURED_CLOUD_GRID_RUN8=1`；无 `NFS4_CAPTURED_PRIMARY_K`）；w2880 历史用 `build/recon/round666/tick451_state_overlay.json` + 该 env（2880）。gate 生成命令与阈值自述在各 gate JSON 的 `threshold_source` / `inputs`。


### 2.5 本条判定

**draw 级数值对账报告可复现、存在且覆盖**：R686 canonical default / run8 no-K / 6-tick 每条都有输入哈希、gate 工具哈希、阈值、逐 pipeline matched/z/rhw/color/uv/raw 数值、pending 列表 → 满足字面「数据级有可复现报告」。**但结果不是全过**（P208 pending、canonical/w2880 的 P208 未比较），且纹理槽/state 只到上述口径（§2.2）——这些都在 §4 明确列出。故本条是「**有报告，非全量通过**」，不写成「全部数值已对齐」。R685 解掉 K、R686 去掉 width、R688 把 `rival_extra_parts` 改成 state 谓词后，oracle-derived 清单为空。


## 3. 真正验收 3 — Vulkan present（画面级，report-only；Round 686 重跑）

### 3.1 报告与结果（Round 686 `s5-present686`；R685 engine 改动后，HEAD `1c0f613c`）

报告 `build/recon/round686/s5_present686_REPORT.md`。两次 4K（3840×2160）run 日志都打印 `retail HUD main textures: atlas=yes font=true marker=true`（非 fallback）。present binary `1a41e3ba…`（10,257,920 B）。

| 对比 | engine PNG sha256 | oracle PNG sha256 | RGB MAE | PSNR RGB | max | diff px / % |
|---|---|---|---:|---:|---:|---:|
| **(A) default state 4K vs pairfinal** | `present_engine_4k.png` `6e2e8d20013e1a5f051c4b85be2be73baa647af5a63e6d8335761902c7f297d5` | `pairfinal.rdc_4k.png` `4cca14b7…` | **0.247662117**（R682 0.220926890，+0.026735227） | 34.164593 dB | 255 | 68,648 / 0.827643% |
| **(B) truedefault tick451 4K vs tick451 retail PNG** | `present_engine_4k_truedefault.png` `270525187ad299fb94449152baf8f8309f47a7c602e01908f69666876fe6d9fa` | `same_run_4k.png` `5a48141e…` | **1.024205769**（R682 1.050917286，−0.026711516） | 31.335919 dB | 255 | 839,740 / 10.124180% |

- **R682→R686 归因**：两帧与 R682 对应 PNG 的差异恰为同一 6,686 px（bbox inclusive [50,160,134,252]，顶左 minimap marker 堆），A/B 掩码与逐像素差值相同；B trace（1,041,600 B，sha `4f17d12d…`）仅 record 390..397（tex_id=231，32×32，index_count=6）的顶点变：7 quads 60→45、1 quad 84→63，中心不变，比例 0.75 = R685 `marker_driver_scale(3840)=(H/480)/(W/640)`；A 的 marker draws 7153/7154 贡献全局 MAE delta 的 99.73%；B 的 marker 区绝对误差 222,029→473（全局 delta 的 100.0%）。`rival_206` 整数 HSV 公式（`8cdac14a`）在这两帧无像素/顶点差。A state probe 记 `sim_tick 5 / countdown 7.921875`（R682 4/7.9375），但 2 次 identical probe 回到 4/7.9375 且 PNG sha 相同 → wall-clock probe jitter，无像素影响。
- (A) RGBA MAE 0.185746588、alpha-only diff 0；class 诊断 HUD MAE 1.187359539 / err share 94.844957%（R682 94.221125%）、scene 0.019846948 / 5.154799%、sky 0.000003793 / 0.000243%、单 draw 6989 占 66.793864%；(B) 的剩余差仍主要来自 state 差异与未闭环几何。present report-only，不参与 gate。
- legacy `stage4_report_eligible=true` / `gate.status=PASS` 读 `build/recon/dense_audit_results.json`（sha `83db3cdb…`，2026-12-20T05:54:13Z，round308 旧 dump），不是当前 HEAD 的重新数值验收。
- 参考图（R686 `s5_ref686_REPORT.md`，report-only）：`s1_road` MAE **53.018380**（R682 53.017376；+0.001004）、`s2_tunnel` **40.629711**、`hud_start` **41.529386**（后两者与 R682 PNG byte-identical）；s1 差 539 px 为既有 sky/cloud 非确定性（14 次 run 7 变体，MAE 范围 53.017319..53.034225）。R685 改动在三个 legacy reference config 上未被走到（无 overlay；static_cam→skip_countdown→不走 marker 公式）。参考观感门槛仍未达到。
- 历史：Round 672 `s4_present3`（A 0.221033509 / B 1.050917286；base `b74df964`）与 Round 682 `s5_present682`（A 0.220926890 / B 1.050917286）保留作对照。

### 3.2 复现（cwd = `D:/GitHub/nfs4`；R686 已执行）

```bash
python build/recon/round686/present_final/run_default_4k.py
python build/recon/round686/present_final/run_truedefault_4k.py
python tools/memory_recon/stage4_present_compare.py \
  build/recon/round686/present_final/present_engine_4k.png \
  build/recon/journals/pairfinal.rdc_4k.png \
  --json build/recon/round686/present_final/present_compare.json
python tools/memory_recon/stage4_present_compare.py \
  build/recon/round686/present_final/present_engine_4k_truedefault.png \
  build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png \
  --json build/recon/round686/present_final/present_compare_truedefault_vs_tick451_retail.json
```

### 3.3 版本 caveat（R686 更新）

R681 时 present 报告早于 `bf8e8479` 的 P447 shadow-strip tile 修复，且不是 canonical state；**Round 682 已在 `d2fc7417` 同 HEAD 重跑 present（A 0.220926890 / B 1.050917286）；Round 686 又在 R685 engine 后（HEAD `1c0f613c`）重跑（A 0.247662117 / B 1.024205769）**，R681 的版本 caveat 已由新报告取代。B 仍是 truedefault 3840 state（不是 canonical overlay 的 state），A 是 default state；present 不参与 gate。

### 3.4 本条判定

**画面级可复现报告存在**（R686 报告含 (A)/(B) 的 MAE/PSNR/max/diff px/% 与 marker 0.75 数值归因）；**不是 PASS**：(B) 仍 10.124180% 差异像素、max 255；present 是 report-only、不参与 gate。参考图对照（R686）也报告存在但未达最低观感通过。按 PHASE_GOALS 字面「有可复现报告 + 明确差异」满足；按「差异闭合」不满足。


## 4. 明确未闭环清单（必须与上面的『满足』一起读）

### 4.1 P208 的 1 ULP（run8）与 default/w2880 未比较

- **run8**：P208 numeric PASS（106/106 tris、318/318 v），raw **317/318**；唯一坏点 `v4_idx 164 /
  eng_idx 163`：oracle rhw `0x3b140d53` vs engine `0x3b140d52`（1 ULP，abs max 2.328306e-10），
  u/v 各 1 ULP（`0x40d7c57d`/`0x40d7c57e`、`0x40b5999e`/`0x40b5999f`，uv_diff 4.768372e-7 在
  1e-6 内）；z/color exact。`raw_bit_exact_status=NOT_EXACT`、raw pending `[P208]`。
- **canonical default / w2880**：P208 是 `UNTRACKED_NOT_COMPARED`（numeric `NOT_COMPARED`；
  best overlap **5/106**、v4only 101、best-overlap engine-only 101、coverage 0.04717、
  `counts_equal=false`）——不是 numeric PASS，更不是 raw PASS。
- **根因 UNKNOWN（未定论）**：tri54 的 R 是 `{y,rhw,v}=T1、u_pre=T2` 的 clip 层 hybrid 现象；
  Round 671 p208cap、Round 673 p208cap3（tick451 94 条 2×47、94/94 mirror 逐位一致、无 hybrid，
  f32 reciprocal 164/164，double 126/164 被排除）、Round 674 p208hyp（torn read 不成立；primary
  dump tick 标签滞后一帧 → run8 tick451 oracle = hook tick450 帧；prefix 枚举无一 == hybrid；
  1-ULP 变体是普通现象）、Round 675 p208watch（写序 RVA 0x3D27E/0x3D283/0x3D289，但回调 57 ms
  导致 tick450 未观测）、Round 676 p208tick450（900 余 single-step、tick450 6 hits = 2 pass ×
  3 hit，两 pass final 40 B 都等于 clean T2 R，**无 hybrid**）都没有解释 run8 的 hybrid；
  **没有合法修法**，也**没有证成 oracle artifact**，gate 不改、不静默放宽 raw 判据。
- 因此仍 **不能声称 `ready=true`**；这是三份 gate 均 `PARTIAL_NOT_READY` 的直接原因。 R685/R686 无新 P208 证据或修法；仍 317/318、pending `[P208]`。

### 4.2 oracle-derived state：清单为空，7 组全部解决（R688 更新；R678 的 0/7 为历史）

R678 `s4-oracleaudit` 的 7 组 0/7 是 R683 内存读回填前的历史口径。R683 `s4-oraclemem683`（58/58 checks，同 run tick451 直读）+ R685 公式 + R686 overlay 去 width + R688 depth 谓词之后：

- `hud_canvas_width`：**不再是 state**。物理屏宽 3840（`dword_853A98` 直读），marker 0.75 = THRASH driver `sub_10039380` `(H/480)/(W/640)`，final `k*H/480` 与 W 无关；R686 canonical overlay 删字段。
- `rival_primary_k`：**已解，非 state**。R685 整数 HSV 公式（`sub_4EDF60` RGB→HSV + `sub_4EE210` HSV→RGB，paint `racer+0x98C` / Vh `+0xA28` / sky `0xFFA0A0C8`）；`NFS4_CAPTURED_PRIMARY_K` 仅 legacy fallback 且被忽略。
- `hud_opponents.name`（`0x7C4D64+0x70i+4`）、`hud_map_mode`（`0x7C3DB4`=1）、`hud_best_lap_ticks`（`dword_7C4B28`=6006）、cloud grid（`0x7C8B68`/`0x7C9354` 各 2028 B + `0x7C85A4/A8` scroll）：**memory-verified**（R683 同 run tick451 直接内存读；per-run，不可跨 run 套用）。
- `rival_extra_parts`（7 段）：**已解，非 oracle state**（R688 `s4-extradepth688`）。`sub_50DD60` v63=0 的 part 选择谓词按 state 每帧计算：`depth = forward·(racer.pos−camera.pos)`；`≤80 → :OC`；`≤30 → 再加 :OH + :OD`；`car_catalog_id==1`（FF50）→ 再加 `:ODL`（仅 ≤80 块内）。R505/run8 7 rival masks 全复现（canon masks `0x07,0x0f,0x01,0x01,0x01,0,0`；run8 `0x07,0x07,0x01,0x09,0x01,0,0`）。overlay `rival_extra_parts` 字段与 `NFS4_CAPTURED_RIVAL_EXTRA_PARTS` 已删。
- `paint_hsv→206 dark` 公式 UNKNOWN → 已由 R685 整数 HSV 公式解掉。
- `:ORB/:OLB` caveat：**闭合**（R688 `s4-orb688`）：FF50 四个 tri FCE flags `0x11` → `flags&4==0` → 1-sided；tick451 屏幕有符号面积 E>0 → 4/4 cull；v4 P327 无其 12 个 NDC 顶点；现有 `rival_triangle_kept`/`two_sided=tri.flags&4` 正确，不改 engine；残余仅 tick451 `dword_8287C8` 未直读（5/5 full dump=1）。

所以准确说法（R688）：**oracle-derived state 清单为空（7/7 解决：3 组已解/不再是 state + 4 组 memory-verified per-run）**；`rival_extra_parts` 不再是缺口，`:ORB/:OLB` cull 闭合。仍需按 run 读内存的 per-run 值（name/map/best-lap/cloud）不可跨 run 套用。证据：`build/recon/round683/s4_oraclemem683_REPORT.md`、`round685/s4_hsv685_REPORT.md`、`round686/s4_overlayclean686_REPORT.md`、`round688/s4_extradepth688_REPORT.md`、`round688/s4_orb688_REPORT.md`。


### 4.3 default P207：canonical overlay 已无 `hud_canvas_width`（R686）

- R686 canonical gate 的 P207 PASS（hud_main 868/868、composite 1008/1008、raw 3024/3024）用 `docs/data/round678_tick451_canonical_overlay.json`（= v6d 全字段 + `hud_opponents` 8 行 + `_round666_note`；R686 删 `hud_canvas_width`，50,060 B，sha `da1d1b05…`）。engine 默认物理宽 3840（`dword_853A98` 直读），marker 0.75 = driver scale，final 与 W 无关。
- `hud_opponents.name` 在 R683 同 run tick451 有直接内存读点（per-run）；canonical overlay 的 R505 名单仍是 v4 draw487 glyph UV 反解值。`rival_extra_parts` 已由 R688 depth 谓词 state 化（§4.2）。
- 旧 default（v6d overlay、3840）仍是 P207 numeric FAIL（hud_main 816/868、composite 956/1008、raw 2790/2868）→ 历史对照。
- 即：default 的 7/8 PASS 是「default env + canonical overlay（无 width）」的 gate 基线，不是旧纯 3840 default；width 已不是 state，name 有 per-run 内存读点但 canonical R505 值仍为 v4 反推。


### 4.4 `dword_7C84A4 != 0` 的 pano 高半区支路

`dword_7C84A4 != 0` 时 pano 走
`[out3[i],out2[i],out1[i],out1[i+1]]`、texture `v81>7` 的另一支；tick451 该 dword=0，无该支路
oracle，目前只实现 else 分支；旧 `strip_project` 已无调用（dead-code warning，未删）。

### 4.5 P551 out-of-scope

P551 是 fullscreen presentation blit（BGRA8 flags0，1 draw/6 v/2 tri），不在 primary HUD buffer、
不在 THRASH 场景顶点缓冲中；`UNTRACKED_NOT_COMPARED`、`out_of_scope_pipelines=[P551]`。
`missing_in_scope_pipelines=[]`（8 条 in-scope 全部 present）。它不是可用「通过」掩盖的缺口。

### 4.6 阶段 5 已执行（Round 682；Round 686 重跑）— 未达到观感门槛

R681 时阶段 5 未开始；此后 Round 682 已执行三张参考图对照（report-only）+ 20 项逐项检查 + final-HEAD present 重跑（A 0.220926890 / B 1.050917286）；Round 686 在 R685 engine 后重跑（A 0.247662117 / B 1.024205769；参考 53.018380 / 40.629711 / 41.529386，s2/hud 与 R682 byte-identical，s1 +0.001004 为既有 sky 非确定性，R682→R686 present 变化归因 marker 0.75）。结论未变：参考图观感门槛未达到（MAE 40.630–53.018 / 255、PSNR 11.09–13.75 dB，candidate 偏暗 31–48 级），present report-only、非 PASS；**不得宣布阶段 5 / 整体完成**。详见 [STAGE5_FINAL.md](STAGE5_FINAL.md)、`build/recon/round686/s5_*`。


### 4.7 其它口径边界 / caveat（R687 同步）

- **present 已在 R686 重跑**：R686 `s5-present686` 在 HEAD `1c0f613c`（R685 engine 后）重跑 (A) 0.247662117 / (B) 1.024205769；R681 的 present3 版本 caveat（base `b74df964`）已被 R682/R686 报告取代。present 仍 report-only、非 PASS。
- **present / 参考图非 PASS**：(B) 仍 839,740 px / 10.124180% 差异、max 255（R686；R681 时 846,048 px / 10.200231%）；(A) 0.827643% 差异、max 255 且 oracle 是旧 `nfs4-thrash` replay（不是 retail 真值）。参考图 MAE 53.018380 / 40.629711 / 41.529386 未达到观感门槛（§3.1 / STAGE5_FINAL）。present 不参与 gate。
- **纹理槽只在层签名层面**：未直接比较 texture slot ID/内容；state 是 overlay/state JSON 输入，不是 gate 对内存的独立证明（§2.2）。
- **raw 判据边界**：raw-all 的 UV 用 1e-6 容差、不是逐位；x/y NDC 不计入 raw；spec 在 flag bit3 clear 时忽略；v4 与 engine draw 数不要求相等。
- **6-tick 范围**：只 truedefault/R505/3840 的 6 个 tick（R686 重跑 6/6）；只有 tick451 有 RenderDoc meta，其余 5 个 tick 沿用 tick451 draw list；未覆盖 canonical / w2880 / run8；每 tick 仍 pending [P207,P208]。R686 trace 仅 record 390..397 marker quads 不同（R685 0.75）。
- **legacy 数值不可当验收**：`present_compare.json` 的 `stage4_report_eligible=true` / `gate.status=PASS` 读旧 `dense_audit_results.json`（round308，sha `83db3cdb…`）；`scripts/check_stage4_dense.sh --mode target` 的 PASS 不是当前 HEAD 重新数值通过 dense。
- **阶段 1 已 0 gaps 不等于阶段 4 全过**：Stage1 698/3508/0/0、gaps 0（R686 未变），只表示 dump 账本闭合；不能反推阶段 4 `ready=true`。
- **oracle 列表与 Stage2/3 caveat**：R688 oracle-derived 清单为空（R688 `rival_extra_parts` depth 谓词、`:ORB/:OLB` cull 闭合）；阶段 2/3 closeout 的 caveat 见 §7。


---

## 5. 结论（R681 判定；Round 689 同步到 R688 数字）

1. **数据级**：R688 canonical default + run8（无 K、无 EXTRA_PARTS）+ 6-tick 重跑有可复现工件、哈希、阈值、逐 pipeline 数值与 pending；canonical default numeric+raw PASS 7、pending [P208]；run8 numeric 8/8、raw pending [P208]；6-tick 6/6（6 条）。→ 有可复现报告，非全过。
2. **画面级**：R686 `s5_present686_REPORT.md` 有 (A) 0.247662117 / (B) 1.024205769 的 MAE/PSNR/max/diff px/% 与 marker 0.75 归因；R686 参考图报告 53.018380 / 40.629711 / 41.529386；present report-only、非 PASS、不是参考图对照。→ 有可复现报告（R686 已取代 R672/R682）。
3. **差异**：§4 已明确列出 P208 1 ULP（317/318）及 canonical/w2880 P208 未比较；**oracle-derived state 清单已清空**（R683 内存回填 4 组、R685 解 K、R686 去 width、R688 `rival_extra_parts` depth 谓词 state；`:ORB/:OLB` cull 闭合；0/7 是 R678 旧口径）；`hud_opponents.name` 为 per-run memory-verified（canonical R505 值仍 v4 反推）；`dword_7C84A4` pano 支路；P551 out-of-scope；Phase 2/3 caveat；present/ref 非 PASS、参考观感未达标。
4. **因此**：`PHASE_GOALS.md` 阶段 4「退出门槛」**按字面满足**（R681，带 caveat；数据级+画面级都有可复现报告，未闭环差异已明确列出）；**内部更严格的 `ready=true` gate 仍未满足（P208 pending）**。不等于阶段 4 全量 PASS，也不阻塞阶段 5 的开始；阶段 5 已执行（R682/R686；R688 未重跑）但未达到观感门槛、未宣布完成。
5. 如果团队把 `gate ready=true` 当作阶段 4 的**附加**门槛，则应继续记为 partial（三份 R688 gate `PARTIAL_NOT_READY`）；本文件不改 gate 阈值/配对/raw 判据，也不把 `ready` 改成 true。


### 5.1 PHASE_GOALS blockquote（R681 原文保留，历史数字；R689 已把 R688 addendum 写入 PHASE_GOALS）

> **Round 681 closeout**：阶段 4 的「退出门槛」按字面满足（带 caveat）：数据级三配置 tick451
> gate（canonical default/w2880 各 7/8 numeric+raw PASS、pending [P208]；run8 numeric 8/8、raw
> 7、raw pending [P208]；6-tick 稳定回归）与画面级 `s4-present3`（default 4K vs 旧 pairfinal
> 0.2210；truedefault tick451 1.0509）都有可复现报告，未闭环项见
> [STAGE4_CLOSEOUT.md](STAGE4_CLOSEOUT.md) §4。**内部 `ready=true` 仍未满足**（三份 gate 均
> `PARTIAL_NOT_READY`，P208 为主因：run8 1 ULP；default/w2880 未比较）；本阶段不是全量 PASS，
> 阶段 5 可以开始但未做。

> **Round 686 状态（历史；R689 已把 R688 addendum 写入 PHASE_GOALS）**：canonical default（overlay 无 `hud_canvas_width`）numeric+raw PASS 7、pending [P208]；run8 no-K numeric 8/8、raw pending [P208]；6-tick R686 6/6 numeric+raw PASS；present R686 (A) 0.247662117 / (B) 1.024205769（R682→R686 归因 marker 0.75）；参考图 R686 53.018380 / 40.629711 / 41.529386 未达到观感门槛；oracle-derived 仅 `rival_extra_parts` UNKNOWN；Stage1 698/3508/0/0；阶段 1/2/3 closeout 见 PHASE_GOALS（R680/R681）；内部 `ready=true` 仍未满足（P208）。

> **Round 688 状态（R689 同步）**：canonical default（overlay 无 `hud_canvas_width`、无 `rival_extra_parts` env）numeric+raw PASS 7、pending [P208]；run8 numeric 8/8、raw pending [P208]；6-tick 6/6 numeric+raw PASS；**oracle-derived state 清单为空**（R688 `rival_extra_parts` depth 谓词 state；`:ORB/:OLB` cull 闭合）；present/参考图仍 R686 report-only 数字（R688 未重跑）；Stage1 698/3508/0/0；内部 `ready=true` 仍未满足（P208）。

---

## 6. 本轮操作记录

- 只改文档：新增 `docs/STAGE4_CLOSEOUT.md`；在 `docs/PHASE_GOALS.md` 阶段 4 退出门槛句后加
  上面的简短 blockquote。**未改代码 / gate / 阈值 / 配对 / overlay / config**；未 cargo；
  未重跑 gate/present；未启动游戏；`E:\NFS4` 未碰。
- 只读复算（`sha256sum` / JSON 读取）：`docs/data/round678_canonical_gate_result.json`、
  `docs/data/round678_canonical_default_gate_manifest.json`、`docs/data/round678_tick451_canonical_overlay.json`、
  canonical/w2880/run8/old-default gate JSON 与 trace、`s4_multi673_results.json`、
  `s4_present3_REPORT.md`、present PNG/oracle PNG、`stage4_v4_gate.py`、`s4_multi673_results.json`
  的 `gate_sha256` 对照。数值与既有报告一致（§2.1、§3.1）。本轮未新增 gate 测量。
- `git diff --stat bf8e8479..ff7dc809 -- crates/` 为空（当前 HEAD 与 gate 代码状态一致）；
  `git diff --stat b74df964..ff7dc809 -- crates/` = 2 files / 77 insertions / 15 deletions
  （P447 shadow-strip tile 修复，present3 之后）。
- 执行 `python scripts/check_doc_links.py`（结果见本轮报告）。
- 明细报告：`build/recon/round681/s4_closeout681_REPORT.md`（gitignored，未 commit）。

## 7. Round 687 后记：R686 状态、Stage1 与阶段 1/2/3 closeout

- **本文件的 R681 结论保持**：PHASE_GOALS 阶段 4 字面退出门槛满足（带 caveat），内部 `ready=true` 未满足（P208）；§0–§6 已由 R687 同步刷新 gate 工件哈希、oracle 列表、present/参考数字。R681 当时未开始阶段 5；现在阶段 5 已执行（R682/R686）但未达到观感门槛、present report-only、未宣布完成。
- **Stage1（R680 closeout；R686 仍不变）**：全 layout **698 fields / 3508 B covered / 0 unknown / 0 gaps**；instance unknown 0、max gap 0；**Racer 552 / 2772 (100%) / 0 / 0**；CameraPose 68/400/0/0；RacerInfo 25/112/0/0；AgentBlock 19/104/0/0；FogRegion 18/36/0/0；VRoad 16/84/0/0。R680 在 HEAD `34166dcf` 重跑 extract **EXIT 0**、manifest **269/269**（missing/bad/extra 0；sha `d61cf44e…`；7,568,508 B）、extracted state Racer 552 / CameraPose 68 / RacerInfo 25；旧 stale 输出已被替换。证据 `build/recon/round680/`、`docs/PHASE_GOALS.md` 阶段 1 blockquote。
- **阶段 2 closeout（R679/680；带 caveat）**：`PHASE_GOALS.md` 阶段 2 blockquote：inventory 6369 = **verified 5618 + out_of_scope 751**（lib 514 + thunk 243 − both 6）；partial / analysis_only / untouched 0；`decompiled_ok` 6369/6369；ledger verified 唯一名 5618 == inventory；`check_alignment_policy.py` rc 0；`audit_out_of_scope.py` 40/40。caveat（不得省略）：`sub_44DFD0` mixed-status（gstate 8/8、pairfinal 3/8 partial-lag）；5624 条 verified 表行中 205 条有缺口字样、43 条仅合成/scratch oracle；verified 中 4240 条 `category=unknown`；policy 仅静态检查；账本 5624 行 vs 5618 唯一名（6 个名字各两条 verified 行）、17 个名字仍有旧 `analysis_only` 行、`sub_44DFD0` 行 `|` 未转义。证据 `build/recon/round679/s2_closeout_REPORT.md`、`round680/s2_closedoc680_REPORT.md`。
- **阶段 3 closeout（R680 audit / R681 文档；带 caveat）**：`PHASE_GOALS.md` 阶段 3 blockquote：审计 `99d4a5a0..34166dcf` 的 108 commits，`check_alignment_policy.py` rc 0，commit message 图像指标词命中 0，代码/测试 diff 无新增图像指标判据，新增图片 0；R663 `sub_464C40` partial→verified；反向证据 R666 `b59e57ca` 按 retail H/480 改 minimap 线宽 9px 使旧 replay MAE 变差但修复保留。caveat：policy 静态检查；R663 present 边界事件（worktree HUD 纹理路径 bug，确定性修复）；stage-4 工件在 gitignored `build/recon/`；R660–669 dev-only 回退开关。证据 `build/recon/round680/s3_audit680_REPORT.md`、`round681/s3_closedoc681_REPORT.md`。
- **阶段 4 / 阶段 5 当前状态**：R686 状态见顶部 blockquote 与 [STAGE4_STATUS.md](STAGE4_STATUS.md)；STAGE5_FINAL 的 present/参考数字已由 R687 同步到 R686（R682→R686 present 归因 marker 0.75）。R689 已把 `STAGE4_FINAL.md` 标题/头部更新到 R688（去掉“草案/阶段 5 未开始”历史措辞）。
- **R687 操作与约束**：只改 `docs/STAGE4_STATUS.md`、`docs/STAGE4_CLOSEOUT.md`（本文件）、`docs/STAGE5_FINAL.md`；未改代码/gate/阈值/配对/overlay/config；未 cargo、未重跑 gate/present、未启动游戏、未碰 `E:\NFS4`。`python scripts/check_doc_links.py` 结果见 `build/recon/round687/s4_docsync687_REPORT.md`（gitignored）；worktree `build/tmp/wt_round687_docsync`，branch `round687-s4-docsync`，base `ec2ccd25`。

## 8. Round 689 后记：R688 状态（oracle-derived 清单清空、extra_parts 深度谓词、ORB/OLB 闭合）

- **结论不变**：PHASE_GOALS 阶段 4 字面退出门槛满足（带 caveat）；内部 `ready=true` 仍未满足（P208 唯一 numeric pending；run8 raw 317/318）；阶段 5 已执行（report-only）但参考图观感未达门槛、present 非 PASS；不宣布整体完成。
- **R688 engine 改动（commit `294ab651`→合并 `9548c83c`）**：`rival_extra_parts` 不再来自 overlay/env，改为 **state 谓词** —— `retail_runtime_layers.rs::rival_extra_part_mask_from_state(depth, car_catalog_id)`（`sub_50DD60` v63=0：depth≤80→:OC、≤30→+:OH+:OD、`car_catalog_id==1`（FF50）→+:ODL）+ `rival_car_catalog_id` 映射（FF50=1 / BMW5=6 / P911=14 / LDIA=16 / FM50=31）；`build_rival_mesh` 建超集 `RIVAL_OPTIONAL_PARTS` + 逐顶点 `part_bits`，主 pass/206 pass/clipped dump 都按 active mask 过滤；`lib.rs` 每帧 `depth = camera.retail_basis()[2]·(centre−camera.position)`；删旧 `RIVAL_EXTRA_PARTS` 表、`NFS4_CAPTURED_RIVAL_EXTRA_PARTS` 与 `main.rs` overlay 读取块。5 个新测试；`cargo test -p nfs4-engine --lib` **268 passed**；`cargo build -p nfs4` ok；`cargo clippy -p nfs4-engine --lib` exit 0（仅既有 warnings）。
- **R688 gates（数字与 R686 相同）**：canonical default `build/recon/round688/s4_extradepth688_canon_gate.json`（sha256 `b37ebb47dada704a3c68e6d2acae3927fd39dc2140cfd69d1b9f9ab6b5596b6d`；trace `s4_extradepth688_canon_actual.bin` sha `0d5b1a1e33de83431bc1d4a36d7543076379ec516cda56bce369e1d38d98ee22`；env sha `22d6bfb78aead0dd5e05cc1c187f63c2219a404b79c6fd64da262f29dc9267ef`）→ numeric+raw PASS 7、pending [P208]、raw pending []；P207 composite 1008/1008、raw 3024/3024；P208 `UNTRACKED_NOT_COMPARED`（5/106）。run8 `build/recon/round688/s4_extradepth688_run8_gate.json`（sha `a36653f589d348f472bb7632cb04c86dd26277f95aad713ade433674983ad4d5`；trace sha `70641fdbb56e91f5b7267446eef5971191b87f48fbb3c038c11721dff3acffd1`；overlay `s4_extradepth688_run8_overlay_no_parts.json` sha `3a1f8d5bccf81b873a82740e18708fab71bcc05acd69b162e3a924581def5fc3`；env sha `ff5bc4cd970aa6209ab0f2fc7b8f902dbb698f5a757c68bd12c9b8da80223520`）→ numeric 8/8、pending []、raw PASS 7、raw pending [P208]（317/318），P327 6478/19434、P328 1754/5262 raw PASS。6-tick `build/recon/round688/sixtick/s4_extradepth688_gate_tick{451,453,459,460,461,462}.json` → 每 tick 6/6 numeric+raw PASS、pending [P207,P208]。与 R686 gate JSON 非 hash 字段 0 diff（canon 37 / run8 38 条 diff 全为 inputs 路径 + process hash）。`s4_extradepth688_finalgate.json`（sha `2a16b84c…`）61/61 checks；`nfs4_extradepth688.exe` sha `28f7ee4a…`（10,260,480 B）。
- **trace 对比**：640/640 records，Rvx 顶点 payload 0 diff；438 条 record 只 `first_index/first_vertex` 偏移（超集顶点缓冲所致）。`NFS4_RIVAL_PART_DEBUG=1` 实跑 masks：canon `0x07,0x0f,0x01,0x01,0x01,0,0`；run8 `0x07,0x07,0x01,0x09,0x01,0,0`。
- **`:ORB/:OLB` cull 闭合（`s4-orb688`，67/67 checks，只读无 commit）**：FF50 `:OLB` tri1506/1507、`:ORB` tri1508/1509 FCE flags 0x11 → `0x11&4==0` → runtime byte7 bit0=0 → 1-sided；`sub_4F0A70` 在 `dword_823C88=0` 下 `v7 = no-clip16 && (E>0)` → 四个 tri 的 E 全正（R505 +0.9634/+0.9799/+0.9060/+0.8909 px²；run8 +0.1867/+0.1882/+0.0466/+0.0462 px²）→ 4/4 cull。v4 P327 无其 12 个 NDC 顶点；retail predicate 对 engine 已选 FF50 三角逐三角比对 0 不一致（R505 899 tri/kept 535；run8 843/526）→ 现有 `rival_triangle_kept`/`two_sided=tri.flags&4` 已一致，**不改 engine**；残余仅 tick451 `dword_8287C8` 未直读（5/5 full dump=1）。
- **oracle-derived state 清单 = 空（7/7 解决）**：`hud_canvas_width` 非 state；`rival_primary_k` R685 整数 HSV 公式；`hud_opponents.name`/`hud_map_mode`/`hud_best_lap_ticks`/cloud grid R683 同 run tick451 memory-verified（per-run）；`rival_extra_parts` R688 state 谓词。
- **R689 操作与约束**：只改 `docs/STAGE4_STATUS.md`、`docs/STAGE4_FINAL.md`、`docs/STAGE5_FINAL.md`、`docs/STAGE4_CLOSEOUT.md`、`docs/PHASE_GOALS.md`（R688 addendum）；未改代码/gate/阈值/配对/overlay/config；未 cargo、未重跑 gate/present、未启动游戏、未碰 `E:\NFS4`。`python scripts/check_doc_links.py` 见 `build/recon/round689/s4_docsync689_REPORT.md`；worktree `build/tmp/wt_round689_docsync`，branch `round689-s4-docsync`，base `9bac83ac`。
