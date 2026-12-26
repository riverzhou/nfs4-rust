# 状态算子对齐交接（2026-12-19，Round 306）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

本文件记录 Round 181–306 的增量工作，不改变五阶段验收口径；阶段 4 仍未闭环，
阶段 5 仍未开始。当前 HEAD `4d55d08`，工作树干净。

## 本轮段结果

- `function_inventory.json`：verified **1364** / untouched **4254** /
  out_of_scope **751**（total 6369）。Round 180 结束时为 verified 1139，本段净增 225。
- `cargo test --workspace`：**595 passed，0 failed**（日志
  `build/recon/test_workspace_phase_reset.log`）。
- 文档中的数值测试计数为 **345**；phase 文档列出
  `retail_state_ops91` … `retail_state_ops158`。
- clippy（放行 nfs4-gfx 4 条既有 warning 后 `-D warnings`）、
  `scripts/check_alignment_policy.py`、`scripts/check_doc_links.py`、`git diff --check`
  全部通过。

## 值得保留的对齐内容

- 打包颜色/查表内核：`sub_56BB50`（packed1555）、`sub_56BC40`（nibble复制）、
  `sub_579CF0`（四象限sin/cos查表）、`sub_579DA0`（小角线性修正）、
  `sub_506620`（四路signed16舍入插值）、`sub_502600`（有符号field阻尼）。
- float-pair符号解码组：`sub_57BD00`、`sub_57C1C0`、`sub_57C0D0`、`sub_565D00`
  （常数 `0x5AB42C=12582912.0`、`0x5AB444=0.001953125`、`0x5AAA54=0.5`）。
- `sub_512690`：6308B全局快照复制后保留三段live区间（0xC len3868、0xFF4 len66、
  0x1036 len98），再写5个标量。
- `sub_53D690`：36B表项的field4写入与28B复制/清零（memset长度0x1C来自capstone）。
- `sub_547250`：x87顺序经capstone确认是 `atan2(a1,a2)*constant`；`sub_579DA0`的
  低角字段 `a1&0x3F` 也由capstone确认。
- `_plib_free__0_0`、`_plib_malloc__0_0`：解析器原先只认 sub_/nullsub_，现在
  `function_inventory.py` 与 `check_alignment_policy.py` 都按台账首列反引号函数名解析。

## 诚实限制

- 新增条目多数是小型纯算法、状态算子或薄wrapper。涉及外部callback/OS结果的行
  在台账末列明确写“参数化/副作用省略/返回值未定义不建模”，其已验证的是控制流与
  状态变换；并不等于这些外部行为已端到端集成验证。
- 阶段 2 仍为 partial：仍有 4254 个 untouched 非 lib/thunk 函数。
- 阶段 4 仍卡在 memory camera + retail depth 的可见性/overdraw 对账：
  baseline agree 0.902778、engine_only16、both293最浅z平均差0.404132，
  最新负证据见 [STAGE3_COUNTDOWN.md](STAGE3_COUNTDOWN.md) 末尾。
- 阶段 5 未开始；目标不能标 complete。

## 继续入口

```bash
python tools/analysis/function_inventory.py
python scripts/check_alignment_policy.py
python scripts/check_doc_links.py
cargo test --workspace
```

优先补阶段4真实发车倒计时场景的同帧 Vulkan 对账与剩余可见性/场景几何规则；
若继续阶段2，应从 `docs/data/function_inventory.json` 的 untouched 中取未做过者，
新函数先确认之前没有 verified 行，再按数值断言或明确副作用限制升级。
