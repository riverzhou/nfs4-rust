# Round 322 交接：rival FCE顶点色公式、draw-order修tex1/7、HUD mirror texture address；present MAE 0.0875

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。HUD main/mirror仍journal-derived
编译快照，泛化未做，不宣称独立场景全过。

## 1. 阶段2：新批次 +75 verified / +5 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch206.rs` | 38 | 2 | 40 |
| `retail_align_batch207.rs` | 37 | 3 | 38 |

- 已并80行到`docs/FUNCTION_ALIGNMENT.md`，inventory
  **3171 verified / 2447 untouched / 751 out_of_scope**（总6369），
  `missing_ledger_names=[]`；纯partial **441**；本轮新模块78个数值测试。
- `cargo test --workspace` **2128 passed / 0 failed**；engine/assets/gfx
  `clippy --no-deps`无hard error。
- batch207测试名含禁令词`drift`已改`slide`（ledger+代码一致）；policy通过。

## 2. rival FCE顶点色/lighting：per-slot线性Lambert，alpha/flags，plate色

- journal rival main每顶点色=FCE法线per-slot线性Lambert：
  `round(a_slot + b_slot*max(dot(R_slot*fce.normal, sun),0))`；LP per-slot拟合a/b
  （例slot209 a≈20.50/22.50/64.50、b≈108.98/116.99/189.99；R per slot）。
- 特殊part：`:ODL` unlit white(Ace)；`:OH`(仅209/210)同a/b但own local light dir
  D209=[.03936,.74239,−.66818]、D210=[.45837,.74671,−.48714]。
  alpha=63 iff rival_index<5 && FCE tri flags&8 else255（209..213 flags全部匹配，
  214/215 always255）。slot216 plate色per rival：
  [ff414683,ff414683,ff6e73a7,ff9ca5eb,ffa0a9ef,ff9aa2e4,ff414683]。
- 代码：`retail_runtime_layers.rs`常数/`rival_vertex_color`/`build_rival_mesh(rival_index)`；
  lib传rival i、rival跳过generic relight/re-tint，plate color。
- 映射数值：3515 rival main tris ordered UV+edge匹配；预测色3484 exact/31≤1；
  alpha3515/3515 exact。top-25401 rival abs131/127/86→**.074/.081/.118**；
  all abs1.144/1.120/.750→**.0033/.0111/.0029** signed≈0/.007/−.001；dense PASS。

## 3. draw order：ZR01必须先于slot1/slot7 markings（tex1 25.64%→.76%）

- P4-present Round321 final诊断：rival48.18%、tex1 25.64%、HUD main8.80%、
  mirror7.18%、tex7 4.28%等。
- tex1/tep7逐顶点色/UV/rhw/FNV与journal已exact，仍大差因**绘制顺序**：journal
  ZR01(1176..1189)→slot1/slot7(1190..1211)；engine原slot1→slot7→ZR01。
  slot1/7 key106=0(ZWRITE off)，后画ZR01覆盖标线alpha-blended颜色。
- 修`lib.rs load_track`：把marks的tr:151 ZR01 road batch移到slot1/slot7 markings前
  （约line5624）。
- 结果：slot1/tex1 MAE9.068→**.033**(share25.64→.76%)；slot7/tex7 3.217→**.016**
  (4.28→.17%)；tex11 .529→.021；像素例(1608,1200) engine[27,27,46]→[60,59,30]=oracle。
  TRB1..4已~.02MAE（逐顶点色差0/UV≤3e-7/rhw~1e-9/FNV exact；不加global winding，
  反相TRB被更近正面挡住top counts104/92/88/84不变）。TRF2 186仍.421MAE
  （97.77% exact，余2.23%轮廓alpha边，未修）。

## 4. HUD mirror texture address (key13)；HUD自身余项很小

- journal mirror184draws中95 key13=1(REPEAT)、89 key13=0(CLAMP)；Round320/321
  snapshot循环从未设置TEXTURE_ADDRESS（全部mainHUD0）。top mirror7357/7355/7356
  (slot192 ZR01 v3.99..2.62)、7317/7316(slot158 v3.99..2.80)本应wrap但clamp边缘。
- 修：generator state_flags bit4=key13==1；`draw_retail_hud_mirror`逐draw
  set_state(TEXTURE_ADDRESS, flags&16?1:0)；测试repeat_addr=95。
- 结果：mirror误差6.49→**.232%**/MAE1.67→.0502；depth_on .202%/.0473；
  depth_off .030%/.0867；start .194%/.0488；bezel0。hud_main9.453%/.4704绝对未变。
- hud_main余项主因：scene误差透过半透明panel **draw7177**（无纹理大panel内部alpha95）：
  final error=.6275×背景误差；不透明边MAE.005证明blend/state正确。剔除7177后HUDmain
  share1.803%、再剔7179→1.198%、再剔6989→.899%；排除glyph后余.601%/MAE.0427。
  纹理核对：220非None snapshot textured draws engine handle FNV==journal shadow slot FNV
  0 mismatch；loader PNG RGBA8无预乘/翻转；195 None用1×1白纹理。
- **main/mirror仍journal-derived编译快照，仅countdown用，泛化未做→partial**。

## 5. 其它 negative证据

- p4-runtime-slot：206真UV仍UNKNOWN（per-triangle permute0/204；反射/环境球面/
  半向量均更差）；210/209 part差仍UNKNOWN；无源码改动保持206 flags&1 subset。

## 6. 最终门禁/present/fullframe

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z **8.452960793555105e-7/max9.044109272027256e-5**；
  rhw **9.894512096142473e-7/1.1283380397701659e-4**；sparse22/22；regression PASS；
  26 unittest OK。
- **present report-only final**（target PASS后一次；未选参）：
  engine PNG SHA `36ee1690ad937f723ba67b0f30e4218745a00ca6c1e62e5725d5b9dd807f803e`；
  **RGB MAE0.087539183/255；max_abs128；diff186,416(2.247492%)；
  PSNR45.442114dB；alpha-only0**。
  Round321 0.72156889/5.626254%/32.060028。仍2.25%像素不同。
- final fullframe：same geometry groups sky178/100/10槽、scene19880/176、
  hud_tail1228/415；sky z3.82e-9；scene coverage1.0 z1.136e-6/max.0034456；
  HUD corrected audit full6496/0/0/26144 agree1.0 z9.64e-10。
- P4-present Round321 final诊断（修前）：rival48.18%、tex1 25.64%、HUDmain8.80%
  (draw7177 7.12%)、mirror7.18%、tex7 4.28%、static UV residual2.47%、tex11 1.27%、
  TRF2 .60%；本轮修rival/tex1/tex7/HUD mirror addr后final 2.2475%。
  下一轮需重跑final present class看剩余2.25%集中处。

## 7. 下一步

1. 重跑Round322 final present class诊断（旧排序已变）。
2. TRF2 186轮廓alpha边（2.23%像素）；HUD main透明panel透出的scene误差；OVR1/INF2尾部。
3. HUD main/mirror快照泛化；206真UV仍UNKNOWN。
4. 阶段1/2继续；阶段4整体partial，阶段5关闭。

## 8. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 3171 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 2128 passed
cargo clippy -p nfs4-engine -p nfs4-assets --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round322/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
python tools/memory_recon/hud_round318_audit.py --full-rvx build/recon/agent_round322/final_full_run/fullframe_rvx.tsv --full-textures build/recon/agent_round322/final_full_run/fullframe_rvx.tsv.textures.tsv --out-json build/recon/agent_round322/hud_audit_final.json --out-csv-dir build/recon/agent_round322
```

报告/证据（`build/recon/agent_round322/`）：`fce_vertex_color_report.md`、
`fce_vertex_color_summary.json`、`rival_formula_validation.json`、`hud_round322_report.md`、
`trb_tex1_report.md`、`runtime_206_report.md`、`present_class_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round322.log`、
`dense_audit_final_tracked.log`、`dense_gate_target_final.log`、
`dense_gate_regression_final.log`、`fullframe_audit_final.json`、`hud_audit_final.json`、
`final_full_run/`。
