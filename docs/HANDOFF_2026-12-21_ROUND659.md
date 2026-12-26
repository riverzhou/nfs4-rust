# Round 659 交接：阶段 4 —— **P328 raw-bit PASS（5415/5415）**；rival color/plate、HILLS ZR01 = FRD chunk4 raw-147 几何 → P327 rhw 19502 / z 19639

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial（P327 raw-bit NOT_EXACT；P328 raw-bit PASS），阶段 5 未开始。HEAD 前 `be39e8f1`。

## 1. 计数与合并后 gate（main 实测）

- inventory 未变：verified **5617** / partial **1**（`sub_464C40`）/ out_of_scope 751。
- `cargo test --workspace` **10643 passed / 0 failed**；`cargo build -p nfs4` ok；policy、doc links OK。
- **truedefault numeric gate**（`build/recon/round659/lead_gate_truedefault.json`）：P327/P328 numeric **PASS**；matched 6555/6555、1805/1805；engine_only 0、v4_only 0、pair_bad 0、coverage 1.0。
- **P328 → raw_bit_exact_status PASS（5415/5415，rhw/z/color/uv/spec 全 exact）**。
- **P327**（R658→R659）：**rhw_exact 18719→19502（99.17%）**、**z_exact 19548→19639（99.87%）**、**color_exact 19517→19634（99.84%）**、uv 19524→19533、**raw_all_exact 12430→12691（64.54%）**。overall 仍 `stage4_v4_gate PARTIAL_NOT_READY`。
- 合并：三个 commit 均 clean cherry-pick（p328 改 lib.rs；color 改 fce.rs/lib.rs/retail_runtime_layers.rs；static 改 track.rs/lib.rs）。gate 工件 `lead_*` 在上目录。

## 2. s4-p328（commit `72390724`→`d6cc005d`）：P328 alpha206 走 retail 变换

- P328 = 7-draw rival alpha206 pass（texture 280 / runtime:206, 128², flags 36, blend 2；verts 813/870/597/834/777/633/891 = 5415；tris 1805）→ lib.rs `rvx206` 用 `mesh206` = rival FCE mesh 的过滤 clone（同顶点/位置，只 UV/color 替换）。
- Round658 把 main rvx 循环换成 `retail_rival_ctx`，但 rvx206 循环还在旧分支（Round480 f64 capture-projection 近似 / f32 glam VP*model*v）→ 不曾调 4F0E00/4F1120→454100 → 残差 ±1 ULP。验证：修后 trace 的 1805 P328 三角形、5415 (rhw,z) 对全部也出现在 P327 trace。
- 修（lib.rs +27/−2）：rvx206 循环若同 `retail_rival_ctx` 存在 → 用主 pass 的 retail 路径（fce_positions[vi]（:OH 先 rival_rotate_src(rival_oh_rotation(turn))）、rival_part_view、rival_camera_space、view.project_camera_rvx）。非 retail fallback 保留 f64 分支。回退 `NFS4_RETAIL_RIVAL=0`。
- Gate：P328 rhw 3693→**5415**、z 5058→**5415**、rawall 3693→**5415**；P327 不变。

## 3. s4-color（commit `c2f4dc1d`→`75b8a526`）：rival shading 精确 ramp + plate 路径

- rival_main color 117 全修：零售不是 round(a+b·dot) f64 拟合。**sub_4F0370** 从 packed paint 得整数 ramp（R/G amb=C/3，B amb=C>>1，max=min(2C,255)，diff=max−amb）；**sub_4F0860/4F0580** 用 captured racer basis (a5) 转 normal（:OH 先乘 a4 Y rotation）；**sub_5470E0** 点 sun 0x5BCFCC，**fistp round-nearest-even(dot*65536)** 再 `amb+((t*diff)>>16)` clamp。sun bits 0xbf15495a/0x3f4f1bbd/0x3d96dfa9；packed paint 表 RIVAL_SHADE_COLOR。
- rival_plate：**sub_507900** 角点 = FCE :LICENSE dummy（header+92+12k，names 2600+64k；x±0.3 符号由 cz 定，y±0.05 EURO/0.08）→ **sub_54BB90**（矩阵积先 f32，再加 racer origin 再 f32）→ **sub_454100**(view)。新增 dummy_names 解析、license_dummy、rival_plate_local_corners、rival_plate_world。非 captured 仍 RIVAL_PLATE_CORNERS + 旧路径。
- Gate：P327 color 19517→**19634**，rhw 18719→18761，z 19548→19579，rawall 12430→12557（此时未合 static）；**rival_main 10800/10800 全字段 exact**、rival_plate rhw 0→42/42、z 11→42/42、all 0→10（spec 10）。P328 未动（被 p328 另修）。
- 测试：engine 233、assets 40+1 ignored。

## 4. s4-static（commit `ad33aae0`→`737fdbf3`）：HILLS ZR01 = FRD chunk4 raw-147 道路网格

- before 分类（static_main 8079 v）：rhw 7175 / z 7993 / color 8048 / uv 7938 / rawall 1129；rhw 未 exact 904 中 **ZR01 755（83.5%）**，其余 149（OVR1 38、TRF1 20、LMP4 16、LMP1 14、TRF2 13、OVR4 10、SHDD 10、GRB1 7、GRC1 7、SHDK 6、SNGP 4、TRB2 3、SSMX 1）。
- 用同一 run 的 worldattr f32 重放 RetailView affine 与 trace x/y/rhw **945/945** 逐位相等 → 投影公式无误；反投影 `world_v4−world_engine_ribbon` mean 3.85e-5 m/max 8.8e-5 → 问题在 **VRoad 重采样几何**。
- **真因**：HILLS TR.FRD **chunk4 raw texture147**（content FSH151 ZR01）才是零售 ZR01：本帧 sector 选中的 3 个 FRD batch（836/839/840）= 160 quad/320 tris/960 indices = v4 ZR01 的 320 tris；直接投影其顶点，v4 未裁 938 顶点的 rhw 逐位相等 **780**（procedural ribbon 只有 202）。
- 改：track.rs 在 HILLS pairfinal（hills_frd_road_geom）不再 skip raw texture147；lib.rs `add_road_surface` 不生成 procedural ribbon，`road_window_enabled` 同时关掉 80-quad window 改写。作用域 HILLS pairfinal（1087 VRoad + ref0 判据）；回退 `NFS4_ROAD_FRD_GEOM=0`。
- Gate（单独）：rhw 18719→**19460**、z 19548→**19608**、uv 19524→19533、rawall 12430→12564；ZR01 after rhw 943/957、z 948、color 951、uv 957；剩 14 rhw miss（6 gate 换对 + 8 个 1–4 ULP）。
- 测试：engine 229、assets 41 (1 ignored)。

## 5. 下一步

- P327 只剩极少：rhw 19502/19665（−163）；z 19639；color 19634；uv 19533。残差：非 ZR01 billboard/overlay rhw 149→~? 1–2 ULP、STRF uv 126/color 18、SHDK↔ZR01 gate 换对 6。
- overall PARTIAL_NOT_READY：P327 raw-bit NOT_EXACT 未完；还有多 camera/frame 复核（sector 与 360m window）、detail 设置接 config、road node 来源等。
- 阶段 1 44 gap needs_new_capture；阶段 5 未开始。
- 清理 `build/tmp/wt_round659_*` 与 target。
