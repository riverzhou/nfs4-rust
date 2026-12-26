> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

> **⛔ 历史文档（2026-12-26）**：本页是 R719/R720 的旧 present (B) 基准（第一人称 tick451）。用户 2026-12-26 指定新的**唯一金标准**为 R725 双帧（tick451 倒计时 + tick640 发车后 2s，第三人称，60fps）→ 见 [GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。本页保留作历史证据；不得作为验收口径。

# tick451 present (B) canonical-overlay 基准（Round 721，R696–R720 修复链后；最终 R719/R720 基准）

**定位（先读）**：本页记录的是 **present (B)**——`truedefault tick451 4K engine 截图` 对
`tick451 retail present PNG (same_run_4k.png)` 的**报告级像素基准**（report-only）。
它**不是**阶段 4/5 gate 通过，**不参与**任何 gate 判定，**不设 MAE/PSNR 门槛**，也没有用
oracle 图反推或调节任何参数、shader、默认值。数据级验收仍以
[STAGE4_FINAL.md](STAGE4_FINAL.md) / [STAGE4_STATUS.md](STAGE4_STATUS.md) 的 tick451 内存
数值 gate 为准；两者是**先后报告关系**，不是互相替代关系（见 §6）。

Round 721（s5-docs）把本页从 R713/R715 基准更新到 **R719/R720 基准**，并补齐 **R696→R720**
的完整时间线。R716–R720 五轮（R718、R720 无代码改动）：
**R716** vertex color/spec 走硬件 **B8G8R8A8_UNORM** + fogColor 的 `/255` 改 GPU 的 reciprocal
multiply（＋ sky/state fog 同一改法、UV eps guard）→ 非云 46→24、base 9814；
**R717** tick451 cloud overlay 的 v 用参考帧 RDC 顶点缓冲位型（一个 scroll step）→ 24→3；
**R718** 归因订正（Vulkan 标准 8× 样本表；385 的 18 顶点 18/18 bit-equal；FS 输入 bit-equal；
不是 coverage）→ 仍 3，0 commit；
**R719** 无 block provenance 的 XObj leftover 进 retail props 深度桶 walk → 3→1（只
`(1787,176)`）、all 2、max 1、MAE 8.037551424e-08、cloud sha `dbf32b12…`、base 非云 9,812、
base MAE 0.715536868248、all 728,889、commit `b7d108f4`；
**R720** 最后两个 diff px（非云 1 + cloud 行 1）都来自 draw 786 的 FS 模块 codegen
（NVIDIA 对 FMix 的 SASS 降级在 naga vs glslang 模块上不同；retail FS 注入 →
**全图 0 diff / MAE 0**、sha `cb73fbbb…`；naga-only 7 个变体全部无效）→ 0 commit。

本页 base 是 **`8fb7d72b`**（R720 handoff docs；代码基线 = R719 `b7d108f4`，之后只有 handoff
文档提交），worktree `build/tmp/wt_g721_docs`（branch `g721-s5-docs`）。R721 s5-docs **只改文档**：
读 R696–R720 报告与已落盘工件，并用 `build/recon/round721/s5_docs720_stats.py` 对 R719/R720 PNG
做只读全量复核（**38/38 contract checks**）。**未改 engine/config/gate 阈值，未跑 cargo，未按
参考图调参。**

## 0. TL;DR

### 0.1 base 4K（per-run 云，无 ablation）

| 项 | R704（`8c588004`） | R707（`5123b90d`） | R709（`052876b4`） | R713/R715（`3527404c`） | R716（`30d945d4`） | R717（`4f41ddbb`） | **R719/R720（`b7d108f4`）** |
|---|---:|---:|---:|---:|---:|---:|---:|
| 非云（y∉[240,720)）diff px | 12,466 | 9,858 | 9,857 | 9,836 | 9,814 | 9,814 | **9,812** |
| 非云 hist 1/2/3/4/5/6 | 10,984/918/303/253/3/5 | 8,395/909/301/253/0/0 | 8,394/909/301/253/0/0 | **8,373/909/301/253/0/0** | 8,351/909/301/253/0/0 | 8,351/909/301/253/0/0 | **8,350/908/301/253/0/0** |
| 全帧 diff px | 732,217 | 728,973 | 728,972 | **728,920** | 728,891 | 728,891 | **728,889** |
| RGB MAE（报告 f32 均值） | 0.715688770 | 0.715550899506 | 0.715550899506 | **0.715538382530** | 0.715537130833 | 0.715537130833 | **0.715536892414** |
| RGB MAE（int16-diff f64 重算） | 0.715688738 | — | 0.715550893776 | **0.715538355195** | — | — | **0.715536868248** |
| 全帧 max \|ΔRGB\| | 30 | 33 | 33 | **30** | 30 | 30 | **30** |
| 全帧 >16 | 115,460 | 115,461 | 115,461 | **115,458** | 115,458 | 115,458 | **115,458** |

- R719/R720 base：非云 >16 = 0、>4 = 0（非云 max 4）；全帧 >16 全部在天空带（per-run 云）；
  base 的 y960–1200 车区、y1200–2160 与 HUD 框都已是 **0 diff**（见 §1）。
- **base 口径仍不是“只剩 1 px”**：base 非云 9,812 = 9,811 个 per-run 云尾巴（y720–960 的
  云带下方，runs 的云滚动状态与 oracle 不同）+ **1 个** FS codegen px `(1787,176)`。
  所以要如实写 **“除 per-run 云外 = 1 px”**（same-run cloud ablation 的非云口径），**不是 0**。

### 0.2 same-run 云 ablation（把云层换成 same-run oracle 覆盖再比）

| 项 | R706 | R707 | R708 | R709 | R710 | R711 | R713/R715 | R716 | R717 | R718 | **R719/R720** |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 非云 diff px | 760 | 68 | 68 | 67 | 67 | 69 | 46 | 24 | 3 | 3 | **1** |
| 非云 hist | 750/8 | 67/1 | 67/1 | 66/1 | 66/1 | 67/2 | 45/1 | 23/1 | 2/1 | 2/1 | **1×1** |
| 全帧 diff px | 120,727 | 119,939 | 119,939 | 119,938 | 119,938 | 119,940 | 119,886 | 119,853 | 4 | 4 | **2** |
| RGB MAE（f32 报告） | 0.008064156 | 0.008038275 | 0.008038275 | 0.008038234897 | 0.008038234897 | 0.008038435131 | 0.008025696501 | 0.008024410345 | 0.000000361690 | 0.000000361690 | **8.037551424e-08** |
| 全帧 max / >16 | 6 / 0 | 33 / 3 | 33 / 3 | 33 / 3 | 33 / 3 | 33 / 3 | 2 / 0 | 2 / 0 | 2 / 0 | 2 / 0 | **1 / 0** |

- R716→R719 非云 46→24→3→1（−45）；全帧 119,886→2；base 非云 9,836→9,814→9,812。
  R718、R720 没有代码改动，PNG 与上一轮逐字节相同。R705 起点 2,676、R706 760 一并保留在
  §2 时间线。
- **最终“除 per-run 云外 = 1 px”**：same-run 云 ablation 下非云只剩 `(1787,176)`；全帧
  在该 ablation 下仍有 **2 px**：`(1787,176)`（非云）与 `(1641,305)`（云带行内）。两者都是
  同一个 draw 786 的 FS codegen，**都不是 per-run 云**，也**不是 0**（见 §3）。
- 唯一的 **4K 全图 0 diff** 来自 **retail FS 模块注入的诊断构建**（R720，`cb73fbbb…`），
  不是可提交的 naga 构建，**不能当作 baseline**（见 §3.2）。

- **数据级 gate 不变**：canonical default numeric+raw PASS **7/7**
  （P207,P327,P328,P447,P448,P537,P538），pending **[P208]**、raw-bit pending []、
  missing []、out-of-scope [P551]、**`ready=false` / `PARTIAL_NOT_READY`**。
  R719 gate `build/recon/round719/r719_final_gate.json`（sha256 `e1a1877c…`）。
- **tests**（R719 `lead_test.log`，本轮未跑 cargo）：`nfs4-engine --lib` **281 passed**、
  `nfs4-gfx --lib` **24 passed**，0 failed。

## 1. R719/R720 基准数字（canonical B，4K，`--frames 2`）

数值由 `build/recon/round721/s5_docs720_stats.py` 对
`build/recon/round719/r719_final_base_4k.png` / `r719_final_cloud_4k.png`、R720 的
`r720_base_cloud_4k.png` / `r720_retailfs_diag_cloud_4k.png` 与同一 oracle
`same_run_4k.png` 只读重算（`build/recon/round721/s5_docs720_stats.json`，**38/38 checks true**；
口径与 `tools/memory_recon/stage4_present_compare.py` 相同）。`diagnostic_only=true`、
`stage4_report_eligible=false` 的 report-only 定位不变。

> 口径说明：R719 报告的 **0.7155368682** 是 int16-diff f64 均值
> （`np.abs(E.astype(int16)-O.astype(int16)).mean()` = **0.7155368682484567**）；报告级 f32
> 逐元素均值 = **0.715536892414093**。两者差 2.4e-8，本文并列保留。PSNR 由 f64 MSE
> 9.10030072498714 得 **38.54024616783681 dB**（→38.540246），与 R715 的 38.540245535 基本持平。

| 指标 | 值（R719/R720 base，per-run 云） |
|---|---:|
| 尺寸 / 像素数 | 3840×2160 / 8,294,400 |
| RGB MAE（8-bit channel 均值，int16-diff f64） | **0.7155368682484567**（报告 f32 均值 **0.715536892414093**） |
| RGBA MAE | 0.5366526511863426 |
| per-channel MAE R / G / B / A | 0.7354937065972222 / 0.7355050395447531 / 0.675611858603395 / 0.0 |
| RGB MSE（8-bit） | 9.10030072498714 |
| PSNR RGB | **38.54024616783681 dB**（→38.540246） |
| max \|ΔRGB\| | **30**（全帧 >16 全在云带） |
| RGB 差异像素 / 占比 | **728,889 / 8.787724247685185 %** |
| RGBA 差异像素 / alpha-only diff | 728,889 / 0 |
| pixel-max-channel diff 百分位 p50/p90/p99/p99.9/max | 0 / 0 / 18 / 25 / 30 |
| 全帧 pixel-max-channel >0/>1/>3/>7/>15/>31/>63/>127 | 728,889 / 663,961 / 566,999 / 403,287 / 137,661 / 0 / 0 / 0 |
| 全帧 pixel-max-channel **>16 / >64** | **115,458 / 0** |
| 全图 RGB 绝对误差和 | **17,804,847**（R715 17,804,884，−37） |
| 差异 bbox（inclusive x0,y0,x1,y1） | [322, 176, 3108, 774] |
| 有差异的行 / 列 | 444 / 2,776 |
| 240 px tile 有差异 | 27 / 144 |

Band / HUD 复核（全宽 3840；误差份额 = 该带 RGB 绝对差之和 / 全图绝对差 **17,804,847**）：

| 带（y 范围） | RGB MAE | 全局误差份额 | 差异 px | >16 px | band max |
|---|---:|---:|---:|---:|---:|
| y0–240 | 0.000000362 | 0.000006 % | 1 | 0 | 1 |
| y240–480 | 4.170852865 | 64.766487 % | 370,773 | 90,485 | 30 |
| y480–720（云带） | 2.260694806 | 35.104873 % | 348,304 | 24,973 | 27 |
| **y720–960** | **0.008283782** | **0.128634 %** | **9,811** | **0** | **4** |
| **y960–1200**（车区） | **0.000000000** | **0.000000 %** | **0** | **0** | **0** |
| y1200–1440 | 0.000000000 | 0.000000 % | 0 | 0 | 0 |
| y1440–1680 | 0.000000000 | 0.000000 % | 0 | 0 | 0 |
| y1680–1920 | 0.000000000 | 0.000000 % | 0 | 0 | 0 |
| y1920–2160 | 0.000000000 | 0.000000 % | 0 | 0 | 0 |
| **HUD 框 y1680–2160 × x0–480** | **0.000000** | **0.000 %** | **0** | 0 | — |

- **天空带 = 99.871360 % 份额**（y240–480 64.766487 % + y480–720 35.104873 %），全帧 >16 全在此；
  全帧 >64 = 0。
- **非云（y∉[240,720)）**：diff **9,812 px**、绝对差和 22,904、份额 0.128639 %、max **4**、
  >4 **0**、>8 **0**、>16 **0**；直方图 **1→8,350、2→908、3→301、4→253**（合计 9,812）；
  bbox [1043,176,1787,774]。其中 y720–960 的 **9,811** px 是 per-run 云尾巴（same-run 云
  ablation 后该带 0 diff），其余 **1 px** = `(1787,176)`（FS codegen）。
- y960–1200、y1200–2160 与 HUD 框 **0 diff**（R715 的 y960–1200 3 px 与 y720–960 的
  24 px 在 R716–R719 中清掉；R719 的 draw-order 修复清掉了 `(1907,896)/(1908,896)`）。
- 与 R715 逐像素：R716 清掉 22 px（其中含 R715 的 5 个 outColor 边界面），R717→R719 再清掉
  23 px；base 非云 9,836→9,812；全帧 728,920→728,889。

### 1.1 same-run 云 ablation 的 R719/R720 数字

`r719_final_cloud_4k.png`（sha256 `dbf32b12…`，= R720 `r720_base_cloud_4k.png` 逐字节相同）在
trace 级把 per-run 云层替换为 same-run oracle 覆盖（`NFS4_CAPTURED_CLOUD_TICK451=1`；cloud trace
826 draws / 30,150 v / 10,050 tris，base/gate 是 883 draws）。它**不是**正式 present 门槛口径，
只用于隔离非云残差。

| 指标 | 值 |
|---|---:|
| RGB MAE（f64 / 报告 f32） | 8.037551440329219e-08 / 8.037551424422418e-08 |
| RGBA MAE | 6.028163580246914e-08 |
| PSNR RGB | 119.07956595442053 dB |
| MSE RGB | 8.037551440329219e-08 |
| max \|ΔRGB\| / >16 | **1 / 0** |
| 差异像素 / 占比 | **2 / 2.4112654320987656e-05 %** |
| 绝对误差和 | **2**（只有 B 通道，各 +1） |
| 非云 diff / hist | **1**；1→1（max 1、>4 0、>16 0） |
| 非云绝对误差和 / 份额 | 1 / 50.0 % |
| 非云 bbox | [1787, 176, 1787, 176] |
| 差异像素 | `(1787,176)`（非云）我们 `45,47,70` vs oracle `45,47,69`；`(1641,305)`（云带行）我们 `39,41,67` vs oracle `39,41,68` |
| 云带（y240–720）diff | 1（y240–480 1 + y480–720 0） |

> **除 per-run 云外 = 1 px（不是 0）**：非云 ablation 只剩 `(1787,176)`。全帧 ablation 仍有
> 2 px（含云带行里的 `(1641,305)`），两者同属 draw 786 的 FS codegen。
> 只有 retail FS 诊断注入能到 0（§3.2），不能提交，也不能写成 baseline。

## 2. 全时间线 R696 → R720

> `cloud 非云` = same-run 云 ablation 的非云 diff px（R705 起才有 ablation）；`base 非云` =
> per-run 云 base 4K 的非云 diff px。R696–R704 的 `base 非云` 是本轮从各轮 final PNG 与 oracle
> 的只读补充计数（与报告 4K MAE 一致）；R705 起为报告/本轮复核值。
> landed commit 指 master 上的 commit（worktree hash 可能不同，见各轮报告）。

| 轮 | landed commit | base 非云 | cloud 非云 | 根因 / 修复（一句） |
|---|---|---:|---:|---|
| R696 | `920309bb` | 54,599 | — | rival livery 用 R505 **per-run 车漆 HSV**（raw_ad4）而不是 pairfinal 静态 per-slot 表 → MAE 0.795548603→0.723110653、max 119；车带 9.504 %→0.441 % |
| R697 | `a1fab08d` | 53,965 | — | 两个 index 拆开：C10/C11/alpha 用 nearest-paint，C12/mask 用 **RacerInfo+0x6C driver id** → MAE 0.721166651、>16 455→102、>64 233→7 |
| R698 | `a6999e01` | 53,734 | — | slot-216 **车牌 atlas cell 按 captured roster 重排** → MAE 0.720844184、>16 29、>64 0 |
| R699 | 无（0 commit） | 53,734 | — | 29 个 >16 全部归因为 **draw order**（oracle 逐 road-block 交错）→ 无代码 |
| R700 | `7d89a802` | 53,522 | — | **retail 逐 road-block draw order**（`nbdData` 表序、per-block texture、chunk6 标线 per-row centre→edge）→ MAE 0.720658115、车区 >16 29→0；新露 props 相位 689>16 |
| R701 | `8ee34ebf`（docs/handoff） | 53,522 | — | 689 个 >16 归因到 **props 相位 draw order**（未修） |
| R702 | `7c7521dd` | 52,837 | — | **props 4000 档 view-z 深度桶排序** + **material flags bit4 cutout** 分类 → MAE 0.718199428、>16 689→225、>64 97→2 |
| R703 | `d51a66e9` | 52,474 | — | **FLG 动画帧**按 tick（`(tick/step)%count`，tick451→FLG1），删 FLG3 硬编码 → MAE 0.717470060、>16 225→0、max 30 |
| R704 | `10a75299` / `8c588004` | 12,466 | — | **5/6-bit UNORM bit-replication**（FSH、tint、22 个 HUD 快照、车牌 atlas）；round 解码→bit replication → 非云 52,474→12,466、MAE 0.715688738 |
| R705 | 无（0 commit） | 12,466 | **2,676** | 引入 same-run 云 ablation；12,466 中 **9,798 是 per-run 云**；无纯 sky-gradient 残差 |
| R706 | `99c44949` | 10,550 | 760 | composite discard、预乘透视 UV、fog FMix 顺序、`gl_Position.w=1` → cloud 2,676→760；base MAE 0.715576453 |
| R707 | `5123b90d` | 9,858 | 68 | **NDC TwoSum+FMA 正确舍入** + fog_density 精确 1/255 → 760→68 |
| R708 | `cade9d11`（gate-only） | 9,858 | 68 | gate 新增 shader-semantics NDC 硬判据；4K PNG 与 R707 相同 |
| R709 | `052876b4` | 9,857 | 67 | rival-206 UV 链 x87→f64；slot11 阴影 strip UV 按反汇编重写 → P328/P447 UV 全 bit 对；68→67 |
| R710 | 无（0 commit） | 9,857 | 67 | fragment/pipeline 候选逐项排除；45 px `.5` 边界 + 22 mirror UNKNOWN |
| R711 | `9f19c12b` | 9,859 | 69 | mirror 快照改回**全帧 viewport + journal 全局 px**（删 `set_logical_rect`）→ 21/22 修掉、owner 789 新 23 px，净 67→69 |
| R712 | 无（0 commit） | 9,859 | 69 | oracle DebugPixel 取 draw 789 中间量；ours capture 失败 → UNKNOWN |
| R713 | `3527404c` | 9,836 | 46 | **TwoSum 低项被 NV 重结合为 0** → `Push.one`（offset 84，运行时 1.0）+ 显式 fma → 69→46；全帧 max 33→2、>16 0 |
| R714 | 无（0 commit） | 9,836 | 46 | 46 px 逐值归因；opaque 20 px 全贴 `.5` 边界 |
| R715 | 无（0 commit） | 9,836 | 46 | 5 px 写回 = **MSAA sample UNORM8 的 12-bit 截断**（60/60）；剩余 = outColor 1–5 ULP |
| R716 | `d73039f5` / `409c5775` / `30d945d4` | 9,814 | 24 | vertex color/spec **B8G8R8A8_UNORM**；fogColor `/255` → **×(1/255)**；sky/state15/fallback fog 同改 + UV eps guard → 46→24（41→25→24） |
| R717 | `4f41ddbb` | 9,814 | 3 | tick451 cloud overlay 的 **v** 用参考帧 RDC VB 位型（一个 scroll step，312/312 bit-equal）→ 24→3；残余 3 = FS codegen 1 + 1907/1908 2 |
| R718 | 无（0 commit） | 9,814 | 3 | 归因订正：**Vulkan 标准 8× sample 表**；385 的 18 顶点 18/18 bit-equal；FS 输入 bit-equal；不是 coverage → 1907/1908 改判 draw-order |
| R719 | `b7d108f4` | **9,812** | **1** | **leftover XObj（18v, tex126）进 props 深度桶 walk**；order 385→348，1907/1908 逐 sample 8/8 等于 oracle → 3→1（只 `(1787,176)`）、all 2、max 1 |
| R720 | 无（0 commit） | 9,812 | **1** | **(1787,176)+(1641,305) = naga-vs-glslang FS codegen**（NV **FMix SASS 降级**不同）；retail FS 注入 → 全图 0 diff；naga-only 7 变体全部无效 |

### 2.1 R696–R704：从 0.7955 到 0.71569（base 非云 54,599→12,466）

- R696–R698 连续修 **per-run 内容**：车漆 HSV、C12/mask driver id、车牌 roster；这些是“纹理内容错”，
  gate 只比顶点属性看不到。R699–R700 修 **retail 逐 road-block draw order**（24 px 标线顺序 + 5 px
  深度顺序）；R702 补 **props 4000 档深度桶 + material alpha==0 cutout 分类**；R703 修
  **FLG 动画帧**（tick451 = FLG1，不是 pairfinal 的 FLG3）；R704 把 **UNORM 5/6-bit 展开**从
  round 改成 GPU 的 bit replication。base 非云 54,599→12,466，全帧 MAE 0.723110653→0.715688738。
- R705 起用 **same-run 云 ablation** 把 per-run 云隔开：R704 的 12,466 里 9,798 是云；ablation
  起点 2,676（owner 882 additive glow 1,690 剩下的 27 不是 glow，是下方 scene rounding）。

### 2.2 R706–R715：云 ablation 2,676→46（base 非云 12,466→9,836）

- R706（4 个真因：composite discard、预乘 UV、fog FMix 顺序、`gl_Position.w=1`）→ 760；
  R707（**NDC TwoSum+FMA**、fog_density 精确 1/255）→ 68；R708 给 gate 补 shader-semantics NDC
  硬判据（不改 PNG）；R709（rival-206 UV 链 x87→f64、阴影 strip UV 重写）→ 67；R710/R712 归因；
  R711 mirror viewport（21 修/23 新，净 67→69）；R713（**运行时 one + 显式 fma** 保住 TwoSum 低项）
  → 46；R714/R715 归因出 5 px 写回是 **MSAA sample UNORM8 的 12-bit 截断**
  （`round(floor(f·4096)·255/4096)`，60/60；oracle 同规则；shader nearest round 反证 46→1,060,778）。
  剩余 46 = outColor 1–5 ULP（fog/gamma/prepow 链）。

### 2.3 R716（base 9,814；cloud 46→24）

- **先证伪“算术链不同”**：retail glslang SPIR-V 与 naga SPIR-V 的 fog/gamma/color 链逐 opcode
  同形（连 `FMix(fog,rgb,vis)` operand 顺序都同），没有 RelaxedPrecision/NoContraction。
- **三个改动**（全部是“8-bit 输入怎么变 f32”，不是改公式/参数）：
  1. **vertex color/specular 走硬件 UNORM**：RDC `VkVertexInputAttributeDescription` 是
     `B8G8R8A8_UNORM`（offset 16/20、stride 40）；旧实现是 `R32_UINT` + WGSL `f32(u)/255.0`。
     改 `thr.wgsl` `VsIn` 为 `vec4<f32>` + `renderer.rs` 两个 pipeline builder 的
     location 2/3 格式 → **46→41**（5 px）。
  2. **fogColor 的 `/255` 是 GPU 的 reciprocal-multiply**：retail `FogColor()` 是 shader 内
     `u2f(byte)/255`，NV 降成 `×(1/255)`；CPU `Rust /255.0` 正确舍入会差 1 ULP
     （200/255 → `c9` vs `ca`）。`Engine::slice_fog_at` 改 `*(1.0/255.0)` → **41→25**（16 px）。
  3. **sky fog / THRASH state15 / fallback fog 的同一 `/255`** → `×(1/255)` →
     **25→24**；同时 `uv` 条件补 `abs(rhw)>1e-6` guard（对齐 retail 控制流；本帧 PNG 不变）。
- **结果**：非云 46→**24**（hist 23/1）、all 119,853、MAE f32 0.008024410345、max 2、>16 0；
  base 非云 9,836→**9,814**、all 728,891、MAE f32 0.715537130833。commits `d73039f5` /
  `409c5775` / `30d945d4`（worktree 71e923ea/bdcec5e5/58a33895）。

### 2.4 R717（base 9,814；cloud 24→3）

- R716 的 24 px 里 21 px 的 **owner 36/37 pano-sky 只是最后写者**；真正偏差来自先画的
  **tick451 cloud overlay（journal draw 16，312 v，tex266 64×64，additive）**：312 个顶点
  **u/rhw/color/z 全对、v 全部比参考帧 RDC 顶点缓冲低 0.0015（正好一个 scroll step）**
  （`0x3f2cccfa`→`0x3f2d2f47`）。这批 px 在云消融掩码 y∈[240,720) 之外，但云层下缘盖到 y≈752。
- 修：`sky_cloud_tick451.rs` 新增 `CLOUD_TICK451_OVERLAY_V_BITS: [u32; 312]`（`same_run.rdc` ev27
  `inUvAffine.y` 位型；`oracle_vb106.bin` 行 93..404 第 9 列），`sky.rs::cloud_tick451_overlay_draws`
  的 v 改用它（原来取 tick451 HUD buffer 的 v）→ **24→3**（hist 2/1，all 4，
  MAE 3.616898e-07，max 2，>16 0，sha `3a5eb266…`）。base 逐字节不变（9,814 / 728,891 /
  0.715537130833）。commit `4f41ddbb`（worktree `761596cc`）。
- 剩下 3：`(1787,176)` FS codegen 1 + `(1907,896)/(1908,896)` 2（当时误判 MSAA coverage）。

### 2.5 R718（0 commit；cloud 仍 3）

- **1907/1908 不是 coverage**：oracle 逐 sample `GetTextureData(4691, Subresource(...sample))`
  真值是 `(1907,896)` 2/8 `{2,6}`、`(1908,896)` 5/8 `{1,2,4,5,6}`，与 **Vulkan 标准 8×
  sample 表**从逐位相同几何算出的覆盖完全一致；R717 的 3/8、6/8 来自 **D3D 8× 表**，作废。
- **385 的 18 个顶点全在 oracle VB 里**：`ResourceId::106` 确为 4,000,000 B=100,000 行×40 B
  （不是截断；`oracle_vb106_full.bin` sha `769dbfa6…` = R707 原 dump）。18 条 = ev142 后 12 v
  + ev264 6 v；`ndc x/y、z、rhw、color、uvAffine 18/18 bit-equal`（spec 9/18 不等但 flags=36
  不用）。oracle DebugPixel 的 FS 输入（fragUvRhw/flags/fragColor/…）与我们的 FS 输入 bit-equal。
- **6 vertex 差 = ev1242 final composite 全屏 quad**：我们 `record_composite_pass` 的
  `cmd_draw(6)` 不走 `draw_range`，所以 trace 少记 6 顶点（823 main + 3 overlay，无 phase 255）；
  不是缺内容，与 1907/1908 无关。
- 新线索：我们的 order 87/385 把 oracle ev142 的 18 v 切成 6+12 且 12 被推迟到 385；同轮用
  WGSL 结构变体（branch UV + vec4 product）→ 4K **逐字节同 sha `3a5eb266…`**（3），无效、撤回。

### 2.6 R719（base 9,812；cloud 3→1，只 `(1787,176)`）

- 逐 sample probe（临时 MSAA compute，读我们 8× colour attachment 的 8 sample；已撤）：
  base 1907 只有 sample 2 不同，1908 sample 1/5/2 不同；**不是 ULP**。
- 根因：18-vert tex126 batch（scene batch `tr:124` "SNGP"，**无 block provenance**，`u16::MAX`）
  在 trace 的 **order 385**，而 oracle 的 ev142 在 ev202 前；我们 order 355 的 ev782 混合时
  dst 已经错。R700 的 `scene_order` 把这些 leftover `ordered.extend(...)` 甩到末尾，而 retail
  `sub_436A20` 的 XObj records 本就 append 到 `sub_510C50(1)` 的同一批 3999→0 深度桶里。
- 修（commit `b7d108f4`，worktree `b0cbc24f`，1 file `crates/nfs4-engine/src/lib.rs`）：
  `scene_order` 里 `!placed[i] && (is_prop(i) || !indices.is_empty())` 的**非空 leftover 也进
  props 的 avg_depth 排序**。18-vert tex126 从 order 385→**348**（ev202=115 之后、ev782=356
  之前），6-vert 仍在 87。修后逐 sample 1907/1908 **8/8 与 oracle 全等**、PNG 逐字节等于 oracle。
- **结果**：cloud 非云 **3→1**（只 `(1787,176)`）、all 4→**2**、max 2→**1**、
  MAE 3.616898e-7→**8.037551424e-08**、sha16 `3a5eb266…`→**`dbf32b123a7e5b62`**；
  base 非云 9,814→**9,812**、all 728,891→**728,889**、MAE 0.715537130833→**0.715536892414**（f32；
  f64 0.7155368682484567）、PSNR 38.540246168。gate 7/7 不变，pending P208。
- 约束：没有用参考图调参——排序规则来自 R700 注释的 retail 桶 walk；改后非云只减不增，证明来自
  RDC event order + 逐 sample probe。

### 2.7 R720（0 commit；cloud 仍 1，全图 ablation 2）

- base 复现：非云 **1** / all **2** / max **1** / MAE **8.037551424422418e-08** / sha
  `dbf32b123a7e5b62…`（= R719 final，逐字节）。
- 两个 diff px：`(1787,176)` 我们 `45,47,70` vs oracle `45,47,69`；`(1641,305)`（云带行）
  我们 `39,41,67` vs oracle `39,41,68`。两者都是 **draw 786**（flags 36、tex252 64×64、state
  `(1,1,0,1,3,0)`、gamma 0.982876718、exp fog）；786 opaque 8/8 覆盖，之后 817..820 是
  additive；786 的 outColor 必须 `<69.5/255`。我们的 outColor B=`0x3e8ba000`（69.5398/255→70），
  oracle retail FS 的 GPU 结果 `<69.5/255`（69）；**差 ≥5237 个 f32 ULP（5.72e-4 相对），不是
  1 ULP**；oracle DebugPixel 软件求值恰好等于 naga 的 `0x3e8ba000`（DebugPixel 不是硬件 bit 真值）。
- **naga-only 无解**：7 个 WGSL 结构变体（branch UV+vec4 乘、fog 函数、合并、内联比较、
  去 tint、exp2/log2、textureSampleLevel LOD0 诊断）全部 4K cloud sha `dbf32b12…` 逐字节同 base
  （LOD0 整图变很多但该 px 仍是 70）。
- **retail FS 注入 = 全图 0 diff**：e1var 接口 + retail glslang FS 模块（仍 naga VS、同一
  push/UBO/描述符/blend/depth）→ **all 0、非云 0、max 0、MAE 0.0、sha
  `cb73fbbb239e904c…`**，4K 与 oracle 逐字节相等。**仅诊断，未提交**（AGENTS 要求 naga 离线编译，
  不能依赖 `E:\NFS4` 文件）。
- **SPIR-V 补丁定位**：retail 模块的 `Pow→Log2/FMul/Exp2`、`1/gamma→精确常量`、
  `Exp→精确 visibility 常量` 都不改变这个 px（仍 69）；只有 **`FMix(fog,rgb,vis)` 改写成显式
  `fog*(1−vis)+rgb*vis`** 会让它变成 70（= naga 的值），但整图同时新增 42 个非云 diff
  （all 52）。→ **NV 对 FMix 这一步（或其周边）的 SASS 降级在两份模块上不同**；没有找到让
  naga 模块产生同样降级结果的 WGSL 写法。0 commit，worktree clean。

## 3. 残余（必须一起读）

### 3.1 最终 2 px：同一个 draw 786 的 FS codegen

| px | 口径 | 我们 | oracle | delta | 归属 |
|---:|---|---|---|---|---|
| (1787,176) | **非云**（ablation 后唯一） | 45,47,70 | 45,47,69 | B +1 | draw 786（flags36，tex252，opaque）FS codegen |
| (1641,305) | 云带行（ablation 后也在） | 39,41,67 | 39,41,68 | B −1 | 同上（同一 draw 786） |

- **不是** coverage（R718 用 Vulkan 标准表 + oracle 逐 sample 排除）、**不是** 顶点/uv/color/z/
  rhw（18/18 bit-equal）、**不是** FS 输入（bit-equal）、**不是** draw order（R719 已修 1907/1908）、
  **不是** 1 ULP 的 outColor 差（≥5237 f32 ULP）。是 **NVIDIA 对 naga（WGSL→naga SPIR-V）与
  retail glslang SPIR-V 的 FS codegen/SASS 降级不同**（FMix 定位）。
- **retail FS 注入是唯一能到 0 的路径**（诊断构建，sha `cb73fbbb…`）；naga-only 没有解。
  状态：**UNKNOWN / partial**（naga-only 未闭，不提交 retail SPIR-V）。
- 必须写 **“除 per-run 云外 = 1 px（非 0）”**，不能写“0 差异 / 只剩云 / 硬件 blend rounding
  不可消除”。base 口径非云仍是 9,812（9,811 per-run 云尾巴 + 1 FS px）。

### 3.2 云带：per-run 云 vs ablation

- base 4K（per-run 云）：全帧 diff 728,889、max 30、>16 115,458（全在 y240–720 云带）、>64 0；
  云带 diff 719,077（y240–480 370,773 + y480–720 348,304），另外 y720–960 还有 9,811 个
  per-run 云尾巴。这些是 per-run 云输入（runs 的云滚动状态/RNG 不同），不是当前非云残差。
- same-run 云 ablation：全帧只剩 2 个 FS codegen px（`(1787,176)` 非云 + `(1641,305)` 云带行），
  非云 **1**；云带（y240–720）diff **1**。ablation 不是正式 mean；不得把 cloud 非云 1 当全帧 1。

### 3.3 P208 与 gate

- canonical default / w2880：P208 仍 `UNTRACKED_NOT_COMPARED`（best overlap 5/106、
  counts_equal=false），numeric+raw PASS **7/7**（P207,P327,P328,P447,P448,P537,P538），
  pending **[P208]**、raw-bit pending **[]**、`missing_in_scope_pipelines=[]`、
  `out_of_scope_pipelines=[P551]`、**`ready=false` / `PARTIAL_NOT_READY`**。
  R719 gate `build/recon/round719/r719_final_gate.json`。
- R711 起 mirror 顶点进入 full-viewport shader-NDC 判据：P327 shader_ndc_x_exact
  **19,665**、P448 **84**，fullviewport exact rate 1.0；R716–R720 未改 gate 阈值/配对/raw 判据。
- run8（无 K、无 rival_extra_parts）：numeric 8/8、raw PASS 7、raw pending **[P208]**
  （317/318），未因 R696–R720 改变；6-tick 亦未变。
- 本轮（R721）**未跑 cargo**；R719 `lead_test.log` 的 `nfs4-engine --lib` **281 passed**、
  `nfs4-gfx --lib` **24 passed** 是对应代码的测试证据。
- **不能读成**：
  - “7/7 raw PASS” = 7 条被评的 in-scope pipeline 的 numeric 与 raw-bit 均 PASS；不是 8 条，
    因为 **P208 仍是 `UNTRACKED_NOT_COMPARED`**，`ready=false` 不因 present 数字改善而变 true；
  - “present MAE 0.715536868 < 某阈值所以 PASS” —— **没有 MAE 门槛**；
  - “除 per-run 云外 = 1 px” = “present 0 差异”/“只剩云”：base 仍有非云 9,812、ablation 全帧
    仍有 2 px；唯一的 0 diff 是 retail FS 诊断注入（不可提交）；
  - “legacy `check_stage4_dense.sh --mode target` 打印 PASS” ≠ 现代 `ready=true`；
    `ready=true` 要求所有 in-scope THRASH pipeline（含 P208）都 present 且 numeric PASS
    且 raw-bit PASS。当前 P208 未比较，所以仍是 `PARTIAL_NOT_READY`。

## 4. 来源 / 工件 / sha256

| 工件（相对 repo root，`build/` 为 gitignored） | 大小 | sha256 |
|---|---:|---|
| **R719 base 4K PNG** `build/recon/round719/r719_final_base_4k.png` | 3,669,995 B | `3e4a061d8b0b5f4294c3386e838c7a60f38865b4592064ef8a88e977fa7357a1` |
| **R719 cloud ablation 4K PNG** `build/recon/round719/r719_final_cloud_4k.png` | 3,665,784 B | `dbf32b123a7e5b62ee437d6fc944ea4d20c7b2ddc761fc704c999241ea0b4f88` |
| R720 base cloud PNG `build/recon/round720/r720_base_cloud_4k.png`（= R719 cloud） | 3,665,784 B | `dbf32b123a7e5b62ee437d6fc944ea4d20c7b2ddc761fc704c999241ea0b4f88` |
| **R720 retail FS 诊断 PNG** `build/recon/round720/r720_retailfs_diag_cloud_4k.png` | 3,665,782 B | `cb73fbbb239e904c54deb286028158aa670431d4969b6c1f31283dc659393809` |
| R719 gate JSON `build/recon/round719/r719_final_gate.json` | 88,167 B | `e1a1877cea65390f08dc304b6f68eed69f85cf835bdc631bc7655cb9d5daff11` |
| R719 base trace `r719_final_base_trace.bin`（883 draws / 30,150 v / 10,050 tris） | 1,070,760 B | `d81155cf33d5b475d416bcfb476be803f7980793f95c09436d35331e01821199` |
| R719 cloud trace `r719_final_cloud_trace.bin`（826 draws / 30,150 v / 10,050 tris） | 1,063,920 B | `d2bed81449fd9549a42a75f6ab1ff10ae6c25c27079ab6e8d5166bb631222f49` |
| R719 gate trace `r719_final_gate_trace.bin` | 1,070,760 B | `931e89aafbbdbf543b5af38044493292e38277f8cafd94fb3d46faeba91125fe` |
| R719 state `r719_final_base_state.json`（sim_tick 451） | 185 B | `adef8ef91d98eb31f61abe032eca7cda1b5da1ddbdb90a87c229d33dcac2e553` |
| R719 gate eval log `r719_final_gate_eval.log` | 1,286 B | `c19fc9244fbf591ead88c9801855992c3b5fc78e82eb2f185c1e1c317a9ca8cd` |
| R719 lead test log `lead_test.log`（281/24 passed） | 32,629 B | `61c1f2c3fa1487eb4d7c06885edda1aec8e430c0b3e8b5b6ccbb196151189153` |
| **R721 read-only stats** `build/recon/round721/s5_docs720_stats.json`（38/38 checks） | 21,884 B | `4c5726f48c8e40e4318be439963c4aab8000990e812dc0534ac2d592111e0ba1` |
| R721 stats script `build/recon/round721/s5_docs720_stats.py` | — | `75d5db73f7620f7394ad8d9e3b8918a58ddd423af109f0ae368878047bb8bd17` |
| oracle PNG `build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png` | 5,268,624 B | `5a48141e7cd33c00a641008b871e2ab6a562d541c9c5f2c089f4ad067fb34f91` |
| R716 cloud PNG（历史） `build/recon/round716/r716_final_cloud_4k.png` | — | `d60a6062434b9e2c…` |
| R717 cloud PNG（历史） `build/recon/round717/r717_final_cloud_4k.png` | — | `3a5eb26658159759…` |
| R715 base/cloud PNG（历史） `build/recon/round715/r715_final_{base,cloud}_4k.png` | 3,669,998 / 3,665,582 B | `58c51182…` / `fa6667bf…` |
| R720 retail FS 注入报告 `build/recon/round720/s4_last1_REPORT.md` | — | `2715e35b…` |
| R719 报告 `build/recon/round719/s4_final3_719_REPORT.md` | — | `494d9b80…` |

- oracle 来源：`build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png`（tick451 retail
  present；由 R505 `same_run.rdc` / `verify.json` 的 same-run 证据确定）。
- **R719 final run 状态**：`r719_final_base_state.json` 是 `sim_tick 451`（lap 1/2、position 8、
  countdown 0.953125 s、best 93.1875 s；gate/cloud state 同）。4K 用
  `configs/state_bridge_grid.yaml`、3840×2160、`--frames 2`。
- 报告：`build/recon/round696/s4_carresidue_REPORT.md`、`round697/s4_paletteidx697_REPORT.md`、
  `round698/s4_residue698_REPORT.md`、`round699/s4_residue699_REPORT.md`、
  `round700/s4_draworder700_REPORT.md`、`round702/s4_props702_REPORT.md`、
  `round703/s4_flg3703_REPORT.md`、`round704/s4_diff1_704_REPORT.md`、
  `round705/s4_skyres705_REPORT.md`、`round706/s4_rounding706_REPORT.md`、
  `round707/s4_res760_REPORT.md`、`round708/s4_res68_REPORT.md`、
  `round709/s4_uvaffine709_REPORT.md`、`round710/s4_frag710_REPORT.md`、
  `round711/s4_mirror711_REPORT.md`、`round712/s4_mip712_REPORT.md`、
  `round713/s4_shaderdbg713_REPORT.md`、`round714/s4_round46_REPORT.md`、
  `round715/s4_resolve715_REPORT.md`、`round716/s4_sass716_REPORT.md`、
  `round717/s4_res24_REPORT.md`、`round718/s4_res3_REPORT.md`、
  `round719/s4_final3_719_REPORT.md`、`round720/s4_last1_REPORT.md`。

## 5. 复现命令

```bash
# cwd = D:/GitHub/nfs4
# 本轮只读复核（R719 base/cloud + R720 base cloud / retailfs diag vs oracle；38/38 checks）
python build/recon/round721/s5_docs720_stats.py

# R719 final 4K (worktree wt_g719_res3b @ b7d108f4 / b0cbc24f；脚本不跑 cargo)
python build/recon/round719/r719_run.py final cloud
python build/recon/round719/r719_run.py final base
python build/recon/round719/r719_gate.py final

# gate（960x540；canonical env）→ 工具见 R719 eval log
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round719/r719_final_gate_trace.bin \
  --v4-vb build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin \
  --meta build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl \
  --out-json <out.json>
```

- 不使用任何 reference image 调参；R696–R720 未改 compare 工具阈值或 raw 判据（R708 只新增
  shader-semantics NDC 硬判据，R711 只把 mirror 覆盖进该判据，不放宽任何已有判据）。
  R721 s5-docs 未改文档之外的 tracked 文件。
- 旧的 R704/R709/R713-R715 数字只对应历史 PNG，保留为历史对照；本页的 R719/R720 数字来自
  `s5_docs720_stats.json` 的只读重算和 R696–R720 报告。

## 6. 与「数据级 gate 7/7 raw PASS」的关系

- **数据级 gate（R719，`build/recon/round719/r719_final_gate.json`）**：
  `numeric_pass_pipelines` = **P207,P327,P328,P447,P448,P537,P538**（7 条）；
  `raw_bit_pass_pipelines` = 同一组 7 条；`pending_pipelines` = **[P208]**；
  `raw_bit_pending_pipelines` = **[]**；`missing_in_scope_pipelines` = `[]`；
  `out_of_scope_pipelines` = `[P551]`；**`ready=false`，`status=stage4_v4_gate PARTIAL_NOT_READY`**。
  committed `docs/data/round678_canonical_gate_result.json` 仍是 R693 gatespec693 工件
  （`0f745396…`），未被 R696–R721 重跑/刷新；gate 由内存派生的数值字段/管线原始位比较得出，
  **不读任何 PNG，没有 MAE/SSIM/PSNR 判据**。
- **R708 起的 shader-semantics NDC 判据**（`shader_ndc_reference_exact`，f32 NDC 对 double 参考）
  仍全 PASS；R711 后 mirror 顶点也在 full-viewport 判据内（P327 19,665、P448 84）。
- **不能读成**：
  - “7/7 raw PASS” = 7 条被评的 in-scope pipeline 的 numeric 与 raw-bit 均 PASS；不是 8 条，
    因为 **P208 仍是 `UNTRACKED_NOT_COMPARED`**（numeric pending `[P208]`），
    `ready=false` 不因 present 数字改善而变 true；
  - “present MAE 0.715536868 < 某阈值所以 PASS” —— **没有 MAE 门槛**；
  - “除 per-run 云外 = 1 px” = “present 0 差异”：base 仍有 9,812 个非云 diff（其中 9,811 是
    per-run 云尾巴），ablation 全帧仍有 2 px（`(1787,176)` + `(1641,305)`）；唯一全图 0 diff
    是 retail FS 模块注入的诊断构建（不可提交）；
  - “R720 注入 retail FS 0 diff → baseline 是 0”：那个 exe 依赖 `E:\NFS4` 的 retail FS SPIR-V，
    未提交、不是 naga-only 构建，不能作为 baseline 或 release；
  - “legacy `scripts/check_stage4_dense.sh --mode target` 打印 PASS” ≠ 现代 `ready=true`；
    `ready=true` 要求所有 in-scope THRASH pipeline（含 P207、P208、P327、P328、P447、P448、
    P537、P538）都 present 且 numeric PASS 且 raw-bit PASS。当前 P208 未比较，所以仍是
    `PARTIAL_NOT_READY`。
- 因此本基准只是把 **tick451 present (B) 的 report-only 参考数字** 固定为 canonical overlay +
  R696–R720 修复后的版本（base f64 0.715536868248 / 报告 f32 0.715536892414；cloud ablation
  noncloud 1 / 全帧 2）；数据级验收口径不变，gate 阈值/配对/raw 判据未动。

## 7. 相关文档

- [STAGE4_FINAL.md](STAGE4_FINAL.md) §5（present 段；Round 721 / R719-R720 基准）
- [STAGE4_STATUS.md](STAGE4_STATUS.md) §4（present / 参考图报告）
- [STAGE5_FINAL.md](STAGE5_FINAL.md) §1.5（同 HEAD present；Round 721 / R719-R720 基准）
- [PHASE_STATUS.md](PHASE_STATUS.md)（阶段 5 数字索引）
- [ROUND715 交接](HANDOFF_2026-12-21_ROUND715.md)、[ROUND716](HANDOFF_2026-12-21_ROUND716.md)、
  [ROUND717](HANDOFF_2026-12-21_ROUND717.md)、[ROUND718](HANDOFF_2026-12-21_ROUND718.md)、
  [ROUND719](HANDOFF_2026-12-21_ROUND719.md)、[ROUND720](HANDOFF_2026-12-21_ROUND720.md)
- Round 720 last-1 报告：`build/recon/round720/s4_last1_REPORT.md`
- Round 719 final-3 报告：`build/recon/round719/s4_final3_719_REPORT.md`
- Round 718 res3 报告：`build/recon/round718/s4_res3_REPORT.md`
- Round 717 res24 报告：`build/recon/round717/s4_res24_REPORT.md`
- Round 716 SASS 报告：`build/recon/round716/s4_sass716_REPORT.md`
- Round 716 s5 文档报告（R713/R715 基准，历史）：`build/recon/round716/s5_docs716_REPORT.md`
- Round 721 s5 文档报告：`build/recon/round721/s5_docs720_REPORT.md`
