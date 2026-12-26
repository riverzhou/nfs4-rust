# Round 691 交接：**committed canonical gate 工件刷新为 R689 版本**；**reference “candidate darker” 归因 = legacy gamma 过期（非引擎缺陷）**

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。HEAD 前 `76bea1e4`。本轮 docs-only（`d713e6e9`→`7092b3a7` + STAGE5_FINAL 追加）。

## 1. 计数
- inventory verified 5618 / out_of_scope 751；阶段 1 layout 698/3508/0/0；doc links OK。

## 2. s4-gateartifact691（`d713e6e9`→`7092b3a7`）：committed canonical gate 工件刷新
- `docs/data/round678_canonical_gate_result.json` 换成 **R689 post-merge verify canonical default gate**（sha 5702abb2…，72,617 B；旧 R686 是 295e627d…）。
- 等价性：old→new 39 JSON leaf diffs = 3 input paths + 36 per-process hash；**0 numeric/status diff**（1067 numeric leaves equal）。R688 gate b37ebb47… 数值相同。
- manifest 更新（R691；overlay sha da1d1b05… 50,060 B，无 hud_canvas_width/rival_extra_parts/rival_primary_k）；STAGE4_STATUS/FINAL/PHASE_STATUS/CLOSEOUT/STAGE5 更新（“committed 仍是 R686”字样删）。
- 状态不变：numeric+raw PASS 7、pending [P208]、raw pending []、ready=false。

## 3. s5-dark691（无 commit；STAGE5_FINAL 追加 §8）：darker 归因
- **主因是 legacy config gamma 过期**：0.68/0.695/0.68 是 75248b0（旧 shader `pow(rgb,gamma)`）前标定的；现 retail shader 是 `pow(rgb, 1/max(gamma,0.25))` → 同样值变成 1.44–1.47 压暗指数。
- memory-verified retail gamma = **0.982876718044281**（0x7C3D60；149 条 push 中 146 条 0.9828767 + 3 条 pipeline551 present 1.0；3 个 memory replay MAE 0）；canonical default present 用 state_bridge_grid 的 0.9828767。
- 算术反事实（仅对 R686 已有 PNG 做 gamma 空间幂运算，不是重渲染）：可回填全帧 mean 缺口 40.1–64.2%；剩余不能归给 gamma。tex_gain_map 方向不一（s2 GLB=6、hud GR=1.25 提亮；s1/s2 GR、TRE/TRB 压暗）→ 非共同致暗主因。
- → darker 主因 legacy config，不是 memory-verified 引擎亮度缺陷；不得回退 shader；参考观感未达最低通过结论不变。
- 附带未改观察：RenderConfig::default().gamma 仍 0.68（仅 state_bridge_grid pin 0.9828767）；fallback HUD hud_gamma 在 64-bit host 未生效（thrask 只在 StateValue::F32 设）。
- STAGE5_FINAL 加 §8 归因段；报告 build/recon/round691/s5_dark691_REPORT.md。

## 4. 下一步
1. 唯一 numeric pending P208（R690 已证 pairing 最优）；参考观感未达最低通过（darker 已归因 legacy config）。
2. 清理 `build/tmp/wt_round691_*` 与 target。
