# Round 326 交接：traffic handle275误画修复、slot216精确plate角点；present MAE 0.01434

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段2：新批次 +53 verified / +29 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch214.rs` | 26 | 14 | 33 |
| `retail_align_batch215.rs` | 27 | 15 | 12 |

- 已并82行到`docs/FUNCTION_ALIGNMENT.md`，inventory
  **3371 verified / 2247 untouched / 751 out_of_scope**（总6369），
  `missing_ledger_names=[]`；纯partial **554**；本轮新模块45个数值测试。
- `cargo test --workspace` **2347 passed / 0 failed**；engine/assets/gfx
  `clippy --no-deps`无hard error（batch212一处eq_op已简化修复）。

## 2. ZR01热行实为engine-only traffic handle275；countdown应不画traffic

- p4-sky逐像素：draw1429/1425/1427差异多数被handle275覆盖（1429 221/228 diff；
  不被275覆盖MAE仅.14）。handle275=5 traffic cars clone player LDIA mesh：
  5×746可见tris分draw271..275，bboxx1922..2026,y847..1021，
  tints0xffc0c0c0/0xffa08060，player256² texture pages；journal countdown/grid
  无traffic draws。
- 修lib draw loop：countdown>0时`traffic_visible_len=0`（不再take），countdown后
  恢复；pixel(1959,992)转E=O exact，ZR01热行消失。

## 3. slot216 plate精确local角点

- 旧RIVAL_PLATE_LOCAL共享(center_y,z)3位+对称x±.3近似→~0.5px屏幕平移；
  改`RIVAL_PLATE_CORNERS`逐rival精确local corners（journal backproject
  L=(W−t)·R；例FF50中心x+.00377旧0、y−.14521旧−.149）；append_plate_rows
  dump color=RIVAL_PLATE_COLORS。
- engine216 14行(7quad×2tri,42verts) vs journal：修前mean|dx|,|dy|=.146,.115px/
  max.570,.582→**.0067,.0460px/max.030,.047**，rhw4.9e-6；slot216 MAE7.165→1.123；
  draw6283区域8.73→1.20；present MAE.0221425→.0171924。

## 4. 其它诊断（p4-sky）

- tex172 SSMX/tex113 IGAT：engine 309个上传纹理FNV中完全不含这两个FNV→缺纹理/
  映射问题（FSH130/68与skipped FSH entries/FRD→content→FSH映射待查），未硬改。
- INF2 114仍最大非rival项；UV/色exact，bilinear alpha≈0 underlay归因；无新证据。
- FNC1 107已由R325 props-alpha修到MAE3.45；sky只剩.94%绝对很小。

## 5. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z **8.452122353131978e-7/max9.044109272027256e-5**；
  rhw **9.894058413088936e-7/1.1283380397701659e-4**；sparse22/22；regression PASS；
  26 unittest OK（更新新metrics/random_interior pair1）。
- **present report-only final**（target PASS后一次；未选参）：
  engine PNG SHA `cdfb8e69d0d38d657062ae1745de643f3d5bddf57e305b3ed3b489ecba93347f`；
  **RGB MAE0.014343412/255；max_abs105；diff90,565(1.091881%)；
  PSNR53.584945dB；alpha-only0**。
  Round325 0.018780141/1.111352%/52.010679。
- p4-present Round325 final诊断（traffic/plate修前）：rival32.98%、staticUV28.35%
  (INF2 22.11、SHDD4.88、OVR1.68)、ZR0115.54%、tex1074.44%、tex1 3.11%、
  tex1722.89%、tex1132.58%、tex1252.14%、HUDmain2.11%、start1.82%、sky.94%、
  mirror.11%、TRF2.06%、TRB.01%。本轮修traffic/plate后需重跑final class。

## 6. 下一步

1. 重跑Round326 final present class。
2. INF2/SHDD/tex1残余、tex172/113缺纹理；ZR01 traffic后热行应降。
3. HUD/206/rival order快照泛化；阶段1/2继续；阶段4整体partial，阶段5关闭。

## 7. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 3371 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 2347 passed
cargo clippy -p nfs4-engine -p nfs4-assets --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round326/present_final_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round326/`）：`present_class_report.md`、
`scene_residual_report.md`、`color_round326_report.md`、`runtime_216_report.md`、
`present_final_final/present_compare.json`、`stage4_gate_final_round326.log`、
`dense_audit_final_tracked.log`、`dense_gate_target_final.log`、
`dense_gate_regression_final.log`。
