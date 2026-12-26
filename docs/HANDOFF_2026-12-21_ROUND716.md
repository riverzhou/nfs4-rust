# Round 716 交接（goal tick451 收尾）：**vertex color/spec 改 B8G8R8A8_UNORM 属性 + fogColor 用 shader 的 ×(1/255)（reciprocal）→ 非云 46→24**；R715 的“5 px=Pow/FMix SASS 噪声”其实是 fog colour 1 ULP

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-26。BASE 前 `5a9583ad`。3 commits：`71e923ea`→`d73039f5`（2 files）、`bdcec5e5`→`409c5775`（1 file）、`58a33895`→`30d945d4`（3 files）。

## 1. R716 s4-sass716 结果（4 files 总）
- 先确认：**我们 naga SPIR-V 与 retail opcode-for-opcode 相同**（FMix(fog,rgb,vis) 同操作数序、FClamp→FMax(gamma,.25)→FDiv→Pow、Exp fog、无 RelaxedPrecision/NoContraction）→ SPIR-V 算术不是差因。
- **① vertex inColor/inSpec 属性**：RDC probe 显示 retail 是 **B8G8R8A8_UNORM**（offset 16/20, stride 40）由硬件 UNORM 路径转；我们用 R32_UINT + WGSL f32(u)/255（NV 把 /255 降成 ×(1/255)）。改 2 组 pipeline attribute 为 B8G8R8A8_UNORM + vec4 输入：46→41（修 88,194 / 1566,1813 / 1631,1842 / 1739,1990 / 2303,1855）。
- **② fogColor**：retail FogColor() 是 shader 里 u2f(byte)/255 → NV reciprocal-multiply；我们 CPU 正确舍入 /255 对 200/255 低 1 ULP（c9 vs ca）。改 `Engine::slice_fog_at` 用 ×(1/255)：41→25，修 16 px（含全部 5 个 R715 outColor boundary px：3185,1166 / 3707,1415 / 1068,1858 / 1447,1907 / 2076,2001）→ **R715 的 5 px 其实是 fog colour 1 ULP**。
- **③** 同 ×(1/255) 用到 sky_fog_f → 25→24（修 2426,751）；THRASH state-15 fogColor + fallback ×(1/255)、retail UV guard (flags&4 && |rhw|>1e-6) 语义对齐（本帧无 PNG 变化）；perspective-color / tint 再测 byte-identical。
- **数字（clean rebuild @58a33895）**：cloud ablation 非云 **24**（hist 23/1）、MAE **0.008024410345**、all 119,853、max 2、>16 0、sha d60a6062…；base 非云 9,836→**9,814**、MAE **0.715537130833**、all 728,891、max 30、>16 115,458。gate 7/7 numeric+raw PASS、pending [P208]。
- tests（lead 复核）：engine 281 passed、gfx 24 passed。
- 剩余 24（partial/UNKNOWN）：owners 36:17, 37:2, 369:2（real 36）, 825:2（real 385）, 786:1 → 21 pano-sky blend px + 2 + 1；deltas ±1（1 px 2 levels），全在 final UNORM8/blend boundary。SASS-level 不可得：RenderDoc targets 只有 SPIR-V + KHR_pipeline_executable_properties（stats only: FS 16 regs/3200 B, VS 21/1152）+ AMD targets，无 NVIDIA SASS/PTX。oracle attachment B8G8R8A8_UNORM 3840×2160 msSamp=8（resolve sample=1）→ MSAA sample count 不是差。残余疑为 NV per-module codegen（naga vs glslang module shape）或 RGBA-vs-BGRA target last-bit blend。

## 2. docs
`s5-docs716`（ee0e62c6→efce2602）把 R710–715 写进 5 docs（R713/R715 基准）。R716 的新数字还没写进 docs。

## 3. 下一步
- Round 717：继续追最后 24 px（pano-sky blend ±1 / BGRA target / NV codegen）。
- 之后 docs sync R716 + 收尾。
- 清理 build/tmp/wt_g716_sass。
