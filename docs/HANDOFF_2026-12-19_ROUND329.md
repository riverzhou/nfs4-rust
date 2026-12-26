# Round 329 交接：tex171 actual draw正面积过滤；present MAE 0.006508/max67/PSNR60.24

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段2：新批次 +22 verified / +66 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch220.rs` | 8 | 38 | 7 |
| `retail_align_batch221.rs` | 14 | 28 | 36 |

- 已并88行到`docs/FUNCTION_ALIGNMENT.md`，inventory
  **3422 verified / 2196 untouched / 751 out_of_scope**（总6369），
  `missing_ledger_names=[]`；纯partial **756**；本轮新模块43个数值测试。
- `cargo test --workspace` **2534 passed / 0 failed**；engine/assets/gfx
  `clippy --no-deps`无hard error。

## 2. tex171 actual draw修复：filter移入CPU clip阶段

- R328 mapping raw126→129 SSBK/raw127→130 SSMX，但只对clipped dump过滤负面积twin；
  actual GPU仍画raw127→SSMX(z tie)，journal1633是SSBK；tex171实际present仍9.28%。
- 本轮把`tr:129|tr:130`的area>0过滤移入CPU clip循环(clipped_indices)：
  actual draw与dump均同用正面积winding；mapping保留。
- actual present重跑：RGB MAE0.0071941→**0.006508488**，PSNR58.621→**60.236921**，
  diffpx57798→57612(0.694589%)，max96→67；tex171 MAE0(208px)、tex172 MAE0(179px)。
- mip规则：retail_mip_levels仅宽高都>64才生成mip；64² IGAT/SSMX单层；journal
  无LOD bias/mip filter state，未改sampler/mip。

## 3. 剩余数值诊断（R328 final，tex171实际修前）

- rival42.42%总误差（绝对贡献.00305 unchanged；share升分母；slot20927.88%、
  2104.34、2113.38、2162.91）+多数±1 quantization，无结构α/order/UV错。
  car groups far→near但组内大多FCE tri ascending(~.99 Spearman)，28 descents/part
  transitions无简单FCE字段公式→RIVAL_MAIN_DRAW_ORDER/206 UV快照partial保留。
- tex10711.60%(MAE3.45;1666/1661/1658/1654)、tex1719.28%(本轮修)、
  tex1 8.10%(1193 6.87%)、tex1136.73%(1642/1645)、HUDmain4.83%（全underlay
  tex1/SHDD）、staticUV3.93%(INF2 .11%已修)、tex11 3.21%、sky2.46%(cloud2.39、
  draw58 2.26)、HUDstart1.55%、tex7 1.07%、tex125.68%、mirror.30%。
- FNC1 alpha阈值：prop-alpha func7/ref.35→MAE3.446；无alpha→10.29；func5/ref0→
  10.25；journal baseline alpha_func5/ref0/testfalse及state无key36/64，数据不足
  UNKNOWN，不扫阈值。tex1低幅均匀差sampler/8-bit rounding。

## 4. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z **8.452e-7/max9.0441e-5**；rhw **9.894e-7/max1.1283e-4**；sparse22/22；
  regression PASS；26 unittest OK。
- **present report-only final**（target PASS后一次；未选参）：
  engine PNG SHA `4983f0c9e5cd1b3f7eb859132003ca111f89d789df02694f70430c2a48403399`；
  **RGB MAE0.006508488/255；max_abs67；diff57,612(0.694589%)；
  PSNR60.236921dB；alpha-only0**。
  Round328 0.007194131/0.696832%/58.620680。

## 5. 下一步

1. 重跑Round329 final present class，确认0.6946%新分布。
2. rival ±1量化、tex107/tex1/tex113、HUD start/underlay、sky/staticUV tail。
3. HUD/206/rival order快照泛化；阶段1/2继续；阶段4整体partial，阶段5关闭。

## 6. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 3422 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 2534 passed
cargo clippy -p nfs4-engine -p nfs4-assets --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round329/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round329/`）：`present_class_report.md`、
`color_round329_report.md`、`runtime_texture_report.md`、`scene_residual_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round329.log`、
`dense_audit_final_tracked.log`、`dense_gate_target_final.log`、
`dense_gate_regression_final.log`。
