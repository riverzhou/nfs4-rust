# NFS4 — Need for Speed: High Stakes 的 Rust 跨平台重建

[中文](README.md) | [English](README.en.md)

用 **Rust** 重建 *Need for Speed 4: High Stakes*（1999，EA/Watcom，`nfs4.exe` 4.50 系列），
直接复用玩家自有的原版资源（VIV/QFS/FSH/FRD/FCE/BNK/ASF/MAD）。
图形统一走 **Vulkan 1.3（裸 `ash`，不使用 wgpu/vulkano）**，接口对齐原版 THRASH ABI；输入用 SDL3。
目标平台：Windows 10/11 x64、macOS 26+ Apple Silicon（KosmicKrisp）、Ubuntu 26.04+ x64；
Linux ARM64（含 Snapdragon 870/Adreno 650）是待实机验证的目标，见
[docs/SNAPDRAGON_870_LINUX.md](docs/SNAPDRAGON_870_LINUX.md)。

> **可玩里程碑（2026-12-26）**：`nfs4 --demo` 从标题卡一路进入比赛，**用户实机手动确认能进入赛道**；
> 自动帧脚本走查还覆盖暂停、成绩页与再来一局。里程碑 tag：`playable-demo-2026-12-26`。
>
> **金标准渲染（2026-12-26）**：标准 `gold_state` 内存 dump 的结构化数据 → 标准纯 Rust 引擎 →
> 4K 金标准逐像素对比已跑通。`tick451` 倒计时帧 **0 diff（exact_equal）**；
> `tick640` 发车后 2 s 帧 **8,294,399 / 8,294,400 像素一致**，仅剩 `(1517,144)` 的 1 LSB 差异
> （NVIDIA 对 naga 形态 SPIR-V 的 FMix/Pow codegen 差，用户确认是 **known issue**，不是几何、
> 纹理、采样、深度或绘制顺序问题）。**双金标准 100% 尚未全达，不把 tick640 写成 0 diff。**

![最新发车对比：原版 4K 金标准 vs 纯 Rust 重渲染](docs/images/gold_compare_tick640.png)

*上图为 tick640 发车后 2 s：左 = 原版零售 Vulkan present 的 4K 金标准帧；右 = 本仓库
`nfs4-state-render` 用标准 `gold_state/tick640` 的结构化状态与 FSH 贴图、经纯 Rust 引擎重渲染的
同一帧。展示图 3288×1136，由 `scripts/make_gold_compare.py` 从两张 3840×2160 原图等比例缩放并
逐像素核对生成；唯一已知残差已在右图标出。*

> **许可证：GNU GPL v3.0 或更新版本**（[LICENSE](LICENSE)）。
> **本项目不附带任何 EA 游戏数据。** 需要自己合法持有的 NFS4 安装目录（含 `DATA/`）。
> 仓库中 `gold_state/`、`docs/gold_standard/`、`build/recon/round725/` 的数据是用户明确授权入库的
> 测试证据；`nfs4.exe` / 其他游戏资源不在仓库中。

---

## 金标准：原版 vs 纯 Rust

唯一验收基准是两张原版 3840×2160 Vulkan present 截图（第三人称 Heli Cam、60 fps、MSAA 8）：
[tick451_countdown.png](docs/gold_standard/tick451_countdown.png) 与
[tick640_gostart+2s.png](docs/gold_standard/tick640_gostart+2s.png)。
来源、sha256、同帧判据见 [docs/gold_standard/manifest.json](docs/gold_standard/manifest.json)。

| 帧 | 标准命令 | 纯 Rust 结果 | 报告 |
|---|---|---|---:|
| tick451（倒计时） | `nfs4-state-render tick451` | **0 diff**，8,294,400 / 8,294,400 RGBA8 完全一致，max Δ 0 | [compare JSON](docs/gold_standard/verification/tick451.compare.json) |
| tick640（发车后 2 s） | `nfs4-state-render tick640` | **1 px**，8,294,399 / 8,294,400 一致，max Δ 1 (blue)，MAE RGB 4.0187757e-8 | [compare JSON](docs/gold_standard/verification/tick640.compare.json) |

- 残差 `(1517,144)`：ours `(63,64,44)` vs gold `(63,64,45)`。同一 GPU/驱动、顶点/NDC/depth/sample
  输入逐位相同；GPU 对 naga 形态 SPIR-V 的 `FMix`/`Pow` 舍入差 2 ULP，跨过 1 个 UNORM8 阈值。
  retail glslang FS 注入诊断可两帧 0 diff，但那是游戏数据派生物，**不入库、不作正式路径**。
- 这两帧之后，**渲染像素验收只看两张金标准**；旧参考图 MAE 阶段已归档为历史证据，不再作门槛/调参信号。
- 复现：

```bash
cargo build -p nfs4 -p nfs4-staterender
./target/debug/nfs4-state-render tick451      # exit 0（0 diff）
./target/debug/nfs4-state-render tick640      # exit 4（1 px known issue；--allow-diff 可强制 exit 0）
python scripts/check_gold_standard.py
python scripts/make_gold_compare.py           # 重生成 README 对比图
```

- 对比图：[gold_compare_tick451.png](docs/images/gold_compare_tick451.png) ·
  [gold_compare_tick640.png](docs/images/gold_compare_tick640.png)。
- 操作手册：[docs/STATE_TOOLS_MANUAL.md](docs/STATE_TOOLS_MANUAL.md) ·
  状态 schema：[docs/STATE_FILESYSTEM.md](docs/STATE_FILESYSTEM.md) ·
  工具说明：[docs/STATE_RENDER_TOOL.md](docs/STATE_RENDER_TOOL.md)。

### 保留：全内存 dump 对照代码

“全内存 dump 对照”专用代码全部保留（旧抓帧 oracle 数据已清理，不再作验收）：

- `crates/nfs4-memory` — 进程 dump 的指针表/对象提取、符号、bridge。
- `crates/nfs4-gfx/src/memjournal.rs` — `NFS4MEMJ` 内存 journal 解析/重放事件。
- `crates/nfs4-tools/src/bin/` — `memory_replay`、`frame_replay`、`journal_extract`、`dump_state`、
  `dump_overview`、`dump_scan`、`state_bridge`。
- 文档：[docs/MEMORY_REPLAY.md](docs/MEMORY_REPLAY.md)、[docs/MEMORY_MAP.md](docs/MEMORY_MAP.md)、
  [docs/DUMP_COVERAGE.md](docs/DUMP_COVERAGE.md)。

2026-12-26 的清理只删除了**过期分支、临时 worktree 与旧抓帧 oracle 目录**；所有旧分支 tip 保存在
本地与双远端共有的 `archive/pre-branch-cleanup-2026-12-26` 标签里，`master` 是唯一活跃分支。
记录见 [docs/REPO_CLEANUP_2026-12-26.md](docs/REPO_CLEANUP_2026-12-26.md)。

---

## 快速开始

```bat
:: Windows：Rust + MSVC Build Tools（link.exe + Windows SDK/UCRT）+ CMake（Ninja 可选/推荐）+ C 编译器
:: SDL3 由 sdl3 crate 从 C 源码静态构建；详见下方“纯 Rust 与 MSVC”
cargo run --release -p nfs4 -- --game E:\NFS4 --track UK --car B911
```

```bash
# Linux / macOS（需要自己的 NFS4 数据目录）
cargo build --release -p nfs4
./target/release/nfs4 --game /path/to/NFS4 --track UK --car B911
```

窗口内：`W A S D` 移动/驾驶，鼠标转向，`Space`/`Shift` 升降，`F11` 全屏，`Esc` 退出。
`--frames N --screenshot out.png` 渲染 N 帧后写 PNG；`--car B911` / `--no-car` / `--selftest` 可用。
不传 `--track` 且配置未提供 track 时进入内置棋盘格调试场景；找不到游戏目录时只警告并回退。

**可玩 Demo（从片头到发车）**：

```bat
cargo run --release -p nfs4 -- --game E:/NFS4 --demo
```

标题卡 → 主菜单（原版 `SETUP.MNU` 标签）→ 比赛类型 → 单场比赛设置 → 车辆 Showcase
（22 辆；13 辆有 `fedata` 规格页）→ 赛道幻灯片（19 条）→ 读盘 → 8 s 倒计时/发车灯 → GO → 驾驶 →
成绩页 → 再来一局/改设置/回主菜单。`↑↓←→` 选择，`Enter` 确认，`Esc` 返回/暂停；比赛中
`W` 油门、`S` 刹车、`A/D` 转向。`--demo-script "帧:动作,..."` 可做隐藏窗口的帧脚本自动走查。
流程的原版依据、已做/未做边界和截图见 [docs/PLAYABLE_DEMO.md](docs/PLAYABLE_DEMO.md)。
片头 FMV（`NFSTITLE.MAD`）尚未解码，标题卡是原版 TITLE 美术的站内替代；其它比赛模式
与生涯/多人/Options 等只提示未包含。

**2026-12-26 用户实机手动确认：`--demo` 能进入赛道。** 自动帧脚本走查另覆盖暂停、成绩页与再来一局。

标准状态/资源工具：

```bash
nfs4-state-render tick451                       # 标准 gold_state → 引擎 4K → 对比金标准
nfs4-state-dump convert tick451                 # raw dump + aux bundle → gold_state/tick451
nfs4-state-dump capture 451 --pid <PID>         # 生成 cdb 断点脚本并 attach（Windows cdb）
nfs4-tools viv-list  E:/NFS4/DATA/CARS/B911/CAR.VIV
nfs4-tools track-info E:/NFS4 UK
nfs4-tools bnk-wav   E:/NFS4/DATA/AUDIO/SFX/GEN.BNK 5 build/gen.wav
nfs4-tools verify    E:/NFS4                    # 全量资源校验
```

**平台边界**：后文的 32 位 THRASH 兼容驱动用于 Windows 上的原版 `nfs4.exe`；
**Linux ARM64 不构建也不使用它**（Linux 跑不了原版 32 位 exe）。Linux ARM64 / Snapdragon 870
运行的是本仓库原生 Rust 64 位引擎 + `nfs4-gfx` Vulkan；准备、Vulkan 能力检查、`NFS4_MSAA` 与
pipeline cache 用法见 [docs/SNAPDRAGON_870_LINUX.md](docs/SNAPDRAGON_870_LINUX.md)。


---

## Rust THRASH/Vulkan 驱动（原版游戏用 `vulkan.dll`）

`crates/nfs4-thrash-driver` 是**专门给原版 32 位 `nfs4.exe` 的 Rust Vulkan 显示驱动**：
它实现原版 THRASH 导出（47 个 `_THRASH_*@N` + `NFS4_GetFrameProbeStats`，与零售导出表同集合），
把 draw/state/texture 交给 `nfs4-gfx` 的 Vulkan 1.3 后端。同一核心也编译为 64 位库给
`nfs4-thrash-host` 冒烟/重放。**产物叫 `vulkan.dll`，不覆盖原版 `vulkana.dll`**；用
`THRASH_DRIVERNAME` 选择即可。当前状态：64 位 lib 测试 114、32 位 128 通过；32/64 host 冒烟通过；
测试副本可启动、进入菜单并自动进入 HILLS 起跑格渲染。

```bat
:: 32 位原版游戏驱动 + 32 位冒烟 host
rustup target add i686-pc-windows-msvc
cargo build --release -p nfs4-thrash-driver -p nfs4-thrash-host --target i686-pc-windows-msvc
:: 64 位驱动核心 + 64 位冒烟 host
cargo build --release -p nfs4-thrash-driver -p nfs4-thrash-host
:: 冒烟测试
target\release\nfs4-thrash-host.exe
target\i686-pc-windows-msvc\release\nfs4-thrash-host.exe
cargo test -p nfs4-thrash-driver --lib
cargo test --target i686-pc-windows-msvc -p nfs4-thrash-driver --lib
```

产物：`target\i686-pc-windows-msvc\release\vulkan.dll`、`target\release\vulkan.dll`、
`target\...\release\nfs4-thrash-host.exe`。驱动本体只需要 MSVC 链接器/CRT，不构建 SDL3，
不需要 CMake/Ninja/Vulkan SDK（`build.rs` 用 Rust naga 离线编译 WGSL→SPIR-V）。

使用（不改 `E:\NFS4`，不用覆盖原 DLL）：

```bat
set THRASH_DRIVERNAME=D:\GitHub\nfs4\target\i686-pc-windows-msvc\release\vulkan.dll
E:\NFS4\nfs4.exe
```

- `THRASH_DRIVERNAME` 接受 DLL 全路径（`docs/THRASH_API.md` §1.2）；关闭窗口/清空变量即回退原版驱动。
  目标系统需要 32 位 Vulkan loader/驱动；32 位 `vulkan.dll` 不能被 64 位程序加载。
- 该驱动**不生成日志文件**，也未安装 `log` facade；没有 `NFS4_THRASH_LOG`/`LogLevel` 日志开关
  （需要排查时在外部使用调试器或 Vulkan 工具）。
- 驱动自己的配置是 `vulkan.yaml`（旧 `vulkan.ini` 仅兼容回退），查找顺序：`vulkan.dll` 所在目录 →
  `<exe>\drivers\vulkan\` → 当前目录；模块目录按当前代码地址定位，所以改名为 `vulkan.dll` 后
  仍能找到旁边配置。最小示例：

```yaml
Display:
  WindowMode: 3
  WindowedWidth: 1280
  WindowedHeight: 720
  AntiAliasing: 8
  AnisotropicFiltering: 16
  Widescreen: 1
```

完整源码布局、配置说明、历史审计边界见 [docs/THRASH_DLL.md](docs/THRASH_DLL.md)；早期 D1/D2/MAD
过程记录归档在 [docs/THRASH_DLL_DEVLOG.md](docs/THRASH_DLL_DEVLOG.md)。

---

## 仓库结构与模块化现状

```
crates/
  nfs4-vfs           BIGF/VIV、QFS、大小写不敏感安全路径（唯一知道磁盘布局的层）
  nfs4-assets        FSH/FRD/FCE/BNK/ASF/FFN/MNU/POS/TGA/SAVEDATA、track 组装
  nfs4-gfx           裸 Vulkan 1.3 + THRASH 兼容层（Rvx 32B、状态、纹理、memjournal、pipeline_cache）
  nfs4-engine        相机、场景、CPU 变换、投影、光照、天空云、HUD/菜单、比赛逻辑、gold_state 运行时
  nfs4-audio         确定性混音器、事件队列、BNK 适配、SDL3 输出
  nfs4-memory        全内存 dump 解析、符号表、语义模型、bridge
  nfs4-staterender   标准 gold_state → 标准引擎 → 4K 金标准逐像素对比
  nfs4-tools         资源/状态 CLI 与全内存 dump 对照工具
  nfs4-thrash-driver / nfs4-thrash-host   32 位 retail Vulkan 驱动（产物 vulkan.dll）/ 64 位冒烟宿主
  nfs4-align         逐函数 dump 对齐语料（不参与运行时）
  nfs4                可执行程序（窗口、输入、事件循环、CLI）
tools/                IDA/研究/日志重放脚本（不参与 release 构建）
docs/                 当前文档、schema、金标准与历史归档（入口 docs/README.md）
gold_state/           标准状态目录 tick451 / tick640（JSON + FSH + 共享 HUD 贴图）
```

依赖方向：`nfs4 → nfs4-engine → nfs4-gfx / nfs4-assets → nfs4-vfs`；`nfs4-staterender` 只读标准
状态并调用标准引擎；`nfs4-memory` 与对照工具独立于运行时。详见 [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)。

**模块化现状（本轮完成）**：crate 边界和依赖层次清晰；原先最大的两个内部单体已经拆分：
- `nfs4-engine/src/lib.rs` 约 **17k → 1.1k 行**，按职责拆为 `engine_init/scene/replay/gameplay/debug/render/track/hud/cars/params/state/shadow/menu/env.rs` 等模块，并抽出 `engine_helpers/assets/journal/types.rs`；公共 re-export 保持外部 API 不变。
- `nfs4-gfx/src/renderer.rs` 约 **8k → 1.8k 行**，按职责拆为 `renderer/{init,texture,state,overlay,draw,depth_frame,window,helpers}.rs`；`pipeline_cache.rs` 保持独立模块。
- 剩余较大的 `engine_hud.rs` / `engine_render.rs` 是单一职责领域模块；完整模块图与后续可选的方法级拆分见 [docs/MODULARITY.md](docs/MODULARITY.md)。本轮改造为**纯模块移动**，数学/资源顺序/WGSL 未变。

---

## 性能：离线 SPIR-V 与 `VkPipelineCache`

- **SPIR-V 已提前在构建期生成**：`crates/nfs4-gfx/build.rs` 用 `naga` 把 WGSL 编译为 SPIR-V
  并嵌入二进制；运行时不需要 shader 编译器或 Vulkan SDK。
- **驱动管线编译用持久化 `VkPipelineCache` 缓存**：默认 `cache/pipeline_cache.bin`；可通过
  `NFS4_PIPELINE_CACHE=<path>` 指定路径，`NFS4_PIPELINE_CACHE=0` 关闭。首次运行生成、
  后续启动读取（日志有 `pipeline cache loaded/saved`）；**不设应用层大小上限**；损坏/旧格式/跨 GPU 时安全回退空 cache。
- **Snapdragon 870**：SPIR-V 是跨架构的中间表示，但 Adreno 650 的 ISA 只能由设备上的
  Turnip/freedreno 驱动生成；x86 机器上预生成的 `VkPipelineCache` 不能搬到手机上。
  需在目标设备上进行一次预热（例如 `--frames 2 --screenshot /tmp/warm.png`），之后启动复用。
  可配合 Mesa disk shader cache。**没有在 Snapdragon 870 上实测加速比**；
  完整步骤与注意事项见 [docs/SNAPDRAGON_870_LINUX.md](docs/SNAPDRAGON_870_LINUX.md)
  和 [docs/PIPELINE_CACHE.md](docs/PIPELINE_CACHE.md)。
- 日常掌机运行可降低 MSAA（`NFS4_MSAA=2` 为 4×，`NFS4_MSAA=0` 为 1×；未设置=8×）；
  金标准验收不要改默认 8×。

---

## “纯 Rust”与 Windows 上的 MSVC

**“纯 Rust”指的是实现语言/运行时代码，不是“构建时不需要任何 C/链接器工具链”。**

- 游戏逻辑、格式解析、引擎、渲染器、shader 源码（WGSL）和 `naga` 编译链均为 Rust；正式路径
  没有内嵌汇编、x87 汇编或软浮点。
- 但 **SDL3 是一个 C 库**，`sdl3` crate 以 `build-from-source-static` 从源码构建它；
  `sdl3-sys` 会调用 C 编译器 + CMake（Ninja 可选/推荐）。Windows 上这个 C 工具链就是 MSVC `cl.exe`
  （或 clang-cl）。
- Rust 的官方 Windows target `x86_64-pc-windows-msvc` 需要 **Microsoft linker `link.exe`、
  Windows SDK 与 UCRT 运行库**；Rust 工具链只提供 Rust 标准库，不附带 Windows 链接器。
  因此需要安装 **Build Tools for Visual Studio**（不需要完整 Visual Studio IDE），勾选
  “使用 C++ 的桌面开发 / MSVC v143 + Windows SDK”。
- `build.rs` 里的 `naga` 是 Rust 依赖，不需要 Vulkan SDK/glslc；`ash` 动态加载 Vulkan 驱动。
- 如果完全不想装 MSVC，可研究 `x86_64-pc-windows-gnu`（mingw-w64）或 `cargo-xwin` 等替代路径，
  但它们**不是本仓库当前 CI/脚本验证的 target**；当前官方构建按 MSVC 工具链验证。
- 结论：**MSVC 不是 Rust 编译器，而是 Windows 目标必需的链接器/CRT 与 SDL3 C 源码的 C 编译器。**

---

## 状态矩阵（诚实口径）

| 子系统 | 状态 | 证据 / 说明 |
|---|---|---|
| **金标准双帧像素对齐** | ✅ tick451 0 diff；⚠ tick640 1 px known issue | 标准 `gold_state` → `nfs4-state-render` → 4K RGBA8 |
| **标准状态文件系统** | ✅ 已实现（tracked 自包含） | `gold_state/tickNNN`：14 JSON + 113 FSH（两帧共 226 FSH） + `shared/pairfinal_journal_textures` 220 HUD PNG；schema [docs/schema/](docs/schema/) |
| **结构化 dump 解析** | ✅ 已实现 | Racer/Camera/Cloud/HUD/Geometry/纹理索引；`check_gold_state.py` 通过（清理后本地 960 / 958 checks；旧源 PNG 存在时 1044 / 1042） |
| **全内存 dump 对照代码** | ✅ 保留并可构建 | `memory_replay`/`frame_replay`/`journal_extract`/`dump_state`；见 [docs/MEMORY_REPLAY.md](docs/MEMORY_REPLAY.md) |
| **Vulkan / THRASH 渲染** | ✅ 已实现 | Vulkan 1.3 裸 ash；THRASH ABI；MSAA 8、4K、深度/混合/雾/Gamma/alpha test；离线 naga SPIR-V；持久化 `VkPipelineCache` |
| **赛道/车辆/纹理格式** | ✅ 全量校验 | 92 VIV / 2,827 成员、317 QFS、7,267 FSH、4,020 FRD 块、23 ASF；`nfs4-tools verify E:/NFS4` |
| **引擎玩法（驾驶/对手/圈数/物理）** | 🟢 可运行预览 | 自动挡/转向/抓地/碰撞/橡皮筋对手/HUD/多视角；仍非完整 1:1 玩法复刻 |
| **音频** | 🟢 已实现主体 | BNK（PCM/EA ADPCM/MicroTalk）全量解码、ASF、确定性混音、SDL3 设备、3D 声像 |
| **菜单 / 生涯 / 存档** | 🟢 菜单可用 | MNU/FEART 页面、YAML 配置、`SAVEDATA` 二进制读写；生涯/CDB/回放未完成 |
| **可玩 Demo 流程** | 🟢 用户实机手动确认能进赛道；脚本全流程可走 | 标题卡→主菜单→比赛类型→单场设置→选车/选赛道→读盘→8 s 倒计时→GO→驾驶→成绩；原版菜单/车辆/赛道数据表；里程碑 tag `playable-demo-2026-12-26`；见 [docs/PLAYABLE_DEMO.md](docs/PLAYABLE_DEMO.md) |
| **平台** | ✅ Windows 实机；🟡 Linux/macOS/ARM64 待实机复验 | [docs/PLATFORMS.md](docs/PLATFORMS.md)、[docs/SNAPDRAGON_870_LINUX.md](docs/SNAPDRAGON_870_LINUX.md) |
| **质量门** | ✅ 零 warning + 相关 crate 测试 + 金标准复跑 | `cargo check --workspace --all-targets` **0 warnings**，32 位 driver/host **0 warnings**，Linux ARM64 core/tools **0 warnings**；WSL 上 aarch64 整个 workspace（除 `nfs4-align`）`--all-targets` check **0 warnings**；engine 318、assets 59 (+1 ignored)、memory 59、staterender 25+8、vfs 5、gfx 24 tests 通过；文档链接 / 金标准 / state 校验通过 |

---

## 技术要点

1. **裸 Vulkan 1.3**：`ash` 0.38，显式对象、动态加载；不引入 wgpu/vulkano/渲染图；
   实例 `apiVersion=1.3.0`，MSAA、D32 depth、B8G8R8A8/R8G8B8A8 surface。
2. **THRASH ABI 契约**：`Rvx` 32 B `x,y,z,rhw,color,specular,u,v`；屏幕空间 y 向下；顶点着色器
   从像素坐标精确重建 NDC（TwoSum + FMA），颜色/UV 线性插值按 retail；WGSL 离线经 naga 编译为 SPIR-V。
3. **资源复用**：所有游戏资源由本项目解析（BIGF/QFS/FSH/FRD/FCE/BNK/ASF/…），不提交原版游戏
   二进制或数据（用户授权的金标准/状态测试证据除外，已单独标注）。
4. **确定性**：64 Hz 计时、固定步长、可注入输入/PRNG；状态文件/金标准比对可复现。
5. **配置只用 YAML**：`nfs4.yaml` 或 `--config`；原版 `TR.INI` 仅在导入时解析一次并写
   `cache/env/<TRACK>.yaml`；`SAVEDATA/` 按原版二进制格式读写（[docs/SAVEDATA.md](docs/SAVEDATA.md)）。
6. **无内嵌汇编**：正式路径无 `asm!`/`global_asm!`/x87 汇编/软浮点；f64 中间量按 retail 舍入点。
   `grep -rnE "asm!|global_asm!|naked_asm!|llvm_asm!" crates/` = 0。
7. **资源解析防御**：计数/偏移/乘法有 sanity 上限，损坏/恶意输入不得 OOM/panic；多轮独立审计已闭环
   （见 [docs/REPO_CLEANUP_2026-12-26.md](docs/REPO_CLEANUP_2026-12-26.md)）。

### 有效 YAML 示例

`nfs4.yaml`（放在可执行文件旁或工作目录；`--config` 可指定）：

```yaml
game: E:/NFS4
track: UK
car: B911

sync:
  mode: audio_master   # audio_master | fixed | off
  fixed_hz: 60

window:
  width: 1280
  height: 720
  fullscreen: false

render:
  sky: true
  fog: true
  hud: true
  hud_layout: HUD1
  lod_near: 120.0
  lod_far: 1500.0

debug:
  frames: null
  screenshot: null
  selftest: false
  start_s: 0.0
  autodrive: false
```

完整字段见 [docs/SETTINGS.md](docs/SETTINGS.md)；金标准命令固定用
`configs/state_bridge_grid.yaml`，不要改。MSAA 是渲染器/实验开关 `NFS4_MSAA`（见上）。

---

## 构建与质量门

```bash
cargo build -p nfs4 -p nfs4-staterender -p nfs4-tools
cargo fmt --all -- --check
# 零 warning 门（x64 workspace + 32 位原版驱动 + Linux ARM64 core/tools）
RUSTFLAGS="-D warnings" cargo check --workspace --all-targets
RUSTFLAGS="-D warnings" cargo check --target i686-pc-windows-msvc -p nfs4-thrash-driver -p nfs4-thrash-host
RUSTFLAGS="-D warnings" cargo check --target aarch64-unknown-linux-gnu -p nfs4-vfs -p nfs4-assets -p nfs4-memory -p nfs4-tools
# 更全的 ARM64 workspace 检查（WSL 已本地验证；需 gcc-aarch64-linux-gnu + libc6-dev-arm64-cross）
# RUSTFLAGS="-D warnings" cargo check --locked --target aarch64-unknown-linux-gnu --workspace --exclude nfs4-align --all-targets --features sdl3/build-from-source-unix-console
cargo test -p nfs4-engine --lib
cargo test -p nfs4-assets -p nfs4-memory -p nfs4-staterender -p nfs4-vfs -p nfs4-gfx
python scripts/check_doc_links.py
python scripts/check_gold_standard.py
python scripts/check_gold_state.py gold_state/tick451
python scripts/check_gold_state.py gold_state/tick640
```

> 不要把 `cargo test --workspace` 当作日常命令：`nfs4-align` 含约 1M 行对齐语料，全量测试可能 OOM。
> 按相关 crate 运行即可。全仓已统一格式化，`cargo fmt --all -- --check` 是 CI 门；
> `cargo clippy --workspace --all-targets -- -D warnings` 仍有历史基线告警。

---

## 文档入口

- [docs/README.md](docs/README.md) — 当前文档索引（活跃文档 / 历史归档 / 金标准 / schema）
- [docs/GOLD_STANDARD_TICK451_TICK640.md](docs/GOLD_STANDARD_TICK451_TICK640.md) — 金标准规范、判据、残差归因
- [docs/STATE_TOOLS_MANUAL.md](docs/STATE_TOOLS_MANUAL.md) — `nfs4-state-render` / `nfs4-state-dump` 手册
- [docs/STATE_FILESYSTEM.md](docs/STATE_FILESYSTEM.md) — 标准状态文件系统 schema
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — 分层与数据流；[docs/MODULARITY.md](docs/MODULARITY.md) — 模块化诚实评估
- [docs/PIPELINE_CACHE.md](docs/PIPELINE_CACHE.md) — 离线 SPIR-V 与 `VkPipelineCache`
- [docs/SNAPDRAGON_870_LINUX.md](docs/SNAPDRAGON_870_LINUX.md) — Linux ARM64/Adreno 650 指南（未实机验证）
- [docs/ASSET_FORMATS.md](docs/ASSET_FORMATS.md) / [docs/ASSET_FORMATS_STATUS.md](docs/ASSET_FORMATS_STATUS.md) — 格式与置信度
- [docs/THRASH_API.md](docs/THRASH_API.md) — THRASH ABI 契约
- [docs/MEMORY_REPLAY.md](docs/MEMORY_REPLAY.md) — 全内存 dump 对照
- [docs/PLATFORMS.md](docs/PLATFORMS.md) / [docs/PLATFORM_VERIFICATION.md](docs/PLATFORM_VERIFICATION.md) — 平台构建与验证
- [docs/REPO_CLEANUP_2026-12-26.md](docs/REPO_CLEANUP_2026-12-26.md) — 清理、审计与验证记录

---

## 法律与许可

本项目代码以 **GPL-3.0-or-later** 发布。*Need for Speed* 是 Electronic Arts 的商标；本项目与
EA/Watcom 无关联。用户需自行合法拥有游戏并承担资源使用责任；仓库不包含原版可执行文件、游戏数据
或由零售二进制衍生的反编译源码（除非单独说明的测试证据）。参考项目（OpenNFS、HighStakesRE 等）
的格式/算法借鉴与许可证见 [docs/REFERENCES.md](docs/REFERENCES.md)。
