# Round 343 交接：Racer tire_curve_param×4；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：Racer tire_curve_param_0..3 @0x538..0x544（4×f32 inferred）

- 16B/racer，全部 inferred：0x538/53C/540/544 tire_curve_param_0..3。
- sub_4FCAD0（CalibratePowertrain）lines47-68三次sub_500750返回写racer+1336/
  +1340/+1344，sub_500860返回写+1348；readers sub_5008C0（ResolveLockedTire）读
  `*(DWORD*)(v34+4*(v34+0xE0 mode)+1336)`，sub_500AD0（LimitTireForce）读
  `*(float*)(a1+4*(a1+0xE0)+0x538)` 并从轮胎slip减v24*value（按racer+0xE0
  drive-mode选槽）。
- pairfinal全8 racers同一组 `[.05,.3125,.41666663,8.0]`（原constnz words）。
- fields106→110，covered588→604/2772B(21.79%)，unknown2184→2168B/racer(78.21%)，
  total17344；gaps24→23（0x538..548填完）；aligned545→541（346全0/13恒定非0/
  2 per-racer/180变）+4B unaligned；new test_racer_tire_curve_fields.py；memory38；
  13文件29 tests OK；extract269 artifacts/7,387,560B；dump_state --check OK。

## 2. 阶段2：新批次 +44 verified / +42 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch248.rs` | 36 | 5 | 17 |
| `retail_align_batch249.rs` | 8 | 37 | 19 |

- 已并86行到`docs/FUNCTION_ALIGNMENT.md`，inventory **4019 verified / 1599
  untouched / 751 out_of_scope**（总6369），missing=[]；纯partial **1247**；
  本轮新模块36个数值测试（+memory1）。
- 集成注意：r90初版与r89重名16项，清理并换入16个新名后重做（最终45行8 verified/
  37 partial）；所有候选均以ledger第一列+crates fn+snippets首列排除。
- `cargo test --workspace` **3348 passed / 0 failed**；engine/assets/memory/gfx
  clippy --no-deps无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；
  regression PASS；26 unittest OK；racer 13 files 29 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-342：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：Racer剩余2168B unknown continue writer/reader。
2. 阶段2继续；阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 4019 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 3348 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_tire_curve_fields.py tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round343/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round343/`）：`stage1_progress_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round343.log`、
`dense_audit_final_tracked.log`。
