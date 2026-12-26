# Round 316 交接：通用marking闭式，dense target PASS；首次同帧Vulkan present报告（差异仍大）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：**阶段4数据级目标门首次
PASS**；阶段1/2仍partial，阶段3强制，阶段5仍关闭。present像素只作target PASS后
的报告/回归，未用于调参；所有修复只用journal/RVX/FRD/反编译/原版FCE+TGA数值。

## 1. 阶段2：新批次 +88 verified / +52 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch188.rs` | 15 | 30 | 32 |
| `retail_align_batch189.rs` | 30 | 20 | 21 |
| `retail_align_batch190.rs` | 43 | 2 | 32 |

- 已并140行到 `docs/FUNCTION_ALIGNMENT.md`，inventory
  **2508 verified / 3110 untouched / 751 out_of_scope**（总6369），
  `missing_ledger_names=[]`；纯partial **332** 条（不计verified）。
- `cargo test --workspace`：**1502 passed / 0 failed**；engine/assets
  `clippy --no-deps`无hard error；本轮新模块85个数值测试。

## 2. 阶段4：通用marking闭式（VRoad.forward/right），删除q1066特判

### 2.1 最后2点根因

- Round315残2点 `(3800,1850.294)` MARK7 overdraw、`(3688,1294.412)` MARK1 underdraw，
  都是 **clipped quad q1066 的 far marking row**。
- p4-clip-audit证明engine clipper无额外误差：用engine pre-clip world顶点重放
  `scene.rs::clip_rvx_triangle`与engine clipped TSV max |Δx|/|Δy|：
  slot7 .00117/.00075px、slot1 right .00224/.00037px（round-off）。
- 旧模型q1066 far-row world差 **1.7647–1.8145mm**（沿chord−.341,lateral+1.680,
  up+.456mm）；只改far/near仍偏1.55mm；far+near全闭式后clip交点差≤.006px。
- p4-zr01先以clip-space/UV外推12角override使target PASS；p4-clip-audit随后找到
  更通用的闭式，最终代码**删除Q1066_C/L/R override**与旧MarkChannel/jog/lift。

### 2.2 落地闭式（retail_markings.rs，仅HILLS；synthetic fallback保留）

```
far  = row_center(q)   + 0.25*vroad[q].forward + (0, 0.025, 0)
near = row_center(q-1) - 0.25*vroad[q].forward + (0, 0.025, 0)   // near也用forward[q]
lateral unit far  = normalize_xz(right[q+1]); width far  = 0.5*|right[q+1]|
lateral unit near = normalize_xz(right[q]);   width near = 0.5*|right[q]|
slot1 ±half = ±4.615198 沿row_right(chord水平垂线); ±width沿normalized right
```

- raw VRoad.forward非单位、与chord夹角最大约.1rad；这解释旧“constant t/jog”
  逐行漂移（不是曲率/弧长）。
- clean顶点残差：slot7 320点 mean **.036mm**/max .081mm；slot1 632点 mean .057mm/
  max1.498mm（最大仅row1085/1086的4quads）。
- 删除 `MarkChannel/MARK_CH_*/MARK_TANGENT_JOG/MARK_Y_LIFT_MEASURED/chord_unit`；
  非HILLS synthetic fallback旧常量/测试保留。
- 独立验证：p4-zr01外推12角与闭式12角最大差 .024mm（C.018/L.015/R.024）。

### 2.3 Round316最终数值（通用闭式，无行特判）

| 240×136 interior | Round315 | Round316 |
|---|---:|---:|
| both / eonly / jonly / neither | 25401 / 0 / 0 / 3399 | **25401 / 0 / 0 / 3399** |
| agreement | 1.0 | **1.0** |
| z mean / max | .000006589 / .008995 | **.0000008951 / .0000904411** |
| rhw mean / max | .000008172 / .0112446 | **.0000010526 / .0001128338** |
| top pair错 / both | 2 / 25401 | **0 / 25401** |

- **`scripts/check_stage4_dense.sh --mode target`：PASS 10/10阈值 +12/12完整性**
  （pair_bad0,both25401,eonly0,jonly0,neither3399,agreement1.0,zmean<=1e-6,zmax<=1e-4,
  rhwmean<=1.2e-6,rhwmax<=1.2e-4）。
- regression收紧Round316后PASS；`test_stage4_dense_gate.py` **26 tests OK**。
- sparse24×14：**252/0/0/36 agreement1.0 top pairs252/252**；
  z mean7.45e-7/max3.15e-6、rhw8.56e-7/max3.86e-6；22/22 PASS。
- report-only sets：grid120x68 pair0；jitter pair2；random_full5；random_interior6。

## 3. 同帧Vulkan present report-only（target PASS后执行一次）

命令：`bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round316/present_final`

- precheck：dense target PASS；`stage4_report_eligible=True`；清空所有NFS4_*，仅
  NFS4_RETAIL_DEPTH=1；独立engine配置`configs/state_bridge_grid.yaml`、3840×2160、--frames2、--screenshot。
- oracle：`build/recon/journals/pairfinal.rdc_4k.png`（RenderDoc frame1455 PresentedImage15521，
  SHA256 4cca14b7eb194d04fec382551653a721e0e91405152e4327c8b8eb29cbd55e9c）。
- engine PNG SHA256 `e09ea05d292ef725e23f1bb253fd0c1c76fe1d293e4124c2a237b3db4c429dc5`。
- **RGB MAE = 41.665645737/255；max_abs=255；diff_pixels=7,894,749（95.181677%）；
  PSNR=12.981645 dB；diff bbox全屏[0,0,3839,2159]；rows2160 cols3840；tiles_with_diff144/144；
  alpha_only_diff_pixels=0；rgb_exact=false**。
- 这些数字只作最终报告/回归证据，**未用于参数选择/调参**。数据级target PASS与
  画面差异大并不矛盾：说明实际GPU材质/光照/颜色/纹理状态等距完好还原差距很大。
- **阶段4：数据级PASS；画面级差异未闭环，整体仍partial；阶段5继续关闭。**

## 4. 已准备但未闭环的数值问题（下一步只用数值诊断）

- tint反编译链已解大半但未接Rust：alpha255彩色464像素分支、C4-C3 5-bit rounding；
  当前仍RIVAL_TINTS顶点近似。
- slot206真实UV重映射/三角子集未解（engine仍重画main全三角）；
  rival draw order（engine main→206→plate vs journal plate/main互织→206）；
  210/209部分part映射歧义。
- GPU state对账已修rival key106 inherit bug；默认743 rows state 0 mismatch
  （Round315状态报告）。光照/颜色/天空/HUD等像素级差异需逐项数值解释。
- 阶段1：非零模拟轴输入、活跃AI仍无正例；CameraPose gap无padding证据。
- 阶段2继续未完成3110条、清理332条partial。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 2508 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 1502 passed
cargo clippy -p nfs4-engine -p nfs4-assets --lib --tests --no-deps  # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # PASS 10/10+12/12
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round316/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round316/`）：
`marking_round316_report.md`、`clip_audit_report.md`、`clip_audit.json`、`farrow_fit.csv`、
`stage4_gate_final_round316_final.log`、`dense_audit_final_tracked_final.log`、
`dense_gate_target_final_r316.log`、`dense_gate_regression_final_r316.log`、
`dense_gate_unittest_final_r316.log`、`present_final/present_compare.json`、
`present_compare_wrapper_final.log`。
