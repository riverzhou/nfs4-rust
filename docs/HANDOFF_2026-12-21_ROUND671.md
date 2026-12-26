# Round 671 交接：**w2880 gate numeric+raw 全 PASS（只 pending P208）；P447 raw 1536/1536；P207 raw 3024/3024；run8 hud_main raw PASS**

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial（pending P208；raw pending []），阶段 5 未开始。HEAD 前 `cf9bb804`。

## 1. 计数 / 测试
- inventory **verified 5618 / partial 0**。
- 阶段 1（s1-gap671）：4 个 verified RESERVED 字段 44B（`part_effect_state_reserved_0_31` u8x32 @0xA98、`..._32_35` @0xAB8、`..._36_39` @0xABC、`..._40_43` @0xAC0；0x50B effect-state block 的 tail，whole-exe operand scan 0 引用）→ fields **560**、covered **2904**、unknown **604**、gaps **34**；instance 4748；Racer 421 fields / 2196 covered (79.22%) / 576 unknown / 27 gaps。
- `cargo test -p nfs4-engine -p nfs4-assets -p nfs4-gfx -p nfs4-memory --lib` **387 passed**；`dump_state --check` 两个 golden OK；`cargo build -p nfs4` ok；policy/doc links OK。

## 2. 阶段 4（合并后 lead gate）
- **default（R505）**：numeric PASS [P327,P328,P447,P448,P537,P538]；**raw PASS 同列表**；pending [P207,P208]；**raw pending []**。P207 default composite 956/1008 raw 2790。
- **w2880 + hud_opponents**：numeric PASS [P207,P327,P328,P447,P448,P537,P538]；**raw PASS 同列表**；**pending [P208]；raw pending []**。P207 composite 1008 granted，raw **3024/3024**；P447 raw **1536**。
- **run8 oracle**（run8_state_overlay_full + run8text overlay）：numeric 8/8、pending []；raw pending 在 run8text 之后为 [P207(sky), P208, P447]；p207sky2 之后 run8 P207 sky 396/396 → composite raw 3012/3024（余 12 = lap-time? 已被 run8text 修掉 → 需重跑确认）。run8 shadow30 的 effect 未测（shadow30 的 ground 来自 raw_ad4 +0xA4/+0xC8 → 可能也适用）。

### 2.1 s4-shadow30（`7462114e`→`d84b6010`）：P447 raw 1536/1536 PASS
- 两处根因：① round670 Python 复刻漏了 `sub_4E9A50` 的 `mov [ebp+var_24],edx`（tmp[1]=0）；② `sub_509BE0` 内联 view transform 是**两段舍入**（3×3 积 fstp f32 再加 view translation 再 fstp），与 454100 的单次 f64 不同。
- 改：`retail_markings.rs` ShadowCarQuad 加 racer+0xA4 ground_matrix / +0xC8 ground_origin；`build_shadow_car_quads` 走 `sub_5099C0→sub_54BB90→sub_4E9A50 (tmp.y=0) → +0.075`；x87 顺序矩阵乘 helper + test；`RetailView::retail_shadow_camera_space`；scene `SceneVertex.retail_shadow_view`；lib Rival.captured_shadow_ground；main.rs 解析 raw_ad4 +0xA4 (9 f32) +0xC8 (3 f32)。
- Gate default：P447 matched 512/1536，z/rhw/color/uv **1536**，raw **1536/1536 PASS**；per-image 4120 66/66、6258 981/981、6288 489/489；z/rhw max 0；x/y NDC 1536/1536。**raw PASS 6/6；raw pending []**。engine tests 259。

### 2.2 s4-p207sky2（`f0f50c5c`→`8604225b`）：P207 w2880 raw 3024/3024
- 三修：① lower top row：retail `sub_4CB1B0` 在第一次 sub_4CA930 后从 adjusted rows 重算 `v79=v76−v74`，再 `v78=v75+v79`（round670 用了 pre-adjustment v79 → top row z 6 ULP 差）；Unicorn 51/51 f32。② upper clipped endpoints：strip 层改 faithful `cloud_clip_triangle_retail`（scene::clip_rvx_triangle_retail_screen，screen-space t、clipped coord 精确设为 boundary）替代 homogeneous cloud_lerp。③ panorama：实现 `sub_4CB810`（rows −80/330、flt_7C8B20=1.0 0.01 inset、out1/2/3、record [out2[i],out3[i],out1[i+1],out1[i]]、tex=(i+band)%8）。
- Gate w2880：P207 composite raw **3024/3024 PASS**、sky 396/396、rhw 396、uv 396（abs max 0）、z 396、color 396；hud_main 2604/2604、fade 24/24。逐 draw：draw1 69/69、draw3 75/75、pano 54/54、mirror 198/198。**raw PASS [P207,P327,P328,P448,P537,P538]，raw pending [P447]**（shad30 合后变 []）。engine tests 258。
- run8 同 binary：P207 sky 396/396，composite raw 3012/3024（余 12 = hud_main lap-time）。
- 未闭合：`dword_7C84A4!=0` pano 分支（无 dump 证据，tick451=0；仅 else 分支）。

### 2.3 s4-run8text（`9e1b5245`→`4867399f`）：run8 lap-time text
- run8 v4 draw487 row196 解码 = **`1:33.84`**；x=193 字形 = 640.FFN code 0x34 `'4'`（u0 v5 w14 h18 adv13，FFN 11B 记录表 offset 252）。
- 时间 state：retail `sub_4CFBE0` HUD slot mode2：current lap `v12 = 853B5C − racer+560`（451<512 →0 → 0:00.00）；best `v13=min(7C4B28, racer+568)`；`dword_7C4B28 = sub_52C340 → sub_49A680 → 72B3EC=base+4+532*track → record 首 u32`；`E:\NFS4\SAVEDATA\RECORDS.DAT` +4=6006 ticks → **1:33.84**（pairfinal 5964 → 1:33.18）。
- 改：FFN640_GLYPHS 补 digit 4/5/6/7/9；新 `hud_time_row_draw(row,text)`；overlay `hud_best_lap_ticks: 6006`（run8text_overlay_full.json）；2 test。**run8 hud_main raw 2592→2604/2604 PASS**（uv abs max 0.4375→0.0）；P207 composite raw 2849→2861；tests 258。

### 2.4 s4-p208cap（无 commit）：一次受控 launch 抓 sub_456C00 输入（tick450 only）
- launch 成功（menu_ready_launcher 4.57s，老 auto_race，LATE ATTACH tick7）；hook nfs4+0x56C00 入口/出口：125 万 calls，330 captured，0 error。
- **只抓到 tick450**：每 call ~20KB hex 抓取把游戏线程拖了 ~0.91s → tick451 被跳过。但 tick450 的 cloud v offset = 0.67500269 与 run8 tick451 oracle 同帧相位。
- tick450 的 cloud clip 批次 47 calls（seq15..61）**47/47 与 mirror 逐位一致**（23 accept 的 x,y,z,rhw,u,v 全部同；24 reject 同）→ 本 run 无 hybrid。
- 本 run T1(6,5) 与 T2(6,4) 的 R 的 y/rhw **完全相同**（y 0x438dbf2d、rhw 0x3b140c9e），只 u 差 1 ULP（T2 …6d0 vs T1 …6cf）→ run8 hybrid 仍未解释。
- pool slot3=0x67f434 两次复用，9 个 f32 全写（无残留）；`+8` 是 scratch，不是 clip z（sub_456C00 的 near plane 用 rhw，16/47→47/47）。
- advice：JS 先用 cloud u/v 便宜字段过滤、binary send、arm [451,451]。

### 2.5 s1-gap671 / statusdoc671
- gap671 见 §1；statusdoc671 `4d13e228`→`e7e4e2f8` STAGE4_STATUS → R670。

## 3. 下一步
1. **P208**（唯一 numeric pending；raw 317/318）：需同 run tick451 的 456C00 输入/pool（本轮抓 tick450 时被 20KB hex 拖过 451；下轮轻量 hook）。
2. 重跑 run8 gate 复核 run8text + p207sky2 + shadow30 的合力（预期 numeric 8/8 + raw 只 P208）。
3. 阶段 1：34 gap。
4. 清理 `build/tmp/wt_round671_*` 与 target。
