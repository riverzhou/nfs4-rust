# Round 347 交接：Racer road_lane_index fields；22条旧partial升verified；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：Racer road_lane_index@0x5C4 + left_extent@0x5C8 + right_extent@0x5CC inferred

- 3个i32=12B/racer全inferred：sub_41D0D0 lines11-17写 `racer+1476=sub_41CCE0(
  road_node(+248), lateral_offset(+0x818))`；+1480=sub_41CCE0(node, lateral−
  support_radius(0x214)+dbl_591FB0)；+1484=sub_41CCE0(node, lateral+support_radius+
  dbl_591FB8)；sub_44E150:17同写+1476。
- sub_41CCE0按a2正负取VRoad row+60/+56、flt_591FA0缩放、dword_5CCF50索引，返回
  int(scaled residual)+6/7 clamp0..13；reader sub_403C50:6-9比较+1476与VRoad
  row+68/+72阈值更新计数。pairfinal racers 0,2,4,6=6；1,3,5,7=7三字段同值。
- fields114→117，covered620→632/2772B(22.80%)，unknown2152→2140B/racer(77.20%)，
  total17120；gaps24→25；aligned537→534(345全0/11恒定非0/2 per-racer/176变)+4B
  unaligned；new test_racer_road_lane_fields.py；memory42；17文件37 tests OK；
  extract269 artifacts/7,389,647B；dump_state --check OK。

## 2. 阶段2：新名batch254 + 22条旧partial升级upgrade3

- 新增 **26 verified**：`retail_align_batch254` 4 verified/30 partial（34 tests）；
  `retail_align_upgrade3` 将22条旧partial替换为完整5列verified行（22 tests）。
- 升级：sub_4757B0/476B20/566A34/513BF0/55FE80/566DA0/55E7F0/420470/52ACF0/
  415FE0/47C810/47C980/516AD0/5047F8/5239F0/516340/465F20/475370/472620/
  4522C0/41E4E0/556160。
- 补证：恢复Hex-Rays丢失寄存器/栈参、roll%100/snapshot、affinity/messages、
  dispatch全字段、memset/signal、步长4/上界0x20等；不重复旧断言。
- inventory **4118 verified / 1500 untouched / 751 out_of_scope**；纯partial **1322**；
  `cargo test --workspace` **3598 passed**；本轮新模块56个数值测试（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 17文件37 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-346：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：Racer剩余2140B unknown continue writer/reader。
2. 阶段2：新名池~280；继续新名batch + 旧partial backlog升级（upgrade3模式）。
3. 阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 4118 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 3598 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_road_lane_fields.py tools/memory_recon/test_racer_driving_direction_fields.py tools/memory_recon/test_racer_support_radius_fields.py tools/memory_recon/test_racer_road_surface_fields.py tools/memory_recon/test_racer_tire_curve_fields.py tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round347/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round347/`）：`stage1_progress_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round347.log`、
`dense_audit_final_tracked.log`。
