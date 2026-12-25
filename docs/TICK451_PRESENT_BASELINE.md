# tick451 present (B) canonical-overlay 基准（Round 696，s4 rival-livery HSV fix 后）

**定位（先读）**：本页记录的是 **present (B)**——`truedefault tick451 4K engine 截图` 对
`tick451 retail present PNG (same_run_4k.png)` 的**报告级像素基准**（report-only）。
它**不是**阶段 4/5 gate 通过，**不参与**任何 gate 判定，**不设 MAE/PSNR 门槛**，也没有用
oracle 图反推或调节任何参数、shader、默认值。数据级验收仍以
[STAGE4_FINAL.md](STAGE4_FINAL.md) / [STAGE4_STATUS.md](STAGE4_STATUS.md) 的 tick451 内存
数值 gate 为准；两者是**先后报告关系**，不是互相替代关系（见 §5）。

Round 696，**HEAD `920309bb`**（s4 rival-livery HSV fix：worktree commit `1752b412` → 合入
`920309bb`；base `d734d7bf`）。本页的**当前基准**是 **s4 fix 后**的 canonical-overlay 4K PNG
（`present_engine_4k_truedefault_canonical_s4fix.png`）；s4 修前的 canonical 基准
（`present_engine_4k_truedefault_canonical.png`，RGB MAE 0.795548603）作为历史对照保留在本页。
s4-carresidue 做了 engine 修复 + gate/4K 重跑（报告 `build/recon/round696/s4_carresidue_REPORT.md`）；
s5-docs 只更新文档（本页 + 四份状态文档），**未改 engine/config/gate 阈值，未跑 cargo，未按参考图调参**。

## 0. TL;DR

| 项 | canonical overlay + s4 fix（**当前基准**，HEAD `920309bb`） | canonical overlay 修前（历史，`d734d7bf`） | R686 旧 v6d（历史对照） |
|---|---:|---:|---:|
| RGB MAE（8-bit） | **0.723110653** | 0.795548603 | 1.024205769 |
| PSNR RGB | **38.411313 dB** | 37.391125 dB | 31.335919 dB |
| max \|ΔRGB\| | **119** | 206 | 255 |
| 差异像素 / 占比 | **774,848 / 9.341821 %** | 809,939 / 9.764890 % | 839,740 / 10.124180 % |
| RGBA MAE | **0.542332990** | 0.596661452 | 0.768154327 |
| y960–1200 band RGB MAE / 全局误差份额 | **0.028699 / 0.441 %** | 0.680493 / 9.504 % | — |
| HUD 框 MAE / err share | **0.001509 / 0.0058 %** | 0.001509 / 0.0053 % | 8.229779 / 22.3202 % |

- **s4 fix（rival livery HSV）**：修前 engine 的 `retail_car_tint::tint_rival_texture` 用
  `pairfinal` run 的静态 per-rival 表（`RIVAL_PAINTS[rival]` / `RIVAL_LIVERY_C12[rival]` /
  `RIVAL_LIVERY_MASK_BGRA[rival]`，均读自 `pairfinal.full.bin`）按 **rival 槽位**取车漆颜色与
  C12/mask。R505 tick451 与 pairfinal 的 **racer 队列顺序/HSV 不同**：pairfinal
  `[River,Ace,Bogey,Scream,Bully,Gotcha,Sleepy,Wild 1]`，R505
  `[River,Ace,Scream,Gotcha,Bully,Sleepy,Bogey,Wild 1]`（overlay `raw_ad4` +0x1E8 grid_slot 与
  +0xA20..A28）。于是 rival1 Scream（FF50）被染成 pairfinal Bogey 的红漆、rival2 Gotcha（LDIA）
  被染成 pairfinal Scream 的黄漆（§4）。**修复**：从 overlay `raw_ad4` 的 per-racer
  **+0xA20/+0xA24/+0xA28 HSV** 取本 run 车漆，新增
  `tint_rival_texture_hsv(...)`（`crates/nfs4-engine/src/retail_car_tint.rs`）；C12/mask 从原
  `nfs4.exe` .data 的 **0x5ABC40/0x5ABC60/0x5ABC98/0x5ABC9C** 表按 palette index 查（alpha 取
  palette entry 第 4 字节）；`crates/nfs4/src/main.rs` 解析 raw_ad4 HSV → env、`crates/nfs4-engine/src/lib.rs`
  spawn 时选用新路径；无 captured paint 时回退旧 `tint_rival_texture`（默认/非 overlay 行为不变）。
  新单测 `retail_car_tint::tests::livery_tables_are_indexed_by_palette_entry_and_match_pairfinal`
  （pairfinal 7/7 旧常量等值 + R505 FF50 idx3 向量）；`cargo test -p nfs4-engine --lib`
  **272 passed**。全部输入来自 raw_ad4 / 原 exe .data / 反编译链，**没有按参考图调参**。
- **修后数字**（同 HEAD 重跑，见 §1）：RGB MAE **0.795548603 → 0.723110653**（−0.072437950）、
  PSNR **37.391125 → 38.411313 dB**（+1.020188）、diff **809,939 → 774,848 px**（9.764890 % →
  9.341821 %）、max **206 → 119**；band y960–1200 RGB MAE **0.680493 → 0.028699**（−95.8 %）、
  band share **9.504 % → 0.441 %**、band diff px **53,920 → 18,976**、>16 **21,503 → 455**、
  >64 **2,468 → 233**。
- **残余 0.44 %（诚实边界）**：band y960–1200 修后仍有 18,976 diff px（带内 2.059 %）、>16 455、
  >64 233。其中 **349 个 >16 px 是新出现的**（修前在阈值内）：x `[2400,2464] y[997,1037]`（325，
  近车 BMW5 后窗带）与 x `[1900,1950] y[997,1037]`（24，FF50）；同时 21,397 个旧 >16 px 被修好。
  新差异来自 C12/mask 的选择仍用 `choose_palette_index(捕获 HSV)` 反推 palette idx，而**不是**
  retail 的 `RacerInfo+0x6C` 字段（`*(*(racer+0x218)+0x6C)`）。R505 的 raw_ad4 没有 RacerInfo 内容，
  也没有同 run 0x7C4D64 的 8×0x70 记录 → 需要**下一次同 run 采 RacerInfo+0x28（car_paint_color）
  与 +0x6C（palette idx）** 才能闭合（§4）。剩余 455 个 >16 px 未再进一步归因，不做猜测性结论。
- **其余剩余带**（份额按新的全图绝对误差和重算：修前 19,795,795 → 修后 17,993,307）：y240–480
  **64.090 %**（仍是最大带，未归因）、y480–720 **34.743 %**（云带，lead 标注）、y960–1200
  **0.441 %**、其余各带合计 0.726 %。这些剩余带**没有全部归因闭合**，不能宣称“已全部解释/通过”。
  归因时保留 [STAGE4_STATUS.md](STAGE4_STATUS.md) §4 的 report-only 口径，不从像素反推参数。
- **数据级 gate 未变**：同 HEAD 的 `s4_carresidue_gate.json` 仍是 **numeric+raw PASS 7/7**、
  pending **[P208]**、raw pending `[]`、`ready=false` / `PARTIAL_NOT_READY`；**canonical gate 7/7
  unchanged**（修前 `gateconfirm696.json` 与修后 `s4_carresidue_gate.json` 的 numeric/raw/pending
  top-level 完全相同）。present 基准既不增加也不减少 gate 的 PASS 数（§5）。

## 1. 基准数字（canonical B + s4 fix）

s4 fix 后的值由 `build/recon/round696/canonB_s4fix_stats.py` 对同一批 PNG 只读重算
（`build/recon/round696/canonB_s4fix_stats.json`）；脚本的 pre-fix 分支逐项复现旧
`canonB_compare.json` / `canonB_bands.json`（`contract_checks` 6/6 true，含 MAE、RGBA MAE、PSNR、
diff px、band MAE、band share），口径与 `tools/memory_recon/stage4_present_compare.py` 相同。
**`diagnostic_only=true`、`stage4_report_eligible=false` 的 report-only 定位不变。**

| 指标 | 值（s4 fix 后） |
|---|---:|
| 尺寸 / 像素数 | 3840×2160 / 8,294,400 |
| RGB MAE（8-bit channel 均值） | **0.723110652970679** |
| RGBA MAE | 0.5423329897280093 |
| per-channel MAE R / G / B / A | 0.740463325 / 0.741474248 / 0.687394387 / 0.0 |
| RGB MSE（8-bit） | 9.374521002121913 |
| PSNR RGB | **38.41131274489469 dB** |
| max \|ΔRGB\| | **119** |
| RGB 差异像素 / 占比 | **774,848 / 9.341820987654321 %** |
| RGBA 差异像素 / alpha-only diff | 774,848 / 0 |
| rgb_exact / rgba_exact | false / false |
| pixel-max-channel diff 百分位 p50/p90/p99/p99.9/max | 0 / 0 / 18 / 25 / 119 |
| 差异 bbox（inclusive x0,y0,x1,y1） | [0, 14, 3839, 2057] |
| 有差异的行 / 列 | 1,583 / 3,812 |
| 240 px tile 有差异 | 127 / 144 |

Band / HUD 复核（同一只读脚本；误差份额 = 该带 RGB 绝对差之和 / 全图 RGB 绝对差之和，
**按修后全图绝对误差和 17,993,307 重算**；修前的 58.254 % / 31.580 % / 9.504 % 改为相对修前
总和 19,795,795 的旧份额）：

| 带（y 范围，全宽 3840） | RGB MAE | 全局误差份额 | 带内差异像素占比 |
|---|---:|---:|---:|
| y0–240 | 0.000834 | 0.013 % | 0.215 % |
| **y240–480** | **4.170980** | **64.090 %** | 40.260 % |
| **y480–720**（云带） | **2.261073** | **34.743 %** | 37.892 % |
| y720–960 | 0.040538 | 0.623 % | 1.934 % |
| **y960–1200**（车区） | **0.028699** | **0.441 %** | 2.059 % |
| y1200–1440 | 0.004831 | 0.074 % | 1.416 % |
| y1440–1680 | 0.000338 | 0.005 % | 0.097 % |
| y1680–1920 | 0.000680 | 0.010 % | 0.200 % |
| y1920–2160 | 0.000023 | 0.000 % | 0.004 % |
| **HUD 框 y1680–2160 × x0–480** | **0.001509** | **0.0058 %** | 0.453 % |

- y240–480、y480–720、y960–1200 三带合计 **99.274 %**，其余各带合计 0.726 %。
- HUD 框内绝对误差和修前/修后都是 1,043（差异像素 1,043，框内 MAE 0.001509 不变）；只有
  share（分母变小）从 0.0053 % 变成 0.0058 %。
- band y960–1200 的修前 → 修后：RGB MAE **0.680493 → 0.028699**、diff px **53,920 → 18,976**、
  >16 **21,503 → 455**、>64 **2,468 → 233**、max **206 → 119**。s4 报告里引用的修前
  `1.029364` 是**像素 max-channel 均值**（同口径修后 **0.056623**）；上面用的是 RGB 三通道均值
  `0.680493`（与 `canonB_bands.json` 一致）。
- 修前 canonical 的同一组值（历史对照）：RGB MAE 0.7955486030735597、RGBA MAE 0.5966614523051698、
  PSNR 37.39112514436998 dB、diff 809,939 / 9.76488956404321 %、max 206、MSE 11.856809614519033、
  p50/p90/p99/p99.9/max = 0 / 0 / 19 / 29 / 206、bbox [0,14,3839,2057]、rows/cols 1,583/3,812、
  tiles 127/144。

## 2. 来源 / 工件 / sha256

| 工件（相对 repo root，均在 gitignored 的 `build/` 或已 tracked 的 `docs/data/`） | 大小 | sha256 |
|---|---:|---|
| **s4 fix 后 engine PNG** `build/recon/round696/present_engine_4k_truedefault_canonical_s4fix.png`（3840×2160 RGBA） | 3,670,971 B | `a2ae0068676b249367fea42265dfeec0d9ce592fbc6bd0efa3afc96f110d7698` |
| **s4 fix 后统计** `build/recon/round696/canonB_s4fix_stats.json` | 7,608 B | `694e8f6155802fc949bc5c2afc39483584a55828358afb2975971767e90bbd2f` |
| 统计脚本（只读）`build/recon/round696/canonB_s4fix_stats.py` | 6,162 B | `cf44a3115ca282c445e199f2d47cdfd0ea2094aedfcabbe5a4c67b6380e7d47b` |
| **s4 gate JSON** `build/recon/round696/s4_carresidue_gate.json` | 75,591 B | `70b138a6683e293991eefdc3348a04ec59ea17edce99798e1d23a4dcccc33c12` |
| s4 gate trace `build/recon/round696/s4_carresidue_gate_trace.bin`（1,041,600 B） | 1,041,600 B | `88900b5802f4dbcdff613b96a8d944535205e35ee1a66dfeff0f38f5ea13f93f` |
| s4 gate env `build/recon/round696/s4_carresidue_gate_env.json` | 6,001 B | `8e3bcb0d55abe768e0b16563536d3f8e241dee4ed7f5c59222bfaa084befc8a2` |
| s4 4K trace `build/recon/round696/s4_carresidue_4k_trace.bin`（1,041,600 B） | 1,041,600 B | `cd86ea8a5c888f5e3f59cd92c1ea45fa0ff610e988cebe90480bef796e10b087` |
| s4 4K run log `build/recon/round696/s4_carresidue_4k_run.log` | 54,364 B | `ad68e471a70fb943cdca4f0d7244202b9e988f9929f06f0178278a3eee5ea9c5` |
| s4 4K state `build/recon/round696/s4_carresidue_4k_state.json` | 185 B | `adef8ef91d98eb31f61abe032eca7cda1b5da1ddbdb90a87c229d33dcac2e553` |
| s4 result `build/recon/round696/s4_carresidue_result.json` | 748 B | `72b130826e415d315508a0a1166a31551c63b16e630813bd55f477f62ebdb2d3` |
| s4 复核 runner `build/recon/round696/s4_carresidue_verify.py` | 4,628 B | `faeedaf846b84840ee7ca11667d8157831a94c1f0a8f4424dcd46796daf5170d` |
| oracle PNG `build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png`（3840×2160 RGBA） | 5,268,624 B | `5a48141e7cd33c00a641008b871e2ab6a562d541c9c5f2c089f4ad067fb34f91` |
| `docs/data/round678_tick451_canonical_overlay.json`（50,060 B，CRLF；LF blob `3e02b530…`） | 50,060 B | `da1d1b053045531d9af104c19ee2b99a7382f32a2c85aead7ec4da5699b24555` |
| 修前 engine PNG（历史）`build/recon/round696/present_engine_4k_truedefault_canonical.png` | 3,667,806 B | `0dadb73e7d9983bd097dad90458b929b66fc738c422c17371a86c0328bc57eef` |
| 修前 compare JSON（历史）`build/recon/round696/canonB_compare.json` | 12,666 B | `0ff017bc6e8b46f9ffcb2830c52b00521f43ad84f742adb35f5804362cf50970` |
| 修前 env（历史）`build/recon/round696/canonB_env.json` | 6,214 B | `d9506d1aa5ff7e6cc4cf2ad9dd140e5e58a5b0d03bfff5d805af8333310dc67e` |
| 修前 trace（历史）`build/recon/round696/canonB_trace.bin` | 1,041,600 B | `10459f03c170bd21b0d0134943cfd0c10348fb5e9099b30693ae97f2ce4c767e` |
| 修前 run log（历史）`build/recon/round696/canonB_run.log` | 53,806 B | `6406bff33774f9ec7e3674814a9fe7d46dd2392a38899236b1f0abec12b02990` |
| 修前对比图（历史，标题含旧数字）`build/recon/round696/present_engine_4k_truedefault_canonical_vs_oracle.png`（3200×1050） | 1,194,289 B | `579f94f805150fae3d3a42de8d2be57b100a363e4ee65bbb363bd4ce4eea2707` |
| 修前 band/HUD JSON（历史）`build/recon/round696/canonB_bands.json` | 5,706 B | `aa83cadf8951fa5d7140de0c145786462681f0e03b7e3e578200fd5979a65dca` |
| 修前 figure 脚本 `build/recon/round696/make_canonB_compare_figure.py` | 6,506 B | `d56982edc5988928a24dc597be4ac8dec2b231b60dc8e2310f705b65ca93152b` |
| R686 旧 engine PNG（历史）`build/recon/round686/present_final/present_engine_4k_truedefault.png` | 3,668,094 B | `270525187ad299fb94449152baf8f8309f47a7c602e01908f69666876fe6d9fa` |
| R686 旧 compare JSON（历史）`build/recon/round686/present_final/present_compare_truedefault_vs_tick451_retail.json` | — | `99e736a533b375fca26388cd0689dd25558b927dd38d34eeac65224ed00cda9f` |
| R686 旧 env 的 overlay（历史）`build/recon/agent_round507/p4_rival/v6d_state_overlay.json` | — | `1c51ab2aec8eed2819b9d6c232f87e4148decbc21144b17f08bb5496d597431e` |

- oracle 来源：`build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png`（tick451 retail
  present；由 R505 `same_run.rdc` / `verify.json` 的 same-run 证据确定）。
- **s4 fix 后 run 状态**：`s4_carresidue_4k_state.json` 仍是
  `lap 1/2, position 8/8, countdown 0.953125 s, speed 0.0 km/h, sim_tick 451`（`best_s=93.1875`）；
  run log 第 3–4 行有 `DEBUG captured rival model IDs: ["BMW5","FF50","LDIA","P911","FM50","P911","LDIA"]`
  与 `DEBUG captured rival paint HSV: ["50:13:212","35:255:215","139:14:210","0:0:5","171:190:70","1:254:152","35:254:178"]`
  （per-run R505 HSV，7 个 rival；`0:0:5` 是 P911 的 slot 4），L397 `captured-state overlay applied:
  8 racer centres, captured raw bases (8 available)`，L400 `hud_opponents: 8 state-built rows`。
- s4 fix 的 4K run 用的是 worktree `build/tmp/wt_g696_carresidue/target/debug/nfs4.exe`
  （sha256 `59f2a7cd00fd65013e1d1fb7181d079d0db4d79075f7f24308b7707f2c3fe4a3`，见
  `s4_carresidue_result.json` / `s4_carresidue_verify.py` 的 `BIN`）；env 同 canonical `canonB_env.json`
  （仅 trace/state 路径重定向，overlay = tracked canonical）。worktree 在 `920309bb` 之前基于
  `d734d7bf`、修复合入后 HEAD = `920309bb`（`920309bb` 与 `1752b412` 的 `crates/` 内容相同，差别只在
  修前 baseline 文档提交 `8d6b6e2f`）。
- 旧 `canonB_env.json` 仍带 legacy `NFS4_CAPTURED_PRIMARY_K` 与 `NFS4_CAPTURED_RIVAL_EXTRA_PARTS`
  （修前 log L397 / 修后 log L398 明确 ignore）；修后 env 的 gate 版本（`s4_carresidue_gate_env.json`）已不含这两个变量。

## 3. 复现命令

```bash
# cwd = D:/GitHub/nfs4
# 1) s4 fix 后的 gate（960×540）+ 4K present 重跑（worktree binary；脚本不跑 cargo）
#    runner: build/recon/round696/s4_carresidue_verify.py
#    - gate env 来自 build/recon/round692/s4_gammadef692_canon_env.json，
#      NFS4_CAPTURED_STATE_OVERLAY = docs/data/round678_tick451_canonical_overlay.json，trace 重定向
#    - 4K env 来自 build/recon/round696/canonB_env.json，仅 trace/state/screenshot 路径重定向
python build/recon/round696/s4_carresidue_verify.py

# 2) 只读重算本页 §1 的 metrics + band/HUD 表（并校验 pre-fix 分支 == 旧 compare/bands）
python build/recon/round696/canonB_s4fix_stats.py
```

- 旧的对比图（标题含 0.795548603 / 37.391125 dB / 9.764890%）只对应修前 PNG，保留为历史；
  s4 fix 后没有重新生成对比图，本页只记录 `canonB_s4fix_stats.json` 的统计数字和图片 sha256。
- 不使用任何 reference image 调参；s4 fix 未改 `configs/state_bridge_grid.yaml`、compare 工具、
  gate 阈值或 raw 判据；s5-docs 未改文档之外的任何文件。

## 4. 差异归因

R686 旧 v6d 基准（`build/recon/round686/s5_present686_REPORT.md`）：RGB MAE **1.024205769**、
PSNR **31.335919 dB**、diff **839,740 px / 10.124180 %**、max 255；HUD 框 MAE **8.229779** /
share **22.3202 %**。

1. **R686 v6d → canonical overlay（修前，已定位）**：canonical overlay 带 `hud_opponents` 8 行；
   log L399 `captured overlay hud_opponents: 8 state-built rows`。旧 v6d engine 的 HUD 对手行
   顺序/颜色（Wild 1, Sleepy, Gotcha, Bully, Scream, Bogey, Ace, River）与 oracle（Wild 1, Bogey,
   Sleepy, Bully, Gotcha, Scream, Ace, River）不一致；canonical engine 逐行与 oracle 一致。像素证据：
   HUD 框绝对误差和 **5,688,423 → 1,043**，差异像素 **29,316 → 1,043**，全局误差份额
   **22.3202 % → 0.0053 %**（旧分母）。R686 → canonical 两张 engine PNG 直接差分 **29,804 px**，
   全部位于 x∈[18,197] 的左 HUD 列；y240–1200 的云/车/scene 带 0 px 变化。
2. **canonical 修前 → s4 fix（本轮，已定位并修复）**：车区 band y960–1200（修前 9.504 % 全局
   share、53,920 diff px、>16 21,503）的主因是 **rival livery 256×256 漆面纹理用了 pairfinal 的
   静态 per-slot 表**（按 rival 槽位取车漆 HSV/C12/mask），而 **R505 tick451 的 per-run racer
   顺序/HSV 不同** → 错漆色。归因来自
   * R505 tick451 overlay `raw_ad4` 的 per-racer paint HSV（+0xA20/+0xA24/+0xA28）：rival1
     Scream/FF50 = `35:255:215`（黄，A=105），而旧表用 pairfinal rival2 Bogey `[159,8,0]`（红）；
     rival2 Gotcha/LDIA = `139:14:210`（浅灰白），旧表用 pairfinal rival3 Scream `[178,146,1]`
     （黄）；其余 slot 同样错位（`s4_carresidue_REPORT.md` §0 表）。
   * 反编译链 `sub_508770 → sub_508610 → sub_4EF920 → sub_4EEC50 → sub_4EE620 → sub_4EE550 →
     sub_4EE210`：C12/mask 由 `car.fce` 调色板 index 从原 exe .data 表 `0x5ABC40`
     （C12）/`0x5ABC60`（mask BGRA）/`0x5ABC98`/`0x5ABC9C`（palette → 表行 index）查得。
   * 修复后同 HEAD 重跑：band y960–1200 RGB MAE **0.680493 → 0.028699**（−95.8 %），diff px
     **53,920 → 18,976**，>16 **21,503 → 455**，>64 **2,468 → 233**，band share **9.504 % →
     0.441 %**；全帧 MAE −0.072437950，PSNR +1.020188 dB。数据级 gate 数字不变
     （**canonical gate 7/7 unchanged**，pending [P208]）。新单测名与文件见 §0；
     `cargo test -p nfs4-engine --lib` **272 passed**。
3. **修后残余（未闭合，诚实边界）**：band y960–1200 仍有 **18,976 / 2.059 %** 差异像素（带内）、
   mean 0.028699、>16 **455**、>64 **233**；全局 share 0.441 %。349 个 >16 px 是修后新出现的
   （x `[2400,2464] y[997,1037]` 325 = 近车 BMW5 后窗带；x `[1900,1950] y[997,1037]` 24 = FF50；
   同时 21,397 个旧 >16 px 被修好）。这些新差异来自 C12/mask 仍用
   `choose_palette_index(捕获 HSV)` 反推 palette idx，而不是 retail 的 `RacerInfo+0x6C`
   （`*(*(racer+0x218)+0x6C)`）；R505 raw_ad4 没有 RacerInfo 内容，现有 R505 工件也没有同 run
   0x7C4D64 8×0x70 记录（R505 捕获 HSV 的 palette 反推为 `[idx2,idx3,idx0,idx3,idx4,idx0,idx1]`，
   一处 d=1）。**闭合需要下一次同 run 内存采样：`racer+0x218 -> RacerInfo` 的 `+0x28
   car_paint_color`（4B）与 `+0x6C palette idx`（4B），或 0x7C4D64 起 8×0x70 记录**；届时把
   `tint_rival_texture_hsv` 的 idx 换成捕获值、ph 换成 `rgb_to_hsv(car_paint_color)`。修后剩余
   455 个 >16 px 尚未进一步归因（集中在近车窗口带与 AA 边缘）。
4. **其余剩余带（未归因闭合）**：y240–480 **64.090 %**（最大带，未归因）、y480–720 **34.743 %**
   （云带，lead 标注）、y960–1200 **0.441 %**（本轮已修掉主因，残余如上）、其余各带合计 0.726 %。
   这些是 report-only 的残差带；本轮只对车区做了基于内存数据/反编译的归因与修复，其余带不从像素
   反推/调参；present 图只作为最后的回归报告。
5. **non-claim**：canonical s4 fix 后 0.723110653 只是“report-only 像素差变小了（车区主因已修）”；
   它不是数据级 gate 通过，不是参考图门槛通过（参考图仍为 R686 的 53.018380 / 40.629711 /
   41.529386，本轮未重跑），也不是“只剩云”或“0 差异”。

## 5. 与「数据级 gate 7/7 raw PASS」的关系

- **数据级 gate（HEAD `920309bb`，`build/recon/round696/s4_carresidue_gate.json`）**：
  `numeric_pass_pipelines` = **P207, P327, P328, P447, P448, P537, P538**（7 条）；
  `raw_bit_pass_pipelines` = **同一组 7 条**（即“numeric+raw PASS 7/7”）；`pending_pipelines`
  = **[P208]**；`raw_bit_pending_pipelines` = **[]**；`missing_in_scope_pipelines` = `[]`；
  `out_of_scope_pipelines` = `[P551]`；**`ready=false`，`status=stage4_v4_gate
  PARTIAL_NOT_READY`**。**canonical gate 7/7 unchanged**：与修前
  `gateconfirm696.json`（base `d734d7bf`）的 numeric/raw/pending top-level 完全一致。
  gate 由内存派生的数值字段/管线原始位比较得出，**不读任何 PNG，没有 MAE/SSIM/PSNR 判据**。
- **先后关系**：present 对比工具在打开任何 PNG 之前先跑 `scripts/check_stage4_dense.sh --mode target`
  数据级检查；之后才产出 present 数字。present 报告用 `--diagnostic-only` 标成
  **`stage4_report_eligible=false`**，永远不会成为 stage-4 exit evidence。
- **不能读成**：
  - “7/7 raw PASS” = 7 条被评的 in-scope pipeline 的 numeric 与 raw-bit 均 PASS；不是 8 条，
    因为 **P208 仍是 UNTRACKED_NOT_COMPARED**（numeric pending `[P208]`），
    `ready=false` 不因 present 数字改善而变 true；
  - “present MAE 0.723110653 < 某阈值所以 PASS” —— **没有 MAE 门槛**；既没有定义通过线，
    也没有把像素指标拿来做参数/算法选择；
  - “legacy `scripts/check_stage4_dense.sh --mode target` 打印 PASS” ≠ 现代 `ready=true`；
    `ready=true` 要求所有 in-scope THRASH pipeline（含 P207、P208、P327、P328、P447、P448、
    P537、P538）都 present 且 numeric PASS 且 raw-bit PASS。当前 P208 未比较，所以仍是
    `PARTIAL_NOT_READY`。
- 因此本基准只是把 **tick451 present (B) 的 report-only 参考数字** 固定为 canonical overlay +
  s4 fix 版本（0.723110653）；数据级验收口径不变，gate 阈值/配对/raw 判据未动。

## 6. 相关文档

- [STAGE4_FINAL.md](STAGE4_FINAL.md) §5（present 段；Round 696 s4 fix 后 canonical 说明）
- [STAGE4_STATUS.md](STAGE4_STATUS.md) §4（present / 参考图报告）
- [STAGE5_FINAL.md](STAGE5_FINAL.md) §1.5（同 HEAD present；Round 696 s4 fix 后更新）
- [PHASE_STATUS.md](PHASE_STATUS.md)（阶段 5 数字索引）
- R686 旧报告（历史）：`build/recon/round686/s5_present686_REPORT.md`
- Round 696 s4 归因/修复报告：`build/recon/round696/s4_carresidue_REPORT.md`
- Round 696 s5 文档报告：`build/recon/round696/s5_docs696_REPORT.md`
