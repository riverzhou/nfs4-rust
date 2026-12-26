# Round 374 交接：诚实回退sub_4C9C30→5617 verified+1 partial；Stage4 rival静态机制定位/alpha live证据缺口

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（rival main-order静态机制已定位、待实现；HUD需live watchpoint），阶段1/2 partial，
阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target PASS后report-only。
maxGoalRounds=130，revision2，active/armed。

## 1. 阶段2诚实回退：legacy sub_4C9C30 verified行仅覆盖天空渐变子集

- p2-r176审计 `sub_4C9C30` (0x4C9C30..0x4CA0FD,1229B) verified行：末列
  “palette verified；函数其余(fog/particles remain partial)”是真实未闭合。
  `scene::retail_sky_palette`仅覆盖0x4C9E2D..0x4C9F8D的17色渐变循环+尾写dword_7C850C。
  未移植：0x4C9C44..0x4C9CE3 sin/cos六角度；0x4C9CE9..0x4C9E00归一/回绕/四元前缀；
  0x4C9E06..0x4C9E2C sub_546CB0/sub_547270→light.sun_x/y/z；0x4C9F82..0x4C9FD8；
  0x4CA00F..0x4CA0EE band_scale/16+17次4F7340等。
- 主控恢复该行为 **partial**（不overclaim）。inventory **5617 verified /1 untouched /
  751 out_of_scope**，purepartial **1**（sub_4C9C30）；751全量审计脚本更新期望后
  **40/40 PASS**；台账唯一verified=5617仍与inventory一致。

## 2. 阶段4 p4-next：rival main-pass真实生成机制静态定位

- `0x50FC70 qsort(sub_50FC00,dword_661A60)`只排车辆不排三角形；
  `0x50ED00→0x50DD60`车辆绘制按LOD硬编码part顺序调用
  `sub_4EDAE0(car+646,part_name)`查part index→`4F0E00/4F1120`→`4F0A70`。
  `4F0A70`从partFirstTri按132B stride遍历partNumTriangles，按FCE/runtime index
  升序append链表，无comparator/重排。高LOD part顺序：
  OC→ODL→OD→OH→OLM→ORM→OS→HB→OT→OL→ORB→OLB→HLFW→HRFW→HLRW→HRRW→HRMW→HLMW。
- slot209轮组段142/142 journal draw用exact camera/model投影匹配(max0.020375px)，
  四strict升序块：HLFW32/HRFW40/HLRW30/HRRW40。旧`RIVAL_MAIN_DRAW_ORDER[0]`
  仅118/142相同，24个是Round325对称轮组错误映射；例rank460 draw6613旧FCE875:HRFW，
  实际FCE747:HLFW误差0.01125px；rank491 draw6644旧FCE752:HLFW实际FCE870:HRFW误差0.00909px。
- 全部7槽非OH可投影draw中，212/213/214/215四槽逐三角0 mismatch（518/598/431/354
  matched,max≤0.00277px）；209/210/211余差来自旧snapshot→FCE重复/缺失映射歧义。
  206 UV仍UNKNOWN：main path读到的UV全来自4EEE40从FCE main triangle复制，
  4F0580/4F0A70不写第二套UV。下轮按规则生成main order并重标定209/210/211候选，
  全3515对上后可删RIVAL_MAIN_DRAW_ORDER；206 UV继续保留snapshot。

## 3. 阶段4 HUD/alpha残余/Stage1 live-watch

- p4-hud：静态反查HUD init链4CE720→4D0310(POS)→4F7340→4CE870→4D24C0→
  4D0550(scale)→4CE9B0(HUD98)→4DC260→4DDF90→519890→4D9B90；4D0310/4D0550只产生
  16元素rect数组(5布局)，非221 draw；4D24C0只是Opponent list行位置；无static208
  per-quad顶点/UV读取点/公式。仍需live retail watchpoint@0x1003fc00或hook THRASH Draw。
- p4-sky tracked negative：journal全帧基线alpha_test=false/alpha_func5/ref0；全686
  SetState keys无36/64，92快照也无。反编译唯一alpha-test入口state0x24→sub_10034BF0→
  byte_11095ACC/ref dword_110971B8；RenderDoc XML 10 pipelines alphaToCoverage/ToOne全0；
  pairfinal full dump不覆盖driver .data且vkCmdPushConstants=0。engine prop_alpha
  state36=89/state64=6仍是无捕获证据的渲染补偿；现有数据不能恢复FNC1/IGAT阈值，不改源码。
- p1 live-watch可行性：Frida17.24.3可attach到32-bit build/game_test/nfs4.exe
  (auto_race后threads39；E:/NFS4未碰，无残留进程)。旧HUD顶点流地址0x1003fc00在fresh run
  不存在(非稳定)，需动态定位；Frida JS无Thread.setHardwareBreakpoint，MemoryAccessMonitor
  页粒度可arm；本机无cdb/windbg/x64dbg/CheatEngine/procdump。给runbook+候选watch VA
  (racer_table0x661ac8/count0x661a64→base+字段)；本轮未捕获writer EIP，不伪造成功。

## 4. 最终状态

- 本轮无Rust源码改动；沿用Round373 `cargo test --workspace` **5212 passed**、clippy rc0、
  sparse22/22 PASS、dense target/regression PASS、26 unittest OK、racer69 OK、memory replay5/5。
  present report-only保持 **MAE0.003405752/255、max_abs65、diff38,031(0.458514%)、
  PSNR62.576238dB、alpha-only0**；阶段4仍partial，阶段5关闭。

## 5. 下一步

1. **阶段4 rival**：按50DD60 part顺序+4F0A70 FCE升序生成main order；重标定旧snapshot在
   209/210/211的重复/缺失FCE候选，全3515对上前保留/逐步替换snapshot；206 UV另查来源。
2. **阶段4 HUD/live watcher**：动态定位HUD顶点流；Frida MemoryAccessMonitor页粒度/找调试器
   硬件watch，抓builder writer EIP回IDA。alpha FNC1/IGAT需driver .data draw-time证据。
3. **阶段2**：台账5617 verified+751 oos+1 partial(sub_4C9C30)。补全该函数其余分支可回verified。

## 6. 验证/证据

```bash
python scripts/check_alignment_policy.py    # 5617 verified
python scripts/check_doc_links.py
python tools/memory_recon/audit_out_of_scope.py  # rc0, 40/40
```

证据（`build/recon/agent_round374/`）：`p4_rival/REPORT.md`、`p4_hud/REPORT.md`、
`p4_sun/report.md`、`live_watch/RUNBOOK.md`、`stage1_progress_report.md`。
