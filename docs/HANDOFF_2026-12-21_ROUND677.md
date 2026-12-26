# Round 677 交接：Stage1 → **680 fields / 3454 covered / 54 unknown / 9 gaps**（全部 Racer，max 16B）；阶段 4 exit 审计仍 partial

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial，阶段 5 未开始。HEAD 前 `8cf57eff`。

## 1. 计数 / 测试
- inventory **verified 5618 / partial 0**。
- 阶段 1：collisionparse（5 字段 17B：0x1A7 padding、0x1FC lap_count、0x200 lap_wrap_balance、0x204 road_surface_grip、0x228 reserved）+ gap677（22 字段 80B：0x28 surface_grip_factor 0.87、0x2C velocity_damping_factor 0.98、0x30 surface_type_index；0x6BC..0x6E4 AI driver 12 字段；CameraPose 3 个 gap 闭合；RacerInfo 2、AgentBlock 2；AgentBlock 0x1C 改名 join_count_mode1）→ **fields 680 / covered 3454 / unknown 54 / gaps 9**；Racer 534 fields / 2718 covered (98.05%) / 54 unknown / 9 gaps；CameraPose 68/400/0/0；RacerInfo 25/112/0/0；AgentBlock 19/104/0/0；instance unknown **432**；max gap 16B。
- 剩余 9 个 Racer gaps：0x7..0x8、0x2B4..0x2BC、0x2C0..0x2D0、0x44F..0x450、0x4F0..0x4F4、0x4F8..0x500、0x504..0x50C、0x5E0..0x5E4、0x5F0..0x5F4。
- `cargo test -p nfs4-engine -p nfs4-assets -p nfs4-gfx -p nfs4-memory --lib` **388 passed**；python memory_recon 167 OK；dump_state --check 两个 golden OK；policy/doc links OK。
- 合并：`33f2ca5f`→`33f2ca5f`（statusdoc677）；`d47f1bfc`→`588743ce`（collisionparse）；gap677 先 389561ea 与 collision 18 文件冲突 → 让 gap677 rebase → `daaa6caf`→`79a10b46`（并集 680/3454/54/9）。
- 注意口径：HANDOFF676 写“唯一 pending P208”只对 **run8 raw** 成立；default numeric pending [P207,P208]、w2880 numeric pending [P208]。exitcheck 已指出；STAGE4_STATUS 的表述正确。

## 2. 阶段 4（无 engine 改动 → gate 数字同 R672）
- default numeric/raw 6 PASS pending [P207,P208]；w2880 numeric/raw 7 PASS pending [P208]；run8 numeric 8/8 raw pending [P208]。
- 文档 → R676（`33f2ca5f`）。

### 2.1 s4-exitcheck（无 commit）：阶段 4 退出条件审计 → 仍 partial
- 逐条：E0（memory replay 0 差）满足；E1 独立重建 部分；E2 draw 级数值对账 部分；E3 present 对比报告 部分；E4 退出门槛 未满足。
- **结论：不能宣告阶段 4 完成**；三份 gate 都 ready=false。
- 最小收口清单：① 闭合 P208（run8 同-run hook tick450 找不到就明确 UNKNOWN/oracle anomaly，不能静默放宽 raw）+ 让 default/w2880 的 P208 可比并通过；② default P207 3840 的 hud_main 816→868；③ oracle-derived state 逐项内存化或列 UNKNOWN；④ 最终 HEAD 重跑三 gate 至 ready=true；⑤ 最终 HEAD 重跑 4K present 并报告；⑥ 文档同步 + 修正措辞。
- 注意：default/w2880 的 P208 是 UNTRACKED_NOT_COMPARED（best overlap 5/106、counts_equal=false）——即使 run8 过，这两个配置仍需让 P208 可比。

### 2.2 s1-collisionparse：collision event family 证据 + 5 字段
- `collision_event_code` 32-bit：`(v & 0xEFFF0000)`=event family，`v & 0xFF`=sub-code。
  - **0x40004 = 0x40000 | surface_class**：sub_45E2B0:27-28（racer+0x1D4<0 门）→ sub_45CF20:282-284（VRoad +80/+81 class，0/≥8 回退 4）→ v83|0x40000；racer0 0x1D4=131=0x83。低 byte=4 有歧义（真 class4 或回退 4）。
  - **0x50005 = car-to-car**（sub_45B4C0:171,203）；probe 中仅 tick1000（4↔5）、tick1378（3↔4），collision_other_racer_ptr 互指，strength 各侧不同（2.2417/2.6984、2.1075/2.1918）。
  - 0x40004 ×386 全为 racer0，129 ticks（838..1482，主节奏每 2 tick 一次），strength 0.037137..25.036608（max@1322），随时间衰减；同 tick 三 probe site strength bits 一致。
  - probe 是帧内瞬态（sub_44DDD0 末尾清零）；400/1095 cap 后 695 条未知。
- 新字段：0x1A7 airborne_flag_reserved（padding）、0x1FC lap_count、0x200 lap_wrap_balance、0x204 road_surface_grip（查表 VA 0x5C0820 = 1.0,1.0,0.75,0.8,0.98,0.8,0.75,0.95）、0x228 prev_road_node_reserved。同步 collision fields evidence。

### 2.3 s1-gap677：22 字段 80B + 其它 layout 收尾
- Racer 0x28 surface_grip_factor、0x2C velocity_damping_factor（reader sub_4F39C0）、0x30 surface_type_index（sub_4F4A20 a10/a9 + sub_431550 0.87/0.67/0.75/0.8）。
- 0x6BC..0x6E4 12 字段（ai_driver_state/prev_state/flags 2B/reserved u16、ai_slot_index、reserved、ai_action_index、ai_action_cooldown_tick、reserved、ai_radio_message_cooldown_tick、ai_state11_deadline_tick）证据 sub_4031F0/4047A0/404CC0/40BDF0/4013B0/401600/4017D0/403430/402400/40C310/413E80。
- CameraPose 3 gap 闭合（0x10 reserved、0xDC reserved、0x160 kind10_tuning_0x160 f32 0.136 kind10 only）；RacerInfo 0x24 driver_profile_flag_0x24、0x30 driver_profile_word_0x30；AgentBlock 0x24 join_count_mode3、0x60 unused_reset_word_0x60；AgentBlock 0x1C 改名 join_count_mode1（旧名 mode0 是 off-by-one）。

## 3. 下一步
1. 阶段 1：剩 **9 个 Racer gap**（max 16B）——多为 wait/watch 型；静态可能到顶。
2. 阶段 4：按 exitcheck 的最小清单；P208 仍 UNKNOWN/oracle anomaly（多次独立 run 无 hybrid）。
3. 清理 `build/tmp/wt_round677_*` 与 target。
