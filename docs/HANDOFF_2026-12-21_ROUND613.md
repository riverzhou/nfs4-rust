# Round 613 交接：T0 分层批量 8 子代 ×28 = 224 个 tiny 函数（callers=0 段）全部 verified → verified 2372 / partial 301

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21（跨午夜至 12-22 00:02）。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `a372546d`。本轮 8 子代：batch DY–EF，各 28 个 ≤64 B analysis_only（callers=0 段）。

## 1. 计数（Round613 末）

- 起始：verified 2148 / partial 301 / analysis_only 3169 / out_of_scope 751 / untouched 0。
- **结束：verified 2372 / partial 301 / analysis_only 2945 / out_of_scope 751 / untouched 0**（总 6369）。
  - **+224 verified**：DY 28、DZ 28、EA 28、EB 28、EC 28、ED 28、EE 28、EF 28 = 224（**0 partial**）。
- `cargo test --workspace` **7327 passed / 0 failed**（7202 + 125 new module tests；log `build/recon/agent_round613/lead/cargo_test_workspace_final.log`）。
- 新模块：`retail_dump_align613_dy.rs`(10 tests)、`_dz.rs`(17)、`_ea.rs`(24)、`_eb.rs`(14)、`_ec.rs`(29)、`_ed.rs`(16)、`_ee.rs`(4)、`_ef.rs`(11)。
- **T0 ≤64 B 剩余：539 − 224 = 315 个**（下一轮 8×28=224 后余 91，再一轮收尾）。
- 继续 `CARGO_BUILD_JOBS=2`（8×2=16 核封顶）；子代只跑定向 test，workspace 全量由 lead 跑。

## 2. 本轮各批（全部 verified）

- **DY**（28v）：nullsub_13, nullsub_14, nullsub_6, nullsub_15, nullsub_7, nullsub_17, 5490E0, 54DCD4, 557310, 559570, 557C00, 5771C0, 5831D0, 583C80, 5847F0, 5852D0, 587650, 587A50, 54AF85, 54E210, 5592F0, 5684F1, 57B67B, 54CB30, 553AA0, 564580, 564680, 573D30。
- **DZ**（28v）：573D40, 548950, 54CA20, 54D630, 5519C0, 5519D0, 551A10, 551A20, 551A60, 551A70, 551AB0, 551AC0, 55C9E0, 55C9F0, 56B7C0, 5804B0, 585E90, 586450, 54AF7D, 54AF8A, 54AF92, 54E880, 551A00, 551A50, 551AA0, 551AF0, 55A4F4, 55AFB0。
- **EA**（28v）：55AFF0, 55F300, 55F510, 56BE20, 54DAB0, 559740, 570370, 545980, 548C44, 54AF73, 54AF9A, 554070, 554140, 557C50, 5701D0, 551070, 553950, 553C20, 555140, 55CEE0, 55F2A0, 57A300, 57A6A4, 57AA58, 57AE30, 57BAD4, 57BED0, 553A80。
- **EB**（28v）：566AA0, 47C1E0, 4BE3A0, 4E5980, 4E5990, 4E5B90, 51A9C0, 51ACE0, 4010A0, 45EE30, 46F900, 47C1F0, 47D6D0, 490310, 513AE0, 513AF0, 516330, 517A90, 52EC10, 560590, 572998, 54F930, 5590C0, 565DF0, 54AB60, 557C10, 5605A0, 56C790。
- **EC**（28v）：56C9B0, 554300, 560610, 401080, 4BCB50, 54DCC0, 55B760, 570190, 574E70, 497280, 4F85C0, 4F85E0, 55F340, 55F560, 566980, 57B6C0, 57B810, 48F850, 4A8960, 4A8980, 4A93D0, 4A93F0, 4A9960, 4A9980, 4A9F50, 4A9F70, 4EC6F0, 548BEC。
- **ED**（28v）：557370, 4B2650, 4BEB00, 4BFAA0, 5450C7, 5519E0, 551A30, 551A80, 551AD0, 551C40, 56BAD0, 5701B0, 4654B0, 517A70, 553930, 56C9D0, 56FEC0, 572230, 4217A0, 465180, 46FA60, 46FA80, 46FD30, 4702B0, 4762F0, 476310, 476330, 476350。
- **EE**（28v）：4795E0, 47BF80, 487030, 4879E0, 487B00, 48E290, 48FA00, 48FE80, 494E30, 494E80, 497400, 497420, 49D4B0, 4A1460, 4A1F30, 4A3080, 4A61E0, 4A6260, 4A75D0, 4A7B00, 4A8080, 4A80A0, 4AAC20, 4AAC40, 4AB260, 4AB470, 4AD3C0, 4AE760。
- **EF**（28v）：4AF190, 4AF2F0, 4AF3D0, 4B2670, 4B3000, 4B3020, 4B68E0, 4B6CF0, 4BCB30, 4BE200, 4BF2E0, 4BF400, 52EC20, 541900, 541D10, 546B30, 55F4C0, 571590, 46F940, 51A9A0, 552170, 566D40, 448520, 462810, 4652A0, 4652C0, 46FAA0, 46FDB0。

## 3. 重要数值/纠错

- **DY**：6 个 1B `c3` nullsub；3 个 `31c0c3` zero stub；9 个 field getter `8b00c3`/`8b40<off>c3`（off 0x00/0x38/0x04/0x1C/0x24/0x18/0x1C/0x04/0x04）；54AF85 = `f7d8595bc3`（neg eax; pop ecx; pop ebx; ret）；54E210 `31c0c21800`（ret 0x18）/5592F0 `31c0c20800`（ret 0x8）；5684F1/57B67B `558becc9c3` 空帧；54CB30 `b8e0445c00c3`→0x5C44E0，7/7 head [0x57494E44,0x280,0x1E0,0,0,0x280,0x1E0,0x27810]（sibling 5C44A8 末 dword 0x17810）；5C70B8=0、9F0348=0（邻 9F0344=0xFFFFFFFF）、5C6208=0（5C6204=[0x2F,0x2C,0x2C,0x2F,0x2E,0x10,0x2F]）、5C3D1C=1。
- **DZ**：573D40=`b808000000c3`→返回 8；548950=`ff058c3a5c00c3`→inc dword[5C3A8C]（dump 7/7=0）；54CA20→EAX=0x5C44E0 + EB 19→0x54CA40（5C44E0 首 4B=44 4E 49 57）；54D630→xor eax,eax + E9→0x566DA0；8 个 EBX 缩放 thunk 0x5519C0..551AC0（sar ebx,1/add ebx,ebx→0x5649F0/0x56AFAC/0x564704/0x564868）+ 4 个 0x551A00..551AF0（shl ebx,2→同 4 后端），由 0x5C438C..0x5C440C 表引用；55C9E0/F0 inc/dec dword[9EDAE0]（7/7=0）；55A4F4 or byte[9E6CB4],2（7/7=0x02）；55AFB0 zero-ext byte[9EDAB3]（7/7=0）；56B7C0 add ebx,ebx +E9→0x548660；5804B0 xor eax,eax +E9→0x54A790；585E90/586450=`mov eax,[eax+0xD4C]; ret`；54AF7D/8A/92=eax +0x100/−0x100/−0x200；54E880=mov eax,0x424D5144(1112363332), ret 0x18。
- **EA**：3 calls：554070+3→0x553FB0、554140+3→0x554080、55F2A0+0→0x55F0E0；5 tails：55F300/55F510+3→0x5761E0、56BE20+3→0x548660、548C44+5→0x54D560、5701D0+5→0x56E170；2 branches：553C20+3→0x553C30、55CEE0+3→0x55CEBB（dump stub 均 31c0c3）；byte_9EDAB6、dword_5C4468/5C451C/5C70A4/5C70A8 7/7 全 0；548C44 的 0x5C4556 为 FILE-like 对象：前 8B=0、+8 缓冲指针（0x1C1830 等 7 值）、+12=2、+16=1 7/7。
- **EB**：7 个 13B 函数把 EAX 存 [ebp-4] 后原样返回 EAX；7 个 15B 函数返回 0；54AB60 独立 17B 零返回；47C1F0 写立即数 0x0082651C 到 dword_5B3850；490310 清 dword_729434（7/7=0）；517A90 清 dword_853690（7/7=0）；560590/5605A0 尾跳 0x547CA1（dword_9EED20=0 7/7），后者第二参翻倍；5590C0：word[[a1+0x14]+6]!=0 跳 0x5590E0 返 0，否则 0x5590D0 返 1（邻字节 7/7 `b801000000c3` 与 `31c0c3`）；54F930 回调 0x551490、thunk 0x58E896（jmp [0x58F4B4]→DirectDrawEnumerateA），IAT 7/7 [0x739AE180,0x73B3E180×4,0x73A4E180×2]；572998 edx=1、eax=0x5AAC28（"return from \"terminate\" function!" 7/7），尾跳 0x572B70；565DF0=12*a1+52；557C10 edx=ecx=base+8；56C790 ecx=1,ebx=0。
- **EC**：28 段 7/7 一致，11 direct call、1 tail jmp（560610+13→0x547CA1）、3 indirect slot（55B760+11→[0x9E7FD8]；4F85C0/4F85E0+10→[0x58F5E8]）；dword_9EED20=0、821B38=0 7/7；5C597C 7 ptrs；slot_9E7FD8/58F5E8 非 0 7/7；字符串 5AAED8 "ATA\r"、59A9E3/59AA2F debug strings；4BCB50 EAX identity；497280 返 0；55F340/55F560 load dword[a1+0x3C] 调 0x575E40；574E70 调 0x575F00(eax=a1,edx=4,ecx=this,ebx=0x5AAED8)；8 个 4A89xx..4A9Fxx 清 word[a1+0x5C] 返回 a1；4EC6F0 OR a1 入 dword_821B38；548BEC 调 0x564F70(eax=a2,edx=a3,ebx=a4)。
- **ED**：9 direct call、1 indirect `call [esi+0x50]`；572230 虚拟调用 EAX=[a1+0x10], ECX=a2, EDX=0, EBX=0x3C，栈参 a3（callee ret 4）；5519E0/551A30/551A80/551AD0/56BAD0：`lea eax,[ebx*4]; sub eax,ebx` → EBX=3×原 EBX、ECX=原 EAX；56C9D0 dump 表 word_5C6F8C[128]（FNV64 0xC48A7F4A9CE3AEA2，[32]=0x8140,[65]=0x8260,[97]=0x8281,[127]=0x81A6）；56FEC0 IAT 0x58F73C=__imp_WSACleanup（0x76116400×5,0x77956400×2），thunk 0x58E8E4=FF 25 3C F7 58 00；465180/46FD30/4702B0 写 vtable 0x5B2708/0x5B2C4C/0x5B2D2C（dword 0x006C0D54 7/7、0x006C9C9C 7/7、0x0068ECB4 6/7 dialog 0x006AEFDC）；557370 调 56E540(eax=0x9EC374,edx=0x557350,ebx=0)（9EC374 首 dword 7/7=0）；551C40 0xFF 跳过目标字节、其余复制，do…while(--n)（模型 n≥1）。
- **EE**：19 个 identity 行共享同 body（sha256 139e3fb0…，`mov eax,[ebp-4]; inc dword [ebp-4]; ret`）；9 个 record setter `mov dword [eax+0x2C], imm32; xor eax,eax; ret`（record/imm/label：487030→0x5B7654 "FORCE_STICKVOLUME"、4879E0→0x5B781C "CARSHADE"、487B00→0x5B788C "germanonly"、48E290→0x5B7E74 "T00"、48FA00→0x5B8008 "SET_PLAYERNAME1"、48FE80→0x5B80B0 "SET_PLAYERNAME1"、49D4B0→0x5B8328 "MMT00"、4A1460→0x5B866C "B01"、4A1F30→0x5B876C "R00"）；28/28 无 direct call；每个 target EA 在 7/7 dump 的 [0x5B0000,0x5C0000) 对齐槽出现（29 槽，487030 两个）；record+0 是 live object 指针（record0 dialog=0x6C9094、其余 0x694894）。
- **EF**：15 个 25B 函数共享同 body（sha256 139e3fb0…，返回 a1，`+18 inc dword [ebp-4]` 死栈槽）；5 个 27B 函数共享同 body（sha256 773d50cc…，`+21 xor eax,eax` 返 0）；8 个特殊：546B30 = SetEvent(a1)→CloseHandle(a1)（IAT 0x58F634/0x58F4BC）；55F4C0 = 575B80([a1+0x3C],a1); [a1+0x38]=0; return 1；571590 = 56E540(0x9EC33C,0x571430)（9EC33C 16×00，回调首 16B `53515657…`）；46F940 byte[a1+8]|=1 返 a1；51A9A0 dword[a1+0xAC]=0 返 a1；552170 清 9E6D54/5C445C/5C4458 返 0；566D40 = SetLastError(0)→SetCurrentDirectoryA(a1)（IAT 0x58F640/0x58F620）；448520 = return (*(fn*)(a1+0x588))(a1)；仅 2 direct call：55F4C0+6→0x575B80、571590+17→0x56E540。

## 4. 下一批（自动继续）
1. **Round 614**：T0 ≤64 B 剩余 **315** 个 → 8 子代 ×28 = 224（之后余 91，再一轮收尾）。继续 `CARGO_BUILD_JOBS=2`。
2. 之后 T1 65–256 B（12–16/子代）；T2 ≥257 B（6–8/子代）。
3. capture_plan 剩余：post-race results overlay（853B74/7C4BE4==2 → 511320→51EEA0→51E990）；4D8050/430450 自然态仍全 0。
4. 其它 lossy sketch；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
5. 每轮结束清理 `build/tmp/wt_roundNNN_*_target` 与已合并 worktree。
