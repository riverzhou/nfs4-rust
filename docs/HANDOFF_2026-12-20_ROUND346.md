# Round 346 交接：Racer driving_direction_flag；25条旧partial升verified；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：Racer driving_direction_flag @0x554 u32 inferred（4B/racer）

- sub_44E150 lines22-24写 `*(DWORD*)(v5+1364)=dot(racer.forward@0x4C,
  VRoad[road_node].forward@+24/+28/+32) 比较0.0 结果 XOR dword_7C4CF0`；
  IDA 0x44E1FD..44E288确认EDX=&VRoad.forward、EAX=racer+0x4C、call sub_5470C0、
  fldz/fcompp、xor并写racer+1364。
- readers：sub_401810:16读+1364==0（flags&4）设dword_5CB418并与sub_41C9C0 sector
  方向合成dword_5CB424；sub_40BDF0:70-74设置/清除flags+0x5A9 bit2并复制给另一racer；
  sub_448C20:27也读。5 dump×8 racers观测全0（writer可XOR产生1）；短名inferred。
- fields113→114，covered616→620/2772B(22.37%)，unknown2156→2152B/racer(77.63%)，
  total17216；gaps24；aligned538→537(345全0/11恒定非0/2 per-racer/179变)+4B
  unaligned；new test_racer_driving_direction_fields.py；memory41；16文件35 tests OK；
  extract269 artifacts/7,388,727B；dump_state --check OK。

## 2. 阶段2：新名batch253 + 25条旧partial升级upgrade2

- 新增 **34 verified**：`retail_align_batch253` 9 verified/31 partial（40 tests）；
  `retail_align_upgrade2` 将25条旧partial替换为完整5列verified行（23 tests）。
- 升级：sub_44F500/47DB80/488AF0/4893D0/4950D0/4972A0/505F10/5223C0/525180/
  526130/53C340/53CA20/549C80/549EB0/552050/5521E0/5543F0/554440/5574C0/
  55C790/55F4C0/5602C0/5602F0/561904/57FD40。
- 补证：反汇编恢复丢失寄存器/真实返回值、外部调用完整参数/ECX/EDX、表偏移、
  阈值/基线、stub/state机等；不重复旧断言。
- inventory **4092 verified / 1526 untouched / 751 out_of_scope**；纯partial **1314**；
  `cargo test --workspace` **3541 passed**；本轮新模块63个数值测试（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 16文件35 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-345：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：Racer剩余2152B unknown continue writer/reader。
2. 阶段2：新名池约280；继续新名batch + 旧partial backlog升级（upgrade2模式）。
3. 阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 4092 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 3541 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_driving_direction_fields.py tools/memory_recon/test_racer_support_radius_fields.py tools/memory_recon/test_racer_road_surface_fields.py tools/memory_recon/test_racer_tire_curve_fields.py tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round346/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round346/`）：`stage1_progress_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round346.log`、
`dense_audit_final_tracked.log`。
