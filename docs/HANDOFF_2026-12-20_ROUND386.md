# Round 386 交接：HUD公式真正接入engine（sub4D4490/4C00/5B60→main7158–7162/mirror7392–7393）；start-light tail7394–7403全部闭合

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（HUD剩余builder；同state oracle需用户同意才新抓帧），阶段1/2 partial，阶段3强制，
阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target PASS后report-only。
maxGoalRounds=130，revision2，active/armed。**全程离线，无新抓帧、无retail进程。**

## 1. HUD公式真正接入engine（p4-next）

- 新增`crates/nfs4-engine/src/retail_hud_formula_data.rs`：
  - `sub_4d4490_quads()` → journal main **7158–7160**（main snapshot rows169–171）
  - `sub_4d4c00_needles(1030.0)` → main **7161–7162**（rows172–173）
  - `sub_4d5b60_bezels()` → mirror **7392–7393**（mirror rows182–183）
- 生成 raw `[u32;8]` 顶点+indices，保留原 UV/color/z/rhw/position；`lib.rs`声明mod并在
  `draw_retail_hud_main`/`draw_retail_hud_mirror`仅当对应row公式返回Some时使用生成vertices/
  indices，其他HUD row仍走原snapshot（texture/state/order仍原DRAWS metadata与循环控制）；
  snapshot被替换7行保留作证据基准但运行时vertices/indices不再使用。
- 4新测试全过：生成vertices+indices对snapshot对应行逐u32全等；显式journal证据words：
  7158–7160矩形边界/共享边/UV/color，7161 dark0xff202020 y−1、7162 red0xffff0000/三顶点bits，
  7392/7393 bezel首末角及24个索引；非替换rows返回None。
- 离线fullframe trace确认公式draw出现：main HUD `hud_tail draw448..452`（3 tex219 quad+
  dark/red needle），mirror `draw682/683`（tex263 bezel），坐标/UV/color/state与snapshot一致。
- **边界**：sub_4D4C00输入a2=1030.0是journal输出反推精确数值，上游racer/state动态接线未完成；
  其他rect3/rect4/常量/UV/color模板已证。

## 2. p4-hud start-light tail补齐

- sub_4D09B0 p1caller0x4D0AC6 count160=1/frame背景 **draw7394**：
  rect x0=4.5*224=1008,y0=4.5*144=648,x1=4.5*(flt_59979B192+224)=1872,
  y1=4.5*(flt_59979F48+144)=864；color/uv为0x5BA334 .data初值0xff000000/uv0,z/rhw标准→
  journal7394 4v全bit-exact；p1 args0x5ba334/0x5ba354对上。
  sub_4D09B0随后sub_4D0D20(224,144)+48步长×4→8lights；然后sub_4D0C10。
- sub_4D0C10 p1caller0x4D0D05 count160 GO灯 **draw7403**：a1=0xa0ff0000(4顶点color),
  a2=72,a3=308,a4=136→v9=1386,v10=612,v7=v8=324→rect[1386,612,1710,936]；UV .data初值
  (0,0)(1,0)(1,1)(0,1)→journal7403 4v xy/color/uv全bit-exact。
  →加Round385 8lights，**start-light tail7394..7403十draws全部闭合**（tail415内，不属
  main221）；main221仍**26/221**。

## 3. 门禁

- `cargo test --workspace` **5227 passed/0 failed**（含4新公式tests，p4-next full log；lead
  重跑同5227）；clippy engine/assets/memory+gfx rc0；fresh sparse **22/22 PASS**；fresh dense
  target PASS(10/10+12/12 integrity,both25401/eonly0/jonly0/neither3399,agreement1.0,
  pair_bad0,zmax1.607e-5,rhwmax1.996e-5)；dense regression PASS；present report-only target PASS后
  仍**MAE0.005283042/max111/diff37,924(0.457224%)/PSNR56.188884/alpha0**（等价重构，未用present
  选参）；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。

## 4. 下一步（不新抓帧）

1. HUD剩余builder/公式接入；已接入7条公式draw，main仍26/221；snapshot其他行仍保留。
2. 同state真retail oracle：不自动新抓帧，先征得用户同意。
3. 阶段2 inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 5. 证据

`build/recon/agent_round386/p4_rival/REPORT.md`、`p4_hud/REPORT.md`、`p4_rival/our_fix.patch`、
`p4_rival/unit_formula.log`、`p4_rival/dense_target.log`、`p4_rival/present_compare.json`。
