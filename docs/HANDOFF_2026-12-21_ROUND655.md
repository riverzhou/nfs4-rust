# Round 655 交接：**truedefault P327 numeric PASS（extra 8→0）**；Stage1 最后非采集 gap 关闭（Racer 0x1E0→car_model_code ascii12）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial（整体 gate PARTIAL_NOT_READY / raw-bit NOT_EXACT），阶段 5 未开始；不宣告整体完成。HEAD 前 `32f29bf1`。

## 1. 计数（Round655 末）

- **inventory 未变**：verified **5617** / partial **1**（`sub_464C40`）/ analysis_only 0 / out_of_scope 751（总 6369）。
- `cargo test --workspace` **10625 passed / 0 failed**（log `build/recon/round655/lead_workspace_test.log`）。
- `dump_state --check` 两个 golden 都 OK（pairfinal_state.json / gstate_frame1435_state.json；s1-gap 改了 golden）。
- policy、doc links OK。

## 2. s4-lod — **真 default P327 numeric PASS**（commit `5b7fe733`→`ccbcdbad`）
- **根因不是 LOD**：truedefault 剩的 8 extra 是 **5 个普通 `block.polygons`**（不是 unique quad，旧 filter 没看到）：block11 chunk4 3 顶点三角形（6140-6142）、block15 chunk4（7935-7937）、block17 chunk9 8906-8909（batch224 GRB1）、block17 chunk4 8626-8629（batch475 SHDB）、block15 chunk4 8086-8089（batch477 SHDB）。它们属于 denied blocks（11/15/17）。
- 反编译：`437770` 的 block gate + 434690 逐 chunk call set 对**每个 chunk 的每个 polygon**生效；runtime 之前只对 unique quad 做了。
- 改动（4 files, +147）：`TrackMesh/Mesh` 新增 per-vertex `static_poly_sources: Vec<(u16,u8)>`（block_idx, chunk；`track.rs` 在 emit 记录，invalid=u16::MAX）；`lib.rs` 默认 sector 规则对**所有带 source 的 batch 三角形**用 `SectorRuleOutcome::chunk_allowed(block, chunk)`；新回退 `NFS4_SECTOR_POLY_GATE_LEGACY=1`（仅新 gate）；debug `NFS4_STATIC_POLY_SOURCE_DUMP=<tsv>`；sector.rs 新单测。`poly_gate_skip=137`。
- **未改 LOD 默认**（`max_detail=true, lod_near=2000, lod_far=4000` 原样）：LOD 证据 = 433890（view1→0，outer²<d²→0，inner²>=d²→2 else1）+ 437770 逐 block call set；没有 per-batch 距离阈值；engine 250m-cell merge 不带 lod → `batch.lod` 混 chunk class，**max_detail/lod_far switch 不是 retail 语义**。
- **Gate**：truedefault（state_bridge_grid.yaml + captured-state）→ **P327 numeric PASS：matched 6555/6555, engine_only 0, engine_tris 6555, pair_bad 0, z_exact 15310；P328 PASS 1805/0**；best_envless PASS 仍。回退：true_poly_legacy extra 8；true_sector_legacy extra 1460；best_legacy extra 253；旧 env path PASS。
- 测试：assets 40 passed/1 ignored，engine 216 passed；`cargo build -p nfs4` ok（binary sha 52a1fa04…）。

## 3. s1-gap — Stage1 最后 1 个非采集 gap 关闭（commit `5480360f`→`3500272c`）
- `Racer:0x1E0..0x1E8` 不是一个独立字段，而是 **`car_model_code` 的 NUL 结尾 + 未用容量**：`car_model_code: u8x4` → 新字段类型 **`ascii12`**，范围 0x1DC..0x1E8（12 B），confidence 仍 inferred。
- 证据：sub_444420 44448d..4444c4 读 `RacerInfo.car_id` → 472720 → 逐字节拷到 racer+0x1DC 直到 NUL（无长度常量）；下一独立字段 grid_slot 在 0x1E8 界住 → 12 B；23 个 car 对象有 4 字符 code；6 initialized dumps ×8 racers 0x1DC 文本 == code(...+0x110)；7 dumps 0x1E0..0x1E8 全 0。
- 计数：Racer fields 245（同字段 retype），covered 1352→**1360**/2772 (49.06%)，unknown 1420→**1412**，gaps 34→**33**；all-layout unknown 1467→1459，instance 11528→11464；**剩 44 gap 全 needs_new_capture=true**。
- 改动 9 文件：`crates/nfs4-memory/src/symbols.rs`/`extract.rs` 新 `FieldType::Ascii12` + 测试；python size maps；两个 golden 的 8 racer car_model_code 变字符串；DUMP_COVERAGE / DUMP_UNKNOWN_GAPS 更新。
- checks：quantify exit 0；verify 10/10；95 memory_recon 单测 OK；dump_state --check 两个 golden OK（lead 复跑）；workspace 10625 通过。

## 4. 下一步

1. **阶段 4**：truedefault 现在 numeric PASS（这轮最大的里程碑）；仍 `PARTIAL_NOT_READY` / raw-bit NOT_EXACT（z_exact 15310/19665=77.85%）。剩余工作：
   - default sector 规则仍只对 tick451-equivalent state 启用（其它 camera/track state 安全回退不滤）→ 需要一般化 rollout；
   - per-view index 分离（main/mirror 共用 index buffer，用 union mask）；engine live mirror 不是 retail view1 state；
   - block.objects/global 非 quad 三角形仍没有 block provenance；
   - 可能还需看 raw-bit 剩余差异 (z/rhw) 与 captured-state overlay；
2. 阶段 1：45→44 gap 全 needs_new_capture（需新采集）。
3. 阶段 5 未开始。
4. 清理 `build/tmp/wt_round655_*` 与 target。
