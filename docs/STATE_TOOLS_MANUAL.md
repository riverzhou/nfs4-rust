# STATE TOOLS 操作手册（给用户，也给 AI/协作者）

> **先读这一页**。这是 `nfs4-state-*` 两件工具的唯一操作手册；权威 schema 见
> [STATE_FILESYSTEM.md](STATE_FILESYSTEM.md)，渲染工具细节见 [STATE_RENDER_TOOL.md](STATE_RENDER_TOOL.md)。
> 金标准 = `docs/gold_standard/`（详见 [GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)）。

## 0. 两条命令记住就够

```bash
cargo run -p nfs4-staterender -- tick451        # 渲染金标准 tick451 并与 gold PNG 逐像素比较（0 diff → exit 0）
cargo run -p nfs4-staterender -- tick640
```

- TARGET 可为 `451` / `tick451` / `gold_state/tick451` / 任意 state 目录。
- 默认输出 `build/state-render/tick451.png`；自动比较 `docs/gold_standard/tick451_countdown.png`。
- 退出码：`0` = 逐像素 0 diff；`4` = 有 diff（报告仍写）；`2` = 错误。

## 0.1 当前状态（Round 744 + 2026-12-26 清理；1 px known issue）

| 帧 | 标准命令 | 当前结果 | exit code |
|---|---|---|---:|
| tick451 | `nfs4-state-render tick451` | **0 diff / exact_equal** | 0 |
| tick640 | `nfs4-state-render tick640` | **1 px**：`(1517,144)` 1 LSB blue（R741 NV FS codegen）；8,294,399 / 8,294,400 像素一致；max 1；MAE 4.019e-8；gt16 0 | **4**（预期） |

- **双金标准 100% 一致尚未全达**：A 已 exact_equal，B 只剩 1 px = NVIDIA 对 naga 生成的 FS
  模块的 FMix/Pow codegen 差（R741/R742；零售 glslang FS SPIR-V 注入诊断 → both 0 exact，不可提交）。
  **用户 2026-12-26 已确认这是已知问题（known issue）**；报告仍按真实结果 `passed=false`，不写成 0 diff。
  R743 曾多出 13 px，原因是 `cloud_project` 仍把 `p.y−cam.y` 先存 f32；R744 改为纯 Rust 硬件 f64
  中间量后 13 px 全部消失（无 asm、无软浮点；retail FPCW=0x027F 是 53-bit，与 f64 等价）。详见
  [GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md) §6 与
  `build/recon/round744/s4_fprec744_REPORT.md`。
- `nfs4-state-render tick640` 的 **exit 4 是当前预期**（有 diff），不是工具错误；看 compare JSON 的
  `changed_pixels` / `exact_equal`。加 `--allow-diff` 可让 exit 0（报告仍 `passed=false`）。
- 正式路径（`nfs4-engine` / `nfs4` / `nfs4-staterender`，x64）已无 `asm!` / `global_asm!` /
  `naked_asm!` / x87 内嵌汇编；`NFS4_R737_X87_BASIS` / `NFS4_R737_X87_VIEW` 两个 R737 env 探针已删。
  `crates/nfs4-thrash-driver/` 的 32-bit retail 钩子 asm 也已清（R743，s4-driver743）→ **全仓库 asm grep = 0**。
- 过程：R733–R741 把 A 168→0、B 1,801→1；R743 清 asm 后 B 1→14；R744 用 f64 中间量修掉 13 px → B 14→1（见 GOLD_STANDARD §6.2）。

## 1. 两个工具

| 工具 | 作用 | 典型命令 |
|---|---|---|
| **nfs4-state-render** | 读 `gold_state/tickNNN` 标准目录 → 调标准 nfs4 引擎渲染 4K → 与金标准 PNG 逐像素比较 | `nfs4-state-render tick451` |
| **nfs4-state-dump** | ① `capture`：原版进程内存 → raw bin（cdb 断点）；② `convert`：bin → 标准目录（JSON+FSH） | `nfs4-state-dump convert tick451` / `nfs4-state-dump capture 451 --pid <PID>` |

`nfs4-tools state-import` 是旧隐藏兼容 alias（stderr 提示改用 `nfs4-state-dump convert`）。

## 2. nfs4-state-render CLI

```
nfs4-state-render [TARGET] [--state-dir DIR] [--out PNG] [--gold PNG]
                  [--width 3840] [--height 2160] [--frames 2] [--msaa 8]
                  [--compare-only] [--allow-diff] [--dry-run]
                  [--nfs4-bin EXE] [--config YAML] [--env-base JSON]
                  [--v-bits HEX] [--legacy-overlay JSON --legacy-grid BIN]
```

- 查找：repo-root `gold_state` 优先，再 cwd 祖先（嵌套 worktree 可在 main checkout 找到生成树）。
- 流程：manifest 13 文件 byte-size+sha 校验 → schema 结构校验 → 转成引擎输入 → 调 nfs4 引擎 → RGBA8 比较 → 报告 JSON（`nfs4-state-render.report@1`）。
- `--dry-run` 只打印计划；`--compare-only --out engine.png` 只比较已有 PNG；`--allow-diff` 有 diff 也 exit 0。
- 常见错误提示会列 looked-in、可用 tick，并提示 `nfs4-state-dump convert N`。

## 3. nfs4-state-dump CLI

### 3.1 convert（raw dump → 标准目录 JSON+FSH）

```bash
nfs4-state-dump convert tick451        # 自动发现默认输入 → gold_state/tick451
nfs4-state-dump convert tick640
nfs4-state-dump convert 451 --dry-run  # 只打印 plan
```
默认输入（R725）：`build/recon/round725/run451/windbg/win/`（raw bpt451_*）、
`r725_grid_tick451.bin`、`build/recon/round732/tick451_aux_bundle.json`；输出 `gold_state/tick451`。
TARGET 也可给 raw dump 目录（tick 从 `bpt<N>_*.bin` 推断）；显式 flag 可逐个覆盖。

### 3.2 capture（原版进程内存 → raw bin）

```bash
nfs4-state-dump capture 451                    # 写 bpt451_state.cdb（20 个 .writemem 块，地址与 R725 同）
nfs4-state-dump capture 451 --pid <PID> [--cdb <cdbX64.exe>]  # attach cdb，断点 0x51BD7A && dwo(0x853B5C)==451
```
**边界**：RenderDoc F12/API 抓帧、RDC→geometry/aux bundle 尚未自动化进 `capture`；完整 R725 流程见
`docs/STATE_FILESYSTEM.md §4.1`、`build/recon/round725/s4_windbg_cap725_capture.py`、
`tools/research/r732_geometry_export.py`、`tools/research/r732_state_bundle.py`。
（cdb 表达式里裸数字是 16 进制 → 必须 `0n451`。）

## 4. 标准目录 `gold_state/tickNNN/`

14 JSON：`manifest/frame/camera/racers/cloud/hud/globals/weather/rng/view` + `geometry/{owncar,rivals,mirror}.json` + `textures/index.json`；
贴图 `textures/*.fsh`（原版 FSH 0x7D ARGB8888，已入 git（用户授权全量入 git））。字段来源/置信度见 `STATE_FILESYSTEM.md`；schema `docs/schema/gold-state.schema.json`。

## 5. 检查/验证命令

```bash
python scripts/check_gold_state.py gold_state/tick451        # pass (960 checks after cleanup)
python scripts/check_gold_state.py gold_state/tick640        # pass (958 checks after cleanup)
python scripts/check_gold_standard.py                        # gold PNG sha/CRC
python scripts/check_doc_links.py
cargo test -p nfs4-staterender -p nfs4-engine --lib
```

## 6. 不要踩的坑（AI 必读）

1. **不要 pretty-print / 改 `gold_state` 的 JSON**（manifest 的 byte-size/sha 会失效）；`.gitattributes` `gold_state/** -text` 防 CRLF。要重新生成用 `nfs4-state-dump convert`。
2. **金标准数据已全量入 git（用户 2026-12-26 授权）**：`gold_state/` 全量（JSON+226 FSH，15 MB）、`build/recon/round725/` 全套（2 个 RDC、VB full、raw cdb dumps、overlay/grid/summary、4K PNG）、`docs/gold_standard/` 2 PNG + manifest 都已提交；/gold_state/ 已不在 .gitignore。
3. **并行 `cargo build` 会覆盖 `target/debug/nfs4.exe`** → 验证时固定 engine binary 并记录 sha（`--nfs4-bin`）。
4. `NFS4_R725_MIRROR_TICK=451|640` 是必需的（tool 从 state tick 自动派生）——手工跑 engine 时别忘。
5. 不要用旧抓帧 oracle 当验收（旧数据作废，只作参考）。
6. 一律 60fps 口径；E:\NFS4 只读；不 launch 除非是在做 capture。
7. **不要跑 `cargo test --workspace`**（OOM 风险）；只测相关 crate。
8. 时间/标签判据不算数：同帧判据 = RDC full VB == primary 逐字节 + scroll exact-lattice。
9. 金标准 4K PNG 只读；对比要读原 PNG（预览图的 WebP 是 downscale 不可用于比较）。
10. 改 docs → `python scripts/check_doc_links.py`。
11. **32 位（i686）对照 build（R737）**：`cargo build --target i686-pc-windows-msvc -p nfs4` 直接可编（target 已装）。必须用默认 feature `host-gamma-state`（nfs4-gfx 默认开）；若按 nfs4-thrash-driver 的 `default-features=false` 关掉它，32 位 engine 会走 retail 驱动的 x86 gamma 路径（忽略 GAMMA state 46）→ 整帧亮 ~1.2 LSB、98% 像素「假 diff」。默认 feature 下 i686 4K 输出与 x86_64 逐字节相同（R737 当时 A=0，B=24；R738–R740 之后未重测 i686）。

## 7. 相关文档

- [GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md) — 金标准双帧（最高准则）
- [STATE_FILESYSTEM.md](STATE_FILESYSTEM.md) — 标准文件系统 schema + convert/capture 细节
- [STATE_RENDER_TOOL.md](STATE_RENDER_TOOL.md) — state-render 工具说明
- [GOLD_STATE_GEOMETRY.md](GOLD_STATE_GEOMETRY.md) — geometry JSON
- `docs/HANDOFF_2026-12-21_ROUND7xx.md` — 各轮交接（历史）
- [HANDOFF_2026-12-21_ROUND742.md](HANDOFF_2026-12-21_ROUND742.md) — Round 742 交接：金标准终态（A 0 / B 1 px）与 R733–R741 过程
