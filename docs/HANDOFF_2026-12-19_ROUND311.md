# Round 311 交接：GRB1/quad三角化/对手车 runtime layers；dense仅1 journal-only，294 pair错

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段1/2/4仍 **partial**，
阶段3强制，阶段5 **未开始**。全程无参考图/MAE/SSIM/截图调参；数据全部来自
journal/RVX/FRD/反编译/原始FCE+TGA。

## 1. 阶段2：新批次 +118 verified / +41 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch173.rs` | 19 | 36 | 18 |
| `retail_align_batch174.rs` | 49 | 2 | 16 |
| `retail_align_batch175.rs` | 50 | 3 | 22 |

- 已合并159行到 `docs/FUNCTION_ALIGNMENT.md`，`function_inventory.json`：
  **1992 verified / 3626 untouched / 751 out_of_scope**（总6369），
  `missing_ledger_names=[]`；纯 partial **123** 条（不计verified）。
- `cargo test --workspace`：**1088 passed / 0 failed**；engine/assets
  `clippy --no-deps` 无 hard error；新批次56个数值测试。
- batch173 有大量 partial（36）因为尾部外部回调/vtable/render-state 没有建模；
  不硬标verified。batch175 保留 `sub_530530` 原版意图 bug 的表达式并局部
  `#[allow(clippy::bad_bit_mask)]`。

## 2. 阶段4：本轮已关闭的三类差异

### 2.1 GRB1 缺层：global XObj kind1 默认被环境变量gate跳过

- 83个GRB1 journal_only来自 `frd.global_objects[0][0]`（global XObj chunk0
  object0，type1，26顶点/19poly，raw65→content65 GRB1，texflags/anim=0），
  journal draws1516..1531 ↔ poly0..12,16..18；poly13/14/15未画。
- engine `track.rs::load` 原 `if obj.kind==1 && NFS4_HORIZON_OBJ || kind2/3/4/6`
  默认跳过全部8个global kind1。已**无条件发射 global kind1**。
- 结果：dense 240×136 GRB1 journal_only **83→0**；120×68/random journal_only→0；
  exact-top中缺GRB1层49点→0、材质集合相等11→60。副作用：多画global obj3/4/6/7
  （texflags16，journal未画），但engine_only top仍0、top pair不因horizon改变；
  是否按mirror/winding过滤仍UNKNOWN，未硬编码。

### 2.2 retail quad 三角化：v1–v3 对角线

- journal slots54..196的quad draw→FRD顶点排列：**1006/1006无歧义draw=(v1,v0,v3,v2)**
  （另2个draw候选并列同时含两种；无一draw要求v0-v2）。retail triangles=
  `(v1,v0,v3)+(v1,v3,v2)`，对角线v1-v3；旧v0-v2 fan+面积启发式已删。
- `track.rs::emit_polygon`改为retail顺序，新增 `retail_quad_triangulation_tests`；
  exact-top三角形62→**863**。
- RN03剩1点 `(952,563.82)` journal draw1374=block135 chunk9 poly0（v47,46,42,43,
  raw87→content88）：journal顶点下在(v1,v0,v3)内bary1.945e-4；engine投出同8顶点
  相对journal恒定(+.0427,+.0409)px，换engine顶点两对角线4三角形都不含点
  (margin−1.773)。跨4032匹配顶点dy mean+.0447px；camera/主点subpixel残差
  来源UNKNOWN，本轮未动camera。

### 2.3 runtime slots206/209–216 = 7个对手车（不是粒子/赛道）

- 209..215（256²）按grid order对应7 rivals：
  209 Ace=FF50(#D1DBDD)、210 Bogey=FM50(#EA0E06)、211 Scream=LDIA(#EBC30C)、
  212 Bully=P911(#3C3C4A)、213 Gotcha=BMW5(#CFD6DF)、214 Sleepy=LDIA(#428AE5)、
  215 Wild1=FM50(#EDC60D)。journal反投影world为~4.5×2×1.2m车体、沿vroad
  1068..1086排列；FCE边长匹配660–910 tris/slot（med err1e-4m）；主pass UV与FCE一致；
  纹理与各car00.tga luma corr .82–.98、alpha二值，tint公式UNKNOWN。
- 206=共享128²半透明第二pass（only :HB/:ORM，blend preset1）；216=128² 2×4
  车牌atlas（后车牌quad local x[-.3,.3]、y=cy±.05、z=cz；5车型位置表）；
  205/207与车无关（sky/sun）；208未用。
- engine旧状：`draw_opponents`已画7辆clone LDIA，但 **track RVX dump不含opponent**；
  且7辆都用玩家LDIA mesh+tint。新增 `retail_runtime_layers.rs` + lib.rs：
  - 每位rival用各自原版 `car::load`（FCE+car00.tga），不再clone LDIA；
  - `RIVAL_LANES=[2.5,-2.5,2.5,-2.5,2.5,-2.5,2.75]`（Wild1 +2.75）；
  - `append_clipped_rows`/`append_plate_rows` 把opponent clipped RVX以
    `slot209..215`/`slot216` 名追加进 `NFS4_CLIPPED_RVX_DUMP`（默认开；
    `NFS4_NO_RIVAL_RVX_DUMP=1`可关）；
  - 实测 dense 240×136 pair_bad **459→294**，z mean/max
    **.000755/.051763→.000582/.042387**，rhw **.000944/.064704→.000727/.052984**；
    120×68 pair错118→75、random interior 320→196。sparse 252/0/0/36 agreement1.0、
    z .000537/.007888、rhw .000671/.009861、22/22 PASS（top pair249→248/252：
    新增1点slot209→journal11来自对手层顺序）。

### 2.4 FLG动画 / row公式负证据

- `polygon_content_index(raw,animflags)`：raw59+animflags43→content61 FLG3；
  HILLS仅2个raw59 polygons（block0 chunk7 poly1、block1 chunk7 poly20）均anim43，
  journal slot106=FLG3；dense FLG7错配→0。
- 5个journal（pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2）提取：
  slot192均同一80行（同窗口screen顶点逐位一致；inputlive仅整体平移[-.0909,.0133,.0658]，
  80/80 max4.8e-5）→多帧不增样本。发现 `delta_i≈delta_{i-2}+c2_i` 残差mean1.125mm/
  max1.446mm（vs t=.522 mean48.7mm/max185.4mm），但环上无全局anchor
  （LSQ anchor mean.01125m），仍非可泛化闭式。**row resampling精确公式UNKNOWN**；
  `NFS4_HILLS_MEASURED_ROWS` 保持env-gated诊断、默认off、不用于验收。

## 3. Round 311 最终实测

| 240×136 interior | Round310 | Round311 |
|---|---:|---:|
| both / engine_only / journal_only / neither | 25317 / 0 / 84 / 3399 | **25400 / 0 / 1 / 3399** |
| coverage agreement | .997083 | **.9999652778** |
| z mean / max | .000762 / .051328 | **.000582 / .042387** |
| rhw mean / max | .000952 / .064160 | **.000727 / .052984** |
| top pair错 / both | 470 / 25317 | **294 / 25400** |

当前dense 294错配 ≈ **234 marking/other + 60 runtime-slot相关**（slot209 13、slot216 7等）。
未闭环：

- runtime对手刚体位置 vs journal拟合差 **Wild1 .724m**（arc5013.08 vs5012.4未接）、
  Gotcha .345m、Ace .167m，其余 .03-.06m；高LOD mesh比journal多画一些三角
  （journal winding两向都有，非简单backface cull，part选择未闭环）。
- **slot206第二pass未画未dump**；**slot216仅dump未实际绘制（atlas非文件资产）**；
  tint公式UNKNOWN（渲染用原TGA+RIVAL_TINTS近似）。
- marking 234错配（SHDD←MARK1等）与row resampling公式仍待；`rvx_dense_audit.py`
  已修为repo-root相对默认路径，可用：
  `python tools/memory_recon/rvx_dense_audit.py`（默认 build/recon/agent_round308 gate dump）。
- sparse 24×14 PASS 仍只是sparse regression gate；**阶段4未过门，阶段5关闭**。

## 4. 下一轮入口（按影响）

1. **runtime-opponents闭环（60错配）**：arc5013.08精确位置（Wild1/Gotcha/Ace）、
   high-LOD part/三角选择（每车与journal FCE边/UV对账）、slot206第二pass、
   slot216实际绘制（从journal内存重建atlas或算法生成）、tint公式（原始TGA→journal
   slot纹理的数值关系）。每次只用数值验证。
2. **marking/row（234错配）**：不靠单帧实测表，继续找独立row采样公式；先处理
   SHDD←MARK1 91、MARK1/MARK7↔ZR01等。
3. **other15 / RN03 1点**：source identity与0.04px相机投影残差；需判别主点/
   相机tick实际值，不能为此调camera破sparse基准。
4. 阶段2继续从未完成3626条优先渲染/相机/倒计时/HUD，清理123条partial。
5. 阶段1非零模拟轴输入仍需新采集；活跃AI/raw heap UNKNOWN。
6. 只有dense审计清零/可解释后才做同帧 Vulkan present最终对照，之后才开放阶段5。

## 5. 验证命令

```bash
python scripts/check_alignment_policy.py           # 1992 verified
python scripts/check_doc_links.py
cargo test --workspace                             # 1088 passed
cargo clippy -p nfs4-engine -p nfs4-assets --lib --tests --no-deps  # rc 0
bash scripts/check_stage4_rvx.sh                   # sparse 22/22 PASS（非出口）
bash scripts/check_memory_replay.sh                # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py       # dense 240×136 + other sets
```

报告/证据（build/recon/agent_round311/）：
`grb1_cover_report.md`、`runtime_slots_report.md`、`row_formula_report.md`、
`dense_variants_report.md`、`dense_audit_after.json`、`dense_audit_final_tracked.log`、
`stage4_after_run.log`。
