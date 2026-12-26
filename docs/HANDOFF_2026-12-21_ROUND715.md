# Round 715 交接（goal tick451 收尾）：46 px 归属已定 —— 不是 resolve/composite，是 **MSAA sample 写入的 UNORM8 转换**（硬件 12-bit 截断规则 round(floor(f*4096)*255/4096) 60/60）；oracle 同规则；剩 46 = outColor 1–5 ULP（shader 算术）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-26。BASE 前 `5a9583ad`。R715 无改动（worktree clean，无 commit）。

## 1. R715 结果
- post-resolve swapchain dump（主 pass end 后、composite 前）：5 px 已 = 我们 PNG（3185,1166=39；3707,1415=53；1068,1858=69；1447,1907=63；2076,2001=61；oracle 40/54/70/64/62）；layer2=(0,0,0,0)（composite discard）；resolve==final PNG。composite 改 190,123 px 但与此 5 px 无关。
- compute textureLoad 读 8× MSAA raw sample：5 px 的 8/8 样本两两 bit 相同、**已是 39/255 等**（例 0x3e1c9c9d=0.152941182）→ 舍入发生在 **fragment outColor f32 → sample UNORM8 写入**；resolve 只是平均。
- **写回规则不是 round-to-nearest**：对 20 个 opaque px 全 60 通道，**stored = round(floor(f*4096)*255/4096) 60/60 命中**；25 个 .5 边界通道 simple round(f*255) 错 6 个（就是 5 px 的 B×5 + 2076 R）。硬件把 f32 按 1/4096 网格向零截断后再舍入。这 6 通道 q=floor(f*4096) 离进位阈值只差 1–5 个 f32 ULP（39.532/53.540/69.539787/63.500958/61.508781/32.530571，q=634/859/1116/1019/987/522）。
- oracle 用同一 12-bit 截断规则（反证 probe4：把 opaque 输出 shader 改 round-to-nearest → 1,189,198 px 变 1–2 级、非云 46→1,060,778 → 已撤）→ 不能改舍入。
- 剩余差别只是 outColor 1–5 ULP（oracle DebugPixel 在出问题通道 vs 我们 bits 差 0,+3,+1,+2,+5 ULP；同 69.5398 oracle 两个 px 给 69 与 70 → oracle 硬件 outColor 与我们不同；DebugPixel 不是硬件 bit 真值）。probe3 关 blend 5 px 值不变。
- p6 shader debug vs oracle DebugPixel：visibility（exp fog）与 1/max(gamma,0.25) exponent 5/5 bit 同；prefog=t*c 2/5 位同（余 1 ULP）；prepow 1–3 ULP；out 2–5 ULP；试 8 种 mix 展开不能复原全部 prepow bits（最好 12/15）。
- **下一步唯一方向**：shader 算术（FMA 收缩/操作数顺序、pow 输入）与 retail vulkana SPIR-V 在 SASS 级 bit 一致 → 已派 Round 716（s4-sass716）。
- 工件：round715/（r715_analysis.json、r715_analyze.py、r715_probe2.{resolve,layer2,msaa}.bin、r715_probe4_cloud_4k.png、r715_p6_shaderdbg.bin、r715_experiments.json、r715_debug_instrumentation.diff（已撤）、r715_final_*）。

## 2. 状态
- cloud ablation 非云 **46**（hist 45/1）、MAE 0.008025696501、all 119,886、max 2、>16 0；base 46→9,836、MAE 0.715538382530；gate 7/7 numeric+raw PASS、pending [P208]。
- docs 同步 R710–715（s5-docs716 在跑）。
- 清理 build/tmp/wt_g715_resolve。
