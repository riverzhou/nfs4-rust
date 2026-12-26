# Round 599 交接：7 批 ×8 = 56 个 analysis_only（30 verified / 26 partial）+ 受控采集 R593-D（4CCCF0 太阳输出捕获；4E41B0 gate 被 driver readrect 挡住）→ verified 1034 / partial 127

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读（采集 5 attempt 全 cleanup 绿，源 nfs4.exe sha 17a0f96c… / tree sha 603a4da1… before=after）。HEAD 前 `d163a7b5`。本轮 8 子代：batch H–N（各 8 函数）+ capture-run R593-D。

## 1. 计数（Round599 末）

- 起始：verified 1004 / partial 101 / analysis_only 4513 / out_of_scope 751 / untouched 0。
- **结束：verified 1034 / partial 127 / analysis_only 4457 / out_of_scope 751 / untouched 0**（总 6369）。
  - +30 verified：batch H 5、I 4、J 6、K 7、L 4、M 1、N 3；+26 partial（H 3、I 4、J 2、K 1、L 4、M 7、N 5）。
  - capture R593-D：4CCCF0、4E41B0 均保持 partial（无 verified 升级）。
- `cargo test --workspace` **5821 passed / 0 failed**（5746 + 75 new module tests；log `build/recon/agent_round599/lead/cargo_test_workspace_final.log`）。
- 新模块（crates/nfs4-engine/src/，lib.rs 各 +1 `pub mod`）：`retail_dump_align599_h.rs`(9 tests)、`_i.rs`(14)、`_j.rs`(8)、`_k.rs`(9)、`_l.rs`(9)、`_m.rs`(15)、`_n.rs`(11)。各 `build/recon/agent_round599/*/ledger_rows.json` 已由 `build/recon/agent_round599/lead/apply_ledger_rows.py` 合入；doc-links 通过。

## 2. 新 verified（30）

### batch H（5 verified / 3 partial）
- `sub_55DC50`：9EDAF0 槽基址、活动槽 [0,4]；w6/w9/w16=0、锁指针非 0 → 所有 token 返回 −3。
- `sub_534AD0`：7/7 8B1B78=0x11C9、8B1B7C=0x11CA；dialog 8ADA8C 共 49 handle 0x1003..0x1033；4*32*32+20=4116。
- `sub_4E5350`：3 活表对象 f7=0、f10=0、f4=0x78、f8 锁非 0；852758/8526B0 NULL → 查找返 0。
- `sub_553B30`：6/7 dump 有 sky.qfs 头 `10 fb 0e c4 a0 e6…`→56DD30=0xEC4A0=967840；sky 后态 8AA39C=0x7C8AC4 等只在非空返回后写。
- `sub_4A4C50`：7/7 741404[0..4]=0，实际调用只传 a1=0/1（count 均 0）→ 任意 key 返回 NULL。
- partial：`sub_488CB0`（代码与静态 5B7A18 8×23 表一致；row0 长度 [12,13,15,16,0,0,31,32]、68C870 行0；无活动 list 对象，公式仅静态表合成验证）；`sub_442290`（7/7 7C4CDC=0、选择器 +0x50 1/0、66198C/6619DC 全 0，成功路径未执行）；`sub_488FF0`（7/7 7273A0/A8/B0 全 0，无活动 list 实例）。

### batch I（4 verified / 4 partial）
- `sub_439350`：7 dumps×8 racers 全部 word[4]==word[0]>>3；pairfinal 1065→133…1086→135 56/56；tail 0x48/0x4a u16=0、0x4c u32=0 在 6/7（inputlive2 racer7 已被 439FE0 置位）。
- `sub_41DD20`：661A74=[7,7,7,7,7,0,7]→v3=[520×5,65,520]；7C4CF0=0；racer+244/+500 逐 racer；56/56 谓词 lhs<=v3 为真。
- `sub_4FBAE0`：7/7 82650C=1、82651C=0、82650E=0、826518=0、826168[0]=0、5C5794=0 → packet send+cleanup，4FB400 payload no-op；后态 826566=0x10000、821570=826584=7C4D40=0。
- `sub_43C150`：828FE8 描述符 [0,0]×6、gstatecheck2=[1,0]；661950[0]=0x65B030（6 份），pause 661958[0]=661950[2]=0x65F1D0（两表基址差 8B、重叠 2 项）；有效 entry +0x54 raw=0→0x3F800000=1.0。
- partial：`sub_489200`（5BEB58→5BEA70→[+1c]=6D6E9C 标签表 +212/+224/+100 全 0，空表；%s: %d 长度 7→strlen+1=7）；`sub_56E0A0`（13 个 cmp=0x55CEC0 live root 全 count=0,flags=3,head=tail=0,ctx=0；0x5771C0 comparator live 引用=0）；`sub_407B10`（7×8 racer+1908 全 0，661CC8/661A84=0，5CB4C8 staging 160B 全 0）；`sub_420500`（5CEA70=[2,2,2,2,2,1,2],5CEA5C=0,9EF370=1,5CEB90=0→9E6FC4[0],5CEA7C==9E6FC4[0] 全 7 份；54A650 返回 [78,78,78,78,78,75,0]）。

### batch J（6 verified / 2 partial）
- `sub_49AA50`：7/7 72B3E4 非 0，*72B3E8=10，72B3F4 11 words=0 → 槽 0..10 全 base+4。
- `sub_492490`：race count=9，dialog=47；56 entry exact/UPPER/lower 命中 48*i；main count-gate None。
- `sub_40A140`：lo=0/hi=2，5ABC88 8 行首 [2,2,2,1,1,0,0,1]，48 active racer 链 +0x218→+0x6C→table→clamp 全对齐，dialog 指针 0。
- `sub_4ECA00`：821B30/34=[365,460]×5,[359,202],[56,103]；caller rect miss 6817EC=0；边界 signed 合成。
- `sub_52AD90`：7/7 8981C4+232*i 首 dword=0 → 无回调返 9；232B stride 公式断言。
- `sub_546540`：7/7 9E6CA8=1，TID=[18940,15452,18712,10408,15120,26844,29236]，hThread=[0x3E8,0x1C0,0x1B8,0x1C0,0x1D4,0x1A8,0x1A4]，CS=[0xB40FE0,0x1F0FE0,0x1F0FE0,0x28F0FE0,0x1F0FE0,0xA80FE0,0x1F0FE0]，CS 前 6 dword=[−1,−1,0,0,0,0x020007D0]；模型回调重现 state+重入 0 回调。
- partial：`sub_476B20`（7C4B80=1,7C3C10=0,"%s: %s"，msg 0x4C→Balance；68BFA0 空、5B3200="Blarg" 未执行）；`sub_5754D0`（5C79B0=0,5C79AC=0,A11EB0 16 槽全 0，COM 未初始化未执行；**函数实际 void，旧 bool 返回误记**）。

### batch K（7 verified / 1 partial）
- `sub_43C610`：7/7 7C4BEC=0；6/7 661950[0]=0x65B030→+4=0x661D98, byte[0x661D9E]=1, fallback 661A88=0x661D98 → 返回 0x661D98；dialog 全 0。
- `sub_4FBB50`：7/7 dword_826566=0x00010000（word 826568 count=1）、826518=0、826524[0..8]=0 → 循环 0 次 → 所有 a1 返回 −1。
- `sub_549C20`：7/7 59B 相同；立即数全部断言（FFFFFFFF / FF,3C,7F,40,7F,40,7F,00 / 0x1000 / 0,0）；20B 模板全 dump 扫描 0 命中（栈局部）。
- `sub_41C590`：7/7 5CCF3C=0、65A9D0=1087（dialog 0）；6 dump 同 1087 f32 表 SHA ea0ea628…；表指针 5CD098=5CD090+1631；Rust 全 1087 项位型断言。
- `sub_4891C0`：7/7 89A34C!=0；9 个 caller id offset 7/7 全同，解出 Entry Fee/Circuit Purse/…/Never entered.；dialog UI payload 0x686B2B8[1]=0x3216C78、0x67E4E00[1]=0x3216417。
- `sub_4216E0`：7/7 5922A2="open cdaudio"；IAT 58F6A8=WINMM!mciSendStringA 且 IAT 值在各 dump WINMM.dll 内；5CEA5C=0、5CEA70=[2,2,2,2,2,1,2] → 观测 open 全失败。
- `sub_551990`：7/7 5C448C=16bpp、rect 5C447C..88=0、5C448D=0x78、9EED20=0、5C5F34=0、5C5F18=0、5C5F1C=0x560570；7 call-site 有效颜色 [0xFF000000,0,0,0,0,0,0xFF000000]，16bpp 打包全 0，匹配 9EED20=0。
- partial：`sub_510850`（7/7 代码/callee 身份/4EB760 gate 821B20=0 已核；a2 为 caller 栈地址，快照无活动栈帧，*a2=0 无持久全局可观测）。

### batch L（4 verified / 4 partial）
- `sub_55B040`：7/7 9ED64C=1 且 hWnd!=0→1。
- `sub_486E90`：dialog 729284=0 时六个对象 +0x59 全 0→1；另六份 gate=1 保持 0。
- `sub_5699A8`：pairfinal/pause 栈 0x198BCC 对象 [+4]=0x54D9EC uncget_string_，代码 dec [edx+8]。
- `sub_532920`：7/7 找到 THRASH_about descriptor：min8/max8192、format flags [1;32,0,0]、memory_size=0x40000000；fit/default/state 归一化数值对齐（逐像素 helper 未计入）。
- partial：`sub_526130`（7/7 87F338=0，仅 disabled 路径）；`sub_4C0410`（7/7 741CC4=−1，三输出 0）；`sub_510A00`（arena base/cursor/limit 与 32B 不变量已对齐，快照 cursor>base 赋值瞬间未观测）；`sub_56E170`（3B getter 代码 7/7 FNV 一致，未找到活 connection/queue 对象）。

### batch M（1 verified / 7 partial）
- `sub_519890`：7 dump 中 pairfinal 6 组 48 int 矩形（853A10/30/50/70/AB0/AD0）与模型逐 int 相等；dialog 640x480 compact 形状吻合；7CB36C 四浮点→[1380,14,2244,310]。
- partial：`sub_480550`（count/flags/mode 来自 dump；由 count 5/1 推高度 225/105；原始栈输出被覆盖，v9 未观测）；`sub_574EE0`（20 项调制解调器响应表完整读自 dump，7 dump 一致；运行路径未执行）；`sub_4EF920`（5 个真实 TGA 头 256x256/32bpp/pixel_offset18/262144 像素字节，对象 +7992 输出未隔离）；`sub_4395F0`（64F1A4=0x5C3702C、65A9D0=1087；0/1065/1086 号 84B 记录逐位；1065 cross=(−0.5657,−0.00256,−0.7899) 证明取预计算值；分支 B 仅反编译）；`sub_4A6BC0`（7C4B40=10、68A094[10]=0x52F5120、+812=4(count5)、+816..819=[198,207,210,128]==car_paint_color；打包色 0xFFC6CFD2）；`sub_49C730`（7/7 72B4B4..D8、72B590..5A0、72B570..57C 全 0→通道跳过）；`sub_46DDA0`（689448[0] 非零/[1..15]=0，689564=0xFFFF、689568=0、68956C=0x3F、68952C=1；vtable 0x74C4D050 属 DINPUT.dll）。

### batch N（3 verified / 5 partial）
- `sub_46F020`：7/7 gate 68943C 非零、689444=0、689440(fSwap) 非零、slot mask=1（仅 689448[0]）；slot0 vt/vfn arrays 与 fSwap 同 vfn；arg18→0、arg>19→0、arg16 count=sub_46F190(rc)；arg19 recurses 17,18,16。
- `sub_4206F0`：7/7 5AEBF4=1、".bnk" at 0x5920E8；12 stride-12 slots：六 dump success slots {0,1,2,3,4,6,7,10}（first values permutation 0..7），dialog 仅 slot0 [0,0,0x68714C8]；failures [−1,0,0]。
- `sub_484CB0`：7/7 726C14=0（default ret 0）、726C9C[0]=255（no +20）、726C58=352.5−726C50=127.5→225、726C18=0；final 5C2EB4=0x3F7FFF00、5C2EB8=0x37800080 恰等 tail stores。
- partial：`sub_49C440`（7/7 7C4B40=10,7C4CDC=0；5 channel ptrs [0x6BB28C..0x6BB6EC]；+88=0x3E99999A,+92=0x3F333333；扫描 1024B volume window 无 offset 使 ids [1,0,2,3,4] 全得 0.7 → dump 0.7/0.3 非 49C440 可解释）；`sub_539F80`（7/7 7C4CF4=0,7C4BEC=0,7C3D50=0/7C3D5C=1→539E10=105；record+0x54==0 全 7→guard skips gain write；5B0950/54 不满足函数 ratio）；`sub_587FB0`（7/7 表 5C7B50/5C7B60、A12BB0 64 dwords 4×16 ramp；decoder model 复现 zero-block+synthetic vector state；无 live codec state/output buffer）；`sub_451380`（7/7 5B0718/5B07A0；7×7 entry structs 8 dwords zero → match/clear/commit body 不运行；index7 ptr 指向 "Players\0Car\0…"）；`sub_52E0F0`（7/7 STRM header magic 0x4D525453, state=header+0x19C4 dwords [header,1,0,blockptr], state[2]=0→early return 0；block [0x100,0x62C or 0x64C]；4 rel32 bytes 有 3 变体）。

## 3. 受控采集 R593-D（sun-facing camera；attempt3 主采集 + attempt5 主视正输出）

产物 `build/recon/agent_round599/capture_D/`：REPORT.md、verification.json **60/60**、ledger_rows.json（4CCCF0、4E41B0 均 partial）、attempt1..5 sidecar+blobs+screens、MANIFEST.sha256。
- **G09 sub_4CCCF0 成功捕获正输出**：attempt3 auto_race HILLS single race（7C4BEC=0，guard 0/3840/120/2040），tick≥1 late attach。4CCCF0 total 12366 = view0 7443 + view1 4923；sun_front_view0_main=2412、sun_front_view1_mirror=4923；510B60(ret 0x4ccedd)=510B60_pos_leave=4CCCF0_pos_leave=7335=4923+2412（精确对账）。view1 后视镜（a1[0]==1）太阳在镜头前 z=+2481.687，view0 静止时 z=−2481.687。192B block：+6 type=9(8|1)、+24=&unk_7C8AD0、+8..20=block+64/96/128/160，内嵌 4×Rvx（v0 z=2481.687, rhw=1/z）。attempt5 主视正输出 6 个 leave（seq14 tick67 等，block_ptr 0x02ad2620，centroid(2465.0566,398.4351)，687BC0 ready=1，clip bytes [8,8,0,8] AND=0）。
- **关键新发现**：look-behind 键 = **B**（VK 0x42，scancode 0x30），in-race 必须用 MapVirtualKey scancode 的 keybd_event；按住 B 主视 180° 转后 g.dword_687BB4/B8=(894.6747,873.6003)，4CCCF0_sun_front_view0_main 2412 次、4E41B0 total=ret 0x4cd0b9=2412 次。**4E41B0 调用约定修正**：`__userpurge result@eax, a2=x@stack[1], a3=y@stack[2], a4=radius@stack[3]`；colour eax=0x003B451D（==r592 scale_color(0x0096AF4B)），x=894.67468、y=873.60034、radius=0.16118068=400/2481.6873。
- **G10 sub_4E41B0 gate 始终关闭（负结果，保持 partial）**：colour_gate_open=0、draw_enter/leave=0/0（attempt3/4/5）。attempt3 46CA20_active=329，pixel reader=_THRASH_readrect@20(vulkana+0x71510) 全 retval=0、2×2 buffer 全 0 → 687BBC 始终 0（5082 state samples 全 0）。原因：`nfs4-thrash-driver/src/gpu.rs::readrect` 第 465 行 `if gpu.frame_active { return false; }`；正常帧 46CA20 在 flushwindow 之后、pageflip 之前 frame_active=true → 2×2 pending 不入队。ESC 暂停探针（853B24=1→828FDC=1→511370(1)→46CE10(0,0)）使 46CA20 在帧顶 frame_active=false；attempt5 pause_tick=592(≡0 mod8) cycle3：readrect 首次返回 1，缓存 16B=33 2d 2a ff 35 2e 2a ff 31 2d 2a ff 32 2d 2a ff → 687BBC=0x002A2D32 (B0=50,B1=45,B2=42)，远低于阈值（B0>=200,B1>=224,B2>=224）；下一次 4E41B0 entry gate all=false（字节不足，且 660F70=1）。从未出现 8AA3A0/8AA3F4 descriptor 或 pool delta。
- 其它：attempt1 auto_race 落 2P split-screen（7C4BEC=1、655AA4=32、guard 0/3840/0/1080、4E41B0 total=0）；attempt2 无按键 attract（7C4BEC=0、guard 120..2040、player speed≈0.14）；attempt4 暂停探针 v1。
- **建议后续（tracked 源码，本子代未动）**：修 readrect 在 frame_active 下的 2×2 缓存/延迟队列早退（gpu.rs:465），并确认未 dim 的 look-behind 帧 (895,874) 像素是否真能 ≥E0/E0/C8；当前暂停缓存像素仅 0x2A2D32。
- cleanup（5 attempt 全绿）：fresh copy target/tmp/retail599_D 每次删除、无残留 pid、源 nfs4.exe sha 17a0f96c… / 全树 sha 603a4da1… before=after；无游戏内存写（只 Interceptor.attach+ReadProcessMemory+keybd_event）；无 tracked 文件改动。

## 4. 下一批（自动继续）
1. 继续从 4457 analysis_only 按 callers ≤5 选批。
2. 修 readrect frame_active 早退（gpu.rs:465）→ 重试 R593-D G10 4E41B0 gate；R593-E Hot Pursuit（4D8050、430450）；post-race results overlay（853B74/7C4BE4==2）。
3. 其它 lossy sketch 清理；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
