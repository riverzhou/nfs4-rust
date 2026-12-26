# Round 742 交接（goal：金标准 tick451/tick640 100% 一致 —— 当前终态文档）：**A tick451 = 0 diff exact_equal；B tick640 = 1 px (1517,144) 1 LSB blue（44 vs 45）**

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-26。HEAD **`16012af0`**（= R740 final）。本文件是 docs-only Round 742
（worktree `build/tmp/wt_g742_docs`，branch `g742-s5-docs`；未跑 cargo、未 launch、未改代码）。
当前验收基准 = R725 用户指定的金标准双帧（[GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)）。

## 1. 当前数字（4K / MSAA 8 / `--frames 2`，标准 `gold_state/tick451|640`）

| | A = tick451 | B = tick640 |
|---|---:|---:|
| changed_pixels | **0** | **1** — `(1517,144)` |
| exact_equal | **true** | false |
| max_channel_diff | 0 | **1** |
| MAE RGB | 0 | **4.0187757201646094e-08** |
| 逐像素一致 | 8,294,400 / 8,294,400 | **8,294,399 / 8,294,400** |
| 唯一 diff | — | ours `(63,64,44)` vs gold `(63,64,45)`，仅 blue −1 LSB |
| engine PNG sha256 | `95ff128fcf405c42…` | `437c87eded8f0457…` |

- **双金标准 100% 尚未达成**：A 已 exact_equal；B 不是 0 diff，差额就是这 1 px。
- B 的 8 sample：ours `(63,63,45)×7 + s6 (65,75,40)`；gold `(63,63,46)×7 + s6 (65,75,40)`；
  resolve 后 ours 44.375→44，gold 45.25→45。
- 核验工件：`build/recon/round740/r740_final_{A,B}.compare.json`；R741 base 重跑 sha 相同
  （`build/recon/round741/r741_base_{A,B}.compare.json`）。

## 2. 过程（R733–R741）

| 轮 | commit | 内容 | A | B |
|---|---|---|---:|---:|
| R733 | `c4533651` | slot-11 shadow composition（tick451 1 strip + 6 quads；tick640 replay 跳过 slot-11） | 168→1 | 1,801→1,227 |
| R734 | `573c9307` | cutout / prop record view-z 排序 | 1→0 | 1,227→24 |
| R735 | `f09800cd` | LMP1 object billboard 顶点序（无像素变化，probe） | 0 | 24 |
| R736 | `cdfdd0c2` + `2cb25e89` | gold_state geometry JSON + FSH 直读；MSAA per-sample depth/colour probe（证明是 draw 顺序） | 0 | 24 |
| R737 | `8cdb7039` + `9a81c83f` | i686/x87 对照（与 x64 PNG 逐字节同，仍 24）；`sub_523520` 4000 深度桶 + FIFO（fistp round） | 0 | 24→18 |
| R738 | `246f369e` | sky cloud up-dot 用 x87 80-bit（`p.y−cam.y` 不落 f32） | 0 | 24→11（叠 R737：18→5） |
| R739 | `2d57464c` | 同桶 tie 序 block-table-first（oracle ev948/ev950） | 0 | 5（不变） |
| R740 | `16012af0` | 去掉标线 ZR 批次的 state-24 NDC 深度偏置 12/32768（oracle ev600 depthBiasRaw=0） | 0 | 5→1 |
| R741 | 0 commit | 最后 1 px 归因 = NVIDIA FS codegen（见 §3） | 0 | 1 |

## 3. 最后 1 px 的归因（R741）

- 输入逐位相同：uv_rhw / uv / texColor / rgb0 / visibility 全同；差只在 **FMix** 与 **Pow**：
  blue after FMix ours `0x3e3c3920`（`fc+a*(rgb−fc)`）vs oracle 软件 `0x3e3c3922`（`fc*(1−a)+rgb*a`），
  −2 ULP；after Pow ours `0x3e36bffc` vs `0x3e36bffe`。
- NVIDIA f32→UNORM8 翻点实测 **`0x3e36c000` = 11696/65536**（不是 45.5/255）；ours out.b 在翻点下
  4 ULP → 出 45；oracle GPU sample=46（oracle GPU out.b ≥ 翻点）。
- **retail glslang FS SPIR-V 注入（诊断，不提交）→ A 0 / B 0 both exact_equal**；同一 VS、同一
  varying、同一描述符/blend/depth，只换 FS 模块。→ 剩余差异只在 FS module codegen。
- naga-only WGSL 变体全部无效：V1 显式 mix（两 tick 44 px，更差）、V2 exp2/log2、V3 去 tint、
  V4 去 max 均同 base（B 仍 1 px）；R720 在旧 tick451 上的 7 个 naga-only 变体也无效。
- 结论 = **NVIDIA 对 naga FS 与 glslang retail FS 的 FMix/Pow SASS 降级不同**；当前源码级无解，
  已知 NV codegen 残差 / UNKNOWN（不是几何/深度/coverage/排序/f32 输入差）。唯一已证归零手段 =
  retail FS SPIR-V（游戏数据派生，不可提交）。是否 acceptable 留 lead；SASS 级（VK_KHR_pipeline_binary /
  SPIR-V 等价改写）未尝试。

## 4. 文档 / 工具 / 数据（本轮更新）

- `nfs4-state-render` / `nfs4-state-dump` 已定名（R736）：`cargo run -p nfs4-staterender -- tick451`
  （tick640 同）；操作手册 [STATE_TOOLS_MANUAL.md](STATE_TOOLS_MANUAL.md)。
- `gold_state/` 全量（JSON + 226 FSH）与 R725 全套（2 RDC、VB full、raw cdb dumps、overlay/grid/summary、
  4K PNG）已入 git（用户 2026-12-26 授权）；`docs/gold_standard/` 2 PNG + manifest 在 git。
- 本轮 docs：GOLD_STANDARD §6（最终状态）、STATE_TOOLS_MANUAL §0.1（现状：A 0 / B 1 px）、
  STATE_RENDER_TOOL「当前验收状态（Round 742）」、STATE_FILESYSTEM §6、
  gold_standard/README 的入库说明、PHASE_STATUS / STAGE4_STATUS / STAGE4_FINAL / STAGE5_FINAL 的
  Round 742 注、本交接。

## 5. 复现

```
# 用标准工具（4K / MSAA 8 / frames 2）
cargo run -p nfs4-staterender -- tick451            # 0 diff → exit 0
cargo run -p nfs4-staterender -- tick640            # 1 px → exit 4（当前预期）；--allow-diff 可 exit 0
# 只读复核
python build/recon/round741/analysis/s4_gold741_verify.py   # RESULT: ALL OK
```

## 6. 下一步 / 未闭环

- tick640 最后 1 px `(1517,144)` 1 LSB blue：已知 NV FMix/Pow codegen 残差；若必须 0 diff，只能走
  SASS 级对比/等价改写（`VK_KHR_pipeline_binary`、Nsight Graphics 未安装）或不可提交的 retail FS 诊断。
- Stage 4 data gate：canonical default 7/7 numeric+raw PASS、pending **[P208]**（1 ULP）、ready=false
  不变；P208 仍未闭环。阶段 1/2/3 结论未变；参考图观感（R686 report-only）未达门槛，结论未变。
- 旧 R719/R720 present (B)（0.715536868248 等，见 [TICK451_PRESENT_BASELINE.md](TICK451_PRESENT_BASELINE.md)）
  是旧 oracle 口径历史，**不是**当前验收；不要混用。

**R742 修正（s4-sass742）**：不是「编译器 naga vs glslang」本身——naga WGSL→GLSL 450→glslangValidator→SPIR-V 后注入仍 1 px 同值。真因是 **SPIR-V 模块形态**：retail FS = PushConstants + function-call CFG；naga FS = UBO struct + SSA → NVIDIA 对 FMix/Pow 的降级不同（retail FS SPIR-V 注入 → both 0 exact 仍成立）。VK_KHR_pipeline_binary 拿到的只是 NVVM/NVGL IR（非 SASS，mnemonic 0），Nsight 不可用 → SASS 指令级 UNKNOWN。
