# Round 722 交接（新 goal 发车帧终极一致 第 1 轮）：**run8 同 run 4K oracle 拿到（RDC PresentedImage）→ 引擎 4K 全帧只差 2 px（含云）**；订正：run8 RDC = seq3722 tick453（不是 tick451）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-26。BASE 前 `23e4480b`。commit `6ad90c8b`→`d3affa58`（sky.rs +12/−1：debug env NFS4_CAPTURED_CLOUD_RUN8_V_BITS）。

## 1. R722 结果（s4-samecapture722）
- **A) 当前 HEAD 重跑 run8 gate**（run8 vb + run8 meta + round672 run8_overlay_full + GRID_RUN8）：**numeric PASS 8/8、pending []**；raw PASS 7、**raw pending [P208]**（rhw 317/318，abs max 2.328e-10；z/color/uv 318/318）。与 R672 相同，R696–R720 未改它。
- **run8 也有 4K oracle（新提取）**：qrenderdoc `--ui-python` 从 run8 `same_run.rdc` final Present (event 1245) PresentedImage **ResourceId::4753** 保存 → `r722_run8_4k.png`（5,235,912 B, sha 735f8af9…）。
- **重要订正**：run8 RDC 的整个 v4 VB（ResourceId::112, 1,223,160 B, sha c453a577…）**逐字节 == primary_seq3722_tick453.bin**（不是 gate 用的 seq3720_tick451，cloud records 0/312 同）。→ **RDC frame4969 对应 seq3722 tick453**；R505 同构（RDC v bits == seq404_tick453 min v）。**F12 后真正被捕获的是稍后 present (label 453)，不是紧邻 451。**
- 用 run8 tick453 state（racers←fullSnapshots[453] seq3722 pos/raw_ad4、camera presentLog[3722]、captured_tick 453）+ run8 grid + RDC v 偏移（min v 0x3f2d9196，新 debug env `NFS4_CAPTURED_CLOUD_RUN8_V_BITS`）→ 3840×2160 引擎 4K vs run8 4K oracle：**all 2 / 非云 1 / max 1 / MAE 8.037551424422418e-08**；两 px 正是 R720 的 FS codegen px **(1787,176) 与 (1641,305)**。与 R505 canonical B（R719/R720：非云 1、all 2、max 1、同 MAE）**同数**。→ **同 run state（含云 grid）下全帧只差 2 px（含云！）**。
- 新 debug env NFS4_CAPTURED_CLOUD_RUN8_V_BITS（缺省回退 RUN8_CLOUD_UV_V_OFFSET）；加 env rebuild 后 gate 仍 numeric 8/8、pending []、raw pending [P208]。
- **B) fresh 抓取：只计划（0 launch）**。读 `capture_same_run_v6d.py`、`round666/s4_locator/capture_globals_retail.py`。确认：4K PNG = same_run.rdc 的 qrenderdoc replay TextureSave(PresentedImage)；R505 present hook = IAT vb+0x69208、run8 = export _THRASH_flushwindow@0；primary = *(u32*)(vb+0x1095AF8)。
- 计划 §4：fresh copy（NoMovies=1、retail vulkana.dll、vulkan.ini AA=8 不动）→ 一次受控 launch + `renderdoccmd capture` → late Frida → `0x456C00` onEnter 每 tick 一次 state 窗口（grid 0x7C8B68/0x7C9354 各 2028B、scroll 0x7C85A4/A8、step、params、RNG 24B@0x5C3A68、racers raw_ad4、camera raw 0x190、view 0x120）→ F12 → **保存 F12 后连续多个 present 的 buffer+state**（不要假设下一个 present 是捕获帧）→ qrenderdoc 取 RDC 全 VB 逐字节反查匹配 primary → 312v exact-lattice 对 scroll_v 校验 → 匹配 state 造 overlay 跑 4K 对比。坑：F12→捕获延迟、tick label 可跳、v_min 不可判、qrenderdoc 不可并发、limit 地址 0x853B60 vs 0x853B68 待核。
- 工件 build/recon/round722/：r722_run8_4k.png、r722_run8_tick453_4k.png（sha 56a0c97d…）、run8_overlay_tick453.json、r722_run8_rdc_vb_full.bin、r722_run8_4k_stats.json、r722_run8_gate.json、脚本。

## 2. 下一步（新 goal）
- fresh 同 run capture（AA=8 先，或按用户授权试 AA=1：`drivers/vulkan/vulkan.ini [Display] AntiAliasing=0/1/2`（0→1×? 按 R721：0/1/2/≥3→1/2/4/8×））+ 同 tick state → 新 oracle。
- AA 调整 experiment：如 AA=0 (1×) 能否让那 2 个 FS-codegen px 消失/让边界舍入一致。
- 文档 sync。
- 清理 build/tmp/wt_g722_samecap。
