# Round 318 交接：actual scene修复、sky黑带、FRD顶点色、HUD视口/起跑灯；present MAE 38.2→11.74

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（legacy scene target PASS、actual scene覆盖1.0，但sky/HUD/颜色/画面仍缺口），
阶段1/2 partial，阶段3强制，阶段5 **未开始**。全程无参考图/MAE/SSIM调参；
present after修复仅target PASS后report-only记录。本轮未读阶段5参考图。

## 1. 阶段2：新批次 +110 verified / +34 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch194.rs` | 37 | 13 | 21 |
| `retail_align_batch195.rs` | 28 | 18 | 45 |
| `retail_align_batch196.rs` | 45 | 3 | 25 |

- 已并144行到`docs/FUNCTION_ALIGNMENT.md`，inventory
  **2703 verified / 2915 untouched / 751 out_of_scope**（总6369），
  `missing_ledger_names=[]`；纯partial **417**；本轮新模块91个数值测试。
- `cargo test --workspace`：**1689 passed / 0 failed**；engine/assets与gfx
  `clippy --no-deps`无hard error。

## 2. actual scene draw-set修复（p4-fullframe）

- journal TRB1..4=slots179..182(FSH138..141)，draws1638..1697，23draws/45tris，
  z.977489..99406，普通scene states58..62(depth_test1/zwrite1/fog1/key1040)。
  engine legacy含clipped行的11个TRB batches全被无journal依据的
  `dist<200 && is_backdrop` 跳掉（距离8.3..153m；89f6a0b截图启发式）。
  **删除自动dist<200&&is_backdrop跳过**，保留NFS4_NO_BACKDROP诊断；TRB1..4现进入
  actual top pair：TRB4 104、TRB1 92、TRB3 88、TRB2 84。
- white/none5 actual-only全部来自draw_tunnel_lights() scene draw183(None纹理652tris/
  326quads)；journal scene无None-tri。5点(1864/1880/2424/2440/2456,675)只由q322/323
  lamp pair161覆盖(color0xFFFF4020)。已默认关闭，仅`NFS4_TUNNEL_LIGHTS=1` opt-in。
- 真实4K full audit after：**actual scene both25401/eonly0/jonly0/neither7239
  agreement1.0**；z mean1.186893e-6/max.003445605；rhw1.485044e-6/.004307007；
  actual scene raw176draws/23885tris（in-view23888）。仍剩少数non-coverage材质handle
  命名/5点z max.0034456未闭环，需FRD exact FNV变体映射。

## 3. sky：draw0上下黑条+裁剪，top/bottom strip数值闭环

- journal draw0=16verts/24idx/8tris(4退化)，有效= **top y0..120+bottom y2040..2160
  黑条**，颜色0xFF000000，z0/rhw1，depth_test0/zwrite1，exp fog1/255+env fog；
  不是全屏黑quad。其余sky draws1..99顶点全在y[120,2040]。
- 旧engine44draws直接画y[0,2160]；无draw0黑条且14亮渐变覆盖top strip。
- 实现`sky::retail_sky_backdrop()`（16v/24i/8tri exact）+
  `sky::clip_sky_band([120,2040])`；draw0用exp fog1/255+env fog；lower band sky3/fog1/765；
  未启用journal overlay；新增2 tests。after engine sky41draws/88tris、textures none72+tex22616；
  top/bottom1920 grid点只由draw0覆盖；非draw0 y∈[120,2040]。
- 仍缺：slot205云58draws/104tris(UV repeat/alpha114..175)、197..204 panorama18tris、
  untextured upper15draws/23tris palette、lower16draws/25tris几何；engine内部sky近似/槽不同。
  report-only：sky class MAE52.69→28.91，top strip MAE84.61→15.96。

## 4. 顶点色真实来源：FRD block.shading + clip color屏幕线性

- journal clean顶点色=同位置FRD `block.shading`原u32：ZR01 **633/633** 精确
  (pos mean4.10e-5m/max.00149m；240唯一顶点属raw147 chunk4；156/160 ZR01 draw唯一匹配
  raw147 quad，余4为clip)；MARK1 **646/646**、MARK7 **324/324**精确（chunk6 lane polys
  texture&0x800）。MARK11独立0x6FFFFFFF不变。旧“ZR01色NaN/0x7fc00000”结论错误：
  当前stream0个0x7fc00000；全部合法alpha255 D3DCOLOR。
- 落地：
  - `TrackMesh::frd_shading`在smooth_terrain_normals之前收集raw block.vertices/shading；
  - `retail_road.rs::FrdShadingLookup`(5cm hash/10mm tol)+`apply_frd_shading`；
  - `retail_markings.rs::apply_frd_shading`只slot1/7，slot11 shadow保持；
  - lib把`assets.mesh.frd_shading`接road/marking；visible匹配road7354/8688、marking8048/13044，
    其余不可见/环fallback white；
  - `scene.rs::lerp_clip` color/specular用屏幕线性` s=t*w_b/((1-t)*w_a+t*w_b)`；uv仍clip t。
    例draw1177顶点0xFF858CD0→0xFF6F76B7与journal一致。
- 数值：top-25401 engine−journal signed mean：
  ZR01 +182.44/+177.11/+115.48→**0,0,0**；MARK7 +189.32/+184.29/+123.25→**0,0,0**；
  MARK1 +171.08/+165.54/+102.39→**+.024/+.234/+.001**；MARK11 0。
  去rival cars的25180点 signed−.056/−.053/−.051、abs .22/.23/.16、23313/25180 exact0。
- 未闭环：rival cars221 top点（slot209 +132.9/+136.8/+59.6等）、TRF2小负差、
  TRE1/TRE2 billboard abs≈50。

## 5. HUD：mirror视口、起跑灯、bezel修复

- journal hud_tail分段：hud_main6989..7209 221/852tris；mirror7210..7391 182/324
  (sky42/68+scene136/248+退化tail4/8)；bezel7392..7393 2/16；start lights7394..7403
  10/36。**slot0=256²字形atlas（不是HUD背景）**、slot219=仪表/图标atlas、slot21=SFX glw3。
- 修复：
  - mirror viewport旧参考图时代(0.352,.010,.245,.143)→journal draw7210精确
    **(1380,14,865,297)**（HUD1.POS RearView×2880+480；round防14→13）；
  - start lights默认从**HUD98.QFS 4444**(4bit量化+纯白alpha key→256² atlas，相关UV区域RGBA
    逐字节=slot219)+**SFX.FSH glw3**(4bit量化/alpha=R→32² glow=slot21)独立生成；
    8v/4tri双quad+480offset(z0x37800080/rhw0x3f7fff00)；此前未设NFS4_START_LIGHT_ATLAS
    时4K run全缺；
  - mirror bezel旧实色4quad→journal2draws/16tris 8quad+slot219 UV；
  - 新`hud_round318_audit.py`修正R317 audit未给draws7394..7403加SetHudFitArea+480的坐标错。
- after full audit：
  **hud_tail both6476/eonly1549/jonly20/neither24595 agreement .951930147**
  （前5634/1651/862/24493 .923008578）；main+bezel+start both5450/eonly1549/jonly20/
  neither25621 agreement.951930147；main z mean/max1.07e-5/1.5259e-5；
  **mirror render both1026/0/0 agreement1.0**；**start lights842/842 both**。
- 余：20 jonly全slot219速度表左缘x3384,y1755..2025；1549 eonly=1476底部黑条（journal
  该黑条归sky draw0，class归属差）+67 engine HUD98 128×64表盘多盖+6 white边缘。
  主屏engine仍两套实现：HUD.QFS damb/FFN640等，未用slot0字体/slot219 atlas；
  journal main全depth_test0，engine main多depth_test1；mirror engine raw234/9366tris
  vs journal182/324且覆盖545/953，仍需重建镜像内容/投影。
- 注意：`tools/memory_recon/rvx_fullframe_audit.py`当前未内置journal draws7394..7403 +480
  offset；HUD class精确数字用`hud_round318_audit.py`。scene/sky用fullframe audit正确。

## 6. 最终present report-only（target PASS后，一次；未用于调参）

`bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round318/present_final`

- oracle pairfinal.rdc_4k.png（frame1455 RenderDoc，SHA4cca14b7…）。
- engine PNG sha `8097744127cb95f2246220302bb0dfb505698d445fbb7edba69cef0d8df32d88`。
- **RGB MAE 11.741812629/255；max255；diff_pixels5,236,113(63.128291%)；
  PSNR19.568615dB；alpha-only diff0**。
- Round317 after color为38.195/94.236%/13.179；本轮数值修复（actual scene/sky/FRD颜色/HUD）
  驱动大幅改善，仍63.1%像素不同；pixel未用于参数选择。

## 7. 下一步入口

1. **sky缺层**：slot205云58draws/104tris、197..204 panorama、untextured upper/lower；
   内部sky几何/UV/palette要与journal数值逐层对齐。
2. **HUD真实独立实现**：主屏仍engine近似HUD.QFS/FFN640 vs journal slot219 atlas+slot0
   font；depth_test/state、速度表左缘20点、67表盘多盖、mirror内容/投影(545/953)要按
   journal hud_plan/反编译重建，不可直接开journal overlay假冒。
3. **颜色余项**：rival car221点 tint/alpha255分支；TRF2小差；TRE1/2 billboard。
4. **FRD handle exact命名/runtime变体映射**；actual scene 5残点zmax.0034456。
5. dense target(legacy scene)仍PASS，仅作scene-only regression；全帧整体partial，阶段5关闭。

## 8. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 2703 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 1689 passed
cargo clippy -p nfs4-engine -p nfs4-assets --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round318/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
python tools/memory_recon/rvx_fullframe_audit.py --legacy-rvx build/recon/agent_round308/rvx_stage4_clipped_rhw.tsv --full-rvx build/recon/agent_round318/full_run/fullframe_rvx.tsv --full-textures build/recon/agent_round318/full_run/fullframe_rvx.tsv.textures.tsv --out-json build/recon/agent_round318/fullframe_audit_final.json --out-slots-csv build/recon/agent_round318/journal_slots_final.csv
python tools/memory_recon/hud_round318_audit.py
```

报告/证据（`build/recon/agent_round318/`）：`actual_scene_report.md`、`sky_report.md`、
`vertex_color_report.md`、`hud_report.md`、`stage4_gate_final_round318.log`、
`dense_audit_final_tracked.log`、`dense_gate_target_final.log`、`dense_gate_regression_final.log`、
`present_final/present_compare.json`、`fullframe_audit_final.json`、`full_run/`。
