# Round 328 交接：INF2 draw-order修复、raw126/127 winding修正；present MAE 0.00719

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段2：新批次 +2 verified / +82 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch218.rs` | 1 | 43 | 40 |
| `retail_align_batch219.rs` | 1 | 39 | 24 |

- 已并84行到`docs/FUNCTION_ALIGNMENT.md`，inventory
  **3400 verified / 2218 untouched / 751 out_of_scope**（总6369），
  `missing_ledger_names=[]`；纯partial **690**；本轮新模块64个数值测试。
- `cargo test --workspace` **2491 passed / 0 failed**；engine/assets/gfx
  `clippy --no-deps`无hard error（batch218 TAU literal加allow；batch217 eq_op简化）。

## 2. INF2：根因是draw order，state53 key106=1写depth

- journal INF2覆盖层顺序 GRB1→LMP1/SN05/RN05→INF2（pixel1684,954 journal order
  1366→1520→1663→1674 INF2；1733,943 ...→1657 INF2）。engine按texture index把
  INF2(handle70/content69)排GRB1/LMP1/SN05之前；INF2 state53 key106=1 Z_WRITE，
  alpha≈0透明texel也写depth挡后层。
- 修lib scene_order末尾：全部`name=="INF2"` scene batches移到其它scene batches
  之后（只INF2，保留TRF2 depth sort）；只LMP1提前→global.010659/INF2.478；
  全部INF2最后诊断→global.006778/INF2.001；official after global0.011958711→
  **0.007194131**，INF2 .533→.001。全scene深度排序坏0.0549已弃。

## 3. raw126/127 winding修正 + FNV审计

- R327 raw126→130错在winding顺序：journal1626 SSMX area+167.63→raw127；
  journal1633 SSBK area+199.80→raw126；GPU cull=1保正面积。正确 **raw126→129 SSBK,
  raw127→130 SSMX**（整体shift+1）；clip dump对tr129/130只写screen-area>0 winding
  模拟GPU cull（不改实际draw）。tex171/172恢复；R327 tex171回归5.36%消。
- FNV审计：**141/141 FSH-exact journal slot==engine hash**；engine覆盖168/220槽，
  未匹配52槽全exact=False journal0draw →**所有journal-used slot FNV匹配**
  （tex107/113/125/158/1/7/11/172/206/209..216）。余误差非纹理内容，是filtering/
  alpha/vertex/blend/z。

## 4. HUD/rival数值结论（无新代码）

- HUD start7403：104976top px仅219diff(fresh after127)；diff像素前top全是scene
  (1663tex11570、1674/1671tex114105、1655tex10632等)；glow UV/vertex/color/state/
  FNV exact，preset1 additive透传scene误差；HUDmain underlay sky265186px误差0；
  余1193tex1+1157SHDD；panel alpha95=.6275×bg误差；非HUD bug。
- rival after far→near：残差主要±1 quantization（slot209 60% exact/31.5%maxdiff1/
  4.8%≥2/≥10 .82%；21055.6/31.6等）；无结构alpha/order/UV错；不调参。

## 5. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z **8.452123412845516e-7/max9.044109272027256e-5**；
  rhw **9.894063162153567e-7/1.1283380397701659e-4**；sparse22/22；regression PASS；
  26 unittest OK（更新new metrics）。
- **present report-only final**（target PASS后一次；未选参）：
  engine PNG SHA `c6505ebf4e3224ea91b0bc0aff8c2e769ee36949e8fd1af8ab639999ff693b29`；
  **RGB MAE0.007194131/255；max_abs96；diff57,798(0.696832%)；
  PSNR58.620680dB；alpha-only0**。
  Round327 0.011958711/0.724935%/54.021987。
- p4-present Round327 final诊断（修前）：staticUV37.19%(INF2 34.71、SHDD.65、
  tex125.41)、rival25.52%(20916.77、2102.61、2112.03)、tex1076.98%、tex171回归
  5.36%、tex1 4.88%、tex1134.05%、tex1723.68%、HUDmain2.91%、start2.63%、
  sky1.48%、mirror.18%。本轮修INF2/raw后需重跑final class。

## 6. 下一步

1. 重跑Round328 final present class，确认0.6968%新分布。
2. 剩余rival ±1量化、tex107/tex1/tex113/tex172、HUD start7403、sky small。
3. HUD/206/rival order快照泛化；阶段1/2继续；阶段4整体partial，阶段5关闭。

## 7. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 3400 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 2491 passed
cargo clippy -p nfs4-engine -p nfs4-assets --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round328/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round328/`）：`present_class_report.md`、
`scene_residual_report.md`、`runtime_texture_report.md`、`hud_round328_report.md`、
`color_round328_report.md`、`present_final/present_compare.json`、
`stage4_gate_final_round328.log`、`dense_audit_final_tracked.log`、
`dense_gate_target_final.log`、`dense_gate_regression_final.log`。
