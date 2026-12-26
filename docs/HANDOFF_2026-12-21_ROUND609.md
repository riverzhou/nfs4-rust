# Round 609 交接：8 批 ×8 = 64 个 analysis_only（44 verified / 20 partial）+ 共享 toolkit / 绝对引用扫描 / 磁盘清理 → verified 1483 / partial 294

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `24aeaf19`。本轮 8 子代：batch BY–CF（各 8 函数，共 64 个）。

## 1. 计数（Round609 末）

- 起始：verified 1439 / partial 274 / analysis_only 3905 / out_of_scope 751 / untouched 0。
- **结束：verified 1483 / partial 294 / analysis_only 3841 / out_of_scope 751 / untouched 0**（总 6369）。
  - +44 verified：BY 5、BZ 3、CA 3、CB 5、CC 5、CD 7、CE 8、CF 8 = 44。
  - +20 partial：BY 3、BZ 5、CA 5、CB 3、CC 3、CD 1 = 20。
- `cargo test --workspace` **6570 passed / 0 failed**（6486 + 84 new module tests；log `build/recon/agent_round609/lead/cargo_test_workspace_final.log`）。
- 新模块（crates/nfs4-engine/src/，lib.rs 各 +1 `pub mod`）：`retail_dump_align609_by.rs`(17 tests)、`_bz.rs`(11)、`_ca.rs`(11)、`_cb.rs`(9)、`_cc.rs`(9)、`_cd.rs`(9)、`_ce.rs`(9)、`_cf.rs`(9)。各 ledger_rows 已合入；修了 5 处 bracket-paren 误认 markdown 链接。

## 2. 本轮新增的基础设施（效率 + 磁盘）

### 2.1 共享 toolkit `tools/research/dump_align_kit.py`（commit `c9f5ceaf`）
- 统一 7 份 sparse dump 的 ranges 映射读取（`Dump.read/u32/...`）、`code_pin(ea,size)`（7/7 SHA-256/FNV64）、`row()` + `validate_rows()`（verified 必须 dump token + 数字、禁 MAE/SSIM/参考图/截图/drift/pixel）+ `write_ledger()`。后续子代 `import dump_align_kit as kit`，不再每批复制 dumpread/verify 模板（Round609 的 CA/CC/CF 已开始用）。
- **下一轮（610）起分层批量**：T0 ≤64 B → 每子代 24–32 个；T1 65–256 B → 12–16；T2 ≥257 B → 6–8；子代只跑定向 test，workspace 全量由 lead 跑；不再每批 clippy。

### 2.2 绝对引用扫描（`docs/data/abs_refs_round609.json`，`build/recon/agent_round609/lead/scan_abs_refs.py`）
- 在 7 份 dump 的全部映射内存（代码+数据，任意字节偏移）按字节扫 3905 个 analysis_only 的 u32 绝对地址：
  - **2050 个**至少有一处绝对引用（vtable/回调/指针表）→ 其中 callers==0 的 1134 个是间接可达。
  - **1855 个**零绝对引用：其中 callers>0 的 1633 个（直接 call 可达），callers==0 的 **222 个**（死代码候选，最低优先级，未改状态）。
  - callers 分布对照：0→1356（absref true 1134 / false 222）、1→2016（true 737/false 1279）、2→533（true 179/false 354）。

### 2.3 磁盘清理（用户指出 D: 满）
- 删了 131 个旧 `build/tmp/wt_round*_target`（约 574 GB）、`build/recon/cargo_targets`（106 GB）、`target/debug/incremental`（39.5 GB）、`target/tmp/retail*` 旧副本 33 个（16 GB）、131 个已合并旧 worktree（13 GB）。D: 由 100%（剩 9.5 GB）→ **剩 ~654 GB**。
- **以后每轮结束即删**：`build/tmp/wt_roundNNN_*_target`、已合并的 `build/tmp/wt_roundNNN_*` worktree（`git worktree remove --force` + prune）、target/tmp 旧副本。不要留 per-round target dirs 过夜。
- 子代注意：并发/磁盘满时曾出现 `nfs4-engine (lib test) 1 previous error` 的假失败；重跑即过。CB 提示新建 target dir 若默认增量链接报 anon LLVM 符号未解析，用 `CARGO_INCREMENTAL=0`。

## 3. 新 verified（44）

### batch BY（5 verified / 3 partial）
- `sub_4B8DE0`：7 dump 共 335 个 widget oracle（pairfinal 51+dialog 29 唯一）；count 表 [5,5,7,5,5,5]；729284=[1,1,1,1,1,0,1]；pairfinal 0x693B74 group2 base(224,130)→i0 (0x82,0xE0,0xE8,0x10)；dialog 0x6C1A74 旧表→i0 (0x8A,0xC,0,0)。
- `sub_4EBC00`：dialog 4 张记录数组 14 条（3+5+3+3），kind 4/10/30/32 槽位与 dump 一致；合成 kind 6/9/20/22/32 + has24 全覆盖。
- `sub_4C2030`：7/7 7C3C04=6308、7C3D1C=8287C0=8、741D70=0、7C4BF4=0、5AEBFC=7C3D00 (0x64 / dialog,pause 0x61)；oracle 7/7 + 6 合成分支。
- `sub_548A20`：7/7 9E6D00=512000、9E6D34=5C397C=128、uPeriod=1、5C39C0=0x54D5F0、5C3A8C=0；oracle 成功路径 + clamp/fail 合成。
- `sub_54DF20`：controller 260/256 × scancode 0..299 × 7 dump；32 个非零映射；其他 controller 0。
- partial：`sub_4209D0`（7/7 7C3CE4=0 早退返回 eax；规划体仅合成 7C3CE4=1 oracle 覆盖 6 条 play 命令）；`sub_402050`（8 racer flags [5,11×7]、v7[15]=0、v7[25]=0、v8=0；选择循环仅 synthetic v7 + 真实 racer 位置覆盖（选 0x663340，距离 178.855/164.592））；`sub_550A80`（7/7 ctx[271]=0、5C398C=0、5C4384=1、ctx[1121]=1；成功/失败分支合成 oracle；ctx[1126]!=0 尾段未建模）。

### batch BZ（3 verified / 5 partial）
- `sub_53A9F0`：7/7 文本 id [557,123,88,124]、enabled [1,0,0,0]、flags [1,1,0,0]；oracle 复现 4 次 4609B0 调用；6 组补丁分支一致。
- `sub_54F6F0`：7/7 9ED650 +0x14=640/+0x18=480/+0x1C=0/+0x461=1/+0x460=0/+0x464=0、5C4374=0；oracle 三场景 20B entry [640,480,0,0,1]、[…,0x17,0x20200006]、[9,7,0xAA,2,0x06100001] 全等。
- `sub_420C30`：7/7 729284=[1,1,1,1,1,0,1]、5CEA70=[2,2,2,2,2,1,2]、5ADCF0=0xFFFFFFFF 等；oracle 主路径 7/7 ret=−1，分支（5CEB94=5→ret 0/state 6、tick 0→ret 128、stopped→5CEA70=0、4213C0/4209D0 调用）全与 Rust 一致。
- partial：`sub_464200`（7/7 7C4B40=10、5B251C+8=0x40、7C4CDC=0；oracle 选项 7/8↔9/10 分支、v12=7→text 0x157、byte 0x41；UI 子函数 stub）；`sub_4A3E20`（7/7 741404=0、7C4C3A=0；表 5B8868=[10,8,6,…]、5B87F8=[30,25,20,16,12,8,4,0]；oracle 合成 active racer 验证 30/25/20、14/10/8、12/9/7、10/8/6）；`sub_528200`（dump 计数 [0,1,1,30,5,1,1,1,1,1,1,1,2,3,15,1]、8287C0=8、flt_59EF71=0.5f；7/7 5474D8 RNG 状态逐 word 相等；5277D0 stub）；`sub_4AD680`（字符串 opcars/owned/(AAA)/(AA)/(A)/(B)、679588 32B 全 0；oracle opcars→−3、owned→0、class 0..3 标签、text id 756..759、fade 0.3f）；`sub_54A150`（7/7 9EF370=1、9E6FC4[0]!=0、[1..31]=0→slot 1、9E7044=0；oracle 80B 记录 20 word 与 a6=1/0 两路径、写 9E6FC4[1]）。

### batch CA（3 verified / 5 partial）
- `sub_567610`：7/7 entry0 dword0=0x401、chunk=0x4000、pending=0；entry0 pos/max 7 份 0x68000/0x2eccf4、0x64000/0x383ae0、0x64000/0x41dea4、0x7e000/0x3c8c44、0x7e000/0x472984、0x96000/0x3db5cc、0x6c000/0x383ae0；Unicorn 执行 dump 原体：req 0x4001→eax=0x4001、writes=[0x4000,1]；997 重试 sleeps=1；错误5 eax=0；req 0x300000→eax=0x300000、192 次写；pending!=0 夹紧 max−pos=0x284cf4 模型断言。
- `sub_506490`：Q16 插值纯算术，Unicorn 用 dump pairfinal racer0/1 velocity 位型 + a3/a4=0x661D98+0xA2C/0xA34 对 7 权重（0/0x4000/0x8000/0xC000/0x10000/0x1234/0xFFFF）全匹配；w=0x4000 out6=[−19663,16042,−17421,−17082]、out7=[1049666057,1044637499,1051669856]、ret=0x0FAD78A5；round16(x)=((i64)x+0x8000)>>16 精确匹配。
- `sub_4497D0`：7/7 常量 0.08/0.4/0.2f/0.015625f/2π（0x401921FB2C756DAF）与 racer 表 8 指针 0x661D98..0x666964（步长 0xAD4）；Unicorn 对 pairfinal 8 racer×4 slot=32 组求值，Rust 模型 ret/*a3 位型 ≤2 ULP；racer0 slot0 ret=0x3E4CCCD5、*a3=0x3E20E039。**a2<2 路径取 3×3 乘积的第 3 行（下标 6..8）做 dot，不是第 1 行**。
- partial：`sub_540E30`（7/7 8B0F8C=4、5C37DE=0x23F80、8B0FA0 仅 dialog=1；8B0FA4 5 份=4 / dialog+pause=0；8B0F7C=[1,1,1,1,1,0,0]、8B0F80=[133,139,136,140,151,0,70]；分配 112B + 槽(0x60,5)(0x68,5)(0x64,260)(0x6c,260) 已断言；子调用未执行）；`sub_409300`（6/7 5CBCD4=[1<<0..1<<10]、5CBD1C=0x80（dialog 0）；跳表 0x4092D4 7 项、0x4092F0 4 项；7/7 681DD4=681DD8=0、7C4CA0=0）；`sub_442AB0`（7/7 7C4D04=2、5B31D4=1、68A090=0x17→v14=22；7C4BF4/7C4BEC=0、7C4B40=10；菜单计数 13/15 且 0 个 CAR 项；颜色 0xFF34F9D5/0xFF1A7C6B、掩码 0x7E/0x80）；`sub_553E20`（7/7 9E9510!=0、pending=[2976,2820,2820,2820,2820,2764,2772]、+4/+8=0；空闲链 +0x1c count=40、flags=3、head−tail=1560；3 活动链全空）；`sub_47C2C0`（7/7 68C638=68C634=68C620=0；tick=[4066,3960,3962,4527,4527,2328,5712]；6/7 853B90/853B94 非 0；count=0 时 count=1/alloc=24、stride=64、data offset=4、fallback 0x2F3 已断言）。

### batch CB（5 verified / 3 partial）
- `sub_407FD0`：6/7 661A64=8、661AC8 8 个真实对象、65A9D0=1087；角度→分数 pairfinal [2178,1981,1984,1987,1990,1993,1996,1999] 等，最大对象 0，v11=0x5CB588；dialog 661A64=0→动作3 两次；Unicorn oracle（真实 41C9C0）7/7 捕获 (5,0,0x5CB588,100,0)+(3,0,0,0,0)，a1+0x330 触发 4153D0。
- `sub_429D70`：7/7 oracle 5AEBF0=4、5CF020 8×853B64(512)、5CF087=64、5CF094=0、5CF08C=0xFFFFFFFF、5CF088=stub、5AEBFC/00=7C3D00/04、7C4D30=0xC0、探针 [0x13,0x26,0x24,0x24,0x2E,0x11] 返回 1；dump 直接观测 5CF020/5CF000/5CF040/5CECC0/C8/D0/5CEFF8 全部一致（dialog 853B64=0）。
- `sub_45FE20`：7/7 681720=0、两 10B 模板全 0、4 颜色 word 全 0→y=615；mode1 (w1,w2)=(270,374)，mode0=(119,223)；5374F0 quad (615,w1,w2,615) 颜色 0xFF0851BD×2。
- `sub_4EA5E0`：7/7 826568=1→slot0；7C4D3C=0、826510=0、7C4B30="River"、7C4B50=0x80D2CFC6、7C4B48=1；oracle 真实 4FBBA0/4734F0/472920/473580/4735D0/54D020→60B 记录 7/7 完全一致（slot0、River、byte793=16、Lamborghini Diablo SV、7B3..=c6cfd280、7B7=1）。
- `sub_575C60`：7/7 A11EEC=0、A11EAC[16]=0、5C79A8=0、5C79B0=0→索引15、返回15；CreateEventA 两次→record[10]/[147]、record[1]=handle；SetCommTimeouts ptr+8=25；5C79A8=1、5C79B0=0x1001D000、A11EB0[15]=记录指针。
- partial：`sub_55C610`（7/7 5C3908=1、5C3988=1→2、返回原 a1；合成 gate=7 用 dump A1133C 调色板 a2=8,a3=8→words [0,0x242424,…,0xFFFFFF]、word430=0、word432=15）；`sub_533370`（7/7 9E801C=[0x71291130,0x734E1890×4,0x73200EA0×2]、9E8004=[0x71291BB0,0x734E2320×4,0x73201920×2]、5C2EAC=0x89A350；全内存扫 About magic 0x33444658/0x33444632 只命中代码，结构体缺失）；`sub_4B4420`（7/7 flt_59885A=0x3E4CCCCD(0.2f)、qword_829058=0、IsTable[49..58]=0x38；8 脚本对象 count=[15,15,15,15,15,16,15,15] 全部 0 个 S 项；合成把脚本0第2项 T→S 得 stack=[2,102,16711680,0x3F800000]）。

### batch CC（5 verified / 3 partial）
- `sub_506720`：pairfinal 6 个动画关键帧 Q14 四元数→Q16 矩阵；Unicorn 执行 dump 原码 6/6 与 Rust 公式逐 i32 相等；6 份游戏 dump 四元数字节相同。
- `sub_46F430`：7/7 设备对象/vtable 存在，5B2C04=[0,4,8,12,16,20,24,28,0]；真实 eacsnd 对象 get 路径：a3=0 时通道 0..5→0、6..8→−1；a3=1 时 0..5→100、6..8→−1。
- `sub_50DC00`：6 dump×8 racer：47/48 与 *(u32*)(racer+0x98C) 完全相等；pairfinal racer0 顶点色 [0xff414683,0xff8d95d9,0xff868cc0,0xff6b70a5]→0xff6f75b0；唯一不匹配 inputlive racer1。
- `sub_4FF350`：Unicorn 在 pairfinal racer0 执行原码得 +0x434=0xb00f935b、+0x43c=0x3e2128d3，Rust double-double dot 精确复现；15/48 存值匹配（零速度行）；48/48 清 4 字段=0。
- `sub_54A2E0`：队列 cap=20；dialog entry1 [0x201,0x200,0xffffffff,0xffffffff,0,…,0] == 初始化器；Unicorn mode2 回放 eax=0x200,count=2,counter=0x200；gate 返回 −10/−8/−13。
- partial：`sub_406D70`（7/7 681DD8=681DD4=0（AI 对象数组空，未调用）；常量位型 + VRoad[1065] + Unicorn main/else 回放（0x3f1c726e / 0x3eb2ffe2））；`sub_4A1670`（7/7 档案对话框 6 条本地化字符串（A8/1EF/1EC/1EE/2FD/32F）与 pre-state 7C4BF4=0、72B6E4..FC=0、7C4B30="River"；未调用）；`sub_448E60`（48/48 racer gate=false，例 pairfinal racer0 +0x80=0x3f7ffab4、+0x1d8=1、+0x1dc=0；只观测到 else +0x92C=0）。

### batch CD（7 verified / 1 partial）
- `sub_4E94A0`：7/7 825D44=0/8287C0=8/5C3AAC=5→"Data\Movies\NFStitle.mad"、level 3、flags [0,0]、v20=0/v19=1、8 调用序。
- `sub_474640`：7/7 68A090=23/5B31D4=1→22 次循环；真实 474540 等跑通，返回 13、counts [13,2,5,4,2]、13 指针、5 次 qsort_。
- `sub_5563F0`：9EF370=1/table count 1(dialog 2)/span 22050；a1=0→[3,0,0,0]，a1=256→pairfinal [2,9039,119074,8027]（7 份各值入测）。
- `sub_4A2A20`：7/7 21 PB 槽，13 可用（PB00..PB12）、PB13..PB20 flag 0x80；weights bits/车名指针全部对齐；72B820=1 与 0.1 clamp 也验证。
- `sub_47D370`：7/7 68C810=0/82650C=1、5B3898/5B38B8 8 项表；idx0..7×word 0/1 共 16 oracle 例 flags 对齐（widget 查找 47EE80 为 stub，dump 68DB34 表无 MAIN_* 行）。
- `sub_53B330`：代码立即数 250/500/375/125、三色 0xFF009200/0xFF929200/0xFF920000；a4 扫描 1..6 次调用，dump 布局 a1=4/a2=126 例也验证。
- `sub_40AC30`：7/7 853B5C=559/466/468/669/674/0/470、5CC88C=0x5CC70C(dialog 0)；真实 409FE0 池，"MBT"→624,634,734 kind 2,1,2；9 个 dump 字符串链全对齐。
- partial：`sub_5256A0`（7/7 87EE4C/87EE44/87EE5C/87F314/87F318[0..4] 全 0，仅 early-exit 为 dump 原态；活跃/fade 分支用 dump 代码字节 + dump 全局（7C3D08=100/97、5AEC04=1）+ 内存补丁 voice 槽 oracle 对齐（rate 98/62/0、vol 12））。

### batch CE（8 verified）
- `sub_465DD0`：7/7 active=[1,1,1]、labels=[234,235,236]、strings empty；oracle v8=0..3 得 active/selected/ids/标题，labels=[2633,2634,2635]。
- `sub_540AC0`：7/7 728CD4..E4=0；oracle alloc sizes [112,5,5,260,260]、字段 0x60/0x68/0x64/0x6C、free 顺序 [1,2,3,4,0]、ret=1。
- `sub_52DFB0`：7/7 STRM magic=0x4D525453、state=2、v15；真代码 oracle：state 2→0、v15→0、req0 state 2→4、walk processed [121,121,121,122,122,119,120]、mismatch=0。
- `sub_513070`：7/7 7C4BE8=[0x22E,0,0,0x29C,0x2A1,0,0]（gate 3/7 true）；oracle 82909C=853B5C、82A5CC=2、82AE94=853B5C、path="SaveData\replay.rp4"、快照 6308B 偏移 0xFE0 覆盖为 2。
- `sub_565598`：7/7 48 活跃槽全部 x==tx && y==ty→0 步；oracle 受控状态 3 步到 (13,18)、dest 0x9F0420/24/28。
- `sub_534C50`：pairfinal dump 0x061F2DD0 16×16 565 缓冲（tag 0x78、12 个零 word）；oracle a2=1 FNV64=0x3F8893983CD28116、a2=0 FNV64=0xC457DE0F290A8116、tag→0x7E。
- `sub_51B750`：7/7 7C4BEC=0、dims 3840×2160（dialog 640×480）、stride 0x20；oracle counter 0→2、路径 SaveData\NfsHS_01/02.tga、9E7FC0 参数 (0,0,3840,2160,4676)。**pause 快照 0x0051B750 入口 5 字节为 E9 AF 82 D1 0B（jmp 0x0C233A04 inline hook），SHA 与其余 6 份不同；按 6/7 clean code pin 记录，oracle 在 6 份干净 dump 上运行**。
- `sub_55BCF0`：7/7 flags=1（dialog=5）、value=2、ab1=1、state=1；oracle state→7、cb→0x55BB30、b87=2、ab7=2、dialog b84=1、ret=0。

### batch CF（8 verified）
- `sub_471AB0`：7/7 68A22C attrs 0x2010/0x10、68A258 cFileName "PP91"、hFind=0；字符串 "*.*"/"."/".."；oracle 以 dump FindFileData 回填 FindFirstFileA → 返回 0x68A258。
- `sub_491AA0`：7/7 72939C→0x68C870，w16>>16=0(dialog 41)、w18>>16=100、w1a=100；68DB34 行 0..12 非 0、回调 0x4ACA30；oracle 7/7：12 次回调、8ADBF4/8ADBF8 (1,0)→(0,1)、返回 0；dialog 41 起 18 次回调。
- `sub_52A2D0`：7/7 8981C4 槽0 count 5/6 cap6，keys 2666..3222；oracle stub 0x53E370 跑 12 组 now：pairfinal now=2666 调用 eax=1,edx=4,ecx=2,ebx=2,stack=[103100584,96,96,2]，后 count=4、keys/values 逐字一致。
- `sub_53D060`：7/7 a1 0x852E98 全 0、852E34=0、852EDC/E0/E4=0、7C4B48=1、7C4B50=0x80D2CFC6；haystack "Lamborghini Diablo SV"；oracle 7/7 返回 1（bit2 处失配）。
- `sub_4C2870`：7/7 676170=0、676188=0、7C4CE0=1、7C4B80[0]=1；dump 缓冲 Tiers=[7,1,8880,0]、Trophy=[5,1,172,0]；oracle stub 4536F0 回放记录，7/7 返回 0x5B9C68，调用序 (3,1)(3,2)(3,1)(3,2)(4,1)(4,2)。
- `sub_55E6C0`：7/7 9EEB54..80 12 dword 全 0、5C799C=0；oracle 仅调用 546790(1000)+58CEB2(0) 返回 0；非 0 关停分支未观测（合成断言）。
- `sub_4EFF50`：7/7 链长 418/429/0/240/445/0/0，828FD8 起点与 after 逐 dump 对上（每节点+0x120）；inputlive 0x823C98=0x35F34B4 正是第239节点 next，清 0 后只复制 240；首/末节点 33 dword 复制逐字一致，FNV64 0x8AA011630E625252。
- `sub_438DE0`：43ADC0(0)=1065→k=133；6 份可观测 dump 半径 500/100；oracle 6×136 a2 结果与 Rust membership+cull+距离比较全一致（ones 11/11/4/11/11/9）；dialog 655B94=0 不可观测。

## 4. 下一批（自动继续）
1. **Round 610 起切换分层批量**：T0 ≤64 B（1211 个）每子代 24–32 个；用 `tools/research/dump_align_kit.py`；子代只跑定向 test。
2. capture_plan 剩余：post-race results overlay（853B74/7C4BE4==2 → 511320→51EEA0→51E990）；4D8050/430450 自然态仍全 0。
3. 其它 lossy sketch（sub_51a530_select 4:3 过滤 vs live 补丁、sub_527c90_upgrade f64）；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
