# NFS4 — Need for Speed: High Stakes 的 Rust 跨平台重建

用 **Rust** 重建 *Need for Speed 4: High Stakes*（1999，EA/Watcom，`nfs4.exe` 4.50 系列），
直接复用玩家自有的原版资源（VIV/QFS/FSH/FRD/FCE/BNK/ASF/MAD）。
图形统一走 **Vulkan 1.3（裸 `ash`，无 wgpu/vulkano）**，驱动接口对齐原版 THRASH ABI；
输入用 SDL3。目标平台：Windows 10/11 x64、macOS 26+ Apple Silicon（KosmicKrisp）、Ubuntu 26.04+ x64。

> **当前里程碑（2026-12-26）**：**标准 `gold_state` 内存 dump 的结构化数据 → 标准纯 Rust 引擎
> → 4K 金标准逐像素对比** 已跑通。`tick451` 倒计时帧 **0 diff（exact_equal）**；
> `tick640` 发车后 2 s 帧 8,294,399 / 8,294,400 像素一致，仅剩 `(1517,144)` 的 1 LSB 差异
> （NVIDIA 对 naga FS 模块 FMix/Pow 的 codegen 差，已确认是 **known issue**，不是几何、纹理、
> 采样、深度或绘制顺序问题）。**双金标准 100% 尚未全达，本说明不把它写成完成。**
> 详见 [docs/gold_standard/README.md](docs/gold_standard/README.md) 与
> [docs/GOLD_STANDARD_TICK451_TICK640.md](docs/GOLD_STANDARD_TICK451_TICK640.md)。

![最新发车对比：原版 4K 金标准 vs 纯 Rust 重渲染](docs/images/gold_compare_tick640.png)

*上图：tick640 发车后 2 s。左 = 原版零售 Vulkan 驱动 present 的 4K 金标准帧；右 = 本仓库
`nfs4-state-render` 用标准 `gold_state/tick640` 的结构化状态与 FSH 贴图，经纯 Rust 引擎重渲染的
同一帧。展示图为 3288×1136，由 [scripts/make_gold_compare.py](scripts/make_gold_compare.py)
从两张 3840×2160 原图等比例缩放并逐像素核对生成；唯一已知残差已在右图标出。*

> **许可证：GNU GPL v3.0 或更新版本**（见 [LICENSE](LICENSE)）。
> **本项目不附带任何 EA 游戏数据。** 需要自己合法持有的 NFS4 安装目录（含 `DATA/`）。
> 仓库中 `gold_state/`、`docs/gold_standard/`、`build/recon/round725/` 的数据是用户明确授权入库的
> 测试证据；`nfs4.exe` / 游戏资源不在仓库中。

---

## 金标准：原版 vs 纯 Rust

唯一验收基准是两张原版 3840×2160 Vulkan present 截图（第三人称 Heli Cam、60 fps、MSAA 8）：
[tick451_countdown.png](docs/gold_standard/tick451_countdown.png) 与
[tick640_gostart+2s.png](docs/gold_standard/tick640_gostart+2s.png)。
来源、sha256、同帧判据见 [docs/gold_standard/manifest.json](docs/gold_standard/manifest.json)。

| 帧 | 标准命令 | 纯 Rust 结果 | 报告 |
|---|---|---|---:|
| tick451（倒计时） | `nfs4-state-render tick451` | **0 diff**，8,294,400 / 8,294,400 像素 RGBA8 完全一致，max Δ 0 | [compare JSON](docs/gold_standard/verification/tick451.compare.json) |
| tick640（发车后 2 s） | `nfs4-state-render tick640` | **1 px**，8,294,399 / 8,294,400 一致，max Δ 1 (blue)，MAE RGB 4.0187757e-8 | [compare JSON](docs/gold_standard/verification/tick640.compare.json) |

- 残差 `(1517,144)`：ours `(63,64,44)` vs gold `(63,64,45)`。同一 GPU/驱动、顶点/NDC/depth/sample
  输入逐位相同；GPU 对 naga 形态 SPIR-V 的 `FMix`/`Pow` 舍入差 2 ULP，跨过 1 个 UNORM8 阈值。
  retail glslang FS 注入诊断可两帧 0 diff，但那是游戏数据派生物，**不进仓库、不作正式路径**。
- 这两帧之后，**渲染像素对齐的验收只看两张金标准**；旧参考图 MAE 阶段（`H₃`/`H₄` 等旧文档）
  已归档为历史证据，不再作为通过门槛或调参信号。
- 复现命令：
  ```bash
  cargo build -p nfs4 -p nfs4-staterender
  ./target/debug/nfs4-state-render tick451      # exit 0（0 diff）
  ./target/debug/nfs4-state-render tick640      # exit 4（1 px known issue；--allow-diff 可强制 exit 0）
  python scripts/check_gold_standard.py
  python scripts/make_gold_compare.py           # 重生成 README 对比图
  ```
- 对比图（同时含 tick451 的 exact 对比）：
  [gold_compare_tick451.png](docs/images/gold_compare_tick451.png) ·
  [gold_compare_tick640.png](docs/images/gold_compare_tick640.png)。
- 操作手册：[docs/STATE_TOOLS_MANUAL.md](docs/STATE_TOOLS_MANUAL.md) ·
  格式 schema：[docs/STATE_FILESYSTEM.md](docs/STATE_FILESYSTEM.md) ·
  工具细节：[docs/STATE_RENDER_TOOL.md](docs/STATE_RENDER_TOOL.md)。

### 保留：全内存 dump 对照代码

“全内存 dump 对照”专用代码全部保留，没有随旧 oracle 数据清理删除：

- `crates/nfs4-memory` — 877 MB 级进程 dump 的指针表/对象提取（`GameStateBlob`、symbols、bridge）。
- `crates/nfs4-gfx/src/memjournal.rs` — `NFS4JSTR` 内存 journal 解析。
- `crates/nfs4-tools/src/bin/` — `memory_replay`、`frame_replay`、`journal_extract`、`dump_state`、
  `dump_overview`、`dump_scan`、`state_bridge`。
- 文档：[docs/MEMORY_REPLAY.md](docs/MEMORY_REPLAY.md)、[docs/MEMORY_MAP.md](docs/MEMORY_MAP.md)、
  [docs/DUMP_COVERAGE.md](docs/DUMP_COVERAGE.md)。

2026-12-26 的清理只删掉了**过期的分支、临时 worktree 与旧抓帧 oracle 目录**；
所有旧分支 tip 都保存在本地与双远端共有的
`archive/pre-branch-cleanup-2026-12-26` 标签里（一个父提交集合，可回溯），
`master` 是唯一活跃分支。记录见 [docs/REPO_CLEANUP_2026-12-26.md](docs/REPO_CLEANUP_2026-12-26.md)。

---

## 现在能跑什么

```bat
:: Windows（需要已安装 Rust + MSVC + CMake/Ninja；SDL3 从源码静态构建）
cargo run --release -- --game E:\NFS4 --track UK --car B911
```

```bash
# Linux / macOS（需要自己的 NFS4 数据目录）
cargo run --release -- --game /path/to/NFS4 --track UK
```

窗口内：`W A S D` 移动/驾驶，鼠标转向，`Space`/`Shift` 升降，`F11` 全屏，`Esc` 退出。
`--frames N --screenshot out.png` 渲染 N 帧后写 PNG；`--car B911` / `--no-car` / `--selftest` 可用。
不传 `--track` 时进入内置棋盘格调试场景；找不到游戏目录时只警告并回退。

标准状态工具（金标准、CI 与验收入口）：

```bash
nfs4-state-render tick451                       # 读 gold_state/tick451 → 引擎 4K → 对比金标准
nfs4-state-dump convert tick451                 # raw dump + aux bundle → gold_state/tick451
nfs4-state-dump capture 451 --pid <PID>         # 生成 cdb 断点脚本并 attach（Windows）
```

资源探针示例：

```bash
nfs4-tools viv-list  E:/NFS4/DATA/CARS/B911/CAR.VIV
nfs4-tools track-info E:/NFS4 UK
nfs4-tools bnk-wav   E:/NFS4/DATA/AUDIO/SFX/GEN.BNK 5 build/gen.wav
nfs4-tools verify    E:/NFS4     # 全量资源校验
```

---

## 仓库结构与分层

```
crates/
  nfs4-vfs        BIGF/VIV、QFS 解压、大小写不敏感路径（唯一知道磁盘布局的层）
  nfs4-assets     FSH 纹理、TR.FRD 赛道、FCE 车辆、BNK/ASF/PCM/MicroTalk 音频、FFN/MNU/POS/SAVEDATA
  nfs4-gfx        Vulkan 1.3 后端 + THRASH 兼容层（Rvx 32B、状态、纹理、memjournal）
  nfs4-engine     相机、场景、CPU 变换、投影、光照、天空云、HUD/菜单、比赛逻辑、gold_state 运行时
  nfs4-audio      确定性混音器、采样事件队列、SDL3 输出、BNK 适配
  nfs4-memory     进程内存 dump 解析、符号表、Racer/Camera 等语义模型、bridge
  nfs4-staterender 标准 gold_state → 标准引擎 → 4K 金标准逐像素对比 CLI/库
  nfs4-tools      资源/状态 CLI 与全内存 dump 对照工具
  nfs4-thrash-driver / nfs4-thrash-host  32 位零售钩子、THRASH 驱动宿主
  nfs4-align      逐函数 dump 对齐语料与证据（不参与运行时）
  nfs4            可执行程序（窗口、输入、事件循环、命令行）
tools/            IDA/研究/日志重放脚本（不参与 release 构建）
docs/             当前文档、schema、金标准与历史归档（入口：docs/README.md）
gold_state/       标准状态目录 tick451 / tick640（JSON + FSH，用户授权入库）
```

依赖方向：`nfs4 → nfs4-engine → nfs4-gfx / nfs4-assets → nfs4-vfs`；
`nfs4-staterender` 只读标准状态并调用标准引擎；对照用内存工具在 `nfs4-tools` 中独立存在。
当前架构说明见 [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)。

---

## 状态矩阵（诚实口径）

| 子系统 | 状态 | 证据 / 说明 |
|---|---|---|
| **金标准双帧像素对齐** | ✅ tick451 0 diff；⚠ tick640 1 px known issue | 标准 `gold_state` → `nfs4-state-render` → 4K RGBA8；见上表与 verification JSON |
| **标准状态文件系统** | ✅ 已实现（tracked 自包含） | `gold_state/tickNNN`：14 JSON + 226 FSH + `shared/pairfinal_journal_textures` 220 HUD PNG；`nfs4-state-dump convert/capture`；schema `docs/schema/` |
| **结构化 dump 解析** | ✅ 已实现 | Racer/Camera/Cloud/HUD/Geometry/纹理索引；`scripts/check_gold_state.py` 通过（清理后本地 960 / 958 checks；旧 round727–729 源 PNG 存在时 1044 / 1042） |
| **全内存 dump 对照代码** | ✅ 保留并可构建（Windows 运行路径） | `memory_replay`/`frame_replay`/`journal_extract`/`dump_state`；见 `docs/MEMORY_REPLAY.md` |
| **Vulkan / THRASH 渲染** | ✅ 已实现 | Vulkan 1.3 裸 ash；THRASH ABI；MSAA 8、4K、深度/混合/雾/Gamma/alpha test；离线 naga SPIR-V |
| **赛道/车辆/纹理格式** | ✅ 全量校验 | 92 VIV / 2,827 成员、317 QFS、7,267 FSH、4,020 FRD 块、23 ASF；`nfs4-tools verify E:/NFS4` |
| **引擎玩法（驾驶/对手/圈数/物理）** | 🟢 可运行预览 | 自动挡/转向/抓地/碰撞/橡皮筋对手/HUD/多视角；仍非完整 1:1 玩法复刻 |
| **音频** | 🟢 已实现主体 | BNK 全量解码（PCM/EA ADPCM/MicroTalk）、ASF、确定性混音、SDL3 设备、3D 声像 |
| **菜单 / 生涯 / 存档** | 🟢 菜单可用 | MNU/FEART 页面、YAML 配置、`SAVEDATA` 二进制读写；生涯/CDB/回放未完成 |
| **平台** | ✅ Windows 实机；🟡 Linux/macOS 待实机复验 | `scripts/verify_platform.sh`、[docs/PLATFORMS.md](docs/PLATFORMS.md) |
| **质量门** | ✅ 相关 crate 测试 + 金标准复跑 | 本次：engine 306、assets 52、memory 59、staterender 33、vfs 5、gfx 24 tests 通过；文档链接 / 金标准 / state 校验通过。全仓 `cargo fmt`/clippy 基线仍有历史告警，未批量格式化无关生成语料 |

> 旧版 README 的参考图 MAE（20.833 / 18.518 / 19.113）属于历史阶段，不再是当前验收口径；
> 旧状态见归档的 [docs/STATUS.md](docs/STATUS.md) 历史区块与 [docs/REFERENCE_ACCEPTANCE.md](docs/REFERENCE_ACCEPTANCE.md)。

---

## 技术要点

1. **裸 Vulkan 1.3**：`ash` 0.38，显式对象、动态加载；不引入 wgpu/vulkano/渲染图；
   实例 `apiVersion=1.3.0`，MSAA、D32 depth、B8G8R8A8/R8G8B8A8 surface。
2. **THRASH ABI 是契约**：`Rvx` 32 B `x,y,z,rhw,color,specular,u,v`；屏幕空间 y 向下；
   顶点着色器从像素坐标精确重建 NDC（TwoSum + FMA），色/UV 线性插值按 retail；
   着色器离线经 `naga` 编译为 SPIR-V，运行时不带编译器。
3. **资源复用**：所有游戏资源由本项目解析（BIGF/QFS/FSH/FRD/FCE/BNK/ASF/…），
   绝不提交原版游戏二进制或数据（用户授权的金标准/状态测试证据除外，已单独标注）。
4. **确定性**：64 Hz 计时、固定步长、可注入输入/PRNG；状态文件/金标准比对可复现。
5. **配置只用 YAML**：`nfs4.yaml` 或 `--config`；原版 `TR.INI` 仅在导入时解析一次并写
   `cache/env/<TRACK>.yaml`；`SAVEDATA/` 按原版二进制格式读写（见 [docs/SAVEDATA.md](docs/SAVEDATA.md)）。
6. **无内嵌汇编**：核心/驱动正式路径无 `asm!`/`global_asm!`/软浮点；f64 中间量按 retail 舍入点
   截断。纯 Rust 门：`grep -rnE "asm!|global_asm!|naked_asm!|llvm_asm!" crates/` = 0。
7. **资源解析防御**：计数/偏移/乘法均有 sanity 上限，恶意或损坏资产不得 OOM/panic（见本次审计列表）。

### 配置（YAML）

示例 `nfs4.yaml`（放在可执行文件旁或工作目录，`--config` 可指定）：

```yaml
game:
  path: E:/NFS4
render:
  width: 1280
  height: 720
  vsync: true
  msaa: 4
  lod_near: 120.0
  lod_far: 1500.0
debug:
  track: UK
  car: B911
  start_s: 0.0
  autodrive: false
```

完整字段见 [docs/SETTINGS.md](docs/SETTINGS.md)；标准金标准命令固定用
`configs/state_bridge_grid.yaml`，不要改。

---

## 构建与质量门

```bash
cargo fmt --all
cargo build -p nfs4 -p nfs4-staterender -p nfs4-tools
cargo test -p nfs4-engine --lib
cargo test -p nfs4-assets -p nfs4-memory -p nfs4-staterender -p nfs4-vfs -p nfs4-gfx
python scripts/check_doc_links.py
python scripts/check_gold_standard.py
python scripts/check_gold_state.py gold_state/tick451
python scripts/check_gold_state.py gold_state/tick640
```

> 不要把 `cargo test --workspace` 当作日常命令：`nfs4-align` 含约 1M 行对齐语料，
> 全量测试可能 OOM。按相关 crate 运行即可。

---

## 文档入口

- [docs/README.md](docs/README.md) — 当前文档索引（活跃文档 / 历史归档 / 金标准 / schema）
- [docs/GOLD_STANDARD_TICK451_TICK640.md](docs/GOLD_STANDARD_TICK451_TICK640.md) — 金标准规范、判据、R733–R744 过程与残差归因
- [docs/STATE_TOOLS_MANUAL.md](docs/STATE_TOOLS_MANUAL.md) — `nfs4-state-render` / `nfs4-state-dump` 操作手册
- [docs/STATE_FILESYSTEM.md](docs/STATE_FILESYSTEM.md) — 标准状态文件系统 schema 与来源
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — 当前分层与渲染/资源/内存数据流
- [docs/ASSET_FORMATS.md](docs/ASSET_FORMATS.md) / [docs/ASSET_FORMATS_STATUS.md](docs/ASSET_FORMATS_STATUS.md) — 格式规范与置信度
- [docs/THRASH_API.md](docs/THRASH_API.md) — THRASH ABI 契约
- [docs/MEMORY_REPLAY.md](docs/MEMORY_REPLAY.md) — 全内存 dump 对照说明
- [docs/PLATFORMS.md](docs/PLATFORMS.md) / [docs/PLATFORM_VERIFICATION.md](docs/PLATFORM_VERIFICATION.md) — 平台构建与验证
- [docs/REPO_CLEANUP_2026-12-26.md](docs/REPO_CLEANUP_2026-12-26.md) — 分支/临时工件清理与审计修复记录

---

## 法律与许可

本项目代码以 **GPL-3.0-or-later** 发布。*Need for Speed* 是 Electronic Arts 的商标；
本项目与 EA/Watcom 无关联。用户需自行合法拥有游戏并承担资源使用责任；
仓库不包含原版可执行文件、游戏数据或由零售二进制衍生的反编译源码（除非单独说明的测试证据）。
参考项目（OpenNFS、HighStakesRE 等）的格式/算法借鉴与许可证见 [docs/REFERENCES.md](docs/REFERENCES.md)。
