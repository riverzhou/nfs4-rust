# Round 307 交接：批量对齐 + 对象语义 + 零售投影主点修复

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标与硬规则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段 1 仍是 partial，
阶段 2 仍是 partial，阶段 3 持续强制，阶段 4 **仍是 partial / 未过门**，阶段 5 未开始。
本轮未使用参考图或 MAE/SSIM 选算法；所有修复与验收均用内存 dump 常量、字段、
顶点/UV/RHW/Z/state 数值。

## 1. 阶段 1：剩余对象补齐（净增 8 个导出产物）

- `docs/memory_symbols.yaml`：CameraPose 新增 17 个字段（0xE0..0x188），旧 `0x170
  kind19_index` 纠正为 `blend_target_kind`；RacerInfo 新增 `0x1c roster_flags`
  （pairfinal `[1,2,2,2,2,2,2,2]`）。`crates/nfs4-memory` 支持 `f32x4`，两份
  golden 已重生并通过 `dump_state --check`。
- 新工具 `tools/memory_recon/dump_object_refs.py` → NFS4REFS1：33 nodes / 61 edges /
  13 invariants，含 `racer.info_ptr -> RacerInfo` 8/8、`racer.agent_ptr ->
  AgentBlock` 8/8、`AgentBlock+0x10 -> Racer` 8/8、camera target/slot 与
  road_node 引用；7 个原始 BIN + JSON。未命名区域原样导出：
  CameraPose 188/400 B、RacerInfo `0x24/0x30`（全 0）等，仍明确标 UNKNOWN。
- `scripts/extract_memory_dump.sh` 复跑成功：**260 artifacts / 6,502,180 B**。
- `cargo test -p nfs4-memory`：**25 passed / 0 failed**。细节见
  [DUMP_COVERAGE.md](DUMP_COVERAGE.md) 末尾 Round 307 节。

## 2. 阶段 2：批量函数对齐（净增 142 verified / 9 partial）

新模块（全部在 `crates/nfs4-engine/src/`，已有 91 个新数值测试）：

| 模块 | verified | partial | 主要区间/内容 |
|---|---:|---:|---|
| `retail_align_batch159.rs` | 38 | 0 | 0x401000..0x450000 音效/车辆/计时/查表/状态算子 |
| `retail_align_batch160.rs` | 33 | 0 | 0x450000..0x4F0000 字段/查表/数学辅助 |
| `retail_align_batch161.rs` | 6 | 3 | 高价值调用者：文本索引、16 槽定时器、界面名表/旋转左乘；文字宽度/放置/加载器为 partial |
| `retail_align_batch162.rs` | 30 | 6 | 0x4A0000..0x500000；含 pairfinal 常量/表格/相机/颜色 |
| `retail_align_batch163.rs` | 35 | 0 | 0x500000..0x590000 颜色格式转换/批量缓冲/数学 |

台账 [FUNCTION_ALIGNMENT.md](FUNCTION_ALIGNMENT.md) 已合并 151 行（142 verified +
9 partial），`docs/data/function_inventory.json` 已由
`tools/analysis/function_inventory.py` 重算：

- **verified 1506 / untouched 4112 / out_of_scope 751**（总 6369）
- missing_ledger_names = []；每个 verified 行都有数字证据，不含 MAE/SSIM/参考图/
  截图/pixel 等禁用词。
- 加 `--no-deps` 的 engine clippy 曾只因新 batch162 的 `0.707106` 常量（dump
  dbl_59A36C，非标准 1/sqrt2）报 `approx_constant`；已局部 `allow` 并保留原值。

## 3. 阶段 4 突破：主点 1020 + y 裁界 120..2040

根因：引擎主场景 glm view-projection 用 `h/2`（2160p 下 1080）为主点，而
`sub_453FB0`/pairfinal 管线常量为 `(1920,1020)`、`y_min=120`、`y_max=2040`。
MU11 的 16 个 engine-only 点不是可见性/LOD，是 60 px 垂直平移造成的假象。

已改：

- `projection.rs`：`RETAIL_NDC_Y_SHIFT = -1/18`、`RETAIL_CLIP_NDC_Y_LIMIT = 8/9`、
  `with_retail_principal_point(vp)`（clip-space T(0,-1/18,0)）；
- `lib.rs:2779`：主世界 `vp` 后应用零售主点平移；
- `scene.rs:192`：y 裁界改为 `|ndc.y|<=8/9`（屏幕 120..2040）；
- 新增 2 个单测：光轴落在 (1920,1020)、裁界输出 y=120..2040。

实际引擎 4K memory-camera + `NFS4_RETAIL_DEPTH=1` RVX 对账（不是离线预测）：

| 指标 | 修正前 | 修正后 |
|---|---:|---:|
| interior both / engine_only / journal_only / neither | 240 / 16 / 12 / 20 | **248 / 0 / 4 / 36** |
| interior agreement | 0.902778 | **0.986111** |
| interior both z mean / max | 0.016126 / 0.033318 | **0.002465 / 0.025692** |
| interior both rhw mean / max | 0.020157 / 0.041648 | **0.003081 / 0.032115** |
| MU11 top（interior both） | 89 | 60 |

复现与完整证据见 [STAGE3_COUNTDOWN.md](STAGE3_COUNTDOWN.md) 的 Round 307 节，
产物在 gitignored `build/recon/rvx_*round307*` 与 `build/recon/agent_p4/README.md`。

## 4. 下一轮继续入口（按优先级）

1. **P4-ZR01**：84 个 both 点 engine 顶层仍是 WEL4→journal 192 ZR01；最差 z
   是 white ribbon（mean0.01756/max0.03212）。必须从反编译/内存 journal 反算
   ZR01 procedural road 的采样行、半宽、高度、UV/纹理变体；不要用截图试参数。
2. **P4-backdrop**：4 个 journal_only 是 draw1699 TRF2 / draw1668 TRF1 /
   draw1147 OVR1 运行时四边形；恢复其生成算法，不要 overlay 冒充。
3. 阶段 2 继续从未完成 4112 条中按调用图优先渲染/相机/倒计时/HUD，并处理现有
   18 条 partial 的 UNKNOWN 分支；新函数仍须 内存数值断言 + 台账 + inventory 同步。
4. 阶段 1 最大未闭环是**非零模拟轴输入**（需要新采样：方向键/手柄轴绑定到
   steer/throttle/brake）与活跃 AI/剩余 raw heap 对象；旧 pairfinal 无法伪造。
5. 阶段 4 主点修复后先重跑 `rvx_compare` 与新数值报告，再继续 ZR01；只有数据级
   对账通过后才允许同帧 Vulkan present 的最终图对比；阶段 5 参考图仍未打开。

## 5. 本轮验证命令

```bash
python scripts/check_alignment_policy.py
python scripts/check_doc_links.py
cargo test --workspace
bash scripts/extract_memory_dump.sh build/rdc/pairfinal.full.bin \
  build/recon/extracted/pairfinal_phase1
bash scripts/check_memory_replay.sh
```

结果：policy OK（1506 verified）；links OK；workspace **689 passed / 0 failed**；
extract 260 artifacts / 6,502,180 B；memory replay 5 个 dump journal 全 0 差。
`cargo fmt --all -- --check` 与全 workspace `clippy -D warnings` 存在既有/其它文件
差异（见 `build/recon/fmt_check_round307.log`、`clippy_round307.log`），不是本轮
新逻辑引入，未做无关重排式全仓格式化。
