# Round 309 交接：coverage 1.0、标线、FRD texture remap、VRoad 尾部字段

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段 1/2/4 仍 **partial**，
阶段 3 强制，阶段 5 **未开始**。本轮全程未用参考图/MAE/SSIM/截图调参；所有修复
均由 journal 顶点/UV/状态、VRoad 字节、dump 常量与反编译证据验证。

## 1. 阶段 1：VRoad 尾部 28B 字段语义（+4 产物）

`tools/memory_recon/dump_vroad_tail.py` 用反编译读者 + dump/其它打包文件数值
解码 Round 308 的 `+56..+83`：

| 字段 | 结论 | confidence |
|---|---|---|
| `+56 f32 left_lane_width` | `sub_41CCE0` lane index=`(int)((lat+0.5w)*(4/(int)(4w)))+6`；HILLS 值 {4.0:783,7.0:265,...} | verified |
| `+60 f32 right_lane_width` | 右支 `...)+7`；HILLS {4.0:774,6.0:227,...} | verified |
| `+64/+66 i16 mirror_node_a/b` | `sub_43B500` camera+0xC4==2/8 读；全 29 TR*.FRD 非负值全部 `v[v[i]]==i`；HILLS 全−1 | inferred |
| `+68/+72 u32 left/right_lane_count` | 边界 `[6-L,7+R]`、target clamp `[7-L,6+R]` | verified |
| `+76 u32 lane_mask` | `sub_41CC80/41CC00` 造 `1<<(14-lane)`；SPDFA target lane 1087/1087 在 mask 中 | verified |
| `+80/+81 u8 left/right_roof_zone` | `sub_4399D0` 用 right 点积分左右并只判 `==2`；`sub_43B390` 用 HEIGHTS.SIM cap | inferred (“roof zone” 是推断名) |
| `+82/+83 u8 surface_id_a/b` | `sub_42E5A0` lane<=7→+82，>7→+83；查 per-track `off_5AECB8` 表 | inferred |

- `SPDFA.BIN` 5979 B 与运行态缓冲 `dword_5CD090=0x92D4788` 逐字节相等
  （SHA `c6a4fe84…`）；`HEIGHTS.SIM` f32[1087] 仍与 `dword_65A9CC→0x05BADA50` 相等。
- 工具/产物：`tools/memory_recon/dump_vroad_tail.py`；`vroad_tail/{tail.json,
  invariants.json,sha256.json,SHA256SUMS}`，**27/27 PASS**；`vroad` 20/20 仍 PASS。
- 已集成到 `scripts/extract_memory_dump.sh`（断言 passed=27/failed=0）：
  重跑 **269 artifacts / 7,349,103 B**（Round308 265 / 7,304,482）。细节见
  [DUMP_COVERAGE.md](DUMP_COVERAGE.md) 与 `docs/memory_symbols.yaml layouts.VRoad`。

## 2. 阶段 2：新批次 +109 verified / +30 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch167.rs` | 24 | 20 | 44 |
| `retail_align_batch168.rs` | 48 | 6 | 37 |
| `retail_align_batch169.rs` | 37 | 4 | 22 |

- `docs/FUNCTION_ALIGNMENT.md` 已合并 139 行新记录，`function_inventory.json` 重算为
  **1728 verified / 3890 untouched / 751 out_of_scope**（总 6369），
  `missing_ledger_names=[]`；台账纯 partial **76** 条，不计入 verified。
- `cargo test --workspace`：**935 passed / 0 failed**；新批次 103 个数值测试；
  engine/assets `clippy --no-deps` 无 hard error；新模块 files rustfmt 通过。
- partial 多数是外部回调/分配器/临界区/未移植尾部调用，不冒充 verified。

## 3. 阶段 4：coverage 达到 1.0（真实引擎 4K RVX，内存数值）

### 3.1 1.09 px 的根因：camera position 用了较晚的 full-dump 快照

- `pairfinal_state.json`（sim_tick559）camera position
  `(-79.747550964,8.628524780,64.196907043)`；`gstate_frame1435_state.json`
  （sim_tick452）position `(-79.840415955,8.642099380,64.264129639)`。两者 basis
  逐位相同；差 `|δ|=0.11544286 m`，相机系 forward=0.11543272 m（纯 dolly）。
- 用 state basis 重投 draw1147 的 block133 chunk7 poly78：边距 −1.087287 px
  （bary w1=−0.0058366）；用 gstate position：+3.423488 px，与 journal 自身
  +3.423507 px 差 2e-5 px；仅拟合 camera 平移残差 RMS 4.02e-5 px。
  yaw/pitch/look_at 6元组重建只占 −0.0123 px，FOV −0.000033 px，不是 1px 主因。
- 已把 `configs/state_bridge_grid.yaml:35 debug.countdown_camera` position 改为
  gstate 值（basis/yaw/pitch/fov 不动）。实测 **252 both / 0 engine_only /
  0 journal_only / 36 neither，agreement 1.000000**（Round308 251/0/1/36）。
  注意：journal frame1455 与 gstate_frame1435 的时序因果仍 **UNKNOWN**；只保留
  数值精确对应事实，不编造“谁在前/同帧”的因果。证据：
  `build/recon/agent_round309/one_px_report.md`、`pose_quant.*`、`rvx_gstatecam_*`。

### 3.2 FRD texture-field 统一 remap

- `TR0` FSH 中 `misc[0]==64` / `"d>"` 的 4 条（77 MU11、127 SS50、128 SS80、
  131 SSMX）不进入 FRD texture index space；普通 block polygon：
  `content = raw + count(skip in {77,127,128,131} <= raw)`。
- 解释 MU11→OVR1、OVR3→OVR4、RCS5→RN01、SHDB→SHDD、SHDN→SN05、SN05→SN5A、
  STBK→STRF、STR2→TRB1、STRF→TRB3、TRF object 140/141→144/145、raw151→ZR05 等。
  **1055/1057** 个干净普通 journal polygon 通过；仅2个 raw59 FLG1 animflags=43
  →FLG3 的动画选择路径 UNKNOWN。细节 `build/recon/agent_round309/variants_report.md`。
- 已落地 `nfs4-assets/src/frd.rs::frd_texture_to_content_index`；`track.rs::emit_polygon`
  用 content index；`nfs4-engine/retail_variant.rs` re-export + 4 tests。
- 纠正 raw147→content151 ZR01 的旧 WEL4 命名：journal 对 raw147 的 2584 个静态
  coarse road polygon **0 static draw**（ZR01 只由 procedural 160 half-quads 提交），
  所以在 `emit_polygon` 跳过 raw147，保留 `retail_road` 的 procedural ZR01。
  静态 TRB/TRF 不再走 generic foliage billboard（只保留 object_chunk2 TRF 路径）；
  `flush_batches` 不再按名字丢弃 TRB/TRF。

### 3.3 procedural 标线 slot1 / slot7 / slot11

- 新 `crates/nfs4-engine/src/retail_markings.rs`（4 tests）+ lib.rs 接线：
  - slot1 左右边线 164 draws=82 quads×2；lat ±4.61438..±(4.61438+0.5*|VRoad.right|)，
    条带宽≈0.493m=0.5×未归一化 right 长度。
  - slot7 中心带 82 draws；lat 0..+0.5*|right|。
  - 二者 far row t≈0.5724、near row t≈0.4660（最小二乘 base .51925/delta .0532，
    clean 顶点 RMS 3.47cm）；UV 每 quad 局部 0..1；窗口 82 quads=
    `1065..=1086,0..=59`（比 ZR01 多 quad59）；无 key24 bias，key10=2 alpha。
  - slot11（64×64）是 6 个暗色 full-half-road shadow strips（右1067..1069=对手1
    node1068；左1070..1072=对手2 node1071；lift .0707、tiled UV、色0x6fffffff）；
    另5个车底2m影未恢复（不影响4个 grid top 点）。
  - slot1/7/11 不对应任何 FSH/QFS；从 journal 像素 RLE 精确重建3张RGBA（FNV与
    manifest 逐项相等），以 `slot1/slot7/slot11` batch key 上传；state 一致。

### 3.4 最终真实引擎实测

| interior 288 点 | Round 308 | Round 309 |
|---|---:|---:|
| both / engine_only / journal_only / neither | 251 / 0 / 1 / 36 | **252 / 0 / 0 / 36** |
| coverage agreement | 0.996528 | **1.000000** |
| both z mean / max | 0.001030 / 0.009883 | **0.000942 / 0.007888** |
| both rhw mean / max | 0.001288 / 0.012354 | **0.001177 / 0.009861** |
| top texture pair 正确 | — | **246 / 252** |

仍剩 **6/252 top pair 错配**（非缺覆盖）：

1. `TRB1→journal181` 2点、`TRB3→journal180` 1点：journal slots181/180 内容
   TRB3/TRB2，engine z-order/LOD 选错（3个 TRB/TRF 顺序残差）。
2. `ZR01→journal158` 1点（3760,1311.43）：procedural ZR01 比 journal SHDD 顶层近。
3. `ZR01→journal7`1点、`slot1→journal192`1点：marking 行重采样近似（近相机
   cm级行差放大到裁剪边界）；max z=.007888 来自底行 slot1 lift 近似。

state 差距：journal 251 top 点 key1 全部=`0x1000|(slot+1)`，其余 top state 恒定
（key3=0xffa0a0c8,15=0xff9696c8,2=0,4=1,6=1,7=1,10=2,13=0,14=255,21=1,104=0,
706=1）；key106 在233个FSH-content点=1、18个标线点=0。Engine scene loop 尚未
per-batch set key1/106（key3/15不是差异）。这是进入实际 Vulkan 同帧最终对照前
必须补的 state 数值差。

**阶段4仍未过门**：6/252 top pair 错配（246/252 正确）、state 未完全接、
精确 row resampling 公式（RMS3.5cm）仍 UNKNOWN、同帧 Vulkan present 图对比未做。
阶段5参考图继续关闭。

## 4. 门禁与验证

- `scripts/check_stage4_rvx.sh` + `stage4_numeric_gate.py` 阈值更新为
  both≥252、engine_only=0、journal_only≤0、agreement≥1.0、
  z mean≤.0011/max≤.010、rhw mean≤.00140/max≤.0125、matched==both、
  z=0.8*rhw 一致≤5e-6；当前 **22/22 PASS**，无图片输入/通过条件。
- `python scripts/check_alignment_policy.py`（1728 verified）通过；
  `python scripts/check_doc_links.py`；`git diff --check`。
- `cargo test --workspace` 935 passed / 0 failed；
  `cargo clippy -p nfs4-engine -p nfs4-assets --lib --tests --no-deps` 无 hard error。
- `bash scripts/extract_memory_dump.sh` → 269 artifacts / 7,349,103 B；
  `bash scripts/check_memory_replay.sh` 仍 5/5 0-diff（最终提交前再跑）。

## 5. 下一轮入口（按优先级）

1. **P4-pair**：恢复 TRB1/TRB3 静态多边形在 HILLS 起跑画面的 z-order/LOD
   （journal draws 1678/1682 等），使 journal181/180 配对正确；不要 z bias 调参。
2. **P4-rowresample**：对 slot1/7/11 marking 行采样与真实 ZR01 行做精确公式对齐
   （当前 far t≈.5724/near≈.4660 的近似导致 `ZR01→7`/`slot1→192` 两个边界错配）；
   可继续找反编译 row 生成公式或用多帧 journal 验证，不调图。
3. **P4-state**：把 journal top state key1=`0x1000|(slot+1)` 与 key106（content=1，
   marking=0）接到 scene batch/渲染路径；核对 key10=2 blend、state43/28/29/63 等
   与现有 engine GPU 状态发射；之后才做同帧 Vulkan present 图对比。
4. **阶段2**：继续从未完成 3890 条按渲染/相机/倒计时/HUD；清理 76 条 partial 的
   未接入分支。
5. **阶段1**：非零模拟轴输入仍需新采集；活跃 AI/raw heap 语义 UNKNOWN。
6. **阶段5**：只有阶段1–4全过门后才开始参考图核对，仍关闭。
