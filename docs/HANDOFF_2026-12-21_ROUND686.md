# Round 686 交接：**canonical overlay 删 hud_canvas_width（W-independent 实证）→ gate 仍 PASS 7**；合并后三 gate + 6-tick 回归全过；present/ref 重跑（marker 0.75 影响归因）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。HEAD 前 `1c0f613c`。本轮 1 个 docs/data commit（`3931f386`→`4e3e42d0`），无 engine 改动。

## 1. 合并后 gate（s4-finalgate686，head 1c0f613c）
- **canonical default**（overlay 2880 版）：numeric PASS 7 [P207,P327,P328,P447,P448,P537,P538]、raw PASS 7、pending [P208]、raw pending []。P207 composite 1008/3024 raw 3024；P328 5415 raw 5415。
- **run8**（overlay 去 rival_primary_k，no K env）：numeric 8/8、raw PASS 7、pending []、raw pending [P208]；P328 1754 tris/5262 v color 5262 raw PASS。
- **6-tick**（451..462）：6/6 numeric+raw PASS（P327 6555/19665、P328 1805/5415、P447 512/1536、P448、P537、P538）；P207/P208 pending。trace 除 8×6-vertex marker draws 外与 R678/R672 逐字节同（R685 marker 修复的表现）。
- JSON `build/recon/round686/finalgate686.json`（78 checks）；整体仍 PARTIAL_NOT_READY / ready=false（P208）。

## 2. s4-overlayclean686（`3931f386`→`4e3e42d0`）：canonical overlay 删 hud_canvas_width
- `docs/data/round678_tick451_canonical_overlay.json` 删 `hud_canvas_width: 2880` 字段（engine 默认物理宽 3840）；log 无 `captured overlay hud_canvas_width` 行；hud_opponents 8 行仍保留。
- Gate：**numeric PASS 7、raw PASS 7、pending [P208]**；P207 composite 1008/1008 raw 3024/3024、hud_main 868/868；P208 UNTRACKED 5/106。
- 与 R678 gate 37 条 diff = trace path + 36 per-process hashes；trace 只 1280 个 8-byte pipeline-hash word 不同（其余逐字节同）→ **W-independence 实证** ← R685 marker scale 公式后 2880 不再需要。
- docs/data：round678_canonical_gate_result.json / manifest 更新；STAGE4_FINAL/STAGE5_FINAL 的 oracle 分类更新：
  - `hud_canvas_width` **不再是 state**（物理屏宽 3840，R683 直读；0.75=driver sub_10039380 (H/480)/(W/640)，final k*H/480 W-independent）；
  - `rival_primary_k` **已解**（R685 整数 HSV 公式，非 state）；
  - `hud_opponents.name` / `hud_map_mode` / `hud_best_lap_ticks` / cloud grid **memory-verified**（R683 同 run tick451 直读，per-run）；
  - **`rival_extra_parts` 仍 UNKNOWN**（M3 仍 PARTIAL）。
- 未更新 STAGE4_STATUS/CLOSEOUT（仍 R678 旧 hash）。

## 3. 重跑（report-only，HEAD 1c0f613c）
### 3.1 s5-present686：4K present
- (A) default state vs pairfinal.rdc_4k.png：RGB MAE **0.247662117**（R682 0.220926890，**+0.0267 worse**）、PSNR 34.164593、diff 0.827643%（68,648 px）；(B) truedefault tick451 vs tick451 retail PNG：**1.024205769**（R682 1.050917286，**−0.0267 better**）、PSNR 31.335919、diff 10.124180%。
- **归因**：R682→R686 PNG delta 恰好 6,686 px，A/B 掩码与每像素差值相同，bbox [50,160,134,252] = 左上 minimap marker stack；B trace 仅 records 390..397（tex 231，32×32）变：7 quads 60→45、1 quad 84→63，中心不变，ratio 0.75 = R685 marker_driver_scale(3840)；draws 7153/7154 占 A 全局 MAE delta 99.73%。rival_206 HSV formula 在这两帧无像素/顶点差。
- tick caveat：A state probe 记 sim_tick 5 / countdown 7.921875（R682 4/7.9375），但 2 次 identical probe 回到 4/7.9375 且 PNG sha 相同 → wall-clock probe jitter 无像素影响。

### 3.2 s5-ref686：三张参考图重跑
- s1_road MAE 53.018380（R682 53.017376；s1_road 非确定，14 runs 7 变体、范围 53.017319..53.034225，sky band）；s2_tunnel 40.629711、hud_start 41.529386 与 R682 完全同（PNG byte-identical）。
- R685 改动在三个 legacy reference config 上没被走到：无 overlay（rival 206 用 legacy 表）、static_cam → skip_countdown → 不走 draw_retail_hud_main marker 公式。
- 结论不变：参考图观感未达“最低通过”。

## 4. 下一步
1. oracle-derived 清单：只剩 rival_extra_parts + 各 per-run state（per-run 不可跨 run）。
2. P208 1 ULP；STAGE4_STATUS/CLOSEOUT 仍写 R678 旧 hash（可下轮同步）。
3. 清理 `build/tmp/wt_round686_*` 与 target。
