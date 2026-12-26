# Round 323 交接：OVR1重复顶点UV、scene point-sampler泄漏、slot206 additive；present MAE 0.045

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。

**用户要求增加自动轮次**：maxGoalRounds已由30上调到**130**（额外100轮），
revision2，仍active/armed；从Round16/130起继续自动推进。HUD main/mirror与
slot206 UV为journal-derived快照/校准，非通用公式，继续partial披露。

## 1. 阶段2：新批次 +59 verified / +25 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch208.rs` | 38 | 6 | 43 |
| `retail_align_batch209.rs` | 21 | 19 | 41 |

- 已并84行到`docs/FUNCTION_ALIGNMENT.md`，inventory
  **3230 verified / 2388 untouched / 751 out_of_scope**（总6369），
  `missing_ledger_names=[]`；纯partial **466**；本轮新模块84个数值测试。
- `cargo test --workspace` **2212 passed / 0 failed**；engine/assets/gfx
  `clippy --no-deps`无hard error。

## 2. OVR1重复FRD顶点索引UV first-occurrence

- Round322 final诊断：rival51.14%、static UV8 19.92%（OVR1≈18.5含HUD underlay）、
  HUDmain8.14%、TRF2 4.96%、mirror1.78%、sky2.12%、tex1072.84%等。
- OVR1低幅大面误差原因：static UV表遇重复FRD顶点索引用后一个角；journal重合corner
  都用first occurrence。block133 chunk7 poly71 `v=(155,155,151,152)` texflags0
  →n0/n1都用n0(1,0)；poly77 `v=(168,168,165,164)` texflags16→都用n0(0,0)。
- 修track.rs：uv_n=(0..n).find(|i| poly.v[i]==poly.v[n])；global MAE
  **0.087539→0.080089**，OVR1 12.28%/.081→3.54%/.021；draw1143/1146消失。

## 3. scene point-sampler泄漏（最大杠杆）

- 上一帧HUD留下point sampler，scene flush前从未复位point_filter；retail DRIVER_AUDIT
  两scene sampler都linear（state7 filter mode缓存）。
- lib.rs scene batch循环前加 `self.thrash.set_point_filter(false)`（~line4434）：
  global MAE **0.080089→0.045024**；rival209 5.766→1.107、2108.51→3.19，大面积
  scene纹理同降（之前rival residual多数是sampler泄漏，不是颜色公式错）。

## 4. slot206 additive pass：own flat color/alpha + per-triangle UV快照

- journal206：flags&1==0子集1740外，有own flat color/alpha（每槽2色，bright iff
  FCE flags&2，verified1740/1740）；per-triangle UV为1740-entry journal table。
- 改`retail_runtime_layers.rs` RIVAL_206_COLORS/rival_206_uv/mesh206 override；
  lib separate rvx206 upload/draw/dump；新`retail_rival_206_uv_data.rs`。
- draw6456：engine67,76,146 oracle88,97,164；journal206 additive contribution
  21.65,21.65,17.25=diff exact。
- **诚实标注：UV表是journal-derived per-triangle快照，不是通用公式；真实206 UV
  公式仍UNKNOWN→partial**。210/209 part counts差1-2tri仍UNKNOWN。

## 5. TRF2/INF2、HUD mirror camera negative证据

- TRF2 186：仍0.42MAE未修。draw1699 1734个差异像素全bilinear alpha分数边
  (A<.35 986px为主，worst alpha≤.184)；oracle暗叶子engine亮。alpha_test probe/
  mip bias/TRF2 point filter均无效或更差，无可靠阈值公式。
- INF2 114：0.57MAE非INF2错误。94 unique xy UV/RGB/rhw exact；top-class中大量
  alpha=0透明像素归给INF2，worst是下一层SHDD/GRB1，属alpha attenuation归因假象。
- HUD mirror camera：新线索 horizon y104.334px、slope.0027510/px、f*h363.50px·m、
  resid std.00187rhw；h1.25→f290.8/FOV54.1°/pitch−.1976（旧−.03错）。多候选
  (no600cull)both953但labmatch274..471/953、z差.0147-.0275，退化不能定相机；
  hrzMirror仅config reader引用，无mirror camera generation段。**通用mirror camera
  仍未解**，snapshot保持partial。

## 6. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z **8.452960793555105e-7/max9.044109272027256e-5**；
  rhw **9.894512096142473e-7/1.1283380397701659e-4**；sparse22/22；regression PASS；
  26 unittest OK。
- **present report-only final**（target PASS后一次；未选参）：
  engine PNG SHA `b89c25734205b36b687aa04034cf171575524b1621343d5eaf464f513551cf6a`；
  **RGB MAE0.045024072/255；max_abs128；diff135,483(1.633427%)；
  PSNR47.079318dB；alpha-only0**。
  Round322 0.087539/2.247492%/45.442114；仍1.63%像素不同。
- final fullframe coverage union 1.0，sky/scene/hud coverage同前；HUD corrected audit
  1.0；几何未变。

## 7. 下一步

1. 重跑Round323 final present class诊断（旧排序已变）。
2. TRF2 alpha分数边；OVR1剩余3.54%是否还有可证项；INF2不是真实错误。
3. HUD main/mirror快照泛化；206 real UV formula；210/209 boundary。
4. 阶段1/2继续；阶段4整体partial，阶段5关闭。

## 8. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 3230 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 2212 passed
cargo clippy -p nfs4-engine -p nfs4-assets --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round323/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
python tools/memory_recon/hud_round318_audit.py --full-rvx build/recon/agent_round323/final_full_run/fullframe_rvx.tsv --full-textures build/recon/agent_round323/final_full_run/fullframe_rvx.tsv.textures.tsv --out-json build/recon/agent_round323/hud_audit_final.json --out-csv-dir build/recon/agent_round323
```

报告/证据（`build/recon/agent_round323/`）：`present_class_report.md`、
`color_round323_report.md`、`ovr1_trf2_report.md`、`hud_round323_report.md`、
`runtime_206_report.md`、`present_final/present_compare.json`、
`stage4_gate_final_round323.log`、`dense_audit_final_tracked.log`、
`dense_gate_target_final.log`、`dense_gate_regression_final.log`、
`fullframe_audit_final.json`、`hud_audit_final.json`、`final_full_run/`。
