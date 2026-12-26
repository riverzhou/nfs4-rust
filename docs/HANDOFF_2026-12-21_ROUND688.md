# Round 688 交接：**rival_extra_parts 改为 state 深度谓词（删 overlay 字段）→ gate 不变 7/7 + run8 8/8**；:ORB/:OLB caveat 闭合（1-sided cull）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。HEAD 前 `2ae52aac`。本轮 1 engine commit（`294ab651`→`9548c83c`）。

## 1. 计数 / 测试
- inventory verified 5618 / out_of_scope 751；阶段 1 layout 698/3508/0/0。
- `cargo test -p nfs4-engine --lib` **268 passed**（lead 复核）；`cargo build -p nfs4` ok；doc links OK。
- **oracle-derived state 现在全部清掉**（rival_extra_parts 已由 state 算出：depth+catalog_id）；只剩 per-run 值（memory-verified）。

## 2. s4-extradepth688（`294ab651`→`9548c83c`）：rival extra_parts depth 谓词
- `retail_runtime_layers.rs`: 新 `rival_extra_part_mask_from_state(depth, car_catalog_id)`: depth≤80→:OC，≤30→+:OH+:OD，catalog_id==1→+:ODL（仅 ≤80 内）；`rival_car_catalog_id(model)` 映射 FF50=1 / BMW5=6 / P911=14 / LDIA=16 / FM50=31。
- 删旧 `RIVAL_EXTRA_PARTS` per-slot 表、`NFS4_CAPTURED_RIVAL_EXTRA_PARTS`；`build_rival_mesh` 一次建超集（RIVAL_OPTIONAL_PARTS）+ 逐顶点 `part_bits`；`rival_facing_indices`/`append_clipped_rows` 加 active mask 过滤。
- `lib.rs`: 每帧 `depth = camera.retail_basis()[2]·(centre−camera.position)`（overlay 时 centre=captured_origin=racer+0x08），mask 过滤主 pass/206 pass/clipped dump；Rival 增 `part_bits`/`car_catalog_id`。
- `main.rs`: 删 overlay `rival_extra_parts`→env 读取块（无 fallback，默认 state 谓词）。
- 5 个新测试（R505/run8 7 rival 深度→part 集、阈值/catalog、draw 过滤）。
- **Gates（无 extra_parts env；run8 overlay 也无 rival_primary_k）**：
  - canonical default：numeric 7/7 PASS、raw 7/7 PASS、pending [P208]、raw pending []；P327 6555/19665 raw、P328 5415 raw、P447 512、P448、P537、P538；与 R686 非 hash 字段 0 diff（37 diff 全 hash/path）。
  - run8：numeric **8/8**、raw pending [P208]；P327 6478/19434 raw、P328 5262 raw、P208 317/318。
  - 6-tick：每 tick numeric 6/6 + raw 6/6 PASS。
  - trace vs R686：Rvx vertex payload 0 diff；438 records 只 first_index/first_vertex 偏移变（超集顶点缓冲），gate 不变。
  - `NFS4_RIVAL_PART_DEBUG=1` 实跑 depths/masks 与 round687 两表一致（canon masks 0x07,0x0f,0x01,0x01,0x01,0,0；run8 0x07,0x07,0x01,0x09,0x01,0,0）。
- caveat：未建模 0x5F4/0x6EC/0xA14/0xA0C/0xAD0 分支（3 快照全 0）；:ORB/:OLB 仍不画（见 §3）。

## 3. s4-orb688（无 commit）：:ORB/:OLB caveat 闭合 = 1-sided facing cull
- FF50 的 :OLB tri1506/1507、:ORB tri1508/1509 FCE flags 均 0x11；`sub_4EEE40:37-44` → `flags&4`=two-sided → 0x11&4==0 → 1-sided；5 full dump FF50 runtime byte+7=0x04/0x84（bit0=0）。
- tick451 复算屏幕有符号面积 E>0（cull 侧）：R505 i1 +0.9634,+0.9799,+0.9060,+0.8909 px²；run8 i3 +0.1867,+0.1882,+0.0466,+0.0462 px²；5/5 dump 823C88=0、8287C8=1、823C9C=1 → `v7 = no-clip16 && E>0` → 4 个都 cull。
- v4 P327 核对：R505 19665v/6555tri、run8 19434v/6478tri，v4=engine 全匹配 raw PASS；投影 12 个 ORB/OLB NDC 顶点在 v4 P327 顶点流不存在（最近 L1 1.33e-3/3.6e-4）。
- 用 retail 投影/规则对 engine P327 trace 的 FF50 已选 tri 逐三角比对：R505 899 tri（kept 535）、run8 843 tri（kept 526）**0 不一致**。
- 结论：**不需要改 engine**（现有 rival_triangle_kept / two_sided=tri.flags&4 正确）；残余假设 dword_8287C8 tick451 未直读（5/5 dump=1）。
- 勘误：round687 写的 R505 P327 6478 其实是 run8 的数字；R505 canonical 是 6555/6555。

## 4. 下一步
1. 文档里 oracle-derived list 仍把 rival_extra_parts 写成 UNKNOWN → 需同步（STAGE4_FINAL/STAGE5_FINAL/STATUS）。
2. P208 1 ULP（仍是唯一 numeric pending）。
3. 清理 `build/tmp/wt_round688_*` 与 target。
