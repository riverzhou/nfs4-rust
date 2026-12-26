# Round 648 交接：partial 解锁第十一波（不编译子代）→ verified 5598 / partial 20（+16）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-24。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。HEAD 前 `ca760ce4`。

## 1. 计数（Round648 末）

| 项 | R647 末 | R648 末 |
|---|---:|---:|
| verified | 5582 | **5598**（+16） |
| partial | 36 | **20**（−16） |
| analysis_only | 0 | 0 |
| out_of_scope | 751 | 751 |

- `cargo test -p nfs4-align --lib` **10109 passed / 0 failed**；`cargo test --workspace` **10579 passed / 0 failed**（log `build/recon/round648/lead_workspace_test.log`）。
- policy OK；doc links OK。

**升级 16 行**（组：z0 4、z1 2、z2 1、z3 1、z4 2、z5 3、z6 2、z7 1）：
`sub_487D30, sub_455750, sub_4085C0, sub_49C440, sub_401940, sub_51B210, sub_556FD0, sub_453800, sub_452DA0, sub_464200, sub_526230, sub_550E30, sub_56C3A0, sub_543BA0, sub_4B8160, sub_4F8610`。

## 2. 方法（同 R640–R647）

8 子代 × 4–5 行（34 行 ledger partial 全覆盖，`build/recon/round648_partial_groups.json`），**子代不运行 cargo**；lead cherry-pick 后在 main 编译一次。
- worktree `build/tmp/wt_round648_z0..z7`，branch `round648-batch-z*`，base `ca760ce4`。
- 合并：z1 携带 inventory（5584）无冲突；z2/z3/z4/z5/z6/z7/z0 的 inventory 冲突或未提交（`--ours` + main 重生成）。最终 main 5582→5598。
- 合并后 main 修复（commit `c60dfd9d`）：
  1. `607_bn` 4F8610 oracle 测试：case3 slot18 被 call 18 与 call 46 各写一次（hits=2）→ 循环里 special-case 跳过 h==1 断言（下方已有 slot_map[18]==slot_map[46]==18 断言）。
  2. `593_w2d` 543BA0 测试里 `R593_647_ARENA_USED[0] % 192 == 0` 不成立（246416%192=80，是 Round647 的 dump arena 用量非 oracle scratch）→ 删掉这条错断言。

## 3. 证据/纠错要点

- **z0** (4)：4085C0（6 race dump ×16 打分场景）、401940（attach 场景 ×7）、556FD0（9 类场景）、453800（7×7 kind 全 ret1；新 live：0x67966C 读头暂存 [5,1,172]）。**新 live 负证据**：5CBD4C/661CC8 全 0。
- **z1** (2)：4F8610（172 slots 全绑定 dump-code oracle：173 次 GetProcAddress，call 18/46 同写 slot18）、4B8160（880-sweep 状态机 oracle，FNV64 0x67656D8E7E2DCE79）。z1 自注：这两行依赖 dump-code oracle（无 live 非零 slot），若要求 live 可退回。
- **z2** (1)：452DA0（**旧缺口被推翻**：class-3 Tiers record 的 4096B 在每个 dump FILE._ptr 里；7/7 sha bd1b0e3a…；40 (key,a2) 行、a5 → 30/60/90/120/150/330）。另 450B50 partial（class-0/1 FILE._ptr 数据）。
- **z3** (1)：455750（5/7 dump 里有 live vertex +20 flag 字节：87 数组/758 顶点；36 live-vertex oracle）；**模型遗漏修复** 5283A0 的 direction/velocity；5571D0、4EF730 仍 partial。
- **z4** (2)：49C440（**结构纠正**：4510F0→450EC0 eax=1 固定读 dataset 1=Car.CDB 不是 Tiers；+92=[0.85,0.65,0.8,0.45,0.75]）、464200（**纠正 Round647 的 hole artifact**：dialog 552 个非零 type dword（含 CONVERTIBLE_OPT slots 162/306/416），0x68C9F0 真实 screen 对象；flags 0x40→0x41、0x80000000→0x80000001、EAX=14）。
- **z5** (3)：51B210（**纠正** 481E40 前 ECX=1 非 0）、550E30、56C3A0（13 场景 91 次）。
- **z6** (2)：526230（真实路径 Data\Showcase\Audio\English\…）、543BA0（quad 输出：100,200→109.5,200→… extent 9.5 clip 6）。486500/432FE0 仍 partial（新 live 负证据：dialog widget 116-119 存在但回调槽全 0）。
- **z7** (1)：487D30（**根因纠正**：12 个对象的内联 method table 在 **object+0x34**，不是 object；dialog 有 2 个 live 对象 0x6D70CC/0x6D752C → 5 top-level nodes，free 序列 7/6/3/3/3; 全 0x487D70 body 15/10 次 free）；另修正 54933C loop tail pin（7/7 sha 32babf62…）。

## 4. 下一步

1. 剩 **20 partial**（都是 gate 关闭 / 无 live 对象 / 外部 API）。可继续第十二波（同法：子代不编译）。
2. Stage 1 45 gap / Stage 4 debug env 未 promote（默认 extra 1821）/ 阶段 5 未开始。
3. 清理 `build/tmp/wt_round648_z*` 与 target。
