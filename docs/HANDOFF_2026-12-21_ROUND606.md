# Round 606 交接：8 批 ×8 = 64 个 analysis_only（59 verified / 5 partial）→ verified 1342 / partial 243

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `b6dd84f9`。本轮 8 子代：batch BA–BH（各 8 函数，共 64 个）。

## 1. 计数（Round606 末）

- 起始：verified 1283 / partial 238 / analysis_only 4097 / out_of_scope 751 / untouched 0。
- **结束：verified 1342 / partial 243 / analysis_only 4033 / out_of_scope 751 / untouched 0**（总 6369）。
  - +59 verified：BA 8、BB 5、BC 7、BD 8、BE 8、BF 7、BG 8、BH 8 = 59。
  - +5 partial：BB 3、BC 1、BF 1 = 5。
- `cargo test --workspace` **6334 passed / 0 failed**（6262 + 72 new module tests；log `build/recon/agent_round606/lead/cargo_test_workspace_final.log`）。
- 新模块（crates/nfs4-engine/src/，lib.rs 各 +1 `pub mod`）：`retail_dump_align606_ba.rs`(9 tests)、`_bb.rs`(9)、`_bc.rs`(9)、`_bd.rs`(9)、`_be.rs`(9)、`_bf.rs`(9)、`_bg.rs`(9)、`_bh.rs`(9)。各 `build/recon/agent_round606/*/ledger_rows.json` 已由 `build/recon/agent_round606/lead/apply_ledger_rows.py` 合入；修了 2 处 bracket-paren 误认 markdown 链接。

## 2. 新 verified（59）

### batch BA（8 verified）
- `sub_451930`：7/7 72B700 空、60 cache keys 全 0xFFFFFFFF；**0x4515B3/0x451763 = 31 C0 (xor eax,eax) → loader 0/40B 记录（不是反编译暗示的 a2 选择 0xA8）**；oracle 9 用例返回 [0,0,1,0,0,1,1,1,0]。
- `sub_51A2C0`：7/7 仅 0x51A2F0 rel32 不同（规范化 FNV 0xfad94f834fa3fee9），per-dump thunk 均 jmp 0x539E60；两段转发参数逐项一致。
- `sub_54BDA0`：dump BIGF dword 0x46474942→2；C0FB 地址 0x51158F/0x5C0A4C→1；0/0x41474145→0。
- `sub_401710`：6 populated dump×8 racer=48 条 candidate bits 全负、cap 全 0；limit 0x41B1C77A=22.222400665283203；below/above/equal 探针通过。
- `sub_53D630`：7/7 8B0068/8B0770 50×9 表、23 live keys，322 次 lookup→base+36*i+8。
- `sub_565774`：7/7 9F55AC+3556*i 条目，56 次 oracle + 6 探针方向字节一致。
- `sub_451A10`：5B07D8=[41,42,−1,−1,4,35,31,16]；9 dump f32：1→41、2→42、9→39、2.5→42、9.5→39、1.5→41、0.5/3/10→0。
- `sub_5706F0`：7/7 5AAAE8 54B 格式串；4 dump 16B 输入→42 字符输出，sprintf 返回 42。

### batch BB（5 verified / 3 partial）
- `sub_565724`：7 dump×32 声道=224 状态；byte[+3]!=0 51 个、==0 173 个。51/51 满足 out=((s8[+4]+s8[+5])>>1)*s8[+3]>>7 且 dump +0x3524==(out<<24)|(out<<8)；pairfinal ch0 header 01 07 07 32 07 07 ff ff 02 → (7+7)/2*50>>7=2，+0x3524=0x02000200；173/173 inactive byte[+8]=0、+0x3524=0。**Hex-Rays >>24 的顶字节是 +4/+5/+8/+3**。
- `sub_4757B0`：7/7 68A094[0..23)=23 记录，名称 BMW5、BZ3R、BCAM、B911…KNOC 全一致；23×7 记录 +0x324/+0x328/+0x370 全 0；格式串 %sCars\%s\car.FEC、wb、前缀 SaveData\；oracle 4 dump car 0,1,2,3,22 全返 0，路径 SaveData\Cars\BMW5\car.FEC，fwrite 顺序 02000000,00000000,0000000000000000,00000000（共20B）；fopen 失败→0xFFFFFFFF。
- `sub_47DB80`（契约级）：7/7 同 SHA；dump 字符串 0x594A3E GAME OVER.(10)、0x594A49 CLICK MOUSE TO PLAY AGAIN.(26)、0x594A26 %d、0x594A8B Points:；调用点 mov ecx,2、0xFFFFEEEE；oracle 两次 0x49F990 调用 (text,x,0,y,mode,0xFF000000) 与 (text,x+1,0,y+1,mode,colour)，ESI 原样返回；x/y 合成。
- `sub_492560`：7/7 19-dword 数组：6 份全 0 且 72939C=0x68C870；dialog A0[0]=0x68C870、A4=0、72939C=0x68C8D0；oracle：零态不变；dialog 执行后 A0 全 0、72939C=0x68C870、EAX=0x12(18)。
- `sub_52C760`：环形区间谓词：a1<=a2 → a1<=a3<a2；a1>a2 → !(a3<a1&&a3>=a2)；7 份 STRM 对象基址+字段 64 个 dump-derived 三元组，oracle 38 个 1、26 个 0 逐项同模型。
- partial：`sub_4A4E40`（79B 7/7 同 SHA；7/7 741404=0、72B984 起 racer 8×2772B 全 0，真实 racer 链未观测；7C4C5C u16 表前 128 项 7/7 一致；oracle 合成 racer 48 idx 全等于 (i16)table[idx]/table[idx+16]）；`sub_585E98`（7/7 同 SHA；未定位调用者 codec 状态/真实缓冲区；oracle 22 边界值饱和映射；用 dump 9F55AC 起 432 dword 作源输出 FNV64 0x0098CCFC34B354AB）；`sub_420E40`（7/7 cstr 0x592235="status cdaudio number of tracks"(31)，cch=0x80；7/7 IAT 0x58F6A8=WINMM+0x12160；oracle 每例恰一次 MCI 调用 [0x592235,0x10017F70,0x80,0]；实际 MCI 返回文本未落 dump）。

### batch BC（7 verified / 1 partial）
- `sub_5073F0`：7/7 8 racer +0x34 3x3 矩阵与 +0x78C 零矩阵；模型与 oracle 7×8 组最大差 1.19209e-7；常量 59E0FF=1e-4、59E107=0.5、59E10B=2.0、5BEC5C=[1,2,0]。
- `sub_4317D0`：5C44A8 dword 0x57494E44→0x444E4957；5073F0 代码首 dword 0x83E58955→0x5589E583；5C7158 0x1000→0x00100000。
- `sub_42E790`：pairfinal 5CF090 43→39，清槽 4/5/6/7（handle 0x41F/0x421/0x443/0x464），槽 12 0x3FE 保留；dialog 16→−17（33 次零 handle）；pause 40→40 无调用；7/7 返回 38。
- `sub_469390`：7/7 回调调用序 [(13,0),(21,0),(104,0),(2,0),(4,0)]；5B2B90..AC 终态 [−1,0,0,0,0,−1,−1,−1]；pairfinal 初值 [0x10D6,0,1,0,1,0xFF,0xFF9696C8,1]。
- `sub_545470`：pairfinal pool 0x52E0040、哨兵 0x52E0050、块 size 5464/45569576/885920；n=0→0x6685AC0，n=45569577→0，n=0x7FFFFFFF→0；7 dump×2 半链×16 查询逐项一致。
- `sub_55D110`：7/7 5C7158=4096；"English"(0x59EE35) size 8→aligned 4096，copy 参数 ECX=7/EBX=8；NULL→0x5AA7DC 空串 size 1；flag+12 0→1、slot+44→alloc 指针。
- `sub_4897B0`：6 dump 68DB34+0xD8=0→返回 0；dialog +0xD8=0x4AE6B0→返回 1、把 +0x10 写成 40、调用 0x488CB0(EAX=0x68DB34)；7/7 5B7B2C=0。
- partial：`sub_5261D0`（7/7 87F340=0→返回入口 EAX=0x12345678、无 callee 调用、全局不变；active 分支仅 oracle 合成）。

### batch BD（8 verified）
- `sub_49F1F0`：转发 12 参：regs [0x05BA7EA7,0,0,0]、stack [0,0x17C,0x1001D000,0x1001D004,0,1,0x400,0]；5B8468=0x3F800000；文本 "Race one track with assists on or off."。
- `sub_54A650`：slot0 x=1255/1255/1288/1255/1255/65/1453 → 78/78/78/78/78/75/0；lookup dword 0x4E7F7FFF/0x4B7F7FFF/0x007F7FFF >>24 同值；a1=1/0x20/0xFFFFFFFF→−8，byte_9EF370=0→−10。
- `sub_5574C0`：7/7 5C5794=0、两对象区全零、9ED620=8；oracle 首次 ret 0、5C5794=1、9ED620→9、9ED59C[9]=0x557320；对象 words [0,2,0,0,0x56DDA0,0,pool]；二次调用返回 EAX 不变。
- `sub_437E80`：80B 步长；655B94=0x655A54/0x655AA4；flag=1(gstatecheck2) EAX=3 把 rec3[1] 0→0x429，flag=0 不写；ret 0/80/240。
- `sub_488BB0`（实例缺口）：5B7A18 表+8ACEC8 字模表：idx 0/1/11→16/4/38；dump 字段窗 0x695B50→0x55BC、0x695B60→0xFFFFB08F；分支 items=16/rows=5→0x55BC、3/5→0x55CD。
- `sub_4966E0`：7/7 五个全局→0x6BB28C..（步长 0x118），+0x58 全 0x3E99999A(0.3f)；2.0→1.0、−1→0、+NaN→1.0、−NaN 保留、−0.0 保留。
- `sub_438590`：dump 缓冲 0x64F1C0 正是 Data\Tracks\Hills\Tr.cam；oracle fmt=%s%s\Tr%s、args=[0x59BAB0,0x598E15,0x592A55]、ret=0x64F1C0。
- `sub_4B7130`（枚举路径缺口）：7/7 7C4CDC=0、5B0718[1]=2、descriptor[3]=−1；oracle 捕获 EAX=0,EDX=0x7C4CDC,ECX=栈缓冲,EBX=0，v1[3]=0xFFFF→0xFFFF0000，low=0x1234→0xFFFF1234。

### batch BE（8 verified）
- `sub_52C340`：7/7 72B3E8−base=10112、72B3EC−base=4；record0 count 5964(dialog/pause 6006) 字符串 River/Lamborghini/Diablo SV；oracle a1=0→5964 Diablo SV、a1=1→5708 F1、a1=2→5692 F1。
- `sub_53CF80`：7/7 8AF098=8AF1B8=8AF2D8=0→三 caller 选它；oracle 9 对 dump 字符串 strcmp_ 符号一致（River|River→0、River|Lamborghini→−1 等）。
- `sub_46E160`：7/7 7C471C=1、7C3EC8[0]=0x3F、8 对升级值全 0、689448[0]≠0（pairfinal 0x0DB97664）且 [1..16)=0、5B2C04=[0,4,…,28]；oracle stub 0x46F430 捕获 (0,3,25,1)→EAX0,EDX3,ECX1,EBX0,stack75；flag=0→25；dump 零值 flag=1→100。
- `sub_489690`：7/7 5B7B2C=0、5B7C60=1；oracle flags=0xFFFFFFFF,a2=1→ret 0x02000000、flags'=0xFDFFFFFF；0x3F,a2=0→0x0200003F；0x02000000,a2=1→0；共 7 组。
- `sub_49AA10`：7/7 72B40C=0、72B410=0→10；3×19 表仅 (0,0)=10，其余 56 项=4；oracle 9 对×7 dump 全等表值。
- `sub_54753E`：7/7 5C3A68..7C 状态逆步进 8319/7021/7066/10144/10215/205/6415 步落到种子 a1=0x04DF7492/0x05014659/0x0502616D/0x06B1D092/0x06B2BD05/0x0A96E09E/0x0AB36AD5；oracle 先跑 dump 54753E(a1) 再跑 dump 5474D8 体 steps 次，7/7 六 dword 逐位等于 dump 状态。
- `sub_54B5F0`：6/7 dump row0(9F0338)=[13,64,−1,−1]，dialog=[0,0,−1,−1]；7/7 9EF370=1、9E6DBC=0x568500、9F0340=9F0344=−1；oracle (EAX0,ECX−1,EBX13,EDX0x40,stack−1)→row'=[13,64,−1,−1]、调 568558(0,13) 与 54B630(0,64)；**caller 反编译的 sub_54B5F0(−1) 其实是 a1=0（−1 是栈参 a4）**。
- `sub_5234E0`：7/7 8287C8=1、86FAB4 2048B 与 8702B4 32000B 全 0；oracle 哨兵：a1=0→只清 2048、a1=1→清 2048+32000、flag=0→不写。

### batch BF（7 verified / 1 partial）
- `sub_41C550`：6 race dump：5CCF3C=0、65A9D0=1087、表 SHA 6a0ae1a6…，高半字节直方图 {4:13,5:24,6:492,7:446,8:106,9:6}；oracle 8 索引→[6,7,8,5,4,9,6,6]，强制 flag→7。
- `sub_4031B0`：racer0 0x661D98：+1448 u32 0x10000→0x11200→0x11000，byte1449 0→0x12→0x10，两次 EAX=0x661D98；强制 0xFE→0xFC、0x02→0x10。
- `sub_574A60`：7/7 256-word 表同 SHA 961656ea…（T[0]=0,T[1]=0xC0C1,T[255]=0x4040）；1087B 限速表→17013(0x4275)，dialog 12B→3607(0xE17)，空→64490，1B→42874。
- `sub_4C1850`：7/7 guard=0、741CC4=−1、741CCC=0、741CD4[0..32]=0xFFFFFFFF；强制 guard=1/index0→arg 0xFFFF→EAX 0xFFFFFFFF，三 dword 清零；索引 −1 回绕到 0x741CCC 并读到 0。
- `sub_4E55E0`：7/7 8526B0/8526B8/852758 首 dword=0→返 0；强制真实 dump 链 5CD090→head，[head+0x24] 0x4A4B4B4B→1，EAX=1。
- `sub_50D6B0`：oracle 42 例（7 dump×6 a1）19 全局+ret 全一致；pairfinal a1=0xBF15495A→823CA0=7,823CA4=0x18,823CA8=0x2D,5BCFE4=0x2A,5BCFE8=0x92,5BCFEC=0xB4,5BD000=0xFF15495A,5BD004=0xFF07182D；强制 gate=0→823C9C=0、ret=45。
- `sub_53CFC0`：7/7 三个模式全局=0；oracle 56 对：0xBF15495A vs 0x3F4F1BBD→1，反向→−1，相等→0，(−1,0)→1。
- partial：`sub_487D30`（7/7 无活跃链表实例（vtable 0x5B5930 引用数=0）；dump code oracle 在 scratch 构造 3 节点链表，free 序列 [p0,n0,n1,n2,header]、EAX=1，空表头仅 [header]）。

### batch BG（8 verified）
- `sub_510C90`：7/7 686370=(7C4CF4^(828FE8==1)) 且 828FE8=[0,0,1,0,0,0,0]、829058=0。
- `sub_546F20`：racer +0x434/+0x148 f32×0.03125/2.0/−2.0 及 count=3 与 oracle 位型逐位一致。
- `sub_560530`：7/7 IAT 0x58F55C=GetFileAttributesA，11 场景×7 dump 全匹配（−1→0x5690D4；attrs&1&flags&2→0x56906C(EAX=5)）。
- `_plib_free__0_0`：7/7 count=64 仅 idx0 active(byte=1)、+0x14=0，10 handle 全 0，scratch 改 +0x14=dump 0x2ECCF4 后返回 0x2ECCF4。
- `sub_41F360`：256 槽首 dword 全 0，0x41E9F0(0) 写入 0x5CD0A0[0]=0x05C35B20 后 41F360(0)=1。
- `sub_545020`：7/7 9EDAC0=8C196C=8C1988=0→返 0，scratch vtable+8 返 0x1234 并清 8C1988。
- `sub_57C980`：7/7 257 项 0x5C6884 表（[256]=0x10000），49 例 oracle 与模型逐位一致。
- `sub_47F0B0`：7/7 4742=[1×7,0×12]、471A=301..319，oracle i=0..18 后 4742 全 1、471A=301+i、ret=301+i。

### batch BH（8 verified）
- `sub_471F90`：7/7 68A4B4=0；pairfinal 68A224 23 节点链，oracle 首 pop 返回 0x52F02B8、第 22 次 0x52F48B0、尾返回 0；单尾节点返回 0/head=0。
- `sub_466090`：7/7 7C4B40=10、682520=0、5944BB=0.05 位型 0x3FA999999999999A；pairfinal v4=0x52F5120，oracle idx0..4×off0/1 f32 位型逐位等于 (float)(byte*0.05)，如 byte18→0x3F666666；idx5/无效 a1→0。
- `sub_4FBAB0`：7/7 82650C=1、826518=0、5C3AD1=0；oracle 记录调用 54a790，真执行 0x4FB960 得 v1=0、返回 0；flag=1 时第 3 次 cmp 清 0 退出返回 1。
- `sub_401770`：7/7 扫描 [a1+0x5B4]=V→[V]；pairfinal a1=0x9E1AC/V=0x19CFD0/[V]=2 oracle 返回 1，改 [V]=1/0→0；负例 a1=0x10194/V=0xB33420F/[V]=0→0，改 2→1。
- `sub_4725F0`：7/7 68A094 23 非零项、68A224 链长 23；pairfinal cache[0]=0x52EF880→0x52EFB95(+0x315)，index 0..49 oracle 全对，23..49 及 −1/50→0，cache 不变。
- `sub_56E5E0`：7/7 5C3A24→CS（如 0xB40FE0），CS 24B 均 ffffffffffffffff000000000000000000000000d0070002（LockCount=−1）；IAT 0x58F4F0/0x58F5D0；oracle 事件序 enter,enter,leave,enter,leave,leave，空表→0xFFFFFFFF，单节点回调 EAX=0x52EF880/EDX=4067→返回 1、flags=1。
- `sub_41F3C0`：7/7 9EF384=0x54B760，isndDirectCaps 缓存 0x3E0F；oracle 真执行得 sub_54909C 返回 0x13E0F，&0x20000==0→返回 0；突变 cache 0x20001/0x1FFFF/0x30000/0→ret 1/0/1/0。
- `sub_46EAF0`：7/7 741CD4[0]=0xFFFFFFFF（>>16=0xFFFF）、689DB0=0、689488[0..31]=0；oracle 0xFFFF→−1、0xFFFE→−2、0x8000→0xFFFF8000；scratch vtable+0x2C fixture index5→0x13572468、EAX=obj。

## 3. 下一批（自动继续）
1. 继续从 4033 analysis_only 按 callers ≤3 选批（余下更小函数）。
2. capture_plan 剩余：post-race results overlay（853B74/7C4BE4==2 → 511320→51EEA0→51E990）；4D8050/430450 自然态仍全 0。
3. 其它 lossy sketch（sub_51a530_select 4:3 过滤 vs live 补丁、sub_527c90_upgrade f64）；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
