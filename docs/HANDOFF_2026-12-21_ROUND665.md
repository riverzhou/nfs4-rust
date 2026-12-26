# Round 665 交接：自动进比赛修好（老 auto_race.py + main-menu ready 等待，一次受控 launch 成功）；P447 raw 微升；HUD canvas width state；Stage1 fogpad/handling2

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial（pending P207/P208；raw pending P447），阶段 5 未开始。HEAD 前 `17c41f62`。

## 1. 计数 / 测试
- inventory **verified 5618 / partial 0**（不变）。
- 阶段 1（fogpad + handling2）：fields **412→426**，covered **2177→2224**，unknown **1331→1284**，gaps **48→42**（fogpad：FogRegion 3 padding 已证明；handling2：11 字段/44B）。
- `cargo test -p nfs4-engine -p nfs4-assets -p nfs4-gfx -p nfs4-memory --lib` **368 passed**；`python -m unittest discover -s tools/memory_recon -p "test_*.py"` **112 OK**；`dump_state --check` 两个 golden OK；`cargo build -p nfs4` ok；policy/doc links OK。
- 合并冲突：handling2 与 fogpad 都改 DUMP_COVERAGE.md/DUMP_UNKNOWN_GAPS.md → 两块都保留 + 顶部加“Round665 合并计数（426/2224/1284/42）”；两个测试里的总计数改 426/2224/42。

## 2. 阶段 4（合并后 gate `build/recon/round665/lead_gate_truedefault.json`）
- **numeric PASS：P327, P328, P447, P448, P537, P538**；**raw-bit PASS：P327, P328, P448, P537, P538**；pending：P207, P208；raw pending：P447；ready=False。
- P447：color **1530→1536/1536**、z **1386→1392**、rhw **345→346**、raw **342→343**；z max 8.36e-5→3.87e-6，rhw max 1.045e-4→4.83e-6（s4-tiebreak）。
- P207 hud_main_subset：**518/868**（502 是 boundary-stable key 前旧值）→ 加 HUD canvas width state 2880 后 **534/868**（+16 markers）；仍 numeric FAIL。pending = P207, P208。

### 2.1 s4-racefix（`2f8fc818`→`aa86df49`）：**自动进比赛修好**
- 根因：Round664 的 fresh copy 里 **NoMovies=0** → 游戏先放 attract/demo（15FPS），老命令 open-loop 的按键落在 demo 上（tick7 在 launch+51.7s/61.0s），不是序列错。R505/R594 成功时 NoMovies=1：tick7 launch+22.4s。
- 新 `tools/memory_recon/menu_ready_launcher.py`：**等 main-menu ready 谓词**（只读）：`729284==0 && 853B5C==0 && 8ADA84!=0 && 8ADBF4==0 && 0<=8ADC00<=9 && 8ADBFC>0 && 9E6D54>0 && 726C20==0 && 8287C0==8`（stable 0.25s）→ 然后才调**老的 auto_race.py**（原封不动，SEQUENCE 未改）。
- 新 `docs/KEYBOARD_AUTOMATION.md`（用户要求：只用老 auto_race.py，不要新写；AGENTS.md 顶部也有提醒）；`test_menu_ready_predicate.py` 4 tests。
- **一次受控 launch 成功**：pid+5.066s MENU_READY → 老 auto_race → tick7 at launch+23.29s；presentSeq=90；**无用户输入**。
- 但 tick426 的 HUD locate 仍 0 candidates（R505 的 8 条 full40 签名扫 22MB 0 命中）→ abort without F12 → **没拿到 tick451 v4 buffer** → P208 不变。cloud grid 读取可行：297 snapshots ticks7..426（同 run 静态、0x7C85A8≈tick*0.0015）。
- 新的 capture 脚本 `build/recon/round665/s4_cloudcap/capture_cloudcap.py`；E:\NFS4 未动；无残留进程。

### 2.2 s4-tiebreak（`89fe48d8`→`7043a09e`）：P447 gate pairing tie-break
- layer_signatures 第 4 维 = `texture_layer_total_vertices`（按 v4 image / engine tid 的 draw 顶点预算合计；P447：v4 6258=981/6288=489/4120=66 ↔ engine tid158=981/159=489/160=66）。
- 修 6 color + z/rhw 1 对换错（(283,197),(297,422) → (283,422),(297,197)）；无其它 pipeline 回归；self-test +3。
- 不是 Vulkan state 字段，是 draw-list fingerprint（caveat 已记录）。

### 2.3 s4-hudstate（`34161d19`→`6d0fa538`）：HUD canvas width state
- 单一 W 假设 FALSE（grid/line width 是另一变量; HUD 4:3 reflow 是 vulkana hook 0x4CE7AB，scale H*4/(W*3)=0.75；line width = driver H/480）。**marker 尺寸** = `dword_853A98*(9/22/14/10)/640` → tick451 **2880**（4:3 HUD-fit）。
- 新 `Engine::hud_canvas_width`（默认 3840，setter、env `NFS4_HUD_CANVAS_WIDTH`、captured-overlay `hud_canvas_width`）；markers 用 W*10/640、W*14/640。新 unit test。
- 验证：`NFS4_HUD_CANVAS_WIDTH=2880` → HUD subset matched **518→534/868**（+16 全 8 markers；matched_vertices 1554→1602，z/rhw 1602/1602）；默认 3840 = 518 无回归。Test 242 passed。
- 余 298 minimap（线宽 2× 需 driver state，UNKNOWN）+ 36 text（order state UNKNOWN）。

### 2.4 s4-markgen（无改动）：marking 生成器仍是 UNKNOWN
- `dword_64F1A4` 唯一真赋值是 loader 0x4327B0；其它“写”是编译器 spill；84-byte stride 没有隐藏使用者；81 个 VRoad reader 只有 0x4D9CF0 / 0x4DC790 能到提交路径（都是 minimap）→ 生成器不直接读 VRoad。
- 线索：row 是平滑中心线重采样（弯道 sagitta mean 16.2mm/max 41.1mm；1084/1085 t=0.46366/0.53643 结构线索）。
- 建议下一步：动态取 caller（THRASH wrapper `_ReturnAddress()`，state1==4098/4104 时记录），或找 cache writer（memcpy 91308B / `dword_64F1B0+36+84*i` reader）。

### 2.5 s1-fogpad（`65e70681`）：FogRegion 3×1B padding 静态证明
- writer sub_4C70A0 / reader sub_4CA350 是唯一引用；RGB byte load/store，无跨 gap 宽访问；72 padding 字节全 0。YAML 加 3 个 u8 verified 字段（start/center/end_rgb_pad）。
### 2.6 s1-handling2（`f8596a3a`）：Racer handling 再关 11 字段 44B
- slot7 gear 字段（gear_count 7/8，33/48=8，公式 369/369）、blend_surface_grip_flag 0x4DC、wheelspin 0x4E4、engine_braking_state 0x4E8、slip_counter 0x4EC、slip_ratio 0x500、load_transfer 0x50C（6/6 匹配）、front_slip 0x510、rear_slip 0x514。剩 20 B / 3 gap（0x4F0..0x4F4, 0x4F8..0x500, 0x504..0x50C）→ 需 watchpoint。
### 2.7 s4-statusdoc（`ef4fa182`→`a039db5e`）：`docs/STAGE4_STATUS.md` 刷新到 R664 合并后（P207 518/868 注 502→518 边界 key 改进）。
### 2.8 s1-captureplan（R664 已交：43 gap → 4 campaigns）；R665 后 42 gap。

## 3. 下一步
1. **捕获链最后一步**：tick451 的 HUD locate（primary VB 定位）——R505 的 8 条 full40 签名失效（0 命中）；需新的 VB 定位办法。之后可重跑同 run 采 cloud grid（P208）+ HUD 全局量（P207）。
2. P447 raw：动态取 caller 找 marking 生成器。
3. P207：余 298 minimap（driver 线宽 state）+ 36 text order state。
4. 阶段 1：42 gap；capture campaigns 已备（旧 plan 基于 43）。
5. 清理 `build/tmp/wt_round665_*` 与 target。
