# Round 407 交接：找到sub_4CA9F0投影精确顺序/中心CX1812.5,CY104；x87上游builder致x1–4ULP,y/rhw~30ULP未0ULP；无raw全等组未接mirror sky

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（true mirror camera已知但raw u32未exact；x87 builder/clip/UV/pano spec待闭；scene136未解），
阶段1/2 partial，阶段3强制，阶段5 **未开始**。present after仅target PASS后report-only。
maxGoalRounds=130，revision2，active/armed。**全程离线，无新抓帧、无retail进程。**

## 1. p4-hud mirror投影公式/中心/sub_4CA9F0精确顺序

- 反解用live rotation+pano raw24，FX−325.91259765625→CXmean1812.49998(range±4e-4),
  CYmean103.999985(±2e-4)→**CX1812.5,CY104.0**（不是162.5）；x/y都用same negative focal
  (flt5B0950=flt5B0954=−325.9126)，main则+h/−v。sub_4CA9F0顺序：v13/v15/v14=a4 dot
  ctxrot columns(f[15..23]); v19=(float)(1/v15); v6=double(flt5B0950)*v19;
  v7=double(flt5B0954)*v19*v14; x=(float)(v6*v13+flt680F98);
  y=(float)(v7+flt680F9C); rhw=v19,z=v15。
- 残差用真实pose+basis闭合d公式：mean2.37e-4px,max5.81e-4px,rhw1.3e-9；f32 bits仍有差：
  x约1–4ULP，y/rhw最多~30ULP（例x obs4509da42 vs4509da41；y42a0f9a2 vs42a0f994；rhw
  3a56bb39 vs3a56bb32）。原因不在投影块，而在上游sub_4CB1B0/sub_4CA730等用x87 FLD/FMUL/
  FSUB extended汇编构造a4 world vectors，闭合double公式差几ULP；要0ULP需逐指令复现x87
  builder。clip完整Sutherland-Hodgman尚未实现，upper/lower只验unclipped corners；spec
  upper/lower全0；pano spec非canonical garbage（如0xffffff00,0xfff0f000,0x778e6500，同位置
  duplicates有的0有的garbage）像uninitialized，不宜确定性生成；UV clipped为边插值未重推。

## 2. p4-next true-pose/focal原型复核

- upper69v/23tri mean.000166 max.000552px,rhw1.32e-9,dz8.18e-9,du6.3e-7,dv1.0(拓扑
  artefact)；lower69v/23tri mean.000226 max.001147px,rhw1.44e-9,dz8.31e-9,du1.0,dv3.74e-6。
  仍未按retail drawtrifan fan闭合topology/UV，pano spec等未处理。
- **没有可诚实逐word全等接入的组，不把近似当exact；未改retail_hud_formula_data.rs，未接入
  mirror sky rows0..41，总formula237不变**。

## 3. 最终状态与下一步

- workspace5237 passed、formula tests14；clippy/gates不变；present旧Rust replay基线
  0.005283042；inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，
  阶段5关闭。
- 下一轮：逐指令复现x87 world-vector builder(sub_4CB1B0/sub_4CA730等)，完整
  Sutherland-Hodgman clip、drawtrifan fan/flatten、UV/spec/pano字段，达raw u32 exact后再
  接入mirror sky；scene136未解；动态inputs/同state oracle仍需用户许可。

## 4. 证据

`build/recon/agent_round407/p4_hud/REPORT.md`、`projection_rounding.json`、
`p4_rival/REPORT.md`、`live_pose_prediction.json`。
