# Round 337 交接：Racer local_road_normal/orientation timer；HUD builder静态定位失败；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：Racer local_road_normal + orientation timer/accumulator verified

- 新增 `0x7C local_road_normal` f32x3、`0x88 orientation_renorm_timer` u8、
  `0x8C orientation_accumulator` f32（17B/racer）。
- 证据：sub_4F3640（sub_4F6EF0 orientation update末尾调用；IDA 0x4F3653..0x4F3698
  EAX=racer+0x34/+0x40/+0x4C、EDX=racer+0xB0 road_frame_normal）用sub_5470C0点积
  写+0x7C/+80/+84=road normal在right/up/forward局部分量；sub_4F4590 init(0,1,0)；
  readers sub_4F36B0:41-43、4F60A0:43(>0.75)、50BA00:16(<0.9)，8/8点积校验。
- 0x88：sub_4F48D0 init0；sub_4F6EF0在acc>.03125或--*(BYTE*)(racer+136)==0时调
  sub_5076B0、置byte136=64(4F7020)/32(4F7000)并清0x8C（pre-decrement0→255；
  pairfinal racer0=0,racer1=213,racer7=215）；0x89..8B仍UNKNOWN。
  0x8C：sub_4F6DD0:23 *a5+=|a2|+|a3|+|a4|；sub_4F6EF0传v7+35=racer+0x8C，>.03125清0。
- fields73→76，covered399→416/2772B(15.01%)，unknown2373→2356B/racer(84.99%)，
  total18848；gaps23；aligned593→588(347/17/10/214)+4B unaligned(0x44F+0x89..8C)；
  new tracked test_racer_local_road_normal_fields.py；memory32；7文件16 tests OK；
  extract269 artifacts/7,371,454B；dump_state --check OK。

## 2. Round337 HUD builder 静态定位失败

- hud98.qfs(0x5996b3)唯一xref sub_4CE9B0 loader；hud%d.pos(0x59972e)唯一xref
  sub_4D0310 loader→flt_7CB0BC；sub_4CEF10→sub_519890 layout非quad draw。
- HUD range4CE/4D百余函数筛~20候选主要timing/race逻辑；无引用heap0x1003fc00的符号/
  表（heap MEM_PRIVATE无静态xref）；需live hardware write watchpoint/hook THRASH
  Draw取writer EIP/backtrace后IDA；无源码改动，snapshot仍唯一partial。

## 3. 阶段2：新批次 +29 verified / +54 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch236.rs` | 6 | 34 | 16 |
| `retail_align_batch237.rs` | 23 | 20 | 40 |

- batch236 EA0x513E80..0x57CCA0（含StartAddress/__InitAccessH__0）；batch237
  EA0x51C5F0..0x576E60；已并83行到`docs/FUNCTION_ALIGNMENT.md`，inventory
  **3794 verified / 1824 untouched / 751 out_of_scope**（总6369），missing=[]；
  纯partial **1010**；本轮新模块56个数值测试（+memory1）。
- `cargo test --workspace` **3046 passed / 0 failed**；engine/assets/memory/gfx
  clippy --no-deps无hard error。

## 4. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；
  regression PASS；26 unittest OK；racer 7 files 16 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 5. 下一步

1. 重跑Round337 final class（同R335）。
2. rival HB alpha63/low residual、tex107/tex1、IGAT、HUD live watchpoint路线。
3. 阶段1：Racer剩余2356B unknown continue writer/reader；阶段2继续；阶段4整体partial，阶段5关闭。

## 6. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 3794 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 3046 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round337/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round337/`）：`hud_generalization_report.md`、
`stage1_progress_report.md`、`present_final/present_compare.json`、
`stage4_gate_final_round337.log`、`dense_audit_final_tracked.log`。
