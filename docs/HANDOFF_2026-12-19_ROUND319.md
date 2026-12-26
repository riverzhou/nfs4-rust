# Round 319 交接：sky slot205内存云重建、HUD主屏数值快照、TRE静态quad/TRF颜色；present MAE 7.53

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。全程无参考图/MAE/SSIM调参；
present after仅target PASS后report-only记录。**HUD主屏本轮用journal-derived编译
快照表，数值exact但不是通用独立生成器，必须保持partial/诚实披露。**

## 1. 阶段2：新批次 +129 verified / +16 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch197.rs` | 42 | 6 | 47 |
| `retail_align_batch198.rs` | 38 | 10 | 41 |
| `retail_align_batch199.rs` | 49 | 0 | 47 |

- 已并145行到`docs/FUNCTION_ALIGNMENT.md`，inventory
  **2832 verified / 2786 untouched / 751 out_of_scope**（总6369），
  `missing_ledger_names=[]`；纯partial **433**；本轮新模块135个数值测试。
- `cargo test --workspace` **1827 passed / 0 failed**；engine/assets/gfx
  `clippy --no-deps`无hard error。

## 2. sky slot205：真实SKY.QFS纹理 + 内存云仿真数组

- slot205纹理来自SKY.QFS `CLDD`，每通道`(v>>4)*17`4bit展开后与journal slot205
  RGB 4096/4096=100%、alpha255；默认加载CLDD量化上传，不依赖journal PNG。
- 几何源是内存运行期数组：`pairfinal.full.bin` `0x7C8B68` 13×13 xyz f32bits、
  `0x7C9354` 13×13 uv+color f32bits（`sky_cloud_data.rs`），由sub_4C95A0云仿真
  写入、sub_4CE1A0/sub_4CD850消费。
- 新`sky::cloud_layer_draws`（sub_454100/sub_4CA9F0）：`x=1920+f*v13/v15,
  y=1020−f*v14/v15,rhw=1/v15,z=1−.8·rhw`；out-code AND剔除；全内4v/6i、
  部分越界THRASH拆tri+homogeneous clip；UV clip参数透视正确插值、vertex color
  屏幕线性插值；UV v offset .71700287；state ALPHA_BLEND1/preset1(repeat)/
  exp fog1/765、depth_test0/zwrite1；旧tex226/231云+24streak近似删除；
  近似无纹理sky z=journal中值.99930。
- 数值：slot205 vs journal draws16..73 **58draws/104tris/246verts**，draw顺序/
  vertex-count序列(4v33/6v13/3v12)全等，unique vertex集合mismatch **0**；
  240×136覆盖 **9925/9925，对称差0**；max x4.92e-4px/y1.45e-4px/rhw4.99e-9/
  u2.82e-6/v9.6e-7/**8-bit colour0**。全sky engine70draws/134tris/2槽；
  sky z mean|diff| **.881575→3.66e-5**、max.999397→9.71e-5；top-by-z材质
  **32531/32640=99.666%**（white/none24554全中、slot205 8074中7977；余97+
  12点slot201缺panorama）。
- 仍缺：panorama197..204 10draws/18tris（SKY.QFS HDC0..7；反投世界top/bottom
  y250/−80、相机前向约1200、tile间距2πR/16=471.24、槽序202,203,204,197..201；
  tile宽/相位未移植）；untextured upper1..15/lower74..89统一条带生成器
  sub_4CB1B0/4CA730/4CA9F0/4CA930（仍12近似draw）。

## 3. HUD主屏：journal-derived编译快照表（数值exact，但非通用→partial）

- 新增`tools/memory_recon/gen_retail_hud_main.py`从journal draws6989..7209编译
  `crates/nfs4-engine/src/retail_hud_main_data.rs`：**221draws/1708verts raw u32
  bits/2556indices**（slot219 20/88、slot0字体30/402、slot217 8/16、
  white/none163/346）。hud_plan仅ground truth。
  **诚实标注：这是journal数值的静态快照，不是反编译POS/FFN/atlas通用HUD
  生成器；只countdown冻结帧用，倒计时后回退旧近似。不得据此宣称阶段4独立场景
  全过。**
- `load_track`从`NFS4_RETAIL_HUD_TEX`或`journal/textures`载slot0/219/217真实shadow
  贴图；`draw_retail_hud_main`逐draw贴图/raw vertex bits/state：
  depth_test0/depth_write0/fog0/cull0/alpha_blend1/preset0/address0/linear/
  gamma=self.gamma/tint1；旧近似路径map depth_test泄漏false、显式depth_write/
  fog/preset0；mirror bezel同样；startlights depth_write1；sky_enabled时删除
  hud_tail重复底部黑条（1476/1549 engine-only消失）。
- after full audit：**hud_tail both6496/eonly0/jonly0/neither26144 agree1.0**；
  main+bezel+start **both5470/eonly0/jonly0 agree1.0**，z mean/max
  8.72e-10/9.78e-10、rhw1.47e-9/3.58e-9；engine main viewport raw233draws/
  904tris=journal main+bezel+start233/904；engine hud_tail467draws/10270tris。
  top材质仅30个同z tie顺序点差（engine white3325/slot2191407/slot0 594/glow143/
  2171 vs journal3315/1417/594/143/1）。
- 仍未闭环：**mirror** engine234draws/9366tris vs journal182/324，depth_test1
  mirror scene只545/953(z.751885/.822911)；mirror sky z差.19983→full hud z mean
  .024646/rhw.12323全来自mirror。主屏快照泛化（动态文本/needle/计时数字）未做。
- `hud_round318_audit.py`已含draws7394..7403 +480 offset；`rvx_fullframe_audit.py`
  仍无该offset，HUD用前者、scene/sky用后者。

## 4. TRE/TRF颜色与几何修正（track.rs）

- **TRE1/TRE2是static world-space FRD quads，不是billboard**：旧按相机旋转导致
  宽度严重错（draw1573 journal6.6px vs engine23.0px；中心match.07px）。
  `NFS4_NO_BILLBOARD` trace：9/9 TRE1+12/12 TRE2 full quad四角static trace与
  journal x/y/z/rhw/color exact；排除billboard后top TRE1/TRE2 vmax22.54/23.97→
  .0001px、vclass3全覆盖。
- TRE UV：base n0..n3=(0,0),(1,0),(1,1),(0,1)，texflags&0x10用base否则U镜像；
  7/7 A型+14/14 B型全合；42/42 journal TRE tris color+uv exact。
- TRF1/2：journal顶点色=`obj.shading`逆序（17/17 full quads、34/34tris）；改
  `emit_trf_object_billboard color=obj.shading[3-j]`。
- top-25401：非rival25180 abs **.2215/.2309/.1606→.0026/.0105/.0019**
  (signed−.0002/+.007/−.0017)；exact0点23313→23785；TRE1/TRE2/TRF2残差≈0；
  ALL25401 abs→1.144/1.120/.750，主要余rival221点 signed+1.10/+.905/+.175。

## 5. rival tint：alpha255 mask分支已解，固定点rounding未闭环

- sub_508770 racer+504&8→sub_508610：若FCE C12[0]==(30,190,70,127)，按racer
  palette idx选C12 row/v11，将TGA mask bytes(100,150,190,255)替换v11；
  Wild1 v11=0xFFB97A04 bytes(4,122,185,255)→alpha255直通→5bit round journal
  (189,123,0)。Python `tint_reconstruct4.py`加mask后**213 100% pixel-exact、
  21299.98%**；余20998.30/21596.99/21497.38/21094.80/21193.25，全因c4-fe 5bit
  __CFSHR__ rounding少1级；未达7槽≥99.9%。**无Rust源码改动、未替换RIVAL_TINTS**；
  206UV/210-209 mapping仍UNKNOWN。

## 6. Round319最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z mean/max **8.452960793555105e-7/9.044109272027256e-5**；
  rhw **9.894512096142473e-7/1.1283380397701659e-4**；sparse22/22；regression
  PASS；`test_stage4_dense_gate.py` 26 OK（更新真实metrics）。
- **present report-only final after**（target PASS后一次；未用像素选参）：
  oracle pairfinal.rdc_4k.png；engine PNG SHA `d045f646b63e558560ff3847d9350396cc72f48a8cea25eb1422eaa24372b994`。
  **RGB MAE 7.529816061/255；max_abs230；diff 5,000,956 (60.293162%)；
  PSNR22.768743dB；alpha-only0**（Round318 11.741813/63.128291%/19.568615）。
  增益含HUD journal快照(不泛化)/sky slot205/TRE-TRF颜色；仍60.3%像素不同。
- final fullframe dump：actual engine sky70draws/134tris、scene176/23884、
  hud_tail467/10270（total713/34288）；sky z3.66e-5、scene z1.136e-6/max.0034456；
  HUD用`hud_round318_audit.py`：full6496/0/0/26144 agree1.0。

## 7. 下一步

1. **mirror**：内容/投影/深度，engine234/9366 vs journal182/324，545/953缺408。
2. **HUD快照泛化**：替换为真反编译POS/FFN/atlas生成器或最小动态状态生成；保持
   明确partial，不能拿快照当独立全过。
3. **sky panorama/untextured**：197..204 HDC0..7与upper/lower生成器。
4. **rival tint**逐指令fixed-point rounding、接Rust；FRD handle exact命名。
5. 阶段4整体partial，阶段5关闭。

## 8. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 2832 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 1827 passed
cargo clippy -p nfs4-engine -p nfs4-assets --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round319/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
python tools/memory_recon/hud_round318_audit.py --full-rvx build/recon/agent_round319/final_full_run/fullframe_rvx.tsv --full-textures build/recon/agent_round319/final_full_run/fullframe_rvx.tsv.textures.tsv --out-json build/recon/agent_round319/hud_audit_final.json --out-csv-dir build/recon/agent_round319
```

报告/证据（`build/recon/agent_round319/`）：`hud_round319_report.md`、`sky_round319_report.md`、
`sky_cloud_audit.py/json`、`color_round319_report.md`、`runtime_tint_impl_report.md`、
`tint_reconstruct4.py`、`stage4_gate_final_round319.log`、`dense_audit_final_tracked.log`、
`dense_gate_target_final.log`、`dense_gate_regression_final.log`、`present_final/present_compare.json`、
`fullframe_audit_final.json`、`hud_audit_final.json`、`final_full_run/`。
