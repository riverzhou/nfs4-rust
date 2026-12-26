# AGENTS.md — 给 AI / 人类协作者的工程约束与交接

> **🏆 最高准则（用户 2026-12-26）：tick451 / tick640 金标准双帧**
> 唯一渲染验收基准 = `docs/gold_standard/tick451_countdown.png`（倒计时）与
> `docs/gold_standard/tick640_gostart+2s.png`（发车后 2 s）；来源/判据/sha 见
> [docs/gold_standard/manifest.json](docs/gold_standard/manifest.json) 与
> [docs/GOLD_STANDARD_TICK451_TICK640.md](docs/GOLD_STANDARD_TICK451_TICK640.md)。
> **当前结果：tick451 = 0 diff exact；tick640 = 1 px `(1517,144)` 1 LSB blue，known issue（用户确认）。**
> 旧的抓内存/vulkan oracle 与参考图 MAE 阶段只作历史，不是验收/调参目标。

> **工具手册**：[docs/STATE_TOOLS_MANUAL.md](docs/STATE_TOOLS_MANUAL.md) —
> `nfs4-state-render` / `nfs4-state-dump` 用法、坑与验收命令；动这两个工具前先读。
> **文档总入口**：[docs/README.md](docs/README.md)（当前文档 / 历史归档 / 金标准 / schema）。
> **交接**：[docs/HANDOFF_2026-12-26_NEXT_SESSION.md](docs/HANDOFF_2026-12-26_NEXT_SESSION.md)
> （2026-12-26 晚状态；本文件 §8 是更新后的当前摘要）。
> **仓库清理与审计**：[docs/REPO_CLEANUP_2026-12-26.md](docs/REPO_CLEANUP_2026-12-26.md)。

> **⚠ 自动进比赛**：采集流程只用老的 `tools/memory_recon/auto_race.py`（`--pid <pid> --trigger <file>`）；
> 不要新写键盘导航/状态反馈替代脚本，也不要让用户手动进。详见 [docs/KEYBOARD_AUTOMATION.md](docs/KEYBOARD_AUTOMATION.md)。

开始任何工作前先读本文件、根 [README.md](README.md) / [README.en.md](README.en.md)、[docs/STATUS.md](docs/STATUS.md) 与
[docs/ASSET_FORMATS_STATUS.md](docs/ASSET_FORMATS_STATUS.md)；涉及图形先读 [docs/THRASH_API.md](docs/THRASH_API.md)。

## 0.0 工程原则（用户 2026-12-26，最高优先级操作约束）

0. **用最优雅的方式处理程序**：先读懂整体与根因，再选最小而完整、清晰、单一职责、无重复、
   可复用的方案；不要堆临时补丁、魔法开关或重复代码。能抽成小模块/小类型就抽；不能优雅
   落地的方案先不要写。改动必须保持可测试、可回滚、与金标准一致。
1. **编译必须零 warning**：warning 即失败。提交前必须通过
   `RUSTFLAGS="-D warnings" cargo check --workspace --all-targets`、32 位
   `RUSTFLAGS="-D warnings" cargo check --target i686-pc-windows-msvc -p nfs4-thrash-driver -p nfs4-thrash-host` 以及
   `RUSTFLAGS="-D warnings" cargo check --target aarch64-unknown-linux-gnu -p nfs4-vfs -p nfs4-assets -p nfs4-memory -p nfs4-tools`；
   禁止用 `#![allow(warnings)]` 或无条件 allow 掩盖新警告。只允许对明确标注的生成语料、
   保留的零售证据常量、FFI/跨位宽兼容项使用有注释、有作用域的 lint allow。
2. **全面彻底审计**：任何“完成/修好”前必须由多路独立只读复审覆盖整个改动面与回归面；
   逐项修复全部高/中/低置信度发现，再复审直到最新一轮无新发现。不得只凭自查或测试绿灯宣称完成。
3. **x64 / ARM64 跨平台一致**：不得让 x64 与 ARM64（Linux aarch64/macOS Apple Silicon）产生
   行为、数据格式、算法或可见结果差异；禁止未审计的指针宽度/`usize` 布局假设或仅一架构可编译
   的分支。所有条件编译必须有明确目标理由，平台相关实现保持同一语义；改动必须至少做 x64 与
   ARM64 target 的 check/静态审计（无法实机时明确标注未验证，不得假称已测）。
4. **完成才提交 tag**：只有上述原则、相关测试、金标准复验、文档链接检查都通过后，才提交并更新
   `gold-standard-2026-12-26` tag、推送 origin 与 gitlab。
5. **GitHub CI 只在正式 tag 跑（用户 2026-12-26）**：日常修改在本地完成 §9 门禁后提交即可，
   不要每次改动都推 GitHub 等 CI（太浪费时间）。`.github/workflows/ci.yml` 只在正式 tag
   push 或手动 `workflow_dispatch` 时运行；打正式 tag 时让 GitHub 自己跑完整 CI。

## 0. 任务边界

目标：用 Rust 从原版 `nfs4.exe`（Need for Speed 4: High Stakes，PC 4.50 系）重建可玩的跨平台游戏，
复用玩家自有资源，图形统一 Vulkan 1.3（THRASH ABI，裸 `ash`），输入 SDL3。
平台：Windows 10/11 x64、macOS 26+ Apple Silicon（KosmicKrisp ICD）、Ubuntu 26.04+ x64。

**不是目标**：分发游戏数据；把原版 exe 静态重编译后整包提交；用 wgpu/vulkano 替换手写 Vulkan；
为“跑起来”而伪造资源格式。

## 0.1 验证原则（用户 2026-12-18 指定，高于像素指标）

**用内存数据 + 算法对齐来验证；不要用图片对齐来验证。** 数据对齐能指出错在哪一个字段/函数/步骤，
图片对齐只能给出一个模糊的总误差。

- 做对齐时先读 dump 里的字段/数组/结构、journal 顶点/UV/颜色/状态与反编译公式；
  以这些数值为验收口径。像素对比/MAE 只作最后验证与回归报告，不作为调参目标；
  若与内存数据冲突，以内存数据为准。
- 每次修复记录：反编译/内存地址或 journal draw 号 → Rust 实现位置 → 可复现数值断言/单测；
  未闭环的标 partial/UNKNOWN，不写 verified。
- 当前执行路线以 [docs/PHASE_GOALS.md](docs/PHASE_GOALS.md) 五阶段为准：
  dump 彻底解析 → 逐函数数值对齐 → 禁止参考图调参 → 引擎倒计时场景对照同帧 Vulkan 帧 → 最后核对参考图。
  旧四阶段 MAE 记录只作历史，不得作为目标/通过门槛/搜索信号。
- 当前阶段 1–3 已 closeout（带 caveat）；**阶段 4 的金标准成果 = tick451 0 diff + tick640 1 px known issue**，
  旧 P208 数字 gate 仍存在但不再作为金标准之外的调参依据。

## 1. 环境事实

| 项 | 值 |
|---|---|
| 原版游戏 | `E:\NFS4`（**只读**，禁止修改/删除/重命名） |
| IDA Pro | `C:\Program Files\IDA Professional 9.4\idat.exe`（9.4，licence 已装） |
| Rust | 1.98+，targets：`x86_64-pc-windows-msvc`、`aarch64-apple-darwin`、`aarch64-unknown-linux-gnu`、`x86_64-unknown-linux-gnu`、`i686-pc-windows-msvc` |
| 构建依赖 | CMake ≥3.20（Ninja 可选/推荐）、MSVC/Clang、C 编译器；SDL3 由 crate 源码静态构建 |
| 网络 | 需要时 `http://192.168.3.251:8888`；cargo 使用 rsproxy |
| 当前验证机 | Windows 11 + RTX 4090（Vulkan 1.4 驱动，MSAA 8 / 4K）；Linux ARM64/Snapdragon 870 未实机验证 |
| Windows 工具链 | Rust target `x86_64-pc-windows-msvc` + MSVC Build Tools（link.exe/WinSDK/UCRT；**不需要完整 VS IDE**）+ CMake（Ninja 可选/推荐）+ C 编译器（SDL3 从 C 源码静态构建）。纯 Rust=运行时代码；不是“构建无需 C 工具链”。详见 README FAQ |

## 2. 仓库地图与所有权

```
crates/nfs4-vfs        容器层：BIGF/VIV、QFS、大小写不敏感安全路径
crates/nfs4-assets     格式层：FSH、FRD、FCE、BNK/ASF、FFN、MNU、POS、TGA、SAVEDATA、track 组装
crates/nfs4-gfx        图形层：Vulkan 1.3 后端 + THRASH 兼容 API + memjournal（禁止场景图/wgpu）
crates/nfs4-audio      音频层：确定性混音器、事件队列、BNK 适配、SDL3 设备
crates/nfs4-engine     玩法/场景层：相机、场景、CPU 变换、投影、光照、天空、HUD/菜单、比赛逻辑
crates/nfs4-memory     全内存 dump 语义解析、symbols、bridge（在线对照工具的输入层）
crates/nfs4-staterender 标准 gold_state → 标准 nfs4 引擎 → 4K 金标准逐像素对比
crates/nfs4-tools      资源/状态 CLI；memory_replay / frame_replay / journal_extract / dump_state 等
crates/nfs4-thrash-driver  32 位零售 THRASH Vulkan 驱动（产物 vulkan.dll；纯 Rust；无 asm）
crates/nfs4-thrash-host    驱动宿主
crates/nfs4-align      逐函数 dump 对齐语料（~1M 行，不参与运行时；单独测试）
crates/nfs4            应用入口（SDL3 窗口/输入/命令行）
re/ida/                IDA 数据库与导出物（可复现，不含 exe/dll）
tools/                 IDA、研究原型、内存采集/重建脚本（不参与 release 构建）
docs/                  文档/schema/金标准；索引 docs/README.md
gold_state/            标准状态目录 tick451/tick640（用户授权入库的测试证据）
```

并行协作按目录划分所有权；不要在别人的 crate 里做无关的格式化重构。
提交前至少对本次改动的 Rust 代码做格式化，并跑相关 crate 的 `cargo build` / `cargo test`；不要假装 CI 通过。

## 3. 铁律（违反即回滚）

1. **绝不提交未授权的游戏数据**：`nfs4.exe`、`eacsnd.dll`、`vulkana.dll`、`DATA/**`、原版
   `.VIV/.QFS/.FSH/.FRD/.FCE/.BNK/.ASF/.TGA/.MAD`。`.gitignore` 已覆盖；发现漏网立即加规则。
   **已授权例外（2026-12-26 用户明确同意，仅此范围）**：`docs/gold_standard/**`、
   `gold_state/**`、`build/recon/round725/**` 的抓帧/状态证据；不要扩散到其他游戏数据。
2. `E:\NFS4` 只读。需要实验时复制到 `target/tmp/` 或 `tools/research/work/`。
3. **Vulkan 裸 API 1.3**：`ash` 0.38（headers 1.3.281）+ 显式对象，`apiVersion=1.3.0`；
   不引入 wgpu/vulkano/render graph。着色器离线经 `naga` 编译为 SPIR-V，运行时不带编译器。
4. **THRASH ABI 契约**：`Rvx` 32 B `x,y,z,rhw,color,specular,u,v`；屏幕空间、y 向下、`rhw=1/w`。
   改布局必须同步单测、`docs/THRASH_API.md`、着色器 location 与 `nfs4-gfx` 顶点属性表。
   `PushUniform` 是 WGSL `Push` 的 96 B `#[repr(C)]` 镜像（大小/对齐有编译期断言）。
5. **格式结论必须可证伪**：新增解析器须读到精确 EOF/条目边界，在
   `docs/ASSET_FORMATS_STATUS.md` 标 VERIFIED / INFERRED / UNKNOWN 及证据；
   计数/偏移/乘法必须有 sanity 上限，解析损坏输入不得 panic/OOM。
6. **不复制参考项目代码**：HighStakesRE（GPL-3.0）、OpenNFS/NFS3 等只借鉴格式/算法，
   引用到 `docs/REFERENCES.md`。
7. **状态文档必须诚实**：README 状态矩阵是验收口径；不许把“能编译”写成“已完成”。
   tick640 的 1 px 写成 known issue；不要写成 0 diff。
8. **配置一律 YAML**：本项目自己的配置只用 `nfs4.yaml` / `--config`；`TR.INI`/`TRN.INI` 只在首次导入
   解析一次写成 `cache/env/<TRACK>.yaml`；`nfs4.ini` 属于原版 exe/驱动，本项目不读。
   **例外**：`SAVEDATA/` 是原版玩家数据（`config.dat`、`DB/*.CDB`、`RECORDS.DAT`、`ghost.gst`、
   `replay.rp4` 等），按原版二进制格式读写，不迁移 YAML；见 [docs/SAVEDATA.md](docs/SAVEDATA.md)。
9. **反编译优先**：游戏逻辑以 `re/decompiled/` Hex-Rays 参考源码为准（gitignored，不提交）；
   Rust 移植遵守 [docs/PORTING.md](docs/PORTING.md)，地道、标准、可测试，禁止伪代码直译；
   原函数地址写进注释/文档。
10. **体验不缩水**：目标 1:1 原版体验，可增强不可删减；旧真机参考图在 `docs/images/reference/`，
    但当前渲染验收以金标准双帧为准。
11. **纯 Rust 门**：正式路径无 `asm!` / `global_asm!` / `naked_asm!` / 软浮点 / x87 内嵌汇编；
    `grep -rnE "asm!|global_asm!|naked_asm!|llvm_asm!" crates/` 必须为 0。
12. **分支策略（2026-12-26 清理后）**：`master` 是唯一活跃分支；旧工作分支的统一归档是一个 tag
    `archive/pre-branch-cleanup-2026-12-26`（不是开发分支）。不要重新制造大量一次性分支。

## 4. 常用命令

```bash
# 构建 / 运行
cargo build -p nfs4 -p nfs4-staterender -p nfs4-tools
cargo run --release -p nfs4 -- --game E:/NFS4 --track UK
cargo run --release -p nfs4 -- --frames 60 --screenshot build/frame.png

# 金标准验收（当前唯一像素门）
cargo build -p nfs4 -p nfs4-staterender
./target/debug/nfs4-state-render tick451        # exit 0，0 diff
./target/debug/nfs4-state-render tick640        # exit 4，1 px known issue
python scripts/check_gold_standard.py
python scripts/check_gold_state.py gold_state/tick451
python scripts/check_gold_state.py gold_state/tick640

# 提交前质量门（按相关 crate；不要跑 workspace 全测试）
RUSTFLAGS="-D warnings" cargo check --workspace --all-targets
RUSTFLAGS="-D warnings" cargo check --target i686-pc-windows-msvc -p nfs4-thrash-driver -p nfs4-thrash-host
RUSTFLAGS="-D warnings" cargo check --target aarch64-unknown-linux-gnu -p nfs4-vfs -p nfs4-assets -p nfs4-memory -p nfs4-tools
cargo test -p nfs4-engine --lib
cargo test -p nfs4-assets -p nfs4-memory -p nfs4-staterender -p nfs4-vfs -p nfs4-gfx
python scripts/check_doc_links.py

# README 对比图（需要 build/state-render/tick451|640.png 已生成）
python scripts/make_gold_compare.py

# 资源探针（研究原型，需 Python 3）
python tools/research/viv.py verify
python tools/research/frd.py DATA/TRACKS/UK/TR.FRD
python tools/research/fsh.py --png out/ DATA/TRACKS/UK/TR0.QFS

# IDA 无头（用现有 i64 库，不要重复自动分析；约 60–120 s）
"/c/Program Files/IDA Professional 9.4/idat.exe" -A \
  -S"D:\GitHub\nfs4\tools\ida\export_re.py" \
  -L"D:\GitHub\nfs4\re\ida\out\ida.log" \
  "D:\GitHub\nfs4\re\ida\bin\nfs4.exe"
```

> 不要用 `cargo test --workspace` 当作日常命令：`nfs4-align` 含约 1M 行对齐语料，有 OOM 风险；
> 按相关 crate 测试。`cargo clippy --workspace --all-targets -- -D warnings` 目前并非零告警
> （历史生成代码有大量 `excessive_precision` 等），不要把它当成已绿的门。
> 全仓已于 2026-12-26 统一 `cargo fmt --all`，CI 跑全量 `cargo fmt --all -- --check`；
> 提交前请确保该命令通过，不要再引入未格式化的 Rust 代码。

## 5. IDA 无头工作流（必须遵守）

- 数据库：`re/ida/bin/nfs4.exe.i64`（已生成）。**不要重复自动分析**；新脚本直接在旧库上
  `idat -A -Sscript.py existing.i64` 打开，节省 2–3 分钟。
- 脚本契约：`ida_auto.auto_wait()` → 做事 → `idc.qexit(0)`；每段用 `try/except` 包裹，
  失败不能拖垮整批；输出 JSON 到 `re/ida/out/`，不要打印大段文本。
- Hex-Rays 只在必要时用（80 个种子已导出到 `re/ida/out/pseudocode/`）；
  批量反编译先按字符串/xref 筛函数，再 `ida_hexrays.decompile(ea)`。
- 关键地址（4.50，imagebase `0x400000`）：
  - `0x0055A580` THRASH 驱动加载器（33 次 `GetProcAddress`）；
  - `0x005AA4C0..0x005AA770` 33 个 `_THRASH_*@N` 名字字符串；
  - `0x0059A770` `ThrashDriver`、`0x0059A790` `\thrash.ini`、`0x0059A79C` `THRASH`；
  - 玩家物理相关地址见 `docs/research/repo-survey-nfs4.md`。
- 下一步优先反编译：赛道绘制路径（UV 生成）、eacsnd 混音契约、`TEXT/CDB` 生涯表。
- IDA MCP 插件不能在 `idat -A -S` 下工作（主线程被脚本占用）；批量用纯脚本，
  需要交互再开 GUI `ida.exe -S ...`。

## 6. 图形层不变量（踩过的坑）

1. **描述符**：采样图与采样器是两个 binding（`SAMPLED_IMAGE` + `SAMPLER`），UBO 是第三个
   binding 且为 `UNIFORM_BUFFER_DYNAMIC`；绑定时必须给 dynamic offset，否则 NVIDIA 驱动段错误。
2. **坐标**：`glam::camera::rh::proj::vulkan::perspective` 输出 y 向下 NDC；
   `Rvx::from_clip` 用 `(0.5 + ndc.y*0.5)*height`；改任一符号都会上下颠倒。
3. **RHW**：着色器对负 rhw 保留 `w=1/rhw` 近裁剪约定，正 rhw 走 retail 的 `w=1`；
   不要把它改回统一 `w=1/rhw`——会动 NDC/UV 的 ULP 并破坏金标准。
4. **顶点环**：每帧 `push_vertices` 一次，多个批次只 push indices + `draw_range`；
   uniform ring 每帧 4096 draw，超限会丢 draw 并告警。
5. **截图**：`--screenshot` 在同一条 command buffer 里把 swapchain image 转到
   `TRANSFER_SRC` 回读，再转回 `PRESENT_SRC`；PNG 通道序按 swapchain 格式翻转。
6. **纹理**：FSH 源单 mip；上传时自动生成 mip 链（linear blit，最多到 1x1），
   sampler 使用 mipmap linear / max_lod 12；`tupdate`/`tupdaterect` 只更新 level 0，
   mip 链会暂时过期。纯状态金标准路径使用各簇自己的 FSH 与固定状态。
7. **白名单/状态**：标准运行环境只含 canonical env（见 `state-render::render::CANONICAL_ENV`），
   父 shell 的 `NFS4_*` 必须被过滤；改环境键前先读 `docs/GOLD_STANDARD_TICK451_TICK640.md`。
8. **不要改着色器算术试图“优化”1 px**：tick640 的 1 px 是 NVIDIA 对 naga FS 模块 FMix/Pow 的
   codegen 差（R741/R742 已锁定）；source-level 变体已被否定。唯一 0 diff 诊断是零售 glslang
   FS SPIR-V 注入，属游戏数据派生，**不得提交**。

## 7. 资源层不变量

- VIV：`BIGF` 大端；条目 `offset,size,name\0` **无对齐**；`dataStart == align4(dir_end)`。
- QFS：`10 FB` + u24 大端长度；命令字 <0x80 / <0xC0 / <0xE0 / 0xFC 四段；
  offset 是“距离输出末尾 +1”；允许重叠拷贝。
- FSH：`SHPI`、`numEntries`、条目 8 字节；entry header 16 字节；`code>>8` 是到下一个附件的
  相对偏移；调色板是附件（0x2D ARGB1555）；无 DXT、无 mip。解析要按 offset 缓存并设总解码预算。
- FRD：`nBlocks = u32@0x1C + 1`，`((numVRoad+7)/8)==nBlocks`；块头 1512 字节；多边形 13 字节，
  `texture & 0x7FF` 是 FSH 索引；chunk 6 是地面/道具细节层（不是地平线）；`XObjHeader.nPolygons`
  在 **+44**；对象类型 3/6 有额外前缀。所有 block/object 计数有 sanity 上限（nobj ≤ 4096）。
- FCE：现代头 8248 字节；`GAMEART/COP1..4.FCE` 是 legacy 7940 字节头（leading counts +4..+24、
  后续字段 −36、数据基址 +7940、nParts@+248=1）；三角形 56 字节；顶点索引是部件内局部索引；
  部件表只有前 `nParts`（≤64）项有效；三角形必须归属 part，索引加法用 u64 检查。
- BNK/ASF：PT 头集（`PT\0\0`、0xFF 结束、0xFE 新变体）最多 256 变体；PCM 只接受 8/16-bit；
  ADPCM 帧数 checked；MicroTalk 样本上限 16M；不要恢复旧的无上限 `with_capacity`。
- TEXT：offset 表字符串扫描要 memoize 并累计输出预算；不要恢复 O(N²) 无界路径。
- 所有解析器必须拒绝越界计数/路径逃逸（包括 Windows 盘符前缀）且不得 panic。

## 8. 当前交接（2026-12-26 晚，金标准 + 全库清理之后）

1. **金标准双帧**：tick451 `0 diff exact_equal`；tick640 `1 px (1517,144)` 1 LSB blue = known issue
   （用户确认）。`nfs4-state-render tick451` exit 0，`tick640` exit 4（`--allow-diff` 才 exit 0）。
   对比图：`docs/images/gold_compare_tick451.png` / `gold_compare_tick640.png`；
   verification JSON：`docs/gold_standard/verification/`。
2. **标准状态管线**：`gold_state/tickNNN` → `nfs4-state-render` → 标准 `nfs4` 引擎 → 4K 逐像素比较。
   `nfs4-state-dump convert|capture` 在同一 crate `crates/nfs4-tools/src/bin/nfs4_state_dump.rs`。
   HUD 阴影贴图 `gold_state/shared/pairfinal_journal_textures/` 已 tracked（220 PNG / 1.6 MB）；
   引擎优先从 `NFS4_GOLD_STATE_DIR/../shared/...` 读取，**不要删它**，否则 HUD 会回退（1.45M px diff）。
3. **仓库整理**：`master` 唯一活跃分支；原 689 本地分支 + 235 origin 分支 + 6 worktree 已清理；
   所有旧 tip 归档 tag `archive/pre-branch-cleanup-2026-12-26`（已推双远端）。
4. **审计修复**：资源解析 OOM/panic 路径、路径安全、渲染 freeze/fence/`PushUniform`/draw trace 缓存、
   比对内存占用、memory_replay 非 Windows 编译、state_import 半写、碰撞 yaw、standings tie、
   键盘越界等已修；第二轮 4 路独立复审 + 2 路 delta 复审发现的全部高/中/低置信度项也已闭环：
   depth probe/swapchain 生命周期、rect upload barrier/异步、纹理错误清理、freeze wait；
   菜单 align/bias（默认 bias −0.55 保持视觉）、fixed_hz、SceneEnv/Arc<Spline>/栈数组 clip/
   props 排序预计算；FSH/TEXT/符号预算、FCE legacy COP1-4、LTB/VFS；frame_replay padded mips/
   pipeline 字段/fallback、state_import 预检、journal baseline 校验、state_capture 引号转义。
   最终独立复审 **NO_FINDINGS**；详见 [docs/REPO_CLEANUP_2026-12-26.md](docs/REPO_CLEANUP_2026-12-26.md)。
5. **全内存 dump 对照**：代码保留（`nfs4-memory`、`memjournal`、`nfs4-tools` 对照 bin），但旧抓帧
   oracle 目录已过期不再作验收；旧文档里的 present/MAE 数字仅是历史。
6. **下一步优先级**：① 用固定二进制复跑金标准 + Linux/macOS 平台实机验证；② Y700/aarch64 移植；
   ③ 性能基准（draw 合并 / descriptor buffer 只在有 GPU 基准后评估）；④ 完整玩法/音频流式/生涯网络；
   ⑤ 扩展跨平台对 Vulkan 深度探针/重建设施的回归测试（当前审计遗留已全部闭环）。
7. **调试开关**：`NFS4_TEX_ID`、`NFS4_SRC_ID`、`NFS4_SKIP_TEX`、`NFS4_ONLY_TEX`、
   `NFS4_NO_MARKINGS`、`NFS4_PROBE=x,y`、`NFS4_SKIP_CAR_BATCH`、`NFS4_SKY_*`、
   `NFS4_PIPELINE_CACHE`（`0` 关闭持久化 pipeline cache；默认 `cache/pipeline_cache.bin`）、
   `NFS4_MSAA`（0/1/2/≥3→1/2/4/8×；未设置=8×）等仍存在；
   标准金标准运行由 `state-render` 清理环境后重建 canonical env，父 shell 开关不得泄漏。
8. **不要做**：重写键盘自动进比赛脚本；恢复 `asm!`/x87 汇编；把旧 MAE 当验收；把 known 1 px
   写成 0；为了“看起来更现代”动 WGSL 算术或 NDC 路径。

## 9. 完成定义（Definition of Done）

一个改动只有同时满足以下条件才算完成：

- **编译必须零 warning**：x64 `cargo check --workspace --all-targets`、32 位
  `i686-pc-windows-msvc` driver/host、以及 Linux ARM64 core/tools check 均以
  `RUSTFLAGS="-D warnings"` 通过（warning 即失败）；
- 相关 crate 的 `cargo build` 与 `cargo test` 通过（不要贪 `cargo test --workspace`）；
  涉及渲染的改动必须重跑 `nfs4-state-render tick451`（0 diff）与 `tick640`（仍应仅 1 px，除非
  任务就是解释/修改该已知残差）；不允许在无说明的情况下扩大 diff。
- 涉及渲染的改动附 `--screenshot` / state-render 产出的 PNG（提交到 `docs/images/` 或 PR）
  与 compare 报告；涉及金标准的更新必须同步 `docs/gold_standard/` 的 manifest/README/verification。
- 涉及格式的改动更新 `docs/ASSET_FORMATS*.md` 置信度与证据；解析器加固补可复现单测。
- 涉及 ABI/平台的改动更新对应文档与 `README.md` 状态矩阵。
- 不新增未授权的游戏数据依赖，不引入未声明的第三方二进制。
- 改格式/流程后跑 `python scripts/check_doc_links.py`（CI 也跑）；Rust 代码须通过
  `cargo fmt --all -- --check`（CI 全量门；全仓格式化基线已清零）。
- 新文档放当前文档或明确标历史；README/AGENTS 的当前状态必须诚实同步。
- 方案必须符合 §0.0 的“最优雅方式”原则；不得以临时补丁/重复实现/魔法开关交差。
- 完成后必须完成 §0.0 的独立审计循环，最新一轮复审无发现才可更新 tag。

## 10. 文档 / 聊天文件链接规范（Windows）

- **聊天里给用户的绝对路径链接必须盘符开头、无前导 `/`**：
  `[label](<D:/GitHub/nfs4/docs/images/x.png>)`；**不要写 `</D:/...>`**（DSH Web 会解析成
  `D:\D:\...` 打不开）。
- 仓库文档之间优先用相对 Markdown 所在目录的路径（`docs/MEMORY_REPLAY.md` → `images/x.png`），
  不硬编码盘符绝对路径。
- 图片/报告作为交付时用 `present` 声明工件；聊天里保留相同图片的绝对链接。
- `scripts/check_doc_links.py` 检查所有 tracked `.md` 的本地目标存在，并拒绝 `</D:/...>`；
  改文档后本地跑一遍（当前历史 handoff 很多，链接必须保持可解析）。
- 当前文档总入口：[docs/README.md](docs/README.md)；旧 `HANDOFF_*` 是历史，遇到与 README/STATUS/
  GOLD_STANDARD 冲突时以后者为准。
