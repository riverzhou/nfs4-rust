# 五阶段目标（2026-12-18 再次重设，当前唯一路线）

> 用户重新指定的顺序。**阶段 1 未完成不进入阶段 2 的“全量验收”；阶段 4/5
> 只能在阶段 1–3 的数值闭环之后进行**。可以并行做阶段 2 的预研，但不得用图像
> 指标替代内存证据。自动推进，不再询问用户。
>
> 本页取代旧的四阶段口径（[4 阶段归档](PHASE_GOALS_4STAGE_ARCHIVE.md)）。
> 自本轮起，旧文里围绕 `pairfinal.rdc_4k.png` 的 MAE 调参记录只算历史证据，
> **不再是工作目标、通过条件或调参信号**。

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
- `dump_state`：44 scalars、4 pointer arrays、3 inline arrays、8 Racer × 23 字段、
  1 CameraPose；两份 numbers-only golden：`docs/data/pairfinal_state.json`、
  `docs/data/gstate_frame1435_state.json`，`--check` 完全相等。
- `journal_extract`：220 张 CPU shadow PNG、`stream.bin`（NFS4JSTR v1，7404 draw /
  25,404 verts / 29,700 indices）、`events.json`、`baseline.json`、`manifest.json`。
- 派生 JSON/文本：`drawlist.json`（逐 draw 时间线/完整 state 快照）、`sky_plan`、
  `hud_plan`、`scene_overlay`；`journal_plan_check.py` 对顶点 f32/颜色/索引/状态
  位级校验。
- 一条命令：`bash scripts/extract_memory_dump.sh`（235 artifacts，manifest 记录
  每件 sha256）。证据审计见 [DUMP_COVERAGE.md](DUMP_COVERAGE.md)。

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
- [ ] **二级对象（其余）**：RacerInfo/agent 未命名字段的语义、camera 对象全字段、
      其他已定位静态数组与跨指针引用图。
- [ ] **AI 决策字段**：把 `agent_ptr`/其调用图的已证字段写进 YAML/JSON 和测试；
      未证字段只能做 raw 导出并标 UNKNOWN。
- [ ] **驾驶输入**：定位真正 race 控制量（steer/throttle/brake）的内存结构、地址、
      类型和本帧值，并证明与菜单鼠标/键盘状态是不同对象。
- [ ] **TLS RNG**：确认 flat dump 是否保存 TEB/线程局部 RNG；若没有，给出采集器
      缺口与下一次同帧采集需增加的字段；若堆里有副本则解析出来。
- [ ] **raw heap/驱动字节**：给出字节级边界结论（能解析 / 只是驱动或系统库 / 输入
      未采集），不能以“没时间”冒充已解析。
- [ ] **GPU-only 纹理**：确认当前 pairfinal 内 220 张 CPU shadow 之外的真实缺口与
      原因；列出是否需要下次采集加 CPU shadow，而不是伪造像素。

阶段 1 退出门槛：以上每项要么有可复现 JSON/BIN 与数值断言，要么有明确地址/
代码/字节证据证明当前输入不可恢复，并在覆盖账本中量化；`extract_memory_dump.sh`
退出 0 且 manifest 完整。

## 阶段 2 — 源码与逆向逐函数、逐算法对齐（用 dump 数值验证）

- 全量索引：[FUNCTION_INVENTORY.md](FUNCTION_INVENTORY.md) /
  `docs/data/function_inventory.json`（6369 个函数：514 lib、243 thunk、其余为
  游戏函数候选；很多 category 仍 unknown/hint）。
- 数值台账：[FUNCTION_ALIGNMENT.md](FUNCTION_ALIGNMENT.md)（当前仅约 18 行
  verified；大量函数 untouched）。每条必须是“反编译函数 → Rust 实现 → dump
  oracle/断言”。
- 任务顺序：
  1. 先把全量函数分成 lib/thunk（不作游戏对齐）、有明确语义、候选待读三档；
  2. 按调用图和内存证据优先：渲染/天空/光照 → 相机/发车格/倒计时/HUD → 圈时/AI
     → 输入/碰撞/音频/平台驱动；
  3. 每个函数写一行 ledger（verified/partial/unknown + 证据 + 测试名），并让
     `function_inventory` 的 status 从台账自动重算；
  4. 逐函数读反编译，纠正错误旧结论；发现源码缺失就补 Rust 函数或登记缺失。
- 退出门槛：所有非 lib/thunk 函数都有明确状态；`verified` 必须有 dump 数值断言，
  `partial/unknown` 写明缺口；不能把“能编译”或“图更像”算 verified。

## 阶段 3 — 纯内存数据调试（横切约束，立即执行）

- 禁止参考图调参；只允许 dump 字段/数组/顶点/UV/颜色/状态数值作为调参/修复
  信号。
- 建立并运行策略检查：新改动的证据引用不得是图片 MAE/SSIM；测试输出必须给出
  内存数值。
- 保留的 debug 环境开关只能用于读取/导出内存数据，不再做截图参数扫描；旧截图
  调参记录只留作历史。
- 退出门槛：代码/文档/提交信息中所有“对齐/修复”都以内存数值断言闭环，且策略
  检查通过。

## 阶段 4 — 实际发车倒计时场景 vs 内存 dump 同帧 Vulkan 帧

- 已有第一门槛：`scripts/check_memory_replay.sh` 的 NFS4MEMJ 只读 replay 与同帧
  RenderDoc Vulkan present **逐字节 0 差**（pairfinal frame 1455 等）。
- 但旧“engine path MAE 0.538”是靠把 journal 的 sky/HUD/scene draws 叠加到引擎
  场景上；它证明 overlay 能复现画面，不是“引擎按对齐后的函数重建倒计时场景”。
  不得把它当阶段 4 完成。
- 真正验收：
  1. 用阶段 2 对齐的函数/数据独立重建发车倒计时场景（车辆发车格、相机投影、
     天空、HUD、灯、倒计时状态）；
  2. 与同帧 `pairfinal.rdc_4k.png` 对照前，先做 journal draw 级数值对账（覆盖
     像素的 draw 号、顶点 Rvx/UV/color、state、纹理槽、z/rhw）；
  3. 最后才做 Vulkan present 图对比，报告 MAE/最大差/差异像素；若仍有差异，先回
     数值对账定位，不以参数扫图降 MAE。
- 退出门槛：引擎独立场景路径与内存 dump / Vulkan 帧在数据级和画面级都有可复现
  报告，并明确哪些差异未闭环。

## 阶段 5 — 最最后核对参考图

- 只有阶段 1–4 完成并通过门槛，才打开
  [REFERENCE_ACCEPTANCE.md](REFERENCE_ACCEPTANCE.md) 的三张参考图。
- 核对只作最终验收/回归报告，不参与算法或参数选择；旧 drift guard 数字不是
  目标，不能改 shader 去迁就旧 JPEG。
- 退出门槛：逐项列出通过项/未通过项/数据缺口，诚实给出最终结论。

## 自动执行队列（随每轮更新）

1. **P1-cover**：字节级覆盖账本已完成（见上）；剩余的是对象级审计，转入下项。
2. **P1-objects**：补 RacerInfo、AI 控制块等二级对象导出与校验（当前进行中）。
3. **P1-input**：驾驶输入内存结构定位（UNKNOWN，正在逆向）。
4. **P1-boundary**：TLS RNG / GPU-only 纹理 / raw heap 边界结论。
5. **P2-ledger**：让 function_inventory 用量台账自动重算并把新封闭函数升级。
6. **P2-render**：从反编译继续对齐光照/天空/相机/倒计时/HUD 的剩余算法。
7. **P3-policy**：加入/执行“禁止参考图调参”的检查脚本。
8. **P4-engine**：消除 overlay 依赖，做 draw 级数值对账，最后才比 Vulkan 帧。
9. **P5-reference**：前四阶段过门后才开始。

### 当前状态（本轮重设时）

| 阶段 | 状态 | 证据 |
|---|---|---|
| 1 内存 dump 解析 | **partial** | `extract_memory_dump.sh` 235 artifacts / 6.21 MB（含 coverage 与二级对象 BIN），但输入/RNG/raw heap 等语义缺口未全闭 |
| 2 逐函数对齐 | **partial** | 6369 条 inventory，约 18 行 verified，多数 untouched/unknown |
| 3 纯内存调试政策 | **active enforcement** | 本页硬规则；旧 MAE 调参不再作为任务；待加自动检查 |
| 4 引擎倒计时 vs Vulkan | **未完成** | memory replay oracle = 0 差已过；engine 独立路径未验证，旧 0.538 是 overlay 结果 |
| 5 参考图 | **未开始** | 等 1–4 完成；旧 metrics 仅历史 |

历史详细轮次记录见 [4 阶段归档](PHASE_GOALS_4STAGE_ARCHIVE.md)、
[STAGE3_COUNTDOWN.md](STAGE3_COUNTDOWN.md)、[DUMP_COVERAGE.md](DUMP_COVERAGE.md)。
