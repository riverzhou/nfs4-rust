# Round 390 交接：动态输入只读审计negative（engine Rival近似位置/damage/scaledPOS字段不能等价）；保持固定输入；无源码改动

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（动态inputs不能证等价保持固定、剩余builder、同state oracle需用户同意才新抓帧），
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target
PASS后report-only。maxGoalRounds=130，revision2，active/armed。**全程离线，无新抓帧、无retail进程。**

## 1. p4-next动态输入只读审计negative

- 四类公式当前engine state都不能数据证明与retail动态输入等价，直接接线会破坏已bit-exact
  target输出，保持固定输入：
  - marker centers：engine `Rival{s,lane,yaw,speed}`，绘制时近似`spline.sample(s)+right*lane`；
    玩家`CarInstance.pos`。离线debug engine(`NFS4_RIVAL_DEBUG=1,state_bridge_grid`) vs
    gstate1435：玩家engine spawn(−80.7641,65.013084) vs racer0 gstate(−80.883934,65.019348)
    Δpos(+.1198,−.0063)m center约(−.0131,−.0214)px；racer7 engine(−6.793,2.995) vs
    gstate(−6.247521,2.569878) Δ(−.5455,+.4251)m center约(−.0089,+.1446)px；其余racer center
    差约.0003–.0103px；日志3位小数近似但明显非bit-equivalent。**不等价→保持固定gstate8位置**。
  - speedo needle a2：engine CarInstance.speed/demo_speed_kmh/Rival.speed，target均0；
    非零单位/scale等价未证→保持固定0.0。
  - tach needle a2=1030：无已证对应字段→保持1030.0。
  - damage bars：仅hud_damage bool/wall_hits u64，无per-racer damage/1368..1404 aggregates→
    保持damage_i0/零宽fill。
  - 7CB0CC scaled rect：仅原始PosLayout normalized POS+近似hud_rect()，无整数scale/clamp表/
    layout索引桥→保持固定rect常量。
- 缺口：无per-racer world position/physics fields；RaceState无racer位置/速度；damage
  aggregates缺；scaled POS cache缺；`--state-json`只写HudRaceView，state_bridge单向diff，
  没有gstate/retail racer JSON加载Engine路径；gstate_frame1435只被离线公式/常量使用。
  **本轮无代码改动，无gate重跑**。

## 2. p4-hud重审已解sub_4D5B60

- 确认mirror bezel tail7392/7393，rect=7CB0CC[4][1]=[14,1380,310,2244] RearView；
  v10=30,v11=13.5→outer[1350,0,2278,328]；UV/color .data静态表journal逐位同。指出v9
  f32=327.5000004→round-nearest-even328；若用double exact327.5会得到327差1px。
  Round385/387已用精确f32/RNE接入无误（integrated formula生成 snapshot exact），无新draw，
  main仍28/221。

## 3. 最终状态

- 无源码/测试变更，Round389状态保持：workspace5231 passed、formula tests8、40
  formula-backed draws(main28+mirror2+tail10)、present旧Rust replay基线0.005283042、
  inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。

## 4. 下一步（不新抓帧）

1. 动态化需先补engine state：per-racer world position/physics fields、damage aggregates、
   7CB0CC scaled POS cache、gstate→Engine加载路径；当前保持固定本帧输入。
2. 剩余HUD main rows仍snapshot（font/atlas/other）；继续离线builder。
3. 同state真retail oracle：不自动新抓帧，先征得用户同意。
4. 阶段2 inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 5. 证据

`build/recon/agent_round390/p4_rival/REPORT.md`、`dynamic_inputs_audit.json`、
`p4_hud/REPORT.md`、`sub4D5B60_evidence.json`。
