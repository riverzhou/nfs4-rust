# Round 651 交接：partial 解锁第十四波 → verified 5616 / partial 2；4651A0 因证据失效**降级**

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。HEAD 前 `05b3a8bd`。

## 1. 计数（Round651 末）

| 项 | R650 末 | R651 末 |
|---|---:|---:|
| verified | 5615 | **5616**（+1 net） |
| partial | 3 | **2** |
| analysis_only | 0 | 0 |
| out_of_scope | 751 | 751 |

- `cargo test -p nfs4-align --lib` **10141 passed / 0 failed**；`cargo test --workspace` **10611 passed / 0 failed**（log `build/recon/round651/lead_workspace_test.log`）。
- policy OK；doc links OK。

**升级 2 行**：`sub_4D8050`（b0）、`sub_51C6D0`（b2）。
**降级 1 行**：`sub_4651A0`（verified → partial，见 §3）。
**剩余 partial 2 行**：`sub_464C40`、`sub_4651A0`。

## 2. 本轮（3 子代，各 1 行）

- `build/tmp/wt_round651_b0..b2`，branch `round651-batch-b*`，base `05b3a8bd`；**子代不运行 cargo**。
- b0 commit `63b53810`（4D8050）；b1 `1fa6f7d5`（仅证据/模型更正）；b2 `8d21c596`（51C6D0）。
- 合并：b0/b1 cherry-pick 干净；b2 干净；inventory 用 main 重生成（`--ours` 不需要）。
- 合并后 main 修复（commit `94011606`）：b2 测试 `s.sim_tick`(u32) 与 `s.tick_boundary`/`s.period`(i32) 比较类型不匹配 → 加 `as u32` / `as i32`。
- b2 曾短暂编辑主 worktree（未提交）后转入自己 worktree 提交；最终 main clean。

## 3. 证据/纠错要点

- **b0** `4D8050` → verified：全函数 dump-code observed-state oracle（7 dump × 8 anchor = 56 次；每次执行 dump 自己 6972 B 0x4D8050 字节）；**关键**：Unicorn 默认 FPCW=0 会差 1–3 ULP，设 FPCW=0x027F 后 56/56 bit-exact。442 Quad 事件 ×4 顶点 ×8 dword 逐位相等。模型更正：`v69 = floor((300-d)*255/300)` 因 0x546C28 `__CHP` 装的是 x87 **truncate** 舍入（不是 rint）。live gate 仍 7/7 关（oracle-based）。
- **b1**：`464C40` 仍 partial（全内存扫描：Tiers 8880B/TierDef/CircDef 每 dump 只命中 CDB 表影像本身 1 次；调用瞬间栈记录无来源）。**重要更正**：Round646/650 用 `word_5B26DC=[376,698,…]` 证明 4651A0 跑过 —— 该值等于 `nfs4.exe .data` 的**静态初值**，不构成证据。**lead 据此把 `sub_4651A0` 从 verified 降回 partial**（`66f66c10`）。
- **b2** `51C6D0` → verified：**纠正 Round650**：五份 race 快照不是 period<boundary 门关，而是 **dispatch 至少跑过一个 body 后**的收尾态（栈在 0x5113E0 调用内 0x51CB88、853B34==853B5C==853B30+1 等）；Unicorn oracle 覆盖 329/329 条指令（entry→ret、loop-top 重放、11 项 dispatch 分支表 × 边界奇偶/多 body/51C5F0(0)!=0、15 额外 scratch 场景）；模型纠错：51C5F0(0)!=0 时 0 body、boundary 不前进。
- 另：Round646 的 `4651A0` 关联更正也写进了其 ledger 行（状态已改 partial）。

## 4. 下一步

1. 剩 **2 partial**：`464C40`（调用时栈状态未保存 + 快照晚于调用）、`4651A0`（因证据失效降级；可试全函数 dump-code oracle 重证）。
2. Stage 1 45 gap / Stage 4 debug env 未 promote（默认 extra 1821）/ 阶段 5 未开始。
3. 清理 `build/tmp/wt_round651_b*` 与 target。
