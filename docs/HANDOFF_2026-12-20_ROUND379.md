# Round 379 交接：真retail frame1455精确抓到并PASS；HUD marker全链ULP闭合；WGSL alpha常量/gamma与blendEnable对齐真retail

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（真retail全分辨率present同帧对账待做；其余HUD builder/WGSL bit2/depth bias等未闭合），
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。

## 1. 真retail frame1455精确捕获并verify PASS（p1）

- target/tmp/retail378用原版exe+retail vulkana backup+orig shaders/ini，
  capture_tuned.py `race-load14.40/menu-settle0.3`+F12一次命中，RenderDoc app log
  `Finished capture, Frame 1455`。
- `build/recon/agent_round379/retail_frame1455/retail_hills.rdc`3,575,358B sha89bb1aa3…；
  XML2,098,781B shaca3029b8…；thumb2,035,077B sha59a6b8b0…；extracted fragment10232B
  sha4f73fe0e…/vert3356B sha6da12edb…；verify PASS：ThrashVulkan/No Engine、
  push_constant50、range[1]60B、9 pipelines、539 draw/0 indexed；E:/NFS4未写、清理进程。

## 2. 阶段4 HUD marker全链闭合（p4-hud）

- Round378 cy小偏因误用pairfinal_state positions(另一capture tick)；改用
  `docs/data/gstate_frame1435_state.json` racer positions，sub_4DBA60同公式对journal8 markers：
  **cy6/8精确0ULP、2/8 −1ULP；cx全部±2ULP；max误差1.53e-5px**。
- 全链racer_table→racer+8/+16 position.x,z→sub_4DBA60(center)→sub_4DBB70(±.5size,
  UV.015625/.984375,color)→sub_4D12C0→drawquad dword_9E7FEC；slot217 8/8 quads bit-exact、
  center到ULP。未engine实现（需要engine同tick racer pos）；其它HUD caller/static208仍未解。

## 3. 阶段4 WGSL对齐真retail（p4-shader）

- 改`crates/nfs4-gfx/shaders/thrash.wgsl`：alpha_pass func3/6 epsilon0.00196→
  **0.00196078443**（retail SPIR-V `%float_0_00196078443`=0.5/255；旧f32 0x3b007358→
  0x3b008081）；bit0阈值写0.00100000005（f32 bits同0x3a83126f，source parity无数值变化）；
  gamma guard `gamma!=1.0 && gamma>0`→仅`gamma!=1.0`（retail只FUnordNotEqual(gamma,1)，
  gamma≤0也pow(rgb,1/max(gamma,.25))）；4个OpKill(bit0/bit1/bit5/.005)未动。
- 新增`thrash_shader_alpha_literals_match_true_retail_spirv`断言WGSL+OUT_DIR/thrash.spv
  4 OpKill/exact constants（new SPV10664B sha61759ffe…，旧10840 c1a2f95d…）。
  residual：naga FOrdNotEqual vs retail FUnord NaN edge未改。

## 4. 阶段4 gfx pipeline blendEnable恒1（p4-sky）

- 真retail1493 9/9 pipelines blendEnable=1；renderer主scene/overlay两处
  `.blend_enable(key.blend !=0)`→`retail_blend_enable()`恒true；blend factors表不变。
  此前`key.blend==0`会发明blend-disabled pipeline，零售不存在；新增
  `retail_frame1493_pipelines_all_enable_blending`测试。本轮未做bit2 perspective
  (engine永远1/零售1条flags0 HUD affine)、dynamic depth bias(-1)/depthBiasEnable、
  point sampler等，仅记录。

## 5. 最终门禁/present

- `cargo test --workspace` **5220 passed**；clippy rc0；sparse22/22 PASS；dense target/regression
  PASS（both25401/eonly0/jonly0/neither3399,pair0,zmax1.607e-5,rhwmax1.996e-5）；26 unittest OK；
  racer69 OK；memory replay5/5 0差；oos审计40/40；inventory 5618 verified+751 oos+0 untouched、
  purepartial0。
- present report-only target PASS后：**MAE0.005283042/max111/diff37,924(0.457224%)/
  PSNR56.188884/alpha0**不变（WGSL常量/blend fix当前帧未触发视觉变化）；仍是相对旧Rust replay
  capture，不是retail oracle；真retail frame1455 RDC已抓到但尚未提取全分辨率present PNG做
  同帧像素比较。阶段4仍partial，阶段5关闭。

## 6. 下一步

1. **真retail frame1455全分辨率present PNG提取**：用RenderDoc API/CLI取PresentedImage原图
   (3840x2160)并与engine independent present_final报告级比较（target PASS后report-only），
   这是真retail同帧像素oracle；不要用thumb 2048×1152。
2. **WGSL/管线剩余差异**：bit2 perspective(engine永远1/retail1条flags0 HUD affine)、
   dynamic depth bias(-1/Enable)、point sampler、gamma NaN/FUnord edge等，按真retail capture
   数据逐项修正。
3. **HUD**：slot217 marker全链已ULP闭合；其余HUD-range caller/static208 builder继续公式化。
4. **阶段2**：inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 7. 证据

`build/recon/agent_round379/retail_frame1455/`、`p4_shader/REPORT.md`、`p4_state/report.md`、
`p4_hud/REPORT.md`、`present_final/present_compare.json`、`stage1_progress_report.md`。
