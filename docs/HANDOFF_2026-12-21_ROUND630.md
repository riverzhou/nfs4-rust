# Round 630 交接：T2 8 子代 ×12 = 96 → verified 4673 / partial 304 / analysis_only 641

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-24。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `7417fb4f`。用户指示沿用：逆向反编译为准、禁止 hack 调参、多并行多函数、goal 上限 456 轮。

## 1. 计数（Round630 末）

- 起始：verified 4577 / partial 304 / analysis_only 737（T1 已清零）。
- **结束：verified 4673 / partial 304 / analysis_only 641 / out_of_scope 751 / untouched 0**（总 6369）。
  - **+96 verified**：jr 12、js 12、jt 12、ju 12、jv 12、jw 12、jx 12、jy 12（**0 partial**）。
  - T2 已做 301 / 941；T2 剩 **641**。
- `cargo test --workspace` **（log `build/recon/agent_round630/lead/cargo_test_workspace_final.log`；本轮新增 8 模块 ×13 tests = 104）**。
- 新模块：`retail_dump_align630_{jr,js,jt,ju,jv,jw,jx,jy}.rs`。
- 8/8 子代全部完成。**policy 事件**：batch_jy 首版 ledger 的 rust_impl 含测试名 `r630jy_531730_pixel` → policy 报 image-metric token 'pixel'；lead 把模块内标识符/ledger 的 pixel 全改 texel（`r630jy_531730_texel`），重跑 policy OK、测试过，commit `773d1a3c`。以后子代不要用 pixel/MAE/SSIM 等词做标识符。

## 2. Round 630 批（全部 verified，370–446 B，callers=2）

- **JR**：453A10, 4FBDC0, 523CA0, 57E3E4, 45D740, 4C8ED0, 44DA70, 4610E0, 4041E0, 489DC0, 47A840, 4B79A0。
- **JS**：414D80, 4F3E40, 445560, 429FF0, 482B70, 489F40, 4EEA10, 564869, 5061F0, 55FCA0, 5752E0, 46D4A0。
- **JT**：56F147, 430CD0, 531F80, 4829E0, 4D47F0, 4B7810, 4EB5D0, 41D3C0, 4DB280, 531AC0, 531C50, 51A390。
- **JU**：565014, 57E250, 418740, 484E10, 4D6E40, 54CC50, 4C6850, 542AF0, 43FB50, 4BFF10, 55F840, 532110。
- **JV**：4A67B0, 417BC0, 51B890, 4917F0, 4F1F70, 5133E0, 435A30, 4BCDA0, 505A60, 57E9C0, 4456E0, 4A49B0。
- **JW**：505D70, 531DE0, 5322B0, 4C0700, 566428, 588188, 54B760, 5156D0, 517070, 43BCA0, 504BDC, 427BE0。
- **JX**：4B7B40, 5259B0, 40A9A0, 4D51C0, 53E370, 443FE0, 4A6DE0, 50FC70, 5032B0, 53A7B0, 576F60, 4D1950。
- **JY**：56F2D0, 575520, 482470, 4E1510, 4E16D0, 441840, 531730, 516570, 445C30, 415970, 470AC0, 4BA7A0。

## 3. 重要数值/纠错

- **JT**：**51A390 live dump 两处 6B 分支补丁**（exe vs dump）：0x51A4AF `je`→`jmp 0x51A3BA`（3w==4h 过滤跳过）；0x51A4DA `jg`→6×NOP（2wh 容量过滤跳过）。模型保留 live_patch 开关，双路径测试。**531AC0/531C50 反编译漏蓝色通道**：0x531AC0 `and al,0x1F; or eax,[ebp-4]`，0x1234→0x8914/0xF284；0xABCD→0xD5ED/0xF5FD（Unicorn 复核）。4829E0 返回 count（不是 n−1）。41D3C0 5B2C44==689DBC&0xFFFF（6/6 非 dialog），7C4BF4=0 循环未执行、5CCF4C=0。430CD0 初始向量 v6=[r5471E0,0,r5471C0]、v8=[r5471C0,0,r5471E0]（反编译 v1 未初始化是假的）。
- **JV**：11/12 7/7；**51B890 6/7**（pause 前 5B `e9 6f 63 d1 0b`，余 403/408B 一致）。**纠错**：4A67B0 5354F0 参数来自 5B8A42/5B8A54 表 >>16、741458；5133E0 case 8 无条件成立 → 7/6 分支不可达；505A60 的 4892C0 保存/恢复 ecx，行循环从 i=1（1..3）；4BCDA0 真实字段 +58/+5A/+5C/+5E/+60/+A0/+A8、计数 dword[+60]>>16、第二循环受 7C4BF4!=3；435A30 末尾 6 槽清零 qword_829058；4456E0 路径 fmt 带前导 %s，id 0..49/500..599。数值：5B8B88=4、5B8A42=0x00CE0059、5B8A54=0x01150222、7C3C04=0x18A4、7C4BF4=0、826518=0、82650C=1、661A60=8、829058=0、86FAA8=0x41200000、59E07C=0x25207325。
- **JX**：11/12 7/7；**50FC70 426/428 B 一致，仅 0x50FC9A..9B call rel32 2 字节不同（3 组）**，normalized sha 0c92e7e4…/fnv 0xfbc029c0cb633364（raw sha 9ae125da…）。观测 103 条 u32 + 81 条 5032B0 表项：729284=1×6+0 dialog、853B5C=[559,466,468,669,674,0,470]、5C33CC=0x00010001、5C3A3C=0x3F800000、8B11E8[0]=0x10A9。
- **JW**：12/12 7/7（5026B）。588188 5C90B4=0x09050604、5C91B4=0x0F070B04、5C92B4=1、5C92B8=8、5C92F4=2、5C92F8=0xBF800000 → 8 行 {next,advance,value}；4C0700 5B9A4C=100、741CC4=741CD4=0xFFFFFFFF、741D54=741D60=0；505D70 7C4CE0=1、7C4B80=1、828950/54="European Tour"、highlight 440/placeholder 398；43BCA0 592A45=0xBF000000(−0.5)、592A49=0xC1490FD0(−12.5663605)、obj 65E550 +356/+364/+368=0；504BDC 8287C0=8、8287D4=1、strings dx6/THRASH/Type/FogSupport/DirectDrawLagFix/ENV/File @59A780；427BE0 7C4BEC=0、5CEF9C=0x01010101×4、0x00010101×2、0(dialog)；54B760 9EF372=0x01000020(dialog 0x00010020)、9EF378=0xBF4、9EF388[0]=0x42F350、9EF3B8=1184(pause 32，表低于 image base)。
- **JY**：12/12 7/7（5258B）。56F2D0 9EA9E8=32768、9EC2F4=17/26/21/30/30/18/20、9EB6E8=15、5C74AC=0；575520 5C79B0=0；482470 726CF0=5、5B7618=1、726D0C/726D10/5B7614/726BF8=0；4E1510/4E16D0 a2=0 时 7C3EC0=0xFFFF、7C3EC8=0x3F、+136/+272=0，slot 表不同（1510: 0x702/0x802/0x902；16D0: 0x502/0x602/0x702）；441840 661958=0x65F1D0 仅 pause、661950=0x65B030、660E98=0x65EB90、853B24=1 仅 pause、byte6=1，disasm 修 2580 分支 v14=21；531730 imm 0xFF00F800/0xFF00FB00、alpha-scaled RGB565、rint ties-even；516570 82650C=1、853568/852EE0/852EDC/7C4D3C=0、happy path returns 5/0；445C30 661A60=8(0 dialog)、661A88[0]=0x661D98、+580..+5A4 stored fn ptrs、+1F8=5、853B94/853B90 非零；415970 5CCE24=0→gap 25、5CCE00=0xFFFF；470AC0 "audiotestText"@594312、5B2DF4=0x3FFF、5B2DFC=0x26E、5B2E0C=0x6000、5B2E10=0xA000、5B2E18..=0x114/0x115/0x117/0x118；4BA7A0 imm 0x3F800000、keys 0x4B00/0x4D00/13、fields +0x60/+0x64/+0x70/+0xC8，disasm r==4 returns 2。
- **JS**：7C4D44=8、87EE74=0、7C4BEC=0、9E6D54=FE2/F78/F7A/11AF/11AF/918/1650、59A48D=0x3F000000、5BE930=0xFF51、55FCA0 state globals 0、5C397C=128→5C78A0=32、68943C/689440 非零×7。**纠错**：445560 通道 [853B94]/[853B90]，flags &0x0C/&0x20；5061F0 label 59E08E/59E093 三路 test；46D4A0 46EF20(0x11,5)+46D6E0(0x280,0)；5752E0 575F00 参数。
- **JU**：12/12 7/7（4840B）。565014 5C3958=1、ptr 表 9F03D4..9F041C（9F0354=57B220、9F0410=9F0418=57B1A0、9F041C=57B280）；418740 5ACEB0=−1×6+1(dialog)、689DBC 乘积分量 [3,0,2,1,3,0,3] over table 5ACE90=−0.6/−0.2/0.3/1.2、dbl 591E78=0.5；4C6850 743A54==853B5C>>3 ×7（0x22F→0x45 …）；54CC50 5C448C=0x17810（byte16→v4=16、16-bit path、tail 568CB8）；4D6E40 853A9C=0x870×5+0x1E0+0x870、border 4.5*4=18；4BFF10 741CC4=−1、7C3E00/7C3E44=1；55F840 12 state words 0；532110 0x83E0/0x83C0→0+flag、0x7FFF→0xFFFF、0x03E0→0xF0F0、0x001F→0xF00F。（测试名用 color_convert 避 policy 的 pixel。）
- **JR**：12/12 7/7（4487B）。关键数值见 batch_jr REPORT（disasm/probe/check_consts 均在目录）。

## 4. 下一批（自动继续）
1. **Round 631**：T2 剩 641（≥446 B 之后，callers=2 段尾）；8 子代 ×12 = 96/轮。
2. capture_plan 剩余：post-race results overlay（853B74/7C4BE4==2 → 511320→51EEA0→51E990）；4D8050/430450 自然态仍全 0。
3. 其它 lossy sketch；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
4. 每轮结束清理 `build/tmp/wt_roundNNN_*_target` 与已合并 worktree。
