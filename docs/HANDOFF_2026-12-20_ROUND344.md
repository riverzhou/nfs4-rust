# Round 344 交接：Racer road_surface_raw/code；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：Racer road_surface_raw @0x1D4 / road_surface_code @0x1D8 u32 verified

- sub_4F4310 road_zone_update_function（A prio6）lines24-29：若
  `*(DWORD*)(racer+0x138 road_polygon_indices_ptr)!=0` 则
  `v1=*(BYTE*)(*(DWORD*)(racer+0x13C road_polygon_ptr)+8)` 否则1；
  `*(DWORD*)(racer+0x1D4)=v1`，`*(DWORD*)(racer+0x1D8)=v1&0x1F`。
- readers：sub_4FF6B0无wheel context取`a1+472`(+0x1D8)作dword_5C0820 surface grip
  表索引；sub_4F4D90读+1D8作default surface；多surface判断读+1D8。5 dump×8 racer
  40样本两值均1且code=raw&1F；writer按polygon+8可产生其它值。
- fields110→112，covered604→612/2772B(22.08%)，unknown2168→2160B/racer(77.92%)，
  total17280；gaps23→24（0x1A0..1D4 52B、1DC..1E8 12B）；aligned541→539
  (346全0/11恒定非0/2 per-racer/180变)+4B unaligned；new test_racer_road_surface_fields.py；
  memory39；14文件31 tests OK；extract269 artifacts/7,388,064B；dump_state --check OK。

## 2. 阶段2：台账 +11 verified / +49 partial

| 新模块 | ledger verified | ledger partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch250.rs` | 9 | 21 | 40 |
| `retail_align_batch251.rs` | 2 | 28 | 31 |

- 已并60行到`docs/FUNCTION_ALIGNMENT.md`，inventory **4030 verified / 1588
  untouched / 751 out_of_scope**（总6369），missing=[]；纯partial **1296**；
  本轮新模块71个数值测试（+memory1）。
- 集成注意：两模块另各保留12个互相重叠的port函数（未入账，不计inventory）；
  ledger只统计不重叠的30+30行。r91/r92各自的snippet已按ledger col0/其它snippets
  排除后定稿。
- `cargo test --workspace` **3420 passed / 0 failed**；engine/assets/memory/gfx
  clippy --no-deps无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；
  regression PASS；26 unittest OK；racer 14 files 31 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-343：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：Racer剩余2160B unknown continue writer/reader。
2. 阶段2继续；阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 4030 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 3420 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_road_surface_fields.py tools/memory_recon/test_racer_tire_curve_fields.py tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round344/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round344/`）：`stage1_progress_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round344.log`、
`dense_audit_final_tracked.log`。
