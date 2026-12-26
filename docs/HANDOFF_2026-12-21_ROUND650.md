# Round 650 交接：partial 解锁第十三波（不编译子代）→ verified 5615 / partial 3（+6）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。HEAD 前 `e15f6dd2`。

## 1. 计数（Round650 末）

| 项 | R649 末 | R650 末 |
|---|---:|---:|
| verified | 5609 | **5615**（+6） |
| partial | 9 | **3**（−6） |
| analysis_only | 0 | 0 |
| out_of_scope | 751 | 751 |

- `cargo test -p nfs4-align --lib` **10135 passed / 0 failed**；`cargo test --workspace` **10605 passed / 0 failed**（log `build/recon/round650/lead_workspace_test.log`）。
- policy OK；doc links OK。

**升级 6 行**（组：a0 2、a1 1、a2 0、a3 2、a4 1）：
`sub_420E40, sub_476460, sub_450B50, sub_588CE0, sub_576DA0, sub_5571D0`。

**剩余 partial 3 行**：`sub_4D8050, sub_464C40, sub_51C6D0`。

## 2. 方法（同 R640–R649）

5 子代 × 1–2 行（9 行 ledger partial 全覆盖，`build/recon/round650_partial_groups.json`），**子代不运行 cargo**；lead cherry-pick 后在 main 编译一次。
- worktree `build/tmp/wt_round650_a0..a4`，branch `round650-batch-a*`，base `e15f6dd2`。
- 注意：上轮用 `| partial |$` 只找到 7 行；本轮用 split 后 `strip()=='partial'` 才发现另 2 行（`sub_476460`、`sub_51C6D0`）状态列为 `partial  `（带尾空格）——共 9 行。
- 合并：a4 与 a0 的 inventory 冲突（`--ours` + main 重生成）；其余 cherry-pick 干净。a3 曾误编辑主 worktree 后自行还原（main 最终 clean）。
- 合并后 main 修复（commit `92f39a40`）：
  1. a4 `r650_588378_allpass` 编译错：`u` 声明 f64 数组但赋值 `as f32` → 改 `[f32;12]` 并在乘法处 `f64::from(u[j])`（语义：存储 f32、累加 f64）。
  2. a4 测试 `R650_588CE0_HUFF_ROWS[100..104]` 期望写成 `[4,11,7,15]`（抄了 588188 row100）→ dump 实测 `[4,6,5,13]`。
  3. a4 测试 `R630JW_588188_STATE[28]` 期望 `0xC0C00000` → dump 实测 `0x40C00000`（+6.0）。

## 3. 证据/纠错要点

- **a0** (2)：420E40（dump 自身 0x420E40 + 真 420840 ready 循环 + 真 atoi；13 status 串；ready 应答非 "true" → 501 次 ready + 1 tracks）、450B50（7/7 全真 callee；success_7 → `SaveData\DB\0007.DAM`、*a5=345；**模型纠错**：450190 恒返回 1，`PathFailed` 不可达）。
- **a1** (1)：476460（7/7 dump-code oracle：fseek(5,1)+fread(68)→451120=1；fseek(3,1)+fread(8880) 短读→451060=0；返回 0；**模型错**：`r602ad_476460_mode5_scan` 旧从 index1 起扫 → 应 0-based（id=1 即命中））。464C40 保持 partial（新增 Unicorn segops hook 修复 + 126 事件轨迹；仍缺调用瞬间栈状态）。
- **a2** (0)：4D8050 clip 门是 **signed-bit 比较**不是浮点比较（`w=-0.0`/NaN 时旧模型错）；51C6D0 inline-hook 归一化 pin（pause 首 5B E9 hook → 0x0C232004）+ pause 第 6 份 timer 快拍。
- **a3** (2)：5571D0（11 场景真 56E180 probe 两分支）、576DA0（真 576C80→56E200 / 576C20→574A60、caller 576E30；14 直接 + 5 caller 场景）。
- **a4** (1)：588CE0（13 个完整帧 0xD58 字节 bit-exact FNV；**模型错**：v54<0 负索引读 a1[54..93] 不是 hist；588188 状态表 **29 项**不是 8 项（`R630JW_588188_STATE` 扩到 29）；588438 bias 舍入 k=3/10 用舍入后 f32）。

## 4. 下一步

1. 剩 **3 partial**：4D8050（gate 7C4BF4=0 / 无正输出）、464C40（调用时栈状态未保存 + 快照晚于调用）、51C6D0（观测点落无输出分支 + 35 callee 效果无闭环）。
2. Stage 1 45 gap / Stage 4 debug env 未 promote（默认 extra 1821）/ 阶段 5 未开始。
3. 清理 `build/tmp/wt_round650_a*` 与 target。
