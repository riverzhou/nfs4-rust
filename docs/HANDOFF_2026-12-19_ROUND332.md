# Round 332 交接：rival :OH local Y旋转修复；Stage1 Racer motion fields；present MAE 0.00603

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. rival :OH额外part需要local Y刚性旋转

- p4-sky发现slot209 worst(2449,1024)：journal top=draw6270(slot209 z.935812,3v/3i)
  不在engine覆盖；engine只有draw268等小tri。p4-color定位draw6270→FCE tri1553
  part :OH存在/emitted但几何错：journal几何需要local Y rigid rotation，不在FCE
  part translation表。
- Kabsch fit journal32 OH tris(96 verts)：FF50 rotation cos=.929785, sin=.368103
  around Y + existing offset residual max2.6e-5；FM50配对应矩阵。
- retail_runtime_layers新增`RIVAL_OH_ROTATIONS [[f32;3];3];2]`+`ry_mul`，
  build_rival_mesh在`:OH`且rivalIndex<2时旋转local FCE vertex再+part_offset。
- slot209 .395→**.345**，slot210 .437→**.395**；draw6270/6501退出top tails；
  pixel(2449,1024) E[47,49,56]→E=O[69,71,123]；global MAE0.006311648→
  **0.006026194**，diff57,540(.693721%)，PSNR61.344909，max65。

## 2. 阶段1：Racer运动状态4组f32x3入YAML verified

- `0x14 velocity`、`0x58 angular_velocity`、`0x2D0 acceleration`、`0x2DC angular_acceleration`
  各f32x3（48B/racer）；writer/reader链：position_integration sub_4F6850、
  velocity_update sub_4F64E0/sub_4F60A0、orientation sub_4F7020/sub_4F6EF0、
  acceleration sub_4F68B0/sub_40E0A0、angular accel sub_40E0A0/40E610/40EBA0/40EE90/40F570。
- Racer fields47→51，covered199→247/2772B(8.91%)，unknown2573→2525B/racer(91.09%)，
  8 unknown20584→20200；aligned643→631(347全0/18恒定非0/10 per-racer/256变)+1
  unaligned，gaps20；new tracked `test_racer_motion_fields.py`；dump_racer_unknowns改
  动态YAML；extraction refresh 269 artifacts/7,356,416B；golden dump_state --check OK。
- 修改：docs/memory_symbols.yaml、DUMP_COVERAGE、pairfinal/gstate JSON、bridge.rs、
  dump_racer_unknowns.py、新test_racer_motion_fields.py。

## 3. Round332负结果

- IGAT tex113重做仍无解：raw colors match、alpha-test on；interior .95–1 MAE6.35
  signed−5.4/−5.1/−6.9、alpha0 n166 MAE4.99 signed+2.4；naive source product不匹配
  E/O，疑underlay/composite；未改。
- 采样状态核对一致：state7 cache-only/linear、scene 6889draws state13 clamp、
  sky41×0+58×1、HUD320×0+95×1；anisotropy16x默认retail；mip仅>64 rule无LOD
  bias；未改。
- HUD快照泛化证据：3帧journal比较 main221中208raw同(静态1540v/2304i)仅13变
  (6 marker tex217+7 text tex0)；mirror182中140同42随相机变；bezel2/start10全同。
  静态主体可模板但HUD1.POS/HUD98/font→layout公式未解、动态13需state→text、mirror42
  需camera→仍snapshot唯一partial。
- staticUV tail：OVR1 diff2,964中2,958仅1级；SHDD1,537中1,511仅1级；无系统错。

## 4. 阶段2：新批次 +69 verified / +7 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch226.rs` | 30 | 4 | 19 |
| `retail_align_batch227.rs` | 39 | 3 | 40 |

- batch226 EA0x510270..0x5877E0；batch227 EA0x506100..0x54FE30；已并76行到
  `docs/FUNCTION_ALIGNMENT.md`，inventory **3542 verified / 2076 untouched /
  751 out_of_scope**（总6369），missing_ledger_names=[]；纯partial **861**；
  本轮新模块59个数值测试（+memory1）。
- `cargo test --workspace` **2736 passed / 0 failed**；engine/assets/memory/gfx
  clippy --no-deps无hard error（batch226 erasing_op简化语义等价）。

## 5. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z **8.422588832426359e-7/max9.044109272027256e-5**；
  rhw **9.857074832520654e-7/max1.1283380397701659e-4**；sparse22/22；regression PASS；
  26 unittest OK；racer_motion+callbacks Python 4 OK。
- **present report-only final**（target PASS后一次；未选参）：
  engine PNG SHA `2f34874f72a1ebfdc1ff0416e5218a132892cb704598c6b2ba1198a47a4b1165`；
  **RGB MAE0.006026194/255；max_abs65；diff57,540(0.693721%)；
  PSNR61.344909dB；alpha-only0**。
  Round330/331 0.006311648/0.694625%/60.856067。

## 6. 下一步

1. 重跑Round332 final class。
2. rival残余（slot209/210其它part/几何）、tex107/tex1、IGAT、HUD/rival快照泛化。
3. 阶段1：继续Racer剩余unknown writer/reader；阶段2继续；阶段4整体partial，阶段5关闭。

## 7. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 3542 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 2736 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round332/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round332/`）：`color_rival_geometry_report.md`、
`color_igat_report.md`、`runtime_texture_report.md`、`hud_generalization_report.md`、
`scene_residual_report.md`、`stage1_progress_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round332.log`、
`dense_audit_final_tracked.log`。
