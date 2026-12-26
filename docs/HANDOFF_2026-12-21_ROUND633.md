# Round 633 交接：**每子代 24 个** ×8 = 192 → verified 5053 / partial 308 / analysis_only 257

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-24。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `c42be040`。**用户指示：每子代函数数量翻倍（12→24）** → 本轮 8 子代 ×24 = 192 个函数，全部成功产出（191 verified + 1 partial）。

## 1. 计数（Round633 末）

- 起始：verified 4862 / partial 307 / analysis_only 449。
- **结束：verified 5053 / partial 308 / analysis_only 257 / out_of_scope 751 / untouched 0**（总 6369）。
  - **+191 verified +1 partial**：kp 24v、kq 24v、kr 23v+1p（`sub_496260`）、ks 24v、kt 24v、ku 24v、kv 24v、kw 24v。
  - T2 已做 685 / 941；剩 **257**（704–6130 B，callers 0:75 / 1:182）。
- `cargo test --workspace` **10033 passed / 0 failed**（log `build/recon/agent_round633/lead/cargo_test_workspace_final.log`）。
- 新模块：`retail_dump_align633_{kp,kq,kr,ks,kt,ku,kv,kw}.rs`（多数 25–26 tests）。
- **partial**：`sub_496260` code_pin 4/7（gstatecheck/gstatecheck2/inputlive/inputlive2 sha 1b27473e…/fnv 0x5da468b23f7ecabb）；dialog/pause offset 132 变成 5-byte jmp displacement（0xCF vs 0xFD，覆盖 `or [eax+8],1`；sha b47db055…）；pairfinal 132..133 不同（sha b2d38d2b…）。
- **环境注意**：本轮多个子代遇到 rustc/LLVM 一次 OOM/崩溃（8 个并行编译 + 24 函数大模块），**重试即可**；`CARGO_PROFILE_TEST_DEBUG=0` 可减轻。lead 的 kq 集成后一次 rustc 0xc0000409 崩溃，重跑测试 26 passed。

## 2. Round 633 批（用户要求 24/子代；全部为 T2 259–698 B，callers=0/1）

- **KP**（259–280）：514340, 56FD60, 57BEDC, 57A30C, 57B9CC, 4E0980, 4E0D30, 47CC50, 4A0C30, 4A26E0, 442370, 470DE0, 48BF10, 48C220, 47C870, 462DA0, 4F2A20, 4648B0, 41E3C0, 44DDD0, 4A2530, 57AA64, 4A0B10, 587900。
- **KQ**（281–311）：4F7040, 4E1130, **fn@0x0054E0E0**, 464A10, 5139C0, 466410, 515E40, 4AF000, 49FBB0, 571C50, 57A57C, 585EE8, 47EC30, 464670, 577840, 4BC940, 586478, 4862C0, 55B940, 54E220, 575870, 49D260, 4F34C0, 47CD70。
- **KR**（313–349）：47F560, 57BAE0, 577220, 4E5BA0, 57ACEC, 5719B0, 516170, 5593B0, 574AA0, 4A7E10, 540FC0, **496260(partial)**, 4EC0B0, 54516F, 4AB2C0, 41EEB0, 548C58, 46BB20, 57A6B0, 571430, 4A89E0, 48E130, 4A7470, 4F3160。
- **KS**（351–395）：541110, 541270, 541530, 4B6D10, 4AE780, 48B720, 52EC40, 551320, 541690, 4EECD0, 55F130, 48B360, 486780, 47CA10, 4C6A70, 515FF0, 4BE220, 4A0990, 515450, 57AE3C, 534940, 4B2E10, 513830, 4F2890。
- **KT**（397–448）：47F990, 5847F4, 586060, 4715D0, 515B20, 5831D4, 46F290, 442780, 49BE40, 4A0780, 549118, 584380, 4E1890, 584C0C, 586240, 419300, 4B3320, 583C84, 585A20, 48ACD0, 583800, 4A96D0, 4A8480, 514C90。
- **KU**（448–507）：5865F0, 4C1570, 466530, 558190, 442480, 5835D4, 5342A0, 54EAD0, 4A9110, 5852D4, 47D700, 4F4130, 576870, 48DD50, 586800, 584130, 584E10, 4A8EC0, 4464C0, 476930, 4E59A0, 4A9C90, 4A7860, 47E9E0。
- **KV**（507–565）：489980, 53C6A0, 4A8690, 470020, 45EE50, 4B0EA0, 514450, 584580, 45F060, 4A8B40, 4EF520, 55B4F0, 46A9A0, 573DE0, 585C20, 479600, 4A9450, 4B2290, 5857A4, 583A00, 518D10, 49A710, 585040, 4A99E0。
- **KW**（566–698）：48FEA0, 56D4A0, 47BFA0, 4F8040, 463F30, 450330, 51ACF0, 463290, 5325E0, 485B80, 4B64F0, 51AF50, 55E450, 4945E0, 4AA970, 502370, 421130, 462270, 41CDC0, 420E90, 44E380, 4311F0, 49D5A0, 4A5EA0。

## 3. 重要数值/纠错

- **KQ**：24/24 7/7（7097B）；79 obs。59A595 f64 0.015625；597A75 f64 0.4；5C7638=1；9ED64C=1；5B2650=0x69DA0C；5B9258/5B926E 变体表；4BC940 dialog entries 0x13/0x14F、0x1B/0x177；5C5A20/24=0；5C4334=1；5C4348=0x548DD8。
- **KS**：24/24 7/7（8878B）；42 obs。5B9258=0x60006×6/0x1B0013 dialog；5B926E=0x5A005A×6/0x177014F dialog；8287C0=8；853B5C=[559,466,468,669,674,0,470]；598E0D=0x37800000；598E11=0x41000000；5C397C=0x80。
- **KV**：24/24 7/7（12773B）；107 obs。5B9258..5B927E 表含 dialog 变化；4B2290 5B9308=0x4D2、5B9304=0x449A4000；573DE0 5C3908=1/5C3928=0x280/5C392C=0x1E0；48D10 82650C=1；49A710 72B408=0；4A99E0 59810B=0x37800000。
- **KT**：24/24 7/7（10132B）；78 obs。47F990 0x729284=1、7C471C=1、"DEAD_CANCEL"@0x595FA2；4E1890 81ACF4=0xFFDEEAEB、81AD14=0x40900000；514C90 59E69B=0x3C23D70A、59E69F=1/86400 f64。
- **KP**：24/24 7/7（6455B）；81 obs。见 batch_kp REPORT。
- **KR**：23/24 7/7（7994B）；81 u32/word + 23 cstring obs。见 batch_kr REPORT；partial 496260。
- **KU**：24/24 7/7（11411B）；89 obs。5342A0 bounds pairfinal (3840/120/2040/1.0)、dialog 640×480；48DD50 db34 kind 4（dialog 6）；47E9E0 .290 仅 dialog 不同（0x0321D740）；4F4130 tbl 指针随 dump；4464C0 col1=0xFF2F2F7F。
- **KW**：24/24 7/7（15010B）；145 labels。**纠错**：4A5EA0 Hex-Rays 漏掉 4EC990 两个 rect 参数（disasm 两不同栈 rect lea eax,[ebp−0x30]@0x4A5F89 / [ebp−0x28]@0x4A5FBC；first→decrement、second→increment、neither→0）；485B80 扩展名 "rp4"@5962cd、"gst"@5962d9、"kot"@5962d5、"trn"@5962d1，格式 "%sSaves\\%s."@5962c1；44E380 actor+504=5（bit 0x20 clear）、7C4CF8=0 → gate inactive。

## 4. 下一批（自动继续）
1. **Round 634**：剩 257（704–6130 B，callers 0:75/1:182）。继续 **24/子代 ×8 = 192**（取最小 192：704–~1544 B）；之后 Round 635 余 65（1546–6130 B，按字节均衡分组、每子代 8–10 个）。
2. capture_plan 剩余：post-race results overlay（853B74/7C4BE4==2 → 511320→51EEA0→51E990）；4D8050/430450 自然态仍全 0。
3. 其它 lossy sketch；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
4. 每轮结束清理 `build/tmp/wt_roundNNN_*_target` 与已合并 worktree。
