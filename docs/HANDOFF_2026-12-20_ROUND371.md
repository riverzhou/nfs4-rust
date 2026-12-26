# Round 371 交接：阶段4 raw128..131→FSH132..135数据修复（dense mismatch4→1）；六路深补+7 verified

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**（本轮有
具体数据进展），阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。

## 1. 阶段4：FRD纹理重映射数据修复（p4-next）

- journal draw1600（slot174，variants_slots精确内容=FSH133 STR1）4顶点/2tri，正面积
  +109.191087/+108.720439；variants_draw_matches draw1600→HILLS block3 chunk12 poly0/1
  FRD raw texture fields128/129。旧`raw + count(skip<=raw)`把raw128映到被跳过的FSH131，
  连带raw129→132、raw130→133；旧可见tr132 STBK与journal STR1不符。
- 修正：FRD raw128..131→FSH132..135=STBK/STR1/STR2/STR3，`raw>=128 => raw+4`
  （`crates/nfs4-assets/src/frd.rs`）；positive-area twin过滤从tr129/130扩到tr132/133，
  同时作用于actual CPU clip与clipped dump（`crates/nfs4-engine/src/lib.rs`）；更新
  `retail_variant.rs` remap/inverse单测与证据注释。
- 修后同位置只batch569 `tr:133 STR1` positive winding，与draw1600同三角剖分最大顶点
  误差1.21797e-4px。dense report-only mismatch **4→1**：jitter_120x68→0、
  random_interior_20000→0、random_full_20000→1，grid保持0。gated target/regression/
  sparse仍PASS（both25401/eonly0/jonly0/neither3399,z mean8.4225888e-7/max9.044109e-5,
  rhw mean9.8570748e-7/max1.128338e-4）。同步更新`test_stage4_dense_gate.py`期望
  （interior pair_bad1→0、full pair_bad=1）。
- **唯一剩余dense mismatch**：random_full_20000 (x2343.139949,y1072.697) journal top
  draw1211/tri1 slot1 MARK1 z0.9681641824 vs engine rival slot209 batch734 line14024
  z0.9433294813；z差0.0248347/rhw差0.0310438/vmax64.04px/overlap0.01183。本轮未证明/
  修改，保留为下一阶段4数据缺口。**阶段4仍partial。**

## 2. 阶段2：6路深补最后复杂partial upgrade60–65（少而精，未闭合不硬标）

- upgrade60组A：1条（40EE90）/8 tests；422310仍partial。
- upgrade61组B：1条（42D2E0）/6 tests；42AD90/42B920仍partial。
- upgrade62组C：2条（435BD0/437770）/6 tests；449B30仍partial。
- upgrade63组D：1条（4BEB60）/6 tests；44C430/4C4F40/4C5A30仍partial。
- upgrade64组E：1条（54FED0）/13 tests；4D1C80/4D3CF0/4F5480仍partial。
- upgrade65组F：1条（570AC0）/7 tests；5619B4/56C3A0/57CE90仍partial。
- 合计 **+7 verified**；inventory **5603 verified /15 untouched/751 out_of_scope**；
  纯partial **13**：4C4F40,4C5A30,4D1C80,4D3CF0,4F5480,422310,42AD90,42B920,57CE90,
  56C3A0,5619B4,449B30,44C430。`cargo test --workspace` **5133 passed**；本轮新测试46；
  engine/assets/gfx clippy rc0。

## 3. 最终门禁/present

- sparse 22/22 PASS；dense target PASS（10/10阈值+12/12 integrity）；regression PASS；
  26 unittest OK；racer 33文件69 OK；memory replay 5/5全0差。
- **present report-only final**（target PASS后重新运行独立engine截图一次；未选参）：
  engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、PSNR61.494504dB、alpha-only0**。

## 4. 下一步

1. 阶段4：唯一dense mismatch为MARK1/rival residual (2343.14,1072.697)；下一步查journal
   draw1211 top MARK1与engine rival slot209 batch734几何/深度/顺序的数值关系。阶段4仍partial。
2. 阶段2：剩13条复杂partial（列表见上），继续逐条深补证；不硬凑。
3. 阶段1：CameraPose余28B/其它对象零padding已为UNKNOWN候选，需watchpoint或归档。
4. 阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 5603 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 5133 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK（本轮更新report-only期望）
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round371/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

证据（`build/recon/agent_round371/`）：`p4/REPORT.md`、`p4/our_fix.patch`、
`p4/remap_audit_before.json`、`p4/remap_audit_after.json`、`p4/dense_mismatches_after.csv`、
`present_final/present_compare.json`、`dense_audit_final_tracked.log`。
