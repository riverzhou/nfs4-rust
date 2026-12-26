# Round 320 交接：tint fixed-point闭合、sky全层100/178、HUD mirror快照、tex125 UV；present MAE 2.45

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。**HUD main与mirror现为journal-derived
编译期快照（数值exact但非通用生成器），必须持续披露，不宣称独立场景泛化完成。**

## 1. 阶段2：新批次 +135 verified / 0 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch200.rs` | 47 | 0 | 47 |
| `retail_align_batch201.rs` | 40 | 0 | 39 |
| `retail_align_batch202.rs` | 48 | 0 | 29 |

- 已并135行到`docs/FUNCTION_ALIGNMENT.md`，inventory
  **2967 verified / 2651 untouched / 751 out_of_scope**（总6369），
  `missing_ledger_names=[]`；纯partial **433**；本轮新模块115个数值测试。
- `cargo test --workspace` **1950 passed / 0 failed**；engine/assets/gfx
  `clippy --no-deps`无hard error。
- **合并事故已修复**：p2-r42旧草稿41行被提前并入；最终以磁盘batch20140函数+
  p2-r42.md40行为准。docs ledger已从HEAD重建再并r41/r42/r43=135行（无重复）；
  旧stale39行未保留；inventory2967/2651。

## 2. rival tint：fixed-point完全闭合，默认Rust实现

- 机器码：`sub_4EE210`16.16乘round-to-nearest：imul后`shl edx,16;shr eax,16;adc eax,edx`
  → `term=(p>>16)+((p>>15)&1)`；S按sub_4EDF60尾部clamp255。Python
  `tint_reconstruct5.py` **7/7槽pixel-exact100%**（meanabs0）。
- 新`crates/nfs4-engine/src/retail_car_tint.rs`：FceTintTables::parse
  (car.fce2080/2084/2148/2212/2276)、rgb_to_hsv/hsv_to_rgb/expand5/
  choose_palette_index/tint_rival_texture（mask+活C12+paintHSV+alpha分档+5bit）。
- lib：Rival.tinted_texture；spawn_car读car.fce tint page0并上传rival{i}:0；
  draw_opponents对tinted_texture用neutral vertex tint避免二次RIVAL_TINTS；
  RIVAL_TINTS仅HUD/fallback；206/216绘制未动。
- Rust端到端vs journal slots209..215：每槽 **0/65536 pixels differ,max ch diff0**。
  fullframe audit现能正确显示slot209..215材质。

## 3. HUD mirror：z=0.2(1−rhw)深度律+journal快照；start alpha-test回归

- journal mirror全部324tris每顶点精确**z=0.2·(1−rhw)**（主scene1−0.8rhw；
  旧engine mirror234draws/9366tris+0.8law+skyfill z0是full z误差唯一来源）。
  相机反推仅15–20tris可靠匹配→完整mirror camera未解。
- 新`tools/memory_recon/gen_retail_hud_mirror.py`→
  `crates/nfs4-engine/src/retail_hud_mirror_data.rs`：journal draws7210..7393
  **184draws/820verts/1020idx/33 shadowtex**（sky42+scene136+tail4+bezel2），
  raw u32 bit-exact+state flags。countdown+main ready时engine跳过旧draw_live_mirror
  （保留fallback）；顺序main→mirror(182 local viewport)→bezel(2 global)→start。
- after full audit：engine hud_tail**415draws/1228tris=journal**；full
  **both6496/eonly0/jonly0/neither26144 agree1.0**；full z mean/max
  **9.64e-10/4.48e-9**、rhw1.52e-9/4.53e-9；mirror render1026/0/0 z1.46e-9；
  depth_on953/953；main仍233/904=journal main+bezel+start。
- **start回归**：R319 `draw_retail_hud_main`把alpha test从R318 set7,.35改0,0→半透明
  边缘变亮；恢复`set_alpha_test(7,foliage_alpha_ref)`+显式`set_point_filter(false)`。
  fog0保持（journal key21=0正确）。present class start误差6.68%/MAE18.83→
  4.04%/3.72，仍未完全回到R3182.11%/9.29。
- 性质：mirror快照不是camera重画/通用mirror→partial；旧draw_live_mirror fallback。

## 4. sky全层：panorama/upper/lower独立模型+精确z bit公式

- 统一模型（sub_4CB1B0/4CA730/4CA9F0/4CA930）：水平前向1200墙面、raw right反投、
  共享17列`x_i=-1939.1074+i*471.19565`。
  - upper(15/23)：底y0/top y1300；quad TL=(x_{i+1},1300) TR=(x_{i+2},1300)
    BR=(x_{i+1},0) BL=(x_i,0)；palette v=(i+5)%16，TL=TR=palette0=0xA0A0C8、
    BR=palette[2+v]、BL=palette[1+v]；THRASH先T2后T1。
  - lower(16/25)：top y0/bottom−1200同列、全色0xFF667573。
  - panorama(10/18)：top y250/bottom−80，TL=(x_i−4.7117,250) TR=(x_{i+1},250)
    BR=(x_{i+1},−80) BL=(x_i,−80)；i0..7 texture(i+5)%8=HDC5,6,7,0..4→
    slot202,203,204,197..201；UV0..1/白顶点色。SKY.QFS HDC0..7无条件加载。
  - THRASH outcode/clip/UV perspective/color screen-linear；旧近似全no-op。
- **精确z**：journal sky z=`f32(f32(1.0−rhw)+f32(0.2)*rhw)`，432非draw0顶点bit-exact；
  旧`1−.8rhw`在55点差1ULP。cloud/strip均改用。
- after sky **100draws/178tris/10槽=journal**；per-draw vertex集合mismatch0；max x.00244px/
  y.00855px/rhw5.54e-9/color8bit0/panoUV5e-6；coverage各层symdiff0。
   sky z mean**3.82e-9/max5.37e-8**、rhw1.36e-9/5.13e-9；top-by-z材质
  **32630/32640=99.9694%**（余10点<1e-8 z tie clipped fan对角线）。
- R319 slot205偏亮MAE16.98根因不是CLDD/blend/fog：additive叠在旧近似upper背景；替换
  upper/lower/pano exact后sky class MAE**12.346→0.05549**，signed+13.22/+13.07/+10.40→
  +.0095/+.0088/+.0433（sky仅余总误差.36%）。

## 5. tex125 OVR4错误UV修复；其它static UV待办

- tex125=FSH81 OVR4 64×64，shadow=FSH逐字节；alpha全255/顶点色/tint/fog/blend正常。
  根因：`emit_polygon`默认world-planar UV巨大值，state13 clamp→边缘暗texel，
  engine均值较oracle B−55。
- 正确UV：base n0..3=(0,0),(0,1),(1,1),(1,0)；texflags&0x10则v=1−v（12→base，20→V翻转）；
  改track.rs OVR4分支。OVR4 top2256点vclass3 **1649/1649 uv+color exact**（修前0）；
  12/16 tri直接匹配，余4边缘clip。
- 附带发现：OVR1/GRB1/SHDD/SN5A/INF2/GRC1/RN01/RN03等static材质也有world-planar_uv
  与journal局部UV不符（未修，下一候选）。

## 6. 最终门禁/present/fullframe

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z **8.452960793555105e-7/max9.044109272027256e-5**；
  rhw **9.894512096142473e-7/1.1283380397701659e-4**；sparse22/22；regression PASS；
  26 unittest OK。
- **present report-only final after**（target PASS后一次；未选参）：
  engine PNG SHA `6b147092502f340a18a486dd5c38fb5b4fc0158007fc5a48daef506bc422326d`；
  **RGB MAE2.454820883/255；max_abs235；diff3,611,574(43.542318%)；
  PSNR28.550007dB；alpha-only0**。
  Round319 7.529816/60.293162%/22.768743→大幅改善；仍43.5%像素不同。
- final fullframe：groups sky178/100/10 slots、scene23884/176、hud_tail1228/415；
  sky z3.82e-9/max5.37e-8；scene z1.136e-6/max.0034456；HUD corrected audit
  full6496/0/0/26144 agree1.0 z9.64e-10；`rvx_fullframe_audit.py`仍缺HUD +480，
  HUD用`hud_round318_audit.py`。
- p4-present Round319诊断剩余份额：tex125 28.44%、slot205 13.36%、panorama12.70%、
  mirror10.52%、start6.68%、rival4.48%、TRB3.57%、HUDmain2.02%；本轮前三类+mirror+
  start部分+rival均大幅下降。下一轮按新present重新分class。

## 7. 下一步

1. 其它static材质UV（OVR1/SHDD/GRB1/SN5A/INF2/GRC1/RN01/RN03）vclass3 UV+color对齐。
2. HUD start剩余误差（alpha test恢复后仍4.04%/3.72 vs R3182.11/9.29）查sampler/blend/UV。
3. HUD main/mirror快照泛化或真反编译生成器；不能宣称独立场景全过。
4. 新一轮present class诊断剩余43.5%区域。
5. 阶段1/2继续；阶段4整体partial，阶段5关闭。

## 8. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 2967 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 1950 passed
cargo clippy -p nfs4-engine -p nfs4-assets --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round320/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
python tools/memory_recon/rvx_fullframe_audit.py --legacy-rvx build/recon/agent_round308/rvx_stage4_clipped_rhw.tsv --full-rvx build/recon/agent_round320/final_full_run/fullframe_rvx.tsv --full-textures build/recon/agent_round320/final_full_run/fullframe_rvx.tsv.textures.tsv --out-json build/recon/agent_round320/fullframe_audit_final.json --out-slots-csv build/recon/agent_round320/journal_slots_final.csv
python tools/memory_recon/hud_round318_audit.py --full-rvx build/recon/agent_round320/final_full_run/fullframe_rvx.tsv --full-textures build/recon/agent_round320/final_full_run/fullframe_rvx.tsv.textures.tsv --out-json build/recon/agent_round320/hud_audit_final.json --out-csv-dir build/recon/agent_round320
```

报告/证据（`build/recon/agent_round320/`）：
`runtime_tint_impl_round320_report.md`、`tint_reconstruct5.py`、
`hud_round320_report.md`、`sky_round320_report.md`、`sky_round320_audit.py/json`、
`tex125_report.md`、`present_class_report.md`、`present_final/present_compare.json`、
`stage4_gate_final_round320.log`、`dense_audit_final_tracked.log`、
`dense_gate_target_final.log`、`dense_gate_regression_final.log`、
`fullframe_audit_final.json`、`hud_audit_final.json`、`final_full_run/`。
