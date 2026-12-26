# Round 375 交接：sub_4C9C30全函数补齐→诚实5618 verified；rival main-order静态排序落地；RDC UBO证明alpha test OFF

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（rival排序已落地但成员snapshot未删；HUD/live writer与alpha补偿待据证处理），
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。

## 1. 阶段2：upgrade73补齐sub_4C9C30全函数，诚实恢复verified

- 0x4C9C30..0x4CA0FD全1229B/315 instr：六角度sin/cos、倒数/夹取/零默认/两重回绕、
  flt_7C859C/A0、四元前缀、sub_546CB0/sub_547270→light.sun_x/y/z、16.16 palette渐变、
  dword_7C84A0/7C8B64、dword_7C8ADC/v12/max→flt_7C8B20、dword_7C8B64=0xFFA0A0C8、
  sub_4F7340 **1+16+17=34次**回调顺序与EAX16；未初始化v12[16]显式作为输入避免栈垃圾定值。
- 4新tests（pairfinal palette/ring/sun；branch gates/defaults/wrap；band_scale/f7340 seq；
  sun axes）；p2-upgrade73行替换为verified。inventory **5618 verified /0 untouched /
  751 out_of_scope**，purepartial0；oos审计脚本期望更新后40/40 PASS。

## 2. 阶段4 p4-next：rival main-order静态排序落地

- `retail_runtime_layers.rs`新增`rival_main_part_priority()`：按sub_50DD60高LOD part顺序
  OC→ODL→OD→OH→OLM→ORM→OS→HB→OT→OL→ORB→OLB→HLFW→HRFW→HLRW→HRRW→HRMW→HLMW。
- `build_rival_mesh`的order_valid改按`(part priority, FCE index)`排序，不再按旧journal数组
  顺序；新测试`rival_main_order_is_static_part_priority_then_fce_index`，runtime_layers 8 passed。
- 旧`RIVAL_MAIN_DRAW_ORDER`仍用于成员/排除过滤，未删除（209/210/211重复/缺失FCE映射、OH ties
  待消歧）；206 UV snapshot保留。dense target/regression PASS、sparse22/22、全部采样pair_bad0。

## 3. 阶段4 p4-sky：RDC UBO直接证据证明alpha test全OFF

- 解压pairfinal.rdc的Internal::Initial Contents有3个eResDeviceMemory；resource404 4MB为UBO
  ring；按XML vkCmdBindDescriptorSets pDynamicOffsets每draw offset=drawseq*256定位7404条
  256B record（布局0x28 alpha_ref、0x2C alpha_func、0x50 flags与engine renderer一致）。
- **7404条flags仅0x24×6758/0x04×646，bit1(ALPHA_TEST_ENABLE)恒0；alpha_ref/alpha_func全0**。
  FNC1 draw1666/1661/1658/1654与IGAT draw1642/1645均flags0x24/ref0/func0。结合journal无
  SetState36/64与反编译唯一入口→frame1455 alpha test明确OFF，没有可恢复的FNC1/IGAT阈值；
  engine prop_alpha state36=89/state64=6是无capture证据的补偿（本轮未改；下轮据证据处理）。
  注意RDC UBO为capture-start snapshot、journal当前帧也无alpha state；仍缺当前帧driver .data写回值。

## 4. 阶段1 p1 live HUD定位与writer尝试

- 纠正R374误判：旧pairfinal 0x1003fc00..1004d180是full.bin文件偏移非VA；file offset→
  VA0x1e71fc00(range0x1e670000..0x20670000)。旧stream16B Rvx pattern
  `00000000000090428000803700ff7f3f`在fresh进程Frida enumerate rw ranges+Memory.scanSync
  成功动态定位（run1 pid12904 match4 in0x1b8c0000；watch pid13756 match4 in0x198e...；
  最后run match15 in0x180b...），ASLR/heap每run变。
- 最后run armed0x180bcbe8页MemoryAccessMonitor2s抓23 access(46 msg)：22 read from
  D3D12Core.dll@+0x6b701148 addr0x180bc86c、1 read ntdll；write0（页粒度被driver读先占，
  未捕获target写EIP）。monitor/rearm可用；下一步运行中scan一出现就arm抢首次写、或安装cdb
  硬件watch、或hook vulkana `_THRASH_drawtristrip@8`取caller/bt。

## 5. 最终门禁/present

- `cargo test --workspace` **5217 passed**；engine/assets/memory/gfx clippy rc0；
  sparse22/22 PASS；dense target/regression PASS；26 unittest OK；racer69 OK；memory replay5/5 0差。
- present target PASS后report-only新指标：engine PNG SHA
  `33c760860fd36a99cd9e1e13e0692df266d6b49512ad27bca7e47c2b30a56a38`；
  **MAE0.003398679/255、max_abs65、diff37,993(0.458056%)、PSNR62.579193dB、alpha-only0**
  （R372 0.003405752/38031）。仅report-only记录，rival排序改动由反汇编/数值证据决定。

## 6. 下一步

1. **阶段4 rival**：把`order_valid`成员选择从旧snapshot id集合移到FCE part/facing/visibility
   静态规则；先消歧209/210/211重复/缺失FCE与OH ties，确认生成集合与journal3515项完全一致后
   删`RIVAL_MAIN_DRAW_ORDER`；206 UV来源另查。
2. **阶段4 alpha**：RDC UBO证明ALPHA_TEST_ENABLE=0/ref0/func0；下轮据数据证据审查并移除或
   替换engine prop_alpha state36=89/state64=6补偿，先dense/regression，present仅after报告。
3. **阶段4 HUD/live**：Frida动态scan已成功；下一步运行中scan一出现就arm抢首次写、cdb硬件watch、
   或hook `_THRASH_drawtristrip@8`取caller/bt，抓HUD builder writer EIP回IDA。
4. **阶段2**：inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 7. 证据

```bash
python scripts/check_alignment_policy.py    # 5618 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 5217 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps
bash scripts/check_stage4_rvx.sh
bash scripts/check_stage4_dense.sh --mode target
bash scripts/check_stage4_dense.sh --mode regression
python -m unittest tools/memory_recon/test_stage4_dense_gate.py
python tools/memory_recon/audit_out_of_scope.py # 40/40
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round375/present_final
bash scripts/check_memory_replay.sh
```

证据（`build/recon/agent_round375/`）：`p4_rival/REPORT.md`、`p4_sun/report.md`、
`live_watch/`、`present_final/present_compare.json`、`dense_audit_final_tracked.log`。
