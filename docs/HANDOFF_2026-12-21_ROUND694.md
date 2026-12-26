# Round 694 交接：**账本卫生完成（46 math pipes 转义、NUL 9→0）**；**committed canonical gate 刷新到 gatespec 后格式（+20 new leaves）**

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。HEAD 前 `e8b3b166`。本轮 2 commits（docs/ledger + gate data）。

## 1. 计数 / 测试
- inventory **verified 5618 / out_of_scope 751 / 6369**；policy OK；doc links OK（474 links/435 md）；audit_out_of_scope 40/40。
- 合并：hygiene `6527e76c`→`5aa838e4`；gateart `42e1741b`→`91189ea3`。

## 2. s2-hygiene694（`6527e76c`→`5aa838e4`）：账本卫生完成
- `docs/FUNCTION_ALIGNMENT.md`：11 个 verified 行 46 个 math `|` → `\|`（escape-aware 列数异常 11→0）；9 个 literal NUL bytes → 可见 `\0`（保留语义；NUL 9→0；grep 不再视二进制）。
- ledger sha a7f7a921…；`function_inventory.py` 6369 = 5618 + 751（不变）；policy OK；audit 40/40；verified 行 5618 = 5618 unique。
- 205 trailing caveats：仍 205（43 synthetic、4 legacy partial tail）；清单 `build/recon/round694/s2_hygiene694_trailing_caveats.{md,json}`；未改 evidence 措辞。
- 注：`sub_44E150` 仍留「已分别标 partial」旧措辞（不在 205 名单内，未改）。

## 3. s4-gateartifact694（`42e1741b`→`91189ea3`）：committed gate JSON → gatespec 后格式
- `docs/data/round678_canonical_gate_result.json` 换成 `build/recon/round693/s4_gatespec693_canon_gate.json`：sha **0f745396…**，75,594 B（旧 R689 verify 5702abb2… 72,617 B）。
- old→new leaf：1688→1708；+20（10×v4_specular_enabled_vertices=0、10×v4_specular_enable_metadata_aligned=true）；change 47（1 trace path、36 hashes、10 spec_semantics 串、0 other）；numeric/bool/status 0 diff；outcome 不变（numeric+raw PASS 7、pending [P208]）。
- manifest → round694（trace = round692 canonical trace sha 077a1dac…、env 1f23df5e…、gate script 8fd4a174…；working sha 34947b5a…）。
- docs 更新（current sha → 0f745396…；旧值标 history）：STAGE4_STATUS/FINAL/PHASE_STATUS/CLOSEOUT/STAGE5_FINAL。

## 4. 下一步
- P208 1 ULP 仍是唯一 numeric pending；参考观感未达最低通过。
- 清理 `build/tmp/wt_round694_*`。
