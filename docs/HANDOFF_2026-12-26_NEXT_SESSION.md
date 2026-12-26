# 交接 — 新会话从这里开始（2026-12-26 晚，gold 标准化 + state-render 阶段收尾）

> **先读（按顺序）**：`AGENTS.md` 顶部 blockquote（最高准则 + 工具手册指针）→
> [GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)（金标准双帧，§6 最终状态）
> → [STATE_TOOLS_MANUAL.md](STATE_TOOLS_MANUAL.md)（两个工具怎么用 + 坑）
> → [STATE_FILESYSTEM.md](STATE_FILESYSTEM.md)（标准文件系统 schema）
> → 本页（现状 + 下一步）。

## 0. 一句话现状

**两套 R725 金标准（tick451 倒计时 / tick640 发车后 2s，第三人称 kind3，60fps）已标准化入 git，
并有专用工具渲染：A 帧 0 diff（exact）；B 帧 1 px × 1 LSB（(1517,144) blue 44 vs 45）已彻底
归因为 NVIDIA 对 naga 形态 SPIR-V 的 FMix/Pow codegen 差 — 用户接受为 known residual。**
全仓库已无 asm；纯 Rust + 硬件 f64 中间量；gates 仍 7/7 numeric+raw PASS（pending P208）。

- HEAD（master）最新：`b941380f` docs（docs 改完），代码末次 `688370ff`（thrash-driver asm 清除），
  `47cd82ea`（R744 f64）。如需精确 HEAD 请 `git log -1`。
- 工作树干净；worktree 都已清。上一 goal（goal-34ce5364…）已 **complete**（rev8）。

## 1. 最终数字（R744 之后；`nfs4-state-render` 实测）

| | A tick451 | B tick640 |
|---|---:|---:|
| diff px | **0 exact_equal** | **1** — (1517,144)，blue 44 vs gold 45（1 LSB） |
| max / MAE | 0 / 0 | 1 / 4.0187757e-8 |
| 一致像素 | 8,294,400 / 8,294,400 | 8,294,399 / 8,294,400 |
| PNG sha256 | `95ff128f…`（= R734 后一直不变） | `437c87ed…`（R744 回到 R741 的数） |

- 1 px 归因（R741）：同一 Vulkan/GPU/驱动；顶点/NDC/depth/sample 全 bit 相等；
  **FMix/Pow**：我们 GPU FMix == `fc+a*(rgb−fc)`；oracle(glslang SPIR-V) == `fc*(1−a)+rgb*a`；
  out.b 0x3e36bffc vs 0x3e36bffe，UNORM8 翻转阈值 0x3e36c000 → 4 ULP 差 → 1 LSB。
  **retail glslang FS SPIR-V 注入（诊断）→ 两帧 0 exact**。R742 更正：不是「编译器名字」
  （naga WGSL→GLSL→glslang 仍 1 px 同值），是 **SPIR-V 模块形态**（retail PushConstants+CFG vs naga UBO+SSA）。
  naga-only 11 个变体无效；32/64 位、x87、AA 精度、Z 精度都已排除。
- 金标准门：`python scripts/check_gold_state.py gold_state/tick451|640` → 1044 / 1042 checks；
  `python scripts/check_gold_standard.py` → OK。

## 2. 交付物（都在 git）

- **金标准**：`docs/gold_standard/tick451_countdown.png`、`tick640_gostart+2s.png`（各 6.3 MB）+ `manifest.json` + `README.md`；`scripts/check_gold_standard.py`。
- **标准文件系统**：`gold_state/tick451/`、`gold_state/tick640/` — 每 tick 14 JSON
  （manifest/frame/camera/racers/cloud/hud/globals/weather/rng/view + geometry/{owncar,rivals,mirror} + textures/index）
  + 113 FSH（82 tex + 31 slot；0x7D）；共 254 files，226 FSH，15 MB。**全量入 git**（用户授权）。
  `.gitattributes`：`gold_state/** -text`（防 CRLF 破坏 manifest sha）。**不要 pretty-print JSON**。
- **R725 原始抓取全套**：`build/recon/round725/`（2 个 same_run.rdc、VB full、raw cdb dumps bpt451/640、
  overlay/grid、4K PNG、报告）**已入 git**（1261 files，含 RDC）。
- **工具**：
  - `nfs4-state-render [tick451|tick640|路径]` — 读标准目录→标准引擎→4K→对比 gold→exit 0 iff 0 diff（4=diff，2=err）；
    `--out` 默认 `build/state-render/tickNNN.png`；`--dry-run`/`--compare-only`/`--allow-diff`/`--state-dir` 等；
    `crates/nfs4-staterender`（新 crate）；docs STATE_RENDER_TOOL.md。
  - `nfs4-state-dump convert tick451`（raw → 标准目录） / `nfs4-state-dump capture 451`（cdb 断点脚本；
    `--pid` attach；RenderDoc 抓帧步骤仍手工，见 docs §4.1）；`crates/nfs4-tools/src/bin/nfs4_state_dump.rs`；
    旧 `nfs4-tools state-import` 为隐藏 alias。
  - `docs/STATE_TOOLS_MANUAL.md`（操作手册：命令、路径、坑）。
- **engine 已消费 gold_state**：`crates/nfs4-engine/src/gold_state_runtime.rs`（`NFS4_GOLD_STATE_DIR`）：
  geometry JSON + FSH 贴图 → 替代 baked 数组；fallback `retail_*_r725_data` 仍在（`NFS4_GOLD_STATE=0` 强制）。
  HUD formula data 不在 schema（仍 baked）；globals/view/rng/weather 仍只 manifest 校验。
- **文档**：GOLD_STANDARD（§6 最终状态 + 时间线）、STATE_FILESYSTEM、STATE_RENDER_TOOL、
  STATE_TOOLS_MANUAL、GOLD_STATE_GEOMETRY、PHASE_STATUS/STAGE4_STATUS/FINAL/STAGE5_FINAL（R742 banner +
  更新注），HANDOFF_…ROUND742.md、本页。**注意：部分文档还写着 R742 的 B=1 px/14 px 数字 —
  以后以 GOLD_STANDARD §6 + STATE_TOOLS_MANUAL §0.1 为准（R744 口径）。**

## 3. 本轮（R696→R744）修复链（简要；详见 GOLD_STANDARD §6.2 时间线）

- 车区残差：livery HSV / palette idx（driver id）/ plate atlas roster / draw order（block nbdData 序、
  per-block texture、per-row markings）/ props 相位（4000 桶）/ FLG 动画帧（tick451 → FLG1）。
- 数值：UNORM bit-replication（FSH/livery/journal/plate）；NDC TwoSum+FMA + NVIDIA 重结合（runtime one+fma）；
  fog_density=1/255；gl_Position.w=1；premultiplied UV；composite discard；fog FMix；vertex color
  B8G8R8A8_UNORM；fogColor ×(1/255)；mirror 全帧 viewport；cloud overlay v（RDC VB）；x87 UV chain；
  shadow-strip；UNORM attr；rival paint / alpha-63 gate；own-car/rival/mirror RDC ring replay；
  HUD 列表（per-run roster）；post-start HUD（tick640）；minimap/needle state；
  cutout record 深度排序；R737 bucket `fistp_round((mean_w−a2+6)*8)` + a2 表 + slot 顺序 + tie block-first；
  R738 cloud up-dot（x87 80-bit → 后改 f64 中间量）；R740 depth-bias=0（删 state-24 bias）。
- R743 去 asm（engine + thrash-driver 全清）→ R744 f64 中间量把 13 px 拿回 → B=1。
- 早前（R696–R720）：车区 9.5%→0，29→0，689>16→0，12,466→1 等（见各 ROUND7xx handoff）。

## 4. 关键规则/坑（必须记住）

1. **金标准 = `docs/gold_standard/` 两帧**；旧抓帧（R505/R723/R724 等）作废，别当验收。
   同帧判据 = RDC full VB == primary 逐字节 + scroll exact-lattice（250/312 或 241/306）。
2. **60fps 口径**：抓帧 copy 的 `vulkan.ini UncappedFPS 0`（retail vulkana.dll 读它）；
   正常 E:\NFS4 用我们的 Rust driver（`vulkan.yaml UncappedFPS: 0`）。E:\NFS4 只读。
3. **第三人称**：`E:\NFS4\SAVEDATA\config.dat` camera1(0x94)=5 → kind3 Heli；state `camera_raw_190[0]=3`。
   tick 451 倒计时（countdown 0.953s）/ tick 640 发车后 2s（GO=512，64 ticks/s）。
4. **不要 pretty-print `gold_state` JSON**（manifest byte/sha）；要改就 `nfs4-state-dump convert`。
5. **全仓 asm = 0**（用户硬要求；`grep -rnE "asm!|global_asm!|naked_asm!|llvm_asm!" crates/` 应为 0）。
   不用软件 f80/软浮点（性能）；浮点中间量用硬件 f64；数据布局保持原版 32-bit（u32/i32/f32）。
6. **不要 `cargo test --workspace`**（OOM 风险）；测相关 crate 即可（engine 304 / assets 50 / staterender 25+8）。
7. 并行 `cargo build` 会覆盖 `target/debug/nfs4.exe` → 验证时 pin binary 并记 sha。
8. 旧 oracle/参考图不用于调参；验证以数据对齐为准（AGENTS §0.1）。
9. git 仓库已含 15MB gold_state + 1261 files R725 抓帧（含 RDC）→ clone 大（pack ~218 MB）。
10. 一些历史文档数字过期（R742）。最终以 GOLD_STANDARD §6 + STATE_TOOLS_MANUAL §0.1（R744 口径）为准。

## 5. 下一步（可选，按优先级）

1. **清理收尾**：把剩余文档里 R742 的 B=1/14 px 口径统一到 R744（A 0，B 1 px）；`check_doc_links`。
2. **未验证**：thrash-driver 纯 Rust stub 的实机回放（UncappedFPS/Widescreen/headlight FXSAVE/tire EFLAGS/
   maptext producer 的 EBP/ECX 约定）——0 launch 本轮；要跑一次真机确认。
3. **旧抓帧数据清理**（用户之前说可删）：`agent_round505/same_tick_hud_v4`、`round666/s4_locator/run8`、
   `round722–724` 等旧 oracle（docs 已标作废）。
4. **Y700 / aarch64 Linux 移植**（用户：后期再做）：aarch64-unknown-linux-gnu target；Vulkan 1.3 版本/
   feature 需求；`cloud_dot_up_f64` 的 f64 路径已是纯 Rust（无 x86 asm 依赖，可移植）；
   Adreno 650 8× MSAA 性能未知 → 需要实测 + 可调 MSAA 档。
5. **性能专项**（可选）：fps/GPU 利用率基准；AVX2 编译选项（`-C target-cpu=x86-64-v3`）是否有收益；
   draw 合并/descriptor buffer 等（现在没有）。
6. **gate P208 raw 1 ULP**（历史 known）；数据级 gate 7/7 numeric+raw PASS，pending [P208]。

## 6. 复现/验证命令

```bash
nfs4-state-render tick451          # 应 exit 0（0 diff exact）
nfs4-state-render tick640          # 应 exit 4：1 px
python scripts/check_gold_state.py gold_state/tick451     # 1044 checks
python scripts/check_gold_standard.py                      # OK
python scripts/check_doc_links.py
cargo test -p nfs4-engine --lib    # 304
cargo test -p nfs4-staterender     # 25 + 8 smoke
grep -rnE "asm!|global_asm!|naked_asm!|llvm_asm!" crates/ # 0
```
