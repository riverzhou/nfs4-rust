# Round 356 交接：Racer road_order_index verified；双路升级50条partial；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：Racer road_order_index @0x1F4 u32 verified（4B/racer）

- sub_44EE00对dword_661D18 racers按*(DWORD*)(racer+248)=road_node升序insertion-sort
  （dword_7C4CF0 reverse模式则反转列表），然后for i=0..count-1写
  *(DWORD*)(dword_661D18[i]+500)=i；即racer+0x1F4=按road_node进度排序0-based race order index。
- reader sub_41DD20:13用*(a1+500)于*(a1+244)+18*index<=a2+v3比较；sub_4448D0:118 reset0。
  与rank(0x2A4=676,sub_4CF010 standings)不同：pairfinal road_order_index[0..7]与
  road_node[1065,1068,1071,1074,1077,1080,1083,1086]升序严格一致，rank[8..1]。
- fields189→190，covered1000→1004/2772B(**36.22%**)，unknown1772→1768B/racer(63.78%)，
  total14144；gaps27；aligned442→441(341全0/11恒定非0/2 per-racer/87变)+4B
  unaligned；new test_racer_road_order_fields.py；memory51；26文件55 tests OK；
  extract269 artifacts/**7,425,099B**；dump_state --check OK。

## 2. 阶段2：双路upgrade14/15清partial backlog +50 verified

- `upgrade15`（高EA>=0x4D0000）25条旧partial→verified，17 tests：sub_4F85C0/4F85E0/
  5187C0/5187E0/518830/518B10/52A200/589810/52A1C0/511710/52C3C0/5360A0/
  4F22B0/4F2320/566980/52DB10/52E340/52E3E0/52E420/52E380/542AB0/4FB840/
  4E8920/52AD90/510A10。
- `upgrade14`（低EA<0x4D0000）25条旧partial→verified，20 tests：sub_477520/47ED60/
  4690D0/4BCBB0/453550/479820/47F3C0/4A7700/431AB0/463BB0/49D550/4C00B0/
  4C00F0/4C0130/4BFDC0/4C6620/42E510/47A020/430410/48DF60/492F30/441C40/
  441CA0/4B70E0/4C03B0。
- 补证：寄存器/栈参/恢复/真实返回值、0x40D28清265512B+rep movsd1577dword、
  20字节包保留字节、菜单常量、调用链、暂停门/STRM魔数、字节步长232等。
- inventory **4448 verified / 1170 untouched / 751 out_of_scope**；纯partial **1168**；
  `cargo test --workspace` **4023 passed**；本轮新测试38（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 26文件55 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-355：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：Racer剩余1768B unknown continue writer/reader。
2. 阶段2：新名池耗尽；继续双路清partial backlog（本轮50条）与缺口证据归档。
3. 阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 4448 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 4023 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_road_order_fields.py tools/memory_recon/test_racer_previous_lateral_offset_fields.py tools/memory_recon/test_racer_local_velocity_fields.py tools/memory_recon/test_racer_wheel_query_records_fields.py tools/memory_recon/test_racer_speed_extrapolation_fields.py tools/memory_recon/test_racer_lane_speed_base_fields.py tools/memory_recon/test_racer_speed_target_fields.py tools/memory_recon/test_racer_ai_power_factor_fields.py tools/memory_recon/test_racer_heading_fields.py tools/memory_recon/test_racer_road_lane_fields.py tools/memory_recon/test_racer_driving_direction_fields.py tools/memory_recon/test_racer_support_radius_fields.py tools/memory_recon/test_racer_road_surface_fields.py tools/memory_recon/test_racer_tire_curve_fields.py tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round356/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round356/`）：`stage1_progress_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round356.log`、
`dense_audit_final_tracked.log`。
