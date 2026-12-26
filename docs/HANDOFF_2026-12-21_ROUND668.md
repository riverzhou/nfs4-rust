# Round 668 交接：run8 state overlay → run8 oracle numeric PASS 7/8（只 P207）；P208 raw 317/318；sky 130/132；composite gate；P447 marking 是 FRD chunk6 静态数据

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial（pending P207/P208），阶段 5 未开始。HEAD 前 `af0386e8`。

## 1. 计数 / 测试
- inventory **verified 5618 / partial 0**。
- 阶段 1（s1-gap668）：fields **492→526**，covered **2511→2699**，unknown **997→809**，gaps **44→43**；instance unknown 7892→**6388**。（34 字段 188B：0x900..0x9BC respawn/detail/LOD、near camera road block、shake、spinout、partner render、:OS body pose、:OH slip angle、wheel phase、wheel_contact_height、fx_phase 等）
- `cargo test -p nfs4-engine -p nfs4-assets -p nfs4-gfx -p nfs4-memory --lib` **378 passed**；python memory_recon unittest **122 OK**；`dump_state --check` 两个 golden OK；`cargo build -p nfs4` ok；policy/doc links OK。

## 2. 阶段 4（R505 oracle default gate 不变）
- default：numeric PASS [P327,P328,P447,P448,P537,P538]；raw PASS [P327,P328,P448,P537,P538]；pending [P207,P208]；P207 hud_main_subset 816/868。
- w2880+hud_opponents：P207 subset 868/868 PASS。**P207 composite**（新）：matched **1006/1008**（sky 130/132），composite_scope_granted=false（差 2 sky tris）。
- 新 clipper/sky 修后 default 数值与 R667 同（P327 6555/6555、P328 1805/1805 等）。

### 2.1 s4-run8state（`8439fa49`→`3ff2f6de`）：run8 state overlay → 7/8 numeric PASS
- 从 run8 capture（frida_same_run fullSnapshots seq3720 tick451）建 `build/recon/round668/run8_state_overlay.json`：8 racer pos+raw_ad4、camera、captured_tick 451/start_tick 512、`hud_canvas_width=2880`、`hud_opponents`（rank/paint_hsv from raw_ad4；names 从 run8 v4 draw487 glyph UV 反解：River, Bogey, Scream, Gotcha, Wild 1, Sleepy, Ace, Bully）、**`rival_extra_parts`**（probe 得到：`:OC,:OH,:OD`…）→ main.rs 读 overlay 的 `rival_extra_parts` 设 env。
- **run8 oracle gate（run8 vb + run8 meta）**：numeric PASS **[P208,P327,P328,P447,P448,P537,P538]**；pending **[P207]**；raw PASS [P327,P448,P537,P538]；P327 **6478/6478** 全字段 19434/19434 exact；P328 numeric PASS raw NOT_EXACT（color 1353/5262 — 缺 run8 per-rival 车漆 K）；P447/P448/P537/P538 同 R505；P208 raw 284/318（本轮前）。
- 还缺：**P207 minimap map-view 变换**（route ribbon+finish bar 274t + markers 16t：v4 几何 = R505 几何在 design 坐标再转 θ5=124.39857°；θ5=vroad node1065 heading；根因 UNKNOWN 不在 F12 raw_ad4）；P328 run8 per-rival 车漆系数。
- 备注：run8 v4 与 R505 v4 是不同 run（rival 车型/车漆/roster/云 grid 随机不同）→ 用 run8 自己的 overlay 才 PASS。

### 2.2 s4-sky11（`073383fa`→`a1caa9a6`）：sky 121→130/132
- 反编译 `sub_456C00` 的 clip loop：cur=[n-1,0,1,...]，prev=[0,1,...,n-1]（canonical S-H 是 cur=[0,1,2]）→ 每个 active plane 把输出多边形旋转 1 → 不同 fan pivot/diagonal。Plane order（代码）：bit4 ymax → bit8 ymin → bit1 xmin → bit2 xmax。t=(cur.coord-bound)/(cur.coord-prev.coord)。
- 改：`cloud_clip_by_plane_retail` + 新 `cloud_clip_triangle_retail`（→ 合并后改名为 `cloud_clip_triangle_retail_cloudvert`）；lower & panorama 用 retail clip；upper 保留 canonical S-H。+test。
- 结果：sky subset 121→**130/132**（main 55→64/66；mirror 66/66；lower 25/25；panorama 18/18；upper 21/23）。
- **余 2 v4-only = draw1 tri0/tri1**（upper quad0 的 6-vertex clipped polygon diagonal）。坦诚：upper 的 record 顶点序/outcode 还需真 main-view dump；未 hack winding flip。

### 2.3 s4-p208bits（`a89ebae0`→`733fc74e`）：P208 run8 raw rhw 253→317/318
- 三项反编译修复（incremental）：① `sub_4CA9F0` 3 个 dot 是 x87 全程，只在末尾 `fstp dword` → `f32(exact dot)` → 253→278；② cloud 走 `sub_4CE1A0→46B750→454E60→sub_456C00`（不是齐次 clipper）→ 复用 `scene::clip_rvx_triangle_retail_screen`（4K 3840x2160、leftmost fan）→ 278→284；③ sky focal f32 1080/tan 差 1 ULP（0x44b4da6f vs 0x44b4da6e）→ 改 f64 公式 → 284→317，uv 316→318。
- 现状：numeric PASS 106/106；rhw **317/318**（mean 7.32e-13/max 2.33e-10），uv 318/318，z/color 318，raw NOT_EXACT（差 1 顶点 0x3b140d53 vs 0x3b140d52，Δ2.33e-10，NDC (1.0,-0.73554) 的 x=3840/4K y≈285.61 角：cell(6,5) T1 给 53、cell(6,4) T2 给 52 — 同一几何点两次相反方向剪**；x87 64-bit 模拟也 52 → 需中间 vertex pool dump）。

### 2.4 s4-composite（`b6416693`→`1754c2ea`）：P207 composite_full scope gate
- 机制：P207 35 v4 draws 按 RenderDoc draw 号分 hud_main 868 / sky 132 / fade 8；每块用同一 `full_candidate_stats()`（阈值/配对/raw 判据不变）对本块等顶点数 engine 组评估；**当且仅当三块都 numeric PASS 且覆盖合计 1008（35 draws/3024v，无重无漏，三 engine hash 互异）**才设 `numeric_gate_scope="composite_full"` 并把 P207 计入 numeric_pass_pipelines（_full_numeric_pass 还要 composite 证据）。
- 当前 sky 130/132 → composite matched 1006/1008，granted=false；what-if（只诊断）闭掉 11 sky 后 → composite granted（P207 numeric PASS/raw NOT_EXACT 2859/3024）。
- self-test +；其它 pipeline 字段逐字段不变（与 base 重跑对比只多 composite）。

### 2.5 s4-markcaller2（`8596e0ff`→`a509732e`）：**P447 marking = HILLS TR.FRD chunk6 静态多边形**
- live（一次受控 launch，117,803 hits 按 flush chain 归类）：4098=45,217 全部、4104=22,699 全部 ← `46C970@0x110d13 ← 510CD0@0x35bc5` = `437770→435A30→510CD0→46C970→46C900→46AFA0`；4289 也主要同 chain；4108 ← 46C970@0x110d7b。
- 静态对账：437770 在 v50==4 时调 `sub_434690(v44, layer=6)`；FRD **chunk6** 有 texture **2048×1544、2054×752**（2053×46）→ 434690 把 texture u16 → `&unk_64F9D0 + 12*texture`：2048→lin0 record 0x6559D0→handle 0x1002=4098；2054→lin6 record 0x655A18→handle 0x1008=4104（pairfinal dump 实测）。**不是运行时过程式生成器**：434690 直接读 FRD 顶点。
- 数值：block0 chunk6 24 个 marking quad 与 round316/664 公式 24/24 ≤8.4e-5 m（全轨 2296 中 248 <2e-4）；**建议 P447 改读 FRD chunk6 tex2048/2054 顶点，别再用拟合公式**（未改 engine）。
- 工具改：markcaller_probe.js origins/alloc/node hooks、capture_markcaller.py hooks plan、新 analyze_markcaller2.py；修 nodeReadErrors bug（46AFA0 pushes 6 regs → ret 在 [ebp+0x18]）。
- 510B60 allocator 支线不是 target builder（caller 全是 4CD4A0 组）。

### 2.6 s1-gap668（`b160deef`→`0ceade6b`）：Racer 0x900..0x9BC 34 字段 188B
- 全部 inferred；字段组见上；数值 5 dumps×8 racer 全有。0xA07 1B 仍未知；gaps 37→36（Racer）。
- 若干命名较弱（文档 report §7）。

### 2.7 s4-statusdoc668（`09e83cd6`→`385cc8f5`）：STAGE4_STATUS 到 R667。

## 3. 合并后 lead 修的 3 处
1) sky11 与 p208bits 各加了一个同名 `cloud_clip_triangle_retail`（不同签名/返回）→ sky11 那个改名 `cloud_clip_triangle_retail_cloudvert`（更新调用）。
2) gap668 的 yaml 用了 `f32x9`，nfs4-memory FieldType 没有 → 加 `F32x9`（symbols.rs enum + size 36；extract.rs 9×f32 序列化）。
3) gstate golden 的 fx_phase/fx_phase_tick racers1-7 写成 467，dump_state 说 451（dump truth）→ 改 golden 为 451（+ test 断言改 451）。修后 dump_state --check OK。

## 4. 下一步
1. **P207 sky 余 2 tris**（draw1 upper quad0 diagonal）→ composite 1008/1008 granted → P207 numeric PASS（w2880+hud_opponents 前提）。
2. **P208 余 1 顶点**（反向 clip 的 1 ULP，需 vertex pool dump）。
3. **P447 raw-bit**：改读 FRD chunk6 tex2048/2054 顶点（markcaller2 的发现）。
4. run8 oracle 还有 P328 raw（run8 paint K）、P207 minimap heading（θ5）等 state。
5. 阶段 1：43 gap；下一批 0xA00..0xA18 / 0xA07 等。
6. 清理 `build/tmp/wt_round668_*` 与 target。
