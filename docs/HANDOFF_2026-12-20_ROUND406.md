# Round 406 交接：第二次受控单run读完mirror view context（view_index1/真实pose/focal-CX1812.5/CY104）→预测mirror sky f32级<0.00115px；拓扑drawtrifan全映射

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（真实mirror pose/projection已恢复，待按fan拓扑+f32实现接入mirror sky rows0..41；pano
spec/UV细节、动态inputs/同state oracle仍需后续），阶段1/2 partial，阶段3强制，
阶段5 **未开始**。present after仅target PASS后report-only。maxGoalRounds=130，revision2，
active/armed。**第二次单run由用户明确批准；之后仅离线分析已有capture，无新抓帧。**

## 1. mirror view context live内容

- 新采集`build/recon/agent_round406/live_mirror_context/live_mirror_context_capture.json`
  4,245,332B sha44bf15b3…；64 mirrorClipContext全部**view_index1,arg1=0**；f510E30 view1
  样本673；pid21336单run cleanup无残留。
- p4-hud静态布局 B=0x828FE8：+0 view_index,+4 slot；+8 pos3；+0x14 basis rows right/up/
  forward9；+0x38 view_translation3=-basis@pos；+0x44 view_rotation9=transpose(basis)。
- live tick320 mirror：pos[-79.840416,8.6420994,64.2641296]；right[.58623451,−3.725e-7,
  .81002927]；up[.10217285,.99197388,−.07394409]；forward[−.80358887,.12615967,.58157349]；
  translation[-5.2506156,4.3367391,-102.6234665]；rotation=[.5862345,.1021729,−.8035889,
  −4e-7,.9919739,.1261597,.8100293,−.0739441,.5815735]==transpose exact；translation=
  −basis@pos max5e-6。相对main right_m=−right_main,up_m=up_main,forward_m=−forward_main,
  pos同→绕up180° proper rotation(det+.9998)，不是R405 det−1 candidate。
- focal live stack：main±1446.825927734375 bits44b4da6e；mirror四份在sub_510E30 entry stack
  0x19d390/a0/b0/c0=**−325.91259765625 bitsc3a2f4d0**=−1446.8259277*865/3840；负号示意
  水平flip。

## 2. mirror sky投影参数与验证

- p4-hud公式：x=1812.5+F*v13/v15, y=104.0+F*v14/v15, rhw=1/v15, F=−325.91259765625；
  **有效CY=104.0**（不是viewport几何中心162.5/main CY1020），y也用同号F；v13=right·d,
  v14=up·d,v15=forward·d,d=fh*1200+right*(lat/r2)+(0,yw−pos_y,0)。
- 验证pano视口内28 lattice mean.000237px/max.000581px,rhwmax1.29e-9；upper14/lower14
  mean.000214/max.000566px,rhw1.31e-9→f32 rounding级。R402非正交候选根因=错误pose/CY
  约定吸收成arbitrary gauge overfit。
- p4-next用真pose/focal/CY104原型：upper rows1..15 69v/23tri mean.000166px max.000552px,
  maxdrhw1.32e-9,dz8.18e-9,du6.3e-7,dv1.0(UV错来自旧per-tri)；lower rows17..31 69v/23tri
  mean.000224px max.001145px,rhwmax1.44e-9,dz8.31e-9,du1.0,dv3.74e-6。残差已f32级但
  原型f64非raw exact；魔术CY104来源尚未在projection matrix/反编译直接确认，仅角点反解
  104.0000024/103.9999899/104.0000079/104.0000106；engine当前CLOUD_CY_4K=1020不能直接用。

## 3. R406 topology全映射（p4-next）

- `_THRASH_drawtrifan@8`真参数(triangle_count,fanptr)，count2读4源顶点→triangles
  (v0,v1,v2),(v0,v2,v3)；journal flatten [v0,v1,v2,v0,v2,v3]6v6i indices0..5；count1→
  3v3i；全部50/50个6v row验证v3=v0,v4=v2。mirror182rows=**92 drawquad4v6i**
  indices[0,1,2,0,2,3]+**50 drawtrifan count2 6v6i**+**36 drawtrifan count1 3v3i**+
  **4 drawtri 3v3i(rows56,58,101,158)**。
- sky rows0..41：drawquad8 [0,16,34,35,36,37,38,39]；trifan count2 18 [1,3,5,7,9,11,13,15,
  17,18,20,22,24,26,28,31,32,41]；count1 16 [2,4,6,8,10,12,14,19,21,23,25,27,29,30,33,40]；
  upper rows1..15=8 count2+7 count1；lower17..31同；pano32..41=6 drawquad+count2 rows32,41+
  count1 rows33,40。R404拓扑错误根因=把clipped triangle独立3v，retail实际用drawtrifan batch。
  capture args映射也验证drawquad8 samples rows0,16,34..39；drawtri4555c5 rows56,58,101,158。

## 4. 最终状态与下一步

- **仍未接入**：mirror sky rows0..41仍snapshot；需按真实pose/focal/CY104+fan拓扑+f32/x87
  舍入实现并验证raw；pano仍有spec/UV/rhw细节。总formula237；workspace5237；present基线
  0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。无源码/测试变更。
  阶段4仍partial，阶段5关闭。
- 下一步（离线，无需新抓）：按真pose/focal/CY104+fan topology实现mirror sky生成；
  确认CY104来源/投影矩阵；解决raw f32舍入和pano spec/UV；接着reflected scene136。

## 5. 证据

`build/recon/agent_round406/live_mirror_context/live_mirror_context_capture.json`、
`stage1_progress_report.md`、`p4_hud/live_pose_decode_report.md`、`p4_rival/REPORT.md`、
`p4_rival/LIVE_CONTEXT_SUPPLEMENT.md`、`p4_rival/mirror_topology_rules.json`。
