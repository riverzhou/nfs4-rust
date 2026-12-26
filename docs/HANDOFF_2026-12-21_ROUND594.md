# Round 594 交接：Wave4 完成（余 13）+ 新批 A–D 32 函数（+24 verified），受控采集 R593-A 成功解锁 49F990/5384D0（verified 816 / partial 65）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读（采集后 1304 files/526,164,123 B 树 hash 772d1cb0…f87aba 未变）。HEAD 前 `90cf8004`。本轮 8 子代并行：w4b1、w4b2、batch A–D、bugfix-old、capture-run R593-A。

## 1. 计数（Round594 末）

- 起始 verified 790 / partial 46 / analysis_only 4782 / out_of_scope 751 / untouched 0。
- **结束：verified 816 / partial 65 / analysis_only 4737 / out_of_scope 751 / untouched 0**（总 6369）。
  - +26 verified：w4b1 4（41EC50,438250,545B30,547C8C）+ w4b2 2（545990,4FC9D0）+ batchA 3（42E1F0,555490,546790）+ batchB 3（473450,5471C0,517470）+ batchC 7（451150,534620,4EC990,4CEE80,451060,472920,4E9C80）+ batchD 5（4BC7E0,41C9C0,5471E0,52F950,4E9830）+ capture 2（49F990,5384D0 由 partial→verified）。
  - +21 partial 判定（其中 capture 2 个原 partial→verified 抵消 → 净 +19）。
- `cargo test --workspace` **5438 passed / 0 failed**（5382 + 53 new module tests + 3 bugfix tests；log `build/recon/agent_round594/lead/cargo_test_workspace_final.log`）。
- 新模块（crates/nfs4-engine/src/，lib.rs 各 +1 `pub mod`）：`retail_dump_align594_w4b1.rs`(9 tests)、`_w4b2.rs`(6)、`_a.rs`(13)、`_b.rs`(8)、`_c.rs`(7)、`_d.rs`(10)。各 `build/recon/agent_round594/*/ledger_rows.json` 已由 `build/recon/agent_round594/lead/apply_ledger_rows.py` 合入 `docs/FUNCTION_ALIGNMENT.md`；修了 4 处 bracket-paren 误认 markdown 链接。
- 注：主树 `cargo test -p nfs4-engine` 在并行子代构建高峰期曾报 E0786（os error 1455 页面文件太小），待子代结束后重跑 workspace 全过；非代码错误。

## 2. 新 verified（24 个函数对齐 + 2 个采集解锁）

| 函数 | 子代 | 关键 dump 数值 |
|---|---|---|
| sub_41EC50 | w4b1 | 5CD0A0[0..7]=7 real splines（headers/counts 51,41,6,17,51,51,41 / stride6 / 258 keys，5 dump 相同）；tick559→frame93 seg43 frac 0x3E2AAAAB；spline0 pos bits [0x3EDE77AA,0x3F45D855,0x4087FD85] + 9-float matrix bits；tick300 wraps seg0；spline2 tick36→seg1；spline6 tick559→seg13；无 captured a3/a5 输出缓冲（输入→公式闭环） |
| sub_438250 | w4b1 | 7C4CF8=0,7C3D3C=0,7C4BEC=0,655A50=2 → table B[0]=0x10000；655A78=655A88=655A8C=0x1F40000；两条 10-dword 记录逐位复现；c8/d8/adc 保留 0x640000/0x280000/0x500000 |
| sub_545B30 | w4b1 | 5 dump heap 9E6C4C[0]=[1]，108 main nodes、3 free（word 0x4246/flag0x40/size next-self-16）、free list sentinel heap+16 chain exact、0 adjacent free；pairfinal heap 0x52E0040，free 0x5C345A8/0x6685AC0/0x91FB1B8 sizes 0x1558/0x2B75628/0xD84A0 |
| sub_547C8C | w4b1 | 5 dump 10 bytes 53 31 DB E8 0D000000 5B C3 = push ebx; xor ebx,ebx; call 0x547CA1; pop ebx; ret → memset(dst,0,len) |
| sub_545990 | w4b2 | pairfinal 0x9E6C4C[0..16]=[0x052E0040,0x052E0040,0…0]；desc +0x28=8,+0x30=0,+0x34=0,byte+0x35=0→sub_545600=0；106 regular arena blocks 全部 block+16+round(size)=next（如 0x052EE780 size956→round960→0x052EEB50；末 0x092DF9C0 size1600→0x092E0010）；103 MB+3 FB，flags 94×0 9×0x10；8 racer fce_model_ptr 恰为 MB block+16（sizes 281024..327444）。gap: v13>64 split、a3&0x20 未观测 |
| sub_4FC9D0 | w4b2 | 0x5BD2DC 表 5 dump 相同：15 string ptrs [0x59BAA5..0x59BB5C]+17 null；字符串实读（""/"SaveData\\"/"Data\\Tracks\\"/…/"Data\\FeArt\\VidWall\\"） |
| sub_42E1F0 | batchA | 5AEBF4=1,5CF0BC=5,7C3D00=100,5CEFEC=75,9EF370=1；5CF090=43/41/41/42/41；voice-5 descriptor +0=0x6C4B4E42/+4=4/+6=70；调用点 0x423785 ECX=0x7F→(127*100*75)>>14=58；0x421C00 ECX=99→0x63 |
| sub_555490 | batchA | 5 dump 5C474C=128、9E6CA8=1；5C4750/5C3A24 各 dump base+0xCE0/+0xFE0；128 节 magic 0x46524545；head 沿 +0x18 共104节到 base；24 checked-out 中22节=(FFFFFFFF,FFFFFFFF,0,0,0,0x020007D0)；head 指向最后一个节点 |
| sub_546790 | batchA | 5 dump IAT 0x58F654=0x761A3310 (KERNEL32!SleepEx)；15 字节 51 52 6A 01 50 2E FF 15 54 F6 58 00 5A 59 C3；第二参恒1 |
| sub_473450 | batchB | 5 dump @0x68A15C 50 dword 完全相同（23 个 0..22 置换 + 27×−1）；逐项+边界断言 |
| sub_5471C0 | batchB | 5 dump dbl_5A9E68 bits 0x401921fb2c756daf=6.283184714；flt_593105=0x3baaaaab(1/192 turn)；flt_7C8AA4=0.5；sin 数值 1e-12 |
| sub_517470 | batchB | 5 dump @0x853680 201 dword 全0，index201 @0x8539A4=0xF00 下一变量；dword_8535E4=0/853680[0]=0（观测范围 0..=200） |
| sub_451150 | batchC | 类型6查询包装 arity=1、记录 0x150B，dump 记录 id 3..12 与过滤语义吻合 |
| sub_534620 | batchC | hit 路径：8ADA80=43，0x8ACED8+20*i 4 字节名表 nfsk→1,but1→2,whit→6,B_pu→37…；dword_729290=0 miss 未运行 |
| sub_4EC990 | batchC | cursor 821B30=365/821B34=460；5 行菜单 rect (295,187,66,17)…(295,307,40,17) 全 miss；用 dump 行0边界点验 true/false 及算术移位 |
| sub_4CEE80 | batchC | 活动 7C4BEC=0 路径：96B 记录 0x7C3D68/3DC8/3E28 跨5dump 一致，special 0x7C3E28 == entry2 的96B |
| sub_451060 | batchC | 类型3双键包装：5B0718[3]=2,5B0734[3]=0x22b0,dump 键 7C4B80=1/7C4CE0=1 |
| sub_472920 | batchC | 23 cached 对象 *(obj+0x31c)=[6,3,41,42,5,19,31,1,35,39,16,2,18,4,13,14,22,20,32,36,49,12,33]，dword_68A15C 精确逆映射 |
| sub_4E9C80 | batchC | racer0 +0x148/+0x160 位型长度 1.0000000283/1.0000000338；gstatecheck 两槽未归一化 raw 0.999909/0.999949；pairfinal/inputlive 已归一化；+0x34 归一化复算 +0x148 在 6e-8 内 |
| sub_4BC7E0 | batchD | dump 观测分支：68DB34 的 13 条 widget word94=[0,1466×11,0] 全 !=2；+112 原始位型（rec0 [0,5,0,8,0,0]、rec2 slot5=0x495810、rec3 slot5=0x495210）；word94==2 分支未出现 |
| sub_41C9C0 | batchD | 5 dump 65A9D0=1087==track.node_count；8 racer progress_nodes==wrap(road_node,1087)=[−22…−1]；边界 543/544 正确 |
| sub_5471E0 | batchD | dbl_5A9E70 bits 0x401921fb2c756daf；cos(0)=0x3F800000、cos(.25)=0x341F3AFE、cos(.5)=0xBF800000；8 racer right 向量 cos/sin 最大误差 0.01813（q10 量化界内） |
| sub_52F950 | batchD | active flag=0 路径：5 dump 898B34=898B28=0x40900000(4.5f)、898B2C=0、853A98=3840、59F8D6=0x3B19999A；flag=1 公式由 dump 常数算得 9.0f=0x41100000 未实际出现 |
| sub_4E9830 | batchD | **反编译是错误 stub**；objdump 0x4E9830..0x4E9878 实为三维 f32 距离（sub_547600 sqrt-sum-squares）；8 racer 位置位型 d(0,1)=0x4183BCE9、d(0,2)=0x41E94B07、d(1,7)=0x42A59848 |
| sub_49F990 | capture | R593-A 实时：event #560 49F990 a5=2 x_in=330 y=146 sel=0 text_ptr 0x0321799e "Select race type:\0"；#562 49F240 width=85；#563 49E6D0 final_x=288 (330−85/2) final_y=146；epoch2 重复4次 |
| sub_5384D0 | capture | event #575 454E60 (ret 0x53884a) pre-fade v0(355,201) v1(387,201) v2(387,233) v3(355,233) uv(0,0)(1,0)(1,1)(0,1) colorFFFFFFFF z0 rhw0x3F7FFF00；#576 5384D0 leave gates 729284=0,map0 slot6 color[6]=4105,offsets4/1,cursor359/202 → x0 355,y0 201；post z=0x3F7FFF00 rhw=0x37800080；eax=0x87e=2174=8ADBFC+3（不推进slot） |

## 3. 新 partial（21 判定，净 +19）

- **w4b1**：`sub_402210`（5 dump 8/8 racer agent+0x64=0!=racer, agent+0x3C=0, racer+0x5B0=0, laps/+2B4/state/+2BC=0 → completion body 从不运行，fallback Unlink）；`sub_44E620`（7C4CF8=0 全 5 dump → body skipped；0x8AA3B8 3 triples / 0x8AA3DC 4 triples + 四态 float 立即数已断言）；`sub_41F220`（256 slots BC[6*i]=0,C0[6*i]=−1 → always −1；flags&1 row flip 仅单测）。
- **w4b2**：`sub_548660`（0x5C3958=1,5C3950=1→non-overlap helper 0x564869；overlap reverse-copy 仅合成）；`sub_4010E0`（5ABC08=0,5C39A0=1,825818=0,5C39B8=0,5C39AC=0,5ABBF*/5ABC0*=0,5CB410=0,5CB010+256 zero,callbacks 5C39C4=548DAC/5C39BC=573D80/5C39C0=54D5F0；fatal path 未执行；修正 filter EAX=Text、callback 顺序 5C39C4→5C39BC→5C39C0）；`sub_548540`（5C399C=48396; /270=179 rem66→budget1179；每 dump 恰一 block header size 48396（pairfinal 0x05BA1A10,user+16,next 0x05BAD730=768B）；但 5C4308=0 gate closed,9F0348=0,5C6214=55E340；归因不唯一）；`sub_4FB400`（82650E=0,826512=0,82650C=1,82651C=0,826518=0；7 个 826168[28*i]=0；idle dispatch OfflineSlot0 no-op；backoff 2000→1940,1830,1670,1460,1200,890,530,120,−340；loop/mode2/3 合成）。
- **batchA**：`sub_547DE0`（5C39B0=1,5C4308/5C4284/5C430C/5C4310=0,5C6240=0x40；**54D940 是 jmp 567900 文件槽 close 不是 malloc**；handle 栈局部）；`sub_517360`（8535D4/8535BC/8535E0=0；IAT 0x58F634=SetEvent 非 Sleep；a4 在 +0x54）；`sub_49F4B0`（72B5BC=0；多数调用点 xor eax→写0；18/36 分支未观测）；`sub_4510F0`（5B0718=[1,2,2,2,2,1,1],5B0734[1]=0xA8,off_5B076C[1]=0x679654→0x5C45D8,7C4B80=1==67BE74[0]；**寄存器映射修正 EDX=原EAX,ECX=原EBX,EBX=原EDX,stack=原ECX**）；`sub_536A10`（729284=1 关 sub_536110 体门→返回输入；8ACED2 首条 FFFF0000/+20=5/+40=0x20008）。
- **batchB**：`sub_451120`（类5元数据 5B0718[5]=1,5B0734[5]=0x6c=108=27*4,off_5B076C[5]=0x679664→*0x679664=0x5c45a4）；`sub_56DF30`（9EC358=0,9EC374=0,9E9510+0x8c 10 dword 全0）；`sub_42E0F0`（729284=1,5AEBF4=1 gate 关；7C3D00=100,5CF090=[43,41,41,42,41],5CF098[0]=0）；`sub_413550`（5CCB94=0 表指针未装；5CF098 32 handles a2==1→slot {11,12,13,23,24,25} 全−1；4 bank handles 全−1；5AC940 144 对 [base,kind] 全量验证）；`sub_413330`（87EE80=0,5CF0D4=−1；递推下一返回 [0xA71CCCE5,0x32728A59,0xA2998627,0x01375402,0xED3D34B1]→slot [33,33,43,42,37]；gate 关 525210 未入队）。
- **batchC**：`sub_481E40`（726C10=0,726C14=0,726D00=0 与初始化 1/2/tick 矛盾；dump 是 484B80 关闭后状态；输出未保留）。
- **batchD**：`sub_4E5530`（7 探针×5 dump 全返 0：8AF090→91FB188→+28=0；8AF1B0→91FB148→+28=0）；`sub_536110`（729284=1 门关；43 条网格记录/171 tile 覆盖校验；rec30=39 vs rec42=10；clip 阈值 x[0,3840] y[120,2040] z[0,1]）；`sub_5467E0`（9E6CA8=1,9E6CA4=0x49FC/3C5C/4918/28A8/3B10,9E6CA0=3E8/1C0/1B8/1C0/1D4,9EA9D0+16=0；GetCurrentThreadId 返回值未保留）。
- **capture 未解锁**：`sub_537F30`、`sub_5354F0`（hook 已装无错但 dialog 帧未调用，gate=0 实测成立；保持 partial）。

## 4. 旧实现 bug 修复（Round594 bugfix，commit `bdc5d0af` cherry-pick `15f78108`；+3 tests）

- `sub_49A940`（batch171）：qsort 排栈上槽指针数组，`word_72B3F4[sorted_pos]=original_slot`；旧断言 [1,3,0,2]→[2,0,3,1]，加 dump count10 [4,8,1,0,9,5,6,7,3,2]。
- `sub_53F490`（batch259）：local 文件名改车辆 model 名（kind5 model+toggle），shp1/shp2 仅 v49[26]；新增 dump 字符串测试。
- `sub_49F240`（upgrade18）：fallback font_lookup 传 dword index `normalised<<2`（=4*selector；asm selector<<4 字节偏移）；旧 [2]→[8]，selector1→4。
- `sub_473250`（batch179）：新增 one_past [u8;4]；index==count 返回 +816+4*count one-past word；旧 None→Some，加 object2 [5,51,71,127]/object3 [89,116,151,127]。
- `sub_4CFA30`（batch195+upgrade39）：归属注释纠正（hud_plan 0x5F10063F quads：draw7155=4D4E80 slot10 idx1，draw7177=4D6FE0 slot7）；**shift 语义修正 `dword_853A9C*flt_599713`=2160*0.5=1080（旧 time*0.5 错）**；参数 time→dword_853a9c；加 dump rect6=[0,0,558,396]→(x0,y0,w,h)=(0,0,396,558) 色0x2F007F00 与 draw6989 16 顶点对齐。
- `sub_4E1F10`（batch259）：补 inv_depth ×1.05；旧 0.5/65535→0.525/68811.75(bits 0x478665E0)；5 组 dump depth→rhw bits 逐位断言。
- 6 个旧 helper 无生产默认路径调用（grep 只命中同模块定义/测试）；默认行为无影响。clippy 无 error；workspace 5385（当时）passed。

## 5. 受控采集 R593-A 成功（attempt6；build/recon/agent_round594/capture_A/）

- 规程：fresh copy target/tmp/retail594_A（NoMovies=1）→ 正常启动 → late attach frida → hooks → dialog → capture → cleanup。多次 attempt（1 present abort、2–5）后 attempt6 成功。
- 产物：`attempt6/{manifest.json, events.jsonl(811), blobs(419), state_at_trigger.json, dialog_snapshot.full.bin(547,794,944 B), screens/}`；`attempts_summary.json`、`REPORT.md`、`ledger_rows.json`。
- dialog 时刻 state_at_trigger.json：**dword_729284=0**, 8287C0=8, 8ADA84=1, 8ADBF4=0, 8ADC00=6, 8ADBFC=2171, 9E6D54=2172, 821B30/34=359/202, 681710=0, 742C=0, 853A98/9C=640/480；title "Select race type:"，labels [Single Race,Hot Pursuit,Knockout,Tournament,Cancel]，bounds [127.5,225,352.5,415]，726C20=1,726CF0=5,726CFC=320。
- 关键事件：G03 #560/#562/#563（见上表）；G02 #575/#576（见上表）。G01/G04 未被调用。
- 偏差：E:\NFS4 的 vulkana.dll 是 Rust driver（1,125,376 B e9cb02ea…），vb+0x69208=0x409e100f 非 export 指针 → 改用 export `_THRASH_flushwindow@0` RVA 0x71230（0x73201230）做 present watchdog（1.5s presentSeq 76–90 通过），未换 driver。attempt6 无本驱动按键注入，dialog 由游戏自身前门自动流程在 attach 后 11.3s 出现（多次 attempt 同样自发进 dialog→race）。
- full dump 完成时 dialog 已关闭（dump 是下一 menu page，仍 729284=0）；dialog 数值以 state_at_trigger.json 为准。
- cleanup：所有 attempt killed own pid、frida detach、copy 删除；E:\NFS4 全树 1304 files / 526,164,123 B unchanged（tree hash 772d1cb0…f87aba）；无 nfs4 残留、无 RenderDoc、retail594_A 不存在。

## 6. 下一批（自动继续）
1. 继续从 4737 analysis_only 里按 callers/核心度选批（下一批可继续 20–40 函数）；也可处理更多 partial 解锁（R593-B/C/D/E）。
2. 旧实现 bug 清理（本轮已修 6 个；其它 lossy sketch 仍待）。 
3. Stage1 剩余 45 gap 中 44 需新采集；Stage4 debug env 未 promote（默认 extra 1821）。
