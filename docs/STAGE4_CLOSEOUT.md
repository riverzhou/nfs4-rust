# 阶段 4 closeout（Round 681）：PHASE_GOALS 字面退出门槛满足（带 caveat）；内部 gate `ready=true` 仍未满足

日期：2026-12-25（Round 681）。base：`ff7dc809`。worktree：`build/tmp/wt_round681_s4close`，
branch：`round681-s4-closeout`。本轮只写文档：未改代码、未 cargo、未重跑 gate/present、未启动游戏。

相关文档：[PHASE_GOALS.md](PHASE_GOALS.md) 阶段 4「真正验收 / 退出门槛」、
[STAGE4_FINAL.md](STAGE4_FINAL.md)、[STAGE4_STATUS.md](STAGE4_STATUS.md)、
[Round 678 交接](HANDOFF_2026-12-21_ROUND678.md)、[Round 680 交接](HANDOFF_2026-12-21_ROUND680.md)。
本轮读过的证据报告（均在 gitignored 的 `build/recon/`）：
`build/recon/round677/s4_exitcheck_REPORT.md`、`build/recon/round672/s4_present3_REPORT.md`、
`build/recon/round678/s4_oracleaudit_REPORT.md`、`build/recon/round678/s4_canonoverlay_REPORT.md`、
`build/recon/round673/s4_multi673_REPORT.md`。

**判定一句话**：按 `docs/PHASE_GOALS.md` 阶段 4「退出门槛」的字面要求 ——「引擎独立场景路径与内存
dump / Vulkan 帧在数据级和画面级都有可复现报告，并明确哪些差异未闭环」—— **满足（带 caveat）**。
内部更严格的数值 gate `ready=true` **仍未满足**（三份 gate 都是 `stage4_v4_gate PARTIAL_NOT_READY`，
P208 pending）；本文件不声称数值全过，也不声称 state 已全内存化。**阶段 5 可以开始**；阶段 5 本身未开始。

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

### 0.2 三份 gate 的一页快照（本轮只读复核，未重跑）

三份 JSON 都 `status="stage4_v4_gate PARTIAL_NOT_READY"`、`ready=false`、
`missing_in_scope_pipelines=[]`、`out_of_scope_pipelines=["P551"]`、
`all_v4_pipelines_present=[207,208,327,328,447,448,537,538,551]`。

| 配置 | 当前 gate JSON / oracle | numeric PASS | numeric pending | raw-bit PASS | raw pending | ready |
|---|---|---|---|---|---|---:|
| **canonical default（当前 default 基线）** | [round678_canonical_gate_result.json](data/round678_canonical_gate_result.json)（= `build/recon/round678/canon_gate_default.json`）；R505 v4 oracle | **7**：P207,P327,P328,P447,P448,P537,P538 | **P208** | **7**（同左） | **[]** | false |
| w2880 + hud_opponents | `build/recon/round672/lead_gate_w2880.json`；R505 v4 oracle | 7（同左） | P208 | 7（同左） | [] | false |
| run8 oracle v2 | `build/recon/round672/run8final2_gate_v2.json`；run8 v4 oracle | **8/8**：P207,P208,P327,P328,P447,P448,P537,P538 | **[]** | **7**：P207,P327,P328,P447,P448,P537,P538 | **[P208]** | false |
| 旧 default（v6d overlay，3840；历史对照） | `build/recon/round672/lead_gate_truedefault.json`；R505 v4 oracle | 6：P327,P328,P447,P448,P537,P538 | P207,P208 | 6（同左） | [] | false |

- **canonical default / w2880 只差 P208**（`UNTRACKED_NOT_COMPARED`，best overlap 5/106，
  `counts_equal=false`）；**run8 只差 P208 的 raw 1 ULP**（numeric 8/8、raw 317/318）。
- 旧 default（3840）的 P207 numeric FAIL（hud_main 816/868、composite 956/1008、raw 2790/2868）
  是历史对照；Round 678 起当前 default gate 是「default env + canonical tick451 overlay」的
  canonical default 基线（P207 composite 1008/1008、raw 3024/3024）。
- canonical default 与 w2880 的全部非 hash / 非 inputs-path 字段相同（同一 R505 oracle、同一
  overlay 内容）；canonical 不设 `NFS4_HUD_CANVAS_WIDTH`，2880 来自 overlay 字段。

### 0.3 逐条对照 PHASE_GOALS

| PHASE_GOALS 条款 | 本轮判定 | 一句话依据 |
|---|---|---|
| 真正验收 1：用阶段 2 对齐的函数/数据独立重建发车倒计时场景（发车格、相机投影、天空、HUD、灯、倒计时状态） | **完成（带 caveat）**：独立引擎场景路径可运行、出数出图；**「全部 state 来自内存」未完成** | 8 条 in-scope pipeline 全部 present；canonical default 与 w2880 7/8 numeric+raw PASS（pending P208），run8 numeric 8/8（raw pending P208）；state 仍有 7 组 oracle-derived（0/7 有同 run 直接内存证据，§1.4） |
| 真正验收 2：先做 journal draw 级数值对账（覆盖像素 draw 号、顶点 Rvx/UV/color、state、纹理槽、z/rhw） | **有可复现报告；对账并非全过** | 三份 tick451 gate + 6-tick 稳定回归，逐三角形/属性/z/rhw 数值判据在 §2；P208 与 P207 的差异见 §4；纹理槽只在「层签名」层面、state 是 overlay 输入 |
| 真正验收 3：最后做 Vulkan present 对比，报告 MAE/最大差/差异像素；差异先数值对账定位，不扫图调参 | **有可复现报告；非 PASS** | `s4_present3_REPORT.md` 的 (A)/(B) 有 MAE/PSNR/max/diff px 与数值归因；present report-only，不参与 gate；§3 |
| **退出门槛**：引擎独立场景路径与内存 dump / Vulkan 帧在数据级和画面级都有可复现报告，并明确哪些差异未闭环 | **按字面满足（带 caveat）** | 数据级 §2、画面级 §3 都有命令+哈希+结果；未闭环差异逐项列在 §4；**不等于 `ready=true`** |
| 内部 gate `ready=true` | **未满足** | 三份 gate 均 `PARTIAL_NOT_READY`；default/w2880 pending P208、run8 raw pending P208 |

---

## 1. 真正验收 1 — 独立重建倒计时场景

### 1.1 重建的是什么

三条 tick451 gate 的 state 都是同一倒计时状态（本轮只读复核 state JSON）：

- canonical default / w2880（R505）：`build/recon/round672/lead_state_truedefault.json` ——
  `sim_tick=451`、`lap=1/2`、`position=8/8`、`racers=8`、`time_s=0.0`、`best_s=93.1875`、
  `countdown_s=0.953125`、`speed_kmh=0.0`、`finished=false`。
- run8：`build/recon/round672/run8final2_state_v2.json` —— 同上，`best_s=93.84375`
  （= 6006/64，与 run8 `hud_best_lap_ticks=6006` 对应）。

这是**引擎自己的场景路径**（`--config configs/state_bridge_grid.yaml --width 960 --height 540
--frames 2` + `NFS4_CAPTURED_STATE_OVERLAY` 等输入；输出 `NFS4_ACTUAL_DRAW_TRACE` 顶点记录），
不是把 journal 的 sky/HUD/scene draws overlay 到旧引擎画面上。它覆盖：8 个发车格 racer、
相机投影（`sub_454100` 对齐的 view affine）、天空/云（P207 sky + P208 cloud）、HUD（P207 hud_main
+ fade）、倒计时灯（P537 start-light panel、P538 go glow）、阴影/路面/对手主 pass（P447/P327/P328）
等 in-scope pipeline；全部 9 个 v4 pipeline（含 P551）都 present。

**canonical default 逐 pipeline 复核**（本轮从 `docs/data/round678_canonical_gate_result.json`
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
- 6-tick（truedefault/R505、3840、960×540，state 从 tick451 到 tick462）：
  tick 451/453/459/460/461/462 的 `sim_tick` 与 `countdown_s` 连续
  （0.953125 → 0.921875 → 0.828125 → 0.8125 → 0.796875 → 0.78125）；
  6/6 tick 的 numeric+raw PASS 都是 P327,P328,P447,P448,P537,P538；
  每 tick `pending=[P207,P208]`、`raw pending=[]`、`ready=false`。这是已修 6 条 pipeline 的
  跨 tick 稳定性回归，**不是** 8 条全过（P207/P208 每 tick 仍 pending）。

### 1.2 独立重建的依据（公式/函数层）

已对齐算法与证据的完整清单在 [STAGE4_FINAL.md](STAGE4_FINAL.md) §3（depth law `sub_456C00` /
`sub_511120` / `sub_4584F0`；view affine `sub_454100`；screen clipper `sub_4584F0` / `sub_456C00`；
sector/LOD `sub_435280` / `sub_437770` / `sub_434690`；rival main `sub_50DD60`；206 dark / 车牌 /
tint；阴影条带 `sub_5099C0` / `sub_54BB90` / `sub_4E9A50` / `sub_509BE0`；sky `sub_4CB1B0` /
`sub_4CB810`；HUD main / minimap / text / time 等）。本条只确认这些函数/数据已被独立引擎路径
调用并产出可对账的 trace——每条的具体公式证据不在此重复。

### 1.3 本条判定

**完成（带 caveat）**：独立于 journal overlay 的引擎倒计时场景路径存在、可运行、可出 trace 与
4K 图；canonical default 与 w2880 的 7/8 in-scope pipeline numeric+raw PASS、run8 numeric 8/8。
**但**「所有输入 state 都从内存 dump 直接读」这一更强的说法不成立：§1.4 的 7 组 state 仍是
oracle-derived（0/7 具备同 run 同 tick 直接内存证据）。因此「独立重建场景」成立，
「纯内存 state 的全独立重建」仍是 partial。

### 1.4 仍未内存化的 state（Round 678 `s4-oracleaudit`，本轮只读复核）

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

---

## 2. 真正验收 2 — draw 级数值对账（数据级）

### 2.1 报告/工件与哈希（本轮只读复算 sha256，与既有记录一致）

| 工件 | sha256（本轮复算） | 说明 |
|---|---|---|
| `docs/data/round678_canonical_gate_result.json` = `build/recon/round678/canon_gate_default.json` | `d2ee989d6917d65f1f45c5dbf441a7c329ec6c14e8269d4f8ecf1b5ef5785dc6` | canonical default gate（当前基线） |
| `build/recon/round678/canon_actual_default.bin` | `fe638e62fc2c09f70207290439b8ac849aae2ef7d373bab11969bad4fa3128de` | canonical default engine trace（1,041,600 B） |
| `docs/data/round678_tick451_canonical_overlay.json` | `e95c74e3c63d108d863428ecdabeda9845ce3a8804628f01faddbabe954983e4`（CRLF 工作文件） | canonical overlay（= round666 tick451 overlay 逐字节同） |
| `build/recon/round672/lead_gate_w2880.json` | `48b5c96d3e3e1d7f3f3de036a1bebfeb6e31b76fee350b1a538abe4e009829a6` | w2880 gate |
| `build/recon/round672/lead_actual_w2880.bin` | `c41c7a62277fccf9dd71057b4b5456de5cdc14626da91cac6aae63f2966845ba` | w2880 engine trace |
| `build/recon/round672/run8final2_gate_v2.json` | `b9157b32eefd76df4c0330588dd5fc63614111c9dbfd5dae2e532c1fda3ca89e` | run8 v2 gate |
| `build/recon/round672/run8final2_actual_v2.bin` | `67c85b8989c17c581aa5d107121112b2c4686650dc24ac64392d247ac806800f` | run8 engine trace |
| `build/recon/round672/lead_gate_truedefault.json` | `07f4de73b076efb29e0ca224dbddcb34ba2fde0a5e02dc93cb5e409f9b5ba520` | 旧 default（历史对照） |
| `build/recon/round672/lead_actual_truedefault.bin` | `9ad5fe2b4f8262b82b1cbf7e4e4cf0a7e6ba1b5905c5873281e5ad6b16b7f619` | 旧 default trace |
| `build/recon/round673/s4_frames/s4_multi673_results.json` | `243a6ba4882024fbda625bbec3557537c20381bf72d87f15ad18df25f6ac37fe` | 6-tick 结果 |
| `tools/memory_recon/stage4_v4_gate.py` | `5b8dba50432b627be0ce8e0f786ba88029dd51fb2b9724d69c4c7d362011f3b5` | gate 工具（与 6-tick 的 `gate_sha256` 一致） |
| R505 v4 VB `build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin` | `076db852b00bcf35dd1c41f4eef3729e2d08f4ef95b15640e06b970e2c59e314` | R505 oracle VB |
| run8 v4 VB `build/recon/round666/s4_locator/run8/hud_buffers/primary_seq3720_tick451.bin` | `1dc1ede4671393dea63accac37483733e8907817c4434eb7e731f7deb0a280e2` | run8 oracle VB |

- **当前 HEAD 的引擎/门工具代码状态与 gate 工件一致**：`git diff --stat bf8e8479..ff7dc809 -- crates/`
  为空（Round 672 合并后到 HEAD 无 engine 改动）；`tools/memory_recon/stage4_v4_gate.py` 的 sha256
  与 Round 673 6-tick 记录的 `gate_sha256` 相同（阈值/配对/raw 判据未改）。
- `docs/data/round678_canonical_gate_result.json` 与运行工件 `canon_gate_default.json` 同为 sha
  `d2ee989d…`（本轮复算相同）；Round 678 manifest 记录的 `gate_json_sha256` 一致。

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

### 2.3 三配置与 6-tick 的复核状态

- **canonical default**：numeric/raw PASS 7、pending P208；P207 composite 1008/1008、
  hud_main 868/868、sky 132/132、fade 8/8、raw 3024/3024；P208 `UNTRACKED_NOT_COMPARED`
  （best overlap 5/106、v4only 101、best-overlap engine-only 101、coverage 0.04717、
  `counts_equal=false`）。
- **w2880**：与 canonical default 全部非 hash/非 inputs-path 字段相同（7/8、pending P208）。
- **run8 v2**：numeric 8/8、pending []；raw PASS 7、raw pending [P208]；P208 matched 106/106、
  318/318 v、`z_exact=318`、`rhw_exact=317`、`color_exact=318`、`uv_exact=318`、
  `raw_all_exact=317/318`、`failed_checks=[]`、`numeric_gate_status=PASS`、
  `raw_bit_exact_status=NOT_EXACT`。唯一坏点（`run8final2_residuals_v2.json`）：
  `v4_idx=164 / eng_idx=163`、v4 draw 2（P208 cloud grid）；
  oracle `rhw=0x3b140d53` vs engine `0x3b140d52`（1 ULP，`rhw_abs_max=2.3283064365386963e-10`）；
  u/v 各 1 ULP（`0x40d7c57d`/`0x40d7c57e`、`0x40b5999e`/`0x40b5999f`，`uv_diff=4.76837158203125e-07`
  < 1e-6，uv 计数仍 318/318）；z 双方 `0x3f7f898f` exact、color exact。
- **6-tick**（`build/recon/round673/s4_frames/s4_multi673_results.json`；base `2bd16c1a`；
  960×540、truedefault 默认 3840，overlay 无 `hud_canvas_width`）：

| tick | seq | state sim_tick / countdown_s | numeric+raw PASS（6 条） | pending | raw pending | ready |
|---:|---:|---|---|---|---|---:|
| 451 | 403 | 451 / 0.953125 | P327,P328,P447,P448,P537,P538 | P207,P208 | [] | false |
| 453 | 404 | 453 / 0.921875 | 同上 | P207,P208 | [] | false |
| 459 | 405 | 459 / 0.828125 | 同上 | P207,P208 | [] | false |
| 460 | 406 | 460 / 0.8125 | 同上 | P207,P208 | [] | false |
| 461 | 407 | 461 / 0.796875 | 同上 | P207,P208 | [] | false |
| 462 | 408 | 462 / 0.78125 | 同上 | P207,P208 | [] | false |

  `summary.status="stage4_v4_gate PARTIAL_NOT_READY"`、`summary.ready=false`、
  `all_p327_p328_raw_pass=true`、`default_gate_results_identical_across_six_ticks=true`。
  与 Round 672 lead default tick451 的 scored pipeline 指标逐字段相同（`tick451_all_scored_pipelines_equal_round672_lead=true`）。
  **范围限制**：6 个 tick 的 v4 buffer 来自同一张 R505 capture，只有 tick451 有 RenderDoc meta、
  其余 5 个 tick 沿用 tick451 的 draw list；只覆盖 truedefault/R505/3840，未覆盖 canonical、w2880、
  run8。

### 2.4 复现命令（与 STAGE4_FINAL §7 相同；本轮未重跑，只读复核了哈希）

在仓库根执行；`ready=false` 时 gate 退出码 1 是既有行为。

```bash
# canonical default gate（当前 default 基线；pending P208，exit 1 预期）
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round678/canon_actual_default.bin \
  --v4-vb build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin \
  --meta build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl \
  --out-json build/recon/round681/s4_stage4final_gate_canonical_default_repro.json

# w2880（同命令，换 trace）
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round672/lead_actual_w2880.bin \
  --v4-vb build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin \
  --meta build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl \
  --out-json build/recon/round681/s4_stage4final_gate_w2880_repro.json

# run8 oracle v2
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round672/run8final2_actual_v2.bin \
  --v4-vb build/recon/round666/s4_locator/run8/hud_buffers/primary_seq3720_tick451.bin \
  --meta build/recon/round667/run8_oracle_meta.jsonl \
  --out-json build/recon/round681/s4_stage4final_gate_run8_repro.json

# 6-tick（truedefault/R505；详见 build/recon/round673/s4_multi673_REPORT.md §6）
python build/recon/round673/s4_frames/run_tick.py 451 453 459 460 461 462
python build/recon/round673/s4_frames/summarize_round673.py
```

gate 输入 overlay/env：canonical default 用 `docs/data/round678_tick451_canonical_overlay.json`
（`NFS4_CAPTURED_STATE_OVERLAY`，不设 `NFS4_HUD_CANVAS_WIDTH`；env 配方见
[round678_canonical_default_gate_manifest.json](data/round678_canonical_default_gate_manifest.json)）；
w2880 用 `build/recon/round666/tick451_state_overlay.json` + 该 env；run8 用
`build/recon/round672/run8_overlay_full.json` + `NFS4_CAPTURED_CLOUD_GRID_RUN8=1`（完整 env 见
`build/recon/round672/s4_run8final2_run.py` 的 v2 跑法）。gate 生成命令与阈值自述在各 gate JSON 的
`threshold_source` / `inputs`。

### 2.5 本条判定

**draw 级数值对账报告可复现、存在且覆盖**：三配置 tick451 gate + 6-tick（每条都有输入哈希、gate
工具哈希、阈值、逐 pipeline matched/z/rhw/color/uv/raw 数值、pending 列表）→ 满足字面「数据级
有可复现报告」。**但结果不是全过**（P208 pending、default/w2880 的 P208 未比较），且纹理槽/state
只到上述口径（§2.2）——这些都在 §4 明确列出。故本条是「**有报告，非全量通过**」，不写成
「全部数值已对齐」。

---

## 3. 真正验收 3 — Vulkan present（画面级，report-only）

### 3.1 报告与结果（Round 672 `s4-present3`；Round 673–680 未重跑 present）

报告：`build/recon/round672/s4_present3_REPORT.md`（332 行）。两次 4K（3840×2160）run 的日志都
打印 `retail HUD main textures: atlas=yes font=true marker=true`（非 fallback HUD）。

| 对比 | 引擎 PNG sha256 | oracle PNG sha256 | RGB MAE | PSNR RGB | max | diff px / % |
|---|---|---|---:|---:|---:|---:|
| **(A) default state 4K vs pairfinal** | `present_engine_4k.png` `fa9180934e2c4dc0aab934c4b6699aafbd2c7d2574d3304074bc0890ff70d181` | `pairfinal.rdc_4k.png` `4cca14b7eb194d04fec382551653a721e0e91405152e4327c8b8eb29cbd55e9c` | **0.221033509** | 34.538934 dB | 255 | 62,180 / 0.749662% |
| **(B) truedefault tick451 4K vs tick451 retail PNG** | `present_engine_4k_truedefault.png` `f6f962194bdcfab665737032e12784215c7649aaba14c5771ef3b3543d6be024` | `same_run_4k.png` `5a48141e7cd33c00a641008b871e2ab6a562d541c9c5f2c089f4ad067fb34f91` | **1.050917286** | 31.154960 dB | 255 | 846,048 / 10.200231% |

- (A) RGBA MAE 0.165775131，alpha-only diff 0；**变差** 0.004764500 → 0.221033509（约 46.4×）、
  PSNR 56.901990 → 34.538934 dB。class 诊断：HUD MAE 1.052217 / err share **94.18%**，
  scene 0.020013 / 5.82%，sky 0.00000379 / 0.0003%；单 draw 6989 占 74.81% err share。
- (A) 的归因（报告实测）：左上 minimap 绿色网格线宽 **5 px → 9 px**（2160 高，y=250/300/330
  三条横线），对应 commit `b59e57ca`「minimap line half-width is retail THRASH H/480
  (9px at 2160)」。即**内存推导的 line-width 修复**让默认 state 与旧 `pairfinal.rdc_4k.png`
  （旧 `nfs4-thrash` in-house replay，**不是 retail 真值**）分叉；没有据旧 oracle 把线宽调回 5 px。
- (B) 相对 Round 664 变好（RGB MAE −0.208787、PSNR +1.628 dB、diff px −43,264），但**仍不是验证
  通过**：10.2% 差异像素、max 255；报告归因剩余主要是 state 差异（HUD 名单/minimap 线宽/marker/
  镜像内容等）与少量未闭环几何。oracle `same_run_4k.png` 是 round505 的同一 run retail present
  抓帧（same-run 由 round505 `same_run.rdc` / `verify.json` 证明；工具 note 的 filename class 是
  unknown）。`pairfinal.rdc_4k.png` 是旧 replay，不是 retail 真值。
- 两个对比的 RGBA MAE：0.165775131 / 0.788187964；alpha-only diff 都是 0。
  full JSON：`build/recon/round672/present_compare.json`（sha
  `f982d90da088012eeb393b678c8e49efa97412f269b7389b94e7cfba2e11d649`）与
  `build/recon/round672/present_compare_truedefault_vs_tick451_retail.json`（sha
  `88846e3cd8ae0918338c7e71e96f5cf90d4f5dc63884fb975cc735ed11e47005`）本轮只读复核指标一致。

### 3.2 复现命令（与报告 §1 相同；本轮未重跑）

```bash
# (A) 标准 stage4 present wrapper：清空 NFS4_*，只 export NFS4_RETAIL_DEPTH=1
bash scripts/check_stage4_present.sh --out-dir build/recon/round672

# (B) round657 truedefault env 的 4K run（脚本来自 round664，输出改到 round672）
python build/recon/round672/run_truedefault_4k.py

# 对比（工具：tools/memory_recon/stage4_present_compare.py）
python tools/memory_recon/stage4_present_compare.py \
  build/recon/round672/present_engine_4k.png \
  build/recon/journals/pairfinal.rdc_4k.png \
  --json build/recon/round672/present_compare.json
python tools/memory_recon/stage4_present_compare.py \
  build/recon/round672/present_engine_4k_truedefault.png \
  build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png \
  --json build/recon/round672/present_compare_truedefault_vs_tick451_retail.json
```

4K run 用主 root `target/debug/nfs4.exe`（sha256
`ff2210515292a261ece140990c602bb69307b1093d5e2f633011d706da438f22`，10,266,624 B），
`--config configs/state_bridge_grid.yaml --width 3840 --height 2160 --frames 2 --screenshot …`；
(A) 的 default state probe 图与 wrapper 图 sha 相同（`fa918093…`），(A) state `sim_tick=4`、
countdown 7.9375 s；(B) state `sim_tick=451`、position 8/8、countdown 0.953125 s。

### 3.3 可复现性的版本 caveat（本轮新明确的未闭环点）

`present3` 的两次 4K run 的 base 是 **`b74df964`（10:19）**，而三份 gate 的当前代码状态是
**`bf8e8479`（10:27，Round 672 shadow strip UV tile 修复合并）**；`b74df964..bf8e8479` 有
`crates/nfs4-engine/src/lib.rs`（11 行）与 `crates/nfs4-engine/src/retail_markings.rs`
（81 行，+77/−15）的 P447 shadow-strip tile 公式改动。`bf8e8479..ff7dc809 -- crates/` 为空。
即：**present 报告是先于 P447 tile 修复的代码状态，当前 HEAD 未重测 present**。对 R505 的
P447 gate，tile 修复前后都 raw 1536/1536 PASS，但 uv abs max 2.384e-7 → 3.576e-7
（仍 <1e-6）；这是否改变任何 present 像素**未测量**。另外 (B) 用的是 truedefault 3840 state
（round657 env），不是当前 canonical default（overlay width 2880）的 state。
→ 所以 present 级报告在**钉住 base `b74df964` + 现有 PNG/JSON 哈希**的意义上可复现，但**不是
当前 HEAD / canonical state 的重新测量**；这一点列入 §4 未闭环清单，不隐藏在「可复现」里。

### 3.4 本条判定

**画面级可复现报告存在**：`s4_present3_REPORT.md` 给出 (A)/(B) 的 MAE/PSNR/max/diff px/% 与
数值归因，工件与命令齐全（§3.2）。**但它不是 PASS**：(B) 仍 10.2% 差异像素，present 是
report-only、不参与 gate；且 present3 早于一个 engine 改动、未在 HEAD/canonical state 重测。
按 PHASE_GOALS 字面「有可复现报告 + 明确差异」满足；按「差异已闭合」不满足。

---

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
- 因此仍 **不能声称 `ready=true`**；这是三份 gate 均 `PARTIAL_NOT_READY` 的直接原因。

### 4.2 oracle-derived state：6/7 UNKNOWN（0/7 有同 run 同 tick 直接内存证据）

Round 678 `s4-oracleaudit`（§1.4 表）：`hud_canvas_width=2880`（读点 `dword_853A98`，现有内存读
全是 3840）、`hud_opponents.name`（v4 glyph UV，读点 `0x7C4D64+0x70i` 未同 run 采）、
`rival_primary_k`（v4 颜色簇，raw_ad4 全 offset 扫描 0 命中）、`hud_map_mode=1`（v4 几何，
`0x7C3DB4` 未同 run 采）、`rival_extra_parts`（v4 counts + probe）、R505 tick451 cloud grid
（v4 312v 表，per-run RNG）—— 6 组 **UNKNOWN**；run8 `hud_best_lap_ticks=6006` 是 **FILE/LAYOUT**
（RECORDS.DAT + 532 B/record 布局 + v4 UV 交叉验证；缺同 run `dword_7C4B28` 读）。
`paint_hsv→206 dark` 公式 UNKNOWN。多数 state 仍是内存来的（racer pos/raw_ad4、camera、
v6d_models、opponents rank/grid_slot/paint_hsv、run8 tick450 cloud grid），但是上述 6 组不是。

### 4.3 default P207 需 canonical overlay（`hud_canvas_width` 2880 是 v4 反推）

- 当前 canonical default gate 的 P207 PASS（hud_main 868/868、composite 1008/1008、raw 3024/3024）
  用的是 `docs/data/round678_tick451_canonical_overlay.json`：在 v6d overlay 全字段上加了
  `hud_canvas_width: 2880` + `hud_opponents` 8 行（+ `_round666_note`）。`hud_canvas_width=2880`
  是 v4 draw478 marker 几何反推（45/63 px），**没有 `dword_853A98` 的同 run raw 内存证据**
  （已有内存读全为 3840）；`hud_opponents.name` 也是 v4 draw487 glyph UV 反解。
- 旧 default（v6d overlay、3840）仍是 P207 numeric FAIL（hud_main 816/868、composite 956/1008、
  raw 2790/2868、`composite_scope_granted=false`）→ 历史对照。
- 即：**default 的 7/8 PASS 是「default env + canonical overlay」的 gate 基线，不是旧的纯 3840
  default，也不表示 width/name 已内存化**。

### 4.4 `dword_7C84A4 != 0` 的 pano 高半区支路

`dword_7C84A4 != 0` 时 pano 走
`[out3[i],out2[i],out1[i],out1[i+1]]`、texture `v81>7` 的另一支；tick451 该 dword=0，无该支路
oracle，目前只实现 else 分支；旧 `strip_project` 已无调用（dead-code warning，未删）。

### 4.5 P551 out-of-scope

P551 是 fullscreen presentation blit（BGRA8 flags0，1 draw/6 v/2 tri），不在 primary HUD buffer、
不在 THRASH 场景顶点缓冲中；`UNTRACKED_NOT_COMPARED`、`out_of_scope_pipelines=[P551]`。
`missing_in_scope_pipelines=[]`（8 条 in-scope 全部 present）。它不是可用「通过」掩盖的缺口。

### 4.6 阶段 5 未做

`PHASE_GOALS.md` 阶段 5「最最后核对参考图」未开始：未打开三张参考图做验收/回归报告，无阶段 5
报告。本 closeout 只说明阶段 4 字面门槛满足、**可以开始**阶段 5；阶段 5 本身仍未完成。

### 4.7 其它口径边界 / 本轮新列出的 caveat

- **present3 不在当前 HEAD 代码状态**：base `b74df964`，早于 `bf8e8479` 的 P447 shadow-strip
  tile 修复（lib.rs 11 行 + retail_markings.rs 81 行，+77/−15）；当前 HEAD 未重测 present
  （§3.3）。当前 HEAD 相对 `bf8e8479` 无 crates 改动。
- **present 非 PASS**：(B) 仍 846,048 px / 10.200231% 差异、max 255；(A) 0.749662% 差异、max 255
  且 oracle 是旧 `nfs4-thrash` replay（不是 retail 真值）。present 不参与 gate。
- **纹理槽只在层签名层面**：未直接比较 texture slot ID/内容；state 是 overlay/state JSON 输入，
  不是 gate 对内存的独立证明（§2.2）。
- **raw 判据边界**：raw-all 的 UV 用 1e-6 容差、不是逐位；x/y NDC 不计入 raw；spec 在 flag
  bit3 clear 时忽略；v4 与 engine draw 数不要求相等。
- **6-tick 范围**：只 truedefault/R505/3840 的 6 个 tick；只有 tick451 有 RenderDoc meta，其余
  5 个 tick 沿用 tick451 draw list；未覆盖 canonical / w2880 / run8；每 tick 仍 pending
  [P207,P208]。
- **legacy 数值不可当验收**：`present_compare.json` 的 `stage4_report_eligible=true` /
  `gate.status=PASS` 读旧 `dense_audit_results.json`（round308，sha `83db3cdb…`）；
  `scripts/check_stage4_dense.sh --mode target` 的 PASS 不是当前 HEAD 重新数值通过 dense。
- **阶段 1 已 0 gaps 不等于阶段 4 全过**：Stage1 698/3508/0/0、gaps 0，只表示 dump 账本闭合；
  不能反推阶段 4 `ready=true`。

---

## 5. 结论

1. **数据级**：三配置 tick451 gate + 6-tick 的可复现工件、哈希、阈值、逐 pipeline 数值与
   pending 已齐；数值/raw 判据未改，当前 HEAD 与 gate 代码状态一致。→ 有可复现报告。
2. **画面级**：Round 672 `s4-present3` 有 (A)/(B) 的 MAE/PSNR/max/diff px/% 与数值归因；
   但 present 是 report-only、非 PASS，且 present3 早于 `bf8e8479` 未在 HEAD/canonical state
   重测。→ 有可复现报告（钉住 base `b74df964` 工件）。
3. **差异**：§4 已明确列出 P208 1 ULP（317/318）及 default/w2880 未比较、oracle-derived state
   6/7 UNKNOWN（0/7 直接内存）、default P207 需 canonical overlay（width 2880 v4 反推）、
   dword_7C84A4 pano 支路、P551 out-of-scope、阶段 5 未做，以及 present 版本/口径 caveat。
4. **因此**：`PHASE_GOALS.md` 阶段 4「退出门槛」**按字面满足**（数据级+画面级都有可复现报告，
   未闭环差异已明确列出）；**内部更严格的 `ready=true` gate 仍未满足（P208 pending）**。这不
   等于阶段 4 全量 PASS，也不阻塞阶段 5 的开始（阶段 5 未开始，只是现在可以开始）。
5. 如果团队把 `gate ready=true` 当作阶段 4 的**附加**门槛，则应继续记为 partial（三份 gate
   `PARTIAL_NOT_READY`）；本文件不改 gate 阈值/配对/raw 判据，也不把 `ready` 改成 true。

### 5.1 建议的 PHASE_GOALS blockquote（已加入阶段 4 退出门槛句之后）

> **Round 681 closeout**：阶段 4 的「退出门槛」按字面满足（带 caveat）：数据级三配置 tick451
> gate（canonical default/w2880 各 7/8 numeric+raw PASS、pending [P208]；run8 numeric 8/8、raw
> 7、raw pending [P208]；6-tick 稳定回归）与画面级 `s4-present3`（default 4K vs 旧 pairfinal
> 0.2210；truedefault tick451 1.0509）都有可复现报告，未闭环项见
> [STAGE4_CLOSEOUT.md](STAGE4_CLOSEOUT.md) §4。**内部 `ready=true` 仍未满足**（三份 gate 均
> `PARTIAL_NOT_READY`，P208 为主因：run8 1 ULP；default/w2880 未比较）；本阶段不是全量 PASS，
> 阶段 5 可以开始但未做。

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
