# Round 619 交接：T1 65–256 B 8 子代 ×14 = 112 个函数（79–93 B，callers=1 段）全部 verified → verified 3191 / partial 301

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21（跨午夜至 12-22 03:57）。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `f4e1a8d2`。本轮 8 子代：batch FU–GB，各 14 个 T1 analysis_only。

## 1. 计数（Round619 末）

- 起始：verified 3079 / partial 301 / analysis_only 2238 / out_of_scope 751 / untouched 0。
- **结束：verified 3191 / partial 301 / analysis_only 2126 / out_of_scope 751 / untouched 0**（总 6369）。
  - **+112 verified**：FU 14、FV 14、FW 14、FX 14、FY 14、FZ 14、GA 14、GB 14 = 112（**0 partial**）。
  - T1（65–256 B）剩 **1297 − 112 = 1185** 个；T0（≤64 B）已清零。
- `cargo test --workspace` **8114 passed / 0 failed**（7994 + 120 new module tests；log `build/recon/agent_round619/lead/cargo_test_workspace_final.log`）。
- 新模块：`retail_dump_align619_fu.rs`(15 tests)、`_fv.rs`(15)、`_fw.rs`(15)、`_fx.rs`(15)、`_fy.rs`(15)、`_fz.rs`(15)、`_ga.rs`(15)、`_gb.rs`(15)。
- 继续 `CARGO_BUILD_JOBS=2`。

## 2. 本轮各批（全部 verified）

- **FU**（79–81 B）：4E9DB0, 5017B0, 50FF10, 5561E0, 416100, 453DB0, 4C66B0, 4F2110, 52F7B0, 56AB20, 574040, 46F190, 473710, 49FDC0。
- **FV**（81–83 B）：4A4470, 53D5D0, 54CBF0, 553240, 41D1F0, 45E3A0, 4A9670, 4FB880, 5194F0, 560D48, 58B127, 58BBA0, 40B1E0, 42E820。
- **FW**（83–85 B）：472000, 473670, 4A90B0, 5695D0, 56DF70, 41E990, 481F00, 48AE90, 4C6700, 4DF400, 517DB0, 580780, 40A500, 40CC60。
- **FX**（85–87 B）：492630, 4FC9D8, 500860, 514810, 5180A0, 566998, 41CC80, 4534F0, 490FD0, 4EC690, 51DA00, 557650, 417D60, 433890。
- **FY**（87–88 B）：494F10, 4B2230, 55A520, 579DA0, 410B10, 418D60, 4A76A0, 4CA2F0, 5452C1, 54B950, 54C190, 55E890, 568500, 580440。
- **FZ**（89–90 B）：415BB0, 431730, 441C40, 441CA0, 48E760, 4DF600, 510570, 518990, 54BE00, 54DA50, 56B9B0, 56CDD0, 576590, 409FE0。
- **GA**（90–92 B）：501800, 522670, 5240A0, 563D2C, 56F760, 57C9F0, 47A5A0, 4E6B70, 4E8920, 513580, 530360, 53D000, 5704F0, 421BB0。
- **GB**（92–93 B）：460EE0, 4BA960, 4CA6D0, 4FE7A0, 523B00, 542EF0, 560982, 564520, 568740, 57C560, 473120, 4A44D0, 511F40, 582910。

## 3. 重要数值/纠错

- **FU**：453DB0 dump dword_680FA4[0..256] 与公式 `(bits(1.0f32/f32::from_bits((i<<15)|0x3F804000)) & 0x7FFFFF)|0x7E800000` 全部 256 word 在 7/7 dump 相等；5017B0 flt_59BD68=5.0f（|den|<=5 或 NaN→0）；50FF10 cstr 0x59E4EB "NFS High Stakes"、825F0C=0、852E70=0；**4E9DB0 纠错**：eax 参数被忽略，loads eax=0x82159C、edx=0x1E0 给 547C8C；4C66B0 dword_78477C=0→size 6312，fwrite_(eax=0x782ED8(buf), edx=18*dword+6312, ecx=a1, ebx=1)；4F2110 dword_7C4D48=1×7 → 返回 1；52F7B0 898B24=0、_CHP trunc → trunc(a2−52FA80(a1))；56AB20 静态对象 5C44A8/5C44E0 首 dword=0x57494E44×7，+0x2C/+0x30 对（pairfinal 0x052E00A8/0x052E0830 等）；574040 gate/handle 0×7，proc slots 9E7FDC/9E7FFC 每 dump（pairfinal 0x71291CB0/0x71291C40），names 5AA75C "_THRASH_window@4"、5AA744 "_THRASH_unlockwindow@4"；46F190 仅 0/1 true，HRESULT 0x80070057/0x80070005 → xor eax,eax；473710 `*(u32*)(a1+8)=a2; *(u16*)(a1+4)=*(u16*)(a2+0x3BE); *(u32*)(a1+12)=a2+0x3C0; return 1`；49FDC0 dword_7C4CDC[0..8]=[0,1,0,0,2,0,0,0]×7，42-dword descriptor v5[3]=a1、apply 0x7F、42E0F0(21,0x7F)；5561E0 4 state globals 0×7（early return）；416100 87EE74=0×7、counter+1<14 signed、调 413420(0x58)、413330(0,2,ecx,0)。
- **FV**：53D5D0 8B0068/8B0770 两表 50 个 stride-36 标志字节在 7/7 为 23 个 1 后接 27 个 0 → a1=0 与 1 都返回 23；54CBF0 byte_5C448C=0x10、5C447C..88 全 0 → 返回 18（另测 8/24/32bpp、负乘积截断、+0x300）；41D1F0 7C4CE4=0、7C4CF0=0 → 返回 1.0f 位型 0x3F800000（1.03/1.06/1.07 f32 位型来自 dump）；45E3A0 379 项 dump 表 stride 16，距离 7595/12821/92301；4A9670 字符串 "Min Value %f, Max Value %f"、"Warning!"、"OK"，7414D0 0×7；4FB880 word_82650E=0×7，0x5BD284 22 项函数表，tag<0x16 → 4*tag 分派、恒返 1；5194F0 队列计数 36/56（dialog 0）；560D48 *5C5F4C=0x560AFC、*5C5F8C=0x581648、__InitRtns(0x21)/(0xFF)；58B127/58BBA0 槽 0、字符串 lineGetDevCaps/lineMakeCall、失败置 −1 返 0x80000049；40B1E0 dump (1,7)×7 → 0x41A0EE49 分支，dword_5CCA1C=1101065801 6/7；42E820 byte_5AEBF2=1×7。
- **FW**：472000/473670 68A224 链表头 7/7（0x052EF880/0x0295F880/…/0x028DF880），链长 23，节点 flags bit8 计数 0/23；5695D0 5C6CE4=11<5C6C88=20→0；4A90B0 字符串 "Min Value %d, Max Value %d"/"Warning!"/"OK"；41E990 5CD0BC+24*i 首 dword 全 0→0；481F00 726D08=0×7；4DF400 inputlive2 8554B0[0]=0x07000000、81A898[0]=7；580780 7/7 全局 16,640,640,480,480,0,0,1；40A500 16-entry X/Y 表 + 8-entry 索引表（idx0→0x7FF4281B/0xFFFFD573）；40CC60 5CCA3C=0×7 → wrapping 递减到 0xFFFFFFFF。
- **FX**：59BC94=4.0f32、59BC98=12.0f32；593553=0.33、59355B=0.67 f64；7293A0 多 0 dialog[0]=0x68C870；72939C +0x1a=100×7 → NULL；9E7FAC 变体 0x71221200/0x73471200/0x73191200；655B94 radii 500/500 或 40/80；5BEF04 表 + 59E662 message；58F580/825710 module path；85368C/825FA0/82604C=0×7；5C57A0=0；85546C/855468=0。
- **FY**：494F10 flags 0xFE2,0xF78,0xF7A,0x11AF,0x11AF,0x918,0x1650（low2 bits 2,0,2,3,3,0,0），pool 32×17 dwords @72945C 全 0×7；55A520 IsTable 5C4180 256B 同 fnv64 0x560425dcee3e6b50；579DA0 sine table 5C6884 257 dwords 7/7 同（a1=0x41→(408,65534)，0x4000→(65536,0)）；4CA2F0 dump 状态数组 pairfinal [0x78,0x7F8,0,0xF00]、gstatecheck2→[0,0x870,0,0xF00]、dialog→[0,0x1E0,0,0x280]；54B950 count 1×6/0 dialog；568500 dump pointers/handlers；580440 5C61C0=0、5C61C4=0x19FE5C、argc=1，尾字节 89 EC 5D 5A C3 at +0x58 在 88B 窗口外。
- **FZ**：415BB0 dword_87EE74=0×7；431730 dword_5E05B0=[12,12,12,12,12,0,12]，步长 548，第二参偏移 +476；441C40/441CA0 格式串 `c:\%02d\%04d.tga` / `c:\T%02d\%04d.tga`，dword_661984=0×7；4DF600 dword_853B68=[0x123,0x10D,0x10E,0x19A,0x19B,0,0x136]，81A8A0[32]=0×7；518990 8535E8=0、853688=0、825EDC=0×7；54DA50 5C4314=1×7、9E8030[0..1024] 全表 = floor(2^32/(4i))+1 模型（含 0,0x40000001,…,0x100402）；56B9B0 调色板 256 dwords，6 份 FNV64 0x976B65FE69D5F894，dialog 0x380605553AC6C9B4；409FE0 5CC88C=0x5CC70C(6)/0(dialog)，链表 32 节点 stride 0x0C，末端 0x5CC880。
- **GA 纠错**：`5240A0` 传 eax=a2+2 给 548660（入口 eax 未用）；`57C9F0` 的 `_CHP`@0x546C28 置 CW 高字节 0x1F（RC=11 truncate）→ i=trunc(a1*a2)；`421BB0` 算 ecx=(127*dword_7C3D00)>>7（100→99, 97→96）。数值：661A88 racer 指针表、661D98 对象字段、81DD0C=0、5BCEE8=24、81EB48/81EB44/821524=0、8290C8=0、7C4BEC=0、7C3D00=100/97、5CF0B0=2/−1、dbl_5AB474=0.7 bits 0x3FE6666666666666、caller 5121D0 在两次 513580 前设 eax=−1/+1。**caveat**：pairfinal 661D98 +0x434=0、+0x43C=0x3E2128D2、+0x4F4=0x3E497306 相对本调用 stale → 501800 用位型 fixture + 对象 +0x590=0x502370 链。
- **GB**：460EE0 fmt 0x593AE6 + 5BD2EC→0x59BACB "Data\Cars\"；4BA960 表 5B9258/5B926E normal 6/90，dialog ramps 19..118/335..735；4CA6D0 8287C8=1×7、limit 0x7FFF9C、alloc header 0/5/4/1；4FE7A0 offsets 0x474/0x178/0x4A0/0x43C/0x453 + f32 bits 0x4579FE66/0x457A0000；523B00 87E3B4 指针 + IAT 0x778E00C0/0x778DE8C0（dialog/pause 0x77B8/0x77B7）、event 0x22；542EF0 denom 0×7、table[3]=100×6；560982 masks + dwords 0x00726163,0x30303030→0x00396163,0x72514849；564520 bit/0xFD/0xFE；568740 0x726163*0x30303030=0x1587CA5A44D290；57C560 flag 1×7 + 0x586010/0x5861F0/0x5863F0；473120 7C4B40=10、table[10]=0x052F5120、写 +0x324；4A44D0 7C480C=0×7、返回 0xF0 + bits 8/10/20；511F40 848E98 9600 dwords row0=12×16，inputlive 加 row1 [8×8,0x8]，dialog zero；582910 thresholds 0x7F/0x7FFF/0x7FFFFF。缺口：523B00 mode==2 分支未触发（82651C=0×7）、542EF0 division 分支未触发（8B1BD4=0×7）、4A44D0 OR bits 未观测 post-call。

## 4. 下一批（自动继续）
1. **Round 620**：T1 继续（剩 1185，size 起点 ~93 B，callers=1 段）→ 8 子代 ×14 = 112（可考虑 16/子代 = 128）。
2. capture_plan 剩余：post-race results overlay（853B74/7C4BE4==2 → 511320→51EEA0→51E990）；4D8050/430450 自然态仍全 0。
3. 其它 lossy sketch；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
4. 每轮结束清理 `build/tmp/wt_roundNNN_*_target` 与已合并 worktree。
