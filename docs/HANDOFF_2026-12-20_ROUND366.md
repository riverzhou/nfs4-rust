# Round 366 交接：CameraPose orientation cache/animation initialized 4字段；upgrade34/35 +45 verified

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：CameraPose 0x128 cached_orientation_quat f32x4 / 0x138 valid u32 / 0x13C blend f32 / 0x148 animation_initialized u32 inferred

- sub_43F790 lines15-40用v7[74..77]=byte296..308=pose+0x128..0x138四元数缓存：调
  sub_5070B0(matrix→quat verified)；若v7[78] 即 0x138!=0则sub_506E50(v9=*(float*)
  (v7+79)=0x13C,(int)v6) slerp写回v7[74..77]，否则拷v6[4..7]并置flag1，再sub_5072D0。
- 0x138另dword_8290A0==2&&dword_8290B0<2清0、sub_43FB50:28也清0；0x13C=slerp weight。
  0x148：sub_440030:31-51用a1[82]=*(pose+328)：若0则sub_41E9F0(a1[83]=camera_animation_id
  0x14C)得handle(写0x150)，成功(handle!=-1)置0x148=1，失败sub_43BF60切kind后return；
  后续用sub_41F220/41F360 sample → camera-animation lookup one-time initialized flag。
- pairfinal/gstate active kind2值分别[0,0,0,0]/0/0/0。0x140仅sub_43FB50清0、
  0x124/158..160仅kind init无reader；0x10/DC/FC..104无reader未命名。
- CameraPose fields54→58，covered332→360/400B(**90.00%**)，unknown68→40，gaps5→6
  （0x128..13C填，0x124..14C切0x124..128 4B+0x140..148 8B）。Racer未动：
  fields190/covered1004B(36.22%)/unknown1768B(63.78%)；BIN仍round356 ed71fec7…。
- new test_camera_pose_orientation_cache_fields.py 2 tests OK；memory57；32文件67 tests OK；
  dump_state --check OK；extraction269 artifacts/**7,426,538B**（state108216 +230B）。

## 2. 阶段2：upgrade34/35清partial backlog +45 verified

- `upgrade34`（低EA<0x4D0000）20条旧partial→verified，26 tests（含纠正sub_4BAE50
  metric3/6使用原始v8、sub_411720 _CHP/rint、sub_485100有符号0..18等）。
- `upgrade35`（高EA>=0x4D0000）25条旧partial→verified，25 tests。
- inventory **4933 verified / 685 untouched / 751 out_of_scope**；纯partial **683**；
  `cargo test --workspace` **4506 passed**；本轮新测试52（+memory1）；
  engine/assets/memory/gfx clippy无hard error。
- 用户要求提速：下轮起并行最多7个子代理（1阶段1+6个互斥EA区间的upgrade），
  每个用独立CARGO_TARGET_DIR防链接冲突；主控仍逐行校验合并。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 32文件67 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-365：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：CameraPose余40B unknown继续；Racer余额需watchpoint。
2. 阶段2：新名池耗尽；继续清partial backlog（下轮起6个互斥EA区间upgrade代理并行）与缺口证据归档。
3. 阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 4933 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 4506 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_camera_pose_orientation_cache_fields.py tools/memory_recon/test_camera_pose_mode_fields.py tools/memory_recon/test_camera_pose_animation_fields.py tools/memory_recon/test_camera_pose_probe_timer_fields.py tools/memory_recon/test_camera_pose_target_delta_fields.py tools/memory_recon/test_camera_pose_road_query_fields.py tools/memory_recon/test_racer_road_order_fields.py tools/memory_recon/test_racer_previous_lateral_offset_fields.py tools/memory_recon/test_racer_local_velocity_fields.py tools/memory_recon/test_racer_wheel_query_records_fields.py tools/memory_recon/test_racer_speed_extrapolation_fields.py tools/memory_recon/test_racer_lane_speed_base_fields.py tools/memory_recon/test_racer_speed_target_fields.py tools/memory_recon/test_racer_ai_power_factor_fields.py tools/memory_recon/test_racer_heading_fields.py tools/memory_recon/test_racer_road_lane_fields.py tools/memory_recon/test_racer_driving_direction_fields.py tools/memory_recon/test_racer_support_radius_fields.py tools/memory_recon/test_racer_road_surface_fields.py tools/memory_recon/test_racer_tire_curve_fields.py tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round366/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round366/`）：`stage1_progress_report.md`、
`camera_pose_coverage.json`、`present_final/present_compare.json`、
`stage4_gate_final_round366.log`、`dense_audit_final_tracked.log`。
