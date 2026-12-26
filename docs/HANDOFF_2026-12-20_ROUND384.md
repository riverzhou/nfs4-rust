# Round 384 交接：lens flare tracked negative（p448 14条真0面积0 fragment，无native展开）；HUD scaled POS rect来源接通；13既有RDC离线全非journal同state

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（无同state capture；lens flare可见展开假设被否证；HUD剩余builder），阶段1/2 partial，
阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target PASS后report-only。
maxGoalRounds=130，revision2，active/armed。**全程离线，无新抓帧、无retail进程。**

## 1. lens flare tracked negative（p4-next+p4-shader独立确认）

- 真retail1455 pipeline448 topology **VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST(3)**/FILL/
  cullNONE/仅VS+FS(modules154/155)，无geometry/tess/mesh shader；14条draw×6顶点
  x_ndc,y_ndc,z,rhw,color完全相同（仅UV/u*rhw/v*rhw不同）→两三角面积严格**0 px²**、
  0 fragment；depth bias(-1)只改z不能产生coverage。
- retail VS纯pass-through：`gl_Position=vec4(inScreenPositionRhw.x,inScreenPositionRhw.y,
  z+UMin(depthBiasRaw,16)/32768−compatOffset,1)`，不读push.screenSize、不用flags/UV改xy、
  不写gl_PointSize、无clip。vulkana0x10017B90/DD0/EBA/F40仅读状态/写日志/读packet，
  不修改顶点、不提交draw；通用`_THRASH_drawsprite@8`/`drawspritemesh@12`可2-corner→quad，
  但捕获14条已全同点6顶点输出不走可见展开。
- p4-shader可见性数值：14中心±64平均MAE0.1206 vs全图1.4307；draw465/466/467/468中心
  ±16/32/64 MAE全0.000；530/5310.001，532/5330.004/0.006，473/4740.140/0.080；
  top error contributors无6979..6988/7388..7391→真retail这14条也不可见。
  **纠正Round383假设“retail原生展开成可见sprite”：无native展开；raw table是正确
  draw/state parity，不应编造可见公式/尺寸。** 可见red glow另是draw537/journal7403
  324×324 bbox[1866,612,2190,936] color0xa0ff0000 pipeline538，engine已有路径，不属14条。

## 2. HUD scaled POS rect来源接通（p4-hud）

- sub_4CEED0(a1,a2,&out)只拷贝flt_7CB0BC[40*a1+4+8*a2..+7]=0x7CB0CC+160*a1+32*a2
  记录[y0,x0,y1,x1]；该数组是sub_4D0550用dword_853A98/853A9C从HUD*.POS缩放写回
  （Round374已读）。full.bin实测0x7CB0CC: a1=2,a2=1=[1755,3381,2151,3827]=Round383
  draw7163 v3,v4,v5,v6；a1=5,a2=1=[0,3282,342,3831]=damage v66=0,v67=3282,
  v68=342,v69=3831→v87=3309；a1=3,a2=1=[1435,3480,1755,3839]。
- speedo/damage rect输入从孤立常数升级到7CB0CC scaled POS表。另sub_4D3A70 speedo/tach
  指针三角：journal7161(dark ff202020)↔7162(red ffff0000)坐标y+1、7164↔7165同理；
  p1 4D3C7E/3CDE各263=1/frame对应两个dword9E8014调用；颜色/两遍结构确认，
  angle a2/rect输入未反推未bit-exact。p4-next raw flare使engine hud_tail draws/tris
  增多但full hud audit仍6496/0/0 agree1.0，dense target/regression PASS，workspace5223。

## 3. 13个已保存RDC离线全审计（p4-sky）

- retail_sync下13个已保存retail_sync.rdc全转换XML成功、13/13 verify_true_retail PASS；
  全**536 draws**，总tris9825–10152，**非rival tris全部4604（不是journal4645）**，
  49有效push record，实际7 pipelines。共同缺41 nonrival tris=p447少5+缺HUD pipeline537
  (34tris)+538(2);其它nonrival pipeline tris与true1455同(207:1008,208:106,448:28,551:2)。
- 与journal：**无任何一帧counts全等**；13/13 sync_memory tick559/start512但counts不同，
  tick非同步键。最佳rival L1 **capture_env_r3** `main[357,467,518,548,533,490,640]`
  (L1=212) + 206`[199,243,274,266,239,182,297]` (L1=162)=L1 374,total9859,nonrival4604；
  次优tick559_menu5.5_run L1=480，capture_menu5.5_r4=576。旧真1455 L1=752、
  1493=801但nonrival4645完整；没有fully-synchronized capture。原RDC未覆盖、未改源码。

## 4. 最终状态

- 无源码/测试变更，前轮**5223 passed**与dense/sparse/PASS/present基线保持（未重跑新的
  present）；present旧Rust replay0.005283042非retail oracle；inventory5618 verified+
  751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。

## 5. 下一步（不新抓帧）

1. **不再追p448 lens flare可见展开**：tracked negative，0面积/0fragment；保留raw table作
   draw/state parity。若追可见glow，另审draw537/journal7403 red glow（engine已有路径）。
2. **HUD剩余builder**：21/221 main draws已解释；继续4D3A70 angle/rect、4D0D20/4D4490/
   4D4C00/4D5B60；7CB0CC scaled POS rect表已接通。
3. **同state真retail oracle**：13个既有capture全不匹配；不自动新抓帧，如需捕获先征得用户同意。
4. **阶段2**：inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 6. 证据

`build/recon/agent_round384/p4_rival/REPORT.md`、`p4_shader/REPORT.md`、`p4_hud/REPORT.md`、
`p4_state/report.md`、`p4_state/counts_all13.json`、`p4_rival/no_expansion_audit.json`。
