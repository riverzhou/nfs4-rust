# Round 361 交接：CameraPose probe/timer 2字段inferred；双路升级50条partial；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：CameraPose 0xD4 road_side_probe_offset f32 / 0xE8 target_delta_refresh_timer u32 inferred

- 0xD4：sub_43CBA0:91初值2.5f(1075838976)，多kind设1.5f(1069547520)；readers
  sub_43B700:26-33/sub_43B820:26-33取v19=*(float*)(pose+212)，v10..12=
  VRoad[pose.road_node].right(+36/40/44)*v19，以target±road_right*v19为query point
  调sub_43B500/sub_43AEA0 → camera路侧采样横向探测偏移；pairfinal kind2=1.5。
- 0xE8：sub_43CBA0:97零初值；sub_43F2C0:37-47与sub_440550:32-42当pose+0xE8==0时
  刷新pose+0xD8(target0+0xA08>0)与target_position_delta(0x20..2C，sign depends on
  branch)，然后置+0xE8=64 → cooldown/hysteresis计时槽；pairfinal kind2=0；
  decrement site未找到故inferred。0xD8/0xCC..D4仍未命名。
- CameraPose fields46→48，covered300→308/400B(**77.00%**)，unknown100→92，gaps仍5
  （0xCC..D4 8B +0xD8..E0 8B；0xE8..EC填完）。Racer未动：fields190/covered1004B(36.22%)/
  unknown1768B(63.78%)；BIN仍round356 ed71fec7…。
- new test_camera_pose_probe_timer_fields.py 2 tests OK；memory54；29文件61 tests OK；
  dump_state --check OK；extraction269 artifacts/**7,426,094B**（state107772 +80B）。

## 2. 阶段2：双路upgrade24/25清partial backlog +50 verified

- `upgrade24`（低EA<0x4D0000）25条旧partial→verified，22 tests。
- `upgrade25`（高EA>=0x4D0000）25条旧partial→verified，25 tests（纠正sub_517360记录
  首dword=a1/a2仅复制到+4/a4写+0x54；sub_5701E0返a5；sub_549A40失败返sub_54933C
  结果；sub_55BA70返dword_5C5A24的0x5AA7C0等；字符串常量核对）。
- inventory **4697 verified / 921 untouched / 751 out_of_scope**；纯partial **919**；
  `cargo test --workspace` **4261 passed**；本轮新测试48（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 29文件61 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-360：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：CameraPose余92B unknown（0x10..14、0xCC..D4、0xD8..E0、0xFC..104、0x124..164）继续。
2. 阶段2：新名池耗尽；继续双路清partial backlog与缺口证据归档。
3. 阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 4697 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 4261 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_camera_pose_probe_timer_fields.py tools/memory_recon/test_camera_pose_target_delta_fields.py tools/memory_recon/test_camera_pose_road_query_fields.py tools/memory_recon/test_racer_road_order_fields.py tools/memory_recon/test_racer_previous_lateral_offset_fields.py tools/memory_recon/test_racer_local_velocity_fields.py tools/memory_recon/test_racer_wheel_query_records_fields.py tools/memory_recon/test_racer_speed_extrapolation_fields.py tools/memory_recon/test_racer_lane_speed_base_fields.py tools/memory_recon/test_racer_speed_target_fields.py tools/memory_recon/test_racer_ai_power_factor_fields.py tools/memory_recon/test_racer_heading_fields.py tools/memory_recon/test_racer_road_lane_fields.py tools/memory_recon/test_racer_driving_direction_fields.py tools/memory_recon/test_racer_support_radius_fields.py tools/memory_recon/test_racer_road_surface_fields.py tools/memory_recon/test_racer_tire_curve_fields.py tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round361/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round361/`）：`stage1_progress_report.md`、
`camera_pose_coverage.json`、`present_final/present_compare.json`、
`stage4_gate_final_round361.log`、`dense_audit_final_tracked.log`。
