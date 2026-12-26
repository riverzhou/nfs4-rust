# 金标准逐像素复核报告（2026-12-26）

由 `nfs4-state-render` 生成，使用标准 `gold_state/tick451|640` 与标准 `nfs4` 引擎，
4K / MSAA 8 / `--frames 2`。报告是原始 compare JSON 的归档副本；路径字段保留了当次本地运行路径。

| 帧 | 引擎 PNG sha256 | changed_pixels | exact_equal | max Δ | MAE RGB |
|---|---|---:|---|---:|---:|
| tick451 | `95ff128fcf405c420343d6f769ff50901afef2f0b42216a41fae4f63141f8791` | **0** | **true** | 0 | 0 |
| tick640 | `437c87eded8f04574097dae1a0cd48ec9989a61a543c2b6dd5838268820ed9fd` | **1** | false | 1 | 4.0187757201646094e-8 |

- tick640 唯一差异：`(1517,144)`，ours `(63,64,44)` vs gold `(63,64,45)`（blue 1 LSB）；
  已归因为 NVIDIA 对 naga FS 模块 FMix/Pow codegen 差，用户确认作为 known issue。
- 对比图：`docs/images/gold_compare_tick451.png`、`gold_compare_tick640.png`。
- 复现：`cargo build -p nfs4 -p nfs4-staterender && ./target/debug/nfs4-state-render tick640`。
