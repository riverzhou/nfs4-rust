# Round 644 交接：partial 解锁第七波（不编译子代）→ verified 5521 / partial 97（+27）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-24。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。HEAD 前 `7f3b449e`。

## 1. 计数（Round644 末）

| 项 | R643 末 | R644 末 |
|---|---:|---:|
| verified | 5494 | **5521**（+27） |
| partial | 124 | **97**（−27） |
| analysis_only | 0 | 0 |
| out_of_scope | 751 | 751 |

- `cargo test -p nfs4-align --lib` **10024 passed / 0 failed**；`cargo test --workspace` 见 `build/recon/round644/lead/workspace_test.log`。
- policy OK；doc links OK。

**升级 27 行**（组：v0 5、v1 13、v2 1、v3 2、v4 0、v5 1、v6 1、v7 4）：
`sub_402210, sub_5754D0, sub_4B45A0, sub_588378, sub_49C730, sub_413420, sub_421550, sub_4860C0, sub_4A3E20, sub_4EF920, sub_4E3610, sub_533370, sub_553E20, sub_553340, sub_551040, sub_551720, sub_547DE0, sub_442290, sub_5708F0, sub_539F80, sub_46E4D0, sub_47C2C0, sub_46EB20, sub_46DDA0, sub_44FC80, sub_555C10, sub_574EE0`。

## 2. 方法（同 R640–R643）

8 子代 × 15–16 行（122 行 ledger partial 全覆盖，`build/recon/round644_partial_groups.json`），**子代不运行 cargo**；lead cherry-pick 后在 main 编译一次。
- worktree `build/tmp/wt_round644_v0..v7`，branch `round644-batch-v*`，base `7f3b449e`。
- 合并：v0 未改 inventory（main 重生成）；v1/v2/v4/v5/v6 的 inventory 冲突（`--ours` + main 重生成）；v1 与 v7 的 ledger 邻行冲突：v1 → 551040 取 ours（v0 已升）、551720 取 theirs；v7 → 555C10 取 theirs、574EE0 取 ours（v1 已升）。
- 合并后 main 修复（commit `4fb24b1c`）：
  1. `599_m` 4EF920 oracle 测试：TGA descriptor 0x28 → top_origin=true（旧断言全 !）。
  2. `604_ak` 44FC80 wrap 模型：C 循环 `for (j=i; i-7<j; --j)` 可读 buf[j<0]（栈残留非空格）→ Rust 越界 panic；加 `j >= 0 &&` 判定（有界读，语义=非空格）。
  3. `608_bs` 553340 `STYLE_B.slot16` 应为 `0xffc0c0c0`（子代写成 0xff34f9d5；dump 实测 sx=4.5 的 style 都是 0xffc0c0c0）。
  4. `608_bx` 4B45A0 oracle 测试循环里 `hidden = i == 6` 与 want=Some 矛盾 → 循环统一 hidden=false，另加 hidden=true→None 断言。
  5. `609_bz` 4A3E20 模型：ordinal 循环用 **second sort 后的顺序** `[5,2,7]`（value 循环顺序是 [(0,7),(1,2),(2,5)]）→ `r609bz_4a3e20_run` 加 `ordinal_ranks: &[usize]` 参数（5 个调用点更新）。
  6. `609_ca` 47C2C0 oracle：`next_deadline` 期望 4570 → 5346（4066+0x500；oracle tick_delta=1280）。

## 3. 证据/纠错要点

- **v0** (5)：421550、5754D0、4B45A0（7 条 item 的 emitter+参数）、551040、5708F0。
- **v1** (13)：402210、588378、49C730、413420、4860C0、4EF920、553E20、551720、547DE0、47C2C0、46EB20、46DDA0、574EE0。
  - **588378 模型纠错**：`[esp+0x34]` 不是未初始化残留——copy loop 在 eax=-1 时再跑一次把 c[0] 写入；12+12 输出位级对上。
  - **574EE0**：流式 oracle 逐字节，`CONNECT 9600\r` 7 字节返回 1（CONNECT），不是 13。
- **v2** (1)：553340（live glyph 表/style 13 个：65 例顶点 FNV 全等）；顺带修既 verified 的 553000：rhw=0x3F7FFF58（非 3F7FFFF8）+ **f64 中间量**（旧 f32 tie 错 1 ULP）。
- **v3** (2)：539F80（gain writeback 分支）、46E4D0（payload 分支）。
- **v4** (0)：15 行全扫无活栈帧；纠 51B210 语义（联机 Connecting…/Press escape to cancel，非模式选择器）。
- **v5** (1)：4A3E20（真 callee 链：qsort_/52C380/4A5700/4A5850/52C4F0，baseline 7/7 + synthetic active）。
- **v6** (1)：4E3610（dump-code oracle；**模型纠错**：fade=clamp(atan2(a9,a7)/(2π)*5, 0.05,1.0)；x87 PC=24 单精，4 处 f32 逐步；旧 gate `7C3D44` 读错 —— 实为 `!=2`）。
- **v7** (4)：533370（About 结构在 9E801C，非缺失）、555C10（活 viewport 3,1,14,9）、442290、44FC80（慢路径换行）。

## 4. 下一步

1. 剩 **97 partial**（越来越硬：gate 关闭/无 live 对象/外部 API）。继续第八波（同法：子代不编译）。
2. Stage 1 45 gap / Stage 4 debug env 未 promote（默认 extra 1821）/ 阶段 5 未开始。
3. 清理 `build/tmp/wt_round644_v*` 与 target。
