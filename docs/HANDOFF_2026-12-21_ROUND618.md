# Round 618 交接：T1 65–256 B 8 子代 ×14 = 112 个函数（65–79 B，callers=1 段）全部 verified → verified 3079 / partial 301

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21（跨午夜至 12-22 03:20）。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `d41da21c`。本轮 8 子代：batch FM–FT，各 14 个 T1 analysis_only。

## 1. 计数（Round618 末）

- 起始：verified 2967 / partial 301 / analysis_only 2350 / out_of_scope 751 / untouched 0。
- **结束：verified 3079 / partial 301 / analysis_only 2238 / out_of_scope 751 / untouched 0**（总 6369）。
  - **+112 verified**：FM 14、FN 14、FO 14、FP 14、FQ 14、FR 14、FS 14、FT 14 = 112（**0 partial**）。
  - T1（65–256 B）剩 **1409 − 112 = 1297** 个；T0（≤64 B）已清零。
- `cargo test --workspace` **7994 passed / 0 failed**（7876 + 118 new module tests；log `build/recon/agent_round618/lead/cargo_test_workspace_final.log`）。
- 新模块：`retail_dump_align618_fm.rs`(15 tests)、`_fn.rs`(14)、`_fo.rs`(15)、`_fp.rs`(15)、`_fq.rs`(14)、`_fr.rs`(15)、`_fs.rs`(15)、`_ft.rs`(15)。
- 继续 `CARGO_BUILD_JOBS=2`；单函数 65–79 B，每子代 14 个约 35–50 分钟。

## 2. 本轮各批（全部 verified）

- **FM**（65–67 B）：494860, 4E8CE0, 55C850, 56DAF0, 57C43C, 47DBD0, 4C6C30, 522620, 4323A0, 432510, 443DD0, 500E60, 511320, 54B360。
- **FN**（67–69 B）：54C1F0, 55C800, 56190C, 56A048, 58A041, 473CD0, 485B20, 4FBF40, 51A030, 51CC90, 529F00, 5898C0, 46FBA0, 46FC20。
- **FO**（69–71 B）：46FCA0, 4721B0, 517400, 5225D0, 558870, 55DF60, 42F100, 4A1620, 5217A0, 5529E0, 57E970, 402000, 4519C0, 459E60。
- **FP**（71–72 B）：4C1970, 4C1FE0, 4F07E0, 5037C0, 504B00, 54DCE0, 58B52D, 4693E0, 473C80, 482070, 49DE90, 4B70E0, 4CA640, 4DE930。
- **FQ**（72–74 B）：55E120, 5679C0, 567A10, 453D30, 5047F8, 5054E0, 522370, 539E10, 54A860, 576ED0, 58832C, 452030, 472200, 474790。
- **FR**（74–75 B）：475870, 49DE40, 4E9C30, 5150F0, 53C910, 57C3F0, 58812C, 414710, 41E940, 42E310, 466AB0, 487110, 5105D0, 524620。
- **FS**（75–76 B）：554440, 589F15, 58A50E, 58B21D, 58CB42, 431CF0, 46F1F0, 488390, 4BCD50, 504B90, 518430, 51B460, 534590, 54505A。
- **FT**（77–79 B）：47F060, 4DF460, 4F3350, 511690, 45ED40, 45FCC0, 55A9A0, 566800, 56CBA0, 418F10, 43DD90, 464BF0, 47BF30, 4A8640。

## 3. 重要数值/纠错

- **FM**：13/14 函数代码 7/7 一致；**sub_511320 6/7 一致，pause dump 入口有 8 字节 hook `E9 DF 02 D2 0B 0F 1F 00`，剩余 59 字节一致**（已记录）。0x72945C 32 个 stride-68 槽位首 dword 7/7 为 0；0x821528..0x82153B 五 dword 7/7 为 0；0xA12BB0 208 dword = `((j*0x10000000 as i32 >> 16) >> i) << 8` 公式 7/7；0xA1133C palette pairfinal 首 16 项 pinned，dialog 前 16 项不同（00FFFFFF, 11FFFFFF, …）；7C4BEC=0、7C4BE4=0、7C4CF0=0、829060=0、853B74=0 7/7；9F041C=0x57B280（7/7，`0F 77 C3` = emms; ret）；64F194=8、64F198=0x05DAE735（6/7；dialog count=0），8 条记录 f20/f28 全部 pin；59BCD0=−0.5、59BCD8=−12.56636、59BCE0=0.8 7/7；500E60(0.5) 位型 0x3F19999A，caller 59BCE8=0.75；字符串 "%d"、"CEB_DONE"、"CEB_CANCEL"。
- **FN**：7C3D10/14/18=1/2/3（7/7）；8264C2=0 与 826580=0（7/7）；5C4180 IsTable 256B（26 个 bit7 项）；5C6CEC=01..80（7/7）；5C9800="lineClose" 与 5CAB74=0（7/7）；7C3D44=0 与 86FA98=0.0f32（7/7）。
- **FO**：14 段 7/7 一致（977 B），17 个 direct rel32 call。
- **FP**：sub_5037C0 dump 表 81 个非空条目后首个 NULL 在 i=81（0x5BDA68），返回 405；sub_49DE90 除数 dword_853A0C 在 dumps 为 0x780×4、0x870×2、0x1E0×1；sub_4CA640 分配上限 0x828FD4=0x7FFF9C（7/7），pairfinal bump 后 0x53DDCC0、delta 0x3C2B0；sub_4DE930 slot 字段 [8]=2、[18]=0x3F800000，4DDF90 参数 (0,0x3F800000,3,1)。备注：4B70E0 60 条 0x67BE70 记录在 7 份 dump 中 rec[0]=0xFFFFFFFF（未触发 rec[0]==1 拷贝分支）；4DE930 的全局 81A888/81A88C 为 0。
- **FQ**：55E120 的 9EDAF8+8 表头 7/7 为 0；5C6240=64、5C6244 仅 slot0 活跃 cs=4；5679C0/567A10 共用 slot 守卫；453D30 的 0x190 在 7/7 dump 未映射，SetErrorMode(2)，返回 EAX 实为恢复的旧 fs:[0]（反编译 byte 返回是探测局部变量）；5047F8 字符串 "NFS4 / SingleProcAffinity / KERNEL32.DLL / SetProcessAffinityMask / NoMovies"，825D54=1 7/7；5054E0 四表记录数 3/5/3/3（共 14 条），28 B stride；522370 6 dump 655B9C=135、dialog 0 且基址 0；539E10 (7C3D50=0,7C3D5C=1)→105；54A860 调用方计数 7/7 [84,4,128,4]、dialog [38,0,0,0]，0xC00 字节表填 −1；58832C 系数位型 5AB5EC=0x3FE31DC92E87A7D5、5AB5F4=0xBFBD55DF5A98FDBD、5AB5FC=0x3F927728AB6FDAD9，54 个中心点，DC 输出 f32 0x3F803634（1e−6 误差界）；452030 7/7 67EC10=12 与 12 个厂商名；472200 23 节点链 tail−head=0x5030；474790 68A9A8=[13,2,5,4,2]、7C4D04=2，row2 5 个非零指针，调用 +0x31C。
- **FR**：853A08=0xF00/0x280、dbl_59A15B=0x401921FB53C8D4F1、5CD0A0[0..6] 指针表、682BF8[500]=0xFF00、596478="gl14"、A127B0 13×16 表、661AC8→661D98→0x5CB588→0x661D98 链、852E3C/40/54/58=0。
- **FS**：14 段 7/7 一致（75–76 B）；详见 batch_fs/REPORT.md。
- **FT**：47F060 65 条 stride 0x1C 名称表（present=0x13、trkinfo=0x03 等）与 flags&2 判定；4DF460 byte_81A897=0×7；4F3350 824650..82466C=0×7；511690 两条队列值 7/7 + 回调 0x441A00/0x511620/0x511660；45ED40 681714/681718=0×7；45FCC0 dword_681720=0；55A9A0 5C3D1C=1、5C3D18=0、字符串 THRASH_DRIVERNAME；566800 dword_9EF3E2[25*k] 与 sar 24 →（7/12/37/22/24/75/14）；56CBA0 0x07287FFF/0x0C507FFF 生成 16 阶 ARGB 渐变；418F10 dword_5CCE74 7 dumps；43DD90 dword_66194C + 7C3CB0 槽位；464BF0 0x682368 84 个零 dword；47BF30 4 组字段偏移；4A8640 "Min Value %d, Max Value %d"、"Warning!"、"OK"、0x7414D0 缓冲。

## 4. 下一批（自动继续）
1. **Round 619**：T1 继续（剩 1297，size 起点 ~79 B，callers=1 段）→ 8 子代 ×14 = 112（可考虑 16/子代 = 128）。
2. capture_plan 剩余：post-race results overlay（853B74/7C4BE4==2 → 511320→51EEA0→51E990）；4D8050/430450 自然态仍全 0。
3. 其它 lossy sketch；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
4. 每轮结束清理 `build/tmp/wt_roundNNN_*_target` 与已合并 worktree。
