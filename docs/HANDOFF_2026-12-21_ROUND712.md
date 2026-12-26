# Round 712 交接（goal tick451 收尾）：owner 789 的 23 px — 未修，但包络收窄：oracle DebugPixel 值拿到；22/23 是 8/8 全覆盖；我们 fragment output 真的略差；下一步我们自己 shader debug

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。BASE 前 `9f19c12b`。R712 无改动（无 commit）。

## 1. R712 s4-mip712（无 commit）
- 复跑：我们 rebuilt binary 的 cloud 4K sha 8e3791b6… 逐字节同 R711；worktree clean @9f19c12b。
- 新 oracle 证据（RenderDoc 1.47 ReplayController.DebugPixel ev1170 sample0）：
  - interp fragUvRhw=(0.00556561,0.00010363,0.00984443) → uv=(0.56535643,0.01052656)；texColor=(0.02313268,0.03237965,0.01618982,0.07402152)；outColor=(0.19173901,0.19372611,0.25724024,0.07402152)（与 PixelHistory shaderOut 位同）。
  - push constants flags=36、fogMode 4 exp、density 1/255、fogColor 0x009696C8、fogDepthNear/Far (0,1)、gamma 0.982876718。
  - sampler ev1170：aniso16、linear/linear/linear-mipmap、CLAMP、bias0、minLOD0、maxLOD16；viewport (0,0,3840,2160,0..1)；MSAA8x sampleShading off。
  - 我们 mirror draw 150：flags=7、density=255→bit4 repeat=0 → CLAMP default sampler；fog enum 2=exp matches retail 4；gamma/flags/tint 同。
  - 我们 SPIR-V 的 OpFDiv→select/phi→OpImageSampleImplicitLod 与 retail 同；WGSL 改 retail 的 if(flags&4){if(abs(rhw)>1e-6) uv=div} branch+phi 后 4K 逐字节同 → branch shape 不是。
- 新定量：**22/23 是 8/8-sample full coverage**（oracle final==per-sample post）；仅 **(1971,71)** 是 6/8 coverage（oracle 196 = 6×193+2×205 resolve）。修正 R711 的“no MSAA coverage tie”。
- 用 oracle pre+shaderOut double-blend：我们 final 落 .5 边界另一侧 ~0.06–0.5/255（例 (1969,72).R：oracle float 120.783→121，我们 120）→ **我们 fragment output 真的略差**，不只是 final UNORM8 舍入。
- 已排除：mip bytes 8/8 equal、sampler state/aniso/bias/maxLOD/address、LOD-bias env、vertex/NDC/viewport、MSAA state、push constants、branch SPIR-V shape、纯 final UNORM8 rounding。
- 没拿到我们侧 shader debug：旧 Start/EndFrameCapture(NULL,NULL) 仍 0；新试存 VkInstance+HWND(SDL3 SDL_PROP_WINDOW_WIN32_HWND_POINTER) + SetActiveWindow(instance,hwnd) + TriggerCapture() → 无 .rdc（临时改动已回退）。
- 下一步：临时 storage-buffer debug write in thrash.wgsl dump uv/texColor f32 bits 对比 oracle_dbg1170.json；或 in-app RenderDoc capture；或试 retail varying layout。
- 工件：build/recon/round712/（oracle_dbg1170.json、oracle_cb1170.json、our_thrash.spvasm、hist789.jsonl、summary789.json、bad789.json 等）。

## 2. 当前全局状态
- cloud ablation 非云 **69**（hist 67/2）；base 9,859；MAE 0.00803844 / 0.7155509…；gate 7/7 numeric+raw PASS、pending [P208]。
- 其余：45 px .5-boundary 舍入（R710），23 px owner789（本轮），1 px 786。
