# Round 367 交接：CameraPose lens/lane fields；六路并行upgrade36-41 +163 verified

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：CameraPose 0x124 lens_distance_scale f32 / 0x144 road_lane_side_flag u32 inferred

- 0x124：sub_43CBA0:219/sub_43C870:23 init1086324736=3.5f；sub_43FB50末调
  sub_43ECA0(v8,v6,v2,v7[73])，v7[73] float*=0x124为a4；sub_43ECA0 position=a2后算
  v6=sub_4E9830(a3,a2)，若v6>a4且a4!=0则pose+84(0x54 lens)=v6/a4否则lens=0
  → 障碍距离推lens的distance normalizer；pairfinal active kind2=0且lens0吻合。
- 0x144：sub_43FB50:23-33写*((DWORD*)v7+81)=*(DWORD*)(target0+1476)<7
  （target0+1476=已证road_lane_index）→再传sub_43F860(a1=road_node,a2=out,a3=flag)：
  a3!=0用VRoad right_lane_count(+72)/right_lane_width(+60)*right向量，a3==0用
  left_lane_count(+68)/left_lane_width(+56)-right向量 → lane-side selector（1=right）；
  pairfinal kind2=0（该路径未运行）。
- 其余0x140只sub_43FB50置0/1与dword_661960计数、0x158..160只kind init、0x10/DC/FC..100
  仅init/reset，未命名。
- CameraPose fields58→60，covered360→368/400B(**92.00%**)，unknown40→32，gaps6→5
  （0x124..128消失，0x140..148缩0x140..144 4B）。Racer未动fields190/covered1004B/
  unknown1768B。新test_camera_pose_lens_lane_fields.py 2 tests OK；memory58；
  33文件69 tests OK；extraction269 artifacts/**7,426,608B**（state108286 +70B）。

## 2. 阶段2：6个互斥EA区间upgrade并行（1阶段1+6 upgrade=7子代理） +163 verified

- upgrade36 `<0x430000`：25条→verified，25 tests。
- upgrade37 `0x430000..0x470000`：28条→verified，28 tests。
- upgrade38 `0x470000..0x4A0000`：25条→verified，25 tests；clippy重复条件死分支按decomp
  v18!=0/−16758122 else default修正。
- upgrade39 `0x4A0000..0x4D0000`：25条→verified，25 tests；snippet转义竖线规范为全角后入账。
- upgrade40 `0x4D0000..0x520000`：30条→verified，31 tests（含已verified sub_510890保留测试
  不计ledger；剔除误收510890后改505A60；修1个测试期望）。
- upgrade41 `>=0x520000`：30条→verified，30 tests。
- inventory **5096 verified / 522 untouched / 751 out_of_scope**；纯partial **520**；
  `cargo test --workspace` **4671 passed**；本轮新测试165（含memory1）；
  engine/assets/memory/gfx clippy无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 33文件69 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-366：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：CameraPose余32B unknown继续；Racer余额需watchpoint。
2. 阶段2：新名池耗尽；继续6路互斥EA区间并行清partial backlog（本轮+163条），下轮仍可7子代理。
3. 阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 5096 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 4671 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_camera_pose_lens_lane_fields.py tools/memory_recon/test_camera_pose_orientation_cache_fields.py tools/memory_recon/test_camera_pose_mode_fields.py tools/memory_recon/test_camera_pose_animation_fields.py tools/memory_recon/test_camera_pose_probe_timer_fields.py tools/memory_recon/test_camera_pose_target_delta_fields.py tools/memory_recon/test_camera_pose_road_query_fields.py tools/memory_recon/test_racer_road_order_fields.py tools/memory_recon/test_racer_previous_lateral_offset_fields.py tools/memory_recon/test_racer_local_velocity_fields.py tools/memory_recon/test_racer_wheel_query_records_fields.py tools/memory_recon/test_racer_speed_extrapolation_fields.py tools/memory_recon/test_racer_lane_speed_base_fields.py tools/memory_recon/test_racer_speed_target_fields.py tools/memory_recon/test_racer_ai_power_factor_fields.py tools/memory_recon/test_racer_heading_fields.py tools/memory_recon/test_racer_road_lane_fields.py tools/memory_recon/test_racer_driving_direction_fields.py tools/memory_recon/test_racer_support_radius_fields.py tools/memory_recon/test_racer_road_surface_fields.py tools/memory_recon/test_racer_tire_curve_fields.py tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round367/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round367/`）：`stage1_progress_report.md`、
`camera_pose_coverage.json`、`present_final/present_compare.json`、
`stage4_gate_final_round367.log`、`dense_audit_final_tracked.log`。
