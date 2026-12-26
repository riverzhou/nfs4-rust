# Round 617 交接：T1 65–256 B 8 子代 ×14 = 112 个函数（142–252 B）全部 verified → verified 2967 / partial 301

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21（跨午夜至 12-22 02:38）。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `01935c70`。本轮 8 子代：batch FE–FL，各 14 个 T1 analysis_only。

## 1. 计数（Round617 末）

- 起始：verified 2855 / partial 301 / analysis_only 2462 / out_of_scope 751 / untouched 0。
- **结束：verified 2967 / partial 301 / analysis_only 2350 / out_of_scope 751 / untouched 0**（总 6369）。
  - **+112 verified**：FE 14、FF 14、FG 14、FH 14、FI 14、FJ 14、FK 14、FL 14 = 112（**0 partial**）。
  - T1（65–256 B）剩 **1521 − 112 = 1409** 个；T0（≤64 B）已清零。
- `cargo test --workspace` **7876 passed / 0 failed**（7757 + 119 new module tests；log `build/recon/agent_round617/lead/cargo_test_workspace_final.log`）。
- 新模块：`retail_dump_align617_fe.rs`(14 tests)、`_ff.rs`(15)、`_fg.rs`(15)、`_fh.rs`(15)、`_fi.rs`(15)、`_fj.rs`(15)、`_fk.rs`(15)、`_fl.rs`(15)。
- 继续 `CARGO_BUILD_JOBS=2`；T1 函数较大（单函数 142–252 B，100+ 行 Rust 模型），每子代 14 个约 40–55 分钟。

## 2. 本轮各批（全部 verified）

- **FE**（142–151 B）：5487C0, 4F15A0, 54A560, 564590, 52C850, 554240, 427670, 491DC0, 491E60, 4727E0, 522FF0, 4A6950, 489D20, 4F24A0。
- **FF**（151–157 B）：582B10, 563830, 56A940, 463DB0, 48AB00, 401BF0, 4A6B20, 4CE480, 52A120, 41AC70, 442E50, 465F20, 469940, 4979C0。
- **FG**（157–165 B）：5829F0, 49D850, 491060, 4F1500, 4878F0, 4EEBA0, 4406C0, 56A9E0, 4F1E40, 4F2CA0, 463D00, 4754E0, 49F400, 515A70。
- **FH**（165–182 B）：579CF0, 421C10, 46D630, 54AB80, 5131B0, 53D690, 55ED20, 490570, 42E360, 4522C0, 49CD70, 5468E0, 568C00, 4337D0。
- **FI**（182–198 B）：47C720, 4BC880, 452FD0, 47F4A0, 410450, 53D900, 56DC70, 473A00, 404680, 492020, 54F1C0, 450800, 465FC0, 491BE0。
- **FJ**（199–217 B）：43F790, 52FD80, 553700, 44FAA0, 53DB90, 4A7C40, 4BA9C0, 450000, 471E10, 4660E0, 56F680, 4BCC10, 4E9B50, 4B9450。
- **FK**（220–235 B）：534F80, 516730, 53E290, 44F9B0, 4F33A0, 551130, 48A740, 56BEE0, 4A3200, 4F23A0, 4BC660, 530630, 544ED0, 55CEF0。
- **FL**（239–252 B，含 65 B 的 4319C0）：582C40, 40A560, 48DF60, 5076B0, 4C6380, 46EF20, 4A4B50, 402970, 4C6F40, 40FE70, 4A3FC0, 506FB0, 419780, 4319C0。

## 3. 重要数值/纠错

- **FE**：[9E6D0C]=0x005490F0×7、[9EF370]=1×7、[898B18]=2304×6/dialog 2048、[5C397C]=128×7、[8287C8]=1×7、f32 86FAB0=0x40C00000×6/dialog 0、f32 59ED7E=0x41000000×7；54A560 用真实 slot0：entry+0x16=1(dialog 2)、[*entry+4]=0x100、u16+0x1C=22050、566198(0)=177008/177556/177092/178796/178364/174560/175668 → out2=8027/8052/8031/8108/8089/7916/7966；491DC0/491E60 pairfinal 表 rows 0..24：rows16..20 回调列 0x4BCB30/0x4BCB50，起始 word=14，row24 终止，返回 35*24=840（dialog 47 行表不同）；4727E0 字符串 .VIV(0x5944E5)、car(0x5944D8/DC/E0)、\(0x597A87)。
- **FF**：5C6C88=20×7；5C3930=16；68210C 30 dwords 0；68C870 record0 +0x20=0x00640000>>16=100 与 +0x22=0x00020064>>16=2；player 5b0=0、5b4=[0x5CB860,0x5CB7F8,0x5CB860,0x5CB790]、5a9=0；661A0C=0、5BA268=[0x3f800000,0,1.0×5]；682520=0；f64 594187=9.0(0x4022000000000000)、59418F=6.0(0x4018000000000000)；4CE480 全局 7C3DC0=4,7C3DB8=2,853A98=3840×6/640,7C4BEC=0；52A120 obj0 count 5(pairfinal)/6×6；4979C0 82650C=1。**纠错**：4A6B20 调 530080 用立即数 eax=0x235（不是 caller ecx）；41AC70 第一次 4E9D20 返回 eax 喂给第二次调用（7C4CF0 mismatch 时）；4CE480 用 closure 模拟 callee edx 返回（dump callee 4CE520 留 edx=0）。
- **FG**：5C3998=0、727524=20（row17 key18/3840/bpp32）、5BCFC8=131072、5C44A8/5C44E0 magic 0x57494E44 + 640x480、823E00/823DFC/82651C/826518=0、68210C 30 dwords zero、72939C starts 0 vs dialog 41、729284=[1,1,1,1,1,0,1]、853A98=3840/640、0x5979A5="...."/0x5979AA="..."、8526DC..E8=0、515CC0 callback bytes。
- **FH**：trig table 0x5C6884[257]（[64]=0x61F7,[192]=0xEC83,[256]=0x10000）；5CEFDC=0×6/1(pause)；fSwap 非零 7/7，display rects 3840×2160/640×480；handle 5C3AC0=−1×7；661950[0]=0x65B030→*ptr=2 与 661958[0]=0x65F1D0(pause)→*ptr=0x17=23；8B0068/8B0770 表 50×36B；72B448..72B590 zero×7；jump table 0x5468C0 7/7 相同；5AEF30=10.0、5AEF34=20.0、5AEF3C=0.1 bits 0x3DCCCCCD×7。**非显然语义**：421C10 32-bit imul wrap 再 /65536；54AB80 strncpy count 是 index（不是 0x104）；53D690 clear 路径返回 dest 指针 base+36*a2+8（copy 路径返回 28）；42E360 第二次 42F190 带 a8=1；490570 读 unaligned +0x26/+0x2A dword（sign-extended low word）。
- **FI**：89A34C 表项 0x21D→offset 0x53C0="Modem"；7C3C4C=0；68C640=0；4BC880 JT 0x4BC864 [2]=0x4BC8C9 其余=0x4BC8FD；729284=[1,1,1,1,1,0,1]；live w5e=[48513,0,15561,15645]；825D6C=0；452FD0 0x40B pair buf，comparator 0x452F80，5B64B4 pairs ids 3/4/5/6/0x16/0x1e/0x1f/0x1a；47F4A0 7266C8..7266E4 全 0×7；410450 live idx=[1086,1083,3,1084], f44=f48=1, c5c4=[7,6,6,6]→d804=0x41300000，7C4CF0=0；53D900 5BD2E0→0x59BAA6 "SaveData\\"；8B0E78="SaveData\\carspecs\\player2.spc"；56DC70 0x5ACBC=19 FB 79 10 01 00 00 00→57E8B0、0x20659=31 FB 02 20 00…→57CE90、payload 0x11223344→0x00443322；473A00 68A5BC=1、68A4B8="SaveData\\Cars\\"、5944F6="traffic"；404680 f64 59111F=6.5、853B5C=[559,466,468,669,674,0,470]、live 5B0=0 short-circuit；492020 pairfinal 68DB34 first-zero 13→455、dialog 15→525（39 filters）；54F1C0 IAT 58F7BC/58F750/58F7F4/58F7A0/58F764、9ED664=640,9ED668=480×7；450800 7 slots=[6047166,6047192,6047270,6047218,6047244,6047140,6047114]×7、4500D0+5462D0×7；465FC0 5 objs flags=[0x40,0,0x40,0x48,0]×7、7C4CDC=0、imm 0x81 +0x54 / 0x7E +0x83；491BE0 729288=0×7、cb 0x4ab260/0x4ad3c0、tick 938419、dialog entry3 cb=0, entry6 w22=1。
- **FJ**：4B9450 负 a2 分支 = 4B945F xor edx→0；4B9260 push/pop edx 保留；factor=0.0。
- **FK**：0x534F60 jump table、0x821B30/34 输出值、0xA1133C 默认缓冲、0x5B4810 标签表 [1028,1029,1032,1032]、0x5B9258 有符号字值、0x8C19xx display 状态、0x9EDAF0 slot 数组。
- **FL**：flt_5C8F14=0x377FFC9C、5C3A3C identity、5BEC28 weights、64F1A4 record0 bits、689440/689444/689448、7C3C04 magic 0x18A4/count 8/tag→value map、racer0 0x661D98 与 inputlive racer1 0x66286C 字段、7C4BF8/7C4CF0/5CCF28 zeros。

## 4. 下一批（自动继续）
1. **Round 618**：T1 继续（剩 1409，size 起点 ~252 B）→ 8 子代 ×14 = 112（可考虑 16/子代 = 128，单函数更大需注意时间）。
2. capture_plan 剩余：post-race results overlay（853B74/7C4BE4==2 → 511320→51EEA0→51E990）；4D8050/430450 自然态仍全 0。
3. 其它 lossy sketch；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
4. 每轮结束清理 `build/tmp/wt_roundNNN_*_target` 与已合并 worktree。
