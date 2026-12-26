# Round 624 交接：T1 65–256 B 8 子代 ×14 = 112 个函数（192–228 B，callers=1 段）→ verified 3750 / partial 302

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21（跨午夜至 12-22 08:02）。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `fba4324f`。本轮 8 子代：batch HI–HP，各 14 个 T1 analysis_only。

## 1. 计数（Round624 末）

- 起始：verified 3639 / partial 301 / analysis_only 1678 / out_of_scope 751 / untouched 0。
- **结束：verified 3750 / partial 302 / analysis_only 1566 / out_of_scope 751 / untouched 0**（总 6369）。
  - **+111 verified +1 partial**：HI 13v+1p（`sub_588378` partial）、HJ 14、HK 14、HL 14、HM 14、HN 14、HO 14、HP 14 = 111v + 1p。
  - T1（65–256 B）剩 **737 − 112 = 625** 个；T0（≤64 B）已清零。
- `cargo test --workspace` **8704 passed / 0 failed**（8591 + 113 new module tests；log `build/recon/agent_round624/lead/cargo_test_workspace_final.log`）。
- 新模块：`retail_dump_align624_hi.rs`(14 tests)、`_hj.rs`(14)、`_hk.rs`(14)、`_hl.rs`(15)、`_hm.rs`(14)、`_hn.rs`(14)、`_ho.rs`(14)、`_hp.rs`(14)。
- 继续 `CARGO_BUILD_JOBS=2`。
- **用户 2026-12-22 指示**：每个子代多处理一些函数、每批跑长一点以省 token → 下一轮起改为 **8 子代 ×26 = 208/轮**（T1 剩 625 → 3 轮收尾：208 → 208 → 208 → 1）。

## 2. 本轮各批

- **HI**（192–194 B，13v + **1 partial**）：404120, 421CC0, 49A510, 502DB0, 521520, **588378(partial)**, 417A10, 4756E0, 49CA60, 4F43F0, 414FA0, 424A70, 4C0630, 527BC0。
- **HJ**（194–198 B）：53FFC0, 420900, 429F20, 47B850, 5175A0, 53A6E0, 414640, 4CF3C0, 4175F0, 4C2670, 4EA920, 502600, 42C5E0, 4F44C0。
- **HK**（199–202 B）：415070, 41F3F0, 52FBE0, 52FCB0, 53E150, 5607DF, 439F10, 47A9C0, 4E6EB0, 4F5FD0, 5229A0, 488550, 54C560, 494F70。
- **HL**（202–205 B）：55EB10, 41F010, 464480, 512D70, 439520, 510400, 529FD0, 53B540, 542520, 440770, 487D70, 4E8D30, 4EE550, 509220。
- **HM**（206–211 B）：485DF0, 530720, 42DEC0, 576770, 57C320, 42EFB0, 506CA0, 5766A0, 42CA90, 4FC260, 5347D0, 48B0E0, 42A260, 47A0F0。
- **HN**（211–218 B）：56070C, 559750, 5696A8, 57C240, 40FD90, 4684A0, 47A650, 4EAF70, 4EF080, 5223F0, 576250, 488620, 567E60, 415280。
- **HO**（218–222 B）：481450, 504060, 510270, 402ED0, 4155F0, 55D730, 4A7780, 504640, 54FB40, 5608A6, 4CD850, 4F7160, 55D160, 42E5A0。
- **HP**（222–228 B）：478DE0, 51C5F0, 54B680, 452A60, 492E50, 51B530, 4102F0, 5580A0, 46D3B0, 54C260, 576020, 489B80, 52F310, 557F00。

## 3. 重要数值/纠错

- **HI（partial 原因）**：`sub_588378` @0x00588378 — asm 0x5883cc 首轮读未写入的栈槽 `[esp+0x34]`（u[1]），copy loop 填 [esp+0x38..0x5c]、[esp+0x30]=1.0f；输出依赖未观测的栈残留 → **partial**（测试暴露为 g，验证递归/敏感性并记录缺口）。其余 13 verified（code_pin 7/7 + dump globals；含 0x82861C bits、inputlive2 8554D0[9]=0x07000000、59EF05=0.75/59EF0D=0.25、87EE74=0、8981AC..B4=0）。
- **HJ**：4CF3C0 0x828FDC=[0,0,0,0,0,0,1]、853B64=[512,512,512,512,512,0,512]、853B5C=[559,466,468,669,674,0,470]、65B030→2、65F1D0→23；比较为有符号 `jle`（+0x5D），dialog 0−192=−192<=0 也进 4CF490。429F20 5AEBF4=1×7、5CF094=[1,1,1,1,1,0,1]、dialog 7C3D04=97 vs 5AEC00=127 已标注。502600 四个 f32 常量位型 0x3F400000,0x3F8CCCCD,0x3F000000,0x3F666666 7/7。42C5E0 5CF060[10]=0x66=102，127*a3/655360 上限 127。420900 5CEA4C=0、5CEA50=0、99 dword pool 全零×7。
- **HK**：**41F3F0 纠错**：反编译漏 0x18/0x20 选择——dump 5C3AAC=5、8287C0=8、9EF372 低字节 32 → 实参 0x20。52FBE0/52FCB0 0x898B28 位型 0x40900000×5/0x402CCCCD(pause)/0(dialog)，`round(scale·65536)·2^-16` 精确复现字体对象 +196/+200（0x40900000×5/0x402CCCC0/0）。5607DF pairfinal 0x12345678→0xC00EC00F/0xF857F857，静态表 9E9540/9E9AC8/9E9EE0 7/7。439F10 1087×84 B 表 sha ce916c26…a1204212（6 dumps）。4F5FD0 0x65A9CC 全 1087 项 bits 0x40F62763（7.692307949f）、5B0974=1.0。4E6EB0 0x81B00C 240×48 B 表 sha 2ddbd07d…60d695a9 7/7、240 槽 inactive、81DD0C=0。53E150 5C37DE=0x00023F80(hi=2)、5C37E4=4、5C37E8=360、5C37EC=0。5229A0 86FA88=0×7，表 853B94/853B90 + 6 handler/priority 常量。54C560 5A9E68/5A9E70 double bits 0x401921FB2C756DAF=6.283184714×7。494F70 六条 HideMe* 字符串地址/内容 7/7。
- **HL**：5C5ECC=−1×7；853B5C=[559,466,468,669,674,0,470]；82907C=[24,9,10,15,17,0,11]；59E50B "NFS High Stakes"；59EFF5 "initrender - too many frame buffers specified"；8AF180 行 17 个非零项×7；8B1BA8=0×7；flt_592AD6=0.5 bits 0x3F000000×7；dbl_59A2DC=255.0×7；661A60=[8,8,8,8,8,0,8]，racer0 +0xA18 值×7；49 个 call rel32 目标。
- **HM**：7273A0=0×7、5AEBF4=1×7、5C3958=1×7、5CF334/3C/2C 全零、82650C=1×7、8ADA80=43×7、661A60=[8×5,0,8]、7C4CF0=0×7。**反汇编纠错**：42EFB0 有 7C4BEC==1 门控参数（0x3FFF/0xC000）且 54AFB0 返回 0 时汇编返回 0（非输入索引）；5347D0 strncpy_ 目标 entry+0x10、源 a1、长度 4（反编译显示自拷贝）；576770 的 548660 是 buf+off→buf 剩余数据搬移；47A0F0 申请 0x40014，实际头 16B + 65536×4B = 0x40010，尾余 4B。
- **HN**：56070C 0x9EA7A8 在 7 dumps 有 3 种 1024 B 变体（entries 145..207 变；其他五表恒定）；40FD90 globals 13.4109/4.0 与 5CCB44 值；5223F0 record base+84*1077 的 +72 i32=1、+60 f32=4.0（6 dumps）；415280 5CD09C 128B 表 sha 8ccc23e5…dc5b（6 dumps）；**4EF080 反编译丢参**：disasm 第三 op memset(base+a1[15], a1[11], 4*count)。
- **HO**：729284=[1,1,1,1,1,0,1]、726C9C=255、726E1C=0、bias −30/−60f；5BE7F8/5BE810 6-ptr locale 表；852E34=0、9E6D54=[4066,3960,3962,4527,4527,2328,5712]<7680；5CB41C/5CB424/7C4CF0=0；87EE74=0；9EDAF0/F4/DB14 非零且 9EDB18=0xFFFFFFFF；rnet/CAR_SELECT_OBJ3DP1/2 字符串；9ED650/9E94F0/9E94F4=0 与 5514D0；5608A6 表向量 0x11223344+0x55667788→0xD116D136/0xF23AFA3B、0xFFFFFFFF pair→0xFBDFFBDF、0 pair→0x04200440；4CD850 a6=0x342F4D35 a7=0x3F56A830，169/169 records 匹配 5/7 dumps（gstatecheck2 stale、dialog unmapped）；4F7160 subkey 59A6E4、"play" 59A59E（value name 59A59D 字节 0）、set name/data 59A5A4/59A5A3；55D160 delimiter 0x7C、264B buf、调 566F90/56E5E0；42E5A0 7C4CE4=0、表基址 [0x5C3702C,0x32A702C,0x335702C,0x32C702C,0x32A702C,0,0x322702C]，pairfinal 1229→(89,195)、1231→(210,1)、1339→(210,1)、652→(1,1)、2000→(255,255)。**caveat**：481450 Hex-Rays 漏参数准备 → 用 disasm（rint 0x546C28）；510270 dump 路径立即返 0；4CD850 a1 struct 不在 dump；42E5A0 表指针 per-capture heap（bytes 6/7 同）。
- **HP**：13 函数 7/7；**sub_51C5F0 6/7：pause 首 6 字节入口 hook `e9 0f 6a d1 0b 90`，其后 216 字节 7/7 一致（tail sha 83a1825f…bbc9）**。54B680 表 32×100 B，pairfinal sha 4dbcbb2c…ecd8；tag 字节全 0；state==1 计数 [10,9,9,8,8,2,2]。54C260 atan 表（T1/T2 各 256 项，T2[i]=T1[i+1]）sha 6f8fb851…f44e、4405a367…1cae。72B5AC=[28,28,28,28,28,0,0]；853B5C=[559,466,468,669,674,0,470]；5C397C=128；baud 表 [300,…,230400,1]；5C5814=0x005701E0。

## 4. 下一批（自动继续）
1. **Round 625**：按用户指示放大批次 → **8 子代 ×26 = 208 个 T1**（size 起点 ~228 B，callers=1 段），剩余 625 → 417。
2. capture_plan 剩余：post-race results overlay（853B74/7C4BE4==2 → 511320→51EEA0→51E990）；4D8050/430450 自然态仍全 0。
3. 其它 lossy sketch；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
4. 每轮结束清理 `build/tmp/wt_roundNNN_*_target` 与已合并 worktree。
