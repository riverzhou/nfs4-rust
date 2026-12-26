# Round 592 交接：证据重分级（verified 5618→760 名义→774），Wave1 全 20 + Wave2 前 12 函数 dump 数值对齐（15 verified / 17 partial），policy 收紧

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新零售抓帧。HEAD 前 `5c7c769d`。本轮 8 个子代并行（wave1 a–f + wave2 a–b）。

## 1. 诚实证据重分级（commit `a253b8c3`，docs `49fd1542`）

- 依用户 2026-12-21 原则 + Round591 s2-inventory-audit：**verified 现在只算证据列引用内存 dump 源**
  `DUMP_RE = dump|gstate|pairfinal|journal|golden|state\.json|oracle|inputlive|snapshot|内存` 的行。
- `tools/analysis/reclassify_ledger_evidence.py`（新，可重跑）：把原 5618 名义 verified 中 **4873 行**（证据只有合成单测/反汇编、无 dump 引用）的最后状态列改为
  `analysis_only（无 dump 引用；仅合成测试/反汇编）`；证据文字原样保留；与审计 suspicious_rows 4873 names 完全一致。证据文字未改。
- `tools/analysis/function_inventory.py`：状态新增 `analysis_only`/`partial`；summary 新增 `ledger_analysis_only_names`/`ledger_partial_names`。
- `scripts/check_alignment_policy.py`：verified 行必须含 **dump 源 token + 数字**（此前只要求任意数字）；无 dump token 的 verified 行报错。
- `tools/memory_recon/audit_out_of_scope.py`：去掉 5618 硬编码，允许 Round591 addendum 重复行/8 行 partial。
- 计数（重分级后、Wave 前）：**verified 760 / partial 5 / analysis_only 4853 / out_of_scope 751 / untouched 0**（总 6369）。
  **不得再把 5618 当 dump-verified 完成度**。`FUNCTION_ALIGNMENT.md` 顶部与 `PHASE_GOALS.md` 阶段2 状态已更新。
- 注：原 745 个“有 dump 引用”行中 69 行 dump 字样只在反引号（测试名）内；审计称最多 745 能诚实称为有 dump 数值引用。

## 2. Wave1（审计 rank 1–20）全部 20 函数 + Wave2 前 12 函数（子代并行，worktree 分支 → cherry-pick）

新模块（都在 `crates/nfs4-engine/src/retail_dump_align592_*.rs`，只在 lib.rs 加 `pub mod`；未改默认行为；每个有若干纯函数+dump 数值单测）：
`retail_dump_align592_a.rs`(w1a,14 tests)、`_b.rs`(w1b,5)、`_c.rs`(w1c,7)、`_d.rs`(w1d,5)、`_e.rs`(w1e,7)、`_f.rs`(w1f,5)、`_w2a.rs`(8)、`_w2b.rs`(6)。
`cargo test --workspace` **5325 passed / 0 failed**（log `build/recon/agent_round592/lead/cargo_test_workspace_final.log`；R591 5268 + 57 new tests）。
Wave 后计数：**verified 774 / partial 22 / analysis_only 4822 / out_of_scope 751 / untouched 0**（+14 新 verified；sub_439FE0 原 Round591 verified 行已计入；无 verified loss）。
Ledger 行由 `build/recon/agent_round592/lead/apply_ledger_rows.py` 合入；每个子代 `wave*/ledger_rows.json` 是原始草稿；报告在各 `build/recon/agent_round592/wave*/REPORT.md`。
（`sub_439FE0` 旧行+Round591 重复行已合并为一行 verified。）

### 2.1 升级为 verified 的 15 个（dump 数值断言 + 测试）

| 函数 | 子代 | 关键 dump 数值 |
|---|---|---|
| sub_469170 | w1a | pairfinal 0x5B2B90..AC 8 key == drawlist states["68"]；baseline 19 states 7 key 同（key1 差为抓取时刻）；events 43 个 key106 SetState 40 变化全 state[4]==1 |
| sub_4543D0 | w1a | stream.bin draws1..6988 22788 顶点 z==f32(f32(0.8*f32(1−rhw))+0.2) ≤1e-5（18140 逐位）；guardband x=0:112/x=3840:115/y=120:81/y=2040:55 |
| sub_454100 | w1a | 0x5B0950=1446.825927734375==projection.h, 0x5B0954=v, 0x680F98=1920/9C=1020；golden camera basis==0x828FE8+8/14/20/2C；block133 bbox 四角投影/flags |
| sub_435280 | w1a | view0: 0x655B94+0x10=133, nbdData 16 项=[0..7,128..135]；重算 PASS [0..7,133,134,135]（133 EarlyAccept, 其余 DepthAccept）、REJECT [128..132] ClipCode16，逐块==agent_round561 view0 捕获；**view1 仅捕获输出，camera 未保存→partial 备注** |
| sub_439FE0 | w1b | QueryRoad 命中链（非渲染 helper）：8/8 racer road_query_block_index==road_node>>3、block ptr=0x5E05B4+1512*block、polygon_indices_ptr=block[60]+13*cellidx、vertex_ptr=block[112]+12*index 32/32、XZ 四边内 8/8、6 个定点 normal/forward 48 分量逐位==golden |
| sub_4E1F10 | w1b | 5 个 a5=13 光源→5 对 pool 描述符（0x53AFA20…）；depth bits 5 个、rhw bits=1/f32(1/d*1.05) 5/5 逐位、scaled 色 5 个、raw 色全 ffe0e027；stream draw6979..6988 旁证。**修正：alpha 因子=256−round_ties_even(depth)（fistp），不是截断** |
| sub_4F0E00 | w1c | 0x5B0950/54==projection.h/v，0x680F98=1920/9C=1020，0x5BCFCC==light.sun_*；对象 0x5EFFD38 (a1[71]=18,[1]=0x5F47BD8,[2]=1649)；组0/4/9 89 顶点经仿射 M,q +454100 重算 x/y≤0.02px、rhw≤1e-6、flags=0；法线≤1.54e-4 |
| sub_4F0A70 | w1c | pairfinal tick559 面表 0x5F47BD8 1649 条；0x823C94/98 链表 418 条；门公式一致 1066/1649、linked 418 全通过；block0..159 的 15 条 linked(0x84/0x85)+24=0x10D4、颜色/flag 逐字段 |
| sub_481A00 | w1d | 五 dump 一致：0x726C50..5C=127.5/225.0/352.5/415.0(bits…)、0x726CFC=320、行表 (187,295,66,17)…(307,295,40,17)；0x726C20=1/0x726CF0=5/…；r592_hud_layout+r592_hud_panel_rect/r592_dialog_rows 复现 |
| sub_51A120 | w1d | gstatecheck2: 0x8539F8=3840/FC=2160、0x853A00..0C=(0,0,3840,2160)==r592_clip_rect；pairfinal/gstatecheck/inputlive* 同 VA=(0,120,3840,1920)；submit 常量 1.0f/990074285 |
| sub_537150 | w1e | 640×480 输入(231,153,234,285)→(1386,612)-(1710,936)、z bits 0x37800080、rhw 0x3F7FFF00、color 0xA0FF0000 == journal draw7403 bbox/stream 逐位；draw7394 同理；dump stale quad @0x5C2EBC == gate=0 输出 |
| sub_54B9E0 | w2a | 五 dump 0x5BD018（4F02B0 调 54B9E0(R_y,R_x) 的结果）9×f32 bits 全部逐位重现；25 个预测位 bit-exact |
| sub_454CD0 | w2a | **仅 FadeAndDraw 分支**：五份 NFS4JSTR journal nv=3 DrawMesh 26602 中 26384 个三顶点 z bits==0.8f*(1−rhw)+0.2f；79806/79806 spec low byte==0；mask/ClipFallback 仅反编译 → 记录为分支级 verified |
| sub_54BB90 | w2b | gstate racers[0..7].wheel_query_{0..3}_point 32/32 == sub_54BB90(449960 body-box corners, right/up/forward, position)：max|dx|4.77e-7 |dz|1.19e-7（y 被 439830 路高覆盖）；pairfinal racer0 dx=0,dz=7.63e-6 |
| sub_5072D0 | w2b | **仅公式 round-trip**：gstate 8 racer×3 frame=24 dump orientation matrices，5070B0 inverse→5072D0 返回同矩阵 24/24 max|d|6.20e-5（pairfinal 24 max 0.01532）；dump 无 live quaternion（cached_orientation_valid=0, quat 0）→非 traced call 输出，caveat 已写入 ledger |

### 2.2 partial（17 个）与缺口（多数是 5 份 full dump 的 gate 全为 0，需新采集/特定状态）

- **w1b**：`sub_4E41B0`（真实语义=太阳/镜头光晕 quad 发射器：1×state 0x8AA3A0 +20×0x8AA3F4；tick559 `dword_687BBC=0`、0x7C4BEC=0、0x660F70=0 → gate 关）；`sub_4D8050`（唯一 caller 4CF750 要 `dword_7C4BF4==3`，tick559=0、7C4CA0=0；全局全 0 除 4 色字 0x8F00FF00）；`sub_432FE0`（`v110=max((int)result[33],0x37800080)`→1/f32 bits 0x477fff00=65535.0；但 16/16 racer glow_mode=0、dword_681DD8=0 → 到不了；缺 glow 开启 capture）。
- **w1c**：`sub_555C10`（仅 byte_5C448C=16==dword_9EA9A8；视口 0x5C447C..88 全 0、surface=0、0x5C449C=NULL → 空视口 cols=0）；`sub_4D3CF0`（tick559 HUD ctx v70=0x7C3D68, v70+0x50=2 → 立即 return 4D4490；body globals 全 0；只验了 gate/数值）。
- **w1d**：`sub_49F990`（dump 宽度 [61,58,48,62,35] 与左对齐行 x 一致、selector 18/36、1/4 与 2/5 分支有反编译+单测；缺同帧非左对齐 (a2,width,a5)→x 观测 → partial）。注意 0x726C50/行表是 stale "Select race type:" 菜单 HUD 状态（5 dump 一致），非 frame1455 比赛 HUD。
- **w1e**：`sub_537F30`、`sub_5384D0`（五 dump `dword_729284=1` → 整个 body 被 gate 掉；无 journal draw 归属；需 gate=0 的 front-end/menu full dump 或断点）。
- **w1f**：`sub_509BE0`（每 racer shadow pass：gate 0x8287C0=8 bit0=0、ctx[0]=0、43C150=1.0→阈值 30；0x661A88[i]+0x908 8 距离 [0,14.47,…,97.11] → racer3..7 5 个；journal 5 个 4v/6i color 0x6FFFFFFF draw 1706/2274/3042/3976/4804；arena 5 descriptor 0x053DD3C0…；**旧 ledger “y 四角+0.5”误读：flt_5BEE58=0.075**。近距 racer0..2 mesh 分支/parity 未对齐 → partial）。
- **w2a**：`sub_51DC70`、`sub_538970`、`sub_51E030`、`sub_5354F0`（模板/阈值/rect/grid 数值断言但 5 份 journal 无归属输出：fade 顶点=0、rhw 0x37800080 顶点=0、1008 条另一直接 UI 路径；只栈上 Rvx 经 454E60 进 journal 会改 z→fade）。
- **w2b**：`sub_54BB10`（body 已移植；caller 只写 ephemeral render buffer，无 dump 字段；convention check 7e-6）；`sub_430450`（五 dump dword_661A7C=0，5CBD4C 4×132 全 0 → 从未进入；pairfinal planar_speed 7/8>2.0，gstate 全 0）；`sub_45C320`（五 dump 6813C4.. bias=0/结果 0/工作全 0 → 无 collision solved）；`sub_4CCCF0`（gate/输入在 pairfinal 可读，重算 dx=0.0008545, dy=2365.5774, angle=atan2(dy,dx)/(2π)−0.125=+0.124999963 turns，corners z=-2481.6873 rhw=-0.00040295 bits 0xb9d34342 → clip bit16 4/4 → 510B60 skipped，与 dword_687BC0=0 一致；无输出观测）。

### 2.3 本轮发现的旧实现问题（未改旧代码；新模块按 dump 实现）

- `retail_align_batch259::sub_4e1f10_alpha_scale` 截断公式错（应为 round-nearest-even）→ 建议修。
- `retail_align_batch258::sub_5354f0_cell_quad` 的 y 式把 cos 项写成 sin（反编译 84-98：y=cos*v12+sin*v14+a4；angle=0 应 y=220 非 200）；upgrade58 对，新模块对。
- `retail_align_batch250::sub_454100_transform` 假设 flt_5B0950/54=1.0（漏乘 ±1446.8259）；`retail_align_upgrade56::sub_435280_upgrade` 同样缺投影乘子。
- `retail_align_batch169::sub_54bb90_transform`、`retail_state_ops57::sub_54bb10`、`retail_align_batch178::sub_5072d0_quaternion_matrix`、`retail_align_upgrade37::sub_430450_upgrade`、`retail_align_upgrade43::sub_45c320_upgrade`、`retail_align_batch256::sub_4cccf0_quad/scale_color` 是 lossy sketch，未改；ledger Rust 列已指向新模块。
- sub_469170 旧 “key1 mismatch partial” 已解释为抓取时刻差（帧首 vs state68）；sub_4E1F10 alpha 修正见上。

## 3. 验证 / 文档
- `cargo test --workspace` **5325 passed / 0 failed**（+57 tests）；`check_alignment_policy.py` OK（verified774）；`check_doc_links.py` OK（修了 ledger 中 `[0x9E7FCC](x,y…)`/`result[78](+0x138)` 等 3 个被误认 markdown 链接的文本）。
- 更新：FUNCTION_ALIGNMENT.md（重分级说明 + 32 行 wave 更新）、FUNCTION_INVENTORY.md（Round592 条目）、PHASE_GOALS.md 阶段2 状态、data/function_inventory.json。
- 报告/草稿：`build/recon/agent_round592/wave{1_a..1_f,2_a,2_b}/{REPORT.md,ledger_rows.json,…}`；lead 集成脚本 `build/recon/agent_round592/lead/apply_ledger_rows.py`；测试 log `build/recon/agent_round592/lead/cargo_test_workspace_final.log`。

## 4. 下一批（自动继续）
1. **Wave2 余 8 个**（sub_50EF80, sub_527010, sub_434690, sub_4CB810, sub_543BA0, sub_4D0EF0, sub_4F36B0, sub_455870）+ Wave3/Wave4；继续把 analysis_only 转 verified。
2. **partial 的解锁**：需新采集/特定状态（dword_729284=0 的菜单 full dump、dword_687BBC!=0 光晕、7C4BF4==3、glow mode!=0、view1 mirror camera 等）——按 clean copy/late attach/IAT-only/cleanup 流程；先规划，不要无人监督破坏性操作。
3. 修旧实现 bug（2.3）并让旧单测跟新 dump 证据一致（改默认行为前需确认）。
4. Stage1 剩余 45 gap 中 44 需新采集；Stage4 debug env 仍未 promote（默认 extra 1821）；阶段4 partial、阶段5 未开始。
