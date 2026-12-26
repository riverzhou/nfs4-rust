# Round 387 交接：HUD公式接入扩到30条（main18+mirror2+tail10）；p4-hud再解sub4D3A70 needle→已解释main28/221

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（HUD剩余builder、已解公式尚未动态接线/部分未接；同state oracle需用户同意才新抓帧），
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target
PASS后report-only。maxGoalRounds=130，revision2，active/armed。**全程离线，无新抓帧、无retail进程。**

## 1. HUD公式接入扩到30条（p4-next）

- 在Round386 7条基础上新增 **23条 formula-backed draws**：
  - sub_4D2960 panel-border16v四quad：main rows0,166,177,188→journal **6989,7155,7166,7177**(4)；
    全16v×4逐u32==snapshot。
  - sub_4D3950 speedo bg：row174→**7163**(1) rect2 quad逐u32一致。
  - sub_4D6080 damage bars outline/fill：rows180..187→**7169..7176**(8)；4行×2quad，初始fill
    宽度0，逐u32一致。
  - sub_4D09B0 start-light bg tail**7394**(4v/6i)；sub_4D0D20 start lights tail**7395..7402**
    (4列×white/tint,6 source verts→index[0,1,2,3,1,4,5,2]→8v)；sub_4D0C10 GO glow tail
    **7403**(4v/6i) 共10。
- `draw_retail_hud_main`对新增rows使用`main_vertices(row)`生成vertices/indices，其他snapshot
  不变；`draw_start_lights`原手工base/white/tint/glow数组全部替换成`tail_vertices(7394..7403)`，
  保留overlay origin/scale/texture/state顺序。只改`retail_hud_formula_data.rs`+`lib.rs`；
  未改gfx/snapshot原表。
- 现在main snapshot **18行formula-backed**+mirror2+tail10=**30条draw**。formula Rust tests **6 passed**
  （panels/speedo/damage逐word、tail10 journal证据）；外置audit tail10/10 0 mismatch。
  离线engine fullframe trace `fullframe_formulas.tsv`与Round386 trace **SHA256完全相同/`cmp=0`**
  （337a4bfb…），新增公式输出与snapshot/旧tail逐值逐顺序一致。
- **边界**：公式用本轮已验证固定输入（rect2/3/4,a2=1030.0,damage初始fill宽0,起跑灯固定颜色/
  4列）；尚未动态接`0x7CB0CC` POS缩放rect/实时speed a2/damage_i伤害输入。

## 2. p4-hud再解sub_4D3A70 speedo needle 7164(dark)/7165(red)

- 输入a1 rect=7CB0CC[2][1]=[y0=1755,x0=3381,y1=2151,x1=3827]（Round383 draw7163同
  BigSpeedometer rect），a2=speed=0（countdown clipped abs speed）→v8=.35,
  v2=.35*2π=2.1991148rad,cos−.5877853/sin.809017；decompile+float32步进v11=4.46,
  v12=3604,v13=1972.8，p0/p1/p2后dark y全部−1.0(flt599927=−1)red恢复base；
  7164 dark0xff202020、7165 red0xffff0000；两draw各3顶点(x,y)逐bit同journal。
  p1 4D3C7E/3CDE各263=1/frame对应两dword9E8014调用；sub_4D3950画7163 bg后以v10(speed)
  调用。**speedo全路径bg7163+needle7164/7165=3draws闭合**；已解释main→**28/221**
  （+7164/7165；但这两条公式尚未接engine，p4-next本轮接入的main18不含它们）。

## 3. p4-sky覆盖率审计（HEAD5a8370b时点）

- Round386运行时仅7 formula draws(main rows169..173 5+mirror rows182..183 2)；
  snapshot main216/221 rows0..168,174..220(1690v/844tris) all common state depth0/write0/
  alpha1/blend1/fog0, by tex none161/font30/atlas17/marker8；mirror rows0..181 snapshot182
  (788v/324tris)；hud_tail425=main221+mirror184+lensflare raw10+startlights handcoded10+
  formula7。solved-but-unwired at HEAD：damage8 rows180..187/panel4 rows0,166,177,188/
  speedo bg row174=13P0；tail startlight10已手写正确P1重构。上述13本轮p4-next已接入；
  p4-hud新needle2仍未接。审计快照为HEAD5a8370b，不覆盖后续并发改动。

## 4. 门禁

- lead重跑`cargo test --workspace` **5229 passed/0 failed**（含6 formula tests）；clippy
  engine/assets/memory+gfx rc0；p4-next fresh sparse **22/22 PASS**；fresh dense target PASS
  (10/10+12/12 integrity,both25401/eonly0/jonly0/neither3399,agreement1.0,pair_bad0,
  zmax1.607e-5,rhwmax1.996e-5)；dense regression PASS；present report-only target PASS后仍
  **MAE0.005283042/max111/diff37,924(0.457224%)/PSNR56.188884/alpha0**（等价重构）；
  inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。

## 5. 下一步（不新抓帧）

1. 把已解 sub_4D3A70 needle7164/7165 公式接入engine（rows175/176）—当前仍未接。
2. 动态化公式输入：0x7CB0CC POS缩放rect、实时speed a2、damage_i；目前为固定输入。
3. 剩余HUD main rows；marker8等仍snapshot。
4. 同state真retail oracle：不自动新抓帧，先征得用户同意。
5. 阶段2 inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 6. 证据

`build/recon/agent_round387/p4_rival/REPORT.md`、`p4_hud/REPORT.md`、`p4_state/report.md`、
`p4_rival/fullframe_formulas.tsv`、`p4_hud/needle_evidence.json`、`p4_state/snapshot_audit.json`。
