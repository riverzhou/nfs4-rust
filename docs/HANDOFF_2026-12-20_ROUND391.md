# Round 391 交接：FFN640解码slot0_font全部30 draws并接入→70 formula-backed draws（main58+mirror2+tail10）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（font文本内容固定、动态inputs未接、剩余snapshot163rows、同state oracle需用户同意才新抓帧），
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target
PASS后report-only。maxGoalRounds=130，revision2，active/armed。**全程离线，无新抓帧、无retail进程。**

## 1. slot0_font全部30条main HUD draws反推并接入（p4-next）

- 改动仅`retail_hud_formula_data.rs` +161/-4；slot0 atlas UV cell与`DATA/GAMEART/640.FFN`
  字形记录全部精确匹配，解码30条文本：`LAP`,`/2`,`1`,`TIME`,`0:00.00`,`1:33.18`,`N`,
  `Engine`,`Steering`,`Body`,`Suspension`,`POSITION`;`Wild 1`,`Sleepy`,`Gotcha`,`Bully`,
  `Scream`,`Bogey`,`Ace`,`River`;8组`------------`;`/8`,`8`。`Wild 1` UV仅5 glyph但必须计
  space advance=6才能把最后`1`推到正确x=135.0（space不产quad）。
- FFN现有解析器忽略的两字节实际是bearing：`u:i8` signed x bearing `x0=pen+(u as f32)*scale`,
  `pen+=advance*scale`；`v:u8` y offset `y0=base_y+v*scale`；`x1=x0+w*scale`,`y1=y0+h*scale`;
  UV=`atlas x,y,x+w,y+h`/256。尺度发现：2.7样式实际f32 bits**0x402cccc0=2.699996948**
  （不是字面2.7f32）；2.25=0x40100000,4.5=0x40900000。每顶点raw `[x,y,z=0,
  rhw=0x3f7fff58,color,spec=0,u,v]`；索引每glyph quad `[b,b+1,b+2,b,b+2,b+3]`。
- 新`FFN640_GLYPHS`(42字符度量)、`FFN640_DRAWS`(30 row文本/pen/base/scale/color)、通用
  `ffn640_text(row)`；`main_vertices`增加rows**191..=220**分支，生成替代snapshot；不改
  lib.rs/gfx/snapshot数据表；其它HUD rows仍snapshot。**累计70条 formula-backed draws=
  main58(前28+font30)+mirror2+tail10**。新test`font_rows_equal_journal_snapshot_7180_to_7209`：
  30行/804vertices/402tris/201glyph quads生成raw与snapshot逐u32相等，含7180 LAP、7192 Wild1、
  dash颜色等journal证据bits。formula tests**9 passed**；full workspace **5232 passed/0 failed**；
  fullframe `fullframe_font.tsv` SHA337a4bfb…与Round389 cmp=0；fresh sparse22/22、dense
  target/regression PASS；present report-only基线0.005283042/max111/diff37924/PSNR56.188884/
  alpha0。**边界**：字形生成与FFN度量通用化，但30条文本内容/布局参数仍是journal该帧固定值；
  尚未根据实时车手名单/圈速/损伤动态改变文本或颜色。

## 2. p4-hud slot219 atlas剩余8 rows

- rows1–2,167–168,178–179,189–190→journal6990/6991,7156/7157,7167/7168,7178/7179=4 panel×
  2后续pass，全为sub_4D2960同函数三段：第一段border(none已解)，第二段改texture
  dword7CB094→0x5BA854 atlas；第三段0x5BAA54 atlas。p1三call sites4D2B9B/2D35/2F01各
  1052=4×263→12draws/frame=4×3吻合。**second block 16顶点公式**（v8=27,v9=27,
  v10=a6?72:27;a1..a4=panel x0,y0,w,h）：(a1,a2),(a1+27,a2),(a1+27,a2+27),(a1,a2+27),
  (a1+a3−27,a2),(a1+a3,a2),(a1+a3,a2+27),(a1+a3−27,a2+27),(a1+a3−27,a2+a4−27),
  (a1+a3,a2+a4−27),(a1+a3,a2+a4),(a1+a3−27,a2+a4),(a1,a2+a4−27),(a1+27,a2+a4−27),
  (a1+27,a2+a4),(a1,a2+a4)。回代4 panel rect→16/16(x,y) journal bit-exact；color全ffffffff；
  UV .data静态。second-block4条(6990/7156/7167/7178)已bit-exact尚未接engine；
  third-block4条同函数未逐位重算(next easiest)。无源码改动。

## 3. p4-sky覆盖审计（HEAD3d0ba58时点）

- main formula-backed28/221 rows：markers158..1658,panel0/166/177/1884,tach169..1713,
  needles172..1732,speedo bg1741,needle175..1762,damage180..1878=156v/228i/76tris；
  remaining snapshot193=none155 rows3..157,slot0_font30 rows191..220,atlas8 rows1..2,
  167..168,178..179,189..190=1552v/2328i/776tris all common depth0/write0/alpha1/blend1/
  cull0/fog0。Round391 font30已接入→snapshot剩163=atlas8+none155。mirror formula2/184
  (bezel182..183)，viewport182 snapshot；tail startlights10 formula、main lensflare10
  datatable；trace hud_tail425。

## 4. 最终状态

- lead重跑`cargo test --workspace` **5232 passed/0 failed**；formula tests9；clippy
  engine/assets/memory+gfx rc0；fresh sparse22/22,dense target/regression PASS；present
  report-only基线不变；inventory5618 verified+751 oos+0 untouched，purepartial0。
  阶段4仍partial，阶段5关闭。

## 5. 下一步（不新抓帧）

1. 接入slot219 second-block4条已bit-exact draws（rows1,167,178,189?以证据为准），并补
   third-block4条同函数逐位确认；随后只剩none155 rows。
2. 动态化仍缺engine per-racer state；font文本目前固定本帧。
3. 同state真retail oracle：不自动新抓帧，先征得用户同意。
4. 阶段2 inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 6. 证据

`build/recon/agent_round391/p4_rival/REPORT.md`、`font_draw_params.json`、`p4_hud/REPORT.md`、
`sub4D2960_atlas_evidence.json`、`p4_state/snapshot_audit.json`。
