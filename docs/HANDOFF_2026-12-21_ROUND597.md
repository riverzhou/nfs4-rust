# Round 597 交接：7 批 ×8 = 56 个 analysis_only 函数（46 verified / 10 partial）+ 旧 helper 修复 6 项 → verified 961 / partial 88

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `71a0f99e`。本轮 8 子代：batch S–Y（各 8 函数）+ bugfix-old。

## 1. 计数（Round597 末）

- 起始：verified 915 / partial 78 / analysis_only 4625 / out_of_scope 751 / untouched 0。
- **结束：verified 961 / partial 88 / analysis_only 4569 / out_of_scope 751 / untouched 0**（总 6369）。
  - +46 verified：batch S 4、T 5、U 5、V 8、W 8、X 8、Y 8；+10 partial（S 4、T 3、U 3）。
  - bugfix-old 不改计数（修的都是已 verified 函数的旧 helper）。
- `cargo test --workspace` **5666 passed / 0 failed**（5592 + 69 new module tests + 5 bugfix tests；log `build/recon/agent_round597/lead/cargo_test_workspace_final.log`）。
- 新模块（crates/nfs4-engine/src/，lib.rs 各 +1 `pub mod`）：`retail_dump_align597_s.rs`(11 tests)、`_t.rs`(7)、`_u.rs`(14)、`_v.rs`(9)、`_w.rs`(8)、`_x.rs`(10)、`_y.rs`(10)。各 `build/recon/agent_round597/batch_*/ledger_rows.json` 已由 `build/recon/agent_round597/lead/apply_ledger_rows.py` 合入；修了 5 处 bracket-paren 误认 markdown 链接（ledger 607/5378/5437 + HANDOFF_ROUND596 line 32）。
- 注意：`*.full.bin` 是范围打包稀疏 dump，VA 必须经 `*.full.bin.ranges.json` 映射（各子代均已按此读取）。

## 2. 新 verified（46）

### batch S（4 verified / 4 partial）
- `sub_4200A0`：7/7 7C3CE4/7C3CE8/7C3CF4/5CEA5C=0,5AEBF8=1,5ADCE8=32,5CEA70=[2,2,2,2,2,1,2]；5CEA90 字符串 game10/game4/game1/game7/game11/menu3/game4.asf（长度 27/26/26/26/27/26/26）与 choice→filename 一致；420084 跳表 7 项。相机分支 7C3CE4==1 未取（静态核对）。
- `sub_4414E0`：6 份 race/pause 的 660DF0 对象表相同（31 指针；kinds1..24 live obj[0]=kind,+4=0x661D98,byte+6=1,+0x138=0；+0xE0 仅 kind1,2,10=1,2,1；25..31 零模板），660E30(20 项)/660EC8(5 项)偶 dword 状态表，dialog 三表全 0；跳表 441480 24 项+handler 目标逐项。
- `sub_52F810`：6 份 898B40 的 29 个三元组 [3*i]=0 尾词非 0，29..31 全 0；89A338=0,5C3998=0,8287C0=8→gated 469170 跳过；pairfinal 尾部精确 29 对；dialog 全表 0。
- `sub_450EC0`：5B0718=[1,2,2,2,2,1,1,40]，5B0734 大小表，5B076C→FILE* 7/7；7C4B80=67BE74[0]=1 不 resync；class6 缓冲首词 3..11(0x150)、class5 2..11(108B)、class2 [1,1] (12B) 用真实记录 find（key7→idx4 等）；反编译 4536F0 实参实为 (a1,v10,a5)。
- partial：`sub_517680`（89A34C 消息表 id 0x21..0x28 偏移+文本，-106 width=1024 余640；但 7/7 8528C4=0 且 852860 全零 → sprintf/481E40 输出未观测；530080(a2) 是误标，实为常量 id）；`sub_55DB00`（9EDAF0→32×104B 记录全 kind=0；活跃 slot0/4，flags=1,+0x2C=0x55CEC0；+0x40 链表头=0→56E3A0 NULL；kind0 eval 可跑）；`sub_54D640`（7/7 5C4308/5C430C/5C4310/5C4304/byte_5C4284=0，5C39B0=1,5C6240=0x40,5C6244 heap 指针；flags=0x205；alt-provider 不可达；*a2/*a3/*a4 栈局部无观测）；`sub_537B20`（729284=[1,1,1,1,1,0,1] 仅 dialog 开函数体；4 次 537F30 寄存器/颜色按汇编（0xFF727EB3/0xFF000000 各 4 次）；dialog scratch f32 355/233/233/387 白/白非本函数第4 tuple → strip 输出未直接观测）。

### batch T（5 verified / 3 partial）
- `sub_4E4F10`：7/7 8AF1B0/2D0/090 三 live 48B 块 count=0,cs!=0,flag=1,head=0,tail=0（reset 后态）；另 5 caller 全局 NULL；0x4E4F6A 机器码证明 545B30 传当前节点（Hex-Rays a2 误标）。
- `sub_47F250`：5B482C 99×20B 表 7 份逐 dword 相同；tracks→0x5B4742、speedoList→0x5B4602、tachList→0x5B4610；终止项/缺失 key/a1 NULL 返 NULL；speedo/tach i16 数组核对。
- `sub_4A4F40`：7 份 dump×8 racer 槽 racer+0x1E8→112B record→+0x14 car id→68A094[id]+16 全对；例 10→Lamborghini Diablo SV、7→Ferrari F50、6→Ferrari 550 Maranello。
- `sub_4A4E90`：racer+0x1E8 在 6 份 race dump 为槽号 0..7（dialog 全 0）；7 个 dump 的 8×112B record+0 名字逐状态重排，56/56 槽名字（含 NUL）一致。
- `sub_546ED0`：10 call site 全 EAX=1；pairfinal 8 组 racer+8 position 减 road-node origin，24 个 f32 按位相等（误差 0）；如 racer0 bits=[0xBFCE2700,0xBF1C7E50,0xBFF5A6C0]。
- partial：`sub_522F70`（8287C8=1 软件渲染门 7/7；1600 桶全 0、829058 qword=0；pairfinal 418/gstatecheck 429/inputlive 432/inputlive2 445 个 type-3 节点；min/max/inv 与 f32 公式一致；门=1 未观测排序桶）；`sub_488490`（*0x5B2740=0x6C11B4；manager count+132=0,head+212=0,sel+140=0,arr+224=0 空头 early-return；dialog 姊妹+216 链 4 节点验证指针追踪；+212 非空未观测）；`sub_413EF0`（33B 包装 `31 C9 31 D2 31 C0 E8 46 F6 FF FF`=sub_413550(0,0,0,a1)；7/7 5AEBF4=1 但 5CCB94=0、87EE74=0、bank=−1 → 语音路由未动态观测）。

### batch U（5 verified / 3 partial）
- `sub_5057A0`：7/7 dword_5BE94C=5BE950=5BE954=−1；30B 全同；三条 `89 15 <abs>` 操作数即此三地址。
- `sub_4902F0`：7/7 dword_729450=0；15B 全同（`31 d2 89 15 50 94 72 00`）。
- `sub_42CE90`：39 槽表活动项：pairfinal/gstatecheck/gstatecheck2 5 槽、inputlive/inputlive2 4 槽、pause 仅 (12,0x4a0,0)；handle 满足 *(0x9EF3B8+100*(h&31))==h；mode0 系数 6000/8000/10000/4850 复算 record[7]>>16 音量字节可达（pairfinal slot4 vol16 → (v15*6000)>>14, v15∈{44,45,46}；gstatecheck2 slot7 vol11→唯一 v15=19）。
- `sub_4F4590`：gstatecheck/gstatecheck2/pause 各 8 racer：+216==*(64F1A4+84*node+4) 8 值、+124..132==(0,1,0)、+248/+252==node/node>>3、+468=+472=1；gstatecheck racer0 a4.x=−2.498752 vs +416 previous_lateral_offset=−2.5（Δ0.001248，8 racer max 0.002707）；basis^T*a4 重建位置残差 max 5.02e-4。
- `sub_4DDF90`：6 份 race dump 相同：rect [76.5,4.5,526.5,391.5]、81A578/580/588=[198.0,301.5,193.5]、81A5D8/E0/E8/F8=[54,132,84,60]；由 7CB4AC raw rect [0,0,558,396] 经 [+76.5,+4.5,−31.5,−4.5] 与 3840/640 公式逐位；dialog 640×480 全 0 未运行。
- partial：`sub_46EB20`（7/7 68844C..+0x300 全 0、689488 全 0、741CC4=0xFFFFFFFF、741CD4/D8 全 0xFFFFFFFF → 无设备绑定，函数体未运行）；`sub_4481B0`（7/7 常量 0.25/1.5/0x3BAAAAAB(1/192)/3.5/3.0/0.125、8287C0=8 正确；目标表全 0 且 6760F4=0≠9E6D54 → 初始化未运行）；`sub_525210`（7/7 87EE80=0、87EE5C/74/44/6C[0..2]=0、87EE7C=0、87F318=0、两队列 87EE94/87F0D4 各 24 dword 全 0；**更正：0x525231 cmp [87EE80],0; je 是跳进处理体不是早退** → 本 7 份 dump 中未调用/未入队）。

### batch V（8 verified）
- `sub_4EDF60`：pairfinal 8 racer car_paint_color→live racer+0xA20/24/28 HSV 逐字相等：`[198,207,210,128]→(139,14,210)` 等；含 `(h+0x80)>>8` 舍入。
- `sub_448FC0`：五 dump 7C4CF0=0,7C4BF4=0,65A9D0=1087,f32 1.5@0x67612C,f32 0.5@0x593131,853B58=1/0/0/1/1；8 racer node 1065..1086、flags 5,11..11、pitch bits；VRoad dot 使 sub_439AB0=false；model 断言新 node [1071..1080,1083,1086,2,5] 及 vertical bits。**修正：mode3 被 401770 阻断时返回 BOOL 1 而非 a1**。
- `sub_5751A0`：五 dump 5C397C=128→wait12/window25，tick 4066/3960/3962/4527/4527，A11E70 全 0；代码字节 0x5751C2=83f931；修正截止式为 `tick+timeout/5`。
- `sub_452C20`：表注册 5B0734=[40,168,12,8880,172,108,336]、5B0718=[1,2,2,2,2,1,1]，名称 Trophy/TierDef/CircDef；dump FILE 缓冲实测 11 条 TierDef 与 CircDef class/count 表；修正 `sub_453090(&v3)` 实为 v3[1]。
- `sub_519300`：853B94→56 条、853B90→36 条列表逐字匹配；priority 非降序；第4 dword stale pad 各异；插 priority30 落 A index36、priority6 落 B index1。
- `sub_4B92C0`：state.json f32 位型 9 个（light.rho=0x3E19999A, gamma=0x3F7B9DCF, hud.scale_x=0x40900000, racer speed…）；10 组精确输出位型；五 dump 5AA268 为 f64 −1.0、代码阈值字节 0x4B92D6/0x4B932C。
- `sub_4530B0`：5B0734[3]=0x22B0=8880；7C4B80=1,7C4CE0=1、pairfinal 5B21E4→0x69F44C 的 +116>>16=0；TierDef row2 [3,4,5]、CircDef row3 class0/count4；首空槽规则。
- `sub_566348`：A11230[0] 五对象：count=300,cursor 136/126/126/192/192,remaining 120/…/121,bytes_left 176400×3/177884×2,bytes_done 608/1156/692/912/480,callback 0x549D64；bytes_left==循环剩余项 size 和 五 dump 全成立。
- 缺口：Trophy.CDB/Tiers.CDB 行不在任何 dump（FILE 缓冲 count=0，仅残留 [5,1,172]）；448FC0/5751A0/519300/4B92C0/566348 为 dump 前状态/常量+纯模型推演。

### batch W（8 verified）
- `sub_489130`：dialog 6D70CC count=2、row array 67E4D78=[0,1]、row head 67E4EE0；子链 67E4EC0→…→67E4E60("$13800",flags=1)；替换时释放旧文本 67E4F48；flags=0 的 cell 不释放，a5=1 后 flags=1。
- `sub_538170`：七 dump 8AA5BC=1933/1914/1915/1917/1915/2327/3468、9E6D54=4066/3960/3962/4527/4527/2328/5712、7274F4=0 及三函数指针；5 race+pause zero-spin，dialog 2327+2>2328 需一次 catch-up。
- `sub_4884E0`：dialog +216 链 6D70CC→686B378("Circuit")→686B2E8("Status")→686B2B8("Entry Fee")→686B288("Purse")；pause +216=0。
- `sub_5553A0`：dialog 729290=0x0321D740 SHPI 324 条目；tag 直方图 {0x7D:218,0x7E:37,0x7B:59,0x78:10}；59 个 0x7B 条目一跳至 0x2A(43)/0x29(16)，265 个 delta=0 返回 null。
- `sub_4516E0`：5B0734[7]=[0x28,0xA8,0xC,0x22B0,0xAC,0x6C,0x150]；Trophy 172B dump 镜像 67966C={5,1,172,…}；cursor0 直接返回 0；loader4 cursor1 EOF 重置；Players dump record1 0x1C39B8 首 dword=1→true,cursor=2。
- `sub_472780`：23 loaded car id（0..22 非零，23..49 零）；5944D8/DC/E0 均 "car"，5944E4=""；各区间返回对应指针。
- `sub_510890`：pairfinal dump 08D7DBB8 VIV 镜像（BIGF，27 entries，dataStart=0x200），ocareng.bnk=(0x2A2CC8,0xE940)、careng.bnk=(0x2B58D8,0x106DD8) 等；basename 29B 截断与 stricmp 查找已断言。
- `sub_472720`：5B2D80/5B26B4 样例值、0x5B2D80−0x5B26B4=4*435、B[500]==A[65]=0x5945E5、B[507]=0x594634、B[599]=0xFF1A7C6B；loaded id 返回 handle+0x110（如 0x052EF880→0x052EF990）。

### batch X（8 verified）
- `sub_4F2830`：7/7 823DFC=0、823E00=0、823E18 head 8 dwords 0 → 返回 −1；44B stride（11 dwords）。
- `sub_41C500`：7/7 5CCF3C=0；65A9D0=[1087×5,0,1087]；544B lookup 6 份相同 sha256 5ee587fe…、sum 37440、max 84；max==flt_5CCF38(84.0 bits 0x42A80000；dialog 0.0)；64.0 flag 分支未观测。
- `sub_41AFD0`：memset 0x5CCE74 len 0xB4 + 0x5CCE2C len 0x48；sub_4199F0 模型复现 6/6 race/pause dump 的 18 dwords bit-exact，a1=racer[5,4,7,6,4,6]；sub_4198E0 counter heads [1,1,−3]/[1,−3,−3] 复现。
- `sub_4EFF00`：list head/tail 823C94/98：pairfinal 418 节点→tail 0x05F4B40C tailnext=0；gstatecheck 429；inputlive 240 但 tailnext=0x35F3538（pre-termination 432 节点 stale chain）；inputlive2 445；gc2/dialog/pause (0,0)。
- `sub_56DE80`：每 dump 恰 3 节点（21/21）shape [0,2,0,0,0x56DDA0,0,CS]；pairfinal 9EDAF8→CS 0xB40F20、0x52EE0E8→0xB40EC0、0x52EE104→0xB40EA0；CS [FFFFFFFF,FFFFFFFF,0,0,0,020007D0]；9E6CA8=1 7/7。
- `sub_47F2E0`：99 项表 0x5B482C 7/7 字节相同；99 counts 和 586；tracks=19(301..319)、cars=22、opcars=21、multUserGrid=3。
- `sub_5378D0`（relay）：57B 8 参 relay，call rel32@0x2E→0x537150，ret 0x10；共享 4×32B scratch 5C2EBC=(3648,2016),(3840,2016),(3840,2160),(3648,2160) 6 race dumps，dialog (355,201)..(387,233)，u=0x3F7FFF00/v=0x37800080/color=FFFFFFFF；caveat：scratch 被 siblings 共享，flag=0 与 pairfinal hi_y=2040 矛盾 → flags 未归因。
- `sub_52C380`：7/7 741404[0..5]=0，bank0 order [−1,0,…]，entry0 +684=0，741414=0，caller-cached 72AF20=0 → 返回 0。

### batch Y（8 verified）
- `sub_4690D0`：7 份 9E8008 = vulkana base + _THRASH_talloc@20 RVA（0x71A60/0x721D0/0x717D0），9E8004=tupdate；44B 函数体一致，ret 0x14。
- `sub_538150`：7/7 8287C0=8→bit0=0 走 5344E0 分支；8287C8=1；9E7FDC=window、9E8010=clearwindow。
- `sub_548640`：7/7 5C39B0=1、5C3958=1；30B 保存/清零/恢复；8 个直接 call 点前均 `BA 10 00 00 00`（EDX=0x10）。
- `sub_5663E4`：A11230[0]=9E6FC4[0] 对象+0x3C0，[1..31]=0；+0x14 pending=608/1156/692/912/480/1100/724；+0x20=0x549D80、+0x1C=0x549D64。**Hex-Rays callback(a3) 误译：实际 call [ecx+0x20] 前无 push，__usercall 接收 EAX=index,EDX=amount,ECX=entry。**
- `sub_5469D0`：IAT 0x58F634=KERNEL32!SetEvent；pool event handles=0xBA0/0xB04×4/0xACC/0xAD4；timer handles=0xDB8/0xD1C×4/0xCF0/0xD40；实际函数长 29B（旧 ledger 16B 只覆盖 nop padding）。
- `sub_5699A0`：7/7 函数体 `52 89 C2 FF 12 5A C3`；vsscanf_ prologue 在 +6/+11 载入 cget_string_=0x54D9C0/uncget_string_=0x54D9EC。
- `sub_54F8C0`：7/7 hWnd@0x9EDAA8=0x00260594/0x00ED0200/0x004F068A/0x08F105FE/0x03AE074C/0x027F0CEE/0x0CEB0750，均非零且互异。
- `sub_545940`：7/7 9E6FC4[0] 前 16B header=[0x424D,0x3329C,…]，*(u32*)(ptr−12)=0x3329C=209564。

## 3. 旧 helper 修复（bugfix-old，commit `2cf04ef9` cherry-pick `cb8436fd`；+5 tests，workspace 5597 时）

- `retail_align_batch221::sub_4ee210_hsv`：q/t 16.16 乘积改 round-half-up `(p>>16)+((p>>15)&1)`（asm 0x4EE315..19 shl/shr/adc）；旧断言 [213,255,255,0]→[253,0,255,0]；新测试 18 唯一 dump 行 96/96（旧 floor 69/96）。
- `retail_state_ops156::sub_54afb0`：删 Hex-Rays return v1 误读；enabled 时 sub_564F18 结果 ≥0→0，<0→1；disabled→−10；旧断言 (true,8)→0；pairfinal 32 槽 dump 表测试（10 活跃→0，22 无效→1）。
- `retail_state_ops39::sub_535480`：输出改两个 u16（u16@+0/u16@+2），旧模型把第二字段当 u32；新测试 43 项 R596_8ACEC8_XY 全量 + 负索引 (0,0)。
- `retail_align_batch186::sub_489410_register`：删除错误 existed 查重门/旧长度返回值；新 Sub489410Table 按 1+columns 个 12B 分配、重建 index array、成功返回1并写 count−1、失败返回0状态不变。
- `retail_state_ops25::sub_43c660`：删除臆造 has_lane 保护，返回 Option<u32>；null 槽→None；旧断言改 Option；dump 常量 7C4BEC=0,661950=[0x65B030,0],inner0=0x661D98→Some(0x661D98)。
- `retail_align_batch255::sub_545990_round`：补 max(size,8) clamp（asm 0x5459ba..cb；与 r594 一致）；新断言 0→8,7→8,8→8,956→960。
- 核实未改：retail_align_batch160::sub_473180 已是未对齐 dword@806+2*a2>>16（加 23 条 dump 记录测试）；retail_align_batch181::sub_51a360_clip_args 正确（加 4 条 dump 记录测试）；retail_align_batch219::sub_4d2960_edges 首 quad 边界一致（加交叉断言）；retail_state_ops20::sub_4fbba0 表全 0 无判别力未改。
- 6 个旧 helper 无生产默认调用者；clippy exit 0。

## 4. 下一批（自动继续）
1. 继续从 4569 analysis_only 按 callers ≤7 选批。
2. 继续 capture_plan：R593-D sun-facing（4CCCF0、4E41B0）；R593-E Hot Pursuit（4D8050、430450）；509BE0 near 公式对齐（已有 R593-B 捕获数据）；853B74/7C4BE4==2 post-race results overlay。
3. 其它 lossy sketch 清理；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
