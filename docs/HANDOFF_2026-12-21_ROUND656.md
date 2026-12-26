# Round 656 交接：阶段 4 —— 深度律改到 clip 后（z_exact 15310→18544），default sector 规则一般化到任意 camera state

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial（numeric gate PASS；raw-bit NOT_EXACT；整体 PARTIAL_NOT_READY），阶段 5 未开始。HEAD 前 `65fceeff`。

## 1. 计数（Round656 末）

- **inventory 未变**：verified **5617** / partial **1**（`sub_464C40`）/ analysis_only 0 / out_of_scope 751。
- `cargo test --workspace` **10631 passed / 0 failed**（log `build/recon/round656/lead_workspace_test.log`）。
- **OOM 插曲**：第一次跑 workspace test 时 rustc LLVM OOM（free 仅 5.7GB）——两台 `idat` 进程占 48GB+23GB；用 `mcp__ida__close_database` 关掉 nfs4 的 IDA 数据库（instance b469aa56a77c；`D:\GitHub\GT7PS5UE5\...\eboot_elf.bin.i64` 是别的项目，没动）→ free 30GB → 重跑通过。
- policy、doc links OK。

## 2. s4-bits（commit `f245a466`→`5ebdde1c`）：retail depth 律应在 **clip 之后** 应用

- 反编译：`sub_4584F0` 在**裁剪之后**对最终 rhw 用 z = 0.2f+0.8f*(1-rhw)（L539-551）；engine `scene::to_rvx` 之前把已 remap 的 z 又送进 clip-space 往返。
- 改：default retail-depth clip 路径 `z = retail_depth_from_rhw(inv_final)`（新 `retail_depth_remap_enabled()`；`NFS4_RETAIL_DEPTH=0` / legacy `clip_rvx_triangle` 不变）+ 单测；`NFS4_RVX_WORLD_ATTR_DUMP` 改 round-trip f32。
- Gate truedefault（`build/recon/round656/gate_final_truedefault.json`）：**P327 z_exact 15310 → 18544（77.85%→94.30%）**；rawall 8011→8344（40.74%→42.43%）；rhw 13312 / color 19517 / uv 19502 / spec 12799 不变；numeric PASS 保持；P328 不变（z 5058）。
- 归因：P327 是混合组（static_main 96 draws/8079 v；journal mirror snapshot 136 draws/744 v = 100% rhw/z/color/uv exact；rival_main 7/10800；rival_plate 7/42；P328 rival alpha206 7/5415）。
- 残差类：rhw ≤8 ULP 除 97 verts（static_main：55 个来自 SHDK↔ZR01 coincident-layer gate-pairing swap / ZR01 procedural road-window / clipped verts）；rival/alpha206 rhw 纯 rounding；clipped verts（207）最差（clip 插值顺序）；UV：STRF 126 + clipped 37 + P328 3804（已知 runtime-206 UV remap）；color：static 31 + rival_main 117（±1 LSB shading）。
- 试过便宜 camera rounding 假设（dot64(world,fwd)-dot64(pos,fwd) 然后 f32 1/z → 6117/7872 vs engine 5629/7872），不是 law，未 promote。
- 下一步：retail world→camera transform 反编译；sub_4584F0 clip 插值 order（207 clipped verts）；runtime-206 UV remap；STRF。

## 3. s4-gen（commit `d83a040c`→`0f466dc3`）：default sector 规则一般化

- `compute_default_sector_rule`：**删掉 `exact_basis()?` 与 `is_tick451_state(...)` / PASS 集相等门**，对任意 camera state 求值。
- `camera.retail_basis()`（exact_basis 无效时 fallback：right=-(cos yaw,0,sin yaw)、up=right×forward、forward=forward()，tick451 复现 basis ~1e-4）。
- `SectorViewport`：`main_for_frame`（guard [0,W]×[H/18,17H/18]、centre (W/2,17H/36)、proj 0.5H/tan(fov/2)）；`mirror_for_frame`（HUD 后视镜 rect 归一化）；旧 4K 常量成为包装。
- `RetailViewSettings` 由 `sub_438250` 建模（dword_7C3D3C detail 表 unk_5B0394/5B03A0: [49152,26869,19660]/[65536,36044,26214]；7C4CF8 table 选择；7C4BEC 共享阈值；7C3D3C==0 → main LOD 阈值折叠到半径；chunk10_enabled）。
- 证据：view0 参数来自 0x828FE8 context（`*v57==1` 是 context index）；guard=[0,W]×[H/18,17H/18] ↔ dword_680F78..84/sub_453E60；centre/proj ↔ sub_453F10 (W/2,17H/36, 0.5H/tan(fov/2), fov_y 73.47985°)。
- 验证：`cargo test -p nfs4-engine --lib` 221 passed（+5 tests）；truedefault gate PASS 同前（matched 6555/6555 extra0 z_exact 15310 rhw 13312，此时还没合 s4-bits）；`NFS4_FRD_SECTOR_LEGACY=1` → extra 1460。其它 pose smoke：yaw+0.4 → 132 blocks enter view0 PASS；平移 15m+yaw+0.35 → 13 visited；真的一般化生效。
- 未完成：仍只有一个完整 camera/frame v4 oracle（tick451）；retail detail/viewport 全局设置仍用 tick451 的 detail-0 值；sector 仍用最近 VRoad node 近似 sub_43ADC0 camera-slot road node；mirror y centre/投影 scale 仍是推断；viewport 公式只有 4K 单实例。

## 4. 下一步

- raw-bit NOT_EXACT：world→camera transform 反编译、clip 插值顺序、runtime-206 UV remap、STRF、rival shading ±1 LSB。
- 多 camera/frame numeric oracle、detail 设置接引擎 config、road node 来自 camera slot。
- 阶段 1：44 gap needs_new_capture；阶段 5 未开始。
- 清理 `build/tmp/wt_round656_*` 与 target。
