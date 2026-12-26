# Round 394 交接：map-route源闭合到VRoad（sub4DC260每8取ref_pt→sub4DC790 transform→136/136 centers exact）；最后closure段未解

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（136 loop段待接engine/最后draw7146 closure未解；动态inputs/同state oracle需用户同意），
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target
PASS后report-only。maxGoalRounds=130，revision2，active/armed。**全程离线，无新抓帧、无retail进程。**

## 1. p4-hud map-route源闭合到VRoad

- full.bin搜centerpoint pair命中nfs4.exe .data VA0x811570（非staging）；反编译
  sub_4DC260(0x4DC260)从VRoad数组(dword_64F1A4=0x5c3702c,stride84,count dword_65A9D0=1087)
  每count>>7=8取点i=0,8,…,1080(136pts)+append首点→137：写dword_810D3C[2j]=ref.x,
  dword_810D40[2j]=ref.z；flt811544=722.88708496,flt811548=104.09143066 midrange,
  flt811540=.00108244095463归一化。
- sub_4DC790读810D3C/D40：v138=x*flt81A574−y*flt81A570; v139=y*flt81A574+x*flt81A570;
  cx=193.5*v138+198;cy=301.5−193.5*v139→写unk_811570 Rvx center(137pts)；dword81153C=137。
  VRoad0(-.901886,1.904556)→(x+722.887)*.00108244=.78150636,(z+104.091)*...=.1147344=
  memory810D3C0/D40 exact。
- **由810D3C/D40 137点transformed centers与journal draws7010..7145的C0[0..135]136/136精确
  相等**；c136=c0 wrap。但journal最后draw7146长19.72 closure segment center(104.094,
  189.815)→(84.404,188.715)不在source list(nearest9.86)→**最后一条特殊闭段未解**。
  即136/137 white route segments源已全闭：VRoad.ref_pt x/z每8点→normalize→rotate/scale
  constants→centers；width4.5/colorffffffff/state75/UV0已知。engine已有
  `Spline::from_vroad`可复算；只需处理最后closure段。

## 2. p4-next独立affine/finish-bar对照

- 136中心点恰对应VRoad ref_pt indices0,8,..,1080；2D affine fit screen_x=
  −.1183293525*ref.x−.1728248949*ref.z+94.47164845；screen_y=−.1728248943*ref.x+
  .1183293504*ref.z+188.88418729；rms7.5e-6/8.6e-6px,max2.4e-5px(1–2 f32ULP)，step8 unique。
- row157/draw7146不是loop延续，是独立起点/终点横线bar；反投影中点[-.9019123,1.9045692]≈
  VRoad0.ref_pt[-.901886,1.904556]，方向与VRoad0.right[-.6015625,0,-.78125]一致约
  ±halfwidth。现有live minimap轴对齐minmax/stride1/smooth80/宽4.0不等价不能替代；需
  精确f32常量/运算顺序（可能x87 extended）+ribbon法线舍入+finish bar halfwidth/right
  映射才能raw==snapshot。未接入，无源码改动。

## 3. 最终状态

- 无源码/测试变更，Round393状态保持：workspace5234 passed、formula tests11、96
  formula-backed draws(main84+mirror2+tail10)、present旧Rust replay基线0.005283042、
  inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。

## 4. 下一步（不新抓帧）

1. 用sub_4DC260/sub_4DC790 exact公式接入136 loop段（VRoad step8→centers→ribbon4.5）到engine，
   并逐u32验证；最后draw7146 finish bar需精确halfwidth/right/closure公式。
2. 动态inputs需engine per-racer state/POS cache等；同state oracle不自动新抓帧。
3. 阶段2 inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 5. 证据

`build/recon/agent_round394/p4_hud/REPORT.md`、`map_route_source_evidence.json`、
`p4_rival/REPORT.md`、`p4_rival/audit_map_route.log`。
