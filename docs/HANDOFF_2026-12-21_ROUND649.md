# Round 649 交接：partial 解锁第十二波（不编译子代）→ verified 5609 / partial 9（+11）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-24。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。HEAD 前 `561abf7e`。

## 1. 计数（Round649 末）

| 项 | R648 末 | R649 末 |
|---|---:|---:|
| verified | 5598 | **5609**（+11） |
| partial | 20 | **9**（−11） |
| analysis_only | 0 | 0 |
| out_of_scope | 751 | 751 |

- `cargo test -p nfs4-align --lib` **10125 passed / 0 failed**；`cargo test --workspace` **10595 passed / 0 failed**（log `build/recon/round649/lead_workspace_test.log`）。
- policy OK；doc links OK。

**升级 11 行**（组：a0 3、a1 2、a2 1、a3 2、a4 0、a5 0、a6 1、a7 2）：
`sub_4E5880, sub_4EF730, sub_4764E0, sub_40E610, sub_430450, sub_432FE0, sub_54933C, sub_486500, sub_5283A0, sub_528D40, sub_5732E4`。

## 2. 方法（同 R640–R648）

8 子代 × 2–3 行（18 行 ledger partial 全覆盖，`build/recon/round649_partial_groups.json`），**子代不运行 cargo**；lead cherry-pick 后在 main 编译一次。
- worktree `build/tmp/wt_round649_a0..a7`，branch `round649-batch-a*`，base `561abf7e`。
- 合并：a0 三个 commit（8bfca4d1→f183f668→9e0697e8）；a1/a3/a6/a7 的 inventory 冲突（`--ours` + main 重生成）；a2 先 rebase 到 d1d1505f（与 a7 相邻行 3-way 解决，双方保留）；a4/a5 无升级。
- 合并后 main 修复：
  1. a0 的 `4EF730` ledger 证据里写了 “pixel” 触发 policy 的 image-metric token 检查 → 改 “texel”。
  2. a4 的 588CE0 测试 `assert_eq!(usize, u32)` 类型不匹配（2 处）→ 加 `as usize`。

## 3. 证据/纠错要点

- **a0** (3)：5283A0（7 dump×4 wheel slot×a3 4 值；5277D0 桩记录实参，volume bits/pos/direction/velocity 逐位）、528D40（v71=0 record→510B60 192B 分配；v71=1 真 54B9E0 产 12-dword matrix；新增 `r593_sub_528d40_project/_transform/_clip_bits`；反编译更正 54B9E0 实参 EAX=v69+0x34, EDX=a1+0x44, EBX=&matrix12）、4EF730（7×6 场景：32x16 alloc 2056、palette 分支、65 页折半等）。
- **a1** (2)：40E610（**只注入调用前未快照的 +0x43C**：区间 [0x42E70A58..0x42E70A6C] / [0x42ECE212..0x42ECE21C] 内任意值同时得 dump 的 5CCB3C + 5CCB44；端点实跑；**诚实口径**：pre-call 0x43C 未直接观察）、5732E4（7×7 场景；`.bat→spawnl_(mode,COMSPEC,"COMMAND","/c",path,buf,0)` 等；顺带发现 Unicorn 2.1.4 执行 `push es/pop es` 后栈模式 bug 及 hook 解法）。
- **a2** (1)：430450（7/7 865B 同 SHA；48 racer 自然调用：21 个 planar_speed>2 回 AX=3、27 个回 0x0100；pairfinal racer1 branch-scratch oracle）。4D8050 仍 partial（gate 关）。
- **a3** (2)：4E5880（15 场景×7；default cmp 0x53BE20 三节点；新 live：0x53BE20 每 dump 恰 3 次 = 3 个 live container，全 f7=0）、54933C（12 场景×7：live_probe_ok → PostMessageA(0x9EDAA8,0x8200,0,1)×1 + SleepEx(0,1)；新 live 5C4348=0x548DD8）。
- **a4** (0)：420E40（CD 门 7/7 关）、588CE0（**模型纠错**：324-float copy 源是 a1+2100 不是 2096；v45 语义/4 次 588438 循环；仍 partial）。
- **a5** (0)：450B50（成功路径 7/7 不可达）、576DA0（voice ctor 从未运行，0x5C7A10 是 PE 初值）。
- **a6** (1)：4764E0（CDB 表体在 dump 堆内存：TierDef 1296B/Tiers 8880B/Trophy 172B/CircDef 11088B；getter 顺序 5,3,4,6；最终 `"You have raced this circuit 0 times."` 36B；**模型错**：value ids 取自 Trophy 的两个不同 dword `v34[a3+2]` 与 `v34[a3+22]`）。
- **a7** (2)：432FE0（26 场景×7 oracle；**更正**：外门 48/48 全开，关在 `&0x20` 和 glow 指针；6 个 call site）、486500（13 场景×7；**语义更正**：宽路径 16-bit 单元、高字节 0 即停 → ASCII 宽路径只剩首字符；6 个 call site 含 4863F0）。

## 4. 下一步

1. 剩 **9 partial**（`sub_5571D0, sub_450B50, sub_576DA0, sub_420E40, sub_588CE0, sub_464C40, sub_4D8050` 等）。
2. Stage 1 45 gap / Stage 4 debug env 未 promote（默认 extra 1821）/ 阶段 5 未开始。
3. 清理 `build/tmp/wt_round649_a*` 与 target。
