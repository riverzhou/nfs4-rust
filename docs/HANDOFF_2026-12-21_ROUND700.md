# Round 699–700 交接（goal tick451 收尾 第 4 轮）：**29>16 残差 = draw order（零售逐 road-block 交错）→ 修 draw order → band >16 归零，MAE 0.720658115**；新发现灯区 689>16 未归因

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。BASE 前 `a921664c`。本 goal round 内完成 699（归因）+700（修复）。

## 1. R699 s4-residue699：29>16 归因 = draw order
- oracle(retail) 逐 road-block 交错：P447 标线块 ↔ P327 场景块（大量 2–67 tri 小 draw 交替）；engine 把 3 个标线纹理各合并成 1 个 batch 追加在静态场景最后（trace 195/196/197）。
- comp3–6（24 px，P447 195/196/197）：oracle 先标线后 P327(zwrite) → engine 顺序相反更亮；comp1–2（5 px，P327 draw126）：oracle 257→261→399；engine 257→126→157，126 先写深度剔掉更远 157 → engine 更暗。
- 证据：oracle 4K 8x MSAA target 4691 PixelHistory 逐 draw pre/post；按 z 位相等 + 8x sample mask 映射；排除 AA/texture/filter/alpha test/顶点误差/z。
- draw order 代码位置：track.rs:921 sort_by_key(texture,center)；track.rs:878-914 按 (texture,250m cell) 合并；lib.rs 7149-7158→7301 marks 追加末尾。

## 2. R700 s4-draworder700（`97c25601`→`7d89a802`）：复现 retail block draw order
- 规则（数据依据，不 hardcode oracle draw 号）：oracle 静态 block run = **block[133].nbdData 有效 entry 表顺序**，按 `view0_pass` 过滤后 **0,1,2,3,4,5,6,133,134,135,7**（7 在 135 之后，不是升序）；每 block 内 static 按 texture 升序，然后 **chunk-6 标线每 VRoad 行 centre(slot7)→edge(slot1)**（FRD chunk6 polygon 顺序 C E E C E E…）；后段 props / rival 相位未复现（本轮只重排 road-block 相位）；**中段 props 相位未复现**。
- 改：`crates/nfs4-assets/src/track.rs`（`TrackBatch.block` 溯源；flush_batches(..., block)；obj_buckets 独立 block=None；merge key 改 per (block,texture)，不再 250m cell 跨 block 合并）；`crates/nfs4-engine/src/lib.rs`（`build_frd_marking_rows()` per-row 拆 batch + 重登记 frd_marking_quads；per-frame `scene_order` sector_rule_neighbours 表顺序 → 每 block static 再 marking；修旧 TRF2 depth-sort 假设）。
- 验证：final trace **883 draws / 10,050 tris**（base 640/10050，按 (state,flags,phase) 三角形总数逐项同 base → 只顺序变）；canonical default gate **7/7 numeric+raw PASS、pending [P208]**（逐 pipeline 与 R698 一致；engine_draws P327 248→331、P447 3→163 来自拆 batch，matched tris/verts/raw exact 不变）；engine tests **275 passed**。
- **数字**：4K present (B) MAE **0.720658115**、PSNR **38.478524**、diff **773,771**、max 106；band y960–1200 mean **0.007236**、diff 18,016、**>16 0**、>64 0（R698 29/0）。
- 文档：`dbff0a9b`→`15c825a1`（TICK451_PRESENT_BASELINE + 4 docs，R700 基准）；doc links 500 OK。

## 3. 重要新发现（lead 算 R700 PNG；docs 已写明）
- R700 全帧 band share：sky y240–480 **64.308%** + 480–720 **34.861%** = 99.17%（云带）；**y720–960 0.616%（689 个 >16 px，bbox x1683..2254 y864..950 = 起步倒计时灯区，未归因 UNKNOWN；>64 97 全在此）**；y960–1200 0.112%（>16 0）；其余 <0.1%。全帧 >16 116,149（sky 115,460 + 灯区 689）。
- → **「除 per-run 云外 0 差异」尚未达成**：还有灯区 y720–960 的 689>16 未归因。

## 4. 下一步（goal 未完成）
1. 归因灯区 y720–960 (x1683..2254, y864..950) 的 689>16 px（起步倒计时灯）——可能 draw order 后段（props/灯）或灯 state/blend；用 4K trace + oracle PixelHistory。
2. 再写最终收尾文档并结束 goal。
3. 清理 `build/tmp/wt_g699_*`、`wt_g700_*`。
