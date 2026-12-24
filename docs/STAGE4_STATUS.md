# 阶段 4 现状（v4 tick451 内存数值 gate）

更新：2026-12-25（Round 663，base `104a9ef3`）。口径：只比对内存顶点/管线字段，不用图片/MAE；
present 报告单列（§3），不参与 gate 判定。`nfs4-align` 未改。

**一句话**：tick451 v4 gate 目前 3 条 pipeline（P327/P328/P448）numeric 与 raw-bit 均 PASS；
其余 5 条 in-scope pipeline 仍 pending，`overall=stage4_v4_gate PARTIAL_NOT_READY`、`ready=false`，
阶段 4 未收口。

## 1. tick451 v4 gate（top-level 由 pipeline 字段派生）

- 结果：`build/recon/round663/gate_summary_new.json`（`stage4_v4_gate.py --self-test` PASS）。
- trace：`build/recon/round662/lead_actual_truedefault.bin`；产生该 trace 的引擎 env 是
  `build/recon/round657/lead_env_truedefault.json`（gate 本身是纯数值比较，不读 env）。
- v4 oracle：VB `build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin`，
  meta `build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl`。
- 阈值逐字来自 `tools/memory_recon/stage4_dense_gate.py` 的 target/regression（未放宽）。
- 顶层：`numeric PASS=[P327,P328,P448]`、`raw-bit PASS=[P327,P328,P448]`、
  `pending=[P207,P208,P447,P537,P538]`、`out_of_scope=[P551]`。

| pipeline | v4 draws/v/tris | matched tris | coverage / pair_bad | z/rhw/color/uv exact | raw-bit exact | numeric | raw-bit |
|---|---:|---:|---:|---|---:|---|---|
| P327 | 308 / 19665 / 6555 | 6555/6555 | 1.0 / 0 | 19665 / 19665 / 19665 / 19665 | 19665/19665 | PASS | PASS |
| P328 | 7 / 5415 / 1805 | 1805/1805 | 1.0 / 0 | 5415 / 5415 / 5415 / 5415 | 5415/5415 | PASS | PASS |
| P448 | 14 / 84 / 28 | 28/28 | 1.0 / 0 | 84 / 84 / 84 / 84 | 84/84 | PASS | PASS |

三条的 `failed_checks=[]`、`z_abs_mean=max=0`、`rhw_abs_mean=max=0`。P327/P328/P448 的
pipeline entry 与 `build/recon/round663/gate_round663.json` 逐字段相同；P327/P328 也与
`build/recon/round662/lead_gate_truedefault.json` 相同（该 round662 旧 gate 还没有
`full_candidate_stats`，P448 当时是未做数值判定的 `MAPPED_FULL_CANDIDATE/FAIL`）。

**ready 规则（`derive_pipeline_overview`）**：8 条 in-scope THRASH pipeline
（207,208,327,328,447,448,537,538）必须全部出现在 `pipelines` 中、numeric PASS 且 raw-bit PASS，
`ready` 才为 true，`status` 才为 `stage4_v4_gate PASS`；否则 `PARTIAL_NOT_READY`。
`pending_pipelines` 包含所有未 numeric PASS 或缺失的 in-scope pipeline；
`raw_bit_pending_pipelines` 单列 numeric PASS 但 raw-bit 未 PASS 的 pipeline。
P551 是 fullscreen presentation blit，out of scope，不参与 ready。`rationale` /
`all_pipeline_conclusion` / `pending_pipeline_status` 全部由这些字段生成，不再有硬编码结论文字。

### 1.1 Pending 清单与原因

| pipeline | v4 draws/v/tris | best candidate draws/v/tris | best overlap | 全 engine 组 union | gate status | 原因（内存数值） |
|---|---:|---:|---:|---:|---|---|
| P207 | 35 / 3024 / 1008 | 223 / 2604 / 868 | 502/1008 (49.80%) | 631/1008 (62.60%) | `MAPPED_SUBSET_PARTIAL` | tick451 HUD/overlay state 未重建：engine 只有 journal1455 的静态旧 HUD snapshot；draw477 的 leaderboard 面板 296/310 tri 未配，draw487 等 tick451 HUD/overlay 内容缺失。不是分组/hash 问题。 |
| P208 | 2 / 318 / 106 | 60 / 324 / 108 | 4/106 (3.77%) | n/a | `UNTRACKED_NOT_COMPARED` | engine 没有 2-draw/318v group；v4 draw2（64×64 additive）的 UV `v` 逐 tick 漂移，是 6 tick 数据里唯一真实内容变化，时间源/公式 UNKNOWN。 |
| P447 | 169 / 1536 / 512 | 3 / 3150 / 1050 | 506/512 (98.83%) | 506/512 (98.83%) | `MAPPED_SUBSET_PARTIAL` | procedural road markings（EDGE/CENTER/SHADOW），不是 HUD。engine 合并成 3 个 texture-batched draw 并多画 538 tri；6 个 64×64 shadow tri 亚像素近配（S=100 才 512/512；z max 3.75e-5、rhw max 4.69e-5）。 |
| P537 | 2 / 102 / 34 | 90 / 492 / 164 | 16/34 (47.06%) | n/a | `MAPPED_SUBSET_PARTIAL` | countdown start-light 面板候选，与 engine 不等 count（1×1 黑底 + 4 灯 × (白 + 红/绿) 同构，bbox/顶点一致）；S=400 桶边界 22/23 的 ULP 差异使 overlap 仅 16/34（s4-other §6 观察，待 s4-other2 复核）。 |
| P538 | 1 / 6 / 2 | 60 / 324 / 108 | 2/2 (100%) | n/a | `MAPPED_SUBSET` | 红灯 glow quad 全部被更大的 engine group 吸收，没有 1-draw/6v 等 count 组，numeric 未比较。 |

`P551`：不在 primary HUD buffer（draw 538 firstVertex 越界 → `NOT_CONTAINED_IN_ORACLE_BUFFER`），
`UNTRACKED_NOT_COMPARED`，归类为 presentation blit，out of scope。

## 2. 多帧复核（tick451/453/459/460/461/462）

| tick | P327 numeric/raw | P327 matched tris | P328 numeric/raw | P328 matched tris |
|---:|---|---:|---|---:|
| 451, 453, 459, 460, 461, 462 | PASS / PASS | 6555/6555（19665/19665 v） | PASS / PASS | 1805/1805（5415/5415 v） |

6 个 tick 的 v4 buffer 都来自 R505 同一 capture；只有 tick451 有 RenderDoc meta，其余 5 个 tick
沿用 tick451 的 draw 列表（同一扁平 VB、firstVertex 累计；gate 全 19665/5415 顶点 exact 反证通过）。
这是「继承 + gate 反证」，不是独立 capture 的 draw 列表；诚实边界见
`build/recon/round663/s4_frames_REPORT.md`。6 个 tick 的 gate 输出在
`build/recon/round663/s4_frames/gate_tick451.json` … `gate_tick462.json`。

## 3. Present 报告（report-only，不是阶段 4 验收）

来源 `build/recon/round663/s4_present_REPORT.md`（`present_compare.json`）。oracle 是
`build/recon/journals/pairfinal.rdc_4k.png`（旧 `nfs4-thrash` replay 的 present 图，**不是 retail 真值**）；
engine 4K PNG 是 `build/recon/round663/present_engine_4k.png`。

| 指标 | 值 |
|---|---:|
| RGB MAE (8-bit) | 3.976645367 |
| RGBA MAE (8-bit) | 2.982484025 |
| PSNR RGB | 22.258636 dB |
| max abs channel diff | 255 |
| RGB diff pixels | 1,452,635 / 8,294,400（17.513443%） |
| alpha-only diff pixels | 0 |
| class error share | HUD 98.393%（MAE 19.778383）；sky MAE 0.089088；scene MAE 0.077318 |

- legacy `scripts/check_stage4_dense.sh --mode target` 本轮打印 PASS，但读的是 2026-12-20 的旧
  `build/recon/dense_audit_results.json`（本轮未重跑 audit）；`stage4_report_eligible=true`
  只表示该 legacy precheck 通过，不代表 fresh 数值 gate 通过。
- 相对 round397 旧基线（RGB MAE 0.005283042 / PSNR 56.188884 dB）误差增大，主因是 HUD 内容级差异；
  oracle 不是真值，这些数字只作历史回归报告，**不用来调参，也不作为阶段 4 通过依据**。

## 4. 复现

```bash
# gate self-test + 最新 tick451 结果（pending 未清，exit 1 是预期）
python tools/memory_recon/stage4_v4_gate.py --self-test
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round662/lead_actual_truedefault.bin \
  --v4-vb build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin \
  --meta build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl \
  --out-json build/recon/round663/gate_summary_new.json
# 多帧与 present 的复现命令见各自报告
python scripts/check_doc_links.py
```

产物（`build/` 被 gitignore，不提交）：`build/recon/round663/gate_summary_new.json` /
`gate_summary_new.log`；多帧 `build/recon/round663/s4_frames/` +
`s4_frames_REPORT.md`；present `build/recon/round663/s4_present_REPORT.md` + `present_compare.json`；
本轮 gate 改动报告 `build/recon/round663/s4_gatefinal_REPORT.md`。

## 5. 未闭环

- `ready=false`：P207/P208/P447/P537/P538 仍未 numeric PASS。
- 已 PASS 的 P327/P328/P448：tick451 numeric + raw-bit exact；多帧 P327/P328 亦 PASS（§2）。
- 阶段 4 exit / 阶段 5 未开始。
