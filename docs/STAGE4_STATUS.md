# 阶段 4 现状（v4 tick451 内存数值 gate）

更新：2026-12-25（Round 666 合并后；base `dcc84d37`，本文档单独提交）。口径：只比对内存顶点/管线字段，不用图片/MAE；present 报告单列（§4），不参与 gate 判定。`nfs4-align` 未改。交接见 [HANDOFF_2026-12-21_ROUND666.md](HANDOFF_2026-12-21_ROUND666.md)。

**一句话**：8 条 in-scope pipeline 中 **6 条 numeric PASS**（P327/P328/P447/P448/P537/P538）、**5 条 raw-bit PASS**（P327/P328/P448/P537/P538）；pending 仍是 **P207**（default HUD-main subset **816/868**）与 **P208**（未比较），P447 numeric PASS 但 raw-bit NOT_EXACT（343/1536）。加 **W2880 + hud_opponents overlay** 后 P207 `hud_main_subset` 为 **868/868 numeric PASS + raw PASS**，但 scope 仍是 `hud_main_subset`，top-level `numeric_pass_pipelines` 仍不含 P207、pending 仍 `[P207,P208]`。`overall=stage4_v4_gate PARTIAL_NOT_READY`、`ready=false`，阶段 4 未收口。

## 1. tick451 v4 gate（Round 666 合并后）

- default：`build/recon/round666/lead_gate_truedefault.json`（+ `.log`）；trace `build/recon/round666/lead_actual_truedefault.bin`（`lead_state_truedefault.json`：sim_tick 451、lap 1/2、position 8/8、countdown 0.953125 s）；overlay `build/recon/agent_round507/p4_rival/v6d_state_overlay.json`。
- W2880 + hud_opponents：`build/recon/round666/lead_gate_w2880.json`（+ `.log`）；trace `lead_actual_w2880.bin`；overlay `build/recon/round666/tick451_state_overlay.json`（overlay 内 `hud_canvas_width=2880` + `hud_opponents` 8 行；opponents 来自 R505 tick451 captured state）。
- v4 oracle（未改）：VB `build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin`，meta `build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl`。阈值逐字来自 `tools/memory_recon/stage4_dense_gate.py`（未放宽）；Round 665 的 layer-budget pairing tie-break 保留（§1.2）。gate `--self-test` PASS（`build/recon/round666/s4_frames/gate_self_test.log`）。
- default 顶层：numeric PASS=`[P327,P328,P447,P448,P537,P538]`、raw-bit PASS=`[P327,P328,P448,P537,P538]`、pending=`[P207,P208]`、raw-bit pending=`[P447]`、missing=`[]`、out_of_scope=`[P551]`。W2880 gate 的 raw-bit PASS 多出 P207（`[P207,P327,P328,P448,P537,P538]`），numeric / pending / raw-bit pending 列表不变。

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

### 1.1 Pending 清单（default gate）

| pipeline | v4 draws/v/tris | best engine 组 (d/v/t) | best overlap / all-engine union | gate status | 原因（内存数值） |
|---|---:|---:|---:|---|---|
| P207 | 35 / 3024 / 1008 | 223 / 2604 / 868 | **816/1008 (80.95%)** / 945/1008 (93.75%) | `MAPPED_SUBSET_NUMERIC_FAIL`；numeric FAIL（scope=`hud_main_subset`）；raw NOT_EXACT | HUD-main 子集（draw 475..487,534；14 draws / 2604 v / 868 tri）对等 engine 组：**matched 816/868**、matched_vertices 2448、z/rhw 2448/2448、color 2370、uv 2418、raw 2370；`failed_checks` 5 项（matched_tris、engine_only、journal_only、coverage、pair_bad=104）。**518→816 来自 minimap 线宽修复**；W2880 下为 832/868（default 比 W2880 少 16 marker tri），余下 36 text 需 `hud_opponents`。其余 21 个 v4 draw 属 overlay，映射到其它 engine 组；tick451 HUD/overlay 全局 state 未重建为 default。 |
| P208 | 2 / 318 / 106 | 59 / 318 / 106 | 4/106 (3.77%) / 4/106 (3.77%) | `UNTRACKED_NOT_COMPARED`；numeric NOT_COMPARED；raw n/a | 没有同 draw+vertex count 的 engine 组，仅背景相似，不能 PASS。v4 draw2 的 UV `v` 逐 tick 漂移，时间源/公式 UNKNOWN；run8 已有新 tick451 v4 buffer（新 oracle），仍需同 run 的 cloud grid 与 engine state（rival paint 等）。 |

P207 `hud_main_subset` A/B（均为 14 draws / 2604 v / 868 tri）：

| 配置 | matched tris | v4_only / engine_only | matched vertices | color / uv / z / rhw / raw exact | numeric / raw | scope |
|---|---:|---:|---:|---|---|---|
| default（`lead_gate_truedefault.json`） | 816/868 | 52 / 52 | 2448 | 2370 / 2418 / 2448 / 2448 / 2370 | FAIL / NOT_EXACT | `hud_main_subset` |
| **W2880 + hud_opponents**（`lead_gate_w2880.json`） | **868/868** | 0 / 0 | 2604 | 2604 / 2604 / 2604 / 2604 / 2604 | **PASS / PASS** | `hud_main_subset` |

W2880 gate：`P207.status=MAPPED_SUBSET_NUMERIC_PASS`、`coverage_agreement=1.0`、`pair_bad=0`；
但 `numeric_gate_scope=hud_main_subset` 且 top-level `numeric_pass_pipelines` 仍不含 P207（full
pipeline 1008 tri 未全配），所以 `ready=false` 不变。
`P551`：fullscreen presentation blit，不在 primary HUD buffer，`UNTRACKED_NOT_COMPARED`、out of scope，不参与 ready。

### 1.2 P447 raw-bit 归因（s4-markbit + R665 s4-tiebreak）

- 合并后 gate：`MAPPED_FULL_NUMERIC_PASS` + raw `NOT_EXACT`；raw-all exact **343/1536**（22.33%），
  color **1536/1536**、z **1392**、rhw **346**、uv 1481。与 R664 比：color 1530→1536、z 1386→1392、
  rhw 345→346、raw 342→343；来自 R665 `s4-tiebreak` 给 layer signature 加第 4 维
  `texture_layer_total_vertices`（draw metadata）后改了 2 对配对，阈值与 S=400 主 key 未动。
- 根因：marking 世界坐标来自 `retail_road::row_center` 的二阶差分拟合重建 + `0.25*forward + 0.025` lift。
  80 个未裁剪 slot7 quad 的 v4 反投影 vs 引擎公式误差中位 **34.8 µm** / max **80.1 µm**、按 row 奇偶交替，
  对应 rhw ±1–5 ULP。不是裁剪算错（裁剪插值点仅 24/1536；未裁剪角点也只有 342 个 rhw-exact）。
- 诊断开关 `NFS4_HILLS_MEASURED_ROWS=1`（journal 反投影 83 行表，仅诊断、默认关）→ P447 raw 787/1536。
- Round 666 `s4-markcaller` 只做 offline probe（按名 hook 9 个 THRASH export，按线程跟踪 state1/settexture，
  记录 `_ReturnAddress` → RVA → 函数/backtrace/顶点样本）；dry-run 解析 9 exports 通过，**本轮未 live run**。
  下一步按 handoff 用老 `tools/memory_recon/auto_race.py` 在 fresh copy + retail bak 上 live run。

## 2. Round 666 变动摘要

| 项 | 结果 | 报告 / 工件（`build/recon/round666/`） |
|---|---|---|
| s4-locator | **HUD v4 locator 根因**：`vulkana.dll` 已从 R505–R517 的 retail THRASH driver（632,320 B，sha `9c5afe8f…`，现为 `vulkana.dll.retail.bak`）换成项目 Rust THRASH driver（1,125,376 B，sha `e9cb02ea…`；`_THRASH_flushwindow@0` RVA 0x71230）——Rust driver 没有 1,223,160 B / stride-40 的 final VB。副本 copy-only 换回 `.retail.bak` 后，retail vulkana `sub_1003B640` 的 VB 基址来自全局 `vulkana_base+0x1095AF8`（primary）、`+0x10D8004`（mirror），cursor `+0x1095A98`（×40）。**run8 tick451** primary `s4_locator/run8/hud_buffers/primary_seq3720_tick451.bin` 1,223,160 B、sha **`1dc1ede4671393dea63accac37483733e8907817c4434eb7e731f7deb0a280e2`**（mirror 同字节；30579 records）；7/8 R505 full40 签名逐字节相等（第 8 条仅 spec 1.0→0.0），anchor 480 B exact，P208 312v cloud draw 在位，cloud grid 每 run 随机（0 条相等）。跨 run 用 run8 oracle + 旧 trace 跑 gate 的 FAIL 不是对齐结论（缺同 run state）。 | `s4_locator_REPORT.md`、`s4_locator/run8/…`、[HUD_V4_LOCATOR.md](HUD_V4_LOCATOR.md) |
| s4-minimapw | retail `sub_10037F80` 返回 `H/480=4.5`（@2160），`sub_10037FD0` 把它当**半宽** → quad 总宽 **9 px**；journal1455 的 4.5 是项目 Rust driver `draw_line_vertices` 的 `×0.5` 语义差（driver parity bug，未改）。engine 引入 `minimap_half_width` / `retail_drawlinemesh_half_width`；HUD subset default **518→816/868**、W2880 **534→832/868**（+298，余下 36 text）；+3 tests。 | `s4_minimapw_REPORT.md`、`s4_minimapw_analysis.json` |
| s4-textorder | **opponent list**：`sub_4CF010` 按 racer rank (+0x2A4) 升序（rank0 完赛者第二遍追加）；名字 `*(racer+0x218)`；颜色 `sub_4CEF70(paint_hsv)`（V×4 clamp[24,255]，V<80 抬到 80）；同一 raw palette 也是 minimap marker tint。新增 captured overlay `hud_opponents`（8 行 `grid_slot` 的 `{name,rank,paint_hsv}`），默认 None 仍走旧 snapshot。W2880+overlay HUD subset 534→570/868（+36 text，color/uv/raw 1710/1710）；加 minimapw 后 **868/868**。 | `s4_textorder_REPORT.md`、`s4_textorder_evidence.json`、`tick451_state_overlay.json` |
| s4-multi666 | 6 tick（451/453/459/460/461/462；base 6c1d9296，无 commit）：P327/P328 **numeric+raw PASS 6/6**；P537/P538 6/6 PASS；其它 pipeline 与 tick451 相同。该运行在 minimapw/textorder 合并前、HUD width 3840 默认 → P207 当时为 518/868（旧值）。 | `s4_multi666_REPORT.md`、`s4_frames/s4_multi666_results.json` |
| s4-markcaller | 仅 offline probe（`markcaller_probe.js`、`capture_markcaller.py`、`analyze_markcaller.py`）；9 exports dry-run 通过；本轮未 live run。 | `s4_markcaller_REPORT.md`、`markcaller_dryrun.log` |
| s1-gap666 | **Stage1**：Racer `0x82C..0xA18` 静态闭合 **54 字段 / 248 B**——sound-event FIFO 196 B（`sound_event_count@0x83C` + 8×24 B records `0x840..0x900`）+ wheel-particle latch 52 B（`wheel_particle_state@0x9CC` u8x4 + `wheel_particle_point_0..3@0x9D0..0xA00`）；writer `sub_448540` / `sub_44AEA0`。Racer 287→341 fields、covered 1516→1764 B、unknown 1008、gaps 37；合计见 §5。 | `s1_gap666_REPORT.md`、`s1_gap666_quant.json`、`s1_gap666_gap_ledger_after_round666.json` |

Round 666 lead 校验（`lead_test_libs.log`，`cargo test -p nfs4-engine -p nfs4-assets -p nfs4-gfx
-p nfs4-memory --lib`）：**374 passed / 1 ignored / 0 failed**；`lead_build_nfs4.log` 构建成功；
`dump_state --check` 两个 golden OK；policy / doc links OK（handoff §1）。

## 3. 多帧复核（Round 666 `s4-multi666`）

| tick | P327 numeric/raw | P327 matched tris | P328 numeric/raw | P328 matched tris |
|---:|---|---:|---|---:|
| 451, 453, 459, 460, 461, 462 | PASS / PASS | 6555/6555（19665/19665 v） | PASS / PASS | 1805/1805（5415/5415 v） |

6/6 tick 的 z/rhw/color/uv/raw 全部 exact、`failed_checks=[]`、`z_abs_max=rhw_abs_max=0`；
P537/P538 也是 6/6 numeric+raw PASS。该运行 base `6c1d9296`（早于 minimapw/textorder 合并），
HUD width 默认 3840，因此其中 P207 为旧 518/868，不当作本轮 default gate 的 P207 数字。
6 个 tick 的 v4 buffer 来自同一张 R505 capture（`primary_seq403..408`）；只有 tick451 有 RenderDoc
meta，其余 5 个 tick 沿用 tick451 的 draw 列表（继承 + gate 反证，不是独立 capture 的 draw 列表）。
工件：`build/recon/round666/s4_frames/s4_multi666_results.json`、`gate_tick*.json`、`s4_multi666_REPORT.md`。

## 4. Present 报告（report-only，不是阶段 4 验收）

Round 666 未重跑；仍为 Round 664 的 `build/recon/round664/s4_present2_REPORT.md`。oracle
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

## 5. 阶段 1（s1-gap666 合并后）

| 项 | Round 663 | Round 664 | Round 666（当前） |
|---|---:|---:|---:|
| fields | 382 | 412 | **480** |
| covered B | 2069 | 2177 | **2472** |
| unknown B | 1439 | 1331 | **1036** |
| gaps | 43 | 48 | **44** |
| instance unknown B | 11416 | 10552 | **8204** |

Racer 子集：**341 fields**、covered **1764/2772 = 63.64%**、unknown 1008、gaps 37
（sound-event FIFO + wheel latch，见 §2）。余下 Racer 大 gap：`0x82C..0x83C`(16)、
`0x900..0x9CC`(204)、`0xA00..0xA18`(24)。Round663 的 4 个 capture campaign
（C664-A..D，基于 43-gap ledger）尚未按 Round664/666 的 48/44-gap ledger 重算，
仍见 `build/recon/round664/s1_captureplan_REPORT.md`。

## 6. 复现与工件

```bash
# Round666 合并后 default gate（pending 未清，exit 1 是预期）
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round666/lead_actual_truedefault.bin \
  --v4-vb build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin \
  --meta build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl \
  --out-json build/recon/round667/gate_summary_repro.json

# W2880 + hud_opponents：同命令，--trace 换 lead_actual_w2880.bin（对应 trace 由 tick451_state_overlay.json 产生）

python scripts/check_doc_links.py
```

- gate 工件（`build/recon/round666/`）：`lead_gate_truedefault.json` / `.log`、`lead_gate_w2880.json` / `.log`、
  `lead_actual_truedefault.bin`、`lead_actual_w2880.bin`、`lead_state_truedefault.json`、
  `lead_state_w2880.json`、`lead_run_truedefault.log`、`lead_run_w2880.log`、`lead_test_libs.log`、
  `lead_build_nfs4.log`、`tick451_state_overlay.json`。
- 各专题：`s4_locator_REPORT.md` + `s4_locator/run8/`；`s4_minimapw_REPORT.md` + `s4_minimapw_analysis.json`；
  `s4_textorder_REPORT.md` + `s4_textorder_evidence.json`；`s4_multi666_REPORT.md` +
  `s4_frames/s4_multi666_results.json` + `s4_frames/gate_tick*.json`；`s4_markcaller_REPORT.md`；
  `s1_gap666_REPORT.md` + `s1_gap666_quant.json` + `s1_gap666_gap_ledger_after_round666.json`。
- `build/` 被 gitignore，不提交。

## 7. 未闭环

- `ready=false`：P207（default `hud_main_subset` numeric FAIL **816/868**，scope=`hud_main_subset`）
  与 P208（`UNTRACKED_NOT_COMPARED`）未 numeric PASS。W2880+hud_opponents overlay 下
  P207 subset **868/868 numeric+raw PASS**，但 top-level `numeric_pass_pipelines` 仍不含 P207、
  pending 仍 `[P207,P208]`；full P207 的 1008 tri 未全配。
- P447：numeric PASS，raw-bit NOT_EXACT（**343/1536**，§1.2）。
- 下一步：P207 需决定 full 1008 tris 对齐或 gate 接受 subset / `hud_opponents` state default 化；
  P208 用 run8 tick451 新 oracle，仍需同 run cloud grid（0x7C8B68/0x7C9354）与 engine state（rival paint 等）；
  P447 raw-bit 走 `s4-markcaller` live run（注意只用老 `auto_race.py`、fresh copy + retail bak）。
- 阶段 1：44 gap；下一批静态（`0xA00..0xA18` 等）。
- 阶段 4 exit / 阶段 5 未开始。
