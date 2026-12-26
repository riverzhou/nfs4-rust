# Round 652 交接：4651A0 oracle 重证 → verified 5617 / partial 1（464C40）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。HEAD 前 `227733b4`。

## 1. 计数（Round652 末）

| 项 | R651 末 | R652 末 |
|---|---:|---:|
| verified | 5616 | **5617**（+1） |
| partial | 2 | **1** |
| analysis_only | 0 | 0 |
| out_of_scope | 751 | 751 |

- `cargo test -p nfs4-align --lib` **10143 passed / 0 failed**；`cargo test --workspace` **10613 passed / 0 failed**（log `build/recon/round652/lead_workspace_test.log`）。
- policy OK；doc links OK。
- **剩余 partial 唯一 1 行：`sub_464C40`**。

## 2. 本轮（2 子代，各 1 行）

- `build/tmp/wt_round652_c0/c1`，branch `round652-batch-c*`，base `227733b4`；**子代不运行 cargo**。
- c0 `da970409`：**464C40 仍 partial**。全函数 dump-code oracle（7/7；只换 fseek/fread + segops_hook，把缺失 v12 注入成该 dump 自己的 Tiers 4096B 记录 = Tiers.CDB 拷贝）→ 7/7 ret=1、21 events、25 helper 调用、v19=[90,0..90,5]、v14=v15=0→主循环 0 次；**数值更正**：内存 Tiers 8880B 只有前 4096B 是记录，tail 是堆碎字节（不是记录）。仍需 live 调用时刻的未初始化栈 v12（无来源）才能进入 mode1/2 行渲染，建议保持 partial。
- c1 `9d572661`：**4651A0 partial→verified**（oracle-based 重证）。7/7 252B 同 sha 6128ea25…；full-body dump-code oracle（自身 252B + 自身内存，FPCW=0x027F；6 callee 边界桩）**76 场景×7=532 runs, bad 0**。
  - 关键输出：v10_raw=-1→0；v9=2,v10=0,mode0 → DC `[376,698,0..]`、F2 `[1,0..]`；v9=5,v10=3 → `[376,698,699,700,701,0]`；v9=0 终结符落 index 1；mode1（453090(v6)==1）写 `5B26DE=0`。
  - **模型纠错 2 处**：① 旧模型没建 `453090==1 → word[5B26DE]=0` 分支（反编译 `word_5B26DE=v2` 误译；实为 xor edx,edx 后写 0）；② v9=0 时终结符应写 words[1]（循环变量初值 1）不是 words[0]；另循环条件是有符号 jge。
  - 口径：**oracle-based**（注入 v9/v10_raw/mode/v8），不是 live-entry；快照态诊断 v9=0 会把 DC 写成 [376,0,…] ≠ dump → dump 里没有 4651A0 真跑过的痕迹。evidence 已写明。
- 合并：c0/c1 cherry-pick 干净；inventory main 重生成（5617/1）。
- 小注：c0 报告写 worktree `build/tmp/wt_652_c0` 实为 `build/tmp/wt_round652_c0`。

## 3. 下一步（重要）

- 函数对齐 inventory 只剩 `sub_464C40` 1 个 partial（阶段 2 其余全 verified/out_of_scope）。
- 阶段 1（dump 解析 45 gap）、阶段 4（debug env 未 promote：默认 extra 1821）、阶段 5 未开始 —— 下一轮应把重点移向这些。
- 清理 `build/tmp/wt_round652_c*` 与 target。
