# Round 404 交接：严格SO3约束否证mirror camera候选（非正交gauge overfit）；lower sky完整原型仍残差1.47px且拓扑/分组不同

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（mirror camera离线路径已穷尽；动态inputs需state；同state oracle需用户同意才新抓帧），
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target
PASS后report-only。maxGoalRounds=130，revision2，active/armed。**全程离线，无新抓帧、无retail进程。**

## 1. p4-hud严格单位/正交SO3约束否证mirror camera候选

- R402解basis远非正交：Gram r·f=.0142,u·f≈−.942,r·u≈0,norms23.22/2.98/.9999。取最近
  SO3旋转后upper/lower inside matched0（unconstrained14/14）。从该SO3初值LS pano24：
  cost481.72,max11.245px,mean5.506px（vs R403 unconstrained max1.514e-3px），F−334.93,
  cam_y−3241.5非物理,r[-.417,.119,-.901],u[-.0588,-.993,-.1039],f[-.9068,.0096,.4213]
  unit det1。
- →**strict unit-orthogonal与mirror H不相容；R402/R403好残差只是非正交gauge overfit，
  不能当camera；mirror camera仍UNKNOWN**。要么mirror sky basis非orthonormal upstream，
  要么strip_project mirror模型缺transform；下一步仅能reflection/linear relation或live matrix
  唯一化。

## 2. p4-next完整mirror lower sky原型仍非bit-exact且拓扑不同

- 用候选camera做Python原型：strip_project参数、lower16quads逐原始triangle clip、mirror
  clip x1380..2245,y14..311、homogeneous plane clip+透视插值(rhw/x/y,线性UV)、mirror
  depth z=.2*(1-rhw)、const color .FF667573/spec0。对照journal69 vertex occurrences：
  triangles23vs23,occurrences69vs69,unique25vs25,mean nearest.330px,max1.467px,within1px
  66/69,max|dx|.476px,max|dy|1.467px,max|drhw|9.12e-7,max|dz|1.91e-7,max|du|1.0,
  max|dv|.00226,unique xy交集(.001px)2/25；color/spec按构造匹配；z law用raw rhw本来exact
  但candidate rhw误差传播到z。
- **关键新发现：三角拆分/分组不一致**：tile0 journal用bottom-left→top-right对角线
  `(2239.96,311)↔(2245,147.826)`；原型按engine式逐原triangle clip得bottom-right→top-left
  对角线。journal lower15 rows中8条nv6/ni6(两个triangle合一条draw)与7条nv3/ni3；原型逐tri
  得23条3v draw。即使camera精修exact，现有engine per-triangle clipper/emit方式不能raw
  match topology/indices/grouping；需复现retail整quad polygon clip/fan起点/合并规则。
- 缺口：full-precision H+upper/lower原始角点+clip交点联合LS精修camera（当前.7px corner在
  clip交点放大1.47px,rhw相对.1%）；反推retail clipper/triangulation/6v组合规则；修正
  topology后比较UV插值/raw ULP；upper/pano另有palette/UV/spec/noncanonical问题未做完整原型。

## 3. 最终状态与阻塞边界

- 无源码/测试变更，Round397-403状态保持：workspace5237 passed、formula tests14、总237
  formula-backed=main221+mirror6+tail10、mirror剩余178rows仍snapshot、present旧Rust replay
  基线0.005283042、inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。
- **离线数据已穷尽mirror camera可行路径**（非正交gauge/正交约束失败/重复材质不可配/无matrix/
  H非full exact/sky引擎拓扑不同）；继续需用户同意targeted capture(new view-proj matrix)
  或新数据；否则mirror178rows为已记录不可恢复缺口。

## 4. 下一步（需用户决定）

1. 若允许一次性targeted capture：读mirror view-proj matrix/pose或driver常量；即可继续mirror
   sky/reflected scene。不会自动抓帧。
2. 或提供新的mirror matrix/camera数据/允许的dump。
3. 动态inputs需engine per-racer state/POS cache等（R390审计negative）。
4. 同state真retail oracle：需用户同意才新抓帧。
5. 阶段2 inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 5. 证据

`build/recon/agent_round404/p4_hud/REPORT.md`、`orthonormal_fit_negative.json`、
`p4_rival/REPORT.md`、`lower_proto_audit.json`、`proto_lower.py`。
