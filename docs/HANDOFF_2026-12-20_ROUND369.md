# Round 369 交接：CameraPose余28B负审计；六路upgrade48-53净+223 verified（诚实回退19条简化模型）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍快照partial。

## 1. 阶段1：CameraPose余28B静态审计负结果（无新字段）

- 对全部引用camera slot表dword_661950的decompiled函数（0043A650..00539F80约35个）搜索
  剩余offset literal及DWORD/float索引（[4]/[55]/[63]/[64]/[86]/[87]/[88]），无新实际
  reader；命中仅sub_43CBA0 per-kind init常量/构造清零或别的struct同名offset。
- 只剩init/write-only证据，不硬猜；仅docs/DUMP_COVERAGE.md追加负结论段（无YAML/golden/
  bridge/extraction改动）。保持CameraPose fields61，covered372/400B(93.00%)，unknown28，
  gaps4（0x10..14 4B、0xDC..E0 4B、0xFC..104 8B、0x158..164 12B）；Racer fields190/
  covered1004B/unknown1768B未动。

## 2. 阶段2：6路等量分位upgrade48-53（1+6=7子代理）

- upgrade48 `0x4010E0..0x45B200`：snippet33条/12 tests；14条简化模型（部分队列/矩阵/阈值/
  bank表假设）经代理披露后恢复partial → 净 **19 verified**。
- upgrade49 `0x45B4C0..0x4B9540`：45条/41 tests。
- upgrade50 `0x4B9DF0..0x4F77E0`：35条/33 tests（6条以已验证helper闭包建模，子函数
  54B9E0/454100/4F04A0等均已verified，保留）。
- upgrade51 `0x4F8610..0x51A9D0`：45条/45 tests。
- upgrade52 `0x51C6D0..0x554150`：45行/15 tests；5条近似推导（投影排列/角点映射/位组合）
  经代理披露后恢复partial → 净 **40 verified**。
- upgrade53 `0x5548A0..0x588CE0`：39条/37 tests（余6，未硬标）。
- 合计snippet242行verified，诚实回退19条，净 **+223**；inventory **5569 verified /
  49 untouched / 751 out_of_scope**；纯partial **47**；`cargo test --workspace`
  **5042 passed**；本轮新测试183；upgrade48 sub405A00的`dir*0`占位已加
  allow(clippy::erasing_op)并注释（该行已回退partial），engine/gfx clippy rc0。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 33文件69 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-368：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：CameraPose余28B只剩init/write-only证据，永久UNKNOWN候选；Racer余额需watchpoint；
   可切其它整体dump对象。
2. 阶段2：纯partial只剩 **47**，其中19条简化模型已诚实回退；下轮可继续6路等量分位并行清。
3. 阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 5569 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 5042 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_camera_pose_lens_lane_fields.py tools/memory_recon/test_camera_pose_orientation_cache_fields.py tools/memory_recon/test_camera_pose_mode_fields.py tools/memory_recon/test_camera_pose_animation_fields.py tools/memory_recon/test_camera_pose_probe_timer_fields.py tools/memory_recon/test_camera_pose_target_delta_fields.py tools/memory_recon/test_camera_pose_road_query_fields.py tools/memory_recon/test_racer_road_order_fields.py tools/memory_recon/test_racer_previous_lateral_offset_fields.py tools/memory_recon/test_racer_local_velocity_fields.py tools/memory_recon/test_racer_wheel_query_records_fields.py tools/memory_recon/test_racer_speed_extrapolation_fields.py tools/memory_recon/test_racer_lane_speed_base_fields.py tools/memory_recon/test_racer_speed_target_fields.py tools/memory_recon/test_racer_ai_power_factor_fields.py tools/memory_recon/test_racer_heading_fields.py tools/memory_recon/test_racer_road_lane_fields.py tools/memory_recon/test_racer_driving_direction_fields.py tools/memory_recon/test_racer_support_radius_fields.py tools/memory_recon/test_racer_road_surface_fields.py tools/memory_recon/test_racer_tire_curve_fields.py tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round369/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round369/`）：`stage1_progress_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round369.log`、
`dense_audit_final_tracked.log`。
