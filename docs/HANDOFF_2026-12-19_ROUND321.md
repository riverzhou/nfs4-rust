# Round 321 交接：static UV通用texflags表、HUD fog/UV精度、rival206/216/parts；present MAE 0.722

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。HUD main/mirror仍为journal-derived
编译快照，泛化未做，不能宣称独立场景全过。

## 1. 阶段2：新批次 +129 verified / +3 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch203.rs` | 41 | 3 | 42 |
| `retail_align_batch204.rs` | 42 | 0 | 30 |
| `retail_align_batch205.rs` | 46 | 0 | 25 |

- 已并132行到`docs/FUNCTION_ALIGNMENT.md`，inventory
  **3096 verified / 2522 untouched / 751 out_of_scope**（总6369），
  `missing_ledger_names=[]`；纯partial **436**；本轮新模块97个数值测试。
- `cargo test --workspace` **2049 passed / 0 failed**；engine/assets/gfx
  `clippy --no-deps`无hard error。

## 2. static UV通用规则：`poly.texflags & 0x3C` 9种表

- P4-present Round320：8个static槽（OVR1/SHDD/GRB1/SN5A/INF2/GRC1/RN01/RN03）
  占42.44%总误差、25.42%px、MAE4.10，绝对值R319→R320未变；根因同OVR4：D3D RM
  使用FRD polygon local UV，不是world-planar。
- 从journal world corner ↔ TR.FRD polygon vertex n + texflags：**8280/8280 matched
  nondegenerate journal scene tris exact预测UV，0 bad**。UV表 n0..n3：
  ```
  0x00 (1,0)(0,0)(0,1)(1,1)   0x04 (1,1)(1,0)(0,0)(0,1)
  0x08 (0,1)(1,1)(1,0)(0,0)   0x0C (0,0)(0,1)(1,1)(1,0)
  0x10 (0,0)(1,0)(1,1)(0,1)   0x14 (0,1)(0,0)(1,0)(1,1)
  0x1C (1,0)(1,1)(0,1)(0,0)   0x20 (1,1)(0,1)(0,0)(1,0)
  0x30 (0,1)(1,1)(1,0)(0,0)
  ```
- `crates/nfs4-assets/src/track.rs::frd_static_local_uv`接入emit_polygon；OVR4/TRE/
  TRF special保留（同family）。top vclass3 same-tri UV bad **1512/2160(31材质)→
  17/2160(3材质退化)**：GRB1 480,SHDD174,SN5A129,INF2 126,GRC1 93,RN01 72,RN03 69,
  OVR1 64/66,GRD1 57,CAS4 33,TRB1-4 93,SN05 18,FNC1 15,FLG3 12,RN25 12全0；
  余17=STRF12重复坐标+OVR1 2重合+MARK11 3旧custom。
- report-only present after static UV：MAE2.4548→0.99305/PSNR30.5966/diff15.6684%。

## 3. HUD fog残留 + start UV精度（更正R320 alpha-test归因）

- snapshot只写`thrash.state.fog`未调用`renderer.set_fog`：scene pass exp fog残留作用于
  mirror skyfill/start。journal 7215..7217 key21=0，但rhw≈.0008→fog坐标1/rhw≈1250
  →exp(-density*d)≈0→变fog色(150,150,200)。实测7217 engine mean(149,149,199)
  vs oracle(195,195,133)，signed−46/−46/+66。
- 修：draw_retail_hud_main开头`set_fog(0,…)`；mirror每draw key21=0→set_fog0；
  key21=1→`set_fog(2,1/key14,0,1000,[150,150,200]/255)`；generator给mirror DRAWS
  第7列key14 density divisor(255/765)。
- start UV f32精确0.703125/0.94921875/0.1171875/0.12890625/0.24609375；
  修前u72/v96顶点错，修后**36/36 start tris x(+480)/y/u/v/color/spec exact**。
- **更正R320 alpha-test归因**：shader alpha test由`state.alpha_test`(flags&2)门控，
  `set_alpha_test`只写renderer uniform不置state flag；journal无key7测试；point filter
  默认linear。真实根因是fog残留+UV精度。R320 start3.61已比R3189.29低。
- report-only after：**start MAE3.61→0.05/err0.16%**（R31918.83）；**mirror depth_off
  MAE52.33→0.09/err0.02%**；mirror整体6.37→1.67/err6.49%；hud_main .47。
  full hud_tail coverage1.0、z9.64e-10/4.48e-9、rhw1.52e-9/4.53e-9保持；415/1228=journal。

## 4. rival：206 subset/216 UV/part overdraw；vertex color UNKNOWN

- p4-present Round320：rival误差由R319 MAE50.82增至61.90、signed+72/+66/+40、16.73%
  （0.66%px），top tile r4c10 9.63%总误差来自rival。根因**不是tint纹理**：Rust tint
  已0/65536 exact；engine rival顶点色全0xFFFFFFFF，journal逐顶点变色暗色：meanRGB
  209(66,70,139)、210(75,80,159)、214(164,149,180)，near alpha63；draw tint全1。
  texture×white→变亮。FCE vertex color/lighting反编译未找到，**未用近似猜参数**。
- **206 subset已解**：journal206=main selected tris中`FCE polygonFlags&1==0`；
  7槽204/268/312/278/259/183/236合**1740=engine dump206行1740**（旧all-main约2706；
  213正确312，旧Round313 302笔误）。`build_rival_mesh`→(mesh,mesh206,keep206)；
  draw206/dump206实际indices子集。**206真UV仍UNKNOWN**。
- **216 UV**：7 quad，cells Ace(.5,0),Bogey(0,.25),Scream(.5,.25),Bully(0,.5),
  Gotcha(.5,.5),Sleepy(0,.75),Wild1(.5,.75)；旧i/2*.25奇数错band→`(i+1)/2*.25`。
- **part规则**：旧near all-four overdraw266tris(Scream+65/Bully+99/Gotcha+88/Bogey+14)。
  `RIVAL_EXTRA_PARTS`: Ace OC+OH+OD+ODL、Bogey OC+OH+OD、Scream/Bully/Gotcha OC、
  Sleepy/Wild1无；main counts209589(journal590),210475(477),其余5槽exact；dense仍0 mismatch。

## 5. 最终门禁/present/fullframe

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z **8.452960793555105e-7/max9.044109272027256e-5**；
  rhw **9.894512096142473e-7/1.1283380397701659e-4**；sparse22/22；regression PASS；
  26 unittest OK。
- **present report-only final**（target PASS后一次；未选参）：
  engine PNG SHA `de3e606428619db7b09b5a68cd7fb29c7b679ed858ae69c7e50b3088dacdc0a7`；
  **RGB MAE0.721568890/255；max_abs225；diff466,664(5.626254%)；PSNR32.060028dB；
  alpha-only0**。Round320 2.454821/43.542318%/28.550007。仍5.63%像素不同。
- final fullframe：groups sky178/100/10槽、scene19877/176、hud_tail1228/415；
  sky z3.82e-9/max5.37e-8；scene coverage1.0 z1.136e-6/max.0034456；HUD corrected
  audit full6496/0/0/26144 agree1.0 z9.64e-10。`rvx_fullframe_audit.py`仍缺HUD +480，
  HUD用`hud_round318_audit.py`。
- p4-present Round320修前诊断（build/recon/agent_round321/present_class_report.md）：
  static UV8槽42.44%→修；rival16.73%→vertex color UNKNOWN；TRB9.94%；mirror8.03%→修
  大部分；tex1 7.68%；HUDmain6.12%；start4.04%→修到.16%；TRF2 1.62%；sky/tex125≈0。
  下一轮需重跑final present诊断看剩5.63%集中处。

## 6. 下一步

1. rival vertex color/lighting（已确认journal暗色顶点色，当前最大已知余项）。
2. TRB1..4颜色/UV按FRD对象数值核对（9.94% share之前）；tex1未定名槽7.68%。
3. HUD main/mirror快照泛化；206真UV。
4. 新final present class诊断（本轮final未重新分解）。
5. 阶段4整体partial，阶段5关闭。

## 7. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 3096 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 2049 passed
cargo clippy -p nfs4-engine -p nfs4-assets --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round321/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
python tools/memory_recon/hud_round318_audit.py --full-rvx build/recon/agent_round321/final_full_run/fullframe_rvx.tsv --full-textures build/recon/agent_round321/final_full_run/fullframe_rvx.tsv.textures.tsv --out-json build/recon/agent_round321/hud_audit_final.json --out-csv-dir build/recon/agent_round321
```

报告/证据（`build/recon/agent_round321/`）：
`static_uv_report.md`、`top_uv_summary.json`、`top_uv_before_after_by_material.csv`、
`hud_round321_report.md`、`runtime_206_report.md`、`present_class_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round321.log`、
`dense_audit_final_tracked.log`、`dense_gate_target_final.log`、
`dense_gate_regression_final.log`、`fullframe_audit_final.json`、`hud_audit_final.json`、
`final_full_run/`。
