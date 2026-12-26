# Round 333 交接：Racer道路坐标系5字段；rival/tex1调查负结果；present保持MAE0.00603

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：Racer道路坐标缓存5字段verified

- 新增 `0xA4 road_frame_right`、`0xB0 road_frame_normal`、`0xBC road_frame_forward`、
  `0xC8 road_frame_origin`（f32x3），`0xD4 road_heading_q10`（i32）。
- writer：sub_4F4590:25-34由VRoad +36/40/44 right、+12/16/20 normal、+24/28/32
  forward写入+0xA4..0xC4；sub_4395F0/4F3D60重建origin、sub_4F4130:16-28刷新；
  sub_4F3C90 atan2(dx,dz)/(2π)*1024→heading（1/1024 turn），pairfinal8 racers
  [358,359,359,359,361,362,364,363] 8/8匹配。readers sub_4F39C0/4F3DD0/5099C0/40E0A0。
- Racer fields51→56，covered247→299/2772B(10.79%)，unknown2525→2473B/racer(89.21%)，
  8 unknown20200→19784B；aligned631→618(347全0/18恒定非0/10 per-racer/243变)
  +1 unaligned gap21；new tracked `test_racer_road_frame_fields.py`；3 testsets 7 OK；
  memory28 passed；extract269 artifacts/7,360,840B；golden dump_state --check OK。
- 修改：docs/memory_symbols.yaml、DUMP_COVERAGE、pairfinal/gstate JSON、bridge.rs、新测试。

## 2. Round333负结果/调查

- p4-color全量 Kabsch per-part/rival journal main draws：只有`:OH`需要rotation（已修
  residual2.6e-5）；OC/OD/ODL/OLM/ORM≤2e-4；HB on209/210/212/213≤3e-4；
  wheels大RMS是重复UV/color候选artifact（direct engine trace+dense target pair_bad0）。
  slot216 MAE1.20是edge rounding；无新transform/缺失triangle。
- p4-sky tex1：state29 key10=2 alpha blend/preset0，DRIVER_AUDIT证SRC_ALPHA/
  ONE_MINUS_SRC_ALPHA一致、key106=0、key13 clamp；169226pxdiff11854、11754仅差1，
  diff通道[+.118,+.908,+.029]G+1；高幅68中67/68 top为tex1自身、UV在内部无clamp；
  无数值公式不改。tex11/sky cloud max2/OVR1与SHDD tail仅1级；tex125/tex7低贡献。

## 3. 阶段2：新批次 +81 verified / +8 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch228.rs` | 41 | 6 | 18 |
| `retail_align_batch229.rs` | 40 | 2 | 37 |

- batch228 EA0x5224E0..0x58E38B；batch229 EA0x52C7B0..0x589F15；已并89行到
  `docs/FUNCTION_ALIGNMENT.md`，inventory **3623 verified / 1995 untouched /
  751 out_of_scope**（总6369），missing_ledger_names=[]；纯partial **869**；
  本轮新模块55个数值测试（+memory1）。
- `cargo test --workspace` **2792 passed / 0 failed**；engine/assets/memory/gfx
  clippy --no-deps无hard error。

## 4. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；
  regression PASS；26 unittest OK；racer road/motion/callback 7 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R332：engine PNG SHA `2f34874f72a1ebfdc1ff0416e5218a132892cb704598c6b2ba1198a47a4b1165`；
  **RGB MAE0.006026194/255；max_abs65；diff57,540(0.693721%)；
  PSNR61.344909dB；alpha-only0**。

## 5. 下一步

1. 重跑Round333 final class（同R332）。
2. rival残余（:OH修后top仅低MAE；slot216边缘）、tex107/tex1、IGAT/HUD快照泛化。
3. 阶段1：Racer剩余2473B unknown继续writer/reader；阶段2继续；阶段4整体partial，阶段5关闭。

## 6. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 3623 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 2792 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round333/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round333/`）：`present_class_report.md`、
`color_rival_geometry_report.md`、`scene_residual_report.md`、
`stage1_progress_report.md`、`present_final/present_compare.json`、
`stage4_gate_final_round333.log`、`dense_audit_final_tracked.log`。
