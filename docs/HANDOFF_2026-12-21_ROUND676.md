# Round 676 交接：Stage1 641→653 fields；W 油门生效捕获（speed→30.5 m/s, collision 0x40004）；P208 tick450 相位也无 hybrid

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial（唯一 pending P208），阶段 5 未开始。HEAD 前 `1a7b5cf5`。

## 1. 计数 / 测试
- inventory **verified 5618 / partial 0**。
- 阶段 1：gap676 12 字段 36B（racer_index 0x0、racer_active_flag 0x4、flat_road_contact_flag 0x5、dynamics_enabled_flag 0x6、weather_type 0xE0、airborne_flag 0x1A6、reset_lockout_timer 0x1CC、reset_lockout_duration 0x1D0、camera_slot_index 0x1F0、ai_heading_error_q10 0x20C、ai_throttle_brake_command 0x210、ai_reposition_retry_timer 0x5DC）→ **fields 653 / covered 3357 / unknown 151 / gaps 21**；Racer 514 / 2649 (95.56%) / 123 / 14 gaps；instance unknown 1124；max gap 40B。
- `cargo test -p nfs4-engine -p nfs4-assets -p nfs4-gfx -p nfs4-memory --lib` **388 passed**；python memory_recon 159 OK；dump_state --check 两个 golden OK；policy/doc links OK。
- 合并：`d7ddf9dc`→`b74aa4f9`（statusdoc676）、`a9e4bbac`→`a10d3e9e`（gap676）、`93911c81`→`c4dbd7cc`（capture676 scripts）。

## 2. 阶段 4（无 engine 改动 → 数字同前）
default numeric/raw 6 PASS pending [P207,P208]；w2880 numeric/raw 7 PASS pending [P208]；run8 numeric 8/8、raw pending [P208]。文档 → R675（`b74aa4f9`）。

### 2.1 s4-p208tick450（无 commit）：tick450 相位也无 hybrid
- 1 次 launch 成功（pid 6148，menu_ready 4.599s，attach tick7，arm [450,450]；retail vulkana；E:\NFS4 未动）。
- **tick450 clip：94 条**（2×47 的 16,723B blob 逐字节全等），46 accept / 48 reject；**mirror 94/94 逐位一致**（164 accept 顶点），f32 reciprocal 164/164。实读输入 x,y,rhw,color,flag,u,v 全逐位相同（仅不用的 +8 scratch z 6 点变化）。
- **HW watch 修复生效**：tick400 就装（p=0x8514000，4×8B @ p+10280），异常回调无 backtrace；tick<448 只计数 780，记录 63 hits {448:15,449:15,450:6,451:12,452:15}；samples 连续无跳帧。
- **tick450 写现场**：6 hits = 2 pass×3 hit（PC 0x3d27e→0x3d283→0x3d289）；两 pass 的 hit seq = 19、66（T2 cell(6,4) 两次调用）。两 pass final 40B 相同且等于 clean T2 R：`3f800000 bf383ca5 3f7f89a1 3b13f69a a3a3a3a3 0 3c7961c6 3c51ec4b 40d7bc35 40b599a0`；21/21 前缀自洽。
- 本 run 无 hybrid；且 T1 cell(6,5) 与 T2 cell(6,4) 的 y/rhw 相等，run8 式 hybrid 在此退化为 clean T2（不可区分）。
- pass 数对账：byTick/330 == hits/3 == {448:5,449:5,450:2,451:4,452:5}。
- 结论：tick450 相位的输入/pool/clip 输出/driver 最终 40B 都无 hybrid → 不能解释 run8 hybrid。P208 317/318 未变。

## 3. s1-capture676：W 油门生效的第二次 active-race 采集
- 1 次 launch 成功（pid 28588，11:38:46；gate 4.5601s；attach tick7，start_tick 512，loop→1912；fresh copy；E:\NFS4 未变）。
- **W 油门**：Round675 修法 A 的 config.dat patch 离线 ok 但 attach 时 live active 表仍是 INPUTLIVE2_ACTIVE（slot2=0x017F0001）→ **A 未生效**；自动走修法 B `rebind_drive_keys_keyboard` ok、readback_matches=true。tick514 W down → 0x5C3AD0[0x11]=1（tick518 起）、0x81AC38 byte1 tick519 起=255、throttle_request=255、throttle_amount→1.0；**speed 0→1.28@544→10.49@640→24.82@832，max 30.519455 m/s@1071** ✓。
- **快照**：12 个（24,848B 同 674 格式），全 torn=false。
- **collision 帧内证据**（tick 边界快照看不到，hook onEnter 看到）：collisionWatchTotal=1095 非零 probe（cap 前 400：tick 838..1482）；event_code **0x40004 ×386 (racer0)**、**0x50005 ×14 (racers3/4/5)**；strength 0.0371..**25.0366**（max@1322）。0x40004 = sub_45CF20:282-284 的 surface_code|0x40000 路径（sub_45E2B0:27-28，racer+0x1D4=131 吻合）→ **新 event-code 家族**。
- 没拿到：wheel_impact_mask / road_query_fallback_code 非零样本；没有 tick-boundary 快照带非零 collision 字段（瞬态在 sub_44DDD0 内被清掉）。
- 25 gap：仍 4 个既有常量非零（96/96）、21 个全 0；无新 gap/新命名。
- caveat：6 个 count-only hook 的 rva 用了 VA 写错（5 attach 失败、sub_405A00 attach 到错地址，0 计数不可作证据）；worktree 已修，未重跑。active_bindings_final_ok=false 是口径 bug（正确的 slots0..3 复算 true）。
- 脚本：tools/memory_recon/s1_capture676*.py/js。

## 4. 下一步
1. **P208**：tick448/449/450/451/452 都无 hybrid（多次独立 run）→ run8 的 hybrid 是孤例；可能留作 UNKNOWN。如再试：Frida write watch 逐 pass 存 final 40B（本轮 63 hits 已做）。
2. 阶段 1：21 gap（Racer 14）；碰撞样本已到手（0x40004/0x50005）可继续命名；需要 Frida onEnter 抓整帧快照才能拿 collision 瞬态。
3. 清理 `build/tmp/wt_round676_*` 与 target。
