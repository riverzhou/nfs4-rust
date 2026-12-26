# Round 674 交接：**阶段 1 首次 active-race 快照采集成功（12 时点）→ local acceleration 3 字段落库**；P208 hybrid 假设被否；Stage1 611/3216/292/27

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial（唯一 pending P208；raw pending [P208]），阶段 5 未开始。HEAD 前 `44c40efb`。

## 1. 计数 / 测试
- inventory **verified 5618 / partial 0**。
- 阶段 1：gap674（16 字段 64B：Racer 0x67C..0x6B0 AI driving/engagement + glow zero slots）+ localacc（3 字段 0x428/0x42C/0x430 local acceleration）→ fields **611**、covered **3216**、unknown **292**、gaps **27**；instance unknown 2252。Racer 472 fields / 2508 covered (90.48%) / 264 unknown / 20 gaps（最大 gap 48B）。
- `cargo test -p nfs4-engine -p nfs4-assets -p nfs4-gfx -p nfs4-memory --lib` **388 passed**；python memory_recon 143 OK；`dump_state --check` 两个 golden OK；policy/doc links OK。
- 本轮无 engine 改动 → gate 数字同 Round672/673。

## 2. 阶段 4（无变化）
- default numeric/raw 6 PASS，pending [P207,P208]，raw pending []。
- w2880 numeric/raw 7 PASS，pending [P208]，raw pending []。
- run8 numeric 8/8、pending []、raw 7、raw pending [P208]（317/318）。
- 文档：`docs/STAGE4_STATUS.md` → R673（`1ba2c0f6`→`5ca8698b`）；`docs/STAGE4_FINAL.md` 审计同步（stage1 数字、p208cap3 记录）。

## 3. s1-capture674：C664-A active-race 采集（2 次 launch，第 2 次成功）
- 第 1 次：pid 19128，launch 10:51:36，attach tick7，10 hooks OK，但 tick511 第一个 snapshot 处 driver ValueError（把 ledger dict 传给 Driver，应为 gap_slices）→ 无 start 后数据；pause归档 attempt1_failed。
- **第 2 次（lead 批准的重试）成功**：launch 10:53:21，pid 29048，fresh copy retail674s1cap（retail vulkana 9c5afe8f…，NoMovies=1），menu 4.514s → 老 auto_race → attach tick7，start_tick 512。
- **12 个快照** ticks **511, 544, 576, 640, 704, 832, 1152, 1280, 1408, 1536, 1664, 1792**；全 torn=false、8 racers、CameraPose slot0 kind2、fog 4；每时点 24,848 B（8×2772 Racer + 2×400 CameraPose + 8×112 RacerInfo + 8×104 AgentBlock + 4×36 FogRegion）；合计 298,176 B；每时点 JSON 有 32 gaps 的 gap_hex。
- 新脚本：`tools/memory_recon/s1_capture674.py`, `_hook.js`, `_analyze.py`（commit bf62920a→1030c7b5）。
- gap 覆盖：11 个出现非零（5 新变化：0x0F0..0x0F8、0x1A4..0x1D4、0x428..0x434、0x5D0..0x5F4、0x6B4..0x6E4）；21 个全 0（negative sample，未写 padding）。
- 未拿到 collision+16 / off-road+16：`live_key_capture.send_scan(W)` 在 start+2 发出但没生效（throttle=0、speed 0.15）。
- 钩子计数：sub_5241C0=0（0x456 写入没发生）、sub_44E380=0、sub_44E620=15424、sub_43BF60=1@tick300、sub_449B30/44C430/44BD80 各 7712、sub_448540 826、sub_44AEA0 1142、sub_501860 964。
- **新命名（已落库 s1-localacc 8e93b411→6bd8b558）**：`local_acceleration_right/up/forward` @0x428/0x42C/0x430（3 f32 inferred；sub_40E0A0:22-29 读 a1+1064..1072 乘 basis 列写 0x2D0 world accel；sub_501860:102-104 清、:255-256 写回）。snapshot 32/96 非零；tick544 racer1=(-0.240448,0,7.351056)；max |world0x2D0−R*local|=0.7638。goldens 加 24 值（pairfinal 非零 / gstatecheck2 全 0）。计数：Racer fields 469→472、covered 2496→2508 (90.48%)、unknown 276→264、gaps 21→20；总 608→611、3204→3216、304→292、28→27。
- 其它观测（未命名）：0xF4 = road_node 比赛中（tick640 起，0xF4==0xF0 53/53）；0x6B8=0xF4 或 −1；0x6B4=最近更新 tick；0x1A4 部分填充；0x5E8 恒 838；0x5D8 零散小值。

## 4. s4-p208hyp（无改动）：P208 hybrid — torn-read 不成立；tick 标签滞后一帧的发现
- **读侧 torn read 不成立**：run8 的 capture 在 `onPresent` 的 onEnter 内同步 readByteArray（目标线程回调内，无并发写者）。
- **新发现：primary dump 的 tick 标签滞后一帧**：round673 `primary_tick452.bin` 的 R 记录 = 捕获的 tick451 clip out 逐位相同（v=40b5a5ea…）；`primary_tick451.bin` 的同顶点对应上一 scroll step。捕获 tick451 的 164 accept 输出 = 46 unique 40B，在 primary_tick452 46/46 逐位命中。→ **run8 的 "tick451 oracle"（primary_seq3720_tick451.bin）是 hook-tick450 那一帧的绘制结果**；run8 的 hook-tick450 cloud batch 从未被捕获；以后 arm 窗口应取 **tick450**。
- driver x/y→NDC 精确式 `f32(((double)x/3840.0)*2.0-1.0)`（164/164；用错顺序 121/164）。
- run8 v4 1-ULP 同点变体是普通现象：78 XY 组、86 unique 40B；8 个 XY 组有变体（16 条）；对 engine clean trace 15/16 命中 clean，唯一 miss = tri54 hybrid。fresh run tick451（primary_tick452）也有 8 变体组/16 条，16/16 可由捕获 accept 输出解释。
- 按 retail driver store 顺序（40B 分 3 块：+0 16B / +16 8B / +32 8B）枚举 T2↔T1 互相覆盖的全部 prefix 状态（4+4 与 3 块 8 组合）→ 没有一个 == hybrid；hybrid 是 self-consistent clip 结果。
- double-write 结构：round673 tick451 = 94 条 = 2×47 逐字节相同（accept 164=2×82），但 primary_tick452 的 cloud mesh 只有一份（312v/104tri）。
- 结论：没有 direct 证据支持 torn read → 不能改 gate。下一步：同相位（hook tick450）轻量重抓 sub_456C00，或对 tri54 R 的 40B 地址做 Frida 写 watch。

## 5. 下一步
1. **P208**：按 tick450 相位重抓（上次 arm 错位 1 tick；寻址 tick450 的 clip inputs），或 write watch。
2. 阶段 1：27 gap；新采集数据（12 快照）还没完全挖掘（0x0F0/0x1A4/0x5D0/0x6B4 等可后续命名）。
3. 阶段 4：文档已汇总（STAGE4_FINAL）；不宣布完成。
4. 清理 `build/tmp/wt_round674_*` 与 target。
