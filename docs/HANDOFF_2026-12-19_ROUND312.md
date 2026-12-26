# Round 312 交接：精确CameraPose basis、marking recurrence、对手刚体/206/216；dense109错配

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段1/2/4仍 **partial**，
阶段3强制，阶段5 **未开始**。全程无参考图/MAE/SSIM/截图调参；只用journal/RVX/FRD/
反编译/原版FCE+TGA数值。

## 1. 阶段2：新批次 +94 verified / +45 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch176.rs` | 46 | 0 | 5 |
| `retail_align_batch177.rs` | 18 | 30 | 48 |
| `retail_align_batch178.rs` | 30 | 15 | 26 |

- 已合并139行到 `docs/FUNCTION_ALIGNMENT.md`，`function_inventory.json`：
  **2086 verified / 3532 untouched / 751 out_of_scope**（总6369），
  `missing_ledger_names=[]`；纯 partial **168** 条（不计verified）。
- `cargo test --workspace`：**1176 passed / 0 failed**；engine/assets
  `clippy --no-deps` 无 hard error；本轮新模块79个数值测试。
- batch177/178 的partial多为外部回调/设备vtable/渲染状态/helper未建模；不硬标verified。

## 2. 阶段4：本轮实际闭环

### 2.1 精确raw CameraPose basis：消除0.04px子像素与RN03

- `gstate_frame1435` 相机原始f32 basis **不是正交归一**：
  `|right|=.9999091539`, `|up|=.9999595956`, `|forward|=.9999495234`,
  `up·forward=−3.82056e-5`。用原始basis套零售投影公式与journal匹配 **≤1.9e-4px**；
  旧6元组(yaw/pitch/look_at)重建会归一化/正交化：
  right归一化 dx−.10897px；up→engine正交 dy−.06408px（去shear−.05528）；
  forward→engine +.06304,+.02420px；合计均值(−.04605,−.03993)px vs实测(−.052,−.041)。
  FOV 1-ULP≤.00058px（config f32与h-derived差1bit）；矩阵顺序≤.008px。
- 实现：`camera.rs` ExactBasis（set/clear/exact_basis/raw view；正常look/move/pose
  写入自动清除覆盖）；`lib.rs::set_camera_exact_basis`；`config.rs`新增
  `debug.countdown_camera_basis: Option<[[f32;3];3]>`；`main.rs`在countdown_camera后应用；
  `configs/state_bridge_grid.yaml`填gstate exact right/up/forward f32 bits（9/9等）。
  yaw/pitch/fov六元组保留fallback。
- 实测：4048 matched quad顶点 journal−engine TSV残差 **mean .047196/max .091287px
  → mean .0000831/max .0011855px**（4047/4048<.001px）；RN03 `(952,563.82)`变为
  both（journal draw1374/1375与engine line2665/2668 RN03 z.991495）；dense
  journal_only **1→0**、both25400→25401、agreement **1.0**；
  exact-top vmax<.05px **906→10247**。

### 2.2 marking行：二阶差分 recurrence + 3-vector anchor（默认仅marking层）

- dense根因不是82-quad窗口cull：marking engine-top错配108条中MARK1 54/54、
  MARK7 49/49全落在journal窗口内；是行近似造成边界under/overdraw。例(8,2025)
  journal MARK1 .496203 vs engine无marking仅SHDD .507326。
- `delta_i = delta_{i−2}+c2_i`，`c2_i=ref_i−2ref_{i−1}+ref_{i−2}`；单全局3-vector
  anchor `[1.9170075,−.0247349,−1.4513905]`（对80行LSQ）；绕环+2覆盖全1087行。
  `retail_road.rs::row_center_for_markings`（env实测表若开→HILLS recurrence→fallback）
  用于 `retail_markings.rs::build_lines`；**仅marking层**。
  `row_center`/ZR01默认仍t=.522（整体改recurrence会恶化sparse z，已回退）；shadow
  不改。clean-tree归因：dense pair_bad294→175、z mean .000582→.000420、
  rhw .000727→.000525；sparse z .000537→.000394、rhw .000671→.000493、
  top pairs248/252不变。
- 诚实边界：anchor由memory journal拟合，**不是已证实的通用retail生成器**；
  `NFS4_HILLS_MEASURED_ROWS`仍env-gated诊断默认off，验收不得用80行实测表。
  多帧仍只同一80行样本；精确闭式仍UNKNOWN。

### 2.3 runtime对手收口：刚体、part/facing、206/216、LMP灯

- runtime-slot相关pair_bad **60→3**（3点为MARK11×车体的近共面z-fight Δz2.4e-5..8.3e-5，
  归marking共面）。dense pair_bad294→109（含camera/marking并行改动）。
- **刚体**：`RIVAL_MEASURED_MODELS`（world=R*local+t，R含5–7°路面pitch；按209..215），
  只在倒计时阶段`race.countdown>0`使用；其余时间仍`sp.sample(s)+yaw`（避免把HILLS
  单帧校准当通用奔跑模拟）。gstate racer.position不是FCE origin（local z−1.2..−2.2m）；
  arc→sp.sample(node)仅到refpt，不能单独修完。
- **part/facing**：always `:H*`+`:OLM/:ORM`；near（玩家−车距<75m）再加`:OC/:OH`；
  不画`:TB/:OL/:OD/:MB/:LB`及medium/low body；part.position偏移=part.position−position(:HB)
  对所有part；去掉f01 damage过滤。facing cull=`screen_area<=0 OR flags&4(two-sided)`，
  cull在裁剪前。FCE三角计数在215/214/213/212/211 **精确=journal**362/433/598/520/535；
  210/209仍419/517 vs journal477/590（OH/TB等未完全解释）。新增5单测。
- **206第二pass**：嵌入journal runtime RGBA PNG `retail_runtime_slots_data.rs`
  （SLOT206_PNG 9264B、SLOT216_PNG 2482B；来自内存shadow PNG，不是CAR.VIV/FSH），
  spawn上传`runtime:206/216`。draw_opponents主pass后设ALPHA_BLEND=1画206同车体tris并
  dump `slot206`同顶点/depth（strict<保持主pass top）。局限：206实际part子集（FM50
  :HB189+:ORM15=204 tris）与runtime UV重映射**UNKNOWN**，当前临时主pass UV。
- **216车牌**：2×4 atlas，每车一格（偶右半u.5..1，奇左半，v带=rival/2*.25）；
  四角local+atlas UV实际绘制并dump `slot216`；plate local（y,z）按车型
  FM50(−.097,−2.254),LDIA(.086,−2.110),BMW5(.152,−1.996),P911(−.216,−2.248),
  FF50(−.149,−2.135)。新增测试。
- **tint公式UNKNOWN**：alpha精确=`tga_alpha>0?255:0`；RGB简单线性`tga*paint/127`
  mean abs err8–31不是精确；gamma/逐通道拟合也无一致规律；渲染仍原TGA×RIVAL_TINTS
  近似，不声称像素一致。
- **LMP1/LMP4灯billboard**：HILLS chunk2 kind2 6顶点/2poly LMP灯对象（raw70/71，
  68obj/136quad）journal为Y轴billboard，yaw=atan2(local v0.z,v0.x)=11.901°；
  18/18可见LMP quad匹配≤.046px（yaw0 .078-.289px）。`track.rs`新增
  `emit_lmp_object_billboard`+2 tests；isolated HEAD dense other11→5,pair294→288；
  combined camera修复消掉剩余near-tie。

## 3. Round312最终实测（settled tree，tracked dense audit）

| 指标 | Round311 | Round312 |
|---|---:|---:|
| 240×136 both / eonly / jonly / neither | 25400 / 0 / 1 / 3399 | **25401 / 0 / 0 / 3399** |
| coverage agreement | .9999652778 | **1.000000** |
| z mean / max | .000582 / .042387 | **.000361 / .010953** |
| rhw mean / max | .000727 / .052984 | **.000451 / .013693** |
| top pair错 / both | 294 / 25400 | **109 / 25401** |

sparse 24×14：**252/0/0/36 agreement1.0**，z .000381/.004618、rhw .000476/.005773、
top pairs249/252（3 mismatch），22/22 PASS（仍只是sparse regression gate）。

dense最终109 `mismatch_classes`：`marking_engine_top_in_journal_lower_different_tri`54、
`marking_journal_top_in_engine_lower_different_tri`50、`marking_swap_or_reorder`3、
`journal_top_in_engine_lower_different_tri`2（ZR01↔SHDD类）。主要顶面错配：
SHDD←MARK1 31、MARK7↔ZR01 44、MARK1↔ZR01 15等；worst z .010953在(24,2009.1)
journal MARK1 vs engine SHDD。目标门（多次记录）需pair_bad0、z max≤.010、
rhw max≤.0125；当前109错、z max超.000953、rhw max超.001193 → **阶段4未过门**。
同帧 Vulkan present 仍未做，阶段5保持关闭。

## 4. 下一轮入口

1. **marking剩余106/3共面**：继续修行/横向边界/under-overdraw；3点marking×车体近共面
   （slot209/211 vs MARK11）可能需真实draw顺序或深度语义，不可靠z-bias盲调。
2. **206真实UV/part子集**（FM50 :HB189+:ORM15=204 tris等）；210/209 part计数
   419/517 vs477/590仍缺:OH/TB解释；tint RGB公式仍UNKNOWN。
3. **ZR01↔SHDD 2点**：engine ZR01 row_t=.522与journal真实center差~.105m（p4-other
   旁证；需谨慎核实），可能需统一road row中心；不要直接套实测80行表当验收。
4. 阶段2：未完成3532条优先渲染/相机/HUD；清理168条partial。
5. 阶段1：非零模拟轴输入仍待新采集；活跃AI/raw heap UNKNOWN。
6. 只有dense pair0且z/rhw达标/残差可解释后，才做同帧Vulkan present最终对照，之后
   才开放阶段5参考图核对。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 2086 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 1176 passed
cargo clippy -p nfs4-engine -p nfs4-assets --lib --tests --no-deps  # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据在 `build/recon/agent_round312/`：`camera_exact_report.md`、
`marking_dense_report.md`、`opponents_report.md`、`other_audit_report.md`、
`dense_audit_final_tracked.log`、`stage4_gate_final_round312.log`。
