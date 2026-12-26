# Round 693 交接：**gate 加 v4 spec flags bit3 检查（防 false-pass）**；**阶段 2 账本卫生清理（5618 行=5618 唯一名，0 analysis_only）**

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。HEAD 前 `d6151b58`。本轮 1 工具 commit + 1 文档/数据 commit。

## 1. 计数 / 测试
- inventory **verified 5618 / out_of_scope 751 / 6369**；阶段 1 layout 698/3508/0/0；policy OK；doc links OK。
- 合并：gatespec `920dcd02`→`6ccd278c`；hygiene `288c4be6`→`002ee83d`。

## 2. s4-gatespec693（`920dcd02`→`6ccd278c`）：gate 严谨性
- `stage4_v4_gate.py` 新 helper `expand_specular_enable_vertices()`：展开 v4 draw metadata flags bit3 (0x8) × vertexCount（对齐失败 fail-closed）。
- `full_candidate_stats`: `v4_espec_on`；`spec_on = eng_spec_on or v4_spec_on` → **只有两边都 bit3 clear 才忽略 spec**。新统计 `v4_specular_enabled_vertices`、`v4_specular_enable_metadata_aligned`；spec_semantics 文本更新；阈值/配对不变。
- self-test 加两边 cases；`--self-test` PASS。
- canonical default gate 重跑：numeric PASS 7、raw PASS 7、pending [P208]、raw pending []；leaf diff old→new +20 leaves（v4 specular 0/true）×10、10 个 spec_semantics 字符串；numeric/bool/status 0 diff。
- 反事实 P448：v4 meta flags 4→12（engine 仍 4）→ 旧 gate raw PASS（ignore）→ 新 gate **raw NOT_EXACT**（v4_specular_enabled_vertices 84）→ 防 false-pass 生效。
- 未刷新 docs/data gate JSON（top-level unchanged；新 gate JSON 在 build/recon/round693/s4_gatespec693_canon_gate.json）。

## 3. s2-hygiene693（`288c4be6`→`002ee83d`）：阶段 2 账本卫生
- 6 个重名 verified 行：丢弱留强（sub_403430/43A990/44EE00/40E340/4F64E0/4E9A50）。
- 17 个旧 analysis_only 行删除（这些名字已有 verified 行）。
- `sub_44DFD0` 行 6 个 `|` 转义 + 状态注记「verified（gstate 8/8 逐位相等；pairfinal 3/8 partial-lag 为 caveat，仍计入 verified）」；加 Round693 header note。
- `function_inventory.json` 重生成：functions identical，summary.ledger_analysis_only_names 17→[]。
- 结果：ledger **5618 行 = 5618 unique verified**（0 analysis_only、0 partial、0 重名）；`function_inventory.py` rc0 idempotent：6369 = verified 5618 + out_of_scope 751、decompiled_ok 6369、missing_ledger_names []；check_alignment_policy rc0；audit_out_of_scope 40/40。
- 残余（未做）：11 个 verified 行的 math `|` 仍转义不当（sub_4CA350:54、sub_455870:3793、sub_45C320:4039、sub_4D8050:4275、sub_4FB400:5437、sub_4010E0:5480、sub_44FC80:5512、sub_44E150:5772、sub_4F3640:5779、sub_403430:5783、sub_40E340:5788）；Round679 的 205 trailing caveats；9 个 NUL bytes 使 grep 视 ledger 为二进制。

## 4. 下一步
- P208 1 ULP 仍是唯一 numeric pending；参考观感未达最低通过。
- 清理 `build/tmp/wt_round693_*`。
