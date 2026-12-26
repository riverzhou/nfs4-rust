# Round 711 交接（goal tick451 收尾）：**mirror 22 px 根因 = Round320 子 viewport 参数化错（retail 是全帧 viewport + 全局 px）→ 修后 21/22 消失；但 owner 789 新冒 23 px → 净 67→69**

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。BASE 前 `7390af75`。commit `cd6f78fa`→`9f19c12b`（仅 crates/nfs4-engine/src/lib.rs，+90/−107）。

## 1. R711 结果
- **R708 的 "oracle RDC 无这些 mirror draw" 是错的**：oracle VB106 行 29022..30150 = 1128 v == 我们 trace 639..825（mirror 972 + bezel 48 + start light 108），逐顶点 z/rhw/color/uvAffine/uvRhw 1128/1128 bit-equal；oracle 把 182 个 journal mirror draw 合并成 46 draw（ev1109..1208, 972v）+ 4 tail（ev1214/1227/1229/1232）；50 个合并边界全命中我们累计顶点边界。之前 0 命中是因为 map_draws.py 用局部 viewport 归一化去对 oracle 全局 NDC。
- **22 px 根因**：oracle 972/972 mirror 顶点 NDC = f32(2·global_px/3840−1)；0/972 等于局部 (865/297) 参数化（|ΔNDC| 最大 0.83 均值 0.35）。journal 全帧只有 1 个 SetLogicalRect（event0）→ retail 全帧 viewport + 全局 px； (1380,14,865,297) 只是 journal draw 7210 的几何 bbox（Round320 误当 viewport）。
- 22 px 全 |Δ|=1；owner→journal→纹理：675(3px)=7246 slot_0197_64²→ev1124；686(4)+689(7)=7257/7260 slot_0110_32²→ev1136；786(1)=7357 slot_0192_64²→ev1164；792(5)=7363、794(2)=7365 slot_0115_64²→ev1176/1180。都 mirror 快照 scene 四边面。
- **修（lib.rs）**：删 mirror 的 set_logical_rect 切换，全帧 viewport + journal 全局坐标（184 draw 一个循环）。
- **结果**：22 px 修掉 21（786 剩 1）；**owner 789 新冒 23 px**（journal 7360, slot_0185 128²，唯一 LOD≈2.39 采 mip 的 mirror draw；|Δ|1–2，our≤oracle）→ 净非云 **67→69**（hist 67/2）、base 9,859、MAE 0.00803844；4K sha cloud 8e3791b6…/base 95e08dd4…；gate 7/7 PASS。
- 排除：mip 链与我们 128² 8 级 mip 与 oracle 1040 m0..m7 8/8 级逐字节相同；23 px 边距 0.3–6.6px 非 MSAA tie；覆盖只 639/644/789 三层。
- **gate 覆盖改善**：mirror 顶点现在 full_vp，进 shader-NDC 判据：P327 18921→19665 (+744)、P448 60→84，fullviewport rate 1.0 全 PASS，无新 failed_checks。
- tests: engine **281 passed**（lead 复核）。

## 2. 下一步
- Round 712（s4-mip712 已派）：查 owner 789 的 23 px（LOD/采样/mip 选择）+ 786 的 1 px。
- 之后 docs sync R711 数字 + 最终收尾。
- 清理 build/tmp/wt_g711_mirror。
