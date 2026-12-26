# Round 653 交接：转向阶段 4 —— promote retail depth（bit-exact 新法）+ HILLS ZR01 road window 默认；sector 规则研究（无默认翻转）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。HEAD 前 `3a92b02e`。

## 1. 计数（Round653 末）

- **inventory 未变**：verified **5617** / partial **1**（`sub_464C40`）/ analysis_only 0 / out_of_scope 751（总 6369）。
- `cargo test --workspace` **10620 passed / 0 failed**（log `build/recon/round653/lead_workspace_test.log`）；policy、doc links OK。

## 2. 本轮：阶段 4 promote（3 子代）

### 2.1 s4-depth — **NFS4_RETAIL_DEPTH 默认开启**（commit `c4dbf32e`，cherry-pick 后 `c4dbf32e`）
- **反编译依据**：`00456C00_sub_456C00.c:627-644` → `z = flt_5B0830*(1-rhw) + flt_5B0834`；`00511120_sub_511120.c`：view 0 且 mirror active → 0.8/0.2；view1 → 0.2/0。
- **精确式 `0.8f*(1-rhw)+0.2f`（先乘后加 f32）**；对 22,356 个 pairfinal scene 顶点 **22,356/22,356 bit exact**（旧 debug `1-0.8*rhw` 只有 17,821；旧 engine f64 式 17,855）。
- 改动：`thrash.rs::from_clip` 默认用新 helper（`NFS4_RETAIL_DEPTH=0/false/off` 回退旧 ndc.z）；projection.rs helper 精确式 + 测试；scene.rs 远平面测试改 `rvx_raw`。
- 测试 231 passed（加 `NFS4_RETAIL_DEPTH=0` 也 231）；`cargo build -p nfs4` ok；dev binary 6m17s。
- Gate：best-debug env（depth env 去掉）→ P327 numeric **PASS** matched 6555/6555 extra0 cov1.0；**z_exact 14482→15310**（旧 best）、z_mean 6.56e-8；真 default 仍 extra1821（与深度无关），阶段4仍 partial。
- 遗留：`sub_511120(view0)` 在 `sub_510DF0()==0` 时是 (bias=0,slope=1.0)；本轮默认固定为 pairfinal/countdown 实测的 mirror-active main law，未做运行时谓词/view 切换。

### 2.2 s4-road — **HILLS 的 ZR01 road visible window 默认开启**（commit `85a70cab`）
- `road_visible_window_enabled(value, hills_verified)`：env 未设时仅 **is_hills_pairfinal_vroad** 的 HILLS 默认开窗（其他 track 保持 full-loop）；`=1/true` 任意 track opt-in；`=0/false` 回退。
- 证据：R308 journal 80quads/360m + R536 逐 source −361 仅 HILLS 有证据（**不是 decompile-verified**，仍 partial 口径）。gate（R590 best env 去掉 ROAD_VISIBLE_WINDOW）：P327 **PASS** 6555/6555 extra0 cov1.0；`=0` 回退 → extra 361。测试 209 passed。
- 反编译核查：IDA/decompiled 没找到读 VRoad 生成 ZR01 ribbon 的函数 → 窗口规则仍是 journal 数值测量 + gate 证据。

### 2.3 s4-sector — 规则研究，**无默认翻转**（commit `6a587038`）
- `block133.nbdData[300]` = 静态 TR.FRD 数据（block-header+180，300×{i16 block,i16 lod}），loader 4327B0 bulk-copy；pairfinal 运行态该 1200B == FRD 字节，lod 全 −1。
- union {0..7,130..135} = tick451 两视图 435280 bbox gate PASS 集合的并（{0..7,133..135} ∪ {130..133}），不是常量零售规则（128/129 两视图都 bbox reject）。
- **layer matrix 可由反编译规则 14/14 复现**：v51=nbdData high16 → v50∈{0,2,4} → 437770 chunks {v50,v50+1,7,8,9,10} +6 if v50==4。
- 代码：`frd.rs` 解析 `Block::neighbours`（BlockNeighbour{u16 block,i16 lod}）；新 `crates/nfs4-engine/src/sector.rs` pure fns（distance_lod/static_layer_pair/block_lod/static_chunk_call_mask）+3 tests（tick451 14/14）；`lib.rs` `pub mod sector`；`docs/ASSET_FORMATS_STATUS.md`。env 回退未动、默认渲染不变。
- 若把 16 个 nbdData 候选（含 128/129，无 bbox）当 VISIBLE_SET 跑 best-debug gate：P327 numeric PASS 6555/6555（但这不是默认化；缺当前 sector state 4338F0/43ADC0、435280 bbox port、mirror 共用 main scene 等，硬编码 union 会冻结 tick451 结果）。
- 测试：`cargo test -p nfs4-engine -p nfs4-assets --lib` 251 passed/1 ignored。

## 3. 本轮合并
- cherry-pick：`6a587038`（sector，无冲突）、`85a70cab`（road）、`c4dbf32e`（depth）——三者文件不重叠（sector: frd.rs/sector.rs/lib.rs；road: lib.rs；depth: thrash.rs/projection.rs/scene.rs）。
- 合并后 `cargo test --workspace` 10620 passed / 0 failed。

## 4. 下一步（阶段 4）
- **真 default extra 1821**：来自 sector/layer 几何（默认未 promote）+ captured-state 差异；depth 与 road(HILLS) 已默认。
- sector 规则：需要实现当前 sector state（4338F0/43ADC0 road_node）、435280 bbox gate 的 runtime port、mirror 的 per-view PASS 集、per-block LOD chunk 调用集合（现在默认 chunk_filter skip 0/2/6）。
- captured-state overlay（v6d_state_overlay.json 等）仍是 debug oracle，不是可默认的算法。
- 阶段 1：45 gap（44 需新采集）仍待做。阶段 5 未开始。
- 清理 `build/tmp/wt_round653_*` 与 target。
