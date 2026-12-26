# 标准金标准状态文件系统 `gold_state/tickNNN/`（R732）

> 目标：把同一帧的 **内存 dump + RDC 顶点环/纹理** 变成跨语言可读的标准文件系统：
> **全部数值用 JSON，贴图用 FSH，几何用 JSON**。专用 Rust 工具用标准引擎渲染这张
> 状态，最终验收仍是与 `r725_tick451_4k.png` / `r725_tick640_4k.png` **逐像素 100% 一致**。
> 本页是第一阶段（schema + 转换器骨架 + tick451 首版）的契约；字段只从内存地址 / dump
> 文件 / RDC 推导，不靠看图调参。

> **当前验收结果（2026-12-26）**：标准状态经 `nfs4-state-render` 得到 tick451 = 0 diff（exact）；
> tick640 = 1 px `(1517,144)` 1 LSB blue = **known issue（用户确认）**。不是双帧 100% 全达。

- Schema： [`docs/schema/`](schema/)（`gold-state.schema.json` + 每文件 `*.schema.json` 包装）
- 工具（R736 定名）： **`nfs4-state-dump capture`**（原版进程 → raw dump 块）与
  **`nfs4-state-dump convert`**（raw dump → 标准 state，源码 `crates/nfs4-tools/src/state_import.rs`，
  bin `crates/nfs4-tools/src/bin/nfs4_state_dump.rs`）。旧的 `nfs4-tools state-import` 是隐藏的
  兼容 alias（同参数、运行时提示改用 `nfs4-state-dump convert`）。渲染工具是
  [`nfs4-state-render`](STATE_RENDER_TOOL.md)。
- 输入包： `tools/research/r732_state_bundle.py` 生成 tick 的 aux bundle（RDC 几何 + roster）
- 第一版产出：`gold_state/tick451/` 与 `gold_state/tick640/`（tick640 在 s4-geom732 的
  tick640 bundle 到达后用同一 `convert` 追加；见 §5.1）
- 报告：`build/recon/round732/s4_stdplan732_REPORT.md`（build/ 被 ignore，已入库）

**入库策略（2026-12-26 用户授权后更新）**：`gold_state/tick451`、`gold_state/tick640` 的
JSON **和** FSH 贴图全部 tracked（`.gitattributes` `gold_state/** -text` 防止 CRLF 改 sha、
不要 pretty-print JSON）。此外 `gold_state/shared/pairfinal_journal_textures/` 保存 220 张
journal HUD 阴影 PNG（1.6 MB）——金标准 countdown/HUD 帧的引擎路径需要它们；引擎优先从
`NFS4_GOLD_STATE_DIR` 的 `../shared/pairfinal_journal_textures` 读取，所以**新克隆只靠
tracked 状态即可复现金标准**，不再依赖未 tracked 的 877 MB pairfinal full dump /
`build/recon/extracted/`。此目录同样是用户授权的测试证据，只包含这些派生的 HUD 像素。

## 1. 目录布局

```
gold_state/tick451/                       # gold_state/tick640/ 同构
├── manifest.json                         # 文件索引 + sha256 + 输入源
├── frame.json                            # tick/start/limit/started/countdown/race time/screen
├── camera.json                           # camera kind + pos/right/up/forward/lens + raw
├── racers.json                           # 8 个 racer 的命名位置/槽位/名次/涂装/速度/gear + raw
├── cloud.json                            # 13x13=169 格全数值 + scroll u/v/step
├── hud.json                              # HUD 对手列表/最佳圈/名次/gear + raw HUD 块
├── globals.json                          # 0x853A80 块 256B 的 64 个 u32 + 命名字段
├── weather.json                          # 0x8B1BA8 块 48B 的 12 个 u32 + selector
├── rng.json                              # 0x5C3A68 块 24B 的 6 个 u32 PRNG state
├── view.json                             # 0x828FE8 块 288B 的视图上下文（basis/matrix）
├── geometry/
│   ├── owncar.json                       # RDC 本车顶点环簇（tick451: 16 draw / 2553 v）
│   ├── rivals.json                       # RDC 对手 7 簇（33 draw / 16800 v）
│   └── mirror.json                       # RDC HUD 后视镜重放（43 draw / 951 v / 951 idx）
└── textures/
    ├── index.json                        # 贴图索引（source PNG / sha256 / 尺寸 / FSH 校验）
    └── tex<resourceId>.fsh               # 42 张 RDC 读回像素的 FSH（0x7D BGRA8888）

gold_state/shared/pairfinal_journal_textures/  # 220 张 countdown/HUD 阴影 PNG（见共享 README）
```

**路径约定**：文件之间引用用相对 `gold_state/tickNNN/` 的路径（`geometry/*.json` 内的
`fsh` 是 `../textures/tex<id>.fsh`）。`sources[].path` / `input_sources[].path` 是相对
**仓库根**的输入路径（如 `build/recon/round725/...`）；这些 build/ 输入已入库，但 sha256
写进 manifest，可追溯到 R725 报告里的同一份文件。

**数值约定**：
- 所有位模式保留：`raw_u32` / `vertices` 是 little-endian `u32` 的 JSON 整数数组
  （f32 字段按位存成 u32，不经过字符串/浮点格式化）。
- 便捷字段（`pos`, `x/y/z`, `speed`, `scroll.v`…）是 JSON number（f64 精确承载 f32），
  与 `*_bits` / `raw_u32` 并存，可反查。要位级一致时用 bits。
- JSON 键按字母序（serde_json `BTreeMap`），重复运行同一输入产出同一字节。
- `tick451/` 的每个 JSON 顶层都有 `schema`（如 `nfs4-gold-state.frame@1`）、`tick`、
  `sources`（`manifest.json` 用 `input_sources`），由 schema 约束。

## 2. 输入源（R725 同帧双 run）

两帧的抓取条件、RDC/PNG/VB sha 全在 [GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。
tick451 的关键源（`--state-dir build/recon/round725/run451/windbg/win`，前缀 `bpt451`）：

| 源 | 地址 | 大小 | 说明 |
|---|---|---:|---|
| `bpt451_globals_853A80.bin` | `0x853A80` | 0x100 | globals 256 B；tick/start/limit/started/screen rect |
| `bpt451_cloud_params_7C8580.bin` | `0x7C8580` | 0x60 | cloud scroll/step 参数 |
| `bpt451_cloud_grid_pos_7C8B68.bin` | `0x7C8B68` | 0x7EC (2028) | 13x13 位置数组，169×(x,y,z) f32 |
| `bpt451_cloud_grid_uvcolor_7C9354.bin` | `0x7C9354` | 0x7EC (2028) | 13x13 u/v/colour，169×(u f32,v f32,colour u32) |
| `bpt451_camera_raw_190.bin` | camera 对象（`dword_661958[0]`/`661950[0]`，tick451 推断 `0x65B350`） | 0x190 | kind/pos/basis/lens |
| `bpt451_racer_count_661A64.bin` | `0x661A64` | 4 | racer 数（8） |
| `bpt451_racer_ptrs_661AC8.bin` | `0x661AC8` | 0x20 | 8 个 racer 对象指针 |
| `bpt451_racer{0..7}_raw_ad4.bin` | 各 racer 指针 | 0xAD4 | racer 原始对象 |
| `bpt451_hud_7C3D80.bin` | `0x7C3D80` | 0x60 | HUD 状态块 A（字段名未知，只保留 raw） |
| `bpt451_hud_7C4B00.bin` | `0x7C4B00` | 0x40 | HUD 块 B：best lap @+0x28，driver name @+0x30 |
| `bpt451_view_context_raw_120.bin` | `0x828FE8` | 0x120 | 视图上下文（不是 camera 对象） |
| `bpt451_rng_5C3A68.bin` | `0x5C3A68` | 0x18 | `sub_5474D8` PRNG state（6 dword） |
| `bpt451_weather_8B1BA8.bin` | `0x8B1BA8` | 0x30 | weather selector 等 |
| `r725_grid_tick451.bin` | — | 4056 | 上面 pos + uvcolor 两数组拼接（`r725_grid_tick451.bin` sha `225c7e25…`） |
| `run451/capture/same_run.rdc` | — | 3,864,101 | Present ev 1277；VB `ResourceId::106`，40 B/record |
| `run451/analysis/r725_t451_rdc_vb_full.bin` / `wf_002_primary.bin` | — | 1,223,160 | RDC full VB 逐字节 == flush primary，sha `23a067b7…` |
| RDC 读回 PNG | — | — | owncar/rivals/mirror 纹理源，见 §4.12 |

全部 dump 来自 `0x51BD7A` 的 tick-boundary 条件断点（`incl dword ptr [0x853B5C]` 之后，
条件 `dwo(0x853B5C)==451`），整进程冻结后 `.writemem`，与 4K PresentedImage 同帧。

**R725 之外补充的派生输入**（同样数值来源、非看图选择）：
- roster（`grid_slot → name`）：R727 corrected per-run roster，来源
  `build/recon/round727/r727_overlay_tick451.json` 的 `hud_opponents[].name`。
  tick451 = `River, Bully, Bogey, Gotcha, Wild 1, Sleepy, Ace, Scream`（slot 0..7）。
  R725 overlay 里写死的 R723 roster 是旧的、错的名字，**不要用**。
- `hud.canvas_width=2880`、`hud.map_mode=1`：R725 overlay / R667–R671 state overlay
  的 HUD 字段（2880 是 HUD 逻辑画布宽 = 4/3·2160；mode=minimap view mode=1）。
- RDC 几何：tick451 owncar/mirror 已在 R728/R727 烘焙进
  `crates/nfs4-engine/src/retail_owncar_r725_data.rs` / `retail_hud_mirror_r725_data.rs`；
  tick451 rivals 本轮按 R729 tick640 的同一抽取规则从 RDC 生成（33 draw / 16800 v，
  ring record 10416..27216，events 956..1069）。

## 3. 字段 → 来源（逐文件）

格式：`字段`（JSON 类型；**来源**）。偏移是相对该 dump 文件起始（即内存地址）。

### 3.1 `manifest.json`

| 字段 | 来源 |
|---|---|
| `schema`, `format`, `version`, `generator` | 常量（`nfs4-gold-state.manifest@1`、`nfs4-gold-state`、1） |
| `tick` | globals +0xDC（= `0x853B5C`） |
| `frame` | 派生：`tick < start_tick` → `countdown`，否则 `race` |
| `tick_source` | 文字说明：globals 0x853B5C（dump offset 0xDC） |
| `start_tick`, `started` | globals +0xE4 (=0x853B64), +0xD8 (=0x853B58)≠0 |
| `files[]` | 本次转换器写入的每个文件：`path`（相对 tick 目录）、`bytes`、`sha256`、`schema`。**manifest 自身不在 files 内** |
| `input_sources[]` | 上述全部 dump + grid + bundle；每项 `{file,path,address,bytes,sha256,note}` |
| `notes[]` | 约定说明（数字全 JSON、cloud 布局、FSH 重编码等） |

`files` 顺序：globals, frame, camera, racers, cloud, hud, weather, rng, view, geometry/owncar,
geometry/rivals, geometry/mirror, textures/index.json。**Fsh 文件不在 manifest.files 里**（
它们在 `textures/index.json` 里逐张记 sha256/bytes；manifest 的 files 是 JSON 列表）。

### 3.2 `globals.json` / `frame.json`

| 字段 | 磁盘偏移 | 来源（`bpt451_globals_853A80.bin`，基址 0x853A80） |
|---|---:|---|
| `tick` | +0xDC | `0x853B5C`（断点处 == 451，转换器强校验） |
| `started_raw` / `started` | +0xD8 | `0x853B58`；0 → false；tick451=0，tick640=1 |
| `limit_tick` | +0xE0 | `0x853B60`（tick451=0） |
| `start_tick` | +0xE4 | `0x853B64`（512） |
| `limit_tick_68` | +0xE8 | `0x853B68`（tick451=224） |
| `screen_rect` | +0x10..+0x1C | `0x853A90..0x853A9C` = [0, 0, 3840, 2160]（`0x853A98=width`, `0x853A9C=height`） |
| `ticks_per_second` | 派生 | 64（R727 `race.time=(tick-start)/64`） |
| `raw_u32[64]` | 0..0xFF | 整个 256 B，每 4 B 一个 LE u32（保底，含未知字段） |

`frame.json` 从 globals 派生并再列一次（不含 raw）：
- `countdown_s = max(start_tick − tick, 0) / 64`：tick451 → **0.953125**；tick640 → 0.0。
- `race_time_s`：`started` 为 true 时 `(tick − start_tick)/64`，否则 `null`。
  tick451 → `null`；tick640 → 2.0（R727 的 `race.time=2.00s` 同式）。
- `viewport = {width,height}` 来自同一 globals 的 screen_rect 后两项；`frame_index=null`
  （R725 的 Present/帧号在 RDC event 里，作为 `geometry/*.json.rdc.present_event=1277`）。
- `limit_tick_68` 只是 0x853B68 的命名，不与 `limit_tick` 混用。

### 3.3 `camera.json`

源：`bpt451_camera_raw_190.bin`（0x190 = 400 B），地址是 camera 对象（由
`dword_661958[0]` 否则 `dword_661950[0]`；R725 tick451 的 `0x65B350` 是 **INFERRED**：
`&unk_65A9F0 + 800*kind + 400*slot`，cdb 没把指针写盘）。

| 字段 | 偏移 |
|---|---:|
| `kind` | +0x00（u32；3 = Heli Cam，第三人称） |
| `pos` | +0x14（3×f32） |
| `right` | +0x2C（3×f32） |
| `up` | +0x38（3×f32） |
| `forward` | +0x44（3×f32） |
| `lens` | +0x54（f32；tick451=0.0） |
| `kind_name` | 派生：kind 3 → `"heli"`，其他 → `null` |
| `camera_ptr`, `camera_ptr_confidence` | aux bundle；**INFERRED**，实际指针未落盘 |
| `raw_bytes`, `raw_sha256`, `raw_u32[100]` | 整个 400 B；sha `753912b8…` |

tick451 值：pos `(-84.884239, 10.430895, 67.914383)`，forward `(0.800306,-0.155106,-0.579182)`。
与 `view.json` 的 basis 不同（view 对象是另一结构、可能更新于稍后 tick），不要混用。

### 3.4 `racers.json`

源：`bpt451_racer_count_661A64.bin`（=8）、`bpt451_racer_ptrs_661AC8.bin`（8×u32 LE），
每个 `bpt451_racer{i}_raw_ad4.bin`（0xAD4 = 2772 B，基址 `ptrs[i]`）。

| 字段 | 偏移 | 来源 |
|---|---:|---|
| `i`/`index` | — | racer 表下标（0=玩家） |
| `ptr` | — | `0x661AC8+i*4` 的 u32（字符串 `0x…`） |
| `name_ptr` | +0x218 | raw_ad4 的 u32；`0x7C4D64+0x70*slot` 的槽位信息指针 |
| `name` | — | roster[`grid_slot`]（R727 corrected roster；不是直接内存拷出） |
| `grid_slot` | +0x1E8 | i32（tick451 = index 0..7） |
| `rank` | +0x2A4 | i32（tick451 = 8,7,…,1；玩家 8） |
| `model` | +0x1DC | 4 字节 ASCII/含 NUL 截止（LDIA/FM50/P911/BMW5/FF50…） |
| `paint_u32` | +0x98C | u32 顶点色 paint（R728） |
| `paint_hsv` | +0xA20,+0xA24,+0xA28 | 3×u32（H,S,V），HUD 列表颜色公式输入 |
| `speed` | +0x43C | f32（R729 speedometer needle 输入；tick451=0.0） |
| `gear_byte` | +0x453 | u8（tick451=1 → 显示 `N`） |
| `pos` | +0x08,+0x0C,+0x10 | 3×f32（racer 世界坐标 x,y,z） |
| `raw_bytes`, `raw_sha256`, `raw_u32[693]` | 0..0xAD4 | 整个 raw_ad4；693 个 LE u32，无损 |

`sources[]` 依次是：racer_count、racer_ptrs、racer0..7 的 dump ref（`address` 为各自指针）。

### 3.5 `cloud.json`

源：`bpt451_cloud_grid_pos_7C8B68.bin` (0x7EC)、`..._uvcolor_7C9354.bin` (0x7EC)、
`bpt451_cloud_params_7C8580.bin` (0x60)、`r725_grid_tick451.bin` (0xFD8=4056)。
转换器校验 grid == pos+uvcolor 的逐字节拼接，且 grid sha 与 R725 记录一致。

**数组布局**（与 `sky.rs::cloud_layer_draws_captured_file` 完全一致）：
```
pos[0..2028)      169 × (x f32, y f32, z f32)      # 0x7C8B68
uvcolor[2028..)   169 × (u f32, v f32, colour u32) # 0x7C9354
index k = col*13 + row      col/x 是 i (0..12), row/z 是 j (0..12)
```
即 `cells[k] = {index:k, col:k/13, row:k%13, x,y,z,u,v,color, pos_bits[3], uv_bits[2]}`；
`pos_bits`/`uv_bits` 是原始 u32 bit pattern（颜色本身就是 u32 数值）。
tick451 首格：x=-3000, y=17.6329174, z=-3000, u=0, v=0, colour=0x9e9e9e9e。
`grid_sha256=225c7e25…`，`grid_pos_sha256=fed61752…`，`grid_uvcolor_sha256=204ade30…`。

`scroll`（源 `bpt451_cloud_params_7C8580.bin`）：
| 字段 | 偏移 | tick451 值 / bits |
|---|---:|---|
| `step_v` / `step_v_bits` | +0x20 | 0.0015 / `0x3ac49ba6` = 985963430 |
| `u` / `u_bits` | +0x24 | 1.3171969e-7 / `0x340d6ed5` = 873295573 |
| `v` / `v_bits` | +0x28 | 0.6765027 / `0x3f2d2f48` = 1059925832 |
| `v_offset` | — | 同 `v`（写入 captured-grid 层的 v offset；RDC `NFS4_CAPTURED_CLOUD_V_BITS` 同值） |

`params_raw_u32[24]` 是整个 96 B params 块的 u32 数组（未命名字段全部保留；已符号化
的只有上述 3 个）。**169 格全部在 `cells` 里，不是 legacy 4056 B 二进制**。

### 3.6 `hud.json`

源：`bpt451_hud_7C3D80.bin` (0x60)、`bpt451_hud_7C4B00.bin` (0x40)、racer raw
（rank/slot/hsv/gear）、R725 overlay 的 HUD 常量（via aux bundle）、R727 corrected roster。

| 字段 | 来源 |
|---|---|
| `canvas_width` | 2880（R725 overlay `hud_canvas_width`；=4/3·2160，R684 派生） |
| `map_mode` | 1（R725 overlay `hud_map_mode`，= HUD slot0 记录 dword+19） |
| `best_lap_ticks` | hud_7C4B00 +0x28 = `0x1776` = 6006（`dword_7C4B28`） |
| `best_lap_s` | 6006/64 = 93.84375（R671） |
| `driver_name` | hud_7C4B00 +0x30 起的 NUL 结尾字符串 = `River` |
| `position` | racer0.rank (+0x2A4) = 8 |
| `racer_count` | 0x661A64 = 8 |
| `gear_byte` / `gear_label` | racer0 raw +0x453 = 1 → `N`（R727 `sub_4D3CF0`：1→N,2→1,0→R） |
| `opponents[8]` | 按 `grid_slot` 排序；每项 `{grid_slot, rank(+0x2A4), name(roster), paint_hsv(+0xA20..)}` |
| `row_order[8]` | 按 rank 升序的 grid_slot = `[7,6,5,4,3,2,1,0]`（`sub_4CF010` 行 0=rank1；R727） |
| `raw_hud_7C3D80_u32[24]` | 整个 0x60 块 |
| `raw_hud_7C4B00_u32[16]` | 整个 0x40 块 |

HUD 块的未命名偏移（0x7C3D80 的绝大多数 dword）没有已 verified 的符号含义：**只保留
raw_u32，不猜名字**。R725 tick451/640 两个 HUD 块的 sha 相同（`49a64967…` / `be34cba7…`）。

### 3.7 `weather.json` / `rng.json` / `view.json` / `globals.json`

`weather.json`（`bpt451_weather_8B1BA8.bin`, 0x30）：
| 字段 | 偏移 | 来源 / 置信度 |
|---|---:|---|
| `selector` | +0x00 | `0x8B1BA8` = 0（`sub_542610` 对它 idiv 3 取余，写 0x8B1BCC；R624/R607 dump 7/7 为 0） |
| `word_04` | +0x04 | `0x8B1BAC` = 100（历史 dump 多为 100；语义未命名的 word，**raw 保留**） |
| `raw_u32[12]` | 0..0x30 | 整个 48 B |

weather.fsh / DRP/SPL 的加载语义见 `sub_542520`（R624）；本轮只运输数值，不读游戏资产。

`rng.json`（`bpt451_rng_5C3A68.bin`, 0x18）：`state_u32[6]` 与 `raw_u32[6]` 都是
`0x5C3A68..0x5C3A7C` 的 6 个 LE u32（`sub_5474D8` additive 160-bit PRNG state）。
tick451 首值 = `0x04a03602`，末值 = `0x8328e0a3`。**没有在此文件派生 next output**；
需要时调已验证的 `sub_5474D8` 模型。

`view.json`（`bpt451_view_context_raw_120.bin`, 0x120 = 288 B，基址 `0x828FE8`）：
| 字段 | 偏移 | 含义 |
|---|---:|---|
| `flag` | +0x00 | dword（tick451=1；`sub_528D40` 等的 view slot 标志） |
| `slot` | +0x04 | dword（0） |
| `pos` | +0x08 | 3×f32 |
| `right` | +0x14 | 3×f32（注意此 view 的 right 与 camera.json 的 right 符号/值不同，是不同对象） |
| `up` | +0x20 | 3×f32 |
| `forward` | +0x2C | 3×f32 |
| `matrix_3x3` | +0x44 | 9×f32（`0x828FE8+0x44`；已见 R592 的 view matrix 用法） |
| `raw_u32[72]` | 0..0x120 | 整个 288 B |

`globals.json` 见 §3.2。所有 raw_u32 都是 LE u32 数字。

### 3.8 `geometry/owncar.json`、`rivals.json`、`mirror.json`

源：R725 same-run RDC，Vulkan replay（qrenderdoc 1.47）读 `ResourceId::106` 顶点环：
40 B/record = `x,y,z,rhw`（f32 NDC/深度）、`color u32 @+16`、`spec u32 @+20`、
`u*rhw,v*rhw`（@+24,+28）、`u,v`（@+32,+36）。RDC full VB 1,223,160 B == R725 flush
`wf_002_primary.bin` byte-exact（sha `23a067b7…`）。

JSON `vertices[i] = [px,py,z,rhw,color,specular,u,v]`，8 个都是 u32 bit pattern；
`px,py` 已是 4K 像素（`(ndc*0.5+0.5)*3840 / (0.5+ndc.y*0.5)*2160`）；`z,rhw,u,v` 是 f32 bits。
`draws[i]` 是对应 Rust baked 表的原样拷贝，字段名见 `draw_fields`：

- **owncar**（`retail_owncar_r725_data.rs::DRAWS_451/VERTS_451`，sha256 由 manifest 记）
  `events 1072..1112`，16 draw / 2553 v。`draw = [texture_index(1..6,0=none), first_vertex,
  vertex_count, flags]`，flags bit0 depth_write、bit1 additive。
  `texture_ids=[1005,4365,7503,7421,1163,1119]`；`texture_refs[i]` →
  `../textures/tex<id>.fsh`。
- **rivals**（tick451 从 RDC 新提取；用与 R729 tick640 `gen_retail_rival_r725_data.py` 相同的
  连续 ring 断言）`events 956..1069`，33 draw / 16800 v，ring record 10416..27216，
  7 个簇依次 shadow(6,p447/4365), plate(6,p327/7503), main(p327,1–2 段), reflection
  (p328/7421)。`draw = [texture_index, first_vertex, vertex_count, flags]`。
  `texture_ids = [4365,7503,7498,7421,7489,7480,7471,7462,7453,940]`。
- **mirror**（`retail_hud_mirror_r725_data.rs::DRAWS_451/VERTS_451/INDICES_451`，R727）
  `events 1149..1246`，43 draw / 951 v / 951 idx。
  `draw = [texture_index, first_vertex, first_index, vertex_count, index_count, state_flags,
  fog_divisor]`；state_flags bit0 depth_test、bit1 depth_write、bit2 fog、bit3 blend additive、
  bit4 texture_repeat。`indices` 是**按 draw 拼接的局部索引**（每条 draw 从 0 重新编号：
  `indices == concat(range(draw[4]) for draw in draws)`，tick451/640 都是 951 个，例如
  `[0..74, 0..5, 0..68, …]`）；`draws[i].first_index` 是它在索引缓冲里的全局起点，但存的值
  是 draw 内局部顶点号（不是 identity 0..950 的全局顶点表）。`texture_files` 是旧槽
  PNG 名（33 项），`texture_indices` 是实际用到的 texture_index，`texture_refs` 给出
  `index → RDC ResourceId → ../textures/tex<id>.fsh` 映射（如 index 1 = rid 7426,
  slot_0207_64x64.png）。`texture_index=0` 表示无贴图。

`rdc` 对象（每个 geometry 文件）：`{rdc, rdc_sha256, present_event:1277,
vb_resource:"ResourceId::106", vb_record_bytes:40, vb_full_sha256, gold_png,
gold_png_sha256}`；`sources` 指向本次转换用的 aux bundle（含 sha256）。

**逐 draw 溯源（additive, optional）**：`draw_events[i]` 是 `draws[i]` 对应的 RDC action
event id（tick451 owncar `[1072,1078,1082,1084,1087,1092,…,1112]`，rivals `956..1069`，
mirror `1149..1246`）；`vb_record_base` 是该簇 `vertices[0]` 在 `ResourceId::106`
40-byte ring 中的绝对 record 索引（tick451：owncar 27216、rivals 10416、mirror 32325）。
于是 `draws[i]` 的绝对 VB record 起点 = `vb_record_base + draws[i][first_vertex]`。
两个字段由 aux bundle pass-through，旧文件不加也能读（schema optional）。

> 注：owncar/mirror 的字节级数据源是 R728/R727 已烘焙的 Rust 常量（它们本身就是
> RDC ring 逐条生成的）；rivals 是新烘焙的同一 ring 数据。没有用 FCE/算法重算。
> tick640 的 geometry（owncar 15/2517、rivals 32/15246、mirror 43/951）也已落盘，
> 其 `draw_events`/`vb_record_base` 与 s4-geom732 独立导出逐值相同（除 `sources` sha）。

### 3.9 `textures/index.json` 与 `textures/tex<id>.fsh`

- `textures/index.json`（schema `nfs4-gold-state.textures@1`）：`tick`, `directory`,
  `fsh_format`, `naming`, `texture_count`, `pending_count`, `textures[]`。
  每张：`{file, resource_id, source_png, source_png_sha256, width, height, format,
  used_by, status, sha256, bytes, fsh_name, fsh_width, fsh_height, fsh_format}`。
  `status` ∈ `present` | `pending-writer`；present 时 `sha256`/`bytes` 及 FSH 回读的
  `fsh_name`（4 字符名称如 `T3ED`）、`fsh_width/height`、`fsh_format`（=125=0x7D）全部填。
- **FSH 容器**：`SHPI` + `fileSize` + `numEntries=1` + `GIMX`，目录 1 项
  `{name[4], offset=24}`，entry header 16 B `{code=0x7D, width i16, height i16,
  misc[4]}`, 随后 `w*h*4` 字节 **on-disk B,G,R,A**（`nfs4_assets::fsh::parse` 的 0x7D
  解码路径）。无 mip、无调色板、无附件。4 字符 entry name：`T{hex(id)}` 截到 4 字符
  （例如 1005 → `T3ED`）。
- **像素源**：RDC `SaveTexture` 的 GPU 读回 PNG（owncar: `r728_451_tex{1005,4365,7503,
  7421,1163,1119}.png`；rivals: `r727_451_tex{7498,7489,7480,7471,7462,7453,940}.png`
  与共享 4365/7503/7421；mirror-only: `round727/rdc/mirror_tex_451/rid_*_*.png`）。
  `source_png` 的路径/尺寸/sha 写在 index 里，Fsh 文件内容 = PNG RGBA 像素的原样
  BGRA 转储（alpha 保留）。**这是把 RDC 读回像素重新封装成标准 FSH（0x7D），不是
  retail 原始 .fsh 的序列化字节**（retail 格式多为 8-bit indexed，原字节不可从 GPU
  读回恢复）；作为离线标准状态纹理已可被 `nfs4_assets::fsh::parse` 逐像素读回。
- tick451 集合 = 42 个 resource id：owncar+rivals 的 13 张（去重）+ mirror 的 29 张
  独有 = 42（完整表在 index；例如 `textures/tex940.fsh`、`textures/tex7498.fsh`）。
  owncar 6：1005,4365,7503,7421,1163,1119；rivals 10：4365,7503,7498,7421,7489,7480,
  7471,7462,7453,940；mirror 31 个 texture index → 32 个 RDC resource（含 1119/1163
  与共享），全部去重进 42。
- 命名：`tex<resourceId>.fsh`（无下划线）；4 字符 FSH name `T<hex4>`。legacy `r725`
  的 PNG 文件名不再作为标准文件名，只在 index.source_png 里做 provenance。

**同一目录里的超集**：R732 s4-fsh732 另把该帧 RDC ShaderRead 的 **82 张**
`tex<rid>.fsh` 和 31 张 mirror 槽位 `slot_<slot:04>.fsh` 也落到 repo-root
`gold_state/tick451/textures/`（tick640 同样 113 张；manifest 见
`build/recon/round732/s4_fsh732_manifest.json`）。`convert` 的 `index.json` 只索引
本状态 geometry 实际引用的 **42 张** `tex<rid>.fsh`；其它文件是上游完整 dump 超集，
不在本 state manifest/texture_count 里。二者同名文件相同 sha256（FSH writer 同一实现）。

## 4. 工具 `nfs4-state-dump capture|convert`（R736 定名）

`nfs4-state-dump` 只有两个子命令：`capture`（原版进程 → raw dump 块）与 `convert`
（raw dump 块 + grid + aux bundle → `gold_state/tickNNN`）。
构建/运行：`cargo build -p nfs4-tools --bin nfs4-state-dump`，或
`cargo run -p nfs4-tools --bin nfs4-state-dump -- <args>`。

### 4.0 Quickstart（最终用法）

```bash
# ① raw dump -> 标准结构化 gold_state（一条命令；默认输入/输出全自动）
nfs4-state-dump convert tick451
#   = --state-dir build/recon/round725/run451/windbg/win
#     --grid build/recon/round725/r725_grid_tick451.bin
#     --bundle build/recon/round732/tick451_aux_bundle.json
#     --out gold_state/tick451
nfs4-state-dump convert tick640
nfs4-state-dump convert 451 --dry-run      # 只解析并打印 plan，不读不写 state

# ② 原版进程 -> raw dump 块（cdb 断点脚本 + 可选 attach；见 §4.1）
nfs4-state-dump capture 451                # 写 build/recon/round725/run451/windbg/win/bpt451_state.cdb
nfs4-state-dump capture 451 --pid 12345    # attach cdb；0x51BD7A 且 dwo(0x853B5C)==451 时跑 .writemem

# ③ 渲染 + 自动对比（详见 STATE_RENDER_TOOL.md）
nfs4-state-render tick451
```

`convert` 的 TARGET 接受 tick 数字（`451`）、`tick451`、一个 raw dump 目录
（`build/recon/round725/run451/windbg/win`，tick 从目录里的 `bpt<NNN>_*.bin` 文件名推断），
或只给 `--tick` / `--state-dir`（tick 也能从 dump 文件名推断）。未给的
`--state-dir/--grid/--bundle/--out` 依次自动发现：`build/recon/round725/run<tick>/windbg/win`
（再 `windbg/`，再在 `build/recon/round725` 下按 `bpt<tick>_globals_853A80.bin` 搜）、
`build/recon/round725/r725_grid_tick<tick>.bin`、`build/recon/round732/tick<tick>_aux_bundle.json`、
`<repo-root>/gold_state/tick<tick>`；任何显式 flag 覆盖对应默认。输入默认从 repo root（或
嵌套 worktree 的祖先 main checkout，因 `build/recon` 已入库）找，输出/记录的相对路径仍按
当前 repo root。自动发现时 manifest / `sources[].path` 记录 repo-root 相对路径
（`build/recon/...`），与 R732 产物的 provenance 一致。`--dry-run` 打印
`state-dump convert plan`（tick、实际 dump/grid/bundle/out 路径）后退出 0。缺输入的错误会
列出 looked-in 路径、可用 raw tick，以及 `nfs4-state-dump capture <tick>` / `--state-dir` 提示。
渲染工具 `nfs4-state-render` 的用法与验收见 [STATE_RENDER_TOOL.md](STATE_RENDER_TOOL.md)。

### 4.0.1 `convert` 完整显式形式（等价，仍兼容）

```
nfs4-state-dump convert \
  --state-dir build/recon/round725/run451/windbg/win \
  --tick 451 \
  --grid build/recon/round725/r725_grid_tick451.bin \
  --bundle build/recon/round732/tick451_aux_bundle.json \
  --out gold_state/tick451
```

旧的 `nfs4-tools state-import`（同样的参数）是隐藏的兼容 alias：`nfs4-tools --help` 不再列出，
运行时在 stderr 提示改用 `nfs4-state-dump convert`。

- 输入：`<state-dir>/bpt<tick>_*.bin`（globals/cloud/camera/racers/hud/view/rng/weather）
  + grid + bundle。转换器强校验每个 dump 的精确长度、globals tick==`--tick`、grid==pos+uvcolor、
  racer_count 与非空指针数一致、grid sha 等；任何不一致直接报错（不静默产半成品）。
- **bundle**（`nfs4-gold-state.aux-bundle@1`）：由
  `tools/research/r732_state_bundle.py --inputs-root <main checkout> --out <bundle>`
  生成。含 `tick, roster, roster_source, camera_ptr, camera_ptr_confidence, hud{canvas_width,
  map_mode}, rdc{...}, clusters{owncar,rivals,mirror}, textures[]`。它把不能从冻结
  CPU dump 恢复的 RDC 几何/逐 run roster 带进来；bundle 本身 sha 进各 geometry/json 的
  sources 与 manifest.input_sources。
- 输出：上面 §1 的整棵树；`manifest.json` 最后写（含每个 JSON 的 sha256/bytes），
  `textures/index.json` 在 FSH 存在时 parse 回读并填 fsh_* 字段；FSH 缺失时对应条目
  `pending-writer` 且 `pending_count>0`（本轮最终应 pending_count=0）。
- 工具只负责**无损运输**数值，不渲染、不比较像素、不按图选参数。tick640 用同一命令
  把 `--state-dir .../run640/... --tick 640 --grid r725_grid_tick640.bin --bundle
  tick640_aux_bundle.json --out gold_state/tick640`；其 roster 必须用 R727 tick640
  corrected roster。
- **旧 legacy 不转换**：本轮不产出 `NFS4_CAPTURED_STATE_OVERLAY` / grid bin；标准目录
  是唯一 canonical（需要旧的 engine overlay 时由消费端自己从 standard JSON 适配）。

### 4.1 `capture`：原版进程 → raw dump 块（cdb + RenderDoc F12/API）

`capture` 封装 R725 gold recipe 的内存半边：同一份 `tick_state.cdb` 的 20 个 `.writemem`
块（globals/cloud/racers/camera/hud/view/rng/weather），地址/长度与 R725 逐字一致；输出文件名
为 `bpt<tick>_*.bin`（即 convert 的输入命名）。脚本写到 `<out>/bpt<tick>_state.cdb`，
`--out` 默认 `build/recon/round725/run<tick>/windbg/win`。

- 不给 `--pid`：只生成脚本并打印断点命令（不 attach，不抓内存）。
- 给 `--pid <PID>`：用 `$NFS4_CDB` / `--cdb <cdb.exe>` / PATH 的 `cdbX64.exe` 启动
  `cdb -p <PID> -c "bp 0x51BD7A ..."`；断点条件是 `dwo(0x853B5C)==<tick>`，命中后
  `$$>a<脚本>` 写 20 块并 `.echo BPT<tick>_STOPPED`。cdb 是交互的：看到 STOPPED 后输入
  `q` 退出（detach）。`--dry-run` 即使给了 `--pid` 也只打印命令，不启动 cdb。
- 同一帧的 **RenderDoc** 半步（F12 / RenderDoc API）不由 `capture` 自动做，help 与本节给出：
  `renderdoccmd capture --capture-file .../same_run.rdc <60fps copy>\nfs4.exe`，在断点冻结时
  按 F12（或调 RenderDoc API trigger），保存单 Present 的 RDC。完整 R725 自动化编排
  （启动 copy、菜单 gate `tools/memory_recon/auto_race.py`、cdb attach、F12、RDC copy）
  是本地 build 证据 `build/recon/round725/s4_windbg_cap725_capture.py`（已入库）；
  RDC → `geometry/*.json` + `tick<NNN>_aux_bundle.json` 由 RenderDoc replay /
  `tools/research/r732_geometry_export.py`（+ `r732_state_bundle.py`）生成。
  即：`capture` 现在生成的是 **raw blocks 的 cdb 脚本 / 可选 attach**，完整 RDC 自动化仍需
  该 build 脚本。
- 复现（capture → convert）：
```bash
nfs4-state-dump capture 451                # 写 cdb 脚本；--pid <PID> 时 attach cdb 抓 20 块
nfs4-state-dump capture 451 --pid <PID> --cdb <path/to/cdbX64.exe>
nfs4-state-dump convert 451                # 读取 build/recon/round725/run451/windbg/win
```

复现（需先把 FSH 写入 `gold_state/tick451/textures/`）：
```bash
# 在 worktree，build/recon 输入按实际路径给绝对或相对路径
python tools/research/r732_state_bundle.py --inputs-root D:/GitHub/nfs4 \
  --out build/recon/round732/tick451_aux_bundle.json
nfs4-state-dump convert 451
```
（生产时 `--state-dir` / `--grid` / `--bundle` 用仓库根的相对路径，生成 `sources`
里的 path 才会是 `build/recon/...`；在 main root 运行、`--out build/tmp/wt_g732_std/gold_state/tick451`
是本次实际命令。）

### 5.1 tick640 追加（同一转换器，同一 schema）

`tick640_aux_bundle.json` 由 s4-geom732 生成（1,536,182 B，sha256 `4aa39bfe…`），
`--state-dir build/recon/round725/run640/windbg/win --tick 640 --grid
build/recon/round725/r725_grid_tick640.bin --out gold_state/tick640` 一次通过，
`check_gold_state.py gold_state/tick640` → OK（清理后本地 958 checks；42 textures present；旧源 PNG 存在时 1042 checks）。

- `frame`: tick 640 / start_tick 512 / limit_tick_68 **318** / started **true** /
  countdown_s 0.0 / race_time_s **2.0** / screen_rect [0,0,3840,2160]。
- `cloud.scroll`: v=0.9600046873 (`0x3f75c2de`), u=1.8691931e-7 (`0x3448b3fd`),
  step_v 同 tick451 (`0x3ac49ba6`)。`cloud.grid_sha256` 来自 r725_grid_tick640.bin。
- `racers` roster（slot 0..7）：River, Ace, Gotcha, Wild 1, Scream, Bogey, Bully, Sleepy
  （R727 corrected tick640 roster；rank 仍 8..1）。
- geometry: owncar 15 draw / 2517 v / vb_record_base 25635；rivals 32 / 15246 / 10389；
  mirror 43 / 951 / 951 idx / vb_record_base 30708。
- RDC：run640 Present ev **1262**，full VB sha `fb0f07e9…`，RDC sha `a21a268c…`，
  gold PNG sha `1c20f778…`（都在 `geometry/*.json.rdc`）。
- tick640 的 14 个 JSON 已作为本 branch 第二个 commit（`11b53ac1`，只 JSON，无 `.fsh`）提交；
  主 checkout 的 `gold_state/tick640/textures` 同样有 s4-fsh732 的 82 tex+31 slot 超集，
  `textures/index.json` 只索引 state geometry 用到的 42 张。

## 5. JSON Schema 与验证

- `docs/schema/gold-state.schema.json`：Draft 2020-12；`$defs` 覆盖
  manifest/globals/frame/camera/racers/cloud/hud/weather/rng/view/geometry/textures`。
- `docs/schema/<name>.schema.json`：薄包装
  `{"$ref":"gold-state.schema.json#/$defs/<name>"}`（`manifest.schema.json` 等）。
- 已用 Python `jsonschema` 4.26 + `referencing` 对 `gold_state/tick451/` 的
  10 个单文件 JSON、3 个 geometry、`textures/index.json` 全部校验通过（14/14）。
- 结构一致性（转换器内）：cloud 169 格、racers 8×693 words、cloud grid 4056 B、
  refs 的 FSH 回读像素尺寸等，由转换器强校验。

## 6. 验收 / 未闭环

**当前验收（Round 742，HEAD `16012af0`；R725 金标准双帧）**：tick451 **0 diff（exact_equal）**；
tick640 **1 px `(1517,144)` 1 LSB blue（ours 44 vs gold 45）**（8,294,399 / 8,294,400 像素一致，
max 1，MAE 4.019e-8；R741 归因 NV naga/glslang FS FMix/Pow codegen 差，retail FS 注入 → both 0
exact，仅诊断）。详见 [GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md) §6。

**本轮已过（tick451，另 tick640 同构追加）**：
- `nfs4-state-dump convert` 重跑产出 14 个 JSON + `textures/*.fsh` 的行为可复现；
- globals tick=451、start=512、started=0、countdown=0.953125、screen_rect=[0,0,3840,2160]；
- camera kind=3、pos/basis= R725 数值（sha `753912b8…`）；
- racers 8 个，raw_ad4 sha 与 R725 报告一致；rank=[8..1]，slot=[0..7]，model 表一致；
- cloud 169 格全部在 JSON，scroll_v bits=`0x3f2d2f48`、scroll_u bits=`0x340d6ed5`、
  step_v bits=`0x3ac49ba6`，grid sha=`225c7e25…`；
- geometry 计数：owncar 16d/2553v、rivals 33d/16800v、mirror 43d/951v/951idx；
  RDC 硬判据 full VB sha / gold PNG sha 写进 `geometry/*.json.rdc`；
- FSH 每张 parse 回读尺寸/格式写入 `textures/index.json`。

**诚实未做 / 待下一步**：
- tick640 已落盘并通过同一检查器（清理后 958 checks）；不再列入未做。
- R732 当时尚未把标准状态接到 engine / 专用渲染工具。R732 末的
  `nfs4-state-render` 先接上 frame/camera/racers/cloud/hud；R736 起引擎通过
  `NFS4_GOLD_STATE_DIR` 直接读 `geometry/{owncar,rivals,mirror}.json` 与
  `textures/*.fsh`（`nfs4-engine/src/gold_state_runtime.rs`），替代 `retail_*_r725_data`
  的烘焙几何/RDC PNG 影子。R736 当时 tick451 0 diff、tick640 24 px；R740 起 tick451 0 diff、tick640 1 px（R741 归因 NV
   naga/glslang FS FMix/Pow codegen；见 GOLD_STANDARD §6）；旧内嵌数据仍是 env 缺省/
  校验失败时的 fallback。`globals.json / view.json / rng.json / weather.json`
  目前仍只做 manifest 校验，未进引擎。
- `camera_ptr` 是 INFERRED（R725 没写指针），`kind`/basis 是 dump 实测；weather 的
  `word_04` 语义、HUD `7C3D80` 块大多数字段、`view` 的 9×f32 具体行列约定只按历史
  反编译命名，本文件对它们只保证 raw 数值可复现（未新增 verified 结论）。
- FSH 是 0x7D 重封装，不是 retail 原始 FSH 字节；R727 的 4K 像素验证以 RDC/PNG 做基准，
  不是以这些新 FSH 做基准。
