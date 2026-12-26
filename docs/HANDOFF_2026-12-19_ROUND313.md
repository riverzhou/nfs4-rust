# Round 313 交接：marking谐波修正 pair_bad 109→39、dense出口门、tint反编译链、VRoad尾字段

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段1/2/4仍 **partial**，
阶段3强制，阶段5 **未开始**。全程无参考图/MAE/SSIM/截图调参；只用journal/RVX/FRD/
反编译/原版FCE+TGA数值。

## 1. 阶段2/1：新批次与VRoad落地

- 三个新批次 `retail_align_batch179..181`：**+107 verified / +36 partial**
  （`179` 26/22 48函数36tests；`180` 44/7 51函数26tests；`181` 37/7 44函数35tests）。
  已并143行到 `docs/FUNCTION_ALIGNMENT.md`，inventory
  **2193 verified / 3425 untouched / 751 out_of_scope**（总6369），
  `missing_ledger_names=[]`；纯partial **204** 条（不计verified）。
- `cargo test --workspace`：**1277 passed / 0 failed**；engine/assets
  `clippy --no-deps` 无 hard error；本轮新模块97个数值测试。
- **VRoad尾28B字段已落地 `crates/nfs4-assets/src/frd.rs`**：
  `VRoad` 扩为 `#[repr(C)]` 84B，编译期offset/size断言；字段
  `left_lane_width +56 f32 verified`、`right_lane_width +60 f32 verified`、
  `mirror_nodes_packed +64 u32 inferred`（`mirror_node_a()/b()`解low/high i16）、
  `left_lane_count +68 u32 verified`、`right_lane_count +72 u32 verified`、
  `lane_mask +76 u32 verified`、`left_roof_zone +80 u8 inferred`、
  `right_roof_zone +81 u8 inferred`、`surface_id_a +82 u8 inferred`、
  `surface_id_b +83 u8 inferred`。parser实际读尾28B/debug_assert每条84B；
  新增5 tests（HILLS/COUNTRY真实raw bytes、width/count/mask hist等）。
  `cargo test -p nfs4-assets` **35 passed / 1 ignored**（ignored全1087不变量显式也过）。
  HILLS TR.FRD 1,549,293B、numVRoad1087/nBlocks136；`[36:91344]`与pairfinal
  `vroad.bin`相同，SHA256 `ce916c26...a1204212`；dump_vroad_tail 27/27仍过。
  engine三个测试VRoad literal已补 `..Default::default()`（retail_road两处、retail_markings一处）。

## 2. 阶段4：marking 行 109→39

### 2.1 新默认：recurrence + 全环一阶谐波残差修正（仅marking层）

- Round312 recurrence的80行中心 residual mean11.25mm/max23.30mm。
  尝试把recurrence也用于ZR01 `row_center`：dense pair_bad只109→106，但z mean
  .000361→.000830、rhw .000451→.001037、sparse z .000381→.000813，且dense多2个
  journal_only；恶化在near-clip/grazing，例(3120,1465.71) ZR01差.006344，已回退。
  **ZR01 `row_center`仍t=.522连接插值**；只marking使用新函数。
- 新 `corr(row)=C0+CCOS*cos(2πrow/1087)+CSIN*sin(2πrow/1087)`（每坐标3系数，共9 float）：
  `C0=[0.13579318,-0.00412776,0.14302034]`；
  `CCOS=[-0.12970603,0.00708959,-0.15032536]`；
  `CSIN=[-0.07537874,-0.02702430,0.04838564]`。
  80行 residual mean11.25→**3.10mm**/max23.3→**4.78mm**；952 clean marking vertices
  11.27/23.84→**3.93/12.24mm**。不是逐行表但9系数由memory行LSQ拟合，
  **通用retail生成器未完全证实**；`NFS4_HILLS_MEASURED_ROWS`保持env-gated诊断默认off。
  诊断表补3个缺失行59/1064/1065（env-only，由相邻实测行+recurrence关系反推）；
  measured+3行仅诊断可达dense pair_bad44、z .000084、sparse252/252。
- clean marking几何再次确认：width=0.5*|raw right|（ratio .99984）、tangent jog.24655m、
  lift.0248m、横向chord水平垂线。剩余是~mm级边界残差翻转（fundamental unknown）。
- **final dense240×136**：both25401/eonly0/jonly0/neither3399 **agreement1.0**；
  pair_bad **109→39**（−64%）；z **.000261/.010732**；rhw **.000326/.013415**；
  classes 18/16/3/2。remaining top pairs：MARK1←SHDD11、ZR01←MARK1 9、
  ZR01←MARK11 3、MARK11←MARK1 3、RN14←RN11 2、slot211←MARK11 2、MARK1←MARK11 2、
  ZR01←SHDD2、MARK7←ZR01 2、ZR01←MARK7 1等。worst z .010732 at (440,2025)
  journal MARK1 vs engine ZR01。
- **final sparse24×14**：252/0/0/36 agreement1.0，z **.000279/.003428**、rhw
  **.000349/.004285**、top pairs **250/252**（2 mismatch）；22/22 PASS。
- runtime报告的三共面点(2072,1040.29)/(2120,1040.29)/(2648,1151.47)逐点top3显示：
  **engine MARK11根本没有覆盖这3点的三角**（engine top是slot211/206或slot209/206），
  不是z-fight/深度写；属marking几何覆盖问题，留后续。

### 2.2 dense数值出口门（本round落地，target当前FAIL）

- 新 `tools/memory_recon/stage4_dense_gate.py`：读
  `build/recon/dense_audit_results.json` 的`grid_240x136.interior_scene`；
  10项阈值+12项完整性。`--mode target`为阶段4出口（pair_bad==0、zmax≤.010、
  rhwmax≤.0125等）；`--mode regression`为Round312防退化基线（pair≤109等）。
- 新 `scripts/check_stage4_dense.sh`：`--run`先调用dense audit；支持`--json`、
  `--mode target|regression`、缺JSON SKIP/`--require`、日志/报告输出。
  `tools/memory_recon/test_stage4_dense_gate.py` **26 unittest**（当前真实数据断言已更新
  Round313：target FAIL，regression PASS）。
- 当前实测target **FAIL/exit1**：pair_bad **39**（超39）、zmax **.0107320012**
  （超 .0007320012）、rhwmax **.0134149937**（超 .0009149937）；7/10阈值+12/12完整性通过。
  regression **PASS/exit0** 10/10+12/12。旧`check_stage4_rvx.sh`的24×14仍只是sparse
  回归门，不能替代dense出口。

### 2.3 runtime fidelity / tint反编译链（不改top coverage）

- **tint RGB公式恢复**：`sub_508770→4EDF60→4EF920→4EEC50→4EE620→4EE550→4EE210`。
  paint RGB→HSV；FCE header palette(2084,n@2080)、三表2148/2212/2276；
  `sub_4EE620`按TGA alpha分档：<0x40 C12、<0x80 C11、<0xC4 C10、==255直通、
  其余paint HSV。`sub_4EE550`: V'=clamp(V*low5(B)*8/(255-A))，整数HSV→RGB，
  ARGB1555；journal RGBA8是`round(q*255/31)`展开（非q<<3|q>>2）。
  Python重放 mean abs **.25-.52/255**（209为1.35），channel-exact97.2–99.5%、
  pixel-exact92.8–99.5%（旧线性tint mean abs8–31）。
  残：alpha<0x40 C12行仍不对（每车颜色不同，非任一表项HSV*亮度可解释）；
  alpha=255彩色源464像素（例如190,150,100→189,123,0）像走paint-HSV路径。
  两分支UNKNOWN，**未接进Rust渲染器**（仍RIVAL_TINTS近似）；dbl_59A2DC=255.0、
  dbl_59A2D4=6.0。
- **206**：7辆206 tri全部是main pass几何子集（204/268/302/278/259/183/236）；
  part以HB+镜子为主（FM50有MB歧义）。UV与FCE UV corr−.034、local xyz linear
  rms.08-.10、法线linear rms.03-.06但同法线460对中63冲突、球面/反射不精确 →
  **UV重映射仍UNKNOWN**，保持临时主pass UV。
- **210/209**：near还需`:OD`,`:ODL`；`rival_part_drawn`已扩为
  `:OC|:OH|:OD|:ODL`（单测同步）。refit2 facing计数：
  base+OC+OH+OD=475(210)/580(209)，+ODL=491(210)/589(209)，journal=477/590；
  即OD使210差2，但ODL令210多14，209加ODL差1；part映射有歧义、21/26未映射，
  **精确part规则UNKNOWN**；实跑dense/22gate不变。
- measured刚体仅倒计时`race.countdown>0`；临时skip_countdown config 960×540两帧rc0，
  fallback位置正常。

## 3. 下一步入口

1. **marking剩37**：39 = 37 marking-ish + 2 other；先修 MARK1←SHDD11、ZR01←MARK1 9、
   ZR01↔MARK11/MARK7、3个engine无MARK11覆盖点；可能要逐行更精确模型或行中心精确公式，
   不能把env实测表用于验收/不能z-bias盲调。
2. **206真实UV/part子集**、tint两个小分支（C12行/alpha255彩色）、210/209 part歧义。
3. dense target仍FAIL（zmax+.000732、rhwmax+.000915、pair39）；清零并达标后才做
   实际同帧Vulkan present最终对照，阶段5继续关闭。
4. 阶段2继续未完成3425条、清理204条partial；阶段1非零模拟轴输入仍待新采集。

## 4. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 2193 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 1277 passed
cargo clippy -p nfs4-engine -p nfs4-assets --lib --tests --no-deps  # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
bash scripts/check_stage4_dense.sh --mode target      # FAIL/exit1 (39,...)
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 tests OK
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round313/`）：
`marking_report.md`、`dense_gate_report.md`、`runtime_fidelity_report.md`、
`vroad_fields_report.md`、`stage4_gate_final_round313.log`、
`dense_audit_final_tracked.log`、`dense_gate_target_final.log`、`dense_gate_regression_final.log`、
`dense_gate_unittest_final.log`。
