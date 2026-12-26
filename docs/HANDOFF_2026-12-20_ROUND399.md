# Round 399 交接：mirror camera/projection tracked negative（sky homography秩亏/重复billboard不可配；full.bin只有main projection）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（mirror camera未知/mirror178rows snapshot；动态inputs/同state oracle需用户同意才新抓帧），
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target
PASS后report-only。maxGoalRounds=130，revision2，active/armed。**全程离线，无新抓帧、无retail进程。**

## 1. p4-hud sky lattice→mirror homography拟合失败

- mirror pano rows32..41 vs main sky90..99 texture顺序与nv序列完全相同
  [6,3,4,4,4,4,4,4,3,6]；内部6quads(main92..97↔mirror34..39)UV同四角→24对对应点。
  Affine fit residual mean6.718px max13.676→非仿射/水平镜像；DLT homography拟合24点3.8e-5
  但点全在两水平线(y532.56/943.64)秩亏；将H映射全42 main pano顶点到mirror nearest
  mean2.543px max21.575，仅32/42<.1px→无效拒绝。
- Upper rows1..15 UV不同/颜色不同，末两条nv(6,3)vs(3,6)→clipping不同无法index对；
  lower main74..89(16) vs mirror17..31(15) nv序列mismatch(只同solid0xff667573)→无法对。
  sky homography无confirmed correspondence；camera/basis/flip仍UNKNOWN。下一步需upper/lower
  unclipped interior lattice对非线性拟合sky::strip_project，或live读view-proj matrix
  （不新抓帧本轮不做）。

## 2. p4-next独立mirror camera/projection tracked negative

- 严格ordered signature `(texture,UV顺序,color顺序,nv,ni)`命中10条mirror scene rows；
  其余重复材质/billboard模板一对多：mirror rows134–136/tex168→main rows382,383,669；
  rows152,154/tex116→9 main候选；rows153,155/tex115→9候选；重复灯/广告牌不能作stereo
  correspondences，错配会拟合垃圾矩阵。
- full.bin找到main projection struct VA0x5b0900 fields focal=1446.825927734375,-focal,
  cx=1920,cy=1080；focal仅此一处；main camera basis多处重复均main朝向；sign-flipped basis
  搜索只命中普通3×3旋转表，无coherent mirror pose。mirror VBO raw records只有顶点+metadata，
  无producer matrix/camera参数；pairfinal_state/gstate_frame1435只有单个main camera pose，
  无mirror camera slot。engine sky layers可接受camera参数但无存储的mirror camera实例；
  draw_live_mirror旧启发式非retail公式不能回填snapshot。→无可靠main→mirror顶点变换可接。

## 3. 最终状态

- 无源码/测试变更，Round397/398状态保持：workspace5237 passed、formula tests14、总237
  formula-backed=main221+mirror6+tail10、mirror剩余178rows仍snapshot、present旧Rust replay
  基线0.005283042、inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

## 4. 下一步（不新抓帧）

1. mirror camera仍UNKNOWN；剩余静态路线仅 upper/lower unclipped interior lattice 非线性拟合
   sky::strip_project，或重复尝试不同correspondences（风险高）。
2. rear-view scene136 无镜像camera不可重建。
3. 动态inputs需engine per-racer state/POS cache等。
4. 同state真retail oracle：不自动新抓帧，先征得用户同意。
5. 阶段2 inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 5. 证据

`build/recon/agent_round399/p4_hud/REPORT.md`、`mirror_sky_homography_negative.json`、
`p4_rival/REPORT.md`、`mirror_camera_search.json`。
