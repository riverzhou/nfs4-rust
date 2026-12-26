# Round 308 交接：VRoad byte-exact、ZR01 procedural road、TRF billboard、阶段4 numeric gate

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段 1/2/4 仍 **partial**，
阶段 3 强制，阶段 5 **未开始**。本轮全程未用参考图/MAE/SSIM/截图调参；所有代码
修改由内存 journal 顶点/UV、VRoad 字节、dump 常量和反编译证据驱动。

## 1. 阶段 1：运行时 HILLS VRoad byte-exact（+5 产物）

- 新工具 `tools/memory_recon/dump_vroad.py` 定位 pairfinal 内完整加载的 HILLS
  TR.FRD 镜像：`dword_64F1A4=0x05C3702C` → VRoad[0]，base `0x05C37008`，
  `dword_65A9D0=1087`，`dword_655B9C=135=nBlocks-1`，
  `dword_64F1AC=0x05DB13F5` 且 `cursor-base=1,549,293` == TR.FRD 文件大小。
- VRoad 1087×84 B = 91,308 B，与 `E:/NFS4/DATA/TRACKS/HILLS/TR.FRD` 切片逐字节
  相等（SHA-256 `ce916c26ab03a284549e817ed9d960c2d850bf0d3ce0c7e2525ebf00a1204212`），
  20/20 invariants；36 B 头也逐字节相等。字段 `+56 f32[2]` / `+64 u32[5]` 共 28 B/条
  仍是 UNKNOWN（只证读取偏移，不编造语义）。另一 per-node f32[1087] 数组与
  HEIGHTS.SIM 逐字节相等（SHA `0fbc2937…`）。
- 已把 `dump_vroad.py` 纳入 [extract_memory_dump.sh](../scripts/extract_memory_dump.sh)
  并断言 1087 records / 20 invariants / BIN SHA。重跑：**265 artifacts /
  7,304,482 B**（Round307 260 / 6,502,180）。细节见 [DUMP_COVERAGE.md](DUMP_COVERAGE.md)。

## 2. 阶段 2：新批次 +113 verified / +28 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch164.rs` | 44 | 0 | 44 |
| `retail_align_batch165.rs` | 30 | 15 | 36 |
| `retail_align_batch166.rs` | 39 | 13 | 49 |

- `docs/FUNCTION_ALIGNMENT.md` 已合并 141 行新记录，`function_inventory.json`
  重算为 **1619 verified / 3999 untouched / 751 out_of_scope**（总 6369），
  `missing_ledger_names=[]`；台账纯 partial 46 条，不计入 verified。
- `cargo test --workspace`：**824 passed / 0 failed**；engine clippy
  (`--no-deps`, lib+tests) 无 hard error；新模块 129 个数值测试全部通过。
- 本轮没有把“仅能编译/仅合成示例”塞成 verified：没有真实数值证据的函数列 partial
  并写清未移植的外部副作用/回调。

## 3. 阶段 4：ZR01 procedural road（像素级？不，是数据级突破）

### ZR01

- journal slot192（FSH151 ZR01）scene 160 draws = **80 VRoad 段 × 左右 2 个半幅
  quad**（156 clean 4v6i + 4 个近平面裁剪残片 1176..1179 = quad1065/1066）。
  每半幅独立 UV `u:0..1`（中线→路边）`v:0..1`（前行→后行），不再用旧
  `u0..2 / v=s/2.5`。
- 半宽 **4.61438 m**（312 clean 顶点 mean4.614389, stdev5.36e-5；旧4.5偏小0.114m）；
  横向量 = 水平垂直于 VRoad chord，不是 `VRoad.right`（残差 .057→.00005 m）。
  行点近似 `ref_i.lerp(ref_{i+1}, .522)`，精确 retail 重采样公式未定位；78 个行中心
  反算 t median .5200/std .0072，竖直残差 mean −.0206 m。
- 可见窗口 = 从 camera `road_node=1065` 向前 80 quads（`1065..=1085,0..=58`）：
  quad58 ref 距相机356.74m，quad59 为360.22m → 规则 `ref 距相机 >=360m 停`。
- journal **没有任何 draw 使用 slot188（内容匹配 FSH147 WEL4）**；retail 此帧未提交
  WEL4，procedural ZR01 取代 FRD WEL4 路面。旧 `add_road_markings` 的硬编码
  `white` 占位也无内存依据，已移除。
- 实现：`crates/nfs4-engine/src/retail_road.rs`（`ZR01_HALF_WIDTH=4.61438`,
  `visible_window`, `build_window`, 4 tests）；`lib.rs::add_road_surface` 改用它，
  load-time 移除 WEL4 batch 与 `white` 占位 batch。

### TRF1/TRF2 billboard（backdrop 诊断纠正）

- 3 个原 `journal_only` 点 `(720,540)/(880,540)/(1040,694.29)` 不是 runtime overlay：
  draw1668 tex185 TRF1 = `block135.objects[2][1]`，draw1699 tex186 TRF2 =
  `block134.objects[2][0]`；均为 FRD XObjChunk2 type2、4v/1p、raw tex140/141，
  journal 实际 FSH 内容是 144/145（raw+4）。全 HILLS 137 个该族对象，17 个可见
  TRF draws 全匹配。
- 17/17 公式验证：`phi=atan2(pt.z-cam.z,pt.x-cam.x)+pi/2`，本地顶点
  `R_y(phi)*local`（保留 baked yaw 9.91°/10.66°）。重建四角 vs journal bbox ≤1.3px。
- 实现：`frd.rs::Object.object_chunk` 保留 XObjChunk 索引（global=u8::MAX）；
  `track.rs::emit_trf_object_billboard` 识别该族 → texture144/145、`alpha_test=true`、
  `object_billboard=true`；`scene.rs::Billboard.yaw` 使用
  `axis=right*cos(yaw)+dir*sin(yaw)`（yaw=0 保持 old foliage）；`lib.rs` 的
  TRF/TRB backdrop 近距过滤不再丢弃 `object_billboard`。新增2单测。

## 4. 阶段 4 最终实测（真实引擎 4K，memory camera + NFS4_RETAIL_DEPTH=1）

| 指标（interior 288 点） | Round307 | Round308 |
|---|---:|---:|
| both / engine_only / journal_only / neither | 248 / 0 / 4 / 36 | **251 / 0 / 1 / 36** |
| coverage_agreement | 0.986111 | **0.996528** |
| both z mean / max | 0.002465 / 0.025692 | **0.001030 / 0.009883** |
| both rhw mean / max | 0.003081 / 0.032115 | **0.001288 / 0.012354** |
| top pair ZR01→192 | (WEL4→192 84) | **85** |
| TRF1→185 / TRF2→186 | 0 / 0 | **1 / 4**（mean 8e-6 /3.9e-5） |

- 剩余唯一 `journal_only`：`(400,385.71)` draw1147 tex122 OVR1 = 静态
  `block133 chunk7 polygon78`（v169,170,167,165, raw tex77 MU11，journal 邻接变体
  OVR1；颜色 `0xff48488a` 与 FRD shading 完全一致）。用 state camera 重投后仅
  bary `w1=-0.005837`（约 **1.09 px** 在三角形外；journal 自身 w1=+0.062）→
  camera-pose 残差下的 1px 边界，不是缺几何。未加 overlay/调容差。
- 18 个 both 点 journal 顶层是尚未实现的 procedural 标线：slot7 中心线
  lat 0→0.5m（6 点）、slot1 边线 lat ≈−4.62..−4.12 / 4.61..5.11（8 点）、slot11
  11个 quad（4 点）；engine 顶面仍 ZR01。还有若干非顶层纹理变体配对
  （MU11→OVR1、SHDB→SHDD、OVR3→OVR4、WEL4→1/7/11 等）需后续恢复。
- **阶段 4 仍未过门**：数据级对账 coverage 全网格已只有 1 个 1px 边界点，纹理
  variant/标线层与 state 仍未完全等价；同帧 Vulkan present 最终对照未做。
  阶段 5 参考图继续关闭。

## 5. 数值门禁/工具

- 修复 `tools/memory_recon/rvx_rhw_compare.py`（screen-linear z + screen-bary
  RHW；2e-6 top-z；matched/unmatched 诊断）。当前 251/251 matched，无 skipped。
- 新增 `scripts/check_stage4_rvx.sh` + `tools/memory_recon/stage4_numeric_gate.py`：
  真实跑 4K engine dump（无需 screenshot），断言 Round308 阈值：
  engine_only=0、both≥251、agreement≥0.996528、journal_only≤1、
  z mean≤.0012/max≤.011、rhw mean≤.00145/max≤.0135、matched==both、
  z=0.8*rhw 一致≤5e-6。**22/22 PASS**；缺 artifacts 时 SKIP exit0；只读 JSON 数值，
  无图像输入/通过条件。
- 复现：`bash scripts/check_stage4_rvx.sh` → 日志/报告在
  `build/recon/agent_round308/`（gitignored）。当前测试总 824 passed。

## 6. 下一轮入口（按优先级）

1. **P4-markings（18 both points）**：从 journal numeric 反算 slot7/1/11 的
   procedural quad 行网格/横向条带/UV/颜色/state，复用 `retail_road` 的 row 网格，
   实现标线层并补单测；不要用 z bias 调参。
2. **P4-1px**：核对 1.09px 点来自 camera basis 的哪一项数值残差（state camera
   float32 vs 引擎 yaw/pitch/fov 转回量化；或 clip bary 浮点）；不补 overlay。
3. **P4-texture-variants/states**：用 journal slot 内容对应把 MU11→OVR1、SHDB→SHDD、
   OVR3→OVR4 等变体选择规则化；逐 draw 对 state key1/3/15 等，再推进同帧 Vulkan
   present 最终图对比。
4. **阶段 2**：继续从未完成 3999 条按调用图优先渲染/相机/倒计时/HUD；当前 46 条
   partial 中有 28 条是 Round308 新批次的未接入副作用分支。
5. **阶段 1**：非零模拟轴输入仍缺新采集；活跃 AI / raw heap 语义仍有 UNKNOWN。
   不要用旧 pairfinal 伪造动态样本。

## 7. 本轮验证命令

```bash
python scripts/check_alignment_policy.py   # OK: 1619 verified
python scripts/check_doc_links.py
cargo test --workspace                     # 824 passed / 0 failed
bash scripts/extract_memory_dump.sh build/rdc/pairfinal.full.bin \
  build/recon/extracted/pairfinal_phase1   # 265 artifacts / 7,304,482 B
bash scripts/check_stage4_rvx.sh           # PASS 22/22
bash scripts/check_memory_replay.sh        # 5/5 memory oracle 0 diff
```

全 workspace `cargo fmt --all -- --check` / `clippy -D warnings` 仍有既有
`nfs4-gfx` 等文件的预存差异（见 `build/recon/fmt_*_round308.log` /
`clippy_*_round308.log`）；本轮新文件单独 rustfmt 通过，engine/assets
`clippy --no-deps` 无 hard error。未做无关重排式全仓格式化。
