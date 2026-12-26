# Round 682 交接：**阶段 5 final 报告落地（final-HEAD 三图 reference run + 4K present 重测 + 20 项 checklist）**；结论诚实：参考图观感仍未达“最低通过”，不宣布整体完成

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。HEAD 前 `d2fc7417`。本轮 docs-only（新 `docs/STAGE5_FINAL.md` + PHASE_GOALS 阶段 5 blockquote）。

## 1. 计数 / 测试
- inventory verified 5618 / out_of_scope 751；阶段 1 layout 698/3508/0/0。
- 本轮无代码改动；doc links OK（437 links / 422 md）；alignment policy OK。合并 `d3a2ed2a`→`6c66bcf5`。

## 2. 阶段 5 final 报告（`docs/STAGE5_FINAL.md` 462 行，`6c66bcf5`）
- **final-HEAD 三图 reference run（s5-run682，report-only，无阈值）**：2730×1536，--frames 2，三 config：
  | config | MAE | RMSE | PSNR | max | diff% |
  |---|---:|---:|---:|---:|---:|
  | s1_road | **53.017376** | 71.136172 | 11.088994 | 255 | 93.6107% |
  | s2_tunnel | **40.629711** | 52.341021 | 13.753960 | 249 | 89.4455% |
  | hud_start | **41.529386** | 57.546975 | 12.930354 | 255 | 93.6090% |
  - candidate 明显偏暗（mean RGB Δ −45.6/−47.5/−44.6 等）；旧 drift guard 55.326/46.500/48.238 只是旧 guard（不是门槛）；旧 build/metrics 不可重用。
  - **s1_road 非确定性**：3 次 run 3 个 sha（sky band x1014..2729,y86..582 差异，run-to-run MAE 0.048–0.092）；s2_tunnel/hud_start 重复逐字节相同。
  - 定性：uk_road R1 左右镜像（黄色边线在左）/R2 暗/R3 R4 R5 R6 FAIL；tunnel T1（混凝土拱 vs 岩石明洞）T2 等；hud H1 布局 PASS、H3 PASS、H2/H4/H5 partial。
- **final-HEAD 4K present 重测（s5-present682）**： (A) default state vs pairfinal.rdc_4k.png RGB MAE **0.220926890**（round672 0.221033509；差 2,289 px 在 shadow-strip 带，与 bf8e8479 一致），PSNR 34.539212，diff 0.749120%；(B) truedefault tick451 vs tick451 retail PNG **1.050917286**（PNG 逐字节同 round672）。class err share (A)：hud 94.221%、scene 5.779%、sky 0.000273%。
- **20 项 checklist**（15 REFERENCE 项 + M1–M5 memory-gate 缺口项）：memory-gate 状态 **PASS 3（R1,T3,H1）**、**PARTIAL 9**、**DATA GAP 2（R3 植被、T1 隧道）**、**UNVERIFIED 6**（草稿小计有算术不一致，STAGE5_FINAL 按逐项合计 3/9/2/6 并记录修正）。
- **结论**：阶段 5 检查已执行；就参考图观感而言**仍未达到“最低通过”**；不宣布整体完成。
- 未闭环 14 条清单（P208 1 ULP、oracle-derived state 7 组 0/7、specular=0、pano 高半区、HILLS 树/岩石明洞、R2 无 gate、旧 reference 数字作废 等）。
- PHASE_GOALS 阶段 5 段加 blockquote（report-only；未宣布整体完成）。
- 草稿：`build/recon/round682/s5_checklist682.md`；报告：`s5_run682_REPORT.md`、`s5_present682_REPORT.md`、`s5_doc682_REPORT.md`；工件 `build/recon/round682/`。

## 3. 下一步
1. 阶段 5 已写最终报告；整体仍不宣告完成：参考图观感未达最低通过 + P208 1 ULP + oracle-derived state。
2. 若继续：P208（UNKNOWN/oracle anomaly）；oracle-derived state 内存化（需同 run tick Frida 读 853A98/7C3DB4/7C4D64+i*0x70+4/7C4B28/7C8B68/7C9354）；HILLS 数据缺口（R3/T1）恐不可补。
3. 清理 `build/tmp/wt_round682_*` 与 target。
