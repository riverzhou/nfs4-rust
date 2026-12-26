# Round 368 交接：CameraPose position_change_hold_flag；六路等量分位upgrade +250净verified

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：CameraPose position_change_hold_flag @0x140 u32 inferred（4B）

- sub_43FB50（kind8 update，sub_4414E0 case8调）若pose.position(+0x14..1C) != road
  lane anchor v6：v7[78]=0x138=0、++dword_661960；若counter<3写v7[80]=1
  （byte320=0x140），else v7[80]=0.0、v8[21]（pose+0x54 lens）=0、dword_661960=0，
  再sub_512880；随后sub_43ECA0(...v7[73]=lens_distance_scale)、sub_43BB50、sub_43F790。
- 即position jump/reset后前两帧hold flag第三帧清零，pairfinal active kind2=0
  （路径未启用），无独立reader故inferred。
- 余0x158..164只kind init，0xDC..E0/FC..104/10..14无reader未命名。
- CameraPose fields60→61，covered368→372/400B(**93.00%**)，unknown32→28，gaps5→4
  （0x140..144 4B填完）。Racer未动fields190/covered1004B/unknown1768B。
- 修改test_camera_pose_lens_lane_fields.py；memory58；33文件69 tests OK；
  extraction269 artifacts/**7,426,648B**（state108326 +40B）。

## 2. 阶段2：6个等量分位EA区间upgrade并行（1+6=7子代理）

- upgrade42 `0x4010E0..0x44BD80`：45条/45 tests。
- upgrade43 `0x44C430..0x4A6F90`：50条/6 tests；clippy u8 alpha>=255永真比较改==255。
- upgrade44 `0x4A8480..0x4EB320`：48条/47 tests。
- upgrade45 `0x4EB5D0..0x520B90`：15条/19 tests；sub_51B890旧malformed行原已计verified。
- upgrade46 `0x5211F0..0x55A580`：45条/45 tests；first-col 36项规范大小写已纠正。
- upgrade47 `0x55B3A0..0x588CE0`：48条/26 tests。
- 合计251条verified行，净新增 **250**；inventory **5346 verified /272 untouched/
  751 out_of_scope**；纯partial **270**；`cargo test --workspace` **4859 passed**；
  本轮新测试188；engine/assets/memory/gfx clippy无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 33文件69 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-367：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：CameraPose余28B unknown继续；Racer余额需watchpoint。
2. 阶段2：只剩纯partial270条；下轮继续6路等量分位并行（每路约45条），预计可清完大部分。
3. 阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 5346 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 4859 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_camera_pose_lens_lane_fields.py tools/memory_recon/test_camera_pose_orientation_cache_fields.py tools/memory_recon/test_camera_pose_mode_fields.py tools/memory_recon/test_camera_pose_animation_fields.py tools/memory_recon/test_camera_pose_probe_timer_fields.py tools/memory_recon/test_camera_pose_target_delta_fields.py tools/memory_recon/test_camera_pose_road_query_fields.py tools/memory_recon/test_racer_road_order_fields.py tools/memory_recon/test_racer_previous_lateral_offset_fields.py tools/memory_recon/test_racer_local_velocity_fields.py tools/memory_recon/test_racer_wheel_query_records_fields.py tools/memory_recon/test_racer_speed_extrapolation_fields.py tools/memory_recon/test_racer_lane_speed_base_fields.py tools/memory_recon/test_racer_speed_target_fields.py tools/memory_recon/test_racer_ai_power_factor_fields.py tools/memory_recon/test_racer_heading_fields.py tools/memory_recon/test_racer_road_lane_fields.py tools/memory_recon/test_racer_driving_direction_fields.py tools/memory_recon/test_racer_support_radius_fields.py tools/memory_recon/test_racer_road_surface_fields.py tools/memory_recon/test_racer_tire_curve_fields.py tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round368/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round368/`）：`stage1_progress_report.md`、
`camera_pose_coverage.json`、`present_final/present_compare.json`、
`stage4_gate_final_round368.log`、`dense_audit_final_tracked.log`。
