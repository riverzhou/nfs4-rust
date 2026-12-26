# Round 635 交接：最后 65 个 T2 全部 verified → **analysis_only = 0**；verified 5310 / partial 308 / out_of_scope 751

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-24。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `96aad841`。

## 1. 计数（Round635 末）

| 项 | R634 末 | R635 末 |
|---|---:|---:|
| verified | 5245 | **5310**（+65） |
| partial | 308 | 308 |
| analysis_only | 65 | **0** |
| out_of_scope | 751 | 751 |
| untouched | 0 | 0 |
| 合计 | 6369 | 6369 |

- Round 635：8 子代按**字节均衡**分组（不按个数）处理最后 65 个 T2（1547–6130 B，总 154,907 B）：
  - **LF** 13 个（4A3810…503820，1547–1650 B）
  - **LG** 12 个（4B1BA0…4AF7A0，1669–1838 B）
  - **LH** 10 个（4991A0…4BB410，1880–2082 B）
  - **LI** 10 个（447980…42D2E0，2096–2270 B）
  - **LJ** 8 个（570AC0…4D9CF0，2413–2844 B）
  - **LK** 6 个（4747E0…477950，2947–3555 B）
  - **LL** 4 个（4AB8C0、422310、44C430、57CE90，4454–5027 B）
  - **LM** 2 个（50A3B0 5710 B、4DC790 6130 B）
  - **65/65 verified**，0 partial。
- `cargo test --workspace`（见 `build/recon/agent_round635/lead/cargo_test_workspace_final.log`）。
- 新模块：`retail_dump_align635_{lf,lg,lh,li,lj,lk,ll,lm}.rs`。
- **注意**：`analysis_only=0` **不等于整体完成**：仍有 308 个 partial（缺证据/需新采集）、阶段 1 的 45 gap、阶段 4 仍 partial（默认路径 extra 1821、debug env 未 promote）。**

## 2. 两次 DSH 崩溃（OOM）与恢复

- 12-24 11:57 第一次崩溃（wait_agent 中断）；12:15 恢复后继续，12:20 左右第二次 DSH 崩溃（Windows OOM）。
- 根因：**crates/nfs4-engine 现为 710 个 .rs / 39 MB / 105 万行 / 9945 tests，全部在一个 lib-test crate 里**；每次 `cargo test` 都整 crate 重编（dev profile opt-level=1 + 完整 debuginfo + 256 codegen units → 单个 rustc 峰值 1.4 GB+）。8 个子代各用独立 target 目录**同时跑 cargo test**（加上 lead 一次并行跑 6 个测试）→ 提交内存耗尽 → Windows OOM 连带 DSH 被杀。
- 恢复做法（第二次崩溃后）：
  - 先查 `git worktree list` + 各 worktree `git status`：lf/lh 已集成，lg/li/lj/lk/ll/lm 未提交或未修完。
  - **测试全部串行**：`CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0`，一次只跑一个 worktree 的定向 filter。
  - lg（13 tests 已过，只缺 ledger）、li（2 失败）、lk（1 失败）、lm（2 失败 + 缺 ledger）各派 takeover 修。
  - lj/ll 那个备忘：worktree 测试通过但**千万别只 cherry-pick 旧 commit**（未提交的修改要一起 commit，否则 main 里测试会挂 — R634 的 lb 也是这个坑）。
- **继续执行建议**：任何时刻最多 1–2 个 cargo 编译同时跑；子代 prompt 里加 `CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0`，并提醒别并行编译；lead 统一串行跑 `cargo test --workspace`。

## 3. Round 635 重要数值/纠错

- **LF**：13/13 7/7（20900 B）；255 obs；`R635LF_503820_FIELDS` 81 项车辆参数表。测试 14。
- **LG**：12/12 7/7（20717 B）；211 obs。
- **LH**：10/10 7/7（19710 B）；195 labels；Capstone 修 4991A0 行表 {3,5,5} case7 参数（0x49985C/875/893: edx/ebx 8/0,3/1,4/1）；4C5A30 complete(0,2,1,7)→cac=3/ca8=24；541D50 grid cell idx 36*col+9*row，cell(1,0)=0x8B103C；433EA0 quad corners [1,0,3,2]，node 192/align32；4BB410 pct rounding。
- **LI**：**529580 的 clip 函数是 `1/z` 原始位 vs 680F94（bit16 = 倒数深度）不是 y>=zmax**；42D2E0：v21=clamp((v43*(v35+40))>>7,0,127)、v42=(v21*v41)>>7 → (127,0,127)=38（旧 63 算术错）。**发现同型疑似错**：`retail_dump_align634_le.rs::r634le_535b40_clip` 也用 `y>=zmax`（0x535E9B 同是 word+0xC vs 680F94），断言恰好绕过错误分支 → **待复查**（记在这里，下一轮可查）。
- **LJ**：测试曾 link.exe 0xc0000142（崩溃噪声），重试 9 passed。
- **LK**：477950 的 729284 是 dump-varying [1,1,1,1,1,0,1]（dialog=0），新增 degree_branch；6/7 走 degree。
- **LL**：4 个全 7/7。
- **LM**：2 个全 7/7（5710 B / 6130 B）。纠错：gain `x>0.25?1:4x`；phase 期望 (7,'5','5')→(22,32)、(7,'9','0')→(0,1)、pairfinal item8 tick559→(15,32)；size factor `max(x,0.25)*0.3`；alpha 198/128 by ctx451；x87 fistp ties-even alpha(1,255,0.7)=178；`sub_547250 = atan2(x,y)`（turn 用 sum_x.atan2(sum_y)；dump cos=−0.56494647@81A574、sin=0.82512760@81A570）；投影 [37,43,49]；4DC790.col4 逐 dump 向量；drawn_p=[2,3,4,5,6,7]。

## 4. 下一步（自动继续）
1. **308 个 partial**：需要 `capture_plan` 的新采集（post-race results overlay：853B74/7C4BE4==2 → 511320→51EEA0→51E990；4D8050/430450 自然态全 0）或更精细的运行时观测。Stage1 剩 45 gap（44 需新采集）。
2. **阶段 4**：默认路径 extra 1821、raw-bit 仅 40% exact、debug env 未 promote；`NFS4_RETAIL_DEPTH`/sector/road/layer 等 debug 栈要按反编译规则 promotion。
3. **代码精简（用户 2026-12-24 提问）**：nfs4-engine 1,059,771 行里 524 个 `retail_(dump_)align*.rs` = **1,000,210 行（94%）**；真正运行时代码（190 文件）59,561 行。其余 crate ~20K 行。可考虑：观测常量表移到 JSON/数据文件 + 通用 harness；把 alignment 语料拆到独立 crate 或 feature gate；合并重复 dump 观测（853B5C 等同一全局在几十个模块重复）。做之前要保证 `docs/FUNCTION_ALIGNMENT.md` 的 rust_impl 路径与 5310 行 ledger 仍有效。
4. 验证 `li` 发现的 `r634le_535b40_clip` 疑似同型错。
5. 每轮结束清理 worktree/target（`build/tmp/wt_round635_*`、`*_target`）。
