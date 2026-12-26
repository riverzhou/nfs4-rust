# 模块化 / 结构化 / 层次化评估（2026-12-26）

> 结论：**crate 边界和依赖层次已经清晰；但程序还不能称为“完全模块化”。**
> 仍然存在两个大的内部单体模块，需要后续在保持金标准不变的前提下逐步拆分。

## 1. 已经清晰的部分

| 层 | crate | 职责 |
|---|---|---|
| 容器 | `nfs4-vfs` | BIGF/VIV、QFS、大小写不敏感安全路径 |
| 格式 | `nfs4-assets` | FSH/FRD/FCE/BNK/ASF/FFN/MNU/POS/TGA/SAVEDATA 解码 |
| 图形 | `nfs4-gfx` | 裸 Vulkan 1.3、THRASH ABI、`memjournal`、`pipeline_cache`、shader（naga） |
| 渲染场景/玩法 | `nfs4-engine` | 相机、场景、投影、光照、天空、HUD/菜单、比赛逻辑、gold_state 运行时 |
| 音频 | `nfs4-audio` | 确定性混音、事件队列、BNK 适配、SDL3 设备 |
| 内存证据 | `nfs4-memory` | dump/符号/对象提取、bridge |
| 验收 | `nfs4-staterender` | 标准 `gold_state` → 标准引擎 → 4K 逐像素对比 |
| 工具 | `nfs4-tools` | 资源/状态 CLI、全内存 dump 对照二进制 |
| 对齐语料 | `nfs4-align` | 逐函数证据/模型，不参与运行时 |
| 应用 | `nfs4` | 窗口、输入、事件循环、CLI |
| 驱动宿主 | `nfs4-thrash-driver` / `nfs4-thrash-host` | 32 位零售钩子/宿主，无 asm |

依赖方向保持单向：`nfs4 → nfs4-engine → nfs4-gfx / nfs4-assets → nfs4-vfs`。
`nfs4-memory` 与对照工具不进入 release 运行时；`nfs4-staterender` 只读标准状态并调用标准引擎。
图形层新增的 `pipeline_cache.rs` 是独立小模块：负责 `VkPipelineCache` 的加载/保存/销毁，
不混入渲染器状态机。

## 2. 尚未完全模块化的部分（诚实列出）

| 文件 | 规模（约） | 问题 |
|---|---:|---|
| `crates/nfs4-engine/src/lib.rs` | 17k 行 | 同时承载 Engine 状态、启动/加载、场景绘制、天空、HUD、菜单、车辆/对手、比赛流程、大量调试开关 |
| `crates/nfs4-gfx/src/renderer.rs` | 8k 行 | 同时承载 Vulkan 初始化、swapchain、管线、纹理上传、overlay、深度探针、截图/读回、present 时序 |
| `crates/nfs4-assets/src/track.rs` | 3k 行 | TR0/FRD 高层组装与多种 track 特化逻辑混在一起 |
| 各 `retail_*_data.rs` | 大 | 零售派生的常量/快照数据，不是控制流；已独立成数据模块，但仍应视为生成/证据数据而非业务逻辑 |

因此当前状态是：

- **层次化（crate 依赖、职责边界、运行时/证据隔离）**：✅ 已做到。
- **结构化（数据类型、错误处理、测试、输入验证）**：✅ 大部分已做到，且经过多轮独立审计。
- **完全模块化（每个文件只承担单一职责、无大单体）**：❌ 还没有。

## 3. 后续拆分原则（不在本次文档轮强行改动）

1. 先锁定金标准：任何拆分必须保持 `tick451` 0 diff、`tick640` 1 px known issue。
2. 纯移动/纯提取，不改变浮点运算顺序、资源创建顺序、着色器源码或绘制顺序。
3. 建议的拆分方向：
   - `nfs4-engine`：`engine/{state,load,render,drive,sky,hud,menu,replay}.rs`；
     大 `retail_*` 调用点按领域封装成方法，`lib.rs` 只保留公开的 `Engine` 门面。
   - `nfs4-gfx`：`renderer/{init,swapchain,pipeline,texture,overlay,readback,device}.rs`；
     `renderer.rs` 保留 `Renderer` 门面与少量胶水。
   - `nfs4-assets::track`：`load`, `objects`, `markings`, `billboards`, `segments` 子模块。
4. 每个拆分步骤单独提交、单独复跑相关测试与金标准；不要与算法/性能改动混在一起。

## 4. 当前可执行的改进（本轮已完成）

- 新增独立 `nfs4-gfx/src/pipeline_cache.rs`（控制/加载/保存/错误处理集中，不改变渲染数学）。
- 新增 `nfs4-engine::scene::SceneEnv`（环境变量解释集中为一个小结构）。
- 之后新增文档：[PIPELINE_CACHE.md](PIPELINE_CACHE.md)、[SNAPDRAGON_870_LINUX.md](SNAPDRAGON_870_LINUX.md)。
