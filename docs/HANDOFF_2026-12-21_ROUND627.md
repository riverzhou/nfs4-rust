# Round 627 交接（中断恢复）：8 子代 ×26 = 208 个 T1 全部 verified → verified 4372；Round 628 T2 开始（ja 12v）→ verified 4384

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-24（Round 627 于 12-22 10:05 中断，12-24 03:42 恢复）。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。用户 2026-12-24 指示：恢复目标继续；核心手段是逆向反编译而不是 hack 调参；**再开 200 轮会话**（goal maxGoalRounds 256→456）；每轮多开任务并行、每子代尽量多处理。

## 1. 计数

- Round 627 起：verified 4164 / partial 304 / analysis_only 1150；T1 剩 209。
- **Round 627 末：verified 4372 / partial 304 / analysis_only 942**（+208，T1 还剩 1 个 `sub_514E50`）。
- **Round 628 已落：verified 4384 / partial 304 / analysis_only 930**（+12：batch628-ja 的 T2 首批）。
- T2（≥257 B）现在 929 个；其中 96 个在 8 个 Round628 子代（jb–ji）中，完成后 verified → 4480。
- `cargo test --workspace` **（见 `build/recon/agent_round627/lead/cargo_test_workspace_final.log`；本轮新增 round627 8 模块 + 628_ja 模块的测试）**。
- 新模块：`retail_dump_align627_{ig,ih,ii,ij,ik,il,im,in}.rs`、`retail_dump_align628_ja.rs`。

## 2. Round 627 中断与恢复（重要）

8 个子代都在 12-22 10:00 前后写完模块（74–130 KB），但会话在 `wait_agent` 被 abort 时中断，只有 `ig`、`im` 有 ledger，其余 6 个没写完 ledger/commit，且有失败项。12-24 恢复后 lead 逐个在各自 worktree 跑定向 test：

| batch | 中断时状态 | 恢复动作 | commit（worktree） |
|---|---|---|---|
| ig | 28 tests 过，ledger 26 verified | 直接 commit → lead cherry-pick + ledger | fa7d2ed8 |
| in | 24 tests 过，无 ledger | takeover 写 ledger/REPORT + commit | c0493dee |
| ik | 26 passed / 1 failed `r627ik_53c370_apply_config_record` | takeover：disasm 0x53C3AA `sub_4E5350!=0` skip 守卫 → 测试参数 `add_ok` 改 false；27 passed | 10ab51d8 |
| ii | 21 passed / 1 failed `r627ii_5136d0_csv_counts` | takeover：`sub_5136D0` end-pointer 期望多数了换行（11→10/10→9/17→16）；22 passed | ae4400a7 |
| ij | 23 passed / 1 failed `r627ij_57b71b_fixed_point_table_interpolator` | takeover：disasm 0x57B74B ecx=dest+a2*4 原 end ptr；dest[0..4] 预填 0xCC，循环写 dest[4]=10，st[2]=0xCC；24 passed | 3d25fb54 |
| il | 25 passed / 2 failed `r627il_55da00_slot_finish`, `r627il_557870_unregister` | takeover：55DAAF 仅 record ptr==[esi+0x18] 才调 567C00（测试 slot_f18 改 0x6000）；5578BF 头项命中 idx=0（模型 idx 初值改 0）；27 passed | ef619d2d |
| im | 26 passed / 1 failed `r627im_57a96c_sample_interpolation` | takeover：0x57A99E/9AA 权重是 0xFFFF−phase（不是 0x10000−phase）→ 期望 350→349；27 passed | b004d734 |
| ih | 编译失败 E0499 ×6（测试 borrow） | takeover：RefCell 修 borrow；补正 FNV64 常量/阈值等 seeded 测试错误；27 passed | a3a68aa6 |

lead 逐个 cherry-pick（lib.rs 冲突用两侧都保留），`apply_ledger_rows.py` 写 26 行 → inventory。**208 个全部 verified、0 partial**。旧 worktree 被 cherry-pick 后由 lead 清理。
教训：26 个/子代的规模可做，但子代**必须先把模块/测试/ledger 落盘并 commit** 再补报告；本轮 6/8 的子代没来得及 commit 就中断。

## 3. Round 627 批次（全部 verified；callers=0，139–255 B）

- **IG**：55CE20, 5777B0, 487050, 4AF1B0, 47CEB0, 54E890, 568DD0, 587B80, 432070, 568A50, 56DB90, 41EBC0, 5681EE, 5450DE, 4A80C0, 4BFCC0, 55B8A0, 55C8A0, 57B36E, 48CFA0, 4A1020, 52CD80, 515270, 4958D0, 57A02D, 45E4C0。
- **IH**：44F2D0, 4E0C90, 41E570, 4652E0, 519140, 53E0B0, 55B300, 57A117, 574D80, 496120, 47B920, 497CF0, 571910, 497BA0, 4A7F60, 549FC8, 5600A0, 415140, 493CE0, 5591D0, 572180, 579E5D, 5579B0, 4676C0, 47D010, 496400。
- **II**：513620, 515CC0, 57A414, 57A808, 57AB7C, 57BC1C, 57BFE0, 4B0D60, 4FB2F0, 5486C0, 47D500, 4A30A0, 4A75F0, 4AF240, 4FAE70, 464550, 4AE6B0, 5136D0, 5537D0, 55E070, 56C8D0, 570260, 5720D0, 514760, 587654, 465AD0。
- **IJ**：5063A0, 485F20, 514B40, 5159C0, 54E780, 568F35, 442130, 4421E0, 4A6A50, 57B71B, 485640, 4DF910, 505610, 57B0F0, 48E3E0, 514280, 46E210, 450910, 4A88A0, 555150, 4858B0, 4AF310, 514870, 4A1F50, 4A9E90, 513B30。
- **IK**：515140, 571B90, 56C7D0, 5715B0, 5776B0, 47CB90, 4EBF10, 515390, 54537B, 514930, 443C10, 571670, 486C20, 4EC460, 5577B0, 4653E0, 495140, 53AC90, 443B40, 5149F0, 554320, 47CF40, 4A9890, 53C370, 442C40, 4A2010。
- **IL**：54C630, 54C700, 4866B0, 54BC40, 4A12B0, 4FF4B0, 442690, 53D3E0, 558FF0, 418020, 576B30, 48F930, 532510, 54E580, 57A22C, 57BDFC, 52E460, 559580, 47D5D0, 4A11D0, 55DA00, 557870, 53D300, 48B550, 514070, 4A92F0。
- **IM**：4E6A70, 57B86B, 463570, 571730, 4717C0, 5056C0, 463E50, 587A54, 4EC520, 4863F0, 54B4F4, 47FB20, 54D850, 5514D0, 587C50, 513E80, 57A96C, 446200, 465B90, 4E0890, 4E0F40, 4E1250, 487720, 5158D0, 429910, 446870。
- **IN**：4714C0, 56D3B0, 5381F0, 44FB80, 571810, 442D10, 5877E0, 48AF50, 4BF300, 506620, 46F960, 4761B0, 5576B0, 4E1030, 47D140, 4E0790, 4E0A90, 4E0B90, 4E0E40, 55EFE0, 4651A0, 587D70, 513F70, 4799A0, 493FB0, 56BFD0。

## 4. Round 628（T2 开始）

- **ja**（12v，257–270 B，callers=2）：4084B0, 49F2F0, 55BED0, 48E800, 491CB0, 418630, 471C90, 526020, 52D7B0, 439B00, 43BE50, 4F63D0。1425? 实际 1817 行模块，14 tests；commit `e8e2084e` → 集成 `2d9010fc`，ledger `0d32914c` → verified **4384**。
- **进行中**（8 子代 ×12，jb 含最后 T1 `sub_514E50` 所以是 13）：jb=4F6EF0…4438E0 + 514E50；jc=41B2D0…4EB760；jd=553D10…47A730；je=518FF0…4FE020；jf=5382E0…416FE0；jg=41E2A0…580620；jh=51DA60…481C50；ji=4B4D00…558680。
- 全部完成后 verified 应 → **4480**，analysis_only 833。

## 5. 关键数值/纠错（来自恢复时查看的 subs）

- `sub_53C370`：0x53C3AA 第二 skip 守卫是 `sub_4E5350(...) != 0`（`test eax,eax; jne 0x53C422`）→ 参数 `add_ok` 语义反了，测试改 false。
- `sub_5136D0`：`0x513766` 重载 end pointer / `0x513769` 递增 / `0x51376C..772` 比较，退出 eax=base+len → 含换行 buffer 的期望要减 1。
- `sub_57B71B`：0x57B74B ecx=dest+a2*4（原 end ptr），0x57B76F..788 预填 dest[0..4]=0xCC；主循环写 dest[4]=table[phase]=10，dest[0..3] 留 0xCC；st[0]=0x4000,st[2]=0xCC,st[3]=0。
- `sub_55DA00`：0x55DAAF 仅当 record ptr==[esi+0x18] 才调 0x567C00，之后仍落 0x55DA58 设 flag 走队列路径。
- `sub_557870`：0x5578BF 头项命中时 idx 应初值 0（模型原来把 idx 初始化成 count → 删尾哨兵 bug）。
- `sub_57A96C`：0x57A99E/0x57A9AA 权重 = 0xFFFF − phase（不是 0x10000 − phase）→ 0x7FFF*300>>16=149 + 0x8000*400>>16=200 = 349。
- `sub_487AA0`（Round626 HZ）：两处 `cmp dword ptr [0x8287CC],0` 7 字节在 7/7 dump 为 `EB 10` + 5×NOP（runtime patch）→ 守卫被绕过。

## 6. 下一批
- 等 Round628 jb–ji 回来，逐批 cherry-pick + ledger 集成；T2 还余 833。
- 然后继续 T2（257–384 B 段余下大量 callers=1/0），可按 12/子代 ×8 并行。
- capture_plan 剩余：post-race results overlay；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
- 清理 `build/tmp/wt_roundNNN_*_target` 与已合并 worktree。
