# Round 605 交接：8 批 ×8 = 64 个 analysis_only（53 verified / 11 partial）→ verified 1283 / partial 238

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `2b04079e`。本轮 8 子代：batch AS–AZ（各 8 函数，共 64 个）。

## 1. 计数（Round605 末）

- 起始：verified 1230 / partial 227 / analysis_only 4161 / out_of_scope 751 / untouched 0。
- **结束：verified 1283 / partial 238 / analysis_only 4097 / out_of_scope 751 / untouched 0**（总 6369）。
  - +53 verified：AS 5、AT 6、AU 7、AV 6、AW 7、AX 8、AY 6、AZ 8 = 53。
  - +11 partial：AS 3、AT 2、AU 1、AV 2、AW 1、AX 0、AY 2、AZ 0 = 11。
- `cargo test --workspace` **6262 passed / 0 failed**（6187 + 75 new module tests；log `build/recon/agent_round605/lead/cargo_test_workspace_final.log`）。
- 新模块（crates/nfs4-engine/src/，lib.rs 各 +1 `pub mod`）：`retail_dump_align605_as.rs`(10 tests)、`_at.rs`(10)、`_au.rs`(9)、`_av.rs`(9)、`_aw.rs`(9)、`_ax.rs`(10)、`_ay.rs`(9)、`_az.rs`(9)。各 `build/recon/agent_round605/*/ledger_rows.json` 已由 `build/recon/agent_round605/lead/apply_ledger_rows.py` 合入；修了 4 处 bracket-paren 误认 markdown 链接。

## 2. 新 verified（53）

### batch AS（5 verified / 3 partial）
- `sub_5569C0`：7/7 dump 5C73AC/5C5674 两个 64 项表逐位复现 9EA9E8[64]；反推 a3=[3,3,6,5,5,6,5]；oracle 写 9EC2F4=32、9EC2EC=(word<<16)|word，返回 out[63]。
- `sub_4EBB60`：dialog state+0x2C=0x5B8008，6 条 stride28 记录→回调 0x48F870(eax=0x690D84)、0x48F8A0(eax=0x690E9C)，返回 0x5B8094；其余 6 份 field44=0；off_5BEB50 4 张静态表 18 条 oracle 5 次回调吻合。
- `sub_4FADB0`：7/7 826090[0..6]=0、8260A8[0..6]=0、8260C0 前 32B=0；off_5BD1C8 六名字 NPSDLL/LoginClient/AnalyzeAPI/NPSClientDLL/NPSPush/mrbupd；oracle 覆盖 load0..3、递归 4→5、refcount 2、faa 失败、index5 失败。
- `sub_471BF0`：7/7 hFindFile(68A36C)=0、attr=0x2010×5/0x10×2、cFileName="PP91"、"."/".."；oracle 观测态返 0 且 0 次 FindNextFileA；hook 后第 4 次命中返 0x68A258，耗尽 FindClose=1 且 hFindFile 写 0。
- `sub_491A00`：7/7 start=[0,0,0,0,0,41,0]、end=[13,13,13,13,13,67,13]；oracle race 13 次/dialog 24 次回调，EAX=row ptr（首 race 0x68DB34、末 0x68E854；dialog 首 0x690924、末 0x692364），byte_729454→0，返回 EAX=[0xC7×5,0x29,0xC7]。
- partial：`sub_5575B0`（7/7 5C5798=0、826524=0、9E6CA4 线程号=[18940,15452,18712,10408,15120,26844,29236]；oracle a1=0/9ED650 返 0、5467E0(0)=1→54A790 一次；非空 a1 的虚表 poll/递减/56F900 未触发）；`sub_54FE30`（7/7 &9ED650: d0=0,d274..277=0,d5=640,d6=480；oracle 返 1、56AB20/551040 调用 0 次；非零释放分支未触发）；`sub_4F13E0`（7/7 829020+0x11C count=0、g_86FA88=0、car0+0x2580=0；oracle 空循环返回 0x477FFF00=65535.0f；count>0 的 4F0E00 路径未触发）。

### batch AT（6 verified / 2 partial）
- `sub_472110`：7/7 68A224 23 节点车名表；三个调用者过滤（6/1/7 个）逐节点 oracle 插入严格升序，C 组 Knockout 插到表头，空表 head=tail=new。
- `sub_43E1D0`：6 race dump 链 660E80[0]=0x65E230→+4=0x661D98→+0xF8=1065，7 条记录 lo/hi 无命中→oracle EAX=−1；dialog 660FB8=0；合成边界 28 点通过。
- `sub_5348B0`：dialog dump 729290 注册表 324 项；oracle 54CF60 查 gl14=0x3690298(fmt 0x7d,64x64) 等；执行 5348B0(0x11CB,gl14,7,64)：alloc size=16404、name=0x5A964C、heap=0x10、v12=[0,1,0,0]、tupdate(0x11CB,buf+0x10,0)、free(buf)、EAX=1；logo a1=4,a3=4,a4=256→size=262164；9E8004 在 vulkana.dll RVA 0x72320==_THRASH_tupdate@12。
- `sub_545560`：419 真实堆块字段 oracle 复现 16B 头逐字节相同、EAX=16+size；heap align=8/gap=0、next=align8(addr+16+size) 61/61（dialog 53/53）；合成 flags 0x100/0x200/0x800 分支通过。
- `sub_566DA0`：7/7 5C6240=64、5C6244 页对齐池（仅 slot0 in-use=1）、CS dwords 一致、5C7158=4096；oracle 旧池 cleanup 1 次、alloc 2048→4096、memset(pool,4096)+(0xA112B0,128)、5C6240=64；a1=5→count=5/size=160。
- `sub_442EF0`：7/7 661A0C=0,7C4B40=10,7C4B94=0,661A14 28B 全 0；68A094[0..23)=23 节点地址；a1=0..22 oracle EAX 全 0，中间值 sub_472920(a1)=cache[a1]+796（pairfinal a1=0→0x52EFB9C）；合成门分支调 53D630 返回 28。
- partial：`sub_56E540`（7/7 &unk_9EDAF8: flags=2、表头=0、CS 非 0；oracle EAX=0xffffffff、flags 仍 2、回调 0 次；非空链表仅合成）；`sub_52ACF0`（7/7 十个 232B 电影槽首 dword 全 0→oracle 返回槽地址、2320B 不变、无子调用；激活槽未在 dump 出现）。

### batch AU（7 verified / 1 partial）
- `sub_4E9D20`：7/7 dump 代码同 SHA-256 1ac60c…；48 racer heading 对（+0xD4/+0x208）经 dump 代码 oracle：pairfinal 358/358→0、359/336→23、359/363→−4、358/−512→−154，Rust 模型全一致。
- `sub_553600`：7/7 5C4460=400，5C4464→400 dword 序列 0..399；len101→need404→resize 800、cap 800；len201→804、cap 804；栈大小 len×128，stackavail=256 时 len12 栈分支不取。
- `sub_54DD30`：cap=32；read [18,18,18,18,18,8,23]、write [19,18,18,19,19,8,23]；read 槽字 [0x88000000,0xD0000,0xD0000,0x770000,0x771100,0xD1C00,0x1B0100]；oracle push 后 read/write 7/7 对齐，满缓冲 patch 7/7。
- `sub_489460`：13 行 280B 68DB34[70*i]；race +0x88=[0,22,…]、dialog [22,22,22,0,22,…,0]；oracle 复制 pairfinal row5 后 +0x88 22→23，4897B0(rec,22,30)、4898D0(rec,22,1)。
- `sub_4EA890`：7/7 826518=0、826566=0x10000（高字1）→0；patch 后 10 场景：words[0]=1+flag[0]=1→1，flag=0→0，countHi=3+words=[1,2]→1 等。
- `sub_504530`：6 语言 caption '#' 位置 [8,8,14,12,11,8]，59C769="%d"；42 例 oracle 输出 Warning #5/Warnung #5/…/Varning #5，MessageBoxA type=0x31、hwnd=0、EIP 停 55989D。
- `sub_5686B0`：7/7 代码 hash 一致；9 组操作数 oracle：358²→(128164,0)、0x12345678*0x9ABCDEF0→(0x242D2080,0x0B00EA4E)、0xFFFFFFFF²→(1,0xFFFFFFFE) 等，全与 u64 乘法一致。
- partial：`sub_4E58F0`（21/21 观测 list header 均 count=0、dirty=1、head=tail=0；无 dump 非空链表节点；oracle scratch 构造 middle/head/tail/single 4 例与 Rust unlink 一致）。

### batch AV（6 verified / 2 partial）
- `sub_43A8A0`：6 race dump 的 0x661D98+0x34 9 个 f32 位型与 pairfinal_state.json camera_pose right/up/forward 全等；oracle 输出=索引 0,1,2,6,7,8 异或 0x80000000、3,4,5 原样。
- `sub_47F1C0`：0x5B482C 99 项 + 终止项 0x5B4FE8 指针=0；10 项非 0；99/99 name oracle 返回表项+0xC，miss/NULL→0，ECX 不影响。
- `sub_476DD0`：7/7 68A094[0..23] 23 记录三字段 +896/+796/+800 相同；23×12=276 oracle 与公式 276/276 相等。
- `sub_477590`：7/7 7C4BEC=0、68C340=0，7C4724[0..19] low bytes [1,1,1,1,2,2,2,2,2,4,2,2,2,4,4,4,4,4,4] 全非 0，7C4770[0..38] 全非 0→oracle 7/7 返回 1。
- `__InitAccessH__0`：7/7 5C6CE4=11、5C6CE0 表槽 0..9 非 0、槽 10=0（pairfinal [0x3B8..0x3E0,0]）；oracle 7/7 返回 10 并写槽 10=0xDEADBEEF；append/realloc 分支仅合成。
- `sub_44E0D0`：6 race dump×8 racer=48 条：65A9D0=1087、7C4CF0=0；44/48 +0x200=1→+0xF4=0；inputlive/inputlive2 4 条 +0x200=0 的 +0xF8=0/3/1/4、+0x1FC=0→oracle 与 dump 值一致；48/48 post==pre。
- partial：`sub_52D8C0`（7/7 live STRM：*slot=base、*base=0x4D525453、+0x28 state=2、+0x160=0xFFFFFFFF；oracle 调 52DFB0(slot)→555510(field1)→5601C0(0xFFFFFFFF,100) 后 *base=0；state==1 drain 循环未进入）；`sub_576DA0`（7/7 代码字节 C6 41 0C FE/BB 06 00 00 00/83 F8 06/83 3C 24 7F；7/7 9EC374=9EC358=9EC370=0、5C7A10=1→无存活 voice；scratch voice oracle 消息 [254,0,value,42,hi,lo]）。

### batch AW（7 verified / 1 partial）
- `sub_525B60`：7/7 853B64=[512×5,0,512]、853B5C=[559,466,468,669,674,0,470]→gate 4/7，7C4BEC=0、87EE6C 全 0，oracle 记录 [label,127,64,0,5CF110,label,4,0xDEADBEEF] 且 87EE6C[label]=4。
- `sub_55FE80`：7/7 5C3998=0、0x5AA9B8='inversetbl'/0x5AA9C4='inversetmp'，alloc(0x5AA9B8,0x8000,0)/(0x5AA9C4,0x20000,0)、build=[256,0x1001B000,0x10031000,5,0x10021000]、ret=0x10021000。
- `sub_4E99D0`：7×9 dump f32 输入 +15 额外 oracle 输入逐位一致（0x44B4DA6E→0x3F537000，±canonical NaN→0）。
- `sub_505530`：7/7 8288C8=0、表 [5BE958,5BE9C8,5BEA70,5BEAE0]、oracle 调用 1,2,3(flag0) 后 0(flag1)、+44=5BE958。
- `sub_480060`：7/7 726E18=0、5B7618=1→guard 0，'inversetbl' 模式 0..5 返回 [0x50,0x51,1,0x53,0x54,0]。
- `sub_4EEC50`：pairfinal 5 个 TGA 头 256×256、desc [0x28,8,8,8,8]，a1[0]=a1[1]=256，4EE620 栈 [256,256,v25,v26,0,0,0,0]。
- `sub_568EC4`：7 份 dump 256/1/257 u16 + TGA 257 word 全部逐位匹配（首 word 0xE958→0xE15A、TGA 0x2727/0xE027→0x1F29/0x9C38，返回 src+512/+2/+514）。
- partial：`sub_56E180`（7/7 9EC33C 16 dword 全 0（CS/head/cmp=0），dump 状态 oracle ret=−1 且 CS 参数 0；构造链表 oracle 权重 1/128/559、limit=128、probe=466，ret=[−1,−1,0,1,2,−1,−1,2,−1]，cmp 次数=[1,0,1,2,3,4,2,0,0]）。

### batch AX（8 verified）
- `sub_4F2F10`：7/7 dword_824444=0、8244D4=0；dump 状态 oracle 捕获 32B 记录 English+4×0+20B payload@+11；stub probe [1,1,0]→3 次；端到端队列 oracle count 2→1、head=tail、free×2、memcpy 32B。**注：队列全局在 7/7 dump 都 0，端到端 oracle 用合成队列上下文 + dump 代码/文本**（caveat 已记）。
- `sub_552B20`：dialog 对象 0x686E4B8/0x686BBB0，+0x54=0x686E490/0x686BB88，dims 128×149/128×151，+0xBC=0；vt0/vt1 参数、懒创建返回值、vt0=0 早退均 oracle 验证。
- `sub_43E2A0`：0..65535 穷举 dump 代码：返 0 共 137、返 1 共 65399，结果 SHA-256 8fa4cde5…；dump 表词 0x07F0×31、0x03C0×33 全部→0。
- `sub_56DD30`：接受 14 个 b0 形式（b0&0xFE∈7 个偶标签），b1∈{FB,32}；10 FB 12 34 56→0x123456；6/7 dump 天空头 10 FB 0E C4 A0…→0x0EC4A0=967840，dialog 无。
- `sub_56E4D0`：7/7 存活 40 节点降序链；keyfn=0x56DDA0（nullsub→node 指针）、count=0x28、flags=3；head 查询→head、count 40→39、head→链第二节点；第二/尾/0xDEADBEEF/0→0。
- `sub_491990`：7/7 word26=100、grid flag=0x40、idx 7000（dialog 9870）、b729454=0、b726C10=0；base oracle→0xFFFFFFFF；b726C10=1→100；b729454=1→100；word26=99+flag 0x20→99。
- `sub_526160`：语言表 English/German/French/Spanish、曲号表 [1,0,4,5,2,3]、根 Data\Showcase\、格式串；4×6=24 oracle 路径全等，首 Data\Showcase\Audio\English\Track01、尾 …Spanish\Track03；loader!=0→87F340=1。
- `sub_5761E0`：7/7 5C79B0=0、A11EB0[16] 全 0→返 0；注入 [1]+0x234=100→412、256→256、499→13、0→512、idx17→0。

### batch AY（6 verified / 2 partial）
- `sub_453790`：7/7 5B0734=[40,168,12,8880,172,108,336]；7 FILE* 槽非零；oracle 7×7 slot×6 索引=294 次全 ret=1，**fseek 实参 (eax=handle, edx=stride*index, ebx=0)**、ecx 未读且返回恒 1；置零槽后 ret=0/0 次 fseek；450220 fake handle 透传。
- `sub_53DCD0`：7/7 8AF960 目标 1800B 全 0，8B0068/8B0770 两源各 1800B 相等（322 非零，FNV64 0xB6950AABCB7C5233）；oracle 两源拷贝后目标与源逐字节相等，ret=49。
- `sub_56E030`：9E9510 对象 +0x1C 列表 count=40，oracle 连续 40 次从 tail→head 弹出全部真实节点，count 39→0、head=tail=0、next=0、flags=3、第41次 ret=0；82 次临界区参数=list.cs；+0x54/+0x70 空表 ret=0 且 flags|=1。
- `sub_43ECA0`：6×24=144 有效对象 oracle 调用 ret=a1/+84=0/copy 不变；18 次以 dump racer1/2/3 位置为 a2、阈值 6.0 的远点 ratio 逐位相等（pairfinal 0x402FA68C/0x409B875A/0x40E7ADA0 等）；阈值 0/−0.0/NaN→0；**sub_4E9830 第一参是 *(a1+8)+8 不是 a3**。
- `sub_4CD600`：7×169=1183 格 oracle 与 Rust 公式逐位相等；常量 0.25、0.0003333333333333333、6.283184714、100.0/100.0；dialog 169 格全 0；**实际是 cos(v3*dbl_5A9E70)*100+100（反编译丢了 fcos 返回值）**。
- `sub_534510`：8ADA88=[0,0,0,0,0,1,1]；5 个 gate=0 dump 的 oracle 调用序列 [534470,fnptr(2),fnptr(1),fnptr(0)] 等、ret=0xA0000000、gate→1；pairfinal edx=1 路径含两次 5344E0；**push arg; call [0x9E7FDC] 的 stdcall 间接调用**；9E7FDC 三个目标在 vulkana.dll 且 ret 4。
- partial：`sub_526660`（6/7 dump 5CF0AC!=0→oracle 依次 54A8AC(1)、545B30(旧5CF0AC)、ret=0、事后 ac=0；但 87F340=0 7/7，第二支仅 emulator 改门控后 oracle）；`sub_4B9110`（word_5B9460=[5,5,7,5,5,5,24,13,…]，dword trick 逐项一致；335 widget 矩形全 0→oracle 全 ret=0xFFFFFFFF、4B9060 调用次数=count(5/7)；命中分支仅 emulator patch 矩形）。

### batch AZ（8 verified）
- `sub_54CDF0`：7/7 5C448C=16、5C44C4=0x17810、区域 dword 全 0→TGA size 18；oracle 调用序 [54cbf0,545c20,54cc50,568ff0,54ca30,551720,569020,545c40]；112B 保存块逐字节等于 dump 5C4470+5C44A8；18B 头=000002000000000000000000000000001020；545c20 返 0 时只调前两项并返回 0。
- `sub_56B800`：pairfinal 调色板 256 dword：[8]=0xff000000→1、[9]=0xff242424→8484、out[0..9]=[0,0,0,1,1,1,1,1,1]；256 输出 FNV64=0x45e9b4d9ef6a5915，ret=0xffff；dialog FNV64=0x6cd136ee662f41fd。
- `sub_539950`：pairfinal/inputlive/inputlive2 的 (a1=0,a2=2)@0x8AE3EC、(0,3)@0x8AE420 的 +48=1；oracle 清 (0,2) 的 +44/+48 为 0、前 11 dword 不变、邻居仍=1；a1=0xF2,a2=1 返回 0x8AE558（&0xF 掩码）。
- `sub_4720B0`：7/7 68A224 各为 23 节点链；pairfinal 0x52EF880→0x52F02B8→0x52EF000→…→0x52F48B0→0；oracle 删 head/second/last/absent 结果全对。
- `sub_55C450`：7/7 9ED658=0、5C3908=1、9ED664=640、9ED668=480、9EDAB1=1、5C3934=1（dialog=5）；oracle 接受场景 msg EAX=0x465、count=0 时 index=3/−5 均传 0xffffffff；msg 返回 0→sync=1→ret=1，返回 1→sync=0→ret=0；count=3 边界 idx2 保持 2 / idx3→−1；真实 55BCF0 oracle state 1→7。
- `sub_5880D0`：7/7 5C8F90=[0,1,3,7,15,31,63,127,255]；用 dump 5C44A8 56B 字节流 + 62 个宽度（440 bit）oracle 逐项等于模型；pairfinal 输出 FNV64=0x13152929d168e1e6，dialog=0x88cfdd40ab89c19e；末态 cursor=基址+56、buf=0、bits=8；宽度 1..8 输出=[0,2,0,9,19,18,58,5]。
- `sub_4EDB40`：pairfinal 8 racer FCE 名表 count@+0x58=15（racer5=16），槽基址+0xA28、步长 64；racer0 ":LICENSE"→12、":LICMED"→14、":LICLOW"→13、":LICENSE EURO"→12、":LICENSE_EURO"→−1、"YN5"→2；8 表×10 needle oracle 全匹配；count=12/13 边界正确。
- `sub_488A90`：dialog 列表 0x6D70CC：row0 子链 0x67E4EC0→0x67E4EA0→0x67E4E80→0x67E4E60→0，row1 0x67E4E20→0x67E4E00→0x67E4DE0→0x67E4DC0→0；oracle index 0..4 返回对应节点，−1/5 与 first_child=0→0。

## 3. 下一批（自动继续）
1. 继续从 4097 analysis_only 按 callers ≤3 选批。
2. capture_plan 剩余：post-race results overlay（853B74/7C4BE4==2 → 511320→51EEA0→51E990）；4D8050/430450 自然态仍全 0。
3. 其它 lossy sketch（sub_51a530_select 4:3 过滤 vs live 补丁、sub_527c90_upgrade f64）；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
