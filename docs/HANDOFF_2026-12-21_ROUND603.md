# Round 603 交接：8 批 ×8 = 64 个 analysis_only（41 verified / 23 partial）→ verified 1193 / partial 200

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `0c7029b5`。本轮 8 子代：batch AC–AJ（各 8 函数，共 64 个）。

## 1. 计数（Round603 末）

- 起始：verified 1152 / partial 177 / analysis_only 4289 / out_of_scope 751 / untouched 0。
- **结束：verified 1193 / partial 200 / analysis_only 4225 / out_of_scope 751 / untouched 0**（总 6369）。
  - +41 verified：AC 4、AD 6、AE 7、AF 8、AG 5、AH 2、AI 6、AJ 3 = 41。
  - +23 partial：AC 4、AD 2、AE 1、AF 0、AG 3、AH 6、AI 2、AJ 5 = 23。
- `cargo test --workspace` **6109 passed / 0 failed**（6033 + 76 new module tests；log `build/recon/agent_round603/lead/cargo_test_workspace_final.log`）。
- 新模块（crates/nfs4-engine/src/，lib.rs 各 +1 `pub mod`）：`retail_dump_align603_ac.rs`(9 tests)、`_ad.rs`(9)、`_ae.rs`+`_ae_consts.rs`(9)、`_af.rs`+`_af_consts.rs`(9)、`_ag.rs`(8)、`_ah.rs`+`_ah_consts.rs`(13)、`_ai.rs`(9)、`_aj.rs`(10)。各 `build/recon/agent_round603/*/ledger_rows.json` 已由 `build/recon/agent_round603/lead/apply_ledger_rows.py` 合入；batch_ac 的 ledger_rows.json 是 GBK 已转 UTF-8；修了 1 处 bracket-paren 误认 markdown 链接。

## 2. 新 verified（41）

### batch AC（4 verified / 4 partial）
- `sub_488C00`：dialog dump 11 个存活 HUD 文本对象（vtable+0x34=0x5B5930 模板），+0xDC 行表 *(p+0x10)=15；4 个 b11&2!=0 → 90/295/261/295，7 个 b11&2==0 → +14 → 208/208/69/69/199/99/113。
- `sub_471EE0`：7/7 dword_68A224 非 0（pairfinal 0x052EF880、gstatecheck 0x0295F880、gstatecheck2 0x02A0F880、inputlive 0x0297F880、inputlive2 0x0295F880、dialog 0x0295F880、pause 0x028DF880）；23 节点链表 == dword_68A094[0..23]，68A090=23。
- `sub_5470E0`：pairfinal raw dump 8 racer 的 fwd/right/up vec3（+0x4C/+0x34/+0x40）；点积与 f64 参考最大误差 2.68e-8；f32 位型精确匹配，如 fwd0·fwd0=0x3F7FF962；count=8 many-loop 8 f32 bits 全匹配。
- `sub_569020`：7/7 的 5C4470/5C44A8 56B 块经 568FF0 组成 112B 缓冲；a1+0x38→5C44A8 回写 7/7 与 dump 逐字节一致；5C39B0 仍 1（EDX push/pop 恢复），5C6864=0x574090。
- partial：`sub_557510`（7/7 5C5794=0；0x9EC374/0x9EC358 两队列 0x50B 全 0（+8 头=0、+24 lock=0）；仅禁用分支，启用排空循环未触发）；`sub_56F930`（7/7 网络 gate 0（5C5794=0、5C5798=0、5C5790=400）；未确认存活分派对象；机器码偏移 6..9 `83 78 34 00`、50..52 `ff 56 24` 已断言）；`sub_55E220`（7/7 0x5AAEBC="ATH0" 唯一 1 次、20 条 modem 结果串均不含 '|'；无实际带 | 的 AT 拨号串输入闭环）；`sub_574CD0`（7/7 "ATH0"、5C397C=128 → probe 12/dial 256/5C78A0 初值 32；9E6D54=[4066,3960,3962,4527,4527,2328,5712]，end tick=[4322,4216,4218,4783,4783,2584,5968]；20 结果串/编号表；probe 返回值未直接观测）。

### batch AD（6 verified / 2 partial）
- `sub_469100`：7/7 dword_9E7FB8→vulkana.dll `_THRASH_treset@0`；7/7 目标 79B，+0x42 `B8 01 00 00 00`（mov eax,1）后 ret → 首次轮询返回 1；poll 最多 9 次。
- `sub_46C900`：7/7 dword_687B98[0..6]=[46AFA0,46AC50,46BB20,46C720,46B370,46C7F0]，项6=0；arena base/cursor 链 17/2/2/17/17/0/17 节点共 72，type0=66/type5=6，链尾 0。
- `sub_411890`：7/7 (5CCE98,5CCE9C,5CCEA0) 只取 0/−30，5CCE9C 全 7 为 0；dialog 三元组全 0；reset replay 得 [0,0,0]。
- `sub_4A17F0`：7/7 23 objects @68A094 非空、[23..49] 全 0；7×23=161 个 obj+0x378&4 全 0 → obj+0x110；名称 7/7 为 BMW5,BZ3R,…,KNOC，低分支 +0x315=Bmw5,…；格式串 \SH%s.qfs 等。
- `sub_4B9290`：118 个 slider struct（6 dump×18 + dialog×10，callback@+0x44=4BC880），字段 8C/8E/94/96 全 0，f112 bits 3DCCCCCD/3F800000/3F03060C；6 dump 16×(−4)+(−41)+(−21)，dialog 8×(−2)+(−59)+(−30)。**旧 ledger 的 truncation 是错的：0x546C28=_CHP=rint（ties-even），−41×0.511811=−20.984→−21（trunc 得 −20）**。
- `sub_511210`：7/7 829060=0；6/7 829064/68/6C=689510/689514/689518（race 4×0x16D/0x1CC/0，pause 0x153/0x1D0/0）；dialog 特例 0 而 DI=(0x167,0xCA,1)；fSwap/vtable/method、max 0xF00/0x870、5C3A10=0x4EC6F0 均入断言。
- partial：`sub_54C3A0`（合法 SHPI/GIMX 容器 7 dump 共 570 entries/629 attachment headers（dialog 324/383），hist 0x29=16,0x2A=43,0x78=10,0x7B=59,0x7D=218,0x7E=37；0x6F text 附件命中 0→walk 返 None；0x6F→+8 正分支仅合成）；`sub_45F2B0`（7/7 word_681714=0 且 dword_681718=0；无 dirty=1 快照，不能观测立即后态）。

### batch AE（7 verified / 1 partial）
- `sub_451030`：class0 5B0718[0]=1、5B0734[0]=40；off_5B076C[0]=0x679650→FILE*=0x5C45BE；文件缓冲起始记录 [1,"River",…,0x46C35000]，key=1,ordinal=0 命中。
- `sub_487810`：7/7 727524=20；markers 2394..2413；45 行显示模式表重建的 20 槽环逐 dword 一致；slot3=[4,1280,720,32,1] 证实 Hex-Rays 的 `3w==4h` 在字节中是死比较。
- `sub_475E20`：68A15C 为 23 项置换；68A094 23 非零车槽；50×4 组合查表全与 dump +0x39C dword 一致（1→225000、39→800000、33→50000）。
- `sub_47FC70`：36B 有符号比较立即数 0x20/0xFF；7/7 5B7618=1、726D10=0、726D0C=0、726CF0=5；全边界值断言。
- `sub_568FF0`：7/7 5C4470 起 28 dword 全录；两块各 14 dword 复制，固定字段 A[7]=96272、B[0]=0x57494E44、B[10]=1280 等。
- `sub_5669F0`：7/7 byte_825710 路径、IAT [0x58F5B4]、caller 串/默认值；5 个环境变量 7/7 缺失；0x825D54=1、0x828798=0。
- `sub_4728B0`：7/7 23 个车对象指针均满足 ptr+0x3AC；+940 三 dword 位型对齐（obj0 f32 0.9/0.70772326/2.39，误差<1e-6）。
- partial：`sub_551040`（7/7 默认对象 0x9ED650 +0x43C/+0x440/+0x448..0x457=0；无 live 非空 handle）。

### batch AF（8 verified）
- `sub_54CE60`：IAT 0x58F4C4 在 KERNEL32；格式串 c:\%02d 等；OS 返回值未入 dump（caveat）。
- `sub_54AFF0`：**32 次循环（EDX+=0x64，末 0xC80）不是 3200**；7/7 表预测终值 [0,0,0,0,0,−8,−8]。
- `sub_551790`：IAT 0x58F4E8 在 KERNEL32；格式串 c:\T%02x、SaveData\DB\Trophy.CDB；OS 返回值未入 dump（caveat）。
- `sub_54B2D0`：0x9EF370=1 7/7→sub_54B2EC(this,0)；5CF090=[43,41,41,42,41,16,40]；20B stack request 结果不在 dump。
- `sub_42E8A0`：6 项 0x5CF348 表 7/7 全 0。
- `sub_505380`：0x828798=0→false，下游 0x8B0F9C=0。
- `sub_54D970`：**第二次调用传 a1（不是 a2）**；0x512E40 的 empty path/provider-null 给 a1=0→0。
- `sub_5121A0`：`mov eax,1`，9 个直接 call site。

### batch AG（5 verified / 3 partial）
- `sub_4E95F0`：7/7 9E6D54=[4066,3960,3962,4527,4527,2328,5712]，821558=[1869,1847,1851,1851,1851,2213,3402]，差=[2197,2113,2111,2676,2676,115,2310] 全 0<diff<5120；pairfinal 9E6D54=4066==input.menu.tick_ms。
- `sub_52F9A0`：pause 898B30==898B34=0x402CCCCD；pairfinal 898B34 bits 0x40900000==hud.scale_x 4.5。
- `sub_547C96`：11B 广播 BL 后落入 547CA1；6 调用点 (len,val)=(4,FF),(6,FF),(4,0),(6,FF),(4,0),(6,FF)；rel32 全指 0x547C96。
- `sub_517490`：7/7 853638=0（518CD0 置1/518750 清0）。
- `sub_564704`：单字节 0x92 xchg edx,eax 落入 564705 qword 拷贝；7/7 5C44A8 56B 逐字节回环；4 wrapper 计数缩放 56→28/112/168/224。
- partial：`sub_52F9B0`（7/7 898B2C=0、898B28==898B34；pause 898B30=898B34=898B28=0x402CCCCD(2.7)；mode!=0 分支未观测）；`sub_5542E0`（wrapper ECX=0 调 554240；7/7 free=40 链40/active=0/5C4518=1）；`sub_54CA10`（eax=0x5C44A8 jmp 54CA40；7/7 5C4470 == 54CA30(null) 拷贝，5C3994=0，非空 56B 拷贝路径未观测）。

### batch AH（2 verified / 6 partial）
- `sub_564868`：7/7 1B=0x92（xchg edx,eax）直落 388B 8 字节对齐 memcpy body（SHA 2639c811…）；4 caller thunk ×1/2/3/4；0x599000 起 768B rdata 逐字节断言。
- `sub_5649F0`：同构 1B=0x92，直落 247B 4 字节对齐 memcpy body（SHA cbd7b49f…）；thunk ×1/2/3/4。
- partial：`sub_4E3610`（常量 0x3C23D70A(0.01)/0x41400000(12)/0x40A00000(5)/0x3D4CCCCD(0.05) 7/7；7 份 viewport 如 pairfinal [0,3840,120,2040,1,1920,1020]；sample_count 0/25/50/75/100→12/9/6/3/3；真实调用参数/矩阵未观测）；`sub_48F190`（68DB30=[9,9,9,9,9,47,9]、7166B4=[106,…,1085,106]；pairfinal starts [0,14,25,32,40,58,72,84,97] 及 9 菜单名；dialog 47 菜单名；header item type==菜单序号）；`sub_50C580`（48/48 racer byte504=[5,11…] 无 0x20 位、+1772/+1892/+1524/+1644 全 0；681DD8=0、7C4CF8=0 → hits=0 返回 a2 原值）；`sub_53B610`（7/7 [8AF554,540,544,548,54C,53C] 全 0、8AF08C→8AF088 值 0、82651C=0 → 8AF548==0 早退返回 0）；`sub_556A60`（9EC2F0=[1,1,1,1,1,1,0]、9EC2EC=[0,0x105340,0,0x10534,0x10534,0x10534000,0x414D000]→前 6 份 ClearBits、pause ZeroHeader；v17=0 走 6 次 fallback，尾 16 次 56F480）；`sub_52A5A0`（5C3928/2C=640/480、825D44=0；slot0..2 byte+4 race=84 else 0、v[5]=[2,0,0]、v49=3640889、v50=v51=96；中心 (224,144)/(272,192)；36 个 16×16 瓦片；pairfinal (3222,14570)+3640889→(3277,50979) 与 inputlive 三槽逐项相等）。

### batch AI（6 verified / 2 partial）
- `sub_50C200`：7/7 gate 7C4CF8=0（这些帧不执行），但 dump 代码 oracle 280/280；14 个真实 tinted racer 用例（pairfinal r6 node1083 sums[21,21,3]→0xFF151503；r7 [38,38,6]→0xFF262606 等）；Group133 8 lights/Group135 2 lights，kind13 rgb 0xFFE0E027。**caveat：verified 依据 dump-code oracle + 真实 dump racer 输入（gate 0 在 7 份快照）**。
- `sub_490950`：state ptr 0x68c870（6 dumps）/0x68c8d0（dialog）；x=[0,0,0,0,0,41,0]，y=100，word26=word28=100，word24=0(dialog 41)；scan→word26=[1,1,1,1,1,3,1]（oracle 停 0x490570）。
- `sub_52D470`：7/7 live STRM（pairfinal 0x536f964）：a1=21,a2=1,a4=1,a5=0x32098，required=6612，pool 198340；header ptr 链 + pairfinal nodes[1..20]/seg/entry init 全匹配。
- `sub_51A710`：mode list count 44 7/7；current mode [18,18,18,18,18,1,18]；8539A4 40B == mode[cur]（mode18 3840x2160/mode1 640x480）；dialog 853A90==8539F0[0..8]，853A00=[0,0,640,480]；pairfinal 853A00=[0,120,3840,1920]；仅 same-mode 分支观测。
- `sub_41DA90`：46/48 speed_mps bits <0x418F0CB3；10 gate-passers（inputlive 1..4、inputlive2 1..6）v11=[1085,1086,1,5]/[1085,1085,3,5,6,12]，v9>0.5，VRoad rows i68=i72=1 f56=f60=4.0/4.5 mask 0x7c0/0x7f0→全 0；oracle 56/56。
- `sub_4D0760`：448/448 oracle；仅 inputlive2 (6,7)=−121,(7,6)=121 非零；gap column 0 in 6 race dumps；ticks [[512,559],[512,466],[512,468],[512,669],[512,674],[0,0],[512,470]]。
- partial：`sub_4BAAA0`（无 live tuning-slider 对象；gate 729284=[1,1,1,1,1,0,1]。**修正 scale 语义：真实代码 0x4babed..fa = sign_extend(low16(trunc(width*scale)))，不是 product>>16；oracle width=1988,scale=1000→21920**）；`sub_49EE90`（gate=0 仅 dialog；无持久 text-layout 输出；常量 5B8468=1.0、597999=14.0 7/7）。

### batch AJ（3 verified / 5 partial）
- `sub_53E520`：7/7 dump dword_8B11E8[0..288]=4265+i 24×12 grid；两个 12×12 pass replay 精确。
- `sub_4CB1B0`：gstatecheck2 round593 Unicorn probe after-4CA730 9 f32 + v79 bits 0x3F11D83A → v69/v72 102/102 f32 bit-exact；常量 8.0/16.0。
- `sub_549400`：7/7 CPUID globals family6 model7 step1 "GenuineIntel" tier 5。
- partial：`sub_51B210`（7/7 selector/gates 全 0）；`sub_44F530`（7/7 82651C=0、67616C=0、7C4B30="River"）；`sub_550E30`（7/7 *0x9ED650=0 → vtable 不可达）；`sub_43B500`（6/7 mask=1 early return；pairfinal Unicorn replay of 43BE50 3/3 calls return a1 + point unchanged；loop 未观测）；`sub_476730`（7/7 68AB0C=0 rows all zero）。

## 3. 下一批（自动继续）
1. 继续从 4225 analysis_only 按 callers ≤3 选批。
2. capture_plan 剩余：post-race results overlay（853B74/7C4BE4==2 → 511320→51EEA0→51E990）；4D8050/430450 自然态仍全 0。
3. 其它 lossy sketch；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
