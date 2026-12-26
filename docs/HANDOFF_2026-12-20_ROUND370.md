# Round 370 交接：阶段1其它对象负审计；六路收尾upgrade54-59 +27 verified（余20条复杂partial诚实保留）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：其它对象小gap负审计（无新字段）

- 暂停CameraPose（余28B上轮已无reader）；查RacerInfo 0x24/0x30 raw8均0且已解析链
  只读写named fields；AgentBlock0x24/0x60 raw8均0不映射；FogRegion gaps 0x03/0x07/0x0B
  是RGB3字节与后u32 density间对齐间隙无独立reader/writer；4个input.menu inferred
  scalars+sky.band_scale无新证据；VRoad0gaps；raw heap无layout候选。
- 仅docs/DUMP_COVERAGE.md追加负结论。CameraPose保持fields61/covered372/400B(93.00%)/
  unknown28/gaps4；Racer fields190/covered1004B(36.22%)/unknown1768B(63.78%)未动。

## 2. 阶段2：6路收尾upgrade54-59（只做剩余47条，1+6=7子代理）

- upgrade54组0：8条（7 sub+legacy `__InitAccessH__0`）/8 tests；补实405A00/407180/
  40AE70/40D6B0等前轮简化模型。
- upgrade55组1：4条/7 tests（40EBA0/413550/4200A0/41BD90；余40EE90/422310/42AD90/42B920）。
- upgrade56组2：4条/4 tests（43E7D0/43EE70/42CE90/435280；余42D2E0/435BD0/437770/449B30）。
- upgrade57组3：2条/7 tests（44BD80/4BB410；余44C430/4BEB60/4C4F40/4C5A30/4D1C80）。
- upgrade58组4：6条/11 tests（4ED390/4EDD70/4EF920/521B00/521E80/5354F0；余4D3CF0/4F5480）。
- upgrade59组5：3条/8 tests（537F30/56B140/56CEC0；余54FED0/5619B4/56C3A0/570AC0/57CE90）。
- 合计 **+27 verified**；剩余纯partial **20**（复杂队列/状态机/大函数，未闭合不硬标）。
  inventory **5596 verified /22 untouched/751 out_of_scope**；`cargo test --workspace`
  **5087 passed**；本轮新测试45；upgrade55零售f64常量6.2831853加allow保留精确值、
  upgrade59测试`6*0`化简，clippy rc0。

剩余20条复杂partial：`sub_4BEB60`、`sub_4C4F40`、`sub_4C5A30`、`sub_4D1C80`、`sub_4D3CF0`、
`sub_4F5480`、`sub_42D2E0`、`sub_435BD0`、`sub_40EE90`、`sub_422310`、`sub_42AD90`、
`sub_42B920`、`sub_57CE90`、`sub_56C3A0`、`sub_437770`、`sub_54FED0`、`sub_5619B4`、
`sub_570AC0`、`sub_449B30`、`sub_44C430`。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 33文件69 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-369：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：CameraPose余28B只有init/write-only或零padding证据，成UNKNOWN候选；Racer余额需watchpoint；
   其它对象本轮扫描也负。下轮可转更系统性的字段reader证据或缺证归档。
2. 阶段2：仅剩 **20条复杂partial**（列表见上），需逐条深补证；新名池耗尽，不再硬凑。
3. 阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 5596 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 5087 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round370/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round370/`）：`stage1_progress_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round370.log`、
`dense_audit_final_tracked.log`。
