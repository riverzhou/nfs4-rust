# Round 638 交接：代码精简（obs_row! 宏 −16K 行）+ **partial 解锁 22 行**（5310→5332 verified）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-24。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。HEAD 前 `54886060`。

## 1. 计数（Round638 末）

| 项 | R636 末 | R638 末 |
|---|---:|---:|
| verified | 5310 | **5332**（+22） |
| partial | 308 | **286**（−22） |
| analysis_only | 0 | 0 |
| out_of_scope | 751 | 751 |

- `cargo test --workspace` **10319 passed / 0 failed**（log `build/recon/round638/lead/workspace_test.log`）。
- 代码：`nfs4-align` **1,004,169 行**（R636 末 1,020,136 → −15,967）。`nfs4-engine` 40,187 行 / 208 tests。
- policy OK；doc links OK。

## 2. 本轮：两件事

### 2.1 代码精简（Round 636 续）

- `nfs4-align/src/common.rs` 加 **`obs_row!`** 宏（单行构造 `ObsRow`）。
- 对 43 个模块里 **43 张 ObsRow 表（4425 行）** 做 1 行/项宏化（−16K 行）。这些表加 `#[rustfmt::skip]`（否则 rustfmt 会把长行拆回 5 行；只对含 obs_row 的 const 加）。
- 细节：仅限 `pub type X = crate::common::ObsRow;` 的块；**不要**对整个文件按 `common::ObsRow` 存在就改（会误伤 bits/u64 的 Obs 类型 → 13 errors 已回退）。
- 测试 `cargo test -p nfs4-align --lib` 9836 passed。
- 剩余 Obs struct 仅 46 个（u64 val 7、u16 6、u8 4、bits u32 4、bits u64 3、bytes 2 …），已到边际收益很小的点；再往下是 helper 去重/早期模板收敛。

### 2.2 partial 解锁 22 行（8 子代 × ~39 行 = 311 行复查，每子代一个 worktree；全用现有 7 dumps + 反编译）

**关键新证据层 = TEB / 线程栈**（p7 发现，立即转告其它 7 组）：
- 7 份 dump 都含完整线程栈 + 32-bit TEB：`TEB+0x18==self`、`+0x20==meta pid`、`+0x24==UniqueThread (=GetCurrentThreadId)`、`+0x04/+0x08` 栈界；每份 38–53 个 TEB，栈整段 mapped。
- 可沿 EBP 链找 live 栈帧（返回地址/args/locals）；p1 发现 dialog 的 live list manager `0x6D70CC`；p7 用 TID 补上 GetCurrentThreadId 证据。
- 各组的 TEB 扫描脚本/结论：p7 `p7_thread_ids.json`、`p2_stack_scan.py`（298 stacks/19.5MB/0 hits）、p6 `p6_stack_scan.py` 等。

**升级清单（22 行）**：
- **p0**：`sub_49F240`（caller 写回拼出的 int16 偏移，dialog dump 观测）；`sub_546680`（13 条 104B 活记录与 TEB TID 7/7 对齐）；另修正 `sub_55DB00` 字段语义（+4=hThread,+0x14=tid，仍 partial）。
- **p1**：`sub_489200`、`sub_488490`、`sub_488FF0`、`sub_488CB0`（dialog live list manager 0x6D70CC + TEB 栈帧；并修正 488CB0 do-while 模型 node_size）。
- **p2**：`sub_496260`、`sub_51E990`（**inline hook 归一化 code pin**：把 6B/7B 的 E9/EB 补丁位或 5B entry hook 还原后 7/7 == static exe body；同类型 51B890 先例）；另修 460A90 坏表行（|abs| 未转义管道导致 11 列）、430450/4D8050 rust_impl 补 inner-step helper。
- **p3**：`sub_4D6080`（0x5BBD5C..32 dword = 4 × 32B Rvx 顶点，6/7 dump 同值，逐项对上 case0 的 9E7FEC 调用）；`sub_48F190`（dialog 729284=0 → 45 PlayPan+45 CommPan 追加记录）。栈证据（不改状态）：`sub_51C6D0` live main-thread 帧、`sub_476460` dialog 第二层查找帧。
- **p4**：`sub_4E9A50`、`sub_4F3DD0`（`road_height`：3 个 gameplay dump 24/24 racer bit-exact；用 `last_road_position@+0xE4` 而非 position；修正 `r591_road_height` x87 舍入顺序）。新 `tools/research/round638_p4_road_height.py`、`docs/data/round638_p4_road_height_state.json`。（p4 说 3 条 ledger 行：line 2946 analysis_only→verified 是重复旧行。）
- **p5**：0 升级；补 4 行 Round638 证据 + 3 个模块新测试（536A10 dialog gate、4510F0 live 栈 filter、4D3CF0 slot1/2 mode1、54A150 自指针）。
- **p6**：`sub_452880`、`sub_451120`、`sub_441D20`、`sub_56E660`、`sub_4209D0`、`sub_4F13E0`、`sub_54FE30`、`sub_52ACF0`、`sub_56E540`（9 行：observed-state 早退/常量写 + TierDef 读档 451120）；修正 413330 partial 理由、42E0F0 dialog gate。
- **p7**：`sub_5467E0`（7/7 `dword_9E6CA4` = 一个 TEB 的 UniqueThread 的 TID，遍历 298 TID 断言）。

**保留 partial 286 行的共性理由**：7 份 dump 只看到 gate-closed/早退、空容器、实时对象缺失（无 live widget/audio/connection）、结果只存在 caller 栈局部或未被观测；没有新的 dump 数值可区分目标分支。合成输入不能升级（policy）。

**合并注意**：8 个子代的 worktree base 都是 `54886060`（当时 HEAD），都改了 `docs/data/function_inventory.json` → cherry-pick 时**固定冲突**；lead 用 `--ours` 取当前再 `python tools/analysis/function_inventory.py` 重生成（唯一权威）。p5/p3 的 `FUNCTION_ALIGNMENT.md` 冲突按行手工解：p5 → 4510F0/54A150 取 theirs，其它取 ours；p3 → 4D6080 取 theirs（verified），4D8050 取 ours（p2 的 rust_impl 修正）。p4 第一次 cherry-pick 意外 "fatal: cherry-pick failed"，确认无残留后重试成功。

## 3. 下一批

1. 剩 286 partial（多数需新 runtime 采集：`capture_plan` post-race results overlay / 4D8050 / 430450 等）。可用 TEB/栈证据再扫（p3 有 51C6D0/476460 活帧但未升级的例子）。
2. Stage 1 45 gap / Stage 4 debug env 未 promote（默认 extra 1821）/ 阶段 5 未开始。
3. 代码：剩余 obs structs（46 个）、helper 去重、早期模板继续收敛（收益小）。
4. 清理：本轮 8 个 worktree `build/tmp/wt_round638_p*` 与 target 需删除（lead cleanup）。
