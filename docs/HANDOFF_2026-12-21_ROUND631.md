# Round 631 交接：T2 8 子代 ×12 = 96 → verified 4768 / partial 305 / analysis_only 545

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-24。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `4aa13344`。用户指示沿用：逆向反编译为准、禁止 hack 调参、多并行多函数、goal 上限 456 轮。

## 1. 计数（Round631 末）

- 起始：verified 4673 / partial 304 / analysis_only 641。
- **结束：verified 4768 / partial 305 / analysis_only 545 / out_of_scope 751 / untouched 0**（总 6369）。
  - **+95 verified +1 partial**：jz 12、ka 12、kb 12、kc 12、kd 12、ke 12、kf 11v+1p（`sub_51BEC0`）、kg 12。
  - T2 已做 397 / 941；T2 剩 **545**。
- `cargo test --workspace` **（log `build/recon/agent_round631/lead/cargo_test_workspace_final.log`；本轮 8 模块 ×13 tests = 104）**。
- 新模块：`retail_dump_align631_{jz,ka,kb,kc,kd,ke,kf,kg}.rs`。
- 8/8 子代完成。**partial 原因**：`sub_51BEC0` code_pin 6/7 —— pause 入口 5 字节 `e9 3f 75 d1 0b`（JMP hook），非 `53 51 52 56 57`；pause sha 0cf5d67a… / fnv 0x08ca8b6e5fb3a160，其余 6 份同 `7c55929c…`；pause 主体未做独立逐字节 pin。6 个轮询槽（22/26/28、24/27/29，7C4CF4 交换）由测试固定；7C4BEC=0、7C4CF4=0、8290A0=0、81A9A0..B4=0。

## 2. Round 631 批（446–573 B，callers=2）

- **JZ**：4BC240, 452590, 4881B0, 5517B0, 4E6C30, 449960, 58340C, 53B0C0, 441670, 47AE70, 41F730, 42EDE0。
- **KA**：5318F0, 40B340, 50BDD0, 4943E0, 534D90, 429170, 462630, 5548A0, 4915B0, 41E760, 579A80, 41FB30。
- **KB**：5408E0, 584A28, 48EF10, 4964F0, 44BB90, 513C90, 573950, 4C0440, 49ECA0, 4EDD70, 52CB10, 4F25A0。
- **KC**：4CF560, 5268B0, 402FB0, 43AEE0, 4DC000, 4F4D90, 528A20, 423630, 5254A0, 4118C0, 462BA0, 40FB90。
- **KD**：4CB610, 4AB6C0, 4CA730, 5168D0, 518550, 56F480, 54F940, 42DBC0, 43B940, 405790, 4B3D20, 4B4210。
- **KE**：4CAFA0, 55F630, 5129B0, 40DD90, 4ECDA0, 51CCE0, 5008C0, 4F4F90, 401DC0, 54FC20, 4F1A30, 565EC4。
- **KF**：414370, 40BBD0, **51BEC0(partial)**, 403E80, 429AC0, 43E3B0, 50BBB0, 50CC00, 545640, 4B3AF0, 58557C, 41F900。
- **KG**：47E7B0, 560B18, 583F00, 40B920, 462970, 462030, 4C2200, 56FEE0, 4BC400, 4D0310, 553000, 423AF0。

## 3. 重要数值/纠错

- **JZ**：word_5B9460[0..9]=5,5,7,5,5,5,24,13,0,2；821B30=365,365,365,365,365,359,56；5C3930=16；5BCEEC=40.0、5BCEF4=3.0、5BCEF8=9.0；59319D bits 0x3CAAAAAB；5AED50[0]=240、5AED68[0]=120；7C3D00=100×5,97×2。**disasm 修 .c**：4881B0 尾巴截断（centering/selection 92-byte rows）；4E6C30 cos/sin 5471e0/5471c0 K=6.283184714 (bits 0x401921FB2C756DAF)，dbl_59A032 比 1/360 低 1 ulp (0x3F66C16C16C16C16)；42EDE0 漏 level clamp/channel lookup；53B0C0 second-row edx=0x79；4BC240 index = u32[a1+0x5c]>>16。
- **KA**：**纠错**：50BDD0 wrap 作用持久化 this[0x994] 而非局部 phase；4943E0 mode0 不写 rect；4915B0 返回 chop(a4)+1；41FB30 bitmask 分支 0x808/0x804/0x802/0x801 且两次 54909C(−1)；41E760 缩放 f64 0.769230769… 链后 nearest-even；5548A0 LUT 256 行×64 列、行 stride 256、返回 768；5318F0 的 546C28 是 chop 而非 round。
- **KB**：12/12 7/7（5839B）；54 dword obs + 30 string obs。caveat：5408E0 快照 7C4D04=2/7C4D00=7 但 8B0F84/88=0xFF（非 post-call state）；573950 5C3D1C=1 但 5C3D20 8-row 表在快照全 0；584A28/52CB10 无 live decoder/stream object；4C0440 bare fistp 无截断控制字（模型按 (int) truncation）；4EDD70 复用已验证 retail_align_batch221::sub_4ee210_hsv。
- **KC**：12/12 7/7（6007B）；80 u32 obs + 4 f64 obs。853B5C=[559,466,468,669,674,0,470]、853B64=512；59EEB1=0.3f、59EEB5=0.5f；5CB41C/420/424=0；592A05=2.0f（43AEE0 的 sqrt 由 0x43B043 调 5471B0 确认）；81A5D8=54f/81A5E0=132f/81A5E8=84f、599C6B=0.5；5BF314[1]=1/[12]=2/[14]=15、5BF378[1]=0x87F5F8、5BF398[4]=0x87F6DC；7C4BEC=0；87EE5C..78=0；7C4D10=1、5CCE68=6,6,6,7,7,0,6、15 个有符号全局量和 −27/−27/0/−21/−25/0/−14；5B21E4=0x69F44C、*(5B21E4+116)=0；591778=0.04f、591788=0.5f、dbl 591780=2.5、dbl 591790=13.4109、5CCB30=0.029157/0/0/−0.008892/−0.009005/0/0；4F4D90 imm 0x3F4CCCCD(0.8f) corners 表。
- **KD**：12/12 7/7（6147B）；71 obs rows（35 u32+25 f32+11 f64），9EAAE8 256B ramp 从 dump anchors 重建。**纠错**：405790 @0x405982 把 547250 的 ST0 返回值存 [eax+0x2A4]（不是第三个距离）；42DBC0 __CFSHL__ 是 signed /128、/65536 trunc toward zero。
- **KE**：12/12 7/7（6279B）。**纠错**：4CAFA0 Hex-Rays body 空（180 insns 推：stack colour blend，bypass 8287D0=1 全 dump）；54FC20 指针 null 测试折叠为恒非零 → 每次失败存 5AA118；565EC4 54B91C 保留 edx → 负 57C5F4 结果被返回，v5[0] 是未初始化 [esp] dword（54B904 只 lock）。
- **KF**：11v + **1p(51BEC0)**。429AC0 5CED9C=4/4/4/3/3/0/4；record [3+5k] 槽 5CEDA8/BC/D0/E4 之和 = 0x1715/0x155d/0x155d/0x1eb9/0x218d/0/0x155d == 5CEF90 **7/7 命中**；414370 7C4CE4=0→5ACE24=2,5CCE24=0，三张 8 元表；40BBD0/403E80 661A64=8(dialog 0)、661AC8 stride 0xAD4、u8[661d98+504]=5、+684=0、+1460=5cb588→+56=0x280；853B5C=22f/1d2/1d4/29d/2a2/0/1d6 → 门 F,F,F,T,T,F,F；43E3B0 592A6A=0.03125、592A6E=−0.25、592A72；矩阵 661d98+52..84、29 项状态迁移表；50BBB0 59E2CB=0x3d088889、59E2CF u64 0.1、59E2DF=0.25、59E2EF=−1.0、59E2FF=0.025、853B5C−828F58=1,1,1,1,1,0,0；50CC00 7C4CF8=0、8287C8=1、7C3D34=1、8287C0=8、86FA94=0.0f、5BA2FC=bf15495a(dialog 0)、8AA39C→7c8ac4→+4=0x10cf、686370=0,0,1,0,0,0,0；545640 9E6C4C=9E6C50=052e0040/…、tag 0x4253；4B3AF0 598776=":OL\0"、59877A=0.25、5987A2=255.0、5987A6=0.8、u64 598782/8A/92/9A=0.8/0.7/0.25/4.0；41F900 7C3D0C=0,7C3CDC=0,7C3CE0=1,5AEC04=1,5CEA60=0,5CEA74=0,5CF098=0,5CF1E8=0xffffffff,5AEBF4=5AEBF8=1；58557C 30*pos/28、tail=28−limit%28、stage off=4*(limit%28)、slot=44+4*hi16。
- **KG**：12/12 7/7（6770B）；54 u32 + 5 u64 obs；GetVersion pack 0x23F00206→0x602；28B frame slot ratio；80B AI record deadline/burst；16×136B device merge with Wireless Link；5408B socket layout；slider keys/channels；hud pos stride；quad clip states；backfire timer/rand phase。

## 4. 下一批（自动继续）
1. **Round 632**：T2 剩 545（≥573 B 起，callers=2 段尾 → 之后 callers=1 段），8 子代 ×12 = 96/轮。
2. capture_plan 剩余：post-race results overlay（853B74/7C4BE4==2 → 511320→51EEA0→51E990）；4D8050/430450 自然态仍全 0。
3. 其它 lossy sketch；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
4. 每轮结束清理 `build/tmp/wt_roundNNN_*_target` 与已合并 worktree。
