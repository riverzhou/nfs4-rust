# 离线 SPIR-V 与 `VkPipelineCache`

## 1. 两阶段编译

1. **离线（构建时，已存在）**：`crates/nfs4-gfx/build.rs` 用 `naga` 将 WGSL 编译成 SPIR-V，
   通过 `include_bytes!(concat!(env!("OUT_DIR"), "/*.spv"))` 嵌入二进制。运行时不带
   WGSL 编译器、GLSL 编译器或 Vulkan SDK。
2. **运行时（驱动相关）**：`vkCreateShaderModule` + `vkCreateGraphicsPipelines` /
   `vkCreateComputePipelines` 让 Vulkan 驱动把 SPIR-V 编译为目标 GPU 的 ISA。
   这一阶段不能跨 GPU/驱动架构预先完成，所以本项目使用 `VkPipelineCache` 缓存驱动产物。

## 2. 实现（`crates/nfs4-gfx/src/pipeline_cache.rs`）

- 在 `Renderer::new_inner` 创建 device 后立即加载/创建 `VkPipelineCache`，并用 RAII guard
  保证初始化中途失败也会销毁新建的 cache；
- 传给所有 graphics pipelines（`create_pipelines`、overlay、composite）和 depth-probe
  compute pipeline 的 `vkCreate*Pipelines`；
- 在 `Renderer::drop`（设备 idle 之后）调用 `vkGetPipelineCacheData` 写回文件，然后销毁 cache；
- payload 上限 64 MiB（文件含 24 B wrapper，最多 `64 MiB + 24 B`）；打开前先 `metadata()` 拒绝
  FIFO/设备文件，打开后再查 `is_file()`/长度并用 `.take(limit+1)` 限长读取，兼顾 TOCTOU/增长；
- 磁盘文件是应用层 wrapper：`NFS4VKC1` magic + version + payload length + FNV-1a 校验 +
  driver payload；**只有校验通过才传给 `vkCreatePipelineCache.initialData`**（损坏/截断/旧格式/任意文件都会被忽略并退回空 cache）；驱动再用 header UUID
  校验 GPU/驱动匹配；
- 写回先写同目录唯一临时文件，`fsync` 后在 Windows 用 `MoveFileExW(REPLACE_EXISTING|WRITE_THROUGH)`、
  其他平台用 `rename` 原子替换；并发写不会留下截断文件；超过 64 MiB 的 cache 不写回并警告；
- 管线定义变化（SPIR-V/状态）不会错误复用旧管线，因为 Vulkan 的 pipeline creation key
  包含全部管线状态与 shader 字节码；
- 文件不存在/为空/被驱动拒绝时自动退回空 cache，不影响启动；此前版本生成的未加 wrapper 的
  raw cache 会被当作无效文件忽略（首次运行自动重建）。

## 3. 控制方式

环境变量 `NFS4_PIPELINE_CACHE`：

| 值 | 行为 |
|---|---|
| 未设置 | 默认 `cache/pipeline_cache.bin`（相对当前工作目录） |
| 空字符串或 `0` | 禁用持久化 pipeline cache |
| 其他路径 | 使用该文件（自动创建父目录） |

示例：

```bash
# 使用显式可写路径（推荐在掌机/只读安装目录上这样设置）
NFS4_PIPELINE_CACHE=/home/user/.cache/nfs4/pipeline_cache.bin \
  ./nfs4 --game /home/user/NFS4 --track UK

# 关闭缓存做纯冷启动对照
NFS4_PIPELINE_CACHE=0 ./nfs4 --game /home/user/NFS4 --track UK

# 或者使用默认 cache/pipeline_cache.bin：先跑一次预热，后续启动读取
./nfs4 --game /home/user/NFS4 --track UK --frames 2 --screenshot build/warm.png
```

首次运行会在创建管线时填充 cache，退出时写盘；第二次运行日志会出现
`[VULKAN] pipeline cache loaded: ... (N bytes)`。它不是“跨平台二进制兼容”的文件：
x86_64 Windows 生成的 cache 不能给 aarch64 Linux/Adreno 使用，必须让目标设备自己生成。

## 4. 边界与诚实的性能口径

- 这不是“把 Adreno ISA 在 PC 上预编译”。SPIR-V 已离线；ISA 只能由目标驱动生成，
  `VkPipelineCache` 让同一目标设备的后续启动/切换场景少做重复编译。
- 具体加速多少取决于驱动和管线数量；本项目**没有在 Snapdragon 870 上实测数值**，
  不写“必然加速 N 倍”。冷/热启动的像素输出应完全一致（本项目已在 Windows 自测：
  tick451 0 diff / tick640 1 px known issue 均不变）。
- 在 Mesa/Turnip 上还可以同时使用 Mesa 自身的 shader disk cache
  （例如 `MESA_SHADER_CACHE_DIR`；驱动版本更新后让它自然失效）。
- 若需要“每次冷启动对比”，设 `NFS4_PIPELINE_CACHE=0`，或使用不同路径。

## 5. 相关代码 / 文档

- 实现：[crates/nfs4-gfx/src/pipeline_cache.rs](../crates/nfs4-gfx/src/pipeline_cache.rs)
- 渲染入口：[crates/nfs4-gfx/src/renderer.rs](../crates/nfs4-gfx/src/renderer.rs)
- 平台与 ARM 指南：[SNAPDRAGON_870_LINUX.md](SNAPDRAGON_870_LINUX.md)
- 架构：[ARCHITECTURE.md](ARCHITECTURE.md)
