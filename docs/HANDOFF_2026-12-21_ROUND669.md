# Round 669 交接：**w2880 overlay 下 P207 composite 1008/1008 → numeric PASS（pending 只剩 P208）**；P447 改读 FRD chunk6 → raw 343→1470；run8 P328/P207 闭合

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial（pending P208；raw pending P207/P447），阶段 5 未开始。HEAD 前 `bf3c0d26`。

## 1. 计数 / 测试
- inventory **verified 5618 / partial 0**。
- 阶段 1（s1-gap669）：17 字段 116 B（wheel_extent_0..3 f32x3、glow source colors、part_effect_flag、spinout_smoke_offset、part_visibility_mode、ai_target_delta、ai_special_state_deadline_tick/active/stuck、ai_leader_racer_ptr）→ fields **543**、covered **2815**、unknown **693**、gaps **41**；instance unknown 5460。Racer 404 fields / 2107 covered / 665 unknown / 34 gaps。
- `cargo test -p nfs4-engine -p nfs4-assets -p nfs4-gfx -p nfs4-memory --lib` **381 passed**；`dump_state --check` 两个 golden OK；`cargo build -p nfs4` ok；policy/doc links OK。

## 2. 阶段 4（合并后 lead gate）
- **default（R505, 无 overlay）**：numeric PASS [P327,P328,P447,P448,P537,P538]；raw PASS [P327,P328,P448,P537,P538]；pending [P207,P208]；raw pending [P447]；P207 composite 956/1008。
- **w2880 + hud_opponents overlay**：**numeric PASS [P207,P327,P328,P447,P448,P537,P538]**；pending **[P208]**；raw pending [P207,P447]。**P207 composite 1008/1008 granted**（hud_main 868 + sky 132 + fade 8）。
- **P447**：z 1392→**1493**、rhw 346→**1473**、uv 1481→**1500**、raw 343→**1470/1536**（color 1536）。edge 981/981、centre 489/489 全字段 exact；余 66/66 raw miss = slot11 shadow image 4120（未动）。

### 2.1 s4-sky2（`7631a855`→`f5d9390a`）：P207 composite 1008/1008
- 根因：`sub_456C00` 的 fan start 依赖三角形输入顶点序；upper 最后一个还在用 canonical S-H。upper diagonal 三角形必须传 `(q3,q0,q2)` 而不是 `(q0,q2,q3)`（Unicorn 跑真 retail 456C00 验证）。
- 改：`strip_push_quad` upper tri order 改 `[(3,0,2),(0,1,2)]`；upper 也用 `retail_clip=true`。新 test。
- Gate w2880：composite hud 868/868、sky **132/132**、fade 8/8 → matched 1008/1008 granted → P207 `MAPPED_COMPOSITE_FULL_NUMERIC_PASS` / numeric PASS / raw NOT_EXACT。default gate composite 954→956/1008（默认 hud 816 仍 FAIL）。engine tests 253。

### 2.2 s4-markfrd（`20782713`→`e7326dc1`）：P447 改读 FRD chunk6（tex2048/2054）
- TrackAssets 保留 HILLS TR.FRD chunk6 tex2048/2054 polygons（2296：1544 edge / 752 centre，texflags=0）；`retail_markings::build_frd_lines` 用 raw FRD f32 顶点，sub_434690 descriptor 序 (n1,n0,n3,n2) → index [1,0,3,1,3,2]；UV off_5B036C table 0x00（frd_static_local_uv）；color=block.shading。quads 进 static_frd_quads 由既有 sector/chunk gate 决定；procedural window/strip-cull 在 FRD markings active 时禁用。回退 `NFS4_FRD_MARKINGS=0`。
- Gate：P447 matched 512/512；z **1493**、rhw **1473**、uv **1500**、raw **1470**（from 343/1392/346/1481）；余 66 slot11 shadow。
- test 253；static_frd_quads 18579→20875（batches 679→681）。

### 2.3 s4-run8p328（`f497c1c7`→`a7eb7aaf`）：run8 P328 raw PASS
- overlay 加 `rival_primary_k`（7 数，main.rs 读 → `NFS4_CAPTURED_PRIMARY_K`）；run8 K = 0.933913…, 0.992704…, 0.947459…, 0.761427…, 1.015918…, 0.864583…, 1.401574…（每项是该段 4 通道 byte-round 可行区间中点）。
- run8 gate：P328 color 1353→**5262/5262** → **raw PASS**；numeric 7 → raw PASS [P327,P328,P448,P537,P538]，raw pending [P208,P447]（R505 gate 的 raw pending 仍 [P447]）。
- **Caveat**：K 是从 v4 颜色拟合的 per-run state（与 R505 的 K 同性质，R505 的 `NFS4_CAPTURED_PRIMARY_K` 也是 oracle-derived）；retail paint→206 formula 仍未找到（raw_ad4 里没有）。
- overlay：`build/recon/round669/run8_state_overlay_k.json`。

### 2.4 s4-run8p207head（`f33069d2`→`2e0e012c`）：minimap view mode
- state source：HUD slot-0 record dword+19（`sub_4CEE80(0)` = &unk_7C3D68 byte +0x4C）→ `sub_4DDF90` 的 a3；`sub_4DE2C0` cycle：0=small heading-up, **1=small north-up**, 2=large heading-up, 3=large north-up。R505 mode 0 (heading-up, θ5=124.39857°)；run8 **mode 1 → north-up, heading 0°**（更正 R668 的 2θ5 猜测：map builder y-flip M(h)）。
- 改：minimap cos/sin 参数化 `minimap_north_up(mode)`；`Engine.hud_map_mode`+setter；main.rs 读 overlay `hud_map_mode`；新 test。overlay `build/recon/round669/run8_state_overlay.json`（+hud_map_mode 1）。
- run8 gate：P207 hud_main subset **578→868/868 PASS**（draw477 310/310、478 16/16、487 402/402）；raw 2592/2604 —— 12 差全在 draw487：run8 v4 lap-time text "1:33.8?" vs engine 快照 "1:33.18"（2 glyph quad UV；XY/color/z/rhw exact）。engine tests 253。

### 2.5 s4-p208last（无改动）：P208 最后 1 顶点 — retail emulation 反而给引擎的 52
- Unicorn 直接跑 retail `454E60`+`456C00` 喂 run8 cell(6,4) 投影顶点 (82,95,96,83) → T2 [82,96,83] 输出 rhw **0x3b140d52 = 引擎值**（oracle 是 53）。FPCW 027F/037F 同。
- x87 逐指令重算 169 grid 点：53(0/169 差) 与 64 都对，24 会错 → 投影/精度没问题。
- 单 ULP 扰动搜索：可修 rhw 的 4 个点里 96 有 v4 unclipped见证（排除）；83 是唯一没被 v4 直接见证的。v4 tri54 是混合体（y/rhw 同 cell(6,5) T1；u 同 forward T2 的 scratch u_pre×inv）。reversed winding 也解释不了。
- 要定论还需同 run8 tick451 现场的 `sub_456C00` 中间 vertex pool（unk_67F3C8+36k / dword_67F2B0 / byte_680F20）或逐指令 trace；或看 THRASH driver 是否改写过 tri54。
- baseline gate 复跑：rhw 317/318、uv 318/318、raw_all 317、numeric PASS。

### 2.6 s1-gap669 / s4-statusdoc669
- s1-gap669 见 §1；statusdoc669 `67dddb56`→`6e1a3e19` 把 STAGE4_STATUS 刷到 R668（216→155 行）。

## 3. 下一步
1. **P208**（唯一 numeric pending）：余 1 顶点 ULP，需要同 run capture 中间状态或 driver trace。
2. **P447 raw**：余 66 slot11 shadow（image 4120，z23/rhw3/color66/uv30/raw0）。
3. **P207 raw**：R505 2826/3024；run8 2592/2604（lap-time text state）。
4. run8 oracle 的 state 仍是部分 oracle-derived（K、hud_opponents、hud_map_mode）。
5. 阶段 1：41 gap。
6. 清理 `build/tmp/wt_round669_*` 与 target。
