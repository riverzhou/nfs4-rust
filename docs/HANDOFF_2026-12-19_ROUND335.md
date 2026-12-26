# Round 335 交接：rival journal-206-only extra main tri移除；Racer last_road_position；present MAE 0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. rival HB alpha63 worst：journal-206-only :OH tri误留在main pass

- journal layers at(2446,1037)：top6515 HB flags1134 alpha63 z.94027 +2066900 same z
  + SN5A draw1290 z.97542 + sky。engine extra near z.93614 slot209 main tri
  color0xff151741 = FCE :OH tri1568 flags18（bit0=0→journal206-only）；因整OH part
  都emit进main而journal main只32/46 OH；tri1568 additive-only遮住6515（E17 vs O65）。
- 修runtime_layers `build_rival_mesh`：克隆mesh206保留完整geometry/additive后，
  将extra_main_bases（journal main order未收的206-only tris）在main mesh顶点
  collapse成zero-area（仅main）；worst occluder消失 E[74,73,104]/O[65,64,83]；
  slot209 .345→.337；present MAE.006026194→**.005979295**，diff57,516(.693432%)，
  PSNR61.494504，max65。

## 2. 阶段1：Racer last_road_position @0xE4..0xEC f32x3 verified

- writer sub_4F3BF0（sub_4F4310调）在road query成功、surface非0/14时
  a1[57..59]=a1[2..4]；sub_4F4590:47-49初始化同写。reader sub_4F3E40（collision_reaction
  sub_45E2B0调）road query invalid时copy回position+8..10并清velocity.x/z；
  gstate静态8/8=position，pairfinal snapshot≈live(-80.79,8.288,64.95)。
- fields59→60，covered335→347/2772B(12.52%)，unknown2437→2425B/racer(87.48%)，
  total19400；gaps23；aligned609→606（347全0/18恒定非0/10 per-racer/231变）+1
  unaligned；new test_racer_last_road_position_fields.py；memory30；12 tests OK；
  extract269 artifacts/7,365,094B；dump_state --check OK。

## 3. Round335负结果

- IGAT tex113：362px、MAE6.587、diff237；alpha0 172px E≈O(+1.7) 但121diff MAE5.5、
  alpha1内区119px E暗5–7、分数边暗2–11；SKIP_TEX IGAT global变坏.0064258/slot113
  背景B−O MAE13.68；worst(1770,921) E[71,73,92]/O[100,105,135]/skipB[119,127,162]
  →oracle在背景和engine之间；journal层GRB1→RN05→RN11/14→GRB1→IGAT（z.994006、
  UV.643/.733；UV列41alpha0/列42alpha255边界 bilinear x40.65 alpha0）→混下层
  RN05/RN11/GRB1合成，非单阈值/状态/UV/wrap/depth错→UNKNOWN。
- p4-hud在pairfinal.full.bin mmap搜journal main HUD raw32B Rvx：221/221 main draws
  找到，连续heap顶点流0x1003fc00..0x1004d180严格draw顺序6989..7209，209/221
  bit-exact，余12预期同序列地址少量字节差；5.5MB private RW无index/descriptor/refs，
  仅transient顶点副本；无原始layout/模板源表→snapshot仍partial。

## 4. 阶段2：新批次 +41 verified / +35 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch232.rs` | 18 | 25 | 35 |
| `retail_align_batch233.rs` | 23 | 10 | 24 |

- batch232 EA0x517C50..0x57FD40；batch233其他窗口；已并76行到
  `docs/FUNCTION_ALIGNMENT.md`，inventory **3732 verified / 1886 untouched /
  751 out_of_scope**（总6369），missing_ledger_names=[]；纯partial **919**；
  本轮新模块59个数值测试（+memory1）。
- `cargo test --workspace` **2922 passed / 0 failed**；engine/assets/memory/gfx
  clippy --no-deps无hard error。

## 5. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；
  regression PASS；26 unittest OK；racer 5 files 12 OK。
- **present report-only final**（target PASS后一次；未选参）：
  engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。
  Round332/333/334 0.006026194/0.693721%/61.344909。

## 6. 下一步

1. 重跑Round335 final class。
2. rival HB alpha63/低幅残余、tex107/tex1、IGAT、HUD/main mirror快照泛化。
3. 阶段1：Racer剩余2425B unknown；阶段2继续；阶段4整体partial，阶段5关闭。

## 7. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 3732 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 2922 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round335/present_final_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round335/`）：`color_rival_hb_report.md`、
`scene_residual_report.md`、`hud_generalization_report.md`、
`stage1_progress_report.md`、`present_final_final/present_compare.json`、
`stage4_gate_final_round335.log`、`dense_audit_final_tracked.log`。
