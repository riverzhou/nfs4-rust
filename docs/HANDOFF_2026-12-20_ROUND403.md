# Round 403 交接：mirror camera候选精修52点max1.51e-3px但gauge不唯一；engine sky z law/clip窗口不同→仍非bit-exact未接

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（mirror camera参数gauge非唯一；engine sky函数需mirror模式；动态inputs/同state oracle需用户同意），
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target
PASS后report-only。maxGoalRounds=130，revision2，active/armed。**全程离线，无新抓帧、无retail进程。**

## 1. p4-next用候选camera独立复算

- 预测mirror upper/lower lattice corners落viewport内upper/lower各14点，最近配对mean.406px
  max.725px,max|dx|.3316px,max|dy|.6911px,max|drhw|6.26e-7≈10752ULP(相对.075%)。worst
  upper tile0 corner2 predicted(2214.9943,147.1347) vs observed(2214.7761,147.8258),dy−.691px；
  predicted top line从x1440处148.46变到x2215处147.13非观测水平147.8256。远非f32/bit级，
  不能raw u32==snapshot。
- 即使camera精修，engine现有sky函数仍不能生成mirror raw：z law `cloud_to_rvx
  z=(1-rhw)+.2*rhw`→rhw≈.00084时约.9993，mirror raw z≈.1998=`0.2*(1-rhw)`差约.7995；
  clip窗口硬编码main `x0..3840,y120..2040`，mirror需`x1380..2245,y14..311`（候选upper
  预测大量落y14..148被main clip裁掉）无法生成mirror视口交点/3v·6v triangle拆分/clip插值；
  upper UV多noncanonical而engine固定canonical；row0/pano spec有非零garbage，engine全0。
  pano H模型x/y42 exact但rhw26/42 1ULP/spec/UV非H字段仍缺；upper palette assignment需确认。
- 需精修：full precision H重做联合LS(H+upper/lower角点+rhw)，把clip交点纳入观测；恢复
  mirror depth/z mapping，参数化mirror clip窗口/三角拆分/插值顺序再验证raw bits；UV/spec
  非canonical字段独立来源；优先lower17..31(颜色constant/spec0)精修candidate。

## 2. p4-hud full-precision H重算+联合LS到max1.51e-3px但gauge不唯一

- full H(CY1020) pano24 residual x6.81e-5px,y8.60e-6px,rhwrel8.76e-8。以R402 camera为初值
  迭代匹配upper14+lower14 corners(<2px)+pano24=52点least_squares：cost2.1858e-5,
  max1.514e-3px(mean≈8.24e-4px)。但参数gauge漂移：初值F−325.91255,cam_y8.61667,|right|
  23.22,|up|2.98,|f|.9999→refined F−325.895585,cam_y5.241788,right[-125.041,.04161,
  -226.049] norm258.33,up[2.3275,-1.3466,-1.2837] norm2.9796,f[-.868257,.126153,.47885] norm.99954；
  同数据仍fit→参数欠定/gauge family不能声称唯一camera constants。未实现完整viewport clip/
  UV/color插值生成，未对mirror rows0..41全raw u32比较(仅visible corners52点)。下一步加
  单位/正交/反射关系约束fix gauge，再全部sky clip逐raw对照；scene136未碰。

## 3. 最终状态

- 无源码/测试变更，Round397-402状态保持：workspace5237 passed、formula tests14、总237
  formula-backed=main221+mirror6+tail10、mirror剩余178rows仍snapshot、present旧Rust replay
  基线0.005283042、inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

## 4. 下一步（不新抓帧）

1. 加单位/正交/反射约束fix camera gauge；参数化mirror clip窗口/三角拆分/插值顺序；
   优先lower17..31精修candidate，再全部sky clip逐raw对照。
2. UV/spec非canonical字段需独立来源；pano rhw1ULP/spec/UV仍缺。
3. 动态inputs需engine per-racer state/POS cache等。
4. 同state真retail oracle：不自动新抓帧，先征得用户同意。
5. 阶段2 inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 5. 证据

`build/recon/agent_round403/p4_rival/REPORT.md`、`mirror_camera_candidate_audit.json`、
`p4_hud/REPORT.md`、`result.json`、`solve_camera.py`、`refine_camera.py`。
