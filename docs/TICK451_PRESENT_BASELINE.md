# tick451 present (B) canonical-overlay 基准（Round 704，UNORM 5/6-bit bit-replication 修复后）

**定位（先读）**：本页记录的是 **present (B)**——`truedefault tick451 4K engine 截图` 对
`tick451 retail present PNG (same_run_4k.png)` 的**报告级像素基准**（report-only）。
它**不是**阶段 4/5 gate 通过，**不参与**任何 gate 判定，**不设 MAE/PSNR 门槛**，也没有用
oracle 图反推或调节任何参数、shader、默认值。数据级验收仍以
[STAGE4_FINAL.md](STAGE4_FINAL.md) / [STAGE4_STATUS.md](STAGE4_STATUS.md) 的 tick451 内存
数值 gate 为准；两者是**先后报告关系**，不是互相替代关系（见 §6）。

Round 704（含 Round 702 的 props 相位、Round 703 的 FLG 动画帧修复与 Round 704 的
UNORM 5/6-bit bit-replication 修复），**HEAD `8c588004`**：R704 fix `1a7ed03a` →
`8c588004`（base `d51a66e9`；4 files +219/−22）；lead test fix `8c588004`（1 file +6/−1，
只把 round320 tint 测试的 journal 期望改成也应用 `journal_snapshot_replication_fix`，
与上传路径一致）。其前 R703 fix `50013486` → `d51a66e9`（base `7c7521dd`；5 files +155/−46），
R702 fix `f8dd5a82` → `7c7521dd`（base `8ee34ebf`；2 files +144/−15）。本页的**当前基准**
是 **R704 fix 后**的 canonical-overlay 4K PNG（`build/recon/round704/r704_final_4k.png`，
sha256 `c4d49db4…`）；R703（`build/recon/round703/r703_anim_4k.png`，sha256 `30ac4e55…`）、
R702（`af1f0307…`）、R700、R698、R697、R696 及修前 canonical 作为历史对照保留。
R705 s5-docs 只更新文档（本页 + 四份状态文档）并用
`build/recon/round705/s5_docs704_stats.py` 只读复核 R704 数字（**36/36 contract checks**），
**未改 engine/config/gate 阈值，未跑 cargo，未按参考图调参**。worktree
`build/tmp/wt_g705_docs`（branch `g705-s5-docs`，base `8c588004`）。

## 0. TL;DR

| 项 | **R704（当前基准，`8c588004`）** | R703（`d51a66e9`） | R702（`7c7521dd`） | R700（`7d89a802`） |
|---|---:|---:|---:|---:|
| RGB MAE（8-bit） | **0.715688770**（report/commit 的 f32-mean；同一只读脚本 int16-diff f64 = **0.715688738**） | 0.717470060 | 0.718199428 | 0.720658115 |
| PSNR RGB | **38.540124 dB**（report 截断写 38.540123） | 38.539274 dB | 38.530108 dB | 38.478524 dB |
| max \|ΔRGB\| | **30** | 30 | 69 | 106 |
| 差异像素 / 占比 | **732,217 / 8.827848 %** | 772,723 / 9.316201 % | 773,086 / 9.320578 % | 773,771 / 9.328836 % |
| RGBA MAE | **0.536766553** | 0.538102545 | 0.538649571 | 0.540493586 |
| band y720–960 均值 | **0.0090744** | 0.0112359 | 0.0178002 | 0.039928 |
| band y720–960 >16 / >64 / max | **0 / 0 / 6** | 0 / 0 / 6 | 225 / 2 / 69 | 689 / 97 / 106 |
| band y960–1200 均值 / 份额 / >16 | **0.000141 / 0.002 % / 0** | 0.007236 / 0.112 % / 0 | 同 R700 | 0.007236 / 0.112 % / 0 |
| 全帧 >16 / >64 | **115,460 / 0** | 115,460 / 0 | 115,685 / 2 | 116,149 / 97 |
| 非云（y∉[240,720)）diff px | **12,466**（1→10,984、2→918、3→303、4→253、5→3、6→5，max 6） | 52,474（1→50,987） | — | — |
| 4K trace | **883 draws / 10,050 tris** | 883 / 10,050 | 883 / 10,050 | 883 / 10,050 |
| canonical gate numeric+raw | **7/7 PASS，pending [P208]** | 同 | 同 | 同 |

- **R704 的 4 步（已修）——UNORM 5/6-bit 展开从 round 改回 bit replication**：
  ① `nfs4-assets/src/fsh.rs::expand5`：`round(v*255/31)` → `(v<<3)|(v>>2)`；
  ② `nfs4-engine/src/retail_car_tint.rs::expand5`（HSV→ARGB1555 车漆 livery 输出）同改；
  ③ `nfs4-engine/src/lib.rs` 新增 `journal_snapshot_replication_fix(rgba)`，在
  `alloc_png_texture`（HUD main 的 slot0000/0217/0219 + 33 张 mirror snapshot）上传前把
  round 解码的快照值还原回 GPU 采样值；④ slot-216 车牌 atlas 在 roster 重排后、上传前套同一逆变换。
  根因证据（RDC 纹理，非参考图）：`same_run.rdc` event1474 的 image 1036（FLG1 32×32）与 FSH 59
  **replication 0 差**（round 54 px / 84 ch / max 1；`q<<3` 354 px / 1,055 ch / max 7）；
  image 7259（128×128 atlas）mip0 在 `round→replication` 逆变换后 **16,384/16,384 texel 全等**
  （R/B 5-bit、G 6-bit；R698 的 round 快照曾差 4,268 px）。22/36 张 HUD journal 快照被分类成
  5-bit（slot_0217 + 21 张 mirror snapshot）；4444 的 slot0000/0219 与 8 张全梯度不动；
  slot216 单独走 565 路径。结果：非云 diff px **52,474 → 12,466**（diff=1 50,987 → 10,984）、
  MAE **0.717470060 → 0.715688738**、PSNR 38.539274 → **38.540124 dB**、全帧 diff
  772,723 → **732,217**、band y720–960 mean 0.0112359 → **0.0090744**、band y960–1200
  18,016 → **352**、y0–240 1,979 → **105**；全帧 >16 **115,460 不变**（全在云带）、>64 0。
  HUD 框 y1680–2160 × x0–480 从 1,043 px / MAE 0.001509 变成 **0 diff**。
- **R703 的 FLG 动画规则（历史，仍生效）**：HILLS 只有 2 个 `animflags=43` 的 FLG 多边形
  （raw texture 59）；`material = raw + (dword_853B5C / (animflags>>3)) % (animflags&7)` →
  step 5 / count 3，tick451 `(451/5)%3=0 → content 59 = FLG1`（不是硬编码 FLG3/61）；
  改 `track.rs` + `scene.rs` + `lib.rs`（`TextureAnim` / `Batch.anim`）。band >16 225 → 0。
- **R702 的两条 props 规则（历史，仍生效）**：① 排序 = **4000 档 view-space z 深度桶**
  （`sub_523520` / `sub_523810`，a2 = 0/10/6/0，3999→0 远→近，horizon pin 前）；
  ② 分类 = **material flags bit4**（`mat[8]&4`，不是名字启发式）。详见 §2.2 / §2.3。
- **R704 后的残余（必须一起读）**：**非云 >16 = 0、非云 >8 = 0、非云 >4 = 8、非云 max 6**；
  **非云仍有 12,466 个 diff px**，直方图 **1→10,984、2→918、3→303、4→253、5→3、6→5**。
  剩余**几乎全部在天空绘制覆盖内**（按 trace 三角形覆盖、不看 depth）：**12,456 / 12,466
  被 sky-gradient quad（1×1）几何覆盖、11,916 / 12,466 被 cloud-texture quad 覆盖；
  两者都不覆盖（= P207 HUD 4d4a）只有 10 px**。→ 就是 lead 已接受的 240–720 云带同一套
  天空绘制（天空渐变 + 云带 quad）的尾巴，非天空仅 10 px；本轮没能再把它拆成
  “per-run 云内容”与“sky gradient 近似”。`NFS4_NO_FOG=1` 诊断只有 2,658 / 12,466 px 变化
  （全关后全帧 MAE 4.82）→ 排除 fog rounding。全帧 >16 115,460 **全在天空带**
  （y240–480 90,487 + y480–720 24,973），全帧 >64 = 0，全帧 max 30。所以**不能写“0 差异”**，
  只能写“非云 >16 = 0；剩 12,466 个 ≤6 级非云小差，绝大多数在天空覆盖内”。

## 1. 基准数字（canonical B + R702 props 相位 + R703 FLG 动画帧 + R704 UNORM replication）

R704 的值由 `build/recon/round705/s5_docs704_stats.py` 对 `r704_final_4k.png` 与同一 oracle
只读重算（`build/recon/round705/s5_docs704_stats.json`）；口径与
`tools/memory_recon/stage4_present_compare.py` 相同，**36/36 contract checks 为 true**
（复现 R704 report 的 MAE / PSNR / band mean / band diffpx / >16 / >64 / band max / 全帧 diffpx /
全帧 >16 / 全帧 max / 非云直方图 / 天空覆盖归因，复现 R703 的 MAE / diffpx / max / 非云 diff）。
**`diagnostic_only=true`、`stage4_report_eligible=false` 的 report-only 定位不变。**

> 口径说明：R704 report / commit message 打印的 **0.715688770** 是 `np.float32` 求和均值；
> 本页与 R703 页同一只读脚本用 int16 绝对差、float64 mean = **0.7156887377829219**
> （绝对误差和 17,808,626 ÷ (3840·2160·3)）。两者只差 3.2e-8，本文数字用后者，
> report/commit 的 f32 数字并列保留。PSNR 由 f64 MSE 9.10055764531893 得
> **38.540123559… dB**（→38.540124）；report 写 38.540123 是截断。

| 指标 | 值（R704 fix 后） |
|---|---:|
| 尺寸 / 像素数 | 3840×2160 / 8,294,400 |
| RGB MAE（8-bit channel 均值，int16-diff f64） | **0.7156887377829219**（report/commit f32 mean **0.715688770**） |
| RGBA MAE | 0.5367665533371914 |
| per-channel MAE R / G / B / A | 0.735812355 / 0.735566768 / 0.675687090 / 0.0 |
| RGB MSE（8-bit） | 9.10055764531893 |
| PSNR RGB | **38.54012355924318 dB**（→38.540124） |
| max \|ΔRGB\| | **30** |
| RGB 差异像素 / 占比 | **732,217 / 8.827847704475309 %** |
| RGBA 差异像素 / alpha-only diff | 732,217 / 0 |
| rgb_exact / rgba_exact | false / false |
| pixel-max-channel diff 百分位 p50/p90/p99/p99.9/max | 0 / 0 / 18 / 25 / 30 |
| 全帧 pixel-max-channel >0/>1/>3/>7/>15/>31/>63/>127 | 732,217 / 663,992 / 567,010 / 403,287 / 137,663 / 0 / 0 / 0 |
| 全帧 pixel-max-channel **>16 / >64** | **115,460 / 0** |
| 全图 RGB 绝对误差和 | **17,808,626**（R703 17,852,951，−44,325） |
| 差异 bbox（inclusive x0,y0,x1,y1） | [8, 21, 3762, 2057] |
| 有差异的行 / 列 | 1,032 / 2,836 |
| 240 px tile 有差异 | 119 / 144 |

Band / HUD 复核（同一只读脚本；误差份额 = 该带 RGB 绝对差之和 / 全图 RGB 绝对差之和
**17,808,626**）：

| 带（y 范围，全宽 3840） | RGB MAE | 全局误差份额 | 带内差异像素占比 | 差异 px | >16 px | >64 px | band max |
|---|---:|---:|---:|---:|---:|---:|---:|
| y0–240 | 0.000040509 | 0.001 % | 0.011 % | 105 | 0 | 0 | 1 |
| y240–480 | 4.170918692 | 64.754 % | 40.242 % | 370,871 | 90,487 | 0 | 30 |
| y480–720（云带） | 2.260920862 | 35.101 % | 37.856 % | 348,880 | 24,973 | 0 | 27 |
| **y720–960**（R702/R703 修复区） | **0.009074436** | **0.141 %** | 1.284 % | **11,834** | **0** | **0** | **6** |
| **y960–1200**（车区） | **0.000141421** | **0.002 %** | 0.038 % | **352** | **0** | **0** | **6** |
| y1200–1440 | 0.000013383 | 0.000 % | 0.004 % | 36 | 0 | 0 | 1 |
| y1440–1680 | 0.000035807 | 0.001 % | 0.007 % | 61 | 0 | 0 | 2 |
| y1680–1920 | 0.000030744 | 0.000 % | 0.005 % | 45 | 0 | 0 | 2 |
| y1920–2160 | 0.000022786 | 0.000 % | 0.004 % | 33 | 0 | 0 | 1 |
| **HUD 框 y1680–2160 × x0–480** | **0.000000** | **0.000 %** | **0.000 %** | **0** | 0 | 0 | — |

- **天空带 = 99.855 % 份额**（y240–480 64.754 % + y480–720 35.101 %），sky 的 >16 像素 =
  90,487 + 24,973 = **115,460** = 全帧 >16（**全帧 >64 = 0**）。
- **非云（y 在 240–720 之外）**：diff **12,466 px**、份额 0.145 %（abs sum 25,876）、
  max 6、>4 **8**、>8 **0**、>16 **0**；max-channel diff 直方图
  **1→10,984、2→918、3→303、4→253、5→3、6→5**（合计 12,466）。
- **y720–960**：diff 11,834、mean 0.009074436、share 0.141 %、>8 0、>16 0、>64 0、max 6
  （R703：16,658 / 0.011235894 / 0.174 % / max 6）。
- **y960–1200**：diff **352**（带内 0.038 %）、mean **0.000141421**、share **0.002 %**、
  max 6、>16 0、>64 0（R703：18,016 / 0.007235605 / 0.112 %）。
- **y0–240**：diff **105**、mean 0.000040509、max 1（R703：1,979 / 0.000834418）。
- **HUD 框**（y1680–2160 × x0–480）：**0 diff**（R703：1,043 px、MAE 0.001509、share 0.0058 %）。
  这是 R704 第 3/4 步（HUD journal 快照 + slot-216 车牌 atlas）的直接结果。
- 与 R703 逐像素（非云区）：**40,030 px 变好、21 px 从 0→1 变差**（全部 ≤1 级，bbox
  x88..2711 y107..1190，多数在 y960–1200 18/21）；共有 40,600 px 像素值有变化（含云带内）；
  没有 >1 级变差（`s4_diff1_704_REPORT.md` §5.2）。
- 历史对照（只列本页比较过的）：
  - **R703 FLG 动画帧**（HEAD `d51a66e9`）：MAE 0.717470060 / RGBA 0.538102545 /
    PSNR 38.539274 dB / diff 772,723 / 9.316201 % / max 30 / total abs 17,852,951；
    band y720–960 mean 0.011235894、share 0.174 %、diff 16,658；band y960–1200
    0.007235605 / 0.112 % / 18,016；非云 52,474（1→50,987）。
  - **R702 props 相位**（HEAD `7c7521dd`）：MAE 0.718199428 / RGBA 0.538649571 /
    PSNR 38.530108 dB / diff 773,086 / 9.320578 % / max 69 / total abs 17,871,100；
    band y720–960 mean 0.017800203、share 0.275 %、diff 17,021、>16 225、>64 2。
  - **R700 draw-order fix**（HEAD `7d89a802`）：0.7206581147119342 / RGBA 0.540493586 /
    PSNR 38.478524 dB / diff 773,771 / 9.328836 % / max 106 / total abs 17,932,280；
    band y720–960 mean 0.039928、share 0.616 %、diff 17,706、>16 689、>64 97、max 106。
  - R698 0.720844184 / 38.476477 dB / 773,983 / 9.331392 %；R697 0.721166651 / 38.472363 dB /
    774,214 / 9.334177 %；R696 0.723110653 / 38.411313 dB / 774,848 / 9.341821 %；
    修前 canonical 0.795548603 / 37.391125 dB / 809,939 / 9.764890 %；
    R686 v6d 1.024205769。

## 2. 归因/修复链：R700 → R702 → R703 → R704

R704 的基准是四轮修复叠加：R700 的 **retail 逐 road-block draw order**（仍生效）、
R702 的 **props 相位（cutout 分类 + 4000 档 depth bucket）**（仍生效）、R703 的
**FLG 动画帧**（仍生效）、R704 的 **UNORM 5/6-bit bit-replication**
（FSH + car tint + journal 快照 + slot-216 atlas）。全部来自反编译 + 内存 dump /
journal / RDC 数值证据，**没有 oracle draw 号硬编码，也没有按参考图调参**。

### 2.1 R700 仍生效：逐 road-block 表序

oracle 前段静态 block run = `block[133].nbdData` 有效 entry 表顺序按 `view0_pass` 过滤 →
**`0,1,2,3,4,5,6,133,134,135,7`**（不是 block index 升序）；每 block 内 static 按 texture 升序，
然后紧跟该 block 的 chunk-6 标线（每 VRoad 行 **centre(slot7)→edge(slot1)**，per-row batch）。
`track.rs` 的 `TrackBatch.block` / objects 独立 `obj_buckets` / 每 `(block,texture)` 一个 batch，
`lib.rs` 的 `build_frd_marking_rows`、per-frame `scene_order` sector 规则、TRF2 depth-sort 修正
都在 R702/R703/R704 后保留。R698→R700：band y960–1200 的 29 个 >16 清零（18,016 diff、max 6）。

### 2.2 R702：props 相位的两条规则（历史，仍生效）

**规则 1 — 排序：4000 档 view-space z 深度桶（不是距离，不是 texture，也不是文件序）**

- `sub_434690`（chunk polygon）与 `sub_436A20`（XObj record）只把 64B draw record 追加到
  6 条链表；`sub_523520` 按 **record 的平均 view-space z** 入
  `dword_8702B4` 的 4000 个深度桶
  `bucket = clamp(int((avg_z − a2 + 6.0) * 8.0), 0, 3999)`；
  `sub_523810(a1=1)` 从 **bucket 3999 递减到 0（远→近）** 串成链表，桶内保持追加序。
- 4 条 chunk 链表 → `a2` 的取值（`sub_435080` / `sub_435A30` 的 disasm）：
  list0 `flt_86FAA0=0.0`；list1 `flt_86FAA8=10.0`；list3 `flt_86FAAC=6.0`；
  list2 `flt_86FAA4=0.0`。`dword_8287C8!=0`（tick451）时 `flt_86FAB0=6.0`。
  523520 的调用顺序 0,1,3,2；同桶内这就是插入序。
- 平均 z 用 record 的 4 个顶点（tri 为 3 个）的 `*(float*)(vertex+8)`，**不是**欧氏距离/
  `1/rhw`。两个全局 kind-1 horizon 对象（`dword_64F194` / `dword_64F19C`，GRB1 32 tri +
  GRD1 10 tri）由 `437770` 末尾 `436A20` 追加到 list2 尾部、clamp 到 3999 → 最先画。
  `mat[8]&0x40` 的 1600 档桶（`sub_523340`/`sub_523450`）是 phase 529F00 的特殊 list，
  HILLS tick451 为空，与 props 无关。
- 验证：用 oracle v4 vertex buffer 的 `rhw=1/viewZ` 按上述 `a2` 复算 83/138 matched props
  的 bucket：按 od 序列 **0 个下降违反**（75 个有 chunk 的）；不带 `a2` 的 plain avgZ 有
  44 个违反。多 record 合并的 draw 在 draw 级平均 z 上不能当 bucket。

**规则 2 — 分类：material flags bit4（`mat[8] & 4`），不是名字**

- `sub_5334F0` 建材质：`byte[a3+8]=0`；`sub_533370` 的 `v15` 由 `sub_532920` 的转换 helper
  写——`sub_530430` 在任意 texel 的 alpha nibble == 0 时 `*a7=1`；若 `v15!=0` →
  `flags|=4; byte9=0xFF`；否则 `byte9=byte_8AA350++`（load-order key）。即
  “**解码后的纹理有 alpha==0 的 texel**”。
- pairfinal dump（tick559）`0x64F9D0 + 12*i` 表实测 flags&4 共 **42 项**，映射后的名字 =
  oracle props 名集合（FNC1/INF2/TRF1/2/TRE1/2/TRB1..4/LMP1/LMP4/FLG3/IGAT/STR1/SSBK/SSMX
  等），**不含 STRF**；用 HILLS TR0.QFS 的 FSH 8-bit palette alpha 逐项复算 **148/152
  一致**（4 个不一致是 1×1 HZ02/04/05/07 lane 纹理，engine skip）。
- 结果：`alpha_test=true` 的 59 个 batch / 336 tri；336 + horizon 42 = **378 = oracle props tri**。

**实现（commit `f8dd5a82` → 合入 `7c7521dd`；2 files +144/−15）**

- `crates/nfs4-assets/src/track.rs`：`load()` 建 `texture_cutout: Vec<bool>`；`flush_batches`
  用 `alpha_test = texture_cutout[texture]` **替换**原来的名字启发式。
- `crates/nfs4-engine/src/lib.rs`：`retail_props_sorted` 标志；在
  `self.frd_markings_active && self.sector_rule_outcome.is_some()` 路径内：每 block 静态段
  filter 加 `!self.scene.batches[i].alpha_test`；全部 block 之后：`props = not placed &&
  (alpha_test || horizon)`；horizon 先（= bucket 3999 clamp），其余按 batch 顶点（去重、
  view-z>0）的平均 `(pos−cam)·forward` 降序、stable；之后把仍 `not placed` 的按原序 append；
  `!retail_props_sorted` 时保留旧的 TRF2 depth-sort + R328 INF2 move-to-end 修正。
- 回归：4K band y720–960 >16 **689 → 225**、>64 **97 → 2**、mean 0.039928 → **0.0178002**、
  diff 17,706 → **17,021**；MAE 0.720658115 → **0.718199428**；全帧 max 106 → 69。

### 2.3 R703：FLG 动画帧（历史，仍生效；不是硬编码的 FLG3）

- HILLS TR.FRD 全 34,995 个 polygon 里 `animflags != 0` 的**恰好 2 个**：block0 chunk7 poly1 /
  block1 chunk7 poly20，都是 `texture=59`（raw，FLG1）、`texflags=0x8000`、`animflags=43`。
- `re/decompiled/all/00434690_sub_434690.c`：`animflags`（v22+12）非 0 且
  `texflags & 0x20 == 0`（不是 UV-scroll 分支）时，64B record 的材质指针 =
  **`raw + (dword_853B5C / (animflags>>3)) % (animflags&7)`**。
  HILLS animflags=43 → step = **5**、count = **3**（FLG1/FLG2/FLG3）；
  tick451 → `451/5 = 90`，`90 % 3 = 0` → **raw 59 + 0 = content 59 = FLG1**。
  `dword_853B5C` 是 64Hz sim tick（engine `sim_clock.ticks()`；captured tick 冻结在 451）。
- 旧实现 `polygon_content_index(raw, animflags)` 有 `raw==59 && animflags==43 → 61` 的
  Round 309 硬编码特例；本轮删掉该特例。
- RDC 数值证据：`qrenderdoc` 从 `same_run.rdc` event1474 导出 image 1036（32×32，
  R8G8B8A8_UNORM，mipLevels 1）；与 HILLS `TR0.QFS` FSH entry 59 **FLG1 1024/1024 texel
  全等**，FLG3(61) 差 353 texel、FLG2(60) 也不等；sampler 159 与 pipeline 327 与 engine 一致。
- **实现（commit `50013486` → 合入 `d51a66e9`；5 files +155/−46）**：`track.rs` 新增
  `TextureAnim { raw, step, count }`（`frame(tick) = (tick/step)%count`、
  `content_at(tick) = frd_texture_to_content_index(raw+frame)`）、`TrackBatch.anim`；
  `scene.rs` `Batch.anim` + `Mesh::append` 透传；`lib.rs` draw loop 用 `self.sim_clock.ticks()`
  算 `tex_key = "tr:{content_at(tick)}"`。新单测
  `flg1_animflags43_animation_formula_matches_both_captures`（451→59、455→60、460→61、
  465→59、554→61、555→59）。
- 回归：band y720–960 >16 **225 → 0**、>64 **2 → 0**；MAE 0.718199428 → **0.717470060**；
  band mean 0.0178002 → **0.0112359**；全帧 diff 773,086 → 772,723、max 69 → 30；
  R702→R703 PNG 差分 382 px（bbox 1681..1754 × 864..885，max 69，全在 y720–960）。
- 诚实 note：dump 时的 `dword_853B5C` 直接代入 5 个旧 journal 帧有 3 个对上（466/468→slot104、
  674→slot106）；pairfinal 559 记 slot106 需要 tick 550–554，inputlive 669 记 slot106 需要
  674–679——dump tick 与缓存 draw list 建立时的 tick 可能差约 5 tick ≈ 1 帧，没有 per-draw tick
  戳，无法进一步钉死。这不影响 tick451：RDC 纹理 + 公式 + 像素三点一致。

### 2.4 R704：UNORM 5/6-bit 展开 = bit replication（不是 round）

**根因（一句话）**：R327 把 5-bit UNORM 的 8-bit 展开从 bit replication 改成了
`round(q*255/31)`，依据是 “journal GPU shadow” PNG；但那些 PNG 是 **round 解码出来的快照**。
同 run RDC 里 GPU 真正采样的纹理是 **bit replication** `(q<<3)|(q>>2)`。快照差 1 LSB
（q=3,7,24,28），再经纹理过滤/blend 扩散成全帧 1 级差。同样的 round↔replication 问题还存在
于 car tint 的 ARGB1555 输出、22 个 HUD journal 快照纹理、以及 embedded 车牌 atlas
（R/B 5-bit、G 6-bit）。详见 `build/recon/round704/s4_diff1_704_REPORT.md`。

**数值证据（全部是 RDC 纹理 / 值域，不是参考图调参）**

- FLG1（`same_run.rdc` event1474 image 1036，32×32）对 HILLS `TR0.QFS` FSH 59 调色板原始
  5-bit 值：`q<<3` 差 354 px / 1,055 ch / max 7；`round(q*255/31)` 差 54 px / 84 ch / max 1；
  **`(q<<3)|(q>>2)` 差 0 px / 0 ch** → oracle GPU 采样值 = replication。
- 车牌 atlas（`same_run.rdc` image 7259，128×128，mips 8）：R698 用 round 快照差 4,268 /
  16,384 px（max 1）。把每个通道 `v → q = round(v*N/255)`（N=31/63，round 值域单射、无损可逆）
  再 bit-replication 后，对 oracle mip0 **16,384 texel 逐通道全等**（alpha 也不变）。
- `journal_snapshot_replication_fix(rgba)`：对每个 channel 收集 8-bit 值集（>64 种 → 全 8-bit
  梯度，跳过）；值集 ⊆ `round5 set` → `v → q = round(v*31/255)` → `(q<<3)|(q>>2)`；
  ⊆ `round6 set` → `q=round(v*63/255)` → `(q<<2)|(q>>4)`；4-bit（17 的倍数，HUD font/atlas
  的 4444）和全 8-bit 梯度原样不动。实测转换 **22 / 36** 张加载纹理：slot_0217 + 21 张 mirror
  snapshot（0110/0111/0112/0122/0125/0126/0130/0158/0166/0167/0168/0192/0185/0173/0171/
  0116/0115/0183/0186/0174/0184；都是 `555`/`555+alpha=0/255`）；slot0000/0219（4444）与
  8 张 gradient 不转换；slot216 由第 4 步单独走同一函数（分类为 `565`：R/B=5bit、G=6bit、
  alpha 全 255）。

**4 步（`s4_diff1_704_REPORT.md` §3；每步都只改“上传前把快照值还原成 GPU 采样值”）**

| 步 | 改动 | 非云 diff px | 影响的 band |
|---|---|---:|---|
| R703 base | — | 52,474 | — |
| **1** | `nfs4-assets/src/fsh.rs::expand5`：`round(v*255/31)` → `(v<<3)\|(v>>2)` | **22,393** | 720–960 16,658→11,844；960–1200 18,016→8,395；1200–1440 13,053→36；1440–1680 896→61；1680–1920 1,839→45；0–240 不变 |
| **2** | `nfs4-engine/src/retail_car_tint.rs::expand5`（HSV→ARGB1555 车漆 livery 输出）：round → replication | **14,608** | 960–1200 8,395→620；其余几乎不变 |
| **3** | 新增 `journal_snapshot_replication_fix(rgba)`；`alloc_png_texture`（HUD main slot0000/0217/0219 + 33 张 mirror snapshot）上传前做 round→replication 逆变换 | **12,734** | 0–240 1,979→105；240–720 719,917→719,751（>16 仍 115,460） |
| **4** | slot-216 plate atlas：roster 重排后、上传前套同一逆变换 | **12,466** | 960–1200 620→352 |

**实现（commit `1a7ed03a` → 合入 `8c588004`；4 files +219/−22）**

| file | 改动 |
|---|---|
| `crates/nfs4-assets/src/fsh.rs` | `expand5` round → replication + 注释 + 单测 `gpu_unorm5_expansion_is_bit_replication` |
| `crates/nfs4-engine/src/retail_car_tint.rs` | `expand5` round → replication，module doc / 单测断言 `expand5_uses_gpu_bit_replication` 更新 |
| `crates/nfs4-engine/src/lib.rs` | 新增 `journal_snapshot_replication_fix`；`alloc_png_texture` 与 slot216 上传前调用；`journal_snapshot_replication_tests` 3 条；`round320` tint 测试的 journal 期望由 lead fix `8c588004` 改为也应用同一逆变换（1 file +6/−1，test-only） |
| `crates/nfs4-engine/src/retail_runtime_layers.rs` | R698 atlas 注释更新（1-LSB 成因 = 已知 5/6-bit 展开） |

- 回归：非云 diff px **52,474 → 12,466**、diff=1 50,987 → 10,984、MAE
  0.717470060 → **0.715688738**（report f32 0.715688770）、PSNR 38.539274 → **38.540124 dB**、
  全帧 diff 772,723 → **732,217**、band y720–960 mean 0.0112359 → **0.0090744**、
  band y960–1200 18,016 → **352**、y0–240 1,979 → **105**；全帧 >16 **115,460 不变**（全在云带）、
  >64 0；HUD 框 y1680–2160 x0–480 **0 diff**。
- gate：canonical default **numeric+raw PASS 7/7 不变**、pending `[P208]`、
  `status PARTIAL_NOT_READY`；tests `nfs4-assets --lib` **45 passed / 0 failed / 1 ignored**、
  `nfs4-engine --lib` **278 passed / 0 failed**（未跑 workspace test，未动 nfs4-align）。

## 3. 残余与未归因（R704 后）

1. **非云 >16 = 0，但非云不是 0 差异**：非云（y 在 240–720 之外）diff **12,466 px**，
   max 6；逐像素 max-channel 差 **1→10,984、2→918、3→303、4→253、5→3、6→5**；
   >4 只有 8 px、>8 0、>16 0。按 trace 三角形几何覆盖（不看 depth）归因：
   **12,456 / 12,466 被任一 sky-gradient quad（5c052 的 1×1 tex quads）覆盖、11,916 / 12,466
   被任一 cloud-texture quad（5c052 64² 或 P208 92cde 64²）覆盖；两者都不覆盖
   （= P207 HUD 4d4a）只有 10 px**。→ 剩余就是 lead 已接受的 **240–720 云带同一套天空绘制**
   （天空渐变 + 云带 quad）的尾巴，非天空仅 10 px。本轮没能再把它拆成 “per-run 云内容”与
   “sky gradient 近似”（sky gradient 是旧参考调参路径，不是 memory-derived 的数字；没有新的
   oracle 纹理证据可以进一步判）；非天空源本轮未再找到。**已排除 fog**：`NFS4_NO_FOG=1`
   的 4K 里 12,466 个残余像素只有 2,658 个变了（且 fog 全关后全帧 MAE 4.82）→ 绝大多数残余在
   fog 量≈0 的地方，不是雾公式 rounding；`NFS4_NO_FOG` 只做诊断，未进默认路径。
   （`r704_owner.py` 的 topmost-owner 排序：d93 7,483 / d94 1,918 sky panorama 64² 云带共
   9,401、d882 1,690 additive glow（其下垫的是天空）、d426 393 等；owner 模型不含 alpha test
   /discard 与 blend 语义，只用于统计“最后贡献者”，不单独当根因。）
2. **云带未归因闭合**：y240–480 share **64.754 %**、y480–720 **35.101 %**（合计 99.855 %），
   云带 >16 共 **115,460**（90,487 + 24,973），全帧 max 30 也在云带。按既有口径是
   per-run 云（report-only）。
3. **其余小差**：y0–240 diff 105 / max 1、y1200–1440 36 / max 1、y1440–1680 61 / max 2、
   y1680–1920 45 / max 2、y1920–2160 33 / max 1；HUD 框 y1680–2160 x0–480 **0 diff**；
   这些都是上述同一批 ≤6 级非云小差，没有新的 >16。
4. **历史残余（已归零的 >16 尾巴）**：R700 有 y720–960 **689** 个 >16（bbox
   x1683..2254 y864..950，起步倒计时灯区，当时 UNKNOWN）；R702 用 props 相位把 689 降到
   **225**；R703 用动画帧公式把 **225 降到 0**。这些 >16 现在都已归因并修复；
   R704 只把剩下的 ≤1 级小差从 52,474 降到 12,466。
5. **non-claim**：0.715688738（report f32 0.715688770）只是 report-only 像素差继续变小
   （>16 的全帧 = 115,460 全在云带；非云 >16 = 0）；不是数据级 gate 通过，不是参考图门槛通过
   （参考图仍 R686 的 53.018380 / 40.629711 / 41.529386，本轮未重跑），也不是“0 差异”。

## 4. 来源 / 工件 / sha256

| 工件（相对 repo root，均在 gitignored 的 `build/` 或已 tracked 的 `docs/data/`） | 大小 | sha256 |
|---|---:|---|
| **R704 final engine PNG** `build/recon/round704/r704_final_4k.png`（3840×2160 RGBA） | 3,670,104 B | `c4d49db4ca9a56c9ba40b2c11ac7ca30fc81e8e5c4e55c18b19666280aa71a06` |
| **R704 gate JSON** `build/recon/round704/r704_final_gate.json` | 75,540 B | `2514d573af0b63908adbbe793ab6cbc38bdce147187d1004c005d03df8f3b555` |
| **R704 4K trace** `build/recon/round704/r704_final_4k_trace.bin`（883 draws / 10,050 tris） | 1,070,760 B | `1c8e4b72949ce4ea4202f4c8952c207c51dbdae145b6312d5dd1fa7fc62731d2` |
| **R704 gate trace** `build/recon/round704/r704_final_gate_trace.bin` | 1,070,760 B | `75343c7112cc101c72ff585a793d5889941b55c65e57ae9433268db0bf41d3c2` |
| R704 batches `build/recon/round704/r704_final_4k_batches.jsonl` | 1,862,337 B | `25c8a38429ccaae880eaef163434afa7af8b43e38d4df4d7eefc509b394f9a18` |
| R704 4K env `build/recon/round704/r704_final_4k_env.json` | 6,308 B | `f86cdbaa5610ffd33754f2ccf253d210d1143fab4a1821f4ae3a056359f59432` |
| R704 4K state `build/recon/round704/r704_final_4k_state.json`（sim_tick 451） | 185 B | `adef8ef91d98eb31f61abe032eca7cda1b5da1ddbdb90a87c229d33dcac2e553` |
| R704 4K run log `build/recon/round704/r704_final_4k_run.log` | 54,587 B | `e3fade822bc88d61322e0bd2a380cc71c3c1fff57a707ba4a23da3bd01af5c76` |
| R704 gate log `build/recon/round704/r704_final_gate.log` | 1,271 B | `bd3f02074e122ad58906fc2ff8cb7666374bf9047edfa48913fc23160a8625a9` |
| R704 gate env `build/recon/round704/r704_final_gate_env.json` | 6,080 B | `059f2e8dc172e4af601e5a9d22b3100e9a151a4ef2217c97ed864daa3491722f` |
| **R705 read-only stats** `build/recon/round705/s5_docs704_stats.json`（36/36 checks） | 13,825 B | `23d5483204a76f898ccd391a7157f4f8dda54758f54eb415cf044b59ec928d9f` |
| R705 stats script `build/recon/round705/s5_docs704_stats.py` | — | `70e3864272326806521fe4da091024c22d4f4f6433a11835a74e452ee200f38f` |
| **R703 final PNG**（历史）`build/recon/round703/r703_anim_4k.png` | 3,668,928 B | `30ac4e5589e8fd9aea7a07943f56b522fa2559f53fe1b69d0239d8454153b3c8` |
| **R703 gate JSON**（历史）`build/recon/round703/r703_anim_gate.json` | 75,546 B | `e92fae58423e6eb2ad5416358031c6b67ffa9a891fac43af26dfc3619b22e989` |
| **R702 final PNG**（历史）`build/recon/round702/r702_v3_4k.png` | 3,668,928 B | `af1f03074b06d77fd5b478d86f3dd895f90a7145e0af8a8045929681d38ae262` |
| oracle PNG `build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png`（3840×2160 RGBA） | 5,268,624 B | `5a48141e7cd33c00a641008b871e2ab6a562d541c9c5f2c089f4ad067fb34f91` |
| R704 report `build/recon/round704/s4_diff1_704_REPORT.md` | — | `b5b739786b1a011b2c3b787aee61c29469c64c8df56d6b69c3affaa91a073150` |
| R704 stats `build/recon/round704/r704_stats.json`（4 步中间数字） | 2,242 B | `8e161f92d679e7b1ae8f632ac1d5c4c46957175d689b64b28a59e30e621206c6` |
| R703 report `build/recon/round703/s4_flg3703_REPORT.md` | — | `a61f7cdbb0fbac8726ad010cd67d87db4d920694803147bf3d2b98e71cf5ce47` |
| R702 report `build/recon/round702/s4_props702_REPORT.md` | — | `f3ab8cfdc24a3a98f9499c4738b4da644c9d2e1bbc485cceb4f006c1036f62b7` |
| R705 docs report `build/recon/round705/s5_docs704_REPORT.md` | — | — |

- oracle 来源：`build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png`（tick451 retail
  present；由 R505 `same_run.rdc` / `verify.json` 的 same-run 证据确定）。
- **R704 final run 状态**：`r704_final_4k_state.json` 是 `sim_tick 451`（lap 1/2、position 8、
  countdown 0.953125 s；gate state 同；sha256 与 R703 state 完全相同）。4K run env 来自
  `build/recon/round696/canonB_env.json` + overlay 重定向 + trace/batches 路径
  （`r704_final_4k_env.json`），gate env 来自
  `build/recon/round692/s4_gammadef692_canon_env.json` 去 `RIVAL_EXTRA_PARTS` /
  `PRIMARY_K` / `HUD_CANVAS_WIDTH`（`r704_final_gate_env.json`）。4K 用
  `configs/state_bridge_grid.yaml`、3840×2160、`--frames 2`。
- R704 gate 的 numeric/status leaf 与 R703 gate 逐字段相同；只有 `/inputs` 路径与
  engine pipeline hash 不同（新 binary/进程）；P327 matched 6555/6555、P328 1805/1805、
  P447 512/512、P448 28/28、P537 34/34、P538 2/2、P207 composite 1008。P208 仍
  `NOT_COMPARED`。
- **trace 解析**：R704 4K trace = 883 records / 10,050 tris（与 R703、R702、R700 相同）；
  R704 只改纹理的 8-bit 值（上传前重展开），draw/三角形/索引集合不变。

## 5. 复现命令

```bash
# cwd = D:/GitHub/nfs4
# 1) R704 4K present（worktree binary；脚本不跑 cargo）
python build/recon/round704/r704_run.py final 4k

# 2) R704 gate（960×540；canonical env）→ trace，再用 v4 gate 工具出 JSON（exit 1 同改前）
python build/recon/round704/r704_run.py final gate
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round704/r704_final_gate_trace.bin \
  --v4-vb build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin \
  --meta build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl \
  --out-json build/recon/round704/r704_final_gate.json

# 3) 只读重算本页 §1 的 metrics + band/HUD + 非云直方图 + 天空覆盖归因（36/36 checks；old=R703）
python build/recon/round705/s5_docs704_stats.py
```

- 不使用任何 reference image 调参；R702/R703/R704 未改 `configs/state_bridge_grid.yaml`、
  compare 工具、gate 阈值或 raw 判据；R705 s5-docs 未改文档之外的任何 tracked 文件。
- 旧的 R703/R702/R700/R698/R697 对比图与标题数字只对应历史 PNG，保留为历史；本页只记录
  `s5_docs704_stats.json` 的统计数字和图片 sha256。

## 6. 与「数据级 gate 7/7 raw PASS」的关系

- **数据级 gate（R704，`build/recon/round704/r704_final_gate.json`，sha256 `2514d573…`）**：
  `numeric_pass_pipelines` = **P207, P327, P328, P447, P448, P537, P538**（7 条）；
  `raw_bit_pass_pipelines` = **同一组 7 条**（“numeric+raw PASS 7/7”）；
  `pending_pipelines` = **[P208]**；`raw_bit_pending_pipelines` = **[]**；
  `missing_in_scope_pipelines` = `[]`；`out_of_scope_pipelines` = `[P551]`；
  **`ready=false`，`status=stage4_v4_gate PARTIAL_NOT_READY`**。与 R703 gate 的 numeric/status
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
  - “present MAE 0.715688738 < 某阈值所以 PASS” —— **没有 MAE 门槛**；既没有定义通过线，
    也没有把像素指标拿来做参数/算法选择（R704 的 4 步全部由 RDC 纹理值与反编译/值域证据
    决定，每步都是“快照值 → GPU 采样值”的还原）；
  - “非云 >16 = 0” ≠ “present 0 差异”：非云还有 12,466 个 ≤6 级 diff px（其中 10,984 个
    diff=1），其中 12,456 在 sky-gradient quad 覆盖内、10 px 非天空；云带 >16 115,460 仍未
    归因闭合；
  - “legacy `scripts/check_stage4_dense.sh --mode target` 打印 PASS” ≠ 现代 `ready=true`；
    `ready=true` 要求所有 in-scope THRASH pipeline（含 P207、P208、P327、P328、P447、P448、
    P537、P538）都 present 且 numeric PASS 且 raw-bit PASS。当前 P208 未比较，所以仍是
    `PARTIAL_NOT_READY`。
- 因此本基准只是把 **tick451 present (B) 的 report-only 参考数字** 固定为 canonical overlay +
  四轮 fix（R700/R702/R703/R704）版本（0.715688738 / report f32 0.715688770）；数据级验收
  口径不变，gate 阈值/配对/raw 判据未动。

## 7. 相关文档

- [STAGE4_FINAL.md](STAGE4_FINAL.md) §5（present 段；Round 704 基准）
- [STAGE4_STATUS.md](STAGE4_STATUS.md) §4（present / 参考图报告）
- [STAGE5_FINAL.md](STAGE5_FINAL.md) §1.5（同 HEAD present；Round 704 基准）
- [PHASE_STATUS.md](PHASE_STATUS.md)（阶段 5 数字索引）
- [HANDOFF_2026-12-21_ROUND702.md](HANDOFF_2026-12-21_ROUND702.md)（R702 props 相位交接）
- Round 704 UNORM bit-replication 报告：`build/recon/round704/s4_diff1_704_REPORT.md`
- Round 703 FLG 动画帧报告：`build/recon/round703/s4_flg3703_REPORT.md`
- Round 702 props 相位报告：`build/recon/round702/s4_props702_REPORT.md`
- Round 700 retail 逐 road-block draw order 报告：`build/recon/round700/s4_draworder700_REPORT.md`
- Round 704 s5 文档报告：`build/recon/round705/s5_docs704_REPORT.md`
- Round 703 s5 文档报告：`build/recon/round704/s5_docs703_REPORT.md`
- Round 696–700 s5 文档报告：`build/recon/round696/s5_docs696_REPORT.md` 等（历史）
- R686 旧报告（历史）：`build/recon/round686/s5_present686_REPORT.md`
