# Round 381 交接：state同步推进（tick452 capture位置匹配但counts仍差；差异只在rival）；depth bias底层API；HUD damage bars全闭合；颜色空间审计negative

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（同state真retail oracle未锁同帧；depth bias caller身份；HUD其余builder），阶段1/2 partial，
阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target PASS后report-only。
maxGoalRounds=130，revision2，active/armed。

## 1. Stage4 state同步尝试（p1）

- retail副本ReadProcessMemory轮询sim_tick，tick==452(start_tick512,limit0,racer_count8)
  立即F12→RenderDoc pid1176 `Finished capture Frame1451` PASS：
  `build/recon/agent_round381/retail_sync/tick452_run/retail_sync.rdc`3,609,104B SHA3d6e604d…；
  verify PASS ThrashVulkan/No Engine/SPV/push50/9pipelines/539draw。
- live memory at F12 vs gstate_frame1435 tick452：8 racer ptrs0x661ac8→+8 f32x3，x/z全8
  match≤4.83e-7；y4exact/4差0.058–0.158(suspension/grid bob)，simtick452<start512确认
  countdown grid。但p4-rival counts：p328 7 draws vertexCount[732,597,597,834,684,906,768]→
  tris[244,199,199,278,228,302,256]=1706 vs oldframe1455 1839 vs journal1740；p327256²
  sum3586 vs old3596 vs journal3515→仍≠journal counts。
- 另tick559 run frame1550 PASS但live tick559 vs pairfinal gold最大差0.325256m（racer0 exact，
  1..7不同；menu-settle0.3/5两probe彼此位置也变）→跨run AI/physics positions不由tick唯一
  决定，固定计时不能复现pairfinal frame1455 state。tick452 PNG4K SHA f4402b51… vs engine
  MAE1.571609（不优于1455 1.430664，仅record）。**需同run同时导出journal/NFS4MEMJ或
  Frida present-hook+ReadProcessMemory+RenderDoc API StartFrameCapture锁同帧。**

## 2. 三帧真retail capture counts对账（p4-next）

- 无任何一帧与journal frame1455 counts全等；但1455/1493 **非rival tris=4645完全相等**
  （扣pipeline551 present copy2tris，总目标9902；1455总10082/1493 10065/1674 9676）；
  1674非rival4561(-84，缺HUD p537/538/marker/p327非256)→排除。
- 差异全在7 rival main+206：journal main`362,433,598,520,535,477,590`=3515 vs1455
  `443,433,549,431,514,636,590`=3596/1493`362,538,456,538,526,636,583`=3639/1674
  `467,442,429,464,431,591,502`=3326；journal206`204,268,312,278,259,183,236`=1740
  vs1455`295,268,267,196,275,302,236`=1839/1493`204,317,199,261,228,302,268`=1779/
  1674`242,285,264,238,191,305,262`=1787。1493仅第1rival362/204同journal；1455第2/7同。
- 非rival全同说明相机覆盖静态场景/HUD/marking同，差仅rival状态。给p1签名：同run读sim_tick/
  start_tick/speed、7 rival grid_slot/positions/basis/speed/road_node/racer_info，硬过
  counts=4645/9902及两向量。

## 3. depth bias底层支持（p4-sky）

- 真retail1455 `vkCmdSetDepthBias`5次：chunk648(0,0,0)；chunk1685(-1,0,0)→draw465–474
  pipeline448；chunk1709归0；chunk1833(-1,0,0)→draw530–533 pipeline448；chunk1845归0。
  14条pipeline448全depthBiasEnable=1+dynamic DEPTH_BIAS，push depthBiasRaw0→rasterizer
  dynamic bias不是VS state24。
- 实现：`ThrashState/ViewStateKey`新增`depth_bias_enable:bool`默认false；
  `ThrashDriver::set_dynamic_depth_bias(enable,constant,slope,clamp)`；Renderer新增dynamic
  bias字段/setter；main scene pipelines按key两变体depth_bias_enable，overlay false；
  pipeline creators dynamic state加DEPTH_BIAS；draw_range在cmd_draw_indexed前
  cmd_set_depth_bias；memjournal新字段默认false旧格式不变。新test
  `depth_bias_enable_is_a_pipeline_key_and_defaults_off`。**未wire caller**（14条p448 draws
  无已证engine身份映射），默认disabled；不能臆造触发点。dense target/regression/sparse PASS，
  workspace**5222 passed**，present不变0.005283042。

## 4. HUD damage bars UV/state全闭合（p4-hud）

- sub_4D6080仅写4个Rvx的x/y/color，u/v/z/rhw/spec从不写（decompiled无其它writer），来自
  nfs4.exe .data静态初值VA0x5BBD5C→file offset0x1BA35C：v0u=.57421875,v=.89453125；
  v1u=.6015625,.89453125；v2u=.6015625,v=.90625；v3u=.57421875,v=.90625；z=0x37800080,
  rhw=0x3f7fff00,color initffffffff,spec0→与journal7169..7176 UV/z/rhw逐位同。
- full.bin runtime常量flt_7CB084=27,flt_7CB088=4.5,flt_7CB08C=4.5,flt_7CB078=2.25；
  exe .data flt_599A9F=110,flt_599A9B=4.0→v95=495,v94=18；v87=v67+27=3309(v67=3282 from
  sub_4CEED0(5,v77));v93=sub_52FB30()=51.75→row0=v66(0)+18+51.75=69.75,step=v93+18+4.5=74.25
  →69.75/144/218.25/292.5；v96=damage*495*flt_599AA3=0→fill x3309..3309退化。Colors/quad
  order R380已对。**damage bars8 draws x/y/UV/color/z/rhw全部来源对上**（damage_i/rect仅
  外围输入）；已解释marker8+damage8=16/221 main draws，static208其余未解。

## 5. present色彩空间审计negative（p4-shader）

- 真retail1455 swapchain imageFormat VK_FORMAT_B8G8R8A8_UNORM/imageColorSpace SRGB_NONLINEAR_KHR，
  XML无SRGB格式/vkCmdBlit/Copy，无中间tonemap；engine同format/colorspace+screenshot BGRA→RGBA。
  RenderDoc另存DDS nativeBGRA masks与PNG swapRB后逐像素MAE=0（原序17.838），PNG重存默认/
  alpha三sha同8e21b3c7…，alpha unique255。retail/engine/old均IHDR3840x2160 RGBA8无gAMA/
  sRGB/iCCP/cHRM。变换假设identity1.430664最佳；swapRB18.4545/swapGB17.0367/swapRG4.6283/
  ^2.2 35.4/^1/2.2 57.8/sRGB-decode34.85/encode57.97/^1.4 19.39全更差。88.90%像素全通道
  相同，bias[+.1096,+.2545,-.2423]（<0.5%），corr.982-.984，top颜色triplet counts几乎一致
  →调色板/量化相同；class sky/hud/scene差异median0/双向→内容/state差非gamma/通道错。
  **MAE1.430664为state差非capture颜色bug。**

## 6. 最终门禁

- `cargo test --workspace` **5222 passed**；clippy rc0；dense target/regression/sparse PASS
  （p4-sky fresh）；present report-only vs旧Rust replay仍0.005283042/max111/diff37924/
  PSNR56.188884/alpha0（默认off行为不变）；inventory5618 verified+751 oos+0 untouched，
  purepartial0。阶段4仍partial，阶段5关闭。

## 7. 下一步

1. **同run锁同帧真retail oracle**：Frida hook vkQueuePresentKHR+ReadProcessMemory同run导出
   racers/tick/NFS4MEMJ(或journal)+RenderDoc API StartFrameCapture/EndFrameCapture锁同帧；
   或同run比较counts硬signature `非rival4645/总9902/main向量/206向量`。跨run固定race-load不
   能复现AI状态。
2. **depth bias caller身份**：真retail1455 14条pipeline448 draws（draw465–474/530–533，
   32×32/64×64 additive quads，bias-1）对应engine哪个draw/函数；有证据后再调用新API。
3. **HUD**：damage bars全数值闭合；继续static208/其余HUD-range builder。
4. **阶段2**：inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 8. 证据

`build/recon/agent_round381/retail_sync/`、`p4_state/report.md`、`p4_hud/REPORT.md`、
`p4_shader/REPORT.md`、`stage1_progress_report.md`、`p4_rival_check/`。
