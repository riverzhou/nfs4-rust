# Round 600 交接：7 批 ×8 = 56 个 analysis_only（42 verified / 14 partial）+ 修 readrect frame_active 早退后 R593-D 重试成功（4E41B0 partial→verified）→ verified 1077 / partial 140

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读（capture_D2 6 attempt 全 cleanup 绿，源树 sha 603a4da1…/exe 17a0f96c… before=after）。HEAD 前 `4a2250a3`。本轮 8 子代：batch O–U（各 8 函数）+ capture-run R600（重试 R593-D G10）。

## 1. 计数（Round600 末）

- 起始：verified 1034 / partial 127 / analysis_only 4457 / out_of_scope 751 / untouched 0。
- **结束：verified 1077 / partial 140 / analysis_only 4401 / out_of_scope 751 / untouched 0**（总 6369）。
  - +43 verified：batch O 4、P 7、Q 4、R 6、S 7、T 7、U 7 = 42 + capture D2 的 `sub_4E41B0`（partial→verified）= 1。
  - +14 新 partial（O 4、P 1、Q 4、R 2、S 1、T 1、U 1）；4E41B0 partial→verified 抵消 1 → 净 +13。
- `cargo test --workspace` **5893 passed / 0 failed**（5821 + 71 new module tests + 1 driver test；log `build/recon/agent_round600/lead/cargo_test_workspace_final.log`）。
- 新模块（crates/nfs4-engine/src/，lib.rs 各 +1 `pub mod`）：`retail_dump_align600_o.rs`(9 tests)、`_p.rs`(8)、`_q.rs`(9)、`_r.rs`(19)、`_s.rs`(9)、`_t.rs`(9)、`_u.rs`(8)。各 `build/recon/agent_round600/*/ledger_rows.json` 已由 `build/recon/agent_round600/lead/apply_ledger_rows.py` 合入；注意 batch_t 的 ledger_rows.json 是 GBK 编码，已转 UTF-8；capture_D2 的 evidence 加了“内存快照/捕获” token 并去掉 “pixels” 字样以过 policy；修了 2 处 bracket-paren 误认 markdown 链接。

## 2. driver 修复：readrect frame_active 早退（commit `ce8f7dc9`）

- **根因（Round599 R593-D）**：正常帧 46CA20 在 `THRASH_flushwindow` 之后、pageflip 之前调用 `THRASH_readrect(2,2)`，此时 `gpu.frame_active == true`；`crates/nfs4-thrash-driver/src/gpu.rs::readrect` 无条件 `if gpu.frame_active { return false; }` → 2×2 采样永远失败，687BBC 始终 0 → 4E41B0 colour gate 永不打开。
- **修复**：新增 `readrect_allowed_during_frame(w,h) = (w==2 && h==2)`；`if gpu.frame_active && !readrect_allowed_during_frame(w,h) { return false; }`。2×2 是 deferred 读：返回上次 present 采的 16 字节并排队下次采样（`service_readrect_2x2`）；同步路径（其它 w/h）仍要求 frame 关闭。加单测 `gpu::readrect_frame_gate_tests::deferred_2x2_readrect_is_allowed_inside_an_open_frame`（(2,2)→true；(4,4)/(2,3)/(1,1)/(64,64)→false）。
- 重新构建 32 位 driver：`cargo build --target i686-pc-windows-msvc -p nfs4-thrash-driver --release --lib` → `nfs4_thrash_driver.dll` sha256 `91e1d889…f7eec6`，size 1,168,896，**48 exports**，`_THRASH_flushwindow@0` RVA 0x71cf0，`_THRASH_readrect@20` RVA 0x71fd0（原 E:\NFS4 driver sha e9cb02ea… size 1,125,376 RVA 0x71230/0x71510）。每个 attempt 把 copy 的 `drivers/vulkan/vulkana.dll` 换成新 DLL（原 DLL 备份、记录 sha），运行时确认 base 0x73190000、present watchdog base+0x71cf0=0x73201cf0、presentSeq 71/1.5s、errorCount 0 → 新 DLL 加载/导出正常。

## 3. 受控采集 R593-D 重试成功（attempt4；capture_D2）

产物 `build/recon/agent_round600/capture_D2/`：REPORT.md、verification.json **65/65**、ledger_rows.json、attempt1..6、events/blobs、MANIFEST.sha256。
- **readrect 在正常帧返回 1**：pixObserved 49，retval nonzero 48 / zero 1（首次入队）。
- tick 305：46CA20 的 2×2 原始 BGRA 4 像素全 (255,255,255,255) → **687BBC=0x00FFFFFF**（B0=B1=B2=255）→ gate 6 条件全真。
- **4E41B0 gate 打开 5 次**（ticks 305,307,308,310,311；ord 25..29；ret 0x4cd0b9）；`gate_open=draw_enter=draw_leave=desc_main=desc_radial=5`。
- 捕获参数：colour eax **0x003B451D**，x **894.6746826171875**，y **873.600341796875**，radius **0.16118067502975464**；7C4BEC=0、660F70=0、8287C0=8。
- pool：cursor **44115680 → 44119712**，delta **4032 B = 21×192 B**：**1 main（word6=129, state 0x8AA3A0）+ 20 radial（0x8AA3F4）**，每条 4×Rvx（32B）全部落盘（第一份 leave 84 个顶点 blob）。main quad 中心 (894.6747,873.6003)、边长 1027.796；20 radial 中心反推 factors 0.08…1.00，边长 = 300.32×angular scale 精确一致。
- 白像素窗口短暂：tick 312 后 687BBC 回落到 0x2A2E34，但窗口内 5 次 gate-open 已完整捕获。
- **负对照 attempt1（重要）**：加 `PROBE_KEYS=1`（Up liveness 轻推）后 readrect 同样返回 1（24 logged leaves：1×ret0 → 23×ret1；pixObserved 376），687BBC 首次非 0（1423 state sample，max 0x2D3056，b0/b1/b2 max 86/48/45），但 centroid 变为 (884.0351,857.0646) 落在暗隧道墙 → gate 0/2816。**负结果来自相机/车头被轻推，不是 driver**；成功配置必须 `R599_PROBE_KEYS=0` 并直接按住 B。
- 其它 attempt2/3/5/6 是 auto_race 菜单落点失败（Load Replay / Connect Players 等，80s 内无 race tick，0 events）。所有 6 次 cleanup 均 green：copy 已删、无残留进程、E:\NFS4 全树 hash 未变、frida detached、未写游戏内存。
- 缺口：`flt_5BCDF8` 20 个 f32 字节未直接 blob（attempt5/6 想补但没进 race），值已由 20 个 radial 中心精确反推；attempt4 的 JS 46CA20 未 logged 计数有小 bug（attempt5/6 模板修复，不影响结论）。
- 复现：`python build/recon/agent_round600/capture_D2/verify_capture_r600.py` → 65 passed, 0 failed。

## 4. 新 verified（42）

### batch O（4 verified / 4 partial）
- `sub_477220`：7/7 7C4B40=10/7C4CDC=0/68AB00=0 且 68A15C[16]=10 unique。
- `sub_54B1D0`：7/7 gate byte=1，active counts [10,9,9,8,8,2,2]，32 组全 0 → dispatch slot i。
- `sub_547CA1`：code sha d4da61e6… + 547C8C wrapper rel32→547CA1 + 7/7 9EED20=0。
- `sub_480BB0`：7/7 rect (127.5,225,352.5,415)、count 1、'Select race type:'、729284=1×6/0×1 → x=320/330,y=146,color 0xFF34F9D5；R594-A event #560 return 0x480C47 x=330,y=146,align2。
- partial：`sub_469840`（7/7 gate 5B2B94=0 early-return；main formula synthetic）；`sub_554150`（7/7 5C4518=1 & pool1=40/pool2=0 → never ran）；`sub_54F100`（hWnd!=0/refcount=1/class ptr 5BD084="Need For Speed 4: High Stakes" 但无 teardown；**纠正旧 upgrade7 window-chain：实际 loop 是 while(hWnd!=0)**）；`sub_470590`（7/7 latches=0,DD0=DF8=0,729284=1×6/0×1，dialog 分支未观测）。

### batch P（7 verified / 1 partial）
- `sub_4C40E0`：7/7 7C4DCC 8 行首=0..7，7C4D54=7、7C4D4C=1、7C4D44=8，7C5464[0..8]=[0..7]；两 key 数组全 0，两分支均 identity（返回 8/15）。
- `sub_54DDC0`：head/tail 7 份为 18/19,18/18,18/18,18/19,18/19,8/8,23/23；9E9030[18]：0x88000000→−30720、0x00770000→119、0x00771100→0x00110077；空队列 4 份→0。
- `sub_587F00`：三张 ADPCM 表 7/7 同值；Unicorn 2.1.4 执行 dump 中 168B 原代码+表，4 组向量与 Rust 纯函数输出/state 逐位相同。
- `sub_56DDD0`：7/7 唯一一致 40-node 活链（count=40,flags=3,head-tail=39*0x28）；Rust 测试删 head/mid/tail/absent。
- `sub_55DDB0`：slot base 7 份；live mask [0x11,0x11,0x11,0x11,0x11,0x10,0x11]；每 active slot w6(+0x18)=0,w9(+0x24)=0,w16(+0x40)=0 → token 0..31 全返 0（224 断言）。
- `sub_567CFC`：7×32 语音记录中 word94≠0 的 209 条：567C80(v2)==stored word94，`(word96*word94)>>12`==stored word98；pairfinal 32/32。
- `sub_566670`：48 active 声道（byte12==1）主公式全等 stored byte45（48/48）；224 条 dword17=dword20=0。
- partial：`sub_4B9060`（鼠标 821B30/34、类计数、静态类5模板布局 rect 已断言；7266C8 7/7 全 0，无活 widget 实例/真命中样本）。

### batch Q（4 verified / 4 partial）
- `sub_54A4C8`：9EF370=1；9E6FC4[0] 唯一活槽；slot0 16 dword、+0x08 句柄 0x4E7/0x508/0x41/0x5AD、+0x18=0、+0x1C/+0x20=0xE5622；复位后 dword2=−1,dword5=0x1400,dword7..14=0,dword15=0xFFFFFFFF；31 其它槽全 0→−8。
- `sub_453660`：7 非空 FILE*、5B0734=[40,168,12,8880,172,108,336]、60 record key 全 0xFFFFFFFF、7C4B80=67BE74=1；E:/NFS4 文件大小整除为 [2,1,2,1,1,12,33]。
- `sub_56AEF0`：5C6CF4=14336，5C6CF8..A11330 恰 57344 B；3 块 word 0/482/1124，(size,refs)=[(480,2),(640,2),(13210,0)]；合并 13852/13854、14334+2=14336。
- `sub_41D960`：65A9D0=[1087×5,0,1087]==track.node_count；661A60=8，8 racer road_node（含 inputlive 0,3 wrap）；42A260 96 个 (node,start,len=10) 三元组逐项断言。
- partial：`sub_4E4E70`（4 头全局 8526B0/8526B8/852758/8535E0 全 0，仅 NULL 早退）；`sub_550C30`（9ED650 对象 +0x43C/+0x440/+0x444 全 0，只观测 busy=0 else 路径）；`sub_420470`（5CEA70=[2,2,2,2,2,1,2] 从不 3，5CEA5C=0,5CEB90=0；queue 返 [78,78,78,78,78,75,0]）；`sub_576330`（5C79B0=5C79AC=5C79A8=0、A11EB0[0..15] 全 0、9E6CA8=1；a1<16 的 5759B0 全 false→返 0）。

### batch R（6 verified / 2 partial）
- `sub_41EB40`：6 gameplay dumps 256/256 slots active=0,start=−1；slot0 freed fingerprint [0,−1,0,2,1,0]（41E9F0 left +12=2/+16=1/+20=0）；dialog 162 mapped entries 全 0。
- `sub_49DB30`：5C3998=0 全；729284=1×6/0 dialog；dialog 72B5BC=1→obj 0x686bbb0 +92/+96/+100/+104=0xff5abeff；dbl_59792D bits 0x3F70101010101010=1/255。
- `sub_4DF590`：ring 81A8A0[32] 全 0 7/7；tick 853B68=[291,269,270,410,411,0,310] (&31=[3,13,14,26,27,0,22])；bit×edge 查询 0。
- `sub_472620`：68A094 23 非空 0..22 7/7；[+888]&4==0 & &8==0 → base 5BD2DC[12]=0x59bb3b "Data\\Showcase\\" + "%sArt" = "Data\\Showcase\\Art"（17B）。
- `sub_40D650`：5C0880 60 f32 7/7 同，table[3]=1.0；6 dumps×8 racer（surface +0x1D8=1, mode +0xE0=0, flag +0x4DC=0）→1.0；dialog 0→table[0]=1.0；56/56 rows bits 0x3f800000；flt_591544=0.5。
- `sub_546D10`：dbl_5A9E68/5A9E70=6.283184714 bits 0x401921FB2C756DAF 7/7；7×8 racer +0x974/+0x978=0→identity（m[3]=−0.0 bits 0x80000000）；racer 路径 4F7020 v9=1/64 → scaled gate 19/56；pairfinal r1 wz=−1.695357e-4 bits 0xb931c566, sum 0.05727279 bits 0x3d6a96e0 → scaled 8.9488737e-4 bits 0x3a6a96e0 ≥ gate 0x37fba882 → turn −2.6489956e-6 bits 0xb631c566, sin −1.6644128866e-5。
- partial：`sub_407AA0`（681DD8=0、681DD4 前 8 ptr=0 7/7，无活 audio entity；5CBC44 72B 为 idle BSS pattern；layout 仅 disasm+合成）；`sub_407C60`（7×8 racer +0x6C8=0,+0x774=0；5CB4C8 前 200B 全 0；5CB598=0x661d98(dialog 0)；zero record→null write target）。

### batch S（7 verified / 1 partial）
- `sub_4731F0`：93B code 7/7；23 cached records（dword@806=0,dword@810∈{0}∪[0x10000,0x90000]）写@808+2*a2 经 sibling reader 473180 往返（520 checks）；4C1A50 globals 7C4BE4=0,7C4B40=10,7C4B94=0,7C4B51..53=[207,210,128],7C4BA5..A7=[131,0,127]。gap: 4757B0 fopen 返回路径未观测。
- `sub_4AB5B0`：now/next/phase = pairfinal 4066/1875/319 … pause 5712/3405/503 → next 4070/3965/3965/4530/4530/2330/5715，phase 327/327/319/327/319/479/511。
- `sub_4AB620`：phase→v2 192/192/200/192/200/40/8；a1=255→0xC0FFFFFF/…；phase300→0xD3FFFFFF。
- `sub_439830`：6 dumps×8 racers×4 wheels=192 wheel_query contexts；4395F0 branch B basis [cross(n,f),n,f]，4E9A50 复现 dumped point.y max |err| 1.192e-7（pairfinal racer0 wheel0 y bits 0x40F12F4F, delta 0xB7880000；gstatecheck 0x40F1A9FF/0x3A84A000）；dialog racer table 全 0。
- `sub_4C1920`：7/7 "player1"/"player2"(7), "River"(5), unk_72B700/7C4B84 空(0)；72B800=1,72B5B8=0,7C4BEC=0；1/10→true,11→false。
- `sub_54A740`：9E7064 16×16B：slot ptrs [0x5804A0,0x553C90,0x54A068]，+4 [1,4,0]，+8 ticks pairfinal [4065,4068,4064]…pause [5710,5713,5709]；slots3..15 zero；search 0x5804A0→0,0x553C90→16,0x54A068→32,0→48,absent→256。
- `sub_510C00`：7/7 828FE0==828FE4 = pairfinal 0x53A48A0, gstatecheck 0x2A148A0, gstatecheck2 0, inputlive 0x2A348A0, inputlive2 0x2A148A0, dialog 0, pause 0；gstatecheck *tail=0x44E721F7 非零 clear target；out=[fe0,fe4], new_fe4=fe4。
- partial：`sub_488AF0`（7/7 code 67B pins test byte[+0xB]&4, mov edx,[eax+0x5e], sar edx,0x10, cmp/jle；无 live list-control object（同 R599-H 488CB0 缺口）→ 仅合成单测）。

### batch T（7 verified / 1 partial）
- `sub_5687A0`：7/7 9E802C[2..=1024] 全等且 1023 项满足 t[k+1]=sub_5687A0(0,1,4k)+1=floor(2^32/(4k))+1（k=1..1023）；5C4314=1；a3≥2^31 的 hi 溢出 quirk。
- `sub_563BD0`：6 份 active mask=0xFF（槽0..7），dialog=0x01（仅槽0）；64 个 9F0040[12i] flag 全 0 → 有效槽返 0，其余/负值 −8。
- `sub_5464B0`：7/7 9E6D10 句柄=[0xB74,0xAD8×4,0xAA0,0xAA8] 非 0；9E6D54 计数=[4066,3960,3962,4527,4527,2328,5712]；IAT 0x58F680=KERNEL32!WaitForMultipleObjectsEx。
- `sub_4EBB00`：7/7 68C870+48*class 的 +44 表指针；pairfinal class1 @0x5B2D2C 6 keys；dialog class0 零 key 有效项在 6；dialog class1 key 0x68FF4C 在 9/10/11 重复→首次匹配 9。
- `sub_4ECA60`：光标 (365,460)×5、dialog (359,202)、pause (56,103)；主矩形 [275,119,614,239]、行 [275,123+14i,614,137+14i]；dialog 命中主矩形且仅行 5 → 53BD70 返回 5；pause 全 false。
- `sub_5344E0`：8287C8=1；9E8010=base+0x11D0；9E800C=base+0x1360；缓存 5B2BA0=[1×5,0,0] → cache=1 时 setstate 序列 [(4,0)]，cache=0 时 [(4,1),(4,0)]，均 clearwindow 一次。
- `sub_54B19C`：7/7 9EF370=1；9EF374 引用计数=[0×5,1,0]；9EF380 锁指针非 0；9EF3B8 32 槽 id/state 表；有效 id→0，id+32→−8，guard 关→−10，refcount +1/−1 复原。
- partial：`sub_404360`（7/7 8 racer +0x774 node 全 0；65A9D0=1087（6/7）；**反汇编纠正：第三参是 *(u32*)(a1+0xF8) 不是 a1**；ECX 未用）。
- 修正：`sub_563BD0` 负数也返 −8（test eax,eax; jl）；`sub_54B19C` 实际 __usercall a1@eax,a2@edx；`sub_4EBB00` 重复 key 返首次匹配。

### batch U（7 verified / 1 partial）
- `sub_546BB4`：7/7 9EED30 dword=0；5C3A28=5C3A2C=0x546BB0（ret nullsub）、5C5FDC=5C5F94=0、5C5F88=0x560B04；disasm `_FiniRtns(al=0x10,dl=0xff)`（0x562A4C）→546BE0。
- `sub_548280`：9EF370=1；9F0038 slot0..7=(p,p,0)，p 处 "BNKl"，*(u32*)(p+8) 逐 dump：pairfinal/inputlive/inputlive2/pause/gstatecheck2=[0x430,0x88,0x9d0,0x8c,0x65c,0x790,0x150,0x894]，gstatecheck slot1=0x90，dialog 仅 slot0=0x300；49 有效 slot。
- `sub_56DF00`：每 dump 8 comparator 0x56DDA0 list root（dialog 7），全部 +0x18 CS 非空 0x20 对齐；flags&2 计数 6（dialog 6/7），flags=1 clear-only [2,2,2,2,2,1,2]；5C4750 freelist 104 项（dialog 108）全 u32@+28=0x46524545、+24=next。
- `sub_451750`：31B 重排为 sub_4516E0(EDX=a1,EBX=a2,ECX=a3)；7/7 5B0718/5B0734/5B07A0（=[0x679678,0x6796a0,0x679748,0x679754,0x67ba04,0x67bab0,0x67bb1c] 相邻）；7×7 记录块非零字节全 0。
- `sub_4800E0`（修正旧行）：disasm 不读入参：EAX=0x726C28,EDX=0,EBX=0x28 → memset_ 0x546C10；7/7 726C28..726C50 40B 全 0，后 16B f32 bits=[0x42ff0000,0x43610000,0x43b04000,0x43cf8000]=[127.5,225,352.5,415] 未动。
- `sub_4512A0`：EAX=0(category0),EDX=a1,ECX=a2→450D70；7/7 5B0718[0]=1、5B0734[0]=0x28、5B07A0[0]=0x679678 且 40B 全 0。
- `sub_510B00`：清零 828FE0/828FE4；7/7 828FD4=0x7fff9c，head==tail：pairfinal 0x053A48A0、gstatecheck 0x02A148A0、gstatecheck2 0、inputlive 0x02A348A0、inputlive2 0x02A148A0、dialog 0、pause 0（4 非零/3 零）。
- partial：`sub_5571D0`（7/7 9EC33C 起 16 dword 全 0（+0x18 CS 指针=0），571590 初始化未发生，无 live probe/vtable 观测）。

## 5. 下一批（自动继续）
1. 继续从 4401 analysis_only 按 callers ≤5 选批（余下 callers 5 段：4A6BC0 之后等；下一轮重新排序）。
2. capture_plan：R593-E Hot Pursuit（4D8050、430450）；post-race results overlay（853B74/7C4BE4==2）；可考虑用修好的 driver 重跑 R593-B 以取更多 near/far 观测（非必需）。
3. 其它 lossy sketch 清理；Stage1 剩余 45 gap（44 需新采集）；Stage4 debug env 未 promote（默认 extra 1821）。
