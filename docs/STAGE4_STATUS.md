# 阶段 4 现状（v4 tick451 内存数值 gate）

更新：2026-12-25（Round 675 合并后；base `1a7b5cf5`，Round 676 文档提交）。口径：只比对内存顶点/管线字段，不用图片/MAE；present 报告单列（§4），不参与 gate 判定。`nfs4-align` 未改。交接见 [HANDOFF_2026-12-21_ROUND675.md](HANDOFF_2026-12-21_ROUND675.md)，阶段 4 汇总报告见 [STAGE4_FINAL.md](STAGE4_FINAL.md)。

**一句话**：Round 675 无 engine 改动，三条 tick451 gate 数字与 Round 672 相同。run8 oracle v2 **numeric 8/8**、pending `[]`、**raw-bit PASS 7 条**（P207/P327/P328/P447/P448/P537/P538）、**raw-bit pending 只剩 P208**（317/318，1 顶点 rhw 1 ULP）；default（R505 oracle）numeric **6 条**（P327/P328/P447/P448/P537/P538）、pending **P207/P208**、raw-bit PASS 同为这 6 条、raw-bit pending `[]`；w2880 + hud_opponents 下 numeric PASS **7 条**（P207 加入）、pending 只剩 **P208**、raw-bit pending `[]`。三者均 `missing=[]`、`out_of_scope=[P551]`、`overall=stage4_v4_gate PARTIAL_NOT_READY`、`ready=false`，阶段 4 未收口。Round 675 新增：**p208watch 硬件写 watch 命中 12 次**，直接实证 retail driver 对 tri54 R 的 40B 记录的 3-chunk 写序（0x3D27E/0x3D283/0x3D289；tick448×1、453×1、454×2，每次完整重写 3 hits，tick454 两遍逐位相同），但首次异常回调 `Thread.backtrace` 57 ms 使 tick 从 448 跳到 453，**tick450 窗口未观测、captured=0**，P208 仍 317/318 pending `[P208]`；**W 不是油门**（活动 15 表 slot2=throttle 是手柄轴/按钮，W=slot12=gear7）→ keyfix 在临时副本 `config.dat` 预改绑定或运行期 `rebind_drive_keys_keyboard`，7 tests 过（未 launch 验证）；**Stage1 641/3321/187/25**（Racer 502/2613/159/18，instance unknown 1412，最大 gap 40B；s1-gap675 + s1-mine674 的 17 文件合并冲突已解决）。

## 1. tick451 v4 gate（Round 672 合并后；Round 673/674/675 无 engine 改动，数字未变）

- default：`build/recon/round672/lead_gate_truedefault.json`；trace `lead_actual_truedefault.bin`；state `lead_state_truedefault.json`（sim_tick 451、lap 1/2、position 8/8、countdown 0.953125 s）；gate log `lead_run_truedefault.gatelog`、运行 log `lead_run_truedefault.log`（overlay=`build/recon/agent_round507/p4_rival/v6d_state_overlay.json`）。
- W2880 + hud_opponents：`build/recon/round672/lead_gate_w2880.json`；trace `lead_actual_w2880.bin`（`lead_state_w2880.json` 同 tick451）；运行 log 记录 overlay=`build/recon/round666/tick451_state_overlay.json`（`hud_canvas_width=2880` + `hud_opponents` 8 行）；gate log `lead_run_w2880.gatelog`、运行 log `lead_run_w2880.log`。
- **run8 oracle（Round 672 全量，最新）**：`build/recon/round672/run8final2_gate_v2.json`；trace `run8final2_actual_v2.bin`；state `run8final2_state_v2.json`（sim_tick 451、lap 1/2、position 8/8、countdown 0.953125 s）；overlay `run8_overlay_full.json`（= round671 `run8text_overlay_full.json` + note；`hud_best_lap_ticks=6006`、`hud_canvas_width=2880`、`hud_map_mode=1`、`hud_opponents` 8 行）；v4 oracle 为 run8 vb `build/recon/round666/s4_locator/run8/hud_buffers/primary_seq3720_tick451.bin` + meta `build/recon/round667/run8_oracle_meta.jsonl`。gate log `run8final2_gate_v2.log`、运行 log `run8final2_run_v2.log`。
- **Round 673 6-tick 重验（truedefault，960×540，默认 HUD 3840）**：`build/recon/round673/s4_frames/s4_multi673_results.json`；tick451 gate `build/recon/round673/s4_frames/gate_tick451.json`；全部 scored pipeline 指标与 R672 lead default 逐字段相同（§3）。Round 673 没有 engine 改动；6-tick 重验只覆盖 truedefault 的 6 帧，run8/w2880 两条 gate 没有重跑——它们的顶层数字仍是上面 R672 的工件。Round 674/675 未重跑 gate / 6-tick。
- v4 oracle（R505，未改）：VB `build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin`，meta `build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl`。阈值逐字来自 `tools/memory_recon/stage4_dense_gate.py`（未放宽）；Round 665 的 layer-budget pairing tie-break 保留；**Round 672/673/674/675 未改 gate 阈值/配对/raw 判据**。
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

### 1.1 P207 composite / sky（Round 671 p207sky2 后口径；Round 672/673 未改）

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

### 1.2 P447 FRD chunk6 + shadow strips（Round 672 tile 公式；Round 673 未改）

- **run8 v2**：matched 512/512 tris、1536/1536 v、coverage 1.0、pair_bad 0、`MAPPED_FULL_NUMERIC_PASS`；z/rhw/color/uv(1e-6)/raw **全 1536/1536 PASS**、x/y NDC 1536/1536；uv abs max **2.384e-7**。Round 671 的 run8 gate 还是 **1470/1536**（uv 1500）；Round 672 v1（base `b74df964` 原样 + round672 overlay）为 **1500/1536**（z/rhw/color/x/y 已 1536，36 miss 全是 image 4120 的 v4 draw 456/461 两个 18v strip 的 UV）。
- **根因（Round 672）**：round670 的 `HILLS_SHADOW_TILE_U/V` 是按 strip index 拟合的 R505 常数，恰好对应 R505 的 racer 型号顺序 BMW5/FF50；run8 的 racer 顺序是 FM50/BMW5（`v6d_models=[LDIA,FM50,BMW5,LDIA,FF50,…]`）。run8 v4 UV 反解的有效 tile：draw 461 / racer1 FM50 `2.2016574 / 4.7173623`，draw 456 / racer2 BMW5 `1.9998550 / 4.9477598`；套 R505 常数 u/v 误差最大 0.1146（就是 36 个 miss）。
- **修（commit `1be6dfde`→合并 `bf8e8479`；2 files +77/−15）**：tile 改由**该 racer 自己的 FCE shadow box**（`car.fce` header half_width @+0x4c、half_length @+0x54）+ 基向量 xz 推导：`tile_u = 2*shadow_half_width*|right_xz| + 0.2`、`tile_v = 2*shadow_half_length*|forward_xz| + 0.2`（f32）。`crates/nfs4-engine/src/retail_markings.rs` 删 `HILLS_SHADOW_TILE_U/V`、新增 `shadow_strip_tile_u/v`；`crates/nfs4-engine/src/lib.rs` 的 `install_retail_shadows` 用 `self.rivals[k].shadow_box[0]/[2]` 与 `forward` 调这两个函数；FRD 顶点 snap、y+0.075、index/顺序、20 个 car-shadow quad 的 `retail_shadow_view` 两段式 view **未动**。
- **证据**：四组 (run, racer) 公式结果 vs v4 UV 反解 tile 差 ≤9e-7；精确 FRD chunk4 tex147 f32 顶点代入，run8 draw 456 max |Δu| 7.2e-8 / |Δv| 2.1e-7，draw 461 max |Δu| 8.8e-8 / |Δv| 5.4e-8；公式复现 round670 R505 拟合常数到 ≤4.1e-7。新单测 `shadow_strip_tile_comes_from_the_fce_shadow_box_and_basis`；`cargo test -p nfs4-engine --lib` **262 passed**。Round 673 6-tick 重验中 default 3840 下 P447 也 **6/6 tick raw 1536/1536 PASS**（§3）。
- **run8 v2 逐 image**（`run8final2_residuals_v2.json`）：

| v4 image | 含义 | n | z | rhw | color | uv | raw |
|---|---|---:|---:|---:|---:|---:|---:|
| 4120 | slot11 阴影 64×64 | 66 | 66 | 66 | 66 | **66** | **66** |
| 6258 | slot1 边线 16×16 | 981 | 981 | 981 | 981 | 981 | 981 |
| 6288 | slot7 中心线 16×16 | 489 | 489 | 489 | 489 | 489 | 489 |
| 合计 | | 1536 | 1536 | 1536 | 1536 | **1536** | **1536** |

- **default R505 回归**：`default_gate_d1.json`（`s4_run8final2_default_check.py d1`，trace `default_actual_d1.bin`）与 Round 671 `gate_shadow30.json` 的 top-level 相同——numeric/raw PASS 仍 6/6、pending `[P207,P208]`、raw pending `[]`；P447 **1536/1536 raw PASS**，uv_abs_max 2.384e-7→**3.576e-7**（仍 <1e-6，`uv_affine_exact=1536`）。其余 pipeline 逐字段相同（仅 engine pipeline hash 随 shadow layer 内容变）。
- 背景（Round 671 shadow30，commit `7462114e`→合并 `d84b6010`）：`sub_4E9A50` 中途 `tmp[1]=0` 补上（`shadow_mat_vec`/`shadow_mat_t_vec` 按 x87 结合顺序、f64 中间、一次 f32 store）；`sub_509BE0` 内联 view transform 按 x87 两段舍入（先 f32 store 积、再加 translation），新 `RetailView::retail_shadow_camera_space` 只供 20 个 FCE shadow-box 顶点。这使 default/run8 的 z/rhw 到 1536。Round 670 的 2×18v strip（FRD 原 f32 顶点 + y 0.075 + racer-anchored UV）保持。

### 1.3 P208 最后 1 ULP（Round 675 p208watch 后；仍 pending）

- **run8 v2 gate**：P208 matched **106/106**、318 v、106 tris；z/color/uv 318、rhw **317/318**（abs max 2.328e-10）、raw **317/318**、numeric PASS / raw NOT_EXACT、`MAPPED_FULL_NUMERIC_PASS`；raw pending `[P208]`（run8 numeric pending `[]`）。default gate 的 P208 仍 `UNTRACKED_NOT_COMPARED`（best overlap/union matched 5/106）；w2880 同。Round 673/674/675 无 engine 改动，该状态未变。
- **唯一坏点**（`run8final2_residuals_v2.json` → `P208.bad_raw_vertices`）：v4_idx **164**、eng_idx 163、v4 draw 2（P208 cloud grid）；x=1.0，y=−0.7355437874794006；z 双方 `0x3f7f898f` exact、color exact；**oracle rhw `0x3b140d53` vs engine `0x3b140d52`（1 ULP）**；u `0x40d7c57d` vs `0x40d7c57e`、v `0x40b5999e` vs `0x40b5999f`（各 1 ULP，uv_diff 4.77e-7 < 1e-6，uv 计数 318/318）。另 3 个 spec 不一致（v4_idx 312/313/315，flags=4 死字段，不计 raw）。
- **Round 673 p208cap3**（无 tracked 改动、**无 commit**；报告 `build/recon/round673/s4_p208cap3_REPORT.md`）：第 3 次 launch **成功**，1 次受控 launch（pid 19920，fresh copy `retail673pcap3`，源树 before==after）；menu_ready 4.6647 s → 老 auto_race → LATE ATTACH tick 7，hook `nfs4.exe+0x56c00` 安装后立即 arm `[451,451]`，samples 448..454 连续。
  - tick451：`byTick[451]=660`、`checkedCloud=94`、`checkedOther=566`、`errorCount=0`；`clip_calls_meta.jsonl` **94 行** + `clip_calls_blobs.bin` **1,571,962 B = 94×16,723 B**；drain 94/94、`errors=[]`、emergency 0。
  - 94 条 = 两个完整 47-call cloud batch（seq 0..46 与 47..93）；两 batch blob **47/47 逐字节相同**。入口 3×32 B Rvx + clip bytes 喂 mirror：**94/94 逐位一致**（46 accept / 48 reject；164 个输出顶点的 x,y,z,rhw,u,v）。
  - **无 per-call 输入微差**：47 个 grid 点、282 次顶点出现中 clipper 实际读的 x,y,rhw,color,flag,u,v 全逐位相同；只有不读的 **+8 scratch z** 在 6 个 grid 点有两种值。
  - 本 run tick451 的 cell(6,4) T2 与 cell(6,5) T1 的 R **逐位相同**（y `439b7a3e`、rhw `3b13ed38`、u_pre `3c794cbe`、v_pre `3c51ed2f`、u `40d7b7b1`、v `40b5a5ea`）→ **本 run 没有 hybrid**。
  - arithmetic：retail 最终 UV = `f32(u_pre * f32(1/rhw))` **164/164**；double reciprocal 只 126/164 → 排除；反汇编 `fstp dword` 也把倒数存 f32（"T1 clip struct + double reciprocal → 57d" 不能当修法）。
  - pool：236 个 clip event slot，210/236 与 f32 mirror 逐位同；26 个 1-ULP 差**全是 rejected near-plane 中间 slot**（Unicorn 真 x87 64-bit 中间舍入 → mirror 新 caveat；本 run 所有 accept 都不含 near，不影响 final 输出）。
  - captured 入口 vs `cloud_project` 仍非逐位（x/y/rhw 0/47；u/v 47/47 after scroll）→ `cloud_project` 不能当 oracle。新发现自然 1-ULP 重复簇 (400,−166)：seq11/58 T2(6,2) rhw `3a852c80` vs seq14/61 T1(6,3) `3a852c7f`（仅 rhw 差，非 hybrid）。
  - **判定**：本 run 证据不支持 per-call 输入微差解释 run8 hybrid；无合法修法 → **P208 raw 317/318，pending `[P208]`**。p208cap3 是独立的 fresh-copy run，不是 run8 自身；run8 tri54 的 hybrid 仍 UNKNOWN。
- **历史**：Round 671 `p208cap` 只抓到 tick450 的 cloud clip（47 calls / 23 accept + 24 reject，与 Python mirror 47/47 逐位一致）；本 run 无 hybrid、pool slot3 每次 9 f32 全写。Round 672 `p208cap2` 的 JS 侧拿到 tick451 94 命中（660 calls = 2×330，tick 未跳），但 Python handler 的 `blob_fh`/`blobs_fh` typo 让 94 条记录全部丢失（0 B）；salvage 的 `cloud_project` 对新 grid 仍非逐位（rhw 0/312 exact）。p208cap3 之前脚本已做 dry-run 并成功落盘。
- **Round 675 p208watch**（无 tracked 改动、**无 commit**；报告 `build/recon/round675/s4_p208watch_REPORT.md`）：1 次受控 launch（pid 12708，fresh copy `retail675pwatch`，源树 before==after；menu_ready 4.5551 s，老 `auto_race.py`，attach tick 7，hook `nfs4.exe+0x56c00`，arm [450,450]）。tick448 在 `sub_456C00` hook 回调里对 tri54 R 的 40B 记录（primary p+10280 = 0x8416828）装 **4×8B x86 写断点**，**12 hits 全 single-step、0 error**，hitByTick `{448:3,453:3,454:6}`。**写序实证**：每次完整重写 = 3 hits，PC RVA **0x3D27E / 0x3D283 / 0x3D289**（vulkana `sub_1003CAE0`；`movups +0x50` 16B x,y,z,rhw → `movups +0x60` 16B color,spec,u_pre,v_pre → `movq +0x70` 8B u,v）；12 hits = **4 次完整重写**：tick448×1、453×1、**454×2**，tick454 两遍写出的 40B 逐位相同。**写次数 = 该 tick 的 pass 数（byTick/330）**，不是固定每帧两次。**失败点（诚实）**：首次异常回调里 `Thread.backtrace(ACCURATE)` + code hex 冷启花 **57 ms**，tick 从 448 跳到 453（449–452 缺失）→ **tick450 相位没观测到**，`captured=0`、`primary_saves=[]`、`clip_calls_meta.jsonl` 0 B；未再 launch。P208 未变 317/318，pending `[P208]`。
- **Round 674 p208hyp**（无 tracked 改动、**无 commit**；报告 `build/recon/round674/s4_p208hyp_REPORT.md`）：**torn-read 假设不成立** — run8 的 1,223,160 B primary dump 在 present hook 的 `onEnter` 里同步 `readByteArray`（`capture_globals_retail.py` 的 `onPresent`；目标线程回调内，无并发写者）。**新发现：primary dump 的 tick 标签滞后一帧** — round673 `primary_tick452.bin` 的 cloud R 记录逐位 = 捕获的 tick451 clip out（v `40b5a5ea`…），`primary_tick451.bin` 低一个 scroll step（0.0015）；捕获 tick451 的 164 accept / 46 unique 40B 在 `primary_tick452` **46/46 逐位命中** → **run8 的 “tick451 oracle”（`primary_seq3720_tick451.bin`）是 hook tick450 那一帧的绘制结果**，run8 的 hook-tick450 cloud batch 从未被捕获；以后 arm 窗口应取 **tick450**。**double-write 结构存在**：round673 tick451 的 94 条 = 2×47 逐字节相同，但 `primary_tick452.bin` 的 cloud mesh 只有一份（312 v / 104 tri），第二 pass 没有追加第二份 mesh（同段重写或不画）；按 retail driver（`sub_1003CAE0`，+0 16B / +16 16B / +32 8B 三块）的 store 顺序枚举 T2↔T1 全部 prefix 状态与 3 块任意组合 → **没有一个 == hybrid**（hybrid 是 self-consistent clip 结果：`{y,rhw,v}`=T1 + `u_pre`=T2）。**1-ULP 同点变体是普通现象**：run8 v4 318 v / 86 unique 40B / 78 XY 组中 8 组有变体（16 条），15/16 能在 engine clean trace 找到，唯一 miss = tri54 hybrid；fresh tick451（`primary_tick452`）312 条 / 85 unique / 77 组中 8 组变体（16 条），16/16 可由捕获 accept 输出或输入解释（无 UNEXPLAINED）。**判定：没有 direct 证据支持 torn read → 不改 gate；P208 仍 317/318，pending `[P208]`**。下一步（Round 675 已做写 watch，见下）：同相位（hook tick450）轻量重抓 `sub_456C00`。

### 1.4 run8 自身 state + oracle（Round 672 run8final2 v2）

- **run8 v2 gate**（`run8final2_gate_v2.json`，`round672` overlay，`1be6dfde`→合并 `bf8e8479`）：numeric PASS 8/8、pending `[]`、raw PASS 7（P207,P327,P328,P447,P448,P537,P538）、raw pending `[P208]`；`out_of_scope=[P551]`、`missing=[]`、`ready=false`。P207 composite **3024/3024**（hud_main 2604 uv max 0、sky 396 uv max 0、fade 24）；P447 **1536/1536**（uv max 2.384e-7）；P208 317/318（§1.3）；P327 19434/19434 raw（6478 tris）、P328 5262/5262 raw（1754 tris）、P448 84/84、P537 102/102、P538 6/6。
- v1（base `b74df964` 原样 + round672 overlay）：numeric 8/8、pending `[]`、raw PASS 6、raw pending `[P208,P447]`；P207 已经 3024/3024，P447 1500/1536。v1→v2 只有 P447 的 raw/uv 变化，其余逐字段相同（只 engine pipeline hash 变）。工件：`run8final2_gate_v1.json`、`run8final2_actual_v1.bin`。
- overlay `run8_overlay_full.json` = round671 `run8text_overlay_full.json` + `_round672_note`；= round670 full + `hud_best_lap_ticks: 6006`（RECORDS.DAT +4 = 6006 ticks，64Hz，`sub_4D5100` → `1:33.84`）。日志确认进了 engine：`hud_best_lap_ticks: 6006`、`hud_canvas_width: 2880`、`hud_map_mode: 1`、`hud_opponents: 8 state-built rows`、rivals 型号 `[FM50,BMW5,LDIA,FF50,P911,P911,FM50]`。oracle vb/meta 同 round670/671（未改）。
- **run8text（Round 671，commit `9e1b5245`→合并 `4867399f`）**：run8 v4 draw487 row196 解码 = `1:33.84`；x=193 字形 = 640.FFN code 0x34 `'4'`（FFN 11B 记录 offset 252）；时间 state 走 `sub_4CFBE0` HUD slot mode2，best = min(7C4B28, racer+568)，`dword_7C4B28 = 72B3EC = base+4+532*track → record 首 u32`，RECORDS.DAT +4 = 6006 → 1:33.84（pairfinal 5964 → 1:33.18）；FFN640_GLYPHS 补 4/5/6/7/9；新 `hud_time_row_draw`；overlay `hud_best_lap_ticks: 6006`；2 test；**run8 hud_main raw 2604/2604 PASS**（uv max 0）。这些现在包含在 v2 全量 gate 里。
- **run8 p207sky2（Round 671）**：run8 sky raw 233→396/396（rhw/uv 396，uv max 0）；当时 hud_main 2592/2604、composite 3012/3024，与本轮 run8text + tile 修复后合并成 3024/3024。
- caveat：run8 的 `rival_primary_k`（per-run 标量，从 run8 v4 P328 两色簇反推，非 raw_ad4；paint→206 dark 公式 UNKNOWN）、`hud_map_mode=1`（v4 HUD slot0 byte+0x4C→`sub_4DDF90` a3 反推）、`hud_opponents` 名字（v4 glyph UV 反解）、`rival_extra_parts` 都是 oracle-derived；`hud_best_lap_ticks=6006` 来自 RECORDS.DAT（+ pairfinal 全内存 record 表布局 + v4 UV 文本交叉验证），run8 没有全内存 dump 直接读 `dword_7C4B28`。

## 2. Round 675 变动摘要

| 项 | 结果 | 报告 / 工件（`build/recon/round675/`） |
|---|---|---|
| s1-gap675 | **Stage1**：fields 611→**625**、covered 3216→**3243**、unknown 292→**265**、gaps 27→**24**、instance unknown 2252→**2036**。Racer 472→**486** fields、2508→**2535/2772 (91.45%)**、unknown 264→**237**、gaps 20→**17**。闭合 3 个 gap / 14 fields / 27 B：`0x89..0x8C` 3 个 verified align pad、`0x454..0x460` 7 inferred + 1 verified pad（downshift_flag/input_bit4_flag/input_bit5_flag/gear_shift_delay_timer/input_action6_flag/input_action1_flag/shift_progress）、`0x5B8..0x5C4` 2 inferred AI state + 1 verified reserved word。原 commit `4821c7a4`→合并 `1af0efe7`。 | `s1_gap675_REPORT.md`、`s1_gap675_quant.json`、`s1_gap675_evidence.json` |
| s1-mine674 | 16 fields / 78 B（15 inferred + 1 verified reserved）：`0x0F0/0x0F4` road_node/race_progress、`0x1A4..0x1C8` collision block、`0x5D0..0x5EC` glow/timers、`0x6B4/0x6B8` progress watch（单支：627/3294/214/28，Racer 488/2586/186/21）。**合并冲突已解决**：rebase 到 `0d156615` 后 17 个文件冲突——YAML 自动合并、两份 golden 以 gap675 为基再插 16 key（保留 gap675 14 key）、13 个累计计数测试改为 **641/3321/187/25** 与 Racer **502/2613/159/18**、max gap 48→40，mine674 测试改名 `test_racer_round675_mine_fields.py` 与 `test_racer_round675_fields.py` 共存；最终 commit `c481b2e3`→`8a814b74`，**Stage1 641/3321/187/25**、instance unknown **1412**。 | `s1_mine674_REPORT.md`、`s1_round675_quant.json`、`s1_round675_verify.py`（350 checks PASS） |
| s1-keyfix | W **不是**油门：活动 15 表（`0x81AAC0`，`sub_4DF090`）slot2=throttle 是手柄轴/按钮，W=slot12=0x57001104=gear7；inputlive2 dump `0x81AC38=0x07000000`（flags=7）、throttle=0、speed 0.1546。修法（commit `daeade74`→`0d156615`，`tools/memory_recon/live_key_capture.py` +432 行）：A 推荐启动前 `patch_config_dat_bindings(DST/"SAVEDATA/config.dat")`（raw19@0xB20：raw[1]=A、raw[0]=D、raw[2]=W、raw[3]=S，清 A/S/W 的重复 gear raw[5,11,16]，备份 `.round675.bak`）；B 运行期 `rebind_drive_keys_keyboard(pid)` 写 `0x81AAC0`；发键 `focus_foreground(hwnd)` + `send_scan(0x57, False/True)` 按住。`test_live_key_binding_round675.py` **7 tests OK**；**本轮未 launch 验证**（预期 throttle=255、speed 上升）。 | `s1_keyfix_REPORT.md`、`s1_keyfix_evidence.json` |
| s4-p208watch | 1 次受控 launch（pid 12708，fresh copy，源树 before==after；menu_ready 4.5551 s，老 `auto_race.py`，attach tick 7，hook `nfs4.exe+0x56c00`，arm [450,450]）。tick448 在 `sub_456C00` hook 回调里对 tri54 R 的 40B 记录装 **4×8B x86 写断点**（primary p+10280=0x8416828）；**12 hits 全 single-step、0 error**，hitByTick `{448:3,453:3,454:6}`；**写序实证** PC RVA **0x3D27E/0x3D283/0x3D289**（`sub_1003CAE0`：16B x,y,z,rhw → 16B color,spec,u_pre,v_pre → 8B u,v）；12 hits = **4 次完整重写**（tick448×1、453×1、454×2），tick454 两遍逐位相同；写次数 = byTick/330 的 pass 数。**首次异常回调 `Thread.backtrace` 57 ms → tick 448→453，tick450 未观测、`captured=0`、`primary_saves=[]`**，未再 launch；**P208 仍 317/318，pending `[P208]`**。 | `s4_p208watch_REPORT.md`、`s4_p208watch_evidence.json`、`p208watch_run1/hw_hits.jsonl`（12 行） |
| s4-statusdoc675 | 上一轮：`docs/STAGE4_STATUS.md` 刷到 Round 674 合并后（base `6cc2d138`）、`docs/STAGE4_FINAL.md` 同步 Stage1 611/3216/292/27 与 p208hyp 发现；只改文档。 | `s4_statusdoc675_REPORT.md` |
| s4-statusdoc676（本轮） | `docs/STAGE4_STATUS.md` 刷到 Round 675 合并后（base `1a7b5cf5`）；`docs/STAGE4_FINAL.md` 同步 Stage1 **641/3321/187/25**、p208watch、keyfix 与 mine674 合并冲突解决；只改文档。 | `build/recon/round676/s4_statusdoc676_REPORT.md` |

合并后的 landed commits：`b53751c2`（statusdoc675，R674 文档）、`1af0efe7`（gap675）、`0d156615`（keyfix）、`8a814b74`（mine674，冲突解决后合并）、`1a7b5cf5`（handoff）。Round 675 lead 校验（`HANDOFF_2026-12-21_ROUND675.md`）：`cargo test -p nfs4-engine -p nfs4-assets -p nfs4-gfx -p nfs4-memory --lib` **388 passed**；python memory_recon **156 OK**；`dump_state --check` 两个 golden OK；inventory **verified 5618 / partial 0**；policy/doc links OK。本 statusdoc676 的 `check_doc_links.py` 结果见报告。

## 3. 多帧复核（最新：Round 673 `s4-multi673`，6 tick 重验 PASS；Round 674/675 未重跑）

Round 673（base `2bd16c1a`，worktree `build/tmp/wt_round673_multi`，**无 tracked 改动、无 commit**）在 960×540、默认 HUD width 3840（overlay 不含 `hud_canvas_width`）、同一 R505 capture 的 6 个 tick 上重跑 truedefault v4 oracle gate（输入同 Round666：overlay/meta 字节拷贝、v4 buffer `primary_seq403..408`），**6/6 tick PASS、无回归**：

| tick | seq | P327 numeric/raw | P327 matched tris | P328 numeric/raw | P328 matched tris |
|---:|---:|---|---:|---|---:|
| 451 | 403 | PASS / PASS | 6555/6555（19665/19665 v） | PASS / PASS | 1805/1805（5415/5415 v） |
| 453 | 404 | PASS / PASS | 6555/6555（19665/19665 v） | PASS / PASS | 1805/1805（5415/5415 v） |
| 459 | 405 | PASS / PASS | 6555/6555（19665/19665 v） | PASS / PASS | 1805/1805（5415/5415 v） |
| 460 | 406 | PASS / PASS | 6555/6555（19665/19665 v） | PASS / PASS | 1805/1805（5415/5415 v） |
| 461 | 407 | PASS / PASS | 6555/6555（19665/19665 v） | PASS / PASS | 1805/1805（5415/5415 v） |
| 462 | 408 | PASS / PASS | 6555/6555（19665/19665 v） | PASS / PASS | 1805/1805（5415/5415 v） |

- 6/6 tick：P327/P328 的 z/rhw/color/uv/raw 全 exact、`failed_checks=[]`、`z_abs_max=rhw_abs_max=0`；**P447/P448/P537/P538 也 6/6 numeric+raw PASS**（P447 1536/1536；P448 84 v / 28 tri；P537 102 v / 34 tri；P538 6 v / 2 tri）。default P207 仍 **FAIL / NOT_EXACT**（hud_main 816/868、sky 132/132、fade 8/8、composite 956/1008、raw 2790/2868）；P208 `NOT_COMPARED`；top-level pending `[P207,P208]`、raw pending `[]`、`PARTIAL_NOT_READY` / `ready=false`。
- 与 Round 672 lead default tick451：**全部 scored pipeline 指标、top-level PASS/pending 列表、P207 subsets/composite 逐字段相同**；归一化 engine trace 10 group / 30150 vertices **逐顶点 0 diff**。与 Round 666 的 6-tick baseline 比：P327/P328/P448/P537/P538 的 gate 指标逐字段相同；**P447 raw 343/1536 → 1536/1536 PASS**（Round 670–672 的 FRD chunk6 / shadow / tile 改动，正向）；default P207 518/868 → 816/868 是 Round 666–671 的 HUD/minimap/text/sky 改动（不是本轮）。
- 6 个 tick 的 v4 buffer 来自同一张 R505 capture（这一点与 Round666 相同；P327/P328 的 6 份是稳定性验证，不新增独立几何信息）；只有 tick451 有 RenderDoc meta，其余 5 个 tick 沿用 tick451 的 draw 列表。
- 工件（`build/recon/round673/s4_frames/`）：`s4_multi673_results.json`、`inputs_manifest.json`、`gate_tick*.json`、`actual_tick*.bin`、`run_tick*.log`、`engine_trace_comparison.json`、`build_nfs4.log`、`cargo_test_engine.log`。报告：`build/recon/round673/s4_multi673_REPORT.md`。gate 脚本 sha `5b8dba50…`、binary sha `e46e5d3c…`。

## 4. Present 报告（report-only，不是阶段 4 验收）

Round 673/674/675 无 engine 改动，未重跑 present；以下仍是最新的 Round 672 `s4-present3` 重跑（`build/recon/round672/s4_present3_REPORT.md`，无 tracked 改动、无 commit；两次 4K run 日志均 `retail HUD main textures: atlas=yes font=true marker=true`）。oracle `build/recon/journals/pairfinal.rdc_4k.png` 是旧 `nfs4-thrash` replay 的 present 图，**不是 retail 真值**；不用于调参或 gate。

| 对比 | RGB MAE (8-bit) | PSNR RGB | diff px / % | max |
|---|---:|---:|---:|---:|
| **(A) 默认 state 4K vs pairfinal**（主结果） | **0.221033509**（was 0.004764500） | 34.538934 dB（was 56.901990） | 62,180 / 0.749662% | 255 |
| **(B) truedefault tick451 4K vs tick451 retail PNG** | **1.050917286**（was 1.259704499） | 31.154960 dB（was 29.526925） | 846,048 / 10.200231% | 255 |

- (A) RGBA MAE 0.165775131、alpha-only diff 0；class 诊断 HUD MAE **1.052217** / err share **94.18%**（round664 0.000800 / 3.32%），scene 0.020013 / 5.82%，sky 0.00000379 / 0.0003%；单 draw **6989** 占 **74.81%** err share。
- **归因（实测）**：误差 94.18% 在 HUD，集中在 minimap；minimap 绿色网格线宽 **5 px → 9 px**（2160 高，y=250/300/330 三条横线实测），对应 commit `b59e57ca`「minimap line half-width is retail THRASH H/480 (9px at 2160)」。即内存推导的 line-width 修复让默认 state 与旧 in-house pairfinal replay oracle 分叉（旧 oracle 线宽是错的 5 px 量级），**不是参考图调参**。
- (B) 相对 round664 **变好**：RGB MAE −0.208787、PSNR +1.628035 dB、diff px −43,264；剩余差主要仍是 state 差异（HUD 名单/minimap 线宽/marker/镜像内容等）与少量未闭环几何，不是验证通过。跨 state 参考：(B) vs pairfinal 0.452209563；(A) vs tick451 retail 1.265680419。
- `present_compare.json` 的 legacy `stage4_report_eligible=true` / `gate.status=PASS` 读音 `build/recon/dense_audit_results.json`（sha `83db3cdb…`，mtime 2026-12-20T05:54:13Z，round308 旧 dump 的 audit），**不是当前 HEAD 重新数值通过 dense**。Round 672 (B) trace 的现代 v4 gate（3840 truedefault，信息性）仍 numeric/raw PASS 6 条、pending [P207,P208]、`PARTIAL_NOT_READY`；w2880 结论以 §1 的 lead gate 为准。

## 5. 阶段 1（s1-gap675 + s1-mine674 合并后；含 s1-keyfix）

| 项 | Round 663 | Round 664 | Round 666 | Round 667 | Round 668 | Round 669 | Round 670 | Round 671 | Round 672 | Round 673 | Round 674 | Round 675（当前） |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| fields | 382 | 412 | 480 | 492 | 526 | 543 | 556 | 560 | 572 | 592 | **611** | **641** |
| covered B | 2069 | 2177 | 2472 | 2511 | 2699 | 2815 | 2860 | 2904 | 3036 | 3140 | **3216** | **3321** |
| unknown B | 1439 | 1331 | 1036 | 997 | 809 | 693 | 648 | 604 | 472 | 368 | **292** | **187** |
| gaps | 43 | 48 | 44 | 44 | 43 | 41 | 35 | 34 | 33 | 32 | **27** | **25** |
| instance unknown B | 11416 | 10552 | 8204 | 7892 | 6388 | 5460 | 5100 | 4748 | 3692 | 2860 | **2252** | **1412** |

Racer 子集：**502 fields**、covered **2613/2772 = 94.26%**、unknown **159**、gaps **18**；余下最大 Racer gap 是 40 B（`0x6BC..0x6E4`）。Round 675 闭合两批：**s1-gap675**（14 fields / 27 B，原 commit `4821c7a4`→合并 `1af0efe7`）——`0x89..0x8C` 3 个 `verified` align pad；`0x454..0x460` 12 B 为 7 个 `inferred` + 1 个 `verified` pad：`downshift_flag` 0x454、`input_bit4_flag` 0x455、`input_bit5_flag` 0x456、`gear_shift_align_pad` 0x457、`gear_shift_delay_timer` 0x458、`input_action6_flag` 0x45A、`input_action1_flag` 0x45B、`shift_progress` 0x45C；`0x5B8..0x5C4` 12 B 为 `ai_update_timeslice_state`、`ai_reposition_target_state`（inferred）与 `ai_slot_state_reserved_word`（verified）——与 **s1-mine674**（16 fields / 78 B，原 commit `1c0018d0`，rebase 后 `c481b2e3`→`8a814b74`）——`0x0F0` `last_progress_road_node`、`0x0F4` `race_progress`；`0x1A4` `vehicle_reset_flag`、`0x1A8` `collision_other_racer_ptr`、`0x1AC` `collision_strength`、`0x1B0` `collision_impulse_vec3`、`0x1BC` `collision_point`、`0x1C8` `collision_event_code`；`0x5D0` `glow_b_mode_change_tick`、`0x5D4` `glow_b_mode_reserved`（verified）、`0x5D8` `gear_ratio_hold_timer`、`0x5E4` `ai_special_state_activation_count`、`0x5E8` `tire_slip_deadline_tick`、`0x5EC` `ai_nearby_racer_road_node`；`0x6B4` `progress_watch_tick`、`0x6B8` `progress_watch_node`（15 inferred + 1 verified）。两份 golden 各新增 14+16 key × 8 racer；合并时 mine674 rebase 到 `0d156615`（含 keyfix）并解决 **17 个文件冲突**：YAML 自动合并、两份 golden 以 gap675 为基础再插 mine674 的 16 key（保留 gap675 的 14 key）、13 个累计计数测试改为 **641/3321/187/25** 与 Racer **502/2613/159/18**、max gap 48→40、mine674 测试改名 `test_racer_round675_mine_fields.py` 与 `test_racer_round675_fields.py` 共存、docs 顶部合并计数并追加 Round675b 块。合并后 `unittest discover tools/memory_recon` **156 tests OK (skipped 8)**，`s1_round675_verify.py` **350 checks PASS**；R674 的 `0x67C..0x6B0` 52 B（10 个 `inferred` AI + 3 个 `verified` reserved）、3 个 glow zero slots（`0x668/0x674/0x76C`）与 `0x428..0x434`（3 个 `inferred` local acceleration 字段）保持闭合；R673 的 `0x23C..0x2A4`（20 inferred）、`0x774..0x7F8`（12 inferred）保持闭合。Round 663 的 4 个 capture campaign 尚未按 25-gap ledger 重算，仍见 `build/recon/round664/s1_captureplan_REPORT.md`。

**Round 675 s1-keyfix**（commit `daeade74`→`0d156615`；`tools/memory_recon/live_key_capture.py` +432 行，新增 `test_live_key_binding_round675.py` 7 tests）：**W 不是油门**——活动 15 表（`0x81AAC0`，`sub_4DF090` 解码）slot0/1=转向、**slot2=throttle**、slot3=brake、slot4/5=flags、slot6..14=gear1..9；inputlive2 dump 里 `0x5C3AD0[0x11]=1`、`0x81AC38=0x07000000`（flags=7）、throttle_request/input=0、speed 0.1546 → W 在 slot12=`0x57001104`=gear7；两份已知 `config.dat` raw19@0xB20 的 slot2 都是手柄轴/按钮（`0x017F0001` / `0x00000002`），没有键盘 throttle。修法（离线实现，**未 launch 验证**）：A（推荐）启动前对临时副本 `SAVEDATA/config.dat` 调 `patch_config_dat_bindings`（raw[1]=A、raw[0]=D、raw[2]=W、raw[3]=S；清 A/S/W 的重复 gear 槽 raw[5,11,16]，备份 `.round675.bak`）；B 运行期 attach 后 `rebind_drive_keys_keyboard(pid)` 写 `0x81AAC0`；发键仍是 `focus_foreground(hwnd)` 校验 + `send_scan(0x57, False/True)` 按住。`--selfcheck` PASS、7 tests OK；`E:\NFS4` `config.dat` sha 前后不变（仅临时副本实测）。下一轮 capture 应读回 `0x81AC38` byte1 throttle=255、racer 0x44C/0x450/0x550/0x824 变化作为验收。

## 6. 复现与工件

```bash
# Round 672 合并后的 default gate（pending 未清，exit 1 是预期）
# Round 673/674/675 无 engine 改动，Round 676 复核仍以这三份 R672 gate JSON 为准
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round672/lead_actual_truedefault.bin \
  --v4-vb build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin \
  --meta build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl \
  --out-json build/recon/round676/gate_summary_repro.json

# w2880 + hud_opponents：同命令，--trace 换 build/recon/round672/lead_actual_w2880.bin
# （trace 由 overlay build/recon/round666/tick451_state_overlay.json 产生，见 lead_run_w2880.log）

# run8 oracle v2（Round 672，numeric 8/8、raw pending [P208]）
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round672/run8final2_actual_v2.bin \
  --v4-vb build/recon/round666/s4_locator/run8/hud_buffers/primary_seq3720_tick451.bin \
  --meta build/recon/round667/run8_oracle_meta.jsonl \
  --out-json build/recon/round676/gate_run8final2_repro.json

# Round 673 6-tick 回归（truedefault；详见 build/recon/round673/s4_multi673_REPORT.md §6）
#   inputs: build/recon/round673/s4_frames/prepare_inputs.py
python build/recon/round673/s4_frames/run_tick.py 451 453 459 460 461 462
python build/recon/round673/s4_frames/summarize_round673.py

python scripts/check_doc_links.py
```

- gate 工件（`build/recon/round672/`）：`lead_gate_truedefault.json`、`lead_gate_w2880.json`、`lead_run_truedefault.gatelog` / `.log`、`lead_run_w2880.gatelog` / `.log`、`lead_actual_truedefault.bin`、`lead_actual_w2880.bin`、`lead_state_truedefault.json`、`lead_state_w2880.json`、`lead_test_libs.log`、`lead_build_nfs4.log`；run8：`run8final2_gate_v1.json`、`run8final2_gate_v2.json`、`run8final2_actual_v1.bin`、`run8final2_actual_v2.bin`、`run8final2_state_v1.json`、`run8final2_state_v2.json`、`run8_overlay_full.json`、`run8final2_residuals_v1.json`、`run8final2_residuals_v2.json`、`strip_uv_analysis.json`、`strip_uv_formula_exact.json`；default 回归：`default_actual_d1.bin`、`default_gate_d1.json`；present：`present_compare.json`、`present_compare_truedefault_vs_tick451_retail.json`、`present_compare_truedefault_vs_pairfinal.json`、`present_engine_4k.png`、`present_engine_4k_truedefault.png`、`present_classes/present_class_stats.json`。
- Round 673 工件（`build/recon/round673/`）：6-tick `s4_frames/`（`s4_multi673_results.json`、`inputs_manifest.json`、`gate_tick*.json`、`actual_tick*.bin`、`run_tick*.log`、`engine_trace_comparison.json`）；p208cap3 `s4_p208cap3_evidence.json`、`p208cap3_capture.py`、`p208cap3_hook.js`、`analyze_capture3.py`、`uni_check_near.py`、`p208cap3_dryrun/`、`p208cap3_run1/`（`clip_calls_meta.jsonl` 94 行、`clip_calls_blobs.bin` 1,571,962 B、`capture_meta.json`、`cloud_snapshots.json`、`primary_tick451.bin` / `primary_tick452.bin`、`hud_globals_tick451/452.json`）；s1 `s1_gap673_quant.json`、`s1_gap673_evidence.json`、`s1_gap673_gap_ledger_after_round673.json`；`s4_stage4final_REPORT.md`、`s4_statusdoc673_REPORT.md`。
- Round 674 工件（`build/recon/round674/`）：s1-gap674 `s1_gap674_quant.json` / `s1_gap674_evidence.json` / `s1_gap674_apply.py`；s1-capture `s1_capture/`（12 时点 `snap_*.bin/.json` 合计 298,176 B 原始快照、`capture_meta.json`、`hook_stats.json`、`gap_summary.json`、`gap_detail.json`、`evidence.json`）；s1-localacc `s1_localacc_quant.json` / `s1_localacc_evidence.json` / `s1_localacc_quant_before.json`；s4-p208hyp `s4_p208hyp_evidence.json` / `analyze_p208hyp.py`；`s4_doc674_REPORT.md`。
- Round 675 工件（`build/recon/round675/`）：s4-p208watch `s4_p208watch_REPORT.md` / `s4_p208watch_evidence.json` / `p208watch_run1/`（`hw_hits.jsonl` 12 行、`watch_status.json`、`capture_meta.json`、`clip_calls_meta.jsonl` 0 B、`cloud_snapshots.json` 仅 453）/ `p208watch_capture.py` / `p208watch_hook.js` / `analyze_watch.py`；s1-keyfix `s1_keyfix_REPORT.md` / `s1_keyfix_evidence.json` / `s1_keyfix_evidence.py`；s1-gap675 `s1_gap675_REPORT.md` / `s1_gap675_quant.json` / `s1_gap675_quant_before.json` / `s1_gap675_evidence.json`；s1-mine674 `s1_mine674_REPORT.md` / `s1_round675_quant.json` / `s1_round675_evidence.json` / `s1_round675_verify.py`；`s4_statusdoc675_REPORT.md`。
- 各专题：Round 673 的 `s4_multi673_REPORT.md`、`s4_p208cap3_REPORT.md`、`s4_stage4final_REPORT.md`、`s1_gap673_REPORT.md`、`s4_statusdoc673_REPORT.md`；Round 674 的 `s1_gap674_REPORT.md`、`s1_capture674_REPORT.md`、`s1_localacc_REPORT.md`、`s4_p208hyp_REPORT.md`、`s4_doc674_REPORT.md`；Round 675 的 `s4_p208watch_REPORT.md`、`s1_keyfix_REPORT.md`、`s1_gap675_REPORT.md`、`s1_mine674_REPORT.md`。本文件的报告：`build/recon/round676/s4_statusdoc676_REPORT.md`。
- Round 671 的 `lead_gate_truedefault.json` / `lead_gate_w2880.json` / `gate_shadow30.json` / `gate_sky2_w2880.json` / `run8_gate_r671.json`、`run8text_gate_v2.json` 等仍在 `build/recon/round671/`（历史对比用）；Round 670 的工件在 `build/recon/round670/`。
- `build/` 被 gitignore，不提交。

## 7. 未闭环

- `ready=false`：run8 v2 numeric 8/8、pending `[]`，但 raw pending 只剩 **P208**（1 ULP）；default numeric 6/8、pending `[P207,P208]`、raw pending `[]`；w2880 numeric 7/8、pending `[P208]`、raw pending `[]`；三者都是 `stage4_v4_gate PARTIAL_NOT_READY`。
- **P208（唯一 raw pending）**：run8 numeric PASS 106/106，raw **317/318**（v4_idx 164，rhw `0x3b140d52` vs `0x3b140d53`，1 ULP）；THRASH driver 不改写、pool 不去重，tri54 是 y/rhw=T1、u_pre=T2 的 clip 层真混合；Round 671 p208cap 只拿到 tick450（同帧相位）cloud batch 47/47，本 run 无 hybrid、pool 每次全写；Round 672 p208cap2 的 JS 侧成功拿到 tick451 94 个命中但 Python 收包 typo 把 94 条丢光；**Round 673 p208cap3** 用已修 capture + dry-run 第 3 次 launch 成功，tick451 94 条 cloud clip（2×47 batch）全落盘、94/94 mirror 逐位一致、无 per-call 输入微差、本 run 的 T2/T1 R 逐位相同（无 hybrid），f32 reciprocal 164/164（double reciprocal 126/164 被排除）→ **仍不能解释 run8 的 hybrid，无合法修法**；P208 仍 **317/318，pending [P208]**。新 caveat：per-step f32 mirror 对 near-plane 中间 pool slot 有 x87 64-bit 1-ULP 差（本 run 全在 rejected call，不影响 final）。**Round 674 p208hyp**：torn read 不成立（run8 dump 是 present hook 内同步读）；primary dump 的 tick 标签滞后一帧（`primary_tick452` 逐位 = 捕获 tick451 → **run8 的 tick451 oracle = hook tick450 帧**）；枚举 driver 3-chunk store 的全部 prefix 状态无一 == hybrid；1-ULP 同点变体是普通现象（fresh 16/16 clean；run8 15/16 clean，唯一 miss = hybrid）；double-write 结构存在但两 batch 逐位相同 → 不能下 oracle artifact 结论、**不改 gate**，P208 仍 317/318 pending `[P208]`。**Round 675 p208watch**：tick448 在 `sub_456C00` hook 里对 tri54 R 的 40B 记录装 4×8B x86 写断点，**12 hits = 4 次完整重写**（hitByTick `{448:3,453:3,454:6}`），**写序实证** PC RVA **0x3D27E / 0x3D283 / 0x3D289**（`sub_1003CAE0`：+0x50 16B x,y,z,rhw → +0x60 16B color,spec,u_pre,v_pre → +0x70 8B u,v）；tick454 两遍逐位相同，写次数 = byTick/330 的 pass 数；但首次异常回调 `Thread.backtrace` 57 ms 使 tick 448→453（449–452 缺失），**tick450 相位未观测、captured=0**，未再 launch → P208 仍 317/318 pending `[P208]`，hybrid 仍未解释；下一步：回调内不做 backtrace、提前预热/在 tick<448 只计数，重抓 hook tick450。default/w2880 gate 的 P208 仍 `UNTRACKED_NOT_COMPARED`（best overlap 5/106）。
- **P207**：w2880 与 run8 v2 都 **numeric PASS + raw-bit PASS**（composite **1008/1008 granted**、raw **3024/3024**、sky 396/396）；default 仍 **816/868 hud_main FAIL** → composite **956/1008**、raw **2790/2868**、未 grant（pending P207）。w2880/run8 的 width / hud_opponents 仍是 overlay/env 派生；P551 out-of-scope；`dword_7C84A4!=0` pano 支路无 oracle。
- **P447**：R505 default/w2880 与 run8 v2 都 **numeric PASS + raw PASS 1536/1536**（z/rhw/color/uv 全 1536）；Round 673 6-tick 重验 default 3840 也 6/6 tick 1536/1536。run8 的 36 个 UV miss 已由 FCE shadow box + 基向量 xz 的 tile 公式闭合（commit `1be6dfde`→合并 `bf8e8479`）；default uv max 3.58e-7（仍 <1e-6）。
- **P328**：run8 numeric PASS + raw PASS，K 是 run8 v4 颜色反推的 per-run state（paint→206 公式仍 UNKNOWN）；default gate 的 P328 raw PASS 保持（R505 K）。
- **run8 state** 仍部分 oracle-derived（`rival_primary_k`、`hud_opponents`、`hud_map_mode`、`rival_extra_parts`、`hud_best_lap_ticks=6006`）；run8 没有全内存 dump 直接读 `dword_7C4B28`。
- **阶段 1：25 gaps**（Racer 18），fields 641、covered 3321、unknown 187、instance unknown 1412；Racer 502 / 2613 of 2772 (94.26%) / 159 unknown / 18 gaps；最大 Racer gap 40 B（`0x6BC..0x6E4`）；R675 闭合 gap675 14 fields / 27 B（`0x89..0x8C` 3 verified pad、`0x454..0x460` 7 inferred + 1 verified pad、`0x5B8..0x5C4` 2 inferred AI state + 1 verified reserved）与 mine674 16 fields / 78 B（`0x0F0/0x0F4` road progress、`0x1A4..0x1C8` collision block、`0x5D0..0x5EC` glow/timers、`0x6B4/0x6B8` watch；15 inferred + 1 verified），并行 mine674 的 17 文件冲突已解决；R674 的 `0x67C..0x6B0`、3 个 glow slots、`0x428..0x434` 与 R673/R672 的 `0x23C..0x2A4`、`0x774..0x7F8` 保持闭合；W keyfix 为下一轮 driving capture 准备，W=throttle 未在 launch 实测。
- 阶段 4 exit / 阶段 5 未开始。
