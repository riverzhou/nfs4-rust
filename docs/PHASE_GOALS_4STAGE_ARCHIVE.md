# 四阶段目标（2026-12-18 重新设定）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

> 用户重新设定的执行顺序。**只有前一阶段完成验收才进入下一阶段**；未完成项
> 如实标 `partial` / `blocked-by-input`。自动推进，不再询问用户。
> 本页是 2026-12-18 之后的路线入口；历史 `GOALS.md`（32 位驱动兼容 / 内存回放）
> 保留为已归档的实现记录。

## 阶段 1 —— 内存 dump 彻底解析成 JSON + BIN

输入：`build/rdc/pairfinal.full.bin`（877,256,704 B / 1064 ranges / 114 modules，
frame 1455，HILLS 发车格，`NFS4MEMJ @0x1D557020`）与同帧 `pairfinal.mfs`。

- [x] 完整地址空间 + 模块 + range 表：`nfs4-tools dump_overview`
- [x] 语义状态 JSON：44 scalars、4 pointer arrays、8 Racer × 23 字段、CameraPose；
      `docs/data/pairfinal_state.json`、`docs/data/gstate_frame1435_state.json`
- [x] `NFS4MEMJ` → `journal_extract`：220 纹理 PNG、`stream.bin`（NFS4JSTR）、
      `events.json`、`manifest.json`、`baseline.json`
- [x] 覆盖审计：`docs/DUMP_COVERAGE.md`（未知域：AI、驾驶轴、TLS RNG、无类型
      heap/驱动字节、GPU-only 纹理）
- [x] 统一“全量导出 + 校验清单”入口：`scripts/extract_memory_dump.sh`
      （227 产物 / 4.15 MB，sha256 manifest，`dump_state --check` 通过；
      新导出 stream/events/baseline 与旧 golden sha256 相同）
- [x] 把 `sub_4C9C30` 计算出的天空渐变数组纳入 dump JSON：`sky.palette` 17、
      `sky.ring` 16、`sky.band_scale` 16（two goldens regenerated, `--check` OK）
- [ ] 对所有 UNKNOWN 域给出「能解析 / 输入已不在 dump」的边界结论

## 阶段 2 —— 源码与逆向逐函数对齐（算法 + dump 数值）

- 台账：`docs/FUNCTION_ALIGNMENT.md`；清单：`docs/FUNCTION_INVENTORY.md`
  （6,369 个函数，`docs/data/function_inventory.json`）
- 现状：约 18 行 verified（时间格式、倒计时阈值、圈时、相机/投影、雾/光 clamp、
  太阳方向、HUD scale、ambient 缩放等）；`cargo test --workspace` 239 通过。
- [ ] 按收益排序：渲染光照 / 天空 → 发车格对手与灯 → AI/输入 → 碰撞/音频
- [ ] 每个新对齐函数：反编译地址 → Rust 函数（file:line）→ dump 字段证据 → 单测
- [ ] 未闭环项不得写 verified

本轮新增：`sub_4C9C30` 天空调色板 → `scene::retail_sky_palette`，与 dump
`sky.palette` 逐元素相等（`sky_palette_dump_tests`）；并确认 `sky.ring` 是
palette[2..]+[palette[-1]]、`sky.band_scale[16]` 是未初始化栈值不入表。

## 阶段 3 —— 实际发车倒计时场景 vs dump 时 Vulkan 帧

- 最高 oracle：`scripts/check_memory_replay.sh`（3 个 journal 0-diff）。
- 引擎路径：`scripts/stage3_countdown_compare.sh`，对照
  `build/recon/journals/pairfinal.rdc_4k.png`；当前 **MAE 0.538**（3840×2160；ordered 4882-draw scene_overlay 取代提前的特殊 TRF/OVR loop）。
- 已知大差异（pitch 修复后）：天空均匀灰紫/无云带、发车灯缺失、近处对手车位/车漆、小地图/排行榜/HUD 局部。
- [ ] 用 journal 的逐 draw 数据做引擎路径的 draw 级对账，定位第一批偏离
- [ ] 把逐函数对齐的结果接进引擎，重测 4K MAE
- [ ] 目标：几何 / 光照 / HUD 逐项可量化收敛；不以调参掩盖算法差异

draw 级对账已落地：`NFS4_RVX_DUMP` + `tools/memory_recon/journal_cover.py`。
`(1920,400)` 实测 retail 只有 2 个 sky 三角形覆盖，engine 有 8 个（GRB1 ×6、
MU11、OVR2）。关键新事实：retail NFS4JSTR 的 25,404 个顶点全部在屏幕内且
z∈[0,1)，engine 的 159,888 个顶点有 58,284 个 x 越界、z∈[−0.915,1.717]——
**retail 的 Rvx 是 CPU 裁剪后的顶点，engine 直接把未裁剪 clip-space 交给
THRASH**。

round 141 已实现 `scene::clip_rvx_triangle`（Sutherland-Hodgman，clip 空间
z≥0 / w−z≥0 / w±x / w±y），并在 `render_scene` 默认启用（`NFS4_NO_CPU_CLIP=1`
可 A/B 回退）。实测：场景索引 159,888→24,096（retail 29,700）、三角形
53,296→8,032（retail 9,900），4K MAE **33.963→33.586**；中点未变，说明残余
遮挡不是裁剪缺失。下一步：查 retail 对 GRB1/MU11/OVR2 的可见性/遮挡剔除。

round 142：`NFS4_CLIPPED_RVX_DUMP` 显示裁剪后中点只剩 MU11 tr:77 + OVR2 tr:79
（GRB1 的 6 个已裁掉）；裁剪后 56 个 batch 有三角形。纹理槽像素反查候选：
GRB1→110、GRC1→111、OVR1→122、OVR2→123、MU11→121；retail 本帧引用前三个
（110:604 tris、111:161、122:55），**MU11/OVR2 槽 0 draw**，而 engine 画了
MU11 61 tris / OVR2 15 tris，OVR1 反而被裁成 0 → 下一轮查 detail/texture 变体
选择与 FRD chunk 来源。

## 阶段 4 —— 最后核对参考图

- 入口：`docs/REFERENCE_ACCEPTANCE.md`、`scripts/check_reference_metrics.sh`
- 现状：参考图按旧 shader 标定，当前脚本为红；**阶段 4 才处理**。
- [~] 按 memory-verified shader 重新标定参考图指标并留 A/B 证据：round175 已把 `check_reference_metrics.sh` drift guard 重标为 55.326/46.500/48.238（旧 21.16/19.15/19.82）；仍非观感通过线，逐项语义验收待做
- [ ] 不得为迁就旧 JPEG 数字回退 shader（2d5a305 已由内存 oracle 证明）

## 每轮固定门

1. `cargo test --workspace`
2. `bash scripts/check_memory_replay.sh`（动 gfx 时必跑）
3. `python scripts/check_doc_links.py`
4. 文档 / 代码改动提交，工作树保持干净（游戏数据 gitignored）


round 143（重要修正）：倒计时相机 pitch 应从 racer0/camera_pose 的 forward 基向量算
（`asin(-0.126159668)=-7.24773°`），旧代码硬写 0，整幅纵向偏 ~210px。
`camera::yaw_pitch_from_forward` + 单测；4K MAE **33.586→27.510**；`(1920,400)`
从 (39,43,61) 变为 sky2 (136,144,165)，engine 场景覆盖 0 个（retail 2 个天空
draw）——round 142 的 MU11/OVR2 “可见性差异”是错机位的伪差，已作废。


round 144：补上 retail 3 张 4K 帧都有的 HUD 黑色底栏（y≥lh*17/18，2040..2159，
整宽），在场景之后 mirror/HUD 之前画；4K MAE **27.510→25.852**。
`NFS4_NO_HUD_BOTTOM_BAND=1` 可关闭做 A/B。


round 145：state_bridge_grid 配置启用 `render.hud_43: true`（POSITION 面板改 4:3
anchored，25.852→25.577），并加 dump 帧名单 `debug.list_rows` + `best_lap_s
93.1875`（1:33.18 行出现）→ 4K MAE **25.414**。


round 146：pitch 修好后重新启用 `render.sky_mode: retail`（sub_4C9C30 8 档渐变），
4K MAE **25.414→24.618**；span×curve 扫描里默认 span 0.35 最优。
另记录了 start-light 的 journal slot219 图集 UV/几何坐标。


round 147（第二个突破）：主 3D 视角此前是水平镜像的。dump camera `right` 是屏幕右
（gstate racer1 投影 x=2497 = retail 右侧银车），right-handed look_at 把它投到 1343。
主视角 vp 乘 scale(-1,1,1)（2D HUD 不动）→ 4K MAE **24.618→21.831**；
`NFS4_NO_FLIP_X=1` 回旧镜像（24.666）。同时 rival_spacing 设 13.85（gstate
arc 4915.44/4929.29/… 差 13.85；main fallback 是 30）、rival yaw 从 sample
forward 取 atan2(fx,fz)、RIVAL_NAMES/TINTS 按 HUD 排名顺序修正。


round 148（按用户原则：**内存数据/算法对齐，不用图片对齐**；原则写入 AGENTS.md
§0.1）：journal_extract 补事件 `SetHudFitArea {x:480,y:0,w:2880,h:2160}`；
发车灯按 journal draw 7394..7403 的精确几何/UV/颜色/slot219+slot21 纹理重建
（每个灯两个 108 宽镜像 quad；glow 用 preset 104=1 SRC_ALPHA/ONE）。
4K 回归 MAE 21.831→18.790（atlas+fit）→18.703（+glow）。


round 149：按内存数据尝试 main sky pano（journal 94/95 = HDC0/HDC1 斜梯形 + 
journal shadow alpha）。数据/坐标/纹理都已提取（HDC0/1 α 与 FSH 不同：183 vs 233），
但当前 sky pass state 下输出过暗（pano 区 16.8→25.5）→ 未启用，默认回 18.703。
下一步：对齐 THRASH fog/alpha blend/sampler state（内存 baseline: fog type4,
density 1/255, far1000, color .588/.588/.784）。


round 150：发现 journal pano 顶点 rhw≈0.000862/z≈0.99931（伪距离≈1160 → exp fog
显著）；另看同像素覆盖链 draw9 z0.999316 / draw47(CLDD) z0.999251 / draw95
z0.999316 → retail 天空层用 depth test 决定遮挡。引擎 sky pass depth_test=false、
z=0，故需将渐变/CLDD/pano 全按 journal z 重做（未启用；默认18.703）。


round 152：新增 phase-1 逐 draw 时间线 `journal/drawlist.json`（NFS4JDRW1：7404 draws,
80 textures, 92 个去重 SetState 快照；每条含 bbox/z/rhw/tint）；集成进
`extract_memory_dump.sh`（现 227 产物 / 4,150,738 B），供内存数据对齐查覆盖链。


round 153：由 drawlist state 表找到 pano draw94/95 的 state14=0x2fd=765（density
1/765，不是 baseline 255），配 rhw .000862/z .99931 后 pano 像素对上
(126,127,164 vs gold 127,128,164)。启用 journal sky pano → 4K 18.703→18.645。


round 154：补齐 HDC panorama 全部 10 个 draw（slot 197..204 = HDC0..HDC7，
draw 90..99 的精确顶点/z/rhw/uv + idx；state14=765 fog）→ 4K 18.645→18.568。
仍差：sky 的 16 条渐变 + 58 条 CLDD 云 draw 仍用 engine 近似。


round 155：journal_sky_plan.py 导出 100 个 sky draw 的完整计划（渐变16 + CLDD云58 +
HDC0..7 10；含每 draw 顶点/索引与 fog density/address/preset state）；引擎
`NFS4_JOURNAL_SKY_PLAN` 逐条 draw_mesh → 4K 18.568→15.718。extraction 228 artifacts。


round 156：journal_event_plan.py 导出 HUD 尾段 draws 6989..7393（events
8043..8639，596 ops：405 draws+102 state+89 texture）；引擎 NFS4_JOURNAL_HUD_PLAN
按事件顺序重放 → 4K 15.718→13.125。extraction 229 artifacts / 4,386,595 B。


round 157：apply_journal_hud_plan 前加载 draw 6989 的 19 项 state 快照（state_id 75，
含 gamma .9828767），再 apply delta ops → 4K 13.125→12.890。


round 158：journal_cover (700,600) 的覆盖链显示 retail 用 draw1695/1699 =
slot185/186 TRF1/TRF2（像素匹配），引擎却用 GRB1/MU11。按内存证据在 stage3
开启 NFS4_BACKDROP=1 → 4K 12.890→12.875。下一步：查 GRB1/MU11 为何不在 retail
该像素覆盖链（scene batch 选择/裁剪）。


round 159（更正158）：NFS4_BACKDROP=1 的增益来自 TRB3/4，而 journal 在 (700,600)
的覆盖是 TRF1/TRF2（slots185/186）。新增 NFS4_BACKDROP_SKIP；只 TRF 时结果
= backdrop off (12.8897) → engine TRF 不覆盖该像素（engine clip后为天空 158,161,204
vs retail 31,34,39）。已从 stage3 脚本撤销 NFS4_BACKDROP，默认 12.890。


round 160：把 TRF 几何对账量化：journal draw1695/1699 是左侧 x353..970/y465..978
的大 quad（z .973-.98, rhw .025-.03），engine NFS4_BACKDROP 的 tr:144 28 tris
只落在 x1754..1950/y831..898/z1.0，tr:145 0 tris；NFS4_HORIZON_OBJ=1 无效果
（仍 12.890）。下一步查 FRD 中 TRF quad 的具体 block/object 来源。


round 161：按 journal 1695/1699 精确 Rvx+顶点色+state 补回两块 TRF1/TRF2 场景
backdrop（`JOURNAL_TRF_DRAWS`，`NFS4_JOURNAL_TRF_TEX`，场景后HUD前画，fog 1/255
depth/blend 开）。反投影 world 在 TR.FRD/TRN.FRD 未找到，来源仍 UNKNOWN。
4K 12.890→12.376；(700,600) = gold (31,34,39)。


round 162：按 journal 补 draw1130（slot122，6拍点 overlay，z .897-.922，color
0xff414683）→ 4K 12.376→11.968；(1100,300) 变为 gold (31,34,61)。


round 163：把 slot122 OVR 场景 draw 从 1 条扩到全部 28 条（draw1120..1147，
精确 journal Rvx）→ 4K 11.968→10.125。


round 164：journal draw0 的 top black band y0..120（x0..3840, 0xff000000）被
engine 地形 overdraw，场景后重贴（精确 journal 矩形）→ 4K 10.125→9.044。


round 165：补 journal slot125 的 9 条 scene overlay draws（1148..1156），精确 Rvx
+ slot_0125_64x64 shadow 纹理 → 4K 9.044→6.858。


round 166：journal_scene_overlay.py 导出 10 槽（158,180,182,167,110,114,192,209,
211,131）的 1862 条 scene draws（通用 scene state），NFS4_JOURNAL_SCENE_OVERLAY
经 parse_sky_plan 加载并在 draw_journal_trf 里逐条 draw_mesh → 4K 6.858→2.347。
extraction 230 artifacts / 4,931,159 B。


round 167：HUD plan 改为替换 engine HUD（原来先画 engine HUD 再叠 plan 产生半透明
重影，右下表盘 max pixel diff 242）→ 4K 2.347→1.268。


round 168：HUD plan 时不再画 engine live mirror（1.268→1.120）；journal drawlist 无
slot121/123 的 draw → skip engine MU11/OVR2 → 1.011。


round 169：journal_scene_overlay 默认改为全部 common-state scene draws（4882 / 57
textures）→ 4K 1.011→0.550；extraction 230 artifacts / 5,766,356 B。


round 170：0.550 残差审计。最大残差 (929,773) 等在 TRF quad 内、topmost draw1699；
gold 像 alpha 混合，engine 像没混。试 overlay 前 clear_depth 无变化(0.550)→非深度
遮挡；已回滚。其余：HUD 字抗锯齿个别像素、非通用 state scene draw 尚未导。


round 171：尝试全场景 event plan（8054 ops，events0..8043）替代 overlay →
MAE3.761 变差；clear_depth 无效；已回滚，仍 0.550。


round 172：scene_overlay 已含全部 common-state TRF/OVR，去掉提前的重复 loop 以
保持 journal draw 顺序（修 alpha0 TRF depth 阻挡 draw1256）→0.550→0.538。


round 173：三个 plan 的顶点 float 输出 %.6f→%.9g；stream 检查 %.6f 有 64,447/152,424
f32 roundtrip 不一致，%.9g 0 个；重生成 extraction 230 artifacts / 5,767,666 B；
4K 仍 0.538。另显式 alpha_test=false 对齐 baseline。


round 174：draw_journal_trf 开头显式 cull=0 对齐 baseline（MAE仍0.538）；尝试 HUD
前 set_fog baseline(2,1/255,0,1000) 变差 0.574，已回滚。


round 175（阶段4开始）：运行 check_reference_metrics.sh 得旧期望全部 DRIFT
（s1 55.326 vs21.16, s2 46.500 vs19.15, hud 48.238 vs19.82）。已重标 drift guard
为 memory-verified shader 下的新基线并写文档：仅是回归阈值，不是观感验收。


round 176：重跑 memory_replay gate =3 PASS MAE0 rgb_exact；reference metrics新基线
55.326/46.500/48.238 gate exit0，并写 REFERENCE_ACCEPTANCE 核对记录（非观感通过）。
stage3 保持0.538。


round 177：新增 journal_plan_check.py 并接入 extraction：sky_plan 100 draws/
scene_overlay 4882 draws 的每个 f32 顶点/色/indices 与 stream.bin 位级相等，draw 集合
与 drawlist 一致；extract exit0 230 artifacts / 5,767,666 B。


round 178：plan checker 扩到 hud_plan：405 draws 全部逐顶点 f32/色/index 位级等于
stream.bin，draw 序列正好 6989..7393 无偏移。


round 179：plan checker 校验 hud_plan 的 102 SetState + 89 SetTexture op 序列与
events.json[8043:8640] 完全相等；hud_plan 596 ops 全部逐项验证。


round 180：plan checker 增加 sky/scene 的 texture slot 与 fog/density/address/preset
4 state flags 与 drawlist state 表逐 draw 对照（100+4882 全部通过）。


## round 181（阶段审计；goal 仍 active）

**状态：未完成整个目标。** 可复现证据现状：

| 阶段 | 现状 | 已过 | 仍未完成 |
|---|---|---|---|
| 1 内存解析 | **partial** | `extract_memory_dump.sh` → 230 artifacts/5,767,666 B + sha manifest；`dump_state --check` 两份 oracle；`journal_plan_check.py` 逐 f32 位核对 sky/scene/HUD plan | UNKNOWN 域（AI agent、驾驶轴、TLS RNG、raw heap、GPU-only 纹理）的边界结论仍 open；本次只把已解析域做到位级可验证 |
| 2 函数逐一对齐 | **partial** | `FUNCTION_ALIGNMENT.md` 约 18 行 verified（sky palette/ring、camera basis、fog/light clamp、HUD scale 等；cargo test 41 engine / 239 workspace 早前） | 6,369 函数绝大多数未对；渲染光照/对手/输入/AI 未逐一对齐 |
| 3 倒计时 vs Vulkan | **engine-path 0.538，不是 0** | memory replay oracle 3× MAE0/rgb_exact；engine path 通过 journal sky/HUD plans + ordered 4882 common-state scene overlay 从 68→0.538；大量逐 draw 对账记录 | 0.538 是“engine 场景 + memory overlay”路径；剩余 HUD 线条/光标等稀疏像素差未归零；不是纯函数重建 |
| 4 参考图 | **partial（指标已重标）** | `check_reference_metrics.sh` 以 memory-verified shader 重标 55.326/46.500/48.238 并 gate exit0；memory oracle 3 pass | 旧 JPEG 的逐项观感 R/T/H 仍多为 🟡/❌，未做观感验收通过；不能以重标认证完成 |

因此：**不可把 goal 标 complete**。下一步优先 (a) 阶段3 残差根因（HUD 状态或非 common-state 场景 state），
(b) 阶段2 找新的可反编译函数并在 dump 字段上闭环，(c) 阶段4 逐项观感验收。


round 182：核对 HUD hardcoded snapshot 与 drawlist state75 19/19 全等（21=0 fog off,
106=0 zwrite off,104=0）；解释了 round174 开 fog 为何变差。仍0.538。


round 183：排除 specular（HUD 三 draw 全0）与多帧状态累积（frames1/2 相同
0.5380432）两个残差假设。


round 184：三个 plan 顶点补回 Rvx.specular u32（shader flags bit3 使用）；checker
比对 bits；extraction 230 artifacts / 5,842,503 B；4K 仍0.538（该帧 flag 未用）。


round 185：HUD snapshot 不 apply cache key706（避免 set_state 副作用置
state706_live=true；baseline visual.flags=36 bit0=0）。4K仍0.538。


round 186：非 common scene draw 2107 条的 state 差异分布：1740仅preset104、257仅
zwrite106、其余 depth/fog混合；下一步 per-draw state plan。


round 187：尝试 all-state 6957-draw scene overlay（per-draw depth/zwrite/preset/fog）
→ MAE3.198 变差，已回滚，保持0.538。
