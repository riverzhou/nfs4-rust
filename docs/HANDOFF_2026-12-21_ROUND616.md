# Round 616 交接：T1 65–256 B 8 子代 ×14 = 112 个函数（85–142 B）全部 verified → verified 2855 / partial 301

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21（跨午夜至 12-22 01:54）。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `c0517eb4`。本轮 8 子代：batch EW–FD，各 14 个 T1 analysis_only。

## 1. 计数（Round616 末）

- 起始：verified 2743 / partial 301 / analysis_only 2574 / out_of_scope 751 / untouched 0。
- **结束：verified 2855 / partial 301 / analysis_only 2462 / out_of_scope 751 / untouched 0**（总 6369）。
  - **+112 verified**：EW 14、EX 14、EY 14、EZ 14、FA 14、FB 14、FC 14、FD 14 = 112（**0 partial**）。
  - T1（65–256 B）剩 **1633 − 112 = 1521** 个；T0（≤64 B）已清零。
- `cargo test --workspace` **7757 passed / 0 failed**（7635 + 122 new module tests；log `build/recon/agent_round616/lead/cargo_test_workspace_final.log`）。
- 新模块：`retail_dump_align616_ew.rs`(15 tests)、`_ex.rs`(15)、`_ey.rs`(15)、`_ez.rs`(15)、`_fa.rs`(15)、`_fb.rs`(16)、`_fc.rs`(16)、`_fd.rs`(15)。
- 继续 `CARGO_BUILD_JOBS=2`（8×2=16 核封顶）。

## 2. 本轮各批（全部 verified）

- **EW**（85–92 B）：58B42E, 58BD6F, 462830, 4F6850, 5532E0, 4DC200, 40D080, 5191E0, 432F80, 431D40, 401B90, 403290, 444820, 451AD0。
- **EX**（92–96 B）：464850, 5567B0, 47FEF0, 568B40, 56B700, 56BE80, 558550, 47FC10, 4F2E40, 576180, 45B1A0, 51C4F0, 53D570, 57CC40。
- **EY**（97–105 B）：45D610, 47DC20, 52F4F0, 497AC0, 52A260, 5617A4, 42E4A0, 4896D0, 56B8C0, 41E6F0, 46E960, 489740, 4F3D60, 4514A0。
- **EZ**（105–109 B）：4887E0, 5237A0, 4925B0, 5765F0, 483130, 4950D0, 4EC8E0, 53DC60, 552F90, 452D30, 471DA0, 48A8A0, 52C980, 550790。
- **FA**（109–118 B）：56BB50, 575E40, 52DAA0, 47C6B0, 4AA090, 4F22B0, 56FA60, 5644AC, 43DDE0, 466E10, 41BBC0, 54A448, 5709C0, 442960。
- **FB**（118–121 B）：49DC10, 4F2F80, 5584D0, 49A490, 56BBC0, 56BCD0, 42E8C0, 460CA0, 46E450, 4C69F0, 555300, 466FA0, 514AC0, 53BD70。
- **FC**（122–128 B）：41CC00, 4888E0, 42E9C0, 47EE00, 4520F0, 4C4060, 4094D0, 4213C0, 5562A0, 576D20, 477880, 4B2D60, 518B50, 582970。
- **FD**（128–142 B）：582A90, 46DA70, 42A990, 549A40, 41E620, 4B91D0, 41BB30, 5265A0, 566EE0, 410510, 401AA0, 4E1340, 432480, 52C8F0。

## 3. 重要数值/纠错

- **EW**：0x59A565 f64=0.015625 bits 0x3f90000000000000；853B5C=[559,466,468,669,674,0,470]；7C4CF8/7C3C00/7C4BEC/5CAC78/5CACF4=0×7；pairfinal font table 0x92D6030 224×11B records keys 32..255（style 0x92D5F20 +0x30/+0x20）；0x671118 8 pairs (1065,−2.5)..(1086,2.75)；0x5934CE "Huh?!"×7 及 89A34C strings Tournament/Knockout/High Stakes；racer0 @0x661D98 +0x5B4=0x5CB588 +0xF8=0x429、+0x834=0 与 +0x774=0（8 racers）；dword_81A5D0[0..2]=[0,0]×7。
- **EX**：464850 dword_68A090=23×7；word_5B2EA4[0..23]=[257,257,0,0,257,257,257,257,257,0,257,257,257,257,257,257,0,0,0,0,0,0,0]；score 1000→23、60000→1 并写 68BFD4=1；5567B0 9EC2F4=[17,26,21,30,30,18,20]、9EC2EC=[0,0x105340,…]、9EC2F8=[0x62A4790,…]、u16@ptr=[0xFFFE,0xFFFF,…]；pairfinal n=2→buf=0x1FFFC,left=31,ptr=0x62A4792；gstatecheck n=12→buf=0x0537FFFC,left=30；4F2E40 cfg=[0,0x4F2EC0,0,0,0x1F,0,1]，0x8C 在 edx 穿过 4E4F10 → 547C8C=memset(0x824448,0,0x8C)，824444/824448=0×7；558550 ecx 参数 dead，FIONBIO 0x8004667E+SO_KEEPALIVE(0xFFFF,8)+TCP_NODELAY(6,1)，optval=1/len=4；45B1A0 f64@0x5938ED=0.5×7，v3=v6*0.5*v6*field20、v2=0.5*v5*v5，ret (f32)(r3*v2+v3)，3,2,10,5→42.5；53D570 两个 1800B 表 7/7 相同（fnv64 0xb6950aabcb7c5233），field1[0..23]=[6,3,41,42,5,19,31,1,35,39,16,2,18,4,13,14,22,20,32,36,49,12,33,0]，loop 50；57CC40 byte_5C6CFC 128B 表 7/7 相同，0x7B 特殊，0x40 分支 16-bit 对齐其余 8-bit。
- **EY**：45D610 f32[0x681460] bits=0；52F4F0 89A33C=153968416/89A340=153968656 (pairfinal)，dialog 0；497AC0 ids 0x32E=814/0x2FD=765，caller eax=0x10E/0x10F/0x333/0x331，table offsets 24180/23617；52A260 magics 0x6D44414D/0x6544414D/0x6B44414D；5617A4 alphabet 0x5C7A5C="0123456789abcdef"，caller widths 4/8；42E4A0 5CF094=1/0、5CEA70=2/1、7C3CF0=100/97；56B8C0 dump bytes 53 55 89 E5→0xE855、"0123"→0x3333；41E6F0 5CD0C0=0xFFFFFFFF stride 24；46E960 689488[0..7]=0、741CC4=−1、stride 136；4F3D60 65A9D0=1087、row0 bits BF66E200/3FF3C880、dbl_59A485=1024.0；4514A0 7C4B80=1、7C4CE0=1、5B82F4/5B82F8=−1。
- **EZ**：8287C8=1；history ring 0x7293A0（dialog [0]=0x68C870）；5B81B4=0xB；strings "Resume"/"Yes"/"No"；Data\FeArt\mouse.fsh；profile table 0x8B0068 vs 0x8AF960；pairfinal STREAM 0x536F964（count=21, entry0=[0x900,2]）；9ED650=0。
- **FA**：0x660EF0 表 FNV64（pairfinal/pause/dialog）；7C3CB0=[1,6,3,2] 与 [2,6,3,1]；684A28 0x1640 全零块；9E6D50/9E6D54/853B5C 7 dumps；5C5774=450；7C4D04=2；字符串 59F42B/59F455/592D5D/592D66/598148/59814F。
- **FB**：597939 f32=65536.0；853B5C=[559,466,468,669,674,0,470]；5C399C=[0xBD0C×5,0x13E28,0xBD0C]；9F0348=0×7；8526B0=0×7；8AF088 row0 ptr chain *(ptr+28)=0；72B3E4 非零×7。
- **FC 纠错**：`sub_4094D0` jump table 有 17 entries，所以 a2=18 是 AND/default 路径（反编译说 2..17）；`sub_4B2D60` 字段是 sign-extended i16 @+0x26/+0x28/+0x2a/+0x2c；`sub_576D20` 在 object+0x32 存 LE word（bytes BE EF → 0xEFBE）；dialog 对 64F1A4(0)、5CBD00(0)、68DB34 rows 有差异。
- **FD**：582A90 0xffff mask at +5、psrlw 1 at +0x50、psrlq 15 at +0x57，interp 0.5/0.75→500/750；46DA70 [68943C] 非零、[687C48]=1、[689DAC]=1×7 → early return 1；42A990 5BD2DC[6]=0x59BAE8 "Data\Audio\SFX\"、0x5922F5="fesfx"；549A40 9EF370=1→return 0、9EF384=0x54B760、9EF371=127、9EF372=32；41E620 7C4CFC=7C4CF8=0×7，f64 0.9/0.6，150.0=0x43160000，pairfinal vec distance 7.9536<150→1；4B91D0 729284=[1,1,1,1,1,0,1]，live player results 23385/7863/23247/15331 (sar16)；41BB30 853B5C→+64，5F4 0→1×4；5265A0 5CF0B0=2×6(dialog −1)、87F334=0×7、7C3D08=100/97；566EE0 5C6240=64×7，slot0 byte=1,slot1 byte=0→return 1；410510 live player (idx,c5c4)=(1086,7),(1083,6),(3,6),(1084,6)，record f44=f48=1→counters +150；401AA0 q=0x5CB860/0x5CB7F8/0x5CB860/0x5CB790，[q+3C]=0×4；4E1340 dump tables 0x5BCA14(19 dwords)/0x5BCA60(38 dwords)；432480 [655B9C]=135×6，record0 count=399，0xFF414683→0xFF585858；52C8F0 IAT 58F4F0=0x778E00C0×5/0x77B800C0×2、58F5D0=0x778DE8C0×5/0x77B7E8C0×2。

## 4. 下一批（自动继续）
1. **Round 617**：T1 继续（剩 1521，当前 size 起点 ~142 B）→ 8 子代 ×14 = 112（或 16/子代 = 128）。
2. capture_plan 剩余：post-race results overlay（853B74/7C4BE4==2 → 511320→51EEA0→51E990）；4D8050/430450 自然态仍全 0。
3. 其它 lossy sketch；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
4. 每轮结束清理 `build/tmp/wt_roundNNN_*_target` 与已合并 worktree。
