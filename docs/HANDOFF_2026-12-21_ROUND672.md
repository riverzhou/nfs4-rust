# Round 672 交接：**run8 oracle numeric 8/8、raw 7/8（只余 P208 的 1 ULP）；w2880 gate raw 全 PASS**；present 重跑；Stage1 572/3036/472/33

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial（**唯一 pending = P208**；raw pending [P208]），阶段 5 未开始。HEAD 前 `b74df964`。

## 1. 计数 / 测试
- inventory **verified 5618 / partial 0**。
- 阶段 1（s1-gap672）：Racer 0x774..0x7F8 132B 闭合 12 inferred（ai_radio_record_ptr、ai_profile_deadline_tick、ai_profile_progress_node、ai_profile_flags、ai_profile_position、ai_profile_orientation f32x9、ai_profile_velocity、ai_profile_angular_velocity、ai_profile_applied_tick、ai_profile_age_ticks、ai_profile_aux_block f32x9、ai_profile_speed_target）→ fields **572**、covered **3036**、unknown **472**、gaps **33**；instance unknown 3692；Racer 433 / 2328 (83.98%) / 444 / 26 gaps。
- `cargo test -p nfs4-engine -p nfs4-assets -p nfs4-gfx -p nfs4-memory --lib` **388 passed**；`dump_state --check` 两 golden OK；`cargo build -p nfs4` ok；policy/doc links OK。
- 合并 3 commit：`36fc3363`→`1ab10307`（statusdoc672）、`a12ea232`→`18d9f06e`（gap672）、`1be6dfde`→`bf8e8479`（shadow tile UV）。

## 2. 阶段 4（合并后 lead gate）
- **default（R505）**：numeric PASS [P327,P328,P447,P448,P537,P538]；raw PASS 同；pending [P207,P208]；raw pending []。
- **w2880 + hud_opponents**：numeric PASS [P207,P327,P328,P447,P448,P537,P538]；**raw PASS 同**；pending [P208]；raw pending []。
- **run8 oracle（最新）**：**numeric 8/8；pending []；raw PASS 7（[P207,P327,P328,P447,P448,P537,P538]）；raw pending 只剩 [P208]**。
  - P207 composite raw 3024/3024 PASS（hud_main 2604、sky 396、fade 24，uv max 0）
  - P447 raw 1536/1536 PASS
  - P208 317/318（唯一；v4_idx 164，rhw 0x3b140d53 vs 0x3b140d52，1 ULP；uv max 4.77e-7 容差内）

### 2.1 s4-run8final2（`1be6dfde`→`bf8e8479`）：run8 全量复跑 + P447 run8 shadow tile UV 闭合
- v1（b74df964 原样）：numeric 8/8、pending []、P207 3024/3024 已 PASS；但 **P447 1500/1536**，36 miss 全是 image 4120 的 v4 draw456/461 两个 18v strip 的 **UV**（z/rhw/color/x/y 已 1536 exact）。
- 根因：round670 的 `HILLS_SHADOW_TILE_U/V` 是按 strip index 拟合的 R505 常数（=R505 的 racer 型号顺序 BMW5/FF50）；run8 顺序不同（racer1=FM50, racer2=BMW5）。
- 修：tile 由 racer 自己的 FCE shadow box + basis xz 投影计算 `tile_u = 2*shadow_half_width*|right_xz| + 0.2`、`tile_v = 2*shadow_half_length*|forward_xz| + 0.2`（`retail_markings::shadow_strip_tile_u/v`，`install_retail_shadows` 用 `self.rivals[k].shadow_box[0]/[2]`、`forward`）。用精确 FRD chunk4 tex147 顶点核对 run8 v4 UV max |Δu| 8.8e-8、|Δv| 2.1e-7；复现 R505 旧常数 ≤4.1e-7。
- default R505 无回归（P447 1536/1536）。test 262；新单测 + overlay `build/recon/round672/run8_overlay_full.json`（round671 run8text overlay + note）。

### 2.2 s4-present3（无 commit）：present 重跑（report-only）
- **A（默认 state 4K vs pairfinal.rdc_4k.png）— 变差**：RGB MAE **0.221033509**（R664 0.0047645，46×）；PSNR 34.54（was 56.90）；diff 0.7497%；max 255。
  - 归因（实测）：误差 94.18% 在 HUD（hud_main 94.1%；draw 6989 占 74.8%）；minimap 左上区域 R664 只差 2px → 本轮 39,904 px；minimap 绿色网格线宽 5→9 px = commit b59e57ca（retail THRASH H/480 → 9px）。**即内存推导的 line-width 修复让默认 state 与旧 pairfinal replay oracle 分叉**（旧 oracle 是旧 in-house replay，5px 是错的），不是参考图调参。
- **B（truedefault tick451 4K vs tick451 retail PNG）— 变好**：RGB MAE **1.050917286**（was 1.259704499，−0.209）；PSNR 31.15（+1.63）；diff 10.20%（was 10.72%）。
- 说明：pairfinal.rdc_4k.png 是旧 in-house nfs4-thrash replay capture，不是 retail 真值；旧 0.00476 与它自洽（在 line width 错的时候）。无调参。
- 两次 run 都确认 `retail HUD main textures: atlas=yes font=true marker=true`（非 fallback）。

### 2.3 s4-p208cap2（无 commit）：第二次 launch — JS hook 成功但 Python handler 失败（94 条丢失）
- fresh copy；menu_ready + 老 auto_race；hook 0x456c00；armed [451,451]。**JS 侧成功**：byTick[451]=660、checkedCloud=94（= 2×47 cloud batches）、captured=94、errorCount=0；采样 450..454 连续没跳 tick。
- **失败**：Python onmsg 用了 `blob_fh`（实为 `blobs_fh`）→ NameError 94 次 → clip_calls_meta.jsonl / blobs.bin 都 0 B → 94 条丢失。脚本已修（+ try/except + emergency hex + closure 验证），本轮不再 launch。
- salvage：primary_tick451.bin / 452.bin（1,223,160B）；scroll 451=0.6765027046、452=0.6780027151；primary_tick451 的 min direct v=0.676502645（tick T 的 primary 带 snapshot T，本轮相位不同于 round671）。u_pre/v_pre 自洽 312/312；coincident cluster 73/70/5（5 簇 (rhw,u) 不同）；**cloud_project 对新 grid 仍非逐位**（rhw 0/312 exact，median |dx|=0.0318 px）。
- 结论：仍无 tick451 的入口/pool 现场 → 不能对 run8 hybrid R 定论；P208 raw 仍 317/318。

### 2.4 s1-gap672 / s4-statusdoc672
- gap672 见 §1；statusdoc672 `36fc3363`→`1ab10307`。

## 3. 下一步
1. **P208**（唯一 pending）：上次 JS hook 成功拿过 94 条（但 Python 丢了）；脚本已修 → 下轮再做一次 launch（arm [451,451]，binary send）→ 有希望定论 1 ULP。
2. 阶段 1：33 gap。
3. 阶段 4 接近收口：run8 oracle numeric 8/8、raw 7/8；w2880 numeric+raw 7/7 + pending P208。可开始准备阶段 4 最终报告（数据级 + 画面级；写明 P208 1 ULP 与各 oracle-derived state caveat）。
4. 清理 `build/tmp/wt_round672_*` 与 target。
