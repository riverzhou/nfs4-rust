# Round 395 交接：map-route 136 loop + finish bar公式接入→main HUD 221/221全公式；总233 formula-backed

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（mirror viewport182仍snapshot；动态inputs需engine state；同state oracle需用户同意才新抓帧），
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target
PASS后report-only。maxGoalRounds=130，revision2，active/armed。**全程离线，无新抓帧、无retail进程。**

## 1. p4-hud draw7146 finish bar完全解

- 不是closure；中心=sub4DBA60(VRoad0.ref x,z)=(94.249214,189.26543)（等同route首点c0）；
  方向=VRoad0.right(x,z)=(-.6015625,-.78125)经rotate flt81A574/−.56494647,570/.8251276→
  v104=.984481551,v80=−.055001391；端点=center±flt_599C83(10.0)*(v104,v80)→
  (104.09403,189.81544),(84.404396,188.71541)，journal7146 centerline endpoints float32 bits
  [1120940069,1128124609,1118359309,1128052517]全相等；半长10*.9860168=9.86017→全长19.7203=
  journal19.72；宽4.5/colorffffff/UV0/state75同。原版代码sub4DC790 lines481-504:
  sub4DBA60(VRoad0)→读dword64F1A4+36/+44 right.x,z→rotate→v51..54=center±flt599C83*v104/v80。
  →136 route segments(VRoad every8,R394)+draw7146 finish bar=137/137全部源闭；width/color/
  state known。

## 2. p4-next map-route136 loop rows21..156 + finish bar row157全部接入engine

- 只改`retail_hud_formula_data.rs`+278/-4；新`MAP_ROUTE_VROAD_XZ`：VRoad ref_pt.x/z
  indices0,8..1080原始f32 bits（源vroad.json，仅存track数据136点，不存snapshot顶点）。
  `map_route_centers`：sub4DC260 normalize必须两阶段f32（先f32(x+P)再*C，z同），否则8
  centers/40 xy words错；sub4DC790 rotate/scale用f64 extended intermediates→f32 assignments。
  `map_route_loop` row21..156：centers相邻，dx/dy/len/ox/oy全f32，`ox=(-dy/len)*2.25,
  oy=(dx/len)*2.25`，vertices c0+o,c1+o,c1−o,c0−o；WHITE/UV0/default z/rhw/4v6i。
  **1088 xy words 0 mismatch,0ULP**。`map_route_finish_bar` row157：center=c0
  （0x42bc7f99,0x433d43f3）；rotate VRoad0.right rx=-.6015625 rz=-.78125→v104 0x3f7c06fc,
  v80 0xbd614924；plus/minus=center±10*(v104,-v80) bits与journal centerline全等；同ribbon
  半宽2.25得4vertices与row157 snapshot逐word equal。bar不是loop closure。
- tests新增loop test(rows21..156对snapshot逐word,sum544v,首末bits)、finish bar test(4角bits)；
  formula tests**13 passed**；workspace **5236 passed/0 failed**；fullframe_route SHA337a4bfb…
  与Round393 cmp=0；sparse22/22,dense target/regression PASS；present report-only基线
  0.005283042/max111/diff37924/PSNR56.188884/alpha0。**main HUD 221/221全部formula rows；
  总计233 formula-backed draws=main221+mirror2+tail10**。

## 3. 最终状态

- lead重跑`cargo test --workspace` **5236 passed/0 failed**；formula tests13；clippy
  engine/assets/memory+gfx rc0；fresh sparse22/22,dense target/regression PASS；present
  report-only基线不变；inventory5618 verified+751 oos+0 untouched，purepartial0。
  mirror viewport182 rows仍snapshot；动态inputs尚未接；阶段4仍partial，阶段5关闭。

## 4. 下一步（不新抓帧）

1. main HUD main221/221全公式；mirror viewport182 rows仍snapshot，tail10 formula、mirror2
   formula、main lensflare10 datatable；mirror剩最大HUD缺口，可下一轮离线追。
2. 动态inputs需engine per-racer state/POS cache等（R390审计negative当前不能接）。
3. 同state真retail oracle：不自动新抓帧，先征得用户同意。
4. 阶段2 inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 5. 证据

`build/recon/agent_round395/p4_rival/REPORT.md`、`p4_hud/REPORT.md`、
`p4_hud/finish_bar_evidence.json`、`p4_rival/fullframe_route.tsv`。
