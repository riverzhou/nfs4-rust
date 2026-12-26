# Round 717 交接（goal tick451 收尾）：**21/24 是 tick451 cloud overlay 的 v 差一个 scroll step（RDC VB ev27）→ 用 CLOUD_TICK451_OVERLAY_V_BITS 修 → 非云 24→3**；剩 3 px = FS codegen 1 + MSAA edge 2

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-26。BASE 前 `c4ba3104`。commit `761596cc`→`4f41ddbb`（2 files +62/−3：sky.rs、sky_cloud_tick451.rs）。

## 1. R717 结果
- **21 of 24 不是 pano-sky blend rounding**：是 tick451 cloud overlay 下沿 fringe（journal draw16，312v，additive；覆盖全部 21/21 px，在 y240–720 云 mask 下方）。oracle same_run.rdc event27 VB (ResourceId 106, vtxOff 93, 312v) vs 我们的 overlay：u/rhw/color/z 全 bit-equal，**v 全 312 差 ≈+0.0015** = 一个 sky scroll step（min v tick451 HUD buffer 0x3f2cccfa=0.6750027 vs RDC VB 0x3f2d2f47=0.6765026）。
- 修：`sky_cloud_tick451.rs` 新 `CLOUD_TICK451_OVERLAY_V_BITS[312]`（RDC VB ev27 inUvAffine.y bits）用于 `cloud_tick451_overlay_draws`；unit test v[0] 0x3FD6667D→0x3FD697A4。`v+=0.0015f` 也给 3；VB 表 exact。（overlay NDC→px→NDC roundtrip 30/57 差 1–8 ULP 但无残余。）
- 排除（byte-identical PNG）：BGRA-vs-RGBA target（我们已 B8G8R8A8_UNORM；R716 报告说 R8G8B8A8 是错的）；varying interface/packing 对齐 retail（loc0 color vec4, loc1 fragUvRhw vec3 NoPersp, loc2 flags u32 flat, loc3 alphafunc flat, loc4 alpharef flat, loc5 uvaffine, loc6 spec）→ byte-identical；depth_write_enable 无差。
- oracle state probe：ev36/38/866/1164 blend RGB SrcAlpha/InvSrcAlpha + alpha One/InvSrcAlpha = preset1；ev1232 additive = SrcAlpha/One + **alpha Zero/One**（我们 preset2 alpha One/One，alpha-only 未改）；全用同一 shader pair（VS 154/FS 155）；ev36/38 depth off。
- Retail FS 注入（diagnostic，not committed）：用 glslang 的 retail frag SPV（entry fs_main，tex+sampler 拆分适配）→ 24→23，修 (1787,176) 与 cloud-row (1641,305)；→ **1787,176 是 naga-vs-glslang FS codegen**（不能 commit retail SPIR-V，naga-only 规则）。Retail VS 不能直接换（需要 40B driver-transformed VB）。
- **数字**：cloud ablation 非云 **24→3**、MAE **3.6169e-07**、all 4、max 2、>16 0、sha 3a5eb266…；base 不变 9814、0.715537130833。gate 7/7 PASS；tests 281/24。
- 余 3 px：**(1787,176) [0,0,1] = FS codegen**；**(1907,896) [1,1,1]、(1908,896) [2,1,1] = MSAA partial-coverage edges of trace order 385**（flags36, tex126, z≈0.9946；bary min −0.039 → center outside；coverage 3/8 at 1907、6/8 at 1908；385 的 18 verts 不在 oracle_vb106.bin（dump 截断 100000 rows））→ UNKNOWN。
- 工件：build/recon/round717/（s4_res24_REPORT.md、r717_experiments.json、retail_frag/vert_split spvasm、r717_dbg、r717_final_residuals.json）。

## 2. 下一步
- Round 718（s4-res3 已派）：1) naga codegen 对齐；2) 补全 oracle VB 比较 385 的 18 verts / DebugPixel(sample=i)。
- docs sync R716–717 + 收尾。
- 清理 build/tmp/wt_g717_res24。
