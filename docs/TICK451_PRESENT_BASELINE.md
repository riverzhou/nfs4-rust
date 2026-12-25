# tick451 present (B) canonical-overlay 基准（Round 716，R710–R715 修复后；R713/R715 基准）

**定位（先读）**：本页记录的是 **present (B)**——`truedefault tick451 4K engine 截图` 对
`tick451 retail present PNG (same_run_4k.png)` 的**报告级像素基准**（report-only）。
它**不是**阶段 4/5 gate 通过，**不参与**任何 gate 判定，**不设 MAE/PSNR 门槛**，也没有用
oracle 图反推或调节任何参数、shader、默认值。数据级验收仍以
[STAGE4_FINAL.md](STAGE4_FINAL.md) / [STAGE4_STATUS.md](STAGE4_STATUS.md) 的 tick451 内存
数值 gate 为准；两者是**先后报告关系**，不是互相替代关系（见 §6）。

Round 716（s5-docs）把本页从 R709 基准更新到 **R713/R715 基准**。R710–R715 六次：
**R710** 逐项排除 fragment/pipeline 候选（无代码改动）；
**R711 `9f19c12b`** mirror 快照改回**全帧 viewport + journal 全局像素坐标**（删 `set_logical_rect`；
21/22 mirror px 修掉，owner 789 新冒 23 px，净 67→69）；
**R712** oracle DebugPixel 取到 owner 789 的中间量（无代码改动）；
**R713 `3527404c`** `ndc_from_px` 的 TwoSum 低项被 NVIDIA 折成 0 → **Push.one（offset 84，运行时 1.0）+
显式 fma**（非云 69→46）；
**R714/R715** 对剩余 46 px 的逐值/逐 sample 归因（无代码改动）：opaque 20 px 全贴 `.5` 边界，
5 px 的写回归到 **MSAA sample UNORM8 写入的 12-bit 截断规则**，剩余差别是 shader outColor 的
1–5 ULP（fog/gamma/prepow 链），下一步是指令级对齐（**UNKNOWN / partial**）。

本页 base 是 **`5a9583ad`**（R714 handoff docs；R713/R715 PNG 逐字节相同），worktree
`build/tmp/wt_g716_docs`（branch `g716-s5-docs`）。R716 s5-docs **只改文档**：读 R710–R715 报告
与已落盘工件，并用 `build/recon/round716/s5_docs715_stats.py` 对 R715 PNG 做只读全量复核
（**33/33 contract checks**）。**未改 engine/config/gate 阈值，未跑 cargo，未按参考图调参。**

## 0. TL;DR

### 0.1 base 4K（per-run 云，无 ablation）

| 项 | R704（`8c588004`） | R706（`99c44949`） | R707（`5123b90d`） | R709（`052876b4`） | **R713/R715（`3527404c`）** |
|---|---:|---:|---:|---:|---:|
| 非云（y∉[240,720)）diff px | 12,466 | 10,550 | 9,858 | 9,857 | **9,836** |
| 非云 hist 1/2/3/4/5/6 | 10,984/918/303/253/3/5 | — | 8,395/909/301/253/0/0 | **8,394/909/301/253/0/0** | **8,373/909/301/253/0/0** |
| 全帧 diff px | 732,217 | 729,753 | 728,973 | **728,972** | **728,920** |
| RGB MAE（报告 f32 均值） | 0.715688770 | 0.715576453 | 0.715550900 | **0.715550899506** | **0.715538382530** |
| RGB MAE（int16-diff f64 重算） | 0.715688738 | — | — | 0.715550893776 | **0.715538355195** |
| 全帧 max \|ΔRGB\| | 30 | 30 | 33 | **33** | **30** |
| 全帧 >16 | 115,460 | — | 115,461 | **115,461** | **115,458** |

- R713 后非云 >16 = 0、>4 = 0（非云 max 4）；全帧 >16 全部在天空带（云 per-run）。

### 0.2 same-run 云 ablation（把云层换成 same-run oracle 覆盖再比）

| 项 | R705 cloud 起点 | R706 | R707 | R708 | R709 | R710 | R711 | **R713/R715** |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 非云 diff px | 2,676 | 760 | 68 | 68 | 67 | 67 | 69 | **46** |
| 非云 hist 1/2 | 2,656/10/2/0/3/5 | 750/8 | 67/1 | 67/1 | 66/1 | 66/1 | 67/2 | **45/1**（max 2） |
| 全帧 diff px | 123,318 | 120,727 | 119,939 | 119,939 | 119,938 | 119,938 | 119,940 | **119,886** |
| RGB MAE（f32 报告） | 0.008183192 | 0.008064156 | 0.008038275 | 0.008038275 | 0.008038234897 | 0.008038234897 | 0.008038435131 | **0.008025696501** |
| 全帧 max / >16 | 6 / 0 | 6 / 0 | 33 / 3 | 33 / 3 | 33 / 3 | 33 / 3 | 33 / 3 | **2 / 0** |

- R710 复跑与 R709 逐字节相同（无代码改动）；R711 修 mirror viewport 后 21 个旧 mirror px 消失、
  23 个 owner 789 新 px 出现（净 +2）；R713 修掉 owner 789 的 23 px 并顺带清除 3 个云带 >16 px
  （全帧 max 33→2、>16 0）；R714/R715 无代码改动，PNG 与 R713 逐字节相同。
- 非云 diff 相对 R709 净 −21 = R711 +2、R713 −23；全帧 diff 相对 R709 −52。

## 1. R715 基准数字（canonical B，4K，`--frames 2`）

数值由 `build/recon/round716/s5_docs715_stats.py` 对
`build/recon/round715/r715_final_base_4k.png` / `r715_final_cloud_4k.png` 与同一 oracle
`same_run_4k.png` 只读重算（`build/recon/round716/s5_docs715_stats.json`，**33/33 checks true**；
口径与 `tools/memory_recon/stage4_present_compare.py` 相同）。`diagnostic_only=true`、
`stage4_report_eligible=false` 的 report-only 定位不变。

> 口径说明：R715 报告/commit 的 **0.7155383825302124** 是 float32 逐元素均值
> （`np.abs(E.astype(f32)-O.astype(f32)).mean()`）；本页只读脚本用 int16 绝对差、float64 mean =
> **0.7155383551954733**（绝对误差和 17,804,884 ÷ (3840·2160·3)）。两者差 2.7e-8，本文并列保留。
> PSNR 由 f64 MSE 9.100302051183128 得 **38.54024553493514 dB**（→38.540246），比 R709 的 38.540099 略高。

| 指标 | 值（R715 base，per-run 云） |
|---|---:|
| 尺寸 / 像素数 | 3840×2160 / 8,294,400 |
| RGB MAE（8-bit channel 均值，int16-diff f64） | **0.7155383551954733**（报告 f32 均值 **0.7155383825302124**） |
| RGBA MAE | 0.5366537663966049 |
| per-channel MAE R / G / B / A | 0.7354945505401235 / 0.7355054012345679 / 0.6756151138117283 / 0.0 |
| RGB MSE（8-bit） | 9.100302051183128 |
| PSNR RGB | **38.54024553493514 dB**（→38.540246） |
| max \|ΔRGB\| | **30**（3 px 云带 >16 已清零，见 §3.4） |
| RGB 差异像素 / 占比 | **728,920 / 8.788097993827162 %** |
| RGBA 差异像素 / alpha-only diff | 728,920 / 0 |
| pixel-max-channel diff 百分位 p50/p90/p99/p99.9/max | 0 / 0 / 18 / 25 / 30 |
| 全帧 pixel-max-channel >0/>1/>3/>7/>15/>31/>63/>127 | 728,920 / 663,963 / 566,999 / 403,287 / 137,661 / 0 / 0 / 0 |
| 全帧 pixel-max-channel **>16 / >64** | **115,458 / 0** |
| 全图 RGB 绝对误差和 | **17,804,884**（R709 17,805,196，−312） |
| 差异 bbox（inclusive x0,y0,x1,y1） | [83, 176, 3799, 2001] |
| 有差异的行 / 列 | 468 / 2,786 |
| 240 px tile 有差异 | 47 / 144 |

Band / HUD 复核（全宽 3840；误差份额 = 该带 RGB 绝对差之和 / 全图绝对差 **17,804,884**）：

| 带（y 范围） | RGB MAE | 全局误差份额 | 差异 px | >16 px | band max |
|---|---:|---:|---:|---:|---:|
| y0–240 | 0.000000723 | 0.000011 % | 2 | 0 | 1 |
| y240–480 | 4.170853226 | 64.766358 % | 370,777 | 90,485 | 30 |
| y480–720（云带） | 2.260697338 | 35.104840 % | 348,307 | 24,973 | 27 |
| **y720–960** | **0.008286675** | **0.128678 %** | **9,814** | **0** | **4** |
| **y960–1200**（车区） | **0.000001085** | **0.000017 %** | **3** | **0** | **1** |
| y1200–1440 | 0.000002532 | 0.000039 % | 7 | 0 | 1 |
| y1440–1680 | 0.000000362 | 0.000006 % | 1 | 0 | 1 |
| y1680–1920 | 0.000002170 | 0.000034 % | 6 | 0 | 1 |
| y1920–2160 | 0.000001085 | 0.000017 % | 3 | 0 | 1 |
| **HUD 框 y1680–2160 × x0–480** | **0.000000** | **0.000 %** | **0** | 0 | — |

- **天空带 = 99.871198 % 份额**（y240–480 64.766358 % + y480–720 35.104840 %），全帧 >16 全在此；
  全帧 >64 = 0。
- **非云（y∉[240,720)）**：diff **9,836 px**、绝对差和 22,933、份额 0.128802 %、max **4**、
  >4 **0**、>8 **0**、>16 **0**；直方图 **1→8,373、2→909、3→301、4→253**（合计 9,836）。
- y720–960：diff 9,814、mean 0.008286675、>16 0、max 4（与 R709 相同）。
- y960–1200：diff **3**、mean 0.000001085、max 1（与 R709 相同）。
- HUD 框 **0 diff**（R704 起保持）。
- 与 R709 逐像素（非云）：R711 的 mirror viewport 修复让 21 个旧 mirror px 消失、owner 789 新 23 px
  出现且旧 mirror 剩 786 的 1 px（9,857→9,859）；R713 让 owner 789 的 23 px 全部清零
  （9,859→9,836）；净 −21。R713 同时清除 3 个云带 >16 px（全帧 max 33→2、>16 3→0），
  云带 diff 从 119,871 变 119,840。

### 1.1 same-run 云 ablation 的 R715 数字

`r715_final_cloud_4k.png`（sha256 `fa6667bf…`，= R713 final）在 trace 级把 per-run 云层替换为
same-run oracle 覆盖（`NFS4_CAPTURED_CLOUD_TICK451=1`；cloud trace 826 draws /
30,150 v / 10,050 tris，base/gate 是 883 draws）。它**不是**正式 present 门槛口径，
只用于隔离非云残差。

| 指标 | 值 |
|---|---:|
| RGB MAE（f64 / 报告 f32） | 0.008025696051954733 / 0.008025696501135826 |
| RGBA MAE | 0.006019272038966049 |
| PSNR RGB | 69.08458495471747 dB |
| MSE RGB | 0.008028268068415638 |
| max \|ΔRGB\| / >16 | 2 / 0 |
| 差异像素 / 占比 | 119,886 / 1.445384837962963 % |
| 绝对误差和 | 199,705 |
| 非云 diff / hist | **46**；1→45、2→1（max 2、>4 0、>16 0） |
| 非云绝对误差和 / 份额 | 51 / 0.025538 % |
| 非云 band | y0–240 2；y720–960 24；y960–1200 3；y1200–1440 7；y1440–1680 1；y1680–1920 6；y1920–2160 3 |
| 云带（y240–720）diff | 119,840（y240–480 80,387 + y480–720 39,453） |

## 2. 修复链 R710 → R715

六轮全部来自 RDC / RenderDoc DebugPixel / shader-debug / 反汇编 / 内存数值对齐，**没有用 oracle
图反推参数**。详见各轮报告：`build/recon/round710/s4_frag710_REPORT.md`、
`round711/s4_mirror711_REPORT.md`、`round712/s4_mip712_REPORT.md`、
`round713/s4_shaderdbg713_REPORT.md`、`round714/s4_round46_REPORT.md`、
`round715/s4_resolve715_REPORT.md`。

### 2.1 R710（base `72ea2cc3`，无 commit）：fragment / pipeline 候选逐项排除

R709 基线在 R710 复跑为 **67 px**（hist 66/1）、cloud MAE 0.008038234897 / all 119,938 / max 33 /
>16 3；base 9,857 / 0.715550899506 / 728,972；gate 7/7 PASS、pending P208，PNG 与 R709 逐字节相同。
本轮把 lead 点名的 fragment/pipeline 候选**逐项实测排除**：

- retail fragment SPIR-V 与我们的 naga 输出：FMA 0 条、常量逐位同、实际执行路径（uv 除法 →
  textureSampleImplicitLod → `fragColor*texColor` → discard → fog FMix → gamma pow）操作数/顺序
  逐条对齐；`tint` 乘法、varying 打包/qualifier/接口镜像、composite 采样改 `textureLoad` 三个
  变体的 4K PNG 均**逐字节不变**。
- 8 个残余 owner 的 SRV level0 与我们的上传 **8/8 逐字节相同**（含 1040 的 8 级 mip）；
  LOD 表显示没有任何残余像素采 mip>0（全部放大或单 mip）。
- 所有被使用的顶点字段 10-word 逐位相同（唯一不同的是未使用 spec，flags&8=0）；oracle 常量块
  （flags/fog/gamma/density/fogColor）与我们的 push 逐位相同；`inUvRhw == f32(uvAffine*rhw)`
  100,000/100,000。
- 45 个非 mirror 残余 px 的 double 精确值都贴在 `k+0.5` 边界（0.015–0.047 /255），理想值
  4/5 和我们一致、1/5 和 oracle 一致 → 最后一位舍入问题，方向 **UNKNOWN**；22 个 mirror px
  （journal 快照）当时列为 UNKNOWN。

结论：没有可提交改动，worktree clean；45 px `.5`-boundary + 22 mirror UNKNOWN。

### 2.2 R711 `9f19c12b`（base `7390af75`；1 file）：mirror 快照 = 全帧 viewport + journal 全局 px

- **R708 的“oracle RDC 没有 mirror 几何”是误判**：oracle VB106 第 **29022..30150** 行
  （1128 v）就是我们的 trace 639..825（mirror 972 + bezel 48 + start-light 108），逐顶点
  z/rhw/color/uvAffine/uvRhw **1128/1128 bit-exact**、顺序一致；oracle 只是把 182 个 journal
  draw 合并成 46 个 draw（ev1109..1208）+ 4 个（ev1214/1227/1229/1232）。
- 22 px 根因：R320 起 `set_logical_rect(1380,14,865,297)` 把 mirror 快照做成“子 viewport +
  局部坐标”。oracle 的 **972/972** mirror 顶点 NDC = `f32(2·global_px/3840 − 1)`；局部参数化
  **0/972** 匹配；journal 全帧只有 **1 个** `SetLogicalRect`（event 0，整帧）。`(1380,14,865,297)`
  只是 draw 7210 几何的包围盒，不是 viewport。
- **修**（`crates/nfs4-engine/src/lib.rs::draw_retail_hud_mirror`）：删 `set_logical_rect` 及
  pass 0/1 切换，1080p→4K 全程当前 logical rect（4K 全帧 0,0,3840,2160）；顶点 x/y 直接
  `journal_px * k`（不再减 mvx/mvy）。
- 结果：**21/22 fixed**，但 owner **789**（journal 7360，slot_0185 128²，LOD≈2.39）新冒 **23 px**
  （|Δ|1–2，our≤oracle），净 67→**69**（hist 67/2），base 9,857→9,859；gate 仍 7/7 PASS、pending P208。
  gate 覆盖变好：mirror 顶点进入 full-viewport shader-NDC 判据，P327 `shader_ndc_x_exact`
  18,921→**19,665**（+744）、P448 60→**84**，全 PASS。
- 789 的 23 px 不是 mip 内容：我们上传的 128² 全部 8 级 mip 与 oracle SRV 1040 m0..m7 **8/8
  逐字节相同**。

### 2.3 R712（base `9f19c12b`，无 commit）：owner 789 的 oracle DebugPixel

- RenderDoc `DebugPixel(1971,71, sample=0)` 对 oracle **ev1170**（= 我们 draw 789，journal 7360）
  取到真实 fragment 中间量（3 px）：interp `fragUvRhw` / affine / color、`uv = uv_rhw/rhw`、
  `texColor`、`outColor`；oracle 的 outColor 与 PixelHistory shaderOut 逐位一致。
- oracle ev1170 sampler = aniso 16x / linear / linear-mipmap / CLAMP / bias0 / min0 / max16，与
  我们 default sampler 及只读 drawlist flags(7 → bit4 CLAMP) 一致；push constants（flags=36、
  fog=exp、density 1/255、gamma 0.982876718、fogColor=(150,150,200)）数值同；alphaTestFunc 差异
  被 flags&2=0 屏蔽。顶点和 viewport 逐 bit 同；MSAA 8x、sampleShading=0 同。
- 修正 R711 的 coverage 说法：**22/23 px 是 8/8 全覆盖**，只有 `(1971,71)` 是 **6/8**（oracle
  final 196 = (6×193+2×205)/8）。
- 排除：mip 内容、sampler state、LOD bias、分支/select 的 SPIR-V 形状（改回 retail 同型 if 后
  4K PNG 逐字节同）。ours 侧 capture 两次尝试均未产出 `.rdc` → 我们的 uv/texColor 中间值未知，
  根因 **UNKNOWN（partial）**；线索是 fragment 采样结果小一个 ULP/LSB 级差。

### 2.4 R713 `3527404c`（base `9f19c12b`；2 files +28/−6）：TwoSum 低项被 NV 重结合

- 临时 storage-buffer shader debug 逐级闭环（全部已撤，diff 留档）：修前 FS 的 `uv` / `texColor`
  与 oracle DebugPixel 有 ~5e-5 / ~0.002 的差；反算重心权重指向**顶点 clip 坐标不同**——
  draw 789 的 v0 `ndc_y` 差 1 ULP（`0xbf6ebd83` vs oracle `0xbf6ebd82`）。
- GPU 上实测 `ndc_from_px`：`a-(d-(d-a))` 的 TwoSum 低项 `e` 被 NVIDIA 重结合为 **0**
  （IEEE f32 应为 `4.5776367e-5`），导致 `r0 + (f+e)/extent` 停在 `0xbf6ebd83`。受影响顶点轴约
  1.1%（57425/58082 与 oracle 匹配，intended 58082/58082）。
- **修**：`thrash.wgsl` 的 `Push` 把 flags 后的隐式 padding（**offset 84**）命名为
  `one: f32`，`ndc_from_px(px, extent, one)` 中 `b=(d-a)*one`、`e=(a-fma(-b,one,d))+
  fma(-b,one,-extent)`（运行时 `one` 阻止 NV 代数重组，显式 fma 阻止 `*one` 再被 FMA 收缩）；
  `renderer.rs::draw_range` 在 uniform `data[84..88]` 写 **1.0f32**（`fog_depth` 仍在 88，
  `UNIFORM_DATA_SIZE=96` 不变）。无 ABI/顶点格式/公共 API 改动。
- 结果：**69→46**（hist 45/1）；cloud MAE **0.008025697** / all 119,886 / **max 2 / >16 0**；
  base **9,836** / **0.715538383**；owner 789 23 px 23/23 与 oracle 相等；3 个云带 >16 px
  （(175,444),(171,446),(185,452)）也一并清零（全帧 max 33→2）。
- debug 版修后 FS vs oracle DebugPixel：texColor **3/3 逐 bit 相同**，uv 2/3 逐 bit +1 px
  差 1 ULP；outColor 9/23 逐 bit 相同、其余 1–2 ULP（仅 B 通道为主）→ 后段 ULP 残差当时不影响
  23 px 的最终值；**这批 outColor 1–5 ULP 残差就是 R714/R715 追的 46 px 的线头**。
- gate 仍 7/7 numeric+raw PASS、pending [P208]、`ready=false` / `PARTIAL_NOT_READY`。

### 2.5 R714/R715（base `3527404c` / `5a9583ad`，无 commit）：46 px 逐值 + 逐 sample 归因

两轮都只有临时 debug 插桩（已撤），PNG 与 R713 final **逐字节相同**（cloud `fa6667bf…`、
base `58c51182…`），数字不变 46 / 0.008025697 / 119,886 / max 2 / 0 与 base 9,836 /
0.715538383。结论见 §3；没有可提交代码。

## 3. 残余（必须一起读）

### 3.1 余下 46 px（same-run cloud ablation 的非云残差）

R714 重新用“三个顶点位型 key 在 oracle VB106 找交集”映射 owner→oracle event，并用 wildcard
debug 订正 6 px 的 z-only owner（369×2、386×2、825×2 的候选 fragment 在 shader 里被 **discard**；
真正最后写 outColor 的是 36×2、385×2、251×2）。**订正后的 owner 计数**：

| owner | 46 px 中 | 说明 |
|---|---:|---|
| 36 | **19** | pano/sky 场景 quad（含 wildcard 2） |
| 251 | **15** | ZR02（含 wildcard 2） |
| 385 | **2** | wildcard 订正新增 |
| 248 | **4** | SHDH |
| 37 | **2** | pano sky quad |
| 786 | **1** | mirror 快照 scene quad |
| 583 | **1** | tex231 32² |
| 372 | **1** | TRE1 18v |
| 247 | **1** | RCS1 48v |
| **合计** | **46** | 19+15+2+4+2+1+1+1+1 |

（R713 报告的 z-only owner 分布为 36:17、251:13、248:4、37:2、369:2、825:2、386:2、786:1、583:1、
372:1、247:1；R714 的订正只改了 6 px 的归属，总数不变 46。）

R714 用像素表 storage-buffer shader debug（我们 GPU 的 f32 outColor，40 px 真正产出 outColor）
对 oracle DebugPixel 逐值比较：**texColor 40/40 逐 bit 相同**，uv **20/40** 逐 bit 相同（其余
1 ULP，是 DebugPixel 软件插值噪声），outColor **12/40** 逐 bit 相同、其余 **1–5 ULP**
（7×1、8×2、11×3、1×4、1×5，max 5）。没有第二个像 R713 那种 5e-5 级的公式/顺序错误。

**opaque（alpha==1）20 px：全部贴 `k+0.5` 边界。** 这 20 px（786×1、583×1、247×1、248×4、251×13）
的不同通道 `outColor×255` 距 `k+0.5` 仅 **0.0010 … 0.0554 /255**（median 0.0305）：
`0.0010, 0.0088, 0.0129, 0.0166, 0.0210, 0.0244, 0.0244, 0.0283, 0.0283, 0.0286, 0.0325,
0.0359, 0.0364, 0.0398, 0.0398, 0.0400, 0.0442, 0.0459, 0.0520, 0.0554`。
其中 15 px `round(outColor×255)==our PNG`，4 px 等于 oracle PNG，**5 px 两边都不是**；R714 把这
5 px 列为“outColor 到最终 8-bit 的固定功能链”未闭合项 → R715 闭合，见 §3.2。

### 3.2 R715：5 px 的写回 = MSAA sample 的 UNORM8 写入 12-bit 截断（oracle 同规则）

R715 三组探针（全已撤）：主 pass resolve 后 / overlay composite 前的 swapchain 回读；overlay
layer2 回读；compute `textureLoad` 直接读 8× MSAA colour attachment 的 8 个 raw sample。

- 5 px：`(3185,1166)` owner 248 → (29,28,39)；`(3707,1415)` owner 251 → (27,29,53)；
  `(1068,1858)` → (38,40,69)；`(1447,1907)` → (35,38,63)；`(2076,2001)` → (32,35,61)。
  **resolve 已完成、composite 之前它们就已经等于我们的 PNG**（= floor 方向）；layer2 在这 5 px
  全 `(0,0,0,0)`，composite discard，**不是 resolve，不是 overlay composite**。
- 8× MSAA 的 **8 个 raw sample 两两 bit 相同、且已是 8-bit 值**（例 `0x3e1c9c9d` = 0.152941182
  = 39/255）。resolve 只是对 8 个相同样本取均值，无信息损失；结合 R714 coverage（8/8 全覆盖、
  最小 barycentric 0.05–0.19），不是 coverage/边缘。
- 对 20 个 opaque px 的**全部 60 个通道值**实测：

  ```
  stored = floor( floor(f * 4096) * 255 / 4096 + 0.5 )        （f = outColor f32）
  ```

  **60/60 命中**；其中 |f·255 − (.5 边界)|<0.06 的 25 个通道，简单 `round(f*255)` 错 **6 个**
  （正好是 5 px 的 6 个通道），12-bit 模型错 **0**。即硬件写回把 f32 先按 **1/4096 网格向零截断**
  再四舍五入到 8 bit。5 px 全部是 `floor(f·4096)` 比所需 `q*` 少 1–5 格，**即 outColor 只差
  1–5 ULP**。
- **oracle 也是同一套 12-bit 截断**（probe4 反证）：把 opaque 输出在 shader 里改成
  `floor(clamp(rgb)*255+0.5)/255`（“正确 round”）后 **1,189,198 px** 变了 1–2 级，非云残差
  **46 → 1,060,778**。所以 oracle PNG 用的同样是 12-bit 截断写回，**不能靠“改舍入”来修**；我们原来
  的写回是对的（实验已撤）。
- `NFS4_DBG_NOBLEND=1` 关 scene blend 后 5 px 值不变（仍 39/53/69/63/61）→ 不是 blend factor。
- 中间量（p6 扩展 debug vs oracle DebugPixel，5 px）：visibility(exp fog) **5/5 bit 同**；
  `1/max(gamma,0.25)` exponent **5/5 bit 同**；`prefog = t.rgb*c.rgb` 2/5 bit 同、另 3 个差 1 ULP；
  `prepow=mix(fog,prefog,vis)` 差 1–3 ULP；out 差 2–5 ULP。试了 8 种 mix 展开都不能对全部
  15 个 (px,ch) 的 oracle DebugPixel prepow bit 一致（最接近 12/15）→ **oracle DebugPixel 的
  FMix 语义本身不是硬件精确复现**，不能把它当逐位准星（R714 也已注意）。
- **状态**：5 px 的“写回规则/归属”已闭（MSAA sample UNORM8 写回的 12-bit 截断，60/60；oracle
  同规则）；**仍未闭**的是为什么我们的 outColor 与 oracle（硬件）差 **1–5 ULP**（fog mix 的
  FMA 收缩/操作数顺序、pow 输入位等，fog/gamma/prepow 链）。下一步唯一方向 = 让 shader 算术与
  retail vulkana SPIR-V 的 driver 生成**指令级（SASS）对齐**；本轮不可及 → **UNKNOWN / partial**。
  **不改任何参数**、不写“硬件 blend rounding 不可消除”。

### 3.3 云带：全帧 >16 = 0，max 2；R707 的 3 个 MSAA tie px 已清零

R707 引入的 3 个云带 >16 px（(175,444) d33、(171,446) d32、owner 535；(185,452) d31、
owner 437）是 R713 的 NDC 修正带来的额外收益：3 px 现在 diff 0，全帧 max 33→2、>16 3→0。
R713 之后全帧只剩 ≤2 级差（119,886 px，全在 46 个非云 + 云带 per-run 差异里）。云带（y240–720）
diff 119,840（R715 ablation），99.87 % 误差份额；这些是 per-run 云输入，不是当前 noncloud 残差。

### 3.4 P208 与 gate

- canonical default / w2880：P208 仍 `UNTRACKED_NOT_COMPARED`（best overlap 5/106、
  counts_equal=false），numeric+raw PASS **7/7**（P207,P327,P328,P447,P448,P537,P538），
  pending **[P208]**、raw-bit pending **[]**、`missing_in_scope_pipelines=[]`、
  `out_of_scope_pipelines=[P551]`、**`ready=false` / `PARTIAL_NOT_READY`**。
- R711 起 mirror 顶点进入 full-viewport shader-NDC 判据：P327 shader_ndc_x_exact
  **19,665**（R709 18,921，+744）、P448 **84**（R709 60，+24），全 PASS、fullviewport exact
  rate 1.0；R713/R715 gate 与 R711 的 numeric/raw PASS 集合逐项相同（只 inputs 路径/pipeline
  hash 变）；R715 gate 工件 `build/recon/round715/r715_final_gate.json`。
- run8（无 K、无 rival_extra_parts）：numeric 8/8、raw PASS 7、raw pending **[P208]**
  （317/318），未因 R710–R715 改变。
- R708 起 gate 新增 shader-semantics NDC 硬判据（`shader_ndc_reference_exact`），R711 覆盖到
  mirror，R713 后仍全 PASS；**不放宽任何阈值**。

## 4. 来源 / 工件 / sha256

| 工件（相对 repo root，`build/` 为 gitignored） | 大小 | sha256 |
|---|---:|---|
| **R715 base 4K PNG** `build/recon/round715/r715_final_base_4k.png` | 3,669,998 B | `58c511821a2c7332e37a8e21f6fb75388e38af8fa9466b16b9bc3215df7b0261` |
| **R715 cloud ablation 4K PNG** `build/recon/round715/r715_final_cloud_4k.png` | 3,665,582 B | `fa6667bf4a0a7dbbef1ac493e9fbc9b1766ce480fdcf114d5f727270ae94bb98` |
| R715 gate JSON `build/recon/round715/r715_final_gate.json` | 88,205 B | `ad5ac2a2285b577754535549be832cb6656c81c4acb4317d07eba58ada5b70fa` |
| R715 base trace `r715_final_base_trace.bin`（883 draws / 30,150 v / 10,050 tris） | 1,070,760 B | `eb72dc0ac5cb2c4f6d82379aae77cdbb1e88e41b697e0a5eed19ab0262295ca2` |
| R715 cloud trace `r715_final_cloud_trace.bin`（826 draws / 30,150 v / 10,050 tris） | 1,063,920 B | `20443179682fb3a243845d5513bfdc3ea4f9e2a125ac4bdc889d809bbc8ab3cd` |
| R715 gate trace `r715_final_gate_trace.bin` | 1,070,760 B | `7913a8cc0325f4f658cbc09250bd8f518b00deaef85bc4dfa8324007c7561bc6` |
| R715 state `r715_final_base_state.json`（sim_tick 451） | 185 B | `adef8ef91d98eb31f61abe032eca7cda1b5da1ddbdb90a87c229d33dcac2e553` |
| **R716 read-only stats** `build/recon/round716/s5_docs715_stats.json`（33/33 checks） | 19,225 B | `f96ce7ae94a565efd7a792f9a1525559cbac1a035d6d1c81637105667d32f8a6` |
| R716 stats script `build/recon/round716/s5_docs715_stats.py` | 11,032 B | `1c892dbeb9d5ae15ae3b5797b7f7878fbfb03e67b4c21a31dd24df11a427281d` |
| R715 gate eval log `r715_final_gate_eval.log` | 1,271 B | `b339cbc86e71db9cdee4bcd3b0f2ccd59f9b728ca28340f6328e612cc14dbabd` |
| oracle PNG `build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png` | 5,268,624 B | `5a48141e7cd33c00a641008b871e2ab6a562d541c9c5f2c089f4ad067fb34f91` |
| R713 final PNG（= R715，历史） `build/recon/round713/r713_final_{base,cloud}_4k.png` | 同上 | 同上 |
| R709 base / cloud PNG（历史） `build/recon/round709/r709_final_{base,cloud}_4k.png` | 3,669,992 / 3,665,578 B | `659627ff…` / `9f9ae49b…` |
| R704 base PNG（历史） `build/recon/round704/r704_final_4k.png` | 3,670,104 B | `c4d49db4…` |

- oracle 来源：`build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png`（tick451 retail
  present；由 R505 `same_run.rdc` / `verify.json` 的 same-run 证据确定）。
- **R715 final run 状态**：`r715_final_base_state.json` 是 `sim_tick 451`（lap 1/2、position 8、
  countdown 0.953125 s、best 93.1875 s；gate/cloud state 同）。4K 用
  `configs/state_bridge_grid.yaml`、3840×2160、`--frames 2`。
- 报告：`build/recon/round710/s4_frag710_REPORT.md`、
  `round711/s4_mirror711_REPORT.md`、`round712/s4_mip712_REPORT.md`、
  `round713/s4_shaderdbg713_REPORT.md`、`round714/s4_round46_REPORT.md`、
  `round715/s4_resolve715_REPORT.md`；handoff：[ROUND710](HANDOFF_2026-12-21_ROUND710.md) /
  [ROUND711](HANDOFF_2026-12-21_ROUND711.md) / [ROUND712](HANDOFF_2026-12-21_ROUND712.md) /
  [ROUND713](HANDOFF_2026-12-21_ROUND713.md) / [ROUND714](HANDOFF_2026-12-21_ROUND714.md)。

## 5. 复现命令

```bash
# cwd = D:/GitHub/nfs4
# R715 4K present（worktree binary；脚本不跑 cargo；R713/R715 PNG 逐字节相同）
python build/recon/round715/r715_run.py final cloud
python build/recon/round715/r715_run.py final base
python build/recon/round715/r715_run.py final gate

# R716 只读全量复核（R715 base/cloud vs oracle；33/33 checks）
python build/recon/round716/s5_docs715_stats.py

# gate（960x540；canonical env）→ 工具见 R715 eval log
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round715/r715_final_gate_trace.bin \
  --v4-vb build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin \
  --meta build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl \
  --out-json <out.json>
```

- 不使用任何 reference image 调参；R710–R715 未改 compare 工具阈值或 raw 判据
  （R708 只新增 shader-semantics NDC 硬判据，R711 只把 mirror 覆盖进该判据，不放宽任何已有判据）。
  R716 s5-docs 未改文档之外的 tracked 文件。
- 旧的 R709 / R704 数字只对应历史 PNG，保留为历史对照；本页的 R715 数字来自
  `s5_docs715_stats.json` 的只读重算和 R710–R715 报告。

## 6. 与「数据级 gate 7/7 raw PASS」的关系

- **数据级 gate（R715，`build/recon/round715/r715_final_gate.json`）**：
  `numeric_pass_pipelines` = **P207,P327,P328,P447,P448,P537,P538**（7 条）；
  `raw_bit_pass_pipelines` = 同一组 7 条；`pending_pipelines` = **[P208]**；
  `raw_bit_pending_pipelines` = **[]**；`missing_in_scope_pipelines` = `[]`；
  `out_of_scope_pipelines` = `[P551]`；**`ready=false`，`status=stage4_v4_gate PARTIAL_NOT_READY`**。
  committed `docs/data/round678_canonical_gate_result.json` 仍是 R693 gatespec693 工件
  （`0f745396…`），未被 R710–R716 重跑/刷新；gate 由内存派生的数值字段/管线原始位比较得出，
  **不读任何 PNG，没有 MAE/SSIM/PSNR 判据**。
- **R708 起的 shader-semantics NDC 判据**（`shader_ndc_reference_exact`，f32 NDC 对 double 参考）
  仍全 PASS；R711 后 mirror 顶点也在 full-viewport 判据内（P327 19,665、P448 84），R713 的
  `Push.one`/fma 修复不改判据。
- **不能读成**：
  - “7/7 raw PASS” = 7 条被评的 in-scope pipeline 的 numeric 与 raw-bit 均 PASS；不是 8 条，
    因为 **P208 仍是 `UNTRACKED_NOT_COMPARED`**（numeric pending `[P208]`），
    `ready=false` 不因 present 数字改善而变 true；
  - “present MAE 0.71553838 < 某阈值所以 PASS” —— **没有 MAE 门槛**；R710–R715 的每一步都是
    RDC / DebugPixel / shader-debug / 位型决定的，不是用像素指标选参数；
  - “非云 >16 = 0 / max 2” ≠ “present 0 差异”：非云还有 9,836 个 ≤4 级 diff px（其中 8,373 个
    diff=1），cloud ablation 下仍有 **46 px**（45×1 + 1×2，全是 outColor 1–5 ULP 的 `.5` 边界）；
  - “R715 的 5 px 已闭” ≠ “46 px 已清零”：5 px 只是**写回规则**的归属闭合（12-bit 截断），
    46 px 的 outColor 1–5 ULP 差别仍未对齐 → **UNKNOWN / partial**；
  - “legacy `scripts/check_stage4_dense.sh --mode target` 打印 PASS” ≠ 现代 `ready=true`；
    `ready=true` 要求所有 in-scope THRASH pipeline（含 P207、P208、P327、P328、P447、P448、
    P537、P538）都 present 且 numeric PASS 且 raw-bit PASS。当前 P208 未比较，所以仍是
    `PARTIAL_NOT_READY`。
- 因此本基准只是把 **tick451 present (B) 的 report-only 参考数字** 固定为 canonical overlay +
  R710–R715 修复后的版本（base f64 0.715538355195 / 报告 f32 0.715538382530）；数据级验收
  口径不变，gate 阈值/配对/raw 判据未动（R708 新增判据，R711 覆盖 mirror）。

## 7. 相关文档

- [STAGE4_FINAL.md](STAGE4_FINAL.md) §5（present 段；Round 716 / R713-R715 基准）
- [STAGE4_STATUS.md](STAGE4_STATUS.md) §4（present / 参考图报告）
- [STAGE5_FINAL.md](STAGE5_FINAL.md) §1.5（同 HEAD present；Round 716 / R713-R715 基准）
- [PHASE_STATUS.md](PHASE_STATUS.md)（阶段 5 数字索引）
- [ROUND709 交接](HANDOFF_2026-12-21_ROUND709.md)、[ROUND710](HANDOFF_2026-12-21_ROUND710.md)、
  [ROUND711](HANDOFF_2026-12-21_ROUND711.md)、[ROUND712](HANDOFF_2026-12-21_ROUND712.md)、
  [ROUND713](HANDOFF_2026-12-21_ROUND713.md)、[ROUND714](HANDOFF_2026-12-21_ROUND714.md)
- Round 715 resolve 报告：`build/recon/round715/s4_resolve715_REPORT.md`
- Round 714 46 px 报告：`build/recon/round714/s4_round46_REPORT.md`
- Round 713 shader-debug 报告：`build/recon/round713/s4_shaderdbg713_REPORT.md`
- Round 712 mip/oracle DebugPixel 报告：`build/recon/round712/s4_mip712_REPORT.md`
- Round 711 mirror 报告：`build/recon/round711/s4_mirror711_REPORT.md`
- Round 710 fragment 报告：`build/recon/round710/s4_frag710_REPORT.md`
- Round 710 s5 文档报告（R709 基准，历史）：`build/recon/round710/s5_docs709_REPORT.md`
- Round 716 s5 文档报告：`build/recon/round716/s5_docs716_REPORT.md`
