# 五阶段总状态索引（Round 690，2026-12-25；Round 691–694 gate 工件刷新；Round 697 present (B) 基准更新到 s4 palette-idx split fix 后 a1fab08d；Round 698 present (B) 基准更新到 s4 slot-216 plate-atlas roster fix 后 a6999e01；Round 700 present (B) 基准更新到 s4 draw-order fix 后 7d89a802；Round 702 present (B) 基准更新到 props 相位后 7c7521dd；Round 703 present (B) 基准更新到 FLG 动画帧修复后 d51a66e9；Round 704 present (B) 基准更新到 UNORM 5/6-bit bit-replication fix 后 8c588004；Round 706–709 present (B) 基准更新到 composite discard / 预乘 UV / fog FMix / w=1、NDC TwoSum+FMA + fog_density、gate shader-NDC 判据、rival-206 x87 UV + 阴影 strip UV 后 72ea2cc3（fix 99c44949 / 5123b90d / cade9d11 gate-only / 052876b4）；Round 716 文档同步把 present (B) 基准更新到 R713/R715 后 5a9583ad（R711 9f19c12b mirror viewport、R713 3527404c TwoSum one+fma；R710/R712/R714/R715 无代码改动）；Round 721 文档同步把 present (B) 基准更新到 R719/R720 后 8fb7d72b（R716 d73039f5/409c5775/30d945d4、R717 4f41ddbb、R719 b7d108f4；R718/R720 无代码改动；R696–R720 全时间线见 TICK451_PRESENT_BASELINE））

> 基线：`3e1bbd7a`（worktree `build/tmp/wt_round690_status`，branch `round690-s5-status`）。
> 本页只是五阶段的**单页索引/快照**，不替代各阶段主文档；细节、工件哈希与复现命令以主文档为准。
>
> **整体目标仍未宣告完成。** 阶段 1/2/3 的 exit 是带 caveat 的 closeout；阶段 4 的“字面 exit
> 通过”不等于内部数值 gate `ready=true`；阶段 5 的 final 报告完成不等于参考图观感达到“最低通过”。

> **Round 742 现状（最高准则，2026-12-26；HEAD `16012af0`）**：自 R725 起，唯一验收基准是 R725 金标准双帧
> （`docs/gold_standard/tick451_countdown.png` / `tick640_gostart+2s.png`，见
> [GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)）。当前数字：
> **tick451 = 0 diff（exact_equal）**；**tick640 = 1 px `(1517,144)` 1 LSB blue（ours 44 vs gold 45）**，
> 8,294,399 / 8,294,400 像素一致，max_channel_diff 1，MAE RGB 4.019e-8（4.0187757201646094e-08）。
> 成因 = NVIDIA 对 naga FS 模块的 FMix/Pow SASS codegen 差（R741；retail glslang FS SPIR-V 注入诊断 →
> A/B both 0 exact，仅诊断、不可提交）。**双金标准 100% 尚未达成（B 不是 0）**。
> 本页下文的旧 present (B)（旧 oracle 数字）/参考图数字是历史口径，不是当前验收；数据 gate 结论未变
> （canonical default 7/7 numeric+raw PASS、pending [P208]、ready=false；本轮未重跑 gate）。
> 过程与证据见 GOLD_STANDARD §6、[HANDOFF_2026-12-21_ROUND742.md](HANDOFF_2026-12-21_ROUND742.md) 与文末 Round 742 更新注。

## 1. 五阶段总表

| 阶段 | 退出状态（R690 口径） | 关键结论 / 数字 | 主文档 |
|---|---|---|---|
| **1 — 内存 dump 彻底解析成 JSON + BIN** | **exit met**（R680 closeout） | layout **698 fields / 3508 B / 0 unknown / 0 gaps**；instance unknown 0、max gap 0；extract EXIT 0、manifest **269/269**。0 gaps 指账本闭合，不等于每个字段都是 verified（含 inferred / verified-absence）。 | [PHASE_GOALS.md](PHASE_GOALS.md)（阶段 1 与 R680 closeout）、[DUMP_COVERAGE.md](DUMP_COVERAGE.md)、[STAGE4_STATUS.md](STAGE4_STATUS.md) §5 |
| **2 — 逐函数/逐算法对齐（dump 数值验证）** | **按当前账本口径通过（带 caveat）**（R679/680 closeout） | inventory 6369 = **verified 5618** + out_of_scope 751；partial / analysis_only / untouched 全 0；`decompiled_ok` 6369/6369；ledger 唯一 verified 名 = 5618 == inventory；“verified”只算有 dump 数值断言的行。 | [FUNCTION_INVENTORY.md](FUNCTION_INVENTORY.md)、[FUNCTION_ALIGNMENT.md](FUNCTION_ALIGNMENT.md)、[PHASE_GOALS.md](PHASE_GOALS.md)（阶段 2） |
| **3 — 纯内存数据调试（横切约束）** | **审计通过（带 caveat）**（R680 audit closeout） | `check_alignment_policy.py` rc 0（5618 verified 行均有内存源 token + 数字、无图像指标 token）；R660–R679 共 108 commits 的 message 中 MAE/SSIM/PSNR/参考图/pixel/截图等命中 0。 | [PHASE_GOALS.md](PHASE_GOALS.md)（阶段 3 与硬规则） |
| **4 — 发车倒计时场景 vs 内存 dump 同帧 Vulkan** | **字面 exit 通过（closeout，带 caveat）**；内部 strict gate **`ready=false`**（唯一 numeric pending：**P208 1 ULP**） | canonical default（R688 基线）：numeric+raw PASS **7/7**（7 条）、pending **[P208]**；run8：numeric **8/8**、raw PASS 7、raw pending **[P208]**（317/318）；6-tick 每 tick 6/6 numeric+raw PASS（6 条，pending [P207,P208]）；三配置均 `PARTIAL_NOT_READY`、`missing_in_scope_pipelines=[]`、`out_of_scope=[P551]`；oracle-derived state 清单为空。 | [STAGE4_CLOSEOUT.md](STAGE4_CLOSEOUT.md)、[STAGE4_FINAL.md](STAGE4_FINAL.md)、[STAGE4_STATUS.md](STAGE4_STATUS.md) |
| **5 — 最最后核对参考图** | **final 报告完成（report-only）；参考图“最低通过”未达** | present (A) **0.247662117**（R686）/ (B) **0.715536868248**（R719/R720 = R696–R720 修复链后，最后五轮 R716 `d73039f5`/`409c5775`/`30d945d4`、R717 `4f41ddbb`、R719 `b7d108f4`；R718/R720 无 commit；base `8fb7d72b`；f64；报告 f32 0.715536892414；PSNR 38.540246168 dB、diff 8.787724 %、max 30（全帧 >16 115,458 全在云带）、abs 17,804,847；RGBA 0.536652651；band y720–960 mean 0.008283782、diff 9,811、>16 **0** / >64 **0** / max 4；车区 y960–1200 diff **0**、>16 **0**；**非云 >16=0**；非云 diff **9,812**（1→8,350、2→908、3→301、4→253，max 4）；same-run cloud ablation **1**（1→1，max 1；全帧 **2**、MAE 8.037551424e-08、max 1 / >16 0）；**除 per-run 云外 = 1 px（非 0）**；最终 2 px = naga-vs-glslang FS codegen（NV FMix SASS 降级不同；R720 retail FS 注入 → 全图 0 diff，仅诊断；naga-only 7 变体无解）；R715 0.715538355195 / 728,920 / 9,836、R709 0.715550893776 / 728,972 / 9,857、R704 0.715688738、R703 0.717470060、R702 0.718199428、R700 0.720658115、R698 0.720844184 与 R697 0.721166651、R696 0.723110653、修前 0.795548603、R686 v6d 1.024205769 为历史对照，[TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)）（report-only，非 PASS，不是参考图对照）；参考图 MAE **53.018380 / 40.629711 / 41.529386**（`s1_road` / `s2_tunnel` / `hud_start`）；20 项 memory-gated：PASS 4 / PARTIAL 8 / DATA GAP 2 / UNVERIFIED 4 / CLOSED 2（PASS ≠ 参考观感通过）。 | [STAGE5_FINAL.md](STAGE5_FINAL.md) |

## 2. 关键数字速查

- **Stage 1 layout**：698 / 3508 / 0 / 0；Racer 552 fields / 2772 B / 0 unknown / 0 gaps；
  CameraPose 68/400/0/0、RacerInfo 25/112/0/0、AgentBlock 19/104/0/0、FogRegion 18/36/0/0、
  VRoad 16/84/0/0。
- **Stage 2 账本**：**5618 verified**（751 out_of_scope，合计 6369；partial / analysis_only /
  untouched 0）。
- **Stage 4 gate**：canonical default numeric+raw PASS **7/7**（P207,P327,P328,P447,P448,P537,P538），
  pending **[P208]**；run8 numeric 8/8、pending []、raw PASS 7、raw pending **[P208]**（P208
  numeric 106/106 tris、318/318 v，raw 317/318）。P207 composite **1008/1008**、raw **3024/3024**；
  hud_main 868/868、sky 132/132、fade 8/8。三配置 `stage4_v4_gate PARTIAL_NOT_READY`、`ready=false`。
  committed [round678_canonical_gate_result.json](data/round678_canonical_gate_result.json) 是 **R693
  gatespec693 canonical gate 工件**（sha256 `0f745396…`；Round 694 刷新，= `build/recon/round693/s4_gatespec693_canon_gate.json`，75,594 B），
  现有数值/状态与 R691–R693 committed 的 R689 verify 工件（`5702abb2…`）0 diff；相对旧工件差异仅 `/inputs/trace`
  + 36 个 per-process pipeline hash + 10 个 `spec_semantics` 文案 + 20 个新 `v4_specular*` leaf；trace `077a1dac…`
  （`build/recon/round692/s4_gammadef692_canon_actual.bin`）；R689/R688/R686 工件仍在 gitignored 的
  `build/recon/round689/`、`round688/`、`round686/`）。
- **oracle-derived state 清单为空（7/7 已解决）**：`hud_canvas_width` 不再是 state（物理屏宽 3840
  直读，marker 0.75 = THRASH driver `(H/480)/(W/640)`）；`rival_primary_k` → R685 整数 HSV 公式
  （非 state）；`hud_opponents.name` / `hud_map_mode` / `hud_best_lap_ticks` / cloud grid →
  R683 同 run tick451 memory-verified（per-run，不可跨 run 套用）；`rival_extra_parts` → R688
  `rival_extra_part_mask_from_state(depth, car_catalog_id)`（overlay/env 字段已删）。
- **Stage 5**：present (B) 基准为 **R719/R720** = R696–R720 修复链后（最后五轮 R716 `d73039f5`/`409c5775`/`30d945d4` + R717 `4f41ddbb` + R719 `b7d108f4`；R718/R720 无代码改动；base `8fb7d72b`）：RGB MAE **0.715536868248**（f64；报告 f32 0.715536892414；int16-diff f64，total abs 17,804,847）/ PSNR **38.540246168 dB** / diff **728,889 px / 8.787724 %** / max **30**（全帧 >16 **115,458** 全在云带；RGBA MAE 0.536652651；MSE 9.100300725）；HUD 框 y1680–2160 x0–480 **0 diff**；band y720–960 mean **0.008283782** / diff **9,811** / max 4 / >16 0；**band y960–1200 diff 0**；y0–240 1；全帧 >16 115,458 全在天空带（云）、>64 0；**非云 >16=0**；非云 diff **9,812**（1→8,350、2→908、3→301、4→253，max 4；9,811 是 per-run 云尾巴 + 1 个 FS px）；same-run cloud ablation **1**（1→1，max 1；全帧 **2**、MAE **8.037551424e-08**、max 1 / >16 0）；**除 per-run 云外 = 1 px（不是 0）**。
  **R716**（`d73039f5`/`409c5775`/`30d945d4`）：vertex color/spec **B8G8R8A8_UNORM** + fogColor `/255`→×(1/255) + sky/state15/fallback 同改 + UV eps guard → 46→24（41/25/24）、base 9,814。
  **R717**（`4f41ddbb`）：tick451 cloud overlay 的 **v** 用参考帧 RDC VB 位型（一个 scroll step，312/312 bit-equal）→ 24→3。
  **R718**（0 commit）：归因订正（**Vulkan 标准 8× sample 表**；385 的 18 顶点 18/18 bit-equal；FS 输入 bit-equal；不是 coverage）。
  **R719**（`b7d108f4`）：无 provenance 的 leftover XObj batch 进 props 深度桶 walk → 3→1（只 `(1787,176)`）、all 2、max 1、MAE 8.037551424e-08、cloud sha `dbf32b12…`、base 非云 9,812。
  **R720**（0 commit）：最后 2 px = **naga-vs-glslang FS codegen**（NV **FMix SASS 降级**不同）→ 全图 0 diff 只在 retail FS 注入诊断（sha `cb73fbbb…`；不可提交）、naga-only 7 变体无解。
  **gate 仍 7/7 numeric+raw PASS、pending [P208]、raw pending []、ready=false**；R719 tests `nfs4-engine --lib` **281 passed**、`nfs4-gfx --lib` **24 passed**；R721 未跑 cargo/workspace test。
  R696–R720 全时间线、历史对照与工件见 [TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)。
  `s1_road` 重复 run 非逐像素确定：14 次 run = 7 个变体，
  MAE 范围 53.017319..53.034225，53.018380 是 canonical 第一次 run。

## 3. 未闭环清单 / 必须一起读的 caveat

1. **P208 的 1 ULP（唯一 numeric pending）**。canonical default / w2880：P208 仍
   `UNTRACKED_NOT_COMPARED`（best overlap 5/106、`counts_equal=false`），不是 numeric PASS。
   run8：numeric PASS 106/106 tris、318/318 v，raw **317/318**；唯一坏点 v4_idx 164 ↔ eng_idx 163，
   rhw `0x3b140d53` vs `0x3b140d52`（1 ULP），u/v 各 1 ULP（仍在 1e-6 容差内），z/color exact。
   **Round 690 配对审计（`s4-p208pair690`，只读）**：106 个 canonical-XY 三角形 key 在 v4 与
   engine 两侧各自唯一，`canonical_ambiguous_keys=0`、tiebreak changed/fallback pairs=0；v4 164
   的唯一 partner 就是 eng 163。放宽到任意顶点双射，raw-exact 上限也只有 **317/318**，当前配对
   已是可达最优。→ **不是 gate 配对 bug；不改 gate、阈值、配对或 raw 判据。** 差异是真实单顶点
   1-ULP 浮点数据；该顶点的 y/v/rhw 与浮点计算链仍未闭环。结论不是“gate 全过”，也不是
   “P208 已解决”。（报告：`build/recon/round690/s4_p208pair690_REPORT.md`，gitignored。）
2. **参考图观感未达门槛**。R686 三张全帧 MAE 40.630–53.018 / 255、PSNR 11.09–13.75 dB、
   SSIM(gray) 0.484–0.540；candidate 全帧平均比 reference 暗 31–48 级；定性 R1–R6 未通过、
   T1/T2/T4 未通过或未验证、H1/H3 定性通过、H2/H4/H5 部分。**report-only，无阈值，不参与 gate，
   不用于调参。** 三个 reference config 是参考图拟合的 legacy rig，不是 memory-verified default。
3. **legacy `s1_road` 镜像 = 过期参考机位，不是 engine bug**（R683 `s5-mirror683`）。
   `configs/s1_road.yaml` 的 `static_cam` 最后改于 `1ba7e46d`，早于 `be7c0c31` 按内存 dump 把主 3D
   视角修正为 retail 屏幕右方向（vp 乘 scale(-1,1,1)）；旧机位是在镜像渲染器上以“黄线必须在右”
   扫出来的，因此现在左右镜像。**不回退主 3D flip，不用 `NFS4_NO_FLIP_X=1`**；Stage 5 把 `s1_road`
   记为 stale legacy rig / known expected mirror，不当作 R1 构图回归依据。canonical default 没有
   镜像：tick451 vs retail MAE 1.0509，整帧横翻后 19.5404。
4. **specular 不是缺口**（R683，M2 撤回 / CLOSED）。retail tick451 **539/539** draws 的 flags bit3
   全 clear；engine flags 逐 pipeline 相同 → 全组 `engine_specular_enabled_vertices=0`，与 retail
   一致，无 per-vertex specular。spec 字段非零是未启用字段（高位未初始化；bit3 clear 时 shader 不读）。
   T4 的 PASS 只指 specular-enable 语义与 retail 一致，**不指参考观感**；R6 仍 PARTIAL（缺最终
   像素级 lighting gate）。
5. **P551 是 out-of-scope**：fullscreen presentation blit（v4 draws/tris/verts 0/0/0），
   `UNTRACKED_NOT_COMPARED`，`out_of_scope_pipelines=[P551]`；`missing_in_scope_pipelines=[]`。
   `ready=true` 仍要求 8 条 in-scope 全部 numeric + raw PASS，P551 不参与也不掩盖任何缺口。
6. **pano 高半区支路未实现**：`dword_7C84A4 != 0` 的支路无 tick451 dump 证据（该 dword=0），
   目前只实现 else 分支 → M4 UNVERIFIED；不能写“天空全部闭合”。
7. **HILLS 数据缺口 / 无最终像素 gate**：R3 成排树（有图标无树几何，`trees_at` 是 legacy 拟合）、
   T1 岩石明洞（HILLS 是混凝土拱桥/拱顶）；R2 路面色调、T2 洞内曝光、R4/R6 最终像素级光照无
   memory gate。以上是 DATA GAP / UNVERIFIED / PARTIAL，不能用 memory PASS 或截图压过去。
8. **Stage 2/3 caveat 不得省略**。Stage 2：`sub_44DFD0` mixed-status（gstate 8/8；pairfinal 3/8
   partial-lag）；5624 条 verified 表行中 205 条仍有“缺口/未观测”字样，43 条只由合成 oracle 覆盖；
   verified 中 4240 条 taxonomy `category=unknown`；5624 verified 行 vs 5618 唯一名（6 个重复名，
   17 个旧 `analysis_only` 残留行）；policy 是静态字符串/数字检查。Stage 3：policy 静态检查不运行
   测试；R663 曾用 present 失配定位 worktree HUD 纹理路径 bug（确定性修复有单测，属边界事件）；
   stage-4 gate 工件多在 gitignored `build/recon/`；R660–R669 一批默认开启的回退开关属 dev-only。
9. **其它口径**：Stage 1 的 0 gaps 不反推 Stage 4 全过（最后 9 个 Racer gap 是 6 inferred +
   12 verified-absence/reset-only）；6-tick 只覆盖 truedefault/R505/3840 的 6 个 tick，每 tick 仍
   pending [P207,P208]，不是 8 条全过；旧 default（v6d overlay、3840）的 P207 FAIL 是历史对照；
   present (A) 的 oracle 是旧 `nfs4-thrash` replay、(B) 的 truedefault 仍有 state caveat；
   纹理槽只在层签名层面比较；raw 判据的 UV 用 1e-6 容差（R709 后 P328/P447 uv_affine 已 0 ULP）；
   x/y NDC 的旧 raw 判据不计入（R708 起另有 shader-semantics NDC 硬判据 `shader_ndc_reference_exact`，
   full-viewport PASS）；per-run memory-verified 值不能跨 run 套用。

## 4. 本轮（R690）范围

只新增本索引页；同轮的 P208 配对审计是只读审计（未改 gate/阈值/配对，无源码改动）。
本页不重跑 gate/present/参考图、不启动游戏、不跑 cargo。**整体目标仍未宣告完成**，
下一次状态变化应回到阶段 4 的唯一 numeric pending（P208）与阶段 5 的参考图观感。

---

## Round 695 结案注（2026-12-25）

按 `docs/PHASE_GOALS.md` 的五阶段 exit 条文，五阶段交付均已完成/满足（各带已列 caveat）：
Stage1 exit met（698/3508/0/0；extract EXIT 0）、Stage2 按账本口径通过（6369=verified 5618+oos 751；
ledger 5618 唯一 verified）、Stage3 审计通过（policy rc0）、Stage4 字面 exit 通过（STAGE4_CLOSEOUT；
内部 strict gate 仍 `ready=false`、唯一 numeric pending P208 1 ULP）、Stage5 final 报告完成
（STAGE5_FINAL；参考观感未达最低通过）。

**结案时仍列明的未闭环差异（不声称已解决）**：P208 1 ULP（rhw 0x3b140d53 vs 0x3b140d52；R690 证
pairing 最优 317/318、非 gate bug）；参考图观感未达最低通过（darker 已归因 legacy config gamma，
其余 R3/T1 等为 HILLS 数据缺口）；11 个 pano 高半区支路、P551 out-of-scope、Stage2 201 条
trailing caveat（已分类）等。**整体重建仍有这些差异；本 goal 按五阶段 exit 条文结案。**

## Round 697 更新注（2026-12-25）

present (B) 基准在 HEAD `a1fab08d`（s4 palette-idx split fix，commit `d59b8437`）重跑为
**0.721166651** / PSNR 38.472363 dB / diff 774,214 px 9.334177 % / max 106；band y960–1200
mean 0.011253、share 0.173 %、diff 18,381、>16 102、>64 7（R696 s4fix 0.723110653 / 0.441 % /
455 / 233）。R696 新出现的 349 个 >16（BMW5 325 + FF50 24）全部清零；剩余 102/7 为 pre-R696
旧残差的严格子集（bbox x1827..2150 y962..1064；topmost P327 78 / P447 24，>64 = P327 7），
非 palette idx、未归因。根因/修复：rival livery 两个 index——C10/C11/alpha 用 nearest-paint
palette idx（`sub_4EF920`→`sub_4EF310`），C12/mask 用 `RacerInfo+0x6C` driver id
（`sub_508610`→`sub_40A500`；name→driver id 来自 `0x5ABC80` 16 行 names；R697 roster tick451
name→+0x6C 8/8，R683 7/7，pairfinal 8/8；R505 反推一致）。gate 不变：canonical default
numeric+raw PASS 7/7、pending [P208]、ready=false；`cargo test -p nfs4-engine --lib` 274 passed。
present 仍 report-only，不参与 gate。

## Round 698 更新注（2026-12-25）

present (B) 基准在 HEAD `a6999e01`（s4 slot-216 plate-atlas roster fix，commit `51101dca` →
`a6999e01`；base `60ea865c`）重跑为 **0.720844184** / PSNR 38.476477 dB / diff 773,983 px
9.331392 % / max 106；band y960–1200 mean 0.008353、share 0.129 %、diff 18,154、>16 29、>64 0
（R697 0.721166651 / 0.011253 / 0.173 % / 18,381 / 102 / 7）。根因/修复：P327 的 4 个后牌照 quad
（draw 218/215/209/206）采样 `runtime:216` 128×128 plate-name atlas，内嵌 atlas 是 pairfinal
journal GPU shadow（cell 按 pairfinal roster `[River,Ace,Bogey,Scream,Bully,Gotcha,Sleepy,Wild 1]`），
而 tick451 same-run roster 是 `[River,Ace,Scream,Gotcha,Bully,Sleepy,Bogey,Wild 1]` → 字画错
车手（cell2 engine BOGEY vs oracle SCREAM）；oracle draw 457 → image 7259（128×128，8 mips，
sampler 159 CLAMP）mip0 cell 1..7 即 tick451 roster。fix：`crates/nfs4/src/main.rs` 从 overlay
`hud_opponents` 设 `NFS4_CAPTURED_RIVAL_ROSTER_NAMES`；`crates/nfs4-engine/src/lib.rs` alloc
`runtime:216` 时调 `retail_runtime_layers::runtime_plate_atlas_for_roster()`
（`RUNTIME216_PAIRFINAL_CELL_NAMES`）重排 8 个 cell（cell0=River；缺名/未知→旧 static）；新单测 1 个；
`cargo test -p nfs4-engine --lib` **275 passed**。R697 的 102>16/7>64 中 73>16 是 4 个车牌 quad
（修后 49 px 全 ≤1 level）；剩余 29 = P447 24（draw 196 18 / 197 5 / 195 1）+ P327 draw126 5，
顶点 bit-exact、sampler/mip/MSAA 同，**UNKNOWN 未归因**。gate 不变：canonical default
numeric+raw PASS 7/7、pending [P208]、ready=false；present 仍 report-only，不参与 gate。

## Round 700 更新注（2026-12-25）

present (B) 基准在 HEAD `7d89a802`（s4 draw-order fix，worktree commit `97c25601` → 合入
`7d89a802`；base `a921664c`）重跑为 **0.720658115** / PSNR 38.478524 dB / diff 773,771 px
9.328836 % / max 106（R698 0.720844184 / 38.476477 dB / 773,983 / 9.331392 %）。band y960–1200
mean **0.007236**、share **0.112 %**、diff **18,016**、**>16 0**、>64 0、pixel-max 6
（R698 0.008353 / 0.129 % / 18,154 / 29 / 0 / 58）。根因/修复：R699 已把 R698 残余 29 个 >16
全部归因 draw order（24 px 标线顺序 + 5 px 深度顺序）；R700 按 oracle 静态 block run + FRD
`block[133].nbdData` 表读出 `block_order = nbdData 表序 filter view0_pass` →
`0,1,2,3,4,5,6,133,134,135,7`，每 block 内 static 按 texture 升序，然后 chunk-6 标线 per-row
`centre(slot7)→edge(slot1)`；fix：`crates/nfs4-assets/src/track.rs` 加 `TrackBatch.block` /
objects 独立 `obj_buckets` / 每 `(block,texture)` 一个 batch（不再 250 m cell 合并），
`crates/nfs4-engine/src/lib.rs` `build_frd_marking_rows` per-row、`scene_order` sector 规则、
TRF2 depth-sort 修正；commit `97c25601`→`7d89a802`（2 files +214/−25）；engine lib 测试
**275 passed**；4K trace **883 draws / 10,050 tris**（base 640 / 10,050；三角形集合不变）。
**残余（不能写“只剩云”）**：**y720–960 仍有 689 个 >16（share 0.616 %，其中 >64 97，
bbox x1683..2254 y864..950，起步倒计时灯区域），尚未归因 UNKNOWN**；R698 该带已有 728 个 >16；
全帧 >16 = **116,149 = sky 115,460 + 灯区 689**，全帧 >64 = 97；y960–1200 还有 18,016 个 >0 的
1–6 级差；云带 y240–480 64.308 % / y480–720 34.861 %（合计 99.169 %）未归因闭合；中段 props 相位
未复现 oracle 顺序。gate 不变：canonical default numeric+raw PASS 7/7、pending [P208]、
ready=false；`engine_draws` P327 248→331、P447 3→163（拆 batch 的预期结果），matched tris/verts/
raw exact 逐项相同。present 仍 report-only，不参与 gate。

## Round 702 / 703 更新注（历史；2026-12-25，被下方 Round 704 更新注取代）

present (B) 基准在 HEAD `d51a66e9`（R703 FLG 动画帧 fix `50013486` → `d51a66e9`，base
`7c7521dd`，5 files +155/−46；其前 R702 props 相位 fix `f8dd5a82` → `7c7521dd`，base
`8ee34ebf`，2 files +144/−15）重跑为 **0.717470060** / PSNR **38.539274 dB** / diff
**772,723 px / 9.316201 %** / max **30**（RGBA MAE 0.538102545；MSE 9.10233872653035；
total abs 17,852,951）。R702 0.718199428 / 38.530108 dB / 773,086 px / 9.320578 % / max 69；
R700 0.720658115 / 38.478524 dB / 773,771 px / 9.328836 % / max 106；R698 0.720844184
等为历史对照。band y720–960：mean **0.0112359**、share **0.174 %**、diff **16,658**、
>8 0、**>16 0**、**>64 0**、max **6**（R702 0.0178002 / 0.275 % / 17,021 / 225 / 2 / 69；
R700 0.039928 / 0.616 % / 17,706 / 689 / 97 / 106）。y960–1200 仍 mean 0.007236 /
share 0.112 % / diff 18,016 / >16 0 / max 6。

**R702 props 两条规则**：① **排序 = 4000 档 view-z 深度桶**：`sub_523520` 用 record 的
平均 view-space z 入 `clamp(int((avg_z − a2 + 6.0) * 8.0), 0, 3999)`，a2 四条 chunk 链表 =
**0 / 10 / 6 / 0**，`sub_523810(a1=1)` 从 bucket **3999→0（远→近）**、桶内追加序；两个全局
horizon 对象 append list2 末尾并 clamp 3999 → 最先画。② **分类 = material flags bit4**
（`mat[8]&4`）：解码纹理有 alpha==0 texel → `sub_532920`/`sub_530430` 置位、`sub_5334F0`
写 `mat[8]|=4; mat[9]=0xFF`，不是名字启发式（pairfinal 42 项 = oracle props 名集合、不含
STRF；FSH 复算 148/152）。改 `crates/nfs4-assets/src/track.rs`（`texture_cutout` →
`alpha_test`）与 `crates/nfs4-engine/src/lib.rs`（`retail_props_sorted`：per-block 静态段排除
cutout，全部 block 后 `alpha_test || horizon` 按平均 view-z 降序、horizon pin 前、stable）。
band >16 **689→225**、>64 97→2、MAE 0.720658115→0.718199428。

**R703 FLG 动画帧**：`sub_434690` 在 `animflags != 0 && texflags & 0x20 == 0` 时
`material = raw + (dword_853B5C / (animflags>>3)) % (animflags&7)`；HILLS 仅 2 个
`animflags=43` 的多边形（block0 chunk7 poly1、block1 chunk7 poly20；raw 59，texflags 0x8000）
→ step 5 / count 3；**tick451 → (451/5)%3=0 → content 59 = FLG1**（不是 Round309 硬编码的
FLG3/61；RDC image 1036 与 FSH 59 **1024/1024 texel** 全等，FLG3 差 353 texel）。
`TextureAnim{raw,step,count}` + `TrackBatch.anim` + `Batch.anim` + draw loop 用
`sim_clock.ticks()` 解析 `tex_key="tr:{content_at(tick)}"`（`track.rs` / `scene.rs` / `lib.rs` /
`retail_runtime_layers.rs` / `retail_variant.rs`）。band >16 **225→0**、>64 **2→0**、
MAE **0.717470060**、band mean 0.0178002→**0.0112359**、diff 17,021→**16,658**、max 69→6；
全帧 diff 773,086→772,723、max 69→30；R702→R703 PNG 差分 382 px（bbox 1681..1754 × 864..885，
全在 y720–960）。tests `nfs4-assets --lib` 44 + `nfs4-engine --lib` 275 passed。

**残余（不能写“只剩云”或“0 差异”）**：全帧 >16 = **115,460 全在天空带**（云 per-run：
y240–480 90,487 + y480–720 24,973），全帧 >64 0、max 30；**非云 >16=0、>8=0、>4=8**，
但**非云 diff 52,474**（max 6；**1→50,987**、2→923、3→303、4→253、5→3、6→5），其中
**diff=1 的 50,987 px 待归因**（已由 R704 s4-diff1 解决：UNORM 5/6-bit bit-replication，见下方 Round 704 更新注）。band share：y0–240 0.013 %、y240–480 64.594 %、
y480–720 35.016 %（云带合计 99.610 %）、y720–960 0.174 %、y960–1200 0.112 %、
y1200–1440 0.075 %、y1440–1680 0.005 %、y1680–1920 0.011 %、y1920–2160 0.000 %；
HUD 框 MAE 0.001509 / share 0.0058 %。props 相位顺序与 FLG 动画帧已按反编译/内存/RDC 规则
复现，不再列为“未复现”。gate 不变：R703 gate（`build/recon/round703/r703_anim_gate.json`，
sha256 `e92fae58…`）numeric+raw PASS **7/7**、pending **[P208]**、raw pending []、ready=false，
与 R702 gate numeric/status leaf 逐项相同（只 inputs 路径 + pipeline hash 不同）；present 仍
report-only，不参与 gate，未按参考图调参；(A) 与参考图仍是 R686 数字。

## Round 704 更新注（2026-12-25；Round 705 文档同步）

present (B) 基准在 HEAD `8c588004`（R704 UNORM 5/6-bit bit-replication fix `1a7ed03a` → `8c588004`，
base `d51a66e9`，4 files +219/−22；lead test fix `8c588004` 1 file +6/−1，只把 round320 tint 测试的
journal 期望也应用 `journal_snapshot_replication_fix`）重跑为 **0.715688738**（report/commit 的
f32 mean 0.715688770）/ PSNR **38.540124 dB** / diff **732,217 px / 8.827848 %** / max **30**
（RGBA MAE 0.536766553；MSE 9.10055764531893；total abs 17,808,626；R703 0.717470060 /
38.539274 dB / 772,723 / 9.316201 % / max 30，R702 0.718199428 / 38.530108 dB / 773,086 /
9.320578 % / max 69，R700 0.720658115、R698 0.720844184 等为历史对照）。band y720–960：mean
**0.0090744**、share **0.141 %**、diff **11,834**、>16 **0**、>64 **0**、max **6**（R703：
0.0112359 / 0.174 % / 16,658）；y960–1200 mean **0.000141421** / share **0.002 %** / diff **352** /
>16 0；y0–240 diff **105**；HUD 框 y1680–2160 x0–480 **0 diff**。

**R704 4 步**：① `crates/nfs4-assets/src/fsh.rs::expand5`：`round(v*255/31)` → **`(v<<3)|(v>>2)`**
（GPU UNORM5 bit replication）；② `crates/nfs4-engine/src/retail_car_tint.rs::expand5`（HSV→ARGB1555
车漆 livery 输出）同改；③ `crates/nfs4-engine/src/lib.rs` 新增
`journal_snapshot_replication_fix(rgba)`，`alloc_png_texture` 上传前把 round 解码的 HUD journal
快照（slot_0217 + 21 张 mirror snapshot，22/36 张 5-bit；4444 的 slot0000/0219 与 8 张全梯度不动）
还原成 replication；④ slot-216 车牌 atlas 在 roster 重排后、上传前套同一逆变换（565：R/B 5-bit、
G 6-bit）。**证据**：same_run.rdc image 1036（FLG1）replication **0 差**（round 54 px / 84 ch /
max 1；`q<<3` 354 px / 1,055 ch / max 7）；image 7259 mip0 逆变换后 **16,384/16,384 texel 全等**
（R698 round 快照曾差 4,268 px）。R327 的 round 依据是 journal PNG 快照；R704 证明那些 PNG 是
round 解码的快照，不是 GPU 最终采样值。**结果**：非云 diff 52,474 → **12,466**（1→10,984、2→918、
3→303、4→253、5→3、6→5，max 6；>4 8、>8 0、>16 0）、MAE 0.717470060 → **0.715688738**、
band y720–960 mean 0.0112359 → **0.0090744**、全帧 diff 772,723 → **732,217**、band y960–1200
18,016 → **352**、y0–240 1,979 → **105**；全帧 >16 **115,460 不变**（全在云带）、>64 0、max 30。
**残余 12,466 归因**：12,456 被 sky-gradient quad（1×1）几何覆盖、11,916 被 cloud-texture quad
覆盖、两者都不覆盖（非天空）只有 **10 px（P207 HUD）** → 是 240–720 云带同一套天空绘制的尾巴；
`NFS4_NO_FOG=1` 只有 2,658 / 12,466 变化，排除 fog rounding。gate 不变：R704 gate
（`build/recon/round704/r704_final_gate.json`，sha256 `2514d573…`）numeric+raw PASS **7/7**、
pending **[P208]**、raw pending []、ready=false；与 R703 gate 的 numeric/status leaf 逐项相同
（只 inputs 路径 + pipeline hash 不同）。tests `nfs4-assets --lib` **45 passed / 1 ignored** +
`nfs4-engine --lib` **278 passed**。present 仍 report-only，不参与 gate，未按参考图调参；
(A) 与参考图仍是 R686 数字。只读复核：`build/recon/round705/s5_docs704_stats.json`
（`23d54832…`，36/36 checks）。

## Round 710 更新注（2026-12-25；R706–R709 修复后 present (B) → R709）

present (B) 基准在 HEAD `72ea2cc3`（R706–R709 修复后）重跑为 **0.715550893776**（f64；报告 f32
0.715550899506）/ PSNR **38.540099 dB** / diff **728,972 px / 8.788725 %** / max **33**（仅云带
3 px；RGBA MAE 0.536663170；MSE 9.100609648；total abs 17,805,196）；HUD 框 0 diff；
band y720–960 mean **0.008286675** / diff **9,814** / max 4 / >16 0；y960–1200 diff **3**；
非云 diff **9,857**（1→8,394、2→909、3→301、4→253，max 4）；same-run cloud ablation **67**
（1→66、2→1；全帧 119,938，MAE 0.008038234897）；全帧 >16 **115,461 全在天空带（云）**、>64 0，
其中 3 px（(175,444) d33、(171,446) d32、owner 535；(185,452) d31、owner 437）是 R707 NDC 精确化后
翻的 MSAA 8× 采样 tie（UNKNOWN，未回退；不影响非云）。**R706 `99c44949`**：composite discard /
预乘透视 UV / fog FMix / gl_Position.w=1 → same-run cloud 非云 2,676→760、base 12,466→10,550、
base MAE 0.715688765→0.715576453、cloud MAE 0.008183192→0.008064156。**R707 `5123b90d`**：
NDC TwoSum+FMA 补偿 + fog_density f32 0x3b808081 → 760→68（base 9,858、MAE 0.715550900）。
**R708 `cade9d11`**（gate-only）：shader-semantics NDC 硬判据，旧公式反事实 27,104/29,178 FAIL；
4K PNG 与 R707 逐字节相同；68 px 归因（mirror 22 = journal 快照 RDC 无几何 UNKNOWN；397/386
uvAffine 1–3 ULP 线索；云带 3 px = MSAA tie）。**R709 `052876b4`**：rival-206 UV 链 x87 顺序 →
f64（`sub_54B9E0/54BB10/4F09D0`；P328 5,415/5,415 0 ULP）、slot11 阴影 strip UV 按
`sub_509BE0/509AB0/5092F0` 重写（P447 1,536/1,536 0 ULP）；非云 68→67、base 9,857；
`(1941,997)` 清零、无新坏像素；386 的 UV 已闭但 2 px 未消 → UNKNOWN；tests `nfs4-engine --lib`
**281 passed**。**gate 7/7 numeric+raw PASS 不变、pending [P208]、raw pending []、ready=false**；
present 仍 report-only，不参与 gate，未按参考图调参；(A) 与参考图仍是 R686 数字。
只读复核：`build/recon/round710/s5_docs709_stats.json`（`34a57815…`，38/38 checks）。

## Round 716 更新注（2026-12-26；R710–R715 修复后 present (B) → R713/R715）

present (B) 基准在 base `5a9583ad`（R713/R715；R711 `9f19c12b`、R713 `3527404c`）重跑为
**0.715538355195**（f64；报告 f32 0.715538382530）/ PSNR **38.540245535 dB** / diff **728,920 px
/ 8.788098 %** / max **30**（全帧 >16 **115,458** 全在天空带（云）、>64 0；RGBA MAE 0.536653766；
MSE 9.100302051；total abs 17,804,884）；HUD 框 0 diff；band y720–960 mean **0.008286675** / diff
**9,814** / max 4 / >16 0；y960–1200 diff **3**；y0–240 2；非云 diff **9,836**（1→8,373、2→909、
3→301、4→253，max 4）；same-run cloud ablation **46**（1→45、2→1，max 2；全帧 119,886，MAE
0.008025696501，max 2 / >16 0）；R709 0.715550893776 / 728,972 / 9,857 为历史对照。**R710**
（无 commit）逐项排除 fragment/pipeline 候选（45 px `.5`-boundary + 22 mirror UNKNOWN）。**R711
`9f19c12b`**：mirror 快照改回全帧 viewport + journal 全局 px（删 `set_logical_rect`；oracle NDC
972/972 vs 局部 0/972）→ 21/22 修掉、owner 789 新 23 px，净 67→69；gate mirror 进入 full-vp
shader-NDC（P327 18,921→19,665、P448 60→84）。**R712**（无 commit）：oracle DebugPixel 取到 draw
789 中间量；ours capture 失败 → UNKNOWN。**R713 `3527404c`**：NVIDIA 把 `ndc_from_px` TwoSum 的
`e` 重结合为 0 → `Push.one`（offset 84，运行时 1.0）+ 显式 fma；`renderer.rs::draw_range` 写
`data[84..88]=1.0`；非云 69→46、全帧 max 33→2 / >16 0、base 9,836 / MAE 0.715538383。**R714/R715**
（无 commit）：opaque 20 px 全贴 `k+0.5` 边界（0.0010–0.0554/255）；5 px（3185,1166；3707,1415；
1068,1858；1447,1907；2076,2001）resolve 后已是我们的 PNG、8/8 MSAA sample 已相等且是 8-bit，写回
= `round(floor(f·4096)·255/4096)` **60/60**（oracle 同规则；shader nearest 反证 46→1,060,778 px）；
剩余 46 = outColor 1–5 ULP（fog/gamma/prepow 链）→ 下一步 shader 指令级对齐，**UNKNOWN / partial**。
**gate 7/7 numeric+raw PASS 不变、pending [P208]、raw pending []、ready=false / PARTIAL_NOT_READY**；
present 仍 report-only，不参与 gate，未按参考图调参；(A) 与参考图仍是 R686 数字。只读复核：
`build/recon/round716/s5_docs715_stats.json`（`f96ce7ae…`，33/33 checks）。

## Round 721 更新注（2026-12-26；R696–R720 修复链后 present (B) → R719/R720）

present (B) 基准在 base `8fb7d72b`（代码基线 R719 `b7d108f4`；R716 `d73039f5`/`409c5775`/`30d945d4`、R717 `4f41ddbb`、R719 `b7d108f4`；R718/R720 无 commit）重跑为
**0.715536868248**（f64；报告 f32 0.715536892414）/ PSNR **38.540246168 dB** / diff **728,889 px
/ 8.787724 %** / max **30**（全帧 >16 **115,458** 全在天空带（云）、>64 0；RGBA MAE 0.536652651；
MSE 9.100300725；total abs 17,804,847）；HUD 框 0 diff；band y720–960 mean **0.008283782** / diff
**9,811** / max 4 / >16 0；**y960–1200 diff 0**；y0–240 1；非云 diff **9,812**（1→8,350、2→908、
3→301、4→253，max 4）；same-run cloud ablation **1**（1→1，max 1；全帧 **2**、MAE
**8.037551424e-08**、max 1 / >16 0）；**除 per-run 云外 = 1 px（不是 0）**。

**R716–R720**：R716 `d73039f5`/`409c5775`/`30d945d4`（vertex color/spec **B8G8R8A8_UNORM**；
fogColor `/255`→×(1/255)；sky/state15/fallback 同改；UV eps guard）→ 46→24、base 9,814。
R717 `4f41ddbb`（tick451 cloud overlay **v** 用参考帧 RDC VB 位型，一个 scroll step）→ 24→3。
R718（0 commit）：归因订正（**Vulkan 标准 8× sample 表**；385 的 18 顶点 18/18 bit-equal；FS 输入
bit-equal；不是 coverage）。R719 `b7d108f4`（无 provenance 的 leftover XObj batch 进 props 深度桶
walk）→ 3→1（只 `(1787,176)`）、all 2、max 1、MAE 8.037551424e-08、cloud sha `dbf32b12…`、base
非云 9,812、MAE 0.715536868248（f32 0.715536892414）、all 728,889。R720（0 commit）：最后 2 px =
**naga-vs-glslang FS codegen**（NV **FMix SASS 降级**不同）；retail FS 注入 → **全图 0 diff**、
sha `cb73fbbb…`（仅诊断，不可提交）；naga-only 7 变体无解。
**gate 7/7 numeric+raw PASS 不变、pending [P208]、raw pending []、ready=false / PARTIAL_NOT_READY**；
R719 tests `nfs4-engine --lib` **281 passed**、`nfs4-gfx --lib` **24 passed**；R721 未跑 cargo。
present 仍 report-only，不参与 gate，未按参考图调参；(A) 与参考图仍是 R686 数字。只读复核：
`build/recon/round721/s5_docs720_stats.json`（`4c5726f4…`，38/38 checks）。

## Round 742 更新注（2026-12-26；金标准双帧现状，HEAD `16012af0`）

- **口径**：自 R725（用户 2026-12-26 指定）起，唯一验收基准 = `docs/gold_standard/` 的 tick451 / tick640 双帧
  （金标准两份 PNG + R725 全套 RDC/VB/raw dumps 已入 git；见
  [GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md) 与 [STATE_TOOLS_MANUAL.md](STATE_TOOLS_MANUAL.md)）。
  本页上文的 present (B)（R719/R720 = 0.715536868248）是旧 oracle 口径的历史记录，**不再是当前验收**。
- **当前数字（HEAD `16012af0`；4K / MSAA 8 / `--frames 2`，标准 `gold_state/tick451|640`）**：
  **tick451 = 0 diff（exact_equal）**；**tick640 = 1 px `(1517,144)` 1 LSB blue（ours 44 vs gold 45）**；
  8,294,399 / 8,294,400 像素一致；max_channel_diff 1；MAE RGB 4.0187757201646094e-08；8 个 sample 中 7 个
  blue 差 1（ours 45 vs gold 46），s6 同为 `(65,75,40)`。**B 不是 0 diff → 双金标准 100% 尚未达成。**
- **过程（R733→R741）**：R733 `c4533651` slot-11 阴影组成 → A 168→1、B 1,801→1,227；R734 `573c9307`
  cutout/prop record 按 view-z 排序 → A 1→0、B 1,227→24；R735 `f09800cd` LMP1 顶点序（无像素变化）；
  R736 `cdfdd0c2` + `2cb25e89` gold_state geometry/FSH 直读 + MSAA per-sample probe（仍 24）；
  R737 `8cdb7039` i686 对照（与 x64 PNG 逐字节同、仍 24）+ `9a81c83f` `sub_523520` 4000 深度桶 / FIFO
  → 24→18；R738 `246f369e` sky cloud up-dot x87 80-bit → 24→11（叠 R737：18→5，13 px）；R739 `2d57464c`
  同桶 tie 序 block-table-first（oracle ev948/ev950；仍 5）；R740 `16012af0` 去掉标线 ZR 的 state-24 NDC
  深度偏置 12/32768（oracle ev600 `depthBiasRaw=0`）→ 5→1；R741 0 commit。
- **最后 1 px 归因（R741）**：输入（uv_rhw / uv / texColor / rgb0 / visibility）与 oracle 逐位相同；
  NVIDIA 对 naga FS 模块的 FMix/Pow SASS 降级与 retail glslang 模块不同（FMix blue −2 ULP
  `0x3e3c3920` vs `0x3e3c3922`；Pow `0x3e36bffc` vs `0x3e36bffe`）；NV f32→UNORM8 翻点实测
  `0x3e36c000` = 11696/65536，ours 在翻点下 4 ULP。**retail glslang FS SPIR-V 注入诊断 → A 0 / B 0
  both exact_equal**（不可提交）；naga-only WGSL 变体 V1–V4 无效或更糟（V1 44 px）。→ 已知 NV codegen
  残差 / UNKNOWN，不是几何、深度、coverage、采样或 draw 顺序差。
- **未变项**：Stage 4 gate canonical default 7/7 numeric+raw PASS、pending **[P208]**（1 ULP）、ready=false /
  PARTIAL_NOT_READY；阶段 1/2/3 结论未变；参考图观感（R686 report-only）未达门槛，结论未变。
  本轮只改文档（docs-only），未跑 cargo、未重跑 gate、未 launch。
- 详见 [GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md) §6、
  [HANDOFF_2026-12-21_ROUND742.md](HANDOFF_2026-12-21_ROUND742.md)、
  [STATE_TOOLS_MANUAL.md](STATE_TOOLS_MANUAL.md) §0.1。
