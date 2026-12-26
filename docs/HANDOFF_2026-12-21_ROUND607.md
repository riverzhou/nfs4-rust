# Round 607 交接：8 批 ×8 = 64 个 analysis_only（53 verified / 11 partial）→ verified 1395 / partial 254

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `cde1ad6a`。本轮 8 子代：batch BI–BP（各 8 函数，共 64 个）。

## 1. 计数（Round607 末）

- 起始：verified 1342 / partial 243 / analysis_only 4033 / out_of_scope 751 / untouched 0。
- **结束：verified 1395 / partial 254 / analysis_only 3969 / out_of_scope 751 / untouched 0**（总 6369）。
  - +53 verified：BI 8、BJ 8、BK 8、BL 8、BM 8、BN 4、BO 3、BP 6 = 53。
  - +11 partial：BN 4、BO 5、BP 2 = 11。
- `cargo test --workspace` **6406 passed / 0 failed**（6334 + 72 new module tests；log `build/recon/agent_round607/lead/cargo_test_workspace_final.log`）。
- 新模块（crates/nfs4-engine/src/，lib.rs 各 +1 `pub mod`）：`retail_dump_align607_bi.rs`(9 tests)、`_bj.rs`(8)、`_bk.rs`(7)、`_bl.rs`(9)、`_bm.rs`(9)、`_bn.rs`(9)、`_bo.rs`+`_bo_consts.rs`(12)、`_bp.rs`(9)。各 `build/recon/agent_round607/*/ledger_rows.json` 已由 `build/recon/agent_round607/lead/apply_ledger_rows.py` 合入；doc-links 通过。

## 2. 新 verified（53）

### batch BI（8 verified）
- `sub_475DF0`：7/7 dump 23 车×8 dword car+0x39C 表相同；car0=[120000,24000,30000,48000,0x3F666666,0x3F352D5A,0x4018F5C3,0]；1288 次 oracle 逐位一致。
- `sub_526D90`：7/7 87F364 8 槽首 dword 全 0；23 车 car+0x6C8 全 0；oracle 返回 [0,80,160,240] 并清哨兵。
- `sub_53B000`：7/7 8AF08C=0x8AF088，*8AF088=0；调用点 EAX=1/2/0；仅 0..2 写入，−1/3/4 不改。
- `sub_56A898`：7 dump 字符串 7C4EB4 + cget_string_ 0x54D9C0；width/flags 15 组矩阵；width=4 连调返回 [83,99,114,101,−1,97]。
- `sub_57C7C0`：7/7 9EF3C4 32 声道音量=64（dialog 15 个 0）、pan=0；224 例 + 11 探针。
- `sub_480130`：7/7 726C28 50 dword 表：0..9=0→1，10..14 非 0→0；oracle 15 项一致。
- `sub_4B9260`：7/7 车字段 0；729284=1（6 dump）→−41，dialog=0→−15；161 次 oracle + 3 分支探针。
- `sub_546BE0`：7/7 5C3A28=5C3A2C=0x546BB0、5C5FDC=0、9EED30=0、5C5F88=0x560B04；事件序列 [0x546BB0,0x546BB0,0x5787BC,0x562A4C,0x560B04,ExitProcess]，0x562A4C 参数 EAX=0/EDX=15。

### batch BJ（8 verified）
- `sub_488C40`：7 dump×8 live racer 的 +12/+88 位型 56/56 算术结果；pairfinal racer0 0x41049BF5/0xAD716602→0xFFFFEE75；无活 0x5B5930 list 实例。
- `sub_576510`：7 dump 5BA2FC 12B buffer；pairfinal 清零后 CRC16=0x85DA，大端写入后 ret=0x85；dialog 0x0E17 ret=0x0E。
- `sub_576C20`：同 buffer +4/+5 字段；pairfinal CRC16=0xDBDE ret=0xDB；dialog 0x0E17 ret=0x0E。
- `sub_575B40`：7/7 5C79B0=0、A11EB0[0..16]=0，oracle 5 个 a1 探针返回 0 且不调用 5754D0；强制 slot[5]=0x5CD090 后 hook 参数 EAX=5、EDX=2、ECX=5。
- `sub_471F70`：7/7 68A224 均为非零 head（pairfinal 0x052EF880），68A4B4 调用前 0、调用后 head，oracle 返回值=head。
- `sub_545520`：7 份 dump allocator free-list 摘除首节点（6 份 3 节点、dialog 1 节点；word 0x40004246→0），16/20 链接修复，pairfinal 返回 0x052E0050。
- `sub_40A4C0`：7×8=56 driver 记录 idx=[a1+108]→table 0x5ABC80+32*idx→名字指针全匹配（pairfinal obj2 idx5→0x005912D6 "Bogey"）。
- `sub_4512C0`：EAX=3、EDX=a1 的 450D70 包装；7/7 5B0718[3]=2、7C4B80=1、7C4CE0=1、5B07A0[3]=0x679754、handle 0x5C460C、recsize 8880；caller 形状 {1,1,−1} oracle ret=1。

### batch BK（8 verified）
- `sub_4512E0`：28B SHA 1e63ef…；mov eax,4; call 0x450D70；7/7 5B0718[4]=2、5B0734[4]=172、off_5B07A0[4]=0x67BA04；oracle stub (EAX,EDX,ECX)=(4,rec,ctx) 原样；record[1]=1 探针后真实 450D70 调 4536F0/4502A0/453660 各 1 次→返回 1。
- `sub_451300`：同形 selector 2；5B0718[2]=2、5B0734[2]=12、off_5B07A0[2]=0x679748；oracle 转发 (2,rec,ctx)。
- `sub_480B70`：7/7 726C9C=0xFF→0xFFFFFFFF；alpha 探针 0/1/7F/80/AB/FF/12345678→00FFFFFF/01FFFFFF/7FFFFFFF/80FFFFFF/ABFFFFFF/FFFFFFFF/78FFFFFF。
- `sub_480B90`：0xFF→0xFF34F9D5；探针同 alpha 序列 RGB=0x34F9D5。
- `sub_526630`（**重要修正：Hex-Rays 的 savedregs 误写**）：真实 26B = push ebx,edx,ebp; mov ebx,−1; mov eax,[0x87F334]; xor edx,edx; call 0x54AE20 → **sub_54AE20(EAX=handle, EDX=0, EBX=−1)**；7/7 87F334=0、9EF370=1，32 槽 byte+55 全 0；handle 0→564F18 返 −8；9EF370=0→−10；handle 改 live 槽 id→返 0 并写 slot[6]=0xFFFF0000、slot[5]=(0xFFFF0000−slot[7])（pairfinal slot0 d7=0x180000→0xFFE70000 等）。
- `sub_54F6D0`：26B Kernighan popcount；7/7 dump×7 dword：726C9C=0xFF→8、726C98=0x10→1、9EF372→2、5C3998=0→0、87F334=0→0、9EF3B8=0x4A0→3(dialog 0x20→1)、9EF3D4=0x180000→2(gstatecheck2 0x140000→2,dialog 0x250000→3,pause 0→0)。
- `sub_55B820`：23B = push ebx,edx; mov ebx,[0x5C3998]; mov edx,eax; mov eax,0x5AA7AC; call 0x545990; pop…；7/7 5AA7AC="THRASHFONT\0"，5C3998=0；oracle stub (EAX,EDX,EBX)=(0x5AA7AC,size,0) 且 size∈[0,0x40,0x3329C,0x7FFFFFFF] 返回 0x5A5A5A5A。
- `sub_4522A0`：22B = *(u32*)(a1+0x18)&1；7/7 67BE74+172*i+0x18（60×7=420 flags）全 0xFFFFFFFF→全返 1；dword 探针 [7C4B80=1,726C98=0x10,726C9C=0xFF,9EF3B8=0x4A0(dialog 0x20),9EF3D4=0x180000(gstatecheck2 0x140000,dialog 0x250000,pause 0)]→[1,0,1,0,0]。

### batch BL（8 verified）
- `sub_488370`：12 个 dump 0x48A170 回调块记录 +0xB4 值 [0,1,1,0,0,1,1,0,0,0,0,0] 7/7 一致；oracle 84 次返回同值，+0xB4 写 0x89ABCDEF 探针回读相等。
- `sub_5668FC`：7/7 字符串 DDRAW.DLL/SetAppCompatData、KERNEL32.DLL/SetProcessAffinityMask、KERNEL32.DLL/SetDllDirectoryA；oracle 7×3 对×3 场景全匹配。
- `sub_4C7040`：7/7 7C3C10=0，8287B8=0→unk_5B9BC8[0]=0，off_5BA2BC[0]→"eng"。
- `sub_566A8C`：dump 串 drivers\ + vulkan + \thrash.ini 链写入 25 字符+NUL，ECX 0x104→0xFC→0xF6→0xEB，EAX 保持 0x89ABCDEF；count=0/截断/NUL 全断言。
- `sub_552010`：7/7 off_5C4454=0x551FF0；队列 (head,tail,size,entry) 7 组；真实 552010→551FF0→54DDC0 链 oracle 返回 [0x8800,0,0,0x77,0x77,0,0]。
- `sub_56DDB0`：7 dump 40 节点链（head 0x52EE754 等）a2=0..39 返回 chain[k]，40/41/−1/−2→0；85-count 链实际长 2,2,2,2,2,5,3 同规则。
- `sub_576C00`：35 组 dump 实际 dword 输入 + 15 边界探针全匹配（(0x04DF7492,0x12)→0x04DF7492，(0xFFFFFFFF,0)→0 回绕）。
- `sub_503EF0`：dump 内 kernel32 GetTickCount 全路径实跑，KUSER tick*0x0FA00000>>24 得 0x04DFE53E 等 7 值；7C4BF0 为早先返回值，7 组 delta [0x70AC,0x6DBD,0x6DCE,0x7F81,0x7F14,0x4AA6,0xACDA]。

### batch BM（8 verified）
- `sub_484B70`：7/7 dword[0x726C9C]=255；oracle 写 255 覆盖 sentinel 0x11223344。
- `sub_492620`：72939C=0x68C870×6/0x68C8D0(dialog)；screen name at +0x14 = "pause"/"main"；oracle ring 0x7293A0 shift [screen, old0,…]，return=screen。
- `sub_526650`：7/7 87F334=0，byte 9EF370=1，slot0 word 0x4A0(dialog 0x20) flag 1(dialog 0)；oracle 真路径 526650→54AFB0 返回 EAX=1 7/7，9EF374 unchanged (0x100/1)，CS calls 2。
- `sub_484600`：oracle EAX=0x726D18 (7499032) 7/7；64 bytes at 726D18 all zero 7/7。
- `sub_52B0C0`：dword[0x898B14]=8 in six dumps, 0 in dialog；oracle EAX equals it 7/7。
- `sub_552110`：9E94C4/CC/D0 ring drain；poll counts [2,1,1,2,2,1,1]；first returns [0xFFFF8800,0,0,0x77,0x00110077,0,0] from entries 0x88000000/0x00770000/0x00771100/0x001B0100；final EAX=0,C4=CC。
- `sub_5727D8`（contract）：rel32 target 0x545D40 nfree_；oracle EAX=0→0 no call；EAX=dump ptr 0x68C870/0x68C8D0→nfree_arg equal，return 0x13579BDF propagated。
- `sub_54A4C0`（contract）：dump call sites 0x41FF7E/0x42005B/0x420438 set EAX=dword[0x5CEB90]=0, EDX=0, ECX=0, EBX=0x5CEA90；oracle sees 0x54A2E0(EAX=0,EDX=0,ECX=0,EBX=0x5CEA90,[esp+4]=0,ret=0x54A4C7)；real 54A2E0 reaches 52DB50 with EAX=obj+4 (pairfinal 0x5371328), EDX=0x5CEA90, ECX=0x6C454353, EBX=0；stub return 0→slot 0x536E7DC (before 0x201) becomes 0, EAX=0xFFFFFFFF。

### batch BN（4 verified / 4 partial）
- `sub_552130`：7/7 9E6D54=[4066,3960,3962,4527,4527,2328,5712]，pairfinal 4066==input.menu.tick_ms。
- `sub_57C5F0`：7/7 57C5F0=31 C0 C3。
- `nullsub_1`：7/7 546BB0=C3；7/7 5C3A28=5C3A2C=0x546BB0。
- `sub_43CBA0`：6/7 dump 400B record FNV 与模型逐条相等；660DF0[2*i]=0x65A9F0+800*i (i=1..31)；switch 193 words+55 bytes 与 dump 一致；pairfinal record1 100 dword 全等。
- partial：`sub_4F8610`（7/7 dump 172 槽 825DE0..82608C 全 0 未绑定；oracle 7/7 dump 代码 sentinel 写 0x4F85E0 数 [45,42,10,66,9]，GetProcAddress 调用数 [45,42,10,67,9]，case3 67 次写 66 槽；真实绑定未在 dump 发生）；`sub_456000`（7/7 fade 位型 0.8/0.2(4份)、0.2/0.0、1.0/0.0；oracle 16 vis 组合，调用序列与 route 表全等；无实际四材质结构体）；`sub_4D6080`（7/7 8 f32 常量相同；布局常量 6/7；HUD item0 (w1,w7,w23)=(1,1,0)；racer 统计 10 float 全 0→四百分比 0；颜色阈值 32/33/66/67 验证；绘制 callee 未建模）；`sub_4B10B0`（7/7 7419E0=0、8 个 list 全局全 0；oracle 15 状态用例在 7/7 dump 代码上结果一致且与 NavResult 逐字段相等；无活动列表对象）。

### batch BO（3 verified / 5 partial）
- `sub_4DE9B0`：**实际汇编（非压缩 Hex-Rays 文本）是两条 19-dword 记录 0x7C4724/7C4770/7C47BC 上的 19 或 38 次 sub_4DF780(eax id, edx value) 调用**；oracle 7/7 基线 19 次调用序列逐项等于 FIELD_MAP_A；patch 7C4BEC=1→38 次、7C4CF4=1 仅前两调 eax 互换；7/7 7C3D10/14/18=1/2/3，6/7 dump 81AB40/44/48=0x204/0x304/0x404（dialog 调用前 0），patch 0/10/1→2820/2820/516。
- `sub_53E770`：oracle 用 pairfinal 末次调用 (eax,edx,ecx,ebx)=(0,3,330,537)、栈 (1,1,0xFFFFFFFF) 执行 dump 原体（stub 469170/454E60），调用后 5C3760..5C37DC 32 dword 与 dump 逐 dword 一致（601/390/633/422、flag0、色−1）；dialog (5,2,330,441,1,1,0x35FFFFFF) 同样一致（505/390/537/422）；9 次 469170 的 edx=8B11E8[108+12i+j]=4373..4399，9 次 454E60 的 4 指针=5C3760/80/C0/A0；patch 680F7C=600 时四角 flag=2。
- `sub_45E640`：gate 729284=[1,1,1,1,1,0,1]；7/7 表 681724 全 0、8287C0=8；dialog 上 stub 5346E0（20 个名字 PanT,PanB,PanS,PanL,Hori,Vert,spin,s_hi,Spar,B_pu,L_of,L_gl,badg,uda3,uda4,uda5,dda1,dda2,dda5,s_gl @0x59396E 每 5 字节）20 次调用后 200B 表与模型逐 row 相等：row0=[2560,4044,36864,32768,0], row8=[3651,4045,36921,32863,19], row11=[1194,4046,21,21,10], row13=[1740,4060,15,15,12]。
- partial：`sub_40E610`（**很强**：7/7 7C4CF0=0、48/48 racer +5A9 bit1=0/+1F9=0/+834=0→v45=1；原生 Unicorn 在 inputlive/inputlive2 racer7 输出 5CCB44=0x40E43DFA/0x40E50766 恰等于 dump；中间 1+0x418E1C93*0.0015=0x3F836922 一致；但 5CCB3C oracle 0xBEE28EB1 vs dump 0xBF017549 不等→未闭合）；`sub_4ACC60`（20 行 72B 表嵌入+几何式对齐 row5=[260,448,0,65534,140,29]→in12=100,in14=200→[360,646,140,29]）；`sub_4B8160`（两跳表 4B811C 9 项/4B8140 8 项逐项 pin、7C4D04=2；无活 +268 回调对象）；`sub_4927B0`（729398=5/729288=0/8ADA84=1 7/7，68DB30=[9,9,9,9,9,47,9]，72939C=68C870 6/7 dialog=68C8D0）；`sub_464C40`（代码指纹 pin，栈行缓冲不在 dump）。

### batch BP（6 verified / 2 partial）
- `sub_542610`：7/7 8B1BA8=0；idiv 3 商 0 余 0；清零 92/19200/800 B 共 20092 B，写 8B1BA0/A4=0。
- `sub_4D3250`：6 HUD dump 表 dword[22]=[4,1,1]；racer[0]=0x661D98；+0x43C bits 0x3E2128D2；rect [0,382,342,751]；3840×2160 下新四角 bits 0x41D7FFFC/0x43D34000/0x439D8000/0x4431A000；12 次 oracle 一致。
- `sub_408730`：pairfinal 64F1A4=0x5C3702C、65A9D0=1087、road_node [1065..1086]；8 racer pairfinal+inputlive 共 16×3 采样 f32 bits 全逐位一致；inputlive racer7 从节点 3 回绕至 [0,1085,1083]；86FA88=0 count 0。
- `sub_51F800`：7/7 855478 10 dword 全 0、741404=0；4 次 520E40 调用栈均为 [a2,0xFF00FFFF,0,0,0,1]；6 dump a2=0x402CCCCD(2.7f)，dialog a2=0；字符串 id 0x317/0x2FA/0x232/0x38F。
- `sub_4FDBF0`：6 已初始化 dump racer0 gear [2,1,1,2,2,1]；engine 7300、7 gears、limit 0x42BA1C72；v16=6084、v13=6388、v20/v21 [48,0,0,47,47,0]；oracle 返回 6/6 均 0。
- `sub_4CFBE0`：6 HUD dump 行 dword[21]=[2,2,2]；tick/lap 差分 v12=[47,0,0,157,162,0]；oracle 捕获 racer 0/1/2 调用 eax=racer,edx=v12,ecx=1,ebx=0xFFC0C0C0,a5=5964/6006,a6=0xFF808080。
- partial：`sub_54ECD0`（7/7 5C4340=1、5C4344=1、hWnd 非空、9EDAB1=1；++5C4340→2；a3=0→return 1 并调用 54F290(eax=0x280,edx=0x1E0)；a3=1→5465A0(eax=0x54EAD0,edx=0,ecx=0xFFFFFFFF,ebx=1)；冷初始化与真实消息循环未验证）；`sub_5732E4`（7/7 5C8E50=1；aBat ".bat"、aComspec "COMSPEC\0"；spawn 路径未做 oracle）。

## 3. 下一批（自动继续）
1. 继续从 3969 analysis_only 按 callers ≤2 选批（更小的函数）。
2. capture_plan 剩余：post-race results overlay（853B74/7C4BE4==2 → 511320→51EEA0→51E990）；4D8050/430450 自然态仍全 0。
3. 其它 lossy sketch（sub_51a530_select 4:3 过滤 vs live 补丁、sub_527c90_upgrade f64）；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
