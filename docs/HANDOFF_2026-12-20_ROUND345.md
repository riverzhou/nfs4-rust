# Round 345 交接：Racer support_radius；20条旧partial升verified；present保持MAE0.005979

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

五阶段目标/原则不变（[PHASE_GOALS.md](PHASE_GOALS.md)）：阶段4 **整体仍partial**，
阶段1/2 partial，阶段3强制，阶段5 **未开始**。无参考图/MAE/SSIM调参；
present after仅target PASS后report-only。maxGoalRounds=130，revision2，active/armed。
HUD main/mirror、rival main order/206 UV仍journal-derived快照/partial。

## 1. 阶段1：Racer support_radius @0x214 f32 inferred（4B/racer）

- sub_44E150 line14写 `*(float*)(v5+532)=sub_44DFD0(v5,a2)`；sub_44DFD0公式：
  `|dot(a2,racer+0x34 right)|*racer+0x90 extent_x + |dot(a2,racer+0x40 up)|*
  racer+0x94 extent_y + |dot(a2,racer+0x4C forward)|*racer+0x98 extent_z`
  （float索引13/16/19与36/37/38）= 定向车身盒沿方向a2的support radius；a2为方向向量。
- pairfinal `[.9998184,1.3071153,1.0578723,1.3145978,1.0304928,1.1821985,1.0516292,1.2630308]`；
  未找到存0x214第二直接读者→inferred。
- fields112→113，covered612→616/2772B(22.22%)，unknown2160→2156B/racer(77.78%)，
  total17248；gaps24；aligned539→538(346全0/11恒定非0/2 per-racer/179变)+4B unaligned；
  new test_racer_support_radius_fields.py；memory40；15文件33 tests OK；
  extract269 artifacts/7,388,431B；dump_state --check OK。

## 2. 阶段2：新名batch252 + 旧partial升级upgrade1

- 新增 **28 verified**：`retail_align_batch252` 8 verified/32 partial（40 tests）；
  `retail_align_upgrade1` 把20条旧partial替换为完整5列verified行（16 tests）。
- 升级名单：sub_431820/431860/43B940/453D30/551D10/52C340/505FF0/505400/
  557120/5571D0/526630/541800/5669F0/54B5F0/51CC90/47C6B0/417AE0/417B50/
  523B00/526660。补证含分配寄存器三元组/unconditional zero、释放state指针、
  12回调参数四三元组+EAX=a2、保留EAX高24位+0x100+byte[190]、隐藏EDX+callback
  安装/参数落点、共享缓冲、格式化器参数/返回、vtable槽+0x0C/0x2C+固定探测记录、
  EDX默认值、临界区/reset/release状态机等。
- inventory **4058 verified / 1560 untouched / 751 out_of_scope**；纯partial **1308**；
  `cargo test --workspace` **3477 passed**；本轮新模块56个数值测试（+memory1）；
  engine/assets/memory/gfx clippy无hard error。

## 3. 最终门禁/present

- dense target PASS：both25401/eonly0/jonly0/neither3399 agree1.0 pair_bad0；
  z约8.423e-7/max9.0441e-5；rhw约9.857e-7/max1.1283e-4；sparse22/22；regression
  PASS；26 unittest OK；racer 15文件33 OK。
- **present report-only final**（target PASS后一次；未选参）：无视觉源码改动，
  同R335-344：engine PNG SHA `b8e0056453c5ad287a871c3bed032304a1070c546d5aa3acc94b5c7af6a66a79`；
  **RGB MAE0.005979295/255；max_abs65；diff57,516(0.693432%)；
  PSNR61.494504dB；alpha-only0**。
- r93 cargo test曾因两个无限迭代测试挂起，主控终止后代理修为有界，40 tests过。

## 4. 下一步

1. 阶段1：Racer剩余2156B unknown continue writer/reader。
2. 阶段2：新名池约290；继续新名batch + 旧partial backlog升级（upgrade1模式）。
3. 阶段4整体partial（HUD/rival快照 + 0.69% rounding），阶段5关闭。

## 5. 验证命令/证据

```bash
python scripts/check_alignment_policy.py    # 4058 verified
python scripts/check_doc_links.py
cargo test --workspace                      # 3477 passed
cargo clippy -p nfs4-engine -p nfs4-assets -p nfs4-memory --lib --tests --no-deps  # rc0
cargo clippy -p nfs4-gfx --lib --no-deps    # rc0
bash scripts/check_stage4_rvx.sh            # sparse 22/22 PASS
bash scripts/check_stage4_dense.sh --mode target      # legacy scene target PASS
bash scripts/check_stage4_dense.sh --mode regression  # PASS
python -m unittest tools/memory_recon/test_stage4_dense_gate.py  # 26 OK
python -m unittest tools/memory_recon/test_racer_support_radius_fields.py tools/memory_recon/test_racer_road_surface_fields.py tools/memory_recon/test_racer_tire_curve_fields.py tools/memory_recon/test_racer_lateral_offset_fields.py tools/memory_recon/test_racer_wheel_scales_fields.py tools/memory_recon/test_racer_road_height_fields.py tools/memory_recon/test_racer_wheel_contacts_fields.py tools/memory_recon/test_racer_road_query_fields.py tools/memory_recon/test_racer_local_road_normal_fields.py tools/memory_recon/test_racer_rigid_body_fields.py tools/memory_recon/test_racer_last_road_position_fields.py tools/memory_recon/test_racer_handling_frame_fields.py tools/memory_recon/test_racer_road_frame_fields.py tools/memory_recon/test_racer_motion_fields.py tools/memory_recon/test_racer_callbacks.py
bash scripts/check_stage4_present.sh --out-dir build/recon/agent_round345/present_final
bash scripts/check_memory_replay.sh         # 5/5 0-diff
python tools/memory_recon/rvx_dense_audit.py
```

报告/证据（`build/recon/agent_round345/`）：`stage1_progress_report.md`、
`present_final/present_compare.json`、`stage4_gate_final_round345.log`、
`dense_audit_final_tracked.log`。
