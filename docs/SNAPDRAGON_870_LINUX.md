# Linux / Snapdragon 870（Adreno 650）运行说明

> **验证状态**：截至 2026-12-26，金标准与自动化 CI 只在 Windows 11 / RTX 4090 上完成；
> Linux x86_64 只有构建配置/冒烟级别说明。**aarch64 Linux + Snapdragon 870 尚未实机验证**，
> 下面是可执行的移植/验证步骤，不代表已经通过验收。
>
> **已做的 ARM64 交叉检查**：`RUSTFLAGS="-D warnings" cargo check --target
> aarch64-unknown-linux-gnu -p nfs4-vfs -p nfs4-assets -p nfs4-memory -p nfs4-tools`
> 通过（0 warnings）；同时修复了 `c_char` 在 Linux aarch64 上为 `u8`（x64 为 `i8`）导致的
> `frame_replay` 编译失败，以及 `rdcap`/`replay` 的硬编码 `*const i8`。完整 SDL3 应用需要
> aarch64 C 工具链/sysroot 交叉构建（本机无该 sysroot，CMake 在此步失败，不是 Rust 代码问题），
> 因此仍需设备实机验证；详见下方构建步骤。

## 1. 平台事实

- Snapdragon 870（SM8250-AC）集成 **Adreno 650**；Linux 上通常走 Mesa 的 **Turnip**
  （`freedreno`）Vulkan 驱动，配合主线内核的 `msm` DRM 驱动。
- 本项目目标平台之一为 Linux；Rust target 是 **`aarch64-unknown-linux-gnu`**。
  当前 CI/文档的主 Linux target 是 `x86_64-unknown-linux-gnu`；aarch64 需要自行安装 target 并
  在设备上构建（或提供 aarch64 sysroot 交叉编译）。
- 本项目没有 Android APK/Java 代码；这里说的是完整 Linux（例如 postmarketOS/Ubuntu/Debian
  ARM64）上的本机运行。

## 2. 先确认 Vulkan 能力

```bash
# 建议先装 vulkan-tools；不同发行版命令名可能是 vulkaninfo / vulkaninfo --summary
vulkaninfo --summary 2>&1 | head -80
# 检查 ICD、驱动名、apiVersion、device name (Adreno 650 / Turnip)
```

需要：
- Vulkan loader `libvulkan.so.1`；
- 可用的 Turnip/freedreno ICD（`/usr/share/vulkan/icd.d/` 下的 `freedreno_icd*.json` 或类似）；
- API 1.3 能力与所需 MSAA sample count（本项目默认金标准 recipe 用 **8× MSAA**）。
  若设备/驱动不支持 8×，`pick_sample_count` 会降级；但金标准双帧的 8× 配准不能保证在
  降采样上逐像素复现。

## 3. 构建

### 本机 ARM64（推荐）

需要：Rust 1.87+、C/C++ 编译器（GCC/Clang，用于 SDL3 的 C 源码和 CMake）、CMake ≥3.20（Ninja 可选/推荐）、
SDL3 在 Linux 的构建依赖（X11/Wayland 头文件、ALSA/Pulse、udev、drm 等，参考
[PLATFORMS.md](PLATFORMS.md) 和 `.github/workflows/ci.yml` 的 apt 列表）。

```bash
cargo build --release -p nfs4 -p nfs4-staterender -p nfs4-tools
cargo test  -p nfs4-engine --lib
# 运行（需要自己合法持有的 NFS4 数据目录）
./target/release/nfs4 --game /path/to/NFS4 --track UK --car B911
```

### x86_64 主机交叉编译

```bash
rustup target add aarch64-unknown-linux-gnu
# 需要 aarch64 cross gcc/g++/ar、aarch64 sysroot 和 Vulkan/EGL/SDL3 所需 headers；
# 若 SDL3 的 cmake 构建需要目标 sysroot，设置 CMAKE_TOOLCHAIN_FILE 或使用设备本机构建。
cargo build --release --target aarch64-unknown-linux-gnu -p nfs4
```

`cargo` 在宿主机上只提供 `std`，没有目标 linker 与 SDL3 的 C 依赖；因此 **交叉编译不是只装
target 就能完成**。若只做代码/格式验证，`cargo check -p nfs4-assets -p nfs4-vfs -p nfs4-memory
--target aarch64-unknown-linux-gnu` 不需要 linker（需在宿主机装上 target）。

## 4. 加速：`VkPipelineCache` 与 Mesa 缓存

`nfs4-gfx` 现在会使用持久化 `VkPipelineCache`（见 [PIPELINE_CACHE.md](PIPELINE_CACHE.md)）：

```bash
# 选一个设备上可写目录（不要放只读安装目录）
export NFS4_PIPELINE_CACHE=/home/user/.cache/nfs4/pipeline_cache.bin

# 先预热一次（创建所有管线并退出）
./target/release/nfs4 --game /path/to/NFS4 --track UK --frames 2 --screenshot /tmp/warm.png

# 正常启动；日志应出现 pipeline cache loaded
./target/release/nfs4 --game /path/to/NFS4 --track UK
```

说明：
- WGSL 已经在构建期由 naga 离线编译成 SPIR-V（运行时不需要编译器）；`VkPipelineCache`
  缓存的是 **Turnip 针对 Adreno 650 生成的管线 ISA**。x86 主机上生成的 cache 不能搬到手机。
- 首次启动必须在本机生成 cache；cache 的 UUID 会随驱动/GPU 变化而失效，这是驱动自动处理的。
- 也可以配合 Mesa 的 disk shader cache（如 `MESA_SHADER_CACHE_DIR`，以及不要设置
  `MESA_SHADER_CACHE_DISABLE`）；Turnip 会对其 shader 做缓存。
- **没有在 Snapdragon 870 上测过具体加速比**；请用冷/热两次启动时间和日志验证。

## 5. Adreno 650 上的性能建议

- 金标准/验收固定用默认 8× MSAA（不要为了跑分改它）；日常掌机运行可先试
  `NFS4_MSAA=2`（4×）或 `NFS4_MSAA=0`（1×）降低带宽压力：
  `NFS4_MSAA` 的 0/1/2/≥3 分别映射 1/2/4/8×。
- 800×480/1280×720 窗口比 4K 更适合移动 GPU；`window.width/height` 可在 `nfs4.yaml` 设置。
- 如果 Turnip 的 Vulkan 1.3 支持不完整，请先记录 `vulkaninfo` 并把失败日志附上；
  本项目没有为 Adreno 做专门的 workaround/验证。
- 没有硬件时不要声称“已支持 Snapdragon 870”；本页给出的是可复现的验证路径。

## 6. 相关文档

- [PLATFORMS.md](PLATFORMS.md) — 三平台依赖与构建
- [PIPELINE_CACHE.md](PIPELINE_CACHE.md) — 离线 SPIR-V 与 VkPipelineCache
- [ARCHITECTURE.md](ARCHITECTURE.md) — 分层与渲染数据流
