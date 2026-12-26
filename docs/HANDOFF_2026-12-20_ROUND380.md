# Round 380 交接：真retail frame1455 4K PNG提取并对engine report-only(MAE1.43)；但RDC几何counts≠journal→非同状态；WGSL NaN对齐；bit2 negative；damage bars builder

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（真retail capture与journal/engine不同模拟tick/state；同状态真retail oracle仍缺），阶段1/2
partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target PASS后
report-only。maxGoalRounds=130，revision2，active/armed。

## 1. 真retail frame1455 4K PNG提取+report-only比较（p1）

- 从`retail_hills.rdc` XML present chunk1882/queue90 swapchain4697 imageIndex2 PresentedImage
  ResourceId::4701；qrenderdoc `rdc_save_4k.py`保存3840x2160 B8G8R8A8_UNORM→
  `build/recon/agent_round380/retail_present_4k.png`5,255,729B sha8e21b3c7…（通道序核对
  RGB-vs-thumb2.14 vs swapped18.79）。先跑dense target gate PASS，再stage4_present_compare
  report-only vs engine screenshot a000b345…：**RGB MAE1.430664103/max255/
  diff920,379(11.096390%)/PSNR28.035743dB；RGBA MAE1.072998/alpha-only0**；per-ch R/G/B/A
  1.3649/1.3360/1.5910/0.0；class shares sky像素15.89%/error44.83%/MAE4.0356/max42;
  scene64.32%/13.21%/MAE.293843/max224;hud19.78%/41.96%/MAE3.03446/max255；subgroups
  sky_cloud36.46%,hud_main41.17%,rival_tex11.34%/MAE24.45%等。
  **但见下条：此capture非同一模拟state，不可当同状态像素truth。**

## 2. 真retail RDC几何counts与journal不一致（p4-next）

- 真RDC9 pipelines/539 draw/50 push；7笔pipeline328(SRC_ALPHA/ONE additive,depth LEQUAL+write,
  8x,cull none)与7 rival main p327(SRC_ALPHA/ONE_MINUS_SRC_ALPHA)交替；p328全用同一
  128×128 RGBA8 image7210/view7213、desc1913、sampler159、mip8、flags36/alphaTestFunc8/ref0/
  gamma.982876718；main p327用7张256²/mip9 livery texture。
- **但RDC p328 triangles=295,268,267,196,275,302,236=1839 vs journal slot206=
  204,268,312,278,259,183,236=1740；RDC rival main256²=443,433,549,431,514,636,590=3596
  vs journal main=362,433,598,520,535,477,590=3515；RDC全部539 draws=10082 tris vs
  journal9900/29700 indices；仅2,7对手相等**→该RenderDoc Frame1455与journal/engine不同
  模拟tick/车辆状态（或批次额外几何）。结构/状态模型获独立支持，但需先按state/tick/racer
  positions同步capture，才能做206/全量oracle或像素truth。当前1.43数值不是同状态误差。

## 3. bit2/perspective tracked negative（p4-sky）

- 真retail1455同1493 flags36×315/4×223/0×1、alphaTestFunc8/ref0全50→alpha OFF再证。
- 唯一flags0=draw538/pipeline551 vertexCount6 firstVertex99994 image3840x2160 BGRA sampler159
  push49；对应engine `overlay_composite.wgsl`专用6顶点全屏NDC/固定UV/clip.w1 overlay
  composite pipeline，不走main thrash flags bit2；w=1 affine≡perspective。其余538/538 main
  draws bit2=1与engine main flags6一致；`set_perspective_correction`无调用不是frame1455
  实证缺陷；仅未来主thrash draw bit2=0才需per-draw状态。剩余确定管线差异是
  depthBiasEnable/dynamic depth bias（本轮未做）。

## 4. HUD第二类builder=damage bars（p4-hud）

- sub_4D6080 line422 outline drawquad dword_9E7FEC(0x4D6B25 count1052=4×263)；line436 fill
  (0x4D6BC4 count1052)；p1 args0x5bbd5c/0x5bbd7c=其4个Rvx全局dword_5BBD5C/5BBD7C/
  5BBD9C/5BBDBC。journal main draws7169..7176=4行×outline+fill：outline四角(v87,v88),
  (v87+v95,v88),(v87+v95,v88+v94),(v87,v88+v94) color0xff0000ff；fill
  v96=damage*v95*flt_599AA3，color v0/v3=0xffff8010,v1/v2=0xffff0000；journal实测outline
  x3309..3804(v95=495),y0=69.75,144,218.25,292.5(step74.25),h=18,color exact；fill
  v96=0退化x3309..3309 colors exact；UV.5742..6016/.8945..9062一致。geometry/color/行公式
  逐角对上，UV写入点/v87,v88,v95,v94 state来源未追全不声称全bit-exact；已确认marker8+
  damage8=16/221 main draws，其它4D2960等/static208仍UNKNOWN。

## 5. WGSL NaN edge对齐（p4-shader）

- 真retail FS 5个OpFUnordNotEqual(opcode183) vs naga5个OpFOrdNotEqual(opcode182)；
  5点gamma≠1/fogDepthNear≠0/fogDepthFar≠1/fogNear≠0/fogFar≠1。新增
  `ne_unord(a,b)=!(a==b)`（FOrdEqual false for NaN→取反=FUnordNotEqual真值表），替换5处
  float!=；4 OpKill/alpha eps/阈值不变；编译后OpFOrdNotEqual5→0、helper调用5次、
  SPV10664B sha61759ffe→10820B shab8a2cc90…。新增
  `thrash_shader_float_not_equal_is_unordered_for_nan`并更新alpha literal测试；gfx tests20
  passed；cargo check nfs4-thrash-driver OK。

## 6. 最终门禁/present

- `cargo test --workspace` **5221 passed**；clippy rc0；sparse22/22 PASS；dense target/regression
  PASS（both25401/eonly0/jonly0/neither3399,pair0,zmax1.607e-5,rhwmax1.996e-5）；26 unittest OK；
  memory replay5/5 0差；oos审计40/40；inventory 5618 verified+751 oos+0 untouched、purepartial0。
- vs旧Rust replay capture present report-only仍**MAE0.005283042/max111/diff37,924(0.457224%)/
  PSNR56.188884/alpha0**不变（旧Rust capture非retail oracle，仅回归）。真retail PNG对比
  1.430664为不同state先导，不作为truth。阶段4仍partial，阶段5关闭。

## 7. 下一步

1. **同步真retail capture与journal/engine同状态**：按racer positions/gstate/tick或draw counts
   匹配（当前RDC main3596 vs journal3515、206 1839 vs1740、总10082 vs9900）；用Frida在同run
   读gstate/racer位置，在目标state时触发capture；或调auto_race/capture时点使counts一致。
   只有state一致后才可用真retail PNG做同状态present truth（当前MAE1.430664不是同状态误差）。
2. **管线剩余差异**：depthBiasEnable/dynamic depth bias(-1)、point sampler、tint等。
3. **HUD**：marker已ULP闭合；damage bars几何/color/row公式对上；继续UV来源/其它caller。
4. **阶段2**：inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 8. 证据

`build/recon/agent_round380/retail_present_4k.png`、`retail_true_present_compare.json`、
`p4_rival/REPORT.md`、`p4_state/report.md`、`p4_hud/REPORT.md`、`p4_shader/REPORT.md`、
`stage1_progress_report.md`。
