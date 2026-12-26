# 交接 — 新会话从这里开始（2026-12-26 晚，金标准 + 全库清理后）

> **历史交接（已被取代）**：这是 2026-12-26 下午（可玩 Demo 之前）的状态；当前交接见
> [HANDOFF_2026-12-26_PLAYABLE_DEMO.md](HANDOFF_2026-12-26_PLAYABLE_DEMO.md)。

> 先读：根 [README.md](../README.md) → [docs/README.md](README.md) → 本页。
> 操作手册：[STATE_TOOLS_MANUAL.md](STATE_TOOLS_MANUAL.md)；
> 金标准：[GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)；
> 清理/审计：[REPO_CLEANUP_2026-12-26.md](REPO_CLEANUP_2026-12-26.md)。

## 0. 一句话现状

**标准 `gold_state` 结构化内存 dump → 纯 Rust 标准引擎 → 4K 金标准双帧** 已跑通：
**tick451 = 0 diff exact_equal**；**tick640 = 1 px `(1517,144)` blue 1 LSB = known issue（用户确认）**。
金标准 8,294,400 像素里 8,294,399 一致，max Δ 1，MAE RGB 4.0187757e-8。
全库已完成一次审计修复与 git 分支/worktree/旧 oracle 清理；`master` 是唯一活跃分支。

## 1. 当前数字（`nfs4-state-render` 实测）

| | A tick451 | B tick640 |
|---|---:|---:|
| changed_pixels | **0** | **1** |
| exact_equal | **true** | false |
| max_channel_diff | 0 | **1** |
| MAE RGB | 0 | 4.0187757e-8 |
| 一致像素 | 8,294,400 / 8,294,400 | 8,294,399 / 8,294,400 |
| 引擎 PNG sha256 | `95ff128f…` | `437c87ed…` |

- 1 px 归因不变：NVIDIA 对 naga FS 模块 FMix/Pow codegen 差；retail glslang FS 注入诊断可 0 diff，
  但属游戏数据派生，不可提交；naga 源码变体无解。
- 验证报告：[verification/tick451.compare.json](gold_standard/verification/tick451.compare.json)、
  [tick640.compare.json](gold_standard/verification/tick640.compare.json)。
- README 对比图：[images/gold_compare_tick451.png](images/gold_compare_tick451.png)、
  [images/gold_compare_tick640.png](images/gold_compare_tick640.png)。

## 2. 交付物（均在 git）

- **金标准**：`docs/gold_standard/tick451_countdown.png`、`tick640_gostart+2s.png`、`manifest.json`、
  `README.md`、`verification/`；脚本 `scripts/check_gold_standard.py`、`scripts/make_gold_compare.py`。
- **标准状态**：`gold_state/tick451/`、`gold_state/tick640/`（14 JSON + 226 FSH；不要 pretty-print）。
- **工具**：`nfs4-state-render [tick451|tick640|<dir>]`；
  `nfs4-state-dump convert|capture`；旧 `nfs4-tools state-import` 为隐藏别名。
- **R725 原始证据**：`build/recon/round725/` 已入库（1261 files，含 2 个 RDC）；
  近期关键实验证据保留 `round717`、`round733`–`round744`（本地，gitignored）。
- **全内存 dump 对照代码**：`nfs4-memory`、`nfs4-gfx/src/memjournal.rs`、
  `nfs4-tools/src/bin/{memory_replay,frame_replay,journal_extract,dump_state,...}.rs` 全部保留。
- **归档**：tag `archive/pre-branch-cleanup-2026-12-26` 保存清理前所有分支 tip（已推双远端）。

## 3. 本轮完成（2026-12-26）

1. **分支清理**：690 → 1 本地分支（`master`）；origin 删除 235 个旧分支（gitlab 本只有 master）；
   6 worktree 清理；旧 tip 归档 tag；`git branch -a` 只剩 master。
2. **磁盘清理**：`build/recon` 从 27 GiB 清到 1.7 GiB（保留 round717/725/733–744）；
   删除 `build/tmp`、旧 `thrash_*.log`、`build/rdc` 非 pairfinal 旧 dump。
3. **审计修复**：资源解析 OOM/panic 路径、VIV 路径逃逸、manifest 路径、渲染 freeze/fence、
   typed PushUniform、draw trace env 缓存、逐像素比对内存、memory_replay 非 Windows 编译、
   state_import 半写、碰撞 yaw、standings tie、键盘越界、TGA 翻转等；详见
   [REPO_CLEANUP_2026-12-26.md](REPO_CLEANUP_2026-12-26.md)。
4. **文档**：重写根 README、AGENTS、STATUS、ARCHITECTURE；新增 docs/README 索引与清理记录；
   历史 handoff/旧状态页顶部加归档提示条；更新 STATE_TOOLS_MANUAL / STATE_RENDER_TOOL /
   GOLD_STANDARD 的 known issue 口径。
5. **测试**：engine 306、assets 53 (+1 ignored)、memory 59、staterender 25+8、vfs 5、gfx 24 通过；
   金标准 A=0 diff / B=1 px 复核不变。第二轮多轮复审后最终检查同样通过，最终复审 NO_FINDINGS。

## 4. 规则/坑（必须记住）

1. 唯一金标准 = `docs/gold_standard/` 两帧；旧抓帧 oracle 与 MAE 只作历史。
2. 不要 `cargo test --workspace`（`nfs4-align` ~1M 行，OOM 风险）；按相关 crate 测试。
3. 正式路径无 `asm!`/x87 汇编/软浮点；f64 中间量按 retail 舍入点。
4. 不要为 1 px 改 WGSL 算术或 NDC 路径；已知问题已被用户接受。
5. 标准运行环境由 state-render 重建；父 shell 的 `NFS4_*` 不得泄漏。
6. 不 pretty-print `gold_state` JSON（manifest sha 会失效）；要改用 `nfs4-state-dump convert`。
7. 配置只用 YAML；`SAVEDATA/` 例外（原版二进制）。
8. 文档改后 `python scripts/check_doc_links.py`；金标准改后 `python scripts/check_gold_standard.py`。

## 5. 下一步（可选，按优先级）

1. 用固定 binary 复跑金标准 + `scripts/verify_platform.sh`（Linux/macOS 实机仍待）。
2. （已闭环）第二轮多轮独立复审修复了全部审计遗留：Vulkan 生命周期/depth probe/swapchain 失败路径、
   `update_texture_rect` async ring、菜单 align/bias（bias −0.55 保持默认视觉）、frame_replay 字段、
   FCE legacy COP1-4、FSH/TEXT/符号预算、state_import 预检等；最终复审 NO_FINDINGS。
3. Y700/aarch64 Linux 移植、性能基准（set/draw 合并 / descriptor buffer 需实测后决定）。
4. 完整玩法/音频流式/生涯网络仍按原路线继续；不要宣称整体已完成。

## 6. 复现/验证命令

```bash
cargo build -p nfs4 -p nfs4-staterender -p nfs4-tools
./target/debug/nfs4-state-render tick451        # exit 0, 0 diff
./target/debug/nfs4-state-render tick640        # exit 4, 1 px known issue
python scripts/check_gold_standard.py
python scripts/check_gold_state.py gold_state/tick451
python scripts/check_gold_state.py gold_state/tick640
python scripts/check_doc_links.py
cargo test -p nfs4-engine --lib
cargo test -p nfs4-assets -p nfs4-memory -p nfs4-staterender -p nfs4-vfs -p nfs4-gfx
python scripts/make_gold_compare.py
```
