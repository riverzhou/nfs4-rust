# Round 643 交接：partial 解锁第六波（不编译子代）→ verified 5494 / partial 124（+28）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-24。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。HEAD 前 `0a07742b`。

## 1. 计数（Round643 末）

| 项 | R642 末 | R643 末 |
|---|---:|---:|
| verified | 5466 | **5494**（+28） |
| partial | 152 | **124**（−28） |
| analysis_only | 0 | 0 |
| out_of_scope | 751 | 751 |

- `cargo test -p nfs4-align --lib` **9996 passed / 0 failed**；`cargo test --workspace` **10466 passed / 0 failed**（log `build/recon/round643/lead_workspace_test.log`）。
- policy OK；doc links OK。

**升级 28 行**（组：u0 4、u1 2、u2 6、u3 10、u4 3、u5 0、u6 1、u7 2）：
`sub_49F4B0, sub_4FBBA0, sub_407B10, sub_41BC40, sub_404360, sub_4D0EF0, sub_4E5CF0, sub_585E98, sub_56E0A0, sub_4F21A0, sub_510850, sub_452980, sub_455870, sub_41FFA0, sub_486910, sub_56E180, sub_538970, sub_566710, sub_528200, sub_5261D0, sub_552840, sub_517360, sub_4395F0, sub_575B80, sub_47A3F0, sub_512770, sub_54A150, sub_523520`。

## 2. 方法（同 R640–R642）

8 子代 × 18–19 行（150 行 ledger partial 全覆盖，`build/recon/round643_partial_groups.json`），**子代不运行 cargo**；lead cherry-pick 后在 main 编译一次。
- worktree `build/tmp/wt_round643_u0..u7`，branch `round643-batch-u*`，base `0a07742b`。
- 合并：u0（未提交 inventory → 后续 regenerated）、u2/u3/u4/u7 的 inventory 冲突（`--ours` + main `python tools/analysis/function_inventory.py`）；u1/u5/u6 无冲突。
- 合并后 main 修复（commit `819811b9`，全是子代测试写法/期望）：
  1. `606_bc` 5261D0 oracle 测试：`calls` 被三个闭包同时可变借用 → 改 `RefCell<Vec<&str>>` + `borrow_mut()` / `*calls.borrow()`。
  2. `594_a` 49F4B0 oracle 测试：observed `(ret, stored)` 中 selector 18/36 应为 `(0,0)`（子代写成 `(18,0)/(36,0)`）——decompile 里 v2=0 后 dword=v2、return v2。
  3. `599_i` 56E0A0 oracle 测试：第二段闭包 `|_| key` 让 key_of(已有节点) 全部等于新 node 的 key → 改回按节点查表（node7→20）。

## 3. 证据/纠错要点

- **u0** (4)：538970（dialog/pause 5B inline hook 还原后 4×32B 顶点，3 组参数）、4395F0（x87 547030 真跑；分支 A/B）、404360（105 态全对，各 dump wrap 1087/0）、510850（slot clear：a2 NULL/0/0x12345678 → fclose）。
- **u1** (2)：528200（7×15=105 行，455 次 5277D0 真跑；419 非空 → live pool 节点 0x87F76C，36 NULL 与 853B5C>>1 条件 36/36）、54A150（全真 callee 链 565E00/565E18/54A130/54A6A0/54A4C8，7/7 ret 1）。
- **u2** (6)：49F4B0（selector 18/36→0）、585E98、4E5CF0、407B10（20B 记录逐字节）、56E0A0（live 空 root 插 6/7 节点：链序 [5,1,2,4,3,6] / [5,1,7,2,4,3,6]）、517360（门关/开 submit 分支）。
- **u3** (10)：41BC40、566710、47A3F0、512770、4D0EF0、455870（**模型错**：mask 返回 (hi<<8)|lo，非 (hi<<8)；partial arm 应返回 4584F0 的 AX=0x4242）、4FBBA0、5261D0、41FFA0、575B80。
- **u4** (3)：452980（CDB 记录分类，live 记录正路径）、4F21A0（连接槽认领，18B payload）、486910（保存对话框模式注册，7 dump 消息表真 530080）。
- **u5** (0)：仅文案负证据（4EF730/551720/5571B0/557210 的 caller 门全闭）。
- **u6** (1)：552840（dialog live glyph run → caller 持久化菜单宽度 [61,58,48,62,35]；176 顶点→ r596_552840_bbox 5/5 位等）。
- **u7** (2)：523520（68 条 live 64B 节点链 / 6960 节点；**模型错**：fistp 是 round-to-nearest-even，旧 `.trunc()` 只中 160/1466 → 新 round_ties_even 1466/1466；旧合成期望 167→168）、56E180（`[0x9E9510]+0x1C` live 排序表 40 节点：head→0，node1/2→−1，above head→−1，调用计数 1/2/41）。

## 4. 下一步

1. 剩 **124 partial**。继续第七波（同法：子代不编译）。
2. Stage 1 45 gap / Stage 4 debug env 未 promote（默认 extra 1821）/ 阶段 5 未开始。
3. 清理 `build/tmp/wt_round643_u*` 与 target。
