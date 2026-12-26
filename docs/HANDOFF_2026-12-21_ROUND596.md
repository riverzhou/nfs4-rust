# Round 596 交接：7 批 ×8 = 56 个 analysis_only 函数（49 verified / 7 partial）+ 受控采集 R593-B（54BB10 verified、435280 view1、454CD0 clip fallback）→ verified 915 / partial 78

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读（采集后 source tree 1304 files unchanged，tree sha 603a4da1…fbb254a）。HEAD 前 `2589c2cc`。本轮 8 子代：batch L–R（各 8 函数）+ capture-run R593-B。

## 1. 计数（Round596 末）

- 起始：verified 865 / partial 72 / analysis_only 4681 / out_of_scope 751 / untouched 0。
- **结束：verified 915 / partial 78 / analysis_only 4625 / out_of_scope 751 / untouched 0**（总 6369）。
  - +50 verified：batch L 6、M 7、N 7、O 7、P 7、Q 7、R 8 = 49 + capture B 的 54BB10（partial→verified）= 1（435280/454CD0 原已 verified，本轮补 view1/clip 证据）。
  - +7 新 partial：4922C0、551720、4E5630、56E120、413A80、552840、4FBBA0；509BE0 保持 partial（near 输出已捕获，公式未对齐）。
- `cargo test --workspace` **5592 passed / 0 failed**（5511 + 81 new module tests；log `build/recon/agent_round596/lead/cargo_test_workspace_final.log`）。
- 新模块（crates/nfs4-engine/src/，lib.rs 各 +1 `pub mod`）：`retail_dump_align596_l.rs`(9 tests)、`_m.rs`(7)、`_n.rs`(10)、`_o.rs`(8)、`_p.rs`(18)、`_q.rs`(20)、`_r.rs`(9)。各 `build/recon/agent_round596/batch_*/ledger_rows.json` 与 `capture_B/ledger_rows.json` 已由 `build/recon/agent_round596/lead/apply_ledger_rows.py` 合入；修了 2 处 bracket-paren 误认 markdown 链接（ledger line 2990 + HANDOFF_ROUND595 line 57）。
- **重要注意（batch N）**：这些 `*.full.bin` 是范围打包的稀疏 dump，**VA ≠ file offset**；必须经 `*.full.bin.ranges.json` 映射（直接 `mmap[VA]` 会错位）。

## 2. 新 verified（50）

### batch L（6 verified / 2 partial）
- `sub_42CDF0`：7/7 5AEBF4=1；39 槽音频表活动项/计数对齐；pairfinal +0x1C baseline [1048576,917504,655360,524288,0] → step [−222822,−196608,−144179,−117964,−13107]。
- `sub_473410`：68A15C 50 dword 表 7/7 一致；23 非负项为 0..22 排列，边界 −1/50→−1。
- `sub_476BF0`：Players.CDB record1 40B 在 7 份 dump 各两份；dword[5] bits 0x46C35000=25000.0f，key=1，"River"。
- `sub_546A20`：31B code / count=1 / timeout=−1；9E6D10 事件句柄非 0；9E6D54/9E6D50 返回后自增 2328..5713。
- `sub_49EA00`：vKey=13（race）/0（dialog,pause）；ring cap=32，read/write 七份对齐；pending 词 0x88000000/0x770000/0x771100 模拟后 read==write。
- `sub_487C70`：`8B 80 88 00 00 00`；13 条 68DB34+280*i 行 +0x88：race [0,22×12]，dialog [22,22,22,0,22,22,22,22,22,0,0,0,0]。
- partial：`sub_4922C0`（7/7 729294=0，缓存路径全 0；dialog 729290=0x0321D740 SHPI 324 项；缓存命中/关闭旧句柄分支未触发）；`sub_551720`（67B + call 54D7C0/54D960/54D940、flags 0x232、VFS 表 64 项唯一活槽 mode=5(读)!=0x232；未观测写路径）。

### batch M（7 verified / 1 partial）
- `sub_5469B0`：7 份 20B 代码同 `51526a006a006a006a002eff15c8f458005a59c3`；pairfinal 9EDAF0=0x1bc30000 entry0+0x54=0xe2c、+0x5C=0xe44；gstate/inputlive 0xd90/0xda8，pause 0xdac/0xdec，dialog 未初始化。
- `sub_56E610` / `sub_56E630`：17B/13B IAT 指向 ntdll Enter/LeaveCriticalSection；*(9EDB1C+0x18) 七值；CS 6 dword==[ffffffff,ffffffff,0,0,0,020007d0]。
- `sub_4EE210`：6 非 dialog dump ×16=96/96 精确：byte_7C4D8C RGB→4EDF60 HSV→V*4 clamp[24,255]→4EE210==dword_81A590[j]；18 个唯一常量。**旧 retail_align_batch221::sub_4ee210_hsv 用纯 >>16（无 adc 半入）只命中 69/96（如 0xFFF1FCFF vs dump 0xFFF1FBFF）→旧 bug 待修**；新模块用 round-half-up。
- `sub_53DE60`：7 dumps 5C37DE=0x23f80(hi2), 5C37E4=4, 5C37E8=360, 5C37F0=1；names off_5C3618=T0_03..T6_02；16 槽 word@+14=1、dword@+24==8B0FA4；8B0F78 七值 [0,0,3,3,3,2,3]。
- `sub_5334F0`：19 个 12B 描述符 8AA354..8AA484：dims/handle 0x100c..0x1034/flags 4 或 0x0c（533A80 事后 |=8）/serial 0xff 或 1；lin0..9 16×16 handles 0x1002..0x100b；dialog 全 0。
- `sub_43DB90`：660DF0[2*s] s=1..24 首 dword==s（23=0x65f1d0）；pairfinal slot0 958=0,950=0x65b030(kind2)；pause 958[0]=0x65f1d0==table[46] (kind23),950[0]=0x65b030,950[2]=0x65f1d0；660F70 全 0。
- partial：`sub_4E5630`（list callbacks 53bea0/53be20/53bfa0；+28 count=0、+40/+44 head=0、+32 CS=0xb40e00；非空遍历/模式1–3排序未触发）。

### batch N（7 verified / 1 partial）
- `sub_517890`：七份 byte_726C10=0；72B5B0=13/vKey=13（五 gameplay）或 0（dialog/pause）≠27→v4=0→返 0；asm 0x517898 证实 Hex-Rays 漏掉的 v4=0；0x517907..15 返 (v4==1)。
- `sub_535480`：43 项 20B 表实际 u16@+0 与 **u16@+2**（旧模型当 dword 写 u32 误读）；七份 860B 同 SHA `3e5f9b28…`；8ADA80=43；样例 idx1=(116,53), idx30=(640,480), idx42=(160,160)，负→(0,0)。
- `sub_551E40`（契约级）：析构 field13→11→12→写 0x57494E6B→free，恒返1；七份 5C44A8/5C44E0 活对象 magic 0x57494E44、w=0x280 h=0x1E0 pitch=0x500；dialog 4 个 0x57494E6B 对象。
- `sub_564F18`：32 槽×100B 表 ids[32]/active byte(+12) 七份逐项；活跃数 [10,9,9,8,8,2,2]；active 且 id==a1→idx 否则 −8；pairfinal idx0 id0x4A0→0、idx17 id0x631 inactive→−8。
- `sub_451890`：type0 流 "SaveData\\DB\\Trophy.CDB"（dump 0x67BC70），record size 0x28，key 7C4B80=1；67966C 起 172B 七份同 SHA `0a19d05a…`；record0 dword0=5 被跳过，record1..3 全 0；key=1→0、key=5→0、key=0→命中 idx1(返回1)。
- `sub_55D0D0`（契约级）：七份 *(u32*)0x9EDAF0 = pairfinal 0x1BC30000,gstatecheck 0x1BB60000,gstatecheck2 0x1BB60000,inputlive 0x1BB70000,inputlive2 0x1BB50000,dialog 0x1BCB0000,pause 0x18FA0000；busy 槽 0/4；delay_event +0x54：pairfinal slot0=0xE2C slot4=0xE18…。
- `sub_421720`（IAT 薄封装）：七份 0x5922AF="close cdaudio\0"；IAT 0x58F6A8 各 modules.json=WINMM.dll+0x12160；5CEA5C=0 七份；result==0 清 flag 并原值返回。
- partial：`sub_56E120`（七份 9EC374/9EC358 全 0；通用链表/CS 布局由活音频槽验证；网络链表删除未观测）。

### batch O（7 verified / 1 partial）
- `sub_4EFE50`：FCE 析构，live obj 0x5DB1408 [0x101014,0x5DE1640,0x446,0x332]，7CBAD0 指向它。
- `sub_54C0B0`：BIGF lookup，0x8D24BF8 count28 car2.fce 326332/306456。
- `sub_551970`：640x480x16 调用点 0x4A2478；WIND 5C44A8/5C44E0: 640/480 fmt16 code120 pitch1280。
- `sub_5572A0`：12B 虚调用 thunk `51 8B 48 0C 8B 40 10 FF 51 40 59 C3`，[obj+0xC]→slot+0x40，EAX=[obj+0x10]，栈参 a2；无 live 实例（代码级+mock）。
- `sub_4820E0`：`mov eax,0x726D18`；5 dump buffer 64B=0,len 726D0C=0。
- `sub_4D2960`：5 dump 48 顶点逐位一致 args 0,1571,500,585,0x5F10063F,raised；7CB0B8=0/8287C0=8。
- `sub_5277D0`：tick559 gate 279%7=6→NULL；14 live slots 87F76C 全 ptr=0x5C303C,[1]=96,[2]=0x3C2AAAAB，update laws & blink 交替。
- partial：`sub_413A80`（5AEBF4=1 但 5CCB94=0、5CCB98[0..9]=0、5CF098[0]=0→handle=0 后读 page0 不可达；jump table 0x413A5C 与 62B 错误串已核）。

### batch P（7 verified / 1 partial）
- `sub_55CFE0`：9EDAF0 4096B=39×104B slot，仅 slot0/4 初始化；slot0+0x60=3，slot4+0x60 五份 272/264/267/280/277，+0x64=0xFF；handle=slot|(seq<<5)，pool head/tail 差 0x30。
- `sub_5465A0`：9E6D14 五份 record=[handle,0,3,0,tid]（0x0D98/0x0D00，tid 0x5AC0/0x4E0C/0x4E20/0x4C2C/0x4464）；9E6CA8=1；CS 六 dword [FFFFFFFF,FFFFFFFF,0,0,0,020007D0]。
- `sub_54C4A0`：off_5C3AC4→0x5AA0F8→".fsh"；调用方格式串 0x59736C "%s%s.qfs"/0x597375 "%s%sfsh"/0x5A9B60 "%shud.qfs"/0x59A0AC "Slides\\T%d_%02d.qfs" 全部 dump 逐字节；扫描规则 +512B 缓冲。
- `sub_4EF280`：pairfinal 9 个 magic=101014 FCE 头，132*parts+4*tris==分配块 ptr−12 的 size；sum(a1[328+i])=tris、sum(a1[456+i])=parts；runtime tri word+4==3；两份 12*tris 拷贝相等；五份 821C50 模板 8248B 全 0。
- `sub_450FC0`：5B0718=[1,2,2,2,2,1,1,40]；off_5B07A0[1,2,5]=0x6796A0/0x679748/0x67BAB0；7 个 key 存储全 0→无匹配；68AB0C=0 五份。
- `sub_54A5F0`：byte_9EF370=1、9EF371=0x7F；五份 32×100B 记录表全部内联；pairfinal 选 [0,1,3,4,5,6,7,16,30,31]，sar(i32[+0x2A],24)=[7,14,10,8,12,3,78,98,0,16]。
- `sub_4694D0`：9E800C 五份 0x71221360/0x73471360×4，vulkana base+0x1360；六调用发出 [(13,0),(21,0),(104,0),(2,0),(4,0),(706,1)]，末态 [−1,0,0,0,0,−1,−1,−1]。
- partial：`sub_552840`（44 条 32B THRASH glyph 顶点 → bbox (0,0)-(68,134)/width68/height134；全局 5C4460=400/853A98=3840/59799D=640.0/729284=1；无原函数 width 与这组顶点的成对记录）。

### batch Q（7 verified / 1 partial）
- `sub_517920`：a1!=0→mode2+518BD0 否则 mode1；4EC880(mode) 后 15 次 517890，返 14；五 dump 8ADBF4=1/8ADBF8=0，model mode1→(1,1), mode2→(2,1)。
- `sub_56DFD0`：pairfinal 9E9510=0x52EE0B0，对象+0x1C 列表 count40 flags3 head0x52EE754 tail0x52EE13C CS0xB40EE0；40 节点链步长−0x28 到 tail；空表 +0x38/+0x54/+0x70 flags2/2/3；五 dump 同相对布局。
- `sub_489410`：dialog snapshot 表 0x6D752C: count3 cols2 head0x67E5010 idxArray0x67E4CA0=[0,1,2]，3 行×2 子节点；0x6D70CC: 2 行×4 子节点；追加行→index=count−1。
- `sub_43C660`：五 dump 7C4BEC=0, 661950=[0x65B030,0], *(0x65B030+8)=0x661D98, byte+6=1, fallback 661A88[0]=0x661D98；返 0x661D98。
- `sub_510AB0`（纯寄存器选择器）：dump dword 7C4B80=1/661950[0]=0x65B030/661A88[0]=0x661D98/rec0+810=0x80000/8702AC/B0=0/8287C8=1 作实参，三分支输出/写回。
- `sub_473180`：23 个 68A094 缓存指针非空（五 dump 23；[23..49]=0），23 条 rec dword@806=0、dword@810 高 16=[8,7,1,1,9,8,6,5,8,5,4,7,7,7,8,8,1,1,0,0,0,1,2]；读 806+2*a2 未对齐 dword>>16：a2=0→0、a2=1→0（全23）；a2>1→−1。
- `sub_54AFB0`：五 dump 9EF370=1、9EF374=0、9EF380 非零；pairfinal 32 槽×100B handle/valid 逐槽（10 活跃 0,1,3,4,5,6,7,16,30,31，handle&31==slot）；从 9EF3B8 读 records，active 返 0、flag0 的 0x62/0x508 返 1、0x401 返 1、−1 返 1，enabled0 返 −10；**旧 retail_state_ops156 的 return v1 是误读（反汇编显式置 EDX）**。
- partial：`sub_4FBBA0`（五 dump+dialog+pause 82656C 8 word 全 0；仅断言 lookup(0)=0/lookup(非0)=−1）。

### batch R（8 verified）
- `sub_481FF0`：89A34C 表基址 5 份=0x05BA1A20/0x03211A20/0x032C1A20/0x03231A20/0x03211A20；caller id 0x409/0x216/0x346/0x24C/0x2F9 经偏移 0x6A11/0x534D/0x5FAD/0x55DF/0x5C23 得 "Switching Audio Modes"/"Connecting..."/"Connection Lost"/"Load failed"/"failed to connect"；init tuple 1,&0x726BC4,1,0x226(550),0。
- `sub_517980`：8ADBF4=1,8ADBF8=0→4EC880(0)→(0,1)；726BF4/726C18/726C10/726C14=0,726C9C=255；vKey=13,secondary=13,tick=4066→49EA40(1) 走 Enter 排空返 0；9E7064 三活槽 (0x5804A0,1)/(0x553C90,4)/(0x54A068,0)，五 dump fired/next-after 全预测一致。
- `sub_488FB0`：分发链五个列表对象 0x6D752C(+132=3,+100=0)、0x6D70CC(2,0)、0x6D6E9C/0x6D6D84/0x6D6B54(0,0)；sibling 0x6D72FC/0x6D6C6C 为 (0,1)→清 0；全部 +212=+224=0。
- `sub_4EC950`：821B34=460（==input.native_cursor_y），821B30=365；726CA0 行 top 187/217/247/277/307，pitch16 得 17/15/13/11/9；边界 top=460→0, 461→−1, 443→1。
- `sub_51A360`：记录 8539D0/853A10/853A30/853A90 的 [4],[5],[7],[6]→(x,y,height,width)；853A10→(0,120,3840,1920)==4 dump 853A00..0C；853A90→(0,0,3840,2160)==gstatecheck2；853A30 3840x1080 排除宽高传反。
- `sub_492760`：8287C0=8、byte_726C10=0（跳过 484CB0）、72939C=0x68C870；header +22/+24/+26/+34/+36=89/0/100/0/0；13 条 68DB34 记录 raw_key>>16=0；byte@+8 正的有 [0..8,11]→10 次回调（4AAC80×1+4AB8C0×9）；8AA5BC=1933 +2<=tick 4066→0 spins 写回 4066；末尾 5C2EB4=0x3F7FFF00,5C2EB8=0x37800080。
- `sub_4BC840`：六个 widget 指针 5B7654..→0x694894..0x694E0C，全 type+0=20 且 +0x88=0x4EC040；694CF4 的 36-dword fixture 与 pairfinal 逐字一致（其余 dump 仅 dword12/31 堆指针不同）；对应 4EBC00 type-20 写 0x4EC040@+136 分支。
- `sub_549CC4`：9E6FC4[0]=0x0536E760/0x029DE760/0x02A8E760/0x029FE760/0x029DE760，[1..31]=0；byte_9EF370=1,9EF374=0x100；slot0 +0x16=1,+8=1255（gstatecheck2=1288）；idx1..31/32/−1 返 0（caller −8）。

## 3. 受控采集 R593-B 成功（attempt2；normal race hooks）

产物 `build/recon/agent_round596/capture_B/`：REPORT.md、verification.json（**44/44 checks passed**）、attempt2/{events.jsonl(390), manifest.json, state_trigger.json, state_after_hits.json, r596_hooks.js}、ledger_rows.json、attempts_summary.json。
- 进入 race：auto_race.py → HILLS single race，tick=7（18.17s）；late attach tick 146（setup 0.659s）；present watchdog presentSeq=46；pid 16572；stop_reason=all_thresholds；390 events / 927 blobs。
- **G06 sub_54BB10 → verified**：totals 59071；count<=64 44667；记录 100 对（count 4..22）。**out=src·matrix：5190/5190 f32 逐位相等 max|Δ|=0.0**；retval eax=src+count*12 100/100；caller 0x4f08a5×75、0x4f09f3×25。
- **G05 sub_509BE0 near（保持 partial）**：near=525、near_taken=525；8 个 near enter/leave（tick146–164，racer0/1，距离 7.50–22.08，scale1.0，阈值30，leave retval=7，每个嵌套 3 次 5092F0）。arena delta racer1 9056B、racer0 8864B；5 完整 triple cursor/delta 对账（9056=4736+2304+2016 等）。delta 扫到 **15 个 type-130 descriptor**（0x82，4 vertices，color 0x6fffffff）；**12 个 510A70 @0x50a373 type-128 descriptor**（+6=0x80，4 顶点，ptr=desc−0x80/−0x60/−0x40/−0x20，+24=0x8aa360，+28=0；32B blob 全存）。near 输出已捕获但公式未对齐 → 仍 partial。
- **S01 sub_435280 view1（已 verified，补 view1 证据）**：totals 106280；view1 gate 命中 27866；10 对 view1 enter/leave（tick320；caller 0x4378a0×6、0x438e94×4）。gate: 686370=1、655B94=0x655AA4、828FE8=1。**view1 guard=[1380,2245,14,311]**（view0 同时刻 [0,3840,120,2040]）；655AA4 阈值 150/100/40/80 vs 655A54 500/500/500/500。返回码序列 [0,0,0,0,16,16,0,0,16,16]；按反编译公式用捕获输入重算 **10/10 一致**（3 early-reject、2 depth-x、1 depth-y、4 四角 flags=16）。同 tick view 快照已存（ctx0=1,pos=(−79.8404,8.6421,64.2641),trans=(−5.2506,4.3367,−102.6235)）。
- **S02 sub_454CD0 + 456C00（已 verified，补 clip fallback）**：1139 clipped 调用（首次 tick 7073，全 view1，clip byte 全 0x02=right guard）；456C00 ret 0x454e56=1139（1:1）。记录 30 对 454CD0+30 个 456C00：triples (0,0,2)×9,(2,0,0)×4,(0,2,2)×9,(0,2,0)×5,(2,2,0)×3；OR 全=2；**high-byte AND mask=c1&c2&c3 全 0 → ClipFallback**（AllClippedMask 本轮未观测）。456C00 bl=2、3 Rvx 指针同序一致；454CD0 leave eax=0 30/30；**pre/post 3×32B Rvx 90/90 字节全等**。
- **S06 bonus**：4F0E00 4 对（a2_index 16,17,8,1；a7=view basis 0x82902c，a8=view translation 0x829020）；4F0860 6 对（counts 15,15,347,22,22,22；retval=out+(count−1)*32 6/6）。
- 门/状态：tick146 时 8287C0=8, 828FE8=0, 686370=0；8 racer 距离 [7.504,22.039,33.219,47.712,58.820,73.181,84.427,99.428]（racer2=33.22>30 不 near；与旧 pairfinal racer0..2 不同）；tick~1191 后 509BE0/50A3B0/4F0E00/4F0860/54BB10 计数停止增长；tick7073 起才出现 454CD0 clipped 突发窗口。
- attempt1 失败留档（auto_race 按键落在 Credits 页，100s 无 race tick，0 events；cleanup recovery documented）。
- cleanup（attempt2 全绿）：frida_detached=true，killed_pids=[16572]，leftover_pids=[]，temp_copy_deleted=true（retail596_B），source_hash_unchanged=true、source_tree_unchanged=true（1304 files/526,164,123 B；tree sha 603a4da1…fbb254a；nfs4.exe sha 17a0f96c…62980）；无 RenderDoc；无 Interpreter.replace/Memory.write/WriteProcessMemory；仅改 copy 的 nfs4.ini NoMovies=1；无残留进程/copy。

## 4. 下一批（自动继续）
1. 继续从 4625 analysis_only 按 callers 选批（callers ≤9 段）。
2. 继续 capture_plan：R593-D sun-facing（4CCCF0、4E41B0）；R593-E Hot Pursuit（4D8050、430450）；509BE0 near 公式对齐（已有捕获数据：15 type-130 + 12 type-128 descriptor blobs）；以及 853B74/7C4BE4==2 的 post-race results overlay。
3. 旧 bug：retail_align_batch221::sub_4ee210_hsv 纯 >>16 应改 round-half-up（dump 96/96 vs 69/96）；其它 lossy sketch；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
