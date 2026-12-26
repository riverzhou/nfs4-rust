# Round 359 交接：CameraPose QueryRoad context镜像14字段verified；双路升级49条partial；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：切换CameraPose，0x7C..0xC8 76B = target0 racer QueryRoad context镜像

- sub_43AEA0：`qmemcpy(a1+120, *(DWORD*)(a1+4)+248, 0x50); return sub_439FE0(a2,a1+120);`
  （a1+120=0x78，target0+248=racer+0xF8）；a1=CameraPose。
- 落14字段=76B全部verified（与Racer main context逐项同构）：0x7C road_query_block_index
  i32；0x80 road_query_point f32x3；0x8C/90/94/98 road_hit_vertex_0..3_ptr ptr32；
  0x9C road_hit_normal f32x3；0xA8 road_hit_forward f32x3；0xB4 road_block_ptr；
  0xB8 road_polygon_indices_ptr；0xBC road_polygon_ptr；0xC0 road_node_changed_flag u16；
  0xC2 road_polygon_changed_flag u16；0xC4 road_query_fallback_code i32。
- pairfinal/gstate CameraPose这14字段逐项==racer0同名main context值（block_index133、
  point(-80.883934,8.173211,65.019348)、normal(.102173,.991974,-.073944)、fallback0）。
- **CameraPose coverage**：fields31→45，covered212→288/400B(**72.00%**)，unknown188→112B，
  gaps7→6（移除0x7C..0xC8）。Racer未改：fields190 covered1004B(36.22%) unknown1768B(63.78%)。
- new test_camera_pose_road_query_fields.py 2 tests OK；memory52；27文件57 tests OK；
  dump_state --check OK；extraction269 artifacts/**7,425,923B**（state107601，+824B）。

## 2. 阶段2：双路upgrade20/21清partial backlog +49 verified

- `upgrade20`（低EA<0x4D0000）25条旧partial→verified，21 tests（含纠正sub_46D630
  返回恒为原a2/out_y2160、sub_4B9450入口EDX保留）。
- `upgrade21`（高EA>=0x4D0000）24条旧partial→verified，24 tests：sub_4FAA80/4F3D60/
  4ED7F0/4E7AD0/5189F0/526160/537B20/539E60/5045C0/505610/54F1C0/56ABB0/
  575AC0/571910/4FBAE0/522AD0/5715B0/572180/557E40/56FBB0/56FB30/515A70/
  522FF0/4D5A60。
- 集成注意：旧ledger `sub_466C40` 第5列是malformed `partial?menu…`，本轮upgrade20
  替换为规范verified 5列行，policy恢复通过。upgrade20报告后续修正已重放同步。
- inventory **4597 verified / 1021 untouched / 751 out_of_scope**；纯partial **1019**；
  `cargo test --workspace` **4162 passed**；本轮新测试46（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 27文件57 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-358：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：CameraPose尚有112B unknown可继续；Racer剩余1768B unknown（records writer/wheel reader需watchpoint）。
2. 阶段2：新名池耗尽；继续双路清partial backlog与缺口证据归档。
3. 阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 4597 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 4162 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_camera_pose_road_query_fields.py tools/memory_recon/test_racer_road_order_fields.py tools/memory_recon/test_racer_previous_lateral_offset_fields.py tools/memory_recon/test_racer_local_velocity_fields.py tools/memory_recon/test_racer_wheel_query_records_fields.py tools/memory_recon/test_racer_speed_extrapolation_fields.py tools/memory_recon/test_racer_lane_speed_base_fields.py tools/memory_recon/test_racer_speed_target_fields.py tools/memory_recon/test_racer_ai_power_factor_fields.py tools/memory_recon/test_racer_heading_fields.py tools/memory_recon/test_racer_road_lane_fields.py tools/memory_recon/test_racer_driving_direction_fields.py tools/memory_recon/test_racer_support_radius_fields.py tools/memory_recon/test_racer_road_surface_fields.py tools/memory_recon/test_racer_tire_curve_fields.py tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round359/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round359/`）：`stage1_progress_report.md`、
`camera_pose_coverage.json`、`present_final/present_compare.json`、
`stage4_gate_final_round359.log`、`dense_audit_final_tracked.log`。
