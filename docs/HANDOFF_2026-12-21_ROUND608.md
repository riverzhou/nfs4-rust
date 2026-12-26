# Round 608 交接：8 批 ×8 = 64 个 analysis_only（44 verified / 20 partial）+ sub_40D2E0 舍入修正（truncate）→ verified 1439 / partial 274

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `cf1d6799`。本轮 8 子代：batch BQ–BX（各 8 函数，共 64 个）。

## 1. 计数（Round608 末）

- 起始：verified 1395 / partial 254 / analysis_only 3969 / out_of_scope 751 / untouched 0。
- **结束：verified 1439 / partial 274 / analysis_only 3905 / out_of_scope 751 / untouched 0**（总 6369）。
  - +44 verified：BQ 5、BR 7、BS 5、BT 4、BU 5、BV 8、BW 6、BX 4 = 44。
  - +20 partial：BQ 3、BR 1、BS 3、BT 4、BU 3、BW 2、BX 4 = 20。
- `cargo test --workspace` **6486 passed / 0 failed**（6406 + 80 new module tests；log `build/recon/agent_round608/lead/cargo_test_workspace_final.log`）。
- 新模块（crates/nfs4-engine/src/，lib.rs 各 +1 `pub mod`）：`retail_dump_align608_bq.rs`(10 tests)、`_br.rs`(13)、`_bs.rs`(12)、`_bt.rs`(9)、`_bu.rs`(8)、`_bv.rs`(9)、`_bw.rs`(10)、`_bx.rs`(9)。各 `build/recon/agent_round608/*/ledger_rows.json` 已由 `build/recon/agent_round608/lead/apply_ledger_rows.py` 合入；doc-links 通过。

## 2. 关键修正：sub_40D2E0 `_CHP` 是 truncate 不是 rint（commit `718af545`）

- Round608 batch BU 用 dump 代码 oracle 证实：0x546C28 把 x87 CW 高字节改 0x1f → CW=0x1F7F，**RC bits10-11=11 = 截断（向零）**。
- pairfinal racer1：v13=2052.9052734375_f32 (0x45004E7C) → oracle v9=**2052**（非 2053）。
- 已改 `retail_align_upgrade34::sub_40d2e0_upgrade` 三处 `.round_ties_even() as i32` → `.trunc() as i32`，doc 注释同步；模块 26 tests 仍全过。`sub_481530` 的两个 fistp 前也用同一 helper（新模块已用 trunc）。这是继 Round604 sub_4B9290 之后第二处 `_CHP` 舍入纠正。

## 3. 新 verified（44）

### batch BQ（5 verified / 3 partial）
- `sub_538CD0`：7/7 dump oracle 四边形 128B 逐位对齐；3840x2160 / dialog 640x480；729284=[1,1,1,1,1,0,1] 的两条 z/w 路径；state_calls=[(1,0)]。
- `sub_4BB080`：7/7 widget 0x693B74（dialog 0x6C1A74），scale bits 0x3C23D70A；a3=0→+112=0x3F333333,+166=0x32,+174=0x16；a3=1→+116=0x3F333333,+182=0x46,+190=0x66；clamp/negative/old-word 用例。
- `sub_490620`：7/7 菜单 0x68C870（dialog 0x68C8D0）：current 100→8（dialog→16）、saved=100、d24/d26 after 值、490290(0) 返回 0x5A。
- `sub_46CFD0`：7/7 顶点 128B 逐位对齐；dialog dx=355,dy=−1，pause dx=332,dy=−1，normal dx=365,dy=0；flags、UV、state_call=(1,0)/(1,4142)。
- `sub_536A40`：7/7 存储 5C2EBC 矩形 3648..3840 × 2016..2160（dialog 355..387 × 201..233）；oracle 7/7 对齐；4 份 dump stored flags=0 为陈旧状态（已注明）。
- partial：`sub_4E9F60`（7/7 82651C=0,82650C=1,826518=0,826568=1；oracle 调用序列 4F1F70→4FBBA0(0)→4C1A50→4734F0(10)→472920(10)→4EA5E0(1)→4EA750(1) 返回 1；其余分支未建模）；`sub_5611B0`（7/7 oracle：字面 "engine"→6 字节；fmt "%s"+arg "Version: %s"→11 字节，均返回 0；仅 literal+裸 %s）；`sub_42AA20`（7/7 5AEBF4=1,7C4BEC=0；槽 5CF098 f0 六份 [0,1,2]、dialog [0,0xFFFFFFFF,0xFFFFFFFF]；修正 disasm 条件为 7C4BEC==1 && a2!=1 → scareng；文件 I/O/fallback 未建模）。

### batch BR（7 verified / 1 partial）
- `sub_417260`：7/7 code pin；853B58=[1,0,0,1,1,0,0]；gate=0 的 3×8 racers oracle 返回 1 且 0x900 字节不变；pairfinal racer0 speed 0x41049BF5→0x411CE677（448C20 后 0x4104E677，sub_439AB0=0，+1.5），vel=row1065*84.0=[0x4285E000,0xC1280000,0xC23FA000]，+1cc/+1d0/+470=0x100；合成 heading 8 例一致。
- `sub_43F860`：7/7 pin；65A9D0=1087、flt_592ACE=3.0；row1080 两分支 bits 0xC1C35C68,0x407B16C0,0x41C9BBE0 / 0xC1E9DC68,0x407B16C0,0x4197BBE0；96 次 oracle 全位同；bucket 探针 22 例一致。
- `sub_40EBA0`：6 dumps×8 racers=48 oracle；5CCB30 等常量逐位记录；pairfinal racer0→+0x428=0x3B9A25BA,+0x430=0xC1240000,+0x2E0=0xBD0074C5；+0x430 全同，其余 ulp≤2（实测最大 1 ulp）。
- `sub_45AB20`：pairfinal racer0 +0x20=0x44CB2000(1625.0)、+0x24=0x3A2151C3、+0x34 3×3 常量；5 栈探针 q14/q58 全 ulp≤2（vecA(10,0,0),vecB(0,0,1)→q58=0xB86655AD,0x39B01123,0x3826B296）。
- `sub_537530`：37 oracle case；窗口 3840×1920/3840×2160/640×480，bounds x 0..3840、y 120..2040/0..2160/0..480；flags 1/2/4/8/16/6/9；ret 0x0101/0x0808/0x0909/0x0606/0x1010 全对。
- `sub_564B1C`：32 voices；pairfinal count=2→sel [18,19] handle 0x652、count=5→18..22、count=33→−9；dialog count=2→[17,18] handle 0x251；10 case + 选后 voice 字段全过。
- `sub_444420`：6 dumps×8 racers flags 1/2；初值 [8,8,7,1,7,0,0,1,0]→racer0 [9,9,7,2,7,0,0,2,0]、racer1 [9,9,8,1,8,0,0,1,0]；flags byte 5/11；合成 flags 4→18、8→34、15→63、same_id+mode2→133；name LDIA/FF50/FM50/P911/BMW5。
- partial：`sub_45F990`（7/7 7C4BEC=0<2；7/7 oracle（49F990 打桩）仅一次调用 EAX=0x681898,EDX=0x21C,ECX=0,EBX=3,栈 0/−7104 后返回 0；HUD 主体 7 份 dump 从未进入）。

### batch BS（5 verified / 3 partial）
- `sub_4D12C0`：6 live 0x5BA5D4 quads 由 dump rect 逐位复现（bounds 0x81154C=[76.5,4.5,526.5,391.5]，a11 states 4314/4315）。
- `sub_4026B0`：18 oracle branches（0x41E00000/0x41600000/0x41411DF1/0xC11D5AC4/0x41D67DBA 等），49 live racer parent ptrs 0。
- `sub_4B8900`：jump table 13 entries；kind3/8 key 0xA71CCCE5%3=1→[5,6,7,8]，kind9/10/13 row0，kinds1/2/11/12→[149,170,30,40]。
- `sub_40BDF0`：seat→timer [0,0,1,6,8,0,0,0,0,0]，timer→seat [0,0,0,0,0,0,3,0,4,0]，flags 0xFF→0xFB/0xFD，arrays swapped。
- `sub_4ED0E0`：6 dumps×18 regions×1649 rows all no-op（flag&0x3E0=0）；patched row0 0x3F5+sel[2]→ret1/flags0x95，+dist/distance1.0+0x400→ret5/flags0xB5。
- partial：`sub_45B200`（geometry gate only；45AB20/45AE10 tail 未建模）；`sub_553340`（token/advance oracle probes only；glyph/vertex callbacks stubbed）；`sub_520B90`（7/7 741404=0→3 header calls aligned；row loop 未触发）。

### batch BT（4 verified / 4 partial）
- `sub_46DB00`：7/7 68952C 34 dword 状态相同（[14]=0xFFFF,[15]=0,[16]=0x3F,[17]=0x4B,product "Wireless Link "，FNV64 0x458100E1B9219B36）；689448[0] 非 0；oracle 7 dump×7 输入仅 a1=0/16 返回 0x68952C。
- `sub_55CAA0`：7/7 bounds(0,0,640,480)、saved(640,480)、5C390C=1、5C4350≠0、5C3A10=0x4EC6F0；oracle 7×12 输入（clamp/scroll/saved/last_a4/tick 0x821B38|=a4）全等。
- `sub_565318`：7/7 28 项 handler 表+12 callback+4×3556B 对象头；oracle 288 组槽位网格全部等于 R608BT_565318_HANDLERS[slot]；a13=0x90000→0x80000；a11=0x33,a12=0x44,a15=0x32→header 01 33 44 32 33 44。
- `sub_4C2D70`：7 dump×8 记录=56 次选色写回与 dump 完全一致；12 HSV 探针逐 dword 相等；最佳距离 pairfinal rec0=47.127487、rec2=96.188805，f32 容差 2e−3。
- partial：`sub_56E660`（7/7 clip=0、5C448C=16、5C448E=1→入口门恒失败；565 加权分支 oracle probe 验证）；`sub_4BF420`（dump 分派表/0x4BEB20 常量 pin；无活控件对象；oracle 合成对象 probe 布局 row0..2=[20,30,20,12]/[20,50,25,12]/[20,75,30,12]）；`sub_4D4E80`（7/7 HUD entry[1]=[1,0,0],entry[12]=[1,1,1]，rect 行0=[0,5,342,374]、行1=[0,405,342,774]；oracle a1=0→(559,0)/(549,150)/(554,303)，a1=1/2→(159,0)/(149,150)/(154,303)；真实字体度量路径访问未映射 0x48000）；`sub_441D20`（7/7 825D84=0、state=0、phase step 0x3D000000、7C4B40=10、格式 "c:\\%02d"→入口门恒 0；oracle 置门=1 probe 15 组九态转移）。

### batch BU（5 verified / 3 partial）
- `sub_526B10`：6 dump×8 racer×2 caller tags=72 次 oracle；record 20-dword after 72/72 逐位一致；v23=2.4f32、+0x48=9.6f32(0x4119999A)、delta 72/72。
- `sub_481530`：7/7 rect=[127.5,225,352.5,415]；49F240 宽度 0（dialog 32）；v27=262、v31=640、v29=317（dialog 溢出 281/2 次 51A120）；counter 0→1、blink 12→13；dialog 537820 参数 313/275/1/7 一致。
- `sub_40D2E0`：6 dump×8 racer=48/48 v14/v8 bits、v9/v6、after 四字段与返回值一致；`_CHP` 截断（见 §2）。
- `sub_534040`：pairfinal 边界位型；journal 7404 quad/29616 顶点 oracle 直方图 {0:29000,8:588,4:24,16:4} 全等；draw0/1/6989/7163 与 8 个边界探针一致。
- `sub_408F00`：6 dump×8 racer×8 agent=384 次 oracle：407B10 收到 eax=a1、ecx=a2、edx=3、ebx=0、stack=[0,target,20,0]，384/384 target 与 wrap/半程/符号公式一致；错误路径也一致。
- partial：`sub_533770`（7/7 8287C0=8，调用者 gate &1==0 未真正调用；oracle 7×256 ARGB1555→ARGB 转换、bucket(13,7)=4、else flag 0x10）；`sub_5433D0`（7/7 8B1C18=0，853B24 仅 pause=1；7 次 oracle 均返 0 且不写 8C1648/4C/50；主投影循环未执行）；`sub_4764E0`（7/7 7C4CE0=1、7C4B80=1、5B0718=[1,2,2,2,2,1]、68AB04=0；a2=0 early return 0x12345678；空分支 [451120,451060,451090,451150,530080(0x194),545E80]；value 分支 19 调用）。

### batch BV（8 verified）
- `sub_4D6BF0`：rect12/13=(351,3282,459,3831)（6/7 dump；dialog 0），oracle 输出 top_y=3318/label_y=3763/number_y=3743/label_x=337。
- `sub_443370`：CE 值全 0、lo/hi 表给出归一化 bits [0,0x3F000000,0xBFFFFFFF,0xC0355558,0xBF000000,0,0]。
- `sub_5522A0`：用 dump 真对象（pairfinal 0x92D5F20：v2[4]=23,[5]=10,[6]=33,[8]=224,[9]=132,[16]=0x56C9B0；dialog 5B8490[0/1]）验证。
- `sub_548E2C`：7/7 hModule 非 0、17 全局=hModule+导出 RVA（_iSNDdllversion@0 前 5 字节 B8 05 00 12 00 = 1179653）。
- `sub_441A00`：pairfinal 槽 kind2 byte6=1 byte504=5 state684=0 byte1135=0 不触发，oracle 记录 441670/441840/4414E0(2,0)/43AEA0(65B030,65B044)。
- `sub_4C2440`：5C3AAC=5 8287C0=8→index4，dump 采集态 16 全局中 11 个与 oracle 一致，5 个（3C/4C/54/60/7274F4）被后续例程覆盖；7/7 代码 SHA 相同（0x4C2618 rel32 为运行时 detour，mask 后相同）。
- `sub_539A70`：行 tick526/pos(−82.2698,7.8173,65.0966)、853B5C=559、radius 0.5→79、511.5/65536→16（fistp 最近偶数）。
- `sub_4AA150`：dialog mode2 tick2328 last2327 levels 335..735→减5、other=19..118，pairfinal mode2 tick4066 last1933 无变化→mode0。

### batch BW（6 verified / 2 partial）
- `sub_4BAE50`：6/6 活动 dump 滑块 0x694894 step bits 0x3C23D70A、slot0 0x3F000000、callback 0x4EC040；oracle a3=0/1/2 words=[0,6,0xFFFA,0,0]/[0,0,0,6,0xFFFA]/全 0；metrics m3/m5=(12,0,−12,−6), m4/m6=(0,−12,−12,−6), m2=(12,−12,−24,−12)。
- `sub_540C10`：7/7 5BA1D0=[1,0,4,5,2,3,6,7],7C4CE4=0→T1_00..T1_03.mad；oracle 分配 (tag,size)=0x5A9C89/112,0x5A9C8A/5,0x5A9C8B/5,0x5A9C8C/260,0x5A9C8D/260，5 次释放，返回 0。
- `sub_4B48B0`：7/7 静态对象 0x66198C +0x50..+0x6c 八个 f32 全 0；常量 0.025/0.00625/0.004166667/±0.25/±0.30；oracle 全零对象跳过 4 次旋转调用、最终角度 0；合成探针位型 0x3B23D70A/0x3BA3D70A/0x3BF5C290/0x3C23D70A/0xB998EAD6 与 0x3903126E 全等。
- `sub_48C020`：7/7 7C4BEC=0 且 728B14..728B38 全 0；7C3D68 记录前置 [1,1,0,0,1×14,0x3F800000,x,2,2,4,0]（dialog/pause x=1，其余 x=0）；oracle a1=0/1 把 [0,1,4,5,6,7,9,12] 清 0，4DDF90 栈参 [0x3F800000,x,0]，返回 0x7C3D68。
- `sub_4EEE40`：6/6 FCE dump 头 a2=1649,a3=1244,a7=0x74A0,a8=0x1DD58,a71=18；pairfinal 0x5BAEB60 oracle 返回 18，输出 222644B，仅 974B 在 record+7 变化(0x85→0x05)，首记录指针 0x5BCE8F0/0x5BCE930/0x5BCE910，前 22 个 +20 dword 清 0；dialog 无有效 FCE 结构。
- `sub_516BC0`：7/7 7C4D38=4,7C4C9C=0,7C4CEC=2；oracle 返回 40，包前 9 字节 [4,0,0,0,4,2,1,0,7] 写 0x852830 并复制 0x853260，后置 7C4D04=1/7C4D10=0。
- partial：`sub_5723A0`（rasapi32 未加载、LoadLibrary/真实 hostname 不在 dump）；`sub_4661C0`（4510F0/472B20 与 466090/4660E0 实际返回值依赖菜单状态，oracle 用 stub）。

### batch BX（4 verified / 4 partial）
- `sub_490D60`：7/7 729288=0、菜单 word@+26=100、72939C=0x68C870/0x68C8D0；pairfinal_state.json tick559 与 gstate_frame1435_state.json tick452 的 input.menu.vkey=13/last_key=13→跳过 68DB34 回调，返回 0。
- `sub_43F2C0`：6/6 race dump kind7 pose @0x65BFD0：phase 0→step 0x3A83126F，counter 0→1→回绕 0（period=−1），amp bits 0x4099999A/0x3FCCCCCD/0x4099999A；Unicorn 执行 dump 原 x86 的 post 位置 bits 与 Rust 模型逐 bit 一致（pairfinal 0xC2A6D448/0x411E0AE9/0x4273B48B）。
- `sub_56D6E0`：7/7 byte_5C448C=16、dword_5C4754=0→RGB565 分支；palette FNV64 pairfinal=0x976B65FE69D5F894、dialog=0x380605553AC6C9B4；Unicorn 4096B 输出与 Rust 模型逐字节一致，输出 FNV64 pairfinal=0xCA468891C76E745F、dialog=0x67A8D7CCB17509A8。
- `sub_431550`：6/6 race dump 5E05B0=12（dialog=0），12 条记录 @0x5CF3B0 stride 548B；全部 fov 0x43080000=136.0、scale 0x3F48B43A=0.98f(0x3F7AE148)*0.8f(0x3F4CCCCD)；a2 word68/70=0；索引 265..313 与 index>>3 12/12×6 dump 成立。
- partial：`sub_461950`（7/7 7C4CF8=0,7C4CFC=0,681DD4=0,681DD8=0（调用者循环 0 次）；0x593B85 8B=0x4039000000000000(25.0)；哨兵 0xFF7F7F7F）；`sub_4F1C50`（7/7 823DFC=0→4F2830 返回 v14=−1→地址 0x823E1C+44*(−1)=0x823DF0 该字 7/7=0→跳过 557170 分支；9E6D54+7680 对齐）；`sub_55E930`（7/7 9EEB64/9EEB54/9EEB78/9EEB80/9EEB6C/9EEB70=0→空 TAPI 设备表返回 0）；`sub_4B45A0`（7/7 IsTable 0x5C4180 前 64B 一致（索引 49..58=0x38、59=0x0C），flt_59885E=0x3E4CCCCD=0.2f；未找到活跃脚本项数组）。

## 4. 下一批（自动继续）
1. 继续从 3905 analysis_only 按 callers ≤2 选批（余下更小函数）。
2. capture_plan 剩余：post-race results overlay（853B74/7C4BE4==2 → 511320→51EEA0→51E990）；4D8050/430450 自然态仍全 0。
3. 其它 lossy sketch（sub_51a530_select 4:3 过滤 vs live 补丁、sub_527c90_upgrade f64）；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
