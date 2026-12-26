# Round 393 交接：green grid rows3..20 journal-affine接入→96 formula-backed(main84+mirror2+tail10)；剩余137 none为连续map-route折线带

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（剩main137 none未解；动态inputs需engine state；同state oracle需用户同意才新抓帧），
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target
PASS后report-only。maxGoalRounds=130，revision2，active/armed。**全程离线，无新抓帧、无retail进程。**

## 1. green grid rows3..20公式接入（p4-next）

- 只改`retail_hud_formula_data.rs`+71/-4；新`green_grid_affine(row)`：8条竖线i=0..7
  `xL=30.25+47*i`,xR=xL+4.5,y81..522，verts(xL,81),(xL,522),(xR,522),(xR,81)；10条横线
  j=0..9 yBottom=105.25+44*j,yTop=yBottom−4.5,x9..387，verts(9,yBottom),(387,yBottom),
  (387,yTop),(9,yTop)；全color0xff005000,UV0,spec0,z0x37800080,rhw0x3f7fff00；
  indices[0,1,2,0,2,3]。`main_vertices`增加3..=20分支；生成4v/6i,texture class仍0=None。
  代码注释明确**仅journal-data affine拟合，retail builder代码/出处未定位，不声称
  decompile-verified**。新test`green_grid_rows_equal_journal_snapshot_6992_to_7009`每row
  vertices/indices逐word==snapshot,sum72vertices+6992四角/6999 xR0x43b5e000/7000四角/7009
  bottom/top journal bits。formula tests**11 passed**；workspace **5234 passed/0 failed**；
  fullframe `fullframe_grid.tsv` SHA337a4bfb…与Round392 cmp=0；sparse22/22,dense target/
  regression PASS；present report-only基线0.005283042/max111/diff37924/PSNR56.188884/alpha0。
  **累计96条 formula-backed draws=main84+mirror2+tail10**；剩main137全部none rows21..157。

## 2. p4-hud剩余137 none rows21..157分析

- draws7010..7146，137 draws全部texNone/state75/4v6i/color0xffffffff/UV0；每quad短边
  4.49997..4.50003px，中线center0=(v0+v3)/2,center1=(v1+v2)/2：前136段首尾连续gap0，
  仅最后index136 closure gap9.86、长19.72；整体138点连续曲线，mean段长7.768 min6.913；
  bbox x84.40..369.93,y129.98..492.05→**一整类连续 map-route 折线带(width4.5)，不是小矩形
  集合**。可数据化归约为centerpoints[0..137]+width4.5（137segments→138pt），但未找到常量
  公式/builder：p1 HUD caller counts无137/frame量级；full.bin first-vertex pair hits仅3个已知
  staging副本(0xaa744f8,0x10040b00,0x1db36c81)，first center point无hit→源point array未定位，
  可能runtime map projection。本轮不声称bit-exact；未接engine。剩137 rows为snapshot。

## 3. 最终状态

- lead重跑`cargo test --workspace` **5234 passed/0 failed**；formula tests11；clippy
  engine/assets/memory+gfx rc0；fresh sparse22/22,dense target/regression PASS；present
  report-only基线不变；inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

## 4. 下一步（不新抓帧）

1. 剩余137 none rows = map-route band; 需定位runtime map projection/centerpoints源阵列/公式；
   目前只有journal-data可归约centerpoints+width未接。
2. 动态inputs需engine per-racer state/POS cache等（R390审计negative当前不能接）。
3. 同state真retail oracle：不自动新抓帧，先征得用户同意。
4. 阶段2 inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 5. 证据

`build/recon/agent_round393/p4_rival/REPORT.md`、`p4_hud/REPORT.md`、
`p4_hud/white_route_evidence.json`、`p4_rival/fullframe_grid.tsv`。
