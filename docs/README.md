# 文档索引（2026-12-26 整理）

仓库有 400+ 个 Markdown 文件，其中绝大多数是历史上按轮次留下的交接/审计记录。
**先看本页与根 [README](../README.md)**；下面的“当前文档”是维护中的口径，
“历史文档”只保留过程证据，不代表当前状态。

**当前里程碑 tag：`playable-demo-2026-12-26`**（2026-12-26 可玩 Demo）。新会话先看
[HANDOFF_2026-12-26_PLAYABLE_DEMO.md](HANDOFF_2026-12-26_PLAYABLE_DEMO.md)：现状、验收命令、审计与跨平台证据、规则、下一步。

## 当前文档（按推荐阅读顺序）

| 文档 | 内容 |
|---|---|
| [README.md](../README.md) / [README.en.md](../README.en.md) | 项目总览（中文 / English）、最新发车对比图、状态矩阵、构建与法律 |
| [HANDOFF_2026-12-26_PLAYABLE_DEMO.md](HANDOFF_2026-12-26_PLAYABLE_DEMO.md) | **当前交接（2026-12-26 可玩 Demo 里程碑）**：现状、验收命令、审计与跨平台证据、规则、下一步 |
| [GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md) | 唯一渲染验收基准：tick451 / tick640 金标准、硬判据、残差归因（A 0 diff，B 1 px known issue） |
| [MODULARITY.md](MODULARITY.md) | 模块化现状与拆分后的 engine_*/renderer/* 模块图 |
| [PLAYABLE_DEMO.md](PLAYABLE_DEMO.md) | 可玩 Demo 全流程（`--demo`）：标题卡 → 主菜单 → 比赛类型 → 单场设置 → 选车/选赛道 → 读盘 → 倒计时 → 比赛 → 成绩；原版依据、边界与自动化走查 |
| [PIPELINE_CACHE.md](PIPELINE_CACHE.md) | 离线 SPIR-V、持久化 `VkPipelineCache`、`NFS4_PIPELINE_CACHE` 控制与边界 |
| [SNAPDRAGON_870_LINUX.md](SNAPDRAGON_870_LINUX.md) | Linux ARM64 / Snapdragon 870 (Adreno 650) 构建、Vulkan 检查、缓存/性能指南（未实机验证） |
| [gold_standard/README.md](gold_standard/README.md) | 金标准 PNG / manifest 入库与校验 |
| [STATE_TOOLS_MANUAL.md](STATE_TOOLS_MANUAL.md) | `nfs4-state-render`、`nfs4-state-dump` 操作手册（先读这个） |
| [STATE_FILESYSTEM.md](STATE_FILESYSTEM.md) | `gold_state/tickNNN` 标准文件系统 schema 与采集来源 |
| [STATE_RENDER_TOOL.md](STATE_RENDER_TOOL.md) | state-render 工具的数据流、CLI、错误处理与报告格式 |
| [GOLD_STATE_GEOMETRY.md](GOLD_STATE_GEOMETRY.md) | geometry JSON（owncar / rivals / mirror）字段说明 |
| [ARCHITECTURE.md](ARCHITECTURE.md) | 当前分层、渲染/资源/音频/内存数据流 |
| [STATUS.md](STATUS.md) | 当前一页纸状态与已知问题 |
| [PHASE_STATUS.md](PHASE_STATUS.md) | 五阶段索引（顶部为本轮更新后的结论） |
| [REPO_CLEANUP_2026-12-26.md](REPO_CLEANUP_2026-12-26.md) | 分支/worktree 清理、归档标签、审计修复清单 |

## 格式 / 平台 / 子系统

- 资产格式：[ASSET_FORMATS.md](ASSET_FORMATS.md)、[ASSET_FORMATS_STATUS.md](ASSET_FORMATS_STATUS.md)
- 图形契约：[THRASH_API.md](THRASH_API.md)、[THRASH_STATES.md](THRASH_STATES.md)、[VULKANA_SHADERS.md](VULKANA_SHADERS.md)
- 音频：[AUDIO.md](AUDIO.md)、[AUDIO_MODULE.md](AUDIO_MODULE.md)、[EACSND_RE.md](EACSND_RE.md)
- 玩法/配置：[SETTINGS.md](SETTINGS.md)、[SAVEDATA.md](SAVEDATA.md)、[MAIN_LOOP.md](MAIN_LOOP.md)、[ENGINE_MAP.md](ENGINE_MAP.md)
- 平台：[PLATFORMS.md](PLATFORMS.md)、[PLATFORM_VERIFICATION.md](PLATFORM_VERIFICATION.md)、[PORTING.md](PORTING.md)
- 原版 THRASH/Vulkan 驱动：[THRASH_DLL.md](THRASH_DLL.md)（当前，产物 `vulkan.dll`）、[HANDOFF_2026-12-18_DRIVER_AND_MEMORY.md](HANDOFF_2026-12-18_DRIVER_AND_MEMORY.md)（实机交接）
- 内存 dump 对照（代码保留）：[MEMORY_REPLAY.md](MEMORY_REPLAY.md)、[MEMORY_MAP.md](MEMORY_MAP.md)、[DUMP_COVERAGE.md](DUMP_COVERAGE.md)、[DUMP_UNKNOWN_GAPS.md](DUMP_UNKNOWN_GAPS.md)
- 逐函数对齐语料：[FUNCTION_INVENTORY.md](FUNCTION_INVENTORY.md)、[FUNCTION_ALIGNMENT.md](FUNCTION_ALIGNMENT.md)、[ALIGNMENT_SOURCES.md](ALIGNMENT_SOURCES.md)
- Schema：[schema/](schema/)；机器数据：[data/](data/)；金标准验证报告：[gold_standard/verification/](gold_standard/verification/)

## 历史文档（只作证据，不作当前验收）

以下类别是旧阶段的过程快照，保留原文以便追溯，**当前状态一律以上面“当前文档”为准**：

- `HANDOFF_*` / `ROUND*` / `HANDOVER.md` / `TICK451_PRESENT_BASELINE.md` — 逐轮交接与旧抓帧时间线
  （大部分文件顶部已有历史提示条）。
- `REFERENCE_ACCEPTANCE.md`、`HUD_ALIGNMENT.md`、`VISUAL_GAPS.md`、`FINAL_REPORT.md`、
  `STAGE5_FINAL.md`、`STAGE4_FINAL.md`、`STAGE4_STATUS.md`、`STAGE4_CLOSEOUT.md` — 参考图 MAE
  阶段与旧四/五阶段数值；**不是当前金标准口径**。
- `PHASE_GOALS_4STAGE_ARCHIVE.md`、`PLAN.md`、`NEXT_STEPS.md` — 旧计划快照。
- `THRASH_DLL_DEVLOG.md` — 驱动早期 D1/D2/MAD 过程记录（当前驱动指南见 `THRASH_DLL.md`）。
- `docs/research/` — 逐参考仓库调研（许可证/算法参考）。

> 历史文档里的 `MAE`、`B=1 px`、`14 px` 等数字来自各自的时点；当前唯一口径是
> `tick451 = 0 diff`、`tick640 = 1 px known issue`（见 [STATUS.md](STATUS.md)）。
