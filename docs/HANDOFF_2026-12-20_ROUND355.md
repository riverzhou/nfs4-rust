# Round 355 交接：Racer previous_lateral_offset inferred；双路升级50条partial；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：Racer previous_lateral_offset @0x1A0 f32 inferred（4B/racer）

- sub_4F63D0（由sub_4F64E0 velocity_update调用）lines24-35计算
  diff=racer.position(+8/C/10)−VRoad[road_node].refpoint，调sub_5470C0(diff,right)
  点积，写v11[104]=racer+416=0x1A0；sub_4F4590:39初始化也写v15[104]=*v14。
- reader sub_448680:19读a1+416调sub_41CCE0(node,value)算lane index(0x5C4)；
  sub_4F48D0:18 reset0。
- pairfinal [−2.393888,1.519334,−2.461003,1.473576,−2.540210,1.540209,
  −2.627984,1.773601]与0x818 lateral同号但值不同(cached/previous)。
- fields188→189，covered996→1000/2772B(**36.08%**)，unknown1776→1772B/racer(63.92%)，
  total14176；gaps27；aligned443→442(341全0/11恒定非0/2 per-racer/88变)+4B
  unaligned；new test_racer_previous_lateral_offset_fields.py；memory50；25文件53 tests OK；
  extract269 artifacts/**7,424,851B**；dump_state --check OK。

## 2. 阶段2：双路upgrade12/13清partial backlog +50 verified

- `upgrade12`（低EA<0x4D0000）25条旧partial→verified，14 tests：sub_451030/451060/
  451090/4510C0/4510F0/451120/451150/4512A0/4512E0/451300/451340/451360/452560/
  452280/472560/466090/416550/4B34E0/46E160/46CEA0/4B7640/489910/463530/
  4663D0/41AFD0。
- `upgrade13`（高EA>=0x4D0000）25条旧partial→verified，12 tests：sub_557160/557170/
  557190/551070/551110/566AA0/5704E0/56F8B0/54C0B0/574E70/55F340/557990/5508F0/
  550820/556E70/5524E0/54CA30/52FE50/4ECA90/53AFD0/55EFB0/513B00/4D1B70/
  4FC340/4FC5E0。
- 补证：寄存器/栈参/返回EAX透传、degraded分支/retry/vtable+0x4C/f32舍入/16字节清零等；
  无新partial。
- inventory **4398 verified / 1220 untouched / 751 out_of_scope**；纯partial **1218**；
  `cargo test --workspace` **3985 passed**；本轮新测试27（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 25文件53 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-354：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：Racer剩余1772B unknown continue writer/reader。
2. 阶段2：新名池耗尽；继续双路清partial backlog（本轮50条）与缺口证据归档。
3. 阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 4398 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 3985 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_previous_lateral_offset_fields.py tools/memory_recon/test_racer_local_velocity_fields.py tools/memory_recon/test_racer_wheel_query_records_fields.py tools/memory_recon/test_racer_speed_extrapolation_fields.py tools/memory_recon/test_racer_lane_speed_base_fields.py tools/memory_recon/test_racer_speed_target_fields.py tools/memory_recon/test_racer_ai_power_factor_fields.py tools/memory_recon/test_racer_heading_fields.py tools/memory_recon/test_racer_road_lane_fields.py tools/memory_recon/test_racer_driving_direction_fields.py tools/memory_recon/test_racer_support_radius_fields.py tools/memory_recon/test_racer_road_surface_fields.py tools/memory_recon/test_racer_tire_curve_fields.py tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round355/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round355/`）：`stage1_progress_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round355.log`、
`dense_audit_final_tracked.log`。
