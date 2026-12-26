# Round 325 交接：MSAA 8x、cutout props alpha-test、rival main draw order；present MAE 0.01878

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror及rival draw order/206 UV为journal-derived快照/partial。

## 1. 阶段2：新批次 +28 verified / +49 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch212.rs` | 28 | 9 | 36 |
| `retail_align_batch213.rs` | 0 | 40 | 12 |

- 已并77行到`docs/FUNCTION_ALIGNMENT.md`，inventory
  **3318 verified / 2300 untouched / 751 out_of_scope**（总6369），
  `missing_ledger_names=[]`；纯partial **525**；本轮新模块48个数值测试。
- `cargo test --workspace` **2302 passed / 0 failed**；engine/assets/gfx
  `clippy --no-deps`无hard error（batch212一处eq_op已简化修复）。

## 2. MSAA：journal baseline 8x，engine一直4x

- journal baseline.json `msaa_config=8`；memory_replay.rs已用set_msaa_config(baseline)，
  但Engine::new从未调用；renderer默认MSAA_REQUEST=4/LEVEL2 →实际engine4x。
  HUD glyph/separator边coverage1/4 vs1/8：例(97,145)2/4 vs2/8、(102,146)3/8、
  (96,148)6/8；Vulkan标准4x sample positions与engine4x相符。
- 修lib Engine::new在ThrashDriver::new前 `nfs4_gfx::set_msaa_config(8)`；日志
  `MSAA=8x level=8`。HUD class MAE.05034→**.003928**(share24.31→3.26%)；global
  MAE0.040956589→**.023864455**/diff1.116488%/PSNR49.673471。

## 3. cutout props alpha test：shader flags bit1真实接线

- ThrashDriver::set_alpha_test只写renderer alpha func/ref，shader flags bit1来自
  `state.alpha_test`(state36→apply_flags)；scene flush从未设state36，FNC1等cutout
  props透明texel未discard且写z挡后层。
- 修lib scene loop：props(`STR/LMP/FNC/SGN/FLG/PLT/BAN`)显式
  `set_state(ALPHA_TEST, round(foliage_alpha_ref*255))`+`ALPHA_FUNC=6`；其它scene
  `ALPHA_TEST=0`。全局set_alpha_test坏HUD/sky已弃；INF2 ref0无效。
- FNC1 tex107 MAE10.285→3.446；TRF2.025→.00106、TRE~.001、TRB→0、OVR1.021→.001、
  HUDmain17.4→1.79%、mirror3.8→.10%、sky cloud4.14→.77%；global MAE→.02214253。

## 4. rival main draw order journal快照

- main batches emitted FCE triangle order→alpha63 main tris blended against
  not-yet-drawn dst；numeric pixel(2555,1049): journal bg draw6199 before top6504，
  engine374先。新journal-derived `RIVAL_MAIN_DRAW_ORDER` snapshot
  `retail_rival_main_order_data.rs`；runtime_layers build_rival_mesh reindex main
  batch indices + two_sided/keep206；lib mod decl。
- **诚实标注：快照仅HILLS/pairfinal countdown，209/210含1-2未emit journal tris
  appended；泛化UNKNOWN→partial**。
- rival slot2091.107→.488、2103.193→2.585、2111.135→.667、2122.725→1.006、
  2132.922→1.241、2141.085→.702、2151.165→.697；draw6504 before E[91,99,167]/
  O[62,57,78]现E=O。slot216仍7.165(top6283) plate/atlas separate。

## 5. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z **8.452960793555105e-7/max9.044109272027256e-5**；
  rhw **9.894512096142473e-7/1.1283380397701659e-4**；sparse22/22；regression PASS；
  26 unittest OK。
- **present report-only final**（target PASS后一次；未选参）：
  engine PNG SHA `e518ed1e51f03eeb443c546576c5ed1742611a8d2d5aca11fca915ad4c945008`；
  **RGB MAE0.018780141/255；max_abs105；diff92,180(1.111352%)；
  PSNR52.010679dB；alpha-only0**。
  Round324 0.040956589/1.620997%/47.792456。
- Round324 report诊断（修前）：rival25.11%、staticUV23.24%、HUDmain17.40%、
  ZR01 7.66%、tex1076.08%、sky4.52%、mirror3.80%、start3.11%。本轮MSAA+props
  alpha+rival order后需重跑final class看新分布。

## 6. 下一步

1. 重跑Round325 final present class诊断。
2. rival残余（slot216/r4c10 top6283等）；MSAA/props等修正后余项。
3. HUD main/mirror快照泛化；206 real UV formula；210/209 boundary。
4. 阶段1/2继续；阶段4整体partial，阶段5关闭。

## 7. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 3318 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 2302 passed
cargo clippy -p nfs4-engine -p nfs4-assets --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round325/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round325/`）：`present_class_report.md`、
`hud_msaa_report.md`、`scene_residual_report.md`、`color_round325_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round325.log`、
`dense_audit_final_tracked.log`、`dense_gate_target_final.log`、
`dense_gate_regression_final.log`。
