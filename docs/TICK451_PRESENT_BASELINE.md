# tick451 present (B) canonical-overlay 基准（Round 709，R706–R709 修复后）

**定位（先读）**：本页记录的是 **present (B)**——`truedefault tick451 4K engine 截图` 对
`tick451 retail present PNG (same_run_4k.png)` 的**报告级像素基准**（report-only）。
它**不是**阶段 4/5 gate 通过，**不参与**任何 gate 判定，**不设 MAE/PSNR 门槛**，也没有用
oracle 图反推或调节任何参数、shader、默认值。数据级验收仍以
[STAGE4_FINAL.md](STAGE4_FINAL.md) / [STAGE4_STATUS.md](STAGE4_STATUS.md) 的 tick451 内存
数值 gate 为准；两者是**先后报告关系**，不是互相替代关系（见 §7）。

Round 710（s5-docs）把本页从 R704 基准更新到 **R709 基准**。四次修复依次是：
**R706 `99c44949`**（composite discard / 预乘透视 UV / fog FMix / gl_Position.w=1）、
**R707 `5123b90d`**（NDC TwoSum+FMA 补偿 + fog_density 精确 1/255）、
**R708 `cade9d11`**（gate 增加 shader-semantics NDC 硬判据；只改 gate 工具，4K PNG 不变）、
**R709 `052876b4`**（rival-206 UV 链 x87 扩展精度 → f64 中间量；slot11 阴影 strip UV 按反汇编重写）。
父提交依次为 `1991d729` / `da8a6f16` / `f01dc86e` / `c9c66dd3`；本页文档 commit 的 base 是
**`72ea2cc3`**（R709 handoff docs），worktree `build/tmp/wt_g710_docs`（branch `g710-s5-docs`）。
R710 s5-docs **只改文档**：读 R706–R709 报告与已落盘工件，并用
`build/recon/round710/s5_docs709_stats.py` 对 R709 PNG 做只读全量复核
（**38/38 contract checks**）。**未改 engine/config/gate 阈值，未跑 cargo，未按参考图调参。**

## 0. TL;DR

### 0.1 base 4K（per-run 云，无 ablation）

| 项 | R704（`8c588004`） | R706（`99c44949`） | R707（`5123b90d`） | R709（`052876b4`） |
|---|---:|---:|---:|---:|
| 非云（y∉[240,720)）diff px | 12,466 | 10,550 | 9,858 | **9,857** |
| 非云 hist 1/2/3/4/5/6 | 10,984/918/303/253/3/5 | — | 8,395/909/301/253/0/0 | **8,394/909/301/253/0/0** |
| 全帧 diff px | 732,217 | 729,753 | 728,973 | **728,972** |
| RGB MAE（报告值） | 0.715688738（f64）/ 0.715688770（f32） | **0.715576453** | **0.715550900** | **0.715550899506**（f32 逐元素均值；f64 重算 0.715550893776） |
| 全帧 max \|ΔRGB\| | 30 | 30 | 33 | **33** |
| 全帧 >16 | 115,460 | — | 115,461 | **115,461**（全在云带；非云 >16 = 0） |

### 0.2 same-run 云 ablation（把云层换成 same-run oracle 覆盖再比）

| 项 | R705 cloud 起点 | R706 | R707 | R708 | R709 |
|---|---:|---:|---:|---:|---:|
| 非云 diff px | 2,676 | 760 | 68 | 68 | **67** |
| 非云 hist 1/2/3/4/5/6 | 2,656/10/2/0/3/5 | 750/8/0/0/0/2 | 67/1/0/0/0/0 | 67/1 | **66/1**（max 2） |
| 全帧 diff px | 123,318 | 120,727 | 119,939 | 119,939 | **119,938** |
| RGB MAE | 0.008183192 | 0.008064156 | 0.008038275 | 0.008038275 | **0.008038234897**（报告 f32；f64 重算 0.008038234632） |
| 全帧 max / >16 | 6 / 0 | 6 / 0 | 33 / 3 | 33 / 3 | **33 / 3**（3 px 全在云带） |

- R708 只改 gate 工具，4K PNG 与 R707 **逐字节相同**（sha 相同）。
- R709 相对 R708：只有 `(1941,997)`（owner 397，d=1）变好；**无新坏像素**；云带 3 px 不变。
- 非云 >16 = 0（R706 起保持）；非云 diff 从 R704 的 12,466 降到 **9,857**（−2,609），
  但**不是 0 差异**、也不是“只剩云”。见 §3。

## 1. R709 基准数字（canonical B，4K，`--frames 2`）

数值由 `build/recon/round710/s5_docs709_stats.py` 对
`build/recon/round709/r709_final_base_4k.png` 与同一 oracle `same_run_4k.png` 只读重算
（`build/recon/round710/s5_docs709_stats.json`，**38/38 checks true**；口径与
`tools/memory_recon/stage4_present_compare.py` 相同）。`diagnostic_only=true`、
`stage4_report_eligible=false` 的 report-only 定位不变。

> 口径说明：R709 报告/commit 的 **0.715550899506** 是 float32 逐元素均值
> （`np.abs(E.astype(f32)-O.astype(f32)).mean()` = 0.7155508995056152）；本页只读脚本用
> int16 绝对差、float64 mean = **0.7155508937757201**（绝对误差和 17,805,196 ÷
> (3840·2160·3)）。两者差 5.7e-9，本文并列保留。PSNR 由 f64 MSE 9.100609648276748 得
> **38.54009874259569 dB**（→38.540099），比 R704 的 38.540124 略低（见下）。

| 指标 | 值（R709 base，per-run 云） |
|---|---:|
| 尺寸 / 像素数 | 3840×2160 / 8,294,400 |
| RGB MAE（8-bit channel 均值，int16-diff f64） | **0.7155508937757201**（报告 f32 均值 **0.7155508995056152**） |
| RGBA MAE | 0.5366631703317901 |
| per-channel MAE R / G / B / A | 0.735508174 / 0.735515649 / 0.675628858 / 0.0 |
| RGB MSE（8-bit） | 9.100609648276748 |
| PSNR RGB | **38.54009874259569 dB**（→38.540099） |
| max \|ΔRGB\| | **33**（3 px，全在云带，见 §3.3） |
| RGB 差异像素 / 占比 | **728,972 / 8.788724922839506 %** |
| RGBA 差异像素 / alpha-only diff | 728,972 / 0 |
| pixel-max-channel diff 百分位 p50/p90/p99/p99.9/max | 0 / 0 / 18 / 25 / 33 |
| 全帧 pixel-max-channel >0/>1/>3/>7/>15/>31/>63/>127 | 728,972 / 663,966 / 567,002 / 403,290 / 137,664 / 2 / 0 / 0 |
| 全帧 pixel-max-channel **>16 / >64** | **115,461 / 0** |
| 全图 RGB 绝对误差和 | **17,805,196**（R704 17,808,626，−3,430） |
| 差异 bbox（inclusive x0,y0,x1,y1） | [83, 95, 3799, 2001] |
| 有差异的行 / 列 | 480 / 2,789 |
| 240 px tile 有差异 | 49 / 144 |

**为什么 MAE 降了而 PSNR 略低**：R707 把 NDC 修对之后，原来的 760 px 残差修掉 693 px，
但云带 3 个 MSAA 8× 采样 tie 像素从 d=0 变成 d=33/32/31（§3.3），平方误差小幅增加
（MSE 9.1005576 → 9.1006096）；同时大量 ±1 小差消失（绝对误差和 −3,430）。两者并不矛盾：
本页只用 MAE/PSNR 做报告，没有拿它们当目标或门槛。非云 max 仍 ≤4。

Band / HUD 复核（全宽 3840；误差份额 = 该带 RGB 绝对差之和 / 全图绝对差 **17,805,196**）：

| 带（y 范围） | RGB MAE | 全局误差份额 | 差异 px | >16 px | band max |
|---|---:|---:|---:|---:|---:|
| y0–240 | 0.000010127 | 0.000 % | 23 | 0 | 1 |
| y240–480 | 4.170946542 | 64.767 % | 370,780 | 90,488 | 33 |
| y480–720（云带） | 2.260707465 | 35.104 % | 348,335 | 24,973 | 27 |
| **y720–960** | **0.008286675** | **0.129 %** | **9,814** | **0** | **4** |
| **y960–1200**（车区） | **0.000001085** | **0.000 %** | **3** | **0** | **1** |
| y1200–1440 | 0.000002532 | 0.000 % | 7 | 0 | 1 |
| y1440–1680 | 0.000000362 | 0.000 % | 1 | 0 | 1 |
| y1680–1920 | 0.000002170 | 0.000 % | 6 | 0 | 1 |
| y1920–2160 | 0.000001085 | 0.000 % | 3 | 0 | 1 |
| **HUD 框 y1680–2160 × x0–480** | **0.000000** | **0.000 %** | **0** | 0 | — |

- **天空带 = 99.871 % 份额**（y240–480 64.767 % + y480–720 35.104 %），全帧 >16 全在此；
  全帧 >64 = 0。
- **非云（y∉[240,720)）**：diff **9,857 px**、份额 0.129 %（abs sum 22,959）、max **4**、
  >4 **0**、>8 **0**、>16 **0**；直方图 **1→8,394、2→909、3→301、4→253**（合计 9,857）。
- y720–960：diff 9,814、mean 0.008286675、>16 0、max 4（R704：11,834 / 0.0090744 / max 6）。
- y960–1200：diff **3**、mean 0.000001085、max 1（R704：352 / 0.000141421 / max 6）。
- HUD 框 **0 diff**（R704 起保持）。
- 与 R704 逐像素（非云）：**2,619 px 从有差变为 0、10 px 从 0 变为有差**（其余 9,847 px
  两者都有差；R704 12,466 → R709 9,857 的净变化 = R706 −1,916、R707 −692、R709 −1。
  R706 的 −1,916 = fixed 1,965 / new 49；R707 的 −692 = fixed 693 / new 1
  （(3397,1349) 落在 owner 251 组）；R709 的 −1 = fixed 1 / new 0）。
- 与 R704 全帧：**3,288 px 从有差变为 0、43 px 从 0 变为有差**（其余 728,929 px 两者都有差）；
  云带变化由 per-run 云与 3 个 tie 像素解释。
- 历史对照（base，报告值）：R704 0.715688738 / 732,217 / 12,466；R706 0.715576453 /
  729,753 / 10,550；R707 0.715550900 / 728,973 / 9,858；R708 同 R707。

### 1.1 same-run 云 ablation 的 R709 数字

`r709_final_cloud_4k.png`（sha256 `9f9ae49b…`）在 trace 级把 per-run 云层替换为
same-run oracle 覆盖（`NFS4_CAPTURED_CLOUD_TICK451=1`；cloud trace 826 draws /
30,150 v / 10,050 tris，base/gate 是 883 draws）。它**不是**正式 present 门槛口径，
只用于隔离非云残差。

| 指标 | 值 |
|---|---:|
| RGB MAE（f64 / 报告 f32） | 0.008038234632201647 / 0.008038234896957874 |
| RGBA MAE | 0.006028675974151234 |
| PSNR RGB | 68.92129679847308 dB |
| max \|ΔRGB\| / >16 | 33 / 3（全在云带） |
| 差异像素 / 占比 | 119,938 / 1.4460117669753085 % |
| 绝对误差和 | 200,017 |
| 非云 diff / hist | **67**；1→66、2→1（max 2、>4 0、>16 0） |
| 非云 band | y0–240 23；y720–960 24；y960–1200 3；y1200–1440 7；y1440–1680 1；y1680–1920 6；y1920–2160 3 |
| 云带（y240–720）diff | 119,871（y240–480 80,390 + y480–720 39,481） |

## 2. 修复链 R706 → R709

四条修复全部来自 RDC / 反汇编 / 内存数值对齐，**没有用 oracle 图反推参数**。详见各轮报告：
`build/recon/round706/s4_rounding706_REPORT.md`、`round707/s4_res760_REPORT.md`、
`round708/s4_res68_REPORT.md`、`round709/s4_uvaffine709_REPORT.md`。

### 2.1 R706 `99c44949`（4 files +154/−16）：四个真因，非云 2,676 → 760

R706 用 RenderDoc 1.47 replay same-run oracle（`same_run.rdc`，tick451）取 pipeline /
blend / 采样器 / 顶点缓冲 / PixelHistory / 纹理，得到四个根因并全部修复
（worktree 报告 commit `4fcc6562` → master `99c44949`）：

1. **composite discard（−1,663 px）**：retail 的 overlay composite 用与场景/glow 同一个 thrash
   片元 shader（RDC pipeline 551 ↔ shader module 154/155），其最后有
   `if (a < 0.005 && r + g + b < 0.005) discard;`。旧专用 `overlay_composite.wgsl` 直接
   `textureSample` 没有该 discard，把 layer 里 `(1/255,0,0,0)` 的 glow 尾巴用
   ONE/ONE_MINUS_SRC_ALPHA 加上去 → R+1。修复后 2,676 → 1,013；owner 882 1,690 → 27。
2. **预乘透视 UV（−223 px）**：retail VS 输出 `gl_Position.w=1`，`inUvRhw = uv * rhw`
   线性插值，FS 再显式 `/ interpolatedRhw`；旧代码用硬件 perspective 插值 + `clip.w=1/rhw`，
   重算 `1/(1/rhw)` 差几个 ULP。修复后 1,013 → 790（HUD sprites owner 649/644/677 全部归零）。
3. **fog FMix 操作数顺序（24 修 / 10 新，净 −14）**：retail 先
   `visibility = FogVisibility(interpolatedRhw)`，再 `FMix(FogColor, finalColor.rgb, visibility)`；
   旧代码算 amount=`1−visibility` 再 `mix(rgb, fog_color, amount)`，在 .5 边界翻位。
   修复后 790 → 776。
4. **gl_Position.w = 1（55 修 / 39 新，净 −16）**：retail VS `w` 恒 1；旧代码保留 `w=1/rhw`，
   rasterizer 透视除法 `(ndc*w)/w` 不总能回到 ndc（1 ULP），扰动平面方程插值。修为正 rhw
   用 w=1（负 rhw 保留旧的近平面约定）。修复后 776 → **760**。

效果：same-run cloud 非云 2,676 → 760，MAE 0.008183192 → 0.008064156，全帧 123,318 → 120,727；
base 非云 12,466 → 10,550，base MAE 0.715688765 → 0.715576453，base 全帧 732,217 → 729,753。
R706 留下 760 px（未闭环）；另新增 `crates/nfs4/src/rdcap.rs` 的 RenderDoc 抓帧钩子
（`NFS4_RENDERDOC_TRIGGER_FRAME`，默认 inert）和 4 个 shader 修改 — 全部在 R706 提交内。

### 2.2 R707 `5123b90d`（2 files +31/−3）：NDC 双重舍入 + fog_density 1 ULP，760 → 68

- **NDC 重建（756 → 68）**：RDC vertex buffer ResourceId 106 的
  `inScreenPositionRhw.xy` 已经是 retail CPU 算好的 NDC；我们 VS 从 screen x/y 反算
  `f32(f32(x/W)*2−1)` 有 1–2 ULP 双重舍入（与 oracle NDC 逐位相同仅 2,097/30,042）。
  在 `thrash.wgsl` 新增 `ndc_from_px(px, extent)`：TwoSum 精确低项 + FMA 除法补偿，
  与 `f32(double 2*x/W − 1)` 逐位相同 **28,990/30,042**；非云 756 → 94（`(2x−W)/W` 中间态）
  → **68**（补偿后）。修复无新增残差。
- **fog_density 精确 1/255（760 → 756，−4 px）**：`configs/state_bridge_grid.yaml` 的
  `fog_density: 0.0039215686` 比 `1/255` 的 f32 0x3b808081 低 1 ULP；改成
  `0.003921568859368563`（= f32 0x3b808081），与 oracle 常量块一致。
- 结果：same-run cloud 非云 68，base 非云 9,858，base MAE 0.715550900，base 全帧 728,973，
  cloud 全帧 119,939。**云带 3 px >16 回归**（(175,444) d33、(171,446) d32、owner 535；
  (185,452) d31、owner 437）——NDC 修对后 MSAA 8× 采样 tie 翻 1/8（§3.3），未回退。
- R707 的 gate 缺口：P327/P328 的 raw-bit criterion 不含 x/y NDC，dense `x_ndc_exact`
  是 Python double 算的，所以 shader 的 1–2 ULP 误差此前 gate 全绿；R708 补上。

### 2.3 R708 `cade9d11`（1 file +64/−3，gate-only）：补 shader-semantics NDC 判据

- `tools/memory_recon/stage4_v4_gate.py`：`parse_actual_trace` 为每个顶点存
  **shader-semantics f32 NDC**（按 WGSL 操作顺序仿真 `ndc_from_px`：TwoSum 误差项 +
  `math.fma`；Python float32）与 full-viewport 标记；`full_candidate_stats.score_pairs`
  新增硬判据 `shader_ndc_reference_exact == fullviewport_matched`（对
  `f32(double 2*(x+vx)/w−1)` 的参考，非对 v4 oracle NDC）。新判据进入
  `failed_checks` / `numeric_gate_status`，self-test PASS。
- 结果：P328 5,415/5,415、P327 18,921/18,921、P447 1,536/1,536、P448 60/60、P537 102/102、
  P538 6/6 全 PASS；**反事实**：R707 之前的旧公式在 full-viewport 顶点上
  **27,104/29,178 FAIL**，说明该判据能抓住 R707 的盲点。
- gate 仍是 numeric+raw PASS **7/7**、pending **[P208]**、overall
  `stage4_v4_gate PARTIAL_NOT_READY`；4K PNG 与 R707 逐字节相同（68 px 不变）。
- 68 px 归因（R708；计数按 R707 owner map 复核）：22 px mirror 是 `retail_hud_mirror_data` 的
  journal 快照（182 draws / 1,084 v，vp=(1380,14,865,297)；RDC VB106 里 0/1,092 个 NDC 位型
  匹配，oracle 539 draws 里没有这组几何）→ **UNKNOWN**；其余 46 px 按 owner：
  36 17、251 13、248 4、37 2、369 2、825 2、386 2、583 1、372 1、247 1、397 1。
  多数 full-view 材质的顶点位型与 oracle 全同，其中 owner 397（rival slot-206 additive 834 v）
  513/834 个 `uvAffine` 差 1–3 ULP、owner 386（slot11 shadow strip 66 v）36/66 个差 1–2 ULP；
  825/583 是生成 HUD overlay。
- R708 更正了 R707 报告“36/37 是生成 solid quad”的说法：36/37 是普通场景 draw（tex274 /
  tex267，64²），6/6 顶点与 oracle ev36/ev38 完整相同（含 UV）。R708 报告把 owner 36 的残差
  写成 1 px（R707 / R709 与 R710 用 owner map 复核均为 17），并把 full-view 材质小计写成
  24 px；按 owner map 重算是 36 17 + 251 13 + 248 4 + 37 2 + 369 2 + 386 2 + 397 1 +
  372 1 + 247 1 = 43 px，加上 825 2 + 583 1 + mirror 22 = 68 px（与 R709 的 67 相比只差
  397 的 1 px）。R710 复核的直方图与 R707/R709 一致；§3.1 采用复核后的计数。

### 2.4 R709 `052876b4`（4 files +255/−24）：x87 UV 链 + 阴影 strip UV，非云 68 → 67

- **owner 397 = rival slot-206 的 additive 128² pass（834 v）**，backtrace 指到
  `Engine::draw_opponents`（`r.mesh206.batches` 的 `draw_indices(first206, &kept)`）。
  根因是 raw UV 的生成链在 retail 里用 **x87 扩展精度累计、每个值只存一次 f32**，而旧 Rust
  每一步都四舍五入到 f32：`sub_54B9E0` 3×3 矩阵乘（`a[1]*b[3] + a[0]*b[0] + a[2]*b[6]`，
  左结合）、`sub_54BB10` 法线列点积（`((n0*E[k][0] + n1*E[k][1]) + n2*E[k][2])`）、
  `sub_4F09D0` 抛物线（`fsqrt` / `fdiv` / `*0.707106` 后 `i*z*v7 + 0.5`）。按
  53-bit x87 精度控制用 f64 中间量、单次 as f32 存储后，P328 7 个 draw **5,415/5,415**
  uv_affine 逐位相同（旧 f32 仅 321/834）。`retail_math.rs` 的 `retail_mat3_mul` 与
  `retail_runtime_layers.rs` 的 `rival_206_uv_from_matrix` 改为上述顺序；新增 2 条数值断言。
  效果：`(1941,997)`（owner 397，d=1）清零；68 → **67**；无新坏像素。
- **owner 386 = scene batch 3963 / slot11 阴影 strip（66 v）**：按 retail
  `sub_509BE0` / `sub_509AB0` / `sub_5092F0` 重写：`sub_509AB0` 的 racer basis 正交帧、
  tile = `max(|dot| * box) + 0.1f32`、`sub_5092F0` 把 row 按 `1/tile` 缩放→转置→与
  `p−racer_pos` 用 x87 顺序点积→`(v+1)*0.5`。旧式 `0.5 + dot/tile` 代数等价但舍入顺序不同
  （tile 本身也差 1 ULP）。`retail_markings.rs` 新增 `shadow_cross` / `shadow_normalize` /
  `shadow_dot3`（f64 累计、单次 f32 存储）、`shadow_strip_frame`、`shadow_strip_tile`、
  `shadow_strip_uv_retail`；`lib.rs` 的 HILLS tick451 strip 调用点改用新函数（旧
  `shadow_strip_uv` / `tile_u/v` 保留）。P447 uv_affine_abs_max **3.5762787e-7 → 0.0**，
  **1,536/1,536** 逐位相同（draw 386 的 66/66 UV：36 strip 索引 / 24 唯一顶点 + 30 个车影框
  顶点原本就精确）。**但 386 的 2 px 没有消失**（4K 除 397 的 1 px 外逐值不变）→
  “UV 已闭但像素未闭”，根因 **UNKNOWN**，不能算作已清。
- 新增 3 条单测：`mat3_mul_uses_x87_accumulation_for_206_normal_matrix`、
  `rival_206_uv_x87_matches_tick451_oracle_bits`、
  `hills_shadow_strip_uv_retail_matches_tick451_oracle_bits`。
  `cargo test -p nfs4-engine --lib` **281 passed / 0 failed**（R706–R709 期间未跑 workspace test，
  未动 nfs4-align）。gate 不变：7/7 numeric+raw PASS、pending [P208]。
- R709 还更正 R708 对 397 的描述：不仅 `uvAffine`，raw `u,v` 本身就有 513/834 不同
  （u 361、v 257），`inUvRhw = u*rhw` 跟着不同；所以不是乘法，而是 raw UV 生成链。

## 3. 残余（必须一起读）

### 3.1 余下 67 px（same-run cloud ablation 的非云残差）

R710 用 R707 的 `owner_pass.npy`（cloud trace 下标）+ R709 cloud PNG 复核，直方图与 R709
报告一致：

| owner | px | 说明 |
|---|---:|---|
| mirror 组（689 7、792 5、686 4、675 3、794 2、786 1） | **22** | journal 快照 `retail_hud_mirror_data`；RDC 无此几何，**UNKNOWN** |
| 36 | **17** | tex274 64² vc6；6/6 顶点与 oracle ev36 位型全同（普通场景 draw，非 tex0） |
| 251 | **13** | ZR02 81v；位型相同 |
| 248 | **4** | SHDH 84v；位型相同 |
| 37 | **2** | tex267 64² vc6；6/6 与 oracle ev38 位型全同 |
| 369 | **2** | TRF2 6v；位型相同 |
| 825 | **2** | tex228 32² phase4 additive（生成 quad，3/6 NDC 位型同 oracle ev1232） |
| 386 | **2** | slot11 阴影 strip；R709 已 66/66 UV 位对，但像素不变 → **UNKNOWN**（非 UV 舍入） |
| 583 | **1** | tex231 32²（oracle ev1084 子集） |
| 372 | **1** | TRE1 18v（oracle 合并 draw 子集，uv 同） |
| 247 | **1** | RCS1 48v；位型相同 |
| **合计** | **67** | 22 + 17 + 13 + 4 + 2 + 2 + 2 + 2 + 1 + 1 + 1 |

- 397 已清（R709）；386 的 UV 已闭但像素未闭（R709）。
- 251/248/369/247/36/37 等 full-view 材质的 owner 顶点位型与 oracle 全同，剩余 ±1 属片段
  运算舍入（textureSample / fog / gamma 链上的 1 ULP，尚未定位）→ **UNKNOWN**。
- mirror 组是 journal 快照（不是 live mirror；live mirror 已被它覆盖），RDC VB 与 oracle
  draw 表里都没有；R708 建议不再花时间在现有 RDC 上对齐。
- **不能写“0 差异”或“只剩云”**：非云还有 9,857 个 ≤4 级小差（cloud ablation 下是 67 个）。

### 3.2 非云 9,857 px 的分布（正式 base 口径）

- 1→8,394、2→909、3→301、4→253；max 4；>4 / >8 / >16 = 0。
- y720–960 占 9,814、y960–1200 只有 3、y0–240 23、其余 1–7 px。

### 3.3 云带 3 px >16 = MSAA 8× 样本覆盖 tie（R707 引入，R708 已归因）

- `(175,444)` d=33（owner 535）、`(171,446)` d=32（owner 535）、`(185,452)` d=31（owner 437）；
  全部在云带（y240–480），非云 **>16 = 0**。
- 三个像素的 NDC 位型**逐位等于 oracle VB**（ev1082，935 v / 1×1，930 v 的 minimap 白线 quad
  子集）；6/6 顶点 10-word 位型与顶点序列全同，但 R707 的 NDC 精确化后 MSAA 8× 的某样本
  边距在 0.00003–0.0004 px，1/8 样本翻面（R706 旧 NDC 只是偶然落回 oracle 的 mask）。
- R708 查过：不是算术错、不是顶点数据/顺序/覆盖并集/blend/fog/alpha 状态；**UNKNOWN，暂不回退**。
- 这 3 px 是 R709 全帧 max 33 与 PSNR 略降（38.540124→38.540099 dB）的原因；R709 全帧 >16
  为 115,461（R704 115,460，净 +1；R706/R707 的云带其它变化也有抵消/贡献）。它们不影响
  非云指标，也不改变 gate。

### 3.4 P208 与 gate

- canonical default / w2880：P208 仍 `UNTRACKED_NOT_COMPARED`（best overlap 5/106、
  counts_equal=false），numeric+raw PASS **7/7**（P207,P327,P328,P447,P448,P537,P538），
  pending **[P208]**、raw-bit pending **[]**、`missing_in_scope_pipelines=[]`、
  `out_of_scope_pipelines=[P551]`、**`ready=false` / `PARTIAL_NOT_READY`**。
- run8（无 K、无 `rival_extra_parts`）：numeric 8/8、raw PASS 7、raw pending **[P208]**
  （P208 317/318：唯一坏点 v4_idx 164 ↔ eng_idx 163，rhw 0x3b140d53 vs 0x3b140d52 1 ULP）。
  R706–R709 没有改 P208 的状态。
- R708 起 gate 新增的 shader-semantics NDC 判据全部 PASS（§2.3）；这是**新判据**，
  不放宽已有阈值、不改变 numeric 7/7 与 P208 pending 的结论。
- gate 报告值在 R706/R707/R708/R709 均相同（只 inputs 路径与 per-process pipeline hash 变）：
  7/7 numeric+raw PASS、pending [P208]、P207 composite 1008/1008 / raw 3024/3024；
  P328 matched 1805/1805 tris / 5415 v、P447 512/512 tris / 1536 v。

## 4. 来源 / 工件 / sha256

| 工件（相对 repo root，`build/` 为 gitignored） | 大小 | sha256 |
|---|---:|---|
| **R709 base 4K PNG** `build/recon/round709/r709_final_base_4k.png` | 3,669,992 B | `659627ff9b3ff12c0594a20c5aaec6ecf24587d6fa774ca2013abe85a9d3193c` |
| **R709 cloud ablation 4K PNG** `build/recon/round709/r709_final_cloud_4k.png` | 3,665,578 B | `9f9ae49b6c8e630078feee8c7e2ed16df25fdef232132aab7352fea52023cddb` |
| **R709 gate JSON** `build/recon/round709/r709_final_gate.json` | 88,213 B | `ab3b6c06ec75b2a585fe…` |
| R709 base trace `r709_final_base_trace.bin`（883 draws / 30,150 v / 10,050 tris） | 1,070,760 B | `fed4d00fb18620f158fa…` |
| R709 cloud trace `r709_final_cloud_trace.bin`（826 draws / 30,150 v / 10,050 tris） | 1,063,920 B | `a898c8d5db0c99de5c29…` |
| R709 gate trace `r709_final_gate_trace.bin`（883 draws / 30,150 v / 10,050 tris） | 1,070,760 B | `76d5cbffcfe627256ae5…` |
| R709 base batches `r709_final_base_batches.jsonl` | 1,862,337 B | `25c8a38429ccaae880ea…` |
| R709 state `r709_final_base_state.json`（sim_tick 451） | 185 B | — |
| **R710 read-only stats** `build/recon/round710/s5_docs709_stats.json`（38/38 checks） | 19,603 B | `34a578150f2b24d2296c…` |
| R710 stats script `build/recon/round710/s5_docs709_stats.py` | 11,922 B | `108e95d87ce6e42540c2…` |
| oracle PNG `build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png` | 5,268,624 B | `5a48141e7cd33c00a641008b871e2ab6a562d541c9c5f2c089f4ad067fb34f91` |
| R706 cloud PNG `r706_final_cloud_4k.png`（历史） | — | `acef1de2e280b99a06b09a0e1c0e7c501a7fd45c2ad5bbdc65635f240eaa030c` |
| R706 base PNG `r706_final_base_4k.png`（历史） | — | `cf7bddf4cb4949eb6e75313f0cbcbb3c52c086d89ef4d501c74148bb82af78b6` |
| R707/R708 base PNG `r708_final_base_4k.png`（= R707，历史） | — | `e4a99eec…` |
| R707/R708 cloud PNG `r708_final_cloud_4k.png`（= R707，历史） | — | `67e5d60f44a07f5e…` |
| R704 base PNG `r704_final_base_4k.png`（历史） | 3,670,104 B | `c4d49db4ca9a56c9ba40b2c11ac7ca30fc81e8e5c4e55c18b19666280aa71a06` |

- oracle 来源：`build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png`（tick451 retail
  present；由 R505 `same_run.rdc` / `verify.json` 的 same-run 证据确定）。
- **R709 final run 状态**：`r709_final_base_state.json` 是 `sim_tick 451`（lap 1/2、position 8、
  countdown 0.953125 s、best 93.1875 s；gate/cloud state 同）。4K 用
  `configs/state_bridge_grid.yaml`、3840×2160、`--frames 2`。
- 报告：`build/recon/round706/s4_rounding706_REPORT.md`、
  `build/recon/round707/s4_res760_REPORT.md`、`build/recon/round708/s4_res68_REPORT.md`、
  `build/recon/round709/s4_uvaffine709_REPORT.md`；
  handoff：[ROUND706](HANDOFF_2026-12-21_ROUND706.md) / [ROUND707](HANDOFF_2026-12-21_ROUND707.md) /
  [ROUND708](HANDOFF_2026-12-21_ROUND708.md) / [ROUND709](HANDOFF_2026-12-21_ROUND709.md)。

## 5. 复现命令

```bash
# cwd = D:/GitHub/nfs4
# R709 4K present（worktree binary；脚本不跑 cargo）
python build/recon/round709/r709_run.py final cloud
python build/recon/round709/r709_run.py final base
python build/recon/round709/r709_run.py final gate

# R710 只读全量复核（R709 base/cloud vs oracle；38/38 checks）
python build/recon/round710/s5_docs709_stats.py

# gate（960x540；canonical env）→ 工具见 R709 eval log
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round709/r709_final_gate_trace.bin \
  --v4-vb build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin \
  --meta build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl \
  --out-json <out.json>
```

- 不使用任何 reference image 调参；R706–R709 未改 compare 工具阈值或 raw 判据（R708 只新增
  shader-semantics NDC 硬判据，不放宽任何已有判据）。R710 s5-docs 未改文档之外的 tracked 文件。
- 旧的 R704/R703/R702/R700/R698 数字只对应历史 PNG，保留为历史对照；本页的 R709 数字来自
  `s5_docs709_stats.json` 的只读重算和 R706–R709 报告。

## 6. 与「数据级 gate 7/7 raw PASS」的关系

- **数据级 gate（R709，`build/recon/round709/r709_final_gate.json`）**：
  `numeric_pass_pipelines` = **P207,P327,P328,P447,P448,P537,P538**（7 条）；
  `raw_bit_pass_pipelines` = 同一组 7 条；`pending_pipelines` = **[P208]**；
  `raw_bit_pending_pipelines` = **[]**；`missing_in_scope_pipelines` = `[]`；
  `out_of_scope_pipelines` = `[P551]`；**`ready=false`，`status=stage4_v4_gate PARTIAL_NOT_READY`**。
  与 R704 gate 的 numeric/status leaf 逐项相同（只 inputs 路径 + per-process pipeline hash 变）。
  committed `docs/data/round678_canonical_gate_result.json` 仍是 R693 gatespec693 工件
  （`0f745396…`），未被 R706–R710 重跑/刷新；gate 由内存派生的数值字段/管线原始位比较得出，
  **不读任何 PNG，没有 MAE/SSIM/PSNR 判据**。
- **R708 的新判据**（`shader_ndc_reference_exact`，shader-semantics f32 NDC 对 double 参考）
  已写入 gate JSON 与 `failed_checks`；它补的是 gate 盲点（旧判据看不到 shader-side NDC
  1–2 ULP 误差），不是用图像指标作门槛。
- **不能读成**：
  - “7/7 raw PASS” = 7 条被评的 in-scope pipeline 的 numeric 与 raw-bit 均 PASS；不是 8 条，
    因为 **P208 仍是 `UNTRACKED_NOT_COMPARED`**（numeric pending `[P208]`），
    `ready=false` 不因 present 数字改善而变 true；
  - “present MAE 0.7155509 < 某阈值所以 PASS” —— **没有 MAE 门槛**；R706–R709 的每一步都是
    RDC / 反汇编 / 数值位型决定的，不是用像素指标选参数；
  - “非云 >16 = 0” ≠ “present 0 差异”：非云还有 9,857 个 ≤4 级 diff px（其中 8,394 个
    diff=1），cloud ablation 下仍有 67 px；
  - “legacy `scripts/check_stage4_dense.sh --mode target` 打印 PASS” ≠ 现代 `ready=true`；
    `ready=true` 要求所有 in-scope THRASH pipeline（含 P207、P208、P327、P328、P447、P448、
    P537、P538）都 present 且 numeric PASS 且 raw-bit PASS。当前 P208 未比较，所以仍是
    `PARTIAL_NOT_READY`。
- 因此本基准只是把 **tick451 present (B) 的 report-only 参考数字** 固定为 canonical overlay +
  R706–R709 修复后的版本（base f64 0.715550893776 / 报告 f32 0.715550899506）；数据级验收
  口径不变，gate 阈值/配对/raw 判据未动（R708 新增判据）。

## 7. 相关文档

- [STAGE4_FINAL.md](STAGE4_FINAL.md) §5（present 段；Round 709 基准）
- [STAGE4_STATUS.md](STAGE4_STATUS.md) §4（present / 参考图报告）
- [STAGE5_FINAL.md](STAGE5_FINAL.md) §1.5（同 HEAD present；Round 709 基准）
- [PHASE_STATUS.md](PHASE_STATUS.md)（阶段 5 数字索引）
- [ROUND709 交接](HANDOFF_2026-12-21_ROUND709.md)、[ROUND708](HANDOFF_2026-12-21_ROUND708.md)、
  [ROUND707](HANDOFF_2026-12-21_ROUND707.md)、[ROUND706](HANDOFF_2026-12-21_ROUND706.md)
- Round 709 UV 链报告：`build/recon/round709/s4_uvaffine709_REPORT.md`
- Round 708 归因 / gate 报告：`build/recon/round708/s4_res68_REPORT.md`
- Round 707 NDC 报告：`build/recon/round707/s4_res760_REPORT.md`
- Round 706 四根因报告：`build/recon/round706/s4_rounding706_REPORT.md`
- Round 704 s5 文档报告：`build/recon/round705/s5_docs704_REPORT.md`（历史）
- Round 710 s5 文档报告：`build/recon/round710/s5_docs709_REPORT.md`
