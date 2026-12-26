# `nfs4-state-render` — 标准 state 文件系统 → 标准引擎 → 4K 金标准逐像素对比

R732 工具骨架（crate `crates/nfs4-staterender`，bin `nfs4-state-render`）。
输入是 R732 标准 `gold_state/tickNNN/`（数值 JSON，见 `STATE_FILESYSTEM.md`），
统一用**标准 `nfs4` 引擎二进制**渲染出 3840×2160 PNG，然后与唯一验收基准
`docs/gold_standard/`（tick451 / tick640，见 [gold_standard/manifest.json](gold_standard/manifest.json)）
做 RGBA8 逐字节比较。验收口径仍是 **0 diff 像素**；MAE/直方图只写报告，不设阈值、不参与调参。

R736 起 CLI 收敛为一条命令（TARGET 位置参数 + 自动默认值）；R732 的显式参数形式继续可用。
配套工具是 `nfs4-state-dump capture|convert`（raw dump ↔ 标准 state，见
[STATE_FILESYSTEM.md](STATE_FILESYSTEM.md)）；旧的 `nfs4-tools state-import` 是隐藏的兼容 alias
（`--help` 不再列出，运行时打印改用 `nfs4-state-dump convert` 的提示）。

## Quickstart（R736，最终用法）

```bash
# 渲染 + 自动对比：唯一需要记住的命令
cargo run -p nfs4-staterender -- tick451
#   = 读 gold_state/tick451 → 标准引擎 3840×2160 / 2 帧 → build/state-render/tick451.png
#     → 自动对比 docs/gold_standard/tick451_countdown.png → 0 diff 才 exit 0
cargo run -p nfs4-staterender -- tick640

# 不跑引擎 / 不需要 GPU：校验 state + 写无损输入 + 打印引擎计划
cargo run -p nfs4-staterender -- tick451 --dry-run

# 已有引擎 PNG：只与同 tick 的金标准 PNG 对比
cargo run -p nfs4-staterender -- tick451 --compare-only --out <engine.png>
```

`TARGET` 可以是 tick 数字（`451`）、目录名（`tick451`）、相对路径（`gold_state/tick451`）或
任意 state 目录路径。查找顺序：`<repo-root>/gold_state/tickNNN` → cwd 及其祖先的
`gold_state/tickNNN`（所以嵌套 worktree 也能用）。等价显式写法（脚本 / 任意 out 路径）：
`nfs4-state-render --state-dir gold_state/tick451 --out build/x.png`。`--out` 省略 →
`<repo-root>/build/state-render/tick<TICK>.png`；`--gold` 省略 → 同 tick 的
`docs/gold_standard/manifest.json` 条目。默认同目录下还会有 `<stem>.compare.json`、
`<stem>.state.json`、`<stem>.run.log` 和 `<stem>.legacy/{overlay.json,cloud_grid.bin}`。
`-h/--help`、缺失 tick / 文件 / 字段、`--compare-only` 缺 PNG 的错误都会给出下一步命令和可用 tick。
`tests/cli_smoke.rs` 用 `--compare-only` / `--dry-run` 做了不需要 GPU 的 smoke 测试（见文末）。

## 用法（显式参数与过渡路径）

```bash
# 标准目录（首选）：读 gold_state/tick451 → 引擎 → 输出 PNG → 对比金标准
cargo run -p nfs4-staterender -- \
  --state-dir gold_state/tick451 \
  --out build/recon/round732/s4_statetool732_tick451.png

# tick640 同构；--width/--height 默认 3840×2160
cargo run -p nfs4-staterender -- \
  --state-dir gold_state/tick640 \
  --out build/recon/round732/s4_statetool732_tick640.png

# 过渡路径（旧 R725/R727 overlay + grid，仅用于对照；不是默认输入）
cargo run -p nfs4-staterender -- \
  --legacy-overlay build/recon/round727/r727_overlay_tick451.json \
  --legacy-grid build/recon/round725/r725_grid_tick451.bin \
  --out build/recon/round732/s4_statetool732_legacy_tick451.png

# 只写转换后的输入 + 打印引擎命令/环境，不跑引擎
cargo run -p nfs4-staterender -- --state-dir gold_state/tick451 --out /tmp/a.png --dry-run

# 不重渲染，只用已有引擎 PNG 重新对比
cargo run -p nfs4-staterender -- --compare-only --out <engine.png> --tick 451
```

引擎默认顺序：`--nfs4-bin` → `$NFS4_STATE_RENDER_BIN` → `<repo-root>/target/debug/nfs4[.exe]`
→ `<repo-root>/target/release/nfs4[.exe]`。`<repo-root>` 默认从 cwd（再退到 state 路径）向上
找 `Cargo.toml` + `configs/state_bridge_grid.yaml`，也可用 `--repo-root` 显式指定。

### 主要参数

| 参数 | 默认 | 说明 |
|---|---|---|
| `TARGET`（位置参数） | — | `451` / `tick451` / `gold_state/tick451` / 任意 state 目录；与 `--state-dir` 二选一 |
| `--state-dir DIR` | — | 标准 `gold_state/tickNNN`（显式写法，与 `TARGET`/`--legacy-overlay` 二选一） |
| `--out PNG` | `build/state-render/tick<TICK>.png`（legacy：`legacy-tick<T>.png`） | 引擎 `--screenshot` 输出，也是被对比的引擎图；显式 `--out` 照旧可用 |
| `--width/--height` | 3840/2160 | 引擎帧尺寸；与金标准不一致会在对比时报尺寸错误 |
| `--gold PNG` | 自动（同 tick） | 先按 `docs/gold_standard/manifest.json` 的 `frames[].tick`，再退到 `build/recon/round725/r725_tick<T>_4k.png` |
| `--tick N` | state 的 tick | 只改金标准 PNG 选择，不改 state 数据/报告中的 `data_tick` |
| `--nfs4-bin PATH` | 自动 | 显式指定要测的引擎二进制（建议把当轮二进制固定路径，避免 target/ 被并行覆盖） |
| `--config YAML` | `configs/state_bridge_grid.yaml` | 标准引擎倒计时配置 |
| `--frames N` / `--msaa N` | 2 / 8 | 标准 4K recipe |
| `--env-base JSON` | 无 | 可选 R717 式 env 快照，取其中 `NFS4_*` 非废弃键作基底 |
| `--emit-dir DIR` | `<out stem>.legacy/` | 落盘 `overlay.json` + `cloud_grid.bin`（无损过渡输入） |
| `--compare-json / --engine-state / --log` | `<out>.*` 同目录 | 报告 / 引擎 state / 引擎日志路径 |
| `--dry-run` / `--compare-only` | — | 只转换+打印 / 只对比既有 PNG |
| `--allow-diff` | 关 | diff≠0 仍 exit 0（report-only；报告仍 `passed=false`） |
| `--no-verify-manifest` | 关 | 跳过 manifest 的 sha256/字节数校验 |
| `--v-bits HEX` | state 的 `cloud.scroll.v_bits` | 显式覆盖 `NFS4_CAPTURED_CLOUD_V_BITS` |
| `--trace-dir DIR` | 无 | 调试：`NFS4_ACTUAL_DRAW_TRACE` + `NFS4_SCENE_BATCH_TRACE` |

### 退出码

| code | 含义 |
|---:|---|
| 0 | 渲染+对比完成且 `changed_pixels == 0`（或给了 `--allow-diff`） |
| 4 | 渲染+对比完成但**不是**逐字节一致（报告仍已写出） |
| 2 | 参数/读取/schema/manifest/引擎执行错误（stderr 带原因） |

### 易用性 / 错误信息（R736）

- 只给 `TARGET`：自动解析 `gold_state/tickNNN`（repo root 优先，再 cwd 祖先）、默认 out、
  同 tick 金标准 PNG —— `nfs4-state-render tick451` 直接渲染 + 对比；exit 0 仅当 0 diff。
- **未知 tick**：`no state directory for tick 999` 会列出 `looked in:` 路径、`available
  gold_state ticks: tick451, tick640`、`create it with nfs4-state-dump convert 999` 和
  `--state-dir` 提示。不是 tick 的 TARGET（如 `banana`）会说明可接受的形式。
- **不完整 state 目录**：一次列出缺少的全部必需文件（frame/camera/racers/cloud/hud/manifest）
  与 `nfs4-state-dump convert 451`。
- **字段缺失 / JSON 类型错**（serde 错误）：错误链带文件名和 `missing field ...`，并附
  `regenerate with nfs4-state-dump convert N`；manifest 校验失败会列出 mismatch 并提示
  `--no-verify-manifest`（只检查时用）。
- **`--compare-only` 的 PNG 不存在**：提示先用 `nfs4-state-render <TARGET>` 渲染（默认
  `build/state-render/tick<TICK>.png`），或显式 `--out <existing.png>`。
- **自动金标准 PNG 找不到**：错误列出 `docs/gold_standard/manifest.json` 里可用的 tick，
  提示 `--gold <PNG>`。
- `--state-dir` 与 `TARGET` 同时给会被 clap 直接拒绝（`cannot be used with`）。
- `-h` 和 `--help` 都打印 QUICK START / WHAT TARGET ACCEPTS / DEFAULTS AND SIDE FILES；
  一个参数都不给（`nfs4-state-render`）打印同一份 help，而不是一行 usage 错误。

### Smoke 测试（不需要 GPU / 引擎）

`cargo test -p nfs4-staterender` 包含：

- `src/resolve.rs` 单测：tick 解析、repo root / cwd / 祖先查找、缺 tick 错误列可用 tick、
  不完整目录列全部缺文件、默认 out 命名。
- `tests/cli_smoke.rs`：`-h/--help` 示例；两张小 PNG 的 `--compare-only`（exit 0 / 4、
  `--allow-diff`、报告 JSON）；只给 `tick451` 的假 repo 版默认 out + 自动金标准；
  真实 `gold_state/tick451` 的 `tick451 --dry-run`（默认 out、自动金标准、写 `.legacy/`
  输入但**不**创建 PNG）；`--state-dir` 显式写法；缺 tick / 缺文件 / 缺 `--compare-only`
  PNG 的错误路径。

`--dry-run` 在没有引擎二进制时会打印 `note: ...` 并继续（所以 worktree 里无需先构建
`nfs4` 也能验证 state 读取/对比输入生成）。

## 数据流（纯数值，不看图选算法）

1. **读标准目录**：`StateFs::load` 读 `manifest/frame/camera/racers/cloud/hud.json`。
   结构检查：tick 一致性、8 racers、`raw_u32` 长度 0xAD4/4=693、cloud 13×13 cells 的
   `index = col*13 + row`、HUD 8 行、viewport/screen_rect 一致。manifest 列出的每个文件
   都核对 byte size + SHA-256（`src/sha256.rs` 自带实现，无额外依赖）。
2. **无损重建过渡输入**（`src/legacy.rs` + `StateFs::cloud_grid_bytes`）：
   - `tick451_racers[i].raw_ad4` = `racers.json` 的 `raw_u32` 按 little-endian 字节写成 hex
     （抽查与 R725 overlay 逐字符相同）；
   - `tick451_camera` = `camera.json` 的 kind/pos/right/up/forward/lens；
   - `hud_*` = `hud.json` 的 canvas_width / map_mode / best_lap_ticks / opponents；
   - `cloud_grid.bin` = 169 格 `pos_bits[3]`，再 169 格 `uv_bits[2] + color`，按 index 排序；
     重建后 sha256 必须等于 `cloud.json.grid_sha256`（tick451 = `225c7e25…` = R725 grid 原文件）。
3. **标准引擎**：`cargo` 构建的 `nfs4` 二进制，cwd=repo-root，参数为
   `--config configs/state_bridge_grid.yaml --width W --height H --frames 2 --screenshot OUT --state-json STATE`。
   环境变量完全由本工具重建（父 shell 的 `NFS4_*` 一律清掉）：
   - R717/R725 canonical 6 键：`NFS4_CAPTURED_BMW5_OH18=1`, `NFS4_CAPTURED_F64_PROJ=1`,
     `NFS4_CAPTURED_PIVOT_BY_MODEL=1`, `NFS4_CAPTURED_PIVOT_MODE=solved3`,
     `NFS4_CAPTURED_RIVAL_EXTRA_PARTS=:OC,:OH,:OD;:OC,:OH,:OD,:ODL;:OC;:OC;:OC;:ORB;`,
     `NFS4_CAPTURED_RIVAL_MAIN_Z=1`；
   - `NFS4_MSAA=8`；`NFS4_CAPTURED_STATE_OVERLAY=<overlay.json>`;
     `NFS4_CAPTURED_CLOUD_GRID_FILE=<cloud_grid.bin>`;
     `NFS4_CAPTURED_CLOUD_V_BITS=<scroll.v_bits, 8 hex>`;
   - **`NFS4_R725_MIRROR_TICK=<state tick>`（451 或 640）**：R727/R728/R729 之后这个键是
     同 run 后视镜快照 / 本车 replay / tick640 对手 replay 的选择器，缺了会退回 journal
     路径（实测多 ~850k diff 像素）。R725 的 GOLD_STANDARD 文本写在它之前，R730/R731 的
     4K env 已包含它；
   - **`NFS4_GOLD_STATE_DIR=<本次 state 目录的绝对路径>`（R736）**：引擎自己打开
     `geometry/*.json` 并解码 `textures/*.fsh`，替代 owncar / tick640 rivals / mirror
     的 R725 烘焙数据。legacy-overlay 模式下不设；env-base 里残留的同名键会被清掉。
   - 去掉 `NFS4_CAPTURED_CLOUD_TICK451` / `NFS4_CAPTURED_PRIMARY_K` /
     `NFS4_CAPTURED_CLOUD_GRID_RUN8` / `...RUN8_V_BITS` 等废弃键（`--env-base` 时也过滤）。
4. **逐像素对比**（`src/image.rs`）：PNG 解码为紧凑 RGBA8（RGB/gray 补 alpha=255；
   非 8-bit 报错），逐像素逐通道算绝对差，输出 `changed_pixels`、`exact_equal`、
   `max_channel_diff`、`mae_rgb`/`mae_rgba`、`pixels_gt_{1,4,16,64}`、
   通道/pixel 直方图、diff bbox/first/rows/cols、两图像素 SHA-256。
   报告是 `nfs4-state-render.report@1`，含输入 overlay/grid sha256、manifest 校验结果、
   引擎命令/env/耗时/退出码。

## 已做的端到端验证（R732，2026-12-26）

输入用 `gold_state/tick451` 与 `gold_state/tick640`（`manifest` 13/13 文件校验通过），
引擎用 R731 当轮固定的 `nfs4_r731_fix2.exe`（sha256 `04814a42…`；`target/debug/nfs4.exe`
会被并行构建覆盖，所以用冻结副本）：

| 帧 | state→legacy 输入 | 引擎输出 PNG sha256 | 对比金标准 |
|---|---|---|---|
| tick451 | grid sha `225c7e25…`、v_bits `3f2d2f48` | `a8cc58e3…` = R731 `r731_A_4k.png` 逐字节 | 168 px 差 / max 12 / gt16 0 / MAE 0.00003798 |
| tick640 | grid sha `0aba5f1e…`、v_bits `3f75c2de` | `d7353e4f…` = R731 `r731_B_4k.png` 逐字节 | 1801 px 差 / max 61 / gt16 149 / MAE 0.00117533 |

即：**用标准 `gold_state` 目录 + 本工具得到的 4K 图，与 R731 手工 Python runner 的原图
逐字节相同**（两项 sha 都与 `build/recon/round731/r731_stats.json` 对得上）。
1519→168 px 的差别来自最初误用了 `nfs4_r731_fix.exe`（旧一版 fix）；换成 R731 当轮
`nfs4_r731_fix2.exe` 后即 `r731_stats.json` 的 A=168 / B=1801 数值。残差不是本工具的
问题（是 R731/R732 引擎自身的剩余像素对齐工作）。
`--legacy-overlay r727_overlay_tick451.json + r725_grid_tick451.bin` 也复现同一 PNG sha。

## 当前验收状态（Round 744 + 2026-12-26 清理；当前口径）

标准 `gold_state` → 标准引擎，4K / MSAA 8 / `--frames 2`：

| 帧 | changed_pixels | exact_equal | max | MAE RGB | 备注 |
|---|---:|---|---:|---:|---|
| tick451 | **0** | **true** | 0 | 0 | 0 diff |
| tick640 | **1** | false | **1** | **4.0187757201646094e-08** | 唯一 diff `(1517,144)`：ours `(63,64,44)` vs gold `(63,64,45)`，1 LSB blue；known issue（用户确认） |

当前对比图与逐像素报告：`docs/images/gold_compare_tick{451,640}.png`、
`docs/gold_standard/verification/tick{451,640}.compare.json`。

- 8,294,399 / 8,294,400 像素逐字节相同；`nfs4-state-render tick640` 目前 **exit 4 是预期**，
  `tick451` exit 0。
- R733–R741 的过程数字：A 168→1→0，B 1,801→1,227→24→18→5→1。**最后 1 px 的根因 = NVIDIA 对 naga
  FS 模块 FMix/Pow 的 SASS codegen 差**（R741；retail glslang FS SPIR-V 注入 → both 0 exact，仅诊断、
  不可提交；naga-only 变体无效）→ 当前是已知 NV codegen 残差（UNKNOWN / partial），不是几何、深度、
  coverage 或绘制顺序（R740 已逐 sample 证）。
- 详见 [GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md) §6 与
  `build/recon/round741/s4_gold741_REPORT.md`。

## 现在的边界（诚实状态）

- **已接入引擎**：frame/camera/racers/cloud/hud 六个标准文件（通过上述无损过渡输入）。
- **R736 起直接进引擎**：`geometry/{owncar,rivals,mirror}.json` + 其
  `texture_refs[].fsh` 指定的 `textures/*.fsh`。`plan_render` 把本次 state 目录的
  绝对路径写进 `NFS4_GOLD_STATE_DIR`；引擎
  （`crates/nfs4-engine/src/gold_state_runtime.rs`）按
  `nfs4-gold-state.geometry@1` schema 解析顶点/draw/index/贴图引用，把 0x7D FSH
  解成 RGBA8 后上传到 draw 的 texture 位置。owncar、tick640 rivals、mirror 的
  R725 烘焙表与 RDC PNG 影子被替代；`NFS4_GOLD_STATE=0` 可强制旧内嵌 fallback
  （env 未设或数据校验失败时也自动 fallback）。R736 验证（当时）：tick451 **0 diff**、
  tick640 **24 px**（R740 后 tick640 1 px，见上节），两张 PNG 的 sha256 与 R735 基线逐字节相同。
- **仍只做 manifest 校验（未进引擎）**：`globals.json / view.json / rng.json /
  weather.json`。HUD main 的 journal PNG 影子仍走原路径；tick451 的 rivals 仍走
  computed 路径（gold rivals 451 JSON 会被解析/校验，但 replay 会多 3590 px，默认
  不启用；`NFS4_GOLD_RIVAL_451=1` 是实验开关）。
- `gold_state/` 与 FSH 贴图是**生成树 / 游戏派生数据**，已入 git（见 `STATE_FILESYSTEM.md`）。
  本工具本身不提交任何游戏数据（金标准数据由仓库授权提交）；`build/recon/round732/` 下的 PNG/报告也只是本地证据。
- manifest 校验是严格的：R732 期间 root `gold_state` 有被 pretty-print 导致 size/sha
  与 manifest 不一致的情况，本工具会直接报错（这是预期的守门行为）。
