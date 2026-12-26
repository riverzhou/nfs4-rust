# Round 602 交接：7 批 ×8 = 56 个 analysis_only（43 verified / 13 partial）+ 旧实现 bug 修 4 项（+3 tests）→ verified 1152 / partial 177

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `c97b7d62`。本轮 8 子代：batch AC–AI（各 8 函数）+ bugfix-old。

## 1. 计数（Round602 末）

- 起始：verified 1109 / partial 164 / analysis_only 4345 / out_of_scope 751 / untouched 0。
- **结束：verified 1152 / partial 177 / analysis_only 4289 / out_of_scope 751 / untouched 0**（总 6369）。
  - +43 verified：batch AC 5、AD 5、AE 7、AF 7、AG 6、AH 8、AI 5 = 43。
  - +13 partial：AC 3、AD 3、AE 1、AF 1、AG 2、AI 3；AH 0。
  - bugfix-old 不改计数（修的都是已 verified 函数的旧 helper；sub_4213C0 仍 analysis_only，sub_421550 仍 partial）。
- `cargo test --workspace` **6033 passed / 0 failed**（5969 + 64 new module tests；log `build/recon/agent_round602/lead/cargo_test_workspace_final.log`）。
- 新模块（crates/nfs4-engine/src/，lib.rs 各 +1 `pub mod`）：`retail_dump_align602_ac.rs`(9 tests)、`_ad.rs`(9)、`_ae.rs`+`_ae_consts.rs`(11)、`_af.rs`+`_af_consts.rs`(9)、`_ag.rs`(9)、`_ah.rs`+`_ah_consts.rs`(8)、`_ai.rs`(9)。各 `build/recon/agent_round602/*/ledger_rows.json` 已由 `build/recon/agent_round602/lead/apply_ledger_rows.py` 合入；修了 1 处 bracket-paren 误认 markdown 链接。

## 2. 旧 helper 修复（bugfix-old，commit `aa865a1e` cherry-pick `3834b4d7`；+3 tests）

- `retail_align_batch206`：`SUB_481A00_DWORD_5CEBA0` 0x005CEB94 → **0x005CEBA0**（7/7 dump 0x421420、0x42151D、0x421622、0x42167B 均 `b9 a0 eb 5c 00`）；更新 sub_4213c0 / sub_421550 测试期望。
- `retail_align_batch229::sub_567300`：lane+'A' → **lane+0x40**（0x5673D3 `add al,0x40`；lane4→'D'）；旧测试 lane=4 期望改 'D'。
- `retail_align_batch186::sub_4ef160_copy_face_arrays`：新增 `zero_off`（=a1[15]）在两次 copy 后清零 base+a1[15] 的 4*n 字节（0x4EF228 call 0x547C8C；54/54 live FCE 的 a1[15] 4n 数组全 0）；两次 copy 改为按原指令顺序各自取源。
- `retail_align_upgrade54::sub_40d910_upgrade`：table20c i32 → **f32**（bits 0x3EDC28F6..0x3F03D70A = 0.43..0.515，5 种值）；并按新参考模块改显式 f64 中间量（x87 扩展精度）→ **48/48 输出位型逐位相等**；新增 2 测试。
- 4 个模块无生产引用（grep），不改默认行为；workspace 5966 → 5969。
- ledger 草稿 5 行：sub_4213C0 analysis_only（补证据）、sub_421550 partial、sub_567300 / sub_4EF160 / sub_40D910 verified（补证据）。
- UNKNOWN：sub_4EF160 尾调 sub_4EEE40 未建模；sub_40D910 无调用后 ST0 观测、flags504&0x20 等分支未命中。

## 3. 新 verified（43）

### batch AC（5 verified / 3 partial）
- `sub_41DDA0`：6 live dump 65A9D0=1087、64F1A4 表指针、1087 个 u32 mask 六份一致（SHA256 20972493…），27 gap mask、五连窗 OR=1 共 67/1087（如 pos=184 masks=0x3F8×4+0x3E8）。
- `sub_42ED40`：7/7 5 数组=0/0/240/120/0（各6槽）；6 handle 在 6 份=−1、dialog=0；42 slot lookup 经 564F18 全 −8，54AE20 提前返 −8；校正 Hex-Rays：特例是 a1==4/5 且传 EAX=handle,EDX=5,EBX=−1。
- `sub_5388D0`：7 dump 3000B 表同 SHA256 f36e2d34…；108/150 record word@+0xC=0xFFFF 且名字首字节@+0x10=0；8ADA80=43、8ACEC4=171；record0 原 20B 与 init 模型一致；尾调 469170 返回 EAX 未观测。
- `sub_52FE80`：7 dump 字符串 %stext.%s、Data\Text\、六语言表、7C3C10=0(eng)、89A34C 非 0 且文本首 dword=0x24EC、5C399C=0xBD0C（dialog 0x13E28）；错误分支未触发。
- `sub_4C2CC0`：7 dump 同一 RNG 256B 表 SHA256 346257c5…，7 个 7C4BF0 values，7C4D04=2、68A9A8=[13,2,5,4,2]；row2 首7=1（6 live dump）、row1 5 槽计数 {2,4} 和14；模型枚举 256 start 选最小2槽→3→(4C2D50)4、sum16；校正 Hex-Rays 漏 EDX=seed offset 入参（EAX=row,EBX=a2）。
- partial：`sub_4A7A60`（7 dump u16 滑窗 active/inactive post-state 0/0 命中；仅静态分派 5B6028=0x4A7A60、5B6024=0x4A7860 验证）；`sub_401670`（7 dump 7C4CE4=7C4CF0=7C4CF8=0；48 present racers d1644=0、f1764 bits=0、1449&2=0 → limit+0、mode0 22.222401、clamp+0、无 toggle；最终 f2052 正（pairfinal racer1 bits 0x4292DAF0）被同帧后续写者覆盖）；`sub_420B90`（7/7 两 gate 7C3CF8=7C3CEC=0、字符串 status cdaudio current track(28)/stop cdaudio(12)、5ADCEC=1；5CEA70=2(dialog=1) 非3，调用者门不成立，无 MCI 返回/atoi 观测）。

### batch AD（5 verified / 3 partial）
- `sub_511DF0`：853B5C/853B64 差值 7 dump=[47,−46,−44,157,162,0,−42]；活动行数 [2,2,2,2,2,0,2]；field0/field2 全 0；阈值 a2==0x12||0x1F→160，否则 320。
- `sub_4392D0`：5E05B0=12（dialog=0）；12×8 列表：row0 [1,0x87,−1×6]，row i [i+1,i−1,−1×6]；全部成员判定重放。
- `sub_49C5F0`：dbl_597854=0x3FD0000000000000（0.25）；72B4B4 10 f32 全 0（7/7）；racer 浮点样本输出位型 [0xBFED902C,0x3EDE8AC4,0xBF4F5E14,0x3DD14000] 精确匹配。
- `sub_47C200`：byte_726D18 64B 全 0（7/7）；dump 字符串 European Tour/High Stakes Tour→1；空格/空串→0。
- `sub_534470`：dialog 8ADA8C 9×10 表 49 个非零 handle 0x1003..0x1033、8ADBFC=2325；其余 6 份全 0；清除→90 dwords 全 0、counter=0。
- partial：`sub_476460`（7C4CE0=7C4B80=1、68AB04=0；TierDef 11 条记录 id 1..11、field12 [2,3,4,1,5,4,1,5,5,1,1]；mode5 流剩 0x438=10*108 B，mode3 流 count=0、头 [7,1,0x22B0] → v4/v2 不可观测）；`sub_4E5560`（句柄 8526B0/8526B8/852758 7/7 全 0→仅 NULL 早退返 0）；`sub_4E5880`（3 活容器×7 dump：field7=0、head=0、field1=0x53BE20、len=0x78、lock 非 0；根 8526B0/B8/758 全 0→门控早退 0）。

### batch AE（7 verified / 1 partial）
- `sub_488B40`：7 dump 0x005B7A18 下 3 个 92B 样式行完全相同：row[1]=[12,0,0]、row[19]=[0,4,4]；8ACEC8 entry12 i16=16、dword=0x00010010，entry0=(0,0) → style0→16、style1/2→4；7273A8=0（无 FileList 对象）；−1/负 id 分支仅合成。
- `sub_47FFE0`：7 dump 5B7618=1（kind1→47FCA0→47FC70）；726D10=726D0C=0、726CF0=5；ch=0..255 × kind 0..5 全量断言 256 位掩码；字符串 uda1/dda1/…/bdn1。
- `sub_487880`：727524=20、7C3D20=17；0x72876C 276B 相同 SHA256 bb807def…、FNV 0xE8A3F53FF8E81809，前 5 dword [0x12,0xF00,0x870,0x20,1] 与 slot0 不同 → 取 slot17。
- `sub_56EE10`：5C7158=0x1000、5C474C=0x80（32×128=4096→4096）、5C6240=0x40（64<<5=2048→4096）、5C6244 页对齐；5C4750 池头页内 32 对齐；覆盖 sar/idiv 边界（size=0x80000000→0x80001000）。
- `sub_49A680`：72B3E8−72B3E4=10112、72B3EC−72B3E4=4，72B3E4=[0x52FC0C0,0x296C0C0,…] 恰为 a1=0,a2%3=0 调用后态；立即数 0x25504/0x1F6C/0x2780；**旧 ledger 203260 笔误 → 203268**。
- `sub_568AE0`：7 dump 95B 相同；dump 字节确认 not ecx（F7 D1）、not ebx（F7 D3）、lea esi,[ecx+1]；4 个调用点 0x568788/0x56882B/0x568874/0x5688D4；12 组边界位型与 u64::wrapping_neg 恒等。
- `sub_5454C0`：7 dump 堆共 19 free block：word=0x4246、byte+3=0x40、size=*(block+8)−block−16，自由链按地址排序且双向一致；pairfinal 中点分支 2 forward/1 backward；6 份 n=3 dump 18 次移除再插入重放 succ/next/prev/size 完全恢复；dialog 单节点验证后态。
- partial：`sub_489580`（7273A8=0，活动 widget 数 [13,13,13,13,13,15,13] 且无 FileList，缺真实 a1/a2/a3；用 dump 28 widget 的 +96/+98/+100/+102 验证 48A830 clamp（[0,0,26343,113]→26344、[0,0,72,0]→73）；边界/两 clamp 分支/i16 截断合成）。

### batch AF（7 verified / 1 partial）
- `sub_511D90`：853B5C/853B64=559/512、466/512、468/512、669/512、674/512、0/0、470/512；16 槽×36 dword 扫描；谓词 3 true 4 false；pairfinal_state tick=559/512 吻合；state1435 452/512→false。
- `sub_4C18C0`：661A70=[1,1,1,1,1,0,1]、7C4D24=0；六份取 +0x43c、dialog 取 +0x19c；0x598C68 bits 0x400F5C29=2.24f；56 f32 输入 abs(v)*2.24 位型逐位一致（f43c=0x3E2128D2→out 0x3EB47FA4）。
- `sub_419880`：dbl_591ED8 bits 0x3FECCCCCCCCCCCCD=0.9；56 Racer word+0x1a4 全 0；f32+0x80 如 pairfinal r0=0x3F7FFAB4、gstatecheck r0=0x3F800000、dialog=0；48 fired/dialog 8 false；gstatecheck·gstatecheck2·pause racer0 观测 +0x451=0xFF、+0x5d8=0。
- `sub_4B9170`：729284=[1,1,1,1,1,0,1]；按 *(u32*)(obj+0x44)==0x4BC880 扫到 41 widget（六份）/24（dialog）；word+0x5e 直方图 [11,2,16,10,0,2]/[8,2,8,5,0,1]；+0x8c=+0x94=0；三支结果 12/29/8 逐对象成立。
- `sub_4EDBF0`：823C8C=0x4690D0 7/7（44B thunk）；9E8008=vulkana base+_THRASH_talloc@20 RVA（0x71A60/0x721D0/0x717D0）；about 描述符 sig=0x44334438,size=208,ver=115，fmt[3]=[7]=1 → 4EDBA0()=3；7/7 走 (a1,a2,3,0,0)。
- `sub_505400`：key 7C4B80=1；5B0734[0]=40；0x67966C 172B Trophy 镜像 7/7 同 SHA（record0 dword0=5、record1..3=0）；从 index1 扫 key=1 无匹配 → "---" len3；record1 命中 key=0 → "$0" len2；byte_68BFA0 空。
- `sub_490290`：byte_726C10=0、菜单 word+0x1a=100→491030=−1、490430=false；调用索引 100(dialog 141) 字符串指针 0；729450=0、72944C 无一==9E6D54+100；dialog help 字符串 0x032153CA 首字节 0x43→expiry=2428、AL=0x7C。
- partial：`sub_401B30`（7/7 56 Racer +0x6c8 全 0；0x87F364 起 8×20 dword 全 0；661D08 六份 0x661D98、dialog 0→仅早退 return 0）。

### batch AG（6 verified / 2 partial）
- `sub_56E2E0` / `sub_56E200`：每 dump 8 个（dialog 7）28B list root，+16 callback=0x56DDA0（1B c3）；count=40 链 head→tail 40 步、步长 −0x28（pairfinal 0x052EE0CC head 0x052EE754 tail 0x052EE13C）；56E200 返回 head 或空表 −1；index 0/1=head，k→第 k 节点；0x9EDB1C count=85 但链长仅 2..5（已注明）。
- `sub_548230`：guard u8=1 7/7；9EF3A0=0x54A8AC；9F0038 占用 8 槽（dialog 1），下一空槽 8（dialog 1）；64/64 槽 [3i]==[3i+1] 且第三 dword=0。
- `sub_49F1A0`：7/7 字节 49F1B2=6a00、49F1B4=6800040000、49F1E3=ec5dc2（ret 0x18）→ (a1..a10,1024,0)；729450=0 故 490100 无现场调用。
- `sub_42E1A0`：**纠正旧 ledger**：不是尾调 sub_42E1F0(64)；反汇编 edx=(eax_arg==0?6:7)，ecx=((7C3D00<<7)−7C3D00)>>7（100→99，97→96），eax=5CF0B0，ebx=0，push 0x40，call 42E1F0；7/7 7C3D00=100(dialog/pause 97)、5CF0B0=2(dialog −1)、5AEBF4=1。
- `sub_54B630`：**纠正旧 ledger**：循环 32 次 sub_568580(eax=record dword0, edx=a1, bl=byte[record+53+a1])，不是 (i+1,a1)；0x568570=31c0c3 恒 0；32 条记录 byte+53 全 0x7F（dialog 17 条 0x7F），byte+54/55 全 0；9F0338 槽0=[0x0D,0x40,0xFFFFFFFF,0xFFFFFFFF]。
- partial：`sub_41AB40`（7/7 dump 两条守卫条件全假，E80/E88=0，−4 分支未观测）；`sub_54DC20`（7/7 hWnd!=0；调用点 0x8200/0x466 走 PostMessageA，但 Win32 API 实际返回值/hWnd==0/a3!=0 现场未观测）。

### batch AH（8 verified）
- `sub_49DDA0`：7/7 853A08 宽度 [3840×6,640]；width*a1/640：3840→a1=100 得 600，640→100。
- `sub_49DDF0`：7/7 853A0C 高度 [1920×4,2160×2,480]；1920→400，2160→450，480→100；101×2160/480=454.5→454。
- `sub_471F20`：7/7 从 68A224 沿 next 链走 23 节点到 0；68A090=23；68A094[0..22] 逐项等于链表节点、[23..49]=0；+796 索引序列、+16 名字 7 份相同。
- `sub_5499C0`：7/7 byte_9EF370=1、5CEB90=0、9E6FC4 仅 [0] 非零；entry+0x44 电平 [78,78,78,78,78,75,0]；entry+8 handle [0x4E7,0x4E7,0x508,0x4E7,0x4E7,0x41,0x5AD] 且 handle&0x1F 命中 dword_9EF3B8 活跃项。
- `sub_4892C0`：7/7 7C3C10=0 → "$%0.0f"；8 个货币常量 7/7 相同（1.75/5.68/9.2/1852.0/7.5/1e−6/1e6/119.3，位型逐项断言）。
- `sub_555810`：7/7 代码 66B 同哈希；用 pairfinal 0x597A2D 24B（double 1.75/5.68/9.2）验证正向/重叠反向/前缀 3 字节/count=0/3/边界 memmove 分支。
- `sub_444880`：7/7 racer 数 [8,8,8,8,8,0,8]；48/48 racer +0x558 40B、+0xa74 80B 全零；48/48 FCE a1[3]=n>0，偏移 5↔11、6↔12 的 12*n 字节逐字节相等，a1[16] 起 n 个 dword bit0 置位数=0。
- `sub_54909C`：7/7 9EF384=0x54B760、hModule!=0、9E6D78=hModule+0x1670（eacsnd _iSNDdirectcaps@4 RVA）、hWnd 非 0；DLL [base+0xA938]=15887=0x3E0F → 返回 0x3E0F|0x10000=0x13E0F。

### batch AI（5 verified / 3 partial）
- `sub_401630`：7/7 7C4CF8=0；48/48 racer +0x66C=0、+0x6E4 bits=0 → 返回 0.0；代码 imm 0x41D6930C=26.8218f。
- `sub_4C61F0`：6 race dump 重放 4C3080 weighted picks（dump byte_5B9AC8 表 + 7C4BF0 matches record+0x6C 42/42）。
- `sub_4385D0`：6/7 dump 0x64F2C0 = "Data\Tracks\Hills\spdFA.bin" 27B；dialog empty；19 track/15 root 表。
- `sub_4DE8F0`：7/7 x10 entries => [1,1,1,0x7]。
- `sub_41E6B0`：48/48 racer windows masks 仅 0x7C0/0x7F0 contiguous，5CD09C byte1 bit2 hits 0 → 1。
- partial：`sub_452880`（7/7 676170..67618C 全 0，reset 的六个 0xFFFFFFFF 从未出现）；`sub_401C90`（48/48 +1460!=0 但 +1456=+1452=+1744=0；case7 会 deref 0x1F8，无 post-call state）；`sub_557120`（7/7 823E00=0；9EC33C 24 dwords 全 0 → never called）。

## 4. 下一批（自动继续）
1. 继续从 4289 analysis_only 按 callers ≤4 选批。
2. capture_plan 剩余：post-race results overlay（853B74/7C4BE4==2）；4D8050/430450 的 810A7C/810ABC/5CBD4C 自然态仍全 0（R593-E 负结果，partial 维持）。
3. 其它 lossy sketch；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
