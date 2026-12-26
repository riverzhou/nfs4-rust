# Round 341 交接：Racer wheel_force/grip scales inferred；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：Racer wheel_force_scale×4 + wheel_grip_scale×4 inferred

- 8个f32=32B/racer，全部inferred：0x518/51C/520/524 wheel_force_scale_0..3；
  0x528/52C/530/534 wheel_grip_scale_0..3。
- writer sub_4FF6B0（sub_501860/StepVehicleHandling调）写racer+1304..1316 force-scale
  （v8=(1-racer[1400]*flt)*spec[516]；低速v8+1四值同、高速用+0x43C/flt_59BC28/2C
  前后轴不同）；写+1320..1332 grip-scale（v13=clamp(road_frame_normal.y 0xB4,.75,1)，
  逐轮surface id→dword_5C0820[surface]*v13等）。readers sub_501860:231-243 force
  乘数复制local wheel array、219 grip乘数。
- pairfinal racer0 force=4×1.0022499561309814、grip=4×1.2399673461914062；
  racers1..7该8值快照全0（5 dump同，player路径；零非未定义）。
- fields97→105，covered552→584/2772B(21.07%)，unknown2220→2188B/racer(78.93%)，
  total17504；gaps22→23；aligned554→546(346全0/17恒定非0/2 per-racer/181变)+4B
  unaligned；new test_racer_wheel_scales_fields.py；memory36；11文件24 tests OK；
  extract269 artifacts/7,385,799B；dump_state --check OK。

## 2. 阶段2：新批次 +18 verified / +50 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch244.rs` | 17 | 20 | 33 |
| `retail_align_batch245.rs` | 1 | 30 | 27 |

- batch245 初版与 batch244 重名21个（另发现2个），r86清理后剩31函数（1 verified/
  30 partial）；batch244 37函数（17/20）。已并68行到`docs/FUNCTION_ALIGNMENT.md`，
  inventory **3933 verified / 1685 untouched / 751 out_of_scope**（总6369），
  missing=[]；纯partial **1167**；本轮新模块60个数值测试（+memory1）。
- `cargo test --workspace` **3263 passed / 0 failed**；engine/assets/memory/gfx
  clippy --no-deps无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；
  regression PASS；26 unittest OK；racer 11 files 24 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-340：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：Racer剩余2188B unknown continue writer/reader。
2. 阶段2继续；阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 3933 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 3263 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round341/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round341/`）：`stage1_progress_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round341.log`、
`dense_audit_final_tracked.log`。
