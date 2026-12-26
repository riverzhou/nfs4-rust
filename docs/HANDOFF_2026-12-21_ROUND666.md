# Round 666 交接：**P207 HUD-main subset 868/868 numeric+raw PASS**（w2880+hud_opponents）；HUD v4 locator 根因（vulkana 驱动被换）+ 新 tick451 buffer；Stage1 sound/wheel 54 字段

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial（pending P207/P208），阶段 5 未开始。HEAD 前 `6c1d9296`。

## 1. 计数 / 测试
- inventory **verified 5618 / partial 0**。
- 阶段 1（s1-gap666）：fields **426→480**、covered **2224→2472**、unknown **1284→1036**、gaps **42→44**；实例 unknown 10188→**8204**。
- `cargo test -p nfs4-engine -p nfs4-assets -p nfs4-gfx -p nfs4-memory --lib` **374 passed**；`dump_state --check` 两个 golden OK；`cargo build -p nfs4` ok；policy/doc links OK。
- 合并：textorder 与 minimapw 冲突（lib.rs/hud_formula_data）→ 手工组合（textorder 的 `hud_state` 调用改成带 `minimap_half_width` 的签名）+ 补回一个 `}`（`1ca84299`）；全部测试通过。

## 2. 阶段 4（default gate `build/recon/round666/lead_gate_truedefault.json`）
- numeric PASS：P327, P328, P447, P448, P537, P538；raw PASS：P327, P328, P448, P537, P538；pending：P207, P208；raw pending：P447。
- P207 default hud_main_subset：**816/868**（518 → 816，minimapw 线宽修好）。
- **加 w2880 + hud_opponents overlay（`lead_gate_w2880.json`）：P207 hud_main_subset 868/868 numeric PASS + raw PASS**（matched_vertices 2604，color/uv/raw 2604，v4_only/engine_only 0）——但 top-level `numeric_pass_pipelines` 仍不含 P207（numeric_gate_scope=hud_main_subset，不是 full pipeline），pending 仍 [P207,P208]。

### 2.1 s4-locator（`f70bce8f`→`63e4594e`，docs only）：HUD v4 locator 根因 + 新 tick451 buffer
- **根因**：`E:\NFS4\drivers\vulkan\vulkana.dll` 已从 R505–R517 的 **retail THRASH driver**（632,320B, sha 9c5afe8f…，现为 `vulkana.dll.retail.bak`）换成**项目 Rust THRASH driver**（1,125,376B, sha e9cb02ea…，`_THRASH_flushwindow@0` RVA 0x71230，会写 NFS4_THRASH_LOG）。R505 的 primary v4 buffer 是 retail vulkana 的 final VB（30,579×40B=1,223,160B, 539 draws；P208 cloud draw = records 93..405 的 312 条）；Rust driver 没有这个 buffer。
- **新定位办法**（已实测）：copy-only 把副本 vulkana.dll 换回 `.retail.bak`（E:\NFS4 未动）→ retail vulkana `sub_1003B640` 的 VB 基址来自模块全局 `vulkana_base+0x1095AF8`（primary）、`+0x10D8004`（mirror）、cursor `+0x1095A98`（record 数 ×40）。备选：480B anchor scan（run7）。
- **run8 得到新 tick451 primary buffer**：`build/recon/round666/s4_locator/run8/hud_buffers/primary_seq3720_tick451.bin` 1,223,160B sha **1dc1ede4…a280e2**（mirror 同字节），共 56 个 ticks439..463 primary+mirror；7/8 R505 full40 签名逐字节相等（第 8 条只差 spec 1.0→0.0）；anchor 480B exact；P208 312v cloud draw 在位；cloud grid per-run 随机（0 条相等）。tick450 F12 → RenderDoc frame4969；presentSeq 4207。
- 用 run8 tick451 当 oracle + 旧 round662 trace 跑 gate → numeric FAIL/UNTRACKED（跨 run rival paint K / 动画 HUD 本来不同）——**不是对齐结论**。新 oracle 需要配套的 engine state（rival paint 等）。
- 新 `docs/HUD_V4_LOCATOR.md`。

### 2.2 s4-minimapw（`26988590`→`b59e57ca`）：minimap 线宽 ×2 闭合
- retail `sub_10037F80` 返回 `qword_100945C8=H/480=4.5`（@2160，gated byte_11095ACD + caller 0x4DE8DF grid / 0x4EC6D7 route）但 `sub_10037FD0` 把它当**半宽** → quad 总宽=2·H/480=**9px**（正好 draw477 x=28..37/y=98.5..107.5）。
- journal1455 的 4.5 是**项目 Rust driver** 用 `width*0.5`（把 width 当总宽）← 驱动语义差，不是 state。4:3 reflow sub_10004F30 与线宽无关。
- 改：`retail_drawlinemesh_half_width(widescreen,H)`（H/480 if widescreen && >1.001 else 1.0）；`main_vertices_with_hud_state(row,W,half)`；grid/route/finish-bar 按中心 ±half 展开；lib.rs 传 `self.widescreen ? 2160/480 : 1.0`。+3 tests。
- Gate：HUD subset W2880 **534→832/868**（+298）；default 518→**816**。只剩 draw487 36 text。
- 备注：Rust driver `draw_line_vertices` 的 `*0.5` 是 driver parity bug，本轮未改（会改 journal/golden）。

### 2.3 s4-textorder（`82f8eb10`→`58b76997`）：opponent list 顺序/颜色 state
- 反编译：`sub_4CF010` 外层 i=1..8，内层找 `*(racer+0x2A4)==i` → 行序 = **rank (+0x2A4) 升序**（rank0 完赛者第二遍追加）；名字 = `*(racer+0x218)` → 0x70B driver record 的 inline name；颜色 `sub_4CEF70(8A590[racer+0x1E8])`（paint_hsv → V×4 clamp[24,255] → sub_4EE210；V<80 抬到 80）。raw palette 同时是 minimap marker tint（rows158..165）。
- tick451：rank=[8..1], grid_slot, paint_hsv → 顺序 River,Ace,Scream,Gotcha,Bully,Sleepy,Bogey,Wild1 的反序（rank 升序 = Wild1,Bogey,Sleepy,Bully,Gotcha,Scream,Ace,River），行色逐位 == draw487。名字只能从 UV 解码（tick451 capture 无 driver record）。
- 改：`retail_hud_formula_data` 的 `ffn640_text_spec` / `opponent_name_row_draw` / `opponent_rows_from_state`；`retail_car_tint.rs` 的 palette 函数；lib.rs 新 state `hud_opponent_rows`/`hud_slot_palette`（默认 None=旧 snapshot）；main.rs captured-overlay `hud_opponents`（grid_slot 的 {name, rank, paint_hsv}）。
- Gate：w2880 + hud_opponents：HUD subset 534→**570/868**（+36 text，0 bad vertex，color/uv/raw 1710/1710→1.0）；加 minimapw 后 **868/868 PASS**（合并后实测，见 §2）。
- **注意**：w2880 是 `NFS4_HUD_CANVAS_WIDTH=2880` env；hud_opponents 在 `build/recon/round666/tick451_state_overlay.json`（captured overlay）。

### 2.4 s4-multi666（无 commit）：6 tick 回归验证
- Round665 后 6 tick（451/453/459/460/461/462）P327/P328 仍 numeric+raw PASS（19665/5415 全 exact，failed=[]，z/rhw max 0）；与 Round663 逐字段相同；P537/P538 6 tick 全 PASS；HUD canvas width A/B：默认 3840→P207 518；2880→534（+16 marker）。

### 2.5 s4-markcaller（`743dd3c7`→`d030845d`，offline only）：marking caller probe
- 3 new files：`tools/memory_recon/markcaller_probe.js`、`capture_markcaller.py`、`analyze_markcaller.py`。
- 设计：按名 hook vulkana.dll 的 9 个 THRASH export（当前 Rust driver 与 retail RVA 不同，必须按名）；按线程跟踪 state1（setstate state&0xffff==1 的 value）与 settexture；draw 入口筛 state1∈{4098,4104}（slot1/slot7），也记录 4108/4289；记 `_ReturnAddress` → RVA → 函数名 + backtrace + 参数/顶点样本；`--launch` 用 menu_ready_launcher + 老 auto_race.py；`--dry-run` 已过（9 exports 都解析）。
- 下一轮命令：`python tools/memory_recon/capture_markcaller.py --launch --game target/tmp/retail665clean --out build/recon/round667/markcaller --states 4098,4104,4108,4289 --tick-start 440 --tick-end 460` 然后 analyze_markcaller.py。
- 本轮未 live run。

### 2.6 s1-gap666（`5ece9f56`→`c458acf4`）：Racer 0x82C..0xA18 关 54 字段 248B
- sound-event FIFO 196B：sound_event_count@0x83C + 8×24B records 0x840..0x900（sound_event_N_{action,id,group,variant,volume_q16,aux}），writer sub_448540，readers sub_427810/sub_428C40。
- wheel latch 52B：wheel_particle_state@0x9CC u8x4 + wheel_particle_point_0..3@0x9D0..0xA00 f32x3；writer sub_44AEA0，reader sub_44ADA0。
- 纠正：racer0 slot0 stale record [5,10,6,0,0,0]；wheel latch 3 dumps racer0 wheel2/3 逐位相同。
- 计数：Racer fields 287→341，covered 1516→1764/2772 (63.64%)，unknown 1256→1008，gaps 35→37；全 layout 480/2472/1036/44。
- 剩 0x82C..0x83C(16)、0x900..0x9CC(204)、0xA00..0xA18(24)；0xA00..0xA03 static 线索（sub_44AEA0 ← byte_5BFE1C）。

## 3. 下一步
1. **P208**：run8 有 tick451 v4 buffer（新 oracle），还需同 run 的 cloud grid（0x7C8B68/0x7C9354）——run8 有没有读？若没有，可用新 locator 脚本再抓一次（现在 HUD VB 定位已破，capture 完整可跑）；另需 run8 的 engine state（rival paint 等——跨 run 不同）。
2. **P207**：hud_main_subset 已 868/868（w2880+hud_opponents）；但 top-level `numeric_pass_pipelines` 仍不含 P207（numeric_gate_scope=subset）；需要决定怎么把全部 P207（1008 tris）判 PASS：完整 pipeline 需 engine 全 1008 tris 对齐或 gate 接受 subset scope。别名 state 的 default 化（hud_opponents overlay 是 captured state）。
3. P447 raw-bit（markcaller 下一步 live run）。
4. 阶段 1：44 gap；下一批静态（0xA00.. etc）。
5. 文档：`docs/STAGE4_STATUS.md` 的最后刷新是 R664（这轮的数字见本 handoff）。
6. 清理 `build/tmp/wt_round666_*` 与 target。
