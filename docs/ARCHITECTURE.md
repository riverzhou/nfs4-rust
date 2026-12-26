# 架构（2026-12-26 现状）

还原目标：用 Rust 复刻 Need for Speed 4: High Stakes 4.50 的**观感与行为**，复用玩家自有资源。
本页描述当前代码的真实分层与数据流；历史架构见 [REBUILD_ARCHITECTURE.md](REBUILD_ARCHITECTURE.md) 等文档。

## 1. 分层

```
                  nfs4 (bin)                     nfs4-staterender (bin+lib)
        窗口/输入/事件循环/命令行             标准 gold_state → 标准引擎 → 4K 对比
                         │                                 │
                 nfs4-engine ─────────────────────────────┘
         相机/场景/CPU 变换/投影/光照/天空/HUD/菜单/比赛逻辑
          ├── nfs4-gfx：Vulkan 1.3 后端 + THRASH ABI（Rvx、状态、纹理、memjournal）
          ├── nfs4-assets：FSH/FRD/FCE/BNK/ASF/FFN/MNU/POS/TGA/SAVEDATA ...
          ├── nfs4-audio：确定性混音器/事件队列/BNK 适配/SDL3 设备
                                 │
                            nfs4-vfs：BIGF/VIV、QFS、大小写不敏感路径
```

- `nfs4-memory` 不在引擎依赖树内（仅 `nfs4-tools` 等工具/对齐使用）：全内存 dump 解析/符号/bridge。
- **nfs4-vfs** 是唯一知道磁盘容器布局的 crate。
- **nfs4-assets** 不依赖图形；所有解析器都带计数/偏移边界与回归测试。
- **nfs4-gfx** 不依赖资源格式；只消费已解码的顶点/纹理。`ash` 0.38 裸 Vulkan 1.3，
  不引入 wgpu/vulkano；WGSL 着色器在 `build.rs` 中用 `naga` 离线编译为 SPIR-V。
  `pipeline_cache.rs` 负责持久化 `VkPipelineCache`（默认 `cache/pipeline_cache.bin`，
  `NFS4_PIPELINE_CACHE` 可改路径/禁用），缓存驱动侧管线产物；见
  [PIPELINE_CACHE.md](PIPELINE_CACHE.md)。
- **nfs4-memory / nfs4-tools 对照工具** 与引擎运行时解耦：全内存 dump 对照代码保留在独立
  二进制里，不污染 release 运行时。
- **nfs4-align** 是逐函数 dump 对齐语料（约 1M 行，不参与运行时）。
- **内部模块化**：`nfs4-engine/src/lib.rs` 拆为 `engine_*.rs` 职责模块（构造/场景/重放/玩法/
  debug/render/track/hud/cars/菜单/状态…）；`nfs4-gfx/src/renderer.rs` 拆为 `renderer/*.rs`
  （init/texture/state/overlay/draw/depth_frame/window/helpers），`pipeline_cache` 独立。
  详见 [MODULARITY.md](MODULARITY.md)。
- **nfs4-thrash-driver** 是原版 32 位 `nfs4.exe` 的 Rust Vulkan 显示驱动：产物 `vulkan.dll`
  实现 47 个 `_THRASH_*@N` + `NFS4_GetFrameProbeStats`，转发到 `nfs4-gfx`；同一核心的 64 位库
  由 `nfs4-thrash-host` 冒烟/重放使用。**不覆盖原版 `vulkana.dll`**，通过 `THRASH_DRIVERNAME`
  选择；构建/使用/配置/源码布局见 [THRASH_DLL.md](THRASH_DLL.md)。

### 平台边界（2026-12-26）

平台相关的系统 API 调用集中在两个边界模块，渲染器与驱动核心保持平台无关：

- **`nfs4-gfx/src/renderer/platform/`**：`mod.rs` 定义 `SurfaceSource`（SDL / Win32）
  与编译时选中的 `Platform`；`windows.rs` 收拢 Win32 surface、FSE
  （`VK_EXT_full_screen_exclusive`）/ HWND 恢复、高精度 waitable timer 与 Win32
  Vulkan loader；`unix.rs` 收拢 Linux/macOS 的 loader 与 macOS portability
  enumeration。`pipeline_cache` 的原子替换也走该模块。共享的
  `renderer.rs`/`init.rs`/`window.rs`/`helpers.rs`/`depth_frame.rs` 不再有 OS
  行为分支，仍保留 Windows 专属公开构造器 `new_win32` 的 API 门，以及
  `alternate_present_mode` 的 `cfg(any(windows, test))`（FSE 模式选择，所有平台
  的单测都覆盖它）。`thrash.rs` 中既有的 `host-gamma-state` 分支未动，它不是
  OS 差异；renderer 模块里既有的 no-SDL / 非 Windows lint allow 也不属于 OS
  行为分支。
- **`nfs4-thrash-driver/src/platform/`**：Windows 直接 re-export 真实
  `gpu`/`win32` 模块；其他平台提供同签名的惰性 stub（返回 `false`/`None`/无操作），
  由调用方自然落到 CPU 状态模型。驱动 `lib.rs` 不再在每次 GPU/Win32 调用处写
  `cfg(windows)`；仅 32 位零售 `nfs4.exe` 的钩子/导出仍按
  `cfg(all(windows, target_arch = "x86"))` 或 `cfg(target_arch = "x86")` 门控
  （这些代码直接改原版 x86 代码/ABI，不能在别的架构编译）。

CI 对三平台 native x64/x64/arm64 build/test（含 Linux smoke）、i686 Windows
driver/host 与 Linux ARM64 core/tools 全部设 `RUSTFLAGS="-D warnings"`。

## 2. 两条渲染输入路径

### 2.1 金标准状态路径（当前最高准则）

```
gold_state/tickNNN/
  manifest.json  frame.json  camera.json  racers.json
  cloud.json     hud.json    globals/view/rng/weather.json
  geometry/{owncar,rivals,mirror}.json
  textures/*.fsh (SHPI / 0x7D BGRA8888)
        │
        ├─ nfs4-staterender::StateFs::load：schema/一致性/manifest SHA-256
        ├─ legacy::overlay_from_state → overlay.json
        ├─ cloud_grid_bytes → cloud_grid.bin（4056 B，169 格）
        └─ NFS4_GOLD_STATE_DIR → nfs4-engine::gold_state_runtime
                 │  owncar / rivals（非索引） + mirror（索引）
                 │  FSH 解码 → RGBA → THRASH TextureId
                 ▼
        nfs4 引擎 --config configs/state_bridge_grid.yaml
          --width 3840 --height 2160 --frames 2 --screenshot out.png
                 ▼
        nfs4-state-render::image::compare_pixels
          逐 RGBA8 字节比较；0 diff 才 exit 0；报告 compare.json
```

- 标准目录、字段来源、schema 见 [STATE_FILESYSTEM.md](STATE_FILESYSTEM.md)；
  工具见 [STATE_TOOLS_MANUAL.md](STATE_TOOLS_MANUAL.md)。
- `nfs4-state-dump capture|convert` 从原版进程断点 → raw bin → 标准目录；
  生成端只依赖已保存的 raw/windbg/overlay/geometry bundle（不在此处重复描述采集过程）。
- 干净环境由 `state-render::render::plan_render` 构造：只继承非 `NFS4_*` 环境，
  固定 6 个 canonical env 键、`NFS4_MSAA=8`、`NFS4_R725_MIRROR_TICK=<tick>`，
  绝不继承父 shell 的调试开关。

### 2.2 全内存 dump 对照路径（保留）

```
full process dump (*.bin) ──nfs4-memory──► ExtractedState / RetailRaceView
   │                                             │
   ├─ dump_state / dump_overview / dump_scan     ├─ state_bridge ↔ 引擎 HudRaceView
   ├─ journal_extract (NFS4JSTR → stream.json)   │
   └─ memory_replay / frame_replay（RenderDoc）  │
        └─ nfs4-gfx::memjournal / thrash 重放 ───┘
```

- 说明：[MEMORY_REPLAY.md](MEMORY_REPLAY.md)、[MEMORY_MAP.md](MEMORY_MAP.md)、
  [DUMP_COVERAGE.md](DUMP_COVERAGE.md)。
- 2026-12-26 清理删除了过期抓帧 oracle 目录；**代码、schema、docs/data 与
  `full dump` 对照 CLI 均保留**。

## 3. 帧流程（引擎当前路径）

1. 读取配置（纯 YAML）与可选 `gold_state` / captured overlay；加载资源与纹理。
2. 固定 64 Hz 模拟 tick（倒计时/发车/圈速/输入）；驾驶/对手/HUD 状态更新。
3. 更新相机（第三人称/自由/碰撞等），构建 view 与投影。
4. 场景/车辆/天空/云/HUD 各层生成 `Rvx`（32 B：`x,y,z,rhw,color,specular,u,v`）与索引。
5. `ThrashDriver` 管理状态机 → `Renderer` 的 Vulkan 缓冲区/描述符/管线/绘制调用。
6. 截帧/读回：`--screenshot` 在同一 command buffer 内把 present image 转到 TRANSFER_SRC
   并回读；`nfs4-state-render` 随后做 RGBA8 逐像素比较。

### Vulkan / THRASH 要点

- 实例 `apiVersion=1.3.0`；动态加载 `vulkan-1`，SDL3 负责窗口与 surface。
- `Rvx` 32 B 契约：屏幕空间、y 向下、`rhw=1/w`、颜色 D3DCOLOR。
- 顶点着色器由像素坐标精确重建 NDC（TwoSum + FMA 屏障），
  `gl_Position.w=1`（正 rhw）；负 rhw 走原有近裁剪约定。
- 颜色/UV 按 retail 做屏幕空间线性插值；预乘 UV 路径按 retail 除法。
- 雾、Gamma、alpha test、颜色键、深度/混合/裁剪状态由 THRASH 状态机和 push uniform 驱动。
- 纹理上传支持自动 mip 链与各向异性；`tupdate`/`tupdaterect` 只更新 level 0。
- 描述符：`SAMPLED_IMAGE` + `SAMPLER` + `UNIFORM_BUFFER_DYNAMIC`（动态 offset）。
- 所有 `unsafe` Vulkan 调用集中在后端；资源生命周期与验证层在 CI/本地金标准中回归。

## 4. 资源加载

```
GameData::resolve("DATA/TRACKS/UK/TR0.QFS")
  ├─ QFS? → decompress_qfs → SHPI → fsh::parse → RGBA8 → texture
  └─ TR.FRD → frd::parse
        blocks[]: vertices / shading / polygons / objects
        vroad[]: refPt / normal / forward / right / walls ...
  ▼
track::load → 13 字节多边形三角化/Quad 组装 → 平面/对象 UV → 按纹理分批
  ▼
engine::Mesh { vertices, batches }
```

- 车辆：`CAR.VIV` → `car.fce`（FCE 网格）+ TGA 车漆 + 调色/车牌表；
  车辆灯光自发光等细节由 `retail_*` 运行层生成。
- 音频：BNK（PCM / EA ADPCM / MicroTalk）→ 确定性混音器 → SDL3 音频回调；
  ASF 音乐循环。MicroTalk 全量解码已验证（见 ASSET_FORMATS_STATUS）。
- 赛道/车辆/纹理格式的置信度见 [ASSET_FORMATS_STATUS.md](ASSET_FORMATS_STATUS.md)。

## 5. 数据与确定性

- 模拟使用固定 64 Hz tick；输入/头文件状态可注入；标准状态目录是渲染的唯一数值输入。
- `gold_state` JSON 不做 pretty-print（manifest 记录字节数与 SHA-256，`.gitattributes` 防 CRLF）；
  重新生成用 `nfs4-state-dump convert`。
- 金标准对比报告写入 `<out>.compare.json`（RGBA 直方图、diff bbox、PNG sha 等），
  不依赖图像指标调参；数据/算法优先，像素对比只作最终验收。

## 6. 模块落点（后续）

| 能力 | 落点 | 资料 |
|---|---|---|
| 完整玩法/AI/菜单/回放 | `nfs4-engine` | OpenNFS 算法调研 |
| 多平台验证 | `nfs4-gfx` / `nfs4` / `scripts/verify_platform.sh` | [PLATFORM_VERIFICATION.md](PLATFORM_VERIFICATION.md) |
| 对齐语料回归 | `nfs4-align`（单独测试，勿和 workspace 一起暴力跑） | [FUNCTION_ALIGNMENT.md](FUNCTION_ALIGNMENT.md) |
| 模块化现状/拆分计划 | `nfs4-engine` / `nfs4-gfx` 大单体拆分（纯移动、保持金标准） | [MODULARITY.md](MODULARITY.md) |
| Linux ARM64/Snapdragon 870 | aarch64-unknown-linux-gnu + Turnip/freedreno + `NFS4_MSAA` | [SNAPDRAGON_870_LINUX.md](SNAPDRAGON_870_LINUX.md) |
