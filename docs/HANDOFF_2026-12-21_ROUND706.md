# Round 706 交接（goal tick451 收尾）：**4 个渲染根因修掉（composite discard / premultiplied UV / fog FMix / gl_Position.w=1）→ 非云 diff 2,676→760（same-run 云 ablation）**；MAE 0.715576453（base）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。BASE 前 `70cba037`。commit `4fcc6562`→`99c44949`（4 files +154/−16：thrash.wgsl、overlay_composite.wgsl、main.rs、新 rdcap.rs）。

## 1. R706 四项修复（都有 RDC/反编译证据，无参考图调参）
- 先纠正：RenderDoc 1.47 在本机 `build/tools/RenderDoc_1.47_64/`；qrenderdoc --ui-python 回放 same_run.rdc 拿到 pipeline/blend/VB/PixelHistory/纹理/SPIR-V 反汇编。
- **A additive glow R+1（1,663 px 修）**：oracle 用同一 thrash fragment shader 合成 layer1/2，末行 `if (a<0.005 && r+g+b<0.005) discard;`；我们的 overlay_composite.wgsl 没这个 discard → 1/255 glow fringe 漏出 +1。加 discard。owner 882 residual 1,690→27。
- **B perspective UV（223 px）**：retail FS 用 fragUvRhw/interpolatedRhw（VS: uv_rhw=in.uv*in.rhw @linear，w=1）；我们旧代码用硬件透视插值 clip.w=1/rhw → 1/(1/rhw) ULP 差。改 thrash.wgsl。→790。
- **C fog（净 −14）**：retail `FMix(FogColor, rgb, visibility)`，visibility=FogVisibility（1=clear）；我们旧算 fog amount=1−visibility 再 mix。改 keep visibility + same operand order + linear branch far>near。→776。
- **D gl_Position.w（净 −16）**：retail VS w=1.0；我们旧 w=1/rhw≈100 让硬件透视除 1-ULP 舍入（(ndc*w)/w != ndc）。改 w=1 for rhw>0，旧 1/rhw only for negative rhw（near-clip convention）。→760。
- 额外：debug-only `crates/nfs4/src/rdcap.rs`（env NFS4_RENDERDOC_TRIGGER_FRAME，默认 inert）+ main.rs 3 行；试图 renderdoccmd 抓自己帧：API 拿到 Start 调用，EndFrameCapture 返回 0（wildcard 不匹配 Vulkan，需要 SetActiveWindow），未产生 rdc、无像素影响。
- 注：agent 在 main target 构建 → target/debug/nfs4.exe 已含 R706 fixes。

## 2. 数字（lead 复核 tests：engine 278 passed、gfx 24 passed；cargo build ok）
- **same-run 云 ablation**：非云 diff **2,676→760**（hist 750/8/0/0/0/2）；MAE 0.008183192→**0.008064156**；全帧 diff 123,318→120,727；>16 0。
- **base（per-run cloud）**：非云 12,466→**10,550**；MAE 0.715688765→**0.715576453**；全帧 732,217→729,753。
- gate 重跑：7/7 numeric+raw PASS、pending [P208]、PARTIAL_NOT_READY。

## 3. 余 760（未闭环，未声称 blend rounding）
- 733 px scene ±1（多 flags=36 paletted-track materials）；27 owner-882 的 layer=0 scene。
- 已排除：texture data（oracle_tex 7057=TRB4、997=GRB1、6958=SN5A byte-exact with bit-replication palette expansion）、blend state、sampler（aniso16/clamp/mipBias0/maxLOD16）、MSAA（8 samples identical at residual px）、NDC/z/rhw/color bit-exact vs oracle VB。
- RenderDoc shaderOut 是软件插值回放（~1e-5 偏 hardware → 不能用来推 blend rounding；例 58.513→59 但 oracle 58）。
- 下一步：测我们自己 shaderOut on-GPU vs oracle（或修 rdcap SetActiveWindow 抓我们帧）。
- 工件：build/recon/round706/（oracle_probe*、报告 s4_rounding706_REPORT.md）。

## 4. 下一步
- Round 707：继续归因 760 px（on-GPU shaderOut 对比、插值/混合精度）。
- 之后 docs 同步 R706 数字 + 最终收尾。
- 清理 build/tmp/wt_g706_rounding。
