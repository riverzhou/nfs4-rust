# Round 720 交接（goal tick451 收尾 终）：**最后 1 px (1787,176) = naga-only 无解（NV 对 FMix 的 SASS 降级在两份模块上不同）；retail FS 注入 → 全图 0 diff（sha cb73fbbb…）**；非云 1、MAE 8.04e-08

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-26。BASE 前 `b7d108f4`。R720 无 commit（worktree clean）。

## 1. R720 结果
- base 4K cloud：非云 **1**、all 2、max 1、MAE 8.037551e-08、sha16 dbf32b123a7e5b62。
- 7 个 naga-only WGSL 变体（UV if-branch+vec4 乘+去tint；fog_visibility/mix 函数+early return；合并；ne_inline；去 tint；pow→exp2(log2·e)；textureSampleLevel(0)）→ 6 个逐字节同 base（sha dbf32b12）；e_lod0 整图变但该 px 仍 70 → 排除 LOD/导数。
- **再次证死**：base + e1var + retail FS 注入 → **非云 0、all 0、max 0、MAE 0.0、sha16 cb73fbbb239e904c**（4K 与 oracle 全图逐字节等）。
- **重要纠正**：该 px 的 naga GPU outColor B = 0x3e8ba000（= oracle DebugPixel 软件求值逐位等）；oracle 最终 69 要求 retail 的 786 outColor < 69.5/255 阈值 0x3e8b8b8c → 至少差 **5237 f32 ULP（5.72e-4）**，不是 1 ULP。→ oracle 真硬件的零售 FS 偏离了同段 SPIR-V 的精确 f32 语义。
- **定位**：retail SPIR-V 诊断补丁：Pow→Log2/FMul/Exp2 后仍 69；1/gamma 精确常量仍 69；Exp→精确 vis 常量仍 69；**FMix→显式 fog*(1−vis)+rgb*vis → 该 px 变 70（=naga 值）同时 42 非云 diff** → 差不是 Pow/Exp/FDiv，是 NV 对 **FMix** 在两份模块上的 SASS 降级不同（改一处会动全局调度，无法钉死单条指令）。gamma push 敏感性：+1ULP→0 diff，+2ULP→该 px 70，−1 ULP→156 非云但该 px 不变。
- 两个 diff px（同 draw 786 flags36 tex252 state(1,1,0,1,3,0)；之后 817-820 是 SRC_ALPHA/ONE 加色）：(1787,176) 79→70 vs 69；(1641,305) cloud 行 67 vs 68。
- 未修掉；继续只能拿 SASS（无 Nsight Graphics；RenderDoc 无 NVIDIA SASS；可试 VK_KHR_pipeline_binary）。
- 工件：build/recon/round720/（s4_last1_REPORT.md、thrash_base/v1/v2 wgsl+spvasm、retail_* spvasm/spv、r720_* PNG、stats）。

## 2. 最终状态（本 goal「除 per-run 云外 0 差异」收尾）
- 4K present (B) canonical overlay + same-run 云 ablation：**非云 diff 1 px**（1787,176）、all 2、max 1、MAE 8.04e-08；**除云外 = 1 px**（不是 0）。
- base（per-run 云）：非云 **9,812**（全是 ≤4 级的边界差/云尾）、MAE 0.7155368682、全帧 728,889、max 30、>16 115,458 全云带。
- data-level gate：7/7 numeric+raw PASS（P207 1008/3024、P327 6555/19665、P328 1805/5415、P447 512/1536、P448 28/84、P537 34/102、P538 2/6）、pending [P208]、raw pending []；ready=false。
- 1 px 定性：naga-only 不能复现 NV 对 retail glslang 模块 FMix 的 SASS 降级；retail SPIR-V 注入可到 0 但违反 naga-only 规则，不提交。

## 3. 收尾
- docs sync（R716–720）→ STAGE4/5/PHASE_STATUS/TICK451_PRESENT_BASELINE。
- 向用户汇报并结束 goal。
