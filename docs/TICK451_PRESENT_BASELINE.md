# tick451 present (B) canonical-overlay 基准（Round 703，props 相位排序 + FLG 动画帧修复后）

**定位（先读）**：本页记录的是 **present (B)**——`truedefault tick451 4K engine 截图` 对
`tick451 retail present PNG (same_run_4k.png)` 的**报告级像素基准**（report-only）。
它**不是**阶段 4/5 gate 通过，**不参与**任何 gate 判定，**不设 MAE/PSNR 门槛**，也没有用
oracle 图反推或调节任何参数、shader、默认值。数据级验收仍以
[STAGE4_FINAL.md](STAGE4_FINAL.md) / [STAGE4_STATUS.md](STAGE4_STATUS.md) 的 tick451 内存
数值 gate 为准；两者是**先后报告关系**，不是互相替代关系（见 §6）。

Round 703（含 Round 702 的 props 相位修复），**HEAD `d51a66e9`**（R703 fix `50013486` →
`d51a66e9`；base `7c7521dd`；5 files +155/−46），其前 R702 fix `f8dd5a82` → `7c7521dd`
（base `8ee34ebf`；2 files +144/−15）。本页的**当前基准**是 **R703 fix 后**的
canonical-overlay 4K PNG（`build/recon/round703/r703_anim_4k.png`，sha256 `30ac4e55…`）；
R702（`build/recon/round702/r702_v3_4k.png`，sha256 `af1f0307…`）、R700、R698、R697、R696
及修前 canonical 作为历史对照保留。R704 s5-docs 只更新文档（本页 + 四份状态文档）并用
`build/recon/round704/s5_docs703_stats.py` 只读复核 R703 数字，**未改 engine/config/gate
阈值，未跑 cargo，未按参考图调参**。

## 0. TL;DR

| 项 | **R703（当前基准，`d51a66e9`）** | R702（props 相位，`7c7521dd`） | R700（draw order，`7d89a802`） | R698（历史） |
|---|---:|---:|---:|---:|
| RGB MAE（8-bit） | **0.717470060** | 0.718199428 | 0.720658115 | 0.720844184 |
| PSNR RGB | **38.539274 dB** | 38.530108 dB | 38.478524 dB | 38.476477 dB |
| max \|ΔRGB\| | **30** | 69 | 106 | 106 |
| 差异像素 / 占比 | **772,723 / 9.316201 %** | 773,086 / 9.320578 % | 773,771 / 9.328836 % | 773,983 / 9.331392 % |
| RGBA MAE | **0.538102545** | 0.538649571 | 0.540493586 | 0.540633138 |
| band y720–960 均值 | **0.0112359** | 0.0178002 | 0.039928 | 0.040486 |
| band y720–960 >16 / >64 / max | **0 / 0 / 6** | 225 / 2 / 69 | 689 / 97 / 106 | 728 / 103 / — |
| band y960–1200 均值 / 份额 / >16 | **0.007236 / 0.112 % / 0** | 同 R700 | 0.007236 / 0.112 % / 0 | 0.008353 / 0.129 % / 29 |
| 全帧 >16 / >64 | **115,460 / 0** | 115,685 / 2 | 116,149 / 97 | 116,217 / 103 |
| 4K trace | **883 draws / 10,050 tris** | 883 / 10,050 | 883 / 10,050 | 640 / 10,050 |
| canonical gate numeric+raw | **7/7 PASS，pending [P208]** | 同 | 同 | 同 |

- **R702 的两条 props 规则（已修）**：① **props 排序 = 4000 档 view-z 深度桶**
  （`sub_523520` / `sub_523810`）：每个 record 用其顶点平均 view-space z 入
  `bucket = clamp(int((avg_z − a2 + 6.0) * 8.0), 0, 3999)`，`a2` 按 4 条 chunk 链表
  分别传 **0 / 10 / 6 / 0**，`sub_523810(a1=1)` 从 bucket **3999 递减到 0（远→近）**，
  桶内保持追加序；两个全局 kind-1 horizon 对象（GRB1 32 tri、GRD1 10 tri）append 到 list2
  末尾并 clamp 到 3999，所以最先画。② **props 分类 = material flags bit4**（`mat[8] & 4`），
  不是名字启发式：`sub_532920`/`sub_530430` 在解码纹理有 alpha==0 texel 时置位，
  `sub_5334F0` 写 `mat[8]|=4; mat[9]=0xFF`；pairfinal 表 42 个 flags&4 项 = oracle props
  名集合（不含 STRF），FSH 逐项复算 148/152（差 4 个 1×1 HZ lane，engine 不渲染）。
  改 `track.rs`（`texture_cutout` → `alpha_test` 替换名字启发式）+ `lib.rs`（`retail_props_sorted`：
  per-block 静态段排除 cutout，全部 block 后把 `alpha_test || horizon` 的 batch 按平均 view-z
  降序、horizon pin 前，stable；旧 TRF2 depth-sort / R328 INF2 move-to-end 在此路径关闭）。
  结果：band >16 **689 → 225**、>64 97 → 2、MAE 0.720658115 → **0.718199428**。
- **R703 的 FLG 动画规则（已修）**：HILLS 两个旗帜多边形是动画纹理（只有 2 个
  `animflags=43`：block0 chunk7 poly1、block1 chunk7 poly20；raw texture 59、
  texflags 0x8000、texflags&0x20==0）。`sub_434690` 的材质指针 =
  **`material = raw + (dword_853B5C / (animflags>>3)) % (animflags&7)`**，
  `dword_853B5C` 是 64Hz sim tick。animflags=43 → step 5、count 3；tick451 →
  **(451/5)%3 = 0 → content 59 = FLG1**，不是 Round 309 硬编码的 content 61 = FLG3
  （那来自 pairfinal journal slot106 的另一个动画帧）。改 `track.rs`（`TextureAnim{raw,step,count}`、
  `TrackBatch.anim`、删 59→61 特例、`emit_polygon` 记 anim）+ `engine`（`Batch.anim`、
  draw loop 用 `sim_clock.ticks()` 解析 `tex_key = "tr:{content_at(tick)}"`）。RDC 证据：
  `same_run.rdc` event1474 的 image 1036（32×32）与 FSH entry 59（FLG1）**1024/1024 texel
  全等**（含 alpha），FLG3 差 353 texel。
  结果：band >16 **225 → 0**、>64 2 → 0、MAE 0.718199428 → **0.717470060**、
  band mean 0.0178002 → **0.0112359**、全帧 max 69 → **30**。
- **R703 后的残余（必须一起读）**：**非云 >16 = 0、非云 >8 = 0、非云 >4 = 8**（**非云 max 6**）；
  但**非云仍有 52,474 个 diff px**，逐像素 max-channel 差直方图
  **1→50,987、2→923、3→303、4→253、5→3、6→5**。其中 **50,987 px 是 1-level 差，尚未归因**
  （R704 s4-diff1 正在查：gamma/blend/fog/MSAA resolve/texture filter/interpolation rounding
  候选；本页不预判结论）。全帧 >16 115,460 **全在天空带**（y240–480 90,487 + y480–720 24,973，
  per-run 云），全帧 >64 = 0；全帧 diff 772,723 / 9.316201 %。所以**不能写“0 差异”**，只能写
  “非云 >16 = 0；剩 ≤6 级非云小差，diff=1 的 50,987 px 待归因”。

## 1. 基准数字（canonical B + R702 props 相位 + R703 FLG 动画帧）

R703 的值由 `build/recon/round704/s5_docs703_stats.py` 对 `r703_anim_4k.png` 与同一 oracle
只读重算（`build/recon/round704/s5_docs703_stats.json`）；口径与
`tools/memory_recon/stage4_present_compare.py` 相同，**22/22 contract checks 为 true**
（复现 R703 report 的 MAE / band mean / band diffpx / >16 / >64 / band max / 全帧 diffpx /
全帧 >16 / 全帧 max，复现 R702 的 MAE / diffpx / max，以及非云直方图）。
**`diagnostic_only=true`、`stage4_report_eligible=false` 的 report-only 定位不变。**

| 指标 | 值（R703 fix 后） |
|---|---:|
| 尺寸 / 像素数 | 3840×2160 / 8,294,400 |
| RGB MAE（8-bit channel 均值） | **0.7174700601208848** |
| RGBA MAE | 0.5381025450906636 |
| per-channel MAE R / G / B / A | 0.736570578 / 0.736197314 / 0.679642289 / 0.0 |
| RGB MSE（8-bit） | 9.10233872653035 |
| PSNR RGB | **38.53927367939042 dB** |
| max \|ΔRGB\| | **30** |
| RGB 差异像素 / 占比 | **772,723 / 9.31620129243827 %** |
| RGBA 差异像素 / alpha-only diff | 772,723 / 0 |
| rgb_exact / rgba_exact | false / false |
| pixel-max-channel diff 百分位 p50/p90/p99/p99.9/max | 0 / 0 / 18 / 25 / 30 |
| 全帧 pixel-max-channel >0/>1/>3/>7/>15/>31/>63/>127 | 772,723 / 663,997 / 567,010 / 403,287 / 137,663 / 0 / 0 / 0 |
| 全帧 pixel-max-channel **>16 / >64** | **115,460 / 0** |
| 全图 RGB 绝对误差和 | **17,852,951** |
| 差异 bbox（inclusive x0,y0,x1,y1） | [0, 14, 3839, 2057] |
| 有差异的行 / 列 | 1,583 / 3,812 |
| 240 px tile 有差异 | 127 / 144 |

Band / HUD 复核（同一只读脚本；误差份额 = 该带 RGB 绝对差之和 / 全图 RGB 绝对差之和
**17,852,951**）：

| 带（y 范围，全宽 3840） | RGB MAE | 全局误差份额 | 带内差异像素占比 | 差异 px | >16 px | >64 px | band max |
|---|---:|---:|---:|---:|---:|---:|---:|
| y0–240 | 0.000834418 | 0.013 % | 0.215 % | 1,979 | 0 | 0 | 1 |
| y240–480 | 4.170979818 | 64.594 % | 40.260 % | 371,037 | 90,487 | 0 | 30 |
| y480–720（云带） | 2.261073495 | 35.016 % | 37.892 % | 349,212 | 24,973 | 0 | 27 |
| **y720–960**（R702/R703 修复区） | **0.011235894** | **0.174 %** | 1.808 % | **16,658** | **0** | **0** | **6** |
| **y960–1200**（车区） | **0.007235605** | **0.112 %** | 1.955 % | **18,016** | **0** | **0** | **6** |
| y1200–1440 | 0.004831091 | 0.075 % | 1.416 % | 13,053 | 0 | 0 | 1 |
| y1440–1680 | 0.000337818 | 0.005 % | 0.097 % | 896 | 0 | 0 | 2 |
| y1680–1920 | 0.000679615 | 0.011 % | 0.200 % | 1,839 | 0 | 0 | 2 |
| y1920–2160 | 0.000022786 | 0.000 % | 0.004 % | 33 | 0 | 0 | 1 |
| **HUD 框 y1680–2160 × x0–480** | **0.001509** | **0.0058 %** | 0.453 % | 1,043 | 0 | 0 | — |

- **天空带 = 99.610 % 份额**（y240–480 64.594 % + y480–720 35.016 %），sky 的 >16 像素 =
  90,487 + 24,973 = **115,460** = 全帧 >16（**全帧 >64 = 0**）。
- **非云（y 在 240–720 之外）**：diff **52,474 px**、份额 0.390 %（abs sum 69,610）、
  max 6、>4 **8**、>8 **0**、>16 **0**；max-channel diff 直方图
  **1→50,987、2→923、3→303、4→253、5→3、6→5**（合计 52,474）。
- **y720–960**：R702 的 225 个 >16（bbox x1683..1754 y864..884，5 个连通域）全部消失；
  R703 后带内 diff 16,658、mean 0.011235894、>8 0、>16 0、>64 0、max 6。
  R702→R703 PNG 直接差分 **382 px**，bbox **[1681, 864, 1754, 885]**、max 69，**全部在
  y720–960**（其余 band 0 px）。
- **y960–1200**：diff **18,016**（带内 1.955 %）、mean **0.007235605**、share **0.112 %**、
  max 6、>16 0、>64 0；未变（FLG 修复只动 y720–960）。
- 历史对照（只列本页比较过的）：
  - **R702 props 相位**（HEAD `7c7521dd`）：MAE 0.718199428 / RGBA 0.538649571 /
    PSNR 38.530108 dB / diff 773,086 / 9.320578 % / max 69 / total abs 17,871,100；
    band y720–960 mean 0.017800203、share 0.275 %、diff 17,021、>16 225、>64 2、
    pixel-max 69、bbox x1683..1754 y864..884；y960–1200 同上（18,016 / 0.112 %）。
  - **R700 draw-order fix**（HEAD `7d89a802`）：0.7206581147119342 / RGBA 0.540493586 /
    PSNR 38.478524 dB / diff 773,771 / 9.328836 % / max 106 / total abs 17,932,280；
    band y720–960 mean 0.039928、share 0.616 %、diff 17,706、>16 689、>64 97、max 106。
  - R698 0.720844184 / 38.476477 dB / 773,983 / 9.331392 %；R697 0.721166651 / 38.472363 dB /
    774,214 / 9.334177 %；R696 0.723110653 / 38.411313 dB / 774,848 / 9.341821 %；
    修前 canonical 0.795548603 / 37.391125 dB / 809,939 / 9.764890 %；
    R686 v6d 1.024205769。

## 2. 归因/修复链：R700 → R702 → R703

R703 的基准是三轮修复叠加：R700 的 **retail 逐 road-block draw order**（已经写在上一版本页，
现仍生效）、R702 的 **props 相位（cutout 分类 + 4000 档 depth bucket）**、R703 的
**FLG 动画帧**。全部来自反编译 + 内存 dump/journal/RDC 数值证据，**没有 oracle draw 号
硬编码，也没有按参考图调参**。

### 2.1 R700 仍生效：逐 road-block 表序

oracle 前段静态 block run = `block[133].nbdData` 有效 entry 表顺序按 `view0_pass` 过滤 →
**`0,1,2,3,4,5,6,133,134,135,7`**（不是 block index 升序）；每 block 内 static 按 texture 升序，
然后紧跟该 block 的 chunk-6 标线（每 VRoad 行 **centre(slot7)→edge(slot1)**，per-row batch）。
`track.rs` 的 `TrackBatch.block` / objects 独立 `obj_buckets` / 每 `(block,texture)` 一个 batch，
`lib.rs` 的 `build_frd_marking_rows`、per-frame `scene_order` sector 规则、TRF2 depth-sort 修正
都在 R702/R703 后保留。R698→R700：band y960–1200 的 29 个 >16 清零（18,016 diff、max 6）。

### 2.2 R702：props 相位的两条规则

**规则 1 — 排序：4000 档 view-space z 深度桶（不是距离，不是 texture，也不是文件序）**

- `sub_434690`（chunk polygon）与 `sub_436A20`（XObj record）只把 64B draw record 追加到
  6 条链表；`sub_523520` 按 **record 的平均 view-space z** 入
  `dword_8702B4` 的 4000 个深度桶
  `bucket = clamp(int((avg_z − a2 + 6.0) * 8.0), 0, 3999)`；
  `sub_523810(a1=1)` 从 **bucket 3999 递减到 0（远→近）** 串成链表，桶内保持追加序。
- 4 条 chunk 链表 → `a2` 的取值（`sub_435080` / `sub_435A30` 的 disasm）：
  list0（chunk4→chunk10→nobj[3]）`flt_86FAA0=0.0`；list1（chunk5→chunk7→nobj[0]）
  `flt_86FAA8=10.0`；list3（chunk8→nobj[1]）`flt_86FAAC=6.0`；
  list2（chunk9→nobj[2]+global）`flt_86FAA4=0.0`。`dword_8287C8!=0`（tick451）时
  `flt_86FAB0=6.0`。523520 的调用顺序 0,1,3,2；同桶内这就是插入序。
- 平均 z 用 record 的 4 个顶点（tri 为 3 个）的 `*(float*)(vertex+8)`，**不是**欧氏距离/
  `1/rhw`。两个全局 kind-1 horizon 对象（`dword_64F194` / `dword_64F19C`，GRB1 32 tri +
  GRD1 10 tri）由 `437770` 末尾 `436A20` 追加到 list2 尾部、clamp 到 3999 → 最先画。
  `mat[8]&0x40` 的 1600 档桶（`sub_523340`/`sub_523450`）是 phase 529F00 的特殊 list，
  HILLS tick451 为空，与 props 无关。
- 验证：用 oracle v4 vertex buffer 的 `rhw=1/viewZ` 按上述 `a2` 复算 83/138 matched props
  的 bucket：按 od 序列 **0 个下降违反**（75 个有 chunk 的）；不带 `a2` 的 plain avgZ 有
  44 个违反。多 record 合并的 draw（od294 GRB1 32tri = 16 records）在 draw 级平均 z 上
  不能当 bucket。

**规则 2 — 分类：material flags bit4（`mat[8] & 4`），不是名字**

- `sub_5334F0` 建材质：`byte[a3+8]=0`；`sub_533370` 的 `v15` 由 `sub_532920` 的转换 helper
  写——`sub_530430` 在任意 texel 的 alpha nibble == 0 时 `*a7=1`（其余格式同义）；
  若 `v15!=0` → `flags|=4; byte9=0xFF`；否则 `byte9=byte_8AA350++`（load-order key，
  也是 alpha 桶的 key）。即 “**解码后的纹理有 alpha==0 的 texel**”。
- pairfinal dump（tick559）`0x64F9D0 + 12*i` 表实测 flags&4 共 **42 项**，映射后的名字 =
  oracle props 名集合（FNC1/INF2/TRF1/2/TRE1/2/TRB1..4/LMP1/LMP4/FLG3/IGAT/STR1/SSBK/SSMX
  等），**不含 STRF**；用 HILLS TR0.QFS 的 FSH 8-bit palette alpha 逐项复算 **148/152
  一致**（4 个不一致是 1×1 HZ02/04/05/07 lane 纹理，engine skip）。
- 结果：`alpha_test=true` 的 59 个 batch / 336 tri（FNC1 76、INF2 86、TRF2 23、LMP1 18、
  LMP4 18、TRF1 14、TRE2 24、TRB2 13、TRB4 12、TRB1 10、TRB3 10、TRE1 18、FLG3 4、
  IGAT 4、STR1 2、SSBK 2、SSMX 2）；STRF 42 tri 不再标 alpha。336 + horizon 42 = **378 =
  oracle props tri**。

**实现（commit `f8dd5a82` → 合入 `7c7521dd`；2 files +144/−15）**

- `crates/nfs4-assets/src/track.rs`：`load()` 建 `texture_cutout: Vec<bool>`（每个 FSH image
  解码 RGBA 的 `any(p[3]==0)`）；`flush_batches` 用 `alpha_test = texture_cutout[texture]`
  **替换**原来的名字启发式（`is_foliage(name) || ["STR","LMP","FNC",...]`），3 个 call site 传参。
- `crates/nfs4-engine/src/lib.rs`：`retail_props_sorted` 标志；在
  `self.frd_markings_active && self.sector_rule_outcome.is_some()` 路径内：
  - 每 block 静态段 filter 加 `!self.scene.batches[i].alpha_test`（cutout 不进 per-block 静态段）；
  - 全部 block 之后：`props = not placed && (alpha_test || horizon)`；horizon = 顶点在
    `global_horizon_polys_debug` 里的 batch；排序 = horizon 先（= bucket 3999 clamp），其余按
    batch 顶点（去重、view-z>0）的平均 `(pos−cam)·forward` 降序、stable；
  - 之后把仍 `not placed` 的按原序 append；`!retail_props_sorted` 时保留旧的 TRF2 depth-sort
    + R328 INF2 move-to-end 修正。
- 回归：4K band y720–960 >16 **689 → 225**、>64 **97 → 2**、mean 0.039928 → **0.0178002**、
  diff 17,706 → **17,021**；MAE 0.720658115 → **0.718199428**；全帧 max 106 → 69。
  剩余的 225 px 当时在 bbox x1683..1754 y864..884（5 个连通域），R702 怀疑是 FLG3 的
  着色/采样差；**R703 证明不是染色差，而是整张动画帧选错**（见 §2.3）。

### 2.3 R703：FLG 动画帧（不是硬编码的 FLG3）

- HILLS TR.FRD 全 34,995 个 polygon 里 `animflags != 0` 的**恰好 2 个**：block0 chunk7 poly1 /
  block1 chunk7 poly20，都是 `texture=59`（raw，FLG1）、`texflags=0x8000`、`animflags=43`。
- `re/decompiled/all/00434690_sub_434690.c`：`animflags`（v22+12）非 0 且
  `texflags & 0x20 == 0`（不是 UV-scroll 分支）时，64B record 的材质指针 =
  **`raw + (dword_853B5C / (animflags>>3)) % (animflags&7)`**。
  HILLS animflags=43 → step = **5**、count = **3**（FLG1/FLG2/FLG3）；
  tick451 → `451/5 = 90`，`90 % 3 = 0` → **raw 59 + 0 = content 59 = FLG1**。
  `dword_853B5C` 是 64Hz sim tick（engine `sim_clock.ticks()`；captured tick 冻结在 451）。
- 旧实现 `polygon_content_index(raw, animflags)` 有 `raw==59 && animflags==43 → 61` 的
  Round 309 硬编码特例（来自 pairfinal journal slot106 的 FLG3 帧）；本轮删掉该特例，
  `polygon_content_index(raw)` 只做 `frd_texture_to_content_index`。
- RDC 数值证据：`qrenderdoc` 从 `same_run.rdc` event1474 导出 image 1036（32×32，
  R8G8B8A8_UNORM，mipLevels 1）；与 HILLS `TR0.QFS` FSH entry 59 **FLG1 1024/1024 texel
  全等**（alpha 掩码也全等），FLG3(61) 差 353 texel、FLG2(60) 也不等；
  sampler 159（clamp/linear/aniso16/maxLod16）与 pipeline 327（blend SRC_ALPHA/ONE_MINUS、
  depth LEQUAL/write、8x MSAA）与 engine 一致，flags 36 = bit2 + bit5（alpha==0 discard）。
- **实现（commit `50013486` → 合入 `d51a66e9`；5 files +155/−46）**：
  - `crates/nfs4-assets/src/track.rs`：新增 `pub struct TextureAnim { raw, step, count }`，
    `frame(tick) = (tick/step)%count`、`content_at(tick) = frd_texture_to_content_index(raw+frame)`；
    `TrackBatch.anim: Option<TextureAnim>`；`emit_polygon` 在
    `animflags != 0 && texflags & 0x20 == 0 && step>0 && count>0` 时记入 `anims` map；
    `flush_batches` 挂到 batch；ABI/几何/indices 不变。新单测
    `flg1_animflags43_animation_formula_matches_both_captures`（451→59、455→60、460→61、
    465→59、554→61、555→59）保留 TRB1..4 remap 断言。
  - `crates/nfs4-engine/src/scene.rs`：`Batch.anim` + `Mesh::append` 透传、demo 构造补 `None`；
  - `crates/nfs4-engine/src/lib.rs`：TrackBatch→Batch 透传 `anim`；`render()` 每条 batch 用
    `self.sim_clock.ticks()` 算 `tex_key = "tr:{content_at(tick)}"`，用于纹理查找、
    `apply_scene_batch_state`、state dump、tint、batch trace；非动画 batch 的 `tex_key` 就是
    `batch.texture`（无行为变化）；其它 `Batch{}` 字面量和 `retail_runtime_layers.rs` 补 `anim: None`。
  - **未用参考图调参**：公式来自反编译；“oracle 用 FLG1” 来自 RDC 纹理逐字节；“tick=451”
    来自 captured state overlay / state-json 的 sim_tick（与 frida 读同一 dword）。
- 回归：band y720–960 >16 **225 → 0**、>64 **2 → 0**；MAE 0.718199428 → **0.717470060**；
  band mean 0.0178002 → **0.0112359**；全帧 diff 773,086 → 772,723、max 69 → 30；
  R702→R703 PNG 差分 382 px（bbox 1681..1754 × 864..885，max 69，全在 y720–960）。
  原先 >16 的像素逐点相等，如 (1706,864) E=O=[74,100,149]、(1746,866) [99,113,165]、
  (1684,883) [78,90,146]。FLG_L bbox diff>0 334 px→38 px、FLG_R 106→39、LAMP 94→4，
  剩下都是 ≤6 级的小差。测试 `cargo test -p nfs4-assets --lib` **44 passed（1 ignored）** +
  `cargo test -p nfs4-engine --lib` **275 passed**。
- 诚实 note：把 dump 时的 `dword_853B5C` 直接代入公式，5 个旧 journal 帧有 3 个对上
  （466/468→slot104、674→slot106）；pairfinal 559 记 slot106 需要 tick 550–554，
  inputlive 669 记 slot106 需要 674–679——dump tick 与缓存 draw list 建立时的 tick 可能
  差约 5 tick ≈ 1 帧，没有 per-draw tick 戳，无法进一步钉死。这不影响 tick451：RDC 纹理
  + 公式 + 像素三点一致。

## 3. 残余与未归因（R703 后）

1. **非云 >16 = 0，但非云不是 0 差异**：非云（y 在 240–720 之外）diff **52,474 px**，
   max 6；逐像素 max-channel 差 **1→50,987、2→923、3→303、4→253、5→3、6→5**，
   其中 **diff=1 的 50,987 px 尚未归因**。R704 s4-diff1 正在查
   （gamma / blend / fog / MSAA resolve / texture filter / interpolation rounding 候选）；
   本页不预判根因、不把它写成“只剩云”或“通过”。
2. **云带未归因闭合**：y240–480 share **64.594 %**、y480–720 **35.016 %**（合计 99.610 %），
   云带 >16 共 **115,460**（90,487 + 24,973），全帧 max 30 也在云带。按既有口径是
   per-run 云（report-only）。
3. **其余小差**：y0–240 max 1、y720–960 diff 16,658 / max 6、y960–1200 diff 18,016 /
   max 6、y1200–1440 diff 13,053 / max 1、y1440–1680 896 / max 2、y1680–1920 1,839 /
   max 2、y1920–2160 33 / max 1；这些是同一批 ≤6 级非云小差（见 1），没有新的 >16。
   HUD 框 MAE 0.001509 / share 0.0058 % / diff 1,043。
4. **历史残余（已归零的 >16 尾巴）**：R700 有 y720–960 **689** 个 >16（bbox
   x1683..2254 y864..950，起步倒计时灯区，当时 UNKNOWN）；R702 用 props 相位把
   689 降到 **225**（bbox 1683..1754 y864..884，5 个连通域，当时怀疑 FLG3 着色差）；
   R703 用动画帧公式把 **225 降到 0**。这些 >16 现在都已归因并修复；剩余只是上述 ≤6 级小差。
5. **non-claim**：0.717470060 只是 report-only 像素差继续变小（>16 的全帧 = 115,460 全在
   云带；非云 >16 = 0）；不是数据级 gate 通过，不是参考图门槛通过（参考图仍 R686 的
   53.018380 / 40.629711 / 41.529386，本轮未重跑），也不是“0 差异”。

## 4. 来源 / 工件 / sha256

| 工件（相对 repo root，均在 gitignored 的 `build/` 或已 tracked 的 `docs/data/`） | 大小 | sha256 |
|---|---:|---|
| **R703 final engine PNG** `build/recon/round703/r703_anim_4k.png`（3840×2160 RGBA） | 3,668,928 B | `30ac4e5589e8fd9aea7a07943f56b522fa2559f53fe1b69d0239d8454153b3c8` |
| **R703 gate JSON** `build/recon/round703/r703_anim_gate.json` | 75,546 B | `e92fae58423e6eb2ad5416358031c6b67ffa9a891fac43af26dfc3619b22e989` |
| **R703 4K trace** `build/recon/round703/r703_anim_4k_trace.bin`（883 draws / 10,050 tris） | 1,070,760 B | `f2c819d7ae3024e6e0bb9d67a190e1d8f6f529d86c4a622f1e1a93c3a665727c` |
| **R703 gate trace** `build/recon/round703/r703_anim_gate_trace.bin` | 1,070,760 B | `0f9a1b4dcc7d0fdf6375ff5deec4064bfb0b31615bc227117dd9a996a143a862` |
| R703 batches `build/recon/round703/r703_anim_4k_batches.jsonl` | 1,862,337 B | `ef931f970bc5e8ae3af34dd5226382072b3cc991a6440dc3d262b658e6f29a6a` |
| R703 env `build/recon/round703/r703_anim_4k_env.json` | 6,306 B | `346f90f59e4a5ec00680213661e08e91bcddbcf89c5c367b6e661bef69667a2e` |
| R703 state `build/recon/round703/r703_anim_4k_state.json`（sim_tick 451） | 185 B | `adef8ef91d98eb31f61abe032eca7cda1b5da1ddbdb90a87c229d33dcac2e553` |
| R703 4K run log `build/recon/round703/r703_anim_4k_run.log` | 54,583 B | `38310d254afe43049e804592f4d6d95ff4f68f684d1d9383c31ba64db59aea2b` |
| R703 gate log `build/recon/round703/r703_anim_gate.log` | 1,271 B | `6604ca3c4f21cd4c97ecdb7d0c5ad2fb73815aa0f571cc7597d3607cb79ee55e` |
| **R704 read-only stats** `build/recon/round704/s5_docs703_stats.json`（22/22 checks） | 13,975 B | `aa565e8bb11b66fce738aac0df4c435ceb6177f11da0f3e92b133a43aaba4e64` |
| R704 stats script `build/recon/round704/s5_docs703_stats.py` | 9,397 B | `3813284d1b04807be070795b0588384fd7cd0bf2158cc2de5bdbd5bc24a1b593` |
| **R702 final PNG**（历史）`build/recon/round702/r702_v3_4k.png` | 3,668,928 B | `af1f03074b06d77fd5b478d86f3dd895f90a7145e0af8a8045929681d38ae262` |
| R702 gate JSON（历史）`build/recon/round702/r702_v3_gate.json` | 75,589 B | `52a2360c0bf7060e9efe21bca147f44c99658b86602753c89fe9564eae416754` |
| **R700 final PNG**（历史）`build/recon/round700/draworder700_final_4k.png` | 3,670,867 B | `73ea34163333795bc1a647cfdcf19f82fb895efbe9a6fdcbe720e429f69edd03` |
| **R700 gate JSON**（历史）`build/recon/round700/draworder700_final_gate.json` | 75,600 B | `92f7c41eef168ed5acec6a19bdcc252b0eb6af910424251533eae77cb0eaa642` |
| oracle PNG `build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png`（3840×2160 RGBA） | 5,268,624 B | `5a48141e7cd33c00a641008b871e2ab6a562d541c9c5f2c089f4ad067fb34f91` |
| R703 report `build/recon/round703/s4_flg3703_REPORT.md` | — | `a61f7cdbb0fbac8726ad010cd67d87db4d920694803147bf3d2b98e71cf5ce47` |
| R702 report `build/recon/round702/s4_props702_REPORT.md` | — | `f3ab8cfdc24a3a98f9499c4738b4da644c9d2e1bbc485cceb4f006c1036f62b7` |
| R700 report `build/recon/round700/s4_draworder700_REPORT.md` | — | — |

- oracle 来源：`build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png`（tick451 retail
  present；由 R505 `same_run.rdc` / `verify.json` 的 same-run 证据确定）。
- **R703 final run 状态**：`r703_anim_4k_state.json` 是 `sim_tick 451`（lap 1/2、position 8、
  countdown 0.953125 s；gate state 同）。4K run env 来自
  `build/recon/round696/canonB_env.json` + overlay 重定向 + trace/batches 路径
  （`r703_anim_4k_env.json`），gate env 来自
  `build/recon/round692/s4_gammadef692_canon_env.json` 去 `RIVAL_EXTRA_PARTS` /
  `PRIMARY_K` / `HUD_CANVAS_WIDTH`（`r703_anim_gate_env.json`）。4K 用
  `configs/state_bridge_grid.yaml`、3840×2160、`--frames 2`。
- R703 gate 与 R702 gate 的 numeric/status leaf 逐字段相同；只有 `/inputs/trace` 路径与
  engine pipeline hash 不同（新 binary/进程）；P327 matched 6555/6555、P328 1805/1805、
  P447 512/512、P448 28/28、P537 34/34、P538 2/2、P207 composite 1008。P208 仍
  `NOT_COMPARED`。
- **trace 解析**：R703 4K trace = 883 records / 10,050 tris（与 R702、R700 相同）；base
  R700 trace 也是 883/10,050；R702 只改 props 顺序/分类，R703 只改两张 FLG batch 的
  texture 解析（tr:61→tr:59），三角形集合不变。

## 5. 复现命令

```bash
# cwd = D:/GitHub/nfs4
# 1) R703 4K present（worktree binary；脚本不跑 cargo）
python build/recon/round703/r703_run.py anim 4k

# 2) R703 gate（960×540；canonical env）→ trace，再用 v4 gate 工具出 JSON（exit 1 同改前）
python build/recon/round703/r703_run.py anim gate
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round703/r703_anim_gate_trace.bin \
  --v4-vb build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin \
  --meta build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl \
  --out-json build/recon/round703/r703_anim_gate.json

# 3) 只读重算本页 §1 的 metrics + band/HUD + 非云直方图（22/22 checks；old=R702）
python build/recon/round704/s5_docs703_stats.py
```

- 不使用任何 reference image 调参；R702/R703 未改 `configs/state_bridge_grid.yaml`、compare
  工具、gate 阈值或 raw 判据；R704 s5-docs 未改文档之外的任何 tracked 文件。
- 旧的 R700/R698/R697 对比图与标题数字只对应历史 PNG，保留为历史；本页只记录
  `s5_docs703_stats.json` 的统计数字和图片 sha256。

## 6. 与「数据级 gate 7/7 raw PASS」的关系

- **数据级 gate（R703，`build/recon/round703/r703_anim_gate.json`，sha256 `e92fae58…`）**：
  `numeric_pass_pipelines` = **P207, P327, P328, P447, P448, P537, P538**（7 条）；
  `raw_bit_pass_pipelines` = **同一组 7 条**（“numeric+raw PASS 7/7”）；
  `pending_pipelines` = **[P208]**；`raw_bit_pending_pipelines` = **[]**；
  `missing_in_scope_pipelines` = `[]`；`out_of_scope_pipelines` = `[P551]`；
  **`ready=false`，`status=stage4_v4_gate PARTIAL_NOT_READY`**。与 R702 gate 的 numeric/status
  leaf 逐字段相同（只 inputs 路径 + pipeline hashes 变）；与 R700/R698 的 matched tris/verts、
  color/raw exact 逐项相同（`engine_draws` P327 331、P447 163 来自 R700 的拆 batch）。
  committed `docs/data/round678_canonical_gate_result.json` 仍是 R693 gatespec693 工件
  （`0f745396…`），本轮未重跑/未刷新它；gate 由内存派生的数值字段/管线原始位比较得出，
  **不读任何 PNG，没有 MAE/SSIM/PSNR 判据**。
- **先后关系**：present 对比工具在打开任何 PNG 之前先跑 `scripts/check_stage4_dense.sh --mode target`
  数据级检查；之后才产出 present 数字。present 报告用 `--diagnostic-only` 标成
  **`stage4_report_eligible=false`**，永远不会成为 stage-4 exit evidence。
- **不能读成**：
  - “7/7 raw PASS” = 7 条被评的 in-scope pipeline 的 numeric 与 raw-bit 均 PASS；不是 8 条，
    因为 **P208 仍是 `UNTRACKED_NOT_COMPARED`**（numeric pending `[P208]`），
    `ready=false` 不因 present 数字改善而变 true；
  - “present MAE 0.717470060 < 某阈值所以 PASS” —— **没有 MAE 门槛**；既没有定义通过线，
    也没有把像素指标拿来做参数/算法选择；
  - “非云 >16 = 0” ≠ “present 0 差异”：非云还有 52,474 个 ≤6 级 diff px（其中 50,987 个
    diff=1）；云带 >16 115,460 仍未归因闭合；
  - “legacy `scripts/check_stage4_dense.sh --mode target` 打印 PASS” ≠ 现代 `ready=true`；
    `ready=true` 要求所有 in-scope THRASH pipeline（含 P207、P208、P327、P328、P447、P448、
    P537、P538）都 present 且 numeric PASS 且 raw-bit PASS。当前 P208 未比较，所以仍是
    `PARTIAL_NOT_READY`。
- 因此本基准只是把 **tick451 present (B) 的 report-only 参考数字** 固定为 canonical overlay +
  R702/R703 props/FLG fix 版本（0.717470060）；数据级验收口径不变，gate 阈值/配对/raw 判据未动。

## 7. 相关文档

- [STAGE4_FINAL.md](STAGE4_FINAL.md) §5（present 段；Round 703 基准）
- [STAGE4_STATUS.md](STAGE4_STATUS.md) §4（present / 参考图报告）
- [STAGE5_FINAL.md](STAGE5_FINAL.md) §1.5（同 HEAD present；Round 703 基准）
- [PHASE_STATUS.md](PHASE_STATUS.md)（阶段 5 数字索引）
- [HANDOFF_2026-12-21_ROUND702.md](HANDOFF_2026-12-21_ROUND702.md)（R702 props 相位交接）
- Round 700 retail 逐 road-block draw order 报告：`build/recon/round700/s4_draworder700_REPORT.md`
- Round 702 props 相位报告：`build/recon/round702/s4_props702_REPORT.md`
- Round 703 FLG 动画帧报告：`build/recon/round703/s4_flg3703_REPORT.md`
- Round 704 s5 文档报告：`build/recon/round704/s5_docs703_REPORT.md`
- Round 696–700 s5 文档报告：`build/recon/round696/s5_docs696_REPORT.md` 等（历史）
- R686 旧报告（历史）：`build/recon/round686/s5_present686_REPORT.md`
