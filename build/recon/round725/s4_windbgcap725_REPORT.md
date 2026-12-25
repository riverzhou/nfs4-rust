# Round 725 — s4-windbgcap725：60fps copy + 第三人称 → tick451（帧 A）与 tick640（帧 B）同帧捕获双成功

日期 2026-12-26。base **114cc7d3**；worktree `build/tmp/wt_g725_windbgcap`（branch `g725-s4-windbgcap`，base 114cc7d3；**无 tracked 改动 → 无 commit**）。
`E:\NFS4` 全程只读（每次 prepare 的 source_before/after tree sha 都是 `0c2b590e9a80a1…`，source_unchanged=True）；未动 `nfs4-align`；未跑 workspace test；没有用参考图调参。
本轮实际 **3 次启动游戏**：run451 成功（1 次）、run640 第 1 次在 tick 471 被脚本的旧硬编码 `>470` 守卫误杀（0 捕获）、run640 重试成功（1 次）；另有 2 次脚本在 `log()` 处立刻 AttributeError（**没有启动游戏**）。

---

## 0. TL;DR（两帧都拿到了，硬判据都成立）

| 项 | 帧 A = tick **451** | 帧 B = tick **640** |
|---|---|---|
| 状态（`0x51BD7A` 断点、整进程冻结、`.writemem`） | `tick=451`, `start=512`, `limit60=0`, `limit68=224`, `started(0x853B58)=0` | `tick=640`, `start=512`, `limit60=0`, `limit68=318`, `started=1` |
| cloud `scroll_v` bits (`0x7C85A8`) | **`0x3f2d2f48`**（与 R723 tick451 期望相同） | **`0x3f75c2de`** |
| `scroll_u` / `step_v` | `0x340d6ed5` / `0x3ac49ba6` | `0x3448b3fd` / `0x3ac49ba6` |
| **camera kind**（`bpt*_camera_raw_190.bin` 首 dword） | **3 = Heli Cam → 外部第三人称** | **3 = Heli Cam → 外部第三人称** |
| camera pos（kind3）/ 到 racer0 距离 | (-84.884,10.431,67.914) / **5.377 m** | (-84.640,10.394,67.738) / **5.387 m** |
| RDC | `run451/capture/same_run.rdc` 3,864,101 B sha `ae7d47f8…` | `run640/capture/same_run.rdc` 3,605,828 B sha `a21a268c…` |
| RDC 内 Present / actions | 唯一 Present ev **1277**；actions 561 | 唯一 Present ev **1262**；actions 556 |
| **RDC full VB (1,223,160 B) == flush primary** | sha **`23a067b7…`** == **`wf_002_primary.bin`**（唯一命中） | sha **`fb0f07e9…`** == **`wf_002_primary.bin`**（唯一命中） |
| cloud draw | ev **27**，**306** indices（vertexOffset 93，stride 40，pipeline 208，VB `ResourceId::106`，4,000,000 B buffer） | ev **27**，**312** indices（同上，93 / 40 / 208 / 106） |
| **exact-lattice**（state scroll_v） | **241 / 306**（颜色 241/241，46 cells；min(v) bits 在 draw 范围内 **== scroll** `0x3f2d2f48`） | **250 / 312**（颜色 250/250，47 cells）**== 历史硬判据 250/312** |
| 4K PresentedImage PNG | `r725_t451_present_ResourceId_4910.png`（6,277,880 B）sha `039475fe…` | `r725_t640_present_ResourceId_4909.png`（6,358,970 B）sha `1c20f778…` |
| 画面（4K 实看） | LAP 1/2，**TIME 0:00.00**，POSITION 8/8，红灯倒计时，**白色本车从后上方入镜（第三人称）** | LAP 1/2，**TIME 0:02.00**，POSITION 8/8，**同一第三人称机位**，车列已散开（“已发车 2s”） |
| overlay / grid（新，沿用 v6d schema） | `r725_overlay_tick451.json` / `r725_grid_tick451.bin` | `r725_overlay_tick640.json` / `r725_grid_tick640.bin` |

**结论**：
1. tick451 与 tick640 都是**同一帧链**：`cdb state (整进程冻结)` ↔ `wf_002_primary.bin` ↔ `RDC VB` ↔ `RDC PresentedImage (4K PNG)`。两个 run 的 `RDC full VB` 都与该 run 的 flush primary **逐字节相等**。
2. **相机是第三人称**：kind 3（Heli Cam，外部追车机位）；camera 比 racer0 高/后约 5.38 m；4K 画面里完整看得到本车车尾。`config.dat` 的 `camera1=5`（0x94）→ 映射 kinds `[3,6,2,1]`、last kind `[3,3]` 是对的。
3. 60fps 已按要求设在 **copy 的 `vulkan.ini`：`UncappedFPS 1→0`**（FPSLimit=0、AntiAliasing=8 未动）；两个成功 run 的严格主菜单谓词都成立（dialog=0）。

**唯一与历史口径的差异（要告诉 lead）**：tick451 的云 draw 在这一帧只有 **306** 个 index（312→306，少 6 个 = 少一个云格），所以 **exact-lattice 是 241/306（79%）而不是 250/312**（若硬按 312 窗口去数也是 241，因为 306..311 这 6 条是残留/0）。tick640 的云 draw 是 312，**250/312 逐字吻合**。分析见 §4。

---

## 1. 本轮的 copy / 60fps 设置（全部在 copy 内改）

`build/recon/round725/s4_windbg_cap725_prepare.py`（新，来自 R724 prepare，改：目的地 `target/tmp/retail725windbg`、`UncappedFPS 1→0`、config 相机字段记录、允许 `--resume`）：

- **source = 当前 `E:\NFS4`，含当前 SAVEDATA**：tree sha `0c2b590e9a80a12256a3c44248b732e4c80490686217c54fa4a1d60637f32e2f`（1304 files, 526,134,099 B）。source_before==source_after，**E 未动**。
- fresh copy：robocopy 全量，`copy_matches_source_before_edits=True`。
- copy-only 修改：
  1. `nfs4.ini`：`NoMovies 0→1`
  2. `drivers/vulkan/vulkana.dll` ← `vulkana.dll.retail.bak`（sha `9c5afe8f…`，retail 632,320 B）
  3. **`drivers/vulkan/vulkan.ini`：`UncappedFPS = 1 → 0`**（用户指示统一 60 帧）；`FPSLimit = 0` 保留、`AntiAliasing = 8` 保留、其余不动（文件里有行内 `//` 注释，备份原值）。
- `SAVEDATA/config.dat` **未改**（= 当前 E 的 `cd6b999f7a798b0c…`）：slots `[5,3,1,2]`、last kinds `[3,3]`、mapped kinds `0xAC..0xB8=[3,6,2,1]` → 期望相机 kind 3（Heli）。
- 两次 prepare 的记录：`prepare_copy_run451.json`（run A copy）与 `prepare_copy_run640b.json`（run640 重试前重新 fresh copy）。run640 第 1 次失败后、以及 run A 之后都**删掉旧 copy 重新 robocopy**（因为游戏退出时会改写 copy 的 config.dat）。
- 每次 launch 前 `tasklist` 确认无 `nfs4.exe` / `cdb` / `renderdoccmd` / `qrenderdoc`。

---

## 2. 帧 A = tick451（run451）

### 2.1 时间线（`run451_console.log`，相对 launch 的秒）

```
0.160 preflight OK
0.162 launching renderdoccmd capture -d target/tmp/retail725windbg
0.387 pid 22424
5.497 MENU_READY(relaxed) after 5.11s tick=0 dialog=0 slot=0     (strict_ok=True, strict_seen=True)
5.705 cdb attached; initial prompt len 9419
7.962 auto_race started pid 14140                                (OLD tools/memory_recon/auto_race.py)
32.706 DebugBreak at tick_before=447 tick_at_break=447
32.731 bp set:   bp 0x51bd7a ".if (dwo(0x853b5c) == 0n451) { $$>a<tick_state.cdb; .echo BPT451_STOPPED } .else { gc }"
32.767 BPT451 STATE SAVED
32.767 state: tick_file=451 start=512 started=0 scroll_v_bits=0x3f2d2f48 camera_kind=3 (target tick=451)
32.767 bc * ; bp 0x<(vulkana base)+0x1EE00> "$$>a<window_flush_dispatch.cdb" ; r @$t10 = 0
32.795 F12 down + g
32.847 RenderDoc log: Starting capture at +53 ms after F12   -> F12 up
33.952 new rdc: ...\nfs4_2026.12.26_04.02_frame1595.rdc
33.957 copied rdc -> run451\capture\same_run.rdc 3864101 ae7d47f8…
33.986 cdb rc 0 / cleanup done / EXIT 0
```
（`tick_before=447` 是 ARM_TICK = TARGET-4；在 447→451 的 4 个 false-hit 里条件断点工作正常。`tick_file=451` 是写盘的 globals@0xDC，不是标签。）

### 2.2 状态文件（`run451/windbg/win/bpt451_*`，全部来自断点冻结时的 `.writemem`）

- globals 256 B sha 前 16 `8595f428b06c99f9`：**tick 451** / limit60 0 / **start 512** / limit68 224 / **started 0** / W,H 3840,2160。
- cloud_params 96 B sha `ed13b7c79e304f5a`：**scroll_v bits `0x3f2d2f48`**、scroll_u `0x340d6ed5`、step_v `0x3ac49ba6`。
- grid：pos sha `fed617525f50eaed…`、uvcolor sha `204ade308a6eceba…`（2028 B each；本轮新随机 grid，不能复用 R723/R724 grid）。
- camera_raw_190 400 B sha `753912b8e0606da1…`：**kind=3**（Heli），pos `(-84.884239, 10.430895, 67.914383)`；racer0 pos `(-80.883934, 8.301920, 65.019348)`，距离 **5.3774 m**。
- 其它：racer0_raw_ad4 2772 B `17cbfbde…`、hud_7C3D80 `49a64967…`、hud_7C4B00 `be34cba7…`、view_context `e7b32184…`、rng `b7f650f5…`、weather `7c3c8e03…`。
- **相机结论：kind 3 ∈ {3,4,5,6} → 第三人称（外部机位）**，不是 Bumper kind2。

### 2.3 RDC（qrenderdoc 1.47 replay；`run451/analysis/r725_t451_rdc_inspect.log`）

- `same_run.rdc` 3,864,101 B sha `ae7d47f89502edf658204fc13c72a44ace383ba62820b372680c4d451ed62f87`；actions 561，last_event 1277；**唯一 Present = 1277**。
- 3840×2160 textures（88 textures 中 6 张）：4910/4911/4912 SwapBuffer 三张（其中 4910 有画面，见下）、4935 ColorTarget、4939 Depth、4968 ColorTarget|ShaderRead。
- **cloud draw = ev 27：`numIndices 306`，`vertexOffset 93`，stride 40，pipeline `ResourceId::208`，VB `ResourceId::106`（buffer 4,000,000 B，`GetBufferData(106,0,1223160)` 拿到 1,223,160 B，sha `23a067b7…`）**；`ActionFlags.Instanced|Drawcall`。
  - 与 R724 tick1105 的 bumper 帧（312v）不同：**这一帧的云 draw 是 306**。后续 draw 从 offset **399** 开始（R724 是 405），即少了 6 个顶点（1 个云格）。这与第三人称机位不同（视锥内云格数不同）是一致的；**记录事实，不调参**。
- RDC full VB sha **`23a067b7293a2f2f88ecfdef034c4caace18603d48fe9d02fb6d65e06eb1fa76`**，**逐字节 == `wf_002_primary.bin`**（run451 的 65 个 `wf_*_primary.bin` 中唯一 sha 相等）。
- cloud slice 306 records sha `4cb86906…`（`r725_t451_rdc_vb_drawslice.bin`, 12,240 B）。
- 4K：`r725_t451_present_ResourceId_4910.png` 6,277,880 B sha `039475fe…`（Present ev 1277 时保存的 3840×2160 图像；画面：LAP 1/2, **TIME 0:00.00**, POSITION 8/8, 红灯亮/1 绿，白车后视，第三人称）。同批 4911/4912/4935/4939/4968 是空/中间 target。

### 2.4 A 的 exact-lattice（**241/306**）

对 RDC VB 的 draw 范围 = records `[93, 93+306)`（40 B/record，u@+32, v@+36），S = state.scroll_v f32 (`0x3f2d2f48` = 0.67650270)：

- 满足 `|u-round(u)|<1e-6 && |v-S-round(v-S)|<1e-6` 的 record = **241 / 306**（79%）
- 这些 241 条的颜色与同 run grid uvcolor 的颜色一致 **241/241**，覆盖 **46 cells**
- **draw 范围内 min(v) bits == `0x3f2d2f48` == scroll_v**（精确相等）
- 若按历史的 312 条窗口 (`[93,93+312)`) 数，仍是 **241**（306..311 是全 0 的旧数据）
- 对照：state scroll 以外无其它 state（本轮只有 1 个 state）；wf_001 的内容（tick451 globals、同 scroll）**不**等 RDC VB，RDC VB == wf_002。

**为什么不是 250/312**：250 是 R723/R724 的 **bumper 机位**云 draw=312 时的数；本轮 A 是第三人称，视锥内是 306 个云顶点（少 1 格），分母就小 6；比率 241/306 = 78.8% 与 250/312 = 80.1% 同量级。`exact-lattice` 的判定意义（很多顶点落在整数格点、颜色对、min(v)==scroll）全部成立，只是分母变了。**这不是判据失败，是判据的数值依赖相机/云格可见数，硬写 250/312 对第三人称帧不适用。** 帧 B 的 312 正好给出 250/312。

---

## 3. 帧 B = tick640（run640；重新 fresh copy 后的单独 run）

### 3.1 时间线（`run640_console.log`）

```
0.165 preflight OK
0.167 launching renderdoccmd capture -d target/tmp/retail725windbg
0.432 pid 16852
5.275 MENU_READY(relaxed) after 4.84s tick=0 dialog=0 slot=9     (strict_ok=True, strict_seen=True)
5.487 cdb attached
7.745 auto_race started pid 8704
35.422 DebugBreak at tick_before=636 tick_at_break=636
35.450 bp set: bp 0x51bd7a ".if (dwo(0x853b5c) == 0n640) { $$>a<tick_state.cdb; .echo BPT640_STOPPED } .else { gc }"
35.489 BPT640 STATE SAVED
35.489 state: tick_file=640 start=512 started=1 scroll_v_bits=0x3f75c2de camera_kind=3 (target tick=640)
35.489 bc * ; bp (vulkana+0x1EE00) flush dispatcher ; r @$t10 = 0
35.518 F12 down + g
35.571 RenderDoc log: Starting capture at +53 ms after F12   -> F12 up
36.125 new rdc: ...\nfs4_2026.12.26_04.05_frame1771.rdc
36.129 copied rdc -> run640\capture\same_run.rdc 3605828 a21a268c…
36.163 cdb rc 0 / cleanup done / EXIT 0
```

### 3.2 状态（`run640/windbg/win/bpt640_*`）

- globals 256 B `caaaa0faa77de98d…`：**tick 640 / start 512 / limit60 0 / limit68 318 / started(0x853B58)=1** → 倒计时归零、**race.time=(640-512)/64=2.00 s**。
- cloud_params `c8e565682e48e204…`：**scroll_v bits `0x3f75c2de`**、scroll_u `0x3448b3fd`、step_v `0x3ac49ba6`。
- grid：pos `8cd7fe0828837063…`、uvcolor `688d5a43cfff80af…`（新 run 新随机 grid）。
- camera_raw_190 `54e4713348b942aa…`：**kind=3**（Heli），pos `(-84.639893, 10.393650, 67.737816)`；racer0 `(-80.631310, 8.263329, 64.836731)` → 5.387 m。
- racer0 raw `e7e59d835744c3df…`（tick451 的 racer0 `17cbfbde…` 不同：车已动），view_context `19dcabb8…`，rng `38de22a9…`，hud 同 A 的 sha（`49a64967…` / `be34cba7…`）。

### 3.3 RDC（`run640/analysis/r725_t640_rdc_inspect.log`）

- `same_run.rdc` 3,605,828 B sha `a21a268c1a86f262a815eb0593fa522371aab6231ff90ca687e34d11d2429a74`；actions 556，last_event 1262；**唯一 Present ev 1262**。
- **cloud draw ev 27：`numIndices 312`，vertexOffset 93，stride 40，pipeline 208，VB `ResourceId::106`**；slice `r725_t640_rdc_p208_vb_at93.bin` 12,480 B sha `c8bd77a6…`。
- **RDC full VB sha `fb0f07e9067c401d1aa286fd3326f957f2ded1ac591bb490996a776a84187896` == `wf_002_primary.bin`（唯一命中）**（32 个 wf primary）。
- 4K：`r725_t640_present_ResourceId_4909.png` 6,358,970 B sha `1c20f778…`（Present ev 1262）。画面：LAP 1/2、**TIME 0:02.00**、POSITION 8/8、gear 1、0 mph、**白色本车后视第三人称**、前方车列散开。

### 3.4 B 的 exact-lattice（**250/312 == 历史硬判据**）

- 312 records 里 lattice 命中 **250 / 312**；颜色匹配 **250/250**，**47 cells**。
- draw 范围 min(v) bits = `0x3f75c2dc`（比 scroll `0x3f75c2de` 少 2 ULP：这 3 条是**非 lattice** 的记录；lattice 的 k=0 记录 bits 是 `0x3f75c2dd`/`0x3f75c2de`）。**不**把 min(v)==scroll 当唯一判据（R723 也提醒过）——判据是 250/312。

---

## 4. 硬判据汇总 / 与历史口径的差异

| 判据 | 帧 A tick451 | 帧 B tick640 |
|---|---|---|
| state 的 tick（globals@0xDC）== 目标 | **451** ✓ | **640** ✓ |
| RDC full VB (1,223,160 B) == 该 run `wf_*_primary.bin` 逐字节 | ✓ `wf_002`，sha `23a067b7…` | ✓ `wf_002`，sha `fb0f07e9…` |
| cloud draw 的 state scroll_v exact-lattice | **241/306**（非 250/312，见 §2.4） | **250/312** ✓（逐字等于历史判据） |
| lattice 颜色 == 同 run grid | 241/241（46 cells） | 250/250（47 cells） |
| min(v)（draw 内）== scroll | ✓ 精确 `0x3f2d2f48` | 差 2 ULP `0x3f75c2dc`（非 lattice 记录） |
| camera kind ∈ {3,4,5,6} | ✓ 3 (Heli) | ✓ 3 (Heli) |

**wf 的现象与 R724 一致**：`wf_001` 落盘时 globals tick==state（451/640）且 scroll_v==state scroll；**RDC VB 等于 `wf_002`**（wf_002 落盘时 globals tick 已经是 454/644、scroll 已是 0x3f2e5632/0x3f774c16 —— flush 时全局已领先正在画的 buffer）。所以「用 flush 时刻的 tick 当帧号」是错的；我们是按 VB 逐字节相等反查的。

**关于 A 的 306**：这个 run 的 tick451 云 draw 是 306（R724 tick1105/R723 tick451 的 312）。同一 run 的 `grid` 有 169 格，视锥只画 306 个 index = 少 1 格。**不排除**是第三人称机位（更高/更后）导致 culling 不同，也**未**去反编译验证 culling；只记录数值事实。建议 lead 在写金标准时对 A 用 **241/306** 口径（或写「≥240 lattice records, draw 内 min(v)==scroll」）。

---

## 5. 相机（第三人称）— 已确认，并澄清 R724 的 UNKNOWN

- **本 run tick451 state `camera_raw_190` 首 dword = 3（Heli Cam）**；kind 3..6 都是外部机位（camplan §1.2）。4K 图也实看得到整辆本车尾部 → 第三人称。
- 正确性依据：`SAVEDATA/config.dat` 的 slots `0x94..= [5,3,1,2]`（用户把 camera1 设 5=Heli）→ 映射 `0xAC..0xB8=[3,6,2,1]`；last kind `0xA4/0xA8=[3,3]`。本轮 fresh copy 直接带这份 config，**没有被覆盖**。
- **澄清 R724 camplan 的疑点**：「config camera1=5 但 attempt2 tick1105 还是 kind2」的原因是 **attempt2 用的是老 SAVEDATA**：attempt2_prepare_copy.json 的 source tree sha = `14da079f…`（pristine，03:43，早于用户 03:46 的游玩），其 config 是老的 `[1,3,5,2]` → kinds `[2,6,3,1]`、last kind `[2,1]` → Bumper kind2 完全符合 config。**不是 config 不生效**。attempt3 才是新 config，但它没到 race（menu gate 没过）。
- 相机 pos/basis（overlay `tick451_camera`）：pos `(-84.884,10.431,67.914)`，forward `(0.8003,-0.1551,-0.5792)`，up `(0.1257,0.9879,-0.0909)`，right `(-0.5863,0,0.8101)`（A）。`ptr` 本轮 cdb 没写盘；`ptr=0x65b350` 是**推断**（`&unk_65A9F0+800*3+400*0`，dword_660DF0[2*3+0]），已在 overlay 里标 `ptr_note` INFERRED。

---

## 6. 菜单门 / 60fps 的实情

- **两个成功 run 的严格 `menu_ready_launcher.main_menu_ready` 谓词都为 True**（`menu_ready_gate.json` 里 `strict_ok: true, strict_seen: true`；`dialog_726C20=0`，title=None）。即：用当前 `E:\NFS4` 的 SAVEDATA 做 fresh copy、并把 `UncappedFPS=0` 之后，**R724 attempt3 的 `dialog_726C20=1` 没再出现**。
- 因为上一轮失败在 dialog 上，本轮脚本先把门放宽成「严格谓词 **去掉 dialog/title** 两项」并通过它返回（`wait_for_menu_relaxed`），同时仍然记录严格值；实际两个 run 都是严格值也 True（见 gate JSON）。
- 尝试解释 attempt3：那只 run 是 `UncappedFPS=1`（不限帧）。**假设**：不锁帧时主菜单前几帧的 dialog 字段/动画相位不同（或采样撞上过渡）。本轮没有做 A/B 证明，只记录「60fps 的两个 fresh copy run 严格门都过」。
- 60fps 下：launch→menu 约 4.8–5.1 s（`MENU_READY` 的 wait_s）；auto_race 从 7.7–8.0 s 开始；到 tick447/636 约 32–35 s。与 plan 的 warning（会慢一些）一致，全部在超时内（gate 超时 200 s、tick wait 150 s）。

---

## 7. 失败/修复记录（诚实）

1. **`log()` 的 lazy-LOG bug**：R724 给的 `s4_windbg_cap724_capture.py` 的 `log()` 还在用 `LOG.write(...)`，而 `LOG` 是 `_log_handle()` 才创建的 `None` → R725 第 1、2 次调用在 `preflight OK; ...` 那一行就 `AttributeError: 'NoneType' object has no attribute 'write'`。**这两次没有启动游戏**（在 launch 之前）。已把 R725 脚本的 `log()` 改为 `_log_handle().write(...)` 并 py_compile 通过；R724 的原文件仍保留该 bug（未去改 R724 目录的东西——下一轮如复用它要先修这一行）。
2. **tick640 第 1 次 launch 被旧守卫误杀**：R724 脚本 wait-loop 里有一句硬编码 `if tick > 470: raise "tick ran past target before arming"`（只对 TARGET=451 成立）。TARGET=640 时 tick 到 471 就抛错 `RuntimeError: tick ran past target before arming: 471`（相对时间 32.725 s），cleanup 正常，**没有 state、没有 RDC**。已改为 `if tick > TARGET_TICK: raise`。之后**重新 fresh copy**（删除后重 robocopy）再 launch → 成功。
3. 没去改 "三段式" 的旧脚本；R725 的 capture 是 R724 文本变换生成（`_mk_capture725.py`），然后手工修了上面两处。

---

## 8. 产物（全部在 `build/recon/round725/`，`/build` 被 ignore）

| 文件 | 内容 |
|---|---|
| `s4_windbg_cap725_prepare.py` | fresh copy + 60fps（UncappedFPS 0）+（可选 `--camera-all-exterior`，**本轮未用**）+ manifest/config 记录 |
| `s4_windbg_cap725_capture.py` | 主 controller：`--tick 451` / `--tick 640`；`0n` 条件 bp、state、bc*、flush window dispatcher、F12 hold、RDC；`wait_for_menu_relaxed` |
| `s4_windbg_cap725_analyze.py` | 数值判定（VB↔primary 逐字节、lattice、颜色、min v）→ `run<t>/analysis/r725_analysis_tick<t>.json` |
| `s4_windbg_cap725_rdc_inspect_t451.py` / `_t640.py` | qrenderdoc replay：Present/ cloud draw / full VB / 4K PNG |
| `s4_windbg_cap725_rdc_findcloud_t451.py` | 找 tick451 的 cloud draw（发现 306v → 驱动 dumpvb） |
| `s4_windbg_cap725_rdc_dumpvb_t451.py` | 取 ev27 的 VB（1,223,160 B）+ 306-record slice |
| `s4_windbg_cap725_overlay.py` | cdb state → overlay JSON + grid（`r725_overlay_tick451.json`, `r725_grid_tick451.bin`, 640 同理） |
| `r725_same_frame_summary.json` | 两帧关键数值/sha 一览 |
| `prepare_copy_run451.json`, `prepare_copy_run640b.json` | 两次 prepare 的 manifest/config 记录（source sha 0c2b590e、UncappedFPS 0、AA 8、config cd6b999f、相机 [5,3,1,2]） |
| `run451_console.log`, `run640_console.log` | 两次成功 run 的 stdout（时间线见 §2.1/§3.1） |
| `run451/`, `run640/` | `capture/`（same_run.rdc, RenderDoc_app.log, monitor_ticks…）、`windbg/win/`（state bpt451_*/bpt640_* + wf_*_primary.bin 65/32 个）、`analysis/`（VB, PNG, log, analysis json） |
| **4K 帧 A** | `run451/analysis/r725_t451_present_ResourceId_4910.png`（6,277,880 B, sha `039475fe…`）；顶层副本 `r725_tick451_4k.png` |
| **4K 帧 B** | `run640/analysis/r725_t640_present_ResourceId_4909.png`（6,358,970 B, sha `1c20f778…`）；顶层副本 `r725_tick640_4k.png` |
| 顶层 VB 副本 | `r725_t451_rdc_vb_full.bin` / `r725_t640_rdc_vb_full.bin`（各 1,223,160 B，sha 同 §0） |
| RDC A / B | `run451/capture/same_run.rdc` sha `ae7d47f8…` / `run640/capture/same_run.rdc` sha `a21a268c…` |
| 关键 state 文件 | `run451/windbg/win/bpt451_{globals_853A80,cloud_params_7C8580,camera_raw_190,cloud_grid_pos_7C8B68,cloud_grid_uvcolor_7C9354,racer0..7_raw_ad4,hud_*,view_context_raw_120,rng,weather}.bin`；640 同前缀 bpt640 |
| wf primary（命中） | `run451/windbg/win/wf_002_primary.bin` == `run451/analysis/r725_t451_rdc_vb_full.bin`；640 同 |
| 分析 JSON | `run451/analysis/r725_analysis_tick451.json`, `run640/analysis/r725_analysis_tick640.json` |
| overlay | `r725_overlay_tick451.json` / `r725_grid_tick451.bin` / `r725_overlay_tick640.json` / `r725_grid_tick640.bin` |

---

## 9. 约束遵守 / 未做

- **`E:\NFS4` 只读**：两次 prepare 的 source_before==after（tree `0c2b590e…`）；所有修改只在 copy（`target/tmp/retail725windbg`）。
- 未动 `nfs4-align`；未跑 workspace test；没有参考图调参。
- 没有 engine 侧 4K 对比（本轮只抓金标准；overlay 已按 R724 schema 生成，供后续 engine 用）。
- worktree `build/tmp/wt_g725_windbgcap` 仍在（branch `g725-s4-windbgcap`, =114cc7d3），**无 tracked 改动 → 无 commit**。
- 待 lead 决策：① A 的 lattice 口径（241/306 而非 250/312，原因见 §4）；② `camera_ptr` 只有推断值 0x65b350（本轮 cdb 没写指针）；③ A 的 cloud draw 306 是否要额外反编译 culling 验证（未做）。
