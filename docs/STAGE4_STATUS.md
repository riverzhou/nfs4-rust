# 阶段 4 现状（v4 tick451 内存数值 gate）

更新：2026-12-25（Round 672 合并后；base `2bd16c1a`，本文档单独提交）。口径：只比对内存顶点/管线字段，不用图片/MAE；present 报告单列（§4），不参与 gate 判定。`nfs4-align` 未改。交接见 [HANDOFF_2026-12-21_ROUND672.md](HANDOFF_2026-12-21_ROUND672.md)。

**一句话**：Round 672 合并后新增 **run8 oracle 全量 gate**：numeric **8/8**、pending `[]`、**raw-bit PASS 7 条**（P207/P327/P328/P447/P448/P537/P538）、**raw-bit pending 只剩 P208**（317/318，1 顶点 rhw 1 ULP）；**P207 composite raw 3024/3024**、**P447 raw 1500→1536/1536**（strip tile 改由 racer 自己的 FCE shadow box + 基向量 xz 推导，commit `1be6dfde`→合并 `bf8e8479`）。default gate（R505 oracle）仍 **6 条 numeric PASS**（P327/P328/P447/P448/P537/P538）、pending 仍 **P207/P208**、**raw-bit PASS 与 numeric PASS 同为这 6 条、raw-bit pending `[]`**；**w2880 + hud_opponents** 下 numeric PASS **7 条**（P207 加入）、pending 只剩 **P208**、**raw-bit PASS 同为这 7 条、raw-bit pending `[]`**（P207 composite raw **3024/3024 PASS**）。三者均 `missing=[]`、`out_of_scope=[P551]`、`overall=stage4_v4_gate PARTIAL_NOT_READY`、`ready=false`，阶段 4 未收口。

## 1. tick451 v4 gate（Round 672 合并后）

- default：`build/recon/round672/lead_gate_truedefault.json`；trace `lead_actual_truedefault.bin`；state `lead_state_truedefault.json`（sim_tick 451、lap 1/2、position 8/8、countdown 0.953125 s）；gate log `lead_run_truedefault.gatelog`、运行 log `lead_run_truedefault.log`（overlay=`build/recon/agent_round507/p4_rival/v6d_state_overlay.json`）。
- W2880 + hud_opponents：`build/recon/round672/lead_gate_w2880.json`；trace `lead_actual_w2880.bin`（`lead_state_w2880.json` 同 tick451）；运行 log 记录 overlay=`build/recon/round666/tick451_state_overlay.json`（`hud_canvas_width=2880` + `hud_opponents` 8 行）；gate log `lead_run_w2880.gatelog`、运行 log `lead_run_w2880.log`。
- **run8 oracle（Round 672 全量，最新）**：`build/recon/round672/run8final2_gate_v2.json`；trace `run8final2_actual_v2.bin`；state `run8final2_state_v2.json`（sim_tick 451、lap 1/2、position 8/8、countdown 0.953125 s）；overlay `run8_overlay_full.json`（= round671 `run8text_overlay_full.json` + note；`hud_best_lap_ticks=6006`、`hud_canvas_width=2880`、`hud_map_mode=1`、`hud_opponents` 8 行）；v4 oracle 为 run8 vb `build/recon/round666/s4_locator/run8/hud_buffers/primary_seq3720_tick451.bin` + meta `build/recon/round667/run8_oracle_meta.jsonl`。gate log `run8final2_gate_v2.log`、运行 log `run8final2_run_v2.log`。
- v4 oracle（R505，未改）：VB `build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin`，meta `build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl`。阈值逐字来自 `tools/memory_recon/stage4_dense_gate.py`（未放宽）；Round 665 的 layer-budget pairing tie-break 保留；**Round 672 未改 gate 阈值/配对/raw 判据**。
- 顶层列表（`missing_in_scope_pipelines=[]`、`out_of_scope_pipelines=[P551]`；三者均 `ready=false` / `stage4_v4_gate PARTIAL_NOT_READY`）：

| 配置 | numeric PASS | pending | raw-bit PASS | raw-bit pending |
|---|---|---|---|---|
| default（R505 oracle） | P327,P328,P447,P448,P537,P538 | P207,P208 | P327,P328,P447,P448,P537,P538 | **[]** |
| w2880 + hud_opponents | **P207**,P327,P328,P447,P448,P537,P538 | **P208** | P207,P327,P328,P447,P448,P537,P538 | **[]** |
| **run8 oracle（v2）** | **P207,P208**,P327,P328,P447,P448,P537,P538（**8/8**） | **[]** | **P207**,P327,P328,P447,P448,P537,P538（7） | **[P208]** |

default gate（R505 oracle）里 numeric PASS 的 6 条（W2880 的这 6 条逐字段相同；run8 v2 的 P327/P328/P448/P537/P538 也 numeric+raw PASS，顶点数见 §1.4）：

| pipeline | v4 draws/v/tris | matched tris | coverage / pair_bad | z/rhw/color/uv(1e-6) exact | raw-bit exact | numeric | raw-bit |
|---|---:|---:|---:|---|---:|---|---|
| P327 | 308 / 19665 / 6555 | 6555/6555 | 1.0 / 0 | 19665 / 19665 / 19665 / 19665 | 19665/19665 | PASS | PASS |
| P328 | 7 / 5415 / 1805 | 1805/1805 | 1.0 / 0 | 5415 / 5415 / 5415 / 5415 | 5415/5415 | PASS | PASS |
| P447 | 169 / 1536 / 512 | 512/512 | 1.0 / 0 | **1536 / 1536 / 1536 / 1536** | **1536/1536** | PASS | **PASS** |
| P448 | 14 / 84 / 28 | 28/28 | 1.0 / 0 | 84 / 84 / 84 / 84 | 84/84 | PASS | PASS |
| P537 | 2 / 102 / 34 | 34/34 | 1.0 / 0 | 102 / 102 / 102 / 102 | 102/102 | PASS | PASS |
| P538 | 1 / 6 / 2 | 2/2 | 1.0 / 0 | 6 / 6 / 6 / 6 | 6/6 | PASS | PASS |

6 条的 `failed_checks=[]`、`z_abs_mean=max=0`、`rhw_abs_mean=max=0`；P537/P538 的 raw-bit 不含 x/y：x/y NDC exact 为 54/102、3/6（1–2 ULP 表示差）。P447 的 raw 保持 **`PASS`**（`MAPPED_FULL_NUMERIC_PASS` + raw `PASS`）：z/rhw/color 1536/1536 逐位相等，uv(1e-6) 1536（abs mean 4.07e-9 / max **3.58e-7**，较 Round 671 的 2.87e-9 / 2.38e-7 略增，来自 FCE 公式 tile 与 R505 拟合常数 ≤4e-7 的差，仍 <1e-6），x/y NDC 1536/1536；归因与改动见 §1.2。P207 见 §1.1，P208 见 §1.3。

### 1.1 P207 composite / sky（Round 671 p207sky2 后口径；Round 672 未改）

composite_full 口径（Round 668 起，未改）：P207 35 个 v4 draws / 3024 v / 1008 tris 按 RenderDoc draw 号分三块——hud_main 14d/2604v/868t、sky 20d/396v/132t、fade 1d/24v/8t；每块用同一 `full_candidate_stats()`（阈值/配对/raw 判据不变）；**当且仅当三块都 numeric PASS 且覆盖 1008/1008（matched_vertices 3024、三个 engine group hash 互异、无重无漏）**才 `numeric_gate_scope=composite_full` 并把 P207 计入 numeric_pass_pipelines。

| 配置 | hud_main | sky | fade | composite matched tris | composite matched v | composite raw exact | granted |
|---|---:|---:|---:|---:|---:|---:|---|
| default（R505 oracle） | 816/868 FAIL | **132/132 PASS** | 8/8 PASS | 956/1008 | 2868 | 2790/2868 | false |
| **w2880 + hud_opponents** | **868/868 PASS** | **132/132 PASS** | 8/8 PASS | **1008/1008** | **3024** | **3024/3024 PASS** | **true** |
| **run8 oracle（v2）** | **868/868 PASS** | **132/132 PASS** | 8/8 PASS | **1008/1008** | **3024** | **3024/3024 PASS** | **true** |

- w2880 P207 **raw-bit PASS**：hud_main 868/868、matched_vertices 2604，z/rhw/color/uv(1e-6)/raw 全 2604；sky 132/132、396 v 的 z/rhw/color/uv(1e-6)/raw **全 396**（rhw **396/396**、uv abs max **0.0**）；fade 8/8、24 v 全字段 raw PASS。三块合计 raw 2604+396+24=**3024/3024**、`all_subsets_numeric_pass=true`、`all_subsets_raw_bit_pass=true`、`composite_scope_granted=true`、`not_granted_reasons=[]`；P207 条目 `status=MAPPED_COMPOSITE_FULL_NUMERIC_PASS`、`numeric_gate_scope=composite_full`、`raw_bit_exact_status=PASS`。
- **run8 v2 P207 同样 raw-bit PASS**：hud_main 868/868（2604 v，uv max 0）、sky 132/132（396 v，uv max 0）、fade 8/8（24 v）；合计 **3024/3024**、**1008/1008 tris**、`composite_scope_granted=true`；run8text 的 `hud_best_lap_ticks=6006` 与 p207sky2 的 sky 修正在最新 main 上合力成立（§1.4）。
- default P207：hud_main 仍 **816/868 FAIL**（matched_vertices 2448；color 2370、uv 2418、z 2448、rhw 2448、raw 2370、pair_bad 104）；sky **132/132 PASS**（396 v 全字段 raw exact，raw 396/396）；fade 8/8；composite **956/1008**（matched_vertices 2868、raw **2790/2868**）、`composite_scope_granted=false`、`raw_bit_exact_status=NOT_EXACT`、top-level pending 仍 `[P207,P208]`。
- **s4-p207sky2 根因/改动（Round 671，commit `f0f50c5c`→合并 `8604225b`，只改 `crates/nfs4-engine/src/sky.rs`，+235/−167）**：
  1. **lower top row**：retail `sub_4CB1B0` 在第一次 `sub_4CA930` 之后用**调整后的** `v76/v74` 重算 `v79=v76−v74`，再 `v78=v75+v79`（round670 用了调整前 v79 → top 行 z 端点差 6 ULP）。Unicorn 下 upper/lower/pano 三个 `sub_4CB1B0` 调用 row_a/row_b 各 **51/51 f32** 全等；新单测 `lower_top_row_reuses_the_adjusted_upper_bottom_row`。
  2. **upper clipped endpoints**：strip 层改走忠实 `sub_456C00` 算术裁剪器 `scene::clip_rvx_triangle_retail_screen`（经 `cloud_clip_triangle_retail`）替代齐次 `cloud_lerp` 路径：屏幕空间 `t`、`a−(a−b)*t`，被裁坐标**精确设为边界**；draw1 29→**69/69**、draw3 6→**75/75**。
  3. **panorama `sub_4CB810`**：`sub_4CB1B0(−80, 330)` 两行 → `flt_7C8B20=1.0`、`0.01` inset 的二次合成 → `sub_4CA9F0` 三组投影 → record `[out2[i], out3[i], out1[i+1], out1[i]]`、UV seeds `(0,0),(1,0),(1,1),(0,1)`、texture `(i+band)%8`（tick451 band=1）；draws 4..11 **54/54**。镜像 sky 198/198。
- 结果（Round 671 合并后保持）：sky raw **396/396**、rhw 396、uv 396（abs max 0）；w2880 P207 raw **3024/3024**、run8 v2 **3024/3024**、default **2790/2868**。
- caveat：`dword_7C84A4 != 0` 的 pano 高半区支路（`[out3[i], out2[i], out1[i], out1[i+1]]`，texture `v81>7`）无 tick451 dump 证据（=0），只实现 else 支路；旧 `strip_project` 已无调用（dead-code warning，未删）。W2880 / run8 的 `hud_canvas_width=2880` 只来自 env / overlay 字段（default 仍 3840，无 raw 853A98 证据）；`hud_opponents` 在 w2880 与 run8 都由 overlay 提供（run8 的 8 行名字为 v4 glyph UV 反解，见 §1.4）。P551 是 fullscreen presentation blit，不在 primary HUD buffer，`UNTRACKED_NOT_COMPARED`、out of scope。

### 1.2 P447 FRD chunk6 + shadow strips（Round 672 tile 公式）

- **run8 v2**：matched 512/512 tris、1536/1536 v、coverage 1.0、pair_bad 0、`MAPPED_FULL_NUMERIC_PASS`；z/rhw/color/uv(1e-6)/raw **全 1536/1536 PASS**、x/y NDC 1536/1536；uv abs max **2.384e-7**。Round 671 的 run8 gate 还是 **1470/1536**（uv 1500）；Round 672 v1（base `b74df964` 原样 + round672 overlay）为 **1500/1536**（z/rhw/color/x/y 已 1536，36 miss 全是 image 4120 的 v4 draw 456/461 两个 18v strip 的 UV）。
- **根因（Round 672）**：round670 的 `HILLS_SHADOW_TILE_U/V` 是按 strip index 拟合的 R505 常数，恰好对应 R505 的 racer 型号顺序 BMW5/FF50；run8 的 racer 顺序是 FM50/BMW5（`v6d_models=[LDIA,FM50,BMW5,LDIA,FF50,…]`）。run8 v4 UV 反解的有效 tile：draw 461 / racer1 FM50 `2.2016574 / 4.7173623`，draw 456 / racer2 BMW5 `1.9998550 / 4.9477598`；套 R505 常数 u/v 误差最大 0.1146（就是 36 个 miss）。
- **修（commit `1be6dfde`→合并 `bf8e8479`；2 files +77/−15）**：tile 改由**该 racer 自己的 FCE shadow box**（`car.fce` header half_width @+0x4c、half_length @+0x54）+ 基向量 xz 推导：`tile_u = 2*shadow_half_width*|right_xz| + 0.2`、`tile_v = 2*shadow_half_length*|forward_xz| + 0.2`（f32）。`crates/nfs4-engine/src/retail_markings.rs` 删 `HILLS_SHADOW_TILE_U/V`、新增 `shadow_strip_tile_u/v`；`crates/nfs4-engine/src/lib.rs` 的 `install_retail_shadows` 用 `self.rivals[k].shadow_box[0]/[2]` 与 `forward` 调这两个函数；FRD 顶点 snap、y+0.075、index/顺序、20 个 car-shadow quad 的 `retail_shadow_view` 两段式 view **未动**。
- **证据**：四组 (run, racer) 公式结果 vs v4 UV 反解 tile 差 ≤9e-7；精确 FRD chunk4 tex147 f32 顶点代入，run8 draw 456 max |Δu| 7.2e-8 / |Δv| 2.1e-7，draw 461 max |Δu| 8.8e-8 / |Δv| 5.4e-8；公式复现 round670 R505 拟合常数到 ≤4.1e-7。新单测 `shadow_strip_tile_comes_from_the_fce_shadow_box_and_basis`；`cargo test -p nfs4-engine --lib` **262 passed**。
- **run8 v2 逐 image**（`run8final2_residuals_v2.json`）：

| v4 image | 含义 | n | z | rhw | color | uv | raw |
|---|---|---:|---:|---:|---:|---:|---:|
| 4120 | slot11 阴影 64×64 | 66 | 66 | 66 | 66 | **66** | **66** |
| 6258 | slot1 边线 16×16 | 981 | 981 | 981 | 981 | 981 | 981 |
| 6288 | slot7 中心线 16×16 | 489 | 489 | 489 | 489 | 489 | 489 |
| 合计 | | 1536 | 1536 | 1536 | 1536 | **1536** | **1536** |

- **default R505 回归**：`default_gate_d1.json`（`s4_run8final2_default_check.py d1`，trace `default_actual_d1.bin`）与 Round 671 `gate_shadow30.json` 的 top-level 相同——numeric/raw PASS 仍 6/6、pending `[P207,P208]`、raw pending `[]`；P447 **1536/1536 raw PASS**，uv_abs_max 2.384e-7→**3.576e-7**（仍 <1e-6，`uv_affine_exact=1536`）。其余 pipeline 逐字段相同（仅 engine pipeline hash 随 shadow layer 内容变）。
- 背景（Round 671 shadow30，commit `7462114e`→合并 `d84b6010`）：`sub_4E9A50` 中途 `tmp[1]=0` 补上（`shadow_mat_vec`/`shadow_mat_t_vec` 按 x87 结合顺序、f64 中间、一次 f32 store）；`sub_509BE0` 内联 view transform 按 x87 两段舍入（先 f32 store 积、再加 translation），新 `RetailView::retail_shadow_camera_space` 只供 20 个 FCE shadow-box 顶点。这使 default/run8 的 z/rhw 到 1536。Round 670 的 2×18v strip（FRD 原 f32 顶点 + y 0.075 + racer-anchored UV）保持。

### 1.3 P208 最后 1 ULP（Round 672 p208cap2；无代码改动）

- **run8 v2 gate**：P208 matched **106/106**、318 v、106 tris；z/color/uv 318、rhw **317/318**（abs max 2.328e-10）、raw **317/318**、numeric PASS / raw NOT_EXACT、`MAPPED_FULL_NUMERIC_PASS`；raw pending `[P208]`（run8 numeric pending `[]`）。default gate 的 P208 仍 `UNTRACKED_NOT_COMPARED`（best overlap/union matched 5/106）；w2880 同。
- **唯一坏点**（`run8final2_residuals_v2.json` → `P208.bad_raw_vertices`）：v4_idx **164**、eng_idx 163、v4 draw 2（P208 cloud grid）；x=1.0，y=−0.7355437874794006；z 双方 `0x3f7f898f` exact、color exact；**oracle rhw `0x3b140d53` vs engine `0x3b140d52`（1 ULP）**；u `0x40d7c57d` vs `0x40d7c57e`、v `0x40b5999e` vs `0x40b5999f`（各 1 ULP，uv_diff 4.77e-7 < 1e-6，uv 计数 318/318）。另 3 个 spec 不一致（v4_idx 312/313/315，flags=4 死字段，不计 raw）。
- **Round 672 p208cap2**（无 tracked 改动、**无 commit**）：受控 launch 一次（fresh copy、menu_ready 2.1507 s + 老 auto_race、LATE ATTACH tick 8、hook `nfs4.exe+0x56c00`、arm 恰好 `[451,451]`）。**JS 侧成功**：tick451 `byTick=660`（=2×330），`checkedCloud=94`（=2×47 cloud batch）、`checkedOther=566`、`captured=94`、`errorCount=0`；采样 tick 450..454 连续（**没有跳 tick**）。**失败**：Python `onmsg` 把变量 `blobs_fh` 写成 `blob_fh` → 94 次 `NameError`，`clip_calls_meta.jsonl` / `clip_calls_blobs.bin` 都 **0 B**，94 条 entry Rvx/clip/pool-before-after 全部丢失、不可恢复。脚本已修（`blobs_fh` + try/except + EMERGENCY hex 兜底，closure/`py_compile`/`node --check` 验证），**本轮 launch 没生效**。
- **salvage**（`s4_p208cap2_evidence.json`）：`primary_tick451.bin` / `primary_tick452.bin`（各 1,223,160 B，30579×40 B，cloud 记录 93..405 = 312 v）；min direct v 451 `0.6765026450` / 452 `0.6780027151`（≈ snapshot scroll 451 `0.6765027046` / 452 `0.6780027151`）；u_pre/v_pre 自洽 312/312；coincident cluster **73 / 70 / 5**（5 簇 (rhw,u) 有 1-ULP 差）；`cloud_project` 对新 grid 仍非逐位（rhw 0/312、x/y 0/312；median |dx|=0.0318 px、|dy|=0.0061 px，max dx 810.6 / dy 256.7 px）→ **不能当 oracle**。抽样相位会随采样落点变，本轮 tick T 的 primary 带 snapshot T（round671 在 tick450 读到 snapshot449），引用要按 min direct v bits 对，不能写死 T−1。
- **结论**：仍无 tick451 的入口/pool 现场 → 不能对 run8 tri54 R 的 hybrid 定论；P208 raw 仍 **317/318**。下一轮：用已修的 capture 做 **dry-run**（假 message + dummy 16723 B）确认写盘后，再 launch 一次；预期窗口内 ~94 hits（2×47），按 94 预算（16,723 B/条 ≈ 1.57 MB binary）；也可 JS 侧直接 Frida `File` append 绕开 Python。Round 671 旧证据仍成立：tick450 只见到 1 组 330、47/47 mirror 逐位一致；pool slot3 每次 9 f32 全写；tri54 R 是 T1 的 y/rhw + T2 的 u_pre 的 hybrid；入口 Rvx +8 不总是 1/rhw。

### 1.4 run8 自身 state + oracle（Round 672 run8final2 v2）

- **run8 v2 gate**（`run8final2_gate_v2.json`，`round672` overlay，`1be6dfde`→合并 `bf8e8479`）：numeric PASS 8/8、pending `[]`、raw PASS 7（P207,P327,P328,P447,P448,P537,P538）、raw pending `[P208]`；`out_of_scope=[P551]`、`missing=[]`、`ready=false`。P207 composite **3024/3024**（hud_main 2604 uv max 0、sky 396 uv max 0、fade 24）；P447 **1536/1536**（uv max 2.384e-7）；P208 317/318（§1.3）；P327 19434/19434 raw（6478 tris）、P328 5262/5262 raw（1754 tris）、P448 84/84、P537 102/102、P538 6/6。
- v1（base `b74df964` 原样 + round672 overlay）：numeric 8/8、pending `[]`、raw PASS 6、raw pending `[P208,P447]`；P207 已经 3024/3024，P447 1500/1536。v1→v2 只有 P447 的 raw/uv 变化，其余逐字段相同（只 engine pipeline hash 变）。工件：`run8final2_gate_v1.json`、`run8final2_actual_v1.bin`。
- overlay `run8_overlay_full.json` = round671 `run8text_overlay_full.json` + `_round672_note`；= round670 full + `hud_best_lap_ticks: 6006`（RECORDS.DAT +4 = 6006 ticks，64Hz，`sub_4D5100` → `1:33.84`）。日志确认进了 engine：`hud_best_lap_ticks: 6006`、`hud_canvas_width: 2880`、`hud_map_mode: 1`、`hud_opponents: 8 state-built rows`、rivals 型号 `[FM50,BMW5,LDIA,FF50,P911,P911,FM50]`。oracle vb/meta 同 round670/671（未改）。
- **run8text（Round 671，commit `9e1b5245`→合并 `4867399f`）**：run8 v4 draw487 row196 解码 = `1:33.84`；x=193 字形 = 640.FFN code 0x34 `'4'`（FFN 11B 记录 offset 252）；时间 state 走 `sub_4CFBE0` HUD slot mode2，best = min(7C4B28, racer+568)，`dword_7C4B28 = 72B3EC = base+4+532*track → record 首 u32`，RECORDS.DAT +4 = 6006 → 1:33.84（pairfinal 5964 → 1:33.18）；FFN640_GLYPHS 补 4/5/6/7/9；新 `hud_time_row_draw`；overlay `hud_best_lap_ticks: 6006`；2 test；**run8 hud_main raw 2604/2604 PASS**（uv max 0）。这些现在包含在 v2 全量 gate 里。
- **run8 p207sky2（Round 671）**：run8 sky raw 233→396/396（rhw/uv 396，uv max 0）；当时 hud_main 2592/2604、composite 3012/3024，与本轮 run8text + tile 修复后合并成 3024/3024。
- caveat：run8 的 `rival_primary_k`（per-run 标量，从 run8 v4 P328 两色簇反推，非 raw_ad4；paint→206 dark 公式 UNKNOWN）、`hud_map_mode=1`（v4 HUD slot0 byte+0x4C→`sub_4DDF90` a3 反推）、`hud_opponents` 名字（v4 glyph UV 反解）、`rival_extra_parts` 都是 oracle-derived；`hud_best_lap_ticks=6006` 来自 RECORDS.DAT（+ pairfinal 全内存 record 表布局 + v4 UV 文本交叉验证），run8 没有全内存 dump 直接读 `dword_7C4B28`。

## 2. Round 672 变动摘要

| 项 | 结果 | 报告 / 工件（`build/recon/round672/`） |
|---|---|---|
| s4-run8final2 | run8 v2：numeric **8/8**、pending `[]`、raw PASS **7**、raw pending `[P208]`；P207 composite raw **3024/3024**；P447 run8 raw **1500→1536/1536**（tile 由 racer 自己的 FCE shadow box + 基向量 xz 推导，commit `1be6dfde`→合并 `bf8e8479`）；default 无回归（P447 1536/1536，uv max 3.58e-7）；engine **262 passed**。 | `s4_run8final2_REPORT.md`、`run8final2_gate_v2.json`、`run8final2_actual_v2.bin`、`run8_overlay_full.json`、`run8final2_residuals_v2.json`、`run8final2_strip_uv_exact.py`、`default_gate_d1.json` |
| s4-present3 | report-only（无 commit）：(A) 默认 state 4K vs pairfinal RGB MAE **0.221033509**（was 0.004764500；PSNR 34.54、diff 0.7497%）；(B) truedefault tick451 4K vs tick451 retail PNG **1.050917286**（was 1.259704499）；归因：minimap 网格线宽实测 5→9 px（commit `b59e57ca`，内存推导），HUD err share 94.18%、draw 6989 占 74.81%；非调参。 | `s4_present3_REPORT.md`、`present_compare.json`、`present_compare_truedefault_vs_tick451_retail.json`、`present_classes/present_class_stats.json` |
| s4-p208cap2 | 一次 launch：JS 侧 94 hits（tick451 660=2×330、errorCount 0、tick 未跳）；Python `blob_fh` typo → 94 条全部丢失（0 B），无定论；P208 raw 仍 317/318；salvage primary 451/452、clusters 73/70/5、cloud_project 仍非逐位（rhw 0/312）。脚本已修，提前做 dry-run。 | `s4_p208cap2_REPORT.md`、`s4_p208cap2_evidence.json`、`p208cap2_run1/primary_tick451.bin` |
| s1-gap672 | **Stage1**：fields 560→**572**、covered 2904→**3036**、unknown 604→**472**、gaps 34→**33**、instance unknown 4748→**3692**。Racer 421→**433** fields、covered 2196→**2328/2772 (83.98%)**、unknown 576→**444**、gaps 27→**26**；闭合 0x774..0x7F8 132 B = 12 个 inferred AI profile snapshot 字段。 | `s1_gap672_REPORT.md`、`s1_gap672_quant.json`、`s1_gap672_evidence.json` |
| s4-statusdoc673 | `docs/STAGE4_STATUS.md` 刷到 Round 672 合并后（base `2bd16c1a`）；只改这一份 tracked 文档。 | `build/recon/round673/s4_statusdoc673_REPORT.md` |

合并后的 landed commits：`1ab10307`（statusdoc671）、`18d9f06e`（gap672）、`bf8e8479`（shadow tile UV）、`2bd16c1a`（handoff）。Round 672 lead 校验（`lead_test_libs.log`，`cargo test -p nfs4-engine -p nfs4-assets -p nfs4-gfx -p nfs4-memory --lib`）：**388 passed / 1 ignored / 0 failed**（44+262+23+59）；`lead_build_nfs4.log` 构建成功；handoff 记录 `dump_state --check` 两个 golden OK、inventory **verified 5618 / partial 0**、policy/doc links OK；s1-gap672 自检 58/58、unittest 134 OK (8 skipped)、`check_doc_links.py` 407 links / 409 md OK。本 statusdoc673 的 `python scripts/check_doc_links.py`：checked **407** local links in **410** tracked .md files → all resolve（exit 0）；`git diff --check` clean。

## 3. 多帧复核（Round 666 `s4-multi666`；Round 667–672 未重跑）

| tick | P327 numeric/raw | P327 matched tris | P328 numeric/raw | P328 matched tris |
|---:|---|---:|---|---:|
| 451, 453, 459, 460, 461, 462 | PASS / PASS | 6555/6555（19665/19665 v） | PASS / PASS | 1805/1805（5415/5415 v） |

6/6 tick 的 z/rhw/color/uv/raw 全 exact、`failed_checks=[]`、`z_abs_max=rhw_abs_max=0`；P537/P538 也是 6/6 numeric+raw PASS。该运行 base `6c1d9296`（早于 minimapw/textorder 合并），HUD width 默认 3840，因此其中 P207 为旧 518/868，不当作本轮 default gate 的 P207 数字。6 个 tick 的 v4 buffer 来自同一张 R505 capture，只有 tick451 有 RenderDoc meta（其余 5 个 tick 沿用 tick451 的 draw 列表）。工件：`build/recon/round666/s4_frames/s4_multi666_results.json`、`gate_tick*.json`、`s4_multi666_REPORT.md`。

## 4. Present 报告（report-only，不是阶段 4 验收）

Round 672 的 `s4-present3` 重跑（`build/recon/round672/s4_present3_REPORT.md`，无 tracked 改动、无 commit；两次 4K run 日志均 `retail HUD main textures: atlas=yes font=true marker=true`）。oracle `build/recon/journals/pairfinal.rdc_4k.png` 是旧 `nfs4-thrash` replay 的 present 图，**不是 retail 真值**；不用于调参或 gate。

| 对比 | RGB MAE (8-bit) | PSNR RGB | diff px / % | max |
|---|---:|---:|---:|---:|
| **(A) 默认 state 4K vs pairfinal**（主结果） | **0.221033509**（was 0.004764500） | 34.538934 dB（was 56.901990） | 62,180 / 0.749662% | 255 |
| **(B) truedefault tick451 4K vs tick451 retail PNG** | **1.050917286**（was 1.259704499） | 31.154960 dB（was 29.526925） | 846,048 / 10.200231% | 255 |

- (A) RGBA MAE 0.165775131、alpha-only diff 0；class 诊断 HUD MAE **1.052217** / err share **94.18%**（round664 0.000800 / 3.32%），scene 0.020013 / 5.82%，sky 0.00000379 / 0.0003%；单 draw **6989** 占 **74.81%** err share。
- **归因（实测）**：误差 94.18% 在 HUD，集中在 minimap；minimap 绿色网格线宽 **5 px → 9 px**（2160 高，y=250/300/330 三条横线实测），对应 commit `b59e57ca`「minimap line half-width is retail THRASH H/480 (9px at 2160)」。即内存推导的 line-width 修复让默认 state 与旧 in-house pairfinal replay oracle 分叉（旧 oracle 线宽是错的 5 px 量级），**不是参考图调参**。
- (B) 相对 round664 **变好**：RGB MAE −0.208787、PSNR +1.628035 dB、diff px −43,264；剩余差主要仍是 state 差异（HUD 名单/minimap 线宽/marker/镜像内容等）与少量未闭环几何，不是验证通过。跨 state 参考：(B) vs pairfinal 0.452209563；(A) vs tick451 retail 1.265680419。
- `present_compare.json` 的 legacy `stage4_report_eligible=true` / `gate.status=PASS` 读音 `build/recon/dense_audit_results.json`（sha `83db3cdb…`，mtime 2026-12-20T05:54:13Z，round308 旧 dump 的 audit），**不是当前 HEAD 重新数值通过 dense**。Round 672 (B) trace 的现代 v4 gate（3840 truedefault，信息性）仍 numeric/raw PASS 6 条、pending [P207,P208]、`PARTIAL_NOT_READY`；w2880 结论以 §1 的 lead gate 为准。

## 5. 阶段 1（s1-gap672 合并后）

| 项 | Round 663 | Round 664 | Round 666 | Round 667 | Round 668 | Round 669 | Round 670 | Round 671 | Round 672（当前） |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| fields | 382 | 412 | 480 | 492 | 526 | 543 | 556 | 560 | **572** |
| covered B | 2069 | 2177 | 2472 | 2511 | 2699 | 2815 | 2860 | 2904 | **3036** |
| unknown B | 1439 | 1331 | 1036 | 997 | 809 | 693 | 648 | 604 | **472** |
| gaps | 43 | 48 | 44 | 44 | 43 | 41 | 35 | 34 | **33** |
| instance unknown B | 11416 | 10552 | 8204 | 7892 | 6388 | 5460 | 5100 | 4748 | **3692** |

Racer 子集：**433 fields**、covered **2328/2772 = 83.98%**、unknown **444**、gaps **26**。Round 672（commit `a12ea232`→合并 `18d9f06e`）把最大剩余 Racer gap `0x774..0x7F8`（132 B）命名为 **12 个 `inferred` 字段**：`ai_radio_record_ptr` (0x774)、`ai_profile_deadline_tick` (0x778)、`ai_profile_progress_node` (0x77C)、`ai_profile_flags` (0x77E)、`ai_profile_position` (0x780)、`ai_profile_orientation` (0x78C, f32x9)、`ai_profile_velocity` (0x7B0)、`ai_profile_angular_velocity` (0x7BC)、`ai_profile_applied_tick` (0x7C8)、`ai_profile_age_ticks` (0x7CC)、`ai_profile_aux_block` (0x7D0, f32x9)、`ai_profile_speed_target` (0x7F4)。依据：`sub_5241C0` 从按 `grid_slot`（racer+0x1E8）索引的 128-byte AI profile 记录（0x87E3BC 起）拷入 racer 的快照，另含 `sub_4013B0` 写入的 20-byte AI action 记录指针；5 dumps × 8 racer = 40/40 该区间全 0。`ai_profile_aux_block` / `ai_profile_progress_node` 是 writer-only（未证语义），12 个字段全部 inferred。两份 golden 各 8 racer ×12 新键（每文件 96 key，全 0）：`docs/data/pairfinal_state.json`、`docs/data/gstate_frame1435_state.json`。无新 type，`nfs4-memory` 不需改。余下最大 Racer gap 是 `0x23C..0x2A4`（104 B）。Round663 的 4 个 capture campaign（C664-A..D，基于 43-gap ledger）尚未按新 33-gap ledger 重算，仍见 `build/recon/round664/s1_captureplan_REPORT.md`。

## 6. 复现与工件

```bash
# Round 672 合并后 default gate（pending 未清，exit 1 是预期）
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round672/lead_actual_truedefault.bin \
  --v4-vb build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin \
  --meta build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl \
  --out-json build/recon/round673/gate_summary_repro.json

# w2880 + hud_opponents：同命令，--trace 换 build/recon/round672/lead_actual_w2880.bin
# （trace 由 overlay build/recon/round666/tick451_state_overlay.json 产生，见 lead_run_w2880.log）

# run8 oracle v2（Round 672，numeric 8/8、raw pending [P208]）
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round672/run8final2_actual_v2.bin \
  --v4-vb build/recon/round666/s4_locator/run8/hud_buffers/primary_seq3720_tick451.bin \
  --meta build/recon/round667/run8_oracle_meta.jsonl \
  --out-json build/recon/round673/gate_run8final2_repro.json

# default R505 回归（tile 公式后，P447 1536 raw PASS；由 s4_run8final2_default_check.py d1 产生）
#   --trace build/recon/round672/default_actual_d1.bin（输出 default_gate_d1.json）

python scripts/check_doc_links.py
```

- gate 工件（`build/recon/round672/`）：`lead_gate_truedefault.json`、`lead_gate_w2880.json`、`lead_run_truedefault.gatelog` / `.log`、`lead_run_w2880.gatelog` / `.log`、`lead_actual_truedefault.bin`、`lead_actual_w2880.bin`、`lead_state_truedefault.json`、`lead_state_w2880.json`、`lead_test_libs.log`、`lead_build_nfs4.log`；run8：`run8final2_gate_v1.json`、`run8final2_gate_v2.json`、`run8final2_actual_v1.bin`、`run8final2_actual_v2.bin`、`run8final2_state_v1.json`、`run8final2_state_v2.json`、`run8_overlay_full.json`、`run8final2_residuals_v1.json`、`run8final2_residuals_v2.json`、`strip_uv_analysis.json`、`strip_uv_formula_exact.json`；default 回归：`default_actual_d1.bin`、`default_gate_d1.json`；present：`present_compare.json`、`present_compare_truedefault_vs_tick451_retail.json`、`present_compare_truedefault_vs_pairfinal.json`、`present_compare_default_vs_tick451_retail.json`、`present_engine_4k.png`、`present_engine_4k_truedefault.png`、`present_classes/present_class_stats.json`；p208cap2：`s4_p208cap2_evidence.json`、`p208cap2_run1/primary_tick451.bin`、`p208cap2_run1/primary_tick452.bin`、`p208cap2_run1/capture_meta.json`、`p208cap2_run1/clip_calls_meta.jsonl`（0 B）、`p208cap2_run1/clip_calls_blobs.bin`（0 B）；s1：`s1_gap672_quant.json`、`s1_gap672_evidence.json`、`s1_gap672_gap_ledger_after_round672.json`。
- 各专题：`s4_run8final2_REPORT.md`、`s4_present3_REPORT.md`、`s4_p208cap2_REPORT.md`、`s1_gap672_REPORT.md`、`s4_statusdoc672_REPORT.md`。本文件的报告：`build/recon/round673/s4_statusdoc673_REPORT.md`。
- Round 671 的 `lead_gate_truedefault.json` / `lead_gate_w2880.json` / `gate_shadow30.json` / `gate_sky2_w2880.json` / `run8_gate_r671.json`、`run8text_gate_v2.json` 等仍在 `build/recon/round671/`（历史对比用）；Round 670 的工件在 `build/recon/round670/`。
- `build/` 被 gitignore，不提交。

## 7. 未闭环

- `ready=false`：run8 v2 numeric 8/8、pending `[]`，但 raw pending 只剩 **P208**（1 ULP）；default numeric 6/8、pending `[P207,P208]`、raw pending `[]`；w2880 numeric 7/8、pending `[P208]`、raw pending `[]`；三者都是 `stage4_v4_gate PARTIAL_NOT_READY`。
- **P208（唯一 raw pending）**：run8 numeric PASS 106/106，raw **317/318**（v4_idx 164，rhw `0x3b140d52` vs `0x3b140d53`，1 ULP）；THRASH driver 不改写、pool 不去重，tri54 是 y/rhw=T1、u_pre=T2 的 clip 层真混合；Round 671 p208cap 只拿到 tick450（同帧相位）cloud batch 47/47，本 run 无 hybrid、pool 每次全写；Round 672 p208cap2 的 JS 侧成功拿到 tick451 94 个命中但 Python 收包 typo 把 94 条丢光 → 仍无法复现 run8 的 hybrid。下一轮用已修 capture（dry-run 后）再 launch，按 94 预算。default/w2880 gate 的 P208 仍 `UNTRACKED_NOT_COMPARED`（best overlap 5/106）。
- **P207**：w2880 与 run8 v2 都 **numeric PASS + raw-bit PASS**（composite **1008/1008 granted**、raw **3024/3024**、sky 396/396）；default 仍 **816/868 hud_main FAIL** → composite **956/1008**、raw **2790/2868**、未 grant（pending P207）。w2880/run8 的 width / hud_opponents 仍是 overlay/env 派生；P551 out-of-scope；`dword_7C84A4!=0` pano 支路无 oracle。
- **P447**：R505 default/w2880 与 run8 v2 都 **numeric PASS + raw PASS 1536/1536**（z/rhw/color/uv 全 1536）。run8 的 36 个 UV miss 已由 FCE shadow box + 基向量 xz 的 tile 公式闭合（commit `1be6dfde`→合并 `bf8e8479`）；default uv max 3.58e-7（仍 <1e-6）。
- **P328**：run8 numeric PASS + raw PASS，K 是 run8 v4 颜色反推的 per-run state（paint→206 公式仍 UNKNOWN）；default gate 的 P328 raw PASS 保持（R505 K）。
- **run8 state** 仍部分 oracle-derived（`rival_primary_k`、`hud_opponents`、`hud_map_mode`、`rival_extra_parts`、`hud_best_lap_ticks=6006`）；run8 没有全内存 dump 直接读 `dword_7C4B28`。
- 阶段 1：**33 gap**（Racer 26），最大 Racer gap `0x23C..0x2A4` 104 B；Racer AI profile snapshot `0x774..0x7F8` 已按 12 个 inferred 字段闭合。
- 阶段 4 exit / 阶段 5 未开始。
