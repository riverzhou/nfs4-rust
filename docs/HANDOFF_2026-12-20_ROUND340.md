# Round 340 交接：Racer road_height/clearance/planar_speed；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：Racer road_height @0xD8 / road_clearance @0xDC / planar_speed @0x19C verified

- 3个f32=12B/racer：
  - 0xD8 road_height：sub_4F64E0调sub_4F3DD0→写racer+0xD8(float[54])；
    sub_461DC0同写。readers sub_4F5FD0:27 ceiling contact（v9[54]+ceilingHeight
    < position.y）、sub_45D8C0:55路边接触、sub_4F4590:59-61用+DC并清0。
  - 0xDC road_clearance：sub_4F64E0调sub_4F3FC0→写+0xDC(float[55])。
  - 0x19C planar_speed：sub_4F64E0在sub_4F60A0后算sqrt(velocity.x²+velocity.z²)
    写float[103]；sub_461DC0同；readers4F60A0:43>10.0、44B3E0、4493F0、44C430。
- 数值：racer0 road_height7.6643138、racer7−.0313410（gstate racer0 7.6767731）；
  clearance racer7 .000320315其余0；planar_speed racer0 .1568068、racer1 5.6736236
  （快照略小≤.34，测试≤15%相对容差）。
- fields94→97，covered540→552/2772B(19.91%)，unknown2232→2220B/racer(80.09%)，
  total17760；gaps22；aligned557→554(346全0/17恒定非0/10 per-racer/181变)+4B
  unaligned；new test_racer_road_height_fields.py；memory35；10文件22 tests OK；
  extract269 artifacts/7,383,407B；dump_state --check OK。

## 2. 阶段2：新批次 +49 verified / +28 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch242.rs` | 36 | 7 | 43 |
| `retail_align_batch243.rs` | 13 | 21 | 22 |

- batch243 EA0x5609DE..0x56F9F0（独占0x560000..0x56ffff）；已并77行到
  `docs/FUNCTION_ALIGNMENT.md`，inventory **3915 verified / 1703 untouched /
  751 out_of_scope**（总6369），missing=[]；纯partial **1117**；
  本轮新模块65个数值测试（+memory1）。
- 集成注意：r83 snippet最初4行证据含未转义`|`被跳过，后修复；00:09补merge
  `sub_548A20/51CCE0/55F130/5699B0`四条verified并重算inventory。
- `cargo test --workspace` **3202 passed / 0 failed**；engine/assets/memory/gfx
  clippy --no-deps无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；
  regression PASS；26 unittest OK；racer 10 files 22 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-339：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：Racer剩余2220B unknown continue writer/reader（0xE0..E4/0xF0..F8/0x1A0..1E8等）。
2. 阶段2继续；阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 3915 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 3202 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round340/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round340/`）：`stage1_progress_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round340.log`、
`dense_audit_final_tracked.log`。
