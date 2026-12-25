# tick451 present (B) canonical-overlay 基准（Round 697，s4 palette-idx split fix 后）

**定位（先读）**：本页记录的是 **present (B)**——`truedefault tick451 4K engine 截图` 对
`tick451 retail present PNG (same_run_4k.png)` 的**报告级像素基准**（report-only）。
它**不是**阶段 4/5 gate 通过，**不参与**任何 gate 判定，**不设 MAE/PSNR 门槛**，也没有用
oracle 图反推或调节任何参数、shader、默认值。数据级验收仍以
[STAGE4_FINAL.md](STAGE4_FINAL.md) / [STAGE4_STATUS.md](STAGE4_STATUS.md) 的 tick451 内存
数值 gate 为准；两者是**先后报告关系**，不是互相替代关系（见 §6）。

Round 697，**HEAD `a1fab08d`**（s4 palette-idx split fix：worktree commit `d59b8437` → 合入
`a1fab08d`；base `772936fe`）。本页的**当前基准**是 **s4 palette-idx split fix 后**的
canonical-overlay 4K PNG（`build/recon/round697/s4_paletteidx697_final_4k.png`）；Round 696
的 s4-fix 基准（`build/recon/round696/present_engine_4k_truedefault_canonical_s4fix.png`，
RGB MAE 0.723110653）与修前 canonical 基准（0.795548603）作为历史对照保留在本页。
s4-paletteidx 做了 engine 修复 + gate/4K 重跑（报告
`build/recon/round697/s4_paletteidx697_REPORT.md`）；s4-roster 做了只读 RacerInfo roster 直读
（报告 `build/recon/round697/s4_roster697_REPORT.md`）；s5-docs 只更新文档（本页 + 四份状态
文档），**未改 engine/config/gate 阈值，未跑 cargo，未按参考图调参**。

## 0. TL;DR

| 项 | canonical overlay + R697 split fix（**当前基准**，HEAD `a1fab08d`） | R696 s4 fix（历史，`920309bb`） | canonical overlay 修前（历史，`d734d7bf`） |
|---|---:|---:|---:|
| RGB MAE（8-bit） | **0.721166651** | 0.723110653 | 0.795548603 |
| PSNR RGB | **38.472363 dB** | 38.411313 dB | 37.391125 dB |
| max \|ΔRGB\| | **106** | 119 | 206 |
| 差异像素 / 占比 | **774,214 / 9.334177 %** | 774,848 / 9.341821 % | 809,939 / 9.764890 % |
| RGBA MAE | **0.540874988** | 0.542332990 | 0.596661452 |
| y960–1200 band RGB MAE / 全局误差份额 | **0.011253 / 0.173 %** | 0.028699 / 0.441 % | 0.680493 / 9.504 % |
| HUD 框 MAE / err share | **0.001509 / 0.0058 %** | 0.001509 / 0.0058 % | 0.001509 / 0.0053 % |

- **rival livery: two indexes split（nearest paint vs driver id）**：retail 有**两个不同的
  index**，不能混用。`sub_4EF920` 经 `sub_4EF310` 的 **nearest-paint palette idx** 取 C10/C11
  （及 paint entry alpha）；`sub_508610` → `sub_40A500` 用 **`RacerInfo+0x6C` 的 driver id**
  （`0x5ABC80` 16 行 driver 表的行号）改写 C12 行 + livery mask。Round 696 把
  `RacerInfo+0x6C` 近似成了 `choose_palette_index(捕获 HSV)`。**修复**：只把 C12/mask 的查表
  换成 **name → driver id**（overlay `hud_opponents` 名字 → `driver_index_for_name()`；
  R505 tick451 rival `[Ace, Scream, Gotcha, Bully, Sleepy, Bogey, Wild 1]` →
  `[0, 1, 2, 3, 4, 5, 6]`），C10/C11/alpha 仍用 `choose_palette_index`；无名字/无 overlay
  时 `None` 回退 R696 行为。**实验反证**：把整块换成 driver id（C10/C11 也换）→ band >16
  455→16,315、band mean 0.499558（错方向）；只换 C12/mask → 0.011253 / 102（§2）。
- **R697 roster 证据（name→id）**：`RacerInfo = 0x7C4D64 + 0x70*i`，`racer+0x218` 指向记录
  基址（R697/R683 快照 8/8）；R697 fresh tick451 roster 顺序
  `[River, Wild 1, Ace, Bully, Bogey, Gotcha, Scream, Sleepy]`，`+0x6C` =
  `[0, 6, 0, 3, 5, 2, 1, 4]`。按名字归一 `+0x6C` 固定：**River 0, Ace 0, Scream 1, Gotcha 2,
  Bully 3, Sleepy 4, Bogey 5, Wild 1 6**；R697 tick451 **8/8**、R683 tick451 **7/7**（快照在
  Gotcha 的 +0x6C 被截断，R697 补齐）、pairfinal tick559 **8/8**，R505 按 roster 反推一致
  （§2）。`+0x28 car_paint_color` **不按 name 固定**（必须 per-run）。
- **修后数字**（§1）：RGB MAE **0.723110653 → 0.721166651**（−0.001944002）、PSNR
  **38.411313 → 38.472363 dB**（+0.061050）、diff **774,848 → 774,214 px**（9.341821 % →
  9.334177 %）、max **119 → 106**；RGBA MAE 0.542332990 → **0.540874988**；band y960–1200
  RGB MAE **0.028699 → 0.011253**（−60.8 %）、band share **0.441 % → 0.173 %**、band diff px
  **18,976 → 18,381**、>16 **455 → 102**、>64 **233 → 7**。
- **Round 696 新出现的 349 个 >16 全部清零**：BMW5 后窗 `x2400–2464,y997–1037` 325 → **0**；
  FF50 `x1900–1950,y997–1037` 24 → **0**。
- **残余 102 >16 / 7 >64（旧残差子集，未归因）**：final 的 >16 集、>64 集分别是 pre-696
  基线集与 s4fix 集的**严格子集**（`new_not_in_old=0`、`new_not_in_s4=0`）；>16 bbox
  `x1827..2150, y962..1064`，topmost 归属 **P327 78 / P447 24**；7 个 >64 全在
  `x1928..1937, y1049..1051`（**P327 7**）。这些是 round696 之前就有的旧残差，**非 palette
  idx 造成**，本轮未归因/未修（§5）。
- **其余剩余带**（份额按新全图绝对误差和 **17,944,934** 重算）：y240–480 **64.263 %**
  （仍是最大带，未归因）、y480–720 **34.837 %**（云带，lead 标注）、y960–1200 **0.173 %**、
  其余各带合计 0.726 %。这些剩余带**没有全部归因闭合**，不能宣称“已全部解释/通过”。
  归因时保留 [STAGE4_STATUS.md](STAGE4_STATUS.md) §4 的 report-only 口径，不从像素反推参数。
- **数据级 gate 未变**：同 HEAD 的 `s4_paletteidx697_final_gate.json` 仍是 **numeric+raw
  PASS 7/7**、pending **[P208]**、raw pending `[]`、`ready=false` / `PARTIAL_NOT_READY`；
  **canonical gate 7/7 unchanged**（与 `round696/s4_carresidue_gate.json` 的 numeric/raw/
  pending top-level 完全相同）。present 基准既不增加也不减少 gate 的 PASS 数（§6）。

## 1. 基准数字（canonical B + R697 split fix）

s4 split fix 后的值由 `build/recon/round697/s5_docs697_stats.py` 对 `s4_paletteidx697_final_4k.png`
与同一 oracle 只读重算（`build/recon/round697/s5_docs697_stats.json`）；口径与
`tools/memory_recon/stage4_present_compare.py` 相同，7/7 contract checks 为 true（复现
`round697/s4_paletteidx697_final_result.json` 的 MAE / PSNR / diff / max / band mean /
band diffpx，并复现 round696 s4fix 的 MAE）。**`diagnostic_only=true`、
`stage4_report_eligible=false` 的 report-only 定位不变。**

| 指标 | 值（R697 split fix 后） |
|---|---:|
| 尺寸 / 像素数 | 3840×2160 / 8,294,400 |
| RGB MAE（8-bit channel 均值） | **0.7211666505915638** |
| RGBA MAE | 0.5408749879436728 |
| per-channel MAE R / G / B / A | 0.739875699 / 0.739470366 / 0.684153887 / 0.0 |
| RGB MSE（8-bit） | 9.243663114068930 |
| PSNR RGB | **38.472362516643614 dB** |
| max \|ΔRGB\| | **106** |
| RGB 差异像素 / 占比 | **774,214 / 9.334177276234568 %** |
| RGBA 差异像素 / alpha-only diff | 774,214 / 0 |
| rgb_exact / rgba_exact | false / false |
| pixel-max-channel diff 百分位 p50/p90/p99/p99.9/max | 0 / 0 / 18 / 25 / 106 |
| 全帧 pixel-max-channel >0/>1/>3/>7/>15/>31/>63/>127 | 774,214 / 665,451 / 568,312 / 404,403 / 138,523 / 503 / 118 / 0 |
| 差异 bbox（inclusive x0,y0,x1,y1） | [0, 14, 3839, 2057] |
| 有差异的行 / 列 | 1,583 / 3,812 |
| 240 px tile 有差异 | 127 / 144 |

Band / HUD 复核（同一只读脚本；误差份额 = 该带 RGB 绝对差之和 / 全图 RGB 绝对差之和，
**按新全图绝对误差和 17,944,934 重算**；R696 的 64.090 % / 34.743 % / 0.441 % 是相对旧总和
17,993,307 的旧份额）：

| 带（y 范围，全宽 3840） | RGB MAE | 全局误差份额 | 带内差异像素占比 |
|---|---:|---:|---:|
| y0–240 | 0.000834 | 0.013 % | 0.215 % |
| **y240–480** | **4.170980** | **64.263 %** | 40.260 % |
| **y480–720**（云带） | **2.261073** | **34.837 %** | 37.892 % |
| y720–960 | 0.040488 | 0.624 % | 1.930 % |
| **y960–1200**（车区） | **0.011253** | **0.173 %** | 1.994 % |
| y1200–1440 | 0.004831 | 0.074 % | 1.416 % |
| y1440–1680 | 0.000338 | 0.005 % | 0.097 % |
| y1680–1920 | 0.000680 | 0.010 % | 0.200 % |
| y1920–2160 | 0.000023 | 0.000 % | 0.004 % |
| **HUD 框 y1680–2160 × x0–480** | **0.001509** | **0.0058 %** | 0.453 % |

- y240–480、y480–720、y960–1200 三带合计 **99.273 %**，其余各带合计 0.726 %。
- HUD 框内绝对误差和修前/修后都是 1,043（差异像素 1,043，框内 MAE 0.001509 不变）；只有
  share（分母变小）从 0.0053 %（修前）变成 0.0058 %（R696 起）。
- band y960–1200 的 R696 → R697：RGB MAE **0.028699 → 0.011253**、diff px
  **18,976 → 18,381**（带内 2.059 % → 1.994 %）、>8 **601 → 176**、>16 **455 → 102**、
  >64 **233 → 7**；带内 pixel-max 最大 103。绝对误差和 **79,347 → 31,111**（全图份额
  0.441 % → 0.173 %）。
- 修前 canonical（历史对照）：RGB MAE 0.7955486030735597、RGBA MAE 0.5966614523051698、
  PSNR 37.39112514436998 dB、diff 809,939 / 9.76488956404321 %、max 206、MSE 11.856809614519033、
  p50/p90/p99/p99.9/max = 0 / 0 / 19 / 29 / 206、bbox [0,14,3839,2057]、rows/cols 1,583/3,812、
  tiles 127/144；band y960–1200 RGB MAE 0.680493、diff 53,920、>16 21,503、>64 2,468、
  band share 9.504 %。R696 s4fix（历史）：0.723110652970679 / 38.41131274489469 dB / 774,848 px
  / 9.341820987654321 % / max 119 / RGBA 0.5423329897280093 / MSE 9.374521002121913。

## 2. 归因/修复：rival livery — two indexes split (nearest paint vs driver id)

Round 696 用 per-run paint HSV 修了“错漆色”，但 C12/mask 的 palette idx 仍由
`choose_palette_index(HSV)`（nearest-paint）反推。Round 697 反编译表明 retail 用的是**两个不同
的 index**，不能互替（4.50，imagebase 0x400000）：

- `sub_4EF920(a1=fce tables, a5=paint entry)`：`v15 = sub_4EF310(a1, a5)` 是 **nearest-paint
  palette idx**（paint HSV→RGB 后遍历 FCE palette 取 RGB 距离最近 entry）；
  `v17 = C10[v15]`、`v18 = C11[v15]`、`v19 = C12_template[v15]`，`v20=v16`(paint) /
  `v21=C10` / `v22=C11` / `v23=C12` 传入 `sub_4EEC50 → sub_4EE620`（alpha band
  0x40/0x80/0xC4 dispatch）。⇒ **C10/C11 与 paint entry alpha 由 nearest-paint idx 选**。
- `sub_508610(racer, fce)` → `sub_40A500(racer, ...)`：`idx = *(*(racer+0x218)+0x6C)`
  = **`RacerInfo+0x6C` driver id**；用它作 palette index 索引 `dword_5ABC98/5ABC9C[8*idx]`，
  把 16 个 C12 dword 写成表值，并把 TGA 中 BGRA==(100,150,190,255) 的像素换成对应 mask
  色。⇒ **C12 行 + livery mask 由 driver id 选**。
- **name→driver id 表由 `0x5ABC80` 的 16 行 names 得到**：`RacerInfo+0x6C` 是
  `ai_driver_profile_id`，也是 `0x5ABC80` driver 表（16 行 × 8 dword；+0x00 name ptr、
  +0x04 flag、+0x08 class、+0x18 C12 selector、+0x1C mask selector）的行号；
  `sub_4C3B10` / `sub_4C3A20` 写入这个 id，`sub_40A4C0` 用同一 id 从 `0x5ABC80+32*id`
  取 name。16 行名字（= `DRIVER_TABLE_NAMES`）：**Ace 0, Scream 1, Gotcha 2, Bully 3,
  Sleepy 4, Bogey 5, Wild 1 6, Shield 7, Smooth 8, Trigger 9, Blue 10, Moose 11, Blender 12,
  Fancy 13, Sterno 14, DedBeat 15**。因此名字与 C12/mask 来自同一表行，**不是 paint HSV 的
  函数**，也不是 per-rival 槽位。

**R697 roster 证据（name→id）**：

- `RacerInfo = 0x7C4D64 + 0x70*i`（+0x00 name、+0x10 car_catalog_id、+0x28
  car_paint_color RGBA、+0x6C ai_driver_profile_id）；`racer+0x218` 指向记录基址，
  R697 与 R683 快照均 8/8 通过（`0x7C4D64 + 0x70*i`）。
- R697 fresh tick451 快照（`build/recon/round697/snap_tick451.json`，`racerinfo` 完整 8 条；
  受控 launch，沿用老的 `tools/memory_recon/auto_race.py`）：roster 顺序
  `[River, Wild 1, Ace, Bully, Bogey, Gotcha, Scream, Sleepy]`，`+0x6C` =
  `[0, 6, 0, 3, 5, 2, 1, 4]`。
- 按名字归一：**River 0, Ace 0, Scream 1, Gotcha 2, Bully 3, Sleepy 4, Bogey 5, Wild 1 6**；
  R697 tick451 **8/8**、R683 tick451 **7/7**（快照在 Gotcha 的 +0x6C 被截断，R697 补齐）、
  pairfinal tick559 **8/8**。R505 tick451 roster `[River, Ace, Scream, Gotcha, Bully, Sleepy,
  Bogey, Wild 1]` 按此表反推 `[Ace 0, Scream 1, Gotcha 2, Bully 3, Sleepy 4, Bogey 5,
  Wild 1 6]`（R505 无 +0x6C 直读，属反推）。
- 三个 run 的 roster 顺序不同、6/8 个名字的 car_catalog_id 与多数 paint 也不同，但同名的
  `+0x6C` 不变 ⇒ idx 不是 car/slot 的函数。`+0x28 car_paint_color`（LE **R,G,B,A**，经
  `sub_4EDF60` 与活 `+0xA20/24/28` HSV 在两 run 各 8/8 相等）**不按 name 固定**：3 个完整
  run 只有 River、Wild 1 的 RGBA 全同，**颜色必须 per-run 取**（raw_ad4 +0xA20/A24/A28 或
  RacerInfo+0x28）；观测上 paint 是 (profile id, model) 的确定性结果（19 组 / 9 组重复）。

**修复落地（worktree commit `d59b8437` → 合入 `a1fab08d`）**：

- `crates/nfs4-engine/src/retail_car_tint.rs`：`DRIVER_TABLE_NAMES` /
  `driver_index_for_name()`；`tint_rival_texture_hsv(..., driver_index: Option<usize>)` 里
  `idx = choose_palette_index(...)` 仍用于 C10/C11/alpha，`driver_idx =
  driver_index.unwrap_or(idx)` 只用于 `LIVERY_C12_SELECT[driver_idx]` /
  `LIVERY_MASK_SELECT[driver_idx]`。
- `crates/nfs4-engine/src/lib.rs`：spawn 的 rival 纹理循环读
  `NFS4_CAPTURED_RIVAL_PALETTE_IDX`（7 个逗号分隔整数）；`crates/nfs4/src/main.rs`：
  overlay `hud_opponents` 按 grid_slot 取 name → `driver_index_for_name` → env（7 个全解析
  才设，否则不设，回退 R696 行为）。
- 名字来自 overlay `hud_opponents`（R505 v4 draw487 glyph UV decode，per grid_slot）；
  `None` / 无 overlay ⇒ 旧 R696 行为（默认路径与 `journal_runtime_slots_round320…` 像素不变）。
- 新单测 2 个：`driver_index_for_name_matches_racerinfo_0x6c_in_two_runs`、
  `driver_table_names_and_selectors_match_retail_exe`（读 `E:/NFS4/nfs4.exe`，缺失时 skip）；
  `cargo test -p nfs4-engine --lib` **274 passed**（`retail_car_tint::tests` 7 passed）。
- **反证实验**：把 C10/C11 也换成 driver id（整块替换）→ band mean 0.028699→0.499558、band
  >16 455→16,315、band diff 46,187（错方向）；只换 C12/mask（exp2）→ band mean 0.011253 /
  >16 102 / >64 7；name→id 路径（final）与 exp2 PNG **逐字节相同**（sha256 `363f4f1e…`）。
  这证明 C10/C11 必须保持 nearest-paint、C12/mask 必须用 driver id。
- **没有按参考图调参**：idx 来自 `nfs4.exe` .data 的 driver 表 + RacerInfo+0x6C；paint 来自
  raw_ad4；像素只是最后回归。

## 3. 来源 / 工件 / sha256

| 工件（相对 repo root，均在 gitignored 的 `build/` 或已 tracked 的 `docs/data/`） | 大小 | sha256 |
|---|---:|---|
| **R697 final engine PNG** `build/recon/round697/s4_paletteidx697_final_4k.png`（3840×2160 RGBA） | 3,670,932 B | `363f4f1e06ccc966266a1c764ef2eb18efa77014fee8ebad5b4abe9f00a2cd4b` |
| **R697 final result** `build/recon/round697/s4_paletteidx697_final_result.json` | 951 B | `c8e6741ccaa773f4a406794cb8c963000bf060d55a099b4a299a7075632b3f63` |
| **R697 full stats** `build/recon/round697/s5_docs697_stats.json`（只读统计） | 7,657 B | `f0d3b1e1714cc7f72fadfc64b90317e7ee06a89dd52fb45e68298e86e966c5b8` |
| R697 stats script `build/recon/round697/s5_docs697_stats.py` | 6,100 B | `93331d8024e5d4dde7463249c7a4fb4b548abc1b1b30fbcebf21242101507d66` |
| **R697 gate JSON** `build/recon/round697/s4_paletteidx697_final_gate.json` | 75,600 B | `204c814d93969f0bc5b56b2e820e12f9ffaa6c5247d5c15c5995fa1ecbdf579b` |
| R697 gate env `build/recon/round697/s4_paletteidx697_final_gate_env.json` | 6,010 B | `5c6a4705b425dc0e2e84ea1132ad337b7b9dae81bbabb88b7ccbdbe6dba6a49c` |
| R697 gate trace `build/recon/round697/s4_paletteidx697_final_gate_trace.bin`（1,041,600 B） | 1,041,600 B | `4fa3d779fb5529e7c4a1ab78362f77751bcd0dccdaa17ee83e5ac3f67650abb6` |
| R697 gate run log `build/recon/round697/s4_paletteidx697_final_gate_run.log` | 54,058 B | `626a2b3d7b77c1b6697395db66a6da9d9caa4be58cd056dfd33939a9fb879298` |
| R697 gate state `build/recon/round697/s4_paletteidx697_final_gate_state.json` | 185 B | `adef8ef91d98eb31f61abe032eca7cda1b5da1ddbdb90a87c229d33dcac2e553` |
| R697 4K trace `build/recon/round697/s4_paletteidx697_final_4k_trace.bin`（1,041,600 B） | 1,041,600 B | `80b046c4352c37135607894369c556675277af7bdd7b9129ac3cdf1fc0c7c697` |
| R697 4K run log `build/recon/round697/s4_paletteidx697_final_4k_run.log` | 54,499 B | `e20df8f1655295bdeda9ee8c5ad2747405efeee992b1f3ebd95d68db790ed8b2` |
| R697 4K state `build/recon/round697/s4_paletteidx697_final_4k_state.json` | 185 B | `adef8ef91d98eb31f61abe032eca7cda1b5da1ddbdb90a87c229d33dcac2e553` |
| R697 复核 runner `build/recon/round697/s4_paletteidx697_verify.py` | 6,382 B | `665a45bbb6c31b247cc6330e0efafecf6b07a60f825ae52133d22d2d06fd15be` |
| R697 palette-idx evidence `build/recon/round697/s4_paletteidx697_evidence.json` | 7,818 B | `2d98c164b577ea37999ba5b1df1cb0902a866e15d844430b5cc0a33d0cfca958` |
| R697 roster evidence `build/recon/round697/s4_roster697_evidence.json` | 20,735 B | `49e961099b2f168f949de96e4ff7dee375d79a30ee9372a6705707cc7697e50b` |
| oracle PNG `build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png`（3840×2160 RGBA） | 5,268,624 B | `5a48141e7cd33c00a641008b871e2ab6a562d541c9c5f2c089f4ad067fb34f91` |
| `docs/data/round678_tick451_canonical_overlay.json`（50,060 B，CRLF；LF blob `3e02b530…`） | 50,060 B | `da1d1b053045531d9af104c19ee2b99a7382f32a2c85aead7ec4da5699b24555` |
| R696 s4fix engine PNG（历史）`build/recon/round696/present_engine_4k_truedefault_canonical_s4fix.png` | 3,670,971 B | `a2ae0068676b249367fea42265dfeec0d9ce592fbc6bd0efa3afc96f110d7698` |
| R696 s4fix result（历史）`build/recon/round696/s4_carresidue_result.json` | 748 B | `72b130826e415d315508a0a1166a31551c63b16e630813bd55f477f62ebdb2d3` |
| R696 gate JSON（历史）`build/recon/round696/s4_carresidue_gate.json` | 75,591 B | `70b138a6683e293991eefdc3348a04ec59ea17edce99798e1d23a4dcccc33c12` |
| R696 full stats（历史）`build/recon/round696/canonB_s4fix_stats.json` | 7,608 B | `694e8f6155802fc949bc5c2afc39483584a55828358afb2975971767e90bbd2f` |
| 修前 canonical engine PNG（历史）`build/recon/round696/present_engine_4k_truedefault_canonical.png` | 3,667,806 B | `0dadb73e7d9983bd097dad90458b929b66fc738c422c17371a86c0328bc57eef` |
| 修前 compare JSON（历史）`build/recon/round696/canonB_compare.json` | 12,666 B | `0ff017bc6e8b46f9ffcb2830c52b00521f43ad84f742adb35f5804362cf50970` |
| 修前 band/HUD JSON（历史）`build/recon/round696/canonB_bands.json` | 5,706 B | `aa83cadf8951fa5d7140de0c145786462681f0e03b7e3e578200fd5979a65dca` |

- oracle 来源：`build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png`（tick451 retail
  present；由 R505 `same_run.rdc` / `verify.json` 的 same-run 证据确定）。
- **R697 final run 状态**：`s4_paletteidx697_final_4k_state.json` 是
  `sim_tick 451`（与 canonical state 相同；`s4_paletteidx697_final_gate_state.json` 同）。
  final 4K run 的 binary 是 worktree `build/tmp/wt_g697_palette/target/debug/nfs4.exe`
  （sha256 `04c4971f7824b22702c3f7bd3d5bd9fe5c2a2e97f568f71fa2403313efc0e908`，见
  `s4_paletteidx697_final_result.json`）；env 同 canonical `canonB_env.json` 的 overlay
  （tracked canonical）+ 仅 trace/state/screenshot 路径重定向；4K 记录
  `NFS4_CAPTURED_RIVAL_PALETTE_IDX`（name→driver id）与
  `DEBUG captured rival driver name=palette idx: ["Ace=0", "Scream=1", "Gotcha=2",
  "Bully=3", "Sleepy=4", "Bogey=5", "Wild 1=6"]`。
- gate run 用同一 binary 于 960×540（`s4_gammadef692_canon_env.json` 的 gate env，overlay =
  tracked canonical）重跑。

## 4. 复现命令

```bash
# cwd = D:/GitHub/nfs4
# 1) R697 split fix 后的 gate（960×540）+ 4K present 重跑（worktree binary；脚本不跑 cargo）
#    runner: build/recon/round697/s4_paletteidx697_verify.py
#    --tag final --only both
python build/recon/round697/s4_paletteidx697_verify.py --tag final --only both

# 2) 只读重算本页 §1 的 metrics + band/HUD 表（contract_checks 7/7；old=R696 s4fix）
python build/recon/round697/s5_docs697_stats.py
```

- 不使用任何 reference image 调参；R697 fix 未改 `configs/state_bridge_grid.yaml`、compare 工具、
  gate 阈值或 raw 判据；s5-docs 未改文档之外的任何文件（除本页 + 四份状态文档）。
- 旧的 R696 对比图（标题含 0.723110653 / 38.411313 dB / 9.341821%）与修前对比图只对应历史
  PNG，保留为历史；R697 没有重新生成对比图，本页只记录 `s5_docs697_stats.json` 的统计数字
  和图片 sha256。

## 5. 差异归因

R686 旧 v6d 基准（`build/recon/round686/s5_present686_REPORT.md`）：RGB MAE **1.024205769**、
PSNR **31.335919 dB**、diff **839,740 px / 10.124180 %**、max 255；HUD 框 MAE **8.229779** /
share **22.3202 %**。

1. **R686 v6d → canonical overlay（历史，已定位）**：canonical overlay 带 `hud_opponents` 8 行；
   engine 的 HUD 对手行顺序/颜色与 oracle 不一致；canonical engine 逐行与 oracle 一致。像素证据：
   HUD 框绝对误差和 **5,688,423 → 1,043**，差异像素 **29,316 → 1,043**，全局误差份额
   **22.3202 % → 0.0053 %**（旧分母）。两张 engine PNG 直接差分 **29,804 px**，全部位于
   x∈[18,197] 的左 HUD 列；y240–1200 的云/车/scene 带 0 px 变化。
2. **canonical 修前 → R696 s4 fix（历史，已定位并修复）**：车区 band y960–1200（修前 9.504 %
   share、53,920 diff px、>16 21,503）的主因是 **rival livery 256×256 漆面纹理用了 pairfinal
   的静态 per-slot 表**，而 R505 tick451 的 per-run racer 顺序/HSV 不同 → 错漆色。归因来自
   R505 overlay `raw_ad4` per-racer paint HSV 与反编译链；R696 fix 后 band mean 0.028699、
   diff 18,976、>16 455、>64 233。但 C12/mask 仍用 nearest-paint idx 反推（不是 retail 的
   `RacerInfo+0x6C`）→ 新出现 349 个 >16（BMW5 后窗 325 + FF50 24）。
3. **R696 s4fix → R697 split fix（本轮，已定位并修复）**：s4fix → final 只改了 **707 px**
   （bbox x1899..2464, y950..1158；band 内 668，maxd 119）。band 阈值计数：>0
   **18,976 → 18,381**、>8 **601 → 176**、>16 **455 → 102**、>64 **233 → 7**。根因与修复见
   §2：C12/mask 应从 `RacerInfo+0x6C`（driver id）选，而不是 `choose_palette_index`；
   **round696 新出现的 349 个 >16 全部修好**（BMW5 后窗 `x2400–2464,y997–1037` 325 → 0；
   FF50 `x1900–1950,y997–1037` 24 → 0）。整块替换 driver id 的反证见 §2（>16 16,315）。
   同 HEAD 数据级 gate 数字不变（**canonical gate 7/7 unchanged**，pending [P208]）。
4. **R697 后残余（未闭合，诚实边界）**：band y960–1200 仍有 **18,381 / 1.994 %** 差异像素
   （带内）、mean **0.011253**、>16 **102**、>64 **7**；全局 share **0.173 %**。final 的
   >16 集、>64 集分别是 pre-696 基线集与 s4fix 集的**严格子集**（`new_not_in_old=0`、
   `new_not_in_s4=0`；阈值 0 时也只有 28 px 不在 pre-696 内，均 ≤16）。剩余 >16 bbox
   `x1827..2150, y962..1064`，7 个 >64 在 `x1928..1937, y1049..1051`；用 round696
   `_s4_topmost.npz` 归属：>16 = **P327 78 / P447 24**，>64 = **P327 7**。属 round696 之前
   就有、当时未归因的旧残差；**不是 palette idx 造成**，本轮没有继续修（全帧其他区域 >16
   116,290 / >64 110，未逐一归因）。
5. **其余剩余带（未归因闭合）**：y240–480 **64.263 %**（最大带，未归因）、y480–720
   **34.837 %**（云带，lead 标注）、y960–1200 **0.173 %**（本轮已修掉主因，残余如上）、
   其余各带合计 0.726 %。这些是 report-only 的残差带；本轮只对车区做了基于内存数据/反编译的
   归因与修复，其余带不从像素反推/调参；present 图只作为最后的回归报告。
6. **non-claim**：canonical R697 split fix 后 0.721166651 只是“report-only 像素差变小了
   （车区 palette idx 主因已修）”；它不是数据级 gate 通过，不是参考图门槛通过（参考图仍为
   R686 的 53.018380 / 40.629711 / 41.529386，本轮未重跑），也不是“只剩云”或“0 差异”。

## 6. 与「数据级 gate 7/7 raw PASS」的关系

- **数据级 gate（HEAD `a1fab08d`，`build/recon/round697/s4_paletteidx697_final_gate.json`）**：
  `numeric_pass_pipelines` = **P207, P327, P328, P447, P448, P537, P538**（7 条）；
  `raw_bit_pass_pipelines` = **同一组 7 条**（即“numeric+raw PASS 7/7”）；`pending_pipelines`
  = **[P208]**；`raw_bit_pending_pipelines` = **[]**；`missing_in_scope_pipelines` = `[]`；
  `out_of_scope_pipelines` = `[P551]`；**`ready=false`，`status=stage4_v4_gate
  PARTIAL_NOT_READY`**。**canonical gate 7/7 unchanged**：与 R696
  `s4_carresidue_gate.json` 的 numeric/raw/pending top-level 完全一致（唯一不同是 per-process
  pipeline hash，不影响 PASS/计数）。gate 由内存派生的数值字段/管线原始位比较得出，
  **不读任何 PNG，没有 MAE/SSIM/PSNR 判据**。
- **先后关系**：present 对比工具在打开任何 PNG 之前先跑 `scripts/check_stage4_dense.sh --mode target`
  数据级检查；之后才产出 present 数字。present 报告用 `--diagnostic-only` 标成
  **`stage4_report_eligible=false`**，永远不会成为 stage-4 exit evidence。
- **不能读成**：
  - “7/7 raw PASS” = 7 条被评的 in-scope pipeline 的 numeric 与 raw-bit 均 PASS；不是 8 条，
    因为 **P208 仍是 UNTRACKED_NOT_COMPARED**（numeric pending `[P208]`），
    `ready=false` 不因 present 数字改善而变 true；
  - “present MAE 0.721166651 < 某阈值所以 PASS” —— **没有 MAE 门槛**；既没有定义通过线，
    也没有把像素指标拿来做参数/算法选择；
  - “legacy `scripts/check_stage4_dense.sh --mode target` 打印 PASS” ≠ 现代 `ready=true`；
    `ready=true` 要求所有 in-scope THRASH pipeline（含 P207、P208、P327、P328、P447、P448、
    P537、P538）都 present 且 numeric PASS 且 raw-bit PASS。当前 P208 未比较，所以仍是
    `PARTIAL_NOT_READY`。
- 因此本基准只是把 **tick451 present (B) 的 report-only 参考数字** 固定为 canonical overlay +
  R697 split fix 版本（0.721166651）；数据级验收口径不变，gate 阈值/配对/raw 判据未动。

## 7. 相关文档

- [STAGE4_FINAL.md](STAGE4_FINAL.md) §5（present 段；Round 697 split fix 后 canonical 说明）
- [STAGE4_STATUS.md](STAGE4_STATUS.md) §4（present / 参考图报告）
- [STAGE5_FINAL.md](STAGE5_FINAL.md) §1.5（同 HEAD present；Round 697 split fix 后更新）
- [PHASE_STATUS.md](PHASE_STATUS.md)（阶段 5 数字索引）
- R686 旧报告（历史）：`build/recon/round686/s5_present686_REPORT.md`
- Round 696 s4 归因/修复报告：`build/recon/round696/s4_carresidue_REPORT.md`
- Round 696 s5 文档报告：`build/recon/round696/s5_docs696_REPORT.md`
- Round 697 palette-idx 归因/修复报告：`build/recon/round697/s4_paletteidx697_REPORT.md`
- Round 697 roster（name→driver id）证据报告：`build/recon/round697/s4_roster697_REPORT.md`
- Round 697 s5 文档报告：`build/recon/round697/s5_docs697_REPORT.md`
