# Round 353 交接：Racer 4×QueryRoadResult records落60字段；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：Racer 0x2E8..0x428 = 4×QueryRoadResult records，60字段/320B inferred

- bases 0x2E8/0x338/0x388/0x3D8，stride0x50，与Round338 main racer+0xF8 context
  逐项同构15字段：`wheel_query_{i}_road_node` u32、`block_index` i32、`point` f32x3、
  `vertex_0..3_ptr` ptr32、`normal` f32x3、`forward` f32x3、`block_ptr`、
  `polygon_indices_ptr`、`polygon_ptr`、`node_changed_flag` u16、`polygon_changed_flag`
  u16、`fallback_code` i32。writer仍未直接找到，标inferred；读证据：
- sub_50A3B0按hit sin/cos选v37=racer+0x2E8/+338/+388/+3D8传sub_4E2960；sub_4E2960
  读a7[16]=+0x40 poly_indices、a7[17]=+0x44 polygon_ptr（然后*(a7[17]+8)&0x1F）、
  a7[19]=+0x4C fallback。
- 数值：pairfinal racer0四record road_node1065、block_index133、normal(.102173,
  .991974,−.073944)、forward(.803589,−.12616,−.581573)、block_ptr0x61173C、
  indices0x5DA9118、polygon0x5DA8885=main；flags0x10000(node0/poly_changed1)、
  fallback0；points rec0(−79.604828,7.537025,65.019333)、rec1(−80.484177,7.537025,
  63.804291)、rec2(−82.190399,7.804867,65.039116)、rec3(−81.311050,7.804867,66.254158)。
  0x428..0x44C 36B仍UNKNOWN。
- fields122→182，covered652→972/2772B(**35.06%**)，unknown2120→1800B/racer(64.94%)，
  total14400；gaps27；aligned529→449(341全0/11恒定非0/2 per-racer/95变)+4B
  unaligned；new test_racer_wheel_query_records_fields.py；memory48；23文件49 tests OK；
  extract269 artifacts/**7,421,657B**；dump_state --check OK。

## 2. 阶段2：batch260新名池最后19个 + 20条旧partial升级upgrade9

- 新增 **21 verified**：`retail_align_batch260` 1 verified/18 partial（18 tests；
  真正新名池仅余19个全取；sub_456C00 verified；含reader sub_50A3B0/501860等）；
  `retail_align_upgrade9` 将20条旧partial替换为完整5列verified行（20 tests）。
- 升级：sub_450220/41EC50/557390/429F20/4668E0/47CB90/511FA0/517070/521060/
  576770/4727E0/55DC50/52E200/550CD0/477220/55C610/448FC0/4E6C30/442290/462DA0。
- 补证：恢复丢失参数/寄存器、模式字符串、dword步长高半字、状态机/递归闭包契约、
  cleanup路径、真实返回值等。
- inventory **4298 verified / 1320 untouched / 751 out_of_scope**；纯partial **1318**；
  `cargo test --workspace` **3912 passed**；本轮新模块38个数值测试（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 23文件49 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-352：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：Racer剩余1800B unknown continue writer/reader（0x428..44C 36B、0x1A0..1D4、1DC..1FC、5D0..6B0、6B4..7F8等）。
2. 阶段2：真正新名池已耗尽（r109仅19个全取）；后续聚焦旧partial backlog升级与缺口证据归档。
3. 阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 4298 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 3912 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_wheel_query_records_fields.py tools/memory_recon/test_racer_speed_extrapolation_fields.py tools/memory_recon/test_racer_lane_speed_base_fields.py tools/memory_recon/test_racer_speed_target_fields.py tools/memory_recon/test_racer_ai_power_factor_fields.py tools/memory_recon/test_racer_heading_fields.py tools/memory_recon/test_racer_road_lane_fields.py tools/memory_recon/test_racer_driving_direction_fields.py tools/memory_recon/test_racer_support_radius_fields.py tools/memory_recon/test_racer_road_surface_fields.py tools/memory_recon/test_racer_tire_curve_fields.py tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round353/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round353/`）：`stage1_progress_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round353.log`、
`dense_audit_final_tracked.log`。
