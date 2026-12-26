# Round 363 交接：CameraPose animation fields inferred；upgrade28/29 +41 verified；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：CameraPose 0x14C camera_animation_id / 0x150 camera_animation_handle i32 inferred

- 0x14C：sub_43CBA0:305/307/321 per-kind初值5/4/0，sub_43C870:31-32同；reader
  sub_43C5D0返回*(DWORD*)(dword_661950[slot]+332) active camera slot，sub_440300:70
  传*(pose+332)给已验证helper sub_41F170（timed camera-animation/matrix row swap）。
- 0x150：sub_43CBA0:308/322 init −1；sub_440300:25-45若!=−1调sub_41F220(handle,&vec,
  matrix)（已verified timed sample）、sub_41F360(handle)查ready、失败sub_41EB40(handle)
  停止并置−1；sub_43A990:41-44 kind17 cleanup同stop handle并−1 → active camera-animation
  handle（−1未激活）。pairfinal/gstate active kind2两值=0。
- 余0x124..14C/154..164只有kind init常量；0xCC..D4、0xDC..E0、0xFC..100、0x10..14
  仍无CameraPose reader，未命名。
- CameraPose fields49→51，covered312→320/400B(**80.00%**)，unknown88→80，gaps5→6
  （0x14C..154填完，0x124..164切成0x124..14C40B+0x154..16416B）。Racer未动：
  fields190/covered1004B(36.22%)/unknown1768B(63.78%)；BIN仍round356 ed71fec7…。
- new test_camera_pose_animation_fields.py 2 tests OK；memory55；30文件63 tests OK；
  dump_state --check OK；extraction269 artifacts/**7,426,202B**（state107880 +72B）。

## 2. 阶段2：双路upgrade28/29清partial backlog +41 verified

- `upgrade28`（低EA<0x4D0000）16条旧partial→verified，16 tests（因停止指令未扩到20）。
- `upgrade29`（高EA>=0x4D0000）25条旧partial→verified，25 tests（sub_4FB790尾i=7使
  EDX=0x70→word_82650C/HIWORD=0x70、0x82656A=0xFFFE；0x4FF402 cmp恒等→x87不可达；
  7参cdecl 0x86/0x87 payload a3上限250；0xDE4起32 slots；向零截断等）。
- inventory **4788 verified / 830 untouched / 751 out_of_scope**；纯partial **828**；
  `cargo test --workspace` **4353 passed**；本轮新测试42（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 30文件63 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-362：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：CameraPose余80B unknown（0x10..14、0xCC..D4、0xDC..E0、0xFC..104、0x124..14C、0x154..164）继续。
2. 阶段2：新名池耗尽；继续双路清partial backlog与缺口证据归档。
3. 阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 4788 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 4353 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_camera_pose_animation_fields.py tools/memory_recon/test_camera_pose_probe_timer_fields.py tools/memory_recon/test_camera_pose_target_delta_fields.py tools/memory_recon/test_camera_pose_road_query_fields.py tools/memory_recon/test_racer_road_order_fields.py tools/memory_recon/test_racer_previous_lateral_offset_fields.py tools/memory_recon/test_racer_local_velocity_fields.py tools/memory_recon/test_racer_wheel_query_records_fields.py tools/memory_recon/test_racer_speed_extrapolation_fields.py tools/memory_recon/test_racer_lane_speed_base_fields.py tools/memory_recon/test_racer_speed_target_fields.py tools/memory_recon/test_racer_ai_power_factor_fields.py tools/memory_recon/test_racer_heading_fields.py tools/memory_recon/test_racer_road_lane_fields.py tools/memory_recon/test_racer_driving_direction_fields.py tools/memory_recon/test_racer_support_radius_fields.py tools/memory_recon/test_racer_road_surface_fields.py tools/memory_recon/test_racer_tire_curve_fields.py tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round363/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round363/`）：`stage1_progress_report.md`、
`camera_pose_coverage.json`、`present_final/present_compare.json`、
`stage4_gate_final_round363.log`、`dense_audit_final_tracked.log`。
