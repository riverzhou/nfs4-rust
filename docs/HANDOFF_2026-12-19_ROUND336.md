# Round 336 交接：Racer刚体13字段；rival/IGAT负结果；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：Racer刚体13字段（52B/racer）verified

- sub_4F4A20（sub_4448D0调用）初始化Racer起始476B刚体；13字段：
  0x20 mass、0x24 inverse_mass、0x64/68/6C inertia_xx/yy/zz、
  0x70/74/78 inverse_inertia_xx/yy/zz、0x90/94/98 body_extent_xyz、
  0x9C bounding_radius、0xA0 body_shape_type u32。
- 证据：mass=a4（零→1000）、inv=1/mass、box惯量公式（dbl_59A495=4.0、
  dbl_59A49D=1/12；shape1 case0/1/3）、三组1/inertia、extents=a5/a6/a7、
  radius=sub_547600=sqrt(extents²)、shape=a8；sub_4448D0 IDA确认参数来自
  RacerInfo+0x58/5C/60、mass=*(racer+0x474)+8*var。readers：sub_45AB20/45B4C0
  质量冲量、sub_501860 inverse_inertia_yy角加速度、sub_45DC20 hull extents+shape、
  sub_45E1B0 bounding_radius broadphase。
- Racer fields60→73，covered347→399/2772B(14.39%)，unknown2425→2373B/racer(85.61%)，
  total18984；gaps23；aligned606→593（347全0/17恒定非0/10 per-racer/219变）+1
  unaligned；new test_racer_rigid_body_fields.py；memory31；6文件14 tests OK；
  extract269 artifacts/7,369,586B；dump_state --check OK。
- 修改：YAML/DUMP_COVERAGE/两份golden/bridge(+test)/新测试。

## 2. Round336负结果

- rival after HB：diff>7 588px/>15 78px；sample(2532,1023) top journal6326 slot209
  HB opaque alpha255；journal layers6326 z.924984+2066775+.9758GRB1+.9993sky，
  engine layers268/269+116+84 match层序/geo/color（zshift4e-5）；206 UV exact；
  screen-linear vs engine perspective差.0005算解释；无missing/extra tri或206-main
  mixup；余>15 mostly HB 6325/6500/6328/6327/6515/6421/6556 alpha63/opaque同层
  结构→texture/sampler rounding + alpha63 background blend precision，无新几何修。
- p4-sky IGAT：journal1642/1645 ARGB A=0xFF（0xffadb7ff为RGB tint非alpha），重复
  alpha假设不成立；alpha0 172px E−O5.5(+1.7)、alpha1 119px E−O5.98(−5.3/−5.1/−6.7)、
  分数边E暗2–11；SKIP_TEX global变坏.0064258/B−O13.68；worst(1770,921)
  E[71,73,92]/O[100,105,135]/B[119,127,162]→O在E/B之间，需部分保留；journal层
  GRB1→RN05→RN11→GRB1→IGAT（bilinear alpha0边界）→混合下层RN05/RN11/GRB1，
  UNKNOWN未改。

## 3. 阶段2：新批次 +33 verified / +37 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch234.rs` | 14 | 16 | 29 |
| `retail_align_batch235.rs` | 19 | 21 | 37 |

- 已并70行到`docs/FUNCTION_ALIGNMENT.md`，inventory **3765 verified / 1853
  untouched / 751 out_of_scope**（总6369），missing_ledger_names=[]；
  纯partial **956**；本轮新模块66个数值测试（+memory1）。
- `cargo test --workspace` **2989 passed / 0 failed**；engine/assets/memory/gfx
  clippy --no-deps无hard error。

## 4. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；
  regression PASS；26 unittest OK；racer 6 files 14 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 5. 下一步

1. 重跑Round336 final class（同R335）。
2. rival HB alpha63/low residual、tex107/tex1、IGAT、HUD/rival快照泛化。
3. 阶段1：Racer剩余2373B unknown继续writer/reader；阶段2继续；阶段4整体partial，阶段5关闭。

## 6. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 3765 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 2989 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round336/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round336/`）：`present_class_report.md`、
`color_rival_report.md`、`scene_residual_report.md`、`stage1_progress_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round336.log`、
`dense_audit_final_tracked.log`。
