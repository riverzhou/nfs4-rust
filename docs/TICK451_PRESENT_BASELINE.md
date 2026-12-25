# tick451 present (B) canonical-overlay 基准（Round 696）

**定位（先读）**：本页记录的是 **present (B)**——`truedefault tick451 4K engine 截图` 对
`tick451 retail present PNG (same_run_4k.png)` 的**报告级像素基准**（report-only）。
它**不是**阶段 4/5 gate 通过，**不参与**任何 gate 判定，**不设 MAE/PSNR 门槛**，也没有用
oracle 图反推或调节任何参数、shader、默认值。数据级验收仍以
[STAGE4_FINAL.md](STAGE4_FINAL.md) / [STAGE4_STATUS.md](STAGE4_STATUS.md) 的 tick451 内存
数值 gate 为准；两者是**先后报告关系**，不是互相替代关系（见 §5）。

Round 696，base **`d734d7bf2e2ed97cf66262d71c44b81ed4225a93`**（short `d734d7bf`）。本轮只做
记录（新文档 + 状态文档数字引用 + 对比图/band 复核 + check_doc_links），未改 engine/config/gate 阈值，未跑 cargo，
未按参考图调参。baseline 的 engine 截图 / compare JSON / env / trace / log 由 lead 在 Round 696
提供（时间戳 2026-12-25T08:26 UTC）；本页中的 band/HUD/差分数字是 `canonB_bands.json` 对同一
批 PNG 的只读复核。

## 0. TL;DR

| 项 | canonical overlay（Round 696，当前基准） | R686 旧 v6d（历史对照） | Δ（R696 − R686） |
|---|---:|---:|---:|
| RGB MAE（8-bit） | **0.795548603** | 1.024205769 | −0.228657166 |
| PSNR RGB | **37.391125 dB** | 31.335919 dB | +6.055206 dB |
| max \|ΔRGB\| | **206** | 255 | −49 |
| 差异像素 / 占比 | **809,939 / 9.764890 %** | 839,740 / 10.124180 % | −29,801 px / −0.359291 pp |
| RGBA MAE | **0.596661452** | 0.768154327 | −0.171492875 |
| HUD 框 MAE / err share | **0.001509 / 0.0053 %** | 8.229779 / 22.3202 % | HUD 差异基本归零（剩余 1,043 px） |

- 相对 R686 v6d，canonical overlay 的主要变化是 **HUD 对手名单/行颜色行序** 对齐：HUD 框
  （y1680–2160 × x0–480）绝对误差和 **5,688,423 → 1,043**，全局误差份额 **22.3202 % → 0.0053 %**
  （四舍五入到 lead 的 22.3 % → 0.0 %）。两张 engine 图之间变动的 29,804 px **全部在 x<480 的
  左侧 HUD 列**；场景带 y240–1200 在两张 engine 图之间 0 变化（§4）。
- 剩余差异仍集中在三个带：y240–480 **58.254 %**、y480–720 **31.580 %**（云带；lead 标注）、
  y960–1200 **9.504 %**（车区；lead 标注），其余各带 <1 %。**这些剩余带本轮没有归因闭合**，
  不能宣称“已全部解释/通过”。归因时保留 [STAGE4_STATUS.md](STAGE4_STATUS.md) §4 的
  report-only 口径，不从像素反推参数。
- 数据级 gate（同 HEAD 的 `gateconfirm696.json`）仍是 **numeric+raw PASS 7/7**、
  pending **[P208]**、raw pending `[]`、`ready=false` / `PARTIAL_NOT_READY`；present 基准既
  不增加也不减少 gate 的 PASS 数（§5）。

## 1. 基准数字（canonical B）

`build/recon/round696/canonB_compare.json`（tool `tools/memory_recon/stage4_present_compare.py`，
schema 1，`created_utc=2026-12-25T08:26:58.654703+00:00`，`status=compared`，
**`diagnostic_only=true`，`stage4_report_eligible=false`**）：

| 指标 | 值 |
|---|---:|
| 尺寸 / 像素数 | 3840×2160 / 8,294,400 |
| RGB MAE（8-bit channel 均值） | **0.7955486030735597** |
| RGBA MAE | 0.5966614523051698 |
| per-channel MAE R / G / B / A | 0.798901307 / 0.813014082 / 0.774730421 / 0.0 |
| RGB MSE（8-bit） | 11.856809614519033 |
| PSNR RGB | **37.39112514436998 dB** |
| max \|ΔRGB\| | **206** |
| RGB 差异像素 / 占比 | **809,939 / 9.76488956404321 %** |
| RGBA 差异像素 / alpha-only diff | 809,939 / 0 |
| rgb_exact / rgba_exact | false / false |
| pixel-max-channel diff 百分位 p50/p90/p99/p99.9/max | 0 / 0 / 19 / 29 / 206 |
| 差异 bbox（inclusive x0,y0,x1,y1） | [0, 14, 3839, 2057] |
| 有差异的行 / 列 | 1,583 / 3,812 |
| 240 px tile 有差异 | 127 / 144 |

Band / HUD 复核（`build/recon/round696/canonB_bands.json`，由 §3 的 figure 脚本同时写出；
与 compare JSON 的 MAE 和差异像素数一致，`contract_checks.* = true`）：

| 带（y 范围，全宽 3840） | RGB MAE | 全局误差份额 | 带内差异像素占比 |
|---|---:|---:|---:|
| y0–240 | 0.000834 | 0.012 % | 0.215 % |
| **y240–480** | **4.170980** | **58.254 %** | 40.260 % |
| **y480–720**（云带） | **2.261073** | **31.580 %** | 37.892 % |
| y720–960 | 0.040686 | 0.568 % | 1.950 % |
| **y960–1200**（车区） | **0.680493** | **9.504 %** | 5.851 % |
| y1200–1440 | 0.004831 | 0.067 % | 1.416 % |
| y1440–1680 | 0.000338 | 0.005 % | 0.097 % |
| y1680–1920 | 0.000680 | 0.009 % | 0.200 % |
| y1920–2160 | 0.000023 | 0.000 % | 0.004 % |
| **HUD 框 y1680–2160 × x0–480** | **0.001509** | **0.0053 %** | 0.453 % |

- 误差份额 = 该带 RGB 绝对差之和 / 全图 RGB 绝对差之和；HUD 框的头两个数字与 lead 的
  “HUD 区 MAE 0.002、share 0.0 %”一致（未取整值 0.00150897 / 0.005269 %）。
- 差异 bbox 到 y=2057、tiles 127/144 说明差异不只在那三个带；三个带合计 **99.338 %**，但
  y0–240、y720–960、y1200–2160 仍有零散小份额，不应当写成“其余全 0”。

## 2. 来源 / 工件 / sha256

| 工件（相对 repo root，均在 gitignored 的 `build/` 或已 tracked 的 `docs/data/`） | 大小 | sha256 |
|---|---:|---|
| engine PNG `build/recon/round696/present_engine_4k_truedefault_canonical.png`（3840×2160 RGBA） | 3,667,806 B | `0dadb73e7d9983bd097dad90458b929b66fc738c422c17371a86c0328bc57eef` |
| oracle PNG `build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png`（3840×2160 RGBA） | 5,268,624 B | `5a48141e7cd33c00a641008b871e2ab6a562d541c9c5f2c089f4ad067fb34f91` |
| compare JSON `build/recon/round696/canonB_compare.json` | 12,666 B | `0ff017bc6e8b46f9ffcb2830c52b00521f43ad84f742adb35f5804362cf50970` |
| env `build/recon/round696/canonB_env.json` | 6,214 B | `d9506d1aa5ff7e6cc4cf2ad9dd140e5e58a5b0d03bfff5d805af8333310dc67e` |
| trace `build/recon/round696/canonB_trace.bin`（frame 1；1,041,600 B） | 1,041,600 B | `10459f03c170bd21b0d0134943cfd0c10348fb5e9099b30693ae97f2ce4c767e` |
| run log `build/recon/round696/canonB_run.log` | 53,806 B | `6406bff33774f9ec7e3674814a9fe7d46dd2392a38899236b1f0abec12b02990` |
| `docs/data/round678_tick451_canonical_overlay.json`（50,060 B，CRLF；LF blob `3e02b530…`） | 50,060 B | `da1d1b053045531d9af104c19ee2b99a7382f32a2c85aead7ec4da5699b24555` |
| 对比图 `build/recon/round696/present_engine_4k_truedefault_canonical_vs_oracle.png`（3200×1050） | 1,194,289 B | `579f94f805150fae3d3a42de8d2be57b100a363e4ee65bbb363bd4ce4eea2707` |
| band/HUD JSON `build/recon/round696/canonB_bands.json` | — | `aa83cadf8951fa5d7140de0c145786462681f0e03b7e3e578200fd5979a65dca` |
| figure 生成脚本 `build/recon/round696/make_canonB_compare_figure.py` | — | `d56982edc5988928a24dc597be4ac8dec2b231b60dc8e2310f705b65ca93152b` |
| R686 旧 engine PNG（历史）`build/recon/round686/present_final/present_engine_4k_truedefault.png` | 3,668,094 B | `270525187ad299fb94449152baf8f8309f47a7c602e01908f69666876fe6d9fa` |
| R686 旧 compare JSON（历史）`build/recon/round686/present_final/present_compare_truedefault_vs_tick451_retail.json` | — | `99e736a533b375fca26388cd0689dd25558b927dd38d34eeac65224ed00cda9f` |
| R686 旧 env 的 overlay（历史）`build/recon/agent_round507/p4_rival/v6d_state_overlay.json` | — | `1c51ab2aec8eed2819b9d6c232f87e4148decbc21144b17f08bb5496d597431e` |

- oracle 来源：`build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png`（tick451 retail
  present；由 R505 `same_run.rdc` / `verify.json` 的 same-run 证据确定；compare 工具 note 的
  `vulkan_png filename class is unknown` 只是文件名启发式，不证明/否定来源）。
- **canonical run 状态**：`canonB_run.log` 末尾 state 记录为 `lap 1/2, position 8/8,
  countdown 0.95 s, speed 0.0 km/h, sim_tick 451`（`countdown_s=0.953125`, `best_s=93.1875`）。
  该次运行把 `--state-json` 写到了 `build/recon/round686/present_final/truedefault_state.json`
  （沿用 R686 runner 的路径，16:26 被重写，值仍是 tick451 的同状态）；Round 696 没有另存一份
  新 state JSON。这是路径习惯问题，不是状态变化。
- **env/overlay 差异（R686 v6d vs R696 canonical）**：`NFS4_*` 中只有两处不同——
  `NFS4_CAPTURED_STATE_OVERLAY` 从 `build/recon/agent_round507/p4_rival/v6d_state_overlay.json`
  换成 `docs/data/round678_tick451_canonical_overlay.json`（新 overlay 多 `hud_opponents` 8 行：
  `grid_slot/rank/name/paint_hsv`），`NFS4_ACTUAL_DRAW_TRACE` 指向本轮 `canonB_trace.bin`。
  `canonB_env.json` 仍带 legacy `NFS4_CAPTURED_PRIMARY_K` 与 `NFS4_CAPTURED_RIVAL_EXTRA_PARTS`
  （与 R692 canonical env 相同）；log 第 397 行明确 `NFS4_CAPTURED_PRIMARY_K ignored`，
  R688 起 `rival_extra_parts` 走 state 谓词（env 字段不再被读取）。Round 696 的
  `gateconfirm696_env.json` 已不含这两个 legacy 变量。
- canonical run log 关键行：L396 `captured-state overlay applied: 8 racer centres, captured raw
  bases (8 available)`；L397 `captured rival slot-206 colours: integer HSV formula ... (NFS4_CAPTURED_PRIMARY_K ignored)`；
  L399 `captured overlay hud_opponents: 8 state-built rows`；L400
  `NFS4_CAPTURED_STATE_OVERLAY D:/GitHub/nfs4/docs/data/round678_tick451_canonical_overlay.json: 8 captured racer centres+bases applied, tick451 frozen (start_tick 512)`。
- canonical engine PNG 的 binary sha256 未记录在这批 Round 696 materials 里（`canonB_run.log`
  无 binary sha 头，本轮没有重建、没有重跑）；provenance 以 lead 的 Round 696 run 工件为准。
  同 HEAD `d734d7bf` 的 `gateconfirm696` 二进制另见
  `build/recon/round696/gateconfirm696_evidence.json`（那是 960×540 gate run 的 binary，不是
  这张 4K PNG 的 binary，不应写成同一个）。

## 3. 对比图与复现命令

对比图：`build/recon/round696/present_engine_4k_truedefault_canonical_vs_oracle.png`
（3200×1050；左 = oracle `same_run_4k.png`，右 = engine canonical PNG；标题行含
`RGB MAE 0.795548603  PSNR 37.391125 dB  diff 9.764890%`）。样式模仿
`build/recon/final_compare/present_B_tick451_vs_retail.png`（同一 18,18,18 底色、白标题、
琥珀 ORACLE / 蓝 ENGINE 标签、两张 1600×928 面板并排）。**图很大，不 commit**；只在
gitignored 的 build 路径保留并记录 sha256；`canonB_bands.json` 与生成脚本同样留在 build。

```bash
# cwd = D:/GitHub/nfs4
# 1) engine 4K 截图（canonB_env.json 是 lead 的 full env：canonical overlay + trace 输出 + 4K run env）
#    canonB_run.log 显示 swapchain 3840×2160、frame limit 2；run args 沿用 R686 present B runner：
#    --config configs/state_bridge_grid.yaml --width 3840 --height 2160 --frames 2
#    --screenshot <abs PNG>；config 名未写入 canonB_run.log，是同类 run 的固定参数。
#    （canonical run 的 state-json 目标见 §2 的路径说明）

# 2) data-level gate 预检（present 工具读图前会自己跑；不读 PNG）
bash scripts/check_stage4_dense.sh --mode target

# 3) 只读 compare（--diagnostic-only：本报告永不作 stage-4 exit evidence）
python tools/memory_recon/stage4_present_compare.py \
  build/recon/round696/present_engine_4k_truedefault_canonical.png \
  build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png \
  --diagnostic-only \
  --json build/recon/round696/canonB_compare.json

# 4) 对比图 + band/HUD 复核（只读两张 PNG；输出图、canonB_bands.json）
python build/recon/round696/make_canonB_compare_figure.py
```

- compare 工具的报告字段：`diagnostic_only=true`、`stage4_report_eligible=false`、
  `gate.status=PASS`（这是它读图前跑的数据级 gate；legacy dense audit 的读数，见 §5），以及
  notes 两条（oracle filename class unknown；diagnostic-only）。
- 不使用任何 reference image 调参；本轮未改 `configs/state_bridge_grid.yaml`、compare 工具、
  gate 阈值或任何 engine 源码。

## 4. 与 R686 v6d 的差异归因

R686 旧 v6d 基准（`build/recon/round686/s5_present686_REPORT.md`）：RGB MAE **1.024205769**、
PSNR **31.335919 dB**、diff **839,740 px / 10.124180 %**、max 255；HUD 框 MAE **8.229779** /
share **22.3202 %**。Round 696 canonical：见 §0/§1。

1. **HUD 归零（可归因，已定位）**：canonical overlay 带 `hud_opponents` 8 行；log L399
   `captured overlay hud_opponents: 8 state-built rows`。视觉上，旧 v6d engine 的 HUD 对手行
   顺序/颜色（Wild 1, Sleepy, Gotcha, Bully, Scream, Bogey, Ace, River）
   与 oracle（Wild 1, Bogey, Sleepy, Bully, Gotcha, Scream, Ace, River）不一致；canonical
   engine 逐行与 oracle 一致。像素证据：HUD 框绝对误差和 **5,688,423 → 1,043**，HUD 框
   差异像素 **29,316 → 1,043**（框内 480×480=230,400 px），全局误差份额 **22.3202 % → 0.0053 %**。
   剩余 1,043 px 是 HUD 框内残余（MAE 0.001509），不是字面上的“0”。
2. **R686 → R696 只改了 HUD 左侧列**：两张 engine PNG 直接差分 **29,804 px**，全部位于
   x∈[18,197] 的左 HUD 列：其中 28,273 px 在 HUD 框（y1680–2160）内，1,531 px 在同列
   y1440–1680（POSITION 面板上沿）与 y0–240（minimap 上部）；y240–1200 的云/车/scene 带
   在两张 engine PNG 之间 **0 px 变化**。因此 R686→R696 的 MAE 改善
   （−0.228657166）与 diff 像素减少（−29,801）**可以完全归到 canonical overlay 的 HUD 行**
   （不是 scene 改动，不是从 oracle 调参）。全局 diff 仍存在（9.76 %）与这部分归因不矛盾：
   未改动的 scene 本来就有差。
3. **剩余 canonical 差异（本轮未归因闭合）**：y240–480 **58.254 %**（最大带，未归因）、
   y480–720 **31.580 %**（云带，lead 标注）、y960–1200 **9.504 %**（车区，lead 标注）、
   其余各带 <1 %（合计 0.662 %）。这些是 report-only 的残差带；本轮没有为它们跑归因实验，
   不写成“已解决”，也不从它们反推/调参。是否可归到 per-run 云/车辆状态或几何，留给后续
   基于内存数据证据的归因；present 图只作为最后的回归报告。
4. **non-claim**：canonical 0.795548603 只是“report-only 像素差变小了”；它不是数据级 gate
   通过，不是参考图门槛通过（参考图仍为 R686 的 53.018380 / 40.629711 / 41.529386，本轮未
   重跑），也不是“只剩云”或“0 差异”。

## 5. 与「数据级 gate 7/7 raw PASS」的关系

- **数据级 gate（同 HEAD `d734d7bf`，Round 696 `gateconfirm696.json`）**：
  `numeric_pass_pipelines` = **P207, P327, P328, P447, P448, P537, P538**（7 条）；
  `raw_bit_pass_pipelines` = **同一组 7 条**（即“numeric+raw PASS 7/7”）；`pending_pipelines`
  = **[P208]**；`raw_bit_pending_pipelines` = **[]**；`missing_in_scope_pipelines` = `[]`；
  `out_of_scope_pipelines` = `[P551]`；**`ready=false`，`status=stage4_v4_gate
  PARTIAL_NOT_READY`**。gate 由内存派生的数值字段/管线原始位比较得出，**不读任何 PNG，
  没有 MAE/SSIM/PSNR 判据**；`gateconfirm696_evidence.json` 的 `no_reference_image=true`、
  `no_mae=true`。
- **先后关系**：`stage4_present_compare.py` 在打开任何 PNG 之前先跑
  `scripts/check_stage4_dense.sh --mode target`，只有该数据级检查 PASS 才允许读图；之后才产出
  present 对比数字。`canonB_compare.json` 里的 `gate.status=PASS` 就是这个“读图前数据级
  gate PASS”的记录；compare 报告本身用 `--diagnostic-only` 标成
  **`stage4_report_eligible=false`**，永远不会成为 stage-4 exit evidence。
- **不能读成**：
  - “7/7 raw PASS” = 7 条被评的 in-scope pipeline 的 numeric 与 raw-bit 均 PASS；不是 8 条，
    因为 **P208 仍是 UNTRACKED_NOT_COMPARED**（numeric pending `[P208]`），
    `ready=false` 不因 present 数字改善而变 true；
  - “present MAE 0.795548603 < 某阈值所以 PASS” —— **没有 MAE 门槛**；既没有定义通过线，
    也没有把像素指标拿来做参数/算法选择；
  - “legacy `scripts/check_stage4_dense.sh --mode target` 打印 PASS” ≠ 现代 `ready=true`；
    `ready=true` 要求所有 in-scope THRASH pipeline（含 P207、P208、P327、P328、P447、P448、
    P537、P538）都 present 且 numeric PASS 且 raw-bit PASS。当前 P208 未比较，所以仍是
    `PARTIAL_NOT_READY`。
- 因此本基准只是把 **tick451 present (B) 的 report-only 参考数字** 固定为 canonical overlay
  版本（0.795548603）；数据级验收口径不变，gate 阈值/配对/raw 判据未动。

## 6. 相关文档

- [STAGE4_FINAL.md](STAGE4_FINAL.md) §5（present 段；Round 696 canonical 说明）
- [STAGE4_STATUS.md](STAGE4_STATUS.md) §4（present / 参考图报告）
- [STAGE5_FINAL.md](STAGE5_FINAL.md) §1.5（同 HEAD present；Round 696 更新）
- [PHASE_STATUS.md](PHASE_STATUS.md)（阶段 5 数字索引）
- R686 旧报告（历史）：`build/recon/round686/s5_present686_REPORT.md`
- 本轮报告：`build/recon/round696/s5_baseline696_REPORT.md`
