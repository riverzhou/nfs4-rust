# 阶段 5 最终报告（Round 682；Round 689 同步到 Round 688；present (B) 同步到 Round 721（R719/R720））：final-HEAD 三张参考图对照 + 20 项逐项检查

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期：2026-12-25（Round 682 撰写，Asia/Shanghai；**Round 687 同步 present/参考数字到 Round 686；Round 689 同步 oracle/state 与 R688 gate 状态；Round 694 刷新 committed gate 工件到 R693 gatespec693 gate；Round 698 同步 present (B) 数字到 s4 slot-216 plate-atlas roster fix 后 a6999e01；Round 700 同步 present (B) 数字到 s4 draw-order fix 后 7d89a802；Round 702 同步 present (B) 数字到 props 相位后 7c7521dd；Round 703 同步 present (B) 数字到 FLG 动画帧修复后 d51a66e9；Round 704 同步 present (B) 数字到 UNORM 5/6-bit bit-replication fix 后 8c588004（lead test fix 8c588004）；Round 705 文档同步只读复核，无 cargo；Round 710 文档同步 present (B) 数字到 R706–R709 修复后 72ea2cc3（只读复核 38/38，无 cargo）；Round 716 文档同步 present (B) 数字到 R713/R715（base 5a9583ad；R711 9f19c12b、R713 3527404c；只读复核 33/33，无 cargo）；Round 721 文档同步 present (B) 数字到 R719/R720（base 8fb7d72b；R716 d73039f5/409c5775/30d945d4、R717 4f41ddbb、R719 b7d108f4；R718/R720 无代码改动；只读复核 38/38，无 cargo）**）。
Round 682 final HEAD / base：`d2fc7417fcbe51da2d07b28c4e06d55ea292cb7c`；
Round 686 重跑 HEAD：`1c0f613c946dbe731bf5f3c4a014c5027454492b`（R685 engine 后）；R687 同步 base：
`ec2ccd25`（HEAD；worktree `build/tmp/wt_round687_docsync`，branch `round687-s4-docsync`）。 R689 同步 base：`9bac83ac`（HEAD；worktree `build/tmp/wt_round689_docsync`，branch `round689-s4-docsync`）。
R682 worktree：`build/tmp/wt_round682_s5doc`（branch `round682-s5-doc`，自 base 起；只新增本文件、在
[PHASE_GOALS.md](PHASE_GOALS.md) 阶段 5 段加 blockquote）。作者：`s5-doc682`（子代）。

**状态：阶段 5 检查已执行（report-only）；诚实结论：就参考图观感门槛而言仍是未达到三张参考图的
“最低通过”，不得宣布阶段 5 / 整体完成。**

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

> **Round 694 gate 工件刷新（s4-gateart，base `e8b3b166`，无 cargo/无重跑）**：committed `docs/data/round678_canonical_gate_result.json` 已从 R691–R693 的 R689 verify gate（sha256 `5702abb2…`，72,617 B）换成 Round 693 gatespec693 canonical default gate（sha256 `0f745396…` = `build/recon/round693/s4_gatespec693_canon_gate.json`，75,594 B；LF blob `8d6db8dc…`）；与旧 committed gate 的现有 numeric/boolean/status leaf 0 diff；差异仅 `/inputs/trace`（R692 trace `077a1dac…`）+ 36 个 per-process pipeline hash + 10 个 `spec_semantics` 文案 + 20 个新 `v4_specular*` leaf。本报告的 present/参考图数字仍为 R686（report-only），不因本刷新改变；下文 Round 691 的旧 blockquote 是历史。manifest 刷新为 Round 694；报告 `build/recon/round694/s4_gateartifact694_REPORT.md`。

> **Round 691 gate 工件刷新（历史：Round 691–693；s4-gateart，base `76bea1e4`）**：committed `docs/data/round678_canonical_gate_result.json` 已从 R686 gate（sha256 `295e627d…`）换成 R689 post-merge verify canonical default gate（sha256 `5702abb2…`）；数字/状态字段与 R686、R688 逐项相同（仅 inputs 路径 + 36 个 per-process pipeline hash 不同）。本报告的 present/参考图数字仍为 R686（report-only），不因本刷新改变；下文凡称 committed gate = `round686/overlayclean686_gate.json`（sha `295e627d…`）者，均为 Round 691 之前的状态。报告 `build/recon/round691/s4_gateartifact691_REPORT.md`。

> **Round 692 default gamma（s4-gammadef，base `47ae1644`）**：`RenderConfig::default().gamma` 从 legacy 0.68 改为 memory-verified retail 值 **0.9828767**（`0.982876718044281`，f32 `0x3F7B_9DCF`，零售 global 0x7C3D60）；`configs/state_bridge_grid.yaml` 的显式 pin 保留，三个 legacy reference config 的显式 0.68/0.695 未改。canonical default / run8 / 6-tick gate 与 R689 0 diff；报告 `build/recon/round692/s4_gammadefault692_REPORT.md`。

> **Round 721 文档同步（present (B) → R719/R720；base `8fb7d72b`，只读复核 38/38，无 cargo）**：present (B) 基准 = **R696–R720 修复链后（最后五轮 R716–R720）**（base `8fb7d72b`；代码基线 R719 `b7d108f4`；R716 `d73039f5`/`409c5775`/`30d945d4`、R717 `4f41ddbb`、R719 `b7d108f4`；R718/R720 无 commit）。**R719/R720 base 4K**：RGB MAE **0.715536868248**（f64；报告 f32 0.715536892414）、PSNR **38.540246168 dB**、diff **728,889 / 8.787724 %**、max **30**、total abs 17,804,847；全帧 >16 **115,458** 全在天空带（云）、>64 0；**非云 >16=0、非云 diff 9,812**（1→8,350、2→908、3→301、4→253，max 4）；**y960–1200 diff 0**；y720–960 diff 9,811（max 4）；HUD 框 0 diff；same-run cloud ablation 非云 **1**（1→1，max 1；全帧 **2**、MAE 8.037551424e-08、max 1 / >16 0）；**除 per-run 云外 = 1 px（不是 0）**。**R716**（vertex color/spec B8G8R8A8_UNORM；fogColor `/255`→×(1/255)；sky/state15/fallback 同改；UV eps guard）→ 46→24、base 9,814；**R717**（tick451 cloud overlay v 用参考帧 RDC VB 位型，一个 scroll step）→ 24→3；**R718**（0 commit；Vulkan 标准 8× sample 表；385 verts 18/18 bit-equal；FS 输入 bit-equal；不是 coverage）；**R719**（leftover XObj 进 props 深度桶 walk）→ 3→1（只 `(1787,176)`）、all 2、max 1、MAE 8.037551424e-08、cloud sha `dbf32b12…`；**R720**（0 commit；最后 2 px = naga-vs-glslang FS codegen，NV FMix SASS 降级不同；retail FS 注入 → 全图 0 diff、sha `cb73fbbb…`，仅诊断；naga-only 7 变体无解）。**gate 7/7 numeric+raw PASS 不变、pending [P208]、raw pending []、ready=false / PARTIAL_NOT_READY**；R719 tests `nfs4-engine --lib` 281 passed、`nfs4-gfx --lib` 24 passed；R721 未跑 cargo。详见 [TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)（Round 721）与 `build/recon/round721/s5_docs720_REPORT.md`。

> **Round 716 文档同步（present (B) → R713/R715（历史对照）；base `5a9583ad`，只读复核 33/33，无 cargo）**：present (B) 基准 = **R710 排除 + R711 mirror 全帧 viewport + R712 oracle DebugPixel + R713 TwoSum one+fma + R714/R715 归因** 后（R711 `9f19c12b`、R713 `3527404c`；R710/R712/R714/R715 无代码改动）。**R713/R715 base 4K**：RGB MAE **0.715538355195**（f64；报告 f32 0.715538382530）、PSNR **38.540245535 dB**、diff **728,920 / 8.788098 %**、max **30**、total abs 17,804,884；全帧 >16 **115,458** 全在天空带（云）、>64 0；**非云 >16=0、非云 diff 9,836**（1→8,373、2→909、3→301、4→253，max 4）；same-run cloud ablation 非云 **46**（1→45、2→1，max 2；全帧 119,886、MAE 0.008025696501、max 2 / >16 0）；HUD 框 0 diff。**46 px 归因（R714/R715）**：opaque 20 px 全贴 `.5` 边界；5 px 归到 MSAA sample UNORM8 12-bit 截断 60/60；剩余 46 = outColor 1–5 ULP（fog/gamma/prepow 链）→ 下一步 shader 指令级对齐，**UNKNOWN / partial**。**gate 7/7 numeric+raw PASS 不变、pending [P208]、raw pending []、ready=false / PARTIAL_NOT_READY**；R711 起 mirror 进 full-vp shader-NDC（P327 19,665、P448 84）。present 仍 report-only，(A) 与参考图仍是 R686 数字。详见 [TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)（Round 716）。

> **Round 710 文档同步（present (B) → R709；base `72ea2cc3`，只读复核 38/38，无 cargo）**：present (B) 基准 = **R706 composite discard / 预乘透视 UV / fog FMix / gl_Position.w=1 + R707 NDC TwoSum+FMA / fog_density 精确 1/255 + R709 rival-206 x87 UV 链 / 阴影 strip UV** 后（HEAD `72ea2cc3`；R706 `99c44949`、R707 `5123b90d`、R708 `cade9d11` gate-only、R709 `052876b4`）。base 4K：RGB MAE **0.715550893776**（f64；报告 f32 0.715550899506）、PSNR 38.540099 dB、diff 728,972 / 8.788725 %、max 33（仅云带 3 px）、total abs 17,805,196；非云 >16=0、非云 diff **9,857**（1→8,394、2→909、3→301、4→253，max 4）；same-run cloud ablation 非云 **67**（1→66、2→1，max 2）、全帧 119,938。**R708 gate** 新增 shader-semantics NDC 硬判据（旧公式反事实 27,104/29,178 FAIL；4K PNG 与 R707 逐字节相同）；**R709** P328 5,415/5,415、P447 1,536/1,536 uv_affine 0 ULP（rival-206 x87 UV 链 → f64；slot11 阴影 strip UV 按反汇编重写）；386 的 UV 已闭但 2 px 未消 UNKNOWN；tests `nfs4-engine --lib` 281 passed。gate **7/7 numeric+raw PASS 不变、pending [P208]**、ready=false；云带 3 px >16 = MSAA 8× 采样 tie（owner 535/437，UNKNOWN、未回退）；present 仍 report-only，(A) 与参考图仍是 R686 数字。详见 [TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)（Round 709）。

> **Round 705 文档同步（present (B) → R704；base `8c588004`，只读复核，无 cargo）**：present (B) 基准 = **R702 props 相位 + R703 FLG 动画帧 + R704 UNORM 5/6-bit bit-replication** 后（HEAD `8c588004`；R704 fix `1a7ed03a`→`8c588004`，base `d51a66e9`，4 files +219/−22；lead test fix `8c588004` 1 file +6/−1 test-only）。**R704 4 步**：① `nfs4-assets/src/fsh.rs::expand5`：`round(v*255/31)` → **`(v<<3)|(v>>2)`**；② `nfs4-engine/src/retail_car_tint.rs::expand5`（ARGB1555 livery 输出）同改；③ `lib.rs` 新增 `journal_snapshot_replication_fix(rgba)`，`alloc_png_texture` 上传前把 round 解码的 HUD journal 快照（slot_0217 + 21 张 mirror snapshot，22/36 张 5-bit；4444 的 slot0000/0219 与 8 张全梯度不动）还原成 replication；④ slot-216 车牌 atlas 在 roster 重排后、上传前套同一逆变换（565：R/B 5-bit、G 6-bit）。RDC image 1036（FLG1）replication **0 差**（round 54 px / 84 ch / max 1）；image 7259 mip0 逆变换后 **16,384/16,384 texel 全等**。非云 diff **52,474 → 12,466**（1→10,984、2→918、3→303、4→253、5→3、6→5，max 6）、MAE **0.717470060 → 0.715688738**（report f32 0.715688770）、PSNR 38.539274 → **38.540124 dB**、全帧 diff 772,723 → **732,217**、band y720–960 mean 0.0112359→**0.0090744** / diff 16,658→**11,834**、band y960–1200 18,016→**352**、HUD 框 y1680–2160 x0–480 **0 diff**；全帧 >16 **115,460 不变**（全在云带）、>64 0、max 30。残余 12,466：**12,456 被 sky-gradient quad（1×1）几何覆盖、11,916 被 cloud-texture quad 覆盖、非天空仅 10 px（P207）** = 云带同一套天空绘制的尾巴。gate **7/7 numeric+raw PASS 不变、pending [P208]**、ready=false；tests `nfs4-assets --lib` **45 passed / 1 ignored** + `nfs4-engine --lib` **278 passed**。详见 [TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md) 与 `build/recon/round704/s4_diff1_704_REPORT.md`。

> **Round 704 文档同步（present (B) → R703；base `d51a66e9`，只读复核，无 cargo）**：present (B) 基准 = **R702 props 相位 + R703 FLG 动画帧**后（HEAD `d51a66e9`；R702 fix `f8dd5a82`→`7c7521dd`，base `8ee34ebf`，2 files +144/−15；R703 fix `50013486`→`d51a66e9`，base `7c7521dd`，5 files +155/−46）。**R702 两条 props 规则**：① 排序 = **4000 档 view-z 深度桶**，record 平均 view-space z 入 `clamp(int((avg_z − a2 + 6.0) * 8.0), 0, 3999)`（`sub_523520`），a2 四条 chunk 链表 = **0/10/6/0**，`sub_523810(a1=1)` 从 bucket **3999→0（远→近）**、桶内追加序，horizon 两对象 append list2 末尾并 clamp 3999 → 最先画；② 分类 = **material flags bit4**（`mat[8]&4`）：解码纹理有 alpha==0 texel → `sub_532920`/`sub_530430` 置位、`sub_5334F0` 写 `mat[8]|=4; mat[9]=0xFF`，不是名字启发式（pairfinal 42 项 = oracle props 名集合、不含 STRF；FSH 复算 148/152）；改 `track.rs`（`texture_cutout`→`alpha_test`）+ `lib.rs`（`retail_props_sorted`）；band y720–960 >16 **689→225**、>64 97→2。**R703 FLG 动画帧**：`sub_434690` 在 `animflags!=0 && texflags&0x20==0` 时 `material = raw + (dword_853B5C/(animflags>>3)) % (animflags&7)`；HILLS 仅 2 个 animflags=43 的多边形（raw 59，texflags 0x8000）→ step 5/count 3，tick451 **`(451/5)%3=0 → content 59 = FLG1`**（不是硬编码 FLG3/61；RDC image 1036 与 FSH 59 1024/1024 texel 全等）；`TextureAnim{raw,step,count}` + `TrackBatch.anim`/`Batch.anim` + draw loop 用 `sim_clock.ticks()` 解析 `tr:{content_at(tick)}`；band >16 **225→0**、>64 2→0、MAE **0.717470060**、band mean **0.0112359**、diff **16,658**、max **6**；全帧 diff 772,723 / 9.316201 %、max 30。**残余**：全帧 >16 **115,460 全在天空带**（云 per-run：90,487 + 24,973）、全帧 >64 0；**非云 >16=0、>8=0、>4=8**，但**非云 diff 52,474**（max 6；**1→50,987**、2→923、3→303、4→253、5→3、6→5），**diff=1 的 50,987 px 待归因**（R704 s4-diff1）。gate **7/7 numeric+raw PASS 不变、pending [P208]**、ready=false；tests 44+275；present 仍 report-only、无 MAE 门槛；参考图仍 R686（53.018380 / 40.629711 / 41.529386），本轮未重跑。§0、§1.5、§4 已同步；详见 [TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)。

相关文档：[PHASE_GOALS.md](PHASE_GOALS.md) 阶段 5、
[STAGE4_CLOSEOUT.md](STAGE4_CLOSEOUT.md)、[STAGE4_FINAL.md](STAGE4_FINAL.md)、
[REFERENCE_ACCEPTANCE.md](REFERENCE_ACCEPTANCE.md)。

> **口径（读全文前先看）**：阶段 5 只做最终验收/回归报告，**不参与调参**。三张参考图对照、present
> 重跑与 memory gate 都只是对已落盘事实的汇总/报告；没有按参考图改任何公式/默认值/shader/config。
> 本文数字来自 Round 678 canonical gate JSON 与 Round 682 / Round 686 的报告（只读引用，不是本轮重跑或
> 新实验）；**R687 把参考图与 present 的主数字刷新到 Round 686（HEAD `1c0f613c`），R682 数字保留为对照**。 **R689 同步**：oracle-derived 清单已清空（R688 `rival_extra_parts` depth 谓词；见 §2.2/§7 Round 688），gate 数字与 R686 相同（R688 重跑工件，§2.3）。
> 图片对比不是 memory 证据；与内存数值冲突时以内存数值为准，差异记为数据缺口（[PHASE_GOALS.md](PHASE_GOALS.md) 硬规则 3）。

---

## 0. 结论摘要

| 项 | 结果 |
|---|---|
| 阶段 5 是否执行 | **是**：final-HEAD 三图新对照（report-only）+ 20 项逐项检查 + final-HEAD present 重跑（report-only）均有报告 |
| 参考图观感门槛（“三张达到最低通过”） | **未达到**：R686 三张候选帧全帧 MAE 40.630–53.018 / 255、PSNR 11.09–13.75 dB，candidate 平均比 reference 暗 31–48 级；R1–R6 定性未通过；详见 §1、§2、§4 |
| 参考图 R686（report-only） | `s1_road` MAE **53.018380**（R682 53.017376；+0.001004）、`s2_tunnel` **40.629711**、`hud_start` **41.529386**；s2/hud 与 R682 PNG byte-identical；s1 差 539 px 为既有 sky/cloud 非确定性；R685 engine 改动在这三个 legacy rig 上没被走到（§1、§7 Round 686）。仍未达观感门槛 |
| 20 项 memory-gated 证据等级 | **PASS 4 / PARTIAL 8 / DATA GAP 2 / UNVERIFIED 4 / CLOSED 2（M2，Round 683 撤回；M3，Round 688 闭合）**（按逐项状态合计；15 个 REFERENCE 项：PASS 4 / PARTIAL 7 / DATA GAP 2 / UNVERIFIED 2；Round 683 specular 澄清见 §2.2 blockquote；Round 688 oracle-derived state 闭合见 §7） |
| 现代 v4 gate | **`ready=false`**、`stage4_v4_gate PARTIAL_NOT_READY`：canonical default 与 w2880 为 numeric+raw PASS 7 / pending **P208**（UNTRACKED_NOT_COMPARED）；run8 numeric 8/8、raw PASS 7、raw pending **P208**（317/318，1 ULP）；P551 out-of-scope |
| oracle-derived state | **Round 688 更新：清单为空，7 组全部解决** —— `hud_canvas_width` 不再是 state（物理屏宽 3840；R683 同 run tick451 `dword_853A98` 直读；marker 0.75 = driver scale，final 与 W 无关；R686 overlay 已删字段）；`rival_primary_k` 已解（R685 整数 HSV 公式，非 state）；`hud_opponents.name`、`hud_map_mode`、`hud_best_lap_ticks`、cloud grid 为 **memory-verified**（R683 同 run tick451 直读，per-run）；`rival_extra_parts` 已解（**R688 state 谓词**：`depth=forward·(racer.pos−camera.pos)`，≤80→:OC、≤30→+:OH+:OD、`car_catalog_id==1`（FF50）→+:ODL；overlay/env 字段已删）。**:ORB/:OLB caveat 闭合**（R688 `s4-orb688`：1-sided facing cull，现有 `rival_triangle_kept` 正确，不改 engine）。specular：retail tick451 flags bit3 全 clear、与 engine 一致（gate 全组 `engine_specular_enabled_vertices=0`）→ **无 per-vertex specular，非缺口**（R683） |
| final-HEAD present（report-only；R719/R720 canonical (B)，R696–R720 修复链后，最后五轮 R716–R720；base 8fb7d72b） | (A) default 4K vs 旧 `pairfinal.rdc_4k.png`：RGB MAE **0.247662117**（R686）；(B) truedefault tick451 4K vs tick451 retail PNG：**0.715536868248**（R719/R720，f64；报告 f32 0.715536892414；PSNR **38.540246168 dB**、diff **728,889 px / 8.787724 %**、max **30**（全帧 >16 **115,458** 全在云带）；RGBA 0.536652651；R715 0.715538355195 / 728,920 / 9,836、R709 0.715550893776、R704 0.715688738、R703 0.717470060、R702 0.718199428、R700 0.720658115、R698 0.720844184 与 R697 0.721166651、R696 0.723110653、修前 0.795548603 为历史对照，HUD 框 0 diff；车区 y960–1200 diff **0**、**>16 0**；band y720–960 mean **0.008283782**、diff **9,811**、**>16 0**、**>64 0**、max **4**；**非云 >16=0**；非云 diff **9,812**（1→8,350、2→908、3→301、4→253，max 4）；same-run cloud ablation **1**（1→1，max 1；全帧 **2**、MAE 8.037551424e-08、max 1 / >16 0）；**除 per-run 云外 = 1 px（非 0）**；剩余 2 px = naga-vs-glslang FS codegen（NV FMix SASS 降级不同；R720 retail FS 注入 → 全图 0 diff，仅诊断；naga-only 7 变体无解）；gate 7/7 numeric+raw PASS、pending [P208]、ready=false |
| R682→R686 present 归因 | 两帧各差恰 6,686 px（bbox [50,160,134,252]，顶左 minimap marker）；B trace 仅 8 条 marker quad record（390..397：7×60→45、1×84→63，中心不变，比例 0.75）变化 = R685 marker driver scale `(H/480)/(W/640)`；`rival_206` 整数 HSV 公式无像素/顶点差（§1.5） |
| 整体完成？ | **否**。本文件是阶段 5 最终报告，不是验收通过公告；未闭环/数据缺口见 §3 |

**不能写进任何结论的话**：“8 条全部 PASS / gate ready=true / 三张参考图达标 / state 已全内存化 /
2700+ 参考数字已通过 / present PASS”。能写的只有：canonical default 7/8 numeric+raw PASS、pending P208；
run8 numeric 8/8；`PARTIAL_NOT_READY`；参考图对照 report-only 且未达观感门槛；present report-only。

---

## 1. 三张参考图：final-HEAD 对照（report-only，无阈值）

**Round 682 在 `d2fc7417` 上首次同 HEAD 重跑；Round 687 把主数字刷新为 Round 686（HEAD `1c0f613c`，
R685 engine 改动后）的重跑**：三张 2730×1536 帧（`--frames 2`，三次 run 均 exit 0），report-only
对比；R682 数字保留为对照。
**这些数字不是通过/失败阈值，不用于调参，也不参与 gate 的 `ready`。**

### 1.1 输入 / provenance

| 项 | 值 |
|---|---|
| HEAD | `d2fc7417fcbe51da2d07b28c4e06d55ea292cb7c`（main 与 worktree 同） |
| R686 重跑 HEAD | `1c0f613c946dbe731bf5f3c4a014c5027454492b`（R685 engine 后；worktree `build/tmp/wt_round686_ref`，branch `round686-s5-ref`） |
| R686 重跑 binary | `target/debug/nfs4.exe`，sha256 `fd1c4d05eb4f5f7e760c67964a78addc58426d427dea4ecff4dace10d1f71a5a`（10,268,672 B）；present binary `1a41e3ba2cd4693e7347c969ef9404a778571dfb574877cbb68f3e643f2b1323`（10,257,920 B，worktree build） |
| reference 三图 run binary | `target/debug/nfs4.exe`，sha256 `dec85e43c54828d65e2d12ef403355cb8e2103e2a613abb6ab05902317d89535`（10,266,624 B） |
| present (A)/(B) run binary | worktree build，sha256 `9cba62bb573047e7151a05d242e58a4266a979884d79dae91e1b81ba5ff0532c`（10,256,384 B；同一源码的另一次 build） |
| `configs/s1_road.yaml` | sha256 `269834759d3025afcf424cc6e3843f2d6f15139fb8ebb35ca1d84092600c462f` |
| `configs/s2_tunnel.yaml` | sha256 `cf6ed6b644588f76758b9f312ea01c13292ffa8842f3fe6342c19603d000d70e` |
| `configs/hud_start.yaml` | sha256 `d96c7659b5d120f5bdbb5ad4309ec7af01362a2b73684cc7c5846098759a8914` |
| 设备 | NVIDIA GeForce RTX 4090（Vulkan 1.4 驱动）；swapchain 2730×1536；MSAA 8x |
| 引擎代码 ↔ Round 678 gate | `git diff --stat 42ce8c60..d2fc7417 -- crates configs scripts` 为空 → canonical gate 的引擎即当前 HEAD 的引擎 |

| config | 参考图（2730×1536 RGB） | 参考图 sha256 | candidate PNG（2730×1536 RGBA） | candidate sha256 |
|---|---|---|---|---|
| `s1_road` | `uk_road.jpg`（369,149 B） | `f57f31cbec004db7458df08847d4d94f7936b0c795ce82a1b46e8cd9ca588b81` | `s1_road.png`（1,894,560 B；canonical = 第 1 次 run） | `6a3c0baf067784bb4a131f13adb78447a70f0588f2daff230ea131270d54fd65` |
| `s2_tunnel` | `uk_tunnel.jpg`（211,255 B） | `5841c4dc7efc92c45b688d6753db08660907e4d1e577b13365fffcea11aa6bef` | `s2_tunnel.png`（1,638,938 B） | `4ac438223ea786eb7f69f8b69ce8e10872369ce619e80015da8287bbd349b42a` |
| `hud_start` | `uk_hud.jpg`（304,289 B） | `ee9c998fe230452f7bc94e6d7555f6e69e8c7400b22213c5491eebe7700d585f` | `hud_start.png`（1,714,590 B） | `051d8564f95f78ad2730fc909561fe3ac99279ddd55463c798b5b07ed36e1191` |

- 参考图路径：`docs/images/reference/{uk_road,uk_tunnel,uk_hud}.jpg`；candidate 路径：
- **R686 canonical 三图**（`build/recon/round686/reference_final/`）：`s1_road.png` sha256 `e95ac8bb7648eb42f35d99c2ef1e6ba682f29be45a12e7b9d92f54e1ca694f3b`（1,894,300 B）、`s2_tunnel.png` `4ac438223ea786eb7f69f8b69ce8e10872369ce619e80015da8287bbd349b42a`（同 R682）、`hud_start.png` `051d8564f95f78ad2730fc909561fe3ac99279ddd55463c798b5b07ed36e1191`（同 R682）；configs 与参考图未改。R682 三图保留作对照。
  `build/recon/round682/reference_final/{s1_road,s2_tunnel,hud_start}.png`。
- 三张 candidate 的 alpha 全 255；reference 是 RGB。Round 682 只对这三张（uk_*）做参考验收；
  旧文档中的另两张图不在本次三图对照范围内，其数字/状态同样为历史。
- 三个 config 是 **reference-fitted legacy acceptance rigs**（`gamma`、`trees_at`、`tex_gain_map`、
  `road_gain`、`fog_density`、`sky_curve`、`letterbox` 等为参考图拟合值），**不是 memory-verified
  默认值**；因此结果只作参考验收/回归报告，不是 memory 对齐证明，也不能回抄进默认值或用来调参。

### 1.2 全帧指标（R686；8-bit RGB；2730×1536 = 4,193,280 px）

| config | MAE | RMSE | PSNR (dB) | max | diff>0 px / % | SSIM(gray) |
|---|---:|---:|---:|---:|---:|---:|
| `s1_road` | **53.018380** | 71.138603 | 11.088697 | 255 | 3,925,357 / **93.610658%** | 0.484205 |
| `s2_tunnel` | **40.629711** | 52.341021 | 13.753960 | 249 | 3,750,700 / **89.445494%** | 0.539643 |
| `hud_start` | **41.529386** | 57.546975 | 12.930354 | 255 | 3,925,286 / **93.608965%** | 0.518506 |

定义：RGBA→RGB（alpha 全 255）；MAE = mean(|cand−ref|)（全部通道）；RMSE 同；PSNR = 10·log10(255²/MSE)；
`diff>0` = 任一通道不等的像素；SSIM 为灰度（0.299/0.587/0.114）高斯 σ=1.5。**report-only，无阈值。**

**R682 → R686**：`s1_road` **53.017376 → 53.018380**（+0.001004；RMSE 71.136172 → 71.138603、PSNR 11.088994 → 11.088697）；`s2_tunnel` / `hud_start` 数值不变且 PNG byte-identical（`4ac43822…` / `051d8564…`）。R686 的 s1 差异是既有 sky/cloud 非确定性的 539 px（bbox 1539,536→1578,602），不是 R685 改动（§1.4、§7 Round 686）。


### 1.3 candidate 比 reference 暗（R686，report-only）

| config | candidate mean RGB | reference mean RGB | signed Δ (cand−ref) |
|---|---|---|---|
| `s1_road` | 31.1976 / 33.1796 / 44.8986 | 76.7692 / 80.6971 / 89.4971 | −45.5715 / −47.5176 / −44.5985 |
| `s2_tunnel` | 14.1335 / 16.2345 / 33.1111 | 54.6477 / 55.2877 / 69.7750 | −40.5141 / −39.0532 / −36.6640 |
| `hud_start` | 20.2466 / 23.3668 / 34.2518 | 51.3416 / 54.0315 / 73.7415 | −31.0950 / −30.6647 / −39.4898 |

- 内容带（rows 86..1449）MAE：`s1_road` **57.941800**（R682 57.940669，+0.001131）、`s2_tunnel` 45.684183、`hud_start` 44.526961。
  → **三张帧都明显比参考图暗**（全帧均值低约 31–48 个 8-bit level）。这是观测，不是调参信号。
- 旧 R2 区域 box（x25–45%、y62–80%，px `[682,952,1228,1228]`，report-only；R682 报告数值，R686 报告未重算）：
  `s1_road` candidate mean RGB 12.34/13.57/30.06 vs reference 70.38/74.68/104.88，
  signed Δ −58.05/−61.11/−74.82，region MAE 64.66。旧 R2 的 `Δ≤10` 阈值已作废，不得当门槛。


### 1.4 必须一起读的 caveat

1. **report-only、无阈值**：§1.2–1.3 的数字只是描述，不是 PASS/FAIL，也不参与 gate；R686 重跑没有为了
   这些数字改任何期望值、阈值、shader、代码或 config。
2. **candidate 比 reference 暗**：全帧均值低约 31–48 个 level（§1.3）；`hud_start` 还观察到车偏蓝
   （config `car_tex_tint: 1.05,1.22,2.6` 是 legacy 拟合值；参考车是银白），`s1_road` 构图左右镜像
   （candidate 黄边线在左/路向左弯，参考黄边线在右/路向右弯）——均为 report-only 定性观测。
3. **`s1_road` 非确定性（未闭环）**：R686 把 R682 的 3 次 run + R686 的 11 次 run 合在一起 = **14 次 → 7 个不同 RGB 变体**；
   uk_road MAE 范围 **53.017319..53.034225**（spread 0.016906），canonical 用 R686 第一次 run（sha `e95ac8bb…`，MAE 53.018380）。
   两两 diff 的并集只在 bbox [1014,86,2729,602]（30,635 px，0.731% 全帧），与 HUD 面板交集 0；R682 canonical ↔ R686 canonical
   只差 539 px（bbox 1539..1578,536..602），该 539 px 在变体族内可独立 toggling，是既有非确定性而非 R685 改动。
   日志 diff 只有纹理上传顺序、batch 顺序等；未改代码去“修”它。`s2_tunnel` / `hud_start` 的 repeat 逐字节相同（确定性）。
   → `s1_road` 的 53.018 只是这一族的第一次抽样，不能被当成逐像素确定性的唯一值。
4. **旧 drift guard 不是门槛**：`scripts/check_reference_metrics.sh` 的 EXPECT
   55.326 / 46.500 / 48.238 只是 round175 的历史防漂移值（脚本自注 “not quality acceptance”）。
   R686 MAE 比它低 2.307620 / 5.870289 / 6.708614，旧脚本的对称判据会报 `DRIFT`（变好也会），
   **不是 Stage-5 FAIL**；本轮没有运行该脚本（避免覆盖旧 `build/metrics`），没有改它的 expected。
5. **旧 `build/metrics/*.png` 不能重用**：旧图（2026-12-21 09:30）与 R682 新图的 old-vs-new MAE 为
   32.448 / 49.986 / 0.81（s1_road / s2_tunnel / hud_start）→ 旧图不能当 final-HEAD 证据；R682/R686 的
   canonical 工件是 §1.1 的 PNG 与 `metrics_report.json`。
6. **三个 rig 是参考图拟合 legacy 值**（见 §1.1），不是 memory-verified 默认；20 项的 memory-gate
   PASS 不是这些 rig 观感达标的证明。
7. **letterbox**（参考图几何事实，report-only）：必须在 HUD-free 竖向条带（x 62%–85%，px 1693..2320）
   上量（整行均值会被黑边之上的 HUD 污染）。三张 reference 均 **85/85** 行（5.534%），content
   y 85..1450；三张 candidate 均 **86/86** 行（5.599%），content y 86..1449；与 config
   `letterbox: [0.056,0.056]` 一致。旧 R179 的“三张参考图上下有黑边、HUD 在黑边之上”经本轮复测
   仍成立（off-by-1 像素）。
8. **与 memory-gate 是两个维度**：§2 的 `PASS/PARTIAL/DATA GAP/UNVERIFIED` 是 memory-gated 证据等级，
   不是这里的参考图观感结论；例如 **R1 的 memory gate PASS 与参考观感未通过并存**。
9. **旧 `REFERENCE_ACCEPTANCE.md` 的数字/状态全部历史**：其 L31–55 的 round80 状态列（✅/🟡/❌）与
   57–1790 行的旧 MAE/SSIM 等是 2d5a305 之前旧 shader 的标定，作废。本文只用 L30–55 的**定性条件
   文字**作为检查项，不引用其旧“当前”列。旧文档顶部的过期警告（L3–16）仍然有效。


### 1.5 同 HEAD 的 present 重跑（report-only；不是参考图对照）

> **Round 721 更新 —— R696–R720 修复后 present (B) 基准（R719/R720；report-only，不是 PASS）**：
> base `8fb7d72b`（代码基线 R719 `b7d108f4`；R716 `d73039f5`/`409c5775`/`30d945d4`、R717 `4f41ddbb`、R719 `b7d108f4`；R718/R720 无 commit）。engine PNG `build/recon/round719/r719_final_base_4k.png`（sha256 `3e4a061d…`）vs retail `same_run_4k.png`（sha256 `5a48141e…`）：RGB MAE **0.715536868248**（f64；报告 f32 **0.715536892414**）、PSNR **38.540246168 dB**、max **30**（全帧 >16 **115,458** 全在云带）、diff **728,889 px / 8.787724 %**；RGBA MAE 0.536652651、alpha-only diff 0；MSE 9.100300725；全图绝对误差和 17,804,847。band/HUD：
> y240–480 **64.766487 %**、y480–720 **35.104873 %**（云带合计 99.871360 %）、**y720–960 0.128634 %**（mean **0.008283782**、diff **9,811**、>16 0、>64 0、max 4）、**y960–1200 diff 0**、y0–240 1、其余 0；HUD 框 **0 diff**。**残余**：全帧 >16 **115,458 全在天空带**、>64 0；**非云 >16=0、>4=0**；非云 diff **9,812**（1→8,350、2→908、3→301、4→253，max 4；9,811 是 per-run 云尾巴 + 1 个 FS px）；same-run cloud ablation **1**（1→1，max 1；全帧 **2** 含 (1641,305)，MAE 8.037551424e-08，max 1 / >16 0）。**除 per-run 云外 = 1 px（不是 0）**。
> **R716–R720**：R716 修 UNORM vertex color/spec + fogColor reciprocal /255 → 46→24、base 9,814；R717 tick451 cloud overlay v 用 RDC VB 位型 → 24→3；R718 归因订正（Vulkan 8× 表、385 verts 18/18 bit-equal；0 commit）；R719 leftover XObj 进 props 深度桶 walk → 3→1（只 1787,176）、all 2、max 1；R720 最后 2 px = naga-vs-glslang FS codegen（NV FMix SASS 降级不同；retail FS 注入 → 全图 0 diff / sha `cb73fbbb…`；naga-only 无解；0 commit）。**gate 不变**：R719 gate `build/recon/round719/r719_final_gate.json` numeric+raw PASS **7/7**、pending **[P208]**、raw pending []、ready=false / PARTIAL_NOT_READY；present 不参与 gate、无 MAE 门槛、未用 oracle 调参；未重跑 (A) 与参考图（仍 R686 0.247662117 / 53.018380 / 40.629711 / 41.529386）。R719 tests `nfs4-engine --lib` 281 passed、`nfs4-gfx --lib` 24 passed；R721 未跑 cargo。完整记录：[TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)（Round 721）。

> **Round 716 更新（历史对照）—— R710–R715 修复后 present (B) 基准（R713/R715；report-only，不是 PASS）**：
> base `5a9583ad`（R711 `9f19c12b` mirror 全帧 viewport；R713 `3527404c` TwoSum one+fma；R710/R712/R714/R715
> 无代码改动）。engine PNG `build/recon/round715/r715_final_base_4k.png`（sha256 `58c51182…`）vs retail
> `same_run_4k.png`（sha256 `5a48141e…`）：RGB MAE **0.715538355195**（f64；报告 f32 **0.715538382530**）、PSNR
> **38.540245535 dB**、max **30**（全帧 >16 **115,458** 全在云带）、diff **728,920 px / 8.788098 %**；RGBA MAE
> 0.536653766、alpha-only diff 0；MSE 9.100302051；全图绝对误差和 17,804,884。band/HUD：
> y240–480 **64.766 %**、y480–720 **35.105 %**（云带合计 99.871 %）、**y720–960 0.129 %**（mean **0.008286675**、
> diff **9,814**、>16 0、>64 0、max 4）、**y960–1200 diff 3**（max 1）、y0–240 2、y1200–2160 7/1/6/3；
> HUD 框 **0 diff**。**残余**：全帧 >16 **115,458 全在天空带**、>64 0；**非云 >16=0、>8=0、>4=0**；非云
> diff **9,836**（1→8,373、2→909、3→301、4→253，max 4）；same-run cloud ablation **46**（1→45、2→1，max 2；
> 全帧 119,886，MAE 0.008025696501，max 2 / >16 0）。**R714/R715 归因**：opaque 20 px 全贴 `k+0.5` 边界
> （0.0010–0.0554/255）；5 px（3185,1166；3707,1415；1068,1858；1447,1907；2076,2001）resolve 后已是我们的
> PNG、8/8 MSAA sample 已相等且是 8-bit，写回 = `round(floor(f·4096)·255/4096)` **60/60**（oracle 同规则；
> shader nearest round 反证 46→1,060,778 px）；剩余 46 = outColor 1–5 ULP（fog/gamma/prepow 链）→ 下一步
> shader 指令级对齐，**UNKNOWN / partial**。**R713 关键修复**：NVIDIA 把 `ndc_from_px` TwoSum 的 `e` 重结合
> 成 0（v0 ndc_y `0xbf6ebd83` vs `0xbf6ebd82`）→ `Push.one`（**offset 84**，运行时 1.0）+ 显式 fma；
> `renderer.rs` 的 `draw_range` 写 `data[84..88]=1.0`（结构仍 96 B）。**R711 关键修复**：mirror 用全帧
> viewport + journal 全局 px（删 `set_logical_rect`；oracle NDC 972/972 vs 局部 0/972）。**gate 覆盖**：
> mirror 顶点进 full-vp shader-NDC 判据（P327 19,665、P448 84）。**数据级 gate 不变**：R715 gate
> `build/recon/round715/r715_final_gate.json` numeric+raw PASS **7/7**、pending **[P208]**、raw pending []、
> ready=false / PARTIAL_NOT_READY；present 不参与 gate、无 MAE 门槛、未用 oracle 调参；未重跑 (A) 与参考图
> （仍 R686 0.247662117 / 53.018380 / 40.629711 / 41.529386）。tests `nfs4-engine --lib` **281 passed**
> （R709 +3 条数值断言）；R710–R715 未跑 workspace test，R716 未跑 cargo；R713 只报 `cargo build -p nfs4`
> 通过。完整记录：[TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)（Round 716）。

> **Round 709 更新（历史对照）—— R706–R709 修复后 present (B) 基准（report-only，不是 PASS）**：
> HEAD `72ea2cc3`（R706 `99c44949`：composite discard / 预乘透视 UV / fog FMix / gl_Position.w=1；
> R707 `5123b90d`：NDC TwoSum+FMA + fog_density 精确 1/255；R708 `cade9d11`：gate-only shader-semantics
> NDC 判据；R709 `052876b4`：rival-206 x87 UV 链 + 阴影 strip UV）。engine PNG
> `build/recon/round709/r709_final_base_4k.png`（sha256 `659627ff…`）vs retail `same_run_4k.png`
> （sha256 `5a48141e…`）：RGB MAE **0.715550893776**（f64；报告 f32 **0.715550899506**）、PSNR
> **38.540099 dB**、max **33**（仅云带 3 px）、diff **728,972 px / 8.788725 %**；RGBA MAE
> 0.536663170、alpha-only diff 0；MSE 9.100609648；全图绝对误差和 17,805,196。band/HUD：
> y240–480 **64.767 %**、y480–720 **35.104 %**（云带，合计 99.871 %）、**y720–960 0.129 %**
> （mean **0.008286675**、diff **9,814**、>16 0、>64 0、max 4）、**y960–1200 diff 3**（mean
> 0.000001085、max 1）、y0–240 23、y1200–2160 7 / 1 / 6 / 3；HUD 框（y1680–2160 x0–480）**0 diff**。
> **残余**：全帧 >16 **115,461 全在天空带**（云 per-run + 3 个 MSAA tie px）、>64 0；**非云 >16=0、
> >8=0、>4=0**；非云 diff **9,857**（1→8,394、2→909、3→301、4→253，max 4）；same-run cloud
> ablation **67**（1→66、2→1，max 2；全帧 119,938，MAE 0.008038234897，max 33 / >16 3）。
> 云带 3 px（(175,444) d33 / (171,446) d32 owner 535、(185,452) d31 owner 437）= MSAA 8× 采样 tie，
> R707 NDC 精确化后翻 1/8，**UNKNOWN、未回退**（非云不受影响）。
> **R706 四根因（RDC）**：① `overlay_composite.wgsl` 补 thrash 末段
> `a<0.005 && r+g+b<0.005 → discard`（pipeline 551 = shader 154/155；−1,663 px）；② thrash
> `inUvRhw=uv*rhw` 线性插值 + FS `/rhw`（retail，−223 px）；③ fog `FMix(FogColor,rgb,visibility)`
> 顺序（净 −14）；④ 正 rhw `gl_Position.w=1`（净 −16）。R707 `ndc_from_px` TwoSum+FMA
> （28,990/30,042 位对；旧公式 2,097）与 `fog_density` f32 0x3b808081。R708 gate 新增
> `shader_ndc_reference_exact`（全 full-viewport PASS；旧公式反事实 27,104/29,178 FAIL）。
> R709 `sub_54B9E0/54BB10/4F09D0` x87 顺序 → f64（P328 uv 0 ULP）、`sub_509BE0/509AB0/5092F0`
> tile+scaled-row dot+`(v+1)*0.5`（P447 uv 0 ULP；386 的 2 px 未消，UNKNOWN）。
> **数据级 gate 不变**：R709 gate `build/recon/round709/r709_final_gate.json` numeric+raw PASS **7/7**
> （P207,P327,P328,P447,P448,P537,P538）、pending **[P208]**、raw pending []、ready=false /
> PARTIAL_NOT_READY；present 不参与 gate、无 MAE 门槛、未用 oracle 调参；未重跑 (A) 与参考图
> （仍 R686 0.247662117 / 53.018380 / 40.629711 / 41.529386）。tests `nfs4-engine --lib` **281 passed**
> （R709 +3 条数值断言）；R710 只读统计 `build/recon/round710/s5_docs709_stats.json`（**38/38 checks**）。
> 完整记录：[TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)（Round 709）。

> **Round 704 更新（历史）—— R702 props 相位 + R703 FLG 动画帧 + R704 UNORM 5/6-bit bit-replication 后 present (B) 基准（report-only，不是 PASS）**：
> HEAD `8c588004`（R704 fix `1a7ed03a`→`8c588004`，base `d51a66e9`，4 files +219/−22；lead test fix
> `8c588004` 1 file +6/−1；其前 R702 fix `f8dd5a82`→`7c7521dd`，base `8ee34ebf`；R703 fix
> `50013486`→`d51a66e9`，base `7c7521dd`）。engine PNG `build/recon/round704/r704_final_4k.png`
> （sha256 `c4d49db4…`）vs retail `same_run_4k.png`（sha256 `5a48141e…`）：RGB MAE **0.715688738**
> （report/commit f32 mean **0.715688770**）、PSNR **38.540124 dB**、max **30**、diff
> **732,217 px / 8.827848 %**；RGBA MAE 0.536766553、alpha-only diff 0；MSE 9.10055764531893；
> 全图绝对误差和 17,808,626。band/HUD：y240–480 **64.754 %**、y480–720 **35.101 %**（云带，
> 合计 99.855 %）、**y720–960 0.141 %**（mean **0.0090744**、diff **11,834**、>8 0、**>16 0**、
> **>64 0**、max **6**）、**y960–1200 0.002 %**（mean 0.000141421、diff **352**、>16 0、>64 0、
> max 6）、y0–240 0.001 %、y1200–1440 0.000 %、y1440–1680 0.001 %、y1680–1920 0.000 %、
> y1920–2160 0.000 %；HUD 框（y1680–2160 x0–480）**0 diff**。
> **R704 UNORM 5/6-bit bit-replication（4 步）**：① `crates/nfs4-assets/src/fsh.rs::expand5`：
> `round(v*255/31)` → **`(v<<3)|(v>>2)`**；② `crates/nfs4-engine/src/retail_car_tint.rs::expand5`
> （HSV→ARGB1555 车漆 livery 输出）同改；③ `crates/nfs4-engine/src/lib.rs` 新增
> `journal_snapshot_replication_fix(rgba)`，`alloc_png_texture` 上传前把 round 解码的 HUD journal
> 快照（slot_0217 + 21 张 mirror snapshot，22/36 张 5-bit；4444 的 slot0000/0219 与 8 张全梯度
> 不动）还原成 replication；④ slot-216 车牌 atlas 在 roster 重排后、上传前套同一逆变换
> （565：R/B 5-bit、G 6-bit）。证据：same_run.rdc image 1036（FLG1）replication **0 差**（round
> 54 px / 84 ch / max 1；`q<<3` 354 px / 1,055 ch / max 7）；image 7259 mip0 逆变换后
> **16,384/16,384 texel 全等**（R698 round 快照曾差 4,268 px）；R327 的 round 来自把 journal PNG
> 快照当 GPU 最终采样值。结果：非云 diff 52,474→**12,466**（1→10,984、2→918、3→303、4→253、
> 5→3、6→5，max 6）、MAE 0.717470060→**0.715688738**、band y720–960 mean 0.0112359→**0.0090744**
> / diff 16,658→**11,834**、band y960–1200 18,016→**352**、y0–240 1,979→**105**；全帧 diff
> 772,723→**732,217**、全帧 >16 **115,460 不变**（全在云带）、>64 0、max 30。
> **残余**：全帧 >16 **115,460 全在天空带**（云 per-run：90,487 + 24,973）；**非云 >16=0、>8=0、
> >4=8**；非云 diff **12,466**（max 6；1→10,984、2→918、3→303、4→253、5→3、6→5），其中
> **12,456 被 sky-gradient quad（1×1）几何覆盖、11,916 被 cloud-texture quad 覆盖、两者都不覆盖
> （非天空）只有 10 px（P207 HUD）** → 是 240–720 云带同一套天空绘制的尾巴；`NFS4_NO_FOG=1`
> 只有 2,658 / 12,466 变化，排除 fog rounding。不能写“0 差异”或“只剩云”。
> **数据级 gate 不变**：R704 gate `build/recon/round704/r704_final_gate.json`（sha256
> `2514d573…`）numeric+raw PASS **7/7**（P207,P327,P328,P447,P448,P537,P538）、pending
> **[P208]**、raw pending []、ready=false / PARTIAL_NOT_READY；与 R703 gate 的 numeric/status leaf
> 逐项相同（只 inputs 路径 + pipeline hash 不同）；present 不参与 gate、无 MAE 门槛、未用 oracle
> 调参；未重跑 (A) 与参考图（仍 R686 0.247662117 / 53.018380 / 40.629711 / 41.529386）。
> tests `nfs4-assets --lib` **45 passed / 0 failed / 1 ignored** + `nfs4-engine --lib` **278 passed**
> （lead test fix `8c588004` 把 round320 tint 测试的 journal 期望也应用
> `journal_snapshot_replication_fix`）。工件：`r704_final_4k.png`（`c4d49db4…`）、
> `r704_final_gate.json`（`2514d573…`）、`r704_final_4k_trace.bin`（`1c8e4b72…`，883 draws /
> 10,050 tris）、`r704_final_gate_trace.bin`（`75343c71…`）、
> `build/recon/round705/s5_docs704_stats.json`（`23d54832…`，只读统计，36/36 checks）。
> 完整记录：[TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)（Round 704）。

> **Round 703 更新（历史）—— R702 props 相位 + R703 FLG 动画帧后 present (B) 基准（report-only，不是 PASS）**：
> HEAD `d51a66e9`（R703 fix `50013486`；base `7c7521dd`；R702 fix `f8dd5a82`→`7c7521dd`，base
> `8ee34ebf`）。engine PNG `build/recon/round703/r703_anim_4k.png`（sha256 `30ac4e55…`）vs retail
> `same_run_4k.png`（sha256 `5a48141e…`）：RGB MAE **0.717470060**、PSNR **38.539274 dB**、
> max **30**、diff **772,723 px / 9.316201 %**；RGBA MAE 0.538102545、alpha-only diff 0；
> MSE 9.10233872653035；全图绝对误差和 17,852,951。band/HUD：y240–480 **64.594 %**、
> y480–720 **35.016 %**（云带，合计 99.610 %）、**y720–960 0.174 %**（mean **0.0112359**、
> diff **16,658**、>8 0、**>16 0**、**>64 0**、max **6**）、**y960–1200 0.112 %**（mean
> 0.007235605、diff 18,016、>16 0、>64 0、max 6）、y0–240 0.013 %、y1200–1440 0.075 %、
> y1440–1680 0.005 %、y1680–1920 0.011 %、y1920–2160 0.000 %；HUD 框 MAE 0.001509 /
> share 0.0058 %。
> **R702 props 两条规则**：① 排序 = **4000 档 view-z 深度桶**：
> `bucket = clamp(int((avg_z − a2 + 6.0) * 8.0), 0, 3999)`（`sub_523520`），a2 四条 chunk 链表 =
> **0/10/6/0**；`sub_523810(a1=1)` 从 bucket 3999→0（远→近）、桶内追加序；horizon 两对象
> append list2 末尾并 clamp 3999 → 最先画。② 分类 = **material flags bit4**（`mat[8]&4`）：
> 解码纹理有 alpha==0 texel → `sub_532920`/`sub_530430` 置位、`sub_5334F0` 写
> `mat[8]|=4; mat[9]=0xFF`，不是名字启发式（pairfinal 42 项 = oracle props 名集合、不含 STRF；
> FSH 复算 148/152）。改 `track.rs`（`texture_cutout`→`alpha_test`）+ `lib.rs`
> （`retail_props_sorted`）；band y720–960 >16 **689→225**、>64 97→2、MAE
> 0.720658115→0.718199428。
> **R703 FLG 动画帧**：`sub_434690` 的 `animflags!=0 && texflags&0x20==0` 分支
> `material = raw + (dword_853B5C/(animflags>>3)) % (animflags&7)`；HILLS 仅 2 个 animflags=43 的
> FLG 多边形（raw 59，texflags 0x8000）→ step 5/count 3；tick451 → (451/5)%3=0 → content 59 =
> **FLG1**（不是硬编码 FLG3/61；RDC image 1036 与 FSH 59 1024/1024 texel 全等）；`TextureAnim`
> + `TrackBatch.anim`/`Batch.anim` + draw loop 用 `sim_clock.ticks()` 解析
> `tex_key="tr:{content_at(tick)}"`；band >16 **225→0**、>64 2→0、MAE **0.717470060**、band mean
> 0.0178002→**0.0112359**、diff 17,021→**16,658**、max 69→6；全帧 diff 773,086→772,723、max
> 69→30；R702→R703 PNG 差分 382 px（bbox 1681..1754 × 864..885，全在 y720–960）。tests
> `nfs4-assets --lib` **44** + `nfs4-engine --lib` **275 passed**。
> **残余**：全帧 >16 **115,460 全在天空带**（云 per-run：90,487 + 24,973）、全帧 >64 0、max 30；
> **非云 >16=0、>8=0、>4=8**，但**非云 diff 52,474**（max 6；**1→50,987**、2→923、3→303、
> 4→253、5→3、6→5），**diff=1 的 50,987 px 待归因**（R704 s4-diff1）。不能写“0 差异”或
> “只剩云”。**数据级 gate 不变**：R703 gate `build/recon/round703/r703_anim_gate.json`
> （sha256 `e92fae58…`）numeric+raw PASS **7/7**（P207,P327,P328,P447,P448,P537,P538）、pending
> **[P208]**、raw pending []、ready=false / PARTIAL_NOT_READY；与 R702 gate numeric/status leaf
> 逐项相同；present 不参与 gate、无 MAE 门槛、未用 oracle 调参；未重跑 (A) 与参考图（仍 R686
> 0.247662117 / 53.018380 / 40.629711 / 41.529386）。工件：`r703_anim_4k.png`（`30ac4e55…`）、
> `r703_anim_gate.json`（`e92fae58…`）、`r703_anim_4k_trace.bin`（`f2c819d7…`）、
> `r703_anim_gate_trace.bin`（`0f9a1b4d…`）、`build/recon/round704/s5_docs703_stats.json`
> （`aa565e8b…`，只读统计，22/22 checks）。完整记录：
> [TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)（Round 703）。

> **Round 700 更新（历史）—— s4 draw-order fix 后 present (B) 基准（report-only，不是 PASS）**：
> R699 已把 R698 残余的 29 个 >16 全部归因 draw order（24 px 标线顺序 + 5 px 深度顺序；
> `build/recon/round699/s4_residue699_REPORT.md`）。R700 从 oracle 539 条 draw 的逐三角形 block
> 归属 + FRD `block[133].nbdData` 表读出 retail 逐 road-block 的 draw order：前段静态 block run =
> `nbdData` 有效 entry 表顺序按 `view0_pass` 过滤 → **`0,1,2,3,4,5,6,133,134,135,7`**（不是升序），
> 每 block 内 static 按 texture 升序，然后 chunk-6 标线每 VRoad 行 **centre(slot7)→edge(slot1)**。
> fix：`crates/nfs4-assets/src/track.rs` 加 `TrackBatch.block: Option<u16>`、block.objects 独立
> `obj_buckets`、merge key 每 `(block, texture)` 一个 batch（不再 250 m cell 合并）；
> `crates/nfs4-engine/src/lib.rs` `build_frd_marking_rows`（chunk6 标线 per-row centre→edge）、
> per-frame `scene_order` sector 规则（`sector_rule_neighbours[sector]` 表序 filter `view0_pass`）、
> TRF2 depth-sort 修正（batch index vs position）；规则来自运行期 sector 表/FRD，没有 oracle
> draw 号硬编码；commit `97c25601` → 合入 `7d89a802`（2 files +214/−25；base `a921664c`）；
> `cargo test -p nfs4-engine --lib` **275 passed**；4K trace **883 draws / 10,050 tris**（base
> 640 / 10,050；按 (state,flags,phase) 三角形总数与 base 逐项相同）。HEAD `7d89a802`。4K engine PNG
> `build/recon/round700/draworder700_final_4k.png`（sha256 `73ea3416…`）对 tick451 retail
> `same_run_4k.png`（sha256 `5a48141e…`）：RGB MAE **0.720658115**、PSNR **38.478524 dB**、
> max **106**、diff **773,771 px / 9.328836 %**；RGBA MAE 0.540493586、alpha-only diff 0；MSE
> 9.230558770576131；全图绝对误差和 17,932,280。band/HUD 复核（share 按 17,932,280 重算）：
> y240–480 **64.308 %**、y480–720 **34.861 %**（云带，合计 99.169 %）、**y720–960 0.616 %**
> （mean 0.039928、diff 17,706、>8 867、**>16 689**、**>64 97**、pixel-max 106；bbox
> x1683..2254 y864..950 = 起步倒计时灯区域，**尚未归因 UNKNOWN**）、y960–1200 **0.112 %**
> （mean 0.007236、diff 18,016、**>16 0**、>64 0、pixel-max 6）、其余各带合计 0.103 %；HUD 框
> （y1680–2160 x0–480）MAE **0.001509** / share **0.0058 %**。修后 y960–1200 的 R698 29 个 >16
> 全部清零（R698 0.008353 / 0.129 % / 18,154 / 29 / 0 / 58）；R698→R700 PNG 直接差分 477 px
> （bbox x1686..2311 y865..1065，maxd 93；y720–960 337、y960–1200 140）。**残余/未闭环**：
> **除云外非零：灯区 0.616 %**，y720–960 仍有 689 个 >16（R698 728；其中 97 个 >64），尚未归因
> UNKNOWN；全帧 >16 = **116,149 = sky 115,460 + 灯区 689**，全帧 >64 = 97；y960–1200 仍有
> 18,016 个 >0 的 1–6 级差；云带 y240–480 64.308 % / y480–720 34.861 % 未归因闭合；
> **中段 props 相位（oracle od294..431，138 draws）未复现**；只测了 HILLS tick451 4K 与 canonical
> default gate。R698 0.720844184 / 38.476477 dB / 773,983 px / 9.331392 %、R697 0.721166651 /
> 38.472363 dB / 774,214 px / 9.334177 %、R696 0.723110653 / 38.411313 dB / 774,848 px /
> 9.341821 % / max 119、修前 canonical 0.795548603 / 37.391125 dB / 809,939 px / 9.764890 % /
> max 206 与 R686 v6d 1.024205769 保留为历史对照。工件：
> `build/recon/round700/draworder700_final_result.json`（`f03f5cc4…`）、
> `draworder700_final_gate.json`（`92f7c41e…`）、`draworder700_final_4k_trace.bin`（`696967cf…`）、
> `draworder700_final_gate_trace.bin`（`d40e1b77…`）、`s5_docs700_stats.json`（`6f24d3ee…`，只读统计，
> contract_checks 11/11）及 run log/state。R698 `s4_residue698_*`、R697 `s4_paletteidx697_*`、
> R696 `s4_carresidue_*` 与修前 `canonB_*` 保留为历史。
> **数据级 gate 不变**：同 HEAD `draworder700_final_gate.json` 仍 numeric+raw PASS **7/7**
> （P207,P327,P328,P447,P448,P537,P538）、pending **[P208]**、raw pending `[]`、`ready=false` /
> `PARTIAL_NOT_READY`；**canonical gate 7/7 unchanged**（top-level 与 R698 同；matched tris/verts/
> color/raw exact 逐项相同；`engine_draws` P327 248→331、P447 3→163 来自每 block texture / per-row
> 标线拆 batch；layer tiebreak changed pairs→0）。present 不参与 gate、**不设 MAE 门槛**、未用 oracle
> 调参。完整记录 [TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)。

> **Round 698 更新（历史）—— s4 slot-216 plate-atlas roster fix 后 present (B) 基准（report-only，不是 PASS）**：
> P327 的 4 个后牌照 quad（draw 218/215/209/206，tex 281）采样 `runtime:216` 128×128 plate-name
> atlas（2×4 cells，64×32）；内嵌 atlas 是 pairfinal journal GPU shadow，cell 按 pairfinal roster
> `[River,Ace,Bogey,Scream,Bully,Gotcha,Sleepy,Wild 1]` 排列，而 R505 tick451 same-run roster 为
> `[River,Ace,Scream,Gotcha,Bully,Sleepy,Bogey,Wild 1]` → cell2 画成 BOGEY、oracle 是 SCREAM
> （cell3 SCREAM ↔ GOTCHA …）。oracle draw 457 → image 7259（128×128，mips 8，sampler 159 CLAMP）
> 的 mip0 cell1..7 即 tick451 roster；vertices 的 z/rhw/u/v/color 逐 bit 相同，x/y 差 ≤8.5e-7 px
> （其余车牌 quad 同样 bit-exact）→ 不是几何/采样参数差。fix：`crates/nfs4/src/main.rs` 从
> overlay `hud_opponents`（按 grid_slot，racer 数组顺序）设 `NFS4_CAPTURED_RIVAL_ROSTER_NAMES`
> （7 个全非空）；`crates/nfs4-engine/src/lib.rs` 在 alloc `runtime:216` 时调
> `retail_runtime_layers::runtime_plate_atlas_for_roster()`
> （`RUNTIME216_PAIRFINAL_CELL_NAMES`）按名字重排 8 个 cell（cell0=River 固定，cell1..7=roster；
> 未知/长度不对 → None → 旧 static；slot 206 不受影响；env 缺席与 R697 逐字节相同）；新单测 1 个；
> `cargo test -p nfs4-engine --lib` **275 passed**。HEAD `a6999e01`（fix commit `51101dca` →
> 合入 `a6999e01`；base `60ea865c`）。4K engine PNG
> `build/recon/round698/s4_residue698_final_4k.png`（sha256 `8d34c7e8…`）对 tick451 retail
> `same_run_4k.png`（sha256 `5a48141e…`）：RGB MAE **0.720844184**、PSNR **38.476477 dB**、
> max **106**、diff **773,983 px / 9.331392 %**；RGBA MAE 0.540633138、alpha-only diff 0。
> band/HUD 复核（share 按新总误差和 17,936,910 重算）：y240–480 **64.292 %**、y480–720
> **34.852 %**（云带）、y960–1200 **0.129 %**（R697 0.173 %、R696 0.441 %、修前 9.504 %）、
> 其余各带合计 0.727 %；HUD 框（y1680–2160 x0–480）MAE **0.001509** / share **0.0058 %**。
> **残余**：band y960–1200 还有 18,154 diff px（带内 1.970 %）、mean 0.008353、>16 **29**、
> >64 **0**；R697 的 102>16/7>64 中 73>16（含全部 7 个 >64）是 4 个车牌 quad，修后 4 quad 的
> 216 px 内只剩 49 px、**max 1 level**（font raster 1-LSB）；剩余 29 = **P447 24**（draw 196 18 /
> 197 5 / 195 1）+ **P327 draw 126 5**（64×64 tex 72 路边灯/栏），topmost 顶点 bit-exact、
> sampler/mip/MSAA 同，**UNKNOWN 未归因**。相对 R686 v6d（1.024205769 / 31.335919 dB / 839,740 px /
> 10.124180 %）与修前 canonical（0.795548603 / 37.391125 dB / 809,939 px / 9.764890 % /
> max 206）、R697（0.721166651 / 38.472363 dB / 774,214 px / 9.334177 % / max 106）、
> R696（0.723110653 / 38.411313 dB / 774,848 px / 9.341821 % / max 119）：canonical overlay 的
> `hud_opponents` 8 行使两张 engine PNG 的 29,804 个变动 px 全在 x<480 左 HUD 列（HUD 绝对误差和
> 5,688,423→1,043）；R696 s4 fix 把车区 band share 9.504 %→0.441 %，R697 split fix 把它
> 0.441 %→0.173 %，R698 roster fix 0.173 %→0.129 %。同 HEAD 数据级 gate
> （`s4_residue698_final_gate.json`）仍 numeric+raw PASS **7/7**、pending **[P208]**、`ready=false` /
> `PARTIAL_NOT_READY`；**canonical gate 7/7 unchanged**；present 不参与 gate、**不设 MAE 门槛**、
> 未用 oracle 调参。工件：`build/recon/round698/s4_residue698_final_result.json`（`d7740925…`）、
> `s4_residue698_final_gate.json`（`ea26fba7…`）、`s4_residue698_final_4k_trace.bin`
> （`7c786c95…`）、`s5_docs698_stats.json`（`aa7def61…`，只读统计，contract_checks 7/7）及
> run log/state。R697 `s4_paletteidx697_*`、R696 `s4_carresidue_*` 与修前 `canonB_*` 保留为历史。
> 完整记录 [TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)。

> **Round 697 更新（历史）—— s4 palette-idx split fix 后 present (B) 基准（report-only，不是 PASS）**：
> retail rival livery 有**两个** index：`sub_4EF920` 经 `sub_4EF310` 的 **nearest-paint palette
> idx** 取 C10/C11 + paint entry alpha；`sub_508610` → `sub_40A500` 用 **`RacerInfo+0x6C` driver
> id**（`0x5ABC80` 16 行 driver 表的行号）改写 C12 行 + livery mask。R696 把 `RacerInfo+0x6C`
> 近似成 `choose_palette_index(HSV)`。fix 只在 C12/mask 换为 name→driver id（overlay
> `hud_opponents` 名字 → `driver_index_for_name()`；R505 tick451 rival
> `[Ace,Scream,Gotcha,Bully,Sleepy,Bogey,Wild 1]` → `[0,1,2,3,4,5,6]`），C10/C11/alpha 仍
> nearest-paint；无 overlay/名字时回退 R696。R697 roster 证据：
> `RacerInfo=0x7C4D64+0x70*i`；按名字 `+0x6C` 固定 River 0 / Ace 0 / Scream 1 / Gotcha 2 /
> Bully 3 / Sleepy 4 / Bogey 5 / Wild 1 6（R697 fresh 8/8、R683 7/7、pairfinal 8/8、R505
> 反推一致）；`+0x28` paint 不按 name 固定（per-run）。新单测 2 个；
> `cargo test -p nfs4-engine --lib` **274 passed**。HEAD `a1fab08d`（fix commit `d59b8437` →
> 合入 `a1fab08d`；base `772936fe`）。4K engine PNG
> `build/recon/round697/s4_paletteidx697_final_4k.png`（sha256 `363f4f1e…`）对 tick451 retail
> `same_run_4k.png`（sha256 `5a48141e…`）：RGB MAE **0.721166651**、PSNR **38.472363 dB**、
> max **106**、diff **774,214 px / 9.334177 %**；RGBA MAE 0.540874988、alpha-only diff 0。
> band/HUD 复核（share 按新总误差和 17,944,934 重算）：y240–480 **64.263 %**、y480–720
> **34.837 %**（云带）、y960–1200 **0.173 %**（R696 0.441 %、修前 9.504 %）、其余各带合计
> 0.726 %；HUD 框（y1680–2160 x0–480）MAE **0.001509** / share **0.0058 %**。**残余**：
> band y960–1200 还有 18,381 diff px（带内 1.994 %）、mean 0.011253、>16 102、>64 7；
> R696 新出现的 349 个 >16（BMW5 后窗带 325、FF50 24）全部清零；剩余 102/7 是 pre-R696 旧残差
> 的严格子集（bbox x1827..2150 y962..1064；topmost P327 78 / P447 24，>64 = P327 7），
> **非 palette idx、未归因**。相对 R686 v6d（1.024205769 / 31.335919 dB / 839,740 px /
> 10.124180 %）与修前 canonical（0.795548603 / 37.391125 dB / 809,939 px / 9.764890 % /
> max 206）、R696（0.723110653 / 38.411313 dB / 774,848 px / 9.341821 % / max 119）：
> canonical overlay 的 `hud_opponents` 8 行使两张 engine PNG 的 29,804 个变动 px 全在 x<480
> 左 HUD 列（HUD 绝对误差和 5,688,423→1,043）；R696 s4 fix 把车区 band share 9.504 %→0.441 %，
> R697 split fix 把 0.441 %→0.173 %。同 HEAD 数据级 gate（`s4_paletteidx697_final_gate.json`）
> 仍 numeric+raw PASS **7/7**、pending **[P208]**、`ready=false` / `PARTIAL_NOT_READY`；
> **canonical gate 7/7 unchanged**；present 不参与 gate、**不设 MAE 门槛**、未用 oracle 调参。工件：
> `build/recon/round697/s4_paletteidx697_final_result.json`（`c8e6741c…`）、
> `s4_paletteidx697_final_gate.json`（`204c814d…`）、`s4_paletteidx697_final_4k_trace.bin`
> （`80b046c4…`）、`s5_docs697_stats.json`（`f0d3b1e1…`，只读统计，contract_checks 7/7）及
> run log/state。R696 `s4_carresidue_*` 与修前 `canonB_*` 保留为历史。
> 完整记录 [TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)。

> **Round 696 更新（历史）—— canonical overlay + s4 rival-livery HSV fix 后 present (B) 基准（report-only，不是 PASS）**：
> s4-carresidue 修复 rival livery 256×256 漆面纹理错误使用 pairfinal 静态 per-slot 表的问题：R505
> tick451 per-run racer 顺序/HSV 不同 → 旧路径按槽位拿到错漆色。fix 用 R505 overlay `raw_ad4` 的
> per-racer paint HSV（+0xA20/+0xA24/+0xA28）→ `tint_rival_texture_hsv`
> （`crates/nfs4-engine/src/retail_car_tint.rs`；spawn `crates/nfs4-engine/src/lib.rs`；raw_ad4 解析
> `crates/nfs4/src/main.rs`），C12/mask 查原 `nfs4.exe` .data `0x5ABC40/60/98/9C` 表；新单测
> `retail_car_tint::tests::livery_tables_are_indexed_by_palette_entry_and_match_pairfinal`；
> `cargo test -p nfs4-engine --lib` **272 passed**；HEAD `920309bb`（fix worktree commit `1752b412`
> → 合入 `920309bb`；base `d734d7bf`）。4K engine PNG
> `build/recon/round696/present_engine_4k_truedefault_canonical_s4fix.png`（sha256 `a2ae0068…`）对
> tick451 retail `same_run_4k.png`（sha256 `5a48141e…`）：RGB MAE **0.723110653**、PSNR
> **38.411313 dB**、max **119**、diff **774,848 px / 9.341821 %**；RGBA MAE 0.542332990、
> alpha-only diff 0。band/HUD 复核（share 按新总误差和重算）：y240–480 **64.09 %**、y480–720
> **34.74 %**（云带）、y960–1200 **0.441 %**（修前 9.504 %）、其余各带合计 <1 %；HUD 框
> （y1680–2160 x0–480）MAE **0.001509** / share **0.0058 %**。**残余**：band y960–1200 还有
> 18,976 diff px（带内 2.059 %）、>16 455、>64 233；其中 349 个 >16 px 是新出现的（BMW5 后窗带
> 325、FF50 24），因 C12/mask 仍由 `choose_palette_index(捕获 HSV)` 反推 palette idx，而非 retail
> `RacerInfo+0x6C`（`*(*(racer+0x218)+0x6C)`）；待同 run 采 `RacerInfo+0x28`（car_paint_color）与
> `+0x6C` 闭合。相对 R686 v6d（1.024205769 / 31.335919 dB / 839,740 px / 10.124180 %，HUD share
> 22.32 %）与修前 canonical（0.795548603 / 37.391125 dB / 809,939 px / 9.764890 % / max 206）：
> canonical overlay 的 `hud_opponents` 8 行使两张 engine PNG 的 29,804 个变动 px 全在 x<480 左 HUD
> 列（HUD 绝对误差和 5,688,423→1,043，y240–1200 场景带 0 变化）；s4 fix 把车区 band share
> 9.504 %→0.441 %。同 HEAD 数据级 gate（`s4_carresidue_gate.json`）仍 numeric+raw PASS **7/7**、
> pending **[P208]**、`ready=false` / `PARTIAL_NOT_READY`；**canonical gate 7/7 unchanged**；
> present 不参与 gate、**不设 MAE 门槛**、未用 oracle 调参。工件：
> `build/recon/round696/canonB_s4fix_stats.json`（sha256 `694e8f61…`）、`s4_carresidue_result.json`
> （`72b13082…`）；修前 `canonB_compare.json`（`0ff017bc…`）与对比图
> `present_engine_4k_truedefault_canonical_vs_oracle.png`（`579f94f8…`，标题为旧数字）保留为历史。
> 完整记录 [TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)。

Round 682 在 `d2fc7417` 首次同 HEAD 重跑 4K present；**Round 686 在 R685 engine 改动后（HEAD `1c0f613c`，binary `1a41e3ba…`）
再次重跑**（3840×2160）；R686 曾取代 R682，Round 696/697/698 的 canonical (B) 基准见上方 blockquote（R686 表保留为历史对照）。两次 4K run 日志都确认 `retail HUD main textures: atlas=yes font=true marker=true`
（retail HUD snapshot，不是 fallback）。

| 对比 | engine PNG sha256 | oracle | RGB MAE | PSNR | max | diff px / % |
|---|---|---|---:|---:|---:|---:|
| **(A)** default state 4K vs `pairfinal.rdc_4k.png`（旧 `nfs4-thrash` replay，非 retail 真值；同 state 回归轴） | `6e2e8d20…` | `4cca14b7…` | **0.247662117**（R682 0.220926890，+0.026735227） | 34.164593 dB | 255 | 68,648 / **0.827643%** |
| **(B)** truedefault tick451 4K vs tick451 retail PNG（`same_run_4k.png`） | `27052518…` | `5a48141e…` | **1.024205769**（R682 1.050917286，−0.026711516） | 31.335919 dB | 255 | 839,740 / **10.124180%** |

- **R682→R686 归因**：两帧相对 R682 对应 PNG 都只变同一块 **6,686 px**（mask 与逐像素 diff 值相同，bbox `[50,160,134,252]` = 顶左 minimap marker 堆）；B trace 相对 R682 仅 record 390..397（tex 231，32×32，8 个 marker quad；7 个 60→45、1 个 84→63，中心不变，比例 0.75）变化 = R685 marker driver scale `(H/480)/(W/640)`；A 的 marker draws 7153/7154 贡献全局 MAE delta 的 99.73%，B 的 marker 区绝对误差 222,029→473（全局 delta 的 100.0%）。`rival_206` 整数 HSV 公式在这两帧无像素/顶点差。A 的 state probe 记 sim_tick 5/countdown 7.921875（R682 4/7.9375），2 次 identical probe 回到 4/7.9375 且 PNG sha 相同 → wall-clock jitter，无像素影响。
- (A) class 误差份额（R686）：sky 0.000243%（MAE 3.793e-6、9 px、max 1）、scene 5.154799%（MAE 0.019846948、21,772 px、max 106）、**hud 94.844957%**（MAE 1.187359539、46,867 px、max 255）；单 draw 6989 占 66.793864%。R682 的 HUD MAE 1.052216932 / share 94.221125% 留作对照。hud 份额来自 memory 推导的 minimap `H/480` 线宽（2160→9 px，commit `b59e57ca`）——**不得**为旧 replay 回退 5 px。
- **门禁边界**：present 不参与 gate、不是 PASS、不是参考图对照。compare JSON 的 legacy `stage4_report_eligible=true` / `gate.status=PASS` 读的是 2026-12-20 旧 `dense_audit_results.json`（sha `83db3cdb…`，round308 旧 dump 的 audit），不是 final-HEAD 现代 v4 gate；`ready=false` / P208 pending 不变。present report-only。
- 历史：Round 682 `s5_present682`（A 0.220926890 / B 1.050917286；binary `9cba62bb…`）与 Round 672 `s4_present3`（A 0.221033509 / B 1.050917286）保留作对照。R686 报告：`build/recon/round686/s5_present686_REPORT.md`；R686 参考图报告：`build/recon/round686/s5_ref686_REPORT.md`。


---

## 2. 15 + 5 项逐项检查表

**项数**：`REFERENCE_ACCEPTANCE.md` L30–55 的编号项共 15（R1–R6、T1–T4、H1–H5）；再加 5 个
memory-gate/state 覆盖缺口项 **M1–M5** = **20 项**。只按 REFERENCE 编号则 15 项，两种数法都列出。

**状态定义（与草稿 §0 一致，沿用 s5 plan §3 的 M/P/R/G 口径；是 memory-gated 证据等级，不是参考观感）**：

| 状态 | 定义 |
|---|---|
| **PASS** | 该项核心数值条件有当前 HEAD 可沿用的 memory gate / 数值对账直接覆盖，相关 pipeline 的 numeric **和** raw-bit 都 PASS（或等价 class 归因）。**不代表**对参考图观感通过 |
| **PARTIAL** | 只有部分子条件被 gate 覆盖；或只有 numeric（raw 未过）；或依赖 oracle-derived state / 随 state 变化；或只有间接/历史覆盖 |
| **DATA GAP** | 参考构图/标准需要的内容在 HILLS 数据里不存在或与可复现数据不同；不是调参或再截图能闭合的 |
| **UNVERIFIED** | 没有 memory gate / 数值证据覆盖该项最终条件；只剩 Round 682 的 report-only 参考图观测 |

> **PASS ≠ 参考图通过。** s5 plan §3 的 caveat 原文仍成立：M 项只表示有内存证据可引用；Reference
> 的 PASS/FAIL 只有在 final-HEAD 三图对照之后才能填；不要把 M 直接抄成“通过”。本表最后一列是
> `s5_run682_REPORT.md` §7 的**定性观测**（report-only），不是阈值判定的 PASS/FAIL。

### 2.1 15 项 REFERENCE_ACCEPTANCE 检查项

| # | 检查项（L30–55 定性条件） | memory-gate 状态 | memory-gate 证据（current HEAD） | Round 682 参考观感（report-only） |
|---|---|---|---|---|
| **R1** | 路面：灰色沥青 + 白/黄色标线连续、方向正确、无拉伸 | **PASS** | P327 主场景 **6555/6555 tris、19665/19665 v，numeric+raw PASS**（z/rhw/color/uv 全 exact，uv_affine_abs_max=0）；P447 **512/512 tris、1536/1536 v，raw 1536/1536**（标线来自 HILLS TR.FRD chunk6 tex2048/2054 原顶点，非生成式） | **未通过**：沥青近黑蓝；只见左侧黄边线 + 较淡白中虚线，**与 uk_road 左右相反**（参考黄边线在右、路向右弯）；参考白虚线更亮更连续 |
| **R2** | 路面色调/明暗层次（定性） | **UNVERIFIED** | **无 memory gate 覆盖最终路面色调**。P327 只保证顶点 color u32 raw exact（19665/19665）与 UV exact，不是最终像素色调；present 类 `scene` 数字是旧 replay 轴 | **未通过**：区域 candidate 12.34/13.57/30.06 vs reference 70.38/74.68/104.88（Δ −58.05/−61.11/−74.82，region MAE 64.66）；整体过暗、无灰色沥青层次 |
| **R3** | 植被：公告板/低模、朝向合理、alpha 边缘干净 | **DATA GAP** | HILLS 有 TRE1/TRE2/TRF1/TRF2 图素但**没有对应树几何**；成排树只能生成（`configs/s1_road.yaml`）。`trees_at` 是参考图反投影 + greedy 搜索（自注 “Fitted, not derived”），**不是 memory 证据**；P327 static_main 只覆盖实际存在的几何 | **未通过 / 数据缺口**：有 billboard 树（部分绿树冠，但硬矩形边缘、大片黑块；明显黑矩形 billboard box）；树位是 legacy fitted `trees_at` |
| **R4** | 建筑/远景：纹理不拉伸、有明暗层次 | **PARTIAL** | 几何/UV：P327 含 static_main（19665 v raw PASS；uv_affine_abs_max=0）。光照（“明暗层次”）：阶段 2 lighting 函数 verified + P447 阴影条带 raw PASS，但**最终像素级光照无 gate**；高光路径见 R6/T4 | **未通过**：近处有石墙+灯柱+远山，但构图相对参考左右反了；远景很暗、无参考的城堡/石拱门清晰层次；纹理低清、可见贴图拉伸 |
| **R5** | 天空/云：渐变 + 云层，无纯色块 | **PARTIAL** | 天空：P207 composite 的 sky 子集 **132/132 tris、396/396 v、raw 396/396**（uv max 0）。云 P208：canonical default **UNTRACKED_NOT_COMPARED**（best overlap 5/106、counts_equal=false）；run8 numeric PASS（106/106 tris、318/318 v）但 raw **317/318**（1 ULP，pending `[P208]`）；`dword_7C84A4!=0` pano 高半区支路未实现 | **未通过**：天空紫灰、暗，只有大块横向色带/模糊纹理，无参考的明亮阴天云层；天空块边缘可见硬矩形接缝 |
| **R6** | 光照：面有方向性明暗（太阳/环境光）、高光/阴影 | **PARTIAL** | 阶段 2 lighting 函数（`lighting.rs` 3 tests）verified；阴影条带 P447 **1536/1536 raw PASS**。specular：retail tick451 flags bit3 全 clear（P327/P328=36，其余=4），engine 逐组相同 → gate 全组 `engine_specular_enabled_vertices=0` **与 retail 一致、无 per-vertex specular**（Round 683），不是缺口；仍没有最终像素级 lighting gate | **未通过 / 未验证**：画面明显偏暗，看不到参考那种方向光明暗/高光；tick451 oracle 的 per-vertex specular 关闭（参考图亮部的来源仍无 gate）；没有最终像素级 lighting gate |
| **T1** | 隧道内壁/顶部：红白灯带、结构纹理正常 | **DATA GAP** | HILLS 的“隧道”是**混凝土拱桥/拱顶**，参考是**岩石明洞**；没有 tunnel 的 memory gate，且数据本身不是参考的岩石洞 | **未通过 / 数据缺口**：我们的是混凝土拱，不是参考的岩石明洞；内壁很暗，顶部中央有一串白亮/蓝斑，右上有大片矩形贴图平面；参考是亮混凝土拱+岩石质感、红白灯带 |
| **T2** | 隧道内明暗：洞内曝光/灯带 | **UNVERIFIED** | **无 memory gate 覆盖洞内曝光/灯带**；旧 ambient 0.75→0.30、fog_density 等是参考图调参值，不能当推导值。T1 的数据缺口使曝光也不与参考岩石洞可比（data-gap caveat） | **未通过**：内容带 mean 15.9/18.3/37.3 vs 61.5/62.2/78.5（Δ −45.6/−44.1/−41.5）；过暗 |
| **T3** | HUD 叠加：LAP/TIME/表盘位置与参考一致 | **PASS** | 同 H1：P207 hud_main **868/868 tris、2604/2604 v、raw PASS**；composite 1008/1008、3024/3024 raw（canonical default）。uk_tunnel 参考**没有 HUD**（`configs/s2_tunnel.yaml` `hud: false`）→ “与参考一致”无法图检（N/A）；本 PASS 只指 HUD 布局的 memory gate | **一致（两者都无 HUD）**：参考 uk_tunnel 没有 HUD，本 rig 也没有 → 状态一致；HUD 布局检查见 H1 |
| **T4** | 反光/镜面：至少静态高光/环境色 | **PASS（仅 specular-enable 语义）** | **与 retail 一致，无 specular**（Round 683）：retail tick451 全部 539 draws flags bit3 clear（P327/P328=36，其余=4，P551=0；50 条 push records 亦无 bit3）→ 该 oracle 不启用 per-vertex specular；engine canonical trace 逐组 flags 相同，gate 全组 `engine_specular_enabled_vertices=0`。spec 字段非零（P327 6884/19665、P447 1410/1536、P448 84/84；低字节=0、高 24 位未初始化），bit3 clear 时 shader 不读 | **与 retail 一致，无 specular**（per-vertex specular）；tick451 oracle 的 per-vertex specular 路径关闭；参考观感（亮部/环境色）仍未做像素级验证（Round 682 report-only 未通过） |
| **H1** | 布局：Lap/Map/Time/RearView/Position/Dials 位置、比例 | **PASS** | P207 composite：hud_main **868/868 tris、2604/2604 v、raw PASS**；sky 132/132（396 v）；fade 8/8（24 v）；**composite 1008/1008 tris、3024/3024 v、raw 3024/3024**（canonical default tick451 overlay）。caveat（Round 686 更新）：canonical overlay 已删 `hud_canvas_width`（engine 默认物理宽 3840；marker 0.75 由 driver scale 求，final 与 W 无关；§7 Round 685/686）；`hud_opponents.name` 在 Round 683 同 run tick451 直读（memory-verified，per-run 排列）；`rival_primary_k` 已解（整数 HSV 公式）；`rival_extra_parts` 已解（R688 depth 谓词 state；M3 闭合） | **定性通过**：HUD 面板位置/比例与参考一致：左上 LAP+地图、TIME、顶部中央后视镜、右上 tuning 列表、左下 POSITION/RIVER、右下仪表；LAP 1/2 等文字位置一致 |
| **H2** | 文本：字体、数字、颜色与参考一致 | **PARTIAL** | 字形路径/UV 属 P207 hud_main（raw 2604/2604；retail journal `atlas=yes font=true marker=true` 非 fallback）。显示的数字来自 state（tick451：`hud_time_row_draw`、`hud_best_lap_ticks` …），与参考 state 不同 | **部分**：字体/颜色同类；TIME `0:03.59`、best `1:33.84`、LAP `1/2` 一致；但参考对手行有分段时间（`- 0:21.xx`），我们显示 `---------`（state/数据） |
| **H3** | 指针：速度/转速指针角度正确、长度贴合 | **PARTIAL** | 指针几何/UV 属 HUD main（P207 raw PASS）；**角度由 state 决定**（tick451 speed=0、countdown 0.953125 s）。没有“角度 vs 参考”的 gate | **定性通过**：转速针 ~7（rig `demo_rpm=7000`）、车速针近 0（0 kph）、gear N；与参考观感一致 |
| **H4** | 后视镜/小地图：真实内容 | **PARTIAL** | 几何近 exact：present3 (A)（旧 pairfinal replay 轴，report-only）`mirror_viewport` 256,905 px MAE 0.000686/max 2/394 px，`hud_bezel` 0；minimap 线宽按 `_THRASH_drawlinemesh` **H/480**（2160→9 px，commit `b59e57ca`）为内存推导。镜内/地图内容随 state 变 | **部分**：都有真实内容；但后视镜里参考是明亮后方道路/树，我们几乎全黑；小地图白线轮廓形状不同（state 依赖） |
| **H5** | 对手列表：真实内容 | **PARTIAL** | rank/grid_slot/paint_hsv 来自 raw_ad4 内存（+0x2A4/+0x1E8/+0xA20）；name 8 行 Round 683 同 run tick451 直读 `0x7C4D64+0x70i+4`（**memory-verified**，per-run 排列；canonical overlay 的 R505 值是 v4 draw487 glyph UV 反解）；`rival_extra_parts` 已解（R688 depth 谓词 state；M3 闭合） | **部分**：名单/顺序/颜色与参考一致（Ace、Wild 1、Bogey、Sleepy、Bully、Scream、Gotcha、River），POSITION 8/8；参考的每行时间我们显示为虚线（state 差异） |

**15 项小计（memory-gated）**：PASS **4**（R1、T3、H1、T4[仅 specular-enable 语义]）；PARTIAL **7**（R4、R5、R6、H2、H3、H4、H5）；
DATA GAP **2**（R3、T1）；UNVERIFIED **2**（R2、T2）。

**参考观感（Round 682 §7 定性，report-only）**：未通过 **9**（R1–R6、T1、T2、T4；其中 R3/T1 另标
数据缺口，R6 另标未验证；T4 的 specular 缺口已由 Round 683 澄清为与 retail 一致、无 specular）；一致 / N/A **1**（T3：两者都无 HUD）；定性通过 **2**（H1、H3）；
部分 **3**（H2、H4、H5）。另：`hud_start` 车偏蓝（参考银白）、城堡位置不同、全画面偏暗。
**没有任何一项被认证为“达到参考图观感”。**

### 2.2 补充 5 项：memory-gate / state 覆盖缺口项（M1–M5）

| # | 项 | 状态 | memory-gate 证据（current HEAD） | 与参考/未闭环的关系 |
|---|---|---|---|---|
| **M1** | **P208 cloud grid（云）** | **PARTIAL** | canonical default / w2880：`UNTRACKED_NOT_COMPARED`、numeric `NOT_COMPARED`、best overlap 5/106、counts_equal=false。run8：numeric PASS（106/106 tris、318/318 v），raw **317/318**；唯一坏点 v4_idx 164/eng_idx 163，rhw `0x3b140d53`→`0x3b140d52`（1 ULP）、u/v 各 1 ULP；raw pending `[P208]`。root cause 未定论（R673–676：torn-read 不被支持，R676 tick450 无 hybrid） | **不能**用 run8 的 317/318 代替 canonical default 的 gate 状态；也不能写 PASS。R5 天空/云仍差一块 |
| **M2** | **specular / 高光路径** | **CLOSED（Round 683：非缺口，撤回）** | retail v6d tick451 oracle 539/539 draws flags bit3 clear（P327/P328=36，其余=4，P551=0；50 条 push records 亦无 bit3），engine canonical trace flags 逐组相同、全组 `engine_specular_enabled_vertices=0` → **与 retail 一致，无 per-vertex specular**。spec 字段非零（P327 6884/19665、P447 1410/1536、P448 84/84、P207 59/3024、P208 5/318、P328/P537/P538 0；低字节全 0）是未启用字段，bit3 clear 时 shader 不读（`thrash.wgsl` 只有 `flags&8` 才加 spec） | **原 UNVERIFIED 撤回**：R6/T4 不再以 specular=0 为依据；R6 仍 PARTIAL（无最终像素 lighting gate），T4 记与 retail 一致/无 specular（specular-only PASS）。`paint_hsv→206 dark` 已由 Round 685 整数 HSV 公式解掉（非 state；§2.5）；详见 `build/recon/round683/s5_spec683_REPORT.md` |
| **M3** | **oracle-derived state（7 组）** | **CLOSED（Round 688：全部解决，清单为空）** | **Round 688 更新**：`hud_canvas_width` 不再是 state（物理屏宽 3840，R683 同 run tick451 `dword_853A98` 直读；R685 0.75 = THRASH driver `sub_10039380` `(H/480)/(W/640)`，final `k*H/480` 与 W 无关；R686 overlay 已删字段）；`rival_primary_k` 已解（R685 整数 HSV 公式，paint `racer+0x98C` / Vh `+0xA28` / sky `0xFFA0A0C8`，K 仅 legacy fallback）；4 组为 **memory-verified**（R683 同 run tick451 直读，58/58 checks）：`hud_opponents.name`、`hud_map_mode`、`hud_best_lap_ticks`、cloud grid（per-run）；`rival_extra_parts` 已解（**R688** `rival_extra_part_mask_from_state(depth, car_catalog_id)`：depth≤80→:OC、≤30→+:OH+:OD、`car_catalog_id==1`→+:ODL；`depth=forward·(racer.pos−camera.pos)`；overlay/env 字段已删；R505/run8 7/7 masks 复现）。`:ORB/:OLB` 由既有 facing cull 剔除（R688 `s4-orb688`，67/67 checks） | **全部解决**：3 组已解（width 非 state / K 整数 HSV 公式 / extra_parts depth 谓词 state）+ 4 组 memory-verified；canonical overlay 的 R505 name/map 值仍是 v4 反推（per-run 值不可跨 run 套用，但已有同 run 读点）。H1/H2/H4/H5 不再有 `rival_extra_parts` UNKNOWN caveat；M3 由 PARTIAL 改 CLOSED |
| **M4** | **pano 高半区支路 `dword_7C84A4 != 0`** | **UNVERIFIED** | tick451 dump 该 dword=0，只实现了 else 分支；高半区 `[out3[i],out2[i],out1[i],out1[i+1]]`、texture `v81>7` 无 tick451 dump 证据（`STAGE4_FINAL.md` §6 第 5 条） | 与 R5 的天空相关；无该分支的 gate，不能写“天空全部闭合” |
| **M5** | **P551 presentation blit / present 轴** | **UNVERIFIED** | P551：v4 draws/tris/verts 0/0/0，`UNTRACKED_NOT_COMPARED`、`NOT_CONTAINED_IN_ORACLE_BUFFER`，**out-of-scope**；present 从来是 report-only，不参与 gate（§1.5） | `ready=true` 要求所有 in-scope pipeline numeric+raw PASS；P551 不算。present final-HEAD (A)/(B) 只是 report-only |

**20 项小计（memory-gated，按上表逐项状态合计，Round 688 更新）**：PASS **4**（R1、T3、H1、T4）[T4 仅 specular-enable 语义]；PARTIAL **8**（R4、R5、R6、H2、H3、H4、H5、M1）；DATA GAP **2**（R3、T1）；UNVERIFIED **4**（R2、T2、M4、M5）；CLOSED **2**（M2，Round 683 撤回；M3，Round 688 全部解决）。4 + 8 + 2 + 4 + 2 = **20**。

>
> **Round 683 specular 澄清（tick451，只改判定不改数字）**：retail v6d tick451 oracle 的 539/539 draws
> flags bit3 全 clear（P327/P328=36，其余=4，P551=0；50 条 retail push records 亦无 bit3），engine canonical
> trace 逐组 flags 相同、全组 `engine_specular_enabled_vertices=0` → **与 retail 一致，无 per-vertex
> specular**。spec 字段本身非零（P327 6884/19665、P447 1410/1536、P448 84/84、P207 59/3024、P208 5/318；
> 低字节全 0）是未启用字段；retail fragment shader 只在 flags bit3 set 时加 spec，所以 raw 判据忽略它符合
> retail。故 T4 的 memory-gate 改记 PASS（仅 specular-enable 语义）、M2 撤回（CLOSED）；R6 仍 PARTIAL
> （无最终像素级 lighting gate）。证据：`build/recon/round683/s5_spec683_REPORT.md`、`spec683_analysis.json`。

> **修正草稿的一处合计（Round 682 原稿记录）**：`s5_checklist682.md` §2 / `s5_checklist682_REPORT.md` §2.1 写“20 项小计
> PASS 3 / PARTIAL 8 / DATA GAP 2 / UNVERIFIED 7”，但它自己的 M1–M5 逐项状态是
> PARTIAL 2（M1、M3）+ UNVERIFIED 3（M2、M4、M5），与 15 项小计（PARTIAL 7、UNVERIFIED 3）相加
> 应为 **PARTIAL 9 / UNVERIFIED 6**（3+9+2+6=20）。本文件以逐项状态为准；Round 682 原稿为 **PASS 3/20**
> （R1、T3、H1）；Round 683 更正为 PASS 4/20（T4 仅 specular-enable 语义）、M2 CLOSED，见上方 blockquote。

### 2.3 memory-gate 索引（canonical default / tick451，Round 686）

R686 在 HEAD `1c0f613c` 构建并重跑 canonical default（overlay 无 `hud_canvas_width`）、run8 no-K、6-tick；
`git diff --stat 1c0f613c..ec2ccd25 -- crates tools configs scripts` 为空（只有 docs/data overlay 与 handoff docs）。
gate 文件：`docs/data/round678_canonical_gate_result.json`（Round 694 起 = `build/recon/round693/s4_gatespec693_canon_gate.json`，sha256 `0f745396…`，75,594 B；Round 691–693 为 R689 verify `build/recon/round689/s4_gateverify689_canon_gate.json`，sha256 `5702abb2…`；R686 当时 sha256 `295e627d87f94687db21e5f668e5f114979e3b93608867047ac9311860505ce7` = `build/recon/round686/overlayclean686_gate.json`；R678 旧 sha `d2ee989d…` 为历史）。

| pipeline | scope（gate 内） | v4 draws / tris / verts | matched tris / verts | numeric | raw-bit |
|---|---|---:|---:|---|---|
| **P207**（composite） | hud_main + sky + fade | 35 / 1008 / 3024 | 1008 / 3024 | PASS | PASS（3024/3024） |
| ↳ hud_main | HUD 主列表/文字/仪表 | 14 / 868 / 2604 | 868 / 2604 | PASS | PASS（2604/2604） |
| ↳ sky | 天空渐变/pano | 20 / 132 / 396 | 132 / 396 | PASS | PASS（396/396） |
| ↳ fade | fade quad | 1 / 8 / 24 | 8 / 24 | PASS | PASS（24/24） |
| **P327** | 主场景（static_main + rival main + plate + mirror） | 308 / 6555 / 19665 | 6555 / 19665 | PASS | PASS（19665/19665） |
| **P328** | rival 206 dark/additive | 7 / 1805 / 5415 | 1805 / 5415 | PASS | PASS（5415/5415） |
| **P447** | FRD chunk6 标线 + 阴影条带 | 169 / 512 / 1536 | 512 / 1536 | PASS | PASS（1536/1536） |
| **P448** | lensflare | 14 / 28 / 84 | 28 / 84 | PASS | PASS（84/84） |
| **P537** | start-light panel | 2 / 34 / 102 | 34 / 102 | PASS | PASS（102/102） |
| **P538** | go glow | 1 / 2 / 6 | 2 / 6 | PASS | PASS（6/6） |
| **P208** | cloud grid | 2 / 106 / 318 | —（未比较） | NOT_COMPARED | — |
| **P551** | presentation blit | 0 / 0 / 0 | —（未比较） | NOT_COMPARED | out of scope |

- 顶层：`numeric_pass_pipelines = [P207,P327,P328,P447,P448,P537,P538]`、
  `pending_pipelines=[P208]`、`raw_bit_pass_pipelines = 同上 7 条`、`raw_bit_pending_pipelines=[]`、
  `missing_in_scope_pipelines=[]`、`out_of_scope_pipelines=[P551]`、`ready=false`、
  `status="stage4_v4_gate PARTIAL_NOT_READY"`。
- P207 composite `status=MAPPED_COMPOSITE_FULL_NUMERIC_PASS`、`numeric_gate_scope=composite_full`、
  `raw_bit_exact_status=PASS`、`composite_scope_granted=true`、`all_subsets_numeric_pass=true`、
  `all_subsets_raw_bit_pass=true`、`not_granted_reasons=[]`。
- 所有 numeric PASS 组均 `matched_tris == v4_tris`、`engine_only=0`、`v4_only=0`、
  `coverage_agreement=1.0`、`pair_bad=0`、`failed_checks=[]`。P327 class 归因 =
  `rival_main 10800 + rival_plate 42 + static_main 8079 + static_mirror 744` = 19665；
  P328 = `rival_alpha206` 5415。
- 所有组 `engine_specular_enabled_vertices=0`；x/y NDC 不在 raw-all 判据内（P537/P538 存在 1–2 ULP
  的 NDC↔像素表示差），z/rhw/color/uv 仍全 exact。
- **Round 683**：retail tick451 的 539 draws flags bit3 亦全 clear（P327/P328=36，其余=4，P551=0；50 条
  push records 同），engine 逐组 flags 相同 → `engine_specular_enabled_vertices=0` 与 retail 一致（无
  specular 路径，非缺口）；`spec_exact`/`ignored` 数值不变，raw 判据的 spec-ignore 语义符合 retail。
- **w2880**：`build/recon/round672/lead_gate_w2880.json` 与 canonical default 的全部非 hash /
  非 inputs-path 字段相同（numeric PASS 7、pending P208、raw pending []、ready=false）。
- **run8（R686 no-K）**：`build/recon/round686/run8_gate.json`（sha `2aafc57f…`）：numeric **8/8**；
  raw PASS 7、**raw pending [P208]**（317/318）。**P328 1754 tris / 5262 v raw PASS**（R685 整数 HSV 公式；
  overlay `run8_overlay_no_k.json`、env 无 K）；P327 6478 tris / 19434 v；P208 numeric PASS 106/106 tris。
  R672 v2 `run8final2_gate_v2.json`（sha `b9157b32…`）数字相同，保留作历史基线。
- **6-tick（R686 `build/recon/round686/sixtick/`）**：tick 451/453/459/460/461/462 的 6/6 numeric+raw PASS
  都是 P327,P328,P447,P448,P537,P538；每 tick `pending=[P207,P208]`、`raw pending=[]`、`ready=false`。
  与 R673 基线逐字段相同；trace 只差 record 390..397（8×6-vertex marker quads，R685 scale 0.75）。
  这是 6 条已修 pipeline 的跨 tick 稳定性回归，**不是** 8 条全过。
- **R687 文档同步未重跑 gate**（约束“只读/文档、不要 cargo”）；三配置仍 `PARTIAL_NOT_READY`、`ready=false`。
- **R688 重跑（当前基线；HEAD `9bac83ac`，merge `9548c83c`；`s4_extradepth688`）**：canonical default 的 gate `build/recon/round688/s4_extradepth688_canon_gate.json`（sha256 `b37ebb47…`；trace `0d5b1a1e…`；env `22d6bfb7…`；无 `NFS4_CAPTURED_RIVAL_EXTRA_PARTS`）→ numeric+raw PASS 7、pending [P208]、raw pending []；P207 composite 1008/1008、raw 3024/3024；P208 `UNTRACKED_NOT_COMPARED`。run8（overlay `s4_extradepth688_run8_overlay_no_parts.json`，无 `rival_primary_k`、无 `rival_extra_parts`）`build/recon/round688/s4_extradepth688_run8_gate.json`（sha256 `a36653f5…`；trace `70641fdb…`）→ numeric 8/8、pending []、raw PASS 7、raw pending [P208]（317/318）；P327 6478/19434、P328 1754/5262 raw PASS。6-tick（451/453/459/460/461/462）`build/recon/round688/sixtick/` → 每 tick 6/6 numeric+raw PASS、pending [P207,P208]。与 R686 非 hash 字段 0 diff；trace 640/640 records，Rvx 顶点 payload 0 diff，438 条 record 只 `first_index/first_vertex` 偏移（超集顶点缓冲）。`s4_extradepth688_finalgate.json`（sha256 `2a16b84c…`）61/61 checks；`cargo test -p nfs4-engine --lib` 268 passed。`nfs4_extradepth688.exe` sha256 `28f7ee4a…`。


---

## 3. 未闭环 / 数据缺口清单（必须原样带到结论）

1. **P208 云 / 唯一 in-scope raw 残差**：canonical default / w2880 为 `UNTRACKED_NOT_COMPARED`
   （best overlap 5/106、counts_equal=false）；run8 numeric PASS 但 raw **317/318**（v4_idx 164 /
   eng_idx 163；rhw `0x3b140d53` vs `0x3b140d52` 1 ULP；u/v 各 1 ULP）；root cause 未定论
   （torn-read 不被支持；R676 tick450 两次 pass 均 clean T2 R、无 hybrid；无合法修法）→ **M1**。
2. **oracle-derived state（Round 688：清单为空，7 组全部解决）**：`hud_canvas_width` 不再是 state（物理屏宽 3840，`dword_853A98` 直读；marker 0.75 = driver scale，final 与 W 无关；R686 overlay 删字段）；`rival_primary_k` 已解（R685 整数 HSV 公式，非 state）；`hud_opponents.name`、`hud_map_mode`、`hud_best_lap_ticks`、cloud grid 为 **memory-verified**（R683 同 run tick451 直读，58/58 checks；per-run）；`rival_extra_parts` 已解（**R688** `rival_extra_part_mask_from_state(depth, car_catalog_id)`：depth≤80→:OC、≤30→+:OH+:OD、`car_catalog_id==1`→+:ODL；overlay/env 字段已删）。`:ORB/:OLB` caveat 闭合（R688 `s4-orb688`：1-sided facing cull；4 tri 被剔；不改 engine）。**M3 → CLOSED**；不再有依赖 oracle-derived state 的 caveat（per-run 值仍需按 run 读内存） → 依赖它的 H1/H2/H4/H5 不再带该项 caveat。
3. **（Round 683 澄清：非缺口，原项撤回）specular / 反射**：retail v6d tick451 oracle 的 539/539 draws
   flags bit3 全 clear（P327/P328=36，其余=4，P551=0；50 条 push records 亦无 bit3），engine canonical
   trace 逐组 flags 相同、gate 全组 `engine_specular_enabled_vertices=0` → **与 retail 一致，无 per-vertex
   specular**。spec 字段本身非零（P327 6884/19665、P447 1410/1536、P448 84/84；低字节=0、高 24 位未初始化）
   但 shader 只在 bit3 set 时读它 → 不是缺口。原 **M2** 撤回；`paint_hsv→206 dark` 已由 Round 685 整数 HSV 公式解掉（非 state；§2.5）。
4. **pano 高半区 `dword_7C84A4 != 0` 未实现**：tick451 dump 该 dword=0，只实现 else 分支；
   高半区/`v81>7` 无 dump 证据 → **M4**；R5 云/pano 仍差一块，不能写“天空全部闭合”。
5. **HILLS 数据缺口**：
   - **R3 成排树**：有 TRE1/TRE2/TRF1/TRF2 图素、**无树几何**；`trees_at` 是参考图反投影 + greedy
     拟合（`configs/s1_road.yaml`，自注 “Fitted, not derived”），不是 memory 证据。
   - **T1 岩石明洞**：HILLS 是混凝土拱桥/拱顶，参考是岩石明洞；不应为参考图伪造岩石洞。
   - 旧文档的其它数据限制（木栏仅白色 FNC1、石墙材质、车牌）本轮未逐项重验，仍按旧记录列为
     未闭环参考差异，不声称已复现或已闭合 → **DATA GAP**（R3、T1）。
6. **R2 路面色调/明暗层次没有 memory gate**：P327 只保证顶点 color u32 raw exact（19665/19665）
   与 UV exact，**不是最终像素色调**；Round 682 的 region MAE 64.66 等只是 report-only；
   旧 R2 阈值（Δ≤10）作废。→ **UNVERIFIED**。
7. **T2 洞内曝光/灯带没有 memory gate**；旧 ambient/fog 值只是参考图拟合；且 T1 数据缺口使曝光
   也不与参考岩石洞可比。**R4 的最终像素级光照**同样无 gate（只有几何/UV/函数级证据）。→ **UNVERIFIED/PARTIAL**。
8. **三个 reference rig 是参考图拟合 legacy 值**（gamma、`trees_at`、`tex_gain_map`、`road_gain`、
   `fog_density`、`sky_curve`、letterbox…），不是 memory-verified default；20 项的 memory-gate
   状态不是这些 rig 的观感证明，结果也不是 memory 对齐证明。
9. **旧 REFERENCE_ACCEPTANCE 数字/状态全部历史**；旧 drift guard 55.326 / 46.500 / 48.238 只是
   regression note（本轮 MAE 更低 → 旧对称判据会报 DRIFT，不是 FAIL，不改 expected）。
   旧 L607–620 的“三张都有信箱黑边 y85..1450”经 HUD-free 条带复测**仍成立**（ref 85/85；
   candidate 86/86；不要用整行均值量）。
10. **`s1_road` 重复 run 非逐像素确定（R686 仍在）**：R682 3 次 + R686 11 次 = 14 次 run → 7 个变体；
    uk_road MAE 范围 **53.017319..53.034225**（spread 0.016906）；R686 canonical 是第一次 run（`e95ac8bb…`，
    53.018380）。两两 diff 并集只在 bbox [1014,86,2729,602]（30,635 px）；与 R682 canonical 只差 539 px
    （bbox 1539..1578,536..602），是既有非确定性而非 R685 改动。`s2_tunnel`/`hud_start` repeat 逐字节相同。
    未改代码去“修”它。
11. **Round 682 参考图定性观测（s5-run682 §7）**：R1–R6 未通过；T1/T2/T4 未通过或未验证；
    T3 一致（两者无 HUD）；H1/H3 定性通过；H2/H4/H5 部分。其中 **R1 构图左右镜像**（黄边线
    在左 vs 参考在右）、**偏暗**（全帧均值低 31–48 级；R2 区域 Δ −58/−61/−75）、
    **hud_start 车偏蓝**（参考银白）是最刺眼的新观测。旧 `build/metrics`（Dec 21）与新图差
    old-vs-new MAE 32.448/49.986/0.81 → **旧图不能当 final-HEAD 证据**。
12. **present 非 PASS**；R686 present (A)/(B) 只是 report-only、不是参考图对照；legacy
    `stage4_report_eligible=true` / `gate.status=PASS` 仍来自 2026-12-20 旧 audit（sha `83db3cdb…`）。
    (B) 的 state caveat（truedefault 用 v6d overlay、无 `hud_opponents`）仍在；R686 起 canonical overlay 也无 `hud_canvas_width`、默认 3840；
    (A) 的 oracle 是旧 `nfs4-thrash` replay，不是 retail 真值。R686 (A) 0.247662117 / (B) 1.024205769，
    R682→R686 变化归因 marker driver scale 0.75（§1.5）。
    `ready=false` / P208 pending / 参考观感未达标均不变。
13. **P551 out-of-scope**（presentation blit，0 draws）；`ready=true` 还差所有 in-scope 的
    numeric+raw（当前 canonical default/w2880 仍 pending P208；run8 raw pending P208）。
14. **内存 gate 与参考观感冲突时以内存为准**（`PHASE_GOALS` 硬规则 3）：例如 R1 memory PASS 与
    参考 FAIL 并存、minimap H/480 线宽是内存推导而旧 replay 是 5 px 自洽——不得为参考图或旧 replay
    回退 memory-verified 的 shader/算法/线宽。

---

## 4. 结论（诚实）

1. **阶段 5 检查已执行**：Round 682 在 `d2fc7417` 首次三张参考图新对照（report-only，无阈值）+
   present (A)/(B) 重跑 + 15+5 项逐项检查表与未闭环清单；**Round 686 在 R685 engine 后（HEAD `1c0f613c`）重跑**
   三图与 present，R687 把本文件主数字刷新到 R686（R682 数字保留对照）。
2. **就参考图观感门槛而言，诚实结论仍是未达到“最低通过”**：R686 三张全帧 MAE **40.630–53.018 / 255**、
   PSNR 11.09–13.75 dB、SSIM(gray) 0.484–0.540，candidate 全帧平均比 reference 暗 31–48 级；
   定性上 R1–R6 未通过；T1/T2/T4 未通过或未验证；T3 一致/N/A（两者无 HUD）；H1/H3 定性通过；
   H2/H4/H5 部分。**不是“三张参考图达标”。**
3. **memory-gated 证据等级（Round 688 更新）：PASS 4/20**（R1、T3、H1、T4[仅 specular-enable 语义]），PARTIAL 8、DATA GAP 2、UNVERIFIED 4（R2、T2、M4、M5）、CLOSED 2（M2、M3）；其中 15 个 REFERENCE 项为 PASS 4 / PARTIAL 7 / DATA GAP 2 / UNVERIFIED 2。
   4 个 PASS 只表示相关数值条件有 memory gate 覆盖，**不代表参考图观感通过**；R1 的 PASS 只指标线几何/UV（且依赖 legacy rig 的 tick451 gate），不指参考帧的构图方向；T4 的 PASS 只指 specular-enable 语义与 retail 一致（tick451 无 per-vertex specular），不指参考观感。
4. **现代 v4 gate 仍 `ready=false` / `PARTIAL_NOT_READY`**：R688 canonical default 与 w2880 numeric+raw PASS 7、pending P208（UNTRACKED_NOT_COMPARED）；run8 numeric 8/8、raw PASS 7、raw pending P208（317/318，1 ULP）；6-tick R688 6/6（6 条）仅证已修 pipeline 稳定；**oracle-derived 7 组（Round 688）已全部解决、清单为空**（`hud_canvas_width` 非 state、`rival_primary_k` 整数 HSV 公式、`hud_opponents.name`/`hud_map_mode`/`hud_best_lap_ticks`/cloud grid R683 memory-verified、`rival_extra_parts` R688 depth 谓词 state）；specular-enable 与 retail 一致（tick451 flags bit3 clear，无 per-vertex specular；Round 683）；`:ORB/:OLB` cull 闭合（R688）；P551 out-of-scope。
5. **present 仍只是 report-only**：present (B) **0.715536868248**（R719/R720 = R696–R720 修复链后；base 8fb7d72b；代码基线 R719 `b7d108f4`；R716 `d73039f5`/`409c5775`/`30d945d4`、R717 `4f41ddbb`、R719 `b7d108f4`；f64；报告 f32 0.715536892414；PSNR 38.540246168 dB、diff 8.787724 % / 728,889 px、max 30（全帧 >16 115,458 全在云带）；HUD 框 0 diff；车区 y960–1200 diff **0**、mean 0、**>16 0**、>64 0、max 0；band y720–960 mean **0.008283782**、diff **9,811**、**>16 0**、**>64 0**、max **4**；**非云 >16=0**，但**非云 diff 9,812**（1→8,350、2→908、3→301、4→253，max 4；9,811 是 per-run 云尾巴 + 1 个 FS px）；same-run cloud ablation **1**（1→1，max 1；全帧 **2** 含 (1641,305)、MAE 8.037551424e-08、max 1 / >16 0）；**除 per-run 云外 = 1 px（不是 0）**；剩余 2 px = naga-vs-glslang FS codegen（NV FMix SASS 降级不同；R720 retail FS 注入 → 全图 0 diff，仅诊断；naga-only 7 变体无解）→ **UNKNOWN / partial**；R716 修 UNORM vertex color/spec + fogColor reciprocal /255 → 46→24、base 9,814；R717 tick451 cloud overlay v 用 RDC VB 位型 → 24→3；R719 leftover XObj 进 props 深度桶 walk → 3→1（只 (1787,176)）；4K trace 883 draws / 10,050 tris（cloud ablation 826 draws）；R719 tests `nfs4-engine --lib` 281 passed、`nfs4-gfx --lib` 24 passed；R721 未跑 cargo；[TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)）；
   (A) 仍 R686 **0.247662117**（对旧 replay 的回归轴）；R715 0.715538355195 / 728,920 / 9,836、R709 0.715550893776 / 728,972 / 9,857、R704 0.715688738、R703 0.717470060、R702 0.718199428、R700 0.720658115、R698 0.720844184、R697 0.721166651、R696 0.723110653、修前 canonical 0.795548603 与 R686 旧 (B) 1.024205769 为历史对照
   （R682→R686 只差 6,686 px，归因 R685 marker driver scale 0.75）。不是 PASS、不是参考图对照，
   也不改变 gate 的 `ready` 结论；同 HEAD 的 **canonical gate 7/7 unchanged**（numeric+raw PASS 7/7、
   pending [P208]、ready=false；matched tris/verts/raw exact 逐项相同；`engine_draws` P327 248→331、P447 3→163 来自拆 batch）。
6. **阶段 5 的退出门槛是“逐项列清 + 诚实结论”，不是必须宣称画面一致**。本文件履行了报告义务，
   但结论是未达到最低通过、未闭环项仍在（§3）→ **不得宣布阶段 5 / 整体完成**，也**不得**宣布
   “8 条全部 PASS / gate ready=true / state 已全内存化 / present PASS”。

---

## 5. 复现命令 / 工件清单

### 5.1 复现命令（cwd = `D:/GitHub/nfs4`；R686 已由 s5-run686 / s5-present686 执行）

```bash
# 1) R686 三张参考图 run（2730×1536，report-only；binary fd1c4d05…）
OUT=build/recon/round686/reference_final
for cfg in s1_road s2_tunnel hud_start; do
  ./target/debug/nfs4.exe --config "configs/$cfg.yaml" --width 2730 --height 1536 \
      --frames 2 --screenshot "$OUT/$cfg.png" > "$OUT/$cfg.log" 2>&1
done
python build/recon/round686/reference_final/compare_reference.py
# canonical s1_road = 第一次 run（sha e95ac8bb…）；14 次 run 7 变体（§1.4）

# 2) R686 4K present (A)/(B)（report-only；present binary 1a41e3ba…）
python build/recon/round686/present_final/run_default_4k.py
python build/recon/round686/present_final/run_truedefault_4k.py
python tools/memory_recon/stage4_present_compare.py \
  build/recon/round686/present_final/present_engine_4k.png \
  build/recon/journals/pairfinal.rdc_4k.png \
  --json build/recon/round686/present_final/present_compare.json
python tools/memory_recon/stage4_present_compare.py \
  build/recon/round686/present_final/present_engine_4k_truedefault.png \
  build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png \
  --json build/recon/round686/present_final/present_compare_truedefault_vs_tick451_retail.json
# class 诊断（report-only）：
python tools/memory_recon/analyze_present_classes.py \
  --engine-png build/recon/round686/present_final/present_engine_4k.png \
  --oracle-png build/recon/journals/pairfinal.rdc_4k.png \
  --journal-dir build/recon/extracted/pairfinal_phase1/journal \
  --present-json build/recon/round686/present_final/present_compare.json \
  --out-dir build/recon/round686/present_final/present_classes

# 3) memory gate（R686 重跑；canonical default numeric+raw PASS 7、pending P208 → exit 1 是既有行为）
#   命令/哈希见 docs/STAGE4_STATUS.md §6、docs/STAGE4_CLOSEOUT.md §2.4

# 4) 文档本地链接
python scripts/check_doc_links.py
```

> `scripts/check_reference_metrics.sh` 未运行（避免覆盖 `build/metrics` 的旧证据）；它只是 round175 的旧
> drift guard，不是 Stage-5 门槛。旧 `build/metrics/*.png` 不能当 final-HEAD 证据（§1.4）。
> R682 的旧命令/工件（`build/recon/round682/...`；s1 canonical sha `6a3c0baf…`）保留作对照。


### 5.2 工件清单

| 路径（gitignored 的 `build/recon/` 另注明） | 内容 / sha256 |
|---|---|
| `docs/STAGE5_FINAL.md` | 本文件（新增） |
| `docs/PHASE_GOALS.md` | 阶段 5 段加 Round 682 blockquote（本文件链接） |
| `build/recon/round682/s5_checklist682.md` | 草稿（394 行；sha256 `d1b89580e2435c2b16a676e7cc71d145c177fe42b6358f8aa02a3fd79a509123`） |
| `build/recon/round682/s5_checklist682_REPORT.md` | 检查表 REPORT |
| `build/recon/round682/s5_run682_REPORT.md` | 三图 run 报告（sha256 `b389e0915c5f455e042327ec7e4d78df5fd7c7c09e50a835347ff29b109028db`） |
| `build/recon/round682/s5_present682_REPORT.md` | present 重跑报告（sha256 `7ce53be1dd8c2e459d5f3be36324462856fc71c0f599412a1ca23af405596b2c`） |
| `build/recon/round682/reference_final/s1_road.png` / `s2_tunnel.png` / `hud_start.png` | canonical 三图（sha 见 §1.1；2730×1536 RGBA） |
| `build/recon/round682/reference_final/repeat/` | 重复性 run（s1_road 第 2/3 次、s2_tunnel、hud_start） |
| `build/recon/round682/reference_final/metrics_report.json` | 全帧/通道/内容带/tile/letterbox/repeat 全部指标（sha256 `7f2620964c089973cb7379ea7cb2b65983b08352c90daeec9f291ffd4d7e77cd`） |
| `build/recon/round682/reference_final/provenance_sha256.txt` | binary / config / 参考图 sha 快照 |
| `build/recon/round682/reference_final/compare_reference.py` | report-only 比较脚本 |
| `build/recon/round682/reference_final/road_region_25_45_62_80.json` | 旧 R2 区域（report-only） |
| `build/recon/round682/reference_final/{s1_road,s2_tunnel,hud_start}.log` | 三次 run 的完整 stdout+stderr |
| `build/recon/round682/reference_final/*_diff_x4.png`、`contact_sheet_ref_vs_finalHEAD.png`、`s1_road_crop_road.png` | 对照/diff 可视化（report-only） |
| `build/recon/round682/present_final/present_engine_4k.png` | (A) PNG（sha `49ad7c1d…`，3,675,729 B） |
| `build/recon/round682/present_final/present_engine_4k_truedefault.png` | (B) PNG（sha `f6f96219…`，3,670,105 B） |
| `build/recon/round682/present_final/present_compare.json` | (A) 对比（legacy `stage4_report_eligible=true` 读旧 audit） |
| `build/recon/round682/present_final/present_compare_truedefault_vs_tick451_retail.json` | (B) 对比 |
| `build/recon/round682/present_final/present_classes/present_class_stats.json` | (A) class 诊断（report-only） |
| `build/recon/round682/present_final/{run_default_4k.py,run_truedefault_4k.py,default_state.json,truedefault_state.json,truedefault_trace.bin}` | present run 工件 |
| `docs/data/round678_canonical_gate_result.json` | canonical default gate（Round 694 刷新为 R693 gatespec693 gate，sha256 `0f745396…`，75,594 B；现有数值/状态同 R688/R686，含 20 个 `v4_specular*` leaf；当前 default 基线） |
| `docs/data/round678_tick451_canonical_overlay.json` | canonical tick451 overlay（Round 686 更新后 sha256 `da1d1b05…`；已删 `hud_canvas_width`） |
| `build/recon/round672/run8final2_gate_v2.json` | run8 gate（sha256 `b9157b32…`；numeric 8/8、raw pending P208 317/318） |
| `build/recon/round672/lead_gate_w2880.json` | w2880 gate（sha256 `48b5c96d…`；与 canonical 非 hash 字段相同） |
| `build/recon/round673/s4_multi673_REPORT.md` | 6-tick 稳定回归（只证 6 条已修 pipeline） |
| `build/recon/round678/s4_oracleaudit_REPORT.md` | 历史：Round 678 口径 7 组 oracle-derived state 0/7（69 checks PASS）；Round 683 同 run tick451 回填 4 组 memory-verified、Round 685 解 K、Round 686 删 width 字段 |
| `build/recon/round686/overlayclean686_gate.json` | Round 686 canonical default gate（sha256 `295e627d…`；numeric+raw PASS 7、pending [P208]） |
| `build/recon/round686/s4_overlayclean686_REPORT.md` | Round 686：overlay 删 `hud_canvas_width`；gate/trace 只差 hash；oracle list 重写 |
| `build/recon/round686/reference_final/{s1_road,s2_tunnel,hud_start}.png` | R686 canonical 三图（s1 sha `e95ac8bb…`；s2/hud byte-identical to R682）；`metrics_report.json` sha `958f1f66…`、`variants_report.json` |
| `build/recon/round686/present_final/present_engine_4k.png` / `present_engine_4k_truedefault.png` | R686 (A)/(B) PNG（sha `6e2e8d20…` / `27052518…`） |
| `build/recon/round686/present_final/present_compare.json` / `present_compare_truedefault_vs_tick451_retail.json` | R686 (A)/(B) 对比（sha `c8cf77fb…` / `99e736a5…`；legacy `stage4_report_eligible=true` 读旧 audit） |
| `build/recon/round686/present_final/present_classes/present_class_stats.json` | R686 (A) class 诊断（report-only） |
| `build/recon/round686/s5_present686_REPORT.md` | R686 present 重跑报告（sha `6833574e…`） |
| `build/recon/round686/s5_ref686_REPORT.md` | R686 三张参考图报告（sha `5f77edec…`） |
| `build/recon/round686/run8_gate.json` / `run8_actual.bin` / `run8_overlay_no_k.json` | R686 run8 no-K（sha `2aafc57f…` / `5f3db19d…` / `7be5903f…`） |
| `build/recon/round688/s4_extradepth688_canon_gate.json` / `s4_extradepth688_canon_actual.bin` / `s4_extradepth688_canon_env.json` | R688 canonical default（sha `b37ebb47…` / `0d5b1a1e…` / `22d6bfb7…`；numeric+raw PASS 7、pending [P208]） |
| `build/recon/round688/s4_extradepth688_run8_gate.json` / `s4_extradepth688_run8_actual.bin` / `s4_extradepth688_run8_overlay_no_parts.json` | R688 run8（sha `a36653f5…` / `70641fdb…` / `3a1f8d5b…`；numeric 8/8、raw pending [P208]；无 K、无 EXTRA_PARTS） |
| `build/recon/round688/s4_extradepth688_REPORT.md` / `s4_orb688_REPORT.md` | R688 engine（extra_parts depth 谓词；268 passed；61/61 checks）/ ORB-OLB 1-sided cull 闭合（67/67 checks） |
| `build/recon/round681/s5_plan681_REPORT.md` | 阶段 5 plan（口径、应含内容） |
| 外部未改输入 | `build/recon/journals/pairfinal.rdc_4k.png`（sha `4cca14b7…`）、`build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png`（sha `5a48141e…`） |

> 说明：表中部分较短的 sha 是既有报告里的缩写（`…`），完整值以 §1.1 与各 REPORT 为准。

### 5.3 本轮文档改动与校验

- 新增 `docs/STAGE5_FINAL.md`（本文件）。
- `docs/PHASE_GOALS.md` 阶段 5 段加 blockquote：
  “Round 682 Stage-5 final 报告已写（见 STAGE5_FINAL.md）；阶段 5 只有 report-only，未宣布整体完成”。
- 未改任何代码 / config / script / gate 阈值；未跑 cargo、未启动 nfs4、未访问 `E:\NFS4`。
- 校验：`python scripts/check_doc_links.py`（本轮在 worktree 执行，结果见
  `build/recon/round682/s5_doc682_REPORT.md`）；可选
  `python scripts/check_alignment_policy.py`。

---

## 6. 写稿记录

- 本稿由 Round 682 子任务 `s5-doc682` 写：worktree `build/tmp/wt_round682_s5doc`、branch
  `round682-s5-doc`、base `d2fc7417`。只新增本文件并修改 `docs/PHASE_GOALS.md` 阶段 5 段的
  blockquote；没有 cargo / 游戏 / `E:\NFS4` / 代码或 config 改动。
- 数字与结论全部来自 `build/recon/round682/s5_checklist682.md`（草稿）、
  `s5_checklist682_REPORT.md`、`s5_run682_REPORT.md`、`s5_present682_REPORT.md`、
  `reference_final/metrics_report.json` 与 committed gate JSON（§5.2）；没有新造实验数字；唯一
  重算的是 §2.2 的 20 项状态合计（按草稿逐项状态 sum：PARTIAL 9 / UNVERIFIED 6，并注明草稿的
  “8 / 7”小计与它自己的逐项状态不一致）。明细写稿/校验报告：`build/recon/round682/s5_doc682_REPORT.md`（gitignored）。
- 状态一句话：**阶段 5 检查已执行；参考图观感未达到“最低通过”；memory-gated 证据 PASS 4/20（Round 683 specular 澄清后；原 PASS 3/20；T4 仅 specular-enable 语义 PASS、M2 CLOSED）；gate `ready=false`；未宣布整体完成。**
- **Round 683 specular 更正（只改 specular 判定，不改 Round 682 的像素数字/观感结论）**：retail tick451 oracle 539/539 draws flags bit3 clear、engine 逐组相同 → gate 全组 `engine_specular_enabled_vertices=0` 与 retail 一致，无 per-vertex specular（spec 字段非零但被 shader 忽略）。T4 的 UNVERIFIED 与 M2 撤回 → 小计 PASS 4 / PARTIAL 9 / DATA GAP 2 / UNVERIFIED 4 / CLOSED 1（20 项）；15 个 REFERENCE 项 PASS 4 / PARTIAL 7 / DATA GAP 2 / UNVERIFIED 2。证据：`build/recon/round683/s5_spec683_REPORT.md`。

- **Round 687 同步（present/参考数字 → R686）**：R687 只改文档（本文件、STAGE4_STATUS、STAGE4_CLOSEOUT）；把 §0/§1.1/§1.2–1.5/§2.3/§3/§4/§5.1–5.2 的参考图与 present 主数字从 R682 更新为 R686（R682 数字保留对照）；新增 R686 归因说明（6,686 px、8 个 marker quad 0.75、R685 `marker_driver_scale`；`rival_206` HSV 无像素差；s1 的 539 px 为既有 sky 非确定性）。未改代码/gate/阈值/overlay/config，未 cargo、未重跑 gate/present、未启动游戏；`check_doc_links.py` 结果见 `build/recon/round687/s4_docsync687_REPORT.md`。

---

## 7. Round 683 追加：tick451 同 run 内存读点（oracle-derived state 复核）

来源：`build/recon/round683/s4_oraclemem683_REPORT.md`（一次受控 launch，fresh copy，tick451 Frida 直读 + 同 run primary v4 交叉验证，58/58 checks）。

- `dword_853A98` / `853A9C` = **3840 / 2160**（不是 2880）。同 tick `flt_81A5D8..` = 54,54,132,132,84,84,84,84,60,60（W=3840 的 x14/640、x10/640）；同 tick 实际 draw478 quad = 7x45 + 1x63 = 0.75x(84/60) → **0.75 缩放因子来源 UNKNOWN**。**Round 684 更正：这不是“内存 3840 与 overlay 2880 矛盾”**——3840 是物理/目标屏宽，2880 是 retail driver 派生的 4:3 HUD 逻辑画布宽（`4H/3`；reflow 后 `flt_7CB088=4.5=2880/640` 也在内存里；§7 “Round 684 更正”）。
- `0x7C3DB4` = **1**（hud_map_mode；per-run：R505=0, run8=1, 本轮=1；同 run 几何吻合 2.5e-8）。
- 8 行 names = River, Bogey, Bully, Wild 1, Ace, Scream, Sleepy, Gotcha（从 `0x7C4D64+0x70i+4` 直读；第三种 per-run 排列，!= R505 / != run8）。
- `0x7C4B28` = **6006**，`0x72B3E4` = 0x297C0C0（record 前 64B 与 RECORDS.DAT[0:64] 逐字节同）。
- cloud grid: pos sha 5eba223c..f839b4；uv sha 517bb84e..c3092f（2028B each，新 per-run；!= run8/pairfinal/run6）；同 run primary tick451 cloud min direct v == scroll 0x3f2d2f48；250/312 顶点色 == grid 色。
- `rival_primary_k` / `rival_extra_parts` 无已知读点，当时仍 UNKNOWN（K 由 Round 685 整数 HSV 公式解掉；`rival_extra_parts` 仍 UNKNOWN）。
- `sub_4DDF90` 只读 Interceptor 在 attach→tick454 命中 0 次（该 race 路径不是 per-frame 调用）→ 直接内存读才是可行路径。

### Round 684 更正：0.75 = 2880/3840 的来源（4:3 HUD 逻辑宽 ≠ 物理屏宽）

来源 `build/recon/round684/s4_factor075_684_REPORT.md`（只读反编译 + 已有 capture 重算，
`verify_factor075_684.py` 18/18 checks PASS）。**更正 Round 683 §7 的“矛盾”措辞**：

- **物理/目标屏宽**：`dword_853A98/853A9C = 3840/2160`（`sub_51A710` 从视频模式表 memcpy；
  driver `dword_1008BB3C/38` 也 3840×2160）。**不是 2880**；Round 683 的读法没错。
- **HUD 逻辑画布宽 2880 是派生值，不是某个 dword 的读值**，有两个 retail 来源：
  1. `sub_10029A90`（被 `100299E0`/`1002A930` 调用）：`3W>4H` 时 4:3 fit
     `w = 4H/3 = 2880`、`x=(W−w)/2=480` → 视口 `(480,0,2880,2160)`（`sub_10029DA0`
     `vkCmdSetViewport`；`byte_11095B24`=HUD stage）。
  2. `sub_10004F30`（`byte_11098331` Widescreen 的 HUD reflow）：`scale=H*4/(W*3)=0.75`；
     把 `flt_7CB084 36→27`、**`flt_7CB088 6.0→4.5 = 2880/640`**、`FONT_UNITS 0x7CB068..78`
     与 `0x7CB0BC` 16×5 字体度量表 ×0.75。**pairfinal 内存的 `flt_7CB088=4.5` 就是 HUD 逻辑宽
     2880 的内存体现**；引擎 `hud_scales(2880,2160)=[4.5,4.5,27,27,72]` 已是该语义。
- **所以**：overlay 的 `hud_canvas_width=2880` 应读作 “HUD 逻辑画布宽（4:3 fit；
  `4H/3` = reflow 后 `flt_7CB088*640`）”，**不是**物理屏宽；`dword_853A98=3840` 与它不矛盾。
  `hud_canvas_width` 仍是 v4 反推的 overlay state（同 run 无该值的直接读点），但其语义已明确。
- **仍未闭合**：draw478 marker quad 的 84/60→63/45 **两轴** ×0.75 乘子没找到。已排除：
  `sub_4DDF90` 只读 `dword_853A98` 写 `flt_81A5E8/F8=84/60`（内存亦 84/60；无别处写，
  reflow 不碰它）；`sub_4DBB70` 的 `flt_599C63=0.5`（IDA 0x599C63，唯一读者 0x4dbb80）
  → 宽=arg=60/84；4:3 视口/`sub_10028D50` RACE_HUD_VERTEX 的 ×0.75 都只压 NDC **x** 且
  HUD stage `byte_11095B24=1` 下 main HUD 不走 vertex-fit；run8 28 个 buffer（tick 439..463）
  全为 45/63（两轴），journal1455 为 60/84。即 0.75 数值 = 2880/3840 成立，但作用到 marker
  quad 的**那一条乘子仍未定位（UNKNOWN）**。

### Round 685 更正：0.75 乘子 = retail THRASH driver `sub_10039380` 的 `(H/480)/(W/640)`

来源 `build/recon/round685/s4_marker075_REPORT.md`（只读 IDA/反编译 + 已有 capture 重算 +
离线 canonical gate；`verify_marker075_685.py` 14/14 checks PASS）。**更正 Round 684 的
“marker 的 0.75 = 2880/3840 HUD 逻辑宽”因果**（数值巧合成立，但那条不是作用到 marker 的代码）：

- **乘子位置**：retail `vulkana.dll` `sub_10039380`（0x10039380）在 `v46==0 && v41==1` 分支
  `*a6 = v72 / v73`（`0x10039c6a` `movsd` / `0x10039c70` `divsd` / `0x10039ca7` 存回）：
  `v72 = H/480 = 4.5`（`sub_10028B40` 结构 +0x38 `qword_100945C8`，由 `0x10028c76` 写入），
  `v73 = W/640 = 6.0`（+0x18），**4.5/6.0 = 0.75**。`sub_1003B640` 在
  `0x1003b72b cmp edx,4D155Fh` → `0x1003b759 call sub_10039380`，然后在
  **0x1003ba15..0x1003ba48** 对每个顶点 `x=(x-cx)*s+cx`、`y=(y-cy)*s+cy`（两轴、绕中心）。
- **调用链/条件**：`sub_4DBB70` → `sub_4D12C0` 0x4D12C0 `call dword_9E7FEC(_THRASH_drawquad@16)`
  （返回地址 **0x4D155F**）→ `_THRASH_drawquad@16` → `sub_1003B640(a6=0x4D155F)` →
  `sub_10039380`。要求当前纹理 **32×32**（slot217=32×32，gstatecheck2 manifest）、满 UV
  (0.015625..0.984375) 正方形、rhw≈1、边长≤`max(W/640*32,128)=192`，中心落在当前帧
  `sub_10038820`/`sub_10038370` 的 rect 内（由 `sub_4DE520` 小地图网格 `_THRASH_drawline@12`
  返回地址 0x4DE8DF → `sub_10039100` 写；`sub_4DC790` 在画 marker 前调用 `sub_4DE520`）。
- **`sub_4DDF90` 仍是 W=3840 → 84/60**（同 tick 内存 84/60 也对；`sub_4DBB70` 入参也是 84/60）；
  0.75 是 driver 侧后变换，**不是第二个 width、不是 a3、不是 `flt_599C63`(0.5)**。
  `journal1455`（NFS4JSTR，游戏侧调用参数）=60/84；tick451 v4 primary（`dword_11095AF8`
  final transformed buffer）=45/63 是两层坐标，不矛盾。
- **修复**：engine `marker_driver_scale(W) = 4H/(3W) = (H/480)/(W/640)`（默认 W=3840 → 0.75）
  只对 slot217 marker 的 size 乘（`retail_hud_formula_data.rs`），旧 journal 级
  `main_vertices*` 仍 scale=1.0（60/84）；`lib.rs` HUD 生成处用
  `main_vertices_with_hud_state_and_map_and_driver_scale(..., marker_driver_scale(self.hud_canvas_width))`。
  `hud_canvas_width` 语义恢复为 `dword_853A98` 的物理 W（默认 3840）；**canonical overlay 的
  `hud_canvas_width=2880` 不改**（`docs/data/round678_tick451_canonical_overlay.json` 历史文件/hash 不变）——**Round 686 推翻该句：字段已删、文件与 hash 已更新（见下节 Round 686）**。
  新公式下 final size = `(W*k/640) * 4H/(3W) = k*H/480` 与 W 无关（H=2160 → 45/63），
  所以 W=2880 与 W=3840 都得同一个 final quad；把 overlay 临时改 3840 也重跑过（同 PASS）。
- **gate（离线，worktree 构建 nfs4_marker685.exe；canonical overlay 原样 2880，engine log
  `captured overlay hud_canvas_width: 2880`；R505 tick451 VB/meta）** →
  `numeric_pass_pipelines=[P207,P327,P328,P447,P448,P537,P538]`、
  `raw_bit_pass` 同 7、`pending=[P208]`、`ready=false` 不变；**P207
  `MAPPED_COMPOSITE_FULL_NUMERIC_PASS`：hud_main 868/868（2604 v，raw 2604/2604）、
  composite 1008/1008、raw PASS**。证据 `build/recon/round685/marker685_canon_gate.json`。
- **仍未闭合**：`v46==0 && v41==1` 依赖的 driver 临时 rect/flag 是动态 state（未逐帧读回）；
  “race 正常帧里总成立”由 R505 tick451 + run8 tick439..463 的 45/63 一致支持，不是直接内存读点。

### Round 686 更正：canonical overlay 去掉 `hud_canvas_width`（W-independent），oracle-derived 列表重写

来源 `build/recon/round686/s4_overlayclean686_REPORT.md`（离线 engine trace + R505 tick451 v4 gate；无 game launch、无参考图/MAE）。**更正 Round 685 “canonical overlay 的 `hud_canvas_width=2880` 不改”**：

- `docs/data/round678_tick451_canonical_overlay.json` 删除 `hud_canvas_width` 字段（50,088→50,060 B；CRLF sha256 `e95c74e3…`→`da1d1b05…`；LF blob `3e02b530…`）；engine 用默认物理 W=3840（Round 683 同 run tick451 `dword_853A98`=3840）。新公式 final size = `(W*k/640)*4H/(3W) = k*H/480` 与 W 无关，所以字段不再需要。
- env = `build/recon/round686/overlayclean686_env.json`（= `build/recon/round678/lead_env_canonical.json` 仅 `NFS4_CAPTURED_STATE_OVERLAY` 指到 worktree 的 overlay、`NFS4_ACTUAL_DRAW_TRACE`/`_FRAME` 改指 round686；不设 `NFS4_HUD_CANVAS_WIDTH`；`NFS4_CAPTURED_PRIMARY_K` 仍在 env 中但被忽略）。trace `build/recon/round686/overlayclean686_actual.bin`（sha256 `e6404434…`），gate `build/recon/round686/overlayclean686_gate.json`（sha256 `295e627d…`），committed 为 `docs/data/round678_canonical_gate_result.json`；manifest `docs/data/round678_canonical_default_gate_manifest.json`（`round686_update`）。
- **gate 结果**：`numeric_pass_pipelines=[P207,P327,P328,P447,P448,P537,P538]`、`raw_bit_pass` 同 7、`pending=[P208]`、`raw_bit_pending=[]`、`out_of_scope=[P551]`、`ready=false`、`stage4_v4_gate PARTIAL_NOT_READY`（与 R678/R685 相同）；P207 `MAPPED_COMPOSITE_FULL_NUMERIC_PASS`：hud_main **868/868**（2604 v，raw 2604/2604）、sky 132/132、fade 8/8、composite **1008/1008**、raw **3024/3024**；P208 `UNTRACKED_NOT_COMPARED`（best overlap 5/106）。与 R678 gate JSON 的差异只有 `/inputs/trace` 与 36 处 per-process engine pipeline hash 字段（共 37 条 JSON 差异）；trace（1,041,600 B）除 1280 个 8-byte pipeline-hash word 外逐字节相同。engine log 无 `captured overlay hud_canvas_width` 行（字段已删；默认 3840），仍有 `captured overlay hud_opponents: 8 state-built rows` 与 `integer HSV formula ... (NFS4_CAPTURED_PRIMARY_K ignored)`。
- **oracle-derived 列表（Round 683 同 run tick451 直读 + Round 685 公式，58/58 checks）**：`hud_canvas_width` 已不再是 state（物理屏宽 3840，`dword_853A98` 直读；marker 0.75 = driver `sub_10039380` 的 `(H/480)/(W/640)`；Round 686 overlay 已删字段）；`rival_primary_k` 已解（整数 HSV 公式，`sub_4EDF60` RGB→HSV + `sub_4EE210` HSV→RGB，paint `racer+0x98C` / Vh `+0xA28` / sky `0xFFA0A0C8`，非 state，K 仅 legacy fallback）；`hud_opponents.name`（`0x7C4D64+0x70i+4`）、`hud_map_mode`（`0x7C3DB4`=1）、`hud_best_lap_ticks`（`dword_7C4B28`=6006）、cloud grid（`0x7C8B68`/`0x7C9354` 各 2028 B + scroll）为 **memory-verified**（Round 683 同 run tick451 直读，per-run 排列/随机不可跨 run 套用）；**`rival_extra_parts` 仍 UNKNOWN**（无字段/无读点）。M3 因此仍 PARTIAL，但只剩 `rival_extra_parts` 一项 UNKNOWN。

### Round 687 同步：present / 参考图主数字 → Round 686（HEAD `1c0f613c`）

来源：`build/recon/round686/s5_present686_REPORT.md`、`s5_ref686_REPORT.md`、`s4_finalgate686_REPORT.md`、`s4_overlayclean686_REPORT.md`（只读引用；R687 未重跑）。本文件 R682 数字保留为历史对照。

- **参考图 R686**：`s1_road` **53.018380**（R682 53.017376，+0.001004）、`s2_tunnel` **40.629711**、`hud_start` **41.529386**（s2/hud 与 R682 PNG byte-identical）。s1 的 +0.001004 来自既有 sky/cloud 非确定性的 539 px（R686 14 次 run = 7 变体，MAE 范围 53.017319..53.034225）。R685 的 HSV/marker 改动在这三个 legacy reference config 上没被走到（无 captured overlay、static_cam→skip_countdown→不走 marker 公式）。结论不变：参考图观感未达“最低通过”。
- **present R686**（report-only）：(A) **0.247662117**（R682 0.220926890，+0.026735227；PSNR 34.164593、diff 68,648 px / 0.827643%）/ (B) **1.024205769**（R682 1.050917286，−0.026711516；PSNR 31.335919、diff 839,740 px / 10.124180%）。**R682→R686 归因**：两帧各差恰 6,686 px，同 mask、同逐像素 diff 值，bbox [50,160,134,252]（顶左 minimap marker 堆）；B trace 仅 record 390..397（tex 231，32×32，8 个 marker quad：7×60→45、1×84→63，中心不变，比例 0.75）变化 = R685 marker driver scale `(H/480)/(W/640)`；A 的 marker draws 7153/7154 贡献全局 MAE delta 99.73%；B marker 区绝对误差 222,029→473。`rival_206` 整数 HSV 公式在这两帧无像素/顶点差；A 的 sim_tick 4↔5 是 wall-clock probe jitter，PNG sha 相同。present 非 PASS、不参与 gate、不是参考图对照。
- **gate / oracle**：canonical default（overlay 无 `hud_canvas_width`）numeric+raw PASS 7、pending [P208]；run8 no-K numeric 8/8、raw pending [P208]；6-tick R686 6/6 numeric+raw PASS；oracle-derived 仅 `rival_extra_parts` UNKNOWN（R683 内存回填 4 组、R685 解 K、R686 去 width；`hud_canvas_width` 物理 3840 内存直读、`rival_primary_k` 整数 HSV 公式）。详见 `docs/STAGE4_STATUS.md`、`docs/STAGE4_CLOSEOUT.md`。

### Round 688 状态（Round 689 同步；HEAD `9bac83ac`）：oracle-derived 清单为空，gates 数字不变

来源：`build/recon/round688/s4_extradepth688_REPORT.md`、`s4_orb688_REPORT.md`（只读引用；R689 未重跑 gate/present、未 cargo、未 launch）。本文件 R686/R682 数字保留为对照。

- **R688 engine 改动**：`rival_extra_parts` 由 overlay 字段改为 **state 谓词** —— `retail_runtime_layers.rs` 新 `rival_extra_part_mask_from_state(depth, car_catalog_id)`（`sub_50DD60` v63=0：depth≤80→:OC、≤30→+:OH+:OD、`car_catalog_id==1`（FF50）→+:ODL；`rival_car_catalog_id` 映射 FF50=1 / BMW5=6 / P911=14 / LDIA=16 / FM50=31）；`build_rival_mesh` 建超集 `RIVAL_OPTIONAL_PARTS` + 逐顶点 `part_bits`，主/206/clipped dump 按 mask 过滤；`lib.rs` 每帧 `depth = forward·(centre−camera.position)`；删 `NFS4_CAPTURED_RIVAL_EXTRA_PARTS`、旧 per-slot `RIVAL_EXTRA_PARTS` 表与 `main.rs` overlay 读取块。engine lib **268 passed**；`cargo build -p nfs4` ok；`cargo clippy -p nfs4-engine --lib` exit 0。
- **R688 gate 状态（与 R686 非 hash 字段 0 diff）**：canonical default → numeric+raw PASS 7（P207,P327,P328,P447,P448,P537,P538）、pending [P208]、raw pending []（gate `s4_extradepth688_canon_gate.json` sha `b37ebb47…`）；run8 → numeric 8/8、pending []、raw PASS 7、raw pending [P208]（317/318；gate `s4_extradepth688_run8_gate.json` sha `a36653f5…`；P327 6478/19434、P328 1754/5262 raw PASS）；6-tick → 每 tick 6/6 numeric+raw PASS、pending [P207,P208]。`s4_extradepth688_finalgate.json` 61/61 checks。trace 640/640 records、Rvx 顶点 payload 0 diff，438 条 record 只 `first_index/first_vertex` 偏移（超集顶点缓冲）。
- **`:ORB/:OLB` cull 闭合（R688 `s4-orb688`，67/67 checks）**：FF50 四个 tri（`:OLB` 1506/1507、`:ORB` 1508/1509）FCE flags 0x11 → `flags&4==0` → runtime byte7 bit0=0 → 1-sided；`sub_4F0A70` 在 `dword_823C88=0` 下屏幕有符号面积 E>0 即 cull（R505 +0.9634/+0.9799/+0.9060/+0.8909 px²；run8 +0.1867/+0.1882/+0.0466/+0.0462 px²）；v4 P327 不含其 12 个 NDC 顶点；retail predicate 对 engine 已选 FF50 三角逐三角比对 0 不一致 → 现有 `rival_triangle_kept`/`two_sided=tri.flags&4` 正确，**不改 engine**。
- **20 项 memory-gated 小计更新**：M3（oracle-derived state）由 PARTIAL 改 **CLOSED（全部解决）** → PASS 4 / PARTIAL 8 / DATA GAP 2 / UNVERIFIED 4 / CLOSED 2（20 项）；15 个 REFERENCE 项不变（PASS 4 / PARTIAL 7 / DATA GAP 2 / UNVERIFIED 2）。
- **present / 参考图未变**：R688 未重跑；仍 R686 report-only 数字（present (A) 0.247662117 / (B) 1.024205769；参考图 53.018380 / 40.629711 / 41.529386）。参考图观感门槛仍未达到；gate `ready=false`（P208 唯一 numeric pending / run8 raw 1 ULP）；不宣布整体完成。

---

## 8. Round 691 归因：candidate 比 reference 暗的主因 = legacy config gamma 过期（report-only）

- R686 的 “candidate 比 reference 暗 31–48 级” 与三个 legacy rig 的 `render.gamma` 覆盖一致：
  0.68 / 0.695 / 0.68 是 75248b0 之前旧 shader `pow(rgb, gamma)` 下标定的值；当前 retail shader 是
  `pow(rgb, 1/max(gamma,0.25))` → 同样三个值变成 1.44–1.47 的压暗指数。
- memory-verified 零售 `render.gamma` = **0.982876718044281**（0x7C3D60；pairfinal/gstate scalar、
  7 份 NFS4MEMJ baseline.json、3 个 retail 抓帧的 149 条 valid push-constant 中 146 条 0.9828767 +
  3 条 pipeline551 present 1.0；memory replay 3/3 MAE 0）。canonical default present 用
  `configs/state_bridge_grid.yaml` 的 0.9828767（overlay 无 gamma 字段）。
- 只对 R686 已有 PNG 做 gamma 的算术反事实（不是重渲染/验收图）可回填全帧 mean 缺口的 40.1–64.2%；
  剩余仍低于 reference 的部分不能归因给 gamma。`tex_gain_map` 也是旧 shader 前拟合、方向不一
  （s2 GLB=6、hud GR=1.25 提亮；s1/s2 的 GR 与 TRE/TRB 压暗），非共同致暗主因。
- → **darker 主因是 legacy config 过期，不是 memory-verified 引擎亮度缺陷；不得据此回退 shader；
  参考观感未达最低通过的结论不变。**
- 附带观察：R691 时 `RenderConfig::default().gamma` 仍是 0.68（只有 state_bridge_grid pin
  0.9828767）；**R692 已把默认值改为 0.9828767**（见顶部 blockquote）。fallback HUD 的
  `hud_gamma` 在 64-bit host 未生效（thrash 只在 StateValue::F32 设）仍未改。
- 详见 `build/recon/round691/s5_dark691_REPORT.md`。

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
