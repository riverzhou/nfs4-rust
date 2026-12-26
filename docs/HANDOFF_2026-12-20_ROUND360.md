# Round 360 交接：CameraPose target_position_delta inferred；双路升级50条partial；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：CameraPose target_position_delta @0x20..0x2C f32×3 inferred（12B）

- sub_43F2C0 lines31-42当target0 active且pose+0xE8 timer==0时写pose+0x20/24/28 =
  target0.position(+8/+12/+16) − pose.position(+0x14/+18/+1C)，并置timer+0xE8=64；
  sub_440550:35-40 orbit分支写反号pose.position−target.position；sub_43F630:46-48
  写局部orbit向量(v4,v5,v6)到同槽。
- 0x20..2C是camera/target偏移/orbit向量共享槽；writer/公式精确但sign/mode-dependent
  且无独立reader，故inferred。pairfinal/gstate active kind2=(0,0,-3.0)（缓存/默认，
  不等于当前target−camera）。
- CameraPose fields45→46，covered288→300/400B(**75.00%**)，unknown112→100，gaps6→5
  （0x20..2C填完）。剩余0x10..14(4)、0xCC..E0(20)、0xE8..EC(4)、0xFC..104(8)、
  0x124..164(64)。Racer未动：fields190/covered1004B(36.22%)/unknown1768B(63.78%)；
  BIN仍round356 ed71fec7…。
- new test_camera_pose_target_delta_fields.py 2 tests OK；memory53；28文件59 tests OK；
  dump_state --check OK；extraction269 artifacts/**7,426,014B**（state107692 +91B）。

## 2. 阶段2：双路upgrade22/23清partial backlog +50 verified

- `upgrade22`（低EA<0x4D0000）25条旧partial→verified，25 tests：sub_413F20/419530/
  403CD0/4A11D0/44F370/44F2D0/44FB80/45CCF0/4A7470/4B8FC0/469840/4BF420/
  40B6A0/469170/407BA0/4081D0/4714C0/48AF50/488550/440770/402ED0/415CD0/
  49CD70/4A5A30/4CE480。
- `upgrade23`（高EA>=0x4D0000）25条旧partial→verified，25 tests：sub_4DACE0/4D12C0/
  4D0310/4DEF50/4E1890/4E6380/4E6E00/4EDC50/4F21A0/4F3070/4F73B0/4F8318/
  4FC370/508B90/5339E0/4E59A0/4E5110/4E5420/4E1130/4D3950/4D51C0/4F36B0/
  4D7D40/4F0A70/4FB2F0。
- 补证：140字节包/字符串、寄存器/栈参/真实返回、vtable/滑窗边界、裁剪顶点/UV插值、
  分隔符字符串/解析、atan2 6次参数、argv[i]+1选项解析、链节next/prev更新等。
- inventory **4647 verified / 971 untouched / 751 out_of_scope**；纯partial **969**；
  `cargo test --workspace` **4213 passed**；本轮新测试51（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 28文件59 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-359：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：CameraPose余100B unknown（0x10..14、0xCC..E0、0xE8..EC、0xFC..104、0x124..164）继续；Racer余额需watchpoint。
2. 阶段2：新名池耗尽；继续双路清partial backlog与缺口证据归档。
3. 阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 4647 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 4213 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_camera_pose_target_delta_fields.py tools/memory_recon/test_camera_pose_road_query_fields.py tools/memory_recon/test_racer_road_order_fields.py tools/memory_recon/test_racer_previous_lateral_offset_fields.py tools/memory_recon/test_racer_local_velocity_fields.py tools/memory_recon/test_racer_wheel_query_records_fields.py tools/memory_recon/test_racer_speed_extrapolation_fields.py tools/memory_recon/test_racer_lane_speed_base_fields.py tools/memory_recon/test_racer_speed_target_fields.py tools/memory_recon/test_racer_ai_power_factor_fields.py tools/memory_recon/test_racer_heading_fields.py tools/memory_recon/test_racer_road_lane_fields.py tools/memory_recon/test_racer_driving_direction_fields.py tools/memory_recon/test_racer_support_radius_fields.py tools/memory_recon/test_racer_road_surface_fields.py tools/memory_recon/test_racer_tire_curve_fields.py tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round360/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round360/`）：`stage1_progress_report.md`、
`camera_pose_coverage.json`、`present_final/present_compare.json`、
`stage4_gate_final_round360.log`、`dense_audit_final_tracked.log`。
