# Round 339 交接：Racer wheel_contact_position/flags；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：Racer wheel_contact_position_0..3 inferred + channel flags verified

- 4个 wheel_contact_position_0..3 f32x3 @0x16C/0x178/0x184/0x190 标 **inferred**：
  writer sub_4F4D90（repo survey WheelContactPoints）由sub_4F63D0←4F64E0调；
  用handling frame0x148/154/160+body extents0x90/94/98+front/rear centre±lateral
  写v69[91/94/97/100]；pairfinal racer0=(-78.47294,7.38244,64.50885)/
  (-79.64552,7.38244,62.88864)/(-82.06518,7.94624,67.10863)/(-83.23775,7.94624,65.48842)；
  附近/碰撞路径仍无直接reader故诚实inferred。
- 另2字段 **verified**：road_node_changed_flag u16@0x140、road_polygon_changed_flag
  u16@0x142：sub_439FE0 hit path node改变置a2+72=1、polygon index ptr a2+64改变置
  a2+74=1，cache fast path清0；readers sub_44E150:27/4F4310:21；pairfinal8 flags=0。
  为落u16，memory symbols.rs FieldType加U16(size2)+extract.rs little-endian u16解码。
- fields88→94，covered488→540/2772B(19.48%)，unknown2284→2232B/racer(80.52%)，
  total17856；gaps23→22（0x140..144填完，0x16C..1E8缩0x19C..1E8）；aligned570→557
  (346全0/17恒定非0/10 per-racer/184变)+4B unaligned；memory34；9文件20 tests OK；
  extract269 artifacts/7,382,451B；dump_state --check OK。

## 2. 阶段2：新批次 +41 verified / +31 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch240.rs` | 5 | 29 | 15 |
| `retail_align_batch241.rs` | 36 | 2 | 25 |

- batch240 EA0x579560..0x589810（含MMX/FIR/状态机）；batch241其它窗口；已并72行到
  `docs/FUNCTION_ALIGNMENT.md`，inventory **3866 verified / 1752 untouched /
  751 out_of_scope**（总6369），missing=[]；纯partial **1089**；
  本轮新模块40个数值测试（+memory1）。
- `cargo test --workspace` **3136 passed / 0 failed**；engine/assets/memory/gfx
  clippy --no-deps无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；
  regression PASS；26 unittest OK；racer 9 files 20 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-338：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：Racer剩余2232B unknown continue writer/reader（wheel contacts验证reader、contact records writer）。
2. 阶段2继续；阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 3866 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 3136 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round339/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round339/`）：`stage1_progress_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round339.log`、
`dense_audit_final_tracked.log`。
