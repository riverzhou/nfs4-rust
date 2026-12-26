# Round 354 交接：Racer local velocity 6字段verified；双路升级50条partial；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：Racer local_velocity/angular_velocity 6×f32 verified（24B/racer）

- 0x434/438/43C local_velocity_right/up/forward；0x440/444/448
  local_angular_velocity_right/up/forward，全部verified。
- sub_40E340 lines45-59把racer+1076/1080/1084作handling-frame局部速度3分量，按
  local0*right+local1*up+local2*forward（basis+0x34/+0x40/+0x4C）还原world velocity
  +0x14/+0x18/+0x1C；writers sub_501860:102-104初始化+1064..72、sub_44DC60:26-37
  碰撞/局部向量调整、sub_40E340阻尼。lines58-64把+1088/1092/1096按同basis旋转写
  world angular_velocity+0x58；writers sub_44DC60:26-38以碰撞向量a2与basis点积写
  +1088..1096并调整。
- 数值：racer1 localvel(.41875005,.000662297,5.7306185)、localang(2.533e-7,
  −.05956196,.006936024)；racer0 static(0,−6.01e-6,.15738228)。0x428..0x434 12B仍UNKNOWN。
- fields182→188，covered972→996/2772B(**35.93%**)，unknown1800→1776B/racer(64.07%)，
  total14208；gaps27；aligned449→443(341全0/11恒定非0/2 per-racer/89变)+4B
  unaligned；new test_racer_local_velocity_fields.py；memory49；24文件51 tests OK；
  extract269 artifacts/**7,424,410B**；dump_state --check OK。

## 2. 阶段2：双路upgrade10/11清partial backlog +50 verified

- `upgrade10`（低EA<0x4D0000）25条旧partial→verified，25 tests：sub_4010A0/4038A0/
  40A2C0/40CD10/4160C0/41FDD0/432780/448520/44F0E0/4512C0/451320/453580/45FC90/
  45FCC0/464450/46C7F0/46CF60/46FB70/46FBF0/46FC70/46FD90/472530/4731D0/4739E0/475E70。
- `upgrade11`（高EA>=0x4D0000）25条旧partial→verified，20 tests：sub_548660/5493C0/
  549F70/551FF0/552BD0/555410/555490/555510/534470/53B040/55F360/55F580/5720D0/
  552C30/53E0B0/557550/579530/503F30/5192D0/557C30/572230/56E610/56E630/
  551990/551E00。
- 补证：寄存器/栈参/恢复、真实返回值/尾调、x87 ST0→f32、表槽/堆池/strncpy/
  增益clamp等；无新partial（新名池耗尽）。
- inventory **4348 verified / 1270 untouched / 751 out_of_scope**；纯partial **1268**；
  `cargo test --workspace` **3958 passed**；本轮新测试46（+memory1）；
  engine/assets/memory/gfx clippy无hard error。upgrade10的sub_46C7F0证据已用最新
  snippet再次同步（入口push edx/pop edx恢复）。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 24文件51 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-353：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：Racer剩余1776B unknown continue writer/reader（0x428..434 12B、0x1A0..1D4、1DC..1FC、5D0..6B0、6B4..7F8等）。
2. 阶段2：真正新名池已耗尽；继续双路清partial backlog（本轮50条/轮）与缺口证据归档。
3. 阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 4348 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 3958 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_local_velocity_fields.py tools/memory_recon/test_racer_wheel_query_records_fields.py tools/memory_recon/test_racer_speed_extrapolation_fields.py tools/memory_recon/test_racer_lane_speed_base_fields.py tools/memory_recon/test_racer_speed_target_fields.py tools/memory_recon/test_racer_ai_power_factor_fields.py tools/memory_recon/test_racer_heading_fields.py tools/memory_recon/test_racer_road_lane_fields.py tools/memory_recon/test_racer_driving_direction_fields.py tools/memory_recon/test_racer_support_radius_fields.py tools/memory_recon/test_racer_road_surface_fields.py tools/memory_recon/test_racer_tire_curve_fields.py tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round354/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round354/`）：`stage1_progress_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round354.log`、
`dense_audit_final_tracked.log`。
