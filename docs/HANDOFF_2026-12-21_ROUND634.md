# Round 634 交接：8×24 = 192 全 verified（DSH 崩溃后恢复）：verified 5245 / partial 308 / analysis_only 65

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-24。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `76c1db89`。本轮 8 子代 ×24 = 192（704–1544 B，T2 callers=0/1 段）。

## 0. DSH 崩溃与恢复（重要）

- 约 10:43 DSH 崩溃（`wait_agent` 中断，session 重启）；当时 8 个 Round634 子代全部被杀（`list_agents` 全 inactive），无残留 cargo/rustc 进程。
- 崩溃时盘点：`kx`、`lb` 已 commit 且测试过；`kz`、`ld` 已 commit 但还有未提交的测试修正（且带这些修改后测试仍失败）；`ky`、`la`、`lc`、`le` 未 commit（lc 还没有 ledger）。
- 恢复步骤：lead 先 cherry-pick 已通过的 `kx`、`lb`（verified 5053→5101）；再开 6 个 takeover 子代修 `kz`(9 failed)/`ld`(4)/`ky`(4)/`la`(24,系统性问题)/`lc`(5,缺 ledger)/`le`(7)；全部 25/25 通过后 cherry-pick + ledger 集成。
- **教训（下次再崩时）**：最省事的恢复方式就是「看 worktree commit + `git status`；未提交的修改先跑定向 test；失败的派 takeover」。lead 在 main 里缺少 `kz`/`ld` 的 base commit 时直接 cherry-pick 修复 commit 会 DU 冲突 → 先 cherry-pick base 再 cherry-pick fix。**`lb` 的未提交测试修正差点丢失**（已 commit `f8047e6e` + cherry-pick `a7ad7702`）。
- 崩溃后修复的根因摘要（数值证据，非弱化断言）：
  - **kz**：多数是测试把所有 7 dump 当成常量（dialog 的这些动态页是 0）→ 改精确 7-dump 期望；`obs_bytes` 遇 NUL 截断；`48EBA0.str0.0` 是 0x0079_0078 不是地址；`558C40.obj` 5C3998=0；`4DF090.w13` 新增 obs；`4DC260.cx/cy` dialog=0；保留 7 个语义修正（4df090 last state 9、4ff6b0 far charge 1.864、487180 title 401→7/500→4/600→8、563dc8 negative slope 0、4a40d0 reached 边界、558c40 retry 11 项、51e5f0 bit 字面量）。
  - **ld**：424DA0 的 8 个 block 是独立 `if`（120 同时命中 20..220 与 110..130 → 新增 ranges 返回两项）；483F80 w/h 用 dump 数组 [365×5,359,56]/[460×5,202,103]；4C3B10 `0x598CD0` 作为数据值 0xC2480000=−50.0 不是地址；4E5DE0 else 分支 `*(a1+160)=now`；同时恢复 40F570/4F68B0 精确断言、465560 完整 dword 证据、425E60 类集合 [B,E]。
  - **ky**：obs 表按 EA 升序；46BFD0 `AND` 非零才跳过（0x10,0x30,0x00 → process）；426FE0 余数 +0x1C（99→127，69→97）；4D4490 tag `dec eax; cmp; jge` → 0x9FFA0000（v24=2,v23=1）。
  - **la**：**系统性**：R634LA_OBS 253 行全是错值 0x89555651（sub_425770 首 dword）→ 从 obs_sel.json 重生成（kit 复核 0 mismatch）→ 20/25 过；其余：49CE80 `(a3 & 0x7FFFFFFF)==0` disabled；425770 掩码 OR（499=8,500=12,510=12,511=8）；414760 `sub_5474D8()%100>threshold`（roll(100,60)=false）；4B7290 case3 重采样（pick_allowed(8,0,0)=false）；4DE520 pause dump 的 f088/f08C=0。
  - **lc**：521E80 cursor `+31; and byte[0x828FD8],0xE0`=192（非 224）；scaleHi 0x59ED31 是 f64 0.75；424160 band(531) true；4949B0 alpha(0.2,0.8,0.25)=0.8（x87 f10*(1-t)+f9）；quad [14,18],[8,16]；5203D0 show_lap(500)=false（signed cmp）；446ED0 colour(1)=0（截断），colour(2)=0x00010101，colour(255)=0x6EFEFEFE，signed 饱和比较；`specs_part.TESTS` 曾用了不存在的测试名 → 修正并重生成模块。
  - **le**：421D80 plateau 返回 v11[6] 不变（curve(15,[0,10,20,30],100)=100）；447390 zero_phase=false 是 10 次提交不是 12；4AAC80 alpha 公式 `(alpha<<24)|(base&0xFFFFFF)` 参数顺序反了，counter(500,...,95)=502；495210.b38 / 428640.seed / 4D7770.x094 有 dialog=0 数组；457EF0 0x680F6C=3840.0（dialog 640）、0x680F74=2040.0（dialog 480）。
  - **lb**：未提交修正（commit f8047e6e）修了 4 个失败（428c40_draw、479170_nav、536d50_clip、obs_table_well_formed）。

## 1. 计数（Round634 末）

- 起始：verified 5053 / partial 308 / analysis_only 257。
- **结束：verified 5245 / partial 308 / analysis_only 65 / out_of_scope 751 / untouched 0**（总 6369）。
  - **+192 verified**：kx、ky、kz、la、lb、lc、ld、le 各 24，0 partial。
  - T2 已做 877 / 941；剩 **65**（1547–6130 B，callers=0/1）。
- `cargo test --workspace` **（见 `build/recon/agent_round634/lead/cargo_test_workspace_final.log`）**。
- 新模块：`retail_dump_align634_{kx,ky,kz,la,lb,lc,ld,le}.rs`（每批 25 tests）。

## 2. Round 634 批（704–1544 B，callers=0/1）

- **KX**：48FB30, 4EFB80, 571D80, 4673B0, 48D5C0, 4077A0, 4549C0, 51A9D0, 499910, 4AA640, 57E560, 416590, 4176E0, 4A1BB0, 4940B0, 537C00, 4AF450, 4F60A0, 4EE620, 459EE0, 438790, 45A210, 503480, 482DF0。
- **KY**：4EA9F0, 46BFD0, 426FE0, 4E6720, 53BFA0, 487E40, 45D8C0, 4CEB30, 577360, 468010, 46BC80, 46AC50, 46B400, 4C9050, 462F30, 40AE70, 564154, 46A640, 5041C0, 4E1A40, 508770, 4FE800, 4D4490, 4A21C0。
- **KZ**：4980C0, 426C70, 48EBA0, 4DF090, 5286B0, 4FF6B0, 4F73B0, 487180, 4458B0, 521B00, 5588C0, 53CC00, 55D2D0, 45AE10, 500AD0, 45C960, 563DC8, 4A40D0, 51E5F0, 4A3430, 558C40, 55C0A0, 4DC260, 448870。
- **LA**：4B7290, 428290, 4C1AE0, 4ED390, 5544A0, 4FAF20, 51EEA0, 4063D0, 467770, 46B750, 414760, 455C30, 4DE520, 412F00, 427810, 492FF0, 4DBC20, 542FF0, 4637A0, 55A580, 49CE80, 544AF0, 4B6900, 425770。
- **LB**：541920, 43E7D0, 40C5F0, 446AE0, 4BF6A0, 4C41B0, 550390, 536D50, 4327B0, 479170, 46C310, 5273C0, 4C4B30, 56A450, 45FFA0, 423D30, 497500, 51F3D0, 53A280, 43EE70, 468BD0, 428C40, 419D10, 579560。
- **LC**：4B2750, 5365A0, 51CF00, 521E80, 496D90, 4949B0, 427E10, 412A00, 511790, 461430, 4D24C0, 5203D0, 508D70, 54FED0, 446ED0, 4252B0, 5121D0, 424160, 554A80, 533A80, 4A6F90, 470EF0, 4BE620, 49AFA0。
- **LD**：4A5220, 47B9C0, 4047A0, 4FD580, 56CEC0, 4B4E30, 40F570, 4B5FE0, 424DA0, 4A2B70, 50D6F0, 465560, 4F68B0, 425E60, 405A00, 4E6F80, 4DF9C0, 4E5DE0, 440B50, 436430, 433950, 468680, 4C3B10, 483F80。
- **LE**：543640, 535B40, 52EDB0, 4C45C0, 483A20, 45B4C0, 437770, 421D80, 4AAC80, 500F20, 4AE8F0, 498BC0, 4BBC50, 48A170, 41BD90, 4D7770, 4E8EC0, 447390, 457EF0, 495210, 407180, 428640, 4959E0, 5619B4。

## 3. 下一批（自动继续）

1. **Round 635**：剩 65 个（1547–6130 B，总 154,907 B）。按**字节均衡**分 8 组（每组约 19–21 KB）：组0 13 个(1547–1650)、组1 12 个(1669–1838)、组2 10 个(1880–2082)、组3 10 个(2096–2270)、组4 8 个(2413–2844)、组5 6 个(2947–3555)、组6 4 个(4454–5027)、组7 2 个(5710/6130：sub_50A3B0、sub_4DC790)。建议 8 子代各领一组。
2. capture_plan 剩余：post-race results overlay（853B74/7C4BE4==2 → 511320→51EEA0→51E990）；4D8050/430450 自然态仍全 0。
3. 其它 lossy sketch；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
4. 每轮结束清理 `build/tmp/wt_roundNNN_*_target` 与已合并 worktree。
