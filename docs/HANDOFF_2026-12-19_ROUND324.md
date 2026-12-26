# Round 324 交接：TRF2 far→near顺序修复；OVR1 underlay归因HUD MSAA边；present MAE 0.04096

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130（+100），revision2，
active/armed。HUD main/mirror与slot206 UV仍journal-derived快照/partial。

## 1. 阶段2：新批次 +60 verified / +10 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch210.rs` | 28 | 8 | 9 |
| `retail_align_batch211.rs` | 32 | 2 | 33 |

- 已并70行到`docs/FUNCTION_ALIGNMENT.md`，inventory
  **3290 verified / 2328 untouched / 751 out_of_scope**（总6369），
  `missing_ledger_names=[]`；纯partial **476**；本轮新模块42个数值测试。
- `cargo test --workspace` **2254 passed / 0 failed**；engine/assets/gfx
  `clippy --no-deps`无hard error。

## 2. TRF2：alpha test原本OFF；真因near→far depth阻挡far叶子

- journal frame1455 `alpha_test=False, alpha_ref=0.0, alpha_func=5`；全帧无
  SetState36/64 → alpha test OFF，不是engine漏接线；强制set_state/pointfilter/
  mip bias均无效或更差。
- journal TRF2 draw顺序严格z远→近：1545 z.9977→…→1675 z.9901→1699 z.9771→
  1701/02 z.969。engine batch near先(.969)再far(.990)；TRF2 state50 key106=1
  ZWRITE=1，near先写depth挡住far叶子fractional-alpha边。worst(929.5,716.5)：
  journal far1675→near1699 oracle[50,53,65]；engine near alpha.072混天空[129,132,161]。
- 修lib.rs scene flush前构建scene_order：仅对`batch.texture=="tr:145"`(TRF2)槽按
  `(center-camera.pos)·camera.forward()`深度降序(far先)；其它batch相对顺序不变。
  Euclidean距离排序无效已弃。
- 效果：TRF2 186 MAE.386→**.0296**(official class.02547)，diff px1734→714；
  global MAE0.045024→**0.040956589**、diff1.620997%、PSNR47.792456；其它材质不变。

## 3. OVR1 underlay 12.14%：实为HUD overlay glyph/separator MSAA边

- p4-color证明：dense draws1132/1140/1141只1/4/1点不同，其余E=O byte-exact；
  6diff点都在HUD白glyph/separator边。full region x0..619,y120..616 5369diff px：
  2975在journal HUD overlay⊆6990内、4577(85.2%)在overlay edge1px内；diff rows
  y149,193,237… spacing44=HUD separator draws7001..7009 bbox y144.75..149.25的
  1scanline覆盖差；(97,145) E[127,166,127] vs O[64,122,64]方向相反，非±.5px平移。
- p4-hud复核：高差draw为texture=None无纹理vector quad/tri（7015白四边形、7165红三角），
  内部byte-exact，边界4x MSAA partial coverage；标准MSAA4x sample pattern不能解释
  engine（可能Vulkan sample locations/D3D edge rule），未找到可证规则、无改动。

## 4. HUD mirror camera / slot206 / INF2 negative证据

- mirror exact correspondence：world attrs 35/248 mirror tris(18draws)，但UV-only
  候选5,059(avg145/key,max1649)非唯一；候选投影mean67.8/best17.3px，优化仍7px平台；
  普通pinhole不能复现，UNKNOWN；snapshot仍唯一路径→partial。
- slot206 full UV拟合：main UV affine/deg normal/reflection/env/view/half-vector均
  不成立；最佳local FCE normal线性rmsu.020-.024/v.016-.019仍非零(maxu.19)；
  保留journal snapshot(1740/1740) partial；210/209 boundary无新证据。
- INF2 114 .57MAE非INF2错误：94 unique xy UV/RGB/rhw exact；top-class大量alpha=0
  透明像素归因假象，worst为下层SHDD/GRB1。

## 5. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z **8.452960793555105e-7/max9.044109272027256e-5**；
  rhw **9.894512096142473e-7/1.1283380397701659e-4**；sparse22/22；regression PASS；
  26 unittest OK。
- **present report-only final**（target PASS后一次；未选参）：
  engine PNG SHA `3c815e40baf55377e1f819b1a5dfd78aba0469201443b9fe4fe3eaafc557b0c8`；
  **RGB MAE0.040956589/255；max_abs128；diff134,452(1.620997%)；
  PSNR47.792456dB；alpha-only0**。
  Round323 0.045024072/1.633427%/47.079318。
- p4-present Round323 final诊断（TRF2修前）：rival22.84%、static UV8 21.14%
  (OVR1≈18.44含underlay，本轮归因HUD边)、HUDmain15.83%、TRF2 9.62%→本轮修、
  ZR01 6.97%、tex1075.53%、sky4.11%、mirror3.45%、start2.83%。下一轮需重跑
  final class看TRF2降后分布。

## 6. 下一步

1. 重跑Round324 final present class诊断。
2. HUD overlay MSAA/glyph/separator边界（4x sample/Vulkan sample locations/D3D rule）。
3. HUD main/mirror快照泛化；slot206 real UV formula；210/209 boundary。
4. 其它小材质trims/sky残余；阶段1/2继续；阶段4整体partial，阶段5关闭。

## 7. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 3290 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 2254 passed
cargo clippy -p nfs4-engine -p nfs4-assets --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round324/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round324/`）：`present_class_report.md`、
`trf2_report.md`、`ovr1_underlay_report.md`、`hud_edge_report.md`、
`hud_mirror_report.md`、`runtime_206_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round324.log`、
`dense_audit_final_tracked.log`、`dense_gate_target_final.log`、
`dense_gate_regression_final.log`、`final_full_run/`。
