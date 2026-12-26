# Round 725 交接（goal 发车帧 100% 一致）：**金标准双帧抓成 — A tick451（倒计时）/ B tick640（发车后 2s），第三人称 kind3，60fps；硬判据全过**；engine 支持第三人称 CameraPose override

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-26。BASE 前 `114cc7d3`。engine 提交 `9283447e`→`ec3ec23a`（4 files +376/−1）。capture 无 commit。

## 1. 新金标准（R725，用户指定：这两套为唯一金标准；旧的抓内存/vulkan 只作参考/将删）

| | 帧 A = tick451 | 帧 B = tick640 |
|---|---|---|
| state（0x51BD7A 断点冻结后 .writemem） | tick=451, start=512, started=0 | tick=640, started=1 → race.time 2.00s |
| scroll_v bits | `0x3f2d2f48` | `0x3f75c2de` |
| camera kind | **3 = Heli Cam → 第三人称**（离 racer0 5.38m） | **3**（5.39m） |
| RDC full VB (1,223,160 B) == flush primary | sha `23a067b7…` == `wf_002_primary.bin` 逐字节 | sha `fb0f07e9…` 逐字节 |
| cloud draw | ev27, **306** indices, offset 93, stride 40, pipeline 208 | ev27, **312** indices |
| exact-lattice（state scroll） | **241/306**（颜色 241/241，46 cells；min(v)==scroll） | **250/312**（颜色 250/250，47 cells） |
| 4K PresentedImage | `r725_tick451_4k.png`（TIME 0:00.00，红灯，白车后视） | `r725_tick640_4k.png`（TIME 0:02.00，车列已散开） |
| RDC | `run451/capture/same_run.rdc` sha `ae7d47f8…`, present ev1277 | `run640/...` sha `a21a268c…`, present ev1262 |

- tick451（第三人称）的 cloud draw 是 **306 index（少一个云格）**，之后 draw offset 399（R724 是 405）→ A 的 exact-lattice 是 **241/306（79%）**（按 312 窗口也 241）；B 250/312 逐字吻合。机制判据（VB==primary 逐字节、颜色 100%、大量整数格点、min(v)==scroll）全成立。
- **60fps**：copy 的 `vulkan.ini` `UncappedFPS 1→0`（FPSLimit=0、AntiAliasing=8 未动）、`nfs4.ini NoMovies=1`、retail vulkana.dll；两次成功 run 的 menu_ready 严格谓词 True。E:\NFS4 源树 sha 0c2b590e… 未变。
- **第三人称**：state `camera_raw_190[0]==3` → exterior；4K 图看到整车。澄清 R724 camplan 的 UNKNOWN：attempt2 kind2 是因为用了老 SAVEDATA（camera1=1→Bumper）；当前 E config `cd6b999f…` slots [5,3,1,2]→kinds [3,6,2,1]、last [3,3] → tick451 直接 kind3。
- 过程：2 次脚本 log() bug 未启动；tick640 第 1 次被 `if tick>470 raise` 误杀 → 改 `>TARGET_TICK` fresh copy 重试成功。本轮实际启动 3 次。
- 文件（build/recon/round725/）：`r725_tick451_4k.png` / `r725_tick640_4k.png`、`r725_overlay_tick451.json` / `r725_overlay_tick640.json`（`tick451_camera.kind=3`）、`r725_grid_tick451.bin` / `r725_grid_tick640.bin`、`r725_t451_rdc_vb_full.bin`、`r725_same_frame_summary.json`、`run451/`、`run640/`、报告 `s4_windbgcap725_REPORT.md`。

## 2. engine 第三人称 support（`ec3ec23a`，cherry-pick `9283447e`）
- camera.rs：camera_kind 常量（1 InCar/2 Bumper/3 Heli/4 Roof/5 High/6 Low）、`camera_kind_hides_own_car`（None→hide；0..2→hide；3..6→show）、`CapturedCameraPose{position,right,up,forward,kind,fov_y_deg}`、from_overlay_json/with_raw_kind。
- lib.rs：`countdown_camera_kind: Option<u32>`、set_countdown_camera_kind；countdown car filter 改 `!(countdown>0 && kind None/0/1/2)` → kind3–6 时显示本车。
- config.rs：`debug.countdown_camera_kind`。main.rs：countdown_camera_basis 后应用 kind；NFS4_CAPTURED_STATE_OVERLAY 的 `tick451_camera` 现在读（pos/right/up/forward + kind；fov 可选）。旧无 kind 行为等同旧 hide。
- tests: engine **287 passed**（lead 复核）。
- 扫描 36 overlay：35 的 tick451_camera 与 state_bridge_grid countdown_camera 逐值同 → canonical 恒等。

## 3. 下一步
- Round 726（s4-gold726 已派）：用金标准 A/B + overlay/grid + 新 engine 4K 对比 → diff 数字（期望接近 0；A tick451 的 cloud grid/scroll 与 frame 精确对齐）。
- 之后：删旧抓帧 oracle 数据（用户：「之前的抓内存/vulkan 的数据可以删掉了」）；docs 更新（TICK451_PRESENT_BASELINE 以 R725 金标准为基准）。
- 清理 build/tmp/wt_g725_windbgcap。
