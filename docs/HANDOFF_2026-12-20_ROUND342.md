# Round 342 交接：Racer lateral_offset @0x818；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：Racer lateral_offset @0x818 f32 verified（4B/racer）

- sub_44E150（per-racer road-progress task）lines15-16 调 sub_4F67D0(v5)，写
  racer+2072(0x818)。IDA disasm 0x4F67FB..0x4F683A：复制 VRoad[road_node].refpoint，
  racer.pos(+0x08)−ref 存var_24，EAX=racer+0xA4 road_frame_right、EDX=&var_24
  call sub_5470C0 点积 = `dot(position−refpoint, road_frame_right)` 有符号侧向偏移。
- sub_44E150还写 +1476=sub_41CCE0(road_node,v2)、+520=(int)(v2*dbl_5933AD)、
  +0x554方向flag未落。pairfinal racers=[-2.4987347,2.4314799,-2.4740138,2.4446797,
  -2.4620144,2.4666283,-2.4766645,2.6515481] 发车格左右交替；当前帧dot与快照差
  ≤.009（一tick滞后，测试.02容差；racer0精确）。
- fields105→106，covered584→588/2772B(21.21%)，unknown2188→2184B/racer(78.79%)，
  total17472；gaps23→24；aligned546→545(346全0/17恒定非0/2 per-racer/180变)+4B
  unaligned；new test_racer_lateral_offset_fields.py；memory37；12文件27 tests OK；
  extract269 artifacts/7,386,168B；dump_state --check OK。

## 2. 阶段2：新批次 +42 verified / +38 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch246.rs` | 16 | 24 | 33 |
| `retail_align_batch247.rs` | 26 | 14 | 14 |

- 已并80行到`docs/FUNCTION_ALIGNMENT.md`，inventory **3975 verified / 1643
  untouched / 751 out_of_scope**（总6369），missing=[]；纯partial **1205**；
  本轮新模块47个数值测试（+memory1）。
- 集成注意：r87 snippet含`pixel`标识符已改`sub_53e370_texel_origin`；r88初版36项
  撞旧ledger partial rows（inventory status仍untouched≠可重复认领），重建为40个
  真正新名（26 verified/14 partial，EA 0x43A620..0x58BA9E）。
- `cargo test --workspace` **3311 passed / 0 failed**；engine/assets/memory/gfx
  clippy --no-deps无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；
  regression PASS；26 unittest OK；racer 12 files 27 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-341：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：Racer剩余2184B unknown continue writer/reader。
2. 阶段2继续；阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 3975 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 3311 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round342/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round342/`）：`stage1_progress_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round342.log`、
`dense_audit_final_tracked.log`。
