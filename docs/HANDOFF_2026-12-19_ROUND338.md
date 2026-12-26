# Round 338 交接：Racer QueryRoad 80B缓存12字段；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：Racer+0xF8 QueryRoad 80B结果缓存12字段（72B/racer）verified

- sub_439FE0 QueryRoad写 a2=racer+0xF8 的80B；落下 verified字段：
  0xFC road_query_block_index i32=133；0x100 road_query_point f32x3；
  0x10C/110/114/118 road_hit_vertex_0..3_ptr ptr32=0x05DA7A85/ACD/B2D/B39；
  0x11C road_hit_normal f32x3；0x128 road_hit_forward f32x3；
  0x134 road_block_ptr=0x61173C；0x138 road_polygon_indices_ptr=0x5DA9118；
  0x13C road_polygon_ptr=0x5DA8885；0x144 road_query_fallback_code i32=0。
- 顶点指针被cache fast path deref做point-in-quad；readers sub_45D8C0:38读
  0x134+1448、sub_4F4310:24/sub_449160:11读0x13C+8 surface、4F3BF0/4F3E40读
  0x138/13C/144；8/8 racer road_block_ptr==0x5E05B4+4*378*block_index；
  normal/forward在移动态≠vehicle up/forward；flags u16@0x140/142未落。
- fields76→88，covered416→488/2772B(17.60%)，unknown2356→2284B/racer(82.40%)，
  total18272；gaps23；aligned588→570(346全0/17恒定非0/10 per-racer/197变)+4B
  unaligned；new test_racer_road_query_fields.py；memory33；8文件18 tests OK；
  extract269 artifacts/7,377,435B；dump_state --check OK。

## 2. 阶段2：新批次 +31 verified / +48 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch238.rs` | 14 | 23 | 28 |
| `retail_align_batch239.rs` | 17 | 25 | 20 |

- batch239 EA0x505970..0x580620（42分散函数）；batch238其它窗口；已并79行到
  `docs/FUNCTION_ALIGNMENT.md`，inventory **3825 verified / 1793 untouched /
  751 out_of_scope**（总6369），missing=[]；纯partial **1058**；
  本轮新模块48个数值测试（+memory1）。
- `cargo test --workspace` **3095 passed / 0 failed**；engine/assets/memory/gfx
  clippy --no-deps无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；
  regression PASS；26 unittest OK；racer 8 files 18 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-337：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 重跑Round338 final class（同R335）。
2. 阶段1：Racer剩余2284B unknown continue writer/reader（wheel contacts/contact records待闭合）。
3. 阶段2继续；阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 3825 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 3095 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round338/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round338/`）：`stage1_progress_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round338.log`、
`dense_audit_final_tracked.log`。
