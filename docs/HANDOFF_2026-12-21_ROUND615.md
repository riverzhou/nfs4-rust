# Round 615 交接：T0 ≤64 B 全部清空（91 个）+ T1 65–256 B 开始（56 个）→ verified 2743 / partial 301

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21（跨午夜至 12-22 01:14）。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `f26bd9ce`。本轮 8 子代：4 个 T0（EO–ER，共 91 个）+ 4 个 T1（ES–EV，各 14 个）。

## 1. 计数（Round615 末）

- 起始：verified 2596 / partial 301 / analysis_only 2721 / out_of_scope 751 / untouched 0。
- **结束：verified 2743 / partial 301 / analysis_only 2574 / out_of_scope 751 / untouched 0**（总 6369）。
  - **+147 verified**：EO 23、EP 23、EQ 23、ER 22（T0 收尾 91）+ ES 14、ET 14、EU 14、EV 14（T1 56）= 147（**0 partial**）。
  - **T0（≤64 B）已全部清空**：`analysis_only` 中不再有 ≤64 B 函数。
- `cargo test --workspace` **7635 passed / 0 failed**（7495 + 140 new module tests；log `build/recon/agent_round615/lead/cargo_test_workspace_final.log`）。
- 新模块：`retail_dump_align615_eo.rs`(23 tests)、`_ep.rs`(19)、`_eq.rs`(22)、`_er.rs`(13)、`_es.rs`(16)、`_et.rs`(16)、`_eu.rs`(16)、`_ev.rs`(15)。
- **T1（65–256 B）剩 1689 − 56 = 1633 个**；下一轮起 T1 继续（14/子代 → 8×14=112/轮；可考虑加大到 16/子代）。
- 继续 `CARGO_BUILD_JOBS=2`。

## 2. 本轮各批（全部 verified）

- **EO**（23v）：4AB280, 4ACA30, 552050, 4636E0, 479820, 486EB0, 494ED0, 550820, 475E90, 49E880, 4B6760, 541840, 541880, 5418C0, 5529A0, 57B0B0, 587A18, 587D38, 4B3520, 511620, 519100, 416550, 4318E0。
- **EP**（23v）：43C5D0, 453D79, 464410, 495840, 4A14D0, 4B34E0, **Callback@0x551490**, 580560, 470430, 48B4D0, 550DF0, 46FD50, 476420, 48B050, 4BEB20, 54F880, 56DAB0, 579E24, 579FF4, 465CB0, 46F8C0, 4763C0, 48E060。
- **EQ**（23v）：497240, 4A8E40, 52E420, 577770, 463530, 4663D0, 492450, 496080, 560DE0, 580510, 584984, 442E10, 46FCF0, 4702D0, 55F2C0, 497D90, 518CD0, 542AB0, 57A8AC, 57B064, 57BCC0, 583368, 442650。
- **ER**（22v）：442920, 465CF0, 486EF0, 486F30, 486F70, 486FB0, 486FF0, 487690, 48B510, 55FF60, 5605D0, 584FF8, 486BE0, 487B20, 4A1380, 4B25C0, 551220, 551260, 57B680, 57B7D0, 587B34, 587C10。
- **ES**（14v, T1 65–71B）：42E420, 4C2820, 4EDBA0, 506050, 431860, 46CEA0, 52ADF0, 546E80, 58A349, 473990, 55DE60, 44F170, 52D420, 4A33E0。
- **ET**（14v, T1 72–76B）：4E9E00, 406D20, 4C6660, 477830, 489910, 48F100, 49CE30, 4D1B70, 539F30, 47A600, 47FD20, 489310, 552AA0, 553C40。
- **EU**（14v, T1 77–81B）：42E510, 438BD0, 450190, 4518E0, 452380, 46CE10, 49DEE0, 52C4A0, 431DA0, 477540, 5656D4, 5251C0, 568900, 412240。
- **EV**（14v, T1 81–85B）：4BCCF0, 5764B0, 505FF0, 58BA9E, 552C30, 55B180, 49E800, 4E6BD0, 5687E0, 40C9E0, 4C19F0, 52E380, 56B760, 56B860。

## 3. 重要数值/纠错

- **EO**：dump 常量 [729398]=5、[7419F0]=0、[682108]=0、[68C3F4]=0、[7C3ECC]=75、f32[5963F4]=0x3C23D70A、[9ED650]=0、[68AB04]=0、[7C3C10]=0、[7C3E20]=1、[7C3DC0]=4、[741BB0/BBC/BAC/BA8]=0、fmt "CIRCUIT%d"。**反编译丢寄存器**：587A18 EDX=输出结构/ECX=回调槽/EBX=参数；416550 第二次调用不重载 ECX；4B3520 返回 a1；511620 末尾 EDX=1；550820 v3={out,edx,a2} 经 ff 51 40 间接调用。
- **EP**：两对字节相同：48B050=4BEB20（57B）、579E24=579FF4（57B）；6 个纯 return 0（476420,48B050,4BEB20,465CB0,46F8C0,4763C0）；f64[5942DC]=127.0×7；跳转表 [58054C]=[580574,58057D,580580,58058C]×7；729284=1×6(dialog 0)；741BCC=0×6(dialog 0x067E5070)；7C3CF0=[100×5,97×2]；7C3D10/18/14=1/3/2；54F3B0 16B 全 0×7；HWND[9EDAA8] 7 份均非零且互异。纠错：4B34E0 以 EAX 传指针、ECX=0 回写；48E060 EAX=0x506 保留入口 ECX；550DF0 ECX=this 调 vtable+0x80 取 buf[9]；579E24/579FF4 返回入口 EAX；470430 调 4BC7E0 时 EDX=0。
- **EQ**：492450 6 dump 返回 7434589（index 7000，表 0x6948AC）；inputlive 返回 0（index 9870，0x697584）；4702D0 仅 inputlive [729284]==0 → f32 0x3F43870E（97/127）；442E10 [7C4D04]=2 → 三目标 −3；442650 [7C4B40]=10,[7C4D04]=2 → 10/10；542AB0 仅 pairfinal(arg 2236) 与 inputlive(2676) 走分支；560DE0 [9EED34]/[9EED38] 7/7 非零（pairfinal 1835072/1835120）；496080 push 0x3F19999A，字符串 0x59750C="AudioB"，[7C3C18]=0；**518CD0 字符串参数在 [ebp+0x20]、返回值 [ebp+0x1C]（Hex-Rays 偏差）**。
- **ER**：442920 → 72B848=0, 72B84C=0；486EF0..486FF0 全局 100/100/50/0/100，f32 scale 0.01 → 1.0/1.0/0.5/0.0/1.0；487690 0x728AB8 76B 全 0×7、7C3D1C 19 dwords、7C3D60 bits 0x3F7B9DCF；487B20 5964FA bits 0x3FE8000000000000(0.75)、7C3D60=0x3F7B9DCF；4B25C0 741A40=0,741A4C=0→−3；551220/551260 5C96E0 前 16B、vtable slot +0x94/+0x98。**纠错**：487690 的 dword_7274F4 来源实际是 0x007C3D60（非 0x728AFC）；486BE0 以常量 eax=0x7274C4 调 548660。
- **ES**：4EDBA0 解析 _THRASH_about→about→caps，caps +0xc/+0x1c=1,1 7/7 → 返回 3；506050 8288B8/B4/BC=0 7/7 → 返回入口 EAX；473990 构造 SaveData\Cars vs Data\Cars\；546E80 f32 求和用 pairfinal_state.json 的 camera 向量（tol 1e−5）；55DE60 bucket base 9EDAF0 + 104*(a1&0x1F)。
- **ET**：47A600 以 EAX=a1, EDX=&local, ECX=a3 调 4EE210；result = FF000000 | (v4&FF)<<16 | (v5&FF)<<8 | (v6&FF)，返回 a2；4D1B70 用 43C610 返回的 EDX 索引 dword_661A88（=7C4BEC=0 7/7）；链 661950[0]=0x65b030→[+4]=0x661d98→byte[+6]=1 6/7；43DED0(0)=2（pause 0x17）→ 返回 0；553C40 的 546790 wrapper 保留 EDX → i 恒 0；5469D0 保留 ECX；dword_9E9510 per-dump [0x52ee0b0,0x295e0b0,0x2a0e0b0,0x297e0b0,0x295e0b0,0x295e0b0,0x28de0b0]、[ptr]=[0xba0,0xb04,0xb04,0xb04,0xb04,0xacc,0xad4]、[ptr+0x18]=0×7、[ptr+0x20]=3×7；4E9E00 的 547C8C 零填充返回 end ptr 0x8217B8（60B 已 0×7）；7C4BE8 per-dump [558,0,0,668,673,0,0]；828FDC [0,0,0,0,0,0,1]；7CBACC [1,1,1,1,1,0,1]。
- **EU**：byte[5cf094]=[1,1,1,1,1,0,1]；byte[8287c0]=8 7/7；dword[729284]=[1,1,1,1,1,0,1]；dword[655a4c]=4660 6×；0x87ee44/5c/64/68/74/80=0 7/7；0x9f041c=0x57b280 与 0x9f0414=0x564e04 7/7。
- **EV**：dword_9E6D50=[4067,3961,3963,4528,4528,2331,5713]；dword_A11EB0[0..16]=0×7（5764B0 guard false→0）；4E6BD0 240/240 field0=0→0x81DCDC；4C19F0 indices [2,3,5,1]×5→[1,6,3,2]、[1,3,5,2]×2→[2,6,3,1]；f64[5914D8]=490000.0；dword_5C59F0=4×7；dword_5C4460=400×7；5CACD0=0×7 + "lineInitialize"；56B760/860 dump 输入 0x005C59F4→0xAD7E/0x5ADE、4→0x8000/0、0xFE3→0x803C/0x7C。

## 4. 下一批（自动继续）
1. **Round 616**：T1 65–256 B 继续（剩 1633）→ 8 子代 ×14 = 112/轮（或 16/子代 = 128）；可考虑按 size 排序从 85 B 继续。
2. capture_plan 剩余：post-race results overlay（853B74/7C4BE4==2 → 511320→51EEA0→51E990）；4D8050/430450 自然态仍全 0。
3. 其它 lossy sketch；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
4. 每轮结束清理 `build/tmp/wt_roundNNN_*_target` 与已合并 worktree。
