# Round 647 交接：partial 解锁第十波（不编译子代）→ verified 5582 / partial 36（+10）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-24。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。HEAD 前 `d4bb7422`。

## 1. 计数（Round647 末）

| 项 | R646 末 | R647 末 |
|---|---:|---:|
| verified | 5572 | **5582**（+10） |
| partial | 46 | **36**（−10） |
| analysis_only | 0 | 0 |
| out_of_scope | 751 | 751 |

- `cargo test -p nfs4-align --lib` **10090 passed / 0 failed**；`cargo test --workspace` **10560 passed / 0 failed**（log `build/recon/round647/lead_workspace_test.log`）。
- policy OK；doc links OK。

**升级 10 行**（组：y0 0、y1 0、y2 0、y3 1、y4 1、y5 5、y6 3、y7 0）：
`sub_4510F0, sub_588BF4, sub_4B6E70, sub_4AD680, sub_49FF10, sub_533770, sub_54F4E0, sub_4661C0, sub_520B90, sub_4820F0`。

## 2. 方法（同 R640–R646）

8 子代 × 5–6 行（44 行 ledger partial 全覆盖，`build/recon/round647_partial_groups.json`），**子代不运行 cargo**；lead cherry-pick 后在 main 编译一次。
- worktree `build/tmp/wt_round647_y0..y7`，branch `round647-batch-y*`，base `d4bb7422`。
- 合并：y0/y1/y2/y7 无升级（纯证据/模型修正）；y3/y4/y6/y5 升级。y5 的 inventory 冲突（`--ours` + main 重生成）；其它无冲突（inventory 由 main 重生成）。
- 合并后 main 修复（commit `9b9650b2`）：
  1. `593_w3b` 49FF10 oracle 测试：空状态 blanket `assert!(!tr.ran_tiers)` 对 code 19 不成立（model 19 设 ran_tiers=true，后文也断言 true）→ 改 `assert_eq!(tr.ran_tiers, code == 19)`。
  2. `601_aa` 588bf4 oracle：Rust 常量 `ALL_ONES_HEAD` / `ZERO_HEAD` 由子代抄错（从 index 20/23 起错位 1 个零）；以 `docs/data/round647_588bf4_oracle.json` 的 head 重新生成常量（ZERO_HEAD 改 [u8;32]）。
  3. `601_aa` 588bf4：oracle 的 `out[0..4]` 是 **a1+pos 指针**（0x10012003），纯模型没有 a1、写的是 pos（3）→ 断言改 out[0..4]==3、其余 `[4..32]` 对比 oracle 常量（并把错位的 0x154/9 三条断言归位到 zero 段）。
- 另清掉主仓一个 stray 文件 `x`（`{}`，probe 产物）。

## 3. 证据/纠错要点

- **y1** (0)：**模型错** 40E610 的 0x81C predicate 反了 —— `jae` 是 **>1 才缩放**（旧模型 `<1`）；改 `retail_align_upgrade54.rs::sub_40e610_upgrade`；5CCB44 对上、5CCB3C 仍差（需 pre-call 0x43C 快照）。
- **y2** (0)：**模型错** 450B50 的 450190 后缀：`push offset aDam` → **"%04d.DAM"** 不是 "%04d.CDB"（7/7 `5B06B4="CDB\0DAM\0"`）；改 r601y_450b50_db_filename/db_path 为 .DAM；另负证据。
- **y3** (1)：4AD680 — 真 callee（473030/530080/49DBA0），7/7 class 表；改 464200 注释（0x3802 → options 9/10 非 7/8）。
- **y4** (1)：4661C0 — 全 514B body dump-code oracle：选项输出 [0.65,0.85,0.90,0.45,0.75] 等。
- **y5** (5)：4510F0（真 4510F0→450EC0→4536F0→44FEE0→44FF70→450000 链）、54F4E0、4B6E70、520B90（新模型 r608bs_520b90_plan 49 行）、49FF10（45 场景/218 keys；**纠正**：7C4808=0 不跳过 BATHURST pre-gate，仅跳 22-code 主循环）。
- **y6** (3)：4820F0（7/7 实码 oracle）、588BF4（四条 bitstream 逐字节；EAX=a2+0x510 指针不是字面 0x510）、533770（additive 分支 7/7）。
- **y7** (0)：**证据错** 432FE0 的入参：0x828FE8 是相机 view 对象不是 432FE0 入参；430450 planar_speed>2 的 racer 直调回 AX=3/≤2 回 0x0100；4D8050 的 0x5BBFF0 段是静态模板非输出。
- y0 (0)：6 行负证据（含 548540 等浅层）。

## 4. 下一步

1. 剩 **36 partial**（都是 gate 关闭 / 无 live 对象 / 外部 API）。可继续第十一波（同法：子代不编译）。
2. Stage 1 45 gap / Stage 4 debug env 未 promote（默认 extra 1821）/ 阶段 5 未开始。
3. 清理 `build/tmp/wt_round647_y*` 与 target。
