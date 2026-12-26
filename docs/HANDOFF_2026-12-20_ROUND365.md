# Round 365 交接：CameraPose road_clamp_mode / camera_collision_enabled inferred；双路升级50条partial

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：CameraPose 0xCC road_clamp_mode / 0xD0 camera_collision_enabled u32 inferred

- 0xCC road_clamp_mode：sub_43CBA0 per-kind写pose+204初值0/1/2；reader
  sub_43BE50:10-18 a1[51]=*(pose+204)：!=0调sub_43B700(road probe)/sub_43B820/
  sub_43B500/sub_43B390，若a1[51]!=2或target speed<threshold则调sub_43B940
  → 0/1/2 road correction/clamp mode；pairfinal kind2=2。
- 0xD0 camera_collision_enabled：sub_43CBA0 per-kind写pose+208=0/1；sub_43BE50:19-20
  `if(a1[52]!=0) sub_43B0E0((float*)a4,a1[31],v4)`；sub_43B0E0遍历world collision
  对象/网格(dword_86FA60/5E05B0/64F1A8)按距离<=半径调sub_43AEE0 → camera obstacle
  collision enable flag；pairfinal kind2=0。
- CameraPose fields52→54，covered324→332/400B(**83.00%**)，unknown76→68，gaps6→5
  （0xCC..D4填完）。Racer未动：fields190/covered1004B(36.22%)/unknown1768B(63.78%)；
  BIN仍round356 ed71fec7…。
- new test_camera_pose_mode_fields.py 2 tests OK；memory56；31文件65 tests OK；
  dump_state --check OK；extraction269 artifacts/**7,426,308B**（state107986 +69B）。

## 2. 阶段2：双路upgrade32/33清partial backlog +50 verified

- `upgrade32`（低EA<0x4D0000）25条旧partial→verified，25 tests。
- `upgrade33`（高EA>=0x4D0000）25条旧partial→verified，25 tests（RegOpenKeyExA/
  RegQueryValueExA/RegSetValueExA完整参数；index4→5递归；flags0x78/模式0x7E；
  CommProp+0x3C地址；450有符号idiv商+400/余数；PMADDWD/paddw/64位进位等）。
- 集成注意：upgrade32 snippet先出20行、后补25行；补merge5条后全入账。
- inventory **4888 verified / 730 untouched / 751 out_of_scope**；纯partial **728**；
  `cargo test --workspace` **4454 passed**；本轮新测试51（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 31文件65 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-364：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：CameraPose余68B unknown（0x10..14、0xCC..D4、0xDC..E0、0xFC..104、0x124..14C、0x158..164）继续。
2. 阶段2：新名池耗尽；继续双路清partial backlog与缺口证据归档。
3. 阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 4888 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 4454 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_camera_pose_mode_fields.py tools/memory_recon/test_camera_pose_animation_fields.py tools/memory_recon/test_camera_pose_probe_timer_fields.py tools/memory_recon/test_camera_pose_target_delta_fields.py tools/memory_recon/test_camera_pose_road_query_fields.py tools/memory_recon/test_racer_road_order_fields.py tools/memory_recon/test_racer_previous_lateral_offset_fields.py tools/memory_recon/test_racer_local_velocity_fields.py tools/memory_recon/test_racer_wheel_query_records_fields.py tools/memory_recon/test_racer_speed_extrapolation_fields.py tools/memory_recon/test_racer_lane_speed_base_fields.py tools/memory_recon/test_racer_speed_target_fields.py tools/memory_recon/test_racer_ai_power_factor_fields.py tools/memory_recon/test_racer_heading_fields.py tools/memory_recon/test_racer_road_lane_fields.py tools/memory_recon/test_racer_driving_direction_fields.py tools/memory_recon/test_racer_support_radius_fields.py tools/memory_recon/test_racer_road_surface_fields.py tools/memory_recon/test_racer_tire_curve_fields.py tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round365/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round365/`）：`stage1_progress_report.md`、
`camera_pose_coverage.json`、`present_final/present_compare.json`、
`stage4_gate_final_round365.log`、`dense_audit_final_tracked.log`。
