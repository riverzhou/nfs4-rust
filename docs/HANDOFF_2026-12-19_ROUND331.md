# Round 331 交接：Stage1 Racer callback表语义绑定；无视觉改动；present保持MAE0.00631

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：Racer 0x580..0x5A4 callback表8字段入YAML

- 8新ptr32字段：`0x58C progress_update_function`(verified sub_52B400)、
  `0x598 position_integration_function`(verified sub_4F6850；+0x14/18/1C×1/64加到
  +8/C/10)；其余6个inferred(0x580 road_zone/0x590 physics_state/0x594 velocity/
  0x59C orientation/0x5A0 collision/0x5A4 driver_state)，pointer/schedule/value实测。
- sub_4451C0默认target + sub_445560注册 + sub_445C30注销：A list dword_853B94只在
  `(sim_tick&1)==0`执行5 callbacks(0x580 prio6、0x594/0x590 prio30、0x5A0 prio40、
  0x5A4 prio50)；B list dword_853B90每tick3个(58C/598/59C prio25/30/30)；
  sub_5194F0 load arg→EAX调用callback；5 full dumps task list一致 A cap798/count56、
  B177/count36；8racers×8callbacks×5dumps=320实例arg=racer VA；0x5A8=0x10000不属表。
- Racer fields39→47，covered167→199/2772B(7.18%)，unknown2605→2573B/racer(92.82%)，
  8 racer unknown20840→20584B；aligned643(347全0/18恒定非0/10 by racer/268变)+1
  unaligned。新tracked `dump_racer_callbacks.py`/`test_racer_callbacks.py`；
  bridge.rs golden/coverage更新；dump_state --check OK；extract 269 artifacts/7,352,135B。
- 修改：`docs/memory_symbols.yaml`、`docs/data/{pairfinal_state,gstate_frame1435_state}.json`、
  `crates/nfs4-memory/src/bridge.rs`、`docs/DUMP_COVERAGE.md`、新两Python工具。

## 2. Round331负结果/数值结论

- p4-runtime IGAT tex113余MAE6.59：按三角覆盖分桶内部.95–1也差、并非阈值；
  顶点色AD-vs-ED系误读被raw NFS4JSTR纠正：journal1642/1645 raw vertex/engine均
  0xffadb7ff，无shading bug，临时skip已revert。
- p4-hud vulkana反编译：state36=N→enable+ref=(N&ff)/255、state64=F→funcF+1；
  journal/dump无36/64/67记录、FNC1 alpha仅0/255且顶边带→无法取实际N/F，UNKNOWN；
  按提醒删除present阈值探针（cfg_alpha/alpha png/log）未用其报告/落地。
- p4-sky tex11 FNV/几何exact，141,761/143,750px exact，1,989diff多数1级（1643个）、
  diff通道均值[-.093,-.139,-.420]为alpha blend rounding，max34；sky cloud draw58
  diff仅2537px/max2；不可证公式未改。
- rival±1量化（slot20931.78%等）无简单舍入/顺序公式，RIVAL_MAIN_DRAW_ORDER/206 UV
  快照partial保留。

## 3. 阶段2：新批次 +32 verified / +52 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch224.rs` | 2 | 40 | 41 |
| `retail_align_batch225.rs` | 30 | 12 | 39 |

- batch224 EA扩0x404CC0..0x509AB0；batch225 EA0x5104D0..0x54E720；已并84行到
  `docs/FUNCTION_ALIGNMENT.md`，inventory **3473 verified / 2145 untouched /
  751 out_of_scope**（总6369），missing_ledger_names=[]；纯partial **854**；
  本轮新模块80个数值测试（+memory1）。
- `cargo test --workspace` **2676 passed / 0 failed**；engine/assets/memory/gfx
  clippy --no-deps无hard error。

## 4. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.452e-7/max9.0441e-5；rhw约9.894e-7/max1.1283e-4；sparse22/22；
  regression PASS；26 unittest OK；`test_racer_callbacks.py` 2 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R330：engine PNG SHA `5e07e9c99178a39d0c0a5984a9329100a0b1d2a0ebca1c60617b37eb4465aa4b`；
  **RGB MAE0.006311648/255；max_abs67；diff57,615(0.694625%)；
  PSNR60.856067dB；alpha-only0**。

## 5. 下一步

1. 重跑Round331 final class（实际与R330 same）。
2. rival ±1/tex1/sky/HUD pass-through、tex107/tex113残余。
3. 阶段1：继续Racer未知区writer/reader绑定；阶段2继续；阶段4整体partial，阶段5关闭。

## 6. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 3473 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 2676 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_callbacks.py    # 2 OK
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round331/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round331/`）：`present_class_report.md`、
`scene_residual_report.md`、`hud_alpha_threshold_report.md`、
`color_igat_shading_report.md`、`stage1_progress_report.md`、
`callback_schedule_audit.json`、`present_final/present_compare.json`、
`stage4_gate_final_round331.log`、`dense_audit_final_tracked.log`。
