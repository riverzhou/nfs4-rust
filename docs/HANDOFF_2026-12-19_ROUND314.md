# Round 314 交接：VIEW_DELTA修正row坐标系，dense pair_bad 39→3、z/rhw达标；剩1边界点+3bad

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段1/2/4仍 **partial**，
阶段3强制，阶段5 **未开始**。全程无参考图/MAE/SSIM/截图调参；只用journal/RVX/FRD/
反编译/原版FCE+TGA数值。

## 1. 阶段2：新批次 +128 verified / +25 partial

| 新模块 | verified | partial | 测试 |
|---|---:|---:|---:|
| `retail_align_batch182.rs` | 36 | 16 | 26 |
| `retail_align_batch183.rs` | 48 | 4 | 29 |
| `retail_align_batch184.rs` | 44 | 5 | 13 |

- 已并153行到 `docs/FUNCTION_ALIGNMENT.md`，inventory
  **2321 verified / 3297 untouched / 751 out_of_scope**（总6369），
  `missing_ledger_names=[]`；纯partial **229** 条（不计verified）。
- `cargo test --workspace`：**1345 passed / 0 failed**；engine/assets
  `clippy --no-deps` 无 hard error；本轮新模块68个数值测试。

## 2. 阶段4：VIEW_DELTA + harmonic/shadow，dense pair_bad 39→3

### 2.1 HILLS_VIEW_DELTA：row实测表的相机坐标偏移（根因）

- Round310从journal texture192 clean顶点反投影的80行中心表用 **state.json相机**
  （sim_tick559 pos -79.74755,8.62852,64.19691）；journal实际对应 **gstate frame1435**
  （sim_tick452 pos -79.84042,8.64210,64.26413），位置差沿forward dolly0.115m。
  从state相机反投影的world row centres因而偏 `HILLS_VIEW_DELTA =
  [-0.092865,0.0135746,0.0672226]` m（gstate−state）。
- 将delta加到HILLS `row_center`/`row_center_for_markings`；`row_center` HILLS改用
  `hills_recurrence_row + delta`（不再t=.522）。Round313直接改ZR01 recurrence失败
  正是未补delta；现在ZR01 row误差从~50mm→毫米/亚毫米，z mean .000361→.000013。
- harmonic升级为 **10-term parity-modulated K2 fit**（83行=80实测+3递推），80/83
  residual mean **.775mm**/max **3.03mm**；仍是memory-derived全局参数，不是原版闭式，
  `NFS4_HILLS_MEASURED_ROWS`仍默认off。
- shadow：HILLS lift .0750；增加5个 narrow shadow quads（k2..6，nodes1074/77/80/
  83/86，lanes+2.5/-2.5/+2.5/-2.5/+2.75，lat lane±1，UV0..1）；
  `lib.rs install_retail_shadows take(2)→take(7)`。
- 回退实验：无delta仅ZR01 recurrence仍差；weighted harmonic wt5/halfwidth微调更差；
  delta沿up+0.0028m或halfwidth+0.00052回归。

### 2.2 Round314最终实测

| 240×136 interior | Round313 | Round314 |
|---|---:|---:|
| both / eonly / jonly / neither | 25401 / 0 / 0 / 3399 | **25400 / 0 / 1 / 3399** |
| agreement | 1.0 | **.9999652778** |
| z mean / max | .000261 / .010732 | **.0000131 / .002740** |
| rhw mean / max | .000326 / .013415 | **.0000163 / .003425** |
| top pair错 / both | 39 / 25401 | **3 / 25400** |

sparse24×14：**252/0/0/36 agreement1.0，top pairs252/252（mismatch0）**，
z .000013/.000071、rhw .000016/.000090；22/22 PASS。

target dense gate **FAIL 4项**（6/10阈值+12/12完整性）：
- `counts.both` 25400 < 25401（-1）
- `counts.journal_only` 1（+1）
- `coverage_agreement` .9999652778 < 1.0（-.0000347222）
- `pair_bad` 3（+3）
z/rhw四项全部通过。
regression baseline已更新Round314（both>=25400,jonly<=1,agreement>=.99996,
pair_bad<=3等）→PASS；`python -m unittest tools/memory_recon/test_stage4_dense_gate.py`
26 tests OK。旧`round314/dense_gate_*_final.log`是旧阈值过期FAIL，以`*_final_r314.log`为准。

### 2.3 剩余1+3点（全部边界/覆盖）

- **journal_only1** `(2072,992.647)`：journal draw1430 ZR01 quad1082 right。
  journal四角 `(1982.443,986.337)(2066.755,986.672)(2072.311,992.999)(1982.855,992.692)`；
  engine预测 `(1982.452,986.393)(2066.759,986.727)(2072.281,993.053)(1982.833,992.746)`，
  整片y偏+0.055px；点对journal边界cross≈+.001px内、对engine边界−.057px外。非缺失几何。
- **bad1** `(3688,1294.41)`：journal MARK1 draw1195 .862607 + SHDD .865347；
  engine仅SHDD .865347 → engine MARK1 **underdraw**，dz.00274。
- **bad2** `(1720,1151.47)`：journal ZR01 draw1182 .932436 only；engine slot1 .931033
  更近 + ZR01 .932461 → engine slot1 **overdraw**，dz.00140。
- **bad3** `(2648,1151.47)`：journal MARK11 draw6281 .928177；engine slot209/slot206
  .928201/slot11 .928204 → shadow存在但只差2.7e-6排序/共面dz2.4e-5，需真实depth/顺序
  或shadow几何精度，不能z-bias盲调。

## 3. 道路生成器反编译定位（负证据+硬事实）

- **ZR01 FRD纹理索引是147不是151**：pairfinal VA `0x64F9D0+12*147=0x6500B4`
  的12B描述条目第二dword=**4289**，恰等于journal160个ZR01 draws的state "1"
  (SELECT_TEXTURE)=4289；索引151→4293，journal无scene draw用它。反编译
  `0x434690:58/95`、`0x434C20:46/83` 都取`&unk_64F9D0+12*tex_idx`。FRD raw147=ZR01；
  journal中2584个静态147 polygon全不画。
- 160个ZR01 4v6i draws按8quad一组、quad索引升序（0–7@236–251,8–15@384–399,…,
  1065–1071=14,1072–1079,1080–1085=12,56–58=6；窗口0..58∪1065..1085=80quads）。
  8倍分组对齐block/chunk结构，ribbon可能挂标准track block管线而非独立函数。
- 排除：81个直接引用`dword_64F1A4`函数（137 IDA xref）全是gameplay/AI/camera/effects/
  minimap，0个直接引用THRASH draw指针；26个`dword_828FD8` display-list producer、
  `0x510E30` track渲染链(435080→437770→433EA0/434690/436A20/436980→4E1F10；521E80+
  521B00 skid；50FC70；529F00→529580；5448E0)都无VRoad；同时碰VRoad和block表的只有
  loader4327B0；10个43ADC0(camera road_node) caller全查过。dump无row float triple，
  half-width4.61438 float不存在；FRD147静态顶点距measured row .081-.115m，非同一顶点。
- 最强下一步（未做）：x86 THRASH driver draw入口取 _ReturnAddress，在state1==4289
  （或4v6i）时记返回地址，跑一次auto_race得精确caller（需改/加载driver）；静态下找
  “VRoad指针按参数传入”的helper或int16量化row。**精确生成器仍未定位，未改retail_road.rs**。
  报告 `build/recon/agent_round314/road_generator_report.md`。

## 4. 其它并行调查

- **tint C12**：发现C12表逐racer运行时改写（不在CAR.VIV模板）：FM50 Wild1
  `(6,202,88,127)@0x35611a8`、Bogey`(0,0,0,0)@0x32ddf68`；FF50 Ace
  `(27,40,244,127)@0x325d730`；BMW5`(6,214,210,127)`；P911`(39,250,250,127)`；LDIA两份
  `(0,0,0,0)`。C10/C11与模板一致，只C12(+2276)被改。用内存C12重放低alpha band
  100% pixel-exact；overall mean abs **.150-.512/255**、channel-exact97.4–99.6%、
  pixel-exact92.9–99.6%。剩余alpha=255彩色464像素分支、c4-fe边界5-bit rounding仍UNKNOWN；
  206UV/210-209 mapping歧义无新证据。**未接Rust tint**。
- **阶段1未知量量化**（只读）：CameraPose 188B gap **0B可证padding**：76B是Racer0镜像
  （24B up/forward重复、28B指针样、16B数值、8B kind active），112B是kind2构造初值
  （-3.0f/2/1.5等）；9快照仅9个word变化。RacerInfo0x24/0x30跨9快照144 dword全0，
  模板源dword7/dword10全0（上轮误说0x30为dword11，纠正为dword10）。AgentBlock
  9快照SHA不变且全0；五份full dump全部throttle_request/brake_request/requested_steering/
  smoothed_steering=0；inputlive2仅`0x81AC38=7` gear flags；raw heap private_remaining
  540,276,568B/mapped_remaining9,945,088B。无新增verified字段。
  报告 `build/recon/agent_round314/object_unknown_report.md`。

## 5. 下一轮入口

1. **1边界点** `(2072,992.647)` 0.057px：与row delta/横向边界/投影微差有关，不可盲调宽。
2. **3 bad**：MARK1 underdraw(3688)、slot1 overdraw(1720)、shadow共面(2648)。逐点用
   journal顶点/engine顶点、真实draw顺序/深度状态/阴影顶点解精确差。
3. **原版road生成器**：driver return-address 动态捕获（state1==4289/4v6i）或静态找
   VRoad指针参数化helper；如果得精确公式，替换memory-derived delta/harmonic/row拟合。
4. tint alpha255彩色/C4-C3 rounding、206UV、210/209 part；dense target FAIL4项未过，
   同帧Vulkan present 未做，阶段5继续关闭。
5. 阶段2继续未完成3297条、清理229条partial；阶段1非零模拟轴输入/活跃AI仍无正例。

## 6. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 2321 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 1345 passed
cargo clippy -p nfs4-engine -p nfs4-assets --lib --tests --no-deps  # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
bash scripts/check_stage4_dense.sh --mode target      # FAIL/exit1 (4 coverage/pair items)
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 tests OK
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round314/`）：
`marking_round314_report.md`、`road_generator_report.md`、
`runtime_fidelity2_report.md`、`object_unknown_report.md`、
`stage4_gate_final_round314.log`、`dense_audit_final_tracked.log`、
`dense_gate_target_final_r314.log`、`dense_gate_regression_final_r314.log`、
`dense_gate_unittest_final.log`。
