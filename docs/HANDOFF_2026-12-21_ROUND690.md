# Round 690 交接：P208 配对审计 = 317/318 是任何双射下的最优上限（非 gate bug）；新增五阶段总状态索引 `docs/PHASE_STATUS.md`

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。HEAD 前 `3e1bbd7a`。本轮 docs-only（`c923a5cf`→`8e64f485`）。

## 1. 计数 / 测试
- inventory verified 5618 / out_of_scope 751；阶段 1 layout 698/3508/0/0；doc links OK（474 links/431 md）。

## 2. s4-p208pair690（无 commit）：P208 317/318 已是最优上限
- P208 engine 59 draws/318v/106tri（hash 0x4526c4751fbf18fc；round689 为 0x231a84104123dc0），v4 2/318/106。
- 两侧 106 个 canonical-XY 三角形 key 全部唯一（canonical_ambiguous_keys=0），key multiset 相等；layer tiebreak 0、fallback 0、legacy first-occurrence 也是 317 → 配对是 key 强制一一对应，无 greedy 选择。
- 同 bucket (400,−294)（x=1.0）：v4 164(tri54)、197(tri65)、199(tri66) y 全 0xbf3c4c99 rhw 全 0x3b140d53；engine 163(tri54) y 0xbf3c4c98 rhw **0x3b140d52**，engine 197/199 y/rhw 同 v4。→ engine multiset {52,53,53} vs v4 {53,53,53}。
- 全 trace 10 groups 里 qxy (400,−294) 只这 3 顶点（全在 P208 engine 组）；其它组无 v4 P208 三角形 key。
- 忽略三角形约束、全 318 顶点 raw-exact 二分图最大匹配也 **317/318**（唯一瓶颈该 bucket 3v3 最多配 2）。tri54 三种 cyclic rotation：0→3 bad，**1（当前）→1 bad**，2→3 bad → 当前最优。
- v4 164 是特殊副本：其 u 0x40d7c57d 与另两份 0x40d7c57e 邻 1 ULP；partner eng163 的 y、v、rhw 亦各邻 1 ULP → 局部浮点链 1-ULP 差，不是配对错位。
- 建议：不改 gate、不放宽 raw-bit 阈值；P208 保持 pending（rhw 0x3b140d53 vs 52）。

## 3. s5-status690（`c923a5cf`→`8e64f485`）：`docs/PHASE_STATUS.md` 五阶段总状态索引（93 行）
- 五阶段 → 退出状态：Stage1 exit met；Stage2 按账本口径通过（带 caveat）；Stage3 审计通过（带 caveat）；Stage4 字面 exit 通过（closeout），内部 strict gate ready=false（唯一 numeric pending P208 1 ULP）；Stage5 final 报告完成但参考图最低通过未达。
- 关键数字：698/3508/0/0；5618 verified (751 oos, 6369)；canonical numeric+raw 7/7、pending [P208]；run8 numeric 8/8、raw pending [P208] 317/318；P207 composite 1008/1008 raw 3024/3024；present (A) 0.247662117 / (B) 1.024205769；ref 53.018380/40.629711/41.529386；oracle-derived state 清单空。
- 未闭环：P208（R690 配对审计：非 gate bug）、参考观感、legacy s1_road 镜像（过期机位）、specular 非缺口（M2 CLOSED）、P551 out-of-scope、pano 高半区支路、HILLS 数据缺口、Stage2/3 caveat、6-tick 范围。
- 顶部与末尾明确：**整体目标仍未宣告完成**。

## 4. 下一步
1. 唯一 numeric pending P208（1 ULP；配对已证最优、不改 gate）；参考图最低通过未达。
2. 清理 `build/tmp/wt_round690_*` 与 target。
