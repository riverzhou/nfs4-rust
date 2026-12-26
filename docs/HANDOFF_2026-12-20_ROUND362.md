# Round 362 交接：CameraPose target_wrong_way_flag inferred；双路升级50条partial；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：CameraPose target_wrong_way_flag @0xD8 u32 inferred（4B）

- sub_43F2C0:39/sub_440550:34在pose+0xE8==0刷新块写
  `*(DWORD*)(pose+216)=*(DWORD*)(target0+2568)>0`（随后timer=64）；sub_43CBA0:94 init0。
- target0+2568=Racer+0xA08：sub_427710更新v4=dot(a2,VRoad[road_node].forward)，
  dword_7C4CF0则-v4；v4>=0 counter=0；v4<0且grounded/非AI flags时++counter，
  >=64且<148每32tick触发sub_42E170，148停止 → 持续逆行/wrong-way计数器；
  CameraPose+0xD8=target racer是否wrong-way>0；pairfinal/gstate active kind2=0。
  未把Racer+0xA08加入Racer layout（保持fields190）。
- 0x124..164 16words只在kind switch写初值，无literal reader；0xCC/D0、0xFC/100、
  0xDC同只有kind init无reader，未命名。
- CameraPose fields48→49，covered308→312/400B(**78.00%**)，unknown92→88，gaps仍5
  （0xD8填完，0xD8..E0缩0xDC..E0 4B）。Racer未动：fields190/covered1004B(36.22%)/
  unknown1768B(63.78%)；BIN仍round356 ed71fec7…。
- 更新test_camera_pose_probe_timer_fields.py；memory54；29文件61 tests OK；
  dump_state --check OK；extraction269 artifacts/**7,426,130B**（state107808 +36B）。

## 2. 阶段2：双路upgrade26/27清partial backlog +50 verified

- `upgrade26`（低EA<0x4D0000）25条旧partial→verified，25 tests。
- `upgrade27`（高EA>=0x4D0000）25条旧partial→verified，25 tests。sub_55D160证据
  含竖线最初被validator跳过；代理修为文字后补merge，25行全入账。
- inventory **4747 verified / 871 untouched / 751 out_of_scope**；纯partial **869**；
  `cargo test --workspace` **4311 passed**；本轮新测试50；
  engine/assets/memory/gfx clippy无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 29文件61 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-361：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：CameraPose余88B unknown（0x10..14、0xCC..D4、0xDC..E0、0xFC..104、0x124..164）继续。
2. 阶段2：新名池耗尽；继续双路清partial backlog与缺口证据归档。
3. 阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 4747 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 4311 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_camera_pose_probe_timer_fields.py tools/memory_recon/test_camera_pose_target_delta_fields.py tools/memory_recon/test_camera_pose_road_query_fields.py tools/memory_recon/test_racer_road_order_fields.py tools/memory_recon/test_racer_previous_lateral_offset_fields.py tools/memory_recon/test_racer_local_velocity_fields.py tools/memory_recon/test_racer_wheel_query_records_fields.py tools/memory_recon/test_racer_speed_extrapolation_fields.py tools/memory_recon/test_racer_lane_speed_base_fields.py tools/memory_recon/test_racer_speed_target_fields.py tools/memory_recon/test_racer_ai_power_factor_fields.py tools/memory_recon/test_racer_heading_fields.py tools/memory_recon/test_racer_road_lane_fields.py tools/memory_recon/test_racer_driving_direction_fields.py tools/memory_recon/test_racer_support_radius_fields.py tools/memory_recon/test_racer_road_surface_fields.py tools/memory_recon/test_racer_tire_curve_fields.py tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round362/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round362/`）：`stage1_progress_report.md`、
`camera_pose_coverage.json`、`present_final/present_compare.json`、
`stage4_gate_final_round362.log`、`dense_audit_final_tracked.log`。
