# Round 639 交接：partial 解锁第二波 → verified 5366 / partial 252（+34）；8 并发编译再次 OOM，靠 worktree 恢复

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-24。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。HEAD 前 `9458347f`。

## 1. 计数（Round639 末）

| 项 | R638 末 | R639 末 |
|---|---:|---:|
| verified | 5332 | **5366**（+34） |
| partial | 286 | **252**（−34） |
| analysis_only | 0 | 0 |
| out_of_scope | 751 | 751 |

`cargo test --workspace`（log `build/recon/round639/lead/workspace_test.log`）。
policy OK、doc links OK。

**升级 34 行（全 partial→verified，无降级）**：
`sub_44F140, sub_5759B0, sub_4E5530, sub_452480, sub_4B9110, sub_41AB40, sub_4B4420, sub_4E4E70, sub_4E5630, sub_52F9B0, sub_41F220, sub_4E8A30, sub_44A510, sub_556320, sub_55D240, sub_550C30, sub_50C580, sub_52D8C0, sub_51BEC0, sub_5256A0, sub_5433D0, sub_53B610, sub_56B140, sub_537B20, sub_43A620, sub_401B30, sub_557510, sub_4509D0, sub_52E0F0, sub_55C610, sub_45F990, sub_4FBF90, sub_44E620, sub_5354F0`。

分组：q0 1、q1 5、q2 5、q4 8、q5 10、q6 5（q3/q7 未产出升级）。
证据类型：observed-state（门关/早退 + Unicorn/ dump 代码字节执行）、inline-hook 归一化 code pin（51BEC0 等）、TEB/线程栈、caller 持久化输出、oracle。

## 2. 第二次 OOM 与恢复（重要教训）

- 8 个 partial 子代（`partial639-q0..q7`，各 ~36 行）在 15:2x–15:5x 期间并发 `cargo test -p nfs4-align --lib`（各自独立 target；**CARGO_BUILD_JOBS=1 也顶不住 8 个并发 rustc**）→ **Windows OOM，DSH 再次崩溃**。
- 恢复：`taskkill //F //IM cargo.exe`、`rustc.exe` 杀掉孤儿编译；各 worktree 的未提交编辑仍在。
  - 6 个组（q0,q1,q2,q4,q5,q6）的编辑基本完成（ledger 已升 verified）；**未 commit**（子代死在 commit 前）。
  - q3/q7 只跑了 `cargo fmt --all`（49–51 文件格式化噪声），**没有 ledger 升级** → 丢弃（`git worktree remove --force`）。
  - 逐个 worktree 串行/2 并发验证 `cargo test -p nfs4-align --lib`（每个约 7 分钟、热 target 也要重编整 crate）。
  - 2 个残留失败测试由 lead 修好：
    * q5 `r639_q5_4e4e70_dump_code_no_side_effects_all_seven`：测试把 `R639_Q5_4E4E70_ORACLE_EAX`（= 指针地址 `0x8526B0…`）当成 head 值传给 `r600q_4e4e70_plan`；应为 `R600Q_4E4E70_HEADS[d][i]`（值为 0）。改 arg。
    * q6 `r603ac_557510_observed_gate_zero_is_pure_ret`：断言把 `code[8..11]` 当 `[0x74,0x20,0x5a]`；实际 `74 20` 是 je，目标在 index 42（55753A = `5A C3` → `pop edx; ret`）。改成 `code[8..10]==[0x74,0x20]`、`code[42]==0x5a`、`code[43]==0xc3`。
  - 逐组 commit worktree → cherry-pick 到 main → inventory 固定冲突（`--ours`）→ **在 main 里** `python tools/analysis/function_inventory.py` 重生成（worktree 里没有 re/（gitignored），跑这个脚本会 FileNotFoundError）。
- **规矩（下一轮一定照做）**：并发编译 agent **最多 2–3 个**；其它 agent 只做「编辑/分析」，由 lead 或轮转的 2 个验证。**别再 8 个同时 `cargo test`**。上一轮（R638）8 并发侥幸没崩；这轮崩了。

## 3. 下一步

1. 252 partial（本波后）。下一波可继续用 TEB/栈、hook-normalized pin、oracle 等；注意并发。
2. Stage 1 45 gap / Stage 4 debug env 未 promote（默认 extra 1821）/ 阶段 5 未开始。
3. 代码精简余项（obs 46 struct、helper 去重）收益小。
4. 清理：`build/tmp/wt_round639_q*` 与对应 `*_target`。
