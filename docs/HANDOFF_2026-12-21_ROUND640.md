# Round 640 交接：partial 解锁第三波（不编译子代）→ verified 5419 / partial 199（+53）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-24。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。HEAD 前 `63e6d8cd`。

## 1. 计数（Round640 末）

| 项 | R639 末 | R640 末 |
|---|---:|---:|
| verified | 5366 | **5419**（+53） |
| partial | 252 | **199**（−53） |
| analysis_only | 0 | 0 |
| out_of_scope | 751 | 751 |

- `cargo test -p nfs4-align --lib` **9921 passed / 0 failed**；`cargo test --workspace` 见 `build/recon/round640/lead/workspace_test.log`。
- policy OK；doc links OK。

**升级 53 行（组：r0 13、r1 6、r2 4、r4 1、r5 15、r6 5、r7 9；r3 0）**：
`sub_510A00, sub_56E170, sub_45F2B0, sub_4B9060, sub_4A4E40, sub_54C3A0, sub_46E9D0, sub_4E5560, sub_4C0410, sub_42E0F0, sub_401670, sub_4AFED0, sub_4ED8A0, sub_548660, sub_469840, sub_48FA30, sub_49A940, sub_417DC0, sub_4E52A0, sub_485AD0, sub_4F36B0, sub_413EF0, sub_4922C0, sub_4EADA0, sub_41A5C0, sub_490100, sub_4E9F60, sub_4FBBF0, sub_4927B0, sub_4D3CF0, sub_488AF0, sub_4A6BC0, sub_440030, sub_42AA20, sub_448E60, sub_5611B0, sub_520E40, sub_527010, sub_526130, sub_5374F0, sub_576330, sub_522F70, sub_413DA0, sub_575F00, sub_48C330, sub_47F730, sub_4FB400, sub_4010E0, sub_48C800, sub_4CCCF0, sub_409600, sub_48B890, sub_470590`。

## 2. 本轮方法：**子代不编译**

吸取 R639 两次 OOM：8 个 partial 子代被要求 **不运行 cargo build/test/check**，只做分析 + 编辑（纯 Python kit 读 dump、Unicorn oracle、`rustfmt --edition 2021 --check` 仅语法检查）。lead 全部 cherry-pick 后**在 main 里跑一次 cargo test**；失败再修。
- 8 子代 × 31–32 行（253 行 partial 全覆盖）；worktree `build/tmp/wt_round640_r0..r7`，base `63e6d8cd`。
- 合并：r0/r1/r2/r4/r5/r6 的 inventory 冲突固定（`--ours` + main 里 `python tools/analysis/function_inventory.py` 重生成）；r7 **没有**提交 inventory（直接在 main 重生成）；r3 无状态改动。
- **合并后 main 的 3 个编译/测试问题已修**（commit `3f71ce76`, `5c99f8e7`）：
  1. `593_w4a` 的 13 元 tuple `assert_eq!` 不能 Debug（Rust tuple Debug 上限 12）→ 拆成 12 元 + 单字段断言。
  2. `594_b::r640_r6_42e0f0_...` 断言 `(packet[2]>>12)&0xF == 1` 实为 4（packet=0x017F4025）→ 期望改 4。
  3. `594_w4b2` r7 的新测试用 `t.extended_info`（trace 无此字段）→ 应为 `input.extended_info`。

## 3. 证据/纠错要点

- **r0**：13 行 upgrade（4AFED0/49A940/490100/48C330/48C800/48B890/45F2B0/54C3A0/4E9F60/42AA20/5611B0/4EADA0/4CCCF0）；**模型纠错**：`r593_4afed0_layout` 两次 clamp 应为 **i16 有符号**（`sar eax,0x10`），pairfinal `@114=0xFFFF→-1` selected 夹到 −1，`@136/@138=16/16`；旧断言 selected==0 已改 oracle 值。4CCCF0：gstatecheck2 clip 全 0（旧说 7 dump 全 clip 已纠）。
- **r1**：6 行（4A6BC0/4F36B0/448E60/4A4E40/576330/485AD0）；4A4E40 纠正 live racer 链应为 0x661AC8；485AD0 EDX 缺口静态解（`31 D2` xor edx,edx ⇒ 7273A0 恒 0）。
- **r2**：4 行（4ED8A0/417DC0/575F00/41A5C0），全部 dump-code Unicorn oracle；417DC0 56/56 racer 位型全等。
- **r4**：`sub_4B9060`（335 活 widget、1883 item 的 4×u16 rect 全 0；mouse 不在任何内 → 全 false）；修正 `sub_460A90` 不写 +0x548（那是 4FEB60 的公式）。
- **r5**：15 行（510A00/56E170/4C0410/526130/469840/470590/401670/413EF0/522F70/527010/46E9D0/5374F0/4FBBF0/47F730/440030）；纠正 440030 旧“handle=-1 路径不可达”说法（41E9F0 重解析后真实跑 body）。
- **r6**：5 行（4927B0 活栈帧、42E0F0 dialog gate 开→packet、4E52A0、520E40、4922C0）。
- **r7**：9 行（4E5560/4010E0/4D3CF0/409600/4FB400/488AF0/48FA30/548660/413DA0），含 dialog 576-entry widget 表修正、4D3CF0 dialog/pause 是 E9 hook。
- **r3**：0 upgrades；3 处 dump 数据修正（49F4B0 7-dump 72B5BC dialog=1；4510F0 dialog 帧常量；537F30 dialog hook 归一化 pin 7/7）。
- 共同做法：dump 代码字节 + dump 自身内存的 Unicorn oracle（observed-state），桩均记录实参；未观测分支在 evidence 写明缺口。

## 4. 下一步

1. 剩 **199 partial**。继续下一波（同样方式：子代不编译、lead 一次编译；注意 OOM）。越来越难：多为 gate 关/无 live 对象/外部宿主。
2. Stage 1 45 gap / Stage 4 debug env 未 promote（默认 extra 1821）/ 阶段 5 未开始。
3. 清理 `build/tmp/wt_round640_r*` 与 `*_target`。
