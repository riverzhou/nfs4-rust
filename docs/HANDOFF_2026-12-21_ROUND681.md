# Round 681 交接：**阶段 4 closeout 文档（PHASE_GOALS 字面退出门槛满足，带 caveat）**；阶段 3 closeout blockquote；阶段 5 准备（REFERENCE 审计 + plan）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 内部严格 gate `ready=true` 仍未满足（P208 pending）；阶段 5 未开始（本轮只准备）。HEAD 前 `ff7dc809`。**本轮 docs-only**（无 code/gate 改动）。

## 1. 计数 / 测试
- inventory verified 5618 / out_of_scope 751；阶段 1 layout 698/3508/0/0。
- 本轮无代码改动 → 最近测试 388 passed（R678）、python 178 OK（R680）。
- `check_doc_links.py` OK（430 links/420 md）；`check_alignment_policy.py` OK。
- 合并：`5ae0f7a7`→`69aa064d`（Stage3 closeout）；`2d0088d5`→`359f9d0f`（Stage4 closeout）。

## 2. 阶段 4 closeout（s4-closeout681 `2d0088d5`→`359f9d0f`）
- 新 `docs/STAGE4_CLOSEOUT.md`（493 行）+ `docs/PHASE_GOALS.md` 阶段 4 加 9 行 blockquote。
- 结论：**PHASE_GOALS 字面「退出门槛」满足（带 caveat）**——数据级（3 张 tick451 gate + 6-tick）与画面级（present3）均有可复现报告 + 未闭环清单；**内部更严格 gate `ready=true` 仍未满足**（三 gate `stage4_v4_gate PARTIAL_NOT_READY`）→ 不阻塞阶段 5 开始。
  - canonical default/w2880：numeric+raw PASS 7、pending [P208]（UNTRACKED_NOT_COMPARED，best overlap 5/106）；
  - run8 oracle：numeric 8/8、raw PASS 7、raw pending [P208]（317/318；v4_idx164 rhw 0x3b140d53→0x3b140d52 1 ULP）。
- 未闭环清单：P208 1 ULP + default/w2880 P208 不可比（根因 UNKNOWN）；oracle-derived state 6/7 UNKNOWN + 1 FILE/LAYOUT；default P207 依赖 canonical overlay（hud_canvas_width 2880 v4-derived；旧 3840 → 816/868）；dword_7C84A4 pano 分支；P551 out-of-scope；Stage 5 未做；texture-slot only layer-signature、raw uv 1e-6 容差、6-tick 仅 truedefault/R505/3840。
- **新 caveat（closeout 发现）**：present3 base `b74df964`（10:19）早于 engine commit `bf8e8479`（10:27，P447 shadow-strip UV tile +77/−15；R505 P447 uv max 2.384e-7→3.576e-7，仍 raw 1536/1536）；`bf8e8479..ff7dc809` 无 crates diff。→ **present3 只是 pinned base 可复现，未在 current HEAD/canonical state 重测**；B 也用 3840 truedefault，不是 canonical 2880。

## 3. 阶段 3 closeout blockquote（s3-closeoutdoc681 `5ae0f7a7`→`69aa064d`）
- PHASE_GOALS 阶段 3 段 +43 行：「Round 680 audit closeout — 阶段 3 退出门槛按审计规则满足（带 caveat）」；证据：policy rc0、108 commits message 无图像指标、唯一新 verified sub_464C40、R666 H/480 minimap 9px 保留；caveats 4 条（policy 静态检查、R663 present 边界事件、gate 工件 gitignored、回退开关 dev-only）。
- 另加 blockquote 标 dev-only 回退开关（NFS4_RETAIL_BILLBOARD=0 / NFS4_STRF_FIX=0 / NFS4_FRD_MARKINGS=0 / NFS4_HUD_CANVAS_WIDTH 等，默认走 memory-verified 新路径）。

## 4. 阶段 5 准备（s5-plan681，report only）
- `docs/REFERENCE_ACCEPTANCE.md` 1803 行，最后改动 round176（2026-12-18）→ 基本过期：只 三图身份/尺寸、R1–R6/T1–T4/H1–H5 定性条件、5 张参考图事实 仍有效；其余 MAE/gamma/round 记录是旧 shader/旧图调参历史；drift guard 55.326/46.500/48.238 不是验收线；旧 MAE 0.538 已被 present3 取代；pairfinal.rdc_4k.png 是旧 replay 非 retail 真值。
- 逐项清单草案：有 memory 证据的（HUD main/sky/P327/P328/P447/P448/P537/P538）；部分（P208、光照/高光 specular=0、H2/H3/H5 state 依赖）；无 memory gate/数据缺口（R2 路面色调、R3 植被、T1/T2 隧道 HILLS 混凝土拱桥 vs 参考岩石明洞、T4 镜面）。
- **Stage 5 plan 要点**：必须做 final-HEAD 新 reference run——三 config（s1_road/s2_tunnel/hud_start）2730×1536、--frames 2 → `build/recon/round681/reference_final/`；同时重跑 4K present (A)/(B)（round672 脚本硬编码旧路径要复制改）。三 config 是 reference-fitted legacy rig（gamma、trees_at、tex_gain_map）→ 标注 caveat，不得回抄默认值；不得为旧 drift guard/旧 replay 回退 memory-verified shader。
- 产出：`docs/STAGE5_FINAL.md`（20 项 PASS/FAIL/DATA GAP/UNVERIFIED + memory gate 证据 + 未闭环清单 + 复现命令）。
- 报告：`build/recon/round681/s5_plan681_REPORT.md`（418 行）。

## 5. 下一步
1. **Stage 5**：final-HEAD reference run（3 configs 2730×1536）+ 4K present (A)/(B) 重跑 → 写 `docs/STAGE5_FINAL.md`。
2. Stage 4 内部 gate ready 仍 false（P208）— 不阻塞阶段 5 开始，但要保留在未闭环清单。
3. 清理 `build/tmp/wt_round681_*` 与 target。
