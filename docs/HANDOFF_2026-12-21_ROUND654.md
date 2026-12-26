# Round 654 交接：阶段 4 —— retail sector 规则接默认（sub_435280 bbox gate）+ 逐块 LOD/chunk 层；**真 default extra 1821 → 8**

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。HEAD 前 `81341377`。

## 1. 计数（Round654 末）

- **inventory 未变**：verified **5617** / partial **1**（`sub_464C40`）/ analysis_only 0 / out_of_scope 751。
- `cargo test --workspace` **10623 passed / 0 failed**（log `build/recon/round654/lead_workspace_test.log`）；policy、doc links OK。

## 2. 本轮：s4-sector2（1 子代，阶段 4 sector 默认化）

commit **`b6f89e46`**（cherry-pick 后 `ab02d4e8`），worktree `build/tmp/wt_round654_sector`。
- `sector.rs`：**`sub_435280` bbox gate runtime port**（Round592 verified model 原式：half-plane early accept → depth accept → 4 角 clip code AND）；`retail_main_view`（500 半径、500/500 LOD 阈值、guard [0,3840]×[120,2040]）；`retail_mirror_view`（basis (-right,up,-forward)、半径 100、LOD 40/80 强制 0、guard [1380,2245]×[14,311]）；`evaluate_sector_rule` → view0/view1 PASS 集 + 每块 union chunk call mask。
- `frd.rs`/`track.rs`：解析 block header **+132 `ptBounding`**（`Block::pt_bounding`）；`TrackAssets.block_sector` 带 centre/pt_bounding/neighbours 到 engine（HILLS 16 候选 bbox 与 R592 dump fixture 16/16 f32 相等）。
- `lib.rs` 默认路径：`compute_default_sector_rule` 从 camera pose + nearest VRoad（1065 → sector 133）+ block133 nbdData 求规则；**只当 state == 已验 tick451 fixture 且两视图 PASS 集 == R561 捕获集合**时启用，否则退回不滤。应用于 static FRD quad 的 block skip + per-block chunk call set、kind4 object quad 的 block gate、object-billboard batch 的 deny/restore（`Batch.object_block_idx` 进 merge）。
- env 回退：旧 `NFS4_FRD_SECTOR_VISIBLE_SET` / `NFS4_FRD_SECTOR_LAYER_MASK` 仍可覆盖；新 `NFS4_FRD_SECTOR_LEGACY=1`（或 `NFS4_FRD_QUAD_CULL_LEGACY=1`）关闭默认规则。
- 数值证据：view0 PASS {0..7,133,134,135}；view1 PASS {130..133}；128/129 两视图拒；16 候选 union mask × nonempty sz **14/14 == R566 matrix**；view1 descriptor 与 Round596 tick320 view1 blob 逐 f32 相等。
- 测试：`cargo test -p nfs4-engine -p nfs4-assets --lib` → assets 40 passed/1 ignored，engine 215 passed；`cargo build -p nfs4` ok。

## 3. Gate 结果（960×540, frames=2, numeric）

| case | P327 matched/extra | P327 | P328 |
|---|---:|---|---|
| **best_envless**（best_diagnostic + R590 env，去掉两个 sector env） | **6555 / 0** | **PASS** | PASS |
| **truedefault**（state_bridge_grid + captured-state） | 6555 / **8**（R653 是 1821） | FAIL（仅 engine_only/pair_bad） | PASS |
| best_legacy（`NFS4_FRD_SECTOR_LEGACY=1`） | 6555 / 253 | FAIL | PASS |
| 旧 env 回归（union + layer mask） | 6555 / 0 | PASS | PASS |

- 真 default 剩 8 个 extra 已归因：同 env 换 `best_diagnostic.yaml`（只差 `max_detail:false, lod_near:100, lod_far:300`）→ PASS extra0；即 8 个来自 `state_bridge_grid` 默认 `max_detail/lod_far` 的 chunk2/4 距离切换，不是 sector。
- 整体仍 `stage4_v4_gate PARTIAL_NOT_READY`、raw-bit NOT_EXACT 未变。

## 4. 未完成 / 下一步

- 默认 sector 规则**只对 tick451 等价 state 启用**（其它 state 安全回退不滤）；未做一般 rollout。
- 未做 per-view index 分离（main/mirror 共用 index buffer，用两 union mask）；engine live mirror 相机不是 retail view1 state。
- `sub_43C150` scale 固定 1.0、chunk10 固定 enabled（tick451 值，被 state gate 限定）。
- 下一步：剩余 8 extra ↔ 默认 max_detail/lod 的距离 LOD 规则（chunk2/4）；captured-state overlay（v6d）仍是 oracle；per-view 分离；阶段 1 45 gap 未动；阶段 5 未开始。
- 清理 `build/tmp/wt_round654_sector` 与 target。
