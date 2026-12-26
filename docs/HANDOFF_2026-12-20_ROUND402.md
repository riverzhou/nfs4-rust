# Round 402 交接：mirror camera有物理一致候选（预测upper/lower角点mean.39/max.696px <1px）；engine main sky仅coverage-class近似

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（mirror camera候选仍非bit-exact；main sky非raw exact；动态inputs/同state oracle需用户同意），
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target
PASS后report-only。maxGoalRounds=130，revision2，active/armed。**全程离线，无新抓帧、无retail进程。**

## 1. p4-hud校准sky::strip_project并恢复候选mirror camera

- 纠正之前误用CY=1200：sky.rs实际 CLOUD_CY_4K=1020(CX1920)。用main camera basis
  (gstate1435/pairfinal同)focal1446.825927734375算main pano interior92..97(i=1..6)：
  x max2.2e-3px,y同量级,rhw max1.3e-9→公式/参数正确(f32 rounding)。R400 H用y=1200约定，
  需`H1'=H1−180*H2`对齐CY1020。
- 用sky::strip_project方程对mirror pano H自由basis LS：残差0.0006 on H；得物理一致解：
  F=-325.91254800114984(负=focal水平flip),cam_y=8.616673621133717,
  right=[-11.26309324,0.04161209,-20.30038561],
  up=[2.32665124,-1.34655414,-1.29365961],
  forward=[-0.87409153,0.12615945,0.46897715],CX=1920,CY=1020。
  用该解预测mirror upper/lower的lattice角点→落viewport内各14/14点，与journal最近距离
  mean0.3903px max0.6964px(全<1px；残差来源H只8位小数)。另一同精确拟合H的gauge解
  (r[6.195,.0416,9.173],u[2.664,-1.416,-1.793],f[-.8053,.12616,.57924])预测upper/lower
  inside0点→被upper/lower law排除。→upper+lower+pano三平面选出一支物理mirror camera set；
  mirror camera从UNKNOWN到**有可用统一投影参数**(仍未能bit-exact;0.7px;未做clip插入顶点
  完整生成/scene136)。下一步full precision H+upper/lower联合LS精修到f32级，再跑完整
  sky clip。

## 2. p4-next核验engine sky.rs对retail main sky只是coverage-class近似

- 用engine fullframe trace sky group draws0..99(178条tris与journal逐draw三角数一致)逐triangle
  与journal raw vertices xy最近配对全字段比较：backdrop0 exact；upper1..15 n69 max|dx|.00244px,
  dy.00528,dz4e-9,drhw5.54e-9,duv1.0,color/spec mismatch0；cloud16..73 n312 max dx.000488,
  dy.000145,dz6.4e-8,drhw4.99e-9,duv2.86e-6；lower74..89 n75 max dx.00244,dy.00854,dz3.7e-9,
  drhw4.4e-9,duv8.23e-6；panorama90..99 n54 max dx.00244,dy.00214,dz4.7e-9,drhw3.7e-9,
  duv5.03e-6,color0,**spec mismatch24 trace-vertex occurrences**。worst xy draw89 .00856px,
  88 .00830,14 .00528,15 .00466,97 .00247。
- upper UV max差=1.0：engine固定canonical UV corners，journal upper varnoncanonical UV真实
  属性差；pano部分顶点非零raw spec而engine sky全部spec0；color ARGB全一致；cloud最接近仍
  ~.0005px。原因：strip_project常量/顺序(SKY_STRIP_X0/W,shift,top/bottom,focal,camera
  basis)近似+可能x87 extended；upper UV/pano spec是原始字段来源问题非简单常数微调。
  **无把握提出main sky bit-exact代码修正，本轮未改源码**。因main sky公式本身非exact，不能
  作已校准模型推导mirror camera；mirror camera/H仍候选，pano未接入。

## 3. 最终状态

- 无源码/测试变更，Round397-401状态保持：workspace5237 passed、formula tests14、总237
  formula-backed=main221+mirror6+tail10、mirror剩余178rows仍snapshot、present旧Rust replay
  基线0.005283042、inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

## 4. 下一步（不新抓帧）

1. 用full precision H+upper/lower联合LS精修mirror camera到f32级，再跑完整sky clip/upper/lower
   生成；仍非bit-exact，不冒称verified。
2. engine main sky非raw exact：strip_project常量/顺序、upper UV、pano spec需进一步数据。
3. 动态inputs需engine per-racer state/POS cache等。
4. 同state真retail oracle：不自动新抓帧，先征得用户同意。
5. 阶段2 inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 5. 证据

`build/recon/agent_round402/p4_hud/REPORT.md`、`mirror_camera_recovery.json`、
`p4_rival/REPORT.md`、`sky_exact_audit.json`。
