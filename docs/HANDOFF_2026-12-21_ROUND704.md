# Round 704 交接（goal tick451 收尾）：**UNORM 展开 round→bit replication（FSH / livery / journal 快照 / 车牌 atlas）→ 非云 diff px 52,474→12,466；MAE 0.717470→0.715689**；剩 12,466 归因 = 天空绘制（云带）尾巴

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。BASE 前 `d51a66e9`。

## 1. R704 s4-diff1（`1a7ed03a`→`10a75299`，+219/−22）
- 根因（4 步，非参数扫描）：R327 曾把 5-bit UNORM 展开写成 `round(q*255/31)`，依据是 journal GPU shadow PNG（那是 round 解码快照）；同 run RDC 里 GPU 真采样的纹素是 **bit replication `(q<<3)|(q>>2)`**（差只在 q=3,7,24,28，经 filter/blend 扩散全屏）。
  1. `fsh.rs::expand5` round → replication：非云 52,474→22,393（FLG1 RDC image 1036 与 replication 1024/1024 texel 全等）。
  2. `retail_car_tint.rs::expand5`（HSV→ARGB1555 livery 输出）→ replication：→14,608。
  3. 新增 `journal_snapshot_replication_fix`：journal 快照 PNG 上传前 inverse-round → replication（按值域自动判 5/6-bit）：→12,734（0–240 band 1,979→105）。
  4. 同逆变换用于 slot-216 车牌 atlas（R/B 5-bit、G 6-bit）：→12,466（960–1200 620→352）；对 RDC image 7259 mip0 16,384/16,384 texel 全等。
- **数字**：4K MAE **0.715688770**、PSNR 38.540123、全帧 diff 732,217、>16 115,460（全云带）；**非云 diff px 12,466**（1→10,984、2→918、3→303、4→253、5→3、6→5，max 6）；band 720–960 11,834/mean 0.0090744、960–1200 352、1200–1440 36、1440–1680 61、1680–1920 45、1920–2160 33、0–240 105。
- **剩余 12,466 归因**：12,456/12,466 被 sky-gradient quad（1×1）几何覆盖；11,916 被 cloud-texture quad（64² 或 P208 92cde 64²）覆盖；非天空仅 10 px（P207）；top owner d93 7,483 / d94 1,918 / d882 1,690（32² additive glow，下为天空）。= 已接受的 240–720 云带同一套天空绘制的尾巴；本轮没再拆出 "per-run 云 vs sky gradient 近似"。已排除 fog（NFS4_NO_FOG 下仅 2,658 变化）。
- **lead 修 test（`8c588004`）**：cherry-pick 后 `journal_runtime_slots_round320_if_assets_present` 在 main 失败（artifacts 存在）；已对该 test 的 journal 期望应用 `journal_snapshot_replication_fix` → engine **278 passed**、assets 45+1 ignored。**注意 agent 的 "278 passed" 是在 worktree（无 build/recon journal）trivially pass；main 需此修。**
- gate 7/7 numeric+raw PASS 不变、pending [P208]。

## 2. 下一步
- 12,466 px 中 10 px 非天空 → 归因（P207）；其余逐项确认是否纯云（或 sky gradient 数值/混合 rounding）。
- 之后：非云 0 差异收尾文档 + goal 收尾。
- 清理 `build/tmp/wt_g704_diff1`。
