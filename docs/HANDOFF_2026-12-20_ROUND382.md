# Round 382 交接：pipeline448 depth-bias= lens flare sprites并自动启用engine mirror4；HUD panel-border第三类builder bit-exact；用户叫停重复抓帧

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（main lens flare10缺失/old draw_lens_flare不等retail；同state真retail oracle待既有RDC离线验证），
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target
PASS后report-only。maxGoalRounds=130，revision2，active/armed。

## 0. 用户叫停重复抓帧

- p1为找同state真retail capture逐tick探测多个menu-settle，用户指出“怎么在不停的抓帧？？？”。
- 已立即发送停止指令并taskkill残留nfs4.exe/renderdoccmd，确认无残留；**不再启动任何自动
  抓帧/探测**。已有证据保留；p1在叫停前`probe_m5.5/best.json`显示tick559 positions与
  pairfinal maxdiff=0.0并已保存`retail_sync/tick559_menu5.5_run/retail_sync.rdc`3,280,445B，
  但未完成verify/counts，不再自动重试。以后若需新抓帧先征得用户同意。

## 1. pipeline448 depth-bias draws身份确认（p4-next+p4-sky）

- 14条draw (465–474,530–533)对应journal **lens flare/sun glow sprites** draws6979–6988
  （主视图5对）、7388–7391（mirror2对）：texture slot21 `SFX.FSH glw3`32² /slot16 `glw0`
  64²；每draw6顶点同屏幕点退化quad、成对中心相同；RDC DeviceMemory107 stride40真实顶点与
  journal x/y/z/rhw/U/V最大差2.575e-5，14/14 identity；真capture image1163/1119 RGBA SHA=
  journal slot21/slot16。顺序：前10在主视图rival206 draw6978后HUD main6989前；后4在
  mirror_tail末尾bezel7392前。state73/74 key4=1 depthtest,key106=0 zwriteoff,key10=2 alpha
  blend,key104=1 additive；真retail539draw只有这14条该状态组合且只有pipeline448。
- engine mirror4已由retail_hud_mirror_data::DRAWS绘制(trace hud_tail draws668–671 handle261/262
  state组合唯一4draw/8tris)；main10 engine尚无路径(retail_hud_main_data从6989起;old
  draw_lens_flare仅4单层quad/depth_test false/MMNU plag glow，不等retail5pair双层/
  depthtest on/writeoff/additive)。

## 2. gfx自动depth-bias启用（p4-sky）

- 新增纯helper `retail_depth_bias_enable(state)=state.depth_test && !state.depth_write &&
  state.alpha_blend && state.blend_mode==2`；`ThrashDriver::view_state_key()`自动把
  depth_bias_enable=explicit||helper；Renderer dynamic默认constant **−1.0**,slope0,clamp0
  （真capture chunks1685/1833；1709/1845归0）。现有engine mirror4星芒自动走pipeline变体；
  dense target/regression/sparse PASS、workspace **5222 passed**、present report-only仍
  MAE0.005283042/max111/diff37924/PSNR56.188884/alpha0（行为无可见变化）。main10缺失/
  draw_lens_flare重建为下一缺口。
- clippy模块modulo-one预存lint因重编译触发，改成if frame==MAX_FRAMES_IN_FLIGHT归0等价，
  gfx clippy rc0。

## 3. HUD第三类builder panel border闭合（p4-hud）

- sub_4D2960 p1caller0x4D2B9B/4D2D35/4D2F01各1052=4×263，arg0=4,arg1=0x5BA654/5BA854/
  5BAA54 →journal main4个16v/24i texNone面板框 draws6989,7155,7166,7177。v8=v9=v11=27;
  v10=(a6?72:27);4quad inset/top/mid/bottom16verts；反演输入6989=(0,0,396,558,1),
  7155=(405,0,369,342,1),7166=(3282,0,549,342,0),7177=(0,1571,500,585,1)→f32回代
  4/4 draws全16/16 (x,y) bits相等。colors q0=a5(0x2f007f00/0x5f10063f/0xff100020/
  0x5f10063f),q1-3=.data静态0xff100020；UV全0,z0x37800080,rhw0x3f7fff00;
  flt_7CB07C=72,080=27,084=27。**首个整draw16/16顶点bit-exact公式**；已解释
  **20/221** main draws(marker8+damage8+panel4)。

## 4. 最终状态

- 本轮仅gfx `thrash.rs/renderer.rs`改动（自动depth-bias + modulo-one等价改写）；
  `cargo test --workspace` **5222 passed**；gfx clippy rc0；p4-sky dense/sparse/PASS
  present不变；inventory5618 verified+751 oos+0 untouched、purepartial0。阶段4仍partial，
  阶段5关闭。

## 5. 下一步（不再自动抓帧，先离线分析）

1. **离线验证已有** `retail_sync/tick559_menu5.5_run/retail_sync.rdc`（probe maxdiff0.0）：
   verify PASS后比较counts是否journal3515/1740/非rival4645；若匹配，提取present PNG做真同state
   report-only。若需新抓帧必须用户同意。
2. **main lens flare10缺失**：重建draw_lens_flare为retail 5对双层glw3/glw0 depthtest on/writeoff
   additive state73/74，再通过retail_depth_bias_enable自动dynamic bias。mirror4已命中。
3. HUD其余builder/static208继续；已解释20/221 main draws。
4. 阶段2 inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 6. 证据

`build/recon/agent_round382/p4_rival/REPORT.md`、`p4_state/report.md`、`p4_hud/REPORT.md`、
`p4_rival/p448_vertex_trace.json`、`p4_hud/panel_border_evidence.json`、`retail_sync/probe_m5.5/best.json`。
