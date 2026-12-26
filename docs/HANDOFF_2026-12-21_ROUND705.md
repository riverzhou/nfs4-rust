# Round 705 交接（goal tick451 收尾 第 7 轮）：same-run 云 ablation：12,466 里 **9,798 证明是 per-run 云**；余 2,676 = additive glow 1,690（R+1）+ scene/HUD ±1 rounding 986；纯 sky-gradient = 0；10 P207 px = HUD 面板 alpha/glyph rounding

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。BASE 前 `70cba037`。无代码改动（无 commit）。

## 1. s4-skyres705（无 commit）
- 用 `NFS4_CAPTURED_CLOUD_TICK451=1`（R505 tick451 same-run v4 cloud draw2 312v/104tri）替换 per-run 云网格，跑 4K：
  - 非云 diff px 12,466 → **2,676**；全帧 MAE 0.715688770 → **0.008183192**；全帧 diff 732,217 → **123,318**；非云 hist 1→2,656、2→10、3→2、5→3、6→5。
  - **9,798 px diff 归零**（全在 cloud cover 内）→ 证明是 **per-run 云（P208 RNG）**，接受。
  - 2,666 px 不变、8 px 新生（diff=1，云带内）。
- 余 **2,676**：owner_pass==882（32² additive glow）**1,690**（1,667/1,690 delta 恰为 (R+1,G,B)；连通域 x1883–2185 y864–935 等）；其它 scene/HUD ±1 rounding **986**（75 个 owner；550 不在 cloud cover）。
- **纯 sky gradient residual = 0**：所谓 “540 纯 Sky gradient” 是 coverage 假象（低空 gradient 预测 ≈[139,142,181]，531 px 实测差 >30 → owner 全是 scene/HUD draw）；gradient tie 检验否定 rounding 假设。
- **10 个 P207 px** 全在 HUD 面板：左上 LAP (143,39/45)、右上 Engine/Steering (3373,77–82; 3660,78)、右下速度表 (3735,2042–2057)。覆盖 = draw0 backdrop bar + 1×1 HUD 底框 quad (475/652, 0xFF100020/0x2F007F00) + 256² HUD glyph atlas (666/655/649, tex229/230)；UV 在字体/图标笔画内；delta ±1 方向不一致 → alpha blend/字形采样 rounding。
- gate 重跑（R704 trace）：7/7 numeric+raw PASS、pending [P208]。
- 未闭环：**2,676 px（21.5%）不是 per-run 云**（glow 1,690 + scene/HUD 986）→ 不能说“除 per-run 云外 100%”。另 same-run 云后天空带仍有 120,642 个 1 级 diff（全云覆盖内，形状跟随 CLDD 云纹理 → 云纹理采样/gamma rounding，未深究）。

## 2. 下一步
- 第 8 轮：s4-rounding706 派出去挖 2,676 px：additive glow R+1（blend rounding? UNORM 展开? glow 颜色）、scene/HUD ±1 rounding、10 HUD px。
- 之后写最终收尾文档（若 2,676 是硬件 blend rounding 不可消除 → 给确凿证据）。
- 清理 build/tmp/wt_g705_skyres。
