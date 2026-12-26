# Round 401 交接：mirror pano H精化仍未full raw exact（rhw1ULP/spec interior aux阻断）；H→camera非线性分解不一致；camera仍UNKNOWN

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（mirror camera未知/mirror178rows snapshot；动态inputs/同state oracle需用户同意才新抓帧），
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target
PASS后report-only。maxGoalRounds=130，revision2，active/armed。**全程离线，无新抓帧、无retail进程。**

## 1. p4-next H精化/字段来源

- 原H forward：x0/42 mismatch0ULP,y0/42 0ULP,rhw26/42 mismatch max1ULP(rows32..40,row41
  exact)，z=f32(.2*f32(1-rhw))42/42 exact。重拟合：仅从24 interior exact lattice+raw rhw
  重解H第三行→rhw mismatch26降到15/42 max1ULP，但改第三行破坏x/y分母一致性不能成单一有效H；
  joint三行LS→x0 mismatch,y21/42 max2ULP,rhw15/42 max1ULP更差。**未找到任何单一H/运算
  顺序使x,y,rhw42/42全exact**。
- specular：19/42非0，9种非零raw值ffffff00,fff0f000,778e6500,712a3200,19cd00,1043300,
  712afb00,53a3300,19cb00；interior rows34..39也有非零spec且与同纹理main92 raw不同(例
  mirror34 [0,ffffff00,fff0f000,778e6500] vs main92 [778e6500,ffffff00,0480cb00,766b3c00])；
  像auxiliary/uninitialized Rvx字，无H/颜色线性关系可生成。UV10/42非0/1位于clipped
  rows32/33/40/41可能需clip插值，但interior spec已阻断full raw exact。→未接入mirror
  rows32..41，总formula237不变；H仅pano plane不冒称universal camera。

## 2. p4-hud H分解camera失败

- H2_y=+.126159504 == -main.forward.y(main state -.126159668)→mirror forward y符号相反支持
  yaw+π/镜像反射；H0_lat=-325.912548=focal(负→水平flip)线索。但用engine sky::strip_project
  完整公式(sky.rs)对H9系数非线性LS(未知F,cam_y,right/up/forward单位basis,多初值含yaw+π
  main basis)最好cost865.26,H系数最大残差17.53；得F≈−343.44,cam_y≈−2801.9非物理,
  |up|≈1.306，其他初值更差→不能一致分解可信camera。H_world对pano x/y/rhw exact有效但
  camera basis/focal/universal mirror camera仍UNKNOWN；未用其预测upper/lower。下一步先
  main sky已知main camera/focal/basis校准sky::strip_project，再联合upper/lower多平面拟合，
  或live读mirror view-proj矩阵（不新抓帧）。

## 3. 最终状态

- 无源码/测试变更，Round397-400状态保持：workspace5237 passed、formula tests14、总237
  formula-backed=main221+mirror6+tail10、mirror剩余178rows仍snapshot、present旧Rust replay
  基线0.005283042、inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

## 4. 下一步（不新抓帧）

1. mirror camera仍UNKNOWN；先用main sky已知main camera/focal/basis校准sky::strip_project，
   再联合upper/lower多平面拟合，或live读mirror view-proj矩阵（不新抓帧）。
2. pano H目前无法full raw exact：rhw1ULP+interior spec/UV aux字无公式。
3. 动态inputs需engine per-racer state/POS cache等。
4. 同state真retail oracle：不自动新抓帧，先征得用户同意。
5. 阶段2 inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 5. 证据

`build/recon/agent_round401/p4_rival/REPORT.md`、`pano_exact_attempt.json`、
`p4_hud/REPORT.md`、`h_decompose_negative.json`。
