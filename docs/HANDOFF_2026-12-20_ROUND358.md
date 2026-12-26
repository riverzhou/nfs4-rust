# Round 358 交接：Racer records writer再次负结果；双路升级50条partial；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：再次负结果（无新字段；Racer仍fields190/covered1004B/36.22%）

- 复核0x2E8..0x428四records writer：sub_439FE0全部caller与qmemcpy/80-byte copies扫描；
  新发现sub_4F51A0:18 `qmemcpy(v8,(a1+248),0x50)` 只是main context→栈本地v8
  （callers sub_4F52C0/4F5320只输出本地v2），sub_4F4F90:34是main→本地v13；无
  dst=racer+744/824/904/984的qmemcpy/赋值写；60fields仍inferred。
- 0x16C..0x19C direct reader：sub_4F4D90返值未被sub_4F63D0保存，字符串/immediate
  扫描无匹配；仍inferred。
- 0x428尾、1A4..1D4、1DC、1FC..214、80C..818、27C/29C复核仍无足够语义/写路径，不猜。
- 未改YAML/golden/bridge/extraction；BIN仍round356 14176B SHA `ed71fec7…`；
  records writer建议内存写watch或模板整块copy；wheel contacts direct reader同样需watch。

## 2. 阶段2：双路upgrade18/19清partial backlog +50 verified

- `upgrade18`（低EA<0x4D0000）25条旧partial→verified，25 tests：sub_465380/42E0B0/
  488B40/46CE10/497A60/4C2FF0/4B32C0/47DBD0/48F100/49A490/4BCC10/4A3360/
  401710/40C2B0/4888E0/429A00/44FEE0/4040A0/4C69F0/49F240/442E50/4C6F40/
  468580/4A1020/47BEB0。
- `upgrade19`（高EA>=0x4D0000）25条旧partial→verified，21 tests：sub_576330/5761E0/
  575E40/5763C0/5764B0/576AD0/5771D0/5777B0/576CB0/576D20/576DA0/5766A0/
  574D10/574D80/549D80/54933C/54A560/55C8A0/52E540/54CDF0/57CA4C/566C50/
  57C7F0/549AC4/54AE20。
- 补证：恢复寄存器/真实返回值、while等待row+16/deadline、队列剩余计数、
  checksum/transport回调/object timer、ATD字符串命令、状态机/清零/路径回调等。
- 集成注意：upgrade19的sub_549D80测试曾无限迭代挂起，主控终止后代理改为
  used+remaining=limit有界并全过；并发cargo LNK1104由终止挂起测试后恢复。
- inventory **4548 verified / 1070 untouched / 751 out_of_scope**；纯partial **1068**；
  `cargo test --workspace` **4116 passed**；本轮新测试46；
  engine/assets/memory/gfx clippy无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 26文件55 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-357：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：Racer剩余1768B unknown；records writer / wheel reader需watchpoint或模板copy。
2. 阶段2：新名池耗尽；继续双路清partial backlog（本轮50条）与缺口证据归档。
3. 阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 4548 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 4116 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_road_order_fields.py tools/memory_recon/test_racer_previous_lateral_offset_fields.py tools/memory_recon/test_racer_local_velocity_fields.py tools/memory_recon/test_racer_wheel_query_records_fields.py tools/memory_recon/test_racer_speed_extrapolation_fields.py tools/memory_recon/test_racer_lane_speed_base_fields.py tools/memory_recon/test_racer_speed_target_fields.py tools/memory_recon/test_racer_ai_power_factor_fields.py tools/memory_recon/test_racer_heading_fields.py tools/memory_recon/test_racer_road_lane_fields.py tools/memory_recon/test_racer_driving_direction_fields.py tools/memory_recon/test_racer_support_radius_fields.py tools/memory_recon/test_racer_road_surface_fields.py tools/memory_recon/test_racer_tire_curve_fields.py tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round358/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round358/`）：`stage1_progress_report.md`（负结果）、
`present_final/present_compare.json`、`stage4_gate_final_round358.log`、
`dense_audit_final_tracked.log`。
