# Round 701 交接（goal tick451 收尾 第 5 轮）：**灯区 689>16 px 归因 = props 相位顺序（R700 把 alpha/props 排进了 block 静态段；oracle 是「全部 block 静态段+marking → props(138 draw/378 tri)」）**；未修（props 内部排序规则未拿到）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。BASE 前 `cd6a535c`。本轮无代码改动（无 commit）。

## 1. s4-lights701 归因（无 commit）
- 689/689 px 的覆盖三角形集合两侧相同，只是顺序不同（canonical 配对 P327 6555/6555、P328 1805/1805、P447 512/512、P448 28/28、P537 34/34、P538 2/2；0 v4-only/0 engine-only）。用 8x mask+z 配对 all same=False；常见置换 (0,1,4,2,3) 147px、(0,1,5,2,3,4) 107px、(0,1,3,2) 100px → oracle 后面的小 draw 被 engine 挪到第 3 位。>16 里 engine 更亮 613 / 更暗 106，max 106。
- **根因**：oracle 两段式；**props 相位 od294..431：138 draw / 378 tri**（FNC1×31, INF2×31, TRF2×11, LMP1/4, TRF1, TRE2, TRB2/4/1/3, FLG3×2, IGAT×2, GRB1 32tri, GRD1 10tri, STR1, SSMX, SSBK）排在全部 block 静态段+marking 之后。engine block0 静态段 23 draw/342 tri（oracle 16/304）→ 多出 FLG3 2, FNC1 16, IGAT 4, TRB1 6, TRB2 4, TRB3 4, TRB4 2 = 38 tri（INF2 24 tri 已被 R328 规则挪到末尾）。全 trace alpha_test+INF2 批次 = 60 rows / 374 tri。
- 例子 (2185,916)：engine sky→FNC1 E102(z.99331, zwrite)→GRC1 E104 被深度挡→P538；oracle sky→GRC1 od14→FNC1 od376/379→P538 → 107,108,137 vs 68,71,88。
- 排除：P537/P538 灯 state/亮度/时序、blend/additive、floor mark、几何/UV/纹理/z（gate 全 PASS）、MSAA/采样/滤波、alpha test。
- **未修原因**：retail props 相位内部 138-draw 排序规则没拿到（非简单距离；quadtrace 逐 quad 只中 83/138；sub_434690 按 chunk 文件顺序尾追加，437770 每 block 调 434690(4,5,7,8,9,10,6)→436A20(chunk5+7),(8),(9),(4+10)，与 oracle「全 block 静态段→全 props」不符 → 另有运行时排序点未找到）；且 engine alpha_test 名字启发式与 retail props 集合不同（STRF 42tri 被误标 static；GRB1 32/GRD1 10/SSMX 2/SSBK 2 46tri 是 props 却没标）。未猜性 reorder。
- 工件：build/recon/round701/（r701_*）；报告 s4_lights701_REPORT.md。

## 2. 当前状态
- 4K present (B) 仍同 R700：MAE 0.720658115、PSNR 38.478524；全帧 band：sky 99.17%（云 per-run 接受）、**y720–960 0.616%（689>16，props 相位顺序，已归因未修）**、y960–1200 0.112%（>16 0）、其余 <0.1%。
- canonical default gate 7/7 numeric+raw PASS、pending [P208]；engine tests 275。

## 3. 下一步（goal 未完成）
1. 继续找 retail props 相位 ordering（runtime sort point）+ alpha_test/props 分类；能拿到规则就实现 → 重跑 gate+4K。
2. 否则写最终收尾文档（写明：除云外仍有 props 相位 689>16 px，已归因未修）并收尾 goal。
3. 清理 build/tmp/wt_g701_lights。
