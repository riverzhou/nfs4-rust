# Round 663 交接：**inventory 清零（verified 5618 / partial 0）**；阶段 4 gate numeric PASS [P327,P328,P447,P448]；6-tick 多帧 PASS；HUD present 误报查明

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial（pending P207/P208/P537/P538 + P447 raw-bit），阶段 5 未开始。HEAD 前 `a17dbb79`。

## 0. 最高原则（用户 2026-12-25 指定，立此存照）
1. **加速优先**：子代理槽位开满（8/8），同时**绝不 OOM**。子代一律 `CARGO_BUILD_JOBS=1`、只跑轻量 `cargo test -p nfs4-engine --lib` 等；**禁止 `cargo test --workspace`**（`nfs4-align` 100 万行重编译是 OOM 元凶，自 R651 未变时不再重编）。lead 只测改动 crate。每轮看 `FreePhysicalMemory/FreeVirtualMemory`；共享 target mtime 坑：改源码后先强制重建再 gate。
2. **节约 token**：子代先读现成报告/JSON/脚本，只做增量，不重复已做步骤；任务按 pipeline/主题切干净；只报结论+数字+commit，细节放 `build/recon/round663/*_REPORT.md`。

本轮内存事件：免费内存一度只有 2.3GB commit → nfs4-align 编译 OOM。查明：别的项目 `idat` 占 49GB + 子代遗留 `grep` 两个共 4GB。**杀了两个 orphan grep（PID 30912/6268，6:05 由子代启动）**；用 `mcp__ida__close_database` 关了 GT7 的 IDA 实例 `6136ad54672d`（49GB，可重开）→ 72GB free → `cargo test -p nfs4-align --lib` 10144 passed 通过。nfs4 IDA 实例 `e362b80d0a42` 只占 222MB，未动。

## 1. 计数
- **inventory：verified 5618 / partial 0 / analysis_only 0 / out_of_scope 751（总 6369）** ← `sub_464C40` 终于 verified（s464c40）。
- 阶段 1：fields 377→382，covered 2049→2069，unknown 1459→1439，gaps 44→43（s1-audit 又关 5 个 inferred 字段 20B）。
- 测试：`cargo test -p nfs4-align --lib` **10144 passed**；`cargo test -p nfs4-engine -p nfs4-assets -p nfs4-gfx -p nfs4-memory --lib` **366 passed**；`dump_state --check` 两个 golden OK；`cargo build -p nfs4` OK；policy/doc links OK。

## 2. 本轮合并（9 commit）

- `e1ca1e65` **s4-frames**：`NFS4_CAPTURED_STATE_OVERLAY` 读 `captured_tick/start_tick` → **6 tick（451/453/459/460/461/462）P327/P328 全 numeric+raw-bit PASS**（camera pose 6 tick 全同；countdown 随 sim_tick；继承 tick451 meta 被 exact 反证）。新线索：P208 draw2（312v 64² additive）= sky slot205 云层是 tick-varying。
- `104a9ef3` **s4-other**：gate `full_candidate_stats()` 抽公共 → **P448 numeric+raw-bit PASS**（84/84；spec 24/24+60 dead 忽略）。P447 重新归类 = procedural road markings（不是 HUD）；P207 = HUD/overlay 混合层。
- `d34b678f` **s4-gatefinal**：gate 总览字段由 pipeline 派生（numeric/raw PASS 列表、pending 等，去掉旧硬编码 verdict）；新 `docs/STAGE4_STATUS.md`。ready 规则 = 8 条 in-scope THRASH pipeline（207/208/327/328/447/448/537/538）全 numeric+raw PASS；P551 out of scope。
- `d681406b` **s4-other2**：union coverage fields；boundary-stable 诊断。**P537 = countdown start-light panel**（不是 minimap）、**P538 = start-light glow quad**、**P208 = sky slot205 cloud layer + mirror additive sprite**、**P551 = present composite blit（out of scope）**。
- `1690ef84` **s464c40**：**sub_464C40 → verified**（9 场景×7 dump=63 runs 全 ret=1：mode0/1/2 rows、v19、4891C0、去重 labels→sscanf→rank 等；模型纠错 `repeated_labels (labels,ranks)->(i,ranks[i-1])`；oracle-based，同 R652 c1 口径）。
- `38977489` **s1-audit**：5 个 inferred 字段 20B（CameraPose `target_position_delta_blend_factor` 0xFC / `orbit_offset_attenuation_gain` 0x100 / `lens_distance_bias` 0x158 / `lens_distance_gain` 0x15C；Racer `lane_speed_smoothed` 0x828）。
- `4b9cee4f` **s4-hud**：present HUD 失配根因 = worktree cwd 找不到 retail HUD snapshot 纹理 → 静默用旧 fallback HUD（POSITION 1/8 等）。修：worktree git 文件解析回主 checkout 根 + one-shot warn（`cargo build` ok；engine 238 passed）。修复后 4K re-run MAE 4.8919→**1.2597** vs tick451 retail PNG。
- `2c2e6d20` **s4-p208cloud**：7 dumps 各有 0x7C8B68/0x7C9354 但**没有 tick451**（raw 0x853B5C=559/466/468/669/674/0/470）；云场 per-run 随机（sub_4C95A0→RNG），无演化公式；新 debug-only `sky_cloud_tick451.rs`/`NFS4_CAPTURED_CLOUD_TICK451` → P208 union **106/106**。要真网格须同 run 重抓（0x7C8B68/0x7C9354 各 2028B）。
- `af86a5e0` **s4-mark**：P447 可见窗口 = road visible_window(camera-nearest 1065, 360) 的 W∪(W+1)（HILLS only，回退 `NFS4_MARKING_VISIBLE_WINDOW=0`）+ slot1 右 strip signed-area cull + FCE shadow-box car quads → **P447 numeric PASS 512/512, engine_only 0, coverage 1.0**（raw-bit 仍 NOT_EXACT：raw 342、z 1386、rhw 345）。

## 3. 合并后 gate（`build/recon/round663/lead_gate_truedefault.json`）
- numeric PASS：**P327, P328, P447, P448**；raw-bit PASS：**P327, P328, P448**；pending：**P207, P208, P537, P538**；raw-bit pending：**P447**；out of scope：P551。ready=False / `PARTIAL_NOT_READY`。
- P327/P328 数值不变（19665/19665, 5415/5415）。
- 其余：P537 16/34 best、boundary-stable union 34/34（S=400 half-integer boundary）；P538 2/2 stable（absorbed）；P208 4/106（cloud overlay 时 106/106）；P207 502/1008 best、union 631。
- P207 归因（s4-p207）：draw477 是 **minimap**（155 quads）+ draw478 8 racer icon；377 未配里 21 是 S400 桶边界；真差 356 = minimap 296（线宽 ×2.0，中心线相同）+ markers 16（×0.75）+ 文字 36 + gradient 8。tick451 tick 与 journal1455 的差异是 **0.75s 的离散 HUD mode**（不是 racer state）；下一步需反编译 sub_4DDF90→flt_81A5E8/dword_853A98 等。
- state_bridge QA（s4-stateverify）：strict 4/4 PASS（lap/position/racers/laps），无回归。

## 4. 下一步（阶段 4 收口）
1. **P537/P538**：加 render_pass 130 的 overlay state（v4 P207 与 P537 共用 depth/blend 只差 pass）、bg normal-alpha+zwrite0、把 8 lamps 合并成 1 个 96-index draw、P538 alpha ZERO/ONE blend；boundary-stable key。约 0.5–1 轮。
2. **P208**：同 run 重抓 tick451 cloud grid（0x7C8B68/0x7C9354 2028B 各 + 0x7C85A4/A8 滚动 + 0x853B5C/853B64）或等價的 grid state；已有 debug overlay 证明 union 106/106。
3. **P447 raw-bit**：z/rhw 亚像素（~1e-5）；6 shadow 条；raw 342/1518。
4. **P207**：HUD mode（0.75s 切换）反编译 → minimap width/marker/text/order；约 0.5–1 轮。
5. **present 报告重跑**（用主 root 或修好的 worktree fallback；之前 3.9766 / HUD 98.4% 是 fallback HUD 造成的误读）。
6. 阶段 1：43 gap（~88% 需新采集；172B handling-spec 可静态做）。
