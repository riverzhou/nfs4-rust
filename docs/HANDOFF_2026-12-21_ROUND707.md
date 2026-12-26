# Round 707 交接（goal tick451 收尾）：**NDC 重建 f32 双舍入（TwoSum+FMA 补偿）+ fog_density 精确 1/255 → 非云 diff 760→68**；MAE 0.715550900

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。BASE 前 `da8a6f16`。commit `a20b61fd`→`5123b90d`（2 files：thrash.wgsl、configs/state_bridge_grid.yaml）。

## 1. R707 修复
- **NDC 重建双舍入**：oracle RDC VB ResourceId::106（inScreenPositionRhw, R32G32B32A32_FLOAT，x/y 已是 NDC）vs 我们 trace：旧 `x/W*2−1` 只对 2097/30042 主场景顶点位一致；`(2x−W)/W` 28392；正确舍入（double 2x/W−1）28990。→ 改 `thrash.wgsl:71 ndc_from_px`：TwoSum(2x−W 的精确舍入误差) + 一次 FMA 除法补偿 → 28990/30042 位一致。760→94。
- **fog_density 字面错误**：oracle constant block (ResourceId::553, 60B, 539 draws) exp fog density = 0x3b808081 (=1/255)；config `state_bridge_grid.yaml fog_density 0.0039215686` 解析成 0x3b808080（低 1 ULP）→ 改 0.003921568859368563。760→756 (−4)。其它字段 alphaTestFunc 8 vs 0 / fogNear 0/1 vs 300/1606 未用（exp mode/flags bit1 clear）→ 无影响。
- **gate 盲点**：P327/P328 dense raw-bit 判据没有 x_ndc 项；gate 的 x_ndc_exact 用 Python double 算（理想值）而非 shader 的 f32 结果 → 旧 NDC 误差 gate 从没看见（P447 x_ndc_exact=1536 证 oracle NDC == 正确舍入值）。
- 排除实验（无变化）：color perspective interp、UNORM8 multiply、abs(rhw)>1e-6 UV guard、barycentric 检 68 px 非边缘像素。

## 2. 数字（lead 复核：gfx 24 passed、engine 278 passed）
- same-run 云 ablation：非云 **68**（760→94→68）；MAE 0.008064156→**0.008038275**；全帧 120,727→119,939。
- base：非云 10,550→**9,858**；MAE 0.715576453→**0.715550900**；全帧 729,753→728,973。
- gate：7/7 numeric+raw PASS、pending [P208]、PARTIAL_NOT_READY。

## 3. 剩 68 px + 云带副效应（未闭环）
- 68 px：**22 px mirror-viewport**（1380,14,865,297；push vp 865×297）6-vertex quads（NDC 在 RDC VB 无匹配，nearest 0.043 → mirror view 用别的顶点数据，UNKNOWN）；**22 px generated solid-color tex0 quads**（owners 36/37/583/825）；**24 px retail track materials**（251 ZR02 13、248 SHDH 4、369 TRF2 2、386 2、372 1、397 1、247 1）。
- **云带副效应**：max 6→33、>16 0→3 在 (175,444)/(171,446)/(185,452) owners 535/437（generated solid quads, depth-off blend）——只在云带；非云 >16 仍 0。需查是不是 NDC 改动的副作用。
- 下一步：Round 708（s4-res68）已派。

## 4. 工件
`build/recon/round707/`：r707_final_cloud_4k.png、r707_final_base_4k.png、r707_stats_all.json、owner_pass.npy、oracle_vb106.bin、oracle_draws_consts.jsonl、oracle_probe16..20。
