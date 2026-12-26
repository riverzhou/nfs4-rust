# Round 377 交接：重大纠错 pairfinal.rdc是我方旧nfs4-thrash driver非retail；真retail shader证bit5 cutout；HUD marker builder 8/8 bit-exact

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（真retail同帧Vulkan capture缺；206UV snapshot；HUD其余builder待解），阶段1/2 partial，
阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target PASS后report-only。
maxGoalRounds=130，revision2，active/armed。

## 1. 重大纠错：pairfinal.rdc不是retail抓帧

- p4-shader证明RDC vkCreateInstance AppName="NFS4 Rust"/EngineName="nfs4-thrash"（非retail
  ThrashVulkan/No Engine）；10400B SPV sha=6aa6788c…与旧target i686 nfs4-thrash-driver
  out/thrash.spv逐字节相同（naga编译旧WGSL，旧commit2d5a305仅3 OpKill/无0.005，非HEAD）；
  pipelineLayout pushConstantRangeCount=0/无push constants，而retail片元shader是14项
  PushConstant block。**故Round375/376所谓“retail UBO/spirv”证据其实属于我方旧Rust replay
  driver；present MAE只是相对旧Rust replay capture的历史回归，不是retail像素真值。**
- 真retail shader：E:/NFS4/drivers/vulkan/shader.frag.spv 10232B sha4f73fe0e…
  （Glslang/GLSL450；push constants flags@8, alphaTestFunc@12, alphaTestReference@16…）。
  反汇编4个OpKill：bit0 color-key OR链；bit1有限alpha比较(func0保持alphaPass=true)；
  bit5 `flags&32 && finalColor.a==0`（finalColor=fragColor*texColor）；无条件
  `a<0.005 && r+g+b<0.005`。当前HEAD WGSL4个discard与retail一致（旧RDC WGSL仅3个且AND，
  不能作oracle）。journal baseline alpha_test=false/无36/64；FNC1 state47/IGAT state59
  key4=1,key10=2,key104=0,key106=1⇒retail sub_10034C30 bit5=1/bit1=0→alpha-test OFF仍能
  cutout经bit5零alpha shader discard。**Round376移除prop_alpha补偿保留，不恢复89/6阈值**。
  p4-sky仅更新test注释/断言语义并纠名`pairfinal_replay_ubo_and_retail_shader_alpha_bits_are_consistent`。
  当前test名与注释已由lead纠正为旧nfs4-thrash SPV非retail。

## 2. 阶段4 HUD marker builder确证（p4-hud+p1）

- slot217 8个marker tex217 draws7147..7154的caller=0x4D155F∈sub_4D12C0，静态链
  sub_4DC790→4DBB70/4DC000→4D12C0→dword_9E7FEC；p1 arg0=0x5ba5d4/arg1=0x5ba5f4正是
  sub_4D12C0写的4个Rvx全局数组dword_5BA5D4/5F4/614/634前两个。
- 公式sub_4DBB70：x0=cx−w/2,y0=cy−h/2,x1=w/2+cx,y1=h/2+cy,UV(.015625,.015625,
  .984375,.984375),color=a10。8个journal marker反推(cx,cy,w,h)回代8/8 quads x0/y0/x1/y1
  **bit-exact**，UV/color全同。运行时全局flt_81A5E8..F4=84.0/flt_81A5F8..FC=60.0/
  dword_81A590[0..7]=8 marker colors完全对应；center由4DC790调4DBA60(racer状态)算，
  映射未解，未代码替换。地址更正：old full.bin file offset0x1003fc00→VA0x1e71fc00..0x1e72d100。

## 3. 阶段1 live watch+scan同run与HUD-range caller

- p1 hook19exports得总3,198,497调用/45 unique calls；dynamic Rvx pattern找到2 match
  0x1b939ea0/0x1b93a000(diff0x160=旧pairfinal双副本间隔)。比对所有caller args与
  match±0x1000 **0命中**→onEnter vertex pointers均为nfs4静态/全局数组(0x5ba5d4/5bbd5c/
  0x5ba654等)，heap matches是vulkana内部staging copy，writer EIP在vulkana内部而非nfs4。
- 真实HUD-range caller/API/RVA：drawquad@16 0x4D155F(RVA0xD155F)∈4D12C0 count1920
  arg0=0x5ba5d4；drawquadmesh@12 0x4D2B9B/2D35/2F01各960∈4D2960 args[0]=4/args[1]=0x5ba654；
  drawquad@16 0x4D6B25/6BC4各960∈4D6080 args=0x5bbd5c；drawquadmesh@12 0x4D0E19/0EC7
  各604∈4D0D20；drawquad@16 0x4D466A/4684/469E各240∈4D4490；drawtri@12 0x4D4E0E/4E6E
  各240∈4D4C00；4D3A4D∈4D3950/3C7E/3CDE∈4D3A70/5E9F/606B∈4D5B60各240；
  4D0AC6/4D0D05各151∈4D09B0/4D0C10。下一步候选4D函数回IDA追global vertex arrays
  写指令，或Stalker/hook vulkana draw内部追args→match writer。

## 4. 阶段4 206 UV trace

- p4-next从旧Rust RDC定位draw2070(indexCount3,firstIndex11181,vertexOffset8021,pipeline143,
  desc17366,dynamicOffset529920=2070*256)；DeviceMemory395 at256672取3×32B24 f32与journal
  draw2070的Rvx逐位完全相等(exact_float_match)→206 UV在CPU写THRASH vertex ring时已决定，
  非GPU shader生成；main路径仍未定位写第二套UV的CPU函数。4EEE40→50DD60→4F0E00/4F1120→
  4F0A70等只复制main UV；local-normal rms.026–.031/octahedral/homography均不闭合。
  `RIVAL_206_UV`1740 snapshot保留。

## 5. 最终状态

- 本轮仅test注释/断言更新+文档，无渲染行为改动。`cargo test --workspace` **5218 passed**；
  clippy rc0；dense/sparse/gates/present保持Round376状态（present MAE0.005283042/
  PSNR56.188884仅是相对旧Rust replay capture的历史回归，非retail oracle）。阶段4仍partial，
  阶段5关闭；inventory 5618 verified+751 oos+0 untouched，purepartial0。

## 6. 下一步

1. **真retail同帧Vulkan capture**：用原版vulkana.dll/exe抓同帧RDC（主入口、10232/3356B
   shader、push constants），替代旧nfs4-thrash replay capture作为真正Stage4像素oracle。
2. **HUD**：沿已确认builder/sub_4DBB70及HUD-range caller追center映射/global arrays写入，
   继续把static208从snapshot转通用公式。
3. **206 UV**：用hook THRASH draw2070/backtrace或静态追50DD60 tail/flush helper定位CPU写
   第二套UV的函数；`RIVAL_206_UV`snapshot保留。
4. **阶段2**：inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 7. 证据

`build/recon/agent_round377/p4_shader/REPORT.md`、`p4_shader/retail_vulkana_frag.spvasm`、
`p4_alpha/report.md`、`p4_hud/REPORT.md`、`p4_rival/REPORT.md`、
`live_watch/hook_scan_callers_mapped.json`、`stage1_progress_report.md`。
