# 模块化 / 结构化 / 层次化（2026-12-26，第四轮改造后）

> 结论：**crate 边界、依赖层次和主要内部单体均已完成模块化拆分。**
> `nfs4-engine/src/lib.rs` 从约 17k 行降到约 1.1k 行，`nfs4-gfx/src/renderer.rs` 从约 8k 行
> 降到约 1.7k 行；业务代码按职责拆为独立模块文件。全部行为保持金标准不变
> （tick451 0 diff、tick640 1 px known issue）。

## 1. 分层（crate）

| 层 | crate | 职责 |
|---|---|---|
| 容器 | `nfs4-vfs` | BIGF/VIV、QFS、大小写不敏感安全路径 |
| 格式 | `nfs4-assets` | FSH/FRD/FCE/BNK/ASF/FFN/MNU/POS/TGA/SAVEDATA 解码 |
| 图形 | `nfs4-gfx` | 裸 Vulkan 1.3、THRASH ABI、`memjournal`、`pipeline_cache`、shader（naga） |
| 场景/玩法 | `nfs4-engine` | 相机、场景、投影、光照、天空、HUD/菜单、比赛逻辑、gold_state 运行时 |
| 音频 | `nfs4-audio` | 确定性混音、事件队列、BNK 适配、SDL3 设备 |
| 内存证据 | `nfs4-memory` | dump/符号/对象提取、bridge |
| 验收 | `nfs4-staterender` | 标准 `gold_state` → 标准引擎 → 4K 逐像素对比 |
| 工具 | `nfs4-tools` | 资源/状态 CLI、全内存 dump 对照二进制 |
| 对齐语料 | `nfs4-align` | 逐函数证据/模型，不参与运行时 |
| 应用 | `nfs4` | 窗口、输入、事件循环、CLI |
| 原版驱动 | `nfs4-thrash-driver` / `nfs4-thrash-host` | 32 位零售 Vulkan 驱动（`vulkan.dll`）/ 64 位冒烟宿主 |

依赖方向：`nfs4 → nfs4-engine → nfs4-gfx / nfs4-assets → nfs4-vfs`。
`nfs4-memory`、对照工具与 `nfs4-staterender` 不进入 release 运行时。
驱动产物为 `vulkan.dll`，经 `THRASH_DRIVERNAME` 使用，不覆盖原版 `vulkana.dll`。

## 2. nfs4-engine 内部模块（本轮拆分）

| 文件 | 行数 | 职责 |
|---|---:|---|
| `lib.rs` | ~1.1k | 公共类型、`Engine` 结构、兼容 re-export、单元测试、模块声明 |
| `engine_init.rs` | ~620 | `Engine::new`、隧道路径/镜头光晕/flare/probe 等初始化与辅助 |
| `engine_scene.rs` | ~1.15k | 对手绘制、场景光照、实时后视镜、尾灯 |
| `engine_replay.rs` | ~365 | gold_state 重放、纹理引用、owncar/rival replay、车牌 |
| `engine_gameplay.rs` | ~500 | 逆行、对手更新、驾驶更新、主 `update` |
| `engine_debug.rs` | ~670 | FRD/标记/地平线过滤等 debug 窗口 |
| `engine_render.rs` | ~2.9k | 主帧渲染编排（单一职责方法） |
| `engine_track.rs` | ~1.7k | 赛道加载/装配 |
| `engine_hud.rs` | ~3.5k | HUD 加载、文字、表盘、HUD 计划、retail HUD、发车灯 |
| `engine_cars.rs` | ~900 | 车辆生成、车距/朝向/时钟等车辆状态 |
| `engine_params.rs` | ~140 | 音乐/音频/菜单参数 getter/setter |
| `engine_state.rs` | ~450 | 菜单/存档/幽灵/对手/相机等状态 API |
| `engine_shadow.rs` | ~480 | retail 阴影安装、相机/车体/状态注入 |
| `engine_menu.rs` | ~590 | MNU 菜单背景、按键、导航、文字排版/绘制 |
| `engine_env.rs` | ~70 | 环境/光照/雾/几何参数收尾 |
| `engine_journal.rs` | ~440 | journal HUD 数据表、`hud_scales` |
| `engine_assets.rs` | ~450 | PNG/FSH/纹理辅助、journal 快照修正 |
| `engine_types.rs` | ~420 | `MenuKey`、`Rival`、`CarInstance`、`Spline` 等状态类型 |
| `engine_helpers.rs` | ~745 | 天空/道路/标记/隧道/音效/物理小函数、HUD 字体/纹理类型 |

所有方法模块通过 `impl Engine { ... }` 扩展同一类型；child 模块可通过 Rust 的模块隐私规则
访问父模块私有字段，跨模块方法使用 `pub(crate)` 保持原根模块可见性。`lib.rs` 保留公开 re-export，
外部 API 不变。

## 3. nfs4-gfx/renderer 内部模块（本轮拆分）

| 文件 | 行数 | 职责 |
|---|---:|---|
| `renderer.rs` | ~1.77k | 类型定义、全局配置、renderer 模块声明、helpers 私有导入、测试 |
| `renderer/init.rs` | ~880 | `new`/`new_win32`/`new_inner` 初始化 |
| `renderer/texture.rs` | ~1.1k | 纹理创建/上传/大块上传/rect 上传/读回 |
| `renderer/state.rs` | ~225 | 雾/gamma/view key/flags/alpha/depth bias/freeze/逻辑矩形状态 |
| `renderer/overlay.rs` | ~440 | overlay 生命周期、layer record/composite |
| `renderer/draw.rs` | ~850 | begin_frame、顶点/索引 ring、draw/draw_range/draw_movie、描述符 |
| `renderer/depth_frame.rs` | ~590 | depth probe、end_frame |
| `renderer/window.rs` | ~480 | wait/restore、capture、resize、FSE、surface recover、swapchain recreate/replace |
| `renderer/helpers.rs` | ~1.77k | 管线/framebuffer/renderpass/swapchain/image/format helper、Drop、present timing 类型 |

`pipeline_cache.rs` 仍是独立模块；`renderer/helpers.rs` 中 `unsafe fn` 等私有帮助函数改为
`pub(super)` 以保持原 renderer 模块内可见性。

## 4. 仍需注意的规模点（不是职责混合）

- `engine_hud.rs`（~3.5k）与 `engine_render.rs`（~2.9k）仍是较大的**领域模块/单一入口方法**；
  它们职责明确（HUD、主帧编排），后续可选做方法级拆分，但不再与加载/输入/网络等混在一起。
- `engine_hud` 的巨型 HUD 方法、`engine_render` 的 `render` 方法内逻辑保持原始浮点/绘制顺序，
  不做“为了短”的行为改动。
- `nfs4-align` 与大量 `retail_*_data.rs` 是生成的逐函数语料/零售数据，不是业务逻辑。
- `nfs4-thrash-driver` 继续按 `gpu.rs`、`overlay.rs`、`pose*.rs`、`win32.rs` 等模块拆分，
  `lib.rs` 保留导出/ABI 与全局状态。

## 5. 验收

- `cargo check --workspace --all-targets` 通过。
- engine 306、assets 53 (+1 ignored)、memory 59、staterender 25+8、vfs 5、gfx 24 tests 通过。
- `nfs4-state-render tick451` = **0 diff exact**；`tick640` = **1 px known issue** 不变。
- 拆分是纯模块移动：没有修改数学、资源顺序、WGSL、资源/场景算法。
