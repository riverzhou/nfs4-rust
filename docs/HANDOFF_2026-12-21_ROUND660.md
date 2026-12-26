# Round 660 交接：阶段 4 —— STRF UV 表修正（+126 uv / +18 color）、XObj kind-2 billboard 零售变换（rhw +62）；P327 到 raw-bit PASS 还差 spec

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial（P327 raw-bit NOT_EXACT；P328 raw-bit PASS），阶段 5 未开始。HEAD 前 `99d4a5a0`。

## 1. 计数与合并后 gate（main 实测）

- inventory 未变：verified **5617** / partial **1**（`sub_464C40`）/ out_of_scope 751。
- `cargo test --workspace` **10646 passed / 0 failed**；`cargo build -p nfs4` ok；policy、doc links OK。
- **truedefault numeric gate PASS**（`build/recon/round660/lead_gate_truedefault.json`；matched 6555/6555, engine_only 0, coverage 1.0）；overall `stage4_v4_gate PARTIAL_NOT_READY`。
- P327：**rhw_exact 19502→19564**、**uv_affine_exact 19533→19659**、**color_exact 19634→19652**、**raw_all_exact 12691→12713**；z 19639 不变；**spec_exact 12799**（6866 miss，未动）。
- P328：5415/5415 全 exact（raw-bit PASS）不变。
- 合并：s4-uv2 与 s4-rem 都改 track.rs（不同区域）→ cherry-pick 都 clean；uv2→`411c9357`、rem→`21907042`。

## 2. s4-uv2（commit `e15e3b0c`→`411c9357`）：STRF 不是 sign-card

- 归因：STRF = batch 624 `tr:136`（tex_handle 137）126 verts / 42 tris / 21 quads，来自 HILLS TR.FRD **block 4/5/6 chunk7 raw texture 132**（raw>=128→content 136）。block4:8 quads、5:3、6:10（14 raw STRF polys 中 block6 poly 13/16/40/43 未发）；texflags=0、animflags=0、unclipped。
- UV 根因：`emit_polygon` 的 `if tex_name.starts_with("STR")` sign-card 分支抓到了 STRF，套了 sign 表 [(0,1),(1,1),(1,0),(0,0)]。Retail 用 `frd_static_local_uv(texflags=0)` 表 0x00 [(1,0),(0,0),(0,1),(1,1)] + 重复顶点 index weld 到首次出现。反编译 sub_434690：v23=poly.texflags&0x1FC；8 floats 从 off_5B036C（0x5AEF6C，前 8 f32 = (0,0),(1,0),(1,1),(0,1) 在 (n1,n0,n3,n2) 顺序）= table 0x00；anim offset 仅 animflags!=0 && texflags&0x20（STRF 全 0）→ 无 scale/rotation。验证 84 corner/126 verts 与 journal UV 126/126 一致（之前 0/126）。
- color 18 根因：`smooth_terrain_normals`（Round323 启发）把同 1/8m 位置 normal.y≥0.55 的颜色平均；STRF 的 p0==p1 或同位置不同 index 命中 face_normal [0,1,0] fallback → 平均出 engine 的 0xff464b87 / 0xff4d5697。Journal color == raw FRD shading 126/126（之前 108/126）。
- 改：`is_sign_card_texture` 排除 STRF（STR1/2/3 不变）；新 `TrackVertex.smooth_shading`（STRF false）；三处 smooth_terrain_normals 循环跳过。回退 `NFS4_STRF_FIX=0`。
- Gate：P327 uv 19533→**19659**（+126）、color 19634→**19652**（+18）、rawall 12691→12713（+22；STRF spec 22/126 才 exact，而 spec 语义忽略（flags 36 bit3 clear））；rhw 19502/z 19639 不变。回退复现 R659 数。
- 测试：assets 43 (1 ignored)、engine 233。

## 3. s4-rem（commit `5bf1a556`→`21907042`）：XObj type-2 billboard 零售变换

- 反编译：TRF1/TRF2/LMP1/LMP4 的 63 个 rhw miss 来自 XObjChunk-2 kind-2 零售 billboard 路径 `sub_436A20` type 2 → `sub_547250`/`5471C0/1E0` → `546CB0` → `54B9E0` → `53A0A0`。对**原始 FRD local 顶点**按每帧 `atan2(dx,dz)` Y 旋转，再乘 view 旋转 + `f32(obj.position − camera)` 平移后 camera-space 投影（不是旧 `Billboard::position` half_w/half_h 卡片公式）。`sub_434C20` 记录顺序 [v1,v0,v3,v2]（TRF journal→raw [2,3,1,0]）。
- 改：`BillboardVertex`/`Billboard` 加 `retail_local`/`retail_origin`（仅 TRF/LMP 填）；`RetailView::retail_billboard_camera_space()` 按 x87 顺序；`transform_into_retail` 对带 retail 数据的 billboard 走 `project_camera_rvx`。回退 `NFS4_RETAIL_BILLBOARD=0`。新单测 `retail_billboard_camera_space_matches_sub_53a0a0`。
- Gate：**P327 rhw_exact 19502→19564（+62）**；z 19639（不变）、color/uv/rawall 当时不变；P328 不变。
- **剩余 101 rhw miss（全 static_main）**：84 个 clip 边界顶点（x0 40、x1 23、ybot 16、ytop 5；OVR1 38、OVR4 10、SHDD 10、GRB1 7、GRC1 7、ZR01 8、TRB2 3、TRF2 1）+ 17 内部（ZR01↔SHDK gate 换对 12、SNGP 4、SSMX 1）。用 worldattr 重建 pre-clip 后 Python 重放 4584F0 与 engine trace 逐位一致（OVR1 144/144）但对 v4 仅 11/144 → 差异在 pre-clip x/y 的 1–2 ULP 表示/换算层，需要零售 pre-clip 原始 x 才能定案。
- **关键提醒**：`raw_bit_exact_status` 要求 `rawall == nv`，而 rawall 判据含 **spec**；当前 spec_exact 仅 12799（6866 miss；修好的 TRF/LMP 顶点 spec 仍不对，如 TRF1 0/42）。**P327 要 raw-bit PASS 必须先解决 spec（6866）**。
- 测试：engine 234、assets 41 (1 ignored)。

## 4. 下一步

1. **spec 6866 miss**：这现在是 P327 raw-bit PASS 的主要障碍（gate 的 `rawall` 含 spec；`spec_semantics` 说 flags bit3 clear 时忽略，但 raw_bit_exact_status 仍按 rawall 算）。
2. 余 101 rhw（84 clip 边界 pre-clip x/y 1–2 ULP；17 内部）；color 13（ZR01 6 + SHDK 6 + SHDD 1）；uv 6（STR1 clipped）。
3. 多 camera/frame 复核（tick453/459… 有 v4 buffers，无 meta 需想办法）；detail 设置接 config；阶段 1 44 gap needs_new_capture；阶段 5 未开始。
4. 清理 `build/tmp/wt_round660_*` 与 target。
