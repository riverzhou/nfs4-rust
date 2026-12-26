# Round 696 交接（新目标：tick451 发车帧收尾）：**车区 9.5% 残差根因 = rival livery 用了 pairfinal 静态漆色表 → 改用 raw_ad4 HSV 染色 → 4K MAE 0.7955→0.7231，车区 share 9.5%→0.44%**

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。BASE 前 `d734d7bf`。新 goal（tick451 收尾「除 per-run 云外 0 差异」）第 1 轮。

## 1. 本轮结果一览
- **canonical default gate 7/7 numeric+raw PASS**（HEAD 复核，36/36 checks）：[P207,P327,P328,P447,P448,P537,P538]，pending [P208]，raw pending []；P207 1008/3024、P327 6555/19665、P328 1805/5415、P447 512/1536、P448 28/84、P537 34/102、P538 2/6。与 committed gate JSON 仅 hash/path 差。
- **canonical-overlay 4K present (B) 基线固化**（`TICK451_PRESENT_BASELINE.md` 新建）：陈旧 v6d present B 的 HUD 22.3% share 在 canonical overlay 下 → 0.0053%（MAE 1.0242→0.7955，HUD 箱 8.2298→0.0015）。
- **车区 9.5% 残差根因找到并修**（见 §2）：4K MAE **0.795548603 → 0.723110653**、PSNR 37.391→38.411 dB、diff 809,939→774,848、max 206→119；band y960–1200 share **9.504%→0.441%**（diff px 53,920→18,976；>16: 21,503→455）。
- 新 band 分布（修后）：y240–480 64.090%、480–720 34.743%（云带合计 ~98.8%）、960–1200 0.441%、余 0.726%。**现在残差基本全是云带**（per-run RNG 接受）。
- tests：`cargo test -p nfs4-engine --lib` **272 passed**（lead 复核，+1）。

## 2. s4-carresidue（`1752b412`→`920309bb`）：rival livery HSV 染色修复
- **根因**：`retail_car_tint::tint_rival_texture()` 用 pairfinal run 的静态 per-slot 表（RIVAL_PAINTS / RIVAL_LIVERY_C12 / RIVAL_LIVERY_MASK_BGRA），按 rival 槽位选；R505 tick451 的 racer 队列顺序与 HSV 不同（R505 racer array = River,Ace,Scream,Gotcha,Bully,Sleepy,Bogey,Wild 1 vs pairfinal River,Ace,Bogey,Scream,Bully,Gotcha,Sleepy,Wild 1；raw_ad4 +0x1E8）→ 例：R505 rival1 = Scream/FF50（HSV 35:255:215 黄）被 pairfinal 的 Bogey 红 [159,8,0] 染成红车。
- **gate 全 PASS 却没发现**：gate 只比顶点属性（P328 5415 顶点 raw exact、颜色 exact、additive 206 pass），不比运行时生成的 256×256 livery 纹理内容。像素 topmost 计数逐 pipeline 一致（P328 40356 / P327 6884 / P447 583 / P538 504）→ 是底下的 P327 livery 颜色。
- **修**：main.rs 解析 raw_ad4 +0xA20/+0xA24/+0xA28 per-racer paint HSV → env；lib.rs spawn 用 `tint_rival_texture_hsv()`（有 HSV 时）；`retail_car_tint.rs` 按捕获 HSV 从 FCE palette 选 entry（alpha 取 palette alpha；C12/mask 用 nfs4.exe .data 0x5ABC40/60/98/9C 表按 palette idx）；新 test `livery_tables_are_indexed_by_palette_entry_and_match_pairfinal`。
- **重跑**：canonical gate 7/7 numeric+raw PASS 不变、pending [P208]；4K present (B) 改善见 §1；band y960–1200 RGB MAE 0.680493→0.028699。
- **残余**：band 仍未零（18,976 diff px、>16 455、>64 233）；349 个新 >16 px 在 BMW5 后窗带(325)/FF50(24)，因为 palette idx 仍由 HSV 最近邻反推，而不是 retail 的 `RacerInfo+0x6C`（raw_ad4 未捕获；R505 无同 run 0x7C4D64 roster 记录）。下一步需同 run 采 RacerInfo+0x28/+0x6C（或 +0x218→RacerInfo record）。
- 工件：`build/recon/round696/present_engine_4k_truedefault_canonical_s4fix.png`、`s4_carresidue_gate.json`、`s4_carresidue_result.json`、`s4_carresidue_REPORT.md`。

## 3. 其它
- s4-gateconfirm696：HEAD re-run canonical gate（36/36 checks）：数字同 committed（gateconfirm696.json sha 79e648a8…）。
- s5-baseline696（`ee68f6b8`→`8d6b6e2f`）: 新 `docs/TICK451_PRESENT_BASELINE.md`（fix 前 0.795548603 数字）+ 4 docs；对比图 `build/recon/round696/present_engine_4k_truedefault_canonical_vs_oracle.png`。
- s5-docs696（`3e8152f8`→`b6ec156f`）：把 docs 更新为 fix 后数字 + 归因 + 残余说明。doc links OK（491 links/438 md）。

## 4. 下一步（goal 未完成）
1. **残余车区 0.44%**（18,976 px）：palette idx 需要同 run RacerInfo 字段（+0x6C/+0x28）或从 HSV 精确决定；可做一次受控 launch 采（0x7C4D64 roster record）或反编译 palette 选择逻辑。
2. 云带（per-run RNG）按目标接受为 known difference；准备最终收尾文档：写明「除 per-run 云外 0 差异」达成情况（当前：除云外还有 0.44% 车区 + 0.7% 余）。
3. 清理 `build/tmp/wt_g696_*`。
