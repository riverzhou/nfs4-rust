# Round 396 交接：mirror viewport182=独立rear-view世界场景（非main HUD镜像）；sky42+reflected3D136+tail4+bezel2；mirror camera UNKNOWN

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（mirror viewport/rear camera未解；动态inputs需state；同state oracle需用户同意才新抓帧），
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target
PASS后report-only。maxGoalRounds=130，revision2，active/armed。**全程离线，无新抓帧、无retail进程。**

## 1. mirror viewport rows0..181不是main HUD镜像（三agent独立审计）

- 182rows/788v/972i/324tri，raw x/y全部在viewport[1380..2245]×[14..311]；0 mirror vertex
  命中main HUD任意vertex，0 row multiset等于main row；112/182 mirror rows有逐顶点渐变
  color(main214/221 uniform)；788/788 mirror vertex满足mirror depth law `z=0.2*(1-rhw)`
  (<1e-7)，mainHUD多为固定screen-space z/rhw不同投影。texture33类 top None31,110×30,
  167×15,158×14,166×11,192×11,185×8,111×6,184×6,183×5,122×4,125×4...；多数与main scene
  世界纹理同分布(主scene110=279)；4类126/130/173/207不在main scene(非HUD atlas)；与mainHUD
  纹理交集仅None，无slot0/219/217。states79/1/3/85/87...无mainHUD state75/76/77。18/182
  mirror rows与main scene某draw的(texture,UV序列,color序列)全同→同世界几何/材质经rear
  camera重投影。**mirror camera UNKNOWN**；mirror0..181源=rear-view scene snapshot，无main
  HUD变换。
- 分组：rows0..41=sky/far bg42draws/68tri（0..15纯color gradient，17..41 textured bg）；
  rows42..177=reflected3D scene136draws/248tri（33 texture classes,state23/7/6,fog/repeat/
  depthwrite）；rows178..181=tail/light sprites4draws/8tri，全为同一点(1898.65,75.94)的
  4v6i degenerate quads，slot21/slot16,state13 additive；rows182..183=bezel formula已接。
- p4-sky snapshot统计：nv/ni only (4,6)x92,(6,6)x50,(3,3)x40；flags23x95,7x41,6x25,2x16,
  13x4,10x1；all bbox clipped x1380..2245 y14..311；37个(tex,flags)组。mirror内部normalized
  duplicate groups=0。最窄优先级：1) tail4 rows178..181（同点degenerate，可能简单但当前无
  已证builder/公式）；2) sky42（需mirror camera/sky函数）；3) scene136（rear 3D世界重渲染，
  需mirror camera/reflection矩阵/各mesh+state，最难）。`draw_retail_hud_mirror` pass0现直接
  snapshot；若未来mirror_vertices(i)返回global raw可自动消费，无需lib/gfx改动。

## 2. 最终状态

- 无源码/测试变更，Round395状态保持：workspace5236 passed、formula tests13、main221/221
  formula、总233 formula-backed=main221+mirror2+tail10、present旧Rust replay基线0.005283042、
  inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。

## 3. 下一步（不新抓帧）

1. mirror tail4 rows178..181最窄可探；sky42需mirror camera/sky；reflected3D136最难（rear
   camera/reflection矩阵/各mesh state）。
2. 动态inputs需engine per-racer state/POS cache等。
3. 同state真retail oracle：不自动新抓帧，先征得用户同意。
4. 阶段2 inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 4. 证据

`build/recon/agent_round396/p4_rival/REPORT.md`、`mirror_rows_audit.json`、
`p4_hud/REPORT.md`、`mirror_disposition_evidence.json`、`p4_state/report.md`、
`p4_state/mirror_snapshot_audit.json`。
