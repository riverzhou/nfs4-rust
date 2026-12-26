# Round 373 交接：最后2条untouched补齐→inventory 5618 verified+751 oos+0 untouched；未知缺口/Stage4残余审计

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（HUD/rival快照通用性需live retail/watchpoint），阶段1/2 partial，阶段3强制，阶段5
**未开始**。无参考图/MAE/SSIM调参；present after仅target PASS后report-only。
maxGoalRounds=130，revision2，active/armed。

## 1. 阶段2：upgrade72补齐最后2条untouched + out_of_scope 751全量审计

- `sub_470590` audio 0x470590..0x470647，48 instr/13 blocks：五路latch/清理/729284门/
  689DD0单次41F4C0(10,7C3CF0,1)及54AE20(689DF8,5,-1)按反汇编恢复、689DF8清0、
  tail 4BC880返回值原样回传。
- `fptc` timer 0x548850..0x54894D，69 instr/13 blocks：16.16有符号carry、delay边界/
  二次GetTickCount/timeSetEvent失败清uTimerID/5C397C/9E6D34+timeEndPeriod/成功保留/
  9E6D10 gate/9E6D30/5C4880唤醒顺序。
- upgrade72 8 tests通过；**inventory=5618 verified +751 out_of_scope +0 untouched**，
  missing_ledger_names=[]，purepartial0；主控将两条新row追加进FUNCTION_ALIGNMENT表。
- out_of_scope审计40/40 PASS：751=508 lib-only+237 thunk-only+6 both（514 lib/243 thunk），
  751/751 decompiled_ok且manifest ok；is_lib flags一致、无lib误标；thunk全量为224 IAT
  FF25（与224 imports名字匹配）+19内部E9别名→17目标。台账5618唯一verified=inventory，
  无重复/纯partial/缺名。脚本`tools/memory_recon/audit_out_of_scope.py`。

## 2. 阶段1收口：DUMP_UNKNOWN_GAPS量化

- 新增`docs/DUMP_UNKNOWN_GAPS.md` + `tools/memory_recon/quantify_unknown_gaps.py`：
  Racer190 fields/1004covered/1768unknown/27gaps(36.22%)；CameraPose61/372/28/4(93.00%)；
  RacerInfo23/104/8/2；AgentBlock17/96/8/2；FogRegion15/33/3/3；VRoad16/84/0/0；
  单列153个inferred已命名项、4 inferred scalars/1 inferred array、raw heap域、watchpoint优先级；
  未改YAML/golden/counts；Racer BIN ed71fec7…。

## 3. 阶段4审计（HUD/rival/残余）

- p4-hud：HUD main/mirror仍快照partial。static208的6160 f32 tokens中3528不存在于exe，
  严格(x,y)8-byte对仅1/1540偶合 → 屏幕坐标/UV为运行期builder计算结果，不是字面常量表；
  需live retail 0x1003fc00 write watchpoint/hook THRASH draw取writer EIP。
- p4-next：`RIVAL_MAIN_DRAW_ORDER` 7槽3515 tri非FCE升序（307665 inversions）；111个连续
  同part block中95个单调覆盖2472/3515项，粗粒度OC→ODL→OD→OH→OLM→ORM→HB→MB可解释70.3%，
  但各车型轮组分段不同/部分block非单调，不能生成通用顺序；顺序影响alpha63合成。206 UV1740条
  与main UV 0/1740 exact(delta0.062..0.96)非复制/重排，暂无通用公式。新增
  `rival_journal_snapshot_shapes_and_206_subset`护栏测试，retail_runtime_layers 7 passed。
- p4-sky：残余present分类tracked negative。官方MAE0.003405751672/max65/diff38031/PSNR62.576238；
  47.33%绝对误差来自仅差1级的36147px，≤7级占57.81%，780个>7px(0.0094%图像)占42.19%；
  FNC1 tex107占误差24.50%(UNKNOWN alpha edge)、tex1 17.05%(11753/11847仅差1级、blend/sampling)、
  IGAT8.44%(UNKNOWN alpha/underlay)、rival209 8.02%等；无新可由内存/journal证明的公式错误，
  未改源码。

## 4. 最终门禁/present

- sparse22/22 PASS；dense target PASS（both25401/eonly0/jonly0/neither3399,pair0,
  zmax1.607e-5,rhwmax1.996e-5）；regression PASS；26 unittest OK；racer69 OK；
  memory replay5/5 0差；`cargo test --workspace` **5212 passed**；clippy rc0。
- present report-only无视觉逻辑改动重新运行保持 **MAE0.003405752/255、max_abs65、
  diff38,031(0.458514%)、PSNR62.576238dB、alpha-only0**；engine PNG SHA `ff343ab1…`。

## 5. 下一步

1. **阶段4**：HUD main/mirror与rival main order/206UV快照是最后明确通用性缺口。HUD static208
   坐标/UV非exe字面表，需live retail write watchpoint/hook THRASH draw取writer回IDA；
   rival需从draw-list排序生成函数及206 UV第二通道合成/绑定来源定位。present残余
   MAE0.003405752中±1占底噪、高幅集中FNC1/IGAT UNKNOWN alpha边，无新可证公式错误。
2. **阶段2**：inventory=5618 verified+751 out_of_scope+0 untouched，台账purepartial0，
   oos审计40/40 PASS。后续审计/维护完整性和阶段4支撑。
3. **阶段1**：DUMP_UNKNOWN_GAPS量化完成，CameraPose余28B/Racer1768B等需watchpoint或归档。
4. 阶段5关闭。

## 6. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 5618 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 5212 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python tools/memory_recon/audit_out_of_scope.py  # rc0, 40/40
python tools/memory_recon/quantify_unknown_gaps.py --json build/recon/agent_round373/unknown_gaps_quant.json
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round373/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
```

证据（`build/recon/agent_round373/`）：`oos/REPORT.md`、`stage1_progress_report.md`、
`p4_hud/REPORT.md`、`p4_rival/REPORT.md`、`p4_sun/report.md`、`present_final/present_compare.json`。
