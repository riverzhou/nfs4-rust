# Round 675 交接：**Stage1 611→641 fields（gap675 14 + mine674 16）**；P208 watch 实证写序但 tick450 仍缺；W 键不是油门（绑定修复）

> **⏳ 历史文档（2026-12-26 归档）**：本页记录的是该时点的状态/数字，不是当前验收口径。
> 当前状态见 [根 README](../README.md) 与 [docs/README.md](README.md)、[docs/STATUS.md](STATUS.md)；
> 渲染唯一验收基准见 [docs/GOLD_STANDARD_TICK451_TICK640.md](GOLD_STANDARD_TICK451_TICK640.md)。

日期 2026-12-25。阶段 4 仍 partial（唯一 pending P208），阶段 5 未开始。HEAD 前 `6cc2d138`。

## 1. 计数 / 测试
- inventory **verified 5618 / partial 0**。
- 阶段 1：gap675（14 字段 27B：0x89..0x8C pad、0x454..0x460 gear-shift/input flags、0x5B8..0x5C4 AI slot states）+ mine674（16 字段 78B：0x0F0/0x0F4 road_node/race_progress、0x1A4..0x1C8 collision block、0x5D0..0x5EC glow/timers、0x6B4 watch）→ **fields 641 / covered 3321 / unknown 187 / gaps 25**；instance unknown **1412**；Racer 502 fields / 2613 covered (94.26%) / 159 unknown / 18 gaps；max gap 40B。
- `cargo test -p nfs4-engine -p nfs4-assets -p nfs4-gfx -p nfs4-memory --lib` **388 passed**；python memory_recon 156 OK；`dump_state --check` 两个 golden OK；policy/doc links OK。
- 合并：gap675 `4821c7a4`→`1af0efe7`；mine674 经 rebase 到 0d156615 后 `c481b2e3`→`8a814b74`（17 文件冲突：goldens keys 双保留、13 测试累计计数合并为 641/3321/187/25、Racer 502/2613/159/18；mine674 测试改名 `test_racer_round675_mine_fields.py`）；keyfix `daeade74`→`0d156615`；statusdoc675 `7991ba81`→`b53751c2`。

## 2. 阶段 4（无 engine 改动）
- default numeric/raw 6 PASS pending [P207,P208]；w2880 numeric/raw 7 PASS pending [P208]；run8 numeric 8/8 raw pending [P208]。
- 文档：`docs/STAGE4_STATUS.md`、`docs/STAGE4_FINAL.md` → R674 同步（b53751c2）。

### 2.1 s4-p208watch（无 commit）：1 次 launch；hardware write watch 实证写序；tick450 仍没观测到
- launch：pid 12708，menu_ready 4.5551s，attach tick7，install nfs4.exe+0x56c00，arm [450,450]；fresh copy retail675pwatch；E:\NFS4 未动。
- 硬件写 watch 装上并命中：tick448 在 sub_456C00 hook 里给 p+10280 (0x8416828) 装 4×8B 写断点；**12 hits**（all single-step, 0 error），hitByTick {448:3, 453:3, 454:6}。
- **写序直接实证**：每次完整重写 = 3 hits，PC RVA **0x3D27E / 0x3D283 / 0x3D289**（sub_1003CAE0；`movups [ecx+eax*8+0x50],xmm0` 16B x,y,z,rhw → `+0x60` 16B color,spec,u_pre,v_pre → `+0x70` 8B u,v）。
- 12 hits = 4 次完整重写：tick448×1、tick453×1、tick454×**2**（660=2×330）。**写次数 = 该 tick 的 pass 数（byTick/330）**，不是固定“每帧两次”；tick454 pass2 与 pass1 逐位相同。
- **失败点**：首次异常回调里 Thread.backtrace + 冷启花了 57ms → tick 从 448 跳到 453（449–452 缺失）→ tick450 相位（run8 oracle 相位）没观测到；captured=0。没再 launch。
- round671 的 tick450 输入核对已回答：覆盖 tick450 cloud batch 47 calls（含 cell(6,4) T2 seq34 与 cell(6,5) T1 seq36），mirror 47/47 无 hybrid → **tick450 输入本身不能解释 run8 hybrid**。
- P208 未变 317/318。

### 2.2 s1-keyfix（`daeade74`→`0d156615`）：W 不是油门——绑定修复
- 根因：**不是 SendInput/focus，是 W 根本不是油门**。inputlive2 dump：0x5C3AD0[0x11]=1、0x81AC38=7、0x8554B0=0x07000000，但 throttle_request/input=0、speed 0.15。活动 15 表 0x81AAC0 解码：slot0/1 转向、**slot2=throttle**、slot3=brake、slot4/5 flags、slot6..14 gear1..9。inputlive2 slot2=0x017F0001(pad axis1)、slot12=0x57001104(W=gear7)；E:\NFS4 config.dat raw19@0xB20 重排后 slot2=0x00000002(pad button0)，W 仍在 slot12。两种 config 都没有键盘 throttle。
- 修法（`tools/memory_recon/live_key_capture.py`，+`test_live_key_binding_round675.py` 7 tests）：
  - **A 推荐**：启动前 `lkc.patch_config_dat_bindings(DST/"SAVEDATA/config.dat")`（只对临时副本；0xB20 raw19：raw[1]=A, raw[0]=D, raw[2]=W, raw[3]=S；清 A/S/W 的重复 gear 槽 raw[5,11,16]；.round675.bak）→ W 变 throttle。
  - B 运行期：attach 后 `lkc.rebind_drive_keys_keyboard(pid)` 写 0x81AAC0。
  - 发键：`lkc.focus_foreground(hwnd)` → `lkc.send_scan(0x57, False)` 按住（结束 send_scan(0x57,True)）；转向 0x44/0x41。键盘扫描数组来自 WM_KEYDOWN（sub_54E580 用 lParam scan 写 0x5C3AD0），不是 DI；SendInput scan 与 keybd_event 都行。
  - 下一轮驱动采集时把 read_active_bindings + 0x81AC38 byte1 + racer 0x44C/0x450/0x550/0x824 写 meta 验收（期望 throttle=255、speed 上升）。

### 2.3 s1-gap675 / s1-mine674 细节
- gap675：0x89..0x8C orientation_renorm_align_pad（verified padding 3B）；0x454..0x460 downshift_flag/input_bit4_flag/input_bit5_flag/gear_shift_align_pad/gear_shift_delay_timer/input_action6_flag/input_action1_flag/shift_progress(0..384)；0x5B8..0x5C4 ai_update_timeslice_state/ai_reposition_target_state/ai_slot_state_reserved_word。goldens +14 keys。
- mine674（来自 12 快照+反编译）：0x0F0 last_progress_road_node、0x0F4 race_progress、0x1A4 vehicle_reset_flag、0x1A8 collision_other_racer_ptr、0x1AC collision_strength、0x1B0 collision_impulse_vec3、0x1BC collision_point、0x1C8 collision_event_code、0x5D0 glow_b_mode_change_tick、0x5D4 glow_b_mode_reserved（verified）、0x5D8 gear_ratio_hold_timer、0x5E4 ai_special_state_activation_count、0x5E8 tire_slip_deadline_tick、0x5EC ai_nearby_racer_road_node、0x6B4 progress_watch_tick、0x6B8 progress_watch_node。修正 0x1BC 0.596722→0.59668052 typo。

## 3. 下一步
1. **P208**（唯一 pending）：watch 已能证明写序；需要 tick450 相位（下次 hook 里不要 backtrace、tick<448 只计数、提前预热）。
2. 阶段 1：25 gap；W 绑定修好后可再采 collision/off-road。
3. 清理 `build/tmp/wt_round675_*` 与 target。
