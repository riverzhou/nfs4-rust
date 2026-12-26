# Round 604 交接：8 批 ×8 = 64 个 analysis_only（37 verified / 27 partial）+ sub_4B9290 舍入修正（truncate）→ verified 1230 / partial 227

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新采集。HEAD 前 `574de916`。本轮 8 子代：batch AK–AR（各 8 函数，共 64 个）。

## 1. 计数（Round604 末）

- 起始：verified 1193 / partial 200 / analysis_only 4225 / out_of_scope 751 / untouched 0。
- **结束：verified 1230 / partial 227 / analysis_only 4161 / out_of_scope 751 / untouched 0**（总 6369）。
  - +37 verified：AK 4、AL 3、AM 4、AN 6、AO 4、AP 4、AQ 7、AR 5 = 37。
  - +27 partial：AK 4、AL 5、AM 4、AN 2、AO 4、AP 4、AQ 1、AR 3 = 27。
- `cargo test --workspace` **6187 passed / 0 failed**（6109 + 78 new module tests；log `build/recon/agent_round604/lead/cargo_test_workspace_final.log`）。
- 新模块（crates/nfs4-engine/src/，lib.rs 各 +1 `pub mod`）：`retail_dump_align604_ak.rs`(9 tests)、`_al.rs`(10)、`_am.rs`(9)、`_an.rs`(10)、`_ao.rs`(10)、`_ap.rs`(9)、`_aq.rs`(9)、`_ar.rs`(12)。各 `build/recon/agent_round604/*/ledger_rows.json` 已由 `build/recon/agent_round604/lead/apply_ledger_rows.py` 合入；修了 2 处 bracket-paren 误认 markdown 链接。

## 2. 关键修正：sub_4B9290 舍入是 truncate 不是 rint（commit `4d08d19e`）

- Round603 batch AD 曾把 `0x546C28`（`_CHP`）当 rint/ties-even（−41×0.511811→−21）。Round604 batch AR 用 dump 代码 Unicorn oracle 证实是 **truncate（向零取整）**：
  - 0x546C28 字节：`fnstcw [esp]; mov byte [esp+1], 0x1F; fldcw; frndint; fldcw old` → CW=0x1F7F，**RC bits10-11 = 11 = truncate**。
  - pairfinal widget 0x6D11A4 +112=0x3F03060C(0.511811)，diff=−41 → **−20**（rint 得 −21）；0.75→−30；1.5→−61。
- 已修 `crates/nfs4-engine/src/retail_dump_align603_ad.rs`：`r603ad_4b9290` 改 `.trunc()`；测试改名 `r603ad_4b9290_slider_states_truncate_toward_zero`，6 dump 期望 `16×(-4)+(-41)+(-20)`，dialog `8×(-1)+(-59)+(-30)`；ledger `sub_4B9290` 行同步修正（semantics/evidence/test 名）。→ 1 处旧测试/ledger 语义被纠正。

## 3. 新 verified（37）

### batch AK（4 verified / 4 partial）
- `sub_52CF60`：7/7 stream head kind=2、head+0x124==stream+0x20、stream 名==head 名；oracle pairfinal 停止（+0x28 2→0），dialog 前进到 0x029DFBFC、+0x164 0x8C000→0 并调用 52D150。
- `sub_51A530`：7/7 mode count=44、5BEF98=[18,18,18,18,18,21,18]；**live dump 在 0x51A677 把 exe 的 4:3 je 补成 jmp**（0f84f6feffff→e9f7feffff90），三个调用点也被 hook；oracle pairfinal 3840/32 live=18，exe 原路径=12；dialog 640/16=21。**老 retail_align_batch241::sub_51a530_select 保留 4:3 过滤只符合 exe**（live dump 5BEF98=18 只能由补丁路径复现）。
- `sub_5211F0`：7/7 counts/occupancy 与门控 globals；6 race dump 5BF268==counts[0]−1；oracle pairfinal 写 player0 slot 25 → counts[0]=282、5BF268=281；dialog 门控返回 0。
- `sub_567440`：7/7 entry0 used=1,lock=4,chunk=0x4000,pos<size；oracle request=100000→eax=100000、7 reads、pos 425984→525984；request=0x7FFFFFFF 有符号溢出不夹取→162 reads、返回 2641140、pos=size。
- partial：`sub_527C90`（7/7 5BF4C4=30、flt_59EF15=20.0、jitter 6.0/−3.0、speed 0.25/0.75；粒子池 13/14 活跃但 descriptor 全 0x5C303C；oracle a5=19→28 spawn、20→30）；`sub_41F540`（7/7 7C3CE4=0 Windows mixer 分支未执行；825930=127、7C3CF0=100/97、channel0 +0x44=[78,78,78,78,78,75,0]；0xFFFF*100/127=51602、*97/127=50054）；`sub_44FC80`（7/7 6817F8=6817F0=0→limit −94、byte_7C4B30="River"；无 live 文本节点）；`sub_475C10`（7/7 hFindFile=0、cFileName="PP91"、attrs 0x2010/0x10、IsTable digit=0x38；P911/PP91 均被过滤）。
- 旧实现差异（未改）：`retail_align_upgrade46::sub_527c90_upgrade` 用 f64 截断预算且 spawn 后除数不对；真实是 f32 乘法 + fistp 最近偶数，除数 life>>1 与固定 3，[122]=rand%3。

### batch AL（3 verified / 5 partial）
- `sub_4F3FC0`：56 个真实 racer oracle，f32 max |err| 2.98e-8≤1e-7；mode==2 min5 7 个 oracle；发现入口 0x8256FC 拷贝是死代码，v18 实为 b0·(pos−origin)。
- `sub_53D190`：7/7 dump 产出同一 64B 包，byte35=0x14、byte37=0x64、byte31..34=C6CFD280，0xAA 初值→byte35=0xB4。
- `sub_57C7F0`：dump 257 项正弦表 + 920/920 oracle (ret,a2,a3) 全等；无 tag==1 真实调用边界已注明。
- partial：`sub_4FBBF0`（7/7 0 active slots；空路径+oracle 合成槽/模式 count=1/3/8）；`sub_47C4F0`（7/7 15 init dword 与 mode 全 0；oracle 0/1/2/3 模式+11 句柄+tail 调用）；`sub_443720`（7/7 7 默认 f32 全 0 + 7 CE_* 名；16 场景 lookup cascade）；`sub_47F730`（7/7 8 指针全 0；row0 mask 0x3F、scale 0x3C23D70A、gate [1,1,1,1,1,0,1]；oracle 合成 controller 命中 6 回调 0x47F6A0、未命中 0x4BC880）；`sub_5163F0`（7/7 队列状态全 0；16 条脚本 oracle 全等）。

### batch AM（4 verified / 4 partial）
- `sub_439880`：48 条 racer 四顶点平均 48/48 oracle；50DC00 合并后 47/48 等于 racer+2444 缓存（唯一 stale：inputlive racer1 0xFF6E73A7 vs 0xFF62679E）。
- `sub_56CA50`：288 次真实 dump ARGB 权重混合 oracle 全匹配 + 16 步 ramp。
- `sub_417100`：7/7 7C4CF0=0、853B58=[1,0,0,1,1,0,0]；48 条 delta_i16/saved block 全 0；24 restore + 24 disabled oracle；±99 restore / ±100 fallback；发现 0x7fa>>16==i16@0x7fc 且 node wrap 是死代码。
- `sub_4CE870`：7/7 19 全局相同且 (0,0) 调用不变返回 0；14 分支 oracle 全匹配。
- partial：`sub_4085C0`（7/7 661A7C=0 无 AI 候选→返 0；16 合成评分 oracle）；`sub_401940`（48/48 racer +0x5b4 已非零→early return；9 合成 attach oracle）；`sub_453800`（7 kind 表值+7/7 oracle 头写入匹配；7 记录 7/7 全 0 未执行）；`sub_556FD0`（7/7 5C5788=0/5C5784=0/5C397C=128→init 5C577C=13、返 0；无 live 网络条目）。

### batch AN（6 verified / 2 partial）
- `sub_4F48D0`：7/7 代码同哈希；5C3A30/34/38=[0,0,0]；oracle 对 476B 缓冲写 94 字节，+128=0x3F800000、+468/+472=1。
- `sub_4EDC50`：7/7 沿 9E801C 链得 renderer b12=1,b28=1→mode 3；oracle mode3 直传 9E8004(a1,a2,0)；强制 mode7 oracle 12 个 i16 转换与 alloc/upd/free 顺序一致。
- `sub_47A2D0`：7/7 UI 状态串 pause/main（≠Cr_show）、7C4B40=10、7C4B94=0；slot 0/10：472EA0=[0,0]、473090=[9,5]、4730C0=[8,4]；196 次 oracle 全返 1。
- `sub_4C0290`：7/7 741CC4=0xFFFFFFFF→oracle 返 0 且 741CC8=0；反汇编确认 4E0330 返回表地址 7C4770/7C4724；强制 menu/mode 378 次 oracle 与 dump 19/38 项表一致。
- `sub_4E5420`：7/7 8535E0=0、824444=0；oracle 21 次调用全在 a1==0||*a1==0 早退返 0。
- `sub_4EB210`：7/7 5BCFB0=[1,0,0,0,0]、8218B8 前 32B 全 0、5BD2DC[0]=0x59BAA5→空串；oracle a2!=0 字段 [0,300,0x8219E8,0,0]、a2==0 路径 \Data\Carp.txt + wb + 字段 [0,300,0xCCCCCCCC,0,0x10013000]。
- partial：`sub_46E4D0`（7/7 689448[1..15]=0、68952C[0]=1（&8=0）、689DB0=0；oracle dev0..19→[0..15,15,17,18,15]；payload 分支不可达）；`sub_455750`（7/7 687B98=0x46AFA0；oracle 560 组 flag 组合与模型一致；无 dump 活顶点标志字节）。

### batch AO（4 verified / 4 partial）
- `sub_41DE40`：6 dump 各 64 条记录；mask 31×0x7F0 + 33×0x3C0；Unicorn 384/384 返回 0，11 合成 mask 与位扫描一致。
- `sub_4153D0`：7/7 mode=0,level=0；两次 5474D8 后状态与 dump 模型逐 dword 相等；mod100 首轮 [33,21,43,2,77,44,58]、次轮 [72,13,43,46,66,67,75]；Unicorn 调用日志 7/7 复算一致。
- `sub_52DB50`：7/7 队列 magic 0x4D525453、+0x28=2、head id 2304/state 2（dialog 256）、counter 2304/2048；Unicorn 返新 id 2561（dialog 2306）。
- `sub_484A70`：7/7 gate 真、selector=0→0；7 项跳转表 [0x484AB2,0x484AC0,0x484ACE,0x484AEA,0x484ADC,0x484AF8,0x484B09]；selector=1..7 oracle 命中。
- partial：`sub_566710`（224 slot +5 只 0/2；分派 224/224 oracle 一致（211×57C980、13×57C7C0+565774）；状态头公式 205/224；type 1/3 未观测）；`sub_47A3F0`（7/7 屏幕名 pause/main ≠ Cr_show；68BFD4[0]=0,7C4B40=10,7C4B94=0）；`sub_41BC40`（7/7 5ACEA0 12B=[0,0x42C80000,0]；7C4CF0=0；无 a1 状态对象）；`sub_512770`（7/7 字符串 "rp4"、"%sreplay.%s"、"SaveData\\"；8295EC=0,82AE90=0，852538 长 0）。

### batch AP（4 verified / 4 partial）
- `sub_4E0360`：7/7 7C3E88[0]=1、record1=0、record0 名 "Wireless Link "、14 设备名串无子串匹配；oracle 7 dumps×{a1=0,1}=14 次事件序列一致。
- `sub_52A470`：7/7 槽0 (d5,d15,d16)=[2,2,2]、槽1/2 [0,1,1]、槽3 全 0；race 名 T6_02/T1_02/T4_01/T3_01.mad；dialog/pause 首字节 0 且余下 4_01.mad/3_01.mad 保留=失败分支只清 byte+4；前缀 Data\Movies\。
- `sub_41E9F0`：7/7 槽 active 全 0；6 race slot0 [0,−1,0,2,1,0]；5CD0A0 只有 7 描述符，table[7..13]==slot0；tick=853B5C=[559,466,468,669,674,0,470]；oracle 7×8=56 次一致。
- `sub_4399D0`：6 race 64F1A4→1087×84B 表（6/6 同 SHA）；65A9D0=1087；+80==2 39 条、+81==2 41 条；(2,2)=38,(2,4)=1,(4,2)=3,(4,4)=538；4 代表记录 base/base+normal 点 + 8 racer 位置 dot 与 oracle 56 次一致。
- partial：`sub_41FFA0`（7/7 5CEA70=[2,2,2,2,2,1,2]、5AEBF8=1、5CEA80=[1,1,1,1,1,2,1]≥1→选择分支被挡、7C3CE8=0；残留缓冲 game10/game4/…asf；oracle 7/7 只调 54A560）；`sub_575B80`（7/7 5C79B0=0、5C79A8=0、A11EB0[0..16]=0→无效槽分支；oracle 7/7 hook CS API 事件 [555490,Enter,Leave,Delete]）；`sub_546680`（7/7 9E6CA8=1、5C3A24!=0、CS 头 [FFFFFFFF,FFFFFFFF,0,0,0,020007D0]；oracle 7/7 成功路径记录 [0x30000000,0x1000,2,0,0x77]）；`sub_452480`（7 份 dump 按 172B 模板搜索 0 命中；oracle 7/7 输出 43 dword 与常量一致）。

### batch AQ（7 verified / 1 partial）
- `sub_527E80`：7/7 8287C0=8；5C3A68 六 dword 状态执行 dump 内 5474D8 → [0xa71ccce5,0x32728a59,0xa2998627,0x01375402,0xed3d34b1,0xae63b85c,0x716087ea]，奇偶→sign [+1,+1,+1,−1,+1,−1,−1]；a1=1/10/11 记录指针 0x5BF3A0/0x5BF8B0/0x5BF940；8287C0 改 9 后 a1=10 跳过构造器。缺口：5277D0 仅 stub。
- `sub_539E60`：7/7 常量 5938CD=0x3F000000、5938D1=0x3C8EFA2E；v16=[43,43,43,43,43,24,43]；dump 代码 oracle 7/7 写出 10 个全局与 dump 相同；Rust 453F10 公式逐位复现 7/7。
- `sub_537A20`：7/7 5C2EBC/EC0/F20/EFC 矩形：race (3648,2016,144,192)、dialog (355,201,32,32)；oracle 7/7 各 5 次 537150 调用，颜色 0xFF282828/0xFF727EB3/0xFF000000 与坐标逐项吻合。
- `sub_5677A0`：7/7 槽0 in_use=1 lock=4 field20=0，size [3067124,3685088,4316836,3968068,4663684,4044236,3685088]；oracle a1=−1,a2=[0x400000,−5,0x100000]→pos=[size,0,0x100000] 7/7；a1=0/1/−2/−6 返 0。
- `sub_450CB0`：7/7 67BC70="SaveData\DB\Trophy.CDB"、%04d.%s、DAM、wb、CDB、Players；oracle 成功路径 fwrite→fclose→ret 1，fwrite 0→fclose→ret 0 7/7。
- `sub_490CA0`：7/7 起始行 [0,0,0,0,0,41,0]；race row1 "PSE_CONTINUE escape"→命中 row1、*a2=1；dialog row54 escape→row54、*a2=13；oracle 三种 a3 结果相同（反编译把 strtok 源误写成 a3，实际 0x47edc5 对 a1 本地拷贝做 strtok）。
- `sub_460800`：7/7 729284=[1,1,1,1,1,0,1]、6817EC=0、821B30=[365×5,359,56]、821B34=[460×5,202,103]；race args [0,0,0,0]，dialog args [266,261,183,373]；oracle 7/7 返回 0/6817EC=0；patch 点进矩形后 726C10=0→1、1→0。
- partial：`sub_5708F0`（7/7 5C7638=1→2、*a3=0x01000000、5C763C=9E6D50+256=[4323,4217,4219,4784,4784,2587,5969]，oracle 到 0x57094A 吻合；发送循环体未捕获）。

### batch AR（5 verified / 3 partial）
- `sub_4B9390`：270 个 live slider 状态（6 dump×41 + dialog 24），dump 代码 Unicorn oracle 逐项吻合：gate=1 word=0x0008/0xFFF8/0xFFE3/0x000C，dialog gate=0 word=0x0001/0x0007/0xFFE2/0xFFFF。
- `sub_551D10`：dialog 资源表 14 个 live rgNN 记录：13 code8 + 1 code16；palette[255]=0xFFFFFFFF，slot0=0x00FFFFFF，oracle 返回/恢复逐项吻合。
- `sub_4A06D0`：7/7 文本表 0x1EA="Invalid name; Reenter."、0x32E="Ok"、0x2FD="Cancel"；28 次 oracle 确认 mode=1/2（a2==0→1，a2!=0→2，不是 0x1EA 指针高位）与 10 个对话框参数。
- `sub_52C9F0`：7 份 live STRM 列表 + dialog 两节点；oracle 摘 head/tail 后 list/node 字段逐项吻合。
- `sub_4F5F20`：48 个 racer 三元组全在 [−2.4,2.4] 内且位型不变；6 组边界/NaN/−0.0/Inf oracle 吻合。
- partial：`sub_55BA70`（7/7 aSend="SEND\0" 数组；入口必写 5C5A24=0x5AA7C0；sleep/retry 循环无运行态见证）；`sub_4523D0`（仅 FILE* 槽/表大小/全局；调用者栈记录缓冲不在 dump）；`sub_556320`（7/7 9EA9E4=0 门控关闭，8 槽句柄表全 0）。

## 4. 下一批（自动继续）
1. 继续从 4161 analysis_only 按 callers ≤3 选批。
2. capture_plan 剩余：post-race results overlay（853B74/7C4BE4==2 → 511320→51EEA0→51E990）；4D8050/430450 自然态仍全 0。
3. 其它 lossy sketch（`retail_align_batch241::sub_51a530_select` 4:3 过滤 vs live 补丁、`retail_align_upgrade46::sub_527c90_upgrade` f64 截断）；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
