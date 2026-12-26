# Round 667 交接：**P208 在 run8 同 run 的 tick451 oracle 上 numeric PASS（106/106）**；P207 140 非 subset = sky+fade；markcaller 动态结果（都是通用 consumer）；Stage1 12 字段

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial（pending P207/P208），阶段 5 未开始。HEAD 前 `dcc84d37`。

## 1. 计数 / 测试
- inventory **verified 5618 / partial 0**。
- 阶段 1（s1-gap667）：fields **480→492**，covered **2472→2511**，unknown **1036→997**，gaps **44→44**（12 字段 39B；0xA07 仍未知）；instance unknown 8204→**7892**。
- `cargo test -p nfs4-engine -p nfs4-assets -p nfs4-gfx -p nfs4-memory --lib` **377 passed**；`dump_state --check` 两 golden OK；`cargo build -p nfs4` ok；policy/doc links OK。
- 本轮合并（4 commit）：`bad8433c`（p208run8）、`63b38a5c`（marklive fix）、`0d1defea`（s1-gap667）、`90888cf7`（STATUS doc）。

## 2. 阶段 4（R505 oracle 的 default gate 不变）
- `build/recon/round667/lead_gate_truedefault.json`：numeric PASS [P327,P328,P447,P448,P537,P538]；raw PASS [P327,P328,P448,P537,P538]；pending [P207,P208]；P207 hud_main_subset 816/868。
- `lead_gate_w2880.json`（w2880+hud_opponents overlay）：P207 subset **868/868 PASS**（raw PASS），top-level 仍 pending（scope=subset）。
- 新 clipper 修（p208run8）未影响以上（复跑同值）。

### 2.1 s4-p208run8（`e525e37b`→`bad8433c`）：**P208 numeric PASS（run8 oracle）**
- run8 需要自我 metadata：从 run8 `same_run.rdc` → XML：run8 P208 = pipeline 220，draw2 312v @firstVertex 93，draw489 6v @**28713**（R505 meta 的 draw489 @29097 打到 run8 不同内容；14 draws differ, 100 firstVertex shifts）。新 `run8_oracle_meta.jsonl`（538 rows）。
- run8 cloud grid：`cloud_snapshots.json` 只有 ticks7..450（无 451）→ grid 逐字节不变；tick450 scroll_v `0x3f2cccfa` = 0.6750026941299438 **bit-exact** 的 run8 tick451 v4 cloud draw min direct v → tick450 grid + scroll_v = tick451 oracle grid。
- 新 `crates/nfs4-engine/src/sky_cloud_run8.rs` + env `NFS4_CAPTURED_CLOUD_GRID_RUN8`。
- 两个真 clipper bug（journal draw16 + run8 v4 都确认）：① **clipped-quad fan apex** retail 用 LEFT-MOST 多边形顶点（min x, tie min y），engine 用 SH poly[0] → `cloud_leftmost_fan_start`；② **near-plane w>=1（rhc<=1, outcode bit16）** 缺失（run8 cell(4,2) grid pt (4,3) w=-20.11 → engine 画 sliver）→ `cloud_clip_triangle_with_near`。
- 修后 engine trace P208 group = 59 draws/318v/106tris（58 cloud draws 312v/104t + 1 mirror 6v/2t）。Gate（run8 vb + run8 meta，不改 gate）：matched **106/106**，v4only/engineonly 0，coverage 1.0，failed_checks []，**numeric_gate_status PASS**，`MAPPED_FULL_NUMERIC_PASS`；counts_equal=False（draws 2 vs 59；ver/tris 相等）。
- attrs：color 318/318、z 318/318 exact，rhw 253/318（mean 5.39e-11 max 3.03e-9），uv 316/318，spec 315/318（flags4 bit3 clear → ignored），raw_all 253/318 → **raw NOT_EXACT**（残差最后 bit rhw：26/250 grid + 44/68 clipped，未追）。
- 该 run8-oracle 的 top-level：numeric_pass [P208,P448,P537,P538]；raw [P448,P537,P538]；pending [P207,P327,P328,P447]——跨 run 的 FAIL 不是对齐结论。
- Tests：engine 251 passed；+3 run8/clipper tests + journal draw16 leftmost-order assert。

### 2.2 s4-p207full（无改动）：P207 的 140 非 subset tris 是什么
- 不是缺内容：**draw0 = fullscreen fade quad 24v/8t**；draws 1,3,4..11 = main-view sky 198v/66t；draws 488,490,491..498 = mirror-view sky 198v/66t；**engine 已全部画**（groups: 0x…=82 draws/396v/132t sky；1 draw/24v/8t fade）。
- fade subset numeric+raw PASS（24/24）。sky subset：matched 121/132（11 v4-only/11 engine-only），z/color 363/363，rhw 198/363，uv 324/363，raw 198/363；rhw mean 3.81e-10/max 1.86e-9；numeric FAIL 仅 coverage 5 项。11 个几何差：draw1 2t（quad diagonal/fan pivot）、draw3 5t（clip 边界）、draw4 2t、draw11 2t（0.013–0.229 NDC）。
- 为何 P207 仍 pending：gate `_full_numeric_pass` 要求 numeric_gate_scope=="full"；`if pid==207` 强制 scope=hud_main_subset。P207 35 draws 跨 3 个 engine VkPipeline（223+82+1=306 draws/3024v）≠ 单组。**建议**：先修 11 sky 几何，再考虑 gate 的 composite scope（HUD-main 868 PASS + sky 132 + fade 8 = 1008，同一 full_candidate_stats）——是 policy 决定，子代没动 gate。
- 3 engine pipeline 对象功能上相同（blend/depth/write 被忽略）→ retail 1 个 pipeline 207。

### 2.3 s4-hudglobals667（无改动）：run8 的 hud_globals.json 不是 HUD globals
- 该文件 tick=425、412B、只有 7 键（VB primary/mirror 指针与游标）——不是 853A98 等；run8 目录无 853a98。`s4_locator_REPORT §1.2` 的 “run8 853A98” 句应改（实际是 run2/run3 的 state_at_dump.json）。
- **run8 tick451 v4 marker 仍 45/63px**（7×45+1×63）→ W=2880 在**两个独立 run**（R505/run8）都有几何见证；grid 线宽同 9.0px。
- **hud_opponents 不是 run8 的**：draw487 行色 5/8 不同、marker 位置整组平移 → R505 overlay 的 868/868 只对 R505 oracle 成立。
- **不改 default 3840**：无可证的 raw-memory 2880 来源；`hud_canvas_width` 继续只来自 env `NFS4_HUD_CANVAS_WIDTH` / overlay 的 `hud_canvas_width` 字段。

### 2.4 s4-marklive（`ddcccec9`→`63b38a5c`）：live markcaller probe（一次受控 launch）
- launch 成功（MENU_READY 5.066s，老 auto_race；tick7@t=18.01s；liveness totalDrawCalls 126591/totalHits 6492；清理干净）。
- 动态 caller（按 hits）：state1 4098/4104/4108/4289 在 drawquad@16 的返回地址全是 **0x46b319 → sub_46AFA0+0x379**（20707/10461/1247/20609；drawquad 合计 53024=91.7%）；drawtrifan8@8 → 0x457ed7=sub_456C00+0x12D7（clip 碎片）；drawtri@12 → 0x4552d7=sub_454E60+0x477。drawquadmesh/drawtrimesh/drawtrifan12/drawtristrip 0 命中。
- **都是通用 consumer**（sub_46AFA0 = sub_46C900 分派的 kind-0 quad 描述子链表 runner；sub_454E60/456C00 是它的 clip 分支）→ **真 producer 仍未定位**（sky/track 都汇到它，无 backtrace 分不出 builder）。建议下一步：hook sub_46C970/510C90/510CD0 入口按线程记 (returnAddress, a2=list head)，或 sub_510B60/dword_828FD8 bump allocator caller。
- 修了 4 个 probe bug：Frida 17.24.3 Interceptor `args.length` 抛错（改按 argc/u32(args[i])）、tick RVA 用了 VA、JSON 序列化 WindowsPath、analyzer RVA vs VA。
- 未改 engine；raw pending P447 未动。

### 2.5 s1-gap667：Racer 0x900..0x9CC / 0xA00..0xA18 12 字段 39B
- wheel_slip_0..3 @0x9BC..0x9CC、wheel_surface_variant @0xA00、front/rear/body skid sound active @0xA04/A05/A06、wrong_way_counter @0xA08、wheel_impact_mask/ticks @0xA0C/0xA10、partner_racer_ptr @0xA14。
- Racer fields 341→353、covered 1764→1803/2772 (65.04%)、unknown 1008→969、gaps 37→37；全 layout 492/2511/997/44。0xA07 1B 仍未知。
### 2.6 s4-statusdoc667（`a23b92d9`→`90888cf7`）：`docs/STAGE4_STATUS.md` 刷新到 R666 合并后（注明 w2880 来自 overlay 的 hud_canvas_width 字段，multi666 是 pre-minimapw/textorder baseline）。

## 3. 下一步
1. **P208 raw-bit**：253/318（最后 bit rhw，26 grid + 44 clipped）→ 追 ULP。
2. **P207**：11 sky 几何 tris（draw1 2t、draw3 5t、draw4 2t、draw11 2t）+ gate composite scope policy（lead 决定）。
3. **P447 raw-bit**：markcaller 下一轮 hook sub_46C970/510C90/510CD0 找 producer。
4. 阶段 1：44 gap；下一批 0x900..0x9BC (188B)。
5. 清理 `build/tmp/wt_round667_*` 与 target。
