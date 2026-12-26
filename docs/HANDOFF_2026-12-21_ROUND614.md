# Round 614 交接：T0 分层批量 8 子代 ×28 = 224 个 tiny 函数（callers=0 段）全部 verified → verified 2596 / partial 301

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21（跨午夜至 12-22 00:35）。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `0e207c45`。本轮 8 子代：batch EG–EN，各 28 个 ≤64 B analysis_only（callers=0 段）。

## 1. 计数（Round614 末）

- 起始：verified 2372 / partial 301 / analysis_only 2945 / out_of_scope 751 / untouched 0。
- **结束：verified 2596 / partial 301 / analysis_only 2721 / out_of_scope 751 / untouched 0**（总 6369）。
  - **+224 verified**：EG 28、EH 28、EI 28、EJ 28、EK 28、EL 28、EM 28、EN 28 = 224（**0 partial**）。
- `cargo test --workspace` **7495 passed / 0 failed**（7327 + 168 new module tests；log `build/recon/agent_round614/lead/cargo_test_workspace_final.log`）。
- 新模块：`retail_dump_align614_eg.rs`(4 tests)、`_eh.rs`(29)、`_ei.rs`(16)、`_ej.rs`(20)、`_ek.rs`(26)、`_el.rs`(27)、`_em.rs`(22)、`_en.rs`(24)。
- **T0 ≤64 B 剩余：315 − 224 = 91 个**（下一轮 8 子代 ×~12 或 4×23 即可收尾 T0，之后转 T1 65–256 B）。
- 继续 `CARGO_BUILD_JOBS=2`（8×2=16 核封顶）；子代只跑定向 test，workspace 全量由 lead 跑。

## 2. 本轮各批（全部 verified）

- **EG**（28v）：46FFE0, 470000, 4715B0, 4762B0, 4762D0, 476370, 476400, 47D5B0, 47D6B0, 47D6E0, 47DA00, 47DB60, 4864E0, 4879C0, 487C30, 48B0C0, 48B630, 48B680, 48B700, 48FDF0, 4900E0, 496060, 4960C0, 4964B0, 4964D0, 4A2650, 4A28D0, 4A31C0。
- **EH**（28v）：4A31E0, 4AF780, 505460, 506380, 506450, 557950, 557970, 557990, 55CEC0, 451340, 451360, 549D64, 551B90, 551DC0, 551E00, 557C30, 5592D0, 4676A0, 551110, 459DD0, 497C40, 4A8000, 517220, 541D30, 553C00, 555380, 56983C, 57B2C0。
- **EI**（28v）：487610, 487670, 4A06B0, 545920, 566D60, 574E50, 46F780, 46FD90, 477520, 47ED60, 49A470, 4A17D0, 4A6B00, 506470, 555120, 56C7B0, 48AF20, 48B090, 49D520, 511660, 5450A6, 4010B0, 4515F0, 451620, 451650, 451680, 4516B0, 4517A0。
- **EJ**（28v）：4517D0, 451800, 451830, 451860, 47D8E0, 5508F0, 551C60, 568DAE, 576AA0, 46FB70, 46FBF0, 46FC70, 496230, 4BCBB0, 55AA40, 579F24, 57A0F4, 451990, 4A2110, 5458F0, 55C9B0, 579E00, 579F00, 579FD0, 57A0D0, 4441F0, 463650, 4641D0。
- **EK**（28v）：464820, 466700, 46C7F0, 48B650, 497930, 505F10, 571B00, 5878D4, 462600, 4875A0, 55FF00, 55FF30, 566170, 551CE0, 55B070, 442100, 464450, 497960, 497990, 497C60, 4D0080, 54F2D0, 45EE00, 46F910, 49BFE0, 4FD550, 53C560, 53C600。
- **EL**（28v）：55E020, 5601F0, 560290, 5602C0, 5602F0, 56B110, 42E470, 463720, 463B80, 465C80, 476390, 4870E0, 48B1C0, 48B1F0, 4945B0, 494E50, 494EA0, 4A3150, 4AABF0, 54C0F0, 5510B0, 5510E0, 5596D0, 5661A8, 5877A8, 4420D0, 547220, 548DAC。
- **EM**（28v）：574E20, 57A200, 57A550, 57A940, 57ACC0, 57B9A0, 57BDD0, 4654D0, 48F8D0, 514150, 514FC0, 515660, 53BE50, 557D50, 56AF80, 56FC50, 497210, 4B68B0, 548C14, 576840, 587700, 514BF0, 515E10, 53BE20, 463750, 465500, 486CE0, 486D10。
- **EN**（28v）：486D40, 48F870, 48F8A0, 48F900, 495810, 4A3330, 513B00, 559380, 431920, 470470, 470560, 48DF30, 515DE0, 55F4E0, 57B290, 45E600, 470310, 4703F0, 474500, 47F3C0, 4960E0, 4972A0, 4A6280, 4B3090, 4BCAF0, 4BCB70, 559700, 49CD30。

## 3. 重要数值/纠错

- **EG**：27 个 EA 共享同一 27B 零返回 body（sha256 773d50cc…，fnv64 0xc914ddc5944c9ae9）；`sub_48B0C0` 是 27B wrapper：+18 的 call rel32→0x487D70（eax=a1, ecx=a2；sha a1a19bd9…）。
- **EH**：28 段 7/7 一致，19 direct call / 2 jmp rel8（EB EF）/ 7 jcc rel8；数值：word_5C57C0=258×7、5C39B0=1、5C6CE0 堆块、6813C0、8535BC=0、68603C=0、9E6FC4 entry0 指针链、5C582C bytes、57B2DE code。
- **EI 纠错**：`sub_511660` 的 Hex-Rays double/st0 链是幻影（body 无 x87；539120 先清 eax，430CD0 的 st0 来自自己的 cos(0.2)/sin(0.2)）→ 模型 = 539120() then 430CD0()；`sub_555120` 返回 545B30(a1)（恒 1）不是 a1；`sub_574E50` 第二调用 edx=0x5AAED0 "ATS0=1"、ebx=1；`sub_4517A0` 传 hidden eax=6 给 4516E0。数值：8287C0=8 7/7、7C3C18=0、9E6C4C 槽0/1=0x052E0040,…（7/7），槽2..15=0；5C38E4 7/7 非 0；cstring 0x5AAED0 "ATS0=1"；IAT 58F640/58F538。
- **EJ**：28 段 7/7 一致，31 direct call；48B650/497930/505F10 等。
- **EK**：28 段 7/7 一致，18 direct call；`dword_7C4CE0=1`（462600 索引 0x9B1+1=0x9B2）；byte_9EF370=1、i16@+8=300、i16@+14=[120,120,120,121,121,118,119]→返回 179/179/179/178/178/181/180；IAT 0x58F7B4=GetSystemMetrics（dump [0x76425710×5,0x77665710×2]）；853B64=[512×5,0,512]、853B5C=[559,466,468,669,674,0,470]；**`sub_4FD550` 反编译显示空体，但 dump 字节 cmp/jg 两路径最终都恢复 eax=a1 → identity 语义**。
- **EL**：28 段 7/7 一致，29 direct call + 12 jcc；`sub_463B80/465C80/476390` 共享 body A（sha 6ddbcee7…，返回 0）；`sub_4AABF0` 独有 body B（sha f96cefb5…）；494E50/494EA0 仅 +33/+34 的 rel32 不同，均 call 0x547C8C(eax=0x72945C,edx=0x880)，dump 2176B @0x72945C 7/7 全 0；7C3CF0=[100×5,97×2]、7C3ECC=75×7、9EF370=1、f32 5B9304=1234.0×7；callback 0x587730 首 11B sha 8943a35b…；9EF374=[0,0,0,0,0,1,0]、IAT 58F5D0=LeaveCriticalSection。
- **EM**：28 段 7/7 一致，20 direct rel32 + 22 jcc rel8；dword_5C397C=0x80（翻倍→0x100）；f32 5963E0/E4=0x42C80000=100.0、7C470C/7C4708=100 7/7；5C6CF4=0x3800 且 A11330−5C6CF8=0xE000=4*0x3800 7/7；5B2938 block f32=[50,10,400,630]；7C4B30 "River"；5AAEC4 "ATD\0T\0\0\0"。
- **EN**：28 段 7/7 一致（共 1350B），31 call rel32；f32[5963E8]=100.0、f64[5942E4]=f64[5942FC]=127.0、dword_7C4710=[50×7]、7C3CFC=7C3D08=[100,100,100,100,100,97,97]、f32[7C3E70]=1.0×7；**Hex-Rays 丢失寄存器语义**：495810 置 EAX=0x40D,EDX=14；4A6280/4B3090 释放对象由 EAX 传入；4BCB70 直接返回被调函数留在 EAX 的结果。

## 4. 下一批（自动继续）
1. **Round 615**：T0 ≤64 B 剩余 **91** 个 → 一次收尾（8 子代 ×~12 或 4×23）；之后转 T1 65–256 B（12–16/子代）。
2. capture_plan 剩余：post-race results overlay（853B74/7C4BE4==2 → 511320→51EEA0→51E990）；4D8050/430450 自然态仍全 0。
3. 其它 lossy sketch；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
4. 每轮结束清理 `build/tmp/wt_roundNNN_*_target` 与已合并 worktree。
