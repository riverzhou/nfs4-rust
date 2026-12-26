# Round 598 交接：7 批 ×8 = 56 个 analysis_only（43 verified / 13 partial）+ R593-B 捕获数据对齐 sub_509BE0 near（partial→verified）→ verified 1004 / partial 101

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `8fc19500`。本轮 8 子代：batch A–G（各 8 函数）+ near509be0-align（用 Round596 R593-B 捕获数据）。

## 1. 计数（Round598 末）

- 起始：verified 961 / partial 88 / analysis_only 4569 / out_of_scope 751 / untouched 0。
- **结束：verified 1004 / partial 101 / analysis_only 4513 / out_of_scope 751 / untouched 0**（总 6369）。
  - +43 verified：batch A 5、B 5、C 8、D 6、E 7、F 7、G 4 = 42 + near 对齐的 sub_509BE0（partial→verified）= 1。
  - +14 新 partial（A 3、B 3、D 2、E 1、F 1、G 4）；509BE0 partial→verified 抵消 1 → 净 +13。
- `cargo test --workspace` **5746 passed / 0 failed**（5666 + 80 new module tests；log `build/recon/agent_round598/lead/cargo_test_workspace_final.log`）。
- 新模块（crates/nfs4-engine/src/，lib.rs 各 +1 `pub mod`）：`retail_dump_align598_a.rs`(10 tests)、`_b.rs`(8)、`_c.rs`(8)、`_d.rs`(9)、`_e.rs`(9)、`_f.rs`(10)、`_g.rs`(19)、`_near.rs`(7)。各 `build/recon/agent_round598/*/ledger_rows.json` 已由 `build/recon/agent_round598/lead/apply_ledger_rows.py` 合入；修了 9 处 bracket-paren 误认 markdown 链接（ledger 1165/4183/4481/5037/5607 + HANDOFF_ROUND597 line 21）。

## 2. 新 verified（43）

### batch A（5 verified / 3 partial）
- `sub_4E7B80`：6/7 81DD14=1；5BCF30 quad 与 a1>=93→101→v16=1.01 模型逐位一致：x 0x44D059A6/0x4567E3B6、y 0x44F5D000/0x44F93000、色 0xFF95FFC5、flags 0；821560=0x7F、821564=0x37F；dialog guard=0。
- `sub_41CA10`：7/7 87EE74=0、591F98=1/6 bits 0x3FC5555555555555、7C4CF0=0；7×8 racer 保持 +0xF8 road_node；65A9D0=1087（dialog 0）。
- `sub_52C4F0`：7/7 7C4BF4=0→mode0 返回 1、7C4BEC=0；5B9E18[0]=5、5BA02C[0]=7、7C4CE4=0；741404[0]=0 使强制 mode1/2 被 gate 清零。
- `sub_450D70`：7/7 arity [1,2,2,2,2,1,1,40]；class6 记录 [3,0]..[11,0] 扫描从 i=1 起，query4→slot1；class5 ids 2..11；class2 [1,1,0x19FBF4]→append slot1；7C4B80=67BE74[0]=1。
- `sub_4AA380`：7/7 7419E4=2；6/7 far/near >>16=90/90→far<130→1；dialog 735/335→a1=255→101；全部 raw word 断言。
- partial：`sub_4860C0`（7273A0=0、7273A8=0；dump 验证 %sSaves\%s.、rp4/trn/kot/gst、SaveData\、<Last Replay>、跳表 4860B0；UI 路径未执行）；`sub_486910`（模式/回调/字符串指针全 0，5B7640="name"≠7C4B30="River"；dump 消息表 0x248/249/24B/24A=Save knockout/tournament/replay/ghost as、0x32E=Ok、0x2FD=Cancel）；`sub_413420`（5AEBF4=1、5CCB94=0 空表、5CF1DC=−1、5ACE24=2；字面量 0x5919D0 与 airadio.c 路径验证，无实测表项）。

### batch B（5 verified / 3 partial）
- `sub_4FB9C0`：7/7 5BD250=0、5C5790=0x190(400)（reset 立即数 0xC80=3200）、8264C0/EC/FC 共 22+8+8 个 u16 全 0、相邻 82650C=1、8×panel 行=4FB960/4FB8E0/4FB880；**u16 当 dword 误读已修正为字节宽度**。
- `sub_547270`：6/7 dumps 0.77/0.15→sun bits BF15495A/3F4F1BBD/3D96DFA9（x bits 等、y≤1 ulp、z≤16 ulp）。
- `sub_567900`：7/7 5C6240=64，唯一 active slot0 dword0=0x0401、map_handle=−1、fd 0xDC4..0xE68、A112B0[4] 非空。
- `sub_52FB30`：6 个非 dialog 对象 +196/+200=40900000×5/402CCCC0，=round(flt_898B28*65536)*flt_5AA248 逐位相符。
- `sub_5799D0`：7 份 dump 内存 token 流重建 9E6DC0 表项命中 [11,13,11,11,11,4,13]；pairfinal 0x634EC02 37B→row5 22050/16/1/0/2/21856；dialog 0x6871790 23B→row2 44100/16/1/0/0/9562。
- partial：`sub_4E9740`（常量/输入 dump 有、实时混色输出槽全 0）；`sub_520E40`（常量/limit 有、v9/a4/a5 栈参数未入 dump）；`sub_4E52A0`（三个 live 队列均 count=0/head=0，仅 null/空表路径被观测）。

### batch C（8 verified）
- `sub_4E4DC0`：8AF090/8AF1B0 两个 48B 块 12 dword = 28B caller 模板 [0x53BEA0,0x53BE20,0x53BFA0,0,0x78,0,1]/[0x53C630,0x53BE20,0x53C6A0,0,0x78,0,1]+[0,CS,1,0,0]，CS 逐 dump 不同且非零；另 6 caller 全局 0；59A02B 空串；a3@ecx 实际未读（ebx=0x10 selector）。
- `sub_4536F0`：off_5B076C 7 slot=[0x679650,0x679654,0x67965C,0x679660,0x679658,0x679664,0x679668]，*slot FILE*=[0x5C45BE,0x5C45D8,0x5C45F2,0x5C460C,0x5C4626,0x5C45A4,0x5C458A] 七份全非零；5B0734=[0x28,0xA8,0xC,0x22B0,0xAC,0x6C,0x150] 与实际文件大小整除；67BE70[43i] 60 key 全 0xFFFFFFFF、7C4B80=67BE74=1 → cache 永不命中。
- `sub_429350`：5CEF24 12 f32=[origin,right,up,forward]，words[3..6]/[9..12]==pairfinal_state.json camera right/forward 位型；5922E1=65536.0(0x47800000)；7C4CF4=0；byte_5C6248 257B 表七份一致；8 racer position 复算 [0x8000,0,0,0,0,0,0,0]；解码 54AF49 八分仪跳转表。
- `sub_472690`：23 racer-info (name@+0x110, flags@+0x378) 七份一致，flags&0x0C 全 0 → 全部走 "Data\\Cars\\<name>"（如 Data\Cars\BMW5）；根串 SaveData\/Data\Cars\、格式串、test byte [eax+0x378],8 可读。
- `sub_4DF6E0`：5C3AD0/81AC40 128B 表：inputlive keys[0]=1、inputlive2 keys[17]=1、pause595 latched[1]=0xFF，其余全 0；逐 128 index×7 dumps 断言 latch。
- `sub_42E290`：5AEBF4=1/9EF370=1；7C3D08=[100,100,100,100,100,97,97]→127/75 volume 分别 98/95 与 58/56；修正 decomp：ecx→volume、ebx→+0x10 word、a4→+9、&local 经 eax 传 54B2D0；pairfinal 0x51BC8D 20B=[3,0,0,0,3,60,127,64,98,64,127,1,0,16,0,0,0,0,0,0]。
- `sub_43DED0`：7C4BEC=0→lane0；661958[0] 仅 pause595=0x65F1D0→23；661950[0] 除 dialog594 外=0x65B030→2；返回向量 [2,2,2,2,2,0,23]。
- `sub_450220`：7 slot 七份均非零 FILE*（早返回为实际路径）；67BC70 七份="SaveData\\DB\\Trophy.CDB"=sub_450120(4)；模式串 rb/r+b/w+b，格式串 %sDB\%s.%s / %s%s.%s，off_5B07BC 七个名。

### batch D（6 verified / 2 partial）
- `sub_4EFEA0`：7/7 8287C8=1→走 46C970；qword_829058=0→*a2={0,0}。
- `sub_4C14E0`：7/7 741CC8=0、741CC4=−1、7C4BE4=0；7C3ECC[0]=0x4B（34-dword 步长）；谓词 false。
- `sub_4205E0`：7/7 7C3C18=0、5CEA5C=0、5AEBF8=1、5CEA7C 非 0、5CEB90=0→cleanup 分支 armed。
- `sub_4500D0`：7/7 67BE70 起 0x2850 字节 = 60 行 [0xFFFFFFFF,1,0xFFFFFFFF×41]；FNV64 0x3BA213AA3B03A465；返回 59。
- `sub_413F20`：7/7 5CCE24=0→413550(0,0,a1,3)；mode1→4 代码核验。
- `sub_510A70`：pairfinal arena 15 个 type-128 形（5 完整 live，4 顶点 color 0x6FFFFFFF）；capture_B 12 条 hook_enter：EAX=a1=desc、ESI=0x0019D1F8；gatehits=4828。
- partial：`sub_56E3A0`（三 list head 全 0；9EDAF0 记录 +0x24/+0x40 全 0；CS 指针非 0→空表返回 NULL；非空链表未观测）；`sub_55D240`（活跃记录 +0x18=0、A/B 表 head +0x24/+0x40=0→返回 0、*a3=0；tag/list 命中臂未观测）。

### batch E（7 verified / 1 partial）
- `sub_488450`：dialog594 manager 6D70CC count=2，+0xE0=0x67E4D78=[0,1]→index 0/1/2=0/1/−1；6D752C count=3，0x67E4CA0=[0,1,2]；0x6C11B4(dword_5B2740) count=0→−1。
- `sub_52C680`：7/7 7C4CEC=2（输入）→7C4CE8=0（输出）；7C4D38=4、7C4CE4=0。
- `_plib_malloc__0_0`：7/7 dword_5C6240=64；表指针 7 个值；slot0 [used=1,kind=4]，slots1..3 [0,4]，dialog slot4 [0,4]→~0→4、~1..~3→0。
- `sub_537910`：dialog594 scratch (a1,a2,a3,a4) f32 bits [0x43B18000,0x43490000,0x43690000,0x43C18000]=[355,201,233,387]→32×32 rect；其余 6 份 [0x45640000,0x44FC0000,0x45070000,0x45700000]=[3648,2016,2160,3840]→144×192；颜色全 0xFFFFFFFF。
- `sub_4510C0`：7/7 5B0718[2]=2、5B0734[2]=12、7C4B80=1=67BE74[0]；代码 mov eax,2 + call 450EC0。
- `sub_489520`：dialog managers counts 2/3，+0x62=0→0；0x6D7644 count=31、+0x62=0x240023→36；0x6C11B4 count=0→−1。
- `sub_54A830`：7/7 tick54/tick50/5C3AB8；16 槽定时器（slot0/1/2 handler=0x5804A0/0x553C90/0x54A068，period=1/4/0）；按 tick50 due 集合 [0,2]/[0,2]/[0,2]/[0,1,2]/[0,1,2]/[2]/[0,1,2]。
- partial：`sub_46E9D0`（7/7 689DB0=0、689DAE=0、741CC4=0xFFFFFFFF、741CD4[0..16]=0xFFFFFFFF、689488[0..30]=0；30×136B 槽记录全 0→仅负分支直通 −1）。

### batch F（7 verified / 1 partial）
- `sub_4293F0`：**反汇编纠正旧语义：EAX/EDX 两个 vec3，546F60 差值舍入 f32，547600 x87 sqrt，fistp 最近整数**；七份 dump flt_5CEF24 与 8 racer 位置 56 组距离，pairfinal=[1,15,28,42,56,69,83,97]；28/56 证明非截断。
- `sub_41BB10`：pairfinal 三数组和 −13/−16/−28，5CCE68=6；+1476 选阶输出含 dump 全局；41AD10 用 road_node 84B 表预测 racer1..7 +2056=−2.0×6,−2.25；inputlive 2.0×5,2.25,−2.0；七份命中数 [7,7,7,6,5,0,7]。
- `sub_475E50`：31 D2 证明 a2=0；七份 68A094 均 23 active slots mask 0x7FFFFF，对象 +924 序列固定 120000,20000,80000,…,50000。
- `sub_492430`：72939C=[0x68C870×5,0x68C8D0,0x68C870]，+0x14=[0x5973C8×5,0x7166F6,0x5973C8]，cstring pause/main。
- `sub_526460`：7 份 dump 5C3AB8/tick、三定时器槽回调 [0x5804A0,0x553C90,0x54A068]、interval [1,4,0] 与 deadline；到点回调序列逐 dump 一致；87F334..87F354 63 dword 全 0；5CEA70/5AEBF8/5CEA80/7C3CF0 决定 PollLowReset（6 份）/PollNoLowReset（dialog594）。
- `sub_55989D`：7B `31 C0 E8 10 D3 FE FF`；off_5C3A28=off_5C3A2C=0x546BB0（首字节 C3=ret），byte_9EED30=0 七份；5C5FDC=0,5C5F94=0,5C5F88=0x560B04。
- `sub_510620`：七份 dump 内存中 14 个原始 BIGF 目录头：pairfinal 0x8D24BF8 raw [...0x1C000000,0x14020000]→bswap [0x42494746,…,28,532]，28 entries 目录恰结束于 +0x214；另一头 27/512；全部 count∈{27,28}, dataStart∈{512,532}。
- partial：`sub_588CE0`（912B 代码七份一致；flt_5C8FB4[64]/flt_5C8FF4[32]/mask [0,1,3,…,255]/5AB61C=0.25/5AB624=1/15/5AB62C=0.5 全 dump 校验；gain/mix/band_offset 精确位型；七份 dump 无存活 a1 解码器状态，完整帧/Huffman/滤波未闭环）。

### batch G（4 verified / 4 partial）
- `sub_4E5110`：空持有者 8526B0/8526B8/852758 及后 32B 7/7 全 0；活动持有者 8AF090/8AF1B0/8AF2D0→对象：+0x10=0x78（非 0，grow 分支关）、+0x24=1、+0x28/+0x2C=0、+0x20 CS 非 0、+0xC=0。
- `sub_5113E0`：7/7 8287DC=0；x87 CW 821564=0x037F、821560=0x007F；828FDC=[0×6,1 pause]、7C4BEC=0；511120 输出 828FE8=[0,0,1,0,0,0,0]、828FEC=0 及 5B0834/5B0830 三种组合 (0.2,0.8)/(0,0.2)/(0,1.0) 全实测。
- `sub_448540`：7/7 593115=0x41200000(10.0f)、593119=0x47800000(65536.0f)；8 racer×7 dump +0x83C count 全 0；唯一非零 24B 槽 racer0 slot0（pairfinal/inputlive/inputlive2）严格 [5,10,6,0,0,0]；44B0F0@0x44B3BE 显式调用逐参匹配。
- `sub_49E6D0`：8287C0=8(bit0=0)、5C3998=0；729284=[1,1,1,1,1,0,1]；dialog 72B5BC=1→表项 0x686BBB0(style 对象)，其余 6 份 72B5BC=0→表项 0；代码 shl eax,4 / [eax+0x5B8490]。
- partial：`sub_526230`（553B 7/7 同 FNV ec05df26…；87F338=87F340=87F344=0、7C3CF0=[100×5,97×2]；5BF2B8 8 名字 English/German/…/pgnorm；%sAudio\%s、\%sCDes、\%sMDes；87F340=0→成功分支未观测）；`sub_486500`（7/7 7273A8=0；5B7620→["rp4","gst","kot","trn"]；%sreplay.%s / %sSaves\*.%s；486659 cmp imm 200）；`sub_4509D0`（7/7 7C4B80=67BE74[0]=1、7C4BF4=0；class-1 FILE 0x5C45D8 +4 count=0；6 行数组+0x676190 256B 全 0；row color imm 0xFF1A7C6B、tag base 0xA16=2582）；`sub_48FA30`（7C4BEC=0,7C4BF4=0,word_82650C=1，7C4CB4..7C4CC4=0→v6=false→id 0x3BF；7/7 字符串表 offset 0x660A→Assists On、0x6615→Assists Off；跳转表 [0x48FA74,0x48FAD8,0x48FAD8,0x48FAAD]；7 份 widget 表 68DB34 无 ASSISTS 记录）。

### near509be0：`sub_509BE0` partial→verified（用 R593-B attempt2 捕获数据）
- 16 个 sub_5092F0 调用（seq 146..174/250..274；tick146/154/160；racer1/0 × 材质 0x85/0x86/0x84），共 5118 顶点 → **10236/10236 uv 分量 bit-exact、5118/5118 uv-flag 字节 exact**。
- 可见三角筛选（flags AND==0 & depth>=0x2000）恰给 **15 个 type-130 descriptor / 60 个 Rvx 顶点**（racer1/0x85=3、racer0/0x85=2、其余 0）：x/y/rhw、handler 后 z==f32(1−rhw)、color 0x6FFFFFFF、guard 60/60=0、u/v 全 bit-exact；descriptor +4=0,+6=0x82,+8..20=[v+0x20,v,v+0x60,v+0x40],+24=0x8AA360,next 链、delta 4736/4544/2304/2016、9056/8864 cursor 全对；8/8 near leave retval=7。
- 关键位级点：`sub_5092F0` uv 点积 x87 算完先 `fstp dword [ebx]` 舍入 f32 再 `(s+1)*0.5`；`v77[i]/extent` 用 extended reciprocal 一次 f32 store（不先舍入 1/extent）。两处都做对才 10236/10236（漏中间 f32 舍入只 ~78% 位等，差 1..32 ulp；反汇编 0x509374..0x509530）。
- 材质表来自 pairfinal dump：nv=458/253/221、nt=42/40/43；racer+0x134=0x61173c（0x85 record），record+1480 extra list=[0x86,0x84,−1…] 正是捕获 a4 顺序。a17 由 stack[15] 读（racer1 0x3f8662ed，racer0 0x3f8cc9d3）；**a19 不在 hook 16-dword 栈窗口，由 5118 捕获 v 值唯一反解（±24 ulp 扫描唯一）：racer1 0x4017b53e、racer0 0x40144a31**，跨 16 calls/3 tick 不变。
- **修正 R596：near 分支不调用 sub_510A70；12 个 RA=0x0050a373 的 type-128 descriptor 是 far LABEL_23 的输出（0x50A36E call；near 0x509E70/0x509EFD 跳 0x50A396 epilogue；6 far racers/tick × tick146/154）**。near 只经 5092F0 产 type-130。
- 残留未观测：509AB0 racer+0x34..0x48 原始输入（只捕获输出 v77）；alpha fade 非平凡路径（60 顶点全 0x6FFFFFFF）；handler z 常数未进 blob（由 60 个 z 反推 slope=1,bias=0）；far parity/backface 门、5099C0/4E9A50 逐字段、8287C0&1 直接入口、461320/522A70 caller 变体（Round592 遗留）。

## 3. 下一批（自动继续）
1. 继续从 4513 analysis_only 按 callers ≤6 选批。
2. capture_plan：R593-D sun-facing（4CCCF0、4E41B0）、R593-E Hot Pursuit（4D8050、430450）；post-race results overlay（853B74/7C4BE4==2）。
3. 其它 lossy sketch 清理；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
