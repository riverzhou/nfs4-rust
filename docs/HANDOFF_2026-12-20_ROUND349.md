# Round 349 交接：Racer ai_power_factor；21条旧partial升verified；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：Racer ai_power_factor @0x81C f32 inferred（4B/racer）

- sub_411230（AI speed/power helper）lines41-63：v8=sub_4107B0(a1) skill factor，
  v12=sub_41D820()（双人×1.05），v10=sub_41D1F0() selector factor；
  写 `*(float*)(a1+2076)=v8²*v12*v10`，clamp1.0/1.1（flt_591818=1.1），乘sub_4108E0
  因子后 `*(a1+2052)=*(a1+2076)**(a1+2052)` 乘回0x804目标速度；sub_419530:24
  reset +2076=1.0。只有sub_411230自身读取，无独立第二消费者→inferred。
- pairfinal `[1.0,.92399997,.80080003,.92399997,.83599997,.92399997,.81091994,.80080003]`。
- fields118→119，covered636→640/2772B(23.09%)，unknown2136→2132B/racer(76.91%)，
  total17056；gaps26→25（0x81C..820填完）；aligned533→532(345全0/11恒定非0/
  2 per-racer/174变)+4B unaligned；new test_racer_ai_power_factor_fields.py；
  memory44；19文件41 tests OK；extract269 artifacts/7,390,232B；dump_state --check OK。

## 2. 阶段2：新名batch256 + 21条旧partial升级upgrade5

- 新增 **35 verified**：`retail_align_batch256` 14 verified/21 partial（34 tests）；
  `retail_align_upgrade5` 将21条旧partial替换为完整5列verified行（21 tests）。
- 升级：sub_537530/536D50/452DA0/5133E0/4518E0/451930/443CD0/4323F0/432560/
  4414E0/47F730/487E40/525800/519890/4CA730/445C30/44D7E0/4F4590/44E380/
  4481B0/43E5D0。
- 补证与纠旧：already=true返tick、扫描11→6、抽签u64%10、转置基点积、权重
  0.85/-1/.5、寄存器恢复、闭包参数/调用序/返回值等。
- inventory **4186 verified / 1432 untouched / 751 out_of_scope**；纯partial **1324**；
  `cargo test --workspace` **3715 passed**；本轮新模块55个数值测试（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 19文件41 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-348：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：Racer剩余2132B unknown continue writer/reader。
2. 阶段2：新名池~220；继续新名batch + 旧partial backlog升级（upgrade5模式）。
3. 阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 4186 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 3715 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_ai_power_factor_fields.py tools/memory_recon/test_racer_heading_fields.py tools/memory_recon/test_racer_road_lane_fields.py tools/memory_recon/test_racer_driving_direction_fields.py tools/memory_recon/test_racer_support_radius_fields.py tools/memory_recon/test_racer_road_surface_fields.py tools/memory_recon/test_racer_tire_curve_fields.py tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round349/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round349/`）：`stage1_progress_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round349.log`、
`dense_audit_final_tracked.log`。
