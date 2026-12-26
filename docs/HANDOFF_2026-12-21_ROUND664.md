# Round 664 交接：P537/P538 numeric+raw PASS（pending 只剩 P207/P208）；present 重跑 0.00476；Stage1 handling-spec 30 字段 108B；**键盘脚本只用老 auto_race.py**

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial，阶段 5 未开始。HEAD 前 `7c924e28`。

## 0. 用户明确要求（已落文档）
- **自动进比赛只用老的、一直好用的 `tools/memory_recon/auto_race.py`**（`--pid <pid> --trigger <file>`）。
  **不要新写键盘导航/状态反馈替代脚本**（`auto_race_v2.py` 已删除，commit `e7fcb4c6`）。
  AGENTS.md 顶部、`docs/PHASE_GOALS.md` 顶部、`auto_race.py` docstring 都加了醒目提醒。
- 本轮 cloudcap 4 次 launch 都卡在自动进比赛（v2 的 bug + 游戏还在 attract/demo 时发键），用户两次手动帮进；**以后必须用老脚本**。

## 1. 计数 / 测试
- inventory **verified 5618 / partial 0**（不变）。
- 阶段 1（s1-handling + s1-captureplan）：fields **382→412**，covered **2069→2177**，unknown **1439→1331**，gaps **43→48**（Racer 246→276 fields、covered 1364→1472/2772=53.10%、unknown 1408→1300、gaps 33→38）。instance unknown 11416→10552。
- `cargo test -p nfs4-engine -p nfs4-assets -p nfs4-gfx -p nfs4-memory --lib` **367 passed**；`cargo build -p nfs4` ok；`dump_state --check` 两个 golden OK；policy/doc links OK。
- 本轮没有跑 nfs4-align（未改它）也没有 OOM。

## 2. 阶段 4（合并后 gate `build/recon/round664/lead_gate_truedefault.json`）
- **numeric PASS：P327, P328, P447, P448, P537, P538**；**raw-bit PASS：P327, P328, P448, P537, P538**；**pending：P207, P208**；raw pending：P447。ready=False / `PARTIAL_NOT_READY`。

### s4-lights（`697cc5f4`→`37aee10c`）：P537/P538 PASS
- overlay **pass 130** 建模（`draw_start_lights` → `begin_overlay_hud(2)`，`end_frame` composite；v4 render_pass 130 = B8G8R8A8 1× sample CLEAR→SHADER_READ_ONLY viewport 3840x2160，和主 pass 125 的 8×MSAA 不同）。
- P537：bg `depth_write=false` + ALPHA_BLEND=1 + preset0；8 个 lamp draw 合并成 **1 个 64v/96idx draw**（`start_light_lamp_mesh()`）。新 P537 组 2 draws/102v/34t = v4。
- P538：preset1 → overlay 表 blend index2（color SRC_ALPHA/ONE, alpha ZERO/ONE）；1 draw/6v/2t。
- **gate main key 改 boundary-stable**：`floor(v*S+0.5+1e-5)`（S400 half-integer ties；v4 NDC 0x3d666668 → 22.5000024 → 23；engine 507.0px → 22.5 → 旧 banker's 22。最近 f32 像素就是 507.0，没有更真实值）。旧 ties-to-even 保留 `canonical_round_bankers()`＋legacy 诊断字段（P537 旧 key 18/34）。
- 诚实备注：attributes x/y NDC exact 只有 54/102（P537）、3/6（P538），最大 1.19e-8（1–2 ULP 表示差）；raw-bit 含义与 P327/P328 同（z/rhw/color/uv/spec，不含 x/y）。
- `cargo test -p nfs4-engine --lib` 241 passed（+1 test）。

### s4-p207b（`4691e003`→`05fa5b03`）：P207 HUD-main 子集 gate + 撤回 "0.75s mode"
- gate 加 `HUD_MAIN_SUBSET_DRAWS={475..487,534}`（仅 draw 号 metadata），对 engine 等顶点数组 `0x986fc3…`(223d/2604v/868t) 用同一 `full_candidate_stats` → **matched 502/868，z/rhw exact 1506/1506，color 1428，uv 1476，raw 1428，numeric FAIL（coverage 项）**；P207 = `MAPPED_SUBSET_NUMERIC_FAIL`，`numeric_gate_scope=hud_main_subset`。
- **撤回 Round663 “0.75 s / 48 tick HUD mode” 说法**（反编译没有 tick/倒计时比较；是跨 run 比较的伪影：tick451 R505 run，tick464/466/559 来自另 3 个进程）。
- marker 尺寸公式：`flt_81A5D8/E0/E8/F8 = dword_853A98*(9/22/14/10)/640`；tick451 marker 7×45+1×63px → dword_853A98=2880（4:3 HUD-fit 480..3360）；其它 run 3840 → ×0.75 是 HUD 画布宽 state。
- minimap grid：`sub_4DE520` 公式 `int(W*((right−left)*0.125)/640)`（横线 /480）；只有 W=640,H=480 逐位吻合；dword_853A98 写路径 UNKNOWN。线宽 ×2 来自 `dword_9E7FAC = _THRASH_drawlinemesh@12`（driver 内，exe 侧无参数）。
- opponent list 顺序 state 仍 UNKNOWN。

### s4-markbit（无改动）：P447 raw-bit 归因（NOT_EXACT）
- 未裁剪 quad 角点 rhw 也只有 342/1446 exact；根因 = **marking 世界坐标的拟合重建**（80 个 unclipped slot7 quad 反投影 vs `row_center(q)±0.25*forward+0.025` 误差中位 34.8µm/max 80.1µm，按 row 奇偶交替）。
- 6 最大离群 + 6 color 失配是 gate pairing 歧义（S=400 桶 2v4↔2engine，签名字段打平后交叉配对）→ 换回 color 1536/1536、z 1392、rhw 346、raw 343。
- UV 55 miss = 19 clip 插值点 + 36 个 slot11 strip tiled UV。
- 加 `NFS4_HILLS_MEASURED_ROWS=1`（journal 反投影 83 行表）→ P447 raw 787/1536（说明行基点精度是主控变量，但循环、仅诊断，默认关）。
- 下一步：在 `dword_64F1A4` 的 81 个 xref 里筛**加载期写顶点缓冲/生成 lane cache** 的函数（不是每帧渲染路径）。

### s4-present2（无 commit）：主 root 重跑 4K present（report-only）
- 默认 state 4K vs `pairfinal.rdc_4k.png`：**RGB MAE 0.0047645、PSNR 56.902 dB、diff 18,866 (0.2275%)、max 106**（R663 fallback-HUD 的 3.9766/17.51%/98.4% HUD err share 作废）。
- class：HUD MAE 19.78→0.0008 (err share 3.32%)、scene 0.0069 (93.2%)、sky 0.00104 (3.48%)。
- truedefault tick451 4K vs tick451 retail PNG：MAE 1.2597（跨 state：pairfinal vs tick451）。
- 现代 v4 gate 仍 numeric PASS [P327,P328,P447,P448]、raw PASS [P327,P328,P448]、pending [P207,P208,P537,P538]。

### s4-cloudcap（`8d649dd2`，后已被 `e7fcb4c6` 删除 auto_race_v2）：未拿到 tick451 cloud grid
- 4 次 launch 都卡在自动进比赛：attempt1 用老 auto_race（open-loop、无回读）在 demo 画面上发键；attempt2 v2 等 8ADA84 死锁；attempt3/4 发键时游戏还在 attract/demo（state 全 0）→ 用户手动进。**教训：用老 auto_race.py，且不要在游戏还在 demo 时发键/要确认主菜单 ready**。
- 同 run 直接读 grid 可行：attempt4 ticks 7..425（294 snapshots）`cloud_snapshots.json`，pos sha 64103462…、uv c8c5b078…，全部 tick 逐字节不变；`0x7C85A8 == tick*0.0015f` 精确。
- **present hook 修复**：E:\NFS4 的 vulkana.dll 已是 Rust driver（e9cb02ea…, 1,125,376B），`vb+0x69208` 现在是代码不是 IAT 指针（R505 假设失效）→ 改 attach `_THRASH_flushwindow@0`（vb+0x71230）→ attempt4 presentSeq=89。
- 还缺：① 经验证的“主菜单 ready”谓词；② 新的 primary VB 定位办法（R505 的 8 条 full40 签名扫 22MB 0 命中）。
- 已有 debug overlay `NFS4_CAPTURED_CLOUD_TICK451` 仍给 P208 union 106/106（非默认）。

### s1-handling（`c681c43c`→`1052a16d`）：Racer 0x46C..0x518 30 字段 108 B
- 2 verified：`0x474 handling_spec_ptr`（48/48 = 0x66CAD8+0x464*i）、`0x4E0 engine_rpm i32`；28 inferred：0x478 `gear_rpm_ratio_0..6`、0x498 `gear_speed_per_rpm_0..6`、0x4B8 `gear_torque_scale_0..6`（sub_4FCAD0 公式，369/369）、0x4D8 speed_cubed_torque_scale（48/48）、0x4F4 local_planar_speed_signed、0x46C..0x46E replay action flags、0x46F race_finished_flag、0x470 handling_inhibit_timer 等。剩 64B → 6 gaps。
### s1-captureplan：43 gap → 4 campaigns（C664-A active-race 980B 68%；C664-B first-write-watch 256B；C664-C camera-kind sweep 12B；C664-D spec-static+aux 191B）

## 3. 下一步
- **P207**：same-run tick451 HUD 全局量（0x853A98/9C、0x7C3D68 struct、0x81A5xx、rect、0x7CB088…）得抓（新的 same-run capture 需先解决上面的自动进比赛/主菜单 ready/VB 定位）。
- **P208**：tick451 cloud grid（同 run 重抓；已有 overlay 证明 106/106）。
- **P447 raw-bit**：找真正 marking 生成器（加载期 lane cache），不是继续拟合。
- 阶段 1：48 gap（s1-handling 后）；capture plan 已备。
- present 报告已按当前引擎重跑（0.00476）。
- 清理 `build/tmp/wt_round664_*` 与 target。
