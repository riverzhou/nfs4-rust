# Round 678 交接：**Stage1 layout gaps 清零（698 fields / 3508 covered / 0 unknown / 0 gaps）**；canonical tick451 默认 overlay → default gate numeric+raw PASS 7（pending P208）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial（pending P208），阶段 5 未开始。HEAD 前 `bef1ee35`。

## 1. 计数 / 测试
- inventory **verified 5618 / partial 0**。
- 阶段 1（s1-gap678）：最后 9 个 Racer gap → 18 字段 54B（0x7 road_recovery_gate_flag、0x2B4 lap_marker_counter、0x2B8 lap_max_speed_excess_accumulator、0x2C0/2C4/2C8 reserved、0x2CC throttle_cut_state_word、0x44F reverse_gear_flag、0x4F0..0x50C unused_reset words/bytes、0x5E0 lane_speed_random_addend、0x5F0 reserved）→ **所有 layout gaps = 0，unknown = 0**。
  - **总: fields 698 / covered 3508 / unknown 0 / gaps 0**；Racer 552 fields / 2772 covered (100%) / 0 / 0；CameraPose 68/400；RacerInfo 25/112；AgentBlock 19/104；FogRegion 18/36；VRoad 16/84；instance unknown 432→0。
  - 12 verified 是 absence/reset-only（同 R675/677 等级）；6 inferred 中 road_recovery_gate_flag 无写 1 指令、throttle_cut_state_word 无写 2 指令（未升级）。
- `cargo test -p nfs4-engine -p nfs4-assets -p nfs4-gfx -p nfs4-memory --lib` **388 passed**；python memory_recon 170 OK；dump_state --check 两个 golden OK；`quantify` 复算 698/3508/0/0；policy/doc links OK。
- 合并：statusdoc678 `fc96af97`→`78409551`；canonoverlay `2e674207`→`42ce8c60`（docs 冲突：ours 保留 + 插入 Round678 blockquote）；gap678 `8ead462d`→`783cef9f`。

## 2. 阶段 4：**canonical tick451 overlay → 新 default gate 基线**
- **s4-canonoverlay**（`2e674207`→`42ce8c60`）：
  - `docs/data/round678_tick451_canonical_overlay.json` = v6d_state_overlay.json 全字段 + `hud_canvas_width: 2880` + `hud_opponents` 8 行；与 round666/tick451_state_overlay.json 逐字节同（sha e95c74e3…）。
  - canonical env = round657 env，只把 `NFS4_CAPTURED_STATE_OVERLAY` 指向它（**不设 NFS4_HUD_CANVAS_WIDTH** — log 证明 `captured overlay hud_canvas_width: 2880`）。
  - **gate（canon_gate_default.json）**：**numeric PASS 7 [P207,P327,P328,P447,P448,P537,P538]，pending [P208]，raw PASS 7 同列表，raw pending []**；P207 composite 1008/1008 raw 3024/3024（hud_main 868, sky 132, fade 8）；P208 仍 UNTRACKED_NOT_COMPARED（best overlap 5/106）。ready=false。
  - 与 round672 w2880 gate 逐字段相同（38 diffs = 2 input paths + 36 per-process hashes）。
  - 新基线文件：docs/data/round678_canonical_gate_result.json、round678_canonical_default_gate_manifest.json；STAGE4 文档标注为 R678 新默认基线（旧 default 6/8 标历史）。
  - caveat：hud_canvas_width=2880 / hud_opponents.name 等仍是 v4 反推（见 §3）；P208 仍缺。
- **s4-oracleaudit**（无 commit）：7 组 oracle-derived state 审计 — 0 组有同 run 同 tick 直接内存证据：
  1. hud_canvas_width=2880（v4 draw478 marker 反推；读点 dword_853A98 已知，现有内存读全是 3840）→ UNKNOWN。
  2. hud_opponents.name（v4 glyph UV 反解；内存上是 `*(racer+0x218)` → 0x70B driver record +4；raw_ad4 无名字）→ 缺同 run record。
  3. rival_primary_k（v4 P328 颜色簇反推；raw_ad4 全扫 0 命中）→ UNKNOWN。
  4. hud_map_mode（读点 0x7C3D68+0x4C=0x7C3DB4；同 run 未读）→ UNKNOWN。
  5. rival_extra_parts（v4 per-rival counts 反推）→ UNKNOWN。
  6. run8 hud_best_lap_ticks=6006（RECORDS.DAT +4 直接读 76 17 00 00；+ 0x7C4B28 链）→ 有 FILE/LAYOUT 独立证据。
  7. cloud：R505 tick451 grid 仅 v4（per-run RNG）；run8 已有 tick450 内存快照；pairfinal tick559 全内存。
  - 报告含最小同 run Frida 重采读点清单（853A98、7C3DB4、7C4D64+0x70i+4、7C4B28+72B3E4、7C8B68/7C9354+scroll/tick）。
- 文档：STAGE4_STATUS/FINAL → R677（`78409551`）+ R678 canonical blockquote；三 gate 状态 still ready=false。

## 3. 下一步
1. **阶段 1：layout gap 0** — 可以把 Stage 1 的 checklist 重审（是否有可宣告阶段 1 完成？exit 条件看 PHASE_GOALS；还需 `extract_memory_dump.sh` 等）。
2. **阶段 4**：剩 P208（UNKNOWN/oracle anomaly）；oracle-derived state 清单（§2 oracleaudit）；default P207 已由 canonical overlay 解决（numeric+raw PASS 7）。
3. 清理 `build/tmp/wt_round678_*` 与 target。
