# tick451 present (B) canonical-overlay 基准（Round 698，s4 slot-216 plate-atlas roster fix 后）

**定位（先读）**：本页记录的是 **present (B)**——`truedefault tick451 4K engine 截图` 对
`tick451 retail present PNG (same_run_4k.png)` 的**报告级像素基准**（report-only）。
它**不是**阶段 4/5 gate 通过，**不参与**任何 gate 判定，**不设 MAE/PSNR 门槛**，也没有用
oracle 图反推或调节任何参数、shader、默认值。数据级验收仍以
[STAGE4_FINAL.md](STAGE4_FINAL.md) / [STAGE4_STATUS.md](STAGE4_STATUS.md) 的 tick451 内存
数值 gate 为准；两者是**先后报告关系**，不是互相替代关系（见 §6）。

Round 698，**HEAD `a6999e01`**（s4 slot-216 plate-atlas roster fix：worktree commit `51101dca`
→ 合入 `a6999e01`；base `60ea865c`）。本页的**当前基准**是 **R698 fix 后**的
canonical-overlay 4K PNG（`build/recon/round698/s4_residue698_final_4k.png`）；Round 697 的
split-fix 基准（`build/recon/round697/s4_paletteidx697_final_4k.png`，RGB MAE 0.721166651）、
Round 696 的 s4-fix 基准（0.723110653）与修前 canonical 基准（0.795548603）作为历史对照保留在本页。
s4-residue698 做了 engine 修复 + gate/4K 重跑（报告
`build/recon/round698/s4_residue698_REPORT.md`）；s5-docs 只更新文档（本页 + 四份状态
文档），**未改 engine/config/gate 阈值，未跑 cargo，未按参考图调参**。

## 0. TL;DR

| 项 | canonical overlay + R698 slot-216 roster fix（**当前基准**，HEAD `a6999e01`） | R697 split fix（历史，`a1fab08d`） | R696 s4 fix（历史，`920309bb`） |
|---|---:|---:|---:|
| RGB MAE（8-bit） | **0.720844184** | 0.721166651 | 0.723110653 |
| PSNR RGB | **38.476477 dB** | 38.472363 dB | 38.411313 dB |
| max \|ΔRGB\| | **106** | 106 | 119 |
| 差异像素 / 占比 | **773,983 / 9.331392 %** | 774,214 / 9.334177 % | 774,848 / 9.341821 % |
| RGBA MAE | **0.540633138** | 0.540874988 | 0.542332990 |
| y960–1200 band RGB MAE / 全局误差份额 | **0.008353 / 0.129 %** | 0.011253 / 0.173 % | 0.028699 / 0.441 % |
| HUD 框 MAE / err share | **0.001509 / 0.0058 %** | 0.001509 / 0.0058 % | 0.001509 / 0.0058 % |

- **根因（可修，已修）：slot-216 车牌 atlas 的 cell 是 pairfinal roster 顺序**。修前 102 个
  >16 中有 **73 px（含全部 7 个 >64）** 是 **P327 的 4 个后牌照 quad**（draw **218 / 215 / 209 /
  206**，tex 281 = `runtime:216` **128×128 plate-name atlas**；218 是黄色 LDIA 后牌，uv 取 cell 2）。
  engine 内嵌的 slot-216 atlas 是 **pairfinal journal GPU shadow**，8 个 cell（2 列×4 行，64×32）
  按 pairfinal roster 顺序 **`[River, Ace, Bogey, Scream, Bully, Gotcha, Sleepy, Wild 1]`** 排列；
  R505 tick451 same-run 的 roster 顺序是 **`[River, Ace, Scream, Gotcha, Bully, Sleepy, Bogey,
  Wild 1]`** → 于是 cell 2 画的是 **BOGEY** 而 oracle 是 **SCREAM**（cell 3 同理 SCREAM ↔ GOTCHA）。
  这是 **texture 内容（atlas cell 排列）错**，不是滤波/几何/AA：vertices 的 z/rhw/u/v/color 与
  oracle 逐 bit 相同，x/y 差 ≤7.6e-6 px（f32 NDC→px 舍入）。oracle 侧：draw 457 → image
  **7259**（128×128，mips 8，sampler 159 CLAMP）的 cell 1..7 正好是本轮 roster。
- **修复（`51101dca` → `a6999e01`，3 files +105/−1）**：`crates/nfs4/src/main.rs` 从 captured
  overlay 的 `hud_opponents`（按 `grid_slot` 的名字，racer 数组顺序）设
  `NFS4_CAPTURED_RIVAL_ROSTER_NAMES`（7 个全非空才设；缺项不设 → 旧 atlas）；
  `crates/nfs4-engine/src/lib.rs` 在 `runtime:216` alloc 时按该 roster 调
  `retail_runtime_layers::runtime_plate_atlas_for_roster()`，用
  `RUNTIME216_PAIRFINAL_CELL_NAMES` 把 8 个 cell 重排（cell0 固定 River，cell 1..7 = roster）；
  名字未知 / 长度不对 → `None` 保持旧 static atlas。**没有新增数据**：只重排已有 8 个 cell；
  oracle image 7259 只作证据、没有进入工程。slot 206 不受影响；env 缺席时与 R697 逐字节相同。
- **修后数字**（§1）：RGB MAE **0.721166651 → 0.720844184**（−0.000322467）、PSNR
  **38.472363 → 38.476477 dB**（+0.004114）、diff **774,214 → 773,983 px**（9.334177 % →
  9.331392 %）、max **106 → 106**；RGBA MAE 0.540874988 → **0.540633138**；band y960–1200
  RGB MAE **0.011253 → 0.008353**、share **0.173 % → 0.129 %**、band diff px
  **18,381 → 18,154**、>16 **102 → 29**、>64 **7 → 0**；band abs sum 31,111 → 23,093。
  全帧绝对误差和 17,944,934 → **17,936,910**。R697→R698 只有 **310 px** 变化
  （bbox x1911..2123, y959..1053；band 内 306 个，maxd 103）。
- **残余 29 >16 / 0 >64（未归因，UNKNOWN）**：**P447 24**（road markings：draw 196 **18** /
  draw 197 **5** / draw 195 **1**；16²/64² 单 mip 标线 quad 的 1-px 边）+ **P327 draw 126 5**
  （路边灯/栅栏 64×64 tex 72 的边）。它们的 topmost 顶点与 oracle bit-exact
  （196 tri147 ↔ O255 tri0；126 ↔ O399 顶点集 bit-exact，仅顺序不同），sampler/mip/MSAA 相同
  ⇒ 不是顶点/UV/颜色错；疑为 1-px 边缘的 texture/filter/alpha-blend 舍入，**本轮未再定位 ⇒
  UNKNOWN**（§5）。**车牌 quad 已清零**：修后 4 个车牌 quad 216 px 内只剩 **49 diff px、max
  1 level**（pairfinal vs same_run 的 font raster **1-LSB** 舍入差），>16 为 0。
- **其余剩余带**（份额按新全图绝对误差和 **17,936,910** 重算）：y240–480 **64.292 %**
  （仍是最大带，未归因）、y480–720 **34.852 %**（云带，lead 标注）、y960–1200 **0.129 %**、
  其余各带合计 **0.727 %**。这些剩余带**没有全部归因闭合**，不能宣称“已全部解释/通过”。
  归因时保留 [STAGE4_STATUS.md](STAGE4_STATUS.md) §4 的 report-only 口径，不从像素反推参数。
- **数据级 gate 未变**：同 HEAD 的 `s4_residue698_final_gate.json` 仍是 **numeric+raw
  PASS 7/7**、pending **[P208]**、raw pending `[]`、`ready=false` / `PARTIAL_NOT_READY`；
  **canonical gate 7/7 unchanged**（与 R697 `s4_paletteidx697_final_gate.json` 的
  numeric/raw/pending top-level 完全相同，逐 pipeline 统计只有 per-process pipeline hash 变）。
  present 基准既不增加也不减少 gate 的 PASS 数（§6）。

## 1. 基准数字（canonical B + R698 slot-216 roster fix）

R698 fix 后的值由 `build/recon/round698/s5_docs698_stats.py` 对 `s4_residue698_final_4k.png`
与同一 oracle 只读重算（`build/recon/round698/s5_docs698_stats.json`）；口径与
`tools/memory_recon/stage4_present_compare.py` 相同，**7/7 contract checks 为 true**（复现
`round698/s4_residue698_final_result.json` 的 MAE / PSNR / diff / max / band mean / band diffpx，
并复现 R697 final 的 MAE）。**`diagnostic_only=true`、`stage4_report_eligible=false` 的
report-only 定位不变。**

| 指标 | 值（R698 fix 后） |
|---|---:|
| 尺寸 / 像素数 | 3840×2160 / 8,294,400 |
| RGB MAE（8-bit channel 均值） | **0.7208441840277777** |
| RGBA MAE | 0.5406331380208333 |
| per-channel MAE R / G / B / A | 0.739631679 / 0.739198616 / 0.683702257 / 0.0 |
| RGB MSE（8-bit） | 9.234910863554527 |
| PSNR RGB | **38.476476529328224 dB** |
| max \|ΔRGB\| | **106** |
| RGB 差异像素 / 占比 | **773,983 / 9.331392264660494 %** |
| RGBA 差异像素 / alpha-only diff | 773,983 / 0 |
| rgb_exact / rgba_exact | false / false |
| pixel-max-channel diff 百分位 p50/p90/p99/p99.9/max | 0 / 0 / 18 / 25 / 106 |
| 全帧 pixel-max-channel >0/>1/>3/>7/>15/>31/>63/>127 | 773,983 / 665,230 / 568,145 / 404,277 / 138,444 / 466 / 111 / 0 |
| 差异 bbox（inclusive x0,y0,x1,y1） | [0, 14, 3839, 2057] |
| 有差异的行 / 列 | 1,583 / 3,812 |
| 240 px tile 有差异 | 127 / 144 |

Band / HUD 复核（同一只读脚本；误差份额 = 该带 RGB 绝对差之和 / 全图 RGB 绝对差之和，
**按新全图绝对误差和 17,936,910 重算**；R697 的 64.263 % / 34.837 % / 0.173 % 是相对旧总和
17,944,934 的旧份额）：

| 带（y 范围，全宽 3840） | RGB MAE | 全局误差份额 | 带内差异像素占比 |
|---|---:|---:|---:|
| y0–240 | 0.000834 | 0.013 % | 0.215 % |
| **y240–480** | **4.170980** | **64.292 %** | 40.260 % |
| **y480–720**（云带） | **2.261073** | **34.852 %** | 37.892 % |
| y720–960 | 0.040486 | 0.624 % | 1.929 % |
| **y960–1200**（车区） | **0.008353** | **0.129 %** | 1.970 % |
| y1200–1440 | 0.004831 | 0.074 % | 1.416 % |
| y1440–1680 | 0.000338 | 0.005 % | 0.097 % |
| y1680–1920 | 0.000680 | 0.010 % | 0.200 % |
| y1920–2160 | 0.000023 | 0.000 % | 0.004 % |
| **HUD 框 y1680–2160 × x0–480** | **0.001509** | **0.0058 %** | 0.453 % |

- y240–480、y480–720、y960–1200 三带合计 **99.273 %**，其余各带合计 0.727 %。
- HUD 框内绝对误差和修前/修后都是 1,043（差异像素 1,043，框内 MAE 0.001509 不变）；只有
  share 随全图分母略变（0.0058 %）。
- band y960–1200 的 R697 → R698：RGB MAE **0.011253 → 0.008353**（−0.002900）、diff px
  **18,381 → 18,154**（带内 1.994 % → 1.970 %）、>8 **176 → 53**、>16 **102 → 29**、
  >64 **7 → 0**；带内 pixel-max 最大 103 → 58。绝对误差和 **31,111 → 23,093**（全图份额
  0.173 % → 0.129 %）。R697→R698 的 PNG 直接差分：**310 px**（bbox x1911..2123 y959..1053，
  band 内 306，maxd 103）。
- 历史对照（不重述全部历史表，只列本页比较过的）：
  - **R697 split fix**（HEAD `a1fab08d`）：0.7211666505915638 / RGBA 0.5408749879436728 /
    PSNR 38.472362516643614 dB / diff 774,214 / 9.334177276234568 % / max 106 /
    MSE 9.243663114068930；band mean 0.011253、abs sum 31,111、diff 18,381、>16 102、>64 7。
  - **R696 s4fix**（HEAD `920309bb`）：0.723110652970679 / RGBA 0.5423329897280093 /
    PSNR 38.41131274489469 dB / diff 774,848 / 9.341820987654321 % / max 119 /
    MSE 9.374521002121913；band mean 0.028699、diff 18,976、>16 455、>64 233。
  - **修前 canonical**（历史）：RGB MAE 0.7955486030735597、RGBA MAE 0.5966614523051698、
    PSNR 37.39112514436998 dB、diff 809,939 / 9.76488956404321 %、max 206、MSE 11.856809614519033、
    p50/p90/p99/p99.9/max = 0 / 0 / 19 / 29 / 206、bbox [0,14,3839,2057]、rows/cols 1,583/3,812、
    tiles 127/144；band y960–1200 RGB MAE 0.680493、diff 53,920、>16 21,503、>64 2,468、
    band share 9.504 %。

## 2. 归因/修复：slot-216 plate-name atlas 的 cell 顺序（pairfinal → captured roster）

Round 697 split fix 后残余的 102 个 >16 中，**73 px（含全部 7 个 >64）** 来自 **P327 的 4 个后牌照
quad**（draw **218 / 215 / 209 / 206**，tex 281）。它们都采样 **`runtime:216`**——engine
内嵌的 128×128 RGBA plate-name atlas（2 列×4 行，8 个 64×32 的 cell；cell0 = 玩家 River），
uv 形如 `(0,.25)..(.5,.5)` = cell 2。这个 atlas 是 **pairfinal journal 的 GPU shadow 快照**
（round311/326；`crates/nfs4-engine/src/retail_runtime_slots_data.rs::SLOT216_PNG`），cell 按
**pairfinal 的 roster 顺序**排列；而 tick451 same-run 的 RacerInfo slot 顺序不同，atlas 仍画
pairfinal 的名字 → 画错车手的牌照文字。

**证据（内存/journal 数据为主，不是看图猜）**：

- **oracle 侧**：R505 `same_run.rdc` v6d meta **draw 457 → image 7259**，`R8G8B8A8_UNORM`
  128×128，**mips=8**，sampler **159（CLAMP）**，flags 36，6 vertices；RenderDoc 只读提取的
  mip0..7/raw（`build/recon/round698/oracle_tex7259_mip*`，raw sha256 `710074bd…`）是 2×4 atlas，
  8 个名字 **`[River, Ace, Scream, Gotcha, Bully, Sleepy, Bogey, Wild 1]`**（cell0..7）。
- **engine 内嵌** `build/recon/extracted/pairfinal/textures/slot_0216_128x128.png`
  （= `SLOT216_PNG`）同样 8 个名字但顺序是 pairfinal roster
  **`[River, Ace, Bogey, Scream, Bully, Gotcha, Sleepy, Wild 1]`** → 名义上 cell 2：engine
  `BOGEY`，oracle `SCREAM`（cell 3：engine `SCREAM`，oracle `GOTCHA` …）。atlas 本身 17 个
  灰度值、alpha 恒 255，颜色乘 vertex color `0xff414683`；所以差异是**字**，不是颜色/UV。
- **顶点/采样一致**：engine draw 218 ↔ oracle draw 457 的 **6/6 顶点** z/rhw/u/v/color 逐 bit
  相同，x/y 最大差 8.5e-7 px（f32 NDC→px 舍入）；同样的还有 215↔452、209↔442、206↔437、
  126↔399（x/y ≤7.6e-6 px、其余 bit 同，仅顺序不同）、196 tri147↔oracle 255 tri0。
  两侧都 MSAA 8x、同 GPU、sampler 参数相同（`vkCreateSampler`：LINEAR/LINEAR/mipmap LINEAR，
  aniso 16，maxLod 16，只有 address REPEAT/CLAMP 两种；残差 draws 的 oracle sampler 全是 159
  CLAMP），mip 级数相同（128² → 8 级）。
- **roster 来源**：`docs/data/round678_tick451_canonical_overlay.json` 的 `hud_opponents`
  （tick451 v4 glyph 解码，按 `grid_slot`）+ `tick451_racers[1..7]` 的 `raw_ad4+0x1E8`
  `grid_slot`（按 racer 数组顺序）→ 7 个名字
  **`["Ace", "Scream", "Gotcha", "Bully", "Sleepy", "Bogey", "Wild 1"]`**（R697 的日志同）。
  它们与 oracle atlas cell 1..7 完全一致 ⇒ atlas cell 按 **RacerInfo/roster slot 顺序**生成；
  内嵌 pairfinal 快照只是那一场的 roster 排列。7 个车牌 quad 各占 2×4 atlas 的一个 cell
  （Round 321/326 已定 cell 公式与 UV）。
- **重排后的 atlas 对比**：把内嵌 atlas 按 tick451 roster 重排后对 oracle image 7259 mip0：
  **max |diff| = 1 level**（4268/16384 px，mean abs 0.1305）；重排前 max 251、diff 6308 px。
  两个 journal 快照的 font raster 有 1-LSB 舍入差；重排后每格内容逐像素 = pairfinal 对应名字
  的 cell（byte-identical）。这是本轮唯一用的数据变换；没有把 oracle 纹理加入工程。

**实现落地（worktree commit `51101dca` → 合入 `a6999e01`；3 files +105/−1）**：

- `crates/nfs4-engine/src/retail_runtime_layers.rs`
  - `RUNTIME216_PAIRFINAL_CELL_NAMES: [&str; 8]`：pairfinal atlas 的 cell 名字表
    `["River","Ace","Bogey","Scream","Bully","Gotcha","Sleepy","Wild 1"]`。
  - `runtime_plate_atlas_for_roster(rgba: &[u8], roster: &[&str]) -> Option<Vec<u8>>`：要求
    128×128×4 与 7 个名字；按名字（ASCII case-insensitive、trim）把 pairfinal 的 8 个
    64×32 cell 搬到 cell0=River + roster1..7；名字不在表 / 长度不对 → `None`（保持旧 atlas）。
  - 新单测 `runtime_plate_atlas_reorders_cells_by_captured_roster`：pairfinal roster = 恒等；
    tick451 roster = 每个 dest cell 等值于对应名字的 src cell；未知名字 None。
- `crates/nfs4-engine/src/lib.rs`（`spawn_car` 的 `runtime:216` alloc 处，L12113 附近的
  `for slot in [206u32, 216]`）：仅当 `NFS4_CAPTURED_RIVAL_ROSTER_NAMES` 是 7 个名字时调用
  上面的重排；slot 206 不受影响；env 缺席 → 与 R697 逐字节相同。
- `crates/nfs4/src/main.rs`（captured overlay 解析，紧跟 R697 的
  `NFS4_CAPTURED_RIVAL_PALETTE_IDX`）：`grid_slots`（racers[1..] 的 `raw_ad4+0x1E8`，
  racer 数组顺序）→ `hud_opponents` 的 `grid_slot → name`；7 个全非空时 set
  `NFS4_CAPTURED_RIVAL_ROSTER_NAMES = "Ace,Scream,Gotcha,Bully,Sleepy,Bogey,Wild 1"`；
  缺项 → 不 set（回退 pairfinal atlas）。
- 默认路径/无 overlay 不变；旧单测不变。`retail_runtime_layers::tests` **20 passed**
  （新增 1）；`cargo test -p nfs4-engine --lib` **275 passed**（报告
  `build/recon/round698/lead_engine_test.log`）。
- **没有用参考图调参**：roster 来自 captured overlay（内存/journal 数据）；atlas 内容来自已
  内嵌的 pairfinal journal 快照；像素指标只是最后回归。

## 3. 来源 / 工件 / sha256

| 工件（相对 repo root，均在 gitignored 的 `build/` 或已 tracked 的 `docs/data/`） | 大小 | sha256 |
|---|---:|---|
| **R698 final engine PNG** `build/recon/round698/s4_residue698_final_4k.png`（3840×2160 RGBA） | 3,671,030 B | `8d34c7e85a451e72ef3d6aa9e75534e0a26b9a99b045d1c80d68b447ce52faad` |
| **R698 final result** `build/recon/round698/s4_residue698_final_result.json` | 947 B | `d77409250c29efbffe503b6d4acb42e0c758fddf54fcca12d1be78ad884fb7bc` |
| **R698 full stats** `build/recon/round698/s5_docs698_stats.json`（只读统计） | 7,635 B | `aa7def61f4975a1ee69d94133b469bc1145fdde403f2f91b5cfb956f3a6a9e34` |
| R698 stats script `build/recon/round698/s5_docs698_stats.py` | 6,089 B | `06945ac6069c5059d5a957e36cbdd568aea2da3648319bb5f322e1ab8c354554` |
| **R698 gate JSON** `build/recon/round698/s4_residue698_final_gate.json` | 75,596 B | `ea26fba77529683589e3323dda227e6bcaf4574d762c4624513131d79f71fcb0` |
| R698 gate env `build/recon/round698/s4_residue698_final_gate_env.json` | 6,007 B | `b04565593e3d67d146579b8f8db18e07a7f68f3628d91600795cf9ccfeb339d6` |
| R698 gate trace `build/recon/round698/s4_residue698_final_gate_trace.bin`（1,041,600 B） | 1,041,600 B | `1bff4f278277e3748bcd50a2892311ef926c88696b35928402bf4521a7765de6` |
| R698 gate run log `build/recon/round698/s4_residue698_final_gate_run.log` | 54,375 B | `bd0a3bae5d7e09fce9340c636deedc9fb84a80728bb309201c296ab1861a2caa` |
| R698 gate state `build/recon/round698/s4_residue698_final_gate_state.json` | 185 B | `adef8ef91d98eb31f61abe032eca7cda1b5da1ddbdb90a87c229d33dcac2e553` |
| R698 4K trace `build/recon/round698/s4_residue698_final_4k_trace.bin`（1,041,600 B） | 1,041,600 B | `7c786c957ec8b059a68ad1c022614b8d79a4f005f9deeb27db87cedae5a5dcd4` |
| R698 4K run log `build/recon/round698/s4_residue698_final_4k_run.log` | 54,810 B | `b94d6a2f9d4c2a3842c00c4556425e91eec6578999c2f10ec75a47fc9b696395` |
| R698 4K state `build/recon/round698/s4_residue698_final_4k_state.json` | 185 B | `adef8ef91d98eb31f61abe032eca7cda1b5da1ddbdb90a87c229d33dcac2e553` |
| R698 复核 runner `build/recon/round698/s4_residue698_verify.py` | 6,337 B | `102815eab8aa4e5264038af9c56763c29c9c3fcdf54fe46920b056fa4231a830` |
| R698 residue evidence `build/recon/round698/residue698_evidence.json` | 7,902 B | `682613e9dbd1ee787b1381650b59fce8f10ac23fb89afc3269c831face5acdf1` |
| oracle PNG `build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png`（3840×2160 RGBA） | 5,268,624 B | `5a48141e7cd33c00a641008b871e2ab6a562d541c9c5f2c089f4ad067fb34f91` |
| `docs/data/round678_tick451_canonical_overlay.json`（50,060 B，CRLF；LF blob `3e02b530…`） | 50,060 B | `da1d1b053045531d9af104c19ee2b99a7382f32a2c85aead7ec4da5699b24555` |
| R697 split-fix engine PNG（历史）`build/recon/round697/s4_paletteidx697_final_4k.png` | 3,670,932 B | `363f4f1e06ccc966266a1c764ef2eb18efa77014fee8ebad5b4abe9f00a2cd4b` |
| R697 split-fix result（历史）`build/recon/round697/s4_paletteidx697_final_result.json` | 951 B | `c8e6741ccaa773f4a406794cb8c963000bf060d55a099b4a299a7075632b3f63` |
| R697 gate JSON（历史）`build/recon/round697/s4_paletteidx697_final_gate.json` | 75,600 B | `204c814d93969f0bc5b56b2e820e12f9ffaa6c5247d5c15c5995fa1ecbdf579b` |
| R696 s4fix engine PNG（历史）`build/recon/round696/present_engine_4k_truedefault_canonical_s4fix.png` | 3,670,971 B | `a2ae0068676b249367fea42265dfeec0d9ce592fbc6bd0efa3afc96f110d7698` |
| 修前 canonical engine PNG（历史）`build/recon/round696/present_engine_4k_truedefault_canonical.png` | 3,667,806 B | `0dadb73e7d9983bd097dad90458b929b66fc738c422c17371a86c0328bc57eef` |

- oracle 来源：`build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png`（tick451 retail
  present；由 R505 `same_run.rdc` / `verify.json` 的 same-run 证据确定）。
- **R698 final run 状态**：`s4_residue698_final_4k_state.json` 是 `sim_tick 451`
  （lap 1/2、position 8、countdown 0.953125 s；`s4_residue698_final_gate_state.json` 同）。
  final 4K run 的 binary 是 worktree `build/tmp/wt_g698_residue/target/debug/nfs4.exe`
  （sha256 `67e2caafdee3c27e8e53bb09c6522814ed7860d234a4ad57d1d1d0eb7265786a`，见
  `s4_residue698_final_result.json`）；env 同 canonical `canonB_env.json` 的 overlay
  （tracked canonical）+ 仅 trace/state/screenshot 路径重定向；4K 记录
  `NFS4_CAPTURED_RIVAL_ROSTER_NAMES`，日志有
  `DEBUG captured rival roster names (plate atlas cells 1..7): ["Ace","Scream","Gotcha",
  "Bully","Sleepy","Bogey","Wild 1"]` 与
  `DEBUG runtime:216 plate atlas cells reordered to roster [...]`。
- gate run 用同一 binary 于 960×540（`s4_gammadef692_canon_env.json` 的 gate env，overlay =
  tracked canonical）重跑；`s4_residue698_final_gate.json` 与 R697 gate 的 JSON 差异只有
  `inputs` 与 `pipelines`（后者只 per-process pipeline hash）。

## 4. 复现命令

```bash
# cwd = D:/GitHub/nfs4
# 1) R698 fix 后的 gate（960×540）+ 4K present 重跑（worktree binary；脚本不跑 cargo）
#    runner: build/recon/round698/s4_residue698_verify.py
#    --tag final --only both
python build/recon/round698/s4_residue698_verify.py --tag final --only both

# 2) 只读重算本页 §1 的 metrics + band/HUD 表（contract_checks 7/7；old=R697 split fix）
python build/recon/round698/s5_docs698_stats.py
```

- 不使用任何 reference image 调参；R698 fix 未改 `configs/state_bridge_grid.yaml`、compare 工具、
  gate 阈值或 raw 判据；s5-docs 未改文档之外的任何文件（除本页 + 四份状态文档）。
- 旧的 R697/R696 对比图与标题数字只对应历史 PNG，保留为历史；R698 没有重新生成对比图，
  本页只记录 `s5_docs698_stats.json` 的统计数字和图片 sha256。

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
3. **R696 s4fix → R697 split fix（历史，已定位并修复）**：s4fix → final 只改了 **707 px**
   （bbox x1899..2464, y950..1158；band 内 668，maxd 119）。band 阈值计数：>0
   **18,976 → 18,381**、>8 **601 → 176**、>16 **455 → 102**、>64 **233 → 7**。根因与修复见
   前页记录：C12/mask 应从 `RacerInfo+0x6C`（driver id）选，而不是 `choose_palette_index`；
   **R696 新出现的 349 个 >16 全部修好**。同 HEAD 数据级 gate 数字不变（**canonical gate
   7/7 unchanged**，pending [P208]）。
4. **R697 split fix → R698 slot-216 roster fix（本轮，已定位并修复）**：R697 → R698 只改了
   **310 px**（bbox x1911..2123, y959..1053；band 内 306，maxd 103）。band 阈值计数：>0
   **18,381 → 18,154**、>8 **176 → 53**、>16 **102 → 29**、>64 **7 → 0**。根因与修复见
   §2：P327 的 4 个后牌照 quad（draw 218/215/209/206）采样 `runtime:216` 128×128 atlas，其
   cell 顺序来自 pairfinal roster（`[River,Ace,Bogey,Scream,Bully,Gotcha,Sleepy,Wild 1]`），
   而 tick451 roster 是 `[River,Ace,Scream,Gotcha,Bully,Sleepy,Bogey,Wild 1]` → 字画成别的
   车手。fix 用 captured overlay 的 `hud_opponents` 名字重排 atlas cell（cell0=River 固定，
   cell1..7 = roster）。修前这 4 个车牌 quad 共 **73** 个 >16（= 7 个 >64 的全部）；修后
   4 个 quad 内 216 px 只剩 **49 diff px、max 1 level、mean 0.2207、>16 0**（pairfinal vs
   same_run 的 font raster 1-LSB 舍入差）。同 HEAD 数据级 gate 数字不变。
5. **R698 后残余（未闭合，诚实边界）**：band y960–1200 仍有 **18,154 / 1.970 %** 差异像素
   （带内）、mean **0.008353**、>16 **29**、>64 **0**；全局 share **0.129 %**，band abs sum
   23,093，带内 pixel-max 最大 58。剩余 29 的 topmost 归属（`residue698_topmost.npz` +
   `residue698_evidence.json`）：
   - **P447 24**（road markings，16²/64² 单 mip）：draw 196 **18**（(1990..1993,1003) 4 +
     (2059..2067,1063/1064) 14）、draw 197 **5**（(1827..1831,1064)）、draw 195 **1**（(1890,1003)）；
   - **P327 draw 126 5**（(2134..2136,962/963) + (2150,963)；路边灯/栅栏，64×64 tex 72 的 1-px 边）。
   - 几何：E196 tri147 vs O255 tri0 **x/y/z/rhw/uv/color bit-exact**；E126 vs O399 顶点集
     bit-exact（仅顺序不同）；E197/E195 同属 P447。sampler（159 CLAMP）、mip 级数（16²/64²
     单 mip，oracle meta 同）、MSAA 8x 双方相同；topmost 仍同一 tri。
   - ⇒ **不是顶点/UV/颜色错**，也不是顶覆盖错；只剩 texture 内容 / alpha-blend 舍入 / texture
     过滤在 1-px 边上的亚像素差，本轮**未**定位到可证明的公式/字段 ⇒ **UNKNOWN**（未再修）。
   - 车牌 4 quad 的 49 px 全是 **1 level**（font raster 1-LSB），>16 为 0；除非有更权威的同
     run snapshot，否则不追（不能拿 oracle 纹理当资产）。
6. **其余剩余带（未归因闭合）**：y240–480 **64.292 %**（最大带，未归因）、y480–720
   **34.852 %**（云带，lead 标注）、y960–1200 **0.129 %**（本轮已修掉主因，残余如上）、
   其余各带合计 **0.727 %**。这些是 report-only 的残差带；本轮只对车区做了基于内存数据/反编译的
   归因与修复，其余带不从像素反推/调参；present 图只作为最后的回归报告。
7. **non-claim**：canonical R698 roster fix 后 0.720844184 只是“report-only 像素差变小了
   （车区 plate atlas 主因已修）”；它不是数据级 gate 通过，不是参考图门槛通过（参考图仍为
   R686 的 53.018380 / 40.629711 / 41.529386，本轮未重跑），也不是“只剩云”或“0 差异”。

## 6. 与「数据级 gate 7/7 raw PASS」的关系

- **数据级 gate（HEAD `a6999e01`，`build/recon/round698/s4_residue698_final_gate.json`）**：
  `numeric_pass_pipelines` = **P207, P327, P328, P447, P448, P537, P538**（7 条）；
  `raw_bit_pass_pipelines` = **同一组 7 条**（即“numeric+raw PASS 7/7”）；`pending_pipelines`
  = **[P208]**；`raw_bit_pending_pipelines` = **[]**；`missing_in_scope_pipelines` = `[]`；
  `out_of_scope_pipelines` = `[P551]`；**`ready=false`，`status=stage4_v4_gate
  PARTIAL_NOT_READY`**。**canonical gate 7/7 unchanged**：与 R697
  `s4_paletteidx697_final_gate.json` 的 numeric/raw/pending top-level 完全一致（逐 pipeline
  统计只有 per-process pipeline hash 不同）。gate 由内存派生的数值字段/管线原始位比较得出，
  **不读任何 PNG，没有 MAE/SSIM/PSNR 判据**。
- **先后关系**：present 对比工具在打开任何 PNG 之前先跑 `scripts/check_stage4_dense.sh --mode target`
  数据级检查；之后才产出 present 数字。present 报告用 `--diagnostic-only` 标成
  **`stage4_report_eligible=false`**，永远不会成为 stage-4 exit evidence。
- **不能读成**：
  - “7/7 raw PASS” = 7 条被评的 in-scope pipeline 的 numeric 与 raw-bit 均 PASS；不是 8 条，
    因为 **P208 仍是 `UNTRACKED_NOT_COMPARED`**（numeric pending `[P208]`），
    `ready=false` 不因 present 数字改善而变 true；
  - “present MAE 0.720844184 < 某阈值所以 PASS” —— **没有 MAE 门槛**；既没有定义通过线，
    也没有把像素指标拿来做参数/算法选择；
  - “legacy `scripts/check_stage4_dense.sh --mode target` 打印 PASS” ≠ 现代 `ready=true`；
    `ready=true` 要求所有 in-scope THRASH pipeline（含 P207、P208、P327、P328、P447、P448、
    P537、P538）都 present 且 numeric PASS 且 raw-bit PASS。当前 P208 未比较，所以仍是
    `PARTIAL_NOT_READY`。
- 因此本基准只是把 **tick451 present (B) 的 report-only 参考数字** 固定为 canonical overlay +
  R698 slot-216 roster fix 版本（0.720844184）；数据级验收口径不变，gate 阈值/配对/raw 判据
  未动。

## 7. 相关文档

- [STAGE4_FINAL.md](STAGE4_FINAL.md) §5（present 段；Round 698 roster fix 后 canonical 说明）
- [STAGE4_STATUS.md](STAGE4_STATUS.md) §4（present / 参考图报告）
- [STAGE5_FINAL.md](STAGE5_FINAL.md) §1.5（同 HEAD present；Round 698 roster fix 后更新）
- [PHASE_STATUS.md](PHASE_STATUS.md)（阶段 5 数字索引）
- R686 旧报告（历史）：`build/recon/round686/s5_present686_REPORT.md`
- Round 696 s4 归因/修复报告：`build/recon/round696/s4_carresidue_REPORT.md`
- Round 696 s5 文档报告：`build/recon/round696/s5_docs696_REPORT.md`
- Round 697 palette-idx 归因/修复报告：`build/recon/round697/s4_paletteidx697_REPORT.md`
- Round 697 roster（name→driver id）证据报告：`build/recon/round697/s4_roster697_REPORT.md`
- Round 697 s5 文档报告：`build/recon/round697/s5_docs697_REPORT.md`
- Round 698 slot-216 plate-atlas roster 归因/修复报告：`build/recon/round698/s4_residue698_REPORT.md`
- Round 698 s5 文档报告：`build/recon/round698/s5_docs698_REPORT.md`
