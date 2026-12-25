# `nfs4-state-render` — 标准 state 文件系统 → 标准引擎 → 4K 金标准逐像素对比

R732 工具骨架（crate `crates/nfs4-staterender`，bin `nfs4-state-render`）。
输入是 R732 标准 `gold_state/tickNNN/`（数值 JSON，见 `STATE_FILESYSTEM.md`），
统一用**标准 `nfs4` 引擎二进制**渲染出 3840×2160 PNG，然后与唯一验收基准
`docs/gold_standard/`（tick451 / tick640，见 [gold_standard/manifest.json](gold_standard/manifest.json)）
做 RGBA8 逐字节比较。验收口径仍是 **0 diff 像素**；MAE/直方图只写报告，不设阈值、不参与调参。

## 用法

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
| `--state-dir DIR` | — | 标准 `gold_state/tickNNN`；与 `--legacy-overlay` 二选一 |
| `--out PNG` | 必填 | 引擎 `--screenshot` 输出，也是被对比的引擎图 |
| `--width/--height` | 3840/2160 | 引擎帧尺寸；与金标准不一致会在对比时报尺寸错误 |
| `--gold PNG` | 自动 | 先按 `docs/gold_standard/manifest.json` 的 `frames[].tick`，再退到 `build/recon/round725/r725_tick<T>_4k.png` |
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

## 现在的边界（诚实状态）

- **已接入引擎**：frame/camera/racers/cloud/hud 六个标准文件（通过上述无损过渡输入）。
- **已校验但引擎还没消费**：`globals.json / view.json / rng.json / weather.json /
  geometry/{owncar,rivals,mirror}.json / textures/*.fsh`。当前引擎仍使用编译进
  `nfs4-engine` 的 R725 固定几何/贴图表（`retail_*_r725_data`），本工具不做任何图片
  调参，也不伪造数据。等下一阶段引擎长出自己的 `state_dir` 输入（直接读 geometry/
  textures）后，本工具只需把它接到同一个 `nfs4` 二进制/同一 CLI。
- `gold_state/` 与 FSH 贴图是**生成树 / 游戏派生数据**，不入 git（见 `STATE_FILESYSTEM.md`）。
  本工具不提交任何游戏数据；`build/recon/round732/` 下的 PNG/报告也只是本地证据。
- manifest 校验是严格的：R732 期间 root `gold_state` 有被 pretty-print 导致 size/sha
  与 manifest 不一致的情况，本工具会直接报错（这是预期的守门行为）。
