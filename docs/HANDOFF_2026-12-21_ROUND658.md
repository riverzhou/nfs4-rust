# Round 658 交接：阶段 4 —— rival 变换（per-part affine + :OH）与 live 206 UV 矩阵；P327 raw_all 8604→12430，P328 UV 5415/5415

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial（numeric PASS、raw-bit NOT_EXACT），阶段 5 未开始。HEAD 前 `c6bdd297`。

## 1. 计数与合并后 gate（main 实测）

- inventory 未变：verified **5617** / partial **1**（`sub_464C40`）/ out_of_scope 751。
- `cargo test --workspace` **10638 passed / 0 failed**；`cargo build -p nfs4` ok；policy、doc links OK。
- **truedefault numeric gate**（`build/recon/round658/lead_gate_truedefault.json`）：P327/P328 **PASS**（failed_checks []），matched 6555/6555 与 1805/1805，engine_only 0，v4_only 0，pair_bad 0，coverage 1.0；整体仍 `PARTIAL_NOT_READY`、raw-bit `NOT_EXACT`。
- P327（R657 → R658）：**rhw_exact 14820→18719**（75.3%→95.2%）、**z_exact 18633→19548**（94.8%→99.4%）、**raw_all_exact 8604→12430**（43.75%→63.2%）；color 19517、uv 19524 不变；P328：**uv_affine_exact 1611→5415（100%）**、**raw_all_exact 1389→3693**；rhw 3693、z 5058 不变。
- 合并冲突：uv206 的 lib.rs 与 rival 的 5 处同区（`Rival` 字段/构造/overlay 赋值）——**additive：两边都保留**（`part_origins/fce_positions/oh_flags/captured_origin/captured_oh_turn` + `debug_centre`；overlay 同时设 `captured_origin` 与 `debug_centre`）。

## 2. s4-rival（commit `937e2aa8`→`dfba9db2`）：rival 的 retail 变换

- **反编译更正 Round657**：461950 不是 rival main（它查 part 名为 tail/main/body 近 copter.c；idx stride 12 不是 28）。真正路径 **sub_50DD60 → 4F0E00（多数 part）/ 4F1120（:OD/:OH）→ 454100**。
- a3 = FCE header partCoords `+0x120+12*part`（sub_4EDAE0 用 model+0xe28 名表查）；a5=racer+0x34 9 f32；a6=racer+8 origin；a7/a8=view+0x44/+0x38；q=两段 x87 dot（每段后 f32 store）；C=a5*a7 经 54B9E0（元素顺序 ((A0B0+A1B1)+A2B2)）；454100 之后 ((x*C0+y*C3)+z*C6)+q。
- **:OH**：a4=Ry(turns=racer+0x988) 经 546CB0，angle*0x401921fb2c756daf（6.283184714，不是 exact TAU），矩阵 [c,0,-s; 0,1,0; s,0,c]；4F1120 先 4F04A0 旋转 src 再 454100 用 C=a5*a7。captured racer+0x988 = [+0.05,-0.06,+0.05,-0.06,+0.05,-0.06,+0.05,0]；其余 wheel/other a4 矩阵在 captured state 为 identity。
- 改：`projection.rs` 新 `mat3_mul_54b9e0` / `rival_part_view` / `rival_camera_space` / `rival_oh_rotation` / `rival_rotate_src`；`RetailView::matrix9` + `project_camera_rvx`；`build_rival_mesh` 带 per-vertex partCoords/raw FCE vertex/:OH flag；`Rival` 加 captured_origin/captured_oh_turn（main.rs 读 raw_ad4+0x988）；默认 on，回退 `NFS4_RETAIL_RIVAL=0`。
- 单 agent gate（同 binary A/B）：P327 rhw **14820→18719**（+3899，rival_main 6901→10800/10800 100%）、z 18633→19548（rival_main z 9885→10800）、rawall 8604→12430；color 19517 不变。**rival_main 只剩 117 个 color ±1 LSB**。static_main 7175、rival_plate 不变、P328 不变。回退 = R657 数值。
- 剩余 P327 rhw 未 exact 946（static_main 904 + plate 42）。

## 3. s4-uv206（commit `abf240bb`→`c9f509b8`）：live (a5·G) 206 UV 矩阵

- 反编译更正 Round657：4F0E00 alt 分支乘 a5 的是 **a4**（rival 车体调用点 ebx=0 → identity），不是 a8；a2 没参与运算（x87 leftover，+a2 是 Hex-Rays 误读）；生效的 G 是 50D6F0 用 **camera−racer** 写入的 0x5BD018（5 份 full dump 0x5BD018 逐位相等）；50CC00 写的那份被覆盖；Round378 的 7 静态矩阵是 tick451/452 状态，不是 pairfinal tick559。
- 新 `rival_206_live_normal_matrix()`：E=(a5·G)^T（a5=racer 朝向基 R,U,F 三行；G=Ry⁻¹(yaw)·Rx⁻¹(pitch) 方向 camera−racer，turns 6.283184714；yaw=atan2(dx,dz)/2π−0.5，pitch=atan2(√(dx²+dz²),dy)/2π−0.25）；i=M^T n（54BB10 列点积），再用 4F09D0 抛物线。rival 206 pass 每顶点用 live UV 替换 mesh206 静态 UV。回退 `NFS4_RIVAL_206_LIVE_UV=0`。Rival 加 debug_centre（captured overlay 的 racer 中心）。
- Gate：P328 **uv_affine_exact 1611→5415（100%）**，uv abs mean 5.32e-4→3.2e-8，max 4.04e-3→1.19e-7；raw_all_exact 1389→3693（=rhw_exact）；color/rhw/z 不变；P327 不变。回退 env=0 回 1611。
- 测试 227 passed（+ 新 `rival_206_live_matrix_matches_tick451_state`）。

## 4. s4-clip2（无 commit，分析）`sub_456C00` 另一套 screen-space clipper

- 456C00 是完整 screen-space clipper（中间量 [x,y,rhw,u*rhw,v*rhw,A,R,G,B] 9 f32、单 rhw 槽、depth 面 recip=1/(cur.rhw-next.rhw) / t=(cur.rhw-1)*recip、x/y 面直接除、插值差**不先存 f32**、颜色 f32 后 fistp、u=uh/rhw、spec=0、z=0.2+0.8*(1-rhw)）。
- 调度：flags&0x20 → 455870/456000→4584F0；否则任一 +20 clip byte ≠0 → 454CD0/454E60→456C00；全 0 → inline depth law。tick451 帧内 `454CD0` 0 次（首次 tick7073–7075 view1）；`456C00` 本帧只在其它 caller。
- 实验：33 source polygon（207 clipped 实例/135 唯一顶点）两 clipper 模拟只差 4 顶点；替换成 456C00 候选重跑 gate：rhw 14820→14820、z 18633→18633、color 19517→19518(+1)、uv 19524、raw 8604 均几乎不变 → **456C00 解释不了 clipped rhw/z 残差**（仍由 pre-clip 输入精度主导）→ 不改代码。

## 5. 下一步

- P327 剩余 rhw 946（static_main 904 + plate 42）；static_main/ZR01 procedural 755；rival color ±1 LSB 117；rival plate corner path；P328 rhw 3693→? z 5058→?（rival alpha206）。
- 多 camera/frame oracle；detail 设置接 config；road node 来自 camera slot；x87 precision control word。
- 阶段 1 44 gap needs_new_capture；阶段 5 未开始。
- 清理 `build/tmp/wt_round658_*` 与 target。
