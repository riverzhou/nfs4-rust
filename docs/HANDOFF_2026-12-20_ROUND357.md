# Round 357 交接：Racer 字段负结果归档；双路升级50条partial；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：本轮负结果（无新字段；Racer仍fields190/covered1004B/36.22%）

- 0x428..0x434 12B仅与sub_44DC60 zero条件/碰撞局部修正相关（sub_501860:255写
  +0x430，sub_40E340局部速度变换不读它们），无独立语义名→不猜。
- 0x1A4..0x1D4 48B pairfinal8 racers全0且未找到writer。
- 0x1DC per-car f32（r0=12.579174，r1≈6.59e-10，r2≈6.60e-10）无明确writer/reader，
  其余racers0。
- 0x1FC..0x214为sub_4448D0 reset defaults(1,1.0,256)无语义；0x80C..0x818 AI三float
  仅sub_419530 reset写入无生成writer。
- 0x27C/0x29C racers1..7恰等于local_velocity_forward但racer0不等且未找到writer，
  数值巧合不能命名；0x2E8四record writer仍未找到、60fields仍inferred；
  0x16C..0x19C无direct reader命中仍inferred。
- 未改YAML/golden/bridge/extraction；BIN仍round356 racer_remaining_unknown.bin
  14176B SHA `ed71fec7…`；建议后续对Racer创建/复位路径做watchpoint或整块copy扫描
  找records writer；0x428尾先确认sub_44DC60调用者a2向量语义。

## 2. 阶段2：双路upgrade16/17清partial backlog +50 verified

- `upgrade16`（低EA<0x4D0000）25条旧partial→verified，22 tests：sub_40CCC0/40CC60/
  453310/464180/47A5A0/43A6F0/438720/4185C0/45D610/42E7E0/46E0D0/473120/
  4731F0/473360/488760/4887E0/4A7A60/4C6660/408380/43ED10/47EF50/459E10/
  42CDF0/410290/443D40。
- `upgrade17`（高EA>=0x4D0000）25条旧partial→verified，25 tests：sub_4F3490/4E0550/
  4D1910/4F16D0/4F3640/4EC690/4EF280/4EFEA0/4F1EF0/529F00/5194F0/54909C/
  57E970/518750/4F15A0/573D80/4EC8E0/4F3000/5388D0/55A9A0/564590/538170/
  54A5F0/4F2790/5646C0。
- 补证：寄存器/栈参/真实返回、chunk协议0x50/0x28、有符号diff、三次查找ID/栈参、
  一次写EAX不改EDX、14名字+handler表、THRASH_DRIVERNAME getenv、memset清零/
  向零截断/void调用序、8248B模板/递归游标等。
- inventory **4498 verified / 1120 untouched / 751 out_of_scope**；纯partial **1118**；
  `cargo test --workspace` **4070 passed**；本轮新测试47；
  engine/assets/memory/gfx clippy无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 26文件55 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-356：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：Racer剩余1768B unknown；本轮负证据见上，建议watchpoint/整块copy扫描。
2. 阶段2：新名池耗尽；继续双路清partial backlog（本轮50条）与缺口证据归档。
3. 阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 4498 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 4070 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_road_order_fields.py tools/memory_recon/test_racer_previous_lateral_offset_fields.py tools/memory_recon/test_racer_local_velocity_fields.py tools/memory_recon/test_racer_wheel_query_records_fields.py tools/memory_recon/test_racer_speed_extrapolation_fields.py tools/memory_recon/test_racer_lane_speed_base_fields.py tools/memory_recon/test_racer_speed_target_fields.py tools/memory_recon/test_racer_ai_power_factor_fields.py tools/memory_recon/test_racer_heading_fields.py tools/memory_recon/test_racer_road_lane_fields.py tools/memory_recon/test_racer_driving_direction_fields.py tools/memory_recon/test_racer_support_radius_fields.py tools/memory_recon/test_racer_road_surface_fields.py tools/memory_recon/test_racer_tire_curve_fields.py tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round357/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round357/`）：`stage1_progress_report.md`（负结果）、
`present_final/present_compare.json`、`stage4_gate_final_round357.log`、
`dense_audit_final_tracked.log`。
