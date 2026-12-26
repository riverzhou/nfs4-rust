# docs/gold_standard — 金标准双帧（入库）

用户 2026-12-26 指定：本目录的两帧是渲染 / 像素对齐的**唯一验收基准**（旧的抓内存 / Vulkan
数据只作历史参考）。规范、数值与用法见
[GOLD_STANDARD_TICK451_TICK640.md](../GOLD_STANDARD_TICK451_TICK640.md)，机器可读索引与完整
来源/抓取条件/capture 判据见 [manifest.json](manifest.json)。

| 文件 | 帧 | tick | 大小 | sha256 |
|---|---|---|---|---|
| [tick451_countdown.png](tick451_countdown.png) | A：倒计时 | 451 | 6,277,880 B | `039475fe6a9e3e669ad8d38c715e02d31957b5ae574c2931296767820f17d38f` |
| [tick640_gostart+2s.png](tick640_gostart+2s.png) | B：发车后 2 s | 640 | 6,358,970 B | `1c20f778ea1524dc0848047719b0c94545835f23d4e096105b028fe106643e76` |

两文件逐字节等于 R725 的 `r725_tick451_4k.png` / `r725_tick640_4k.png`（3840×2160，8-bit RGBA
PNG，非隔行；PNG chunk CRC 均有效）。

- **命名**：`tick<N>_<阶段>.png` — `countdown` = 发车前倒计时（started=0，start_tick=512，
  tick451 → 还剩 0.953125 s）；`gostart+2s` = started 后 2 s（tick640 → race.time 2.00 s）。
- **入库方式**：普通 git blob，不是 Git LFS（仓库没有 `.gitattributes`，也没有 LFS 指针）。
  `.gitignore` 只挡 `/build`，本目录不被挡。两张 PNG 合计 12,636,850 B。
- **RDC 已入库（用户 2026-12-26 授权）**：RenderDoc `.rdc` 内嵌原版 GPU 资源（纹理、顶点缓冲）；
  `build/recon/round725/run{451,640}/capture/same_run.rdc` 已 tracked；`manifest.json` 的
  `rdc.items` 记录路径、大小、sha256、Present event 与 actions 数。
- **R725 全套与 `gold_state/` 已入库**：overlay / grid / VB full / raw cdb dumps / summary /
  报告 / 4K PNG（`build/recon/round725/`）与 `gold_state/` 全量（JSON + 226 FSH）现在都在 git；
  `manifest.json` 的 `related_local_evidence` 仍记 sha256。
- **校验**（仓库根运行）：`python scripts/check_gold_standard.py` 核对大小、sha256、
  PNG 签名 / chunk CRC / IHDR 尺寸与格式；`python scripts/check_doc_links.py` 核对文档链接。

## 纯 Rust 复核（2026-12-26）

- 最新对比图：[gold_compare_tick451.png](../images/gold_compare_tick451.png) /
  [gold_compare_tick640.png](../images/gold_compare_tick640.png)（README 根页嵌入 tick640 发车对比）。
- 逐像素报告：[verification/tick451.compare.json](verification/tick451.compare.json) /
  [verification/tick640.compare.json](verification/tick640.compare.json)（同 [verification/README.md](verification/README.md)）。
- 结果：tick451 `changed_pixels=0`、exact_equal=true；tick640 `changed_pixels=1`（`(1517,144)`，blue 1 LSB，
  **known issue，用户确认**），8,294,399 / 8,294,400 一致。
- 复现：`nfs4-state-render tick451|tick640` + `python scripts/make_gold_compare.py`。
