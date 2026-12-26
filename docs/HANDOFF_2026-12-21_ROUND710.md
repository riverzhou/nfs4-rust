# Round 710 交接（goal tick451 收尾）：**67 px 剩余 = 45 px f32→UNORM8 .5 边界舍入（已逐项排除所有可对齐差异）+ 22 px mirror UNKNOWN**；R710 无改动

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。BASE 前 `72ea2cc3`。R710 无代码改动（无 commit）。docs709 `0db39e96`→`7390af75`（R709 基准）。

## 1. R710 s4-frag710（无 commit）：67 px 逐项排除
- 复跑：cloud ablation 非云 67（hist 66/1，MAE 0.008038234897，all 119,938，max 33，>16 3）；base 9,857（0.715550899506，all 728,972）；gate 7/7 PASS pending P208；4K PNG 与 R709 逐字节同。
- **逐项排除**（每个实验 4K 重跑）：
  1) SPIR-V 语义：retail frag vs naga FS 逐 opcode 一致（Fma 0；唯一 Fma 在 VS ndc_from_px）；常量全同（1e-6、0.00196078443、0.001、0.00499999989、0.25）；uv=uvrhw/rhw、ImplicitLod、finalColor=color*tex、0.005 discard、fog 链、FMix、gamma Pow 顺序一致；无 dither。
  2) interpolation qualifier/接口镜像 retail → PNG 逐字节同。
  3) tint 乘法去掉 → 同。
  4) composite textureSample→textureLoad → 同。
  5) 纹理：8 个残余 owner 的 SRV 与我们上传 RGBA8 level0 **0 differing texel**。
  6) mip/LOD：残余像素全是放大（LOD<0）或 1-mip 纹理；**没有残余像素采 mip>0**。
  7) 顶点/常量：除未使用的 spec，10-word 的 9 字段全 bit-exact；45 个非 mirror 残余 px 所在三角形 order-identical；oracle inUvRhw == f32(uvAffine*rhw) 100000/100000；CB 全同（flags 4/36、fogMode exp、density 0x3aab5601 pano / 0x3b808081、fogColor 0x9696c8、gamma 0x3f7b9dcf…）；alphaTestFunc oracle=8 vs 我们=7 被 flags&2=0 屏蔽；spec 差异被 flags&8=0 屏蔽。
  8) 边界证据：owner 251 的 5 个残余 px double 精确模型 ×255 **全部贴 k+0.5 边界**（0.015–0.047/255）；理想值 4/5 与我们一致、1/5 与 oracle 一致；oracle PixelHistory 的 replay shaderOut 自身与 post 差 ~0.5/255 不可判最后一位。
- **结论**：45 个非 mirror 残余 px 已到 "f32→UNORM8 .5 边界 + 固定功能插值/滤波内部舍入（~1e-4 量级）" 层；数据/语义层逐项 bit-exact，没有能再对齐的 shader 差异。**22 mirror 仍 UNKNOWN**。
- 工件：build/recon/round710/（s4_frag710_REPORT.md、pano_pixel_history.jsonl、oracle_tex/、r710_var1..3 PNG 等）。

## 2. docs 同步（`0db39e96`→`7390af75`）：R706–R709 写入 5 docs（TICK451_PRESENT_BASELINE 重写 R709 基准）
- R709 基准：base MAE f64 0.7155508937757201 / f32 0.7155508995056152；PSNR 38.5400987426；diff 728,972；max 33；>16 115,461（>64 0）；非云 9,857（hist 8394/909/301/253）；cloud ablation 67（66/1）、all 119,938、MAE 0.008038234897、gt16 3（云带）。
- 残留 owner hist：mirror 22（689 7/792 5/686 4/675 3/794 2/786 1）、36 17、251 13、248 4、37 2、369 2、825 2、386 2、583 1、372 1、247 1 = 67。cloud tie px (175,444) d33 owner 535、(171,446) d32 535、(185,452) d31 437。
- 注：PSNR 38.540124→38.540099 略降因 3 个 cloud MSAA tie px 使 MSE 增（MAE 降）；R708 report owner-count typos 已在 docs 改正（36=17 not 1）。

## 3. 下一步
- Round 711（s4-mirror711 已派）：归因最后 22 mirror px（是否同 .5 边界/是什么几何/为什么 oracle RDC 无）。
- 之后写最终收尾（「除 per-run 云外」剩余 45+22=67 px 的定性）。
- 清理 build/tmp/wt_g710_frag。
