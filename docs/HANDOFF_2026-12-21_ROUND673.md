# Round 673 交接：6-tick 多帧回归 PASS；STAGE4_FINAL 汇总草案；P208 第 3 次 launch 成功（94 条 tick451 cloud 全落盘）但 hybrid 仍未解释；Stage1 592/3140/368/32

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial（**唯一 pending = P208**；raw pending [P208]），阶段 5 未开始。HEAD 前 `2bd16c1a`。

## 1. 计数 / 测试
- inventory **verified 5618 / partial 0**。
- 阶段 1（s1-gap673）：Racer 0x23C..0x2A4 104B → 20 inferred（lap_times_1..7、accel_timer_start_tick 0x258、4 速度阈值计时、4 距离阈值计时、lap_speed_record_0_3/4_7 f32x4×2、best_lap_speed_record、trip_distance）→ fields **592**、covered **3140**、unknown **368**、gaps **32**；Racer 453 fields / 2432 covered (87.73%) / 340 unknown / 25 gaps；instance unknown 2860。
- `cargo test -p nfs4-engine -p nfs4-assets -p nfs4-gfx -p nfs4-memory --lib` **388 passed**；python memory_recon 137 OK；`dump_state --check` 两个 golden OK（修了 gstate 一处：accel_timer_start_tick 466→450）；`cargo build -p nfs4` 上轮已 ok（本轮无 engine 改动）；policy/doc links OK。
- 合并：`d3866455`（statusdoc673）、`793605dd`（STAGE4_FINAL）、`1b423ca2`（gap673）、`01e7798c`（golden fix）。

## 2. 阶段 4（无 engine 改动 → gate 数字同 Round672）
- default：numeric/raw PASS 6，pending [P207,P208]，raw pending []。
- w2880：numeric/raw PASS 7，pending [P208]，raw pending []。
- run8 oracle：numeric 8/8、pending []、raw 7、raw pending [P208]。
- **6-tick 回归（s4-multi673）**：6 tick（451/453/459/460/461/462）**P327/P328 全 numeric+raw PASS**（P327 19665 全 exact、P328 5415 全 exact）；P447/P448/P537/P538 6 tick 全 numeric+raw PASS（P447 1536/1536）；P207 default 仍 pending（hud_main 816/868，composite 956/1008）；P208 NOT_COMPARED。tick451 与 lead default 逐字段、逐顶点 0 diff。binary sha e46e5d3c…；engine tests 262。
- **新 `docs/STAGE4_FINAL.md`**（s4-stage4final `011000ab`→`793605dd`，457 行）：三张 gate 表、方法/口径、state provenance 表（哪些来自内存、哪些 v4 反推）、算法清单、6 tick、present 数字、未闭环清单（P208 1 ULP / default P207 / oracle-derived state / dword_7C84A4 pano branch / Stage1 33 gaps / P551 out-of-scope / stage5 未开始）、复现命令。**不宣布阶段 4 完成**。
- statusdoc673 `6dd581a6`→`d3866455`：STAGE4_STATUS → R672。

### 2.1 s4-p208cap3（无 commit）：第 3 次 launch 成功 —— 94 条 tick451 cloud clip 全落盘
- 1 次 launch（pid 19920, fresh copy retail673pcap3, 源树 before==after）；attach tick7 → arm [451,451]；samples 448..454 连续；byTick[451]=660、checkedCloud=94、errorCount=0。
- **clip_calls_meta.jsonl 94 行 / clip_calls_blobs.bin 1,571,962 B = 94×16,723**；drain 94/94，errors []，emergency 0。
- 94 条 = 两个完整 47-call cloud batch（seq0..46 与 47..93），两 batch blob **47/47 逐字节相同**。
- 入口 3×32B Rvx + clip bytes 喂 mirror → **94/94 逐位一致**（46 accept / 48 reject；164 输出顶点 x,y,z,rhw,u,v）。
- **无 per-call 输入微差**：47 grid 点、282 次顶点出现中 clipper 实际读的 x,y,rhw,color,flag,u,v 全逐位相同；只有不读的 +8 scratch z 在 6 grid 点有两种值。
- 本 run cell(6,4) T2 与 cell(6,5) T1 的 R **逐位相同**（y 439b7a3e, rhw 3b13ed38…）→ 无 hybrid。
- arithmetic：retail 最终 UV = f32(u_pre * f32(1/rhw)) 164/164；double reciprocal 只 126/164 → 排除；反汇编 fstp dword 也把倒数存 f32。
- pool：236 clip event slot，210/236 与 f32 mirror 逐位同；26 个 1-ULP 差全是 rejected near-plane 中间 slot（Unicorn 真 x87 64-bit 中间舍入 → mirror 新 caveat；不影响 final 输出）。
- captured 入口 vs cloud_project 仍非逐位（x/y/rhw 0/47；u/v 47/47 after scroll）→ cloud_project 不能当 oracle。
- 新发现自然 1-ULP 重复簇 (400,−166)：seq11/58 T2(6,2) rhw 3a852c80 vs seq14/61 T1(6,3) 3a852c7f（仅 rhw 差）。
- 判定：本 run 证据不支持 per-call 输入微差解释 run8 hybrid；无合法修法 → **P208 raw 317/318，pending [P208]**。

### 2.2 修 golden（lead）
- gap673 的 gstate golden `racers[0].accel_timer_start_tick` 写 466，但 dump_state 读 gstatecheck2 给 450 → 改 golden 为 450（test 同步）。dump_state --check OK。

## 3. 下一步
1. **P208**（唯一 pending）：3 次 launch 都未解释 run8 的 hybrid；本 run 无 hybrid。留作 UNKNOWN。
2. 阶段 1：32 gap。
3. 阶段 4：证据已汇入 `docs/STAGE4_FINAL.md`；仍不宣布完成（P208 pending、oracle-derived state caveats）。
4. 清理 `build/tmp/wt_round673_*` 与 target。
