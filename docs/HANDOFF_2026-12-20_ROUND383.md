# Round 383 交接：全程离线补齐main lens flare10 raw drawlist（14/28tris命中p448）；state census无另一错误；HUD speedometer bg第4类builder

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（raw退化flare quads无原生视觉展开；HUD剩余builder；同state真retail oracle需用户同意才
可新抓帧），阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
**遵守用户叫停：全程未启动任何retail/nfs4/renderdoc进程、未抓新帧。**

## 1. main lens flare10补齐（p4-next）

- 新增`crates/nfs4-engine/src/retail_lens_flare_main_data.rs`(194行)，来源离线journal
  draws6979–6988=真retail RDC draw465–474。**10 draws/40 vertices/60 indices/20 tris**，
  raw x,y,z,rhw,color,spec,u,v位模式原样；5对严格交替texture index31→slot21
  `SFX.FSH glw3`32²、index32→slot16 `glw0`64²；每行state flags=13（depth_test1,
  depth_write0,fog1,additive preset1）。
- `lib.rs`声明mod并新增`Engine::draw_retail_lens_flare_main`，在countdown retail snapshot
  路径`draw_retail_hud_main`之前调用，保持journal6979..6988→HUD6989顺序；复用
  retail_hud_mirror_tex slot21/16，逐行设state/fog/texture，raw VERTS/INDICES draw_mesh；
  自动经`retail_depth_bias_enable`命中pipeline448 bias-1，未改gfx。新测试
  `retail_lens_flare_main_data_tests::main_flare_table_matches_retail_draws_465_to_474`校验
  shape/texture映射/state/raw bits/UV。engine fullframe trace现新增main flare为hud_tail
  draws269..278(tex261/262各14行)；加已有mirror678..681，共**14 draws/28 tris**命中
  depth_test1/depth_write0/alpha_blend1/blend_mode2/fog1。
- **边界**：新增10条仍是raw退化star quads（四顶点同屏坐标），engine尚无vulkana原生flare
  展开算法→无新增可见像素；关闭的是drawlist/state/UV/color/position/order及p448命中缺口，
  不能宣称完整视觉lens flare。此表来自journal snapshot，属drawlist补齐，不是通用公式。

## 2. p4-sky离线state census

- 真retail1455 539draw/10082tris;engine fullframe13663 triangle rows/684 unique draws
  (scene169,hud_tail415,sky100)。未发现另一处可证且可最小修正的engine state错：
  sky/hud depth_test0/zwrite1因depth off无效且zfunc0等效；alpha_blend0旧trace列已Round379
  blendEnable恒1修正；scene组合对应p327/328/447;hud_tail对应207/537;depth-off additive208
  等效；**(1,0,1,2)唯一组合4条mirror draws=auto depth-bias命中**。旧`draw_lens_flare`是4
  单层非additive不等retail；主10条缺失已由p4-next raw drawlist补齐但视觉展开算法仍缺。
  本p4-sky轮无代码改动。

## 3. HUD第四类builder BigSpeedometer背景quad（p4-hud）

- sub_4D3950 p1 hook caller0x4D3A4D count263=1×263，从sub_4CEED0(2,v8,&v3)取
  BigSpeedometer rect(v4,v6,v3,v5)，写4个global Rvx0x5BAFC4/5BAFE4/5BB004/5BB024
  x/y=(v4,v3),(v6,v3),(v6,v5),(v4,v5)后drawquad；对应journal main draw7163 tex219 nv4
  state76 bbox[3381,1755,3827,2151] v4=3381,v6=3827,v3=1755,v5=2151→4 xy bit-exact。
  UV/color/z/rhw全来自0x5BAFC4 .data初值(exe foff0x1B95C4):u .61328125/.61328125/1/1,
  v .28515625/.28515625/.62890625/.62890625,color0xffffffff,z0x37800080,rhw0x3f7fff00
  与journal逐位同。p1 args0x5bafc4/0x5bafe4对上。sub_4CEED0 rect POS缩放未继续。
  已解释**21/221 main draws**(marker8+damage8+panel4+speedo1)；其他4D0D20/4D4490/
  4D4C00/4D5B60/4D3A70未解。

## 4. 最终门禁/present

- `cargo test --workspace` **5223 passed/0 failed**；clippy engine/assets/memory+gfx rc0；
  fresh dense target/regression PASS（both25401/eonly0/jonly0/neither3399,pair0,zmax1.607e-5,
  rhwmax1.996e-5）；sparse22/22（p4-next fresh）；26 unittest OK；memory replay5/5 0差；
  present report-only target PASS后仍**MAE0.005283042/max111/diff37,924(0.457224%)/
  PSNR56.188884/alpha0**（raw退化quads无可见变化；旧Rust replay非retail oracle）。
  inventory5618 verified+751 oos+0 untouched，purepartial0。阶段4仍partial，阶段5关闭。

## 5. 下一步（不新抓帧）

1. **lens flare视觉展开算法**：当前仅raw drawlist 14 draws/28tris；vulkana原生flare
   展开/尺寸/颜色/UV生成算法仍缺，需要离线反汇编/已有RDC数据推导。
2. **HUD剩余builder**：21/221 main draws已解释；继续sub_4D0D20/4D4490/4D4C00/DC3950的
   sub_4CEED0 rect POS缩放/4D3A70/4D5B60等。
3. **同state真retail oracle**：用户叫停自动抓帧；不再自动抓帧，如需新捕获先征得用户同意。
4. **阶段2**：inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 6. 证据

`build/recon/agent_round383/p4_rival/REPORT.md`、`p4_state/report.md`、`p4_hud/REPORT.md`、
`p4_rival/lens_flare_main_data_extract.json`、`p4_hud/speedometer_quad_evidence.json`。
