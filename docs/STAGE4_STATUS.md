# 阶段 4 现状（v4 tick451 内存数值 gate）

更新：2026-12-25（Round 664 合并后；Round 665 文档刷新，base `17c41f62`，本文档单独提交）。口径：只比对内存顶点/管线字段，不用图片/MAE；present 报告单列（§4），不参与 gate 判定。`nfs4-align` 未改。交接见 [HANDOFF_2026-12-21_ROUND664.md](HANDOFF_2026-12-21_ROUND664.md)。

**一句话**：8 条 in-scope pipeline 中 **6 条 numeric PASS**（P327/P328/P447/P448/P537/P538）、**5 条 raw-bit PASS**（P327/P328/P448/P537/P538）；pending 只剩 **P207**（HUD-main subset numeric FAIL）与 **P208**（未比较），P447 numeric PASS 但 raw-bit NOT_EXACT；`overall=stage4_v4_gate PARTIAL_NOT_READY`、`ready=false`，阶段 4 未收口。

## 1. tick451 v4 gate（Round 664 合并后）

- 结果：`build/recon/round664/lead_gate_truedefault.json`（+ `.log`）；`stage4_v4_gate.py --self-test` PASS。
- trace：`build/recon/round664/lead_actual_truedefault.bin`（`lead_state_truedefault.json`：sim_tick 451、lap 1/2、position 8/8、countdown 0.953125 s）；产生该 trace 的引擎 env 是 `build/recon/round657/lead_env_truedefault.json`（gate 纯数值比较，不读 env）。
- v4 oracle（未改）：VB `build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin`，meta `build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl`。
- 阈值逐字来自 `tools/memory_recon/stage4_dense_gate.py` 的 target/regression（未放宽）。Round 664 的 gate 改动只有两处：新增 P207 HUD-main subset（§1.1）；multiset 主 key 改为 boundary-stable `floor(v*S+0.5+1e-5)`（旧 ties-to-even 结果保留为 legacy 诊断字段；P537 旧 key 18/34，新 key 34/34）。
- 顶层：numeric PASS=`[P327,P328,P447,P448,P537,P538]`、raw-bit PASS=`[P327,P328,P448,P537,P538]`、pending=`[P207,P208]`、raw-bit pending=`[P447]`、missing=`[]`、out_of_scope=`[P551]`。

| pipeline | v4 draws/v/tris | matched tris | coverage / pair_bad | z/rhw/color/uv exact | raw-bit exact | numeric | raw-bit |
|---|---:|---:|---:|---|---:|---|---|
| P327 | 308 / 19665 / 6555 | 6555/6555 | 1.0 / 0 | 19665 / 19665 / 19665 / 19665 | 19665/19665 | PASS | PASS |
| P328 | 7 / 5415 / 1805 | 1805/1805 | 1.0 / 0 | 5415 / 5415 / 5415 / 5415 | 5415/5415 | PASS | PASS |
| P447 | 169 / 1536 / 512 | 512/512 | 1.0 / 0 | 1386 / 345 / 1530 / 1481 | 342/1536 | PASS | NOT_EXACT |
| P448 | 14 / 84 / 28 | 28/28 | 1.0 / 0 | 84 / 84 / 84 / 84 | 84/84 | PASS | PASS |
| P537 | 2 / 102 / 34 | 34/34 | 1.0 / 0 | 102 / 102 / 102 / 102 | 102/102 | PASS | PASS |
| P538 | 1 / 6 / 2 | 2/2 | 1.0 / 0 | 6 / 6 / 6 / 6 | 6/6 | PASS | PASS |

P327/P328/P448/P537/P538 的 `failed_checks=[]`、`z_abs_mean=max=0`、`rhw_abs_mean=max=0`，状态
`MAPPED_FULL_NUMERIC_PASS`。P537/P538 的 raw-bit 含义与 P327/P328 相同（z/rhw/color/uv/spec，
**不含 x/y**）：x/y NDC exact 为 54/102、3/6，误差 ≤1.19e-8（1–2 ULP 表示差）。
P447 的 raw-bit 归因见 §1.2。

### 1.1 Pending 清单

| pipeline | v4 draws/v/tris | best engine 组 (d/v/t) | best overlap / all-engine union | gate status | 原因（内存数值） |
|---|---:|---:|---:|---|---|
| P207 | 35 / 3024 / 1008 | 223 / 2604 / 868 | 518/1008 (51.39%) / 647/1008 (64.19%) | `MAPPED_SUBSET_NUMERIC_FAIL`；numeric **FAIL**（scope=`hud_main_subset`）；raw NOT_EXACT | HUD-main 子集（draw 475..487,534；14 draws / 2604 v / 868 tri）对等顶点数 engine 组：**matched 518/868（coverage 0.5968）**、z/rhw 1554/1554 exact、color 1476、uv 1524、raw 1476；`failed_checks` 5 项（matched_tris、engine_only、journal_only、coverage、pair_bad；pair_bad 700）。502/868 是 boundary-stable key 修复前 `gate_hud_subset.json` 的旧值（502→518 是 key 改进），合并后 gate 为 518/868。其余 21 个 v4 draw 属 overlay，映射到其它 engine 组；tick451 HUD/overlay 全局 state 未重建（Round 663 的 “0.75 s HUD mode” 已撤回）。 |
| P208 | 2 / 318 / 106 | 59 / 318 / 106 | 4/106 (3.77%) / 4/106 (3.77%) | `UNTRACKED_NOT_COMPARED`；numeric NOT_COMPARED；raw n/a | 没有同 draw+vertex count 的 engine 组，仅背景相似，不能 PASS。v4 draw2 的 UV `v` 逐 tick 漂移，时间源/公式 UNKNOWN；tick451 cloud grid 的同 run 重抓仍缺（s4-cloudcap）。 |

`P551`：fullscreen presentation blit，不在 primary HUD buffer，`UNTRACKED_NOT_COMPARED`、out of scope，不参与 ready。

### 1.2 P447 raw-bit 归因（s4-markbit，无 engine 改动）

- 合并后 gate：`MAPPED_FULL_NUMERIC_PASS` + raw `NOT_EXACT`；raw-all exact **342/1536**（22.27%）。
- 根因：marking 世界坐标来自 `retail_road::row_center` 的二阶差分拟合重建 + `0.25*forward + 0.025` lift。80 个未裁剪 slot7 quad 的 v4 反投影 vs 引擎公式误差中位 **34.8 µm** / max **80.1 µm**、按 row 奇偶交替，对应 rhw ±1–5 ULP。不是裁剪算错（裁剪插值点仅 24/1536，未裁剪角点也只有 342 个 rhw-exact）。
- gate S=400 的 1 个歧义桶造成 6 个顶点交叉配对；纯诊断地修正配对后 color 1536/1536、z 1392、rhw 346、raw 343，仍 NOT_EXACT（合并 gate 字段不改）。
- 诊断开关 `NFS4_HILLS_MEASURED_ROWS=1`（journal 反投影 83 行表，仅诊断、默认关）→ P447 raw 787/1536。下一步：在 `dword_64F1A4` 的 81 个 xref 中筛加载期写顶点缓冲 / 生成 lane cache 的函数。

## 2. Round 664 变动摘要

| 项 | 结果 | 报告 / 工件（`build/recon/round664/`） |
|---|---|---|
| s4-lights | **P537 / P538 numeric + raw PASS**。P537 走 overlay pass 130（1× sample）：bg + 8 盏灯合并成 1 个 96-index draw → 2 draws / 102 v / 34 t；P538 落 overlay blend index 2 → 1 draw / 6 v / 2 t。 | `s4_lights_REPORT.md`、`lights_gate_final.json` |
| s4-p207b | gate 新增 `HUD_MAIN_SUBSET_DRAWS={475..487,534}`（仅 draw 号 metadata）→ P207 numeric FAIL、scope=`hud_main_subset`；撤回 “0.75 s / 48 tick HUD mode”。 | `s4_p207b_REPORT.md`、`gate_hud_subset.json` |
| s4-markbit | P447 raw-bit 归因（§1.2）；无 engine 改动。 | `s4_markbit_REPORT.md` |
| s4-present2 | 主 root 重跑 4K present（§4）；Round663 fallback-HUD 数字作废。 | `s4_present2_REPORT.md`、`present_compare*.json` |
| s4-cloudcap | 未拿到 tick451 cloud grid；4 次 launch 卡在自动进比赛（**只用老 `tools/memory_recon/auto_race.py`**，不要写替代脚本）；present hook 改为 attach `_THRASH_flushwindow@0`。 | `s4_cloudcap_REPORT.md` |
| s1-handling | Racer `0x46C..0x518` 30 字段 108 B（2 verified + 28 inferred）。 | `s1_handling_REPORT.md` |
| s1-captureplan | 4 个 capture campaign（§5）。 | `s1_captureplan_REPORT.md`、`s1_captureplan.json` |

Round 664 lead 验证（未重跑）：`lead_test_libs.log` 中
`cargo test -p nfs4-assets -p nfs4-engine -p nfs4-gfx -p nfs4-memory --lib` 为
**367 passed / 1 ignored / 0 failed**；`lead_build_nfs4.log` 构建成功。

## 3. 多帧复核（Round 663；Round 664 未重跑）

| tick | P327 numeric/raw | P327 matched tris | P328 numeric/raw | P328 matched tris |
|---:|---|---:|---|---:|
| 451, 453, 459, 460, 461, 462 | PASS / PASS | 6555/6555（19665/19665 v） | PASS / PASS | 1805/1805（5415/5415 v） |

6 个 tick 的 v4 buffer 都来自同一张 R505 capture；只有 tick451 有 RenderDoc meta，其余 5 个 tick
沿用 tick451 的 draw 列表（继承 + gate 反证，不是独立 capture 的 draw 列表）。诚实边界见
`build/recon/round663/s4_frames_REPORT.md`，gate 输出在 `build/recon/round663/s4_frames/gate_tick451.json` … `gate_tick462.json`。

## 4. Present 报告（report-only，不是阶段 4 验收）

来源 `build/recon/round664/s4_present2_REPORT.md`；oracle `build/recon/journals/pairfinal.rdc_4k.png`
是旧 `nfs4-thrash` replay 的 present 图，**不是 retail 真值**；不用于调参或 gate。

| 对比 | RGB MAE (8-bit) | PSNR RGB | diff px / % | max | 工件 |
|---|---:|---:|---:|---:|---|
| **(A) 默认 state 4K vs pairfinal**（主结果，主 root） | **0.004764500** | 56.901990 dB | 18,866 / 0.227455% | 106 | `present_compare.json` |
| **(B) truedefault tick451 4K vs tick451 retail PNG** | **1.259704499** | 29.526925 dB | 889,312 / 10.721836% | 255 | `present_compare_truedefault_vs_tick451_retail.json` |

- (A) 的 RGBA MAE 0.003573375、alpha-only diff 0；class 诊断：HUD MAE **0.000800** / err share **3.32%**、
  scene 0.006903 / **93.20%**、sky 0.001044 / 3.48%（`present_classes/present_class_stats.json`）。
- **Round663 的 3.976645 / 17.513% / HUD 98.393% err share 作废**：那是 worktree cwd 找不到
  snapshot 纹理而静默 fallback HUD 的假象；Round 664 主 root 两次 run 的日志都打印
  `retail HUD main textures: atlas=yes font=true marker=true`。
- (B) 的 1.2597 是 tick451 与 pairfinal 快照的 state 差异（HUD 名次序、minimap、marker、镜像、
  对手外观等），不是验证通过。
- legacy `scripts/check_stage4_dense.sh --mode target` 打印 PASS、`stage4_report_eligible=true`，
  但它读的是 2026-12-20 的旧 `build/recon/dense_audit_results.json`（round308 旧 dump）；
  不等于当前 HEAD 重新数值通过。现代 v4 gate 见 §1。

## 5. 阶段 1（s1-handling + s1-captureplan）

| 项 | Round 663 | Round 664（当前） |
|---|---:|---:|
| fields | 382 | **412** |
| covered B | 2069 | **2177** |
| unknown B | 1439 | **1331** |
| gaps | 43 | **48** |
| instance unknown B | 11416 | **10552** |

Racer 子集：276 fields、covered 1472/2772 = 53.10%、unknown 1300、gaps 38。

capture campaigns（`s1_captureplan`，基于 Round663 的 43-gap ledger，**尚未按 Round664 的 48-gap ledger 重算**）：

| campaign | 优先级 | 一次 run | gaps | layout B | 实例 B |
|---|---|---:|---:|---:|---:|
| C664-A ACTIVE-RACE | P0 | HILLS 8-racer race、late attach、9 时点 snapshot + writer/reader hook | 11 | **980** (68.1%) | 7840 |
| C664-B FIRST-WRITE-WATCH | P1 | 同一 attach 进程、重进赛事重放 init/reset，17 个 packed 批 | 21 | 256 | 2048 |
| C664-C CAMERA-KIND-SWEEP | P1 | race 内轮换/回放相机，每 kind ≥3 tick pose | 3 | 12 | 12 |
| C664-D SPEC-STATIC + AUX | P2 | handling-spec 静态映射 + init/组队/fog 小结构 | 8 | 191 | 1516 |
| 合计 | | | **43** | **1439** | **11416** |

## 6. 复现与工件

```bash
# gate self-test
python tools/memory_recon/stage4_v4_gate.py --self-test

# Round664 合并后 gate（pending 未清，exit 1 是预期）
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round664/lead_actual_truedefault.bin \
  --v4-vb build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin \
  --meta build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl \
  --out-json build/recon/round665/gate_summary_repro.json

# present（report-only；必须在主 root 下跑，cwd 决定 HUD snapshot 查找）
bash scripts/check_stage4_present.sh --out-dir build/recon/round665/present_repro

python scripts/check_doc_links.py
```

- 本轮 gate 工件（`build/recon/round664/`）：`lead_gate_truedefault.json` / `.log`、
  `lead_actual_truedefault.bin`、`lead_state_truedefault.json`、`lead_run_truedefault.log`、
  `lead_test_libs.log`、`lead_build_nfs4.log`。
- 各专题：`s4_lights_REPORT.md` + `lights_gate_final.json`；`s4_p207b_REPORT.md` +
  `gate_hud_subset.json`；`s4_markbit_REPORT.md`；`s4_present2_REPORT.md` +
  `present_compare*.json` + `present_classes/present_class_stats.json`；
  `s4_cloudcap_REPORT.md`；`s1_handling_REPORT.md`；`s1_captureplan_REPORT.md` +
  `s1_captureplan.json`；`s1_gap_ledger_after_round664.json`。
- `build/` 被 gitignore，不提交。

## 7. 未闭环

- `ready=false`：P207（numeric FAIL，HUD-main subset 518/868，scope=`hud_main_subset`）与
  P208（UNTRACKED_NOT_COMPARED）未 numeric PASS。
- P447：numeric PASS，raw-bit NOT_EXACT（342/1536，§1.2）。
- Round 664 后 numeric PASS：P327/P328/P447/P448/P537/P538；raw-bit PASS：P327/P328/P448/P537/P538。
- 下一步：P207 需 same-run tick451 HUD 全局量；P208 需同 run tick451 cloud grid 重抓；
  P447 raw-bit 需找加载期 marking 生成器（不是继续拟合）。
- 阶段 4 exit / 阶段 5 未开始。
