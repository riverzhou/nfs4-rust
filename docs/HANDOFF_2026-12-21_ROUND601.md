# Round 601 交接：7 批 ×8 = 56 个 analysis_only（32 verified / 24 partial）+ R593-E 采集（用户纠正按键 → 历史 auto_race 18 键序列重做）→ verified 1109 / partial 164

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读（capture 全部 cleanup 绿，源树 sha 603a4da1…/exe 17a0f96c… before=after）。HEAD 前 `6ef386af`。本轮 8 子代：batch V–AB（各 8 函数）+ capture-run R601（R593-E）。

## 1. 计数（Round601 末）

- 起始：verified 1077 / partial 140 / analysis_only 4401 / out_of_scope 751 / untouched 0。
- **结束：verified 1109 / partial 164 / analysis_only 4345 / out_of_scope 751 / untouched 0**（总 6369）。
  - +32 verified：batch V 6、W 4、X 2、Y 4、Z 5、AA 5、AB 6 = 32。
  - +24 partial：V 2、W 4、X 6、Y 4、Z 3、AA 3、AB 2；capture R593-E 两函数保持 partial（无升级）。
- `cargo test --workspace` **5966 passed / 0 failed**（5893 + 73 new module tests；log `build/recon/agent_round601/lead/cargo_test_workspace_final.log`）。
- 新模块（crates/nfs4-engine/src/，lib.rs 各 +1 `pub mod`）：`retail_dump_align601_v.rs`(9 tests)、`_w.rs`(9)、`_x.rs`(14)、`_y.rs`(10)、`_z.rs`(14)、`_aa.rs`+`_aa_consts.rs`(9)、`_ab.rs`(8)。各 `build/recon/agent_round601/*/ledger_rows.json` 已由 `build/recon/agent_round601/lead/apply_ledger_rows.py` 合入；batch_t 的 GBK 问题同前（本轮文件均 UTF-8）。修了 1 处 bracket-paren 误认 markdown 链接。
- **注意**：batch601-v 的 commit 最初被漏掉（消息到达后未及时 cherry-pick），收尾时补入（`710e497f` + `376b8e4b`）。

## 2. 新 verified（32）

### batch V（6 verified / 2 partial）
- `sub_556150`：12B 相同；IAT 0x58F5AC→kernel32 thunk→KUSER_SHARED_DATA TickCountLow × 0x0FA00000 >>24 = [81782078…179574703]；同一启动 5 份 tick 差 vs started_utc 墙钟差 −10.9/−3.8/+3.1/+1.0 ms（≤15.625ms）；dialog/pause 为另一次启动（wall−tick≈162,899,165ms）。
- `sub_54A8AC`：9EF370 低字节=1（0x207F01×6、pause 0x200001）；9EF3A0=0x0054A8AC 7/7；活动槽 8 个（dialog 1），*(u16*)(ptr+6)=[84,4,128,4,58,70,8,75]（dialog 38），首 dword 0x6C4B4E42；64 槽 gate 重放（present→0、absent→−8、busy→−18、disabled→−10）；slot0 命中数 [15,18,18,15,16,31,21]。
- `sub_55AF80`：`FF 05 6C 59 5C 00 C3` = inc dword [0x005C596C]; ret；5C596C=0 7/7；bump 0→1/1→2/0xFFFFFFFF→0。
- `sub_473D20`：68A090=23；23 条 record id 与 +888 flags 7/7；word_68A02C=[2415..2430,0]；dword_689FBC=22；word_689FC0=[2415..2436,0]；5B3110/5B2F08/5B2FCC 颜色逐项重放；68A15C[id]=index 全 23 项；68A228→record[21]、68A224→record[0]。缺口：word_5B2EA4[16..21]=0，仅对齐前 16 项。
- `sub_480C70`：726CF0=5、标签 "Single Race…Cancel"；x=295、y=[187,217,247,277,307]、w=[66,63,53,67,40]；726C28[0..8]=0；5B7614=0；729284=[1,1,1,1,1,0,1]、7CB094=0x10DC/dialog 0、8287C0=8；alpha 0xFF→b70=0xFFFFFFFF、b90=0xFF34F9D5；x 边界 [310,313,346]。
- `sub_40D910`：6 份含 racer dump×8=48 条：flags504∈{5,11}、flags505=0、a2048=0、a244∈{0,1,3,4}、speed 0.158..22.192、t180 80.556..93.056、t20c 0.43..0.515、grip=1.0 48/48、assist∈{0,1,2}；48 个输出 f32 位型全由 dump 输入模型复算相等。**既有 upgrade54 把 table+0x20C 当 i32 是错的，dump 位型是 f32**。
- partial：`sub_56B140`（布局 5C5F1C=[0x560570,0x560590,0x5605A0,0x5605A0,0x5605D0,0x560610,0,0,0]；LUT 5C6CFC[0x78]=16,[0x7A]=4,[0x7B]=8,[0x7E]=15,[0x7F]=24,[0x7D]=32,[0x6D]=16；5C3990=40000；551990/560630 路径生成 8B 描述符 [0x78,0,…]，clip 后 0×0→early return 0；无逐行回调 live trace）；`sub_56C3A0`（5C6F8C[0..64]、5C6D8C/5C6E8C[0..64]（仅 index 40,41,42,43,47 不同）；64 个 class-pair 中间格式+回调重放；5C7BB0=0..31；5C6D88=0xA1133C；A1133C 前 16 项 6 份 [0,0x1F000000,…] vs dialog [0xFFFFFF,0x11FFFFFF,…]；源描述符不在 dump，转换主体未触发）。

### batch W（4 verified / 4 partial）
- `sub_566F90`：64 槽中仅 slot0 used=1，flags=5、letter=4、buffer=0x4000、mapping=−1、view=0；3 行 flags=0x205/byte9=2。
- `sub_480890`：5 项 x=[187,217,247,277,307]、y=295、h=[66,63,53,67,40]、hi=17；rect=(127.5,225,352.5,415)、anchor=320。
- `sub_52D150`（主路径）：7/7 恰 1 个活 STRM；v10=p64−p72−1=[2219,2643,2643,1483,1483,5943,3603] 全 <0x2000，+40=2。
- `sub_42CB70`：gate=1、mode=0；43DED0 按 dump 指针解析为 [2,2,2,2,2,0,23]，负 result 调用路径返回该值。
- partial：`sub_4A8160`（7/7 同 SHA-256 860051ff…；未定位活文本 widget 缓冲，编辑器模型仅合成）；`sub_411B30`（7/7 direction=0、limit=1087(dialog=0)、三个计分计数器全 0；缺活实体结构）；`sub_51C230`（状态元组 5BF26C=[0×5,1,1]、853B1C=0、853B20=[1×5,0,1]、853B24=[0×6,1]、853B38=[2×5,0,2]；无 arm 可唯一解释。**pause_snapshot 的 0x0051C230 前 5 字节被 Frida 改为 E9 CF 5B D1 0B（jmp 0x0C231E04，endbr32 蹦床），其余 631 字节与另 6 份相同**）；`sub_523520`（gate=1；系数 0.3333/0.25、6.0/8.0 已确认；两套 bucket 数组 7/7 全 0）。

### batch X（2 verified / 6 partial）
- `sub_54BE60`（v2 活路径）：6 份 race dump 共 14 份活 BIGF 目录；pairfinal 28 条/532B、27 条/512B；car.fce@155→(1199696,311680)、dash.fsh@512→(5005508,66616)；重建目录逐字节相等。
- `sub_41A950`：5 个 dump 的 5CCED4 与公式(phase,word) 9/9 全等（含 /2、phase<5 与 phase≥5 变体）；pairfinal (3,1)→−8、(6,1)→−7；inputlive (3,0)→−4；inputlive2 (9,0)→−2；subject +1772=0、+504=0xB。
- partial：`sub_417DC0`（56/56 racer +1918=0、+1920..1928=0，+20..28 仍非零 → 未运行；**+1107 按机器码是 4 位 bits7..10，非 Hex-Rays 的 5 位**）；`sub_4ED8A0`（54 活 FCE 权重全 0、flag bit0 全 0、cur==undamaged）；`sub_45BA50`（48/48 active racer 走 8 点快路径；45B200 输出区 +424..+456 全 0）；`sub_5283A0`（16 行声音表；224/224 wheel-slip=0、+1252=0、+2572=0、5BFE0C[9]=0 → 0 活调用）；`sub_43BF60`（kind2→17 的 gate 数值可通过，但 kind19 anchor target/from/progress/offset 全 0）；`sub_4EF730`（54 活 FCE +7992 存 0x10D1..0x10D8，但该槽同时由 4EF920(TGA)/4EF520/4D16B0 写，不归因）。

### batch Y（4 verified / 4 partial）
- `sub_4C3570`：7/7 825D6C=0/7421A8=0/7C4BEC=0/7C4BF4=0 → 确定性路径+颜色覆盖；7C4B30/7C4B84 各 21 dword 全同（River、+0x10=0xA、+0x20=0x80D2CFC6、+0x50=1 等）；68A15C[16]=0xA；68A094[0]+940=[0x3F666666,0x3F352D5A,0x4018F5C3]，68A094[10]+940=[0x3F7FFFFF,0x3F210C51,0x400F0A3D]。缺口：825D6C!=0 随机分支 0/7 观测。
- `sub_4920F0`：7/7 729294=0、7C4BEC=0、7C4BF4=0 → 仅 CommPan |=0x81；6 dump 729284=1/729290=0，dialog 729284=0/729290=0x321D740/72B5BC=1；7 条菜单串（mmnu,%s%s.qfs,%s%sfsh,racenow,credits,CommPan,racenow）。
- `sub_4FC3F0`：7/7 word@82650C=1 → SendVersionPacket 分支；5BD110="4.50\0"，5BD250 全 0，82650E=0，82651C=0，5C3AD1=0；9E6D54=4066/3960/3962/4527/4527/2328/5712。缺口：82650C==0 轮询循环 0/7 观测。
- `sub_56AFAC`：dump 读出 355B 本体+紧随 355B 作源，dst 偏移 0..7 × len 0..=355 共 2848 例逐字节相等；跨 128/32/8 边界（470B/1024B 源）。
- partial：`sub_452DA0`（7/7 5B87F8 i16 表 [30,25,20,16,12,8,4,0]；mov 0x5B87F6(,%edx,2); sar 16 对上；5B0718=[1,2,2,2,2,1,1]；512B 记录行在调用者栈上）；`sub_480700`（726CF0=5、726CF4=0x72B6A8→5 个非空项 "Single Race"/"Hot Pursuit"/"Knockout"/"Tournament"/"Cancel"；729284=1(6)/0(dialog)；**零宽下界 acc=330(hw)/390(sw) 与 dump 0x726C50..5C 跨度 190 矛盾，8287C0=8 应写 726C9C=0 而 dump=0xFF → dump 布局全局量陈旧**）；`sub_49FA40`（7/7 729284=1(6)/0(dialog)，853A98=3840/640，59799D=0x44200000=640.0f，5B8490[15]=0x5B84D0/[16]=0x5B84F0，font0=0(6)/0x686E4B8(dialog)；用 dump 文本 "Single Race"/"Cancel"+7px/字节模型对齐；缺口字形宽度来自字体引擎）；`sub_450B50`（7/7 7C4CDC=0、7C4CE0=1、sel0+0x50=1、sel1+0x50=0、5934C7="rb"、5B06B4="CDB"、5B07BC 七名、67BC70="SaveData\DB\Trophy.CDB"；缺口 fopen/fread 无 dump 观测）。

### batch Z（5 verified / 3 partial）
- `sub_4CA190`：arena 0x828FD0 扫描命中 32/33/33/32/32/0/32 个 192B 块；flags=0 分布 96、flags=8 98；pairfinal 0x53A1A20 与 flags0 块 0x53A36A0 的 48 dword 逐位相等。
- `sub_43BB50`：pause snapshot actor 0x65F1D0(type23) 由 dump src/target/旧法线重算 basis，cos=−0.3464，9 个 f32 行最大误差 2.375e-8；dbl_592A3D 位型 0x3FEFAE147AE147AE。
- `sub_567300`：7/7 count=64，仅 slot0 open (lane4,f8=5,f12=0x4000,f28 随 dump)，CS 与模板 20 3a 5c 00；`add al,40h` 证明 lane4→'D'。
- `sub_4EF310`：6 非 dialog dump 共 54 FCE 调色板（4/5/6/8 色分布 21/7/11/15）；8 组 dump 样本作 initial 的 winner index 全等，距离误差≤2e-3。
- `sub_4EF160`：54 FCE 两份 12*n 拷贝逐字节相等、a1[15] 4*n 清零数组全 0、a1[16] flag bit0 全 0；pairfinal 9 条 shape 入 const。
- partial：`sub_421550`（7/7 5CEA5C=5CEA60=5CEB98..A4=0，入口未执行）；`sub_4B6E70`（tag "nul"@59896A 已核，7 dump 无 live 416B 音频对象/无 4B68B0 构造标记）；`sub_557390`（7/7 5C5794=5C5798=0；描述符 5C582C/回调 558C40/+16=0 已核）。
- **发现旧实现问题（未改旧模块，新模块已按 dump/反汇编正确实现）**：1) retail_align_batch206 的 SUB_481A00_DWORD_5CEBA0=0x005CEB94 错 → dump 字节 `b9 a0 eb 5c 00` → 0x005CEBA0；2) retail_align_batch229::sub_567300 用 lane+'A' → 应 lane+0x40（lane4='D'）；3) retail_align_batch186::sub_4ef160_copy_face_arrays 漏了 base+a1[15] 的 4*n 清零（0x4ef225 call 0x547c8c = memset(EAX=base+a1[15],EDX=4n,EBX=0)）。

### batch AA（5 verified / 3 partial）
- `sub_411E20`：7 份 dump 三槽数组+8 racer +152；2.5/0.21666666666666667；pairfinal brake[−6,−6,0]→[−12,−12,0]、cycle[0,0,5]→[0,0,10]。
- `sub_43DC80`：7 份 dump lane 状态（2/23）、DF0 表（0x65b030/0x65f1d0）、a2=0..31 失配掩码与 charge 掩码全断言。
- `sub_40D550`：6 非 dialog dump×8 racer；常量 0.5/2.0/3.0/−5.0；输出 10.25(0x41240000)、10.85(0x412d999a)、11.2(0x41333333)；0xFF latch 与 −5.0 门。
- `sub_474540`：7/7 相同 23 项缓存车辆 (flags888, field796)；预测 true 索引 [0,1,4,5,6,7,8,10,11,12,13,14,15]。
- `sub_4C3A20`：7 份 dump×rec1..6：42/42 名字匹配车手表，42/42 满足 +0x18=0,+0x20=1,+0x24=0,+0x38=0,+0x64=0,+0x68=r,+0x1C=2,+0x3C..+0x54=5BA268；+0x14 全在 rank 集 {0,6,7,10,15}，+0x6C∈0..6。
- partial：`sub_575F00`（7/7 5C79B0=0、A11EB0[0..16]=0，有效端口门全 false）；`sub_41A5C0`（7/7 86FA88=0、86FA60[0]=0、7C4CF0=0、5CCEBC=[0,0,0]，循环 0 次）；`sub_588BF4`（7/7 常量 8.0/0.001/1.04、9F041C=0x57b280、mask [0,1,3,7,15,31,63,127,255]；无已解析几何表配置）。

### batch AB（6 verified / 2 partial）
- `sub_5346E0`：7/7 8ADA80=43，43×20B 表同 SHA-256；dialog 729290=0x0321D740、bank count=324，nfsk→entry321/off6787464→*out=59336904 等 4 项。
- `sub_5482B0`：7/7 gate=1；pairfinal 8 个 BNK 记录 (kind,count,size) 全读；slot1 kind4 136B、slot3 kind2 140B 等。
- `sub_526480`：7/7 prefix `Data\Audio\Speech\`、locale English、8 name、mode=0 → `Data\Audio\Speech\English\pgnorm`。
- `sub_452170`：7/7 缓存 60×(−1,1)；Car.CDB 记录 {8,1,168}，frame[1]=1→2，a4[1]=1。
- `sub_401530`：7 dump×8 racer=56 个状态全返 0；now 559/466/468/669/674/0/470，ptr[0x38]=640。
- `sub_4F02B0`：7/7 5BD018 的 9×f32 bits 由 dump 的 cos/sin 逐位复现；常量 0xBF000000(−0.5)、0xBFD0000000000000(−0.25)。
- partial：`sub_452980`（7/7 a1=a2=1，type-4 记录 {5,1,172} 过滤失败→fread EOF→返 −1）；`sub_4F21A0`（7/7 gate=0、8 槽全 0、826524[0..8]=0；认领路径未执行）。

## 3. R593-E Hot Pursuit 采集（capture_E + 用户纠正后的 capture_E2）

### 3.1 用户纠正（重要）
- 用户指出“进游戏的按键设置错了，之前是好的，查一下历史”。核对：`C:\Users\River\AppData\Local\Temp\replay.py`、`build/keylog.txt` 16592s、`docs/KEYBOARD_AUTOMATION.md`、`tools/memory_recon/auto_race.py` 一致 = 18 键序列 `Down, Left×4, Enter×2, Down×10, Enter`（0.00/0.44/0.62/0.80/1.37/2.48/3.59/5.76…7.59/8.94 s，VK keybd_event 50ms hold，AttachThreadInput 置前 + 0.6s，launch+4.5s 启动 `auto_race.py --menu-settle 0.3 --race-load 30`）。Round 601 的 capture_E **没有调用 auto_race 序列**（只 import focus_window），自己用 Up/Down/Enter、2ms hold、tick-sync 导航（attempts 1–8）→ 错误。
- capture_E（旧、自定义按键）结果：自然到达 Hot Pursuit（7C4BF4=3 582/735 样本、661A7C=5 536 样本，tick 到 15604），但 825D6C 恒 0、810A7C/810ABC/810AE0 全 0、5CBD4C 全 0 → 4D8050 0 次调用；430450 gatehits 67854，12 enter+12 leave（tick 0–2，planar_speed=0，before==after 全零）→ 负结果，两函数仍 partial。verification 35/35。

### 3.2 capture_E2（历史 auto_race 18 键序列重做；verification 95/95）
- **attempt1_baseline**：未改的 auto_race.py 18 键全发（launch+4.87s 启动）→ 自然进 Single Race：tick 7 @ launch+22.84s，max tick 1463；7C4BF4=0, 661A7C=0, 825D6C=0, 661A64=8, 661A68=7；0 hook events。→ 历史序列仍照旧有效。
- **dialog 只读观测**：t0+2.4975s 出现 "Select race type:"（d726C20=1、726CF0=5、726CF4=7517864、labels [Single Race,HotPursuit,Knockout,Tournament,Cancel]、5B7614=0）。注意 726C20/title 关闭后不清零。
- **关键发现**：选中 HP 后，历史序列余下 Down×10+Enter 在 HP setup 页会落到 Exit Game → "Exit to System?"（attempt2 实测，labels [Yes,No]，无 race）。→ 不能盲目跑完 18 键：改为 dialog 时只发一次 VK Down(0x28, 50.5ms hold) 使 5B7614 0→1；历史第 2 个 Enter(t0≈3.61) 确认 HP（7C4BF4→3）；在 helper 打印第 7 行 key line（Enter key-up，t0=3.64s）后停止 helper；HP setup 页 ready（t0=4.26，vKey 复位 0）后等 16.0s 再发一次 VK Enter。
- **主采集 attempt6_hotpursuit**：该 Enter @t0=20.2479s 被接受（vKey 0→13 @20.31），8ADA84→0/8ADBF4→1 @21.4366（+1.19s），729284=1 @23.018，661A7C 1→5 @28.76–29.03，tick 7 @launch+35.802s；attach tick 150；watch 至 tick 3064。门值：7C4BF4=3 在 1387/1509 样本（868 race 样本全 3）；661A7C=5 在 871/1509；825D6C=0 全 1509；661A64=2,661A68=8；810A7C/810ABC/810AE0 全 1509 快照为 0；5CBD4C blocks 全 0。
- **hooks 结果**：present watchdog presentSeq 2833、errorCount 0；454E60 总调用 602215，g11_ret=0，4D8050 未被调用（totals 无 key）；430450 gatehits=11504；12 enter+12 leave（ticks 52/54，ra 0x004496ed），gate 全 3/5/0，planar_speed=0，5CBD4C before==after 12/12 且全 0 → **G11/G12 均无正输出，4D8050/430450 仍 partial**。
- **修正**：计划猜的 “825D6C!=0 → 7C4BF4=3” 自然 Hot Pursuit 下不成立（825D6C 恒 0）；7C4BF4=3 来自 race-type dialog 回调 sub_4A1020：dword_5B861C[1]=3（表 dword_5B3898[1]=3）；随后 47D370 保持。661A7C=5 = 5 台 flag 0x20 pursuit 车（661C48[0..4]）。
- 其它：attempt4 也到 HP race（24 events）但起跑瞬间前台被 DSH GUI 抢走（59.4s 后才起跑）；attempt5 外部 vKey=13 干扰转成 Single Race；均只作旁证，主证据 attempt6。**运行 capture 时桌面有并发真人键鼠输入，建议空闲检测后再跑（driver 已记录 fg/vKey）**。attempt2 还测过 HP 后跑完 18 键会进 Exit Game 对话框。
- cleanup：leftover_pids=[]、temp copy deleted、frida detached、helper terminated；E:\NFS4 1304 文件全树 hash 未变（603a4da1…）、nfs4.exe sha 17a0f96c… 未变；未改 tracked 文件（本子代）。

## 4. 下一批（自动继续）
1. 继续从 4345 analysis_only 按 callers ≤4 选批。
2. capture_plan 剩余：post-race results overlay（853B74/7C4BE4==2）；R593-E 的 810A7C/810ABC/5CBD4C 仍全 0 —— 4D8050/430450 需别的特殊赛事（Knockout/Tournament 7C4BF4=2/1 过不了 ==3 门；825D6C 恒 0）或说明这两个函数在自然 Hot Pursuit 下不可达（partial 维持）。可考虑用修好的 driver 重跑 R593-B（非必需）。
3. 旧实现 bug：batch Z 发现的 3 个（SUB_481A00_DWORD_5CEBA0、sub_567300 lane+0x40、sub_4ef160 漏清零）+ batch V 的 upgrade54 table+0x20C f32；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
