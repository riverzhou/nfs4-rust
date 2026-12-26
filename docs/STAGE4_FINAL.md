# 阶段 4 最终汇总报告（Round 694 刷新 committed gate 工件；gate 数字同步到 Round 688；present (B) 同步到 Round 721（R719/R720））：v4 tick451 内存数值 gate + present

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期：2026-12-25（Round 673 撰写；Round 674–679 文档审计更新；Round 686–694 同步）。基线：`9bac83ac`（Round 688 合并后；Round 689 文档同步）；Round 691 工件刷新 base `76bea1e4`（已历史）；Round 694 工件刷新 base `e8b3b166`（无 cargo、无重跑 gate）；Round 702/703 把 present (B) 基准更新到 R703（`d51a66e9`；R702 props 相位 `f8dd5a82`→`7c7521dd`，base `8ee34ebf`；R703 FLG 动画帧 `50013486`→`d51a66e9`，base `7c7521dd`；R704 文档同步只改文档、无 cargo；Round 705 文档同步把 present (B) 基准更新到 R704（`8c588004`；R704 UNORM 5/6-bit bit-replication fix `1a7ed03a`→`8c588004`，base `d51a66e9`；lead test fix `8c588004` 1 file +6/−1 test-only），只改文档、无 cargo）；Round 710 文档同步把 present (B) 基准更新到 R709（`72ea2cc3`；R706 `99c44949`、R707 `5123b90d`、R708 `cade9d11` gate-only、R709 `052876b4`）；Round 716 文档同步把 present (B) 基准更新到 R713/R715（`5a9583ad`；R711 `9f19c12b`、R713 `3527404c`；R710/R712/R714/R715 无代码改动），只改文档、无 cargo；Round 721 文档同步把 present (B) 基准更新到 R719/R720（`8fb7d72b`；R716 `d73039f5`/`409c5775`/`30d945d4`、R717 `4f41ddbb`、R719 `b7d108f4`；R718/R720 无代码改动），只改文档、无 cargo）。
初稿基于 `2bd16c1a`）。状态：**汇总报告（不是验收通过公告）；阶段 4 内部 gate 仍 `ready=false`（唯一 pending P208）；阶段 5 已执行（report-only，见 [STAGE5_FINAL.md](STAGE5_FINAL.md)，参考图观感未达门槛）。**

相关文档：[STAGE4_STATUS.md](STAGE4_STATUS.md)、[Round 671 交接](HANDOFF_2026-12-21_ROUND671.md)、
[Round 672 交接](HANDOFF_2026-12-21_ROUND672.md)、[Round 673 交接](HANDOFF_2026-12-21_ROUND673.md)、
[Round 674 交接](HANDOFF_2026-12-21_ROUND674.md)、[Round 675 交接](HANDOFF_2026-12-21_ROUND675.md)、
[Round 676 交接](HANDOFF_2026-12-21_ROUND676.md)、
[Round 677 交接](HANDOFF_2026-12-21_ROUND677.md)、[Round 678 交接](HANDOFF_2026-12-21_ROUND678.md)、[PHASE_GOALS.md](PHASE_GOALS.md) 的“阶段 4”段。

> 本稿是汇总报告草案，**不是阶段 4 完成/验收通过的公告**。数字均读自已落盘的工件；初稿没有
> 重跑 gate、没有 cargo、没有新增实验，也没有用图片/MAE/SSIM 选参。Round 674 文档审计同步
> Stage1 计数、p208cap3 取证结果与状态表述，Round 675 文档审计再同步 Stage1 611/3216/292/27
> 与 p208hyp 发现，Round 676 文档审计同步 Stage1 641/3321/187/25、p208watch 与 keyfix，
> Round 677 文档审计同步 Stage1 653/3357/151/21、p208tick450 与 s1-capture676，Round 678 文档审计
> 同步 Stage1 680/3454/54/9、s4-exitcheck（E0 满足、E1–E3 部分、E4 未满足）与 s1-collisionparse /
> s1-gap677（均不改任何 gate 数字）。**Round 679 文档审计同步 Round 678 final**：Stage1
> **698/3508/0/0（0 gaps）**、canonical tick451 default overlay → default gate 新基线 numeric+raw
> PASS 7 / pending [P208]、s4-oracleaudit（7 组 oracle-derived state 0 组有同 run 同 tick 直接内存证据）、
> s1-gap678（最后 9 个 Racer gap / 18 fields / 54 B）。`ready=false` 与剩余项见 §6。**Round 686 `s4-overlayclean`**：canonical overlay 删掉 `hud_canvas_width`（engine 默认物理宽 3840；marker 0.75 由 driver scale 求，与 W 无关），default gate 重跑 **numeric+raw PASS 7、pending [P208]、ready=false** 不变；oracle-derived 表重写（`rival_primary_k` 已解、`hud_canvas_width` 不再是 state；name/map mode/best lap/cloud grid 为 Round 683 同 run tick451 memory-verified，`rival_extra_parts` UNKNOWN）。 **Round 688 `s4-extradepth688`**：`rival_extra_parts` 改为 depth+catalog_id 谓词 state（`rival_extra_part_mask_from_state`；overlay/env 字段已删）→ gates 不变（canonical numeric+raw PASS 7、pending [P208]；run8 numeric 8/8、raw pending [P208]；6-tick 6/6）；**oracle-derived state 清单为空**。**Round 688 `s4-orb688`**：`:ORB/:OLB` caveat 闭合（1-sided facing cull；现有 `rival_triangle_kept` 正确，不改 engine）。


> **Round 694 gate 工件刷新（s4-gateart，base `e8b3b166`，无 cargo/无重跑）**：committed `docs/data/round678_canonical_gate_result.json` 已从 R691–R693 的 R689 verify gate（sha256 `5702abb2…`，72,617 B）换成 **Round 693 gatespec693 canonical default gate**（sha256 `0f745396…` = `build/recon/round693/s4_gatespec693_canon_gate.json`，75,594 B；LF blob `8d6db8dc…`）；trace = R692 canonical default trace `build/recon/round692/s4_gammadef692_canon_actual.bin`（sha256 `077a1dac…`，1,041,600 B）；env = `build/recon/round692/s4_gammadef692_canon_env.json`（sha256 `1f23df5e…`）。与旧 committed gate 的现有 numeric/boolean/status leaf 0 diff；差异仅 `/inputs/trace` + 36 个 per-process pipeline hash + 10 个 `spec_semantics` 文案 + 20 个新 `v4_specular*` leaf（10 个 `v4_specular_enabled_vertices=0`、10 个 `v4_specular_enable_metadata_aligned=true`）。结果不变：canonical default numeric+raw PASS 7、pending `[P208]`、raw pending `[]`、`ready=false`。manifest 刷新为 Round 694（含 overlay sha `da1d1b05…` / LF blob `3e02b530…`）。报告 `build/recon/round694/s4_gateartifact694_REPORT.md`。

> **Round 691 gate 工件刷新（历史：Round 691–693；s4-gateart，base `76bea1e4`，无 cargo/无重跑）**：committed `docs/data/round678_canonical_gate_result.json` 从 R686 gate（sha256 `295e627d…`）换成 **R689 post-merge verify canonical default gate**（sha256 `5702abb2…` = `build/recon/round689/s4_gateverify689_canon_gate.json`，72,617 B；LF blob `4ea9be1b…`）；trace `build/recon/round689/s4_gateverify689_canon_actual.bin`（sha256 `6f52b650…`，1,041,600 B）；env `build/recon/round689/s4_gateverify689_canon_env.json`（sha256 `af5b026e…`）。与旧 committed gate 的差异仅 3 个 inputs 路径（`/inputs/trace`、`/inputs/v4_vb`、`/inputs/v4_meta`）+ 36 个 per-process pipeline hash，所有数字/状态字段 0 diff；与 R688 gate `b37ebb47…` 数字逐项相同（只差 `/inputs/trace` + 36 个 hash；R689 trace 与其 masked-equal 640/640 records）。结果不变：canonical default numeric+raw PASS 7、pending `[P208]`、raw pending `[]`、`ready=false`。manifest 刷新为 Round 691（含 overlay sha `da1d1b05…` / LF blob `3e02b530…`）。报告 `build/recon/round691/s4_gateartifact691_REPORT.md`。

> **Round 721 文档同步（present (B) → R719/R720；base `8fb7d72b`，只读复核 38/38，无 cargo）**：present 基准只改报告，不改 gate。**R696–R720 全时间线（最后五轮 R716–R720）**：R716 `d73039f5`/`409c5775`/`30d945d4`（vertex color/spec **B8G8R8A8_UNORM**；fogColor `/255`→×(1/255)；sky/state15/fallback 同改；UV eps guard）→ 非云 46→24、base 9,814；R717 `4f41ddbb`（tick451 cloud overlay **v** 用参考帧 RDC VB 位型，一个 scroll step）→ 24→3；R718（0 commit；**Vulkan 标准 8× sample 表**；385 的 18 顶点 18/18 bit-equal；FS 输入 bit-equal；不是 coverage）；R719 `b7d108f4`（无 provenance 的 leftover XObj batch 进 props 深度桶 walk）→ 3→1（只 `(1787,176)`）、all 2、max 1、MAE 8.037551424e-08、cloud sha `dbf32b12…`、base 非云 9,812、MAE 0.715536868248、all 728,889；R720（0 commit）最后 2 px = **naga-vs-glslang FS codegen**（NV **FMix SASS 降级**不同；retail FS 注入 → 全图 0 diff、sha `cb73fbbb…`，仅诊断；naga-only 7 变体无解）。**R719/R720 base 4K**：RGB MAE **0.715536868248**（f64；报告 f32 0.715536892414）、PSNR 38.540246168 dB、diff 728,889 / 8.787724 %、max 30、total abs 17,804,847、全帧 >16 115,458 全在云带、>64 0；**非云 >16=0、非云 diff 9,812**（1→8,350、2→908、3→301、4→253，max 4）；y720–960 diff 9,811 / max 4 / >16 0；y960–1200 diff 0；HUD 框 0 diff；cloud ablation 非云 **1**（1→1，max 1；全帧 **2** 含 (1641,305)、MAE 8.037551424e-08、max 1 / >16 0）；**除 per-run 云外 = 1 px（不是 0）**。**gate 7/7 numeric+raw PASS 不变、pending [P208]、raw pending []、ready=false / PARTIAL_NOT_READY**；R719 tests `nfs4-engine --lib` 281 passed、`nfs4-gfx --lib` 24 passed；R721 未跑 cargo。详见 [TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)（Round 721）与 `build/recon/round721/s5_docs720_REPORT.md`。

> **Round 716 文档同步（present (B) → R713/R715（历史对照）；base `5a9583ad`，只读复核 33/33，无 cargo）**：present 基准只改报告，不改 gate。**R713/R715 基准**：R710 排除 fragment/pipeline 候选（无 commit；45 px `.5` 边界 + 22 mirror UNKNOWN）；R711 `9f19c12b` mirror 快照改回全帧 viewport + journal 全局 px（删 `set_logical_rect`；oracle NDC 972/972 vs 局部 0/972）→ 21/22 fixed、owner 789 新 23 px，净 67→69，gate mirror 进 full-vp shader-NDC（P327 18,921→19,665、P448 60→84）；R712（无 commit）oracle DebugPixel；R713 `3527404c` `Push.one`（offset 84，运行时 1.0）+ 显式 fma 阻止 NVIDIA 重结合 TwoSum 的 `e`（v0 ndc_y `0xbf6ebd83`→`0xbf6ebd82`），`renderer.rs::draw_range` 写 `data[84..88]=1.0` → 非云 69→46、全帧 max 33→2 / >16 0；R714/R715（无 commit）46 px 归因。**R713/R715 base 4K**：RGB MAE **0.715538355195**（f64；报告 f32 0.715538382530）、PSNR 38.540245535 dB、diff 728,920 / 8.788098 %、max 30、total abs 17,804,884、全帧 >16 115,458 全在云带、>64 0；**非云 >16=0、非云 diff 9,836**（1→8,373、2→909、3→301、4→253，max 4）；cloud ablation 非云 **46**（1→45、2→1，max 2）、全帧 119,886、MAE 0.008025696501、max 2 / >16 0；HUD 框 0 diff。**gate 7/7 numeric+raw PASS 不变、pending [P208]、raw pending []、ready=false**。详见 [TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)（Round 716）与 `build/recon/round716/s5_docs716_REPORT.md`。

> **Round 710 文档同步（present (B) → R709；base `72ea2cc3`，只读复核 38/38，无 cargo）**：present 基准只改报告，不改 gate。**R706 `99c44949`**：composite discard / 预乘透视 UV / fog FMix / gl_Position.w=1 → same-run cloud 非云 2,676→760、base 12,466→10,550、base MAE 0.715688765→0.715576453、cloud MAE 0.008183192→0.008064156。**R707 `5123b90d`**：NDC TwoSum+FMA 补偿 + fog_density 精确 1/255 → 760→68（base 9,858、MAE 0.715550900）。**R708 `cade9d11`**（gate-only）：shader-semantics NDC 硬判据（旧公式反事实 27,104/29,178 FAIL；4K PNG 与 R707 逐字节相同）；68 px 归因 / 云带 3 px = MSAA 8× 采样 tie。**R709 `052876b4`**：rival-206 UV 链 x87 → f64 中间量 + slot11 阴影 strip UV 按反汇编重写 → P328 5,415/5,415、P447 1,536/1,536 uv_affine 0 ULP；非云 68→67、base 9,857；386 的 UV 已闭但 2 px 未消 UNKNOWN；tests `nfs4-engine --lib` 281 passed。**R709 base 4K**：RGB MAE **0.715550893776**（f64；报告 f32 0.715550899506）、PSNR 38.540099 dB、diff 728,972 / 8.788725 %、max 33（仅云带 3 px）、全帧 >16 115,461 全在云带、>64 0；**非云 >16=0、非云 diff 9,857**（1→8,394、2→909、3→301、4→253，max 4）；same-run cloud 非云 **67**（1→66、2→1）、全帧 119,938；HUD 框 0 diff。**gate 7/7 numeric+raw PASS 不变、pending [P208]、raw pending []、ready=false**。详见 [TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)（Round 709）与 `build/recon/round710/s5_docs709_REPORT.md`。

> **Round 705 文档同步（present (B) → R704；base `8c588004`，只读复核，无 cargo）**：present 基准只改报告，不改 gate。**R704 UNORM 5/6-bit bit-replication**（fix `1a7ed03a`→`8c588004`，base `d51a66e9`，4 files +219/−22；lead test fix `8c588004` 1 file +6/−1 test-only）：① `nfs4-assets/src/fsh.rs::expand5`：`round(v*255/31)` → **`(v<<3)|(v>>2)`**；② `nfs4-engine/src/retail_car_tint.rs::expand5`（HSV→ARGB1555 车漆 livery 输出）同改；③ `nfs4-engine/src/lib.rs` 新增 `journal_snapshot_replication_fix(rgba)`，`alloc_png_texture` 上传前把 round 解码的 HUD journal 快照（slot_0217 + 21 张 mirror snapshot，22/36 张 5-bit；4444 的 slot0000/0219 与 8 张全梯度不动）还原成 replication；④ slot-216 车牌 atlas 在 roster 重排后、上传前套同一逆变换（565：R/B 5-bit、G 6-bit）。证据：same_run.rdc image 1036（FLG1）replication **0 差**（round 54 px / 84 ch / max 1；`q<<3` 354 px / 1,055 ch / max 7）；image 7259 mip0 逆变换后 **16,384/16,384 texel 全等**（R698 round 快照曾差 4,268 px）。非云 diff px **52,474 → 12,466**（**1→10,984**、2→918、3→303、4→253、5→3、6→5，max 6）、MAE **0.717470060 → 0.715688738**（report/commit f32 mean 0.715688770）、PSNR **38.539274 → 38.540124 dB**、全帧 diff **772,723 → 732,217**、band y720–960 mean 0.0112359→**0.0090744** / diff 16,658→**11,834**、band y960–1200 18,016→**352**、y0–240 1,979→**105**、HUD 框 y1680–2160 x0–480 **0 diff**；全帧 >16 **115,460 不变**（全在云带）、>64 0、max 30。**残余 12,466**：12,456 被 sky-gradient quad（1×1）几何覆盖、11,916 被 cloud-texture quad、非天空仅 10 px（P207 HUD）= 云带同一套天空绘制的尾巴；`NFS4_NO_FOG=1` 只有 2,658 / 12,466 变化，排除 fog rounding。gate **7/7 numeric+raw PASS 不变、pending [P208]**、ready=false；tests `nfs4-assets --lib` **45 passed / 0 failed / 1 ignored** + `nfs4-engine --lib` **278 passed**。§0 的 gate 表与 §6 的 gate 未变；详见 §5 与 [TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)。

> **Round 704 文档同步（present (B) → R703；base `d51a66e9`，只读复核，无 cargo）**：present 基准只改报告，不改 gate。**R702 props 相位**（fix `f8dd5a82`→`7c7521dd`，base `8ee34ebf`，2 files +144/−15）两条规则：① 排序 = **4000 档 view-z 深度桶**，record 平均 view-space z 入 `clamp(int((avg_z − a2 + 6.0) * 8.0), 0, 3999)`（`sub_523520`），a2 四条 chunk 链表 = **0/10/6/0**，`sub_523810(a1=1)` 从 bucket **3999→0（远→近）**、桶内追加序，两个全局 horizon 对象 append list2 末尾并 clamp 3999 → 最先画；② 分类 = **material flags bit4**（`mat[8]&4`）：解码纹理有 alpha==0 texel 时由 `sub_532920`/`sub_530430` 置位、`sub_5334F0` 写 `mat[8]|=4; mat[9]=0xFF`，不是名字启发式（pairfinal 42 项 = oracle props 名集合、不含 STRF；FSH 复算 148/152）；改 `track.rs`（`texture_cutout`→`alpha_test`）+ `lib.rs`（`retail_props_sorted`）；band y720–960 >16 **689→225**、>64 97→2、MAE 0.720658115→0.718199428。**R703 FLG 动画帧**（fix `50013486`→`d51a66e9`，base `7c7521dd`，5 files +155/−46）：`sub_434690` 在 `animflags!=0 && texflags&0x20==0` 时 `material = raw + (dword_853B5C/(animflags>>3)) % (animflags&7)`；HILLS 仅 2 个 animflags=43 的多边形（raw 59，texflags 0x8000）→ step 5/count 3，tick451 **`(451/5)%3=0 → content 59 = FLG1`**（不是硬编码 FLG3/61；RDC image 1036 与 FSH 59 1024/1024 texel 全等）；`TextureAnim{raw,step,count}` + `Batch.anim` + draw loop 用 `sim_clock.ticks()` 解析 `tr:{content_at(tick)}`；band >16 **225→0**、>64 2→0、MAE **0.717470060**、band mean **0.0112359**、diff **16,658**、max **6**；全帧 diff 772,723、max 30；全帧 >16 **115,460 全在天空带（云）**，**非云 >16=0、>8=0、>4=8**；**非云 diff 52,474**（**1→50,987**、2→923、3→303、4→253、5→3、6→5，max 6），**diff=1 的 50,987 px 待归因**（R704 s4-diff1）。gate **7/7 numeric+raw PASS 不变、pending [P208]**；tests 44+275。§0 的 gate 表与 §6 的 gate 未变；详见 §5 与 [TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)。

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

## 0. 结论摘要

当前 default（canonical）+ w2880 + run8 三条 tick451 gate 都是 `stage4_v4_gate PARTIAL_NOT_READY`、`ready=false`、
`missing_in_scope_pipelines=[]`、`out_of_scope_pipelines=[P551]`：

| 配置 | oracle / state | numeric PASS | numeric pending | raw-bit PASS | raw-bit pending |
|---|---|---|---|---|---|
| **default（R688 canonical 数值基线；R694 起 committed = R693 gatespec693 `0f745396…`；R691–693 为 R689 verify `5702abb2…`）** | default env + `docs/data/round678_tick451_canonical_overlay.json`（**无** `hud_canvas_width` → engine 默认 3840 + `hud_opponents` 8 行；**不设** `NFS4_HUD_CANVAS_WIDTH`；**无** `NFS4_CAPTURED_RIVAL_EXTRA_PARTS`） | P207,P327,P328,P447,P448,P537,P538（**7/8**） | **P208** | 同 numeric PASS 的 7 条 | **[]** |
| w2880 + `hud_opponents`（R505 oracle；数字同 canonical） | overlay `round666/tick451_state_overlay.json` + env `NFS4_HUD_CANVAS_WIDTH=2880` | P207,P327,P328,P447,P448,P537,P538（7/8） | **P208** | 同 numeric PASS 的 7 条 | **[]** |
| run8 oracle（R688；无 K、无 EXTRA_PARTS） | `build/recon/round688/s4_extradepth688_run8_overlay_no_parts.json`（env `s4_extradepth688_run8_env.json`） | **P207,P208**,P327,P328,P447,P448,P537,P538（**8/8**） | **[]** | P207,P327,P328,P447,P448,P537,P538（7） | **[P208]** |
| 旧 default（v6d overlay，默认 3840；历史对照） | 默认 3840，无 `hud_opponents` overlay | P327,P328,P447,P448,P537,P538（6/8） | P207,P208 | 同 numeric PASS 的 6 条 | **[]** |

> **Round 678 新基线（s4-canonoverlay，base `bef1ee35`）**：`default env + canonical tick451 overlay` 重跑 R505 default gate → **numeric PASS 7**（P207,P327,P328,P447,P448,P537,P538）、**pending [P208]**、**raw-bit PASS 7**、raw-bit pending `[]`、`ready=false`（`stage4_v4_gate PARTIAL_NOT_READY`）。canonical overlay `docs/data/round678_tick451_canonical_overlay.json` = `v6d_state_overlay.json` 全字段 + `hud_canvas_width: 2880` + `hud_opponents` 8 行 + `_round666_note`（本机 CRLF 工作文件 sha256 `e95c74e3…`，与 `round666/tick451_state_overlay.json` 逐字节相同；git blob 为 LF sha256 `147d129d…`，解析后 JSON/键序相同）；canonical env = `round657/lead_env_truedefault.json` 仅 `NFS4_CAPTURED_STATE_OVERLAY` 改指该 overlay，**不设** `NFS4_HUD_CANVAS_WIDTH`（engine log `captured overlay hud_canvas_width: 2880`）。P207 composite **1008/1008**（hud_main 868/868、sky 132/132、fade 8/8），matched_vertices **3024**，raw **3024/3024**，`MAPPED_COMPOSITE_FULL_NUMERIC_PASS` / scope `composite_full` / raw `PASS`；P208 仍 `UNTRACKED_NOT_COMPARED`（best overlap 5/106、counts_equal=false）。**这是 Round 678 时的 default gate 基线**（§0 表第一行；§1.1a；Round 686 起改为无 `hud_canvas_width` 的同一 overlay，见下条）；旧 default 行（v6d overlay、3840、6/8）是历史对照；w2880 行的 gate 数字与新基线相同（同一 overlay，w2880 那次另设了 `NFS4_HUD_CANVAS_WIDTH`；全部非 hash 字段相同，仅 inputs 路径与 per-process engine pipeline hash 不同）。工件 `build/recon/round678/`（trace `canon_actual_default.bin`、`canon_gate_default.json`、`lead_env_canonical.json`、`s4_canonoverlay_REPORT.md`）与 committed `docs/data/round678_canonical_gate_result.json` / `docs/data/round678_canonical_default_gate_manifest.json`。caveat 不变：`hud_canvas_width` 与 `hud_opponents.name` 是 v4 反推 state（§2.5），此基线不表示 oracle-derived state 已全内存化；同轮 `s4-oracleaudit` 复核 7 组 **0 组**有同 run 同 tick 直接内存证据；P208 在此配置仍未比较。

> **Round 686 基线更新（s4-overlayclean，base `1c0f613c`）**：canonical overlay 删掉 `hud_canvas_width`（原 2880）→ 50,060 B、CRLF sha256 `da1d1b05…`（LF blob `3e02b530…`）；engine 用默认物理宽 3840（Round 683 同 run tick451 `dword_853A98`=3840），marker 0.75 由 driver scale `(H/480)/(W/640)` 求，final size = `k*H/480` 与 W 无关。用 `build/recon/round686/overlayclean686_env.json`（= round678 `lead_env_canonical.json`，仅改 overlay 路径与 trace 输出）重跑 R505 tick451 default gate → **numeric+raw PASS 7 同前、pending [P208]、ready=false 不变**；P207 composite **1008/1008**（hud_main 868/868、sky 132/132、fade 8/8），raw 3024/3024；P208 `UNTRACKED_NOT_COMPARED`（best overlap 5/106）。gate JSON 与原 R678 canonical gate 的差异只有 `/inputs/trace` 与 36 处 per-process pipeline hash 字段（共 37 条 JSON 差异）；trace（1,041,600 B）除 1280 个 8-byte pipeline-hash word 外逐字节相同。engine log **没有** `captured overlay hud_canvas_width` 行（字段已删；默认 3840），仍有 `captured overlay hud_opponents: 8 state-built rows`。工件 `build/recon/round686/`；committed `docs/data/round678_tick451_canonical_overlay.json` / `round678_canonical_gate_result.json` / `round678_canonical_default_gate_manifest.json`（`round686_update`）。`NFS4_CAPTURED_PRIMARY_K` 仍在 env 中，但 engine log 打印 `integer HSV formula ... (NFS4_CAPTURED_PRIMARY_K ignored)`。

> **Round 688 基线更新（s4-extradepth688 / s4-orb688，base `2ae52aac`，merge `9548c83c`）**：`rival_extra_parts` 不再来自 overlay/env —— 新 `rival_extra_part_mask_from_state(depth, car_catalog_id)`（`sub_50DD60` v63=0：depth≤80→:OC、≤30→+:OH+:OD、`car_catalog_id==1`（FF50）→+:ODL；`depth = camera.retail_basis()[2]·(centre−camera.position)`）；`build_rival_mesh` 一次建超集 `RIVAL_OPTIONAL_PARTS` + 逐顶点 `part_bits`，主 pass / 206 pass / clipped dump 都按 active mask 过滤；删旧 per-slot `RIVAL_EXTRA_PARTS` 表、`NFS4_CAPTURED_RIVAL_EXTRA_PARTS` 与 `main.rs` overlay 读取块。canonical env 也删了 `NFS4_CAPTURED_RIVAL_EXTRA_PARTS`；run8 overlay = R686 `run8_overlay_no_k.json` 删 `rival_extra_parts`。**gates 不变**：canonical default **numeric+raw PASS 7、pending [P208]、raw pending []**（`s4_extradepth688_canon_gate.json` sha256 `b37ebb47…`；trace `s4_extradepth688_canon_actual.bin` sha256 `0d5b1a1e…`；env `22d6bfb7…`）；run8 **numeric 8/8、raw PASS 7、raw pending [P208]**（`s4_extradepth688_run8_gate.json` sha256 `a36653f5…`；trace `70641fdb…`；overlay `3a1f8d5b…`；env `ff5bc4cd…`；P327 6478/19434、P328 1754/5262 raw PASS）；6-tick（451..462）每 tick 6/6 numeric+raw PASS、pending [P207,P208]。与 R686 gate JSON 非 hash 字段 0 diff（canon 37 / run8 38 条 diff 全是 inputs 路径 + process hash）；trace 640/640 records、Rvx 顶点 payload 0 diff，438 条 record 仅 `first_index/first_vertex` 偏移（超集顶点缓冲）。`cargo test -p nfs4-engine --lib` **268 passed**（+5 tests）；`s4_extradepth688_finalgate.json` 61/61 checks。**`:ORB/:OLB` caveat 闭合**（`s4-orb688`，67/67 checks）：FF50 四个 tri flags 0x11 → `flags&4==0` → 1-sided → tick451 屏幕有符号面积 E>0 → 4/4 cull（R505 +0.9634/+0.9799/+0.9060/+0.8909 px²；run8 +0.1867/+0.1882/+0.0466/+0.0462 px²）；v4 P327 不含其 12 个 NDC 顶点；retail predicate 对 engine 已选 FF50 三角逐三角比对 0 不一致 → 现有 `rival_triangle_kept`/`two_sided=tri.flags&4` 正确，不改 engine；残余仅 tick451 `dword_8287C8` 未直读（5/5 dump=1；若 0 同样不画）。**oracle-derived state 清单现在为空**（R688）：`hud_canvas_width` 非 state；`rival_primary_k` R685 整数 HSV 公式；`rival_extra_parts` R688 depth 谓词 state；name/map/best-lap/cloud grid R683 memory-verified per-run。报告 `build/recon/round688/s4_extradepth688_REPORT.md`、`s4_orb688_REPORT.md`。

- **唯一 in-scope 的 raw 残差**是 run8 的 **P208：317/318**（一个顶点 `rhw` 1 ULP，见 §1.5）；
  run8 numeric 已经 **106/106 PASS**。

- **Round 674 `p208hyp`**：torn-read 假设**不被支持**（run8 的 primary dump 是 present hook 的
  `onEnter` 内同步 `readByteArray`，无并发写者）；新发现 **primary dump 的 tick 标签滞后一帧**
  （`primary_tick452` 逐位 = 捕获 tick451 → **run8 tick451 oracle = hook tick450 帧**）；按 retail
  driver 3-chunk store 顺序枚举 T2↔T1 全部 prefix 状态无一 == hybrid；1-ULP 同点变体是普通现象
  （fresh tick451 8 组 16/16 clean；run8 8 组 15/16 clean，唯一 miss = hybrid）。**不改 gate；
  P208 仍 317/318、pending `[P208]`。**（§1.5、§6）

- **Round 675 `p208watch`**：tick448 在 `sub_456C00` hook 回调里对 tri54 R 的 40B 记录（primary
  p+10280）装 4×8B x86 写断点，**12 hits = 4 次完整重写**（hitByTick {448:3, 453:3, 454:6}），
  **写序动态实证** PC RVA **0x3D27E / 0x3D283 / 0x3D289**（`sub_1003CAE0`：+0x50 16B x,y,z,rhw →
  +0x60 16B color,spec,u_pre,v_pre → +0x70 8B u,v）；tick454 两遍逐位相同，写次数 = byTick/330
  的 pass 数。但首次异常回调的 `Thread.backtrace` 花 **57 ms** → tick 448→453，**tick450 相位未观测
  （captured=0、primary_saves=[]）**，未再 launch；**P208 仍 317/318、pending `[P208]`**（§1.5、§6）。
- **Round 676 `p208tick450`**：修好的 HW write watch（异常回调最小化、tick400 预热）拿到 tick450
  相位：843 single-step（780 early + 63 recorded）、0 error、samples 448..454 全在；hitByTick
  {448:15, 449:15, 450:6, 451:12, 452:15}；tick450 的 6 hits = 2 pass × 3 hit（PC RVA
  0x3D27E/0x3D283/0x3D289、seq 19/66），两 pass final 40B 都等于 clean T2 R 且逐位相同 →
  **无 hybrid**；tick450 cloud clip 94 条（2×47 逐字节相同、46 accept/48 reject、mirror 94/94、
  164 accept 顶点）；pass 数 = byTick/330 = hits/3。本 run T1/T2 的 R y/rhw/v 全同（仅 u_pre/u
  1 ULP），run8 式 hybrid 退化成 clean T2 R → 仍不可解释 run8，**P208 仍 317/318、pending
  `[P208]`**（§1.5、§6）。
- **Round 676 `s1-capture676`**：W 油门实测生效 —— 修法 A（config.dat patch）运行期 active 表仍是
  INPUTLIVE2_ACTIVE → 未生效；自动走修法 B `rebind_drive_keys_keyboard`（ok=true、readback_matches=true）→
  throttle 255、throttle_amount 1.0、speed 0→**30.519455 m/s**@tick1071。帧内 collision 1095 非零
  样本（cap 400）：event_code **0x40004 ×386（racer0）**、**0x50005 ×14（racers 3/4/5）**，
  strength 0.0371..**25.0366**（max@1322）；0x40004 = `sub_45CF20:282-284` 的 `surface_code|0x40000`
  路径（racer+0x1D4=131）→ 新 event-code 家族。tick 边界快照的 collision 字段全 0（瞬态在
  `sub_44DDD0` 内被清）；wheel_impact_mask / road_query_fallback_code 仍无非零样本。
- **Round 677 `s4-exitcheck`（只读审计，无 tracked 改动/无 commit；`build/recon/round677/s4_exitcheck_REPORT.md`）**：
  按 `docs/PHASE_GOALS.md` 逐条判定 **E0 满足（仅前置）、E1/E2/E3 部分、E4 未满足**；三份 gate 仍
  `ready=false` / `stage4_v4_gate PARTIAL_NOT_READY` → **阶段 4 仍 partial，不能宣告完成**。最小收口
  清单 6 项：① 闭合 P208（run8 同-run hook tick450 找不到就明确 UNKNOWN/oracle anomaly，不能静默放宽
  raw；default/w2880 的 P208 也要可比并通过）；② default P207 3840 的 hud_main 816→868；③ oracle-derived
  state 逐项内存化或列 UNKNOWN；④ 最终 HEAD 重跑三 gate 至 `ready=true`；⑤ 最终 HEAD 重跑 4K present
  并报告；⑥ 文档同步 + 修正措辞。并指出 `HANDOFF_...ROUND676.md:3` 的“唯一 pending P208”只对 run8 的
  **raw** pending 成立（default numeric pending `[P207,P208]`、w2880 `[P208]`）。本轮未重跑 gate/present、
  未 cargo、未改 gate/阈值/配对/代码。
- **Round 678 `s4-canonoverlay`**（worktree `round678-s4-canon`，commit `2e674207`→合并 `42ce8c60`；报告 `build/recon/round678/s4_canonoverlay_REPORT.md`）：canonical tick451 overlay（= v6d 全字段 + `hud_canvas_width: 2880` + `hud_opponents` 8 行）→ default env（只把 `NFS4_CAPTURED_STATE_OVERLAY` 指到它，不设 `NFS4_HUD_CANVAS_WIDTH`）重跑 R505 default gate：**numeric+raw PASS 7、pending [P208]、ready=false**；P207 composite 1008/1008、hud_main 868/868、sky 132/132、fade 8/8、raw 3024/3024；P208 `UNTRACKED_NOT_COMPARED`（best overlap 5/106）；与 R672 w2880 gate 全部非 hash 字段相同。committed `docs/data/round678_tick451_canonical_overlay.json` / `round678_canonical_gate_result.json` / `round678_canonical_default_gate_manifest.json`（§1.1a）。
- **Round 678 `s4-oracleaudit`**（只读、无 tracked 改动/无 commit；`build/recon/round678/s4_oracleaudit_REPORT.md`，`verify_oracleaudit.py` 69 checks PASS）：按“同 run、同 tick（或一帧前快照）直接内存”口径复核 §2.5 的 7 组 oracle-derived state → **0 组**已具备直接内存证据；4 组有已知内存读点但本 run 未采（width `dword_853A98`——现有内存读全为 3840；name `*(racer+0x218)` = 0x7C4D64+0x70i（record 0x7C4D60+0x70i 的 inline name，+4 起 16B）；map mode `0x7C3DB4`；run8 best lap `dword_7C4B28`），2 组位置/公式仍 UNKNOWN（`rival_primary_k` 的 raw_ad4 全 offset 扫描 0 命中；`rival_extra_parts`），R505 tick451 cloud grid 只能重采（`0x7C8B68`/`0x7C9354` 各 2028B；per-run RNG）；`hud_best_lap_ticks=6006` 是 RECORDS.DAT +4 + 532B/record 布局 + v4 UV 交叉验证（FILE/LAYOUT，缺同 run `dword_7C4B28` 读）。→ exitcheck 最小清单 ③ 仍未闭合；阶段 4 仍 partial，不改 gate。
- **Round 678 `s1-gap678`**（commit `8ead462d`→合并 `783cef9f`；报告 `build/recon/round678/s1_gap678_REPORT.md`）：静态闭合最后 9 个 Racer gap → **18 fields / 54 B**（6 inferred + 12 verified absence/reset-only；`0x7 road_recovery_gate_flag`、`0x2B4 lap_marker_counter`、`0x2B8 lap_max_speed_excess_accumulator`、`0x2C0/0x2C4/0x2C8 reserved_zero_word_*`、`0x2CC throttle_cut_state_word`、`0x44F reverse_gear_flag`、`0x4F0/0x4F8/0x4FC/0x508 unused_reset_word_*`、`0x504 unused_reset_byte_0x504` + `0x505..0x507` pad、`0x5E0 lane_speed_random_addend`、`0x5F0 reserved_zero_word_0x5f0`）→ **Stage1 698/3508/0/0**（Racer 552/2772 (100%)/0/0；instance unknown 0、max gap 0）。两份 golden 每文件 +18 Racer key×8；`test_racer_round678_fields.py` 3 tests；`s1_gap678_verify.py` 8961 checks PASS；unittest 170 OK (skipped=8)；merge 后 `cargo test -p nfs4-engine -p nfs4-assets -p nfs4-gfx -p nfs4-memory --lib` **388 passed**（handoff 引用，不是本轮重跑）。
- **Round 686 `s4-overlayclean`**（worktree `round686-s4-overlayclean`，branch `round686-s4-overlayclean`，base `1c0f613c`；报告 `build/recon/round686/s4_overlayclean686_REPORT.md`）：canonical overlay 删除 `hud_canvas_width: 2880`（不设 env）→ default gate 重跑：**numeric+raw PASS 7、pending [P208]、ready=false 不变**（P207 composite 1008/1008、hud_main 868/868、raw 3024/3024；P208 5/106）；gate 差异只有 `/inputs/trace` + per-process pipeline hash（trace 仅 1280 个 8-byte hash word 不同，顶点字节相同）。`hud_canvas_width` 不再是 oracle-derived state（物理宽 3840，Round 683 同 run tick451 直读；marker 0.75 = driver scale，final 与 W 无关）；`rival_primary_k` 已解（整数 HSV 公式，非 state）；`hud_opponents.name`/`hud_map_mode`/`best lap`/`cloud grid` 为 Round 683 同 run tick451 memory-verified，`rival_extra_parts` UNKNOWN（§2.5/§2.6）。
- **Round 688 `s4-extradepth688`**（commit `294ab651`→合并 `9548c83c`；报告 `build/recon/round688/s4_extradepth688_REPORT.md`）：`rival_extra_parts` 改为 **state 谓词**。`retail_runtime_layers.rs` 新 `rival_extra_part_mask_from_state(depth, car_catalog_id)`；`rival_car_catalog_id(model)` 映射 FF50=1 / BMW5=6 / P911=14 / LDIA=16 / FM50=31；`build_rival_mesh` 一次建超集 `RIVAL_OPTIONAL_PARTS`（`:OC,:OH,:OD,:ODL,:OND`）+ 逐顶点 `part_bits`，`rival_facing_indices`/`append_clipped_rows` 按 active mask 过滤；`lib.rs` 每帧 `depth = camera.retail_basis()[2]·(centre−camera.position)`（overlay 时 centre=`racer+0x08` 捕获值，默认 play 用 engine 摆放）；`main.rs` 删 overlay `rival_extra_parts`→env 读取块。删旧 `RIVAL_EXTRA_PARTS` per-slot 表、`NFS4_CAPTURED_RIVAL_EXTRA_PARTS`（无 fallback）。5 个新测试；`cargo test -p nfs4-engine --lib` **268 passed**；`cargo clippy -p nfs4-engine --lib` exit 0。gate 重跑（无 extra_parts env）：canonical default numeric+raw PASS 7、pending [P208]；run8 numeric 8/8、raw pending [P208]（P327 6478/19434、P328 1754/5262 raw PASS）；6-tick 每 tick 6/6 numeric+raw PASS；与 R686 gate JSON 非 hash 字段 0 diff。trace 640/640 records 顶点 payload 0 diff，438 条 record 只 `first_index/first_vertex` 偏移（超集缓冲）。`NFS4_RIVAL_PART_DEBUG=1` 实跑 masks：canon `0x07,0x0f,0x01,0x01,0x01,0,0`；run8 `0x07,0x07,0x01,0x09,0x01,0,0`。
- **Round 688 `s4-orb688`**（只读，无 commit；报告 `build/recon/round688/s4_orb688_REPORT.md`；`verify_orb688.py` **67/67 checks**）：**`:ORB/:OLB` caveat 闭合 = 1-sided facing cull**。FF50 `:OLB` tri1506/1507、`:ORB` tri1508/1509 的 FCE flags 均 `0x11`；`sub_4EEE40:37-44` 只映射 `flags&4` → runtime byte7 bit0=0 → 1-sided；`sub_4F0A70` 在 `dword_823C88=0` 下 `v7 = no-clip16 && (E>0)`（E=屏幕有符号面积，y 向下）→ tick451 四者 E>0：R505 +0.9634/+0.9799/+0.9060/+0.8909 px²、run8 +0.1867/+0.1882/+0.0466/+0.0462 px² → 4/4 cull。v4 P327 无其 12 个 NDC 顶点（最近 L1 1.328e-3/3.595e-4）；retail predicate 对 engine 已选 FF50 三角逐三角比对：R505 899 tri（kept 535）、run8 843 tri（kept 526）**0 不一致**。现有 `rival_triangle_kept`（`area<=0 || two_sided`）与 `two_sided = tri.flags & 4 != 0` 已与 retail 一致 → **不改 engine**；残余假设仅 tick451 `dword_8287C8` 未直读（5/5 full dump=1；若=0 同样不画）。
- **旧 default（v6d overlay，默认 3840；历史对照）** 仍有 **P207 numeric FAIL**：composite 956/1008、
  hud_main 816/868；P208 仍 `UNTRACKED_NOT_COMPARED`（best overlap 5/106）。**Round 678 canonical
  default 当前基线**：P207 numeric+raw PASS（composite 1008/1008、hud_main 868/868、sky 132/132、
  fade 8/8、raw 3024/3024），pending **只剩 P208**（仍 `UNTRACKED_NOT_COMPARED`，5/106）；w2880
  数字相同。所以 **ready=false 在 canonical default / w2880 只因 P208，在 run8 只因 raw P208
  （numeric 8/8）；旧 default 还多一条 P207（历史）**。
- `raw-bit pending` 只列“numeric PASS 但 raw NOT_EXACT”的 pipeline（见 §2.3）。**`raw-bit
  pending=[]` 不表示未 numeric PASS 的 P208 raw 已通过**：canonical default / w2880 的 P208 是
  `UNTRACKED_NOT_COMPARED`，run8 的 P208 numeric PASS 但 raw 317/318（pending [P208]）；旧 default
  的 P207 raw 是 NOT_EXACT（2790/2868，历史）。canonical default 的 P207 raw 已 **PASS**（3024/3024）。
- 阶段 1 **0 gaps**（fields **698** / covered **3508** / unknown **0** / gaps **0**；Racer **552** / **2772 of 2772 = 100%** / 0 unknown / 0 gaps；instance unknown **0**，最大 gap **0**；CameraPose 68/400/0/0、RacerInfo 25/112/0/0、AgentBlock 19/104/0/0、FogRegion 18/36/0/0、VRoad 16/84/0/0）。Round 678 `s1-gap678` 闭合最后 9 个 Racer gap（18 fields / 54 B：`0x7 road_recovery_gate_flag`、`0x2B4 lap_marker_counter`、`0x2B8 lap_max_speed_excess_accumulator`、`0x2C0/0x2C4/0x2C8 reserved_zero_word_*`、`0x2CC throttle_cut_state_word`、`0x44F reverse_gear_flag`、`0x4F0/0x4F8/0x4FC/0x508 unused_reset_word_*`、`0x504 unused_reset_byte_0x504`、`0x505..0x507 unused_reset_pad_byte_*`、`0x5E0 lane_speed_random_addend`、`0x5F0 reserved_zero_word_0x5f0`；6 inferred + 12 verified absence/reset-only；合并 `783cef9f`）。Round 677 闭合 `s1-collisionparse`（5 fields / 17 B：0x1A7 padding、0x1FC lap_count、0x200 lap_wrap_balance、0x204 road_surface_grip、0x228 reserved；collision event family 证据）与 `s1-gap677`（22 fields / 80 B：0x28/0x2C/0x30、0x6BC..0x6E4 12 AI driver 字段、CameraPose 3、RacerInfo 2、AgentBlock 2；AgentBlock 0x1C 改名 `join_count_mode1`）；此前计数 680/3454/54/9（Racer 534/2718 (98.05%)/54/9）为历史。阶段 5 已执行（report-only，见 [STAGE5_FINAL.md](STAGE5_FINAL.md)；参考图观感未达门槛）。

## 1. 数值级 gate（tick451、960×540）

### 1.0 输入与读法

| 配置 | gate JSON | engine trace | v4 oracle | state / overlay |
|---|---|---|---|---|
| **canonical default（R694 刷新的 committed = R693 gatespec693；R692 trace，R688 数值基线）** | committed `docs/data/round678_canonical_gate_result.json` = `build/recon/round693/s4_gatespec693_canon_gate.json`（sha256 `0f745396…`，75,594 B；新 gate 增 20 个 `v4_specular*` leaf、10 个 `spec_semantics` 文案；R691–R693 的 R689 verify gate `5702abb2…` 历史；R688 gate `b37ebb47…` 数值相同；旧 R686 `295e627d…` 为历史） | `build/recon/round692/s4_gammadef692_canon_actual.bin`（sha256 `077a1dac…`，1,041,600 B；R689 trace `6f52b650…` / R688 trace `0d5b1a1e…` 为历史） | 同 R505 VB / meta | `lead_state_truedefault.json`（同 tick451）；overlay `docs/data/round678_tick451_canonical_overlay.json`（**无** `hud_canvas_width`（默认 3840） + `hud_opponents` 8 行；不设 `NFS4_HUD_CANVAS_WIDTH`；无 `NFS4_CAPTURED_RIVAL_EXTRA_PARTS`、无 `NFS4_CAPTURED_PRIMARY_K`）；R692 env `build/recon/round692/s4_gammadef692_canon_env.json`（sha256 `1f23df5e…`）；R689 env `build/recon/round689/s4_gateverify689_canon_env.json`（sha256 `af5b026e…`）；R688 env `build/recon/round688/s4_extradepth688_canon_env.json`（sha256 `22d6bfb7…`） |
| 旧 default（R505 oracle，3840；历史对照） | `build/recon/round672/lead_gate_truedefault.json` | `build/recon/round672/lead_actual_truedefault.bin` | R505 VB（见下） | `lead_state_truedefault.json`（sim_tick 451、lap 1/2、position 8/8）；overlay `build/recon/agent_round507/p4_rival/v6d_state_overlay.json` |
| w2880 | `build/recon/round672/lead_gate_w2880.json` | `build/recon/round672/lead_actual_w2880.bin` | 同 R505 VB / meta | `lead_state_w2880.json`（同 tick451）；overlay `build/recon/round666/tick451_state_overlay.json`（`hud_canvas_width=2880` + `hud_opponents` 8 行） |
| run8（R688 当前） | `build/recon/round688/s4_extradepth688_run8_gate.json`（sha256 `a36653f5…`） | `build/recon/round688/s4_extradepth688_run8_actual.bin`（sha256 `70641fdb…`） | run8 VB `build/recon/round666/s4_locator/run8/hud_buffers/primary_seq3720_tick451.bin` + `build/recon/round667/run8_oracle_meta.jsonl` | `run8final2_state_v2.json`（sim_tick 451、lap 1/2、position 8/8）；overlay `build/recon/round688/s4_extradepth688_run8_overlay_no_parts.json`（无 `rival_primary_k`、无 `rival_extra_parts`）；env `build/recon/round688/s4_extradepth688_run8_env.json`（`NFS4_CAPTURED_CLOUD_GRID_RUN8=1`）；R686 / R672 v2 为历史对照 |

R505 oracle（旧 default / canonical default / w2880 共用，未改）：VB
`build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin`，meta
`build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl`。gate 是
`tools/memory_recon/stage4_v4_gate.py`（阈值逐字来自 `stage4_dense_gate.py`，Round 672/673/674/675/676/677/678 未改
阈值 / 配对 / raw 判据）。

读表格：`v4 draws / tris / verts` 是 oracle 侧；`matched tris / verts` 是 canonical triangle
配对后的命中数。**v4 与 engine 的 draw 数不必相等**（P327 308 vs 248、P447 169 vs 3，只是
batch 合并不同），gate 的接受条件是 canonical triangle 全集覆盖与属性一致，不是 draw 数相等。

### 1.1 旧 default（R505 oracle，默认 3840；历史对照）

> **历史对照**：Round 678 起当前 default gate 基线是 §1.1a 的 canonical default（default env + `docs/data/round678_tick451_canonical_overlay.json`）；本节旧 v6d overlay（默认 3840）数字保留作历史回归。

`numeric PASS = [P327,P328,P447,P448,P537,P538]`；`pending = [P207,P208]`；
`raw PASS = [P327,P328,P447,P448,P537,P538]`；`raw pending = []`。

| pipeline | v4 draws / tris / verts | matched tris / verts | z / rhw / color / uv / raw exact | numeric | raw-bit |
|---|---:|---:|---|---|---|
| P207 | 35 / 1008 / 3024 | 956 / 2868 | 2868 / 2868 / 2790 / 2838 / **2790** | FAIL | NOT_EXACT |
| P208 | 2 / 106 / 318 | 未比较（best overlap 5/106） | — | NOT_COMPARED | — |
| P327 | 308 / 6555 / 19665 | **6555 / 19665** | 19665 / 19665 / 19665 / 19665 / 19665 | PASS | PASS |
| P328 | 7 / 1805 / 5415 | **1805 / 5415** | 5415 / 5415 / 5415 / 5415 / 5415 | PASS | PASS |
| P447 | 169 / 512 / 1536 | **512 / 1536** | 1536 / 1536 / 1536 / 1536 / 1536 | PASS | PASS |
| P448 | 14 / 28 / 84 | **28 / 84** | 84 / 84 / 84 / 84 / 84 | PASS | PASS |
| P537 | 2 / 34 / 102 | **34 / 102** | 102 / 102 / 102 / 102 / 102 | PASS | PASS |
| P538 | 1 / 2 / 6 | **2 / 6** | 6 / 6 / 6 / 6 / 6 | PASS | PASS |
| P551 | 0 / 0 / 0 | — | — | NOT_COMPARED | out of scope |

- 6 条 PASS：`v4_only_tris = engine_only_tris = 0`、`coverage_agreement = 1.0`、`pair_bad = 0`、
  `failed_checks = []`；`z_abs_mean = z_abs_max = rhw_abs_mean = rhw_abs_max = 0`。
- P537 / P538 的 raw-bit **不含 x/y NDC**：x/y exact 是 **54/102**、**3/6**（1–2 ULP 的
  NDC↔像素表示差）；z/rhw/color/uv 仍全 exact。
- P327 uv abs max 0；P328 uv abs max 1.192e-7；P447 uv abs max 3.576e-7（Round 672 的 FCE
  tile 公式后从 2.38e-7 略增，仍 <1e-6），x/y NDC 1536/1536；P448/P537/P538 uv max 0。
- P207 default：composite 未 grant，scope 仍是 `hud_main_subset`，`composite_scope_granted=false`。
  hud_main matched 816/868、matched_vertices 2448（color 2370、uv 2418、z 2448、rhw 2448、
  raw 2370、pair_bad 104）；sky **132/132 PASS**（396 v，全 396 raw）；fade 8/8（24 v）。
  合计 raw **2790/2868**。
- P208 default：`UNTRACKED_NOT_COMPARED`，`counts_equal=false`（v4 2 draws vs best-overlap
  engine 59 draws，虽然 318 v / 106 tris 数相同）；best overlap 5/106（4.72%），101 tri
  v4-only 与 101 tri engine-only，**不能 PASS**。w2880 同。

### 1.1a default 新基线（Round 686 canonical overlay，无 `hud_canvas_width`；R505 oracle）

`numeric PASS = [P207,P327,P328,P447,P448,P537,P538]`（7/8）；`pending = [P208]`；`raw PASS = 同 numeric PASS 的 7 条`；`raw pending = []`；`ready=false`、`stage4_v4_gate PARTIAL_NOT_READY`。**Round 694 刷新的 committed gate JSON** `docs/data/round678_canonical_gate_result.json`（= `build/recon/round693/s4_gatespec693_canon_gate.json`，sha256 `0f745396…`，75,594 B；trace `build/recon/round692/s4_gammadef692_canon_actual.bin`，sha256 `077a1dac…`；env `build/recon/round692/s4_gammadef692_canon_env.json`，sha256 `1f23df5e…`）；新 gate 较 R691–R693 committed 的 R689 verify gate（`5702abb2…`，72,617 B）多 20 个 `v4_specular*` leaf（10 个 `v4_specular_enabled_vertices=0`、10 个 `v4_specular_enable_metadata_aligned=true`）和 10 个 `spec_semantics` 文案，另有 `/inputs/trace` + 36 个 per-process pipeline hash 不同；现有 numeric/boolean/status leaf 0 diff，与 R688 gate（`b37ebb47…`）及 R686 gate（`295e627d…`）数字也逐项相同。**R686 工件**：trace `build/recon/round686/overlayclean686_actual.bin`（sha256 `e6404434…`）；overlay `docs/data/round678_tick451_canonical_overlay.json`（sha256 `da1d1b05…` CRLF 工作文件，50,060 B；**Round 686 删掉了 `hud_canvas_width`**，不再与 `round666/tick451_state_overlay.json` 逐字节相同）；env `build/recon/round686/overlayclean686_env.json`（= `build/recon/round678/lead_env_canonical.json`，仅 `NFS4_CAPTURED_STATE_OVERLAY` 指到该 overlay、trace 输出改到 round686；**不设** `NFS4_HUD_CANVAS_WIDTH`）；manifest `docs/data/round678_canonical_default_gate_manifest.json`（Round 686 字段）。 **R688 数值基线**：同 overlay；env `build/recon/round688/s4_extradepth688_canon_env.json`（sha256 `22d6bfb7…`）去掉 `NFS4_CAPTURED_RIVAL_EXTRA_PARTS`；gate `build/recon/round688/s4_extradepth688_canon_gate.json` sha256 `b37ebb47…`，trace `..._canon_actual.bin` sha256 `0d5b1a1e…`；数字与 R686 逐项相同（gate 非 hash 字段 0 diff；trace 仅 438 条 record 的 `first_index/first_vertex` 偏移，顶点 payload 0 diff）。

| pipeline | v4 draws / tris / verts | matched tris / verts | z / rhw / color / uv / raw exact | numeric | raw-bit |
|---|---:|---:|---|---|---|
| P207 | 35 / 1008 / 3024 | **1008 / 3024** | 3024 / 3024 / 3024 / 3024 / **3024** | PASS | PASS |
| P208 | 2 / 106 / 318 | 未比较（best overlap 5/106） | — | NOT_COMPARED | — |
| P327 | 308 / 6555 / 19665 | **6555 / 19665** | 19665 ×5 | PASS | PASS |
| P328 | 7 / 1805 / 5415 | **1805 / 5415** | 5415 ×5（uv max 1.192e-7） | PASS | PASS |
| P447 | 169 / 512 / 1536 | **512 / 1536** | 1536 ×5（uv max 3.576e-7） | PASS | PASS |
| P448 | 14 / 28 / 84 | **28 / 84** | 84 ×5 | PASS | PASS |
| P537 | 2 / 34 / 102 | **34 / 102** | 102 ×5 | PASS | PASS |
| P538 | 1 / 2 / 6 | **2 / 6** | 6 ×5 | PASS | PASS |
| P551 | 0 / 0 / 0 | — | — | NOT_COMPARED | out of scope |

- P207 composite **granted**：`status=MAPPED_COMPOSITE_FULL_NUMERIC_PASS`、`numeric_gate_scope=composite_full`、`raw_bit_exact_status=PASS`；hud_main 868/868（2604 v）、sky 132/132（396 v）、fade 8/8（24 v）；合计 raw **3024/3024**，`not_granted_reasons=[]`。
- P208：`UNTRACKED_NOT_COMPARED`，v4 2 draws / 106 tris / 318 v；best overlap 5/106（coverage 0.04717、v4only 101、best-overlap engine-only 101、counts_equal=false）→ 不是 numeric PASS、更不是 raw PASS；与旧 default / w2880 相同。
- 与 §1.2 w2880 gate 的**全部非 hash 字段逐字段相同**（同一 R505 oracle、同一 tick451 state）；只有 inputs 路径与 per-process engine pipeline hash 不同。Round 686 overlay 不再有 `hud_canvas_width`（50,060 B），engine 默认 3840 + driver scale 0.75 → 与 R678 的 2880（scale 1.0）产生**同一 final 顶点**（trace 仅 1280 个 8-byte pipeline-hash word 不同）；gate JSON 与 R678 gate 也只差 `/inputs/trace` + per-process hash。
- caveat（Round 686 更新）：`hud_canvas_width` 已不是 overlay state（物理宽 3840，Round 683 同 run tick451 `dword_853A98` 直读；marker 0.75 由 driver scale 求，final 与 W 无关；§2.5/§2.6）；`rival_primary_k` 已由整数 HSV 公式解掉（非 state）；`hud_opponents.name`、`hud_map_mode`、`hud_best_lap_ticks`、cloud grid 在 Round 683 同 run tick451 有直接内存读点（memory-verified），`rival_extra_parts` 已由 R688 depth 谓词 state 化（§2.6；清单为空）。

### 1.2 w2880 + `hud_opponents`（R505 oracle）

`numeric PASS = [P207,P327,P328,P447,P448,P537,P538]`；`pending = [P208]`；
`raw PASS = P207,P327,P328,P447,P448,P537,P538`；`raw pending = []`。

| pipeline | v4 draws / tris / verts | matched tris / verts | z / rhw / color / uv / raw exact | numeric | raw-bit |
|---|---:|---:|---|---|---|
| P207 | 35 / 1008 / 3024 | **1008 / 3024** | 3024 / 3024 / 3024 / 3024 / **3024** | PASS | PASS |
| P208 | 2 / 106 / 318 | 未比较（best overlap 5/106） | — | NOT_COMPARED | — |
| P327 | 308 / 6555 / 19665 | 6555 / 19665 | 19665 ×5 | PASS | PASS |
| P328 | 7 / 1805 / 5415 | 1805 / 5415 | 5415 ×5 | PASS | PASS |
| P447 | 169 / 512 / 1536 | 512 / 1536 | 1536 ×5 | PASS | PASS |
| P448 | 14 / 28 / 84 | 28 / 84 | 84 ×5 | PASS | PASS |
| P537 | 2 / 34 / 102 | 34 / 102 | 102 ×5 | PASS | PASS |
| P538 | 1 / 2 / 6 | 2 / 6 | 6 ×5 | PASS | PASS |
| P551 | 0 / 0 / 0 | — | — | NOT_COMPARED | out of scope |

- P207 composite **granted**：`status=MAPPED_COMPOSITE_FULL_NUMERIC_PASS`、
  `numeric_gate_scope=composite_full`、`raw_bit_exact_status=PASS`；三块全 numeric PASS 且覆盖
  1008/1008（matched_vertices 3024、三个 engine group hash 互异、无重无漏）。
- P207 三块：hud_main 868/868（2604 v，全 2604）、sky 132/132（396 v，全 396，uv max 0）、
  fade 8/8（24 v，全 24）；合计 raw **3024/3024**，`not_granted_reasons=[]`。
- 其余六条与 §1.1 逐字段相同（同一 R505 oracle、同一 trace 除 HUD 宽度外不变）。
- 注意：这里 PASS 依赖 overlay 的 `hud_canvas_width=2880` 与 `hud_opponents` 8 行，二者不是
  default 3840 状态（来源见 §2.5）。（历史：Round 686 已从 canonical overlay 删掉该字段；3840 + driver scale 0.75 给同一 final quad，见 §1.1a。）
- Round 678 canonical default 的 gate 与本 §1.2 逐字段相同（除 inputs 路径 / per-process hash）；同一 overlay 内容，只是 canonical 不设 `NFS4_HUD_CANVAS_WIDTH` 而由 overlay 字段给出 2880（§1.1a）。Round 686 用无 width 字段的 overlay（engine 默认 3840 + driver scale 0.75）重跑仍与 §1.2 逐字段相同。

### 1.3 run8 oracle（R688 当前；数字同 Round 672 v2）

`numeric PASS = [P207,P208,P327,P328,P447,P448,P537,P538]`（**8/8**）；`pending = []`；
`raw PASS = [P207,P327,P328,P447,P448,P537,P538]`（7）；`raw pending = [P208]`。

| pipeline | v4 draws / tris / verts | matched tris / verts | z / rhw / color / uv / raw exact | numeric | raw-bit |
|---|---:|---:|---|---|---|
| P207 | 35 / 1008 / 3024 | **1008 / 3024** | 3024 ×5 | PASS | PASS |
| P208 | 2 / 106 / 318 | **106 / 318** | 318 / **317** / 318 / 318 / **317** | **PASS** | **NOT_EXACT** |
| P327 | 308 / 6478 / 19434 | **6478 / 19434** | 19434 ×5 | PASS | PASS |
| P328 | 7 / 1754 / 5262 | **1754 / 5262** | 5262 ×5 | PASS | PASS |
| P447 | 169 / 512 / 1536 | **512 / 1536** | 1536 ×5 | PASS | PASS |
| P448 | 14 / 28 / 84 | 28 / 84 | 84 ×5 | PASS | PASS |
| P537 | 2 / 34 / 102 | 34 / 102 | 102 ×5 | PASS | PASS |
| P538 | 1 / 2 / 6 | 2 / 6 | 6 ×5 | PASS | PASS |
| P551 | 0 / 0 / 0 | — | — | NOT_COMPARED | out of scope |

- run8 的 P327/P328 v4 总数与 R505 不同（6478/19434、1754/5262 vs 6555/19665、1805/5415），
  是 per-run 对手车型 / 状态不同（run8 的 `v6d_models=[LDIA,FM50,BMW5,LDIA,FF50,…,FM50]`），
  **不是回归**；run8 自己 matched = v4 总数、100% 覆盖。跨 run 的 R505 数值只用于 default /
  w2880，不要拿 6555 去要求 run8。
- P207 run8：hud_main 868/868（2604 v，uv max 0）、sky 132/132（396 v，uv max 0）、fade 8/8
  （24 v）；合计 **3024/3024**，granted。run8text 的 `hud_best_lap_ticks=6006` 与 sky 修正在
  最新 main 上合力成立。
- P447 run8：**1536/1536**（z/rhw/color/uv 全 1536），uv abs max 2.384e-7；逐 image：
  4120 66/66、6258 981/981、6288 489/489。v1→v2 只 P447 raw/uv 变化（v1 1500/1536，36 个
  miss 是两个 18v strip 的 UV）；其余逐字段相同。
- P208 run8：numeric PASS（106/106 tris、318/318 v；failed_checks=[]）；z 318、rhw 317、
  color 318、uv 318（uv abs max 4.768e-7）、raw 317/318、raw NOT_EXACT。detail 见 §1.5。
- spec（全部 gate 组）`engine_specular_enabled_vertices=0`，见 §2.4；raw 判据忽略死 spec。
- **R688 当前基线复跑**（无 `rival_primary_k`、无 `rival_extra_parts`）：`s4_extradepth688_run8_gate.json`（sha256 `a36653f5…`）/ `s4_extradepth688_run8_actual.bin`（sha256 `70641fdb…`）/ overlay `s4_extradepth688_run8_overlay_no_parts.json`（sha256 `3a1f8d5b…`）/ env `s4_extradepth688_run8_env.json`（sha256 `ff5bc4cd…`）→ numeric 8/8、pending []、raw PASS 7、raw pending [P208]（317/318）；P327 6478/19434、P328 1754/5262 raw PASS；与 R686/R672 v2 非 hash 字段 0 diff。

### 1.4 P207 composite 三配置

P207 = 35 v4 draws / 3024 v / 1008 tris，按 RenderDoc draw 号分三块（draw metadata only）：
hud_main 14d/2604v/868t（draws 475..487 + 534）、sky 20d/396v/132t（1,3,4..11,488,490..498）、
fade 1d/24v/8t（draw 0）。三块都用同一 `full_candidate_stats()`；**当且仅当三块都 numeric PASS
且覆盖 1008/1008**（matched_vertices 3024、三个 engine group hash 互异）才 grant。

| 配置 | hud_main | sky | fade | composite matched tris | composite matched v | composite raw exact | granted |
|---|---:|---:|---:|---:|---:|---:|---|
| **canonical default（R686 当前基线）** | **868/868 PASS** | **132/132 PASS** | 8/8 PASS | **1008/1008** | **3024** | **3024/3024 PASS** | **true** |
| 旧 default（v6d overlay，3840；历史） | 816/868 FAIL | **132/132 PASS** | 8/8 PASS | 956/1008 | 2868 | 2790/2868 | false |
| w2880 + `hud_opponents` | **868/868 PASS** | **132/132 PASS** | 8/8 PASS | **1008/1008** | **3024** | **3024/3024 PASS** | **true** |
| run8 v2 | **868/868 PASS** | **132/132 PASS** | 8/8 PASS | **1008/1008** | **3024** | **3024/3024 PASS** | **true** |

- 旧 default（v6d，历史）composite raw：z 2868 / rhw 2868 / color 2790 / uv 2838 / raw 2790（matched_vertices
  2868，对应 956 个 matched tris）；未匹配 52 tri 为 v4-only 52 与 engine-only 52
  （pair_bad 104）。`composite_scope_granted=false`。
- 旧 default（v6d，3840；历史）的 HUD 差异是当时 P207 未闭合的直接原因；Round 678 canonical default / w2880 / run8 用 overlay 的 width/name 后都 868/868（§1.1a、§2.5）。
- w2880 的 P207 三块合计 raw 2604+396+24=3024；run8 同。 canonical default 同。

### 1.5 P208：唯一 raw 残差（run8）

- run8 v2：v4 2 draws / 106 tris / 318 v；engine 59 draws / 318 v / 106 tris（draw 合并不同，
  v/t 数相等）；matched 106/106 tris、318/318 v；`coverage_agreement=1.0`、`pair_bad=0`、
  `failed_checks=[]`；numeric PASS。`attribute_basic_status=MAPPED_ATTR_NUMERIC_EVALUATED`、
  `status=MAPPED_FULL_NUMERIC_PASS`、`raw_bit_exact_status=NOT_EXACT`。
- exact 计数：z **318**、rhw **317**、color **318**、uv(1e-6) **318**、raw **317/318**；
  x/y NDC exact 301/318（不计 raw）；spec_exact 315、ignored 3（flags=4，死字段）。
  `rhw_abs_mean=7.32e-13`、`rhw_abs_max=2.328e-10`；`uv_affine_abs_max=4.768e-7`。
- 唯一坏点（`run8final2_residuals_v2.json` → `P208.bad_raw_vertices`）：
  **v4_idx 164 / eng_idx 163**，v4 draw 2（P208 cloud grid）；x=1.0、
  y=−0.7355437874794006；z 双方 `0x3f7f898f` exact、color exact；
  **oracle rhw `0x3b140d53` vs engine `0x3b140d52`（1 ULP）**；
  u `0x40d7c57d` vs `0x40d7c57e`、v `0x40b5999e` vs `0x40b5999f`（各 1 ULP，但
  uv_diff 4.77e-7 < 1e-6，uv 计数仍 318/318）。
- 旧 default / w2880 的 P208 是 **UNTRACKED_NOT_COMPARED**（best overlap 5/106），不是 numeric PASS、
  更不是 raw PASS；**Round 678 canonical default 的 P208 同样 `UNTRACKED_NOT_COMPARED`（best overlap 5/106、counts_equal=false）**；不能用 run8 的 317/318 代替这些 gate 的状态。
- 历史与 Round 673：Round 671 `p208cap` 只抓到 tick450 的 cloud clip（47 calls / 23 accept +
  24 reject，与 Python mirror 47/47 逐位一致）；本 run 无 hybrid、pool slot3 每次 9 f32 全写。
  Round 672 `p208cap2` 的 JS 侧拿到 tick451 94 命中（660 calls = 2×330，tick 未跳），但 Python
  handler 的 `blob_fh`/`blobs_fh` typo 让 94 条记录全部丢失（0 B）；salvage 的 `cloud_project`
  对新 grid 仍非逐位（rhw 0/312 exact）。**Round 673 `p208cap3`** 第 3 次 launch 成功（独立
  fresh-copy run，pid 19920）：tick451 **94 条** cloud clip 全落盘（2×47 batch，blob 47/47 逐字节
  相同；1,571,962 B = 94×16,723 B），入口+clip 喂 mirror **94/94 逐位一致**（46 accept / 48 reject，
  164 输出顶点）；47 grid 点、282 次顶点出现里 clipper 实读字段全逐位相同（只有不读的 +8 scratch
  z 在 6 点有两种值）→ **无 per-call 输入微差**；本 run T2 cell(6,4) 与 T1 cell(6,5) 的 R 逐位
  相同 → **本 run 没有 hybrid**。retail 最终 UV = `f32(u_pre * f32(1/rhw))` 164/164，double
  reciprocal 126/164 被排除。pool 236 slot 中 210/236 与 f32 mirror 逐位同，26 个 1-ULP 差全是
  rejected near-plane 中间 slot（x87 64-bit 中间舍入 caveat，不影响 final）。captured 入口 vs
  `cloud_project` 仍非逐位（x/y/rhw 0/47）。**结论：本 run 证据不支持 per-call 输入微差解释
  run8 hybrid，没有合法修法；run8 tri54 的 hybrid R 仍 UNKNOWN，P208 raw 仍 317/318、pending
  [P208]。** 还缺 run8 自己 hook tick450 帧的入口现场或逐指令 trace（p208cap3 是另一个 run）。

- **Round 674 `p208hyp`（无 tracked 改动、无 commit；报告 `build/recon/round674/s4_p208hyp_REPORT.md`）**：
  - **torn read（读时被并发写）不成立**：run8 的 1,223,160 B primary dump 在 present hook 的
    `onEnter` 里同步 `readByteArray`（`capture_globals_retail.py` 的 `onPresent`；目标线程回调内，
    读的期间游戏线程不会继续 → 无并发写者）；round673 的 `primary_tick451/452.bin` 是 Python
    `readmem` 异步读，但两个 dump 自身 coherent（`primary_tick452` 46/46 unique accept 逐位命中）。
  - **新发现：primary dump 的 tick 标签滞后一帧**：`primary_tick452.bin` 的 R 记录逐位 = 捕获的
    tick451 clip out（v `40b5a5ea`…），`primary_tick451.bin` 低一个 scroll step（0.0015）；捕获
    tick451 的 164 accept / 46 unique 40B 在 `primary_tick452` **46/46 逐位命中**。→ **run8 的
    “tick451 oracle”（`primary_seq3720_tick451.bin`）是 hook tick450 那一帧的绘制结果**；
    run8 的 hook-tick450 cloud batch 从未被捕获（round673 抓的是 oracle tick452 那一帧）。
    以后 arm 窗口应取 **tick450**（或按帧滞后校正）。
  - **double-write 结构存在但解释不了 hybrid**：round673 tick451 的 94 条 = 2×47 逐字节相同，
    但 `primary_tick452.bin` 的 cloud mesh 只有一份（312 v / 104 tri）→ 第二 pass 没有追加第二份
    mesh（同段重写或不画）。按 retail driver `sub_1003CAE0` 的 store 顺序（+0 16B / +16 16B /
    +32 8B 三块）枚举 T2↔T1 全部 prefix 状态与 3 块任意组合，**没有一个 == hybrid**（hybrid 是
    self-consistent clip 结果：`{y,rhw,v}`=T1、`u_pre`=T2）。
  - **1-ULP 同点变体是普通现象**：run8 v4 318 v / 86 unique 40B / 78 XY 组中 8 组有变体（16 条），
    15/16 能在 engine clean trace（z,rhw,color,u,v）找到，唯一 miss = tri54 hybrid；fresh run
    tick451（`primary_tick452`）312 条 / 85 unique / 77 组中 8 组变体（16 条），16/16 可由捕获
    accept 输出或输入解释（无 UNEXPLAINED）。
  - **结论**：没有 direct 证据支持 torn read → **不改 gate；P208 仍 317/318、pending [P208]**。
    下一步：同相位（hook tick450）轻量重抓 `sub_456C00`；写 watch 已在 Round 675 执行（见下）。

- **Round 675 `p208watch`（无 tracked 改动、无 commit；报告 `build/recon/round675/s4_p208watch_REPORT.md`）**：
  - 1 次受控 launch（pid 12708，fresh copy `retail675pwatch`，源树 before==after）；老 `auto_race.py`，
    attach tick 7，hook `nfs4.exe+0x56c00`，arm [450,450]；tick448 在 `sub_456C00` hook 回调里对
    primary p+10280（=0x8416828，tri54 R 40B）装 4×8B x86 写断点（off [8,16,24,32]），**12 hits 全
    single-step、0 error**，hitByTick `{448:3,453:3,454:6}`。
  - **写序实证**：每次完整重写 = 3 hits，PC RVA **0x3D27E / 0x3D283 / 0x3D289**（vulkana
    `sub_1003CAE0`）：`movups [ecx+eax*8+0x50]` 16B x,y,z,rhw → `movups +0x60` 16B
    color,spec,u_pre,v_pre → `movq +0x70` 8B u,v；调用栈 `_THRASH_drawtrifan@8 → sub_1003D310
    → sub_1003CAE0`。12 hits = 4 次完整重写（tick448×1、453×1、**454×2**）；**tick454 pass2 与
    pass1 逐位相同**；**写次数 = 该 tick 的 pass 数（byTick/330）**，不是固定每帧两次。
  - **失败点（诚实）**：首次异常回调里 `Thread.backtrace(ACCURATE)` + code hex 冷启花 **57 ms**
    → tick 从 448 直接跳到 453（449–452 缺失）→ **tick450 相位未观测**，`captured=0`、
    `primary_saves=[]`、`clip_calls_meta.jsonl` 0 B；未再 launch。P208 **未变**：raw 317/318，
    pending `[P208]`；gate/代码未动。

- **Round 676 `p208tick450`（无 tracked 改动、无 commit；报告 `build/recon/round676/s4_p208tick450_REPORT.md`）**：
  - 1 次受控 launch（pid 6148，fresh copy `retail676t450`，源树 before==after；menu_ready 4.599 s，老
    `auto_race.py`，attach tick 7，hook `nfs4.exe+0x56c00`，install 后立即 arm 恰好 [450,450]）。修好的
    watch：异常回调最小化（无 `Thread.backtrace`/code hex/regs）、tick400 预热（tick<448 只计数）、
    448 起记录。total single-step **843 = 780 early + 63 recorded**、**0 error**、pChanges=0；samples
    448..454 全在（wall gaps 12.6..21.0 ms）；hitByTick `{448:15,449:15,450:6,451:12,452:15}`；
    `pass_anomalies=[]`（21/21 三连完整，prefix 自洽）。
  - **tick450 写现场**：6 hits = 2 pass × 3 hit（PC **0x3D27E→0x3D283→0x3D289**，seq **19 / 66** =
    T2 cell(6,4) 的两次调用；两 pass final 40B **均为 clean T2 R 且逐位相同**）→ 本 run **无 hybrid**。
  - **tick450 clip**：94 条（meta 94 行 + blobs 1,571,962 B = 94×16,723 B）；2×47 batch **逐字节全等**；
    46 accept / 48 reject；mirror **94/94 逐位一致**（164 accept 顶点）；f32 reciprocal 164/164、
    double 108/164 被排除；clipper 实读的 x,y,rhw,color,flag,u,v 无 per-call 微差（仅不读的 +8
    scratch z 在 6 个点有两种值）；pass 数 = byTick/330 = hits/3 `{448:5,449:5,450:2,451:4,452:5}`。
  - **退化 caveat**：本 run T1(6,5) 与 T2(6,4) 的 R **y/rhw/v 全同**（仅 u_pre/u 差 1 ULP：T1
    `3c7961c7/40d7bc36` vs T2 `3c7961c6/40d7bc35`）→ run8 式「T1 的 y/rhw + T2 的 u_pre」hybrid
    在本 run 退化成与 clean T2 R 逐位相同，**本轮无法从位模式上区分它**；3 次 fresh capture
    （671/673/676）都没复现 run8 的 y/rhw 1-ULP split。**P208 仍 317/318、pending `[P208]`**，
    gate/代码未动、无合法修法。
- **Round 677 `s4-exitcheck`**：把 P208 列为最小收口第 1 项 —— `ready` 要求三个配置的每个 in-scope
  pipeline 都 numeric PASS + raw PASS；default/w2880 的 P208 仍是 `UNTRACKED_NOT_COMPARED`
  （best overlap 5/106），也要让 P208 可比并通过（或显式改变 in-scope 口径，但那会改 gate，不是当前
  状态）；run8 的 317/318 只能找到确定性修法，或明确记 UNKNOWN / oracle anomaly 并走显式决策，
  **不能静默放宽 raw 判据**。P208 本轮未变（317/318、pending `[P208]`）。
- **Round 678**：无新采集/新证据（`s4-oracleaudit` 只审 oracle-derived state，不改 gate）；run8 P208 仍 317/318、pending [P208]；canonical default / w2880 的 P208 仍 `UNTRACKED_NOT_COMPARED`（best overlap 5/106、counts_equal=false）。

## 2. 方法与口径

### 2.1 两种 oracle：dump-code oracle 与 v4 dump oracle

- **dump-code oracle（阶段 1/2 的代码验证）**：把原版函数机器码放到 Unicorn 里执行，输入取
  内存 dump 的场景；逐调用输出作为 oracle，不拿截图作信号。例：`sub_464C40` 用
  9 场景×7 dumps=63 runs 闭合，`sub_4651A0` 用 76 场景×7=532 runs 重证（见
  [FUNCTION_INVENTORY.md](FUNCTION_INVENTORY.md)）。它证明公式、顺序、常量与分支；
  每项仍按“反编译地址 → Rust 实现 → dump/journal 断言”记录。
- **阶段 4 gate 的 v4 dump oracle**：同一 run 的 tick451 retail 主顶点缓冲（VB）与 draw
  metadata（`primary_seq403_tick451.bin` / run8 `primary_seq3720_tick451.bin`），逐 pipeline
  对 engine trace `NFS4_ACTUAL_DRAW_TRACE`。**不是图像 oracle，也不是 MAE 门槛**。
- 反编译/Unicorn 给公式（如 `sub_454100`、`sub_456C00`、`sub_4584F0`、`sub_4CB1B0`、
  `sub_4CB810`、`sub_4E9A50`、`sub_509BE0`）；v4 gate 给同帧数值回归。二者互相独立，冲突时
  以内存数值为准。

### 2.2 numeric PASS 判据（`stage4_v4_gate.py::full_candidate_stats`）

每个 in-scope pipeline 的 engine 候选组与 v4 oracle：

1. 三角形按 canonical **XY 屏幕签名**配对：对每个顶点 NDC x/y 量化
   `q(v)=floor(v*400 + 0.5 + 1e-5)`（S=400；半整数边界用 +1e-5 稳定，不改变阈值）；一个三角形
   的 key 取 3 个循环旋转中最小的（**winding 保留**），整个列表是 multiset。同 key 的重合层先按
   draw-state 层签名配对（纹理宽高 + fragment flags，仅 draw metadata，不看顶点属性）；Round 665
   再把该纹理层的总顶点预算加进签名（预算不齐时退回原签名）。
2. numeric PASS 要求（全部都要过）：`matched_tris >= v4_tris`、`engine_only == 0`、
   `journal_only == 0`、`coverage_agreement >= 1.0`、`pair_bad == 0`，且 target/regression 的
   `z_abs_mean/max`、`rhw_abs_mean/max` 都在阈值内：

   | 阈值 | z_mean | z_max | rhw_mean | rhw_max |
   |---|---:|---:|---:|---:|
   | target | 0.001 | 0.01 | 0.001 | 0.0125 |
   | regression | 1e-6 | 1e-4 | 1.2e-6 | 1.2e-4 |

3. `status` / `failed_checks` 从这些字段派生（不硬编码 verdict）；`P551` 是 fullscreen
   presentation blit，不在 primary HUD buffer，记 `UNTRACKED_NOT_COMPARED`、out of scope。
   `ready=true` 需要每个 in-scope pipeline 都 present、numeric PASS 且 raw PASS。

### 2.3 raw-bit 判据

`raw_bit_all_exact_matched_vertices` 逐顶点计：**z 位相等 ∧ rhw 位相等 ∧ color u32 相等 ∧
UV 归一化差 `max(|Δu|,|Δv|) < 1e-6` ∧（spec 位相等，或该顶点 fragment flag bit3=0）**。
一个 pipeline 的 `raw_bit_exact_status=PASS` 当且仅当 rawall == matched_vertices（>0），否则
NOT_EXACT。要点：

- 它是 **“raw-all” 判据**，但 UV 是归一化且 1e-6 容差（不是 bitwise）；x/y NDC 不在此判据内，
  只在 `x_ndc_exact/y_ndc_exact` 字段单列（P537 54/102、P538 3/6 仍 raw PASS）。
- `raw_bit_pending_pipelines` = numeric PASS 但 raw NOT_EXACT 的 pipeline；不包含未比较 /
  numeric FAIL 的 pipeline。因此三张表的 `raw pending=[]` 只说明“numeric PASS 的没有 raw 残差”。
- Round 672 的 run8 v2：仅 P208 raw 317/318，其它 7 条 raw PASS；**Round 678 canonical default** /
  w2880 的 raw pending 也为空且 P207 raw PASS（3024/3024），但 P208 未比较；旧 default（v6d overlay，
  历史）的 P207 是 numeric FAIL（raw NOT_EXACT）、P208 未比较，不能读成“这两条 raw 已通过”。

### 2.4 spec 语义（bit3 clear → ignore）

- `flags` 的 **bit3（0x8）= specular enable**（SELECT_SHADE_STATE=2）。当它 clear 时该字段
  是死字段：retail 对 static track 顶点从不初始化其高 24 位（bump-arena 残留）。所以 raw-all
  在 bit3 clear 时**忽略 spec 不等**；bit3 set 时 spec 仍进入 raw 判据。
  `spec_exact` / `spec_mismatches_ignored` 仍按字段原样报告（只作参考）。
- 本 gate 的所有组 `engine_specular_enabled_vertices=0`。例（default）：P327 spec_exact 12799、
  ignored 6866；P328 5415 / 0；P447 126 / 1410；P448 24 / 60；P537 102 / 0；P538 6 / 0。
  run8：P327 12438 / 6996、P328 5262 / 0、P447 100 / 1436、P448 24 / 60、P208 315 / 3。
- 该口径是 Round 661 在 `stage4_v4_gate.py::raw_all_exact` 落地的，非本轮放宽。

### 2.5 oracle-derived state：哪些来自内存，哪些来自 v4 反推

| state | R505 / default | run8 | 来源归类 |
|---|---|---|---|
| tick451 racer `pos` + `raw_ad4`（8×0xAD4）、camera、`v6d_models` | R505 `frida_same_run` fullSnapshots seq403 tick451 + presentLog camera；models 从 raw_ad4 `+0x1DC` 4CC | run8 `frida_same_run` `seq3720` tick451 + presentLog camera；models 从 raw_ad4 `+0x1DC` | **内存 dump**（fullSnapshots / presentLog；不是 v4 反推） |
| `hud_opponents` 的 rank / grid_slot / paint_hsv | R505 raw_ad4 `+0x2A4` / `+0x1E8` / `+0xA20..` | run8 raw_ad4 同字段 | **内存 dump** |
| `hud_opponents` 的 name（8 行） | R505 v4 draw487 的 FFN640 glyph UV 反解；Round 683 同 run tick451 直读 `0x7C4D64+0x70i+4`（第三种 per-run 排列） | run8 自己 v4 draw487 glyph UV 反解 | **memory-verified**（Round 683 同 run tick451 直读；per-run 排列，不能跨 run 套用；canonical overlay 的 R505 名单仍是 v4 反推值，§2.6） |
| `hud_canvas_width`（物理屏宽 3840） | **不再需要 overlay state**：Round 683 同 run tick451 `dword_853A98=3840`（`853A9C=2160`）；Round 686 canonical overlay 已删该字段（engine 默认 3840） | 同 3840；marker 45/63 = 84/60 × 0.75 | **内存 dump / 已解**（Round 685：0.75 = THRASH driver `sub_10039380` 的 `(H/480)/(W/640)`；final size `k*H/480` 与 W 无关；`hud_canvas_width` 不是 oracle state，2880 反推已撤回） |
| `hud_map_mode=1` | default 0（R505/journal1455 heading-up，按 node heading 旋转）；Round 683 同 run tick451 直读 `0x7C3DB4`=1（同 run north-up 几何残差 2.5e-8） | run8 v4 draw477/478 几何 north-up | **memory-verified**（Round 683 同 run tick451 直读）；per-run 可变（R505=0、run8=1、Round 683 run=1）；canonical overlay 的 R505 值 0 仍是 v4 反推（§2.6） |
| `rival_primary_k`（7 个） | **已解，非 state**（Round 685 `s4-hsv`）：206 暗/亮色由 retail 整数 HSV 公式从 `racer+0x98C` paint、`+0xA28` Vh、sky `0xFFA0A0C8`（`dword_7C8B64`）算出；`raw_ad4` 里本就有 paint/Vh | 同公式 14 向量 → 28 色 exact（R505+run8） | **已解（整数 HSV 公式，非 state）**：`sub_4EDF60` RGB→HSV + `sub_4EE210` HSV→RGB（rounded 16.16 shift）；`NFS4_CAPTURED_PRIMARY_K` 仅 legacy fallback 且被忽略（log） |
| `rival_extra_parts`（7 段） | **已解，非 oracle state**（R688 `s4-extradepth688`）：`sub_50DD60` v63=0 的 part 谓词按 state 每帧算：`depth=forward·(racer.pos−camera.pos)`；`depth≤80→:OC`、`≤30→+:OH+:OD`、`car_catalog_id==1`（FF50）→`+:ODL`（仅 ≤80 块内）；`rival_car_catalog_id` 映射 FF50=1 / BMW5=6 / P911=14 / LDIA=16 / FM50=31 | 同谓词：R505 depths 12.588,26.457,40.272,54.123,67.818,81.768,96.031 → `[OC,OH,OD]`,`[OC,OH,OD,ODL]`,`[OC]`,`[OC]`,`[OC]`,`[]`,`[]`；run8 7/7 命中（FF50 i3 → `[OC,ODL]`） | **已解（state 谓词，非 oracle-derived）**：overlay `rival_extra_parts` 字段与 `NFS4_CAPTURED_RIVAL_EXTRA_PARTS` 已删；`rival_extra_part_mask_from_state(depth, car_catalog_id)` + 超集 `part_bits` 过滤；部分 v63=0 分支（`0x5F4/0x6EC/0xA14/0xA0C/0xAD0`）未建模（3 快照全 0）；`:ORB/:OLB` 见下（1-sided cull，R688 闭合） |
| `hud_best_lap_ticks` | pairfinal 5964（93.1875 s → `1:33.18`）默认路径；Round 683 同 run tick451 直读 `dword_7C4B28`=6006、`dword_72B3E4`→`0x297C0C0`（前 64 B == RECORDS.DAT[0:64]） | run8 6006（RECORDS.DAT +4，64 Hz → `1:33.84`） | **memory-verified**（Round 683 同 run tick451 直读；RECORDS.DAT +4 + 532 B/record 布局 + v4 UV 交叉验证） |
| cloud grid（default / pairfinal journal） | `NFS4MEMJ` frame1455 的 0x7C8B68 / 0x7C9354（journal 默认 grid） | — | **内存 dump**（但不是 tick451 的云状态） |
| cloud grid（R505 tick451 debug 专用） | `sky_cloud_tick451.rs` 的 312v 表 = R505 v4 draw2 的 post-clip 逐顶点位型（`NFS4_CAPTURED_CLOUD_TICK451`，历史 debug）；Round 683 同 run tick451 直读 `0x7C8B68`/`0x7C9354` 各 2028 B（pos sha `5eba223c…`、uv sha `517bb84e…`）+ `0x7C85A4/A8` scroll/tick | — | **memory-verified**（Round 683 同 run tick451：同 run primary cloud min direct v == scroll，250/250 exact-lattice 顶点色 == grid 色）；per-run RNG，不能跨 run 套用 |
| cloud grid（run8） | — | tick450 快照 0x7C8B68 / 0x7C9354 各 2028 B（pos sha `f59e0116…`、uv3 sha `d0c6be2d…`）；`scroll_v` bits `0x3f2cccfa` 与 tick451 v4 cloud min direct v 逐位相等（`NFS4_CAPTURED_CLOUD_GRID_RUN8=1`） | **内存 dump**；tick450 grid + scroll_v 与 tick451 v4 相位交叉验证 |

结论（Round 688 更新）：**oracle-derived state 清单已空，全部 7 组解决**：`hud_canvas_width` 不再是 state（物理屏宽 3840，R683 同 run tick451 直读；R686 canonical overlay 已删字段；marker 0.75 = driver scale，final 与 W 无关）；`rival_primary_k` 已由整数 HSV 公式解掉（非 state，paint/Vh 是 raw_ad4 内存输入）；`rival_extra_parts` 已由 R688 depth+catalog_id 谓词按 state 每帧算出（`rival_extra_part_mask_from_state`；overlay/env 字段已删）；`hud_opponents.name`、`hud_map_mode`、`hud_best_lap_ticks`、cloud grid 为 **memory-verified**（Round 683 同 run tick451 直读，per-run 值，不可跨 run 套用）。所以 Round 688 canonical default 的 7/7 raw PASS 不再含任何 oracle-derived state 成分；per-run 值需按 run 读内存。Round 678 `s4-oracleaudit` 的 0/7 是 Round 683 内存读回填前的历史口径；§2.6。

- Round 674 `p208hyp` 的 **frame-lag caveat**：primary dump 的 tick 标签比内容晚一 tick —
  `primary_tick452.bin` 逐位 = 捕获 tick451 → **run8 的 `primary_seq3720_tick451.bin` 是 hook
  tick450 帧的绘制结果**；上表“tick450 快照 / tick451 v4”的 cloud 相位与之一致。以后把 hook
  捕获与 oracle 对齐时 arm 窗口取 **tick450**，或在比较时考虑这一帧滞后。

- Round 675 `p208watch` **动态确认 store 顺序**：`sub_1003CAE0` 每个 330-call pass 对 40B 记录写
  一次 3 chunks（RVA 0x3D27E/0x3D283/0x3D289 → +0x50 16B x,y,z,rhw、+0x60 16B color,spec,u_pre,
  v_pre、+0x70 8B u,v）；tick454 的 660 calls → 2 次完整重写且逐位相同。prefix 半写状态存在
  （chunk1 后 chunk2 前），但不是 run8 的 hybrid。
- Round 676 `p208tick450` **在 tick450 arm 并量到**：94 条 cloud clip（2×47 逐字节相同、mirror
  94/94、46 accept/48 reject）与 6 个写 hit（2 pass × 3 hit、PC 0x3D27E/0x3D283/0x3D289、seq
  19/66），两 pass final 40B 均为 clean T2 R；`sub_456C00` 实读输入无 per-call 微差；本 run
  T1/T2 y/rhw/v 全同 → 无 hybrid。primary_tick450..452.bin 的 tick 标签有竞态（分别等于 tick449/
  451/452 的 watch final），本轮不加判据，只用同步的 hw_hit mem。

### 2.6 Round 678 `s4-oracleaudit`：oracle-derived state 逐项复核

`build/recon/round678/s4_oracleaudit_REPORT.md`（只读，无 tracked 改动/无 commit；`verify_oracleaudit.py` **69 checks PASS**）按“**同 run、同 tick（或已证等价的一帧前快照）直接内存证据**”的口径复核 §2.5 的 7 组：

| # | state | 当前来源（v4?） | 同 run 内存? | 结论 / 最小读点 |
|---|---|---|---|---|
| 1 | `hud_canvas_width`（物理屏宽 3840） | **已解，不再是 state**：Round 683 同 run tick451 `dword_853A98=3840`（+`853A9C=2160`）；Round 685 0.75 = THRASH driver `sub_10039380` 的 `(H/480)/(W/640)`；Round 686 canonical overlay 删掉该字段（engine 默认 3840） | **是**（Round 683 同 run tick451 直读 853A98；0.75 为 driver 侧后变换） | **已解，非 oracle state**：`sub_4DDF90` 读 3840 → 84/60，driver `sub_1003B640` 再 ×0.75 → 45/63；final size `k*H/480` 与 W 无关；原 “2880 逻辑画布” 反推撤回（Round 684/685 更正） |
| 2 | `hud_opponents.name`（8 行） | Round 683 同 run tick451 直读 `0x7C4D64+0x70i+4`（i=0..7）；canonical overlay 的 R505 名单来自 v4 draw487 FFN640 glyph UV（该 run 的名单不同） | **是**（Round 683 同 run tick451） | **memory-verified**：`*(racer+0x218)` = `0x7C4D64+0x70i`；per-run 排列（R505、run8、Round 683 三次不同），不能跨 run 套用 |
| 3 | `rival_primary_k`（7 个） | **已解，非 state**（Round 685 `s4-hsv`）：整数 HSV 公式（`sub_4EDF60` RGB→HSV；`sub_4EE210` HSV→RGB rounded 16.16）+ 内存输入 `racer+0x98C` paint / `+0xA28` Vh / sky `0xFFA0A0C8` | **是**（paint/Vh 在 raw_ad4 里；14 向量 → 28 色 exact） | **已解（非 state）**：`NFS4_CAPTURED_PRIMARY_K` 仅 legacy fallback，默认被忽略（log `... (NFS4_CAPTURED_PRIMARY_K ignored)`） |
| 4 | `hud_map_mode=1` | run8 v4 draw477/478 几何；Round 683 同 run tick451 直读 `0x7C3DB4`=1 | **是**（Round 683 同 run tick451） | **memory-verified**：HUD slot0 `0x7C3D68+0x4C=0x7C3DB4`；per-run 可变（R505=0、run8=1、Round 683 run=1）；同 run north-up 几何残差 2.5e-8 |
| 5 | `rival_extra_parts`（7 段） | **已解，非 oracle state**（R688 `s4-extradepth688`）：`sub_50DD60` v63=0 的 `:OC/:OH/:OD/:ODL` 谓词由 state 每帧计算（`depth=forward·(racer.pos−camera.pos)`；≤80→:OC、≤30→+:OH+:OD、`car_catalog_id==1`→+:ODL）；overlay/env 字段已删 | **是**（同 tick camera pos/forward + racer pos + `car_catalog_id` 在捕获 state 里；R505/run8 7 rival mask 全复现） | **已解（state 谓词，非 oracle state）**：`rival_extra_part_mask_from_state`；`NFS4_RIVAL_PART_DEBUG=1` 实跑 masks canon `0x07,0x0f,0x01,0x01,0x01,0,0` / run8 `0x07,0x07,0x01,0x09,0x01,0,0`；`:ORB/:OLB` 由既有 facing cull 剔除（R688 s4-orb688） |
| 6 | `hud_best_lap_ticks=6006` | **RECORDS.DAT +4** + layout；Round 683 同 run tick451 直读 `dword_7C4B28`=6006、`dword_72B3E4`→`0x297C0C0`（前 64 B == RECORDS.DAT[0:64]） | **是**（Round 683 同 run tick451） | **memory-verified**：同 run 读 `dword_7C4B28`；v4 UV 文本只作交叉验证；64 Hz → `1:33.84` |
| 7 | tick451 cloud grid | Round 683 同 run tick451 直读 `0x7C8B68` / `0x7C9354` 各 2028 B（pos sha `5eba223c…`、uv sha `517bb84e…`）+ `0x7C85A4/A8` scroll/tick；R505 的 v4 312v 表仅历史 debug | **是**（Round 683 同 run tick451） | **memory-verified**：同 run primary tick451 cloud min direct v == scroll；250/250 exact-lattice 顶点色 == grid 色；per-run RNG，不能跨 run 套用 |

- 已经是内存来源、不在 7 组里的项：tick451 racer `pos`+`raw_ad4`（8×0xAD4）、camera、`v6d_models`（raw_ad4 +0x1DC）、`hud_opponents` 的 rank/grid_slot/paint_hsv（raw_ad4 +0x2A4/+0x1E8/+0xA20）、run8 cloud grid（tick450 同 run 快照）。
- **Round 686 结论（历史）**：7 组里 2 组已解/不再是 state（`hud_canvas_width` 物理 3840；`rival_primary_k` 改为整数 HSV 公式）、4 组在 Round 683 同 run tick451 有直接内存读点（memory-verified：`hud_opponents.name`、`hud_map_mode`、`hud_best_lap_ticks`、cloud grid）、当时仅 `rival_extra_parts` 仍 UNKNOWN。
- **Round 684 更正（`hud_canvas_width` 的读点/语义）**：上表第 1 行的读点 `dword_853A98` 只给**物理/目标屏宽 3840**，不是 HUD 逻辑宽 2880。2880 是 retail 派生量：`sub_10029A90`/`sub_100299E0` 的 4:3 fit `w=4H/3=2880`（视口 `(480,0,2880,2160)`，`sub_10029DA0`），以及 `sub_10004F30` reflow `scale=H*4/(W*3)=0.75` 写 `flt_7CB088=W/640*0.75=4.5=2880/640` / `flt_7CB084=27` / FONT_UNITS / 字体表。**pairfinal 内存 `flt_7CB088=4.5` 就是 HUD 逻辑宽 2880 的内存体现**；`dword_853A98=3840` 与它不矛盾（物理屏宽 vs HUD 逻辑画布宽）。`hud_canvas_width=2880` 的 v4 反推仍成立为“逻辑画布宽”，但仍非直接内存读点；marker quad 的两轴 ×0.75 乘子未找到（`sub_4DDF90` 只读 853A98 写 81A5xx=84/60；reflow 不写 81A5xx；4:3 视口/`sub_10028D50` vertex-fit 只压 NDC x）→ 该乘子仍 UNKNOWN。详见 `docs/STAGE5_FINAL.md` §7 “Round 684 更正” 与 `build/recon/round684/s4_factor075_684_REPORT.md`（`verify_factor075_684.py` 18/18）。

- **Round 685 更正（0.75 乘子已找到 = retail THRASH driver `sub_10039380`）**：上表第 1 行中“marker 的 ×0.75 = 2880/3840 逻辑画布宽 / 未找到” 撤回。`sub_4DDF90` 仍读 `dword_853A98=3840` → 84/60；`sub_4DBB70` 入参也是 84/60。retail `vulkana.dll sub_10039380` 在 `a6==0x4D155F`（`sub_4D12C0` 的 `_THRASH_drawquad@16` 返回地址）路径、32×32 纹理（slot217）且中心在当前帧 `sub_10038820` rect 内时返回 `*a6 = (H/480)/(W/640) = 4.5/6.0 = 0.75`（`0x10039c6a`/`0x10039c70`），`sub_1003B640` （`0x1003ba15..0x1003ba48`）对每个顶点 `x=(x-cx)*s+cx`、`y=(y-cy)*s+cy` → 84/60→63/45（两轴、绕中心）。`journal1455` 是游戏侧调用参数（60/84），tick451 v4 buffer 是 driver 变换后（45/63），两层不矛盾。引擎已加 `marker_driver_scale(W)=4H/(3W)` 并对 marker 生成使用（final size = k*H/480，与 W 无关；`hud_canvas_width` 语义回到物理 W=3840，canonical overlay 的 2880 原样保留）；canonical default gate 重跑 P207 仍 PASS（hud_main 868/868、composite 1008/1008）。见 `docs/STAGE5_FINAL.md` §7 “Round 685 更正” / `build/recon/round685/s4_marker075_REPORT.md`。

- **Round 683 内存读回填**：同 run tick451 直读把 `hud_opponents.name`（`0x7C4D64+0x70i+4`）、`hud_map_mode`（`0x7C3DB4`=1）、`hud_best_lap_ticks`（`dword_7C4B28`=6006）、cloud grid（`0x7C8B68`/`0x7C9354` 各 2028 B + scroll）变为 memory-verified；`rival_primary_k`/`rival_extra_parts` 当时仍 UNKNOWN（K 由 Round 685 公式解掉）。证据 `build/recon/round683/s4_oraclemem683_REPORT.md`（58/58 checks）、`docs/STAGE5_FINAL.md` §7 Round 683。
- **Round 686 更正（canonical overlay 去掉 `hud_canvas_width`；oracle list）**：`docs/data/round678_tick451_canonical_overlay.json` 删除 `hud_canvas_width`（50,088→50,060 B，CRLF sha256 `e95c74e3…`→`da1d1b05…`）；default gate 重跑仍 **numeric+raw PASS 7、pending [P208]、ready=false**；P207 composite 1008/1008、hud_main 868/868、raw 3024/3024。与 R678 gate 只差 `/inputs/trace` + per-process pipeline hash（trace 除 1280 个 8-byte hash word 外逐字节相同）。`hud_canvas_width` 不再写入 overlay（engine 默认物理宽 3840）。证据 `build/recon/round686/s4_overlayclean686_REPORT.md`、`docs/data/round678_canonical_default_gate_manifest.json`（`round686_update`）。

- **Round 688 闭合（`rival_extra_parts` → state 谓词；oracle-derived list 为空）**：`rival_extra_parts` = `sub_50DD60` v63=0 的 part 选择谓词，每帧由 `camera.retail_basis()[2]·(centre−camera.position)` + `car_catalog_id` 计算（`rival_extra_part_mask_from_state`：depth≤80→:OC、≤30→+:OH+:OD、`car_catalog_id==1`（FF50）→+:ODL）；overlay `rival_extra_parts` 与 `NFS4_CAPTURED_RIVAL_EXTRA_PARTS` 已删，`build_rival_mesh` 一次建超集 + 逐顶点 `part_bits`，主/206/clipped dump 按 active mask 过滤。R505/run8 gates 不变（canonical numeric+raw PASS 7、pending [P208]；run8 numeric 8/8、raw pending [P208]；6-tick 6/6）；`cargo test -p nfs4-engine --lib` 268 passed；`s4_extradepth688_finalgate.json` 61/61。`:ORB/:OLB` 的 4 个 tri 因 FCE flags 0x11 → 1-sided + tick451 屏幕有符号面积 E>0 被 `sub_4F0A70` 剔除（`s4-orb688` 67/67 checks；现有 `rival_triangle_kept` 正确，不改 engine）。证据 `build/recon/round688/s4_extradepth688_REPORT.md`、`s4_orb688_REPORT.md`。**oracle-derived state 清单至此清空（7/7 解决）**；只剩 per-run memory-verified 值与 P208。

## 3. 已对齐算法清单（简表）

“已对齐”指公式/顺序与 dump 数值或代码 oracle 对上，**不表示 state 已全内存化**。

| 算法 / 链 | 原版锚点 | 引擎实现与当前证据 |
|---|---|---|
| 深度律 depth law | `sub_456C00`（`z = flt_5B0830*(1-rhw)+flt_5B0834`）、`sub_511120` 写 0.8f/0.2f、`sub_4584F0` 对最终 rhw 重施 | `projection.rs::retail_depth_from_rhw` + `Rvx::from_clip` 默认 `f32(0.8f*(1-rhw)+0.2f)`（先乘后加）；Round 653 用 22,356 个 scene 顶点证明默认式逐位（旧 `1-0.8*rhw` 4,535 个 bit 不同）；Round 656 在 clip 终点按最终 rhw 重算。当前 z_exact = matched 全数（P327 19665 等） |
| view affine（world→camera→screen） | `sub_454100`（`sub_437770` 静态 track 直接调用）；`M = basis^T`、`t = f32(-dot64(position, basis_i))`、x87 double 累加 + 一次 f32 store、`rhw=1/z`、screen x/y 两次 f32 | `projection.rs` 的 retail view/camera-space tail（`retail_view_affine_enabled`、`retail_shadow_camera_space` 等）；Round 657 起静态 track、Round 658 起 rival（`sub_4F0E00/sub_4F1120→sub_454100`）都走这条；P327/P328 的 rhw/z 最终全 exact |
| screen clipper | `sub_4584F0`（记录 flags word & 0x20 的路径）与 `sub_456C00`（clip byte 非 0 路径）；`sub_454E60` 把 quad 拆两个 tri 调 456C00；456C00 有 9 个 f32 中间量、只用 rhw 做 near 面、尾部 `z=0.2+0.8*(1-rhw)`、`u=uh/rhw`、spec=0 | `scene.rs::clip_rvx_triangle_retail_screen`（屏幕空间 `t`，`a-(a-b)*t`，边界精确设到边界）；Round 671 sky 的 clipped endpoints 用它；Round 671 在 tick450 cloud clip 上 47/47 逐位一致。Round 658 也逐位模拟过 456C00，证实它不是 P327 residual 的单因（pre-clip 输入为主） |
| sector / LOD / layer | `sub_435280` bbox gate；`437770` 的两视图 sector distance+LOD；`sub_434690` layer call；FRD `nbdData`（block header +180，{i16 block,i16 lod}） | `sector.rs::block_bbox_gate` + `SectorView`（view0 main 半径500/LOD500、view1 mirror 半径100/LOD 40/80 且强制 LOD0）；tick451：view0 PASS `{0..7,133,134,135}`、view1 `{130..133}`、14/14 layer mask 复算；`Engine::compute_default_sector_rule` 只在 runtime state 等于已验证 tick451 fixture 时启用 |
| rival main pass | `sub_50DD60→sub_4F0E00/sub_4F1120→sub_454100`；`a3 = FCE partCoords[part]`、a5/a7/a8 变换、`C=a5*a7`（x87 元素序）、`sub_454100` 收尾；high-LOD part priority 后 FCE index 升序 | `lib.rs` rival main（`retail_runtime_layers.rs`）与 `projection.rs` 的 rival tail；Round 658 rival_main rhw/z 10800/10800，后续 color/uv 处理后 P327/P328 raw 全 PASS；`sub_50DD60` 才是主 pass 避免用 `sub_461950` 误链 |
| rival 206 / 车牌 / tint | 206 dark pass、FCE `:OLB` 等 extra part 的投影/顺序；206 UV 的法线矩阵 `(racer basis * sub_4F02B0(camera − racer))^T` | `rival_206_live_normal_matrix` / `rival_206_uv_from_matrix`（`NFS4_RIVAL_206_LIVE_UV=0` 可回退静态矩阵）；206 pass 与 main 共用同一 FCE 三角形/顶点位置；`rival_primary_k` 重标定暗色；高 LOD part priority + FCE index 排序；extra parts 由 R688 depth 谓词 state 决定（`rival_extra_part_mask_from_state`；overlay 字段已删）。**P328 raw PASS；Round 685 起 206 颜色 = 整数 HSV 公式（paint+0x98C / Vh+0xA28；与 K 无关，K 仅 legacy fallback）** |
| 阴影条带 / 车影框（P447） | `sub_5099C0→sub_54BB90→sub_4E9A50`（中途 `tmp[1]=0`）→ `+0.075`；`sub_509BE0` 内联 view transform 两段 f32 舍入；FCE shadow box half_width @+0x4c / half_length @+0x54 | `retail_markings.rs::shadow_mat_vec/t_vec`、`RetailView::retail_shadow_camera_space`、`install_retail_shadows`；tile `2*half_width*|right_xz|+0.2` / `2*half_length*|forward_xz|+0.2`（Round 672，`shadow_strip_tile_u/v`）。P447 全 1536/1536 raw PASS（三 image 66+981+489），default 与 run8 都过；uv max 3.576e-7 / 2.384e-7 |
| sky / cloud（P207 sky、P208 cloud） | `sub_4CB1B0`（lower top row 用第一次 `sub_4CA930` 后的 adjusted rows 重算 `v79/v78`）→ `sub_4CB810` pano（−80/330 rows、`flt_7C8B20=1.0`、0.01 inset、`[out2,out3,out1[i+1],out1[i]]`、tex `(i+band)%8`）；strip clip 走 `sub_456C00` 算术 | `sky.rs`；Round 671 后 sky 396/396 raw（uv max 0），P207 的 sky 132/132、hud_main 2604（w2880/run8）均 PASS；P208 run8 cloud 106/106 numeric PASS。**caveat：`dword_7C84A4 != 0` pano 高半区支路未实现** |
| HUD（main / minimap / text / time） | retail HUD main 路径（atlas/font/marker 来自 journal `pairfinal_phase1/journal/textures`）；FFN640 glyph（补 4/5/6/7/9）；`sub_4CFBE0` time slot；`sub_4D5100` ticks→秒；minimap 线宽 `_THRASH_drawlinemesh` 半径 `H/480`（2160→9 px）；`hud_canvas_width` 为物理 W（默认 3840；Round 686 canonical overlay 不再带该字段）；marker driver scale 0.75；Round 686 canonical default 同 868/868 | `hud_time_row_draw` + `hud_best_lap_ticks` overlay 6006 → `1:33.84`；minimap 线宽 5→9 px（commit `b59e57ca`，内存推导）；w2880 P207 hud_main 868/868（2604 raw）。**旧 default 3840 下 P207 仍 816/868；Round 685/686 的 3840 + driver scale 0.75 也给 868/868；R678/R686 canonical default 的名单是 overlay state（name 见 §2.5）** |
| 倒计时灯 / 其余 PASS 组 | start-light panel（P537）、go glow（P538）、P448 等；render pass 130 overlay、专门 blend state | P537 34/102、P538 2/6、P448 28/84；numeric+raw 全 exact；P537/P538 的 x/y NDC 有 54/102、3/6 的表示差（不计 raw） |

## 4. 多 tick 多帧证据（Round 666 原始 + Round 673 s4-multi673 重验；Round 674–679 未重跑）

Round 666 `s4-multi666`（base `6c1d9296`，**早于 minimapw / textorder 合并**）用同一 R505 capture 的
6 个 tick 的 v4 buffer 跑了 6 次 gate（960×540，默认 HUD width 3840，无 `hud_canvas_width` 字段；
per-tick overlay 从 R505 raw_ad4 重建；只有 tick451 有 RenderDoc meta，其余 5 个 tick 沿用
tick451 的 draw list）：

| tick | seq | P327 numeric/raw | P327 matched tris（v） | P328 numeric/raw | P328 matched tris（v） |
|---:|---:|---|---:|---|---:|
| 451 | 403 | PASS / PASS | 6555/6555（19665/19665） | PASS / PASS | 1805/1805（5415/5415） |
| 453 | 404 | PASS / PASS | 6555/6555（19665/19665） | PASS / PASS | 1805/1805（5415/5415） |
| 459 | 405 | PASS / PASS | 6555/6555（19665/19665） | PASS / PASS | 1805/1805（5415/5415） |
| 460 | 406 | PASS / PASS | 6555/6555（19665/19665） | PASS / PASS | 1805/1805（5415/5415） |
| 461 | 407 | PASS / PASS | 6555/6555（19665/19665） | PASS / PASS | 1805/1805（5415/5415） |
| 462 | 408 | PASS / PASS | 6555/6555（19665/19665） | PASS / PASS | 1805/1805（5415/5415） |

- 6/6 tick：P327/P328 的 z/rhw/color/uv/raw 全 exact、`failed_checks=[]`、`z_abs_max =
  rhw_abs_max = 0`；P537/P538 也是 6/6 numeric+raw PASS；P448 6/6 PASS。
- 当时其它状态（**历史，不是当前 gate 数字**）：P447 numeric PASS / raw **343/1536** NOT_EXACT
  （z 1392、rhw 346、uv 1481）；P207 default HUD-main subset **518/868**（w2880 补测
  534/868）；P208 NOT_COMPARED；pending [P207,P208]；raw pending [P447]。报告原文还记录了
  当时 `overall=stage4_v4_gate PARTIAL_NOT_READY`。
- 工件仍在：`build/recon/round666/s4_frames/s4_multi666_results.json`（含每 tick 的 trace /
  v4 buffer sha、state、top/P327/P328/P207/P447 字段）、`gate_tick*.json`、`s4_multi666_REPORT.md`。
- **Round 673 `s4-multi673` 重验（已完成）**：base `2bd16c1a`，同一 6 tick / 同 R505 capture
  输入、960×540、truedefault 默认 3840，无 tracked 代码改动。结果 **PASS / 无回归**：
  P327/P328 6/6 numeric+raw PASS（所有 gate 指标与 Round 666 的 6 tick 逐字段相同）；
  **P447 raw 343/1536 → 1536/1536 PASS**（z/rhw/color/uv 全 1536），P448/P537/P538 6/6 PASS；
  default P207 仍 numeric FAIL（hud_main 816/868、composite 956/1008）、P208 NOT_COMPARED、
  pending [P207,P208]、raw pending []、ready=false。tick451 全部 scored pipeline 指标与
  Round 672 lead default 逐字段相同，归一化 engine trace 10 group / 30150 vertices 逐顶点 0 diff。
  报告 `build/recon/round673/s4_multi673_REPORT.md`，机读
  `build/recon/round673/s4_frames/s4_multi673_results.json`（均 gitignored，无 commit）。
  本稿已纳入该报告。Round 667–679 没有再跑 6-tick；Round 678 只重跑 tick451 canonical default 单 tick gate。

## 5. 画面级 present（report-only，不是阶段 4 验收）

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
> （仍 R686 0.247662117 / 53.018380 / 40.629711 / 41.529386）。R713 只报 `cargo build -p nfs4` 通过；
> R710–R715 未跑 workspace test，R716 未跑 cargo。完整记录：[TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)
> （Round 716）。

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
> 逐项相同（只 inputs 路径 + pipeline hash 不同）；present 不参与 gate、无 MAE 门槛、未用 oracle
> 调参；未重跑 (A) 与参考图（仍 R686 0.247662117 / 53.018380 / 40.629711 / 41.529386）。
> 工件：`r703_anim_4k.png`（`30ac4e55…`）、`r703_anim_gate.json`（`e92fae58…`）、
> `r703_anim_4k_trace.bin`（`f2c819d7…`）、`r703_anim_gate_trace.bin`（`0f9a1b4d…`）、
> `build/recon/round704/s5_docs703_stats.json`（`aa565e8b…`，只读统计，22/22 checks）。
> 完整记录：[TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)（Round 703）。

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
> contract_checks 11/11）及 run log/state；R698 `s4_residue698_*`、R697 `s4_paletteidx697_*`、
> R696 `s4_carresidue_*` 与修前 `canonB_*` 保留为历史。
> **数据级 gate 不变**：同 HEAD `draworder700_final_gate.json` 仍 numeric+raw PASS **7/7**
> （P207,P327,P328,P447,P448,P537,P538）、pending **[P208]**、raw pending `[]`、`ready=false` /
> `PARTIAL_NOT_READY`；**canonical gate 7/7 unchanged**（top-level 与 R698 同；matched tris/verts/
> color/raw exact 逐项相同；`engine_draws` P327 248→331、P447 3→163 来自每 block texture / per-row
> 标线拆 batch；layer tiebreak changed pairs→0）。present 数字不参与 gate、**不设 MAE 门槛**、
> 未用 oracle 调参；(A) 与参考图仍是 R686 数字（0.247662117 / 53.018380 / 40.629711 / 41.529386）。
> 完整记录：[TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)（Round 700）。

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
> 合入 `a6999e01`；base `60ea865c`）。canonical overlay（`docs/data/round678_tick451_canonical_overlay.json`，
> sha256 `da1d1b05…`）+ `configs/state_bridge_grid.yaml` 的 4K engine PNG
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
> sampler/mip/MSAA 同，**UNKNOWN 未归因**。R697 0.721166651 / 38.472363 dB / 774,214 px /
> 9.334177 % / max 106、R696 0.723110653 / 38.411313 dB / 774,848 px / 9.341821 % / max 119、
> 修前 canonical 0.795548603 / 37.391125 dB / 809,939 px / 9.764890 % / max 206 与 R686 v6d
> 1.024205769 保留为历史对照。工件：`build/recon/round698/s4_residue698_final_result.json`
> （`d7740925…`）、`s4_residue698_final_gate.json`（`ea26fba7…`）、`s4_residue698_final_4k_trace.bin`
> （`7c786c95…`）、`s4_residue698_final_gate_trace.bin`（`1bff4f27…`）、
> `s5_docs698_stats.json`（`aa7def61…`，只读统计，contract_checks 7/7）及 run log/state；
> R697 `s4_paletteidx697_*`、R696 `s4_carresidue_*` 与修前 `canonB_*` 保留为历史。
> **数据级 gate 不变**：同 HEAD `s4_residue698_final_gate.json` 仍 numeric+raw PASS **7/7**
> （P207,P327,P328,P447,P448,P537,P538）、pending **[P208]**、raw pending `[]`、`ready=false` /
> `PARTIAL_NOT_READY`；**canonical gate 7/7 unchanged**。present 数字不参与 gate、**不设 MAE 门槛**、
> 未用 oracle 调参；(A) 与参考图仍是 R686 数字（0.247662117 / 53.018380 / 40.629711 / 41.529386）。
> 完整记录：[TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)（Round 698）。

> **Round 697 更新（历史）—— s4 palette-idx split fix 后 present (B) 基准（report-only，不是 PASS）**：
> 修 rival livery 的 C12/mask 选择：retail 有**两个** index——`sub_4EF920` 经 `sub_4EF310` 的
> **nearest-paint palette idx** 取 C10/C11 + paint entry alpha；`sub_508610` → `sub_40A500`
> 用 **`RacerInfo+0x6C` driver id**（`0x5ABC80` 16 行 driver 表的行号，name→driver id）
> 改写 C12 行 + livery mask。R696 把 `RacerInfo+0x6C` 近似成 `choose_palette_index(HSV)`。
> fix 只在 C12/mask 换为 name→driver id（overlay `hud_opponents` → `driver_index_for_name()`；
> R505 tick451 rival `[Ace,Scream,Gotcha,Bully,Sleepy,Bogey,Wild 1]` → `[0,1,2,3,4,5,6]`），
> C10/C11/alpha 仍 nearest-paint；无 overlay/名字回退 R696。R697 roster：`RacerInfo=0x7C4D64+0x70*i`，
> name→`+0x6C` 固定（River 0 / Ace 0 / Scream 1 / Gotcha 2 / Bully 3 / Sleepy 4 / Bogey 5 /
> Wild 1 6）；R697 fresh 8/8、R683 7/7、pairfinal 8/8、R505 反推一致；`+0x28` paint 不按 name
> 固定（per-run）。新单测 2 个；`cargo test -p nfs4-engine --lib` **274 passed**。HEAD
> `a1fab08d`（fix commit `d59b8437` → 合入 `a1fab08d`；base `772936fe`），canonical overlay
> （`docs/data/round678_tick451_canonical_overlay.json`，sha256 `da1d1b05…`，含 `hud_opponents`
> 8 行）+ `configs/state_bridge_grid.yaml` 的 4K engine PNG
> `build/recon/round697/s4_paletteidx697_final_4k.png`（sha256 `363f4f1e…`）对 tick451 retail
> `same_run_4k.png`（sha256 `5a48141e…`）：RGB MAE **0.721166651**、PSNR **38.472363 dB**、
> max **106**、diff **774,214 px / 9.334177 %**；RGBA MAE 0.540874988、alpha-only diff 0。
> band/HUD 复核（share 按新总误差和 17,944,934 重算）：y240–480 **64.263 %**、y480–720
> **34.837 %**（云带）、y960–1200 **0.173 %**（R696 0.441 %、修前 9.504 %）、其余各带合计
> 0.726 %；HUD 框（y1680–2160 x0–480）MAE **0.001509** / share **0.0058 %**。**残余**：
> band y960–1200 还有 18,381 diff px（带内 1.994 %）、mean 0.011253、>16 102、>64 7；
> R696 新出现的 349 个 >16（BMW5 后窗 325、FF50 24）全部清零；剩余 102/7 是 pre-R696 旧残差的
> 严格子集，bbox x1827..2150 y962..1064，topmost P327 78 / P447 24（>64：P327 7），
> **非 palette idx、未归因**。修前 canonical 旧值 0.795548603 / 37.391125 dB / 809,939 px /
> 9.764890 % / max 206 与 R696 0.723110653 / 38.411313 dB / 774,848 px / 9.341821 % / max 119、
> R686 v6d 1.024205769 保留为历史对照。工件：`build/recon/round697/s4_paletteidx697_final_result.json`
> （`c8e6741c…`）、`s4_paletteidx697_final_gate.json`（`204c814d…`）、`s4_paletteidx697_final_4k_trace.bin`
> （`80b046c4…`）、`s5_docs697_stats.json`（`f0d3b1e1…`，只读统计，contract_checks 7/7）及 run log/state；
> R696 `s4_carresidue_*` 与修前 `canonB_*` 保留为历史。
> **数据级 gate 不变**：同 HEAD `s4_paletteidx697_final_gate.json` 仍 numeric+raw PASS **7/7**
> （P207,P327,P328,P447,P448,P537,P538）、pending **[P208]**、raw pending `[]`、`ready=false` /
> `PARTIAL_NOT_READY`；**canonical gate 7/7 unchanged**。present 数字不参与 gate、**不设 MAE 门槛**、
> 未用 oracle 调参；(A) 与参考图仍是 R686 数字（0.247662117 / 53.018380 / 40.629711 / 41.529386）。
> 完整记录：[TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)（Round 697）。

> **Round 696 更新（历史）—— canonical overlay + s4 rival-livery HSV fix 后 present (B) 基准（report-only，不是 PASS）**：
> s4-carresidue 修复了 rival livery 256×256 漆面纹理错误使用 pairfinal 静态 per-slot 表的问题
> （R505 tick451 per-run racer 顺序/HSV 不同）。fix 用 R505 overlay `raw_ad4` 的 per-racer paint HSV
> （+0xA20/+0xA24/+0xA28）→ `tint_rival_texture_hsv`（`crates/nfs4-engine/src/retail_car_tint.rs`；
> spawn `crates/nfs4-engine/src/lib.rs`；raw_ad4 解析 `crates/nfs4/src/main.rs`），C12/mask 查原
> `nfs4.exe` .data `0x5ABC40/60/98/9C` 表；新单测
> `retail_car_tint::tests::livery_tables_are_indexed_by_palette_entry_and_match_pairfinal`；
> `cargo test -p nfs4-engine --lib` **272 passed**。HEAD `920309bb`（fix worktree commit `1752b412`
> → 合入 `920309bb`；base `d734d7bf`），canonical overlay（`docs/data/round678_tick451_canonical_overlay.json`，
> sha256 `da1d1b05…`，含 `hud_opponents` 8 行）+ `configs/state_bridge_grid.yaml` 的 4K engine PNG
> `build/recon/round696/present_engine_4k_truedefault_canonical_s4fix.png`（sha256 `a2ae0068…`）对
> tick451 retail `same_run_4k.png`（sha256 `5a48141e…`）：RGB MAE **0.723110653**、PSNR **38.411313 dB**、
> max **119**、diff **774,848 px / 9.341821 %**；RGBA MAE 0.542332990、alpha-only diff 0。band/HUD 复核
> （share 按新总误差和重算）：y240–480 **64.09 %**、y480–720 **34.74 %**（云带）、y960–1200
> **0.441 %**（修前 9.504 %）、其余各带合计 <1 %；HUD 框（y1680–2160 x0–480）MAE **0.001509** /
> share **0.0058 %**。**残余**：band y960–1200 还有 18,976 diff px（带内 2.059 %）、>16 455、>64 233；
> 其中 349 个 >16 px 是新出现的（BMW5 后窗带 325、FF50 24），因 C12/mask 仍由
> `choose_palette_index(捕获 HSV)` 反推 palette idx，而非 retail `RacerInfo+0x6C`
> （`*(*(racer+0x218)+0x6C)`）；待同 run 采 `RacerInfo+0x28`（car_paint_color）与 `+0x6C` 闭合。
> 修前 canonical 旧值 0.795548603 / 37.391125 dB / 809,939 px / 9.764890 % / max 206（和 R686 v6d
> 1.024205769 / 31.335919 dB / 839,740 px / 10.124180 %、HUD share 22.32 %）保留为历史对照：canonical
> overlay 的 `hud_opponents` 8 行使两张 engine PNG 的 29,804 个变动 px 全落在 x<480 的左 HUD 列
> （HUD 绝对误差和 5,688,423→1,043；y240–1200 场景带在旧/新 engine 之间 0 变化）。工件：
> `build/recon/round696/canonB_s4fix_stats.json`（sha256 `694e8f61…`，只读统计；contract_checks 6/6
> 复现修前 `canonB_compare.json` / `canonB_bands.json`）、`s4_carresidue_result.json`（`72b13082…`）、
> `s4_carresidue_gate.json`（`70b138a6…`）、`s4_carresidue_4k_trace.bin`（`cd86ea8a…`）及 4K run log/state；
> 修前 compare JSON `canonB_compare.json`（`diagnostic_only=true`、`stage4_report_eligible=false`，
> sha256 `0ff017bc…`）、对比图 `present_engine_4k_truedefault_canonical_vs_oracle.png`（3200×1050，
> 1,194,289 B，sha256 `579f94f8…`，标题为旧数字，不 commit）保留为历史。
> **数据级 gate 不变**：同 HEAD `s4_carresidue_gate.json` 仍 numeric+raw PASS **7/7**
> （P207,P327,P328,P447,P448,P537,P538）、pending **[P208]**、raw pending `[]`、`ready=false` /
> `PARTIAL_NOT_READY`；**canonical gate 7/7 unchanged**。present 数字不参与 gate、**不设 MAE 门槛**、
> 未用 oracle 调参；(A) 与参考图仍是 R686 数字（0.247662117 / 53.018380 / 40.629711 / 41.529386）。
> 完整记录：[TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)（Round 696）。

Round 673–679 无 engine 改动（Round 678 只换 gate 输入 overlay 基线），未重跑 present；以下 R672 段落为历史对照（Round 686 / 696 / 697 / 698 见上）。

Round 672 `s4-present3`（`build/recon/round672/s4_present3_REPORT.md`，无 tracked 改动 / 无 commit）
在**主 root** `cargo build -p nfs4` 的同一 binary 上重跑两次 4K（3840×2160）present。两次 run 的日志
都确认 **`retail HUD main textures: atlas=yes font=true marker=true`**（非 fallback HUD）。

| 对比 | RGB MAE (8-bit) | PSNR RGB | diff px / % | max |
|---|---:|---:|---:|---:|
| **(A) 默认 state 4K vs pairfinal**（主结果） | **0.221033509**（Round 664: 0.004764500） | 34.538934 dB（was 56.901990） | 62,180 / 0.749662%（was 18,866 / 0.227455%） | 255（was 106） |
| **(B) truedefault tick451 4K vs tick451 retail PNG** | **1.050917286**（was 1.259704499，−0.208787） | 31.154960 dB（was 29.526925，+1.628） | 846,048 / 10.200231%（was 889,312 / 10.721836%） | 255 |

**(A) 为什么变差（0.00476→0.22103，约 46×）——不是调参，也不是对 retail 的回归**：

- 本次 (A) 对比的 `pairfinal.rdc_4k.png` 是**旧 `nfs4-thrash` in-house replay 的 present 图，
  不是 retail 真值**（Round 377 结论）。只能作为旧 replay 的同状态回归轴。
- class 诊断：(A) HUD MAE **1.052217** / err share **94.18%**（Round 664: 0.000800 / 3.32%），
  scene 0.020013 / 5.82%，sky 0.00000379 / 0.0003%；单 draw **6989** 占 74.81% err share。
- 实测因：左上 minimap 绿色网格线宽从 **5 px → 9 px**（2160 高，y=250/300/330 横线）。对应 commit
  `b59e57ca`：minimap 线半宽按 retail THRASH `H/480`（2160 下 4.5 → 总宽 9 px）；旧
  pairfinal replay 的线宽是旧 driver 语义的 5 px 量级。Round 664 左上区域 vs oracle 只差 2 px；
  Round 672 差 39,904 px（Round 672 vs Round 664 全图 51,261 px 中 39,902 在左上）。
- 即：**内存数据推导出的 line-width 修复让默认 state 与旧 replay oracle 分叉；旧的 0.00476
  是在错误线下自洽的**。按项目规则不使用旧 oracle 反向调回 5 px。RGBA MAE 0.165775131、
  alpha-only diff 0。

**(B) 同 tick tick451 的结果**：相对 Round 664 **变好**（MAE −0.208787、PSNR +1.628 dB、
diff px −43,264）。oracle 是 round505 的同一 run retail present 抓帧
`build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png`（工具 note 的 filename class 是
unknown，same-run 来源由 round505 `same_run.rdc` / verify.json 证明）；1.0509 的剩余差主要仍是
state 差异（HUD 名单 / minimap / marker / 镜像内容等）与少量未闭环几何，**不是验证通过**。
跨 state 信息性 datum：(B) vs pairfinal 0.452209563；(A) vs tick451 retail 1.265680419。

**gate 边界**：`present_compare.json` 的 legacy `stage4_report_eligible=true` / `gate.status=PASS`
读的是 `build/recon/dense_audit_results.json`（sha `83db3cdb…`，mtime 2026-12-20T05:54:13Z，
round308 旧 dump 的 audit），**不是当前 HEAD 重新数值通过 dense**。Round 672 (B) trace 的现代
v4 gate（3840 truedefault）仍 numeric/raw PASS 6 条、pending [P207,P208]、`PARTIAL_NOT_READY`。
legacy `scripts/check_stage4_dense.sh --mode target` 打印 PASS 不应当作当前验收。present 不参与
gate 判定。

## 6. 未闭环 / 剩余清单

> **Round 686 更新**：canonical overlay 删掉 `hud_canvas_width`（engine 默认 3840 + driver scale 0.75）→ default gate 数字不变（numeric+raw PASS 7、pending [P208]、ready=false）；§2.5/§2.6 的 oracle list 已重写：`hud_canvas_width` 不再是 state、`rival_primary_k` 已解（整数 HSV 公式）、name/map/best-lap/cloud memory-verified（Round 683 同 run tick451）、`rival_extra_parts` UNKNOWN。② 已闭合；①（P208）与 `rival_extra_parts`、④⑤ 仍开放。
>
> **Round 688 更新**：`rival_extra_parts` 改为 state 谓词（`rival_extra_part_mask_from_state(depth, car_catalog_id)`；overlay/env 字段已删）→ gates 不变：canonical default numeric+raw PASS 7、pending [P208]（`s4_extradepth688_canon_gate.json` sha256 `b37ebb47…`；trace `0d5b1a1e…`）；run8 numeric 8/8、raw pending [P208]（`s4_extradepth688_run8_gate.json` sha256 `a36653f5…`；trace `70641fdb…`）；6-tick 6/6 numeric+raw PASS。`:ORB/:OLB` caveat 闭合（1-sided facing cull，R688 `s4-orb688`）。**oracle-derived state 清单为空（7/7 解决）**；§2.5/§2.6 已更新。③ 已闭合；①（P208）仍开放；④ 的 gate 已在 R688 重跑（`ready=false`）；⑤ R686 present 仍非 PASS（R688 未重跑）；⑥ R689 已文档同步。
>
> **Round 678 状态**：`s4-canonoverlay` 把 default gate 换成 canonical tick451 overlay 新基线（numeric+raw
> PASS 7、pending [P208]；P207 composite 1008/1008、raw 3024/3024；与 R672 w2880 gate 逐字段相同；
> 旧 v6d default 6/8 留作历史）；`s4-oracleaudit` 复核 §2.5 的 7 组 oracle-derived state **0/7** 有
> 同 run 同 tick 直接内存证据（4 组已知读点缺同 run 快照、2 组 UNKNOWN、R505 cloud 仅 v4）；`s1-gap678`
> 之后 Stage1 **698/3508/0/0**（0 gaps）。三配置仍 `ready=false` / `stage4_v4_gate PARTIAL_NOT_READY`，
> 阶段 4 仍 partial，不能宣告完成。Round 677 `s4-exitcheck`（只读；`build/recon/round677/s4_exitcheck_REPORT.md`）：
> E0 满足（仅前置）、E1/E2/E3 部分、E4 未满足；最小收口清单 6 项（① P208；② default P207；③ oracle-derived
> state；④ 最终 HEAD 重跑三 gate 至 `ready=true`；⑤ 最终 HEAD 重跑 4K present；⑥ 文档同步 + 措辞），
> ② 现已在门级由 canonical 基线闭合，①③④⑤ 仍开放（§7.1 的 R678 状态）。本轮不改任何 gate/阈值/配对/代码。

1. **`ready=false`**：三条 gate 均 `stage4_v4_gate PARTIAL_NOT_READY`。
   - **default（R688 canonical，当前基线）**：numeric 7/8，pending **P208**；raw PASS 7、raw pending []。
   - w2880：numeric 7/8，pending **P208**；raw pending []（数字与 canonical 逐字段相同）。
   - run8：numeric 8/8，pending []，**raw pending [P208]**（317/318，1 ULP）。
   - 旧 default（v6d overlay，3840；历史对照）：numeric 6/8，pending P207,P208；raw pending []。
2. **P208 最后 1 ULP**（run8）：v4_idx 164 / eng_idx 163，oracle rhw `0x3b140d53` vs engine
   `0x3b140d52`，另 u/v 各 1 ULP（uv 在 1e-6 内）。根因链未定论：tri54 的 R 是
   y/rhw=T1、u_pre=T2 的 clip 层 hybrid；Round 671 只抓 tick450（47/47 mirror 一致），Round 672
   抓到 tick451 94 命中但 Python `blob_fh` typo 全丢（0 B）；**Round 673 p208cap3**（独立
   fresh-copy run，tick451）成功落盘 94 条 cloud clip，94/94 mirror 逐位一致、无 per-call 输入
   微差、本 run T2/T1 的 R 逐位相同（无 hybrid），f32 reciprocal 164/164、double reciprocal 被
   排除 → 仍不能解释 run8 的 hybrid，也无合法修法。**Round 674 `p208hyp`**：torn read 不成立（run8
   dump 在 present hook `onEnter` 内同步读）；primary dump 的 tick 标签滞后一帧 → run8 tick451
   oracle = hook tick450 帧；driver 3-chunk store 的全部 prefix 状态无一 == hybrid；fresh tick451
   16/16 变体 clean、run8 15/16 clean（唯一 miss = hybrid）；double-write 结构存在但两 batch 逐位
   相同 → 不能下 oracle artifact 结论、不改 gate。**Round 675 `p208watch`** 已做写 watch：12 hits =
   4 次完整重写，写序 RVA **0x3D27E/0x3D283/0x3D289**（`sub_1003CAE0` 3-chunk），tick454 两遍
   逐位相同、写次数 = byTick/330；但首次回调 `Thread.backtrace` 57 ms 使 tick 448→453，
   **tick450 未观测、captured=0**。**Round 676 `p208tick450`** 已按此修复并拿到 tick450 相位：
   843 single-step（780 early + 63 recorded）、0 error、samples 448..454 全在；tick450 6 hits =
   2 pass × 3 hit（seq 19/66、PC 0x3D27E/0x3D283/0x3D289），两 pass final 40B 均为 clean T2 R 且
   逐位相同 → **无 hybrid**；tick450 94 条 cloud clip（2×47 逐字节相同、mirror 94/94）与 driver
   写现场都不能解释 run8；本 run T1/T2 y/rhw/v 全同（仅 u_pre/u 1 ULP）→ run8 式 hybrid 退化成
   clean T2 R。仍 **P208 317/318、pending [P208]**。**旧 default / w2880 / canonical default
   的 P208 仍 UNTRACKED_NOT_COMPARED（best overlap 5/106），是三个 gate 的缺口。** Round 677 `s4-exitcheck` 把它列为最小收口第 1 项（§0）。**Round 678**：无新采集/新证据（`s4-oracleaudit` 只审 state）；run8 P208 仍 317/318、pending [P208]。
3. **default 的 P207**：**旧 default（v6d overlay，3840；历史对照）** hud_main 816/868 FAIL → composite 956/1008、raw 2790/2868、未 grant；`hud_canvas_width=2880` 与 `hud_opponents`（R505 专属）来自 overlay/env，不是 default 3840 state。**Round 686 canonical default 当前基线**（同一 R505 oracle、default env 不设 `NFS4_HUD_CANVAS_WIDTH`、committed canonical overlay 已删 `hud_canvas_width` + `hud_opponents` 8 行）→ hud_main 868/868、composite **1008/1008**、raw **3024/3024**、numeric/raw PASS 7、pending **只剩 P208**；w2880 同。ghost overlay 的 name 仍是 R505 v4 反推值（Round 683 同 run tick451 已证明 name 可内存化，per-run）；`rival_primary_k` 已由整数 HSV 公式解掉（非 state）；`rival_extra_parts` 已由 R688 depth 谓词 state 化（§2.5、§2.6）。
4. **oracle-derived state**（§2.5 / §2.6）：**Round 688 更新 —— 清单为空，7 组全部解决**：`hud_canvas_width` 已不是 state（物理屏宽 3840，Round 683 同 run tick451 直读 `dword_853A98`；marker 0.75 = THRASH driver `sub_10039380` 的 `(H/480)/(W/640)`，final `k*H/480` 与 W 无关；Round 686 overlay 已删字段）；`rival_primary_k` 已解（Round 685 整数 HSV 公式：`sub_4EDF60` RGB→HSV + `sub_4EE210` HSV→RGB，输入 paint `racer+0x98C`、Vh `+0xA28`、sky `0xFFA0A0C8`，K 仅 legacy fallback 且被忽略）；`rival_extra_parts` 已解（R688 depth 谓词：`depth=forward·(racer.pos−camera.pos)`、≤80→:OC、≤30→+:OH+:OD、`car_catalog_id==1`→+:ODL；overlay/env 字段已删）；`hud_opponents.name`（`0x7C4D64+0x70i+4`）、`hud_map_mode`（`0x7C3DB4`=1）、`hud_best_lap_ticks`（`dword_7C4B28`=6006）、cloud grid（`0x7C8B68`/`0x7C9354` 各 2028 B + scroll）有 Round 683 同 run tick451 直接内存读点（memory-verified，per-run 值不可跨 run 套用）。**:ORB/:OLB 已闭合**（R688 `s4-orb688`：1-sided facing cull；4 个 tri 在 tick451 被剔，现有 engine 过滤正确）。证据 `build/recon/round683/s4_oraclemem683_REPORT.md`（58/58）、`build/recon/round685/s4_hsv685_REPORT.md`、`build/recon/round686/s4_overlayclean686_REPORT.md`、`build/recon/round688/s4_extradepth688_REPORT.md`、`build/recon/round688/s4_orb688_REPORT.md`。
5. **`dword_7C84A4 != 0` 的 pano 高半区支路**（`[out3[i],out2[i],out1[i],out1[i+1]]`，texture
   `v81>7`）无 tick451 dump 证据（该 dword=0），只实现 else 分支；旧 `strip_project` 无调用
   （dead-code warning，未删）。
6. **阶段 1：0 gaps**（fields **698**、covered **3508**、unknown **0**、gaps **0**、instance unknown **0**；
   Racer **552** fields / **2772 of 2772 = 100%** / 0 unknown / 0 gaps；CameraPose 68/400/0/0、
   RacerInfo 25/112/0/0、AgentBlock 19/104/0/0、FogRegion 18/36/0/0、VRoad 16/84/0/0；max gap 0 B）。
   **Round 678 `s1-gap678`**（18 fields / 54 B，6 inferred + 12 verified absence/reset-only，合并
   `783cef9f`，原 `8ead462d`）闭合最后 9 个 Racer gap：`0x7 road_recovery_gate_flag`、`0x2B4
   lap_marker_counter`、`0x2B8 lap_max_speed_excess_accumulator`、`0x2C0/0x2C4/0x2C8
   reserved_zero_word_*`、`0x2CC throttle_cut_state_word`、`0x44F reverse_gear_flag`、`0x4F0/0x4F8/0x4FC/0x508
   unused_reset_word_*`、`0x504 unused_reset_byte_0x504` + `0x505..0x507` pad、`0x5E0
   lane_speed_random_addend`、`0x5F0 reserved_zero_word_0x5f0`；两份 golden 每文件 +18 Racer key×8；
   新增 `test_racer_round678_fields.py` 3 tests，17 个旧 racer 累计测试改为 552/2772/0/0 与
   698/3508/0/0；`s1_gap678_verify.py` 8961 checks PASS、`unittest discover` **170 tests OK (skipped=8)**。
   历史（Round 677）：此前计数 680/3454/54/9（Racer **534** fields / **2718 of 2772 = 98.05%** / 54
   unknown / 9 gaps；instance unknown 432，max gap 16 B），余下 9 个 Racer gap `0x7..0x8`、`0x2B4..0x2BC`、
   `0x2C0..0x2D0`、`0x44F..0x450`、`0x4F0..0x4F4`、`0x4F8..0x500`、`0x504..0x50C`、`0x5E0..0x5E4`、
   `0x5F0..0x5F4` 已在 Round 678 清零。Round 677 闭合 **s1-collisionparse**（5 fields / 17 B，合并
   `588743ce`：`0x1A7` padding、`0x1FC lap_count`、`0x200 lap_wrap_balance`、`0x204 road_surface_grip`、
   `0x228` reserved；collision event family 0x40004 ×386、0x50005 ×14）与 **s1-gap677**（22 fields / 80 B，
   原 `389561ea`→rebase `daaa6caf`→合并 `79a10b46`：Racer 0x28/0x2C/0x30、0x6BC..0x6E4 12 个 AI driver
   state、CameraPose 3、RacerInfo 2、AgentBlock 2；AgentBlock 0x1C 改名 `join_count_mode1`）；两份 golden
   每文件 +20 Racer key×8、+3 camera、+2 agent×8、+2 racer_info×8；18 个冲突文件按并集重解，
   `unittest discover` 167 tests OK (skipped=8)、`s1_gap677_verify.py` 12774 checks PASS。
   Round 676 闭合 **s1-gap676**
   （6 个 gap / 12 fields / 36 B，原 commit `a9e4bbac`→合并 `a10d3e9e`）：`0x000` `racer_index`
   （u32，verified）、`0x004` `racer_active_flag`、`0x005` `flat_road_contact_flag`、`0x006`
   `dynamics_enabled_flag`、`0x0E0` `weather_type`、`0x1A6` `airborne_flag`、`0x1CC`
   `reset_lockout_timer`、`0x1D0` `reset_lockout_duration`、`0x1F0` `camera_slot_index`、`0x20C`
   `ai_heading_error_q10`、`0x210` `ai_throttle_brake_command`、`0x5DC` `ai_reposition_retry_timer`
   （11 inferred + 1 verified）；当时仍留 0x7(1 B)/0x1A7(1 B)/0x5E0..0x5E4(4 B) 残余 gap（Round 678 已清零）；
   两份 golden 各 +12 key × 8 racer；新增 `test_racer_round676_fields.py` 3 tests，14 个旧测试
   累计计数改为 514/2649/123/14 与 653/3357/151/21。Round 675 闭合两批：
   s1-gap675（14 fields / 27 B：`0x89..0x8C` 3 verified pad、`0x454..0x460` 7 inferred +
   1 verified pad、`0x5B8..0x5C4` 2 inferred AI state + 1 verified reserved，原 commit
   `4821c7a4`→合并 `1af0efe7`）与 s1-mine674（16 fields / 78 B：`0x0F0/0x0F4`、`0x1A4..0x1C8`
   collision block、`0x5D0..0x5EC` glow/timers、`0x6B4/0x6B8` watch，15 inferred + 1 verified，
   原 commit `1c0018d0`→rebase `c481b2e3`→合并 `8a814b74`）；s1-mine674 rebase 后解决 **17 个文件冲突**
   （YAML 自动合并、两份 golden 双保留、13 个计数测试改 641/3321/187/25 与 Racer 502/2613/159/18、
   max gap 48→40、测试改名 `test_racer_round675_mine_fields.py` 与 `test_racer_round675_fields.py` 共存），
   最终 **641/3321/187/25**、Racer **502 / 2613 (94.26%) / 159 / 18**、instance unknown **1412**、
   最大 Racer gap **40 B**（`0x6BC..0x6E4`）。Round 674 的 `0x67C..0x6B0` 52 B（10 inferred +
   3 verified reserved）+ 3 个 glow zero slots（0x668/0x674/0x76C）与 `0x428..0x434` 12 B（3 个
   inferred `local_acceleration_right/up/forward`）；Round 673 的 `0x23C..0x2A4` 104 B（20 inferred
   lap/acceleration 记录字段）与 Round 672 的 `0x774..0x7F8` 132 B（12 inferred AI profile snapshot
   字段）保持闭合。Round 663 的 4 个 capture campaign 尚未按当前 0-gap ledger 重算。
   **Round 675 `s1-keyfix`**（commit `daeade74`→`0d156615`，`live_key_capture.py` +432 行、新增
   `test_live_key_binding_round675.py` 7 tests）：活动 15 表（`0x81AAC0`，`sub_4DF090`）slot0/1=转向、
   **slot2=throttle**、slot3=brake、slot4/5=flags、slot6..14=gear1..9；inputlive2 的 W=`0x5C3AD0[0x11]=1`
   解成 `0x81AC38=0x07000000`（flags=7）、throttle=0、speed 0.1546，W=slot12=0x57001104=gear7；两份
   已知 config.dat raw19@0xB20 的 slot2 都是手柄轴/按钮 → **W 根本不是油门**。修法：A 推荐启动前
   对临时副本 `SAVEDATA/config.dat` 调 `patch_config_dat_bindings`（raw[1]=A、raw[0]=D、raw[2]=W、
   raw[3]=S，清 A/S/W 的重复 gear raw[5,11,16]，备份 `.round675.bak`）；B 运行期 attach 后
   `rebind_drive_keys_keyboard(pid)` 写 `0x81AAC0`；发键 `focus_foreground(hwnd)` 校验 +
   `send_scan(0x57,False/True)` 按住。**Round 675 未 launch 验证**，下一轮 capture 应读回 `0x81AC38` byte1
   throttle=255 与 racer 0x44C/0x450/0x550/0x824 变化。
   **Round 676 `s1-capture676`**（commit `93911c81`→合并 `c4dbd7cc`；1 次成功 launch，pid 28588，
   fresh copy `retail676s1cap`，gate 4.5601 s，attach tick 7，start 512→loop 1912，源树
   before==after）：**修法 A 运行期未生效** —— copy `config.dat` patch 离线 ok，但 attach 时
   `0x81AAC0` 仍是 INPUTLIVE2_ACTIVE（slot2=`0x017F0001`，W 仍在 slot12）；自动走**修法 B**
   `rebind_drive_keys_keyboard` ok=true、readback_matches=true（slot0..3=A,D,W,S）。
   **W 油门生效**：tick514 W down → `0x5C3AD0[0x11]=1`@518、`0x81AC38` byte1=255@519、
   throttle_request=255、throttle_amount→1.0；speed 0→1.28@544→10.49@640→24.82@832，
   **max 30.519455 m/s@1071**；9 次 A/D 转向后 1322→1326 speed 27.87→4.22（与 collision
   strength 25.0366@1322 对齐）。**12 个快照**（24,848 B，全 torn=false，合计 298,176 B）。
   **帧内 collision**（`collisionWatchTotal=1095`，cap 400，tick 838..1482）：event_code
   **0x40004 ×386（racer0）**、**0x50005 ×14（racers 3/4/5）**，strength
   **0.0371..25.0366**（max@1322）；`0x40004` = `sub_45CF20:282-284` 的 `surface_code|0x40000`
   路径（`sub_45E2B0` 在 `racer+0x1D4=131<0` 时进入）→ 新 event-code 家族；wheel_impact_mask /
   road_query_fallback_code 仍无非零样本；tick 边界快照 collision 字段全 0（瞬态在 `sub_44DDD0`
   内被清）。25 gap：4 个既有常量非零、21 个全 0；无新 gap/新命名。caveat：6 个 count-only hook
   的 rva 用了 VA 写错（5 attach 失败、`sub_405A00` attach 错地址），0 计数不作证据，worktree 已修未重跑；
   `active_bindings_final_ok=false` 是整表比较口径 bug（slots0..3 复算 true）。
7. **in-scope / 边界**：`P551` 是 fullscreen presentation blit（不在 primary HUD buffer），
   out of scope、UNTRACKED_NOT_COMPARED；`missing_in_scope_pipelines=[]`。阶段 4 的 exit 门槛
   仍未达到（数据级 + 画面级报告要有，且剩余项明确）；**阶段 5 已执行（report-only；见 [STAGE5_FINAL.md](STAGE5_FINAL.md)），参考图观感未达门槛**。
8. **不要误读**：legacy dense `logs` / `stage4_report_eligible` 是 2026-12-20 旧 audit；present
   report-only；6-tick 是 Round 666 的 P327/P328 回归证据（旧 baseline），不代表当前 default
   gate 全过。Round 678 起当前 default 是 canonical 基线（numeric+raw PASS 7、pending P208）；旧 v6d default 6/8 是历史对照。

## 7. 复现命令

在仓库根（`D:/GitHub/nfs4`）执行；输出写到 `build/recon/round673/`（gitignored）。
`ready=false` 时 gate 退出码 1 是既有行为。

```bash
# 0) Round 688 canonical default gate（当前 default 基线；pending 只剩 P208，exit 1 预期）
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round688/s4_extradepth688_canon_actual.bin \
  --v4-vb build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin \
  --meta build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl \
  --out-json build/recon/round679/s4_stage4final_gate_canonical_default_repro.json

# 1) 旧 default（R505 oracle，3840；历史对照）
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round672/lead_actual_truedefault.bin \
  --v4-vb build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin \
  --meta build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl \
  --out-json build/recon/round673/s4_stage4final_gate_default_repro.json

# 2) w2880 + hud_opponents（R505 oracle）：同命令，只换 trace / 输出
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round672/lead_actual_w2880.bin \
  --v4-vb build/recon/agent_round505/same_tick_hud_v4/hud_buffers/primary_seq403_tick451.bin \
  --meta build/recon/agent_round506/p4_rival/v6d_oracle_meta.jsonl \
  --out-json build/recon/round673/s4_stage4final_gate_w2880_repro.json

# 3) run8 oracle（R688；numeric 8/8、raw pending [P208]）
python tools/memory_recon/stage4_v4_gate.py \
  --trace build/recon/round688/s4_extradepth688_run8_actual.bin \
  --v4-vb build/recon/round666/s4_locator/run8/hud_buffers/primary_seq3720_tick451.bin \
  --meta build/recon/round667/run8_oracle_meta.jsonl \
  --out-json build/recon/round673/s4_stage4final_gate_run8_repro.json

# 4) present 对比（report-only；不参与 gate）
python tools/memory_recon/stage4_present_compare.py \
  build/recon/round672/present_engine_4k.png \
  build/recon/journals/pairfinal.rdc_4k.png \
  --json build/recon/round673/s4_stage4final_present_default_vs_pairfinal.json
python tools/memory_recon/stage4_present_compare.py \
  build/recon/round672/present_engine_4k_truedefault.png \
  build/recon/agent_round505/same_tick_hud_v4/same_run_4k.png \
  --json build/recon/round673/s4_stage4final_present_tick451_vs_retail.json

# 5) 文档本地链接
python scripts/check_doc_links.py
```

重新生成 engine trace（已有工件时无需重跑）沿用同一套环境：`configs/state_bridge_grid.yaml`、
`--width 960 --height 540 --frames 2`、`NFS4_ACTUAL_DRAW_TRACE=<trace>` +
`NFS4_ACTUAL_DRAW_TRACE_FRAME=1`。**Round 688 当前 default 基线（canonical）** 的 overlay 是
`docs/data/round678_tick451_canonical_overlay.json`（sha256 `da1d1b05…`；已删 `hud_canvas_width`），env =
`build/recon/round688/s4_extradepth688_canon_env.json`（sha256 `22d6bfb7…`；`NFS4_CAPTURED_STATE_OVERLAY` 指到该 overlay、
trace 输出改到 round688；**不设** `NFS4_HUD_CANVAS_WIDTH`；**无** `NFS4_CAPTURED_RIVAL_EXTRA_PARTS`；engine 默认物理宽 3840），
其余同 default；gate 命令见上 0)。旧 default 的 overlay 是 `build/recon/agent_round507/p4_rival/v6d_state_overlay.json`（历史）；
w2880 的 overlay 是 `build/recon/round666/tick451_state_overlay.json`（`hud_canvas_width=2880` + `hud_opponents`，另设 env）；
run8 当前（R688）的 overlay 是 `build/recon/round688/s4_extradepth688_run8_overlay_no_parts.json`（无 `rival_primary_k`、无 `rival_extra_parts`），
env `build/recon/round688/s4_extradepth688_run8_env.json`（sha256 `ff5bc4cd…`）设 `NFS4_CAPTURED_CLOUD_GRID_RUN8=1`；重跑脚本
`build/recon/round688/run_extradepth688_gate.py`（canonical / run8 / 6-tick）。
default R505 的 tile 回归 trace 另有 `build/recon/round672/default_actual_d1.bin`（可选）。

## 8. 写稿记录

- 本稿由 Round 673 子任务 `s4-stage4final` 写；worktree `build/tmp/wt_round673_final`、分支
  `round673-s4-stage4final`、base `2bd16c1a`；只新增本文档，**未改代码 / gate / 阈值 / config**，
  未跑 cargo，未启动游戏，未新增数值实验。明细报告在
  `build/recon/round673/s4_stage4final_REPORT.md`（gitignored）。
- 上级状态文档 [STAGE4_STATUS.md](STAGE4_STATUS.md) 在 Round 673 合并后由 Round 674 `s4-doc674`
  刷到 Round 673（base `44c40efb`）；Round 674 合并后由 Round 675 `s4-statusdoc675` 刷到 Round 674
  （base `6cc2d138`）；Round 675 合并后由 Round 676 `s4-statusdoc676` 刷到 Round 675（base
  `1a7b5cf5`）；Round 676 合并后由 Round 677 `s4-statusdoc677` 刷到 Round 676（base `8cf57eff`）；
  Round 677 合并后由 Round 678 `s4-statusdoc678` 刷到 Round 677（base `bef1ee35`）；Round 678 合并后由 Round 679
  `s4-statusdoc679` 刷到 Round 678（base `09a77ec4`）。本稿与它及 Round 678 交接的数字一致（Stage1
  698/3508/0/0、0 gaps；当前 default gate = canonical 基线 numeric+raw PASS 7、pending [P208]；旧 default 6/8 留作历史）。
- Round 674 文档审计（`s4-doc674`，base `44c40efb`）：同步 Stage1 到 592/3140/368/32（Racer
  453 / 2432 / 340 / 25）、把 p208cap3 的 94 条 tick451 证据与「仍 pending [P208]」写入 §1.5/§6、
  更新交接链接与基线；gate 数字全部未变。明细报告 `build/recon/round674/s4_doc674_REPORT.md`。
- Round 675 文档审计（`s4-statusdoc675`，base `6cc2d138`）：同步 Stage1 到 611/3216/292/27（Racer
  472 / 2508 / 264 / 20，instance unknown 2252，最大 gap 48 B），把 Round 674 `p208hyp` 的发现
  （torn read 不成立、primary dump tick 标签滞后一帧、oracle tick451 = hook tick450 帧、prefix
  枚举无一 == hybrid、1-ULP 变体是普通现象）写入 §0/§1.5/§2.5/§6；gate 数字全部未变。明细报告
  `build/recon/round675/s4_statusdoc675_REPORT.md`。
- Round 676 文档审计（`s4-statusdoc676`，base `1a7b5cf5`）：同步 Stage1 到 641/3321/187/25（Racer
  502 / 2613 / 159 / 18，instance unknown 1412，最大 gap 40 B），写入 Round 675 `p208watch`（12 hits
  = 4 次完整重写、写序 RVA 0x3D27E/0x3D283/0x3D289、tick450 窗口被 57 ms 回调拖掉、captured=0、
  P208 仍 317/318）、`s1-keyfix`（W=gear7，slot2 throttle 是手柄轴/按钮；临时副本 config.dat 预改
  或运行期重绑；7 tests）与 s1-gap675 + s1-mine674 的合并冲突解决（17 文件，641/3321/187/25）；
  gate 数字全部未变。明细报告 `build/recon/round676/s4_statusdoc676_REPORT.md`。
- Round 677 文档审计（`s4-statusdoc677`，base `8cf57eff`）：同步 Stage1 到 653/3357/151/21（Racer
  514 / 2649 (95.56%) / 123 / 14，instance unknown 1124，最大 gap 40 B），写入 Round 676
  `p208tick450`（修好的 HW watch：843 single-step、tick450 6 hits = 2 pass × 3 hit、两 pass
  final 40B 均 clean T2 R、无 hybrid；94 条 cloud clip 2×47 逐字节相同、mirror 94/94；
  P208 仍 317/318、pending [P208]）、`s1-capture676`（修法 A 未生效 → 修法 B rebind，W 油门生效
  speed max 30.519455 m/s；帧内 collision 0x40004 ×386 / 0x50005 ×14）与 `s1-gap676`
  （6 个 gap / 12 fields / 36 B：1 verified + 11 inferred）；gate 数字全部未变。明细报告
  `build/recon/round677/s4_statusdoc677_REPORT.md`。
- Round 678 文档审计（`s4-statusdoc678`，base `bef1ee35`）：同步 Stage1 到 680/3454/54/9（Racer
  534 / 2718 (98.05%) / 54 / 9；CameraPose 68/400/0/0、RacerInfo 25/112/0/0、AgentBlock 19/104/0/0；
  instance unknown 432，最大 gap 16 B），写入 Round 677 `s4-exitcheck`（E0 满足、E1–E3 部分、E4 未满足；
  最小收口 6 项）、`s1-collisionparse`（5 fields / 17 B；collision event family 0x40004 ×386、0x50005 ×14）
  与 `s1-gap677`（22 fields / 80 B）；gate 数字全部未变。明细报告
  `build/recon/round678/s4_statusdoc678_REPORT.md`。
- Round 679 文档审计（`s4-statusdoc679`，base `09a77ec4`，Round 678 合并后）：两文档刷到 **Round 678 final** ——
  current default gate = canonical tick451 overlay 新基线（numeric+raw PASS 7、pending [P208]；P207
  composite 1008/1008、raw 3024/3024；env 不设 `NFS4_HUD_CANVAS_WIDTH`；与 R672 w2880 gate 逐字段相同），
  旧 v6d default 6/8 改标历史对照（§0 / §1.1 / §1.1a / §1.4 / §6）；写入 Round 678 `s4-oracleaudit`
  （7 组 oracle-derived state 0/7 有同 run 同 tick 直接内存证据；新增 §2.6）、`s1-gap678`
  （最后 9 个 Racer gap / 18 fields / 54 B → **Stage1 698/3508/0/0**，Racer 552/2772 (100%)/0/0；
  实例 unknown 0、max gap 0；§0 / §6 / §8）；新增 §1.1a canonical default 数字表、§7 的 canonical gate 复现命令块。
  gate 阈值/配对/raw 判据/代码未改、未 cargo、未 launch、未重跑 gate/present。明细报告
  `build/recon/round679/s4_statusdoc679_REPORT.md`。
- Round 686（`s4-overlayclean`，base `1c0f613c`，worktree `wt_round686_overlayclean`）：canonical overlay 删 `hud_canvas_width` → 重跑 default gate（numeric+raw PASS 7、pending [P208]、ready=false）；更新 §0 表 / §1.0 / §1.1a / §2.5 / §2.6 / §4 / §6 / §7 与本节；gate 代码 / 阈值 / 配对未改，未跑 workspace test，未 launch。明细 `build/recon/round686/s4_overlayclean686_REPORT.md`。
- Round 687 文档同步（base `ec2ccd25`，worktree `wt_round687_docsync`，branch `round687-s4-docsync`）：R686 状态刷到 STATUS/CLOSEOUT/STAGE5_FINAL；本文件按要求保留 R686 历史记号；报告 `build/recon/round687/s4_docsync687_REPORT.md`。
- Round 688 `s4-extradepth688`（commit `294ab651`→合并 `9548c83c`）+ `s4-orb688`（只读无 commit；67/67 checks）：`rival_extra_parts` 改 state 谓词、overlay/env 字段删除、gates 不变；`:ORB/:OLB` cull 闭合。报告 `build/recon/round688/s4_extradepth688_REPORT.md`、`s4_orb688_REPORT.md`。
- Round 689 文档同步（base `9bac83ac`，worktree `build/tmp/wt_round689_docsync`，branch `round689-s4-docsync`；只改文档，未 cargo / 未 launch / 未重跑 gate）：把本文件同步到 R688 —— 标题/状态（去“草案/阶段 5 未开始”）、§0 表与新增 R688 blockquote/engine 改动、§1.0/§1.1a/§1.3 当前 gate 工件与哈希、§2.5/§2.6 oracle list 清空、§6/§7、§8；Stage1 仍 **698/3508/0/0**。明细 `build/recon/round689/s4_docsync689_REPORT.md`。

- 本稿（Round 689 同步版）已纳入 Round 673 `s4-multi673` 重验报告、`p208cap3` 取证、Round 674 `p208hyp` 分析、Round 675
  `p208watch` 写序证据、Round 676 `p208tick450`（tick450 两遍 clean T2 R、无 hybrid）、`s1-capture676`
  （W 油门生效、collision 0x40004）、Round 677 `s4-exitcheck`（E0 满足、E1–E3 部分、E4 未满足）、
  `s1-collisionparse` 与 `s1-gap677`、Round 678 `s4-canonoverlay`（canonical default 基线 numeric+raw PASS 7、
  pending [P208]）、`s4-oracleaudit`（0/7 同 run 直接内存证据）与 `s1-gap678`（Stage1 698/3508/0/0，0 gaps）；
  等 P208 后续证据回来后再更新。在 `ready=false` 解除前，不得把本报告当作阶段 4 完成公告；阶段 5 已执行（report-only，见 [STAGE5_FINAL.md](STAGE5_FINAL.md)），参考图观感未达门槛。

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
