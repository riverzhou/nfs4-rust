# Round 662 交接：**P327 raw-bit PASS（19665/19665）+ P328 raw-bit PASS（5415/5415）** —— tick451 oracle 全字段 bit-exact 达成

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial（整体 all-pipeline gate 的 `ready` 仍 False，另 7 条 pipeline 是 subset/untracked），阶段 5 未开始。HEAD 前 `17fc26bc`。

## 1. 计数与合并后 gate（main 实测）

- inventory 未变：verified **5617** / partial **1**（`sub_464C40`）/ out_of_scope 751。
- `cargo test --workspace` **10650 passed / 0 failed**；`cargo build -p nfs4` ok；policy、doc links OK。
- **P327**：z_exact **19665/19665**、rhw_exact **19665/19665**、color_exact **19665**、uv_affine_exact_1e-6 **19665**、`raw_bit_all_exact_matched_vertices` **19665** → **raw_bit_exact_status PASS**（numeric PASS, failed_checks []）；matched 6555/6555、engine_only 0、v4_only 0、pair_bad 0、coverage 1.0。
- **P328**：5415/5415 全 exact → **raw_bit_exact_status PASS**。
- 旧“含 spec 强制”值 `raw_bit_all_exact_spec_forced_vertices` 12799（spec 是 retail 未初始化的 bump 残留，见 R661；flags bit3 清 → 按 gate 已文档化语义不计）。
- Gate JSON：`build/recon/round662/lead_gate_truedefault.json`；trace `lead_actual_truedefault.bin`；env `build/recon/round657/lead_env_truedefault.json`。
- **顶层 `status` 仍 `stage4_v4_gate PARTIAL_NOT_READY` / `ready False`**：`stage4_v4_gate.py` 的 all-pipeline 分支硬编码这一结论；另 7 条 v4 pipeline 仍是 subset/untracked：
  - P448 MAPPED_FULL_CANDIDATE 28/28；P207 MAPPED_SUBSET_PARTIAL 502/1008；P208 UNTRACKED_NOT_COMPARED 4/106；P447 MAPPED_SUBSET_PARTIAL 506/512；P537 16/34；P538 2/2；P551 0/0。

## 2. s4-sngp（commit `d8a04313`→`f9bf11ed`）：kind-4 XObj sign-post 的 camera-space 分离

- SNGP（batch582）/SSMX（batch602）= **block1 kind-4 XObj sign-post**（obj0 34.607407,0.082184,-31.145401；obj1 52.760696,0.345825,-30.093262；8 verts/3 polys board+post）。**不走 static sub_454100**。
- Retail：437770→436A20 kind4 state -1→**53A0A0**（≤20 顶点）：`t_i=f32((obj.pos−view.pos)·row_i)` 存 v43[12..14]，`s_i=f32(local·row_i)`，`z=f32(s_i+t_i)`。引擎旧路径先把 f32(local+origin) 舍入成 world 再 454100 → camera z 差 1 ULP（5 顶点）。
- 改：track.rs 标 kind4 对象（kind==4 && nverts<=20）raw local vertex + obj.position；projection.rs `retail_object_camera_space()`；scene.rs `transform_into_retail` 用它；lib.rs 拷贝字段。回退 `NFS4_RETAIL_KIND4=0`。新单测 `retail_kind4_53a0a0_separated_origin_matches_v4_sign_post_rhw`。
- Gate：rhw 19648→**19653**、rawall 19641→19646；z 19653 不变。

## 3. s4-pair（两 commit）：canonical tie-break + STR1 + SHDD color

### 3.1 `99425f97`→`1eee810a` — gate coincident-layer tie-break（texture dims + flags）
- 12 个 SHDK↔ZR01 换对：v4 draw76（64×64, chunk1016, flags36）tris 1444/1445 与 draw84（32×32, chunk1068）tris 1530/1531 的 canonical key 共享；engine tris 1610/1611（draw55, tid120 SHDK, 32×32）与 2555/2556（draw93, tid153 ZR01, 64×64）。legacy first-occurrence 把 1444↔1610…
- 按 **layer signature（texture width,height + fragment flags；只看 draw 元数据，绝不用 vertex 属性）** 配对：1444↔2555、1445↔2556、1530↔1610、1531↔1611 → 12 顶点的 z/rhw/color **bit-exact**；只 4 对改变，0 fallback；P327 314 ambiguous keys、P328 168 不变。
- 判断：engine 是 texture-grouped（SHDK pass_seq 511–525、ZR01 818–836）vs retail interleaved（v4 draw76 ZR01 before 84 SHDK；engine 248 draws vs v4 308 meta draws 无 1:1 顺序）→ **改 gate（它的契约是 order-independent multiset，first-occurrence 依赖序不一致）不改 engine 层序**；旧 pairing 保留为 legacy_first_occurrence_* 字段。

### 3.2 `b5872726`→`77d5132c` — STR1 不是 sign card；sub_456C00 颜色走 float 通道
- STR1：HILLS TR.FRD block3 object0 kind4 poly1：raw tex129→FSH133 STR1，texflags 0x10，v=(3,2,0,1)。Journal draw1600（slot174, 4K）UV = (1,0),(0,0),(0,1),(1,1) → frd_static_local_uv(0x10,n)。Engine sign table 给了 v-flip。`is_sign_card_texture` 排除 STR1（照 R660 的 STRF）；回退 `NFS4_STR1_FIX=0` → **uv 19659→19665**。
- SHDD color 1：双 clip 角（先 y>510 再 x<0）batch491 tri4。`sub_456C00` 把颜色当 **4 个 float 通道**存在 36B record 里跨所有 plane，最后一次性 fistp pack（disasm 0x457dd2..0x457e1a）；4584F0 是 per-plane byte round。加了 `color_f[4]` 到 RetailScreenVertex；走 456C00 inline 路径时 float 通道插值、`retail_screen_color_pack` 一次舍入；4584F0 byte 路径保留（`NFS4_RETAIL_CLIP_DIFF_F32=1`）。→ **color 19664→19665**。
- 测试：engine 236 passed；assets 44 (1 ignored)。

## 4. 下一步（阶段 4 收口）

- tick451 的两条主 pipeline **numeric + raw-bit 均 PASS**（P327 19665 / P328 5415）。
- 整体 gate `ready=False` 还因为：**另 7 条 v4 pipeline** 仍 subset/untracked（P448 full candidate 28/28 可尝试做全对比；P207 502/1008；P447 506/512；P537 16/34；P538 2/2；P208 4/106；P551 0/0）→ 可能下一步做这些（HUD/sky 等）。
- 多 camera/frame 复核：tick451/453/459/460/461/462 的 v4 buffers 存在，但只有 tick451 有 meta → 需从 capture 重建其它帧 meta。
- 阶段 1 44 gap needs_new_capture；阶段 5 未开始。
- 清理 `build/tmp/wt_round662_*` 与 target。
