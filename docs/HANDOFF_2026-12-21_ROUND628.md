# Round 628 交接：T2（≥257 B）开工 — 8 子代 ×12 = 96 + ja 12 → verified 4481 / partial 304

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-24。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `2e2364a2`。用户 2026-12-24 指示：恢复目标继续；核心手段=逆向反编译不是 hack 调参；**再开 200 轮会话**（goal maxGoalRounds 256→456，已 update_goal 设置 456）；每轮多开并行、每子代尽量多处理。

## 1. 计数（Round628 末）

- Round 627 恢复后：verified 4372 / partial 304 / analysis_only 942。
- Round 628：**ja 12 verified**（T2 首批）+ **jb–ji 8 子代**：jb 13（12 T2 + 最后 T1 `sub_514E50`）、其余各 12 = 97。
- **结束：verified 4481 / partial 304 / analysis_only 833 / out_of_scope 751 / untouched 0**（总 6369）。
  - **+109 verified**（全部 verified，0 partial；T1 至此 0 剩；T2 已做 109/941）。
  - T2 剩 832 个（≥257 B）。
- `cargo test --workspace` **（本轮新增 124 tests；log `build/recon/agent_round628/lead/cargo_test_workspace_final.log`）**。
- 新模块：`retail_dump_align628_{ja,jb,jc,jd,je,jf,jg,jh,ji}.rs`。
- 继续 `CARGO_BUILD_JOBS=2`。

## 2. Round 628 批（全部 verified）

- **JA**（12v，257–270 B）：4084B0, 49F2F0, 55BED0, 48E800, 491CB0, 418630, 471C90, 526020, 52D7B0, 439B00, 43BE50, 4F63D0。
- **JB**（13v，256–287 B，含最后 T1 514E50）：4F6EF0, 56E8EC, 4F51A0, 4F6DD0, 564E04, 525EB0, 40A1A0, 445440, 491F00, 53D7E0, 4AB490, 4438E0, **514E50**。
- **JC**（12v，257–292 B）：41B2D0, 46F5E0, 4FF580, 466E90, 51E420, 438F10, 461DC0, 563C28, 421440, 45FD10, 414C70, 4EB760。
- **JD**（12v，261–265 B）：553D10, 4191E0, 4A2910, 523E90, 558360, 40C0A0, 438610, 4CE9B0, 41A180, 502CA0, 51BA30, 47A730。
- **JE**（12v，265–272 B）：518FF0, 4154E0, 4469D0, 4156D0, 4606F0, 52F560, 49C330, 519D50, 5108F0, 5193E0, 520F20, 4FE020。
- **JF**（12v，272–283 B）：5382E0, 46F7A0, 4709A0, 524B90, 485270, 41FE10, 4D3950, 550CD0, 4E79B0, 42EC20, 51BDA0, 416FE0。
- **JG**（12v，283–286 B）：41E2A0, 43C260, 453310, 40B800, 50F3C0, 427320, 43B700, 43B820, 477380, 40FA70, 4E74B0, 580620。
- **JH**（12v，288–297 B）：51DA60, 409170, 51EC70, 467EE0, 484930, 4C1030, 452750, 4C3440, 401810, 509AB0, 525800, 481C50。
- **JI**（12v，297–301 B）：4B4D00, 530CB0, 424620, 506890, 51C0E0, 568580, 5707C0, 4B1850, 4E7FA0, 4FDAC0, 522DC0, 558680。

## 3. 重要数值/纠错

- **JA**：4084B0 5CBD4C 4×132-dword 槽全 0；49F2F0 5C3998=0、729284=1×5+0 dialog、853A98=3840×5+640 dialog、flt 5979A1=640.0；55BED0 9ED650=0、9EDAB1=1、9ED664=640、9ED668=480×7、"OPEN"；48E800 ',' + "kEnum%d" + "kText"/"kMenu"，表 5C09A8 2363 ptrs；491CB0 68DB34 active 13×6+15 dialog、cbs 4AB280/4AD3E0、729288=0、7C4BEC=0、82650C=1；418630 591E70 bits 417A5639、591E74 bits 4132CFDF、7C4CF0=0；471C90 suffix "*.*"、handle 68A4B0=0；526020 87F3xx 全 0、7C3CF0=100×5+97 dialog；52D7B0 5 条 error strings 长 42/42/45/39/54、12B entry；439B00 65A9D0=1087×5+0 dialog+1087、7C4CF0=0；43BE50 dbl 592A4D bits 3FE0000000000000=0.5、copy 0x24；4F63D0 64F1A4 base 5C3702C(pairfinal)/rebased×5/0 dialog、stride 84、entry0 bits BF66E200,BD4BD000,3FF3C880,BF1A0000 (+36)、idx ret[62]、result ret[104]。
- **JB**：4F6EF0 853B64=512<=853B5C 仅 4/7；caller 4F7000→32(1/32)、4F7020→64(1/64)；dbl 59A58D=0.03125；pairfinal 8 racers timers [0,213,218,213,213,213,220,215]；next [0,212,218,212,212,212,220,214]；4F6DD0 eps bits 0x37FBA882=3e-5、36B copy；4F51A0 0x50B copy、cond v8[16]!=0 && v8[19]==0；56E8EC LUT index (nibble<<8)|dst_byte、0x0F mask；564E04 32×100 B @9EF3B8、active masks c00100fb/c00000fd/c00001dd/c00000eb/c00000eb/00010002/00002001、9EF378；525EB0 5AEBF4=1×7、87F340/34C/354=0×7、".bnk"；40A1A0 heads 5CC70C/5CC890、31/31 next links 6/7、dialog zeros；445440 zero 10 dwords + 14 buffers span 0x310（661A88..661D98）、observed [8,8,7,0,1,7,0,0,1,0]；491F00 729284=1 6/7、7419EC=0、8288C0=0、8287C0=8×7；53D7E0 50 slots、flt_5BA268=1.0×7、8B0068/8B0770 equal；4AB490 4 strings(nfslogo/screen/%s%s/.\\fedata\\%s) 7/7、729290=[0,0,0,0,0,52549440,0]；4438E0 7 个 CE_* strings 592F1B/29/35/44/4F/5D/68；**514E50**：escape/join/shiftme/lobbylist 串×7；8526BC/7C4BEC/826518=0；alloc 4500/0x10；globals 4/3；返回 0。
- **JC**：11/12 7/7；**51E420 6/7**（pause 变体）。41B2D0 65A9D0=1087（6 dump 非零，dialog 0）、7C4CF0=0、7C4CE4=0×7、591F48 f64=0.6；46F5E0 8 轮 16-bit LCG 复现 6 个非零 dump；689DBC & 0xffff == 5B2C44 ×7；51E420 853A98 3840×6/640 dialog、853A9C 2160/480；438F10 stride 84、count 1087、start idx 4、record0 nearest 1086、f32 distance bits 0x41AA4F69(21.288774)；461DC0 593BD5 f32 bits 0xBE9CF5C3(−0.3065625)、0.6 阈值比较是有符号整数比较(float bits 0x3F19999A)；45FD10 8287C0=8×7→bit0 clear，colors 0xFF004BBE/0xFF000006/0xFF02132A/0xFF000F26；4EB760 821B20=0×7→fclose，8219E8 300B zero×7、chunk248+tail300。
- **JD**：553D10 9E9510 非零×7（pairfinal 86958256）、9E9514=2964/2808×4/2752/2760、"asyncreader"@5AA250；4191E0 591EC8 bits 0x40A00000(5.0)、591ED0 bits 0x3FCBBBBBBBBBBBBC(13/60)、pairfinal −3/−6/−10、3/6/10、−6/−6/0、0/0/5；4A2910 72B818=0×7、跳表 0x4A28EC 6 项×7；523E90 826566=0x10000×7→loop high16=1；65A9D0×7C4CEC=2174；558360 net16 0x0200/0xBE08/0x0100 @9ED3C2/C4/402、48B @9ED3C6；40C0A0 661A64=8、obj 8..1→argmin index7、853B64+640<853B5C false（6 valid）；438610 655A48=4660、64F3C0=2(6/7,dialog 0)、"<nonmirrored>"@5928E4；4CE9B0 8287C0=8×7→7、"%shud98.qfs"@5996B3、"1555"/"Cop5"/"4444"；41A180 64F1A4 base pairfinal 0x05C3702C/gstatecheck 0x032A702C/pause 0x0322702C、stride 84、+68/+72 全(1,1)（64项×6dump）；502CA0 4.0/5.0/0.8 bits 0x40800000/0x40A00000/0x3F4CCCCD×7；51BA30 853B14=0、7C4D2C=1、81A9B8 vs 853B68 5/7 等；47A730 纯整数，0xFF@0x47A78C、0x80@0x47A800。
- **JE**：12/12 7/7（3224B）。87EE74=0×7；5CCE00=65535×5/0 dialog/65535；72B5B8=0×7、729284=1×5/0 dialog；853A98=3840×5/640 dialog；853A9C=2160×5/480 dialog；5B2BB0=1835008×5/2097152 dialog；7C4CEC=2×7、7C4CE4/7C4D24/7C4BEC=0×7；8539F8=3840×5/640；7C4BE4/7C4BEC/82581C=0、82650E=0×7；7C4CD4=0×7、853B64=512×5/0 dialog、853B5C=[559,466,468,669,674,0,470]、59BBD8 bits 0x3D000000=0.03125×7；strings 59EA28 "App Paths\roger.exe"、" /leave"、" /create"、" /join "、"%s640.ffn"、"%s320.ffn"、".ffn"。
- **JF**：11/12 7/7；**51BDA0 6/7**，pause 5B `e9 5f 7a d1 0b`。glyph dialog ids 0x1003..0x1033 row counts 9/8/9/10/9/1/1/1/1；59EDD2 bits 0x37800000=2^−16；821560=127、821564=895；5AED68=120、5AED50=240；591E10 bits 0x400F0CB3；5BAFC4..5BB028 quad globals 3381/1755/3827/2151。
- **JG**：12/12；**50F3C0 NOT 7/7 identical：只有 +0x7C 的 4 字节 rel32 不同（call at +0x7B），target=dump[0x9E800C]+0x103=0x71221463×1/0x73471463×4/0x73191463×2（runtime hook thunk）；其余 280/284B 同，zeroed-rel32 sha bc64604f…、fnv 0xe5d61251…**。**453310 反编译只给了前缀**：full disasm = u16 0x50 + 0x50B block、u16 0x28 + 0x28B block、u32 count、alloc(tag 0x593547)+read、return 1/0；477380 返回 530080 code ids 0x5946B6/0x1B8/0x1B0/0x1A6/0x1AB/0x17A，gate `!(v8==0||v4[2]==-1) → 0x1B8`；40FA70 提供 547C8C(a1+248,0x50) 参数。64F1A4/5CEE58 rebased table derefs、5BEC78[0]=300.0、81DD14=1×6+0 dialog、853A90=3840×2160、5C8E78.u16=0x0101×7。
- **JH**：11/12 7/7；**51EC70 6/7** pin 9e90ab01…；pause 5B entry jmp hook（sha 82c95612…、fnv 0x95802c7f4637cc5c），tail +5..+289（285B）sha 65b79a35… 7/7 同。51DA60 82651C=0、82650C=1、7C4D40=0×7、855450 非空 6/7(dialog 0)、tag 9、lens 33/6、copy 4；409170 5BF2B4=100000、853B5C≤674×7→100960<853B5C false；661A64=8(dialog 0)、661A7C=0、661C48=0、661AC8=0x661D98、jump table 4×4091B5+2×40920A；484930 17 dwords 1..17、8287C0=8→includes 726C78；4C1030 7C4CD4=0、741CC4=0xFFFFFFFF、741CCC=741CD0=0、598C44=5000.0f、598C48=1e6、598C50=0.5×7；4C3440 7C4B30 "River\0…"、dword[4]=0x10、dword[12]=0；7C4B84 zeros、dword[4]=0 dword[12]=1；525800 87F318/87F314/87EE4C/87EE5C/87EE60/87EE44/87EE48=0×7、5BF2AC=5CF0F8=0xFFFFFFFF×7；481C50 5B7614=0、726CF0=5×7；**509AB0 disasm 显示反编译把 547030 的 ebx/edx/eax 角色搞混**（按寄存器三元组实现 3 分支）；467EE0 8287C0=8×7、false colour 0xFF34F9D5。
- **JI**：11/12 7/7（3596B）；**51C0E0 6/7** pin d81a177b…，pause 5B `e9 1f 75 d1 0b` → jmp 0x0C233604。4B4D00 9E6D54、821B30=365×5+359(dialog)+56(pause)、5988A2=0.0015625、5988A6=128.0、5988AA=0.25×7、dt=15→v6=0.0234375 f192=−0.75、dt=640→−32.0；424620 7C4BEC=0×7、5CF0BC=5×6+0xFFFFFFFF dialog、5AEBF4=1×7、166/167、+472==10、500<id<700、rand%5000>4980、%37+90、%65535、0xC000/0x3FFF；568580 9EF370=1×7、32 entries byte55=0×7、entry0 id=1184×6+32 dialog、byte12=1×6+0、byte52=100×5+0+127 pause、9F033C=64×6+0、9F034C=17/14/14/17/16/16/17、0x3F01 除法、100·16·17/16129=1；51C0E0 853B84=365×5+0+339、853B88=460×5+0+464、853AE4=1080×5+240+1080、cache 853B0C/10、7C4BEC/7C4D24/7C4D28=0×7、821B39=0×7、obj ptr 0x661D98/0x66286C、+504=5/11、+684=0；4FDAC0 59BBC4=0.002×7、59BBC8=0.25×7、7C4CD4=0×7、clamp 20.0=0x41A00000、表 *(a1+1140)+280、factor a1+1404、2750→5.5→180.0；522DC0 87B1B4=0×7、87B1B8=0×7、kind u16≤3、weight +28、bucket stride 8；558680 5C3A24 非零×7（0xB40FE0/0x1F0FE0×4/0x28F0FE0/0xA80FE0）、WSAEWOULDBLOCK 0x2733=10035、MSG_PEEK=2、buffer 1028、len≤u16[*(a2+0x14)+4]、callback eax=*(a2+0x50)/edx=a2+0x38、56F930(eax=a2,edx=buf+2,ebx=len)。

## 4. 下一批（自动继续）
1. **Round 629**：T2 剩 832（≥257 B），按 (-callers, size, ea) 排序继续：下一段从 301 B 之后开始（callers=2 尾 + callers=1 段）。8 子代 ×12 = 96/轮（可试 8×14）。**每子代独立 worktree/分支；先把模块/测试/ledger 落盘并 commit，再补 REPORT**（防止中断丢工作）。
2. capture_plan 剩余：post-race results overlay（853B74/7C4BE4==2 → 511320→51EEA0→51E990）；4D8050/430450 自然态仍全 0。
3. 其它 lossy sketch；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
4. 每轮结束清理 `build/tmp/wt_roundNNN_*_target` 与已合并 worktree。
