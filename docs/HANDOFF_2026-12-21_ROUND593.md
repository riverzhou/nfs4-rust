# Round 593 交接：Wave2 余 8 + Wave3 全 20 + Wave4 前 13 完成（16 verified / 24 partial 净增），修 4 个旧实现 bug，新采集规划 23 gap/11 run

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；未实际启动零售。HEAD 前 `c24d9d63`。本轮 8 个子代并行（wave2-c/d、wave3-a/b/c、wave4-a、bugfix-old、capture-plan）。

## 1. 计数变化（Round593 末）

- 起始：verified 774 / partial 22 / analysis_only 4822 / out_of_scope 751 / untouched 0。
- **结束：verified 790 / partial 46 / analysis_only 4782 / out_of_scope 751 / untouched 0**（总 6369）。
  - +16 verified（含 sub_4448D0 原 Round591 partial 行→verified）；+24 partial 净增；−40 analysis_only。
  - 处理 41 个函数：Wave2 余 8（4+4）、Wave3 20（7+6+7）、Wave4 前 13；16 verified、25 partial 判定（其中 4448D0 此前已是 partial）。
- `cargo test --workspace` **5382 passed / 0 failed**（5325 + 55 new tests + 2 bugfix tests；log `build/recon/agent_round593/lead/cargo_test_workspace_final.log`）。
- `scripts/check_alignment_policy.py` OK（790 verified）；`check_doc_links.py` OK。
- 新模块（crates/nfs4-engine/src/，只在 lib.rs 加 `pub mod`）：`retail_dump_align593_w2c.rs`(10 tests)、`_w2d.rs`(5)、`_w3a.rs`(8)、`_w3b.rs`(12)、`_w3c.rs`(7)、`_w4a.rs`(13)。各 `build/recon/agent_round593/wave*/ledger_rows.json` 已由 `build/recon/agent_round593/lead/apply_ledger_rows.py` 合入 `docs/FUNCTION_ALIGNMENT.md`。

## 2. 升级为 verified 的 16 个

| 函数 | 子代 | 关键 dump 数值 |
|---|---|---|
| sub_434690 | w2c | 内存快照 sub434690_trace.json 500 条事件 / 20766 record 全重算一致：accepted 15824、mismatch 0（emit_front13237, skip_back2760, emit_tex80002207, skip_common2182, emit_or10 380）；pairfinal 655B94→655A54 [+0x2C]=500.0；gstatecheck2 655AA4 [+0x2C]=150.0、686370=1；7C84A4=0 |
| sub_4CB810 | w2c | pano ring：v79 bits 0x3F11D83A→v78=9；16 次 descriptor 分配、v70/v71 48 f32 bits 全等；journal draws 7244..7249 (tex 203,204,197..200 / state 5..10) 24/24 未裁顶点 max\|dx\|,\|dy\|≤2e-4 px、rhw 相对≤1e-6。alternate source-order 分支 7C84A4=0 未观测 |
| sub_43E5D0 | w3a | **实际是 camera kind2 跟随相机位姿（旧“车轮位姿”废弃）**：gstatecheck/gstatecheck2 raw camera kind2 0x65B030 位置 3/3 f32 位精确==公式输出；pairfinal 最大残差 0.001976 |
| sub_5400A0 | w3a | 5 dump 5C3804..10=[4,4,4,4]、7C3C98..A4=[2,3,5,1]、下游 8B0FC0 4×4 网格 16 值全 4；零初态 mode0/a1=1 精确产生 dump 值 |
| sub_4448D0 | w3a | flags [5,0xB×7]；racer0 flags&4→1.0，racer1..7 flags&1→1/flt_676118=1.0；mass/初始化字 40/40 对齐。旧 0.8 需 flt_676118=1.25（dump=1.0）、67611C dump=3.0 不是 1.1 |
| sub_46D730 | w3b | dump 界限 689500/04/08/0C=0/0/3840/2160、状态 689510/14/18/1C/20=365/460/0/0/0、fSwap/vtable(74C4D050)/[vt+0x28]=71274EB0(vulkana)、off_5C3A10=0x4EC6F0、821B38=0；空报告不动点 + dump 界限夹紧/按钮位型/swap 公式。缺口：无 HID 事件稳态（增量/按钮切换无事件轨迹） |
| sub_466C40 | w3b | 5 dump 81AAC0 active[16]/81AB38 menu[32] == input.json；inputlive2 5C3AD0[0x11]=1(W)→slot12 57001104 返255→复刻 4DF090 得 81AC38=0x07000000（81AC3B=7），5 dump 全等；inputlive scan[0]=1 不命中→0 |
| sub_56AD10 | w3b | 5 dump 5C3930=16、5C448D=120、两 DNIW 结构 5C44A8/5C44E0 的 +28=16,+29=120；全分支表单测 |
| sub_4CF010 | w3c | raw 0x8108BC 8×7 standings 表从 racers/表逐位复现；gap0 由 racer+0xF4=0 导出 |
| sub_4CB3E0 | w3c | journal draws 7211..7225→phase v24=2，bottom palette colors exact，clipped top colors blend t=0.58 |
| sub_4C93B0 | w3c | 8287C0=8、7C4CF8=7C4CFC=0→SUND，8AA39C=7C8AC4，7C8A78=1 + SUND 常量 |
| sub_4BFB00 | w3c | fog slice 1065→0xFF9696C8/49 == raw 741CB4/741CB0，8287D0=1，dispatch (15,value) |
| sub_4734F0 | w4a | 5/5 dump 0x68A224 节点链恰 23 项==0x68A094[0..22]；23..49 为 0；越界返 0 |
| sub_473250 | w4a | 23 cached 对象、计数 [9,8,2,2,10,…]、127 个 +816 四字节 UV 记录逐项；最后索引 +880/+884 全 0（115/115 跨5dump）；a2==count 按零售 `>` 读 one-past word |
| sub_4CFA30 | w4a | 7C4BEC=0/7C4BF4=0/7C4CA0=0/rec0[1]=1,[8]=1,[19]=0；4CEED0(6,1)=[0,0,558,396]→hud_plan draw0 (journal 6989) 16 顶点 x/y f32 位级全等，首四元色 0x2F007F00；rect9 分支未执行 |
| sub_539120 | w4a | 5/5 dump 655B9C=135、43ADC0(0)=1065>>3=133；block133 136 个 code 生成 8ADED4 恰 16 非零 {0..7,128..135}、指针 0x5E05B4+1512*i 全等；24 记录=23×code13+1×code100（block4 k0, xyz bits 0x431F958E/0x41C9EC48/0xC28AAAF0, radius0.25） |

## 3. partial（25 个判定；24 个净增）与缺口

- **w2c**：`sub_527010`（5 dump 8×80B 候选表全 0、racer+0xA0C/+0x5A9=0 → 只见 (0,None) 早退；正掩码分支仅公式）；`sub_50EF80`（5 dump 681DD8=0 且 681DD4=0 → caller 循环 count0，从未被调用；投影/阈值常量已 dump 断言但无 +824/+828 输出）。
- **w2d**：`sub_543BA0`（8B1BCC=0，5448E0 的 ==2 门关；数组/arena 0）；`sub_4D0EF0`（7CBABC/C0=0、81156C=0、81A5D0[0]=0；rect 0x81154C 原始 f32 [76.5,4.5,526.5,391.5]=[y_min,x_min,y_max,x_max] 即 x∈[4.5,391.5],y∈[76.5,526.5]；137 dump 路径点全在 rect 内，journal state75 draws7010..7146 136 条中心线与 dump 变换逐点 max err 2.14e-5px；裁剪分支未触发）；`sub_4F36B0`（7C4CCC=0；5CF3B0 stride548 12 对象 byte4=0/byte6=0/mode160=0/flags504=0；86FA88=0/86FA60=NULL；常量 bits 0x3FEF1C71C71C71C7/0x3C638E39/0x3FC45F308DCD99B8；12/12 预测返1 非观测）；`sub_455870`（687B9C=0x46AC50、8287C0=8；fade 全局实测 5B0830/34=0.8f/0.2f（旧 ledger 0.75/0.25 错）；journal nv=3 5316/5360 z 逐位==f32 0.8*(1−rhw)+0.2；余 44 不可能是其输出；同公式 inline/454CD0 也发→不能归因）。
- **w3a**：`sub_44A510`（入口门 5 dump×8 racer 全 false：7C4CD4=0 且 racer+1400=0；部件表 121 条实读）；`sub_50BFA0`（40/40 racer +0x974/+0x978=0.0；local_road_normal.y≥0.9；matrix/lift 是栈局部无持久值）；`sub_440030`（kind16 @65DBF0 init=1 subtype=4 handle=−1；7C3CA8[0]=2 且 660EF0 含2→fallback 取 2（不是0/1）；成功 lookup 路径不可达）；`sub_406020`（7C3D4C=0,8287C8=1→+612=0xFFEFEFFF；**+608 实际是 200.0 非 300.0**；无 live 输出对象命中）。
- **w3b**：`sub_54F4E0`（9ED650 的 +36/+1072/+1074/+1084/+1088/+1096/+1100 全0、+1121=1、off_5C5974=0x55AF80；108/450 早期门控与重取流程已纯函数化，接受450后无观测）；`sub_49FF10`（7C4BEC=0,7C4BF4=0,7C4808=0 主状态机跳过；5B8560 混淆串减9="BATHURST"，off_5B856C 22 表解出 ACAR..RESETYA；无 live 输出）；`sub_4ACA70`（98 节点/36 列表节点/99 项列表表/6 个列表索引实值；无调用/返回观测）。
- **w3c**：`sub_51C6D0`（5-dump timer snapshot 不变量 + next-period rule；mode0/render0/period<boundary 所以 dispatch 未观测）；`sub_528D40`（gate 验证；slot0 200 记录全 0）；`sub_52C7B0`（语义纠正：EA STREAM greedy decrement 不是倒计时；每 dump 一条 live STREAM header mode2/thr0/flag0/level 193100 或 194712；无 per-call delta）。
- **w4a**：`sub_53F490`（字符串/车辆输入解析齐全；5 dump 0 条生成路径字符串留存；**旧 batch259 错：分支文件名是车辆 model 名不是 shp1/shp2**）；`sub_48C330`（728B00..728D00 全 0；r593_48c330(全零)==[0;41]==dump 728C24..728CC4）；`sub_48B890`（7C3D68 96B 转储；公式 indices (5,3,1,1,1,0,3,1)；派生全局 728B14..38 全 0 未执行）；`sub_4820F0`（dump 保留的是 481A00 输出；4820F0 会写 [165,225,315,415]/240 → 非最后写入者）；`sub_4AFED0`（68DB34 item0 pre-state：count=1,@108=0,@112=0,@12=320,@14=10,@42=100,@44=29；预测 @114=0xFFFF,@42=200,@44=57,@124=12,@126=504,@132=49；0 个 post-state）；`sub_490100`（729450=0 gate 关；else 应写 365/480 而 dump 121/281；5B8468=0x3F800000 非 0x3F666666）；`sub_48C800`（728B10=0、两 96B 记录全0、728CC8/CCC/7C4BF4=0、41 输出全0）；`sub_49A940`（count=10,stride=804,首 dword [4,8,1,0,9,5,6,7,3,2]；word_72B3F4 全0/72B408=0 未执行；**旧 batch171 方向反了**：qsort 排栈上槽指针数组，word_72B3F4[sorted_pos]=original_slot_index）；`sub_49F240`（dump rows 宽 [66,63,53,67,40]−5→真实返回 [61,58,48,62,35]；729284=1,640.0,3840,72B5BC=0,5C3998=0；无原始 52F9D0/552840 宽度留存；**旧 16*selector dword 错：fallback 是 dword_5B8490[selector<<4] 字节偏移**）。

## 4. 旧实现 bug 修复（commit `38d50720`，cherry-pick `bbbf96aa`；测试 5325→5327）

`crates/nfs4-engine/src/` 旧 helper（只被测试引用，无生产调用）：
- `retail_align_batch259.rs::sub_4e1f10_alpha_scale`：截断→`round_ties_even()`（x87 fistp）；dump depth bits 0x42ADC9D1=86.89417→87→因子169→0xa8939319；旧断言 1.5→0xFF00 改 0xFE00，新增 ties-even 2.5 与 5 个 dump depth bits。
- `retail_align_batch258.rs::sub_5354f0_cell_quad`：y 式 sin→cos（y=cos*v12+(sin*v14+a4)）；angle0 y=220/221 非 200；π/2 断言更新。
- `retail_align_batch250.rs::sub_454100_transform` 与 `retail_align_upgrade56::sub_435280_upgrade`：补投影乘子 ±1446.825927734375（bits 0x44B4DA6E/0xC4B4DA6E）；新增 block133 bbox 四角投影 (8495.9482,687.7086)/(-3511.1851,686.0178)/(5259.7178,928.3847)/(-2205.6851,929.0327) flags16,16,2,1 AND0。
- 残留 UNKNOWN：4E1F10 旧 inv_depth 仍缺 ×1.05。其它 lossy sketch 未改（见 HANDOFF_ROUND592 §2.3）。

## 5. 新采集规划（capture-plan，只读规划未启动零售）

产物 `build/recon/agent_round593/capture_plan/{REPORT.md,capture_plan.json,gate_verification.json,verify_gates.py}`；verify_gates 5 dump **122/122 PASS**。
- **23 gap / 11 run**：Primary partial 17 个全部需新采输出；另 6 个 supplemental 分支缺口（view1 mirror camera、clip fallback、非零 scale 光源、live quaternion 等）。
- **Top1 R593-A**：前门菜单/dialog `dword_729284==0` → 一次覆盖 sub_537F30、sub_5384D0、sub_49F990、sub_5354F0（4 个）。
- 后续：R593-B normal race hook-only（509BE0 近距分支、54BB10、435280 view1、454CD0 clip）；R593-C pause/results overlay（51DC70、51E030：853B74==1 && 7C4BE4==2）；R593-D sun-facing camera（4CCCF0、4E41B0）；R593-E Hot Pursuit/特殊赛事候选（4D8050、430450：7C4BF4==3 / 661A7C>0）。
- 关键发现：**gstatecheck2.full.bin 已有 view1 mirror camera**（0x828FE8[0]=1、686370=1、655B94=655AA4；basis right/forward 取反 up 不变；translation x/z 取反；guard 0/3840/0/2160）→ S01 可复用；`687BBC` 由 46CA20 从 framebuffer 2×2 采样（4CCCF0 写 687BB4/B8 后），不是手工开关；`51DC70/51E030` 对应暂停/结果 overlay；`555C10` 对应 FMV（copy 的 ini NoMovies=0）；`4D8050/430450` 强候选 Hot Pursuit/特殊赛事但需自然状态确认，不盲目写 gate。
- 5 份 dump 原始 0x853B5C = pairfinal559/gstatecheck466/gstatecheck2 468/inputlive669/inputlive2 674（旧文档 tick450/452 是 golden 标签）。
- 规程：clean copy / late attach / IAT-only watchdog / full dump / 清理 / 授权边界逐项在 capture_plan。

## 6. 下一批（自动继续）
1. Wave4 余 13（sub_402210、44E620、41EC50、41F220、438250、545B30、547C8C、545990、4FC9D0、548660、4010E0、548540、4FB400）+ 之后从 4822 analysis_only 里继续选。
2. 按 capture_plan 执行 R593-A（需用户授权范围内的受控采集：clean copy/late attach/IAT-only/cleanup）解锁 4 个 partial。
3. 继续旧实现 bug 清理（w4a 新发现的 49A940 方向、53F490 文件名、49F240 fallback、473250 判界、4CFA30 归属；4E1F10 inv_depth×1.05）。
4. Stage1 剩余 45 gap 中 44 需新采集；Stage4 debug env 未 promote（默认 extra 1821）。
