# Round 714 交接（goal tick451 收尾）：46 px 更深证据 — 我们 GPU outColor 12/40 位同 oracle、texColor 40/40 位同、uv 20/40 位同（余 1 ULP）；20 个 opaque px 的 outColor×255 全贴 k+0.5 边界（0.001–0.055）；5 px 我们 PNG 取整和 oracle 一致而非我们 debug 的 round —— post-shader 固定功能链待查

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-26。BASE 前 `3527404c`。R714 无代码改动（worktree clean）。

## 1. R714 s4-round46（无 commit）
- baseline 复跑同 R713：cloud 4K sha fa6667bf…、非云 46（hist 45/1）、all 119,886、max 2、>16 0、MAE 0.008025696501；base 58c51182…、9,836、MAE 0.715538382530；gate 7/7 numeric+raw PASS、pending [P208]。
- oracle event 映射重做：36→36,37→38,247→488,248→490,251→496,369→866,372→854,386→1022/1040,583→1084,786→1164,825→1232。
- **40 px shader debug**（binding-3 storage buffer，46-px 表；oracle DebugPixel 全 46）：texColor **40/40 bit-equal**；uv 20/40 bit-equal，其余 1 ULP；outColor 12/40 bit-equal，其余 1–5 ULP（7×1,8×2,11×3,1×4,1×5）→ 没有第二个 R713 那种 5e-5 级系统 bug。
- **6 px owner 归属错**（369×2,386×2,825×2）：候选 owner fragment 被 shader discard；wildcard-owner 实验给替代候选：1071,730→36；1049,745→36；1907,896→385；1908,896→385；1839,1083→251；2560,1236→251。
- **boundary**：opaque(alpha=1) 20 px 中，PNG 真不同的通道 outColor×255 距 k+0.5 = 0.0010…0.0554（median 0.0305）→ 全贴 .5 边界。
- **未闭合**：opaque 20 px 中 round(我们 GPU debug outColor×255)==我们 PNG 只有 15/20；5 px 反而 == oracle PNG（3185,1166 owner248；3707,1415；1068,1858；1447,1907；2076,2001 owner251）。它们 outColor GPU 实测、与 oracle DebugPixel 1–3 ULP 内、8/8 MSAA 全覆盖（barycentric 0.05–0.19 非边缘）。→ **FS output→最终 8-bit PNG 的固定功能链（8× MSAA resolve / overlay composite / UNORM8 写回）把我们这边 k+0.5+0.001…0.054 取成 k**；未拿到 resolve 后取整前数值 → UNKNOWN；下一步 dump resolve 后数值。
- NDC 公式全 trace 29782/29838 与 oracle VB106 位等；4 draw 失配（382,384,824,825），46 px owner 中仅 825；825 的 3 个失配 x 换算 window px 1866.0000014/1866.0000229，1/256 snap 后同 1866.0 对 rasterizer 无影响 → 无第二个 NDC bug。
- 工件：build/recon/round714/（s4_round46_REPORT.md、r714_residuals.json、r714_owner_events.json、oracle_dbg_resid.jsonl、dbg_r714_cloud*.bin、r714_analyze.py、r714_ndc_scan.py、r714_coverage.json、r714_final_*）。

## 2. 当前状态
- cloud ablation 非云 **46**（45/1）；base 9,836；MAE 0.008025697 / 0.715538383；frame max 2、>16 0。
- gate 7/7 numeric+raw PASS、pending [P208]。

## 3. 下一步
- Round 715：dump resolve 后、取整前数值（我们 MSAA resolve / overlay composite 后）看那 5 px 的舍入归属；及 46 px 剩余归因。
- docs sync R711–714 + 收尾。
