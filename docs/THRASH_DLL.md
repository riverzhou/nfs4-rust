# NFS4 THRASH Vulkan driver (`vulkan.dll`)

`crates/nfs4-thrash-driver` 是**专门给原版 `nfs4.exe`（32 位）使用的 Rust Vulkan 显示驱动**：
它实现原版 THRASH 驱动 ABI，把游戏的 draw/state/texture 交给本仓库的 `nfs4-gfx` 裸 Vulkan 1.3
后端。同一份核心也编译为 64 位库，供 `nfs4-thrash-host` 冒烟和重放使用。

> **产物名：`vulkan.dll`**（Cargo lib 名 `vulkan`）。它**不覆盖、不修改**原版的
> `E:\NFS4\drivers\vulkan\vulkana.dll`；通过 `THRASH_DRIVERNAME` 环境变量选择即可。
> 本项目代码 GPL-3.0-or-later；原版 `vulkana.dll` 与游戏数据不随仓库分发。

## 当前状态（2026-12-26）

- **构建**：`x86_64-pc-windows-msvc` 与 `i686-pc-windows-msvc` 两个目标都可构建；
  32 位 `vulkan.dll` 的 PE 导出表与零售 `vulkana.dll` 同集合：**48 个名字**
  （47 个 `_THRASH_*@N` + `NFS4_GetFrameProbeStats`）。
- **测试**：`nfs4-thrash-driver` 64 位 lib 测试 **115** 通过、32 位 lib 测试 **129** 通过
  （含 mode21 16bpp `lockwindow` 断言等）；64/32 位 `nfs4-thrash-host` 冒烟均通过。
- **实机**：项目测试副本 `build/game_test` 可以用本驱动启动、进入菜单、自动进入 HILLS
  起跑格并渲染（见 [HANDOFF_2026-12-18_DRIVER_AND_MEMORY.md](HANDOFF_2026-12-18_DRIVER_AND_MEMORY.md) §2.5）。
  实机验证使用副本，绝不修改 `E:\NFS4`。历史审计的 Fix-001..Fix-179、残余差异和
  “未再次运行游戏”等时点声明见 [DRIVER_AUDIT_STATUS.md](DRIVER_AUDIT_STATUS.md) 与
  [DRIVER_AUDIT.md](DRIVER_AUDIT.md)；其中较早的“未运行”句子不代表 12-18 之后的状态。
- **不是完整的所有状态/所有赛道逐帧等价证明**：像素与状态的系统验收以
  [GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md) 的 64 位引擎金标准为准；
  驱动实机功能以测试副本日志与上面的交接记录为准。

## 1. 编译

环境（Windows）：Rust + **MSVC Build Tools**（`link.exe`、Windows SDK/UCRT）即可构建驱动本体；
`nfs4-thrash-driver` 只依赖 `nfs4-gfx` 的 `default-features = false`，不构建 SDL3，所以驱动本体
不需要 CMake/Ninja（构建完整 `nfs4` 应用时才需要，见根 README）。`build.rs` 用 Rust `naga`
把 WGSL 离线编译成 SPIR-V，不需要 Vulkan SDK/glslc。

```bat
:: 32 位零售驱动 + 32 位冒烟 host
rustup target add i686-pc-windows-msvc
cargo build --release -p nfs4-thrash-driver -p nfs4-thrash-host --target i686-pc-windows-msvc

:: 64 位驱动核心 + 64 位冒烟 host
cargo build --release -p nfs4-thrash-driver -p nfs4-thrash-host

:: 产物（注意名字是 vulkan.dll）
:: target\i686-pc-windows-msvc\release\vulkan.dll
:: target\i686-pc-windows-msvc\release\nfs4-thrash-host.exe
:: target\release\vulkan.dll
:: target\release\nfs4-thrash-host.exe
```

测试 / 冒烟：

```bat
cargo test -p nfs4-thrash-driver --lib
cargo test --target i686-pc-windows-msvc -p nfs4-thrash-driver --lib
target\release\nfs4-thrash-host.exe
target\i686-pc-windows-msvc\release\nfs4-thrash-host.exe
```

`nfs4-thrash-host.exe` 无参数运行 ABI 冒烟（`about/init/setvideomode/lockwindow` 等）；
`--modes` 打印模式表；`--replay <manifest.json> <out.png>` 走同一条驱动核心重放旧对照帧。
32 位 host 仅用于验证；游戏使用 32 位 `vulkan.dll`。

## 2. 用 `THRASH_DRIVERNAME` 启动原版游戏（不覆盖原 DLL）

`nfs4.exe` 的加载器支持用 `THRASH_DRIVERNAME` 直接指定 DLL 全路径（`docs/THRASH_API.md` §1.2）。
只需要把我们的 `vulkan.dll` 放到任意目录，不要动 `E:\NFS4\drivers\vulkan\vulkana.dll`：

```bat
:: 新开一个 cmd（或写到自己的启动脚本）
set THRASH_DRIVERNAME=D:\GitHub\nfs4\target\i686-pc-windows-msvc\release\vulkan.dll
set NFS4_THRASH_LOG=D:\GitHub\nfs4\build\nfs4-driver.log
E:\NFS4\nfs4.exe
```

- 取消选择只需关闭该 cmd / `set THRASH_DRIVERNAME=`；原版 `vulkana.dll` 始终未被改写。
- 需要目标系统有 **32 位 Vulkan loader/驱动**（64 位 Windows 上 32 位 loader 是 `C:\Windows\SysWOW64\vulkan-1.dll`；随显卡驱动安装）。
- 32 位 DLL 必须与 `nfs4.exe` 同位数；64 位 `vulkan.dll` 只给 64 位 host，不可给原版游戏加载。
- 不想用环境变量时，原版 `nfs4.ini`/`thrash.ini` 的 driver 选择仍可用，但推荐环境变量覆盖，
  避免改 `E:\NFS4`。
- 驱动日志：设置 `NFS4_THRASH_LOG=<path>` 会强制打开完整日志（16 MiB 上限）；
  没有此变量时沿用 `vulkan.ini`/`vulkan.yaml` 的 `LogLevel`（`LogLevel=1` 才写
  `thrash_vulkan.log`）。

## 3. 驱动配置 `vulkan.yaml`

驱动自己的配置用 YAML（`vulkan.yaml`，不是 INI；旧 `vulkan.ini` 仅作兼容回退）。
查找顺序：**`vulkan.dll` 所在目录** → `<exe 所在目录>\drivers\vulkan\` → 当前工作目录。
模块目录按“当前代码地址”查询，因此产物叫 `vulkan.dll` 或旧名 `nfs4_thrash_driver.dll` 都能正确找到。

最小示例（放在 `vulkan.dll` 旁边）：

```yaml
Display:
  WindowMode: 3             # 0 原始窗口 / 1 窗口 / 2 无边框 / 3 全屏窗口 / 4 独占请求（当前回退无边框，钳制 0..4）
  WindowedWidth: 1280
  WindowedHeight: 720
  WindowedX: -1
  WindowedY: -1
  AntiAliasing: 8           # 0/1/2/>=3 → 1/2/4/8×
  AnisotropicFiltering: 16
  Widescreen: 1
  FrontEndStretch: 0
```

未写的键沿用零售驱动兼容默认值；字段的精确语义与实测值见
[DRIVER_AUDIT_STATUS.md](DRIVER_AUDIT_STATUS.md)、[THRASH_API.md](THRASH_API.md)。

## 4. 架构与源码布局（当前）

一套 Rust 核心 → 两个目标：

| 目标 | 产物 | 导出 |
|---|---|---|
| `i686-pc-windows-msvc` | `vulkan.dll` (`cdylib`) | 47 个 `_THRASH_*@N` + `NFS4_GetFrameProbeStats` |
| `x86_64-pc-windows-msvc` | `nfs4-thrash-host.exe` / `rlib` (`crate name = vulkan`) | `THRASH_*` / Rust API |

```
crates/nfs4-thrash-driver/
  build.rs           naga 离线编译 thrash.wgsl / frame.wgsl 为 SPIR-V
  src/lib.rs         导出与 stdcall/x64 包装、descriptor、配置/日志、全局状态
  src/gpu.rs         Vulkan 后端适配：ThrashDriver、纹理表、帧、present、overlay
  src/overlay.rs     HUD/overlay 几何与状态（retail overlay 移植）
  src/vehicle_hooks.rs / pose*.rs / camera.rs / fov.rs / precontext.rs
                     车辆姿势、相机、预上下文等游戏侧 hook
  src/autorace.rs    自动进比赛/输入辅助
  src/mad.rs         电影 (MAD) 呈现补丁回调
  src/hud.rs / maptext.rs   HUD 与地图文字
  src/patches.rs / x86code.rs / entry_stubs.rs  exe 补丁、x86 编码辅助、导出 stub
  src/win32.rs       Win32 窗口/输入/显示模式辅助
crates/nfs4-thrash-host/  64/32 位冒烟、`--modes`、`--replay`
```

运行时数据流：

```
nfs4.exe → 48 个 THRASH 导出 → driver（DLL）
  → nfs4-gfx::ThrashDriver（Vulkan 1.3：swapchain、管线、纹理上传）
  → nfs4-gfx shaders（naga 预编译 SPIR-V，GLSL/驱动无关）
```

同一 GPU 上，32 位与 64 位驱动核心走同一 `Renderer`/shader 路径；历史三方 dump 重放结果
（32 位 == 64 位 == 零售 4K）与后续审计细节见
[THRASH_DLL_DEVLOG.md](THRASH_DLL_DEVLOG.md)。Vulkan 是正常渲染路径；旧 CPU shadow 光栅器仍保留为可到达的 fallback
（例如 `draw_tri` 的 fallback 分支及部分 `lockwindow`/`clearwindow` 路径），并不是当前架构的主路径。

## 5. 清理后的文档边界

- 本文：**当前**驱动编译、使用、配置、源码布局。
- [DRIVER_AUDIT_STATUS.md](DRIVER_AUDIT_STATUS.md) / [DRIVER_AUDIT.md](DRIVER_AUDIT.md) /
  [DRIVER_AUDIT_LEDGER.md](DRIVER_AUDIT_LEDGER.md) / [DRIVER_FUNCTION_APPENDIX.md](DRIVER_FUNCTION_APPENDIX.md)：
  2026-12-17 的逐函数审计与 Fix 台账（保留为证据；文中较早的“未运行游戏”声明已被
  2026-12-18 后的实机记录更新，见交接文档 §2.5）。
- 旧交接与过程日志：[HANDOFF_2026-12-18_DRIVER_AND_MEMORY.md](HANDOFF_2026-12-18_DRIVER_AND_MEMORY.md)
  与 [THRASH_DLL_DEVLOG.md](THRASH_DLL_DEVLOG.md)。

## 6. 相关文档

- [THRASH_DLL_DEVLOG.md](THRASH_DLL_DEVLOG.md) — 早期 D1/D2/MAD 过程记录（历史）
- [THRASH_API.md](THRASH_API.md) — THRASH ABI / `THRASH_DRIVERNAME` 加载器
- [THRASH_STATES.md](THRASH_STATES.md) — 状态键语义
- [ARCHITECTURE.md](ARCHITECTURE.md) — 驱动在整体分层中的位置
- [REPO_CLEANUP_2026-12-26.md](REPO_CLEANUP_2026-12-26.md) — 全库审计/验收记录
- 根 README 的“Rust THRASH/Vulkan 驱动”章节 — 本次用户向的编译/运行摘要
