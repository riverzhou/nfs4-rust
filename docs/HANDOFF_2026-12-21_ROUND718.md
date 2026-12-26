# Round 718 交接（goal tick451 收尾）：**1907/1908 不是 MSAA coverage 差（Vulkan 8x 表证实覆盖相同；R717 的 D3D 表 3/8、6/8 作废）；385 顶点找到 18/18 位等；FS 输入 bit-equal；归为 partial-coverage FS/blend ULP**；1787 codegen 变体无效

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-26。BASE 前 `4f41ddbb`。R718 无 commit（worktree clean）。

## 1. R718 结果
- oracle VB106 没截断（4e6 B / 100000 行，sha 与 R707 全等）；**385 的 18 verts 找到**：rows 2226..2237（ev142 后 12） + 3948..3953（ev264），ndc x/y、z、rhw、color、uvAffine **18/18 位等**（spec 9/18 不等但 flags36 不含 bit3 未用）；texture ResourceId::6965 8×8 = 我们 tex126。
- oracle 逐 sample（GetTextureData 4691 subresource sample）：(1907,896) 变化 sample **{2,6}=2/8**；(1908,896) **{1,2,4,5,6}=5/8**；**Vulkan 标准 8x 表从 385 顶点解析的覆盖正是这两集合**（R717 的 3/8、6/8 来自 D3D 表）→ 不是 coverage bug。
- oracle DebugPixel ev142 sample0..7 同值；FS 输入与我们 bit-equal；software outColor vs 我们 GPU outColor 1–2 ULP；**8-bit round 相同**（与 oracle sample dump 一致）→ 归为 **partial-coverage FS/blend ULP（同 1787,176 一族）**，具体哪步翻 bit 未钉死（UNKNOWN/partial）。
- oracle 逐 sample 全表（ev141/142/202/658/782）+ 8-sample 均值可精确复现 oracle PNG（104,103,135 / 101,101,134）。
- 新线索：**我们 draw list 把 ev142 的 18 verts 拆成 order 87 (6, quad1)+order 385 (12+ev264 6)**；385 落在 order 355(=ev782) 之后；「把 385 挪到最后」不能复现 1908。**826 draws vs oracle 539；总顶点 30150 vs 30156（差 6）** → 下一轮查。
- (1787,176)：e1 WGSL 变体（if-branch uv 选择；t*c vec4 乘积）SPIR-V 更贴近 retail → 4K 逐字节不变，撤回。naga vs retail flags36/fog/gamma op 序列一致。
- 状态：非云 diff 3（hist 2/1）；all 4；MAE 3.616898e-07；max 2；gate 7/7 PASS pending [P208]。

## 2. 下一步
- Round 719（s4-final3-719 已派）：查 6-vertex 差；1907/1908 逐 sample 混合；1787 codegen；到头写清 3 px 最终定性。
- docs sync R716–718 + 收尾。
- 清理 build/tmp/wt_g718_res3。
