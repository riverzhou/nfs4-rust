# Round 352 交接：Racer speed_extrapolation_factor；25条旧partial升verified；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：Racer speed_extrapolation_factor @0x6B0 f32 inferred（4B/racer）

- sub_4123A0 line124 default AI分支写 `*(float*)(a1+1712)=(*(float*)(*(DWORD*)(a1+1140)+384)
  +dbl_591898)*dbl_5918A0`；reader sub_411230 lines26-33取v7=*(float*)(a1+1712)，
  target v6>67.0545且v7>1.0时 `target=(v6−67.0545)*v7+67.0545` 外推；
  即AI speed_target超67.0545 cap的外推因子。
- pairfinal `[0,1.0642068,1.0028172,1.1901782,.6180004,.7197750,1.1901782,1.0028172]`
  （racer0=0 player）。
- fields121→122，covered648→652/2772B(23.52%)，unknown2124→2120B/racer(76.48%)，
  total16960；gaps26→27；aligned530→529(345全0/11恒定非0/2 per-racer/171变)+4B
  unaligned；new test_racer_speed_extrapolation_fields.py；memory47；22文件47 tests OK；
  extract269 artifacts/7,391,273B；dump_state --check OK。

## 2. 阶段2：新名batch259 + 25条旧partial升级upgrade8

- 新增 **40 verified**：`retail_align_batch259` 15 verified/8 partial（22 tests）；
  `retail_align_upgrade8` 将25条旧partial替换为完整5列verified行（25 tests）。
- batch259 verified：sub_409600/43CBA0/49B540/4B8160/4CD930/4E1F10/526220/526650/
  528D40/532920/53E770/53F490/541D50/5544A0/5697B0。
- upgrade8：sub_47A840/4F2E40/518BD0/5226D0/522F70/5251C0/52FB30/53C910/548230/
  549EE8/54DAC0/557510/55B700/55CE20/55DE60/5662AC/568500/568BA0/56DA50/
  56F970/574090/574C70/575DD0/576180/556230。
- inventory **4277 verified / 1341 untouched / 751 out_of_scope**；纯partial **1320**；
  `cargo test --workspace` **3873 passed**；本轮新模块47个数值测试（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 22文件47 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-351：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：Racer剩余2120B unknown continue writer/reader。
2. 阶段2：新名池~115；继续新名batch + 旧partial backlog升级（upgrade8模式）。
3. 阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 4277 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 3873 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_speed_extrapolation_fields.py tools/memory_recon/test_racer_lane_speed_base_fields.py tools/memory_recon/test_racer_speed_target_fields.py tools/memory_recon/test_racer_ai_power_factor_fields.py tools/memory_recon/test_racer_heading_fields.py tools/memory_recon/test_racer_road_lane_fields.py tools/memory_recon/test_racer_driving_direction_fields.py tools/memory_recon/test_racer_support_radius_fields.py tools/memory_recon/test_racer_road_surface_fields.py tools/memory_recon/test_racer_tire_curve_fields.py tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round352/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round352/`）：`stage1_progress_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round352.log`、
`dense_audit_final_tracked.log`。
