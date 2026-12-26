# Round 646 交接：partial 解锁第九波（不编译子代）→ verified 5572 / partial 46（+21）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-24。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。HEAD 前 `abcb0a4d`。

## 1. 计数（Round646 末）

| 项 | R645 末 | R646 末 |
|---|---:|---:|
| verified | 5551 | **5572**（+21） |
| partial | 67 | **46**（−21） |
| analysis_only | 0 | 0 |
| out_of_scope | 751 | 751 |

- `cargo test -p nfs4-align --lib` **10072 passed / 0 failed**；`cargo test --workspace` **10542 passed / 0 failed**（log `build/recon/round646/lead_workspace_test.log`）。
- policy OK；doc links OK。

**升级 21 行**（组：x0 1、x1 1、x2 0、x3 8、x4 5、x5 5、x6 1、x7 0）：
`sub_406D70, sub_517A40, sub_401C90, sub_420500, sub_406020, sub_402050, sub_475C10, sub_489280, sub_550A80, sub_527C90, sub_54ECD0, sub_556A60, sub_45BA50, sub_557120, sub_5571B0, sub_557210, sub_451380, sub_4A1670, sub_5723A0, sub_413A80, sub_52A5A0`。

## 2. 方法（同 R640–R645）

8 子代 × 8–9 行（65 行 ledger partial 全覆盖，`build/recon/round646_partial_groups.json`），**子代不运行 cargo**；lead cherry-pick 后在 main 编译一次。
- worktree `build/tmp/wt_round646_x0..x7`，branch `round646-batch-x*`，base `abcb0a4d`。
- 合并：x0/x1/x3/x4/x5/x6 的 inventory 冲突或未提交（`--ours` + main 重生成）；x3 的 ledger 邻行冲突：54ECD0 取 ours（x0 已升）、556A60 取 theirs；x6 无冲突；x7/x2 为纯证据/模型修正（无升级）。
- 合并后 main 修复（commit `403811d8`）：
  1. `603_ah` 编译错：`block_bit` 声明 `1i32` 与 `r603ah_556a60_block_offset(flag_bit: u32)` 不匹配 → `1u32`。
  2. `602_ai` 401C90/557120 oracle 行数：oracle 常量是 **7 dumps 汇总**（504 = 7×72, 168/336; 105 = 7×15, 21/84），测试按单 dump 计数比较 → 乘 7（`no_call*7`, `chain*7`, `early*7`, `full*7`，合计用 `/7`）。
  3. `609_by` 550A80 oracle：`success_tail` 只在 `f4e0_ok` 成功时运行（fail_a3 无 56AA90 调用），测试无条件比 arg56 → 只在 `c.f4e0_ok` 时比，否则断言 c.arg56==None。
  4. `609_cc` 406D20 else heading：**模型缺 `if (v<0) v += 1.0` 包裹**（-1 → 0x3f7fc000，-2 → 0x3f7f8000）→ `r609cc_406d70_else_heading` 加 f64 加 1.0 再存 f32。

## 3. 证据/纠错要点

- **x0** (1)：54ECD0（冷初始化：7/7 `5C4344=1` 等持久输出，29 条 9E90B0 消息表；**旧说 24 次 54DB30 注册 → 实际 27**）。
- **x1** (1)：45BA50（caller 4F5FD0 实参还原；48/48 racer 无候选 < a5=0 → 45B200 未调、EAX=0）。
- **x2** (0)：8 行负证据（TEB 无帧等）。
- **x3** (8)：406D70、4A1670、402050、550A80、556A60、52A5A0、517A40、413A80。
  - **413A80 模型错**：`div` 是**无符号余数**（旧 `(rand as i32)%count` 错：0xFFFFFFFF→5095 旧4999）。
  - **556A60**：Negative 的 v17=0x3FF（非未知）；a2 实在 EDX。
  - **550A80**：隐藏 tail（成功且 a3!=0 → 56AA90，EAX=a3；EBX 计算）。**52A5A0**：529FD0 实参（EAX=slot,EDX=center_x,EBX=center_y,ECX=v19[50]…）。
- **x4** (5)：5571B0、557210（slot 选择 70 行）、401C90（504 行）、557120（105 行）、420500（280 行）。
- **x5** (5)：527C90（真 full-code oracle，EAX=28，28 spawn）、475C10（目录枚举 fopen）、451380、5723A0（RAS 10.0.0.7）、406020。
- **x6** (1)：489280（真 545E64→5611B0 vsprintf；**模型错**：旧“1028B 零填充/1027 截断”不实，vsprintf 只写文本+NUL 无界；改 assert!<0x400）；未 patch dump。
- **x7** (0)：**模型修** 528D40 的 v71 gate 应为 `camera_kind==1`（旧 test 说 true）；7/7 camera kind [2,2,2,2,2,0,23] → v71=false。
- 另：528D40 仍 partial（slot0 rec 池计数 0）。406D70 的 1 ULP 修正延续到本轮（x3 也用 0x3f1c726e）。

## 4. 下一步

1. 剩 **46 partial**（几乎全是 gate 关闭 / 无 live 对象 / 外部 API）。可继续第十波（同法：子代不编译）。
2. Stage 1 45 gap / Stage 4 debug env 未 promote（默认 extra 1821）/ 阶段 5 未开始。
3. 清理 `build/tmp/wt_round646_x*` 与 target。
