# Round 719 交接（goal tick451 收尾）：**1907/1908 修掉（root cause = leftover XObj batch 没进 props 深度桶 walk）→ 非云 diff 3→1；只剩 1787,176（naga vs glslang FS codegen）**

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-26。BASE 前 `4f41ddbb`。commit `b0cbc24f`→`b7d108f4`（1 file：lib.rs +17/−2）。

## 1. R719 结果
- **6-vertex 差** → oracle ev1242 的 final composite（全屏 quad rows 99994..99999，ndc ±1、z0、rhw1、color ffffffff、uv 0/1）；我们的等价物在 `renderer.rs::record_composite_pass` 的 `cmd_draw(6)` 不进 draw trace → 不是丢内容。**only-ours=0、only-oracle=6**。
- **1907/1908 根因 = draw order + 深度边界 blend dst（不是 ULP）**：临时 MSAA compute probe 读我们 8× colour sample：
  - oracle 逐 sample：1907 s2=(94,95,128) 其余 (107,106,138)-ish；1908 s1,2,5=(98,99,133) 余 …
  - base 我们：1907 仅 s2 差；1908 s1,s5 与 s2 差 → 逐通道 sum/8 精确复现 PNG [1,1,1]/[2,1,1]。
  - 机制：我们 ev142 的 18 verts 在 trace **order 385** 才画，而 ev782 在 355；oracle ev142(142) 在 ev202/ev782 之前 → ev782 的 dst 是 ev202 色（s2/s1,s5 变同邻 sample）；1908 s2 又被后画 opaque ev142 LEQUAL 贴边成 (94,95,126)。
  - 根因：order 87 = scene batch tr:124 **SNGP 6-idx**（block1 chunk7, first_src=(1,7)）；order 385 = 同 texture 18-idx batch（block.objects XObj first_src=(65535,0) 无 block provenance）→ R700 的 scene_order 里 batch_block()==None → 落到 leftover 末尾。R700 注释本来就写 436A20 XObj records 应进 510C50(1) 的同一深度桶 walk。
- **修（b0cbc24f）**：scene_order 里无 block provenance 的非空 leftover 也进 props 深度桶 walk（avg_depth 降序 stable）→ 18-vert SNGP batch 从 order 385 → **348**（在 ev202=115 后、ev782=356 前）。逐 sample probe：两 px 8/8 sample 与 oracle 全等；1907=(104,103,135)、1908=(101,101,134) 与 oracle 逐字节等。非云 **3→1**。
- **数字**：cloud 非云 **1**（仅 1787,176）；all **2**、max **1**、MAE **8.037551e-08**、sha dbf32b12…；base 非云 **9,812**、all 728,889、MAE **0.7155368682**；gate 7/7 numeric+raw PASS pending P208；tests 281/24。
- 1787,176：仍 = naga vs glslang FS codegen（retail FS 可修、不能 commit）；R719 的 mix 展开 → 37 px，撤。
- 工件：build/recon/round719/（s4_final3_719_REPORT.md、msaa_probe*、analyze719.py、r719_final_*）。

## 2. 下一步
- Round 720（s4-last1 已派）：最后 1 px 1787,176 (FS codegen) 再试。
- docs sync R716–719 + 收尾。
- 清理 build/tmp/wt_g719_res3b。
