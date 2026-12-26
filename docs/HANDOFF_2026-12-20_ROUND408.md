# Round 408 交接：真实pose/focal/CY104+完整clip+fan天空原型残差<0.00115px但非raw exact；x87 builder部分解剖；未接mirror sky

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（f80 builder/fan root边界/pano spec未闭，mirror sky0..41仍snapshot），阶段1/2 partial，
阶段3强制，阶段5 **未开始**。present after仅target PASS后report-only。
maxGoalRounds=130，revision2，active/armed。**全程离线，无新抓帧、无retail进程。**

## 1. p4-next完整upper/lower天空原型

- 真实pose/basis,F−325.91259765625,CX1812.5,CY104；x=1812.5+F*v13/v15,
  y=104+F*v14/v15,rhw=1/v15；mirror clip x1380..2245,y14..311；逐quad三角形clip按R406 fan
  规则合并，z=.2*(1-rhw)。
- upper23/23tri mean.000166/max.000552px,rhw1.32e-9,dz8.18e-9；lower23/23
  mean.000224/max.001145px,rhw1.44e-9,dz8.31e-9。
- triangle-set匹配upper21/23 triangles<.001px，仅i=0两tri(row1)fan根/diagonal不同；
  lower19/23<.0013px覆盖rows18..29，失败i=0两tri(row17)及i=7三tri(rows30/31)；
  whole-quad S-H clip不能直接给journal fan顺序。
- 仍f64非raw exact(约4–9ULP坐标/~25ULP rhw)，UV大差源自重复顶点配对/fan根；pano未重跑
  (rhw1ULP/spec缺)。**无任何row证明全raw u32一致→未改mirror_vertices/未加tests/gates/present。**

## 2. p4-hud x87 builder部分解剖

- double闭式真实pose/F−325.91259765625/CX1812.5/CY104对pano interior24：x6/24 exact,
  y0/24,rhw0/24；maxULP x5/y30/rhw21（mean2.37e-4,max5.81e-4px,rhw1.3e-9）。
- sub_4CB1B0 inline x87 FLD/FMUL/FADD/FSUB/FSTP v74..v80（flt5995BB缩放、flt5995BF+fistp/
  fsubr取小数等）；sub_4CA930 17点线性（v8=a2[3]-a2[0]+step double累加赋f32）；
  sub_4CA730用view context a1[5..13]与unk5BA2E4/E8/EC点积得轴，flt7C8518缩放、
  flt5995A7*AB、加unk5BA2D8/DC/E0*a3、7C54A8/AC/B0、flt5995A3/7C857C等常量。
  **未完成f80逐指令emulation,0ULP未达**；需full dump/exe取常量后真f80重放。clip/UV/
  spec未推进，pano spec仍uninitialized。

## 3. 最终状态

- workspace5237/formula14/237 formula-backed不变；present旧Rust replay基线0.005283042；
  inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。

## 4. 下一步（不新抓帧）

1. 真f80 emulation复现sub4CB1B0/sub4CA930/sub4CA730世界向量的精确bits，按sub4CA9F0投影
   顺序；完整Sutherland-Hodgman clip+fan根规则；pano spec/uninitialized和UV。
2. raw u32 exact后接入mirror sky；scene136仍未解；动态inputs需state；同state oracle需许可。
3. 阶段2 inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 5. 证据

`build/recon/agent_round408/p4_hud/REPORT.md`、`x87_partial.json`、
`p4_rival/REPORT.md`、`sky_proto_residual.json`。
