# DUMP UNKNOWN GAPS — 阶段 1 未命名字节与待 watchpoint 清单

> **Round678 计数（s1-gap678）：全 layout fields 698、covered 3508、unknown 0、gaps 0**（Racer 552 fields / covered 2772 / unknown 0 / gaps 0；CameraPose 68/400/0/0；RacerInfo 25/112/0/0；AgentBlock 19/104/0/0；FogRegion/VRoad 100%）。9 个 Racer gap 全部清零，实例级 unknown 0 B。

> **Round 678（2026-12-25，base bef1ee35）**：**静态闭合剩余 9 个 Racer gap：18 fields / 54 B**（6 inferred + 12 verified），无新采集、无 cargo、未改 nfs4-align、未写 E:\NFS4。
> - `0x7 road_recovery_gate_flag`(u8, inferred)：sub_4F3E40:17 / sub_4F64E0:30,296 在 byte==0 时进入 road-recovery / sub_4F5FD0 分支；无静态写 1；48/48=0。
> - `0x2B4 lap_marker_counter`(u32, inferred)、`0x2B8 lap_max_speed_excess_accumulator`(i32, inferred)：sub_402210:30 `++a1[173]` 命中 dword_7C4CA8 即 state=7、写 finish_time_ticks；:39 每圈累加 (int)agent.max_speed_excess_mps；Round644 oracle marker=1→0x2B4=1、speed 12.7→0x2B8=12。
> - `0x2C0/0x2C4/0x2C8 reserved_zero_word_*`(u32, verified)：全 exe 的 '+0x2C0/C4/C8]' 命中都只属于 1288 B chopper 对象数组 dword_681DD4[i]=0x6818CC+1288*i（sub_4070A0/sub_461BA0/sub_462030），不是 Racer；无 racer 访问；48/48=0。
> - `0x2CC throttle_cut_state_word`(u32, inferred)：sub_4FEB60:300 ==2 时把 throttle_input 0x450 清 0；全部静态写都是 0（4448D0/4FF580/40FF70/501860，后者 edi=handling_inhibit_timer 在分支上为 0）；全 exe 没有写 2；48/48=0。
> - `0x44F reverse_gear_flag`(u8, inferred)：sub_4FE800 在 requested_gear==current_gear 且低速/无油门时写 1（:58），否则清 0；它为 1 且 current_gear==0 时 :60-68 交换 throttle_request/brake_request；4448D0:169、4FF580:6 复位；48/48=0。
> - `0x4F0/0x4F8/0x4FC/0x508 unused_reset_word_*`(u32, verified)、`0x504 unused_reset_byte`(u8) + `0x505..0x507 unused_reset_pad_byte_*`(u8)：只有 sub_4448D0 的复位写 0（无 reader）；505-507 无任何 operand。
> - `0x5E0 lane_speed_random_addend`(f32, inferred)：sub_418740:23 写 flt_5ACE90[LCG index 0..3]（pairfinal 表 [-0.6,-0.2,0.3,1.2]）并 :24 加到 lane_speed_base 0x808；sub_403430:107 先置 1.0f、:109-113 再加到 0x808。
> - `0x5F0 reserved_zero_word_0x5f0`(u32, verified)：三条 '+0x5F0]' 命中在 sub_405A00 的另一个对象 v16=*(a1+668) 上；字面 0x5f0 只是 0x556634 的循环哨兵；无 racer 访问。
> - 计数：Racer 534→**552** fields / covered 2718→**2772**/2772（100%）/ unknown 54→**0** / gaps 9→**0**；全 layout 680→**698** fields、covered 3454→**3508**、unknown 54→**0**、gaps 9→**0**。
> - golden 每文件 +18 Racer key ×8（值全 0 / 0.0；读自 raw dump）；tests：新增 `test_racer_round678_fields.py`（3 tests），17 个旧 racer 累计测试改为 552/2772/0/0 与 698/3508/0/0。


> **Round677 合并计数（s1-gap677 + s1-collisionparse）：全 layout fields 680、covered 3454、unknown 54、gaps 9**（Racer 534 fields / covered 2718 / unknown 54 / gaps 9；CameraPose 68/400/0/0；RacerInfo 25/112/0/0；AgentBlock 19/104/0/0；FogRegion/VRoad 100%）。

> **Round 677 合并（2026-12-25）**：main `588743ce`（s1-collisionparse：`0x1A7` pad、`0x1FC lap_count`、`0x200 lap_wrap_balance`、`0x204 road_surface_grip`、`0x228` reserved；单独计数 658/3374/134/18）与 `389561ea`（s1-gap677：Racer `0x28..0x34`、`0x6BC..0x6E4` 12 个 AI driver state 字段、CameraPose 3、RacerInfo 2、AgentBlock 2；单独计数 675/3437/71/12）并集。合并后 fields **680**、covered **3454**、unknown **54**、gaps **9**；Racer 534 / 2718 of 2772 (98.05%) / 54 / 9；max gap 16；实例级 unknown 8×54=**432** B。剩余 9 Racer gap：`0x7..0x8(1)、0x2B4..0x2BC(8)、0x2C0..0x2D0(16)、0x44F..0x450(1)、0x4F0..0x4F4(4)、0x4F8..0x500(8)、0x504..0x50C(8)、0x5E0..0x5E4(4)、0x5F0..0x5F4(4)`。golden 每文件 +20 Racer key×8（5+15）、+3 camera、+2 agent×8、+2 racer_info×8；AgentBlock 0x1C 改名 `join_count_mode0`→`join_count_mode1`，并新增 `join_count_mode3`(0x24) / `unused_reset_word_0x60`(0x60)。`test_racer_round677_fields.py` 保留 collision 的 5-field 测试，s1-gap677 的 3 个测试放在 `test_racer_round677_gap_fields.py`；17 个测试文件按合并并集更新。


> **Round677 计数（s1-collisionparse）：全 layout fields 658、covered 3374、unknown 134、gaps 18**（Racer 519 fields / covered 2666 / unknown 106 / gaps 11；其它 layout 不变）。

> **Round 677（2026-12-25，s1-collisionparse）**：用 Round676 collision probe + 既有反编译闭合 Racer 3 个 gap
> （5 fields / 17 B）：`0x1A7 airborne_flag_reserved_0x1A7`（对齐 padding，verified）；
> `0x1FC lap_count`、`0x200 lap_wrap_balance`、`0x204 road_surface_grip`（inferred）；
> `0x228 prev_road_node_reserved_0x228`（reserved word，verified）。同时给
> `collision_event_code` 0x1C8 补全 0x40000|surface_class / 0x50005 家族（含 0x40004 ×386、0x50005 ×14 probe 证据），
> `collision_strength`/`collision_other_racer_ptr` 同步补 probe 证据。计数：Racer fields 514→**519**，
> covered 2649→**2666**/2772（96.18%），unknown 123→**106**，gaps 14→**11**；全 layout fields 653→**658**、
> covered 3357→**3374**、unknown 151→**134**、gaps 21→**18**。golden 每文件 +5 key×8 racer；
> 证据 `build/recon/round677/`。详见文末 Round677 小节。


> **Round677 计数（s1-gap677）：全 layout fields 675、covered 3437、unknown 71、gaps 12**（Racer 529 fields / covered 2701 / unknown 71 / gaps 12；CameraPose 68/400/0/0；RacerInfo 25/112/0/0；AgentBlock 19/104/0/0）。

> **Round 677 更新（2026-12-25，base 8cf57eff）**：静态闭合 22 fields / 80 B，全部来自既有 Hex-Rays +
> 全 exe 反汇编，没有新采集；之后只剩 Racer 的 12 个 gap / 71 B。
> - **Racer 0x28..0x34（12 B，3 fields）**：`surface_grip_factor` 0x28 f32（sub_4F4A20:26 存 a10；
>   sub_4448D0 传 0.87f=1063172178，sub_431550:35-55 按 source u16@+0x46 选 0.87/0.67/0.75/0.8）；
>   `velocity_damping_factor` 0x2C f32（sub_4F4A20:31 写 0.98f=1065017672，sub_431550:76 ×0.8；
>   sub_4F39C0:27-33,40-41,53-59 用它缩放速度 0x14 和角速度 0x58）；`surface_type_index` 0x30 i32
>   （a9；switch 映射 0→0、1→2、2→1、3→3，与 0x28 配对）。40/40：0.87 / 0.98 / 0。
> - **Racer 0x6BC..0x6E4（40 B，12 fields）**：`ai_driver_state` 0x6BC、`ai_driver_prev_state` 0x6C0、
>   `ai_driver_flags_0x6c4`/`0x6c5`（u8）、`ai_driver_state_reserved_0x6c6`（u16，无任何 operand）、
>   `ai_slot_index` 0x6C8、`ai_driver_state_reserved_0x6cc`、`ai_action_index` 0x6D0、
>   `ai_action_cooldown_tick` 0x6D4、`ai_driver_state_reserved_0x6d8`、`ai_radio_message_cooldown_tick`
>   0x6DC、`ai_state11_deadline_tick` 0x6E0。三个 reserved word 全 exe operand scan 0 命中；40/40=0。
> - **CameraPose（12 B，3 fields）**：`reserved_zero_u32_0x10`、`reserved_zero_u32_0xdc`（构造/无 reader）、
>   `kind10_tuning_0x160`（f32；仅 kind10 写 0.136f=1040925590，无 reader）。剩余 CameraPose gap 0。
> - **RacerInfo（8 B，2 fields）**：`driver_profile_flag_0x24`（模板 dword7 / sub_4C61F0()&1；
>   唯一 reader sub_4D1C80:185 做 bool gate）、`driver_profile_word_0x30`（模板 dword10；无 reader）。
> - **AgentBlock（8 B，2 fields）**：`join_count_mode3` 0x24（sub_401940 `++v13[a1+6]`，a1=3；
>   407BA0 也 ++v2[9]；401530 读、402970 加 100 分）、`unused_reset_word_0x60`（407BA0 唯一引用写 0）。
>   同时更正 `0x1C` 的旧名 `join_count_mode0` → `join_count_mode1`（a1=1 slot）。
> - 计数：Racer fields 514→**529**，covered 2649→**2701**/2772（97.44%），unknown 123→**71**，gaps 14→**12**；
>   全 layout fields 653→**675**、covered 3357→**3437**、unknown 151→**71**、gaps 21→**12**；
>   实例级 unknown 1124→**568** B（8×71；其它 layout unknown 全 0）。
> - 剩余 Racer gap 12 个：`0x7..0x8(1)、0x1A7..0x1A8(1)、0x1FC..0x208(12)、0x228..0x22C(4)、0x2B4..0x2BC(8)、
>   0x2C0..0x2D0(16)、0x44F..0x450(1)、0x4F0..0x4F4(4)、0x4F8..0x500(8)、0x504..0x50C(8)、0x5E0..0x5E4(4)、
>   0x5F0..0x5F4(4)`；max gap 40→**16**。


> **Round676 计数（s1-gap676）：全 layout fields 653、covered 3357、unknown 151、gaps 21**（Racer 514 fields / covered 2649 / unknown 123 / gaps 14；其它 layout 不变）。

> **Round 676 更新（2026-12-25）**：静态闭合 Racer 6 个 gap（12 fields / 36 B），全部来自既有 Hex-Rays +
> 全 exe 反汇编，没有新采集：
> - **0x0..0x8**：`racer_index` 0x0（u32，verified：sub_4F4A20:23 `*(u32*)a1=a2`，调用方 edx=racer 槽 i；
>   sub_401300:26 把 `*(u32*)racer` 传入 sub_5191E0 的时隙；(index+tick/2)%4）；`racer_active_flag` 0x4、
>   `flat_road_contact_flag` 0x5、`dynamics_enabled_flag` 0x6（inferred）；0x7 仍是 1 B 未命名。
> - **0xE0**：`weather_type`（u32，inferred；sub_4F4310:12←sub_5425F0→dword_8B1BCC=dword_8B1BA8%3，
>   sub_4C70A0 读 `[Weather] Type` 并 clamp 0..2；sub_502600 / sub_44C430:169 / sub_500F20:21 消费）。
> - **0x1A6**：`airborne_flag`（u8，inferred；sub_4F64E0:274/278 按 road_clearance≥1058642330 & 0x1A4==0 置 1，
>   sub_44DC60:24 读；0x1A7 仍 1 B 未命名）。
> - **0x1CC..0x1D4**：`reset_lockout_timer` 0x1CC、`reset_lockout_duration` 0x1D0（u32，inferred；
>   sub_448680:28-29 / sub_448E60:27-28 / sub_448FC0:50-51 / sub_417100:27-28 / sub_417260:105-106 成对写
>   64 / 256 / dword_676128 与同值；sub_45E2B0:9-10 递减、sub_449B30:35 与 sub_44A510:71 非零时阻断碰撞、
>   sub_50ED00:79 用 1−remaining/total 计算 fade）。
> - **0x1F0**：`camera_slot_index`（u32，inferred；sub_43A990:67-68 写 v14 相机槽，sub_444420:52 写
>   dword_661A70 序号）。
> - **0x20C..0x214**：`ai_heading_error_q10` 0x20C、`ai_throttle_brake_command` 0x210（i32，inferred；
>   sub_4FD580:39,70-74,111-127 的 7/8 平滑航向误差和 throttle_request+256−brake_request 命令；
>   40/40 下 0x210=256，0x20C=0）。
> - **0x5DC..0x5E4**：`ai_reposition_retry_timer` 0x5DC（u32，inferred；sub_40CBD0:12 写随机倒计时，
>   sub_4185C0:8-11 到点递减并判 sub_41D850；链 sub_41BC40:16→sub_40CCC0→sub_4185C0）；0x5E0..0x5E4
>   仍 4 B 未命名。
> - 计数：Racer fields 502→**514**，covered 2613→**2649**/2772（95.56%），unknown 159→**123**，gaps 18→**14**；
>   全 layout fields 641→**653**、covered 3321→**3357**、unknown 187→**151**、gaps 25→**21**；
>   实例级 unknown 1412→**1124** B。golden 每文件 +12 key×8 racer。
> - 剩余 Racer gap 14 个：`0x7..0x8(1)、0x28..0x34(12)、0x1A7..0x1A8(1)、0x1FC..0x208(12)、0x228..0x22C(4)、
>   0x2B4..0x2BC(8)、0x2C0..0x2D0(16)、0x44F..0x450(1)、0x4F0..0x4F4(4)、0x4F8..0x500(8)、0x504..0x50C(8)、
>   0x5E0..0x5E4(4)、0x5F0..0x5F4(4)、0x6BC..0x6E4(40)`；max gap 仍 40 B。
>   新线索（未落盘）：`0x28..0x30` 是 sub_4F4A20 的 a10/a9 参数（0.87 / 0.98 / 0）与 race 复位 0.87；
>   `0x6BC..0x6E4` 是 404CC0/4047A0/40BDF0 的 AI 状态机字段（状态 0..11、previous state、flags、deadline）；
>   0x2B4 是 sub_4A5220 排序模式 5 的比较键。


> **Round675 合并计数（s1-gap675 + s1-mine674）：全 layout fields 641、covered 3321、unknown 187、gaps 25**（Racer 502 fields / covered 2613 / unknown 159 / gaps 18；其它 layout 不变）。

> **Round 675（2026-12-25，s1-mine674；base 6cc2d138）**：用 Round674 active-race 12 时点快照
> （`build/recon/round674/s1_capture/`）+ 既有 Hex-Rays 反编译静态闭合 Racer 16 个字段 / 78 B：
> `0x0F0 last_progress_road_node`、`0x0F4 race_progress`；`0x1A4 vehicle_reset_flag`(u16)、
> `0x1A8 collision_other_racer_ptr`、`0x1AC collision_strength`、`0x1B0 collision_impulse_vec3`、
> `0x1BC collision_point`、`0x1C8 collision_event_code`；`0x5D0 glow_b_mode_change_tick`、
> `0x5D4 glow_b_mode_reserved_0_3`(verified)、`0x5D8 gear_ratio_hold_timer`、
> `0x5E4 ai_special_state_activation_count`、`0x5E8 tire_slip_deadline_tick`、`0x5EC ai_nearby_racer_road_node`；
> `0x6B4 progress_watch_tick`、`0x6B8 progress_watch_node`。
> - 计数（合并 gap675 后）：Racer fields 486→**502**，covered 2535→**2613**/2772（94.26%），
>   unknown 237→**159**，gaps 17→**18**（0xF0..0xF8 消失；0x1A4..0x1D4 → 0x1A6..0x1A8 + 0x1CC..0x1D4；
>   0x5D0..0x5F4 → 0x5DC..0x5E4 + 0x5F0..0x5F4；0x6B4..0x6E4 → 0x6BC..0x6E4 40 B，max gap 48→40 B）；
>   全 layout fields 625→**641**、covered 3243→**3321**、unknown 265→**187**、gaps 24→**25**；
>   实例级 unknown 2036→**1412** B。golden 每文件 +16 key×8 racer；证据 `build/recon/round675/`。
>   详见文末 Round675b 小节。

> **Round 675 更新（2026-12-25）**：静态闭合 Racer 3 个 gap（14 fields / 27 B）：
> - **0x89..0x8C（3 B）**：3×u8 `orientation_renorm_align_pad_0/1/2`（verified，PADDING
>   static proof：位于 u8 0x88 与 f32 0x8C 之间；全 exe 无 racer 操作数，40/40 为 0）。
> - **0x454..0x460（12 B）**：`downshift_flag` 0x454、`input_bit4_flag` 0x455、
>   `input_bit5_flag` 0x456、`gear_shift_align_pad` 0x457、`gear_shift_delay_timer` 0x458、
>   `input_action6_flag` 0x45A、`input_action1_flag` 0x45B、`shift_progress` 0x45C。
>   证据：sub_460A90:16-19 输入映射、sub_4FE130/sub_4FEB60 换挡方向与 timer、
>   sub_4FFA20/sub_500F20 换挡进度 0..384（sub_500EB0 曲线）、sub_40B920/sub_40B800 读 flag。
> - **0x5B8..0x5C4（12 B）**：`ai_update_timeslice_state` 0x5B8、
>   `ai_reposition_target_state` 0x5BC（inferred 0/1/2 状态机），
>   `ai_slot_state_reserved_word` 0x5C0（verified，无 racer 操作数，40/40 为 0）。
>   证据：sub_401300:6-26 + sub_5191E0 的 8-tick 时隙、sub_41BC40:11-41 + 40CB50/40CCC0/40CC60。
> - 计数：Racer fields 472→**486**，covered 2508→**2535**/2772（91.45%），unknown
>   264→**237**，gaps 20→**17**（余最大 gap 0x6B4..0x6E4 48 B）；全 layout fields 611→**625**、
>   covered 3216→**3243**、unknown 292→**265**、gaps 27→**24**；实例级 unknown 2252→**2036** B。
>   golden 每文件 +14 key×8 racer；证据 `build/recon/round675/`。

> **Round674 合并计数（s1-gap674 + s1-localacc）：全 layout fields 611、covered 3216、unknown 292、gaps 27**（Racer 472 fields / covered 2508 / unknown 264 / gaps 20；其它 layout 不变）。

> **Round 674 更新（2026-12-25，s1-localacc）**：Racer gap **0x428..0x434（12 B）** 闭合为 3 个
> `inferred` 字段 `local_acceleration_right` 0x428、`local_acceleration_up` 0x42C、
> `local_acceleration_forward` 0x430（handling-frame local acceleration）。`sub_40E0A0:22-29`
> 用 basis 列 0x34/0x40/0x4C 旋转到 world acceleration 0x2D0（+720），加力项后积分 0x14
> 速度；`sub_501860:102-104,:255-256,:261-269` 清零/写回/旋转。Round674 active-race 快照
> 32/96 非零（tick544 racer1=(-0.240448,0,7.351056)），R*local 对 0x2D0 max 残差 0.763768；
> pairfinal racer1..7 非零（forward 7.33..9.68），gstatecheck2 全 0。
> - 计数：Racer fields 469→**472**，covered 2496→**2508**/2772（90.48%），unknown
>   276→**264**，gaps 21→**20**（0x428..0x434 消失；余最大 gap 0x6B4..0x6E4 48 B）；
>   全 layout fields 608→**611**、covered 3204→**3216**、unknown 304→**292**、gaps 28→**27**；
>   实例级 unknown 2348→**2252** B。golden 每文件 +3 key×8 racer；证据 `build/recon/round674/`。

> **Round 674 更新（2026-12-25）**：Racer 最大剩余 gap **0x67C..0x6B0（52 B）** 闭合为 13 个
> 字段：`ai_reposition_target_racer_ptr` 0x67C、`ai_pending_command_queue_head` 0x680、
> `ai_alt_driving_state` 0x684、`ai_driving_state` 0x688、`ai_driving_state_return` 0x68C、
> `ai_chase_timer` 0x690、`ai_chase_counter` 0x694、`ai_pack_proximity_level` 0x698、
> `ai_awareness_flags` 0x69C、`ai_engagement_deadline_tick` 0x6A0（inferred），以及
> 0x6A4..0x6B0 的 3×u8x4 `ai_state_reserved_tail_0_3/4_7/8_11`（verified，全 exe 操作数扫描
> 无引用、40/40 全 0）。另把三个 glow 描述符的只写 0 槽 `glow_b_zero_word_0` 0x668、
> `glow_b_zero_word_1` 0x674、`glow_a_zero_word_0` 0x76C（inferred，仅 sub_44E620:106-107、
> sub_44E380:35 写入 0）闭合。40/40 racer：仅 0x688 = 1，其余新槽 0。
> - 计数：Racer fields 453→**469**，covered 2432→**2496**/2772（90.04%），unknown
>   340→**276**，gaps 25→**21**（0x67C..0x6B0、0x668..0x66C、0x674..0x678、0x76C..0x770
>   消失；余最大 gap 0x6B4..0x6E4 48 B）；全 layout fields 592→**608**、covered
>   3140→**3204**、unknown 368→**304**、gaps 32→**28**；实例级 unknown 2860→**2348** B。
>   golden 每文件 +16 key×8 racer；证据 `build/recon/round674/`。

> **Round673 合并计数（s1-gap673）：全 layout fields 592、covered 3140、unknown 368、gaps 32**（Racer 453 fields / covered 2432 / unknown 340 / gaps 25；其它 layout 不变）。

> **Round 673 更新（2026-12-25）**：Racer 最大剩余 gap **0x23C..0x2A4（104 B）** 闭合为 20 个
> `inferred` 字段：`lap_times[1..7]`（0x23C..0x258；`sub_52B400:18,97` 的 8 项圈时数组）、
> `accel_timer_start_tick` 0x258、4 个速度阈值计时 0x25C..0x268（float 位型 26.79/27.738/
> 44.64/44.38）、4 个距离阈值计时 0x26C..0x278（0x2A0 ≥ 402.3/400/1609.3/1000，
> `sub_52B100:21-42`）、每圈速度记录 `lap_speed_record_0_3/4_7`（f32[8]@0x27C，
> `sub_52B400:64-70` + `sub_52B7C0:52-62`）、`best_lap_speed_record` 0x29C 与
> `trip_distance` 0x2A0（`sub_546F20/sub_547600` 局部速度×0.03125 积分）。
> - 计数：Racer fields 433→**453**，covered 2328→**2432**/2772（87.73%），unknown
>   444→**340**，gaps 26→**25**（0x23C..0x2A4 消失；余最大 gap 0x67C..0x6B0 52 B）；
>   全 layout fields 572→**592**、covered 3036→**3140**、unknown 472→**368**、
>   gaps 33→**32**；实例级 unknown 3692→**2860** B。golden 每文件 +20 key×8 racer；
>   证据 `build/recon/round673/`。

> **Round672 合并计数（s1-gap672）：全 layout fields 572、covered 3036、unknown 472、gaps 33**（Racer 433 fields / covered 2328 / unknown 444 / gaps 26；其它 layout 不变）。

> **Round 672 更新（2026-12-25）**：Racer 最大 gap **0x774..0x7F8（132 B）**闭合为 12 个
> `inferred` 字段：`sub_5241C0` 从按 grid_slot 索引的 128-byte AI profile 记录
> （0x87E3BC 起）拷入的快照（position/orientation/velocity/angular_velocity/flags/
> speed_target 以及应用 tick / age / opaque aux block），`0x774` 是 `sub_4013B0`
> 写入的 20B AI action 记录指针。`0x77C` 与 `0x7D0..0x7F3` 全 exe 操作数扫描无直接
> reader；40/40 racer 全 0。
> - 计数：Racer fields 421→**433**，covered 2196→**2328**/2772（83.98%），unknown
>   576→**444**，gaps 27→**26**（0x774..0x7F8 消失；余最大 gap 0x23C..0x2A4 104 B）；
>   全 layout fields 560→**572**、covered 2904→**3036**、unknown 604→**472**、
>   gaps 34→**33**；实例级 unknown 4748→**3692** B。golden 每文件 +12 key×8 racer；
>   证据 `build/recon/round672/`。

> **Round671 合并计数（s1-gap671）：全 layout fields 560、covered 2904、unknown 604、gaps 34**（Racer 421 fields / covered 2196 / unknown 576 / gaps 27；其它 layout 不变）。

> **Round 671 更新（2026-12-25）**：Racer 尾部 gap **0xA98..0xAC4（44 B）**闭合为 4 个
> **reserved（非语义）**字段：`part_effect_state_reserved_0_31`（u8x32）+
> `part_effect_state_reserved_32_35` / `_36_39` / `_40_43`（3×u8x4），均 verified。
> 证据：racer+0xA74..0xAC4 是 80-byte effect-state snapshot block；`sub_444880` 以 0x50
> 整块清零，`sub_445B3E`/`sub_45122A`/`sub_4531D3`/`sub_512EB6` 以 0x50 整块拷贝/序列化；
> 全 exe 反汇编（651631 条）无任何 0xA98..0xAC3 偏移操作数，40/40 racer 全 0。它是 block
> 的 opaque 保留尾（不是语义字段）。
> - 计数：Racer fields 417→**421**，covered 2152→**2196**/2772（79.22%），unknown
>   620→**576**，gaps 28→**27**（0xA98..0xAC4 消失；余最大 gap 0x774..0x7F8 132 B）；
>   全 layout fields 556→**560**、covered 2860→**2904**、unknown 648→**604**、
>   gaps 35→**34**；实例级 unknown 5100→**4748** B（8×576+12+8×8+8×8）。golden 每文件
>   +4 key×8 racer；证据 `build/recon/round671/`。

> **Round670 合并计数（s1-gap670）：全 layout fields 556、covered 2860、unknown 648、gaps 35**（Racer 417 fields / covered 2152 / unknown 620 / gaps 28；其它 layout 不变）。

> **Round 670 更新（2026-12-25）**：静态闭合 Racer **13 字段 / 45 B**（10 inferred + 3 verified；
> 5 个 full dump × 8 racer = 40）：
> - 0x5A8 `racer_state_flags`（u32 位标志，0x5A9 bit 0x200=反向）、0x5AC `racer_event_flags`
>   （u32 事件位图，sub_409600 的 dword_5CBC5C[event] 表）；0x2A8 `respawn_counter`
>   （sub_448E60 自增）；0x6E8 `ai_group_candidate_racer_ptr`（sub_40BBD0/sub_40C2B0）；
>   0x7FC `ai_target_node_offset`（i16，sub_5241C0/sub_417260）。
> - 0xA84..0xA98 五个 u8x4 `mirror_part_effect_flag_*`（:OLM/:ORM 镜部件一次性 latch，
>   sub_44A510/sub_50E3xx/sub_4D1E04；0xA84+i，i<model+0x11C=18/20）；0xA98..0xAC4 仍未知。
> - 3 个 verified 对齐 padding：0x7FE u16、0x82C u8x4、0xA07 u8（反汇编无操作数、全 0）。
> - 计数：Racer fields 404→**417**，covered 2107→**2152**/2772（77.63%），unknown
>   665→**620**，gaps 34→**28**（0x2A8/0x5A8/0x6E8/0x7FC/0x82C/0xA07 六个 gap 消失；
>   0xA84..0xAC4→0xA98..0xAC4）；全 layout fields 543→**556**、covered 2815→**2860**、
>   unknown 693→**648**、gaps 41→**35**；实例级 unknown 5460→**5100** B。golden 每文件
>   +13 key×8 racer；证据 `build/recon/round670/`。

> **Round669 合并计数（s1-gap669）：全 layout fields 543、covered 2815、unknown 693、gaps 41**（Racer 404 fields / covered 2107 / unknown 665 / gaps 34；其它 layout 不变）。

> **Round 669 更新（2026-12-25）**：静态闭合 Racer 尾部与 AI 状态 **17 字段 / 116 B**
> （全部 `inferred`；5 个 full dump × 8 racer = 40）：
> - 0xA2C..0xA5C `wheel_extent_0..3`（4×f32x3，FCE 轮部件 (max-min)*0.5；sub_508D70→
>   sub_4ECAC0 写，sub_4497D0:47 读）；0xAC4 `spinout_smoke_offset`（f32x3，
>   sub_5084D0→sub_44D7E0）；0xAD0 `part_visibility_mode`（sub_508D70→sub_50DD60）。
> - 0xA6C/0xA70 `glow_a_source_color[_secondary]`（sub_508590，sub_44E380:33-34 拷入
>   glow_a_color/color_secondary）；0xA74..0xA84 `part_effect_flag_{0_3,4_7,8_11,12_15}`
>   （u8x4×4，每 FCE 高 LOD 部件一次性特效 latch，sub_44A510 等）。
> - 0x80C `ai_target_delta`（f32x3，sub_40DFA0→sub_41B8B0）；0x830 `ai_special_state_
>   deadline_tick` / 0x834 `ai_special_state_active` / 0x838 `ai_stuck_counter`
>   （sub_40CF60 / sub_41B8B0）；0x5B0 `ai_leader_racer_ptr`（sub_401940）。
> - 计数：Racer fields 387→**404**，covered 1991→**2107**/2772（76.01%），unknown
>   781→**665**，gaps 36→**34**（0x80C..0x818、0xA2C..0xA5C 消失；0xA6C..0xAD4→
>   0xA84..0xAC4；0x5A8..0x5B4→0x5A8..0x5B0；0x82C..0x83C→0x82C..0x830）；全 layout
>   fields 526→**543**、covered 2699→**2815**、unknown 809→**693**、gaps 43→**41**；
>   实例级 unknown 6388→**5460** B。golden 每文件 +17 key×8 racer（bitwise 对照
>   pairfinal/gstatecheck2）；证据 `build/recon/round669/`。

> **Round668 合并计数（s1-gap668）：全 layout fields 526、covered 2699、unknown 809、gaps 43**（Racer 387 fields / covered 1991 / unknown 781 / gaps 36；其它 layout 不变）。

> **Round 668 更新（2026-12-25）**：静态闭合 Racer `0x900..0x9BC` 的 **34 字段 / 188 B**
> （全部 `inferred`；5 个 full dump × 8 racer = 40 个 racer；旧最大 gap 消失）：
> - 可见性/LOD：0x904 `detail_lod_state`（i32，sub_50F5F0→50FC70:18，-1/0..3）、0x908
>   `visibility_score`（f32，8 个包围盒角投影的深度和，sub_50F5F0:224-232）、0x90C
>   `near_camera_road_block`（u32，sub_43AC40 查相机道路 block 与其邻接表）、0x910
>   `roof_zone_active`（u32，sub_439AB0/sub_4399D0）、0x914/0x918
>   `detail_frame_counter/tick`（sub_50ED00:85-88 的隔帧节流）。
> - 碰撞/侧滑视觉状态：0x91C/0x920 `shake_impulse_a/duration_a`、0x924/0x928
>   `shake_impulse_b/duration_b`（sub_4494B0 写入、sub_4495E0 倒置 blink、sub_44BD80
>   用 sin(dur/12)·dur/12 注入 0x974/0x978 并逐帧递减）；0x92C `spinout_counter`
>   （sub_44C430:187-198 起始 / sub_44D7E0 自增并喷烟 / sub_427710:24 依赖）。
> - 伙伴车辆渲染：0x930/0x934 `partner_render_flag_0/1`、0x938 `partner_render_phase`、
>   0x93C `partner_render_basis`（f32x9 = 单位阵，sub_401DC0 从 0x5C3A3C qmemcpy）、
>   0x960 `partner_render_anchor`（sub_401CD0）——sub_402000→sub_401DC0 的配对初始化，
>   sub_50CC00 用 partner 的 cop_model_ptr 0xA1C + 该 basis/anchor 调 sub_4F13E0。
> - 车辆姿态/抖动：0x96C `body_pose_angle` 与 0x970 `body_pose_target`（sub_44C430:112-170
>   跟随；4FF6B0:79、501860:126-131 给目标；50DD60 把 0x96C 当 ':OS' 的 X 旋转）；
>   0x974/0x978 `shake_angle_a/b`、0x97C/0x980 `shake_rate_a/b`、0x984
>   `shake_amplitude`（sub_4493F0 / sub_44BD80 / 441250 camera matrix / 4C08B0 / 50BFA0）。
> - 车轮接触/相位：0x988 `slip_angle`（atan2+wheelspin*24 后 ±0.01 追踪、clamp ±0.2，
>   50DD60 当 ':OH' 的 X 旋转）；0x98C `wheel_contact_color_argb`（sub_50DC00 四轮接触
>   样本均值，alpha=FF）；0x990 `model_roll_phase`（sub_44C430:99-109 积分 forward
>   speed，sub_4D1C80 渲染器使用）；0x994/0x998 `wheel_phase_a/b`（sub_50BDD0 /
>   sub_50BBB0 的两组车轮相位，40/40 位型相等）；0x99C/0x9A0 `shake_offset_a/b`
>   （sub_50BB40，5 dumps 全为 -0.0 位型 0x80000000）；0x9A4 `wheel_contact_height`
>   （f32x4，sub_449960:52，路面接触点 y 减轮心 y）；0x9B4 `fx_phase`（11-bit &0x7FF）
>   与 0x9B8 `fx_phase_tick`（sub_50A3B0:186-243）。
> - 数值：40/40 `near_camera_road_block`=1；`detail_lod_state` 12 个 -1 / 28 个 0 且
>   `visibility_score==0` iff state==-1（0..117.2，28 个非零）；`slip_angle` 31/40 非零
>   （-0.06..0.05）；40 个 `wheel_contact_color_argb` alpha 全 0xFF；40/40
>   `wheel_phase_a==wheel_phase_b`（0..0.932）；`wheel_contact_height` 4×40 在
>   [-0.094,0.007]；`fx_phase` 40..2027、`fx_phase_tick` 299..674；
>   0x900、0x910..0x984 的 21 个字段 40/40 全 0。
> - 两份 golden 的 8 个 racer 各按字母序插入 34 个新键（272 值/文件），值取自各自对应的
>   dump（pairfinal←pairfinal、gstate_frame1435←gstatecheck2，34×8 逐字段 bitwise 相等）；
>   删去新键后与 HEAD 逐值相等。证据 `build/recon/round668/s1_gap668_evidence.json`、
>   `s1_gap668_quant.json`、`s1_gap668_REPORT.md`。
> - 计数：Racer fields 353→387、covered 1803→**1991**/2772（65.04%→**71.83%**）、
>   unknown 969→**781**、gaps 37→**36**；全 layout fields 492→**526**、covered
>   2511→**2699**、unknown 997→**809**、gaps 44→**43**；实例级 unknown 7892→**6388** B
>   （8×781+12+8×8+8×8）。


> **Round667 合并计数（s1-gap667）：全 layout fields 492、covered 2511、unknown 997、gaps 44**（Racer 353 fields / covered 1803 / unknown 969 / gaps 37；其它 layout 不变）。

> **Round 667 更新（2026-12-25）**：静态闭合 `Racer:0x9BC..0xA18` 的 **12 字段 / 39 B**
> （全部 `inferred`；5 dumps × 8 racer = 40 个 racer 的这 39 B 全 0，无 active 样本）：
> - **wheel_slip_0..3** @0x9BC..0x9CC（4×f32）：`sub_44BB90` 反汇编 0x44bcc5 调
>   `sub_44B9F0` → 0x44bcd3 `fstp DWORD PTR [eax+0x9BC]`；`sub_44B500:33` 把它与
>   surface 表 `flt_5BFE00[216*track+9*surface]` 行阈值比较并在 :47-93 rescale/clamp；
>   `sub_44B820:14` 判 `(bits&0x7FFFFFFF)!=0`；`sub_44B0F0:16-58` 用前后轮对的和作
>   skid 音量（`flt_593221`=0.5、`flt_593225`=10.0）；`sub_44BB90:40` 在 airborne 或
>   `local_road_normal.y<0.9` 时清 0。
> - **wheel_surface_variant** @0xA00（u8x4）：`sub_44AEA0:18-21/42-43` 与
>   `sub_44B500:100-106` 从 36 B surface 行 `byte_5BFE1C`（= dword[7] 低字节，pairfinal
>   行值 1/4/7/16/17）按 `864*track+36*surface` 写到 `racer+0xA00+wheel`；
>   `sub_44B0F0` 把它当 `sub_448540` 的 a5 variant（前轮 0xA00/0xA01，后轮 0xA02/0xA03）。
> - **front_skid_sound_active / rear_skid_sound_active / body_scrape_sound_active**
>   @0xA04/0xA05/0xA06（u8）：三处循环声 latch。`sub_44B0F0:14-69` 发 action 2
>   （group 6 id 8 前轮 / id 10 后轮）并置 1、发 action 3/5 stop 并清 0；
>   `sub_44C430`（反汇编 0x44cf3c..0x44cfb2）在 `road_clearance(0xDC)<dbl_593365=0.2`、
>   `local_road_normal.y(0x80)<dbl_59334D=0.9`、`planar_speed(0x19C)>dbl_59332D=2.0` 时
>   调 `sub_448540(a1,4,5,10,v147[7],planar_speed,0)` 并置 0xA06=1，否则有 latch 时补
>   action 5 stop；`sub_44DA70:12-26` 退出时清三个 latch 并补 stop。
> - **wrong_way_counter** @0xA08（u32）：`sub_427710:9-38` 在 heading·road_forward<0
>   （`dword_7C4CF0` 翻号）、grounded、`+2348==0`、flags&0x20==0 时 ++；dot>=0 或
>   其它条件清 0；>=64 且 <148 时每 32 tick 调 `sub_42E170`。`sub_43F2C0:39` /
>   `sub_440550:34` 写 camera_pose+0xD8 = counter>0（wrong-way 标志）。
> - **wheel_impact_mask** @0xA0C（u32）/ **wheel_impact_ticks** @0xA10（u32）：
>   `sub_4496D0:24-31`（driver_state_update `sub_44DDD0:20`）调 `sub_527010:62-97`
>   得 per-wheel 碰撞位掩码，OR 进 0xA0C 并置 `racer+0x5A9|=1`；`sub_42A170:30`
>   强制 |=0xF；`sub_44BB90:8-32` 见 0x5A9&1 就 ++0xA10，<3 时逐位发 `sub_5283A0`
>   并在 ==1 时发一次 sound，否则连同 0xA0C 清 0；`sub_448680:32-33` init 清 0。
> - **partner_racer_ptr** @0xA14（ptr32）：`sub_402000`（`sub_402050:56`：a1 是
>   AgentBlock+0x64 的 selected_follower 时）把 a1 与 `*(a1+0x5B0)`（agent 组 leader）
>   互写 +0xA14；`sub_402210:50` 清 leader 的 +0xA14；`sub_43EBC0:17-19` 在
>   target flags&0x20 时用 `*(target+0xA14)` 的位置作相机 target（case 21 of
>   sub_4414E0），`sub_441840:35`、`sub_4CF560:13`、`sub_50FC70:27-31`、
>   `sub_50F5F0:239` 也读它。
> - **仍未知**：只有 `0xA07` 1 B——全 exe 反汇编无任何 `+0xA07` 访问（0xA04/05/06
>   都是 BYTE 操作），留作 1 B gap。
> - 计数：Racer fields 341→**353**，covered 1764→**1803**/2772（63.64%→**65.04%**），
>   unknown 1008→**969**，gaps 37→**37**（0x900..0x9CC → 0x900..0x9BC 188 B；
>   0xA00..0xA18 → 0xA07..0xA08 1 B）；全 layout fields 480→**492**、covered
>   2472→**2511**、unknown 1036→**997**、gaps 44→**44**；实例级 unknown 8204→**7892** B。
>   两份 golden 的 8 个 racer 各 +12 键（全零）。证据
>   `build/recon/round667/s1_gap667_evidence.json`，台账
>   `build/recon/round667/s1_gap667_gap_ledger_after_round667.json`，报告
>   `build/recon/round667/s1_gap667_REPORT.md`。

> **Round666 合并计数（s1-gap666）：全 layout fields 480、covered 2472、unknown 1036、gaps 44**（Racer 341 fields / covered 1764 / unknown 1008 / gaps 37；其它 layout 不变）。


> **Round 666 更新（2026-12-25）**：在 `Racer:0x82C..0xA18`（492 B）里静态闭合
> **54 字段 / 248 B**（全部 `inferred`）。
> - **sound-event queue**：`sound_event_count`@0x83C (u32) + 8×24 B records
>   `sound_event_0..7_{action,id,group,variant,volume_q16,aux}`@0x840..0x900。
>   writer `sub_448540:8-49`（count<8 才追加；record 内 6 个 dword 依次取
>   a2,a4,a3,a5,clamp(a6,0,10)×65536,a7）；readers `sub_427810:63-94` 与
>   `sub_428C40:46-64` 按 count 遍历（+4 的 8/10 在 v11!=0 时重映射为 9/11），
>   action∈{3,5} 且 id>=0 走 `sub_42CDF0` 停声，否则 `sub_42CB70` 音频派发；
>   `sub_42CA90`/`sub_42C6F0` 用 (group,variant) 选声，`sub_42C5E0` 把 q16
>   音量换成 0..127；`sub_4448D0:200`/`sub_44DDD0:8` 只清 count。
> - **wheel-query latch**：`wheel_particle_state`@0x9CC (u8x4，每轮 0/1/2) +
>   `wheel_particle_point_0..3`@0x9D0..0xA00 (各 f32x3)。`sub_44AEA0:23-25/37-41`
>   从 `wheel_query_N_point` 拷贝并写 state，`sub_44ADA0`（反汇编 0x44adf0/0x44ae72）
>   把 latched 12 B 作为粒子位置实参传给 `sub_539A70`（Round608 verified 的
>   particle sprite row update）。
> - **数值**：5 dumps×8 racer（40 个）的 count 都 0。**纠正 Round663 audit 的
>   “记录槽全 0”**：pairfinal/inputlive/inputlive2 的 racer0 slot0 保留
>   stale `[5,10,6,0,0,0]`，与 `sub_44B0F0:65` 的
>   `sub_448540(a1,5,6,10,0,0.0,0)` 逐参一致（其它 317 槽为 0）。
>   `wheel_particle_state` 40/40 个 racer 的 4 个 per-wheel byte 全 0（160 B）；3 份 dump 的 racer0 wheel2/3 的 latched
>   point 各完全相同（(-82.26984405517578, 7.817258834838867, 65.09663391113281) 与
>   (-81.39049530029297, 7.817258358001709, 66.31167602539062)），而 live
>   `wheel_query_2/3_point` 已漂移 0.099/0.365/0.375 m → 证明是快照而非别名。
> - 计数：Racer fields 287→**341**，covered 1516→**1764**/2772
>   （54.69%→**63.64%**），unknown 1256→**1008**，gaps 35→**37**；全 layout
>   fields 426→**480**、covered 2224→**2472**、unknown 1284→**1036**、
>   gaps 42→**44**；实例级 unknown 10188→**8204** B。两份 golden 的 8 个 racer
>   各 +54 键；新台账 `build/recon/round666/s1_gap666_gap_ledger_after_round666.json`，
>   证据 `build/recon/round666/s1_gap666_evidence.json`，完整报告
>   `build/recon/round666/s1_gap666_REPORT.md`。

> **Round665 合并计数（lead；fogpad + handling2）：全 layout fields 426、covered 2224、unknown 1284、gaps 42**（两块下面的 415/2180/1328/45 与 423/2221/1287/45 都是各自相对 Round664 的单独增量；合并后以本行为准）。


> **Round 665 更新（2026-12-25）**：`FogRegion:0x003..0x004` / `0x007..0x008` /
> `0x00B..0x00C` 三个 1 B gap 已静态证明是 **4B 对齐 padding**（不是语义字段），
> 从 UNKNOWN/gap 台账移除。证据：整个 exe 对 `0x7C85F8..0x7C8A5B`
> （stride 36、容量上限 31 条，`sub_4C70A0:4c7ceb..4c7cf9` 把 count 夹到 ≤31）只有
> **两个函数**引用：写者 `sub_4C70A0` 与读者 `sub_4CA350`；IDA xrefs 对
> `0x7C85FB`/`0x7C85FF`/`0x7C8603` 三个地址均为空。两函数对 RGB 只做 offset
> 0,1,2 / 4,5,6 / 8,9,10 的单字节 load/store；density/node 只做 offset
> 0xC,0x10,0x14,0x18,0x1C,0x20 的 dword 访问（`*((DWORD*)v28+3..8)`，以及
> `dword_7C8604/08/0C/10/14/18` 的夹取读写）；没有 `memcpy`/`memset` 或更宽的
> load 跨进 gap。6 份 full dump（pairfinal/gstatecheck/gstatecheck2/inputlive/
> inputlive2/pause；dialog 的 count=0 未初始化）×4 regions 的这 72 个字节全为 0。
> YAML 新增三个 `u8` 字段：`start_rgb_pad`@3、`center_rgb_pad`@7、`end_rgb_pad`@11
> （均 verified，evidence 以 `PADDING (static proof, round665)` 开头）；两份
> golden 的 4 条 `fog_regions` 各补 3 个 0 值键，已有字段值不变。
> 计数：FogRegion fields 15→**18**、covered 33→**36**/36（100.00%）、unknown
> 3→**0**、gaps 3→**0**；全 layout fields 412→**415**、covered 2177→**2180**、
> unknown 1331→**1328**、gaps 48→**45**；实例级 unknown 10552→**10540**。
> 新台账 `build/recon/round665/s1_gap_ledger_after_round665.json`，证据
> `build/recon/round665/s1_fogpad_evidence.json`，完整报告
> `build/recon/round665/s1_fogpad_REPORT.md`。

> **Round 665 更新（2026-12-25）**：续做 `Racer:0x46C..0x518` 余下 64 B，闭合
> **11 个字段 / 44 B**（全部 `inferred`，无新增 `verified`）。6 份已初始化
> dump（pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2/pause）的 48 个
> racer 全量对照；未新采集，未改 Rust，未跑 cargo。
> - **纠正 Round664 的 slot 7 判断**：`sub_4FCAD0:424-514` 的 per-gear 循环按
>   `m < spec.gear_count` 执行，而 gear_count 实测为 7 或 8（**33/48 个 racer 为 8**：
>   pairfinal racers1/2/4/5/7 等）；三行数组的 slot 7（0x494/0x4B4/0x4D4）在
>   gear_count=8 的 racer 上确实被同一个循环写入，且三条公式 **369/369** 全匹配
>   （Round664 evidence 的 369 已经包含这些 m=7 条目，只是当时没有给它们命名）。
>   15 个 gear_count=7 的 racer 该槽保持 0。新增
>   `gear_rpm_ratio_7`/`gear_speed_per_rpm_7`/`gear_torque_scale_7`。
> - **`blend_surface_grip_flag` @0x4DC（u32）**：`sub_4FCAD0:35-45` 写 0/1；
>   `sub_4FF6B0:38-39` 读到非零时把该车轮的 surface grip 改成 `(grip+1)*0.5`
>   （`flt_59BC00`）。对应 OpenNFS `CalculateRoadGrip` 的 `blendSurfaceGrip` 分支。
>   48/48 值为 0，谓词在现有快照里未触发。
> - **`wheelspin` @0x4E4（i32）**：`sub_4FFA20:494/611` 两个分支置 1（最高档
>   超速、rpm 差/反向运动）；`sub_4FFA20:190/292/543/731`、`sub_40E340:18` 等清零；
>   `sub_500AD0:62/314`、`sub_502600:8`、`sub_5283A0:41` 读。对应 OpenNFS
>   `PowertrainState.wheelspin`。48/48 值为 0。
> - **`engine_braking_state` @0x4E8（i32）**：与 wheelspin 成对清零
>   （`sub_4FFA20:188/293/730`、`sub_4448D0:138` 等）；`sub_50BBB0:27` 把它当整数
>   乘 0.1 混入 slip/粒子强度。名称来自 OpenNFS `PowertrainState.engineBrakingState`。
>   48/48 值为 0。
> - **`slip_counter` @0x4EC（i32）**：`sub_5008C0:14-16` 前轮（`a2+40!=0`）`++`、
>   后轮 `+=2`，正是 OpenNFS `TireState.slipCounter += front?1:2`；`sub_501860:240`
>   在四轮循环前清零，`sub_40E340:25` `|=2`；`sub_50BBB0:45` 查 bit0、
>   `sub_50BDD0:91` 查 bit1 来抑制同一轴重复累加。48/48 值为 0。
> - **`slip_ratio` @0x500（f32）**：`sub_5017B0:5-8` 在 `|forward| > 5.0`
>   （`flt_59BD68`，dump 读出 5.0）时写 `local_velocity_right/local_velocity_forward`，
>   否则 0；`sub_4FDBF0:37`、`sub_4FE130:38`、`sub_4FFA20:353`、`sub_5014E0:73`、
>   `sub_500AD0:258` 读。对应 OpenNFS `slipRatio`。48/48 值为 0（其中 26/48
>   的 forward>5，说明 writer 晚于当前快照的 velocity 写入；racer0 预测 0，6/6 匹配）。
> - **`load_transfer` @0x50C（f32）**：`sub_501860:255-259` 写
>   `racer[0x430]*spec[0x20C] - flt_82861C*0.1`（`0.43` / 重力前向分量×0.1）；
>   `sub_502600:4-18` 按符号和 wheelspin 阻尼，`sub_501860:230-236` 从前轮力
>   减去、后轮力加上。对应 OpenNFS `loadTransfer`。**6/6 racer0 数值匹配**（各 dump
>   用自己的 `flt_82861C`）；其余 42 个 racer 为 0，因为该快照只步进了 racer0。
> - **`front_slip` @0x510 / `rear_slip` @0x514（f32）**：`sub_5008C0:18-20` 按
>   前/后轮取用并 `:192-199` 写回，`sub_500F20:482/516` 也写回；
>   `sub_501860:253-254` 乘 `(2.0 - racer+0x158)`；`sub_40E610`/`sub_40EE90`/
>   `sub_40F570`/`sub_417BC0`/`sub_417DC0` 在特殊路径复位或置 10.0。对应 OpenNFS
>   `TireState.frontSlip/rearSlip`。48/48 值为 0。
> - 余下 **20 B / 3 gap**：`0x4F0..0x4F4`（仅 `sub_4448D0:140` 清零）、
>   `0x4F8..0x500`（仅 `sub_4448D0:142-143` 清零）、`0x504..0x50C`
>   （`sub_4448D0:145-146/193-194` 的清零；byte+u32）。在既有反编译里都找不到
>   reader 或非零 writer，也没有数组下标别名，下一步需要 watchpoint / 新采集。
>
> 计数：Racer fields 276→**287**，covered 1472→**1516**/2772
> （53.10%→**54.69%**），unknown 1300→**1256**，gaps 38→**35**；全 layout
> fields 412→**423**、covered 2177→**2221**、unknown 1331→**1287**、
> gaps 48→**45**；实例级 unknown 10552→**10200** B。台账
> `build/recon/round665/s1_handling2_gap_ledger_after_round665.json`，证据
> `build/recon/round665/s1_handling2_evidence.json`，完整报告
> `build/recon/round665/s1_handling2_REPORT.md`。

> **Round 664 更新（2026-12-25）**：对 `Racer:0x46C..0x518` 的 172 B 做 handling-spec
> 静态字段级映射，闭合 **30 个字段 / 108 B**（`inferred` 28 个、`verified` 2 个），
> 其余 64 B 未命名。6 份已初始化 dump（pairfinal/gstatecheck/gstatecheck2/inputlive/
> inputlive2/pause）的 48 个 racer 全量对照；dialog 未初始化。
> - `handling_spec_ptr` @0x474（ptr32，verified）：`sub_445090:24` 写
>   `v14[285]=a2`，`sub_4458B0:45` 传 `&unk_66CAD8 + 1124*i`；6 dump 的
>   `racer_i+0x474 = 0x66CAD8 + 0x464*i`。`sub_4FCAD0` 通过该指针读 spec 的
>   `gear_count`(+0x0C)、`rpm_per_speed` 数组(+0x98)、`max_rpm`(+0x178) 等。
> - 三行 per-gear 派生数组（`sub_4FCAD0:467-515`，`m < spec.gear_count`）：令
>   `spec_rpm=*(f32*)(spec+0x98+4m)`，先写
>   `racer[0x498+4m] = spec_rpm!=0 ? 1/spec_rpm : 0.01f`，再写
>   `racer[0x478+4m] = 1/(max_rpm*racer[0x498+4m])`，并按
>   `racer[0x4B8+4m] = spec_rpm/spec[8]*0.1*spec[0xD8+4m]` 写第三行；
>   分别命名 `gear_speed_per_rpm_0..6`、`gear_rpm_ratio_0..6`、
>   `gear_torque_scale_0..6`。reader：`sub_417BC0:39-45` 用 0x478 行算 rpm 目标并夹到
>   `spec[0x174]`；`sub_4FFA20:597-605/649-653` 读 0x498 行；`sub_4FFA20:382-388/
>   827-832` 用 0x4B8 行乘 `sub_4FDAC0` 的扭矩曲线值。6 dump 的 369 个 gear 条目
>   （48 racer，gear_count 6 或 7）三条公式全部逐字匹配。
> - `speed_cubed_torque_scale` @0x4D8（f32，inferred）：`sub_4FCAD0:535-607` 以
>   `idx=int(spec[0x17C]*spec[0x94+4*gc])/500` 查 spec+0x118 扭矩曲线，乘
>   `racer[0x4B4+4*gc]`（=0x4D0，gear_count=7）、除 spec[0xD4+4*gc]、再除
>   `spec[0x17C]^3*0.36757159`、乘 0.98；`sub_4FFA20:57,74-90` 把它当
>   `forward_speed^3` 的系数（含 0x578 slip ×0.5）。48/48 dump×racer 匹配。
> - `engine_rpm` @0x4E0（i32，verified）：`sub_40D2E0:14-92` 由
>   `speed*rpm_per_speed[gear]` 选档/夹到 `spec[0x174]..spec[0x178]`，
>   以 `>>3` 平滑后写 +0x4E0；`sub_4FFA20` 多处拿它做 shift 门限。
> - `local_planar_speed_signed` @0x4F4（f32，inferred）：`sub_501800:7-16`
>   （由 `sub_502370:66` 在 `sub_501860` 前调用）写
>   `sqrt(local_velocity_right(0x434)^2 + local_velocity_forward(0x43C)^2)`，
>   forward<0 时翻 0x4F7 符号位；`sub_4FDBF0:58-60`/`sub_4FE130:70-72` 把它
>   乘 `rpm_per_speed[gear]`，`sub_4FFA20` 用 ±0.3 门限。快照中 24/48 与
>   `sqrt(0x434,0x43C)` 吻合（其余是 writer 之后 `sub_501860` 又改了速度或未写）。
> - 4 个 u8 动作/完赛标志与 1 个 u32 计时器：`input_action7_flag` @0x46C、
>   `input_action8_flag` @0x46D、`input_action9_flag` @0x46E 由 `sub_460A90:20-22`
>   写 `(byte_81A897&0xF)==7/8/9`；`race_finished_flag` @0x46F 由 `sub_52B400:119`
>   等完赛路径置 1、`sub_40FB90:14`/`sub_40FD90:11` 在读到时跳过 AI/input；
>   `handling_inhibit_timer` @0x470 由 `sub_44DDD0:9-10` 每 tick 递减、
>   `sub_417100:29`/`sub_417260:107` 置 256、`sub_448FC0:52` 置 32，非零时
>   `sub_501860:173` 清零牵引输出。均 inferred，dump 值为 0。
> - 余 64 B：三行数组的 slot 7（0x494/0x4B4/0x4D4，三个 4 B 槽，循环不写、
>   未发现 reader）、`0x4DC..0x4E0` grip-bonus flag（`sub_4FF6B0` 读，
>   car-info 谓词语义未闭合）、`0x4E4..0x4F4` 的 engine/shift 状态 dword
>   （0x4F0 仅清零）、`0x4F8..0x518` 的动态速度/slip 浮点（0x508 仅清零）。
>
> 计数：Racer fields 246→**276**，covered 1364→**1472**/2772
> （49.21%→**53.10%**），unknown 1408→**1300**，gaps 33→**38**；全 layout
> fields 382→**412**、covered 2069→**2177**、unknown 1439→**1331**、
> gaps 43→**48**；实例级 unknown 11416→**10552**。新台账
> `build/recon/round664/s1_gap_ledger_after_round664.json`，证据
> `build/recon/round664/s1_handling_evidence.json`，完整报告
> `build/recon/round664/s1_handling_REPORT.md`。

> **Round 663 更新（2026-12-25）**：复核余下 44 gap。发现 Round591/655 的
> "pointer-index reader watch" 是假阴性：Hex-Rays 会把 `pose+0xFC` 写成
> `(float*)pose[63]`、`+0x100` 写成 `[64]`、`+0x158/+0x15C` 写成 `[86]/[87]`，
> 所以既有反编译里其实有 reader。本轮闭合 CameraPose 的 4 个 f32（16 B）
> 与最大 Racer gap 的首个 f32 `lane_speed_smoothed` @0x828（4 B），全部 `inferred`：
> - `target_position_delta_blend_factor` @0xFC：kind3-6 初值 0.25；`sub_43EE70:54` /
>   `sub_43E7D0:44` 读 `pose[63]` 并经 `sub_43E270`（target0 非空时 ×0.27027026），
>   作为 target_position_delta（0x20..0x2C）的逐 tick 平滑/混合权重。
> - `orbit_offset_attenuation_gain` @0x100：kind3-6 初值 0.2；`sub_43EE70:58` /
>   `sub_43E7D0:48` 传给 `sub_43E310`，按 target0+0x430 夹到 [-3,3] 后的
>   `factor = 1 - ((3-x)/6)*gain` 缩放 orbit_offset_local（x/z 一次方、y 平方）。
> - `lens_distance_bias` @0x158 / `lens_distance_gain` @0x15C：kind14/28 初值
>   1.5 / 0.005；`sub_4408D0:25` 传给 `sub_440840`，lens(+0x54)=距离×gain+bias。
> - Racer `lane_speed_smoothed` @0x828：`sub_40FE70:8-24` 以 caller 的步长 0.2
>   （`sub_40FB90:19` / `sub_40FD90:18`）把 +0x808 `lane_speed_base` 的差值逐 tick
>   逼近到 +0x828，`sub_40D080:9` 在 +0x834 timed gate 到期时清零，`sub_419530:27`
>   初始化清零；inputlive 的 2.0 目标上 +0x828=1.2/-0.2/…，inputlive2=1.6/1.0/…
>   证明是 ramp 值，pairfinal 的 racers1..7 已到目标值。
>
> 计数：CameraPose fields 61→**65**，covered 372→**388**/400（93.00%→**97.00%**），
> unknown 28→**12**，gaps 4→**3**；Racer fields 245→**246**，covered 1360→**1364**，
> unknown 1412→**1408**，gaps 33 不变；全 layout covered 2049→**2069**、unknown
> 1459→**1439**、gaps 44→**43**；实例级 unknown 11528→11464→**11416**。
> 余 43 gap（Racer 33 + CameraPose 3 + RacerInfo 2 + AgentBlock 2 + FogRegion 3）
> 在 ledger 中仍全部标 `needs_new_capture=true`；但复核建议 172 B 的
> Racer 0x46C..0x518 先做 handling-spec 静态字段级映射，不一定先采集；
> 其余 1267 B（88.0%）需要 active sample/watchpoint。最大 Racer gap 闭合 0x828
> 后余 0x82C..0xA18（492 B），其中
> 0x83C count + 8×24 B event-record array（writer `sub_448540`、reader
> `sub_427810`/`sub_428C40`）和 0x9D0..0xA00 的 4×f32x3 wheel-point 拷贝
> （writer `sub_44AEA0`）是下一轮静态闭合线索。余 3 个 CameraPose gap：0x10（4 B）无 reader；
> 0xDC（4 B）构造器也不写；0x160（4 B）kind10 只写常量 0x3E0B4396，无 reader。
> 详见 `build/recon/round663/s1_audit_REPORT.md`、
> `build/recon/round663/s1_gap_ledger_after_round663.json`。

> **Round 655 更新（2026-12-25）**：唯一 `needs_new_capture=false` 的
> `Racer:0x1E0..0x1E8` 已闭合 —— 这 8 B 不是新的语义字段，而是 NUL 结尾的
> `car_model_code` ASCII 缓冲区的尾部容量。`sub_444420` 在 44449d 以
> `RacerInfo.car_id` 调 `sub_472720`，4444a5 起把返回字符串逐字节复制进 racer+0x1DC
> （无长度常量的 `strcpy` 形循环）；下一个独立写入的字段是 +0x1E8 的 `grid_slot`
> （44446a），所以缓冲区至多 0x1DC..0x1E8 = 12 B：0x1E0 是结束 NUL，0x1E1..0x1E8
> 是未用容量。23 个非空 `dword_68A094` 车辆对象的 +0x110 车码全为 4 字符
> （LDIA/FF50/FM50/P911/BMW5/...），`dword_68A15C` 把每个有效 catalog id 映射到
> 这 23 个 car_id；6 份已初始化 dump × 8 racer 的 0x1DC 文本都等于对应车码，
> 7 份 dump 的 0x1E0..0x1E8 全 0（dialog 的 racer 未初始化）。全 exe 反汇编没有
> 针对 Racer+0x1E0/+0x1E4 的直接 displacement 访问。故 `car_model_code` 的类型由 `u8x4` 扩为新增的
> `ascii12`（仍 inferred；容量由下一字段界定，不是长度常量）。计数：Racer 字段
> 245 不变，covered 1352→**1360** / 2772（**49.06%**），unknown 1420→**1412**，
> gaps 34→**33**；全 layout unknown 1467→**1459**，实例级
> 11528→**11464**。余 44 gap，全部 `needs_new_capture=true`。详见
> `build/recon/round655/s1_gap_REPORT.md`。

> **Round 591 更新（2026-12-21）**：在既有 dump 的 `sub_50C580` / `sub_44E620` /
> `sub_44E380` / `sub_5241C0` / `sub_508000` / `sub_508770` / `sub_44C430` 等反编译
> 路径里找到 Racer 两个 glow/light 描述块 (0x5F4..0x67C, 0x6EC..0x774)、车牌 atlas
> rect、车漆 HSV、FCE/cop model 指针、AI 限速/状态、两个四通道滑移数组 +
> 共享象限值等 **55 个 inferred 字段 (+348 B/Racer)** 的 writer+reader+数值证据。
> Racer: fields 190→**245**, covered 1004→**1352**/2772 (48.77%), unknown 1768→
> **1420**, gaps 27→**34**；全 layout 单条 unknown 1815→**1467**，实例级
> **14312→11528**。新台账/剩余 unknown BIN 见
> `build/recon/agent_round591/s1_layout_gaps/`（`REPORT.md`, `gap_ledger.json`,
> `remaining_unknown.bin`, `remaining_unknown_manifest.json`, `gap_table.md`）。
> §0.1/§1 的旧数字是 Round373 基线；剩余 34 个 Racer gap 的更新明细以新台账为准
> （`gap_ledger.json` 每个 gap 有 observed / next_step / needs_new_capture）。

基线 HEAD：`5172556`（2026-12-20）。范围：`docs/memory_symbols.yaml` 的全部 **layout**
以及仍为 `inferred` 的已命名字段。这里不改变任何 YAML/golden/计数；只记录
"仍为 UNKNOWN 的字节 / 为什不能安全命名 / 还缺什么运行时证据"。

## 0. 一键复算

```bash
python tools/memory_recon/quantify_unknown_gaps.py --json /tmp/unknown_gaps_quant.json
```

脚本：[tools/memory_recon/quantify_unknown_gaps.py](../tools/memory_recon/quantify_unknown_gaps.py)
（SHA-256 `3eeb5e8b8a6ea6b33daac049a613f0aed8f09803fb3e9dfb41472a3386450eda`）。
它只读 `docs/memory_symbols.yaml` 和既有 `build/recon` 产物，计算每个 layout 的
covered/unknown/gaps 并附关键产物 SHA；不会修改 YAML/golden。

### 0.1 Layout 未知字节总表（按记录 stride）

| layout | fields | stride | covered B | covered % | unknown B | gaps |
|---|---:|---:|---:|---:|---:|---:|
| Racer | 190 | 2772 | 1004 | 36.22% | **1768** | **27** |
| CameraPose | 61 | 400 | 372 | 93.00% | **28** | **4** |
| RacerInfo | 23 | 112 | 104 | 92.86% | **8** | **2** |
| AgentBlock | 17 | 104 | 96 | 92.31% | **8** | **2** |
| FogRegion | 15 | 36 | 33 | 91.67% | **3** | **3** |
| VRoad | 16 | 84 | 84 | 100.00% | **0** | **0** |

- 布局单条字节：covered 1693 / unknown **1815** / 总 3508 B。
- 按当前实例数乘：Racer 8×1768=14144 B；CameraPose 1×28=28 B；RacerInfo
  8×8=64 B；AgentBlock 8×8=64 B；FogRegion 4×3=12 B → **实例级未知 14312 B**。
- Racer remaining BIN = 32 B NFS4RUC2 header + 8×1768 = **14,176 B**
  (`build/recon/agent_round356/racer_remaining_unknown.bin`)；SHA-256
  `ed71fec7ffef2f83e0acc704d060ffcbd423e1e79c9c7bc9728dc866a348312e`。
- CameraPose 量化：`build/recon/agent_round368/camera_pose_coverage.json`
  SHA-256 `2516ef19960c82cb35fb9e2593a07727f1c7e9aa3e84c0e2ec9e7e92574ab507`。
- Golden 快照（供比数）：`docs/data/pairfinal_state.json` SHA-256
  `5795a52e8d72c518684dc8a59a5ed6b94450943c5fbf8ffef56ce22725115eb6`；
  `docs/data/gstate_frame1435_state.json` SHA-256
  `c0208b53151bb8d391d0fc271a3596058abb159797c9600d94a97d71cde07cdd`。
- 本轮量化 JSON：`build/recon/agent_round373/unknown_gaps_quant.json`，SHA-256
  `f5a176ef9ec07dcb579b8956209636db39da714245324a9c517d85facfd80cd7`。

## 1. Racer：1768 B / 27 gaps

YAML：`docs/memory_symbols.yaml` layout `Racer`（stride 0xAD4 = 2772）。
现有负/审计记录：`docs/DUMP_COVERAGE.md` Round330–369（全零/const/vars 统计、
Racer 负结果、查询记录、速度场等）。下表的 offset 均相对 Racer 起点。

| offset 区间 | B | 观测/已有搜索证据 | 为何不能命名 / 缺什么 |
|---|---:|---|---|
| 0x000..0x008 | 8 | 起点未命名头；无 writer/reader closure | 需写 watch 确认写点 |
| 0x028..0x034 | 12 | pairfinal 值 0.87/0.98/0；无 closed writer/reader | 需 writer 指向 |
| 0x089..0x08C | 3 | 未对齐 3 B；位于 byte flag 区旁；不是已证 padding | 需字节级写/读 watch |
| 0x0E0..0x0E4 | 4 | 0；无 writer/reader | 需写 watch；不能套 padding |
| 0x0F0..0x0F8 | 8 | 0xF0 由 `sub_4448D0:110` 写 `*(+240)=*(+248)` (road_node 拷贝)，无消费者；0xF4=0 | 只有拷贝、无 reader/语义 |
| 0x1A4..0x1D4 | 48 | 全零（zero_all 统计）；无 writer/reader closure | 需写入/读取点 |
| 0x1DC..0x1E8 | 12 | 0x1DC per-car f32 值（racer0=12.579174，racer1≈6.59e-10，racer2≈6.60e-10）；未定位写该 f32 的 instruction | 需 watchpoint/来源 car spec |
| 0x1F0..0x1F4 | 4 | 全零；无 writer/reader | 需写 watch |
| 0x1FC..0x208 | 12 | pairfinal 0/1/1.0；与 `sub_4448D0:108-120` reset 默认值一致 | reset only，无公式/consumer |
| 0x20C..0x214 | 8 | 0x20C=0、0x210=256；reset 常量 | reset only，无语义 |
| 0x228..0x22C | 4 | 全零 | 需写 watch |
| 0x23C..0x2A4 | 104 | 大多数 0；0x258(仅racer0=558)、0x27C/0x29C 非零。0x27C/0x29C racers1..7 恰等于 `local_velocity_forward`，但racer0不相等（0.276067 vs 0.157382）；无 writer | 相同数值不足以命名（无写点/快照语义） |
| 0x2A8..0x2AC | 4 | 全零 | 需写 watch |
| 0x2B4..0x2BC | 8 | 全零 | 需写 watch |
| 0x2C0..0x2D0 | 16 | 全零 | 需写 watch |
| 0x428..0x434 | 12 | `sub_44DC60` 的 `(r+0x428&0x7fffffff)==0` collision 条件和局部角速度修正；`sub_501860:255` 写 0x430；无独立 consumer 名称 | 需从 `sub_44DC60` caller 确认 a2 向量/碰撞语义 |
| 0x44F..0x450 | 1 | 未对齐 1 B；无独立证据 | 需字节 watch；不能猜 padding |
| 0x454..0x460 | 12 | 全零；无 writer/reader | 需写 watch |
| 0x46C..0x518 | 172 | 含 0x474 spec pointer 及大量按车调参 f32；有候选写入但无单一闭合组 | 需选字段/watchpoint，按车 spec 关系未证 |
| 0x558..0x580 | 40 | pairfinal 全零（5dump 统计亦多以零为主）；`sub_449B30` 写部分槽（候选），未闭合到 reader/语义 | 需语义链/活跃碰撞样例 |
| 0x5A8..0x5B4 | 12 | 0x5A8=0x10000；其余0；无 writer/reader | 候选常数，无语义 |
| 0x5B8..0x5C4 | 12 | 0x5B8=1(racers1..7)、0x5BC=2；writer/reader 未闭合 | 需写 watch |
| 0x5D0..0x6B0 | 224 | 大多0；`sub_41BB30` 写 0x5D0 now+64 timer 等候选、其他多槽候选 | 只有零散 writer，无稳定 reader/语义 |
| 0x6B4..0x7F8 | 324 | pairfinal 此段基本全0；有候选写入（sub_4122A0/433..等）但无 closed reader | 需写 watch/活跃样本 |
| 0x7FC..0x804 | 8 | 全零；reset/init only | 需写 watch |
| 0x80C..0x818 | 12 | AI 非零三 f32 (racer1=(15.8573,-2.4828,-6.0953) 等)；只见 `sub_419530` reset 清零，无生成 writer | 需找实际生成函数/写 watch |
| 0x828..0xAD4 | 684 | 大 AI/物理/动画内部区块（sub_508000 等）；尚无完整字段级 closed reader/writer 组 | 本表最大块；先 watchpoint 划分写域 |

Racer 有 **93 verified / 97 inferred** 个已命名字段。97 个 inferred 不是 unknown
字节，但仍是待 watchpoint 升级项，主要有：

- `wheel_contact_position_0..3` @0x16C..0x19C（writer `sub_4F4D90`，无 direct reader；
  Round339 以来未找到 literal/IDA 立即数读点）。
- 60 个 `wheel_query_{i}_*` 四段 0x2E8..0x428 QueryRoadResult 镜像（reader
  `sub_50A3B0`→`sub_4E2960`，writer 未定位；Round353 落 inferred，Round358 继续
  负结果）。
- 逐轮 scale/参数组：`wheel_force_scale_0..3`(0x518..524)、`wheel_grip_scale_0..3`
  (0x528..534)、`tire_curve_param_0..3`(0x538..544)、`support_radius`(0x214)、
  `driving_direction_flag`(0x554)、`road_lane_index*`(0x5C4/C8/CC)、
  `ai_power_factor`(0x81C)、`speed_target`(0x804)、`lane_speed_base`(0x808)、
  `speed_extrapolation_factor`(0x6B0)、`previous_lateral_offset`(0x1A0)、
  以及既有 `grid_slot/info_ptr/speed_signed/steering_accumulator/alt_progress_nodes`
  与 6 个 callback 函数指针（`road_zone_update_function` 等），都是 writer/公式较明
  但 consumer 或名称仍 inferred 的字段。

**待 watchpoint 建议**：在 Racer 创建/复位与每 tick 入口设置 0x2E8..0x428、
0x16C..0x19C、0x80C..0x818、0x428..0x434 的 first-write/last-read 记录；
对 0x1DC/0x27C 这类 per-car 值跟踪来源 car-spec 表。

## 2. CameraPose：28 B / 4 gaps

YAML layout `CameraPose`（stride 0x190 = 400）；剩余全部位于未命名槽。
Round369 已做全 camera-slot（`dword_661950`）函数与 offset/索引搜索的负审计。

| offset 区间 | B | 现有证据/搜索 | 为何不能命名 / 缺什么 |
|---|---:|---|---|
| 0x010..0x014 | 4 | 仅 `sub_43CBA0` 构造清零；无 reader | 无 consumer/公式；需写读 watch |
| 0x0DC..0x0E0 | 4 | 仅 `sub_43CBA0` per-kind 写 0/1/2 初值；无 reader 命中 | 仅 init 常量；需 pointer-index reader/watch |
| 0x0FC..0x104 | 8 | `sub_43CBA0` kind3-6 写 0.25f/0.2f 等常量（252/256）；无 CameraPose reader | kind tuning 初值，无 consumer |
| 0x158..0x164 | 12 | `sub_43CBA0`/`sub_43C870` per-kind 写 1.5f/0.075 等常数；无 reader | 同上 |

- CameraPose 有 **35 verified / 26 inferred** 个已命名字段。inferred 包括：
  `orbit_*` 参数（0x104..0x11C 一组）、`pitch_mode`/`look_at_target`、以及
  Round359–368 的 `target_position_delta`/`road_*probe`/`camera_animation_*`/
  `cached_orientation_*` 等（writer/公式多为精确，但缺 independent reader 或
  label best-reading）。这些可作 watchpoint 升级候选，而非 unknown bytes。
- 已确认 removed/covered chunk：0x78..0xC8 QueryRoad context mirror（Round359），
  0xCC/0xD0 flags，0xD4 probe offset，0xD8 wrong-way flag，0xE8 timer，
  0x124 lens scale，0x128..0x13C orientation cache，0x140 hold flag，0x144 lane side，
  0x148 initialized，0x14C/0x150 animation id/handle，0x154 kind17 flag。
- 运行时缺口：need watchpoint 在 CameraPose 字段写入（kind switch 旧 kind 可能持续
  只初始化不读）与 camera-slot array index 访问；CameraPose active kind=2 不会
  覆盖 kind8/14/16/17 的初始化分支，需 kind8/14/16/17 样本。

## 3. RacerInfo：8 B / 2 gaps

layout `RacerInfo`（stride 0x70 = 112，8 条 `racer_info` @0x7C4D64）。

| offset | B | 现状 | 缺什么 |
|---|---:|---|---|
| 0x024..0x028 | 4 | raw `racer_info.bin` 8 条均 0；现有构造/语义链只读已命名字段；无 writer/reader | 需写 watch 或 car-info 初始化来源 |
| 0x030..0x034 | 4 | 8 条均 0；无 writer/reader | 同上 |

- 已命名 23 fields（verified 8 / inferred 15）。inferred 15 是：
  `car_catalog_id, car_variant_id, driver_control_flag, car_paint_color,
  steering_smoothing_enabled, brake_smoothing_enabled, driving_direction_update_enabled,
  ai_torque_scale, ai_tuning_0x40..0x54 (6), car_special_bit3`。
  这些有 writer/consumer 证据但 label/枚举仍有读法成分，可 watch 升级。
- 0x24/0x30 全零不能当作已证 padding；见 `docs/DUMP_COVERAGE.md` Round370。

## 4. AgentBlock：8 B / 2 gaps

layout `AgentBlock`（stride 0x68 = 104，8 条 @0x5CB588；owner_racer 等）。

| offset | B | 现状 | 缺什么 |
|---|---:|---|---|
| 0x024..0x028 | 4 | raw `objects/bin/agent_blocks.bin` 8 条均 0；状态机家族只有 named fields，无 writer/reader；DUMP_COVERAGE 已注 `+0x24/+0x60 不映射` | 需活跃组队状态样本/写 watch |
| 0x060..0x064 | 4 | 8 条均 0；同上；selected_follower 在 0x64 (不是 gap) | 同上 |

- 已命名 17 fields：verified 7 / inferred 10（`formed_tick`, `state_deadline_tick`,
  `finish_tick`, `lap_event_count`, `max_excess_int`, `join_count_mode0/2`,
  `disband_count`, `mode1_counter`, `wait_deadline_tick`）。这些是状态机链推断
  label / 活跃计数器，需 active group 样例 watch 确认，不是静态未知字节。
- pairfinal/gstate 全是未接组 state=0，因此活跃组队 AI 行为在本快照不可证。

## 5. FogRegion：3 B / 3 gaps

layout `FogRegion`（stride 36 = 0x24；4 条 @0x7C85F8；15 fields 全 verified）。

| offset | B | 现状 | 缺什么 |
|---|---:|---|---|
| 0x003..0x004 | 1 | start_b/g/r(0..2) 与 center_b(4) 之间；raw 0；仅有对齐间隙形态 | 无单独 writer/reader；按规则不猜 padding，需字节写读 watch |
| 0x007..0x008 | 1 | center_r(6) 与 end_b(8) 之间；raw 0 | 同上 |
| 0x00B..0x00C | 1 | end_r(A) 与 start_density(C) 之间；raw 0 | 同上 |

## 6. VRoad：0 gaps

layout `VRoad`（84 B）+ 尾字段已在 Round309/313 完成；16 fields，11 verified /
5 inferred（`mirror_nodes_packed`, `left_roof_zone`, `right_roof_zone`,
`surface_id_a`, `surface_id_b`）。无字节 unknown；5 inferred 是 byte/bit 语义读法，
可用写读 watch 升级。

## 7. 非 layout / 全局符号与 raw 域

- `scalars` 44 个：40 verified、4 inferred（`input.menu.flag`,
  `input.menu.timer_a`, `input.menu.timer_b`, `input.menu.timer_c`）。
- `arrays` 4 个：3 verified、1 inferred（`sky.band_scale` 16×f32）。
- `pointer_arrays` 4 个全 verified（racer_table, racer_by_slot, camera_slots,
  camera_targets）。
- 其它 raw 域（`docs/DUMP_COVERAGE.md` byte-level coverage）：journal 6,265,000 B、
  named module 318,078,976 B、private 未分类 542,967,640 B、mapped 未分类
  9,945,088 B。private/mapped raw heap 没有已建立 layout/writer-reader 候选，
  不能按字段命名，属"无法静态恢复、需对象分配/写 watch"的域。

## 8. 运行时 watchpoint / 样本需求（优先级）

1. **Racer 0x2E8..0x428 wheel QueryRoad records writer**（60 fields 已 inferred）：
   需要 Racer 创建/复位/首写记录，定位整块 copy（`memcpy`）或写循环；当前静态
   搜索只找到 main context `0x78..0xC8` 的 copy（`sub_43AEA0`）和 reader
   `sub_50A3B0`→`sub_4E2960`。
2. **Racer 0x16C..0x19C wheel contact positions direct reader**：writer
   `sub_4F4D90` 已知，静态 literal/IDA 立即数无 reader 命中；需 read watchpoint。
3. **Racer 0x80C..0x818 / 0x428..0x434 / 0x1DC / 0x27C..0x29C**：需样本或
   first-write 追到生成函数/来源。
4. **Racer 0x828..0xAD4 大块 AI/物理内部**：需按函数/写域切分，逐个 watchpoint。
5. **CameraPose 余 4 gaps + 26 inferred**：需 kind8/14/16/17 样本与写入/索引读
   watch（active kind2 不触发这些初始化分支）。
6. **AgentBlock 活跃组队 + RacerInfo 0x24/0x30**：需 active group / 车信息初始化
   watch 样本；当前 pairfinal 全零不提供语义。
7. **私有/mapped raw heap**：需 allocation map / malloc/free hook 与对象类型识别。

## 9. 结论与边界

- 本清单是 **阶段 1 剩余缺口** 的当前可复现快照（HEAD `5172556`）；不是声称这些
  字节不可恢复——静态可命中部分已命名，剩下的是"无 writer/reader closure、
  不能安全命名、需运行时 watchpoint 或新样本"的项。
- 本文件不修改 `docs/memory_symbols.yaml`、旧 `docs/DUMP_COVERAGE.md`、golden 或
  counts。相关历史正/负证据见 `docs/DUMP_COVERAGE.md` Round308–370 与
  `docs/memory_symbols.yaml` 每字段 evidence。
- Racer / CameraPose / RacerInfo / AgentBlock / FogRegion / VRoad 的 covered 数
  见 §0.1；任何后续 YAML 改动须重生两份 golden、跑 `dump_state --check`、
  `cargo test -p nfs4-memory` 与 extraction refresh，并更新覆盖计数。

## Round677（s1-collisionparse）：collision probe 家族证据 + lap/grip 字段 5 fields / 17 B

来源：`build/recon/round676/s1_capture/hook_stats.json`（collisionWatch 400/1095 行）、
`re/decompiled/all/*.c`、`build/recon/round655_nfs4.disasm.txt`、零售 PE 的只读常量表。
没有新采集、没有启动游戏、没有 cargo、没有改 `nfs4-align`、没有写 `E:/NFS4`。

### 新字段（5 fields / 17 B）

| offset | type | name | confidence | 一句话证据 |
|---:|---|---|---|---|
| 0x1A7 | u8 | `airborne_flag_reserved_0x1A7` | verified | 无 `+0x1A7` 访存；0x1A8 ptr32 前的对齐 padding；40/40 与 96 capture cells 全 0 |
| 0x1FC | u32 | `lap_count` | inferred | sub_4448D0:108 init 0；sub_44DEF0 圈线 wrap 时递增；sub_52B400 复制到 lap_index；sub_44E0D0 进度用 `N*0x1FC+node` |
| 0x200 | u32 | `lap_wrap_balance` | inferred | sub_4448D0:109 init 1；sub_44DEF0 反向 wrap +1、正向 wrap 非零 −1；有效圈数=`0x1FC−0x200`；>0 时进度为 0 |
| 0x204 | f32 | `road_surface_grip` | inferred | sub_502370:64 由 `dword_5C0820[road_surface_code]` 重载（1.0/1.0/0.75/0.8/0.98/0.8/0.75/0.95）；sub_500AD0:202 要求 ≥0.95 |
| 0x228 | u32 | `prev_road_node_reserved_0x228` | verified | 无 `+0x228]` racer 访存（仅 sub_588CE0 的 esp 栈槽）；40/40 与 96 capture cells 全 0 |

### collision_event_code 家族（证据刷新，不改计数）

- 32-bit 分解：高位 `code & 0xEFFF0000` = 事件家族，低字节 = 子码（sub_449B30:33-34；
  sub_44C430:78-79,200-292）。已知家族：0x10000、0x30000（sub_4F3E40:31=0x30001 road-loss）、
  0x40000（**surface**，0x40000|surface_class）、0x50000（car-to-car，0x50005）、
  0x60000（wall/effect，0x60009/0x6000A/0x6000B）。
- **0x40004 写路径**：sub_45E2B0:27-28 在 `(signed char)*(racer+0x1D4)<0`（原始 surface byte
  0x83=131）时调用 sub_45CF20；sub_45CF20:282-284 取 VRoad 记录 +80/+81 的 surface class，
  0 或 ≥8 则回退 4，写 `class | 0x40000`。因此 0x40004 是 `0x40000|surface_class`，
  低字节 4 是 surface 类/回退值，不是任意 event id。
- **Round676 probe**：400 条存储行（总 1095，cap）中 0x40004 ×386（全 racer0，129 ticks，
  838..1482，strength 0.03714..25.03661，max@1322）；0x50005 ×14，仅 tick1000
  （racer4 0x6648e8↔racer5 0x6653bc）与 tick1378（racer3 0x663e14↔racer4 0x6648e8），
  `collision_other_racer_ptr` 双向互指，per-side strength 2.2417/2.6984 与 2.1075/2.1918。
  同一 tick 内 sub_44DDD0 enter 与 sub_44BB90 enter/leave 三处读数一致（0x44DDD0:26 末尾清零），
  3 行/tick；tick 边界快照全 0。15 个旧 bc 测试中的累计计数改为
  519/2666/106/11 与 658/3374/134/18。
- 剩余 Racer gap 11 个：`0x7..0x8(1)、0x28..0x34(12)、0x2B4..0x2BC(8)、0x2C0..0x2D0(16)、
  0x44F..0x450(1)、0x4F0..0x4F4(4)、0x4F8..0x500(8)、0x504..0x50C(8)、0x5E0..0x5E4(4)、
  0x5F0..0x5F4(4)、0x6BC..0x6E4(40)`。


### 合并后测试/文档

- 17 个测试文件按并集更新：Racer 534/2718/54/9，全 layout 680/3454/54/9，max gap 16，gap 列表 9 项；
  round664/665 的 gap 索引由 7/8/9 改 4/5/6；round675 的 still 列表只剩 0x5E0/0x5F0；
  round674/674_localacc 断言 0x6BC/0x6E4 已 closed；round676/677 的 gap 列表按并集重写。
- 两边的字段都在 yaml（Racer 534 fields）与 goldens（534/68/19/25 keys）；
  `test_racer_round677_fields.py` 保留 collision 的 5-field 测试，
  s1-gap677 的 3 个测试移到 `test_racer_round677_gap_fields.py`。
- `docs/DUMP_COVERAGE.md` / `docs/DUMP_UNKNOWN_GAPS.md` 顶部同时保留 collision 与 gap
  两个 Round677 分支配额，合并计数以本顶部块为准。

## Round678（s1-gap678）：Racer gap 清零

- 9 个剩余 gap → 0：`0x7..0x8`、`0x2B4..0x2BC`、`0x2C0..0x2D0`、`0x44F..0x450`、`0x4F0..0x4F4`、
  `0x4F8..0x500`、`0x504..0x50C`、`0x5E0..0x5E4`、`0x5F0..0x5F4` 共 54 B / 18 fields。
- 6 inferred：`road_recovery_gate_flag`(0x7)、`lap_marker_counter`(0x2B4)、
  `lap_max_speed_excess_accumulator`(0x2B8)、`throttle_cut_state_word`(0x2CC)、`reverse_gear_flag`(0x44F)、
  `lane_speed_random_addend`(0x5E0)。
- 12 verified reserved/reset-only：0x2C0/0x2C4/0x2C8（chopper 对象访问，不是 Racer）、0x4F0、0x4F8、0x4FC、
  0x504、0x505、0x506、0x507、0x508、0x5F0。
- 48/48 racers（pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2/pause ×8）这些字节全部为 0；
  dialog dump 的 racer 表为空（dword_661A88=0）。
- 仍建议的运行时复核：`road_recovery_gate_flag` 写 1 的指令未找到（watch racer+7 的写者）；
  `throttle_cut_state_word` 写 2 的路径未找到（watch racer+0x2CC 的写者）。
- 完整表/证据见 `docs/DUMP_COVERAGE.md` 的 Round678 小节；回归 `test_racer_round678_fields.py`。
