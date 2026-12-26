# Round 623 交接：T1 65–256 B 8 子代 ×14 = 112 个函数（165–191 B，callers=1 段）全部 verified → verified 3639 / partial 301

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21（跨午夜至 12-22 07:03）。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `f26738d8`。本轮 8 子代：batch HA–HH，各 14 个 T1 analysis_only。

## 1. 计数（Round623 末）

- 起始：verified 3527 / partial 301 / analysis_only 1790 / out_of_scope 751 / untouched 0。
- **结束：verified 3639 / partial 301 / analysis_only 1678 / out_of_scope 751 / untouched 0**（总 6369）。
  - **+112 verified**：HA 14、HB 14、HC 14、HD 14、HE 14、HF 14、HG 14、HH 14 = 112（**0 partial**）。
  - T1（65–256 B）剩 **849 − 112 = 737** 个；T0（≤64 B）已清零。
- `cargo test --workspace` **8591 passed / 0 failed**（8471 + 120 new module tests；log `build/recon/agent_round623/lead/cargo_test_workspace_final.log`）。
- 新模块：`retail_dump_align623_ha.rs`(15 tests)、`_hb.rs`(15)、`_hc.rs`(15)、`_hd.rs`(15)、`_he.rs`(15)、`_hf.rs`(16)、`_hg.rs`(15)、`_hh.rs`(14)。
- 继续 `CARGO_BUILD_JOBS=2`。

## 2. 本轮各批（全部 verified）

- **HA**（165–167 B）：main_@4F7DE0, 544A40, 414590, 4410C0, 453E60, 49BD90, 5226D0, 5336C0, 534BA0, 57CA4C, 489C70, 4E6E00, 4EB050, 4EB100。
- **HB**（167–169 B）：4ED7F0, 514180, 5722F0, 4718A0, 517BA0, 5808F0, 4056E0, 45D690, 482630, 4E7AD0, 510350, 54A8B8, 55F580, 565E18。
- **HC**（170–173 B）：418DC0, 48E670, 4B30D0, 41D9E0, 453430, 4A05B0, 4C6780, 511270, 5587B0, 40B750, 502900, 518A60, 42EAF0, 46EA10。
- **HD**（173–177 B）：508AD0, 518850, 55EBE0, 566E30, 486B00, 418FE0, 485970, 41F170, 4A5140, 516340, 54CB40, 567A60, 577110, 403A30。
- **HE**（177–181 B）：461260, 53C960, 548380, 4A1560, 502840, 507490, 507550, 472400, 4CA930, 5197D0, 432100, 5031F0, 557E40, 445380。
- **HF**（181–184 B）：4DE2C0, 503040, 51E530, 524100, 549B64, 4290B0, 4380E0, 444FD0, 491100, 4C6480, 4F7B90, 528C20, 49FD00, 403CD0。
- **HG**（184–188 B）：473AC0, 554080, 532450, 57E8B0, 415C10, 4F7720, 5399B0, 553FB0, 5661F0, 4535A0, 4CE520, 432E40, 516AD0, 55D810。
- **HH**（189–191 B）：41B110, 45E400, 516810, 53B480, 407BA0, 429A00, 511E70, 517240, 54AD30, 557D80, 4413C0, 471950, 4A7D50, 4EE950。

## 3. 重要数值/纠错

- **HA**：13/14 7/7 一致；**sub_544A40 例外**：只有 +0x7A..+0x7B（+0x77 处 call rel32 的高两字节）不同，7 份 dump 目标 0x02A70000/0x06D90000/0x0BBC0000/0x07960000/0x0BBB0000/0x07090000/0x06E30000；清零这两字节后 7/7 同 sha256 5ce83862…、fnv64 0x3206a3b05b42aea9。**57CA4C 纠错**：反编译循环起点差一个 dword——实际清零 0xA133C0..0xA1E2BC（44800 B），0xA133BC 在 6/7 dump 非零；四素数 2207/1543/1087/757 将入参约束到 22040..=22057，块大小 0x227C/0x181C/0x10FC/0xBD4。**5336C0 是向下取 2 的幂**（3→2，255→128），不是向上。dialog dump 多数运行时表/对象为 0（5CCE00、660DF0[38]、680F6C）。534BA0 调用方 occupancy 8AA490 300 B 7/7 全 0；453E60 70 个 stride-32 槽首 dword 7/7 被清零；4E6E00 240 个 stride-48 槽 7/7 空闲。
- **HB**：565E18 依赖的 0x57C5F0 在 7/7 dump 都是 `31 C0 C3`（xor eax,eax; ret）→ 首次 v9=0 → v12=a1；A11230[0] 非零、1..31 为零 → index 1；u16+8=300；模型 (a2−52)/12，a2=172→10。482630 5 个 hover rect X/Y 460/365 ×5 → hover −1；dialog 202/359 mode 0 → 0；pause 103/56 → −1；726C50 float bits 0x42FF0000/0x43610000/0x43B04000/0x43CF8000=127.5/225/352.5/415。4E7AD0 853A90=0,0,3840,2160 ×2（6 dumps）/0,0,640,480（dialog），inv bits 0x3ACCCCCD/0x3B088889；3840→6.0、2160→4.5、dialog→1.0/1.0。54A8B8 byte 9EF370=1×7；desc[0] ptrs + u16 counts 84/4/128/4（dialog 38/0/0/0）；a1=0..3 的 32-record 扫描匹配数 [[15,18,18,15,16,31,21],[4×7],[2,1,1,2,2,0,1],[4,3,3,4,4,0,3]]。55F580 dword_5C397C=128×7；默认 word[+0x2e]=8、+0x30=12、+0x32=12、+0x2c=3；tables 5C79F8/5C7A14/5C5EF8。510350 852E3C..852E70 11 dw=0×7 → fallback byte+0x25=100；synthetic den=10 num=20→200。5722F0 IAT 槽与字符串 pin；58F498/49C/4A0 ASLR 值按 dump 分组。4ED7F0 tag 59A275=0x6E614300（"\0Cannot support texture "）；4718A0 "exist.nam"/"wb"/"\\"；517BA0 "NFS High Stakes"，enum thunks=0；5808F0 9E801C 指针按 dump pin；4056E0 12 offsets；45D690 caller 常量 0x37800000/0x40000000/0x47800000。
- **HC**：缺口：41D9E0 state=0、40B750 list count=0、511270 timer=0、518A60 guard=0 全 dump 休眠（分支用固定字节模型 + 合成输入测试）；**453430 helper 反编译 9 行恒返 0，但 dump 字节 0x45341C 有 `mov eax,1` 成功路径**（只验证调用方控制流，helper 视为不透明 bool）；42EAF0 switch default 用未初始化 v3（唯一调用方 42EC20 只允许 state {0,1,4,5}，不可达）；48E670 目标 slot0 头部与 entry1 吻合但完整 280 B sha256 不同（两 hash 都记录，未称相等）。
- **HD**：7C4CF4=0；8535E8=853688=0；9EEB60=0、9EDB40..9EDC3F=0、5AA954="comm/datamodem"；5C6240=64、5C6244 mapped，仅 slot0 inuse=1/lock=4，A112B0[4] 唯一非空；591E98=2.0f、591E9C=−2.0f，rec1065 i68=1 f56=4.0 i72=1 f60=4.0 → slab bounds (−2.0,2.0)（rec0 4.5 → −2.5,2.5）；5C448C=0x10 → width 16-bit；661A64=8（dialog 0），661AC8 8 ptrs stride 0xAD4，flags [0x05,0x0B×7]，tags 0，idx [1065..1086]，65A9D0=1087。
- **HE**：14 段 7/7 一致；缺口：461260 count=0 全 dump；仅 dialog 通过 5197D0 guard；dialog 0x6761xx 为 0。
- **HF**：13/14 7/7 一致；**sub_51E530 6/7：pause 入口 5 字节 detour `E9 CF 40 D1 0B` → 0x0C232604，tail 176 字节 sha256 be97a8f0…892b 同**。36 direct call。0x4DE2AC jump table [0x4DE35C,0x4DE343,0x4DE32A,0x4DE311]×7；0x598DF9=65536.0 bits 0x47800000×7；64F1A4 rec0 bits BF66E200/BD4BD000/3FF3C880；5928C5=0x37800000；853A90 window[2]=3840×6/640 dialog；68DB34 stride-280 scan → 455×6 / 2345 dialog（dialog 从 row41 起，67 处为 0）；49FD00 解码 22 个 raw strings（ACAR..RESETYA）+ keys 表 + 23 callbacks；528C20 8287C0=8×7、7C4CE4=0×7。
- **HG**：473AC0 68A4B8="SaveData\Cars\"+NUL×7、68A5BC=1×7、5944FE="traffic"×7；5661F0 9EF370=1×7，header cap=300 head=136 count=120 sum=176400 cb=0x549D64，120 项；4535A0 5B076C 7 ptrs ×7；67966C 12 B = 5,1,172 ×7；432E40 5E05B0=12×6、dialog 0，记录指针 0x5CF3B0+548*i；55D810 9EDAF0 7 指针。
- **HH**：41B110 flt_591F44 bits 0x3ECCCCCD=0.4f32，racer0 +0x5B0=0、+0x5B4=0x5CB588；45E400 379×16 B 表 0x5B099C sha 2d68c5d9…30d4a1 7/7 同，imm 0x17B=379；407BA0 853B5C tick [559,466,468,669,674,0,470]，681DD8=0×7；429A00 7C4D24/7C4BEC/7C4BE4=0×7，5CEF24 8 float bits；511E70 dump 流前缀 `20 00`×8 → 32 个零字节，消耗 2 B；54AD30 32×100 B 表，pairfinal ids/active mask 0xC00100FB/entry0 tag 0x180000/level 7，peer +0x37 全 0×7；557D80 5C57E0=0x557B10、5C57E4=0x570120、5C57C4=0x5AA2A4、5C57C8=0x121EC2E0；4413C0 jump table 0x441398，pause 661958[0]=0x65F1D0→*ptr=23、660DF0[46]=0x65F1D0；471950 "P%03d"/"exist.nam"/"wb"/"\\"；4EE950 59A2E4=255.0 bits 0x406FE00000000000、59A2D4=6.0 bits 0x4018000000000000。

## 4. 下一批（自动继续）
1. **Round 624**：T1 继续（剩 737，size 起点 ~191 B，callers=1 段）→ 8 子代 ×14 = 112（可考虑 16/子代 = 128）。
2. capture_plan 剩余：post-race results overlay（853B74/7C4BE4==2 → 511320→51EEA0→51E990）；4D8050/430450 自然态仍全 0。
3. 其它 lossy sketch；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
4. 每轮结束清理 `build/tmp/wt_roundNNN_*_target` 与已合并 worktree。
