# Round 348 交接：Racer heading_q10；25条旧partial升verified；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：Racer heading_q10 @0x208 i32 verified（4B/racer）

- Hex-Rays把该公式误配成lateral_offset*1024；IDA disasm0x44E1A8..0x44E1CF证实：
  sub_44E150 push[racer+0x168]/[racer+0x160]（handling_frame_forward.z/.x），
  call sub_547250=atan2(a1,a2)/(2π，dbl_5A9E78=.15915494)，fmul dbl_5933AD=1024，
  fistp int，store[edx+0x208]。
  = heading_q10=int(atan2(forward.x,forward.z)/(2π)*1024) 1/1024 turn整数角。
- pairfinal [358,336,363,337,366,345,368,347]；racer0与road_heading_q10同358；
  当前forward预测差≤3（tick滞后）。readers sub_401CD0:18-25 /41AC70:12→4E9D20 /
  4FD580:40 /4448D0:113 reset0。
- fields117→118，covered632→636/2772B(22.94%)，unknown2140→2136B/racer(77.06%)，
  total17088；gaps26；aligned534→533(345全0/11恒定非0/2 per-racer/175变)+4B
  unaligned；new test_racer_heading_fields.py；memory43；18文件39 tests OK；
  extract269 artifacts/7,389,871B；dump_state --check OK。

## 2. 阶段2：新名batch255 + 25条旧partial升级upgrade4

- 新增 **33 verified**：`retail_align_batch255` 8 verified/27 partial（35 tests）；
  `retail_align_upgrade4` 将25条旧partial替换为完整5列verified行（25 tests）。
- 升级：sub_5601C0/5601F0/560290/55B040/53C8F0/41C4C0/510A50/5162C0/515690/
  514230/5150F0/5759E0/575A50/545950/5898C0/463CC0/439D20/5765F0/53C8A0/
  504B00/54ADF0/5552A0/5057C0/55FF60/54C0C0。
- 补证：释放后句柄经EDX保留/格式类型=handle&0xFF、临界区懒建、探针命令固定、
  live ECX穿透、vtable+0x18收CRC、fninit/fldcw、错误常量、寄存器/真实返回等。
- inventory **4151 verified / 1467 untouched / 751 out_of_scope**；纯partial **1324**；
  `cargo test --workspace` **3659 passed**；本轮新模块60个数值测试（+memory1）；
  batch255 clippy近似常量已改std::f64::consts::LOG2_E，targeted35 tests重跑过。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 18文件39 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-347：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。

## 4. 下一步

1. 阶段1：Racer剩余2136B unknown continue writer/reader。
2. 阶段2：新名池~250；继续新名batch + 旧partial backlog升级（upgrade4模式）。
3. 阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 4151 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 3659 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_heading_fields.py tools/memory_recon/test_racer_road_lane_fields.py tools/memory_recon/test_racer_driving_direction_fields.py tools/memory_recon/test_racer_support_radius_fields.py tools/memory_recon/test_racer_road_surface_fields.py tools/memory_recon/test_racer_tire_curve_fields.py tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round348/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round348/`）：`stage1_progress_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round348.log`、
`dense_audit_final_tracked.log`。
