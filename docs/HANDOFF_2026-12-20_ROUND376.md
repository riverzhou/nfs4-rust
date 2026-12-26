# Round 376 交接：rival main-order snapshot删除（3515/3515全等）；RDC alpha OFF数据落地→present如实回归

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**
（206 UV snapshot保留；HUD builder/runtime cutout机制UNKNOWN），阶段1/2 partial，阶段3强制，
阶段5 **未开始**。无参考图/MAE/SSIM调参；present after仅target PASS后report-only。
maxGoalRounds=130，revision2，active/armed。

## 1. 阶段4 rival main-order完全通用化（p4-next）

- 删除`RIVAL_MAIN_DRAW_ORDER`旧3515-index snapshot及文件`retail_rival_main_order_data.rs`。
  `build_rival_mesh`全部emitted FCE triangles按sub_50DD60高LOD part priority+FCE triangle
  index升序；新增`rival_facing_indices()`，actual draw与RVX dump共用`rival_triangle_kept`
  facing规则。`lib.rs`删`mod retail_rival_main_order_data`，rival main/206实际draw均按同口径
  facing过滤。
- 补齐旧snapshot三缺口：slot209 journal draw6599/6600实际FCE1506/1507`:OLB`(投影0.0113px)，
  加入`RIVAL_EXTRA_PARTS[0]`（旧MB1244/1245错误占位）；slot210 draw5628 FCE1606`:OH`
  近退化边界screen area+0.208px²，以单一(rival1,FCE1606)边界规则保留；OC607/ODL847等
  同几何重复是不同FCE triangle，旧greedy唯一映射误配，静态part顺序正常分别绘制。
- 新4K clipped main counts590/477/535/520/598/433/362=3515；逐rank对journal最大误差：
  209:0.021094px、210:0.232591px、211:0.003790px、212:0.002766px、213:0.002065px、
  214:0.002021px、215:0.002118px。**3515/3515 count/order全等，bad>0.25px=0**。
  `RIVAL_206_UV`1740-entry snapshot保留未动。

## 2. 阶段4 alpha-test数据证据落地（p4-sky）

- 据Round375 RDC UBO直接证据（7404 draw flags仅0x24/0x04，bit1 ALPHA_TEST_ENABLE恒0，
  alpha_ref/alpha_func全0）删除scene flush的prop_alpha名称表与state36=89/state64=6补偿；
  scene每batch `set_alpha_test(0,0.0)`，alpha test只由THRASH state36/64决定（本帧capture OFF）。
  新增`retail_frame1455_ubo_alpha_test_is_off`数据护栏；不改HUD/rival。
- dense target/regression/sparse仍PASS；`cargo test --workspace` **5218 passed**。
  **present report-only回归（未用于选参）**：MAE0.003398679→**0.005283042**，
  diff37,993→**37,924(0.457224%)**，PSNR62.579193→**56.188884dB**，max_abs65→**111**，
  alpha-only0；engine PNG SHA`a000b345ce5599e924222aca1755888139e287ca9763114e3a5bc45fdbb9860d`。
  regression集中FNC1 46.7%误差/IGAT9.15%等此前补偿掩盖的binary-alpha cutout。数据证据
  alpha test OFF优先；retail在alpha OFF仍能正确cutout的shader/blend/纹理解码机制未知，
  保留为下一阶段4数据缺口，不能按MAE把阈值加回。

## 3. 阶段1 live draw caller取证成功（p1）

- 静态pefile取vulkana.dll 19个draw/clear/flush export RVA，fresh Frida attach(base0x73190000)
  Interceptor.attach全部19 exports，auto_race进入HILLS，onEnter聚合this.returnAddress+args：
  总调用3,453,451次，**45个unique return addresses全在nfs4.exe**并映射decompiled函数。
- top：0x46C4EC/1,604,500∈sub_46C310；0x46C6DB/781,434∈sub_46C310；0x46B319/689,293∈
  sub_46AFA0；0x455023/224,255∈sub_454E60；0x457ED7/112,967∈sub_456C00；0x55B811/21,667
  ∈sub_55B780。HUD-range候选caller：0x4D155F/2104∈sub_4D12C0；0x4D2B9B/4D2D35/4D2F01
  各1052∈sub_4D2960；0x4D6B25/4D6BC4各1052∈sub_4D6080；0x4D0E19/4D0EC7各640∈sub_4D0D20；
  0x4D0AC6/160∈sub_4D09B0；0x4D0D05/160∈sub_4D0C10；0x4D466A/4684/469E各263∈sub_4D4490；
  0x4D4E0E/4E6E各263∈sub_4D4C00；0x4D3A4D/263∈sub_4D3950；0x4D3C7E/3CDE各263∈sub_4D3A70；
  0x4D5E9F/4D606B各263∈sub_4D5B60。未直接拿到HUD stream写指令EIP；下一步同run dynamic
  Rvx scan匹配onEnter args指针，或按caller回IDA追static208 builder。

## 4. 最终门禁/present

- `cargo test --workspace` **5218 passed**；engine/assets/memory/gfx clippy rc0；
  sparse22/22 PASS；dense target/regression PASS；26 unittest OK；racer69 OK；memory replay5/5 0差；
  oos审计40/40 PASS；inventory 5618 verified+751 oos+0 untouched，purepartial0。
- present report-only（target PASS后）：**MAE0.005283042/255、max_abs111、diff37,924(0.457224%)、
  PSNR56.188884dB、alpha-only0**。数据证据alpha OFF优先于像素，回归如实记录；阶段4仍partial。

## 5. 下一步

1. **阶段4 cutout机制**：alpha-test明确OFF却有正确binary-alpha cutout；需查retail shader
   （fragment discard/decode）或blend/纹理解码/第二pass，用内存/RDC/反汇编证据解释，不能
   按MAE把89/6阈值加回。present回归留作未解。
2. **阶段4 206 UV**：剩余`RIVAL_206_UV`1740 snapshot；从206第二通道UV/128² runtime texture
   合成或绑定来源定位。
3. **阶段4 HUD/live**：45个draw caller已拿到（含HUD-range候选）；同run dynamic Rvx scan匹配
   onEnter args指针，或按caller回IDA追static208 builder，拿writer EIP。
4. **阶段2**：inventory 5618 verified+751 oos+0 untouched，purepartial0，oos审计40/40。

## 6. 验证/证据

```bash
python scripts/check_alignment_policy.py    # 5618 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 5218 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps
bash scripts/check_stage4_rvx.sh
bash scripts/check_stage4_dense.sh --mode target
bash scripts/check_stage4_dense.sh --mode regression
python -m unittest tools/memory_recon/test_stage4_dense_gate.py
python tools/memory_recon/audit_out_of_scope.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round376/present_final
bash scripts/check_memory_replay.sh
```

证据（`build/recon/agent_round376/`）：`p4_rival/REPORT.md`、`p4_rival/sequence_3515_audit.json`、
`p4_alpha/report.md`、`p4_alpha/present_after/`、`live_watch/hook_draw_callers_mapped.json`、
`present_final/present_compare.json`。
