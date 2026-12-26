# Round 683 交接：**同 run tick451 内存读点反证 hud_canvas_width=2880（853A98=3840；0.75 因子未知）**；specular 非缺口（retail bit3 clear）；R1 镜像 = legacy rig 过期

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 字面 exit 满足但内部 gate `ready=false`（P208 pending）；阶段 5 final 已写。HEAD 前 `cb4968ca`。本轮 docs-only（STAGE5_FINAL patch + 追加）。

## 1. 计数 / 测试
- inventory verified 5618 / out_of_scope 751；阶段 1 layout 698/3508/0/0。无代码改动；doc links OK（437→? links OK）。
- 提交：`77ebe38c` docs: round683 STAGE5_FINAL（specular 更正 + oraclemem 追加）。

## 2. s4-oraclemem683（无 commit）：一次 launch，tick451 同 run 直读内存（58/58 checks）
- launch tick451 未撕裂；15..454 连续 440 tick；errorCount 0；E:\NFS4 未变。
- **`dword_853A98`/`853A9C` = 3840 / 2160 — 不是 2880**。同 tick `flt_81A5D8..` = 54,54,132,132,84,84,84,84,60,60（W=3840 的 x14/640、x10/640）；同 tick 实际 draw478 quad = **7x45 + 1x63 = 0.75x(84/60)** → **0.75 因子来源 UNKNOWN**。→ **canonical overlay 的 hud_canvas_width=2880 与内存读数矛盾**（v4 反推的那个值被反证）。
- `0x7C3DB4` = 1（hud_map_mode；per-run：R505=0、run8=1、本轮=1；同 run 几何吻合 2.5e-8）。
- 8 行 names = River, Bogey, Bully, Wild 1, Ace, Scream, Sleepy, Gotcha（0x7C4D64+0x70i+4 直读；第三种 per-run 排列）。
- `0x7C4B28` = 6006；0x72B3E4=0x297C0C0；record 前 64B == RECORDS.DAT[0:64]。
- cloud grid: pos sha 5eba223c..、uv sha 517bb84e..（2028B each，新 per-run）；同 run primary tick451 cloud min direct v == scroll 0x3f2d2f48；250/312 顶点色 == grid 色。
- rival_primary_k / rival_extra_parts：无已知读点，仍 UNKNOWN。
- 额外：sub_4DDF90 Interceptor attach→tick454 命中 0（不是 per-frame 调用 → 直接内存读才可行）。

## 3. s5-spec683（无 commit；已把 spec patch 应用到 STAGE5_FINAL，`77ebe38c`）
- **specular 不是真缺口**：retail tick451（v6d meta）539/539 draws flags bit3 clear；flags 分布 315×36 / 223×4 / 0×1；50 条 push records 无 bit3。spec 字段非零 8442/30150（28%）但高 24 位未初始化、低 8 位全 0 → 字段非零 ≠ 启用。engine flags 逐 pipeline 与 retail 相同 → engine_specular_enabled_vertices=0 与 retail 一致。tick452/run8/六帧 也全 bit3 clear。
- STAGE5_FINAL 更正：R6 仍 PARTIAL（去掉 specular 未测依据）；T4 → 与 retail 一致无 specular（specular-enable 语义 PASS）；M2 CLOSED/撤回。建议后：20 项 PASS 4 / PARTIAL 9 / DATA GAP 2 / UNVERIFIED 4 / CLOSED 1。
- 附：gate 的 ignore 只看 engine flags（stage4_v4_gate.py L335-337）→ 将来若 retail bit3 set 而 engine clear 会 false-pass；建议加 v4_specular_enabled_vertices（未改 gate）。

## 4. s5-mirror683（无 commit）：uk_road R1 左右镜像 = legacy 参考机位过期，不是 engine bug
- s1_road.yaml 的 static_cam 最后改于 `1ba7e46d`（12-15），此后 `be7c0c31`（12-18 17:13）按 memory dump 把主 3D 视角修正为 retail 屏幕右方向（vp 乘 scale(-1,1,1)）；旧机位是在镜像渲染器上以“黄线必须在右”扫出来的 → 现在镜像。
- 方向修复有内存依据：gstate camera_pose.right 是屏幕右方向；racer1 世界坐标投影 x=2497（retail 右侧银车） vs 修复前 1343。
- canonical default 无镜像：tick451 vs retail MAE 1.0509，整帧横翻后 19.5404（中央场景带 0.2621 vs 9.1710）；default state vs pairfinal 0.2209 vs 横翻 19.2438。
- 建议：不回退主 3D flip，不用 NFS4_NO_FLIP_X=1（非干净 A/B，同时停用 retail_view affine → 路面破碎）；Stage5 把 s1_road 记 stale legacy rig/known expected mirror，不作 R1 构图回归依据。
- 报告：build/recon/round683/s5_mirror683_REPORT.md（+2x2 证据图）。

## 5. 下一步
1. **0.75 因子**：853A98=3840 但同 tick quad 是 0.75×(84/60) → 找 0.75 的来源（也许是 HUD 全局缩放/另一个 state；同 run 读数）。这关系到 canonical overlay hud_canvas_width=2880 的正确性（现在被内存反证）。
2. P208 1 ULP / rival_primary_k、rival_extra_parts 读点 UNKNOWN。
3. 清理 `build/tmp/wt_round683_*` 与 target。
