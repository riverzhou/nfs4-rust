# Round 622 交接：T1 65–256 B 8 子代 ×14 = 112 个函数（134–165 B，callers=1 段）全部 verified → verified 3527 / partial 301

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21（跨午夜至 12-22 06:25）。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `17c4378d`。本轮 8 子代：batch GS–GZ，各 14 个 T1 analysis_only。

## 1. 计数（Round622 末）

- 起始：verified 3415 / partial 301 / analysis_only 1902 / out_of_scope 751 / untouched 0。
- **结束：verified 3527 / partial 301 / analysis_only 1790 / out_of_scope 751 / untouched 0**（总 6369）。
  - **+112 verified**：GS 14、GT 14、GU 14、GV 14、GW 14、GX 14、GY 14、GZ 14 = 112（**0 partial**）。
  - T1（65–256 B）剩 **961 − 112 = 849** 个；T0（≤64 B）已清零。
- `cargo test --workspace` **8471 passed / 0 failed**（8351 + 120 new module tests；log `build/recon/agent_round622/lead/cargo_test_workspace_final.log`）。
- 新模块：`retail_dump_align622_gs.rs`(15 tests)、`_gt.rs`(15)、`_gu.rs`(15)、`_gv.rs`(15)、`_gw.rs`(15)、`_gx.rs`(15)、`_gy.rs`(15)、`_gz.rs`(15)。
- 继续 `CARGO_BUILD_JOBS=2`。本轮 gw/gy 子代一度长时间思考（首次编译 6m32s，CARGO_INCREMENTAL=0），lead 发状态检查后正常完成；无需重试。

## 2. 本轮各批（全部 verified）

- **GS**（134–137 B）：41D8D0, 556F40, 415CD0, 47E430, 51BB50, 41E4E0, 4323F0, 432560, 488850, 530120, 566850, 566C50, 42EA40, 44FEE0。
- **GT**（137–140 B）：472F40, 48E570, 4C2FF0, 512110, 49E8F0, 519740, 55EF20, 488960, 406F40, 41F0E0, 4B2C50, 52D9A0, 53D9C0, 549CD8。
- **GU**（141–143 B）：408BB0, 431BD0, 443A00, 4DF880, 4F32C0, 518900, 5239F0, 54D7C0, 55EC90, 4F7240, 550960, 56AA90, 4151F0, 4381A0。
- **GV**（143–146 B）：518480, 55B0A0, 56CD40, 57CCA0, 503160, 517C50, 52C410, 466D50, 475590, 49D9F0, 436980, 4C6250, 51C550, 548980。
- **GW**（147–148 B）：415D60, 418E70, 52B360, 5339E0, 55E7F0, 411190, 431A10, 4889F0, 4F2790, 507610, 518BD0, 522AD0, 53ABF0, 572250。
- **GX**（149–154 B）：529E60, 468580, 471A10, 542F50, 56FBB0, 460FC0, 405630, 453C90, 4B8FC0, 554F50, 5660D8, 49ABE0, 4C2C00, 407F30。
- **GY**（154–159 B）：4A4D10, 414F00, 481D80, 48AA60, 554FF0, 55F360, 453270, 401300, 4C0170, 43A650, 47F400, 5609DE, 4158D0, 472360。
- **GZ**（159–165 B）：473B80, 4F1630, 48A0D0, 549AC4, 49AB30, 567B50, 475430, 486A50, 46FAC0, 47EFB0, 4DF7D0, 5302B0, 431490, 473360。

## 3. 重要数值/纠错

- **GS**：14 段 7/7 一致（1899 B，45 direct call）；0x64F1A4 表/float bits、0x5B38DC 62 项表、0x9F0038 descriptor 表、0x5E05B4 136 记录聚合（36100 main count sum，sub-counts 88/0/206，432230/432480 结果）、0x67BE70 60 ids、IAT 与默认 path 字符串。
- **GT**：14 段 7/7 一致；dword_68A090=23、dword_7266B8=2880、dword_7C4D04=2、dword_5CBC40=0、double 0x5911BF=20.0、显示模式上下文 0x4709500 count 44。
- **GU**：0x661A0C=0×7、5BF26C=0×5/1×2、5BF268=[0x118,0xE9,0xE9,0x14F,0x150,0xFFFFFFFF,0xEB]、5C5ECC=0xFFFFFFFF×7、0x87E3B4 7 值、87EE74=0×7、0x5928C9=0x37800000(2^−16)×7、0x3E800000=0.25、turns→rad 0x401921FB2C756DAF。**4DF880 纠错**：sel==0 按 dump 字节 eax=0x7C4D24（Hex-Rays 写成 this）；54D7C0 按反汇编 eax=filename、edx/ecx/ebx 三个 out。
- **GV**：13/14 7/7 一致；**sub_51C550 6/7 一致：pause 入口 6 字节 hook `E9 AF 52 D1 0B 90`（jmp 0x0C231804；pause sha 04d15330…，original sha 233e6229…）**。46 direct call；0x5BD414 81 项表（terminator 0x5BDA68；ids 0..74 + 75..80 at 4/9/11/13/16/36）、0x5E0B74 1512-stride counts/pointers、0x7C4BF4 mode=0、0x9E6D34=128/timer IDs、0x5C4360 name "Need For Speed 4: High Stakes"。
- **GW**：0x853B5C=[559,466,468,669,674,0,470]；821B30/34 pair [365,460]×5,[359,202],[56,103]→>>1=230×5,101,51；dbl_59ED5E=15.0；palette [C6,CF,D2]→0xE33A；5C5ECC=−1→early return 10；4F2790 5 个 gate globals=0；415D60 87EE74=0 且 5CCE24=0；53ABF0 ptr chain 8AF08C→8AF088 *0；572250 三 globals=0。**字节纠正**：415D60 读 5CCE24 的 dead local；4F2790 额外 edx=100 传 4F25A0；53ABF0 先 0x404 B memset 0x8AF558；55E7F0 push −6。缺口：4889F0 index==len 会空指针解引用。
- **GX**：468580 0x684A44=0×7、0x821B30=[365,365,365,365,365,359,56]、0x821B34=[460,460,460,460,460,202,103]；453C90 strings write/read/AV 格式/`"%s \n"`；453A10/545E80/453B90 保留 edx → 末次 test edx,edx 实际检查传入 a2；4B8FC0 gate 0x729284=[1,1,1,1,1,0,1]（dialog 0），count 表 [5,5,7,5,5,5,24,13]×7；5660D8 0x9EF370=1×7；49ABE0 *0x72B3E8 首 dword 10×7、第二 dword [4,4,4,4,4,3,3]；407F30 LCG 三步输出与终态（pairfinal [1263,1967,2735] final 0xC4FDDF3D；dialog [1152,320,320] final 44801）。
- **GY**：13/14 7/7 一致；**sub_43A650 7 份 dump 仅 +0x0F..+0x12 call rel32 不同（7 个 replay trampoline：0x2A70000/0x6D90000/0xBBC0000/0x7960000/0xBBB0000/0x7090000/0x6E30000），mask 后 SHA256 7/7 同（349ba61d…f5f8），每 trampoline +0x11 call 均指向原目标 0x00539F80**。数值：7C4C9C=0/741404=0、87EE74=0、5B761C=−1/5B7614=0/726CF0=5、5C397C=128、0x59353D="%d.tmp"/0x593544="wb"、741CC4=−1/598BE4="Microsoft"、661950 heads、65B030=2/65F1D0=0x17(≠8)、0x595F92=100.0、72672C=0、68A224 23 nodes（255 仅 idx22，0x10 6，0x08 0，kept16/extracted7）。
- **GZ**：473B80 7C3C18=0×7、string 0x594506="qfs"×7、'.'=0x2E；4F1630 9E6D54=[0xFE2,0xF78,0xF7A,0x11AF,0x11AF,0x918,0x1650]、82650C=826568=1、82656A=0、826514=82657C=82651C=82650E=0、string "Contacting game host."、128 tick；48A0D0 调 0x546C28(_CHP)，helper bytes `C6 44 24 01 1F`（RC=truncate），4 通道 byte lerp；549AC4 9EF370=1，活跃回调 9EF3A0=0x54A8AC、9EF3AC=0x549CB0，其余 4 个 0；9EF380 低 16 位=0x0E40；49AB30 72B3EC 指针低 16 位=0xC0C4，解引用 5964×5/6006×2，循环常量 3×19×10，清零偏移 0x320；567B50 5C6240=64，仅 entry0 活跃（inuse=1,lock=4,busy=0），handles [0xE68,0xDC8,0xDC8,0xDC8,0xDC8,0xDC4,0xE10]，position [0x68000,0x64000,0x64000,0x7E000,0x7E000,0x96000,0x6C000]，A112B0[4] 低 16 位 0x0E60；475430 cache 68A094 23/50 非空，obj0 +0x32C=8，+0x330 16B=A083007F05050580D2D4C94D6400007F，+0x3AC 16B=6666663F5A2D353FC3F5184000000000，strings "\\" 与 "car"；486A50 '\'=0x5C、'.'=0x2E，256B 栈缓冲，null 写 `C6 06 00`；46FAC0 7C3D10=1、7C3D14=2、7C3D18=3×7，上限 9；47EFB0 5B3D44 65 项 stride 0x1C，sha b9fdcfdc…e1725e50，terminator 5B4460，flags 样本 0x21/0x01/0x00/0x41/0x03/0x13/0x10；4DF7D0 14 个目标全局 6/7 dump 精确匹配写入常量（含返回 0x4304），dialog 全 0；5302B0 5C2EB0=0x89A350，256 dword 表 7/7 全 0；431490 853B94/853B90 两队列指针数组，7 次 519300 period+handler 立即数；473360 obj0 +0x370..0x373=0×7，slot 0..1，byte 写序 [a4,a3,a5,a6]，返回 −1 分支与 ret 8。

## 4. 下一批（自动继续）
1. **Round 623**：T1 继续（剩 849，size 起点 ~165 B，callers=1 段）→ 8 子代 ×14 = 112（可考虑 16/子代 = 128）。
2. capture_plan 剩余：post-race results overlay（853B74/7C4BE4==2 → 511320→51EEA0→51E990）；4D8050/430450 自然态仍全 0。
3. 其它 lossy sketch；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
4. 每轮结束清理 `build/tmp/wt_roundNNN_*_target` 与已合并 worktree。
