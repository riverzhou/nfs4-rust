# Round 392 交接：slot219 atlas8条公式接入→78 formula-backed(main66+mirror2+tail10)；green grid18draws affine bit-exact但builder来源未知

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（剩main155 rows全none；动态inputs需engine state；同state oracle需用户同意才新抓帧），
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target
PASS后report-only。maxGoalRounds=130，revision2，active/armed。**全程离线，无新抓帧、无retail进程。**

## 1. slot219 atlas剩余8 rows全部公式接入（p4-next）

- 只改`retail_hud_formula_data.rs`+123/-7；新增`PANEL_ATLAS_UV_SECOND/THIRD`、
  `sub_4d2960_atlas_blocks(a1,a2,a3,a4)`，`main_vertices`新arms 1|167|178|189(second)和
  2|168|179|190(third)。映射：row1→6990 second(0,0,396,558)；row2→6991 third；row167→7156
  second(405,0,369,342)；row168→7157 third；row178→7167 second(3282,0,549,342)；row179→
  7168 third；row189→7178 second(0,1571,500,585)；row190→7179 third。
- second：v8=v9=27f32，按decompile生成四角cap16vertices，静态PANEL_ATLAS_UV_SECOND，全白,
  z0x37800080,rhw0x3f7fff00；third：从decompile第三段赋值读出second-block顶点重排
  `[1,4,7,2,13,8,11,14,3,2,13,12,7,6,9,8]`配PANEL_ATLAS_UV_THIRD；bottom panel rows189/190
  用a2=1571不可误用0。8rows共128vertices全部raw u32与snapshot/journal一致。新test
  `atlas_panel_rows_equal_journal_snapshot_6990_6991_and_friends`8rows vertices/indices逐word
  比较+6990首顶点/6991重排环坐标journal bits。formula tests**10 passed**；workspace
  **5233 passed/0 failed**；fullframe `fullframe_atlas.tsv` SHA337a4bfb…与Round391 cmp=0；
  sparse22/22,dense target/regression PASS；present report-only基线0.005283042/max111/
  diff37924/PSNR56.188884/alpha0。**累计78条 formula-backed draws=main66+mirror2+tail10**；
  剩main155 rows全none；atlas8用固定panel inputs/静态UV尚未动态从engine HUD layout取rect。

## 2. p4-hud green grid none rows3..20公式

- draws6992..7009 18×4v/6i color0xff005000 UV0。8竖线i=0..7 xL=30.25+47i,
  xR=xL+4.5,y81..522，verts(xL,81),(xL,522),(xR,522),(xR,81)；10横线j=0..9
  yBottom=105.25+44j,yTop=yBottom−4.5,x9..387，verts(9,yBottom),(387,yBottom),
  (387,yTop),(9,yTop)；**18/18 draws/72顶点bit-exact回代**。全color0xff005000,UV0,z/rhw标准；
  可用3组常量循环生成。**原版builder未定位**：p1 HUD caller counts无18/frame未归属候选，
  decompiled搜0xff005000 immediate无命中→只声称journal-data affine公式，不是code来源；
  尚未接入engine。剩none约137 white tiny quads未解。

## 3. 最终状态

- lead重跑`cargo test --workspace` **5233 passed/0 failed**；formula tests10；clippy
  engine/assets/memory+gfx rc0；fresh sparse22/22,dense target/regression PASS；present
  report-only基线不变；inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

## 4. 下一步（不新抓帧）

1. green grid rows3..20 affine formula可接下一批，但原builder code未定位，仅journal-data。
2. 剩none约137 white tiny quads未解；继续离线。
3. 动态inputs需engine per-racer state/POS cache等（R390审计negative当前不能接）。
4. 同state真retail oracle：不自动新抓帧，先征得用户同意。
5. 阶段2 inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 5. 证据

`build/recon/agent_round392/p4_rival/REPORT.md`、`p4_hud/REPORT.md`、
`p4_hud/green_grid_evidence.json`、`p4_rival/fullframe_atlas.tsv`。
