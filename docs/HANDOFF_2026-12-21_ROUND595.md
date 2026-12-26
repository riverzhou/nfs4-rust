# Round 595 交接：7 批 ×8 = 56 个 analysis_only 函数 dump 对齐（47 verified / 9 partial）+ 受控采集 R593-C 解锁 51DC70/51E030 → verified 865 / partial 72

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读（采集后 source tree 1304 files unchanged）。HEAD 前 `8a3f1449`。本轮 8 子代：batch E–K（各 8 函数）+ capture-run R593-C。

## 1. 计数（Round595 末）

- 起始：verified 816 / partial 65 / analysis_only 4737 / out_of_scope 751 / untouched 0。
- **结束：verified 865 / partial 72 / analysis_only 4681 / out_of_scope 751 / untouched 0**（总 6369）。
  - +49 verified：batch E 7、F 8、G 6、H 5、I 8、J 7、K 6 = 47 + capture C 2（51DC70,51E030 原 partial→verified）。
  - +9 新 partial：413DA0、409600、537950、5759B0、5374F0、4E4FC0、44F140、451320、4FBF90；capture 2 partial→verified 抵消。
- `cargo test --workspace` **5511 passed / 0 failed**（5438 + 73 new module tests；log `build/recon/agent_round595/lead/cargo_test_workspace_final.log`）。
- 新模块（crates/nfs4-engine/src/，lib.rs 各 +1 `pub mod`）：`retail_dump_align595_e.rs`(11 tests)、`_f.rs`(8)、`_g.rs`(14)、`_h.rs`(8)、`_i.rs`(16)、`_j.rs`(8)、`_k.rs`(8)。各 `build/recon/agent_round595/batch_*/ledger_rows.json` 已由 `build/recon/agent_round595/lead/apply_ledger_rows.py` 合入 `docs/FUNCTION_ALIGNMENT.md`；修了 1 处 bracket-paren 误认 markdown 链接（sub_555510 行）。

## 2. 新 verified（49）

### batch E（7 verified）
- `nullsub_3` @0x560B04：五 dump 0x560B04=0xC3；thread vtable 0x5C5F4C 18 槽中 13 个含 0x560B04（43/23 caller 计数是 vtable CodeRef 非直接调用）。
- `sub_560AFC`：9 字节 `A1 3C ED 9E 00 8D 40 00 C3` → 返回 dword_9EED3C (lpTlsValue)；五 dump 9EED3C=0x0019FE68，块 [0x19FE68]=(0x000A3000,1,2)，vtable[0]=0x560AFC。
- `sub_4BC770`：88B body+jump table 0x4BC74C=[4BC7AF×2,4BC798,4BC7AF×3]；u16@+0x5e==2→4BAE50 否则 4B9390；13 widget +5e 值无 2。
- `sub_52F670`：ctx [89A33C] +196/+200=0x40900000 (=294912*2^-16)，+96/+100=0xFFC0C0C0；text entry2 0x898B38=(0xFFC0C0C0,0x48000,0)；898B24=0,5C3998=0。caveat：dump 代码 304/306 bytes 相同，仅 call 0x52F420 的 2 个 rel32 不同。
- `sub_4132E0`：5 dump 7C4CE4=0→41D590()=0→false；7C3C10=0。
- `sub_487C50`：`mov eax,[eax+0x84]`；13 records +0x84=[0,0,0x495810,0x495210,0..] 五 dump；live widgets +0x84=0；7273A8=0。
- `sub_54CA30`：16B `31 C0 8D80.. 8D92.. 8BC0` clear EAX → 54CA40(NULL)；五 dump 5C6864=0x574090，A1E350=9EDA8C=0，5C4470[0x38] 仅 +0x1C..1E=5C44C4..C6(10 78 01) 与 +0x30..33=5C44D8；5C448C=10 78 01，5C44A0=that dword。
- partial：`sub_413DA0`（5CCE24=0→(v12,v13)=(3,11), 5CCB94=0；静态表有效；5 个 RNG 状态 next outputs 0xA71CCCE5… %100=[33,21,43,2,77]；3×`83 FA 32`；实际随机调用未保留）。

### batch F（8 verified）
- `sub_41F4C0`：7C3CE4=0,5CEB90=0,7C3CF0=100；audio ch0 +0x44=0x4E=78=(100*100)>>7。
- `sub_4A0540`：0x597A87 常量 `5C 00` → 追加单个反斜杠。
- `sub_52C700`：outer→inner→0x4D525453 "STRM" 链；pairfinal 0x5371328→0x536F964。
- `sub_54B91C`：9EF372=0x01000020 深度字节 0；`FE 0D 74 F3 9E 00` = dec byte [9EF374]；锁 LockCount=-1 owner=0。
- `sub_552550`：17 项跳表；字体对象 +0xC4/+0xC8=4.5f bits，+0xCC=2,+0xBC=0,+0x18=33，四组颜色 dword 全对。
- `sub_413F90`：8 seen slot 全 0xFFFF/0；7C4CE4=0,5ACEB4=1；选择语音 banks (138,139)；8 racer +0x6C8=0。
- `sub_52FA80`：4.5*65536→294912；返回位型 0x41FC0000=31.5、0x43538000=211.5；5C3998 恢复 0。
- `sub_47F320`：0x5B482C 起 99 行配置表 + 0x5B4FE8 全零终止行；Rust 内嵌 99 行与 dump 逐行全等。

### batch G（6 verified）
- `sub_413E80`：5CCE24=0→code 39；五 dump tick=[559,466,468,669,674]；40/40 racer +0x6DC=0 → deadline 679/586/588/789/794。
- `sub_453090`（记录布局级）：asm `mov eax,[eax+4]`；0x67BE70 60 槽×43 dword，slot[2]=0xFFFFFFFF 60/60，payload 0xA8=42 dword；7C4B80=0x67BE74=1。
- `sub_490430`：726C10=0、72939C=0x68C870、word+26=100→491030=−1→false；2000 行表扫描 98 非零行、flags&0x20 0 行、target type 0 行。
- `sub_4E04D0`：工作块 7C4724/7C4770/7C47BC 与 master 5BCA14/5BCA60 逐 dword 嵌入；C=B[19..38]；长度 0x4C/0x98；selector 与 4E1340 reset 映射。
- `sub_41D060`：87EE74=0、591F98=1/6 (0x3FC5555555555555)、65A9D0=1087、7C4CF0=0→idx=road_node；40 次查表全部位等；pairfinal racer0 node1065→0x0B010026。
- `sub_473580`：68A094 23 个非空表（+27 零）；每表 count=41，23×41=943 字符串五 dump 相同；表0=BMW M5 41 项；哨兵 0x5944EA/EB 为空串。
- partial：`sub_409600`（0x5CBC5C[0..29]=1<<i + 7 alias；40 racer +0x5AC/+0x6C8/+0x774/+0x1F8=[5,11×7]；7C4CA0=7C4CF0=0、65A9D0=1087、87F39C[0]=0；case27 LCG 复现；29 个 case 函数体未逐一）；`sub_537950`（8287C0=8 bit0=0；537150 传参序已核；无真实调用 args 被捕获）。

### batch H（5 verified）
- `sub_54CF60`：capture_A dialog_snapshot 0x729290=0x0321D740；表头 [SHPI,0x0067FA78,0x144=324,GIMX]；324 (key,offset) 全表逐项 lookup；6 重复 key 取最高 index（rlit 15/27→0x436F60→0x36546A0）；caller pla0..3→0x3642210/0x3643220/0x370BCD8/0x3644230；drc2 None。**必须用 dialog dump**（五 race dump 729290=0）。
- `sub_547090`：pairfinal racer0 handling_frame_up/forward bits → x87 cross+normalize 与 dumped handling_frame_right 比较 x bit-equal、z 1 ulp、y |Δ|3e-9、max 5.96e-8（缺口：无调用前后快照，输入+输出公式对账）。
- `sub_473030`：五 dump 68A094[0..22]=23 非零对象、[23..49]=0；*(ptr+0x380) 全五份 == [1,3,2,1,2,2,1,1,2,0,1,0,0,3,2,1,1,2,2,1,0,1,255]。
- `sub_546CB0`：五 dump 7C8AAC=0x3F451EB8(0.77)、7C8AB0=0x3E19999A(0.15)，0x5BA2FC..304 = BF15495A/3F4F1BBD/3D96DFA9；Y 矩阵×inverse-X(−0.15) row2 与 dump 差 [0,5.96e-8,8.20e-8]。
- `sub_54B010`：五 dump 9EF370=1、9EF374=0、0x9EF3B8 32×100B 记录表；每 record first>=0 且 first&31==slot；pairfinal first=[1184,1057,98,1091,…1055]，flag12 有 10 有效 slot (0,1,3,4,5,6,7,16,30,31)→返回0+sub_5493C0(slot)，其余 −8。
- partial：`sub_5759B0`（A11EB0..A11EEF 16 dword 全 0）；`sub_5374F0`（push a5,a6,a6,a5；537150 末记录 5C2F1C/5C2EE0/5C2F20/5C2EFC=3648/2016/2160/3840，4 色全 FFFFFFFF；四色相等无法唯一证明 wrapper）；`sub_4E4FC0`（三个 live queue head +16=0x78,+20=limit0,+28=count0,+36=flag1,+40=head0,+44=tail0；append 正文未观测）。

### batch I（8 verified；两条为契约级）
- `sub_49F4F0`：0x5979A5/0x5979AA 常量；dialog 0x0321799E="Select race type:"；capture_A events #560 x=330,y=146,sel=0,align=2,color=0x2834f9d5→#562 width=85→#563 final_x=288；caller 0x44FC0E push 0x5A=90，85<90 不截断。缺口：无 49F4F0 入口 hook，截断分支用合成测宽闭包。
- `sub_519FA0`：五 dump 853A90..9C=[0,0,3840,2160]；dialog snapshot=[0,0,640,480]；寄存器映射 EDX<-src0, EBX<-src1, ECX<-src2, stack<-src3。
- `sub_4CEED0`：五 dump 7CB0CC 16×5 表 2560B 同 SHA eae9d4e0…；80 记录逐 dword；返回 32*a2（(0,0)->[0,0x43BF0000,0x43AB0000,0x443BC000] EAX=0；(4,4)->(99,1380,396,2244) EAX=128）。
- `sub_54CFA0`：dialog snapshot 0x729290=0x0321D740 SHPI count=324；首项 key 0x32676267→0x0321E170、末项 0x6E6F6472→0x0389CB68；重复键 0x74696C72→entry[27] (0x436F60)；五 gameplay dump 729290=0。
- `sub_451090`：包装层 asm 映射 category=4、key1=EAX、key2=EDX、ordinal=EBX、out=ECX；五 dump 5B0718[4]=2、7C4B80=1、7C4CE0=1；二键过滤 arity=2。缺口：未重建 sub_4536F0 枚举。
- `sub_555510`：五 dump 5C4750 头=[0xB40CE0,0x1F0CE0,0x1F0CE0,0x28F0CE0,0x1F0CE0]；各 104 节点、node+0x1C=0x46524545、next=node−0x20。
- `sub_484B80`：五 dump+dialog snapshot 726BF4/726C18/byte726C10/726C14=0，726C9C=255（sub_484B70）。
- `sub_472EA0`：五 dump 23 缓存记录 ptr+888 字段一致；&0x10 仅 indices16..21 为 0x10；caller 7C4B40=10/7C4B94=0→0，与 728CC8=0/728CCC=0 一致。

### batch J（7 verified）
- `sub_547200`：light.theta=0.77、rho=0.15 → sun bits 0xbf15495a,0x3f4f1bbd,0x3d96dfa9；x 逐位同，y/z 5.96e-8/8.20e-8 ≤2e-7。
- `sub_5471B0`：flt_811540=0x3a8de0b1；由 137 向量第 87 项反推 v22=853476.5625，1/sqrt(v22) f32 位型 0x3a8de0b1。
- `sub_535060`：8ADA80=43、8ACEC4=171；重放 42 新槽 20×15 分配器 → 171 个 (size,row,col) 与 8AA5C0 171 注册项逐项同。
- `sub_546C50`：五 dump 0x5BD018 矩阵分解 B(yaw)*C(pitch)，X 块 c/s 误差≤1.5e-7，整矩阵≤5e-7。
- `sub_472590`：500..503→"Police Sedan" 等；[504]=0x01010101；5B2E28 首 dword=0；68A094 23 缓存 id0→BMW M5, id7→Ferrari F50；68A15C[1]=7。
- `sub_51A080`：五 dump 853A00..0C 四份 (0,120,3840,1920)，gstatecheck2 (0,0,3840,2160)；caller 640→3840 / 480→1920(或2160)。
- `sub_54ADF0`（观测主分支）：五 dump 9EF370=1,9EF372=0x01000020 (锁深 byte@9EF374=0)；活动槽 10/9/9/8/8；pairfinal 活动槽 slot=handle&31,+1c=volume<<16,+14=0,+37=0。
- partial：`sub_44F140`（反汇编返回第 3 个栈参 a3；29 call 位点覆盖/丢弃 EAX，dump 只能读 a3 字面量，无法观测返回值）。

### batch K（6 verified）
- `sub_52E200`：pairfinal STRM ring +64→+68 共 121 包（61×0x62c+60×0x64c）长和==+60 0x2f24c；−2@0x53757bc len 0x64c 到 +64；dialog 119 包==0x2e5f4；inputlive 122 包==0x2f898；消费后 state 2→1，refill arg 0x96。
- `sub_469130`：六 dump 60 字节 == `mov edx,-1` + 8×`mov [global],edx`；地址 [0x5B2B94,98,9C,A0,A4,A8,AC,90]，写 0xFFFFFFFF。
- `sub_4917C0`：tick559/452 racer road_block_ptr 经 *(ptr+2)>>16 得索引 [0,0,0,0,0,1,1,1]；48B 条目 68C870/68C8A0 12 dword 与 dump 同。
- `sub_5405E0`：6 dump 8B1B94=0,5C37DE=0x00023f80；aCcor1[5C3758] race=1→fm501.qfs, dialog=2→bz3r1.qfs；dialog heap 有 Data\FeArt\VidWall\{ccor1,bz3r1,fm501}.qfs；scale=4,8B0FA4=4(race)/0(dialog)；dialog 729290=0x0321d740 指 SHPI。
- `sub_54AE20`：pairfinal record[17] id=1585, level=−65536, baseline=−13107, step=−13107；(−1<<16 − baseline)/4 == −13107；inputlive[4]/[16]、inputlive2[4]/[15] 同残值。
- `sub_54CA40`：6 dump 5C4470 56B == memset0 + 5C44C4..C6(10 78 01) 写 +0x1C + 5C44D8 写 +0x30；5C44A0==5C44D8；回调 574090 NULL 路径返回 1。
- partial：`sub_451320`（28B `mov eax,1; call 0x450d70`；5B0718[1]=2，模板 6796a0 168B 全 0→record[1]=0<1 早退 0；7C4B80==67BE74[0]==1）；`sub_4FBF90`（6 dump 826518=0 body 跳过；82650C=1、826566>>16=1、82650E=0）。

## 3. 受控采集 R593-C 成功（pause overlay）—— gate 假设被实测修正

产物 `build/recon/agent_round595/capture_C/`：REPORT.md、events.jsonl、manifest.json、state_at_trigger.json、blobs/(364)、pause_snapshot.full.bin、verification.json、ledger_rows.json、attempts/。
- **门修正（必须看）**：capture_plan 预期的 `dword_853B74==1 && dword_7C4BE4==2` 在 ESC 暂停中从未成立（全程均 0；attempt2 暂停 20.06s 内 ~20ms 轮询也从未出现）。**真实 ESC 暂停态 = dword_853B24==1**（tick 470、853B70=0、729284=1、853B20=1、rect 0,0,3840,2160、7CB094=4316、853A98/9C=3840/2160）；overlay 走 `5113E0(a1!=0)→4933C0→51E5F0→5×51DC70+3×51E030`。真正 853B74/7C4BE4==2 走 `511320→51EEA0→51E990`（疑似 post-race results），本轮未进入。
- 数值：暂停 0.69s 内 gatehits 51DC70=155 / 51E030=93 / 51E5F0=31；totals 51DC70=910 (=5×182) / 51E030=546 (=3×182) / 51E5F0=182；454E60 ret0x51e026=910、ret0x51e40b=546。96 events：12×(51DC70 enter+leave)、12×(51E030 enter+leave)、24 个 454E60 4×32B pre-fade blob、6×(51E5F0 enter+leave)、6×538970 watch。
  - 51DC70 call1 args=(192,180,180,3648,3648,2124,192,2124) a9=0x3f10063f a10=0 → v0(192,180) v1(3648,180) v3(192,2124) v2(3648,2124)，z=0/rhw=0x3f7fff00/color=0x3f10063f/spec=0/uv=0；5 callsites 0x51e707/51e753/51e79b/51e7d7/51e813 args 与 51E5F0 公式 v1=192,v2=180,v3=3456,v4=1944,v5=18,v6=72,v7=126,v8=96 逐项相符。
  - 51E030 首帧 a1..a8=(96,36,36,222,222,180,96,180)，UV=(0.26171875,0.703125)(0.34765625,0.703125)(0.34765625,0.83203125)(0.26171875,0.83203125)，a17=4316,a18=0xffffffff,a19=0；454E60(ret 0x51e40b) blob 同 UV color 0xffffffff。
  - 24/24 454E60 blob 逐字节 == args+模板(5BF168≡5BF1E8)+clip 重建；24/24 leave retval=1；verification 65/65 passed。full dump 705,064,960 B / 954 ranges / 111 modules，读回确认 853B24=1,tick=470,853B74=0,7C4BE4=0。
- 过程：attempt1 attract race 无 gate；attempt2 round574 同款 auto_race 进正常 race（tick7@18.08s），PostMessage WM_KEYDOWN ESC 立即暂停（853B24=1）但旧 filter 未识别；attempt3 主采集（auto_race→tick 检测→presentSeq 52 after 1.5s（vulkana export _THRASH_flushwindow@0 RVA 0x71230）→ keybd_event(VK 0x1B, scan 0x01) 按住 40ms 触发暂停→rearm→state_at_trigger→0.69s hits→state_after_hits→full dump→state_after_dump）。
- cleanup：frida_detached=true，killed_pids=[31504]（仅自己 Popen），leftover_pids=[]，temp_copy_deleted=true (retail595_C)，source_tree_unchanged=true（1304 files, tree sha 603a4da1… before==after），无 RenderDoc，无 nfs4 进程残留。

## 4. 下一批（自动继续）
1. 继续从 4681 analysis_only 按 callers 选批（callers ≤12 段）。
2. 继续 capture_plan：R593-B normal race hooks（509BE0 近距分支、54BB10、435280 view1、454CD0 clip）；R593-D sun-facing；R593-E Hot Pursuit。注意 R593-C 修正：真实 ESC pause gate 是 853B24==1，而 853B74/7C4BE4==2 是另一条（post-race results）overlay。
3. 旧 lossy sketch 清理；Stage1 剩余 45 gap 中 44 需新采集；Stage4 debug env 未 promote（默认 extra 1821）。
