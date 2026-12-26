# Round 723 交接（新 goal 发车帧 100% 一致）：**AA=0 (1×) fresh 同 run 抓取成功 → AA 不能解决 2 px（1× 下同值仍在），1× 反而 13 px（多 11 个云行 Δ1）→ 8× 仍最好**

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-26。BASE 前 `bfbd3a3e`。commit `648c06f7`→`d35089b5`（lib.rs + sky.rs +79/−1：debug env NFS4_MSAA、NFS4_CAPTURED_CLOUD_GRID_FILE、NFS4_CAPTURED_CLOUD_V_BITS）。

## 1. R723 s4-aacap723
- 一次受控 launch（AA=0/1×：copy `vulkan.ini` 只改 `AntiAliasing 8→0`，offset 647）；E:\NFS4 源树 sha 14da079f 前后不变；fresh copy `target/tmp/retail723aacap`。
- RDC frame5853，549 actions，present 1245，cloud draw ev27（312v, fv93, stride40）；**全 VB sha f42bdfec… 逐字节 == primary_seq4252_tick454.bin**；exact-lattice 判 **hook tick 452 state**（scroll_v 0x3f2d9196）：250/312、颜色 250/250；449/451/454 0/312。RDC 86 个 texture msSamp 全=1；engine 日志 MSAA=1x level=0 requested=1x。
- 新 4K oracle = RDC PresentedImage ResourceId 4769 → `r723_oracle_4k.png`（sha 5bba8a01…，5,207,908 B）。
- **4K 同 AA 对比：all 13 / 非云 1 / max 1 / MAE 6.43e-07**。那 2 个 FS codegen px **(1787,176) 45,47,70 vs 69； (1641,305) 39,41,67 vs 68** —— 1× 下仍在，值逐位同 8×。新增 11 个 240–720 云行 Δ1 px（1× 才出现）。同 state engine 8× vs AA0 oracle：all 86,289 / MAE 0.0736（AA 影响大，不可混比）。
- **判定：AA 不是这 2 px 的成因**（1×/8× 同样差、同值）；1× 反而更差（13）。未试 2×/4×（需各自 launch）。**AA=8 仍最好 → 保持 8×**。
- 改动：lib.rs `NFS4_MSAA`（同 vulkan.ini AntiAliasing 值 0/1/2/≥3→1/2/4/8×；unset→8 默认不变）；sky.rs+lib.rs `NFS4_CAPTURED_CLOUD_GRID_FILE`（4056B = pos 2028 + uv/color 2028）+ `NFS4_CAPTURED_CLOUD_V_BITS` → 走既有 cloud_layer_draws_with_grid；默认路径不变。tests sky::tests 17 passed。
- 工件 build/recon/round723/：capture/same_run.rdc、hook_tick_state_*.json、hud_buffers/primary_seq4252_tick454.bin、r723_oracle_4k.png、r723_overlay_tick452.json、r723_grid_tick452.bin、r723_tick452_4k.png、r723_stats.json、脚本。

## 2. 新 goal 状态
- run8 同 run 4K oracle（R722）：all 2 px（含云已对齐）。
- AA=0 oracle（R723）：all 13 px（2 FS codegen + 11 云行 Δ1）。
- 2 px 与 AA 无关 → 用户"应该是抗锯齿问题"假设被实测否定。
- WinDbg 精准抓帧方案：s4-windbg-plan 在跑（写报告 build/recon/round723/windbg_plan?）。

## 3. 下一步
- WinDbg 定案 → 精准抓帧（如仍需要）。
- 2 px 彻底解决的方向：仍待定（FMix SASS codegen）。用户允许「调整两边显示设计」——可考虑改变两边某个显示/算法设计以消除 2 px。
- 清理 build/tmp/wt_g723_aacap、wt_g723_windbgplan。
