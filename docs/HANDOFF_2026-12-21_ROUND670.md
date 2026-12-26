# Round 670 交接：**run8 oracle numeric 8/8（pending []）**；P447 raw → 1506；P207 raw 2826→2861（sky x87 builder）；Stage1 556/2860/648/35

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial（R505 default pending [P207,P208]；w2880 pending [P208]；raw pending [P207,P447]），阶段 5 未开始。HEAD 前 `3da25509`。

## 1. 计数 / 测试
- inventory **verified 5618 / partial 0**。
- 阶段 1（s1-gap670）：13 字段 45 B（racer_state_flags、racer_event_flags、respawn_counter、ai_group_candidate_racer_ptr、ai_target_node_offset、mirror_part_effect_flag_*、3 个 verified padding 0x7FE/0x82C/0xA07）→ fields **556**、covered **2860**、unknown **648**、gaps **35**；instance unknown 5100。Racer 417 fields / 2152 covered / 620 unknown / 28 gaps。
- `cargo test -p nfs4-engine -p nfs4-assets -p nfs4-gfx -p nfs4-memory --lib` **383 passed**；`dump_state --check` 两个 golden OK；`cargo build -p nfs4` ok；policy/doc links OK。
- merge fix：gap670 yaml 用 `i16` → 加 `FieldType::I16`（symbols.rs enum + size 2；extract.rs i16 序列化）`5c8c9511`。

## 2. 阶段 4（合并后 lead gate）
- **default（R505）**：numeric PASS [P327,P328,P447,P448,P537,P538]；raw PASS [P327,P328,P448,P537,P538]；pending [P207,P208]；raw pending [P447]。**P447 raw 1506**、z 1506、rhw 1506、uv 1536、color 1536。P207 default composite 956。
- **w2880 + hud_opponents**：numeric PASS [P207,P327,P328,P447,P448,P537,P538]；pending [P208]；raw PASS [P327,P328,P448,P537,P538]；raw pending [P207,P447]。P207 composite 1008 granted，raw 2826→**2861/3024**；P447 raw 1506。
- **run8 oracle（run8 vb+meta+run8_state_overlay_full.json）**：**numeric PASS 8/8 → pending []**；raw PASS [P327,P328,P448,P537,P538]；raw pending [P207,P208,P447]（P207 composite raw 2814、P208 317/318、P447 1470；run8final 时点）。run8 之后又受 shadow66/p207raw 影响：P207 → 2849、P447 → 1506。

### 2.1 s4-run8final（无 commit）：合并 overlay → run8 numeric 8/8
- `run8_state_overlay_full.json` = round668 基础 + `rival_primary_k` + `hud_map_mode=1`（sha 1bcd52ff…）；run8 vb `primary_seq3720_tick451.bin` + run8 meta；`NFS4_CAPTURED_CLOUD_GRID_RUN8=1`；R505 的 `NFS4_CAPTURED_PRIMARY_K` 从 env 去掉。
- **numeric PASS [P207,P208,P327,P328,P447,P448,P537,P538]，pending []**；raw pending [P207,P208,P447]；P207 `MAPPED_COMPOSITE_FULL_NUMERIC_PASS`（1008/1008）。P551 out of scope。
- 残差原因：P207 hud_main 2592/2604（12 verts = draw487 2 glyph quads，UV only — run8 v4 "1:33.8?" vs engine journal "1:33.18" → lap-time text state；FFN640 glyph x=193 缺）；sky 198/396（main-view sky rhw，与 R505 w2880 同 —— pre-existing）；P208 1 顶点；P447 66 → 后修到 30。
- 注意：rival_primary_k、hud_opponents 名、rival_extra_parts 都是 oracle-derived（v4 几何/颜色反推，不是 raw_ad4）。

### 2.2 s4-shadow66（`2a63b9be`→`46152d65`）：P447 raw 1470→1506
- 18v strip 两 draw（456 racer2/node1071、461 racer1/node1068）= TR.FRD chunk4 tex147 道路网格 3 个连续半幅 quad 的 FRD 原 f32 顶点（世界 Y +0.075）；UV：以 racer 原点锚，u 轴=racer basis right 的 xz 单位向量，v=90° 旋转；tile tick451 v4 拟合值（racer1 tu=1.9997990 tv=4.9476745；racer2 tu=2.0998473 tv=4.8559198）。
- 改 `lib.rs::install_retail_shadows` + `retail_markings.rs` `shadow_strip_uv` / `HILLS_SHADOW_TILE_U/V`；test 256。Gate：P447 raw **1506**（z/rhw 1506, uv 1536, color 1536）；4120 slot11：raw 36/66（z36 rhw36 uv66 color66）。
- **余 30 顶点 = 5 个 64×64 单 quad 车影框**；反编译 `sub_509BE0`→`sub_5099C0`（racer+0x90/94/98 FCE shadow box → sub_54BB90 world → sub_4E9A50 重写 y → +0.075）：Python 精确复刻 z 19/20、rhw 2–3/20 exact，未接 engine。

### 2.3 s4-p207raw（`1c59b9d5`→`759a584e`）：sky x87 lattice builder → P207 raw 2826→2861
- 残差全在 sky（hud_main/fade exact）；sky 2826→(hud 2604 + fade 24 + sky 198) → sky 归因为 **198 main-view sky vertices**（upper draw1、lower draw3、draws4..11 panorama），mirror 已 exact；rhw 6–15 ULP on all main-view；uv 58 超差。
- 实现 `sky::strip_builder_rows`：faithful port of `sub_4CA730 → sub_4CB1B0 → sub_4CA930 → sub_4CA9F0`（f64 x87 项 + f32 store 点）：`atan2(fh.x,fh.z)*0.159154958`（+0.5+0.22, `sub_4E99D0` frac）；`sub_546C28` 是 frndint RC=truncate；`8*step + frac*step`；`v27=1200*6.283180236816406*0.0625`；cross(-fh, up−fh) normalized tangent；`sub_4CA9F0` dots f64、`v19=f32(1/v15)`、`x=f32((focal*v19)*v13+1920)`；upper/lower 用 retail record order + `(0,1,2),(0,2,3)` split；palette band `v24=trunc(phase*16)`=1；UV seeds per record。+ test `strip_builder_lattice_matches_tick451_raw_bits`（256 tests）。
- 结果：sky raw 198→**233/396**、uv≤1e-6 338→380、rhw 198→233；z/color 396；P207 composite raw 2826→**2861**；run8 同 binary：sky 198→233、composite 2814→2849。
- 未闭合：upper clipped endpoints（unclipped 31→27 exact；draw1 rhw 29/69）；lower top row inconsistency（`a2'=f32(−1200−cam.y)` 精度 / top endpoint v75+v79 vs v75+step）；panorama draws4..11 仍旧 `strip_project`（54 verts all mismatch；`sub_4CB810` 有 extra flt_7C8B20 缩放）。

### 2.4 s4-p208driver（无改动）：P208 最后 1 顶点—— driver 不改写、pool 不去重
- THRASH driver：`_THRASH_drawtrifan@8` → dword_9E8000；retail vulkana 0x1001EC30→sub_1003D310；count=1 → sub_1003CAE0（count≥2 的 T1 走 sub_1003EF40）。都逐字段展开 40B：rhw/color/spec/u/v 直接拷，u_pre=f32(u*rhw)，x/y→NDC，z clamp；无跨顶点合并/改写。
- `sub_456C00` pool：每个新交点 = unk_67F3C8+36*v77，写满 9 f32 后挂 dword_67F2B0，无 key/哈希/去重/跨 call 复用。
- **新发现**：v4 3 份同点副本并非全同——tri54 R 是 u=0x40d7c57d / u_pre=0x3c7992cf；tri65/66 R 是 u=0x40d7c57e / u_pre=0x3c7992d0（rhw 都 53）；tri54 是 clip 结构层真混合体（y/rhw 同 T1 的 R，u_pre 同 T2 的 R）。v4 本身有 4 个 coincident 簇组内 (rhw,u) 位模式不同 → 无全局 dedupe。
- 穷举无单 ±1 ULP 输入能给出 v4 的 (y,rhw,u_pre,u,v)；需两处 ULP 但会破坏其它已见证顶点 → 不能改 clipper。要定论需同 run8 tick451 的 0x456C00 入口 3 个 Rvx 位值+flags 或 pool 现场。

### 2.5 s1-gap670 / s4-statusdoc670
- s1-gap670 见 §1；statusdoc670 `544ecfab`→`d4dabbb3` STAGE4_STATUS → R669；并提到 R670 run8final gate。

## 3. 下一步
1. **P208** 最后 1 顶点（需 same-run clip 输入/pool 现场；driver 不改写）。
2. **P447 raw**：余 30 顶点（5 shadow quads，z 19/20 rhw 2-3/20 的 Python 复刻待接）。
3. **P207 raw**：R505 2861/3024（sky main-view 233/396 + lower top row + panorama）；run8 2849/3024（另 12 lap-time text）。
4. run8 numeric 8/8（pending []）已是目前最好整体状态；需注意 oracle-derived state（K/hud_opponents/hud_map_mode/rival_extra_parts）。
5. 阶段 1：35 gap。
6. 清理 `build/tmp/wt_round670_*` 与 target。
