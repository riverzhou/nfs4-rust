# Round 317 交接：全帧口径纠正（legacy scene-only PASS≠全帧）；颜色数值修复；present大差异分解

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段1/2/4仍 **partial**，
阶段3强制，阶段5 **未开始**。present class/region与after-color报告都是target PASS后的
**report-only诊断**，未用其选参数/shader/gamma；阶段5参考图未读。

## 0. 最重要口径纠正

Round316 `check_stage4_dense.sh --mode target PASS` 只证明 **scene-only legacy
batch dump 对 journal scene100..6988 interior 240×136**。**不是全帧数据级完成**：
legacy RVX dump 不含 sky/HUD，且不应用 actual draw loop culling。Round317新增全帧
recorder/audit发现SKY/HUD及actual scene draw-set仍未闭环。

## 1. 全帧数值审计（p4-fullframe）

- journal全帧 **7404 draws/25404 verts/9900 tris**：
  - sky 0..99=100draws/178tris/10slots，coverage32640(100%)
  - scene 100..6988=6889draws/8494tris/63slots，coverage25401
  - hud_tail 6989..7403=415draws/1228tris，coverage6496
- legacy `NFS4_RVX_DUMP/CLIPPED`只遍历self.scene.batches(+rivals)，**不含sky/HUD**；
  actual render前无条件dump所有batches，不应用backdrop/cull。
  对journal all draws全屏240×136：**both25401/eonly0/journal_only7239/neither0,
  agreement .778216912**；缺 top带1920+interior3399+bottom带1920=7239。
- **legacy也不等于actual scene draw set**：actual group vs journal
  **both25195/eonly5/journal_only206/neither7234, agreement .993536**。
  jonly206全是 **TRB1..4**（57/50/57/42）——actual loop `dist<200 && is_backdrop`
  跳过TRB/TRF但legacy dump包含；eonly5为white/none。
- 新增 **`NFS4_FULL_RVX_DUMP=<path>`** env-gated actual THRASH draw-boundary
  recorder（`crates/nfs4-gfx/src/thrash.rs` + lib.rs sky/scene/hud_tail标记；
  写`<path>.textures.tsv` FNV映射；不改legacy TSV/gate）。新
  `tools/memory_recon/rvx_fullframe_audit.py`按row viewport平移裁剪/过滤
  negative-rhw（排除live mirror局部分屏）。
- 真实4K countdown actual engine **3490 draws/40114 raw tris**=sky44/88、
  scene166/24480、hud_tail3280/15546；in-view clipped33256 tris（sky88/
  scene23843/hud_tail9325）。全帧union coverage32640=1.0 **只是覆盖union，不是语义PASS**：
  - sky：engine44draws全depth_test0,z0,rhw1、2槽 vs journal100draws/178tris/10槽、
    internal z≈.999；z diff mean/max .881575/.999397（depth_test0层不能直接比z）。
  - scene actual group z mean/max 7.565e-5/.025031、rhw9.456e-5/.031288；
    TRB gap206、white5。
  - hud_tail actual both5634/eonly1651/jonly862/neither24493，agreement **.923008578**；
    engine in-view3154 draws/9325tris比journal415/1228多3–6×，含live mirror；
    z mean/max .028428/.199840。
  - top材质也不匹配：`tex#115_32x32…` vs journal SHDD、`tex#82_64x64…` vs OVR4；
    sky engine主要white/none+tex#226 vs journal white/none24554+slot2058074；
    HUD atlas句柄对不上slot219等。

报告：`build/recon/agent_round317/fullframe_audit_report.md`（P0–P4优先级）；
产物`fullframe_audit.json`、`journal_slots.csv`、`full_run/fullframe_rvx.tsv(.textures.tsv)`。

## 2. 颜色数值审计与修复（p4-color-audit，基于SPIR-V/内存）

- 零售fragment只有`finalColor=fragColor*texColor`，无CPU lighting/normal/tint
  （shader.frag.spvasm:348-350）。旧默认lighting=true且HILLS起跑格被
  `inside_tunnel()`误判（相机距最近“屋顶”水平2.1m/dy4.6m；生成arc4908m误判
  tunnel range4897..4952m）。
- top点lighting on/off均值1.435/1.437/1.167；静态FRD14308点1.762/1.765/1.292。
  journal顶点色与lighting-off FRD shading精确一致（GRB1 534/537、SHDD214/216、
  SN05 234/234等）。旧`batch_tint` hardcoded tint 3319/25401 top≠1
  （SHDD3009点×.75、RN01 123点×1.90；journal全部tint=[1,1,1,1]）。
- 修复：
  - `RenderConfig::default().lighting=false`；`Engine::new`默认lighting_enabled=false；
  - `batch_tint`默认identity，旧tints仅`NFS4_LEGACY_MATERIAL_TINT` opt-in；
  - `thrash.wgsl` colour-key black `&&`→**OR**（SPIR-V OpPhi链）；恢复specular后
    `a<.005 && r+g+b<.005 → discard`（旧Fix-041错删）。
- 修后trace24480/24480 scene三角顶点色与lighting-off/unlit trace相同，tint全
  [1,1,1,1]。静态FRD top点 engine−journal signed mean **+59.8/+62.5/+42.3→
  +.82/+.80/+.94**；平均绝对差64.0/66.4/60.6→1.31/1.32/1.34。
- 新单测2个；`cargo test --workspace` **1591 passed/0 failed**；dense target PASS。

## 3. Present report-only（after color fix）与class/region分解

- 修复后报告：RGB **MAE 38.195386968/255**（前41.665645737）、diff
  **7,816,316 (94.236063%)**（前95.181677%）、PSNR **13.178819dB**（前12.981645）、
  max255、alpha两图均全255且diff0。相对改善但仍巨大差异；数字未用于选参数。
- 全局signed E−O R+31.59/G+32.81/B+18.59，luma+31.52但class/材料方向不同，
  单一全局affine/gamma R²仅.257-.348。
- scene：64.32%px/62.41%总误差/MAE40.43，signed+42.79/+43.92/+21.76；最大份额且整体偏亮。
  - **slot192/ZR01**占23.95%全帧px、**36.41%总误差**、MAE63.33、signed+72.3/+70.6/+47.0；
    engine均值[102.9,103.4,106.2] vs oracle[30.5,32.8,59.3]；draw1177单独20.38%、
    1177+1176=29.72%。
  - 最大未闭环项：procedural **ZR01/MARK1/MARK7顶点色engine白**，journal均值
    [72.6,77.9,139.5]/[83.9,89.5,152.6]/[65.7,70.7,131.7]；不是NaN，是D3DCOLOR
    位模式误读为f32（0xFFB1BBFF/0xFF414683等合法alpha255色）。
  - rival car221 top点颜色仍不匹配。
- sky：15.89%px/20.10%误差/MAE52.69，luma p10/p90=−56.8/+155.9双向。
  **top strip y0..120**：5.56%面积→11.28%总误差、MAE84.61；sky192,078px全top draw0，
  oracle唯一RGB(0,0,1)，engine亮天空均值[151.45,152.62,188.22]、MAE163.76，
  单独9.10%总误差→顶部黑带/clear/clip处理不对称；底部y2040..2160 sky同黑但
  engine MAE.13。内部y120..2040 sky偏暗signed−25.2/−22.5/−22.7、MAE49.11。
- HUD：19.78%px/17.49%误差/MAE36.84，不是整体缺失而是字形/图标/纹理/位置双向差；
  engine HUD atlas/文字/镜像与journal不是同一套。

报告：`build/recon/agent_round317/present_class_report.md`（stats/json/csv）及
`color_audit_report.md`、`color_audit_summary.json`、`color_state_checks.json`。

## 4. 其它

- tint/206UV本轮再追：alpha255彩色464像素与C4-C3 rounding仍UNKNOWN，未接近似参数；
  206UV/210-209歧义无新证据。见`runtime_tint_report.md`。
- 阶段2：batch191 40verified/5partial(45),192 19/26(45),193 26/20(46) →
  **+85 verified/+51 partial**；inventory **2593 verified /3025 untouched/
  751 out_of_scope**；纯partial383；`cargo test --workspace` **1591 passed**；
  本轮新模块87个数值测试。
- 新tracked工具候选：`tools/memory_recon/analyze_present_classes.py`、
  `tools/memory_recon/color_audit.py`、`tools/memory_recon/rvx_fullframe_audit.py`。

## 5. 下一步（P0–P4，只用数值）

1. P0口径：scene-only legacy target PASS≠全帧PASS；`check_stage4_dense.sh`/docs已注明。
2. P1修actual scene draw-set：TRB1..4 206 legacy-only（能否按journal观测画？条件不是
   盲调阈值）、white/none5 actual-only；目标actual scene同口径覆盖/材质/z/rhw。
3. P2 sky按journal sky plan/反编译数值：顶部黑带draw0、197..204 panorama、slot205
   云/远景58draws、无纹理渐变；depth_test0层不直接比z。
4. P3 HUD/mirror按journal hud plan/反编译状态对齐：slot0/slot219/slot21、文字/表盘/
   起跑灯等；修engine HUD多3–6×结构及深度/状态。
5. P4颜色继续：ZR01/MARK1/7顶点色来源、rival tint未闭环、top strip sky/clip；
   不能用present差分调参数。阶段4整体partial，阶段5继续关闭。

## 6. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 2593 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 1591 passed
cargo clippy -p nfs4-engine -p nfs4-assets --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # scene-only legacy PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round317/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
python tools/memory_recon/rvx_fullframe_audit.py
```

关键证据（`build/recon/agent_round317/`）：
`fullframe_audit_report.md`、`present_class_report.md`、`color_audit_report.md`、
`runtime_tint_report.md`、`stage4_gate_final_round317.log`、
`dense_audit_final_tracked.log`、`dense_gate_target_final.log`、
`dense_gate_regression_final.log`、`present_compare_wrapper_final.log`。
