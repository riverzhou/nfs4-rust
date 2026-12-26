# Round 661 交接：阶段 4 —— spec 是 retail 未初始化残留（gate rawall 按已文档化语义排除）；h/v f64 tan + inline clip diff → P327 rhw 19648 / rawall 19641

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial（P327 raw-bit NOT_EXACT，只余 24 个非 spec）；阶段 5 未开始。HEAD 前 `ed913b0b`。

## 1. 计数与合并后 gate（main 实测，新 spec 语义）

- inventory 未变：verified **5617** / partial **1**（`sub_464C40`）/ out_of_scope 751。
- `cargo test --workspace` **10647 passed / 0 failed**；`cargo build -p nfs4` ok；policy、doc links OK。
- Gate 输出（`build/recon/round661/lead_gate_truedefault.json`）：numeric **PASS**；P328 raw-bit **PASS**（5415/5415）；P327 **NOT_EXACT**。
- P327：**rhw 19564→19648**、**z 19639→19653**、color 19652（不变）、uv 19659（不变）、**rawall(新口径) 19558→19641**；旧含 spec 强制值 `raw_bit_all_exact_spec_forced_vertices` 12796；spec_exact 12799。
- **剩余 24 = 17 rhw + 12 z（其中 12 同一 SHDK↔ZR01 换对）+ 13 color + 6 uv**。

## 2. s4-spec（commit `c3162599`→`b57f7bfe`）：specular 是 retail 未初始化的 bump arena 残留

- 反编译：`sub_454100` 只写 `Rvx+20` 的**低 1 字节**（clip flags）；`sub_4584F0` clip tail 把走过顶点整个 dword 清 0；`437770`→`434690/434C20` 只建 64B 记录；消费 `46A640/46AC50/46B400/46BB20` 只写 +16 colour 与 +24/+28 uv，**从不写 +20**。顶点数组来自 `dword_828FD8` bump arena（`sub_510A00` 每帧只重置指针不清零）。
- v4 印证：19665 顶点 spec 低字节全 0；**163 clip 边界顶点 spec 全 0**；其余 382 种值含 NaN 0xffffff00×23、|f|>1e10、|f|<1e-30 350 种 → 不可能是光照；tick451↔tick453 仅 14 顶点变 spec（全是 HUD mirror panel）。
- flags=36 → bit3(8) 清 → **specular 关闭**（renderer.rs "bit 3 specular"）；gate 的 `spec_semantics` 早已写 "Ignore spec mismatches when engine flags bit3 clear ... Not a failed check"，但 rawall 仍比较它。
- **改 gate**（`tools/memory_recon/stage4_v4_gate.py` only）：新 `raw_all_exact(...)`：spec 只在 engine fragment flags **bit3 set** 时计入 raw-all；`spec_exact` 保留；旧强制值保留为 `raw_bit_all_exact_spec_forced_vertices`；新 `engine_specular_enabled_vertices`；self-test +4。回退=revert。
- 改后 P327 rawall 19558（当时 spec-free），仍 NOT_EXACT（107 非 spec 那时）。

## 3. s4-rhw2（commit `0bf0659c`→`2a87a369`）：84 clip 边界 + 9 边界 = h/v 与 inline diff

- **84 边界根因**：`sub_453F10` 用 CRT **double `tan`**：`h = f32(f32(height / tan(half_fov)) * 0.5)`；960×540 应 `0x43b4da6e` / v `0xc3b4da6e`（4K dump 0x44b4da6e ÷4）。引擎旧走 `vulkan::perspective` 的 f32 tan → `0x43b4da6f` 大 1 ULP。例 OVR1 batch360 p0 rhw=0.09797759354114532：旧 h → NDC 0x…26，新 h → 0x…24 == v4。改 `from_camera` 用 f64 half.tan；回退 `NFS4_RETAIL_PROJ_F64=0`。
- **余 9 边界**（SHDD batch491 tri4；ZR01 batch836 tri4–7）：第二 clipper `sub_456C00` 是 `a-(a-b)*t` **不先 round 差值**（4584F0 会先 fstp f32）。`retail_screen_lerp` 默认改 inline 形式；回退 `NFS4_RETAIL_CLIP_DIFF_F32=1`。新单测 `..._456c00_inline_diff_matches_clipped_rhw_bits`。
- 注：`46B400` 的 `v11&0x20` flag 尚未映射到 engine batch 属性；inline 版目前全局启用，仅影响 9 个 boundary 顶点，无回归。
- Gate：rhw 19564→19639(h/v)→**19648**(+inline)；z 19639→19648→**19653**；rawall 19558→19633→**19641**；P328 PASS 不变。
- **余 17 rhw**：**12 = SHDK↔ZR01 gate canonical 换对**（huge ULP，配对伪差；z 的 12 miss 也是它）；**5 真差** = SNGP 4（batch582，pre-clip rhw 1–2 ULP，6 个 x/y 差 1 ULP）+ SSMX 1（batch602）→ 疑似另一条 pre-clip 变换/世界坐标来源。
- 测试：engine 235 passed。

## 4. 下一步

- 只剩 **24** 个非 spec：17 rhw / 12 z（12 SHDK↔ZR01 canonical 配对换对 + 5 SNGP/SSMX 真差）/ 13 color / 6 uv（STR1 clipped）。
- SHDK↔ZR01 gate pairing 是 gate 的 canonical 匹配把两个 coincident 层交叉配对（不是几何错）→ 可能 gate 侧 canonical 要按层/纹理 tie-break，而不是硬调 engine。
- SNGP/SSMX 的 pre-clip 1–2 ULP 待查。
- 多 camera/frame 复核（tick453/459 有 v4 buffers 但无 meta）；detail 设置接 config；阶段 1 44 gap needs_new_capture；阶段 5 未开始。
- 清理 `build/tmp/wt_round661_*` 与 target。
