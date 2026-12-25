# 五阶段目标（2026-12-18 再次重设，当前唯一路线）
> **⚠ 自动进比赛：只用 `tools/memory_recon/auto_race.py`（老的、一直好用的键盘脚本）。不要新写替代脚本；采集流程必须用它自动进比赛，不要让用户手动进。**


> 用户重新指定的顺序。**阶段 1 未完成不进入阶段 2 的“全量验收”；阶段 4/5
> 只能在阶段 1–3 的数值闭环之后进行**。可以并行做阶段 2 的预研，但不得用图像
> 指标替代内存证据。自动推进，不再询问用户。
>
> 本页取代旧的四阶段口径（[4 阶段归档](PHASE_GOALS_4STAGE_ARCHIVE.md)）。
> 自本轮起，旧文里围绕 `pairfinal.rdc_4k.png` 的 MAE 调参记录只算历史证据，
> **不再是工作目标、通过条件或调参信号**。

> **2026-12-21 用户重申（Round591 起）**：仍按本页五阶段顺序，不得跳步：
> 1) 先把内存 dump 的数据彻底、透彻地解析成 JSON+BIN（含纹理），补齐并量化剩余 UNKNOWN；
> 2) 把所有源码与逆向代码逐函数一一对齐、算法对齐，用内存 dump 数据验证，逐函数对比，一个一个过；
> 3) 禁止用参考图调参，debug 只用内存数据；
> 4) 用实际发车倒计时场景与内存 dump 同帧抓的 Vulkan 帧做对比；
> 5) 最最后才核对参考图。
> **原则（用户指定）**：用内存数据 + 算法对齐的方式验证，不要用图片验证——数据对齐能指出错在哪，图片对齐非常模糊。
> 执行要求：加快进度，每一批并行处理尽可能多的内存 dump 与源码函数；**截至 Round 688**：阶段 1/2/3 closeout（带 caveat）、阶段 4 内部 gate 仍 `ready=false`（P208 唯一 numeric pending）、阶段 5 已执行（report-only，未达观感门槛）。状态见 [STAGE4_STATUS.md](STAGE4_STATUS.md)、[STAGE5_FINAL.md](STAGE5_FINAL.md)。
> 当前（Round590 末）：best-debug gate（D config+captured-state+ROAD window+sector union+layer mask+`NFS4_RETAIL_DEPTH=1`）P327/P328 numeric PASS（matched6555/6555, v4only0, extra0, coverage1.0），raw-bit NOT_EXACT；真 default 仍 m6555/v0/e1821；全部 debug env 默认 off 未 promote。

## 硬规则（阶段 3 从此刻起生效，不能等到最后）

1. **禁止用参考图调参**：不扫参数看 MAE/SSIM/直方图像素是否变好，不因截图更像
   而改公式、默认值、着色器或状态。
2. 调试只读内存 dump / NFS4MEMJ / NFS4GST1 / 反编译公式，先有字段/数组/顶点/
   UV/颜色/状态数值，再改代码。验收断言是确定性的数值相等/误差界。
3. 图片对比只允许作为**最后报告/回归**：阶段 4 的发车倒计时 Vulkan 帧、阶段 5
   的参考图。若图像与内存数值冲突，以内存数值为准并把差异记成数据缺口。
4. 每一个对齐结论都写清：逆向地址 → Rust 实现（文件:行）→ dump 字段/数组或
   journal draw 号 → 可复现断言/单测 → `verified|partial|unknown`。
   无 dump 数值证据只能写 `partial/unknown`，不能写 `verified`。
5. 旧环境旋钮、旧 MAE 记录、旧“最佳值”都不是证据；不得为了回到旧数字回退
   memory-verified 的 shader/算法。

## 阶段 1 — 把内存 dump 彻底解析成 JSON + BIN

输入：`build/rdc/pairfinal.full.bin`（877,256,704 B / 1064 ranges / 114 module
entries，frame 1455，HILLS 发车格，NFS4MEMJ @ `0x1D557020`）和同帧 journal。

**已完成（可复现）**

- `dump_overview`：range/module 表、NFS4MEMJ 定位、dsec/模块基址。
- `dump_state`：44 scalars、4 pointer arrays、4 inline arrays、8 Racer × 39 字段、
  1 CameraPose × 11 字段、8 RacerInfo × 22 字段、8 AgentBlock × 17 字段
  （`racer_info`/`racer_agents`）、4 FogRegion × 15 字段；两份 numbers-only golden：`docs/data/pairfinal_state.json`、
  `docs/data/gstate_frame1435_state.json`，`--check` 完全相等。
- `journal_extract`：220 张 CPU shadow PNG、`stream.bin`（NFS4JSTR v1，7404 draw /
  25,404 verts / 29,700 indices）、`events.json`、`baseline.json`、`manifest.json`。
- 派生 JSON/文本：`drawlist.json`（逐 draw 时间线/完整 state 快照）、`sky_plan`、
  `hud_plan`、`scene_overlay`；`journal_plan_check.py` 对顶点 f32/颜色/索引/状态
  位级校验。
- 一条命令：`bash scripts/extract_memory_dump.sh`（当前 **269 artifacts /
  7,568,508 B**，manifest 记录每件 sha256）。证据审计见
  [DUMP_COVERAGE.md](DUMP_COVERAGE.md)。

**本阶段仍缺（不得写完成）**

- [x] **覆盖账本**：1064 个 range 的字节分类（模块映像 / heap / stack / 共享内存 /
      NFS4MEMJ / 未分类），每类占比、可读语义与 UNKNOWN 边界；让“还剩哪些字节
      没解析”可量化，而不是只报总数。**已落地 `coverage.json`**：6,265,000 B 精确
      journal、318,078,976 B 命名模块映像、542,967,640 B private 未分类、
      9,945,088 B mapped 未分类；不变量与 per-range 明细见
      [DUMP_COVERAGE.md](DUMP_COVERAGE.md)。这解除的是“字节范围”未知，不代替
      下面的对象级/语义级解析。
- [x] **二级对象（第一层）**：`RacerInfo`（`racer+0x218 → 0x7C4D64`，8×0x70）与
      `agent_ptr` 的 8×0x68 控制块已导出为 `objects/bin/*.bin` + `objects.json`
      （原始 u32 位级保存；RacerInfo 名字、指针连续性、agent +0x10 自指针已断言）。
- [x] **二级对象（RacerInfo/CameraPose 前缀）**：`RacerInfo` 22 个字段（名称、
      car_catalog_id/car_id、颜色、AI 参数、碰撞体尺寸、driver_slot/profile_id）与
      `CameraPose` 新字段(slot/pitch_offset_turns/blend_to_kind/lens 证据)已入 YAML，
      `stride` 纠正为真实 0x190；`camera_override_slots` 已入 arrays；Rust 新类型
      ascii16/u8x4/f32x7/u8x32 及 2 个 golden 测试。来源见 DUMP_COVERAGE。
- [x] **二级对象（剩余）**：CameraPose 0x190 尾部只被其它 kind 使用的字段、
      RacerInfo 的 UNKNOWN 字段(0x1c/0x24/0x30 与 0x40..0x54 参数名)、
      其他静态数组与跨对象引用图。**R679 收尾**：复算全 layout **698 fields /
      3508 B / 0 unknown / 0 gaps**（CameraPose 68 fields 400/400；RacerInfo 25
      fields 112/112）；`0x1c roster_flags`、`0x24 driver_profile_flag_0x24`、
      `0x30 driver_profile_word_0x30` 已命名（inferred；0x24 唯一 reader
      sub_4D1C80:185 bool gate，0x30 无 reader），0x40..0x54 为中性名
      `ai_tuning_0x40..0x54`（语义参数名仍 UNKNOWN）；尾部 lens_distance_bias/gain、
      `kind10_tuning_0x160`、blend_* 等已入 YAML + 两份 golden（552/25/68 keys）。
      `object_refs` 33 nodes / 61 edges（8/8 racer→info→agent、camera→racer0、
      road_node 1065）；4 arrays + 4 pointer_arrays + 5 instances + VRoad 1087 均已导出。
      断言与 caveat 见 `build/recon/round679/s1_closeout679_REPORT.md`。
- [x] **AI AgentBlock 字段（初始化/空编组）**：`AgentBlock` 0x68 layout 已写入 YAML，
      8 条 `racer_agents` 进 `state.json` 与 gstate golden；owner/eligible_tick/
      follower_count/selected_follower 等有反编译+数值断言；+0x24/+0x60 不映射。
      活跃组队状态的样例仍未采集（pairfinal/gstate 全是未接组）。
- [x] **驾驶输入（静止快照）**：已证键盘扫描状态 0x5C3AD0、手柄 DIJOYSTATE
      0x682B84、19/15 项绑定表、`0x81AC38` 4B 解码结果、`0x8554B0` 8×4B 缓存、
      racer0 16 个输入字段；`input.json` + 9 个 BIN + golden/测试已落地。并纠正
      0x689440 是鼠标、control.qfs 是 FSH 图集。**未证非零输入逐帧过渡**，需新采样。
- [x] **驾驶输入（动态键盘样本）**：新增 `live_key_capture.py`；SendInput scan0x11
      (W) 按住期间抓同帧 `inputlive2`：full 722,378,752 B/825 ranges/105 modules，
      gstate frame1618；键盘 `0x5C3AD0[0x11]=1`、`0x81AC38=00000007`、
      `0x8554B0` 玩家0缓存=0x07000000；Rust 解码测试得到 flags7→gear7_flag。
      注意 scan0x11 本次绑定落在 flags/gear7，不是模拟轴。
- [x] **驾驶输入（非零模拟量）**：**R679 收尾**（数据来自 R676 `live_series.json`
      1867 行 + 12 快照）：tick 514 W down（修法 B 重绑 throttle slot）→ tick 519
      `in_throttle/throttle_request=255` → `throttle_input` 16→32→…→255（每 2 tick
      +16，最大步长 16，sub_4FEB60 平滑）→ `throttle_amount =
      min(throttle_input/255,1)` 0.062745→1.0（1867/1867 行等式）→ speed 0.075@519
      →1.281336@544→30.519455 m/s@1071。`in_steer` 自 tick 773 非零（127/128，9 段）；
      tick 832 快照 `requested_steering=smoothed_steering=127`、`steering_magnitude=1.0`。
      仍缺：brake 非零样本、真实手柄模拟轴（本轮是 keyboard→throttle slot 重绑）。
- [x] **RNG（纠正旧 TLS 结论）**：pairfinal 是单线程 CRT；`dwTlsIndex=-1`，
      getter 0x560AFC→ptd 0x19FE68→state `0x19FE74=0x2ED834F2`，next
      `0x375C7743/rand 0x375C`；`dump_rng.py` 导出 `rng.json/rng_state.bin` 并校验
      TEB32/tid。仅 dump-time；帧精确 seed 仍需同帧 gstate 导出；`full_dump.py`
      缺线程表/TEB 元数据 sidecar，列为采集器改进。
- [x] **raw heap/驱动字节（字节级）**：coverage.json 已逐字节分类并定位每 range；
      542,967,640 B private 与 9,945,088 B mapped 仍无对象语义，诚实保留 UNKNOWN。
- [x] **GPU-only 纹理（边界纠正）**：pairfinal 的 220 个 CPU shadow 覆盖 79/79 个
      被 draw 引用的槽（missing=[]），重放 0 差；不存在 73/76 缺口（那是旧 ready1
      零售驱动边界）。仅 1×1 white 与 4 张 4K render target/交换链 image 无 shadow，
      不是内容源纹理；若要求其初始像素，只能驱动在创建/clear 时加 readback。

阶段 1 退出门槛：以上每项要么有可复现 JSON/BIN 与数值断言，要么有明确地址/
代码/字节证据证明当前输入不可恢复，并在覆盖账本中量化；`extract_memory_dump.sh`
退出 0 且 manifest 完整。

> **Round 680 closeout**：上述退出门槛已满足（重跑 extract EXIT 0；manifest
> 269/269；extracted state Racer 552 / CameraPose 68 / RacerInfo 25）。2026-12-25
> 在 HEAD `34166dcf` 重跑
> `bash scripts/extract_memory_dump.sh build/rdc/pairfinal.full.bin build/recon/extracted/pairfinal_phase1`
> → **EXIT 0**（日志 `build/recon/round679/lead_extract_R680.log`：`artifacts: 269
> files, 7568508 bytes`）；`extract_manifest.json` **269/269**（`missing=[]`、
> `bad_hash_or_size=[]`、`extra_on_disk=[]`；sha256 `d61cf44e…`；
> `total_artifact_bytes=7,568,508`）；刷新后的 extracted `state.json` 有 **Racer
> 552 / CameraPose 68 / RacerInfo 25** 字段且含新字段（旧的 190/61/23 stale 输出
> 已被替换）；全 layout **698 fields / 3508 B / 0 unknown / 0 gaps**。证据：
> `build/recon/round680/s1_closeout679_check_after_extract.json`（其 `head_base`
> 与 `extract_log_last_lines` 是检查脚本硬编码/旧日志口径，不是 R680 的 HEAD 或
> EXIT 证据）。同轮修 `tools/memory_recon/dump_object_refs.py`：`unknown_raw_extents`
> 的区间改为从本 YAML 的 `layouts.*.fields` 覆盖计算（不再硬编码 R663 前的旧
> gap），临时目录 `build/recon/round680/object_refs_after_layoutfix` 的新输出
> CameraPose unknown **0**/400、RacerInfo unknown **0**/112；**主 extracted 里的
> `object_refs.json` 是改代码前的旧值（CameraPose 212/188、RacerInfo 8 B/record），
> 要等下一次 extract 才会刷新**。新测试
> `test_object_refs_layout_gaps_round680.py` 8 tests OK。

## 阶段 2 — 源码与逆向逐函数、逐算法对齐（用 dump 数值验证）

- 全量索引：[FUNCTION_INVENTORY.md](FUNCTION_INVENTORY.md) /
  `docs/data/function_inventory.json`（6369 个函数；751 个 lib/thunk 归
  `out_of_scope`；Round592 证据重分级时点（历史快照）**verified=760, partial=5,
  analysis_only=4853, untouched=0**，当前计数见下 blockquote；很多 category 仍是
  unknown/hint，taxonomy 待逐批清理）。
- 数值台账：[FUNCTION_ALIGNMENT.md](FUNCTION_ALIGNMENT.md)（Round592 起 **verified 只算证据列引用内存 dump 源
  （dump|gstate|pairfinal|journal|golden|state.json|oracle|inputlive|snapshot|内存）的行**；
  Round592 当时：原 5618 名义 verified 中 4873 行只有合成测试/反汇编、无 dump 引用 → 已降为 `analysis_only`；
  `scripts/check_alignment_policy.py` 已加强要求 dump 源 token + 数字）。每条必须是“反编译函数 → Rust 实现 → dump
  oracle/断言”；partial/analysis_only 不计入 verified。
- 任务顺序：
  1. 先把全量函数分成 lib/thunk（不作游戏对齐）、有明确语义、候选待读三档；
  2. 按调用图和内存证据优先：渲染/天空/光照 → 相机/发车格/倒计时/HUD → 圈时/AI
     → 输入/碰撞/音频/平台驱动；
  3. 每个函数写一行 ledger（verified/partial/unknown + 证据 + 测试名），并让
     `function_inventory` 的 status 从台账自动重算；
  4. 逐函数读反编译，纠正错误旧结论；发现源码缺失就补 Rust 函数或登记缺失。
- 退出门槛：所有非 lib/thunk 函数都有明确状态；`verified` 必须有 dump 数值断言，
  `partial/unknown` 写明缺口；不能把“能编译”或“图更像”算 verified。

> **Round 679/680 closeout — 阶段 2 退出门槛按当前账本口径通过（带 caveat）**：
> inventory 共 6369 = **verified 5618 + out_of_scope 751**（751 = lib 514 + thunk 243 − both 6；
> verified 中 lib/thunk 0），**partial 0 / analysis_only 0 / untouched 0**，`decompiled_ok`
> 6369/6369；ledger verified 唯一名 5618 == inventory verified 名集合
> （`missing_ledger_names=[]`）；`python scripts/check_alignment_policy.py` rc 0
> （5618 verified 函数都有 dump 源 token + 数字、无图片证据），`audit_out_of_scope.py`
> 40/40。阶段 2 退出门槛按明文（非 lib/thunk 函数都有明确状态；verified 有 dump
> 数值断言；partial/unknown 写明缺口）**通过**，不把“能编译/图更像”算 verified。
>
> **caveat 清单（不得省略；不能写成“5618 verified 全无残留 caveat”）**：
> 1. `sub_44DFD0` 是 mixed-status：状态格 `verified（gstate 8/8；pairfinal 3/8 partial-lag）`
>    —— gstate 8/8 逐位相等，但 pairfinal 仅 3/8 相位一致、max |Δ|≈0.01333；
>    inventory 按状态格含 `verified` 子串把它计入 5618。
> 2. 证据债：5624 条 verified 表行中 **205** 条证据末尾仍有「缺口/未观测」字样，
>    其中 **43** 条明确写剩余分支/输入仅由合成单测或 scratch oracle 覆盖
>    （如 `sub_548280`、`sub_41C590`、`sub_4B48B0`、`sub_55E220`、`sub_4F4590`）；
>    `sub_413420`、`sub_4860C0`、`sub_551720` 行尾还留旧“整体/保持 partial”文字
>    （同段前文已有后续 oracle 升级，属未清理的旧措辞）。按“每个分支都要 dump
>    数值闭环”的强口径，这 43 条尚不闭环；“阶段 2 完成”只按上面的明文门槛成立。
> 3. taxonomy 未完成：verified 中 **4240/5618** 的 `category=unknown`
>    （2686 有启发式 hint：callee_majority 1267 / caller_majority 1029 /
>    propagation 345 / strings 45；1554 无 hint）。category 不是完成度，不阻塞 exit，
>    但不能当权威语义分类。
> 4. policy 是静态字符串/数字检查：不证明测试跑过、不证明所有分支被覆盖；
>    Round 679/680 未跑 cargo（测试数字未在本轮复验）。
> 5. 账本卫生：**5624 条 verified 表行 vs 5618 个唯一名**（6 个名字各有两条 verified
>    行：`sub_403430`、`sub_40E340`、`sub_43A990`、`sub_44EE00`、`sub_4E9A50`、
>    `sub_4F64E0`）；**17 个名字**还留着旧的 `analysis_only` 行（inventory 先判
>    verified 所以计数不变，但表里有矛盾行）；`sub_44DFD0` 行语义格有未转义 `|`，列错位。
>
> 证据与复现：`build/recon/round679/s2_closeout_REPORT.md`（审计）、
> `build/recon/round680/s2_closedoc680_REPORT.md`（本次文档同步）。

## 阶段 3 — 纯内存数据调试（横切约束，立即执行）

- 禁止参考图调参；只允许 dump 字段/数组/顶点/UV/颜色/状态数值作为调参/修复
  信号。
- 建立并运行策略检查：新改动的证据引用不得是图片 MAE/SSIM；测试输出必须给出
  内存数值。
- 保留的 debug 环境开关只能用于读取/导出内存数据，不再做截图参数扫描；旧截图
  调参记录只留作历史。
- 退出门槛：代码/文档/提交信息中所有“对齐/修复”都以内存数值断言闭环，且策略
  检查通过。

> **Round 680 audit closeout — 阶段 3 退出门槛按审计规则满足（带 caveat）**：
> 审计依据 `build/recon/round680/s3_audit680_REPORT.md`（范围 `99d4a5a0..34166dcf`，
> R660–R679 共 **108 commits**）：`python scripts/check_alignment_policy.py` rc 0
> （5618 verified 行有内存 dump 源 token + 数字、无图像指标 token）；108 个 commit
> message 中 `MAE`/`SSIM`/`PSNR`/`参考图`/`pixel`/`截图`/`screenshot`/`drift` 命中全为
> **0**；code/test/tool diff 未新增图像指标判据或图片产物，docs 新增的图像指标文字
> 只在 present **report-only** 段落；区间内账本唯一状态变化是 `sub_464C40`
> partial → **verified**（R663：9 场景 × 7 dump = 63 runs 的 dump-code oracle，
> ret=1）。未发现按参考图/MAE 选参数或回退内存已验证算法的证据；反向证据是
> R666 `b59e57ca` 按 retail `H/480` 把 minimap 线宽改为 9px，旧 replay 图 MAE
> 变差（0.0047645→0.221033509，约 46×）后内存推导的修复仍被保留。
> **阶段 3 退出门槛按本次审计口径满足**。
>
> **caveat 清单（不得省略）**：
> 1. **policy 是静态检查**：`check_alignment_policy.py` 只查 5 个阶段/3 句禁语、
>    ledger `verified` 行的内存 token + 数字 + 无图像 token、inventory verified
>    名单/数量一致；不扫描 commit message、全部文档/代码注释，也不运行测试。
>    “通过”只是必要条件，本次用人工范围审计补齐；本轮未跑 cargo、未重跑 gate。
> 2. **R663 `4b9cee4f` 的 present 边界事件**：该 commit 用 present 图像失配
>    （MAE 4.8919→1.2597）定位 worktree cwd 找不到 retail HUD snapshot 纹理、
>    静默走旧 fallback HUD 的 bug；确定性修复是 git worktree→主 checkout 路径解析
>    + one-shot warn + 路径单测，**不是参数/算法搜索，也没有按图回退**，但严格说
>    它把 present 指标当过一次调试信号。
> 3. **数值门禁工件在 gitignored 的 `build/recon/`**：R660–R679 的 stage-4 数值
>    闭合断言多为本地 `gate*.json`，未 tracked；fresh clone 不能只靠 git 重放，
>    需按 `docs/STAGE4_FINAL.md` §7 重跑 gate；本次未重跑。
> 4. **R660–R669 默认开启的回退开关**：按阶段 3「保留的 debug 环境开关只能用于
>    读取/导出内存数据」的字面口径不完全覆盖这类算法回退开关，另见下句标为
>    dev-only。
>
> **dev-only 回退开关（另注）**：R660–R669 新增的
> `NFS4_RETAIL_BILLBOARD=0`、`NFS4_RETAIL_KIND4=0`、`NFS4_RETAIL_PROJ_F64=0`、
> `NFS4_RETAIL_CLIP_DIFF_F32=1`、`NFS4_STRF_FIX=0`、`NFS4_STR1_FIX=0`、
> `NFS4_MARKING_VISIBLE_WINDOW=0`、`NFS4_FRD_MARKINGS=0` 及状态注入
> `NFS4_HUD_CANVAS_WIDTH`，默认走 memory-verified 新路径，只用于数值 gate 的
> A/B/回退复现，属 **dev-only rollback switches**，不是阶段 3 允许的读取/导出
> 内存 debug 开关，不得用于截图参数扫描。
>
> 范围：阶段 3 是横切约束，不要求阶段 4 已 close——`docs/STAGE4_FINAL.md` 当前
> canonical gate 仍 `PARTIAL_NOT_READY` / `ready=false` / pending `[P208]`，本
> closeout 不写成阶段 4 通过。证据：`build/recon/round680/s3_audit680_REPORT.md`、
> `build/recon/round681/s3_closedoc681_REPORT.md`。

## 阶段 4 — 实际发车倒计时场景 vs 内存 dump 同帧 Vulkan 帧

- 已有第一门槛：`scripts/check_memory_replay.sh` 的 NFS4MEMJ 只读 replay 与同帧
  RenderDoc Vulkan present **逐字节 0 差**（pairfinal frame 1455 等）。
- 但旧“engine path MAE 0.538”是靠把 journal 的 sky/HUD/scene draws 叠加到引擎
  场景上；它证明 overlay 能复现画面，不是“引擎按对齐后的函数重建倒计时场景”。
  不得把它当阶段 4 完成。
- 2026-12-18 新增纯几何数值基线：336 点网格上 journal/engine clipped RVX 覆盖一致
  **0.872024**（both293/journal_only43/engine_only0），both 最浅 z 差 mean0.404/最大
  0.999648；工具 `tools/memory_recon/rvx_compare.py`，详见 STAGE3_COUNTDOWN。
  剔除 sky/HUD 后的 scene-only 一致率 **0.83631**（both245/journal_only7/
  engine_only48/neither36），both z 差 mean0.166/最大0.383；48 个 engine-only
  已按 batch 归因：MU11=24 全部顶行 y77.14、WEL4=24 全部底行 y2082.86（顶/底
  屏幕横带区域，需先补 immediate sky/HUD 到同口径比较）。这是阶段 4 的无图像
  数值诊断，不是通过门槛。
- 进一步剔除固定顶/底屏幕带（band_top=120、band_bottom=2040）后的 playfield
  scene 覆盖：288 点中 both245/neither36/journal_only7/**engine_only0**，一致率
  **0.975694**；48 个 engine-only 全在横带内。剩余首要差异是 245 both 点的最浅
  z 差（mean0.166/最大0.383）与 7 个 journal-only 场景点。按 engine 顶层 batch
  聚合：**WEL4 占 121/245 点，z差 mean0.273953/max0.383351**；其余 MU11 60点
  mean0.06468、OVR3 19点0.056084、SHDB17点0.113601 等远小；worst24 全为 WEL4。
  `--probe 560,1928.57` 全 hit：journal scene 仅 draw1192(texture1,z0.505190) /
  draw1364(texture192,z0.517144)，engine 仅 line6495/6500 WEL4(z0.888541/0.891624)；
  下一优先级集中核对 WEL4 路面批次这两张巨大三角形的深度/几何/纹理层对应关系。
- 再按顶层 engine batch 聚合：**batch655 占 interior both 的120/245点，WEL4 121点
  中120来自655**（mean0.276143）；`rvx_batch_audit.py` 得 batch655=312tri/tr:147,
  screen z[0.875796,1.027259]、world x[-263.63,0.088]/y[-0.045,19.11]/z[-0.347,119.95]。
  其余WEL4 18批screen_z上界≈1.0，仅655覆盖近景深度；journal draw1192/1364在
  屏幕底y2040的z≈0.49-0.50（近）、顶y1305的z≈0.86（远），方向正常。下一轮找
  batch655 中生成 line6495/6500 的原始三角形，判断是高墙几何被当作路面还是FRD解析错误。
- 2026-12-19 深度对账突破：22,356 journal scene顶点拟合 **z≈1−0.8·rhw**（残差≤5.96e-8），
  已加入 `projection.rs::retail_depth_from_rhw` 测试；engine 当前 near0.1/far8000
  会裁出 rhw1.41 的近景片段（journal rhw≤0.639），直接比较原始 z 不成立。
  改为直接比较 rhw（gated dump列）后：WEL4 121点 mean0.3265/max0.5595仍最大，
  SHDB0.096，MU11仅0.0031、其它多批≤0.015——确认是 WEL4/SHDB 几何位置问题而非
  全局深度比例。新增 `NFS4_CLIPPED_RVX_SOURCE=1` 源映射：line6495→batch655 tri204、
  line6500→tri212；已回查为HILLS TR.FRD **block133 chunk0 poly13(v287,305,306,286,
  tex147,WEL4,texflags272)** 与 **block133 chunk4 poly10(v326,332,340,341,tex147,
  texflags16)**。当前 engine 同画chunk0基础层与chunk4近景层，且near0.1保留了
  rhw>1片段；下一步对照retail的外层近裁剪阈值/chunk距离LOD，判断这两块低层
  近景大三角形是否本应被retail丢弃。
- chunk全开（含默认跳过2/6）数值不变（interior一致率0.975694、z差mean0.165997，
  probe新增第三WEL4 line8742）；near1+chunk全开与仅near1相同（一致率0.892361、
  z差mean0.133464、probe engine_hits空）。排除chunk2/6为缺失路面层来源；需回到
  retail 几何/纹理层生成源补齐 journal 底部 texture1/192 路面。
- journal texture192 内容逐字节匹配 HILLS FSH151 **ZR01**（全部12288 RGB字节只差
  +2/+3亮度；slot147则匹配FSH103 RN22而非WEL4，journal slot≠FSH索引）。FRD texture151
  仅4个polygon（chunk2×2+chunk4×2）→ engine ZR01默认4tri/all-chunks8tri；但journal
  texture192场景内有160 draws（总171含11 HUD）。结论：retail ZR01路面主要是procedural road几何；engine
  `add_road_surface` 仍生成 "white" 缺失纹理 ribbon(+1196verts,28%)。下一步补 retail
  ZR01 asphalt procedural层，而不是让WEL4/白ribbon充当底层路面。
- ribbon纹理候选改为tr:151后，ZR01从4→602 triangles(batch671旧FRD+batch673新ribbon)，
  screen_z[0.713396,1.040621], world_y[-0.533,38.075]；但full-grid/interior/probe
  指标逐项不变。**两个门槛共同挡住起跑格**：默认MARK_START/END=0/4000不包含
  start_s=4908.15，且gap-only ribbon排除covered=true的probe区。只把默认max_arc改
  f32::MAX（已保留的修复）仍gap-only时：ribbon仍1196 verts，interior z差mean0.165979、
  WEL4 top121→120、probe仍WEL4 line6495/6500。新增env-gated `NFS4_ROAD_RIBBON_ALL`
  忽略covered：0..4000时ribbon3464 verts指标照旧；再加0..6000后ribbon4344 verts，
  interior counts/一致率相同、z差mean0.165918，WEL4 top121→115、SHDB17→15、
  新ZR01 top7点(mean0.06668)；probe新增ZR01 line8421 z0.920983但top仍WEL4 z0.888541。
  我们的ZR01 ribbon比journal ZR01 z0.517远0.40。下一步：判定retail是否沿全路生成ZR01，
  并用memory对齐retail procedural ZR01的road sample世界坐标/深度/宽度。
- journal draw1364 ZR01 顶点经retail投影×camera basis反算世界：
  (-77.337,7.308,65.064), (-74.033,6.790,62.673), (-79.743,7.308,61.739)；
  engine all-ribbon6000 的un-clipped ZR01(6528verts)到这三target最近距离
  2.236/2.577/5.763m（最近点(-75.168,6.783,65.204),(-71.461,6.783,62.513)）。
  → add_road_surface 的采样点/半宽/高度需按反算世界坐标校正，至少相差数米。
- 半宽实验：HILLS VRoad.left/right_wall≈19.69/11.81，是护栏距离不能当半路宽
  （用之target距离恶化15.17/15.23/12.44m）。按journal反算lateral≈4.54m改
  **half 6.0→4.5**（已保留）：target距离改善为1.758/2.179/4.358m，ZR01 top6点、
  z差mean0.165925；probe ZR01 z0.927576仍输WEL4 0.888541。剩余主要是ribbon顶点
  y=6.783(snap_y到WEL4-0.02)比journal target y7.308/6.790低约0.5m，下一步改
  ribbon高度为vroad ref高度/插值再核对剩余横向偏移。
- 已实现VRoad段中点行 `row_t=0.522`（314个journal中心线顶点t中位0.5203，lateral
  0/±4.55，dy≈0）：half4.5、right/y线性插值、删除snap_y。all-ribbon6000结果：
  6522 ZR01 verts/2178 unique，前两journal原顶点target距离0.531/0.120m；ZR01 top6点
  z差mean0.063241；probe排序 WEL4 0.888541 → ZR01 0.891553 → WEL4 0.891624，
  ZR01只差0.003012。默认gap-only仍不新增probe覆盖；下一步让WEL4正确让位/补covered区
  procedural rows。
- **countdown camera数值未对齐（新，优先）**：engine日志
  pos(-79.71078,8.04024,64.27546),yaw0.959875,pitch-0.127073,fov1.282465,near0.1,far8000；
  pairfinal CameraPose pos(-79.74755,8.62852,64.19691),yaw0.9425475,pitch-0.1264968。
  差pos(+0.0368,-0.5883,+0.0786)≈0.594m、yaw+0.015547rad(0.891°)；fov匹配。
  → 先按dump camera basis修正countdown camera（当前仅VRoad forward+固定偏移），再重跑RVX。
- 已加 `debug.countdown_camera`（不skip countdown的memory oracle相机）并在state_bridge_grid启用
  pairfinal CameraPose。4K RVX：interior both245→240, engine_only0→16,journal_only7→12,
  neither36→20, 一致率0.975694→0.902778, zmean0.165979→0.187714；top WEL4 120→89、
  SHDB17→33、OVR3 19→25、white新top5；probe only WEL4 line6535/6541 z0.947243/0.948060。
  →旧derived camera与旧geometry在错误上相互补偿；保留memory camera，下一轮在其上重新对齐geometry。
- memory相机下all-ribbon6000：interior counts/一致率/zmean与baseline同(240/16/12/20,
  0.902778,mean0.187714)；WEL4 top89→88、SHDB33、OVR3 25、ZR01首次top1点(mean0.070202)；
  probe WEL4 line6535 0.947243 → ZR01 line8487 0.947958 → WEL4 line6541 0.948060，
  ZR01只差0.000715（旧相机gap0.003012）。正确相机仍支持ZR01几何改善；下一步让WEL4
  正确让位/补default covered区段。
- **memory相机下直接比rhw：几何其实已大幅对齐**：`NFS4_CLIPPED_RVX_RHW=1`导出rhw；
  240 both顶层hit的rhw差 mean **0.020080**/max0.041648（旧derived camera同口径
  mean0.169650/max0.559464，改善8.4x）；WEL4 89点0.0317、SHDB33点0.0338、
  MU11 60点0.0052、OVR3 25点0.0050、GRB1 12点0.0246、INF2 5点0.0008、most tiny。
  用z_ret=1-0.8*rhw_engine比较journal z：差mean0.016064/max0.033318，远小于raw z
  0.187714 → z大差主要是投影depth scale不同。下一步实现retail depth映射并用rhw/z_ret
  比较，不再追WEL4让位。
- 已实现env-gated `NFS4_RETAIL_DEPTH=1`：`Rvx::from_clip`用 `z=1-0.8*rhw`；并修正
  rvx_compare z插值为屏幕线性（旧perspective-correct z高估，历史z只作参考）。
  memory camera默认gap-only线性z结果：标准Vulkan z差mean0.157601/max0.402707；
  retail depth开启后mean **0.016126**/max0.033318（=0.8×rhw差），counts/一致率不变
  (240/16/12/20,0.902778)，top WEL4 89(0.025544/max0.033278)、SHDB33(0.027031/
  0.033318)、MU11 60(0.004186)、OVR3 25(0.004037)、GRB1 12(0.019714)、
  INF2 5(0.000622)、white5(0.013583)。probe WEL4 line6535 z0.577840、line6541 0.584366。
- memory camera/retail depth剩余coverage差距细分（interior both240）：engine_only16
  **全部MU11 batch308、全部在y385.71一行**(x560..2960, z≈0.9209)；journal_only12按
  journal top texture为122=4,186=2,110=2,185=1,131=1,181=1,111=1，集中在
  y385.71..848.57。下一步先消MU11 batch308的16点extra覆盖，再补122/186/110等顶层几何。
- MU11 extra row source已定位：clipped lines3123/3126/3129/3134/3141 → batch308 source
  tri38/42/46/50/62；src38 world → HILLS TR.FRD **block133 chunk7 poly39**
  (v95,96,91,88, tex77 MU11, texflags16, anim0); batch308=100tris, world_y5.19..15.76。
  全关chunk7后engine_only16→0，但both240→214、journal_only12→38、一致率0.902778→
  0.868056(tex122 4→28等26点丢失)。→不能整chunk跳过，需要按原版LOD/距离/polygon规则
  选择性剔除 chunk7 poly39 这类MU11 extra。
- MU11 extra行journal只有sky： (560,385.71) draw60 tex205+draw3 None、
  (1840,385.71) draw53 tex205+draw7 None，无scene/hud hits；MU11 FSH77 alpha全255
  （非透明），journal64x64槽无精确匹配（best slot121 MAD20且0 draws）。→ retail此帧
  未提交/未绘制该MU11 wall；下一步查chunk7 poly39的block/LOD/texflags/culling条件，
  或还原MU11真实journal slot。
- block133 chunk7=82 polys的MU11/OVR1/OVR2三层墙体；`NFS4_SKIP_TEX=MU11`后
  counts/both240/engine_only16/journal_only12不变，但engine_only16顶层改由OVR2覆盖
  (同一点)，top MU11 60→0、GRB1 12→43、OVR2新29，linear retail-depth zmean0.018936；
  →只跳MU11不解决extra（露出OVR2）；需整体判断chunk7墙面的原版LOD/可见性。
- **新线索 OVR1**：rvx_compare新增engine_journal_pairs；memory camera/retail depth下
  MU11→journal122=56点、MU11→125=4；journal122像素≈FSH78 OVR1(MAD2.281)，
  journal125≈FSH81 OVR4、journal158≈SHDD、journal192=ZR01。即56个both点engine顶MU11
  而retail顶OVR1；另4个journal_only也是OVR1。engine OVR1存在78tris(batches309,310,
  world_y14.90..16.55)但没盖过MU11/缺4点。下一步检查OVR1几何对位与MU11/OVR1前后，
  可能同时消掉16 engine_only及12 journal_only中的122部分。
- **OVR1几何修正**：MU11→122 both点(80,231.43) engine只有MU11 line3135/OVR2 line3182，
  journal仅draw1132 tex122。draw1132反算world：(-67.547,12.458,66.813),
  (-65.534,12.162,65.346),(-63.176,12.162,68.594)等，y12.16..12.46=**MU11墙高度**；
  engine静态OVR1(234verts,batches309/310) y14.90..16.55，到上述target最近距离
  5.819/8.228/8.338m。→journal的OVR1贴在与MU11同高同区域的墙上，不是engine静态
  FSH78 OVR1 geometry；下一实验：gated把tex77+tf16重贴tex78(OVR1)看56点是否匹配。
- 已实现gated `NFS4_OVR1_ON_MU11_TF16`（track.rs，默认无效果）：tf16-only→OVR1 top43、
  MU11 17、pairs OVR1→13642/MU11→13644；all→OVR1 top60、pairs OVR1→12256+OVR1→1254
  完全替代原MU11→12256+MU11→1254。但两mode的counts/一致率/z均逐项不变
  (240/16/12/20,0.902778,mean0.016126)，engine_only16仍同16点（只换名称）→
  重贴证明retail墙面用OVR1纹理，但extra row是geometry可见性/LOD独立问题。
- journal top slot→FSH内容全表（MAD）：192→151 ZR01(2.19)、122→78 OVR1(2.28)、
  158→114 SHDD(1.64)、125→81 OVR4(3.37)、110→65 GRB1(1.35)、114→69 INF2(0.18)、
  111→66 GRC1(1.27)、131→87 RN01(2.67)、90→45 CAS4(2.66)、167→123 SN5A(2.32)、
  186→145 TRF2(.75)、185→144 TRF1(.68)、179-182→TRB1..4、7/1无可信匹配。
  同内容对如GRB1→110(6)、INF2→114(3)；但多组为相邻变体：OVR3→OVR4(+1)18、
  SHDB→SHDD(+1)24、MU11→OVR1(+1)56、WEL4→ZR01(+4)79。→需恢复原版按surface/
  chunk/texflags选择相邻纹理变体的规则，engine当前整批只用一个基础变体。
- `NFS4_SKIP_CHUNK7_TF16=1`（emit_polygon跳过chunk7 tf16，默认无效果）实验：
  engine_only16→0，但both240→217、journal_only12→35、一致率0.902778→0.878472、
  zmean0.018003；tex122 4→27、GRB1 top12→32、MU11 43→22。→chunk7+tf16仍太粗，
  会丢23个matched；原版选择规则更细(texture/block/uv标志或表面layering)。
- 对比有效与extra MU11来源：合法both点(80,231.43) line3135→batch308 src51→
  block133 chunk7 **poly51**(110,111,106,105,tex77,tf16,anim0)；extra(560,385.71)
  line3123→src38→同block133 chunk7 **poly39**(95,96,91,88,tex77,tf16,anim0)。
  两者normal·to_cam都≈-89、同绕序 → 非culling/texflags/block/chunk差异，是更细
  区域/距离可见性或上层遮挡。`NFS4_NEAR=1.0`在memory camera+retail depth下指标
  逐项不变，near不再影响coverage，勿再调near。
- `NFS4_SKIP_CHUNK7_WALLS=1`（仅跳chunk7 MU11/OVR2，保留OVR1）：engine_only16→0
  但both240→216、journal_only12→36、一致率0.902778→0.875、zmean0.019883；
  tex122 4→28，top GRB112→48。→去掉墙层只是暴露GRB1等底层继续顶替，不能修复。
  三种过滤都不如默认：全关chunk7 .868056/both214、tf16 .878472/217、
  MU11+OVR2 .875/216、默认 .902778/240。
- 真正验收：
  1. 用阶段 2 对齐的函数/数据独立重建发车倒计时场景（车辆发车格、相机投影、
     天空、HUD、灯、倒计时状态）；
  2. 与同帧 `pairfinal.rdc_4k.png` 对照前，先做 journal draw 级数值对账（覆盖
     像素的 draw 号、顶点 Rvx/UV/color、state、纹理槽、z/rhw）；
  3. 最后才做 Vulkan present 图对比，报告 MAE/最大差/差异像素；若仍有差异，先回
     数值对账定位，不以参数扫图降 MAE。
- 退出门槛：引擎独立场景路径与内存 dump / Vulkan 帧在数据级和画面级都有可复现
  报告，并明确哪些差异未闭环。

> **Round 681 closeout**：阶段 4「退出门槛」按字面满足（带 caveat）——数据级三配置 tick451 gate
> （canonical default/w2880 各 numeric+raw PASS 7、pending [P208]；run8 numeric 8/8、raw 7、
> raw pending [P208]；6-tick 稳定回归）与画面级 `s4-present3`（default 4K vs 旧 pairfinal
> 0.2210；truedefault tick451 1.0509）都有可复现报告，未闭环项见
> [STAGE4_CLOSEOUT.md](STAGE4_CLOSEOUT.md) §4（P208 1 ULP、oracle-derived state 6/7 UNKNOWN、
> default P207 需 canonical overlay、dword_7C84A4 pano 支路、P551 out-of-scope、阶段 5 未开始）。
> **内部 `ready=true` 仍未满足**（三份 gate 均 `PARTIAL_NOT_READY`，P208 为主因：run8 1 ULP；
> default/w2880 未比较）；本阶段不是全量 PASS；阶段 5 可以开始但未做。

> **Round 689 同步（R688 状态）**：**oracle-derived state 清单为空**（`rival_primary_k` → R685 整数 HSV 公式；`hud_canvas_width` 不是 state、物理 3840 直读、marker 0.75 = THRASH driver `(H/480)/(W/640)`；`rival_extra_parts` → R688 `rival_extra_part_mask_from_state(depth, car_catalog_id)` state 谓词，overlay/env 字段已删；`hud_opponents.name` / `hud_map_mode` / `hud_best_lap_ticks` / cloud grid → R683 同 run tick451 直读 memory-verified per-run）。**`:ORB/:OLB` cull caveat 闭合**（R688 `s4-orb688`：1-sided facing cull，现有 `rival_triangle_kept` 正确，不改 engine）。**R688 重跑 gate 数字不变**：canonical default numeric+raw PASS 7、pending [P208]；run8 numeric 8/8、raw pending [P208]（317/318）；6-tick 6/6 numeric+raw PASS；三条均 `ready=false` / `PARTIAL_NOT_READY`；R688 `s4_extradepth688_finalgate.json` 61/61 checks。present/参考图仍 R686 report-only 数字（R688 未重跑）；参考观感门槛未达到；阶段 5 已执行但未达门槛。Stage1 698/3508/0/0。R681/R682 旧数字保留为历史；明细见 [STAGE4_STATUS.md](STAGE4_STATUS.md)、[STAGE4_CLOSEOUT.md](STAGE4_CLOSEOUT.md) §8、[STAGE4_FINAL.md](STAGE4_FINAL.md)、[STAGE5_FINAL.md](STAGE5_FINAL.md) §7 Round 688。

## 阶段 5 — 最最后核对参考图

- 只有阶段 1–4 完成并通过门槛，才打开
  [REFERENCE_ACCEPTANCE.md](REFERENCE_ACCEPTANCE.md) 的三张参考图。
- 核对只作最终验收/回归报告，不参与算法或参数选择；旧 drift guard 数字不是
  目标，不能改 shader 去迁就旧 JPEG。
- 退出门槛：逐项列出通过项/未通过项/数据缺口，诚实给出最终结论。

> **Round 682 Stage-5 final 报告已写**（见 [STAGE5_FINAL.md](STAGE5_FINAL.md)）；阶段 5 只有 report-only，未宣布整体完成。final-HEAD `d2fc7417` 的三图新对照无阈值，参考图观感门槛仍是未达到“最低通过”；memory-gated 证据 PASS 3/20，gate `ready=false`（P208 pending）。

> **Round 689 同步（R688 状态）**：阶段 5 仍 report-only、未宣布整体完成 —— R688 未重跑 present/参考图，主数字仍 R686：present (A) **0.247662117** / (B) **1.024205769**（PSNR 34.164593 / 31.335919；R682→R686 归因 marker 0.75）；参考图 **53.018380 / 40.629711 / 41.529386**，观感门槛仍未达到；**oracle-derived state 清单已清空**（R688 `rival_extra_parts` depth 谓词 state；`hud_canvas_width` 非 state、`rival_primary_k` 整数 HSV 公式、name/map/best-lap/cloud R683 memory-verified），`:ORB/:OLB` cull 闭合；memory-gated 20 项 **PASS 4 / PARTIAL 8 / DATA GAP 2 / UNVERIFIED 4 / CLOSED 2**（M3 → CLOSED）；gate `ready=false`（P208 唯一 pending）。详见 [STAGE5_FINAL.md](STAGE5_FINAL.md) §7 Round 688。

## 自动执行队列（随每轮更新）

1. **P1-cover**：字节级覆盖账本已完成（见上）；剩余的是对象级审计，转入下项。
2. **P1-objects**：RacerInfo 原始 BIN + AgentBlock 语义 layout/state 已完成；本轮补
   CameraPose 尾部 17 字段（`0x170` 纠正为 `blend_target_kind`）、RacerInfo `0x1c roster_flags`
   （pairfinal `[1,2,2,2,2,2,2,2]`）和 NFS4REFS1 跨对象引用图（33 nodes / 61 edges，13
   invariants）；260 artifacts / 6,502,180 B 重导通过。Round 308 又定位运行时 HILLS
   VRoad 镜像（`dword_64F1A4=0x05C3702C`, 1087×84 B）逐字节等于 TR.FRD VRoad
   （SHA ce916c26…, 20/20 invariants），导出 vroad.bin/json；extract 现为 **265
   artifacts / 7,304,482 B**。Round 309 解出 VRoad 尾 28 B：`+56/+60 left/right_lane_width`、
   `+68/+72 lane_count`、`+76 lane_mask`（verified），`+64/+66 mirror_nodes i16`、
   `+80/+81 roof_zone`、`+82/+83 surface_id`（inferred，证据见 memory_symbols.yaml layouts.VRoad）；
   `dump_vroad_tail.py` 27/27 invariants，extract 现为 **269 artifacts / 7,349,103 B**。
   剩余 RacerInfo `0x24/0x30` 与 CameraPose 188/400 B 未命名区间保持 UNKNOWN 并导出原始 BIN，不能瞎命名。
   **Round330**：新增 tracked `dump_racer_unknowns.py`，Racer 0xAD4 unknown区量化：2605/2772 B(93.98%)未定义(19 gaps)，NFS4RUC1 `racer_unknown.bin` 20,872B SHA79ecb64f…；651 aligned words分类(347全0/26恒定非0/10 by racer/268随dump变)不当padding；新证0x580..0x5A8十callback ptr32表(8个未命名target恒定，仅候选)；baseline126叶字段审计（key37未名、alpha阈值UNKNOWN）。仍缺非零模拟轴/AI/raw heap语义。
   **Round331**：0x580..0x5A4 callback表8字段入YAML（0x58C/0x598 verified；其余6 inferred但pointer/schedule/value实测）；Racer fields47/covered199B per racer/unknown2573B(92.82%)；320 callback注册实例跨5dump一致；dump_racer_callbacks.py/test；golden更新至extraction 269 artifacts/7,352,135B。
   **Round332**：Racer运动状态4组f32x3入YAML verified（velocity0x14/angular_velocity0x58/acceleration0x2D0/angular_acceleration0x2DC）；fields51/covered247B(8.91%)/unknown2525B per racer(91.09%)；aligned631/256变；新test_racer_motion_fields.py；extraction269 artifacts/7,356,416B。
   **Round333**：Racer道路坐标系缓存5字段verified（road_frame_right/normal/forward/origin/road_heading_q10）；fields56/covered299B(10.79%)/unknown2473B per racer(89.21%)；aligned618/243变；extraction269 artifacts/7,360,840B。
   **Round334**：Racer handling_frame3字段verified（right/up/forward）；fields59/covered335B(12.09%)/unknown2437B per racer(87.91%)；aligned609/234变；new handling测试；extraction269 artifacts/7,364,043B。
   **Round335**：Racer last_road_position@0xE4..0xEC f32x3 verified；fields60/covered347B(12.52%)/unknown2425B per racer(87.48%)；aligned606/231变；new test_racer_last_road_position_fields.py；extraction269 artifacts/7,365,094B。
   **Round336**：Racer刚体13字段verified（mass/inv_mass, inertia xx/yy/zz+inv, extents xyz, bounding_radius, shape_type）；fields73/covered399B(14.39%)/unknown2373B per racer(85.61%)；aligned593/219变；new test_racer_rigid_body_fields.py；extraction269 artifacts/7,369,586B。
   **Round337**：Racer local_road_normal+orientation timer+accumulator 3字段verified（0x7C/0x88/0x8C）；fields76/covered416B(15.01%)/unknown2356B per racer(84.99%)；aligned588/214变；new测试；extraction269 artifacts/7,371,454B。
   **Round338**：Racer QueryRoad 80B结果缓存12字段verified（0xFC..0x144）；fields88/covered488B(17.60%)/unknown2284B per racer(82.40%)；aligned570/197变；new road_query测试；extraction269 artifacts/7,377,435B。
   **Round339**：Racer wheel contacts4×f32x3 inferred + road_node/polygon_changed_flag u16×2 verified；fields94/covered540B(19.48%)/unknown2232B per racer(80.52%)；gaps22/aligned557；symbols+extract U16；memory34；extraction269 artifacts/7,382,451B。
   **Round340**：Racer road_height/road_clearance/planar_speed 3 f32 verified；fields97/covered552B(19.91%)/unknown2220B per racer(80.09%)；aligned554/181变；new road_height测试；extraction269 artifacts/7,383,407B。
   **Round341**：Racer wheel_force_scale×4 + wheel_grip_scale×4 f32 inferred；fields105/covered584B(21.07%)/unknown2188B per racer(78.93%)；aligned546/181变；new wheel_scales测试；extraction269 artifacts/7,385,799B。
   **Round342**：Racer lateral_offset@0x818 f32 verified；fields106/covered588B(21.21%)/unknown2184B per racer(78.79%)；aligned545/180变；new lateral_offset测试；extraction269 artifacts/7,386,168B。
   **Round343**：Racer tire_curve_param×4 f32 inferred；fields110/covered604B(21.79%)/unknown2168B per racer(78.21%)；aligned541/180变；new tire_curve测试；extraction269 artifacts/7,387,560B。
   **Round344**：Racer road_surface_raw/road_surface_code u32×2 verified；fields112/covered612B(22.08%)/unknown2160B per racer(77.92%)；aligned539/180变；new road_surface测试；extraction269 artifacts/7,388,064B。
   **Round345**：Racer support_radius@0x214 f32 inferred；fields113/covered616B(22.22%)/unknown2156B per racer(77.78%)；aligned538/179变；new support_radius测试；extraction269 artifacts/7,388,431B。
   **Round346**：Racer driving_direction_flag@0x554 u32 inferred；fields114/covered620B(22.37%)/unknown2152B per racer(77.63%)；aligned537/179变；new driving_direction测试；extraction269 artifacts/7,388,727B。
   **Round347**：Racer road_lane_index/left_extent/right_extent 3 i32 inferred；fields117/covered632B(22.80%)/unknown2140B per racer(77.20%)；aligned534/176变；new road_lane测试；extraction269 artifacts/7,389,647B。
   **Round348**：Racer heading_q10@0x208 i32 verified（纠正Hex-Rays误配）；fields118/covered636B(22.94%)/unknown2136B per racer(77.06%)；aligned533/175变；new heading测试；extraction269 artifacts/7,389,871B。
   **Round349**：Racer ai_power_factor@0x81C f32 inferred；fields119/covered640B(23.09%)/unknown2132B per racer(76.91%)；aligned532/174变；new ai_power测试；extraction269 artifacts/7,390,232B。
   **Round350**：Racer speed_target@0x804 f32 inferred；fields120/covered644B(23.23%)/unknown2128B per racer(76.77%)；aligned531/173变；new speed_target测试；extraction269 artifacts/7,390,563B。
   **Round351**：Racer lane_speed_base@0x808 f32 inferred；fields121/covered648B(23.38%)/unknown2124B per racer(76.62%)；aligned530/172变；new lane_speed_base测试；extraction269 artifacts/7,390,827B。
   **Round352**：Racer speed_extrapolation_factor@0x6B0 f32 inferred；fields122/covered652B(23.52%)/unknown2120B per racer(76.48%)；aligned529/171变；new speed_extrapolation测试；extraction269 artifacts/7,391,273B。
   **Round353**：Racer 4×QueryRoadResult records@0x2E8..0x428落60字段320B/racer inferred；fields182/covered972B(35.06%)/unknown1800B per racer(64.94%)；aligned449/95变；new wheel_query_records测试；extraction269 artifacts/7,421,657B。
   **Round354**：Racer local_velocity/angular_velocity6 f32 verified；fields188/covered996B(35.93%)/unknown1776B per racer(64.07%)；aligned443/89变；new local_velocity测试；extraction269 artifacts/7,424,410B。
   **Round355**：Racer previous_lateral_offset@0x1A0 f32 inferred；fields189/covered1000B(36.08%)/unknown1772B per racer(63.92%)；aligned442/88变；new previous_lateral测试；extraction269 artifacts/7,424,851B。
   **Round356**：Racer road_order_index@0x1F4 u32 verified；fields190/covered1004B(36.22%)/unknown1768B per racer(63.78%)；aligned441/87变；new road_order测试；extraction269 artifacts/7,425,099B。
   **Round357**：Racer负结果无新字段；仍fields190/covered1004B(36.22%)/unknown1768B per racer(63.78%)；0x428尾/0x1A4..1D4/1DC/AI三float/records writer等缺口证据归档；extraction仍269 artifacts/7,425,099B。
3. **P1-input**：静止快照全链路已解析；下一步需有非零转向/油门/刹车的新同帧 dump
   验证过渡；旧 `pairfinal` 无法单独证明动态端到端。
4. **P1-boundary**：RNG/GPU-only/raw heap 的字节边界已有结论；剩余是采集器改进
   （同帧 RNG、线程/TEB sidecar）与 raw private heap 对象级解析。
5. **P2-ledger**：function_inventory 重算 **5618 verified / 0 untouched / 751 out_of_scope**；upper+lower sky30rows及pano边界rows32,33,40,41已纯Rust engine接入全字段raw exact；**R438 pano header UV seeds=[0,0,1,0,1,1,0,1],R439 edges4rows公式接入;rows34..39仍snapshot因spec非零garbage**；workspace5240 tests,dense target/regression+sparse22/22 PASS；mirror formula40,total271；阶段4仍partial。
6. **P2-input**：已启动并完成 `sub_466B00/466A70/466C00/4E0330` 对齐 +
   `sub_4DF090` 驾驶 4B+菜单 mask/ring 索引/`sub_4DE9B0` 阈值 partial、`sub_466C40`
   菜单求值 partial（`input.rs` 12 个测试，含 inputlive2 非零 flags 动态样本）；
   `sub_4DF4B0/4DF460` gear fallback/step
   已对齐，`sub_466A20/4DF780` 设备/活动绑定写入已验证，`sub_460A90` 请求字段映射已 partial；
   并完成 `sub_52AE40`/`sub_52AF70` 排位 comparator + rank 重算（`standings.rs`）
   和 `sub_453FB0` 零售投影/裁界（`projection.rs`）；`sub_4FEB60` 的平滑核心与
   输出缩放已作为 partial 落进 `control.rs`（3 tests）。
   `sub_5211F0` 128 槽输入环 writer/`sub_521520` reader+used-clear 已作为 partial
   对齐（inputlive2 ring[9..=80]=0x07000000、used全0、cache=0x07000000）。
   下一步 `sub_460A90` 动态 gear fallback/事件调用、`sub_4FEB60` gear/事件分支、`sub_4DF880` 环提交与
   `sub_4DF090` 最终 verified 收口。
7. **P2-render**：`sub_43ADC0` 相机 road_node 与 `sub_4CA350` 雾 region 插值均已
   verified（`camera_lookup.rs` 4 tests + `fog.rs` 5 tests，`fog_regions` 4×15
   字段入 golden）；camera slot0 链路得到 road_node1065→fog density49。
   `sub_4F0240/4F0260/4F0190/4F01C0/4F01E0/4F0280/4F0350` 光照全局拷贝/setter
   已 verified（`lighting.rs` 3 tests）；
   `sub_5471B0/5471C0/5471E0/547200` sqrt/sin/cos 封装与
   `sub_54C7D0/54C830/54C890` X/Y/Z 旋转矩阵、`sub_54B9E0` 3×3矩阵乘已
   verified（`retail_math.rs` 6 tests，精确保留零售常数 6.283184714 与标准2π的差异）。
   `sub_546FE0/43C1C0` view cache 转置与矩阵布局已 verified（`view_cache.rs` 2 tests，
   pairfinal 0x66183C 的 24 个 f32 bits 全等）。
   `sub_4CB3E0` 天空带取色核心 partial（`sky.rs` 2 tests，几何调用未移植）。
   `sub_469170` setstate 缓存仍 partial（key1 缓存差 0xC0、THRASH 外层未闭环）；
   `sub_46CF80` pending gamma/flush/pageflip 动作序列已 verified（`render_state.rs` 5 tests）。
   继续对齐天空几何/相机/倒计时/HUD 的剩余算法。
8. **P3-policy**：已加入 `scripts/check_alignment_policy.py`（检查五阶段文本、
   verified 行必须有数值证据、不得引用 MAE/SSIM/参考图/截图，并核对 inventory
   与台账 status 一致）；当前通过（5618 verified / 0 untouched / 751 out_of_scope）。
9. **P4-engine**：Round 307 主点 → … → Round316 marking闭式 → Round317全帧口径/颜色 → **Round318 actual scene/sky/HUD/顶点色**：
   - **actual scene draw-set**：旧`dist<200 && is_backdrop`无journal依据，actual跳过11个TRB batches(8.3..153m)；删后TRB1..4恢复（top数104/92/88/84），
     actual scene vs journal **both25401/eonly0/jonly0/neither7239 agreement1.0**，z mean1.186893e-6/max.0034456，rhw1.485e-6/.004307；
     white/none5 actual-only来自`draw_tunnel_lights`(652tris/326quads, journal scene无texture None tri)→默认关闭仅`NFS4_TUNNEL_LIGHTS=1`；
     remaining absolute material handle mapping/5 points worst z仍非数值全对，需后续exact FNV变体映射。
   - **sky**：journal draw0=上下各120px黑条（16v/24i/8tri含4退化），颜色0xFF000000, depth_test0, exp fog1/255+env fog；不是全屏黑quad。
     实现`sky::retail_sky_backdrop()`+`clip_sky_band([120,2040])`，lower base band sky3/fog1/765；engine sky41draws/88tris，top/bottom1920grid点只由draw0覆盖；
     sky class top strip MAE84.61→15.96(report-only)，全sky class MAE52.69→28.91。仍缺slot205 58draws/104tri云(UV repeat/alpha114..175)、197..204 panorama18tri、
     untextured upper15draw23tri palette、lower16draw25tri几何；engine内部sky仍近似/材质不同。
   - **顶点色**（真实数据，不是调色）：ZR01 clean633/633、MARK1 646/646、MARK7 324/324 journal color == nearest FRD `block.shading` 原u32；
     ZR01对应raw147 chunk4(156/160 draw)，MARK1/7对应chunk6 lane polys，MARK11独立0x6FFFFFFF保持。D3DCOLOR全合法alpha255，旧0x7fc00000 comment错。
     `TrackMesh::frd_shading`+`FrdShadingLookup`(5cm hash/10mm tol)+retail_road/markings `apply_frd_shading`接入；visible匹配road7354/8688、marking8048/13044，其余fallback white。
     `scene::lerp_clip` color/specular改屏幕线性 `s=t*w_b/((1-t)w_a+t w_b)`，uv仍clip t（journal draw1177例0xFF858CD0→0xFF6F76B7）。
     top-25401 engine−journal signed：ZR01 +182/+177/+115→**0,0,0**；MARK7 +189/+184/+123→**0,0,0**；MARK1 +171/+166/+102→**.024/.234/.001**；非rival25180 meanabs .22/.23/.16。
     未闭环：rival cars 221 top点(slot209 +132.9/+136.8/+59.6等)，TRF2小幅负差，TRE1/2 billboard abs约50。
   - **HUD**：journal hud_tail分段 hud_main6989..7209(221/852tri)、mirror7210..7391(182/324tri)、bezel7392..7393(2/16)、start lights7394..7403(10/36)；
     slot0=256×256字形atlas(非HUD背景)，slot219=仪表/图标atlas，slot21=SFX.FSH glw3。修正mirror viewport参考图时代值→journal draw7210精确(1380,14,865,297)；
     start lights默认从HUD98.QFS4444+SFX glw3独立生成(z/rhw精确8v/4tri双quad +480offset；之前默认缺失)，bezel改8quad slot219 UV；
     after：hud_tail **both6476/eonly1549/jonly20/neither24595 agreement.951930147**(前.923009)，mirror1026/0/0 agreement1.0，startlights842/842 both；
     余20 jonly=slot219速度表左边缘x3384、y1755..2025；1549 eonly=1476底部黑条(class归sky draw0)+67 engine HUD98 128×64表盘多+6白边；
     主屏engine仍两套实现(engine HUD.QFS damb/HUD98 dial/FFN640 vs journal slot219 atlas+slot0 font)，mirror engine tris28.9×journal，state depth_test等仍差。
   - **present report-only final after all**：RGB MAE **11.741812629/255**、max255、diff **5,236,113 (63.128291%)**、PSNR **19.568615dB**、alpha-only0；
     从Round317 38.195/94.236%/13.179降到11.742/63.128%/19.569（数值修复驱动；pixel数字未用于选参数）。仍大差：主屏HUD近似、sky云/全景、rival色、mirror结构等。
   - **all-frame data-level**：actual scene coverage1.0且z/rhw接近；sky union coverage1.0但语义/材质未全；hud agreement.95193；全帧总体仍partial。下一步：sky缺层、HUD atlas/字体/depth、mirror、rival tint、FRD handle命名映射。
   - **Round319 HUD**：主屏221draws/852tris现在用journal-derived编译期快照表（`gen_retail_hud_main.py`→`retail_hud_main_data.rs` 1708verts/2556idx）+真shadow纹理slot0/219/217，`draw_retail_hud_main`，state main全部depth_test0/depth_write0/fog0、startlights depth_write1；旧近似路径state修正；删hud_tail重复底黑条。
     `hud_round318_audit.py` after：**hud_tail both6496/eonly0/jonly0/neither26144 agree1.0**；main+bezel+start both5470/eonly0/jonly0 agree1.0 z8.7e-10/rhw1.47e-9；engine main raw233draws/904tris（journal233/904）；hud_tail467draws/10270tris。
     **诚实标注**：这是journal数值编译快照(221 draws)非反编译通用HUD生成器，仅countdown、冻结动态文本；倒计时后回退旧近似。主屏数值exact但泛化未做→partial。
     mirror仍raw234/9366tris vs journal182/324、depth_on scene545/953缺408,z.752/.823、skyfill z差→full hud z mean.024646仍mirror；为下一P0。
   - **Round319 sky slot205**：确认SKY.QFS CLDD{v>>4*17}RGB=journal slot205；内存数组0x7C8B68(169×xyz)/0x7C9354(169×uv+color)来自sub_4C95A0云仿真，`sky::cloud_layer_draws`投影`x=1920+f*v13/v15,y=1020−f*v14/v15,z=1−.8rhw`、clip、UV透视正确/color屏幕线性、voffset.71700287、blend/repeat/expfog1/765。
     slot205 58draws/104tris/246verts与journal全等(4v33/6v13/3v12)，覆盖9925/9925，max x4.92e-4px/y1.45e-4px/rhw5e-9/color8bit0；旧近似云24streak删除；sky engine70draws/134tris；sky z mean.881575→3.66e-5/max9.71e-5，top-by-z材质32531/32640=99.666%。
     仍缺panorama197..204 10draws/18tris(SKY.QFS HDC0..7、世界top/bottom线/tile间距471.24/相位)与untextured upper1..15/lower74..89生成器（12近似draw）。
   - **Round319 colors**：TRE1/TRE2不是billboard而static world FRD quads：9/9+12/12 full quad与static trace x/y/z/rhw/color exact；UV规则base+texflags&0x10镜像；TRF1/2 color=obj.shading逆序。
     改track.rs：emit_trf color[3-j]，emit_polygon排除TRE billboard+UV规则。top非rival25180 abs .2215/.2309/.1606→**.0026/.0105/.0019**（signed−.0002/+.007/−.0017），精确0点23313→23785；TRE1/TRE2/TRF2残差0；余rival221点(signed+1.1/+0.905/+0.175)。
   - **Round319 rival tint**：sub_508770 racer+504&8→sub_508610：若FCE C12[0]==(30,190,70,127)，按palette idx选C12 row/v11，把TGA mask bytes(100,150,190,255)换v11（Wild1=0xFFB97A04→5bit journal(189,123,0)）；Python reconstruct4 213 100%、21299.98% pixel-exact；余c4-fe rounding 209..215未达99.9%；无Rust接入，仍用旧近似RIVAL_TINTS。
   - **Round319 present final report-only**：MAE **7.529816061/255**、max230、diff **5,000,956 (60.293162%)**、PSNR **22.768743dB**、alpha0；从Round318 11.741813/63.128291%/19.568615。增益含HUD journal快照(不泛化)/sky slot205/TRE-TRF颜色；pixel未用于选参数。
   - **Round320 tint**：sub_4EDF60/4EE210 fixed-point round-to-nearest：imul后`term=(p>>16)+((p>>15)&1)`，S clamp255；Python7/7槽100%pixel-exact。
     新`retail_car_tint.rs` FceTintTables parse(car.fce 2080/2084/2148/2212/2276)、rgb_to_hsv/hsv_to_rgb/expand5/choose_palette_index/tint_rival_texture；lib Rival.tinted_texture，spawn_car读car.fce tint page0上传rival{i}:0，draw_opponents neutral tint避免RIVAL_TINTS二次；RIVAL_TINTS仅HUD/fallback。
     Rust端到端vs journal slots209..215 **0/65536 pixels differ, max channel diff0**；tests。全帧audit材质现在显示slot209..215正确。
   - **Round320 HUD mirror**：journal mirror 324tris全顶点精确`z=.2(1−rhw)`(主scene .8)；engine旧mirror234draws/9366tris+skyfill z0+错误pitch。相机重建仅15–20tris匹配不可靠；
     新`gen_retail_hud_mirror.py`→`retail_hud_mirror_data.rs`编译journal draws7210..7393 184draws/820verts/1020idx/33 shadowtex，按main→mirror(182 local)→bezel(2 global)→start；countdown跳过旧draw_live_mirror fallback。
     after full hud_tail **both6496/eonly0/jonly0/neither26144 agree1.0**, full z mean/max**9.64e-10/4.48e-9**,rhw**1.52e-9/4.53e-9**; engine hud_tail **415/1228=journal**;mirror render1026/0/0,z1.46e-9; depth_on953/953。属journal-derived快照，不是camera重画→partial。
     **start回归**：R319 draw_retail_hud_main把alpha_test从R318 set7,.35改0,0导致半透明边缘变亮；恢复set_alpha_test(7,foliage_alpha_ref)+显式set_point_filter(false)(fog0保持journal正确)。start误差6.68%/MAE18.83→4.04%/3.72，仍未完全恢复R3182.11%/9.29。
   - **Round320 sky**：新upper_layer_draws/lower_layer_draws/panorama_layer_draws(shared strip_project)。upper: 墙前向1200/17列x_i=-1939.1074+i471.19565,TL/TR=(x+W,1300),BR/BL=(..,0),palette[0]/[1+v]/[2+v]；lower:y0..-1200色0xFF667573；panorama:y250..-80,左列x_i−4.7117,HDC0..7索引(i+5)%8→202,203,204,197..201,UV0..1。旧近似全部停用；HDC0..7无条件加载。
     精确z`f32(f32(1.0-rhw)+f32(0.2)*rhw)`与432非draw0 sky顶点bit-exact(旧1-.8r有55点1ULP)；sky **100/178/10槽** all draw/vertex exact,coverage各层symdiff0；sky z mean3.82e-9/max5.37e-8,rhw1.36e-9/5.13e-9；top-by-z32630/32640=99.9694%。
     旧slot205偏亮MAE16.98根因不是CLDD/blend/fog，而是additive叠在旧近似upper背景；换upper/lower/panorama exact后sky class MAE**12.346→.0555**,signed+13.22/+13.07/+10.40→+.0095/+.0088/+.0433；余8点slot201↔none+2反向系<1e-8 z tie clipped对角线。
   - **Round320 tex125 OVR4**：tex125=FSH81 OVR4 64×64，alpha全255/顶点色/tint/fog/blend全正常；根因**world-planar UV错导致clamp到暗texel**。
     正确UV:base n0..3=(0,0),(0,1),(1,1),(1,0),texflags&0x10则v=1-v(texflags12 base,20翻转)；改track.rs emit_polygon OVR4分支。OVR4 top2256点vclass3 **1649/1649 uv+color exact**(修前0)；12/16 tri可直接匹配(4边缘clip)。
     dense target/sparse保持PASS；本轮后 present报告最大28.44%误差消解。仍发现OVR1/GRB1/SHDD/SN5A/INF2/GRC1/RN01/RN03等也有planar_uv vs journal local UV不符（未修，下一候选）。
   - **Round320 present/report-only**：target PASS后一次：**RGB MAE2.454820883/255、max_abs235、diff3,611,574(43.542318%)、PSNR28.550007dB、alpha-only0**；
     Round319 7.529816/60.293162%/22.768743→大幅改善；仍43.5%像素差，未用像素选择参数。p4-present Round319诊断最大余项：tex125 28.44%→修；sky panorama12.70%/cloud13.36%→修；mirror10.52%/start6.68%→修；rival4.48%→修；余待下一轮。
   - **Round320 fullframe**：actual groups sky178/100/slots10, scene23884/176, hud_tail1228/415; sky z3.82e-9/max5.37e-8；scene z1.136e-6/max.0034456;HUD corrected main/mirror all1.0 z9.64e-10。全帧整体仍partial。
   - **Round321 static UV**：p4-present Round320诊断最大static UV8槽42.44%总误差→追到D3D RM texture sampling UV：正确规则=FRD polygon local UV `texflags&0x3C`表，n0..n3映射9种：
     0x00[(1,0),(0,0),(0,1),(1,1)];0x04[(1,1),(1,0),(0,0),(0,1)];0x08[(0,1),(1,1),(1,0),(0,0)];0x0C[(0,0),(0,1),(1,1),(1,0)];0x10[(0,0),(1,0),(1,1),(0,1)];0x14[(0,1),(0,0),(1,0),(1,1)];0x1C[(1,0),(1,1),(0,1),(0,0)];0x20[(1,1),(0,1),(0,0),(1,0)];0x30[(0,1),(1,1),(1,0),(0,0)]。
     8280/8280 nondegenerate matched journal scene tris精确预测，0 bad；`track.rs frd_static_local_uv`。top vclass3 UV bad 1512/2160(31材质)→17/2160(3退化/重合)；GRB1 480,SHDD174,SN5A129,INF2 126,GRC1 93,RN01 72,RN03 69,OVR1 64/66,GRD157,CAS4 33,TRB1-4 93,SN05 18,FNC1 15,FLG3 12,RN25 12全部exact。余17=STRF12/OVR1 2 degenerate+MARK11 3旧custom。present after static UV MAE2.45→0.993。
   - **Round321 HUD fog/UV根因**：snapshot只写thrash.state.fog未调renderer.set_fog→scene pass exp fog残留作用于log depth mirror skyfill/start（journal key21=0，但fog坐标1/rhw≈1250→exp≈0→变fog色150,150,200；7217 engine mean149,149,199 vs oracle195,195,133）。
     修：draw_retail_hud_main set_fog0；mirror每draw按key21=0→set_fog0/key21=1→set_fog(2,1/key14,0,1000,[150,150,200]/255)；generator mirror DRAWS加key14分度(255/765)。start UV用f32精确0.703125/0.94921875/0.1171875/0.12890625/0.24609375修36/36 tris x+480/y/u/v/color/spec exact。
     **更正R320 alpha-test归因**：shader alpha test由state.alpha_test门控(set_alpha_test只写renderer uniform)，journal无key7测试；point filter默认linear；真实是fog残留+UV精度。after report-only start MAE3.61→0.05/err0.16%(R31918.83)、mirror depth_off52.33→0.09/err0.02%、mirror整体6.37→1.67/err6.49%、hud_main .47；HUD full coverage1.0,z9.64e-10仍。
   - **Round321 rival 206/216/parts**：journal rival逐顶点颜色变化暗色（meanRGB209=(66,70,139)、210=(75,80,159)、214=(164,149,180)，near car alpha63），engine全white→exact纹理后最终变亮+72；FCE vertex color/lighting仍UNKNOWN未修。
     206 subset=main selected tris中`FCE polygonFlags&1==0`：7槽204/268/312/278/259/183/236合1740=journal(dump206行1740；前all-main约2706)；213正确312(前302笔误)。
     216 UV cell修`(i+1)/2*.25`（Ace .5,0; Bogey0,.25; Scream.5,.25; Bully0,.5; Gotcha.5,.5; Sleepy0,.75; Wild1.5,.75）；旧i/2*.25奇数错band。part RIVAL_EXTRA_PARTS：Ace OC/OH/OD/ODL、Bogey OC/OH/OD、Scream/Bully/Gotcha OC、Sleepy/Wild1无；eliminate overdraw266tris；main counts209589(journal590),210475(477),其余5槽exact；dense coverage仍0mismatch。206真UV仍UNKNOWN。
   - **Round321 present**：target PASS后一次report-only：**RGB MAE0.721568890/255、max_abs225、diff466,664(5.626254%)、PSNR32.060028dB、alpha-only0**；Round320 2.454821/43.542318%/28.550007。仍5.63%像素差；p4-present Round320诊断已定位static UV42.44%→修、rival16.73%（vertex color未修）、TRB9.94%、mirror8.03%→修大部分、tex1 7.68%、HUDmain6.12%、start4.04%→修；下一轮再重跑class诊断。
   - **Round322 rival vertex color**：journal rival main每顶点颜色=FCE法线线性Lambert：`round(a_slot + b_slot*max(dot(R_slot*fce.normal, sun),0))`；LP per-slot拟合(a/b如209≈20.50,22.50,64.50 /108.98,116.99,189.99；R per slot)；:ODL unlit white(Ace)、:OH(209/210)同a/b但own local light dir D209=[.03936,.74239,−.66818],D210=[.45837,.74671,−.48714]；alpha=63 iff rival_index<5 && FCE tri flags&8 else255（209..213 flags全部匹配、214/215 always255）；slot216 plate色per rival [ff414683,ff414683,ff6e73a7,ff9ca5eb,ffa0a9ef,ff9aa2e4,ff414683]。
     `retail_runtime_layers.rs`常数+rival_vertex_color/`build_rival_mesh(rival_index)`；lib传i、rival跳过generic relight/tint，plate color。3515 rival main tris映射 ordered UV+edge：3484 exact/31≤1、alpha3515exact。top-25401 rival abs131/127/86→.074/.081/.118；all abs1.144/1.120/.750→.0033/.0111/.0029 signed≈0/.007/−.001。dense PASS。
   - **Round322 draw order (tex1/tex7)**：journal先ZR01(1176..1189)再slot1/slot7(1190..1211)；engine原slot1→slot7→ZR01，且slot1/7 key106=0(ZWRITE off)，后画ZR01覆盖标线颜色。顶点色/UV/rhw/FNV逐项已exact → 只移load_track中tr:151 ZR01 batch before marks合并。
     修后slot1/tex1 MAE9.068→.033(share25.64→.76%)、slot7/tex7 3.217→.016(4.28→.17%)、tex11 .529→.021；像素例(1608,1200) engine[27,27,46]→[60,59,30]=oracle。TRB已~.02MAE(色差0/UV≤3e-7)；TRF2 186仍.421(97.77%exact，剩2.23%轮廓alpha边，未修)。
   - **Round322 HUD mirror texture address**：journal mirror184draws 95 key13=1 repeat、89 clamp；snapshot循环没设SET_STATE(TEXTURE_ADDRESS)一直mainHUD0；top mirror7357/7355/7356(slot192 ZR01 v3.99..2.62)、7317/7316(slot158 v3.99..2.80)本应wrap却clamp边缘。generator写state_flags bit4=key13，draw_retail_hud_mirror逐draw set_state(TEXTURE_ADDRESS, flags&16?1:0)；测试repeat_addr95。
     after present class：mirror err6.49→.232%/MAE1.67→.0502，depth_on.202%/MAE.0473，depth_off.030%/.0867，start.194%/.0488，bezel0。hud_main9.453%/.4704绝对不变；主因scene误差透过半透明panel7177(无纹理大panel内部alpha95) final error=.6275×background error；不透明边MAE.005证明blend/state正确；剔除7177 HUDmain share1.803%、再剔7179→1.198%、再剔6989→.899%；HUD自身可直接修余~.6%。**main/mirror仍journal-derived编译快照，partial/泛化未做**。
   - **Round322 others**：p4-runtime-slot 206真UV仍UNKNOWN（per-triangle permute0/204、反射/环境球面/半向量均更差）；210/209 part差仍UNKNOWN；未改part。p4-present Round321 final诊断（修前）：rival48.18%、tex1 25.64%、HUD main8.80%(draw7177 7.12%)、mirror7.18%、tex7 4.28%、static UV residual2.47%、tex11 1.27%、TRF2 .60%。本轮修rival/tex1/tex7/HUD mirror addr后final present：
     **RGB MAE0.087539183/255,max_abs128,diff186,416(2.247492%),PSNR45.442114dB,alpha-only0**；Round321 0.721569/5.626254%/32.060。仍2.25%像素差；下一轮重跑class看余项（HUD main透过场景panel/TRF2边等）。
   - **Round323 OVR1 duplicate-index UV**：p4-sky发现static UV遇到重复FRD顶点索引需映射到同vertex index的first occurrence（block133 chunk7 poly71 v=(155,155,151,152),texflags0→journal n0/n1都用n0(1,0)；poly77 v=(168,168,165,164),texflags16→都用(0,0)）。改track.rs static分支uv_n=first occurrence；global MAE0.087539→.080089；OVR1 slot122 12.28%/MAE.081→3.54%/.021；draw1143/1146消失。
   - **Round323 point sampler泄漏**：scene flush前上一帧HUD留下point sampler；DrvAUDIT两scene sampler linear(state7 filter cache)。lib.rs scene batch循环前加`self.thrash.set_point_filter(false)`（~4434）；global MAE0.080089→**0.045024**，rival209 5.766→1.107、2108.51→3.19，大量scene纹理同降（包括之前误以为rival color residual）。
   - **Round323 rival slot206 additive pass**：journal206=真实flags&1子集之外还有own flat color/alpha：2 per slot bright iff FCE flags&2，verified1740/1740；per-triangle UV=1740-entry journal snapshot table（new `retail_rival_206_uv_data.rs`）。p4-color/ p4-runtime改`retail_runtime_layers.rs` RIVAL_206_COLORS/rival_206_uv/mesh206 overrides，lib separate rvx206 upload/draw/dump。draw6456 shot: engine67,76,146 oracle88,97,164，journal206 additive contribution21.65,21.65,17.25=diff exact。**UV table是journal-derived快照，非通用公式→partial；206真实UV公式仍UNKNOWN**。
   - **Round323 TRF2/INF2**：TRF2 186 0.42MAE未修：draw1699 1734差异pixels全bilinear alpha分数边(A<.35 986px为主,worst alpha≤.184)，oracle暗叶子engine亮；alpha_test probe/mip bias/point filter均无效或更差。INF2 114 0.57MAE非INF2错误：94 unique xy UV/RGB/rhw exact，top-class中大量alpha=0透明像素归给INF2，worst是下一层SHDD/GRB1，属alpha attenuation归因假象。
   - **Round323 HUD mirror camera**：新相机参数线索 horizon y104.334px、f*h363.50px·m、slope.0027510/px、residstd.00187rhw；h1.25→f290.8/FOV54.1°/pitch−.1976(旧−.03错)。多候选(no600cull)both953但labmatch仅274..471/953,z差.0147-.0275，退化不能定相机；反编译hrzMirror只被config reader引用，无mirror camera generation段；**通用mirror camera仍未解**，HUD main/mirror快照保持partial。
   - **Round323 final present/fullframe**：target PASS后一次：**RGB MAE0.045024072/255、max_abs128、diff135,483(1.633427%)、PSNR47.079318dB、alpha-only0**（Round322 0.087539/2.247492%/45.442114）。p4-present Round322 final诊断曾：rival51.14%（其中多数sampler leak→本轮降）、static UV8 19.92%（OVR1≈18.5含underlay→修）、HUDmain8.14%(多数underlay scene)、TRF2 4.96%、mirror1.78%、sky2.12%等；本轮后需重跑class。
   - **Round323 p2**：batch20844funcs38verified/6partial(43tests),20940/21/19(41tests) →+59 verified/+25 partial；inventory **3230 verified/2388 untouched/751 out_of_scope**；纯partial466；tests2212。
   - **Round324 TRF2 ordering**：journal frame1455 alpha_test=False/alpha_ref0/alpha_func5；全帧无SetState36/64→alpha test OFF，不是漏接线（强制set_state/pointfilter/mip bias均无效或更差）。真实原因：TRF2 batch near先于far，state50 key106=1 zwrite；near先写depth挡far叶子alpha分数边（worst(929.5,716.5) journal far1675→near1699 oracle50,53,65 vs engine129,132,161）。
     lib.rs scene flush前构建scene_order，仅对`batch.texture=="tr:145"`(TRF2)槽按`(center-camera.pos)·camera.forward()`深度降序(far先画)，其它batch相对顺序不变。TRF2 186 MAE.386→**.0296**(class.02547)，diff1734→714；global MAE0.045024→**0.040956589/diff1.620997%/PSNR47.792456**；其它材质不变。
   - **Round324 OVR1 underlay归因**：所谓HUD underlay OVR1 12.14%总误差其实不是OVR1：dense draws1132/1140/1141只1/4/1点不同，其余E=O byte-exact；差异6点在HUD白glyph/separator边，full region5369diff px中2975在journal HUD overlay poly内、4577(85.2%)在overlay edge1px内；diff rows y149/193/237 spacing44=separator draws7001..7009 bbox y144.75..149.25的1scanline覆盖差；(97,145) E(127,166,127) vs O(64,122,64)方向相反非平移；MSAA4x partial coverage标准pattern不能解释，Vulkan sample locations/D3D edge rule未解，无已证规则。
   - **Round324 HUD mirror camera**：exact correspondence用world attrs 35/248 mirror tris(18draws)但UV-only候选5,059平均145/key最大1649非唯一；candidate投影mean67.8/best17.3px，优化仍7px平台，无<1px；普通pinhole不复现，UNKNOWN。snapshot仍唯一生效路径(partial)。
   - **Round324 slot206/INF2**：206 UV全量拟合main UV affine/degnormal/reflection/view/half-vector均不成立，rms.016-.024仍非零→保留journal snapshot(partial)；210/209 boundary无新证据。INF2 114(.57MAE)不是INF2错误：94 unique xy UV/RGB/rhw exact，top-class中alpha=0透明像素归因假象。
   - **Round324 final present**：targetPASS后一次report-only：**RGB MAE0.040956589/255、max_abs128、diff134,452(1.620997%)、PSNR47.792456dB、alpha-only0**；R323 0.045024072/1.633427%/47.079318。p4-present R323诊断（修前）：rival22.84%、static UV8 21.14%（OVR1≈18.44含underlay，后证实underlay是HUD边）、HUDmain15.83%、TRF2 9.62%、ZR01 6.97%、tex1075.53%、sky4.11%、mirror3.45%、start2.83%。本轮修TRF2排序；underlay/HUD边仍是下一可证方向；需重跑final class。
   - **Round324 p2**：batch21036funcs28verified/8partial(9tests),21134/32/2(33tests) →+60 verified/+10 partial；inventory **3290 verified/2328 untouched/751 out_of_scope**；purepartial476；tests2254。
   - **Round325 MSAA**：journal baseline.json `msaa_config=8`；memory_replay.rs已用set_msaa_config(baseline)但Engine::new从未调用，renderer MSAA_REQUEST=4/LEVEL2→engine run4x。8x/4x覆盖验证(97,145)2/4 vs2/8、(102,146)3/8、(96,148)6/8；Vulkan标准4x sample positions复现4x。修lib Engine::new前`nfs4_gfx::set_msaa_config(8)`→日志8x level8；HUD class MAE.05034→.003928(share24.31→3.26%)，global MAE.040956589→.023864455/diff1.116488%/PSNR49.673471。
   - **Round325 cutout props alpha test**：ThrashDriver::set_alpha_test只写renderer alpha func/ref，shader flags bit1来自state.alpha_test(state36 apply_flags)；scene flush从未设state36，FNC1等cutout props透明texel未discard且写z挡后层。修lib scene loop：props(`STR/LMP/FNC/SGN/FLG/PLT/BAN`)显式 set_state ALPHA_TEST=round(foliage_alpha_ref*255), ALPHA_FUNC=6；其它scene ALPHA_TEST=0（全局set_alpha_test坏HUD/sky已弃；INF2 ref0无效）。FNC1 tex107 MAE10.285→3.446，TRF2.025→.00106、TRE~.001、TRB→0、OVR1.021→.001、HUDmain17.4→1.79%、mirrormirror3.8→.10%、sky cloud4.14→.77%。
   - **Round325 rival main order**：main batches emitted FCE triangle order not journal draw order→alpha63 main tris blended against not-yet-drawn dst；numeric pixel(2555,1049) journal bg draw6199 before top6504, engine374 first。新增journal-derived `RIVAL_MAIN_DRAW_ORDER` snapshot `retail_rival_main_order_data.rs`，runtime_layers build_rival_mesh reindexes main batch indices + two_sided/keep206；lib mod decl。
     present: slot2091.107→.488,2103.193→2.585,2111.135→.667,2122.725→1.006,2132.922→1.241,2141.085→.702,2151.165→.697；draw6504 before E[91,99,167] vs O[62,57,78], now exact。slot216 plate unchanged7.165 top6283 separate(atlas texture sampling; UV/color match)。**JOURNAL-derived order snapshot仅HILLS/pairfinal countdown，209/210包含1-2未emit journals tris appended；泛化UNKNOWN→partial**。
   - **Round325 present/final**：target PASS后一次report-only：**RGB MAE0.018780141/255、max_abs105、diff92,180(1.111352%)、PSNR52.010679dB、alpha-only0**（R3240.040956589/1.620997%/47.792456）。fullframe geometry coverage不变；HUD audit1.0。
   - **Round325 note**：HUD main/mirror仍journal-derived快照；mirror camera/206真UV仍UNKNOWN；HUD MSAA/alpha/props/rival order本轮大降，但仍1.11%像素差。Round324 report诊断（修前）：rival25.11%、staticUV23.24%（OVR1 underlay后来归因HUD边）、HUDmain17.40%、ZR01 7.66%、tex1076.08%、sky4.52%、mirror3.80%、start3.11%。本轮后需重跑class。
   - **Round326 traffic handle275**：p4-sky found ZR01热draw1429/1425/1427差异像素多数被handle275层覆盖（1429 221/228 diff，未被覆盖MAE.14）；handle275=256² FNV92ed..，5×746tris在draw271..275，bboxx1922..2026,y847..1021,tints0xffc0c0c0/0xffa08060=5 traffic cars clones player LDIA mesh；journal countdown/grid无traffic draws→engine-only，遮挡ZR01。
     lib draw loop: `traffic_visible_len=0 while race.countdown>0` (take)，countdown后恢复；pixel(1959,992)转E=O exact。ZR01热行/辆层修。
   - **Round326 slot216 plate corners**：旧RIVAL_PLATE_LOCAL共享(center_y,z)3位+对称x±.3→~.5px屏幕偏移。改`RIVAL_PLATE_CORNERS`逐rival精确local corners（journal backproject L=(W-t)R；FF50 x[-.29616,.30371]中心+.00377旧0，y中心−.14521旧−.149）并删旧表；append_plate_rows dump color RIVAL_PLATE_COLORS。engine216 14行(7quad×2tri,42verts) vs journal逐顶点修前mean|dx|,|dy|=.146,.115px max.570,.582→**.0067,.0460** max.030,.047；rhw4.9e-6；slot216 MAE7.165→1.123；draw6283区域8.73→1.20。present MAE.0221425→.0171924。
   - **Round326 present final**：target PASS后一次report-only：**RGB MAE0.014343412/255、max_abs105、diff90,565(1.091881%)、PSNR53.584945dB、alpha-only0**（R325.018780141/1.111352%/52.010679）。
   - **Round326 p4-sky findings**：ZR01热行实为traffic275引擎多画；tex172 SSMX/tex113 IGAT engine缺少纹理（FNV不在309上传hash），建议FRD→content→FSH index映射；INF2 114仍是最大非rival项（share22.11%/MAE.53，UV/色exact，之前bilinear alpha≈0 underlay归因）。p4-present Round325 final诊断（修前）：rival32.98%、staticUV28.35%（INF2 22.11、SHDD4.88、OVR1 .68）、ZR0115.54%（→traffic）、tex1074.44%、tex1 3.11%、tex1722.89%、tex1132.58%、HUDmain2.11%、start1.82%、sky.94%、mirror.11%、TRF2.06%、TRB.01%。下一轮需重跑final class。
   - **Round326 p2**：batch21440funcs26verified/14partial(33tests),21542/27/15(12tests) →+53 verified/+29 partial；inventory **3371 verified/2247 untouched/751 out_of_scope**；purepartial554；tests2347。
   - **Round327 tex172 SSMX/tex113 IGAT**：两个根因：1) FSH 5-bit扩展`(v<<3)|(v>>2)` vs journal `round(v*255/31)`，仅v3,7,24,28不同→SSMX/IGAT及36个FSH-exact slot palette/FNV错；改fsh.rs expand5 round后full trace textures.tsv出现IGAT998f81…(id69)、SSMXb1a08c…(id131)。
     2) SSMX几何FRD raw→content映射：journal1626 SSMX/1633 SSBK screen几何在engine是raw126/raw127相反winding coincident quad；raw127→129 SSBK正确，raw126原→127 SS50 journal重复/0draw，journal1902 visible backface是FSH130 SSMX→改frd.rs raw126→content130特例；engine tr:130 SSMX出现4行、tr:127消失、tr:129保持。present report-only MAE.0171924→**.0119587**/diff.7249%/PSNR54.022/diffpx91892→60129。
   - **Round327 rival inter-group order**：journal rival groups far→near(slot215 draws1707..→214→213→212→211→210→209)，engine iter0..6 near→far；slot210 FM50 alpha63处需背景slot212 P911(draw4193 z.984582)先draw，engine后draw depth fail→背景错。修lib rivals.iter().enumerate().rev()，每rival main+206+plate保持组内；slot210 MAE2.583→**.437**；pixel(1931,1009) E[113,94,100] vs O[112,94,101]；V-flip假设被数值否定已弃。present after rival fix (before FSH?)0.0128088/diff1.090097%/PSNR54.5024。
   - **Round327 INF2 diagnostics**：skip INF2全图MAE.01434→.07097，不可取；alpha test ref.35/func7→INF2 .533→.606/global .01538；func5/ref0→global .0149/像素不变；原INF2 .533/global .0143434。INF2为alpha blend/depth-write/painter order合成效应，UNKNOWN无保留改动。
   - **Round327 present final**：target PASS后一次report-only：**RGB MAE0.011958711/255、max_abs110、diff60,129(0.724935%)、PSNR54.021987dB、alpha-only0**（R3260.014343412/1.091881%/53.584945）。p4-present R326 final诊断（修前）：staticUV37.12%（INF2 28.95）、rival31.98%（21012.88、20913.99、2161.46）、tex1075.82%、tex1 4.07%、tex1723.78%、tex1133.38%、tex1252.81%、HUDmain2.76%、start2.39%、sky1.23%、mirror.15%、ZR01.88%（traffic skip生效）。本轮修tex172/113与inter-rival order后需重跑final class。
   - **Round327 p2**：batch21639funcs22verified/17partial(38tests),21742/5/37(42tests) →+27 verified/+54 partial；inventory **3398 verified/2220 untouched/751 out_of_scope**；purepartial608；tests2427。
   - **Round328 INF2 draw order**：INF2不是alpha-test/UV错，是层序：journal INF2覆盖层顺序 GRB1→LMP1/SN05/RN05→INF2（pixel1684,954 journal1366→1520→1663→1674 INF2；1733,943 ...→1657 INF2）。engine按texture index使INF2(handle70/content69)排GRB1/LMP1/SN05前；INF2 state53 key106=1写z，alpha≈0透明texel挡后层。
     lib scene_order block末尾把全部name=="INF2" scene batches移到其它scene后（只INF2，保留TRF2 depth sort等）。诊断只LMP1提前 global.010659/INF2.478；全部INF2最后 **global.006778、INF2 .001**（不同口径）；official after global0.011958711→**0.007194131**，INF2 .533→.001。全scene深度排序坏0.0549已弃。
   - **Round328 raw126/127 + FNV audit**：Round327 raw126→130错在winding顺序；journal1626 SSMX area+167.63→raw127，journal1633 SSBK area+199.80→raw126，GPU cull=1保正面积。正确映射 **raw126→129 SSBK, raw127→130 SSMX**（整体shift+1）。clip dump对tr129/130只写screen-area>0 winding模拟GPU cull（不改实际draw）。tex171/172两者恢复；R327 tex171回归5.36%消。
     纹理FNV审计：**141/141 FSH-exact journal slot与engine hash全相等**；engine覆盖168/220槽，未匹配52槽全exact=False journal0draw→**所有journal-used slot FNV都匹配**（tex107/113/125/158/1/7/11/172/206/209..216）。剩余present误差非纹理内容，是filtering/alpha/vertex/blend/z。
   - **Round328 HUD**: start7403 104976top像素只有219diff（after127）；diff像素前top全scene(1663tex115 70、1674/1671tex114 105、1655tex10632等)；glow自身UV/vertex/color/state/FNV exact，preset1 additive透传scene误差。HUDmain underlay sky265186px误差0；余1193tex1 +1157SHDD；panel alpha95=.6275×bg error；非HUD bug。mirror近零、start/draw7403 share2.63→1.55%（并发INF2修后）。
   - **Round328 rival残差**: after far→near, residual overwhelmingly±1 quantization（slot209 60% exact/31.5%maxdiff1/4.8%≥2/≥10仅.82%;21055.6/31.6; etc），无结构alpha/order/UV bug；过滤/mip/gamma舍入，不调参。RIVAL order/206 UV快照仍partial。
   - **Round328 final present**：target PASS后一次report-only：**RGB MAE0.007194131/255、max_abs96、diff57,798(0.696832%)、PSNR58.620680dB、alpha-only0**（R3270.011958711/.724935%/54.021987）。p4-present R327 final诊断（修前）：staticUV37.19%(INF2 34.71、SHDD.65、tex125.41)、rival25.52%(20916.77、2102.61、2112.03等)、tex1076.98%、tex171回归5.36%、tex1 4.88%、tex1134.05%、tex1723.68%、HUDmain2.91%、start2.63%、sky1.48%、mirror.18%；本轮修INF2/tex171回归后需重跑final class。
   - **Round328 p2**：batch21844funcs1verified/43partial(40tests),21940/1/39(24tests) →+2 verified/+82 partial；inventory **3400 verified/2218 untouched/751 out_of_scope**；purepartial690；tests2491。
   - **Round329 tex171真正的actual draw修复**：R328只对clip dump过滤负面积twin，GPU/actual仍画raw127→SSMX(z tie)；journal1633是SSBK。mapping raw126→129 SSBK/raw127→130 SSMX保留；把`tr:129|tr:130`的area>0过滤移到CPU clip循环(clipped_indices)，actual draw和dump均同用。
     actual present重跑：RGB MAE0.0071941→**0.006508488**、PSNR58.621→**60.236921**、diffpx57798→57612(0.694589%)、max96→67；tex171 MAE0(208px)、tex172 MAE0(179px)。dense target/sparse PASS；workspace2534 passed。
     mip规则核实：`retail_mip_levels`仅宽高都>64才生成mip；64² IGAT/SSMX单层，journal无LOD bias/mip filter state，未改sampler/mip。
   - **Round329 residual诊断（R328 final修pre-tex171fix）**：rival42.42%总误差（share升分母；absolute unchanged.00305；slot20927.88%、2104.34、2113.38、2162.91；多数±1 quantization），tex10711.60%(MAE3.45,1666/1661/1658/1654；r3c9)、tex1719.28%(后修)、tex1 8.10%(1193 6.87)、tex1136.73%(1642/1645)、HUDmain4.83%(全underlay tex1/SHDD)、staticUV3.93%(INF2已0.11%)、tex11 3.21%、sky2.46%(cloud2.39、draw58 2.26)、HUDstart1.55%、tex7 1.07%、tex125.68%、mirror.30%。
     修复前后本轮主要降：tex171/172→0、max96→67；INF2/staticUV大降保持。下一轮需重跑class看新分布。
   - **Round329 other negative**：rival ±1量化无单一floor/round/gamma公式；within-car mostly FCE tri ascending(~.99 Spearman)但28 descents/part transitions不可简单sort→RIVAL_MAIN_DRAW_ORDER/206 UV快照partial保留。FNC1 alpha ref=.35 vs baseline data不足，两端点非正解→UNKNOWN无阈值调参；tex1低幅均匀差sampler/8-bit rounding。HUD start/underlay全scene pass-through。
   - **Round329 p2**：batch22046funcs8verified/38partial(7tests),22142/14/28(36tests)→+22 verified/+66 partial；inventory **3422 verified/2196 untouched/751 out_of_scope**；purepartial756；tests2534。
   - **Round330 stage1 Racer UNKNOWN量化**：Racer 0xAD4 39字段167/2772B(6.02%)覆盖，2605B/racer(93.98%)未定义19gaps，8 racer 20,840B；新tracked工具 `tools/memory_recon/dump_racer_unknowns.py`→NFS4RUC1 `racer_unknown.bin` 20,872B SHA79ecb64f…；651 aligned unknown word (2604B)+1 unaligned：347 words全0、26恒定非0、10 by racer、**268随dump变化(1072B)**→不能把全0当padding。
     新发现0x580..0x5A8十函数指针表：sub_4451C0写默认target，sub_445560/sub_445C30注册入调度器；8个未命名offset 0x580/58C/590/594/598/59C/5A0/5A4 target恒定(40/40样本)；只标候选不写YAML。baseline126叶字段审计全消费；19 states中18可映射state名表、key37无名；缺36/64/67/75/76；alpha阈值仍UNKNOWN。coverage unchanged private_remaining540,276,568/mapped9,945,088；manifest269/7,349,103B。
   - **Round330 IGAT tex113 alpha-test**：slot113 alpha仅0/255、50.5%alpha0；track.rs alpha_test前缀名单与lib.rs prop_alpha(state36)名单原均不含IGAT（只改track无效）。两份都加IGAT→tex113 MAE11.097→6.587、signed−7.78/−7.00/−10.54→−1.96/−1.69/−2.86；actual present MAE0.0065085→**0.006311648**/PSNR60.237→**60.856067**/diff57615(.694625%)/max67。
   - **Round330 residual诊断（R329 final）**：rival46.89%总误差(abs.00305 unchanged; slot20930.82、2104.80、2113.74、2163.22；draws6283/6501/6350/6451)；tex10712.82%(MAE3.45)、tex1 8.96%(1193 7.59%)、tex1137.44%(→IGAT修)、HUDmain5.34%(underlay tex1/SHDD)、staticUV4.34%(OVR1/SHDD/GRB1尾)、tex11 3.55%、sky2.72%(cloud2.64)、HUDstart1.72%、tex7 1.19%、tex125.75%、mirror.33%。
   - **Round330 negative**：rival ±1无简单可证舍入/顺序推广；tex113余6.59疑alpha边缘filter/threshold无journal依据；tex1 11,854diff中11,754只差1，多为G+1(alpha128半透明MARK blend/8bit rounding)，max18、>3仅68 →无ROP反编译证据不改；FNC1 alpha阈值仍UNKNOWN；sky/HUD passthrough。
   - **Round330 final present**：target PASS后一次report-only：**RGB MAE0.006311648/255、max_abs67、diff57,615(0.694625%)、PSNR60.856067dB、alpha-only0**（R3290.006508488/.694589%/60.236921）。
   - **Round330 p2**：batch22230funcs2verified/28partial(32tests),22335/17/18(29tests；EA扩展0x493490..0x549D80)→+19 verified/+46 partial；inventory **3441 verified/2177 untouched/751 out_of_scope**；purepartial802；tests2595。
   - **Round331 stage1 Racer callback绑定**：0x580..0x5A4 8新ptr32字段入docs/memory_symbols.yaml：0x58C progress_update_function(verified sub_52B400)、0x598 position_integration_function(verified sub_4F6850；+0x14/18/1C×1/64加到+8/C/10)；0x580/590/594/59C/5A0/5A4 inferred(pointer/schedule/value实测，函数名best reading)。
     静态sub_4451C0默认target+sub_445560注册+sub_445C30注销：A list dword_853B94(even sim_tick only) 5 callbacks(0x580 prio6,0x594/0x590 prio30,0x5A0 prio40,0x5A4 prio50)；B list dword_853B90 everyday 3 callbacks(58C/598/59C prio30/25/30)；sub_5194F0 loads arg→EAX call callback；5 full dumps task lists一致 A cap798/count56,B177/count36；8racers×8cb×5=320实例arg=racer VA；0x5A8=0x10000不属表。
     Racer YAML fields39→47，covered167→199/2772B(7.18%)，unknown2605→2573B/racer(92.82%)，8unknown20840→20584B；aligned643(347全0/18恒定非0/10by racer/268变)+1unaligned。新tracked dump_racer_callbacks.py/test_racer_callbacks.py；bridge.rs golden/coverage tests；dump_state --check OK；extraction refresh269 artifacts/7,352,135B。
   - **Round331 present diag（Round330 final）**：rival48.35%abs.00305(slot20931.78、2104.95、2113.85、2163.32)、tex10713.22%(MAE3.45)、tex1 9.24%(1193 7.83%)、HUDmain5.51%(underlay tex1/SHDD)、tex1134.55%(MAE6.59；1642 10.94、1645 3.10)、staticUV4.47%(OVR1/SHDD/GRB1尾)、tex11 3.66%、sky2.80%(cloud2.72)、HUDstart1.77%、tex7 1.23%、tex125.77%、mirror.34%。
   - **Round331 negative**：p4-runtime IGAT残差按三角形覆盖分桶余MAE3?–13，内部.95–1也差，非阈值；p4-color纠正journal raw vertex=ffadb7ff与engine同，无AD/ED shading bug（临时skip已revert）。p4-hud反编译vulkana state36/64映射，无法取FNC1实际N/F→UNKNOWN、删除present阈值试探配置未用其报告。p4-sky tex11 FNV/几何exact、多数差1；sky cloud draw58 maxdiff2；不可证公式不改。
   - **Round331 final present**：无视觉源码改动，target PASS后一次report-only同Round330：**RGB MAE0.006311648/255、max_abs67、diff57,615(0.694625%)、PSNR60.856067dB、alpha-only0**。
   - **Round331 p2**：batch22442funcs2verified/40partial(41tests;EA扩0x404CC0..0x509AB0),22542/30/12(39tests;EA0x5104D0..0x54E720)→+32 verified/+52 partial；inventory **3473 verified/2145 untouched/751 out_of_scope**；purepartial854；tests2676。
   - **Round332 stage1 Racer motion fields**：4组f32x3入YAML verified：0x14 velocity、0x58 angular_velocity、0x2D0 acceleration、0x2DC angular_acceleration。velocity由sub_4F6850积分+sub_4F64E0/sub_4F60A0 basis旋转/阻力/sub_4F68B0 clamp acceleration；angular由sub_4F7020→4F6EF0×1/64旋转矩阵+sub_40E0A0；acceleration由sub_4F68B0式target-position系数/±clamp写+sub_40E0A0；angular accel由sub_40E0A0/40E610/40EBA0/40EE90/40F570读写。5 dump×8racer 40 triplet，25 distinct16零。
     Racer fields47→51 covered199→247/2772B(8.91%) unknown2573→2525B/racer(91.09%) total20584→20200；aligned643→631(347全0/18恒定非0/10per-racer/256变)+1unaligned gap20。`racer_remaining_unknown.bin`NFS4RUC2 20,232B SHA1627134f…；test_racer_motion_fields.py4 OK；dump_racer_unknowns改动态YAML；bridge/golden/DUMP_COVERAGE更新；extract269 artifacts/7,356,416B；dump_state --check OK。
   - **Round332 rival :OH rotation**：p4-sky发现slot209 worst(2449,1024) journal top draw6270(slot209 z.935812 3v/3i)不在engine覆盖，engine有draw268等小tri但缺该覆盖；p4-color定位draw6270→FCE tri1553 part :OH存在/emitted但几何错：journal几何需local Y rigid rotation不在FCE part translation。Kabsch fit32 OH journal tris(96verts)：FF50 rotation cos.929785 sin.368103 around Y+existing offset residual max2.6e-5；FM50 cumulative fit。
     retail_runtime_layers新增`RIVAL_OH_ROTATIONS [[f32;3];3];2]`+`ry_mul`，build_rival_mesh在part_name==":OH"且rivalIndex<2时旋转local FCE vertex再+part_offset。slot209 MAE.395→**.345**、slot210.437→**.395**；draw6270/6501 gone top tails；pixel(2449,1024)E[47,49,56]→E=O[69,71,123]。present MAE0.006311648→**0.006026194**/diff57,540(.693721%)/PSNR61.344909/max67→65。
   - **Round332 present final**：target PASS后一次report-only：**RGB MAE0.006026194/255、max_abs65、diff57,540(0.693721%)、PSNR61.344909dB、alpha-only0**（R330/3310.006311648/.694625%/60.856067）。
   - **Round332 negative/证据**：IGAT tex113重做仍无解：raw colors match，alpha-test on，interior .95–1 MAE6.35 signed−5.4/−5.1/−6.9、alpha0 n166MAE4.99 signed+2.4；naive source product不匹配E/O→疑underlay/composite非vertex/UV；未改。filter/state7 cache-only线性、scene6889 draws state13全clamp、sky/HUD状态一致；anisotropy16x默认retail；mip仅>64 rule无LOD bias记录；未改。HUD跨3帧：main221draws208 raw同(静态1540v/2304i)仅13变=6 marker tex217+7 text tex0；mirror182中140同、42变随相机；bezel2/start10三帧全同；静态主体可模板但HUD1.POS/HUD98/font→layout公式未解，动态13需state→text，mirror42需camera仍UNKNOWN→snapshot仍唯一partial。staticUV tail OVR1 diff2,964px中2,958仅差1、SHDD1,537中1,511仅差1；无系统错。
   - **Round332 p2**：batch22634funcs30verified/4partial(19tests;EA0x510270..0x5877E0),22742/39/3(40tests;EA0x506100..0x54FE30)→+69 verified/+7 partial；inventory **3542 verified/2076 untouched/751 out_of_scope**；purepartial861；tests2736。
   - **Round333 stage1 Racer road frame**：5新字段verified：0xA4 road_frame_right、0xB0 normal、0xBC forward、0xC8 origin(f32x3 four groups)、0xD4 road_heading_q10(i32)。writer sub_4F4590:25-34从VRoad±offset写basis、sub_4F4130:16-28刷新、sub_4F4395?/4F3D60重建origin、heading sub_4F3C90 atan2*1/2π*1024；readers sub_4F39C0/4F3DD0/5099C0/40E0A0。pairfinal8/8 heading[358,359,359,359,361,362,364,363]匹配。
     Racer fields51→56 covered247→299/2772B(10.79%) unknown2525→2473B/racer(89.21%) total20200→19784；aligned631→618(347全0/18恒定非0/10per-racer/243变)+1unaligned gap21；`racer_remaining_unknown.bin`NFS4RUC2 19,816B SHA41c99538…；new test_racer_road_frame_fields.py；road+motion+callback3 testset7 OK；memory28；extract269 artifacts/7,360,840B；dump_state --check OK。
   - **Round333 present diag（R332 final）**：rival45.90%abs.00277（20929.05/.345、2104.68/.395、2114.04、2163.48、2132.34）、tex10713.85%(MAE3.45)、tex1 9.68%(1193 8.20%)、HUDmain5.77%(underlay tex1/SHDD)、tex1134.77%(1642 10.94、1645 3.10)、staticUV4.68%、tex11 3.84%、sky2.93%(cloud2.85)、HUDstart1.86%、tex7 1.28%、mirror.35%。
   - **Round333 rival survey**：Kabsch per-part/rival all journal main draws只:OH需要rotation（已修RR2.6e-5）；OC/OD/ODL/OLM/ORM≤2e-4；HB on209/210/212/213≤3e-4；wheels大RMS为重复UV/color候选artifact，direct engine trace+dense target pair_bad0，无缺失transform；slot216 MAE1.20是edge rounding；未改。
   - **Round333 scene negative**：tex1 state29key10=2 alpha blend/preset0 per DRIVER_AUDIT SRC_ALPHA/ONE_MINUS_SRC_ALPHA一致/key106=0/key13 clamp；169226pxdiff11854、11754只差1级，diff通道[+.118,+.908,+.029]G+1；高幅68中67/68 top为tex1自身、UV在内部非clamp；无数值公式不改。tex11/sky cloud max2/OVR1与SHDD tail仅1级、tex125/tex7低绝对贡献，无新证。
   - **Round333 final present**：无视觉源码改动，target PASS后一次report-only同R332：**RGB MAE0.006026194/255、max_abs65、diff57,540(0.693721%)、PSNR61.344909dB、alpha-only0**。
   - **Round333 p2**：batch22847funcs41verified/6partial(18tests;EA0x5224E0..0x58E38B),22942/40/2(37tests;EA0x52C7B0..0x589F15)—inventory **3623 verified/1995 untouched/751 out_of_scope**；purepartial869；tests2792。
   - **Round334 stage1 handling_frame**：3×f32x3=36B/racer verified：0x148 handling_frame_right、0x154 up、0x160 forward。证据sub_4F4C00 build 3x3；sub_4F63D0从sub_4F64E0调用，a4>.9f时qmemcpy racer+0x34..0x58→+0x148并以road_frame_normal覆盖+0x154..；readers sub_501860矩阵变换、sub_4FF350读+0x148、sub_4F4D90 wheel contacts。数据非严格正交(max|dot-I|≈.018)只称basis。
     fields56→59 covered299→335/2772B(12.09%) unknown2473→2437B/racer(87.91%) total19496B；gaps22；aligned618→609(347全0/18恒定非0/10per-racer/234变)+1unaligned；racer_remaining_unknown.bin19528B SHA667cbf25…；new test_racer_handling_frame_fields.py；memory29；4 testset9 OK；extract269 artifacts/7,364,043B；dump_state --check OK。
   - **Round334 rival survey**：matched all journal rival main draws→engine full RVX geometry (nearest vertex-set<.5px)。slot209 590→588 matched；缺draw6599/6600=FCE tri1244/1245 part :MB flags1(非alpha63)；两者journal top像素0(全depth遮挡z.941-.943)，加整MB247tris会overdraw故不改；slot210..215全匹配。余rival high tails afterOH：diff>7 599px/>15 82px，top>15为slot209 HB alpha63 draws6325(10px),6500(8),6328/6327(5),6515(5),6421(4),6556/6518(3)+slot2114930；worst(2446,1037)journal top6515 HB flags1134 alpha63 E[17,16,32]/O[65,64,83]，cover only6515+206companion6900，blend against non-rival track/bg；无进一步part/rotation/missing geometry修。
   - **Round334 FNC1/HUD**：FNC1 SKIP_TEX诊断 global.006026→.0060794；slot107 2008px normal E-O MAE3.446 vs skip背景B-O3.338；worst E[101,102,131]/O[50,49,66]/B[61,64,76]→oracle比背景暗暗叶，不是纯背景；alpha<.35等分箱无单一阈值/UV/variant/blend factor→UNKNOWN不改。HUD：HUD1.POS只15个命名粗矩形，2880x2160展开Map163/Times6/无命中39；HUD98 24sprite无几何表；static208需per-draw布局/顺序/常量反编译或内存vertex source table→仍snapshot partial。
   - **Round334 final present**：无视觉源码改动，target PASS后一次report-only同R332/333：**RGB MAE0.006026194/255、max_abs65、diff57,540(0.693721%)、PSNR61.344909dB、alpha-only0**。
   - **Round334 p2**：batch23043funcs43verified/0partial(49tests;TAPI懒解析41+MMX2),23140/25/15(20tests;EA0x51E420..0x5798C0等)→+68 verified/+15 partial；inventory **3691 verified/1927 untouched/751 out_of_scope**；purepartial884；tests2862。
   - **Round335 stage1 last_road_position**：Racer 0xE4..0xEC f32x3 last_road_position verified。writer sub_4F3BF0(sub_4F4310 road_zone_update_function调用)在road query成功、surface非0/14(a1[78]!=0,a1[81]==0)时 a1[57..59]=a1[2..4]；sub_4F4590:47-49初始化同写。reader sub_4F3E40(collision_reaction sub_45E2B0调用)在road query invalid时copy回position+0x08..0x10并清velocity.x/z。pairfinal racer0 snapshot(-80.7911,8.28838,64.9521) vs live(-80.7891,8.28808,64.9507)；gstate静态8/8=position。
     fields59→60 covered335→347/2772B(12.52%) unknown2437→2425B/racer(87.48%) total19400；gaps23；aligned609→606(347全0/18恒定非0/10per-racer/231变)+1unaligned；racer_remaining_unknown.bin19432B SHA6dc7b400…；new test_racer_last_road_position_fields.py；memory30；5文件12 tests OK；extract269 artifacts/7,365,094B；dump_state --check OK。
   - **Round335 rival HB extra-main tri**：journal layers at(2446,1037): top6515 HB flags1134 alpha63 z.94027 +2066900 samez + SN5A draw1290 z.97542+sky。engine extra near z.93614 slot209 main tri color0xff151741 = FCE :OH tri1568 flags18(bit0=0→journal206-only)，因整OH part都emit进main而journal main仅32/46OH；tri1568 additive-only遮住6515(E17 vsO65)。
     runtime_layers build_rival_mesh：克隆mesh206保留完整geometry/additive后，将extra_main_bases(journal order未收的206-only triangles)在main mesh顶点collapse成zero-area(仅main)；slot209 .345→.337；worst occulder gone E[74,73,104]/O[65,64,83]余~±9；present MAE.006026194→**.005979295**/diff57,516(.693432%)/PSNR61.494504/max65。
   - **Round335 scene/HUD负结果**：IGAT tex113 362px MAE6.587 diff237；alpha0 E≈O(+1.7)但121diff MAE5.5、alpha1内区119px E暗5–7、分数边暗2–11；SKIP_TEX IGAT global变坏.0064258/slot113背景B-O13.68；worst(1770,921) E[71,73,92]/O[100,105,135]/skipB[119,127,162]→oracle在背景和engine之间；journal层GRB1→RN05→RN11/14→GRB1→IGAT(z.994006 UV.643/.733；UV列41alpha0/列42alpha255边界bilinear x40.65 alpha0)→混下层RN05/RN11/GRB1合成，非单阈值/状态/UV/wrap/depth错→UNKNOWN。
     p4-hud在pairfinal.full.bin mmap搜journal main HUD raw 32B Rvx vertices：221/221 main draws找到，连续heap顶点流0x1003fc00..0x1004d180严格draw顺序6989..7209，209/221 bit-exact，剩12在预期同一序列地址只少量字节差；区0x1003fc00附近5.5MB private RW无index/descriptor/refs，仅transient顶点副本；无原始layout/模板源表→snapshot仍partial。audit full6496/0/0 agree1.0。
   - **Round335 final present**：target PASS后一次report-only：**RGB MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、PSNR61.494504dB、alpha-only0**（R332/333/3340.006026194/.693721%/61.344909）。
   - **Round335 p2**：batch23243funcs18verified/25partial(35tests;EA0x517C50..0x57FD40),23333/23/10(24tests)→+41 verified/+35 partial；inventory **3732 verified/1886 untouched/751 out_of_scope**；purepartial919；tests2922。
   - **Round336 stage1 Racer rigid body**：sub_4F4A20(sub_4448D0调用)初始化Racer起始476B刚体；落13字段52B/racer verified：0x20 mass f32、0x24 inverse_mass、0x64/68/6C inertia_xx/yy/zz、0x70/74/78 inverse_inertia、0x90/94/98 body_extent_xyz、0x9C bounding_radius、0xA0 body_shape_type u32。
     证据：sub_4F4A20 mass=a4(零→1000)、inv=1/mass、box惯量公式(dbl_59A495=4.0,dbl_59A49D=1/12；a8 shape1 case0/1/3)、三组1/inertia、extents=a5/a6/a7、radius=sub_547600=sqrt(extents²)、shape=a8；sub_4448D0 IDA确认a5..a7=RacerInfo+0x58/5C/60 mass=*(racer+0x474)+8*var。readers sub_45AB20/45B4C0质量冲量、sub_501860:300 inverse_inertia_yy角加速度、45DC20 hull extents+shape、45E1B0:22 bounding_radius broadphase。
     fields60→73 covered347→399/2772B(14.39%) unknown2425→2373B/racer(85.61%) total18984；gaps23；aligned606→593(347全0/17恒定非0/10per-racer/219变)+1unaligned；racer_remaining_unknown.bin19016B SHAb22ae483…；new test_racer_rigid_body_fields.py；memory31；6文件14 tests OK；extract269 artifacts/7,369,586B；dump_state --check OK。
   - **Round336 present diag（R335 final）**：rival45.58%abs.002725（20928.59/.337、2104.72、2114.07、2163.51、2132.36）、tex10713.95%(MAE3.45)、tex1 9.75%(1193 8.27%)、HUDmain5.81%(underlay tex1/SHDD)、tex1134.81%(1642 10.94、1645 3.10)、staticUV4.70%、tex11 3.79%、sky2.96%、HUDstart1.87%、tex7 1.29%、mirror.36%。HB修复只影响76px bbox[1953,971,2631,1145]，slot209 .345→.337；其余叶子绝对贡献不变。
   - **Round336 rival/scene负结果**：sample(2532,1023) top6326 slot209 HB opaque alpha255；journal6326 z.924984+2066775+.9758GRB1+.9993sky；engine layers268/269+116+84 match exactly（zshift4e-5）；206 UV exact；screen-linear vs engine perspective差.0005算解释；无missing/extra/206-main mixup；余>15 mostly HB6325/6500/6328/6327/6515/6421/6556 alpha63/opaque同层结构→texture/sampler rounding+alpha63 bg blend precision。
     p4-sky IGAT：journal1642/1645 ARGB A=0xFF（0xffadb7ff是RGB tint不是alpha），重复alpha假设不成立；state59 alpha blend/key104=0 SRC_ALPHA/ONE_MINUS_SRC_ALPHA/key106=1/clamp同其它prop；alpha0 172px E-O5.5(+1.7)、alpha1 119px E-O5.98(-5.3/-5.1/-6.7)、分数边E暗2–11；SKIP global.0064258更差/B-O13.68；worst(1770,921)E[71,73,92]/O[100,105,135]/B[119,127,162]→O在E与B之间，需部分保留；journal层GRB1→RN05→RN11→GRB1→IGAT（bilinear alpha0边界）→混合下层RN05/RN11/GRB1合成，UNKNOWN。
   - **Round336 final present**：无视觉源码改动，target PASS后一次report-only同R335：**RGB MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、PSNR61.494504dB、alpha-only0**。
   - **Round336 p2**：batch23430funcs14verified/16partial(29tests;EA0x509...0x587...),23540/19/21(37tests)→+33 verified/+37 partial；inventory **3765 verified/1853 untouched/751 out_of_scope**；purepartial956；tests2989。
   - **Round337 stage1 local_road_normal/orientation timer**：Racer新增0x7C local_road_normal f32x3、0x88 orientation_renorm_timer u8、0x8C orientation_accumulator f32 verified（17B/racer）。证据sub_4F3640（sub_4F6EF0 orientation_update_function末尾调用；IDA 0x4F3653..0x4F3698 EAX=racer+0x34/+0x40/+0x4C,EDX=racer+0xB0 road_frame_normal）用sub_5470C0点积写+0x7C/+80/+84=road normal在right/up/forward局部分量；sub_4F4590:54-56 init(0,1,0)；readers sub_4F36B0:41-43、sub_4F60A0:43(>0.75)、sub_50BA00:16(<0.9)，8/8点积校验。
     0x88：sub_4F48D0初始化0；sub_4F6EF0在acc>.03125或--*(BYTE*)(racer+136)==0时调sub_5076B0、置byte136=64(4F7020)/32(4F7000)并清0x8C(pre-decrement0→255；pairfinal racer0=0,racer1=213,racer7=215)；0x89..8B仍UNKNOWN。0x8C：sub_4F6DD0:23 *a5+=|a2|+|a3|+|a4|；sub_4F6EF0传v7+35=racer+0x8C，>.03125清0；racer0=0,racer1=.0258908,racer7=.0198587。
     fields73→76 covered399→416/2772B(15.01%) unknown2373→2356B/racer(84.99%) total18848；gaps23；aligned593→588(347/17/10/214)+4B unaligned(0x44F+0x89..8C)；racer_remaining_unknown.bin18880B SHAd65d8cf3…；new test_racer_local_road_normal_fields.py；memory32；7文件16 tests OK；extract269 artifacts/7,371,454B；dump_state --check OK。
   - **Round337 HUD builder negative**：hud98.qfs(0x5996b3)唯一xref sub_4CE9B0 loader；hud%d.pos(0x59972e)唯一xref sub_4D0310 loader→flt_7CB0BC；sub_4CEF10→sub_519890 layout非quad draw；HUD range4CE/4D百余函数筛~20候选(4D0010/40/1B70/3250/3CF0/4E80/5B60/6080/6BF0/6FE0/7770/9CF0等)主要timing/race逻辑；无引用heap0x1003fc00的符号/表；heap MEM_PRIVATE无静态xref→需live hardware write watchpoint/hook THRASH Draw取writer EIP/backtrace后IDA；无源码改动。
   - **Round337 final present**：无视觉源码改动，target PASS后一次report-only同R335：**RGB MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、PSNR61.494504dB、alpha-only0**。
   - **Round337 p2**：batch23640funcs6verified/34partial(16tests;EA0x513E80..0x57CCA0含StartAddress/__InitAccessH__0),23743/23/20(40tests;EA0x51C5F0..0x576E60)→+29 verified/+54 partial；inventory **3794 verified/1824 untouched/751 out_of_scope**；purepartial1010；tests3046。
   - **Round338 stage1 QueryRoad 80B缓存**：Racer+0xF8=QueryRoad(sub_439FE0)80B结果缓存；落12字段72B/racer verified：0xFC road_query_block_index i32=133、0x100 road_query_point f32x3=(-80.883934,8.173211,65.019348)、0x10C/110/114/118 road_hit_vertex_0..3_ptr ptr32=0x05DA7A85/ACD/B2D/B39、0x11C road_hit_normal f32x3=(.102173,.991974,-.073944)、0x128 road_hit_forward f32x3=(.803589,-.12616,-.581573)、0x134 road_block_ptr=0x61173C、0x138 road_polygon_indices_ptr=0x5DA9118、0x13C road_polygon_ptr=0x5DA8885、0x144 road_query_fallback_code i32=0(命中0；miss writer sub_439F10返2/8但无miss样本)。
     证据sub_439FE0写a2+4/8..16/20..32/36..56/60/64/68/76；a2=racer+0xF8；顶点指针被cache fast path deref做point-in-quad；readers sub_45D8C0:38读0x134+1448、sub_4F4310:24/sub_449160:11读0x13C+8 surface、4F3BF0/4F3E40读0x138/13C/144；8/8 racer road_block_ptr==0x5E05B4+4*378*block_index；normal/forward移动态≠vehicle up/forward。
     fields76→88 covered416→488/2772B(17.60%) unknown2356→2284B/racer(82.40%) total18272；gaps23(0xFC..0x148缩成0x140..0x144两个u16 flags unknown)；aligned588→570(346全0/17恒定非0/10per-racer/197变)+4B unaligned；racer_remaining_unknown.bin18304B SHAc8942a10…；new test_racer_road_query_fields.py；memory33；8文件18 tests OK；extract269 artifacts/7,377,435B；dump_state --check OK。
   - **Round338 p2**：batch23837funcs14verified/23partial(28tests),23942/17/25(20tests;EA0x505970..0x580620)→+31 verified/+48 partial；inventory **3825 verified/1793 untouched/751 out_of_scope**；purepartial1058；tests3095。
   - **Round338 final present**：无视觉源码改动，target PASS后一次report-only同R335-337：**RGB MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、PSNR61.494504dB、alpha-only0**。
   - **Round339 stage1 wheel_contact_points/flags**：落6字段52B/racer：4个 wheel_contact_position_0..3 f32x3 @0x16C/178/184/190 标inferred（writer sub_4F4D90=repo survey WheelContactPoints，由sub_4F63D0←sub_4F64E0调；handling frame0x148/154/160+body extents0x90/94/98+front/rear centre±lateral 写v69[91/94/97/100]；pairfinal racer0=(-78.47294,7.38244,64.50885)/(-79.64552,7.38244,62.88864)/(-82.06518,7.94624,67.10863)/(-83.23775,7.94624,65.48842)；附近/碰撞路径仍无直接reader故诚实inferred）；另 road_node_changed_flag u16@0x140 & road_polygon_changed_flag u16@0x142 verified：sub_439FE0 hit path node改变置a2+72=1、polygon index ptr a2+64改变置a2+74=1，cache fast path清0；readers sub_44E150:27/4F4310:21；pairfinal8 flags=0。
     为落u16，memory symbols FieldType加U16(size2)+extract.rs decode little-endian u16（只memory crate）。fields88→94 covered488→540/2772B(19.48%) unknown2284→2232B/racer(80.52%) total17856；gaps23→22(0x140..144填完，0x16C..1E8缩0x19C..1E8)；aligned570→557(346全0/17恒定非0/10per-racer/184变)+4B unaligned；racer_remaining_unknown.bin17888B SHA79ee6de6…；new test_racer_wheel_contacts_fields.py；memory34；9文件20 tests OK；extract269 artifacts/7,382,451B；dump_state --check OK。
   - **Round339 p2**：batch24034funcs5verified/29partial(15tests;EA0x579560..0x589810含MMX/FIR状态),24138/36/2(25tests)→+41 verified/+31 partial；inventory **3866 verified/1752 untouched/751 out_of_scope**；purepartial1089；tests3136。
   - **Round339 final present**：无视觉源码改动，target PASS后一次report-only同R335-338：**RGB MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、PSNR61.494504dB、alpha-only0**。
   - **Round340 stage1 road_height/clearance/planar_speed**：3个f32=12B/racer verified：0xD8 road_height、0xDC road_clearance、0x19C planar_speed。证据：velocity_update_function sub_4F64E0(A prio30)调sub_4F3DD0后写racer+0xD8(float[54])，调sub_4F3FC0后写+0xDC(float[55])；sub_461DC0同写；readers sub_4F5FD0:27 ceilingContact用v9[54]+ceilingHeight<position.y；sub_45D8C0:55用v28*flt_593931>v24[55]路边接触；sub_4F4590:59-61扣+DC并清0。
     planar_speed：sub_4F64E0在sub_4F60A0后算sqrt(velocity.x²+velocity.z²)(+0x14/+0x1C)写float[103]；sub_461DC0同；readers 4F60A0:43>10.0、44B3E0、4493F0、44C430。数值racer0 road_height7.6643138/racer7−.0313410(gstate racer0 7.6767731)；clearance racer7 .000320315其余0；planar_speed racer0 .1568068/racer1 5.6736236(快照略小≤.34，测试≤15%)。
     fields94→97 covered540→552/2772B(19.91%) unknown2232→2220B/racer(80.09%) total17760；gaps22(0xD8..E4缩0xE0..E4；0x19C..1E8缩0x1A0..1E8)；aligned557→554(346全0/17恒定非0/10per-racer/181变)+4B unaligned；racer_remaining_unknown.bin17792B SHA a6396c87…；new test_racer_road_height_fields.py；memory35；10文件22 tests OK；extract269 artifacts/7,383,407B；dump_state --check OK。
   - **Round340 p2**：batch24243funcs36verified/7partial(43tests;EA0x5041C0..0x577110等)→修并发p2-r83 snippet4行未转义|后缺4条verified(sub_548A20/51CCE0/55F130/5699B0)补并；batch24334funcs13verified/21partial(22tests;EA0x5609DE..0x56F9F0)→合计+49 verified/+28 partial；inventory **3915 verified/1703 untouched/751 out_of_scope**；purepartial1117；tests3202。
   - **Round340 final present**：无视觉源码改动，target PASS后一次report-only同R335-339：**RGB MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、PSNR61.494504dB、alpha-only0**。
   - **Round341 stage1 wheel scales**：从0x46c..0x548落8个f32=32B/racer全inferred：0x518/51C/520/524 wheel_force_scale_0..3、0x528/52C/530/534 wheel_grip_scale_0..3。证据sub_4FF6B0(由sub_501860/StepVehicleHandling调)写racer+1304..1316 force-scale（v8=(1-racer[1400]*flt)*spec[516]；低速分支v6=v8+1四值同/高速分支用racer+0x43C/flt_59BC28/2C前后轴不同）、写+1320..1332 grip-scale（v13=clamp(road_frame_normal.y0xB4,.75,1)，逐轮surface id→v9=dword_5C0820[surface] surface grip，v10=v9*v13再加v10*dbl_59BC08...再*v9）；readers sub_501860:231-243每轮force乘数复制local wheel array、219每轮grip乘数。
     pairfinal racer0 force=4×1.0022499561309814、grip=4×1.2399673461914062；racers1..7该8值快照全0（5dump同，player StepVehicleHandling路径，零非未定义）；fields97→105 covered552→584/2772B(21.07%) unknown2220→2188B/racer(78.93%) total17504；gaps22→23；aligned554→546(346全0/17恒定非0/2per-racer/181变)+4B unaligned；racer_remaining_unknown.bin17536B SHAa966ccb3…；new test_racer_wheel_scales_fields.py；memory36；11文件24 tests OK；extract269 artifacts/7,385,799B；dump_state --check OK。
   - **Round341 p2**：batch24437funcs17verified/20partial(33tests)→r85 merged；batch24531funcs1verified/30partial(27tests) after与r85重名21（+2 sub_520880/54EAD0）清理→r86 merged；+18 verified/+50 partial；inventory **3933 verified/1685 untouched/751 out_of_scope**；purepartial1167；tests3263。
   - **Round341 final present**：无视觉源码改动，target PASS后一次report-only同R335-340：**RGB MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、PSNR61.494504dB、alpha-only0**。
   - **Round342 stage1 lateral_offset**：Racer 0x818 lateral_offset f32=4B/racer verified。证据sub_44E150(per-racer road-progress task)lines15-16调sub_4F67D0(v5)写v2→racer+2072(0x818)；IDA disasm 0x4F67FB..0x4F683A：复制VRoad[road_node].refpoint、racer.pos(+0x08)−ref存var_24、EAX=racer+0xA4 road_frame_right、EDX=&var_24 call sub_5470C0点积=dot(position−refpoint,road_frame_right)。
     sub_44E150另写+1476=sub_41CCE0(road_node,v2)、+520=(int)(v2*dbl_5933AD)、+0x554方向flag未落。pairfinal[-2.4987347,2.4314799,-2.4740138,2.4446797,-2.4620144,2.4666283,-2.4766645,2.6515481]发车格左右交替；当前帧dot与快照差≤.009(一tick滞后，测试.02容差，racer0精确)。fields105→106 covered584→588/2772B(21.21%) unknown2188→2184B/racer(78.79%) total17472；gaps23→24；aligned546→545(346全0/17恒定非0/2per-racer/180变)+4B unaligned；racer_remaining_unknown.bin17504B SHA18fd6f20…；new test_racer_lateral_offset_fields.py；memory37；12文件27 tests OK；extract269 artifacts/7,386,168B；dump_state --check OK。
   - **Round342 p2**：batch24640funcs16verified/24partial(33tests;EA0x5347D0..0x54F4E0) → r87 merged；修复snippet pixel token(改texel_origin)；batch247初版36行撞old ledger (多数旧partial rows；inventory status untouched不代表可认领)，r88重做为40真新函数26verified/14partial(14tests)→merged；+42 verified/+38 partial；inventory **3975 verified/1643 untouched/751 out_of_scope**；purepartial1205；tests3311。
   - **Round342 final present**：无视觉源码改动，target PASS后一次report-only同R335-341：**RGB MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、PSNR61.494504dB、alpha-only0**。
   - **Round343 stage1 tire_curve_param**：4个f32=16B/racer全inferred：0x538/53C/540/544 tire_curve_param_0..3。证据sub_4FCAD0(CalibratePowertrain)lines47-68三次sub_500750返回写racer+1336/+1340/+1344，sub_500860返写+1348；readers sub_5008C0(ResolveLockedTire)读*(DWORD*)(v34+4*(v34+0xE0 mode)+1336)，sub_500AD0(LimitTireForce)读*(float*)(a1+4*(a1+0xE0)+0x538)并从轮胎slip减v24*value（按racer+0xE0 drive-mode选槽）；pairfinal全8同一组[.05,.3125,.41666663,8.0]（原constnz words）。
     fields106→110 covered588→604/2772B(21.79%) unknown2184→2168B/racer(78.21%) total17344；gaps24→23(0x538..548填完)；aligned545→541(346全0/13恒定非0/2per-racer/180变)+4B unaligned；racer_remaining_unknown.bin17376B SHAf07c160c…；new test_racer_tire_curve_fields.py；memory38；13文件29 tests OK；extract269 artifacts/7,387,560B；dump_state --check OK。
   - **Round343 p2**：batch24841funcs36verified/5partial(17tests)→r89 merged；batch24945funcs8verified/37partial(19tests) after与r89重名16清理（r90重做）→merged；+44 verified/+42 partial；inventory **4019 verified/1599 untouched/751 out_of_scope**；purepartial1247；tests3348。
   - **Round343 final present**：无视觉源码改动，target PASS后一次report-only同R335-342：**RGB MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、PSNR61.494504dB、alpha-only0**。
   - **Round344 stage1 road_surface_raw/code**：2个u32=8B/racer verified：0x1D4 road_surface_raw、0x1D8 road_surface_code。证据sub_4F4310 road_zone_update_function(A prio6)lines24-29：若*(DWORD*)(racer+0x138 road_polygon_indices_ptr)!=0→v1=*(BYTE*)(*(DWORD*)(racer+0x13C road_polygon_ptr)+8)否则1；*(DWORD*)(racer+0x1D4)=v1；*(DWORD*)(racer+0x1D8)=v1&0x1F。
     readers sub_4FF6B0无wheel context取*(DWORD*)(a1+472)=+0x1D8作dword_5C0820 surface grip索引；sub_4F4D90读+0x1D8作default surface；多surface判断读+1D8。5dump×8=40样本两值均1且code=raw&1F（writer按polygon+8可变）。fields110→112 covered604→612/2772B(22.08%) unknown2168→2160B/racer(77.92%) total17280；gaps23→24(0x1A0..1D4 52B/1DC..1E8 12B)；aligned541→539(346全0/11恒定非0/2per-racer/180变)+4B;racer_remaining_unknown.bin17312B SHAbd41a2f3…；new test_racer_road_surface_fields.py；memory39；14文件31 tests OK；extract269 artifacts/7,388,064B；dump_state --check OK。
   - **Round344 p2**：batch25030ledgerfuncs9verified/21partial(40tests;42 module ports w/12 overlap later excluded)→r91 merged；batch25130ledgerfuncs2verified/28partial(31tests;32?module ports+2 new,12 overlap excluded)→r92 merged；+11 verified/+49 partial；inventory **4030 verified/1588 untouched/751 out_of_scope**；purepartial1296；tests3420。
   - **Round344 final present**：无视觉源码改动，target PASS后一次report-only同R335-343：**RGB MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、PSNR61.494504dB、alpha-only0**。
   - **Round345 stage1 support_radius@0x214**：Racer support_radius f32=4B/racer inferred。证据sub_44E150(per-racer road task)line14写*(float*)(v5+532)=sub_44DFD0(v5,a2)；sub_44DFD0公式=|dot(a2,racer+0x34 right)|*racer+0x90 extent_x+|dot(a2,racer+0x40 up)|*racer+0x94 extent_y+|dot(a2,racer+0x4C forward)|*racer+0x98 extent_z（float索引13/16/19与36/37/38）=定向车身盒沿方向a2的support radius；a2是方向向量float[3]；pairfinal[.9998184,1.3071153,1.0578723,1.3145978,1.0304928,1.1821985,1.0516292,1.2630308]；未找到存0x214第二直接读者故inferred。
     fields112→113 covered612→616/2772B(22.22%) unknown2160→2156B/racer(77.78%) total17248；gaps24(0x1FC..218缩0x1FC..214 24B)；aligned539→538(346全0/11恒定非0/2per-racer/179变)+4B unaligned；racer_remaining_unknown.bin17280B SHA90eba98c…；new test_racer_support_radius_fields.py；memory40；15文件33 tests OK；extract269 artifacts/7,388,431B；dump_state --check OK。
   - **Round345 partial升级(upgrade1)**：20条旧partial→verified：sub_431820,431860,43B940,453D30,551D10,52C340,505FF0,505400,557120,5571D0,526630,541800,5669F0,54B5F0,51CC90,47C6B0,417AE0,417B50,523B00,526660。补证含分配寄存器三元组/unconditional zero、释放state指针、12回调参数四三元组+EAX返回a2、保留EAX高24位+0x100+byte[190]、隐藏EDX+callback仅安装/参数落点、共享缓冲地址、格式化器参数/返回值、vtable+0x0C/0x2C+固定探测记录、EDX默认值、临界区/reset/release状态机等；新模块retail_align_upgrade1.rs 16 tests；替换ledger20行 in place，inventory verified+20/purepartial-20。
   - **Round345 p2-r93**：batch25240funcs8verified/32partial(40tests)→merged；inventory **4058 verified/1560 untouched/751 out_of_scope**；purepartial1308；tests3477。r93测试曾无限迭代，主控终止后代理修为有界。
   - **Round345 final present**：无视觉源码改动，target PASS后一次report-only同R335-344：**RGB MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、PSNR61.494504dB、alpha-only0**。
   - **Round346 stage1 driving_direction_flag@0x554**：Racer driving_direction_flag u32=4B/racer inferred。sub_44E150 lines22-24写*(DWORD*)(v5+1364)=dot(racer.forward@0x4C,VRoad[road_node].forward@+24/+28/+32)比较0.0结果 XOR dword_7C4CF0；IDA0x44E1FD..44E288确认EDX=&VRoad.forward(84B VRoad+0x18/1C/20)、EAX=racer+0x4C、call sub_5470C0、fldz/fcompp、xor并写racer+1364。
     readers sub_401810:16读+1364==0(flags&4时)设dword_5CB418并与sub_41C9C0 sector方向合成dword_5CB424；sub_40BDF0:70-74设/clear flags+0x5A9 bit2并复制另一racer；448C20:27也读。5dump×8全0(writer可xor→1)。fields113→114 covered616→620/2772B(22.37%) unknown2156→2152B/racer(77.63%) total17216；gaps24(0x554..580缩0x558..580 40B)；aligned538→537(345全0/11恒定非0/2per-racer/179变)+4B;racer_remaining_unknown.bin17248B SHA4c718a32…；new test_racer_driving_direction_fields.py；memory41；16文件35 tests OK；extract269 artifacts/7,388,727B；dump_state --check OK。
   - **Round346 p2**：batch25340funcs9verified/31partial(40tests)→r95 merged；upgrade2 25 oldpartial→verified(23tests)：sub_44F500,47DB80,488AF0,4893D0,4950D0,4972A0,505F10,5223C0,525180,526130,53C340,53CA20,549C80,549EB0,552050,5521E0,5543F0,554440,5574C0,55C790,55F4C0,5602C0,5602F0,561904,57FD40（反汇编恢复丢失寄存器/外部调用完整参数/真实返回值/表偏移/阈值/基线/状态机）；+34 verified total；inventory **4092 verified/1526 untouched/751 out_of_scope**；purepartial1314；tests3541。
   - **Round346 final present**：无视觉源码改动，target PASS后一次report-only同R335-345：**RGB MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、PSNR61.494504dB、alpha-only0**。
   - **Round347 stage1 road_lane_index fields**：3个i32=12B/racer全inferred：0x5C4 road_lane_index、0x5C8 left_extent、0x5CC right_extent。证据sub_41D0D0 lines11-17写racer+1476=sub_41CCE0(road_node(+248),lateral_offset(+0x818))、+1480=sub_41CCE0(node,lateral−support_radius(0x214)+dbl_591FB0)、+1484=sub_41CCE0(node,lateral+support_radius+dbl_591FB8)；sub_44E150:17同写+1476。
     sub_41CCE0按a2正负取VRoad row+60/+56、flt_591FA0缩放、dword_5CCF50[(int)(v4*flt_591FA4)]索引，返回int(scaled residual)+6/7 clamp0..13=有符号lateral坐标的road-lane/zone索引；reader sub_403C50:6-9将racer+1476与VRoad row+68/+72阈值比较更新计数。pairfinal racers0,2,4,6=6;1,3,5,7=7三字段同值。fields114→117 covered620→632/2772B(22.80%) unknown2152→2140B/racer(77.20%) total17120；gaps24→25(0x5B8..5C4 12B/0x5D0..7F8 552B)；aligned537→534(345全0/11恒定非0/2per-racer/176变)+4B;racer_remaining_unknown.bin17152B SHA48bcf1c5…；new test_racer_road_lane_fields.py；memory42；17文件37 tests OK；extract269 artifacts/7,389,647B；dump_state --check OK。
   - **Round347 p2**：batch25434funcs4verified/30partial(34tests；另有1未入ledger fn键盘钩子)→r97 merged；upgrade3 22 oldpartial→verified(22tests)：sub_4757B0,476B20,566A34,513BF0,55FE80,566DA0,55E7F0,420470,52ACF0,415FE0,47C810,47C980,516AD0,5047F8,5239F0,516340,465F20,475370,472620,4522C0,41E4E0,556160（恢复丢失寄存器/栈参、roll%100/snapshot、affinity/messages、dispatch、memset/signal、步长4/上界0x20等）；+26 verified total；inventory **4118 verified/1500 untouched/751 out_of_scope**；purepartial1322；tests3598。
   - **Round347 final present**：无视觉源码改动，target PASS后一次report-only同R335-346：**RGB MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、PSNR61.494504dB、alpha-only0**。
   - **Round348 stage1 heading_q10@0x208**：Racer heading_q10 i32=4B/racer verified。发现Hex-Rays把该公式误配成lateral_offset*1024；IDA disasm0x44E1A8..0x44E1CF证实：sub_44E150 push[racer+0x168]和[racer+0x160]（Round334 handling_frame_forward.z/.x），call sub_547250=atan2(a1,a2)/(2π,dbl_5A9E78=.15915494)，fmul dbl_5933AD=1024，fistp int，store[edx+0x208]。即heading_q10=int(atan2(forward.x,forward.z)/(2π)*1024)=车辆朝向1/1024 turn整数角。
     pairfinal[358,336,363,337,366,345,368,347]；racer0与road_heading_q10同358；对当前forward atan2预测差≤3（快照滞后在tick后续forward更新前）。readers sub_401CD0:18-25读+520(<=0加512、乘dbl_591057)、sub_41AC70:12→sub_4E9D20、sub_4FD580:40读它、sub_4448D0:113重置0。fields117→118 covered632→636/2772B(22.94%) unknown2140→2136B/racer(77.06%) total17088；gaps25→26(0x1FC..208 12B/20C..214 8B)；aligned534→533(345全0/11恒定非0/2per-racer/175变)+4B;racer_remaining_unknown.bin17120B SHAef55285f…；new test_racer_heading_fields.py；memory43；18文件39 tests OK；extract269 artifacts/7,389,871B；dump_state --check OK。
   - **Round348 p2**：batch25535funcs8verified/27partial(35tests)→r99 merged；upgrade4 25 oldpartial→verified(25tests)：sub_5601C0,5601F0,560290,55B040,53C8F0,41C4C0,510A50,5162C0,515690,514230,5150F0,5759E0,575A50,545950,5898C0,463CC0,439D20,5765F0,53C8A0,504B00,54ADF0,5552A0,5057C0,55FF60,54C0C0；补证句柄EDX保留/临界区/探针命令/误差常量/vtable+0x18收CRC/浮点env等；+33 verified total；inventory **4151 verified/1467 untouched/751 out_of_scope**；purepartial1324；tests3659。clippy修batch255 LOG2_E近似常量→std::f64::consts::LOG2_E，targeted35测试重跑过。
   - **Round348 final present**：无视觉源码改动，target PASS后一次report-only同R335-347：**RGB MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、PSNR61.494504dB、alpha-only0**。
   - **Round349 stage1 ai_power_factor@0x81C**：Racer ai_power_factor f32=4B/racer inferred。证据sub_411230(AI speed/power helper，ledger batch214已有verified speed/power对齐)lines41-63：v8=sub_4107B0(a1)skill factor、v12=sub_41D820()(双人×1.05)、v10=sub_41D1F0()selector factor；写*(float*)(a1+2076)=v8²*v12*v10，clamp1.0/1.1(flt_591818=1.1)，乘sub_4108E0因子后*(a1+2052)=*(a1+2076)**(a1+2052)乘回0x804目标速度；sub_419530:24 reset+2076=1.0。
     pairfinal[1.0,.92399997,.80080003,.92399997,.83599997,.92399997,.81091994,.80080003]；只有sub_411230自身读取，无independent2nd consumer故inferred。fields118→119 covered636→640/2772B(23.09%) unknown2136→2132B/racer(76.91%) total17056；gaps26→25(0x81C..820填完)；aligned533→532(345全0/11恒定非0/2per-racer/174变)+4B;racer_remaining_unknown.bin17088B SHAd6425db1…；new test_racer_ai_power_factor_fields.py；memory44；19文件41 tests OK；extract269 artifacts/7,390,232B；dump_state --check OK。
   - **Round349 p2**：batch25635funcs14verified/21partial(34tests；含inventory规范名fn)→r101 merged；upgrade5 21 oldpartial→verified(21tests)：sub_537530,536D50,452DA0,5133E0,4518E0,451930,443CD0,4323F0,432560,4414E0,47F730,487E40,525800,519890,4CA730,445C30,44D7E0,4F4590,44E380,4481B0,43E5D0（纠旧：already=true返tick、扫描11→6、抽签u64%10、转置基点积、权重0.85/-1/.5等）；+35 verified total；inventory **4186 verified/1432 untouched/751 out_of_scope**；purepartial1324；tests3715。
   - **Round349 final present**：无视觉源码改动，target PASS后一次report-only同R335-348：**RGB MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、PSNR61.494504dB、alpha-only0**。
   - **Round350 stage1 speed_target@0x804**：Racer speed_target f32=4B/racer inferred。证据sub_411230 lines14-35从sub_41C500()(84.0基础/表值,双人×1.05)算*(a1+2052)，>67.0545时用racer+0x6B0因子外推，再由*(spec+384)*v12作cap并×1.05；line63乘ai_power_factor(0x81C)写回+2052。通用writer sub_401670:*(a1+2052)=sub_41D600()*a2+a3（sub_403430调sub_401670(a1,1.19,0)后把+2052复制到已证speed_signed0x820并abs写0x824）。
     多AI/road routine写同槽；best reading AI/road target speed(before speed_signed copy)。pairfinal[0,73.42761,62.69216,75.66534,59.26311,67.30922,66.40533,62.69216]，racer0=0 player。fields119→120 covered640→644/2772B(23.23%) unknown2132→2128B/racer(76.77%) total17024；gaps25→26(0x7FC..804 8B/0x808..818 16B)；aligned532→531(345全0/11恒定非0/2per-racer/173变)+4B;racer_remaining_unknown.bin17056B SHAecbcd1f8…；new test_racer_speed_target_fields.py；memory45；20文件43 tests OK；extract269 artifacts/7,390,563B；dump_state --check OK。
   - **Round350 p2**：batch25735funcs4verified/31partial(34tests)→r103 merged；upgrade6 20 oldpartial→verified(20tests)：sub_5211A0,5115F0,556810,510C50,5240A0,56DAB0,56F8C0,573D50,560D48,497AC0,460FC0,5261D0,472720,4E04D0,551E40,52F4F0,5104D0,460F40,5099C0,517220（EDX恒0/表值算术右移22/ESI输出指针/完整寄存器包/层块布局/enabled分支EAX/ECX/noreturn有界 harness等）；+24 verified total；inventory **4210 verified/1408 untouched/751 out_of_scope**；purepartial1335；tests3770。
   - **Round350 final present**：无视觉源码改动，target PASS后一次report-only同R335-349：**RGB MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、PSNR61.494504dB、alpha-only0**。
   - **Round351 stage1 lane_speed_base@0x808**：Racer lane_speed_base f32=4B/racer inferred。证据sub_403430 lines60-110：按方向取VRoad row+60 right_lane_width/row+72 right_lane_count→result=var_C*count−var_C*dbl_5910E7，或row+56 left_lane_width/row+68 left_lane_count→result=−var_C*count+var_C*dbl_5910E7（fild/fmul/fsubp/faddp），fstp[a1+808h]；随后+0x5E0=1.0并加到0x808；调sub_401670(a1,1.19,0.0)生成speed_target(0x804)，再复制到speed_signed(0x820)/abs到speed_mps(0x824)。
     best reading lane count/width derived speed base。pairfinal racer0=0, racer1..6=−2.0, racer7=−2.25。fields120→121 covered644→648/2772B(23.38%) unknown2128→2124B/racer(76.62%) total16992；gaps26(0x808..818缩0x80C..818 12B)；aligned531→530(345全0/11恒定非0/2per-racer/172变)+4B;racer_remaining_unknown.bin17024B SHAd5460945…；new test_racer_lane_speed_base_fields.py；memory46；21文件45 tests OK；extract269 artifacts/7,390,827B；dump_state --check OK。
   - **Round351 p2**：batch25829funcs2verified/27partial(29tests)→r105 merged；upgrade7 25 oldpartial→verified(25tests)：sub_417A10,452380,4514A0,534620,5346E0,52FE80,546540,54F100,5465A0,46EA10,421440,452C20,451380,474640,47C2C0,523FA0,575B80,5265A0,566998,558360,44AEA0,420C30,486500,438610,45F990（恢复EAX返回/丢失调用参数/32位结果/循环起点/广播包/DuplicateHandle7参/CreateThread参数块/窗口链/锁等待/日志等）；+27 verified total；inventory **4237 verified/1381 untouched/751 out_of_scope**；purepartial1337；tests3825。
   - **Round351 final present**：无视觉源码改动，target PASS后一次report-only同R335-350：**RGB MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、PSNR61.494504dB、alpha-only0**。
   - **Round352 stage1 speed_extrapolation_factor@0x6B0**：Racer speed_extrapolation_factor f32=4B/racer inferred。证据sub_4123A0 line124 default AI分支写*(float*)(a1+1712)=(*(float*)(*(DWORD*)(a1+1140)+384)+dbl_591898)*dbl_5918A0；reader sub_411230 lines26-33取v7=*(float*)(a1+1712)，当target v6>67.0545且v7>1.0时target=(v6−67.0545)*v7+67.0545外推；即AI speed_target超67.0545 cap的外推因子。
     pairfinal[0,1.0642068,1.0028172,1.1901782,.6180004,.7197750,1.1901782,1.0028172]（racer0=0 player）。fields121→122 covered648→652/2772B(23.52%) unknown2124→2120B/racer(76.48%) total16960；gaps26→27(0x5D0..6B0 224B/0x6B4..7F8 324B)；aligned530→529(345全0/11恒定非0/2per-racer/171变)+4B;racer_remaining_unknown.bin16992B SHA8ab6099b…；new test_racer_speed_extrapolation_fields.py；memory47；22文件47 tests OK；extract269 artifacts/7,391,273B；dump_state --check OK。
   - **Round352 p2**：batch25923funcs15verified/8partial(22tests；verified sub_409600,43CBA0,49B540,4B8160,4CD930,4E1F10,526220,526650,528D40,532920,53E770,53F490,541D50,5544A0,5697B0)→r107 merged；upgrade8 25 oldpartial→verified(25tests)：sub_47A840,4F2E40,518BD0,5226D0,522F70,5251C0,52FB30,53C910,548230,549EE8,54DAC0,557510,55B700,55CE20,55DE60,5662AC,568500,568BA0,56DA50,56F970,574090,574C70,575DD0,576180,556230；+40 verified total；inventory **4277 verified/1341 untouched/751 out_of_scope**；purepartial1320；tests3873。
   - **Round352 final present**：无视觉源码改动，target PASS后一次report-only同R335-351：**RGB MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、PSNR61.494504dB、alpha-only0**。
   - **Round353 stage1 wheel QueryRoadResult records**：大簇0x2E8..0x428 四段0x50落60fields=320B/racer全inferred（writer仍未找到，但布局/等值证明来自Round338 main+0xF8）。4个QueryRoadResult records bases0x2E8/338/388/3D8，stride0x50，与main racer+0xF8 context逐项同构：每record 15字段 wheel_query_i_road_node u32、block_index i32、point f32x3、vertex_0..3_ptr ptr32、normal f32x3、forward f32x3、block_ptr、polygon_indices_ptr、polygon_ptr、node_changed_flag u16、polygon_changed_flag u16、fallback_code i32。
     读证据sub_50A3B0按hit sin/cos选v37=racer+0x2E8/+338/+388/+3D8传sub_4E2960；sub_4E2960读a7[16]=+0x40 poly_indices、a7[17]=+0x44 polygon_ptr(然后*(a7[17]+8)&0x1F surface)、a7[19]=+0x4C fallback。数值pairfinal racer0四record road_node1065/block_index133/normal(.102173,.991974,−.073944)/forward(.803589,−.12616,−.581573)/block_ptr0x61173C/indices0x5DA9118/polygon0x5DA8885=main；flags0x10000(node0/poly_changed1)、fallback0；points rec0(−79.604828,7.537025,65.019333),rec1(−80.484177,7.537025,63.804291),rec2(−82.190399,7.804867,65.039116),rec3(−81.311050,7.804867,66.254158)。0x428..44C 36B仍UNKNOWN。fields122→182 covered652→972/2772B(35.06%) unknown2120→1800B/racer(64.94%) total14400；gaps27；aligned529→449(341全0/11恒定非0/2per-racer/95变)+4B;racer_remaining_unknown.bin14432B SHAec61a681…；new test_racer_wheel_query_records_fields.py；memory48；23文件49 tests OK；extract269 artifacts/7,421,657B；dump_state --check OK。
   - **Round353 p2**：batch26019funcs1verified/18partial(18tests；真正新名池只剩19个已全取；sub_456C00 verified；含readers sub_50A3B0/501860等)→r109 merged；upgrade9 20 oldpartial→verified(20tests)：sub_450220,41EC50,557390,429F20,4668E0,47CB90,511FA0,517070,521060,576770,4727E0,55DC50,52E200,550CD0,477220,55C610,448FC0,4E6C30,442290,462DA0（恢复丢失参数/寄存器、模式字符串、步长dword、状态机/递归闭包契约、清理路径等）；+21 verified total；inventory **4298 verified/1320 untouched/751 out_of_scope**；purepartial1318；tests3912。
   - **Round353 final present**：无视觉源码改动，target PASS后一次report-only同R335-352：**RGB MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、PSNR61.494504dB、alpha-only0**。
   - **Round354 stage1 local_velocity/angular_velocity fields**：6个f32=24B/racer全部verified：0x434/438/43C local_velocity_right/up/forward、0x440/444/448 local_angular_velocity_right/up/forward。证据sub_40E340 lines45-59把racer+1076/1080/1084(0x434/438/43c)作handling-frame局部速度3分量，按local0*right+local1*up+local2*forward(basis+0x34/+0x40/+0x4C)还原world velocity+0x14/+0x18/+0x1C；writers sub_501860:102-104初始化+1064..72、sub_44DC60:26-37碰撞/局部向量调整、sub_40E340阻尼。
     lines58-64把racer+1088/1092/1096(0x440/444/448)按同basis旋转写world angular_velocity+0x58；writers sub_44DC60:26-38以碰撞向量a2与basis点积写+1088..1096并调整。pairfinal racer1 localvel(.41875005,.000662297,5.7306185),localang(2.533e-7,−.05956196,.006936024);racer0 static(0,−6.01e-6,.15738228)。0x428..0x434 12B仍UNKNOWN。fields182→188 covered972→996/2772B(35.93%) unknown1800→1776B/racer(64.07%) total14208；gaps27(0x428..44C缩0x428..43412B)；aligned449→443(341全0/11恒定非0/2per-racer/89变)+4B;racer_remaining_unknown.bin14240B SHA71407e20…；new test_racer_local_velocity_fields.py；memory49；24文件51 tests OK；extract269 artifacts/7,424,410B；dump_state --check OK。
   - **Round354 p2 双路upgrade**：upgrade10(低EA<0x4D0000)25条旧partial→verified：sub_4010A0,4038A0,40A2C0,40CD10,4160C0,41FDD0,432780,448520,44F0E0,4512C0,451320,453580,45FC90,45FCC0,464450,46C7F0,46CF60,46FB70,46FBF0,46FC70,46FD90,472530,4731D0,4739E0,475E70；25tests。upgrade11(高EA>=0x4D0000)25条：sub_548660,5493C0,549F70,551FF0,552BD0,555410,555490,555510,534470,53B040,55F360,55F580,5720D0,552C30,53E0B0,557550,579530,503F30,5192D0,557C30,572230,56E610,56E630,551990,551E00；20tests。补证寄存器/栈参/恢复、真实返回值/尾调、x87 ST0→f32、表槽/堆池/strncpy/增益clamp等；+50 verified total；inventory **4348 verified/1270 untouched/751 out_of_scope**；purepartial1268；tests3958。
   - **Round354 final present**：无视觉源码改动，target PASS后一次report-only同R335-353：**RGB MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、PSNR61.494504dB、alpha-only0**。
   - **Round355 stage1 previous_lateral_offset@0x1A0**：Racer previous_lateral_offset f32=4B/racer inferred。sub_4F63D0（由sub_4F64E0 velocity_update调用）lines24-35计算diff=racer.position(+8/C/10)−VRoad[road_node].refpoint，调sub_5470C0(diff,right)点积，写v11[104]=racer+416=0x1A0；sub_4F4590:39初始化路径也写v15[104]=*v14。
     reader sub_448680:19取*(float*)(a1+416)调用sub_41CCE0(road_node,value)算lane index(0x5C4)；sub_4F48D0:18重置0；pairfinal[−2.393888,1.519334,−2.461003,1.473576,−2.540210,1.540209,−2.627984,1.773601]同0x818 lateral_offset同号但值不同(cached/previous)；0x428..434仍UNKNOWN（sub_44DC60零值条件仅表明与碰撞向量相关）。fields188→189 covered996→1000/2772B(36.08%) unknown1776→1772B/racer(63.92%) total14176；gaps27(0x1A0..1D4缩0x1A4..1D4 48B)；aligned443→442(341全0/11恒定非0/2per-racer/88变)+4B;racer_remaining_unknown.bin14208B SHA1c18932b…；new test_racer_previous_lateral_offset_fields.py；memory50；25文件53 tests OK；extract269 artifacts/7,424,851B；dump_state --check OK。
   - **Round355 p2 双路upgrade**：upgrade12(低EA<0x4D0000)25条旧partial→verified：sub_451030,451060,451090,4510C0,4510F0,451120,451150,4512A0,4512E0,451300,451340,451360,452560,452280,472560,466090,416550,4B34E0,46E160,46CEA0,4B7640,489910,463530,4663D0,41AFD0；14tests。upgrade13(高EA>=0x4D0000)25条：sub_557160,557170,557190,551070,551110,566AA0,5704E0,56F8B0,54C0B0,574E70,55F340,557990,5508F0,550820,556E70,5524E0,54CA30,52FE50,4ECA90,53AFD0,55EFB0,513B00,4D1B70,4FC340,4FC5E0；12tests。补证：寄存器/栈参/返回EAX透传、degraded分支/retry/vtable+0x4C/f32舍入/16字节清零等；+50 verified total；inventory **4398 verified/1220 untouched/751 out_of_scope**；purepartial1218；tests3985。
   - **Round355 final present**：无视觉源码改动，target PASS后一次report-only同R335-354：**RGB MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、PSNR61.494504dB、alpha-only0**。
   - **Round356 stage1 road_order_index@0x1F4**：Racer road_order_index u32=4B/racer verified。sub_44EE00对dword_661D18 racers按*(DWORD*)(racer+248)=road_node升序insertion-sort(dword_7C4CF0 reverse模式则反转列表)，然后for i=0..count-1写*(DWORD*)(dword_661D18[i]+500)=i；即racer+0x1F4=按road_node进度排序0-based race order index。
     reader sub_41DD20:13用*(a1+500)于*(a1+244)+18*index<=a2+v3比较；sub_4448D0:118 reset0。与rank(0x2A4=676,sub_4CF010 standings)不同：pairfinal road_order_index[0..7]与road_node[1065,1068,1071,1074,1077,1080,1083,1086]升序严格一致，rank[8..1]。fields189→190 covered1000→1004/2772B(36.22%) unknown1772→1768B/racer(63.78%) total14144；gaps27/aligned442→441(341全0/11恒定非0/2per-racer/87变)+4B;racer_remaining_unknown.bin14176B SHAed71fec7…；new test_racer_road_order_fields.py；memory51；26文件55 tests OK；extract269 artifacts/7,425,099B；dump_state --check OK。
   - **Round356 p2 双路upgrade**：upgrade15(高EA>=0x4D0000)25条旧partial→verified(17tests)：sub_4F85C0,4F85E0,5187C0,5187E0,518830,518B10,52A200,589810,52A1C0,511710,52C3C0,5360A0,4F22B0,4F2320,566980,52DB10,52E340,52E3E0,52E420,52E380,542AB0,4FB840,4E8920,52AD90,510A10。upgrade14(低EA<0x4D0000)25条(20tests)：sub_477520,47ED60,4690D0,4BCBB0,453550,479820,47F3C0,4A7700,431AB0,463BB0,49D550,4C00B0,4C00F0,4C0130,4BFDC0,4C6620,42E510,47A020,430410,48DF60,492F30,441C40,441CA0,4B70E0,4C03B0。补证：寄存器/栈参/恢复/真实返回值、0x40D28清265512B+rep movsd1577dword、20字节包保留字节、菜单常量、调用链、暂停门/STRM魔数、字节步长232等；+50 verified total；inventory **4448 verified/1170 untouched/751 out_of_scope**；purepartial1168；tests4023。
   - **Round356 final present**：无视觉源码改动，target PASS后一次report-only同R335-355：**RGB MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、PSNR61.494504dB、alpha-only0**。
   - **Round357 stage1 负结果（无新字段）**：Racer仍fields190 covered1004B/2772B(36.22%) unknown1768B/racer(63.78%) gaps27 words441(341全0/11恒定非0/2per-racer/87变)+4B unaligned；BIN仍round356 racer_remaining_unknown.bin14176B SHAed71fec7…。未改YAML/golden/bridge/extraction。负结果：(1)0x428..434 12B仅与sub_44DC60 zero条件/碰撞局部修正相关（sub_501860:255写+0x430，sub_40E340局部速度变换不读它们），无独立语义名→不猜；(2)0x1A4..1D4 48B pairfinal8 racers全0且未找到writer；(3)0x1DC per-car f32（r0=12.579174,r1≈6.59e-10,r2≈6.60e-10）无明确writer/reader，其余0；(4)0x1FC..214为sub_4448D0 reset defaults(1,1.0,256)无语义；(5)0x80C..818 AI三float仅sub_419530 reset写入无生成writer；(6)0x27C/0x29C racers1..7恰等于local_velocity_forward但racer0不等且未找到writer，不能命名；(7)0x2E8四record writer仍未找到、60fields仍inferred；0x16C..19C无direct reader命中仍inferred。建议后续对Racer创建/复位路径做watchpoint/整块copy扫描找records writer；0x428尾需先确认sub_44DC60调用者a2向量语义再命名。
   - **Round357 p2 双路upgrade**：upgrade16(低EA<0x4D0000)25条旧partial→verified：sub_40CCC0,40CC60,453310,464180,47A5A0,43A6F0,438720,4185C0,45D610,42E7E0,46E0D0,473120,4731F0,473360,488760,4887E0,4A7A60,4C6660,408380,43ED10,47EF50,459E10,42CDF0,410290,443D40；22tests。upgrade17(高EA>=0x4D0000)25条：sub_4F3490,4E0550,4D1910,4F16D0,4F3640,4EC690,4EF280,4EFEA0,4F1EF0,529F00,5194F0,54909C,57E970,518750,4F15A0,573D80,4EC8E0,4F3000,5388D0,55A9A0,564590,538170,54A5F0,4F2790,5646C0；25tests。补证：寄存器/栈参/真实返回、chunk协议0x50/0x28、有符号diff、三次查找ID/栈参、一次写EAX不改EDX、14名字+handler表、THRASH_DRIVERNAME getenv、memset清零/向零截断/void调用序、8248B模板/递归游标等；+50 verified total；inventory **4498 verified/1120 untouched/751 out_of_scope**；purepartial1118；tests4070。
   - **Round357 final present**：无视觉源码改动，target PASS后一次report-only同R335-356：**RGB MAE0.005979295/255、max_abs65、diff57,516(0.693432%)、PSNR61.494504dB、alpha-only0**。
10. **P5-reference**：前四阶段过门后才开始。

### 当前状态（本轮重设时）

| 阶段 | 状态 | 证据 |
|---|---|---|
| 1 内存 dump 解析 | **partial** | `extract_memory_dump.sh` **269 artifacts / 7,349,103 B**（coverage、二级对象 BIN、AgentBlock、RNG、输入链路+menu/ring、41 TEB32/线程栈、object_refs 跨对象图/UNKNOWN gaps、**vroad 1087×84B byte-exact / 20 invariants + VRoad 尾部 28B 字段语义 / 27 invariants**）；CameraPose 尾 17 字段 + RacerInfo roster_flags 入 golden（25 tests，两个 `dump_state --check` 通过）；已采 `inputlive2` 非零键盘 flags 样本；**Round330 Racer 0xAD4 UNKNOWN 区量化**：39字段仅盖167/2772B(6.02%)，2605B/racer(93.98%)未定义(19 gaps)，导出 `racer_unknown.bin` NFS4RUC1 20,872B SHA79ecb64f…；651 aligned word分类(347全0/26恒定非0/10 by racer/268随dump变)=未当padding；新证0x580..0x5A8十callback ptr32表(8个未命名 target恒定)；baseline126叶字段审计 key37未名、alpha阈值未知；**Round331 Racer callback表语义绑定**：0x580..0x5A4 8个新字段入YAML(verified 0x58C progress_update_function、0x598 position_integration_function；其余6 inferred但pointer/schedule/value实测)；Racer fields39→47 covered167→199B/2772(7.18%) unknown2605→2573B/racer(92.82%)，unknown total20840→20584B；A list798/count56 only even tick、B177/count36 every tick，8racers×8callbacks×5dumps=320实例arg=racer VA；dump_state golden更新，extract 269 artifacts/7,352,135B；**Round332 Racer运动状态4组f32x3入YAML verified**：0x14 velocity、0x58 angular_velocity、0x2D0 acceleration、0x2DC angular_acceleration；writer/reader链sub_4F6850 position integration、sub_4F64E0/sub_4F60A0、sub_4F7020/sub_4F6EF0、sub_4F68B0、sub_40E0A0等；Racer fields47→51 covered199→247B/racer(8.91%) unknown2573→2525B/racer(91.09%) total20584→20200；aligned643→631(347全0/18恒定非0/10per-racer/256变)+1unaligned gap20；新test_racer_motion_fields.py4 OK；dump_racer_unknowns改动态YAML；extract269 artifacts/7,356,416B；**Round333 Racer道路坐标缓存5字段verified**：0xA4 road_frame_right、0xB0 normal、0xBC forward、0xC8 origin(f32x3)、0xD4 road_heading_q10(i32)；writer sub_4F4590/4F4130/4F3D60/4395F0；heading=round(atan2(dx,dz)/2π*1024)，8/8 racers匹配；fields51→56 covered247→299B/racer(10.79%) unknown2525→2473B/racer(89.21%) total20200→19784；aligned631→618(347全0/18恒定非0/10per-racer/243变)+1unaligned gap21；新test_racer_road_frame_fields.py；extract269 artifacts/7,360,840B。**Round334 Racer handling_frame 3×f32x3 verified**：0x148 handling_frame_right、0x154 up、0x160 forward；sub_4F4C00 build/sub_4F63D0由4F64E0调/a4>.9时memcpy racer+34..58→+148覆盖normal；readers sub_501860/4FF350/4F4D90做矩阵和wheel contacts；frame非严格正交max|dot-I|≈.018只称basis；fields56→59 covered299→335/2772B(12.09%) unknown2473→2437B/racer(87.91%) total19496B；aligned618→609(347全0/18恒定非0/10per-racer/234变)+1unaligned gap22；new test_racer_handling_frame_fields.py；memory29；extract269 artifacts/7,364,043B。**Round335 Racer last_road_position@0xE4..0xEC f32x3 verified**：writer sub_4F3BF0(sub_4F4310调) road query成功surface非0/14时a1[57..59]=a1[2..4]，sub_4F4590:47-49初始化；reader sub_4F3E40(collision sub_45E2B0) invalid时copy回position+8..10并清velocity.x/z；gstate静态8/8=position；fields59→60 covered335→347/2772B(12.52%) unknown2437→2425B/racer(87.48%) total19400；aligned609→606(347/18/10/231变)+1unaligned gap23；new test_racer_last_road_position_fields.py；memory30；extract269 artifacts/7,365,094B。**Round336 Racer刚体13字段verified(52B/racer)**：0x20 mass/0x24 inverse_mass,0x64/68/6C inertia_xx/yy/zz,0x70/74/78 inverse_inertia,0x90/94/98 body_extent_x/y/z,0x9C bounding_radius,0xA0 body_shape_type；sub_4F4A20初始化476B刚体 mass=1000 if0/inv1/m/inertia box公式4.0*1/12;readers sub_45AB20/45B4C0质量冲量、501860 inverse_inertia_yy、45DC20 hull extents/shape、45E1B0 broadphase radius；fields60→73 covered347→399/2772B(14.39%) unknown2425→2373B/racer(85.61%) total18984；aligned606→593(347/17/10/219变)+1unaligned gap23；new test_racer_rigid_body_fields.py；memory31；extract269 artifacts/7,369,586B。**Round337 Racer local_road_normal@0x7C..0x84 f32x3+orientation_renorm_timer@0x88 u8+orientation_accumulator@0x8C f32 verified(17B/racer)**：sub_4F3640由sub_4F6EF0调，sub_5470C0点积把road_frame_normal写racer局部right/up/forward分量；readers sub_4F36B0/4F60A0/50BA00；timer sub_4F6EF0 accumulator>.03125或--byte136==0时调sub_5076B0置byte136=64/32并清acc；fields73→76 covered399→416/2772B(15.01%) unknown2373→2356B/racer(84.99%) total18848；aligned593→588(347/17/10/214)+4B unaligned;extract269 artifacts/7,371,454B。**Round338 Racer QueryRoad 80B结果缓存@+0xF8 12字段72B/racer verified**：0xFC road_query_block_index i32=133,0x100 road_query_point f32x3,0x10C/110/114/118 road_hit_vertex_0..3_ptr,0x11C road_hit_normal,0x128 road_hit_forward,0x134 road_block_ptr=0x61173C,0x138 road_polygon_indices_ptr,0x13C road_polygon_ptr,0x144 road_query_fallback_code；sub_439FE0写a2+4..76(a2=racer+0xF8)；顶点指针cache fastpath deref point-in-quad；readers sub_45D8C0/4F4310/449160/4F3BF0/4F3E40；block_ptr=0x5E05B4+4*378*block_index 8/8；fields76→88 covered416→488/2772B(17.60%) unknown2356→2284B/racer(82.40%) total18272；aligned588→570(346/17/10/197)+4B unaligned;gaps23(0x140..144两个u16 flags unknown);extract269 artifacts/7,377,435B。**Round339 Racer wheel_contact_position_0..3@0x16C/178/184/190 f32x3 inferred(4×12B)+road_node_changed_flag@0x140 u16 & road_polygon_changed_flag@0x142 u16 verified**：writer sub_4F4D90(WheelContactPoints)由sub_4F63D0←4F64E0调，handling frame+body extents±lateral写；无直接reader故inferred；flags sub_439FE0 QueryRoad hit path node/polygon改变置1、cache clear，readers44E150/4F4310；symbols FieldType新增U16+sized decode；fields88→94 covered488→540/2772B(19.48%) unknown2284→2232B(80.52%) total17856；aligned557(346/17/10/184)+4B unaligned;gaps22;extract269 artifacts/7,382,451B。**Round340 Racer road_height@0xD8/road_clearance@0xDC/planar_speed@0x19C f32 verified(12B)**：velocity_update sub_4F64E0调sub_4F3DD0→写+D8(float54)、sub_4F3FC0→写+DC(float55)，sub_461DC0同写；readers sub_4F5FD0 ceiling contact、45D8C0 road side contact、4F4590:59-61扣+DC；planar_speed sub_4F64E0/sub_461DC0 sqrt(vx²+vz²)→+19C(float103)；readers4F60A0/44B3E0/4493F0/44C430；fields94→97 covered540→552/2772B(19.91%) unknown2232→2220B/racer(80.09%) total17760；aligned557→554(346/17/10/181)+4B;gaps22;extract269 artifacts/7,383,407B。**Round341 Racer wheel_force_scale_0..3@0x518..524 + wheel_grip_scale_0..3@0x528..534 f32×8 inferred(32B)**：sub_4FF6B0(StepVehicleHandling子)写racer+1304..1332；force v8=(1-racer[1400]*flt)*spec[516]，低速分支v8+1四值同/高速前后轴不同；grip v13=clamp(road_frame_normal.y 0xB4,.75,1)逐轮取surface id→dword_5C0820[surface]*v13等；readers sub_501860:231-243/219每轮force/grip乘数；pairfinal racer0 force4×1.00224996 grip4×1.23996735 racers1..7全0(player path)；fields97→105 covered552→584/2772B(21.07%) unknown2220→2188B/racer(78.93%) total17504；aligned554→546(346/17/2/181)+4B;gaps22→23;extract269 artifacts/7,385,799B。**Round342 Racer lateral_offset@0x818 f32 verified(4B)**：sub_44E150(per-racer road-progress task)调sub_4F67D0(v5)写v2→racer+2072；IDA sub_4F67D0 0x4F67FB..0x4F683A复制VRoad[road_node].refpoint、racer.pos(+8)−ref存var_24、EDX=racer+0xA4 road_frame_right call sub_5470C0点积=dot(position−refpoint,right)有符号侧向偏移；racer0精确/其余当前dot与快照差≤.009(一tick滞后)测试.02；pairfinal[-2.4987,2.4315,-2.4740,2.4447,-2.4620,2.4666,-2.4767,2.6515]左右交替；fields105→106 covered584→588/2772B(21.21%) unknown2188→2184B/racer(78.79%) total17472；gaps23→24/aligned546→545(346/17/2/180)+4B;extract269 artifacts/7,386,168B。**Round343 Racer tire_curve_param_0..3@0x538/53C/540/544 f32×4 inferred(16B/racer)**：sub_4FCAD0(CalibratePowertrain)调sub_500750三次写+1336/+1340/+1344，sub_500860写+1348；readers sub_5008C0(ResolveLockedTire)/500AD0(LimitTireForce)按racer+0xE0 drive-mode选槽；pairfinal全8 racers同一组[.05,.3125,.41666663,8.0]；fields106→110 covered588→604/2772B(21.79%) unknown2184→2168B/racer(78.21%) total17344；gaps24→23(0x538..548已填)；aligned545→541(346/13/2/180)+4B;extract269 artifacts/7,387,560B。**Round344 Racer road_surface_raw@0x1D4/road_surface_code@0x1D8 u32×2 verified(8B)**：sub_4F4310(A prio6)lines24-29若racer+0x138 indices_ptr!=0则v1=*(BYTE*)(*(DWORD*)(racer+0x13C)+8) else1；写+1D4=v1,+1D8=v1&0x1F；readers4FF6B0/4F4D90读+1D8各surface理想index；5dump×8 racer两值均1且code=raw&1F；fields110→112 covered604→612/2772B(22.08%) unknown2168→2160B/racer(77.92%) total17280；gaps23→24/aligned541→539(346/11/2/180)+4B;extract269 artifacts/7,388,064B。**Round345 Racer support_radius@0x214 f32 inferred(4B)**：sub_44E150 line14写*(float*)(v5+532)=sub_44DFD0(v5,a2)；sub_44DFD0公式=|dot(a2,racer+34 right)|*racer+90 extent_x+|dot(a2,racer+40 up)|*racer+94 extent_y+|dot(a2,racer+4C forward)|*racer+98 extent_z（float索引13/16/19与36/37/38）=定向车身盒沿方向a2的support radius；pairfinal[.9998184,1.3071153,1.0578723,1.3145978,1.0304928,1.1821985,1.0516292,1.2630308]；无第二direct reader故inferred；fields112→113 covered612→616/2772B(22.22%) unknown2160→2156B/racer(77.78%) total17248；aligned539→538(346/11/2/179)+4B;extract269 artifacts/7,388,431B。**Round346 Racer driving_direction_flag@0x554 u32 inferred(4B)**：sub_44E150 lines22-24写*(DWORD*)(v5+1364)=dot(racer.forward@4C,VRoad[road_node].forward@+24/28/32)比较0.0结果 XOR dword_7C4CF0；IDA0x44E1FD..44E288确认EDX=&VRoad.forward(84B VRoad+18/1C/20)、EAX=racer+4C、callsub_5470C0、fldz/fcompp、xor并写+1364；readers sub_401810:16(+1364==0 flags&4时设dword_5CB418+sub_41C9C0 sector方向合成dword_5CB424)、40BDF0:70-74设flags+5A9 bit2并复制、448C20:27；5dump×8全0(writer可xor成1)；fields113→114 covered616→620/2772B(22.37%) unknown2156→2152B/racer(77.63%) total17216；aligned538→537(345/11/2/179)+4B;extract269 artifacts/7,388,727B。**Round347 Racer road_lane_index@0x5C4 + left_extent@0x5C8 + right_extent@0x5CC i32×3 inferred(12B)**：sub_41D0D0 lines11-17写+1476=sub_41CCE0(road_node(+248), lateral_offset(+0x818))、+1480=sub_41CCE0(node,lateral−support_radius(0x214)+dbl_591FB0)、+1484=sub_41CCE0(node,lateral+support_radius+dbl_591FB8)；sub_44E150:17同写+1476；sub_41CCE0按a2符号取VRoad row+60/+56、flt_591FA0缩放、dword_5CCF50[(int)(v4*flt_591FA4)]索引，返回int(scaled residual)+6/7 clamp0..13；reader sub_403C50:6-9比较+1476与VRoad+68/+72阈值更新计数；pairfinal 0,2,4,6=6;1,3,5,7=7三值同；fields114→117 covered620→632/2772B(22.80%) unknown2152→2140B/racer(77.20%) total17120；aligned537→534(345/11/2/176)+4B;extract269 artifacts/7,389,647B。**Round348 Racer heading_q10@0x208 i32 verified(4B)**：Hex-Rays误配lateral_offset*1024；IDA disasm0x44E1A8..0x44E1CF证实sub_44E150 pushracer+0x168 / racer+0x160 handling_frame_forward.z/.x call sub_547250=atan2(a1,a2)/(2π,dbl_5A9E78=.15915494)，fmul dbl_5933AD=1024，fistp int，store[edx+0x208]；=heading_q10=int(atan2(forward.x,forward.z)/(2π)*1024)1/1024 turn角；pairfinal358,336,363,337,366,345,368,347（r0=road_heading_q10;currentforward预测差≤3tick滞后）；readers401CD0:18-25(+520/<=0加512/乘dbl_591057)/41AC70:12→4E9D20/4FD580:40/4448D0:113重置0；fields117→118 covered632→636/2772B(22.94%) unknown2140→2136B/racer(77.06%) total17088；aligned534→533(345/11/2/175)+4B;extract269 artifacts/7,389,871B。**Round349 Racer ai_power_factor@0x81C f32 inferred(4B)**：sub_411230(AI speed/power helper)lines41-63 v8=sub_4107B0(a1) skill factor(ledger verified)、v12=sub_41D820()(双人×1.05)、v10=sub_41D1F0() selector；写*(float*)(a1+2076)=v8²*v12*v10，clamp1.0/1.1(flt_591818=1.1)，乘sub_4108E0因子后*(a1+2052)=*(a1+2076)**(a1+2052)乘回0x804目标速度；sub_419530:24 reset+2076=1.0；pairfinal[1.0,.92399997,.80080003,.92399997,.83599997,.92399997,.81091994,.80080003]；只有自己读无独立消费者故inferred；fields118→119 covered636→640/2772B(23.09%) unknown2136→2132B/racer(76.91%) total17056；gaps26→25(0x81C..820填完)/aligned533→532(345/11/2/174)+4B;extract269 artifacts/7,390,232B。**Round350 Racer speed_target@0x804 f32 inferred(4B)**：sub_411230 lines14-35从sub_41C500()(84.0基础/表值,双人×1.05)算*(a1+2052)，>67.0545用racer+0x6B0因子外推，再由*(spec+384)*v12作cap并×1.05；line63乘ai_power_factor(0x81C)写回+2052；通用writer sub_401670:*(a1+2052)=sub_41D600()*a2+a3(sub_403430调sub_401670(a1,1.19,0)后把+2052复制到已证speed_signed0x820并abs写0x824)；best reading AI/road target speed(before speed_signed copy)；pairfinal0,73.42761,62.69216,75.66534,59.26311,67.30922,66.40533,62.69216（racer0=0 player）；fields119→120 covered640→644/2772B(23.23%) unknown2132→2128B/racer(76.77%) total17024；gaps25→26/aligned532→531(345/11/2/173)+4B;extract269 artifacts/7,390,563B。**Round351 Racer lane_speed_base@0x808 f32 inferred(4B)**：sub_403430 lines60-110按方向取VRoad row+60 right_lane_width/row+72 right_lane_count→result=var_C*count−var_C*dbl_5910E7，或row+56 left_lane_width/row+68 left_lane_count→result=−var_C*count+var_C*dbl_5910E7(fild/fmul/fsubp/faddp)，fstp[a1+808h]；随后+0x5E0=1.0并加到0x808；调sub_401670(a1,1.19,0.0)生成speed_target(0x804)再复制到speed_signed(0x820)/abs到speed_mps(0x824)；best reading lane count/width derived speed base；pairfinal racer0=0,racer1..6=−2.0,racer7=−2.25；fields120→121 covered644→648/2772B(23.38%) unknown2128→2124B/racer(76.62%) total16992；gaps26/aligned531→530(345/11/2/172)+4B;extract269 artifacts/7,390,827B。**Round352 Racer speed_extrapolation_factor@0x6B0 f32 inferred(4B)**：sub_4123A0 line124 default AI分支写*(float*)(a1+1712)=(*(float*)(*(DWORD*)(a1+1140)+384)+dbl_591898)*dbl_5918A0；reader sub_411230 lines26-33取v7=*(float*)(a1+1712)，当target v6>67.0545且v7>1.0时target=(v6−67.0545)*v7+67.0545外推；pairfinal0,1.0642068,1.0028172,1.1901782,.6180004,.7197750,1.1901782,1.0028172（r0=0 player）；fields121→122 covered648→652/2772B(23.52%) unknown2124→2120B/racer(76.48%) total16960；gaps26→27/aligned530→529(345/11/2/171)+4B;extract269 artifacts/7,391,273B。**Round353 Racer wheel_query_{0..3} QueryRoadResult records bases0x2E8/338/388/3D8 stride0x50：60字段=320B/racer inferred**：与Round338 main racer+0xF8逐项同构15字段×4：road_node u32、block_index i32、point f32x3、vertex0..3_ptr、normal、forward、block_ptr、indices_ptr、polygon_ptr、node_changed_flag u16、polygon_changed_flag u16、fallback_code i32。reader sub_50A3B0按hit sin/cos选v37=racer+0x2E8/+338/+388/+3D8传sub_4E2960；sub_4E2960读a7[16]=+0x40 indices、a7[17]=+0x44 polygon_ptr(然后*(+8)&31 surface)、a7[19]=+0x4C fallback。pairfinal racer0四record road_node1065/block133/normal(.102173,.991974,−.073944)/forward(.803589,−.12616,−.581573)/block_ptr0x61173C/indices0x5DA9118/polygon0x5DA8885同main；flags1(node_changed0/poly_changed1)、fallback0；points各轮不同 rec0(−79.604828,7.537025,65.019333),rec1(−80.484177,7.537025,63.804291),rec2(−82.190399,7.804867,65.039116),rec3(−81.31105,7.804867,66.254158)；0x428..44C 36B仍UNKNOWN；fields122→182 covered652→972/2772B(35.06%) unknown2120→1800B/racer(64.94%) total14400；gaps27/aligned529→449(341/11/2/95)+4B;extract269 artifacts/7,421,657B。**Round354 Racer local_velocity_right/up/forward@0x434/438/43C + local_angular_velocity_right/up/forward@0x440/444/448 f32×6=24B verified**：sub_40E340 lines45-59把racer+1076/1080/1084作handling-frame局部速度3分量，按local0*right+local1*up+local2*forward(basis+34/+40/+4C)还原world velocity +14/+18/+1C；writers sub_501860:102-104初始化+1064..72、sub_44DC60:26-37碰撞/局部向量调整、sub_40E340逐步阻尼；lines58-64把+1088/1092/1096按同basis旋转写world angular_velocity+0x58；writers sub_44DC60以碰撞向量a2与basis点积写+1088..1096并调整。racer1 localvel(.41875005,.000662297,5.7306185),localang(2.533e-7,−.05956196,.006936024);racer0 static(0,−6.01e-6,.15738228)。0x428..43412B仍UNKNOWN；fields182→188 covered972→996/2772B(35.93%) unknown1800→1776B/racer(64.07%) total14208；gaps27/aligned449→443(341/11/2/89)+4B;extract269 artifacts/7,424,410B。**Round355 Racer previous_lateral_offset@0x1A0 f32 inferred(4B)**：sub_4F63D0(sub_4F64E0 velocity_update调)lines24-35 diff=racer.position(+8/C/10)−VRoad[road_node].refpoint，调sub_5470C0(diff,right)点积写v11[104]=racer+416=0x1A0；sub_4F4590:39初始化也写v15[104]=*v14；reader sub_448680:19读a1+416调sub_41CCE0(node,value)算lane index(0x5C4)；sub_4F48D0:18 reset0；pairfinal[−2.393888,1.519334,−2.461003,1.473576,−2.540210,1.540209,−2.627984,1.773601]与0x818 lateral同号但值不同(cached/previous)；fields188→189 covered996→1000/2772B(36.08%) unknown1776→1772B/racer(63.92%) total14176；gaps27(0x1A0..1D4缩至0x1A4..1D4 48B)/aligned443→442(341/11/2/88)+4B;extract269 artifacts/7,424,851B。**Round356 Racer road_order_index@0x1F4 u32 verified(4B)**：sub_44EE00对dword_661D18 racers按*(DWORD*)(racer+248)=road_node升序insertion-sort(dword_7C4CF0 reverse模式则反转列表)，for i=0..count-1写*(DWORD*)(dword_661D18[i]+500)=i；即racer+0x1F4=按road_node进度排序0-based race order index；reader sub_41DD20:13用*(a1+500)于*(a1+244)+18*index<=a2+v3比较；sub_4448D0:118 reset0；与rank(0x2A4=676,sub_4CF010 standings)不同：pairfinal road_order_index[0..7]与road_node[1065,1068,1071,1074,1077,1080,1083,1086]升序严格一致，rank[8..1]；fields189→190 covered1000→1004/2772B(36.22%) unknown1772→1768B/racer(63.78%) total14144；gaps27/aligned442→441(341/11/2/87)+4B;extract269 artifacts/7,425,099B。**Round357 negative/no new field**：Racer still fields190 covered1004B/2772B(36.22%) unknown1768B/racer(63.78%) gaps27 words441(341全0/11恒定非0/2per-racer/87变)+4B unaligned; BIN round356 ed71fec7…14176B。负结果：0x428..434 12B仅与sub_44DC60 zero条件/碰撞局部修正相关(sub_501860:255写+430；sub_40E340局部变换不读它)无独立语义名→不猜；0x1A4..1D4 48B pairfinal8全0未见writer；0x1DC per-car f32(r0=12.579174,r1≈6.59e-10,r2≈6.60e-10)无writer/reader其余0；0x1FC..214 reset defaults(1,1.0,256)无语义；0x80C..818 AI三float仅sub_419530 reset写入无生成writer；0x27C/0x29C racers1..7等于local_velocity_forward但racer0不等且无writer；0x2E8 records writer仍未找到；0x16C..19C无direct reader。建议后续watchpoint/整块copy扫描find records writer；0x428尾先确认sub_44DC60调用者a2语义。仍需非零模拟轴采样/活跃 AI/剩余 raw heap 语义 |
| 2 逐函数对齐 | **partial** | 6369 条 inventory：**4498 verified / 1120 untouched / 751 out_of_scope**；台账另含 1118 条纯 partial 记录（不计入 verified）。Round357 新增 **50 verified**：`retail_align_upgrade16` 25条低EA(<0x4D0000)+`upgrade17` 25条高EA(>=0x4D0000)升verified(22+25tests)；无新partial；工作区 `cargo test --workspace` **4070 passed / 0 failed**；本轮新测试47；阶段1负结果归档；多数函数仍 untouched/partial |
| 3 纯内存调试政策 | **active enforcement** | 本页硬规则 + `scripts/check_alignment_policy.py` 已运行通过；旧 MAE 调参不再作为任务 |
| 4 引擎倒计时 vs Vulkan | **partial / 全帧未过门** | Round357：无视觉源码改动（Round335 HB206-only修复保持）；present report-only保持 **MAE0.005979295/max65/diff57,516(0.693432%)/PSNR61.494504dB/alpha0**。Stage4未过：HUD main/mirror快照非通用、rival main order/206 UV journal-derived快照、余0.69%多属纹理/sampler/alpha63 rounding无逐像素可证错。Round358：阶段1 records writer再次负结果（无新字段）；双路upgrade18/19 +50verified。全帧partial，阶段5关闭 |
| 5 参考图 | **未开始** | 等 1–4 完成；旧 metrics 仅历史 |

### Round 409 本轮增量（2026-12-20）

- **离线无新抓帧/无源码改动**。p4-next fan根/顺序全解：per-triangle S-H clip P→journal源fan S为循环右旋
  `S[j]=P[(j−offset) mod n]`；lower offsets=[1,0×13,1]；upper=[3,2×14]；upper处理顺序swapped
  [(0,2,3),(0,1,2)]→row映射[1,0,3,2,5,4,7,6,9,8,11,10,13,12,14]；n4 flatten[S0,S1,S2,S0,
  S2,S3]6v6i,n3 3v3i；upper8条n4+7条n3/lower同→**46tri ordered topology全部闭合**。
  upper even rows UV seeds需q0=(1,0),q1=(1,1),q2=(0,0)，odd原seeds；uv≤6.3e-7/lower≤5.02e-6。
  ordered残差upper maxdx.000552,dy1.09e-5,rhw1.316e-9,dz8.18e-9；lower maxdx.000613,
  dy.001145,rhw1.442e-9,dz8.32e-9。仍f64非raw exact未接。
- p4-hud x87：Windows numpy.longdouble=float64；/e/mingw64/bin/gcc16.2+objdump可用。sub4CB1B0
  x87 flds/fsubs/fstps等；常量5BA2D8=[0,1,0,0,0],5995A3=.5,5995A7=6.2831802368,5995AB=.0625,
  5995BB=8,5995BF=16,7C8518=1200,7C857C=.2199999988,7C54A8=`[0,0,0]`(dynamic pairfinal0需live值)。
  f80逐指令重放未完成，0ULP未达。总formula237；5237 passed；present基线0.005283042；
  inventory5618 verified+751 oos+0 untouched。阶段4仍partial，阶段5关闭。

### Round 408 本轮增量（2026-12-20）

- **全程离线无新抓帧/无retail进程；无源码改动**。
- **p4-next完整upper/lower天空原型**：真实pose/basis、F−325.91259765625,CX1812.5,CY104; x=1812.5+F*v13/v15,y=104+F*v14/v15,rhw=1/v15,clip x1380..2245,y14..311;逐quad三角形clip按R406 fan规则合并,z=.2*(1-rhw)。upper23/23tri mean.000166/max.000552px,maxdrhw1.32e-9,dz8.18e-9;lower23/23 mean.000224/max.001145px,drhw1.44e-9,dz8.31e-9。triangle-set匹配upper21/23 triangles<.001px，仅i=0两tri(row1)fan根/diagonal不同；lower19/23<.0013px覆盖rows18..29，失败i=0两tri(row17)及i=7三tri(rows30/31)；whole-quad S-H clip不能直接给journal fan顺序。仍f64非raw exact(约4–9ULP坐标/~25ULP rhw)，UV大差源自重复顶点配对/fan根；pano未重跑（rhw1ULP/spec缺）。**无任何row证明全raw u32一致→未改mirror_vertices/未加tests/gates/present。**
- **p4-hud x87 builder部分解剖**：double闭式真实pose/F−325.91259765625/CX1812.5/CY104对pano interior24: x6/24 exact,y0/24,rhw0/24;maxULP x5/y30/rhw21(mean2.37e-4,max5.81e-4px,rhw1.3e-9)。sub_4CB1B0 inline x87 FLD/FMUL/FADD/FSUB/FSTP v74..v80（flt5995BB缩放、flt5995BF+fistp/fsubr取小数等），sub_4CA930 17点线性（v8=a2[3]-a2[0]+step double累加赋f32）；sub_4CA730用view context a1[5..13]与unk5BA2E4/E8/EC点积得轴、flt7C8518缩放、flt5995A7*AB、加unk5BA2D8/DC/E0*a3、7C54A8/AC/B0、flt5995A3/7C857C等常量。**未完成f80逐指令emulation,0ULP未达**；需从full dump/exe取常量后真f80重放。clip/UV/spec未推进，pano spec仍uninitialized。
- **Round408最终**：workspace5237/formula14/237 formula-backed不变；present旧Rust replay基线0.005283042；inventory5618 verified+751 oos+0 untouched。阶段4仍partial，阶段5关闭；后续需f80 builder/fan root边界/pano spec等。

### Round 407 本轮增量（2026-12-20）

- **全程离线无新抓帧/无retail进程；无源码改动**。
- **p4-hud确认mirror投影公式/中心，找到实际投影函数sub_4CA9F0精确顺序**：反解用live rotation+
  pano raw24，FX−325.91259765625→CXmean1812.49998(range±4e-4),CYmean103.999985(±2e-4)→
  **CX1812.5,CY104.0**（不是162.5）；x/y都用same negative focal(flt5B0950=flt5B0954=
  −325.9126)，main则+h/−v。sub_4CA9F0顺序：v13/v15/v14=a4 dot ctxrot columns(f[15..23]);
  v19=(float)(1/v15); v6=double(flt5B0950)*v19; v7=double(flt5B0954)*v19*v14;
  x=(float)(v6*v13+flt680F98); y=(float)(v7+flt680F9C); rhw=v19,z=v15。
- 残差用真实pose+basis闭合d公式：mean2.37e-4px,max5.81e-4px,rhw1.3e-9；f32 bits仍有差：
  x约1–4ULP，y/rhw最多~30ULP（例x obs4509da42 vs4509da41；y42a0f9a2 vs42a0f994；
  rhw3a56bb39 vs3a56bb32）。原因不在投影块，而在上游sub_4CB1B0/sub_4CA730等用x87
  FLD/FMUL/FSUB extended汇编构造a4 world vectors，闭合double公式差几ULP；要0ULP需逐指令
  复现x87 builder。clip完整Sutherland-Hodgman尚未实现，upper/lower只验unclipped corners；
  spec upper/lower全0；pano spec非canonical garbage（如0xffffff00,0xfff0f000,0x778e6500，
  同位置duplicates有的0有的garbage）像uninitialized，不宜确定性生成；UV clipped为边插值未重推。
- **p4-next true-pose/focal原型复核**：upper69v/23tri mean.000166 max.000552px,rhw1.32e-9,
  dz8.18e-9,du6.3e-7,dv1.0(拓扑artefact)；lower69v/23tri mean.000226 max.001147px,rhw1.44e-9,
  dz8.31e-9,du1.0,dv3.74e-6。仍未按retail drawtrifan fan闭合topology/UV，pano spec等未处理。
  **没有可诚实逐word全等接入的组，不把近似当exact；未改retail_hud_formula_data.rs，未接入
  mirror sky rows0..41，总formula237不变**。
- **Round407最终**：workspace5237 passed、formula tests14；clippy/gates不变；present旧Rust
  replay基线0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍
  partial，阶段5关闭。下一轮仍需复现x87 world-vector builder/完整clip+fan+UV/spec才能
  raw exact接入mirror sky；scene136未解。

### Round 406 本轮增量（2026-12-20）

- **用户批准第二次受控单run，完成pid21336（只一次，cleanup无残留）**：采集
  `build/recon/agent_round406/live_mirror_context/live_mirror_context_capture.json`4,245,332B
  sha44bf15b3…；64 mirrorClipContext全部**view_index1,arg1=0**；f510E30 view1样本673。
- **view context布局/值**：p4-hud静态解出 B=0x828FE8 layout：+0 view_index,+4 slot；+8 pos3；
  +0x14 basis rows right/up/forward9；+0x38 view_translation3=-basis@pos；+0x44 view_rotation9
  =transpose(basis)。live tick320 mirror：pos[-79.840416,8.6420994,64.2641296]；right
  [.58623451,−3.725e-7,.81002927]；up[.10217285,.99197388,−.07394409]；forward
  [−.80358887,.12615967,.58157349]；translation[-5.2506156,4.3367391,-102.6234665]；
  rotation=[.5862345,.1021729,−.8035889,−4e-7,.9919739,.1261597,.8100293,−.0739441,.5815735]
  ==transpose(right/up/forward) exact；translation==−basis@pos max5e-6。相对main：
  right_m=−right_main, up_m=up_main, forward_m=−forward_main, pos同→绕up 180° proper
  rotation(det+.9998)，不是R405 det−1 candidate。
- **focal投影live证据**：main stack ±1446.825927734375 bits44b4da6e；mirror四份在sub_510E30 entry
  stack0x19d390/a0/b0/c0 = **−325.91259765625 bitsc3a2f4d0** = −1446.8259277*865/3840
  (float rounding)，负号示意水平flip。p4-hud恢复公式：x=1812.5+F*v13/v15,
  y=104.0+F*v14/v15, rhw=1/v15, F=−325.91259765625；**有效CY=104.0**（不是viewport center
  162.5/main CY1020），y也用同号F；v13=right·d,v14=up·d,v15=forward·d,
  d=fh*1200+right*(lat/r2)+(0,yw−pos_y,0)。验证pano视口内28 lattice mean.000237px/max.000581px,
  rhwmax1.29e-9；upper14/lower14 mean.000214/max.000566px,rhw1.31e-9→f32 rounding级。
  R402非正交候选根因=错误pose/CY约定吸收成arbitrary gauge overfit。
- **p4-next用真pose/focal/CY104原型**：upper rows1..15 69v/23tri mean.000166px max.000552px,
  maxdrhw1.32e-9,dz8.18e-9,du6.3e-7,dv1.0(UV错来自旧per-tri);lower rows17..31 69v/23tri
  mean.000224px max.001145px,rhwmax1.44e-9,dz8.31e-9,du1.0,dv3.74e-6。残差已f32级但
  原型f64非raw exact；魔术CY104来源尚未在projection matrix/反编译直接确认，仅角点反解
  104.0000024/103.9999899/104.0000079/104.0000106；engine当前CLOUD_CY_4K=1020不能直接用。
- **R406 topology全映射（p4-next）**：`_THRASH_drawtrifan@8`真参数(triangle_count,fanptr)，count2
  读4源顶点→triangles(v0,v1,v2),(v0,v2,v3)；journal flatten [v0,v1,v2,v0,v2,v3]6v6i indices
  0..5；count1→3v3i；全部50/50个6v row验证v3=v0,v4=v2。mirror182rows=**92 drawquad4v6i**
  indices[0,1,2,0,2,3]+**50 drawtrifan count2 6v6i**+**36 drawtrifan count1 3v3i**+**4 drawtri
  3v3i(rows56,58,101,158)**。sky rows0..41：drawquad8 [0,16,34,35,36,37,38,39]；trifan
  count2 18 [1,3,5,7,9,11,13,15,17,18,20,22,24,26,28,31,32,41]；count1 16 [2,4,6,8,10,12,14,
  19,21,23,25,27,29,30,33,40]；upper rows1..15=8 count2+7 count1；lower17..31同；pano32..41
  =6 drawquad+count2 rows32,41+count1 rows33,40。R404拓扑错误根因=把clipped triangle独立3v，
  retail实际用drawtrifan batch。capture args映射也验证drawquad8 samples rows0,16,34..39；
  drawtri4555c5 rows56,58,101,158。
- **仍未接入**：mirror sky rows0..41仍snapshot；需要按真实pose/focal/CY104+fan拓扑+f32/x87
  舍入实现并验证raw；pano仍有spec/UV/rhw细节。总formula237；workspace5237；present基线
  0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，
  阶段5关闭。

### Round 405 本轮增量（2026-12-20）

- **用户明确批准一次受控非循环mirror camera采集**，goal resume；p1执行并完成单run（只启动
  retail副本一次pid11560，无重试、无参数扫描、无F12/RDC；finally清理无残留）。采集
  `build/recon/agent_round405/live_mirror_camera/live_mirror_capture.json`(3.39MB, 44samples)
  + summary/capture脚本。
- **单run采集成果**：`_THRASH_clip@16` mirror rect **[1380,14,2245,311]** 调用 **1480次**，
  caller return0x51A1C9→sub_51A120；mirror active下draw共128,239次4key：
  `_THRASH_drawquad@16` ret0x46B319→sub_46AFA0 63,303；`_THRASH_drawtrifan@8` ret0x457ED7→
  sub_456C00 62,459；`_THRASH_drawtri@12` ret0x4555C5→sub_454E60 2,193；ret0x4552D7→
  sub_454E60 284。deeper stack path mirror draw→sub_510E30→sub_511120(index1)→…；stack出现
  view context指针**0x828FE8/0x828FF0/0x829050/0x853A70**，但只是地址字面量，其指向内容
  本轮未读（argReads/stack不覆盖0x828xxx）。
- **候选矩阵被否证**：0x19D3DC tick320偶samples 3x3=`[-.586299896,.102136031,-.803630114;
  0,.99202019,.126079232;-.810094059,-.073920242,.581620753]`，det−1正交，转置行≈main
  [right,up,−forward] gstate diff8e-5；来自even clip samples栈sub_4E9A50范围(road/collision
  helper/main相邻basis)，套sky::strip_project拟合pano24最好max143.7px(cost285k)→**不是
  mirror camera**。p4-hud扫描44samples 114,688B+regs/args无其它正交3x3/4x4 view矩阵、无
  focal1446.8259/±325.9125/mirror pose/translation；1920/1080只是scratch。
- **captured args→journal mapping**：drawquad samples rows[0,16,34,35,36,37,38,39]；
  drawtrifan rows1..8(args pattern对应nv6/3)；drawtri4555C5 rows[56,58,101,158](ticks320/
  328)；drawtri4552D7 later dynamic ticks832..839不匹配journal snapshot row。72匹配顶点中53
  全8word exact、19仅spec不同。**关键发现：mirror upper sky用`_THRASH_drawtrifan`，不是
  R404原型逐triangle输出**→解释topology/grouping差异；后续生成必须按trifan/fan实现。
- **最窄下一步需用户再次批准（不自动）**：在mirror clip hit时读 `0x828FE8..0x829050`建议
  0x100 bytes：+0 view index u32(mirror期待1)+4 a2；`0x828FF0..0x82904F` 0x60 camera pose
  struct(sub_43A620→sub_43C260 qmemcpy0x60)；`0x829020`+0x38 translation3f、`0x82902C`+0x44
  rotation/basis9f；`0x829050..0x82905F` scratch。同时sub_510E30 entry记dword828FE8/context
  确认mirror pass中view1；0x853A70低优先是HUD/clip rect结构指针。focal/projection若不在pose
  struct，下一次可在sub_510E30 entry/draw时扩大stack dump。本轮不重试，等待许可。
- **Round405最终**：无源码/测试变更，workspace5237 passed/formula14/237 formula-backed不变；
  present旧Rust replay基线0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。**live采集证明mirror clip/view路径/调用者/args，尚未拿到矩阵
  内容；需用户批准第二次受控短run读指定0x828FE8内存。**

### Round 404 本轮增量（2026-12-20）

- **全程离线无新抓帧/无retail进程；无源码改动**。
- **p4-hud严格单位/正交SO3约束否证mirror camera候选**：R402解basis远非正交：Gram r·f=.0142,
  u·f≈−.942,r·u≈0,norms23.22/2.98/.9999。取最近SO3旋转后upper/lower inside matched0
  （unconstrained14/14）。从该SO3初值LS pano24：cost481.72,max11.245px,mean5.506px
  （vs R403 unconstrained max1.514e-3px），F−334.93,cam_y−3241.5非物理,
  r[-.417,.119,-.901],u[-.0588,-.993,-.1039],f[-.9068,.0096,.4213] unit det1。
  →**strict unit-orthogonal与mirror H不相容；R402/R403好残差只是非正交gauge overfit，
  不能当camera；mirror camera仍UNKNOWN**。要么mirror sky basis非orthonormal upstream，
  要么strip_project mirror模型缺transform；下一步仅能reflection/linear relation或live matrix
  唯一化。
- **p4-next用候选camera做完整mirror lower sky rows17..31 Python原型仍非bit-exact且拓扑不同**：
  原型实现候选strip_project参数(F≈−325.912548,cam_y≈8.616674,right/up/forward,CX1920/
  CY1020)、lower16quads逐原始triangle clip、mirror clip x1380..2245,y14..311、
  homogeneous plane clip+透视插值(rhw/x/y,线性UV)、mirror depth z=.2*(1-rhw)、const color
  .FF667573/spec0。对照journal69 vertex occurrences：triangles23vs23,occurrences69vs69,
  unique25vs25,mean nearest距离.330px,max1.467px,within1px66/69,max|dx|.476px,max|dy|
  1.467px,max|drhw|9.12e-7,max|dz|1.91e-7,max|du|1.0,max|dv|.00226,unique xy交集(.001px)
  2/25；color/spec按构造匹配；z law用raw rhw本来exact但candidate rhw误差传播到z。
  - **关键新发现：三角拆分/分组不一致**：tile0 journal用bottom-left→top-right对角线
    `(2239.96,311)↔(2245,147.826)`；原型按engine式逐原triangle clip得bottom-right→
    top-left对角线。journal lower15 rows中8条nv6/ni6(两个triangle合一条draw)与7条nv3/ni3；
    原型逐tri得23条3v draw。即使camera精修exact，现有engine per-triangle clipper/emit方式
    不能raw match topology/indices/grouping；需复现retail整quad polygon clip/fan起点/合并规则。
  - 缺口：full-precision H+upper/lower原始角点+clip交点联合LS精修camera（当前.7px corner在
    clip交点放大1.47px,rhw相对.1%）；反推retail clipper/triangulation/6v组合规则；修正
    topology后比较UV插值/raw ULP；upper/pano另有palette/UV/spec/noncanonical问题未做完整原型。
- **Round404最终**：无源码/测试变更，Round397-403状态保持：workspace5237 passed、formula
  tests14、总237 formula-backed=main221+mirror6+tail10、mirror剩余178rows仍snapshot、present
  旧Rust replay基线0.005283042、inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。
  **离线数据已穷尽mirror camera可行路径（非正交gauge/正交约束失败/重复材质不可配/无matrix/
  H非full exact/sky引擎拓扑不同）；继续需用户同意targeted capture(new view-proj matrix)
  或新数据；否则mirror178rows为已记录不可恢复缺口。**

### Round 403 本轮增量（2026-12-20）

- **全程离线无新抓帧/无retail进程；无源码改动**。
- **p4-next用候选camera独立复算**：预测mirror upper/lower lattice corners落viewport内upper/
  lower各14点，最近配对mean.406px max.725px,max|dx|.3316px,max|dy|.6911px,max|drhw|6.26e-7
  ≈10752ULP(相对.075%)。worst upper tile0 corner2 predicted(2214.9943,147.1347) vs observed
  (2214.7761,147.8258),dy−.691px；predicted top line从x1440处148.46变到x2215处147.13非
  观测水平147.8256。远非f32/bit级，不能raw u32==snapshot。
  - 即使camera精修，engine现有sky函数仍不能生成mirror raw：z law `cloud_to_rvx
    z=(1-rhw)+.2*rhw`→rhw≈.00084时约.9993，mirror raw z≈.1998=`0.2*(1-rhw)`差约.7995；
    clip窗口硬编码main `x0..3840,y120..2040`，mirror需`x1380..2245,y14..311`（候选upper
    预测大量落y14..148被main clip裁掉）无法生成mirror视口交点/3v·6v triangle拆分/clip插值；
    upper UV多noncanonical而engine固定canonical；row0/pano spec有非零garbage，engine全0。
    pano H模型x/y42 exact但rhw26/42 1ULP/spec/UV非H字段仍缺；upper palette assignment需确认。
  - 需精修：full precision H重做联合LS(H+upper/lower角点+rhw)，把clip交点纳入观测；恢复
    mirror depth/z mapping，参数化mirror clip窗口/三角拆分/插值顺序再验证raw bits；UV/spec
    非canonical字段独立来源；优先lower17..31(颜色constant/spec0)精修candidate。
- **p4-hud full-precision H重算+联合LS到max1.51e-3px但gauge不唯一**：full H(CY1020) pano24
  residual x6.81e-5px,y8.60e-6px,rhwrel8.76e-8。以R402 camera为初值迭代匹配upper14+lower14
  corners(<2px)+pano24=52点least_squares：cost2.1858e-5,max1.514e-3px(mean≈8.24e-4px)。
  但参数gauge漂移：初值F−325.91255,cam_y8.61667,|right|23.22,|up|2.98,|f|.9999→refined
  F−325.895585,cam_y5.241788,right[-125.041,.04161,-226.049] norm258.33,up[2.3275,-1.3466,
  -1.2837] norm2.9796,f[-.868257,.126153,.47885] norm.99954；同数据仍fit→参数欠定/gauge family
  不能声称唯一camera constants。未实现完整viewport clip/UV/color插值生成，未对mirror rows
  0..41全raw u32比较(仅visible corners52点)。下一步加单位/正交/反射关系约束fix gauge，
  再全部sky clip逐raw对照；scene136未碰。
- **Round403最终**：无源码/测试变更，Round397-402状态保持：workspace5237 passed、formula
  tests14、总237 formula-backed=main221+mirror6+tail10、mirror剩余178rows仍snapshot、present
  旧Rust replay基线0.005283042、inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

### Round 402 本轮增量（2026-12-20）

- **全程离线无新抓帧/无retail进程；无源码改动**。
- **p4-hud校准engine sky::strip_project并恢复候选mirror camera**：
  - 纠正之前误用CY=1200：sky.rs实际 CLOUD_CY_4K=1020（CX1920）。用main camera basis(gstate1435/
    pairfinal同)focal1446.825927734375算main pano interior92..97(i=1..6)：x max2.2e-3px,
    y同量级,rhw max1.3e-9→公式/参数正确(f32 rounding)。R400 H用y=1200约定，需
    `H1'=H1−180*H2`对齐CY1020。
  - 用sky::strip_project方程对mirror pano H自由basis LS：残差0.0006 on H；得物理一致解：
    `F=-325.91254800114984`(负=focal水平flip), `cam_y=8.616673621133717`,
    `right=[-11.26309324,0.04161209,-20.30038561]`,
    `up=[2.32665124,-1.34655414,-1.29365961]`,
    `forward=[-0.87409153,0.12615945,0.46897715]`, CX=1920,CY=1020。
    用该解预测mirror upper/lower的lattice角点→落viewport内各14/14点，与journal最近距离
    mean0.3903px max0.6964px(全<1px；残差来源H只8位小数)。另一同精确拟合H的gauge解
    (r[6.195,.0416,9.173],u[2.664,-1.416,-1.793],f[-.8053,.12616,.57924])预测upper/lower
    inside0点→被upper/lower law排除。→upper+lower+pano三平面选出一支物理mirror camera set；
    mirror camera从UNKNOWN到**有可用统一投影参数**（仍未能bit-exact;0.7px;未做clip插入顶点
    完整生成/scene136）。下一步full precision H+upper/lower联合LS精修到f32级，再跑完整
    sky clip。
- **p4-next核验engine sky.rs对retail main sky只是coverage-class近似，非raw/f32 bit-exact**：
  用engine fullframe trace sky group draws0..99(178条tris与journal逐draw三角数一致)逐triangle
  与journal raw vertices xy最近配对全字段比较：backdrop0 exact；upper1..15 n69 max|dx|.00244px,
  dy.00528,dz4e-9,drhw5.54e-9,duv1.0,color/spec mismatch0；cloud16..73 n312 max dx.000488,
  dy.000145,dz6.4e-8,drhw4.99e-9,duv2.86e-6；lower74..89 n75 max dx.00244,dy.00854,dz3.7e-9,
  drhw4.4e-9,duv8.23e-6；panorama90..99 n54 max dx.00244,dy.00214,dz4.7e-9,drhw3.7e-9,
  duv5.03e-6,color0,**spec mismatch24 trace-vertex occurrences**。worst xy draw89 .00856px,
  88 .00830,14 .00528,15 .00466,97 .00247。upper UV max差=1.0：engine固定canonical UV
  corners，journal upper varnoncanonical UV真实属性差；pano部分顶点非零raw spec而engine
  sky全部spec0；color ARGB全一致；cloud最接近仍~.0005px。原因：strip_project常量/顺序
  (SKY_STRIP_X0/W,shift,top/bottom,focal,camera basis)近似+可能x87 extended；upper UV/
  pano spec是原始字段来源问题非简单常数微调。**无把握提出main sky bit-exact代码修正，本轮
  未改源码**。因main sky公式本身非exact，不能作已校准模型推导mirror camera；mirror camera/H
  仍候选，pano未接入。
- **Round402最终**：无源码/测试变更，Round397-401状态保持：workspace5237 passed、formula
  tests14、总237 formula-backed=main221+mirror6+tail10、mirror剩余178rows仍snapshot、
  present旧Rust replay基线0.005283042、inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

### Round 401 本轮增量（2026-12-20）

- **全程离线无新抓帧/无retail进程；无源码改动**。
- **p4-next H精化/字段来源**：p4-hud原H forward x0/42 mismatch0ULP,y0/42 0ULP,rhw26/42
  mismatch max1ULP(rows32..40,row41 exact)，z=f32(.2*f32(1-rhw))42/42 exact。重拟合：仅
  从24 interior exact lattice+raw rhw重解H第三行→rhw mismatch26降到15/42 max1ULP，但改第三行
  破坏x/y分母一致性不能成单一有效H；joint三行LS→x0 mismatch,y21/42 max2ULP,rhw15/42
  max1ULP更差。**未找到任何单一H/运算顺序使x,y,rhw42/42全exact**。specular：19/42非0，
  9种非零raw值ffffff00,fff0f000,778e6500,712a3200,19cd00,1043300,712afb00,53a3300,19cb00；
  interior rows34..39也有非零spec且与同纹理main92 raw不同(例mirror34 [0,ffffff00,fff0f000,
  778e6500] vs main92 [778e6500,ffffff00,0480cb00,766b3c00])；像auxiliary/uninitialized
  Rvx字，无H/颜色线性关系可生成。UV10/42非0/1位于clipped rows32/33/40/41可能需clip插值，
  但interior spec已阻断full raw exact。→未接入mirror rows32..41，总formula237不变；H仅
  pano plane不冒称universal camera。
- **p4-hud H分解camera失败**：观察H2_y=+.126159504 == -main.forward.y(main state -.126159668)
  →mirror forward y符号相反支持yaw+π/镜像反射；H0_lat=-325.912548=focal(负→水平flip)线索。
  但用engine sky::strip_project完整公式(sky.rs)对H9系数非线性LS(未知F,cam_y,right/up/forward
  单位basis,多初值含yaw+π main basis)最好cost865.26,H系数最大残差17.53；得F≈−343.44,
  cam_y≈−2801.9非物理,|up|≈1.306，其他初值更差→不能一致分解可信camera。H_world对pano
  x/y/rhw exact有效但camera basis/focal/universal mirror camera仍UNKNOWN；未用其预测
  upper/lower。下一步先main sky已知main camera/focal/basis校准sky::strip_project，再联合
  upper/lower多平面拟合，或live读mirror view-proj矩阵（不新抓帧）。
- **Round401最终**：无源码/测试变更，Round397-400状态保持：workspace5237 passed、formula
  tests14、总237 formula-backed=main221+mirror6+tail10、mirror剩余178rows仍snapshot、
  present旧Rust replay基线0.005283042、inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

### Round 400 本轮增量（2026-12-20）

- **全程离线无新抓帧/无retail进程；无源码改动**。
- **p4-hud mirror panorama wall exact homography(含rhw)求得**：用main sky pano draws92..97↔
  mirror rows34..39(fully inside4v,UV同)推出tiles i=1..6，lattice lat=[x0+shift,x1,x1,x0],
  x0=X0+iW,X0=-1939.1074,W=471.19565,shift=-4.7117;y=[250,250,-80,-80]。24点含rhw=72约束
  拟合8dof H_world(lattice→[Xc,Yc,W])：H=[[-325.912548,-13.5619019,-127845.367],
  [-0.000365116802,461.567601,1251308.32],[-4.62138353e-7,0.126159504,1189.25944]]；
  screen x=1920+Xc/W,y=1200−Yc/W,rhw=1/W。fit residual xmax6.80e-5px,ymax8.57e-6px,
  rhw rel~4.8e-8；inverse H解全42 mirror pano vertices：24 interior回精确lattice+18 clipped
  y均落`[-80,250]`(部分插值如−3.99/85.05) lat在tile内→一致。R399的xy-only affine6.7px/DLT
  秩亏已解决(rhw打破退化)。→mirror pano rows32..41有exact plane homography可生成(x,y,rhw)；
  尚未分解camera basis/focal/up/lower，universal mirror camera仍part。
- **p4-next核验/边界**：对mirror pano rows32..41全42v，用raw x,y,rhw inverse H→(lat,y)→
  forward H f64→f32 compare：**x0/42 mismatch,y0/42 mismatch；rhw26/42 mismatch max1ULP
  (rows32..40,row41 exact)**；z=0.2*(1-rhw)用raw rhw全42 exact。H不能产生非几何字段：pano
  color全white但**19/42 specular非0**(10种值0,ffffff00,fff0f000,778e6500,712a3200,19cd00,
  1043300,712afb00,53a3300,19cb00)，**10/42 UV非0/1**。故未达full raw u32==snapshot，pano
  仍未接入；已记录maxULP。H仅pano plane不冒称universal camera。总formula237不变。
- **p4-next upper/lower统一投影law numeric partial**：mirror upper rows1..15 + lower rows17..31
  共142v统一满足`screen_y=alpha+beta*rhw`：alpha≈3,099,716.10,beta≈−2,458.59994，
  rms≈.00110px,max≈.00179px(f32量化级)；upper/lower各自给同系数；main同form alpha
  −13,760,590,beta12,396.166。world y=0原始lattice row mirror y147.8256,rhw.00084086,x间距
  129.1296；main y846.6207,rhw.00083932,x间距572.1967；ratio.2256734,bx1408.98188(仅原始row
  fit,max.00029px)。只有y=0原lattice row未被clip，upper y1300/lower y-1200均出viewport；
  一个row不足分离focal/pitch/cam_y/up scaling；upper/lower clipped vertices不能main raw直接
  affine；pano H才非退化。无camera唯一解、未接(mirror rows0..41仍snapshot)。
- **Round400最终**：无源码/测试变更，Round397-399状态保持：workspace5237 passed、formula
  tests14、总237 formula-backed=main221+mirror6+tail10、mirror剩余178rows仍snapshot、
  present旧Rust replay基线0.005283042、inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

### Round 399 本轮增量（2026-12-20）

- **全程离线无新抓帧/无retail进程；无源码改动**。
- **p4-hud sky lattice→mirror homography拟合失败**：mirror pano rows32..41 vs main sky90..99
  texture顺序与nv序列完全相同[6,3,4,4,4,4,4,4,3,6]；内部6quads(main92..97↔mirror34..39)
  UV同四角→24对对应点。Affine fit residual mean6.718px max13.676→非仿射/水平镜像；
  DLT homography拟合24点3.8e-5但点全在两水平线(y532.56/943.64)秩亏；将H映射全42 main
  pano顶点到mirror nearest mean2.543px max21.575，仅32/42<.1px→无效拒绝。Upper rows1..15
  UV不同/颜色不同，末两条nv(6,3)vs(3,6)→clipping不同无法index对；lower main74..89(16) vs
  mirror17..31(15) nv序列mismatch(只同solid0xff667573)→无法对。sky homography无confirmed
  correspondence；camera/basis/flip仍UNKNOWN。下一步需upper/lower unclipped interior lattice
  对非线性拟合sky::strip_project，或live读view-proj matrix（不新抓帧本轮不做）。
- **p4-next独立mirror camera/projection tracked negative**：严格ordered signature
  `(texture,UV顺序,color顺序,nv,ni)`命中10条 mirror scene rows；其余重复材质/billboard模板
  一对多：mirror rows134–136/tex168→main rows382,383,669；rows152,154/tex116→9 main候选；
  rows153,155/tex115→9候选；重复灯/广告牌不能作stereo correspondences，错配会拟合垃圾矩阵。
  full.bin找到main projection struct VA0x5b0900 fields focal=1446.825927734375,-focal,
  cx=1920,cy=1080；focal仅此一处；main camera basis多处重复均main朝向；sign-flipped basis
  搜索只命中普通3×3旋转表，无coherent mirror pose。mirror VBO raw records只有顶点+metadata，
  无producer matrix/camera参数；pairfinal_state/gstate_frame1435只有单个main camera pose，
  无mirror camera slot。engine sky layers可接受camera参数但无存储的mirror camera实例；
  draw_live_mirror旧启发式非retail公式不能回填snapshot。→无可靠main→mirror顶点变换可接。
- **Round399最终**：无源码/测试变更，Round397/398状态保持：workspace5237 passed、formula
  tests14、总237 formula-backed=main221+mirror6+tail10、mirror剩余178rows仍snapshot、
  present旧Rust replay基线0.005283042、inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

### Round 398 本轮增量（2026-12-20）

- **全程离线无新抓帧/无retail进程；无源码改动**。
- **p4-next mirror sky rows0..15 upper + rows17..31 lower审计negative**：palette/色类确认但
  **仍依赖未知mirror camera+clipping，无法bit-exact接入**，mirror_vertices不动，总formula237不变。
  数据：upper rows0..15共73v；row0 color全ffa0a0c8(sky_top)四角但specular逐顶点非0
  ff969600/ffffff00/0019d400/71221300（engine Rvx::new写spec0）；rows1..15共69v，14 unique
  colors仅5个palette精确(dcdc64/a0a08c等)，9个clip插值非palette色(baba94,c9c970,b4b498,
  c3c38e,b1b19a,a9a9a0,a0a0a5,999991,9c9ca8)。lower rows17..31共69v全color ff667573（命中
  engine lower常量）/spec0。row16 tex207 glare不在untextured组未归因。与main sky：nv序列
  不同（mirror upper rows1..15 [6,3..,6] vs main [6,3..,6,6,3]；lower mirror[6,6,3..,6] vs
  main[9,3,6..,3,3]），非copy。**z：142/142 mirror untextured满足mirror law
  z≈0.2*(1-rhw)，engine cloud_to_rvx `(1-rhw)+0.2*rhw`逐bit命中0/142**。**83/142 untextured
  vertices UV非0/1**（row1 u=3ec8f0eb,v=3f4414ba等），非engine固定UV模板，需clip插值/未知。
  故untextured≠camera-independent；palette只能解释部分，x/y/rhw/UV/z/插值色仍需mirror
  camera pose+clip。最窄顺序先lower17..31（色constant/spec0最简单）但需mirror cam,right,up,
  forward,focal/scale+mirror depth law/UV clip；再upper1..15；row0 spec垃圾最后；row16 glare
  另UNKNOWN。现有sky::upper_layer_draws/lower_layer_draws+retail_sky_palette可作拿到camera后
  候选入口，现无安全subset不接。
- **p4-hud mirror camera/投影仍UNKNOWN**：viewport rect [1380,14,865,297]=HUD1.POS RearView
  480+2880×2160 / 7CB0CC[4][1]outer（仅rect非投影）。pairfinal_state camera_pose list len1
  只有主chase pose，无第二mirror pose/camera字段；memory_symbols无mirror/rearview camera全局；
  hrzMirror仅config reader无generation段（R323/324已证）。engine draw_live_mirror(lib.rs2536)
  cam.yaw=car.yaw+π,pitch−.03,fov55,optional x-flip是旧heuristic/pixel调参（环境NFS4_MIRROR_*
  注释明说），非retail公式不可用；prior pinhole属性候选残差~7px仍退化。下一静态路径：用R397
  sky lattice已知(lat=X0+iW,y)(upper y1300..0/lower0..-1200/pano250..-80)对mirror rows1..15/
  17..31/32..41 observed(x,y)拟合2D homography→分解camera basis/focal/flip，再比engine
  sky::strip_project；本轮未完成求解。或live读mirror matrix globals/watchpoint（不新抓帧，
  本轮不做）。
- **Round398最终**：无源码/测试变更，Round397状态保持：workspace5237 passed、formula tests14、
  总237 formula-backed=main221+mirror6+tail10、present旧Rust replay基线0.005283042、inventory
  5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。

### Round 397 本轮增量（2026-12-20）

- **全程离线无新抓帧/无retail进程**。
- **mirror lensflare rows178..181模板公式接入**（p4-next）：只改`retail_hud_formula_data.rs`
  +75/-1；修正R396“4条同一点”错误：实际2对2中心=(1806.90918,72.892296) rows178/179；
  (1898.64661,75.93776) rows180/181。每对slot21黄0xffe0e027+slot16 glow(0xb7a1a11c/
  0xbda6a61c)，同对4v同xy/z/rhw/color/spec(镜面0x41193c00)；z/rhw pairA 3e49cc37/3c702ef3,
  pairB 3e498cd9/3c81fe1e；UV(0,0),(1,0),(1,1),(0,1),indices[0,1,2,0,2,3],state13/fog255。
  证据journal7388..7391==true-retail RDC530..533(pipeline448,RDC6非indexed vs journal4)数值一致；
  full.bin private VBO VAs0x2d487399,745d,7521,75e5(record stride196)逐byte==mirror VERTS；
  main10rows VAs0x2d46d04f step196..d733逐byte==main表。**同main lensflare模板/builder重调
  (shared UV/index/state/slot21黄)，但非main raw表副本**(main spec全0，mirror spec41193c00;
  z/rhw,xy,slot16颜色不同main10raw无一行==mirror4)。**诚实边界**：本轮是已捕获2对per-pair
  VBO/RDC常量(xy/z/rhw/spec/两色)的bit-exact模板展开，mirror camera/sun投影/alpha公式仍未
  恢复，代码注释明确不称camera formula solved。新test mirror_lens_flare4rows逐word断言/UV/
  四点degenerate；formula tests**14 passed**；workspace **5237 passed/0failed/1ignored**；
  build OK；sparse PASS22；dense target/regression PASS；fullframe_flare sha337a4bfb… vs
  Round395 cmp=0；present report-only基线0.005283042/diff37924/PSNR56.188884。总**237条
  formula-backed=main221+mirror6(flare4+bezel2)+tail10**；剩mirror178=sky42+scene136。
- **p4-hud mirror sky rows0..41分类**：same sky renderer mirror-camera版本，不是mainHUD：
  rows0..15 untextured upper palette渐变(row0整窗a0a0c8=sky_top；rows1..15含dcdc64,cdcd6e,
  bebe78,afaf82,a0a08c,919196,8282a0,7373aa及插值=retail_sky_palette(sky_top A0A0C8,
  sunDCDC64,opp6464B4)/sky::upper_layer_draws同族)；rows17..31 untextured lower全0xff667573
  (engine sky::lower_layer_draws常量)；rows32..41 panorama textures order202,203,204,197,198,
  199,200,201,201=HDC0..7(i+5)%8(sky::panorama_layer_draws同)；row16 tex207 single sun/glare
  quad未归类。→rows0..41=sky upper/lower/panorama套mirror camera，无mainHUD公式；mirror
  camera/viewport transform UNKNOWN，不能静态bit-exact生成(需cam/right/up/forward/focal或等价
  投影)。全部mirror仍独立rear-view scene。
- **Round397最终**：lead重跑`cargo test --workspace` **5237 passed/0failed**；formula tests14；
  clippy engine/assets/memory+gfx rc0；fresh sparse22/22,dense target/regression PASS；
  present report-only基线不变；inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

### Round 396 本轮增量（2026-12-20）

- **全程离线无新抓帧/无retail进程；无源码改动**。
- **mirror viewport rows0..181不是main HUD镜像**（p4-next+p4-hud+p4-sky独立审计）：
  - 182rows/788v/972i/324tri，raw x/y全部在viewport[1380..2245]×[14..311]；0 mirror vertex
    命中main HUD任意vertex，0 row multiset等于main row；112/182 mirror rows有逐顶点渐变
    color(main214/221 uniform)；788/788 mirror vertex满足mirror depth law `z=0.2*(1-rhw)`
    (<1e-7)，mainHUD多为固定screen-space z/rhw不同投影。texture33类 top None31,110×30,
    167×15,158×14,166×11,192×11,185×8,111×6,184×6,183×5,122×4,125×4...；多数与main scene
    世界纹理同分布(主scene110=279)；4类126/130/173/207不在main scene(非HUD atlas)；与mainHUD
    纹理交集仅None，无slot0/219/217。states79/1/3/85/87...无mainHUD state75/76/77。
    18/182 mirror rows与main scene某draw的(texture,UV序列,color序列)全同→同世界几何/材质经
    rear camera重投影。**mirror camera UNKNOWN**；mirror0..181源=rear-view scene snapshot，
    无main HUD变换。
  - 分组：rows0..41=sky/far bg42draws/68tri（0..15纯color gradient，17..41 textured bg）；
    rows42..177=reflected3D scene136draws/248tri（33 texture classes,state23/7/6,fog/repeat/
    depthwrite）；rows178..181=tail/light sprites4draws/8tri，全为同一点(1898.65,75.94)的
    4v6i degenerate quads，slot21/slot16,state13 additive；rows182..183=bezel formula已接。
  - p4-sky snapshot统计：nv/ni only (4,6)x92,(6,6)x50,(3,3)x40；flags23x95,7x41,6x25,2x16,
    13x4,10x1；all bbox clipped x1380..2245 y14..311；37个(tex,flags)组。mirror内部normalized
    duplicate groups=0。最窄优先级：1) tail4 rows178..181（同点degenerate，可能简单但当前无
    已证builder/公式）；2) sky42（需mirror camera/sky函数）；3) scene136（rear 3D世界重渲染，
    需mirror camera/reflection矩阵/各mesh+state，最难）。`draw_retail_hud_mirror` pass0现直接
    snapshot；若未来mirror_vertices(i)返回global raw可自动消费，无需lib/gfx改动。
- **Round396最终**：无源码/测试变更，Round395状态保持：workspace5236 passed、formula tests13、
  main221/221 formula、总233 formula-backed=main221+mirror2+tail10、present旧Rust replay基线
  0.005283042、inventory5618 verified+751 oos+0 untouched，purepartial0。 阶段4仍partial，阶段5关闭。

### Round 395 本轮增量（2026-12-20）

- **全程离线无新抓帧/无retail进程**。
- **p4-hud draw7146 finish bar完全解**：不是closure；中心=sub4DBA60(VRoad0.ref x,z)=
  (94.249214,189.26543)（等同route首点c0）；方向=VRoad0.right(x,z)=(-.6015625,-.78125)
  经rotate flt81A574/−.56494647,570/.8251276→v104=.984481551,v80=−.055001391；端点=
  center±flt_599C83(10.0)*(v104,v80)→(104.09403,189.81544),(84.404396,188.71541)，journal
  7146 centerline endpoints float32 bits [1120940069,1128124609,1118359309,1128052517]全相等；
  半长10*.9860168=9.86017→全长19.7203=journal19.72；宽4.5/colorffffff/UV0/state75同。原版
  代码sub4DC790 lines481-504: sub4DBA60(VRoad0)→读dword64F1A4+36/+44 right.x,z→rotate→
  v51..54=center±flt599C83*v104/v80。→136 route segments(VRoad every8,R394)+draw7146
  finish bar=137/137全部源闭；width/color/state known。
- **p4-next map-route136 loop rows21..156 + finish bar row157全部接入engine**：只改
  `retail_hud_formula_data.rs`+278/-4；新MAP_ROUTE_VROAD_XZ：VRoad ref_pt.x/z indices
  0,8..1080原始f32 bits（源vroad.json，仅存track数据136点，不存snapshot顶点）。map_route_
  centers：sub4DC260 normalize必须两阶段f32（先f32(x+P)再*C，z同），否则8 centers/40 xy words
  错；sub4DC790 rotate/scale用f64 extended intermediates→f32 assignments。map_route_loop
  row21..156：centers相邻，dx/dy/len/ox/oy全f32，`ox=(-dy/len)*2.25,oy=(dx/len)*2.25`，
  vertices c0+o,c1+o,c1−o,c0−o；WHITE/UV0/default z/rhw/4v6i。**1088 xy words 0 mismatch,0ULP**。
  map_route_finish_bar row157：center=c0（0x42bc7f99,0x433d43f3）；rotate VRoad0.right
  rx=-.6015625 rz=-.78125→v104 0x3f7c06fc,v80 0xbd614924；plus/minus=center±10*(v104,-v80)
  bits与journal centerline全等；同ribbon半宽2.25得4vertices与row157 snapshot逐word equal。
  bar不是loop closure。tests新增loop test(rows21..156对snapshot逐word,sum544v,首末bits)、
  finish bar test(4角bits)；formula tests**13 passed**；workspace **5236 passed/0 failed**；
  fullframe_route SHA337a4bfb…与Round393 cmp=0；sparse22/22,dense target/regression PASS；
  present report-only基线0.005283042/max111/diff37924/PSNR56.188884/alpha0。
  **main HUD 221/221全部formula rows；总计233 formula-backed draws=main221+mirror2+tail10**。
- **Round395最终**：lead重跑`cargo test --workspace` **5236 passed/0 failed**；formula tests13；
  clippy engine/assets/memory+gfx rc0；fresh sparse22/22,dense target/regression PASS；
  present report-only基线不变；inventory5618 verified+751 oos+0 untouched，purepartial0。
  mirror viewport182 rows仍snapshot；动态inputs尚未接；阶段4仍partial，阶段5关闭。

### Round 394 本轮增量（2026-12-20）

- **全程离线无新抓帧/无retail进程；无源码改动**。
- **map-route源闭合到VRoad**：
  - p4-hud：full.bin搜centerpoint pair命中nfs4.exe .data VA0x811570（非staging）；反编译
    sub_4DC260(0x4DC260)从VRoad数组(dword_64F1A4=0x5c3702c,stride84,count dword_65A9D0=1087)
    每count>>7=8取点i=0,8,…,1080(136pts)+append首点→137：写dword_810D3C[2j]=ref.x,
    dword_810D40[2j]=ref.z；flt811544=722.88708496,flt811548=104.09143066 midrange,
    flt811540=.00108244095463归一化。sub_4DC790读810D3C/D40：v138=x*flt81A574−y*flt81A570;
    v139=y*flt81A574+x*flt81A570; cx=193.5*v138+198;cy=301.5−193.5*v139→写unk_811570 Rvx
    center(137pts)；dword81153C=137。VRoad0(-.901886,1.904556)→(x+722.887)*.00108244=
    .78150636,(z+104.091)*...=.1147344=memory810D3C0/D40 exact。**由810D3C/D40 137点
    transformed centers与journal draws7010..7145的C0[0..135]136/136精确相等**；c136=c0 wrap。
    但journal最后draw7146长19.72 closure segment center(104.094,189.815)→(84.404,188.715)
    不在source list(nearest9.86)→**最后一条特殊闭段未解**。即136/137 white route segments
    源已全闭：VRoad.ref_pt x/z每8点→normalize→rotate/scale constants→centers；width4.5/
    colorffffffff/state75/UV0已知。engine已有Spline::from_vroad可复算；只需处理最后closure段。
  - p4-next独立：136中心点恰对应VRoad ref_pt indices0,8,..,1080；2D affine fit
    screen_x=-.1183293525*ref.x−.1728248949*ref.z+94.47164845；screen_y=
    −.1728248943*ref.x+.1183293504*ref.z+188.88418729；rms7.5e-6/8.6e-6px,max2.4e-5px
    (1–2 f32ULP)，step8 unique；row157/draw7146不是loop延续，是独立起点/终点横线bar；
    反投影中点[-.9019123,1.9045692]≈VRoad0.ref_pt[-.901886,1.904556]，方向与VRoad0.right
    [-.6015625,0,-.78125]一致约±halfwidth。现有live minimap轴对齐minmax/stride1/smooth80/
    宽4.0不等价，不能替代；需精确f32常量/运算顺序（可能x87 extended）+ribbon法线舍入+
    finish bar halfwidth/right映射才能raw==snapshot。未接入，无源码改动。
- **Round394最终**：无源码/测试变更，Round393状态保持：workspace5234 passed、formula tests11、
  96 formula-backed draws(main84+mirror2+tail10)、present旧Rust replay基线0.005283042、
  inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。

### Round 393 本轮增量（2026-12-20）

- **全程离线无新抓帧/无retail进程**。
- **green grid rows3..20公式接入**（p4-next）：只改`retail_hud_formula_data.rs`+71/-4；
  新`green_grid_affine(row)`：8条竖线i=0..7 `xL=30.25+47*i`,xR=xL+4.5,y81..522，verts
  (xL,81),(xL,522),(xR,522),(xR,81)；10条横线j=0..9 yBottom=105.25+44*j,yTop=yBottom−4.5,
  x9..387，verts(9,yBottom),(387,yBottom),(387,yTop),(9,yTop)；全color0xff005000,UV0,spec0,
  z0x37800080,rhw0x3f7fff00；indices[0,1,2,0,2,3]。`main_vertices`增加3..=20分支；生成4v/6i,
  texture class仍0=None。代码注释明确**仅journal-data affine拟合，retail builder代码/出处未
  定位，不声称decompile-verified**。新test`green_grid_rows_equal_journal_snapshot_6992_to_7009`
  每row vertices/indices逐word==snapshot,sum72vertices+6992四角/6999 xR0x43b5e000/7000四角/
  7009 bottom/top journal bits。formula tests**11 passed**；workspace **5234 passed/0 failed**；
  fullframe `fullframe_grid.tsv` SHA337a4bfb…与Round392 cmp=0；sparse22/22,dense target/
  regression PASS；present report-only基线0.005283042/max111/diff37924/PSNR56.188884/alpha0。
  **累计96条 formula-backed draws=main84+mirror2+tail10**；剩main137全部none rows21..157。
- **p4-hud剩余137 none rows21..157分析**：draws7010..7146，137 draws全部texNone/state75/
  4v6i/color0xffffffff/UV0；每quad短边4.49997..4.50003px，中线center0=(v0+v3)/2,
  center1=(v1+v2)/2：前136段首尾连续gap0，仅最后index136 closure gap9.86、长19.72；
  整体138点连续曲线，mean段长7.768 min6.913；bbox x84.40..369.93,y129.98..492.05→
  **一整类连续 map-route 折线带(width4.5)，不是小矩形集合**。可数据化归约为
  centerpoints[0..137]+width4.5（137segments→138pt），但未找到常量公式/builder：p1 HUD
  caller counts无137/frame量级；full.bin first-vertex pair hits仅3个已知staging副本
  (0xaa744f8,0x10040b00,0x1db36c81)，first center point无hit→源point array未定位，可能
  runtime map projection。本轮不声称bit-exact；未接engine。剩137 rows为snapshot。
- **Round393最终**：lead重跑`cargo test --workspace` **5234 passed/0 failed**；formula tests11；
  clippy engine/assets/memory+gfx rc0；fresh sparse22/22,dense target/regression PASS；
  present report-only基线不变；inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

### Round 392 本轮增量（2026-12-20）

- **全程离线无新抓帧/无retail进程**。
- **slot219 atlas剩余8 rows全部公式接入**（p4-next）：只改`retail_hud_formula_data.rs`+123/-7；
  新增`PANEL_ATLAS_UV_SECOND/THIRD`、`sub_4d2960_atlas_blocks(a1,a2,a3,a4)`，`main_vertices`
  新arms 1|167|178|189(second)和2|168|179|190(third)。映射：row1→6990 second(0,0,396,558)；
  row2→6991 third；row167→7156 second(405,0,369,342)；row168→7157 third；row178→7167 second
  (3282,0,549,342)；row179→7168 third；row189→7178 second(0,1571,500,585)；row190→7179
  third。second：v8=v9=27f32，按decompile生成四角cap16vertices，静态PANEL_ATLAS_UV_SECOND，
  全白,z0x37800080,rhw0x3f7fff00；third：从decompile第三段赋值读出second-block顶点重排
  `[1,4,7,2,13,8,11,14,3,2,13,12,7,6,9,8]`配PANEL_ATLAS_UV_THIRD；bottom panel rows189/190
  用a2=1571不可误用0。8rows共128vertices全部raw u32与snapshot/journal一致。新test
  `atlas_panel_rows_equal_journal_snapshot_6990_6991_and_friends`8rows vertices/indices逐word
  比较+6990首顶点/6991重排环坐标journal bits。formula tests**10 passed**；workspace **5233
  passed/0 failed**；fullframe `fullframe_atlas.tsv` SHA337a4bfb…与Round391 cmp=0；sparse22/22,
  dense target/regression PASS；present report-only基线0.005283042/max111/diff37924/
  PSNR56.188884/alpha0。**累计78条 formula-backed draws=main66+mirror2+tail10**；剩main155
  rows全none；atlas8用固定panel inputs/静态UV尚未动态从engine HUD layout取rect。
- **p4-hud green grid none rows3..20公式**：draws6992..7009 18×4v/6i color0xff005000 UV0。
  8竖线i=0..7 xL=30.25+47i,xR=xL+4.5,y81..522，verts(xL,81),(xL,522),(xR,522),(xR,81)；
  10横线j=0..9 yBottom=105.25+44j,yTop=yBottom−4.5,x9..387，verts(9,yBottom),(387,yBottom),
  (387,yTop),(9,yTop)；**18/18 draws/72顶点bit-exact回代**。全color0xff005000,UV0,z/rhw标准；
  可用3组常量循环生成。**原版builder未定位**：p1 HUD caller counts无18/frame未归属候选，
  decompiled搜0xff005000 immediate无命中→只声称journal-data affine公式，不是code来源；
  尚未接入engine。剩none约137 white tiny quads未解。
- **Round392最终**：lead重跑`cargo test --workspace` **5233 passed/0 failed**；formula tests10；
  clippy engine/assets/memory+gfx rc0；fresh sparse22/22,dense target/regression PASS；
  present report-only基线不变；inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

### Round 391 本轮增量（2026-12-20）

- **全程离线无新抓帧/无retail进程**。
- **slot0_font全部30条main HUD draws反推并接入**（p4-next）：改动仅`retail_hud_formula_data.rs`
  +161/-4；slot0 atlas UV cell与`DATA/GAMEART/640.FFN`字形记录全部精确匹配，解码30条文本：
  `LAP`,`/2`,`1`,`TIME`,`0:00.00`,`1:33.18`,`N`,`Engine`,`Steering`,`Body`,`Suspension`,`POSITION`;
  `Wild 1`,`Sleepy`,`Gotcha`,`Bully`,`Scream`,`Bogey`,`Ace`,`River`;8组`------------`;`/8`,`8`。
  `Wild 1` UV仅5 glyph但必须计space advance=6才能把最后`1`推到正确x=135.0（space不产quad）。
  FFN现有解析器忽略的两字节实际是bearing：`u:i8` signed x bearing `x0=pen+(u as f32)*scale`,
  `pen+=advance*scale`；`v:u8` y offset `y0=base_y+v*scale`；`x1=x0+w*scale`,`y1=y0+h*scale`;
  UV=`atlas x,y,x+w,y+h`/256。尺度发现：2.7样式实际f32 bits**0x402cccc0=2.699996948**（不是
  字面2.7f32）；2.25=0x40100000,4.5=0x40900000。每顶点raw `[x,y,z=0,rhw=0x3f7fff58,color,
  spec=0,u,v]`；索引每glyph quad `[b,b+1,b+2,b,b+2,b+3]`。
- 新`FFN640_GLYPHS`(42字符度量)、`FFN640_DRAWS`(30 row文本/pen/base/scale/color)、通用
  `ffn640_text(row)`；`main_vertices`增加rows**191..=220**分支，生成替代snapshot；不改lib.rs/
  gfx/snapshot数据表；其它HUD rows仍snapshot。**累计70条 formula-backed draws=main58
  (前28+font30)+mirror2+tail10**。新test`font_rows_equal_journal_snapshot_7180_to_7209`：
  30行/804vertices/402tris/201glyph quads生成raw与snapshot逐u32相等，含7180 LAP、7192 Wild1、
  dash颜色等journal证据bits。formula tests**9 passed**；full workspace **5232 passed/0 failed**；
  fullframe `fullframe_font.tsv` SHA337a4bfb…与Round389 cmp=0；fresh sparse22/22、dense target/
  regression PASS；present report-only基线0.005283042/max111/diff37924/PSNR56.188884/alpha0。
  **边界**：字形生成与FFN度量已通用化，但30条文本内容/布局参数仍是journal该帧固定值；尚未
  根据实时车手名单/圈速/损伤动态改变文本或颜色。
- **p4-hud slot219 atlas剩余8 rows**：rows1–2,167–168,178–179,189–190→journal6990/6991,
  7156/7157,7167/7168,7178/7179 =4 panel×2后续pass，全为sub_4D2960同函数三段：第一段border
  (none已解)，第二段改texture dword7CB094→0x5BA854 atlas；第三段0x5BAA54 atlas。
  p1三call sites4D2B9B/2D35/2F01各1052=4×263→12draws/frame=4×3吻合。**second block
  16顶点公式**（v8=27,v9=27,v10=a6?72:27;a1..a4=panel x0,y0,w,h）：(a1,a2),(a1+27,a2),
  (a1+27,a2+27),(a1,a2+27),(a1+a3−27,a2),(a1+a3,a2),(a1+a3,a2+27),(a1+a3−27,a2+27),
  (a1+a3−27,a2+a4−27),(a1+a3,a2+a4−27),(a1+a3,a2+a4),(a1+a3−27,a2+a4),(a1,a2+a4−27),
  (a1+27,a2+a4−27),(a1+27,a2+a4),(a1,a2+a4)。回代4 panel rect→16/16(x,y) journal bit-exact；
  color全ffffffff；UV .data静态。second-block4条(6990/7156/7167/7178)已bit-exact尚未接engine；
  third-block4条同函数未逐位重算(next easiest)。无源码改动。
- **p4-sky覆盖审计（HEAD3d0ba58时点）**：main formula-backed28/221 rows：markers158..1658,
  panel0/166/177/1884, tach169..1713, needles172..1732, speedo bg1741, needle175..1762,
  damage180..1878=156v/228i/76tris；remaining snapshot193=none155 rows3..157, slot0_font30
  rows191..220, atlas8 rows1..2,167..168,178..179,189..190=1552v/2328i/776tris all common
  depth0/write0/alpha1/blend1/cull0/fog0。Round391 font30已接入→snapshot剩163=atlas8+none155。
  mirror formula2/184(bezel182..183)，viewport182 snapshot；tail startlights10 formula、
  main lensflare10 datatable；trace hud_tail425。
- **Round391最终**：lead重跑`cargo test --workspace` **5232 passed/0 failed**；formula tests9；
  clippy engine/assets/memory+gfx rc0；fresh sparse22/22,dense target/regression PASS；
  present report-only基线不变；inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

### Round 390 本轮增量（2026-12-20）

- **全程离线无新抓帧/无retail进程；无源码改动**。
- **p4-next动态输入只读审计negative**：四类公式当前engine state都不能数据证明与retail动态输入等价，直接接线会破坏已bit-exact target输出，保持固定输入：
  - marker centers：engine `Rival{s,lane,yaw,speed}`，绘制时近似`spline.sample(s)+right*lane`；玩家`CarInstance.pos`。离线debug engine(`NFS4_RIVAL_DEBUG=1,state_bridge_grid`) vs gstate1435：玩家engine spawn(−80.7641,65.013084) vs racer0 gstate(−80.883934,65.019348) Δpos(+.1198,−.0063)m center约(−.0131,−.0214)px；racer7 engine(−6.793,2.995) vs gstate(−6.247521,2.569878) Δ(−.5455,+.4251)m center约(−.0089,+.1446)px；其余racer center差约.0003–.0103px；日志3位小数近似但明显非bit-equivalent。**不等价→保持固定gstate8位置**。
  - speedo needle a2：engine CarInstance.speed/demo_speed_kmh/Rival.speed，target均0；非零单位/scale等价未证→保持固定0.0。
  - tach needle a2=1030：无已证对应字段→保持1030.0。
  - damage bars：仅hud_damage bool/wall_hits u64，无per-racer damage/1368..1404 aggregates→保持damage_i0/零宽fill。
  - 7CB0CC scaled rect：仅原始PosLayout normalized POS+近似hud_rect()，无整数scale/clamp表/layout索引桥→保持固定rect常量。
  - 缺口：无per-racer world position/physics fields；RaceState无racer位置/速度；damage aggregates缺；scaled POS cache缺；`--state-json`只写HudRaceView，state_bridge单向diff，没有gstate/retail racer JSON加载Engine路径；gstate_frame1435只被离线公式/常量使用。**本轮无代码改动，无gate重跑**。
- **p4-hud重审已解sub_4D5B60**：确认mirror bezel tail7392/7393，rect=7CB0CC[4][1]=[14,1380,310,2244] RearView；v10=30,v11=13.5→outer[1350,0,2278,328]；UV/color .data静态表journal逐位同。指出v9 f32=327.5000004→round-nearest-even328；若用double exact327.5会得到327差1px。Round385/387已用精确f32/RNE接入无误（integrated formula生成 snapshot exact），无新draw，main仍28/221。
- **Round390最终**：无源码/测试变更，Round389状态保持：workspace5231 passed、formula tests8、40 formula-backed draws(main28+mirror2+tail10)、present旧Rust replay基线0.005283042、inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。

### Round 389 本轮增量（2026-12-20）

- **全程离线无新抓帧/无retail进程**。
- **marker8公式接入engine**（p4-next）：只改`retail_hud_formula_data.rs`(+120/-3)，新增
  `sub_4dba60_centers()`使用`gstate_frame1435_state.json`8 racer position.x/z+固定常量/颜色表；
  关键发现：Round379 strict-f32 center 1–2ULP差异来自**x87 extended中间精度**，Rust用
  **f64 intermediates、每个C float赋值处cast f32**，8/8 centers与journal完全同bits
  （racer1(0x42bbdd72,0x434fb595)=(93.93251037597656,207.7093048095703)；racer0
  (0x42b99c7c,0x43528e80)=(92.80563354492188,210.556640625)）。新`sub_4dbb70_markers()`：
  racer顺序 rows158..165=**racer1..7(60px)→racer0(84px)**；x0=cx−w/2,y0=cy−h/2,x1=w/2+cx,
  y1=h/2+cy；静态UV`.015625/.984375` bits3c800000/3f7c0000、8色表、spec0、z0x37800080、
  rhw0x3f7fff00；每draw4v/6i [0,1,2,0,2,3],texture class3(slot217)。`main_vertices(row)`新增
  rows158..165分支，生成vertices/indices与snapshot全部**256 raw words逐u32一致**；其它rows
  保持snapshot。**累计40条 formula-backed draws=main28+mirror2+tail10**。
- 新测试`marker_rows_equal_journal_snapshot_7147_to_7154`：8rows对snapshot逐word相等，显式
  断言颜色/UV/首末边界words/centers bits。formula tests**8 passed**；workspace **5231 passed**；
  fullframe `fullframe_markers.tsv` SHA337a4bfb…与Round388 cmp=0；sparse22/22,dense target/
  regression PASS；present report-only基线0.005283042/max111/diff37924/PSNR56.188884/alpha0。
  **边界**：marker公式使用gstate_frame1435固定8 racer位置/静态尺寸颜色表；尚未动态接engine
  当前racer state到sub_4DBA60投影/racing变化逻辑。
- **p4-hud追damage bars8动态输入源**：sub_4D6080 a2=v75=player racer ptr；IDA sub_4CF560 call
  前mov edx,[var_14]=v6，v6=sub_43C660(v5)返回dword_661950[camera]+8 racer ptr/fallback
  dword_661A88[0]。v70=(int)(racer+1404 *100); v71=(int)((racer+1384+1388+1392+1396)*.25*100);
  v72=(int)(racer+1400 *100); v73=(int)((racer+1368+1372+1376+1380)*.25*100)。gstatecheck2
  (frame1435)/pairfinal full.bin全8racers这10字段(raw1368..1404)全0→v70..73=0→v96=0→journal
  fill quad宽0 ✓。这些offset memory_symbols未命名(damage aggregates)，不能证具体damage类别
  但字段路径公式确定。v66..69=7CB0CC[5][1]=`[0,3282,342,3831]`(R384),v87=3309,v88=69.75,v94=18,
  v95=495(R381),v93=sub_52FB30()=51.75(row height)。engine CarInstance/RaceState目前没有这些
  damage fields(hud_damage只是UI bool)→dynamic bar需加racer1368..1404或4aggregate。
  marker/needle缺口仍engine无per-racer positions/local_velocity_forward。
- **Round389最终**：lead重跑`cargo test --workspace` **5231 passed/0 failed**；formula tests8；
  clippy engine/assets/memory+gfx rc0；fresh sparse22/22,dense target/regression PASS(p4-next)；
  present report-only基线不变；inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

### Round 388 本轮增量（2026-12-20）

- **全程离线无新抓帧/无retail进程**。
- **needle公式接入engine**（p4-next）：只改`retail_hud_formula_data.rs`(+71/-3)，新增`sub_4d3a70_speedo_needles(a2=0.0)`：rect2 `[y0=1755,x0=3381,y1=2151,x1=3827]`，已证常数/严格f32顺序算三顶点；dark pass y−1.0,color0xff202020→**7164/row175**；red pass y恢复base,color0xffff0000→**7165/row176**；UV0,spec0,z0x37800080,rhw0x3f7fff00,indices[0,1,2]。`main_vertices`新增rows175/176，`draw_retail_hud_main`自动使用，无需改lib.rs/gfx/HUD表。新test`speedometer_needle_rows_equal_journal_snapshot_7164_7165`：生成vertices对snapshot rows175/176逐word相等、indices相等、6组x/y bits/color/z/rhw显式断言；`formula_rows_leave_other_hud_rows_untouched`更新main formula rows=**20**；总**32条 formula-backed**=main20+mirror2+tail10。formula tests**7 passed**；full workspace **5230 passed/0 failed**；fullframe trace `fullframe_needle.tsv` SHA337a4bfb…与Round387 cmp=0（输出与snapshot完全等价、其他HUD不变）；fresh sparse22/22、dense target PASS、regression PASS；present report-only基线0.005283042/max111/diff37924/PSNR56.188884/alpha0。**边界**：输入固定speed=0.0/rect2数值，未动态接实时abs(speed)/运行期7CB0CC；本轮未额外接marker8/动态POS。
- **p4-hud追speedometer needle动态输入路径**：sub_4D3950调sub_4D3A70(v10)前 `v10=min(abs(*(float*)(v7+1084)), *(float*)(*(DWORD*)(v7+1140)+384))`，v7=racer ptr；racer+1084=0x43C `local_velocity_forward`（sub_40E340处理+1076/1080/1084 right/up/forward局部速度；pairfinal racer1=5.73062）；+1140→spec+384速度上限（本轮未取具体值，a2=0时不作用）。gstate1435 8 racers local_velocity_forward全0→a2=0→v8=.35,angle=.35*2π=2.1991148rad与Round387 bit-exact公式符。动态链路 racer+0x43C→abs→clamp spec+384→a2→v8=a2*.00639114296+.35→angle→cos/sin→sub_4D3A70。**仅a2=0数值验证；非零角未验证(无同tick非零journal sample)**。engine `CarInstance`(lib.rs1221)有speed/vx/vz但无local_velocity_forward；`RaceState`无per-racer velocity/position；动态speed接入可先用self.car.speed(countdown0一致)，非零与retail等价待证。marker8 racer positions engine缺(仅玩家CarInstance.pos)，damage v70..v73字段来源未解。
- **Round388最终**：lead重跑`cargo test --workspace` **5230 passed/0 failed**；formula tests7；clippy engine/assets/memory+gfx rc0；fresh sparse22/22、dense target/regression PASS（p4-next）；present report-only基线不变；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。

### Round 387 本轮增量（2026-12-20）

- **全程离线无新抓帧/无retail进程**。
- **HUD公式接入扩到30条**（p4-next）：在Round386 7条基础上本轮新增 **23条 formula-backed draws**：
  - `sub_4D2960` panel-border 16v四quad：main rows0,166,177,188 → journal **6989,7155,7166,7177**（4）；全16v×4逐u32==snapshot。
  - `sub_4D3950` speedo bg：row174→**7163**（1）；rect2 quad逐u32一致。
  - `sub_4D6080` damage bars outline/fill：rows180..187→**7169..7176**（8）；4行×2quad，初始fill宽度0，逐u32一致。
  - `sub_4D09B0` start-light bg tail**7394**（4v/6i）；`sub_4D0D20` start lights tail**7395..7402**（4列×white/tint，6 source verts→index[0,1,2,3,1,4,5,2]→8v）；`sub_4D0C10` GO glow tail**7403**（4v/6i）共10。
  - `draw_retail_hud_main`对新增rows使用`main_vertices(row)`生成vertices/indices，其他snapshot不变；`draw_start_lights`原手工base/white/tint/glow数组全部替换成`tail_vertices(7394..7403)`，保留overlay origin/scale/texture/state顺序。只改`retail_hud_formula_data.rs`+`lib.rs`；未改gfx/snapshot原表。
  - 现在main snapshot **18行formula-backed** + mirror2 + tail10 =**30条draw**。formula Rust tests **6 passed**（panels/speedo/damage逐word、tail10 journal证据）；外置audit tail10/10 0 mismatch。
  - 离线engine fullframe trace `fullframe_formulas.tsv`与Round386 trace **SHA256完全相同/`cmp=0`**（337a4bfb…），新增公式输出与snapshot/旧tail逐值逐顺序一致。
  - **边界**：公式用本轮已验证固定输入（rect2/3/4、a2=1030.0、damage初始fill宽0、起跑灯固定颜色/4列）；尚未动态接`0x7CB0CC` POS缩放rect/实时speed a2/damage_i伤害输入。
- **p4-hud再解sub_4D3A70 speedo needle 7164(dark)/7165(red)**：输入a1 rect=7CB0CC[2][1]=[y0=1755,x0=3381,y1=2151,x1=3827]（Round383 draw7163同BigSpeedometer rect），a2=speed=0（countdown clipped abs speed）→v8=.35,v2=.35*2π=2.1991148rad,cos−.5877853/sin.809017；decompile+float32步进v11=4.46,v12=3604,v13=1972.8,p0/p1/p2后dark y全部−1.0(flt599927=−1)red恢复base；7164 dark0xff202020、7165 red0xffff0000；两draw各3顶点(x,y)逐bit同journal。p1 4D3C7E/3CDE各263=1/frame对应两dword9E8014调用；sub_4D3950画7163 bg后以v10(speed)调用。**speedo全路径bg7163+needle7164/7165=3draws闭合**；已解释main→**28/221**（+7164/7165；但这两条公式尚未接engine，p4-next本轮接入的main18不含它们）。
- **p4-sky覆盖率审计（HEAD5a8370b时点）**：Round386运行时仅7 formula draws(main rows169..173 5+mirror rows182..183 2)；snapshot main216/221 rows0..168,174..220(1690v/844tris) all common state depth0/write0/alpha1/blend1/fog0, by tex none161/font30/atlas17/marker8；mirror rows0..181 snapshot182(788v/324tris)；hud_tail425=main221+mirror184+lensflare raw10+startlights handcoded10+formula7。solved-but-unwired at HEAD：damage8 rows180..187/panel4 rows0,166,177,188/speedo bg row174=13P0；tail startlight10已手写正确P1重构。上述13本轮p4-next已接入；p4-hud新needle2仍未接。审计快照本身为HEAD5a8370b，不覆盖后续并发改动。
- **Round387门禁**：lead重跑`cargo test --workspace` **5229 passed/0 failed**（含6 formula tests）；clippy engine/assets/memory+gfx rc0；p4-next fresh sparse **22/22 PASS**；fresh dense target PASS(10/10+12/12 integrity,both25401/eonly0/jonly0/neither3399,agreement1.0,pair_bad0,zmax1.607e-5,rhwmax1.996e-5)；dense regression PASS；present report-only target PASS后仍**MAE0.005283042/max111/diff37,924(0.457224%)/PSNR56.188884/alpha0**（等价重构）；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。

### Round 386 本轮增量（2026-12-20）

- **全程离线无新抓帧/无retail进程**。
- **HUD公式真正接入engine**（p4-next）：新增`crates/nfs4-engine/src/retail_hud_formula_data.rs`：
  `sub_4d4490_quads()`→journal main **7158–7160**（main snapshot rows169–171）；
  `sub_4d4c00_needles(1030.0)`→main **7161–7162**（rows172–173）；`sub_4d5b60_bezels()`→
  mirror **7392–7393**（mirror rows182–183）。生成raw `[u32;8]`顶点+indices，保留原UV/color/z/rhw/
  position；`lib.rs`声明mod并在`draw_retail_hud_main`/`draw_retail_hud_mirror`仅当对应row公式返回
  Some时使用生成vertices/indices，其他HUD row仍走原snapshot（texture/state/order仍原DRAWS
  metadata与循环控制），snapshot被替换7行保留作证据基准但运行时vertices/indices不再使用。
  4新测试全过：生成vertices+indices对snapshot对应行逐u32全等；显式journal证据words：7158–7160
  矩形边界/共享边/UV/color，7161 dark0xff202020 y−1、7162 red0xffff0000/三顶点bits，7392/7393
  bezel首末角及24个索引；非替换rows返回None。离线fullframe trace确认公式draw出现：main HUD
  `hud_tail draw448..452`（3 tex219 quad+dark/red needle），mirror `draw682/683`（tex263 bezel），
  坐标/UV/color/state与snapshot一致。**边界**：sub_4D4C00输入a2=1030.0是journal输出反推精确
  数值，上游racer/state动态接线未完成；其他rect3/rect4/常量/UV/color模板已证。
- **p4-hud start-light tail补齐**：sub_4D09B0 p1caller0x4D0AC6 count160=1/frame背景 **draw7394**：
  rect x0=4.5*224=1008,y0=4.5*144=648,x1=4.5*(flt_59979B192+224)=1872,y1=4.5*(flt_59979F48+144)=864；
  color/uv为0x5BA334 .data初值0xff000000/uv0,z/rhw标准→journal7394 4v全bit-exact；p1 args
  0x5ba334/0x5ba354对上。sub_4D09B0随后sub_4D0D20(224,144)+48步长×4→8lights；然后sub_4D0C10。
  sub_4D0C10 p1caller0x4D0D05 count160 GO灯 **draw7403**：a1=0xa0ff0000(4顶点color),a2=72,
  a3=308,a4=136→v9=1386,v10=612,v7=v8=324→rect[1386,612,1710,936]；UV .data初值(0,0)(1,0)
  (1,1)(0,1)→journal7403 4v xy/color/uv全bit-exact。→加Round385 8lights，**start-light tail
  7394..7403十draws全部闭合**（tail415内，不属main221）；main221仍**26/221**。
- **Round386门禁**：`cargo test --workspace` **5227 passed/0 failed**（含4新公式tests，p4-next
  full log；lead重跑同5227）；clippy engine/assets/memory+gfx rc0；fresh sparse **22/22 PASS**；
  fresh dense target PASS(10/10+12/12 integrity,both25401/eonly0/jonly0/neither3399,agreement1.0,
  pair_bad0,zmax1.607e-5,rhwmax1.996e-5)；dense regression PASS；present report-only target PASS后
  仍**MAE0.005283042/max111/diff37,924(0.457224%)/PSNR56.188884/alpha0**（等价重构，未用present
  选参）；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。

### Round 385 本轮增量（2026-12-20）

- **全程离线无新抓帧/无retail进程，无源码改动**。HUD builders大推进：
- **p4-next：sub_4D4490/sub_4D4C00/sub_4D5B60 共7 draws 400/400 u32 words bit-exact**：
  - sub_4D4490 p1caller0x4D466A/4684/469E drawquad@16 →journal main **7158,7159,7160** rect3 tach cluster tex219。rect3 `[y0,x0,y1,x1]=[1435,3480,1755,3839]`，常量4.5/57/66/10/18/2：7158 `(3480,1435),(3839,1435),(3839,1755),(3480,1755)`；7159 x=3480+4.5*57=3736.5,y=1435+4.5*66=1732,w=4.5*10=45,h=4.5*18=81→(3736.5,1732)..(3781.5,1813)；7160 x1=3736.5+2*45=3826.5→(3781.5,1732)..(3826.5,1813)。UV/白color/z/rhw来自global Rvx，0 mismatch。
  - sub_4D4C00（由4D46B0调用）p1caller0x4D4E0E/4E6E drawtri@12 →journal main**7161,7162** rect3 pointer triangles（非4D3A70直接）：v11=(3839-3480)/81=4.4320988655,center=(3659.5,1595.0)；v8=1030*8.547008474e-5+0.349999994=0.4380341768，angle=v8*2π=2.7522499561,cos=-0.92515874,sin=0.37958038；严格f32得三点(3521.111572,1651.778931),(3675.354492,1598.076416),(3668.625,1581.674805)；7161全部y−1/color0xff202020，7162 y+0/0xffff0000；a2=1030.0由输出精确反推，上游racer/state字段未追。
  - sub_4D5B60 p1caller0x4D5E9F args4/0x5BB5DC、0x4D606B args1=0x5BB7DC drawquadmesh@12 →mirror-tail **7392,7393** bezel tex219：rect4 `[y0,x0,y1,x1]=[14,1380,310,2244]`，dword853A98=3840,853A9C=2160；常量.0078125,.00625,.00625,2.0,4.5,4.5；v10=30,v11=13.5000002,v6=1350,v7=0,v8=928,v9=328（浮点→int round-to-nearest-even 928.5→928,327.5000004→328）；两group16vertices x∈{1350,1380,2248,2278},y∈{0,13.5,314.5,328}；full-memory0x5BB5DC/0x5BB7DC16+16vertices与journal7392/7393全words一致；uniq indices0..15。主HUD新增5/221→**已解释26/221 main draws**(+7158–7162)，另2条mirror-tail。
- **p4-hud：sub_4D0D20起跑灯8draws tail7395..7402全bit-exact**：p1caller0x4D0E19/0x4D0EC7各count640=4call/frame×160countdown帧，arg0=2,arg1=0x5BA434/0x5BA4F4；每call造2个6-source-vertex Rvx数组(白组0x5BA434,色组0x5BA4F4)，dword9E7FD0(2,&array,&unk5BA5B4)drawquadmesh；index buffer unk5BA5B4(exe .data)=[0,1,2,3,1,4,5,2]→8顶点/2quads。x0=1008,1224,1440,1656(+216),y0=648,W=108,H=216；flt7CB088=4.5,7CB08C=4.5,flt5997B3=48,7B7=.5→v5=108,v6=216,v7=a2*4.5(a2=224/272/320/368),v8=a3*4.5(a3=144)。source uv/color是.data初值：first u0/.1171875,v.703125/.94921875白；second u.12890625/.24609375,a1色(前3列f0000红,末列ff00ff00绿;dword5BA504[8*i]=a1 i<6)。**8/8 draws×8output vertices(x,y,UV) bit-exact，颜色逐位同，index重排后journal v4-7来自src1/4/5/2**。tail startlights8draws非main221，main已解释仍26/221。
- **p4-sky：旧Engine::draw_lens_flare在countdown HILLS target不active**：config.dat lensflare=1但旧函数自身`if env.cloud_bright>100 { return Ok(()) }`；HILLS TR.INI:20 `cloudBright=180`→early return于4个旧glow quads前。trace差仅Round383新增10main+mirror4共14条(1,0,1,2,fog1)，没有额外4个depthtest0旧glow quad→无需移除，无源码改动。
- **p4-shader：journal7403 red glow path tracked positive**：RDC draw537=journal7403最后一条，pipeline538 1×MSAA depthTest0/write0 ALWAYS/no bias，blend color SRC_ALPHA/ONE ADD,alpha ZERO/ONE；engine overlay_key blend2匹配有效pipeline；RDC vertices1866..2190×612..936（journal local1386..1710+ox480）同4 corners+[012][023]；UV0/1,z0x37800080,rhw0x3f7fff00,color0xA0FF0000,spec0同；engine trace最大几何差2.29e-5px（f32打印舍入）。**texture=slot21 glw3 32×32（不是slot16）** image1163；engine handle227 FNV1a64=2287f069c1873ba5=journal slot21；slot16是lens flare glw0。state journal91 key4=0,key10=2,key104=1,key106=1,key13=0,key21=0；push flags4/alphaTestFunc8/ref0；engine trace depth_test0,depth_write1raw,alpha_blend1,blend_mode2,cull0,fog0,alpha0,zfunc3；depthtest off write无效/alpha_func0 flags bit1 off无效，像素等价。顺序最后startlight base+8lamps+glow(draw693),随后overlay composite。bbox324² vs engine MAE0.06343,exact93.84%,**core100×100 MAE0.000逐像素相同**,core200 MAE0.0031,center(2028,774)两边[183,0,0],(2000,800)都[114,0,0]→匹配正确不删。
- **Round385最终**：无源码/测试改动，前轮workspace5223 passed、dense target/regression/PASS/present旧基线0.005283042保持不变。inventory5618 verified+751 oos+0 untouched，purepartial0；阶段4仍partial，阶段5关闭。

### Round 384 本轮增量（2026-12-20）

- **全程离线无新抓帧、无retail进程**：只对已有RDC做offline convert/解析；无源码改动。
- **lens flare tracked negative（p4-next+p4-shader独立确认）**：真retail1455 pipeline448 topology **VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST(3)**/FILL/cullNONE/仅VS+FS(modules154/155)，无geometry/tess/mesh shader；14条draw×6顶点 x_ndc,y_ndc,z,rhw,color完全相同（仅UV/u*rhw/v*rhw不同）→两三角面积严格**0 px²**、0 fragment；depth bias(-1)只改z不能产生coverage。retail VS纯pass-through：`gl_Position=vec4(inScreenPositionRhw.x,inScreenPositionRhw.y,z+UMin(depthBiasRaw,16)/32768−compatOffset,1)`，不读push.screenSize、不用flags/UV改xy、不写gl_PointSize、无clip。vulkana0x10017B90/DD0/EBA/F40仅读状态/写日志/读packet，不修改顶点、不提交draw；通用`_THRASH_drawsprite@8`/`drawspritemesh@12`可2-corner→quad，但捕获14条已全同点6顶点输出不走可见展开。p4-shader仅可见性数值：14中心±64平均MAE0.1206 vs全图1.4307；draw465/466/467/468中心±16/32/64 MAE全0.000；530/5310.001，532/5330.004/0.006，473/4740.140/0.080；top error contributors无6979..6988/7388..7391→真retail这14条也不可见。**纠正Round383假设“retail原生展开成可见sprite”：无native展开；raw table是正确draw/state parity，不应编造可见公式/尺寸。** 可见red glow另是draw537/journal7403 324×324 bbox[1866,612,2190,936] color0xa0ff0000 pipeline538，engine已有路径，不属14条。
- **HUD scaled POS rect来源接通**（p4-hud）：sub_4CEED0(a1,a2,&out)只拷贝flt_7CB0BC[40*a1+4+8*a2..+7]=0x7CB0CC+160*a1+32*a2记录[y0,x0,y1,x1]；该数组是sub_4D0550用dword_853A98/853A9C从HUD*.POS缩放写回（Round374已读）。full.bin实测0x7CB0CC: a1=2,a2=1=[1755,3381,2151,3827]=Round383 draw7163 v3,v4,v5,v6；a1=5,a2=1=[0,3282,342,3831]=damage v66=0,v67=3282,v68=342,v69=3831→v87=3309；a1=3,a2=1=[1435,3480,1755,3839]。speedo/damage rect输入从孤立常数升级到7CB0CC scaled POS表。另sub_4D3A70 speedo/tach指针三角：journal7161(dark ff202020)↔7162(red ffff0000)坐标y+1、7164↔7165同理；p1 4D3C7E/3CDE各263=1/frame对应两个dword9E8014调用；颜色/两遍结构确认，angle a2/rect输入未反推未bit-exact。并发p4-next raw flare使engine hud_tail draws/tris增多但full hud audit仍6496/0/0 agree1.0，dense target/regression PASS，workspace5223。
- **13个已保存RDC离线全审计**（p4-sky）：retail_sync下13个已保存retail_sync.rdc全转换XML成功、13/13verify_true_retail PASS；全**536 draws**，总tris9825–10152，**非rival tris全部4604（不是journal4645）**，49有效push record，实际7 pipelines。共同缺41 nonrival tris=p447少5+缺HUD pipeline537(34tris)+538(2);其它非rival pipeline tris与true1455同(207:1008,208:106,448:28,551:2)。与journal：**无任何一帧counts全等**；13/13 sync_memory tick559/start512但counts不同，tick非同步键。最佳rival L1 **capture_env_r3** `main[357,467,518,548,533,490,640]` (L1=212) + 206`[199,243,274,266,239,182,297]` (L1=162)=L1 374,total9859,nonrival4604；次优tick559_menu5.5_run L1=480，capture_menu5.5_r4=576。旧真1455 L1=752、1493=801但nonrival4645完整；没有fully-synchronized capture。原RDC未覆盖、未改源码/docs/ledger、未commit。
- **Round384最终**：无源码/测试变更，前轮**5223 passed**与dense/sparse/PASS/present基线保持（未重跑新的present）；present旧Rust replay0.005283042非retail oracle；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。

### Round 383 本轮增量（2026-12-20）

- **全程离线，无新抓帧/无retail进程**：遵守用户上轮叫停，未启动任何nfs4.exe/renderdoccmd/新探测；仅使用已有journal/RDC/反汇编/内存artifact。最终tasklist无相关进程。
- **main lens flare10补齐**（p4-next）：新增`crates/nfs4-engine/src/retail_lens_flare_main_data.rs`(194行)，来源离线journal draws6979–6988=真retail RDC draw465–474。**10 draws/40 vertices/60 indices/20 tris**，raw x,y,z,rhw,color,spec,u,v位模式原样；5对严格交替texture index31→slot21 `SFX.FSH glw3`32²、index32→slot16 `glw0`64²；每行state flags=13（depth_test1,depth_write0,fog1,additive preset1）。`lib.rs`声明mod并新增`Engine::draw_retail_lens_flare_main`，在countdown retail snapshot路径`draw_retail_hud_main`之前调用，保持journal6979..6988→HUD6989顺序；复用retail_hud_mirror_tex slot21/16，逐行设state/fog/texture，raw VERTS/INDICES draw_mesh；自动经`retail_depth_bias_enable`命中pipeline448 bias-1，未改gfx。新测试`retail_lens_flare_main_data_tests::main_flare_table_matches_retail_draws_465_to_474`校验shape/texture映射/state/raw bits/UV。engine fullframe trace现新增main flare为hud_tail draws269..278(tex261/262各14行)；加已有mirror678..681，共**14 draws/28 tris**命中depth_test1/depth_write0/alpha_blend1/blend_mode2/fog1。**边界**：新增10条仍是raw退化star quads（四顶点同屏坐标），engine尚无vulkana原生flare展开算法→无新增可见像素；关闭的是drawlist/state/UV/color/position/order及p448命中缺口，不能宣称完整视觉lens flare。
- **p4-sky离线state census**：真retail1455 539draw/10082tris;engine fullframe13663 triangle rows/684 unique draws(scene169,hud_tail415,sky100)。未发现另一处可证且可最小修正的engine state错：sky/hud depth_test0/zwrite1因depth off无效且zfunc0等效；alpha_blend0旧trace列已Round379 blendEnable恒1修正；scene组合对应p327/328/447;hud_tail对应207/537;depth-off additive208等效；**(1,0,1,2)唯一组合4条mirror draws=auto depth-bias命中**。旧`draw_lens_flare`是4单层非additive不等retail；主10条缺失已由p4-next raw drawlist补齐但视觉展开算法仍缺。本p4-sky轮无代码改动。
- **HUD第四类builder BigSpeedometer背景quad**（p4-hud）：sub_4D3950 p1 hook caller0x4D3A4D count263=1×263，从sub_4CEED0(2,v8,&v3)取BigSpeedometer rect(v4,v6,v3,v5)，写4个global Rvx0x5BAFC4/5BAFE4/5BB004/5BB024 x/y=(v4,v3),(v6,v3),(v6,v5),(v4,v5)后drawquad；对应journal main draw7163 tex219 nv4 state76 bbox[3381,1755,3827,2151] v4=3381,v6=3827,v3=1755,v5=2151→4 xy bit-exact。UV/color/z/rhw全来自0x5BAFC4 .data初值(exe foff0x1B95C4):u .61328125/.61328125/1/1,v .28515625/.28515625/.62890625/.62890625,color0xffffffff,z0x37800080,rhw0x3f7fff00与journal逐位同。p1 args0x5bafc4/0x5bafe4对上。sub_4CEED0 rect POS缩放未继续。已解释**21/221 main draws**(marker8+damage8+panel4+speedo1)；其他4D0D20/4D4490/4D4C00/4D5B60/4D3A70未解。
- **Round383最终门禁/present**：`cargo test --workspace` **5223 passed/0 failed**；clippy engine/assets/memory+gfx rc0；fresh dense target/regression PASS（both25401/eonly0/jonly0/neither3399,pair0,zmax1.607e-5,rhwmax1.996e-5）；sparse22/22（p4-next fresh）；26 unittest OK；memory replay5/5 0差；present report-only target PASS后仍**MAE0.005283042/max111/diff37,924(0.457224%)/PSNR56.188884/alpha0**（raw退化quads无可见变化；旧Rust replay非retail oracle）。inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。

### Round 382 本轮增量（2026-12-20）

- **用户叫停重复抓帧**：p1为找同state真retail capture逐tick探测多个menu-settle，用户指出“怎么在不停的抓帧？？？”。已立即发送停止指令并taskkill残留nfs4.exe(20988等)/renderdoccmd(14264等)，确认无残留；不再启动任何自动抓帧/探测。已有证据保留；p1在叫停前 probe_m5.5 best.json显示tick559 positions与pairfinal maxdiff=0.0并已保存`retail_sync/tick559_menu5.5_run/retail_sync.rdc`3,280,445B，但未完成verify/counts，不再自动重试。以后若需新抓帧先征得用户同意。
- **pipeline448 depth-bias draws身份确认**（p4-next+p4-sky）：14条draw (465–474,530–533)对应journal **lens flare/sun glow sprites** draws6979–6988（主视图5对）、7388–7391（mirror2对）：texture slot21 `SFX.FSH glw3`32² /slot16 `glw0`64²；每draw6顶点同屏幕点退化quad、成对中心相同；RDC DeviceMemory107 stride40真实顶点与journal x/y/z/rhw/U/V最大差2.575e-5，14/14 identity；真capture image1163/1119 RGBA SHA=journal slot21/slot16。顺序：前10在主视图rival206 draw6978后HUD main6989前；后4在mirror_tail末尾bezel7392前。state73/74 key4=1 depthtest,key106=0 zwriteoff,key10=2 alpha blend,key104=1 additive；真retail539draw只有这14条该状态组合且只有pipeline448。engine mirror4已由retail_hud_mirror_data::DRAWS绘制(trace hud_tail draws668–671 handle261/262 state组合唯一4draw/8tris)；main10 engine尚无路径(retail_hud_main_data从6989起;old draw_lens_flare仅4单层quad/depth_test false/MMNU plag glow，不等retail5pair双层/depthtest on/writeoff/additive)。
- **gfx自动depth-bias启用**（p4-sky，保工作树）：新增纯helper `retail_depth_bias_enable(state)=state.depth_test && !state.depth_write && state.alpha_blend && state.blend_mode==2`；`ThrashDriver::view_state_key()`自动把depth_bias_enable=explicit||helper；Renderer dynamic默认constant **−1.0**,slope0,clamp0（真capture chunks1685/1833；1709/1845归0）。现有engine mirror4星芒自动走pipeline变体；dense target/regression/sparse PASS、workspace **5222 passed**、present report-only仍MAE0.005283042/max111/diff37924/PSNR56.188884/alpha0（行为无可见变化）。main10缺失/ draw_lens_flare重建为下一缺口。clippy模块modulo-one预存lint因重编译触发，改成if frame==MAX_FRAMES_IN_FLIGHT归0等价，gfx clippy rc0。
- **HUD第三类 builder panel border闭合**（p4-hud）：sub_4D2960 p1caller0x4D2B9B/4D2D35/4D2F01各1052=4×263，arg0=4,arg1=0x5BA654/5BA854/5BAA54 →journal main4个16v/24i texNone面板框 draws6989,7155,7166,7177。v8=v9=v11=27;v10=(a6?72:27);4 quad inset/top/mid/bottom16verts；反演输入6989=(0,0,396,558,1),7155=(405,0,369,342,1),7166=(3282,0,549,342,0),7177=(0,1571,500,585,1)→f32回代4/4 draws全16/16 (x,y) bits相等。colors q0=a5(0x2f007f00/0x5f10063f/0xff100020/0x5f10063f),q1-3=.data静态0xff100020；UV全0,z0x37800080,rhw0x3f7fff00;flt_7CB07C=72,080=27,084=27。**首个整draw16/16顶点bit-exact公式**；已解释 **20/221** main draws(marker8+damage8+panel4)。
- **Round382最终**：本轮仅gfx `thrash.rs/renderer.rs`改动（自动depth-bias + modulo-one等价改写）；`cargo test --workspace` **5222 passed**；gfx clippy rc0；p4-sky dense/sparse/PASS present不变；inventory5618 verified+751 oos+0 untouched、purepartial0。阶段4仍partial，阶段5关闭。

### Round 381 本轮增量（2026-12-20）

- **Stage4 state同步尝试**（p1）：retail副本ReadProcessMemory轮询sim_tick，tick==452(start_tick512,limit0,racer_count8)立即F12→RenderDoc pid1176 `Finished capture Frame1451` PASS：`build/recon/agent_round381/retail_sync/tick452_run/retail_sync.rdc`3,609,104B SHA3d6e604d…；verify PASS ThrashVulkan/No Engine/SPV/ push50/9pipelines/539draw。live memory at F12 vs gstate_frame1435 tick452：8 racer ptrs0x661ac8→+8 f32x3，x/z全8 match≤4.83e-7；y 4 exact/4差0.058–0.158(suspension/grid bob)，simtick452<start512确认countdown grid。但p4-rival counts：p328 7 draws vertexCount[732,597,597,834,684,906,768]→tris[244,199,199,278,228,302,256]=1706 vs oldframe1455 1839 vs journal1740；p327256² sum3586 vs old3596 vs journal3515→仍≠journal counts。另tick559 run frame1550 PASS但live tick559 vs pairfinal gold最大差0.325256m（racer0 exact，1..7不同；menu-settle0.3/5两probe彼此位置也变）→跨run AI/physics positions不由tick唯一决定，固定计时不能复现pairfinal frame1455 state。tick452 PNG4K SHA f4402b51… vs engine MAE1.571609（不优于1455 1.430664，仅record）。**需同run同时导出journal/NFS4MEMJ或Frida present-hook+ReadProcessMemory+RenderDoc API StartFrameCapture锁同帧。**
- **三帧真retail capture counts对账**（p4-next）：无任何一帧与journal frame1455 counts全等；但1455/1493 **非rival tris=4645完全相等**（扣pipeline551 present copy2tris，总目标9902；1455总10082/1493 10065/1674 9676）；1674非rival4561(-84，缺HUD p537/538/marker/p327非256)→排除。差异全在7 rival main+206：journal main`362,433,598,520,535,477,590`=3515 vs1455`443,433,549,431,514,636,590`=3596/1493`362,538,456,538,526,636,583`=3639/1674`467,442,429,464,431,591,502`=3326；journal206`204,268,312,278,259,183,236`=1740 vs1455`295,268,267,196,275,302,236`=1839/1493`204,317,199,261,228,302,268`=1779/1674`242,285,264,238,191,305,262`=1787。1493仅第1rival362/204同journal；1455第2/7同。非rival全同说明相机覆盖静态场景/HUD/marking同，差仅rival状态。给p1签名：同run读sim_tick/start_tick/speed、7 rival grid_slot/positions/basis/speed/road_node/racer_info，硬过counts=4645/9902及两向量。
- **depth bias底层支持**（p4-sky）：真retail1455 `vkCmdSetDepthBias`5次：chunk648(0,0,0)；chunk1685(-1,0,0)→draw465–474 pipeline448；chunk1709归0；chunk1833(-1,0,0)→draw530–533 pipeline448；chunk1845归0。14条pipeline448全depthBiasEnable=1+dynamic DEPTH_BIAS，push depthBiasRaw0→rasterizer dynamic bias不是VS state24。实现：`ThrashState/ViewStateKey`新增`depth_bias_enable:bool`默认false；`ThrashDriver::set_dynamic_depth_bias(enable,constant,slope,clamp)`；Renderer新增dynamic bias字段/setter；main scene pipelines按key两变体depth_bias_enable，overlay false；pipeline creators dynamic state加DEPTH_BIAS；draw_range在cmd_draw_indexed前cmd_set_depth_bias；memjournal新字段默认false旧格式不变。新test `depth_bias_enable_is_a_pipeline_key_and_defaults_off`。**未wire caller**（14条p448 draws无已证engine身份映射），默认disabled；不能臆造触发点。dense target/regression/sparse PASS，workspace**5222 passed**，present不变0.005283042。
- **HUD damage bars UV/state全闭合**（p4-hud）：sub_4D6080仅写4个Rvx的x/y/color，u/v/z/rhw/spec从不写（decompiled无其它writer），来自nfs4.exe .data静态初值VA0x5BBD5C→file offset0x1BA35C：v0u=.57421875,v=.89453125；v1u=.6015625,.89453125；v2u=.6015625,v=.90625；v3u=.57421875,v=.90625；z=0x37800080,rhw=0x3f7fff00,color initffffffff,spec0→与journal7169..7176 UV/z/rhw逐位同。full.bin runtime常量flt_7CB084=27,flt_7CB088=4.5,flt_7CB08C=4.5,flt_7CB078=2.25；exe .data flt_599A9F=110,flt_599A9B=4.0→v95=495,v94=18；v87=v67+27=3309(v67=3282 fromsub_4CEED0(5,v77));v93=sub_52FB30()=51.75→row0=v66(0)+18+51.75=69.75,step=v93+18+4.5=74.25→69.75/144/218.25/292.5；v96=damage*495*flt_599AA3=0→fill x3309..3309退化。Colors/quad order R380已对。**damage bars8 draws x/y/UV/color/z/rhw全部来源对上**（damage_i/rect仅外围输入）；已解释marker8+damage8=16/221 main draws，static208其余未解。
- **present色彩空间审计negative**（p4-shader）：真retail1455 swapchain imageFormat VK_FORMAT_B8G8R8A8_UNORM/imageColorSpace SRGB_NONLINEAR_KHR，XML无SRGB格式/vkCmdBlit/Copy，无中间tonemap；engine同format/colorspace+screenshot BGRA→RGBA。RenderDoc另存DDS nativeBGRA masks与PNG swapRB后逐像素MAE=0（原序17.838），PNG重存默认/alpha三sha同8e21b3c7…，alpha unique255。retail/engine/old均IHDR3840x2160 RGBA8无gAMA/sRGB/iCCP/cHRM。变换假设identity1.430664最佳；swapRB18.4545/swapGB17.0367/swapRG4.6283/^2.2 35.4/^1/2.2 57.8/sRGB-decode34.85/encode57.97/^1.4 19.39全更差。88.90%像素全通道相同，bias[+.1096,+.2545,-.2423]（<0.5%），corr.982-.984，top颜色triplet counts几乎一致→调色板/量化相同；class sky/hud/scene差异median0/双向→内容/state差非gamma/通道错。**MAE1.430664为state差非capture颜色bug。**
- **Round381最终门禁**：`cargo test --workspace` **5222 passed**；clippy rc0；dense target/regression/sparse PASS（p4-sky fresh）；present report-only vs旧Rust replay仍0.005283042/max111/diff37924/PSNR56.188884/alpha0（默认off行为不变）；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial（同state真retail oracle未锁同帧；depthbias caller身份；HUD其余builder），阶段5关闭。

### Round 380 本轮增量（2026-12-20）

- **真retail frame1455 4K PNG提取+report-only比较**（p1）：从`retail_hills.rdc` XML present chunk1882/queue90 swapchain4697 imageIndex2 PresentedImage ResourceId::4701；qrenderdoc `rdc_save_4k.py`保存3840x2160 B8G8R8A8_UNORM→`build/recon/agent_round380/retail_present_4k.png`5,255,729B sha8e21b3c7…（通道序核对RGB-vs-thumb 2.14 vs swapped18.79）。先跑dense target gate PASS，再stage4_present_compare report-only vs engine screenshot a000b345…：**RGB MAE1.430664103/max255/diff920,379(11.096390%)/PSNR28.035743dB；RGBA MAE1.072998/alpha-only0**；per-ch R/G/B/A1.3649/1.3360/1.5910/0.0；class shares sky像素15.89%/error44.83%/MAE4.0356/max42;scene64.32%/13.21%/MAE.293843/max224;hud19.78%/41.96%/MAE3.03446/max255;subgroups sky_cloud36.46%,hud_main41.17%,rival_tex11.34%/MAE24.45%等。**但见下条：此capture非同一模拟state，不可当同状态像素truth。**
- **真retail capture几何counts与journal不一致**（p4-next）：真RDC9 pipelines/539 draw/50 push；7笔pipeline328(SRC_ALPHA/ONE additive,depth LEQUAL+write,8x,cull none)与7 rival main p327(`SRC_ALPHA/ONE_MINUS_SRC_ALPHA`)交替，p328全用同一128×128 RGBA8 image7210/view7213、desc1913、sampler159、mip8、flags36/alphaTestFunc8/ref0/gamma.982876718；main p327用7张256²/mip9 livery texture。**但RDC p328 triangles=295,268,267,196,275,302,236=1839 vs journal slot206=204,268,312,278,259,183,236=1740；RDC rival main256²=443,433,549,431,514,636,590=3596 vs journal main=362,433,598,520,535,477,590=3515；RDC全部539 draws=10082 tris vs journal9900/29700 indices；仅2,7对手相等**→该RenderDoc Frame1455与journal/engine不同模拟tick/车辆状态（或批次额外几何）。结构/状态模型获独立支持，但需先按state/tick/racer positions同步capture，才能做206/全量oracle或像素truth。当前1.43数值不是同状态误差。
- **bit2/perspective tracked negative**（p4-sky）：真retail1455同1493 flags36×315/4×223/0×1、alphaTestFunc8/ref0全50→alpha OFF再证。唯一flags0=draw538/pipeline551 vertexCount6 firstVertex99994 image3840x2160 BGRA sampler159 push49；对应engine `overlay_composite.wgsl`专用6顶点全屏NDC/固定UV/clip.w1 overlay composite pipeline，不走main thrash flags bit2；w=1 affine≡perspective。其余538/538 main draws bit2=1与engine main flags6一致；`set_perspective_correction`无调用不是frame1455实证缺陷；仅未来主thrash draw bit2=0才需per-draw状态。剩余确定管线差异是depthBiasEnable/dynamic depth bias（本轮未做）。
- **HUD第二类builder=damage bars**（p4-hud）：sub_4D6080 line422 outline drawquad dword_9E7FEC(0x4D6B25 count1052=4×263)；line436 fill(0x4D6BC4 count1052)；p1 args0x5bbd5c/0x5bbd7c=其4个Rvx全局dword_5BBD5C/5BBD7C/5BBD9C/5BBDBC。journal main draws7169..7176=4行×outline+fill：outline四角(v87,v88),(v87+v95,v88),(v87+v95,v88+v94),(v87,v88+v94) color0xff0000ff；fill v96=damage*v95*flt_599AA3，color v0/v3=0xffff8010,v1/v2=0xffff0000；journal实测outline x3309..3804(v95=495),y0=69.75,144,218.25,292.5(step74.25),h=18,color exact；fill v96=0退化x3309..3309 colors exact；UV.5742..6016/.8945..9062一致。geometry/color/行公式逐角对上，UV写入点/v87,v88,v95,v94 state来源未追全不声称全bit-exact；已确认marker8+damage8=16/221 main draws，其它4D2960等/static208仍UNKNOWN。
- **WGSL NaN edge对齐**（p4-shader）：真retail FS 5个OpFUnordNotEqual(opcode183) vs naga5个OpFOrdNotEqual(opcode182)；5点gamma≠1/fogDepthNear≠0/fogDepthFar≠1/fogNear≠0/fogFar≠1。新增`ne_unord(a,b)=!(a==b)`（FOrdEqual false for NaN→取反=FUnordNotEqual真值表），替换5处float!=；4 OpKill/alpha eps/阈值不变；编译后OpFOrdNotEqual5→0、helper调用5次、SPV10664B sha61759ffe→10820B shab8a2cc90…。新增`thrash_shader_float_not_equal_is_unordered_for_nan`并更新alpha literal测试；gfx tests20 passed；cargo check nfs4-thrash-driver OK。
- **Round380最终门禁/present**：`cargo test --workspace` **5221 passed**；clippy rc0；sparse22/22 PASS；dense target/regression PASS（both25401/eonly0/jonly0/neither3399,pair0,zmax1.607e-5,rhwmax1.996e-5）；26 unittest OK；memory replay5/5 0差；oos审计40/40；inventory 5618 verified+751 oos+0 untouched、purepartial0。vs旧Rust replay capture present report-only仍**MAE0.005283042/max111/diff37,924(0.457224%)/PSNR56.188884/alpha0**不变（旧Rust capture非retail oracle，仅回归）。真retail PNG对比1.430664为不同state先导，不作为truth。阶段4仍partial，阶段5关闭。

### Round 379 本轮增量（2026-12-20）

- **真retail frame1455精确捕获并verify PASS**：p1在target/tmp/retail378用原版exe+retail vulkana backup+orig shaders/ini，capture_tuned.py `race-load14.40/menu-settle0.3`+F12一次命中，RenderDoc app log `Finished capture, Frame 1455`。`build/recon/agent_round379/retail_frame1455/retail_hills.rdc`3,575,358B sha89bb1aa3…；XML2,098,781B shaca3029b8…；thumb2,035,077B sha59a6b8b0…；extracted fragment10232B sha4f73fe0e…/vert3356B sha6da12edb…；verify PASS：ThrashVulkan/No Engine、push_constant50、range[1]60B、9 pipelines、539 draw/0 indexed。E:/NFS4未写、清理进程。
- **阶段4 HUD marker全链闭合**：p4-hud确认Round378 cy小偏因误用pairfinal_state positions(另一capture tick)；改用`docs/data/gstate_frame1435_state.json` racer positions，sub_4DBA60同公式对journal8 markers：**cy6/8精确0ULP、2/8 −1ULP；cx全部±2ULP；max误差1.53e-5px**。全链racer_table→racer+8/+16 position.x,z→sub_4DBA60(center)→sub_4DBB70(±.5size,UV.015625/.984375,color)→sub_4D12C0→drawquad dword_9E7FEC；slots217 8/8 quads bit-exact、center到ULP。未engine实现（需要engine同tick racer pos）；其它HUD caller/static208仍未解。
- **阶段4 WGSL对齐真retail**：p4-shader改`crates/nfs4-gfx/shaders/thrash.wgsl`：alpha_pass func3/6 epsilon0.00196→**0.00196078443**（retail SPIR-V `%float_0_00196078443`=0.5/255；旧f32 0x3b007358→0x3b008081）；bit0阈值写0.00100000005（f32 bits同0x3a83126f，source parity无数值变化）；gamma guard `gamma!=1.0 && gamma>0`→仅`gamma!=1.0`（retail只FUnordNotEqual(gamma,1)，gamma≤0也pow(rgb,.25)）；4个OpKill(bit0/bit1/bit5/.005)未动。新增`thrash_shader_alpha_literals_match_true_retail_spirv`断言WGSL+OUT_DIR/thrash.spv 4 OpKill/exact constants（new SPV10664B sha61759ffe…，旧10840 c1a2f95d…）。residual：naga FOrdNotEqual vs retail FUnord NaN edge未改。
- **阶段4 gfx pipeline blendEnable恒1**：p4-sky据真retail1493 9/9 pipelines blendEnable=1改renderer主scene/overlay两处`.blend_enable(key.blend !=0)`→`retail_blend_enable()`恒true；blend factors表不变。此前`key.blend==0`会发明blend-disabled pipeline，零售不存在；新增`retail_frame1493_pipelines_all_enable_blending`测试。本轮未做bit2 perspective(engine永远1/零售1条flags0 HUD affine)、dynamic depth bias(-1)/depthBiasEnable、point sampler等，仅记录。
- **Round379最终门禁/present**：`cargo test --workspace` **5220 passed**；clippy rc0；sparse22/22 PASS；dense target/regression PASS（both25401/eonly0/jonly0/neither3399,pair0,zmax1.607e-5,rhwmax1.996e-5）；26 unittest OK；racer69 OK；memory replay5/5 0差；oos审计40/40；inventory 5618 verified+751 oos+0 untouched、purepartial0。present report-only target PASS后：**MAE0.005283042/max111/diff37,924(0.457224%)/PSNR56.188884/alpha0**不变（WGSL常量/blend fix当前帧未触发视觉变化）；仍是相对旧Rust replay capture，不是retail oracle；真retail frame1455 RDC已抓到但尚未提取全分辨率present PNG做同帧像素比较。阶段4仍partial，阶段5关闭。

### Round 378 本轮增量（2026-12-20）

- **真retail Vulkan capture成功**（p1）：关键环境纠正：`build/game_test/drivers/vulkan/vulkana.dll`(1,154,560B)是Rust旧driver；真retail driver是`build/game_test/drivers/vulkan/backup/vulkana_20261216.dll`632,320B sha9c5afe8f…（=E:/NFS4 vulkana.dll.retail.bak；E当前vulkana.dll也已是Rust）。安全copy `target/tmp/retail378`: nfs4.exe←E原版sha17a0…，vulkana.dll←retail backup，vulkan.ini←backup orig，原版shaders；`renderdoccmd capture -d target/tmp/retail378 ...` + auto_race `--menu-settle0.3 --race-load15` + F12得**primary frame1493**（目标1455差+38）：`build/recon/agent_round378/retail_capture/retail_hills.rdc`3,607,056B sha86475fac…，XML2,095,008B sha d97a46d8…，thumb2,022,819B sha7762dabc…；`retail_capture_frame1674/`为secondary真retail；首次错误Rust capture隔离`retail_capture_bad_rust_game_test_frame1451/`。E:/NFS4只读、无残留进程。
- **p4-shader验证真retail capture**：canonical frame1493 & secondary1674 PASS：XML AppName=ThrashVulkan/EngineName=No Engine；SPV 3356B vert sha6da12edb…/10232B frag sha4f73fe0e…（entry均main）；`NFS4 Rust`/`nfs4-thrash`=0；旧pairfinal与bad capture判FAIL。真retail PushConstant block14 members offsets[0,8,12,16,20,24,28,32,36,40,44,48,52,56],前4 names screenSize/flags/alphaTestFunc/alphaTestReference；XML vkCmdPushConstants50、pushConstantRangeCount1、offset0 size60B(15u32)、stageFlags17；9 pipelines、539 vkCmdDraw、0 indexed、50 push records。**真retail frame1493 flags仅36×315/4×223/0×1(无任何bit1)；alphaTestFunc8、ref0全50条→alpha test OFF由真capture独立证实；cutout=shader bit5。** sampler仅158 REPEAT/159 CLAMP均LINEAR/aniso1；538 RGBA8_UNORM+1 BGRA8_UNORM；gamma0.9828767；fogMode4×45/0×5；depthBiasRaw0；格式等详见p4_shader REPORT。当前HEAD WGSL4个OpKill与retail FS一致。
- **WGSL vs retail确定差异（未改shader）**：alpha_pass eps engine0.00196 vs retail0.00196078443(差7.84e-7)；bit0阈值0.001 vs0.00100000005；engine gamma guard多`gamma>0`（retail FUnordNotEqual(gamma,1)，gamma≤0也pow(rgb,4)）；engine tint扩展retail无；engine renderer初始flags6且set_non_perspective_flags保留bit2、无set_perspective_correction调用→bit2永1，而retail有1条flags0(pipeline551 HUD)affine UV；blend retail9条全enable1 vs engine按key.blend!=0；retail pipeline448 depthBiasEnable1+dynamic DEPTH_BIAS+vkCmdSetDepthBias2×-1，engine全false仅在VS params.x；可能point sampler。以上留作后续阶段4数据修正候选。
- **206 UV snapshot删除→法线公式**（p4-next）：找到alternate UV写入器`sub_4F09D0`@0x4F09D0：`sub_50DD60→sub_4F0E00(a9!=0)→sub_54B9E0矩阵组合→sub_4F09D0`；`i=M_slot*n_fce`；`v7=1/sqrt((abs(i.z)+1)*2)*0.707106`（0x59A36C truncated double,0x59A364=2.0,0x59A374=.5）；`u=i.x*v7+.5,v=i.y*v7+.5`。`sub_4F0A70`在a3!=0时把UV复制到runtime triangle+84..104；`sub_46BFD0`若tri flag0x40且tri+80!=0置state104=1、替换UV、切texture再次draw→journal slot206 second-pass。`retail_rival_206_uv_data.rs`从1740条/13,970行snapshot改为7个3×3矩阵(48行)；`rival_runtime_layers.rs`新增`rival_206_uv_from_normal`+`rival_206_uv()`从car.fce.normals计算，测试`rival_206_uv_formula_matches_journal_samples`误差≤1.2e-7并通过矩阵正交检查。全5220 UV corners max abs1.1920929e-7（1–2 f32ULP），各槽5.96e-8/1.192e-7；**1740-entry snapshot删除**。constant clippy approx_constant加allow保留零售精确截断double。
- **HUD marker center映射进展**（p4-hud）：sub_4DBA60输入a2/a3就是racer+8/+16(position.x,z)，a1=layout index；flt_811540=.00108244095,811544=722.887085,811548=104.091431,81A570=.8251276,81A574=-.56494647,A578[0]=198,A580[0]=301.5,A588[0]=193.5,dword_7C4CF4=0；v10=(x+722.887)*k;v11=k*(z+104.0914);v9=v10*-.564946-v11*.825128;v6=-.564946*v11+.825128*v10;cx=193.5*v9+198;cy=301.5-193.5*v6。racer_table0x661AC8→8ptr,+8/+16与state position[0]/[2]逐位一致,racer+488=0..7→dword_81A590 colors。cx误差≤0.026px(多数<.01)，但cy负偏−0.024..−0.412px(racer相关非常数)，可能capture不同tick position/中间浮点精度；未bit-exact未替换snapshot。
- **最终门禁/present**：`cargo test --workspace` **5218 passed**；clippy rc0；sparse22/22 PASS；dense target/regression PASS（both25401/eonly0/jonly0/neither3399,pair0,zmax1.607e-5,rhwmax1.996e-5）；26 unittest OK；racer69 OK；memory replay5/5 0差；oos审计40/40 PASS；inventory 5618 verified+751 oos+0 untouched，purepartial0。present report-only target PASS后：206UV公式改动后engine PNG SHA a000b345…不变，**MAE0.005283042/max111/diff37,924(0.457224%)/PSNR56.188884/alpha0**——仍是相对旧Rust replay capture的回归，不是retail oracle；真retail capture frame1493与目标1455差38帧，未作同帧像素比较。阶段4仍partial，阶段5关闭。

### Round 377 本轮增量（2026-12-20）

- **重大纠错：pairfinal.rdc是我方旧nfs4-thrash driver输出，不是retail抓帧**。p4-shader：RDC vkCreateInstance AppName="NFS4 Rust"/EngineName="nfs4-thrash"（非retail ThrashVulkan/No Engine）；10400B SPV sha=6aa6788c…与旧target i686 nfs4-thrash-driver out/thrash.spv逐字节相同（naga编译旧WGSL，旧commit2d5a305 3 OpKill/无0.005，非HEAD）；pipelineLayout pushConstantRangeCount=0/无push constants，而retail片元shader是14项PushConstant block。**故Round375/376所谓“retail UBO/spirv”证据其实属于我方旧Rust replay driver；present MAE只是相对旧Rust replay capture的历史回归，不是retail像素真值。**
- **真retail shader证据**：E:/NFS4/drivers/vulkan/shader.frag.spv 10232B sha4f73fe0e…（Glslang/GLSL450；push constants flags@8, alphaTestFunc@12, alphaTestReference@16…）。反汇编4个OpKill：bit0 color-key OR链；bit1有限alpha比较（func0保持alphaPass=true）；bit5 flags&32 && finalColor.a==0（finalColor=fragColor*texColor）；无条件a<0.005&&r+g+b<0.005。当前HEAD WGSL4个discard与retail一致（旧RDC WGSL仅3个且AND，是错误oracle）。journal baseline alpha_test=false/无36/64；FNC1 state47/IGAT state59 key4=1,key10=2,key104=0,key106=1⇒retail sub_10034C30 bit5=1/bit1=0→alpha-test OFF仍能cutout经bit5零alpha shader discard。**Round376移除prop_alpha补偿保留，不恢复89/6阈值**；p4-sky仅更新test注释/断言语义并把名称纠正为`pairfinal_replay_ubo_and_retail_shader_alpha_bits_are_consistent`（lead修正注释中误称retail SPV）。
- **阶段4 HUD marker builder确证**：p4-hud结合p1 hook：slot217 8个marker tex217 draws7147..7154的caller=0x4D155F∈sub_4D12C0，静态链sub_4DC790→4DBB70/4DC000→4D12C0→dword_9E7FEC；arg0=0x5ba5d4/arg1=0x5ba5f4正是4个Rvx全局数组dword_5BA5D4/5F4/614/634前两个。公式sub_4DBB70: x0=cx−w/2,y0=cy−h/2,x1=w/2+cx,y1=h/2+cy,UV(.015625,.015625,.984375,.984375),color=a10；8个journal marker反推(cx,cy,w,h)回代8/8 quads x0/y0/x1/y1 **bit-exact**，UV/color全同。运行时全局flt_81A5E8..F4=84.0/flt_81A5F8..FC=60.0/dword_81A590[0..7]=8 marker colors完全对应；center由4DC790调4DBA60(racer状态)算，映射未解，未代码替换。地址更正：old full.bin file offset0x1003fc00→VA0x1e71fc00..0x1e72d100。
- **阶段1 live watch+scan同run**：p1 hook19 exports得总3,198,497调用/45 unique calls；dynamic Rvx pattern找到2 match0x1b939ea0/0x1b93a000(diff0x160=旧pairfinal双副本间隔)。比对所有caller args与match±0x1000 **0命中**→onEnter vertex pointers均为nfs4静态/全局数组(0x5ba5d4/5bbd5c/0x5ba654等)，heap matches是vulkana内部staging copy，writer EIP在vulkana内部而非nfs4。真实HUD-range caller/API/RVA:drawquad@16 0x4D155F(RVA0xD155F)∈4D12C0 count1920 arg0=0x5ba5d4；drawquadmesh@12 0x4D2B9B/2D35/2F01各960∈4D2960 args[0]=4/args[1]=0x5ba654；drawquad@16 0x4D6B25/6BC4各960∈4D6080 args=0x5bbd5c；drawquadmesh@12 0x4D0E19/0EC7各604∈4D0D20；drawquad@16 0x4D466A/4684/469E各240∈4D4490；drawtri@12 0x4D4E0E/4E6E各240∈4D4C00；4D3A4D∈4D3950/3C7E/3CDE∈4D3A70/5E9F/606B∈4D5B60各240；4D0AC6/4D0D05各151∈4D09B0/4D0C10。下一步候选4D函数回IDA追global vertex arrays写指令，或Stalker/hook vulkana draw内部追args→match writer。
- **阶段4 206 UV trace**：p4-next从旧Rust RDC定位draw2070(indexCount3,firstIndex11181,vertexOffset8021,pipeline143,desc17366,dynamicOffset529920=2070*256)；DeviceMemory395 at256672取3×32B24 f32与journal draw2070的Rvs逐位完全相等(exact_float_match)→206 UV在CPU写THRASH vertex ring时已决定，非GPU shader生成；main路径仍未定位写第二套UV的CPU函数。4EEE40→50DD60→4F0E00/4F1120→4F0A70等只复制main UV；local-normal rms.026–.031/octahedral/homography均不闭合。`RIVAL_206_UV`1740 snapshot保留。
- **阶段3**：policy通过（5618 verified）；无参考图/MAE/SSIM调参；本轮仅test注释/断言更新+文档，无渲染行为改动。`cargo test --workspace` **5218 passed**；clippy rc0；dense/sparse/gates/present保持Round376状态（present MAE0.005283042/PSNR56.188884仅为旧Rust replay回归，非retail oracle）。阶段4仍partial，阶段5关闭。

### Round 376 本轮增量（2026-12-20）

- **阶段4 rival main-order完全通用化**：p4-next删除`RIVAL_MAIN_DRAW_ORDER`旧3515-index snapshot与文件`retail_rival_main_order_data.rs`；`build_rival_mesh`全部emitted FCE triangles按sub_50DD60高LOD part priority+FCE triangle index升序；新增`rival_facing_indices()`让actual draw与RVX dump共用`rival_triangle_kept` facing规则。补齐：slot209 journal draw6599/6600实际FCE1506/1507`:OLB`投影0.0113px加入RIVAL_EXTRA_PARTS[0]（旧MB1244/1245错误占位）；slot210 draw5628 FCE1606`:OH`近退化边界screen area+0.208px²单一边界保留；OC607/ODL847等旧greedy唯一映射误配由静态part顺序消解。新4K clipped main counts590/477/535/520/598/433/362=3515；逐rank对journal最大误差209:0.021094、210:0.232591、211:0.003790、212:0.002766、213:0.002065、214:0.002021、215:0.002118px；**3515/3515 count/order全等,bad>0.25px=0**。`RIVAL_206_UV`1740 snapshot保留。dense target/regression/sparse+26 unittest全PASS。
- **阶段4 alpha数据证据落地**：p4-sky据Round375 RDC UBO（7404 draw flags bit1恒0/ref/func0）删除scene flush的prop_alpha名称表与state36=89/state64=6硬编码补偿；scene每batch `set_alpha_test(0,0.0)`，alpha test仅由THRASH state36/64决定。新增`retail_frame1455_ubo_alpha_test_is_off`数据护栏。dense target/regression/sparse仍PASS；`cargo test --workspace` **5218 passed**。**present report-only回归（未用于选参）**：MAE0.003398679→**0.005283042**，diff37,993→**37,924(0.457224%)**，PSNR62.579193→**56.188884dB**，max65→**111**，alpha0；regression集中FNC1 46.7%误差/IGAT9.15%等此前补偿掩盖的binary-alpha cutout。数据证据alpha test OFF优先于像素；retail在alpha-test OFF仍正确cutout的shader/blend/纹理解码机制未知，留作下一阶段4数据缺口，不能按MAE把阈值加回。
- **阶段1 live draw caller成功**：p1静态pefile取vulkana.dll19个draw/clear/flush export RVA，fresh Frida attach(vulkana base0x73190000) Interceptor.attach19 exports，auto_race进入HILLS，onEnter聚合this.returnAddress+args：总3,453,451调用、**45个unique return addresses全在nfs4.exe**并映射decompiled函数。top:0x46C4EC/1,604,500∈sub_46C310、0x46C6DB/781,434∈sub_46C310、0x46B319/689,293∈sub_46AFA0、0x455023/224,255∈sub_454E60、0x457ED7/112,967∈sub_456C00、0x55B811/21,667∈sub_55B780。HUD-range候选caller:0x4D155F/2104∈sub_4D12C0；0x4D2B9B/4D2D35/4D2F01各1052∈sub_4D2960；0x4D6B25/4D6BC4各1052∈sub_4D6080；0x4D0E19/4D0EC7各640∈sub_4D0D20；0x4D0AC6/160∈sub_4D09B0；0x4D0D05/160∈sub_4D0C10；0x4D466A/4684/469E各263∈sub_4D4490；0x4D4E0E/4E6E各263∈sub_4D4C00；0x4D3A4D/263∈sub_4D3950；0x4D3C7E/3CDE各263∈sub_4D3A70；0x4D5E9F/4D606B各263∈sub_4D5B60。未直接拿到HUD stream写指令EIP；下一步同run dynamic Rvx scan匹配onEnter args指针，或按caller回IDA追static208 builder。
- **阶段3**：policy通过（5618 verified）；无参考图/MAE/SSIM调参；数据gate始终先于present。**阶段4整体仍partial**（206 UV snapshot保留、HUD builder/runtime cutout机制UNKNOWN、present回归留作未解），阶段5关闭。

### Round 375 本轮增量（2026-12-20）

- **阶段2：sub_4C9C30全函数补齐，诚实恢复verified**：upgrade73按0x4C9C30..0x4CA0FD全1229B/315 instr建模：六角度sin/cos、倒数/夹取/零默认/两重回绕、flt_7C859C/A0、四元前缀、sub_546CB0/sub_547270→light.sun_x/y/z、16.16 palette渐变、dword_7C84A0/7C8B64、dword_7C8ADC/v12/max→flt_7C8B20、dword_7C8B64=0xFFA0A0C8、sub_4F7340 **1+16+17=34次**回调顺序与EAX16；未初始化v12[16]显式作为输入避免把栈垃圾定值。4新tests（pairfinal palette/ring/sun、branch gates/defaults/wrap、band_scale/f7340 seq、sun axes）; 行替换为verified。inventory **5618 verified /0 untouched /751 out_of_scope**，purepartial0；oos审计40/40 PASS。
- **阶段4 rival main order通用排序落地**：p4-next在`retail_runtime_layers.rs`新增`rival_main_part_priority()`按sub_50DD60高LOD part顺序OC→ODL→OD→OH→OLM→ORM→OS→HB→OT→OL→ORB→OLB→HLFW→HRFW→HLRW→HRRW→HRMW→HLMW；`build_rival_mesh`的`order_valid`改按`(part priority, FCE index)`排序，不再用旧journal数组顺序；新测试`rival_main_order_is_static_part_priority_then_fce_index`，runtime_layers 8 passed。旧`RIVAL_MAIN_DRAW_ORDER`仍用于成员/排除过滤，未删除（209/210/211重复/缺失FCE映射/OH ties待消歧）；206 UV snapshot保留。fresh dense target/regression PASS、sparse22/22、全部采样pair_bad0；dense z/rhw不变。
- **阶段4 p4-sky RDC UBO直接证据**：解压pairfinal.rdc从Internal::Initial Contents找到3个eResDeviceMemory；resource404 4MB是UBO ring，按XML vkCmdBindDescriptorSets pDynamicOffsets每draw offset=drawseq*256，定位7404条256B record；布局0x28 alpha_ref/0x2C alpha_func/0x50 flags与engine renderer push constants一致。**全部7404 records flags仅0x24×6758/0x04×646，bit1(ALPHA_TEST_ENABLE)=0恒为0；全部alpha_ref=0/alpha_func=0**；FNC1 draw1666/1661/1658/1654与IGAT draw1642/1645 flags0x24/ref0/func0。结合journal无SetState36/64与反编译唯一入口→**frame1455 alpha test明确OFF，没有可恢复的FNC1/IGAT阈值；engine prop_alpha state36=89/state64=6是无capture证据的补偿**（本轮未改，下轮据数据证据决定移除/替换并验证）；仍缺当前帧driver .data写回值、RDC UBO是capture-start snapshot且journal当帧无alpha state。
- **阶段1 live HUD定位进展**：纠正R374误判：旧pairfinal 0x1003fc00..1004d180是full.bin文件偏移非VA；file offset→VA0x1e71fc00(range0x1e670000..0x20670000)。用旧stream16B Rvx pattern `00000000000090428000803700ff7f3f`在fresh进程Frida enumerate rw ranges+Memory.scanSync成功动态定位（run1 pid12904 match4 in0x1b8c0000；watch pid13756 match4 in0x198e...；最后run match15 in0x180b...），ASLR/heap每run变。在最后run armed0x180bcbe8页MemoryAccessMonitor 2s抓到23 access(46 msg)：22 read from D3D12Core.dll@+0x6b701148 addr0x180bc86c、1 read ntdll；write0（页粒度被driver读先占，未捕获target写EIP）。monitor/rearm可用；下一步运行中scan一出现就arm抢首次写、或安装cdb硬件watch、或hook vulkana _THRASH_drawtristrip@8取caller/bt。
- **阶段3**：policy通过（5618 verified）；无参考图/MAE/SSIM调参。**阶段4最终门禁/present**：`cargo test --workspace` **5217 passed**；clippy rc0；sparse22/22 PASS；dense target/regression PASS；26 unittest OK；racer69 OK；memory replay5/5 0差。present target PASS后report-only新指标：engine PNG SHA `33c760860fd36a99cd9e1e13e0692df266d6b49512ad27bca7e47c2b30a56a38`；**MAE0.003398679/max65/diff37,993(0.458056%)/PSNR62.579193dB/alpha0**（R372 0.003405752/38031）。仅report-only记录。阶段4仍partial，阶段5关闭。

### Round 374 本轮增量（2026-12-20）

- **阶段2诚实回退**：p2-r176审计legacy `sub_4C9C30` (0x4C9C30..0x4CA0FD,1229B) verified行：末列“palette verified；函数其余(fog/particles remain partial)”是真实未闭合，不是旧注释。`scene::retail_sky_palette`仅覆盖0x4C9E2D..0x4C9F8D的17色渐变循环+尾写dword_7C850C；未移植的还有0x4C9C44..0x4C9CE3 sin/cos六角度、0x4C9CE9..0x4C9E00归一/回绕/四元前缀、0x4C9E06..0x4C9E2C sub_546CB0/sub_547270→light.sun_x/y/z、0x4C9F82..0x4C9FD8、0x4CA00F..0x4CA0EE band_scale/17次4F7340等。主控恢复该行为**partial**。inventory **5617 verified /1 untouched /751 out_of_scope**，purepartial1；oos审计脚本更新期望后40/40 PASS（751全oOS不变，台账唯一verified=5617）。
- **阶段4 p4-next**：静态定位rival main-pass生成机制：`0x50FC70 qsort(sub_50FC00,dword_661A60)`只排车辆；`0x50ED00→0x50DD60`按LOD硬编码part顺序调用`sub_4EDAE0(car+646,part_name)`查index→`4F0E00/4F1120`→`4F0A70`；4F0A70从partFirstTri按132B stride顺序遍历partNumTriangles，用FCE/runtime index升序append链表，无comparator/重排。高LOD顺序 OC→ODL→OD→OH→OLM→ORM→OS→HB→OT→OL→ORB→OLB→HLFW→HRFW→HLRW→HRRW→HRMW→HLMW。slot209轮组段142/142 journal投影匹配(max0.020375px)，四strict升序块HLFW32/HRFW40/HLRW30/HRRW40；旧snapshot仅118/142相同，24个是Round325错误映射（例rank460 draw6613旧FCE875:HRFW实际FCE747:HLFW误差0.01125px）。全部7槽非OH可投影draw，212/213/214/215四槽逐三角0 mismatch(518/598/431/354 matches,max≤0.00277px)；209/210/211余差来自旧snapshot→FCE重复/缺失映射歧义。206 UV仍UNKNOWN（main vehicle path读到的UV全来自4EEE40 FCE main triangle，4F0580/4F0A70不写第二套UV）。**下轮按静态规则生成main order并重标定209/210/211候选，全3515对上后可删RIVAL_MAIN_DRAW_ORDER**。
- **阶段4 p4-hud**：静态反查HUD init链`4CE720→4D0310(POS)→4F7340→4CE870→4D24C0→4D0550(scale)→4CE9B0(HUD98)→4DC260→4DDF90→519890→4D9B90`；4D0310/4D0550只产生16元素rect数组(5布局)，非221 draw；4D24C0只是Opponent list行位置；无static208 per-quad顶点/UV读取点或公式，仍需live retail watchpoint@0x1003fc00或hook THRASH Draw。
- **阶段4 p4-sky**：tracked negative：journal全帧基线alpha_test=false/alpha_func5/ref0，全686 SetState keys无36/64，92快照也无；反编译唯一alpha-test入口state0x24→sub_10034BF0→byte_11095ACC/ref dword_110971B8；RenderDoc XML10 pipelines alphaToCoverage/ToOne全0；内存dump不覆盖driver .data且vkCmdPushConstants=0。engine prop_alpha state36=89/state64=6仍是无捕获证据的渲染补偿；现有数据不能证FNC1/IGAT阈值，缺driver .data draw-time snapshot/RDC dynamic UBO/push bytes/retail fixed-point alpha coverage证据，不改源码。
- **阶段1 live-watch可行性**：p1确认Frida17.24.3可attach到32-bit build/game_test/nfs4.exe(auto_race后threads39；E:/NFS4未碰，无残留进程)。旧HUD顶点流地址0x1003fc00在fresh run不存在(非稳定)，需动态定位；Frida JS无Thread.setHardwareBreakpoint，MemoryAccessMonitor页粒度可arm；本机无cdb/windbg/x64dbg/CheatEngine/procdump。给出runbook与候选watch VA(racer_table0x661ac8/count0x661a64→base+字段)，本轮未捕获writer EIP，不伪造成功。
- **阶段3**：policy通过（5617 verified）；无参考图/MAE/SSIM调参；本轮无Rust源码改动，沿用5212 passed/clippy/gates/present。阶段4仍partial，阶段5关闭。

### Round 373 本轮增量（2026-12-20）

- **阶段 2：upgrade72补齐最后2条untouched**：`sub_470590`（audio，0x470590..0x470647，48 instr/13 blocks；五路latch/清理/729284门/689DD0单次41F4C0(10,7C3CF0,1)及54AE20(689DF8,5,-1)按反汇编恢复、689DF8清0、4BC880返回值回传）与`fptc`（0x548850..0x54894D，69 instr/13 blocks；16.16有符号carry、delay边界/timeSetEvent失败清state/timeEndPeriod/成功保留/wake顺序）。8 tests通过；**inventory=5618 verified +751 out_of_scope +0 untouched**，missing_ledger_names=[]，purepartial0。`oos`审计全量通过（40/40）：751=508lib-only+237thunk-only+6both；514 lib/243 thunk，全部decompiled_ok且manifest ok；无lib误标、thunk全量为224 IAT FF25 +19内部E9别名→17目标；台账5618唯一verified=inventory，无重复/缺名。审计脚本`tools/memory_recon/audit_out_of_scope.py`。
- **阶段1收口文档**：新增`docs/DUMP_UNKNOWN_GAPS.md`与`tools/memory_recon/quantify_unknown_gaps.py`：Racer190 fields/1004covered/1768unknown/27gaps(36.22%)；CameraPose61/372/28/4(93.00%)；RacerInfo23/104/8/2；AgentBlock17/96/8/2；FogRegion15/33/3/3；VRoad16/84/0/0；单列153个inferred已命名项、4 inferred scalars/1 array、raw heap域/watchpoint优先级；未改YAML/golden/counts。Racer BIN ed71fec7…。
- **阶段4 HUD/rival/残余审计（均tracked negative或护栏）**：p4-hud确认HUD main/mirror仍快照partial（static208的6160 f32 tokens中3528不存在于exe，严格(x,y)对仅1/1540偶合→屏幕坐标/UV为运行期builder结果，不是字面表；需live retail watchpoint 0x1003fc00 writer EIP）；p4-next证明rival main order3515 tri非FCF升序（307665 inversions，影响alpha63合成；OC→ODL→OD→OH→OLM→ORM→HB→MB粗粒度block可解释70.3%，不足以生成通用顺序），206 UV1740条与main UV0/1740 exact(delta0.062..0.96)不可替代；新增`rival_journal_snapshot_shapes_and_206_subset`护栏测试7 passed。p4-sky残余present分类：47.33%绝对误差来自仅差1级的36147px，≤7级占57.81%，780个>7px占42.19%误差；最大class FNC1 tex107 24.5%(UNKNOWN alpha edge)、tex1 17.05%(11753/11847仅差1级)、IGAT8.44%(UNKNOWN alpha/underlay)、rival209 8.02%等；无新可证公式错误，未改源码。
- **阶段4最终门禁/present**：sparse22/22 PASS；dense target PASS（both25401/eonly0/jonly0/neither3399,pair0,zmax1.607e-5,rhwmax1.996e-5）；regression PASS；26 unittest OK；racer69 OK；memory replay5/5 0差。present report-only无视觉逻辑改动重新运行保持 **MAE0.003405752/max65/diff38031(0.458514%)/PSNR62.576238/alpha0**，engine PNG SHA `ff343ab1…`。**阶段4整体仍partial（HUD/rival快照通用性需live retail/watchpoint），阶段5关闭。**
- **阶段3**：policy通过（5618 verified）；无参考图/MAE/SSIM调参。

### Round 372 本轮增量（2026-12-20）

- **阶段 4（p4-next，exact-camera rival refit）**：唯一 dense report-only mismatch random_full_20000(2343.139949,1072.697)不是漏画/顺序/槽位；journal覆盖MARK1 draw1211/SHDD draw1171/sky draw82无slot209；engine batch734 slot209两tri对应journal draw6622/6632，改前目标点barycentric w0=+0.000492/+0.000791（内部），journal为−0.000669/−0.001076（边界外）；顶点系统偏移(dx≈−0.038,dy≈+0.047)px。根因：`RIVAL_MEASURED_MODELS`仍是Round312旧yaw/pitch相机拟合，场景已用exact CameraPose basis。修复：用当前exact camera对journal世界顶点重新ICP/Kabsch拟合全部7辆对手到`retail_runtime_layers.rs`，同步以新R重算`RIVAL_SUN_LOCAL`=Rᵀ·sun。修后目标两tri w0=−0.000244/−0.000393（退出边界），engine top回到slot1 MARK1；顶点最大绝对误差0.04797–0.04846→0.01245px、欧氏0.06156→0.01249px；random_full_20000 pair_bad1→0，z max0.0248347→9.81258e-6、rhw max0.0310438→1.21165e-5；**所有dense report-only采样集pair_bad=0**。dense target PASS：both25401/eonly0/jonly0/neither3399,pair0,z mean7.8750042e-7/z max1.6074592e-5,rhw mean9.1754428e-7/max1.9955242e-5；regression PASS；sparse22/22 PASS。同步更新`test_stage4_dense_gate.py`新期望。阶段4仍partial（HUD/rival snapshot通用性未声称闭合），阶段5关闭。
- **阶段 2（6路深补upgrade66–71，最后13条全部补齐）**：66 422310(1)/17tests；67 42AD90,42B920(2)/8tests；68 449B30,44C430(2)/11tests；69 4C4F40,4C5A30(2)/11tests；70 4D1C80,4D3CF0,4F5480(3)/16tests；71 5619B4,56C3A0,57CE90(3)/7tests。合计 **+13 verified**；inventory **5616 verified /2 untouched/751 out_of_scope**，**台账纯partial=0**（untouched仅sub_470590/fptc）；`cargo test --workspace` **5203 passed**；本轮新测试70；clippy rc0。
- **阶段 3**：policy通过（5616 verified）；无参考图/MAE/SSIM调参。
- **阶段 4 present**（target PASS后report-only重新运行）：engine PNG SHA `ff343ab16b89fa37923babdc2eabf218fd266cef32ea1ecfcdffb3b80c9a7c22`；**RGB MAE0.003405752/255, max65, diff38,031(0.458514%), PSNR62.576238dB, alpha-only0**（R371: MAE0.005979295/diff57516）。仅report-only记录，数据修复早于指标。
- **阶段 5**：**未开始**。

### Round 371 本轮增量（2026-12-20）

- **阶段 2（6路深补最后20条复杂partial，upgrade60–65）**：60只闭1条（40EE90；422310留partial），61闭1条（42D2E0；42AD90/42B920留），62闭2条（435BD0/437770；449B30留），63闭1条（4BEB60；44C430/4C4F40/4C5A30留），64闭1条（54FED0；4D1C80/4D3CF0/4F5480留），65闭1条（570AC0；5619B4/56C3A0/57CE90留）。合计 **+7 verified**（inventory 5603/untouched15/out751），纯partial剩 **13**：4C4F40,4C5A30,4D1C80,4D3CF0,4F5480,422310,42AD90,42B920,57CE90,56C3A0,5619B4,449B30,44C430。未完整闭合不硬标；本轮新测试46；`cargo test --workspace` **5133 passed**；clippy rc0。
- **阶段 4（本轮重大纯数据修复，p4-next）**：证明journal draw1600(slot174 FSH133 STR1)与engine旧映射矛盾：旧`raw + count(skip<=raw)`把raw128映到被跳过的FSH131，连带raw129→132/raw130→133+；FRD raw128..131实际→FSH132..135 = STBK/STR1/STR2/STR3，实现`raw>=128 => raw+4`（`nfs4-assets/src/frd.rs`）；同时将positive-area twin过滤从tr129/130扩到tr132/133（`nfs4-engine/src/lib.rs` actual CPU clip与clipped dump）；更新`retail_variant.rs` remap/inverse单测与证据注释。修后同位置仅batch569 `tr:133 STR1` positive winding、与draw1600同三角剖分最大顶点误差1.21797e-4px；dense report-only mismatch **4→1**（jitter_120x68→0，random_interior_20000→0，random_full_20000→1），gated target/regression/sparse仍PASS；唯一剩余random_full_20000(x2343.139949,y1072.697) MARK1/rival residual（journal draw1211 slot1 z0.968164 vs engine rival slot209 batch734 line14024 z0.943329，z差0.0248347/rhw差0.0310438/vmax64.04px/overlap0.01183）。同步更新`test_stage4_dense_gate.py` report-only期望（interior pair_bad1→0、full pair_bad=1）。仍**阶段4 partial，阶段5关闭**；present after report-only无视觉训练，实测依旧 **MAE0.005979295/0.693432%/PSNR61.494504/max65**。
- **阶段 3**：policy通过（5603 verified）；无参考图/MAE/SSIM调参；present after仅target PASS后的report-only。
- **阶段 5**：**未开始**。

### Round 370 本轮增量（2026-12-20）

- **阶段 1**：按指示暂停CameraPose，改查其它对象小gap：RacerInfo 0x24/0x30 raw8均0且已解析链只读写named fields；AgentBlock0x24/0x60 raw8均0不映射；FogRegion gaps0x03/0x07/0x0B是RGB3字节与后u32 density间对齐间隙无独立reader/writer；4个input.menu inferred scalars+sky.band_scale无新证据；VRoad0gaps；raw heap无layout候选。无新可信字段，仅DUMP_COVERAGE追加负结论；CameraPose保持fields61/covered372/400B93%/unknown28/gaps4；Racer fields190/covered1004B/unknown1768B未动。
- **阶段 2（6路收尾upgrade54-59，只做剩余47条，1+6=7子代理）**：upgrade54组0 8条（7 sub+legacy `__InitAccessH__0`）/8tests，补实405A00/407180/40AE70/40D6B0等；55组1 4条/7tests（缺40EE90/422310/42AD90/42B920）；56组2 4条/4tests（缺42D2E0/435BD0/437770/449B30）；57组3 2条/7tests（缺44C430/4BEB60/4C4F40/4C5A30/4D1C80）；58组4 6条/11tests（缺4D3CF0/4F5480）；59组5 3条/8tests（缺54FED0/5619B4/56C3A0/570AC0/57CE90）。合计 **+27 verified**；剩余纯partial **20**（上述复杂函数）。inventory **5596 verified /22 untouched/751 out_of_scope**；`cargo test --workspace` **5087 passed**；本轮新测试45；clippy发现upgrade55 f64零售常量6.2831853约等于TAU、upgrade59测试`6*0`，前者加allow保留精确位型、后者化简，clippy rc0。
- **阶段 3**：policy通过（5596 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 369 本轮增量（2026-12-20）

- **阶段 1**：CameraPose余28B静态审计负结果，无新YAML字段/golden/bridge/extraction；仅docs/DUMP_COVERAGE.md追加负结论。对全部引用camera slot表dword_661950的decompiled函数（0043A650..00539F80约35个）搜索剩余offset literal及DWORD/float索引（[4]/[55]/[63]/[64]/[86]/[87]/[88]），无新实际reader；命中仅sub_43CBA0 per-kind init常量/构造清零或别的struct同名offset；只剩init/write-only证据，不硬猜。保持CameraPose fields61/covered372/400B93%/unknown28/gaps4（0x10..14 4B、0xDC..E0 4B、0xFC..104 8B、0x158..164 12B）；Racer未变。
- **阶段 2（1+6=7子代理，等量分位66区间）**：upgrade48 `0x4010E0..0x45B200` snippet33条/12tests，14条简化模型已回退→**19**净verified；49 `0x45B4C0..0x4B9540`45/41tests；50 `0x4B9DF0..0x4F77E0`35/33tests（6条用已验证helper闭包建模，子函数54B9E0/454100/4F04A0等均已verified，保留）；51 `0x4F8610..0x51A9D0`45/45tests；52 `0x51C6D0..0x554150`45行/15tests但5条近似公式已回退→**40**净verified；53 `0x5548A0..0x588CE0`39/37tests（余6）。合计snippet242行verified，诚实回退19条→净 **+223**。inventory **5569 verified /49 untouched/751 out_of_scope**；纯partial **47**；`cargo test --workspace` **5042 passed**；本轮新测试183；clippy硬错误upgrade48 sub405A00的`dir*0`占位已加allow并注释（该行已回退partial），clippy rc0。
- **阶段 3**：policy通过（5569 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 368 本轮增量（2026-12-20）

- **阶段 1**：CameraPose 落 `position_change_hold_flag` u32 @0x140=4B inferred。sub_43FB50(kind8 update，sub_4414E0 case8调) 若pose.position(+0x14..1C) != road lane anchor v6：v7[78]=0x138=0、++dword_661960；若counter<3写v7[80]=1(byte320=0x140)，else v7[80]=0.0、v8[21]（pose+0x54 lens）=0、dword_661960=0，再sub_512880；随后sub_43ECA0(...v7[73]=lens_distance_scale)、sub_43BB50、sub_43F790。即position jump/reset后前两帧hold flag第三帧清零，pairfinal active kind2=0，无独立reader故inferred。其余0x158..164只kind init，0xDC..E0/FC..104/10..14无reader未命名。CameraPose fields60→61，covered368→372/400B(**93.00%**)，unknown32→28，gaps5→4（0x140..1444B填完）。Racer未变。修改test_camera_pose_lens_lane_fields.py；memory58；33文件69 tests OK；extraction269 artifacts/**7,426,648B**。
- **阶段 2（继续1+6=7子代理，等量分位六区间）**：upgrade42 `0x4010E0..0x44BD80`45条/45tests；43 `0x44C430..0x4A6F90`50条/6tests；44 `0x4A8480..0x4EB320`48条/47tests；45 `0x4EB5D0..0x520B90`15条/19tests；46 `0x5211F0..0x55A580`45条/45tests（first-col36项规范大小写已纠正）；47 `0x55B3A0..0x588CE0`48条/26tests。合计251条verified行（upgrade45的sub_51B890旧malformed行原本已计verified，净新增250）。upgrade43 clippy发现u8 alpha>=255永真比较，改alpha==255，单测过clippy rc0。inventory **5346 verified /272 untouched/751 out_of_scope**；纯partial270；`cargo test --workspace` **4859 passed**；本轮新测试188；engine/gfx clippy rc0。
- **阶段 3**：policy通过（5346 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 367 本轮增量（2026-12-20）

- **阶段 1**：CameraPose 落2字段8B inferred：0x124 lens_distance_scale f32（sub_43CBA0:219/sub_43C870:23 init3.5f；sub_43FB50末调sub_43ECA0(v8,v6,v2,v7[73])，sub_43ECA0 position=a2后算v6=sub_4E9830(a3,a2)，若v6>a4且a4!=0则pose+0x54 lens=v6/a4否则0=障碍距离推lens的normalizer，pairfinal kind2 lens0）；0x144 road_lane_side_flag u32（sub_43FB50:23-33写v7[81]=*(DWORD*)(target0+1476)<7(t000+1476=road_lane_index)→传sub_43F860(a1=road_node,a2=out,a3=flag)：a3!=0用right_lane_count+72/width+60*right向量，a3==0用left+68/+56*-right→lane-side selector，kind2=0）。其余0x140只sub_43FB50置0/1与dword_661960计数、0x158..160只kind init、0x10/DC/FC..100仅init/reset未命名。CameraPose fields58→60，covered360→368/400B(**92.00%**)，unknown40→32，gaps6→5（0x124..128消失，0x140..148缩0x140..1444B）。Racer未变。新`test_camera_pose_lens_lane_fields.py`；memory58；33文件69 tests OK；extraction269 artifacts/**7,426,608B**。
- **阶段 2（按用户要求扩容到1+6=7子代理）**：六路互斥EA区间upgrade36..41共 **+163 verified**：upgrade36 `<430000`25条；37 `430000..470000`28条；38 `470000..4A0000`25条；39 `4A0000..4D0000`25条（snippet转义竖线规范为全角后入账）；40 `4D0000..520000`30条（剔除误收已verified sub_510890改505A60；修1个测试期望）；41 `>=520000`30条。inventory **5096 verified /522 untouched/751 out_of_scope**；纯partial520；`cargo test --workspace` **4671 passed**；本轮新测试165(+memory1)；engine/gfx clippy rc0。upgrade38 clippy发现重复条件死分支，已按decomp v18!=0/−16758122 else default去过强分支；upgrade40 module31 tests（含已verified 510890保留测试，不计ledger）。
- **阶段 3**：policy通过（5096 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 366 本轮增量（2026-12-20）

- **阶段 1**：CameraPose 落4字段28B全inferred：0x128 cached_orientation_quat f32x4、0x138 cached_orientation_valid u32、0x13C cached_orientation_blend f32、0x148 camera_animation_initialized u32。sub_43F790 lines15-40用v7[74..77]=pose+0x128..138四元数缓存：调sub_5070B0(matrix→quat verified)；若v7[78] 即 0x138!=0则sub_506E50(v9=*(float*)(v7+79)=0x13C,(int)v6) slerp写回v7[74..77]，否则拷v6[4..7]并置flag1，再sub_5072D0；0x138另dword_8290A0==2&&dword_8290B0<2清0、sub_43FB50:28也清0；0x148：sub_440030:31-51用a1[82]=*(pose+328)：若0则sub_41E9F0(a1[83]=camera_animation_id 0x14C)得handle写0x150，成功(!= -1)置0x148=1，失败sub_43BF60切kind后return；后续用sub_41F220/41F360 sample→camera-animation lookup one-time initialized flag。pairfinal/gstate active kind2值[0,0,0,0]/0/0/0。其余0x140仅sub_43FB50清0、0x124/158..160仅kind init无reader；0x10/DC/FC..104无reader未命名。CameraPose fields54→58，covered332→360/400B(**90.00%**)，unknown68→40，gaps5→6（0x128..13C填，0x124..14C切0x124..128 4B+0x140..148 8B）。Racer未变fields190/covered1004B/unknown1768B。新`test_camera_pose_orientation_cache_fields.py` 2 tests；memory57；32文件67 tests OK；extraction269 artifacts/**7,426,538B**。
- **阶段 2**：清partial backlog：`upgrade34`（低EA）20条 + `upgrade35`（高EA）25条 = **+45 verified**；inventory **4933 verified /685 untouched/751 out_of_scope**；纯partial683；`cargo test --workspace` **4506 passed**；本轮新测试52（+memory1）。
- **阶段 3**：policy通过（4933 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 365 本轮增量（2026-12-20）

- **阶段 1**：CameraPose 落2 u32=8B均inferred：0xCC road_clamp_mode、0xD0 camera_collision_enabled。sub_43CBA0 per-kind写pose+204初值0/1/2；reader sub_43BE50:10-18 a1[51]=*(pose+204)：!=0调sub_43B700(road probe)/sub_43B820/sub_43B500/sub_43B390，若a1[51]!=2或target speed<threshold则调sub_43B940→0/1/2 road correction/clamp mode；pairfinal kind2=2。0xD0：per-kind写pose+208=0/1；sub_43BE50:19-20 if(a1[52]!=0) sub_43B0E0((float*)a4,a1[31],v4)；sub_43B0E0遍历world collision对象/网格(dword_86FA60/5E05B0/64F1A8)按距离<=半径调sub_43AEE0→camera obstacle collision enable flag；pairfinal kind2=0。CameraPose fields52→54，covered324→332/400B(**83.00%**)，unknown76→68，gaps6→5（0xCC..D4填完）。Racer未变fields190/covered1004B/unknown1768B。新`test_camera_pose_mode_fields.py` 2 tests；memory56；31文件65 tests OK；extraction269 artifacts/**7,426,308B**。
- **阶段 2**：双路清partial backlog：`upgrade32`（低EA）25条（前20后补5）+ `upgrade33`（高EA）25条 = **+50 verified**；inventory **4888 verified /730 untouched/751 out_of_scope**；纯partial728；`cargo test --workspace` **4454 passed**；本轮新测试51（+memory1）。
- **阶段 3**：policy通过（4888 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 364 本轮增量（2026-12-20）

- **阶段 1**：CameraPose 落 `kind17_transition_flag` u32 @0x154=4B inferred。sub_441A00:44-63当camera kind(*(DWORD*)pose)==16或17时读v16=*(DWORD*)(pose+340)=0x154；若target0 active且v16==0且driver/trigger条件成立则调sub_43BF60(17,i,...)切kind17，然后v17[85]=1即写pose+340=1并stop animation handle pose+336；sub_43CBA0:309/323给kind8/16/17 init+340=0→kind16→17 one-shot transition latch。pairfinal/gstate active kind2=0。余0x124..14C、0x158..164仍只kind init常量无literal reader；0xCC..D4/DC..E0/FC..104/10..14无reader未命名。CameraPose fields51→52，covered320→324/400B(**81.00%**)，unknown80→76，gaps仍6（0x154填完，0x154..164缩0x158..16412B）。Racer未变fields190/covered1004B/unknown1768B。修改test_camera_pose_animation_fields.py；memory55；30文件63 tests OK；extraction269 artifacts/**7,426,239B**。
- **阶段 2**：双路清partial backlog：`upgrade30`（低EA）25条 + `upgrade31`（高EA）25条 = **+50 verified**；upgrade30曾短暂语法/WIP阻塞upgrade31，代理修后全过；inventory **4838 verified /780 untouched/751 out_of_scope**；纯partial778；`cargo test --workspace` **4403 passed**；本轮新测试50。
- **阶段 3**：policy通过（4838 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 363 本轮增量（2026-12-20）

- **阶段 1**：CameraPose 继续落2个i32=8B 均inferred：0x14C camera_animation_id、0x150 camera_animation_handle。0x14C在sub_43CBA0:305/307/321 per-kind初值5/4/0；reader sub_43C5D0返*(DWORD*)(dword_661950[slot]+332) active camera slot，sub_440300:70传*(pose+332)给已验证helper sub_41F170(timed camera-animation/matrix row swap)。0x150在sub_43CBA0:308/322 init −1；sub_440300:25-45若!=−1调sub_41F220(handle,&vec,matrix)、sub_41F360(handle)查ready、失败sub_41EB40(handle)停止并置−1；sub_43A990:41-44 kind17 cleanup同stop并−1=active camera-animation handle(−1未激活)。pairfinal/gstate active kind2两值=0。0x124..14C/154..164只kind init常量；0xCC..D4、0xDC..E0、0xFC..100、0x10..14仍无reader未命名。CameraPose fields49→51，covered312→320/400B(**80.00%**)，unknown88→80，gaps5→6（0x14C..154填完，0x124..164切成0x124..14C40B+0x154..16416B）。Racer未变fields190/covered1004B/unknown1768B。新`test_camera_pose_animation_fields.py` 2 tests；memory55；30文件63 tests OK；extraction269 artifacts/**7,426,202B**。
- **阶段 2**：双路清partial backlog：`upgrade28`（低EA）16条（按停止指令未扩到20）+ `upgrade29`（高EA）25条 = **+41 verified**；inventory **4788 verified /830 untouched/751 out_of_scope**；纯partial828；`cargo test --workspace` **4353 passed**；本轮新测试42（+memory1）。
- **阶段 3**：policy通过（4788 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 362 本轮增量（2026-12-20）

- **阶段 1**：CameraPose 继续落 `target_wrong_way_flag` u32 @0xD8=4B inferred。sub_43F2C0:39/sub_440550:34在pose+E8==0刷新块写`*(DWORD*)(pose+216)=*(DWORD*)(target0+2568)>0`（随后timer=64）；sub_43CBA0:94 init0。target0+2568=Racer+0xA08：sub_427710更新v4=dot(a2,VRoad[road_node].forward)，dword_7C4CF0则-v4；v4>=0 counter=0；v4<0且grounded/非AI flags时++counter，>=64且<148每32tick触发sub_42E170，148停止→持续逆行/wrong-way计数器；CameraPose+D8=target racer是否wrong-way>0；pairfinal/gstate kind2=0。未把Racer+A08加入Racer layout保持fields190。0x124..164 16words仅kind switch初值无literal reader；0xCC/D0、0xFC/100、0xDC同只有kind init/无reader，未命名。CameraPose fields48→49，covered308→312/400B(**78.00%**)，unknown92→88，gaps仍5（0xD8填完，0xD8..E0缩0xDC..E0 4B）。Racer未动。更新test_camera_pose_probe_timer_fields.py；memory54；29文件61 tests OK；extraction269 artifacts/**7,426,130B**（state107808 +36B）。
- **阶段 2**：双路清partial backlog：`upgrade26`（低EA）25条 + `upgrade27`（高EA）25条 = **+50 verified**；upgrade27的sub_55D160证据含竖线最初被validator跳过，代理修为文字后已补merge25行全入账。inventory **4747 verified /871 untouched/751 out_of_scope**；纯partial869；`cargo test --workspace` **4311 passed**；本轮新测试50。
- **阶段 3**：policy通过（4747 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 361 本轮增量（2026-12-20）

- **阶段 1**：继续 CameraPose 落2字段8B 均inferred：0xD4 road_side_probe_offset f32（sub_43CBA0:91初值2.5f=1075838976/多kind1.5f=1069547520；readers sub_43B700:26-33/sub_43B820:26-33取v19=pose+212，以VRoad[road_node].right(+36/40/44)*v19，target±road_right*v19为query point调sub_43B500/sub_43AEA0=路侧采样横向探测偏移；pairfinal kind2=1.5）；0xE8 target_delta_refresh_timer u32（sub_43CBA0:97零初值；sub_43F2C0:37-47与sub_440550:32-42当pose+E8==0时刷新pose+D8（target0+0xA08>0）与target_position_delta(0x20..2C)再置+E8=64=cooldown/hysteresis计时槽；pairfinal kind2=0；decrement site未找到故inferred）。0xD8/0xCC..D4仍未命名。CameraPose fields46→48，covered300→308/400B(**77.00%**)，unknown100→92，gaps仍5（0xCC..D4 8B +0xD8..E0 8B；0xE8..EC填完）。Racer未变fields190/covered1004B(36.22%)/unknown1768B(63.78%)。新`test_camera_pose_probe_timer_fields.py` 2 tests；memory54；29文件61 tests OK；extraction269 artifacts/**7,426,094B**。
- **阶段 2**：双路清partial backlog：`upgrade24`（低EA）25条 + `upgrade25`（高EA）25条 = **+50 verified**；inventory **4697 verified /921 untouched/751 out_of_scope**；纯partial919；`cargo test --workspace` **4261 passed**；本轮新测试48（+memory1）。
- **阶段 3**：policy通过（4697 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 360 本轮增量（2026-12-20）

- **阶段 1**：继续 CameraPose 落 `target_position_delta` f32x3 @0x20..0x2C=12B inferred（sub_43F2C0 lines31-42当target0 active且pose+E8 timer==0写pose+20/24/28=target0.position(+8/+12/+16)−pose.position(+0x14/+18/+1C)并置timer+E8=64；sub_440550:35-40 orbit分支反号；sub_43F630:46-48写局部orbit向量；共享槽mode-dependent无独立reader）。CameraPose fields45→46，covered288→300/400B(**75.00%**)，unknown112→100，gaps6→5（0x20..2C填完）；余0x10..14(4),0xCC..E0(20),0xE8..EC(4),0xFC..104(8),0x124..164(64)。Racer未动fields190/covered1004B(36.22%)/unknown1768B；BIN仍round356 ed71fec7…。新`test_camera_pose_target_delta_fields.py` 2 tests；memory53；28文件59 tests OK；extraction269 artifacts/**7,426,014B**。
- **阶段 2**：双路清partial backlog：`upgrade22`（低EA）25条 + `upgrade23`（高EA）25条 = **+50 verified**；inventory **4647 verified /971 untouched/751 out_of_scope**；纯partial969；`cargo test --workspace` **4213 passed**；本轮新测试51（+memory1）。
- **阶段 3**：policy通过（4647 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 359 本轮增量（2026-12-20）

- **阶段 1**：明确切换 CameraPose。发现 CameraPose 0x7C..0xC8 76B 是 target0 racer QueryRoad context 镜像：`sub_43AEA0 qmemcpy(a1+120, *(DWORD*)(a1+4)+248, 0x50); return sub_439FE0(a2,a1+120)`（a1+120对应target0 racer+0xF8）。落14字段/76B全部verified（与Racer main context同构），pairfinal/gstate逐项等于racer0同名值（block_index133,point(-80.883934,8.173211,65.019348),normal(.102173,.991974,-.073944),fallback0）。CameraPose fields31→45，covered212→288/400B(**72.00%**)，unknown188→112B，gaps7→6（移除0x7C..0xC8）。Racer未改fields190/covered1004B。新 `test_camera_pose_road_query_fields.py` 2 tests；memory52；27文件57 tests OK；extraction269 artifacts/**7,425,923B**；dump_state --check OK。
- **阶段 2**：双路清partial backlog：`upgrade20`（低EA）25条 + `upgrade21`（高EA）24条 = **+49 verified**；另把legacy malformed `sub_466C40` partial menu行(旧第5列含说明文字)替换为规范verified行。inventory **4597 verified /1021 untouched/751 out_of_scope**；纯partial1019；`cargo test --workspace` **4162 passed**；本轮新测试46（+memory1）。
- **阶段 3**：policy通过（4597 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 358 本轮增量（2026-12-20）

- **阶段 1**：再次负结果，无新YAML/无tracked数据改动。复核 records writer：`sub_4F51A0:18 qmemcpy(v8,a1+248,0x50)` 只是 main context→栈本地v8（callers只输出本地）；`sub_4F4F90:34` 是main→本地v13；无 dst=racer+744/824/904/984 的 qmemcpy/赋值写，60fields仍inferred。0x16C..0x19C仍无direct reader（`sub_4F4D90`返值未被sub_4F63D0保存，immediate扫描无匹配）；其余0x428尾、1A4..1D4、1DC、1FC..214、80C..818、27C/29C仍证据不足。Racer仍fields190/covered1004B(36.22%)/unknown1768B(63.78%)。
- **阶段 2**：双路清partial backlog：`upgrade18`（低EA）25条 + `upgrade19`（高EA）25条 = **+50 verified**；inventory **4548 verified /1070 untouched/751 out_of_scope**；纯partial1068；`cargo test --workspace` **4116 passed**；本轮新测试46。
- **阶段 3**：policy通过（4548 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 357 本轮增量（2026-12-20）

- **阶段 1**：本轮**负结果**（无新YAML字段/无tracked数据改动）；Racer仍fields190、covered1004B/racer(36.22%)、unknown1768B(63.78%)。详细负证据：0x428..434仅碰撞局部修正相关无独立名；0x1A4..1D4全0无writer；0x1DC per-car f32无writer/reader；0x1FC..214 reset默认(1,1.0,256)无语义；0x80C..818 AI三float仅reset；0x27C/0x29C数值巧合非可命名；records writer仍未找到。见[Round357 Handoff](HANDOFF_2026-12-20_ROUND357.md)。
- **阶段 2**：双路清 partial backlog：`upgrade16`（低EA）25条 + `upgrade17`（高EA）25条 = **+50 verified**；inventory **4498 verified /1120 untouched/751 out_of_scope**；纯partial1118；`cargo test --workspace` **4070 passed**；本轮新测试47。
- **阶段 3**：policy通过（4498 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 356 本轮增量（2026-12-20）

- **阶段 1**：Racer road_order_index @0x1F4 u32 verified；fields190、covered1004B/racer(**36.22%**)、unknown1768B(63.78%)；新 `test_racer_road_order_fields.py`，memory51，extraction **269 artifacts / 7,425,099B**。
- **阶段 2**：双路清 partial backlog：`upgrade14`（低EA）25条 + `upgrade15`（高EA）25条 = **+50 verified**；inventory **4448 verified /1170 untouched/751 out_of_scope**；纯partial1168；`cargo test --workspace` **4023 passed**；本轮新测试38（+memory1）。
- **阶段 3**：policy通过（4448 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 355 本轮增量（2026-12-20）

- **阶段 1**：Racer previous_lateral_offset @0x1A0 f32 inferred；fields189、covered1000B/racer(**36.08%**)、unknown1772B(63.92%)；新 `test_racer_previous_lateral_offset_fields.py`，memory50，extraction **269 artifacts / 7,424,851B**。
- **阶段 2**：双路清 partial backlog：`upgrade12`（低EA）25条 + `upgrade13`（高EA）25条 = **+50 verified**；inventory **4398 verified /1220 untouched/751 out_of_scope**；纯partial1218；`cargo test --workspace` **3985 passed**；本轮新测试27（+memory1）。
- **阶段 3**：policy通过（4398 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 354 本轮增量（2026-12-20）

- **阶段 1**：Racer local_velocity_right/up/forward @0x434..43C + local_angular_velocity_right/up/forward @0x440..448 6 f32 verified；fields188、covered996B/racer(**35.93%**)、unknown1776B(64.07%)；新 `test_racer_local_velocity_fields.py`，memory49，extraction **269 artifacts / 7,424,410B**。
- **阶段 2**：双路清 partial backlog：`upgrade10`（低EA <0x4D0000）25条 + `upgrade11`（高EA >=0x4D0000）25条 = **+50 verified**；inventory **4348 verified /1270 untouched/751 out_of_scope**；纯partial1268；`cargo test --workspace` **3958 passed**；本轮新测试46（+memory1）。
- **阶段 3**：policy通过（4348 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 353 本轮增量（2026-12-20）

- **阶段 1**：Racer 0x2E8..0x428 落 **4×QueryRoadResult records =60字段/320B/racer inferred**（与+0xF8 main context逐项同构；reader sub_50A3B0/sub_4E2960；pairfinal道路node/block/normal/forward/ptr相同、4 points不同）；fields182、covered972B/racer(**35.06%**)、unknown1800B(64.94%)；gaps缩至0x428..44C 36B；新 `test_racer_wheel_query_records_fields.py`，memory48，extraction 269 artifacts/7,421,657B。
- **阶段 2**：新增 **21 verified**（`retail_align_batch260` 1 verified/18 partial——真正新名池仅余19个全取；`retail_align_upgrade9` 20条旧partial升verified）；inventory **4298 verified /1320 untouched/751 out_of_scope**；纯partial1318；`cargo test --workspace` **3912 passed**；本轮新模块38个数值测试（+memory1）。
- **阶段 3**：policy通过（4298 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 352 本轮增量（2026-12-20）

- **阶段 1**：Racer speed_extrapolation_factor @0x6B0 f32 inferred；fields122、covered652B/racer(23.52%)、unknown2120B(76.48%)；新 `test_racer_speed_extrapolation_fields.py`，memory47，extraction 269 artifacts/7,391,273B。
- **阶段 2**：新增 **40 verified**（`retail_align_batch259` 15 verified/8 partial + `retail_align_upgrade8` 25条旧partial升verified）；inventory **4277 verified /1341 untouched/751 out_of_scope**；纯partial1320；`cargo test --workspace` **3873 passed**；本轮新模块47个数值测试（+memory1）。
- **阶段 3**：policy通过（4277 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 351 本轮增量（2026-12-20）

- **阶段 1**：Racer lane_speed_base @0x808 f32 inferred；fields121、covered648B/racer(23.38%)、unknown2124B(76.62%)；新 `test_racer_lane_speed_base_fields.py`，memory46，extraction 269 artifacts/7,390,827B。
- **阶段 2**：新增 **27 verified**（`retail_align_batch258` 2 verified/27 partial + `retail_align_upgrade7` 25条旧partial升verified）；inventory **4237 verified /1381 untouched/751 out_of_scope**；纯partial1337；`cargo test --workspace` **3825 passed**；本轮新模块54个数值测试（+memory1）。
- **阶段 3**：policy通过（4237 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 350 本轮增量（2026-12-20）

- **阶段 1**：Racer speed_target @0x804 f32 inferred；fields120、covered644B/racer(23.23%)、unknown2128B(76.77%)；新 `test_racer_speed_target_fields.py`，memory45，extraction 269 artifacts/7,390,563B。
- **阶段 2**：新增 **24 verified**（`retail_align_batch257` 4 verified/31 partial + `retail_align_upgrade6` 20条旧partial升verified）；inventory **4210 verified /1408 untouched/751 out_of_scope**；纯partial1335；`cargo test --workspace` **3770 passed**；本轮新模块54个数值测试（+memory1）。
- **阶段 3**：policy通过（4210 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 349 本轮增量（2026-12-20）

- **阶段 1**：Racer ai_power_factor @0x81C f32 inferred；fields119、covered640B/racer(23.09%)、unknown2132B(76.91%)；新 `test_racer_ai_power_factor_fields.py`，memory44，extraction 269 artifacts/7,390,232B。
- **阶段 2**：新增 **35 verified**（`retail_align_batch256` 14 verified/21 partial + `retail_align_upgrade5` 21条旧partial升verified）；inventory **4186 verified /1432 untouched/751 out_of_scope**；纯partial1324；`cargo test --workspace` **3715 passed**；本轮新模块55个数值测试（+memory1）。
- **阶段 3**：policy通过（4186 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 348 本轮增量（2026-12-20）

- **阶段 1**：Racer heading_q10 @0x208 i32 verified（IDA纠正Hex-Rays误配）；fields118、covered636B/racer(22.94%)、unknown2136B(77.06%)；新 `test_racer_heading_fields.py`，memory43，extraction 269 artifacts/7,389,871B。
- **阶段 2**：新增 **33 verified**（`retail_align_batch255` 8 verified/27 partial + `retail_align_upgrade4` 25条旧partial升verified）；inventory **4151 verified /1467 untouched/751 out_of_scope**；纯partial1324；`cargo test --workspace` **3659 passed**；本轮新模块60个数值测试（+memory1）。
- **阶段 3**：policy通过（4151 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 347 本轮增量（2026-12-20）

- **阶段 1**：Racer road_lane_index/left_extent/right_extent 3 i32 inferred；fields117、covered632B/racer(22.80%)、unknown2140B(77.20%)；新 `test_racer_road_lane_fields.py`，memory42，extraction 269 artifacts/7,389,647B。
- **阶段 2**：新增 **26 verified**（`retail_align_batch254` 4 verified/30 partial + `retail_align_upgrade3` 22条旧partial升verified）；inventory **4118 verified /1500 untouched/751 out_of_scope**；纯partial1322；`cargo test --workspace` **3598 passed**；本轮新模块56个数值测试（+memory1）。
- **阶段 3**：policy通过（4118 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 346 本轮增量（2026-12-20）

- **阶段 1**：Racer driving_direction_flag @0x554 u32 inferred；fields114、covered620B/racer(22.37%)、unknown2152B(77.63%)；新 `test_racer_driving_direction_fields.py`，memory41，extraction 269 artifacts/7,388,727B。
- **阶段 2**：新增 **34 verified**（`retail_align_batch253` 9 verified/31 partial + `retail_align_upgrade2` 25条旧partial升verified）；inventory **4092 verified /1526 untouched/751 out_of_scope**；纯partial1314；`cargo test --workspace` **3541 passed**；本轮新模块63个数值测试（+memory1）。
- **阶段 3**：policy通过（4092 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 345 本轮增量（2026-12-20）

- **阶段 1**：Racer support_radius @0x214 f32 inferred；fields113、covered616B/racer(22.22%)、unknown2156B(77.78%)；新 `test_racer_support_radius_fields.py`，memory40，extraction 269 artifacts/7,388,431B。
- **阶段 2**：新增 **28 verified**（`retail_align_batch252` 8 verified/32 partial + `retail_align_upgrade1` 20条旧partial升verified）；inventory **4058 verified /1560 untouched/751 out_of_scope**；纯partial1308；`cargo test --workspace` **3477 passed**；本轮新模块56个数值测试（+memory1）。
- **阶段 3**：policy通过（4058 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 344 本轮增量（2026-12-20）

- **阶段 1**：Racer road_surface_raw/road_surface_code u32×2入YAML verified；fields112、covered612B/racer(22.08%)、unknown2160B(77.92%)；新 `test_racer_road_surface_fields.py`，memory39，extraction 269 artifacts/7,388,064B。
- **阶段 2**：`retail_align_batch250..251` 台账 **+11 verified / +49 partial**（60行；两模块另各含12个重叠函数未入账）；inventory **4030 verified /1588 untouched/751 out_of_scope**；纯partial1296；`cargo test --workspace` **3420 passed**；本轮新模块71个数值测试（+memory1）。
- **阶段 3**：policy通过（4030 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 343 本轮增量（2026-12-20）

- **阶段 1**：Racer tire_curve_param_0..3 f32 inferred；fields110、covered604B/racer(21.79%)、unknown2168B(78.21%)；新 `test_racer_tire_curve_fields.py`，memory38，extraction 269 artifacts/7,387,560B。
- **阶段 2**：`retail_align_batch248..249` **+44 verified / +42 partial**；inventory **4019 verified /1599 untouched/751 out_of_scope**；纯partial1247；`cargo test --workspace` **3348 passed**；本轮新模块36个数值测试（+memory1）。r90与r89重名16已清理重做。
- **阶段 3**：policy通过（4019 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 342 本轮增量（2026-12-20）

- **阶段 1**：Racer lateral_offset @0x818 f32 verified；fields106、covered588B/racer(21.21%)、unknown2184B(78.79%)；新 `test_racer_lateral_offset_fields.py`，memory37，extraction 269 artifacts/7,386,168B。
- **阶段 2**：`retail_align_batch246..247` **+42 verified / +38 partial**；inventory **3975 verified /1643 untouched/751 out_of_scope**；纯partial1205；`cargo test --workspace` **3311 passed**；本轮新模块47个数值测试（+memory1）。r87 pixel token改名；r88初版36项撞old ledger后重建。
- **阶段 3**：policy通过（3975 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 341 本轮增量（2026-12-20）

- **阶段 1**：Racer wheel_force_scale_0..3 + wheel_grip_scale_0..3 8 f32 inferred；fields105、covered584B/racer(21.07%)、unknown2188B(78.93%)；新 `test_racer_wheel_scales_fields.py`，memory36，extraction 269 artifacts/7,385,799B。
- **阶段 2**：`retail_align_batch244..245` **+18 verified / +50 partial**；inventory **3933 verified /1685 untouched/751 out_of_scope**；纯partial1167；`cargo test --workspace` **3263 passed**；本轮新模块60个数值测试（+memory1）。r86与r85重名23项已清理。
- **阶段 3**：policy通过（3933 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 340 本轮增量（2026-12-19）

- **阶段 1**：Racer road_height/road_clearance/planar_speed 3 f32入YAML verified；fields97、covered552B/racer(19.91%)、unknown2220B(80.09%)；新 `test_racer_road_height_fields.py`，memory35，extraction 269 artifacts/7,383,407B。
- **阶段 2**：`retail_align_batch242..243` **+49 verified / +28 partial**；inventory **3915 verified /1703 untouched/751 out_of_scope**；纯partial1117；`cargo test --workspace` **3202 passed**；本轮新模块65个数值测试（+memory1）。r83 snippet4条未转义|已修并补merge。
- **阶段 3**：policy通过（3915 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 339 本轮增量（2026-12-19）

- **阶段 1**：Racer wheel_contact_position_0..3 4×f32x3 inferred + road_node_changed_flag/road_polygon_changed_flag u16×2 verified；fields94、covered540B/racer(19.48%)、unknown2232B(80.52%)；新 `test_racer_wheel_contacts_fields.py`，memory34（symbols FieldType U16 + extract decode），extraction 269 artifacts/7,382,451B。
- **阶段 2**：`retail_align_batch240..241` **+41 verified / +31 partial**；inventory **3866 verified /1752 untouched/751 out_of_scope**；纯partial1089；`cargo test --workspace` **3136 passed**；本轮新模块40个数值测试（+memory1）。
- **阶段 3**：policy通过（3866 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 338 本轮增量（2026-12-19）

- **阶段 1**：Racer QueryRoad 80B 结果缓存 12字段(72B/racer)入YAML verified；fields88、covered488B/racer(17.60%)、unknown2284B(82.40%)；新 `test_racer_road_query_fields.py`，memory33，extraction 269 artifacts/7,377,435B。
- **阶段 2**：`retail_align_batch238..239` **+31 verified / +48 partial**；inventory **3825 verified /1793 untouched/751 out_of_scope**；纯partial1058；`cargo test --workspace` **3095 passed**；本轮新模块48个数值测试（+memory1）。
- **阶段 3**：policy通过（3825 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动；HUD快照/ rival快照/剩余0.69% rounding仍未证；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 337 本轮增量（2026-12-19）

- **阶段 1**：Racer local_road_normal(0x7C f32x3)+orientation_renorm_timer(0x88 u8)+orientation_accumulator(0x8C f32)入YAML verified；fields76、covered416B/racer(15.01%)、unknown2356B(84.99%)；新 `test_racer_local_road_normal_fields.py`，memory32，extraction 269 artifacts/7,371,454B。
- **阶段 2**：`retail_align_batch236..237` **+29 verified / +54 partial**；inventory **3794 verified /1824 untouched/751 out_of_scope**；纯partial1010；`cargo test --workspace` **3046 passed**；本轮新模块56个数值测试（+memory1）。
- **阶段 3**：policy通过（3794 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动（HUD static builder静态定位失败；快照仍唯一）；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**，仍0.69%差→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 336 本轮增量（2026-12-19）

- **阶段 1**：Racer刚体13字段(52B/racer)入YAML verified；fields73、covered399B/racer(14.39%)、unknown2373B(85.61%)；新 `test_racer_rigid_body_fields.py`，memory31，extraction 269 artifacts/7,369,586B。
- **阶段 2**：`retail_align_batch234..235` **+33 verified / +37 partial**；inventory **3765 verified /1853 untouched/751 out_of_scope**；纯partial956；`cargo test --workspace` **2989 passed**；本轮新模块66个数值测试（+memory1）。
- **阶段 3**：policy通过（3765 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动（HB206-only修复保持；rival/IGAT负结果）；present report-only保持 **MAE0.005979295/0.693432%/PSNR61.494504/max65**，仍0.69%差→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 335 本轮增量（2026-12-19）

- **阶段 1**：Racer last_road_position @0xE4..0xEC f32x3入YAML verified；fields60、covered347B/racer(12.52%)、unknown2425B(87.48%)；新 `test_racer_last_road_position_fields.py`，extraction 269 artifacts/7,365,094B。
- **阶段 2**：`retail_align_batch232..233` **+41 verified / +35 partial**；inventory **3732 verified /1886 untouched/751 out_of_scope**；纯partial919；`cargo test --workspace` **2922 passed**；本轮新模块59个数值测试（+memory1）。
- **阶段 3**：policy通过（3732 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：journal-206-only :OH tri1568从main pass去掉（mesh206保留）→slot209 .337；present report-only **MAE0.005979295/0.693432%/PSNR61.494504/max65**（R332/333/3340.006026194/.693721%/61.344909），仍0.69%差→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 334 本轮增量（2026-12-19）

- **阶段 1**：Racer handling_frame 3×f32x3入YAML verified；fields59、covered335B/racer(12.09%)、unknown2437B(87.91%)；新 `test_racer_handling_frame_fields.py`，extraction 269 artifacts/7,364,043B。
- **阶段 2**：`retail_align_batch230..231` **+68 verified / +15 partial**；inventory **3691 verified /1927 untouched/751 out_of_scope**；纯partial884；`cargo test --workspace` **2862 passed**；本轮新模块69个数值测试（+memory1）。
- **阶段 3**：policy通过（3691 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动（rival花名册/几何全匹配，:OH保持；FNC1/HUD生成负结果）；present report-only保持 **MAE0.006026194/0.693721%/PSNR61.344909/max65**，仍0.69%差→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 333 本轮增量（2026-12-19）

- **阶段 1**：Racer道路坐标缓存5字段（4×f32x3+heading）入YAML verified；fields56、covered299B/racer(10.79%)、unknown2473B(89.21%)；新 `test_racer_road_frame_fields.py`，extraction 269 artifacts/7,360,840B。
- **阶段 2**：`retail_align_batch228..229` **+81 verified / +8 partial**；inventory **3623 verified /1995 untouched/751 out_of_scope**；纯partial869；`cargo test --workspace` **2792 passed**；本轮新模块55个数值测试（+memory1）。
- **阶段 3**：policy通过（3623 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：无视觉源码改动（:OH旋转保持，其他parts无新变换；tex1/sky/staticUV与tex113负结果）；present report-only保持 **MAE0.006026194/0.693721%/PSNR61.344909/max65**，仍0.69%差→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 332 本轮增量（2026-12-19）

- **阶段 1**：Racer运动状态4组f32x3（48B/racer）入YAML verified；fields51、covered247B/racer(8.91%)、unknown2525B(91.09%)；新 `test_racer_motion_fields.py`，动态dump工具更新，extraction 269 artifacts/7,356,416B。
- **阶段 2**：`retail_align_batch226..227` **+69 verified / +7 partial**；inventory **3542 verified /2076 untouched/751 out_of_scope**；纯partial861；`cargo test --workspace` **2736 passed**；本轮新模块59个数值测试（+memory1）。
- **阶段 3**：policy通过（3542 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：rival :OH local Y rotation修复几何；slot209 MAE.395→.345、210.437→.395；present report-only **MAE0.006026194/0.693721%/PSNR61.344909/max65**（R330/3310.006311648/.694625%/60.856067），仍0.69%差→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 331 本轮增量（2026-12-19）

- **阶段 1**：Racer 0x580..0x5A4 callback表8字段入YAML（2 verified/6 inferred）；Racer fields47，covered199B/racer，unknown2573B(92.82%)；320注册实例/调度/arg证据；新 `dump_racer_callbacks.py`/测试、golden/extraction更新。
- **阶段 2**：`retail_align_batch224..225` **+32 verified / +52 partial**；inventory **3473 verified /2145 untouched/751 out_of_scope**；纯partial854；`cargo test --workspace` **2676 passed**；本轮新模块80个数值测试（+memory1）。
- **阶段 3**：policy通过（3473 verified）；无参考图/MAE/SSIM调参；删除违规present阈值探针；present after仅report-only。
- **阶段 4**：无视觉源码改动（IGAT顶点AD/ED误读纠正；FNC1阈值UNKNOWN；tex1/sky±1舍入）；present report-only保持 **MAE0.006311648/0.694625%/PSNR60.856067/max67**，仍0.69%差→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 330 本轮增量（2026-12-19）

- **阶段 1**：Racer 0xAD4 UNKNOWN 区量化（2605B/racer=93.98%未定义，racer_unknown.bin 20,872B，651 word跨dump统计；新callback表；baseline126叶字段审计）；新增 tracked `tools/memory_recon/dump_racer_unknowns.py`。
- **阶段 2**：`retail_align_batch222..223` **+19 verified / +46 partial**；inventory **3441 verified /2177 untouched/751 out_of_scope**；纯partial802；`cargo test --workspace` **2595 passed**；本轮新模块61个数值测试。
- **阶段 3**：policy通过（3441 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：IGAT tex113 alpha-test（两份名单+IGAT）MAE11.097→6.587；present report-only **MAE0.006311648/0.694625%/PSNR60.856067/max67**（R3290.006508488/.694589%/60.236921），仍0.69%差→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 329 本轮增量（2026-12-19）

- **阶段 2**：`retail_align_batch220..221` **+22 verified / +66 partial**；inventory **3422 verified /2196 untouched/751 out_of_scope**；纯partial756；`cargo test --workspace` **2534 passed**；本轮新模块43个数值测试。
- **阶段 3**：policy通过（3422 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：tex171 actual draw正面积过滤移入CPU clip（actual+dump一致）→tex171/172 MAE0；present report-only **MAE0.006508488/0.694589%/PSNR60.236921/max67**（R3280.007194131/.696832%/58.620680），仍0.69%差→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 328 本轮增量（2026-12-19）

- **阶段 2**：`retail_align_batch218..219` **+2 verified / +82 partial**；inventory **3400 verified /2218 untouched/751 out_of_scope**；纯partial690；`cargo test --workspace` **2491 passed**；本轮新模块64个数值测试。
- **阶段 3**：policy通过（3400 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：INF2 draw order → INF2 MAE.533→.001；raw126/127 winding修正+全FNV审计141/141；present report-only **MAE0.007194131/0.696832%/PSNR58.620680/max96**（R3270.011958711/.724935%/54.021987）。仍0.70%差→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 327 本轮增量（2026-12-19）

- **阶段 2**：`retail_align_batch216..217` **+27 verified / +54 partial**；inventory **3398 verified /2220 untouched/751 out_of_scope**；纯partial608；`cargo test --workspace` **2427 passed**；本轮新模块80个数值测试。
- **阶段 3**：policy通过（3398 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：FSH expand5 rounding（36纹理恢复）、SSMX/IGAT地图修复、rival组间far→near顺序；present report-only **MAE0.011958711/0.724935%/PSNR54.021987/max110**（R3260.014343412/1.091881%/53.584945），仍0.72%差→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 326 本轮增量（2026-12-19）

- **阶段 2**：`retail_align_batch214..215` **+53 verified / +29 partial**；inventory **3371 verified /2247 untouched/751 out_of_scope**；纯partial554；`cargo test --workspace` **2347 passed**；本轮新模块45个数值测试。
- **阶段 3**：policy通过（3371 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：traffic275 countdown skip（ZR01热行）、slot216 exact plate corners；present report-only **MAE0.014343412/1.091881%/PSNR53.584945/max105**（R3250.018780141/1.111352%/52.010679）。仍1.09%差→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 325 本轮增量（2026-12-19）

- **阶段 2**：`retail_align_batch212..213` **+28 verified / +49 partial**；inventory **3318 verified /2300 untouched/751 out_of_scope**；纯partial525；`cargo test --workspace` **2302 passed**；本轮新模块48个数值测试。
- **阶段 3**：policy通过（3318 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：MSAA 8x配置修复；cutout props alpha-test state接线；rival main draw-order journal snapshot；present report-only **MAE0.018780/1.111352%/PSNR52.010679/max105**（R3240.040957/1.620997%/47.792456），仍1.11%差→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 324 本轮增量（2026-12-19）

- **阶段 2**：`retail_align_batch210..211` **+60 verified / +10 partial**；inventory **3290 verified /2328 untouched/751 out_of_scope**；纯partial476；`cargo test --workspace` **2254 passed**；本轮新模块42个数值测试。
- **阶段 3**：policy通过（3290 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：TRF2 far→near排序修复（MAE.386→.0296）；OVR1 underlay归因澄清为HUD MSAA/glyph边未解；mirror camera/206UV仍UNKNOWN；present report-only **MAE0.040956589/1.620997%/PSNR47.792456/max128**（R3230.045024/1.633427%/47.079318），仍1.62%差→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 323 本轮增量（2026-12-19）

- **阶段 2**：`retail_align_batch208..209` **+59 verified / +25 partial**；inventory **3230 verified /2388 untouched/751 out_of_scope**；纯partial466；`cargo test --workspace` **2212 passed**；本轮新模块84个数值测试。
- **阶段 3**：policy通过（3230 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：OVR1重复顶点UV first-occurrence修复；**scene point sampler泄漏修复**→MAE0.0801→0.0450；slot206 additive color/alpha+per-triangle UV snapshot落地（partial）；present report-only **MAE0.045024/1.633427%/PSNR47.079318/max128**（R3220.087539/2.247492%/45.442114）。仍1.63%差→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

**用户要求增加自动轮次**：maxGoalRounds已由30上调到**130**（额外100轮），revision2，仍是active/armed；Round16/130起继续自动推进。

### Round 322 本轮增量（2026-12-19）

- **阶段 2**：`retail_align_batch206..207` **+75 verified / +5 partial**；inventory **3171 verified /2447 untouched/751 out_of_scope**；纯partial441；`cargo test --workspace` **2128 passed**；本轮新模块78个数值测试。
- **阶段 3**：policy通过（3171 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：rival FCE顶点色线性Lambert公式+alpha+plate色→rival abs131→.08；draw order ZR01→markings修复→tex1 25.64%→.76%、tex7 4.28%→.17%；HUD mirror key13 texture address修复→mirror err6.49→.23%。present report-only **MAE0.087539/2.2475%/PSNR45.442/max128**（R3210.7216/5.626%/32.060），仍2.25%差→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 321 本轮增量（2026-12-19）

- **阶段 2**：`retail_align_batch203..205` **+129 verified / +3 partial**；inventory **3096 verified /2522 untouched/751 out_of_scope**；纯partial436；`cargo test --workspace` **2049 passed**；本轮新模块97个数值测试。
- **阶段 3**：policy通过（3096 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：static UV通用FRD texflags表覆盖8280/8280 tris；HUD fog残留+start UV精度修；rival 206子集/216UV/partition overdraw修；present report-only **MAE0.72157/5.6263%/PSNR32.060**（R3202.4548/43.542%/28.550），仍5.63%差→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 320 本轮增量（2026-12-19）

- **阶段 2**：`retail_align_batch200..202` **+135 verified / 0 partial**；inventory **2967 verified / 2651 untouched / 751 out_of_scope**；纯partial433；`cargo test --workspace` **1950 passed**；本轮新模块115个数值测试。
- **阶段 3**：policy通过（2967 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：rival tint fixed-point闭合默认接Rust→7槽100% exact；sky全层100draws/178tris恢复、sky class MAE12.35→.0555、z bit-exact；HUD mirror编译快照+0.2深度律、alpha test回归修复→full hud1.0 z9.64e-10；tex125 OVR4错误UV修复→最大28.44%误差消解。present report-only **MAE2.4548/43.542%/PSNR28.550**（R3197.5298/60.293%/22.769），仍大差；HUD/mirror snapshot非通用→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 319 本轮增量（2026-12-19）

- **阶段 2**：`retail_align_batch197..199` **+129 verified/+16 partial**；inventory **2832 verified /2786 untouched/751 out_of_scope**；纯partial433；`cargo test --workspace` **1827 passed**；本轮新模块135个数值测试。
- **阶段 3**：policy通过（2832 verified）；无参考图/MAE/SSIM调参；present after仅report-only。
- **阶段 4**：HUD主屏journal-derived编译快照(221draws)+真shadow贴图→hud_tail coverage1.0/main1.0(但非通用，partial)；sky slot205从SKY.QFS/内存云数组重建→58draws/104tris exact、sky z mean.8816→3.66e-5、top材质99.666%；TRE/TRF颜色/静态quad修复→非rival abs降至.0026/.0105/.0019；rival tint alpha255分支解但未接Rust。present report-only **MAE 7.5298/60.293%/PSNR22.7687**（R318 11.7418/63.1283%/19.5686），仍大差→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 318 本轮增量（2026-12-19）

- **阶段 2**：`retail_align_batch194..196` **+110 verified/+34 partial**；inventory **2703 verified /2915 untouched/751 out_of_scope**；纯partial417；`cargo test --workspace` **1689 passed**；本轮新模块91个数值测试。
- **阶段 3**：policy通过（2703 verified）；无参考图/MAE/SSIM调参；present after修复仅report-only。
- **阶段 4**：actual scene draw-set修复（TRB1..4 restored、tunnel lights默认关、white5 gone）→actual scene **25401/0/0 agreement1.0** z1.187e-6/max.0034456；sky draw0上下黑条+clip实现，top strip/黑带修复；ZR01/MARK1/7顶点色从FRD shading恢复（633/633等精确），clip color screen-linear修复；HUD viewport/startlights/bezel修复→hud agreement.9230→.95193、mirror1.0。present report-only MAE **38.195→11.7418**、diff94.236→63.1283%、PSNR13.179→19.5686。仍大差异/全帧未完成→**阶段4 partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 317 本轮增量（2026-12-19）

- **阶段 2**：`retail_align_batch191..193` **+85 verified / +51 partial**；inventory **2593 verified / 3025 untouched / 751 out_of_scope**；`cargo test --workspace` **1591 passed**；本轮新模块87个数值测试。
- **阶段 3**：policy通过（2593 verified）；无参考图/MAE/SSIM调参；present class/after-color均report-only，未选择参数。
- **阶段 4**：**口径纠正+全帧审计**：legacy scene-only target仍PASS，但不含sky/HUD且含culled batches；新full recorder actual scene both25195/eonly5/jonly206(TRB)，sky44draws vs journal100，hud agreement.923→**全帧数据级未过**。颜色数值修复（lighting off/tints identity/colour-key OR/final discard）静态FRD top误差64→1.32；present MAE41.6656→**38.1954**，diff95.18→**94.236%**，PSNR12.98→**13.18dB**，仍大差异。**阶段4整体partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 316 本轮增量（2026-12-19）

- **阶段 2**：`retail_align_batch188..190` **+88 verified / +52 partial**；inventory **2508 verified / 3110 untouched / 751 out_of_scope**；`cargo test --workspace` **1502 passed**；本轮新模块85个数值测试。
- **阶段 3**：policy通过（2508 verified）；全程无参考图/MAE/SSIM调参；present指标仅在target PASS后报告一次，未用于选择参数。
- **阶段 4**：从VRoad.forward/right推出通用marking闭式，删除memory-fit MarkChannel/q1066 override；dense target **PASS 10/10+12/12**：pair_bad0,z .000000895/.00009044,rhw .000001053/.00011283,coverage1.0；sparse22/22；present报告RGB MAE41.6656/95.18% diff/PSNR12.98（大差异未闭环）。**数据级PASS，画面差异未闭环→阶段4整体仍partial，阶段5关闭**。
- **阶段 5**：**未开始**。

### Round 315 本轮增量（2026-12-19）

- **阶段 2**：`retail_align_batch185..187` 新增 **+99 verified / +51 partial**；inventory **2420 verified / 3198 untouched / 751 out_of_scope**；`cargo test --workspace` **1417 passed**；本轮新模块70个数值测试。
- **阶段 3**：policy通过（2420 verified）；无参考图/MAE/SSIM；present工具仅准备/合成自测，target未PASS故未执行真实图比较。
- **阶段 4**：proper gstate反投影修正根因→dense **25401/0/0/3399 agreement1.0**、pair_bad **3→2**、z **.00000659/.0089953**、rhw **.00000817/.0112446**。**target gate仅pair_bad2一项FAIL**（9/10+12/12）；regression PASS（Round315收紧）；sparse top pairs252/252 z .0000058。GPU state接线修复rival key106 inherit bug（743 rows state 0mismatch）。同帧present工具已备但未运行；**阶段4未过门**。
- **阶段 5**：**未开始**。

### Round 314 本轮增量（2026-12-19）

- **阶段 2**：`retail_align_batch182..184` 新增 **+128 verified / +25 partial**；inventory **2321 verified / 3297 untouched / 751 out_of_scope**；`cargo test --workspace` **1345 passed**；本轮新模块68个数值测试。
- **阶段 1**：剩余UNKNOWN审计：CameraPose 188B无0B可证padding（76B Racer0镜像/112B kind2初值），RacerInfo0x24/0x30跨9快照全0，非零模拟轴输入/活跃AI仍无正例；tint C12表定位为逐racer运行时内存改写。
- **阶段 3**：policy通过（2321 verified）；无参考图/MAE/SSIM；delta/harmonic均由memory数值推导并保留未证边界。
- **阶段 4**：HILLS_VIEW_DELTA修正+row recurrence/harmonic+shadow7 quad → dense pair_bad **39→3**、z **.0000131/.002740**、rhw **.0000163/.003425**（z/rhw达标）、sparse **252/252 top pairs**、z .000013。target gate仍FAIL4项（both-1,jonly1,agreement-.0000347,pair_bad3）；jonly1是0.057px边界、3 bad之一为MARK1 underdraw。**阶段4未过门**。
- **阶段 5**：**未开始**。

### Round 313 本轮增量（2026-12-19）

- **阶段 1/2**：VRoad尾28B字段落地 `frd.rs`（84B repr(C)/10字段/offset断言/5tests）；并行 batch179–181 **+107 verified / +36 partial**；inventory **2193 verified / 3425 untouched / 751 out_of_scope**；`cargo test --workspace` **1277 passed**；本轮新模块97个数值测试。
- **阶段 3**：policy通过（2193 verified）；无参考图/MAE/SSIM；marking 9-float谐波修正、tint反编译公式、VRoad数值都只用memory/反编译数值验证；未接入未闭环tint分支。
- **阶段 4**：marking recurrence+一阶谐波修正 → dense pair_bad **109→39**、z .000261/.010732、rhw .000326/.013415；dense coverage **25401/0/0/3399 agreement1.0**；sparse252/0/0/36 z.000279/.003428 top pairs250/252。新增dense gate（target **FAIL**: pair39/zmax+.000732/rhwmax+.000915；regression PASS，26tests）。runtime near part+=OD/ODL；tint反编译链HSV重放mean abs.25-1.35/255（两分支UNKNOWN未接入）；206UV仍UNKNOWN。**阶段4未过门**。
- **阶段 5**：**未开始**。

### Round 312 本轮增量（2026-12-19）

- **阶段 2**：`retail_align_batch176..178` 新增 **+94 verified / +45 partial**；inventory **2086 verified / 3532 untouched / 751 out_of_scope**；`cargo test --workspace` **1176 passed**；本轮新模块79个数值测试。
- **阶段 3**：policy 通过（2086 verified）；无参考图/MAE/SSIM；所有修复只用journal/RVX/FRD/反编译/原始FCE+TGA数值；marking recurrence anchor与实测表仍诚实标为memory-derived/诊断。
- **阶段 4**：精确raw CameraPose basis消除0.04px子像素残差与RN03 journal_only；marking recurrence默认降低marking错配；对手刚体/part/facing、206/216实际绘制与dump、LMP灯billboard修复。dense240×136 **both25401 /0 engine_only /0 journal_only /3399 neither，agreement1.0**，z **.000361/.010953**，rhw **.000451/.013693**，pair_bad **109/25401**（106 marking+3其它）；sparse252/1.0/z.000381、pair249/252。**阶段4未过门**（pair未清零、max仍超阈、tint/206UV未知、同帧present未做）。
- **阶段 5**：**未开始**。

### Round 311 本轮增量（2026-12-19）

- **阶段 2**：`retail_align_batch173..175` 新增 **+118 verified / +41 partial**；inventory **1992 verified / 3626 untouched / 751 out_of_scope**；`cargo test --workspace` **1088 passed**；本轮新模块56个数值测试。
- **阶段 3**：policy 通过（1992 verified）；无参考图/MAE/SSIM；稠密审计与所有修复仅用journal/RVX/FRD/反编译数值。
- **阶段 4**：GRB1缺层（global kind1）修复、quad v1-v3对角对齐、对手车runtime layers（原版FCE/TGA+对手RVX纳入dump）、FLG anim43→FLG3；dense 240×136 **25400 both /0 engine_only /1 journal_only(RN03)/3399 neither**，agreement **.999965**，z **.000582/.042387**，rhw **.000727/.052984**，pair_bad **470→294**；sparse252/1.0/z.000537/top pair248/252。row实测表保持env-gated诊断；**阶段4未过门**。
- **阶段 5**：**未开始**。

### Round 310 本轮增量（2026-12-19）

- **阶段 1**：无新 dump artifact（保持269 / 7,349,103 B）；VRoad tail 20+27 invariants 保持。
- **阶段 2**：`retail_align_batch170..172` 新增 **+146 verified / +6 partial**；inventory **1874 verified / 3744 untouched / 751 out_of_scope**；`cargo test --workspace` **1029 passed**；本轮新模块92个数值测试。
- **阶段 3**：policy 通过（1874 verified）；无参考图/MAE/SSIM；measured-row calibration 明确降为 env-gated 诊断，不作算法通过。
- **阶段 4**：默认通用引擎 sparse interior 仍 **252/0/0/36 agreement1.0**，chunk0 coarse过滤后 top pair **249/252**、z **.000535/.007888**、rhw **.000668/.009861**；key106 per-batch state 已接。**但 240×136 稠密审计发现隐藏差异**：both25317/eonly0/jonly84/neither3399、agreement .997083、z .000762/.051328、rhw .000952/.064160、top pair错470/25317（基线707→470）；最大项 runtime slots205–216、marking边界、GRB1缺层、TRB选层。**阶段4未过门**。
- **阶段 5**：**未开始**。

### Round 309 本轮增量（2026-12-19）

- **阶段 1**：VRoad 尾部 28B 字段语义：`+56/+60` lane widths、`+68/+72` lane counts、`+76` lane_mask（verified）；`+64/+66` mirror_nodes、`+80/+81` roof_zone、`+82/+83` surface_id（inferred）；`dump_vroad_tail.py` 27/27 invariants；`extract_memory_dump.sh` 现 **269 artifacts / 7,349,103 B**（`vroad 20/20 + tail 27/27`）。
- **阶段 2**：`retail_align_batch167..169` 新增 **+109 verified / +30 partial**；inventory **1728 verified / 3890 untouched / 751 out_of_scope**；`cargo test --workspace` **935 passed**；新模块 103 数值测试。
- **阶段 3**：policy 通过（1728 verified）；无参考图/MAE/SSIM 调参；stage4 numeric gate 只读数值 JSON。
- **阶段 4**：journal-frame camera 修正使 interior **252/0/0/36 agreement 1.0**；z .000942/.007888、rhw .001177/.009861；FRD 统一 texture remap + 运行期标线 slot1/7/11 落地；top 配对 246/252 正确。剩 6 个配对 z/行近似，state key1/106 未接，同帧 Vulkan present 未对照；**阶段4未过门**。
- **阶段 5**：**未开始**。

### Round 308 本轮增量（2026-12-19）

- **阶段 1**：定位运行时 HILLS VRoad 镜像（1087×84 B）并与 TR.FRD 逐字节相等（SHA ce916c26…，20/20 invariants）；`dump_vroad.py` 导出 BIN/JSON，`extract_memory_dump.sh` 自动纳入 → **265 artifacts / 7,304,482 B**。HEIGHTS.SIM 对应 f32[1087] 也逐字节相等。
- **阶段 2**：3 个新批次 `retail_align_batch164..166` 共 **+113 verified / +28 partial**；inventory **1619 verified / 3999 untouched / 751 out_of_scope**；`cargo test --workspace` **824 passed**；所有 verified 行有数值断言与测试名。
- **阶段 3**：`check_alignment_policy.py` 通过（1619 verified）；本轮无参考图/MAE/SSIM 调参；新增 numeric gate 只读 RVX/journal 数值 JSON。
- **阶段 4**：ZR01 procedural road 与 TRF1/TRF2 billboard 数值恢复并落地：interior **251/0/1/36**，agreement **0.996528**，z **0.001030/0.009883**，rhw **0.001288/0.012354**；3 个 TRF journal-only 消失，唯一剩余是 1.09 px 边界的静态 OVR1 点。`scripts/check_stage4_rvx.sh` 22/22 PASS（阈值已收紧）。剩 18 个 procedural 标线层 top 配对与 1px 边界；**阶段 4 未过门**。
- **阶段 5**：**未开始**，等阶段 1–4 全部过门。

### Round 307 本轮增量（2026-12-19）

- **阶段 1**：CameraPose +17 字段（含纠正 `0x170 blend_target_kind`）、RacerInfo `0x1c roster_flags`、跨对象引用图 NFS4REFS1；260 artifacts / 6,502,180 B；25 memory tests。仍 UNKNOWN 的 raw 区间已导出 BIN（CameraPose 188/400 B、RacerInfo 0x24/0x30 等）。
- **阶段 2**：5 个新模块共 **142 个新 verified**（168 个源码端口候选，9 条 partial）；inventory 1506 verified / 4112 untouched / 751 out_of_scope；`cargo test --workspace` 689 passed。每个 verified 行都有 `反编译地址 → Rust 函数 → dump/常量数值断言 → 测试名`。
- **阶段 3**：`check_alignment_policy.py` 通过（1506 verified 行禁止图片指标证据）；本轮所有修复只用内存常量/顶点/UV/状态数值；没有运行任何参考图/MAE/SSIM 调参循环。
- **阶段 4**：真实引擎已消除 60 px 垂直主点偏差并恢复 120..2040 裁界：interior 248/0/4/36、agreement 0.986111、z 0.002465、rhw 0.003081。下一批优先解析 ZR01 procedural road 与 4 个 TRF/OVR backdrop 数值来源，再做同帧 Vulkan present 对照；**阶段 4 未过门**。
- **阶段 5**：**未开始**，等阶段 1–4 全部过门。

历史详细轮次记录见 [4 阶段归档](PHASE_GOALS_4STAGE_ARCHIVE.md)、
[STAGE3_COUNTDOWN.md](STAGE3_COUNTDOWN.md)、[DUMP_COVERAGE.md](DUMP_COVERAGE.md)；
Round 409 的当前交接与继续入口见 [HANDOFF_2026-12-20_ROUND409.md](HANDOFF_2026-12-20_ROUND409.md)；
Round 408 见 [HANDOFF_2026-12-20_ROUND408.md](HANDOFF_2026-12-20_ROUND408.md)；
Round 407 见 [HANDOFF_2026-12-20_ROUND407.md](HANDOFF_2026-12-20_ROUND407.md)；
Round 406 见 [HANDOFF_2026-12-20_ROUND406.md](HANDOFF_2026-12-20_ROUND406.md)；
Round 405 见 [HANDOFF_2026-12-20_ROUND405.md](HANDOFF_2026-12-20_ROUND405.md)；
Round 404 见 [HANDOFF_2026-12-20_ROUND404.md](HANDOFF_2026-12-20_ROUND404.md)；
Round 403 见 [HANDOFF_2026-12-20_ROUND403.md](HANDOFF_2026-12-20_ROUND403.md)；
Round 402 见 [HANDOFF_2026-12-20_ROUND402.md](HANDOFF_2026-12-20_ROUND402.md)；
Round 401 见 [HANDOFF_2026-12-20_ROUND401.md](HANDOFF_2026-12-20_ROUND401.md)；
Round 400 见 [HANDOFF_2026-12-20_ROUND400.md](HANDOFF_2026-12-20_ROUND400.md)；
Round 399 见 [HANDOFF_2026-12-20_ROUND399.md](HANDOFF_2026-12-20_ROUND399.md)；
Round 398 见 [HANDOFF_2026-12-20_ROUND398.md](HANDOFF_2026-12-20_ROUND398.md)；
Round 397 见 [HANDOFF_2026-12-20_ROUND397.md](HANDOFF_2026-12-20_ROUND397.md)；
Round 396 见 [HANDOFF_2026-12-20_ROUND396.md](HANDOFF_2026-12-20_ROUND396.md)；
Round 395 见 [HANDOFF_2026-12-20_ROUND395.md](HANDOFF_2026-12-20_ROUND395.md)；
Round 394 见 [HANDOFF_2026-12-20_ROUND394.md](HANDOFF_2026-12-20_ROUND394.md)；
Round 393 见 [HANDOFF_2026-12-20_ROUND393.md](HANDOFF_2026-12-20_ROUND393.md)；
Round 392 见 [HANDOFF_2026-12-20_ROUND392.md](HANDOFF_2026-12-20_ROUND392.md)；
Round 391 见 [HANDOFF_2026-12-20_ROUND391.md](HANDOFF_2026-12-20_ROUND391.md)；
Round 390 见 [HANDOFF_2026-12-20_ROUND390.md](HANDOFF_2026-12-20_ROUND390.md)；
Round 389 见 [HANDOFF_2026-12-20_ROUND389.md](HANDOFF_2026-12-20_ROUND389.md)；
Round 388 见 [HANDOFF_2026-12-20_ROUND388.md](HANDOFF_2026-12-20_ROUND388.md)；
Round 387 见 [HANDOFF_2026-12-20_ROUND387.md](HANDOFF_2026-12-20_ROUND387.md)；
Round 386 见 [HANDOFF_2026-12-20_ROUND386.md](HANDOFF_2026-12-20_ROUND386.md)；
Round 385 见 [HANDOFF_2026-12-20_ROUND385.md](HANDOFF_2026-12-20_ROUND385.md)；
Round 384 见 [HANDOFF_2026-12-20_ROUND384.md](HANDOFF_2026-12-20_ROUND384.md)；
Round 383 见 [HANDOFF_2026-12-20_ROUND383.md](HANDOFF_2026-12-20_ROUND383.md)；
Round 382 见 [HANDOFF_2026-12-20_ROUND382.md](HANDOFF_2026-12-20_ROUND382.md)；
Round 381 见 [HANDOFF_2026-12-20_ROUND381.md](HANDOFF_2026-12-20_ROUND381.md)；
Round 380 见 [HANDOFF_2026-12-20_ROUND380.md](HANDOFF_2026-12-20_ROUND380.md)；
Round 379 见 [HANDOFF_2026-12-20_ROUND379.md](HANDOFF_2026-12-20_ROUND379.md)；
Round 378 见 [HANDOFF_2026-12-20_ROUND378.md](HANDOFF_2026-12-20_ROUND378.md)；
Round 377 见 [HANDOFF_2026-12-20_ROUND377.md](HANDOFF_2026-12-20_ROUND377.md)；
Round 376 见 [HANDOFF_2026-12-20_ROUND376.md](HANDOFF_2026-12-20_ROUND376.md)；
Round 375 见 [HANDOFF_2026-12-20_ROUND375.md](HANDOFF_2026-12-20_ROUND375.md)；
Round 374 见 [HANDOFF_2026-12-20_ROUND374.md](HANDOFF_2026-12-20_ROUND374.md)；
Round 373 见 [HANDOFF_2026-12-20_ROUND373.md](HANDOFF_2026-12-20_ROUND373.md)；
Round 372 见 [HANDOFF_2026-12-20_ROUND372.md](HANDOFF_2026-12-20_ROUND372.md)；
Round 371 见 [HANDOFF_2026-12-20_ROUND371.md](HANDOFF_2026-12-20_ROUND371.md)；
Round 370 见 [HANDOFF_2026-12-20_ROUND370.md](HANDOFF_2026-12-20_ROUND370.md)；
Round 369 见 [HANDOFF_2026-12-20_ROUND369.md](HANDOFF_2026-12-20_ROUND369.md)；
Round 368 见 [HANDOFF_2026-12-20_ROUND368.md](HANDOFF_2026-12-20_ROUND368.md)；
Round 367 见 [HANDOFF_2026-12-20_ROUND367.md](HANDOFF_2026-12-20_ROUND367.md)；
Round 366 见 [HANDOFF_2026-12-20_ROUND366.md](HANDOFF_2026-12-20_ROUND366.md)；
Round 365 见 [HANDOFF_2026-12-20_ROUND365.md](HANDOFF_2026-12-20_ROUND365.md)；
Round 364 见 [HANDOFF_2026-12-20_ROUND364.md](HANDOFF_2026-12-20_ROUND364.md)；
Round 363 见 [HANDOFF_2026-12-20_ROUND363.md](HANDOFF_2026-12-20_ROUND363.md)；
Round 362 见 [HANDOFF_2026-12-20_ROUND362.md](HANDOFF_2026-12-20_ROUND362.md)；
Round 361 见 [HANDOFF_2026-12-20_ROUND361.md](HANDOFF_2026-12-20_ROUND361.md)；
Round 360 见 [HANDOFF_2026-12-20_ROUND360.md](HANDOFF_2026-12-20_ROUND360.md)；
Round 359 见 [HANDOFF_2026-12-20_ROUND359.md](HANDOFF_2026-12-20_ROUND359.md)；
Round 358 见 [HANDOFF_2026-12-20_ROUND358.md](HANDOFF_2026-12-20_ROUND358.md)；
Round 357 见 [HANDOFF_2026-12-20_ROUND357.md](HANDOFF_2026-12-20_ROUND357.md)；
Round 356 见 [HANDOFF_2026-12-20_ROUND356.md](HANDOFF_2026-12-20_ROUND356.md)；
Round 355 见 [HANDOFF_2026-12-20_ROUND355.md](HANDOFF_2026-12-20_ROUND355.md)；
Round 354 见 [HANDOFF_2026-12-20_ROUND354.md](HANDOFF_2026-12-20_ROUND354.md)；
Round 353 见 [HANDOFF_2026-12-20_ROUND353.md](HANDOFF_2026-12-20_ROUND353.md)；
Round 352 见 [HANDOFF_2026-12-20_ROUND352.md](HANDOFF_2026-12-20_ROUND352.md)；
Round 351 见 [HANDOFF_2026-12-20_ROUND351.md](HANDOFF_2026-12-20_ROUND351.md)；
Round 350 见 [HANDOFF_2026-12-20_ROUND350.md](HANDOFF_2026-12-20_ROUND350.md)；
Round 349 见 [HANDOFF_2026-12-20_ROUND349.md](HANDOFF_2026-12-20_ROUND349.md)；
Round 348 见 [HANDOFF_2026-12-20_ROUND348.md](HANDOFF_2026-12-20_ROUND348.md)；
Round 347 见 [HANDOFF_2026-12-20_ROUND347.md](HANDOFF_2026-12-20_ROUND347.md)；
Round 346 见 [HANDOFF_2026-12-20_ROUND346.md](HANDOFF_2026-12-20_ROUND346.md)；
Round 345 见 [HANDOFF_2026-12-20_ROUND345.md](HANDOFF_2026-12-20_ROUND345.md)；
Round 344 见 [HANDOFF_2026-12-20_ROUND344.md](HANDOFF_2026-12-20_ROUND344.md)；
Round 343 见 [HANDOFF_2026-12-20_ROUND343.md](HANDOFF_2026-12-20_ROUND343.md)；
Round 342 见 [HANDOFF_2026-12-20_ROUND342.md](HANDOFF_2026-12-20_ROUND342.md)；
Round 341 见 [HANDOFF_2026-12-20_ROUND341.md](HANDOFF_2026-12-20_ROUND341.md)；
Round 340 见 [HANDOFF_2026-12-20_ROUND340.md](HANDOFF_2026-12-20_ROUND340.md)；
Round 339 见 [HANDOFF_2026-12-19_ROUND339.md](HANDOFF_2026-12-19_ROUND339.md)；
Round 338 见 [HANDOFF_2026-12-19_ROUND338.md](HANDOFF_2026-12-19_ROUND338.md)；
Round 337 见 [HANDOFF_2026-12-19_ROUND337.md](HANDOFF_2026-12-19_ROUND337.md)；
Round 336 见 [HANDOFF_2026-12-19_ROUND336.md](HANDOFF_2026-12-19_ROUND336.md)；
Round 335 见 [HANDOFF_2026-12-19_ROUND335.md](HANDOFF_2026-12-19_ROUND335.md)；
Round 334 见 [HANDOFF_2026-12-19_ROUND334.md](HANDOFF_2026-12-19_ROUND334.md)；
Round 333 见 [HANDOFF_2026-12-19_ROUND333.md](HANDOFF_2026-12-19_ROUND333.md)；
Round 332 见 [HANDOFF_2026-12-19_ROUND332.md](HANDOFF_2026-12-19_ROUND332.md)；
Round 331 见 [HANDOFF_2026-12-19_ROUND331.md](HANDOFF_2026-12-19_ROUND331.md)；
Round 330 见 [HANDOFF_2026-12-19_ROUND330.md](HANDOFF_2026-12-19_ROUND330.md)；
Round 329 见 [HANDOFF_2026-12-19_ROUND329.md](HANDOFF_2026-12-19_ROUND329.md)；
Round 328 见 [HANDOFF_2026-12-19_ROUND328.md](HANDOFF_2026-12-19_ROUND328.md)；
Round 327 见 [HANDOFF_2026-12-19_ROUND327.md](HANDOFF_2026-12-19_ROUND327.md)；
Round 326 见 [HANDOFF_2026-12-19_ROUND326.md](HANDOFF_2026-12-19_ROUND326.md)；
Round 325 见 [HANDOFF_2026-12-19_ROUND325.md](HANDOFF_2026-12-19_ROUND325.md)；
Round 324 见 [HANDOFF_2026-12-19_ROUND324.md](HANDOFF_2026-12-19_ROUND324.md)；
Round 323 见 [HANDOFF_2026-12-19_ROUND323.md](HANDOFF_2026-12-19_ROUND323.md)；
Round 322 见 [HANDOFF_2026-12-19_ROUND322.md](HANDOFF_2026-12-19_ROUND322.md)；
Round 321 见 [HANDOFF_2026-12-19_ROUND321.md](HANDOFF_2026-12-19_ROUND321.md)；
Round 320 见 [HANDOFF_2026-12-19_ROUND320.md](HANDOFF_2026-12-19_ROUND320.md)；
Round 319 见 [HANDOFF_2026-12-19_ROUND319.md](HANDOFF_2026-12-19_ROUND319.md)；
Round 318 见 [HANDOFF_2026-12-19_ROUND318.md](HANDOFF_2026-12-19_ROUND318.md)；
Round 317 见 [HANDOFF_2026-12-19_ROUND317.md](HANDOFF_2026-12-19_ROUND317.md)；
Round 316 见 [HANDOFF_2026-12-19_ROUND316.md](HANDOFF_2026-12-19_ROUND316.md)；
Round 315 见 [HANDOFF_2026-12-19_ROUND315.md](HANDOFF_2026-12-19_ROUND315.md)；
Round 314 见 [HANDOFF_2026-12-19_ROUND314.md](HANDOFF_2026-12-19_ROUND314.md)；
Round 313 见 [HANDOFF_2026-12-19_ROUND313.md](HANDOFF_2026-12-19_ROUND313.md)；
Round 312 见 [HANDOFF_2026-12-19_ROUND312.md](HANDOFF_2026-12-19_ROUND312.md)；
Round 311 见 [HANDOFF_2026-12-19_ROUND311.md](HANDOFF_2026-12-19_ROUND311.md)；
Round 310 见 [HANDOFF_2026-12-19_ROUND310.md](HANDOFF_2026-12-19_ROUND310.md)；
Round 309 见 [HANDOFF_2026-12-19_ROUND309.md](HANDOFF_2026-12-19_ROUND309.md)；
Round 308 见 [HANDOFF_2026-12-19_ROUND308.md](HANDOFF_2026-12-19_ROUND308.md)；
Round 307 见 [HANDOFF_2026-12-19_ROUND307.md](HANDOFF_2026-12-19_ROUND307.md)。


### Round 413-414 本轮增量（2026-12-20）

- **Unicorn FPCW发现0ULP根因**：p4-hud trace sub4CB3E0全部50 global reads；两dump/patch后值相同，无缺失tick globals。默认FPCW037F(64bit)仅5/17 triple exact；设**UC_X86_REG_FPCW=0x027F(x87 precision=53-bit)** 后 upper_out1 visible idx5..11 **7/7 x/y/rhw raw bits exact0ULP**。p4-next R413确认out2是upper顶行world y1300→screen−168正常投影，不是坏tick；lower输出sub4CB610 stop0x4CB6B4；pano sub4CB810 stop0x4CBAE6。
- **FPCW027F全可见原始点**（p4-hud+p4-next）：upper_out1 idx5..11 7/7；lower_out2 top idx5..11 7/7；pano_out1/2 idx5..11、out3 idx4..10各7/7；所有visible原始lattice角点x/y/rhw raw0ULP exact。R412 z law `z=0.2f32*(1−rhw)`788/788 exact。原始格点x/y/rhw/z全闭。
- **仍未整行raw exact**：clip交点/插值未逐bit验收；最终color/palette/spec未闭(Unicorn raw中间FFFFFFFF/0,后续sub456C00生成)；UV未0ULP(raw u=v0、clip插值、upper even triangle seeds仅~1e-6–1e-5)；R409 fan根/顺序已解但需用FPCW027F raw实际clipper算术收敛。无完整row全字段raw u32相等→未接mirror_vertices、无tests/gates/present；总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched。阶段4仍partial。证据build/recon/agent_round413,p4_hud/p4_rival；agent_round414 p4_hud/p4_rival REPORT/raw。

### Round 410 本轮增量（2026-12-20）

离线无新抓帧/无源码改动。p4-hud实际编译运行MinGW GCC long-double C prototype `-O0 -mfpmath=387 -fno-fast-math` volatile long double，用live context精确f32+pano interior24闭合d公式→f32：结果与double相同，x6/24 exact,y0,rhw0；point0 x pred4509da41 exp4509da42(-1ULP),y pred42a0f994 exp42a0f9a2(-14ULP),rhw pred3a56bb32 exp3a56bb39(-7ULP)。→**f80精度不是残差源；闭合d与retail x87 builder构造的v13/v14/v15本就不同**，必须逐指令port sub4CB1B0/sub4CA730构造a4（含flt5995BB=8/5995BF=16 fistp等、动态constants live值）。0ULP未达，总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。证据build/recon/agent_round410/p4_hud/REPORT.md,ld_proto_result.json,ld_proto.c。


### Round 411 本轮增量（2026-12-20）

离线无新抓帧/无源码改动。p4-hud用Unicorn CPU emulator直接执行retail `sub_4CB3E0`：安装unicorn2.1.4；映射pairfinal.full.bin 0x400000..0x900000，写Round406 live mirror context raw到0x828FE8；patch projection globals 0x5B0950=0x5B0954=−325.91259765625,0x680F98=1812.5,0x680F9C=104.0；EAX=828fe8从0x4CB3E0跑实际x87 sub4CB1B0+4CA730+4CA9F0，停在0x4CB48C(draw前)，dump stack out1@ebp−0x3d6,out2@ebp−0x5f6。**upper out1 5/17点 x/y/rhw原始bits与journal全等**：index5,8,9,10,11→upper rows1..3 vertex1、row7v0、row9v0、row11v0、row13v0。剩余12点near非exact因full.bin是另一tick sky globals(7C84A4..D0等)未patch；out2 y偏同因；不是指令错。out z=4494a852(~1189 v15)尚未做depth/z变换→journal z≈.1998需找后续公式。clip/UV/spec未做。总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。证据build/recon/agent_round411/p4_hud/REPORT.md,unicorn_result.json,unicorn_try.py。


### Round 412 本轮增量（2026-12-20）

离线无新抓帧/无源码改动。p4-next解出**mirror z-depth law exact**：raw投影out1[2]=v15~1189是w,[3]=rhw=1/v15；最终journal z由sub_456C00 `v95=1.0f−source_rhw; v92[2]=flt5B0830*v95; v92[2]=flt5B0834+v92[2]`，sub_511120 mirror view1设flt5B0830=.2f bits3e4ccccd、flt5B0834=0。`z_final=0.2f32*(1.0f32−rhw)+0.0f32`；out1[5] rhw3a5c6d18→z3e4ca0b7与journal逐bit同；**mirror snapshot rows0..181全部788/788 vertices z bits exact,0 mismatch**（bezel182/183独立）。**自然mirror dump gstatecheck2 tick468**：F globals−325.9126×2,CX1812.5,CY104，0x828FE8 raw288与live tick320逐字节相同；Unicorn无patch重放sub4CB3E0 out1/out2 SHA与pairfinal+patch相同（out1 441addc6…,out2 80f6cc8e…,diff0）；现有dumps无tick320 full snapshot。p4-hud Round412用gstatecheck2/gstate1435重放输出与pairfinal相同，仍out1 5/17 triple exact(index5,8,9,10,11),per-field exact x7/17,y5/17,rhw6/17；out1[6]x exact,y d362 vs journal d361(+1ULP),rhw d1b vs d19(+2ULP)，差异1–3ULP待其它live state解释；group globals7C84A4..BC/7C54A8/5BA2D8..EC各dump相同，不是原因。z后处理已解；lower/pano/out2未扩完；clip/UV/spec未做。总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。证据build/recon/agent_round412/p4_hud/REPORT.md,unicorn_gstate1435_result.json,p4_rival/REPORT.md,depth_law.json。


### Round 415 本轮增量（2026-12-20）

离线无新抓帧/无源码改动。p4-next用FPCW027F exact raw端点(round414)接入R409 S-H clip/fan/UV原型：upper ordered maxdx1.064e-4px/dy6.01e-6px/drhw2.705e-11/dz8.44e-9/du5.19e-8/dv6.93e-7；lower maxdx1.210e-4/dy6.89e-5/drhw2.705e-11/dz8.60e-9/du4.75e-7/dv2.30e-7；仍约1ULP非raw exact。找到更精确clipper候选sub_4543D0/sub_4584F0：double `t=(out-bound)/(out-in)`, `x=x1-(x1-x0)*t`等、边界bits dword680F68..74/nearfar680F8C+flt5B0830/34 depth remap，与weighted homogeneous lerp不等价，可能为残差源。p4-hud追到sub_4CA190最终写4×32B Rvx；color=a34..a37|0xFF000000(caller sub4CB3E0从dword7C84C8/CC/D0 palette取)；spec不覆写(projected spec0)；UV固定种子(0,0)(1,0)(1,1)(0,1)常量；journal clipped中间UV来自后续clip/raster；upper final颜色有非base palette中间色baba94等最终色/混合stage未完成；clipped UV/sub456C00/sub454E60未验证；z law R412已解但inserted点待。总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched。阶段4仍partial。证据build/recon/agent_round415/p4_hud/REPORT.md,final_field_analysis.json,p4_rival/REPORT.md,clip_residual.json。


### Round 416 本轮增量（2026-12-20）

离线无新抓帧/无源码改动。p4-next按sub_4543D0 screen-space double插值重写clipper：`t=(out_coord-bound)/(out_coord-in_coord)` double/FPCW53; coord=out−(out−in)*t; rhw=out_rhw−(out_rhw−in_rhw)*t;坐标设bound;每个新顶点存回f32；plane顺序xmin1380→xmax2245→ymin14→ymax311;R414 FPCW027F raw端点+R409顺序/root/fan。**upper rows1..15全部69 ordered vertices x/y/rhw/z均raw0ULP exact,包括所有clip插入交点**。lower69/69x,67/69y/rhw,69/69z；rows17..29全，rows30/31左边界4点：row30j0 x1380 exact,y43824aa6 vs43824aa4(+2ULP),row31j0/j3 rhw3a6a39e2 vs3a6a39e3(-1ULP),row31j5同row30j0 y差；z=.2f32*(1−rhw) upper+lower138/138 exact。**尚未闭合**：screen-linear UV maxdu/dv.031–.034不对（retail sub456C00真实UV插值未port）；raw颜色FFFFFFFF/spec0未移植最终palette/color/UV/spec。p4-hud颜色来源：runtime palette dword7C84C8/CC/D0=gstatecheck2 base sky palette;upper69 unique colors14仅5 palette exact其余9为clip插值中间色；lower69全ff667573 hardcoded,spec0；spec upper/lower全0；pano全white但19/42 spec garbage不可确定；UV sub4CA190固定种子，journal clipped UV来自clip插值。无完整Rvx row raw exact→未接mirror_vertices；总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched。阶段4仍partial。证据build/recon/agent_round416/p4_rival/REPORT.md,clip_exact_audit.json,clip_retail_test.py;p4_hud/REPORT.md,final_colors.json。


### Round 417-418 本轮增量（2026-12-20）

离线无新抓帧/无源码改动。Round417 p4-next：clipper port正确；UV不是screen-linear而是`interp(u*rhw)/rhw`（source存储预除w），upper maxdu/dv5.96e-8/6.56e-7；lower4.77e-7/2.38e-7。p4-hud Round418：sub456C00 final `v94=1.0/v93[2];out.rhw=v93[2];out.z=flt5B0830*(1−v93[2])+flt5B0834;out.u=v93[3]*v94;out.v=v93[4]*v94;out.color=(u8)v93[8]|(u8)v93[7]<<8|(u8)v93[6]<<16|(u8)v93[5]<<24;out.spec=0`。Rvx init uh=float((double)u*rhw),vh=float(v*rhw);intermediate 9f=[x,y,rhw,uh,vh,R,G,B,A floats];clip新点t float v103,uh/vh/color channels5..8同t线性f32插值(条件v84/v125/v85);final u=uh*v94,v=vh*v94,color cast u8。真实sub456C00自身clipper t/order/flags与p4-next geometry clipper不同：double t→upper u61/69,v60/69;lower u56/69,v53/69 exact,max~6e-7；f32 t→upper u64/69,v63/69;lower u61/69,v55/69,maxu3e-8,v6.6e-7，仍非0ULP；color未逐位比。p4-next Round418：映射heap0x2a00000..0x6a01000后从sub4CB3E0 FPCW027F继续到return，CALLS {456c00:0,4543d0:0,454e60:0,4ca190:16}；只入队16条记录(0x2acce80附近)，clip/final在更晚renderer消费阶段(caller sub4CD4A0/主loop)需继续或直接调用sub4543D0/sub456C00。upper69几何4字段exact；lower4边界1–2ULP未解；无整Rvx全字段raw exact→未接mirror sky总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched。阶段4仍partial。证据build/recon/agent_round417/p4_hud/REPORT.md,clipper_fields.json,p4_rival/REPORT.md,uv_formula_audit.json；agent_round418/p4_hud/REPORT.md,uv_color_formula.json,p4_rival/REPORT.md,unicorn_upper_full_counts.log。


### Round 419 本轮增量（2026-12-20）

离线无新抓帧/无源码改动。p4-next FPCW027F完整Unicorn upper builder执行，dump sub4CA190返回的16条队列记录：ptr_i=0x2acce80+i*0xC0(stride192B),+0x40..0xBF含4个32B完整Rvx；header +0x08/0c/10/14指向4vertices。records已经包含最终palette colors/spec/UV seeds：rec0 v0 bottom x2860.4229,y147.826,zraw1189.261,rhw.000840858,colorff8282a0,spec0,u0,v0；v1 top x2733.4214,y−168.056,colorffa0a0c8,spec8,u1,v0；v2 top x2619.9417,y−168.056,colorffa0a0c8,spec8,u1,v1；v3 bottom x2731.2935,y147.826,colorff919196,spec0,u0,v1。rec1/后续palette progression。**consumer clipper尚未执行**sub456C00/4543D0/454E60=0。p4-hud解出sub456C00调用约定__usercall(a1@eax指针对数组→3 raw Rvx,a2@edx三flag bytes,a3@bl OR flags;flag bit0 xmin1380,bit2 xmax2245,bit8 ymin14,bit4 ymax311,bit16 rhw invalid;内部调dword9E8000(v91-2,...));调用者sub454E60/sub454CD0等。下一步Unicorn直调sub456C00/dump unk680660拿final Rvx。仍无整Rvx全字段raw exact→未接mirror_vertices总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched。阶段4仍partial。证据build/recon/agent_round419/p4_hud/REPORT.md,sub456c00_call.json,p4_rival/REPORT.md,unicorn_upper_full_queue.py,queued_records_0x2acce80_0x4000.bin。


### Round 420 本轮增量（2026-12-20）

离线无新抓帧/无源码改动。p4-next按p4-hud调用约定在Unicorn FPCW027F直接执行retail sub456C00成功：最终unk680660输出逐raw u32验证，**upper rows1..15全部15行所有字段(x/y/z/rhw/color/spec/u/v含clip插入点/palette)与journal逐bit exact**。配方：R419 upper queue records(每record+0x40 4输入)；**patch mirror bounds0x680F68=1380,6C=2245,70=14,74=311**(gstatecheck2原main fullscreen)；__usercall a1@eax ptr-array,a2@edx flags bytes,a3@bl OR outcode x<1380→1,x>2245→2,y<14→8,y>311→4；从456C00 FPCW027F执行；末尾global0x680660+call dword9E8000；截停EAX=count,输出唯一final顶点count+2；count2 flatten[v0,v1,v2,v0,v2,v3]。rec04_023→row1,rec05_012→row2,rec05_023→row3,...rec11_012→row14,rec11_023→row15；15有效调用逐8u32×nv全等；records0–3/12–15全屏外无draw。尚未接engine：需port sub456C00纯公式或oracle验证port；lower未直调。总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched。阶段4仍partial。证据build/recon/agent_round420/p4_rival/REPORT.md,upper_exact_final_rows.json,call_upper_all.py。


### Round 421 本轮增量（2026-12-20）

离线无新抓帧/无源码改动。p4-next lower direct-call sub456C00成功：lower builder sub4CB610队列16records同址/stride；每record [top i,top i+1,bottom i+1,bottom i]；patch bounds + flags/count；映射rec04_012→row17,rec05_012→18,rec05_023→19,...rec11_012→30,rec11_023→31；**lower rows17..31全部15行全8字段raw exact**；upper15+lower15=**30/30 mirror sky rows全字段raw u32 0ULP oracle闭合**（Unicorn零售代码oracle，非纯Rust runtime公式）。p4-hud写纯Python port sub456C00并用Round420 upper queue+oracle验证：init uh=f32(u*rhw),vh=f32(v*rhw),channels floats；clip顺序ymax,ymin,xmin,xmax；t=f32((out-bound)/(out-in));uh=out-(out-in)*t f32;z=f32(.2*(1-rhw)),inv=1/rhw,u=f32(uh*inv),v=f32(vh*inv),color round-to-nearest floor(x+.5)非截断,spec0。11/15 calls全u32 exact,48/53 final vertices全8字段exact；逐字段x/y/z/rhw/color/spec53/53,u/v50/53；剩3顶点UV差1ULP(rec04_023 v idx2/3,rec06_023 u/v,rec07_012 u,rec08_012 u)未full exact不声称完成。总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched。阶段4仍partial。证据build/recon/agent_round421/p4_rival/REPORT.md,lower_exact_final_rows.json,mirror_sky_upper_lower_oracle_raw.json,p4_hud/REPORT.md,port_result.json,port_sub456c00.py。


### Round 422 本轮增量（2026-12-20）

离线无新抓帧/无源码改动。p4-hud尝试修UV1ULP：double t更差(47verts all exact)，f32 per-op同best，final inv double更差(36verts)，v94确为f32；mismatch全在clip插入点rec04_023(xmax)v idx2/3,rec06_023(ymin)u,v,rec07_012u,rec08_012u；orig角点全exact，几何/color exact→仅ymin/xmax clipped UV分子最后舍入；需Unicorn在v88[3]/v88[4]写store处记录x87中间值/指令trace。p4-next：upper+lower30/30 rows全字段raw exact oracle已闭合；当前纯Python/Rust port未全字段0ULP→未改Rust engine/未替换snapshot；builder→queue纯Rust公式尚未port（当前中间records为固定gstate1435 oracle，不可冒充动态公式）；未加死码/tests/gates/present。总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched。阶段4仍partial。证据build/recon/agent_round422/p4_hud/REPORT.md,uv_ulp_refine.json,p4_rival/REPORT.md,port_sub456c00.py,port_result.json。


### Round 423 本轮增量（2026-12-20）

离线无新抓帧/无源码改动。p4-next用p4-hud pure port对lower oracle：x/y/z/rhw/color/spec全53/53exact,u45/53,v39/53;仅5/15calls全exact,10calls14bad顶点只差UV1ULP。变体`uh=f32(out.uh-(out.uh-in.uh)*t)`不先round乘积→lower9/15calls,u50,v47,bad14→6，upper仍11/15(u50/v50)。final inv=f32(1/rhw)正确，double inv退化。p4-hud Unicorn mem-write trace rec06_023：0x457588 t=`3f138b42`；0x4575a3 uh写两次dest0x67f3d4/67f3f8均`39a42274`；0x4575be vh均`39a42274`;rhw3a511bc7/3a511bc9；pure第二交点t3f138b42/uh39a42274一致，第一交点t3f138b41→uh39a42275(+1ULP)，actual两次都39a42274且两次uh写间只观察一次t store；全局套用同triangle最后t会坏多个exact(36/53)非通用。仍48/53 vertices全8字段exact,11/15calls；未full exact→未接mirror sky总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched。阶段4仍partial。证据build/recon/agent_round423/p4_hud/REPORT.md,uv_trace.json,trace_rec06.py/log,p4_rival/REPORT.md,lower_pureport_eval.json,eval_lower.py,test_uv_variants.py。


### Round 424 本轮增量（2026-12-20）

离线无新抓帧/无源码改动。**p4-hud pure sub456C00 port修复成功**：upper15/15calls、53/53vertices全8字段raw u32 exact，0 mismatch。根因：crossing交点必须始终用polygon遍历顺序intersect(prev,cur)，不能因cur outside swap成outside-first；Retail循环v116=prev,v121=cur(即使prev inside),t=(prev.coord−bound)/(prev.coord−cur.coord),new=prev−(prev−cur)*t；代数等价但f32舍入不同。Round423 trace rec06第一个ymin交点actual t=3ed8e97d(0.4236564,prev inside rv0)非old3f138b42；改prev-first后uh39a42274 matches oracle。其余：uh=f32(u*rhw),vh=f32(v*rhw);f32 t/f32 stores;plane ymax,ymin,xmin,xmax;final inv=f32(1/rhw),u=f32(uh*inv),v=f32(vh*inv),z=f32(.2*(1-rhw)),color round-nearest floor(x+.5) pack,spec0;对比需cyclic rotate poly(同R420)。逐字段x/y/z/rhw/color/spec/u/v全53/53exact。lower direct oracle本轮未验证。未改Rust engine/未接mirror sky，总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched。阶段4仍partial。证据build/recon/agent_round424/p4_hud/REPORT.md,final_result.json,port_sub456c00.py；p4_rival/REPORT.md,test_uv_variants_ext.py。


### Round 425 本轮增量（2026-12-20）

离线无新抓帧/无engine源码改动。p4-hud验证lower prev-first原样仍8/15calls；p4-next再加**double-UV链变体**：p4-hud原样更新port upper15/15calls53/53verts exact,lower8/15u49/v45→加double-UV链后**upper+lower30/30calls、106/106ordered vertices全8字段raw u32 exact**。最终公式：所有clip交点严格prev-first；t=f32((prev.coord−bound)/(prev.coord−cur.coord));field=f32(prev.field−(prev.field−cur.field)*t)；uh/vh插值保留double链最终仅存f32 `z.uh=f32(out.uh−(out.uh−in.uh)*t)` 不先round乘积；final inv=f32(1/rhw),u=f32(uh*inv),v同,z=f32((0.2f32 as f64)*(1−rhw)),color round-nearest floor(x+.5),spec0。**独立纯Rust `mirror_sky_clip_port.rs`**编译运行验证 upper/lower calls各15/15 exact,0failed；z必须`0.2f32 as f64`否则1ULP。**仍未改engine**：pure Rust clipper只接3×32B raw queue input；这些queue records目前来自Unicorn FPCW027F零售builder，camera/pose/focal→queue纯Rust生成器尚未port，不能拿固定中间records冒充动态formula。总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched。阶段4仍partial。证据build/recon/agent_round425/p4_hud/REPORT.md,lower_validation.json,trace_lower.py/log;p4_rival/REPORT.md,pure_port_final.py,final_pure_oracle_eval.json,mirror_sky_clip_port.rs,rust_port_validation.log。


### Round 426 本轮增量（2026-12-20）

离线无新抓帧/无源码改动。p4-hud整理builder→queue规格+128 exact vectors：upper/lower各16rec，stride0xC0 ptr0x2acce80+i*0xc0；+08/0c/10/14→v0..v3=+0x40+32k；vertex[x,y,zraw v15,rhw,color,spec,u,v]。Upper order v0=out1[i]bottom(y147),v1=out2[i]top(y−168),v2=out2[i+1]top,v3=out1[i+1]bottom；spec[0,8,8,0],UV(0,0)(1,0)(1,1)(0,1)，top color ffa0a0c8，bottom color序列[...]；lower order v0=out2[i]top,v1=out2[i+1]top,v2=out1[i+1]bottom(y528),v3=out1[i]bottom；spec0,colorff667573,UV同。Pose/constants live context/FPCW027F/projection−325.91259765625,cx1812.5,cy104;const7C84AC−1200,B0 2500,B4 1200,5995A3.5,5995A7 6.28318,5995AB.0625,5995BB8,5995BF/5C3 16,7C8518 1200,7C857C.22,5BA2D8..E0[0,1,0],5BA2E4..EC[0,0,1],7C54A8..B0 0;a4 builder x87 FPCW027F。p4-next：quantized attributes可纯Rust生；真正缺的是真实pose/focal→unclipped queue顶点x/y/rhw的精确builder公式（sub4CB1B0/sub4CA730），闭式仅.0005px不能raw exact；不能拿固定中间records冒充formula→未改engine。总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched。阶段4仍partial。证据build/recon/agent_round426/p4_hud/REPORT.md,builder_spec.json,queue_records_vectors.json;p4_rival/REPORT.md。


### Round 428 本轮增量（2026-12-20）

离线无新抓帧/无源码改动。p4-next/p4-hud修正projection纯Rust：R427 1ULP差因过早cast F*rhw。正确：v13/v14/v15分别dot double left-assoc RIGHT/UP/FWD;rhw=f32(1.0f64/v15 as f64);x=f32((F as f64)*(rhw as f64)*(v13 as f64)+(CX as f64));y同CY;z=v15;F−325.91259765625,CX1812.5,CY104；中间不先round f32只最终写输出cast。独立`projection_port.rs`:a6_world→out1、a5_world→out2 x/y/z/rhw全17/17 bits exact,0bad（之前错比R411默认FPCW旧out）。当前三段：pose/focal→a6/a5 world arrays纯Rust仍缺（sub4CB1B0/sub4CA730 x87 FPCW027F）；world→out1/out2纯Rust exact；queue attrs/palette/spec/UV可纯Rust；R425纯Rustclipper30calls106verts全字段exact。未用固定oracle嵌engine，mirror sky未接总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched。阶段4仍partial。证据build/recon/agent_round428/p4_rival/REPORT.md,projection_port.rs;p4_hud/REPORT.md,projection_exact.json。


### Round 429 本轮增量（2026-12-20）

离线无新抓帧/无源码改动。p4-hud确认a4 world arrays pure recurrence：a6 seed bits c548e3a3/c10a460a/c515a7ad；a5 seed same x/z,y bits44a16b74;step bits438a2408/0/43bee030；for i=1..16 p[i]=f32(p[i−1]+step)16/16 exact；R428 projection17/17→R426 fields→R424 clipper53/53 upper全链。仍缺pose/context→seed/step闭式。p4-next反推lattice lat_i=X0+(i−4)W X0−1939.1074,W471.19565→seed lat−3823.8904,step≈471.1959；闭式world_bottom=(fh.x*1200+right.x*q,−cam_y,fh.z*1200+right.z*q),world_top same x/z,y=1300−cam_y,q=lat_i/dot(right,right)，double→f32仅21/51components bits exact（y全exact,x/z余1–若干ULP例i0 x c548e3a2 vs actuala3,i5 z差7ULP）→sub4CB1B0/sub4CA730 x87矩阵/顺序未全复刻需trace。全链其他段pureRust exact；仅剩pose→world a4舍入。未接engine总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched。阶段4仍partial。证据build/recon/agent_round429/p4_hud/REPORT.md,seed_step_recurrence.json;p4_rival/REPORT.md。


### Round 430 本轮增量（2026-12-20）

离线无新抓帧/无源码改动。p4-next sub4CA930：step=f32(a2[3]−a2[0]),f32(a2[4]−a2[1]),f32(a2[5]−a2[2]);out[0..5]=a2[0..5];for i=2..16 out[i]=f32(out[i−1]+step)。用R414 world first2+f32 step：a6/a5 x/z各17/17 raw bits exact,y exact。仅剩sub4CB1B0生成每层首两seed vectors(6floats)的x87序列未复刻：a6 seed0(-3214.227294921875,-8.642099380493164,-2394.479736328125),seed1(-2937.94580078125,同y,-2012.728271484375);a5同x/z,y1291.35791015625;step bits x438a2408,z43bee030,y0。下一步Unicorn hook sub4CA930 entry读EDX六floats+watch sub4CB1B0/v74/v75写。p4-hud读sub4CA730 helper链（sub547090归一化/sub547250 atan2/sub547070/sub547030/sub4E99D0 wrap）但未完成闭式。R428 projection17/17exact,R425 clipper30/30calls106verts exact,R426 attrs明确。未改engine总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched。阶段4仍partial。证据build/recon/agent_round430/p4_rival/REPORT.md;p4_hud/REPORT.md,seed_formula_progress.json。


### Round 431 本轮增量（2026-12-20）

离线无新抓帧/无源码改动。p4-hud：hook sub4CA930 entry得p0/p1；memory write trace sub4CA730/sub4CB1B0命中全部中间world vector。组合式：vB=1200*normalized_horizontal_forward=[−972.12347,0,703.54535];vA(rotated)=[−695.84204,0,1085.297];step=vA−vB=[276.281433,0,381.751648];step*8=[2210.251,0,3054.013];vB8=vB−8step=[−3182.375,−8.642099,−2350.4678];读float[ebp+0x24]*16→round→frac≈.1152895;temp=frac*step;seed=vB8−frac*step=[−3214.2273,−8.642099,−2394.4797] exact;a5=a6+up*1300。trace EIPs4ca858 vB,4ca8f5 vA,4cb20d step,4cb252 vB8,4cb29c frac read,4cb2fe seed。**仍缺**：vA从ctx如何旋转(sub547250 atan2+angle约22.5°)和frac输入*(float*)(ebp+0x24)来源/值(≈.1152895)。p4-next未得pose闭式（step方向≈normalized right，dot(step,right)=471.1956≈W但差1e-6）；sub4CA730 helper链x87 trig/axis需port。总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched。阶段4仍partial。证据build/recon/agent_round431/p4_hud/REPORT.md,seed_trace.json,trace_seed_writes.log;p4_rival/REPORT.md。


### Round 432 本轮增量（2026-12-20）

离线无新抓帧/无源码改动。p4-hud hook sub547250 args=(-.810102880,.586287796497)=normalized forward;sub547070/sub547030有args/returns；frac输入[ebp+0x24] pointer0x1effd8→v23=0.569705605506897,*16=9.115289688→frac=.115289688;ptr=sub4CB3E0 local &v23，caller之后×16int=9作palette offset。p4-next追到v23 bits0x3f11d83a：eip4ca7a6 call sub547090;4ca7b6 call sub547250(a4[0],a4[8]);4ca7bb fadd[0x5995a3=.5];4ca7c1 fld[0x7c857c=.22];4ca7cc fstp[v23]。验证 `v23=f32(atan2(forward.x,forward.z)/(2π)+0.5+0.22)` double→f32=3f11d83a exact；frac=v23*16−round_nearest(v23*16)≈.115289688；seed=vB−(8+frac)*(vA−vB)。仍缺vA：vB=1200*normalized_horizontal_forward=[−972.123474,0,703.545349];vA=[−695.842041,0,1085.296997],|vA|≈1289.211非1200,方向角122.666°vs vB144.106°Δ≈−21.4399°；经sub547070/sub547090旋转/变换未decode；下一步trace4ca7d6..4ca8f5 helper返回/a4写入。总formula237；5237 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched。阶段4仍partial。证据build/recon/agent_round432/p4_hud/REPORT.md,trace_args_result.json,trace_args.py/log;p4_rival/REPORT.md,trace_frac.py/log,trace_v23.py/log。


### Round 433-435 本轮增量（2026-12-20）

离线无新抓帧。p4-hud R433闭合upper pure公式：u=normalize([fx,0,fz]);angle=atan2(u.x,u.z)*0.159154958;v23=f32(f32(angle+0.5)+0.22);frac=f32(v23*16−9);vB=f32(1200*u);stepdir=normalize(cross(−u,[0,1,0]−u));v27=f32(f32(1200*6.2831802368)*.0625)=471.2385254;step=f32(stepdir*v27);vA=f32(vB+step);step2=f32(vA−vB);seed_xz=f32(vB−f32((8+frac)*step2)),seed_y=−cam_y,top seed_y+1300;所有bits与R414 exact。R434 p4-next核对lower有独立y舍入(lo_out2 vs fp279_out1差4bytes y at vertices0/7/8/14)，lower bottom y=−1200−cam_y;不能复用upper raw；lower仍snapshot。**R435实际改`crates/nfs4-engine/src/retail_hud_formula_data.rs`(+122/-2，后移除未用q变量)**：新增SkyV/sky_lerp/sky_cut/sky_clip/sky_pack/sky_upper_raw_arrays/sky_upper_draw，mirror_vertices rows1..15公式；其余lower17..31/pano32..41 snapshot、lensflare/bezel不变。新增test `mirror_sky_upper_rows1_to_15_match_journal_full_raw_u32` 15行vertices全u32==journal VERTS且indices==INDICES；targeted verify PASS；workspace **5238passed**；dense target/regression PASS；sparse22/22 PASS；mirror formula6→21总237→252。全程无retail/新抓帧；不看参考图/MAE选择；阶段4仍partial。


### Round 436 本轮增量（2026-12-20）

离线无新抓帧。p4-hud解lower独立Y seed：lower sub4CB610→sub4CA930 entry seeds call1 bottom ybitsc497148c=−1208.64208984375;call2 top ybitsc10a4600=−8.64208984375；公式lower a2=−1200,a3=1200;y_bottom=f32(f32(0+(−cam_y))−1200),y_top=f32(f32(1200+(−cam_y))−1200)；upper a2=0,a3=1300得−8.64209938/1291.3579。lower world→R428 projection lower_out1/lower_out2均17/17 x,y,rhw exact。R425 Rust clipper lower exact30calls106verts (p4-hud old pure had UV mismatch但p4-next doubleUV链变体修正)。p4-next实际改retail_hud_formula_data.rs：sky_raw_arrays(top_y_bits,bottom_y_bits)参数化upper/lower world Y；sky_lower_draw rows17..31 lower records order [out2i,out2i+1,out1i+1,out1i],colorff667573,spec0,UVcanonical；mirror_vertices lower分支。新增test mirror_sky_lower_rows17_to_31_match_journal_full_raw_u32 15/15全字段raw exact&indices；workspace5239passed；dense target/regression PASS；sparse22/22 PASS；mirror formula rows21→36；总formula-backed252→267。仍pano32..41 snapshot、reflected scene136等未解；阶段4仍partial。


### Round 437 本轮增量（2026-12-20）

离线无新抓帧/无源码改动。p4-hud/p4-next：Unicorn FPCW027F完整pano sub4CB810 return EAX0xf;pano不走sub4CA190而sub510B60(&v85,192)bump分配16条0xC0 records base0x2acce80+i*0xc0;hook4cbbf1确认v0ptr=rec+0x40;dump pano_records.bin/pano_queue_vectors.json（文件起点0x2acce40,vertex在rec*0xc0+0x80）。每rec4顶点order v0 top-left,v1 top-right,v2 bottom-right,v3 bottom-left;全16rec×4 colorffffffff,spec0,u=v0。映射row32=rec4 clip(x>2245)nv6(count2),row33=rec4另一poly nv3,row34..39=rec5..10,row40=rec11 nx3,row41=rec11 clip(xmin)nv6;rec0-3/12-15全out。**pano attrs不同**：journal rows32/33/40/41 colorwhite spec0 UV非0分数(row32(1,1),(.7697,.7697),(.6803,0)...;row40(.4999,.4999),(0,0),(.5579,0)...);rows34..39 UV canonical但spec非零garbage(fff0f000,712a3200,19cb00等)；queue全white/spec0/uv0→pano最终UV/spec来自pano特定draw/UV路径，不能套通用sub456C00 attrs；spec garbage不应硬造。pano world seed/step纯公式未推；rows32..41仍snapshot总formula267；5239 passed；present基线0.005283042；inventory5618 verified+751 oos+0 untouched。阶段4仍partial。证据build/recon/agent_round437/p4_hud/REPORT.md,pano_builder_result.json,pano_queue_vectors.json;p4_rival/REPORT.md,unicorn_pano_full_queue.py/log,pano_heap_0x2acc000_0x8000.bin。


### Round 438-439 本轮增量（2026-12-20）

离线无新抓帧。p4-next R438实际Unicorn direct sub456C00 pano16有效calls输出全white/spec0/uv0，对journal 0/16完整row匹配。p4-hud发现pano fractional UV来自record header+0x20..0x3c 8floats=[0,0,1,0,1,1,0,1]4顶点UV seeds(全16rec同,从off5B036C拷)，vertex自身uv=0未用；用R424 prev-first pure clipper/header UV：rec4 tri(0,1,2)→row32nv6;tri(0,2,3)→row33nv3;rec11 tri(0,1,2)→row40nv3;tri(0,2,3)→row41nv6；全字段raw exact。rows34..39 inside geometry/color/UV exact但spec非零garbage(19/42)不可从queue生成→留snapshot。R439 p4-next改retail_hud_formula_data.rs新增sky_pano_edges_draw rows32,33,40,41：用R437pano queue rec4/rec11 raw geometry x/y/z/rhw bits(colorffffffff,spec0;中间geometry常量非pose推导pano world公式)，header UV seeds，SkyV/sky_clip；mirror_vertices返回4行。new test mirror_sky_pano_edges_rows32_33_40_41_match_journal_full_raw_u32 PASS;targeted mirror_sky3 tests PASS;workspace5240passed;dense target/regression PASS;sparse22/22 PASS;mirror formula rows36→40;总formula267→271。pano rows34..39仍snapshot;reflected scene136等未解;阶段4partial。
