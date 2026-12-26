# Round 330 交接：IGAT tex113 alpha-test；Stage1 Racer unknown量化；present MAE 0.00631

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：Racer 0xAD4 UNKNOWN量化 + baseline审计

- 新tracked工具`tools/memory_recon/dump_racer_unknowns.py` → NFS4RUC1
  `racer_unknown.bin` 20,872B SHA79ecb64f…；Racer 0xAD4 39字段仅167/2772B(6.02%)，
  **2605B/racer(93.98%)未定义19gaps**，8 racer 20,840B。
- 651 aligned unknown word(2604B)+1 unaligned：347全0/26恒定非0/10 by racer/
  **268随dump变化1072B**；不能把全0当padding。新证0x580..0x5A8十callback ptr32
  表(8个未命名target在40/40样本恒定；只候选不写YAML)；baseline126叶字段全消费，
  key37无名、缺alpha-test相关36/64/67/75/76；alpha阈值仍UNKNOWN。
- coverage private_remaining540,276,568B/mapped9,945,088B；manifest269/7,349,103B。

## 2. IGAT tex113 alpha-test

- slot113 alpha只有0/255、50.5% alpha=0；track.rs alpha_test前缀名单与lib.rs
  prop_alpha(state36)名单两份原都不含IGAT（只改track无效）；两份都加IGAT后
  tex113 MAE11.097→6.587，signed−7.78/−7.00/−10.54→−1.96/−1.69/−2.86；
  global MAE0.006508488→**0.006311648**，PSNR60.856067，diff57615(.694625%)，max67。
- IGAT余6.59疑alpha边缘filter/threshold，无journal依据不调；FNC1 alpha阈值仍UNKNOWN。

## 3. Round330 residual诊断（R329 final）

- rival46.89%（abs.00305，mostly±1；slot20930.82、2104.80、2113.74、2163.22）、
  tex10712.82%(MAE3.45)、tex1 8.96%(1193 7.59%；11,854diff中11,754只差1多为
  G+1半透明MARK blend/8bit rounding、max18)、tex1137.44%→本轮IGAT修、
  HUDmain5.34%(underlay tex1/SHDD)、staticUV4.34%(OVR1/SHDD/GRB1尾)、tex11 3.55%、
  sky2.72%(cloud2.64)、HUDstart1.72%、tex7 1.19%、tex125.75%、mirror.33%。
- rival ±1无简单floor/round/gamma/顺序公式；RIVAL_MAIN_DRAW_ORDER/206 UV快照
  partial保留；tex1低幅non-structural；sky/HUD passthrough。

## 4. 阶段2：新批次 +19 verified / +46 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch222.rs` | 2 | 28 | 32 |
| `retail_align_batch223.rs` | 17 | 18 | 29 |

- batch223 EA扩展0x493490..0x549D80（批准扩相邻窗口）；已并65行到
  `docs/FUNCTION_ALIGNMENT.md`，inventory **3441 verified / 2177 untouched /
  751 out_of_scope**（总6369），missing_ledger_names=[]；纯partial **802**；
  本轮新模块61个数值测试。
- `cargo test --workspace` **2595 passed / 0 failed**；engine/assets/gfx
  clippy --no-deps无hard error。

## 5. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.452e-7/max9.0441e-5；rhw约9.894e-7/max1.1283e-4；sparse22/22；
  regression PASS；26 unittest OK。
- **present report-only final**（target PASS后一次；未选参）：
  engine PNG SHA `5e07e9c99178a39d0c0a5984a9329100a0b1d2a0ebca1c60617b37eb4465aa4b`；
  **RGB MAE0.006311648/255；max_abs67；diff57,615(0.694625%)；
  PSNR60.856067dB；alpha-only0**。
  Round329 0.006508488/0.694589%/60.236921。

## 6. 下一步

1. 重跑Round330 final present class，确认0.6946%新分布。
2. rival ±1/tex1/sky/HUD pass-through、tex107/tex113余项。
3. 阶段1：Racer未知区继续writer/reader绑定；阶段2继续；阶段4整体partial，阶段5关闭。

## 7. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 3441 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 2595 passed
cargo clippy -p nfs4-engine -p nfs4-assets --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round330/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
python tools/memory_recon/dump_racer_unknowns.py
```

报告/证据（`build/recon/agent_round330/`）：`present_class_report.md`、
`runtime_texture_report.md`、`scene_residual_report.md`、`color_round330_report.md`、
`stage1_unknown_report.md`、`racer_unknown.bin`、`racer_unknown_audit.json`、
`baseline_field_audit.json`、`present_final/present_compare.json`、
`stage4_gate_final_round330.log`、`dense_audit_final_tracked.log`。
