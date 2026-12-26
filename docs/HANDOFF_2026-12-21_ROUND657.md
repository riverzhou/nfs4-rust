# Round 657 交接：阶段 4 raw-bit 残差三路并进 —— retail view 仿射（rhw 13312→14820）、screen-space clipper（sub_4584F0）、206-UV 归因

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial（numeric gate PASS、raw-bit NOT_EXACT），阶段 5 未开始。HEAD 前 `f972b37a`。

## 1. 计数与 gate（Round657 末，main 合并后实测）

- inventory 未变：verified **5617** / partial **1**（`sub_464C40`）/ out_of_scope 751。
- `cargo test --workspace` **10635 passed / 0 failed**；`cargo build -p nfs4` ok；policy、doc links OK。
- **truedefault numeric gate（960×540, frames=2）**：P327 **PASS**（failed_checks []）matched 6555/6555, engine_only 0, v4_only 0, pair_bad 0, coverage 1.0；P328 PASS 1805/1805；overall `PARTIAL_NOT_READY`、raw-bit `NOT_EXACT`（同 Round656）。
- P327 对比（round656 → round657 合并后）：**z_exact 18544→18633**、**rhw_exact 13312→14820**、uv_affine_exact 19502→**19524**、color 19517 不变、**raw_bit_all_exact 8344→8604**（42.43%→43.75%）；P328 全不变。
- 合并后 gate 实测产物：`build/recon/round657/lead_gate_truedefault.json`、`lead_actual_truedefault.bin`、`lead_env_truedefault.json`、`lead_run_truedefault.log`、`lead_build_nfs4.log`、`lead_workspace_test.log`。

## 2. s4-world（commit `fd365e48`→`be00eeeb`）：retail sub_454100 world→camera 仿射

- 反编译：`437770` 0x437a12..1b 调 `sub_454100(count, src, view+0x38, view+0x44, out)`；`out_i = f32(((p.x*M[i] + p.y*M[3+i]) + p.z*M[6+i]) + t[i])`，**x87 80-bit（64-bit mantissa）左到右累加、最后单次 f32 store**；`z==1.0f→0x37800080`；`rhw=f32(1.0_ext/z)`；`x=f32((h*rhw)*x'+cx)`（h*rhw 在 x87），y 同；cx=W/2, cy=17H/36。
- `M=view ctx 0x828FE8+0x44` = transpose(basis)；`t=+0x38` = **`f32(-dot64(position, basis_i))`**（sub_43C1C0 在 x87 double 算完存 f32）。旧引擎是 glam f32 `vp=T*S*P*V` 链（每步 f32 舍入、平移并入矩阵 row3）→ 缺“先存 f32 的 t”。
- 改：`projection.rs` 新 `retail_view_affine_enabled()`（`NFS4_RETAIL_VIEW_AFFINE=0` 回退）+ `RetailView`（from_camera / camera_space double 仿射 / project_rvx 454100 tail）+ 单测（v4 rhw 样本 bits）；`scene.rs::transform_into_retail`；`lib.rs` 主场景 x-flip 主视图走 retail 路径；其它（mirror/rival/plate/sky/HUD）不变。
- 单 agent 结果：rhw 13312→14798（+1486，全部 static_main 5667→7153/8079=88.54%）；z 18544→18629；rawall 8344→8582。rival 组合矩阵假设 6816/10800 < 6901 未 promote。
- 其它路径：sub_53A0A0 是 f32-dot+f32-t 对象路径；rival 是 sub_461950→4F0E00→454100（组合矩阵 sub_54B9E0 x87）。

## 3. s4-clip（commit `0370db89`→`9e4323e0`）：sub_4584F0 screen-space clipper

- 默认 retail-order clipper 由 “Rvx→clip-space 重建→裁剪→除回” 改为 `sub_4584F0` 真正的 **screen-space** 实现（`clip_rvx_triangle_retail_screen`；NFS4_RETAIL_DEPTH=0 / NFS4_CLIP_LEGACY_ORDER=1 回退旧路径）。
- 反编译确认差异：t=(cur.axis-limit)/(cur.axis-next.axis) 直接 screen x/y/rhw；new=cur-(cur-next)*t（差先 f32，乘积/相减 x87，末次 fstp f32）；**UV 入口乘 rhw、出口乘 1/rhw**（perspective-correct）；near-plane 的 t clamp **只用于颜色**；颜色逐字节 `cur - round_even((cur-next)*t)`（x87 fistp）；每走过 4584F0 的顶点 `specular=0`；z 按最终 z_slot 套深度律；`sub_453FB0` flag（rhw<0||>=1 near 外侧；x∈[0,w], y∈[h/18,17h/18]）；全-inside 三角形逐 bit 原样返回。
- 3 个旧 retail-order 单测输入 w=1→w=2（rhw=1.0 属 near 外侧）。
- 单 agent 结果：rhw 13312→13320、z 18544→18542、uv 19502→19499、rawall 8344→8353；clipped 207 槽 rhw 38→47（变差？口径）/z 146→144/uv 187→184/all 36→45。
- **归因**：clipped 残差主要来自 **pre-clip 输入 rhw 本身不精确**（static_main 5675/8079）；33 个 clip 多边形里仅 1 个原始顶点 rhw 全 exact（它 4 顶点全 exact）；其余 32 个端点 rhw 1–8 ULP 误差，与 clipped ULP 分布一致 → 源值精度到位后新 clipper 逐 bit 对齐。未闭环：x87 precision control word 未抓（按 MSVC 默认 53-bit 仿真）；`sub_454CD0→456C00` 路径未动。

## 4. s4-uv（commit `32741e3a`→`e7e76ff2`，注释/文档 only）：P328 3804 UV 残差归因

- 旧注释 “runtime-206 UV remap UNKNOWN / uses main UVs” 过期：引擎实际用 Round378 `sub_4F09D0` 抛物线 `i=M·n_fce, v7=1/sqrt((|i.z|+1)*2)*0.707106, uv=i.xy*v7+0.5`。逐 draw 验证 5415/5415 == parabola(RIVAL_206_NORMAL_MATRICES[ri]·当前模型法线)，ri=6-d（rivals 逆序）；矩阵下标唯一。
- **残差根因**：7 个固定槽矩阵是对 pairfinal journal 帧（旧 RIVAL_CARS 模型）拟合的，captured tick451 换过模型（BMW5,FF50,LDIA,P911,FM50,P911,LDIA）只有 slot2/3 与旧模型相同（恰好 draw3/4 UV exact 1611）；其余 5 槽 3804 全 miss 1e-6（draw0 1.47e-5 … draw6 2.60e-3）。
- 反编译 4F0E00：a9!=0 时先 `sub_54B9E0(v19=a8*a5, dword_5BD018)` 得 (a8·a5)·G 再进 4F09D0；G=5BD018 来自 4F02B0(R_y⁻¹(yaw)·R_x⁻¹(pitch))；a8/a7=context+14f/+17f view 矩阵，a5=sub_50A3B0；是 live 量。实测“按 captured 模型换旧槽矩阵”反而恶化 60× → 矩阵是 pose/slot 不是 model 查表。
- 未闭合：需把 206 UV 从加载时静态矩阵改成 draw 时 live (a8·a5)·G（a5 的 50A3B0 细节 + a8/a7 待辨认）。

## 5. 下一步

- raw-bit NOT_EXACT 继续：P327 rhw 14820/19665=75.3%、z 18633、color 19517、uv 19524、rawall 8604（43.75%）；P328 same。
- 206 UV live 矩阵；rival_main rhw 3899（组合矩阵假设待 per-part a3 对上 FCE part origin）；rival shading ±1 LSB；ZR01 程序化（static_main rhw 残 926 中 755 是 ZR01）。
- 阶段 1：44 gap needs_new_capture；阶段 5 未开始。
- 清理 `build/tmp/wt_round657_*` 与 target。
