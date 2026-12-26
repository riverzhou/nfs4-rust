# Round 641 交接：partial 解锁第四波（不编译子代）→ verified 5444 / partial 174（+25）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-24。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。HEAD 前 `126134f4`。

## 1. 计数（Round641 末）

| 项 | R640 末 | R641 末 |
|---|---:|---:|
| verified | 5419 | **5444**（+25） |
| partial | 199 | **174**（−25） |
| analysis_only | 0 | 0 |
| out_of_scope | 751 | 751 |

- `cargo test -p nfs4-align --lib` **9944 passed / 0 failed**；`cargo test --workspace` **10414 passed / 0 failed**（log `build/recon/round641/lead_workspace_test.log`）。
- policy OK；doc links OK。

**升级 25 行**（组：s0 2、s1 2、s2 2、s3 2、s4 4、s5 7、s6 3、s7 3）：
`sub_460A90, sub_489580, sub_413330, sub_4A7A60, sub_55E220, sub_480550, sub_480700, sub_4BF420, sub_47C4F0, sub_4E4FC0, sub_49FA40, sub_45C320, sub_481E40, sub_52C7B0, sub_50BFA0, sub_5542E0, sub_554150, sub_442AB0, sub_43B500, sub_536110, sub_45B200, sub_49EE90, sub_413550, sub_4B10B0, sub_53F490`。

## 2. 方法（同 R640）

8 子代 × 25 行（199 行全覆盖，`build/recon/round641_partial_groups.json`）→ **子代一律不运行 cargo**（避免 OOM），只做分析 + 编辑 + `rustfmt --check` + 纯 Python oracle；lead 全部 cherry-pick 后**在 main 里编译一次**。
- worktree `build/tmp/wt_round641_s0..s7`，branch `round641-batch-s*`，base `126134f4`。
- 合并：s1、s4、s5、s6、s7 的 `docs/data/function_inventory.json` 冲突（`--ours` + main 里 `function_inventory.py`）；s5 与 s7 的 `docs/FUNCTION_ALIGNMENT.md` 有邻行冲突，lead 按行解（s5: 480550 取 ours（s0 已升 verified）、480700 取 theirs；s7: 45B200 取 ours（s6 已升）、49EE90 取 theirs）。
- 合并后 main 的修复（commit `34e7ecc4`）：
  1. `603_ag` 新测试借用冲突 E0503：`insert_active(..., active_head)` 同时 `&mut active_head` → 先 `let old_head = active_head;` 再传。
  2. `601_y` 新测试把 `0xff80_0000` 当 i32 字面量（10 处溢出）→ `0xff80_0000u32 as i32`。
  3. `604_al` 47C4F0 新测试把 pairfinal 的 `R604AL_47C4F0_REAL_MEM0` 当 7 dump 通用期望 → 新增 `R604AL_47C4F0_REAL_WORDS: [[u32;15];7]`（由 `build/recon/round641/s1_oracle_47c4f0.json` 的 words 生成）逐 dump 比对；末尾 `REAL_MEM0[0]` 期望写错（0x05ba6e2b→0x05ba6e1e）。
  4. `609_ca` 442AB0 测试 `VALID` 非零个数断言 16 → 13（常量数组实际 13；oracle helpers 474540 也是 13）。
- 另：一次 rustc `memory allocation of 37748752 bytes failed`（瞬时），重试即可（之后 free 81GB）。

## 3. 证据/纠错要点

- **s0**：480550（dump 实参跑 dump 0x480550 含真 49F4B0/49F240；6/7 + pause 字形宽 layout 与模型一致）；50BFA0（56 次 oracle：a2=identity、a3=racer+8 position、a4=0；dialog identity 分支）。
- **s1**：554150（dump 代码 + live free-pool：pool pop、node 写入、5C4518 1→2、SetEvent args）；47C4F0（真 530080 消息表 → 11 个 UI label；旧「声音句柄」语义更正）；另修 54F100 描述、5708F0 header 状态。
- **s2**：4A7A60（dialog 576-widget live：widget13 active → [163,65344,17,2341]）；4BF420（3 活 list control；**模型 bug**：`v2 = word+0x70`（callback code2）不是 line height → `word_70.min(v8)`）。
- **s3**：4B10B0（dialog 3 个 live list widget：MAIN_CAR_SELECTOR/LOCATION_CASCADE/OPPONENT_CASCADE；新增 NavResult.popup_remembered）；442AB0（dialog CAR0..CAR11 12 项 → 5 visible；old “no CAR items” 是截断扫描）。
- **s4**：43B500、5542E0、4E4FC0、53F490（4 行）；并修正 588378 `[esp+0x34]` 是 caller 588438 的 v36（不是未初始化残留）。
- **s5**：480700、49FA40（**模型纠错** y=a4+2 不是 a7+2；`r601y_49fa40_plan` 加 a4 参数）、489580、413330、413550、45C320、536110。
- **s6**：45B200（energy=5.0 探针补齐尾部）、52C7B0（**模型纠错** EAX 分支：old<thr→old；未跨越→new；跨越 mode!=1→a1 header；mode==1→55DE60()）、481E40。
- **s7**：49EE90（dialog hook 归一化 + 慢路径文本度量；多组输入）、460A90（48/48 live racer 调后 +0x44E==gear）、55E220（**纠错** 比较字节是 0x7C='|' 不是 '/'）。

## 4. 下一步

1. 剩 **174 partial**（多需 live 对象/新采集）。下一波同法（子代不编译）。
2. Stage 1 45 gap / Stage 4 debug env 未 promote（默认 extra 1821）/ 阶段 5 未开始。
3. 清理 `build/tmp/wt_round641_s*` 与 target。
