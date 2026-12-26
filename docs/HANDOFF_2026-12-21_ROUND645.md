# Round 645 交接：partial 解锁第八波（不编译子代）→ verified 5551 / partial 67（+30）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-24。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。HEAD 前 `a94737b2`。

## 1. 计数（Round645 末）

| 项 | R644 末 | R645 末 |
|---|---:|---:|
| verified | 5521 | **5551**（+30） |
| partial | 97 | **67**（−30） |
| analysis_only | 0 | 0 |
| out_of_scope | 751 | 751 |

- `cargo test -p nfs4-align --lib` **10053 passed / 0 failed**；`cargo test --workspace` **10523 passed / 0 failed**（log `build/recon/round645/lead/workspace_test.log`）。
- policy OK；doc links OK。

**升级 30 行**（组：w0 1、w1 6、w2 1、w3 10、w4 1、w5 2、w6 8、w7 1）：
`sub_407AA0, sub_420B90, sub_4E9740, sub_548540, sub_407C60, sub_451320, sub_56F930, sub_54DC20, sub_4523D0, sub_4F1C50, sub_4BAAA0, sub_4D4E80, sub_461950, sub_4A8160, sub_574CD0, sub_55BA70, sub_587FB0, sub_526660, sub_5575B0, sub_557390, sub_476B20, sub_420470, sub_443720, sub_54D640, sub_5163F0, sub_55DB00, sub_476730, sub_55E930, sub_50EF80, sub_44F530`。

## 2. 方法（同 R640–R644）

8 子代 × 11–12 行（95 行 ledger partial 全覆盖，`build/recon/round645_partial_groups.json`），**子代不运行 cargo**；lead cherry-pick 后在 main 编译一次。
- worktree `build/tmp/wt_round645_w0..w7`，branch `round645-batch-w*`，base `a94737b2`。
- 合并：w0、w1 无冲突；w3/w4/w5/w6/w7 的 inventory 冲突或未提交（`--ours` + main 重生成）；w6 的 ledger 邻行冲突：55DB00 取 theirs（w6 升级）、476730 取 ours（w1 已升）。
- **事故**：20:43 w2 用 `taskkill /F /IM python.exe` 杀自己的长跑 probe，误杀了其他 worker 的 python（Unicorn）进程；其余组重跑/继续，无丢数据。已提醒它以后只杀自己的 PID。
- 合并后 main 修复（commit `454f581e`）——w3 的两个测试期望错：
  1. `608_bx` 4F1C50：`armed_deadline(0).wrapping_sub(1) == 0xFFFFFFFF` 不成立（=7679）→ 改为 `armed_deadline(0xFFFFFFFF)==7679`（+7680 回绕）。
  2. `608_bx` 461950：`tail(0,0,0,0x41C80000)`（正好 25.0）应为 `None`（条件 `< 25.0`），原写 Emit320。

## 3. 证据/纠错要点

- **w0** (1)：548540 — `sub_52FE80` 在 0x52FEC4 调它、0x52FEC9 写 `[0x89A34C]=eax`；7/7 dump 的 `89A34C` 指向 0x424D 块，块内 48396B == `TEXT.ENG` 逐字节相同；证明 545990→读入→5C399C 写入的完整成功路径。
- **w1** (6)：526660、54DC20、443720、5163F0、476730、44F530（dump-code oracle 7/7）。
- **w2** (1)：587FB0（**模型纠错**：`block[1]` 高/低 nibble 是 **两条独立 bank 偏移**（lane0=`block[1]>>4`, lane1=`block[1]&0xF`），旧模型 lane1 全错；per-lane 修正后逐位相等）；另纠 4764E0：`450EC0` 用 `0x5B076C[kind]` 的 FILE 槽不是 0x5B07A0。
- **w3** (10)：4F1C50、461950、55E930、4523D0、55BA70、420B90、451320、4BAAA0、5575B0、50EF80；**模型修**：4BAAA0 mode6 读 byte190 之后的 dword（anchor 需 len≥194）。
- **w4** (1)：4D4E80 — 由 journal HUD plan（NLEM frame 1455，plan index=draw−6989）反推真实字体度量：`w1∈{142,143}`, `w2=w3=211`, `h2=h3=62`，layout 输出 (518,0)/(484,126)/(484,253)，与 ink 起点差 13.5 bearing；纠正旧备注：字体状态在 `0x89A33C→0x92D5F20` 已映射，不是 0x48000。
- **w5** (2)：4E9740（233B+53E220 111B oracle，262148 colour 组合 FNV）、476B20（81B oracle + 真 451890/49F820/530080；`$12`/`Balance: $12`）。
- **w6** (8)：407AA0、407C60、56F930、574CD0、4A8160、55DB00、54D640、420470。
- **w7** (1)：557390 — 三个真实 caller 的描述符 0x5C79F8/5C7A14 `+16!=0` 计数分支；另修 **1 ULP**：406D70 `SAMPLE_ANGLE_BITS` 0x3f1c726f→0x3f1c726e（x87 先存 f32 再 f64+1.0 再存 f32）。

## 4. 下一步

1. 剩 **67 partial**（几乎都是 gate 关闭 / 无 live 对象 / 外部 API，越来越硬）。可继续第九波（同法：子代不编译）。
2. Stage 1 45 gap / Stage 4 debug env 未 promote（默认 extra 1821）/ 阶段 5 未开始。
3. 清理 `build/tmp/wt_round645_w*` 与 target。
