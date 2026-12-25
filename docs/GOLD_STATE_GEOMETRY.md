# Gold-state geometry JSON（R732）：RDC 烘焙的车辆 / 后视镜几何

> 适用文件：`gold_state/tick451/geometry/{owncar,rivals,mirror}.json` 与
> `gold_state/tick640/geometry/{owncar,rivals,mirror}.json`。
> 数据源：R725 same-run RenderDoc 抓帧（`run451` / `run640`）里 `ResourceId::106`
> 的 40-byte THRASH 顶点环以及各 draw 的 pipeline / texture / action-event。
> 状态文件系统总览见 `docs/STATE_FILESYSTEM.md`，JSON Schema 见
> `docs/schema/gold-state.schema.json` 的 `$defs.geometry`。
> 本轮转换 + 独立验证器：[r732_geometry_export.py](../tools/research/r732_geometry_export.py)。

本文件描述 geometry 的数字语义、逐 draw 溯源字段（`draw_events` / `vb_record_base`）以及
`texture_index` → `textures/*.fsh` 的映射。数据只做搬运：不渲染、不比较像素、不用算法重算
顶点。顶点 / draw / index 在写出前都与既有 Rust 烘焙数组及 raw RDC 环逐值核对（见 §7）。

## 1. 文件清单与计数

| tick | cluster | draws | vertices | indices | draw_events | vb_record_base | ring record range |
|---:|---|---:|---:|---:|---:|---:|---|
| 451 | owncar | 16 | 2553 | — | 16 | 27216 | 27216..29768 |
| 451 | rivals | 33 | 16800 | — | 33 | 10416 | 10416..27215 |
| 451 | mirror | 43 | 951 | 951 | 43 | 32325 | 32325..33275 |
| 640 | owncar | 15 | 2517 | — | 15 | 25635 | 25635..28151 |
| 640 | rivals | 32 | 15246 | — | 32 | 10389 | 10389..25634 |
| 640 | mirror | 43 | 951 | 951 | 43 | 30708 | 30708..31658 |

顶点环 record 大小 40 B，所以字节偏移 = record × 40。`draws[i].first_vertex` 是**簇内相对**
record（`vertices[0]` 对应 0），绝对 record 索引 = `vb_record_base + first_vertex`。
`mirror` 的 951-record 切片另外存于 `build/recon/round727/rdc/r725_t<tick>_mirror_vb.bin`，
其 record 0 在全局环的 `vb_record_base` 处（`draw_events` / `vtx` 与全局环一致）。

tick451 owncar/rivals 的环范围首尾相接，tick640 同理（10416+16800=27216；
10389+15246=25635）；转换器对此有断言。mirror 的环起点与 owncar 末端之间的空洞是其它
pass，不属于这三个簇。

## 2. 通用字段（`nfs4-gold-state.geometry@1`）

每个 JSON 的顶层字段（schema 为 `additionalProperties: false`；带 ★ 的是 R732 新增的
optional 逐 draw 溯源字段）：

| 字段 | 含义 |
|---|---|
| `schema` | `nfs4-gold-state.geometry@1` |
| `tick` | 451 或 640 |
| `cluster` | `owncar` / `rivals` / `mirror` |
| `vertex_format` | 固定说明串，见 §3 |
| `vertex_count` / `draw_count` | 对应数组长度 |
| `draw_fields` | `draws` 每行各列的字段名（§4） |
| `draws` | 整数数组的数组；列义见 §4 |
| `vertices` | `[u32; 8]` 行；每个数都是原始 32-bit 数值（§3） |
| `events` | 簇的 action-event **闭区间**（每个整数都列出，含非本簇 draw 的 action event）。仅给范围，**不是** draw→event 映射 |
| `draw_events` ★ | 与 `draws` 等长等序：第 i 条 draw 的 RDC action event id |
| `vb_record_base` ★ | `vertices[0]` 在 `ResourceId::106` 40-byte 环中的绝对 record 索引 |
| `rdc` | 抓帧硬判据（§5） |
| `sources` | 运输用的 aux bundle：`{file, path, bytes, sha256, note}` |

owncar / rivals 另有 `texture_ids`、`texture_png`、`texture_refs`；mirror 另有 `indices`、
`index_count`、`texture_files`、`texture_indices`、`texture_refs`（§5）。

`events` 例子：tick451 owncar 是 1072..1112（41 个整数），但真实 owncar draw 只有 16 条
（`draw_events=[1072,1078,1082,1084,1087,1092,1094,1096,1098,1100,1102,1104,1106,1108,
1110,1112]`）；两个字段不要混用。需要 event→draw 请用 `draw_events`。

## 3. 顶点：8 个 u32 的确切语义

`vertices[i] = [px, py, z, rhw, color, specular, u, v]`，8 个元素全部是 **u32 位模式**
（JSON 整数 0..4294967295）：

| 列 | 位模式 | 含义 |
|---:|---|---|
| 0 | f32 bits | `px`，4K 像素空间（0..3840） |
| 1 | f32 bits | `py`，4K 像素空间（0..2160，y 向下） |
| 2 | f32 bits | `z`，retail 已重映射的深度值 |
| 3 | f32 bits | `rhw`（= 1/w，保留负号） |
| 4 | u32 | `color`（ARGB，原样） |
| 5 | u32 | `specular`（原样） |
| 6 | f32 bits | `u` 纹理坐标（原样） |
| 7 | f32 bits | `v` 纹理坐标（原样） |

**源 record**（`ResourceId::106`，40 B，little-endian）：

| offset | 内容 |
|---:|---|
| +0 / +4 / +8 / +12 | `x, y, z, rhw` f32（`x,y` 是 clip-space NDC，`z,rhw` 直接用） |
| +16 | `color` u32 |
| +20 | `specular` u32 |
| +24 / +28 | `u*rhw, v*rhw` f32（**不存入** geometry 行） |
| +32 / +36 | `u, v` f32（存入第 6/7 列） |

像素换算（与 R727/R728/R729 生成器、以及已烘焙 Rust 数组逐 bit 相同）：

* owncar / rivals：`px = f32((x * 0.5 + 0.5) * 3840.0)`，
  `py = f32((0.5 + y * 0.5) * 2160.0)`；
* mirror：`px = f32((x + 1.0) * 1920.0)`，`py = f32((y + 1.0) * 1080.0)`。

> 数值复现注意：既有数组是 Python **float64** 中间量算完再一次性舍入为 f32。
> 若按 `Rvx::from_clip` 的逐步 f32 运算来重造会差 1 ULP（owncar 451: 548/2553 行，
> owncar 640: 532/2517，rivals 640: 7467/15246，mirror 451: 80/951，mirror 640:
> 85/951；只统计 px/py）。engine replay 直接读这些 baked bits（`f32::from_bits(v[0])*k`
> 等），不重算，所以标准值以数组为准；转换器必须复用上式的 f64→f32 单次舍入。

## 4. draws 表

### owncar / rivals（4 列）

`draw_fields = ["texture_index","first_vertex","vertex_count","flags"]`

`draws[i] = [texture_index, first_vertex, vertex_count, flags]`

* `texture_index`：0 = 无贴图；否则是该簇 `texture_ids` 的 **1-based** 下标（§5）。
* `first_vertex`：簇内相对 record 偏移；绝对 record = `vb_record_base + first_vertex`。
  owncar/rivals 都是非索引 draw：`vertex_count` 个连续顶点（RDC 的
  `numIndices == numVertices`）。
* `flags`：bit0 = depth_write，bit1 = additive blend（SrcAlpha/One 预设）。
  所有 draw 的 depth test 都是 LEQUAL、alpha blend 开、cull none、clamp sampler
  （见 `retail_*_r725_data.rs` 头注释与 RDC pipeline replay）。

例：tick451 owncar `draws[0]=[1,0,663,1]` → texture index 1 → resource_id 1005 →
`../textures/tex1005.fsh`；tick640 rivals `draws[0]=[10,0,6,0]` → texture index 10 →
resource_id 4364 → `../textures/tex4364.fsh`（tick640 rival 的 index 顺序不是首次出现顺序，
是 `RIVAL_TEX_IDS_640` 的固定表）。

### mirror（7 列）

`draw_fields = ["texture_index","first_vertex","first_index","vertex_count","index_count",
"state_flags","fog_divisor"]`

`draws[i] = [texture_index, first_vertex, first_index, vertex_count, index_count,
state_flags, fog_divisor]`

* `texture_index`：旧 journal 的 slot 索引（0 = 无贴图；有效值见 `texture_indices`，
  不是 1..33 的连续排名，两 tick 都缺 13/14）。
* `first_vertex` / `first_index`：本簇的 record / index 起点（两列都等于该 draw 之前的
  vertex/index 累计数，两个 tick 的 43 条 draw 全部满足 `first_vertex == first_index`）。
* `state_flags`：bit0 depth_test、bit1 depth_write、bit2 fog、bit3 blend_additive
  （SrcAlpha/One）、bit4 texture_repeat（Wrap vs Clamp）。
* `fog_divisor`：fog 开启时 255 或 765（见生成器说明）；fog off 的 draw 仍带 255/765
  常量，按 bit2 判断是否实际生效。
* **`indices` 不是 0..950 的 identity 表**：它是把每条 draw 的局部索引串接起来
  （每条从 0 重新开始）。恒有
  `indices == concat(range(draw.index_count) for draw in draws)`（951 项）。
  第 i 条 draw 使用 `indices[first_index .. first_index+index_count]`，值是该 draw 的
  局部顶点索引（相对 `first_vertex`）；所以 `indices[j] ∈ [0, index_count)`。

## 5. texture index → `textures/*.fsh`

`textures/` 下每个被 geometry 引用的资源恰有一个 `tex<resource_id>.fsh`
（`textures/index.json` 的 `naming = "tex{resource_id}.fsh"`，`texture_count = 42`，
tick451/640 相同）。**映射以 resource_id 为准，不以旧 PNG 文件名为准。**

### owncar / rivals

```
draw.texture_index == 0              -> 无贴图
draw.texture_index == k (k >= 1)     -> texture_ids[k-1]        (RenderDoc ResourceId)
                                     -> texture_refs[k-1].fsh == "../textures/tex<rid>.fsh"
```

`texture_refs = [{index, resource_id, fsh}]`（`index` 从 1 开始，与 `texture_ids` 等序）。
`texture_png` 只是 RDC readback 的提示文件名（例如 `r728_451_tex1005.png`），供旧
engine 纹理加载路径用；它不是 gold-state 的 FSH 名，不要从它猜 FSH 路径。

| tick | cluster | texture_ids（index 1 起） |
|---:|---|---|
| 451 | owncar | 1005, 4365, 7503, 7421, 1163, 1119 |
| 451 | rivals | 4365, 7503, 7498, 7421, 7489, 7480, 7471, 7462, 7453, 940 |
| 640 | owncar | 1005, 4364, 7500, 7418, 1163, 1119 |
| 640 | rivals | 7495, 7486, 7477, 7468, 7459, 7450, 940, 7418, 7500, 4364 |

### mirror

mirror 的 `texture_index` 是旧 journal slot 号，**不是** `texture_refs` 的数组下标。
`texture_files[ti-1]` 是旧槽 PNG 名（33 项完整表，例如 index 1 ↔
`slot_0207_64x64.png`，两 tick 相同）。实际映射看 `texture_refs`：

```
texture_refs entry = {index, resource_id, fsh, slot_png}
index == texture_index  ->  fsh == "../textures/tex<resource_id>.fsh"
slot_png == texture_files[index-1]
```

`texture_indices` 是实际用到的 slot 号升序表（31 项；缺 13、14）。例：
tick451 mirror index 1 → rid 7426 → `../textures/tex7426.fsh`（slot_0207_64x64.png）；
tick640 mirror index 1 → rid 7423 → `../textures/tex7423.fsh`。同一 slot 号在两 tick 可指不同
resource_id，所以逐 tick 查 `texture_refs`，不要跨 tick 复用。`texture_index == 0` 的 draw
不绑纹理（`texs` 里对应 1×1 的 THRASH no-texture 资源）。

同一 resource_id 可被多个 cluster 共用；`textures` 平表按 resource_id 去重（每 tick 42 张）。
`used_by` 组合（两 tick 相同）：rivals-only 7、mirror-only 29、owncar-only 1、
owncar+mirror 2、owncar+rivals 3。

## 6. `rdc` 对象：来源 event / VB 硬判据

每个 geometry JSON 都带同一份 `rdc`：

| 字段 | tick451 | tick640 |
|---|---|---|
| `rdc` | `build/recon/round725/run451/capture/same_run.rdc` | `build/recon/round725/run640/capture/same_run.rdc` |
| `rdc_sha256` | `ae7d47f89502edf658204fc13c72a44ace383ba62820b372680c4d451ed62f87` | `a21a268c1a86f262a815eb0593fa522371aab6231ff90ca687e34d11d2429a74` |
| `present_event` | 1277 | 1262 |
| `vb_resource` | `ResourceId::106` | `ResourceId::106` |
| `vb_record_bytes` | 40 | 40 |
| `vb_full_sha256` | `23a067b7293a2f2f88ecfdef034c4caace18603d48fe9d02fb6d65e06eb1fa76` | `fb0f07e9067c401d1aa286fd3326f957f2ded1ac591bb490996a776a84187896` |
| `gold_png` | `build/recon/round725/r725_tick451_4k.png` | `build/recon/round725/r725_tick640_4k.png` |
| `gold_png_sha256` | `039475fe6a9e3e669ad8d38c715e02d31957b5ae574c2931296767820f17d38f` | `1c20f778ea1524dc0848047719b0c94545835f23d4e096105b028fe106643e76` |

`vb_full_sha256` 对应 1,223,160 B（30,579 records）的
`build/recon/round725/r725_t<tick>_rdc_vb_full.bin`；`build/recon/round728/analysis/
r728_<tick>_vb106_full.bin` 是同一环的 4,000,000 B 重 dump，前 1,223,160 B 逐字节相同。
`present_event` 是抓 4K PNG 时的 Present action event（对应 snapshot
`r725_t451_present_ResourceId_4910.png` ev1277 / `r725_t640_present_ResourceId_4909.png`
ev1262），属于整帧而非单 draw。逐 draw 的 event 在 `draw_events[i]`。

## 7. 转换器、核对与复现

```bash
# tick640：写 geometry JSON 与 aux bundle（供 nfs4-state-dump convert 消费）
python tools/research/r732_geometry_export.py --inputs-root D:/GitHub/nfs4 --tick 640 \
  --out-dir build/recon/round732/geometry_tick640 \
  --bundle-out build/recon/round732/tick640_aux_bundle.json \
  --bundle-rel build/recon/round732/tick640_aux_bundle.json

# tick451 自检（与 RDC 对账；不覆盖 convert 产物）
python tools/research/r732_geometry_export.py --inputs-root D:/GitHub/nfs4 --tick 451 \
  --out-dir build/recon/round732/geometry_tick451_selfcheck \
  --bundle-rel build/recon/round732/tick451_aux_bundle.json
```

脚本动作（全为硬断言，任一失败即非零退出）：

1. 校 `r725_t<tick>_rdc_vb_full.bin` 的 sha 等于 `rdc.vb_full_sha256`；校 RDC 文件与
   gold PNG 的 sha；
2. 从 raw `r727_<tick>_rdc_draws.json` 逐 draw 重建 owncar / rivals 的
   `[texture_index, first_vertex, vertex_count, flags]`，并断言
   `vbs[0] == ResourceId::106 / 40 B`、`vertexOffset` 连续、`numIndices == vertex_count`、
   gpo class → flags、pixel RO 的 ResourceId == `texture_ids[index-1]`；
3. 从 raw 40-byte record 按 §3 公式重建每一行 `vertices`，与 Rust
   `VERTS_451/640`、`RIVAL_VERTS_640`、`VERTS_451/640`（mirror）**逐 u32 相等**
   （tick451 rivals 无 Rust 数组，从 RDC 重建后与 convert 的 tick451 产物比对一致）；
4. mirror：用 `r725_t<tick>_mirror_draws.json` 的 `event / n / vtx / vb_off` 断言
   `first_vertex == first_index == 累计 n`、`vtx == vb_record_base + first_vertex`、
   `n == vertex_count == index_count`、`indices == concat(range(index_count))`；
5. 断言 rivals 起点 + rivals 顶点数 == owncar `vb_record_base`（环连续）；
6. 解析 `retail_hud_mirror_data.rs::TEXTURE_FILES`（33 项）并按 `r725_t<tick>_mirror_draws.json`
   的 `texs[0]` resource id 构造 / 校 `texture_refs`（同一 index 的 rid 必须一致）；
7. 解析所有 PNG 源（round727/728/729 readback）的 IHDR 尺寸 + sha256，写进 bundle 的
   `textures[]`（按 resource_id 去重、`used_by` 升序）。

**核对结果（本轮）**

* 6 个几何簇的顶点行 / draw 行 / index / texture_refs 全部 0 mismatch：
  tick451 owncar 2553 行、rivals 16800 行、mirror 951 行；tick640 owncar 2517 行、
  rivals 15246 行、mirror 951 行；每个顶点 8 个 u32 全等。
* tick451 owncar 16 draws、mirror 43 draws / 951 indices、tick640 owncar 15 draws、
  rivals 32 draws、mirror 43 draws 与相应 Rust `DRAWS_*` / `INDICES_*` 整行相等。
* 用 `jsonschema` 4.26 Draft 2020-12 + `referencing` 对 tick451（自检输出）与 tick640 的
  3 个 geometry 文件分别按 `docs/schema/geometry.schema.json` 校验通过。
* 与 `nfs4-state-dump convert`（旧名 `nfs4-tools state-import`，隐藏 alias）产物对比：tick451 的 core 字段全等，仅 `sources` 的 bundle
  `sha256/bytes` 因两份 bundle 的 dict key 顺序不同而异；tick640 三个 geometry JSON
  与 convert 输出**逐字节相同**：
  owncar `ee5f28a3ea5a2d22eb4387374db8d5aac2663c03274ab0cb082ed10a3fb29b11`、
  rivals `eae5c7356e91fdc51a90ddcf9c75d94447654dc3b07f2d4c8230a8f756e9ab3a`、
  mirror `00ad00f91fea6c2deb2b86c0fa3caabdf09056d593a38090489af9b6fbc3b4b0`。
* tick640 aux bundle：`build/recon/round732/tick640_aux_bundle.json`，1,536,182 B，
  sha256 `4aa39bfe57a760b2968f3efda80e1ae032609884d518111698f1977e022409b9`；
  roster（grid_slot 顺序）= River, Ace, Gotcha, Wild 1, Scream, Bogey, Bully, Sleepy；
  `camera_ptr=0x65b350`（inferred，kind=3 slot=0）；`hud={canvas_width:2880,map_mode:1}`。
* tick451 geometry 最终文件（convert 写）sha256：
  owncar `15a270dd38f446680b7f1429b5baaaf8fbcd01f384fca077d1fd754ed4bbc2e6`、
  rivals `007fa93c05a3cb4770fa6e523ed5b88967a780111bea03f63fb7cf1fa41dae39`、
  mirror `3cea1f5095cf1b78139f969354c8446bb2db222c660288250919ea86802a1f23`。

本分支只改 `tools/research/r732_geometry_export.py` 与本文件，无 Rust 改动；未跑 cargo。
