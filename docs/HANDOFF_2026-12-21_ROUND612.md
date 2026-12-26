# Round 612 交接：T0 分层批量 8 子代 ×28 = 224 个 tiny 函数 → 223 verified + 1 partial → verified 2148 / partial 301

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `cdfcde80`。本轮 8 子代：batch DQ–DX，各 28 个 ≤64 B analysis_only。

## 1. 计数（Round612 末）

- 起始：verified 1925 / partial 300 / analysis_only 3393 / out_of_scope 751 / untouched 0。
- **结束：verified 2148 / partial 301 / analysis_only 3169 / out_of_scope 751 / untouched 0**（总 6369）。
  - +223 verified：DQ 28、DR 28、DS 27、DT 28、DU 28、DV 28、DW 28、DX 28 = 223。
  - +1 partial：DS 的 `sub_43A620`。
- `cargo test --workspace` **7202 passed / 0 failed**（6974 + 228 new module tests；log `build/recon/agent_round612/lead/cargo_test_workspace_final.log`）。
- 新模块：`retail_dump_align612_dq.rs`(29 tests)、`_dr.rs`(29)、`_ds.rs`(29)、`_dt.rs`(24)、`_du.rs`(30)、`_dv.rs`(29)、`_dw.rs`(29)、`_dx.rs`(29)。
- 效率：23:00→23:35 左右约 30–35 分钟。T0 ≤64 B 剩余 **3169 中的 ≤64 部分：763 − 224 = 539** 个。
- **CPU 限流生效**：子代 cargo 命令加 `CARGO_BUILD_JOBS=2`（8×2=16 核），实测负载 ~59% 而不是 100%。

## 2. 本轮各批（DQ–DX）

- **DQ**（28v）：416520, 452080, 4B6FE0, 55DEB0, 55DEE0, 55EFB0, 560320, 56F9F0, 408350, 461320, 475AF0, 475B20, 475B50, 475F10, 480100, 4B6FB0, 4B7010, 522A70, 53CA20, 545950, 5601C0, 56631C, 566640, 568110, 56ADE0, 57CB00, 4528C0, 453550。
- **DR**（28v）：49DD70, 4B2DE0, 4B70B0, 551080, 432780, 475A80, 486BB0, 489550, 489620, 4BCBE0, 4EB1B0, 4EB1E0, 503F00, 505480, 5054B0, 545440, 564AF0, 4EBDD0, 4FC5B0, 549A10, 557550, 5646C0, 573D50, 576E30, 41DF30, 48AEF0, 4E8E20, 5115C0。
- **DS**（27v/1p）：5116E0, 52A230, 537AF0, 54D5C0, 54F3C0, 57C5C0, 42E170, 461B40, 461B70, 4CEF40, 4D0010, 465D30, 47F150, 487990, 48E910, 4CEF10, 4DE4F0, 4EA5B0, 54C0C0, 412210, 4B7080, 510D90, 510DC0, 521030, 41C620, 451B30, 451B70；partial **43A620**（prefix 0x24 B + suffix 6 B 7/7 一致，但 +0x24 的 call rel32 在 7 份 dump 各不相同：目标 [0x02A70000,0x06D90000,0x0BBC0000,0x07960000,0x0BBB0000,0x07090000,0x06E30000]，均不是反编译命名的 0x539F80）。
- **DT**（28v）：451BB0, 451BF0, 451C70, 451CB0, 451CF0, 451D30, 4758C0, 4B7040, 4F7A60, 52E5A0, 541800, 549068, 556840, 563A90, 56977C, 487CB0, 487CF0, 4A7700, 4A7740, 4C1530, 4C65A0, 54F300, 4160C0, 475AB0, 48E9F0, 48EB30, 4CA690, 4FC5E0。
- **DU**（28v）：511730, 5135E0, 55C940, 4092A0, 409550, 48E0F0, 4A37D0, 4AB680, 5211A0, 528CE0, 5520C0, 57FD40, 471FC0, 4895E0, 49EC60, 549EB0, 42E0B0, 431790, 475BD0, 48AC90, 4C6620, 5047C0, 52A990, 5532A0, 55B130, 574000, 5808B0, 427D90。
- **DV**（28v）：475370, 511370, 511540, 52A1C0, 42E7E0, 44EFA0, 453950, 460A10, 463C80, 497440, 4DE380, 5345E0, 56DEC0, 4017D0, 41C4C0, 438750, 4501E0, 48E720, 4A19D0, 4EF040, 5057C0, 53D530, 54F340, 5552A0, 55A960, 57C9B0, 4103E0, 4217F0。
- **DW**（28v）：451EE0, 4AA110, 4D1910, 5215E0, 52E340, 552C90, 489850, 4C00F0, 519F60, 557FF0, 42C510, 438550, 43A6F0, 487840, 4BFC50, 510A10, 511580, 515690, 518060, 5183B0, 5183F0, 52C1B0, 52C6C0, 431AE0, 472070, 482030, 4893D0, 489650。
- **DX**（28v）：48E7C0, 505FB0, 537890, 563D88, 404740, 429CE0, 569D68, 56EEA0, 40CCC0, 430410, 432F40, 4D0040, 4F2270, 510C50, 517D70, 52A0A0, 5493C0, 55CDE0, 567C00, 427DD0, 432F00, 513C50, 518510, 52E3E0, 54F290, 56F8C0, nullsub_11, nullsub_12。

## 3. 重要数值/纠错

- **DQ**：dword_67EC10=12/table 0x67EB44；字符串 "go%02d"/"%sgengo.viv"/"%strkgo.viv"/"Hangup - lineDrop processed\n"；9EF370 byte=1；0x9E6DC0[16*a1+5] 112 kind bytes 从不为 3；i16 表 0x5B0798 7/7 一致。
- **DR 纠错**：4EB1B0/4EB1E0 的 `mov eax,0x5BCFB0` 是地址常量（不是内容），两函数仅 +35 的 rel32 不同、均 call 0x4EB320；503F00 调 0x545990(eax=0x59C662, edx=0x800000, ebx=0, ecx=a2)；4FC5B0 用 EDX 构造 edx+1 作首个 buffer 参数、ECX 原样作第四参；557550 EAX 原样传入 56F9F0，栈三字 {a2&0xFF000000, a2&0xFFFFFF, a1}；573D50 第二调用前 ecx 已清零，随后写 dword_5C3908=0、5C39BC=0；**5646C0 是 564690 的共享 44B 尾部块**（je 目标在入口之前）。
- **DS**：42E170 的 `ecx=((dword_7C3D00<<7)-g)>>7` 不是 g（g=0x64→99×5 dumps，g=0x61→96×2）；57C5C0 scale 0x5AB45C=256.0，dump 0xA12FB0 head [0,256,512,768]，signed-byte 索引 table[128]=−32768、[255]=−256；451B30/70 scale 0.01 bits 0x3F847AE147AE147B，0x67EAC0/C4 48-dword head；41C620 jump table 0x41C5F4 9 entries（13,17→1）；54F3C0 thunk 0x58E89C=ff25b0f45800 与 IAT 0x58F4B0。
- **DT 纠错**：4758C0 bswap dword 后 call 0x54D220 (fwrite_: EAX=buf,EDX=4,EBX=1,ECX=stream)；4F7A60 实际参数在 EBX/EBP（ebx=0x59A744 "NoErrorReporting"、ebp=0x59A710 "NFS4"）→ GetPrivateProfileIntA("NFS4","NoErrorReporting",...)，5C39A0=1、IAT 0x58F630；487CB0/487CF0 两次 545B30 的 EAX 分别是 dword[a1+4] 与 a1（反编译误印 a2）；4A7700/4A7740 ECX 未被写（0x4A7A60 的 ECX 实参即传入 ECX）；4FC5E0 8 字节栈记录只写 byte0=3、dword+4=dword_9E6D54，bytes1..3 未初始化，7/7 word_82650C=1 守卫不进入；56977C 的 5C5F80/84 均=0x560B04 且首字节 C3 → lock/unlock 空操作；4CA690 0x510C00 快照→510C90(a1,snapshot)→510B00 清空；54F300 9EDAB1=1、5C4330=0、5C4334=1 → 不调 unhook，EAX 未定义。
- **DV**：28 段 code 7/7 一致，48 条 direct call；indirect call 编码核对 FF 55 FC(453950)、FF 15×3(5345E0)、2E FF 15×2(54F340/55A960)、FF 90 B0 0D 00 00(57C9B0)；数值如 7C3CFC=[0x64×5,0x61×2]、5B05A0=0x3DCCCCCD、5ABC0C=[0,1,2,3,4,4,5,6]、IAT 58F7F8/58F514、9F635C=[0x57AFC0×6,0x57AB7C]；字符串 spdRA.bin/spdFA.bin、rb、compare/compare2、playpan。
- **DW**：40 direct calls 全部 code pin 7/7 一致。
- **DX**：41 direct call rel32 解码自 dump 字节；per-dump 全局表。

## 4. 下一批（自动继续）
1. **Round 613**：T0 ≤64 B 剩余 **539** 个 → 8 子代 ×28 = 224（2–3 轮清空），继续 `CARGO_BUILD_JOBS=2`。
2. 之后 T1 65–256 B（12–16/子代）；T2 ≥257 B（6–8/子代）。
3. capture_plan 剩余：post-race results overlay（853B74/7C4BE4==2 → 511320→51EEA0→51E990）；4D8050/430450 自然态仍全 0。
4. 其它 lossy sketch；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
5. 每轮结束清理 `build/tmp/wt_roundNNN_*_target` 与已合并 worktree。
