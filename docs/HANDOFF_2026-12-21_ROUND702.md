# Round 702 交接（goal tick451 收尾 第 6 轮）：**props 相位两条规则找到并实现（深度桶 4000 档 + material flags bit4 cutout）→ y720–960 >16 689→225，MAE 0.720658→0.718199**

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。BASE 前 `8ee34ebf`。用户要求：除 per-run 云外 100% 彻底、不留尾巴。

## 1. s4-props702 规则（`f8dd5a82`→`7c7521dd`，+144/−15）
1. **props 排序 = 4000 档 view-z 深度桶**（不是距离/texture/文件序）
   - `sub_523520`：bucket = clamp(int((avg_view_z − a2 + 6.0)*8.0), 0, 3999)；`sub_523810(a1=1)` 从 3999→0（远→近）串表，桶内保持追加序。
   - 4 条链表 a2（435080/435A30）：list0 = chunk 4→10→nobj[3] a2=0；list1 = chunk5→7→nobj[0] a2=10；list3 = chunk8→nobj[1] a2=6；list2 = chunk9→nobj[2]+全局 a2=0。
   - v51==2（tick451 全 11 个 view0 block 是 LOD2）→ 每 block 调 435A30 清 alpha 桶；cutout record 不 block 内画，累积到全局深度桶由 435080 之后 510C50(1) 一次画出（= oracle od294..431）。
   - oracle 验证：83/138 matched props 按 (avgZ−a2+6)*8 排序 0 个下降违反；无 a2 的 plain avgZ 有 44 违反。
2. **props 分类 = material flags bit4**（不是名字）
   - 5334F0 在 sub_532920 转换时发现解码纹理有 alpha==0 texel → mat[8]|=4；pairfinal dump `0x64F9D0+12*i` 表 42 个 flags&4 → oracle props 名集合（STRF 不在内）；FSH 解码复算 148/152 一致（4 个 1×1 HZ lane）。
   - 改判后 engine alpha_test 59 batch/336 tri + 全局 kind-1 horizon GRB1 32 / GRD1 10 = 378 tri exactly。
3. 改：`track.rs`（texture_cutout 由 FSH 解码 RGBA alpha==0 算；alpha_test 换它，删名字启发式）；`lib.rs`（per-block 静态段排除 alpha_test；全 block 后 props：horizon pin 最前，其余按 batch avg view-z 降序 stable；旧 TRF2 depth sort/INF2 move-to-end 用 !retail_props_sorted 守住）。
4. 回归：4K MAE **0.718199**、band y720–960 mean 0.017800、>16 **225**、>64 2（R700 689/97）。gate 7/7 numeric+raw PASS、pending [P208]；P327 6555/19665 raw exact。tests 44+275 passed（lead）。

## 2. 未归零：225>16 px（x1683..1754 y864..884）
- 225/225 两侧覆盖三角形逐三角形 100% 配对；**29 个还在 orderdiff，196 个顺序与 oracle 相同**；v1/v2/v3 PNG 逐字节同 → 不是 covering 顺序。
- 诊断：`NFS4_SKIP_TEX=FLG3` → px 变 [92,96,112]，band>16 290；`=GRB1,FLG3` → [133,137,167]；oracle (74,100,149)。`MIP_BIAS` 无影响。覆盖检测加入 center/4x 样本仍 5 个三角形（engine 80/94/167/381/419，oracle 3/7/79/294/385）。
- 倾向：最上层 **FLG3 的着色/纹理采样差**（非顺序）；另有 per-quad bucket 精确化候选（目前 batch avg view-z 近似）。

## 3. 下一步
- 第 7 轮（Round 703）：s4-flg3703 派出去挖 225 px 的根因（FLG3 着色/采样、per-quad bucket、MSAA 边界）→ 修到 0。
- 之后处理 ≤16 的低幅差（band y960–1200 18,016 px 等）直到除云外 0 差异。
- 清理 `build/tmp/wt_g702_props`。
