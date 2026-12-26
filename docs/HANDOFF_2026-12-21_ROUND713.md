# Round 713 交接（goal tick451 收尾）：**owner 789 的 23 px 根因 = NVIDIA 重结合 TwoSum 的 e 项变 0 → 用 runtime `one` + 显式 fma 保住 → 非云 69→46；frame max 33→2、>16 0**

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。BASE 前 `9f19c12b`。commit `9153a734`→`3527404c`（2 files：thrash.wgsl、renderer.rs +28/−6）。

## 1. R713 shader debug 定位（临时 storage-buffer bind 3 + push._pad.x/y draw index，区域 100×50，32 u32/px；debug 已回退）
- 修前 FS 在 (1971,71)：our uv=(0.565351963,0.010581083) vs oracle (0.565356433,0.010526560)；texColor 该 px 相等但 (1969,72)/(1974,84) 不同（alpha 0.564797 vs oracle 0.562600）→ 错在采样上游。
- 有效 barycentric：oracle 匹配 **1/256 px 网格化**三角形顶点（err 2–4e-8）；我们差 6.9e-5 → clip 坐标不同。
- VS dump：只有 **v0 (vi 142483) y NDC** 差：0xbf6ebd83 vs oracle VB106 0xbf6ebd82；其余 x/y bit 同。
- GPU 中间值：ndc_from_px 的 TwoSum 低项 e 在硬件上是 **0**，而 IEEE f32 给 4.5776367e-5（a=145.628952, d=-2014.37109375, b=-2160, r0=-0.9325792193, f=2.002716e-5）→ NVIDIA 把 a−(d−(d−a)) 重结合成 0 → uv 偏 ~5e-5 → texColor ~0.002 → 23 px。
- 第一版修（只 runtime one mask）恢复了 e，但 NV 又把 d−b 融成 fma(−(d−a),one,d) = a（one=1）→ e 又没了。**最终**：`Push.one: f32` (offset 84，原 padding；fog_depth 88，struct 96B)；`ndc_from_px(px,extent,one)`: `b=(d−a)*one; e=(a−fma(−b,one,d))+fma(−b,one,−extent);` 再 r0/f。renderer.rs `draw_range` 写 `data[84..88]=1.0f32`。无 ABI/vertex format/API 改动；cargo build ok。
- **验证**：cloud 4K sha fa6667bf…；23 个 bad789 px 全等 oracle；3 个旧 cloud-band >16 也 diff 0（frame max 33→2）。post-fix uv/texColor vs oracle DebugPixel 3/3 位同（uv.x 1 ULP at 1974,84）；outColor vs oracle shaderOut 9/23 bit-equal，其余 B 通道 1–2 ULP（post fog/gamma rounding，无 final pixel effect，optional follow-up）。
- 数字：cloud ablation 非云 **69→46**（hist 45/1）；MAE 0.008038435→**0.008025697**；全帧 119,886、max **2**、>16 **0**；base 非云 9859→**9836**、MAE 0.7155509→**0.715538383**；gate 7/7 PASS pending [P208]；tests engine 281/gfx 24（lead 复核）。
- 工件：build/recon/round713/（dbg*.bin、analyze713.py、s4_shaderdbg713_REPORT.md、stats/gate）。

## 2. 下一步
- Round 714（s4-round46 已派）：追最后 46 px（45 .5-boundary + 786 1 px）。
- 之后 docs sync + 收尾。
- 清理 build/tmp/wt_g713_sdbg。
