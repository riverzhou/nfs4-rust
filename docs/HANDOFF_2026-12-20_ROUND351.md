# Round 351 交接：Racer lane_speed_base；25条旧partial升verified；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：Racer lane_speed_base @0x808 f32 inferred（4B/racer）

- sub_403430 lines60-110：按方向取VRoad row+60 right_lane_width/row+72 right_lane_count
  →result=var_C*count−var_C*dbl_5910E7，或row+56 left_lane_width/row+68 left_lane_count
  →result=−var_C*count+var_C*dbl_5910E7（fild/fmul/fsubp/faddp），fstp[a1+808h]；
  随后+0x5E0=1.0并加到0x808；调sub_401670(a1,1.19,0.0)生成speed_target(0x804)，
  再复制到speed_signed(0x820)/abs到speed_mps(0x824)。best reading lane count/width
  derived speed base。pairfinal racer0=0, racer1..6=−2.0, racer7=−2.25。
- fields120→121，covered644→648/2772B(23.38%)，unknown2128→2124B/racer(76.62%)，
  total16992；gaps26；aligned531→530(345全0/11恒定非0/2 per-racer/172变)+4B
  unaligned；new test_racer_lane_speed_base_fields.py；memory46；21文件45 tests OK；
  extract269 artifacts/7,390,827B；dump_state --check OK。

## 2. 阶段2：新名batch258 + 25条旧partial升级upgrade7

- 新增 **27 verified**：`retail_align_batch258` 2 verified/27 partial（29 tests）；
  `retail_align_upgrade7` 将25条旧partial替换为完整5列verified行（25 tests）。
- 升级：sub_417A10/452380/4514A0/534620/5346E0/52FE80/546540/54F100/5465A0/
  46EA10/421440/452C20/451380/474640/47C2C0/523FA0/575B80/5265A0/566998/
  558360/44AEA0/420C30/486500/438610/45F990。
- 补证/纠旧：恢复EAX返回、丢失调用参数、32位结果、循环起点、广播包、
  DuplicateHandle七参、CreateThread参数块、窗口链、锁等待/日志等。
- inventory **4237 verified / 1381 untouched / 751 out_of_scope**；纯partial **1337**；
  `cargo test --workspace` **3825 passed**；本轮新模块54个数值测试（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 21文件45 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-350：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：Racer剩余2124B unknown continue writer/reader。
2. 阶段2：新名池~150；继续新名batch + 旧partial backlog升级（upgrade7模式）。
3. 阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 4237 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 3825 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_lane_speed_base_fields.py tools/memory_recon/test_racer_speed_target_fields.py tools/memory_recon/test_racer_ai_power_factor_fields.py tools/memory_recon/test_racer_heading_fields.py tools/memory_recon/test_racer_road_lane_fields.py tools/memory_recon/test_racer_driving_direction_fields.py tools/memory_recon/test_racer_support_radius_fields.py tools/memory_recon/test_racer_road_surface_fields.py tools/memory_recon/test_racer_tire_curve_fields.py tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round351/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round351/`）：`stage1_progress_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round351.log`、
`dense_audit_final_tracked.log`。
