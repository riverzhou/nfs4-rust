# Round 378 交接：真retail Vulkan capture成功(frame1493/1674)；206UV snapshot删除→法线公式；HUD marker center近闭合

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（真retail frame1455仍缺、HUD其余builder未全解、WGSL差异待处理），阶段1/2 partial，
阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target PASS后report-only。
maxGoalRounds=130，revision2，active/armed。

## 1. 真retail Vulkan capture成功（p1）

- 环境纠正：`build/game_test/drivers/vulkan/vulkana.dll`(1,154,560B)是Rust旧driver；
  真retail driver是`build/game_test/drivers/vulkan/backup/vulkana_20261216.dll`632,320B
  sha9c5afe8f…（=E:/NFS4 vulkana.dll.retail.bak；E当前vulkana.dll也已是Rust）。
- 安全copy `target/tmp/retail378`: nfs4.exe←E原版sha17a0…，vulkana.dll←retail backup，
  vulkan.ini←backup orig，原版shaders；`renderdoccmd capture -d target/tmp/retail378 ...`+
  auto_race `--menu-settle0.3 --race-load15`+F12得**primary frame1493**（目标1455差+38）：
  `build/recon/agent_round378/retail_capture/retail_hills.rdc`3,607,056B sha86475fac…，
  XML2,095,008B sha d97a46d8…，thumb2,022,819B sha7762dabc…；`retail_capture_frame1674/`
  secondary真retail；首次错误Rust capture隔离`retail_capture_bad_rust_game_test_frame1451/`。
  E:/NFS4只读、无残留进程。

## 2. 真retail capture验证与数据（p4-shader）

- canonical frame1493 & secondary1674 PASS：XML AppName=ThrashVulkan/EngineName=No Engine；
  SPV 3356B vert sha6da12edb…/10232B frag sha4f73fe0e…（entry均main）；
  `NFS4 Rust`/`nfs4-thrash`=0；旧pairfinal与bad capture判FAIL。
- 真retail PushConstant block14 members offsets[0,8,12,16,20,24,28,32,36,40,44,48,52,56]，
  前4 names screenSize/flags/alphaTestFunc/alphaTestReference；XML vkCmdPushConstants50、
  pushConstantRangeCount1、offset0 size60B(15u32)、stageFlags17；9 pipelines、
  539 vkCmdDraw、0 indexed、50 push records。
- **真retail frame1493 flags仅36×315/4×223/0×1(无任何bit1)；alphaTestFunc8、ref0全50条→
  alpha test OFF由真capture独立证实；cutout=shader bit5。** sampler仅158 REPEAT/159 CLAMP
  均LINEAR/aniso1；538 RGBA8_UNORM+1 BGRA8_UNORM；gamma0.9828767；fogMode4×45/0×5；
  depthBiasRaw0。当前HEAD WGSL4个OpKill与retail FS一致。
- **WGSL vs retail确定差异（未改shader）**：alpha_pass eps engine0.00196 vs retail
  0.00196078443(差7.84e-7)；bit0阈值0.001 vs0.00100000005；engine gamma guard多`gamma>0`
  （retail FUnordNotEqual(gamma,1)，gamma≤0也pow(rgb,4)）；engine tint扩展retail无；
  engine renderer初始flags6且set_non_perspective_flags保留bit2、无set_perspective_correction
  调用→bit2永1，而retail有1条flags0(pipeline551 HUD)affine UV；blend retail9条全enable1
  vs engine按key.blend!=0；retail pipeline448 depthBiasEnable1+dynamic DEPTH_BIAS+
  vkCmdSetDepthBias2×-1，engine全false仅在VS params.x；可能point sampler。以上留作后续
  阶段4数据修正候选。

## 3. 206 UV snapshot删除→法线公式（p4-next）

- alternate UV写入器`sub_4F09D0`@0x4F09D0：`sub_50DD60→sub_4F0E00(a9!=0)→sub_54B9E0
  矩阵组合→sub_4F09D0`；`i=M_slot*n_fce`；`v7=1/sqrt((abs(i.z)+1)*2)*0.707106`
  （0x59A36C truncated double,0x59A364=2.0,0x59A374=.5）；`u=i.x*v7+.5,v=i.y*v7+.5`。
  `sub_4F0A70`在a3!=0时把UV复制到runtime triangle+84..104；`sub_46BFD0`若tri flag0x40
  且tri+80!=0置state104=1、替换UV、切texture再次draw→journal slot206 second-pass。
- `retail_rival_206_uv_data.rs`从1740条/13,970行snapshot改为7个3×3矩阵(48行)；
  `retail_runtime_layers.rs`新增`rival_206_uv_from_normal`+`rival_206_uv()`从
  car.fce.normals计算，测试`rival_206_uv_formula_matches_journal_samples`误差≤1.2e-7
  并通过矩阵正交检查。全5220 UV corners max abs1.1920929e-7（1–2 f32ULP），各槽
  5.96e-8/1.192e-7；**1740-entry snapshot删除**。constant clippy approx_constant加allow
  保留零售精确截断double。

## 4. HUD marker center映射进展（p4-hud）

- sub_4DBA60输入a2/a3就是racer+8/+16(position.x,z)，a1=layout index；flt_811540=.00108244095,
  811544=722.887085,811548=104.091431,81A570=.8251276,81A574=-.56494647,A578[0]=198,
  A580[0]=301.5,A588[0]=193.5,dword_7C4CF4=0；v10=(x+722.887)*k;v11=k*(z+104.0914);
  v9=v10*-.564946-v11*.825128;v6=-.564946*v11+.825128*v10;cx=193.5*v9+198;
  cy=301.5-193.5*v6。racer_table0x661AC8→8ptr,+8/+16与state position[0]/[2]逐位一致,
  racer+488=0..7→dword_81A590 colors。cx误差≤0.026px(多数<.01)，但cy负偏−0.024..−0.412px
  (racer相关非常数)，可能capture不同tick position/中间浮点精度；未bit-exact未替换snapshot。

## 5. 最终门禁/present

- `cargo test --workspace` **5218 passed**；clippy rc0；sparse22/22 PASS；dense target/regression
  PASS（both25401/eonly0/jonly0/neither3399,pair0,zmax1.607e-5,rhwmax1.996e-5）；26 unittest OK；
  racer69 OK；memory replay5/5 0差；oos审计40/40 PASS；inventory 5618 verified+751 oos+0 untouched，
  purepartial0。
- present report-only target PASS后：206UV公式改动后engine PNG SHA a000b345…不变，**MAE0.005283042/
  max111/diff37,924(0.457224%)/PSNR56.188884/alpha0**——仍是相对旧Rust replay capture的回归，
  不是retail oracle；真retail capture frame1493与目标1455差38帧，未作同帧像素比较。阶段4仍partial。

## 6. 下一步

1. **真retail frame1455 capture**：用已成功路线(E原版exe+retail vulkana backup+orig shaders/ini+
   auto_race)，Frida或RENDERDOC_GetAPI Start/EndFrameCapture在游戏帧计数1455触发；verify PASS后
   才作为true retail Stage4数据/像素oracle。当前真retail1493/1674已可做先导数据。
2. **WGSL/管线差异**：bit2 perspective missing、alpha eps/gamma guard、blend/depth bias动态态等，
   依据真retail capture逐项数据修正，先dense target/regression。
3. **HUD**：marker中心cy小偏未bit-exact；其余HUD-range caller/global arrays继续公式化。
4. **阶段2**：inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 7. 证据

`build/recon/agent_round378/retail_capture/`、`p4_shader/REPORT.md`、`p4_shader/verify_retail1493.json`、
`p4_shader/verify_retail1674.json`、`p4_rival/REPORT.md`、`p4_hud/REPORT.md`、`stage1_progress_report.md`。
