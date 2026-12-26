# Round 372 交接：Stage4 exact-camera rival refit（全部dense采样pair_bad0）；最后13条partial全清→台账pure partial=0

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（目标门禁更深通过但HUD/rival快照通用性未闭合），阶段1/2 partial，阶段3强制，阶段5
**未开始**。无参考图/MAE/SSIM调参；present after仅target PASS后report-only。
maxGoalRounds=130，revision2，active/armed。

## 1. 阶段4：RIVAL_MEASURED_MODELS exact CameraPose basis 重拟合（p4-next）

- 唯一dense report-only mismatch random_full_20000(2343.139949,1072.697)不是漏画/顺序/
  槽位：journal覆盖MARK1 draw1211/SHDD draw1171/sky draw82无slot209；engine batch734
  slot209两tri对应journal draw6622/6632。改前目标点barycentric w0=+0.000492/+0.000791
  （内部），journal为−0.000669/−0.001076（边界外）；顶点系统偏移(dx≈−0.038,dy≈+0.047)px。
- 根因：`RIVAL_MEASURED_MODELS`仍是Round312旧yaw/pitch相机拟合，场景已用exact CameraPose
  basis。修复：用当前exact camera对journal世界顶点重新ICP/Kabsch拟合全部7辆对手到
  `retail_runtime_layers.rs`，同步以新R重算`RIVAL_SUN_LOCAL`=Rᵀ·sun。
- 修后目标两tri w0=−0.000244/−0.000393（退出边界），engine top回到slot1 MARK1；顶点最大
  绝对误差0.04797–0.04846→0.01245px、欧氏0.06156→0.01249px；random_full_20000
  pair_bad1→0，z max0.0248347→9.81258e-6、rhw max0.0310438→1.21165e-5；**全部dense
  report-only采样集pair_bad=0**。dense target PASS：both25401/eonly0/jonly0/neither3399,
  pair0,z mean7.8750042e-7/z max1.6074592e-5,rhw mean9.1754428e-7/max1.9955242e-5；
  regression PASS；sparse22/22 PASS。同步更新`test_stage4_dense_gate.py`新期望。
  阶段4仍partial（HUD/rival snapshot通用性未声称闭合），阶段5关闭。

## 2. 阶段2：6路深补upgrade66–71，最后13条复杂partial全部补齐

- upgrade66：422310（1条）/17 tests。
- upgrade67：42AD90/42B920（2条）/8 tests；42B920增益按反汇编修正为前十项和+flt_5BCF24*scale，
  不读flt_5BCF28，pairfinal值63.9/65.8。
- upgrade68：449B30/44C430（2条）/11 tests。
- upgrade69：4C4F40/4C5A30（2条）/11 tests；发现word_7C4BF8=3>v61=1触发原汇编退化环，
  测试改用不触发条件，模型按原样保留。
- upgrade70：4D1C80/4D3CF0/4F5480（3条）/16 tests。
- upgrade71：5619B4/56C3A0/57CE90（3条）/7 tests。
- 合计 **+13 verified**；inventory **5616 verified /2 untouched/751 out_of_scope**；
  **台账 pure partial=0**（余untouched `sub_470590`/`fptc` 非纯partial）；
  `cargo test --workspace` **5203 passed**；本轮新测试70；engine/assets/gfx clippy rc0。

## 3. 最终门禁/present

- sparse 22/22 PASS；dense target PASS；regression PASS；26 unittest OK；racer 33文件69 OK；
  memory replay 5/5全0差。
- **present report-only final**（target PASS后重新运行独立engine截图一次；未选参）：
  engine PNG SHA `ff343ab16b89fa37923babdc2eabf218fd266cef32ea1ecfcdffb3b80c9a7c22`；
  **RGB MAE0.003405752/255、max_abs65、diff38,031(0.458514%)、PSNR62.576238dB、
  alpha-only0**（R371: MAE0.005979295/diff57,516）。仅report-only记录，数据修复早于指标。

## 4. 下一步

1. 阶段4：所有dense report-only sample pair_bad0且target/regression PASS；但Stage4整体仍
   partial——需闭合HUD/rival snapshot通用性等（无参考图，数据证据优先）。
2. 阶段2：ledger pure partial=0；`status.verified=5616`，out_of_scope751，untouched2
   (`sub_470590`,`fptc`，非纯partial)。后续聚焦阶段4/阶段1不可证UNKNOWN或审计verified完整性。
3. 阶段1：CameraPose余28B/其它零padding为UNKNOWN候选，需watchpoint或归档。
4. 阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 5616 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 5203 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK（本轮更新新期望）
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round372/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

证据（`build/recon/agent_round372/`）：`p4/REPORT.md`、`p4/rival_transforms_exact_camera.json`、
`p4/refit_target_audit.json`、`p4/dense_mismatches_after.csv`、`present_final/present_compare.json`、
`dense_audit_final_tracked.log`。
