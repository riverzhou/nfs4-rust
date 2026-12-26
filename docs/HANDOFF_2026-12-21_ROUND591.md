# Round 591 交接：五阶段重申后的第一批（Stage1 布局 gap +348B、未分类 550MB 账本/40 纹理、Stage2 inventory 证据审计、26 行 Round590 RE 入账、25 函数 dump 复核）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-21。阶段 4 仍 partial，阶段 5 未开始；不宣告整体完成。全程无参考图/MAE/SSIM 调参；E:\NFS4 只读；无新零售抓帧。HEAD 前 `6e80bad4`。

## 本轮提交（master）

| commit | 内容 |
|---|---|
| `c7bac443` | docs/PHASE_GOALS.md 顶部写入 2026-12-21 用户重申的五阶段目标与原则（内存数据+算法对齐验证，不用图片验证；每批并行处理尽可能多 dump/函数） |
| `910c6003` | docs/FUNCTION_ALIGNMENT.md 26 行 Round590 RE 更新（437770/436A20/434C20/435280/433890/435A30/510CD0/46C970/46C900/46AFA0/53A0A0/4327B0/4325F0/437ED0/438B30/54B9E0/454E60/456C00/4584F0/507900/508000/4EDB40/510A70/434690/454100/435BD0）+ inventory 注记；计数不变 5618/751 |
| `3a5116e9` | Stage1：docs/memory_symbols.yaml +385 行，Racer 55 新字段 +348B；goldens 重生 |
| `17146461` | Stage2：cherry-pick `78b02d89`；新增 `crates/nfs4-engine/src/retail_dump_align591.rs`（963 行，19 pure fns，13 tests）；`lib.rs` +1 mod；`retail_state_ops150.rs::sub_4f3c90` 修复；FUNCTION_ALIGNMENT +42 行 addendum |
| 本文件 + FUNCTION_INVENTORY + DUMP_COVERAGE | docs 汇总 |

## Stage 1（内存 dump 彻底解析成 JSON+BIN）

### 1.1 布局 gap：Racer 55 新字段 / +348 B（子代 s1-layout-gaps）

- `docs/memory_symbols.yaml` 新增 55 个 Racer 字段（全部 `inferred`，有 writer/reader + dump 数值）：
  - **glow/light 描述块** 33 字段：glow_b `0x5F4..0x67C`（`sub_44E620` 写）、glow_a `0x6EC..0x774`（`sub_44E380` 写）；`sub_50C580:55-106` 读（3×3 矩阵→局部点，`|x|≤z, |y|≤z, range_min≤z≤range_max`，权重 `1−z/rmax`，packed RGB 累加）；字段 mode/basis right-up-forward/matrix row0..2/world-local center/range min-mid-max/color(/secondary)/texture_ptr/texture_variant/intensity_scale；纹理 ptr `0x66C/0x764` 经 `sub_533A80:48-49` 注册 glw2(128)/glw5(64)。
  - **wheel slip** 10 字段：`0x558..0x564` wheel_slip_channel_0..3、`0x568..0x574` wheel_slip_coupled_0..3、`0x57C` quadrant、`0x578` amount；`sub_449B30` 写，`sub_501860:210-221`/`sub_418DC0:12-14`/`sub_44D7E0:44-58` 读。
  - **车身份/模型/车漆/车牌** 10：`0x1DC car_model_code` u8x4（`sub_444420:32-44`←`sub_472720(a1)`；pairfinal=LDIA/FF50/FM50/LDIA/P911/BMW5/LDIA/FM50）；`0xA18 fce_model_ptr`、`0xA1C cop_model_ptr`（`sub_508D70:94,103,34-37`）；`0xA20/24/28 paint_hsv_h/s/v`（`sub_508770:101-106`→`sub_4EDF60`，v=maxRGB, s=min(255,(max−min)*256/max)）；`0xA5C..0xA68 license_plate_rect_{u0,v0,u1,v1}`（`sub_508000:137-141`，8 车恰为 2×4 个 64×32 cell）。
  - **AI** 2：`0x6E4 ai_speed_limit`（`sub_40D910:19-33`）、`0x800 ai_state`（`sub_4176E0` 1..6 状态机；`sub_4CF010:52-70` 映射 HUD 颜色）。
- 计数：Racer fields 190→**245**，covered 1004→**1352 / 2772 (48.77%)**，unknown 1768→**1420**，gaps 27→34；CameraPose 61/372/28/4；RacerInfo 23/104/8/2；AgentBlock 17/96/8/2；FogRegion 15/33/3/3；VRoad 16/84/0/0。
  **单条 layout unknown 1815→1467 B；实例级 unknown 14312→11528 B**。新 `remaining_unknown.bin` 11528 B sha `ef027b6c…` + manifest（旧 Round356 14176 B BIN 已不是当前布局）。
- 验证：goldens 重生后 `dump_state --check` exit 0；`cargo test -q -p nfs4-memory` exit 0；95 个 memory_recon unittest OK；policy/doc-links exit 0。`new_field_validation.json`（car_model_code/paint HSV/license rect CHECK PASS；glow/slip 在 5 dump×8 racer 全 0 → 证据来自代码，如实 inferred）。
- 剩余 45 gap（Racer 34=1420B、CameraPose 4、RacerInfo 2、AgentBlock 2、FogRegion 3）：**44 个需新采集**（重点 Racer `0x46C..0x518` 172B car spec、`0x828..0xA18` 496B、`0x23C..0x2A4`、`0x774..0x7F8` AI 路径表、`0xA6C` 104B、`0x80C` 12B；CameraPose 需 kind8/14/16/17 样本；RacerInfo/AgentBlock 活跃组队；Fog 3×1B）；唯一不需新采集 Racer `0x1E0..0x1E8`（car_model_code 后 8B 零尾，缺 ascii12 类型）。每 gap 台账 `build/recon/agent_round591/s1_layout_gaps/gap_ledger.json`。
- 报告：`build/recon/agent_round591/s1_layout_gaps/REPORT.md`。

### 1.2 未分类字节内容账本 + 纹理/SPIR-V 导出（子代 s1-regions）

- 口径纠正：当前 `coverage.json` 未分类 = **293 ranges / 550,221,656 B**（private 540,276,568 含 journal 尾 1880 + mapped 9,945,088；`thread_stack` 2,691,072 已另计；旧 542,967,640 是旧数）。
- 全量扫描（mmap+numpy）：**逐字节 0x00 = 486,181,185 B (88.361%)**；非零 64,040,471 B (11.639%)；**4KiB 整页全零 94,134 页 = 385,572,864 B (70.076%)**。
- 互斥 page-primary 归因（29 类合计=550,221,656 B）：零页 70.076%；大块分配器链 payload 45,051,904 (8.188%)；GPU driver runtime heap 22,614,016 (4.110%) + SPIR-V driver heap 12,730,368 (2.314%)；NFS4 game heap/data 12,124,160 (2.204%)；NFS4 MB cache 残余 11,621,700 (2.112%)；GPU write-combine 9,326,592 (1.695%)；Windows runtime heap 7,774,208 (1.413%)；**FSH 纹理归档 1,312,960 (0.239%)**；其它 MB payload 4,485,628 (0.815%)。**严格 page 级 UNKNOWN = 43,134,976 B (7.840%)**；含 MB cache 残余则 54,756,676 (9.951%)。range 级 confidence VERIFIED 40 / INFERRED 172 / LOW 15 / UNKNOWN 66。
- **新发现 FSH 内存归档**：VA `0x090BA838`、file offset `0x6512838`、len `0x1408C0`、sha256 `0fcf230eef82c0de…`；40 个条目全为 0x7D ARGB8888 → **导出 40 张 PNG** + archive BIN + manifest（`exports/fsh/`）；39/40 与只读 HUD98.QFS 解压流逐字节同，仅 entry0 "4444" 有 29,059 B 内存差异（按内存原样导出）。另 2 个 SHPI 字面命中是 QFS 压缩流 literal-run 非 FSH。
- 大块分配器链：24 个未分类 range 有同形 32B header（共 25 含 journal）= 216,129,536 B (39.28%)：4 个全零 body、U0253=8,290,304×f32 1.0f、19 个 populated 50,221,056 B。U0086 是 NFS4 MB\x10\x00 asset cache：64 个有效 block，payload 并集 6,007,484 B。U0204 的 32B 记录 422 个逐字节等于 journal Rvx 顶点（INFERRED staging）。
- 另导出：4 个 resource-only PE；**117 个校验通过 SPIR-V 模块 6,943,172 B**（5 ranges）；64 个 MB payload BIN。verify_outputs 19/19 通过。
- 已把 proposal 追加到 `docs/DUMP_COVERAGE.md`（Round591 s1_regions 节）。产物/报告：`build/recon/agent_round591/s1_regions/`（REPORT.md、regions_unclassified.json、summary.json、page_attribution.json、exports/）。

## Stage 2（逐函数对齐 / 用 dump 数值验证）

### 2.1 Round590 RE 入账（子代 s2-ledger-r590，commit 910c6003）

23 个派工地址 + 434690/454100/435BD0 在 inventory 早已 verified、ledger 均有行 → **新增 0 行，更新 26 行**（verified 名字集合不变 5618）。补 Round590 语义 + 当前 Rust file:line + tick451 数值证据；关键订正：436A20 重写为完整 XObj kind 调度器（kind4 state byte_64F3C8[3*xobj.globalno]、kind2 atan2→546CB0→54B9E0→53A0A0 等）；434C20 含 record [v1,v0,v3,v2]、无 z gate；437770 block gate 包住静态 434690 + 4 个 436A20；507900 slot216 plate（:LICENSE→FCE dummy→±0.3/±0.05(EURO)±0.08→454100→UV racer+2652..2664→510A70）。inventory 重跑逐字节相同 sha `c376dce4…`。

### 2.2 inventory/ledger 证据审计（子代 s2-inventory-audit）— **重要发现**

- 计数自洽：6369 = 5618 verified + 751 out_of_scope（514 lib ∪ 243 thunk，6 兼有）；untouched 0；ledger verified 名字集合 = inventory verified 集合（各 5618）。生成器 `tools/analysis/function_inventory.py` 重跑逐字节同。
- **但 verified=5618 ≠ 5618 个都有 dump 数值证据**：`scripts/check_alignment_policy.py:52` 只要求 evidence 字符串里出现任意数字（地址/模块名数字都算）。证据分类：
  - **仅 745 行 (13.3%) 提到 dump/gstate/pairfinal/journal/golden/oracle/inputlive/snapshot/内存**（带 `→`/`=` 值标记 696）；
  - **4873 行 (86.7%) 无任何 dump 引用**：synthetic_test+disasm 2702、synthetic_test_only 1521、disasm_only 512、no_evidence_token 138；650 行连 test 词都没有；
  - crates 里只有 2 处 `include_str!(pairfinal_state.json)`（bridge.rs、state_bridge.rs）；gstate_frame1435/retail_snapshot/engine_grid_state 在 crates 0 引用；
  - 重复地址 0；32 行共享 9 个 Rust 目标；888 行共享 227 个测试名；836 行“同上测试”；13 行无 `.rs` 路径；5 行仅 memory_symbols 字段级（sub_52B400/49EA40/402A70/4CE720/4013B0）。
  - **category=unknown 4946 (77.7%)**，其中非 lib/thunk 4240 **全部 verified**（hint none 1554/renderer 1230/audio 577/car 407/engine 269/track 119/…）。这是“全量回填后的饱和”而非逐函数闭环。
  - **86 个下一批候选**（4 wave，带 focus/why/ledger 行/Rust 模块/validation_group），前 20：sub_469170、4543D0、454100、435280、4E41B0、4D8050、439FE0、509BE0、4E1F10、432FE0、555C10、4F0E00、49F990、481A00、51A120、4F0A70、4D3CF0、537150、537F30、5384D0。Wave 3 含相机/输入/排位/天空；Wave 4 高调用 helper（545B30 193、547C8C 132、545990 123、4FC9D0 95…）。
  - 审计产物：`build/recon/agent_round591/s2_inventory_audit/{REPORT.md,audit.json,audit_summary.json,next_batch_candidates.md/.csv,audit_inventory.py,…}`。**建议**：先收紧 policy（要求 dump 源 token，而非任意数字），把 4873 行无 dump 引用的标成 analysis-only/partial；再按 20 个一批用 pairfinal/gstate/journal baseline 19 states/drawlist/sky_plan/hud_plan/stream.bin 写可复现数值断言后才保留 verified。**本轮未改 status 计数**。

### 2.3 一批 25 函数 dump 数值复核（子代 s2-batch-align，commit 17146461）

- 新增 `crates/nfs4-engine/src/retail_dump_align591.rs`（963 行，19 pure fns，13 tests）；25 个函数重新对齐：**17 verified**（sub_4F4A20、547600、547250、44E150、4F3C90、4F67D0、41CCE0、41D0D0、44EE00、52B400、4F3640、4F4310、439FE0、43AEA0、4F3BF0、403430、44DFD0）+ **8 partial**（4448D0、4E9A50、4F3DD0、4F64E0、460A90、40E340、44E070、43A990）。证据= docs/data/pairfinal_state.json（tick559）+ gstate_frame1435_state.json（tick452）8 racers 数值；VRoad/lane 表/常数读自 full dump。
  - 亮点：sub_4F4A20 box inertia/inverse/bounding radius 16 racers 1 ULP；sub_547600 radius bit-exact 16/16；heading_q10 8/8；road_heading_q10 16/16；lateral_offset gstate 8/8 bit-exact；lane index+extents 48/48；road_order/progress 64/64；local_road_normal pairfinal 8/8；surface code/block ptr 48/48；camera road-context 36/36。
  - **bug 修复**：`retail_state_ops150::sub_4f3c90` 旧实现返回 dx*1024（Hex-Rays artifact）→ 按 asm 0x4F3D42..4B `fmul dbl_59A485 + fistp` 修为 round(atan2(dx,dz)*0.159154958*1024)；dump 16/16 支持 round（trunc 仅 12/16）；旧断言 10240/−10240 → 240/−256。
  - flagged（未改）：`sub_4f67d0_table_dot` 旧测试把 table point 当 right vector（asm 0x4F682A EAX=racer+0xA4 road_frame_right）；`sub_43A990` 旧 ledger “copies pos +8..16” 与 dump 矛盾（camera.position != racer0.position，只有 basis 相同）；sub_41cce0 helper 截断 vs asm fistp（本 dump 结果同）。
  - 测试：`cargo test --workspace` **5268 passed / 0 failed**（log `build/recon/agent_round591/lead/cargo_test_workspace.log`）；policy/doc-links exit 0。

## 本轮验证

- `cargo test --workspace` **5268 passed / 0 failed**（5255 + 13 new dump-align tests；另有 sub_4f3c90 旧测试值更新）。
- `scripts/check_alignment_policy.py` exit 0（注意其弱点见 §2.2）；`scripts/check_doc_links.py` exit 0；`cargo test -p nfs4-memory` exit 0；`dump_state --check` exit 0。
- 无新增默认行为改动（本轮源码改动仅新增 dump 对齐模块 + sub_4f3c90 修复 + mod 注册）。

## 下一批（自动继续）

1. **收紧证据政策并诚实重分级**：改 `check_alignment_policy.py` 要求 verified 行有 dump 源/数值断言（非任意数字）；对 4873 行无 dump 引用者标 `analysis-only/partial`（先脚本 dry-run + diff，再更新 ledger/inventory 计数）；保 745 行有 dump 引用为 verified。
2. **Wave 1（20 函数）逐函数 dump 对齐**：从 `next_batch_candidates.md` 取，用 pairfinal/gstate/journal baseline/drawlist/sky_plan/hud_plan/stream.bin 写数值断言。
3. **Stage 1**：45 个剩余 gap 中 44 个需新采集（watchpoint/动态采样，先 clean copy/late attach/IAT-only/cleanup）；唯一不需采集的 Racer `0x1E0..0x1E8` ascii12 类型。
4. 阶段 4：best-debug numeric PASS 保持；debug env 未 promote（默认 extra 1821）。跨 camera/track 验证与默认化待办。
