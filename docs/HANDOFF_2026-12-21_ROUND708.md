# Round 708 交接（goal tick451 收尾）：**gate 补 shader-semantics NDC 检查（盲点闭合）**；68 px 细分归因 + 新线索 uvAffine 1–3 ULP（owner 397/386）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。BASE 前 `5123b90d`。commit `8404d323`→`cade9d11`（仅 tools/memory_recon/stage4_v4_gate.py，无 Rust 改动）。

## 1. R708 gate 变更（`cade9d11`）
- `parse_actual_trace` 存 f32 shader-semantics NDC（WGSL 顺序 TwoSum+Fma）+ full-viewport flag。
- `full_candidate_stats` 新增 hard check：`shader_ndc_reference_exact == fullviewport_matched`（f32 shader NDC == f32(double 2*(x+vx)/w−1)，仅 full-viewport）；进 failed_checks；另 informative stats vs v4 oracle NDC。
- 结果：P328 5415/5415、P327 18921/18921、P447 1536/1536、P448 60/60、P537 102/102、P538 6/6 PASS；self-test PASS。反事实：R707 前的旧公式会 fail 27104/29178 full-vp vertices。（v4 oracle NDC 本身不全是 f32(double)：P327 18916/18921、P537 54/102、P538 3/6 → 对比只作 informational。）
- 4K cloud/base 重跑与 R707 逐字节同（cloud sha 67e5d60f…、base e4a99eec…）；非云 diff 68（hist 67/1），MAE 0.008038274944、全帧 119,939、max 33、>16 3（云带）；base 9,858/0.715550899506/728,973；gate 7/7 numeric+raw PASS、pending [P208]。

## 2. 68 px 归因（R708）
- **22 px mirror** = retail_hud_mirror_data journal snapshot（182 draws，vp 1380,14,865,297）；RDC oracle VB106 0/1092 这些顶点 + oracle 539-draw 列表无此 draw → UNKNOWN，不可从 RDC 闭。
- **24 px track/HUD materials**：251(13)→oracle ev496、248(4)→ev490、369(2)→ev866、247(1)→ev488、36(1)→ev36、37(2)→ev38 —— 10-word 顶点数据与 oracle 位一致（所以 36/37 不是 generated tex0 solids，R707 报告 mislabel）；余下 ±1 是 fragment arithmetic。
- **新数字线索（可修 3 px）**：owner 397（834v additive tex280）vs oracle ev995：NDC/z/rhw/color 位一致，**uvAffine 在 513/834 顶点差 1–3 ULP**；owner 386：36/66 顶点 polar uvAffine 1–2 ULP；gate uv 容差 1e-6 掩盖。
- 583（subset of ev1084）、825（3/6 NDC match ev1232）、372（uv exact; subset of merged oracle draw）未明。
- **云带 3 px >16（max 33）** = MSAA 8x sample-coverage tie：owner 535/437 = journal minimap white quads (oracle ev1082)；6 vertex 10-word bit patterns+order identical；在 (175,444)/(171,446) 一样本离 edge 0.0004/0.00003 px → 1–2 ULP NDC 改动用 1/8 sample 翻边（6/8 vs oracle 7/8 white；旧错 NDC 恰好 match）。UNKNOWN；不回退（回退会带回 693 px）。非云 >16 仍 0。

## 3. 下一步
- Round 709（s4-uvaffine709 已派）：查 uvAffine 1–3 ULP 差来源（UV*rhw/插值权重 f32 计算顺序）并修 → 重跑 gate+4K。
- 之后文档 sync R706–708 数字 + 最终收尾。
- 清理 `build/tmp/wt_g708_res68`。
