# Round 315 交接：proper gstate反投影，dense 25401/0/0/3399 agreement1.0，仅pair_bad2；state/present准备

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段1/2/4仍 **partial**，
阶段3强制，阶段5 **未开始**。全程无参考图/MAE/SSIM/截图调参；只用journal/RVX/FRD/
反编译/原版FCE+TGA数值。

## 1. 阶段2：新批次 +99 verified / +51 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch185.rs` | 39 | 11 | 17 |
| `retail_align_batch186.rs` | 38 | 12 | 18 |
| `retail_align_batch187.rs` | 22 | 28 | 35 |

- 已并150行到 `docs/FUNCTION_ALIGNMENT.md`，inventory
  **2420 verified / 3198 untouched / 751 out_of_scope**（总6369），
  `missing_ledger_names=[]`；纯partial **280** 条（不计verified）。
- `cargo test --workspace`：**1417 passed / 0 failed**；engine/assets
  `clippy --no-deps` 无 hard error；本轮新模块70个数值测试。
- 注：batch183曾因首列小写名与inventory大小写不一致，Round315合并时已统一；
  batch185 clippy `approx_constant`用`std::f32::consts::SQRT_2`修正。

## 2. 阶段4：proper gstate反投影根因修正

### 2.1 根因

- Round312发现CameraPose basis非正交；Round314的`HILLS_VIEW_DELTA`只是把
  state-camera反投影world点加常数(gstate−state)≈.115m，**不是正确透视反投影**。
  正确应从gstate相机像素ray解 `M d=[xc,yc,w]`（M行=right/up/forward，不归一化/正交化）。
- proper gstate反投影下80行measured rows的t均值 **.5000008**（≈1/2）；
  old measured+delta vs proper差 mean **21.4mm**/max **42.2mm**（row1081 8.1、
  1082 8.6、1084 9.8、1086 10.9、row0 11.4mm）。proper后 recurrence残差
  mean **.023mm**/max **.054mm**。
- 已删`HILLS_VIEW_DELTA`与旧harmonic；改 **4段chain anchors**（even/odd×low/high，
  per-chain residual mean.023–.044mm；仍是memory-derived anchors，不是原版闭式）；
  `HILLS_MEASURED_ROWS`全部换83行proper gstate值（env-gated诊断默认off）。
- `ZR01_HALF_WIDTH` 4.61438→**4.615198**（proper boundary lat实测±4.615198）。
  Round314 jonly边界点(2072,992.647)消失（quad1082中心/边界差≤.0002px），
  y偏+0.055px消失、coverage恢复both25401/jonly0/agreement1.0。
- marking：`MARK_Y_LIFT_MEASURED` .0248→**.02440**（global最优）。保留per-channel
  MarkChannel结构，但三通道常量都=global最优(.24655/.02440/.5/half4.615198)。
  slot1-left/right、slot7分别LSQ拟合（lift near.02517>far.02450,width7.4971,
  halfL4.615506/R4.614894）实跑dense反变差到pair5/zmax.010738；定向lift/
  far-near扫也>2未采用。

### 2.2 最终实测

| 240×136 interior | Round314 | Round315 |
|---|---:|---:|
| both / eonly / jonly / neither | 25400 / 0 / 1 / 3399 | **25401 / 0 / 0 / 3399** |
| agreement | .9999652778 | **1.000000** |
| z mean / max | .0000131 / .002740 | **.0000065892 / .0089953430** |
| rhw mean / max | .0000163 / .003425 | **.0000081720 / .0112446306** |
| top pair错 / both | 3 / 25400 | **2 / 25401** |

sparse24×14：**252/0/0/36 agreement1.0，top pairs252/252**，
z .0000058/.0002003、rhw .0000072/.0002507；22/22 PASS。

target gate现在 **FAIL仅1项**：`pair_bad=2`（9/10阈值+12/12完整性过；coverage、
both、jonly、agreement、z/rhw全过）。regression baseline已收紧Round315：
both>=25401,jonly0,agreement>=1.0,pair_bad<=2,zmax<=.0090,rhwmax<=.0113等→PASS；
26 unittest OK。

### 2.3 剩余2点（一over一under，global参数无解）

1. `(3800,1850.294)`：journal ZR01 draw1179 z .5930128，engine MARK7 line6256
   z .5840175（更近，**MARK7 overdraw**，dz .008995）。
2. `(3688,1294.412)`：journal MARK1 draw1195 z .8626072，engine仅SHDD .8653468
   （**MARK1 underdraw**，dz .00274）。
per-channel LSQ与lift/width定向扫均不能同时消。下一步需更精确边界/顶点/状态
或原版生成器；不可z-bias盲调/不能用图像调。

## 3. GPU state 对账（最终Vulkan present前）

- **修复rival key106继承bug**：旧`scene_texture_key106`对rival0..6:0、runtime:206/216、
  slot209..216返回None，rival实际继承上一批marking的depth_write=0；journal rivals
  key106=1。现rival main slots209..215/runtime206/216 key1=0x1000|(slot+1) opt-in、
  key106=1；marking slot1/7/11 key106=0；slot206 key104=1其余0；key10=2全部。
- scene common state(key2/3/4/6/7/10/13/14/15/21/37...)在fog前应用；key18/19/25
  仅`NFS4_HILLS_JOURNAL_STATE=1`opt-in。tr:127/131 alias到journal slots169/172
  （并补77→121、128→170），0 unmapped。
- 默认743 rows=722scene+7rival_main+7alpha206+7plate：151 slots/13374 state值
  **0 mismatch**；backdropnear754 rows/13572 **0 mismatch**；sparse top
  key1/key106/join 默认cull247/252（5点top batch被backdrop cull未实际draw，不是state错），
  backdropnear252/252；texture pairs252/252。
- 仍UNKNOWN：draw order（engine每rival main→206→plate vs journal plate/main互织→206）；
  slot206仍main全triangles重画（真实子集/UV未解）；key706不写live state。
  报告 `build/recon/agent_round315/state_vulkan_report.md`。

## 4. 同帧Vulkan present对账准备（未执行真实比较）

- 新 `tools/memory_recon/stage4_present_compare.py`：先跑dense target gate；
  只有rc0且PASS才passed；SKIP不算PASS；非PASS未带`--diagnostic-only`时在打开任何
  PNG前exit3；拒绝 *.replay.png/*.mfs.live.png/engine-like naming；输出SHA/尺寸/
  RGB MAE/max/PSNR/直方图/bbox/tile数值，无SSIM；`--self-test` **27/27**通过。
- 新 `scripts/check_stage4_present.sh`：清空所有NFS4_*，仅NFS4_RETAIL_DEPTH=1，
  `--config configs/state_bridge_grid.yaml --width3840 --height2160 --frames2
  --screenshot ...` 再调compare。当前`--gate-only` exit3；未启动完整路径/未做真实
  图像比较（target未PASS）。
- **唯一可信present oracle**：`build/recon/journals/pairfinal.rdc_4k.png`，
  5,294,028B 3840×2160 RGBA，SHA256
  `4cca14b7eb194d04fec382551653a721e0e91405152e4327c8b8eb29cbd55e9c`；
  来自RenderDoc frame1455 presented swapchain image（vkQueuePresentKHR chunk30308/
  PresentedImage15521，qrenderdoc TextureSave），不是memory_replay产物
  （pairfinal.replay.png不同），不是gstatecheck2.mfs.live.png（项目driver live frame1435）。
- 帧号诚实：NFS4MEMJ/RenderDoc present=frame1455；config camera/basis来自
  gstatecheck2 frame1435；pairfinal.full.bin活体state更晚。不能把1435/full state
  写成frame1455同帧。适合的最终present图就是pairfinal.rdc_4k.png，但仍需target PASS
  后才允许读图。

## 5. 下一轮入口

1. **最后2点**：`(3800,1850.294)` MARK7 overdraw、`(3688,1294.412)` MARK1 underdraw。
   可以尝试精确局部边界/顶点/影子/state或原版driver return-address定位；不能再
   靠global参数扫（per-channel已无解）。target PASS = pair_bad0且保留coverage/z/rhw。
2. target PASS后才运行 `bash scripts/check_stage4_present.sh`（默认oracle
   pairfinal.rdc_4k.png）；先确认它不读参考图调参、只报告数值；阶段4仍不宣称完成
   直到present对账能解释/达标，之后才开放阶段5。
3. runtime tint alpha255彩色/C4-C3 rounding、206UV、210/209 part仍UNKNOWN。
4. 阶段2继续未完成3198条、清理280条partial；阶段1非零模拟轴输入/活跃AI仍无正例。

## 6. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 2420 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 1417 passed
cargo clippy -p nfs4-engine -p nfs4-assets --lib --tests --no-deps  # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # FAIL only pair_bad=2
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python tools/memory_recon/stage4_present_compare.py --self-test  # 27/27
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round315/`）：
`marking_round315_report.md`、`state_vulkan_report.md`、`present_prep_report.md`、
`stage4_gate_final_round315_final.log`、`dense_audit_final_tracked_final.log`、
`dense_gate_target_final_r315.log`、`dense_gate_regression_final_r315.log`、
`dense_gate_unittest_final_r315.log`、`dense_gate_r315fix/`。
