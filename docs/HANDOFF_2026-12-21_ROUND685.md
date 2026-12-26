# Round 685 交接：**rival_206 整数 HSV 公式落地（删 K overlay，P328 raw 仍 PASS）**；**marker ×0.75 = THRASH driver sub_10039380 scale（已实现）**

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。HEAD 前 `36f9bb6e`。本轮有 engine 改动。

## 1. 计数 / 测试
- inventory verified 5618 / out_of_scope 751；阶段 1 layout 698/3508/0/0。
- `cargo test -p nfs4-engine --lib` **263 passed**（lead 复核）；`cargo build -p nfs4` ok；doc links OK。
- 合并：HSV `d8147380`→`8cdac14a`；marker `1e73246c`→`44fef28e`。

## 2. s4-hsv685（`d8147380`→`8cdac14a`）：rival_206 整数 HSV 公式实现
- `retail_runtime_layers.rs`: 新 `rival_206_colors(paint, vh, sky)` = sub_4EDF60 integer RGB→HSV + 既有 hsv_to_rgb（rounded (prod+0x8000)>>16）；constant `RIVAL_206_SKY_RGB=[160,160,200]`（dword_7C8B64）。
- main.rs 解析 raw_ad4 **+0x98C**（paint）/ **+0xA28**（Vh）→ `Engine::set_captured_rival_paint` → `Rival.captured_paint/captured_paint_vh`；206 draw 用 `rival_206_color_for`；default 两者齐 → 新公式；`NFS4_CAPTURED_PRIMARY_K` 只作 legacy fallback（captured paint/vh 缺席时），否则 ignored（log “integer HSV formula ... for 7 rivals (NFS4_CAPTURED_PRIMARY_K ignored)”）。
- 新 test `rival_206_colors_match_tick451_integer_hsv_vectors`：14 (paint,Vh) 向量 → 28 色 exact + H2=170 + rounded shift。
- **Gate（offline 960x540）**：
  - run8（round672 vb/meta，overlay 的 rival_primary_k **已去掉** + env 无 K）：**P328 1754/1754 tris、5262/5262 v、color 5262、raw 5262 → numeric+raw PASS**；top numeric 8/8；raw pending [P208]。
  - R505 canonical default（无 K）：P328 1805/1805、5415/5415、raw PASS；numeric/raw PASS 7、pending [P208] 同 R678。with-K control 同。
- caveat：只 +0x910==0 路径；sky 常数不是 per-run overlay 字段。

## 3. s4-marker075（`1e73246c`→`44fef28e`）：0.75 = THRASH driver 的 scale
- **根因**：vulkana.dll `sub_10039380` 返回 **(H/480)/(W/640)=4.5/6.0=0.75**（0x10039c6a movsd / 0x10039c70 divsd / 0x10039ca7 store）；`sub_1003B640`：0x1003b72b cmp edx,4D155Fh → 0x1003b759 call sub_10039380 → 0x1003ba15..48 对 4 个顶点 x=(x−cx)*s+cx、y=(y−cy)*s+cy（**两轴**，中心固定）→ 84/60 → 63/45。
- 0x4D155F 是 sub_4D12C0 的 call dword_9E7FEC（_THRASH_drawquad@16）返回地址；sub_4DBB70 走那条路径。条件：当前 texture 32×32（slot217 是 32×32）、full-UV square、rhw~1、side ≤ max(W/640*32,128)=192、quad 中心在 current-frame sub_10038820 rect 内（sub_4DE520 minimap grid drawline 设置的 rect；sub_4DC790 在 markers 前调 sub_4DE520）。sub_100385C0() big-rect false → 选 0.75 分支。
- → sub_4DDF90 仍读 W=3840 → 84/60（同 tick 内存 84/60），sub_4DBB70 输入 84/60；journal1455 是 60/84；tick451 v4 primary 是 45/63 —— 两个坐标层，不矛盾。**R684 的 2880/3840 logical-canvas 因果说法被撤回**（4:3 viewport/reflow 存在但只 x-only/无关；flt_599C63=0.5）。
- **engine 修复**：新 `marker_driver_scale(W)=4*HUD_CANVAS_HEIGHT/(3W)` = (H/480)/(W/640)（3840 时 0.75）；只对 8 个 slot217 marker rows 乘 size。新 `main_vertices_with_hud_state_and_map_and_driver_scale(...,scale)`；旧 wrapper 传 1.0（journal-level 测试不变）；lib.rs HUD gen 用 self.hud_canvas_width 推 scale；`hud_canvas_width` 语义恢复为物理 W（853A98=3840）。canonical overlay 未动（仍是 2880, sha e95c74e3…）：最终 size = (W*k/640)*4H/(3W) = k*H/480 **W-independent** → 旧 overlay 和 3840 都给 45/63。
- gate 重跑：canonical default numeric PASS 7、raw PASS 7、pending [P208]（P207 composite 1008/1008、hud_main 868/868 raw 2604/2604）；overlay=3840 也 identical PASS；true-default v6d overlay P207 816→**832**/868（+16 marker tris；余 36 是缺 hud_opponents/text）。
- 新 test `round685_driver_marker_shrink_from_w3840_equals_tick451_words`；docs STAGE4_FINAL/STAGE5_FINAL §7 追加 R685 correction。

## 4. lead gate（合并后，build 当前 HEAD）
- canonical default（lead_env_canonical + docs/data/round678_tick451_canonical_overlay.json）：**numeric PASS [P207,P327,P328,P447,P448,P537,P538]；pending [P208]；raw PASS 同 7；raw pending []**。

## 5. 下一步
1. 可选：canonical overlay 里的 hud_canvas_width=2880 现在不需要了（W-independent），可改成 3840 或删字段（需重跑 gate + 文档）。
2. oracle-derived list 又少一项（rival_primary_k 已成公式/内存输入）；剩下的：hud_opponents.name、hud_map_mode、best lap（有内存读）；rival_extra_parts 仍 UNKNOWN。
3. P208 1 ULP；清理 `build/tmp/wt_round685_*` 与 target。
