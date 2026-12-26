# Round 636 交接：代码梳理（1）— 对齐语料拆出 `nfs4-align` crate + 共享 common 抽象

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-24。用户新指示：**先把代码彻底做梳理、抽象、精简，同时要保证可以继续进行逆向对比**；可多开子代理、每子代多做几件事，但并发编译进程不能太多（防 OOM）。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。

## 1. 结果（HEAD 前 `2eda8e73`）

上一轮（R635）末：**verified 5310 / partial 308 / analysis_only 0 / out_of_scope 751**，`cargo test --workspace` 10306 passed。
本轮**代码结构**：

| 变化 | 数值 |
|---|---:|
| 对齐语料从 `nfs4-engine` 搬到新 crate `crates/nfs4-align` | 684 个 .rs（676 个 `pub mod` + 8 个 `*_consts.rs` 被 `include!`）|
| 搬迁行数 | 1,022,772 行（nfs4-engine 原 1,059,771 → 40,187 行 / 32 文件）|
| `nfs4-align` 现 | 1,020,136 行（含 common.rs），**9836 tests**（全部通过）|
| `nfs4-engine` 现 | 40,187 行，**208 tests**（通过）|
| `cargo test --workspace` | **10306 passed / 0 failed**（log `build/recon/agent_round636_lead_workspace_test.log`）|
| ledger `rust_impl` 路径替换 | 5,487 处 `crates/nfs4-engine/src/retail_{dump_align,state_ops,align_batch,align_upgrade}*` → `crates/nfs4-align/src/...`（`docs/FUNCTION_ALIGNMENT.md`）|
| policy | `check_alignment_policy.py` OK：verified 5310 / partial 308 / out_of_scope 751；doc links OK |

**新 crate 布局**：
- `crates/nfs4-align/Cargo.toml`：依赖 `nfs4-engine`（path）+ `serde_json.workspace`。
- `crates/nfs4-align/src/lib.rs`：676 个 `pub mod` + `pub mod common;` + `#![allow(clippy::all)]` + 警告 allow。
- `crates/nfs4-align/src/common.rs`：`DUMPS: [&str;7]`、`FnMeta {name,ea,size,sha256,fnv64,semantic,test}`、`ObsRow {label,ea,vals:[u32;7]}`、`obs(&[ObsRow],label)->[u32;7]`。
- 批处理脚本改：**59 个 `*Fn` struct → `pub type XFn = crate::common::FnMeta;`；49 个 `*Obs` struct → `ObsRow` alias；240 个 `*_DUMPS` 常量 → `= crate::common::DUMPS;`**（约 −1,903 行）。
- 跨 crate 引用修正：24 个文件里 `crate::retail_math|retail_misc|retail_getters|view_cache|input|control` → `nfs4_engine::...`；`retail_state_ops151.rs` 的 `super::retail_math` → `nfs4_engine::retail_math`。
- `AGENTS.md` 仓库地图加 `crates/nfs4-align` 一行；`crates/nfs4-align/README.md` 说明模块结构/kit/ledger 路径/串行测试规则。
- `Cargo.toml` members 加 `crates/nfs4-align`；Cargo.lock 更新。

## 2. 代码构成（精简前实测，供后续继续）

- 对齐语料 1,022,772 行 / 684 文件，占 nfs4-engine 96%；其余 32 文件 40,187 行是真运行时。
- 语料行分布：tests 区 447,012 行 (43.8%)；顶级 const 表块 167,629 行 (16.4%)；assert 行 127,152 (12.4%)；注释 89,480 (8.7%)；空行 51,989 (5.1%)。
- 形态高度异质（多轮子代各写各的）：只有 240 个模块有 `_DUMPS`，59 个 Fn struct 匹配标准 7 字段，49 个 Obs struct 匹配 (label,ea,vals)。**不要试图一次性重写全部**，下一波可按模板分批。
- 进一步精简候选（未做）：
  1. 把 ObsRow 表的 struct literal（49 个模块里 74 个表、5053 项、25,347 行）压缩成 1 行/项的宏（可省 ~20K 行）；
  2. 合并重复 helper（`fn obs(label)`、`close`、`d2` 等几乎每模块重复）；
  3. 统一较早批次的 Obs 形态（label/ea/bits、label/vals 等 17 种字段组合）；
  4. 把 214 个模板化模块继续向 `common` 抽象收敛。
- **每轮改完必须**：`CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 cargo test -p nfs4-align --lib`（串行！一次重编 ~5 分半、峰值 ~1.4 GB），再 `cargo test --workspace` 一次。**别 8 个子代同时 cargo test**（12-24 两次 DSH 崩溃的根因）。
- 子代做「编辑型」重构时可以不编译；lead 统一在 main 上串行验证（本轮即是此模式）。

## 3. 继续逆向对比的工作流（不变）

- 新函数 / partial 解锁：用 `tools/research/dump_align_kit.py`（7 dumps、code_pin、row/write_ledger），模块放 `crates/nfs4-align/src/retail_dump_alignNNN_xx.rs`，在 `crates/nfs4-align/src/lib.rs` 加 `pub mod`。
- ledger：`docs/FUNCTION_ALIGNMENT.md` 的 rust_impl 写 `crates/nfs4-align/src/<module>.rs::tests::<test>`；policy 检查照旧。
- R635 遗留待查：`retail_dump_align634_le.rs::r634le_535b40_clip` 疑似同型错（`1/z` 位 vs `y>=zmax`；0x535E9B 同是 word+0xC vs 680F94）。

## 4. 下一步

1. 继续代码精简（上面 1–4 项），每波改完串行 `cargo test -p nfs4-align --lib` 验证（9836 tests 必须保持全过）。
2. 之后回到五阶段主线：308 个 partial / Stage1 45 gap / Stage4 debug env 未 promote（默认 extra 1821）。
3. 提交前 `python scripts/check_alignment_policy.py`、`python scripts/check_doc_links.py`。

## 5. 本轮 commit 链（供回溯）

- `da164ffd` refactor: extract 684 dump-alignment modules into crates/nfs4-align
- `4a073bc3` refactor(align): shared common::{DUMPS,FnMeta,ObsRow,obs} + aliases
- `710802bc` docs(align): nfs4-align README + AGENTS map; crate-level allow
- （handoff 提交在其后）
