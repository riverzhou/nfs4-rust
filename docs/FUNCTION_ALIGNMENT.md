# 函数对齐台账（阶段 2）

> 阶段 2 的“一个函数一个函数过”：每个反编译函数 → 项目 Rust 函数（file:line），
> 以及用内存 dump 验证它的证据。状态：**verified** = 有 dump/测试的数值对账；
> **partial** = 字段/公式已按源码移植，但还没有 dump 数值闭环；**unknown** = 未对齐。
> 对应 [MEMORY_MAP.md](MEMORY_MAP.md) 的语义符号；反编译源码在 `re/decompiled/`
> （gitignored）。新增条目必须带证据，不允许“看起来一样”。

## 已对齐（有 dump 数值证据）

| 反编译函数 (4.50) | 语义 | Rust 实现 | dump / 测试证据 | 状态 |
|---|---|---|---|---|
| `sub_4D5100` | tick → `m:ss.cc` 字符串（a2/64 秒，100*(a2%64)/64 百分秒） | **`nfs4-engine/src/lib.rs` `format_time_ticks/format_time`（HUD 生产路径已改用它）** + timing 测试 | 5964 tick → 1:33.18（HUD `BEST`）；`gstate` 的 `lap_times` 同一 tick 单位；2 个新单测 | verified |
| `sub_51B890` | 赛事建立：sim_tick=0，start_tick=512（replay 320） | `timing.rs` `RETAIL_START_TICK/_REPLAY` + `Engine::restart_race` 清零 sim_clock | gstate frame1435 sim_tick=452/start=512；`sub_51B890` 写 512 | verified（首次进赛事清零仍 partial） |
| `sub_51BBE0` | 每 sim tick 调用 + 倒计时灯阈值（−192/−128/−64） | `timing.rs` `retail_countdown_light()` + 2 tests | gstate 452 → 灯1；pairfinal 559 → 灯0 | verified |
| `sub_52B400` | 每 racer 的 progress/lap/圈时更新 | `memory_symbols.yaml` Racer 8 字段 + **`RaceState.lap_start_tick` / `lap_times_ticks`**（GO 时置 lap_start_tick，圈回绕 push `sim_tick-lap_start_tick`） | Racer 8 个对象；progress −22..−1；lap_start_tick=512；`dword_65A9D0=1087`；`7C4CEC=2` | verified（字段级） |
| `sub_49EA40` | 菜单键盘输入：主/副按键码 + repeat 计时器 | `memory_symbols.yaml` `input.menu.*` 9 scalars | pairfinal primary=28 secondary=13 vkey=13 tick_ms=4066；gstate 3944 | verified（字段级） |
| `sub_4D0760` | 时间差计算（progress/speed/finished tick） | `bridge.rs` 的 `gap_to_leader_ticks`/`finish_time_ticks` 字段 | sub_4D0760 读 +505/+540/+544/+2040 | verified（字段级） |
| `sub_403430` | racer road_node = `*(a1+1908)>>16`，speed_signed/abs | `bridge.rs` `speed_mps`、`road_node` | gstate/pairfinal racer road_node 1065..1086、speed 0.158..5.69 | verified |
| `sub_43A990` | 相机 pose 从目标 racer 拷贝：pos +8..16 / basis +52 0x24B | `bridge.rs` `RetailCameraView`（CameraPose: kind/target0/pos/forward/up/right/lens） | pairfinal camera kind=2, target0=racer0, pos(-79.748,8.629,64.197) | verified |
| `sub_4CF010` | 排位表 / rank 从 `*(v+676)` 排序 | `dispatch`/`state_bridge` 的 `position` check | HUD POSITION 8/8 == racer0 rank 8；ranks 8..1 | verified |
| `sub_402210` | 完圈：++laps_completed，finish_time = now − start_tick | `state_bridge` `laps` check；Racer `laps_completed`/`finish_time_ticks` | HUD LAP 1/2；`race.total_laps=2`；racer0 laps_completed=0 | verified |
| `sub_402A70` | racer flags/state 判定（flags bit0 与 state 联用） | `memory_symbols.yaml` Racer `flags`/`state` 字段 | pairfinal 玩家 flags 0x5、对手 0xB；state 0；`flags&1` 与 state 联用见 sub_402A70 | verified（字段级） |
| `sub_4CE720` | HUD 缩放常数（w/640, h/480, h/80, w/106.67, h/30） | `memory_symbols.yaml` `hud.scale_*` | pairfinal 4.5/4.5/27/27/72；4:3 逻辑宽 2880 | verified |
| `sub_453F10` | 投影 h/v（fov/tan） | `memory_symbols` `projection.h/v`；**`camera.rs projection_dump_tests`**（fov=2·atan(1080/v) → glam vulkan 投影回读） | pairfinal ±1446.8259；测试断言 x_axis.x·1920=+1446.83、y_axis.y·1080=−1446.83、fov 73.47985° | verified |
| `sub_4C70A0` | TR.INI → fog/light 全局 | `fog.color/density/horizon/regions`、`light.theta/rho` | pairfinal 0x009696C8, 30, 0.75, 4, 0.77, 0.15 | verified |
| `sub_432230` | ambient 逐通道缩放 | `scene::ambient_scale_argb` + `ambient_scale_dump_tests` | pairfinal ambient.r/g/b=100,100,100 → identity；50%→乘半，200%→全255 | verified |
| `sub_41C850` | 时间限制：limit_tick = start_tick + N | `race.limit_tick` scalar | pairfinal limit=0（起跑格）; 7C4CEC 进公式 | verified（字段） |
| `sub_4C9C30`（天空部分） | 17 色天空渐变表 `dword_7C84C8`：`palette[0]=hrzSkyTopColor`，`palette[1+i]=palette[16-i]=floor_lerp(hrzSunColor, hrzOppositeSunColor, i/8)`；`dword_7C84D0` 16 色 draw ring | `scene::retail_sky_palette` + `sky_palette_dump_tests` | dump `sky.palette`（17）逐元素相等；`sky.ring` = palette[2..]+[palette[-1]]；`sky.band_scale` 前 16 项全 1.0（第 17 项是未初始化栈值，不入表） | palette verified；函数其余( fog/particles remain partial) |
| `sub_4013B0` | 初始化 8 个 AgentBlock：`racer+0x5B4=agent`，`agent+0x10=racer`，`agent+0x38= sim_tick+640`（非 replay；replay 时 0） | `docs/memory_symbols.yaml` 的 `AgentBlock` layout + `racer_agents` static_array；`docs/data/*_state.json`；Rust `nfs4-memory` 的 `StaticArray` 提取与 `pairfinal_agent_blocks_match_racers_and_grid_invariants` 测试 | `state.json` 8 条 `racer_agents`：`owner_racer==racer_table[i]`、`racers[i].agent_ptr==0x5CB588+i*0x68`、`eligible_tick=640`；gstate golden 同值；`dump_state --check` 通过 | verified |
| `sub_466B00` | 轴绑定求值：device=`raw>>28`，axis=bits24..27，state=`dword_682BD4[33*dev+axis]>>8`；按 raw byte1/byte2 双阈值映射到 0..255 | `crates/nfs4-engine/src/input.rs::eval_axis_value` + `axis_evaluator_matches_both_ranges_and_centre` | pairfinal active raw `0x007f0001`/`0x80ff01`/`0x17f0001`/`0x180ff01`，轴状态 32767→127，四条求值均为 0（`pairfinal_active_bindings_decode_to_four_zero_bytes`）；边界单测 0/32767/65535→0/254 | verified |
| `sub_466A70` | 按钮绑定求值：`byte_682BB4[132*dev+button]!=0 ? 255 : 0` | `input.rs::eval_button_value` + `button_and_keyboard_evaluators_match_dump_layout` | pairfinal 按键字节全 0 → 0；测试 raw 0x2(button0)/0x402(button4) 按下→255、松开→0 | verified |
| `sub_466C00` | 键盘扫描码绑定：`byte_5C3AD0[byte1]!=0 → 255` 并清 `byte_5C3B07` | `input.rs::eval_keyboard_value` + `button_and_keyboard_evaluators_match_dump_layout` | pairfinal 键盘 128 B 全 0；raw `0x4a002404`(scan 0x24) 命中→255 且清 pending 位；active 15 项求值全 0 | verified |
| `sub_4E0330` | 绑定表选择：`selector==1 ? dword_7C4770 : dword_7C4724` | `input.rs::select_binding_table` + `threshold_and_table_selection_match_dump` | pairfinal `dword_7C4BEC=0` 走 first(19 项)，公开表 raw 19 项与 dump 完全相同 | verified |
| `sub_4DF090` | 活动绑定 15 项→每玩家 4B（转向/油门/刹车/flags）；32 项菜单扫描→mask；ring cursor/index | `input.rs::decode_driver_input` / `decode_menu_mask` / `store_menu_mask` + `pairfinal_active_bindings_decode_to_four_zero_bytes` / `decoded_driver_input_handles_steer_throttle_brake_and_flags` / `pairfinal_menu_bindings_produce_zero_mask_and_ring_slot_4` | pairfinal active 15 项、轴 32767、按钮/键盘 0 → `[0,0,0,0]`；menu32 全 0 输入→mask 0；cursor 0x123→ring index 4→cursor 0x124，ring 全 0 | partial（驾驶 4B、menu mask、ring 索引/写槽已对齐；末尾 sub_4DF880 的完整环提交未接入） |
| `sub_4DE9B0` | 阈值选择 `binding_threshold(sel)=((sel==0?9:sel-1)<<8)+516`；绑定复制序列未完全解码 | `input.rs::binding_threshold` + `threshold_and_table_selection_match_dump` | pairfinal selector 1/2/3 → 516/772/1028，匹配 dump 0x81AB40/44/48；[0,1,2]→2820 边界 | partial（阈值公式已对齐；绑定复制序列待汇编确认） |
| `sub_52AE40` | 排位 comparator：双方完赛比 `lap_start_tick`（较小在前）；完赛者优先；否则 progress_nodes 大者在前，相等时 last_node_tick 小者在前 | `crates/nfs4-engine/src/standings.rs::compare_standings` + `finished_racers_sort_before_unfinished_and_by_lap_tick` / `equal_progress_tie_breaks_on_smaller_last_node_tick` | pairfinal progress `[-22,-19,-16,-13,-10,-7,-4,-1]` → 顺序 `[7,6,5,4,3,2,1,0]`，与 dump rank 8..1 一致；完赛/tie-break 合成单测覆盖 | verified |
| `sub_52AF70` | 清 rank；过滤 `flags bit7`、`flags&1 && state==4`、`flags&4 && two-player && grid_blocked[grid_slot]`；按 sub_52AE40 排序并赋 rank=position+1 | `standings.rs::recompute_ranks` / `is_standing_eligible` + `pairfinal_order_and_ranks_match_dump` / `eligibility_masks_and_two_player_grid_block` | pairfinal/gstate 8 车全入选，`gather order=[7,6,5,4,3,2,1,0]`，写回 rank `[8,7,6,5,4,3,2,1]` 与两份 golden 完全一致；mask 测试 | verified |
| `sub_453FB0` | 逐点投影：`rhw=1/z`（abs(z)==0 替换为 1/65536），`x=h*rhw*x+cx`、`y=v*rhw*y+cy`，按 bit 比较写 cull flags（w≥1→16，y<120→8，y>2040→4，x<0→1，x>3840→2） | `crates/nfs4-engine/src/projection.rs::project_retail_point` / `project_retail_points` + 4 个 projection 测试 | pairfinal 常量 bits `h=0x44b4da6e,v=0xc4b4da6e,cx=1920,cy=1020,limits 0..3840/120..2040,w_limit=1.0`；`(0,0,2)→(1920,1020,rhw=.5,flags0)`；z=1→rhw1/flag16；零深度→z bits 0x37800000/rhw65536 | verified |
| `sub_4FEB60` | 油门/刹车/转向平滑与输出：throttle step=16；转向同号使用 `racer+1140 +0x1F4`，回零/异号使用 `+0x1F8`；`throttle_amount=min(1,in*0.003921568859)`、`steering_magnitude=abs(smoothed+1)*0.0078125` | `crates/nfs4-engine/src/control.rs::approach_u8` / `approach_steering` / `throttle_amount` / `brake_amount` / `steering_magnitude` + 3 tests | pairfinal racer0 `smoothed_steering=0→steering_magnitude bits 0x3c000000`、throttle/brake 0→0；gstate brake_input=255→brake_amount=1.0；常量 bits `59BBF8=0x3b808081`/`59BBFC=0x3c000000`；0→255 用 16 tick | partial（纯平滑与最终输出已对齐；gear/事件/手刹/音频分支未移植） |
| `sub_466C40` | menu binding 求值：kind4 键盘扫描或 `dword_682B80` stick bits（75/77/72/80/28 对应 bit4/8/1/2/0x10）；kind1 轴>128→255；其他 kind 走求值器表 | `input.rs::evaluate_menu_binding` + `menu_keyboard_and_stick_bits_match_sub_466c40` | pairfinal 32 项 menu 表全 0 输入→mask 0；合成 scan 0x4B 键盘/stick bit4→255；`0x42003004` 高 bits 的 scan=0x30 命中→255 | partial（menu 实测 kind2/4 分支已对齐；POV kind3/menu kind5 分支未移植） |
| `sub_4DF4B0` | gear fallback：低 nibble=3 时 0→1；低 nibble=4 时 1→0、>1→1；其余原样 | `input.rs::gear_request_fallback` + `gear_request_helpers_match_shift_selector_branches` | 逐分支断言 `(0,3)→1`、`(1,4)→0`、`(4,4)→1`、`(4,0)→4` | verified |
| `sub_4DF460` | gear step：低 nibble=3 且 `current < limit-1` 则 +1；低 nibble=4 且 current!=0 则 -1 | `input.rs::gear_request_step` + `gear_request_helpers_match_shift_selector_branches` | 断言 `(2,5,3)→3`、`(3,5,3)→4`、`(4,5,4)→3`、`(0,5,4)→0`、无 selector 原样 | verified |
| `sub_460A90` | 将解码输入映射到 racer：throttle 经 `byte_81A9C0[]`，brake，符号扩展 steer，flags bit4/5 与 gear1/2/5/6/7/8/9 事件位，+1524 mod3 计数 | `input.rs::requested_controls` + `sub_460a90_request_mapping_covers_pairfinal_zero_and_flag_cases` | pairfinal identity lookup + 全 0 解码→throttle/brake/steer 0、flags 全 false；合成 lookup/steer=-5/flags=0x36 覆盖 lookup、符号、handbrake、action、gear6；gear5 计数 2→0 | partial（请求字段映射已对齐；动态 gear fallback/事件处理/sub_40C5F0 调用未接入） |
| `sub_4CA350` | 默认 `fog.color|0xFF000000`+`fog.density`；先由 sub_43ADC0 取 road_node，再按 `dword_7C85F4` 个 36B region 首条覆盖记录在 start/centre/end 之间插值 BGR+density，整数截断 | `crates/nfs4-engine/src/fog.rs::retail_fog_state` / `retail_fog_state_for_camera` + `fog::tests`（5 个） | `fog_regions` 4 条入 YAML/golden；camera slot0 kind2/road_node1065→0xFF9696C8,density49；node260→0xFFC8B464,80；node910→90；node420→80；未命中→0xFF9696C8,30；disabled region 跳过 | verified |
| `sub_43ADC0` | 相机 slot 取 road_node：override 优先读 kind；kind19 经 `660DF0[2*obj+368+slot]` 重定向；最终取 `v6+200` 非负值，否则 `v6+120` | `crates/nfs4-engine/src/camera_lookup.rs::camera_road_node` / `kind19_table_index` + 4 个 camera_lookup 测试 | pairfinal slot0: kind2, override 空, road_node1065, override-1 → 1065，与 racer0.road_node 相等；合成覆盖 override 优先/非负 override/kind19 表索引 `2*3+1=7` | verified |
| `sub_4F0240` | 将输入 dword 写到 `dword_823C9C`（光照全局 flag） | `crates/nfs4-engine/src/lighting.rs::copy_lighting_flag` + `pairfinal_lighting_flag_copy_matches_dump` | pairfinal `dword_7C3D34=1` 与目标 `0x823C9C=1` 精确相等 | verified |
| `sub_4F0260` | 将输入 3 个 dword 原样拷到 `0x5BCFCC/D0/D4`（sun 方向） | `lighting.rs::copy_sun_vector_bits` + `pairfinal_sun_vector_copy_matches_dump_bits` | pairfinal 源 `light.sun_x/y/z` 与目标 3 dword bits 均为 `0xbf15495a,0x3f4f1bbd,0x3d96dfa9` | verified |
| `sub_4F0190` | `dword_823C88 = (a1 != 0)` 返回 BOOL | `lighting.rs::set_nonzero_flag` + `small_lighting_setters_reproduce_pairfinal_target_globals` | pairfinal target `0x823C88=0`；输入0→0，输入非0→1 | verified |
| `sub_4F01C0` | 将参数原样写 `dword_823CAC` 并返回它 | `lighting.rs::set_value_b` + `small_lighting_setters_reproduce_pairfinal_target_globals` | pairfinal target `0x823CAC=0x1033` | verified |
| `sub_4F01E0` | `v2=a1<<24`；`dword_5BD010=a2<<24`；`5BD000/4` 低24保留或 v2；`5BD00C=v2`；返回更新后的 `5BD004` | `lighting.rs::set_color_alpha` + `small_lighting_setters_reproduce_pairfinal_target_globals` | pairfinal target `5BD000=0xffa0a9ef`、`5BD004=0xff353877`、`5BD00C=0xff000000`、`5BD010=0x3f000000`；输入 a1=ff/a2=3f 复现 | verified |
| `sub_4F0280` | 复制源 0x24 B 到 `dword_5BD018`，返回源指针 | `lighting.rs::copy_light_matrix` + `small_lighting_setters_reproduce_pairfinal_target_globals` | pairfinal 9 dword target matrix bits `bf265a3f,bd9d8e43,bf4195a3,0,3f7eaf75,bdcf48eb,3f429571,bd86b25b,bf257f8e` 逐项相等 | verified |
| `sub_4F0350` | 将 a1,a2 写 `dword_5BCFFC`/`dword_5BD008`，返回 a2 | `lighting.rs::set_value_pair` + `small_lighting_setters_reproduce_pairfinal_target_globals` | pairfinal target `5BCFFC=0xc3b4b4c3`、`5BD008=0xddc7c7dd` | verified |
| `sub_5471B0` | `sqrt(a1)`（f32 参数提升 double） | `crates/nfs4-engine/src/retail_math.rs::retail_sqrt` + `sqrt_wrapper_matches_known_values` | 0→0、4→2、1→1、2→√2（tolerance1e-15） | verified |
| `sub_5471C0` | `sin(a1 * dbl_5A9E68)`，dbl bits 0x401921fb2c756daf=6.283184714（turns 单位） | `retail_math.rs::retail_sin_turns` + `turn_sin_cos_wrappers_match_quarter_turns` | 0→0、0.25→1（1e-12）；常数非标准2π的 0.125 turn 偏差在 1e-8..1e-6 被固定 | verified |
| `sub_5471E0` | `cos(a1 * dbl_5A9E70)`，同一 dump 常数 0x401921fb2c756daf | `retail_math.rs::retail_cos_turns` + `turn_sin_cos_wrappers_match_quarter_turns` | 0→1（1e-15）；0.5→-1；0.25 的余误差约1e-7 由零售常数而非标准2π决定 | verified |
| `sub_547200` | 对同一 turn 参数分别调用 sin/cos 并写回两个 f32 | `retail_math.rs::retail_sincos_turns` + `sincos_helper_matches_individual_wrappers` | 7 个 turn 值（0,0.125,0.25,0.5,0.75,1,-0.25）结果 bits 与单独 sin/cos wrapper 逐位一致 | verified |
| `sub_54C7D0` | 行主序 X 旋转矩阵 `[1,0,0;0,c,-s;0,s,c]` | `retail_math.rs::retail_rotation_x` + `retail_rotation_matrices_match_the_decompiled_layouts` | 0.25 turn → c≈-2e-7、s=1，按 dump cos/sin 拼出 9 项；0 turn 单位 X 矩阵 | verified |
| `sub_54C830` | 行主序 Y 旋转矩阵 `[c,0,s;0,1,0;-s,0,c]` | `retail_math.rs::retail_rotation_y` + 同上测试 | 0.25 turn → `[c,0,1,0,1,0,-1,0,c]`；0 turn 单位矩阵 | verified |
| `sub_54C890` | 行主序 Z 旋转矩阵 `[c,-s,0;s,c,0;0,0,1]` | `retail_math.rs::retail_rotation_z` + 同上测试 | 0.25 turn → `[c,-1,0,1,c,0,0,0,1]`；0 turn 单位矩阵 | verified |
| `sub_546FE0` | 3×3 basis 转置写入目标 9 float（dst 行 = src 列） | `crates/nfs4-engine/src/view_cache.rs::transpose3_row_major` + `transpose_matches_sub_546fe0_layout` | pairfinal right/up/forward 作为源：输出 `[right.x,up.x,fwd.x, right.y,up.y,fwd.y, right.z,up.z,fwd.z]` 逐项相等 | verified |
| `sub_43C1C0` | view cache：pos(0..2)、basis rows(3..11)、transpose(15..23)、translation `-pos·right/-pos·up/-pos·forward`（x87 double dot→f32） | `view_cache.rs::build_view_cache` + `pairfinal_view_matrix_cache_matches_all_24_float_bits` | pairfinal 0x66183C 的 24 个 f32 bits 全等（含 translation bits 40a804f3/408abe6d/42cd041d） | verified |
| `sub_54B9E0` | 行主序3×3矩阵乘，按反编译运算顺序 `a1*b3+a0*b0+a2*b6` 等9项；支持输出别名（按值传参） | `retail_math.rs::retail_mat3_mul` + `mat3_mul_matches_identity_and_retail_rotation_products` | 单位矩阵左右乘等于原矩阵；Z(0.25)*X(0.25) 三行首行 = [c,-s*c,s²] 与 retail sin/cos 数值一致 | verified |
| `sub_54CE50` | 返回 `byte_5C3AD0[a1]`（键盘扫描码状态字节） | `input.rs::keyboard_scan_value` + `keyboard_scan_query_matches_pairfinal_zero_and_inputlive2_0x11` | pairfinal 128B 全0→0；inputlive2 scan0x11→1、scan0x24→0，与 dump 一致 | verified |
| `sub_51EDA0` | `dword_853B6C <= -74`（有符号比较） | `timing.rs::retail_countdown_timeout_check` + `countdown_timeout_check_matches_dump_zero_and_threshold` | pairfinal dword_853B6C=0→false；-73→false、-74→true、-100→true | verified |
| `sub_5470C0` | 3D dot product，运算顺序 `a.z*b.z+a.y*b.y+a.x*b.x` | `retail_math.rs::retail_dot3` + `dot3_matches_pairfinal_orthonormal_camera_basis` | pairfinal basis 相互 dot绝对值 ≤3.83e-5；单位长度与1差 ≤1.9e-4；[1,2,3]·[4,5,6]=32 | verified |
| `sub_4CA170` | 包装 `sub_469170(21, 0)`：保留 cache 语义的 state21→0 调用 | `render_state.rs::sub_4ca170_action` + `sub_4ca170_resets_state21_through_cache` | pairfinal key21=1→CallDriver(21,0)，key21变0，再调用为CachedHit | verified |
| `sub_546C50` | 反向行主序 X 旋转（`[1,0,0;0,c,s;0,-s,c]`），用同一 retail sin/cos | `retail_math.rs::retail_rotation_x_inverse` + `inverse_x_y_rotations_match_transposes_of_normal_rotations` | 对 6 个 turn（0,0.125,0.25,0.5,0.75,-0.25）与 `retail_rotation_x` 的转置逐项完全相等 | verified |
| `sub_546CB0` | 反向行主序 Y 旋转（`[c,0,-s;0,1,0;s,0,c]`），用同一 retail sin/cos | `retail_math.rs::retail_rotation_y_inverse` + 同上测试 | 对同一 6 个 turn 与 `retail_rotation_y` 的转置逐项完全相等 | verified |
| `sub_54C700` | 左乘 retail Z 旋转到已有3×3矩阵：前两行 `c*row0 - s*row1` / `s*row0+c*row1`，第三行保持；支持源/目标别名 | `retail_math.rs::retail_rotate_z_matrix` + `rotate_z_matrix_matches_z_left_multiplication` | `Z(0.25)*m` 与直接公式9项差<1e-6；第三行保持；turn0 原样返回 | verified |
| `sub_546D10` | 反向行主序 Z 旋转 `[c,s,0;-s,c,0;0,0,1]`，使用同一 retail sin/cos | `retail_math.rs::retail_rotation_z_inverse` + `inverse_x_y_rotations_match_transposes_of_normal_rotations` | 6 个 turn 上与 `retail_rotation_z` 转置9项完全相等，且公共测试同时覆盖 X/Y/Z 三轴 | verified |
| `sub_5470E0` | 对向量数组中每个点做 dot(vector, fixed)，按 z/y/x 顺序求和 | `retail_math.rs::retail_dot3_many` + `dot3_many_matches_individual_dot_products` | 3 个向量的每个结果与 `retail_dot3` 单独调用完全相等；空数组返回空 | verified |
| `sub_546E80` | 向量数组逐项加同一固定向量（x/y/z 各加） | `retail_math.rs::retail_add3_many` + `vector_add_sub_scale_helpers_match_per_element_math` | `[[1,2,3],[-4,5.5,0]]+[4,5,6]=[[5,7,9],[0,10.5,6]]`；空数组为空 | verified |
| `sub_546ED0` | 向量数组逐项减同一固定向量 | `retail_math.rs::retail_sub3_many` + 同上测试 | 2 个向量逐项差正确：`[-3,-3,-3]`、`[-8,0.5,-6]`；空数组为空 | verified |
| `sub_546F20` | 向量数组逐项乘同一标量 | `retail_math.rs::retail_scale3_many` + 同上测试 | scale2 得 `[[2,4,6],[-8,11,0]]`；空数组为空 | verified |
| `sub_547030` | 3D cross product，按反编译 operand 顺序 `x=a1*b2-a2*b1` 等 | `retail_math.rs::retail_cross3` + `cross3_matches_axes_and_pairfinal_right_times_up` | 轴 `[1,0,0]×[0,1,0]=[0,0,1]`；pairfinal `right×up` 三项与 `forward` 差 <1e-3 | verified |
| `sub_547190` | 两 f32 参数相除并返回 double（`a1 / a2`） | `retail_math.rs::retail_float_div` + `float_div_wrapper_matches_dump_style_values` | 3/2=1.5、-1/4=-0.25、0.5/0.5=1；1/0 为无穷大，与 f64 除法一致 | verified |
| `sub_49F4B0` | selector 18/36→0，其余原样；结果写 `dword_72B5BC` 并返回 | `retail_misc.rs::sanitize_track_selector` + `track_selector_sanitize_matches_sub_49f4b0` | 18→0、36→0、0→0、17→17、37→37 | verified |
| `sub_4AA050` | 返回 `dword_7419E4 == 0` | `retail_misc.rs::track_selector_flag_is_clear` + `selector_flag_and_getter_match_pairfinal_values` | pairfinal dword_7419E4=2→false；0→true | verified |
| `sub_472060` | 返回 `dword_68A090` | `retail_misc.rs::current_selection_value` + `selector_flag_and_getter_match_pairfinal_values` | pairfinal dword_68A090=0x17=23→23 | verified |
| `sub_4B6FE0` | `sprintf_(&unk_741A60,"go%02d",a1)` 并返回静态缓冲 | `retail_misc.rs::go_archive_name` + `go_archive_name_formats_two_digit_ids` | 0→"go00"、7→"go07"、12→"go12" | verified |
| `sub_547600` | 3D向量长度 `sqrt(y*y + x*x + z*z)`（按此顺序求和，返回double） | `retail_math.rs::retail_vec3_length` + `vec3_length_and_normalize_match_known_vectors` | [3,4,0]→5、[1,2,2]→3、零向量→0 | verified |
| `sub_547090` | 3D向量归一化：三个分量乘 `1/length` | `retail_math.rs::retail_normalize3` + 同上测试 | [3,4,0]→[0.6,0.8,0]、[0,2,0]→[0,1,0] | verified |
| `sub_547070` | 先 `sub_547030` cross 再 `sub_547090` normalize | `retail_math.rs::retail_normalize_cross3` + `normalize_cross_matches_axis_basis` | X×Y→Z单位向量、Y×Z→X单位向量，逐项相等 | verified |
| `sub_54B5D8` | 置 `dword_9E7F94 = 1` | `retail_misc.rs::enable_9e7f94_flag` + `tiny_global_setters_match_pairfinal_flag_values` | pairfinal dword_9E7F94=1（该setter已运行的结果） | verified |
| `sub_54B5E4` | 置 `dword_9E7F94 = 0` | `retail_misc.rs::disable_9e7f94_flag` + 同上测试 | 从1→0，返回值0 | verified |
| `sub_552100` | 置 `dword_9E94D4 = 0` | `retail_misc.rs::clear_9e94d4_flag` + 同上测试 | pairfinal dword_9E94D4=0；从4→0，返回值0 | verified |
| `sub_54B904` | EnterCriticalSection 后 `++BYTE2(dword_9EF372)` | `retail_misc.rs::RetailCounterState::enter` + `counter_byte_lanes_and_slot_match_pairfinal_dword_9ef372` | pairfinal word=0x01000020 → enter后0x01010020（BYTE2+1） | verified |
| `sub_54B91C` | `--BYTE2(dword_9EF372)` 后 LeaveCriticalSection | `RetailCounterState::leave` + 同上测试 | 0x01010020 → leave后恢复0x01000020 | verified |
| `sub_54B934` | `dword_9EF388[dword_9EF372>>24]=result; ++HIBYTE(dword_9EF372); return result` | `RetailCounterState::push` + 同上测试 | word=0x01000020、result0x12345678→slots[1]=result、word变0x02000020、返回值不变 | verified |
| `sub_46C940` | `dword_686370 = dword_7C4CF4 ^ (*a1 == 1)` | `retail_misc.rs::selector_xor_result` + `selector_xor_and_pair_init_match_pairfinal_globals` | pairfinal dword_7C4CF4=0、686370=0；0^false=0、0^true=1、1^false=1、1^true=0 | verified |
| `sub_481E20` | 置 `dword_726D04=1`、`dword_726D00=0` | `retail_misc.rs::init_726d_pair` + 同上测试 | 从(99,99)→(1,0)；pairfinal snapshot该两地址均为0（函数在此刻未运行） | verified |
| `sub_4F0080` | lighting全局块初始化：sky0..2=127、split=0、color1/3=0xFF000000、value_c=0x7F7F7F7F、alpha=0x3F000000、levels=255、value_d=0xFFFFFFFF、matrix=identity、dir_y=0xBF800000、color0=0xFF7F7F7F、value_e=1等；返回-1082130432(0xBF800000) | `lighting.rs::retail_init_lighting` + `sub_4f0080_retail_init_sets_all_lighting_defaults` | 全部字段对反编译常量逐项断言；pairfinal当前仍保持init值flag_a=0、color3=0xFF000000、alpha=0x3F000000 | verified |
| `sub_54C348` | 索引表相对偏移读取：i>=count→0/null；否则 `a1 + *(u32*)(a1+8*i+20)` | `retail_table.rs::IndexedOffsetTable::resolve_relative` + `resolve_relative_matches_sub_54c348_in_bounds` | base0x1000、entries field20=0x100/0x200/0x300→0x1100/0x1200/0x1300；i=3/u32MAX→None | verified |
| `sub_54C355` | 索引表field16读取：i>=count→*out=0；否则 `*out=*(u32*)(a1+8*i+16)`并返回值 | `retail_table.rs::IndexedOffsetTable::read_field16` + `read_field16_matches_sub_54c355_and_zeroes_out_on_bounds` | field16=[0x10,0x20,0x30]：i=1→0x20并写out；i=3→None且out清0 | verified |
| `sub_5474D8` | 六limb counter一步：B+=A→C+=B+carry→D+=C+carry→E+=D+carry→F+=E+carry；A++并短路向上进位；返回F | `retail_counter.rs::RetailCounter::step` + `sub_5474d8_step_matches_pairfinal_snapshot_arithmetic` | pairfinal 0x5C3A68..7C 六值=0xA3A26D33/0x769B4B7A/0x2ABC21F6/0x87A77371/0x65BCAE5A/0x74BED075 → step后 f68=0xA71CCCE5,a7c=0x74BED076,b78=0xDA7B7ECF,c74=0x6222F240,d70=0x8CDF1437,e6c=0x037A5FB1 | verified |
| `sub_54B9B0` | `timer=(double)(u16)sub_5474D8()*flt_5AA0F4`，flt bits0x37800000=1/65536 | `RetailCounter::timer` + `sub_54b9b0_timer_matches_pairfinal_scale` | step后低16=52453 → timer=52453/65536=0.8003692626953125 | verified |
| `sub_469530` | 空函数（反编译body仅`;`） | `retail_misc.rs::noop_469530` + `noops_and_clear_823c_pair_match_decompiled_effects` | 调用无副作用；同测试验证邻近noop | verified |
| `sub_469550` | 空函数（反编译body仅`;`） | `retail_misc.rs::noop_469550` + 同上测试 | 调用无副作用 | verified |
| `sub_4EFE80` | 将 `dword_823C98` 与 `dword_823C94` 清0 | `retail_misc.rs::clear_823c94_98` + `noops_and_clear_823c_pair_match_decompiled_effects` | pairfinal启动前值0x05F4B40C/0x05F7C4D4 → 清0 | verified |
| `sub_41D590` | `dword_7C4CE4 >= 10 && dword_7C4CE4 <= 18` | `retail_misc.rs::race_selector_is_10_to_18` + `race_selector_range_matches_sub_41d590` | pairfinal value0→false；9→false、10→true、18→true、19→false | verified |
| `sub_4F0370` | 打包RGB a1：v1=R,v2=G,v3=B；split=(v1/3,v2/3,v3>>1)；levels=min(2v,255)及levels-split；color0/1低24由输入/split组成；sky0..2=v1..v3 | `lighting.rs::retail_color_from_packed_rgb` + `sub_4f0370_packed_rgb_matches_pairfinal_derived_globals` | a1=0x00A0A9EF：sky=A0/A9/EF，split=53/56/119，levels=255/255/255/202/199/136，color0=FFA0A9EF，color1=FF353877，返回119；dump的目标5BCFD8/E0、5BCFE4..F8、5BD000/4全对得上 | verified |
| `sub_41D820` | 返回 `flt_5CCF48`（f32提升double） | `retail_getters.rs::sub_41d820` + `pairfinal_global_getters_match_dump_bits` | pairfinal bits 0x3F6147AE = 0.8799999952316284 | verified |
| `sub_41D840` | 返回 `dword_5CCF44` | `retail_getters.rs::sub_41d840` + 同上测试 | pairfinal 值=50 (0x32) | verified |
| `sub_41D850` | 返回 `dword_5CCF40` | `retail_getters.rs::sub_41d850` + 同上测试 | pairfinal 值=7 | verified |
| `sub_41E610` | 返回 `dword_5CCF4C` | `retail_getters.rs::sub_41e610` + 同上测试 | pairfinal 值=0 | verified |
| `sub_460950` | 返回 `dword_681718` | `retail_getters.rs::sub_460950` + 同上测试 | pairfinal 值=0 | verified |
| `sub_460990` | 返回 `dword_6817F8 - dword_6817F0`（32位wrap） | `retail_getters.rs::sub_460990` + 同上测试 | pairfinal 0-0=0 | verified |
| `sub_4318B0` | `*(u32*)(a1+40)==0` | `retail_getters.rs::sub_4318b0` + `field_mask_getters_match_operator_bits` | 输入0→true、1→false | verified |
| `sub_452260` | `*(u32*)(a1+24) & 2` | `retail_getters.rs::sub_452260` + 同上测试 | 0→0、2→2、0xFFFFFFFD→0、0xFFFFFFFF→2 | verified |
| `sub_4522A0` | `*(u32*)(a1+24) & 1` | `retail_getters.rs::sub_4522a0` + 同上测试 | 0→0、1→1、2→0、0xFFFFFFFF→1 | verified |
| `sub_412210` | `byte(a1+1692)`低两位任一非0→true | `retail_getters.rs::sub_412210` + `byte1692_low_two_bits_match_sub_412210` | 0/0xFC→false；1/2/3/0xFD/0xFE/0xFF→true | verified |
| `sub_472DE0` | signed `*a1 < 50` | `retail_getters.rs::sub_472de0` + `more_pairfinal_global_getters_match_dump_values` | 49→true、50→false、-1→true | verified |
| `sub_475A70` | 返回 `dword_68A228` | `retail_getters.rs::sub_475a70` + 同上测试 | pairfinal 0x052FB840=87,013,440 | verified |
| `sub_480190` | 返回 byte_726C10 | `retail_getters.rs::sub_480190` + 同上测试 | pairfinal 0 | verified |
| `sub_4819F0` | 返回 dword_5B7614 | `retail_getters.rs::sub_4819f0` + 同上测试 | pairfinal 0 | verified |
| `sub_4826E0` | 返回 dword_5B761C | `retail_getters.rs::sub_4826e0` + 同上测试 | pairfinal 0xFFFFFFFF | verified |
| `sub_492550` | 返回 dword_72939C | `retail_getters.rs::sub_492550` + 同上测试 | pairfinal 0x68C870=6,867,056 | verified |
| `sub_487C50` | 返回 `*(u32*)(a1+132)` | `retail_getters.rs::sub_487c50` + 同上测试 | 输入0x12345678→返回同值 | verified |
| `sub_488370` | 返回 `*(u32*)(a1+180)` | `retail_getters.rs::sub_488370` + 同上测试 | 输入0x89ABCDEF→返回同值 | verified |
| `sub_488C40` | `(a>>16)+(b>>16)` int算术右移 | `retail_getters.rs::sub_488c40` + `signed_hi16_sum_and_bracket_string_predicate` | (0x10000,0x20000)→3；(0xFFFF0000,0x10000)→0；(0xFFFF0000,0)→-1 | verified |
| `sub_48E720` | 字符串首`[`且末`]` | `retail_getters.rs::sub_48e720` + 同上测试 | "[abc]"/"[]"→true；"[abc"/"abc]"/空→false | verified |
| `sub_41C5D0` | selector 0或5→-1，否则1 | `retail_getters.rs::sub_41c5d0` + `selector_and_scaling_helpers_match_decompiled_formulas` | pairfinal selector dword_7C4CE4=0→-1；5→-1；1→1 | verified |
| `sub_41DF30` | 常量返回1 | `retail_getters.rs::sub_41df30` + 同上测试 | 返回1 | verified |
| `sub_420DC0` | 常量返回1 | `retail_getters.rs::sub_420dc0` + 同上测试 | 返回1 | verified |
| `sub_429D20` | 返回 dword_7C4B28 | `retail_getters.rs::sub_429d20` + 同上测试 | pairfinal 0x174C=5964 | verified |
| `sub_41F360` | `dword_5CD0BC[6*a1]!=0` | `retail_getters.rs::sub_41f360` + 同上测试 | slot0→false、1→true | verified |
| `sub_42E310` | a2<=0时 a1=127-a1+128；t=a1<<8；x=t-16382；x<0则+65536；返回x | `retail_getters.rs::sub_42e310` + 同上测试 | (0,1)→49154;(127,1)→16130;(0,0)→48898;(255,0)→49154 | verified |
| `sub_41D8D0` | `(float)(a.rec24*b.rec24 + a.rec32*b.rec32)` 返回double | `retail_getters.rs::sub_41d8d0` + `dot_clear_set_and_window_helpers_match_decompiled_formulas` | (2,5,4,3)→23.0；(1.5,-2,4,3)→0.0 | verified |
| `sub_42E880` | 清 dword_5CF338/5CF334 | `retail_getters.rs::sub_42e880` + 同上测试 | 输入(9,8)→(0,0)；pairfinal当前也为0/0 | verified |
| `sub_438230` | dword_7C3D3C=result并返回result | `retail_getters.rs::sub_438230` + 同上测试 | 输入0x1234→返回0x1234且写回 | verified |
| `sub_439090` | *a1=dword_828FD8；返回 `a2+d828FD8-d828FD0 <= d828FD4`(signed) | `retail_getters.rs::sub_439090` + 同上测试 | pairfinal d8=0x053DDCA0,d0=0x053A1A10,d4=0x007FFF9C，diff246416；a2=0/d4-diff→true，+1→false | verified |
| `sub_401630` | field1644!=0或dword_7C4CF8==0→返回float field1764(提升double)；否则26.8218 | `retail_getters.rs::sub_401630` + `conditional_constants_and_scale_gate_match_decompiled_formulas` | 1.0f bits0x3F800000：门(1,0)/(0,0)→1.0；门(0,1)→26.8218 | verified |
| `sub_4180F0` | 同门：true→37.997551，false→17.881201 | `retail_getters.rs::sub_4180f0` + 同上测试 | (1,0)/(0,0)→37.997551；(0,1)→17.881201 | verified |
| `sub_43E270` | field4!=0→(a2*f32 0x3E8A60DD)转double；否则a2转double | `retail_getters.rs::sub_43e270` + 同上测试 | scale=0.2702702581882477；field4=0,a2=10→10.0；field4=1→f64::from(10f32*scale) | verified |
| `sub_44E330` | `(float)((double)(dword_853B5C % 32) * dbl_5933B5)` | `retail_getters.rs::sub_44e330` + `timer_modulo_distance_squared_and_table_getters_match_formulas` | pairfinal 559%32=15; dbl_5933B5=0.03125→0.46875；32→0；-1→-0.03125 | verified |
| `sub_44F0F0` | 返回a1 | `retail_getters.rs::sub_44f0f0` + 同上测试 | 0xAAAABBBB→同值 | verified |
| `sub_44F140` | 返回a3 | `retail_getters.rs::sub_44f140` + 同上测试 | 0x11112222→同值 | verified |
| `sub_44F170` | 返回a5 | `retail_getters.rs::sub_44f170` + 同上测试 | 0x33334444→同值 | verified |
| `sub_45E3A0` | `(a4-a6)^2+(a2-a5)^2+(a1-a3)^2` | `retail_getters.rs::sub_45e3a0` + 同上测试 | (1,2,3,4,5,6)→17；(1,2,1,3,2,3)→0 | verified |
| `sub_452080` | unsigned `count-1>=index`时table[index]否则0 | `retail_getters.rs::sub_452080` + 同上测试 | table[101,202,303]：idx0→101,idx2→303,idx3→0,count0 idx0→101 | verified |
| `sub_4520B0` | f32 field+164提升double | `retail_getters.rs::sub_4520b0` + 同上测试 | bits0x3F800000→1.0 | verified |
| `sub_453090` | 返回field+4 | `retail_getters.rs::sub_453090` + 同上测试 | 0x12345678→同值 | verified |
| `sub_4534E0` | 常量25000 | `retail_getters.rs::sub_4534e0` + 同上测试 | 返回25000 | verified |
| `sub_45EE30` | 常量返回0 | `retail_state_ops.rs::sub_45ee30` + `zero_returns_and_4528_mode_setters_match_decompiled_state` | 返回0 | verified |
| `sub_462810` | 常量返回0 | `retail_state_ops.rs::sub_462810` + `zero_returns_and_4528_mode_setters_match_decompiled_state` | 返回0 | verified |
| `sub_463B80` | 常量返回0 | `retail_state_ops.rs::sub_463b80` + `zero_returns_and_4528_mode_setters_match_decompiled_state` | 返回0 | verified |
| `sub_4652A0` | 常量返回0 | `retail_state_ops.rs::sub_4652a0` + `zero_returns_and_4528_mode_setters_match_decompiled_state` | 返回0 | verified |
| `sub_4652C0` | 常量返回0 | `retail_state_ops.rs::sub_4652c0` + `zero_returns_and_4528_mode_setters_match_decompiled_state` | 返回0 | verified |
| `sub_465C80` | 常量返回0 | `retail_state_ops.rs::sub_465c80` + `zero_returns_and_4528_mode_setters_match_decompiled_state` | 返回0 | verified |
| `sub_465CB0` | 常量返回0 | `retail_state_ops.rs::sub_465cb0` + `zero_returns_and_4528_mode_setters_match_decompiled_state` | 返回0 | verified |
| `sub_463500` | field+44=dword_5B2190；返回0 | `retail_state_ops.rs::sub_463500` + `object_installers_and_pointer_copy_match_pairfinal_values` | pairfinal dword_5B2190=0x69F564 → field=0x69F564,ret0 | verified |
| `sub_4641D0` | field+44=&unk_5B2490；返回0 | `retail_state_ops.rs::sub_4641d0` + 同上测试 | field=0x5B2490,ret0 | verified |
| `sub_464820` | field+44=&unk_5B25A8；返回0 | `retail_state_ops.rs::sub_464820` + 同上测试 | field=0x5B25A8,ret0 | verified |
| `sub_465180` | field+44=&unk_5B2708；返回0 | `retail_state_ops.rs::sub_465180` + 同上测试 | field=0x5B2708,ret0 | verified |
| `sub_465530` | field+44=dword_5B27B0；返回0 | `retail_state_ops.rs::sub_465530` + 同上测试 | pairfinal dword_5B27B0=0x69A244 → field=0x69A244,ret0 | verified |
| `sub_466700` | field+44=&unk_5B2974；返回0 | `retail_state_ops.rs::sub_466700` + 同上测试 | field=0x5B2974,ret0 | verified |
| `sub_45D680` | dword_6816D4=0 | `retail_state_ops.rs::sub_45d680` + 同上测试 | pairfinal dword_6816D4=8 → 清0 | verified |
| `sub_4667B0` | dword_68BFD4=dword_7C4B40；返回0 | `retail_state_ops.rs::sub_4667b0` + 同上测试 | pairfinal 7C4B40=0xA=10 → dst=10,ret0 | verified |
| `sub_466D30` | 常量返回0 | `retail_state_ops.rs::sub_466d30` + `zero_stubs_clears_increment_and_low_field_ops_match_decompiled_code` | 返回0 | verified |
| `sub_46F8C0` | 常量返回0 | `retail_state_ops.rs::sub_46f8c0` + `zero_stubs_clears_increment_and_low_field_ops_match_decompiled_code` | 返回0 | verified |
| `sub_46F900` | 常量返回0 | `retail_state_ops.rs::sub_46f900` + `zero_stubs_clears_increment_and_low_field_ops_match_decompiled_code` | 返回0 | verified |
| `sub_46FAA0` | 常量返回0 | `retail_state_ops.rs::sub_46faa0` + `zero_stubs_clears_increment_and_low_field_ops_match_decompiled_code` | 返回0 | verified |
| `sub_46FA60` | 空函数（body仅`;`） | `retail_state_ops.rs::sub_46fa60` + 同上测试 | 调用无副作用 | verified |
| `sub_46FA80` | 空函数（body仅`;`） | `retail_state_ops.rs::sub_46fa80` + 同上测试 | 调用无副作用 | verified |
| `sub_46CE60` | ++dword_686378（u32 wrap） | `retail_state_ops.rs::sub_46ce60` + 同上测试 | 0xFFFFFFFF→0 | verified |
| `sub_46CF00` | 清dword_687BC4/687BBC/687BC0 | `retail_state_ops.rs::clear_687bc4_bbc_bc0` + 同上测试 | (1,2,3)→(0,0,0) | verified |
| `sub_46CF20` | 清dword_687BC4/687BBC/687BC0（同序列） | `retail_state_ops.rs::clear_687bc4_bbc_bc0` + 同上测试 | (1,2,3)→(0,0,0) | verified |
| `sub_46F190` | a1==0或a1==1 | `retail_state_ops.rs::sub_46f190` + 同上测试 | 0/1→true；2/u32MAX→false | verified |
| `sub_46F780` | field120=a2，返回a2 | `retail_state_ops.rs::sub_46f780` + 同上测试 | 0x12345678→field写入并返回 | verified |
| `sub_46F910` | field116=0 | `retail_state_ops.rs::sub_46f910` + 同上测试 | 0x12345678→0 | verified |
| `sub_46F940` | byte field+8 |=1 | `retail_state_ops.rs::sub_46f940` + 同上测试 | 0x80→0x81 | verified |
| `sub_46FCF0` | 7C3D10=689DC4;7C3D18=689DC8;7C3D14=689DCC;返回3 | `retail_state_ops.rs::sub_46fcf0` + `globals_copy_installers_table_lookup_and_word_slots_match_decompile` | d=(11,22,33)→7c=(11,22,33),ret3 | verified |
| `sub_46FD50` | 689DC4=7C3D10;689DC8=7C3D18;689DCC=7C3D14;返回0 | `retail_state_ops.rs::sub_46fd50` + 同上测试 | (1,3,2)→d=(1,3,2),ret0 | verified |
| `sub_46FD30` | field44=&dword_5B2C4C；返回0 | `retail_state_ops.rs::sub_46fd30` + 同上测试 | field=0x6C9C9C,ret0 | verified |
| `sub_4702B0` | field44=&unk_5B2D2C；返回0 | `retail_state_ops.rs::sub_4702b0` + 同上测试 | field=0x68ECB4,ret0 | verified |
| `sub_476190` | field44=dword_5B3640；返回0 | `retail_state_ops.rs::sub_476190` + 同上测试 | pairfinal 5B3640=0x6904C4 → field=0x6904C4,ret0 | verified |
| `sub_473410` | signed 0<=a1<=49→table[a1]，否则-1 | `retail_state_ops.rs::sub_473410` + 同上测试 | table[10,20,30] idx2→30；-1/50→-1 | verified |
| `sub_473450` | *a1做同一表查询 | `retail_state_ops.rs::sub_473450` + 同上测试 | idx1→20 | verified |
| `sub_477830` | (char)a1!=1 或 slot&4!=0 | `retail_state_ops.rs::sub_477830` + 同上测试 | a1=2→true；a1=1,slot0→false；a1=1,slot4→true | verified |
| `sub_47F0B0` | word4742[a1]=1; word471A[a1]=a1+301;返回a1+301 | `retail_state_ops.rs::sub_47f0b0` + 同上测试 | a1=2→303，两槽=(1,303) | verified |
| `sub_47F150` | word476A[a1]=a2(i16); word4792[a1]=a3;返回a3 | `retail_state_ops.rs::sub_47f150` + 同上测试 | a2=-5→0xFFFB；a3=0x1234→word/返回0x1234 | verified |
| `sub_47FC10` | `(a1,a2)`严格在(a3,a4)..(a5,a6)矩形内(double比较) | `retail_state_ops.rs::sub_47fc10` + `rectangle_range_pack_and_flag_ops_match_decompiled_code` | (5,5)&(0,0,10,10)→true；边界0/11→false | verified |
| `sub_47FC70` | 32<=a1<=255 | `retail_state_ops.rs::sub_47fc70` + 同上测试 | 32/255→true；31/256→false | verified |
| `sub_480100` | table[a1]=(a2==0)并返回 | `retail_state_ops.rs::sub_480100` + 同上测试 | a2=0→table=1,ret1；a2=9→table=0,ret0 | verified |
| `sub_480130` | table[a1]==0 | `retail_state_ops.rs::sub_480130` + 同上测试 | table[2]=1→false；改0后→true | verified |
| `sub_4801B0` | 返回(u8)输入 | `retail_state_ops.rs::sub_4801b0` + 同上测试 | 0x34→0x34 | verified |
| `sub_480B70` | `(dword_726C9C<<24)|0xFFFFFF` | `retail_state_ops.rs::sub_480b70` + 同上测试 | byte0xAB→0xABFFFFFF | verified |
| `sub_480B90` | `(dword_726C9C<<24)|0x34F9D5` | `retail_state_ops.rs::sub_480b90` + 同上测试 | byte0xAB→0xAB34F9D5 | verified |
| `sub_483200` | dword_726EA8=255 | `retail_state_ops.rs::sub_483200` + 同上测试 | 1→255 | verified |
| `sub_484B70` | dword_726C9C[0]=255 | `retail_state_ops.rs::sub_484b70` + 同上测试 | table[1,2]→[255,2] | verified |
| `sub_487160` | dword_7274E0>=800 | `retail_state_ops.rs::sub_487160` + 同上测试 | 799→false；800→true | verified |
| `sub_4875A0` | byte8|=0x80；dword_7C3C10==1则清bit7；返回0 | `retail_state_ops.rs::sub_4875a0` + 同上测试 | d=0→flags0x80；d=1→0x00 | verified |
| `sub_4875D0` | dword_8287C0&1!=0则byte8|=1；返回0 | `retail_state_ops.rs::sub_4875d0` + 同上测试 | g=0→0；g=1→1 | verified |
| `sub_4875F0` | 同门则byte8|=0x80；返回0 | `retail_state_ops.rs::sub_4875f0` + 同上测试 | g=0→0；g=1→0x80 | verified |
| `sub_487630` | dword_8287C0&1==0则byte8|=1；返回0 | `retail_state_ops.rs::sub_487630` + 同上测试 | g=0→1；g=1→0 | verified |
| `sub_487650` | dword_8287C0&1==0则byte8|=0x80；返回0 | `retail_state_ops.rs::sub_487650` + 同上测试 | g=0→0x80；g=1→0 | verified |
| `sub_48E0F0` | 清bit0；selector∈{1,2,4}则置bit0；返回0 | `retail_state_ops.rs::sub_48e0f0` + 同上测试 | s=0/3→0；s=1/2/4→1 | verified |
| `sub_48F850` | byte8&=0x7E；返回0 | `retail_state_ops.rs::sub_48f850` + 同上测试 | 0xFF→0x7E | verified |
| `sub_48F870` | 清bit0；selector∈{1,2}则置1；返回0 | `retail_state_ops.rs::sub_48f870` + 同上测试 | s=0→0xFE；s=1/2→0xFF | verified |
| `sub_48F8A0` | byte8&=0x7E；selector∈{1,2}则|=0x81；返回0 | `retail_state_ops.rs::sub_48f8a0` + 同上测试 | s=0→0x7E；s=1/2→0xFF | verified |
| `sub_4902F0` | dword_729450=0 | `retail_state_ops.rs::sub_4902f0` + 同上测试 | 5→0 | verified |
| `sub_490310` | dword_729434=0 | `retail_state_ops.rs::sub_490310` + 同上测试 | 1→0 | verified |
| `sub_490320` | dword_729434==1 | `retail_state_ops.rs::sub_490320` + 同上测试 | 1→true；0→false | verified |
| `sub_487C70` | 返回field+136 | `retail_state_ops.rs::sub_487c70` + 同上测试 | 0x12345678→同值 | verified |
| `sub_488190` | field176=a2并返回a2 | `retail_state_ops.rs::sub_488190` + 同上测试 | 7→写入并返回7 | verified |
| `sub_489620` | 交换field180=a2返回旧值 | `retail_state_ops.rs::sub_489620` + 同上测试 | 旧7,新9→返回7且field=9 | verified |
| `sub_4900E0` | 常量返回0 | `retail_state_ops.rs::sub_4900e0` + `zero_and_empty_stubs_in_490_4a3_range_match_decompilation` | 返回0 | verified |
| `sub_4945B0` | 常量返回0 | `retail_state_ops.rs::sub_4945b0` + `zero_and_empty_stubs_in_490_4a3_range_match_decompilation` | 返回0 | verified |
| `sub_496060` | 常量返回0 | `retail_state_ops.rs::sub_496060` + `zero_and_empty_stubs_in_490_4a3_range_match_decompilation` | 返回0 | verified |
| `sub_4960C0` | 常量返回0 | `retail_state_ops.rs::sub_4960c0` + `zero_and_empty_stubs_in_490_4a3_range_match_decompilation` | 返回0 | verified |
| `sub_4964B0` | 常量返回0 | `retail_state_ops.rs::sub_4964b0` + `zero_and_empty_stubs_in_490_4a3_range_match_decompilation` | 返回0 | verified |
| `sub_4964D0` | 常量返回0 | `retail_state_ops.rs::sub_4964d0` + `zero_and_empty_stubs_in_490_4a3_range_match_decompilation` | 返回0 | verified |
| `sub_497240` | 常量返回0 | `retail_state_ops.rs::sub_497240` + `zero_and_empty_stubs_in_490_4a3_range_match_decompilation` | 返回0 | verified |
| `sub_497280` | 常量返回0 | `retail_state_ops.rs::sub_497280` + `zero_and_empty_stubs_in_490_4a3_range_match_decompilation` | 返回0 | verified |
| `sub_4A2650` | 常量返回0 | `retail_state_ops.rs::sub_4a2650` + `zero_and_empty_stubs_in_490_4a3_range_match_decompilation` | 返回0 | verified |
| `sub_4A28D0` | 常量返回0 | `retail_state_ops.rs::sub_4a28d0` + `zero_and_empty_stubs_in_490_4a3_range_match_decompilation` | 返回0 | verified |
| `sub_4A31C0` | 常量返回0 | `retail_state_ops.rs::sub_4a31c0` + `zero_and_empty_stubs_in_490_4a3_range_match_decompilation` | 返回0 | verified |
| `sub_4A31E0` | 常量返回0 | `retail_state_ops.rs::sub_4a31e0` + `zero_and_empty_stubs_in_490_4a3_range_match_decompilation` | 返回0 | verified |
| `sub_4A8000` | 常量返回-3 | `retail_state_ops.rs::sub_4a8000` + 同上测试 | 返回-3 | verified |
| `sub_494E30` | 空函数（body仅`;`） | `retail_state_ops.rs::sub_494e30` + 同上测试 | 调用无副作用 | verified |
| `sub_494E80` | 空函数（body仅`;`） | `retail_state_ops.rs::sub_494e80` + 同上测试 | 调用无副作用 | verified |
| `sub_497400` | 空函数（body仅`;`） | `retail_state_ops.rs::sub_497400` + 同上测试 | 调用无副作用 | verified |
| `sub_497420` | 空函数（body仅`;`） | `retail_state_ops.rs::sub_497420` + 同上测试 | 调用无副作用 | verified |
| `sub_4A19B0` | 空函数（body仅`;`） | `retail_state_ops.rs::sub_4a19b0` + 同上测试 | 调用无副作用 | verified |
| `sub_4A3080` | 空函数（body仅`;`） | `retail_state_ops.rs::sub_4a3080` + 同上测试 | 调用无副作用 | verified |
| `sub_4A61E0` | 空函数（body仅`;`） | `retail_state_ops.rs::sub_4a61e0` + 同上测试 | 调用无副作用 | verified |
| `sub_4A6260` | 空函数（body仅`;`） | `retail_state_ops.rs::sub_4a6260` + 同上测试 | 调用无副作用 | verified |
| `sub_4A75D0` | 空函数（body仅`;`） | `retail_state_ops.rs::sub_4a75d0` + 同上测试 | 调用无副作用 | verified |
| `sub_4A7B00` | 空函数（body仅`;`） | `retail_state_ops.rs::sub_4a7b00` + 同上测试 | 调用无副作用 | verified |
| `sub_4A8080` | 空函数（body仅`;`） | `retail_state_ops.rs::sub_4a8080` + 同上测试 | 调用无副作用 | verified |
| `sub_4A80A0` | 空函数（body仅`;`） | `retail_state_ops.rs::sub_4a80a0` + 同上测试 | 调用无副作用 | verified |
| `sub_496780` | field116=a2；返回1 | `retail_state_ops.rs::sub_496780` + 同上测试 | 0x1234→写入且返回1 | verified |
| `sub_497480` | dword_5B82F8=0xFFFFFFFF;dword_5B82F4=0xFFFFFFFF | `retail_state_ops.rs::sub_497480` + 同上测试 | (0,0)→(MAX,MAX) | verified |
| `sub_497C40` | 常量10 | `retail_state_ops.rs::sub_497c40` + 同上测试 | 返回10 | verified |
| `sub_49D4B0` | field44=&unk_5B8328；返回0 | `retail_state_ops.rs::sub_49d4b0` + 同上测试 | field=0x5B8328,ret0 | verified |
| `sub_49EA20` | dword_72B5D4=0 | `retail_state_ops.rs::sub_49ea20` + 同上测试 | 1→0 | verified |
| `sub_49EA30` | dword_72B5D4=1 | `retail_state_ops.rs::sub_49ea30` + 同上测试 | 0→1 | verified |
| `sub_4A06B0` | dword_7C3C18!=0则byte8|=1；返回0 | `retail_state_ops.rs::sub_4a06b0` + 同上测试 | g0→flags0；g1→flags1 | verified |
| `sub_4A1F30` | field44=&dword_5B876C；返回0 | `retail_state_ops.rs::sub_4a1f30` + 同上测试 | field=0x5B876C,ret0 | verified |
| `sub_4A2110` | ++dword_5B874C；返回9 | `retail_state_ops.rs::sub_4a2110` + 同上测试 | 0xFFFFFFFF→0且ret9 | verified |
| `sub_4A3330` | 72B82C=72B830=dword_72B980；返回0 | `retail_state_ops.rs::sub_4a3330` + 同上测试 | (0,0,0x1234)→(0x1234,0x1234),ret0 | verified |
| `sub_4A8960` | word(field+92)=0；返回原object | `retail_state_ops.rs::clear_word92` + 同上测试 | 0xFFFF→0 | verified |
| `sub_4A8980` | word(field+92)=0；返回原object | `retail_state_ops.rs::clear_word92` + 同上测试 | 0xFFFF→0 | verified |
| `sub_4A93D0` | word(field+92)=0；返回原object | `retail_state_ops.rs::clear_word92` + 同上测试 | 0xFFFF→0 | verified |
| `sub_4A93F0` | word(field+92)=0；返回原object | `retail_state_ops.rs::clear_word92` + 同上测试 | 0xFFFF→0 | verified |
| `sub_4A9960` | word(field+92)=0；返回原object | `retail_state_ops.rs::clear_word92` + 同上测试 | 0xFFFF→0 | verified |
| `sub_4A9980` | word(field+92)=0；返回原object | `retail_state_ops.rs::clear_word92` + 同上测试 | 0xFFFF→0 | verified |
| `sub_4A9F50` | word(field+92)=0；返回原object | `retail_state_ops.rs::clear_word92` + 同上测试 | 0xFFFF→0 | verified |
| `sub_4A9F70` | word(field+92)=0；返回原object | `retail_state_ops.rs::clear_word92` + 同上测试 | 0xFFFF→0 | verified |
| `sub_4A9FD0` | dword_7419E4=2 | `retail_state_ops.rs::sub_4a9fd0` + 同上测试 | sel99→2 | verified |
| `sub_4A9FE0` | dword_7419E4=1 | `retail_state_ops.rs::sub_4a9fe0` + 同上测试 | sel99→1 | verified |
| `sub_4A9FF0` | dword_7419E4=0 | `retail_state_ops.rs::sub_4a9ff0` + 同上测试 | sel99→0 | verified |
| `sub_4AA000` | dword_7419E4=3 | `retail_state_ops.rs::sub_4aa000` + 同上测试 | sel99→3 | verified |
| `sub_4AA010` | dword_7419E4==2 | `retail_state_ops.rs::sub_4aa010` + 同上测试 | ==2→true，其余false | verified |
| `sub_4AA030` | dword_7419E4==1 | `retail_state_ops.rs::sub_4aa030` + 同上测试 | ==1→true，其余false | verified |
| `sub_4AA070` | dword_7419E4==3 | `retail_state_ops.rs::sub_4aa070` + 同上测试 | ==3→true，其余false | verified |
| `sub_4B0E10` | signed byte field+11<0 | `retail_state_ops2.rs::sub_4b0e10` + `signed_byte_precedence_and_stub_batch_match_decompiled_code` | 0x80→true；0x7F→false | verified |
| `sub_4B25C0` | d741A40!=0→6；d741A4C!=0→5；否则-3 | `retail_state_ops2.rs::sub_4b25c0` + 同上测试 | (1,1)→6；(0,1)→5；(0,0)→-3 | verified |
| `sub_4B2650` | 空函数（body仅`;`） | `retail_state_ops2.rs::sub_4b2650` + 同上测试 | 调用无副作用 | verified |
| `sub_4B2670` | 空函数（body仅`;`） | `retail_state_ops2.rs::sub_4b2670` + 同上测试 | 调用无副作用 | verified |
| `sub_4B3000` | 空函数（body仅`;`） | `retail_state_ops2.rs::sub_4b3000` + 同上测试 | 调用无副作用 | verified |
| `sub_4B3020` | 空函数（body仅`;`） | `retail_state_ops2.rs::sub_4b3020` + 同上测试 | 调用无副作用 | verified |
| `sub_4B68E0` | 空函数（body仅`;`） | `retail_state_ops2.rs::sub_4b68e0` + 同上测试 | 调用无副作用 | verified |
| `sub_4B6CF0` | 空函数（body仅`;`） | `retail_state_ops2.rs::sub_4b6cf0` + 同上测试 | 调用无副作用 | verified |
| `sub_4BC640` | 空函数（body仅`;`） | `retail_state_ops2.rs::sub_4bc640` + 同上测试 | 调用无副作用 | verified |
| `sub_4BCB30` | 空函数（body仅`;`） | `retail_state_ops2.rs::sub_4bcb30` + 同上测试 | 调用无副作用 | verified |
| `sub_4BCB50` | 空函数（body仅`;`） | `retail_state_ops2.rs::sub_4bcb50` + 同上测试 | 调用无副作用 | verified |
| `sub_4BE200` | 空函数（body仅`;`） | `retail_state_ops2.rs::sub_4be200` + 同上测试 | 调用无副作用 | verified |
| `sub_4BE3A0` | 空函数（body仅`;`） | `retail_state_ops2.rs::sub_4be3a0` + 同上测试 | 调用无副作用 | verified |
| `sub_4BF2E0` | 空函数（body仅`;`） | `retail_state_ops2.rs::sub_4bf2e0` + 同上测试 | 调用无副作用 | verified |
| `sub_4BF400` | 空函数（body仅`;`） | `retail_state_ops2.rs::sub_4bf400` + 同上测试 | 调用无副作用 | verified |
| `sub_4C1970` | 空函数（body仅`;`） | `retail_state_ops2.rs::sub_4c1970` + 同上测试 | 调用无副作用 | verified |
| `sub_4C6760` | 空函数（body仅`;`） | `retail_state_ops2.rs::sub_4c6760` + 同上测试 | 调用无副作用 | verified |
| `sub_4CAFA0` | 空函数（body仅`;`） | `retail_state_ops2.rs::sub_4cafa0` + 同上测试 | 调用无副作用 | verified |
| `sub_4E5980` | 空函数（body仅`;`） | `retail_state_ops2.rs::sub_4e5980` + 同上测试 | 调用无副作用 | verified |
| `sub_4E5990` | 空函数（body仅`;`） | `retail_state_ops2.rs::sub_4e5990` + 同上测试 | 调用无副作用 | verified |
| `sub_4E5B90` | 空函数（body仅`;`） | `retail_state_ops2.rs::sub_4e5b90` + 同上测试 | 调用无副作用 | verified |
| `sub_4B6760` | 常量返回0 | `retail_state_ops2.rs::sub_4b6760` + 同上测试 | 返回0 | verified |
| `sub_4B7B20` | 常量返回0 | `retail_state_ops2.rs::sub_4b7b20` + 同上测试 | 返回0 | verified |
| `sub_4BEB00` | 常量返回0 | `retail_state_ops2.rs::sub_4beb00` + 同上测试 | 返回0 | verified |
| `sub_4BEB20` | 常量返回0 | `retail_state_ops2.rs::sub_4beb20` + 同上测试 | 返回0 | verified |
| `sub_4BFAA0` | 常量返回0 | `retail_state_ops2.rs::sub_4bfaa0` + 同上测试 | 返回0 | verified |
| `sub_4B68B0` | 常量返回1 | `retail_state_ops2.rs::sub_4b68b0` + 同上测试 | 返回1 | verified |
| `sub_4B3520` | 清 dword_741BB0/BBC/BAC/BA8 | `retail_state_ops2.rs::sub_4b3520` + `setter_field_getter_string_and_table_batch_match_decompiled_code` | (1,2,3,4)→(0,0,0,0) | verified |
| `sub_4BC840` | field136=a2并返回a2 | `retail_state_ops2.rs::sub_4bc840` + 同上测试 | 0x1234→写入并返回 | verified |
| `sub_4BCBE0` | byte91=a2;byte90=a3;返回a3 | `retail_state_ops2.rs::sub_4bcbe0` + 同上测试 | a2=1,a3=2→(b90,b91)=(2,1),ret2 | verified |
| `sub_4BFAC0` | 返回 dword_741CB0 | `retail_state_ops2.rs::sub_4bfac0` + 同上测试 | 0x12345678→同值 | verified |
| `sub_4BFC90` | off_5B9A48=result并返回 | `retail_state_ops2.rs::sub_4bfc90` + 同上测试 | 0xAA→写回并返回 | verified |
| `sub_4C1920` | 非null且strlen 1..=10 | `retail_state_ops2.rs::sub_4c1920` + 同上测试 | None/空/11字节→false；1/10字节→true | verified |
| `sub_4C2D50` | idx=a2+(a1<<8); ++table[idx]; 返回idx | `retail_state_ops2.rs::sub_4c2d50` + 同上测试 | (1,2)→0x102；两次调用后table[0x102]=2 | verified |
| `sub_4C61F0` | table[(a1+offset)%256] | `retail_state_ops2.rs::sub_4c61f0` + 同上测试 | tab[5]=0x77：(1,4)→0x77；(u32MAX,6)→0x77 | verified |
| `sub_4C65A0` | i<14400→base+18*i否则null | `retail_state_ops2.rs::sub_4c65a0` + 同上测试 | 0→1000；14399→260182；14400→None | verified |
| `sub_4C6830` | dword_7C3C00=0且返回0 | `retail_state_ops2.rs::sub_4c6830` + 同上测试 | 5→0 | verified |
| `sub_4C7040` | 返回 dword_7C3C10 | `retail_state_ops2.rs::sub_4c7040` + 同上测试 | 9→9 | verified |
| `sub_4CEF10` | 返回 &flt_7CB0BC[40*a1+4+8*a2] | `retail_state_ops2.rs::sub_4cef10` + 同上测试 | (2,3)→108 | verified |
| `sub_4CEF40` | 返回 &flt_7CB0BC[40*a1+8*a2] | `retail_state_ops2.rs::sub_4cef40` + 同上测试 | (2,3)→104 | verified |
| `sub_4D0080` | ret=(v+1)/3; v=(v+1)%3 | `retail_state_ops2.rs::sub_4d0080` + 同上测试 | v0=0..6逐值验证商/余 | verified |
| `sub_4D0010` | 门：7C4BEC!=1且7C4BE4==0则7C3D80=BOOL(==0) | `retail_state_ops3.rs::sub_4d0010` + `toggle_or_store_getters_and_equal_predicates_match_decompile` | (0,1,0)→0；(0,0,0)→1；(1,0,1)→1 | verified |
| `sub_4EC6F0` | global|=result并返回result | `retail_state_ops3.rs::sub_4ec6f0` + 同上测试 | 0x10|5=0x15，返回5 | verified |
| `sub_4ECFD0` | dword_823C8C=result并返回 | `retail_state_ops3.rs::sub_4ecfd0` + 同上测试 | 0xAA→写回并返回 | verified |
| `sub_4ED0C0` | dword_823C90=result并返回 | `retail_state_ops3.rs::sub_4ed0c0` + 同上测试 | 0xBB→写回并返回 | verified |
| `sub_4F2490` | 返回dword_8244D8 | `retail_state_ops3.rs::sub_4f2490` + 同上测试 | 0x12345678→同值 | verified |
| `sub_505320` | dword_828798==0 | `retail_state_ops3.rs::sub_505320` + 同上测试 | ==0→true，其余false | verified |
| `sub_505340` | dword_828798==1 | `retail_state_ops3.rs::sub_505340` + 同上测试 | ==1→true，其余false | verified |
| `sub_505360` | dword_828798==2 | `retail_state_ops3.rs::sub_505360` + 同上测试 | ==2→true，其余false | verified |
| `sub_505380` | dword_828798==4 | `retail_state_ops3.rs::sub_505380` + 同上测试 | ==4→true，其余false | verified |
| `sub_5053A0` | dword_828798==5 | `retail_state_ops3.rs::sub_5053a0` + 同上测试 | ==5→true，其余false | verified |
| `sub_5053C0` | dword_828798==6 | `retail_state_ops3.rs::sub_5053c0` + 同上测试 | ==6→true，其余false | verified |
| `sub_5053E0` | dword_828798==7 | `retail_state_ops3.rs::sub_5053e0` + 同上测试 | ==7→true，其余false | verified |
| `sub_505460` | 常量返回0 | `retail_state_ops3.rs::sub_505460` + 同上测试 | 返回0 | verified |
| `sub_506380` | 常量返回0 | `retail_state_ops3.rs::sub_506380` + 同上测试 | 返回0 | verified |
| `sub_506450` | 常量返回0 | `retail_state_ops3.rs::sub_506450` + 同上测试 | 返回0 | verified |
| `sub_513AE0` | 常量返回0 | `retail_state_ops3.rs::sub_513ae0` + 同上测试 | 返回0 | verified |
| `sub_513AF0` | 常量返回0 | `retail_state_ops3.rs::sub_513af0` + 同上测试 | 返回0 | verified |
| `sub_516330` | 常量返回0 | `retail_state_ops3.rs::sub_516330` + 同上测试 | 返回0 | verified |
| `sub_52EC10` | 常量返回0 | `retail_state_ops3.rs::sub_52ec10` + 同上测试 | 返回0 | verified |
| `sub_5057A0` | dword_5BE950/954/94C=0xFFFFFFFF | `retail_state_ops3.rs::sub_5057a0` + `clears_copies_threshold_and_offsets_match_decompile` | (1,2,3)→三个MAX | verified |
| `sub_505FA0` | 返回dword_8288B0 | `retail_state_ops3.rs::sub_505fa0` + 同上测试 | 9→9 | verified |
| `sub_5060A0` | dword_8288B8==0 | `retail_state_ops3.rs::sub_5060a0` + 同上测试 | 0→true；1→false | verified |
| `sub_508B80` | 828F58=853B5C并返回 | `retail_state_ops3.rs::sub_508b80` + 同上测试 | 0x1234→写回并返回 | verified |
| `sub_510A00` | 828FD8=828FD0并返回 | `retail_state_ops3.rs::sub_510a00` + 同上测试 | 0x99→写回并返回 | verified |
| `sub_510B00` | 清828FE4/828FE0 | `retail_state_ops3.rs::sub_510b00` + 同上测试 | (1,2)→(0,0) | verified |
| `sub_511730` | 8290A0>=2且7C4BEC>=2则7C4BEC=0；8290A0=0 | `retail_state_ops3.rs::sub_511730` + 同上测试 | (2,2)→(0,0)；(1,2)→(1,0) | verified |
| `sub_5121A0` | 常量返回1 | `retail_state_ops3.rs::sub_5121a0` + 同上测试 | 返回1 | verified |
| `sub_512980` | result>table[a2]则写table；返回result | `retail_state_ops3.rs::sub_512980` + 同上测试 | table[1]=5：4→不写，9→写9 | verified |
| `sub_514BF0` | *a1==*(a2+56) | `retail_state_ops3.rs::sub_514bf0` + 同上测试 | 5/5→true；5/6→false | verified |
| `sub_515DE0` | strcmp(a1,a2)==0 | `retail_state_ops3.rs::sub_515de0` + 同上测试 | "abc"/"abc"→true；"abc"/"abd"→false | verified |
| `sub_515E10` | *a1==*(a2+36) | `retail_state_ops3.rs::sub_515e10` + 同上测试 | 7/7→true；7/8→false | verified |
| `sub_5191E0` | (a2+853B5C/2)%(32/a1)!=0 | `retail_state_ops3.rs::sub_5191e0` + 同上测试 | (1,0,0)→false；(1,1,0)→true；(4,7,0)→true；(4,8,0)→false；(2,0,62)→true | verified |
| `sub_5251B0` | dword_87EE80=0 | `retail_state_ops3.rs::sub_5251b0` + 同上测试 | 7→0 | verified |
| `sub_52A990` | dword_8981C4[58*a1]==0 | `retail_state_ops3.rs::sub_52a990` + 同上测试 | 0→true；1→false | verified |
| `sub_52B0A0` | 返回field+676 | `retail_state_ops3.rs::sub_52b0a0` + 同上测试 | 11→11 | verified |
| `sub_52B0C0` | 返回dword_898B14 | `retail_state_ops3.rs::sub_52b0c0` + 同上测试 | 12→12 | verified |
| `sub_52D420` | 12*a2+296*a1+368+16*a3 | `retail_state_ops3.rs::sub_52d420` + 同上测试 | (1,2,3)→724 | verified |
| `sub_52EC20` | 空函数（body仅`;`） | `retail_state_ops3.rs::sub_52ec20` + 同上测试 | 调用无副作用 | verified |
| `sub_52F9A0` | 898B30=898B34并返回 | `retail_state_ops3.rs::sub_52f9a0` + 同上测试 | 0x77→写回并返回 | verified |
| `sub_534570` | dword_8ADA88!=0则清0 | `retail_state_ops3.rs::sub_534570` + 同上测试 | 5→0 | verified |
| `sub_53B000` | result<=2则*cell=result；返回result | `retail_state_ops3.rs::sub_53b000` + 同上测试 | cell9：2→cell2，3→不变且返回3 | verified |
| `sub_53BE20` | *a1==*(a2+4) | `retail_state_ops3.rs::sub_53be20` + 同上测试 | 4/4→true；4/5→false | verified |
| `sub_53CA50` | copy 104B from a1 to a2+4；返回104 | `retail_state_ops3.rs::sub_53ca50` + 同上测试 | 104字节0x5A全量复制，返回104 | verified |
| `nullsub_1` | 空函数（body仅`;`） | `retail_state_ops4.rs::nullsub_1` + `stubs_constant_returns_and_predicates_match_decompile` | 调用无副作用 | verified |
| `nullsub_2` | 空函数（body仅`;`） | `retail_state_ops4.rs::nullsub_2` + `stubs_constant_returns_and_predicates_match_decompile` | 调用无副作用 | verified |
| `nullsub_12` | 空函数（body仅`;`） | `retail_state_ops4.rs::nullsub_12` + `stubs_constant_returns_and_predicates_match_decompile` | 调用无副作用 | verified |
| `nullsub_13` | 空函数（body仅`;`） | `retail_state_ops4.rs::nullsub_13` + `stubs_constant_returns_and_predicates_match_decompile` | 调用无副作用 | verified |
| `nullsub_14` | 空函数（body仅`;`） | `retail_state_ops4.rs::nullsub_14` + `stubs_constant_returns_and_predicates_match_decompile` | 调用无副作用 | verified |
| `sub_53DE20` | 空函数（body仅`;`） | `retail_state_ops4.rs::sub_53de20` + 同上测试 | 调用无副作用 | verified |
| `sub_53DE40` | 空函数（body仅`;`） | `retail_state_ops4.rs::sub_53de40` + 同上测试 | 调用无副作用 | verified |
| `sub_541900` | 空函数（body仅`;`） | `retail_state_ops4.rs::sub_541900` + 同上测试 | 调用无副作用 | verified |
| `sub_541D10` | 空函数（body仅`;`） | `retail_state_ops4.rs::sub_541d10` + 同上测试 | 调用无副作用 | verified |
| `sub_5450C7` | 空函数（body仅`;`） | `retail_state_ops4.rs::sub_5450c7` + 同上测试 | 调用无副作用 | verified |
| `sub_5450A6` | 常量返回1 | `retail_state_ops4.rs::sub_5450a6` + 同上测试 | 返回1 | verified |
| `sub_5490E0` | 常量返回0 | `retail_state_ops4.rs::sub_5490e0` + 同上测试 | 返回0 | verified |
| `sub_54AB60` | 常量返回0 | `retail_state_ops4.rs::sub_54ab60` + 同上测试 | 返回0 | verified |
| `sub_54DCD4` | 常量返回0 | `retail_state_ops4.rs::sub_54dcd4` + 同上测试 | 返回0 | verified |
| `sub_54E210` | 常量返回0 | `retail_state_ops4.rs::sub_54e210` + 同上测试 | 返回0 | verified |
| `sub_54E880` | 常量返回1112363332 | `retail_state_ops4.rs::sub_54e880` + 同上测试 | 返回1112363332 | verified |
| `sub_553C30` | 常量返回0 | `retail_state_ops4.rs::sub_553c30` + 同上测试 | 返回0 | verified |
| `sub_557310` | 常量返回0 | `retail_state_ops4.rs::sub_557310` + 同上测试 | 返回0 | verified |
| `sub_5590E0` | 常量返回0 | `retail_state_ops4.rs::sub_5590e0` + 同上测试 | 返回0 | verified |
| `sub_5592F0` | 常量返回0 | `retail_state_ops4.rs::sub_5592f0` + 同上测试 | 返回0 | verified |
| `sub_548950` | ++dword_5C3A8C | `retail_state_ops4.rs::sub_548950` + `field_gates_copies_masks_and_byte_helpers_match_decompile` | 0→1 | verified |
| `sub_5490E4` | HIWORD(dword_9E6D70)=a1；返回0 | `retail_state_ops4.rs::sub_5490e4` + 同上测试 | g=0xFFFFFFFE,a1=0x1234→0x1234FFFE | verified |
| `sub_5495FF` | !a1 | `retail_state_ops4.rs::sub_5495ff` + 同上测试 | 0→true；1→false | verified |
| `sub_5499B0` | LOBYTE(dword_9EF372)=a1；返回0 | `retail_state_ops4.rs::sub_5499b0` + 同上测试 | g=0x12345678,a1=0xAB→0x123456AB | verified |
| `sub_54C344` | 返回field+8 | `retail_state_ops4.rs::sub_54c344` + 同上测试 | 0x12345678→同值 | verified |
| `sub_54DAB0` | *a1-*a2 signed | `retail_state_ops4.rs::sub_54dab0` + 同上测试 | 5-7→-2；7-5→2 | verified |
| `sub_54DCB0` | dword_5C4348=result并返回 | `retail_state_ops4.rs::sub_54dcb0` + 同上测试 | 0xAA→写回并返回 | verified |
| `sub_552000` | off_5C4454=result并返回 | `retail_state_ops4.rs::sub_552000` + 同上测试 | 0xBB→写回并返回 | verified |
| `sub_552130` | 返回dword_9E6D54 | `retail_state_ops4.rs::sub_552130` + 同上测试 | 0x55→0x55 | verified |
| `sub_552980` | field80=a3;field76=a2 | `retail_state_ops4.rs::sub_552980` + 同上测试 | a2=7,a3=9→(76,80)=(7,9) | verified |
| `sub_553930` | 5C4468=1;5C446C=0 | `retail_state_ops4.rs::sub_553930` + 同上测试 | (0,9)→(1,0) | verified |
| `sub_553950` | 5C4468=0 | `retail_state_ops4.rs::sub_553950` + 同上测试 | 1→0 | verified |
| `sub_553A70` | 返回dword_5C70C4 | `retail_state_ops4.rs::sub_553a70` + 同上测试 | 0x66→同值 | verified |
| `sub_553AA0` | 返回dword_5C70B8 | `retail_state_ops4.rs::sub_553aa0` + 同上测试 | 0x77→同值 | verified |
| `sub_553A80` | 5C70A8=a2;5C70A4=result;返回result | `retail_state_ops4.rs::sub_553a80` + 同上测试 | (3,4)→(a4,a8)=(3,4),ret3 | verified |
| `sub_555140` | dword_5C451C=a1；返回1 | `retail_state_ops4.rs::sub_555140` + 同上测试 | 0x55→写入,ret1 | verified |
| `sub_557C00` | 返回field+56 | `retail_state_ops4.rs::sub_557c00` + 同上测试 | 0x88→同值 | verified |
| `sub_557C50` | byte+60=0；返回1 | `retail_state_ops4.rs::sub_557c50` + 同上测试 | 0xFF→0,ret1 | verified |
| `sub_557D50` | memcmp(a1+4,a2+4,8)==0 | `retail_state_ops4.rs::sub_557d50` + 同上测试 | 8字节相同→true；改末字节→false | verified |
| `sub_559570` | 返回*(u32*)a1 | `retail_state_ops4.rs::sub_559570` + 同上测试 | 0x99→同值 | verified |
| `sub_5596D0` | memcmp(a1,a2,16)==0 | `retail_state_ops4.rs::sub_5596d0` + 同上测试 | 16字节相同→true；改末字节→false | verified |
| `sub_559740` | field68=a2；返回1 | `retail_state_ops4.rs::sub_559740` + 同上测试 | 0x1234→写入,ret1 | verified |
| `sub_55A4F4` | byte_9E6CB4 |= 2 | `retail_state_ops4.rs::sub_55a4f4` + 同上测试 | 0→2 | verified |
| `sub_55AF80` | ++dword_5C596C | `retail_state_ops4.rs::sub_55af80` + 同上测试 | 0xFFFFFFFF→0 | verified |
| `sub_55AF90` | dword_9EDA8C!=0或dword_5C5970!=0 | `retail_state_ops4.rs::sub_55af90` + 同上测试 | (1,0)/(0,1)→true；(0,0)→false | verified |
| `sub_55AFB0` | 返回(u8)byte_9EDAB3 | `retail_state_ops4.rs::sub_55afb0` + 同上测试 | 0x34→0x34 | verified |
| `nullsub_3` | 空函数（body仅`;`） | `retail_state_ops5.rs::nullsub_3` + `stubs_constant_returns_and_getter_batch_match_decompile` | 调用无副作用 | verified |
| `nullsub_4` | 空函数（body仅`;`） | `retail_state_ops5.rs::nullsub_4` + `stubs_constant_returns_and_getter_batch_match_decompile` | 调用无副作用 | verified |
| `nullsub_5` | 空函数（body仅`;`） | `retail_state_ops5.rs::nullsub_5` + `stubs_constant_returns_and_getter_batch_match_decompile` | 调用无副作用 | verified |
| `nullsub_6` | 空函数（body仅`;`） | `retail_state_ops5.rs::nullsub_6` + `stubs_constant_returns_and_getter_batch_match_decompile` | 调用无副作用 | verified |
| `nullsub_7` | 空函数（body仅`;`） | `retail_state_ops5.rs::nullsub_7` + `stubs_constant_returns_and_getter_batch_match_decompile` | 调用无副作用 | verified |
| `nullsub_8` | 空函数（body仅`;`） | `retail_state_ops5.rs::nullsub_8` + `stubs_constant_returns_and_getter_batch_match_decompile` | 调用无副作用 | verified |
| `nullsub_9` | 空函数（body仅`;`） | `retail_state_ops5.rs::nullsub_9` + `stubs_constant_returns_and_getter_batch_match_decompile` | 调用无副作用 | verified |
| `nullsub_10` | 空函数（body仅`;`） | `retail_state_ops5.rs::nullsub_10` + `stubs_constant_returns_and_getter_batch_match_decompile` | 调用无副作用 | verified |
| `nullsub_15` | 空函数（body仅`;`） | `retail_state_ops5.rs::nullsub_15` + `stubs_constant_returns_and_getter_batch_match_decompile` | 调用无副作用 | verified |
| `nullsub_17` | 空函数（body仅`;`） | `retail_state_ops5.rs::nullsub_17` + `stubs_constant_returns_and_getter_batch_match_decompile` | 调用无副作用 | verified |
| `sub_5611A0` | 常量返回0 | `retail_state_ops5.rs::sub_5611a0` + 同上测试 | 返回0 | verified |
| `sub_561FDC` | 常量返回0 | `retail_state_ops5.rs::sub_561fdc` + 同上测试 | 返回0 | verified |
| `sub_564700` | 常量返回0 | `retail_state_ops5.rs::sub_564700` + 同上测试 | 返回0 | verified |
| `sub_568570` | 常量返回0 | `retail_state_ops5.rs::sub_568570` + 同上测试 | 返回0 | verified |
| `sub_570780` | 常量返回0 | `retail_state_ops5.rs::sub_570780` + 同上测试 | 返回0 | verified |
| `sub_57C5F0` | 常量返回0 | `retail_state_ops5.rs::sub_57c5f0` + 同上测试 | 返回0 | verified |
| `sub_589904` | 常量返回0 | `retail_state_ops5.rs::sub_589904` + 同上测试 | 返回0 | verified |
| `sub_5646F0` | 常量返回1000 | `retail_state_ops5.rs::sub_5646f0` + 同上测试 | 返回1000 | verified |
| `sub_573D40` | 常量返回8 | `retail_state_ops5.rs::sub_573d40` + 同上测试 | 返回8 | verified |
| `sub_55AFF0` | getter原样返回传入值 | `retail_state_ops5.rs::sub_55aff0` + 同上测试 | 传入值原样返回 | verified |
| `sub_564680` | getter原样返回传入值 | `retail_state_ops5.rs::sub_564680` + 同上测试 | 传入值原样返回 | verified |
| `sub_573D30` | getter原样返回传入值 | `retail_state_ops5.rs::sub_573d30` + 同上测试 | 传入值原样返回 | verified |
| `sub_5771C0` | getter原样返回传入值 | `retail_state_ops5.rs::sub_5771c0` + 同上测试 | 传入值原样返回 | verified |
| `sub_5831D0` | getter原样返回传入值 | `retail_state_ops5.rs::sub_5831d0` + 同上测试 | 传入值原样返回 | verified |
| `sub_583C80` | getter原样返回传入值 | `retail_state_ops5.rs::sub_583c80` + 同上测试 | 传入值原样返回 | verified |
| `sub_5847F0` | getter原样返回传入值 | `retail_state_ops5.rs::sub_5847f0` + 同上测试 | 传入值原样返回 | verified |
| `sub_5852D0` | getter原样返回传入值 | `retail_state_ops5.rs::sub_5852d0` + 同上测试 | 传入值原样返回 | verified |
| `sub_585E90` | getter原样返回传入值 | `retail_state_ops5.rs::sub_585e90` + 同上测试 | 传入值原样返回 | verified |
| `sub_586450` | getter原样返回传入值 | `retail_state_ops5.rs::sub_586450` + 同上测试 | 传入值原样返回 | verified |
| `sub_587650` | getter原样返回传入值 | `retail_state_ops5.rs::sub_587650` + 同上测试 | 传入值原样返回 | verified |
| `sub_587A50` | getter原样返回传入值 | `retail_state_ops5.rs::sub_587a50` + 同上测试 | 传入值原样返回 | verified |
| `sub_55B170` | a1&4 | `retail_state_ops5.rs::sub_55b170` + `masks_arithmetic_tables_and_counters_match_decompile` | 0xF→4；0x2→0 | verified |
| `sub_55C9E0` | ++dword_9EDAE0 | `retail_state_ops5.rs::sub_55c9e0` + 同上测试 | 0xFFFFFFFF→0 | verified |
| `sub_55C9F0` | --dword_9EDAE0 | `retail_state_ops5.rs::sub_55c9f0` + 同上测试 | 0→0xFFFFFFFF | verified |
| `sub_55CEC0` | ((field4>>5)&0xFFFFFF)\|((u8)byte17<<24) | `retail_state_ops5.rs::sub_55cec0` + 同上测试 | field4=0x12345678,byte17=0xAB→0xAB91A2B3 | verified |
| `sub_55CEE0` | a2==field4 | `retail_state_ops5.rs::sub_55cee0` + 同上测试 | 5/5→true；5/6→false | verified |
| `sub_564580` | dword_9F0348=result并返回 | `retail_state_ops5.rs::sub_564580` + 同上测试 | 0xCC→写回并返回 | verified |
| `sub_565DBF` | a1==2 | `retail_state_ops5.rs::sub_565dbf` + 同上测试 | 2→true；1→false | verified |
| `sub_565DF0` | 12*a1+52 | `retail_state_ops5.rs::sub_565df0` + 同上测试 | 0→52；3→88 | verified |
| `sub_56CA30` | value&2 | `retail_state_ops5.rs::sub_56ca30` + 同上测试 | 0xFFFFFFFF→2 | verified |
| `sub_56CA40` | value&4 | `retail_state_ops5.rs::sub_56ca40` + 同上测试 | 0xFFFFFFFF→4 | verified |
| `sub_570370` | field36=a2；返回1 | `retail_state_ops5.rs::sub_570370` + 同上测试 | 0x1234→写入,ret1 | verified |
| `sub_5759B0` | a1<16且table[a1]!=0 | `retail_state_ops5.rs::sub_5759b0` + 同上测试 | idx0 val1→true；idx1 val0→false；16→false | verified |
| `sub_57B6C0` | field4=a2；返回0 | `retail_state_ops5.rs::sub_57b6c0` + 同上测试 | 7→写入,ret0 | verified |
| `sub_57B810` | field4=a2；返回0 | `retail_state_ops5.rs::sub_57b810` + 同上测试 | 8→写入,ret0 | verified |
| `sub_56C9D0` | 32..=127→table[result]否则result | `retail_state_ops5.rs::sub_56c9d0` + 同上测试 | table[i]=i+1000：32→1032,127→1127,31→31,128→128 | verified |
| `nullsub_11` | 空函数（body仅`;`） | `retail_state_ops6.rs::nullsub_11` + `last_empty_stubs_and_postinc_getter_match_decompile` | 调用无副作用 | verified |
| `sub_5684F1` | 空函数（body仅`;`） | `retail_state_ops6.rs::sub_5684f1` + 同上测试 | 调用无副作用 | verified |
| `sub_57B67B` | 空函数（body仅`;`） | `retail_state_ops6.rs::sub_57b67b` + 同上测试 | 调用无副作用 | verified |
| `sub_56E170` | 返回 *(u32*)a1 | `retail_state_ops6.rs::sub_56e170` + 同上测试 | 0x12345678→同值 | verified |
| `sub_56C9B0` | 返回 *a1旧字节并后自增 | `retail_state_ops6.rs::sub_56c9b0` + 同上测试 | b=0xFF→返回0xFF,b=0；再→返回0,b=1 | verified |
| `sub_568FF0` | memcpy 56B dword_5C4470 +56B unk_5C44A8 到result；返回result | `retail_state_ops6.rs::sub_568ff0` + `two_block_copy_and_write_a4_wrappers_match_decompile` | 112字节0x5A全量复制 | verified |
| `sub_57A300` | *a4=a3；返回a3 | `retail_state_ops6.rs::write_a4_return_a3` + 同上测试 | 6个值0x1000..0x1005均写入且返回同值 | verified |
| `sub_57A6A4` | *a4=a3；返回a3 | `retail_state_ops6.rs::write_a4_return_a3` + 同上测试 | 6个值0x1000..0x1005均写入且返回同值 | verified |
| `sub_57AA58` | *a4=a3；返回a3 | `retail_state_ops6.rs::write_a4_return_a3` + 同上测试 | 6个值0x1000..0x1005均写入且返回同值 | verified |
| `sub_57AE30` | *a4=a3；返回a3 | `retail_state_ops6.rs::write_a4_return_a3` + 同上测试 | 6个值0x1000..0x1005均写入且返回同值 | verified |
| `sub_57BAD4` | *a4=a3；返回a3 | `retail_state_ops6.rs::write_a4_return_a3` + 同上测试 | 6个值0x1000..0x1005均写入且返回同值 | verified |
| `sub_57BED0` | *a4=a3；返回a3 | `retail_state_ops6.rs::write_a4_return_a3` + 同上测试 | 6个值0x1000..0x1005均写入且返回同值 | verified |
| `sub_401770` | 解引用二级指针值==2 | `retail_state_ops7.rs::sub_401770` + `predicates_flags_and_clamp_batch_match_decompile` | 2→true；1→false | verified |
| `sub_407B80` | *(byte*)(result+1)=0 | `retail_state_ops7.rs::sub_407b80` + 同上测试 | 9→0 | verified |
| `sub_4092A0` | 一次性flag：0→置1返回1；非0→0 | `retail_state_ops7.rs::try_once` + 同上测试 | 0→(1,flag1)；再→(0,flag1) | verified |
| `sub_409550` | 一次性flag：0→置1返回1；非0→0 | `retail_state_ops7.rs::try_once` + 同上测试 | 同上 | verified |
| `sub_41CC80` | clamp(a1+1,0..15)→1<<(15-v) | `retail_state_ops7.rs::sub_41cc80` + 同上测试 | a1=0→1<<14；-10→1<<15；20→1 | verified |
| `sub_41E990` | 首个i<256且stride6槽值为0，否则-1 | `retail_state_ops7.rs::sub_41e990` + 同上测试 | slot5置0→返回5；全1→-1 | verified |
| `sub_42E8A0` | 返回dword_5CF348[a1] | `retail_state_ops7.rs::sub_42e8a0` + 同上测试 | [10,20,30] idx1→20 | verified |
| `sub_4420D0` | dword_661A08=1；返回5 | `retail_state_ops7.rs::sub_4420d0` + 同上测试 | 写入1且返回5 | verified |
| `sub_442100` | dword_661A08=2；返回5 | `retail_state_ops7.rs::sub_442100` + 同上测试 | 写入2且返回5 | verified |
| `sub_4441F0` | dword_661A08=0；返回0 | `retail_state_ops7.rs::sub_4441f0` + 同上测试 | 写入0且返回0 | verified |
| `sub_442760` | d8287D4!=0→d7C3D30；否则返回0 | `retail_state_ops7.rs::sub_442760` + 同上测试 | (0,9)→0；(1,9)→9 | verified |
| `sub_442E10` | 三全局=dword_7C4D04-5；返回0 | `retail_state_ops7.rs::sub_442e10` + 同上测试 | val10→(5,5,5),ret0 | verified |
| `sub_44E070` | f32 a5*a47+a6*a48+a7*a49 | `retail_state_ops7.rs::sub_44e070` + `masks_copies_table_indices_and_state_words_match_decompile` | (1,2,3,4,5,6)→44.0 | verified |
| `sub_44EFA0` | 默认5B05A0=1036831949；byte8&(byte6&bytef2)!=0→981668463；返回byte8 | `retail_state_ops7.rs::sub_44efa0` + 同上测试 | (0,FF,FF)→0,1036831949；(1,1,1)→1,981668463 | verified |
| `sub_452880` | 67617x八全局复位：首0、中间6个-1、末0 | `retail_state_ops7.rs::sub_452880` + 同上测试 | 输出[0,MAX×6,0] | verified |
| `sub_452F80` | compare ints→0/1/-1 | `retail_state_ops7.rs::sub_452f80` + 同上测试 | 1/1→0；1/2→1；2/1→-1 | verified |
| `sub_45F2B0` | word681714在0/1间toggle；dword681718=1；返回旧值是否0 | `retail_state_ops7.rs::sub_45f2b0` + 同上测试 | word0→true,word1；再→false,word0 | verified |
| `sub_4636E0` | a1!=0→*a2=1,d88=0,返回3；a1=0→返回0 | `retail_state_ops7.rs::sub_4636e0` + 同上测试 | 0→ret0；1→out1,d88=0,ret3 | verified |
| `sub_463720` | a1!=0→*a2=1,d88=4；返回0 | `retail_state_ops7.rs::sub_463720` + 同上测试 | 0→不变,ret0；1→(1,4),ret0 | verified |
| `sub_464410` | 把表值写入72B830和68BFD4；返回0 | `retail_state_ops7.rs::sub_464410` + 同上测试 | 7→(7,7),ret0 | verified |
| `sub_465CF0` | a1[19]=50,a1[20]=0,a1[21]=1,a1[22]=1；返回0 | `retail_state_ops7.rs::sub_465cf0` + 同上测试 | 四字段=(50,0,1,1) | verified |
| `sub_466AB0` | ((a1<<12)>>20)==table_value→255否则0 | `retail_state_ops7.rs::sub_466ab0` + 同上测试 | a1=0xAB/table0→255；table1→0 | verified |
| `sub_466DF0` | 返回常量指针&unk_686168 | `retail_state_ops7.rs::sub_466df0` + 同上测试 | 0x686168 | verified |
| `sub_466E00` | 返回常量指针&unk_686068 | `retail_state_ops7.rs::sub_466e00` + 同上测试 | 0x686068 | verified |
| `sub_469030` | base+256*a1 | `retail_state_ops7.rs::sub_469030` + 同上测试 | base1000,a1=2→1512 | verified |
| `sub_469130` | 八个5B2B*全局=-1 | `retail_state_ops7.rs::sub_469130` + 同上测试 | 八项全0xFFFFFFFF | verified |
| `sub_46F5A0` | a1|=1→5B2C48；a2|=1→5B2C44并返回 | `retail_state_ops7.rs::sub_46f5a0` + 同上测试 | (2,4)→(3,5),ret5 | verified |
| `sub_46FDB0` | 常量返回0 | `retail_state_ops7.rs::sub_46fdb0` + 同上测试 | 返回0 | verified |
| `sub_46FFE0` | 常量返回0 | `retail_state_ops7.rs::sub_46ffe0` + 同上测试 | 返回0 | verified |
| `sub_470000` | 常量返回0 | `retail_state_ops7.rs::sub_470000` + 同上测试 | 返回0 | verified |
| `sub_4715B0` | 常量返回0 | `retail_state_ops7.rs::sub_4715b0` + 同上测试 | 返回0 | verified |
| `sub_451B30` | (float)(table_value * dbl 0.01)提升double | `retail_state_ops8.rs::sub_451b30` + `nine_curve_scale_wrappers_match_001_constant` | v=0/1/-3.5/123.456→f32(f64(v)*0.01) | verified |
| `sub_451B70` | (float)(table_value * dbl 0.01)提升double | `retail_state_ops8.rs::sub_451b70` + `nine_curve_scale_wrappers_match_001_constant` | v=0/1/-3.5/123.456→f32(f64(v)*0.01) | verified |
| `sub_451BB0` | (float)(table_value * dbl 0.01)提升double | `retail_state_ops8.rs::sub_451bb0` + `nine_curve_scale_wrappers_match_001_constant` | v=0/1/-3.5/123.456→f32(f64(v)*0.01) | verified |
| `sub_451BF0` | (float)(table_value * dbl 0.01)提升double | `retail_state_ops8.rs::sub_451bf0` + `nine_curve_scale_wrappers_match_001_constant` | v=0/1/-3.5/123.456→f32(f64(v)*0.01) | verified |
| `sub_451C30` | (float)(table_value * dbl 0.01)提升double | `retail_state_ops8.rs::sub_451c30` + `nine_curve_scale_wrappers_match_001_constant` | v=0/1/-3.5/123.456→f32(f64(v)*0.01) | verified |
| `sub_451C70` | (float)(table_value * dbl 0.01)提升double | `retail_state_ops8.rs::sub_451c70` + `nine_curve_scale_wrappers_match_001_constant` | v=0/1/-3.5/123.456→f32(f64(v)*0.01) | verified |
| `sub_451CB0` | (float)(table_value * dbl 0.01)提升double | `retail_state_ops8.rs::sub_451cb0` + `nine_curve_scale_wrappers_match_001_constant` | v=0/1/-3.5/123.456→f32(f64(v)*0.01) | verified |
| `sub_451CF0` | (float)(table_value * dbl 0.01)提升double | `retail_state_ops8.rs::sub_451cf0` + `nine_curve_scale_wrappers_match_001_constant` | v=0/1/-3.5/123.456→f32(f64(v)*0.01) | verified |
| `sub_451D30` | (float)(table_value * dbl 0.01)提升double | `retail_state_ops8.rs::sub_451d30` + `nine_curve_scale_wrappers_match_001_constant` | v=0/1/-3.5/123.456→f32(f64(v)*0.01) | verified |
| `sub_41CC00` | (1<<(15-v)) & feature_word761，v=clamp(a2+1,0..15) | `retail_state_ops8.rs::sub_41cc00` + `bitmask_strcmp_pointer_and_table_helpers_match_decompile` | a2=0→0x4000；-1→0x8000；20→1；word0→0 | verified |
| `sub_452030` | stricmp线性查找表→index，否则-1 | `retail_state_ops8.rs::sub_452030` + 同上测试 | "beta"/"BETA"→1；"delta"→-1 | verified |
| `sub_45E600` | base+*(u32*)(base+4*a2)=base+slot_value | `retail_state_ops8.rs::sub_45e600` + 同上测试 | base1000+24→1024 | verified |
| `sub_460940` | unaligned int >>16 (arithmetic) | `retail_state_ops8.rs::sub_460940` + 同上测试 | 0x80001234→-32768；0x7FFF1234→32767 | verified |
| `sub_46F1F0` | a1<0或flags[34a1]==0→0否则vals[34a1] | `retail_state_ops8.rs::sub_46f1f0` + 同上测试 | flags[34]=1,vals[34]=0x1234→0x1234；a1=0/-1→0 | verified |
| `sub_471EE0` | *a1=dword_68A224并返回（0则0） | `retail_state_ops8.rs::sub_471ee0` + 同上测试 | 0x55→写回并返回；0→0 | verified |
| `sub_471F70` | 返回dword_68A224并写dword_68A4B4 | `retail_state_ops8.rs::sub_471f70` + 同上测试 | 0x66→写回并返回 | verified |
| `sub_4879E0` | field44=0x5B781C；返回0 | `retail_state_ops9.rs::sub_4879e0` + `pointers_zeroes_empty_and_bit_toggle_batch_match_decompile` | field=0x5B781C,ret0 | verified |
| `sub_487B00` | field44=0x5B788C；返回0 | `retail_state_ops9.rs::sub_487b00` + `pointers_zeroes_empty_and_bit_toggle_batch_match_decompile` | field=0x5B788C,ret0 | verified |
| `sub_48B650` | field44=0x5B7B2C；返回0 | `retail_state_ops9.rs::sub_48b650` + `pointers_zeroes_empty_and_bit_toggle_batch_match_decompile` | field=0x5B7B2C,ret0 | verified |
| `sub_48E290` | field44=0x5B7E74；返回0 | `retail_state_ops9.rs::sub_48e290` + `pointers_zeroes_empty_and_bit_toggle_batch_match_decompile` | field=0x5B7E74,ret0 | verified |
| `sub_48FA00` | field44=0x5B8008；返回0 | `retail_state_ops9.rs::sub_48fa00` + `pointers_zeroes_empty_and_bit_toggle_batch_match_decompile` | field=0x5B8008,ret0 | verified |
| `sub_487C30` | 常量返回0 | `retail_state_ops9.rs::sub_487c30` + 同上测试 | 返回0 | verified |
| `sub_48B050` | 常量返回0 | `retail_state_ops9.rs::sub_48b050` + 同上测试 | 返回0 | verified |
| `sub_48B630` | 常量返回0 | `retail_state_ops9.rs::sub_48b630` + 同上测试 | 返回0 | verified |
| `sub_48B680` | 常量返回0 | `retail_state_ops9.rs::sub_48b680` + 同上测试 | 返回0 | verified |
| `sub_48B700` | 常量返回0 | `retail_state_ops9.rs::sub_48b700` + 同上测试 | 返回0 | verified |
| `sub_48FDF0` | 常量返回0 | `retail_state_ops9.rs::sub_48fdf0` + 同上测试 | 返回0 | verified |
| `sub_4AABF0` | 常量返回0 | `retail_state_ops9.rs::sub_4aabf0` + 同上测试 | 返回0 | verified |
| `sub_4AF780` | 常量返回0 | `retail_state_ops9.rs::sub_4af780` + 同上测试 | 返回0 | verified |
| `sub_4AAC20` | 空函数（body仅`;`） | `retail_state_ops9.rs::sub_4aac20` + 同上测试 | 调用无副作用 | verified |
| `sub_4AAC40` | 空函数（body仅`;`） | `retail_state_ops9.rs::sub_4aac40` + 同上测试 | 调用无副作用 | verified |
| `sub_4AB260` | 空函数（body仅`;`） | `retail_state_ops9.rs::sub_4ab260` + 同上测试 | 调用无副作用 | verified |
| `sub_4AB470` | 空函数（body仅`;`） | `retail_state_ops9.rs::sub_4ab470` + 同上测试 | 调用无副作用 | verified |
| `sub_4AD3C0` | 空函数（body仅`;`） | `retail_state_ops9.rs::sub_4ad3c0` + 同上测试 | 调用无副作用 | verified |
| `sub_4AE760` | 空函数（body仅`;`） | `retail_state_ops9.rs::sub_4ae760` + 同上测试 | 调用无副作用 | verified |
| `sub_4AF190` | 空函数（body仅`;`） | `retail_state_ops9.rs::sub_4af190` + 同上测试 | 调用无副作用 | verified |
| `sub_4AF2F0` | 空函数（body仅`;`） | `retail_state_ops9.rs::sub_4af2f0` + 同上测试 | 调用无副作用 | verified |
| `sub_4AF3D0` | 空函数（body仅`;`） | `retail_state_ops9.rs::sub_4af3d0` + 同上测试 | 调用无副作用 | verified |
| `sub_48AE90` | a1[20]=a1[6];a1[19]=a1[7];a1[21]=a1[44];a1[22]=a1[45];返回a2 | `retail_state_ops9.rs::sub_48ae90` + `copies_clamps_formulas_and_layout_defaults_match_decompile` | 输入6=11,7=22,44=33,45=44→(20,19,21,22)=(11,22,33,44),ret7 | verified |
| `sub_48B1C0` | byte11 ^=0x40；返回0 | `retail_state_ops9.rs::sub_48b1c0` + 同上测试 | 0→0x40 | verified |
| `sub_48B1F0` | byte11 ^=1；返回0 | `retail_state_ops9.rs::sub_48b1f0` + 同上测试 | 0x40→0x41 | verified |
| `sub_48B2C0` | field180=(field180+1)%3；返回0 | `retail_state_ops9.rs::sub_48b2c0` + 同上测试 | 2→0；0→1 | verified |
| `sub_4966E0` | f32 clamp到[0,1]写field88并返回1 | `retail_state_ops9.rs::sub_4966e0` + 同上测试 | 2.0→1；-1→0；0.5→0.5 | verified |
| `sub_496720` | f32 clamp到[0,1]写field92并返回1 | `retail_state_ops9.rs::sub_496720` + 同上测试 | 2.0→1 | verified |
| `sub_4967A0` | a1[20]=a2;a1[19]=a4;a1[21]=a3;a1[22]=a5；返回a5 | `retail_state_ops9.rs::sub_4967a0` + 同上测试 | (1,2,3,4)→(20,19,21,22)=(1,3,2,4),ret4 | verified |
| `sub_49A5D0` | dword_72B3E4!=0 | `retail_state_ops9.rs::sub_49a5d0` + 同上测试 | 1→true；0→false | verified |
| `sub_49A680` | 计算72B3E8=8044a1+152836(a2%3)+g+10112；72B3EC=532a1+g+4；返回532a1 | `retail_state_ops9.rs::sub_49a680` + 同上测试 | a1=5,a2=4,g=100→ret2660；ec=2764；e8=203260 | verified |
| `sub_49ADD0` | *72B3E8=0;*72B3EC=0 | `retail_state_ops9.rs::sub_49add0` + 同上测试 | 非零→(0,0) | verified |
| `sub_49DD70` | flag:1→写5C09A4，0→写72B5C0，都返回result | `retail_state_ops9.rs::sub_49dd70` + 同上测试 | (1,7)→g1=7,g2=0；(0,9)→g1=7,g2=9 | verified |
| `sub_4AB610` | dword_7419F4=255 | `retail_state_ops9.rs::sub_4ab610` + 同上测试 | 0→255 | verified |
| `sub_4AB620` | alpha ramp：((a1*v2/255)<<24)+0xFFFFFF | `retail_state_ops9.rs::sub_4ab620` + 同上测试 | (255,255)→0xFFFFFFFF；(255,300)→0xD3FFFFFF | verified |
| `sub_4ACA30` | dword_7419F0!=0→7否则0 | `retail_state_ops9.rs::sub_4aca30` + 同上测试 | 0→0；1→7 | verified |
| `sub_4B1980` | flt_5B9304=a1+1.0 | `retail_state_ops9.rs::sub_4b1980` + 同上测试 | a1=2.5→3.5 | verified |
| `sub_4B2600` | 复制6/7→20/19；21=320,22=192；返回0 | `retail_state_ops9.rs::sub_4b2600` + 同上测试 | (5,6)→(20,19,21,22)=(5,6,320,192) | verified |
| `sub_4B2FA0` | 20=6,19=7,21=44,22=(g+5)*45；返回0 | `retail_state_ops9.rs::sub_4b2fa0` + 同上测试 | g4/45=11→22=99 | verified |
| `sub_4B3040` | 46/47=0；45=0→3；44=0→280 | `retail_state_ops9.rs::sub_4b3040` + 同上测试 | (44,45,46,47)→(280,3,0,0) | verified |
| `sub_4762B0` | 常量返回0 | `retail_state_ops10.rs::sub_4762b0` + `stubs_and_tenth_zero_batch_match_decompile` | 返回0 | verified |
| `sub_4762D0` | 常量返回0 | `retail_state_ops10.rs::sub_4762d0` + `stubs_and_tenth_zero_batch_match_decompile` | 返回0 | verified |
| `sub_476370` | 常量返回0 | `retail_state_ops10.rs::sub_476370` + `stubs_and_tenth_zero_batch_match_decompile` | 返回0 | verified |
| `sub_476390` | 常量返回0 | `retail_state_ops10.rs::sub_476390` + `stubs_and_tenth_zero_batch_match_decompile` | 返回0 | verified |
| `sub_4763C0` | 常量返回0 | `retail_state_ops10.rs::sub_4763c0` + `stubs_and_tenth_zero_batch_match_decompile` | 返回0 | verified |
| `sub_476400` | 常量返回0 | `retail_state_ops10.rs::sub_476400` + `stubs_and_tenth_zero_batch_match_decompile` | 返回0 | verified |
| `sub_476420` | 常量返回0 | `retail_state_ops10.rs::sub_476420` + `stubs_and_tenth_zero_batch_match_decompile` | 返回0 | verified |
| `sub_47D5B0` | 常量返回0 | `retail_state_ops10.rs::sub_47d5b0` + `stubs_and_tenth_zero_batch_match_decompile` | 返回0 | verified |
| `sub_47D6B0` | 常量返回0 | `retail_state_ops10.rs::sub_47d6b0` + `stubs_and_tenth_zero_batch_match_decompile` | 返回0 | verified |
| `sub_47D6D0` | 常量返回0 | `retail_state_ops10.rs::sub_47d6d0` + `stubs_and_tenth_zero_batch_match_decompile` | 返回0 | verified |
| `sub_47D6E0` | 常量返回0 | `retail_state_ops10.rs::sub_47d6e0` + `stubs_and_tenth_zero_batch_match_decompile` | 返回0 | verified |
| `sub_47DA00` | 常量返回0 | `retail_state_ops10.rs::sub_47da00` + `stubs_and_tenth_zero_batch_match_decompile` | 返回0 | verified |
| `sub_47DB60` | 常量返回0 | `retail_state_ops10.rs::sub_47db60` + `stubs_and_tenth_zero_batch_match_decompile` | 返回0 | verified |
| `sub_4864E0` | 常量返回0 | `retail_state_ops10.rs::sub_4864e0` + `stubs_and_tenth_zero_batch_match_decompile` | 返回0 | verified |
| `sub_4879C0` | 常量返回0 | `retail_state_ops10.rs::sub_4879c0` + `stubs_and_tenth_zero_batch_match_decompile` | 返回0 | verified |
| `sub_4762F0` | 空函数（body仅`;`） | `retail_state_ops10.rs::sub_4762f0` + 同上测试 | 调用无副作用 | verified |
| `sub_476310` | 空函数（body仅`;`） | `retail_state_ops10.rs::sub_476310` + 同上测试 | 调用无副作用 | verified |
| `sub_476330` | 空函数（body仅`;`） | `retail_state_ops10.rs::sub_476330` + 同上测试 | 调用无副作用 | verified |
| `sub_476350` | 空函数（body仅`;`） | `retail_state_ops10.rs::sub_476350` + 同上测试 | 调用无副作用 | verified |
| `sub_4795E0` | 空函数（body仅`;`） | `retail_state_ops10.rs::sub_4795e0` + 同上测试 | 调用无副作用 | verified |
| `sub_47BF80` | 空函数（body仅`;`） | `retail_state_ops10.rs::sub_47bf80` + 同上测试 | 调用无副作用 | verified |
| `sub_47C1E0` | 空函数（body仅`;`） | `retail_state_ops10.rs::sub_47c1e0` + 同上测试 | 调用无副作用 | verified |
| `sub_476EA0` | byte(a1+2)>=byte(a2+2)则返回!=比较(0/1)，否则-1 | `retail_state_ops10.rs::sub_476ea0` + `byte_compare_case_layout_fixups_and_alpha_match_decompile` | 2/3→-1；3/3→0；4/3→1 | verified |
| `sub_478DB0` | a1<224→toupper(a1)，否则a1-32 | `retail_state_ops10.rs::sub_478db0` + 同上测试 | 97→65；224→192 | verified |
| `sub_479580` | 20=6,19=7,22=19*g；21=423 if 7C4BEC==1 else273 | `retail_state_ops10.rs::sub_479580` + 同上测试 | (6,7)=5,6;g10;flag1→21=423,22=190；flag0→21=273 | verified |
| `sub_47BF30` | 20=6,19=7,22=45,21=44；返回0 | `retail_state_ops10.rs::sub_47bf30` + 同上测试 | (8,9,10,11)→(20,19,22,21)=(8,9,11,10) | verified |
| `sub_47C1F0` | dword_5B3850=&dword_82651C | `retail_state_ops10.rs::sub_47c1f0` + 同上测试 | 写0x82651C | verified |
| `sub_47D8E0` | 清7C4D40/7C4BF4并返回3 | `retail_state_ops10.rs::sub_47d8e0` + 同上测试 | (1,2)→(0,0),ret3 | verified |
| `sub_4820C0` | dword_726C18=result并返回 | `retail_state_ops10.rs::sub_4820c0` + 同上测试 | 0→g0,ret0；7→g7,ret7 | verified |
| `sub_4820E0` | 返回byte_726D18 | `retail_state_ops10.rs::sub_4820e0` + 同上测试 | 0x5A→0x5A | verified |
| `sub_484600` | 返回byte_726D18 | `retail_state_ops10.rs::sub_484600` + 同上测试 | 0x5B→0x5B | verified |
| `sub_483210` | 三角alpha：((a1*v2/255)<<24)+0xFFFFFF，v2=min形式 | `retail_state_ops10.rs::sub_483210` + 同上测试 | (255,255)→0xFFFFFFFF；(255,300)→0xD3FFFFFF | verified |
| `sub_486E90` | dword_729284==0则byte(result+89)=1 | `retail_state_ops10.rs::sub_486e90` + 同上测试 | flag1→0；flag0→1 | verified |
| `sub_487030` | field44=&dword_5B7654；返回0 | `retail_state_ops10.rs::sub_487030` + 同上测试 | field=0x5B7654,ret0 | verified |
| `sub_4E8980` | g4c==g48→xor=0，否则table[2*g4c] | `retail_state_ops11.rs::sub_4e8980` + `predicates_divisions_and_global_helpers_match_decompile` | (2,2)→0；(2,1),table[4]=0xAB→0xAB | verified |
| `sub_4E95F0` | dword_821558=value并返回 | `retail_state_ops11.rs::sub_4e95f0` + 同上测试 | 0x55→写回并返回 | verified |
| `sub_4EC950` | d821B34>=a1→(d-a1-1)/a2否则-1 | `retail_state_ops11.rs::sub_4ec950` + 同上测试 | 50/10/3→13；5/10/3→-1 | verified |
| `sub_4ECA00` | d34>a2 && a3+a2>d34 && d30>a1 && a4+a1>d30 | `retail_state_ops11.rs::sub_4eca00` + 同上测试 | (50,100,40,10,60,70)→true；a4=50→false | verified |
| `sub_4ECA60` | d34>a2 && d34<a4 && d30>a1 && d30<a3 | `retail_state_ops11.rs::sub_4eca60` + 同上测试 | a3=70→false；a3=120→true | verified |
| `sub_4EF040` | 初始化821C9C=0x40000000,821CA0=1069547520,821CA4=1084227584,821C50=1052692 | `retail_state_ops11.rs::sub_4ef040` + 同上测试 | 四值逐项断言 | verified |
| `sub_4F2270` | copy 16B from a2+2 to word_8264FC；返回16 | `retail_state_ops11.rs::sub_4f2270` + 同上测试 | 16字节0x5A复制，ret16 | verified |
| `sub_4F2EC0` | memcmp(a1,a2+11,20)==0 | `retail_state_ops11.rs::sub_4f2ec0` + 同上测试 | 20字节相等→true；改末字节→false | verified |
| `sub_4FD550` | 空函数（body仅`;`） | `retail_state_ops11.rs::sub_4fd550` + 同上测试 | 调用无副作用 | verified |
| `sub_500860` | 条件置field=1.0；返回12.0-field*4.0 (f32) | `retail_state_ops11.rs::sub_500860` + 同上测试 | 2/0→field1,ret8；1/0→field.5,ret10 | verified |
| `sub_504B50` | 返回dword_8287E4 | `retail_state_ops11.rs::sub_504b50` + 同上测试 | 9→9 | verified |
| `sub_5060C0` | unaligned int算术>>16 | `retail_state_ops11.rs::sub_5060c0` + 同上测试 | 0x80001234→-32768；0x7FFF1234→32767 | verified |
| `sub_511D90` | 853B5C-853B64-tableD0[36*a1] > tableD8[36*a1] | `retail_state_ops11.rs::sub_511d90` + 同上测试 | (100-20-5)=75>9→true；(100-86-5)=9>9→false | verified |
| `sub_517490` | 返回dword_853638 | `retail_state_ops3.rs::sub_517490` + `clears_copies_threshold_and_offsets_match_decompile` | 9→9 | verified |
| `sub_517670` | 返回dword_8535E8 | `retail_state_ops3.rs::sub_517670` + 同上测试 | 10→10 | verified |
| `sub_517A70` | dword_853568=result并返回 | `retail_state_ops11.rs::sub_517a70` + `predicates_divisions_and_global_helpers_match_decompile` | 7→写回并返回 | verified |
| `sub_517A90` | dword_853690=0 | `retail_state_ops11.rs::sub_517a90` + 同上测试 | 7→0 | verified |
| `sub_518B30` | 空函数（body仅`;`） | `retail_state_ops11.rs::sub_518b30` + 同上测试 | 调用无副作用 | verified |
| `sub_518B40` | 空函数（body仅`;`） | `retail_state_ops11.rs::sub_518b40` + 同上测试 | 调用无副作用 | verified |
| `sub_51A9A0` | field172=0 | `retail_state_ops11.rs::sub_51a9a0` + 同上测试 | 9→0 | verified |
| `sub_51A9C0` | 空函数（body仅`;`） | `retail_state_ops11.rs::sub_51a9c0` + 同上测试 | 调用无副作用 | verified |
| `sub_51ACE0` | 空函数（body仅`;`） | `retail_state_ops11.rs::sub_51ace0` + 同上测试 | 调用无副作用 | verified |
| `sub_5215E0` | *a2=table[a1]；返回4 | `retail_state_ops11.rs::sub_5215e0` + 同上测试 | [4,5,6] idx1→out5,ret4 | verified |
| `sub_521780` | 返回dword_8574D0 | `retail_state_ops11.rs::sub_521780` + 同上测试 | 0x22→0x22 | verified |
| `sub_521790` | 返回dword_8574D4[0] | `retail_state_ops11.rs::sub_521790` + 同上测试 | 0x33→0x33 | verified |
| `sub_52A0E0` | field228==field224→0否则values[8*field228+72] | `retail_state_ops11.rs::sub_52a0e0` + 同上测试 | 1/1→0；0/1且vals80=0x77→0x77 | verified |
| `sub_52E5A0` | 821B30>=a1→(d-a1-1)/a2否则-1 | `retail_state_ops11.rs::sub_52e5a0` + 同上测试 | 60/0/4→14；5/10/4→-1 | verified |
| `sub_5425F0` | 7C4CFC!=0→8B1BCC否则0 | `retail_state_ops11.rs::sub_5425f0` + 同上测试 | (0,9)→0；(1,9)→9 | verified |
| `sub_545050` | 返回dword_8C1984 | `retail_state_ops11.rs::sub_545050` + 同上测试 | 0x1234→同值 | verified |
| `sub_545940` | 返回*(u32*)(a1-12) | `retail_state_ops11.rs::sub_545940` + 同上测试 | 0x12345678→同值 | verified |
| `sub_545980` | 返回*(u16*)(a1-14) | `retail_state_ops11.rs::sub_545980` + 同上测试 | 0x5678→0x5678 | verified |
| `sub_548280` | byte_9EF370!=0→value否则-10 | `retail_state_ops11.rs::sub_548280` + 同上测试 | flag0→-10；flag1/value0x1234→0x1234 | verified |
| `sub_549CC4` | a1<0x20→table[a1]否则0 | `retail_state_ops11.rs::sub_549cc4` + 同上测试 | idx1→20；32→0 | verified |
| `sub_54CB20` | 返回&unk_5C44A8 | `retail_state_ops11.rs::sub_54cb20` + 同上测试 | 0x5C44A8 | verified |
| `sub_54CB30` | 返回&unk_5C44E0 | `retail_state_ops11.rs::sub_54cb30` + 同上测试 | 0x5C44E0 | verified |
| `sub_54F8D0` | 返回dword_9EDAC0 | `retail_state_ops11.rs::sub_54f8d0` + 同上测试 | 0x11→0x11 | verified |
| `sub_54F8E0` | 返回dword_9ED650 | `retail_state_ops11.rs::sub_54f8e0` + 同上测试 | 0x22→0x22 | verified |
| `sub_41C500` | flag!=0→64.0否则(u8)table[a1/2]提升double | `retail_state_ops12.rs::sub_41c500` + `conditional_getters_and_table_predicates_match_decompile` | flag1→64.0；flag0 a1=5/2=2→7.0 | verified |
| `sub_41C550` | flag!=0→7否则table[a1]>>4 | `retail_state_ops12.rs::sub_41c550` + 同上测试 | flag1→7；flag0/byte0xA5→10 | verified |
| `sub_41C590` | flag!=0→0.0否则table[a1] f32提升 | `retail_state_ops12.rs::sub_41c590` + 同上测试 | flag1→0.0；flag0 idx1→2.5 | verified |
| `sub_497DF0` | table[2*a1+a2]=1；返回4*a2 | `retail_state_ops12.rs::sub_497df0` + 同上测试 | (1,2)→ret8且table[4]=1 | verified |
| `sub_4A1460` | field44=&unk_5B866C；返回0 | `retail_state_ops12.rs::sub_4a1460` + 同上测试 | field=0x5B866C,ret0 | verified |
| `sub_4A33E0` | present && flag504&4 && 7C4BEC>1 && table488!=0 | `retail_state_ops12.rs::sub_4a33e0` + 同上测试 | (T,4,2,1)→true；各缺一项→false | verified |
| `sub_4AB420` | layout 6/7→20/19,21=50,22=50；返回0 | `retail_state_ops12.rs::sub_4ab420` + `layouts_cycles_and_state_copy_helpers_match_decompile` | (11,12)→(20,19,22,21)=(11,12,50,50) | verified |
| `sub_4AD630` | 20=6−10,19=7,22=27,21=30 | `retail_state_ops12.rs::sub_4ad630` + 同上测试 | 6=11,7=12→(20,19,22,21)=(1,12,27,30) | verified |
| `sub_4B2700` | flt741A54=a2,flt741A50=a1；返回a1位模式 | `retail_state_ops12.rs::sub_4b2700` + 同上测试 | (1.5,2.5)→返回0x3FC00000且globals=1.5/2.5 | verified |
| `sub_4C14E0` | cc8!=0&&cc8==a1&&cc4!=-1&&flag==0&&table!=0 | `retail_state_ops12.rs::sub_4c14e0` + 同上测试 | (7,7,0,0,1)→true；cc8=0/cc4=-1→false | verified |
| `sub_4C1530` | 741CC8=result;741D68=1;741CCC=0;741CD0[0]=0;返回result | `retail_state_ops12.rs::sub_4c1530` + 同上测试 | result7→(7,1,0,0),ret7 | verified |
| `sub_4C27B0` | 空函数（body仅`;`） | `retail_state_ops12.rs::sub_4c27b0` + 同上测试 | 调用无副作用 | verified |
| `sub_4C6BF0` | 返回off_5BA21C[a1] | `retail_state_ops12.rs::sub_4c6bf0` + 同上测试 | table[8,9] idx1→9 | verified |
| `sub_4C7080` | 返回off_5BA2BC[a1] | `retail_state_ops12.rs::sub_4c7080` + 同上测试 | idx0→8 | verified |
| `sub_4D1C40` | v0不在{18,39,49,2} | `retail_state_ops12.rs::sub_4d1c40` + 同上测试 | 0→true；18/39/49/2→false | verified |
| `sub_4E5530` | 链非空→field28，否则0 | `retail_state_ops12.rs::sub_4e5530` + 同上测试 | 0/1/7→0；1/0/7→0；1/1/7→7 | verified |
| `sub_4E55E0` | 链有效→field36=1并返1，否则0 | `retail_state_ops12.rs::sub_4e55e0` + 同上测试 | 无效→0；有效→1且field36=1 | verified |
| `sub_4E6320` | 20=6,19=7−16,22=74+16,21=73 | `retail_state_ops12.rs::sub_4e6320` + 同上测试 | (30,20,5,73)→(30,4,21,73) | verified |
| `sub_4EA5B0` | table[a1]=(table[a1]==0)并返回 | `retail_state_ops12.rs::sub_4ea5b0` + 同上测试 | table 5→0后返回1；再→0 | verified |
| `sub_5135E0` | ASCII digit/′-′/′+′ | `retail_state_ops12.rs::sub_5135e0` + 同上测试 | 0x30/0x39/45/43→true；0x3A→false | verified |
| `sub_517470` | 返回dword_853680[a1] | `retail_state_ops12.rs::sub_517470` + 同上测试 | table[4,5,6] idx2→6 | verified |
| `sub_519F60` | 写[a1+0..3]=a2,a4,a3,a5；返回a5 | `retail_state_ops12.rs::sub_519f60` + 同上测试 | a2..a5=1..4→[1,3,2,4],ret4 | verified |
| `sub_519FF0` | 写a1[4..7]=a2,a4,a3,a5；返回a5 | `retail_state_ops12.rs::sub_519ff0` + 同上测试 | 同上 | verified |
| `sub_51A080` | *a1=853A00,*a2=853A04,*a4=853A08,*a3=853A0C；返回a3值 | `retail_state_ops12.rs::sub_51a080` + 同上测试 | (11,22,33,44)→(o1,o2,o4,o3)=(11,22,33,44),ret44 | verified |
| `sub_51B1C0` | 20=6,19=7,22=45,21=44；返回0 | `retail_state_ops12.rs::sub_51b1c0` + 同上测试 | (1,2,3,4)→(20,19,22,21)=(1,2,4,3) | verified |
| `sub_51B460` | word8264D4==0→copy20B且word=1 | `retail_state_ops12.rs::sub_51b460` + 同上测试 | 首次copy dst=src,word1；word1时再调用不改 | verified |
| `sub_487690` | copy 76B(unk728AB8→7C3D1C)；7274F4=d728AFC；返回3 | `retail_state_ops13.rs::sub_487690` + `pointer_offsets_and_conditional_table_helpers_match_decompile` | 76B首0x5A复制、d4=0x77、ret3 | verified |
| `sub_487880` | 727524<=7C3D20则7C3D20=0；copy 0x114B from 727528[69*d20] | `retail_state_ops13.rs::sub_487880` + 同上测试 | d20=1,d524=0→idx0并copy前276B；d524=5→idx保持1并copy全0x5A | verified |
| `sub_487990` | 返回指针偏移4*(69*a1−165181) | `retail_state_ops13.rs::sub_487990` + 同上测试 | a1=2394→20 | verified |
| `sub_48FE80` | field44=&unk_5B80B0；返回0 | `retail_state_ops13.rs::sub_48fe80` + 同上测试 | field=0x5B80B0,ret0 | verified |
| `sub_490FD0` | word26==100→None，否则表偏移4*(70*(field22>>16)+70*(field24>>16)) | `retail_state_ops13.rs::sub_490fd0` + 同上测试 | word100→None；0/fields2,3→Some(1400) | verified |
| `sub_491030` | word26==100→−1，否则(field22>>16)+(field24>>16) | `retail_state_ops13.rs::sub_491030` + 同上测试 | 100→−1；0/2/3→5 | verified |
| `sub_4917C0` | base+48*(signed halfword at a1+2>>16) | `retail_state_ops13.rs::sub_4917c0` + 同上测试 | base1000,word0x20000→1096 | verified |
| `sub_492430` | ptr非0→field20，否则0 | `retail_state_ops13.rs::sub_492430` + 同上测试 | 0/7→0；1/7→7 | verified |
| `sub_492450` | ptr非0→table[70*(f24>>16)+70*(f22>>16)]否则0 | `retail_state_ops13.rs::sub_492450` + 同上测试 | f2/f3,slot350=0x1234→0x1234；ptr0→0 | verified |
| `sub_492520` | dword_729438=result并返回 | `retail_state_ops13.rs::sub_492520` + 同上测试 | 7→写回并返回 | verified |
| `sub_49AD20` | 返回*(u32*)(72B3EC+4) | `retail_state_ops13.rs::sub_49ad20` + 同上测试 | 0xABC→同值 | verified |
| `sub_497D90` | wheel index：v=idx+1；words[idx]==0则v=0；idx=v；返回2 | `retail_state_ops13.rs::sub_497d90` + 同上测试 | words[1,1,0]：0→1→2→0，每次ret2 | verified |
| `sub_521740` | (7C4D24,82651C)均非0→0；82651C==2→table0+48；否则+2 | `retail_state_ops13.rs::sub_521740` + 同上测试 | (1,1,10)→0；(0,2,10)→58；(0,0,10)→12 | verified |
| `sub_4B9060` | 四个halfword范围重叠谓词 | `retail_state_ops14.rs::sub_4b9060` + `overlap_predicates_offsets_and_ratio_gate_match_decompile` | (f140=0x40000,f142=0x20000,f138=0x50000,f144=0x20000,d30=5,d34=6)→true；d34=0→false | verified |
| `sub_4B9170` | d729284!=0→(f140>>16)+12；word94==1→+29；否则(f148>>16)+8 | `retail_state_ops14.rs::sub_4b9170` + 同上测试 | 1/0/0x20000→14；0/1→31；0/0/f148=0x30000→11 | verified |
| `sub_4B91D0` | 三分支 span：−29 / −30 / f148+f150−7 | `retail_state_ops14.rs::sub_4b91d0` + 同上测试 | 分支1→−23；分支2→−24；分支3 f148=0x30000,f150=0x50000→1 | verified |
| `sub_5017B0` | |f1084|≤5.0→field1280=0；否则f1076/f1084；返回a2 | `retail_state_ops14.rs::sub_5017b0` + 同上测试 | (1.0,5.0,a2=7)→ret7且out0.0；(10,5,8)→ret8,out0.5 | verified |
| `sub_5217A0` | flag→LOBYTE(table0)−d8574D0；否则按7C4D24选索引两字节差 | `retail_state_ops14.rs::sub_5217a0` + 同上测试 | flag1/table0=0x1234/d10→42；flag0 idx0→0x30；idx1→−48 | verified |
| `sub_4735D0` | count-1>=a2→table[a2]+field1否则0 | `retail_state_ops14.rs::sub_4735d0` + 同上测试 | (5,4,10,100)→110；(5,5,10,100)→0 | verified |
| `sub_51DA00` | append src[1..a2]到global buffer；write_pos+=a2−1；返回a2−1 | `retail_state_ops14.rs::sub_51da00` + 同上测试 | src[9,1,2,3,4],a2=4→buf=[1,2,3],pos3,ret3 | verified |
| `sub_5455F0` | 返回*(u32*)(dword9E6C4C[a1&0xF]+48)查表值 | `retail_state_ops14.rs::sub_5455f0` + 同上测试 | a1=17,table[10,20]→20 | verified |
| `sub_40B1E0` | d7C4D4C>=d7C4D54→5CCA1C=1093849055否则1101065801；另六全局清0 | `retail_state_ops15.rs::sub_40b1e0` + `race_predicates_intervals_and_factors_match_decompile` | (1,1)1c=1093849055,rest[0;6]；(0,1)1c=1101065801 | verified |
| `sub_40B640` | (a<=b&&flag!=0)或(a>b&&flag==0)→1否则-1 | `retail_state_ops15.rs::sub_40b640` + 同上测试 | (1,2,1)→1；(1,2,0)→-1；(2,1,0)→1 | verified |
| `sub_40C9E0` | a2非空且(dz²+dx²)<=490000.0 | `retail_state_ops15.rs::sub_40c9e0` + 同上测试 | absent→false；(700,0)/(0,0)→true；(700.1,0)→false | verified |
| `sub_41C620` | selector∈{10,11,12,14,15,16,18}→0否则1 | `retail_state_ops15.rs::sub_41c620` + 同上测试 | 各集合值→0；0→1 | verified |
| `sub_41C9C0` | 环形差wrap：v=a1-a2；若v<=half且-half>v则+period；若v>half则-period | `retail_state_ops15.rs::sub_41c9c0` + 同上测试 | (600,100,1000)→500；(0,100)→-100；(300,100)→200；(-401,100)→499 | verified |
| `sub_41D1F0` | selector因子：12/16→1.03；15→1.0599999；18且flag0→1.0700001；默认1.0 | `retail_state_ops15.rs::sub_41d1f0` + 同上测试 | 10→1.0；12→1.03；15→1.0599999；18/0→1.0700001；18/1→1.0 | verified |
| `sub_41DD20` | field244+18*field500 <= a2+threshold；阈值520/260/65，flag则−33 | `retail_state_ops15.rs::sub_41dd20` + 同上测试 | (0,0,0,5,0)→true；(521,...)→false；阈值260/32边界均断言 | verified |
| `sub_41E6F0` | 256槽stride6：active=0,c0=-1,c4=0 | `retail_state_ops15.rs::sub_41e6f0` + `loop_initialisers_negation_and_bit_property_match_decompile` | idx0及1530均(0,MAX,0)；idx1保持9；返回255 | verified |
| `sub_427D90` | 39字节中值1→2 | `retail_state_ops15.rs::sub_427d90` + 同上测试 | b0=3保持3，b1..=2；返回38 | verified |
| `sub_438B30` | 512×3字节三元组初始化(-1,0,0) | `retail_state_ops15.rs::sub_438b30` + 同上测试 | (0,1,2)=(FF,0,0)；3=FF；返回511 | verified |
| `sub_438BD0` | d655A50=0;d655A4C=4660；4个stride20槽=-1 | `retail_state_ops15.rs::sub_438bd0` + 同上测试 | (0,4660)，table[20*i]=MAX，返回3 | verified |
| `sub_43A8A0` | 9-float向量negate索引0,1,2,6,7,8其余copy | `retail_state_ops15.rs::sub_43a8a0` + 同上测试 | 输出=[-1,-2,-3,4,5,6,-7,-8,-9] | verified |
| `sub_43DE60` | a1在32项dword表中 | `retail_state_ops15.rs::sub_43de60` + 同上测试 | 77存在→1；78→0 | verified |
| `sub_43E2A0` | u16迭代bit-diff性质 | `retail_state_ops15.rs::sub_43e2a0` + 同上测试 | 1/2/3→0；5→1 | verified |
| `sub_442650` | 72B848=base；72B84C=d>=5?d-5:base | `retail_state_ops15.rs::sub_442650` + 同上测试 | base10,d7→(10,2)；ret0 | verified |
| `sub_442920` | 同上(72B848=7C4B94,triple) | `retail_state_ops15.rs::sub_442920` + 同上测试 | base11,d4→(11,11)；ret0 | verified |
| `sub_4056E0` | 清 result[162]、[166..=175]、[204] | `retail_state_ops16.rs::sub_4056e0` + `field_clears_toggle_and_forecast_gate_match_decompile` | 原7→(162,166,175,204)=0，176保持7 | verified |
| `sub_4103E0` | 指针非空→*p=2,p[2]=853B5C+640 | `retail_state_ops16.rs::sub_4103e0` + 同上测试 | ptr存在→[2,9,1640]；None→原[9,9,9] | verified |
| `sub_410B10` | field2052=1101065801；flags分别按bit30/0x2翻转 | `retail_state_ops16.rs::sub_410b10` + 同上测试 | 4个flag组合：base或base^0x80000000 | verified |
| `sub_417570` | abs(f2036)<0.4470300078392029且|f2042>>16|<2→true；否则f684==3 | `retail_state_ops16.rs::sub_417570` + 同上测试 | (0.1,0,0)→true；(0.1,2<<16,0)→false；0.5+684=3→true；负1<<16→true | verified |
| `sub_432480` | n项ARGB：RGB平均灰复制到RGB并alpha=FF；返回n | `retail_state_ops16.rs::sub_432480` + `grayscale_loop_projection_clamp_and_struct_init_match_decompile` | 0x00112233→FF222222；0x00FF00FF→FFAAAAAA | verified |
| `sub_4337D0` | projection depth range clamp+g3c=1/(g34−g30)+g40=±1；返回a3 | `retail_state_ops16.rs::sub_4337d0` + 同上测试 | (1,2,3,4,a2=4)→g30=8,g34=12,g3c=.25,g40=1,ret77；第二组g34=3,g40=−1 | verified |
| `sub_4392D0` | a1==a2或a2在table[378*a1+370..+378]→true | `retail_state_ops16.rs::sub_4392d0` + 同上测试 | slot378+370+7=0x1234→true；a1=5,a2=5→true；0x5555→false | verified |
| `sub_439350` | 初始化80B记录：d0=a1,d1=a1>>3，其余指定索引清0 | `retail_state_ops16.rs::sub_439350` + 同上测试 | a1=0x100→(0x100,0x20)，索引[17,5,6,7,8,15,16,18,19]=0；rec[2]保持9 | verified |
| `sub_45ED90` | 写记录字段6=200,7=64,50=440,51=380,53=200,54=64,55=415,56=207,57=29,58=29 | `retail_state_ops17.rs::sub_45ed90` + `record_layouts_and_slot_alloc_match_decompile` | 10字段逐项断言 | verified |
| `sub_463C10` | flag==1→19=0,20=0,21=640,22=480；else19=50,20=0,21=1,22=1；返回0 | `retail_state_ops17.rs::sub_463c10` + 同上测试 | 两分支预设逐项 | verified |
| `sub_463DB0` | 在10槽stride3表找空槽写入a1/a2返回0，满则-1 | `retail_state_ops17.rs::sub_463db0` + 同上测试 | 空slot idx2→act[6]=1,f10=7,f14=8；满→-1 | verified |
| `sub_475870` | dword字节反转并返回 | `retail_state_ops17.rs::sub_475870` + 同上测试 | 0x11223344→0x44332211 | verified |
| `sub_476E60` | 200项byte[4*i]!=-1计数 | `retail_state_ops17.rs::sub_476e60` + 同上测试 | bytes[0]=0,bytes[4]=1其余FF→2 | verified |
| `sub_479F10` | i<d7C471C→word450=i+2465,word7EC=1,d80c=-15041429，否则word7EC=0；返回15 | `retail_state_ops17.rs::sub_479f10` + 同上测试 | 阈值3：(0,1,2)填2465..2467；idx3→(0,0)；d80c0=0xFF1A7C6B | verified |
| `sub_47C200` | 非null非空且至少一个非空格字节→1否则0 | `retail_state_ops17.rs::sub_47c200` + `strings_keys_draw_inits_time_phases_and_clamps_match_decompile` | None/""/"   "→0；"  x "→1 | verified |
| `sub_481F00` | byte726D08!=0时：<27→a1==13(0/1)；==27→3；==32→2 | `retail_state_ops17.rs::sub_481f00` + 同上测试 | 13→1,26→0,27→3,32→2,33→0；flag0→0 | verified |
| `sub_482030` | 初draw状态：bfc=a1,c00=a2,c9c0=0,c14=6,byteC10=1；返回0x100\|(u8)a2 | `retail_state_ops17.rs::sub_482030` + 同上测试 | (0x1111,0x22)→ret0x122,state正确 | verified |
| `sub_482070` | 初draw状态：c04=a1,c0c=a2,c08=a3,c9c0=0,c14=7,byteC10=1；返回0x100\|(u8)a3 | `retail_state_ops17.rs::sub_482070` + 同上测试 | (0x3333,0x4444,0x55)→ret0x155 | verified |
| `sub_4831A0` | 若now>=next则phase=(phase+8)%512；next=now+5-(now-next0)%5；返回result | `retail_state_ops17.rs::sub_4831a0` + 同上测试 | now99<100→99不变；now100→105,phase8 | verified |
| `sub_4AB5B0` | 同phase_advance但另一个全局next/phase | `retail_state_ops17.rs::sub_4ab5b0` + 同上测试 | now107,next105,phase8→110,phase16 | verified |
| `sub_4B7CF0` | now!=field220→field212=clamp(field212+16,0..255)；返回==255 | `retail_state_ops17.rs::sub_4b7cf0` + 同上测试 | 240→255,true,field220=now；负→0,false | verified |
| `sub_4B7D70` | 同上但field212−16 | `retail_state_ops17.rs::sub_4b7d70` + 同上测试 | 255→239,false | verified |
| `sub_4A4470` | 0..=2中两个数组对应项低7均0x7F的计数 | `retail_state_ops17.rs::sub_4a4470` + 同上测试 | a=[7F,0,17F],b全7F→2 | verified |
| `sub_406D20` | field676=(double)field212*0.00097656转f32；负值+1 | `retail_state_ops18.rs::sub_406d20` + `angle_distance_wrap_and_slot_setters_match_decompile` | field212=1000→0.97656；-1→-0.00097656+1 | verified |
| `sub_439EA0` | (x−0.5*(a354+a357))²+(z−0.5*(a356+a359))² f32→double | `retail_state_ops18.rs::sub_439ea0` + 同上测试 | (10,20,2,2,4,6)→289.0；(0,0,0,4,0,4)→8.0 | verified |
| `sub_43C6B0` | lane=7C4BEC==1?a1&1:0；field4换值则dirty=1；写字段返回a2 | `retail_state_ops18.rs::sub_43c6b0` + 同上测试 | a1=3/flag1→lane1写7,dirty1；flag0→lane0写8 | verified |
| `sub_43C710` | 同上但另一field/同一lane逻辑 | `retail_state_ops18.rs::sub_43c710` + 同上测试 | a1=1,flag1,val9→fields[1]=9,dirty1 | verified |
| `sub_43DD90` | 从d66194C扫描4项表首非0；a1!=0重置idx0；取后idx++；返回v3 | `retail_state_ops18.rs::sub_43dd90` + 同上测试 | [0,0,0x55,0x66]：取55,idx3；取66,idx4；reset→55,idx3 | verified |
| `sub_4500D0` | memset全FF；60行stride43的slot0=dword7C4B80；返回59 | `retail_state_ops18.rs::sub_4500d0` + 同上测试 | 0/43=0x1234，slot2=MAX，ret59 | verified |
| `sub_451A10` | trunc(field32)−1<0→0；field==9→39；v4<=1→table[v4]；否则0 | `retail_state_ops18.rs::sub_451a10` + `hour_mapping_flag_ops_and_eq_chain_match_decompile` | 0.5→0；1→10；2.5→20；9→39；10→0 | verified |
| `sub_4609B0` | a3!=0→field92=a3；a2决定清/置bit0；a4决定清/置bit7 | `retail_state_ops18.rs::sub_4609b0` + 同上测试 | (1,7,1)→flags0,f92=7；(0,0,0)→flags0x81；(1,9,0)→flags0x80,f92=9 | verified |
| `sub_47F4A0` | 8全局equality链：table[0]→0，table[i]→i，无→0 | `retail_state_ops18.rs::sub_47f4a0` + 同上测试 | g[10..80]：10→0，20→1，80→7，99→0 | verified |
| `sub_49C5F0` | 输出a1[8],a1[9]；sum0..3*0.25→a3；sum4..7*0.25→a5 | `retail_state_ops19.rs::sub_49c5f0` + `weighted_sum_lowercase_and_state_selector_match_decompile` | a=[1..10]→a2=9,a4=10,a3=2.5,a5=6.5 | verified |
| `sub_49DF30` | 字节A-Z→小写，C0-DF→+32，到NUL；返回NUL索引 | `retail_state_ops19.rs::sub_49df30` + 同上测试 | b"ABCÀ 9 "→b"abcà 9"，返回6 | verified |
| `sub_49E880` | flag!=0→两全局=2；else=0 | `retail_state_ops19.rs::sub_49e880` + 同上测试 | flag1→(2,2)；0→(0,0) | verified |
| `sub_4B2D60` | word90==1→0；(f38>>16+f40>>16−30)>a2→0；f36+25>a3→1；f42+f36−25<=a3→3；否则2 | `retail_state_ops19.rs::sub_4b2d60` + 同上测试 | 5组分支全部断言(0/1/2/3) | verified |
| `sub_44E0D0` | result[128]<=0：periodic计算result61=(flag?period−r62:r62)+period*r127；否则0；period_out=period | `retail_state_ops19.rs::sub_44e0d0` + `periodic_table_and_pointer_selector_match_decompile` | flag1/r128−1→270；flag0→230；r1281→0 | verified |
| `sub_40A4C0` | 读 off_5ABC80+8*idx（u32表[2*idx]） | `retail_state_ops19.rs::sub_40a4c0` + 同上测试 | idx1→table[2]=111 | verified |
| `sub_40A4E0` | 读 dword_5ABC94[8*idx] | `retail_state_ops19.rs::sub_40a4e0` + 同上测试 | idx1→table[8]=222 | verified |
| `sub_47D4C0` | flag1/2→68C810=flagbase+table[flag],返回flagbase；否则写table[flag]返回flag | `retail_state_ops19.rs::sub_47d4c0` + 同上测试 | flag0→g10,ret0；flag2→g37,ret7；flag3→g40,ret3 | verified |
| `sub_47F180` | a1 0→None,1→word476a,2→word4792,其它None | `retail_state_ops19.rs::sub_47f180` + 同上测试 | 0→None；1→11；2→22；3→None | verified |
| `sub_488C00` | v2=field12>>16；byte11&2==0则+=ptr16−1；返回v2 | `retail_state_ops20.rs::sub_488c00` + `field_tables_and_pointer_checks_match_decompile` | (0x20000,2,999)→2；(0x20000,0,10)→11 | verified |
| `sub_4895E0` | 返回field8&0x10000000；清byte11 bit4；a2==0则置bit4 | `retail_state_ops20.rs::sub_4895e0` + 同上测试 | 0xFF,a2=1→0xEF,ret0x10000000；a2=0→0x10 | verified |
| `sub_4974A0` | dword5B82F4=a0;5B82F8=a1；返回a1 | `retail_state_ops20.rs::sub_4974a0` + 同上测试 | (11,22)→写回(11,22),ret22 | verified |
| `sub_4AB280` | word102=0；flag!=9则word100=1 | `retail_state_ops20.rs::sub_4ab280` + 同上测试 | flag9→(0,0)；flag3→(1,0) | verified |
| `sub_4B67A0` | field100!=0或(word200==8&&d7C4D04==0)→0；byte260/259≠0→2；byte208≠0→6；else5 | `retail_state_ops20.rs::sub_4b67a0` + 同上测试 | 六组条件0/2/6/5全部断言 | verified |
| `sub_4BC7E0` | word94==2→indexed else field112 | `retail_state_ops20.rs::sub_4bc7e0` + 同上测试 | word94=2→2.5；1→1.0 | verified |
| `sub_4C65E0` | count−1>a1则选a1否则count−2；base+18*v1 | `retail_state_ops20.rs::sub_4c65e0` + 同上测试 | (0,5,1000)→1000；(4,5)→1054 | verified |
| `sub_4E9C30` | 以a3*6.2831853 double旋转(a1,a2)输出到a4/a5 | `retail_state_ops20.rs::sub_4e9c30` + 同上测试 | (1,0,0)→(1,0)；(0,1,0.25)→(−1,0)（容差） | verified |
| `sub_4EBB00` | stride28表（field4作终止）找field0==a1→i否则−1 | `retail_state_ops20.rs::sub_4ebb00` + 同上测试 | row1 field0=77→1；78→−1 | verified |
| `sub_4F2830` | count项stride11表找a1→i否则−1 | `retail_state_ops20.rs::sub_4f2830` + 同上测试 | table[22]=55→2；66→−1 | verified |
| `sub_4FBBA0` | words[1..=8]找a1→index否则−1 | `retail_state_ops20.rs::sub_4fbba0` + 同上测试 | words[3]=0x1234→2；0x9999→−1 | verified |
| `sub_4F3350` | hLibModule及5指针和最后dword全部非空 | `retail_state_ops20.rs::sub_4f3350` + 同上测试 | 全true→true；一个false→false | verified |
| `sub_5060D0` | word8288C4在0/1间toggle，dword8288C0=1，返回旧值==0 | `retail_state_ops20.rs::sub_5060d0` + `toggle_ratio_max_dot_index_and_bulk_clear_match_decompile` | word0→true,1;再→false,0 | verified |
| `sub_5105D0` | denom=a9+a3；≥1→(a8+a2)/denom否则0 | `retail_state_ops20.rs::sub_5105d0` + 同上测试 | denom4,num8→2；denom0→0 | verified |
| `sub_5217F0` | 字节global=max(old,a1)并返回 | `retail_state_ops20.rs::sub_5217f0` + 同上测试 | 100/50→100；100/200→200 | verified |
| `sub_524620` | f32 a0*w6+a1*w7+a2*w8 | `retail_state_ops20.rs::sub_524620` + 同上测试 | (1,2,3,4,5,6)→32.0 | verified |
| `sub_526D90` | table[20*a1]=0；返回80*a1 | `retail_state_ops20.rs::sub_526d90` + 同上测试 | a1=2→ret160,table[40]=0 | verified |
| `sub_52A400` | i<10：dword[58*i]=0,byte[232*i]=0 | `retail_state_ops20.rs::sub_52a400` + 同上测试 | 三采样为0，邻位保持9 | verified |
| `sub_52C680` | 2→0；4→1；else2 | `retail_state_ops20.rs::sub_52c680` + 同上测试 | 2/4/5→0/1/2 | verified |
| `sub_539950` | 返回base偏移208*(a1&15)+52*a2，并清零该记录+44/+48 dword | `retail_state_ops23.rs::sub_539950` + `bank_selection_records_and_comparisons_match_decompile` | (17,2) off=312，312+44..52清零 | verified |
| `sub_53C2F0` | a2>259→0；flag!=0则out[*idx]=val,++idx；返回1 | `retail_state_ops23.rs::sub_53c2f0` + 同上测试 | a2=10→写0x1234,idx1,ret1；flag0不写 | verified |
| `sub_53C560` | result=*a1 word→写a2+42并返回 | `retail_state_ops23.rs::sub_53c560` + 同上测试 | 0x1234→写入并返回 | verified |
| `sub_53C500` | word64=a148+a152+a144；d56=a156；d60=a160 | `retail_state_ops23.rs::sub_53c500` + 同上测试 | 0x100+0x200+0x300=0x600，d56=11,d60=22 | verified |
| `sub_53CF80` | strcmp→0/1/−1 | `retail_state_ops23.rs::sub_53cf80` + 同上测试 | a/a→0；a/b→1；b/a→−1 | verified |
| `sub_53CFC0` | ints比较→0/1/−1 | `retail_state_ops23.rs::sub_53cfc0` + 同上测试 | 5/5→0；4/5→1；6/5→−1 | verified |
| `sub_53D4B0` | 两bank base0/1800；bytes[base+36*a2]=a3并返回 | `retail_state_ops23.rs::sub_53d4b0` + 同上测试 | a1=1,a2=2,a3=0xAA→写并读回0xAA | verified |
| `sub_53D4F0` | 读所选bank字节 | `retail_state_ops23.rs::sub_53d4f0` + 同上测试 | bank1/2→0xAA；bank0/2→0 | verified |
| `sub_53D530` | 返回bank offset+36*a2+4 | `retail_state_ops23.rs::sub_53d530` + 同上测试 | bank1/2→1876 | verified |
| `sub_53DC60` | 50条stride36 memcmp；首个不同→1否则0 | `retail_state_ops23.rs::sub_53dc60` + 同上测试 | 全1→0；末字节改2→1 | verified |
| `sub_545600` | a1非空且flag53&1→len+1+field48否则field48 | `retail_state_ops23.rs::sub_545600` + `strings_byteswap_popcount_clears_and_strcpy_match_decompile` | abc/flag1/48→52；flag0→48；None→48 | verified |
| `sub_54BDA0` | byteswap高16==49403(0xC0FB)→1；==1112098630→2；else0 | `retail_state_ops23.rs::sub_54bda0` + 同上测试 | swap(0xC0FB1234)→1；swap(1112098630)→2；0→0 | verified |
| `sub_54F6D0` | 置位计数popcount循环 | `retail_state_ops23.rs::sub_54f6d0` + 同上测试 | 0→0；1→1；0xF0F0→8 | verified |
| `sub_552170` | 清三个dword全局返回0 | `retail_state_ops23.rs::sub_552170` + 同上测试 | (1,2,3)→(0,0,0) | verified |
| `sub_55AA40` | 清五个5C685C..6C全局 | `retail_state_ops23.rs::sub_55aa40` + 同上测试 | [1;5]→[0;5] | verified |
| `sub_55C9B0` | 5C3910/14/18=d9EDAD4/AD0/AEC；返回第三值 | `retail_state_ops23.rs::sub_55c9b0` + 同上测试 | 10,20,30→globals(10,20,30),ret30 | verified |
| `sub_563C10` | result[0]=1,result[36]=0,result[27]=15 | `retail_state_ops23.rs::sub_563c10` + 同上测试 | (0,27,36)=(1,15,0) | verified |
| `sub_566A7C` | strcpy循环到NUL | `retail_state_ops23.rs::sub_566a7c` + 同上测试 | "ab "复制，返回索引2 | verified |
| `sub_50FC00` | 两float比较返回−1/0/1 | `retail_state_ops24.rs::sub_50fc00` + `float_compare_viewport_and_shadow_sync_match_decompile` | 2/1→−1；1/2→1；1/1→0 | verified |
| `sub_560320` | 写5C39D0=a1,D8=39C8+a1,D4=a2,DC=39CC+a2；返回旧39CC | `retail_state_ops24.rs::sub_560320` + 同上测试 | (11,22,100,200)→globals(11,22,111,222),ret200 | verified |
| `sub_4A2860` | flag→72928C=ptr且v1=9；影子850/854不等于主值时同步；返回v1 | `retail_state_ops24.rs::sub_4a2860` + 同上测试 | flag0→0且同步7/8；flag1→9,ptr0x1111且同步9/10 | verified |
| `sub_4A4C50` | 在count[a1]项stride693表找a2→偏移44352*a1+2772*i，否则None | `retail_state_ops24.rs::sub_4a4c50` + `list_offset_and_window_getter_match_decompile` | a1=0,value693=77→Some(2772)；78→None；a1=1→Some(44352) | verified |
| `sub_54F8C0` | 返回hWnd全局 | `retail_state_ops24.rs::sub_54f8c0` + 同上测试 | 0x12345678→同值 | verified |
| `sub_418D60` | 统计flag1448&4==0且field1668==4的条目数 | `retail_state_ops25.rs::sub_418d60` + `range_predicates_and_counters_match_decompile` | [(0,4),(4,4),(0,5),(0,4)]→2 | verified |
| `sub_418DC0` | 7C4CD4∈{0,2}；10个打包阈值dword任一超限→1 | `retail_state_ops25.rs::sub_418dc0` + 同上测试 | flag1→0；1368/1384>1_053_609_165→1；1404/1400→1 | verified |
| `sub_41D9E0` | selector 15:248∈1100..1485；12:800..905或219..338；16:280..380 | `retail_state_ops25.rs::sub_41d9e0` + 同上测试 | 各边界1100/1485/800/338/280/380断言 | verified |
| `sub_43C660` | lane由7C4BEC决定；lane存在且flag6!=0→ptr8[lane]否则fallback | `retail_state_ops25.rs::sub_43c660` + `lane_select_and_list_search_match_decompile` | flag1/a1=3→20；flag0→99；lane0 flag0→99 | verified |
| `sub_477540` | 在values[0..count]找a1→写selected与output并返回；否则用旧selected | `retail_state_ops25.rs::sub_477540` + 同上测试 | 22→sel1,out22；44→selected保持1,out22 | verified |
| `sub_406FD0` | flag496&4==0或field324!=0→bits1103626240否则1092616192；再转f32+=field724*0.00391 | `retail_state_ops26.rs::sub_406fd0` + `lighting_formula_gates_match_decompile` | (0,0,0)→bits1103626240；(4,0,0)→1092616192；(4,1,0)→1103626240；field724=100断言 | verified |
| `sub_407040` | field672>=20.0→bits1112014848否则1108082688；加field724*0.00391 | `retail_state_ops26.rs::sub_407040` + 同上测试 | threshold20→1112014848；19.99→1108082688；+100断言 | verified |
| `sub_4C19F0` | 读4个未对齐dword高16（=table[idx+1] as i16）；写4全局返回最后 | `retail_state_ops26.rs::sub_4c19f0` + `unaligned_word_and_nested_lookup_match_decompile` | table[0,FFFE,1234,FFFF] idx0/1/2/1→[-2,0x1234,-1,0x1234],ret0x1234 | verified |
| `sub_40A500` | 嵌套8-stride索引：返回(arr40[map98[8i]],arr60[map9c[8i]]) | `retail_state_ops26.rs::sub_40a500` + 同上测试 | map98[0]=2,map9c[0]=1→(22,33) | verified |
| `sub_42C510` | 2个stride2的39项表置-1；返回38 | `retail_state_ops27.rs::sub_42c510` + `pair_arrays_chain_lane_and_bit_ring_match_decompile` | a[0,76]与b[76]=MAX；[1]=0；ret38 | verified |
| `sub_431920` | 沿next[node]直到0，返回最后node索引 | `retail_state_ops27.rs::sub_431920` + 同上测试 | next[4,0,0,0,2]：0→2；4→2 | verified |
| `sub_43C610` | lane由7C4BEC决定；lane存在且flag6!=0→ptr4[lane]否则fallback | `retail_state_ops27.rs::sub_43c610` + 同上测试 | flag1/a1=3→20；flag0→99；a1=0 flag0→99 | verified |
| `sub_4DF600` | ring[prev]与ring[now] OR (1<<a1)，prev=(byte(853B68)-1)&31；返回now&31 | `retail_state_ops27.rs::sub_4df600` + 同上测试 | a1=3,d=5→ring[4]=ring[5]=8,ret5；d0→ring[31]=ring[0]=1 | verified |
| `sub_4DF6E0` | input latch/edge：keys&latched更新；a2=0返回keys!=0；a2!=0且keys≠0且latched=0→latched=FF,true | `retail_state_ops27.rs::sub_4df6e0` + `input_latch_last_zero_magic_and_copy_match_decompile` | 各类latched/keys组合断言；a1≥128→false | verified |
| `sub_4E6BD0` | 240项stride12表找最后一个field0==0→偏移12*i否则None | `retail_state_ops27.rs::sub_4e6bd0` + 同上测试 | idx5/200清零→Some(2400)；再改→Some(60) | verified |
| `sub_52C700` | 非null且magic==1297241171→*a2=*a3=a1返回0；否则1 | `retail_state_ops27.rs::sub_52c700` + 同上测试 | None→1；magic0→1；magic1297241171/ptr7→0且out(7,7) | verified |
| `sub_4CEED0` | 从字节偏移160*a1+32*a2复制4个dword；返回32*a2 | `retail_state_ops27.rs::sub_4ceed0` + 同上测试 | a1=2,a2=3→ret96；src[104]=11,src[107]=44→out[11,0,0,44] | verified |
| `sub_4DF660` | repeat latch：now=ring[853B68&31]，prev=ring[(byte−1)&31]；bit缺失→0；now==prev且counter<=a2→counter++并0；否则→1,counter0 | `retail_state_ops28.rs::sub_4df660` + `repeat_latch_threshold_and_scaled_read_match_decompile` | 4组：present now!=prev→1/c0；now==prev→0/c1；counter1>a2→1/c0；缺bit→0 | verified |
| `sub_497380` | byte11>=0时 while(*a2>0.1){counter++;*a2+=-0.1}; counter%=16；返回0 | `retail_state_ops28.rs::sub_497380` + 同上测试 | value.35/c0→c3,value≈.05；c15→2；byte−1→不变 | verified |
| `sub_4C18C0` | d661A70<=d7C4D24选field412否则1084；abs后*2.24 f32→double | `retail_state_ops28.rs::sub_4c18c0` + 同上测试 | -2→f64(2.0f32*2.24f32)；-3→f64(3.0f32*2.24f32) | verified |
| `sub_494860` | 32项stride17表找首field0==0→偏移17*i否则None | `retail_state_ops28.rs::sub_494860` + `slot_copy_state_init_chain_and_address_select_match_decompile` | idx5清0→Some85；全1→None | verified |
| `sub_492560` | 复制19 dwords a4→a0；旧a0[0]非0作为选中指针否则default；返回(18,selected) | `retail_state_ops28.rs::sub_492560` + 同上测试 | old0=55→(18,55)；old0=0→(18,0xCAFE) | verified |
| `sub_47DC20` | 9个47DC20全局初始化；flag非0还清2个；返回5 | `retail_state_ops28.rs::sub_47dc20` + 同上测试 | 输出(0,0,0,0,0,1,5,1,MAX) | verified |
| `sub_431B20` | 从next[start]起沿next链计数 | `retail_state_ops28.rs::sub_431b20` + 同上测试 | next[1,2,0,0]：start0→2；start2→0 | verified |
| `sub_4CEE80` | a1==2→0x7C3E28否则0x7C3D68+96*(flag==1?a1+1:a1) | `retail_state_ops28.rs::sub_4cee80` + 同上测试 | a1=2→3E28；a1=0/flag1→3DC8；flag0→3D68 | verified |
| `sub_4C30E0` | true except a1=7,8,9 | `retail_state_ops28.rs::sub_4c30e0` + 同上测试 | 0→true；7/8/9→false；10→true | verified |
| `sub_403C50` | 6−a68<=f1476<=a72+7则区间内：f>=7→5CCEA0+=100否则98+=100；否则9C+=100 | `retail_state_ops29.rs::sub_403c50` + `range_reward_counters_match_decompile` | f=10→ga0=100；f=5→g98=100；f=28→g9c=100 | verified |
| `sub_418F60` | 同403C50奖励逻辑 | `retail_state_ops29.rs::sub_418f60` + 同上测试 | a68=1,a72=20,f=27→ga0再+100到200 | verified |
| `sub_410510` | f==6−a68或a72+7→9C+=150；else f>=7→A0+=150 else98+=150 | `retail_state_ops29.rs::sub_410510` + 同上测试 | f=5/27→9C150/300；f=10→A0150；f6→98150 | verified |
| `sub_41EBC0` | v7=word6(0<w<=400)否则6；v6=a3/v7；a2==2且word4−1<=v6→−1否则v6%(word4−1) | `retail_state_ops29.rs::sub_41ebc0` + `modulo_and_elapsed_helpers_match_decompile` | (5,10,0,12)→2；(0,10,0,12)→2；(500,10,1,12)→2；(5,10,2,12)→2；(5,10,2,45)→−1 | verified |
| `sub_41F010` | elapsed/v7%(word4−1)写out_mod、word4−1写out_den；返回0 | `retail_state_ops29.rs::sub_41f010` + 同上测试 | (5,10,12)→(2,9)；word6=0→(2,9) | verified |
| `sub_514C20` | f150>>16==a2−(f148>>16)则copy 0x54C并0，否则1 | `retail_state_ops30.rs::sub_514c20` + `packet_gates_copies_and_flag_clear_match_decompile` | (10<<16,2<<16,12)→copy,ret0；(…13)→ret1且dst不变 | verified |
| `sub_515200` | 同gate copy 0x340并0/1 | `retail_state_ops30.rs::sub_515200` + 同上测试 | match→0x33复制；mismatch→1 | verified |
| `sub_515D70` | 同gate copy 0x340并0/1 | `retail_state_ops30.rs::sub_515d70` + 同上测试 | match→0x33复制 | verified |
| `sub_4FBF40` | word_8264C2==0→0；否则清0返回1 | `retail_state_ops30.rs::sub_4fbf40` + 同上测试 | 0→0；1→清0,ret1；再→0 | verified |
| `sub_48E490` | 大小写不敏感stride3表查找→value否则−1 | `retail_state_ops30.rs::sub_48e490` + `string_table_lookups_match_decompile` | "beta"/"BETA"→22；"delta"→−1 | verified |
| `sub_48E500` | stride4名值表：名匹配且值==a2或1→i否则−1 | `retail_state_ops30.rs::sub_48e500` + 同上测试 | two/a9→−1；two/a3→1；three/a9→2；three/a4→2(value1) | verified |
| `sub_48E600` | stride3值查找→返回name指针；无→None | `retail_state_ops30.rs::sub_48e600` + 同上测试 | 22→Some("beta")；33→None | verified |
| `sub_407AA0` | 写12B包：byte0=a2,byte1=0,word2=a3,word4=a5,byte6=a6,dword8=a4 | `retail_state_ops31.rs::sub_407aa0` + `packet_write_scan_and_strcmp_match_decompile` | 0x11/0x2233/0x44556677/0x8899/0xAA逐偏移断言 | verified |
| `sub_409F60` | i从15且active[8*i]==0循环；value==a2且名不等忽略大小写→out[v7++]=i；返回v7 | `retail_state_ops31.rs::sub_409f60` + 同上测试 | 两个匹配→out[15,16],ret2；大小写同名→0 | verified |
| `sub_474500` | strcmp(a1,a2)符号 | `retail_state_ops31.rs::sub_474500` + 同上测试 | abc/abc→0；abc/abd→−1；abd/abc→1 | verified |
| `sub_471F20` | 链表pop：head为0→0；head=next[head]并返回新head | `retail_state_ops31.rs::sub_471f20` + `list_pop_and_time_adjust_match_decompile` | next[0,2,3,0]：1→2→3→0→0 | verified |
| `sub_4D1240` | field12等于d853A98→改float(d853A98−1)；field8等于d853A9C→改float(d853A9C−1) | `retail_state_ops31.rs::sub_4d1240` + 同上测试 | (5.0,10.0),d10,d5→(4.0,9.0)；再次调用不变 | verified |
| `sub_510A70` | a1非空→*a1=0；然后a2[0]=a2[1]=a1；返回a2 | `retail_state_ops32.rs::sub_510a70` + `list_head_hypot_and_scan_match_decompile` | ptr0x1234/z5→z0,a2=[0x1234,0x1234]；None不写z | verified |
| `sub_501800` | field1268=sign(f1084)*sqrt(f1084²+f1076²) | `retail_state_ops32.rs::sub_501800` + 同上测试 | (3,4)→5.0；(-3,4)→−5.0 | verified |
| `sub_503100` | 逐项present为真扫描words直到67→i否则−1 | `retail_state_ops32.rs::sub_503100` + 同上测试 | [T,T,F]/[10,67]→1；[T,F]/[1,67]→−1 | verified |
| `sub_52F950` | 返回旧d898b34 float bits；d898b34=a1；flag→flt28=(d853a98*0.00234375)f32，否则bits=a1 | `retail_state_ops32.rs::sub_52f950` + `time_scale_and_old_bits_match_decompile` | old2.5→ret2.5,flt.234375,d=1.0 bits；flag0→flt2.0 | verified |
| `sub_47F1C0` | stride5名表(空=null)：a1非0且找到→value否则0 | `retail_state_ops33.rs::sub_47f1c0` + `name_tables_and_list_walks_match_decompile` | beta→20；gamma→0；a1=0→0 | verified |
| `sub_47F250` | 同表查找→name指针否则None | `retail_state_ops33.rs::sub_47f250` + 同上测试 | beta→Some("beta")；gamma→None | verified |
| `sub_47F320` | 查找名→out=a3c[5v],返回a30[5v]；无→0 | `retail_state_ops33.rs::sub_47f320` + 同上测试 | beta→ret77,out88 | verified |
| `sub_488490` | 从head沿next-map走a2次，null早停 | `retail_state_ops33.rs::sub_488490` + 同上测试 | next[0,2,3,0] head1：a2=0→1；1→2；5→0；head0→0 | verified |
| `sub_4884E0` | field216==0→0；否则同488490 walk | `retail_state_ops33.rs::sub_4884e0` + 同上测试 | field216=0→0；1/a2=1→2 | verified |
| `sub_488A90` | 从head沿next走，i==a2或cur=0停；仅i==a2返回cur | `retail_state_ops33.rs::sub_488a90` + 同上测试 | a2=2→3；a2=3→0；a2=1→2 | verified |
| `sub_4DF520` | bit=1<<a1；a2!=0→(~prev&bit&now)!=0；a2=0→(bit&now)!=0 | `retail_state_ops33.rs::sub_4df520` + `bit_gates_and_record_stats_match_decompile` | ring[5]=1010,prev=0010：bit1/now→true；bit0→false；a2=1 bit1→false；bit3→true | verified |
| `sub_4DF590` | 同bit门谓词用于另一ring | `retail_state_ops33.rs::sub_4df590` + 同上测试 | a1=1,a2=0→true | verified |
| `sub_4E6B70` | record存在→out[0..2]=r4,r5,r6；scale=min(510*r0/div,255)；返回1否则0 | `retail_state_ops33.rs::sub_4e6b70` + 同上测试 | r0=100/div100→scale255,out[11,22,33]；r0=10→51；None→0 | verified |
| `sub_4EAD30` | 8槽三谓词：high非负、diag[15i]==i、flags[60i]&2 →计数 | `retail_state_ops33.rs::sub_4ead30` + 同上测试 | i2置flags2且high[5]=false→count1 | verified |
| `sub_4EC990` | 用原始2 dword提x/w/y/h packed半字并做矩形包含判定 | `retail_state_ops33.rs::sub_4ec990` + `rect_scale_vector_and_constants_match_decompile` | a=[(5<<16)|5,(2<<16)|2]，d30=6,d34=6→true；任一阈值5→false | verified |
| `sub_4F0830` | do-while a1次，每stride32的dword+16=a3；返回最后指针索引 | `retail_state_ops33.rs::sub_4f0830` + 同上测试 | a1=2→ret8,buf[4]=buf[12]=0x1234 | verified |
| `sub_4F6850` | flag4!=0时三f32字段各自+=输入*1/64 | `retail_state_ops33.rs::sub_4f6850` + 同上测试 | (1,2,3)+(64,128,192)/64→(2,4,6)；flag0不变 | verified |
| `sub_4FBB50` | a1!=0则遍历i=1..count找values[i]→i否则−1 | `retail_state_ops33.rs::sub_4fbb50` + 同上测试 | 33→2；0→−1；55→−1 | verified |
| `sub_504720` | a4==0或1→*out=1112363332；总是返回1 | `retail_state_ops33.rs::sub_504720` + 同上测试 | a4=0/1→写常量；a4=2→out保持9 | verified |
| `sub_507490` | 9个f32逐项相减 | `retail_state_ops33.rs::sub_507490` + 同上测试 | 1..9减9..1→[-8,-6,-4,-2,0,2,4,6,8] | verified |
| `sub_507550` | 9个f32逐项相加 | `retail_state_ops33.rs::sub_507550` + 同上测试 | 互补项→全10.0 | verified |
| `sub_507610` | 9个f32逐项乘标量a2 | `retail_state_ops33.rs::sub_507610` + 同上测试 | a2=2→末项18.0 | verified |
| `sub_508590` | field20<=49且field16为12或22→v4=-8355585否则-32640；out667=-8355585;out668=v4 | `retail_state_ops33.rs::sub_508590` + 同上测试 | (10,12)/(10,22)→-8355585；(50,12)/(10,13)→-32640 | verified |
| `sub_510570` | count次 dest[idxs[i]+1]=vals[i]；返回count | `retail_state_ops33.rs::sub_510570` + 同上测试 | idx[0,3],vals[11,22]→dest[1]=11,dest[4]=22 | verified |
| `sub_511DF0` | times[36*a1]=elapsed；a2==18或31→values=160否则320；返回144*a1 | `retail_state_ops33.rs::sub_511df0` + 同上测试 | a1=1/a2=18→ret144,(1234,160)；31→160；30→320 | verified |
| `sub_4317D0` | dword四字节反转，写回并返回 | `retail_state_ops34.rs::sub_4317d0` + `byteswap_lane_pointer_and_range_match_decompile` | 0x11223344→0x44332211并写回 | verified |
| `sub_43DED0` | lane由7C4BEC决定；primary[lane]存在→值，else secondary[lane]存在→值，else0 | `retail_state_ops34.rs::sub_43ded0` + 同上测试 | lane1 primaryNone→20；flag0 lane0→10；primary Some(0)→0不回退 | verified |
| `sub_43E1D0` | lane选field248；stride17 lo/hi范围找首个→i否则−1 | `retail_state_ops34.rs::sub_43e1d0` + 同上测试 | fields[5,800],flag1→1；flag0→−1 | verified |
| `sub_418B30` | 3lane：active、age<=7、flag504&0x20、f1772==1→field2052*=0.5, counter−=7；返回2 | `retail_state_ops34.rs::sub_418b30` + `lane_decay_color_table_and_row_stats_match_decompile` | lane0入围：f4→2,c10→3；inactive/age8不变 | verified |
| `sub_444820` | out_int=ints[2i]；out[0]=floats[2i]bits,out1=1056964608,out2=0；flag1→out0^=0x80000000 | `retail_state_ops34.rs::sub_444820` + 同上测试 | idx1 ints77,float2.5→out[0x40200000,1056964608,0]；flag1→符号翻 | verified |
| `sub_453DB0` | 256项：1/f32::from_bits((i<<15)\|0x3F804000)，bits&0x7FFFFF\|0x7E800000；返回末值 | `retail_state_ops34.rs::sub_453db0` + 同上测试 | table[255]==ret且>=0x7E800000 | verified |
| `sub_469050` | kind[70*i]==7计数第a1个→返回high[70*i]否则0 | `retail_state_ops34.rs::sub_469050` + 同上测试 | count3两行：a1=1→200；a1=2→0 | verified |
| `sub_5037C0` | present[i]真则words[10*i]=0，遇null停；返回5*i | `retail_state_ops34.rs::sub_5037c0` + 同上测试 | [T,T,F] →ret10,words[0,10]=0,words20=9 | verified |
| `sub_4EC200` | header[1]=4095,[2]=0,[3]=0,[0]=a2；4096项stride8：+6=931135616,+7=1065352960,+9=0；返回4095 | `retail_state_ops35.rs::sub_4ec200` + `large_table_initialisers_match_decompile` | header(0x1234,4095,0,0)；索引6/7/9及4095行正确，ret4095 | verified |
| `sub_4EC610` | a1[0]=0；1024项：a1[i+8193]=i，8i+3=931135616,4=1065352960,6=0；返回1023 | `retail_state_ops35.rs::sub_4ec610` + 同上测试 | a1[8193]=0,[9216]=1023；采样字段正确，ret1023 | verified |
| `sub_48A8A0` | word100<word98→word100=word98；result=i16(word96)+i16(word98)−1；word100>result→word100=word96+word98−1并返回a1否则返回result | `retail_state_ops35.rs::sub_48a8a0` + `packed_bounds_and_record_init_match_decompile` | 全零→result−1,word100=FFFF,ptr分支；word96=3,98=5→result7,word1005,value分支 | verified |
| `sub_4F24A0` | 112*a2偏移记录：word46/48/50=dword5C397C/4截断；copy20B到+56；flag82651C==2→dword+40=1；返回偏移 | `retail_state_ops35.rs::sub_4f24a0` + 同上测试 | a2=2,d=100→off224,三word25,复制20B；d=−3→word0；flag2→dword40=1 | verified |
| `sub_427320` | flag2/3→delta=(new−prev)*32并更新prev，true；否则table[49a1]+20→other，false | `retail_state_ops36.rs::sub_427320` + `delta_prev_and_packed_screen_mapping_match_decompile` | prev[3..6]=(4,5,6),new(5,6,8)→delta(32,32,64)；flag0→other20 | verified |
| `sub_4C6380` | packet字索引>>16取行；三signed word<<8+row floats*65536取整写out | `retail_state_ops36.rs::sub_4c6380` + 同上测试 | idx1,(3,4,5),row .5→out(33536,33792,34048) | verified |
| `sub_4DF7D0` | 写14个原子状态常量；返回17156 | `retail_state_ops36.rs::sub_4df7d0` + `atom_state_init_and_list_tail_match_decompile` | d3c260,d5422532,d5822276,d7419972,d7818948,d703844,d5c15620,d6816132,d6c16388,d6416644,d8c16900,d8017156,d8817412,d38=0；ret17156 | verified |
| `sub_472200` | 沿next-map找next==0的尾节点；返回(head,last) | `retail_state_ops36.rs::sub_472200` + 同上测试 | next[0,2,3,0]：head1→(1,3)；head2→(2,3) | verified |
| `sub_48E670` | stride3 id表找a2；找到copy280B行到dst[280a1]返回280，否则3*i | `retail_state_ops37.rs::sub_48e670` + `table_copy_and_active_record_scans_match_decompile` | id22→280并0x7A填充；id33→6 | verified |
| `sub_492330` | root非0时从start起kind[70i]非0循环，==3→value[70i]否则0 | `retail_state_ops37.rs::sub_492330` + 同上测试 | start1→777；start2→0；root false→0 | verified |
| `sub_4923B0` | 同scan但start来源72939C+22 | `retail_state_ops37.rs::sub_4923b0` + 同上测试 | start1→777 | verified |
| `sub_49FE20` | text[*a2]==toupper(a1)+9则++a2，遇NUL返回1；否则*a2=0；余返回0 | `retail_state_ops37.rs::sub_49fe20` + `char_progress_and_word_scan_match_decompile` | "J "→1/idx1；"Jx"→0/idx1；"xJ"→0/idx0；"xxxJx"/idx3→0/idx4 | verified |
| `sub_47F0E0` | words[result]=0；flag<=1或word82650c!=0→从start循环找非0，写回start并返回；否则返回result | `retail_state_ops37.rs::sub_47f0e0` + 同上测试 | words3=7,8=9：start0→3；清3→8；flag2不扫描→2；flag2+flag1→8 | verified |
| `sub_439520` | a2<count读record20*a2：a4=三dword(0/4/8)，a3=i16@12；byte19&3==1>>1,==2×2；返回0；越界−1 | `retail_state_ops38.rs::sub_439520` + `record_read_and_color_average_match_decompile` | rec0 dword[11,22,33],word100：flag1→50,flag2→200；a2=2,count2→−1 | verified |
| `sub_439880` | a2==0或field64空→0xFF7F7F7F；否则4个u16索引取表dword按通道平均得RGB，alpha=FF | `retail_state_ops38.rs::sub_439880` + 同上测试 | 表四值→0xFF405060；a2=0/无field64→0xFF7F7F7F | verified |
| `sub_510B20` | a1,a2非0：fe0!=0→*target=a1否则fe0=a1；fe4=a2返回a2；否则0 | `retail_state_ops38.rs::sub_510b20` + `list_push_pop_globals_match_decompile` | 首调(1,2)→fe0=1,fe4=2,target保持99；次调(3,4)→target3,fe4=4 | verified |
| `sub_510C00` | fe4!=0→*target=0；out=[fe0,fe4]；fe4不变 | `retail_state_ops38.rs::sub_510c00` + 同上测试 | [1,4]且target77→target0 | verified |
| `sub_4EFF00` | g98!=0→*target=0；out=[g94,g98] | `retail_state_ops38.rs::sub_4eff00` + 同上测试 | (10,20)→out[10,20],target0；(10,0)→target保持77 | verified |
| `sub_4E9C80` | 3-float向量：len=sqrt(和)；非0→各分量×1/len，返回len;0→返回0.0 | `retail_state_ops39.rs::sub_4e9c80` + `normalize_tuple_selection_max_and_records_match_decompile` | (3,0,4)→len5,归一(.6,0,.8)；零向量→0.0 | verified |
| `sub_510AB0` | 选pair：(a2≠0且a4≠0)→*a3=a4，out=[a2,a5]；a2≠0/a4=0→out=[a2,*a3]；a2=0→[a4,a5] | `retail_state_ops39.rs::sub_510ab0` + 同上测试 | (1,7,2,3)→out[1,3],a3=2；(1,7,0,3)→[1,7]；a2=0→[2,3] | verified |
| `sub_511F40` | while a2<600且a3>0取table[16a2+a1]最大值 | `retail_state_ops39.rs::sub_511f40` + 同上测试 | row598=55/599=44：start598→55；599→44；600→0 | verified |
| `sub_518B50` | 8个112B记录：compare dword@56==a1；field@40≠0→Some(i)否则None | `retail_state_ops39.rs::sub_518b50` + 同上测试 | rec3 key0x1234/field1→Some3；field0→None | verified |
| `sub_518FA0` | a3=0→690=0；a3≤1→690=0,68c=0；a3==2→688=0；其它不变；返回a3 | `retail_state_ops39.rs::sub_518fa0` + `flags_rectangle_copy_sparse_and_interval_match_decompile` | 四分支(0→690),(1→690/68c),(2→688),(3→不变)断言 | verified |
| `sub_519740` | a2,a4=0；a1>count→(640,480)否则entries stride10的[0],[1]写a3,a5 | `retail_state_ops39.rs::sub_519740` + 同上测试 | a1=1→(0,11,0,22)；a1=3>2→a3=640,a5=480 | verified |
| `sub_519FA0` | a1[0]→a2,a1[1]→a4,a1[2]→a3；返回a1[3] | `retail_state_ops39.rs::sub_519fa0` + 同上测试 | [10,20,30,40]→o2=10,o3=30,o4=20,ret40 | verified |
| `sub_51A030` | a1[4]→a2,a1[5]→a4,a1[6]→a3；返回a1[7] | `retail_state_ops39.rs::sub_51a030` + 同上测试 | [10..80]→o2=50,o3=70,o4=60,ret80 | verified |
| `sub_522370` | i<count+1：每stride13844的dword+12和+16清0；返回count+1 | `retail_state_ops39.rs::sub_522370` + 同上测试 | count1→ret2；两行[12..19]皆0，行内20保持9 | verified |
| `sub_52B360` | result[150]=now；151..=158清0；168=0 | `retail_state_ops39.rs::sub_52b360` + 同上测试 | now=0x1234；151..158全0，168=0，149=9 | verified |
| `sub_52C4A0` | flag>1时count内任一fields[28i]≠0→1否则0；flag≤1→0 | `retail_state_ops39.rs::sub_52c4a0` + 同上测试 | flag1→0；flag2/count2（第2行非0但未扫）→0；count3→1 | verified |
| `sub_52C760` | 非平凡区间谓词：a1≤a2则a3∈[a1,a2)为1；a1>a2则a3<a1且≥a2为0，其余1 | `retail_state_ops39.rs::sub_52c760` + 同上测试 | (1,5)：1/4→1,5→0；(5,2)：1→1,4/3→0 | verified |
| `sub_52C980` | u8 index>=field12→0；record=74 dword stride；a2≠rec[0]或rec[1]=0→0；否则返回296*idx+base | `retail_state_ops39.rs::sub_52c980` + `records_tables_compare_bank_and_misc_match_decompile` | a2=2,base1000,rec[1]=1→1592；rec[1]=0→0；idx3/field1→0 | verified |
| `sub_52CAA0` | stride3 dword表：(*v0&mask)==v1→v2；否则−2 | `retail_state_ops39.rs::sub_52caa0` + 同上测试 | mask0110→77；mask0011/count1→−2 | verified |
| `sub_535480` | a1>=0→*a2=words[10a1],*a3=dwords[5a1]；else 0/0 | `retail_state_ops39.rs::sub_535480` + 同上测试 | a1=1,dws[5]=0xCAFE→(0,0xCAFE)；−1→(0,0) | verified |
| `sub_539E10` | flag7C3D50==1→75否则90；7C3D5C≠0→+15 | `retail_state_ops39.rs::sub_539e10` + 同上测试 | (0,0)→90；(1,0)→75；(0,1)→105；(1,1)→90 | verified |
| `sub_53D000` | 4字节逐个比较，a1较大→−1，较小→1，全等0 | `retail_state_ops39.rs::sub_53d000` + 同上测试 | abcd/abcd→0；abce→−1；abcc→1 | verified |
| `sub_53D570` | bank选（a1==1 base450 dwords）；50行stride9 dword1==value→i否则−1 | `retail_state_ops39.rs::sub_53d570` + 同上测试 | bank1 row2匹配→2；bank0→−1 | verified |
| `sub_53DCD0` | copy50×36=1800B a2→result；返回49 | `retail_state_ops40.rs::sub_53dcd0` + `bulk_copy_percent_table_and_count_match_decompile` | i%256模式1800B整段相等，ret49 | verified |
| `sub_542EF0` | denom≠0且a1≠0→100*a1/denom写table[a2]并返回；else写0返回a2 | `retail_state_ops40.rs::sub_542ef0` + 同上测试 | (5,10,a2=1)→50；denom0→ret2,table2=0；a1=0→ret3 | verified |
| `sub_54A130` | 32个dword中非0计数 | `retail_state_ops40.rs::sub_54a130` + 同上测试 | idx0/5/31非0→3 | verified |
| `sub_54D5C0` | 8项表找a1首个匹配→清零返回4*i；无→32 | `retail_state_ops40.rs::sub_54d5c0` + 同上测试 | idx3=77→ret12并清0；再调用→32 | verified |
| `sub_5529A0` | 两2×u16：高字相等比低字差，否则高字差 | `retail_state_ops40.rs::sub_5529a0` + `pair_compare_rounding_copy_and_cube_match_decompile` | [5,2]/[3,2]→2；[5,9]/[3,2]→7 | verified |
| `sub_55B130` | v2=max(a1,a2)；>=256→256；否则最小2^i(i从5)≥v2 | `retail_state_ops40.rs::sub_55b130` + 同上测试 | (0,0)→32；100→128；256→256；300→256 | verified |
| `sub_55C850` | 从src[a1]复制a2个dword到out；返回a2 | `retail_state_ops40.rs::sub_55c850` + 同上测试 | a1=1,a2=2,src[10,20,30,40]→out[20,30],ret2 | verified |
| `sub_55FE30` | result=a2³；写result个-1到out；返回0 | `retail_state_ops40.rs::sub_55fe30` + 同上测试 | a2=2→8个−1，idx8保持9，ret0 | verified |
| `sub_563BD0` | a1>=64→−8；active[3a1]==0→−8；flags[12a1]!=0→−18；else0 | `retail_state_ops40.rs::sub_563bd0` + `status_flags_state_add_and_id_lookup_match_decompile` | a1=1/active→0；flag→−18；a1=2→−8；64→−8 | verified |
| `sub_563D2C` | 字段18/21/23/29/32总相加；字段25旧值非0才加 | `retail_state_ops40.rs::sub_563d2c` + 同上测试 | a25旧0→保持0，其余(3,3,3,3,3)；旧1→6 | verified |
| `sub_564AF0` | count>0时bytes[4+i]找a1→1否则0 | `retail_state_ops40.rs::sub_564af0` + 同上测试 | 0x22/count3→1；0x44→0；count0→0 | verified |
| `sub_564F18` | a1<0→−8；idx=a1&31；active[100idx+12]!=0且ids[25idx]==a1→idx否则−8 | `retail_state_ops40.rs::sub_564f18` + 同上测试 | idx2激活→2；id不匹配或a1−1→−8 | verified |
| `sub_542F50` | v4=(comparators[a1]==1)；v4!=old[a1]或dirty[a1]!=0→count次清bytes[9600a1+12i]；old=v4返回 | `retail_state_ops41.rs::sub_542f50` + `row_flags_block_fill_and_packet_check_match_decompile` | 首次清3槽old=1；改bytes[9600]=9再调不清保持9 | verified |
| `sub_556840` | 8块×8 dword=value，块起点stride a2 dword | `retail_state_ops41.rs::sub_556840` + 同上测试 | a2=10,value0x1234：out[0,7,10,77]=常量，[8]=0 | verified |
| `sub_558030` | packet u16@0==1且u16@2∈{2238,65535}→true | `retail_state_ops41.rs::sub_558030` + 同上测试 | 2238→true；FFFF→true；7→false | verified |
| `sub_55B270` | a3个nibble查16项u32表→字节：16*(byte3>>4)\|\(byte1>>4) | `retail_state_ops41.rs::sub_55b270` + `nibble_and_color_conversions_match_decompile` | table1=12345678/table2=ABCDEF12,src21→out[0x15,0xAE,0,0],ret0 | verified |
| `sub_55B300` | a3个nibble查表→u16：byte0>>4\|(byte1>>4)<<4\|(byte2>>4)<<8\|(byte3>>4)<<12 | `retail_state_ops41.rs::sub_55b300` + 同上测试 | 4 nibble→words[0x1357,0xACE1,0,0],ret4 | verified |
| `sub_560982` | 双输出 packed 7-bit color：v5=(0x7F0000&(src1>>8))\|((v3<<8)&7F000000)\|(src1&7F7F) | `retail_state_ops41.rs::sub_560982` + 同上测试 | src[01020304,05060708]→out[01010304,02030506] | verified |
| `sub_560A7C` | 每对dword：v5=2x−(x>>2&1F1F1F1F)+269488144；输出(v5<<24)或((v5>>24)&FF)或(v5&FFFF00) | `retail_state_ops41.rs::sub_560a7c` + 同上测试 | 两dword→[0x17141612,0x1E1B1D19] | verified |
| `sub_561714` | 从start读字节到NUL或result==limit为止，返回长度 | `retail_state_ops41.rs::sub_561714` + `string_scans_and_id_scan_match_decompile` | "abc " limit10→3；limit2→2；start1→2 | verified |
| `sub_561FBC` | 原地ASCII大写至NUL；返回处理数 | `retail_state_ops41.rs::sub_561fbc` + 同上测试 | b"aBc z"→b"ABC z"，返回3 | verified |
| `sub_563D88` | 从start递增(跳过0)找未占用id：32槽active&&ids==v0碰撞；无→v0 | `retail_state_ops41.rs::sub_563d88` + 同上测试 | active0/1占id1/2→3；start254→wrap1 | verified |
| `sub_566400` | 12B记录：dword0=FFFFFFFF;word4=0;byte6=0;byte7=127;byte8=64;byte9..11=0；返回0 | `retail_state_ops42.rs::sub_566400` + `strings_and_record_init_match_decompile` | 全字段逐字节(FF,FF,FF,FF,0,0,0,127,64,0,0,0) | verified |
| `sub_566A8C` | 最多copy a1字节，遇NUL停；返回copy数 | `retail_state_ops42.rs::sub_566a8c` + 同上测试 | count5 "ab xx"→3；count2 "abc"→2 | verified |
| `sub_566AAC` | 原地lowercase到NUL；返回长度 | `retail_state_ops42.rs::sub_566aac` + 同上测试 | "AbC "→"abc "，ret3 | verified |
| `sub_566AC0` | 原地uppercase到NUL；返回长度 | `retail_state_ops42.rs::sub_566ac0` + 同上测试 | "aBc "→"ABC "，ret3 | verified |
| `sub_568110` | a1对f32相加写dest；返回4*a1 | `retail_state_ops42.rs::sub_568110` + `row_sum_64bit_and_words_match_decompile` | [1,2,3,4,5,6]→[3,7,11],ret12 | verified |
| `sub_568900` | 64位加法(lo/hi)返回(lo,hi) | `retail_state_ops42.rs::sub_568900` + 同上测试 | FFFFFFFF+1→(0,1)；0x12345678/9+0x11111111/8→(0x23456789,17) | verified |
| `sub_568AE0` | 64位二进制补码取负 | `retail_state_ops42.rs::sub_568ae0` + 同上测试 | (1,0)→(FFFFFFFF,FFFFFFFF)；(0,0)→(0,0) | verified |
| `sub_56A870` | ASCII hex字符→0..15；非法16 | `retail_state_ops42.rs::sub_56a870` + 同上测试 | 9→9；A→10；f→15；g→16 | verified |
| `sub_56B7D0` | copy a3个u16从src到out；返回a3 | `retail_state_ops42.rs::sub_56b7d0` + 同上测试 | [10,20,30]→同值，ret3 | verified |
| `sub_56B8C0` | 4dword行→u16：((d0>>4)\|(d1>>4)<<4\|(d2>>4)<<8\|(d3>>4)<<12) | `retail_state_ops42.rs::sub_56b8c0` + 同上测试 | [0x10,0x20,0x30,0x40]→0x4321 | verified |
| `sub_570190` | 从src偏移8的5个dword连续copy到out；返回1 | `retail_state_ops42.rs::sub_570190` + 同上测试 | [1..5,6]→out[1..5],ret1 | verified |
| `sub_574A60` | CRC表更新：初值64490；i=table[(b^i)&FF]^(i>>8)，遍历data | `retail_state_ops42.rs::sub_574a60` + `crc_wrap_colors_scale_and_float_copy_match_decompile` | 空→64490；零表一字节0→0xFB | verified |
| `sub_576C00` | result=(a2\|(a1&0x80))；result<a1则+128 | `retail_state_ops42.rs::sub_576c00` + 同上测试 | (0x80,0x7F)→0xFF；(0x100,0)→128 | verified |
| `sub_579E24` | 两色重复填充：d0,1=(a2<<24)\|(a2&FFFF)<<8；d2,3=a3同上 | `retail_state_ops42.rs::sub_579e24` + 同上测试 | a2=12,a3=34→[12001200,12001200,34003400,34003400] | verified |
| `sub_579F24` | 单色双填充：(a3<<24)\|(a2&FFFF)<<8 | `retail_state_ops42.rs::sub_579f24` + 同上测试 | a2=12,a3=34→[34001200,34001200] | verified |
| `sub_579FF4` | 同579E24两色重复填充 | `retail_state_ops42.rs::sub_579ff4` + 同上测试 | 输出同[12001200,12001200,34003400,34003400] | verified |
| `sub_57A0F4` | 同579F24单色双填充 | `retail_state_ops42.rs::sub_57a0f4` + 同上测试 | 输出[34001200,34001200] | verified |
| `sub_57C7C0` | result==64→a3=a4=a2；>64→(a2*(127-result))>>6写a4；<64→(a2*result)>>6写a3；返回值 | `retail_state_ops42.rs::sub_57c7c0` + 同上测试 | 64/100→(100,100),ret64；100/64→(64,27),ret27；32/64→(32,64),ret32 | verified |
| `sub_586458` | copy a3个f32；返回a3 | `retail_state_ops42.rs::sub_586458` + 同上测试 | [1,2,3]→同值，ret3 | verified |
| `sub_56B700` | 每u32：>=0x40000000且非0→((u8)>>3)+((in&F80000)>>9)+((in&F800)>>6)+0x8000写u16；else0 | `retail_state_ops43.rs::sub_56b700` + `five_bit_conversions_match_decompile` | FFFFFFFF→FFFF；00FFFFFF→0；40000000→8000 | verified |
| `sub_56B760` | 同公式但无高bit门（非0即算） | `retail_state_ops43.rs::sub_56b760` + 同上测试 | 00FFFFFF→FFFF；0→0 | verified |
| `sub_56B800` | ≥40000000→((in&FC00)>>5)+((u8)>>3)+((in&F80000)>>8)；u16为0则置1；else0 | `retail_state_ops43.rs::sub_56b800` + 同上测试 | 40000000→1；FFFFFFFF→FFFF；ret FFFF | verified |
| `sub_56B860` | 无门：result=(in>>3)&1F；out=((in&FC00)>>5)+result+((in&F80000)>>8)；返回蓝分量 | `retail_state_ops43.rs::sub_56b860` + 同上测试 | FFFFFFFF→FFFF；0→0；单值返回31 | verified |
| `sub_56B9B0` | 同上565和保留输入高8位alpha：out=gray\|in&FF000000 | `retail_state_ops43.rs::sub_56b9b0` + 同上测试 | FFFFFFFF→FF00FFFF；FF000000→FF000000 | verified |
| `sub_56BA60` | 每u16→3字节：8*(v&1F),4*((v>>5)&3F),8*(v>>11) | `retail_state_ops43.rs::sub_56ba60` + `byte_channel_conversions_match_decompile` | FFFF→[F8,FC,F8]；返回F8 | verified |
| `sub_56BAF0` | 每4B组copy前3字节丢掉第4 | `retail_state_ops43.rs::sub_56baf0` + 同上测试 | [1..8]→[1,2,3,5,6,7] | verified |
| `sub_56BCD0` | RGB555 word+byte3 alpha→XRGB：8*(R)+alpha<<24+((word>>10)&1F)<<19+((word>>5)&1F)<<11 | `retail_state_ops43.rs::sub_56bcd0` + 同上测试 | word0x0C41/alphaAB→0xAB181008 | verified |
| `sub_56BD50` | word6bitG变体：8*(word&1F)+(word>>5&3F)<<10+alpha<<24+(word>>11)<<19 | `retail_state_ops43.rs::sub_56bd50` + 同上测试 | word0x1841/alphaAB→0xAB180808 | verified |
| `sub_56BDD0` | 3字节RGB→0xFFRRGGBB | `retail_state_ops43.rs::sub_56bdd0` + 同上测试 | [11,22,33]→0xFF332211 | verified |
| `sub_5687A0` | 32步恢复除法(64位(a2:a1)/a3)返回商 | `retail_state_ops44.rs::sub_5687a0` + `division_table_map_and_list_walk_match_decompile` | (100,0,7)→14；(FFFFFFFF,1,2)→−1(0xFFFFFFFF)；(50,0,100)→0 | verified |
| `sub_568DAE` | do-while至少1次：a3字节经表映射为dword；返回迭代数 | `retail_state_ops44.rs::sub_568dae` + 同上测试 | [1,2,3],a3=3→out[3,6,9],ret3；a3=0→1次,out12 | verified |
| `sub_56DDB0` | 沿链表next走并每次--a2，到−1时break返回当前；空0 | `retail_state_ops44.rs::sub_56ddb0` + 同上测试 | next[0,2,3,0] head1：a2=0/1/2/3→1/2/3/0 | verified |
| `sub_57C5C0` | r=−128..127填table[u8(r)]=(int)(r*256.0)；返回128 | `retail_state_ops44.rs::sub_57c5c0` + `signed_table_and_filters_match_decompile` | t0=0,t128=−32768,t255=−256,t127=32512,ret128 | verified |
| `sub_551C60` | 字节filter：遇0跳过并同时递增目标；非0copy；至count耗尽返回源偏移 | `retail_state_ops44.rs::sub_551c60` + 同上测试 | [0,5,0,6],count4,dst初9→[9,5,9,6,…],ret4 | verified |
| `sub_551CE0` | dword filter：高8位为0跳过；非0copy；返回源偏移 | `retail_state_ops44.rs::sub_551ce0` + 同上测试 | 两非零dword→dst[1,3]写入,ret4；[0,x] count2→ret2,dst0保持9 | verified |
| `sub_5686B0` | 两个u32的64位乘积返回(lo,hi) | `retail_state_ops45.rs::sub_5686b0` + `product_and_period_formula_match_decompile` | 0x12345678*0x9ABCDEF0→(0x242D2080,0x0B00EA4E)；FFFF*FFFF→(1,FFFFFFFE) | verified |
| `sub_57A1B0` | v2=((x+y*(a2−1))>>16)+1；result=signed(hi)+v2（flag0再+1）；byte16=((x+a2y)>>16)−v2；返回(result,byte16) | `retail_state_ops45.rs::sub_57a1b0` + 同上测试 | x0,y10000,a2=2→(2,0)/(3,0)；hiFD→FFFFFFFF；y8000,a2=3→(2,255) | verified |
| `sub_4F43F0` | a2≠0→result[13..22]=±source[41..50]（0..2/6..8负）返回13；else纯copy返回0 | `retail_state_ops45.rs::sub_4f43f0` + `matrix_negate_copy_and_word_bounds_match_decompile` | flag1→[-1,-2,-3,4,5,6,-7,-8,-9]；flag0→v13=1,v19=7,v21=9 | verified |
| `sub_4F44C0` | 同上但写到result[82..91]，返回82 | `retail_state_ops45.rs::sub_4f44c0` + 同上测试 | flag1→9值带符号写82；flag0→v82=1 | verified |
| `sub_4B30D0` | v5=i16(word94+(a3−(field36>>16))/denom)；word104>v5→word92=v5并若cb返回1；否则0 | `retail_state_ops45.rs::sub_4b30d0` + 同上测试 | (1,64<<16,164,25,10)→w92=5,cb0→0/cb1→1；word104=5不写→0 | verified |
| `sub_4A4E40` | present时out1=words[idx+17],out2=words[idx+33] | `retail_state_ops45.rs::sub_4a4e40` + 同上测试 | idx5,words22=−7,words38=9→(−7,9) | verified |
| `sub_4AB680` | byte118!=0xFF→a2否则result指针值 | `retail_state_ops46.rs::sub_4ab680` + `pointer_choice_table_scan_and_limit_match_decompile` | 0xFE→11；0xFF→22 | verified |
| `sub_4FC9D0` | 返回off5BD2DC[a1]表项 | `retail_state_ops46.rs::sub_4fc9d0` + 同上测试 | [100,200,300] a1=1→200 | verified |
| `sub_5225D0` | count内找flags[i]==0→Some(objects[i])否则None | `retail_state_ops46.rs::sub_5225d0` + 同上测试 | flags[1]=0/obj200→Some200；只扫count1→None | verified |
| `sub_4FE7A0` | field376*1184>1084且b1107>4→b1107=4,b1106=3；总返回a2 | `retail_state_ops46.rs::sub_4fe7a0` + 同上测试 | 10*2>15,9→(4,3),ret77；再调用不变(4,9)；20阈值不触发 | verified |
| `sub_56BA10` | 每字节索引palette四字节项，输出前三字节到3B；返回最后byte0 | `retail_state_ops46.rs::sub_56ba10` + `palette_byte_triple_map_matches_decompile` | pal1/2→6B [11,22,33,44,55,66]，ret44；单输入ret11 | verified |
| `sub_57A500` | period/budget公式（同57A1B0数学）：返回(result,byte18) | `retail_state_ops47.rs::sub_57a500` + `period_formula_variants_match_decompile` | y10000,a2=2→(2,0)；y8000,a2=3,hiFD,flag1→(FFFFFFFF,255) | verified |
| `sub_57A8F0` | 同period公式另一变体 | `retail_state_ops47.rs::sub_57a8f0` + 同上测试 | y10000→(2,0) | verified |
| `sub_57AC70` | 同period公式另一偏移变体 | `retail_state_ops47.rs::sub_57ac70` + 同上测试 | y10000→(2,0)；hiFD/flag1→(FFFFFFFF,255) | verified |
| `sub_57B950` | 同period公式另一偏移变体 | `retail_state_ops47.rs::sub_57b950` + 同上测试 | y10000→(2,0)；hiFD/flag1→(FFFFFFFF,255) | verified |
| `sub_57BD80` | 同period公式另一变体 | `retail_state_ops47.rs::sub_57bd80` + 同上测试 | y10000→(2,0) | verified |
| `sub_49AA50` | flag72B3E4!=0且a1<=10，val=words[a1+2]∈[0,limit]→804*val+base+4否则0 | `retail_state_ops47.rs::sub_49aa50` + `range_index_matches_decompile` | val3,limit5,base1000→3416；flag0/a1=11/limit2/val−1→0 | verified |
| `sub_570750` | result=base+a1；写store并返回 | `retail_state_ops48.rs::sub_570750` + `add_popcount_copy_and_period_results_match_decompile` | base100+a1=5→105，store=105 | verified |
| `sub_570790` | popcount循环 | `retail_state_ops48.rs::sub_570790` + 同上测试 | 0→0；0xF0F0→8 | verified |
| `sub_571B00` | 指针存在→copy0x34B到dst并返回1否则0 | `retail_state_ops48.rs::sub_571b00` + 同上测试 | 存在→52字节0x5A,ret1；不存在→0 | verified |
| `sub_577970` | 三字节各(255*b+32)/63→8bit | `retail_state_ops48.rs::sub_577970` + `channel_scalers_match_decompile` | [0,63,32,63,63,63]→[0,255,130,255,255,255] ret255 | verified |
| `sub_577A70` | 每字节(63*b+128)/255 | `retail_state_ops48.rs::sub_577a70` + 同上测试 | [0,255,128]→[0,63,32],ret32 | verified |
| `sub_577B30` | 4B BGRA→RGB6反向通道量化 | `retail_state_ops48.rs::sub_577b30` + 同上测试 | [10,20,30,40]→[7,5,2],ret2 | verified |
| `sub_57A200` | v2=((x+y*(a2−1))>>16)+1；flag15==0则+2；减 signed_hi11 | `retail_state_ops48.rs::sub_57a200` + `add_popcount_copy_and_period_results_match_decompile` | flag1/0→2/3；hi0xFE(signed−2)→4 | verified |
| `sub_57A550` | 同公式，flag17/hi13偏移变体 | `retail_state_ops48.rs::sub_57a550` + 同上测试 | y10000,a2=2→2 | verified |
| `sub_57A940` | 同公式，flag17/hi13另一变体 | `retail_state_ops48.rs::sub_57a940` + 同上测试 | →2 | verified |
| `sub_57ACC0` | 同公式，flag21/hi17变体 | `retail_state_ops48.rs::sub_57acc0` + 同上测试 | →2 | verified |
| `sub_57B9A0` | 同公式，flag29/hi25变体 | `retail_state_ops48.rs::sub_57b9a0` + 同上测试 | →2 | verified |
| `sub_57BDD0` | 同公式，flag21/hi17另一变体 | `retail_state_ops48.rs::sub_57bdd0` + 同上测试 | →2 | verified |
| `sub_57B6D5` | y<10000→((x+(a2−1)y)>>16)+1−sub；>10000→((x+a2y)>>16)−sub；=→a2 | `retail_state_ops48.rs::sub_57b6d5` + 同上测试 | y10000→2；y8000→1；y20000/sub1→3 | verified |
| `sub_57B825` | 同piecewise预算使用a1[4]减数 | `retail_state_ops48.rs::sub_57b825` + 同上测试 | y20000/sub1→3；y8000→1 | verified |
| `sub_57C3F0` | 13×16 f32表：v4=(i32(j*0x10000000)>>16)>>i，写索引i*16+j+1；返回832 | `retail_state_ops49.rs::sub_57c3f0` + `fixed_point_tables_match_decompile` | f1=0,f2=4096,f16=−4096,f17=0,f18=2048,f208=−1;ret832 | verified |
| `sub_57C43C` | 同表转int并<<8 | `retail_state_ops49.rs::sub_57c43c` + 同上测试 | d2=4096<<8,d16=−4096<<8,d18=2048<<8,d208=−256,ret832 | verified |
| `sub_57CC40` | code==123→high；否则v2=table 的 code&7F 项（15→16），v3=high*v2；0x40类(+15)&~F否则(+7)&~7；>>3 | `retail_state_ops49.rs::sub_57cc40` + 同上测试 | 0x40/0x10 high2→4；123→−5；0x42/high5/table66=3→2 | verified |
| `sub_4E58F0` | unlink双向链节点a2：头尾更新、邻居prev/next更新、count−−、dirty=1 | `retail_state_ops49.rs::sub_4e58f0` + `list_unlink_and_saturated_sums_match_decompile` | 删除中节点2→count2,dirty1,node1.next=3,node3.prev=1；删head1→head2,node2.prev0 | verified |
| `sub_57B290` | a1对signed16饱和相加写u16 | `retail_state_ops49.rs::sub_57b290` + 同上测试 | 30000+30000→32767；−30000−30000→0x8000；1+2→3 | verified |
| `sub_57B0B0` | 同饱和和^0x8000后取高字节 | `retail_state_ops49.rs::sub_57b0b0` + 同上测试 | 三组输出[FF,00,80] | verified |
| `sub_487AA0` | b0|=1, b1|=0x81；若两flag非0→b0&=~1,b1&=0x7E；返回0 | `retail_state_ops50.rs::sub_487aa0` + `flags_bounds_and_cross_product_match_decompile` | 无flag→(0x11,0xA1)；两flag→(0x10,0x20) | verified |
| `sub_48A830` | word100<word98→word98=word100；result=i16(w96)+i16(w98)−1；i16(w100)>result→word98=word100−word96+1并返回它 | `retail_state_ops50.rs::sub_48a830` + 同上测试 | w100=10/98=5/96=3→ret8,word98=8；5/5/10→ret14,98保持5 | verified |
| `sub_439F10` | (a2f8−b8)*(a1x−b0) < (a1z−b8)*(a2f0−b0)→8否则2 | `retail_state_ops50.rs::sub_439f10` + 同上测试 | 左25<右50→8；改a1z6→左25<10假→2 | verified |
| `sub_41B0A0` | out=target_pos−self_pos；f2088=target_f2072 | `retail_state_ops50.rs::sub_41b0a0` + `vectors_packet_and_selector_match_decompile` | target(4,6,9)−self(1,2,3)→(3,4,6)；f55 | verified |
| `sub_41B1D0` | 行pos三项减self字段8/12/16→out | `retail_state_ops50.rs::sub_41b1d0` + 同上测试 | 同向量→(3,4,6) | verified |
| `sub_41B250` | 同41B1D0另一地址副本 | `retail_state_ops50.rs::sub_41b250` + 同上测试 | →(3,4,6) | verified |
| `sub_407B10` | 20B事件包：byte0=a2,1=0,word2=a6,word4=a7,byte6=a8,dword8=a4,12=a3,16=a5 | `retail_state_ops50.rs::sub_407b10` + 同上测试 | 前7字节及三dword逐偏移断言 | verified |
| `sub_4721B0` | 与510AB0相同的pair选择；a3可能写入a4 | `retail_state_ops50.rs::sub_4721b0` + 同上测试 | (1,7,2,3)→[1,3],a3=2；a4=0→[1,2] | verified |
| `sub_471F90` | 弹出head.next；head空→0；next空→head=0返回0；否则head=next返回next | `retail_state_ops50.rs::sub_471f90` + `list_pop_pool_table_and_index_pop_match_decompile` | next[0,2,0]：head1→2；再→0,head0 | verified |
| `sub_407F30` | 3步：v1=seed*state;state=u16(v1);out[39i+12]=((30*((v1&FFFF00)>>8))>>16<<6)+320+time；out0=2 | `retail_state_ops50.rs::sub_407f30` + 同上测试 | seed3/state5→state135,last135,out0=2,out12/51/90=1320 | verified |
| `sub_409FE0` | 从head沿next走a1−1次；中途0→0；否则head=next[v3],next[v3]=0，返回旧head | `retail_state_ops50.rs::sub_409fe0` + 同上测试 | head1,a1=2,next1=2,next2=3→ret1,head3,next2=0；a1=5→0 | verified |
| `sub_40A0C0` | 固定池pop：非空→out0,1=node0,1；head=node2；node2=free_head；free_head=idx；返回1；空→0/0/0 | `retail_state_ops50.rs::sub_40a0c0` + 同上测试 | node1=[11,22,0]→out(11,22),head0,free1,ret1；再→0 | verified |
| `sub_4C6480` | out0=a6,out1=a5；out[2..4]=((point-row)*65536)>>8 per axis | `retail_state_ops51.rs::sub_4c6480` + `coordinate_row_record_init_and_lerp_match_decompile` | a6−2→FFFE,a5=7；delta(3,4,4)→(768,1024,1024) | verified |
| `sub_4CE520` | 24dword记录：0=1,1=0,18=1065353216,19=1；2..17=1但6=0；20=1,21=2,22=flag?3:1,23=0 | `retail_state_ops51.rs::sub_4ce520` + 同上测试 | flag1→(1,0,1065353216,1),(2..5=1),6=0,7=1,17=1,(20,21,22,23)=(1,2,3,0)；flag0→22=1 | verified |
| `sub_4FF580` | byte1102=2,1107=2,1103=0；17个列出的dword清0 | `retail_state_ops51.rs::sub_4ff580` + 同上测试 | bytes正确；720..724与1296..1300全0；1304..1308保持9 | verified |
| `sub_506CA0` | a6[0..4]=lerp(a1,a2,a5)；a7[0..3]=lerp(a4,a3,a5) | `retail_state_ops51.rs::sub_506ca0` + 同上测试 | a5=.25→a6[2,3,4,5],a7[13,23,33] | verified |
| `sub_518CD0` | copy NUL终止标签至dst；stored=a4,flag=1；返回a4 | `retail_state_ops51.rs::sub_518cd0` + `label_copy_packed_color_and_scale_match_decompile` | "abc "/a4=7→dstabc0,stored7,flag1,ret7 | verified |
| `sub_524B90` | 6字节packed RGB→3 float（/65536），byte0..2符号位翻转符号 | `retail_state_ops51.rs::sub_524b90` + 同上测试 | src[0x81,0,0,2,3,4]→[-1.0078125,.01171875,.015625]；正符号相同 | verified |
| `sub_5381F0` | RGB字节缩放：a2=256恒等；64特殊移位和；否则各通道a2*b/256，alpha保留 | `retail_state_ops51.rs::sub_5381f0` + 同上测试 | 0x804060A0：256→本身；128→0x80203050；64→0x80101828 | verified |
| `sub_549C20` | 20B记录init：dword0=FFFFFFFF；byte4=FF,5=60,6=127,7=64,8=127,9=64,10=127,11=0；word12=4096,16=18=0；返回0 | `retail_state_ops52.rs::sub_549c20` + `struct_init_interpolation_and_key_map_match_decompile` | 关键字节序列与14..16保持9逐项断言 | verified |
| `sub_54B360` | a1项：result=(src>>16)+i16(low)；out=(float)result；返回最后result | `retail_state_ops52.rs::sub_54b360` + 同上测试 | src[0x10002,0x20004]→out[3.0,6.0],ret6 | verified |
| `sub_54E660` | a1非0且窗口匹配：v6=(HIWORD(a5)&0x7F)可经map；v6非42/54→keys[v6]=0；42/54→两flag=0；返回0 | `retail_state_ops52.rs::sub_54e660` + 同上测试 | key5→keys5=0；key42→a=b=0；窗口不匹配不写；map3=42→flag0 | verified |
| `sub_54753E` | 写6个dword：a1−231928234；base=a1−2010044695；base+1039382086/+2127666611/+369367188；a1+1876900708并返回 | `retail_state_ops52.rs::sub_54753e` + `constant_derivations_match_decompile` | a1=1e9逐项u32 wrapping相等，ret=out5 | verified |
| `sub_445380` | 写16个字体/UTF全局dword常量并返回1063172178 | `retail_state_ops53.rs::sub_445380` + `font_constants_and_slack_update_match_decompile` | idx0=1065353216,idx1=−1121724662u32,idx4=1.0bits,idx6=700,idx7=175,idx11=1063172178,idx15=1092616192,ret1063172178 | verified |
| `sub_56190C` | flag30&8==0且byte22==48：left=field4−field32−field36−v1..v4；left>0→field36=field4−field32−v1..v4；返回field36 | `retail_state_ops53.rs::sub_56190c` + 同上测试 | (0,48,100,10,20,5×4)→70；flag8/byte49/left负→保持20/20/80 | verified |
| `sub_5605D0` | a2次stride3：读p−1..p+2的u32>>8，写回p,p+1与高字到p+2（恒等）；返回最后高字 | `retail_state_ops53.rs::sub_5605d0` + `three_byte_stepping_helper_matches_decompile` | [AA,11..77] start1,a2=2→ret0x66且缓冲不变；1..6→ret6不变 | verified |
| `sub_510350` | 写out40=g70,36=g6c,52=g48,48=g3c,44=g54；v2=Σdenom；非0→100*Σnum/v2写byte37并返回，否则byte37=100 | `retail_state_ops54.rs::sub_510350` + `stats_percent_and_insert_order_match_decompile` | denom(10,20,30)/num(20,30,40)→ret150,out37=150,out40=100,out44=77,out48=66,out52=55；denom0→out37=100 | verified |
| `sub_519300` | 先count++，按a3(priority)升序插入record[priority,a2,a4,...]；返回a4 | `retail_state_ops54.rs::sub_519300` + 同上测试 | 插入(30,100,7)→rec0=(30,100,7)；插(20,200,8)→rec0=(20,200,8),rec1=(30,100,7)；插(40,300,9)→rec2=(40,300,9) | verified |
| `sub_54DD30` | ring[write]=(a1<<16)或(a2<<8)或a3；write=(old+1)%cap；若read==write则read=(read+1)%cap | `retail_state_ops54.rs::sub_54dd30` + `ring_alpha_and_bitset_match_decompile` | cap4/w3/read0：写0x1234ABCD，read1/write0；再写0x11112233→read2/write1 | verified |
| `sub_554F50` | 每ARGB：alpha=v>>24；R/G/B各(alpha*c+128)/255，alpha保留 | `retail_state_ops54.rs::sub_554f50` + 同上测试 | 0x80408040→0x80204020(ret32)；0xFF000000→0xFF000000(ret0) | verified |
| `sub_56A048` | 清32B bitset；每字节v（到NUL或93停）置bits[v>>3]\|=mask[v&7]；返回终止索引 | `retail_state_ops54.rs::sub_56a048` + 同上测试 | "AB] "→bits8=0b110,ret3；"Z "→bits11=4,ret1 | verified |
| `sub_418FE0` | 2.0−(double)f68*f56 > v2 或 (double)f72*f60−2.0 < v2 | `retail_state_ops55.rs::sub_418fe0` + `timing_predicates_and_activity_gate_match_decompile` | (0,0,0,0,1)→true；(1,1,3,1,1)两不成立→false；(10,1,0,0,0)→true | verified |
| `sub_4041E0` | lo=6−f68,hi=f72+7；lo>f1476或hi<f1476→true；byte5假→false；否则比较f1480/1484及lo/hi==f1476 | `retail_state_ops55.rs::sub_4041e0` + 同上测试 | (0,0,6,6,6,false)→false/gate true→true；slot5→true；(5,0,4,4,4,true)→false | verified |
| `sub_401530` | byte504&1!=0、field684!=3（及!=4重复门）、ptr存在、now>v14且(v11>0x40000000或v12!=0或v9!=0)→1否则0 | `retail_state_ops55.rs::sub_401530` + 同上测试 | 五行分支：1/0/0/0/0；v12=1→1 | verified |
| `sub_49DFC0` | 用a4对24bit颜色的低3字节线性插值，每通道double运算后取int再拼RGB | `retail_state_ops55.rs::sub_49dfc0` + `color_interpolation_and_path_slash_match_decompile` | 0与0x010203 @0.5→0x000101；同色→原值；a4=0→a1 | verified |
| `sub_4A0540` | 若路径为空或末尾非反斜线，补`\`和NUL；返回0 | `retail_state_ops55.rs::sub_4a0540` + 同上测试 | "abc "→"abc\ "；已有\不变；空→"\ " | verified |
| `sub_58812C` | bits>>=a2,count−=a2；若count<8→bits\|=(next<<count),count+=8,ptr+=1 | `retail_state_ops56.rs::sub_58812c` + `bit_refill_filter_and_resolution_score_match_decompile` | 初bits0b1011/count3/ptr0,a2=2→ptr1,count9,bits=(0xCA<<1)\ | 2；再a2=4→ptr2,count13,bits0xAB9 | verified |
| `sub_58832C` | 54-tap in-place对称滤波(±1,±3,±5,系数.59738597/−.11459156/.01803268)，step2 | `retail_state_ops56.rs::sub_58832c` + 同上测试 | 全1/center5：buf5=1.00165418,buf6=1，buf111=1.00165418(容差1e−6) | verified |
| `sub_54CBF0` | v0=(u8+7)&0xF8；score=v0*dx*dy/8+18；若v0==8再+768 | `retail_state_ops56.rs::sub_54cbf0` + 同上测试 | (0,10,20)→18；(1,10,20)→986；(240,10,20)→6018 | verified |
| `sub_54A740` | 16项stride4 dword表查a1：命中清0返回16*i；否则256 | `retail_state_ops57.rs::sub_54a740` + `slot_search_and_byte_filters_match_decompile` | t[8]=77→32并清0；再查→256 | verified |
| `sub_551C40` | 字节filter跳过0xFF；副本前进3格/命中copy；返回消费数 | `retail_state_ops57.rs::sub_551c40` + 同上测试 | [FF,5,FF,6],count4,dst9→[9,5,9,6…],ret4 | verified |
| `sub_551C90` | 三字节块filter：24bit值0则跳过；非0copy并前进3 | `retail_state_ops57.rs::sub_551c90` + 同上测试 | 2块非0/2块0 count4→dst[1..3]=1,2,3等，ret0x060504 | verified |
| `sub_554FF0` | ARGB888→RGB555：r=(63*byte1+128)/255→×32；g类似31<<11；b31；alpha原高字节保留 | `retail_state_ops57.rs::sub_554ff0` + `rgb555_mode_and_format_scale_match_decompile` | FFFFFFFF→FF00FFFF；FF000000→FF000000 | verified |
| `sub_563A90` | dword表首0→0；否则扫stride3条目首个0→i否则−9 | `retail_state_ops57.rs::sub_563a90` + 同上测试 | all1→−9；t3=0→1；t0=0→0 | verified |
| `sub_565298` | flag位优先级8→v410&1024，2→v408&512，4→v40c&512，1→v404&256；返回0 | `retail_state_ops57.rs::sub_565298` + 同上测试 | 0不写；8→(10,1024)；2→(20,512)；4→(30,512)；1→(40,256)；10选8 | verified |
| `sub_5665D0` | v2=(a1[1]&3)*a1[0]；v3=a1[1]&FFFC；12→136*v2>>8；16→51*v2>>8；其他v3==0→512；8→保留低8 | `retail_state_ops57.rs::sub_5665d0` + 同上测试 | [200,9]→200；[200,13]→106；[100,17]→19；[100,2]→400；[100,21]/a2=100→39 | verified |
| `sub_54BB10` | a1个xyz经3×3矩阵a4变换：out0=x*m0+y*m3+z*m6等；返回3a1 | `retail_state_ops57.rs::sub_54bb10` + `matrix_transform_matches_decompile` | src(1,2,3),diag(1,2,3)→(1,4,9),ret3 | verified |
| `sub_54CF60` | 从count−1倒序匹配keys；命中返回base+offsets[k]否则0（重复key取高位） | `retail_state_ops58.rs::sub_54cf60` + `record_search_and_pattern_copy_match_decompile` | keys[10,20,30] offs[100,200,300] base1000/key20→1200；99→0；count0→0；重复5→1020 | verified |
| `sub_54CFA0` | 同上另一副本 | `retail_state_ops58.rs::sub_54cfa0` + 同上测试 | key30→1300 | verified |
| `sub_556950` | 8行stride8*a4，每行8个第4n字节加a5写dst偏移2+4k；返回64a4 | `retail_state_ops58.rs::sub_556950` + 同上测试 | a4=1,a5=12,src0..99→dst2=12,6=16,30=40,34=20,62=48,ret64 | verified |
| `sub_54C3A0` | 沿节点dword的>>8步长行走；低字节111→返回off+8；步长0→None | `retail_state_ops58.rs::sub_54c3a0` + `tag_walk_matches_decompile` | off0 dword0x0C41→off12，低111→Some20；首节点111→Some8；全0→None | verified |
| `sub_55C800` | 从调色板项a1起a2项，每项4B取[b2,b1,b0]写3B；返回a2 | `retail_state_ops59.rs::sub_55c800` + `palette_triple_and_bit_refill_match_decompile` | pal项1=AA BB CC/2=11 22 33→out[CC,BB,AA,33,22,11],ret2 | verified |
| `sub_5567B0` | 16位bit buffer：v1=count−consume；if v1<16→取word，bits=(w<<(16−v1))\|bits<<consume,count=v1+16,ptr++；否则bits<<=consume,count−=consume；返回ptr新值/consume | `retail_state_ops59.rs::sub_5567b0` + 同上测试 | 初0/consume0→ptr1,count16,bitsABCD0000；再consume8→ptr2,count24,bitsCD123400 | verified |
| `sub_4A5140` | 五个bit门及byte504匹配→任一不满足返0；bit0x20且field684==a3→0；否则1 | `retail_state_ops59.rs::sub_4a5140` + `flag_predicate_matches_decompile` | mask0→1；4/byte0→0,4/byte2→1；8/0→0,8/4→1；1/2→0；2/4→0；10/f4→1,f3→0；20/f4→0,f3→1 | verified |
| `sub_469940` | 四个偏移8 float取最小值；>9→0；≤6→2；其余1 | `retail_state_ops60.rs::sub_469940` + `depth_class_and_occupancy_match_decompile` | min7→1；min9.1→0；min6→2；min6.1→1 | verified |
| `sub_477590` | flag1→38槽低字节0且i<limit→0，否则1；flag0→19槽任一低字节0→0否则1 | `retail_state_ops60.rs::sub_477590` + 同上测试 | flag1 a38[3]=0x100,limit5→0；limit2→1；flag0 a19[10]=0x200→0；原a19→1 | verified |
| `sub_489C70` | v2=f12>>16越界→−1；f88>>16+v2<a2→−1；v6=v2，byte11&2==0则+v5[4]；a2−v6≥0→除divisor否则−1 | `retail_state_ops60.rs::sub_489c70` + `segment_lookup_and_string_interning_match_decompile` | (2<<16,10<<16,a2=8,byte11=2,1,3)→2；byte11=0→1；a2=1/13→−1；v5f4=20→−1 | verified |
| `sub_489D20` | low<=a2<=high+low；从low按len+1步进；a2>v7且v7+len>a2→index；无→−1 | `retail_state_ops60.rs::sub_489d20` + 同上测试 | lens[3,4]：a2=4→0；a2=8→1；a2=5→−1；high3/a2=8→−1 | verified |
| `sub_48E570` | len(s)+1+used<0x10000→在pool[used]写s与NUL，used+=len+1，返回Some(used旧)；否则None | `retail_state_ops60.rs::sub_48e570` + 同上测试 | abc→Some0,used4,buf3=0；z→Some4,used6；used65532+abc→None且不变 | verified |
| `sub_46F960` | byte11>=0且count88≠0：*a2>1/rate则counter++并减步长循环；counter%=count88；跨回绕门+flags可置0/count−1及byte8|=0x80；返回0 | `retail_state_ops60.rs::sub_46f960` + `timer_accumulate_and_wrap_flags_match_decompile` | rate2/a21.4/c0→counter2,a2.4；c4/flag40→counter0；flag70→counter4,byte8=80；byte11=80→不变 | verified |
| `sub_4406C0` | v3乘3×3矩阵M→v6/v7/v8，加p0三项写out；返回result指针 | `retail_state_ops61.rs::sub_4406c0` + `matrix_add_and_tint_clamp_match_decompile` | v(1,2,3),M=I,p(10,20,30)→out(11,22,33) | verified |
| `sub_47A650` | 整数tint数学：a6=a2*(255−a3)/255；v6=a1/2；v8=v6*a3/255+v6；a5=...clamp到[v6−v6*a3/255,v8]；返回夹后a5 | `retail_state_ops61.rs::sub_47a650` + 同上测试 | (100,50,100,100)→(54,30)；(100,50,0,100)→(50,50)；(100,50,255,100)→(60,0)；(100,50,100,0)→(69,30)；(101,50,64,128)→(49,37) | verified |
| `sub_445E90` | flag!=0→cursor0返回1；否则24项zeros=0,colorsA=-10526817；v4=cursor+1,colorsB[v4]=-14737569；cursor=v4%24返回它 | `retail_state_ops61.rs::sub_445e90` + `color_slot_resets_match_decompile` | cursor0→ret1,cursor1,zeros0,colorA常量,colorsB1=−14737569；flag1→cursor0且数组保持9 | verified |
| `sub_445FC0` | flag!=0→cursor0返回1；否则zeros清零,colorsA[cursor]=colorsB[24−cursor]=-13684865；cursor=(cursor+1)%12返回 | `retail_state_ops61.rs::sub_445fc0` + 同上测试 | cursor3→ret4,cursor4,ca3=c,cb21=c,zeros全0；flag1→cursor0 | verified |
| `sub_492490` | count内名表stride12 stricmp匹配→48*i否则None | `retail_state_ops62.rs::sub_492490` + `name_table_lookup_matches_decompile` | names[0,12,24]=alpha/beta/gamma：beta/BETA→Some48；alpha→Some0；count0/未知→None | verified |
| `sub_4E89B0` | 1-based keys/vals升序插入：v5=vals[count+1]；从count倒移所有a1<=keys[i]的槽；写keys[i+1]=a1,vals[i+1]=v5；count++返回v5 | `retail_state_ops62.rs::sub_4e89b0` + `keyed_insertion_matches_decompile` | c0插入5(vals1=100)→ret100,keys1=5；插3→(3,0,5,100)；插4→keys(3,4,5),vals(0,7,100) | verified |
| `sub_41BB30` | flag1448\|=8；deadline=now+64；mode 0→1,1→2,其他→0；返回mode | `retail_state_ops63.rs::sub_41bb30` + `mode_cycle_wrap_range_and_ramp_match_decompile` | now100→mode1,flag8,deadline164；再→2；再→0 | verified |
| `sub_41BBC0` | flag&8且now>deadline→flag&=~8；mode1→0、2→1；否则不变 | `retail_state_ops63.rs::sub_41bbc0` + 同上测试 | now=100/deadline100不变；101时(0,1)；mode1→0 | verified |
| `sub_41D960` | 循环区间：v3=a3+a2按a3符号/period规整到v4；v4>=a2→a2≤a1≤v4；否则a1≥a2或a1≤v4 | `retail_state_ops63.rs::sub_41d960` + 同上测试 | 全period100：95→1、5→1、50→0；(15,10,20)→1；负a3 case等 | verified |
| `sub_42C5E0` | a1==8/9→min(127*a3/655360,127)；否则mirror[a1]==a2→cache[a1]；否则计算、存cache并返回 | `retail_state_ops63.rs::sub_42c5e0` + 同上测试 | mirror1=7/cache1=55：a2=7→55；a3=65536→12写cache；1310720→127；a1=8→127 | verified |
| `sub_42E5A0` | selector12且248范围652..696→三>7选83否则82；selector12(1229..1264)/16(1339..1371)且1476>5选83否则82；其他max(82,83) | `retail_state_ops63.rs::sub_42e5a0` + `selector_and_lane_ratio_match_decompile` | 652/8→83；652/7→82；1229/6→83；1264/5→82；1339/6→83；其他max | verified |
| `sub_43C150` | first≠0→1.0；否则lane选primary或secondary；field84绝对值位0→1.0否则其float值 | `retail_state_ops63.rs::sub_43c150` + 同上测试 | first1→1.0；None/S3.5→3.5；primary2.5→2.5；±0→1.0；−2.5→−2.5 | verified |
| `sub_410450` | 6−row68==f1476或row72+7==f1476或byte1449&1→2052=0否则1093664768；flag7c4cf0≠0与field1364≠0各XOR byte2055^0x80 | `retail_state_ops64.rs::sub_410450` + `timing_field_gate_and_xor_flags_match_decompile` | row68=6→0；不满足→1093664768且flag→0x80；两flag→0；row72+7==f1476→0；byte1449&1→0 | verified |
| `sub_4175F0` | delta=|field1720−field244|；≥2或|high2042|≤2或|f2080|≥0.44703→latch now/field244；返回field1716+8<now | `retail_state_ops64.rs::sub_4175f0` + `latch_condition_and_return_window_match_decompile` | 不更新case→ret1且字段不变；high1/|f2080|.5/负.5/delta2→更新返回0；旧latch+8<now→1 | verified |
| `sub_438F10` | 点与row0距离起，i=4步4<rowcount取最小平方距离；返回最近row index | `retail_state_ops64.rs::sub_438f10` + `nearest_checkpoint_row_matches_decompile` | 点0：row0→0；点2.1→row4；长度4仅row0→0 | verified |
| `sub_40A040` | 从free_head弹node；obj_head空→设它，否则沿node[2]走到尾并挂上；v7填[a2,a1,0]，free_head=旧next；返回v7 | `retail_state_ops65.rs::sub_40a040` + `pool_allocate_append_and_reset_match_decompile` | free2→obj2,free3,node2=[11,10,0],ret2；再分配3→obj2,free0,node2[2]=3,node3=[13,12,0],ret3 | verified |
| `sub_40A1A0` | 两32项池：pool1全项[0,0,next]；pool2写[0,保持field1,next]；next=i+1或末项0；返回31 | `retail_state_ops65.rs::sub_40a1a0` + 同上测试 | p1[0]=[0,0,1],p1[30][2]=31,p1[31][2]=0；p2[0]=[0,9,1],p2[31]=[0,9,0] | verified |
| `sub_416FE0` | byte1918&2→byte1449|=2/&=~2；abs(f2036)≥2.23515→f2052=f2036，条件flag!=((byte1449&2)==0)且f2052>0→f2100=0；否则f2052=阈值、flag!=field1448&0x200→byte2055^=80、high2042≤0或byte1449&2==0→f2100=0；否则1 | `retail_state_ops65.rs::sub_416fe0` + `threshold_gate_flags_match_decompile` | 三阈值分支及flags五组：f2100 0/1、f2052±3或2.23515、byte2055=0x80 | verified |
| `sub_40BB50` | byte1110≠0且byte1448&0x10==0→byte1732 bit0x10取反；f1772=0/1；byte1448\|=0x10；byte1110==0→清byte1448 bit | `retail_state_ops66.rs::sub_40bb50` + `toggle_and_fade_speed_match_decompile` | 1→(1448=10,1732=10,f=1)；再call不变；清1448再call→(10,0,0)；0→清bit | verified |
| `sub_40D550` | byte1105!=0xFF或2052有非符号位或abs(a2)≥0.5→byte1105=FF、v3=v396，byte504&0x20/1084<0各×2，byte505&2→×3返回；f2084非零且a2≤−5→返回v3否则byte1105=0；初始条件false→0.0 | `retail_state_ops66.rs::sub_40d550` + 同上测试 | 0.1→0.0；1.0/f2084=1→10且byte=0；flags→120；−6→10且byteFF | verified |
| `sub_41B110` | out=target_pos8 + 0.4*target_vec20 − self_pos8；f2088=target2072 | `retail_state_ops66.rs::sub_41b110` + `velocity_relative_vector_and_table_index_match_decompile` | tv(1,2,3),tp(10,20,30),sp(1,2,3)→(9.4,18.8,28.2)；f=77 | verified |
| `sub_41CCE0` | a2≥0→v6=7,v4=row60,v2=a2−.5v4；否则v6=6,v4=row56,v2=.5v4+a2；v5=v2*table[int(4v4)]；result=trunc(v5)+v6 clamp0..13 | `retail_state_ops66.rs::sub_41cce0` + 同上测试 | a2=10→13；3→9；−3.5→3；−20→0 | verified |
| `sub_42E820` | flag≠0：shadow_a=mirror_a,result=mirror_b,mirror_a=0,shadow_b=mirror_b,mirror_b=0,flag=0；否则 mirror_a=shadow_a,result=shadow_b,flag=1,mirror_b=shadow_b | `retail_state_ops67.rs::sub_42e820` + `shadow_toggle_and_chain_cost_match_decompile` | (flag1,ma10,mb20)→ret20,(0,0,0,10,20)；再toggle→(1,10,20),ret20 | verified |
| `sub_431D40` | magic!=1112098630→0；否则16+Σ(strlen(name)+9)沿chain名 | `retail_state_ops67.rs::sub_431d40` + 同上测试 | ["ab","cde"]→39；magic1→0；空→16 | verified |
| `sub_431DA0` | 沿chain累加后继node field32；任一0→0 | `retail_state_ops67.rs::sub_431da0` + 同上测试 | sizes[10,20]→30；[10,0,5]→0；空→0 | verified |
| `sub_439D60` | 从row start=8*a2起，count内逐行平方距离取最小；返回row index | `retail_state_ops67.rs::sub_439d60` + `group_nearest_row_matches_decompile` | start0/count3：点2.1→1、点0→0；start3/count3点5.1→4；count1→0 | verified |
| `sub_406F40` | ptr存在时byte496&4→field672=target2084；否则global>5→1.0；否则target2084+20.0；ptr空→0.0 | `retail_state_ops68.rs::sub_406f40` + `cached_field_and_member_removal_match_decompile` | 空ptr→0；byte4→5.0；global6→1.0；global5→25.0 | verified |
| `sub_401AA0` | 找首个==a1项，之后左移一项；count−−并末槽清0（未找到仅丢末项）；返回新count | `retail_state_ops68.rs::sub_401aa0` + 同上测试 | [5,7,9,4]/a1=7→count3,[5,9,4,0]；a1=99→[5,7,9,0]；[5,7]/a1=5→[7,0] | verified |
| `sub_41A180` | 特殊byte504&1/flag0/mode16/294<f248<361→counter8c−=40；否则若7−rowA68>f1476或rowA72+6<f1476，且self窗口覆盖：f1476≥7→8c+=40否则94+=40 | `retail_state_ops68.rs::sub_41a180` + `counter_windows_match_decompile` | 特殊→(60,50)；f1476=7覆盖→(140,50)；5覆盖→(100,90)；未覆盖/flag≠0→不变 | verified |
| `sub_47FE40` | switch字符集合：space/#/(/)/*/comma/−/./0..9→1，其余0 | `retail_state_ops69.rs::sub_47fe40` + `token_class_and_list_remove_match_decompile` | 19个允许字符全1；abc/:_+全0 | verified |
| `sub_4720B0` | 单链移除：head==node→head=next[node]返回node；否则找pred使next[pred]==node→next[pred]=next[node]返回pred；未找到→0 | `retail_state_ops69.rs::sub_4720b0` + 同上测试 | 链1→2→3：删2→ret1,next1=3；删head1→ret1,head3；删5→0,head不变；1→2删2→next1=0 | verified |
| `sub_47F060` | 名表忽略大小写匹配→flags&2!=0；未匹配→false | `retail_state_ops69.rs::sub_47f060` + 同上测试 | entries alpha2/beta1：ALPHA→true；beta→false；gamma→false | verified |
| `sub_56070C` | 输入ARGB：v5=ta[b0],v6=tb[b3],v7=tc[b1],v8=v7+v5+tb[b2]；low=Σ(t540[s1&1FF],t9c8[(s1&FF800)>>11],t9ee[s1>>23])，high同用v8；输出low低16\|high高16 | `retail_state_ops70.rs::sub_56070c` + `palette_indexed_color_kernels_match_decompile` | 表样本/0x04030201：s1=6000→low7，v8=8000→high0x10014，result0x00010007 | verified |
| `sub_5607DF` | 同两套通道和，但out每像素写2个dword（first=low完整和，second=high完整和），返回last high | `retail_state_ops70.rs::sub_5607df` + 同上测试 | 同输入→out[7,0x10014],ret0x10014 | verified |
| `sub_5608A6` | 每像素v6=a+b wrap,v7=(v6>>1)&7F7F7F7F,取byte查ta/tb/tc；v9=tc[b1]+ta[b0],v10=v9+tb[b3],v11=v9+tb[b2]；out0/1为两通道和，返回last | `retail_state_ops70.rs::sub_5608a6` + 同上测试 | 两项相同0x04030201→v7同，out[7,0x10014],ret0x10014 | verified |
| `sub_4F1500` | a2组4B：a3≠0左旋[1,2,3,0]；否右旋[3,0,1,2]；返回a2 | `retail_state_ops71.rs::sub_4f1500` + `rotate_initializer_and_float_flip_match_decompile` | [1,2,3,4]：a3真→[2,3,4,1],ret1；假→[4,1,2,3] | verified |
| `sub_4F48D0` | 字段初始化：列出的dword清0，128=1.0bits，468/472=1，420/422清0，432/436/440=0（dump常数），136=0，4=1，5=0，140=0；返回原buf | `retail_state_ops71.rs::sub_4f48d0` + 同上测试 | 初始9缓冲：0保持9，各清零偏移、128 bits=1065353216、468/472=1、4/5=1/0、返回同ptr | verified |
| `sub_506890` | 四个signed16：diffs/sums平方和各>>14算术；lhs>rhs则a2四lane取负并返None（原指针）；否则Some(lhs) | `retail_state_ops71.rs::sub_506890` + `signed16_direction_flip_matches_decompile` | [100,200,300,400] vs负同值→全翻正；a2=0→Some(0)且不变；[1000,0..] vs−500→flip500 | verified |
| `sub_506FB0` | 四个f32 diff/sum平方和；diff>sum则a2四lane符位^0x80000000 | `retail_state_ops71.rs::sub_506fb0` + `rotate_initializer_and_float_flip_match_decompile` | a1(1,2,3,4),a2(−1×4)→(1×4)；a2=0不变 | verified |
| `sub_473710` | a2 view链接：ptr8=a2、word4=*(u16*)(a2+958)、ptr12=a2+960；返回1 | `retail_state_ops72.rs::sub_473710` + `view_link_and_numeric_cache_reset_match_decompile` | a2=1000/word0xBEEF→state(0xBEEF,1000,1960),ret1 | verified |
| `sub_525100` | 两元素各数组清零（arr_b仅偶数下标0,2）、十个标量清0、d2b4=100000；返回1 | `retail_state_ops72.rs::sub_525100` + 同上测试 | 初始9：arr_a[0,0],arr_b[0,9,0,9],arr_c/d[0,0],标量0,d2b4=100000,ret1 | verified |
| `sub_500E60` | v1=1.442695040888963407*((a1−0.5)*−12.56636)；返回f32(1−0.8/(2^v1+1))（x87 FPREM/FSCALE/F2XM1语义） | `retail_state_ops73.rs::sub_500e60` + `sigmoid_and_next_prime_match_decompile` | a1=.5→.6；1→.20149118；0→.99850882；−1→.99999999（1e−6） | verified |
| `sub_57C9F0` | i=ceil((double)a1*a2)；从2试除，非质数i++直到j==i；返回该质数 | `retail_state_ops73.rs::sub_57c9f0` + 同上测试 | (10.1,1)→11；(14,1)→17；(14,2)→29；(2,1)→2 | verified |
| `sub_459EE0` | 3×3仿射M·(a3,a4,a5)+c；a1[38]/[36]/[37]绝对界检查失败→None；成功输出plain(a2)=[a4a13+a3a16+a5a19…]三项与second(a2)=[a13a36a4+a2+a16a37a3+a19a38a5…]三项 | `retail_state_ops74.rs::sub_459ee0` + `affine_inverse_variants_match_decompile` | M=diag(2,3,4),c(1,2,3),a3=1,a4=2,a5=3→[27,33,39,550,680,810] | verified |
| `sub_45A210` | 同仿射但以a2做界；通过时输出−plain(a1)三项与second(a1)三项 | `retail_state_ops74.rs::sub_45a210` + 同上测试 | 同输入→[−27,−33,−39,550,680,810]；a2[36]=2.5→None | verified |
| `sub_45A550` | a1做界；通过只写second(a2)三项 | `retail_state_ops74.rs::sub_45a550` + 同上测试 | →[550,680,810]；a1[38]=14或−14界失败→None | verified |
| `sub_45A7E0` | a2做界；通过只写second(a1)三项 | `retail_state_ops74.rs::sub_45a7e0` + 同上测试 | →[550,680,810]；a2[36]=2.5→None | verified |
| `sub_4318E0` | 从start取next=v4；若v4==0或needle与node[v4]名stricmp==0→返回v4；否则继续v4 | `retail_state_ops75.rs::sub_4318e0` + `successor_and_predecessor_name_lookup_match_decompile` | 链0→1alpha→2beta→3gamma→0：alpha→1,beta→2,gamma→3,delta→0 | verified |
| `sub_4319C0` | 当前a2；看next[a2]；若next==0或needle==node[next]名→返回当前a2；否则走到next | `retail_state_ops75.rs::sub_4319c0` + 同上测试 | alpha→0,beta→1,gamma→2,delta→3 | verified |
| `sub_502900` | byte1109≠0：abs1084≤1且<1且byte1107==1→×0.5；abs>1，field224∈{1,2}×0.9985否则×0.9995 | `retail_state_ops75.rs::sub_502900` + `velocity_damping_match_decompile` | 禁用不变；0.5→0.25；−0.5→−0.25；byte1107=0不变；1.0不变；±2分别→2×0.9985/−2×0.9985；field224=3→2×0.9995 | verified |
| `sub_4E99D0` | canonical NaN(bits\|sign==FFC00000)→0；bits≤1.0bits：负数→ceil(abs(x))+x、非负原样；bits>1.0bits→x−floor(x) | `retail_state_ops76.rs::sub_4e99d0` + `fractional_wrap_rounding_matches_decompile` | ±NAN→+0；1.2→.2；2.9→.9；−1.2→.8；−0.2→.8；−2.5→.5；.5/1.0原样 | verified |
| `sub_4FE020` | 条件(mode0/2、a2≠0、504&0x20==0、last<now、bit1→field684≠3/4、byte1107≠1)通过：v3=95*field376/100；field1248>v3→field1404+=a2*(field1248/v3)*0.03125返回true，否则false | `retail_state_ops76.rs::sub_4fe020` + `velocity_gate_update_matches_decompile` | (0,2,0,100,50,0,0,100,100)→1.065789、true；8种单条件失效→false且不变；mode2/neg a2/bit1 f6845→true且降 | verified |
| `sub_453E60` | 六参写4字段两套（68=a1,6C=a3,70=a2,74=a4；78=a1,7C=a3,80=a2,84=a4）；FA0=1.0bits；90=a6,94=a5；清零slots[8i]共70；返回69 | `retail_state_ops77.rs::sub_453e60` + `settings_and_gated_copy_match_decompile` | params1..6→两套字段(1,3,2,4)；88/8C/90/94=(6,5,6,5)；FA0=1.0bits；slots8i全0、邻槽保持9；ret69 | verified |
| `sub_4EAF00` | gate word==0→copy 40B src→dst，flag=1；否则无操作（临界区不建模） | `retail_state_ops77.rs::sub_4eaf00` + 同上测试 | gate1→dst保持11/flag0；gate0→dst全AB/flag1 | verified |
| `sub_52A120` | 1-based keys/vals插入：v4=vals[count+1]；从count倒移a2<=keys[i]；写keys[i+1]=a2、vals[i+1]=v4；count++并返回新count | `retail_state_ops78.rs::sub_52a120` + `keyed_insertion_with_sentinel_value_matches_decompile` | c0/vals1=100插5→(count1,key1=5,val1=100)；插3→keys(3,5),vals(0,100)；插4→keys(3,4,5),vals(0,7,100) | verified |
| `sub_568A50` | 有符号64位值((i64)a3<<32\|a2)算术右移a4；返[low,high] i32 | `retail_state_ops79.rs::sub_568a50` + `sixty_four_bit_shifts_match_decompile` | 1<<32 >>4→[10000000h,0]；>>32→[1,0]；>>36→0；−2^32 >>31→[−2,−1]；>>32→[−1,−1]；>>0保留两word | verified |
| `sub_568B40` | 32位源左移进64位：a2≥32→[0,a1<<(a2−32)]；0<a2<32→[a1<<a2,a1>>(32−a2)算术]；0→i64 sign extend | `retail_state_ops79.rs::sub_568b40` + 同上测试 | 1<<4→[16,0]；1<<32→[0,1]；−1<<1→[−2,−1]；0x12345678 shift0→[原值,0] | verified |
| `sub_566170` | gate字节9EF370非0→i16(entry+8)−i16(entry+14)−1；否则−10 | `retail_state_ops79.rs::sub_566170` + `timer_entry_remaining_match_decompile` | gate0→−10；entry(10,3)→6；entry(10,−3)→12 | verified |
| `sub_567C80` | i=4096；a1≥1200则−1200/i×2；a1≤−1200则i>>=1/a1+=1200；v2=(13981*a1)>>16；v2<−255钳至−255；v2<0用table[256+v2]且>>9；v2≥0用table[v2]且>>8；均(u8+256)*i | `retail_state_ops80.rs::sub_567c80` + `sine_like_table_scale_matches_decompile` | t0=1,t128=2,t127=3：a1=0→4112；1200→8224；−1200→2056；602→4128；−600→2064 | verified |
| `sub_568EC4` | a4个u16输出，每对word组成dword x：y=((x&1F001F)<<10)\|(x&83E083E0)\|((x&7C007C00)>>10)；奇数剩1 word单独同式16bit | `retail_state_ops80.rs::sub_568ec4` + `bitfield_swizzle_nibble_and_packed0555_match_decompile` | [0x5678,0x1234]→x=0x12345678→[0x6275,0x5224]；奇数[0x1234]→0x5224且第二word保持FFFF | verified |
| `sub_56B5E0` | a3个输出：偶索引src[i/2]&F，奇索引src[i/2]>>4；返回a3 | `retail_state_ops80.rs::sub_56b5e0` + 同上测试 | src[AB,CD] a3=4→[B,A,D,C]；a3=3→[B,A,D]，第4字节保持C | verified |
| `sub_56BBC0` | 每u16：==sentinel→out0；否则((x>>5)&3F)<<10 \| (i16(x)>>11)<<19 \| FF000000 \| 8*(x&1F) | `retail_state_ops80.rs::sub_56bbc0` + 同上测试 | sentinel0：0x1234→FF1044A0；0→0；FFFF→FFF8FCF8；8000→FF800000 | verified |
| `sub_56AF80` | cf4=a2,cf8=result,result[1]=0,da11330=result+a2*4,result[0]=a2−2；返回result指针 | `retail_state_ops81.rs::sub_56af80` + `arena_header_and_occupancy_scan_match_decompile` | a2=4/base1000：result[0]=2,[1]=0；state(4,1000,1016)；ret1000 | verified |
| `sub_5695D0` | a_count<b_count→0；a_count==0→1；前a_count个dword遇到0→0，全非0→1 | `retail_state_ops81.rs::sub_5695d0` + 同上测试 | (2,3)→0；(0,0)→1；(3,2)数组[1,2,0,4]→0，[1,2,3,4]→1，[0,2,3]→0 | verified |
| `sub_5704F0` | 数字0-9→0-9；转小写后a-i/j-r/s-z三区间→v−87；其他→37 | `retail_state_ops82.rs::sub_5704f0` + `hex_digit_and_varint_match_decompile` | 0→0,9→9,a→10,f→15,i→18,j→19,z→35,A→10,G→16,@→37 | verified |
| `sub_570A40` | r<field132−1扫描field80掩码首个空闲位；置位，v6=100r；copy92B a2→v6+136；v6+228=stamp,v6+232=r；返回r；无空→0 | `retail_state_ops82.rs::sub_570a40` + `slot_allocator_copy_and_stamp_match_decompile` | count4/mask1→r1,mask3,payload236..328,stamp328,index332；再→r2,mask7,stamp428,index432；maskF→0不变 | verified |
| `sub_582910` | 大端a2字节累积i=byte+(i<<8)（wrapping）；a2==1且>127→−256；2且>7FFF→−10000；3且>7FFFFF→−1000000；返回i | `retail_state_ops82.rs::sub_582910` + 同上测试 | FF→−1,7F→127,8000→−32768,7FFF→32767,800000→−8388608,FFFFFFFF→−1 | verified |
| `sub_587654` | pos≥limit→−1；v4=pos,v5=limit,pos+=a2；v4+a2<v5→copy a2<<shift；否则copy (v5−v4)<<shift再余量(按a2−已copy)零填充；返回1 | `retail_state_ops83.rs::sub_587654` + `ring_read_write_match_decompile` | pos1/limit3/shift1/a2=1→dst前2=[2,3],pos2；pos2/a2=2→dst[4,5,0,0],pos4；pos3≥limit→−1 | verified |
| `sub_587730` | while remaining>0：v4=min(end−pos+1,rem)；copy v4<<shift；pos=v4+pos，pos>end→pos=start；return1 | `retail_state_ops83.rs::sub_587730` + 同上测试 | pos1/start1/end3/shift1/a2=4→out[2,3,4,5,6,7,2,3],pos2,ret1 | verified |
| `sub_5880D0` | 取bits低a2位（mask=(1<<a2)−1）为返回值；bits>>=a2,count−=a2；若count<8→bits\|=(next byte<<count),count+=8,ptr++ | `retail_state_ops83.rs::sub_5880d0` + `masked_bit_extract_matches_decompile` | bits0x1234/count12/a2=4→返回4,ptr0,bits0x123,count8；再→返回3,ptr1,bits0xAB2,count12；再→返回2,bits0xAB | verified |
| `sub_587700` | 16B状态：a1[1]=0,a1[0]=a2,a1[2]=a4,a1[3]=a3>>1；*a5=0x587654,*a6=0x587650；返回16 | `retail_state_ops84.rs::sub_587700` + 同上测试 | a2=100,a3=10,a4=50→[100,0,50,5],callbacks(587654,587650),ret16 | verified |
| `sub_5877A8` | 20B状态：a1[1]=0,a1[0]=a2,a1[2]=a4,a1[3]=a3,a1[4]=a5>>1；*a6=0x587730；返回20 | `retail_state_ops84.rs::sub_5877a8` + 同上测试 | a2=100,a3=60,a4=50,a5=12→[100,0,50,60,6],callback587730,ret20 | verified |
| `sub_5878D4` | 16B状态[1,0,0,a2>>1]；*a3=0x5877E0；返回16 | `retail_state_ops84.rs::sub_5878d4` + 同上测试 | a2=14→[1,0,0,7],callback5877E0,ret16 | verified |
| `sub_5754D0` | slots[a1]存在→写*a2并返回true；空→false（临界区/delay不建模） | `retail_state_ops85.rs::sub_5754d0` + `guarded_slot_write_and_global_swap_match_decompile` | [None,Some5,None]：slot0→false不变；slot1/a2=77→true,Some77；slot2→false | verified |
| `sub_580510` | a1≠0→global=a1返回a1；否则global=0返回0 | `retail_state_ops85.rs::sub_580510` + 同上测试 | 123→g123/ret123；0→g0/ret0 | verified |
| `sub_57A8AC` | 清dword0,4/byte16-18；dword20=a2,24=a3,28=a4；*cb=0x57A808；返回0 | `retail_state_ops86.rs::sub_57a8ac` + `five_handler_initializers_match_decompile` | 100/200/300→buf20=100,24=200,28=300、清零头/padding、cb=57A808、ret0 | verified |
| `sub_57B064` | 清dword0,4/byte20-22；dword24=a2,28=a3,32=a4；*cb=0x57AFC0；返回0 | `retail_state_ops86.rs::sub_57b064` + 同上测试 | 三参写入24/28/32；cb57AFC0；ret0 | verified |
| `sub_57BCC0` | 清dword0,4/byte28-30；dword32=a2,36=a3,40=a4；*cb=0x57BC1C；返回0 | `retail_state_ops86.rs::sub_57bcc0` + 同上测试 | 三参写入32/36/40；cb57BC1C；ret0 | verified |
| `sub_57B680` | a1[0]=a1[3]=0；callback cells *a2=57B6C0,*a3=57B6D5,*a4=57B71B；a1[4]=&a2,5=&a3,6=&a4；返回0 | `retail_state_ops86.rs::sub_57b680` + 同上测试 | addr100/200/300→a1[0,9,9,0,100,200,300]；callbacks(57B6C0,57B6D5,57B71B)；ret0 | verified |
| `sub_57B7D0` | a1[0]=a1[4]=0；callback cells *a2=57B810,*a3=57B825,*a4=57B86B；a1[5]=&a2,6=&a3,7=&a4；返回0 | `retail_state_ops86.rs::sub_57b7d0` + 同上测试 | addr100/200/300→a1[0,9,9,9,0,100,200,300]；callbacks(57B810,57B825,57B86B)；ret0 | verified |
| `sub_4676A0` | global callback非空→返回回调结果（作为参数传入）；否则0 | `retail_state_ops87.rs::sub_4676a0` + `optional_callback_and_pool_queries_match_decompile` | 存在/结果42→42；不存在→0 | verified |
| `_plib_free__0_0` | v1=~a1；pool空/v1<0/v1≥cap/pool[32v1]==0→0；否则读pool+32v1+20的dword | `retail_state_ops87.rs::plib_free_query` + `optional_callback_and_pool_queries_match_decompile` | a1=!1/cap3/slot1 live→0x12345678；a1=0→0；slot2 dead→0；v1=3→0 | verified |
| `_plib_malloc__0_0` | 同合法性；live slot返回pool+32v1+1字节，否则0 | `retail_state_ops87.rs::plib_malloc_query` + 同上测试 | slot1 live字节7→7；a1=0→0；slot2 dead→0 | verified |
| `sub_579E00` | a1+16=a2,*a2=0x579E5D；a1+20=a3,*a3=0x579E24（返回v4未定不建模） | `retail_state_ops88.rs::sub_579e00` + `callback_link_initializers_match_decompile` | cell100/200→buf16=100,20=200；cb=(579E5D,579E24) | verified（副作用；返回值v4未定义不建模） |
| `sub_579F00` | a1+8=a2,*a2=0x579F47；a1+12=a3,*a3=0x579F24 | `retail_state_ops88.rs::sub_579f00` + 同上测试 | cell100/200→buf8=100,12=200；cb=(579F47,579F24) | verified |
| `sub_579FD0` | a1+16=a2,*a2=0x57A02D；a1+20=a3,*a3=0x579FF4 | `retail_state_ops88.rs::sub_579fd0` + 同上测试 | cell100/200→buf16=100,20=200；cb=(57A02D,579FF4) | verified |
| `sub_57A0D0` | a1+8=a2,*a2=0x57A117；a1+12=a3,*a3=0x57A0F4 | `retail_state_ops88.rs::sub_57a0d0` + 同上测试 | cell100/200→buf8=100,12=200；cb=(57A117,57A0F4) | verified |
| `sub_57B2C0` | a1+8=a2（普通值）；a1+12=a3；*a3=0x57B2DE | `retail_state_ops88.rs::sub_57b2c0` + 同上测试 | a2=100,a3=200→buf8=100,12=200；cb=57B2DE；buf16..24保持9 | verified |
| `sub_57C240` | flag(dword_5C3958)≠0→8个callbacks 582D30,2D50,2D80,2DA0,2DC0,2DE0,2E10,2E30；flag0→2E50,2E70,2EA0,2EC0,2EE0,2F00,2F30,2F50；返回0（先调sub_57C5C0） | `retail_state_ops89.rs::sub_57c240` + `three_callback_selectors_match_decompile` | flag1→首582D30尾582E30；flag0→首582E50尾582F50；ret0 | verified |
| `sub_57C320` | flag≠0→582F70,2F90,2FC0,2FE0,3000,3020,3050,3070；flag0→583090,30C0,30F0,3110,3130,3160,3190,31B0；返回0 | `retail_state_ops89.rs::sub_57c320` + 同上测试 | flag1首尾(582F70,583070)；flag0(583090,5831B0)；ret0 | verified |
| `sub_57C560` | flag≠0→globals C4/CC/D0=586010,5861F0,5863F0；flag0→5865A8,5867B0,5869E0；返回0 | `retail_state_ops89.rs::sub_57c560` + 同上测试 | flag1→[586010,5861F0,5863F0]；flag0→[5865A8,5867B0,5869E0]；ret0 | verified |
| `sub_56DF30` | node≠0：node.next=head；count++；head=node；若旧head==0则tail=node；dirty\|=1；node0无操作（临界区略） | `retail_state_ops90.rs::sub_56df30` + `intrusive_list_push_front_and_back_match_decompile` | 空表push1→h1,t1,c1,next1=0；push2→h2,t1,c2,next2=1；node0不变 | verified |
| `sub_56DF70` | node≠0：oldtail=tail；node.next=0；count++；tail=node；oldtail0→head=node否则oldtail.next=node；dirty\|=1；node0无操作 | `retail_state_ops90.rs::sub_56df70` + 同上测试 | 链h2/t1/c2上push3→next1=3,t3,c3；push4→next3=4,t4,c4；node0不变 | verified |
| `sub_57C980` | initial=sub_586A40结果；若*a2<0→result=−v4,*a2=−v4；若此时*a1≥0返result否则*a1取负返−v5；*a2≥0时若*a1<0→取负返−v5否则返initial | `retail_state_ops91.rs::sub_57c980` + `signed_normalization_matches_decompile` | initial7：(5,3)→ret7不变；(−5,3)→ret5,a1=5； (5,−3)→ret3,a2=3；(−5,−3)→ret5,a2=3,a1=5 | verified |
| `sub_56BB50` | u16==sentinel→0；否则8*(x&1F)\ \|(((x>>5)&1F)<<11)\ \|(((x>>10)&1F)<<19)\ \|0xFF000000 | `retail_state_ops92.rs::sub_56bb50` + `packed1555_and_nibble_duplication_match_decompile` | 0x1234→0xFF2088A0；0→0；0x7FFF→0xFFF8F8F8；返回最后result=−460552 | verified |
| `sub_56BC40` | 每个u16的4个nibble各复制成0xNN字节写输出dword（nibble*17<<8n）；返回a3 | `retail_state_ops92.rs::sub_56bc40` + 同上测试 | 0x1234→0x11223344；0xABCD→0xAABBCCDD | verified |
| `sub_5663E4` | entry=table[result]；entry.field20−=a2（wrapping）；field32非0→调用callback(a3)并返回其结果；否则返回result | `retail_state_ops93.rs::sub_5663e4` + `entry_countdown_and_optional_callback_match_decompile` | entry0(10,无cb) a2=5→field5,ret0；entry1(20,cb)→field15,ret77；再a2=30→wrap u32MAX−14,ret77 | verified |
| `sub_565724` | buf[3]≠0：buf8=((i8)buf5+(i8)buf4)>>1；再用新buf8：prod=i8(buf8)*i8(buf3),buf8=prod>>7；回调args=(base+3524,signed buf8,signed buf8)，返回回调结果；buf3==0→buf8=0返回base | `retail_state_ops94.rs::sub_565724` + `unaligned_color_update_and_wrapper_match_decompile` | buf3=0→buf8=0,ret1000,args不变；buf3=2/buf4=100/buf5=100→buf8=1,args[4524,1,1],ret77；含负数→buf8=254,args[4524,−2,−2],ret77 | verified |
| `sub_55B760` | saved(dword_5C597C)=a1；调用dword_9E7FD8(*(a1+16))并返回结果（回调结果参数化） | `retail_state_ops94.rs::sub_55b760` + 同上测试 | a1=123/field456/cb789→saved123,ret789 | verified |
| `sub_580780` | a1/a2/a3为0分别默认640/480/16；写3930=a3,3928=a1,3948=a1−g3940,392c=a2,394c=a2−g3944；若g3908==0返回sub56AD80结果（参数化）否则返回g3944 | `retail_state_ops95.rs::sub_580780` + `window_defaults_and_size_cache_match_decompile` | 全0/g3940=100,g3944=50,g3908=1/尾结果999→state(16,640,540,480,430),ret50；800/600/32/g3908=0→state(32,800,700,600,550),ret999 | verified |
| `sub_560DE0` | dword9EED34非空→nfree并清空；dword9EED38非空→nfree并清空；返回最后free结果（参数化）；两空原值不定，模型返回0 | `retail_state_ops96.rs::sub_560de0` + `allocation_release_helpers_match_decompile` | (Some11,Some22)/free7→(None,None),ret7；(Some11,None)→(None,None),ret7；(None,Some22)→(None,None),ret7 | verified（两空返回值未定义不建模） |
| `sub_56983C` | dword5C6CE0非空→nfree并清空，返回free结果；空时原返回值不定，模型返回0 | `retail_state_ops96.rs::sub_56983c` + 同上测试 | Some99/free7→None,ret7；None→None,ret0 | verified（空值返回值未定义不建模） |
| `sub_552010` | off_5C4454非空→返回回调结果（参数化）否则0 | `retail_state_ops97.rs::sub_552010` + `optional_callbacks_and_mode_dispatch_match_decompile` | 存在/42→42；不存在→0 | verified |
| `sub_5572B0` | v1=*(a1+12)；v1存在且*(v1+56)非空→返回回调结果否则0 | `retail_state_ops97.rs::sub_5572b0` + 同上测试 | (true,true,55)→55；(true,false)→0；(false,true)→0 | verified |
| `sub_57CB00` | byte(16*a1+5)==3→调用dword_9E6DB0(a1,a3)，否则sub_586AB0(a2)；返回0；记录(kind,args) | `retail_state_ops97.rs::sub_57cb00` + 同上测试 | mode3→call[1,5,9]；否则→call[2,7,0]；ret0 | verified |
| `sub_551080` | v4[0]=4,v4[2]=a2,v3初始0；调用虚表+48后返回v3；模型写args并返回回调结果 | `retail_state_ops98.rs::sub_551080` + `com_kind_wrappers_and_circuit_parse_match_decompile` | a2=55/cb77→args[4,9,55],ret77（args1保留） | verified |
| `sub_5510B0` | 同551080但request kind=2 | `retail_state_ops98.rs::sub_5510b0` + 同上测试 | a2=55/cb77→args[2,9,55],ret77 | verified |
| `sub_5510E0` | 同551080但request kind=0x20000 | `retail_state_ops98.rs::sub_5510e0` + 同上测试 | a2=55/cb77→args[0x20000,9,55],ret77 | verified |
| `sub_475E90` | sscanf(field24,"CIRCUIT%d",&v2)成功→dword_68AB04=v2；恒返5 | `retail_state_ops98.rs::sub_475e90` + 同上测试 | CIRCUIT12→v12；CIRCUIT−7→v−7；NOPE→保持−7；ret5 | verified |
| `sub_557970` | 调嵌套回调得r；r≠0→(r&FFFF0000)\ \| word_5C57C0低16覆盖；r0→0 | `retail_state_ops99.rs::sub_557970` + `low_word_patch_and_rebind_callback_match_decompile` | 0x12345678/wordABCD→0x1234ABCD；0→0 | verified |
| `sub_557AE0` | a1≠0→obj[76]=0,obj[80]=a2；调用vtable56(a3,a1)；记录回调args并返回回调结果 | `retail_state_ops99.rs::sub_557ae0` + 同上测试 | a1=11/a2=22/a3=33/cb77→fields0,22,args[33,11],ret77；a1=0→fields不变,args[33,0],ret77 | verified |
| `sub_576AA0` | 回调返回64位r(low,high)；返回 low32 >= *(high+8)+4（指针内存field按参数提供） | `retail_state_ops99.rs::sub_576aa0` + 同上测试 | low100/field8=10→100≥14 true；low10→false | verified |
| `sub_5679C0` | v1=~a1；pool空/v1<0/v1≥cap/pool[32v1]==0→0；否则EnterCriticalSection(pool[32v1+1]锁)后返回1（锁副作用略） | `retail_state_ops100.rs::sub_5679c0` + `pool_lock_and_unlock_predicates_match_decompile` | live slot1→1；a1=0→0；slot2 dead→0；v1=3→0；空pool→0 | verified |
| `sub_567A10` | 同合法性检查但LeaveCriticalSection；合法→1否则0 | `retail_state_ops100.rs::sub_567a10` + 同上测试 | live slot1→1；a1=0→0；slot2 dead→0 | verified |
| `sub_552B90` | obj84≠0→调用callback(a2)，obj84=0,obj188=1，返回回调结果；否则返回原对象指针（参数化） | `retail_state_ops101.rs::sub_552b90` + `one_shot_callback_and_hook_teardown_match_decompile` | obj84=5,cb77→fields0,1,ret77；obj84=0/base1000→fields不变,ret1000 | verified |
| `sub_54F300` | flag≠0且thread handle非空→UnhookWindowsHookEx(handle)，handle=None,installed=0，返回unhook结果；否则0（原未定义） | `retail_state_ops101.rs::sub_54f300` + 同上测试 | flag1/Some5/inst1/result77→None,0,ret77；flag0→保持Some5,1,ret0；None→保持None,1,ret0 | verified（未触发返回值未定义不建模） |
| `sub_52C1B0` | v2=dword_661AC8[0]；*(v2+684)=4；*(v2+700)=dword_853B60−dword_853B64+2；返回v2 | `retail_state_ops102.rs::sub_52c1b0` + `race_timer_reset_matches_decompile` | (12345,100,200)→f684=4,f700=102,ret12345；(77,200,100)→f700=−98,ret77 | verified |
| `sub_530360` | 扫a2×a3个u16；任一高字节作为signed8≥0（bit15清0）→1；全负→0 | `retail_state_ops103.rs::sub_530360` + `row_wise_u16_scans_match_decompile` | 全0x80xx→0；末项0x7F00/a2=2,a3=2→1；a2=1,a3=2→0 | verified |
| `sub_5303C0` | 扫a2×a3个u16；任一==1984或2016→1，否则0 | `retail_state_ops103.rs::sub_5303c0` + 同上测试 | [0,100,1984,2016] a2=2→1；a2=1→0；[2016]→1；[0,1985]→0 | verified |
| `sub_547250` | 经capstone核对x87顺序(fld a2;fld a1;fxch;fpatan)→atan2(a1,a2)；乘dump常数f64 bits3FC45F308DCD99B8 | `retail_state_ops104.rs::sub_547250` + `atan2_scale_and_table_entry_update_match_decompile` | (1,1)→0.12500001170879804；(1,0)→0.2500000234；(0,−1)→0.5000000468；(−1,0)→−0.2500000234 | verified |
| `sub_53D690` | a1==1选bank1否则bank0；entry=36*a2；field4=a4或0；a3存在copy28B到entry+8返回28；a3空→memset entry+8 28B（asm核对）返回memset目标指针(base+entry+8) | `retail_state_ops104.rs::sub_53d690` + 同上测试 | bank0/a2=1/a4=12345678/payload→field4与28B正确,ret28；bank1/a2=0/空→field4=0,后28B=0,ret2008,前4B保持9 | verified |
| `sub_57C9B0` | rec=base+3556*a1；callback=rec+876*4；arg0=rec+857*4；arg1=min(a2,0x80000)；返回回调结果（参数化） | `retail_state_ops105.rs::sub_57c9b0` + `record_dispatch_and_clamp_match_decompile` | a1=2/a2=0x90000/base1000→call[11616,11540,0x80000],ret77；a1=0/a2=5→[4504,4428,5],ret55 | verified |
| `sub_553900` | result≠0→先调off_5B9A48[6] 以 a2 调用（记录一次调用），再调其无参版返回结果；result0→返回0 | `retail_state_ops106.rs::sub_553900` + `optional_reset_callback_and_resource_link_match_decompile` | 0→called=false,ret0；1→called=true,ret42 | verified |
| `sub_574000` | 调9E7FDC(a2)后result=9E7FF4(a3)；非空→a1+32=*result,a1+40=result[1],dword5C8E7C=a1,返回1；空→0 | `retail_state_ops106.rs::sub_574000` + 同上测试 | Some(11,22)/a1=123→fields11,22,g123,ret1；None→fields5,6,g9不变,ret0 | verified |
| `sub_512690` | 保存globals三段(offset0xC len3868,0xFF4 len66,0x1036 len98)；copy6308B backup→globals；恢复三段；五个标量：82909C=src,829078=0,7C4BE4=2,8290A0=2,853B6C=0；返回1 | `retail_state_ops107.rs::sub_512690` + `snapshot_restore_with_live_spans_matches_decompile` | 保存段保持原值(g12..等)、gap0xF28与末尾0x1098取backup；scalars=(1234,0,2,2,0)；ret1 | verified |
| `sub_551220` | 先查属性args[2]=a2；若对象存在v3[0]非0→调用vtable+148(obj,0)，再vtable+8(obj)并返回其后结果；否则返回query结果 | `retail_state_ops108.rs::sub_551220` + `com_property_wrappers_match_decompile` | a2=55/initial12/object true/method77→trace[148,1,55],ret77；object false→trace[0,0,55],ret12 | verified |
| `sub_551260` | 同551220但先vtable+152(obj,0)再vtable+8(obj)返回结果；否则query结果 | `retail_state_ops108.rs::sub_551260` + 同上测试 | object true→trace[152,1,55],ret77 | verified |
| `sub_579CF0` | idx=a1&FF,quad=(a1>>8)&3；a=tab[idx],b=tab[256−idx]；q0→(a,b),q1→(b,−a),q2→(−a,−b),q3→(−b,a)；返回out1 | `retail_state_ops109.rs::sub_579cf0` + `quadrant_table_lookup_match_decompile` | tab5=10/tab251=20：a1=5→(10,20)；0x105→(20,−10)；0x205→(−10,−20)；0x305→(−20,10) | verified |
| `sub_579DA0` | (v7,v8)=sub579CF0(a1>>6,tab)；capstone核对低角=a1&3F；v5=(411774*low)>>9；out0=v7+(((v8>>2)*v5)>>21)；out1=v8−(((v7>>2)*v5)>>21)；返回out1 | `retail_state_ops110.rs::sub_579da0` + `quadrant_rotation_with_correction_matches_decompile` | tab5=1000/tab251=2000：a1=0x150→(1003,1999)；a1=(0x105<<6)+32→(1996,−1006)；a1=0→(0,0) | verified |
| `sub_57BD00` | 每组两float仅第一：f32(double(x)+12582912.0)取bits&FFFFF=v6；>7FFF且<F8000→0(v6≥80000)/FF；否则out=BYTE1(v6)+80继续同轮；耗尽返consumed index | `retail_state_ops111.rs::sub_57bd00` + `float_pair_symbol_decoders_match_decompile` | xs0,1,32768,−1→out[128,128,255,127],ret8；arr0=12582912,arr6=12582911 | verified |
| `sub_57C1C0` | 同add滤镜，阈值同上，输出u16 mantissa（v6或break0x8000/0x7FFF） | `retail_state_ops111.rs::sub_57c1c0` + 同上测试 | 同输入→out[0,1,0x7FFF,0xFFFF],ret8 | verified |
| `sub_57C0D0` | 每组f32=(float)((a+b)*0.001953125+12582912.0)，v6低20bit；v6>0x7F且<0xFFF80→break 0/FF；否则out=(v6+0x80)截byte | `retail_state_ops111.rs::sub_57c0d0` + 同上测试 | 和[0,512,1024,65536]→out[128,129,130,255],ret8；arr6=12583040 | verified |
| `sub_565D00` | 每组f32=(float)((a+b)*0.5+12582912.0)，v6低20bit；v6在(0x7FFF,0xF8000)→break输出0x8000(v6≥0x80000)否则0x7FFF；否则输出v6低16并继续同轮；耗尽返index | `retail_state_ops112.rs::sub_565d00` + `averaged_float_pair_symbols_match_decompile` | 和[0,2,65536,131072,1048576]→[0,1,0x7FFF,0x7FFF,0x8000],ret10；arr0=12582912 | verified |
| `sub_502600` | field1292≥0且>0：若field1252==1×0.5，再若field224∈{1,2}×0.9；field1292<0：×0.75，再若field224∈{1,2}×1.1；0不处理 | `retail_state_ops113.rs::sub_502600` + `signed_field_damping_matches_decompile` | 2/(1252=1,224=1)→0.9；2/(0,1)→1.8；2/(1,0)→1；0→0；−2/(0,0)→−1.5；−2/(0,2)→−1.65 | verified |
| `sub_5108F0` | 遍历变长记录(name,d0,d1)；stricmp(needle,name)命中→out0=bswap32(d0),out1=bswap32(d1),返true；未命中→out0=out1=0,false | `retail_state_ops114.rs::sub_5108f0` + `property_lookup_and_byte_swap_match_decompile` | alpha/0x11223344,0x55667788；"ALPHA"→out0=0x44332211,out1=0x88776655,true；gamma→0,0,false | verified |
| `sub_4EBB60` | field44==0→返回原结果；否则v1=field44，i从0按stride28扫到entry.field4==0；途中entry.f0!=0且callback存在则调用；返回终止entry地址v1+28*i | `retail_state_ops115.rs::sub_4ebb60` + `strided_record_scan_and_callbacks_match_decompile` | enabled=false→原结果99无调用；true/base1000，entries[f0/f4/cb]=(1,1,true),(0,1,true),(1,0,false)→called=[0],ret1056 | verified |
| `sub_46EAC0` | v=(i16)index；v≥0→调用vtable+40(obj)返回其结果（参数化）；v<0→返回符号扩展v | `retail_state_ops116.rs::sub_46eac0` + `signed_index_vtable_wrappers_match_decompile` | index5/cb77→77；−1→−1；0x8000→−32768 | verified |
| `sub_46EAF0` | 同上但vtable+44 | `retail_state_ops116.rs::sub_46eaf0` + 同上测试 | index5/cb77→77；−2→−2 | verified |
| `sub_46E9D0` | v=(i16)index；v≥0→调用vtable+32(obj)（副作用省略），清dword_6884CC[34v]=0，返回17v；v<0→返回v | `retail_state_ops117.rs::sub_46e9d0` + `signed_index_callback_and_slot_clear_match_decompile` | index2→slots[68]=0,slots[67]=9,ret34；−1→−1且全9；0→slot0=0,ret0；0x8000→−32768 | verified |
| `sub_46F240` | 回调指针非空→调用六参回调（记录called flag），SetCursor(null)/ShowCursor(false)副作用省略，恒返回1 | `retail_state_ops118.rs::sub_46f240` + `cursor_callback_gate_and_opcode_dispatch_match_decompile` | false→called=false,ret1；true→called=true,ret1 | verified |
| `sub_4FB880` | v3=*a2；word82650E==0且v3<22→以(a1,a2,4v3)调用table[v3]；恒返回1 | `retail_state_ops118.rs::sub_4fb880` + 同上测试 | flag0/code3→dispatch[100,200,12],ret1；flag1→None；code22→None | verified |
| `sub_506620` | 4个连续signed16 lane：out=(((65536−a4)*a1+0x8000)>>16)+((a4*a2+0x8000)>>16)截u16；返回最后lane第二项 | `retail_state_ops119.rs::sub_506620` + `rounded_four_lane_interpolation_matches_decompile` | a1[100,−200,300,−400],a2[1000,−2000,3000,−4000],a4=32768→out[550,64436,1650,63336],ret−2000；a4=0/a1=a2=[1,2,3,4]→原值,ret0 | verified |
| `sub_54F880` | 由GetClientRect的(left,top,right,bottom)：out_w=right−left,out_h=bottom−top；返回out_h | `retail_state_ops120.rs::sub_54f880` + `client_rectangle_dimensions_match_decompile` | (10,20,110,220)→w100,h200,ret200；(−5,−7,5,13)→10,20,ret20 | verified |
| `sub_4F7A20` | CreateMutexA结果（参数化）写入全局hObject并返回该handle；Some123→h=Some123；None→h=None | `retail_state_ops121.rs::sub_4f7a20` + `mutex_handle_wrappers_match_decompile` | Some123→bothSome123；None→bothNone | verified |
| `sub_4F7A38` | OpenMutex非空→CloseHandle后返回1；空→返回0（OS结果参数化） | `retail_state_ops121.rs::sub_4f7a38` + 同上测试 | true→1；false→0 | verified |
| `sub_549068` | hModule非空→FreeLibrary后置空；返回0 | `retail_state_ops122.rs::sub_549068` + `supplied_status_os_wrappers_match_decompile` | Some9→None,ret0 | verified |
| `sub_54CE60` | CreateDirectoryA成功→0，否则返回errno值（OS结果参数化） | `retail_state_ops122.rs::sub_54ce60` + 同上测试 | success5→0；failure5→5 | verified |
| `sub_551600` | RemoveDirectoryA成功→0否则errno值 | `retail_state_ops122.rs::sub_551600` + 同上测试 | success→0；failure5→5 | verified |
| `sub_551790` | DeleteFileA成功→0否则errno值 | `retail_state_ops122.rs::sub_551790` + 同上测试 | success→0；failure5→5 | verified |
| `sub_54F3C0` | lpDD[1]=a1，lpDD[0]=0；DirectDrawCreate结果填lpDD[0]（参数化）；++counter；返回lpDD[0] | `retail_state_ops123.rs::sub_54f3c0` + `directdraw_probe_and_cursor_coords_match_decompile` | a1=55/Some77→out[77,55],count10,ret77；None→[0,55],count11,ret0 | verified |
| `sub_4501E0` | fopen成功→fclose后返回1；失败→0（OS结果参数化） | `retail_state_ops123.rs::sub_4501e0` + 同上测试 | true→1；false→0 | verified |
| `sub_54DCE0` | X=(a2,a3)；ClientToScreen成功→X+offset作为最终坐标；否则保持(a2,a3)；最终坐标返回 | `retail_state_ops123.rs::sub_54dce0` + 同上测试 | (10,20)/true/offset(−5,7)→(5,27)；false→(10,20) | verified |
| `sub_405630` | 清两块buffer(略)；i<count取table[i]：field652=0,field656=0,field664=base+12*i；返回count | `retail_state_ops124.rs::sub_405630` + `object_table_field_reinit_matches_decompile` | count2/base1000→fields[0,0,1000],[0,0,1012],第三行保持9；ret2 | verified |
| `sub_4917A0` | 清byte_729454=0；返回rax仅部分初始化，不建模返回值（副作用） | `retail_state_ops125.rs::sub_4917a0` + `flag_clear_and_optional_global_release_match_decompile` | flag7→0 | verified（副作用；返回值未定义不建模） |
| `sub_451EE0` | dword67EC0C非空→释放并清0；否则仍清0；返回1（memset(0,0)为空操作） | `retail_state_ops125.rs::sub_451ee0` + 同上测试 | Some11→None,ret1；None→None,ret1 | verified |
| `sub_48F150` | flags bit1为0→返回0；为1→可选callback（记录called）、flags&=~2、返回object base_addr（原返回a1指针） | `retail_state_ops126.rs::sub_48f150` + `flag_bit_callback_trigger_and_clear_match_decompile` | flags0→ret0,calledfalse；flags3/cbtrue→ret1000,flags1,calledtrue；flags2/cbfalse→ret1000,flags0,calledfalse | verified |
| `sub_4216E0` | mci open结果==0→flag=1；返回结果（OS结果参数化） | `retail_state_ops127.rs::sub_4216e0` + `mci_status_wrappers_match_decompile` | result0→flag1,ret0；result5→flag保持1,ret5 | verified |
| `sub_421720` | mci close结果==0→flag=0；返回结果 | `retail_state_ops127.rs::sub_421720` + 同上测试 | result0→flag0,ret0；result7→flag保持1,ret7 | verified |
| `sub_4208C0` | mci状态字符串atoi结果（参数化）写dword_5CEA78并返回 | `retail_state_ops127.rs::sub_4208c0` + 同上测试 | atoi−5→global−5,ret−5 | verified |
| `sub_4194B0` | capstone确认memset(0x5cce2c,0,0x48)后dword5CCA3C=0；返回memset目标0x5CCE2C | `retail_state_ops128.rs::sub_4194b0` + `fixed_global_clear_matches_decompile` | buf全7A→全0；dword9→0；ret0x5CCE2C | verified |
| `sub_470230` | rep movsd19=76字节src→dst；enabled(dword729284≠0)→tmp_a=val_a,tmp_b=val_b；flag(byte5AEBF2)非0→out_a=tmp_a,out_b=tmp_b；返回3 | `retail_state_ops129.rs::sub_470230` + `blocked_state_copy_and_gated_outputs_match_decompile` | disabled→dst=src,tmp/out全9,ret3；enabled+flag→tmp/out=11,22；enabled无flag→tmp=11,22,out=9,9 | verified |
| `sub_491DC0` | i从signed16 start起：active[70i]==0→返回35i；否则cb_present[70i]非0→以a1调用回调（记录i），++i继续 | `retail_state_ops130.rs::sub_491dc0` + `active_entry_scan_and_callbacks_match_decompile` | start1/active[T,T,F]/cb[T,F,T]→ret70,called[]；start0→called[0],ret70；start0 active[F]→ret0,called[] | verified |
| `sub_4E5560` | a1空或*a1==0→0（field36不变）；否则v2=*a1（临界区调用略），v3=field36；field36=0；返v3 | `retail_state_ops131.rs::sub_4e5560` + `consume_and_clear_state_field_matches_decompile` | None/f9→ret0,f9；Some5/f77→ret77,f0；Some5/f0→ret0 | verified |
| `sub_4495E0` | field128(float→f64)≤dump dbl_593155(−0.9)且word420==0：field2332=998803593,field2336=r1%12+24；r2%256>128→byte2335^=80；field2340=998803593,field2344=r3%12+24；r4%256>128→byte2343^=80（随机结果参数化） | `retail_state_ops132.rs::sub_4495e0` + `gated_random_timer_refresh_matches_decompile` | field−1/word0/r1=25,r2=129,r3=37,r4=128→fields998803593,25,bytes80/80；field0→不变；word1→不变 | verified |
| `sub_452480` | memset副作用(a3/v4/v5)略；显式写a1[37]=[38]=[12]=[16]=0；[14]=[15]=−1；[39..43]=0；[0]=a2,[1]=a4；返回a4 | `retail_state_ops133.rs::sub_452480` + `scalar_struct_initialization_matches_decompile` | all9/a2=111/a4=222→指定索引0，14/15=FFFFFFFF，0=111,1=222,2保持9；ret222 | verified |
| `sub_469100` | 最多9次轮询dword9E7FB8（结果序列参数化）：首个非0即返回；全0返回最后0 | `retail_state_ops134.rs::sub_469100` + `bounded_retry_poll_matches_decompile` | [0,0,5,9]→5；[0;9]→0；[7]→7 | verified |
| `sub_4A19D0` | capstone确认strcmp(a1,"compare")→0；否则strcmp(a1,"compare2")→0；两者不等→dword72B828=a1(ptr参数)，返回第二次比较符号（归一−1/1） | `retail_state_ops135.rs::sub_4a19d0` + `sentinel_string_comparisons_match_decompile` | "compare"→0,global9；"compare2"→0,global9；"zzz"→1,global1234；"abc"→−1,global1234 | verified |
| `sub_420B90` | dword5CEA70=0；若dword7C3CF8==0且dword7C3CEC==0：查询状态并把atoi结果（参数化）写dword5ADCEC；返回MCI stop结果（参数化） | `retail_state_ops136.rs::sub_420b90` + `cd_status_refresh_and_stop_wrapper_matches_decompile` | 0/0/atoi42/stop7→flag0,cur42,ret7；1/0→flag0,cur保持9；0/2→cur保持9 | verified |
| `sub_4F7B90` | enabled(dword825D6C≠0)→memset(this,0)略并重置16个word全局：44FE/4502/44E6/4546/4728/45A4/4568/456A/4500=0；4748/45A0/45A2/456C/44E4/4504/4544=1；dword5B31D4=0；返回1；disabled→原返回值未定义，模型取0 | `retail_state_ops137.rs::sub_4f7b90` + `gated_global_word_reset_matches_decompile` | 初始全9 disabled→ret0不变；enabled→ret1,0和1字段逐一断言 | verified（未触发返回值未定义不建模） |
| `sub_54F340` | dword5C4338=a1,dword5C433C=a2；若thread_handle(dword5C4330)≠0→返回a1且不改安装态；否则hook API结果（参数化）写dword5C4330、installed(dword5C4334)=1、返回该结果 | `retail_state_ops138.rs::sub_54f340` + `hook_install_state_wrapper_matches_decompile` | th0/a1=111/a2=222/hook77→g38=111,g3c=222,th77,inst1,ret77；th5→th5,inst9保持,g38/g3c更新,ret111 | verified |
| `sub_4A44D0` | a1==1→ret240,flags|=8；a1==2→ret240,flags|=0x10；a1==3→ret240,flags|=0x20；其它a1(含0)→ret0且flags不变 | `retail_state_ops139.rs::sub_4a44d0` + `mode_to_flag_bit_mapper_matches_decompile` | flags0x12345600；a1=1→08,ret240；2→18；3→38；0/4→flags不变,ret0 | verified |
| `sub_46E960` | v=(i16)index；v<0→返回v且slots不变；v≥0→调用vtable+28(obj,1,0)（结果参数化）：非0→slot[34v]=0，0→slot[34v]=1；返回17v | `retail_state_ops140.rs::sub_46e960` + `signed_index_callback_outcome_slot_flag_matches_decompile` | index2/cb0→slot68=1,ret34；cb5→slot68=0,slot67=9；−1→−1全9；0x8000→−32768 | verified |
| `sub_453170` | fseek0后连续fwrite结果（参数化）：前5个全1且(a2==0或第6个==1)→返回1；否则0 | `retail_state_ops141.rs::sub_453170` + `chained_fwrite_success_predicate_matches_decompile` | a2=0前5true第6false→1；a2=5全true→1；a2=5第6false→0；前5中第2false→0 | verified |
| `sub_490F50` | 以signed16 selector取record：record.w26!=100且a1_addr==table_base+280*(signed16(w26)+signed16(w24)) →true，否则false | `retail_state_ops142.rs::sub_490f50` + `word26_gate_and_table_pointer_identity_match_decompile` | rec(2,3)/addr1400/base0→true；addr1404→false；w26=100→false；rec(−2,1)/base28000/addr27720→true | verified |
| `sub_559380` | old=counter；old0→false且不变；否则counter=old−1；old≠1→true；old==1→返回WSACleanup()==0（cleanup_success参数） | `retail_state_ops143.rs::sub_559380` + `wsa_refcount_decrement_gate_matches_decompile` | c0→false c0；c2/cleanupfalse→true c1；c1/cleanuptrue→true c0；c1/cleanupfalse→false c0 | verified |
| `sub_557A60` | field76<0：≥−4→--field76；更小→调用首次回调（结果参数化、记录first_called），非0→field76=−1；随后恒调最终回调：非0→返回a3，否则0 | `retail_state_ops144.rs::sub_557a60` + `negative_counter_and_callback_result_gate_match_decompile` | f0→不变/calledfalse/ret33；f−1→−2 ret0；f−4→−5 ret33；f−5/cb1→−1 calledtrue ret33；f−6/cb0 final0→−6 calledtrue ret0 | verified |
| `sub_488450` | count−1≥a2→返回values[a2]，否则−1 | `retail_state_ops145.rs::sub_488450` + `small_accessors_and_predicates_match_decompile` | count3/[10,20,30]/a2=2→30；a2=3→−1；count0→−1 | verified |
| `sub_489520` | sub_487C50非0→field98>>16，否则−1 | `retail_state_ops145.rs::sub_489520` + `small_accessors_and_predicates_match_decompile` | nonzero2/0x00123456→0x12；nonzero0→−1 | verified |
| `sub_489550` | sub_487C70非0→field100>>16，否则−1 | `retail_state_ops145.rs::sub_489550` + `small_accessors_and_predicates_match_decompile` | nonzero2/0x00345678→0x34；nonzero0→−1 | verified |
| `sub_4DE8F0` | found且field8≠0且field19≤1(unsigned)→true | `retail_state_ops145.rs::sub_4de8f0` + `small_accessors_and_predicates_match_decompile` | (true,5,1)→true；(true,0,1),(true,5,2),(false,5,0)→false | verified |
| `sub_553C20` | a2==field4→1；否则返回sub_553C30结果（参数化） | `retail_state_ops145.rs::sub_553c20` + `small_accessors_and_predicates_match_decompile` | field4=9/a2=9/fallback−5→1；a2=8→−5 | verified |
| `sub_565E00` | sub_57C5F0返回i64 v2；返回HIDWORD(v2)+LOW32(v2)（mod2^32） | `retail_state_ops145.rs::sub_565e00` + `small_accessors_and_predicates_match_decompile` | v2=0x00000003_00000004→7；0x00000002_FFFFFFFE→0 | verified |
| `sub_49DDF0` | sub_51A080产出v3；返回v3*a1/480（signed整除） | `retail_state_ops145.rs::sub_49ddf0` + `small_accessors_and_predicates_match_decompile` | v3=480/a1=2→2；v3=240/a1=3→1 | verified |
| `sub_49DE90` | 返回480*a1/v3 | `retail_state_ops145.rs::sub_49de90` + `small_accessors_and_predicates_match_decompile` | v3=240/a1=2→4 | verified |
| `sub_49DDA0` | 返回v3*a1/640 | `retail_state_ops145.rs::sub_49dda0` + `small_accessors_and_predicates_match_decompile` | v3=640/a1=3→3；v3=320/a1=2→1 | verified |
| `sub_49DE40` | 返回640*a1/v3 | `retail_state_ops145.rs::sub_49de40` + `small_accessors_and_predicates_match_decompile` | v3=320/a1=2→4 | verified |
| `sub_475A80` | sub_475A70 found→field796=value并返回found（原返回对象指针） | `retail_state_ops145.rs::sub_475a80` + `gated_state_updates_and_dispatch_match_decompile` | found true/field9/value77→field77,ret true；false→field77不变,ret false | verified |
| `sub_475B80` | sub_475A70 found→byte888|=8并返回found | `retail_state_ops145.rs::sub_475b80` + `gated_state_updates_and_dispatch_match_decompile` | found true/byte1→9；false→保持9 | verified |
| `sub_47FD20` | flag=sub_47FC70(a1)；flag为真才接受ASCII空格/0-9/A-Z/a-z | `retail_state_ops145.rs::sub_47fd20` + `gated_state_updates_and_dispatch_match_decompile` | true/Z→true；true/32→true；true/[→false；false/Z→false | verified |
| `sub_497210` | sub_4EC990结果非0→7，否则0 | `retail_state_ops145.rs::sub_497210` + `small_accessors_and_predicates_match_decompile` | result3→7；result0→0 | verified |
| `sub_4A1180` | a1仅1或3有效：写*a2=1（如有）并返回2；其余→0；sub_4819F0副作用略 | `retail_state_ops145.rs::sub_4a1180` + `gated_state_updates_and_dispatch_match_decompile` | a1=1→ret2,p1；a1=3→ret2,p1；a1=0/2/4→ret0 | verified |
| `sub_4A1480` | 清7C4BF4/7C4BEC；dword825D6C≠0→7C4BF4=3；sub_4E95F0副作用略；返回0 | `retail_state_ops145.rs::sub_4a1480` + `gated_state_updates_and_dispatch_match_decompile` | flag0/初值9→(0,0),ret0；flag1→(3,0),ret0 | verified |
| `sub_4E8E00` | result=sub_49EA40(1)；非0→dword821554=1；返回result | `retail_state_ops145.rs::sub_4e8e00` + `gated_state_updates_and_dispatch_match_decompile` | result5/flag9→flag1,ret5；result0→flag9不变,ret0 | verified |
| `sub_52ADF0` | 前count个array项清0；dword898B14=0；返回sub_52AF70结果（参数化） | `retail_state_ops145.rs::sub_52adf0` + `gated_state_updates_and_dispatch_match_decompile` | count2/[1,2,3]/flag9/tail7→[0,0,3],flag0,ret7 | verified |
| `sub_47F2E0` | sub_47F320返回的NUL结尾u16串求长度 | `retail_state_ops145.rs::sub_47f2e0` + `gated_state_updates_and_dispatch_match_decompile` | [65,66,0]→2；[0]→0 | verified |
| `sub_489850` | sub_4884E0 found→field5=a3返1，否则0 | `retail_state_ops145.rs::sub_489850` + `gated_state_updates_and_dispatch_match_decompile` | false→ret0不改；true/a3=55→field5=55,ret1 | verified |
| `sub_4898D0` | sub_4884E0 found→field3=a3返1，否则0 | `retail_state_ops145.rs::sub_4898d0` + `gated_state_updates_and_dispatch_match_decompile` | true/a3=66→field3=66,ret1 | verified |
| `sub_53C630` | mode0→sub_53CF80结果；mode1→sub_53CFC0结果；其它→0 | `retail_state_ops145.rs::sub_53c630` + `gated_state_updates_and_dispatch_match_decompile` | mode0→11；mode1→22；mode2→0 | verified |
| `sub_48B270` | v0=(dword728B04==0)；写dword728B04=v0并作为参数传给sub4895E0（记录arg）；返回0 | `retail_state_ops146.rs::sub_48b270` + `state_resets_callback_chain_and_angle_wrapper_match_decompile` | old0→dword1,arg1,ret0；old1→dword0,arg0,ret0 | verified |
| `sub_468620` | 扫count次sub_4EC990结果，首个非0→返回索引i，否则−1 | `retail_state_ops146.rs::sub_468620` + `scan_selection_and_byte_accessors_match_decompile` | count3/[F,T,T]→1；全F→−1 | verified |
| `sub_53D5D0` | i<50：首个sub_53D4F0(a1,i)==0→返回i，否则−1 | `retail_state_ops146.rs::sub_53d5d0` + `scan_selection_and_byte_accessors_match_decompile` | nonzeros第17为F→17；全T→−1 | verified |
| `sub_471FC0` | 遍历sub_471F70/sub_471F90链节点：首个*node==a1返回其index，否则None | `retail_state_ops146.rs::sub_471fc0` + `scan_selection_and_byte_accessors_match_decompile` | [5,7,9]/a1=7→Some1；a1=8→None | verified |
| `sub_49EC60` | 清vKey=0,dword72B5D0=0,dword72B5BC=−1；result=sub505380()；非0→dword5B846C=24；返回result | `retail_state_ops146.rs::sub_49ec60` + `state_resets_callback_chain_and_angle_wrapper_match_decompile` | result5→(0,0,−1,24),ret5；result0→dword24保持9,ret0 | verified |
| `sub_459EB0` | flag≠0→flag=0并返回tail_result；flag0原返回值未定义，模型0 | `retail_state_ops146.rs::sub_459eb0` + `state_resets_callback_chain_and_angle_wrapper_match_decompile` | flag1/tail33→ret33,flag0；flag0→ret0 | verified |
| `sub_43DEA0` | sub_43DE60(a2)真→slots[a1]=a2并返回a2；假→0 | `retail_state_ops146.rs::sub_43dea0` + `scan_selection_and_byte_accessors_match_decompile` | found/a1=1/a2=77→slots1=77,ret77；false→ret0,slots1保持77 | verified |
| `sub_484B80` | 清dword726BF4,dword726C18,dword726C14=0、byte726C10=0并调用sub484B70 | `retail_state_ops146.rs::sub_484b80` + `state_resets_callback_chain_and_angle_wrapper_match_decompile` | 四值9→全0，sub484B70 called=true | verified |
| `sub_4AA110` | sub_4A9FD0给出start；i从start到10写word5B926E[i]=40*i+450 | `retail_state_ops146.rs::sub_4aa110` + `scan_selection_and_byte_accessors_match_decompile` | start2→words[2]=530,words[3]=570,words[10]=850；前两项保持9 | verified |
| `sub_4C1890` | flag≠0→sub_46E9D0(index,slots)；恒清flag=0；返回结果 | `retail_state_ops146.rs::sub_4c1890` + `state_resets_callback_chain_and_angle_wrapper_match_decompile` | flag1/index2/slots→34,slot68=0,flag0；flag0→ret0,slot68保持9 | verified |
| `sub_4C1850` | 同4C1890并额外清dword741D58,dword741D5C,flag | `retail_state_ops146.rs::sub_4c1850` + `state_resets_callback_chain_and_angle_wrapper_match_decompile` | flag1/index2→ret34,slot68=0,flag/d58/d5c全0 | verified |
| `sub_475AF0` | sub_475A70 found→field896=a1并返回a1；否则0 | `retail_state_ops146.rs::sub_475af0` + `state_resets_callback_chain_and_angle_wrapper_match_decompile` | true/a1=77→field896=77,ret77；false/a1=88→ret0,field保持77 | verified |
| `sub_475B50` | found→field888=a1并返回a1；否则0 | `retail_state_ops146.rs::sub_475b50` + `state_resets_callback_chain_and_angle_wrapper_match_decompile` | true/a1=66→field888=66,ret66 | verified |
| `sub_475B20` | found→byte953=a1∧返回a1低字节；否则0 | `retail_state_ops146.rs::sub_475b20` + `state_resets_callback_chain_and_angle_wrapper_match_decompile` | true/byte953=42→9,ret42；false→保持42,ret0 | verified |
| `sub_488390` | 扫描count项sub_488490值，首个==a2→返回索引，否则−1 | `retail_state_ops146.rs::sub_488390` + `scan_selection_and_byte_accessors_match_decompile` | count3/[5,7,9]/a2=7→1；a2=8→−1 | verified |
| `sub_489580` | bounds:count1−1<a2或count2−1<a3→0；否则word100=a2,word102=a3,调用sub48A830,返1 | `retail_state_ops146.rs::sub_489580` + `scan_selection_and_byte_accessors_match_decompile` | (3,3,2,1)→1,words2,1,calledtrue；(3,3,3,1)→0,calledfalse | verified |
| `sub_54BE00` | v1=sub54BDA0：0→0；≤1→(bswap(d2)>>16)+4；2→bswap(d12)；其它→0 | `retail_state_ops146.rs::sub_54be00` + `scan_selection_and_byte_accessors_match_decompile` | v0→0；v1=1/d2=11223344→4437；v2/d12=11223344→44332211；v3→0 | verified |
| `sub_54C190` | v1=sub54BDA0：0→0；≤1→bswap(d4)>>16；2→bswap(d8)；其它→0 | `retail_state_ops146.rs::sub_54c190` + `scan_selection_and_byte_accessors_match_decompile` | v1=1/d4=11223344→4433；v2/d8=11223344→44332211；v3→0 | verified |
| `sub_41E570` | v4=B.x−A.x,v3=B.z−A.z；返回sub_547250(v4,v3)即atan2(v4,v3)*scale | `retail_state_ops146.rs::sub_41e570` + `state_resets_callback_chain_and_angle_wrapper_match_decompile` | (0,0)→(1,1)得0.12500001170879804；(0,0)→(0,−1)得0.5000000468351922 | verified |
| `sub_4534F0` | v2=float(sub_451C30)；v2<dump dbl0.33→0；<dbl0.67→1；否则2 | `retail_state_ops147.rs::sub_4534f0` + `threshold_and_fraction_helpers_match_decompile` | v0.32→0；0.33→1；0.66→1；0.67→2 | verified |
| `sub_4217C0` | v2=sub_5474D8派生u32；rem=v2%divisor写dword5CEBB8，5CEBBC=0；返回quotient | `retail_state_ops147.rs::sub_4217c0` + `threshold_and_fraction_helpers_match_decompile` | v2=100/divisor7→quot14,rem2,5CEBBC0 | verified |
| `sub_486CE0` | v=double(sub_4BC7E0)；global=return=trunc(v*100.0)写dword7C470C | `retail_state_ops147.rs::sub_486ce0` + `threshold_and_fraction_helpers_match_decompile` | v2.5→250 | verified |
| `sub_486D10` | 同上但写dword7C4708 | `retail_state_ops147.rs::sub_486d10` + `threshold_and_fraction_helpers_match_decompile` | v−1.25→−125 | verified |
| `sub_486D40` | 同上但写dword7C4710 | `retail_state_ops147.rs::sub_486d40` + `threshold_and_fraction_helpers_match_decompile` | v0.07→7 | verified |
| `sub_470430` | enabled(dword729284==0)→v=f64(float sub_4BC7E0)*127.0截int写dword7C3CF0 | `retail_state_ops147.rs::sub_470430` + `gated_scaled_state_and_field_copies_match_decompile` | disabled v2.5→global9；enabled2.5→317 | verified |
| `sub_470470` | v=f64(float sub_4BC7E0)*127.0截int写dword7C3CFC | `retail_state_ops147.rs::sub_470470` + `gated_scaled_state_and_field_copies_match_decompile` | v−2.5→−317 | verified |
| `sub_470560` | v=f64(float sub_4BC7E0)*127.0截int写dword7C3D08 | `retail_state_ops147.rs::sub_470560` + `gated_scaled_state_and_field_copies_match_decompile` | v1.0→127 | verified |
| `sub_487B20` | bits=f32(v+0.75)；若bits!=dword7C3D60→dword7C3D60=dword7274F4=bits | `retail_state_ops147.rs::sub_487b20` + `gated_scaled_state_and_field_copies_match_decompile` | v1.0→bits=1.75f32；再次相同不改d4f4=9 | verified |
| `sub_48D8B0` | dword7C4BEC==1选first否则second；v2[18]=f32(v*3.0+1.0)；返回选择bool（原返回指针） | `retail_state_ops147.rs::sub_48d8b0` + `gated_scaled_state_and_field_copies_match_decompile` | selector1/v2.0→first=true,field18=7.0；selector0→false,7.0 | verified |
| `sub_5464B0` | wait_result v5在0≤v5<a1→返回handles[v5]，否则0 | `retail_state_ops147.rs::sub_5464b0` + `gated_scaled_state_and_field_copies_match_decompile` | a1=3/[11,22,33]/res1→22；res3→0；res−1→0 | verified |
| `sub_4A6160` | a1[20]=a1[6],a1[19]=a1[7],a1[22]=a1[49],a1[21]=a1[48]+v4；返回0 | `retail_state_ops147.rs::sub_4a6160` + `gated_scaled_state_and_field_copies_match_decompile` | arr6=6/7=7/48=48/49=49/v4=5→fields19=7,20=6,21=53,22=49；arr0保持9 | verified |
| `sub_4A8020` | callback outputs v5,v4；a1[20]=a1[6],a1[19]=a1[7],a1[21]=v5,a1[22]=v4；返回0 | `retail_state_ops147.rs::sub_4a8020` + `gated_scaled_state_and_field_copies_match_decompile` | arr6=6/7=7/v5=55/v4=66→fields19=7,20=6,21=55,22=66；arr0保持9 | verified |
| `sub_48DF30` | v=double(sub_4BC7E0)；f32 bits of v*flt596C6C(3.0)+1.0 写dword7C3E70；返回地址0x7C3E28 | `retail_state_ops148.rs::sub_48df30` + `field_updates_and_branch_selection_match_decompile` | v1.0→bits4.0f32,ret0x7C3E28 | verified |
| `sub_4CA2F0` | sub_51A080写全局后：dword7C54C0+=7C54BC；7C54B8+=7C54B4；返回a1 | `retail_state_ops148.rs::sub_4ca2f0` + `field_updates_and_branch_selection_match_decompile` | a1=123,c0=10,bc=5,b8=100,b4=7→c0=15,b8=107,ret123 | verified |
| `sub_4DC200` | sub_4CEE80对象field18==1.0f且sub_4DE8F0真→slots[a1]=0，否则1；返回a1 | `retail_state_ops148.rs::sub_4dc200` + `field_updates_and_branch_selection_match_decompile` | field1.0/predtrue/a1=1→slot1=0,ret1；predfalse/a1=2→slot2=1,ret2 | verified |
| `sub_4BCB70` | word94==2→调用sub_4BC640，否则sub_4BA960(a1)；记录分支[1,0]或[2,a1] | `retail_state_ops148.rs::sub_4bcb70` + `field_updates_and_branch_selection_match_decompile` | word2→[1,0]；word1/a1=55→[2,55] | verified |
| `sub_48AEF0` | sub_4917C0(a2)结果v2传给sub_48AE90(a1,v2)；返回0；记录[a1,v2] | `retail_state_ops148.rs::sub_48aef0` + `field_updates_and_branch_selection_match_decompile` | a1=5/calc7→record[5,7],ret0 | verified |
| `sub_467340` | dword686268==0且a1∈{13,27}才调用sub_484B80(a2)与dword826074(0)；恒返0 | `retail_state_ops148.rs::sub_467340` + `gates_handles_and_os_results_match_decompile` | a1=13/flag0→reset true,arg Some0；a1=27同；flag1→都不调用；ret0 | verified |
| `sub_546A20` | sub_5464B0(1,[a1],−1)恒0 | `retail_state_ops148.rs::sub_546a20` + `gates_handles_and_os_results_match_decompile` | a1=5→0 | verified |
| `sub_546B10` | 同sub_546A20恒0 | `retail_state_ops148.rs::sub_546b10` + `gates_handles_and_os_results_match_decompile` | a1=5→0 | verified |
| `sub_5469F0` | sub_5464B0(1,[handle],0)==handle恒true | `retail_state_ops148.rs::sub_5469f0` + `gates_handles_and_os_results_match_decompile` | handle0→true | verified |
| `sub_4B9110` | count由表导出；从count−1倒扫首个sub4B9060 true→i，否则−1 | `retail_state_ops148.rs::sub_4b9110` + `field_updates_and_branch_selection_match_decompile` | count3/[T,F,T]→2；全F→−1；count0→−1 | verified |
| `sub_559700` | v4[0]=20,v4[1]=a3；返回getsockname(...)≠−1（API结果参数化） | `retail_state_ops148.rs::sub_559700` + `field_updates_and_branch_selection_match_decompile` | api0/a3=77/初值9→v[20,77,9],true；api−1→false | verified |
| `sub_5563D0` | dword5C4880非0→返回delay结果（参数化）；否则原返回值未定义，模型0 | `retail_state_ops148.rs::sub_5563d0` + `gates_handles_and_os_results_match_decompile` | presenttrue/33→33；false→0 | verified |
| `sub_578CB0` | MoveFileA成功→0否则errno值（OS结果参数化） | `retail_state_ops148.rs::sub_578cb0` + `gates_handles_and_os_results_match_decompile` | successtrue/5→0；false→5 | verified |
| `sub_5668E0` | GetModuleHandleA非空返回之，否则LoadLibraryA结果 | `retail_state_ops148.rs::sub_5668e0` + `gates_handles_and_os_results_match_decompile` | Some123/load456→123；None/456→456 | verified |
| `sub_47FCC0` | 空/首字节0→0；逐字节到NUL，每字节sub_47FC70通过→1否则0 | `retail_state_ops149.rs::sub_47fcc0` + `string_predicates_and_flag_helpers_match_decompile` | ABC→1；A+0x01→0；空/[0]→0 | verified |
| `sub_47FD70` | 空/首字节0→0；逐字节sub_47FD20通过→1否则0 | `retail_state_ops149.rs::sub_47fd70` + `string_predicates_and_flag_helpers_match_decompile` | "Ab "→1；"A1"→0；空→0 | verified |
| `sub_47FE70` | 空/首字节0→0；逐字节sub_47FE40非0→1否则0 | `retail_state_ops149.rs::sub_47fe70` + `string_predicates_and_flag_helpers_match_decompile` | "123.4"→1；"abc"→0；空→0 | verified |
| `sub_49AEF0` | mode_ok(dword7C4BF4≠3)且ptr_present：pred1&&pred2→flags&=~1，否则flags|=1；返回0 | `retail_state_ops149.rs::sub_49aef0` + `string_predicates_and_flag_helpers_match_decompile` | flagsAA/preds true→AA；pred2false→AB；modefalse→保持0 | verified |
| `sub_490430` | first_pred真→true；否则index≠−1且flag&0x20且type∈{22,30,23,24}→true | `retail_state_ops149.rs::sub_490430` + `string_predicates_and_flag_helpers_match_decompile` | firsttrue→true；index−1→false；index0/type22→true；type25/flag0→false | verified |
| `sub_500EB0` | field1116≤0→1.0；否则v3=f32(field/384.0)，返回f64(sub_500E60(v3)*0.75f32) | `retail_state_ops149.rs::sub_500eb0` + `composed_guards_and_result_wrappers_match_decompile` | field384→0.1511183828；field0/−5→1.0 | verified |
| `sub_4A3150` | v2=f32(sub_4BC7E0)；调用sub_4B1980(g,v2)→g=v2+1.0；原返回值未定义不建模 | `retail_state_ops149.rs::sub_4a3150` + `composed_guards_and_result_wrappers_match_decompile` | g9/v2=2.5→g3.5 | verified |
| `sub_5668FC` | module=sub_5668E0；非0→GetProcAddress结果（参数化），否则0 | `retail_state_ops149.rs::sub_5668fc` + `composed_guards_and_result_wrappers_match_decompile` | Some123/proc789→789；None/load0→0 | verified |
| `sub_575B40` | sub_5759B0(a1,table)真→sub_5754D0(a1,2,slots) | `retail_state_ops149.rs::sub_575b40` + `composed_guards_and_result_wrappers_match_decompile` | table[1]=1/slot1=Some9→sub后Some2；table[2]=0→不变 | verified |
| `sub_575B60` | 同上但写值3 | `retail_state_ops149.rs::sub_575b60` + `composed_guards_and_result_wrappers_match_decompile` | slot1由2→Some3 | verified |
| `sub_546A40` | v3=dword5C397C或默认100；wait=1000*a2/v3；v4=sub5464B0(1,[a1,a3],wait)；返回v4==a1 | `retail_state_ops149.rs::sub_546a40` + `composed_guards_and_result_wrappers_match_decompile` | a1=5/a2=0/100→true；a2=1000→wait10000→v4=0→false | verified |
| `sub_5590C0` | 嵌套word非0→sub_5590E0结果，否则CSyncObject::Unlock结果（结果参数化） | `retail_state_ops149.rs::sub_5590c0` + `composed_guards_and_result_wrappers_match_decompile` | true→11；false→22 | verified |
| `sub_56631C` | enabled=false→−10；否则sub57C5F0返回0，高32=0，array[0]=0，返回0 | `retail_state_ops149.rs::sub_56631c` + `composed_guards_and_result_wrappers_match_decompile` | false/arr0=9→−10不变；true→0,arr0=0 | verified |
| `sub_552C90` | flag≠0→callback结果（参数化），flag=callback_ecx；恒dword5C4460=0；flag0原结果未定义模型0 | `retail_state_ops149.rs::sub_552c90` + `composed_guards_and_result_wrappers_match_decompile` | flag9/cb77/ecx111/g9→flag111,g0,ret77；flag0→flag0,g0,ret0 | verified |
| `sub_431790` | 调用GetModuleHandleA/ShellExecuteA后恒返回1 | `retail_state_ops149.rs::sub_431790` + `composed_guards_and_result_wrappers_match_decompile` | 返回1 | verified |
| `sub_4704A0` | v=trunc(f64(f32 sub_4BC7E0)*127.0)；dword729284≠0→写5AEBFC=v，否则写7C3D00=v | `retail_state_ops150.rs::sub_4704a0` + `scaled_state_and_small_predicates_match_decompile` | enabled/2.5→a=317,b9；disabled→a317,b317 | verified |
| `sub_470500` | 同上但enabled写5AEC00，否则写7C3D04 | `retail_state_ops150.rs::sub_470500` + `scaled_state_and_small_predicates_match_decompile` | enabled/1.0→a127,b9；disabled→a127,b127 | verified |
| `sub_4B0E40` | pred=sub4B0E10；pred真→word12=388；word14=416(flag&0x20)否则45；返回a1 | `retail_state_ops150.rs::sub_4b0e40` + `scaled_state_and_small_predicates_match_decompile` | predtrue+flag→(388,416),ret123；flagfalse→(388,45)；predfalse→(9,9),ret123 | verified |
| `sub_4132E0` | sub41D590非0：a1≠0→true；则global非0→global≤2；否则false | `retail_state_ops150.rs::sub_4132e0` + `scaled_state_and_small_predicates_match_decompile` | predtrue/a1=1→true；predtrue/a1=0/global2→true；global3/0→false；predfalse→false | verified |
| `sub_4F3C90` | next=(a1+1)%count；v4=x[next]−x[a1],v6=z[next]−z[a1]；调用sub547250；返回trunc(v4*1024.0) | `retail_state_ops150.rs::sub_4f3c90` + `scaled_state_and_small_predicates_match_decompile` | 点(0,0)→(10,1)索引0→10240；索引2回绕→−10240 | verified |
| `sub_56DEC0` | result[0..4]=0；[6]=a3.field24,[5]=a4,[4]=a2或nullsub7地址(参数化) | `retail_state_ops150.rs::sub_56dec0` + `weighted_selector_and_callback_state_match_decompile` | a2=77→[0,0,0,0,77,99,88]；a2=0/sentinel123→[0,0,0,0,123,99,88] | verified |
| `sub_518C70` | a1=0→0；a1>1→a1==3返1否则0；a1=1：pred真→*a2=0返2，否则1 | `retail_state_ops150.rs::sub_518c70` + `weighted_selector_and_callback_state_match_decompile` | a1=1/predtrue/b9→ret2,b0；predfalse→ret1,b9；a1=3→1；0/2/4→0 | verified |
| `sub_4C2CC0` | 从start%a2扫最短使用byte，回绕则阈值++，直到row[v4]≤v5；++row[v4]并返回v4 | `retail_state_ops150.rs::sub_4c2cc0` + `weighted_selector_and_callback_state_match_decompile` | row[0,2,0]/start1/a2=3→2,row[0,2,1]；row[1,1,1]/start0→0,row[2,1,1] | verified |
| `sub_569810` | CreateEventA结果handle：0→++dword5C6CE8并返回；非0返回handle | `retail_state_ops150.rs::sub_569810` + `weighted_selector_and_callback_state_match_decompile` | handle0/ctr9→10,ctr10；handle55→55,ctr不变 | verified |
| `sub_56977C` | callback得到index v0：0<v0<dword5C6CE4→dword5C6CE0[v0]=0；回调副作用略 | `retail_state_ops150.rs::sub_56977c` + `weighted_selector_and_callback_state_match_decompile` | arr9/index2/cap4→arr[2]=0其余9；index0或4不改 | verified |
| `sub_55CDE0` | GetKeyboardType0≠7→0；type1不在3329..3332→0；否则dword5C4358=struct_addr并返1 | `retail_state_ops150.rs::sub_55cde0` + `weighted_selector_and_callback_state_match_decompile` | 7/3330/ptr9→ptr5C5D2C,ret1；type0=6→0不变；type1=3333→0不变 | verified |
| `sub_41D860` | d=current_angle(sub4F3C90)−stored_field212；d>512→d−=1024；d<−512→d+=1024；返回d | `retail_state_ops151.rs::sub_41d860` + `angle_wrap_and_object_selection_match_decompile` | 100/20→80；600/0→−424；−600/0→424 | verified |
| `sub_40CA40` | 扫i<count：obj field504含bit0或0x20且sub40C9E0匹配→返回objs[i]，否则0 | `retail_state_ops151.rs::sub_40ca40` + `angle_wrap_and_object_selection_match_decompile` | fields[1,0,0x20,0x20]/matches[F,T,T,F]/objs[11,22,33,44]/count4→33；count2→0 | verified |
| `sub_491A00` | i从start起active[i]!=0→cb_present[i]调用并记录i；循环后调sub4917A0清byte729454=0 | `retail_state_ops151.rs::sub_491a00` + `angle_wrap_and_object_selection_match_decompile` | start1/active[F,T,T,F]/cbp[T,F,T,T]→called[2],flag7→0；start0→called[],flag0 | verified |
| `sub_56FE70` | WSAStartup结果≠0→0；否则maxudp≠0→maxudp，否则0x2000 | `retail_state_ops151.rs::sub_56fe70` + `float_formulas_and_os_status_gates_match_decompile` | wsa5→0；wsa0/max1234→1234；wsa0/max0→8192 | verified |
| `sub_4CD600` | v4=float(sub547600)；v3=float(v4*0.25*dump0x3F35D867C3ECE2A5)；调sub5471E0(v3)；field4=v3*100f32+100f32；返回field | `retail_state_ops151.rs::sub_4cd600` + `float_formulas_and_os_status_gates_match_decompile` | v4=0→100；v4=1200→约110 | verified |
| `sub_45B1A0` | v5,v6=f32 sub547600结果，v7=第三次double结果；v3=v6*0.5*v6*field32；v2=0.5*v5*v5；返回f32(v7*v2+v3) | `retail_state_ops151.rs::sub_45b1a0` + `float_formulas_and_os_status_gates_match_decompile` | v5=2/v6=3/v7=4/field32=5→30.5 | verified |
| `sub_560530` | attrs==−1→errno_nt；a2&2且attrs&1→errno_dos；否则0（OS错误映射结果参数化） | `retail_state_ops151.rs::sub_560530` + `float_formulas_and_os_status_gates_match_decompile` | attrs−1→22；attrs3/a2=2→33；attrs2→0；attrs1→33 | verified |
| `sub_5467A0` | v1=dword5C397C或默认100；timeout=1000*a1/v1；返回(timeout,SleepEx结果参数化)（原仅返回SleepEx结果） | `retail_state_ops151.rs::sub_5467a0` + `float_formulas_and_os_status_gates_match_decompile` | a1=2/v1=100/sleep7→(20,7)；v10/sleep5→(20,5) | verified |
| `sub_4B9260` | 返回sub_4B91D0(六参)−sub_4B9170(四参) | `retail_state_ops152.rs::sub_4b9260` + `compositions_and_lookup_wrappers_match_decompile` | d=1/f1407/f1423→−19−19=−38；d0/word1→−20−36=−56；f1483/f1505→1−11=−10 | verified |
| `sub_552150` | old=dword5C445C；new=sub_552130结果；dword=new；返回new−old | `retail_state_ops152.rs::sub_552150` + `compositions_and_lookup_wrappers_match_decompile` | old100/new105→5,global105；105→100→−5 | verified |
| `sub_549C60` | 反汇编：偏移44*a1+80加sub_565E00(a2)；后者经常量0的sub57C5F0返回0，故返回44*a1+80 | `retail_state_ops152.rs::sub_549c60` + `compositions_and_lookup_wrappers_match_decompile` | a1=0→80；a1=1→124 | verified |
| `sub_474790` | v3=table[50*a2+a1]；非0→返回sub473450(v3+796)结果（参数化），否则0 | `retail_state_ops152.rs::sub_474790` + `compositions_and_lookup_wrappers_match_decompile` | table[52]=77/a1=2,a2=1→999；a1=1→0 | verified |
| `sub_431180` | 扫i<count：flags[i]!=0→调用sub4F6850（记录调用次数）；返回a1 | `retail_state_ops152.rs::sub_431180` + `compositions_and_lookup_wrappers_match_decompile` | flags[1,0,1,0]/count4→callbacks2,ret123 | verified |
| `sub_546760` | a1==−1→thread=GetCurrentThread否则* a1；终止线程后返回CloseHandle结果（参数化） | `retail_state_ops152.rs::sub_546760` + `thread_handle_selection_and_pointer_result_wrapper_match_decompile` | specialtrue/get22→chosen22,ret33；false/deref11→chosen11,ret33 | verified |
| `sub_4D0040` | a1==0或dword7C4BEC==1→r=(*ptr==0),*ptr=r,返回r；否则返回原ptr（地址按参数） | `retail_state_ops152.rs::sub_4d0040` + `thread_handle_selection_and_pointer_result_wrapper_match_decompile` | dword1/obj0=0/a1=5→ret1,obj0=1；a1=0/obj0=3→ret0,obj0=0；gatefalse/a1=5/ptr12345/obj0=3→ret12345,obj03 | verified |
| `sub_56DAF0` | a1符号位填a3[0]=a2；bits0x40..1各对应a3[1..8]=a2；返回a3+8（模型返回index8） | `retail_state_ops153.rs::sub_56daf0` + `bit_expansion_angle_and_bucket_helpers_match_decompile` | 0x80→[7,0..]；0x41→out[1]=9,out[7]=9；0xFF→[3;8] | verified |
| `sub_4E9D20` | signed角度差：正/负分支及±512折叠；返回折叠后差 | `retail_state_ops153.rs::sub_4e9d20` + `bit_expansion_angle_and_bucket_helpers_match_decompile` | (100,20)→80；(100,−50)→150；(600,−100)→−324；(−100,−200)→100；(−100,200)→−300；(−100,600)→324 | verified |
| `sub_4EEBA0` | a1>a2→直接a2；否则按≥256/128/64/32/16/8/4分级，<2→1，其余2 | `retail_state_ops153.rs::sub_4eeba0` + `bit_expansion_angle_and_bucket_helpers_match_decompile` | 5/10→4；7/6→6；0/10→1；3/10→2；257/1000→256 | verified |
| `sub_5336C0` | 先a1=min(a1,a2)，再按阈值分桶 | `retail_state_ops153.rs::sub_5336c0` + `bit_expansion_angle_and_bucket_helpers_match_decompile` | 5/10→4；7/6→4；300/100→64；0/10→1 | verified |
| `sub_42CA90` | a1/a2映射码默认44；列出6/1→42,6/2→47,6/3→45,6/4→46,6/16→43,6/7→41,5/{1,7,16}→40,5/17→44；其余44 | `retail_state_ops153.rs::sub_42ca90` + `code_mapping_distinct_slots_pool_and_list_helpers_match_decompile` | 11个样本逐项断言 | verified |
| `sub_46FAC0` | 三槽0..9两两去重：先调slot0，再slot1，再slot2；返回slot2 | `retail_state_ops153.rs::sub_46fac0` + `code_mapping_distinct_slots_pool_and_list_helpers_match_decompile` | [0,0,0]→[1,2,0] ret0；[9,9,9]→[0,1,9] ret9；[3,4,5]不变 ret5 | verified |
| `sub_567C00` | pool非空且~a1合法、slot live→读byte2；非0则清0并返回旧值；否则0 | `retail_state_ops153.rs::sub_567c00` + `code_mapping_distinct_slots_pool_and_list_helpers_match_decompile` | live slot1 byte2=7→ret7且清0；再调→0；a1=0→0 | verified |
| `sub_559660` | inet_ntoa字符串两字节循环复制含NUL；若a2非空写ntohs端口；返回1 | `retail_state_ops153.rs::sub_559660` + `code_mapping_distinct_slots_pool_and_list_helpers_match_decompile` | "1.2.3.4 "复制8B；port0x1234→0x3412；ret1 | verified |
| `sub_5193E0` | present且count≠0：找首项a==a2,b==a3→后续16B项左移；entries[oldcount].word0=32766；count−− | `retail_state_ops153.rs::sub_5193e0` + `code_mapping_distinct_slots_pool_and_list_helpers_match_decompile` | count2/matched0→旧e2移到e0,count1,entries2.word0=32766；未命中→e0不变,count1,sentinel；notpresent→count2不变 | verified |
| `sub_527350` | 扫600个128B块：首个field0==0→返回该index；否则在<=比较下选最小field0（相等取较后）返回其index | `retail_state_ops154.rs::sub_527350` + `allocation_scan_and_atoi_helpers_match_decompile` | f3=0→3；f2=5,f3=4,f9=4→9（<=后项覆盖）；全9→599 | verified |
| `sub_55A520` | IsTable谓词参数化atoi：跳过空白、可选+/−，逐位v=byte+10*v−48；负号取反 | `retail_state_ops154.rs::sub_55a520` + `allocation_scan_and_atoi_helpers_match_decompile` | "  −42xyz"→−42；"+17"→17；"abc"→0 | verified |
| `sub_52C0C0` | 扫count对象：field155/156∈(0,704)→0；157∈(0,1600)→0；158∈(0,1152)→0；负值也满足<阈值；返回count | `retail_state_ops154.rs::sub_52c0c0` + `field_threshold_clears_match_decompile` | [703,704,1599,1151]→[0,704,0,0],ret1；[−1,0,1600,1152]→[0,0,1600,1152]；[1,703,1599,1151]→全0 | verified |
| `sub_46C9B0` | gate=(8287C0&1)==0且7C3D64≠0且687BC0≠0；gate且bc4≠0→返stale不变；gate且bc4==0→r=time&7,bc4=(r==7),返r；gatefalse→bc0=bc4=bbc=0返stale | `retail_state_ops155.rs::sub_46c9b0` + `gated_state_timer_flags_match_decompile` | gate/低bits7→ret7,bc0=5,bc4=1,bbc9；bits3→ret3,bc4=0；bc4=1→ret99不变；gatefalse→(0,0,0),ret99 | verified |
| `sub_492020` | i从signed16 start到ids[i]==0；找首条rule_ids[j]==ids[i]，若rule_present[j]→flags[i]&=~4；返回35i | `retail_state_ops155.rs::sub_492020` + `rule_scan_and_freelist_pop_match_decompile` | ids[0,10,20,30,0]/rules[20,30]/present[T,F]/flagsFF→flags[2]=FB,ret140 | verified |
| `sub_52C850` | head存在→pop，allocator+=256（old==−256→256），node.low=allocator|(low&FF)，head=next，返回该index；空→None | `retail_state_ops155.rs::sub_52c850` + `rule_scan_and_freelist_pop_match_decompile` | nodes0 next1 low12/alloc0→Some0,head1,alloc256,low112；再pop→Some1,headNone,alloc512,low234；再→None；old−256 low7F→alloc256,low17F | verified |
| `sub_50FF10` | API结果≠0→dword852E70=0，返回API结果；=0→dword852E70=v2并返回v2（API/v2参数化） | `retail_state_ops156.rs::sub_50ff10` + `os_result_and_control_wrappers_match_decompile` | api5/v2=7/f9→g0,ret5；api0→g7,ret7 | verified |
| `sub_566CE0` | GetDiskFreeSpaceA结果非0→BytesPerSector*SectorsPerCluster*FreeClusters(u32乘积)，否则0 | `retail_state_ops156.rs::sub_566ce0` + `os_result_and_control_wrappers_match_decompile` | api0→0；api1/sectors2/bytes512/free3→3072 | verified |
| `sub_56EE10` | page_size缓存为0→system_page；v3=ps*ceil(size/ps)写*size；返回VirtualAlloc结果（参数化） | `retail_state_ops156.rs::sub_56ee10` + `os_result_and_control_wrappers_match_decompile` | size1/page0/sys4096/retAA→size4096,page4096；size4097→8192，page保持4096 | verified |
| `sub_566914` | sub5668FC所得proc_ptr非0→call_result，否则0 | `retail_state_ops156.rs::sub_566914` + `os_result_and_control_wrappers_match_decompile` | proc0→0；proc12/ret77→77 | verified |
| `sub_54AFB0` | enabled=byte9EF370≠0；false→−10；true→三次调用后返回v1（参数化） | `retail_state_ops156.rs::sub_54afb0` + `os_result_and_control_wrappers_match_decompile` | false→−10；true/8→8 | verified |
| `sub_493F60` | word88!=1或(byte8&1)==0→调sub48F150及sub491DC0，返回后者结果（参数化）并记called；否则返回a1 | `retail_state_ops156.rs::sub_493f60` + `os_result_and_control_wrappers_match_decompile` | word1/byte1/a11234→1234,calledfalse；byte0→77,calledtrue；word2→77,calledtrue | verified |
| `sub_46CE70` | result=sub438230(dword7C3D3C)；把v1写687BC0/687BBC/687BC4；返回result（两者参数化） | `retail_state_ops156.rs::sub_46ce70` + `os_result_and_control_wrappers_match_decompile` | result55/v177→三个global=77,ret55 | verified |
| `sub_49E800` | diskfree结果≠0→false；否则v5*v3溢出→true；v4*(v5*v3)溢出→true；否则u32乘积≥a1 | `retail_state_ops157.rs::sub_49e800` + `capacity_and_constructor_wrappers_match_decompile` | api1→false；a1=24/v3=3/v4=2/v5=4→true；a1=25→false；v3=v4=0x10000/v5=1→true(第二乘溢出)；v5=0→false | verified |
| `sub_4010B0` | slot≠0→freed_result=nfree(0)；slot=new_v1；返freed_result；slot0原返回未定义，模型0 | `retail_state_ops157.rs::sub_4010b0` + `capacity_and_constructor_wrappers_match_decompile` | slot9/freed77/new3→slot3,ret77；slot0→ret0,slot0 | verified |
| `sub_4C6700` | input result≠0→释放两块，dword7C3C00=v2，返回第二次free结果（参数化）；否则返回input | `retail_state_ops157.rs::sub_4c6700` + `capacity_and_constructor_wrappers_match_decompile` | input1/ret55/v2=77/g9→g77,ret55；input0→g9,ret0 | verified |
| `sub_504B70` | proc_ptr非0→call(12,0)结果（参数化），否则0 | `retail_state_ops157.rs::sub_504b70` + `capacity_and_constructor_wrappers_match_decompile` | proc0→0；proc7/ret88→88 | verified |
| `sub_55A31D` | 构造对象后返回原指针a1；field100=vtable地址（0x5AB9F4参数化） | `retail_state_ops157.rs::sub_55a31d` + `capacity_and_constructor_wrappers_match_decompile` | a1=123/vtable5AB9F4→field100=5AB9F4,ret123 | verified |
| `sub_45E560` | result=plib_malloc(a2,0,a1)；dword6816E8=v3侧值；返回result | `retail_state_ops157.rs::sub_45e560` + `capacity_and_constructor_wrappers_match_decompile` | result456/v3=77/g0→g77,ret456 | verified |
| `sub_4C0410` | gate(dword741CC4≠−1)真→内部调用后3个global=v1,返回result；假原result未定义模型0 | `retail_state_ops157.rs::sub_4c0410` + `capacity_and_constructor_wrappers_match_decompile` | true/result333/v1=77→globals77,ret333；false→globals9不变,ret0 | verified |
| `sub_545440` | a3非0选right否则left作为方向；result=root对应child后沿同向child链直到a2<=node.key；tag==16979→0(None)，否则返回node | `retail_state_ops158.rs::sub_545440` + `tree_descent_and_callback_chain_match_decompile` | a2=30/root.left1(key50)→Some1；a2=90→1→2(key100)→Some2；node1 tag16979→None | verified |
| `sub_4E5880` | object存在且field7≠0且(explicit_callback或field1≠0)→从head沿next，首node.callback_result==1→Some(index)，否则None | `retail_state_ops158.rs::sub_4e5880` + `tree_descent_and_callback_chain_match_decompile` | chain[0(0)→1(1)→2(1)]/explicit→Some1；field1 true/head2→Some2；无callback→None；object false/field7 false/headNone→None | verified |
| `sub_47A070` | stride28 key=byte index；写三数组[28*idx]=a2+4/8/12；返回第三值 | `retail_state_ops21.rs::sub_47a070` + `frame_store_table_word_and_default_select_match_decompile` | idx2→[56]=(11,22,33),ret33；[0]不变 | verified |
| `sub_4BA960` | byte89!=0→word14=table926e[idx],word12=table9258[idx]，idx=field90>>16 | `retail_state_ops21.rs::sub_4ba960` + 同上测试 | byte89=0→(0,0)；1/idx2→(30,60) | verified |
| `sub_4C19C0` | 复制6默认，取idx写入7C3C10并返回 | `retail_state_ops21.rs::sub_4c19c0` + 同上测试 | defaults[5..10] idx3→8并写回 | verified |
| `sub_4E9740` | 四字节各自线性插值：((a_byte*a3+(0x10000-a3)*b_byte)>>16)拼回 | `retail_state_ops21.rs::sub_4e9740` + `interpolation_char_normalize_and_string_parsers_match_decompile` | a3=0x10000→a1；0→a2；(0x10203040,0x20304050,0x8000)→0x18283848 | verified |
| `sub_506D70` | 四f32分量按a3线性插值 | `retail_state_ops21.rs::sub_506d70` + 同上测试 | a=1..4,b=5..8,k.25→2..5 | verified |
| `sub_507F70` | 非45、非数字/大写，且小写或>=E0→−32 | `retail_state_ops21.rs::sub_507f70` + 同上测试 | a→A,0xE0→0xC0,z→Z,9/Z/-/0xC0保持 | verified |
| `sub_48E760` | trim后先0x十六进制再十进制，失败0 | `retail_state_ops21.rs::sub_48e760` + 同上测试 | " 0x1F"→31；" -42"→-42；"nope"→0 | verified |
| `sub_48E7C0` | trim后f32解析，失败0.0 | `retail_state_ops21.rs::sub_48e7c0` + 同上测试 | " 2.5"→2.5；"nope"→0.0 | verified |
| `sub_40A140` | 把v2 clamp到[d7C4D1C,d7C4D20] | `retail_state_ops22.rs::sub_40a140` + `clamps_flag_gate_scaling_and_setup_match_decompile` | 5→10；15→15；25→20 | verified |
| `sub_40D650` | flag311!=0→(v2+1)*0.5否则v2 | `retail_state_ops22.rs::sub_40d650` + 同上测试 | 2.0/0→2.0；2.0/1→1.5 | verified |
| `sub_4108E0` | 同scale逻辑表值 | `retail_state_ops22.rs::sub_4108e0` + 同上测试 | 0.5/1→0.75；0.5/0→0.5 | verified |
| `sub_433890` | a1==1或f64²<a2→0；f60²>=a2→2；else1 | `retail_state_ops22.rs::sub_433890` + 同上测试 | 1→0；(1,0.5,4)→0；(3,0.5,4)→1；(3,2,4)→2 | verified |
| `sub_437E80` | result=20*a1；flag==1→table[result+1]=value；返回result*4 | `retail_state_ops22.rs::sub_437e80` + 同上测试 | a1=2→160,table[41]=0x1234；flag0不写 | verified |
| `sub_43C5D0` | lane=7C4BEC==1?a1&1:0；返回fields[lane] | `retail_state_ops22.rs::sub_43c5d0` + 同上测试 | fields[10,20] flag1/a1=3→20；flag0→10 | verified |
| `sub_45ED40` | 初始化record字段word12=573,word14=64,124=&word681714,132=&dword681718；两全局=1 | `retail_state_ops22.rs::sub_45ed40` + 同上测试 | rec[3]=573\|64<<16；rec31=0x681714,rec33=0x681718；w=1,d=1 | verified |
| `sub_49AA10` | 读u32表字节偏移8044*a1+152836*(a2%3)+g+10112/4 | `retail_state_ops22.rs::sub_49aa10` + `table_offset_toggle_and_mapping_match_decompile` | a1=2,a2=4,g0→0xABCD；a1=1,a2=0→0 | verified |
| `sub_53BE50` | *a2=!*a2并返回 | `retail_state_ops22.rs::sub_53be50` + 同上测试 | false→true→false | verified |
| `sub_52C6C0` | 0→2;1→4;else8 | `retail_state_ops22.rs::sub_52c6c0` + 同上测试 | 0/1/2→2/4/8 | verified |
| `sub_4528C0` | dword_676170=1; 676174=a1;676178=a2;返回a2 | `retail_state_ops.rs::sub_4528c0` + 同上测试 | (11,22)→返回22, flag=1,a=11,b=22 | verified |
| `sub_452910` | dword_676170=1; 67617C=a1;676180=a2;返回a2 | `retail_state_ops.rs::sub_452910` + 同上测试 | (33,44)→返回44, flag=1,a=33,b=44 | verified |
| `sub_452940` | dword_676170=1; 67618C=result;返回result | `retail_state_ops.rs::sub_452940` + 同上测试 | result55→返回55,flag=1,v=55 | verified |
| `sub_452960` | dword_676170=1; 676188=result;返回result | `retail_state_ops.rs::sub_452960` + 同上测试 | result66→返回66,flag=1,v=66 | verified |
| `sub_410420` | 若 byte(a1+1449)&1 则 dword(a1+2052)=0 | `retail_state_ops.rs::sub_410420` + `conditional_field_clear_and_three_global_clears` | flag0保留7；flag1→0；flag0xFE→0 | verified |
| `sub_411890` | 清 dword_5CCE98/9C/A0 | `retail_state_ops.rs::sub_411890` + 同上测试 | 输入(11,22,33)→(0,0,0) | verified |
| `sub_411AC0` | 各flag与对应CCE值均非0则清0 | `retail_state_ops.rs::sub_411ac0` + 同上测试 | flags(0,1,1)+值(11,22,33)→(11,0,0)；(1,0,0)→(0,0,0) | verified |
| `sub_418F10` | dword_5CCE74[0..3]各项*10 | `retail_state_ops.rs::sub_418f10` + `tenfold_multiply_zero_and_conditional_decrements` | [1,2,3]→[10,20,30] | verified |
| `sub_4194E0` | dword_5CCA3C=0 | `retail_state_ops.rs::sub_4194e0` + 同上测试 | 99→0 | verified |
| `sub_41AB40` | 两路：E2C≠0且E38[0]<2→E80[0]-=4；E34≠0且E40<2→E88-=4 | `retail_state_ops.rs::sub_41ab40` + 同上测试 | 两路(1,1,20,1,1,20)→(16,16)；条件0/阈值2都不减 | verified |
| `sub_41EAD0` | stride24 index6*a1：c8=a2,cc=a4,d0=a3；返回a3 | `retail_state_ops.rs::RetailSlotTable::sub_41ead0` + `slot_table_write_activate_and_clear_match_retail_layout` | a1=1,a2=AAAA,a3=CCCC,a4=BBBB→c8[6]/cc[6]/d0[6]正确且邻slot不变 | verified |
| `sub_41EB40` | active slot==0→-1；否则active=0,c0=-1,c4=0→1 | `retail_state_ops.rs::RetailSlotTable::sub_41eb40` + 同上测试 | 空slot→-1；激活后→1并清active/c4、c0=0xFFFFFFFF；再调用→-1 | verified |
| `sub_401600` | field1744<8则++（unsigned） | `retail_state_ops.rs::sub_401600` + `increment_and_flag_toggle_helpers_match_decompiled_ops` | 7→8→仍8；0→1 | verified |
| `sub_4017A0` | 返回第二参数a2 | `retail_state_ops.rs::sub_4017a0` + 同上测试 | 0xDEADBEEF→同值 | verified |
| `sub_401FD0` | 清字段+2352/+2356 | `retail_state_ops.rs::sub_401fd0` + 同上测试 | (9,8)→(0,0) | verified |
| `sub_4031B0` | byte1449 bit1取反后置bit4 | `retail_state_ops.rs::sub_4031b0` + 同上测试 | 0→0x12→0x10；0xFE→0xFC | verified |
| `sub_4031F0` | field1728=field1724；field1724=3 | `retail_state_ops.rs::sub_4031f0` + 同上测试 | (cur17,prev0)→(3,17) | verified |
| `sub_4038C0` | a1!=0 | `retail_state_ops.rs::sub_4038c0` + 同上测试 | 1→true、0→false | verified |
| `sub_415390` | 空函数（body仅`;`） | `retail_state_ops.rs::sub_415390` + `empty_functions_and_second_arg_identities_match_decompiled_bodies` | 调用无副作用 | verified |
| `sub_4153B0` | 空函数（body仅`;`） | `retail_state_ops.rs::sub_4153b0` + `empty_functions_and_second_arg_identities_match_decompiled_bodies` | 调用无副作用 | verified |
| `sub_415E00` | 空函数（body仅`;`） | `retail_state_ops.rs::sub_415e00` + `empty_functions_and_second_arg_identities_match_decompiled_bodies` | 调用无副作用 | verified |
| `sub_415E20` | 空函数（body仅`;`） | `retail_state_ops.rs::sub_415e20` + `empty_functions_and_second_arg_identities_match_decompiled_bodies` | 调用无副作用 | verified |
| `sub_4217A0` | 空函数（body仅`;`） | `retail_state_ops.rs::sub_4217a0` + `empty_functions_and_second_arg_identities_match_decompiled_bodies` | 调用无副作用 | verified |
| `sub_4298F0` | 空函数（body仅`;`） | `retail_state_ops.rs::sub_4298f0` + `empty_functions_and_second_arg_identities_match_decompiled_bodies` | 调用无副作用 | verified |
| `sub_4410A0` | 空函数（body仅`;`） | `retail_state_ops.rs::sub_4410a0` + `empty_functions_and_second_arg_identities_match_decompiled_bodies` | 调用无副作用 | verified |
| `sub_415360` | `__fastcall` 返回第二参数a2 | `retail_state_ops.rs::second_arg_identity` + 同上测试 | 0x12345678→同值；0→0 | verified |
| `sub_415E40` | `__fastcall` 返回第二参数a2 | `retail_state_ops.rs::second_arg_identity` + `empty_functions_and_second_arg_identities_match_decompiled_bodies` | 0x12345678→同值；0→0 | verified |
| `sub_4164F0` | `__fastcall` 返回第二参数a2 | `retail_state_ops.rs::second_arg_identity` + `empty_functions_and_second_arg_identities_match_decompiled_bodies` | 0x12345678→同值；0→0 | verified |
| `sub_416520` | `__fastcall` 返回第二参数a2 | `retail_state_ops.rs::second_arg_identity` + `empty_functions_and_second_arg_identities_match_decompiled_bodies` | 0x12345678→同值；0→0 | verified |
| `sub_4CB3E0` | 16 条天空带取色：`v26=(i+offset)%16`；`high_flag && v26>7` 时交换 per-band/ring 颜色，结果为 `[v10,v11,v12,v13,v14]` | `crates/nfs4-engine/src/sky.rs::retail_sky_band_colors` + 2 个 sky 测试 | pairfinal palette 17/ring 16：i=0→`[DCDC64,A0A0C8,A0A0C8,CDCD6E,0]`；i=15/offset15 wrap；v26=8 high_flag→`[A0A0C8,A0A0C8,ring[8],7373AA,0]` | partial（带色选择核心已对齐；几何/绘制 sub_4CB1B0→4CA9F0→4CA190 未移植，实际 v24/v23 未从 dump 取出） |
| `sub_469170` | setstate 缓存包装：key 1/4/13/14/15/21/104/106 的命中/直通规则，key1 的 bits==0 强制调用，key106 的 cache4>0 门控 | `crates/nfs4-engine/src/render_state.rs::RetailStateCache::set_state` + 3 个 render_state cache 测试 | pairfinal cache 值 0x10d6/1/0/ff/ff9696c8/1/0/1；baseline key 4/13/14/15/21/104/106 逐值相等并返回 CachedHit；key1 cache 0x10d6 vs baseline 0x1016 差 0xC0 仍未解释 | partial（缓存语义已移植；key1 与 baseline 差异未闭环，不能算全已证） |
| `sub_46CF80` | 先 flushwindow+pageflip；再 `(dword_7274F4&0x7fffffff)!=0` 时 `set_state(46,bits)` 并清零 | `render_state.rs::sub_46cf80_actions` / `take_pending_gamma` + `pending_gamma_bits_consume_once_and_use_sign_mask` / `sub_46cf80_actions_match_pairfinal_frame_state_sequence` | `FrameStateActions` 固定 flush/pageflip=true；baseline state[46] bits=0x3f7b9dcf 对应 gamma 0.9828767；非零 bits 消费一次后清零，0x80000000 不产生 gamma | verified |
| `sub_466A20` | 设备 id 注册：扫描 `byte_6833C8` 列表，不存在则在尾部加入 `a1`（sentinel -1 后移）；已存在则返回已有 id | `input.rs::register_device_id` + `active_binding_store_matches_pairfinal_device_list` | pairfinal `byte_6833C8` 仅 device0 + sentinel；依次写 15 个活动绑定后设备列表保持 `[0]`；合成 device5 去重、已有不重复 | verified（调用方只用副作用；返回值仅作 id/truthy） |
| `sub_4DF780` | 写活动绑定 `dword_81AAC0[slot]=raw`；若 low-byte kind 非0且非4，则注册 `raw>>28` 设备 | `input.rs::store_active_binding` + `active_binding_store_matches_pairfinal_device_list` | 用 pairfinal 活动 15 项逐槽写入结果逐项相等；kind2 dev5 注册到设备表；kind4 不注册 | verified |
| `sub_5211F0` | 每玩家 128 槽输入环写入：`idx=write_index&0x7f`，空槽写4B、mark used、cursor++；mode0 返回1；含 replay/网络等分支 | `input.rs::DriverInputRing::record` + `inputlive2_ring_has_72_repeated_flags7_entries_at_9_through_80` | inputlive2：从 write_index=265 写 72 次 flags7 后到337，填充 index9..=80 全 0x07000000；空槽/used 状态断言 | partial（mode0 空槽写环已对齐；replay/网络/双人模式分支未移植） |
| `sub_521520` | 从输入环 index 读每玩家 cache 并清 used flag，递增帧计数 | `input.rs::DriverInputRing::read_at` + `inputlive2_ring_has_72_repeated_flags7_entries_at_9_through_80` | inputlive2 full dump ring[9..=80]=0x07000000、used全0、cache[0]=0x07000000；测试逐个 read_at 得相同 cache 并清 used | partial（读环/清 used 已对齐；dword_8574D0 计数与 mode 分支未接入） |
| `sub_530080` | 文本表索引：`id < 0x959` 返回 `dword_89A34C + table[id]`，否则交 `sub_52FF20`；表为空时先经 `sub_52FE80` 装载 | `crates/nfs4-engine/src/retail_align_batch161.rs::retail_text_index_address` | pairfinal：`dword_89A34C=0x5BA1A20`，`table[0]=0x24EC`→`0x5BA3F0C`，`table[1849]=0x93DF`→`0x5BAADFF`（调用者 0x41460E 传 0x739=1849），`table[2362]=0xBD0B`→`0x5BAD72B`，块大小 `dword_5C399C=0xBD0C`；边界 2393 返回 None，2392 得 `0x33E3888F`（`table[2392]=0x2E296E6F`，2363 起已是字符串字节 `0x20444142`）；测试 `text_index_lookup_matches_pairfinal_offsets_and_2393_guard` | verified |
| `sub_54A790` | 16 槽定时器轮询：时钟 `dword_9E6D50` 与缓存 `dword_5C3AB8` 不同时扫描 16 个 16B 槽；到期且 busy=0 则置 busy、回调 `(eax 上下文, clock-next_due)`、返回值 OR、`next_due=clock+interval`，再清 busy | `retail_align_batch161.rs::poll_retail_timers` / `RetailTimerSlot` | pairfinal：`dword_9E6D50=0x0FE3`、`dword_5C3AB8=0x0FE0`，槽 0 `(0x5804A0,1,0x0FE1,0)`、槽 1 `(0x553C90,4,0x0FE4,0)`、槽 2 `(0x54A068,0,0x0FE0,0)`，其余 13 槽为 0；测试实际触发顺序与 elapsed 为 `(0x5804A0,2)`、`(0x54A068,3)`，不触发 0x0FE4 的槽 1，返回 `0x10 OR 0x01=0x11`，重排后 next_due 为 0x0FE4/0x0FE3；测试 `timer_poll_fires_pairfinal_due_slots_and_reschedules`、`timer_poll_respects_busy_and_reads_clock_after_callback` | verified |
| `sub_47EE80` | 从 `(*(u32*)(a1+0x16)) >> 16` 的索引起扫描 `0x68DB34` 的 280B 表项，首 dword 为 0 终止，用 `sub_47ED80` 比对空格分隔的名字，返回首个匹配项地址 | `retail_align_batch161.rs::find_retail_screen_entry` / `RetailScreenEntry` / `retail_screen_start_index` | pairfinal：表 `0x68DB34+280*i` 的分组为 0..=12、14..=23、25..=30、32..=38、40..=56、58..=70、72..=82、84..=95、97..=105，槽 13/24/31/.../106 首 dword 为 0；`dword_72939C=0x68C870` 且 `*(u32*)(0x68C870+0x16)=0x59` → 起始索引 0；测试从 0 查 `SAVE_GAME`→12、从 14 查 `pstitle`→23、从 13/24 查为 None（空槽终止）；测试 `screen_name_search_matches_pairfinal_groups_and_terminators` | verified |
| `sub_47ED80` | 将名字表复制到栈后以 `strtok(..., " ")` 切分，逐 token 与目标 `strcmp`；NULL 名或 NULL 目标返回 0 | `retail_align_batch161.rs::retail_screen_name_matches` | pairfinal 名字指针：索引 0 `0x7166B8`，索引 1 `0x7166C9`（`PSE_CONTINUE escape` 两个 token），索引 14 `escape DONE_AUDIO_OPTIONS`；测试 `escape`→1、`DONE_AUDIO_OPTIONS`→14、前缀 `continu` 不匹配、含 tab 不切分、空目标不匹配；测试 `screen_name_search_matches_pairfinal_groups_and_terminators` | verified |
| `sub_547340` | 行主序 3×3 左乘 retail Y 反向旋转：`row0=c*row0-s*row2`、`row1` 原样、`row2=s*row0+c*row2`，使用 `sub_547200` 的 f32 sin/cos | `retail_align_batch161.rs::retail_left_mul_y_inverse` | pairfinal 相机基矩阵 `0x66183C+12`（right/up/forward 九项）；调用者常量 0xBCCCCCCD(`-0.025`)、0xBE800000(`-0.25`)；turn 0 恒等，角 `-0.25` 时 sin=-1、cos≈1.48e-7，输出行 0 与输入行 2 差 <1e-5、行 2 与 `-row0` 差 <1e-5，中间行三项逐位拷贝；结果与 `retail_rotation_y_inverse` 左乘差 <1e-6，别名输入与先算后拷结果相同；测试 `y_inverse_left_mul_matches_decompiled_columns_on_pairfinal_basis` | verified |
| `sub_547410` | 行主序 3×3 左乘 retail Z 反向旋转：`row0=c*row0+s*row1`、`row1=-s*row0+c*row1`、`row2` 原样 | `retail_align_batch161.rs::retail_left_mul_z_inverse` | pairfinal 同一相机基矩阵；调用者 0x430934 压入常量 0x3C75C28F(`0.015`)；turn 0 恒等，第三行逐位拷贝，输出与 `retail_rotation_z_inverse` 左乘差 <1e-6，别名输入结果相同；测试 `z_inverse_left_mul_matches_decompiled_columns_on_pairfinal_basis` | verified |
| `sub_49F240` | 文本宽度：空文本→5；`dword_729284!=0` 时 `trunc(measure*640.0/3840)`，否则 `trunc(measure)`；调用前 `sub_49F4B0` 规范化 selector | `retail_align_batch161.rs::retail_text_extent`（宽度测量调用未移植） | pairfinal：`dword_729284=1`，`flt_59799D` 位于 `0x59799D` 的 dword bits `0x44200000`=640.0，`dword_853A98=3840`，`dword_5C3998=0`；测试 3840→640、1920→320、21.0→3（3.5 截断）、-7.5→-7、空→5；测试 `text_extent_scaling_matches_pairfinal_640_over_3840_constants`（`sub_52F9D0`/`sub_552840` 的字形测量未移植） | partial |
| `sub_49F990` | 文本绘制前处理：selector 18/36→0；门控文本非空且 `(a6 & 0xFF000000)!=0`；模式 1/4 减全宽、2/5 减 `trunc(width/2)`（宽度取 int16），其余不变，再交 `sub_49DB30`/`sub_49E6D0` | `retail_align_batch161.rs::place_retail_text` / `RetailTextPlacement` | pairfinal：`dword_729284=1` 使 `sub_49DB30` 把颜色写到 `dword_5C09A0=0xFFC0C0C0`，顶字节 0xFF 通过门控；配合 640 宽：x=1000 时模式 2/5→680、模式 1/4→360、模式 3 不变；selector 36/18→0；alpha=0、空串、None 不调用测量闭包；宽度 int16 截断 `0x10003`→3；测试 `text_placement_matches_sub_49f990_align_modes_and_alpha_gate`（`sub_49DB30`/`sub_49E6D0` 绘制提交未移植） | partial |
| `sub_548540` | 资源装载前段：`size=sub_54D640` 结果非 0 时按 `1000 + size/270` 计算并调用 `sub_564690`，随后 `sub_545990(name,size,flags)` 分配，成功后更新 `dword_5C399C=size` 并调用全局回调 `dword_5C6214`，失败以 `sub_545B30` 释放 | `retail_align_batch161.rs::retail_load_request_budget`（分配/回调链未移植） | pairfinal：`dword_5C399C=0xBD0C`（48396）且 `0xBD0C/0x10E=179`，`1000+179=1179`；同一 0xBD0C 等于文本块总字节数（0x24EC 表 + 字符串，最后偏移 0xBD0B+1），`dword_5C6214=0x55E340` 非空；测试 `load_request_budget_uses_1000_and_270_constants`；`sub_5646F0` 返回 1000、`sub_564700` 返回 0 | partial |
| `sub_42E1F0` | 引擎开且 voice_id≠−1：special id 低字节=(a3*7C3D00*5CEFEC)>>14，否则=a3&FF；高字节=a4；关引擎→Inactive，id=−1→NoVoice | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_42e1f0` + `voice_gain_pan_and_release_ranges_match_decompile` | 33*1024*256>>14=528→低字节16；普通 a3=200→200、a4=9；关引擎 Inactive；id=−1 NoVoice | verified |
| `sub_42E0F0` | gate=(729284==0 且 5AEBF4≠0)；低字节=(a2*50*7C3D00)>>14，高字节=64 | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_42e0f0` + `voice_gain_pan_and_release_ranges_match_decompile` | 10*50*16384>>14=500→低字节244、高字节64；gate=false→None | verified |
| `sub_42E290` | 引擎开→低字节=(a3*127*7C3D08)>>14，高字节=a4；关引擎→None | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_42e290` + `voice_gain_pan_and_release_ranges_match_decompile` | 100*127*16384>>14=12700→低字节156、flag=7；关引擎→None | verified |
| `sub_413330` | a2=0→pan 49152，a2=2→0，其他→0x3FFF；slot=(random%0xC)+32，音量127、字段64 | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_413330` + `voice_gain_pan_and_release_ranges_match_decompile` | random=47→47%12+32=43；三档 pan=49152/0/16383 | verified |
| `sub_41F4C0` | v4=(100*a2)>>7 上限127；mode 7C3CE4==1→Special；a1≠0→Direct(a1)；否则 Volume(v4) | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_41f4c0` + `voice_gain_pan_and_release_ranges_match_decompile` | a2=200→156→上限127=Volume127；a2=128→100；a2=0→0；a1=5→Direct5；mode→Special | verified |
| `sub_413E80` | mode0→event39，mode1→event40；tick<deadline→None；否则 deadline=tick+120 并返回 event | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_413e80` + `voice_gain_pan_and_release_ranges_match_decompile` | deadline100：tick99→None 且 deadline100；tick100→Some39、deadline220；tick219→None；mode1 tick500→Some40、deadline620 | verified |
| `sub_42ED40` | 五槽重置为 0,0,240,120,0；释放同一 index；显式 index==5 分支也释放5 | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_42ed40` + `voice_gain_pan_and_release_ranges_match_decompile` | index=5→(0,0,240,120,0, released_voice=5) | verified |
| `sub_427670` | scale=(7C4BE4≠0?10000:5625)；v7=127*(scale−a1)/scale 整数截断；<0→0 | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_427670_volume` + `numeric_step_clamp_and_ratio_formulas_match_decompile` | a1=0→127；a1=2812@5625→357251/5625=63；a1=6000→0；scale10000 a1=5000→63、a1=10000→0 | verified |
| `sub_40FE70` | byte1449 符号位→current=target；否则每步±step 向 target，越过即吸附 target | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_40fe70` + `numeric_step_clamp_and_ratio_formulas_match_decompile` | 0→3→9→10（0+3,*）；10→7→1→0；5 force→10 | verified |
| `sub_43ECA0` | dist>a4 且 abs(a4)≠0→+84=dist/a4，否则0；同时拷贝 a2 三 dword 到 +20/+24/+28 | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_43eca0` + `numeric_step_clamp_and_ratio_formulas_match_decompile` | xyz=[1,2,3] 拷贝到 xyz_20；5/3=1.6667；5,6→0；5,0→0；5,−2→−2.5 | verified |
| `sub_401670` | computed=41D600*a2+a3，大于 limit 则夹到 limit；7C4CF0≠0 翻 +2055 符号位0x80；byte1449&2 再翻一次 | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_401670` + `numeric_step_clamp_and_ratio_formulas_match_decompile` | 25,limit20→20；12→12；单 flip→−20；双 flip→20 | verified |
| `sub_404680` | state/contender 存在且 metric>6.5；laps>1→timeout=1280*(laps−1)，否则640；tick−start>timeout→信号24 | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_404680` + `numeric_step_clamp_and_ratio_formulas_match_decompile` | laps1：delta641>640→Some24，delta640→None；laps3：2561>2560→Some24，2560→None；metric=6.5 不严格大于→None | verified |
| `sub_401B90` | +1460/+1456/+1772 清零；+1732&0xF31F 再&~0x10；+1449&0xC3；尾调 401B30 外部 | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_401b90` + `numeric_step_clamp_and_ratio_formulas_match_decompile` | 全1 初值→handler0、contender0、flags1732=0xF30F、flags1449=0xC3、mode1772=0 | verified |
| `sub_41E620` | threshold=150.0；field1524=0 时若有 7C4CFC 乘 0.9，若有 7C4CF8 再乘 0.6；dist<threshold→true | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_41e620` + `mask_gap_and_distance_guards_match_decompile` | dist149→true、150→false；0.9 阈值135（135→false、134.9→true）；双乘子阈值81（81→false、80.9→true）；field1524≠0 忽略乘子 | verified |
| `sub_41E6B0` | 返回 !(gap_aggregate≠0 或 (byte[dword_5CD09C+4*a1+1]&2)≠0) | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_41e6b0` + `mask_gap_and_distance_guards_match_decompile` | gap/bit1 任一 true→false；两者 false→true | verified |
| `sub_41DE40` | mask 在最低与最高 set bit 之间有 0 bit→true；mask=0→false；跨度32 | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_41de40` + `mask_gap_and_distance_guards_match_decompile` | 0→false；0xFFFFFFFF→false；0x7E→false；0xE7→true；0x80000001→true | verified |
| `sub_41DDA0` | 对 pos−2..pos+2（按 65A9D0 各 wrap 一次）的 sub_41DE40 结果 OR | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_41dda0` + `mask_gap_and_distance_guards_match_decompile` | pos0,len10 的访问序列=[8,9,0,1,2]；pos9 gap→true；全连续→false | verified |
| `sub_41E9F0` | free_slot 存在且 0<=a1<256；table[a1]→slot.key；0→None；非0→tick、state2、flag1、flag0，返回 slot | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_41e9f0` + `mask_gap_and_distance_guards_match_decompile` | table[1]=42、free3、tick900→Some3 且 (key42,tick900,state2,flag_a1,flag_b0)；table[0]=0→None 且 key0；a1=256→None；free=None→None | verified |
| `sub_4084B0` | 4槽池：优先 state0→state1、field2=0；否则首个 state2→清 count 个 referenced +4 字节、count0、field2=0、state1 | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_4084b0` + `mask_gap_and_distance_guards_match_decompile` | slot2 state0→Some2,(state1,field2=0)；slot1 state2/count2→Some1, flags=[false,false,true],count0；无候选→None | verified |
| `sub_419780` | position(+20/+24/+28)=direction(+76/+80/+84)*speed2084；清 +88/+92/+96、word+420、+1296、+1300、+1496（开头 4F4590 外部） | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_419780` + `pose_progress_lookup_and_table_extraction_match_decompile` | dir=[1,2,−3]*2.5→pos=[2.5,5,−7.5]；七个清零字段均0 | verified |
| `sub_41AC70` | 1449&0x10 gate；mismatch(1448&0x200 vs 7C4CF0)→首调−512；abs(v3)∈(200,300)→清0x10 | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_41ac70` + `pose_progress_lookup_and_table_extraction_match_decompile` | flag true/mismatch/−256→first_arg −512,magnitude256,cleared；200/300→false；201/−299→true；flag false→None | verified |
| `sub_4094D0` | bit=bits[action]；mask&bit≠0→false；action 2..17→mask 置 bit，其他→mask 清 bit；返回true | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_4094d0` + `action_masks_and_state_cleanup_match_decompile` | action2 mask0→4；重复→false 且 mask4；action17→4 与 1<<17；action1 mask0→true；action20 mask3→true且3；action18 present→false | verified |
| `sub_412240` | 清1692 bit0；顺序扫 matches，首个 true→置bit0 返回 Some(i)；否则 None | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_412240` + `action_masks_and_state_cleanup_match_decompile` | [false,false,true,true]，flag 0xFE→Some2 且 flag0xFF；[false,false]，flag0xFF→None 且0xFE；[true]，flag0→Some0 且1 | verified |
| `sub_402970` | mode684==4 或 penalty100≠0 或不合格→0；base=1，target→101；+100/+10/+200；progress60<8→(4*count20+3*count40+base+frac44) as i32，否则 base | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_402970` + `score_timer_combo_and_event_guards_match_decompile` | 普通：4*2+3*3+1+0.5=18.5→18；target+三 flag：base411、+41+0.75→452；progress60=8→411；early→0 | verified |
| `sub_40D080` | 2100≠1→Idle；1448&0x40 且 tick>2096→CallRewind(1,0)；否则 ClearTimer(+2088=0) | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_40d080` + `score_timer_combo_and_event_guards_match_decompile` | (1,true,101,100)→CallRewind；(1,true,100,100)→ClearTimer；flag false→ClearTimer；state0→Idle | verified |
| `sub_4206B0` | flag 5CF0A0≠0→5CF098=−1、flag=0，返回 reset_result；否则返回 first_result | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_4206b0` + `score_timer_combo_and_event_guards_match_decompile` | flag1,value123,first7,reset9→value−1,flag0,ret9；flag0→ret7,value123不变 | verified |
| `sub_42E790` | 依次 release 4..=11 与 14..=38；返回最后循环值38 | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_42e790` + `voice_gain_pan_and_release_ranges_match_decompile` | 共33个 id；ids[0,7,8,32]=(4,11,14,38)；不含12/13/39；返回38 | verified |
| `sub_421C10` | 5CEFDC≠0→None；7C4BEC==1→a5?pan49152且path_a1+=14:pan0x3FFF；否则pan=a4；仅 mode10且a2==4 才判 random%range<=0x32 | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_421c10` + `voice_gain_pan_and_release_ranges_match_decompile` | init true→None；a4=777→Some(path7,777)；4way+a5→path21,pan49152；4way无a5→path7,pan16383；sample150/range100→Some777，151/100→None | verified |
| `sub_41CA10` | v13=int(speed2084*a2*(1/6))，夹[a3,a4]；state2100==1 取负；按 7C4CF0≠(byte1449&2==0) 选符号；pos+delta 按轨道长 wrap 一次 | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_41ca10` + `pose_progress_lookup_and_table_extraction_match_decompile` | speed12,a2=1,1/6→2；pos999→1；reverse→999；state1+flag→1；a3=10→10；speed1000→夹150；speed900→idx150 | verified |
| `sub_41D060` | a1 缺失→−1；否则 table[dword_5CD09C+4*idx]，idx=sub_41CA10(a1,(float)dword_87EE74,0,150) | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_41d060` + `pose_progress_lookup_and_table_extraction_match_decompile` | missing→−1；idx150→table[150]=0x1234；由 speed900,a2=1,1/6 算得 idx150→0x1234 | verified |
| `sub_41D0D0` | 三次 lookup：angle、angle−halfwidth+0.5、angle+halfwidth−0.5；同 pos248，写 +1476/+1480/+1484 | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_41d0d0` + `pose_progress_lookup_and_table_extraction_match_decompile` | pos10,angle5,width2→角度5.0/3.5/6.5；lookup=pos*1000+angle*10→[10050,10035,10065] | verified |
| `sub_41BC40` | entry gate；state1 需40CCC0，成功后 state2 返回1；state2 需40CB50→state1 返回0否则返回1；其他→state2 返回0，1448&2 再触发 event(7C4CF0,0)+state1 | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_41bc40` + `action_masks_and_state_cleanup_match_decompile` | gatefalse→原state,0；state1 gfalse→1,0、gtrue→2,1；state2 gfalse→2,1、gtrue→1,0；state0 noflag→2,0；state5 flag→1,0,event77 | verified |
| `sub_4205E0` | 7C3C18≠0→None；否则 5CEA5C≠0 取 result_a；5AEBF8≠0且5CEA7C≠0→5CEA7C=0 取 result_b | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_4205e0` + `action_masks_and_state_cleanup_match_decompile` | locked→None/flag5；a5c+b→Some22、flag0；b false→Some11、flag5；a7c0→Some11 | verified |
| `sub_43AEA0` | 从 [a1+4]+248 拷贝 0x50 字节到 a1+120；sub_439FE0 外部 | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_43aea0` + `pose_progress_lookup_and_table_extraction_match_decompile` | 0x50 字节模式拷贝后 dst==src；dst[0x4F]=0x5A+0x4F=0xA9 | verified |
| `sub_407C60` | 20字节步长表项拆包：byte0、u16@2、u16@4、byte6（以 a1+1736 为索引） | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_407c60_entry` + `pose_progress_lookup_and_table_extraction_match_decompile` | index2 记录→(0x11,0x4433,0x6655,0x77)；index3 超出60字节表→None | verified |
| `sub_404360` | road node = [a1+1908] 指向首 dword >>16；raw pointer 原样传递 | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_404360` + `pose_progress_lookup_and_table_extraction_match_decompile` | 0x12345678>>16=0x1234=4660；raw 0x00ABCDEF 透传 | verified |
| `sub_40A560` | gates 7C4D14==0、1680<=0、a2&4、a1&8、!(a2&0x20)、41DD20(...)==0；target变化清streak；++streak；streak>table_limit(24*488)→timer=table_timer,streak=0 | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_40a560` + `score_timer_combo_and_event_guards_match_decompile` | flags8/4,target5,limit2,timer30,call0：streak1→2→第3次>2→Some30,timer30,streak0；timer30 阻断下次；callresult1/flags缺失→None | verified |
| `sub_419880` | word420==0 且 value128>0.9→field1496=0、byte1105=0xFF 并 true；否则 false | `crates/nfs4-engine/src/retail_align_batch159.rs::sub_419880` + `score_timer_combo_and_event_guards_match_decompile` | (0,1.5,0.9)→true 且 (0,0xFF)；(0,0.9,0.9)→false；word1→false 且字段不变 | verified |
| `sub_4B24B0` | 转向盘按键累加：enabled 时 key=19200→+2、19712→−2、32→0；位置夹在 ±10 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_4b24b0` + `wheel_key_accumulator_uses_pairfinal_0_4_and_10_limits` | pairfinal dump dword_741A4C=0/flt_741A50=0/flt_741A54=0；0x59871B=0.4、0x598723=10.0；9.5+2→10.0、0→2→0、enabled=false→0；测试名 `wheel_key_accumulator_uses_pairfinal_0_4_and_10_limits` | verified |
| `sub_461BA0` | 接触状态分级：abs(field672−field412) 依次与 11/6/3 比较得 5/4/3；否则 field672<−5→1、≥1→2、其余 0 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_461ba0` + `contact_state_classifier_matches_pairfinal_racer0_and_thresholds` | pairfinal 0x593BB5/0x593BBD/0x593BC5/0x593BCD=11.0/6.0/3.0/−5.0；racer0 field412=0.1568068116903305、field672=0→0；7→4、12→5、4→3、−5.5@−6→1、1→2；测试名 `contact_state_classifier_matches_pairfinal_racer0_and_thresholds` | verified |
| `sub_461C90` | 接触响应：816=0 直接返回；状态 0 按 0.005 更新 740/748，状态 1/3/4/5 按 0.05/0.01/0.05/0.09 阈值加减 0.32 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_461c90` + `contact_response_matches_pairfinal_racer0_and_each_state_constant` | pairfinal 0x5B215C/0x5B2174/0x5B2178/0x5B217C/0x5B2180=0.005/0.32/0.09/0.05/0.01；racer0 816=65536、708=0、740=3.2710037456418206e-10→0.00063079869、748=1.8637269575520067e-43→0.00036972045；测试名 `contact_response_matches_pairfinal_racer0_and_each_state_constant` | verified |
| `sub_4948B0` | 32 项 glow 表推进：remaining≠0 且 stamp<time 时递减计数、位置按 1/128 速度累积，stamp bit2 置位时速度与尺寸速率乘 damping | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_4948b0` + `glow_table_uses_pairfinal_4066_time_and_one_128th_step` | pairfinal dword_9E6D54=4066、0x597410=0.0078125、32 项全 0；合成 stamp=4067/4069、damping=0.5：pos=[1.09375,2.1875,3.375]、size=4.75、vel=[2,4,8]、size_rate=16；测试名 `glow_table_uses_pairfinal_4066_time_and_one_128th_step` | verified |
| `sub_49DA90` | alpha≠0xFF 时各 B/G/R 字节乘 alpha/255 后截断，alpha 写 0xFF | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_49da90` + `alpha_unpack_uses_pairfinal_one_over_255_and_truncation` | pairfinal 0x59792D=0.00392156862745098（1/255）；alpha=102、B/G/R=10/50/100→4/20/40 且 A=255；alpha=128 时通道 1 的 0.50196 截断为 0（ties-even 会得 1）；alpha=255 identity；测试名 `alpha_unpack_uses_pairfinal_one_over_255_and_truncation` | verified |
| `sub_4C08B0` | 深度：word420≠0 时 v6=0.0076388889*f1088*0.125，否则 v6=f2420；v9=32500/0.0076388889*(−v6) 夹在 ±10000 并截断为 i32；另一输出为 abs(源值) | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_4c08b0` + `depth_formula_uses_pairfinal_constants_and_clamps_at_10000` | pairfinal 0x67613C=0.0076388888992369175、0x598C08=0.125、0x598C10=32500.0、0x598C14=−10000.0；f1088=1.0→depth −4062（−4062.5 截断）；v6=0.0009550961549393833→−4063（−4063.5 截断而非 −4064）；越界 f2420=1→−10000；测试名 `depth_formula_uses_pairfinal_constants_and_clamps_at_10000` | verified |
| `sub_4B92C0` | 将 a2 量化到 a1 的最近倍数后夹到 [0,1]；1.0/0.5 比较来自固定 bits | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_4b92c0` + `quantize_uses_half_constant_and_clamps_to_unit_range` | 反编译固定常量 0x3F800000=1.0f、0x3F000000=0.5f；0.25 对 0.6→0.5、0.25 对 0.625（frac=0.5 进位）→0.75、a1=0.0/a2=0.7→0.7、a1=2.0/a2=2.0→1.0；测试名 `quantize_uses_half_constant_and_clamps_to_unit_range` | verified |
| `sub_4CA190` | 4 槽 32B 状态初始化：指针槽相对偏移 64/96/128/160，颜色与 0xFF000000 或，清零 +4/+6/+24，写入 0x3F800000 比例 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_4ca190` + `quad_state_sets_alpha_mask_unit_scales_and_pointer_offsets` | 反编译常量 1065353216=0x3F800000 与 0xFF000000；颜色 0x00123456→slot 颜色 0xFF123456、0x00ABCDEF→0xFFABCDEF；pointers=[64,96,128,160]、flags a38=false→8、a38=true→0、scale 位为 0/0/1/0/1/1/0/1；测试名 `quad_state_sets_alpha_mask_unit_scales_and_pointer_offsets` | verified |
| `sub_461350` | 查首个 kind=72 的标记点，按 a1+52..84 的 3x3 basis 与 a1+8..16 原点变换成世界坐标 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_461350` + `tagged_point_scan_selects_kind_72_and_uses_racer_basis` | pairfinal racer0 basis 0x661D98+52..84 与 position(−80.789093,8.288075,64.950691)；kind=72 local=(2,0,0)→(−81.961563,8.288076,63.330631)；kind=71→None；固定 kind 字节 72、64B kind stride、+92 点偏移；测试名 `tagged_point_scan_selects_kind_72_and_uses_racer_basis` | verified |
| `sub_4AFED0` | HUD 项布局：field110=clamp(field108,field100)、field114=field110+field112−1；+42=200、+44=16*field108+57、边界 −16/+2/−18 与箭头 16 标志 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_4afed0` + `hud_layout_130_uses_200_16x57_and_16px_arrow_flags` | 反编译固定常量 200、16*3+57=105、16、+2、−16、−18；field12/14/100/104/108/112=(100,50,10,0,3,4)→field110=3、field114=6、field104=4、field126/134=284、field124=52、field132=137、flag136/138=16；越界 field108=99 夹到 10、field114=13、flags=0；测试名 `hud_layout_130_uses_200_16x57_and_16px_arrow_flags` | verified |
| `sub_4B1850` | HUD 标签布局：field96≠0/0 与 flag bits 0x10/0x20 组合写 +40/+42/+44/+38 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_4b1850` + `hud_label_layout_uses_135_219_151_244_and_flag_bits` | 反编译常量 x+6、135/219/151/244、16*field122+5、+16、−5−16*field122；field12/14=20/30、field122=2：0x10→(26,135,37,46)、0x30→(26,135,37,−7)、0x20→42=219、field96=0/0x10→(26,151,30,16)、field96=0→(20,244,30,16)；测试名 `hud_label_layout_uses_135_219_151_244_and_flag_bits` | verified |
| `sub_4ADAD0` | 表驱动 HUD 布局：table_5B926E[idx] 写 +14/+98，table_5B9258[idx]+140 写 +12；+100≠0 时按 214−field42、+12 步进 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_4adad0` + `hud_table_layout_uses_pairfinal_6_and_90_tables_and_140_214_12_constants` | pairfinal 0x5B9258 前 11 项全 6、0x5B926E 前 11 项全 90；idx0、field98=0、field100=1、field42=200、field40=10→field98=90、field12=214、field40=14；field100=0、field12=200→188；固定 140/214/12；测试名 `hud_table_layout_uses_pairfinal_6_and_90_tables_and_140_214_12_constants` | verified |
| `sub_482770` | 矩形命中：large mode 严格矩形边界；否则左 −15、上 −1、右 +10 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_482770` + `menu_hit_test_uses_pairfinal_cursor_and_padding_constants` | pairfinal mode dword_729284=1、dword_726E50=0、cursor=(365,460)→−1；rect(300,450,100,20)：large (365,460)/(365,469)→0、(365,470)→−1；small (286,450)→0、(285,450)→−1、(409,450)→0、(410,450)→−1、(286,449)→−1；测试名 `menu_hit_test_uses_pairfinal_cursor_and_padding_constants` | verified |
| `sub_481880` | 另一矩形命中：large mode 右边界再减 12；small mode 同 482770 的左 −15/上 −1/右 +10 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_481880` + `menu_hit_test_uses_pairfinal_cursor_and_padding_constants` | pairfinal 0x726C9C 表 5 矩形=(295,187,66,17),(295,217,63,17),(295,247,53,17),(295,277,67,17),(295,307,40,17)，cursor=(365,460)→−1、(300,190)→0；large x=349→−1、x=348→0（右界 295+66−12=349）；测试名 `menu_hit_test_uses_pairfinal_cursor_and_padding_constants` | verified |
| `sub_4A4DB0` | racer +676 排名映射：mode=2 时用 0x5B8808 的 tier 行（tier 初值2，可按 7C4D54/7C4D10 调为0/1）；否则用 0x5B87F6 表 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_4a4db0` + `rank_mapping_uses_pairfinal_rank_list_and_both_tables` | pairfinal ranks [8,7,6,5,4,3,2,1]→fallback [0,4,8,12,16,20,25,30]；表 0x5B87F6=[30,25,20,16,12,8,4,0]；mode2/tier2 rank1/4/8→20/10/2；tier1（7C4D54=1,7C4D10=1）rank1→15；rank0 或9→None；测试名 `rank_mapping_uses_pairfinal_rank_list_and_both_tables` | verified |
| `sub_4D1B00` | 视图向量选择：句柄存在且 count≠0 用向量对；selector=1 且 count≤1 只把 x 清 0，count>1 取 second；否则默认向量 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_4d1b00` + `view_vector_selector_matches_pairfinal_vector_and_selector_quirk` | pairfinal dword_7CBAD0=0x5DB1408、count=1、first=(−0.49888197,0.50659442,−0.64220208)、dword_661968[0]=0、fallback 0；selector=true/count=1→(0,0.50659442,−0.64220208)；count=2→second=(7,8,9)；count=0→fallback；测试名 `view_vector_selector_matches_pairfinal_vector_and_selector_quirk` | verified |
| `sub_484BD0` | 菜单音频优先级：kind1/2/3/4/6/7/默认=0；kind5 需 flag726E78、min_x<cursor_x<max_x；cursor_y<near_y 且 flag726E70→3；max_y 与 7C4D64/74 门槛决定 3/4 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_484bd0` + `audio_priority_uses_kind5_thresholds_and_pairfinal_zero_state` | pairfinal dword_726C14=0、cursor=(365,460)、729284=1→0；合成 kind5 min_x=10/max_x=100/near_y=60/max_y=200、cursor(50,50)、flag70=1→3；y=70→0；flag70=0→0；y=250 且 e64-1>e74→4；e64=6/e74=5 且 near_y=260→3；测试名 `audio_priority_uses_kind5_thresholds_and_pairfinal_zero_state` | verified |
| `sub_4EECD0` | 56B 顶点记录复制到 132B 槽：三条链接=32*src+base，6 个浮点按 32,44,36,48,40,52 重排，字标签与 flag 位映射 4→1/8→2/1→4/2→8 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_4eecd0` + `vertex_record_copy_reorders_floats_links_and_flag_bits` | 反编译固定 stride：32 倍索引、132B 槽、链接偏移 8/12/16、浮点 32..52；base=0x1000、indexes(1,2,3)→[0x1020,0x1040,0x1060]；floats [10..15]→[10,13,11,14,12,15]；flags=0x0F 且原值 0xA0→0xAF、returns_dest=true；flags=0→returns_dest=false；测试名 `vertex_record_copy_reorders_floats_links_and_flag_bits` | verified |
| `sub_4ECDA0` | 索引在 [0,group_count) 时，对 group 的 count 个三元点同时按 x/y/z 三因子缩放三个并行数组；越界原样返回 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_4ecda0` + `vertex_group_scaling_applies_three_axes_and_index_guard` | 反编译固定 12B 点 stride、group 计数 +328、数组索引 +264；group_count=2、counts=[1,3]、scales=[2,0.5,3]：第1组点0(1,2,3)→(2,1,9)、第3组点2(7,8,9)→(14,4,27)，三数组相等；index=2/−1 不变；测试名 `vertex_group_scaling_applies_three_axes_and_index_guard` | verified |
| `sub_49F590` | 比较两个三整数元组，按第三→第一→第二优先级返回 −1/0/1 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_49f590` + `date_triplet_compare_uses_third_first_second_precedence` | 反编译固定返回值与 order：third 3<4→−1、3>2→1；third 相等时 first 4>3→1；first 相等 second 5<6→−1、5>4→1、全等→0；pairfinal dword_7C3C10=0 走 sscanf 分支；测试名 `date_triplet_compare_uses_third_first_second_precedence` | verified |
| `sub_4724C0` | 音频音量字节查表：a3≥5 或入口为空→0；否则 entry[4*a3+a2+903] 乘 pairfinal 0.05 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_4724c0` + `audio_volume_lookup_uses_pairfinal_0_05_and_tier_guard` | pairfinal 0x5944BB=0.05；a2=1、entry[904]=20→1.0；tier1 entry[908]=7→0.35；tier2 entry[912]=3→0.15；tier5→0、None→0；固定偏移 903 与 4*a3；测试名 `audio_volume_lookup_uses_pairfinal_0_05_and_tier_guard` | verified |
| `sub_475BD0` | 句柄入口存在返回 entry+900 的 u16，否则固定 128 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_475bd0` + `audio_context_word_and_float_comparison_use_fixed_constants` | 反编译常量 128 与偏移 900；entry[900..902]=0x34,0x12→0x1234=4660；None→128；测试名 `audio_context_word_and_float_comparison_use_fixed_constants` | verified |
| `sub_49F770` | 浮点比较核心：a≥b 时 a≠b→1、相等→0，否则 −1 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_49f770` + `audio_context_word_and_float_comparison_use_fixed_constants` | 反编译固定 −1/0/1：1.0 vs2.0→−1、2.0 vs1.0→1、1.0 vs1.0→0；pairfinal dword_7C3C10=0 时先 sscanf 失败回退 0.0；测试名 `audio_context_word_and_float_comparison_use_fixed_constants` | verified |
| `sub_4730E0` | 句柄字段查询：a2>1→0；否则取 handle+802+2*a2 处未对齐 i32 算术右移 16 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_4730e0` + `shifted_word_lookup_uses_802_and_806_offsets_and_bounds` | 反编译固定 offset 802、index 界限 1、越界返回 0；handle[804..806]=0x34,0x12→4660；handle[806..808]=0x78,0x56→22136；a2=2→0；None→0；测试名 `shifted_word_lookup_uses_802_and_806_offsets_and_bounds` | verified |
| `sub_473180` | 同字段查询，offset 806，a2>1 或空句柄→−1 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_473180` + `shifted_word_lookup_uses_802_and_806_offsets_and_bounds` | 反编译固定 offset 806、index 界限 1、越界返回 −1；handle[808..810]=0xBC,0x1A→0x1ABC=6844；handle[810..812]=0xDE,0x1F→0x1FDE=8158；a2=2→−1；None→−1；测试名 `shifted_word_lookup_uses_802_and_806_offsets_and_bounds` | verified |
| `sub_451A70` | 模式=2 时把 +32 浮点截断为整数减 1，0..7 索引 0x5B07E0 表，否则 −1 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_451a70` + `mode_two_table_lookup_uses_pairfinal_5b07e0_values` | pairfinal 0x5B07E0 前8项=[−1,−1,4,35,31,16,18,2]；mode2 field32=3→4、4→35、5→31、6→16、7→18、8→2、9→−1、0→−1；mode1→−1；测试名 `mode_two_table_lookup_uses_pairfinal_5b07e0_values` | verified |
| `sub_47A600` | 打包三字节为颜色字：v6 低字节、v5<<8、v4<<16、高位固定 0xFF | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_47a600` + `alpha_pack_sets_ff_high_byte_and_shifts_channels` | 反编译固定 0xFF000000、shift8、shift16；(0x12,0x34,0x56)→0xFF123456；全 0→0xFF000000；全 0xFF→0xFFFFFFFF；(1,2,3)→0xFF010203；测试名 `alpha_pack_sets_ff_high_byte_and_shifts_channels` | verified |
| `sub_46C970` | 新状态 = dword_7C4CF4 XOR（*a1==1），并透传 sub_46C900(a2) 返回值 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_46c970` + `control_flag_xor_uses_pairfinal_7c4cf4` | pairfinal dword_7C4CF4=0、dword_686370=0；(a1=1,cf=0)→1、(0,cf=0)→0、(1,cf=1)→0、(0,cf=1)→1；callee_result=0x77 透传，(a1=1,cf=0)→(1,0x77)；测试名 `control_flag_xor_uses_pairfinal_7c4cf4` | verified |
| `sub_487B60` | gamma 入口：dword_8287C0 bit0 置位时 byte+8 OR 1；否则写 float+112=dword_7C3D60 + dbl_596512（f64 中间）并标记调用 sub_4BC770 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_487b60` + `gamma_entry_uses_pairfinal_float_sum_without_old_flag_clear` | pairfinal dword_8287C0=0x8（bit0=0）、0x7C3D60=0.982876718044281、0x596512=−0.75；相加→0.232876718，另测 flag 路径 0x10→0x11 且 value 保持5.0；测试名 `gamma_entry_uses_pairfinal_float_sum_without_old_flag_clear` | verified |
| `sub_477180` | 由 (count−1)*a1+0.5 截断取索引并夹到 [0,count−1]；68C2F8 非零时用 68C2FC++；输出表 bytes 转为有符号字节 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_477180` + `sample_index_uses_pairfinal_half_and_clamps_with_override` | pairfinal dbl_5946AE=0.5、dword_68BFD4 全 0；count=10、a1=0.5→index5（表[24..26]=0x7F,0x80→(127,−128)）；a1=2.0→夹到9→(0x11,0x22)；a1=−1.0→夹到0；override cursor=2→(0x33,0x44) 且递增为3；空表→(−1,0)；测试名 `sample_index_uses_pairfinal_half_and_clamps_with_override` | verified |
| `sub_4817A0` | 类目矩形光标定位：large mode 用 right−32/bottom−14，否则 right−2/bottom−2；有效索引返回回调结果，越界返回原索引 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_4817a0` + `cursor_update_uses_pairfinal_rect_and_32_14_or_2_2_margins` | pairfinal dword_726CF0=5、dword_729284=1、rect0=(295,187,66,17)；large→cursor(329,190)、callback=7；small→(359,202)、callback=8；rect1(295,217,63,17) large→(326,220)；index=2/−1→Unchanged；测试名 `cursor_update_uses_pairfinal_rect_and_32_14_or_2_2_margins` | verified |
| `sub_4826F0` | 0x726E1C 表的光标定位：有效索引取 right−2/bottom−2 并返回回调值，越界返回原索引 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_4826f0` + `cursor_update_small_rect_uses_minus_2_and_index_guard` | pairfinal dword_726E50=0 故任意索引→Unchanged；合成 rect(100,200,40,20)→cursor(138,218)、callback=5；index=1→Unchanged(1)；空表 index0→Unchanged(0)；固定 −2 偏移；测试名 `cursor_update_small_rect_uses_minus_2_and_index_guard` | verified |
| `sub_481F60` | 计时窗口：limit>0 且 abs(now−start)≥limit→4，否则 0 | `crates/nfs4-engine/src/retail_align_batch160.rs::sub_481f60` + `timer_result_uses_abs_difference_and_four_threshold` | pairfinal dword_9E6D54=4066、dword_726D04=0、dword_726D00=0→0；now=4066/start=4066/limit=10→0；start=4060→0；start=4056→4；start=4076→4；start=4075→0；limit=−1→0；测试名 `timer_result_uses_abs_difference_and_four_threshold` | verified |
| `sub_4A7A60` | HUD 面板布局：profile 分支 `16*extra+5`、`x-indent`、`y+17`；否则行高 27、缩进 30、`x-10` | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4a7a60` + `hud_layout_uses_decompiled_constants` | 反编译常量：active `extra=5→row_step=85`、`(100,50,indent30)→(70,67)`；inactive→`(90,50,27,30)`；测试名 `hud_layout_uses_decompiled_constants` | partial |
| `sub_4A5700` | qsort 后把 16 项有序指针回填成原始 0..count 索引，缺项 -1 | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4a5700` + `sorted_tables_use_decompiled_arithmetic` | pairfinal `dword_741404[0]=0`、`word_5B87B8[0]=-1`→16 项全 -1；合成 `count=3,[2,0,1]→[2,0,1,-1]`；测试名 `sorted_tables_use_decompiled_arithmetic` | verified |
| `sub_4A5850` | 16 项 id 表按 index 或过滤次序选择，id 须在 `0..=count` | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4a5850` + `sorted_tables_use_decompiled_arithmetic` | pairfinal `dword_741404[0]=0`、`ids[0]=-1`→None；合成 count=5/even filter：index 0→Some(2)、1→Some(0)、2→None，非过滤 index3→Some(5)；测试名 `sorted_tables_use_decompiled_arithmetic` | verified |
| `sub_4AA4C0` | 性能等级分段 6/5/4/3/4/5 与三段整数斜坡 | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4aa4c0` + `car_performance_class_bands_match_decompiled_thresholds` | pairfinal `racer_info[0].car_catalog_id=16→6`；阈值 134→5、142→4、156→3、195→4、215→5、229→5、298→13、359→24、600→84；测试名 `car_performance_class_bands_match_decompiled_thresholds` | verified |
| `sub_4A4EF0` | 以 2 字节块复制 NUL 结尾字符串（等价于逐字节 C 字符串复制） | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4a4ef0` + `name_and_racer_flag_collectors_match_pairfinal` | pairfinal `0x7C4D64` 前 6 字节 `52 69 76 65 72 00`→原样复制；`A\0` 原样、缺 `\0` 的 5 字节 `River`→None；测试名 `name_and_racer_flag_collectors_match_pairfinal` | verified |
| `sub_4A4850` | 收集 byte+504 的 bit0 置位且 `sub_4A33E0` 为假的 racer，每条复制 0xAD4=2772 B | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4a4850` + `name_and_racer_flag_collectors_match_pairfinal` | pairfinal racer+504 `[5,11,11,11,11,11,11,11]`→选 `[0,1,2,3,4,5,6,7]`；排除 index3 后→`[0,1,2,4,5,6,7]`；测试名 `name_and_racer_flag_collectors_match_pairfinal` | verified |
| `sub_4A4900` | 与 `sub_4A4850` 同收集器，掩码改为 bit 0x20 | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4a4900` + `name_and_racer_flag_collectors_match_pairfinal` | pairfinal racer+504 `[5,11,11,11,11,11,11,11]` 与 0x20 均无交集→空集；测试名 `name_and_racer_flag_collectors_match_pairfinal` | verified |
| `sub_4A5090` | 速度显示倍率：value≤1→无单位分支；mode 2/3 或 (mode4 且 flag)→×3.5999999，否则 ×2.23699 | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4a5090` + `speed_scale_and_slot_flags_match_pairfinal_values` | pairfinal `dword_7C3DC0=4`、`dword_7C3C10=0`、`flt_597D83=3.5999999`、`flt_597D87=2.23699`；`speed=0.15806195`≤1→None；30×2.23699≈67.11，mode2→108；测试名 `speed_scale_and_slot_flags_match_pairfinal_values` | verified |
| `sub_4B6820` | 置 byte+8 bit3；条件成立调用 `sub_4B4E30` 填四 word，否则清零；word204 非零时清 bit3 | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4b6820` + `speed_scale_and_slot_flags_match_pairfinal_values` | pairfinal `dword_7C4D04=2`；flags0→8 后因 field204=1 清回 0，words→`[1,2,3,4]`；gate 假→flags=8/words全0；测试名 `speed_scale_and_slot_flags_match_pairfinal_values` | verified |
| `sub_4BCC10` | `(a2-30)/2>0` 时输出三行四值渐变色，否则不画 | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4bcc10` + `fade_colours_and_smoothstep_command_match_decompiled_values` | 反编译常量 `-16231995=0xff0851c5`、`-16115110=0xff0a1a5a`；a2=32→3 行颜色、a2=31/29→None；测试名 `fade_colours_and_smoothstep_command_match_decompiled_values` | partial |
| `sub_4BFB30` | `dword_8287D0` 门控，写 `dword_741CB0=result`，返回 `5*clamp(100-result)` 命令值 | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4bfb30` + `fade_colours_and_smoothstep_command_match_decompiled_values` | pairfinal `dword_8287D0=1`、`dword_741CB0=49`；result=49→stored=49/command=255；result=150→5；-1→500；0→0；enabled=false 时 None；测试名 `fade_colours_and_smoothstep_command_match_decompiled_values` | verified |
| `sub_4C6CC0` | 头=6308 时把 a1[975]/a1[996] 经 `sub_472920` 解析写回 a1[974]/a1[995]；a1[1088]≥5 再加一解码 | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4c6cc0` + `config_record_resolution_and_binding_packet_match_pairfinal` | pairfinal `0x7C3C04` 头=6308、[974]=16/[975]=10、[995]=6/[996]=0、[1088]=2；lookup 10→16/0→6 得 (16,6,7)；坏头→false；测试名 `config_record_resolution_and_binding_packet_match_pairfinal` | verified |
| `sub_4C6D80` | 头=6308 时把 a1[974]/a1[995] 经 `sub_473450` 解析写回 a1[975]/a1[996]；a1[1088]≥5 时第三个 id 加 5 | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4c6d80` + `config_record_resolution_and_binding_packet_match_pairfinal` | pairfinal `0x7C3C04` 头=6308、value 16→id10、value6→id0，[1088]=2 跳过第三项；得 (10,0,0)；坏头→false；测试名 `config_record_resolution_and_binding_packet_match_pairfinal` | verified |
| `sub_4C6E30` | 头=6308 时遍历 28-dword 步长条目，非负 value 经 `sub_473450` 解析；失败时只接受 id 50..=599 | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4c6e30` + `config_record_resolution_and_binding_packet_match_pairfinal` | pairfinal `0x7C3C04` 8 条 `(value,id)`=`(16,10),(1,7),(31,6),(16,10),(14,15),(6,0),(16,10),(31,6)` 全部还原；lookup=-1 时 id500 保留、id10→false；测试名 `config_record_resolution_and_binding_packet_match_pairfinal` | verified |
| `sub_4DBB70` | 中心/尺寸按 `flt_599C63` 展开成四边，UV 固定 `0.015625..0.984375` | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4dbb70` + `quad_geometry_and_flag_bypass_match_pairfinal` | pairfinal `flt_599C63=0.5`；`(100,50)` 尺寸 `(20,10)`→min_x=90,min_y=45,max_x=110,max_y=55；UV `[0.015625,0.015625,0.984375,0.984375]`；测试名 `quad_geometry_and_flag_bypass_match_pairfinal` | verified |
| `sub_4E0450` | 三张绑定表按 a1/a3 选择 | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4e0450` + `binding_table_selection_uses_pairfinal_pointers` | pairfinal `dword_7C4770=8453889`、`dword_7C4724=8453889`、`&unk_7C47BC=0x7C47BC=8144828`；`(a1=1,a3=0)→8453889`、a3=1→8144828、a3=2→8453889、a1=0→8453889；测试名 `binding_table_selection_uses_pairfinal_pointers` | verified |
| `sub_4E05D0` | 按控制器 v6 写入 19-dword 绑定包的显式槽位，并返回 `sub_4E0450(v7,v6!=0)` 选表 | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4e05d0` + `config_record_resolution_and_binding_packet_match_pairfinal` | pairfinal 表指针 8453889/0x7C47BC；v6=0→slot2=2,slot5=1794,slot12=1282；v6=1→slot2=0x10000002,slot12=0x10000502、表=0x7C47BC；v6=2→slot2=0x20000002；测试名 `config_record_resolution_and_binding_packet_match_pairfinal` | verified |
| `sub_4E9E50` | 把 0x821575..0x821598 选项字节解包到 19 个配置 dword；level≥5 时用 lookup+5 覆盖 dword_7C4D04 | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4e9e50` + `config_extraction_matches_pairfinal_zero_source_and_flag_bits` | pairfinal `0x821575..` 全零且 `dword_7C4CE8=0`→字段全 0；flags=0xaa→CF4/CFC/CF8/CF0=`1,0,1,0`；level=5/key=7/lookup=37→`dword_7C4D04=42`；测试名 `config_extraction_matches_pairfinal_zero_source_and_flag_bits` | verified |
| `sub_4EC790` | 读取门控与 `sub_49DEE0` 结果字节，返回 0/13/18432/20480 | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4ec790` + `status_codes_match_pairfinal` | pairfinal `dword_5BCFC4=1`、`byte_821B39=0`、`dword_821C48=0`→0；signed -1→20480、+1→18432；flags=1→13；测试名 `status_codes_match_pairfinal` | verified |
| `sub_4EC810` | 读取 `byte_821C44` 低 nibble：0→0，bit0→13，否则 27 | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4ec810` + `status_codes_match_pairfinal` | pairfinal `byte_821C44=0`→0；1→13、2→27、0x10→0、0x11→13、0x12→27；测试名 `status_codes_match_pairfinal` | verified |
| `sub_4EDAE0` | 64B 记录名称线性查找，空目标或未命中返回 -1 | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4edae0` + `name_lookup_scaled_chunk_and_free_list_use_pairfinal_data` | pairfinal `dword_661A60=8`、`racer_info[0].name="River"`；"River"→0、"G"→7、"absent"→-1、None→-1；测试名 `name_lookup_scaled_chunk_and_free_list_use_pairfinal_data` | verified |
| `sub_4ED750` | 首 dword 为 0 时复制 3 dword 头并把 float 尾数组乘 scale | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4ed750` + `name_lookup_scaled_chunk_and_free_list_use_pairfinal_data` | pairfinal `flt_59A374=0.5`；header `[0,7,3]`、`[1,-2,3.5]×0.5→[0.5,-1,1.75]`；header[0]=1→None；测试名 `name_lookup_scaled_chunk_and_free_list_use_pairfinal_data` | verified |
| `sub_4ED7F0` | 把 a1[3] 个 float 序列化为 `[0,tag,count]` 头加值，size=`4*count+12` | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4ed7f0` + `serialization_and_network_reset_match_pairfinal` | 反编译常量：count=3→size=24、header `[0,0x12345678,3]`、values `[1.0,2.0,3.0]`；测试名 `serialization_and_network_reset_match_pairfinal` | partial |
| `sub_4E4F10` | 遍历入侵链表释放节点，再清空 head/tail/count 并置 ready=1 | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4e4f10` + `name_lookup_scaled_chunk_and_free_list_use_pairfinal_data` | 三节点链 head0/tail2/count3→freed=3、head=None、tail=None、count=0、ready=1；测试名 `name_lookup_scaled_chunk_and_free_list_use_pairfinal_data` | partial |
| `sub_4F04A0` | 按点复制 3 float；per-point flag bit2 未置位时乘 3×3 矩阵（x 取索引 0/3/6） | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4f04a0` + `quad_geometry_and_flag_bypass_match_pairfinal` | pairfinal `racer0.flags=5`（bit2=1）→保持 `[1,2,3]`；flags=0 且对角矩阵 `(2,3,4)`→`[2,6,12]`；测试名 `quad_geometry_and_flag_bypass_match_pairfinal` | verified |
| `sub_4F09D0` | 逐点 x/y 向 0.5 中心缩放：`1/sqrt((abs(z)+1)*2)*0.707106` | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4f09d0` + `point_scale_min_five_and_threshold_predicate_match_pairfinal` | pairfinal `flt_59A364=2.0`、`dbl_59A36C=0.707106`、`flt_59A374=0.5`；`[0,0,0]→(0.5,0.5)`、`[1,2,3]→(0.7499997,0.9999994)`；测试名 `point_scale_min_five_and_threshold_predicate_match_pairfinal` | verified |
| `sub_4F15A0` | 初始化状态 dword：826518=3、82651C=2、7C4D40=1、7C4BEC=4、823E00=0、byte826544=1，words 2..8=-1 | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4f15a0` + `init_state_membership_and_reset_match_decompile` | 反编译常量与测试：`words=[123,0,-1,-1,-1,-1,-1,-1,-1]`、`dword_8244D4=1`；测试名 `init_state_membership_and_reset_match_decompile` | partial |
| `sub_4F1720` | 先在当前 id 数组查 a1，调用 `sub_4F2790` 刷新后再查 | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4f1720` + `init_state_membership_and_reset_match_decompile` | pairfinal `dword_823DFC=0` 空首表；刷新 `[7]`→true、`[8]`→false；首表 `[7]`→true；测试名 `init_state_membership_and_reset_match_decompile` | verified |
| `sub_4F2540` | 对象存在且 +20 非零时：mode2 把 +40 清零，否则走模式调用，并置 `word_8264C2=1` | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4f2540` + `init_state_membership_and_reset_match_decompile` | pairfinal `dword_82651C=0`（非 mode2）、`word_8264C2=0`；field40=49 保持；mode2→0；对象/字段缺失不变；测试名 `init_state_membership_and_reset_match_decompile` | verified |
| `sub_4F2D50` | 7 次探针通过后，在 7 个 20B 槽中找首个全零槽写入候选 | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4f2d50` + `init_state_membership_and_reset_match_decompile` | pairfinal `byte_824448..+140` 为 7×20 全零；首次填 slot0、再次填 slot1；probes=false 不写；测试名 `init_state_membership_and_reset_match_decompile` | verified |
| `sub_4F52C0` | 5 个 float 的严格最小值 | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4f52c0` + `point_scale_min_five_and_threshold_predicate_match_pairfinal` | pairfinal racer 值 `[0.99999994,0.62909418,2.2349999,0.15806195,0.0]`→0.0；合成最小值 -2.5；测试名 `point_scale_min_five_and_threshold_predicate_match_pairfinal` | verified |
| `sub_4F5320` | 五个 float 与 `dbl_59A4BD` 的分支谓词 | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4f5320` + `point_scale_min_five_and_threshold_predicate_match_pairfinal` | pairfinal `dbl_59A4BD=0.1`；`[0.05,0.02,0.03,0.04,0.5]`→true、`[0.05,0.02,0.2,0.04,0.1]`→false、`[0.15806195,0,0,0,0]`→true；测试名 `point_scale_min_five_and_threshold_predicate_match_pairfinal` | verified |
| `sub_4F7340` | UI 确认门控：mode/kind/word 已置位或按键按下时写 dword_82581C=1 并返回 1 | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4f7340` + `ui_confirm_and_time_sync_match_pairfinal_state` | pairfinal `dword_7C4BE4=0,dword_7C4BEC=0,word_82650E=0,dword_82581C=0`→false 不变；kind=2/word=1→dword1；按键→word1,dword1；mode_word=2→word0,dword1；测试名 `ui_confirm_and_time_sync_match_pairfinal_state` | verified |
| `sub_4FB790` | 重置协议状态：高 word=1、word50C=1、word50E=0、dword518=0、调用 `sub_4FB840` 8 次、a1 非零清 word512 | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4fb790` + `serialization_and_network_reset_match_pairfinal` | pairfinal `dword_826566=0x10000`（高 word=1）、`word_82650C=1`、`word_82650E=0`、`dword_826518=0`、`word_826512=0`；测试 callback_calls=8、a1 非零→word512=0；测试名 `serialization_and_network_reset_match_pairfinal` | verified |
| `sub_4FB840` | 向对象 dword 槽 6/7/9 写三个回调地址，dword8 清零 | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4fb840` + `init_state_membership_and_reset_match_decompile` | 反编译地址 `dword6=0x4FB960,dword7=0x4FB8E0,dword8=0,dword9=0x4FB880`；Rust 断言四槽同值；测试名 `init_state_membership_and_reset_match_decompile` | partial |
| `sub_4FC620` | online 时非零 a1 转发 8B 请求；offline 时 `word_826510=(1000*(now-ts))>>7` 且非零下限 1 | `crates/nfs4-engine/src/retail_align_batch162.rs::sub_4fc620` + `ui_confirm_and_time_sync_match_pairfinal_state` | pairfinal `word_82650C=1`、`dword_9E6D54=4066`；online a1=1→SendPacket、a1=0→Ignore；offline delta=128→SetWord(1000)、delta=0→1、now<ts→0；测试名 `ui_confirm_and_time_sync_match_pairfinal_state` | verified |
| `sub_555540` | 256 项颜色表最近色索引：B/G/R 差值平方和，初始最佳 99999，仅严格小于时替换 | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_555540_nearest_palette_index` + `nearest_palette_index_matches_pairfinal_palette` | pairfinal dump 0xA1133C 的 256 项表与 0x5C4758 使能字节（254/255 为 0）：0x00A0A0C8→20、0x00DCDC64→84、0x00CDCD6E→196、0x00BEBE78→196、0x00AFAF82→196、0x00A0A08C→22；表[20]=0xFFB0B0B0、表[84]=0xFFD0FC5C；测试名 `nearest_palette_index_matches_pairfinal_palette` | verified |
| `sub_5555E0` | 按 0x5C448C 解码打包颜色：≤8 查 0x5C4754 字节表或回退最近色；15/16 用反编译位公式；其它 <0x18 返 0，≥0x18 原样 | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_5555e0_convert` + `format_decode_matches_pairfinal_format16_and_palette_fallback` | pairfinal format=16（0x5C448C）：0x00A0A0C8→Some(42265)、0xA0C8→Some(1305)；format15 0xA0C8→Some(33433)；format8 无表→None 后最近色为 20；表索引 21145 写入 0x5A 得 Some(0x5A)；format17→Some(0)，format24 的 0x1234 原样；测试名 `format_decode_matches_pairfinal_format16_and_palette_fallback` | verified |
| `sub_5556F0` | 前缀 head 逐字节、其余 4 字节块的前向复制（由 0x555810 在无危险重叠时调用） | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_5556f0_forward_copy` + `forward_copy_5556f0_matches_pairfinal_palette_bytes` | pairfinal sky.palette[0..2] 字节 C8 A0 A0 00 64 DC DC 00；src=0,dst=8,head=1,count=8 后 dst[8..16] 逐字节相等；测试名 `forward_copy_5556f0_matches_pairfinal_palette_bytes` | verified |
| `sub_555810` | memmove 分派：count≥4 且 dst≤src 或 dst≥src+count 时前置对齐后正向复制，否则反向逐字节 | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_555810_memmove` + `memmove_555810_handles_forward_and_backward_overlap` | 同一 8 字节源串：src=0,dst=2,count=4 得 [C8,A0,C8,A0,A0,00,DC,00]；src=2,dst=0,count=4 得 [A0,00,64,DC,64,DC,DC,00]；count=2 反向路径得 [C8,C8,A0,00]；测试名 `memmove_555810_handles_forward_and_backward_overlap` | verified |
| `sub_555880` | 调用 0x555810 复制 count 个 u16 元素，字节数=2*count | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_555880_memmove_u16` + `memmove_u16_555880_scales_count_by_two` | pairfinal 表[16..32] 拼成 64B；dest=0,src=16,count=4 后前 8 字节等于原 [16..24]；测试名 `memmove_u16_555880_scales_count_by_two` | verified |
| `sub_555890` | 调用 0x555810 复制 count 个 3 字节元素，字节数=3*count | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_555890_memmove_3byte` + `memmove_3byte_555890_scales_count_by_three` | 同一 pairfinal 表字节缓冲；dest=0,src=24,count=4 后前 12 字节等于原 [24..36]；测试名 `memmove_3byte_555890_scales_count_by_three` | verified |
| `sub_5558B0` | 调用 0x555810 复制 count 个 u32 元素，字节数=4*count | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_5558b0_memmove_u32` + `memmove_u32_5558b0_scales_count_by_four` | 同一 pairfinal 表字节缓冲；dest=8,src=32,count=4 后 [8..24] 等于原 [32..48]；测试名 `memmove_u32_5558b0_scales_count_by_four` | verified |
| `sub_5558D0` | 保留旧 dword 的 bit12..15 与 bit28..31，将 a2 低 12 位写 bit0..11、a3 低 12 位写 bit16..27 | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_5558d0_set_fields` + `bitfield_pack_roundtrips_pairfinal_sky_palette_word` | pairfinal sky.palette[0]=0x00A0A0C8，a2=0xABC、a3=0xDEF → 0x0DEFAABC；测试名 `bitfield_pack_roundtrips_pairfinal_sky_palette_word` | verified |
| `sub_555920` | 两个 12 位域经符号扩展后回送 0x5558D0，净效果为恒等 | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_555920_normalize` + `bitfield_pack_roundtrips_pairfinal_sky_palette_word` | 0x0DEFAABC→0x0DEFAABC；pairfinal sky.palette[0]=0x00A0A0C8→0x00A0A0C8；测试名 `bitfield_pack_roundtrips_pairfinal_sky_palette_word` | verified |
| `sub_555960` | 与 0x555920 相同的第二份 12 位域恒等归一化 | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_555960_normalize` + `bitfield_pack_roundtrips_pairfinal_sky_palette_word` | pairfinal sky.palette[0]=0x00A0A0C8→0x00A0A0C8；测试名 `bitfield_pack_roundtrips_pairfinal_sky_palette_word` | verified |
| `sub_556880` | 8 行×32B 重排：每行按 4*a4 输入步进取 8 个源字节加有符号偏置，写入输出行偏移 {2,6,10,14,18,22,26,30}；a2≠0 用源偏移 {2,7,6,11,10,15,14,19}，否则 {3,2,7,6,11,10,15,14} | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_556880_reorder` + `channel_reorder_and_bias_match_pairfinal_sky_palette_bytes` | pairfinal sky.palette[0..8] 的 32B 重复 8 行、a4=8、bias=5：swapped 下八个输出为 [A5,05,E1,05,D2,05,C3,05]；非 swapped 为 [05,A5,05,E1,05,D2,05,C3]；测试名 `channel_reorder_and_bias_match_pairfinal_sky_palette_bytes` | verified |
| `sub_556EA0` | 16 字节键比较（dword@0、word@4、word@6、8B@8） | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_556ea0_equal` + `sixteen_byte_keys_match_pairfinal_palette_words` | 由 pairfinal 调色板项 [20..24] 与 [84..88] 拼成 16B；自身相等，另一键不等；翻转字节 0/4/6/8/15 均不等；测试名 `sixteen_byte_keys_match_pairfinal_palette_words` | verified |
| `sub_559170` | 同一 16 字节键比较的第二份实现 | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_559170_equal` + `sixteen_byte_keys_match_pairfinal_palette_words` | 同 pairfinal 调色板 16B 键；翻转 0/4/6/8/15 均返 false，自身返 true；测试名 `sixteen_byte_keys_match_pairfinal_palette_words` | verified |
| `sub_5585B0` | 记录对象槽到无上限对象表并追加到三个 64 上限句柄表；kind!=1、槽=-1、self 或字6为0按分支提前返回1 | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_5585b0_capture` + `CaptureState5585b0` + `capture_state_appends_pairfinal_racer_slots_until_cap` | pairfinal 8 个 racer 槽 [6692248,6695020,6697792,6700564,6703336,6706108,6708880,6711652] 入 objects；handle 夹具取 pairfinal sky.palette 前 8 值并存三表；kind=false/handle=0xFFFFFFFF/self 不变；字6=false 只缺第三个表；压 70 次→objects=70（[69]=2069）、三张句柄表=64、第三表[63]=1063；测试名 `capture_state_appends_pairfinal_racer_slots_until_cap` | verified |
| `sub_55B780` | 每条 32-float 记录的 8 个 UV float 乘 1/(*(int*)(0x5C597C+12)) | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_55b780_scale_uv` + `uv_scale_matches_pairfinal_256_denominator` | pairfinal dump 0x5C597C→0x92D5EF8、其 +12=256（因子 0.00390625）；1446.825927734375→5.651663780212402（bits 0x40B4DA6E）、-1446.825927734375→-5.651663780212402（0xC0B4DA6E）；非 UV 的 0.8035888671875、0.991973876953125 不变；测试名 `uv_scale_matches_pairfinal_256_denominator` | verified |
| `sub_55E280` | 数据长度≥12 且末尾前 12 字节处 dword==0x5AA7E0 的 `CRCF` 标签 | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_55e280_has_crcf` + `crcf_suffix_matches_pairfinal_literal` | pairfinal 0x5AA7E0 = "CRCF" → LE dword 0x46435243；20B（含 8B pairfinal 调色板字节+CRCF+8B）为 true，截到 19B、改 1 字节、11B 均 false；测试名 `crcf_suffix_matches_pairfinal_literal` | verified |
| `sub_55F310` | 对 0x576330 的返回值取绝对值 | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_55f310_abs` + `abs_wrappers_match_pairfinal_magnitudes` | pairfinal racer0.progress_nodes=-22→22、race.sim_tick=559→559、0→0、i32::MIN→i32::MIN；测试名 `abs_wrappers_match_pairfinal_magnitudes` | verified |
| `sub_55F530` | 同一绝对值包装的第二份实现 | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_55f530_abs` + `abs_wrappers_match_pairfinal_magnitudes` | pairfinal 的 -22→22 与 559→559；测试名 `abs_wrappers_match_pairfinal_magnitudes` | verified |
| `sub_560490` | 角度换算 `(degrees<<10)/360` 后交 0x560350 | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_560490_angle_units` + `angle_units_use_decompiled_360_and_pairfinal_accumulator` | 反编译常数 360 与左移 10：360→1024、90→256、-90→-256、45→128、0→0；pairfinal racer0.steering_accumulator=256→728；测试名 `angle_units_use_decompiled_360_and_pairfinal_accumulator` | verified |
| `sub_560630` | 按 0x5C448C 扩展颜色：format8 复制低字节、format15/16 取低16<<16 或 低16、format4 低nibble×17，其它原样；format16 且有 0x5C5F18 时安装 0x5605C0 钩子 | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_560630_expand` + `format_expand_matches_pairfinal_format16` | pairfinal format=0x10、sky.palette[0]=0x00A0A0C8 → (0xA0C8A0C8,true)；format15 的 0x12345678→0x56785678；format8 的 0x5A→0x5A5A5A5A；format4 的 0xA→0xAA；format24 原样；测试名 `format_expand_matches_pairfinal_format16` | verified |
| `sub_5659A0` | 字节经 0xA12FB0 的 256-dword 表映射到 dword，4 路展开循环 | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_5659a0_map` + `table_byte_map_uses_pairfinal_a12fb0` | pairfinal 表项 [0xC8]=0xC6600000、[0xA0]=0xC6C00000、[0]=0、[0x64]=0x46C80000、[0xDC]=0xC6100000；输入 pairfinal sky.palette[0..2] 的 8 个字节→[C6600000,C6C00000,C6C00000,0,46C80000,C6100000,C6100000,0]；测试名 `table_byte_map_uses_pairfinal_a12fb0` | verified |
| `sub_565A20` | 有符号 16 位样本逐个扩为 f32，8 路展开循环 | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_565a20_convert` + `int16_unpack_to_float_matches_pairfinal_words` | pairfinal 0x00A0A0C8 的 i16 字 -24376/160、racer0.progress_nodes=-22、sim_tick=559 → 精确 f32 [-24376.0,160.0,-22.0,559.0]；测试名 `int16_unpack_to_float_matches_pairfinal_words` | verified |
| `sub_5779E0` | 6 位 BGR→RGBA8，`(255*c+32)/63` 舍入；源序 B,G,R 输出 R,G,B,A；第 256 项 alpha=0，其余 255 | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_5779e0_expand6` + `rgb6_expand_rounding_matches_pairfinal_channels` | pairfinal sky.palette[0]=0x00A0A0C8 拆 6 位 (B,G,R)=(50,40,40) → [162,162,202,255]；[63,0,32]→[130,0,255,255]，末次返回红=130；index254 alpha=0xFF、index255 alpha=0；测试名 `rgb6_expand_rounding_matches_pairfinal_channels` | verified |
| `sub_577AE0` | 8 位 BGR→RGBA8 直拷，alpha 规则同 0x5779E0 | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_577ae0_expand8` + `rgb8_expand_matches_pairfinal_sky_palette_bytes` | pairfinal sky.palette[0]=0x00A0A0C8 的低 3 字节 C8,A0,A0 → [A0,A0,C8,FF]；返回计数 1；测试名 `rgb8_expand_matches_pairfinal_sky_palette_bytes` | verified |
| `sub_57AFC0` | 按新尺寸与 0x10000 阈值选转换器类别(0:<,1:=,2:>)；新旧不同且至少一侧≤0x10000且任一≥0x10000时清计数 | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_57afc0_select` + `converter_threshold_reset_matches_decompiled_0x10000` | 0x10000=65536：(0,0xFFFF)→(false,0)；(0,0x10000)→(true,1)；(0,0x10001)→(true,2)；(0x20000,0x30000)→(false,2)；(0x10000,0x10001)→(true,2)；(0x10000,0x10000)→(false,1)；(0x20000,0x10000)→(true,1)；pairfinal sky.palette[0]=0x00A0A0C8 等值→(false,2)；测试名 `converter_threshold_reset_matches_decompiled_0x10000` | verified |
| `sub_57B1A0` | 每个 i16 lane 做 MMX paddsw 双倍饱和加（x+x） | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_57b1a0_saturating_double` + `saturating_double_matches_pairfinal_palette_words` | pairfinal sky.palette[0] 低字 0xA0C8=-24376→-32768(i16::MIN)、0x00A0=160→320；16383→32766、16384→32767、-16384→-32768、-16385→-32768；测试名 `saturating_double_matches_pairfinal_palette_words` | verified |
| `sub_57B220` | 清零 count 个 dword（8 qword 展开+尾部 dword） | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_57b220_zero_dwords` + `zero_helpers_clear_pairfinal_palette_slice` | pairfinal 调色板值 [0xFFB0B0B0,0xFFD0FC5C,0xFFCCA080,0xFF989898] 清 2 项→[0,0,0xFFCCA080,0xFF989898]；测试名 `zero_helpers_clear_pairfinal_palette_slice` | verified |
| `sub_57B400` | float 成对向量逐元素累加（2 对展开） | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_57b400_add_pairs` + `vec2_accumulate_matches_pairfinal_camera_vectors` | pairfinal position[-79.74755096435547,8.628524780273438,64.19690704345703,-0.5862345099449158] + forward/up[0.8035888671875,-0.12615966796875,0.1021728515625,0.991973876953125] → [-78.94396209716797,8.502365112304688,64.29907989501953,0.40573936700820923]；测试名 `vec2_accumulate_matches_pairfinal_camera_vectors` | verified |
| `sub_57C150` | 清零 count 个 dword（16 dword 展开+尾部 dword） | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_57c150_zero_dwords` + `zero_helpers_clear_pairfinal_palette_slice` | pairfinal 调色板值四项清 3 项→[0,0,0,0xFF989898]；测试名 `zero_helpers_clear_pairfinal_palette_slice` | verified |
| `sub_57CD30` | 用 x/y 偏移表定位并写颜色：format4 按 x 奇偶写 nibble，8 写 u8，15/16 写 u16，24 写 3B，32 写 dword；边界半开 | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_57cd30_store_color` + `color_writer_matches_pairfinal_format16_offsets` | pairfinal format=0x10：x=1,y=1（xoff=4,yoff=16→20）写 0x00A0A0C8 得 [C8,A0]；y=2 越界返 false；format32 写 00A0A0C8 的 LE 4 字节；format4 旧 0x5A、颜色 3/7 在 x=1/x=2 得 0x3A/0x57；format24 在 offset16 得 [C8,A0,A0]；测试名 `color_writer_matches_pairfinal_format16_offsets` | verified |
| `sub_57CDE0` | 16 位值转目标 32 位格式或查 0xA1133C 调色板；15/16 走位公式，24/32 原样 | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_57cde0_to_argb` + `color_decoder_matches_pairfinal_format16_and_palette` | pairfinal format=16 的 0xA0C8→0xFFA01840；format15 的 0xA0C8→0xFF403040；0→0；format8 索引 20→0xFFB0B0B0；format24/32 的 0x00A0A0C8 原样；测试名 `color_decoder_matches_pairfinal_format16_and_palette` | verified |
| `sub_5833B0` | 把 src 前 min(len,capacity) 个 float 写入 dest[cursor..]，cursor 按 float 递增；未写完余量前移 | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_5833b0_flush_floats` + `flush_floats_5833b0_matches_pairfinal_camera_values` | pairfinal forward 值 [0.8035888671875,-0.12615966796875,-0.581573486328125]、cap=2：dest 前两项匹配、src[0]=-0.581573486328125、cursor=2；[1446.825927734375,-1446.825927734375] cap=4 全写完 cursor=2；测试名 `flush_floats_5833b0_matches_pairfinal_camera_values` | verified |
| `sub_583E90` | float 成对元素的 0x5833B0 变体：cap/cursor 以 pair 计，余量按 pair 前移 | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_583e90_flush_pairs` + `flush_pairs_583e90_matches_pairfinal_forward_values` | pairfinal [0.8035888671875,-0.12615966796875,-0.581573486328125,0.1021728515625]（2 对）、cap=1：dest 首对匹配、src[0..2] 余量=[-0.581573486328125,0.1021728515625]、cursor=1；测试名 `flush_pairs_583e90_matches_pairfinal_forward_values` | verified |
| `sub_5849C0` | i16 元素的 0x5833B0 变体：cap/cursor 以 i16 计，余量按 i16 前移 | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_5849c0_flush_i16` + `flush_i16_5849c0_matches_pairfinal_progress_nodes` | pairfinal progress_nodes [-22,-19,-16,-13,-10,-7,-4,-1]、cap=3：dest=[-22,-19,-16]、src 余量=[-13,-10,-7,-4,-1]、cursor=3；测试名 `flush_i16_5849c0_matches_pairfinal_progress_nodes` | verified |
| `sub_585500` | i16 成对元素的 0x5833B0 变体：cap/cursor 以 pair 计 | `crates/nfs4-engine/src/retail_align_batch163.rs::sub_585500_flush_i16_pairs` + `flush_i16_pairs_585500_matches_pairfinal_progress_nodes` | pairfinal progress_nodes [-22,-19,-16,-13]（2 对）、cap=1：dest=[-22,-19]、src[0..2] 余量=[-16,-13]、cursor=1；测试名 `flush_i16_pairs_585500_matches_pairfinal_progress_nodes` | verified |
| `sub_4070A0` | 阈值分段：lateral*1.6、1.1、0.95、0.85 与 limit 比较得到 grade 2、1、0、-1、-2，并写 flag_816=1 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_4070a0` + `grade_thresholds_match_retail_constants` | pairfinal 0x5911DF..0x5911F7 四个 double 为 1.6、1.1、0.95、0.85；测试 v2=1、limit=1.7→2，1.2→1，1.0→0，0.9→-1，0.8→-2；v2=2、limit=1.6→-2，2.25→1 | verified |
| `sub_40A2F0` | AI 槽位初始化与类别表 0→(110,64,5)、1→(100,96,4)、3→(20,128,1)、4→(15,128,1)、5→(10,192,1)、缺省→(60,96,3)；mode 7C4D10==2 时 counter 减1；blocked 清 head | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_40a2f0` + `ai_slot_presets_match_pairfinal_slot1` | pairfinal 0x5CC5A4 起为 [0x3F70A3D7,0,60,96,3]；测试 slot1 category=2 得 0x3F70A3D7、0、60、96、3；mode=2 得 2；blocked 保留原值 7 | verified |
| `sub_40AD80` | 单向链表扫描首个 due_tick<=now 节点，kind 1 置 indicator=1、kind 2 清0，摘链并压入 free list | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_40ad80` + `event_queue_consumes_due_nodes_and_recycles` | pairfinal dword_853B5C=0x22F=559、dword_5CC88C=0x5CC70C；测试 due=559 kind=1 在 now=559 摘 index0 且 indicator=1，due=600 在 now=559 不摘、now=600 摘 index1 且 indicator=0，free_head 依次0、1 | verified |
| `sub_40B240` | count-1==slot 时重算 leader（flags_504&0x20 的 metric 固定为1），用 other competitors 比较得到 state 0、1、2 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_40b240` + `ranking_leader_and_state_match_pairfinal_inputs` | pairfinal dword_661A70=1、dword_661A74=7、dword_5CCA14=0x661D98、dword_5CCA18=0；测试无操作保留 leader0、other_count7、state0；双人 other=[7,8]→state2，other=[7,1]→state1 | verified |
| `sub_40CF60` | 相机保持计时器：mode 0、1、2 与 byte1448 bit0x40、timestamp2096 的 arm/expire/clear | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_40cf60` + `camera_hold_uses_pairfinal_tick_559` | pairfinal dword_853B5C=559；测试 now=559、a2=0、a3=100→state1、timestamp659、flags bit0x40 置位；now=600 仍 state1，now=659 清 state0；a3=0 清 bit0x40 | verified |
| `sub_4105A0` | 横向两边 field2072±field144 乘65536 与 [-int68*f56, int72*f60] 比较；合法置 0x41300000=11.0f；flag7C4CF0 翻 byte2055 bit0x80 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_4105a0` + `lane_check_uses_pairfinal_node0_bounds` | pairfinal node0 int68=1、int72=1、f56=f60=4.5；测试 field2072=3e-5、field144=2e-5→11.0f，越界输入→0，node21→0，flag=1、time20 时 flip=true | verified |
| `sub_410BE0` | mode7C4BF4==3 且 flag7C4CA0==1 时 product=step*accumulator 取低16位，pct=(100*((product&0xFFFF00)>>8))>>16 分档返回 0、1、2、3 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_410be0` + `beat_progress_matches_pairfinal_fixed_point_steps` | pairfinal 5B2C44=0xB597、5B2C48=0x4DF7493、mode0→0 且不变；mode3、flag1 连算返回 1、2、3，累加器 0xB1B5→0x0EEF→0xDF3D，score 保持 0xACE2B597 | verified |
| `sub_411F30` | category>2、field1680>0、state2100=0、id1456非0、7C4D14=0，并在前三槽找到 id 匹配且 count<6 才真 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_411f30` + `overtaking_flag_uses_pairfinal_slot_table` | pairfinal 5CCE2C=[0x665E90,0x666964,0]、5CCE38=[3,6,10]；测试 id 665E90/count3→true，id 666964/count6→false，category2→false，7C4D14=1→false | verified |
| `sub_4188E0` | 统计 flags_1448&4==0 的车辆 racer_tag 匹配数，选 count 最小者（并列取先），否则 default candidate | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_4188e0` + `assignment_counts_select_least_populated_racer` | pairfinal 661A70=1、661A78=0、661A88[0]=0x661D98→返回0x661D98；测试 racers[10,20] 的 counts 为 2 与 1→选20；空 racers→77 | verified |
| `sub_4198E0` | 三段计数器更新；分支由 byte1449 bit2 与 5ACEB0 决定，按 rank 减1后无符号<7、rank<7、rank+1>=7 加减3或1 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_4198e0` + `position_counters_use_pairfinal_accumulators` | pairfinal 5CCF34=0、7C4CF0=0、5ACEB0=-1、5CCE74 起=[1,-3,-3]；测试 rank0→[2,-6,-3] 返回 Some(1)，rank7 且 byte bit2→[2,-6,-6] 返回 Some(8)，5CCF34=1 返回 None 且计数器保持 [1,-3,-3] | verified |
| `sub_41AB90` | 三组15项计数分别求和，col0 大用 position-1、col2 大用 position+1，clamp 0..13，返回 clamp 前值 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_41ab90` + `position_from_sums_matches_pairfinal_counters` | pairfinal 5CCE74、5CCE78、5CCE7C 对应步长3抽样和=(-13,-16,-28)；测试 position7→(6,6) 与 pairfinal 5CCE68=6 一致；position0→(-1,0) | verified |
| `sub_41AD10` | 目标 5CCE68 与车道端点比较后，用 f56、f60 算 offset，按 f48、f52 clamp，并加 ±5CCE6C*field144 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_41ad10` + `track_offset_uses_pairfinal_node0_geometry` | pairfinal node0 f48=f52=19.720335、f56=f60=4.5、int68=int72=1、5CCE68=6；测试 target6→-2.25、5→-5.5、8→5.5；5CCE6C=2 且 flag bit2 得 -4.25 | verified |
| `sub_41B7E0` | 返回 table_point 加 vec*scale 减 anchor 的三轴结果 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_41b7e0` + `anchored_position_subtracts_pairfinal_node0_vector` | pairfinal node0 起三 float bits 为 0xBF66E200、0xBD4BD000、0x3FF3C880；测试 anchor(2,3,4)、scale2、vec(1,2,3) 得 x=tp.x、y=tp.y+1、z=tp.z+2；常量例子返回 [10,20,30] | verified |
| `sub_41C6A0` | mode 7C4CE4 映射到 (i32 count, f32 bits)，两个 tail word 始终为0 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_41c6a0` + `free_ride_parameter_table_uses_pairfinal_mode0` | pairfinal 7C4CE4=0→count6、value=-25.0（bits -1043857408）、tail[0,0]；测试 mode1→374/50.0、mode10→-200.0、mode99→30/80.0 | verified |
| `sub_41D290` | mode 7C4CE4 映射 (v1,v2)，7C4CFC 加200、7C4CF8 加400 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_41d290` + `impact_parameter_table_matches_pairfinal_mode0` | pairfinal 7C4CE4=0、7C4CFC=0、7C4CF8=0、5CCF40=7、5CCF44=50；测试 mode0→(7,50)，两 flag→(7,650)，mode18→(12,20)，mode99→(8,40) | verified |
| `sub_41DF60` | flags505 bit2 先返回 false；pos>=14 返回 true；pos 或邻位落入 [6-int68, int72+7] 窗口返回 false | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_41df60` + `df60_deadline_window_uses_pairfinal_node0` | pairfinal node0 int68=1、int72=1 得窗口 [5,8]；测试 pos6、4、9→false，pos3、10、14→true，pos14 配 flags=2→false | verified |
| `sub_41E0D0` | 纯 track-height 查询：端点用完整 f56、f60 步长，其他位置用半 step，再按 f48、f52 clamp | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_41e0d0` + `track_height_query_matches_pairfinal_node0` | pairfinal node0 f48=f52=19.720335、f56=f60=4.5、int68=int72=1；测试 pos6/lateral1→-2.25，pos5→-5.5，pos8→5.5，pos6/lateral19→-0.7203 | verified |
| `sub_41F3A0` | mode7C3D0C==2 且 flags bit0x20000 未置则清为0，否则保持原 mode | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_41f3a0` + `watchdog_resets_mode2_when_flag_is_clear` | pairfinal 7C3D0C=0；测试 mode2、flags0→0；mode2、flags0x20000→2；mode1→1；mode0→0 | verified |
| `sub_41F3C0` | 判断 flags 的 bit0x20000 是否置位 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_41f3c0` + `watchdog_flag_test_is_0x20000` | 反编译常量 0x20000；测试 0→false、0x20000→true、0x20001→true、0x1FFFF→false | verified |
| `sub_421B80` | count5AE5CC>0 减1；==0 触发回调并置-1；<0 保持不变 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_421b80` + `countdown_consumes_zero_tick_and_reports_callback` | pairfinal 5AE5CC=-1；测试 -1→(-1,false)、0→(-1,true)、1→(0,false)、5→(4,false) | verified |
| `sub_42F190` | 24字节音频通道槽字段更新：pan 符号、a5>>4 音调、a4+a4/32 clamp127 与<4归零、a3 衰减/pan、byte18 上限127 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_42f190` + `audio_channel_matches_pairfinal_channel0_after_update` | pairfinal 槽0@0x5C2CFC8 字段 [41,0,4096,0,16383,30,31]；测试同参数完全复现；测试 a3=20、a7=1024→field08=41、field0c=4096、field0e=100、field10=6143、field12=45；mode1、a8=1→field0e=-16384 | verified |
| `sub_430F90` | active 且 type2 且 field428>5.0 时 field24 加 field428*0.1、field88 按符号加/减 field428*0.05，再清 424、428、456 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_430f90` + `particle_update_matches_retail_friction_constants` | pairfinal 5E05B0=12、5CF3B0 首记录 active 字节=0；反编译 double 常量 5.0、0.1、0.05；测试 field428=10→field24 10→11、field88 20→20.5，inactive 不变 | verified |
| `sub_4325F0` | 52字节项布局：可选 size24、12*count32、4*count32、13*count44，全局 cursor 存回 64F1AC | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_4325f0` + `buffer_layout_uses_pairfinal_cursor` | pairfinal 64F1AC=0x5DB13F5；测试项0 offsets=0x5DB13F5、0x5DB1459、0x5DB1495、0x5DB14A9，项1 offsets=0、0x5DB1504、0x5DB151C、0x5DB1524，cursor→0x5DB154B | verified |
| `sub_438C30` | 三种发射器参数 case 填 raw 字段，并把 raw7、8、9、13、14 乘 1/65536 写 float，返回旧 655A50 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_438c30` + `emitter_config_scales_case3_like_retail_constants` | pairfinal 0x59292D=1.52587890625e-5、655A50=2；测试 case3(a2=16) raw -327680、0x960000、0x640000、2621440、5242880→float -5、150、100、40、80 且 250、6；case0→500、500、110、150 且 2000、42 | verified |
| `sub_4393E0` | 合并 base flags；group64 不同时对四边叉积检测，bit1、bit4 阈值0.0，bit2、bit8 阈值1.5 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_4393e0` + `quad_flags_match_pairfinal_split_constant` | pairfinal flt_592935=1.5；测试方框 (0,0)-(10,10) 内点→base0x10，z=-5→0x11，x=20→0x12，group 相同→0x10 | verified |
| `sub_43ACF0` | 主、副对象 header 查找；kind19 用 table660DF0[2*selector+index]，结果均加120 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_43acf0` + `object_lookup_returns_secondary_pointer_plus_120` | pairfinal 661958[0]=0、661950[0]=0x65B030，*(0x65B030)=2→0x65B0A8；测试 kind19 selector1、index1→table[3]+120=0x900084；无对象→120 | verified |
| `sub_43C380` | 拷贝96字节模板，按主副对象或 kind19 table 解析对象，前三个 word 覆盖为对象 fields5..7，返回对象地址 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_43c380` + `hud_template_copy_returns_pairfinal_secondary_object` | pairfinal 7C4BEC=0、template0 首3 word=[-1029734721,1091178096,1115710673]、661950[0]=0x65B030、kind2、fields5..7 同值→words=template0 且 addr=0x65B030；测试 kind19→table[2]=0x712345 且写 [1,2,3] | verified |
| `sub_43C770` | 两 gate 后 mode7C4BEC==1 取2槽否则1槽；primary kind>=25 时 offset=0x65A9F0+800*5B03B4[kind]+400*i | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_43c770` + `display_pool_selection_uses_retail_table` | pairfinal 7C4D60=0、7C4D30=0、5B03B4[0..2]=[1,2,3]→不赋值；测试 kind25、26 且 table10、20→offset 0x65C930、0x65EA00，kind24→无 | verified |
| `sub_43C870` | event25..31 写驾驶视觉字段，使用 raw float bits（6.0、0.2、-5.0、0.005 等），case31 拷9个 basis float | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_43c870` + `driver_visual_events_match_retail_float_bits` | pairfinal 7C4D60=0；反编译 bits：event27→1086324736=6.0、1045220557=0.2；event28→1069547520=1.5、1000593162=0.005；event29→1.0、4.0、-5.0、0.25；event30→4.8、1.6、0.001；测试断言字段与 bits | verified |
| `sub_43EBC0` | now*0.00048828125*6.2831854820251465 的 sin、cos，位移分别加 5、2、8 倍并选 primary 或 flagged 位置 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_43ebc0` + `orbit_position_uses_pairfinal_tick_559` | pairfinal 853B5C=559、flt_592A92=0.00048828125、flt_592A96=6.2831854820251465、flt_592A9A..AA2=5、2、8；测试 now0→[10,2,8]；now559→[4.2815246,3.9792440,15.916976] | verified |
| `sub_43ED80` | direction1 取负 z、2 用 -z 为 x 清 z、3 把 z 移到 x 清 z，然后乘3x3 basis 加 translation | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_43ed80` + `direction_transform_matches_retail_axis_switch` | pairfinal dword_661968[0..7]=0；反编译 switch 常量1、2、3；测试 identity basis、t=(10,20,30)、local=(1,2,3)：dir0→(11,22,33)、1→(11,22,27)、2→(7,22,30)、3→(13,22,30) | verified |
| `sub_43F4A0` | now-last>=2 更新 phase（±0.001 或 661974*0.0001），按 2pi*phase 旋转 offset 并写 position | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_43f4a0` + `spin_update_uses_pairfinal_tick_4066` | pairfinal 9E6D54=4066、661970=0、661974=0、flt_592ABE=6.2831854820251465；测试 last=4064、amp4.8/1.6/4.8→phase0.001、pos[5.799905,3.606283,3.030159]；同 tick→false | verified |
| `sub_4429F0` | flags 清 bit0 与 0x7E，按 variant 取1、2 或 826566>>16 再加 7C4D00；result==8 或 mode1/2/4 或 variant3 时置 0x81 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_4429f0` + `rule_flags_match_pairfinal_mode0_inputs` | pairfinal 7C4BF4=0、7C4BEC=0、7C4D00=7、826566>>16=1；测试 mode0/variant0→result8→lhs 0xAA→0xAB、rhs 0xAA→0xAB；variant1→numeric9；mode3→none；variant4 high3→10 | verified |
| `sub_4442A0` | 清零偏移135..178的44字区域，保留141与172，140写入 dword_853B64 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_4442a0` + `reset_block_preserves_141_and_172_and_sets_512` | pairfinal dword_853B64=0x200；测试44字全 0xDEADBEEF→仅 index5=0x200，index6、37保持 0xDEADBEEF，其余为0 | verified |
| `sub_444700` | 起始格节点 v6=7+1-1=7、v7=3*(i-v6)-1，负节点走65A9D0+v7，偏移为 ±0.5±speed/2 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_444700` + `grid_nodes_match_pairfinal_road_node_sequence` | pairfinal 65A9D0=0x43F=1087、7C4D54=7、7C4D4C=1、7C4CF0=0；测试 nodes=[1065,1068,1071,1074,1077,1080,1083,1086]，offsets=[-2.5,2.5,-2.5,2.5,-2.5,2.5,-2.5,2.75]，与 pairfinal 671118、67111C 一致 | verified |
| `sub_4451C0` | 写10个默认回调地址；byte504 bit2 切 AI 为0与0x4123A0，bits 0x10、0x20 换0x419300、0x404CC0；领跑条件覆盖4槽并置 byte505 bit2 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_4451c0` + `dispatch_table_matches_pairfinal_callback_slots` | pairfinal 默认 slots[1]=0x512D00、slots[2]=0x460A90 与玩家函数地址一致；测试 byte504=2→(0,0x4123A0)，0x12→0x419300，0x22→0x404CC0，leader condition→0x418020、0x40FF70、0x4F68B0、0x4F7040 | verified |
| `sub_445F10` | index0..11循环清24个count，写对称列11-index与12+index颜色，index加1模12，reset 清index | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_445f10` + `flashing_ring_sets_symmetric_columns` | pairfinal 671188=0、675FF4 区为0；反编译颜色常量 -6316033（mode0）、-65536（mode3）；测试 index0→colors[11]、[12]=-6316033、index1，reset→index0，counts全0；mode3→-65536 | verified |
| `sub_446040` | count=3-(index>>2)，24列统一颜色，index模16、wrap模4，返回 wrap或index | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_446040` + `column_count_cycle_uses_16_4_modulus` | pairfinal 671190=0、671194=0；测试 index0→counts全3、colors=-6316033、index1；index15→counts全0、colors=-13684865、index0、wrap1 | verified |
| `sub_446120` | count=index>>2，其余同16、4周期模式 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_446120` + `column_index_cycle_uses_shifted_pattern` | pairfinal 671198=0、67119C=0；测试 index0→counts全0、colors=-13684865、index1；index12→counts全3、colors=-6316033、返回13 | verified |
| `sub_4462F0` | 24列中 (i+12)%24==index 或 ==24-index-1 的列置亮色，其余暗色；24周期并 wrap 模3 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_4462f0` + `diagonal_cycle_sets_two_cells` | pairfinal 6711A4=0、6711A8=0；测试 index0→亮列11、12，counts全0、色 -6316033、返回1、index1；index6→亮列5、18 | verified |
| `sub_4463E0` | 24列中 index 与 (index+12)%24 置亮色，其余暗色；24周期并 wrap 模3 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_4463e0` + `double_column_cycle_sets_two_cells` | pairfinal 6711AC=0、6711B0=0；测试 index0→亮列0、12，返回1、index1；index6→亮列6、18 | verified |
| `sub_448540` | count<8 时追加24字节记录，a6 clamp到[0,10]，offset16=round_ties_even(a6*65536)，count加1 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_448540` + `event_record_clamps_and_fixed_point_uses_65536` | 反编译常量 flt_593115=10.0、flt_593119=65536.0；测试 a6=0.3→19661，a6=15→655360，a6=-4→0，第9条被拒绝且 count 保持8 | verified |
| `sub_44DEF0` | v6=total/3、v7=2*v6；target!=prev 时判断穿越边界，可选反号，更新 counter128 与 counter127 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_44def0` + `draft_thresholds_use_pairfinal_1087_total` | pairfinal 65A9D0=0x43F=1087→v6=362、v7=724；测试 prev800→target300→counter128 2→1；prev300→target800 invert=false→counter128+1，invert=true→counter127+1；target724 边界不改计数器 | verified |
| `sub_44EE00` | 主序按 key248 稳定插入排序，7C4CF0 时反转，写 field500=index，再按 key244 排序副序 | `crates/nfs4-engine/src/retail_align_batch164.rs::sub_44ee00` + `stable_sort_matches_pairfinal_racer_order` | pairfinal 661A60=8、7C4CF0=0，8个 key248=[1065,1068,1071,1074,1077,1080,1083,1086]、key244全0、field500=[0..7]；测试输出同序且 field500=[0..7]，reverse→逆序及 field500=[7..0] | verified |
| `sub_45AA70` | 三浮点结果字段钳制到 ±1.8 | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_45aa70` + `clamp_45aa70_uses_pairfinal_1_8_limit` | pairfinal f32 @0x5B0978=0x3FE66666=1.8；2.5→1.8，-3.0→-1.8，0.3 不变，边界 1.8 保持；测试 `clamp_45aa70_uses_pairfinal_1_8_limit` | verified |
| `sub_49E980` | 扫描码→零售键码映射 | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_49e980` + `key_maps_49e980_and_49e8f0_match_retail_table` | 常量表：1→27、28→13、0x48→18432、75→19200、77→19712、80→20480，其余 0；测试 `key_maps_49e980_and_49e8f0_match_retail_table` | verified |
| `sub_49E8F0` | 零售键码→扫描码反查（0x1B→1 经反汇编确认） | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_49e8f0` + `key_maps_49e980_and_49e8f0_match_retail_table` | 0x0D→28、0x1B→1、0x4800→72、0x4B00→75、0x4D00→77、0x5000→80，其余 0；测试 `key_maps_49e980_and_49e8f0_match_retail_table` | verified |
| `sub_47FEF0` | 字符过滤判定（拒绝集合） | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_47fef0` + `char_filter_47fef0_matches_decompile_branches` | 0..255 全枚举：拒绝 {0x00,0x09,0x2A,0x2F,0x3A,0x3C,0x3E,0x3F,0x5C,0x7C} 共 10 个值，其余 246 个接受；测试 `char_filter_47fef0_matches_decompile_branches` | verified |
| `sub_4B3180` | 256 个打包 RGB 按最大通道归一化 | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4b3180` + `normalize_rgb_4b3180_scales_by_max_channel` | 0x00102030→0x00030609；0xAB00FF10→0xAB00FE0F；0x00008040→0x00004020；alpha 保留；测试 `normalize_rgb_4b3180_scales_by_max_channel` | verified |
| `sub_4CA930` | 以末段差值挤出顶点 | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4ca930` + `extrude_vertices_4ca930_uses_last_segment_delta` | (1,2,3),(4,6,9) 差值 (3,4,6)；count=4 得 (1,2,3),(4,6,9),(7,10,15),(10,14,21)；测试 `extrude_vertices_4ca930_uses_last_segment_delta` | verified |
| `sub_4BA9C0` | 16 位字段合并并取有符号最大值 | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4ba9c0` + `word_combine_4ba9c0_and_4bc660_pick_signed_maxima` | w[20]=w[6]、w[19]=w[7]、w[21]=2*w[88]+w[72]；样例 w81=10,w73=20,w85=-5,w89=30→30；w81=500→500；测试 `word_combine_4ba9c0_and_4bc660_pick_signed_maxima` | verified |
| `sub_4BC660` | 第二变体六候选有符号最大值 | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4bc660` + `word_combine_4ba9c0_and_4bc660_pick_signed_maxima` | w[21]=w[72]；候选 85,93,89,97,81,73；样例 10,20,-3,25,12,18→25，清零 97→20；测试 `word_combine_4ba9c0_and_4bc660_pick_signed_maxima` | verified |
| `sub_47A730` | 颜色斜坡整数插值 | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_47a730` + `gradient_47a730_interpolates_color_ramp` | a1=100,a2=200,a6=50→*a3=192；低 13 高 87 宽 74；a5=50→*a4=128；a5=100→*a4=0；a3=0→*a4=128；测试 `gradient_47a730_interpolates_color_ramp` | verified |
| `sub_469570` | 32x32 与 32x64 梯度表及掩码参数 | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_469570` + `gamma_tables_469570_match_dump_constants_and_formulas` | pairfinal dword_5C3930=0x10 走 else：5,11,2016,63488,31；small[0]=0、small[31*32+31]=31、large[31*64+63]=63；15 分支为 5,10,992,31744,31；测试 `gamma_tables_469570_match_dump_constants_and_formulas` | verified |
| `sub_4D9B90` | 双数组 4 轮原地平滑 | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4d9b90` + `smooth_loop_4d9b90_runs_four_in_place_passes` | flt_599B53=0x3EAAAAAB=1/3；[1,2,3] 四轮后 [2.3304887,2.3345699,2.333458]，末值 bits=0x40155760；测试 `smooth_loop_4d9b90_runs_four_in_place_passes` | verified |
| `sub_4C40E0` | 按 16 个桶稳定重编号 | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4c40e0` + `bucket_order_4c40e0_groups_by_sixteen_buckets` | count=5，桶 2,0,1,2,0 → out=[3,0,2,4,1] 返回 16；无表时 identity 返回 5；测试 `bucket_order_4c40e0_groups_by_sixteen_buckets` | verified |
| `sub_4DB530` | 五分区 HUD 命中测试 | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4db530` + `layout_hit_4db530_selects_five_panel_regions` | pairfinal dword_853A98=3840、dword_853A9C=2160；0x599BEF=0.3125、0x599BF7=0.6875、0x599BFF=0.91、0x599C07=0.9975；(1400,2000)→0、(1700,2000)→1、(1900,2000)→2、(2100,2000)→3、(2300,2000)→4、(1340,2000)→None；测试 `layout_hit_4db530_selects_five_panel_regions` | verified |
| `sub_4E1DB0` | 32 项定时门控表查询 | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4e1db0` + `gate_entry_4e1db0_matches_pairfinal_records` | pairfinal dword_7C3D44=0、dword_853B5C=559、byte_5AEBF0=0；entry0→-2168085；entry1 被 (0+559)&1 阻断→0；entry5→-2157034；entry6 clock559→-2157034、clock5→0；entry7→-65536；index32→0；测试 `gate_entry_4e1db0_matches_pairfinal_records` | verified |
| `sub_4EC880` | 3x3 环形索引更新 | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4ec880` + `ring_index_4ec880_handles_sentinels_and_base_nine` | pairfinal dword_8ADBF4=1、dword_8ADBF8=0；10→返回1、状态(1,1)；-1 复制第二项；-3 不变；-2→返回0、状态(-2,4)；18→返回2、状态(0,4)；测试 `ring_index_4ec880_handles_sentinels_and_base_nine` | verified |
| `sub_4ECAC0` | 顶点包围盒半尺寸 | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4ecac0` + `bbox_half_extents_4ecac0_uses_half_constant` | pairfinal dbl_59A254=0.5；{(-1,2,3),(5,-4,7),(0,0,0)}→(3,3,3.5)，末值 bits=0x40600000；空表返回 0；测试 `bbox_half_extents_4ecac0_uses_half_constant` | verified |
| `sub_4972E0` | 仪表表查找（两个标志分支） | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4972e0` + `speed_table_4972e0_reads_pairfinal_tables` | pairfinal 表：flag 0x20 idx0→(260,70)、idx5→(260,205)、idx6→None；flag 0x10 idx0→(255,70)、idx20→(255,430)、idx21→None；测试 `speed_table_4972e0_reads_pairfinal_tables` | verified |
| `sub_4A7B20` | 八个图标槽最近距离选择 | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4a7b20` + `icon_scan_4a7b20_finds_nearest_8_slot` | pairfinal dword_821B30=365、dword_821B34=460；x 偏移 [28,48,56,48,28,8,0,8]、y 偏移 [0,8,28,48,56,48,28,8]；(301,424)→2、(357,424)→6、(329,452)→0、(309,444)→1、(0,0)→-1；测试 `icon_scan_4a7b20_finds_nearest_8_slot` | verified |
| `sub_49AC80` | 读取 288 字节档案三条字符串并返回首双字 | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_49ac80` + `triple_strings_49ac80_and_49ad30_roundtrip_pairfinal` | pairfinal dword_72B3EC=0x052FC0C4，首双字 0x174C；偏移 8/19/275 得 River/Lamborghini/Diablo SV；首双字 0 时不复制；测试 `triple_strings_49ac80_and_49ad30_roundtrip_pairfinal` | verified |
| `sub_49AD30` | 写入上述档案的三字符串与双字 | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_49ad30` + `triple_strings_49ac80_and_49ad30_roundtrip_pairfinal` | 写 0x12345678、0x9ABCDEF0 及偏移 8/19/275 的 Racer/Car/Team 后 sub_49ac80 回读一致；测试 `triple_strings_49ac80_and_49ad30_roundtrip_pairfinal` | verified |
| `sub_4DBA60` | 小地图投影（索引 0 表值） | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4dba60` + `projection_4dba60_matches_pairfinal_scales` | pairfinal 常数值 0.0010824409546330571、722.887085、104.091431、0.8251276、-0.56494647；初值 (198,301.5)、半幅 193.5；state19=0 且 (0,0)→(94.47165,188.88419)；state19=1→(349.41037,279.69781)；测试 `projection_4dba60_matches_pairfinal_scales` | verified |
| `sub_49ECA0` | 首令牌复制与 TAB 展开为三空格 | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_49eca0` + `whitespace_normalize_49eca0_expands_tabs_and_returns_prefix_len` | 常量串 @0x597995 为 3 个空格；foo+TAB+bar 返回 3 且输出 foo；前导 TAB 的 TAB+Hello 返回 1 且输出 3 空格；空格+TAB 的 3 字节前导返回 3 输出 5 空格；测试 `whitespace_normalize_49eca0_expands_tabs_and_returns_prefix_len` | verified |
| `sub_4EDF60` | RGB→8 位 HSV 及舍入 | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4edf60` + `rgb_to_hsv_4edf60_matches_rounding_branches` | (255,0,0,255)→(0,255,255,255)；(0,0,255,10)→(171,255,255,10)；(100,150,200,255)→(149,128,200,255)；(200,100,150,7)→(235,128,200,7)；(0,0,0,0)→全 0；常数 0x20000、0x40000、6、255；测试 `rgb_to_hsv_4edf60_matches_rounding_branches` | verified |
| `sub_4DC610` | 赛车状态码决策 0/1/2 | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4dc610` + `state_code_4dc610_follows_pairfinal_globals_and_flags` | pairfinal dword_7C4BE4=0、dword_7C4BF4=0、dword_689FBC=22；默认零结构→2；flags_504 bit0x10→0；dword_7C4BF4=2 且 car_536_20=22→0（cur 不同）或 2（cur 相同）；=3 分支验证 1/0/2 多路径；测试 `state_code_4dc610_follows_pairfinal_globals_and_flags` | verified |
| `sub_4D0550` | 16×5 矩形缩放至 3840×2160 | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4d0550` + `rect_scale_4d0550_uses_pairfinal_3840_2160` | pairfinal dword_853A98=3840、dword_853A9C=2160；(0.5,0.25,0.1,0.9)→(1080,960,216,3455)；负值→0；2.0→(0,0,2159,3839)；测试 `rect_scale_4d0550_uses_pairfinal_3840_2160` | verified |
| `sub_4D1580` | 解析 _MPH/_RPM 记录为速度范围 | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4d1580` + `speed_range_4d1580_parses_pairfinal_mph_rpm_records` | pairfinal 18 条记录中第 14 条 ":F_RPM (0.0 to 0.55)"、第 15 条 ":F_MPH (0.0 to 0.7)"；结果 bits：mph_high=0x3F333333、rpm_high=0x3F0CCCCD；测试 `speed_range_4d1580_parses_pairfinal_mph_rpm_records` | verified |
| `sub_4EBC00` | 按 kind 安装屏幕回调槽 | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4ebc00` + `screen_hooks_4ebc00_assigns_handlers_by_kind` | 记录步长 28 字节、name 为 0 终止；kind 4+data→slot88=data；kind 6→132=Ebf10,88=Ebfd0；kind 9→96=Ebe80；kind 10→128=Ebe80；kind 20→136=Ec040；kind 22/30→88=Ebfd0；kind 32→88=data；has24→68=Ebe00；测试 `screen_hooks_4ebc00_assigns_handlers_by_kind` | verified |
| `sub_4EEE40` | 按部件把骨架数据拷入 132 字节三角记录 | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4eee40` + `skeleton_copy_4eee40_fills_triangle_records` | 常量步长：tri 132、源 56、顶点 32、清零点偏移 20；1 个部件 2 条三角，+4/+8/+12=1/2/3 得 32/64/96+8248+64 偏移；6 个 float 按 +32,+44,+36,+48,+40,+52 顺序拷贝；测试 `skeleton_copy_4eee40_fills_triangle_records` | verified |
| `sub_4D0EF0` | 直线与四边界求交并置位标志 | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4d0ef0` + `line_clip_4d0ef0_sets_flags_and_endpoints` | y=100-x 与 [10,10,50,100] 交点 (50,50) 标志 2；y=x 与 [50,10,100,200] 得 (50,50) 标志 1；边界 100 得标志 8；无交点 a3=1 返回 None；测试 `line_clip_4d0ef0_sets_flags_and_endpoints` | verified |
| `sub_4BE3B0` | HUD 词布局（741404 限制与四段宽度） | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4be3b0` + `hud_words_4be3b0_layout_uses_741404_limit_and_word_math` | pairfinal dword_741404=0；[w44..w47]=3,2,1,4、w48=10、w7=200、w84=100：v4=10→w21=28；v1=-3→v5=-20→w22=-20、w70=169；w67=w71=112；limit=-10 得 v5=-90；测试 `hud_words_4be3b0_layout_uses_741404_limit_and_word_math` | verified |
| `sub_4ED8A0` | 双顶点组按权重线性混合（部分：末尾可见性刷新未移植） | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4ed8a0` + `blend_pose_4ed8a0_is_partial_without_sub_4ed0e0` | weights=[0.5,0.0]、blend=0.25→targets=[0.125,0]；out_a[0]=(1.25,0,0)、out_b[0]=(0,2.25,0)、flags[0]=1；fabs(t)==0 的通道不改写；测试 `blend_pose_4ed8a0_is_partial_without_sub_4ed0e0` | partial |
| `sub_4C1030` | 进度显示数值段（部分：UI 调用 sub_46EB20 未移植） | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4c1030` + `progress_display_4c1030_uses_5000_and_million_constants` | pairfinal dword_7C4CD4=0、flt_598C44=5000.0、dbl_598C48=1000000.0、dbl_598C50=0.5；score=5200→v9=23、fields=[1720,0,0,43478]；bonus 0.5→4220；5000 与 10000 上限验证；测试 `progress_display_4c1030_uses_5000_and_million_constants` | partial |
| `sub_4CD850` | 四边点记录填充与初始向量（部分：sub_454100 投影未移植） | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4cd850` + `quad_projection_4cd850_rotates_row_and_fills_rects` | a1[3]=2、a1[20..22]=1,-3,4→头向量 (-2,6,-8)；12 字节点 (10,20,0) 偏移 (0.5,-0.25)→(10.5,19.75)；测试 `quad_projection_4cd850_rotates_row_and_fills_rects` | partial |
| `sub_4E6A70` | 锁存滚动行遍历（部分：dword_81B008 与回调未移植） | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4e6a70` + `latch_4e6a70_clamps_line_and_iterates_callbacks` | 常量 16 与 +3：target=11,top=10,base_x=10,base_y=20,widths=[20,30]→回调 (0,11,10,39),(1,11,30,39)；回调 0 时返回 0；target=9 返回 1；target=110 返回 0；测试 `latch_4e6a70_clamps_line_and_iterates_callbacks` | partial |
| `sub_46D630` | 二维范围钳制（部分：fSwap 光标调用未移植） | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_46d630` + `viewport_clip_46d630_clamps_rect_to_range` | pairfinal dword_689500=0、dword_689508=3840、dword_689504=0、dword_68950C=2160，存储值 365/460 与 dword_821B30/34 相同；(-5,5000)→(0,2160)；(5000,-5)→(3840,0)；swap=false 原样返回；测试 `viewport_clip_46d630_clamps_rect_to_range` | partial |
| `sub_4B4420` | 脚本项选择（部分：绘制回调未移植） | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4b4420_select` + `script_items_4b4420_and_4b45a0_pick_colour_and_scale` | pairfinal flt_59885A=0.2、flt_59885E=0.2；kind 83 且 hidden=0、code R=16711680、digit 7→1.4；颜色表 B=255、O=14984192、R=16711680、W=16777215、Y=16776960；测试 `script_items_4b4420_and_4b45a0_pick_colour_and_scale` | partial |
| `sub_4B45A0` | 脚本项分发 H/T/B/P（部分：绘制回调未移植） | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4b45a0_select` + `script_items_4b4420_and_4b45a0_pick_colour_and_scale` | kind H/T/B/P 分别选 4B3AF0/4B3D20/4B4210；O=14984192、Y=16776960、B=255、W=16777215；digit 2→0.4；kind S→None；测试 `script_items_4b4420_and_4b45a0_pick_colour_and_scale` | partial |
| `sub_4B76A0` | 纹理字 93/95/96 字节反转（部分：分配未移植） | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4b76a0_swap` + `color_swap_4b76a0_4b7810_4b79a0_swaps_bytes` | 0x11223344→0x44332211、0x55667788→0x88776655、0x99AABBCC→0xCCBBAA99；w[92]=0xDEADBEEF 不变；测试 `color_swap_4b76a0_4b7810_4b79a0_swaps_bytes` | partial |
| `sub_4B7810` | v4[0,2,3] 字节反转（部分：分配未移植） | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4b7810_swap` + `color_swap_4b76a0_4b7810_4b79a0_swaps_bytes` | 四字 [0x01020304,0,0x11223344,0x55667788]→[0x04030201,0,0x44332211,0x88776655]；测试 `color_swap_4b76a0_4b7810_4b79a0_swaps_bytes` | partial |
| `sub_4B79A0` | 同型字节反转（部分：分配未移植） | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4b79a0_swap` + `color_swap_4b76a0_4b7810_4b79a0_swaps_bytes` | 与 sub_4B7810 同结果：0x01020304→0x04030201、0x11223344→0x44332211；测试 `color_swap_4b76a0_4b7810_4b79a0_swaps_bytes` | partial |
| `sub_4EE550` | 调色板高位缩放（部分：sub_4EE210 未移植） | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4ee550_scale` + `palette_highbit_4ee550_scales_channel` | pairfinal dbl_59A2DC=255.0；0x8001→v12=(8*0x8001)低字节=0x08；0xFFFF→v12=0xF8=248；alpha=0xFF 不除、alpha=0x80 除 (255-128)；v8 上限 255；测试 `palette_highbit_4ee550_scales_channel` | partial |
| `sub_4E1030` | 绑定包槽位填充（部分：绑定表选择未移植） | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4e1030_slots` + `binding_packets_4e1030_4e13d0_4e16d0_4e1510_expand_slots` | pairfinal dword_7C3EC8[0]=0x3F、byte_7C3EC0[0]=0xFF；base=index<<28；slot0=+0x80FF01、slot1=+0x7F0001、slot2=+25100289、slot3=+25231105、slot4=+770；flag 0x20→slot5=+1282、0x10→slot6=+1026；slot8=+258、slot9=+514、slot10=+2；测试 `binding_packets_4e1030_4e13d0_4e16d0_4e1510_expand_slots` | partial |
| `sub_4E13D0` | 绑定包变体（部分：绑定表选择未移植） | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4e13d0_slots` + `binding_packets_4e1030_4e13d0_4e16d0_4e1510_expand_slots` | pairfinal dword_7C3EC8[0]=0x3F 表存在；flag 1→slot2=+2、2→3=+258、4→10=+514、8→12=+770、0x10→8=+1026、0x20→4=+1282；测试 `binding_packets_4e1030_4e13d0_4e16d0_4e1510_expand_slots` | partial |
| `sub_4E16D0` | 绑定包全槽变体（部分：绑定表选择未移植） | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4e16d0_slots` + `binding_packets_4e1030_4e13d0_4e16d0_4e1510_expand_slots` | 0xFF flags 得 slot4=+2、7=+258、5=+514、6=+770、8=+1026、10=+1282、11=+1538、12=+1794；flag 4 单独不清零 5/6 组合要求 4 与 8 同时为 1；测试 `binding_packets_4e1030_4e13d0_4e16d0_4e1510_expand_slots` | partial |
| `sub_4E1510` | 绑定包双标志字节变体（部分：绑定表选择未移植） | `crates/nfs4-engine/src/retail_align_batch165.rs::sub_4e1510_slots` + `binding_packets_4e1030_4e13d0_4e16d0_4e1510_expand_slots` | flags 0xFF、flags2 0xFF：slot10=+1794、slot11=+2050、slot12=+2306；第二字节 bit1→slot11=+2050、bit2→slot12=+2306；测试 `binding_packets_4e1030_4e13d0_4e16d0_4e1510_expand_slots` | partial |
| `sub_4F07E0` | 32 字节步长取偏移 8 的 f32 最小值；初值 65535.0，按 `fcom st(1); fnstsw ax; sahf; jbe` 仅在 value>best 时保留旧值，否则写入 value（含相等/无序） | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_4f07e0_min_at_offset_8` + `sub_4f07e0_minimum_uses_stride_32_and_initial_65535` | 实际汇编 0x4F07FC fcom/fnstsw/sahf/jbe、常量 65535.0(0x477FFF00)、步长 32、偏移 8；测试 70000/12.5/70000 → 12.5（bits 0x41480000），全大于 65535 → 65535.0，错位字节不影响，NaN 后接 12.5 → 12.5、12.5 后接 NaN → NaN；测试名 `sub_4f07e0_minimum_uses_stride_32_and_initial_65535` | verified |
| `sub_4FB960` | 轮询门：(word_82650C != 0 且 dword_826518 == 3 且 sub_4F2490() < dword_9E6D54) 或 byte_5C3AD1 != 0 | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_4fb960_is_due` + `sub_4fb960_gate_combines_deadline_and_pressed` | pairfinal dword_9E6D54=4066、dword_826518=0；测试 (true,3,4065,4066,false)→true，progress=4066→false，state=0→false，pressed=true→true；测试名 `sub_4fb960_gate_combines_deadline_and_pressed` | verified |
| `sub_4FC340` | 构造 8 字节槽消息 tag=2、offset 4 写参数 dword，随后交 sub_4FB400 发送（发送未接入） | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_4fc340_slot_message` + `sub_4fc340_and_4fc5e0_message_layouts` | 常量 tag=2、长度 8、偏移 4；a1=0x12345678 → bytes[4..8]=78 56 34 12 且 bytes[1..4]=0；测试名 `sub_4fc340_and_4fc5e0_message_layouts` | partial |
| `sub_4FC5E0` | word_82650C == 0 时构造 8 字节时钟消息 tag=3、offset 4 写 dword_9E6D54（发送未接入） | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_4fc5e0_timer_message` + `sub_4fc340_and_4fc5e0_message_layouts` | 常量 tag=3、长度 8、偏移 4；pairfinal tick=4066 → bytes[4..8]=E2 0F 00 00；service_on=true→None；测试名 `sub_4fc340_and_4fc5e0_message_layouts` | partial |
| `sub_504140` | 四项探测结果合成 4 位掩码：第 i 项为真则按位或 1<<i | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_504140_slot_mask` + `sub_504140_masks_four_probe_bits` | 四次循环、移位 i=0..3；[false;4]→0、[true,false,true,true]→13、[false,true,false,false]→2、全真→15；测试名 `sub_504140_masks_four_probe_bits` | verified |
| `sub_5047C0` | 把查询值 clamp 到 32..=512 后左移 20 | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_5047c0_clamped_shift` + `sub_5047c0_clamps_32_to_512_then_shifts_20` | 常量 32/512/20；0 与 31→33554432，32→33554432，100→104857600，512→536870912，9999→536870912；测试名 `sub_5047c0_clamps_32_to_512_then_shifts_20` | verified |
| `sub_504B90` | 资源名改写：0x2F `/`→`\`，`@`→NUL 并截止，最多写 51 字节且补 NUL，`@` 后数字作为 atoi 结果返回 | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_504b90_normalise_resource` + `sub_504b90_rewrites_resource_name_and_suffix` | 常量 0x2F/0x5C/0x40、'0'=0x30、'9'=0x39、预算 52；"dir/sub@12" → 名称 "dir\sub" 加 NUL 且后缀 Some(12)；60 个 x → 输出长 51；"car@x" 后缀 None；测试名 `sub_504b90_rewrites_resource_name_and_suffix` | verified |
| `sub_505480` | 屏幕条目 flags 字节置位 0x80 | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_505480_set_flag` + `sub_505480_and_5054b0_flip_only_bit_7` | 掩码 0x80；0x7F→0xFF，0→0x80，保留低 7 位 0x7F；测试名 `sub_505480_and_5054b0_flip_only_bit_7` | verified |
| `sub_5054B0` | 屏幕条目 flags 字节清除 0x80 | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_5054b0_clear_flag` + `sub_505480_and_5054b0_flip_only_bit_7` | 掩码 0x80；0xFF→0x7F，0x80→0，0x7F→0x7F；测试名 `sub_505480_and_5054b0_flip_only_bit_7` | verified |
| `sub_5054E0` | 28 字节步长记录链，offset 4 为选择子，遇 0 结束；按 clear 参数置位/清位 0x80，返回处理数 | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_5054e0_apply` + `sub_5054e0_applies_selectors_until_zero` | 常量步长 28、偏移 4、位 0x80；选择子 [1,3,0,5] 只处理 2 项，set 后 flags[1]=0x80、flags[3]=0x80、flags[5]=0；clear 后 0xFF→0x7F、0x9F→0x1F；测试名 `sub_5054e0_applies_selectors_until_zero` | verified |
| `sub_505F40` | 写 limit=now、remaining=now、step=max(1, now/384)、active=false；随后调 sub_505400(0x180) | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_505f40_set_limit` + `sub_505f40_medium_timer_uses_384` | pairfinal dword_9E6D54=4066 → step 4066/384=10；0→step1、383→1、384→1、768→2；外部刷新调用 0x180=384；测试名 `sub_505f40_medium_timer_uses_384` | verified |
| `sub_506050` | active 时推进倒计时：remaining==0 直接完成；否则 next=remaining-step，<=0 则完成并归零，返回 (remaining, finished) | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_506050_advance` + `sub_506050_timer_advance_reports_finish` | 分支值：(true,100,10)→(90,false)，(true,10,10)→(0,true)，(true,7,10)→(0,true)，(true,0,10)→(0,true)，非 active→None；测试名 `sub_506050_timer_advance_reports_finish` | verified |
| `sub_508B90` | 按 flags 字节符号、flags 低 4 位==1、size 阈值选 (256,256) 或 (128,256)；后续初始化未接入 | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_508b90_split_and_scale` + `sub_508b90_picks_256_or_128_with_256` | 常量 0xF、0x200000、0x400000、128、256；(false,1,0x200000)→(128,256)，(false,1,0x200001)→(256,256)，(false,0,0x400000)→(128,256)，(false,0,0x400001)→(256,256)，negative→(256,256)；测试名 `sub_508b90_picks_256_or_128_with_256` | partial |
| `sub_50BB40` | 由 timer 与 abs(source) 算两个淡出权重：w615=-timer*abs，w616=-(1-timer)*abs | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_50bb40_fade_weights` + `sub_50bb40_fade_weights_match_pairfinal_timer` | pairfinal dword_828F58=558 != dword_853B5C=559 且 timer=52453/65536=0.80036926；source=-1 时 w615≈-0.800369、w616≈-0.199631；source=2、timer=.25 → (-0.5,-1.5)；测试名 `sub_50bb40_fade_weights_match_pairfinal_timer` | verified |
| `sub_511240` | 下一截止 tick = dword_9E6D54 + 640 | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_511240_deadline` + `sub_511240_deadline_is_now_plus_640` | 常量 640；pairfinal dword_9E6D54=4066 → 4706；0→640，-640→0；测试名 `sub_511240_deadline_is_now_plus_640` | verified |
| `sub_513030` | 门控：dword_7C4BE8 != 0 且 (dword_7C4BEC <= 1 或 dword_7C4D40 == 0) 且 sub_52C4A0() == 0 | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_513030_allows` + `sub_513030_pause_gate_matches_pairfinal_fields` | pairfinal dword_7C4BE8=558、dword_7C4BEC=0、dword_7C4D40=0 → true；selector=2、d40=1 → false；selector=1、d40=7 → true；flag=0 → false；probe=1 → false；测试名 `sub_513030_pause_gate_matches_pairfinal_fields` | verified |
| `sub_513580` | 五态索引：value+=delta；>=5→0，<0→4；ready() 为假且 value!=start 时循环；写回并返回 | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_513580_wrap5` + `sub_513580_wraps_five_states_once_per_iteration` | 边界 5 与 4；start4 delta2→0，0/-1→4，0/-6→4，0/9→0；ready 恒假时 start4 delta2 迭代 3 次回到 4；测试名 `sub_513580_wraps_five_states_once_per_iteration` | verified |
| `sub_514810` | 首尾字节都不是 32（空格）时返回 true，否则 false | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_514810_is_tight` + `sub_514810_rejects_space_at_either_edge` | 常量 32、返回 1/0；"abc"→true，" abc"/"abc "/" abc "→false，"a b"→true，空切片→false；测试名 `sub_514810_rejects_space_at_either_edge` | verified |
| `sub_51C4B0` | 条件：dword_6813B4 >= dword_853B28 且 dword_853B70 == 0 | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_51c4b0_should_run` + `sub_51c4b0_compares_tick_and_zero_flag` | pairfinal dword_6813B4=291、dword_853B28=0、dword_853B70=0 → true；290<291→false；flag=1→false；测试名 `sub_51c4b0_compares_tick_and_zero_flag` | verified |
| `sub_52A260` | 三种流类型 magic：1833189709、1698971981、1799635277（0x6D44414D、0x6544414D、0x6B44414D） | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_52a260_is_stream_magic` + `sub_52a260_accepts_the_three_stream_magics` | 三个 dword 字面量精确命中；0 与 0x6D44414C → false；测试名 `sub_52a260_accepts_the_three_stream_magics` | verified |
| `sub_530120` | 扫 rows*cols 个 u16 的高 nibble：0xF000 跳过，其它非 0→2；出现 0→记 1；全 0xF000→0 | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_530120_classify_words` + `sub_530120_scans_word_high_nibbles` | 掩码 0xF000；6 个 0xF000→0，含 0x0000→1，含 0x1000→2，仅检查 rows*cols 个；测试名 `sub_530120_scans_word_high_nibbles` | verified |
| `sub_5301B0` | 扫 rows*cols 个 u32 的高字节：0xFF000000 跳过，其它非 0→2；出现 0→记 1；全 0xFF000000→0 | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_5301b0_classify_dwords` + `sub_5301b0_scans_dword_high_bytes` | 掩码 0xFF000000（-16777216）；6 个 0xFF000000→0，含 0→1，含 0x01000000→2；测试名 `sub_5301b0_scans_dword_high_bytes` | verified |
| `sub_534470` | 从 start 行起清零 9x10 dword 网格余下部分；start>=9 不清零（尾部全局写与返回值未接入） | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_534470_clear_rows` + `sub_534470_clears_nine_by_ten_rows_from_start` | 行数 9、列数 10；start7→清 20 个 dword 且第 69 项保留 7；start9→0 个且全保留；start0→90 个全 0；测试名 `sub_534470_clears_nine_by_ten_rows_from_start` | partial |
| `sub_53A960` | 刷新判定：now < last 或 last + (selector==2 ? 7680 : 1920) <= now | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_53a960_should_refresh` + `sub_53a960_refreshes_at_1920_or_7680_ticks` | 间隔 1920/7680；1919→false、1920→true、7679(selector2)→false、7680→true、now=-1 last=0→true；pairfinal now=4066、last=0、selector=0→true；测试名 `sub_53a960_refreshes_at_1920_or_7680_ticks` | verified |
| `sub_53B040` | 由 count、field68、used 算 nonempty=field68>0、behind=field68<used-8，并带 count；sub_45FE20 调用未接入 | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_53b040_progress_flags` + `sub_53b040_progress_flags_use_field68_and_minus_8` | 偏移 68 与减 8；count3、field68=5、used=13→nonempty true、behind false；used=14→behind true；field68=0→nonempty false；count=0→两者 false；测试名 `sub_53b040_progress_flags_use_field68_and_minus_8` | partial |
| `sub_53BD70` | 遍历 6-dword 记录表，首条谓词命中返回索引，否则 -1 | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_53bd70_find_matching` + `sub_53bd70_returns_first_matching_six_dword_record` | 记录长 6 个 dword、无命中返回 -1；3 条记录中按 record[0]==7 → 1，record[5]==18 → 2，全假→-1，空表→-1；测试名 `sub_53bd70_returns_first_matching_six_dword_record` | verified |
| `sub_53D630` | selector==1 用底址 0x8B0770 否则 0x8B0068；地址 = base + 36*index + 8；index==-1 返回 0 | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_53d630_record_address` + `sub_53d630_selects_base_and_stride_36` | 常量 0x8B0770、0x8B0068、36、8、-1；selector0 index0→0x8B0070；index3→0x8B00DC；selector1 index2→0x8B07C0；index-1→0；测试名 `sub_53d630_selects_base_and_stride_36` | verified |
| `sub_53D9C0` | 按 selector 选 0x8B0068/0x8B0770 表；src 至少 36 字节时按 36 字节记录复制，最多 50 条，返回复制字节数 | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_53d9c0_copy_records` + `sub_53d9c0_copies_at_most_fifty_records_of_36_bytes` | 常量 36(0x24) 与 50；72 字节源→复制 72 且 table1 不变；35 字节→0；2000 字节→1800（50 条）；测试名 `sub_53d9c0_copies_at_most_fifty_records_of_36_bytes` | verified |
| `sub_53E220` | 曲线 ((a1-60)/360*0.9) 平方后 clamp 到 0..=1，再乘 65536 截断为整数（f32 中间舍入） | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_53e220_volume_curve` / `sub_53e220_scaled` + `sub_53e220_curve_matches_dump_constants` | pairfinal flt_5A994D=-60.0、dword_5C37E8=360、dbl_5A9951=0.9、flt_5A9959=65536.0；60→0，-60→5898，0→1474，300→23592，420 与 -300→53084，600→65536；f32 bits 0x3F4F5C28；测试名 `sub_53e220_curve_matches_dump_constants` | verified |
| `sub_53FF40` | 生成 sub_53E770 的 7 个参数：a2、a4、90*a3+60、96*a2+249、1、1、((a1*dword_8B0F84/24)<<24)+0xFFFFFF | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_53ff40_glyph_parameters` + `sub_53ff40_geometry_and_alpha_formula` | pairfinal dword_8B0F84=255；a1=0、a2=2、a3=3、a4=7 → [2,7,330,441,1,1,0xFFFFFF]；a1=24→alpha=-1，a1=12→alpha=0x7FFFFFFF；常量 90/96/60/249/24/0xFFFFFF；测试名 `sub_53ff40_geometry_and_alpha_formula` | verified |
| `sub_54505A` | 从 cursor 起按 12 字节环形扫描，占用则前进 12；cursor>0x9E690B 回绕到 0x8C198C；返回首个空闲 cursor | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_54505a_find_slot` + `sub_54505a_ring_advances_by_12_and_wraps_at_limit` | 常量步长 12、上限 0x9E690B、回绕址 0x8C198C；base 空闲→base；base 与 base+12 占用→base+24；0x9E6900 占用→回绕 base；测试名 `sub_54505a_ring_advances_by_12_and_wraps_at_limit` | verified |
| `sub_545870` | slot 低 4 位索引 16 项表；表项非 0 则清 0 并返回 true，否则 false | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_545870_release_slot` + `sub_545870_uses_low_nibble_and_pairfinal_table` | 掩码 0xF、16 项；pairfinal table[0]=0x052E0040、table[1]=0x052E0040、其余 0；slot0→true 且 table[0]=0，slot17→true（低 nibble 1），slot2→false，-14（低 nibble 2）→true；测试名 `sub_545870_uses_low_nibble_and_pairfinal_table` | verified |
| `sub_547220` | tan(turns)=sin/cos：sin 与 cos 先各自舍入为 f32，再经 sub_547190 双精度除 | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_547220_tan_turns` + `sub_547220_tangent_is_sin_over_cos_in_retail_turns` | 0→0；0.125→约 1.0；0.125 与 0.5 的结果 bits 分别等于 retail_float_div(retail_sincos_turns(x)) 的 bits；测试名 `sub_547220_tangent_is_sin_over_cos_in_retail_turns` | verified |
| `sub_548660` | dst 严格位于 (src, src+len) 时从尾向前复制；否则走外部 memcpy 分支（该分支未建模） | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_548660_overlap_copy` + `sub_548660_overlap_copies_backwards_only_when_needed` | src=0、dst=2、len=4 重叠时 "ABCDEF"→"ABABCD"；dst=4、len=2 返回 false 且原样；dst=0 返回 false；测试名 `sub_548660_overlap_copies_backwards_only_when_needed` | partial |
| `sub_5493C0` | 读表 byte[16*index+5]：0..=2 走低层路径，3 走 handler，其余返回 -7（各分支调用未接入） | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_5493c0_route_from_table` + `sub_5493c0_routes_table_byte_at_16n_plus_5` | 偏移 16*index+5、阈值 2/3、错误码 -7；pairfinal byte_9E6DC0 首行第 6 字节=0x02→Low；table[21]=3→Handler；table[37]=4→Unsupported；测试名 `sub_5493c0_routes_table_byte_at_16n_plus_5` | partial |
| `sub_549F70` | 按消息首 dword magic 分派 SCDl/SCHl/SCEl/SCCl，其它释放消息（各 handler 未接入） | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_549f70_opcode` + `sub_549f70_selects_four_stream_opcodes` | 1816413011=0x6C444353→Scd；1816675155=0x6C484353→Sch；1816478547=0x6C454353→Sce；1816347475=0x6C434353→Scc；0x6C444352 与 0→None；测试名 `sub_549f70_selects_four_stream_opcodes` | partial |
| `sub_54A860` | 768 个 dword 中每第 3 个（0,3,..,765 共 256）置 -1；对 j<count 发 (j+1,j) 回调；返回 0 | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_54a860_init` + `sub_54a860_initialises_every_third_dword_and_links` | 常量 768、步长 3、-1、0；索引 0/3/765→0xFFFFFFFF，1/766 保留 123；count=3 时回调 (1,0),(2,1),(3,2)；256 项；测试名 `sub_54a860_initialises_every_third_dword_and_links` | verified |
| `sub_54D570` | 8 项缓存：命中返回 index*4；否则写 slot0 或首个空槽并返回其字节偏移；满且无命中返回 32 | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_54d570_slot` + `sub_54d570_cache_lookup_and_insertion_matches_pairfinal_table` | pairfinal dword_9E6CE0=[0x00459E10,0,0,0,0,0,0,0]：查 0x459E10→0，查 0x1234→4 并写 cache[1]，查 13→12（slot3），全满查 99→32，空 cache 写 77→0；测试名 `sub_54d570_cache_lookup_and_insertion_matches_pairfinal_table` | verified |
| `sub_54F680` | id 相等时给 4-dword 点加 (dx,dy,dx,dy)，否则原样返回 false | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_54f680_translate` + `sub_54f680_translations_add_dx_dy_pairwise` | pairfinal dword_9EDA98=0、dword_9EDAB8=0、dword_9EDABC=0，id0 且 dx/dy=0 保持 [10,20,30,40]；加 +7/-3 → [17,17,37,37]；id 不等→false 且不变；测试名 `sub_54f680_translations_add_dx_dy_pairwise` | verified |
| `sub_5509F0` | 256 项调色板转换：out = 0xFF000000 或 src[0]<<16 或 src[1]<<8 或 src[2] | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_5509f0_decode_palette` + `sub_5509f0_palette_is_argb_from_three_bytes` | 256 项、0xFF000000、移位 16/8；[0x12,0x34,0x56,0x78]→0xFF123456；[0,0,0,0xFF]→0xFF000000；[0xFF,0xFF,0xFF,0]→0xFFFFFFFF；测试名 `sub_5509f0_palette_is_argb_from_three_bytes` | verified |
| `sub_551BD0` | 按 nibble 合并：偶数位置取源低 nibble、奇数位置取源高 nibble；源 nibble 非 0 才替换目的对应 nibble，保留另一个 | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_551bd0_merge_nibbles` + `sub_551bd0_merges_non_zero_nibbles_into_destination` | nibbles=4；源 A5 0F、目的 F0 3C → A5 3F；源 nibble 0 不覆盖（[0x10] 只取低 nibble 0）；掩码 0xF0/0x0F 与 <<4；测试名 `sub_551bd0_merges_non_zero_nibbles_into_destination` | verified |
| `sub_551FF0` | value>=256 用 high_table[value>>8]，否则 low_table[value]；id!=0 走 handler[id] 并返回 0，id==0 返回原值（实际回调未接入） | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_551ff0_route` + `sub_551ff0_two_level_dispatch_and_fallback` | 阈值 256 与 >>8；low[5]=2、handler[2]=0x1234→Invoked(Some(0x1234))；value=0x1234→high[0x12]=3→Invoked(Some(0x5678))；low[7]=0→Fallback(7)；0x200→Fallback(0x200)；测试名 `sub_551ff0_two_level_dispatch_and_fallback` | partial |
| `sub_552AA0` | 把矩形写为字段 52=x、53=x+w、54=y、55=y+h | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_552aa0_rect` + `sub_552aa0_rect_fields_at_52_through_55` | 字段索引 52..55（4 个 f32 槽）；x=10、y=20、w=100、h=50 → [10,110,20,70]；(-1.5,2.5,3.5,-0.25)→[-1.5,2.0,2.5,2.25]；测试名 `sub_552aa0_rect_fields_at_52_through_55` | verified |
| `sub_552BD0` | 生成 0..count 恒等序列；count==0 用默认 400（原分配回调未接入） | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_552bd0_sequence` + `sub_552bd0_sequence_defaults_to_400` | 默认 400；长度 400 时 seq[399]=399、总和 79800；count=3→[0,1,2]；count=1→长 1；测试名 `sub_552bd0_sequence_defaults_to_400` | partial |
| `sub_553240` | 11-u16 记录键的二分查找：mid=base+(len>>1)；键等返回索引；键更大则 len-=1、base=mid+1；len>>=1；无则 None | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_553240_binary_search` + `sub_553240_binary_search_matches_decompiled_halving` | keys [10,20,30,40,50]、count5：30→2，50→4，10→0，40→3；60→None，5→None，count0→None；测试名 `sub_553240_binary_search_matches_decompiled_halving` | verified |
| `sub_5532E0` | 先直接探测 slot=(key-32)*11；记录键不符再回退 11 步长二分查找 | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_5532e0_lookup` + `sub_5532e0_direct_key_32_or_binary_search` | 常量 32、11、偏移 48；(34-32)*11=22；记录键 32..35 位于 0/11/22/33 → Some(0/11/22/33)；99→None，31→None；测试名 `sub_5532e0_direct_key_32_or_binary_search` | verified |
| `sub_5553A0` | 按 dword 高 24 位有符号相对偏移遍历；低字节属于 {34,36,35,41,42,44,45,46} 则停并返回偏移；偏移 0 或越界→None | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_5553a0_walk` + `sub_5553a0_follows_relative_offsets_to_termination_tags` | 8 个终止 tag 34/36/35/41/42/44/45/46；delta=16（b1=0x10）从 0→16、tag34→Some(16)；负 delta→None；tag1 且 delta0→None；测试名 `sub_5553a0_follows_relative_offsets_to_termination_tags` | verified |
| `sub_555410` | 初始化 count 个 32 字节节点：magic=1179796805（0x46524545），next 指向前一节点；外部分配未接入 | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_555410_init_nodes` + `sub_555410_init_nodes_uses_magic_and_backward_links` | 节点 32 字节、magic 1179796805/0x46524545；count3 时 next=[None,Some(0),Some(1)] 且 3 个节点 magic 全等；测试名 `sub_555410_init_nodes_uses_magic_and_backward_links` | partial |
| `sub_555490` | 从 freelist 头弹出节点，head=node.next，清 node 的 magic/next；空表返回 None（memset 与临界区初始化未接入） | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_555490_alloc` + `sub_555490_alloc_and_555510_release_round_trip` | 3 节点链 head=Some(2)：依次 alloc 2、1、0，随后 None；弹出节点 magic 1179796805→0；测试名 `sub_555490_alloc_and_555510_release_round_trip` | partial |
| `sub_555510` | 把 index 压回 freelist 头：node.next=旧 head、magic=0x46524545、head=Some(index)，返回旧 head（删除临界区未接入） | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_555510_release` + `sub_555490_alloc_and_555510_release_round_trip` | magic 0x46524545；release(2) 返回 None、head=Some(2)；release(1) 返回 Some(2) 且 next=Some(2)；再 alloc 得 1 然后 2；测试名 `sub_555490_alloc_and_555510_release_round_trip` | partial |
| `sub_557950` | a1+76 的 dword 非 0 且 *(a1+80)+164 的 dword 非 0 | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_557950_has_links` + `sub_557950_requires_both_nonzero_links` | 偏移 76、80、164；(1,1)→true，(0,1)/(1,0)/(0,0)→false，(0xFFFFFFFF,0x80000000)→true；测试名 `sub_557950_requires_both_nonzero_links` | verified |
| `sub_559300` | UDP 载荷上限：max_udp==0→1024，否则 min(max_udp-2,1024) | `crates/nfs4-engine/src/retail_align_batch166.rs::sub_559300_udp_payload_limit` + `sub_559300_udp_payload_limit_caps_at_1024` | 常量 1024、2、0x101；0→1024，512→510，1025→1023，1026→1024，1500→1024；测试名 `sub_559300_udp_payload_limit_caps_at_1024` | verified |

## 算法/引擎侧（用 dump 数值对齐）

| 引擎函数 | 对齐对象 | 证据 |
|---|---|---|
| `spawn_car_at_start`（`lib.rs:6908`） | gstate racer0 位置/朝向 | start_s 4908.15 → spawn (-80.764,8.279,65.013) vs dump (-80.789,8.288,64.951) Δ0.068 m |
| rival spawn lanes（`lib.rs` 6740 附近） | gstate racer1..7 lateral | ±2.5 交替，最后一个 +2.75；player −2.5 |
| `Engine::update` 的 race.time/countdown（`lib.rs:1755`） | `FixedTick64` + `sim_tick` | countdown 2.921875=187/64；HudRaceView.sim_tick |
| `state_bridge` `laps` 检查 | `race.total_laps` | engine.laps=2 == 7C4CEC=2 |

## 还没对齐（下一步，按收益排序）

1. `sub_52B400` 的完整状态机（每圈边界、AI 影响、+508/+512 等未命名字段）
2. 初赛 tick 清零路径（首次进赛事）与 3.0s → 512 tick 的 countdown 模型
3. AI 决策函数（racer+1460 agent ptr 链）与输入（DirectInput/键盘状态缓冲）
4. RNG：`rand_`(0x54CFEC) 的 TLS state（flat dump 没有 FS/TEB → 需录制器导出）
5. 音频/音序游标、camera 插值、碰撞响应等

### 阶段 1 新解析、但尚未完成阶段 2 算法移植的输入函数

- `sub_460A90`：把 4B 解码输入写入 racer 的 `+0x44C/+0x44D/+0x460` 与
  `steering_magnitude/brake_amount/throttle_amount` 输出；dump 字段已抽取并断言，
  但引擎的 Rust 输入/驾驶算法尚未逐句对齐。
- `sub_4DF090`：绑定求值器→`0x81AC38` 4B；`sub_4DE9B0`：19→15 活动绑定重排；
  `sub_46DDA0`：手柄 DIJOYSTATE 轮询；`sub_54E580/sub_54E660`：键盘扫描码写清。
- `sub_4FEB60`：`+1100/+1101/+1120` 平滑到 `+1104/+1105/+1124` 与三个 f32 输出，
  需再对照反编译公式与 Rust 实现。以上只有 **dump 数据/布局证据**，在阶段 2
  逐函数之前不写成已证状态，也不改 `function_inventory` 的 status。
- `RacerInfo` 语义布局（`sub_4A4E90` 字节名、`sub_4C3570` 车型/颜色/碰撞体拷贝、
  `sub_4C3A20` driver/profile 槽位）已进入阶段 1 YAML/state/tests；Rust 算法实现与
  逐函数台账留待阶段 2。`CameraPose` 的 `sub_43CBA0` 初始化、`sub_441250` pitch
  偏置、`sub_43BF60` blend gate、`sub_539F80` lens 投影乘数同理。

> 添加规则：先读反编译源码 → 在 `memory_symbols.yaml` 加字段（带 evidence/confidence）→
> `dump_state --check` 对 golden → 写这里一行；只有数值对上才写 verified。


## round 15 追加

- `sub_4D5100` 的 tick 时间格式已接进 HUD 生产路径：`format_time(t)` 现在先
  `round(t*64)` 再 `format_time_ticks()`（百分秒 = `100*(ticks%64)/64` 截断），
  之前是浮点 `{s:05.2}`。新增 `time_format_tests` 2 项（5964→1:33.18、59.984s→0:59.98）。


- round 16：引擎圈时也改成 tick 语义：GO 时 `race.lap_start_tick = sim_clock.ticks()`；
  圈回绕时 `lap_ticks = now_tick - lap_start_tick` 存入 `race.lap_times_ticks: Vec<u32>`，
  `best` 由 `lap_ticks / 64` 计算。对应 sub_52B400 的 `racer+560`（lap_start_tick）
  与 `racer+568`（lap_times u32 数组）。


- round 17：`sub_52B400` 的每 racer 圈数/圈时更新也接到对手：`Rival` 新增
  `lap_start_tick` / `lap_times_ticks`；GO 时把全部 rivals 的 `lap_start_tick`
  设为 GO tick；`update_rivals` 用 `lap_wrapped(prev_s,new_s)` 检测回绕 → 
  `laps += 1`、push `sim_tick−lap_start_tick` 到 `lap_times_ticks`、`laps>=race.laps`
  置 `finished`。之前 rivals 的 `laps` 从不增加（progress 一圈后回绕成 0）。


- round 18：`RaceState.gap_to_leader_ticks: i32` ← `racer+564`。玩家过线时取
  `lap_idx = lap_times_ticks.len()-1`，在所有 rivals 中找 progress
  (`laps*total+s`) 最大者作为 leader，用它的同圈 `lap_times_ticks[lap_idx]`，
  gap = 自己的 lap_ticks − leader 的。对应 sub_52B400 的 `*(v+564) = lap − v23`
  与 sub_4CF010 的 rank1 查找。


- round 23：round 22 的基行序纠错加了回归保护 —— `RetailRaceView::validate()` 现在
  检查右手性 `(up × forward)·right == +1`（orthogonality 检查抓不到 forward/right
  互换），并新增 `validate_catches_swapped_forward_right_names` 测试。


- round 24：`sub_453F10` 的投影再进一步闭环：从 dump 的 `projection.v=-1446.8259`
  反推 `fov_y=2·atan(1080/1446.8259)=73.47985°`，引擎 `Camera::projection(16/9)`
  回读 `x_axis.x·1920=+1446.83`、`y_axis.y·1080=−1446.83`（Vulkan y-down）。
  测试 `projection_scale_matches_the_dumped_hills_frame` 通过。


- round 25：倒计时相机 fov 也按 dump 设：`projection.v=-1446.8259 @2160p` →
  `fov_y=73.47985°`；`spawn_car_at_start` 现在 `camera.fov_y = DUMP_COUNTDOWN_FOV_Y_DEG`
  （之前 default 60°）。**但实测**：把常量改 30° 重编，960p/4K 截图与 73.48° **逐像素
  相同**（MAE 0）→ 当前 render 路径对 camera.fov_y 不敏感（scene.transform_into 用了 vp；
  可疑，下一轮查）。stage3 MAE 仍是 68.051。


- round 26（承接 round 25 的 fov 不敏感）：日志确认 fov 30° / 73.48° 时
  `projection.x=2.099/0.7536`、`vp.x=1.204/0.4323`、`vp.y=-3.732/-1.3397` 确实不同，
  但截图仍逐像素相同；在 `s1_road` 的 static_cam 把 fov 52→30 也一样（MAE 0）。
  查看截图：**引擎当前帧几乎只有 HUD、屏幕空间 sky/backdrop 横条**，真正的 3D 场景
  基本不可见（s1 只剩一条绿色地形带+白横条）→ 说明 stage3 的 MAE 68 不是“场景没调
  参数”，而是引擎自己的场景渲染路径在 memory-verified gfx 下几乎是坏的。
  下一步应优先修“引擎 3D 场景为什么不出现在帧里”，而不是继续调 fov。


- round 81：`sub_4CE720` 的 HUD scale 公式落成 `hud_scales(lw,lh)`（[x=w/640, y=h/480,
  text=h/80, 106=w/(320/3), 30=h/30]）+ `hud_scale_dump_tests`：2880×2160 → 4.5/4.5/27/27/72
  与 pairfinal scalars (`hud.scale_x/y/text_scale/scale_106/scale_30`) 一致。


- round 91：`sub_432230` 的 ambient 按通道缩放 → `scene::ambient_scale_argb(color,r,g,b)`
  （<100 乘 / >100 向 255 插值，整数除 100，与反编译逐句一致）。测试：
  dump ambient 100,100,100 → identity（pairfinal scalar）；50% → 乘半；200% → 全 255。


- round 93：`sub_41C850` 时间限制 → `timing::retail_time_limit_ticks(start_tick, mode)`：
  mode 1 → start+7680（2 分钟）；pairfinal mode 0 → 0 与 dump 的 `race.limit_tick=0`
  （start_tick=512）一致。mode 2（依赖 track length/racers）尚未移植。测试
  `time_limit_dump_tests`。


- round 128：`sub_4C70A0` 的 fog 字段 clamp → `scene::retail_clamp_fog_fields(density, regions)`
  （density 0..100，regions 0..31，来自反编译 `dword_7C85F0`/`dword_7C85F4` 分支）；
  pairfinal dump (30, 4) in-range identity；测试 `fog_clamp_dump_tests`。


- round 129：同一 `sub_4C70A0` 的 fog.horizon clamp 0..1 → `retail_clamp_fog_horizon`；
  `FogColor=[r,g,b]` → `retail_fog_color(r,g,b)` → dump fog.color 0x009696C8=(150,150,200)
  identity 验证；加入 `fog_clamp_dump_tests`。


- round 130：`sub_4C70A0` ambient 0..200 clamp → `scene::retail_clamp_ambient`，dump ambient=100
  identity；加入 `fog_clamp_dump_tests`。light rho 的 x87 clamp（0..flt_5994C3，常数未读）
  暂时 unported。


- round 131：从 dump 读 `flt_5994C3` = **0.5** → `scene::retail_clamp_light_rho` 0..0.5；
  pairfinal light.rho 0.15 → identity；加入测试。`sub_4C70A0` 的 clamp 部分至此完整。


- round 138：`sub_4C9C30`（读 light.theta/rho，用 sub_546CB0/547270 的 sin/cos+矩阵算太阳方向，
  写 unk_5BA2FC..304）→ dump `light.sun_x/y/z` = (-0.58315, 0.809017, 0.073669)
  已进 memory_symbols（44 scalars）。**engine scene_lighting.sun 的 θ/ρ 公式与 dump 不符**，
  待替换（公式未逆完）。
