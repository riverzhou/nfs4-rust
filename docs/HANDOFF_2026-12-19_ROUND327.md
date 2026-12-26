# Round 327 交接：FSH expand5舍入、SSMX/IGAT纹理/几何映射、rival组间far→near；present MAE 0.01196

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段2：新批次 +27 verified / +54 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch216.rs` | 22 | 17 | 38 |
| `retail_align_batch217.rs` | 5 | 37 | 42 |

- 已并81行到`docs/FUNCTION_ALIGNMENT.md`，inventory
  **3398 verified / 2220 untouched / 751 out_of_scope**（总6369），
  `missing_ledger_names=[]`；纯partial **608**；本轮新模块80个数值测试。
- `cargo test --workspace` **2427 passed / 0 failed**；engine/assets/gfx
  `clippy --no-deps`无hard error（batch217 eq_op简化；batch212先前eq_op简化）。
- p2-r57一度测试无限循环阻塞workspace（sub_41B400），改有界调用/修audio_cue期望并
  终止残留test进程后batch216 38 tests全过。

## 2. tex172 SSMX / tex113 IGAT：FSH 5-bit expand舍入 + SSMX几何映射

- 根因1：`fsh.rs::expand5`用`(v<<3)|(v>>2)`，journal是`round(v*255/31)`；v=3,7,24,28
  不同→SSMX/IGAT及36个FSH-exact slot palette/FNV错。改round后4K trace textures.tsv
  出现IGAT `998f81ae941c393a`(id69)、SSMX `b1a08cdd7443d276`(id131)。
- 根因2：journal1626 SSMX/1633 SSBK screen几何在engine是raw126/raw127相反winding
  coincident quad；raw127→129 SSBK正确(2013)，raw126原→127 SS50(journal d>重复/
  0draw)，journal1902 visible backface是FSH130 SSMX。`frd.rs` raw126→content130
  特例后engine tr:130 SSMX出现4行、tr:127消失、tr:129保持。
- dense target PASS/sparse22/22；present MAE.0171924→**.0119587**/PSNR54.022/
  diffpx91892→60129(1.1079→.7249%)。

## 3. rival组间far→near：slot210 alpha63背景错误

- journal rival groups far→near：slot215 draws1707..→214→213→212→211→210→209；
  engine iter0..6 near→far。slot210 FM50 alpha63处需背景slot212 P911(draw4193
  z.984582)已画；engine后画→depth fail，alpha63混错背景。V-flip假设被数值否定
  已弃（flip更差，corr仅.028）。
- lib rival循环`enumerate().rev()`，每rival main+206+plate组内不变；slot210
  MAE2.583→**.437**；pixel(1931,1009) E[113,94,100]≈O[112,94,101]；present
  after rival fix (before FSH)0.0128088/diff1.090097%/PSNR54.5024。

## 4. INF2 diagnostics/其它

- skip INF2：全图MAE.01434→.07097不可取；alpha_test ref.35/func7→INF2 .533→.606/
  global.01538；func5/ref0→global.0149像素不变；原global.0143434。INF2为alpha
  blend/depth-write/painter order合成效应，UNKNOWN无保留改动。
- p4-present Round326 final诊断（修前）：staticUV37.12%(INF2 28.95)、rival31.98%
  (21012.88、20913.99、2161.46)、tex1075.82%、tex1 4.07%、tex1723.78%、
  tex1133.38%、tex1252.81%、HUDmain2.76%、start2.39%、sky1.23%、mirror.15%、
  ZR01.88%（traffic skip生效）。本轮修tex172/113与inter-rival order后需重跑class。

## 5. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z **8.45212e-7/max9.0441e-5**；rhw **9.894e-7/max1.1283e-4**；sparse22/22；
  regression PASS；26 unittest OK。
- **present report-only final**（target PASS后一次；未选参）：
  engine PNG SHA `f02abefd4f32e317b16b7e31d23536ed03c3609cb139ce7d2d4cd0472a0e68d5`；
  **RGB MAE0.011958711/255；max_abs110；diff60,129(0.724935%)；
  PSNR54.021987dB；alpha-only0**。
  Round326 0.014343412/1.091881%/53.584945。

## 6. 下一步

1. 重跑Round327 final present class，确认0.7249%新分布。
2. INF2/SHDD/tex1/tex107/tex125/sky残余、HUD start 7403、其余小材质。
3. HUD/206/rival order快照泛化；阶段1/2继续；阶段4整体partial，阶段5关闭。

## 7. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 3398 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 2427 passed
cargo clippy -p nfs4-engine -p nfs4-assets --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round327/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round327/`）：`present_class_report.md`、
`color_round327_report.md`、`tex172_113_report.md`、`scene_residual_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round327.log`、
`dense_audit_final_tracked.log`、`dense_gate_target_final.log`、
`dense_gate_regression_final.log`。
