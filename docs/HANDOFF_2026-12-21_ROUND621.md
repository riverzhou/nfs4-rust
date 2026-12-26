# Round 621 交接：T1 65–256 B 8 子代 ×14 = 112 个函数（111–133 B，callers=1 段）全部 verified → verified 3415 / partial 301

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21（跨午夜至 12-22 05:38）。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `82af86ac`。本轮 8 子代：batch GK–GR，各 14 个 T1 analysis_only。

## 1. 计数（Round621 末）

- 起始：verified 3303 / partial 301 / analysis_only 2014 / out_of_scope 751 / untouched 0。
- **结束：verified 3415 / partial 301 / analysis_only 1902 / out_of_scope 751 / untouched 0**（总 6369）。
  - **+112 verified**：GK 14、GL 14、GM 14、GN 14、GO 14、GP 14、GQ 14、GR 14 = 112（**0 partial**）。
  - T1（65–256 B）剩 **1073 − 112 = 961** 个；T0（≤64 B）已清零。
- `cargo test --workspace` **8351 passed / 0 failed**（8233 + 118 new module tests；log `build/recon/agent_round621/lead/cargo_test_workspace_final.log`）。
- 新模块：`retail_dump_align621_gk.rs`(15 tests)、`_gl.rs`(15)、`_gm.rs`(14)、`_gn.rs`(15)、`_go.rs`(14)、`_gp.rs`(15)、`_gq.rs`(15)、`_gr.rs`(15)。
- 继续 `CARGO_BUILD_JOBS=2`。

## 2. 本轮各批（全部 verified）

- **GK**（111–114 B）：549EE8, 54CEF0, 576CB0, 43ED10, 463C10, 48E500, 5189F0, 4B2CE0, 4C33C0, 4FABF0, 56AC40, 444220, 4B7D70, 4E0550。
- **GL**（114–117 B）：4F1EF0, 4F2320, 570A40, 4040A0, 508590, 529F50, 415B30, 4608C0, 4EC610, 4F7C50, 417570, 4B7CF0, 4F2C20, 56BD50。
- **GM**（117–120 B）：56F830, 41B1D0, 41B250, 47FF50, 5045C0, 555410, 40CA40, 469050, 4753B0, 4890B0, 579C5C, 460F40, 49E980, 517FE0。
- **GN**（121–123 B）：40A040, 40A0C0, 40BB50, 42EBA0, 4E89B0, 567C80, 43DB00, 5179C0, 408380, 420630, 420840, 4274A0, 4774A0, 4FC370。
- **GO**（123–125 B）：53B040, 553880, 568CB8, 568D33, 5701E0, 409F60, 460D30, 488F30, 4D1BC0, 518330, 522EF0, 525100, 44F750, 47A070。
- **GP**（125–127 B）：4B7170, 418B30, 4EC200, 51B4B0, 565D00, 403C50, 418CE0, 418F60, 4CEF70, 4D1240, 5027C0, 518240, 525930, 565298。
- **GQ**（128–131 B）：408150, 42E940, 46E3D0, 472250, 488760, 46E0D0, 508B90, 5104D0, 539090, 567870, 431C60, 49A5F0, 5301B0, 40CAC0。
- **GR**（131–133 B）：4722D0, 507F70, 517CE0, 421AF0, 4502A0, 517AA0, 519240, 522910, 523290, 5492B8, 55B1E0, 4081D0, 523450, 525BE0。

## 3. 重要数值/纠错

- **GK**：54CEF0 dump 表 0x5C6884 257 dword；精确模拟 `cos(2π·a/65536)·65536` 全部 65536 角 max err 2.028（0→65536、1024→65220、8192→46340、16384→0、32768→−65536）；48E500 0x5B6694 246 项 stride 16、terminator 0x5B75F4、type sum 4356（text/3→10、text/4→17、w/9→69、w/11→97、r2_val/20→148）；4C33C0 0x689FBC=22×7，dword_68A094[22] 每 dump 堆指针（5 distinct），ptr+940 同 float triple bits 0x3fb766a3/0x3ffe03f1/0x40802320（全 dumps），0x5BA268 = 7 f32 [1,0,1,1,1,1,1]；4E0550 14 (name,handler) pairs at 0x5BC9A4/0x5BC9A8，dump 7C3E88 slot0 flag=1 name "Wireless Link "，13 其他 slot flag=0；4B7D70 9E6D54=[4066,3960,3962,4527,4527,2328,5712]。**576CB0 纠错**：反编译 print 548660(a4,v14,v8,a3) with v8=a5，但 disasm 显示 56E610/56E630 保留 ecx → a5==0 分支 ecx=0，否则 a2+0x54。
- **GL**：4EC610 0x81156C 实际初始化 1024 项表（6 dumps 全匹配：索引 0..1023，每项 +0x0C=0x37800080、+0x10=0x3F7FFF00、+0x18=0；dialog 全 0；入口 +0x14=0xFFFFFFFF、+0x1C=0 未被改写）；417570 阈值 f32 bits 0x3EE4E11E（0.4470300078，1e−7 误差界）；4B7CF0 9E6D54 7 值；529F50 828FE0/828FE4 每 dump 相等，值 0x053A48A0,0x02A148A0,0,0x02A348A0,0x02A148A0,0,0；4608C0 tokens bChat@0x593AB6、bWhisper@0x593ABC、bAddRemoveBuddy@0x593AC5；4F1EF0 0x823D6C 20 字节 0×7，fail code 0x2F9、copy length 0x14。
- **GM**：41B1D0/41B250（字节相同 alias）dword_64F1A4 ptrs per dump；pairfinal entity0 idx 1065 at +0xF8；table 0x05C4CDA0 bits [0xC2A4CCA0,0x40F5A820,0x427C204C]、pos bits [0xC2A19404,0x41049BF5,0x4281E6C1] → 精确 f32 delta bits [0xBFCE2700,0xBF1C7E50,0xBFF5A6C0]（6 entity dumps match）；40CA40 661A60=8（dialog 0），flags +0x1F8 [0x05,0x0B×7]，dbl_5914D8 bits 0x411DE84000000000=490000.0（radius 700），pairfinal x=650→entity 3、x=700→none；5045C0 obj+0x70=0xC7FFFFFF(−939524097) 全 7（<0x200000），6-locale tables 0x5BE870/0x5BE888 与 fmt 0x59C76C；555410 5C474C=128，128 tags 0x46524545，free chain 104 entries head idx 103（dialog 108/105）；4753B0 68A224 heads per dump，23-node list，0 nodes bit8；579C5C IAT 0x9E6DA0 ptrs per dump（目标均以 80 3D F3 A8 开头）；460F40 593B03 "car.fce"、593B0B ""，0x44C/0x1F38 offsets；47FF50 forbidden set {0,9,42,47,58,60,62,63,92,124}，"car.fce"→1；49E980 六个映射来自 dump immediates；469050 dword_684A44=0×7；4890B0/517FE0 IAT/status globals zero。
- **GN**：40A040/40A0C0 5CCA10=0x5CC890 6/7（dialog 0），32 节点 stride 12 free list 5CC890..5CCA04，node0 next=5CC89C，末节点 next=0，object list offset +0x680；40BB50 字段偏移 +0x456/+0x5A8/+0x6C4/+0x6EC，bit 0x10，clear mask 0xEF；42EBA0 5CF378[6] 仅 6 dumps 非零，5CF274/5CF27C 与 8 个 stride-8 5CF2CC 项 6 dumps −1、dialog 0，调 54AE20(edx=5,ebx=−1)；4E89B0 81EB4C count=0×7、record 81EB5C stride 8 全零；567C80 5C634C 256B 表 sha 24e944a9…6baa15 7/7 同，period 1200、乘数 13981、clamp −255（−1199→2056、−1200→2048、0→4096、1200→8192、10000→1323008）；43DB00 592A55 ".cam"、660FB8=7 6/7（dialog 0）、660FBC 7×0x44B sha 673b500c…66e5b18、record0 float bits 0x4336E2D6、tail 30/45/60、clamp 32；5179C0 8535DC=0×7、probe 顺序 1,3,0,2、5×54A790、4×4FADB0；408380 661A7C=0、681DD8=0、661C48[0]=0×7，blit args 0,1,50,0,1,0；420630 29 records×12B、非零 ptr 索引 0,1,2,3,4,6,7,10（6 dumps；dialog 仅 0）、pairfinal ptrs 0x634EA28..0x6629998、dialog 0x68714C8，返回 28；420840 5CEA64=0×7，cmd 20B "status cdaudio ready"、expect "true"、buf 0x80、max 501，MCI IAT 0x74C72160/0x74DC2160/0x73D82160；4274A0 5922C9 f32 bits 0x47800000=65536.0×7、7C4CF4=0，输出 (angle<<6)&0xFFFF；4774A0 5B07D8=[41,42]、5B07E0=[−1,−1,4,35,31,16,18,2]×7，field0 +0x20、kind +4；4FC370 word 82650C=1×7，kind0→4FBBF0、kind1→4FC3F0(a3,0)，a1≠0 → result=4、a3=0。
- **GO**：409F60 stride-32 表 0x5ABC80，i=15..70 +4==0、terminator i=71@0x5AC560 (+4=1)，+8 categories 2×16(15..30)/1×21(31..51)/0×19(52..70)，filter `stricmp_(table_name, a4) != 0` a4="River"@0x7C4B30；525100 只清 0x87F318 偶数 dword 槽（[0x87F318]+8*i），其他 3 数组 stride 4；5BF2B4=0x186A0×7；47A070 7C4D90 stride 112 有 118 非零行（126..255），row141=[0x3F800000×3] 6/dialog 0，row255=[0xC632C632,0xBE10BE10,0xBE10BE10]；4D1BC0 8287C0=8×7、7CBAD4=0、handle 0x10D1×6/0 dialog、IAT 9E8004 per-dump；553880 5C4464 指针×7 各指 dwords 0..7，count 0x89A338=0×7；522EF0 1600 qwords 87E3AC..87B1B4 全 0×7、seed qword 829058=0×7；44F750 rule 0x593486="----------"、fmt 0x59E776=Leaving -> "%s"、0x8527C8 zero×7，layout byte0=13、dword4=3、text off 19 (120 bytes)、terminator 139，call 54D020+0x32、44FC80+0x66；568CB8/568D33 bit-exact lane transforms（dump words 0x6544/0x2D2D/0x6952/0x12B7，dwords 0x42646544/0x2D2D2D2D/0x65766952/0x005912B7）；5701E0 返回 a5（delay_ preserves edx then mov eax,edx；delay_ dump bytes 51 52 2E FF 15 34 F6 58 00 5A 59 C3）；53B040 window values；518330 825FB8/85365D zero×7，record copy from a1+0x2C len 0x28。
- **GP**：403C50 与 418F60 7/7 dump 字节完全相同（sha 2d012f4b…b019、fnv64 0x7923E8F2B60200E3）；**525930 纠错**：dump 代码字节 +0x3F..0x42 = 83 7D FC 02 → 循环上限 2（旧 .asm fallback 的 32 与现场 dump 冲突，未采信）；4CEF70 6 dumps 8108B8=8、81A590 输入 → 48 颜色对：44 原样、4 低亮度转换 0xFF181818→0xFF505050、0xFF131318→0xFF3F3F50，48/48 alpha=0xFF；418B30 591E80 bits 0x3F000000=0.5，9 mapped slot objects 全 byte[+0x1F8]=0x0B、dword[+0x6EC]=0（gate 未通过，branch model-tested with dump f32 0x4284CF88→0x4204CF88）；4D1240 853A98/9C=3840/2160（dialog 640/480），cell0 +0xC=391.5、+8=526.5，无匹配不改写；5027C0 阈值 0x59BDD0 bits 0x42800000=64.0、0x59BDD4 bits 0x40A00000=5.0，bit gate 0x3F000000/0x3F400000；518240 825FA4=0、85365D 64B zero、85367C=0、853690=0。
- **GQ**：0x681DD8=0×7；689448[0]!=0 且 flags byte 0x1；68A224 23 节点、6 个 +0x378&0x10 节点在 16..21；689574/78 的 a1=0..14、a2=16 列 hi=75,lo=0×7；_THRASH_about@0 指针 3 组；5BED00/5BECFC 256/256×6 与 dialog 128/256；5C6240=64、entry0 used=1/handle/cache；72B3E4 非零×7；661A60=8、+0x1F8=0x5/0xB、+0xF8=0x429..0x43E、65A9D0=1087。
- **GR**：4722D0 68A224 23 节点，[+0x380] 序列仅末 index22("Knockout")=255 → 抽出 1 保留 22，head pairfinal 0x52EF880、pause 0x28DF880；421AF0 真实公式 `rnd=5474D8()&0x7FFF`、counter>7 → +0x4000 且 −=10，否则 abs(rnd−0x4000)；ecx=(0x7C3D00*0x69)>>7；7C4CFC=0、5CED20=0×7；7C3D00=100×5/97×2 → scaled 82/79，5CF0C8=6×5/−1×2；4502A0 size 表 [40,168,12,8880,172,108,336]，7 缓存 dword 全非零，seek origin=2(SEEK_END)；523450 8287C8=1×7 → 1600 链，u64 结果 pairfinal 0x053D7420053B9B00、gstatecheck 0x02A470A002A29B00、gstatecheck2 0x02AC59E002AC5920、inputlive 0x02A6732002A49B00、inputlive2 0x02A4732002A29B00、dialog/pause 0；523290 8287C8=1 直接返回 829058=0；55B1E0 9E801C 运行时函数（prologue 55 89 E5 53 57 56 83 EC；0x71291130/0x734E1890×4/0x73200EA0×2），候选 [8,7,1,2,6]、mask [0,0,1,1,0]、5C59F0=4、env 0x5AA79C="VRAMFONTTYPE"；5492B8 9E6D6C=2056、5C39C4=0x548DAC、5C397C=128、9E6D63=1、9E6D68=0×7。

## 4. 下一批（自动继续）
1. **Round 622**：T1 继续（剩 961，size 起点 ~133 B，callers=1 段）→ 8 子代 ×14 = 112（可考虑 16/子代 = 128）。
2. capture_plan 剩余：post-race results overlay（853B74/7C4BE4==2 → 511320→51EEA0→51E990）；4D8050/430450 自然态仍全 0。
3. 其它 lossy sketch；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
4. 每轮结束清理 `build/tmp/wt_roundNNN_*_target` 与已合并 worktree。
