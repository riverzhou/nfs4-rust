# Round 350 交接：Racer speed_target；20条旧partial升verified；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：Racer speed_target @0x804 f32 inferred（4B/racer）

- sub_411230 lines14-35从sub_41C500()（84.0基础/表值，双人×1.05）算*(a1+2052)，
  >67.0545用racer+0x6B0因子外推，再由*(spec+384)*v12作cap并×1.05；line63乘
  ai_power_factor(0x81C)写回+2052。通用writer sub_401670:
  `*(a1+2052)=sub_41D600()*a2+a3`（sub_403430调sub_401670(a1,1.19,0)后把+2052
  复制到已证speed_signed 0x820并abs写0x824）。
- 多AI/road routine写同槽；best reading AI/road target speed（before speed_signed copy）。
  pairfinal `[0,73.42761,62.69216,75.66534,59.26311,67.30922,66.40533,62.69216]`，
  racer0=0 player。
- fields119→120，covered640→644/2772B(23.23%)，unknown2132→2128B/racer(76.77%)，
  total17024；gaps25→26；aligned532→531(345全0/11恒定非0/2 per-racer/173变)+4B
  unaligned；new test_racer_speed_target_fields.py；memory45；20文件43 tests OK；
  extract269 artifacts/7,390,563B；dump_state --check OK。

## 2. 阶段2：新名batch257 + 20条旧partial升级upgrade6

- 新增 **24 verified**：`retail_align_batch257` 4 verified/31 partial（34 tests）；
  `retail_align_upgrade6` 将20条旧partial替换为完整5列verified行（20 tests）。
- 升级：sub_5211A0/5115F0/556810/510C50/5240A0/56DAB0/56F8C0/573D50/560D48/
  497AC0/460FC0/5261D0/472720/4E04D0/551E40/52F4F0/5104D0/460F40/5099C0/517220。
- 补证：EDX恒0、表值算术右移22、ESI输出指针、完整寄存器包、层块布局、
  enabled分支EAX/ECX、noreturn有界harness等。
- inventory **4210 verified / 1408 untouched / 751 out_of_scope**；纯partial **1335**；
  `cargo test --workspace` **3770 passed**；本轮新模块54个数值测试（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 20文件43 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-349：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：Racer剩余2128B unknown continue writer/reader。
2. 阶段2：新名池~185；继续新名batch + 旧partial backlog升级（upgrade6模式）。
3. 阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 4210 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 3770 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_speed_target_fields.py tools/memory_recon/test_racer_ai_power_factor_fields.py tools/memory_recon/test_racer_heading_fields.py tools/memory_recon/test_racer_road_lane_fields.py tools/memory_recon/test_racer_driving_direction_fields.py tools/memory_recon/test_racer_support_radius_fields.py tools/memory_recon/test_racer_road_surface_fields.py tools/memory_recon/test_racer_tire_curve_fields.py tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round350/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round350/`）：`stage1_progress_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round350.log`、
`dense_audit_final_tracked.log`。
