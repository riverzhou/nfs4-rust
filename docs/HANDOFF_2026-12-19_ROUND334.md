# Round 334 交接：Racer handling_frame 3字段；rival/FNC1/HUD负结果；present保持MAE0.00603

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：Racer handling_frame 3×f32x3 verified

- 新增 `0x148 handling_frame_right`、`0x154 handling_frame_up`、`0x160 handling_frame_forward`
  （36B/racer）。证据：sub_4F4C00 build 3x3；sub_4F63D0从sub_4F64E0调用，
  a4>.9f时qmemcpy racer+0x34..0x58→+0x148，并以road_frame_normal覆盖+0x154..；
  readers sub_501860矩阵变换、sub_4FF350读+0x148、sub_4F4D90 wheel contacts。
  frame非严格正交（max|dot−I|≈.018），只称basis。
- Racer fields56→59，covered299→335/2772B(12.09%)，unknown2473→2437B/racer(87.91%)，
  8 unknown19496B；gaps22；aligned618→609(347全0/18恒定非0/10 per-racer/234变)
  +1 unaligned；new tracked test_racer_handling_frame_fields.py；memory29 passed；
  4 testsets 9 OK；extract269 artifacts/7,364,043B；dump_state --check OK。

## 2. Round334负结果

- p4-color匹配所有journal rival main draws到engine full RVX geometry：slot209
  590→588 matched；缺draw6599/6600=FCE tri1244/1245 part :MB flags1（非alpha63），
  两者journal top像素0（全depth遮挡z.941-.943），加整MB247tris会overdraw故不改；
  slots210..215全匹配。余rival high tails after:OH：diff>7 599px/>15 82px；top>15
  为slot209 HB alpha63 draws6325(10px)、6500(8)等；worst(2446,1037)journal top6515
  HB flags1134 alpha63 E[17,16,32]/O[65,64,83]，cover only6515+206companion6900，
  blend against non-rival track/bg；无进一步part/rotation/missing geometry修。
- p4-sky FNC1 SKIP_TEX诊断：global.006026→.0060794；slot107 2008px normal E-O
  MAE3.446 vs skip背景B-O3.338；worst E[101,102,131]/O[50,49,66]/B[61,64,76]
  →oracle比背景暗暗叶，不是纯背景；alpha<.35等分箱无单一阈值/UV/variant/blend
  factor→UNKNOWN不改。
- p4-hud HUD1.POS只15个命名粗矩形，展开Map163/Times6/无命中39；HUD98 24 sprites
  无几何表；static208需per-draw布局/顺序/常量反编译或内存vertex source table→仍
  snapshot partial。

## 3. 阶段2：新批次 +68 verified / +15 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch230.rs` | 43 | 0 | 49 |
| `retail_align_batch231.rs` | 25 | 15 | 20 |

- batch230：TAPI懒解析封装41+MMX定点kernel2；batch231 EA0x51E420..0x5798C0等；
  已并83行到`docs/FUNCTION_ALIGNMENT.md`，inventory **3691 verified / 1927
  untouched / 751 out_of_scope**（总6369），missing_ledger_names=[]；
  纯partial **884**；本轮新模块69个数值测试（+memory1）。
- `cargo test --workspace` **2862 passed / 0 failed**；engine/assets/memory/gfx
  clippy --no-deps无hard error（batch231 eq_op/self_assignment简化语义等价）。

## 4. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；
  regression PASS；26 unittest OK；racer handling/road/motion/callbacks 9 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R332/333：engine PNG SHA `2f34874f72a1ebfdc1ff0416e5218a132892cb704598c6b2ba1198a47a4b1165`；
  **RGB MAE0.006026194/255；max_abs65；diff57,540(0.693721%)；
  PSNR61.344909dB；alpha-only0**。

## 5. 下一步

1. 重跑Round334 final class（同R332）。
2. rival HB alpha63/low residual、tex107/tex1、IGAT、HUD/rival快照泛化。
3. 阶段1：Racer剩余2437B unknown继续writer/reader；阶段2继续；阶段4整体partial，阶段5关闭。

## 6. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 3691 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 2862 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round334/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round334/`）：`color_rival_report.md`、
`scene_residual_report.md`、`hud_generalization_report.md`、
`stage1_progress_report.md`、`present_final/present_compare.json`、
`stage4_gate_final_round334.log`、`dense_audit_final_tracked.log`。
