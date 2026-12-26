# Round 697 交接（goal tick451 收尾 第 2 轮）：**livery 两个 index 拆开：C10/C11=最近 paint idx，C12/mask=RacerInfo+0x6C driver id（by name）→ 4K MAE 0.7231→0.7212，车区 share 0.441%→0.173%，349 个新 >16 全修好**

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。BASE 前 `772936fe`。goal 第 2 轮。

## 1. 本轮结果
- 反编译：`sub_4EF920 → sub_4EF310(fce,paint)` = nearest-paint palette idx → **C10/C11/alpha**（R696 的 choose_palette_index 对的）；`sub_508610 → sub_40A500(racer)` 读 `RacerInfo+0x6C` = driver id → **C12/mask**（R696 错把最近邻也用于此）。
- `+0x6C` = ai_driver_profile_id；`sub_4C3B10`/`sub_409F60`：driver id 池 → name（`0x5ABC80` 16 行：Ace,Scream,Gotcha,Bully,Sleepy,Bogey,Wild1,Shield,Smooth,Trigger,Blue,Moose,Blender,Fancy,Sterno,DedBeat）。同一 id 既决定 name 又当 C12/mask idx → **name→idx 固定**。
- 证据（s4-roster697，1 次受控 launch）：R697 tick451 快照 8/8 name→idx（River0, Wild1 6, Ace0, Bully3, Bogey5, Gotcha2, Scream1, Sleepy4）；R683 7/7（Gotcha +0x6C 被 896B read 切掉，本轮补读）；pairfinal 8/8。R505 roster 反推 rival1..7 idx=[0,1,2,3,4,5,6]。car_paint_color (+0x28) **不按 name 固定**（per (profile,model)，4 run 19 组一致）→ paint 仍用 raw_ad4 HSV。
- **修（`d59b8437`→`a1fab08d`）**：`retail_car_tint.rs` 加 `DRIVER_TABLE_NAMES[16]` + `driver_index_for_name()`；`tint_rival_texture_hsv(..., driver_index: Option<usize>)`：C10/C11/alpha 仍 nearest idx，C12/mask 用 driver_idx（None ⇒ R696 旧行为）；lib.rs 读 `NFS4_CAPTURED_RIVAL_PALETTE_IDX`；main.rs overlay: tick451_racers[1..] grid_slot → hud_opponents name → driver_index_for_name，7 个全解析才设 env（否则回退）。2 新单测；engine tests **274 passed**。
- **4K present (B) 修后**：MAE **0.721166651**（R696 0.723110653）、PSNR **38.472363**、diff **774,214**、max **106**；band y960–1200 mean **0.011253**、share **0.173%**、diff 18,381、>16 **102**、>64 **7**；R696 的 349 个新 >16 全修好（BMW5 325→0、FF50 24→0）。
- **残余 102>16 / 7>64**：R696 前旧残差的严格子集，bbox x1827..2150 y962..1064，topmost P327 78 / P447 24（>64 全 P327），非 palette idx，未归因。
- canonical default gate 7/7 numeric+raw PASS 不变、pending [P208]。
- band share：y240–480 64.263%、480–720 34.837%（云带）、960–1200 0.173%、三带 99.273%。
- 文档：`TICK451_PRESENT_BASELINE.md` + STAGE4_STATUS/PHASE_STATUS/STAGE4_FINAL/STAGE5_FINAL（`5e71b081`→`09222c4c`）。doc links 494 OK。
- 工件：`build/recon/round697/`（s4_paletteidx697_*、snap_tick451.json、s4_roster697_*）。

## 2. 下一步（goal 未完成）
1. 残余 102 px（>16）→ 进一步归因（P327 78 / P447 24）：可能 AA 边缘 / 小部件 / 某 draw 的 shader 细节。
2. 之后写最终收尾文档：除 per-run 云外是否 0 差异。
3. 清理 `build/tmp/wt_g697_*`。
