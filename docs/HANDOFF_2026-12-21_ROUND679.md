# Round 679 交接：**阶段 1 清单全部 `[x]`**（最后两项收尾）；**阶段 2 退出门槛按账本口径通过**（带 caveat）；STAGE4 文档 → R678 final

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial（pending P208），阶段 5 未开始。HEAD 前 `09a77ec4`。本轮 **docs-only**（无 code/gate 改动）。

## 1. 计数 / 测试
- inventory **verified 5618 / partial 0 / analysis_only 0 / out_of_scope 751**（6369）。
- 阶段 1 layout **698 fields / 3508 covered / 0 unknown / 0 gaps**（Racer 552/2772 100%）。
- 本轮无代码改动（git diff = 3 个文档）；code 层测试最近一次 388 passed（R678）。
- `check_doc_links.py` 420 links OK；`check_alignment_policy.py` OK。
- 合并：`7d8e99a1`→`b6bc92b5`（PHASE_GOALS）、`54faff40`→`5a261ac7`（STAGE4 文档）。

## 2. 阶段 1 收尾（s1-closeout679 `7d8e99a1`→`b6bc92b5`）— `PHASE_GOALS.md` 未勾选项 0
- **二级对象（剩余）→ `[x]`**：quantify 698/3508/0/0；CameraPose 68=400/400（37 verified/31 inferred；尾部 lens_distance_bias/gain、kind10_tuning_0x160、blend_* 等已入 YAML+golden）；RacerInfo 25=112/112（0x1c roster_flags；0x24 driver_profile_flag_0x24 inferred，唯一 reader sub_4D1C80:185；0x30 driver_profile_word_0x30 inferred）；**0x40..0x54 仍是中性名 ai_tuning_*（语义参数名 UNKNOWN）**；object_refs 33 nodes/61 edges，4 arrays + 4 pointer_arrays + 5 instances + VRoad 1087；两个 golden 552/25/68 keys。
- **驾驶输入（非零模拟量）→ `[x]`**：R676 `live_series.json` 1867 行：tick519 in_throttle/throttle_request=255 → throttle_input 16→…→255（每 2 tick +16，tick549 达 255）→ throttle_amount=min(input/255,1) 0.0627→1.0（**1867/1867 公式吻合**）→ speed 0.0755@519 → 30.519455@1071；in_steer 自 tick773 非零 127/128（9 段 540 行）。仍缺 brake 非零（全 0）与真实手柄模拟轴。
- **退出门槛注意**：上次 `extract_memory_dump.sh` run（agent_round368，2026-12-20）EXIT 0、manifest 269/269 OK，但 **extracted 输出是旧 schema（Racer 190 fields、CameraPose 61、RacerInfo 23）→ stale**，缺 R663–R678 的 ~362/7/2 字段；object_refs 还有旧 unknown。**需在允许 cargo 后重跑 `bash scripts/extract_memory_dump.sh build/rdc/pairfinal.full.bin build/recon/extracted/pairfinal_phase1` 并复核 extracted 552/68/25 → 才能说 "当前 HEAD 重新 extract exit 0"**。
- 另：`docs/DUMP_UNKNOWN_GAPS.md` §8 旧 watchpoint 清单仍写 CameraPose 26 inferred / RacerInfo 0x24/0x30（旧）— 以顶部 R678 blockquote 为准，待清理。

## 3. 阶段 2 收尾审计（s2-closeout679，报告 only）
- **按 PHASE_GOALS 写明的退出门槛：通过（按当前账本口径）**。
  - total 6369 = verified 5618 + out_of_scope 751；partial 0、analysis_only 0、untouched 0；oos = lib 514 + thunk 243 − both 6；verified 中 lib/thunk 0；decompiled_ok 6369/6369；missing_ledger_names=[]；inventory 重建与 HEAD 逐字节同。
  - `check_alignment_policy.py` rc 0；`audit_out_of_scope.py` 40/40 OK。
- **必须登记的 caveat**（不能写成“5618 verified 无任何 caveat”）：
  1. `sub_44DFD0` 状态格是 `verified（gstate 8/8；pairfinal 3/8 partial-lag）`，inventory 按含 `verified` 子串计为 verified（gstate 8/8 位型全等；pairfinal 3/8 最大差 0.01333 tick lag）。
  2. 启发式扫：205/5624 条 verified 行证据末尾仍有「缺口/未观测」字样；43 条说剩余分支仅合成单测/scratch oracle；`sub_4F4590` 未闭环等；`sub_413420/4860C0/551720` 残留“整体/保持 partial”文字。
  3. verified 中 4240 条 category=unknown（2686 有启发式 hint、1554 无 hint）— 不阻塞 exit，但不能当语义完成度。
  4. policy 是静态 token 检查，不证明测试跑过/全分支覆盖。
  5. 账本卫生：5624 verified 表行 vs 5618 唯一名（6 重名）；17 个名字保留旧 analysis_only 行；sub_44DFD0 行未转义 `|` 列错位。
  6. PHASE_GOALS 阶段 2 段仍引用 Round592 旧计数；若要正式宣告完成建议加 closeout blockquote。
- 报告 `build/recon/round679/s2_closeout_REPORT.md`。

## 4. STAGE4 文档 → R678 final（`54faff40`→`5a261ac7`）
- `docs/STAGE4_STATUS.md` +82/−68 (251 行)、`docs/STAGE4_FINAL.md` +172/−79 (802 行)：
  - current default = **canonical tick451 overlay 新基线**（numeric+raw PASS 7、pending 只剩 P208；w2880 逐字段同；run8 numeric 8/8 raw pending [P208]；旧 v6d default 6/8 标历史）；Stage1 698/3508/0/0。
  - oracleaudit 逐项表（7 组 0/7 有同 run 同 tick 直接内存）；exitcheck E0–E4 仍 partial，最小收口 6 项加 R678 状态（② default P207 已闭合，①③④⑤ 开放）。
  - FINAL 新增 §1.1a canonical default 数字表、§2.6 oracleaudit 表；§7 加 canonical gate 复现命令块。

## 5. 下一步
1. **重跑 extract_memory_dump.sh**（cargo 允许；`build/rdc/pairfinal.full.bin` → `build/recon/extracted/pairfinal_phase1`）→ 核对 extracted 552/68/25、object_refs unknown 归零 → 阶段 1 退出门槛才算完全满足。
2. 阶段 2：可写 closeout blockquote 到 PHASE_GOALS（带 caveat 清单），或先清理 caveat（sub_44DFD0、205 行等）。
3. 阶段 4：P208（UNKNOWN/oracle anomaly），oracle-derived state，最终 HEAD gate/present 重跑。
4. 清理 `build/tmp/wt_round679_*` 与 target。
