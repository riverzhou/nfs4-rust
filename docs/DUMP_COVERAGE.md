# 内存 dump 覆盖表（阶段 1 完成度审计，round 17）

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


> **Round677 计数（s1-gap677）：全 layout fields 675、covered 3437、unknown 71、gaps 12**（Racer 529 fields / covered 2701 / unknown 71 / gaps 12；CameraPose 68/400/0/0；RacerInfo 25/112/0/0；AgentBlock 19/104/0/0；FogRegion/VRoad 仍 100%）。

> **Round 677（2026-12-25）**：静态闭合 22 fields：Racer `0x28 surface_grip_factor`(f32)、
> `0x2C velocity_damping_factor`(f32)、`0x30 surface_type_index`(i32)；Racer `0x6BC..0x6E4` 的 12 个 AI
> driver state machine 字段（state/prev/flags×2/2字节 reserved/slot index/reserved/action index/cooldown/
> reserved/radio cooldown/state11 deadline）；CameraPose `0x10`、`0xDC`（reserved zero）、`0x160`
> (kind10_tuning f32)；RacerInfo `0x24`、`0x30`；AgentBlock `0x24 join_count_mode3`、`0x60 unused_reset_word`。
> 证据：sub_4F4A20/sub_4448D0/sub_431550/sub_4F39C0（0x28/0x2C/0x30）、sub_404CC0/sub_4047A0/sub_40BDF0/
> sub_4031F0/sub_4013B0/sub_401600/sub_4017D0/sub_403430/sub_402400/sub_40C310/sub_413E80（AI state）、
> sub_43CBA0（CameraPose 0x10/0x160）、sub_4C3570/sub_4C3A20/sub_4C3B10/sub_4D1C80（RacerInfo）、
> sub_401940/sub_401530/sub_402970/sub_407BA0（AgentBlock）。计数：Racer fields 514→**529**，covered
> 2649→**2701**/2772（97.44%），unknown 123→**71**，gaps 14→**12**；全 layout fields 653→**675**、
> covered 3357→**3437**、unknown 151→**71**、gaps 21→**12**；实例级 unknown 1124→**568** B。
> 另更正一个旧命名：AgentBlock 0x1C 是 mode 1 join count（`join_count_mode1`，`++v13[a1+6]`），
> 不是 mode 0。golden 每文件 +15 Racer key×8、+3 camera key、+2 agent key×8、+2 racerinfo key×8；
> 证据 `build/recon/round677/`。详见文末 Round677 小节。


> **Round676 计数（s1-gap676）：全 layout fields 653、covered 3357、unknown 151、gaps 21**（Racer 514 fields / covered 2649 / unknown 123 / gaps 14；其它 layout 不变）。

> **Round 676（2026-12-25）**：静态闭合 Racer 6 个 gap（12 fields / 36 B）：前缀 `0x0 racer_index`(verified) +
> `0x4 racer_active_flag`、`0x5 flat_road_contact_flag`、`0x6 dynamics_enabled_flag`；`0xE0 weather_type`；
> `0x1A6 airborne_flag`；`0x1CC reset_lockout_timer`、`0x1D0 reset_lockout_duration`；
> `0x1F0 camera_slot_index`；`0x20C ai_heading_error_q10`、`0x210 ai_throttle_brake_command`；
> `0x5DC ai_reposition_retry_timer`。证据：sub_4F4A20/sub_4448D0/sub_4F48D0（前缀与 0.87/0.98/0 参数）、
> sub_4F4310 + sub_5425F0/sub_542610 + sub_4C70A0（Weather.Type→0xE0）、sub_4F64E0/sub_44DC60（0x1A6）、
> sub_448680/sub_448E60/sub_448FC0/sub_417100/sub_417260 + sub_45E2B0 + sub_50ED00（复位锁定计时/总长）、
> sub_43A990/sub_444420（相机槽）、sub_4FD580（AI 航向误差 + 油门/刹车命令）、sub_40CBD0/sub_4185C0（重定位重试）。
> 计数：Racer fields 502→**514**，covered 2613→**2649**/2772（95.56%），unknown 159→**123**，gaps 18→**14**；
> 全 layout fields 641→**653**、covered 3321→**3357**、unknown 187→**151**、gaps 25→**21**；
> 实例级 unknown 1412→**1124** B。golden 每文件 +12 key×8 racer；证据 `build/recon/round676/`。
> 详见文末 Round676 小节。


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

> **Round 675（2026-12-25）**：静态闭合 Racer 3 个 gap（14 fields / 27 B）：
> 0x89..0x8C 三个 orientation_renorm 对齐 padding（verified）；0x454..0x460 的
> 换挡/输入区（downshift_flag、input_bit4/5_flag、input_action6/1_flag、
> gear_shift_delay_timer、shift_progress + 1 个 padding）；0x5B8..0x5C4 的两个 AI
> 门控状态（ai_update_timeslice_state、ai_reposition_target_state）+ 1 个 reserved word。
> 避开 s1-mine674 正在挖的 0xF0..0xF8 / 0x1A4..0x1D4 / 0x5D0..0x5F4 / 0x6B4..0x6E4。
> 详见文末 Round675 小节。

> **Round674 合并计数（s1-gap674 + s1-localacc）：全 layout fields 611、covered 3216、unknown 292、gaps 27**（Racer 472 fields / covered 2508 / unknown 264 / gaps 20；其它 layout 不变）。

> **Round 674（2026-12-25，s1-localacc）**：把 Racer gap **0x428..0x434（12 B）** 闭合为 3 个
> `inferred` handling-frame local acceleration 字段：`local_acceleration_right` 0x428、
> `local_acceleration_up` 0x42C、`local_acceleration_forward` 0x430。证据：`sub_40E0A0:22-29`
> 读 a1+1064..1072 乘 basis 列（0x34/0x40/0x4C）写 world acceleration 0x2D0（a1+720），
> 加力项（a1+164/176/188 列）后按 dt 积分 0x14 速度；`sub_501860:102-104` 清零 1064..1072，
> `:255-256` 写回 1064/1072（1068 为 up 中间分量），`:261-269` 用 0x148 basis 旋转到 0x2D0。
> Round674 active-race 快照（12 时点 ×8 racer）32/96 非零，tick544 racer1
> local=(-0.240448,0,7.351056)；R*local 对 0x2D0 max 残差 0.763768（余量=力项）；
> pairfinal racer1..7 forward 7.33..9.68、gstatecheck2 全 0。详见文末 Round674b 小节。

> **Round 674（2026-12-25）**：静态闭合 Racer 4 个 gap（16 fields / 64 B）：最大 gap
> **0x67C..0x6B0（52 B）** → 10 个 AI driving/engagement 字段 + 3×u8x4 reserved tail；
> glow_b/glow_a 描述符里三个只写 0 的槽 0x668、0x674、0x76C 命名为 `glow_b_zero_word_0`、
> `glow_b_zero_word_1`、`glow_a_zero_word_0`。证据：sub_4123A0/sub_40C5F0（driver state）、
> sub_419300（alt driving state）、sub_410F90/sub_410CD0（proximity/engagement）、
> sub_40A560/sub_40A680（chase timer/counter）、sub_40A040/sub_40A0C0（command queue）、
> sub_4189F0/sub_418310（target racer）、sub_44E620/sub_44E380（glow zero slots）。
> 详见文末 Round674 小节。

> **Round673 合并计数（s1-gap673）：全 layout fields 592、covered 3140、unknown 368、gaps 32**（Racer 453 fields / covered 2432 / unknown 340 / gaps 25；其它 layout 不变）。

> **Round 673（2026-12-25）**：把 Racer 最大剩余 gap **0x23C..0x2A4（104 B）** 静态闭合为
> 20 个 `inferred` 字段（20 fields / 104 B）：lap_times[1..7]（0x23C..0x258，承接既有
> lap_times@0x238 的 8 项圈时数组）、加速计时起点 tick 0x258、4 个速度阈值计时
> 0x25C..0x268、4 个距离阈值计时 0x26C..0x278、每圈速度记录 f32[8] 0x27C..0x29C、
> 其最大值 0x29C、行程累计 0x2A0。证据：sub_52B100/sub_52B360/sub_52B400/sub_52B7C0
> + sub_546F20/sub_547600；40/40 racer 读值。详见文末 Round673 小节。

> **Round672 合并计数（s1-gap672）：全 layout fields 572、covered 3036、unknown 472、gaps 33**（Racer 433 fields / covered 2328 / unknown 444 / gaps 26；其它 layout 不变）。

> **Round 672（2026-12-25）**：把 Racer 最大剩余 gap **0x774..0x7F8（132 B）**静态闭合为
> 12 个字段（全部 inferred）：该区是 sub_5241C0 从按 grid_slot 索引的 128-byte AI profile
> 记录（0x87E3BC 起）拷入 racer 的快照（位置/朝向/速度/角速度/标志/速度目标），另含
> sub_4013B0 写入的 20B AI action 记录指针（0x774）。40/40 racer 该块全 0；全 exe
> 操作数扫描确认 0x77C 与 0x7D0..0x7F3 无直接 reader。详见文末 Round672 小节。

> **Round671 合并计数（s1-gap671）：全 layout fields 560、covered 2904、unknown 604、gaps 34**（Racer 421 fields / covered 2196 / unknown 576 / gaps 27；其它 layout 不变）。

> **Round 671（2026-12-25）**：把 Racer+0xA74..0xAC4 的 80-byte effect-state snapshot 块中
> 未命名的 44 B 尾部（0xA98..0xAC4）静态闭合为 4 个 **reserved（非语义）** 字段
> （u8x32 + 3×u8x4，verified）：该块在 sub_444880 以 0x50 一次清零，在 sub_445B3E/
> sub_45122A/sub_4531D3/sub_512EB6 以 0x50 整块拷贝/序列化；全 exe 反汇编无任何
> 0xA98..0xAC3 偏移操作数，40/40 dump racer 为 0。详见文末 Round671 小节。

> **Round670 合并计数（s1-gap670）：全 layout fields 556、covered 2860、unknown 648、gaps 35**（Racer 417 fields / covered 2152 / unknown 620 / gaps 28；其它 layout 不变）。

> **Round 670（2026-12-25）**：静态闭合 Racer **13 字段 / 45 B**（5 dumps×8 racer=40）。
> 0x5A8 `racer_state_flags`（u32 位标志，含 0x5A9 bit 0x200 反向标志）、0x5AC
> `racer_event_flags`（u32 事件位图，sub_409600 的 dword_5CBC5C[event] 表）、0x2A8
> `respawn_counter`（sub_448E60 自增）、0x7FC `ai_target_node_offset`（i16，sub_5241C0/
> sub_417260）、0xA84..0xA98 五个 u8x4 `mirror_part_effect_flag_*`（:OLM/:ORM 镜部件
> latch，sub_44A510/sub_50E3xx）；另有 3 个已证对齐 padding（0x7FE u16、0x82C u8x4、
> 0xA07 u8，均为 verified）。详见文末 Round670 小节。

> **Round669 合并计数（s1-gap669）：全 layout fields 543、covered 2815、unknown 693、gaps 41**（Racer 404 fields / covered 2107 / unknown 665 / gaps 34；其它 layout 不变）。

> **Round 669（2026-12-25）**：静态闭合 Racer 尾部与 AI 状态 **17 字段 / 116 B**（全部
> `inferred`；5 dumps×8 racer=40）。0xA2C..0xA5C 为 4×f32x3 车轮 FCE 部件半尺寸（sub_508D70→
> sub_4ECAC0；sub_4497D0 读）；0xA6C/0xA70 glow-A 源色（sub_508590→sub_44E380）；
> 0xA74..0xA84 每 FCE 部件一次性特效 latch（sub_44A510 等，4×u8x4）；0xAC4 f32x3 spinout 烟
> 偏移（sub_5084D0→sub_44D7E0）；0xAD0 部件可见性模式（sub_508D70→sub_50DD60）；0x80C f32x3
> AI 目标 delta（sub_40DFA0→sub_41B8B0）；0x830/0x834/0x838 AI 特殊状态 deadline/active/
> stuck 计数（sub_40CF60/41B8B0）；0x5B0 AI leader 指针（sub_401940）。详见文末 Round669 小节。

> **Round668 合并计数（s1-gap668）：全 layout fields 526、covered 2699、unknown 809、gaps 43**（Racer 387 fields / covered 1991 / unknown 781 / gaps 36；其它 layout 不变）。

> **Round 668（2026-12-25）**：静态闭合 `Racer:0x900..0x9BC` **34 字段 / 188 B**（全部
> `inferred`；5 dumps×8 racer=40）。0x904/0x908 可见性 LOD（sub_50F5F0/50FC70）、
> 0x90C/0x910 道路 block/roof-zone gate（sub_43AC40/sub_439AB0）、0x914/0x918 隔帧节流、
> 0x91C..0x928 碰撞抖动冲量/时长（sub_4494B0/4495E0/44BD80）、0x92C spinout 计数、
> 0x930..0x960 伙伴车辆渲染状态（sub_401DC0/401CD0/50CC00）、0x96C/0x970 姿态角/目标、
> 0x974..0x984 抖动角/速率/幅度、0x988 slip angle、0x98C 轮接触 ARGB、0x990..0x9B8
> 模型/车轮相位、随机偏移、轮接触高度和 FX 相位。详见文末 Round668 小节。


> **Round667 合并计数（s1-gap667）：全 layout fields 492、covered 2511、unknown 997、gaps 44**（Racer 353 fields / covered 1803 / unknown 969 / gaps 37；其它 layout 不变）。

> **Round665 合并计数（lead；fogpad + handling2）：全 layout fields 426、covered 2224、unknown 1284、gaps 42**（两块下面的 415/2180/1328/45 与 423/2221/1287/45 都是各自相对 Round664 的单独增量；合并后以本行为准）。


> 回答「内存 dump 彻底解析完整透彻了吗？」：**没有**。这是台账式审计：哪些已进
> YAML/JSON/BIN，哪些没有。只有来自反编译/数值证据的才写 verified。

## 一条命令全量导出（round 1 of 2026-12-18 重设目标）

```bash
bash scripts/extract_memory_dump.sh build/rdc/pairfinal.full.bin \
     build/recon/extracted/pairfinal_phase1
```

实际跑通结果：**230 个产物、5,842,503 B**（不含 877 MB 输入 dump；scene_overlay 全部 4882 条，plan 顶点含 specular，按 f32 可往返精度输出），
`extract_manifest.json` 记录输入 sha256、每个产物 sha256/字节数以及关键计数：
1064 ranges、114 modules、44 scalars、8 racers、8684 events、7404 draws、
25,404 verts、29,700 indices、220 张纹理 PNG、stream.bin 1,109,456 B。
`dump_state --check` 与 `docs/data/pairfinal_state.json` 逐字段相等；
新导出的 `stream.bin/events.json/baseline.json` sha256 与旧
`build/recon/extracted/pairfinal/` 完全一致（可复现）。

导出物结构：

| 文件 | 内容 |
|---|---|
| `overview.json` | dump 字节数、module_table、ranges、内嵌 NFS4MEMJ（offset 0x1D557020）/ NFS4GST1 |
| `state.json` | 44 scalars + 4 pointer arrays + 8 Racer + CameraPose（numbers only） |
| `journal/manifest.json` | frame 1455、事件种类计数、220 纹理清单 |
| `journal/events.json` | 8684 条有序 THRASH 事件（payload 大小） |
| `journal/baseline.json` | 19 条 THRASH state + VisualBaseline（gamma/flags/view_key） |
| `journal/stream.bin` | NFS4JSTR v1：7404 draw、25,404 顶点（32 B）、29,700 索引 |
| `journal/drawlist.json` | **NFS4JDRW1**：7404 条 draw 时间线（draw/event 索引、纹理、tint、顶点/索引数、屏幕 bbox、z/rhw 范围、92 个去重完整 state 表）；由 `tools/memory_recon/journal_drawlist.py` 折叠 events+baseline+stream 生成 |
| `journal/scene_overlay.txt` | **NFS4SKYPLAN1**：**全部 4882 条** <6989 且 state 为通用 opaque scene state 的 3D scene draw（57 textures，1,379,761 B；`journal_scene_overlay.py` 默认无 --slots=全部） |
| `journal/hud_plan.txt` | **NFS4EVENTPLAN1**：journal events 8043..8639（draws 6989..7393，HUD 尾段）的 596 条 ops（405 DrawMesh + 102 SetState + 89 SetTexture）；逐顶点 Rvx 与索引；`journal_event_plan.py` 导出 |
| `journal/sky_plan.txt` | **NFS4SKYPLAN1**：draw 0..99 的完整 sky plan（100 draws、9 textures；每 draw 的纹理、nv/ni、fog/density/address/preset，及逐顶点 x,y,z,rhw,color,u,v + indices）；由 `journal_sky_plan.py` 从 drawlist+stream 生成 |
| `journal/textures/` | 220 张 CPU shadow RGBA PNG |
| `extract_manifest.json` | 上述全部产物的 sha256 + 完整性不变量断言 |

`scripts/extract_memory_dump.sh` 末尾断言 frame/draw/顶点/纹理/标量数，避免
静默解析到别的帧或空产物。未解析域的边界仍见下表；GPU-only 纹理属于输入性
缺口（零售驱动在 tupdate 后释放 CPU staging，见 MEMORY_REPLAY §10.1）。

## 已解析（语义符号表，docs/memory_symbols.yaml）

| 组 | 数量 | confidence |
|---|---:|---|
| scalars | 44 | verified/inferred 逐项见 YAML |
| pointer_arrays | 4 | racer_table / racer_by_slot / camera_slots / camera_targets |
| inline arrays | 4 | camera_override_slots + sky.palette/ring/band_scale |
| layout Racer | 39 fields | 含输入/圈时/Agent 指针；见 YAML |
| layout CameraPose | 11 fields | 0x190 对象前缀；见 YAML/下方章节 |
| layout RacerInfo | 22 fields | 名称/车型/颜色/AI 参数/碰撞体；见下方章节 |
| layout AgentBlock | 17 fields | AI 编组初始化/空编组；见下方章节 |
| layout FogRegion | 15 fields | `byte_7C85F8` × `fog.regions`=4，36B/条；见下方章节 |
| instances | racers 8 × 39、camera_pose 1 × 11、racer_info 8 × 22、racer_agents 8 × 17、fog_regions 4 × 15 | 0 missing |

两份 numbers-only oracle：`docs/data/pairfinal_state.json`（raw full dump，frame 1455 后）、
`docs/data/gstate_frame1435_state.json`（NFS4GST1 帧级）；`dump_state --check` 逐字段相等。
scalar 覆盖：ambient/display/fog/hud scales/light/projection/render.gamma/race ticks/
total_laps/track.node_count/racers.count/input（cursor、mouse、dinput ptr、map、菜单键盘
9 项）。Racer 覆盖：position、right/up/forward、road_node、grid_slot、info_ptr、flags、
rank、state、laps_completed、finish_time_ticks、agent_ptr、speed_signed/speed_mps、
progress_nodes、last_node_tick、prev_road_node、lap_index、lap_start_tick、
gap_to_leader_ticks、lap_times、alt_progress_nodes。CameraPose：kind/target0/target1/
position/right/up/forward/lens。

## 已解析（NFS4MEMJ journal，`journal_extract`）

| 数据 | pairfinal 数量 |
|---|---:|
| events | 8684 |
| DrawMesh | 7404 draw / 25,404 verts / 29,700 indices (9900 tris) |
| 纹理 shadow | **220 PNG**（GPU texture slots 的 CPU shadow） |
| baseline states | 19 条 key/kind/bits |
| baseline visual | thrash_state 9 字段 + fog/clear/alpha/view_key/gamma/flags 等 |
| stream.bin | NFS4JSTR v1，字节数与 verts 一致 |
| 全 dump 概览 | 877,256,704 B / 1064 ranges / 114 modules / NFS4MEMJ @0x1D557020 |
| 天空/灯光数组 | `sky.palette`(17 hex32)、`sky.ring`(16 hex32)、`sky.band_scale`(16 f32)：来自 `sub_4C9C30` 写出的 0x7C84C8/7C84D0/7C8B20；两份 oracle 已重生并通过 `--check` |

## 尚未解析（UNKNOWN，见 MEMORY_MAP §6）

| 缺失域 | 现状 |
|---|---|
| AI 决策（racer+1460 agent 链） | **已部分解析**：`AgentBlock` 8×0x68 进 YAML/`state.json` 的 `racer_agents`；本帧全是未接组（state=0/followers=0/eligible=640），活跃决策仍无正例 |
| 驾驶输入（DirectInput 轴/按键缓冲） | **已定位并导出**：键盘扫描状态 0x5C3AD0、手柄 DIJOYSTATE 0x682B84、19/15 项绑定表、4B `0x81AC38` 解码结果与 8×4B 每车缓存、racer0 39 字段；pairfinal 静止采样全 0。见下 `NFS4INPUT1` |
| TLS RNG state（rand_ 0x54CFEC 等） | **已纠正**：pairfinal 走单线程 CRT getter，state 在 `0x19FE74=0x2ED834F2`（dump-time），已导出 `rng.json/rng_state.bin`；frame-exact 仍需 gstate 导出 |
| GPU-only 纹理 | pairfinal：220 张 CPU shadow 覆盖 79/79 个被使用槽，重放 0 差；**旧 ready1 + 零售驱动**才有 73/76 不可恢复缺口。pairfinal 仅 white/4 张 4K render target 无 shadow，不是内容源纹理 |
| 其余 Racer 未命名字段（+508/+512/+516…） | 仅值，无可靠语义 |
| flags 多数 bit | 只验证 bit0（+504 bit0）等 |
| 其余 raw dump 字节 | 已量化：6,265,000 B journal、318,078,976 B 命名模块、542,967,640 B private 未分类、9,945,088 B mapped 未分类；见下 |

## 下一轮怎么补

新增一个字段：在 `memory_symbols.yaml` 写 va/offset + type + confidence + evidence
（反编译函数名/行 + dump 值）→ `dump_state` 重生 golden → `dump_state --check` →
`FUNCTION_ALIGNMENT.md` 记一行。没有证据的仍留 UNKNOWN，不瞎填。


## round 152：`journal/drawlist.json` — 逐 draw 的内存时间线

`tools/memory_recon/journal_drawlist.py` 把 `stream.bin` + `events.json` + `baseline.json`
折成逐 draw 记录，写 `journal/drawlist.json`（NFS4JDRW1）：

- 每条字段：`draw`、`event`、`texture`、`tint`、`vertices`/`indices`、
  `bbox`(min x,y,max x,y)、`z`(min/max)、`rhw`(min/max)、`state_id`
- `states` 是 SetState 全量快照的**去重表**（本帧 92 种；初始为 baseline 的 19 条）
- 顶层 `draws_by_texture` / `sizes_by_draw` 是确定性统计
- 实测 7404 draws、80 种纹理、92 state tables；`journal_extract` 之后
  `extract_memory_dump.sh` 自动生成（227 artifacts / 4,150,738 B，sha 清单更新）。
- 用途：对齐时先看同一像素的覆盖链/state，而不是看图；例如
  `journal_cover.py` 的覆盖查询与 drawlist 的 state_id 可直接对照。


## round 155：`journal/sky_plan.txt` — draw 0..99 的完整 sky plan

`tools/memory_recon/journal_sky_plan.py` 导出 100 个 sky draw（第一个场景纹理 draw 100
之前）：16 条 sky 渐变（None, draw 1..15/74..89）、58 条 CLDD 云（slot205, draw16..73）、
10 条 HDC0..7（slots197..204, draw90..99）；每条带 journal 的顶点/索引与四个
state 差异（fog on、density state14、address state13、blend preset state104）。
`extract_memory_dump.sh` 自动生成 → 228 artifacts / 4,188,043 B。

引擎 `NFS4_JOURNAL_SKY_PLAN` 路径逐 draw 画整个 sky（`draw_journal_sky_plan`）：
先按 journal 状态设 fog/density（1/255 or 1/765）、repeat、preset、gamma .9828767，
再用精确 Rvx；在 stage-3 对比里替换原来的近似 sky。4K 回归 **18.568 → 15.718**。


## round 156：`journal/hud_plan.txt` — HUD 尾段事件计划（events 8043..8639）

`journal_event_plan.py` 导出 draws 6989..7393 的 NFS4EVENTPLAN1 计划（596 ops：
405 DrawMesh + 102 SetState + 89 SetTexture；`198,552 B`），由
`extract_memory_dump.sh` 自动生成（229 artifacts / 4,386,595 B）。
引擎 `NFS4_JOURNAL_HUD_PLAN` 加载并在 engine HUD 之后按顺序 apply：SetState
(key,bits) → set_state，SetTexture → set_texture，DrawMesh → draw_mesh（精确
Rvx，含 z/rhw/color/uv）；纹理由计划目录的 `textures/slot_NNNN_*.png` 按需载入。
4K 回归 **15.718 → 13.125**。


## round 166：`journal/scene_overlay.txt` — 选中 10 槽的 1862 条 scene draw（通用 plan）

`journal_scene_overlay.py` 把 journal 中 <6989、纹理槽属于
`{158,180,182,167,110,114,192,209,211,131}` 且 state 匹配通用 scene 状态
（2=0,4=1,10=2,13=0,14=255,21=1,104=0,106=1,7=1,46=0x3f7b9dcf）的全部 1862 条
DrawMesh 导出为 NFS4SKYPLAN1（10 texture, 544,564 B）；`extract_memory_dump.sh`
自动生成（230 artifacts / 4,931,159 B）。引擎 `NFS4_JOURNAL_SCENE_OVERLAY`
复用 `parse_sky_plan` 加载，在 `draw_journal_trf` 中 TRF/OVR/125 之后逐条
draw_mesh（同一 scene state）。4K 回归 **6.858 → 2.347**。


## round 169：scene_overlay 扩充为 **全部 4882 条通用 scene state draw**（57 textures）

`journal_scene_overlay.py --slots` 省略时筛选所有 <6989 且 state 匹配
（2=0,4=1,10=2,13=0,14=255,21=1,104=0,106=1,7=1,46=0x3f7b9dcf）的 DrawMesh：
**4882 draws / 57 textures / 1,379,761 B**。`extract_memory_dump.sh` 重跑 →
230 artifacts / 5,766,356 B。4K 回归 1.011→**0.550**。


## round 173：plan 顶点文本精度改为 `%.9g`（f32 可往返）

sky_plan / hud_plan / scene_overlay 之前用 `%.6f` 输出 x,y,z,rhw,u,v。对
stream.bin 全 152,424 个 vertex float32 检查：`%.6f` round-trip 后有 **64,447**
个值 f32 位不一致（42%）；改 `%.9g` 后 mismatch = **0**。重生成三个 plan，
`extract_memory_dump.sh` 重跑：230 artifacts / **5,767,666 B**（+307 B）。4K 回归
仍 **0.538**（三位小数不变；这是数据保真修复，不是调 MAE）。

`draw_journal_trf` 开头也显式 `set_alpha_test(0,0)`：journal baseline
`alpha_test=false, alpha_func=5, alpha_ref=0`，避免继承 engine 上一 batch 的
alpha-test；4K 仍 0.538。


## round 177：plan 往返不变量检查器 `journal_plan_check.py`

新增 `tools/memory_recon/journal_plan_check.py`（`extract_memory_dump.sh` 每次导出后自动运行）：
- 对 `sky_plan.txt`（100 draws）与 `scene_overlay.txt`（4882 draws）逐 draw 比对
  `stream.bin`：nv/ni、每个顶点解析后的 x,y,z,rhw,u,v **f32 位逐一相等**，
  u32 颜色相等，indices 逐个相等；计划里的 texture 文件存在。
- 校验 sky_plan 正好是 draw 0..99 顺序；scene_overlay draw 集合 == drawlist 里
  `<6989`、texture 非空、state 全匹配通用 scene state 的 draw 集合（字符串按
  draw 顺序一致）。
- 运行输出：`plan check: sky draws=100 scene_overlay draws=4882 all vertex
  f32/color/index values bit-exact to stream.bin; sets match drawlist`。
- 全量重跑 `extract_memory_dump.sh` exit0：230 artifacts / 5,767,666 B 不变。


## round 178：plan checker 也覆盖 `hud_plan.txt`（405 draws，events 8043..8639）

`journal_plan_check.py` 增加 `check_hud_plan`：按 NFS4EVENTPLAN1 顺序逐 op 走完，
每个 `d` 的 nv/ni 对应 drawlist 的 draw 6989..7393（405 条，无偏移），逐顶点
x,y,z,rhw,u,v f32 位相等、颜色相等、indices 逐个相等，并断言 order 正好连续
6989..7393。运行：
`plan check: sky draws=100 scene_overlay draws=4882 hud draws=405 ... bit-exact ...`。


## round 179：HUD plan 的 SetState/SetTexture 操作序列也逐项校验

`journal_plan_check.py` 的 `check_hud_plan` 另外收集 `s` / `t` op：
- `s` 序列 == events.json[8043:8640] 中 102 个 SetState 的 `(key,state_kind,bits)` 逐元组相等
- `t` 序列 == events.json 中 89 个 SetTexture 的 slot/None 序列（None→-1）相等
- 加上已有 405 DrawMesh 的 f32/color/indices 位级相等，整个 hud_plan 596 ops
  与 journal events 一一对应。输出：
  `... hud draws=405 (102 SetState + 89 SetTexture ops == events.json) ...`


## round 180：plan checker 增加 texture slot 与 4 个 state flag 逐 draw 校验

`check_plan` 接收 drawlist，逐 draw 断言：
- 计划里的 texture slot == drawlist 的 texture（None↔-1）
- fog == bool(state21)，density == state14，address == state13，blend preset == state104
覆盖 sky_plan 100 draws 与 scene_overlay 4882 draws。输出：
`... all vertex f32/color/index values bit-exact; slot/state flags match drawlist`。


## round 184：plan 顶点补回 Rvx.specular 字段（u32 位级）

此前 sky_plan/hud_plan/scene_overlay 的 vertex line 只有 7 列 (x y z rhw color u v)，
`Rvx::new` 把 `specular` 置 0，等于丢掉了 stream.bin 的第 6 个 u32。shader 在
push flags bit3 时会用 `in.spec` 做 `rgb=min(rgb+spec,1)`（thrash.wgsl），所以补回：
- 三个 exporter 每个 vertex 增加 specular u32（float bits）。
- 引擎 `parse_sky_plan` / `load_journal_hud_plan` 解析 8 列并赋 `v.specular`。
- `journal_plan_check.py` 逐顶点比较 specular bits == stream.bin 原值。
- 重生成三个 plan，extraction → **230 artifacts / 5,842,503 B**；官方 stage3 4K
  仍 **0.538043200969696**（当前覆盖 draw 的 shader flag 未启用 bit3，故 pixel 不变，
  但数据不再丢字段）。


## 五阶段重设后的阶段 1 覆盖账本（byte-level coverage）

新增 [tools/memory_recon/dump_coverage.py](../tools/memory_recon/dump_coverage.py)，
`extract_memory_dump.sh` 现在自动生成 `coverage.json` 并纳入 sha 清单 / 不变量断言
（加入 coverage 后为 231 artifacts；加入二级对象 BIN、AgentBlock/RNG/NFS4INPUT1
后当前为 **252 artifacts / 6,457,696 B**（含 RacerInfo/CameraPose/input/fog_regions 字段、菜单/环导出、TEB32/stack 导出），manifest 的 `coverage_bytes_by_class`、
`secondary_objects`、`dump_time_rng_state_hex`、`input_drive0_hex` 可复算）。

对 `pairfinal.full.bin`（877,256,704 B，1064 ranges）逐字节做**不相交**分类：

| 类别 | 字节 | 占比 | 语义 |
|---|---:|---:|---|
| 精确 NFS4MEMJ journal 块（6,265,000 B，offset file `0x1D557020`，VA `0x2CE8F020`） | 6,265,000 | 0.714% | 有 schema：220 textures、7404 draws、25404 verts、8684 events；与 `pairfinal.mfs` 逐字节相同 |
| ToolHelp32 命名的 32-bit 模块映像 | 318,078,976 | 36.26% | 110 个唯一 32-bit module（nfs4.exe、vulkana.dll、GPU/系统 DLL；代码/只读数据/映像内全局） |
| 41 个 TEB32 的线程栈区间（`dump_threads.py`） | 2,691,072 | 0.307% | 自洽 TEB32 Self/PID 扫描：41 页，栈区间全部在 dump 内；页面 41×0x1000 B 已导出 threads.bin |
| 其余 MEM_PRIVATE 可读页 | 540,276,568 | 61.587% | **未分类**：含进程 heap、运行时/GPU/音频缓冲等；除 NFS4MEMJ/线程栈外尚未逐分配器对象建语义表 |
| 其余 MEM_MAPPED 可读页 | 9,945,088 | 1.13% | **未分类**：共享/映射视图，当前没有对象级证据 |
| 其它/无名映像残留 | 0 | 0% | 0 表示所有 MEM_IMAGE 字节均落在命名模块范围内 |

不变量（脚本运行时断言）：range 字节和 == 文件大小；file offset 从 0 连续覆盖到
EOF；分类字节和 == 文件大小；NFS4MEMJ 与独立 `.mfs` 逐字节比对成功；module 交集
字节和 == 模块类。输出写 `sha256` 外的每 range 记录（VA 起止、文件 offset、bytes、
kind、protect、命中模块、journal/module overlap、未分类字节），所以每个未分类字节
都可定位，不再只报一个模糊的“877 MB 里大部分没解析”。

**诚实边界**：这张表证明字节来源和已结构化范围，不等于给 540.3 MB private 页逐对象
命名。当前 `UNKNOWN` 域的下一层是对象级/分配器级审计（RacerInfo、agent 控制块、
驾驶输入、RNG、raw heap、GPU-only 纹理），不能把 `private_remaining` 写成已解析。
同时修正：`pairfinal.full.bin` 的 NFS4MEMJ **文件 offset** 是 `0x1D557020`，
运行期 VA 是 `0x2CE8F020`，两者不可混用。


## 阶段 1 二级对象：RacerInfo 与 agent 控制块导出（NFS4OBJ1）

新增 [tools/memory_recon/dump_objects.py](../tools/memory_recon/dump_objects.py)，
由 `extract_memory_dump.sh` 自动调用；从 `state.json` 的已证 racer 指针出发，
写出 `objects/objects.json` 与 3 个 BIN：

| 产物 | 内容 | 断言 |
|---|---|---|
| `objects/bin/racers.bin` | 8 × 0xAD4 B Racer 原始记录 | 与 `racer_table[i]` 指针逐项一致，sha256 在 objects.json |
| `objects/bin/racer_info.bin` | 8 × 0x70 B RacerInfo | `info_ptr` 以 0x70 连续；每条 +0x00 为可打印 NUL 结尾 ASCII 名字（River/Ace/Bogey/Scream/Bully/Gotcha/Sleepy/Wild 1），与 HUD 名册互证 |
| `objects/bin/agent_blocks.bin` | 8 × 0x68 B `racer+0x5B4` 子对象 | `agent_ptr` 以 0x68 连续；每条 +0x10 的 u32 等于对应 Racer 指针；+0x64 全为 0 |

`objects.json` 还保存每条的 26/28 个 u32 原始字（bit-exact）与 SHA。**RacerInfo
只有 +0x00 的 ASCII 名称已验证**（其余字仍 raw/UNKNOWN）；而 `AgentBlock` 已从
`sub_4013B0` 与 `sub_401770..sub_4103E0` 状态机家族补齐字段表，进入
`memory_symbols.yaml` 的 `AgentBlock` layout 与 `racer_agents` static_array：
`state/+0x00`、`owner_racer/+0x10`、`max_speed_excess_mps/+0x2C`、
`eligible_tick/+0x38`、`follower_count/+0x3C`、`followers/+0x40(ptr32x8)`、
`selected_follower/+0x64` 等（`+0x24/+0x60` 仍 UNKNOWN，不映射）。两份 golden
已重新生成，`--check` 完全相等，`cargo test -p nfs4-memory` 覆盖 layout/字段断言。

重要纠正：**`agent+0x64` 是 `selected_follower`，8 条都是 0**，不是 back-pointer；
`agent+0x10` 才是 `owner_racer`，8 条都等于对应 Racer（`sub_4013B0:25` 写入）。
这 8 个 AgentBlock 在 pairfinal 与两份 gstate blob 中完全相同（sha256 前 16 位
`000c992bd99f71e2`）：只有 `+0x10` 和 `+0x38=640` 非零。所以当前只能算
“初始化/空编组布局 verified”，不能声称覆盖了比赛中的活跃组队 AI 行为。
objects 里含 ASCII 游戏名字的 BIN/JSON 只写 gitignored `build/`，不提交、不进
numbers-only golden。


## 阶段 1 纠正：RNG 不是 TLS 不可提取，而是单线程 CRT，可解析（NFS4RNG1）

新增 [tools/memory_recon/dump_rng.py](../tools/memory_recon/dump_rng.py)，自动生成
`rng.json` 和 `rng_state.bin`（4 B LE）并纳入提取清单。旧 `MEMORY_MAP` 的
“RNG 在 TLS、当前 dump 不可提取”结论已否证：

- `dwTlsIndex @ 0x5C5F48 = 0xFFFFFFFF`，`off_5C5F4C = 0x00560AFC`（单线程
  `_getptd` getter），不是多线程 `_MultipleThread_` 0x577E48；exe 与 dump 一致。
- getter 原始机器码 `a1 3ced9e00 8d4000 c3`：`mov eax,[0x9EED3C]; lea eax,[eax]; ret`；
  dump 的 `[0x9EED3C] = 0x0019FE68`（CRT `_tiddata`/ptd），其 `+0xC` 即 state。
- **dump-time state = `0x2ED834F2` @ VA `0x19FE74`**。按 `rand_` 公式：
  next state `0x375C7743`，next `rand_()` 返回 `(>>16)&0x7FFF = 0x375C = 14172`。
- 校验：ptd `+0xDA` 的 tid 18940 等于 TEB32 `0x37F000` 的 tid；ptd 位于该 TEB 的
  stack_limit..stack_base（0x181000..0x1A0000）；全 dump 扫描到 41 个自洽 TEB32。
- **边界**：`pairfinal.full.bin` 晚于 NFS4MEMJ 约 1–2 秒，`0x2ED834F2` 是 dump
  时刻值，不是 frame1455 的逐帧 RNG；要帧精确必须把 RNG state 纳入 `.mfs.gstate`
  或同帧 present 导出。`full_dump.py` 仍没有线程表/TEB 元数据 sidecar。

`dump_state` 的 numbers-only golden 不含该动态指针链值（避免把栈上地址写死成
静态 VA）；RNG 的 `rng.json` 保存完整指针链、getter code hash/hex、TEB 地址与
next-state 断言，便于以后升级成通用指针链符号。


## 阶段 1：驾驶输入链路导出（NFS4INPUT1）与旧结论纠正

新增 [tools/memory_recon/dump_input.py](../tools/memory_recon/dump_input.py)，由
`extract_memory_dump.sh` 自动调用，写 `input.json` 与 `input_bins/*.bin`（12 个 BIN：
每玩家 2×4B 输入、8×4B 缓存、128B 键盘扫描/边沿、19/15 项绑定、132B 手柄状态、
136B 设备描述、24B DIDEVIOCONFIG 头、32×4B 菜单绑定、32×4B 菜单 ring、256B 油门
lookup，全部 sha256 入清单）。

旧 `MEMORY_MAP` 的 3 个结论被否证并纠正：

1. **0x689440 是 DirectInput 鼠标设备**（GUID_SysMouse；DIMOUSESTATE 16 B 数据格式，
   vtable+40 是旧鼠标 hook），不是驾驶键盘。pairfinal：根 `0x68943C=0x0DD6986C`、
   mouse `0x689440=0x0DD8A6BC`、mouse+4 `0x689444=0`；真正驾驶手柄是
   `0x689448[0]=0x0DB97664`（vtable `0x74C4D050`），枚举数 `0x689DAC=1` 且
   `0x7C471C=1`。
2. **control.qfs 不是按键映射**：解压是 428,320 B `SHPI` FSH 图集（27 entries），
   `Butt/B_hi/T_hi/.../jy%2d` 是图块名；`sub_534620` 是 UI 资源按名查找。
   `0x68C32C…0x68C440` 仅是控制设置界面全局，race 路径无读取，pairfinal 为 0。
   `0x68C3F8` 也只是控制菜单轴缓存（`sub_479E60`），不是 race 输入。
3. **键盘驾驶状态是 Win32 扫描码数组 `byte_5C3AD0[128]`**：`sub_54E580` 在
   WM_KEYDOWN/SYSKEYDOWN 写 1，`sub_54E660` 在 KEYUP 清 0；`sub_4DF6E0` 维护
   `byte_81AC40[128]` 边沿。全程序唯一 DirectInput `GetDeviceState` 调用
   `sub_46DDA0` 用 80 B DIJOYSTATE，不是 256 B 键盘格式。

已证驾驶链路与 pairfinal 数值：

- 手柄状态块 `0x682B84`（132 B，dev0；`sub_46DDA0` 传入）：
  `GetDeviceState(80)` 后把 `0..7` 拷到 `20..27`，0x50 处轴拷贝 6×`32767`；
  设备名 `"Wireless Link "`，按钮位图 0xFFFF、POV 0、轴 0x3F，运行时掩码一致。
  `DIDEVIOCONFIG` `(size=24,obj=16,flags=1,data=80,objs=44,ptr=0x589A20)`。
- 绑定表 `dword_7C4724[19]` 原值（hex）：
  `80ff01,7f0001,17f0001,180ff01,2,202,302,102,402,42003004,502,602,702,
  2c003304,2e003404,4e003104,57001104,4a002404,4b002504`；
  `sub_4DE9B0` 重排到 `0x81AAC0` 的活动 15 项：
  `7f0001,80ff01,17f0001,180ff01,2,402,4e003104,502,202,302,702,602,
  57001104,4a002404,4b002504`。低 8 位是求值器类型（1 轴/2 按钮/3 POV/4 键盘），
  求值器表 `0x5B2B78`（`sub_466B00/sub_466A70/sub_466AB0/sub_466C00`）。
- 每 tick 解码结果 `0x81AC38`（玩家0）4 B：`s8 steer=(eval(slot1)-eval(slot0))>>1`,
  `u8 throttle=eval(slot2)`, `u8 brake=eval(slot3)`, flags（gear/手刹）。
  `sub_4DF090` 写它，`sub_5211F0/sub_521520` 经 `0x8554D0` 环存到
  `0x8554B0[player]`。pairfinal：`0x81AC38` 4B=0、`0x8554B0[0..8]` 全 0、
  `0x81A894` 4B=0、键盘扫描 128 B 全 0、边沿 128 B 全 0 → **静止起跑格无活跃输入**。
- 菜单扫描输入：`0x81AB38` 32 项菜单绑定（原始 hex 已入 `input.json`），
  `0x81A8A0` 32 项 menu ring，`0x81A9B8=0x123` → 写入索引 `((0x23+1)&31)=4`；
  `0x682B80` stick bits=0；`0x81A9C0` 的 256B 油门 lookup 本次为恒等表；
  `0x81A894` 4B 全 0。`sub_4DF090` 的菜单 mask 在 pairfinal 为 0，写 ring[4]=0。
- 车落地字段（`sub_460A90`/`sub_4FEB60`/`sub_500F20`）：racer0 `+0x1EC=0`（玩家），
  `+0x584=0x00512D00`、`+0x588=0x00460A90`（AI 分别为 0 / 0x4123A0）；
  `throttle_request(+0x44C)=0`、`brake_request(+0x44D)=0`、`requested_gear(+0x44E)=2`、
  `throttle_input(+0x450)=0`、`brake_input(+0x451)=0`、`previous_gear(+0x452)=1`、
  `current_gear(+0x453)=2`、`requested_steering(+0x460)=0`、
  `smoothed_steering(+0x464)=0`、`+0x468=0x00000100`（256，原始字节 `00 01 00 00`）；
  `steering_magnitude(+0x548)=1/128=0.0078125`、`brake_amount(+0x54C)=0`、
  `throttle_amount(+0x550)=0`。这些字段已进 `Racer` YAML layout（加 u8/i8 类型），
  两份 golden 重生并通过 `--check`，Rust golden 测试断言上述值。

**仍未证**：pairfinal 只是静止快照，无法验证非零键/轴→解码→车态的逐帧过渡；需下次
按下方向/油门时采样一份新 dump。手柄 `+68=0x4B`、校准区、绑定槽 5..14 的 UI
名称、`0x689444` 用途都仍 UNKNOWN。字段命名中 OpenNFS 仅用于交叉确认名字，
上述地址/数值与公式来自反编译和 dump。


## 阶段 1：RacerInfo 语义布局（22 字段，8×0x70）

`docs/memory_symbols.yaml` 新增 `RacerInfo` layout（stride 0x70）与 `racer_info`
static_array（va 0x7C4D64，count_va 0x661A64，max 8）；两份 golden 重生后
`state.json.instances.racer_info` 有 8 条、22 个命名字段，`--check` 通过。
新增 Rust `ascii16/u8x4/f32x7/u8x32` 字段解码类型及单测。

关键字段、反编译证据、pairfinal 数值：

| 偏移/类型 | 字段 | dump 值（8 条） | 证据 |
|---|---|---|---|
| 0x00 ascii16 | `name` | River,Ace,Bogey,Scream,Bully,Gotcha,Sleepy,Wild 1 | `sub_4A4E90:12-27` 按字节复制到 NUL，`sub_4A5220:112` stricmp；确认是 char[16] ASCII 不是 char16 |
| 0x10 / 0x14 u32 | `car_catalog_id` / `car_id` | `[16,1,31,16,14,6,16,31]` / `[10,7,6,10,15,0,10,6]` | `sub_4734F0`/`sub_4456E0:48-69` CAR.VIV 选择；且 `dword_68A15C[catalog_id]==car_id` 逐条成立 |
| 0x18 u32 | `car_variant_id` | 全 0 | `sub_4FCAD0:38`/`sub_508D70:43-47` 仅在模式4作为文件名后缀 |
| 0x20 u32 | `driver_control_flag` | 全 1 | `sub_460A90:11` 选转向辅助、`sub_4FFA20:492`、`sub_427810:54` |
| 0x28 u8x4 | `car_paint_color` | 原始 u32 `80d2cfc6,7f76746e,7f00089f,7f0192b2,7f050505,8d68635f,7f64221e,6900b0d7` | `sub_508D70:68 → sub_508770:128-135` 读四字节；通道序 UNKNOWN |
| 0x2c/0x34/0x38 u32 | `steering_smoothing_enabled` / `brake_smoothing_enabled` / `driving_direction_update_enabled` | 全 0 | `sub_4FEB60:244-296` / `:131-178` / `sub_4FE800:6-13` 的开关分支 |
| 0x3c..0x54 f32 | `ai_torque_scale` + `ai_tuning_0x40..0x54` | `[1,0,1,1,1,1,1]` | `sub_4C3570:56` 从 `flt_5BA268` 拷 28B；`sub_4FCAD0` 各分支；0x40..0x54 参数名 UNKNOWN |
| 0x58..0x60 f32x3 | `body_extent_x/y/z` | car_id10 = `0.99999994,0.62909418,2.234999895` | `sub_4728B0(car_id)` 拷入，`sub_4448D0:64-72 → sub_4F4A20` 惯性/碰撞体 |
| 0x64 u32 | `car_special_bit3` | 全 0 | `sub_472D10(car_id)=car_record+888&8`，`sub_52C4A0:10` 读 |
| 0x68 u32 | `driver_slot` | `[0..7]` | `sub_4A3810:78` 等每车数组索引；等于 Racer.grid_slot |
| 0x6c u32 | `ai_driver_profile_id` | `[0,0,5,1,3,2,4,6]` | `sub_40A4C0` 查 0x5ABC80 起 32B 表，映射 Ace,Ace,Bogey,Scream,Bully,Gotcha,Sleepy,Wild 1 |

未映射/UNKNOWN：0x1c（flags）、0x24、0x30 无读点；0x40..0x54 仅登记为 raw
调参槽位名，具体游戏参数名未证。`dump_objects.py` 仍导出 RacerInfo 原始 BIN；
语义值已进 numbers-only golden，Rust golden 测试
`pairfinal_racer_info_matches_names_car_ids_and_extents` 断言名字、车型、driver_slot、
颜色与碰撞体尺寸。


## 阶段 1：CameraPose 结构纠正与新增字段（0x190 对象，不是 0x60）

`0x65B030` 是 **32 模式 × 2 slot、每对象 0x190 B** 的相机表中的 kind=2/slot=0：
`table_base=0x65A9F0`，`object = base + 0x320*kind + 0x190*slot`，指针表
`dword_660DF0[2*kind+slot]`。旧 YAML 的 stride 0x60 只是已读前缀；真正 stride
0x60 的是另一组派生 view-matrix 缓冲（`0x66183C/0x66189C`），已纠正并注明。

新增/增强字段：

- `slot`（+0x0C，u32，verified）：`sub_43CBA0:76` 写；pairfinal 0。
- `pitch_offset_turns`（+0x50，f32，inferred）：`sub_441250:84-97` 加到
  `racer+0x974`，经 `sin/cos(a*2π)` 转 X 轴；单位 turns；pairfinal 0.0。
- `blend_to_kind`（+0x58，u8x32，verified）：初始化清零，case2 置 index17=1；
  `sub_43BF60:35` 按 `[targetKind]` 决定硬切或混合；pairfinal 仅 index17=1。
- `lens`（+0x54）：从 inferred 升为 verified：`sub_539F80:39-56` 作为投影乘数，
  `sub_43C150:8-24` 0 时 fallback 1.0；pairfinal 0。
- `camera_override_slots`（0x661958，2×ptr32）：唯一写者 `sub_43DC80:37`，
  `sub_43A990:26-30` 等优先于 camera_slots；pairfinal [0,0]，放 inline arrays
  （若放 pointer_arrays 全 0 会被判 missing）。

`CameraPose.stride` 改为 0x190 后两份 golden 仍 `--check` 通过；Rust golden 测试
`pairfinal_camera_pose_full_prefix_fields_match_dump` 断言 kind=2/slot=0、pitch=0、
blend 32 项仅 index17=1、override [0,0]。kind2 位置公式也已复核：
`pos = racer.pos + v7*right + (0.5*racer+0x80)*up + 1.2325*forward`
（pairfinal 的 v7/right 投影≈−5e-7，应视作 0），算得 (-79.74558, 8.62822, 64.19548)，与 dump camera pos 在 float
舍入范围内一致。未命名的 +0x10、+0x20..0x2b（kind2 无读者）、0x190 尾部其它
kind 专用字段仍 UNKNOWN，不强行命名。


## 阶段 1：fog region 表入 YAML/golden（`byte_7C85F8`, 4×36B）

`sub_4CA350` 读取的 `dword_7C85F4=4` 个 36B 记录已提取为 `FogRegion` layout
（15 字段）与 `fog_regions` static_array：

- bytes 0..2 / 4..6 / 8..10 = start/centre/end 的 **B,G,R**；
- dwords 3/4/5 = start/centre/end density；
- dwords 6/7/8 = start/centre/end road node。

pairfinal：`start_node/center_node/end_node` 为 `[850,910,1000]`、
`[1000,1066,1086]`、`[140,260,380]`、`[380,420,460]`；
`center_density=[90,50,80,80]`，start/end density 全 30；中心颜色分别为
RGB `(150,150,200)`、`(150,150,200)`、`(200,180,100)`、`(200,180,100)`。
两份 golden 重生后 `dump_state --check` 通过，Rust golden 测试
`pairfinal_fog_regions_match_dump_table` 校验字段。

Rust `nfs4-engine::fog::retail_fog_state` 对齐 `sub_4CA350` 核心插值：

- 无 region 命中 → `fog.color|0xFF000000`、`fog.density`（pairfinal 0xFF9696C8, 30）；
- `road_node=1065` 命中 region1（1000..1066..1086）→ **density 49**（中心 density
  50 主导，x87 权重截断），颜色仍 0xFF9696C8。注意 30 是配置默认 density，不是
  该 road_node 插值后的值；旧理解需区分这两个口径；
- 910→90、260→(0xFFC8B464,80)、420→(0xFFC8B464,80)、1066→(0xFF9696C8,50)；
  未命中节点(0/139/461/1087)回到默认(0xFF9696C8,30)。

`sub_43ADC0` 的 road_node 取法已接入：CameraPose 新增 golden 字段 `road_node`
(+0x78=1065)、`road_node_override` (+0xC8=-1)、`kind19_index` (+0x170=0，inferred)；
`nfs4-engine::camera_lookup::camera_road_node` 对齐 override 优先/kind19 重定向/
非负 +200 优先，否则 +120；4 个测试覆盖。slot0 路径通过
`fog::retail_fog_state_for_camera` 得到 1065→density49，`sub_4CA350` 与 `sub_43ADC0`
均已 verified。


## 阶段 1：TEB32 页面与线程栈区间（NFS4THR1）

新增 [tools/memory_recon/dump_threads.py](../tools/memory_recon/dump_threads.py)，
由 `extract_memory_dump.sh` 自动调用，写 `threads.json` 与 `threads.bin`：

- 只接受 `Self@+0x18 == VA` 且 `ClientId.UniqueProcess@+0x20 == dump PID` 的页；
  pairfinal 命中 **41 个自洽 TEB32**，每个 0x1000 B 页面全映射。
- 每线程输出 `thread_id`、`stack_limit/stack_base`、`peb_va`、`tls_pointer`、
  64 个 TlsSlots 中非零项和 page sha256；`threads.bin` 为按 VA 排序的
  41×0x1000=167,936 B 原始 TEB 页面。
- 41 个栈区间互不重叠，总字节 **2,691,072**，全部位于 dump 的 private 页内；
  `coverage.json` 新增 `thread_stack` 类，把 private 未分类从
  542,967,640 B 精确降到 **540,276,568 B**（各类和仍等于 877,256,704 B）。
- 该扫描不需要线程 API；`full_dump.py` 未写线程元数据 sidecar 的缺口现在由
  这份后处理补齐。TEB 页面本身在 dump 里，但 Agent 报告中提到的线程上下文
  （EIP/ESP）与每线程 TEB 地址表仍未由采集器直接输出，列为下一步。


## 阶段 1 动态补样：按键注入得到非零输入快照（inputlive2）

新增 [tools/memory_recon/live_key_capture.py](../tools/memory_recon/live_key_capture.py)：
复用 `auto_race.py` 进入 HILLS 起跑格后，以 **SendInput scan-code** 按住指定键
（本次 virtual key 0x57 = W，scan 0x11），等待 2 秒，**按住期间**再次写
`.trigger` 取下帧 NFS4MEMJ，再 `full_dump.py` 抓完整内存，最后释放键。第一次
触发结果丢弃，用 `.done` 内容变化确认第二个快照。

本次结果（gitignored）：

- `build/rdc/inputlive2.full.bin`：**722,378,752 B / 825 ranges / 105 modules**，
  frame 1618 gstate + 同次 NFS4MEMJ；`inputlive2.mfs.done = events=8484 frame=1618`
- `inputlive2.mfs.gstate` 导出 `inputlive2.state.json`：sim_tick 658/start512；
  racer0 位置/速度仍为发车格附近（speed_mps≈0.1546），throttle/brake/steer 均 0
- 非零链：键盘扫描数组 `0x5C3AD0[0x11]=1`（只有这一字节非零）；
  `0x81AC38 = 00 00 00 07`；`0x8554B0` 玩家0缓存原始 dword = **0x07000000**
  （byte0 flags=7）；`inputlive2.mfs.gstate` 内同刻 `0x81AC38`/缓存也是 07；
  `input.json`（inputlive2）:`keyboard_scan_nonzero_bytes=1`, `player0.flags_u8=7`,
  `ring_cursor_before_increment=410`（写索引 27）
- 解码器核对：活动绑定 slot12 raw `0x57001104` low-byte kind4 scan0x11
  → `decode_driver_input` 返回 `DecodedInput{steer:0,throttle:0,brake:0,flags:7}`，
  `requested_controls` 置 `gear7_flag=true`；Rust 测试
  `nonzero_live_scan_0x11_sets_gear7_and_matches_inputlive2_dump` 固定该 dump 数值。
- 输入环动态证据（full dump）：`dword_8574D4=337`（writer cursor），
  `dword_8564D0` 128 个 used flags 全 0（已被 reader 消费），
  `byte_8554D0` 玩家0 ring 的 **index 9..80 共72项全为 0x07000000**，
  其余为0；`0x8554B0` cache[player0]=0x07000000。Rust `DriverInputRing`
  writer/reader 模型及测试 `inputlive2_ring_has_72_repeated_flags7_entries_at_9_through_80`
  复现从 cursor265 写72次到337、填满9..80、逐个读取并清 used 的过程。

**边界**：W/scan0x11 在本次 active15 绑定里落到 flags gear7 事件，不是轴油门/转向；
因此本次动态样本闭环了「扫描码→DECODED flags→8554B0 缓存→gstate」的非零链，
但 **非零 steer/throttle/brake 的模拟轴→平滑→车态链仍未采样**。需要按键选择实际
轴/方向键绑定或手柄轴后再补一份动态样本，不能从本次样本伪造。


## 阶段 1 本轮补齐：CameraPose 尾部字段、RacerInfo roster_flags、跨对象引用图（2026-12-19）

本轮只增符号/导出/测试，不引入新采集数据。`state` 的 schema 版本仍为 1，但
`CameraPose` 新增字段并新增 `f32x4` 字段类型；两份 numbers-only golden 已重生并
分别通过 `dump_state --check`。`0x170` 从旧名 `kind19_index`（inferred）纠正为
`blend_target_kind`（verified）：`sub_43BF60:43` 写入新的 kind 参数，
`sub_43BCA0:51/70` 用 `dword_660DF0[2*targetKind+slot]` 取下一相机，
`sub_441170:13` 切到该 kind；旧证据只看了 `sub_43ADC0` 的 kind19 重定向，名字
误导为“index”，实际值是 kind。`crates/nfs4-engine` 未改（其自有字段名沿用旧称）。

### CameraPose 0x190 新增/纠正字段

pairfinal active camera 仍是 kind=2、slot=0、`0x65B030 = 0x65A9F0 + 0x320*2 + 0x190*0`；
新字段的值均从 dump 原始字节读出（Rust 解码与 Python 重读一致）：

| 偏移 | 类型 | 字段 | confidence | pairfinal | 反编译依据（re/decompiled/all） |
|---|---|---|---|---|---|
| 0xE0 | u32 | `pitch_mode` | inferred | 2 | `sub_43CBA0:95/106/117/243` 初值；`sub_441250:27-67` 按 ==1 分两支选 pitch 来源 |
| 0xE4 | u32 | `look_at_target` | inferred | 0 | `sub_43CBA0` 各 kind 初值；`sub_43BE50:21` 测试，`sub_43BB50:34-62` 朝 target1 建 basis |
| 0xEC | f32x3 | `orbit_offset_local` | verified | [0, 0.5, 0.75] | `sub_43E3B0:26-28/68-82`、`sub_43E5D0:22/37-49`、`sub_43ED80:15-49`、`sub_4406C0:13-23` 用 racer right/up/forward 基累加该偏移；`sub_43CBA0:101-103/113-115` 初值 kind1=(-0.3,0.4,-2)、kind2=(0,0.5,0.75) |
| 0xF8 | f32 | `orbit_yaw_rad` | verified | 0.0 | `sub_43E3B0:52-62` 写 ±0.25/0.5 并调用 `sub_547340(angle, pose+0x2C basis)`；`sub_547340` 只旋转 right/forward 行，up 行不变 |
| 0x104 | f32 | `orbit_right_amplitude` | inferred | 0.0 | `sub_43F2C0:59-85`、`sub_43F4A0:42-64`、`sub_43F630:26-37` 乘 cos(phase*scale) 后乘 racer right 轴；初值 kind7/24=4.8、kind23=4.5 |
| 0x108 | f32 | `orbit_up_base` | inferred | 0.0 | 同三处把 sin(phase*scale) 加到该值后乘 racer up 轴；初值 kind7/24=1.6、kind23=1.5 |
| 0x10C | f32 | `orbit_forward_amplitude` | inferred | 0.0 | 同三处乘 sin(phase*scale) 后乘 racer forward 轴；初值 kind7/24=4.8、kind23=4.5 |
| 0x110 | f32 | `orbit_phase_step` | inferred | 0.0 | `sub_43F2C0:47-57` 在计数回绕时 `*(+0x11C) += *(+0x110)`；kind7 初值 0.001f（0x3A83126F） |
| 0x114 | i32 | `orbit_phase_period_ticks` | inferred | 0 | `sub_43F2C0:51-53` 将旧 `+0x118` 与该值比较；kind7 初值 -1（每 tick 回绕） |
| 0x118 | u32 | `orbit_phase_counter` | inferred | 0 | `sub_43F2C0:47-57` 每 tick 递增，超过 `+0x114` 时清零 |
| 0x11C | f32 | `orbit_phase` | inferred | 0.0 | 同三 kind 将 `+0x11C*scale` 送入 cos/sin；`sub_43F2C0:57` 累加 `+0x110`，`sub_43F4A0:31/36/38` 累加 dword_661974 缩放量或 flt_592AB2/AB6 |
| 0x120 | u32 | `orbit_last_update_ms` | verified | 0 | `sub_43F4A0:19-25` 计算 `dword_9E6D54 - *(pose+0x120)`，>=2 ms 时写回 dword_9E6D54（GetTickCount 毫秒时钟） |
| 0x164 | f32 | `blend_progress` | verified | 0.0 | `sub_43BF60:59` 初值 0；`sub_4410C0:12-22` 累加 step，>1.0 切 target kind；`sub_43BCA0:53-54` 变指数权重 |
| 0x168 | f32 | `blend_progress_step` | verified | 0.0 | `sub_4410C0:15` 加到 progress；`sub_43CBA0:340` 给 kind19 初值 0.01f（0x3C23D70A） |
| 0x16C | u32 | `blend_from_kind` | verified | 0 | `sub_43BF60:61` 写旧 kind；`sub_43BCA0:48` 为 0 时不混合 |
| 0x170 | u32 | `blend_target_kind` | verified | 0 | `sub_43BF60:43` 写新 kind；`sub_43BCA0:51/70` 索引指针表；`sub_441170:13` 切 kind（旧名 `kind19_index`） |
| 0x174 | f32x4 | `blend_start_orientation_quat` | verified | [0,0,0,0] | `sub_43BF60` 反汇编：`lea eax,[ebp-0x64]; add edx,0x174; call sub_5070B0`（矩阵→四元数）；`sub_43BCA0:56-59` 拷 4 dword，`sub_506FB0` 半球对齐，`sub_506E50` 做四元数 slerp（dot/acos/sin） |
| 0x184 | f32x3 | `blend_source_position_offset` | verified | [0,0,0] | `sub_43BF60:50-55` 写源相机世界位置（`sub_43BE50` 输出）减源 target0 racer 位置；`sub_43BCA0:70-78` 加当前 target racer 位置并按 1-weight 缩放 |

注意 `sub_43BCA0` 的 blend 权重是 `1/(2^((progress+c)*k)+1)` 的指数曲线，不是
简单线性插值；0.5/0.75 等构造常量已按 f32 位值核对（`sub_43CBA0` 的立即数不是
十进制猜值）。

仍保留 UNKNOWN、不命名的 CameraPose 字节区间（本轮共 188/400 B，上升为导出物）：

| 区间 | 字节 | 说明 |
|---|---:|---|
| 0x10..0x14 | 4 | 构造函数写 0，未见读者 |
| 0x20..0x2C | 12 | `sub_43F2C0`/`sub_440550`/`sub_43F630` 会写位置差，但字段名未定 |
| 0x7C..0xC8 | 76 | `sub_43AEA0` 从 racer+0xF8 起的 0x50 B 镜像的其余部分（road_node 之后的 racer 字段） |
| 0xCC..0xE0 | 20 | 0xCC/0xD0/0xD4 在 `sub_43BE50` 分支/`sub_43B700`/`sub_43B820`/`sub_43B0E0` 被用，语义未定；0xD8 来自 racer+0xA08 的布尔 |
| 0xE8..0xEC | 4 | kind3-7 的计数/状态，名字未定 |
| 0xFC..0x104 | 8 | kind3-6 的 0.25/0.2 常量参数，语义未定 |
| 0x124..0x164 | 64 | kind8/14/16/17 的 0x124、0x138..0x15C 状态字段，证据不足 |

`object_refs/raw/camera_pose.bin`（400 B）、`camera_pose_tail_0x100_0x190.bin`
（144 B，0x100..0x190 原样）与 `camera_pose_unknown_gaps.bin`（188 B，按上表
顺序拼接）均记录长度与 SHA-256，见 `object_refs.json.unknown_raw_extents`。

### RacerInfo 0x70 本轮进展

- 新增 `0x1c` `roster_flags`（u32，verified）。`sub_444420:23` 读
  `racer.info_ptr(a1[134]=racer+0x218)->+0x1c`，按 bit0/1/2/3 分别把 racer 注册
  进 `dword_661AC8/661A64`、`dword_661B08`、`dword_661C48/661CC8`、`dword_661C08`
  等名册；`sub_4C3570:49` 置 1、`sub_4C3A20:11`/`sub_4C3B10:70` 置 2、
  `sub_4C4060:5` 置 4、`sub_4C37A0:88` 置 8。pairfinal 8 条为
  `[1,2,2,2,2,2,2,2]`（玩家 bit0，其余 bit1）。
- `0x24` 与 `0x30` 保持 **UNKNOWN**：`sub_4C3570:23` 从模板 `byte_7C4B30/7C4B84`
  的 dword7 写 `+36(0x24)`，`sub_4C3570:51`/`sub_4C3440:33` 写 `+48(0x30)`，
  但当前 `re/decompiled/all` 中没有找到读者；pairfinal 8 条全 0。
- `0x40..0x54` 六个 f32 仍是中性名字 `ai_tuning_0x40..0x54`（
  `sub_4FCAD0` 中分别与 0.0/1.0 比较并缩放 racer 的不同字段，具体游戏参数名
  未证）；本轮不改名。
- `object_refs/raw/racer_info_unknown_gaps.bin` 为 8×(0x24,0x30) 原样
  64 B 全 0（SHA `f5a5fd42…`），`racer_info_unnamed_tuning_0x40_0x58.bin` 为
  8×6 f32 / 192 B 原样，`racer_info.bin` 为 8×0x70 / 896 B（与 `objects/bin/
  racer_info.bin` 逐字节一致，均记录 SHA）。

### 跨对象引用图（`dump_object_refs.py` / NFS4REFS1）

新增 `tools/memory_recon/dump_object_refs.py`；`dump_objects.py` 末尾自动以
`<out-dir>/../object_refs/` 调用它，因此 `extract_memory_dump.sh` 的 manifest
自动纳入新产物（本轮实测 **260 artifacts / 6,502,180 B**，上轮 252）。
`object_refs/object_refs.json` 共 33 个 node、61 条 edge，所有 edge 的 VA/字段
偏移都在写出前从 dump 原始字节重读并断言：

| 引用 | 条数 | 断言的实际值 |
|---|---:|---|
| `racer_table[i]` == `racer_by_slot[i]` | 16 | 8 对全等；racer VA `0x661D98+i*0xAD4` |
| `Racer+0x218 info_ptr -> RacerInfo[i]` | 8 | `0x7C4D64+i*0x70`：`0x7C4D64,0x7C4DD4,0x7C4E44,…`；名字与 state 一致 |
| `Racer+0x5B4 agent_ptr -> AgentBlock[i]` | 8 | `0x5CB588+i*0x68` |
| `AgentBlock+0x10 owner_racer -> Racer[i]` | 8 | 8/8 回指；`agent+0x64 selected_follower` 8/8 为 0 |
| `camera_slots[0] -> CameraPose` | 1 | `0x65B030`（=表公式）；slot1 为 null；`camera_override_slots=[0,0]` |
| `camera_targets[0] -> Racer[0]` | 1 | `0x661D98`，slot1 为 null |
| `CameraPose+0x04/+0x08 -> Racer[0]` | 2 | target0 = target1 = `0x661D98`；pose kind=2、slot=0 |
| `Racer+0xF8 road_node -> road_node[index]` | 8 | `[1065,1068,1071,1074,1077,1080,1083,1086]`，步长 3；`prev_road_node(+0x224)` 逐条相等（另 8 条） |
| `CameraPose+0x78 road_node -> road_node[1065]` | 1 | 等于 racer0.road_node=1065；`+0xC8 road_node_override=-1`；`track.node_count=1087`，所有 node < 1087 |

`object_refs.bin` 是紧凑 NFS4REF1：24 B 头（magic `NFS4REF1`、version=1、
count=8、record_size=32、reserved=0）+ 8×32 B 记录
`(racer_va, racer_info_va, agent_block_va, camera_pose_va, target0_va,
target1_va, racer_road_node, camera_road_node)`，共 280 B。

本轮产物 SHA-256（均为 gitignored `build/` 下，不提交）：

| 产物 | B | SHA-256 |
|---|---:|---|
| `object_refs/object_refs.bin` | 280 | `4c077f0a1911bbdbaa54814fe0e2182e75f995cb156e036ac0b8817a169b9158` |
| `object_refs/raw/camera_pose.bin` | 400 | `dea87eff4c1293fa6ad7f2241d273cc53a84666117c32c84d0fe9c18487a61ec` |
| `object_refs/raw/camera_pose_tail_0x100_0x190.bin` | 144 | `81c611f35bff79491538b2f7cf201c7597a661a5c549633541c62bdc8af1613f` |
| `object_refs/raw/camera_pose_unknown_gaps.bin` | 188 | `fab22756b12f282c7f1748e110df8a82f3fc0ab2a734d1b862a9b51fbf728637` |
| `object_refs/raw/racer_info.bin` | 896 | `b3722900d67786cf48c46ddb79a8827483cd2bbb34281040e05bd48bd45f8260` |
| `object_refs/raw/racer_info_unknown_gaps.bin` | 64 | `f5a5fd42d16a20302798ef6ed309979b43003d2320d9f0e8ea9831a92759fb4b` |
| `object_refs/raw/racer_info_unnamed_tuning_0x40_0x58.bin` | 192 | `06099679fb5fac2335b94bbb5a3939727e9424c13ab5de9dce80c29e44bd2a24` |
| `object_refs/object_refs.json` | 41344 | `5700c0c6c2ba7684cfefa97bfed62ccb7e8e3c82f882f1fe837b272ccc2e0183` |

验证命令与结果（2026-12-19）：

- `python tools/memory_recon/dump_objects.py build/rdc/pairfinal.full.bin
  --state build/recon/extracted/pairfinal_phase1/state.json
  --out-dir build/recon/extracted/pairfinal_phase1/objects` → exit 0，8/8/8；
  自动生成 `object_refs`。
- `python tools/memory_recon/dump_object_refs.py ...` → exit 0：
  `8/8 racer.info_ptr->RacerInfo, 8/8 racer.agent_ptr->AgentBlock, 8/8
  agent.owner->racer; camera slot0 kind=2 -> racer0; road_node=1065; 7 BIN
  artifacts; edge count=61`。
- `cargo test -q -p nfs4-memory` → **25 passed, 0 failed**（含新字段 golden 断言、
  `f32x4` 解码单测、RacerInfo `roster_flags` 断言）。
- `cargo run -q -p nfs4-tools --bin dump_state -- build/rdc/pairfinal.full.bin
  --check docs/data/pairfinal_state.json` → OK（44 scalars / 4 pointer arrays /
  4 arrays / 5 instances）；`--gstate build/recon/journals/gstatecheck2.mfs.gstate
  --check docs/data/gstate_frame1435_state.json` → OK（frame=1435, module_base
  0x400000, 44/4/4/5）。
- `bash scripts/extract_memory_dump.sh build/rdc/pairfinal.full.bin
  build/recon/extracted/pairfinal_phase1` → exit 0；260 artifacts，
  6,502,180 B；manifest 含 8 个新增 object_refs 产物。

## 阶段 1 本轮补齐：运行时 HILLS VRoad 数组镜像（Round 308）

`tools/memory_recon/dump_vroad.py` 从 pairfinal 的 private RWX 范围
`0x52E0000..0x92E1000`（file off `0x2738000`）定位原版已加载的完整 HILLS
TR.FRD 镜像，并导出独立 JSON + BIN + 20 条数值不变量：

- 全局 `dword_64F1A4 @0x64F1A4 = 0x05C3702C` 指向 VRoad[0]；镜像头
  `dword_64F1B0 = 0x05C37008`；`dword_65A9D0 = 1087 = state.track.node_count`；
  `dword_655B9C = 135 = nBlocks-1`；loader 游标 `dword_64F1AC = 0x05DB13F5`，
  `cursor-base = 1,549,293 B`，恰好等于 HILLS TR.FRD 文件大小。
- `VRoad[1087]` 步长 **84 B**，数组 `0x05C3702C..0x05C4D4D8`（91,308 B，
  file off `0x308F02C`）。与 `E:/NFS4/DATA/TRACKS/HILLS/TR.FRD` 的 VRoad 切片
  **逐字节完全相等**：BIN SHA-256
  `ce916c26ab03a284549e817ed9d960c2d850bf0d3ce0c7e2525ebf00a1204212`；
  36 B 头也逐字节相等（跨区其余 3810 diff 字节均在 VRoad 之后，属对象指针重写，
  VRoad 区未改）。
- 反编译证据：`sub_4327B0:27-35`（loader 设置 `64F1A4/64F1AC/64F1B0/65A9D0/655B9C`，
  `cursor += 84*n`）；`sub_403C50:6`（`84*racer.road_node + dword_64F1A4`）；
  `sub_401DC0:22-31`（+0/+24/+36 基）；`sub_403430:76-92`（+56/+60/+68/+72）。字段
  `+0 ref_pt, +12 normal, +24 forward, +36 right, +48 left_wall, +52 right_wall`；
  `+56 f32[2]`、`+64 u32[5]` 共 28 B/条仍 **UNKNOWN**（只证读取偏移，未编造语义）。
- 数值核对：与引擎 `build/spline_world.json` 的 1087 个 ref_pt（3 位小数）最大差
  0.00049987793（=三位小数舍入）；state 8 个 racer road_node
  `[1065,1068,1071,1074,1077,1080,1083,1086]` 的 forward/right 点积 >0.97。
  次级发现 `dword_65A9CC → 0x05BADA50` 的 f32[1087] 4348 B 与 `HEIGHTS.SIM`
  逐字节相等（SHA `0fbc2937…`），`sub_439C10` 载入。
- 产物（`build/recon/extracted/pairfinal_phase1/vroad/`，gitignored）：
  `vroad.bin` 91,308 B、`vroad.json` 707,166 B、`invariants.json`、
  `sha256.json`、`SHA256SUMS`。
- `scripts/extract_memory_dump.sh` 已加入 `dump_vroad.py` 调用并断言
  `len(records)==1087`、20/20 invariants、BIN SHA；重跑结果 **265 artifacts /
  7,304,482 B**（上轮 260 artifacts / 6,502,180 B；新增 5 个 VRoad 产物）。
- 结论：VRoad 源数据/解析链已 byte-exact，不是 ZR01 几何残差来源；尚未定位的是
  消费该表生成 procedural road ribbon 的原版生成器（见 STAGE3_COUNTDOWN Round308）。

## 阶段 1：VRoad 尾部 28 B 字段解码（Round 309，基于 Round 308 的 84 B 记录）

本轮用反编译读者 + pairfinal/其它打包文件数值把 Round 308 的 `+56..+83` 未知字节
尽量落成字段（`docs/memory_symbols.yaml` 新增 `layouts.VRoad`，stride 84、16 字段；
没有新 instance kind，故 `state.json` 不变）。工具
`tools/memory_recon/dump_vroad_tail.py` 重读 dump/round308 BIN 并写
`build/recon/extracted/pairfinal_phase1/vroad_tail/{tail.json, invariants.json,
sha256.json, SHA256SUMS}`；**27/27 invariants PASS**，round308 的 20/20 仍 PASS。

| offset | 字段 | 数值（HILLS 1087 条） | 反编译依据 |
|---:|---|---|---|
| +56 | `left_lane_width` f32 | {4.0:783, 7.0:265, 5.0:15, 6.0:15, 4.5:2, 3.0:5, 2.0:2} | `sub_41CCE0` 把横向偏移换 lane index：宽 w 时 `v7=(int)((a2+0.5w)*(4/(int)(4w)))+6`；`sub_41AD10/418740/418FE0` 用 lane 中心 `(k-6.5)w`、wall 边界 `+48 - 68*56` |
| +60 | `right_lane_width` f32 | {4.0:774, 6.0:227, 7.0:41, 3.0:26, 5.0:15, 4.5:2, 2.0:2} | 同上右支 `v7=(int)((a2-0.5w)*(4/(int)(4w)))+7`；边界 `+52 - 72*60` |
| +64 | `mirror_nodes_packed` 低 i16 `mirror_node_a` | HILLS 全 −1 | `sub_43B500`：camera copy 字段 `+0xC4 == 2` 时读 i16(+64)，≥0 则 early-return（`==8` 用高 i16 +66） |
| +66 | 高 i16 `mirror_node_b` | HILLS 全 −1 | 同上；全 29 个 `TR*.FRD` 中非负值 82(+64)/114(+66) 个，**全部** `0<=v<nv` 且 `v[v[i]]==i`（镜像区间，如 COUNTRY 450↔517） |
| +68 | `left_lane_count` u32 | {1:1052, 2:35} | 边界 `[6-68, 7+72]`（`sub_403C50/418F60/41A290/4041E0/404120`）、target clamp `[7-68, 6+72]`（`sub_411B30`）、lane 中心 `(68-0.5)*56`（`418740`）、边界 `48-68*56`（`418FE0`）；全 29 文件值域 0..4 |
| +72 | `right_lane_count` u32 | {1:819, 2:268} | 同上右支；全 29 文件值域 1..4 |
| +76 | `lane_mask` u32 | 22 distinct；bits 1..13；27 个 hole; all 1087 ⊇ `[7-68,6+72]`，441 个 == `[6-68,7+72]` | `sub_41CC80/41CC00` 由 `racer+0x5C4±1` 造 `1<<(14-lane)`（lane 0..13）；`sub_41DE40` 看 set-bit 是否空洞；`sub_43E2A0(unsigned short)` 看非连续；`sub_419D10` 逐 lane 打分。其它轨道 bit15..31 是 16-bit mask 的符号扩展 |
| +80 | `left_roof_zone` u8 | {2:39, 3:154, 4:634, 5:260} | `sub_4399D0`：`dot(right, point-ref_pt)<=0` 的左侧看 `+80==2`；`sub_439AB0` 包装；`sub_43B390` 用 `HEIGHTS.SIM[node]=7.692307949` 作高度 cap 而非 25/125；`sub_417260/448E60` 乘 0.5；`sub_41BD90` 置 bit2 |
| +81 | `right_roof_zone` u8 | {2:41, 3:157, 4:770, 5:119} | `sub_4399D0` 另一侧分支，同样仅 `==2` 为真 |
| +82 / +83 | `surface_id_a` / `surface_id_b` u8 | 两者均为 {0:756, 1:118, 2:172, 4:41}（1087/1087 相等） | `sub_42E5A0`：lane≤7→+82，lane>7→+83（track 12/16 的窗口用 >5），否则 max；传给 `sub_42E680` 查 per-track 表 `off_5AECB8[track]`（HILLS → 0x5AEC98 = [13,15,20,30,40,55,70,0]）并切 `dword_9E7F94` |

- `+80/+81` 的 “roof zone” 是推断名（只有值 2 被代码判真）；`+82/+83` 的
  “surface id” 也是由 per-track 表的使用方式推断，二者在 YAML 中标 `inferred`。
  `+56/+60/+68/+72/+76` 有公式/索引范围直接支撑，标 `verified`。
- **SPD 交叉**：`dword_7C4CF0=0` → `sub_41C4C0` 选 `spdFA.bin`；运行态缓冲
  `dword_5CD090=0x92D4788` 长 5979 B **逐字节等于** `SPDFA.BIN`
  （SHA-256 `c6a4fe84b8b3bf86155042c06be56416a1dbbd372aa33c6f03705ca6fee10831`），
  三段偏移 544 / 1631 / 4×1087 与 `sub_41C360` 的
  `v5 = 5*n + (n+1)/2` 完全一致。`sub_41C550(node)` 的 target-lane 高 nibble
  （1087 个全非 0：{6:492, 7:446, 8:106, 5:24, 4:13, 9:6}）**1087/1087** 都在
  VRoad `lane_mask` 里有对应 bit，且 **1087/1087** 落在 `[6-L, 7+R]` 内
  （`[7-L, 6+R]` 只有 1018/1087 → 说明 `[6-L,7+R]` 是 lane 号有效域）。
- `HEIGHTS.SIM`（f32[1087], 4348 B, SHA `0fbc2937…`）再次确认等于 `dword_65A9CC`
  → `0x05BADA50` 的运行态数组；`sub_439C10` 载入。
- 跨轨道调查：29 个 `TR*.FRD` 共 **32,090** 条 VRoad；`+56/+60` 13/11 distinct
  （0..10 m），`+68` {0..4}、`+72` {1..4}，`+76` 156 distinct，`+80..83` 各 6/6/7/7 个
  值（0..6）。没有一条 VRoad 写入指令（只有 loader 把 `dword_64F1A4` 设为镜像指针
  `sub_4327B0:33`）；运行态数组 = 文件原字节。
- 复算：`python tools/memory_recon/dump_vroad_tail.py build/rdc/pairfinal.full.bin`
  → 27/27 PASS；`python tools/memory_recon/dump_vroad.py build/rdc/pairfinal.full.bin`
  → 20/20 PASS。（`docs/memory_symbols.yaml` 的 VRoad layout 为 append-only 新增，
  不改变现有 state golden。）

### Round 309 集成结果

`scripts/extract_memory_dump.sh` 已自动调用 `dump_vroad_tail.py`（输出
`vroad_tail/{tail.json,invariants.json,sha256.json,SHA256SUMS}`），manifest 断言
`passed==27 && failed==0`。重跑结果 **269 artifacts / 7,349,103 B**（Round 308：
265 / 7,304,482；新增 4 个 tail 产物）。`vroad` 20/20 与 `vroad_tail` 27/27
invariants 同时通过；`cargo test -p nfs4-memory` 25 passed，
`cargo test -p nfs4-assets` 26 passed。

### Round 313 集成：尾字段进入 Rust 解析器

`crates/nfs4-assets/src/frd.rs` 的 `VRoad` 现为完整84 B `#[repr(C)]`，
新增10字段（left/right_lane_width、mirror_nodes_packed + i16 accessor、
left/right_lane_count、lane_mask、left/right_roof_zone、surface_id_a/b），
编译期 offset/size 断言且 parser 实际读取尾28 B；HILLS/COUNTRY raw bytes
与 mask/count/width 直方图共5 tests。HILLS TR.FRD `[36:91344]` 与 pairfinal
`vroad.bin` 仍相等（SHA ce916c26…a1204212）；`dump_vroad_tail.py` 27/27 不变。

## 阶段 1：Racer 0x580..0x5A4 callback 表的调度/参数证据（Round 331）

Round330 的 Racer UNKNOWN 审计在 0x580..0x5A8 发现 10 个函数指针；其中 0x584/0x588
已命名 `input_update_function`/`driving_update_function`。本轮用 IDA 反汇编把余下
**8 个 ptr32** 的注册器、调度器、优先级、调用参数与执行 tick 绑定，并写入
`docs/memory_symbols.yaml`（`Racer` 从 39→47 字段；covered 167→199 B/racer，
unknown 2605→2573 B/racer，仍 19 gaps；两份 golden 重生并通过 `--check`）：

- 默认目标来自 `sub_4451C0:4-13`：+0x580 sub_4F4310、+0x58C sub_52B400、
  +0x590 sub_502370、+0x594 sub_4F64E0、+0x598 sub_4F6850、+0x59C sub_4F7020、
  +0x5A0 sub_45E2B0、+0x5A4 sub_44DDD0。+0x5A8=0x10000 不在这 10 个写里，也不在
  task list 中。
- `sub_445560` 把 8 个槽注册到两个 task list：
  A=`dword_853B94`（0x580 prio6、0x594 prio30、0x590 prio30、0x5A0 prio40、
  0x5A4 prio50；仅 sim_tick 偶数执行）；B=`dword_853B90`（0x58C prio25 仅当
  racer flags&0x0C、0x598 prio30、0x59C prio30；每 tick 执行）。
  `sub_519300` 按 priority 插入 16B entry `{priority,callback,arg}`；`sub_5193E0`
  按 `(callback,arg)` 删除；`sub_5194F0` 反汇编把 `entry.arg` 放 EAX 后调用
  `entry.callback`，故回调参数就是 Racer 指针。`sub_51BBE0` 确认 A 仅偶数
  `dword_853B5C` tick 调用、B 每 tick 调用、随后 `++dword_853B5C`。
- 运行时实证（pairfinal + gstatecheck/gstatecheck2/inputlive/inputlive2）：
  A 列表 cap798/count56、B cap177/count36 五份完全相同；8 racer×8 callback×5
  dump = 320 个 `(callback,arg=racer VA)` 注册，每实例恰在预期列表/优先级；
  pairfinal flags=`[0x5,0xb,...]` 均满足 0x58C 的 flags&0x0C 条件。
  `0x584/0x588` 不在任何 task list（直接调用路径），0x5A8 从未作为 callback。
- 字段命名/置信度：`0x58C progress_update_function`、`0x598
  position_integration_function` 标 **verified**（sub_52B400 的 progress/lap 更新链、
  sub_4F6850 的 `position+=velocity/64` 都有已有字段证据）；`0x580
  road_zone_update_function`、`0x590 physics_state_update_function`、`0x594
  velocity_update_function`、`0x59C orientation_update_function`、`0x5A0
  collision_update_function`、`0x5A4 driver_state_update_function` 标 **inferred**
  （target/调度/参数是实测，短名是反编译目标的最优读法）。
- 工具/测试：`tools/memory_recon/dump_racer_callbacks.py` 导出每 dump 两个任务队列；
  新增 `tools/memory_recon/test_racer_callbacks.py` 2 tests OK；`cargo test -p
  nfs4-memory` 26 passed；刷新 extraction 后 269 artifacts / 7,352,135 B。
  余额 BIN：`build/recon/agent_round331/racer_remaining_unknown.bin`（NFS4RUC2，
  20,616 B，SHA b39dc930…），详细报告
  `build/recon/agent_round331/stage1_progress_report.md`。

## 阶段 1：Racer 运动状态四组 f32x3（velocity/angular_velocity/acceleration/angular_acceleration，Round 332）

Round331 后 Racer 为 2573 B 未知（47 fields）；本轮再落 4 组 **f32x3（48 B/racer）**
后为 2525 B 未知（51 fields）。均 **verified**，来源是
Round331 callback 链的直接读者/写者与已证 position：

- `0x14 velocity f32x3`：registered `position_integration_function`（sub_4F6850）
  每 tick 执行 `position(+0x08/+0x0C/+0x10) += vector(+0x14/+0x18/+0x1C) * 1/64`
  （dbl_59A565=0.015625）；`sub_4F60A0`（被 velocity_update_function/sub_4F64E0 调）
  把这三值经 racer basis 旋转、减 drag、写回；`sub_4F68B0` 把 clamp 后加速度*1/64
  加到这三值；pairfinal racer0=(0.126477,-0.0198563,-0.0915340)。
- `0x58 angular_velocity f32x3`：registered `orientation_update_function`（sub_4F7020
  → sub_4F6EF0）把 +0x58/+0x5C/+0x60 ×1/64 当作 X/Y/Z 旋转增量，sub_4F6DD0 造矩阵、
  sub_54B9E0 相乘并清 +0x88/+0x8C 计时；sub_40E0A0 把 basis 旋转后的
  angular_acceleration 加到这三值。
- `0x2D0 acceleration f32x3`：sub_4F68B0 写
  clamp((target-position)*0.33 x/z、*16 y, ±10/±3/±10) 到 +0x2D0/+0x2D4/+0x2D8，
  再以 1/64 积分进 velocity；sub_40E0A0 旋转 +0x428.. 的向量、叠加 force 项后写入
  这里并 ×dt 加到 velocity。
- `0x2DC angular_acceleration f32x3`：sub_40E0A0 将 +0x2DC/+0x2E0/+0x2E4 经 basis
  旋转后 ×dt 加到 angular_velocity；sub_40E610/40EBA0/40EE90/40F570 写/清这三个
  分量。pairfinal racer0≈(-4.52e-10,-4.39e-9,3.27e-10)。

覆盖变化：Racer fields 47→**51**，covered 199→**247 B/racer**，unknown 2573→
**2525 B/racer（91.09%）**，gaps 19→**20**（新字段切开 old gaps），aligned unknown
words 643→**631**（zero 347、constant-nonzero 18、per-racer 10、varies 256，另 1 B
unaligned）；四组向量在 5 dump×8 racer 各 40 组值中都 25 distinct。

两份 golden 再生并通过 `--check`；`cargo test -p nfs4-memory` **27 passed**；新增
`tools/memory_recon/test_racer_motion_fields.py` 2 tests OK；extraction refresh
**269 artifacts / 7,356,416 B**（state 增大 4281 B）。余额 BIN：
`build/recon/agent_round332/racer_remaining_unknown.bin`（NFS4RUC2，20,232 B，
SHA 1627134f…），报告 `build/recon/agent_round332/stage1_progress_report.md`。

## 阶段 1：Racer 道路坐标系缓存（road_frame_* + road_heading_q10，Round 333）

从 Round332 后 Racer 剩余的 2525 B/racer UNKNOWN 中落 **5 个字段 = 52 B/racer**，
全部 **verified**：

- `0xA4 road_frame_right f32x3`、`0xB0 road_frame_normal f32x3`、
  `0xBC road_frame_forward f32x3`：`sub_4F4590:25-34` 从
  `dword_64F1A4 + 84*road_node` 的 VRoad +36/+40/+44 (right)、+12/+16/+20
  (normal)、+24/+28/+32 (forward) 写入 +164..+196；`sub_4F4130:16-24` 直接分支
  同样复制，`sub_4395F0` 的另一分支用 racer basis/cross 重建；读者
  `sub_4F39C0:45/57`、`sub_4F3DD0:7`、`sub_5099C0:10`（经 sub_4E9A50）与
  `sub_40E0A0:31`。pairfinal racer0 right=(−0.586235,3.725e-7,−0.810029)、
  normal=(0.102173,0.991974,−0.0739441)、forward=(0.803589,−0.12616,−0.581573)。
- `0xC8 road_frame_origin f32x3`：`sub_4F4590` 调 `sub_4F3D60`，后者调
  `sub_4395F0(a1+0xF8, a1+0xA4, v2)` 并把 v2[0..2] 写到 +200..+208；
  `sub_4F4130:25-28` 直接分支写 VRoad +0/+4/+8；pairfinal racer0=
  (−80.5453,7.38564,61.6894)（else 分支取 `*(racer+0x10C)` 指向的三 dword）；
  读作 sub_4E9A50 的 origin（sub_4F3DD0:7 / sub_5099C0:10）。
- `0xD4 road_heading_q10 i32`：`sub_4F4130:29` 与 `sub_4F3D60:19` 写
  `sub_4F3C90(road_node)`；`sub_4F3C90` 取 VRoad[next]−VRoad[cur] 的 x/z，
  `sub_547250` = atan2/(2π)（dbl_5A9E78=0.15915494），再乘 dbl_59A485=1024.0。
  pairfinal 8 racer = `[358,359,359,359,361,362,364,363]`，8/8 等于
  `round(atan2(dx,dz)/(2π)*1024)`（road_node 1065..1086）；单位=1/1024 turn。

覆盖变化：Racer fields 51→**56**，covered 247→**299 B/racer**，unknown
2525→**2473 B/racer（89.21%）**，gaps 20→**21**，aligned words 631→**618**
（zero 347、constant-nonzero 18、per-racer 10、varies 243，另 1 B unaligned）。
两份 golden 再生并通过 `--check`；`cargo test -p nfs4-memory` **28 passed**；新增
`tools/memory_recon/test_racer_road_frame_fields.py` 3 tests OK；extraction
refresh **269 artifacts / 7,360,840 B**（state +4424 B）。余额 BIN：
`build/recon/agent_round333/racer_remaining_unknown.bin`（NFS4RUC2，19,816 B，
SHA 41c99538…），报告 `build/recon/agent_round333/stage1_progress_report.md`。

## 阶段 1：Racer handling_frame basis（0x148..0x16C，Round 334）

从 Round333 后 Racer 剩余 UNKNOWN 的 0x148..0x16C 动态簇落 **3 个 f32x3
（9 words / 36 B/racer）**，全部 **verified**：

- `0x148 handling_frame_right`、`0x154 handling_frame_up`、
  `0x160 handling_frame_forward` 是同一组 3×3 handling frame。
  `sub_4F4C00`（由 `sub_4F63D0` 从 `sub_4F64E0/velocity_update_function` 调用）
  构造该 frame：`a4 >0.9f`（`racer+0x80`）时 `qmemcpy(racer+0x148,
  racer+0x34, 0x24)` 复制当前 right/up/forward，再以传入的 `road_frame_normal`
  覆盖 `+0x154..+0x15C`（`sub_4F63D0` 的 `v7 = racer[44..46]` = +0xB0）；
  其它分支用 `sub_547030` cross 重建。
- 读者：`sub_501860:261-269/294-331` 用 `+0x148/+0x154/+0x160` 三行/列将
  `+0x428..`、`+0x434..`、`+0x440..` 向量变换到 velocity / angular acceleration；
  `sub_4FF350:11` 读取 `+0x148` 调 `sub_5470C0`；`sub_4F4D90`（repo survey 名
  `WheelContactPoints`）用该 frame 计算 4 个 wheel contact points。
- pairfinal racer0：right=(-0.5862878,3.7627e-7,-0.8101029)、
  up=(0.10217285,0.99197388,-0.07394409)、forward=(0.80363333,-0.12612814,-0.58160573)。
  注意 5 dump×8 racer 的该 frame 不是严格正交（最大 |dot−I|≈0.018），本轮不将其
  描述为 rigid orthonormal，只标为 handling-frame basis。
- 覆盖变化：Racer fields 56→**59**，covered 299→**335 B/racer**，unknown
  2473→**2437 B/racer（87.91%）**，gaps 21→**22**，aligned words 618→**609**
  （zero 347、constant-nonzero 18、per-racer 10、varies 234，另 1 B unaligned）。
  两份 golden 再生并通过 `--check`；`cargo test -p nfs4-memory` **29 passed**；
  新增 `tools/memory_recon/test_racer_handling_frame_fields.py` 2 tests OK；
  extraction refresh **269 artifacts / 7,364,043 B**（state +3203 B）；余额 BIN
  `build/recon/agent_round334/racer_remaining_unknown.bin`（NFS4RUC2，19,528 B，
  SHA 667cbf25…），报告 `build/recon/agent_round334/stage1_progress_report.md`。

## 阶段 1：Racer last_road_position（0xE4..0xEC，Round 335）

从 Round334 后 Racer 剩余 UNKNOWN 的 0xD8..0xF8 动态簇中落 **1 个 f32x3
（12 B/racer）**，标 **verified**：

- `0xE4 last_road_position`：`sub_4F3BF0`（由 `sub_4F4310`
  road_zone_update_function 调用）在 road query 成功、surface（`*(a1[79]+8)&0x1F`）
  非 0/14（且 a1[78]!=0、a1[81]==0）时，把当前 position
  float[2..4]（+0x08/+0x0C/+0x10）复制到 float[57..59]
  （+0xE4/+0xE8/+0xEC）；`sub_4F4590:47-49` 初始化时也写同一快照。
- Reader：`sub_4F3E40`（`collision_reaction` sub_45E2B0 调用）重新在当前位置做
  `sub_439FE0` road query；当结果无效（v8[16]==0 或 surface 0/14 或 v8[19]!=0）时，
  把 +0xE4/+0xE8/+0xEC 复制回 position +0x08/+0x0C/+0x10，并清 velocity x/z
  （+0x14/+0x1C）。pairfinal racer0 快照=(-80.7911,8.2884,64.9521) 相对 live
  position (-80.7891,8.2881,64.9507) 稍有滞后；gstate 静态帧 8/8 与 position 完全相等。
- 覆盖变化：Racer fields 59→**60**，covered 335→**347 B/racer**，unknown
  2437→**2425 B/racer（87.48%）**，gaps 22→**23**，aligned words 609→**606**
  （zero 347、constant-nonzero 18、per-racer 10、varies 231，另 1 B unaligned）。
  两份 golden 再生并通过 `--check`；`cargo test -p nfs4-memory` **30 passed**；
  新增 `tools/memory_recon/test_racer_last_road_position_fields.py` 3 tests OK；
  extraction refresh **269 artifacts / 7,365,094 B**（state +1051 B）；余额 BIN
  `build/recon/agent_round335/racer_remaining_unknown.bin`（NFS4RUC2，19,432 B，
  SHA 6dc7b400…），报告 `build/recon/agent_round335/stage1_progress_report.md`。

## 阶段 1：Racer rigid-body mass / inertia / extents（0x20..0xA0，Round 336）

Round335 后 Racer 剩余 UNKNOWN 中落 **13 个字段 = 52 B/racer**，全部 **verified**。
来源是 `sub_4F4A20`（被 `sub_4448D0` 调用，476B 刚体初始化）的写入公式及刚体/
碰撞读者的直接读取：

- `0x20 mass f32`、`0x24 inverse_mass f32`：`sub_4F4A20` 写 `a1+32=a4`（零→1000.0）
  和 `a1+36=1/mass`；`sub_45AB20` 读 `[eax+20h]`/`[eax+24h]` 做线性/角冲量；
  `sub_45B4C0` 用 `v78[8]` mass 做 `1/(m1+m2)`、动量项和 `v80[10]*v78[10]`。
- `0x64..0x6C inertia_xx/yy/zz f32`：`sub_4F4A20` 按 `dbl_59A49D=1/12`、
  `dbl_59A495=4.0` 及 dims a5/a6/a7 写惯量对角（a8=0/1/3 用盒体公式；a8=2
  用 flt_59A4A5/A9/AD/B1 的替代常数）；`0x70..0x78 inverse_inertia_xx/yy/zz`
  为严格 `1.0/inertia_*`。直接 reader：`sub_501860:300` 读 `*(v86+116)` =
  `racer+0x74` inverse_inertia_yy，乘 `racer+0x20` mass 与扭矩常数生成 v73/
  角加速度（+0x2DC..）。pairfinal racer0 inertia=(2920.1152,3247.4119,756.0360)，
  inverse=(0.0003424522,0.0003079375,0.0013226883)，6 组 5 distinct car 值。
- `0x90..0x98 body_extent_x/y/z f32`：writer `sub_4F4A20` 从 a5/a6/a7 写
  a1+144/148/152；`sub_4448D0` 传入 `RacerInfo+0x58/0x5C/0x60` 的已证 body
  extents；reader `sub_45DC20`（`CollisionHull`）读 +0x90/94/98 作为 ±half extent
  构造 14-point collision hull。pairfinal racer0=(0.99999994,0.62909418,2.2349999)，
  与 RacerInfo 完全相等。
- `0x9C bounding_radius f32`：writer `sub_4F4A20` 写 `a1+156=sub_547600(extent)`；
  `sub_547600` 返回 sqrt(x²+y²+z²) → norm(extents)；reader `sub_45E1B0:22`
  读 `*(a1+156)+*(v2+156)` 作为 broad-phase radius sum 并与 |dx|/|dy|/|dz| 比较；
  pairfinal racer0=2.5280395 = sqrt(0.99999994²+0.62909418²+2.2349999²)。
- `0xA0 body_shape_type u32`：`sub_4F4A20` 写 `a1+160=a8`（决定惯量公式/形状），
  caller `sub_4448D0` 传 1；reader `sub_45DC20` switch `*(DWORD*)(a1+160)` 选
  hull 顶点布局（case1..3）；5 dump×8 racer 全为 1。

覆盖变化：Racer fields 60→**73**（+13），covered 347→**399 B/racer**，unknown
2425→**2373 B/racer（85.61%）**，gaps 仍 **23**，aligned words 606→**593**
（zero 347、constant-nonzero 17、per-racer 10、**varies 219**，另 1 B unaligned）。
两份 golden 再生并通过 `--check`；`cargo test -p nfs4-memory` **31 passed**；
新增 `tools/memory_recon/test_racer_rigid_body_fields.py` 2 tests OK；extraction
refresh **269 artifacts / 7,369,586 B**（state +4492 B）；余额 BIN
`build/recon/agent_round336/racer_remaining_unknown.bin`（NFS4RUC2，19,016 B，
SHA b22ae483…），报告 `build/recon/agent_round336/stage1_progress_report.md`。

## 阶段 1：Racer local_road_normal + orientation renormalization state（0x7C..0x8C，Round 337）

Round336 后 Racer 剩余 UNKNOWN 的 0x7C..0x90 动态簇落 **3 个字段 = 17 B/racer**，
全部 **verified**：

- `0x7C local_road_normal f32x3`：`sub_4F3640`（`sub_4F6EF0`/
  orientation_update_function 末尾调用）用 `sub_5470C0` 做点积；IDA disasm
  0x4F3653..0x4F3698 确认 EAX=racer+0x34 right、+0x40 up、+0x4C forward，
  EDX=racer+0xB0 road_frame_normal，结果存 +0x7C/+0x80/+0x84。即 road normal
  在 Racer right/up/forward 局部坐标中的 3 个分量。`sub_4F4590:54-56` 初始化为
  (0,1,0)；reader：`sub_4F36B0:41-43` 取 abs 分量做 hull/cull 判定，
  `sub_4F60A0:43` 测 +0x80 > 0.75，`sub_50BA00:16` 测 +0x80 <0.9 并用
  flt_59E2C7 缩放 +0x80。pairfinal racer0=(-3.72529e-9,0.99991918,-3.81991e-5)；
  8/8 tester 校验 local_road_normal == (dot(right,normal), dot(up,normal),
  dot(forward,normal))。
- `0x88 orientation_renorm_timer u8`：`sub_4F48D0` 初始置 0；`sub_4F6EF0`
  （64 from sub_4F7020 / 32 from sub_4F7000）在 `racer+0x8C > 0.03125` 或
  `--*(BYTE*)(racer+136)==0` 时调用 sub_5076B0、置 byte136=n（32/64）并把
  0x8C 清 0；是周期性 orientation 重归一化倒计时（初始 0 经 pre-decrement 为
  255，pairfinal racer0=0、racer1=213、racer7=215）。同 dword 的 0x89..0x8B
  未被引用，保持 UNKNOWN。
- `0x8C orientation_accumulator f32`：`sub_4F6DD0:23` `*a5 += |a2|+|a3|+|a4|`；
  `sub_4F6EF0` 传 v7+35（float* ⇒ byte0x8C）并在 > dbl_59A58D（0.03125）时
  清零重归一化；pairfinal racer0=0.0、racer1=0.0258908、racer7=0.0198587。

覆盖变化：Racer fields 73→**76**，covered 399→**416 B/racer**，unknown
2373→**2356 B/racer（84.99%）**，gaps 仍 **23**（0x7C..0x90 缩成 0x89..0x8C
3 B），aligned unknown words 593→**588**（zero 347、constant-nonzero 17、
per-racer 10、**varies 214**，unaligned 4 B = 0x44F + 0x89..0x8C）。
两份 golden 再生并通过 `--check`；`cargo test -p nfs4-memory` **32 passed**；
新增 `tools/memory_recon/test_racer_local_road_normal_fields.py` 2 tests OK；
extraction refresh **269 artifacts / 7,371,454 B**（state +1868 B）；余额 BIN
`build/recon/agent_round337/racer_remaining_unknown.bin`（NFS4RUC2，18,880 B，
SHA d65d8cf3…），报告 `build/recon/agent_round337/stage1_progress_report.md`。

## 阶段 1：Racer QueryRoad 结果缓存（0xFC..0x144，Round 338）

Round337 后从 Racer 0xFC..0x148 UNKNOWN 簇落 **12 个字段 = 72 B/racer**，全部
**verified**。`sub_439FE0`（`QueryRoad`，a2=racer+0xF8）负责写入命中/未命中结果：

- `0xFC road_query_block_index i32`：命中时写 a2+4=v18（road-block 扫描索引，
  `dword_5E05B4[378*v18]`；pairfinal racer0=133=road_node 1065>>3；全 5 dump×8
  racers 实测 0/133/134/135）。
- `0x100 road_query_point f32x3`：sub_439FE0 把查询点 a1[0..2] 复制到
  a2+8/12/16（命中行 123-125；未命中 fallback 行 160-162）；caller
  `sub_4F3BF0`/`sub_4F3E40` 传 racer+0x08 作 a1、racer+0xF8 作 a2。
  pairfinal racer0 保存前一次查询点 (-80.883934,8.173211,65.019348)，不同于
  live position (-80.789093,8.288075,64.950691)。
- `0x10C/0x110/0x114/0x118 road_hit_vertex_0..3_ptr ptr32`：sub_439FE0 命中路径
  用多边形 index table v23[0..3] 计算 v24..v27=(float*)(12*index+v36[28])，
  存 a2+20/24/28/32；cached fast path 重新读取并 deref 这些指针做 point-in-quad；
  pairfinal racer0 分别=0x05DA7A85/0x05DA7ACD/0x05DA7B2D/0x05DA7B39。
- `0x11C road_hit_normal f32x3`、`0x128 road_hit_forward f32x3`：命中时分别从
  polygon record v22+10/+12/+14 与 +16/+18/+20 的 signed 16-bit 定点经
  `(2*(x>>16))*flt_5929F9` 解出两个 3D 向量；racer0 为
  (0.102173,0.991974,-0.073944) / (0.803589,-0.12616,-0.581573)。移动态
  racer1 的 hit normal=(0.0934,0.9932,-0.0682)、hit forward=(0.8021,-0.1157,
  -0.5858) 与 vehicle up/forward 不同，证为命中面 normal/tangent 而非车身姿态。
- `0x134 road_block_ptr ptr32`：a2+60=v36=&dword_5E05B4[378*v18]；pairfinal
  racer0=0x0061173C = 0x005E05B4+4*378*133，8/8 racers 满足该等式；
  reader `sub_45D8C0:38` 取 *(racer+0x134)+1448 作为 polygon 数量。
- `0x138 road_polygon_indices_ptr ptr32`：a2+64=v23=(u16*)(13* *(u16*)(v22+10)+
  v36[15]) 即命中 polygon 的 4 个顶点索引表；reader `sub_4F3BF0` 检查
  racer+0x138 !=0；racer0=0x05DA9118。
- `0x13C road_polygon_ptr ptr32`：a2+68=v22=24*polygon_index+v36[360]，
  24-byte polygon record；其 +8 surface byte 被 `sub_4F4310:24`、`sub_449160:11`
  读取；racer0=0x05DA8885。
- `0x144 road_query_fallback_code i32`：命中设0；miss 时写
  `sub_439F10(point, *a2)`，该函数按 VRoad side test 返回 2 或 8（off-road
  fallback codes）；readers `sub_4F3BF0`（a1[81]==0 要求）、`sub_4F3E40`
  （v8[19]!=0 视为 invalid road）；pairfinal 全部 40 样本为 0（无 miss 实例），
  writer 的 2/8 分支仍在反编译中明确。

覆盖变化：Racer fields 76→**88**（+12），covered 416→**488 B/racer**，unknown
2356→**2284 B/racer（82.40%）**，gaps 仍 **23**（0xFC..0x148 缩成
0x140..0x144 4 B，对应两个 word flags 未落），aligned words 588→**570**
（zero 346、constant-nonzero 17、per-racer 10、**varies 197**，unaligned 4 B）。
两份 golden 再生并通过 `--check`；`cargo test -p nfs4-memory` **33 passed**；
新增 `tools/memory_recon/test_racer_road_query_fields.py` 2 tests OK；extraction
refresh **269 artifacts / 7,377,435 B**（state +5981 B）；余额 BIN
`build/recon/agent_round338/racer_remaining_unknown.bin`（NFS4RUC2，18,304 B，
SHA c8942a10…），报告 `build/recon/agent_round338/stage1_progress_report.md`。

## 阶段 1：Racer wheel contact positions（inferred）+ QueryRoad word flags（Round 339）

Round338 后 Racer 剩余 UNKNOWN 中落 **6 字段 = 52 B/racer**：

- `0x16C/0x178/0x184/0x190 wheel_contact_position_0..3 f32x3`（**inferred**，共48 B）：
  `sub_4F4D90`（docs/research/repo-survey-nfs4.md:682 名 `WheelContactPoints`；
  由 `sub_4F63D0` 从 `sub_4F64E0/velocity_update_function` 调）用 handling frame
  (`0x148/0x154/0x160` rows)、body extents (`0x90/0x94/0x98`) 及 0x44/0x4A 等
  方向构造四个接触点，按 writer 顺序写 v69[91]=+0x16C、[94]=+0x178、
  [97]=+0x184、[100]=+0x190（front/rear center ± lateral vector 的四组合）。
  pairfinal racer0 = (-78.47294,7.38244,64.50885)、(-79.64552,7.38244,62.88864)、
  (-82.06518,7.94624,67.10863)、(-83.23775,7.94624,65.48842)。**writer/几何直接，但
  在 re/decompiled/all 中未找到这四个存储点的直接 reader（sub_4F4D90 return 被
  caller 忽略），因此 confidence 标 inferred**。
- `0x140 road_node_changed_flag u16`、`0x142 road_polygon_changed_flag u16`（4 B）：
  `sub_439FE0` QueryRoad hit path 在 road_node (`*(DWORD*)a2`) 改变时置 a2+72=1，
  在 polygon index-table pointer `a2+64` 改变时置 a2+74=1；cached fast path 清零
  两 word。readers：`sub_44E150:27` 当 `*(WORD*)(v5+320)!=0` 调 sub_44DEF0 并比较
  racer+508；`sub_4F4310:21` 当 `*(WORD*)(racer+322)!=0` 调 sub_4F3D60 刷新
  road_frame。pairfinal 全部 8 racers 两 word=0。为落该 u16 字段，本轮在
  `crates/nfs4-memory/src/symbols.rs` 的 FieldType 加 `U16`（size2），并在
  `extract.rs::decode_field` 加 little-endian u16 解码（crate 内建，没有 engine改动）。

覆盖变化：Racer fields 88→**94**，covered 488→**540 B/racer**，unknown
2284→**2232 B/racer（80.52%）**，gaps 23→**22**（0x140..0x144 全填；0x16C..0x1E8
缩成 0x19C..0x1E8 76 B），aligned words 570→**557**（zero 346、constant-nonzero 17、
per-racer 10、**varies 184**，unaligned 4 B）。两份 golden 再生并通过 `--check`；
`cargo test -p nfs4-memory` **34 passed**；新增
`tools/memory_recon/test_racer_wheel_contacts_fields.py` 2 tests OK；extraction
refresh **269 artifacts / 7,382,451 B**（state +5016 B）；余额 BIN
`build/recon/agent_round339/racer_remaining_unknown.bin`（NFS4RUC2，17,888 B，
SHA 79ee6de6…），报告 `build/recon/agent_round339/stage1_progress_report.md`。

## 阶段 1：Racer road_height / road_clearance / planar_speed（0xD8、0xDC、0x19C，Round 340）

Round339 后 Racer 剩余 UNKNOWN 中落 **3 个 f32 = 12 B/racer**，全部 **verified**：

- `0xD8 road_height f32`：`sub_4F64E0`（velocity_update_function，scheduler A prio30）
  `sub_4F3DD0(racer)` 的 FPU 返回写至 racer+0xD8（float[54]，lines24-29）；
  `sub_461DC0:13-15` 同样写 `sub_4E9A50(a2, racer+0xC8)` 的结果；
  repo survey:680 将 0x4F3DD0/0x4E9A50 命名 RoadHeight；reader `sub_4F5FD0:27`
  `v9[54]+ceilingHeight < position.y` 决定 ceiling contact。pairfinal racer0
  =7.6643138（gstate=7.6767731），沿网格 7.664..-0.0313。
- `0xDC road_clearance f32`：`sub_4F64E0` 调 `sub_4F3FC0(racer)` 写 racer+0xDC
  （float[55]，lines31-35）；`sub_461DC0:17-19` 同；repo survey:680 名
  RoadClearance；reader `sub_45D8C0:55` 比较 `v28*flt_593931 > v24[55]` 判定
  路边物体接触，`sub_4F4590:59-61` 初始化时从 +0xDC 减去 position.y。
  pairfinal racers0..6=0.0、racer7=0.000320315；gstate 全0。
- `0x19C planar_speed f32`：`sub_4F64E0` 调完 sub_4F60A0 后用
  `sqrt(velocity.x^2 + velocity.z^2)`（+0x14/+0x1C）写 racer+0x19C（float[103]）；
  `sub_461DC0:29-39` 同样公式；readers `sub_4F60A0:43` 测 `*(int*)(racer+412)>10.0f`，
  `sub_44B3E0:11-15` 用 0x19C 阈值触发轮胎/路面效果，`sub_4493F0:10`、
  `sub_44C430:780` 读它。pairfinal racer0=0.1568068、racer1=5.6736236；该快照
  值在最后一次速度更新前算出，因此略小于 `sqrt(current vx²+vz²)`（差 ≤0.34），
  测试以相对误差断言而非精确等值。

覆盖变化：Racer fields 94→**97**，covered 540→**552 B/racer**，unknown
2232→**2220 B/racer（80.09%）**，gaps 仍 **22**（0xD8..0xE4 缩成 0xE0..0xE4 4 B；
0x19C..0x1E8 缩成 0x1A0..0x1E8 72 B），aligned words 557→**554**（zero 346、
constant-nonzero 17、per-racer 10、**varies 181**，unaligned 4 B）。两份 golden
再生并通过 `--check`；`cargo test -p nfs4-memory` **35 passed**；新增
`tools/memory_recon/test_racer_road_height_fields.py` 2 tests OK；extraction
refresh **269 artifacts / 7,383,407 B**（state +956 B）；余额 BIN
`build/recon/agent_round340/racer_remaining_unknown.bin`（NFS4RUC2，17,792 B，
SHA a6396c87…），报告 `build/recon/agent_round340/stage1_progress_report.md`。

## 阶段 1：Racer per-wheel force/grip scale arrays（0x518..0x538，Round 341）

Round340 后从 Racer 剩余 UNKNOWN 的 0x46c..0x548 段落 **8 个 f32 = 32 B/racer**，
全部 **inferred**（writer/读法精确，语义名取最优读法）：

- `0x518/0x51C/0x520/0x524 wheel_force_scale_0..3 f32`：`sub_4FF6B0`（由
  `sub_501860`/StepVehicleHandling 调用）写 racer+1304/+1308/+1312/+1316；
  `v8=(1-racer[1400]*flt_59BC00)*spec[516]`，低速分支给 4 轮同一 `v6=v8+1.0`，
  高速分支按 racer+0x43C 与 flt_59BC28/2C 给前/后不同因子。
  reader `sub_501860:231-243` 读 `*(float*)(racer+4*i+1304)` 作为每轮 force 乘数
  （v29/v37/v55/v46 及 local wheel factor）。
- `0x528/0x52C/0x530/0x534 wheel_grip_scale_0..3 f32`：`sub_4FF6B0` 初始化
  racer+1320/+1324/+1328/+1332 为 v13=clamp(racer+0xB4 road_frame_normal.y,
  0.75, 1.0)，再对 i=0..3 从 surface id（无 wheel context 时 racer+0x1D8）
  取 v9=dword_5C0820[surface] surface grip，v10=v9*v13，将 `v10*dbl_59BC08...`
  加到每轮 +1320 上并再乘 v9；reader `sub_501860:219` 用
  `*(float*)(racer+4*i+1320)` 作为每轮 grip 乘数。
- 实测 pairfinal **只有 racer0（玩家）** 非零：force scale 4×1.002249956，
  grip scale 4×1.239967346；racers1..7 在该快照 8 个值全为0（5 个 dumps 的
  非零 racer 也仅 racer0，说明 AI 路径未走 StepVehicleHandling 这套 player-only
  设置；不把其余 7 车的0误当未定义）。

覆盖变化：Racer fields 97→**105**，covered 552→**584 B/racer**，unknown
2220→**2188 B/racer（78.93%）**，gaps **22→23**（0x46c..0x548 被切成
0x46c..0x518 172 B 与 0x538..0x548 16 B），aligned words 554→**546**
（zero 346、constant-nonzero 17、per-racer **2**、varies 181，unaligned 4 B）。
两份 golden 再生并通过 `--check`；`cargo test -p nfs4-memory` **36 passed**；
新增 `tools/memory_recon/test_racer_wheel_scales_fields.py` 2 tests OK；
extraction refresh **269 artifacts / 7,385,799 B**（state +2392 B）；余额 BIN
`build/recon/agent_round341/racer_remaining_unknown.bin`（NFS4RUC2，17,536 B，
SHA a966ccb3…），报告 `build/recon/agent_round341/stage1_progress_report.md`。

## 阶段 1：Racer lateral_offset（0x818，Round 342）

从 Round341 后 Racer 剩余 UNKNOWN 的 0x7FC..0x820 段落 **1 个 f32 = 4 B/racer**，
**verified**：

- `0x818 lateral_offset f32`：`sub_44E150`（per-racer road-progress task，
  遍历 dword_661A88 racers）lines15-16 调用 `sub_4F67D0(v5)` 并把结果 v2 写入
  racer+2072（0x818）。`sub_4F67D0` IDA 反汇编 0x4F67FB..0x4F683A 确认：
  取 VRoad[road_node].refpoint（3 floats），在 var_24 形成
  `racer.position(+0x08) - refpoint`，再以 EAX=racer+0xA4 `road_frame_right`、
  EDX=&var_24 调 `sub_5470C0`（点积）——即
  `dot(position - VRoad.refpoint, road_frame_right)`，道路参考点侧向有符号偏移。
  `sub_44E150` 还把 v2 用于 `+1476=sub_41CCE0(road_node,v2)` 与
  `+520=(int)(v2*dbl_5933AD)`。
  pairfinal racers `[−2.4987347, 2.4314799, −2.4740138, 2.4446797, −2.4620144,
  2.4666283, −2.4766665, 2.6515481]`（沿发车格左右交替）；当前帧
  `dot(current position - ref, current road_frame_right)` 与快照值相差 ≤0.009（
  一 tick 内位置更新的滞后），unittest 用 0.02 容差；racer0 精确相等。

覆盖变化：Racer fields 105→**106**，covered 584→**588 B/racer**，unknown
2188→**2184 B/racer（78.79%）**，gaps **23→24**（0x7FC..0x820 被切成
0x7FC..0x818 28 B 与 0x81C..0x820 4 B），aligned words 546→**545**
（zero 346、constant-nonzero 17、per-racer 2、**varies 180**，unaligned 4 B）。
两份 golden 再生并通过 `--check`；`cargo test -p nfs4-memory` **37 passed**；
新增 `tools/memory_recon/test_racer_lateral_offset_fields.py` 3 tests OK；
extraction refresh **269 artifacts / 7,386,168 B**（state +369 B）；余额 BIN
`build/recon/agent_round342/racer_remaining_unknown.bin`（NFS4RUC2，17,504 B，
SHA 18fd6f20…），报告 `build/recon/agent_round342/stage1_progress_report.md`。

## 阶段 1：Racer tire_curve_param_0..3（0x538..0x544，Round 343）

从 Round342 后 Racer 剩余 UNKNOWN 的 0x538..0x548 段落 **4 个 f32 = 16 B/racer**，
全部 **inferred**：

- `0x538/0x53C/0x540/0x544 tire_curve_param_0..3 f32`：`sub_4FCAD0`
  （CalibratePowertrain，survey §2.3.3）把三次 `sub_500750` 的 st0 返回写
  racer+1336/+1340/+1344（0x538/0x53C/0x540），把 `sub_500860` 的返回写
  racer+1348（0x544）。reader `sub_5008C0`（survey 名 ResolveLockedTire）
  读取 `*(DWORD*)(v34 + 4*(v34+0xE0 mode) + 1336)`；`sub_500AD0`（survey 名
  LimitTireForce）读 `*(float*)(a1 + 4*(a1+0xE0) + 0x538)` 并从轮胎 slip 中
  减去 v24*value。pairfinal 8 racers 均同一组 [0.05,0.3125,0.41666663,8.0]
  （4 个 drive-mode 的 tire slip/grip 曲线参数；label inferred，writer/readers exact）。

覆盖变化：Racer fields 106→**110**，covered 588→**604 B/racer**，unknown
2184→**2168 B/racer（78.21%）**，gaps **24→23**（0x538..0x548 gap 填完），aligned
words 545→**541**（zero 346、constant-nonzero **13**、per-racer 2、varies 180，
unaligned 4 B）。两份 golden 再生并通过 `--check`；`cargo test -p nfs4-memory`
**38 passed**；新增 `tools/memory_recon/test_racer_tire_curve_fields.py` 2 tests OK；
extraction refresh **269 artifacts / 7,387,560 B**（state +1392 B）；余额 BIN
`build/recon/agent_round343/racer_remaining_unknown.bin`（NFS4RUC2，17,376 B，
SHA f07c160c…），报告 `build/recon/agent_round343/stage1_progress_report.md`。

## 阶段 1：Racer road_surface_raw / road_surface_code（0x1D4/0x1D8，Round 344）

从 Round343 后 Racer 剩余 UNKNOWN 的 0x1A0..0x1E8 段落 **2 个 u32 = 8 B/racer**，
全部 **verified**：

- `0x1D4 road_surface_raw u32`、`0x1D8 road_surface_code u32`：`sub_4F4310`
  （road_zone_update_function，scheduler A prio6）lines24-29：
  if `*(DWORD*)(racer+0x138)!=0` then `v1=*(BYTE*)(*(DWORD*)(racer+0x13C)+8)`
  else `v1=1`; `*(DWORD*)(racer+0x1D4)=v1`; `*(DWORD*)(racer+0x1D8)=v1 & 0x1F`。
  即 +0x1D4 是 road_query_polygon_ptr 指向的 polygon 记录 +8 surface byte 的原始
  8-bit 值（query 指针为空时代入 1），+0x1D8 是其 5-bit surface code。
  readers：`sub_4FF6B0` 在无 wheel context 时取 `*(DWORD*)(a1+472)` 作为
  dword_5C0820 surface grip 表的索引；`sub_4F4D90` 同样读 +0x1D8 作默认 surface；
  多个 surface 阈值/判断函数读 +0x1D8。5 dump×8 racers 实测两字段均为 1
  （对应的 road_surface_raw=1 且 1&0x1F=1；writer 可按 polygon+8 产生其它 0..255）。

覆盖变化：Racer fields 110→**112**，covered 604→**612 B/racer**，unknown
2168→**2160 B/racer（77.92%）**，gaps **23→24**（0x1A0..0x1E8 被切成
0x1A0..0x1D4 52 B 与 0x1DC..0x1E8 12 B），aligned words 541→**539**
（zero 346、constant-nonzero **11**、per-racer 2、varies 180，unaligned 4 B）。
两份 golden 再生并通过 `--check`；`cargo test -p nfs4-memory` **39 passed**；
新增 `tools/memory_recon/test_racer_road_surface_fields.py` 2 tests OK；
extraction refresh **269 artifacts / 7,388,064 B**（state +504 B）；余额 BIN
`build/recon/agent_round344/racer_remaining_unknown.bin`（NFS4RUC2，17,312 B，
SHA bd41a2f3…），报告 `build/recon/agent_round344/stage1_progress_report.md`。

## 阶段 1：Racer support_radius（0x214，Round 345）

从 Round344 后 Racer 剩余 UNKNOWN 的 0x1FC..0x218 段落 **1 个 f32 = 4 B/racer**，
**inferred**：

- `0x214 support_radius f32`：`sub_44E150` line 14 写
  `*(float*)(v5+532)=sub_44DFD0(v5,a2)`；`sub_44DFD0` 计算
  `|dot(a2, racer+0x34 right)|*racer+0x90 body_extent_x + |dot(a2,racer+0x40 up)|*
  racer+0x94 body_extent_y + |dot(a2,racer+0x4C forward)|*racer+0x98 body_extent_z`
  （float 索引 13/16/19、36/37/38），即定向车身盒沿方向 a2 的 support distance；
  存到 racer+532=0x214。best reading: oriented-box support radius；writer/公式精确，
  未找到存储 0x214 的直接消费者，标 inferred。
  pairfinal racers `[0.9998184,1.3071153,1.0578723,1.3145978,1.0304928,1.1821985,
  1.0516292,1.2630308]`（5 dump×8 racers 值随方向/车身变化）。

覆盖变化：Racer fields 112→**113**，covered 612→**616 B/racer**，unknown
2160→**2156 B/racer（77.78%）**，gaps 仍 **24**（0x1FC..0x218 缩成
0x1FC..0x214 24 B），aligned words 539→**538**（zero 346、constant-nonzero 11、
per-racer 2、**varies 179**，unaligned 4 B）。两份 golden 再生并通过 `--check`；
`cargo test -p nfs4-memory` **40 passed**；新增
`tools/memory_recon/test_racer_support_radius_fields.py` 2 tests OK；extraction
refresh **269 artifacts / 7,388,431 B**（state +367 B）；余额 BIN
`build/recon/agent_round345/racer_remaining_unknown.bin`（NFS4RUC2，17,280 B，
SHA 90eba98c…），报告 `build/recon/agent_round345/stage1_progress_report.md`。

## 阶段 1：Racer driving_direction_flag（0x554，Round 346）

从 Round345 后 Racer 剩余 UNKNOWN 的 0x554..0x580 段落 **1 个 u32 = 4 B/racer**，
**inferred**：

- `0x554 driving_direction_flag u32`：`sub_44E150` lines 22-24 写
  `*(DWORD*)(v5+1364) = (dot(racer.forward @0x4C, VRoad[road_node].forward)
  comparison with 0.0) XOR dword_7C4CF0`。IDA 反汇编 0x44E1FD..0x44E288
  确认：EDX=&VRoad.forward（从 84-byte VRoad record 的 +0x18/+0x1C/+0x20 装载），
  EAX=racer+0x4C，call sub_5470C0 后 fldz/fcompp，再 XOR 全局反向设置；
  结果写 racer+1364=0x554。readers：`sub_401810:16` 在 flags&4 时读
  `*(DWORD*)(v2+1364)==0` 设定 dword_5CB418，再与 sub_41C9C0 的 sector 方向
  合成 dword_5CB424；`sub_40BDF0:70-74` 用此 flag 设置/清除 Racer flags 的
  +0x5A9 bit0x2，并复制给另一 racer。best reading: driving-direction/heading
  alignment flag（label inferred，writer/readers exact）。5 dump×8 racers 的
  观测值全为0（writer 可通过 XOR 产生1）。

覆盖变化：Racer fields 113→**114**，covered 616→**620 B/racer**，unknown
2156→**2152 B/racer（77.63%）**，gaps 仍 **24**（0x554..0x580 缩成
0x558..0x580 40 B），aligned words 538→**537**（zero **345**、constant-nonzero 11、
per-racer 2、varies 179，unaligned 4 B）。两份 golden 再生并通过 `--check`；
`cargo test -p nfs4-memory` **41 passed**；新增
`tools/memory_recon/test_racer_driving_direction_fields.py` 2 tests OK；
extraction refresh **269 artifacts / 7,388,727 B**（state +296 B）；余额 BIN
`build/recon/agent_round346/racer_remaining_unknown.bin`（NFS4RUC2，17,248 B，
SHA 4c718a32…），报告 `build/recon/agent_round346/stage1_progress_report.md`。

## 阶段 1：Racer road_lane_index / left_extent / right_extent（0x5C4/0x5C8/0x5CC，Round 347）

从 Round346 后 Racer 剩余 UNKNOWN 的 0x5B8..0x7F8 段落 **3 个 i32 = 12 B/racer**，
全部 **inferred**：

- `0x5C4 road_lane_index i32`：`sub_41D0D0` line11 与 `sub_44E150` line17 写
  `*(DWORD*)(racer+1476)=sub_41CCE0(racer.road_node(+248), *(float*)(racer+2072)=
  racer+0x818 lateral_offset)`。`sub_41CCE0(a1=road_node,a2)` 按 a2 正负选 VRoad
  row 的 side offset（+60 或 +56，flt_591FA0 标度），用 `(int)(v4*flt_591FA4)` 索
  `dword_5CCF50`，返回 `(int)(scaled residual)+6/7` 并 clamp 0..13：把有符号
  lateral offset 映射成 road-lane/zone 索引。reader `sub_403C50:6-9` 把
  racer+1476 与 VRoad row +68/+72 阈值比较后更新计数器；其它 road tests 也分支
  使用它。pairfinal racers 0,2,4,6=6、1,3,5,7=7。
- `0x5C8 road_lane_index_left_extent i32`：sub_41D0D0 写
  racer+1480=sub_41CCE0(road_node, lateral_offset - support_radius(0x214) +
  dbl_591FB0)，即车身盒左侧横向边界的 lane 索引；pairfinal 与中心行同值 6/7。
- `0x5CC road_lane_index_right_extent i32`：sub_41D0D0 写
  racer+1484=sub_41CCE0(road_node, lateral_offset + support_radius +
  dbl_591FB8)，右侧边界 lane 索引；pairfinal 与中心行同值 6/7。
  labels inferred（road-lane/zone 语义为最优读法，writer/公式/读者精确）。

覆盖变化：Racer fields 114→**117**，covered 620→**632 B/racer**，unknown
2152→**2140 B/racer（77.20%）**，gaps **24→25**（0x5B8..0x7F8 被切成
0x5B8..0x5C4 12 B 与 0x5D0..0x7F8 552 B），aligned words 537→**534**
（zero 345、constant-nonzero 11、per-racer 2、**varies 176**，unaligned 4 B）。
两份 golden 再生并通过 `--check`；`cargo test -p nfs4-memory` **42 passed**；
新增 `tools/memory_recon/test_racer_road_lane_fields.py` 2 tests OK；extraction
refresh **269 artifacts / 7,389,647 B**（state +920 B）；余额 BIN
`build/recon/agent_round347/racer_remaining_unknown.bin`（NFS4RUC2，17,152 B，
SHA 48bcf1c5…），报告 `build/recon/agent_round347/stage1_progress_report.md`。

## 阶段 1：Racer heading_q10（0x208，Round 348）

从 Round347 后 Racer 剩余 UNKNOWN 的 0x1FC..0x214 段落 **1 个 i32 = 4 B/racer**，
**verified**：

- `0x208 heading_q10 i32`：`sub_44E150` 写 racer+520；IDA 反汇编
  0x44E1A8..0x44E1CF 确认：push [racer+0x168]、[racer+0x160]
  （Round334 handling_frame_forward 的 z/.x）；call sub_547250
  (=atan2(a1,a2)/(2π), dbl_5A9E78=0.15915494)，fmul dbl_5933AD=1024.0，fistp 整数，
  存 [edx+0x208]。即 `heading_q10 = int(atan2(forward.x,forward.z)/(2π)*1024)`，
  车辆 heading 的 1/1024 turn 整数角。pairfinal racer0=358（与 road_heading_q10 同位），
  racers1..7=[336,363,337,366,345,368,347]；与当前 handling_frame_forward 的
  atan2 值相差 ≤3（快照在该 tick 后续 forward 更新前写入）。
  readers：`sub_401CD0:18-25` 读 racer+520（<=0加512，乘 dbl_591057），
  `sub_41AC70:12` 传 sub_4E9D20，`sub_4FD580:40` 读它。

覆盖变化：Racer fields 117→**118**，covered 632→**636 B/racer**，unknown
2140→**2136 B/racer（77.06%）**，gaps **25→26**（0x1FC..0x214 被切成
0x1FC..0x208 12 B 与 0x20C..0x214 8 B），aligned words 534→**533**
（zero 345、constant-nonzero 11、per-racer 2、**varies 175**，unaligned 4 B）。
两份 golden 再生并通过 `--check`；`cargo test -p nfs4-memory` **43 passed**；
新增 `tools/memory_recon/test_racer_heading_fields.py` 2 tests OK；extraction
refresh **269 artifacts / 7,389,871 B**（state +224 B）；余额 BIN
`build/recon/agent_round348/racer_remaining_unknown.bin`（NFS4RUC2，17,120 B，
SHA ef55285f…），报告 `build/recon/agent_round348/stage1_progress_report.md`。

## 阶段 1：Racer ai_power_factor（0x81C，Round 349）

从 Round348 后 Racer 剩余 UNKNOWN 的 0x81C..0x820 小段落 **1 个 f32 = 4 B/racer**，
**inferred**：

- `0x81C ai_power_factor f32`：`sub_411230`（AI speed/power driver helper）
  lines 41-63：v8=sub_4107B0(a1)（排名/时间/AI风格技能系数，ledger 已验证）、
  v12=sub_41D820()（双人模式 ×1.05）、v10=sub_41D1F0()（selector 因子）；
  `*(float*)(a1+2076)=v8*v8*v12*v10`，随后 clamp 1.0（普通）或1.1（limit路径），
  乘 sub_4108E0 因子后最终 `*(float*)(a1+2052) *= *(float*)(a1+2076)`。
  即 0x81C 是 AI 动力/速度缩放因子（0x81C × 0x804 target/limit）。
  `sub_419530:24` 将 +2076 重置 1.0。pairfinal 8 racers
  `[1.0,0.924,0.8008,0.924,0.836,0.924,0.81092,0.8008]`；5 dump×8 值随 AI/排名/
  时间档变化。Confidence inferred：公式/helper 语义与 reset 可证，但除
  sub_411230 自身外未找到独立读取存储 0x81C 的消费者；短名为最优读法。

覆盖变化：Racer fields 118→**119**，covered 636→**640 B/racer**，unknown
2136→**2132 B/racer（76.91%）**，gaps **26→25**（0x81C..0x820 4 B gap 填完），
aligned words 533→**532**（zero 345、constant-nonzero 11、per-racer 2、
**varies 174**，unaligned 4 B）。两份 golden 再生并通过 `--check`；
`cargo test -p nfs4-memory` **44 passed**；新增
`tools/memory_recon/test_racer_ai_power_factor_fields.py` 2 tests OK；extraction
refresh **269 artifacts / 7,390,232 B**（state +361 B）；余额 BIN
`build/recon/agent_round349/racer_remaining_unknown.bin`（NFS4RUC2，17,088 B，
SHA d6425db1…），报告 `build/recon/agent_round349/stage1_progress_report.md`。

## 阶段 1：Racer speed_target（0x804，Round 350）

从 Round349 后 Racer 剩余 UNKNOWN 的 0x7FC..0x818 段落 **1 个 f32 = 4 B/racer**，
**inferred**：

- `0x804 speed_target f32`：`sub_411230`（AI speed/power helper）lines14-35：
  从 `sub_41C500()`（84.0 基础/表值，双人 ×1.05）算 `*(float*)(a1+2052)`；
  当值 >67.0545 时用 `racer+0x6B0` 因子外推，再用 `*(spec+384)*v12` 作 cap 并
  双人再 ×1.05；line63 再乘 `ai_power_factor`(0x81C)。多个 AI/道路 routine 写
  同一 +2052（`sub_401670` 写 `sub_41D600()*a2+a3`）；`sub_403430` 调
  sub_401670(a1,1.19,0.0) 后把 `*(float*)(a1+2052)` 复制到 `speed_signed`(0x820)
  并取 abs 写 `speed_mps`(0x824)。公式/读写器精确；best reading: AI/road
  target speed（target 在 speed_signed copy 前）。pairfinal racers
  `[0,73.42761,62.69216,75.66534,59.26311,67.30922,66.40533,62.69216]`；
  racer0=0（player path）。

覆盖变化：Racer fields 119→**120**，covered 640→**644 B/racer**，unknown
2132→**2128 B/racer（76.77%）**，gaps **25→26**（0x7FC..0x818 被切成
0x7FC..0x804 8 B 与 0x808..0x818 16 B），aligned words 532→**531**
（zero 345、constant-nonzero 11、per-racer 2、**varies 173**，unaligned 4 B）。
两份 golden 再生并通过 `--check`；`cargo test -p nfs4-memory` **45 passed**；
新增 `tools/memory_recon/test_racer_speed_target_fields.py` 2 tests OK；
extraction refresh **269 artifacts / 7,390,563 B**（state +331 B）；余额 BIN
`build/recon/agent_round350/racer_remaining_unknown.bin`（NFS4RUC2，17,056 B，
SHA ecbcd1f8…），报告 `build/recon/agent_round350/stage1_progress_report.md`。

## 阶段 1：Racer lane_speed_base（0x808，Round 351）

从 Round350 后 Racer 剩余 UNKNOWN 的 0x808..0x818 段落 **1 个 f32 = 4 B/racer**，
**inferred**：

- `0x808 lane_speed_base f32`：`sub_403430` lines60-110 从当前 VRoad row 计算
  `*(float*)(a1+808)`：按行驶方向取 row+60 right_lane_width 或 row+56 left_lane_width、
  row+72 right_lane_count 或 row+68 left_lane_count；以 local var_C 缩放 lane_count
  并加 `var_C*dbl_5910E7`（反向/方向符号），写 racer+0x808；随后置
  racer+0x5E0(0x5E0)=1.0、加到 racer+0x808，再调
  `sub_401670(a1,1.19,0.0)`、把 +2052 复制到 speed_signed(0x820) 并 abs 到
  speed_mps(0x824)。因此 0x808 是 road lane count/width 派生的速度基底项
  （后续由 +0x5E0 调整并参与 speed target 链）；best reading lane_speed_base。
  pairfinal racer0=0（player）、racer1..6=-2.0、racer7=-2.25（5 dump×8 变化）。

覆盖变化：Racer fields 120→**121**，covered 644→**648 B/racer**，unknown
2128→**2124 B/racer（76.62%）**，gaps 仍 **26**（0x808..0x818 缩成
0x80C..0x818 12 B），aligned words 531→**530**（zero 345、constant-nonzero 11、
per-racer 2、**varies 172**，unaligned 4 B）。两份 golden 再生并通过 `--check`；
`cargo test -p nfs4-memory` **46 passed**；新增
`tools/memory_recon/test_racer_lane_speed_base_fields.py` 2 tests OK；extraction
refresh **269 artifacts / 7,390,827 B**（state +264 B）；余额 BIN
`build/recon/agent_round351/racer_remaining_unknown.bin`（NFS4RUC2，17,024 B，
SHA d5460945…），报告 `build/recon/agent_round351/stage1_progress_report.md`。

## 阶段 1：Racer speed_extrapolation_factor（0x6B0，Round 352）

从 Round351 后 Racer 剩余 UNKNOWN 的 0x5D0..0x7F8 段落 **1 个 f32 = 4 B/racer**，
**inferred**：

- `0x6B0 speed_extrapolation_factor f32`：`sub_4123A0` line124 在 default AI
  分支写 `*(float*)(a1+1712)=(*(float*)(*(DWORD*)(a1+1140)+384)+dbl_591898)*dbl_5918A0`
  （spec power limit 加常量后乘常量）；reader `sub_411230` lines 26-33 取
  `v7=*(float*)(a1+1712)`，当 `v7>1.0` 且 target speed `v6>67.0545` 时做
  `target=(v6-67.0545)*v7+67.0545` 外推。即 0x6B0 是 AI speed_target 超出
  67.0545 基础 cap 时的外推因子。pairfinal 8 racers
  `[0,1.0642068,1.0028172,1.1901782,0.6180004,0.7197750,1.1901782,1.0028172]`
  （racer0=0 player path；其余随 AI 状态/spec 变化）；name best reading（inferred），
  writer/reader/公式精确。

覆盖变化：Racer fields 121→**122**，covered 648→**652 B/racer**，unknown
2124→**2120 B/racer（76.48%）**，gaps **26→27**（0x5D0..0x7F8 被切成
0x5D0..0x6B0 224 B 与 0x6B4..0x7F8 324 B），aligned words 530→**529**
（zero 345、constant-nonzero 11、per-racer 2、**varies 171**，unaligned 4 B）。
两份 golden 再生并通过 `--check`；`cargo test -p nfs4-memory` **47 passed**；
新增 `tools/memory_recon/test_racer_speed_extrapolation_fields.py` 2 tests OK；
extraction refresh **269 artifacts / 7,391,273 B**（state +446 B）；余额 BIN
`build/recon/agent_round352/racer_remaining_unknown.bin`（NFS4RUC2，16,992 B，
SHA 8ab6099b…），报告 `build/recon/agent_round352/stage1_progress_report.md`。

## 阶段 1：Racer 四个 wheel QueryRoad records（0x2E8..0x428，Round 353）

从 Round352 后 Racer 剩余 UNKNOWN 的 0x2E8..0x44C 大簇中落 **4×0x50=320 B/racer
（60 fields）**，全部 **inferred**：

- `0x2E8/+0x338/+0x388/+0x3D8` 四个 **0x50-byte QueryRoadResult records**，布局与
  Round338 已证的主 `racer+0xF8` context 完全一致：每 record 15 个字段
  `wheel_query_{i}_road_node u32`、`..._block_index i32`、`..._point f32x3`、
  `..._vertex_0..3_ptr ptr32`、`..._normal f32x3`、`..._forward f32x3`、
  `..._block_ptr`、`..._polygon_indices_ptr`、`..._polygon_ptr` ptr32、
  `..._node_changed_flag u16`、`..._polygon_changed_flag u16`、`..._fallback_code i32`。
- 四 record 的字段语义由已验证的主 context 同 offset 对齐，且数值逐项相等：
  racer0 四 record 的 road_node=1065、block_index=133、normal=(0.102173,0.991974,
  -0.073944)、forward=(0.803589,-0.12616,-0.581573)、block_ptr=0x61173C、
  polygon_indices_ptr=0x05DA9118、polygon_ptr=0x05DA8885，全与 main road_query
  字段一致；point 为各车轮的 query 点（record0=(-79.604828,7.537025,65.019333)）。
- reader `sub_50A3B0` 根据 hit 的 sin/cos 选择 v37=racer+0x2E8/+0x338/+0x388/+0x3D8
  之一，传给 `sub_4E2960(...,v37,...)`；`sub_4E2960` 读取
  a7[16]=+0x40 polygon_indices_ptr、a7[17]=+0x44 polygon_ptr、
  a7[19]=+0x4C fallback_code，并以 *(a7[17]+8) 取 surface。记录 flags=0x10000
  表示 polygon_changed=1、node_changed=0、fallback=0。
- **writer 仍未找到**（与往轮一致：`sub_439FE0` 是 main context/本地 context，未见
  向这四个槽直接写的代码；不排除整体 memcpy）。因此全部 confidence=**inferred**
  （布局/数值/reader 实证，写路径未证）。4 records 之后的 0x428..0x44C 36 B 仍
  UNKNOWN。

覆盖变化：Racer fields 122→**182**（+60），covered 652→**972 B/racer（35.06%）**，
unknown 2120→**1800 B/racer（64.94%）**，gaps 仍 **27**（0x2E8..0x44C 缩成
0x428..0x44C 36 B），aligned words 529→**449**（zero **341**、constant-nonzero 11、
per-racer 2、**varies 95**，unaligned 4 B）。两份 golden 再生并通过 `--check`；
`cargo test -p nfs4-memory` **48 passed**；新增
`tools/memory_recon/test_racer_wheel_query_records_fields.py` 2 tests OK；extraction
refresh **269 artifacts / 7,421,657 B**（state +30384 B）；余额 BIN
`build/recon/agent_round353/racer_remaining_unknown.bin`（NFS4RUC2，14,432 B，
SHA ec61a681…），报告 `build/recon/agent_round353/stage1_progress_report.md`。

## 阶段 1：Racer local velocity / local angular velocity（0x434..0x448，Round 354）

从 Round353 后 Racer 剩余 UNKNOWN 的 0x428..0x44C 36 B 尾部落 **6 个 f32 = 24 B/racer**，
全部 **verified**：

- `0x434/0x438/0x43C local_velocity_right/up/forward f32`：`sub_40E340`
  lines45-59 将 `*(float*)(racer+1076/1080/1084)` 作为 handling-frame 局部速度
  三分量，按 `local0*right + local1*up + local2*forward`（basis fields at
  +0x34/+0x40/+0x4C）还原写入 world velocity +0x14/+0x18/+0x1C；
  writers `sub_501860:102-104` 初始化 +1064..1072、`sub_44DC60:26-37` 做碰撞/
  局部向量调整、`sub_40E340` 做逐步阻尼。pairfinal racer1=(0.4187500,0.0006623,
  5.7306185)，racer0=(0, -6e-6, 0.1573823)。
- `0x440/0x444/0x448 local_angular_velocity_right/up/forward f32`：`sub_40E340`
  lines58-64 将 `*(float*)(racer+1088/1092/1096)` 按同一 basis 旋转写入
  world angular_velocity `v7[22..24]=+0x58`，即局部角速度三分量；writers
  `sub_44DC60:26-38` 取碰撞向量 a2 与 basis 的 dot 到 +1088..1096 并调整，
  `sub_501860` 清零/更新。pairfinal racer1=(2.53e-7,-0.0595620,0.0069360)。
- 尾部剩余 `0x428..0x434` 12 B 仍 UNKNOWN（0x428/0x430 小量、0x42c=0，与
  `sub_44DC60` 碰撞向量条件相关但未命名）。

覆盖变化：Racer fields 182→**188**，covered 972→**996 B/racer（35.93%）**，
unknown 1800→**1776 B/racer（64.07%）**，gaps 仍 **27**（0x428..0x44C 缩成
0x428..0x434 12 B），aligned words 449→**443**（zero 341、constant-nonzero 11、
per-racer 2、**varies 89**，unaligned 4 B）。两份 golden 再生并通过 `--check`；
`cargo test -p nfs4-memory` **49 passed**；新增
`tools/memory_recon/test_racer_local_velocity_fields.py` 2 tests OK；extraction
refresh **269 artifacts / 7,424,410 B**（state +2753 B）；余额 BIN
`build/recon/agent_round354/racer_remaining_unknown.bin`（NFS4RUC2，14,240 B，
SHA 71407e20…），报告 `build/recon/agent_round354/stage1_progress_report.md`。

## 阶段 1：Racer previous_lateral_offset（0x1A0，Round 355）

从 Round354 后 Racer 剩余 UNKNOWN 的 0x1A0..0x1D4 段落 **1 个 f32 = 4 B/racer**，
**inferred**：

- `0x1A0 previous_lateral_offset f32`：`sub_4F63D0`（由 `sub_4F64E0`
  velocity_update_function 调用）lines24-35 计算
  `diff = racer.position(+0x08/+0x0C/+0x10) - VRoad[road_node].refpoint`，调
  `sub_5470C0(diff, VRoad right/racer right vector)` 的 dot，将结果存
  `v11[104]` = racer+416 = **0x1A0**；`sub_4F4590:39` 初始化路径同样写
  `v15[104]=*v14`。reader `sub_448680:19` 取 `*(float*)(a1+416)` 调用
  `sub_41CCE0(road_node,value)` 计算 lane index；即缓存/上一 tick 的横向偏移
  （m）。pairfinal racers `[-2.393888,1.519334,-2.461003,1.473576,-2.540210,
  1.540209,-2.627984,1.773601]`，符号与 lateral_offset(0x818) 一致但数值不同
  （cached）。confidence inferred：writer 公式/reader 精确，具体 vector/sign
  约定未用 IDA 再消歧（0x1A0 非 0x818 same-tick lateral_offset）。

覆盖变化：Racer fields 188→**189**，covered 996→**1000 B/racer（36.08%）**，
unknown 1776→**1772 B/racer（63.92%）**，gaps 仍 **27**（0x1A0..0x1D4 缩成
0x1A4..0x1D4 48 B），aligned words 443→**442**（zero 341、constant-nonzero 11、
per-racer 2、**varies 88**，unaligned 4 B）。两份 golden 再生并通过 `--check`；
`cargo test -p nfs4-memory` **50 passed**；新增
`tools/memory_recon/test_racer_previous_lateral_offset_fields.py` 2 tests OK；
extraction refresh **269 artifacts / 7,424,851 B**（state +441 B）；余额 BIN
`build/recon/agent_round355/racer_remaining_unknown.bin`（NFS4RUC2，14,208 B，
SHA 1c18932b…），报告 `build/recon/agent_round355/stage1_progress_report.md`。

## 阶段 1：Racer road_order_index（0x1F4，Round 356）

从 Round355 后 Racer 剩余 UNKNOWN 的 0x1DC..0x1FC 段落 **1 个 u32 = 4 B/racer**，
**verified**：

- `0x1F4 road_order_index u32`：`sub_44EE00` 对 `dword_661D18` 的 racers 按
  `*(DWORD*)(racer+248)=road_node` 升序排序（若 `dword_7C4CF0` reverse-mode 则反转
  排序结果），然后 `for i=0..count-1 *(DWORD*)(dword_661D18[i]+500)=i`；即
  racer+500 = **按 road_node 进度排序的 0-based race order index**。
  reader `sub_41DD20:13` 用 `*(DWORD*)(a1+500)` 于
  `*(a1+244)+18*index <= a2+v3` 比较；`sub_4448D0:118` 重置 +500=0。
  与 `rank`(0x2A4, sub_4CF010 standings) 区分：pairfinal ranks 8..1（racer0=8），
  road_order_index=0..7，road_node=1065..1086 递增，顺序完全一致。
  pairfinal racers `[0,1,2,3,4,5,6,7]`。

覆盖变化：Racer fields 189→**190**，covered 1000→**1004 B/racer（36.22%）**，
unknown 1772→**1768 B/racer（63.78%）**，gaps 仍 **27**（0x1DC..0x1E8 12 B 不变，
0x1F0..0x1F4 4 B 保留），aligned words
442→**441**（zero 341、constant-nonzero 11、per-racer 2、**varies 87**，unaligned
4 B）。两份 golden 再生并通过 `--check`；`cargo test -p nfs4-memory` **51 passed**；
新增 `tools/memory_recon/test_racer_road_order_fields.py` 2 tests OK；extraction
refresh **269 artifacts / 7,425,099 B**（state +248 B）；余额 BIN
`build/recon/agent_round356/racer_remaining_unknown.bin`（NFS4RUC2，14,176 B，
SHA ed71fec7…），报告 `build/recon/agent_round356/stage1_progress_report.md`。

## 阶段 1：CameraPose road-query 镜像字段（0x7C..0xC8，Round 359）

**切换目标到 CameraPose**（Racer counts 保持不变：fields 190 / covered 1004 /
unknown 1768 / gaps 27）。CameraPose 的 0x7C..0xC8 76 B 是 target0 racer 的
QueryRoad context 镜像：`sub_43AEA0`:

```
qmemcpy(a1+120, *(DWORD*)(a1+4)+248, 0x50);   // a1=pose; target0 racer +0xF8
return sub_439FE0(a2, a1+120);                 // 写入同一个 CameraPose+0x78 context
```

因此 `CameraPose+0x78..0xC8` 是完整 0x50 B QueryRoadResult，字段直接对齐已证
Racer 0xF8 context；本轮落 14 fields = 76 B（全部 **verified**）：

- `0x7C road_query_block_index i32`
- `0x80 road_query_point f32x3`
- `0x8C/0x90/0x94/0x98 road_hit_vertex_0..3_ptr ptr32`
- `0x9C road_hit_normal f32x3`；`0xA8 road_hit_forward f32x3`
- `0xB4 road_block_ptr ptr32`；`0xB8 road_polygon_indices_ptr ptr32`；
  `0xBC road_polygon_ptr ptr32`
- `0xC0 road_node_changed_flag u16`；`0xC2 road_polygon_changed_flag u16`
- `0xC4 road_query_fallback_code i32`

pairfinal/gstate 对照：CameraPose 14 个字段与 racer0 主 context 同名值逐项相等
（block_index=133、road_query_point=(-80.883934,8.173211,65.019348)、
normal=(0.102173,0.991974,-0.073944)、polygon_ptr=0x5DA8885、flags=0/0、
fallback=0）。原 CameraPose `road_node`(0x78) 即该 context 的第 0 字。

CameraPose 覆盖变化：fields 31→**45**，covered 212→**288 / 400 B（72.00%）**，
unknown 188→**112 B/racer**（per pose），gaps 7→**6**（移除 0x7C..0xC8 大 gap）。
仍 UNKNOWN：0x10..14(4)、0x20..2C(12)、0xCC..E0(20)、0xE8..EC(4)、
0xFC..104(8)、0x124..164(64)。Racer counts 不变：fields 190、covered 1004、
unknown 1768、gaps 27、words441、varies87、unaligned4 B；余额 BIN 仍
`build/recon/agent_round356/racer_remaining_unknown.bin`（14,176 B，SHA
ed71fec7…）。

两份 golden 再生并通过 `--check`；`cargo test -p nfs4-memory` **52 passed**；
新增 `tools/memory_recon/test_camera_pose_road_query_fields.py` 2 tests OK；
extraction refresh **269 artifacts / 7,425,923 B**（state +824 B）；
CameraPose 覆盖率复算 `build/recon/agent_round359/quantify_camera_pose_coverage.py`
→ `camera_pose_coverage.json`（SHA 0972a1ac…），报告
`build/recon/agent_round359/stage1_progress_report.md`。

## 阶段 1：CameraPose target_position_delta（0x20..0x2C，Round 360）

CameraPose 剩余 UNKNOWN 中，**0x20..0x2C 12 B** 落 1 个 f32x3 字段
`target_position_delta`，confidence **inferred**：

- `sub_43F2C0` lines31-42：当 target0 active 且 camera+0xE8 timer==0 时，写
  camera+0x20/24/28 = target0.position(+8/+12/+16) - camera.position(+0x14/+0x18/+0x1C)，
  并置 timer+0xE8=64；
- `sub_440550` lines35-40：orbit 分支写相反符号 camera.position - target.position；
- `sub_43F630:46-48`：写局部 orbit offset vector (v4,v5,v6) 到同槽。
- 因此 0x20..0x2C 是 camera/ target 偏移/轨道向量（writer/公式精确，刷新只在
  对应 orbit 模式条件成立时）；pairfinal active kind2 = (0,0,-3.0)（该模式缓存/默认
  值，不等于当前 target-camera）；name best reading，confidence inferred（sign/
  语义 mode-dependent，未找到独立 reader）。

CameraPose 覆盖变化：fields 45→**46**，covered 288→**300 / 400 B（75.00%）**，
unknown 112→**100 B/pose**，gaps 6→**5**（0x20..0x2C 填完）。仍 UNKNOWN：
0x10..14(4)、0xCC..E0(20)、0xE8..EC(4)、0xFC..104(8)、0x124..164(64)。
Racer counts 不变：fields190、covered1004、unknown1768、gaps27、words441、
varies87、unaligned4 B。

两份 golden 再生并通过 `--check`；`cargo test -p nfs4-memory` **53 passed**；
新增 `tools/memory_recon/test_camera_pose_target_delta_fields.py` 2 tests OK；
extraction refresh **269 artifacts / 7,426,014 B**（state +91 B）；
CameraPose 复算 `build/recon/agent_round360/quantify_camera_pose_coverage.py`
→ `camera_pose_coverage.json`（SHA 73b27999…），报告
`build/recon/agent_round360/stage1_progress_report.md`。

## 阶段 1：CameraPose road_side_probe_offset / target_delta_refresh_timer（0xD4/0xE8，Round 361）

CameraPose 剩余 UNKNOWN 中落 **2 个字段 = 8 B**，全部 **inferred**：

- `0xD4 road_side_probe_offset f32`：`sub_43CBA0:91` 初始化 +212=1075838976（2.5f），
  多个 kind 设为 1069547520（1.5f，:109/:120 等）；readers `sub_43B700:26-33`、
  `sub_43B820:26-33` 取 `v19=*(float*)(pose+212)`，计算
  `v10..v12=VRoad[pose.road_node].right(+36/+40/+44)*v19`，用 target±road_right*v19
  的 query 点调用 sub_43B500/sub_43AEA0。即 camera 路侧采样横向探测偏移；
  pairfinal active kind2=1.5。name inferred，writer/readers/公式精确。
- `0xE8 target_delta_refresh_timer u32`：`sub_43CBA0:97` 零初值；
  `sub_43F2C0:37-47` 与 `sub_440550:32-42` 当 `*(DWORD*)(pose+0xE8)==0` 时刷新
  pose+0xD8（`target0+0xA08>0`）和 target_position_delta（0x20..0x2C，方向依分支），
  然后置 `+0xE8=64`。即控制 target-delta 刷新的 cooldown/hysteresis 计时槽；
  pairfinal active kind2=0；decrement site 未在 camera decompiled files 找到（可能
  在其它链）。best reading target_delta_refresh_timer，confidence inferred。

CameraPose coverage：fields 46→**48**，covered 300→**308 / 400 B（77.00%）**，
unknown 100→**92 B/pose**，gaps 仍 **5**（0xCC..E0 20 B 被切成 0xCC..0xD4 8 B
与 0xD8..0xE0 8 B；0xE8..EC 4 B gap 填完）。仍 UNKNOWN：0x10..14(4)、
0xCC..D4(8)、0xD8..E0(8)、0xFC..104(8)、0x124..164(64)。
Racer counts 未动：fields190、covered1004、unknown1768、gaps27、words441、
varies87、unaligned4 B。

两份 golden 再生并 `--check`；`cargo test -p nfs4-memory` **54 passed**；
新增 `tools/memory_recon/test_camera_pose_probe_timer_fields.py` 2 tests OK；
extraction refresh **269 artifacts / 7,426,094 B**（state +80 B）；
CameraPose 复算 `build/recon/agent_round361/quantify_camera_pose_coverage.py`
→ `camera_pose_coverage.json`（SHA 4f12590b…），报告
`build/recon/agent_round361/stage1_progress_report.md`。

## 阶段 1：CameraPose target_wrong_way_flag（0xD8，Round 362）

CameraPose 剩余 UNKNOWN 中落 **1 个 u32 = 4 B**，**inferred**：

- `0xD8 target_wrong_way_flag u32`：`sub_43F2C0:39` 与 `sub_440550:34` 在
  `pose+0xE8==0` 的刷新块内写 `*(DWORD*)(pose+216)=*(DWORD*)(target0+2568)>0`
  （随后 timer+0xE8=64）；`sub_43CBA0:94` 初始化为0。
  `target0+2568` = Racer+0xA08 由 `sub_427710` 更新：计算
  `v4=dot(a2,VRoad[racer.road_node].forward)`，若 dword_7C4CF0 则 v4=-v4；
  `v4>=0 -> counter=0`；`v4<0` 且（grounded、非 AI flag0x20 等）时 ++counter，
  ≥64 且 <148 每32 tick触发 sub_42E170，148 停止。所以 Racer+0xA08 是
  持续逆行/wrong-way 计数器，pose+0xD8 是 **target racer 正在 wrong-way 的布尔**
  （>0）。pairfinal active kind2 = 0。
  best reading target_wrong_way_flag；inferred label（Racer+0xA08 本身不在 Racer
  YAML 命名，本轮不为它改 Racer counts），writer/counter 逻辑精确。

CameraPose coverage：fields 48→**49**，covered 308→**312 / 400 B（78.00%）**，
unknown 92→**88 B/pose**，gaps 仍 **5**（0xD8 填完，0xD8..E0 8 B 缩成
0xDC..E0 4 B）。仍 UNKNOWN：0x10..14(4)、0xCC..D4(8)、0xDC..E0(4)、
0xFC..104(8)、0x124..164(64)。
Racer counts 未动：fields190、covered1004、unknown1768、gaps27、words441、
varies87、unaligned4 B。

两份 golden 再生并通过 `--check`；`cargo test -p nfs4-memory` **54 passed**；
`tools/memory_recon/test_camera_pose_probe_timer_fields.py` 2 tests OK（已扩展断言
target_wrong_way_flag）；extraction refresh **269 artifacts / 7,426,130 B**
（state +36 B）；CameraPose 复算
`build/recon/agent_round362/quantify_camera_pose_coverage.py` →
`camera_pose_coverage.json`（SHA e8106a04…），报告
`build/recon/agent_round362/stage1_progress_report.md`。

## 阶段 1：CameraPose camera_animation_id / camera_animation_handle（0x14C/0x150，Round 363）

CameraPose 剩余 UNKNOWN 中落 **2 个 i32 = 8 B**，**inferred**：

- `0x14C camera_animation_id i32`：CameraPose+332 由 `sub_43CBA0:305/307/321`
  per-kind 初始化为5/4/0（`sub_43C870:31-32` 亦有），reader `sub_43C5D0`
  返回 `*(DWORD*)(dword_661950[slot]+332)`（active camera slot 数组），
  `sub_440300:70` 将 `*(DWORD*)(pose+332)` 传给 `sub_41F170`（已验证 camera-
  animation/matrix helper）；best reading camera animation id/selector。
  pairfinal active kind2=0。
- `0x150 camera_animation_handle i32`：`sub_43CBA0:308/322` 初始化 pose+336=-1；
  `sub_440300:25-45` 检查 !=-1 → 调 `sub_41F220(handle,&vec,matrix)`
  （已验证 timed camera-animation sample helper），`sub_41F360(handle)` 查 ready，
  `sub_41EB40(handle)` 停止并重置 -1；`sub_43A990:41-44` kind17 cleanup 同样停止
  handle 并置 -1。所以 0x150 是 active camera-animation state/slot handle
  （-1 未激活）。pairfinal active kind2=0（unused path）。
- labels inferred；writer/reader/helper chain exact（sub_41F170/41F220/41F360/
  41EB40 在 docs/FUNCTION_ALIGNMENT.md 已 verified）。

CameraPose coverage：fields 49→**51**，covered 312→**320 / 400 B（80.00%）**，
unknown 88→**80 B/pose**，gaps 5→**6**（0x14C..0x154 8 B填完，0x124..164 被切成
0x124..0x14C 40 B 与 0x154..0x164 16 B）。仍 UNKNOWN：0x10..14(4)、
0xCC..D4(8)、0xDC..E0(4)、0xFC..104(8)、0x124..14C(40)、0x154..164(16)。
Racer counts 未动：fields190、covered1004、unknown1768、gaps27、words441、
varies87、unaligned4 B；余额 BIN 仍 Round356 14,176 B SHA ed71fec7…。

两份 golden 再生并通过 `--check`；`cargo test -p nfs4-memory` **55 passed**；
新增 `tools/memory_recon/test_camera_pose_animation_fields.py` 2 tests OK；
extraction refresh **269 artifacts / 7,426,202 B**（state +72 B）；CameraPose 复算
`build/recon/agent_round363/quantify_camera_pose_coverage.py` →
`camera_pose_coverage.json`（SHA a7bdc41f…），报告
`build/recon/agent_round363/stage1_progress_report.md`。

## 阶段 1：CameraPose kind17_transition_flag（0x154，Round 364）

CameraPose 剩余 UNKNOWN 中落 **1 个 u32 = 4 B**，**inferred**：

- `0x154 kind17_transition_flag u32`：`sub_441A00:44-63` 在 CameraPose kind
  (`*(DWORD*)pose`) 为16或17时读取 `v16=*(DWORD*)(pose+340)=0x154`；若 target0
  active、`v16==0` 且 driver/trigger 条件成立，就调用 `sub_43BF60(17,i,...)`
  （切 kind17），然后 `v17[85]=1` 即写 `*(DWORD*)(pose+340)=1`；同时 stop
  animation handle pose+336（也与 Round363 handle 一致）。`sub_43CBA0:309/323`
  给 kind8/16/17 初值340=0。即 0x154 是 kind16→17 的 one-shot transition
  latch/flag（防重复切换）。pairfinal active kind2=0。name inferred；reader/
  writer/条件 control flow精确。

CameraPose coverage：fields 51→**52**，covered 320→**324 / 400 B（81.00%）**，
unknown 88→80→**76 B/pose**，gaps 仍 **6**（0x154 填完，0x154..164 16B 缩成
0x158..164 12B）。仍 UNKNOWN：0x10..14(4)、0xCC..D4(8)、0xDC..E0(4)、
0xFC..104(8)、0x124..14C(40)、0x158..164(12)。
Racer counts 未动：fields190、covered1004、unknown1768、gaps27、words441、
varies87、unaligned4 B。

两份 golden 再生并通过 `--check`；`cargo test -p nfs4-memory` **55 passed**；
`tools/memory_recon/test_camera_pose_animation_fields.py` 2 tests OK（已扩展断言
kind17_transition_flag）；extraction refresh **269 artifacts / 7,426,239 B**
（state +37 B）；CameraPose 复算
`build/recon/agent_round364/quantify_camera_pose_coverage.py` →
`camera_pose_coverage.json`（SHA c2819ff3…），报告
`build/recon/agent_round364/stage1_progress_report.md`。

## 阶段 1：CameraPose road_clamp_mode / camera_collision_enabled（0xCC/0xD0，Round 365）

CameraPose 剩余 UNKNOWN 中落 **2 个 u32 = 8 B**，**inferred**：

- `0xCC road_clamp_mode u32`：sub_43CBA0 per-kind switch 写 pose+204 初值
  0/1/2（:92/:108/:119/:133…）；reader `sub_43BE50:10-18` 用
  `a1[51]=*(DWORD*)(pose+204)`：!=0 调用道路修正流水线 sub_43B700（road probe）/
  sub_43B820/sub_43B500/sub_43B390；若 a1[51]!=2 或 target speed < 阈值则调用
  sub_43B940（gated road clamp）。即 0xCC 是道路修正/clamp 的模式选择
  （0 off,1/2 变体）。pairfinal active kind2=2（同 sub_43CBA0 kind2设2）。
- `0xD0 camera_collision_enabled u32`：sub_43CBA0 per-kind 写 pose+208=0/1
  （:93/:121=0；:134/:156/:174=1 等）；reader `sub_43BE50:19-20`
  `if (a1[52]!=0) sub_43B0E0((float*)a4,a1[31],v4);`；`sub_43B0E0` 遍历世界
  collision 对象/网格（dword_86FA60、dword_5E05B0、dword_64F1A8）按距离<=半径
  调用 sub_43AEE0 camera collision adjust。即 0xD0 是相机障碍碰撞修正使能布尔。
  pairfinal active kind2=0（kind2设0）。
- labels inferred（语义读法），writer/reader/branch/helper exact。

CameraPose coverage：fields 52→**54**，covered 324→**332 / 400 B（83.00%）**，
unknown 76→**68 B/pose**，gaps 6→**5**（0xCC..0xD4 8B消失）。
仍 UNKNOWN：0x10..14(4)、0xDC..E0(4)、0xFC..104(8)、0x124..14C(40)、
0x158..164(12)。Racer counts 未动：fields190、covered1004、unknown1768、gaps27、
words441、varies87、unaligned4 B。

两份 golden 再生并通过 `--check`；`cargo test -p nfs4-memory` **56 passed**；
新增 `tools/memory_recon/test_camera_pose_mode_fields.py` 2 tests OK；extraction
refresh **269 artifacts / 7,426,308 B**（state +69 B）；CameraPose 复算
`build/recon/agent_round365/quantify_camera_pose_coverage.py` →
`camera_pose_coverage.json`（SHA acabedba…），报告
`build/recon/agent_round365/stage1_progress_report.md`。

## 阶段 1：CameraPose orientation cache / animation-init flag（0x128..0x13C，0x148，Round 366）

CameraPose 剩余 UNKNOWN 中落 **4 fields = 28 B**，**inferred**：

- `0x128 cached_orientation_quat f32x4`：`sub_43F790` lines15-40 用
  `v7[74..77]`=byte 296..308 = pose+0x128..0x138 作为四元数缓存：调 `sub_5070B0`
  （matrix→quaternion，verified）；若 `v7[78]` (0x138)!=0，用
  `sub_506E50(v9=*(float*)(v7+79)=0x13C,(int)v6)` 混合并写回 v7[74..77]，
  否则把 v6[4..7]拷入并置 flag1；最后 `sub_5072D0`。best reading
  cached_orientation_quat（slerp 朝向缓存），pairfinal active kind2 全0。
- `0x138 cached_orientation_valid u32`：`sub_43F790` v7[78]=pose+0x138：非0时
  slerp，否则初始化写1；`dword_8290A0==2 && dword_8290B0<2` 清0；
  `sub_43FB50:28` 亦清0。即 quaternion cache valid/initialized flag；pairfinal 0。
- `0x13C cached_orientation_blend f32`：`sub_43F790:17` 读 v9=*((float*)v7+79)
  =*(float*)(pose+316)=0x13C 作为 `sub_506E50` slerp weight；pairfinal 0.0。
- `0x148 camera_animation_initialized u32`：`sub_440030:31-51` 使用
  a1[82]=*(DWORD*)(pose+328)=0x148：若==0则 `v42[84]=sub_41E9F0(v42[83])`
  （handle=sub_41E9F0(camera_animation_id 0x14C)）；若 handle==-1 则
  sub_43BF60 切 kind 返回，否则 v42[82]=1; 之后 if handle!=-1 用
  sub_41F220/sub_41F360 sample。即 camera-animation lookup 的一次性 initialized flag；
  pairfinal active kind2=0。

CameraPose coverage：fields 54→**58**，covered 332→**360 / 400 B（90.00%）**，
unknown 68→**40 B/pose**，gaps 5→**6**（0x128..0x140 16B、0x138..0x140 4B、
0x13C..0x140 4B 与 0x148..0x14C 4B 填完；旧 0x124..14C 40B 被切成
0x124..0x128 4B、0x140..0x148 8B）。仍 UNKNOWN：0x10..14(4)、0xDC..E0(4)、
0xFC..104(8)、0x124..0x128(4)、0x140..0x148(8)、0x158..0x164(12)。
Racer counts 未动：fields190、covered1004、unknown1768、gaps27、words441、
varies87、unaligned4 B。

两份 golden 再生并通过 `--check`；`cargo test -p nfs4-memory` **57 passed**；
新增 `tools/memory_recon/test_camera_pose_orientation_cache_fields.py` 2 tests OK；
extraction refresh **269 artifacts / 7,426,538 B**（state +230 B）；CameraPose 复算
`build/recon/agent_round366/quantify_camera_pose_coverage.py` →
`camera_pose_coverage.json`（SHA 3ab62bec…），报告
`build/recon/agent_round366/stage1_progress_report.md`。

## 阶段 1：CameraPose lens_distance_scale / road_lane_side_flag（0x124/0x144，Round 367）

CameraPose 剩余 UNKNOWN 中落 **2 fields = 8 B**，**inferred**：

- `0x124 lens_distance_scale f32`：`sub_43CBA0:219` 与 `sub_43C870:23` 初始化
  pose+292（0x124）=1086324736（3.5f，某些 kind）；`sub_43FB50` 最后调
  `sub_43ECA0(v8,v6,v2,v7[73])`，v7 为 float* → v7[73]=byte292=0x124，为第四
  float 参数 a4。`sub_43ECA0` 设 pose.position=a2，计算
  `v6=sub_4E9830(a3,a2)`，当 v6>a4 && a4!=0 时 `*(float*)(pose+84)=v6/a4`
  （pose+84=0x54 lens），否则 lens=0。即0x124 是用障碍距离推导 lens 的
  distance scale/normalizer；pairfinal active kind2=0（lens同为0）。
  best reading lens_distance_scale；inferred label，reader/helper公式精确。
- `0x144 road_lane_side_flag u32`：`sub_43FB50:23-33`：
  `*((DWORD*)v7+81)=*(DWORD*)(target0+1476)<7`（v7 float* → byte324=0x144）；
  target0+1476=已证 Racer `road_lane_index`，故 flag=1 当 target 的 lane index<7。
  随后 `sub_43F860(v10,v6,*(DWORD*)(v7+81))`：sub_43F860 内 a3!=0 分支使用
  right lane count(+72) / right lane width(+60) 沿 VRoad right vector；a3==0 分支用
  left lane count(+68)/left lane width(+56) 减 right vector。即 0x144 是 camera
  road-lane anchor/probe 的 lane-side selector（1=right side）。pairfinal active
  kind2=0（sub_43FB50 对kind2不运行）。inferred label，reader/a3分支精确。

CameraPose coverage：fields 58→**60**，covered 360→**368 / 400 B（92.00%）**，
unknown 40→**32 B/pose**，gaps 6→**5**（0x124 填完消除 0x124..0x128 4B；
0x140..0x148 缩成0x140..0x144 4B）。仍 UNKNOWN：0x10..14(4)、0xDC..E0(4)、
0xFC..104(8)、0x140..144(4)、0x158..164(12)。
Racer counts 未动：fields190、covered1004、unknown1768、gaps27、words441、
varies87、unaligned4 B。

两份 golden 再生并通过 `--check`；`cargo test -p nfs4-memory` **58 passed**；
新增 `tools/memory_recon/test_camera_pose_lens_lane_fields.py` 2 tests OK；
extraction refresh **269 artifacts / 7,426,608 B**（state +70 B）；CameraPose 复算
`build/recon/agent_round367/quantify_camera_pose_coverage.py` →
`camera_pose_coverage.json`（SHA 50e0bd9e…），报告
`build/recon/agent_round367/stage1_progress_report.md`。

## 阶段 1：CameraPose position_change_hold_flag（0x140，Round 368）

CameraPose 剩余 UNKNOWN 中落 **1 个 u32 = 4 B**，**inferred**：

- `0x140 position_change_hold_flag u32`：`sub_43FB50`（kind8 camera update）
  lines24-39：计算 point v6 后若 pose.position(+0x14..1C) 与 v6 不同，则
  `v7[78](0x138)=0`、`++dword_661960`；若 dword_661960<3 写
  `*((DWORD*)v7+80)=1`（v7 float*→byte320=0x140），否则 `v7[80]=0.0`、
  `v8[21](pose+0x54 lens)=0`、dword_661960=0，随后 `sub_512880()`。
  即 0x140 是 camera position 发生跳变/重置后前两帧的 hold 布尔，第三帧清零；
  pairfinal active kind2=0（kind8路径未启用）。best reading
  position_change_hold_flag；inferred（label，writer/condition/counter精确，
  未找到独立 reader）。

CameraPose coverage：fields 60→**61**，covered 368→**372 / 400 B（93.00%）**，
unknown 32→**28 B/pose**，gaps 5→**4**（0x140..0x144 4B 填完）。
仍 UNKNOWN：0x10..14(4)、0xDC..E0(4)、0xFC..104(8)、0x158..164(12)。
Racer counts 未动：fields190、covered1004、unknown1768、gaps27、words441、
varies87、unaligned4 B。

两份 golden 再生并通过 `--check`；`cargo test -p nfs4-memory` **58 passed**；
`tools/memory_recon/test_camera_pose_lens_lane_fields.py` 2 tests OK（已扩展断言
position_change_hold_flag）；extraction refresh **269 artifacts / 7,426,648 B**
（state +40 B）；CameraPose 复算
`build/recon/agent_round368/quantify_camera_pose_coverage.py` →
`camera_pose_coverage.json`（SHA 2516ef19…），报告
`build/recon/agent_round368/stage1_progress_report.md`。

## 阶段 1：CameraPose 余 28 B 静态审计负结论（Round 369）

对 CameraPose 当前剩余 4 gaps（0x10..0x14 4 B、0xDC..0xE0 4 B、0xFC..0x104 8 B、
0x158..0x164 12 B）做了补齐的静态 reader 搜索：

- 在全部引用 camera slot 表 `dword_661950` 的 35 个函数的 decompiled 文本中，
  搜索这些 offset 及其 DWORD 索引（4/55/63/64/86/87/88），没有找到新的实际
  reader；命中仅为 `sub_43CBA0` per-kind init（0xFC/0x100 写0.25/0.2常量等）
  或其它 struct 同名 offset。
- 结论：这 28 B 仅见 kind switch 初始化/构造清零，周边无 pointer-index reader；
  没有足够证据命名，保持 UNKNOWN（不硬猜/不把未证量当padding）。
- CameraPose 保持 fields **61** / covered **372 B（93.00%）** / unknown **28 B** /
  gaps **4**；Racer 保持 fields190 / covered1004 / unknown1768 / gaps27。
- 本轮未改 YAML/golden/bridge/extraction；报告
  `build/recon/agent_round369/stage1_progress_report.md`。

## 阶段 1：其它整体对象剩余小 gap 负审计（Round 370）

暂停 CameraPose 余 28 B 后，按 lead 改查其它 YAML layout 的剩余 UNKNOWN：

- `RacerInfo` 0x24/0x30（8×0x70 每条各4B）：raw `racer_info.bin` 8 条均0；
  `sub_4A4E90/sub_4A5220/sub_4FCAD0/sub_508D70` 等已解析链仅读写已命名字段，
  未找到这两槽的 writer/reader；无 reader/语义证据，不命名。
- `AgentBlock` 0x24/0x60（8×0x68 每条各4B）：raw `agent_blocks.bin` 8 条均0；
  DUMP_COVERAGE Round AgentBlock 段落本已注明 `+0x24/+0x60 不映射`；状态机
  `sub_4013B0/401770/401940/401AA0/402050/402210/402A70/4102F0` 只用已命名
  fields，未找到这两槽 writer/reader；不命名。
- `FogRegion` gaps 0x03/0x07/0x0B（每记录3个1B）：位于 start/center/end
  三元 RGB 字节与下一个 u32 density 之间，仅有对齐间隙形态；未找到单独 writer/
  reader；按不猜 padding 保持 UNKNOWN。
- 四个 `scalars`（input.menu.flag/timer_a/b/c）及 `arrays.sky.band_scale`
  仍 inferred：写入/读取证据已在既有 input/sky 章节；本轮没有足够新证据可
  上调 confidence，未修改。
- 结论：没有找到另一对象具备完整 writer+reader 新字段批次；不硬猜。
  CameraPose 保持 fields61/covered372/unknown28/gaps4；Racer 保持
  fields190/covered1004/unknown1768/gaps27。报告
  `build/recon/agent_round370/stage1_progress_report.md`。


## 阶段 1：Racer glow/light 描述块、滑移数组、AI 限速等 55 字段（Round 591）

Round 591 从已有 `pairfinal.full.bin` 的 `pairfinal_state` 产出 + `re/decompiled/all/`
文本里补齐 Racer 的 **55 个 inferred 字段 / 348 B**：

- **两个 136 B glow/light 描述块**（`sub_44E620` 写 0x5F4..0x67C、`sub_44E380` 写
  0x6EC..0x774；`sub_50C580:55-106` 按两个 3x3 矩阵 + 局部中心 + range 三值 +
  packed RGB 累加权重 `1-z/rmax` 并读取颜色；`sub_533A80:48-49` 把纹理指针
  0x66C/0x764 的 `&unk_8AA3B8`/`&unk_8AA3DC` 注册为 glw2 128 / glw5 64 sprite）。
  新增 33 个 `glow_a_*`/`glow_b_*`（mode、basis r/u/f、matrix row0..2、world/local
  center、range min/mid/max、color (+color_secondary)、texture_ptr、texture_variant、
  intensity_scale）；每块 132/136 B 被命名字节（spare 的 0x668/0x674/0x76C 留 UNKNOWN）。
- **滑移数组**：0x558..0x564 四个 `wheel_slip_channel_0..3`，0x568..0x574 四个
  `wheel_slip_coupled_0..3`，0x57C `wheel_slip_quadrant`，0x578 `wheel_slip_amount`
  （`sub_449B30` 写；`sub_501860:210-221` / `sub_418DC0:12-14` / `sub_44D7E0:44-58`
  读；与 `retail_align_upgrade68.rs` 的 slip_558/coupled_568/field_57c 对应）。
- **车身份/模型/颜色**：0x1DC `car_model_code` u8x4（`sub_444420:32-44` 拷
  `sub_472720(a1)`；pairfinal=LDIA/FF50/FM50/LDIA/P911/BMW5/LDIA/FM50）；
  0xA18 `fce_model_ptr`、0xA1C `cop_model_ptr`（`sub_508D70:94,103,34-37`）；
  0xA20/24/28 `paint_hsv_h/s/v`（`sub_508770:101-106` → `sub_4EDF60` RGB→HSV，
  v=max、s=(max-min)*256/max 钳 255）；0xA5C..0xA68 4x f32
  `license_plate_rect_{u0,v0,u1,v1}`（`sub_508000:137-141`，pairfinal 8 车恰为 2x4
  的 64x32 cell 边框）。
- **AI**：0x6E4 `ai_speed_limit` f32（`sub_40D910:19-33` flags504&0x20 分支的限速、
  `sub_419530:41` 初始化）；0x800 `ai_state` u32（`sub_4176E0` 1..6 状态机、
  `sub_40D910:25` 的 1.05 因子、`sub_4CF010:52-70` HUD 颜色）。

计数：Racer fields **190→245**，covered **1004→1352/2772 (48.77%)**，unknown
**1768→1420**，gaps **27→34**；全 layout 单条 unknown 1815→**1467**，实例级
14312→**11528**。其余 45 gap 台账在本轮 ignored 目录
`build/recon/agent_round591/s1_layout_gaps/gap_ledger.json`（44 个 needs_new_capture）。
两份 golden 已重生并通过 `--check`；`cargo test -p nfs4-memory` 与 95 个
memory_recon unittest 通过；`check_alignment_policy.py` 与 `check_doc_links.py` 通过。
详见 `build/recon/agent_round591/s1_layout_gaps/REPORT.md`。

## 阶段 1：未分类字节的内容账本（Round591 s1_regions）

> 证据与脚本：`build/recon/agent_round591/s1_regions/`（未纳入 git，二进制产物）。

基线 `coverage.json` 的未分类总量仍是 **550,221,656 B / 293 ranges**（private
540,276,568 B 含 journal 尾 1,880 B，mapped 9,945,088 B；当前 `thread_stack`
2,691,072 B 已另计，任务背景的 542,967,640 B 是旧口径）。2026-12-21 对 293 个
未分类 slice 做全量内容扫描（mmap + numpy；无图片/MAE 信号）：

| 项 | 字节 | 占比 |
|---|---:|---:|
| 逐字节 `0x00` | 486,181,185 | **88.361%** |
| 实际非零字节 | 64,040,471 | 11.639% |
| 4 KiB 整页全零 | 385,572,864（94,134 页） | **70.076%** |

互斥的 **page-primary** 归因（全零页先归类，其余字节按解析块或 range 类，
`page_attribution.json` 29 类合计 = 550,221,656 B）：大块分配器链 payload
45,051,904 B（8.188%）、GPU driver runtime heap 22,614,016 B（4.110%）、
SPIR-V driver heap 12,730,368 B（2.314%）、NFS4 game heap/data 12,124,160 B
（2.204%）、NFS4 MB cache 残余 11,621,700 B（2.112%）、GPU write-combine 缓冲
9,326,592 B（1.695%）、Windows runtime heap 7,774,208 B（1.413%）、
FSH 纹理归档 1,312,960 B（0.239%）、其它 MB payload 4,485,628 B（0.815%）、
其它图形运行时 2,011,136 B（0.366%）、其余未知/小类见
`summary.json`。**严格 page 级 UNKNOWN = 43,134,976 B（7.840%）**；若把
已确认属于 NFS4 MB cache 但尚未逐块解析的 11,621,700 B 也计入则为
54,756,676 B（9.951%）。range 级 confidence：VERIFIED 40 / 250,503,168 B、
INFERRED 172 / 163,233,792 B、LOW-CONFIDENCE 15 / 19,337,216 B、UNKNOWN 66 /
117,147,480 B（按整 range 含零页字节加权）。

新解析的结构：

- **大块分配器链**：24 个未分类 range 开头同形 32 B header：`+0x00 next`、
  `+0x04 prev`、`+0x08/+0x0c=0`、`+0x10 size == 该 range 字节数`、`+0x14 size+Δ`、
  `+0x18 cookie`（含固定字节 0x5B）、`+0x1c 0x04000000`。24 个未分类节点合
  **216,129,536 B（39.28%）**；再含同形的 journal 块 `0x2CE8F000`
  （+0x20 为 NFS4MEMJ）共 25 个 / 222,396,416 B。`next` 与 `prev` 在 23/23
  个落在 dump 内的相邻节点上互为逆；body：4 个全零（132,726,784 B）、
  1 个 8,290,304×float32 1.0（33,181,696 B，U0253）、19 个 populated
  （50,221,056 B）。owner 未由反编译闭包确认。
- **U0086 `0x052E0000` NFS4 MB asset cache**：64 个 `MB\x10\x00`+size+end_ptr+tag
  的 16 B header；payload 并集 6,007,484 B（含 1 个 FSH 归档）；64/64 的
  end_ptr 与 `header+16+size` 差 ∈ {0,4,5}。FNTF×3、BIGF×2、原始 QFS `10 FB`×2、
  SHPI×1、BNKl×1，其余 55 个为短指针/控制记录。
- **唯一有效 FSH 归档**：VA `0x090BA838`，文件偏移 `0x6512838`，`0x1408C0` B，
  sha256 `0fcf230e…78cf15`；40 entries 全为 `0x7D` ARGB8888，全部解码导出
  40 PNG + 整归档 BIN（`exports/fsh/`）。39/40 条目与只读 HUD98.QFS 的解压
  流完全相等；仅条目 0 `4444` 的 29,059 B 在内存中不同（按内存字节导出）。
  另两个 `SHPI` 字面命中 `0x092363D6`/`0x092BC486` 是原始 QFS 压缩流中的
  literal-run 字节（分别与 HILLS SKY.QFS 前 523,002 B、HUD98.QFS 前 66,920 B
  相等后被子块覆盖），**不是**第二个 FSH。
- GPU write-combine 区域：U0204（`0x1E670000`）里 422 个 32 B 记录逐字节等于
  journal `stream.bin` 的 Rvx 顶点（INFERRED staging）；U0139（21 个匹配，
  不足）/U0087（0 个匹配）仍 UNKNOWN，不称纹理。
- 117 个通过 SPIR-V header/指令 word-count 校验的模块（6,943,172 B）在
  U0081/U0089/U0090/U0115/U0116，导出 `exports/spirv/`。4 个 resource-only
  PE（`.rdata+.rsrc`、entry=0，i386）导出 `exports/pe/`。41 个 32 KiB
  WOW64 64-bit 栈候选（1,343,488 B），U0285=`KUSER_SHARED_DATA`，
  U0008=进程环境块，U0024/U0293=字体 cmap 表候选，U0105/U0136/U0165/U0197
  为 4 份同一 512 KiB opaque blob。

复算：`scan_features.py → scan_regions.py → export_assets.py → verify_outputs.py`；
`verification.json` 19/19 布尔检查通过（重算 293 range SHA/零字节、40 PNG
回读 RGBA 哈希、4 PE、117 SPIR-V、64 MB payload）。`regions_unclassified.json`
逐 range 列出 classification/confidence/evidence/top_signatures/entropy/sha256；
`page_attribution.json` 给出互斥归因；`REPORT.md` 是完整报告。

**边界**：range 类的占比包含范围内的零字节，不能当“驱动池占 6.424%” headline；
归因比例以 page-primary 的 29 类为准。所有 owner/family 推断均为 INFERRED，
未给任何驱动对象臆造名称；未用参考图/MAE/SSIM。

## 阶段 1：Racer 0x1E0..0x1E8 归入 `ascii12` car_model_code（Round 655）

Round 655 把 Round591 留下的唯一 `needs_new_capture=false` gap
`Racer:0x1E0..0x1E8` 闭合，没有新采集、没有图片信号。
`docs/memory_symbols.yaml` 的 `car_model_code` 从 `u8x4` 改为新字段类型
`ascii12`：整个 0x1DC..0x1E8 是 12 B NUL 结尾 ASCII 缓冲区，`confidence: inferred`。

- **writer**：`sub_444420`（disasm 44443d..4444c4）取 `racer+0x218` 的 RacerInfo，
  读 `[info_ptr+0x14]` = `car_id`，`call 0x472720` 取车码，4444a5 的
  `edi=racer+0x1DC` 起逐字节复制到 NUL（无长度参数）。
- **容量边界**：下一个独立写入的字段为 0x1E8 `grid_slot`（44446a 写入 racer slot
  索引），所以 0x1E0 是 NUL，0x1E1..0x1E8 是未用容量。Racer+0x1E0/+0x1E4 没有
  任何直接 displacement 访问（全 exe 反汇编里 0x5226d0/0x522780 的 `+0x1E0` 命中属于带
  +0x300/+0x1F38 的另一对象；0x5641xx 为 esp 栈访存）。
- **数值**：23 个非空 `dword_68A094` 车辆对象的 +0x110 车码全为 4 字符
  （LDIA/FF50/FM50/P911/BMW5/BZ3R/BCAM/...）；`dword_68A15C` 的 23 个有效
  catalog 值恰好是 0..22 的置换。6 份已初始化 dump × 8 racer 的 0x1DC 文本都等于
  `code(dword_68A094[RacerInfo.car_id]+0x110)`；7 份 dump（含未初始化的 dialog）
  的 0x1E0..0x1E8 均全 0。
- **计数**：Racer fields 245（同字段改类型），covered 1352→**1360** / 2772
  （48.77%→**49.06%**），unknown **1420→1412**，gaps **34→33**；全 layout
  unknown 1467→**1459**，实例级 11528→**11464**；剩余 44 gap 全部
  `needs_new_capture=true`。
- **类型**：`crates/nfs4-memory/src/symbols.rs` 新增 `FieldType::Ascii12`（size 12），
  `extract.rs` 按 NUL 截止解码为 JSON string（新增单测）；清单
  `tools/memory_recon/quantify_unknown_gaps.py`、`dump_racer_unknowns.py` 的
  size 表加入 `ascii12`。两份 golden 的 8 个 Racer `car_model_code` 已由 u8 数组
  改为字符串（LDIA/...）。
- **复算**：`python tools/memory_recon/quantify_unknown_gaps.py --json
  build/recon/round655/s1_gap_unknown_gaps_quant.json`；逐 dump 数值验证
  `build/recon/round655/s1_gap_verify.py` → `s1_gap_evidence.json`；完整报告
  `build/recon/round655/s1_gap_REPORT.md`。

## 阶段 1：CameraPose 4 个 f32 常量 + Racer lane_speed_smoothed 闭合（Round 663）

Round 663 复核余下 44 gap（Round655 后）。既有反编译把 `pose+0xFC`、`+0x100`、
`+0x158`、`+0x15C` 分别写成 `(float*)pose[63]`、`[64]`、`[86]`、`[87]` 的数组
索引形式，所以 "pointer-index reader watch" 是假阴性：reader 已在
`sub_43EE70` / `sub_43E7D0` / `sub_4408D0` 里。本轮只用既有 dump + 反汇编/Hex-Rays
闭合 CameraPose 的 4 个 f32（16 B），全部 `confidence: inferred`，没有新采集：

- `target_position_delta_blend_factor` @0xFC：`sub_43CBA0:128-129` 等为 kind3-6
  写 0.25f，`sub_43C870:43-44` 为 kind29 写同一对；`sub_43EE70:54`（kind3/5）与
  `sub_43E7D0:44`（kind4/6）用 `sub_43E270`（target0 非空时 ×0.27027026）把它
  作为 `target_position_delta`（0x20..0x2C）相对新计算 delta 的逐 tick 平滑权重。
- `orbit_offset_attenuation_gain` @0x100：kind3-6 初值 0.2f；`sub_43EE70:58` 与
  `sub_43E7D0:48` 传给 `sub_43E310`。反汇编 43e310 把它当 float：x=clamp(
  target0+0x430,-3,3)，factor=1-((3-x)/6)*gain，再把 orbit_offset_local（0xEC..0xF4）
  的 x/z 乘 factor、y 乘 factor²。
- `lens_distance_bias` @0x158 / `lens_distance_gain` @0x15C：kind14/28 初值
  1.5f / 0.005f；`sub_4408D0:25` 传给 `sub_440840`，后者写 pose+0x54 lens =
  `sub_4E9830`（→`sub_547600` sqrt(x²+y²+z²) 向量长度）×gain+bias。
- Racer `lane_speed_smoothed` @0x828：`sub_40FE70:8-24` 把 +0x808 `lane_speed_base`
  的差值按 caller 的步长 0.2（`sub_40FB90:19`、`sub_40FD90:18`）逐 tick 逼近到
  +0x828（加减后在 +0x808 处夹取）；`sub_40D080:9` 在 +0x834 timed gate 到期时
  清零 +0x828，`sub_419530:27` 初始化清零；`sub_4448D0:200-202` 清零 +0x83C/+0x838。
  inputlive racers1..7 的 +0x808=2.0 而 +0x828=1.2,-0.2,-0.8,-0.6,0.4,-0.45，
  inputlive2=1.6,1.0,2.0,0.6,0.0,-1.25；pairfinal racers1..7 的 +0x828==+0x808。
  故为逐 tick ramp/smoothed 的 lane_speed_base，inferred。

计数（`quantify_unknown_gaps.py` 复算）：CameraPose fields 61→**65**，
covered 372→**388**/400（93.00%→**97.00%**），unknown 28→**12**，gaps 4→**3**
（余 0x10..0x14、0xDC..0xE0、0x160..0x164）；Racer fields 245→**246**，
covered 1360→**1364**/2772（49.06%→**49.21%**），unknown 1412→**1408**，
gaps 33（最大 gap 0x828..0xA18 → 0x82C..0xA18，492 B）；全 layout covered
2049→**2069**、unknown 1459→**1439**、gaps 44→**43**、fields 377→**382**；
实例级 unknown 11528→11464→**11416**。余 43 gap 在 ledger 中仍标
`needs_new_capture=true`（Racer33、CameraPose3、RacerInfo2、AgentBlock2、
FogRegion3）；但复核建议其中 172 B 的 Racer 0x46C..0x518 先做 handling-spec
静态字段级映射，不一定先采集，其余 1267 B（88.0%）需要 active sample/watchpoint。
最大 gap 的 0x83C count
+ 8×24 B event-record array（writer `sub_448540`、reader `sub_427810`/
`sub_428C40`）以及 0x9D0..0xA00 的 4×f32x3 wheel-point 拷贝（writer
`sub_44AEA0`）是下一轮字段级静态闭合的候选，本轮未命名。

数值：5 份完整 dump（pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2）的
活动 CameraPose 都是 kind2，4 个新字段在 dump 中全为 0.0（构造器只对 kind3-6 / 14/28
写非零，故这里只能 code-evidence；与 Round591 glow 字段同等级）。Racer 0x828
在 5 份 dump 中有非零且随 tick 逼近 +0x808 的值（见上）。
golden `pairfinal_state.json` / `gstate_frame1435_state.json` 各新增 CameraPose 的
4 个键（0.0）与 8 个 racer 的 `lane_speed_smoothed`
（pairfinal 为 0,-2×6,-2.25；gstate 为 0×8），JSON 只做插入、其它字节不变；
Rust 提取测试留给 lead。`0xDC` 旧台账的
"constructor writes 0/1/2" 不确切：构造器写的是 0xD8/0xE0/0xE4，不写 0xDC；
0x160 仅 kind10 构造器写 0x3E0B4396，无 reader。

复算/证据：`python tools/memory_recon/quantify_unknown_gaps.py --json
build/recon/round663/s1_unknown_gaps_quant.json`（sha `52d823d1…`）→
`s1_camera_pose_close_verify.py`（27/27 true）→ `s1_camera_pose_close_evidence.json`、
`s1_lane_speed_smoothed_verify.py`（8/8 true）→
`s1_lane_speed_smoothed_evidence.json`；
新 Python 回归 `tools/memory_recon/test_camera_pose_round663_fields.py`（4 tests OK）；完整报告
`build/recon/round663/s1_audit_REPORT.md`。

## 阶段 1：Racer handling-spec 静态字段级映射（Round 664）

Round 664 对 Round 663 留下的 `Racer:0x46C..0x518`（172 B）做静态字段级映射：
只读既有 6 份已初始化 dump（pairfinal/gstatecheck/gstatecheck2/inputlive/
inputlive2/pause，48 个 racer；dialog 未初始化）和既有 Hex-Rays 反编译，
新增 **30 个字段 / 108 B**（2 verified + 28 inferred），未执行新采集。

- **`handling_spec_ptr` @0x474（ptr32，verified）**：`sub_445090:24` 把
  `a2` 写入 `v14[285]`；`sub_4458B0:45` 传
  `&unk_66CAD8 + 1124*i`。48 个 racer 的 `+0x474 == 0x66CAD8 + 0x464*i`。
- **per-gear 派生数组**（`sub_4FCAD0:467-515`，`m < spec.gear_count`，6 或 7 档）：
  `gear_speed_per_rpm_0..6` @0x498 = `1/spec_rpm`（spec_rpm=0 时 0.01f）；
  `gear_rpm_ratio_0..6` @0x478 = `1/(spec.max_rpm*racer[0x498+4m])`；
  `gear_torque_scale_0..6` @0x4B8 = `spec_rpm/spec[8]*0.1*spec[0xD8+4m]`。
  reader 分别见 `sub_4FFA20:597-605/649-653`、`sub_417BC0:39-45`、
  `sub_4FFA20:382-388/827-832`（后者乘 `sub_4FDAC0` 的扭矩插值）。
  6 dump 的 369 个 gear 条目逐字匹配三条公式。
- **`speed_cubed_torque_scale` @0x4D8（inferred）**：`sub_4FCAD0:535-607` 的
  `idx=int(spec[0x17C]*spec[0x94+4*gc])/500` → `spec[0x118+4*idx]` 扭矩曲线，
  乘 `racer[0x4B4+4*gc]`（gc=7 时为 0x4D0）/`spec[0xD4+4*gc]`，
  正常 race 模式除 `((1+*(info+0x50))/3)`、除
  `spec[0x17C]^3*0.36757159`、乘 0.98；48/48 匹配。`sub_4FFA20:57,74-90`
  把它用作 `forward_speed^3` 的系数（再乘 0x578 slip 的 0.5×）。
- **`engine_rpm` @0x4E0（i32，verified）**：`sub_40D2E0:14-92` 用
  `speed*rpm_per_speed[gear]` 选档/夹到 `spec[0x174]..spec[0x178]`，
  `>>3` 平滑后写回；`sub_4FFA20` 多处做 shift 门限比较。
- **`local_planar_speed_signed` @0x4F4（f32，inferred）**：`sub_501800:7-16`
  写 `sqrt(local_velocity_right(0x434)^2+local_velocity_forward(0x43C)^2)`，
  forward<0 时翻 0x4F7 的符号位；`sub_4FDBF0:58-60`/`sub_4FE130:70-72`
  由它乘 `rpm_per_speed[gear]`，`sub_4FFA20` 用 ±0.3 的阈值。
- **4 个 u8 旗标 + 1 个 u32 计时器**：`input_action7_flag`/`8`/`9` @0x46C..0x46E
  来自 `sub_460A90:20-22` 的 replay input nibble；`race_finished_flag` @0x46F
  在 `sub_52B400:119` 等完赛路径置 1、`sub_40FB90:14`/`sub_40FD90:11` 跳过
  AI/input；`handling_inhibit_timer` @0x470 在 `sub_44DDD0:9-10` 每 tick 递减、
  初始/重置路径写 256（`sub_417100:29`、`sub_417260:107`）或 32
  （`sub_448FC0:52`），非零时 `sub_501860:173` 清零牵引输出。

计数（`quantify_unknown_gaps.py` 复算）：Racer fields 246→**276**，
covered 1364→**1472**/2772（49.21%→**53.10%**），unknown 1408→**1300**，
gaps 33→**38**；全 layout fields 382→**412**、covered 2069→**2177**、
unknown 1439→**1331**、gaps 43→**48**；实例级 unknown 11416→**10552**。
余 64 B：三行数组的 slot 7（0x494/0x4B4/0x4D4 三个 4 B 槽，循环不写且未
发现 reader）、0x4DC..0x4E0（grip-bonus flag，car-info 谓词语义未闭合）、
0x4E4..0x4F4（engine/shift 状态 dword）、0x4F8..0x518（动态速度/slip 浮点）。

两份 golden 的 8 个 racer 各新增 30 个键（240 个值/文件），只在原对象内
按字母序插入，其余字节不变；`pairfinal_state.json` 用 pairfinal dump、
`gstate_frame1435_state.json` 用 gstatecheck2 dump 逐值写入。新 Python 回归
`tools/memory_recon/test_racer_handling_round664_fields.py`（3 tests OK）。
完整证据/台账/报告见 `build/recon/round664/s1_handling_evidence.json`、
`build/recon/round664/s1_gap_ledger_after_round664.json`、
`build/recon/round664/s1_handling_REPORT.md`。


## 阶段 1：FogRegion 的 3 个 1B gap 静态 padding 证明（Round 665）

Round 665 对 `FogRegion:0x003..0x004`、`0x007..0x008`、`0x00B..0x00C` 做字节级
静态审计：三个 gap 是 start/center/end 三个 3 字节 RGB 元组各补 1 B 到 4 B 对齐
的 **padding**，不是未命名语义字段。

- **全 exe 引用枚举（IDA xrefs）**：`0x7C85F8..0x7C8A5B`（36 B × 上限 31 条；写者
  `sub_4C70A0` 在 `0x4c7ceb..0x4c7cf9` 把 `dword_7C85F4` 夹到 ≤31）只有两个函数
  引用：`sub_4C70A0`（写者，52 条直接引用指令）与 `sub_4CA350`（读者，1 条直接
  绝对地址引用 `mov [ebp-0x48],0x7C85F8`，之后用寄存器基址+36 步长索引）。对三个 gap 地址 `0x7C85FB`/`0x7C85FF`/`0x7C8603` 的 xrefs
  都是空；对 `dword_7C85F4`（count）只有这两个函数的 5 个引用（`0x4c7c7b`、
  `0x4c7cd7`、`0x4c7cf9`、`0x4c82ac`、`0x4ca3dd`）。全 exe 没有指向该表内部的
  数据指针。
- **写者 `sub_4C70A0`（INI → FogRegion）**：对每条 region 只写
  - start RGB：`0x7C85F8/9/FA + 36*i`（byte store，`0x4c83da/3f2/40a`）；
  - center RGB：`0x7C85FC/FD/FE + 36*i`（byte store，`0x4c7ebe/ed6/eee`）；
  - end RGB：`0x7C8600/01/02 + 36*i`（byte store，`0x4c8138/150/168`）；
  - start/center/end density：`0x7C8604/08/0C + 36*i`（dword，`sscanf("%d")`
    `0x4c844c`、`0x4c7f30`、`0x4c81aa`，随后夹到 0..100 再 dword 写回）；
  - start/center/end node：`0x7C8610/14/18 + 36*i`（dword，`0x4c830c`、
    `0x4c7df0`、`0x4c806a`，随后夹到 `dword_65A9D0-1` 再 dword 写回）。
  没有对 0..2/4..6/8..10 之外的 RGB 字节写，也没有 36 B 整块拷贝/清零。
- **读者 `sub_4CA350`（FogRegion → fog color/density）**：`v28` 从 `0x7C85F8`
  起、每条 `+= 36`；只能看到 offset 0,1,2/4,5,6/8,9,10 的 **byte load**
  （`mov al, BYTE PTR [edx+...]`）与 offset 0xC..0x20 的 dword load
  （`0x4ca40e..4ca421`、`0x4ca62a..` 等）；没有把 RGB 当作 dword/偶数宽读取。
  两个分支（插值/命中）均使用同一组 offset。
- **数值核对**：pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2/pause
  六份已初始化 full dump × 4 条 region 的 offset 3/7/11 共 72 个字节全部为 0
  （dialog dump 的 `dword_7C85F4=0`，无活动 region；golden 也补 0 值 padding
  键）；每条 region 的 `0xC` 处就是 start_density 的 dword，说明这三个字节是
  4B 对齐间隙，而不是数据。
- **YAML/golden/计数**：YAML 新增 `u8`（verified）字段 `start_rgb_pad`@3、
  `center_rgb_pad`@7、`end_rgb_pad`@11，evidence 写明静态 padding 证明；
  pairfinal、gstate 两份 golden 的 4 条 `fog_regions` 各按字母序插入 3 个 0 值
  键（原字段/值不变）。`quantify_unknown_gaps.py` 复算：FogRegion fields 15→**18**、
  covered 33→**36**/36（100%）、unknown 3→**0**、gaps 3→**0**；全 layout fields
  412→**415**、covered 2177→**2180**、unknown 1331→**1328**、gaps 48→**45**；
  实例级 unknown 10552→**10540**。新 Python 回归
  `tools/memory_recon/test_fog_region_padding_fields.py`（3 tests OK）；证据/台账/
  报告见 `build/recon/round665/s1_fogpad_evidence.json`、
  `build/recon/round665/s1_gap_ledger_after_round665.json`、
  `build/recon/round665/s1_fogpad_REPORT.md`。本轮未跑 cargo、未改 `nfs4-align`、
  未改 golden 既有字段语义。

## 阶段 1：Racer handling-spec 余 gap 续闭（Round 665）

Round 665 续做 Round664 留下的 `Racer:0x46C..0x518` 64 B，只读同一组 6 份
已初始化 dump（48 个 racer）和既有 Hex-Rays 反编译，新增 **11 个字段 / 44 B**，
全部 `inferred`。未新采集、未改 Rust、未跑 cargo。

- **纠正 slot 7**：`sub_4FCAD0:424-514` 按 `m < spec.gear_count` 循环，gear_count
  实测为 7 或 **8**（33/48 个 racer=8）；所以 0x494/0x4B4/0x4D4 的 slot 7 是被
  同一循环写入的真实 per-gear 项，三条公式 369/369 匹配（Round664 的 369 已包含）。
  新增 `gear_rpm_ratio_7`/`gear_speed_per_rpm_7`/`gear_torque_scale_7`（各 33 个
  非零；15 个 gear_count=7 的 racer 为 0）。
- **grip 混合**：`blend_surface_grip_flag` @0x4DC（`sub_4FCAD0:35-45`，
  `sub_4FF6B0:38-39` 读到后 surface grip=(grip+1)*0.5）；对应 OpenNFS
  `blendSurfaceGrip`；48/48 为 0。
- **发动机/轮胎状态**：`wheelspin` @0x4E4（`sub_4FFA20:494/611` 置 1，
  `sub_500AD0:62/314` 等读）、`engine_braking_state` @0x4E8（与前者成对清零，
  `sub_50BBB0:27` 读）、`slip_counter` @0x4EC（`sub_5008C0:14-16` 前轮 ++/后轮
  +=2，`sub_501860:240` 清零，`sub_50BBB0:45`/`sub_50BDD0:91` 查 bit0/bit1）、
  `slip_ratio` @0x500（`sub_5017B0:5-8` 在 |forward|>5 时写 right/forward，
  `sub_4FDBF0:37`/`sub_4FE130:38`/`sub_4FFA20:353` 等读）；
  `load_transfer` @0x50C（`sub_501860:255-259` 写
  `racer[0x430]*spec[0x20C]-flt_82861C*0.1`，`sub_501860:230-236` 前后轴分配，
  `sub_502600:4-18` 阻尼，6/6 racer0 数值匹配）；`front_slip` @0x510 /
  `rear_slip` @0x514（`sub_5008C0:18-20/192-199`、`sub_500F20:482/516`，
  `sub_501860:253-254` 衰减；OpenNFS `TireState.frontSlip/rearSlip`）。
  这些字段 48/48 都为 0 或只在特定路径写，因此 confidence 全为 inferred。
- 余 **20 B / 3 gap**：`0x4F0..0x4F4`、`0x4F8..0x500`、`0x504..0x50C`；
  既有反编译里只有 `sub_4448D0` 的清零，没有 reader / 非零 writer / 下标别名。
  下一轮需要 watchpoint 或新采集。

计数（`quantify_unknown_gaps.py` 复算）：Racer fields 276→**287**，covered
1472→**1516**/2772（53.10%→**54.69%**），unknown 1300→**1256**，gaps 38→**35**；
全 layout fields 412→**423**、covered 2177→**2221**、unknown 1331→**1287**、
gaps 48→**45**；实例级 unknown 10552→**10200** B。两份 golden 的 8 个 racer 各
新增 11 个键（88 个值/文件，按字母序插入，其余字节不变）；证据/台账/报告见
`build/recon/round665/s1_handling2_evidence.json`、
`build/recon/round665/s1_handling2_gap_ledger_after_round665.json`、
`build/recon/round665/s1_handling2_REPORT.md`。新增回归
`tools/memory_recon/test_racer_handling_round665_fields.py`。

## 阶段 1：Racer sound-event queue + wheel-particle latch（Round 666）

Round 666 在 `Racer:0x82C..0xA18`（492 B）里静态闭合 **54 字段 / 248 B**（全部
`inferred`）：sound-event FIFO（`0x83C..0x900`，196 B）与 wheel-particle 快照点
（`0x9CC..0xA00`，52 B）。只读既有 5 份 full dump（pairfinal/gstatecheck/
gstatecheck2/inputlive/inputlive2，40 个 racer）、两份 golden、Hex-Rays 反编译与
全 exe 反汇编；未新采集、未跑 cargo、未改 `nfs4-align`。

### sound-event FIFO（0x83C..0x900，196 B）

- **`sound_event_count` @0x83C（u32）**：`sub_448540:8-49` 只在 count<8 时追加、
  随后 `++count`；`sub_427810:63` 与 `sub_428C40:46` 按 count 遍历；`sub_4448D0:200`
  与 `sub_44DDD0:8` 只把 count 清 0（不清 records）。
- **8×24 B records `sound_event_0..7_*` @0x840..0x900**：`sub_448540:38-49` 的 6 个
  dword 依次是 `a2,a4,a3,a5,int(clamp(a6,0,10)*65536),a7`，与字段
  `action,id,group,variant,volume_q16,aux` 逐字节对应：
  - `action`（+0）= writer arg a2；`sub_427810:83` 在 action∈{3,5} 且 id>=0 时走
    `sub_42CDF0` 停声，否则 `sub_42CB70` 刷新。caller 传 1 one-shot、2/4 前/后轮
    声开始、3/5 停止（`sub_44B0F0:18-65` 等 25 个 decompiled callsite 全为 0 的 a7）。
  - `id`（+4）= writer arg a4；`sub_427810:63-82` 在 v11!=0 时 8→9、10→11，再把
    eax=id 传给 `sub_42CB70`（39 槽音频表 `dword_5CF1F4`）或 `sub_42CDF0`；caller 传
    8/10（前/后轮面声）、-1（按 group+variant 动态查找）、12/13/20/21/22。
  - `group`（+8）= writer arg a3（5/6），`variant`（+0xC）= writer arg a5；readers
    分别装入 edx/ebx 作 `sub_42CB70` 的 a2/a4（反汇编 0x427ae8/0x427ad3、0x428f98/
    0x428f80）与 `sub_42DEC0` 实参；`sub_42CA90(group,variant)` 选 40..47 号声库，
    `sub_42C6F0` 按 (group,variant) 选动态 id（如 (5,13)→48、(5,12)→49..51）。
  - `volume_q16`（+0x10）= clamp(a6,0,10)（`flt_593115`=10.0f）后乘 65536.0
    （`flt_593119`，Round598 7/7 读出）取 int，写入 `sub_448540:48`；readers 装入
    ecx 作 `sub_42CB70` 的 a3，`sub_42C5E0` 以 `127*q16/655360` 得 0..127 音量。
  - `aux`（+0x14）= writer arg a7，25 个 decompiled callsite 全传 0；grep `2132`
    仅命中 writer，无 reader 引用，保留为只占位辅助字（值语义未命名）。
- **数值（纠正 Round663 audit 的“记录槽全 0”）**：5 dumps×8 racer 的 count 全 0
  （40/40），但 pairfinal/inputlive/inputlive2 的 racer0 slot0 保留 stale
  `[5,10,6,0,0,0]`，逐项等于 `sub_44B0F0:65` 的调用
  `sub_448540(a1,5,6,10,0,0.0,0)`；其余 317 槽为 0。count=0 而槽内旧值保留与
  “clear 只写 count”一致，说明不能仅凭 count==0 否证记录语义。

### wheel-particle latch（0x9CC..0xA00，52 B）

- **`wheel_particle_state` @0x9CC（u8x4，每轮 1 B，0/1/2）**：`sub_44AEA0:26/41/48`
  读写；caller `sub_44B820:17/24` 在槽的 `dword_5BFE10` surface 表项为 1 或 2 时
  传 a3=1/2；`sub_44ADA0:12` 把非零当 active 并在 :22 清 0；`sub_4448D0:174`、
  `sub_44BB90:39`、`sub_44DA70:9` 也清 0。40/40 个 racer ×4 轮为 0（160 B，effect 未激活）。
- **`wheel_particle_point_0..3` @0x9D0..0xA00（各 f32x3，12 B stride）**：
  `sub_44AEA0:23-25` 读 `wheel_query_N_point`（0x2F0/0x340/0x390/0x3E0），
  `:37-40` 按 `0x9D0+12*wheel` 写 3 个 dword；`sub_44ADA0` 反汇编 0x44adf0 用
  `movs` 把该 12 B 搬到栈上，0x44ae72 调 `sub_539A70`（Round608 verified 的
  particle sprite row update）作粒子位置。**数值**：3 份 dump 的 racer0 wheel2/3
  latched point 各完全相同（wheel2=(-82.26984405517578, 7.817258834838867,
  65.09663391113281)，wheel3=(-81.39049530029297, 7.817258358001709,
  66.31167602539062)），而 live `wheel_query_2/3_point` 与它相差
  0.099/0.365/0.375 m；其余 154 个 latched point 为 0 → 是快照（latch）而非别名。

### 计数与产物

- `quantify_unknown_gaps.py` 复算：Racer fields 287→**341**，covered 1516→**1764**/
  2772（54.69%→**63.64%**），unknown 1256→**1008**，gaps 35→**37**
  （0x82C..0xA18 裂为 0x82C..0x83C 16 B、0x900..0x9CC 204 B、0xA00..0xA18 24 B）；
  全 layout fields 426→**480**、covered 2224→**2472**、unknown 1284→**1036**、
  gaps 42→**44**；实例级 unknown 10188→**8204** B。
- 两份 golden 的 8 个 racer 各按字母序插入 54 个新键（432 值/文件），现有键/
  字节不变；golden 与 pairfinal、gstatecheck2 原始 dump 的新字段逐值相等。
- YAML evidence；回归 `tools/memory_recon/test_racer_round666_sound_wheel_fields.py`
  （3 tests）并更新 round664/665 测试的累计计数；证据/台账/报告见
  `build/recon/round666/s1_gap666_evidence.json`、
  `build/recon/round666/s1_gap666_gap_ledger_after_round666.json`、
  `build/recon/round666/s1_gap666_REPORT.md`。

## 阶段 1：Racer wheel-slip + surface/impact/partner 状态（Round 667）

Round 667 在 `Racer:0x900..0x9CC`（204 B）与 `Racer:0xA00..0xA18`（24 B）里静态闭合
**12 字段 / 39 B**（全部 `inferred`）：`wheel_slip_0..3`（0x9BC..0x9CC，16 B）、
`wheel_surface_variant`（0xA00..0xA04，4 B）、3 个声音 latch（0xA04..0xA07，3 B）、
`wrong_way_counter`（0xA08，4 B）、`wheel_impact_mask`（0xA0C，4 B）、
`wheel_impact_ticks`（0xA10，4 B）、`partner_racer_ptr`（0xA14，4 B）。只读既有 5 份
full dump（pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2，40 个 racer）、
2 份 golden、Hex-Rays 反编译与全 exe 反汇编；未新采集、未跑 cargo、未改 `nfs4-align`。

### wheel_slip_0..3 @0x9BC..0x9CC（4×f32，16 B）

- `sub_44BB90` 反汇编 0x44bcc5 调 `sub_44B9F0`，0x44bcd3 `fstp DWORD PTR [eax+0x9BC]`
  把返回值写入 per-wheel slot（wheel index a2：`eax = racer + 4*a2`）。IDA 的
  decompiled 文本把这一句显示成 `*(float*)(...+2492) = v3`（v3=normal.y）是 x87
  st0 返回值的显示误差：disasm 的 `fstp` 才是真实写入。
- `sub_44B500:33` 把该 slot 与 surface 表阈值 `flt_5BFE00[216*track+9*surface]`（行
  dword[0]）比较，`:47-93` 用 `(planar_speed-row[1])/row[2]*0.5` 重标定并 clamp；
  `sub_44B820:14` 以 `(bits&0x7FFFFFFF)!=0` 判 active；`sub_44B0F0:16-58` 以前后轮
  对的和作 `sub_448540` 的 skid 音量（`flt_593221`=0.5、`flt_593225`=10.0）。
- `sub_44BB90:36-40` 在 airborne 或 `local_road_normal.y(0x80)<dbl_59328D=0.9` 时把
  该 slot 清 0；`:44` 清 `sub_44B820` 的 latch。

### wheel_surface_variant @0xA00（u8x4，4 B）

- `sub_44AEA0:18-21` 为每个 wheel 选 surface index v15（`QueryRoadResult` 的
  `*(u8*)(*(u32*)(racer+80*wheel+812)+8)&0x1F`，airborne/contact==0 时 fallback
  `*(u32*)(racer+0x1D8)`），`:42-43` 写
  `racer+0xA00+wheel = byte_5BFE1C[864*track+36*v15]`；`sub_44B500:100-106` 也写同
  一表字节（`:44-45` 的 wet 分支写 `byte_5BFE20`）。
- `byte_5BFE1C` 是 36 B surface 行 `flt_5BFE00[216*track+9*surface]` 的 dword[7]
  低字节（pairfinal 行值 1/4/7/16/17）。`sub_44B0F0` 读 0xA00/0xA01（front）与
  0xA02/0xA03（rear）作 `sub_448540` 的 a5 variant（group 6 id 8/10）。
- 每 tick 先由 disasm 0x44bd0c `mov BYTE PTR [rax+0xA00],0` 清、`sub_44DA70:10`
  退出时也清；40/40 racer×4 = 160 B 全 0。

### front/rear skid + body scrape sound latch @0xA04..0xA06（3×u8）

- `front_skid_sound_active` @0xA04：`sub_44B0F0:14-32` 在 0xA00/0xA01 任一非零时发
  `sub_448540(racer,2,6,8,variant,volume,0)`（两者都非零时 variant=0xA00、volume=
  `(wheel_slip_0+wheel_slip_1)*0.5*10`；否则只有的那个）并置 0xA04=1；
  `sub_44B0F0:33-37` / `sub_44DA70:12-15` 发 action 3（group 6 id 8 variant 1）stop
  并清 0。
- `rear_skid_sound_active` @0xA05：`sub_44B0F0:38-69` 对称——看 0xA02/0xA03，id 10，
  两者都非零时 variant=0xA03、volume=`(wheel_slip_2+wheel_slip_3)*0.5*10`；stop 为
  action 5（group 6 id 10 variant 1）；`sub_44DA70:17-20` 也清。
- `body_scrape_sound_active` @0xA06：`sub_44C430` 反汇编 0x44cf39..0x44cfb2：
  `fld [eax+0xDC]; fcomp dbl_593365` → 0.2 的 `jae` 跳过；`fld [eax+0x80]; fcomp
  dbl_59334D` → 0.9 的 `jae` 跳过；`fld [eax+0x19C]; fcomp dbl_59332D` → 2.0 的 `jbe`
  跳走；满足 `road_clearance<0.2 && local_road_normal.y<0.9 && planar_speed>2.0` 时
  `sub_448540(racer,4,5,10,v147[7],planar_speed,0)` 并置 0xA06=1，否则若 0xA06!=0 发
  action 5（group 5 id 10 variant 1）stop 并清 0；`sub_44DA70:22-26` 也清。v147 是
  `flt_5BFE00[216*track+9*surface]` 的 9-dword 行副本（line 169），v147[7] 即
  `byte_5BFE1C` 同一 surface variant。

### wrong_way_counter @0xA08（u32，4 B）

- `sub_427710:9-16` 计算 racer heading 与 `dword_64F1A4+84*road_node+24`（VRoad
  forward）的点积，`dword_7C4CF0!=0` 时取负；dot>=0 清 0（:15）；dot<0、grounded
  (`*(WORD*)(racer+420)==0`)、`+2348==0`、`flags&0x20==0` 时 ++0xA08（:29）；>=64 且
  <148 时每 32 tick 调 `sub_42E170`（:31-38）。
- readers：`sub_43F2C0:39` 与 `sub_440550:34` 写 `camera_pose+0xD8 =
  (racer+0xA08>0)`（wrong-way 标志，见 CameraPose 段）；`sub_4D5A84/4D5A94` 比较
  0x40/0x94（sub_4D5A60）；`sub_4DC987`、`sub_524D8D` 也读。40/40 racer 全 0。

### wheel_impact_mask @0xA0C / wheel_impact_ticks @0xA10（2×u32）

- `sub_4496D0:24-31`（driver_state_update `sub_44DDD0:20`）在 `sub_401530()!=0` 后调
  `sub_527010`：它按 8 个 collision 表项与 4 个车轮角点算方向阈值，返回
  wheel bitmask（bit j = 轮 j 的四点都越界，`sub_527010:62-97`）→
  `*(DWORD*)(racer+0xA0C) |= v7`，同时 `*(BYTE*)(racer+0x5A9)|=1`；`sub_42A170:30`
  强制 `|=0xF`；`sub_448680:32` 清 0xA0C。
- `sub_44BB90:8-16`：`*(BYTE*)(racer+0x5A9)&1` 为真时 ++0xA10，否则同时清 0xA0C 与
  0xA10；`:17-32` 在 grounded、normal.y>0.9、0xA0C!=0 且 0xA10<3 时，0xA10==1 发一次
  sound 并对每个置位 wheel 调 `sub_5283A0`。`sub_44B3E0:9-25` 逐位用
  `(1<<wheel)&0xA0C` 决定粒子/skid；`sub_42D2E0:124` 也读 0xA0C。
- `sub_448680:32-33` 在 init 清两者；40/40 racer 全 0。

### partner_racer_ptr @0xA14（ptr32，4 B）

- `sub_402000`（`sub_402050:56`：当 a1 是 `AgentBlock+0x64` 的 `selected_follower`，即
  `sub_402050:53 a1==v7[25]` 时；a2=`*(a1+0x5B0)`，即 `sub_402050:17` 读出的 agent
  组 leader 指针）互写 `*(a2+0xA14)=a1`、`*(a1+0xA14)=a2`；对 a2 flags&4 还调
  `sub_4017D0`，对 a2 调 `sub_401DC0`。`sub_402210:50` 把 leader 的 +0xA14 清 0。
- readers：`sub_43EBC0:17-19`（`sub_4414E0` case 21 camera 的一次 pose 更新）当
  `v9=*(camera_target+4)` 的 `flags&0x20` 非零时，改用 `*(float**)(v9+0xA14)` 的
  `[2]/[3]/[4]`（racer+8/+12/+16 位置）；`sub_441840:35`、`sub_4CF560:13`、
  `sub_50FC70:27-31`、`sub_50F5F0:239`、`sub_4CF780` 也读。40/40 racer 全 0
  （pairfinal `dword_661A7C=0`，无 active HP agent pairing）。

### 计数与产物

- `quantify_unknown_gaps.py` 复算：Racer fields 341→**353**，covered 1764→**1803**/
  2772（63.64%→**65.04%**），unknown 1008→**969**，gaps 37→**37**（0x900..0x9CC 裂为
  0x900..0x9BC 188 B；0xA00..0xA18 裂为 0xA07..0xA08 1 B——0xA07 全 exe 反汇编无任何
  访问）；全 layout fields 480→**492**、covered 2472→**2511**、unknown 1036→**997**、
  gaps 44→**44**；实例级 unknown 8204→**7892** B（8×969+12+8×8+8×8）。
- 两份 golden 的 8 个 racer 各按字母序插入 12 个新键（96 值/文件，全 0）；现有键/
  字节不变。数值：40 个 racer 的 0x9BC..0x9CC、0xA00..0xA07、0xA08..0xA18 全 0。
- 回归 `tools/memory_recon/test_racer_round667_surface_fields.py`（3 tests）并更新
  round664/665/666 测试的累计计数；证据/台账/报告见
  `build/recon/round667/s1_gap667_evidence.json`、
  `build/recon/round667/s1_gap667_gap_ledger_after_round667.json`、
  `build/recon/round667/s1_gap667_REPORT.md`。

## Round668：Racer 0x900..0x9BC 可见性/LOD、碰撞抖动、伙伴渲染与车轮相位（34 字段 / 188 B）

全部 `inferred`；读 5 个 full dump（pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2）
×8 racer=40，另核对 pairfinal 与 gstate_frame1435 两份 numbers-only golden 的逐字段
bitwise 值。反编译语料 `re/decompiled/all/*.c` 与全 exe 反汇编
`build/recon/round655_nfs4.disasm.txt`；脚本/证据在 `build/recon/round668/`。

### 可见性 / LOD / gate

- `detail_lod_state` @0x904（i32）：`sub_50F5F0` 用相机变换把 racer 的 8 个包围盒角投影
  （`v55` 深度和 `v61`，:224-232），与 `flt_5BEC6C..78` 比较后在 :241-250 返回 -1（隐藏）
  或 0..3；`sub_50FC70:16` 先清 0x908，:18 把返回值写 0x904，并把 `v61` 经参数写入
  0x908。`sub_50ED00:19-67` 按 0x904 switch，经 `off_5BED14`（':HB',':MB',':LB',':TB'）
  调 `sub_50DD60(v5,a2,1..3,...)`；`sub_50DD60` 还比较 0x908 与 `flt_5BECCC`。40 racer:
  12 个 -1、28 个 0。
- `visibility_score` @0x908（f32）：同上 v61，`*v69=v61`（sub_50F5F0:232）；`sub_50A3B0`
  用 `<100.0` gate ':OC/:OH'，`sub_50ED00:69` 用 `0x908 - flt_86FA94` 作次 LOD 距离。
  40 racer: 0..117.204（28 个非零，`state==-1` 时恰为 0）。
- `near_camera_road_block` @0x90C（u32）：`sub_44DBF0:4` 每 tick 写
  `=sub_43AC40(*(u32*)(racer+0xFC))`。`sub_43AC40` 以相机 `sub_43ADC0()>>3` 的道路
  block 为起点，在 `dword_5E05B4[378*block+45+j]`（同 `dword_655B9C` 个）的邻接 block
  表里找 racer 的 `road_query_block_index`。0x90C!=0 才执行 `sub_44B500`（轮打滑）、
  `sub_44C430` 碰撞粒子（sub_527E80/527C90）、`sub_44D7E0` 烟、`sub_44BD80` 抖动积分、
  `sub_435BD0:65`/`sub_436430:48`。40/40=1（全部在相机邻接 block 内，无 0 样本）。
- `roof_zone_active` @0x910（u32）：`sub_44DBF0:5` 写
  `=sub_439AB0(racer+8, road_node, racer+0xF8)`。`sub_439AB0` 若 road-query 参考多边形
  flags byte+8 有 0x20 或 `sub_4399D0` 真（road node 左右 roof-zone 字节 +80/+81 == 2）
  则真。`sub_50D6F0:51-66` 在 0x910!=0 时向两侧走 road node 直到遇到非 roof-zone，颜色
  混合按 `256-32*i` 淡出（sub_4399D0）。40/40=0。
- `detail_frame_counter` @0x914 / `detail_frame_tick` @0x918（u32×2）：`sub_50ED00:85-88`
  仅当全局 tick `dword_853B5C` 与缓存 0x918 不同才 ++0x914 并更新 0x918；:89 的
  `((counter&1)==0 || dword_853B24!=0)` 是隔帧节流（否则早退）。40/40=0。

### 碰撞抖动冲量（sub_4494B0/4495E0/44BD80）

- `shake_impulse_a` @0x91C / `shake_duration_a` @0x920：`sub_4494B0:34-39` 在
  `*(float*)(racer+0x1AC)>=5.0` 时 `v10=clamp(*(f32*)(+0x1AC)*flt_593149(0.0222222),
  0,flt_59314D(1.5))`，写 `0x91C=v10*v12`（`v12=dword_67613C(0.007638889)*
  *(f32*)(*(racer+1140)+588)*flt_593145(0.75)`）、`0x920=a2`；随机符号 = 对 byte+0x91F
  异或 0x80（:39）。`sub_4495E0:12` 在 normal.y<=-0.9 时写 0x91C=1/240、0x920=rand%12+24。
  `sub_44BD80:201-238` 用 `sin(dur*flt_5932BD(0.083333))*dur*flt_5932BD*value` 注入
  0x974；`sub_44BD80:595-608` 递减 0x920。`sub_44DA70:34`、`sub_448680:42` 清零。
- `shake_impulse_b` @0x924 / `shake_duration_b` @0x928：同 `sub_4494B0:40-47`，使用
  `v11=flt_593145*(dword_676140(0.0125)**(f32*)(*(racer+1140)+588))`，随机符号在
  byte+0x927；`sub_4495E0:16-17` 同上；注入 0x978（sub_44BD80:240-330）；
  递减 :611-626；`sub_44DA70:35` 清零。
- `spinout_counter` @0x92C（u32）：`sub_44C430:187-198` 在
  `(flags&0x10 || *(int*)(racer+0x1AC)>10.0) && 0x92C==0` 时
  `+=int(fabs(*(f32*)(racer+0x1AC))*dbl_59331D)`；`sub_44D7E0:13-15` 自增，
  :27-64 在非零时按 <=64/>64 调 `sub_527E80`/`sub_528090`（烟），:42-70 在 grounded、
  speed>=0.5f 且 |local velocity x,z|<dbl_5933A5 时清 0；`sub_427710:24` 以 0 为前提
  计 wrong-way；`sub_40AE70:227` +40 分；`sub_5133E0:39` 状态 case。40/40=0。

### 伙伴车辆渲染状态（sub_401DC0 / sub_401CD0 / sub_50CC00）

- `partner_render_flag_0` @0x930 / `partner_render_flag_1` @0x934（u32×2）：
  `sub_401DC0` 写 1（disasm 0x401f9d/0x401faa）、`sub_401FD0:4-5` 清 0；
  `sub_40AE70:28` 与 `sub_50FC70:28-32` 都要求两者非零。二者总一起写，具体分工未知。
- `partner_render_phase` @0x938（u32）：`sub_401DC0:38`（disasm 0x401fba）写入由
  v12 parity 得到的 0/1（:30-37 按道路几何两侧点积翻转）；`sub_40AE70:40` 用它选
  ±2.0 伙伴灯偏移的符号（奇数 road node 用 dword_853B5C&0x20）。
- `partner_render_basis` @0x93C（f32x9）：`sub_401DC0:25` 从 `unk_5C3A3C` qmemcpy
  36 B 到 racer+591 floats（disasm 0x401df5）；pairfinal 内存 0x5C3A3C =
  [1,0,0,0,1,0,0,0,1] 单位阵。`sub_50CC00` 把 racer+591 交给 `sub_4F13E0`，用于画
  partner 的 cop_model_ptr（0xA1C）。40/40=0（未配对）。
- `partner_render_anchor` @0x960（f32x3）：`sub_401CD0`（disasm 0x401d84/0x401d95）算
  `0x960=racer.position-v5`（v5 为 `sub_546CB0` 的 heading basis 经 `sub_546F20` 缩放
  ±2.0），再在 0x401da9 `0x964-=*(float*)(racer+0x148)`；`sub_401DC0` 调它两次
  （0x401f0b/0x401f81）。`sub_50CC00:44-48` 读 a1[600..602] 投影 cop 模型深度并把
  &v7 传给 `sub_4F13E0`。40/40=0。

### 姿态角与抖动角/速率/幅度（sub_44C430 / sub_44BD80 / sub_441250）

- `body_pose_angle` @0x96C（f32）：`sub_44C430:112-170` 以 `±flt_59330D`(1/180) 向
  0x970 追踪并在差 <step 时 snap。`sub_50DD60` disasm 0x50e4c6 把 0x96C 传给
  `sub_546C50`（X 轴旋转矩阵），紧接着用 `off_5BEDF4`（':OS'）找 part 并由
  `sub_4F0E00` 画。40/40=0。
- `body_pose_target` @0x970（f32）：`sub_4FF6B0:79` 在 `*(f32*)(racer+0x54C)>0.5` 且
  `*(*(racer+1140)+596)==1` 时写 0x3E800000（0.25）；`sub_501860:126-131`
  （disasm 0x501994/0x5019c7）同条件下写，且 forward velocity > 0x4132CFDF（11.17）时
  写 `flt_59BD78/(v+flt_59BD74)+flt_59BD7C`。`sub_448680:37` / `sub_44DA70:28` 清 0。
  40/40=0。
- `shake_angle_a` @0x974 / `shake_angle_b` @0x978（f32×2）：`sub_44BD80:22-23` 每 tick
  清 0 后，从 clamp 过的衰减速率（0x980→0x974、0x97C→0x978，:50-140）加 0x920/0x928
  的 sin 注入，再 clamp 到 ±(dword_67613C/676140 × *(f32*)(*(racer+1140)+0x24C))，
  最后加随机噪声（`sub_54B9B0`，幅度 0x984）与 wheel-slip 项。读：`sub_441250:28-90`
  （相机旋转矩阵 `sub_54C7D0/54C830/54C890`）、`sub_4C08B0:10`、`sub_50BFA0:39-60`
  （模型矩阵）。40/40=0。
- `shake_rate_a` @0x97C / `shake_rate_b` @0x980（f32×2）：`sub_44BD80` 起先
  `*=dbl_59329D(0.75)`，分别 clamp 到 ±(dword_67613C × `*(f32*)(*(racer+1140)+0x24C)`)
  与 ±(dword_676140 × 同值)，然后 0x97C 复制到 0x978、0x980 复制到 0x974；:61-97 的
  `|rate|>1.5` 加法项用 planar_speed 驱动。`sub_448680:40-41`、`sub_44DA70:31-32`
  以及 0x90C==0 路径（disasm 0x44c052/0x44c05f）清 0。40/40=0。
- `shake_amplitude` @0x984（f32）：`sub_4493F0:8` 从 surface 表 `flt_5BFE00` 行值 ×
  `*(f32*)(*(racer+1140)+592)` 起算，:28 再乘 `sub_5471C0(clamp(planar_speed))`；
  `sub_44BD80:520-600` 乘 `(1+sum(wheel_slip_channel_0..3)*dbl_5932C5(0.125))` 并加
  `0x57C*wheel_slip_quadrant`；`sub_50BB40:13-14` 用它放大随机偏移 0x99C/0x9A0。
  40/40=0。

### 车轮接触、颜色、相位与 FX（sub_50DC00 / 50BCxx / 449960 / 50A3B0）

- `slip_angle` @0x988（f32，圈）：`sub_44C430:1160-1258` 在变换后的一个速度分量 <0 时
  取 `target=sub_547250(atan2)`（两速度分量），当 |local_velocity_forward|>3.0 再加
  `24*racer+0x464*flt_593385(1.5258789e-5)`；然后以 ±flt_593389(0.01) 向 target 平滑，
  最后 clamp 到 [flt_593395, flt_593391]（±0.2）。`sub_50DD60` disasm 0x50e29e 把
  0x988 传给 `sub_546CB0` 作为 `:OH`（off_5BEDB4）的 X 旋转。40 racer: 31 个非零，
  -0.06..0.05 圈。
- `wheel_contact_color_argb` @0x98C（u32）：`sub_50DC00` 对 4 个轮各调
  `sub_439880(racer+0xF8 轮查询,1)` 后按字节平均 R/G/B 并 |0xFF000000；
  `sub_50DD60` disasm 0x50deca 存到 +0x98C，`sub_50C580`/`sub_50C200` 可能再改；
  `sub_50D6B0`/`sub_50D6F0` 送 THRASH 颜色状态 `sub_4F0370`，`sub_507900:61-62` 复制。
  40/40 非零且 alpha=0xFF（pairfinal[0]=0xFF9DA6EC）。
- `model_roll_phase` @0x990（f32）：`sub_44C430:99-109` 每 tick 加
  `local_velocity_forward(0x43C)*flt_593309(0.000699058)`；`sub_4D1C80:141-150` 把
  -0x990 传给 `sub_547340`（3×3 矩阵 X 旋转），disasm 0x4d1eff/0x4d1f19 也直接读作
  angle。24/40 非零，max 0.614 圈。
- `wheel_phase_a` @0x994（f32，圈）：`sub_50BDD0:24-36`
  `rate=clamp(local_velocity_forward*flt_59E307+wheelspin(0x4E4)*dbl_59E30F,...)`，
  按 `delta_tick*dbl_59E327*rate` 累加进 0x994、wrap 到 [1.0,dbl_59E337]，再
  `sub_546C50(0x994)` 建 X 旋转矩阵（sub_50DD60:144 的轮组）。
- `wheel_phase_b` @0x998（f32，圈）：`sub_50BBB0:19-61`
  `rate=clamp(local_velocity_forward*flt_59E2CB+engine_braking_state(0x4E8)*dbl_59E2CF,...)`
  累加（delta×dbl_59E2DF），wrap 到 [1.0,dbl_59E2EF]，`sub_546C50(0x998)`
  （sub_50DD60:143 的另一轮组）。40/40 与 0x994 位型相等（0..0.932 圈）。
- `shake_offset_a` @0x99C / `shake_offset_b` @0x9A0（f32×2）：`sub_50BB40:13-14` 在
  `dword_828F58!=dword_853B5C` 时写
  `0x99C=fabs(0x984)*-sub_54B9B0()`、`0x9A0=fabs(0x984)*-(1-sub_54B9B0())`；
  `sub_50DD60` 在 FCE 顶点变换中 `fadd [eax+0x99C]`（8 处）和 `[eax+0x9A0]`（4 处）加
  jitter。40/40 位型 0x80000000（-0.0，幅度 0）。
- `wheel_contact_height` @0x9A4（f32x4）：`sub_449960:52`（disasm 0x449add
  `fstp [eax+0x9A4]`）写 `v4[12*i+4] - v23[20*i+189]`，即 `sub_439830` 后的路面接触点
  y 减去 racer+0x2E8+80*wheel+0xC 的轮样本 y；`sub_50BA00:8` 读它作轮/车身接触高度
  修正。40/40 非零，范围 -0.094..0.007。
- `fx_phase` @0x9B4（u32）/ `fx_phase_tick` @0x9B8（u32）：`sub_50A3B0:186-243` 按
  `delta_tick*round(v180)` 累加、`&0x7FF`、把当前 tick 写 0x9B8，再用
  `fild [0x9B4]*dbl_59E26F` 调 FCE 顶点色/flicker。40/40 非零：phase 40..2027，
  tick 299..674。

### 计数与产物

- `quantify_unknown_gaps.py` 复算：Racer fields 353→**387**，covered 1803→**1991**/2772
  （65.04%→**71.83%**），unknown 969→**781**，gaps 37→**36**（0x900..0x9BC 188 B 整块
  消失；0xA07..0xA08 1 B 仍在）；全 layout fields 492→**526**、covered 2511→**2699**、
  unknown 997→**809**、gaps 44→**43**；实例级 unknown 7892→**6388** B
  （8×781+12+8×8+8×8）。
- 两份 golden 各按字母序插入 34 个新键（272 值/文件），值从各自 dump
  （pairfinal / gstatecheck2）逐字段 bitwise 写出；删新键后与 HEAD 逐值相同。
- 回归 `tools/memory_recon/test_racer_round668_fields.py`（4 tests）并更新 round664/
  665/666/667 测试的累计计数；`quantify_unknown_gaps.py` 与这些测试的 SIZES 增加
  `f32x9:36`。`s1_gap668_verify.py` 25/25 PASS（含 40 racer 数值断言、golden 与 dump 的
  544 次逐字段位型比较、HEAD 旧键不变）。证据/quant/报告见 `build/recon/round668/`。

## Round669：Racer 尾部车轮外形/glow 源色/部件 latch、spinout 偏移、AI 目标与状态（17 字段 / 116 B）

全部 `inferred`；读 5 个 full dump（pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2）
×8 racer=40 与两份 numbers-only golden 的逐字段 bitwise 值。反编译语料
`re/decompiled/all/*.c` 与全 exe 反汇编 `build/recon/round655_nfs4.disasm.txt`；
脚本/证据在 `build/recon/round669/`。

### 车轮 FCE 部件半尺寸（0xA2C..0xA5C，4×f32x3=48 B）

- `wheel_extent_0..3` @0xA2C/0xA38/0xA44/0xA50（f32x3，轮序 FL/FR/RR/RL 与
  ':HLFW'/':HRFW'/':HRRW'/':HLRW' 一致）：`sub_508D70:113-140` 先把 4 个三元组写
  `unk_5BED04/08/0C`（dump=0.18/0.19/0.19），再按高/中 LOD 的轮部件名列表
  （':HLFW'→':MLFW'、':HRFW'→':MRFW'、':HRRW'→':MLRW'、':HLRW'→':MRRW'）找 part 并调
  `sub_4ECAC0(fce_model, i, racer+651|654|657|660)` 覆盖。`sub_4ECAC0:20-24,37-156`
  用顶点数 `*(model+4*i+1312)`、顶点基址
  `*(model+20)+8248+12**(model+4*i+1056)` 求每轴 (max-min)*`dbl_59A254`（=0.5）。
  读者 `sub_4497D0:47` 把 `triple[wheel]` 的 z/x 分量按 `1-|sin|` 混合成每轮
  skid/smoke 发射尺寸；`sub_44AEA0:16`、`sub_44ADA0:15` 在 `sub_44B820` 的轮循环中
  按轮调用，结果送 `sub_539A70`。数值：pairfinal 8 racer×4 轮 = 32/32 与 FCE 顶点
  公式逐项一致（abs err <1e-7；名字表在 model+0xE28、数量 model+0x11C）。
- 残留：0xA84..0xAC4 64 B（未被任何字段或访问覆盖，5 dumps 全 0）。

### glow-A 源色（0xA6C/0xA70，8 B）

- `glow_a_source_color` @0xA6C / `glow_a_source_color_secondary` @0xA70（u32）：
  `sub_508590:8-15` 写 0xFF8080FF（前者），后者默认 0xFFFF8080，car_catalog_id
  (info+0x10) 为 12/22 时也 0xFF8080FF；仅 `flags(0x1F8)&0x20` 时由
  `sub_508D70:34-35` 调用（与 glow-A 渲染门一致）。`sub_44E380:33-34` 把这两个
  dword 拷入 glow_a_color(0x75C)/glow_a_color_secondary(0x760)。5 dumps 全 0
  （glow-A 路径在这些帧未开）。

### 每 FCE 部件一次性特效 latch（0xA74..0xA84，16 B）

- `part_effect_flag_0_3/4_7/8_11/12_15`（u8x4×4）：`racer+0xA74+i` 是按高 LOD 部件
  索引 i 的 1 B latch（i 索引 FCE model+0xA28 的表，count `*(model+0x58)` 在 40 个
  racer 为 15 或 16）。`sub_44A510:221-223` 对 ':LICENSE'-like part、:233-257 对名称
  首字母 H/T/S/R/B/P 的 part 在距离门内用 part 位置 `sub_528200` 并置 1（同时
  `sub_448540(...,13,1.0,0)`）；`sub_44E620:118-123`、`sub_50A3B0:278-286` 跳过已为
  1 的 part；`sub_507900:96` 也读。5 dumps 40 racer 全 0。

### spinout 烟偏移（0xAC4 f32x3）+ 部件可见性模式（0xAD0 u32）

- `spinout_smoke_offset` @0xAC4（f32x3）：`sub_44D7E0:26-36`（重复于 :46-56）以
  racer.position + right(0x34)*0xAC4 + up(0x40)*0xAC8 + forward(0x4C)*0xACC 调
  `sub_527E80`/`sub_528090`（spinout 烟），受 0x90C!=0 与 0x92C 门控。写者
  `sub_5084D0:9-34`（仅 `sub_508D70:112` 调）：x=y=0，z = v4 = fce_model+84 的 float
  ×0.85（v6=0）/-0.25（v6=1）/-0.85（v6=2），v6=`sub_472FD0(sub_473410(info+0x10))`
  （car catalog byte +953）。数值 40/40：x=y=0 且 z 恰为三乘积之一。
- `part_visibility_mode` @0xAD0（u32）：`sub_508D70:141-151` 写 0/1/2：car_id
  (info+0x14)<=0x31 且 `sub_472D10(car_id)==0` 时，`sub_472C30`（car record +888 bit
  0x200）→2，`sub_472BE0`（bit 0x100）→1。读者 `sub_50DD60:80-104`：0→v66=true，
  1→(car_info+36)==0，2→false；v66 配合 `dword_8287C0&1` 把 part 可见性 v61 清 0
  （:147 也读 0xAD0 的推导 v66）。5 dumps 序列：pairfinal [0,2,0,0,0,0,0,0]、
  gstatecheck/gstatecheck2 [0,0,2,0,0,0,0,0]、inputlive [0,2,0,0,0,0,0,0]、
  inputlive2 [0,2,0,0,0,0,2,0]（只观测到 0/2）。

### AI 目标 delta、特殊状态与 leader 指针（0x80C/0x830/0x834/0x838/0x5B0）

- `ai_target_delta` @0x80C（f32x3）：`sub_40DFA0:17-20` 调 `sub_41B8B0(racer)` 把返回
  3 个 float 存 a1[515..517]；:21-27 用 a1[517]（0x814）的 atan2 求目标方位角并与
  0x208 heading 角比较。`sub_41B8B0:83-86` 返回分支向量（如 `sub_41B0A0:11-18`
  = leader(0x5B0)->position(8) − racer->position(8)）；AI 更新 `sub_40FB90:22`、
  `sub_40FD90:21` 调 `sub_40DFA0`。数值：racer0（玩家）恒 0；pairfinal/inputlive/
  inputlive2 各 7 个 AI 非零（13..19 m），gstatecheck/gstatecheck2 全 0。
- `ai_special_state_deadline_tick` @0x830（u32）/ `ai_special_state_active` @0x834
  （u32）：`sub_40CF60:8-41` 维护 0/1 active 与 deadline = a3(160)+tick，:14 以
  tick<deadline 续期；`sub_40D080:4-9` 到期清状态。active 读者 `sub_40FB90:24`、
  `sub_40FD90:22`、`sub_40D0E0:20`、`sub_40D1E0:9`、`sub_40D260:12`；调用者
  `sub_40D1E0:8`、`sub_40D260:11`、`sub_40D0E0:24,28`。40 racer 都 0（未武装）。
- `ai_stuck_counter` @0x838（u32）：`sub_41B8B0:70` 在
  |local_velocity_forward(0x43C)|<`dbl_591F58` 时 ++；:71 用低字节 bit 0x20 选
  `sub_41B1D0`/`sub_41B6D0`；:75-78 >1000 清 0 并 `sub_448FC0(...,6)`；:46 清 0。
  反汇编 `0x41b9b7 inc [eax+0x838]`。40 racer 都 0。
- `ai_leader_racer_ptr` @0x5B0（ptr32）：`sub_401940:23` 把 a2+0x5B0 设为组 leader
  a4（a4+0x5B4 是共享 AgentBlock）；`sub_401B90:4` 复位。读者
  `sub_402050:17`（:53-56 当本 racer 是组 leader 时走 partner 互写 0xA14 路径）、
  `sub_402400:12,34,45,53`、`sub_4026B0:13,31,36`、`sub_41B0A0:11-15`（leader 位置
  差）等。5 dumps 全 0（未分组）。
- 残留：0x5A8..0x5B0 8 B（0x5A8/9/A/B byte flags、0x5AC 事件位仍未知）、
  0x82C..0x830 4 B（AI 状态前的 1 个未命名 dword）、0xA07 1 B 保持。

### 计数与产物

- `quantify_unknown_gaps.py` 复算：Racer fields 387→**404**，covered 1991→**2107**/2772
  （71.83%→**76.01%**），unknown 781→**665**，gaps 36→**34**（0x80C..0x818 消失；0xA2C..
  0xA5C 消失；0xA6C..0xAD4→0xA84..0xAC4；0x5A8..0x5B4→0x5A8..0x5B0；0x82C..0x83C→
  0x82C..0x830）；全 layout fields 526→**543**、covered 2699→**2815**、unknown 809→**693**、
  gaps 43→**41**；实例级 unknown 6388→**5460** B（8×665+12+8×8+8×8）。
- 两份 golden 各按字母序插入 17 新键（8 racer×17=136 值/文件），值从 pairfinal /
  gstatecheck2 dump 逐字段 bitwise 写出；删新键后与 HEAD 逐值相同。
- 回归 `tools/memory_recon/test_racer_round669_fields.py`（3 tests），更新 round664..668
  测试的累计计数与 666 的 gap 形状；`python -m unittest discover -s tools/memory_recon
  -p "test_*.py"` 125 tests OK（8 skipped）；`s1_gap669_verify.py` 27/27 PASS。
  证据/quant/报告见 `build/recon/round669/`。

## Round670：Racer 状态/事件 flags、AI 目标 node offset、respawn 计数、镜部件 latch 与 3 个对齐 padding（13 字段 / 45 B）

`inferred` 10 个 + `verified` padding 3 个；读 5 个 full dump（pairfinal/gstatecheck/
gstatecheck2/inputlive/inputlive2）×8 racer=40 与两份 numbers-only golden 的逐字段
bitwise 值。反编译语料 `re/decompiled/all/*.c`、全 exe 反汇编
`build/recon/round655_nfs4.disasm.txt`；脚本/证据在 `build/recon/round670/`。

### 状态 flags 与事件位图（0x5A8 / 0x5AC，8 B）

- `racer_state_flags` @0x5A8（u32，inferred）：多位状态字。字节 0x5A8 的 bit
  0x01/0x02/0x04/0x08/0x10/0x20/0x40/0x80 都被 test（如 0x401333、0x40cb5d、
  0x40ffc2、0x40a788、0x40bb68、0x410ec4、0x40cff9、0x4101eb），并有 or/and 置清位
  （0x40bbb0/0x40bbbe = 0x10，0x40cfa9/0x40cfb7 = 0x40，0x410faa/0x4110b3 = 0x20）；
  字节 0x5A9 的 bit 0x01/0x02/0x04/0x08 也被 test（0x4016de、0x402a0e、0x403024、
  0x418bbe），其中 bit 0x200 测试点最多并在 sub_403220/sub_403430 与 dword_7C4CF0
  比较（反向行驶状态）；字节 0x5AA bit 0x01（0x40fe89/0x41029c）；0x418059 的
  `and WORD [eax+0x5A8],0xDF7F` 清 bit 0x80/0x2000。bit 0x40 与 0x830
  `ai_special_state_deadline_tick` 同一组 sub_40CF60/sub_40D080 arm/expire。40/40
  racer = 0x10000（即 byte 0x5AA bit0），单字段命名，未逐位命名。
- `racer_event_flags` @0x5AC（u32，inferred）：活动事件位图。sub_409600:5 以
  `a4[363] & dword_5CBC5C[event]` 去重，:8 用 OR 置位；dword_5CBC5C[0..29] 在
  pairfinal 内存是 1<<event（加若干别名）。sub_409600 用 dword_5CBCBC/5CBCA0/
  5CBC9C/5CBCA4/5CBCA8（0x40000/0x2000/0x10000/0x40000/0x80000）清位，并在 case
  7/9/10/13/20 清零整字；sub_4038F0:10,22,27 清 0x4000/0x8000/0x01；sub_419530:33
  清零。40/40 dumps = 0（无活动事件）。

### AI target node offset 与 respawn 计数（0x7FC / 0x2A8）

- `ai_target_node_offset` @0x7FC（i16，inferred）：sub_5241C0:84 写
  `(参考 racer 的 road node，dword_7C4CF0!=0 时取反向) + dword_65A9D0*clamp(速度差,
  +-10) - *(int*)(a1+0x7F8)`；sub_417260:31,37,49 与 sub_5241C0:84-94 以
  dword_65A9D0 加减夹到 ±100；sub_4168E0:18,25,65 读有符号 word 与 flt_591DF8 比，
  置/清 0x5A9 bit 0x200（经 sub_403220/sub_403430 的反向判定）；sub_417100:34、
  sub_417554、sub_5241C0:29 清零。40/40 dumps = 0。全 exe 在 +0x7FC 只有 16 处
  WORD 访存，无 +0x7FE/+0x7FD/+0x7FF。
- `respawn_counter` @0x2A8（u32，inferred）：sub_448E60:8 在恢复例程开头
  `++*(u32*)(result+680)`；调用者 sub_449160:41,44、sub_44DDD0:34（0x900 respawn
  timer 路径后）。sub_448E60 随后清 spinout_counter(0x92C) 并用 sub_448C20/
  sub_439AB0 重新摆位/定向；sub_405790（disasm 0x40572d）与 0x288..0x2AC 进度块一起
  清零。40/40 dumps = 0。
- `ai_group_candidate_racer_ptr` @0x6E8（ptr32，inferred）：sub_40BBD0 遍历 racer_table，
  以 sub_41C9C0(road node 0xF8) 的进度差绝对值 ≤50 选最近候选（并列用 sub_4E9830
  距离），存入 a1[442]（disasm 0x40bd67，开头 0x40bc21 清 0）；sub_40C2B0:8-12 在
  flags(0x6C4)&0x10、0x5B0 leader==0 且本指针非 0 时调 sub_401530(ptr) 并用
  sub_401940(2, racer, ..., ptr, 0.0) 组队。40/40 dumps = 0（未分组）。

### 镜部件一次性 latch（0xA84..0xA98，20 B，5×u8x4）

- `mirror_part_effect_flag_0_3/4_7/8_11/12_15/16_19` @0xA84/0xA88/0xA8C/0xA90/0xA94
  （u8x4×5，inferred）：racer+0xA84+i 的第二个 per-FCE-part 一次性 latch，i 是完整
  FCE part slot（sub_4EDAE0 循环上限 `*(model+0x11C)`；40 racer 的模型有 18 或 20 个
  part 名，所以最大 index 19 → 0xA97）。sub_44A510:148-159 对 ':OLM'(0x5931f9)/':
  ORM'(0x5931fe) 查出 slot 后检查 `*(racer+slot+0xA84)==0 && sub_4E9830(...)<a6`，
  为真则置 1 并 `sub_448540(...,13,1.0,0)`；sub_50E3D5 / sub_50E44F 用
  0x5BEDD4/0x5BEDE4 表的 ':OLM'/':ORM' 查 slot 后读同一字节，sub_4D1E04 也为 ':ORM'；
  反汇编为 `cmp/mov BYTE [eax+part_index+0xA84]`（0x44a860/0x44a8ab、0x4d1e04、
  0x50e3d5/0x50e44f）。5 dumps 的 8 个车型 part 名表中没有 ':OLM'/':ORM'，40/40
  racer 这些字节全 0。0xA98..0xAC4（44 B）仍为未知（无直接 offset 访问、全 0）。
- 计数：Racer fields 404→**417**，covered 2107→**2152**/2772（77.63%），unknown
  665→**620**，gaps 34→**28**（0x2A8..0x2AC、0x5A8..0x5B0、0x6E8..0x6EC、0x7FC..0x800、
  0x82C..0x830、0xA07..0xA08 消失；0xA84..0xAC4→0xA98..0xAC4）；全 layout fields 543→**556**、
  covered 2815→**2860**、unknown 693→**648**、gaps 41→**35**；实例级 unknown
  5460→**5100** B（8×620+12+8×8+8×8）。

### 对齐 padding（静态证明，verified）

- `ai_target_node_offset_align_pad` @0x7FE（u16）：位于 i16 0x7FC 与 4 字节对齐的
  ai_state u32(0x800) 之间；反汇编无任何 +0x7FE/+0x7FD/+0x7FF 操作数，40/40 为 0。
- `ai_special_state_align_pad` @0x82C（u8x4）：位于 lane_speed_smoothed f32(0x828) 与
  8 字节对齐的 AI 特殊状态块(0x830..) 之间；无 +0x82C 操作数（4 个 0x82C 命中是无关
  栈负偏移），0x828 是 4B float、0x830..0x838 是 4B dword，40/40 为 0。
- `wrong_way_align_pad` @0xA07（u8）：3 个 1B sound-active(0xA04..0xA06，单字节
  store) 与 u32 wrong_way_counter(0xA08) 之间；无 +0xA07 操作数，40/40 为 0。

### golden 与产物

- 两份 golden 各 8 racer×12 新键（values: racer_state_flags=0x10000，其它全 0），
  逐字段 bitwise 对齐 pairfinal/gstatecheck2；删新键后与 base `3da25509` 相同。
- 回归 `tools/memory_recon/test_racer_round670_fields.py`（3 tests），更新 round664..669
  测试累计计数与 gap 形状（664/665 的 gaps 索引 17..19→16..18）；quant
  `build/recon/round670/s1_gap670_quant.json`；证据 `s1_gap670_evidence.json`。

## Round671：Racer effect-state snapshot 保留尾部 0xA98..0xAC4（4 reserved 字段 / 44 B）

`verified` 4 个（均为 **reserved，非语义字段**）。读 5 个 full dump
（pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2）×8 racer=40 与两份
numbers-only golden 的逐字段 bitwise 值；反编译语料 `re/decompiled/all/*.c`、全 exe
反汇编 `build/recon/round655_nfs4.disasm.txt`；脚本/证据在 `build/recon/round671/`。

### 证据：80-byte snapshot block 的 0x50 整块操作

- racer+0xA74 起 0x50 字节（0xA74..0xAC4 = 80 B）在 `sub_444880` 被一次清零：
  disasm `0x44489f mov edx,0x50` → `0x4448a4 add eax,0xa74` → `0x4448a9 call 0x547c8c`
  （另一次 `sub_547C8C(this+0x558, 0x28)` 是相邻的 40 B wheel-slip block）。
- 同一 block 在 4 个拷贝/序列化点以恰好 0x50 字节整体搬运：`sub_445B3E`
  （0x445b2f `mov ecx,0x50`; 0x445b3e `lea edi,[eax+0xa74]`，回填 racer）、
  `sub_45122A`（0x45121b `mov ecx,0x50`; 0x45122a `lea esi,[eax+0xa74]`，拷出）、
  `sub_4531D3`（0x4531ce `mov edx,0x50`; 0x4531d3 `add eax,0xa74`，流式写出）、
  `sub_512EB6`（0x512ebf `mov ebx,0x50`; 0x512eb6 `add edx,0xa74`，流式写出）。
- block 内只有前 36 B 有逐字节语义：0xA74..0xA84 是高 LOD 部件 effect latch
  （index < *(model+0x58)=15/16），0xA84..0xA98 是 20-byte mirror-part latch
  （index <= 19）。余下 44 B（0xA98..0xAC4）没有任何逐字节访问：
  对 651631 条指令做操作数扫描，0xA98..0xAC3 的偏移操作数为 0（唯一落在该数值区间的
  token 是 0x4cb818 的 `sub esp,0xaa4`，不是内存偏移）；Hex-Rays 语料只索引
  2676(0xA74) 与 2692(0xA84)；非块访问的 +0xA74 全是 BYTE PTR 的 per-slot latch 操作。
- 5 dumps ×8 racers 的 0xA98..0xAC4 全部为 0。因此把这 44 B 记为 block 的 opaque
  reserved 尾（不是语义字段，不猜用途），仍计入 layout 覆盖（0xA74+0x50=0xAC4 恰为
  已命名字段 spinout_smoke_offset 的起点）。

### 新字段

| offset | type | name | confidence |
|---:|---|---|---|
| 0xA98 | u8x32 | `part_effect_state_reserved_0_31` | verified |
| 0xAB8 | u8x4 | `part_effect_state_reserved_32_35` | verified |
| 0xABC | u8x4 | `part_effect_state_reserved_36_39` | verified |
| 0xAC0 | u8x4 | `part_effect_state_reserved_40_43` | verified |

### 计数与 golden

- Racer fields 417→**421**，covered 2152→**2196**/2772（79.22%），unknown
  620→**576**，gaps 28→**27**（0xA98..0xAC4 消失；剩余最大 gap 0x774..0x7F8 132 B）。
- 全 layout fields 556→**560**、covered 2860→**2904**、unknown 648→**604**、
  gaps 35→**34**；实例级 unknown 5100→**4748** B（8×576+12+8×8+8×8）。
- 两份 golden 各 8 racer ×4 新键（全部为 0：u8x32 一个 32 元素数组 + 3 个 4 元素
  数组），逐字段 bitwise 对齐 pairfinal/gstatecheck2；删新键后与 base `cf9bb804` 相同。
- 回归 `tools/memory_recon/test_racer_round671_fields.py`（3 tests），并把 round664..670
  7 个测试文件的累计计数改为 421/2196/576/27 与 560/2904/604/34、`0xA98..0xAC4`
  从 `assertIn` 改 `assertNotIn`。quant
  `build/recon/round671/s1_gap671_quant.json`；证据 `s1_gap671_evidence.json`。

## Round672：Racer AI profile snapshot 0x774..0x7F8（12 字段 / 132 B）

全部 `inferred`。读 5 个 full dump（pairfinal/gstatecheck/gstatecheck2/inputlive/
inputlive2）×8 racer=40 与两份 numbers-only golden 的逐字段 bitwise 值；反编译语料
`re/decompiled/all/*.c`、全 exe 反汇编 `build/recon/round655_nfs4.disasm.txt`；
脚本/证据在 `build/recon/round672/`。

### 证据：按 grid_slot 拷贝的 AI profile 快照

- `sub_5241C0` 把 5 个 128-byte 记录（基址 0x87E3BC，索引 `racer+0x1E8` = grid_slot）
  拷入 racer：
  - `0x780` f32x3 ← `0x87E3BC`（disasm 0x52426e lea / 0x524274 movsd x3），
    `sub_417100:18-20` 拷到 racer position(0x8)，`sub_417DC0:40-93` 以 0.25 步长跟随。
  - `0x78C` f32x9 ← `0x87E3E0`（0x524291，rep movsd 9），`sub_417100:21` 拷到 racer
    basis 0x34..0x57 并 `sub_5073F0(0.08, racer+0x34)`。
  - `0x7B0` f32x3 ← `0x87E3C8`（0x5242ae），`sub_417100:23-25` 拷到 racer velocity(0x14)；
    `sub_4F68B0:38-40` 做 `anchor + velocity * ((dword_853B34-0x778)*dbl_59A56D)` 外推。
  - `0x7BC` f32x3 ← `0x87E3D4`（0x52430c），`sub_4F7040:17-23` 作为目标角速度向
    angular_velocity(0x58) 以 0.06 平滑。
  - `0x7D0` f32x9 ← `0x87E40C`（0x5242d1，rep movsd 9）；opaque 36-byte 块，
    全 exe 操作数扫描无直接 reader（writer-only）。
  - `0x7F4` f32 ← `flt_87E430[32*grid_slot]`（0x52422a），AI profile 速度；
    `0x778` u32 ← `dword_87E438[32*grid_slot]`（0x5241ed），`0x7CC = dword_853B34-0x778`；
    `0x77C` u16 ← `dword_87E404[...]` 低 16 位（0x5243cc，writer-only）；
    `0x77E` u16 ← `word_87E408[64*grid_slot]`（0x52434c）。
- `0x77E` 位用途：bit 0x02 = 反向标志（racer+0x5A9 bit2，`sub_416FE0:6`/`sub_417100:30`）；
  bit 0x10 = brake_input 0x451=0xFF；bit 0x20/0x40 = front_slip 0x510 / rear_slip 0x514=10.0；
  bits 7..11 = current_gear 0x453（`sub_417BC0:19-29`、`sub_417DC0:24-39`）。
  高字节 0x77F：bit 0x08 = 立即 re-seat 门（`sub_417A10:13`/`sub_417BC0:49`/`sub_4F68B0:35`），
  bit 0x20 = 有效 profile 已应用（`sub_5241C0:56` 置位 / :60 清零）。
- `0x7C8` 是上次已应用的 profile tick（`sub_417A10:11-15`、`sub_417BC0:47-52` 与 0x778 比较），
  `0x7CC` 是 `dword_853B34 - 0x778` 的 age（`sub_416B30:80`/`sub_416E00:34` 判 ≤256，
  `sub_4176E0` 判 32/256）。
- `0x774` ptr32 ← `sub_4013B0:34-35` 的 `&unk_5CB428 + 20*j`（`dword_661C48[j]`），
  20B AI/radio action record 由 `sub_407B10:14-24` 写入，`sub_404CC0:127/253` 等读 `**ptr` 状态。
- 40/40 dumped racer 的 0x774..0x7F8 全 0（该快照在未初始化/未应用时为零）。

### 新字段

| offset | type | name | confidence |
|---:|---|---|---|
| 0x774 | ptr32 | `ai_radio_record_ptr` | inferred |
| 0x778 | u32 | `ai_profile_deadline_tick` | inferred |
| 0x77C | u16 | `ai_profile_progress_node` | inferred |
| 0x77E | u16 | `ai_profile_flags` | inferred |
| 0x780 | f32x3 | `ai_profile_position` | inferred |
| 0x78C | f32x9 | `ai_profile_orientation` | inferred |
| 0x7B0 | f32x3 | `ai_profile_velocity` | inferred |
| 0x7BC | f32x3 | `ai_profile_angular_velocity` | inferred |
| 0x7C8 | u32 | `ai_profile_applied_tick` | inferred |
| 0x7CC | i32 | `ai_profile_age_ticks` | inferred |
| 0x7D0 | f32x9 | `ai_profile_aux_block` | inferred |
| 0x7F4 | f32 | `ai_profile_speed_target` | inferred |

### 计数与 golden

- Racer fields 421→**433**，covered 2196→**2328**/2772（83.98%），unknown
  576→**444**，gaps 27→**26**（0x774..0x7F8 消失；剩余最大 gap 0x23C..0x2A4 104 B）。
- 全 layout fields 560→**572**、covered 2904→**3036**、unknown 604→**472**、
  gaps 34→**33**；实例级 unknown 4748→**3692** B（8×444+12+8×8+8×8）。
- 两份 golden 各 8 racer ×12 新键（全部为 0），逐字段 bitwise 对齐
  pairfinal/gstatecheck2；删新键后与 base `b74df964` 相同。
- 回归 `tools/memory_recon/test_racer_round672_fields.py`（3 tests），并把 round664..671
  8 个测试文件的累计计数改为 433/2328/444/26 与 572/3036/472/33、round671 的
  `0x774..0x7F8` 从 `assertIn` 改 `assertNotIn`。quant
  `build/recon/round672/s1_gap672_quant.json`；证据 `s1_gap672_evidence.json`。

## Round673：Racer lap/acceleration record 0x23C..0x2A4（20 字段 / 104 B）

全部 `inferred`。读 5 个 full dump（pairfinal/gstatecheck/gstatecheck2/inputlive/
inputlive2）×8 racer=40 与两份 numbers-only golden 的逐字段 bitwise 值；反编译语料
`re/decompiled/all/*.c`、全 exe 反汇编 `build/recon/round655_nfs4.disasm.txt`；
脚本/证据在 `build/recon/round673/`。

### 证据链

- **lap_times[0..7] = 0x238..0x258**（已命名 entry0=lap_times@0x238；本轮新增 entry1..7）：
  `sub_52B400:18,20,97` 以 `lap_index (racer+0x22C) < 8` 为界写
  `*(u32*)(racer+0x238+4*lap_index) = dword_853B5C - *(racer+0x230)`；`sub_52B7C0:30-48`
  按 `dword_7C4CEC` 圈数遍历同一数组。0x258 是紧接其后的起点 tick，故数组恰为 8×u32。
- **加速计时 0x258..0x278（9×u32）**：`sub_52B360:4-13` 复位
  `result[150]=dword_853B5C` 并清 151..158 与 168（0x25C..0x278、0x2A0）；`sub_52B100:19`
  在 `|local_velocity_forward(0x43C)| < flt_59F058 (0.5f)` 时把 `dword_853B5C` 写回 +0x258
  (`:44-47`)。
  - 4 个速度阈值计时：`:21-28` 分别比较 +0x43C 的 float 位型是否 ≥ `0x41D651EC`
    (26.7900009f)、`0x41DDE76D` (27.7380009f)、`0x42328F5C` (44.6399994f)、
    `0x4231851F` (44.3800011f)，为 0 时写 `dword_853B5C - *(racer+0x258)`。
  - 距离累计 0x2A0：`:31-32` / disasm `0x52B23F..0x52B256` 调
    `sub_546F20(1, racer+0x434, 0.03125f, tmp)`（`push 0x3d000000` 缩放三个局部速度 float），
    再 `sub_547600(tmp)=sqrt(x²+y²+z²)` 后加到 `*(float*)(racer+0x2A0)`。
  - 4 个距离阈值计时：`:29-42` 分别在 0x2A0 ≥ 402.29999f (`0x43C92666`)、400.0f
    (`0x43C80000`)、1609.3f (`0x44C9299A`)、1000.0f (`0x447A0000`) 时写
    `dword_853B5C - *(racer+0x258)`。
- **每圈速度记录 0x27C..0x29C 与最大值 0x29C**：`sub_52B400:18,24-25,64-70` 在
  `lap_index<8` 时把 `local_velocity_forward(0x43C)` 与 slot 比较（AI flags&8 时先按
  grid_slot 的 `handling_spec+0x180` 目标值 clamp），取较大值写回；`:74-87` 再把最大值
  写 0x29C。`sub_52B7C0:52-62` 收尾：对 lap_time 非零但 slot 为 0 的圈，用
  `(dword_65A9D0*6.0*64.0)/lap_ticks`（pairfinal 读到 dbl_59F068=6.0、dbl_59F070=64.0）
  填平均速度，并把 0x29C 置为所有 slot 的最大值。0x238..0x2A4 的 0x27C..0x29C 恰为 8 个 f32。
- **观测**：pairfinal 0x27C[0] 与 0x29C 为 [.27606738, 5.7306185, 4.7774177,
  4.955986, 5.484194, 4.162916, 4.391443, 3.64494]（racer1..7 恰等于同 dump 的
  local_velocity_forward；racer0 不同）。0x258 racer0 在五份 dump 依次为
  558/464/466/668/672（pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2），
  其余 35 个 racer 为 0；gstatecheck2 其余新槽全 0；40/40 racer 的 lap_times[1..7]、
  速度与距离计时（0x25C..0x278）和 0x2A0 均 0。
- **命名边界**：这些槽是游戏内以 tick 计时的 0-速/0-距 性能记录（数值阈值见上，不宣称
  对应某个 mph/kmh 单位或某 UI 文案）；`trip_distance` 为按 1/32 系数积分的局部速度
  路径长度（0x43C 同时是已命名 local_velocity_forward）。所有字段标 `inferred`。

### 新字段

| offset | type | name | confidence |
|---:|---|---|---|
| 0x23C..0x254 | u32×7 | `lap_times_1` .. `lap_times_7` | inferred |
| 0x258 | u32 | `accel_timer_start_tick` | inferred |
| 0x25C | u32 | `accel_time_speed_26_79_ticks` | inferred |
| 0x260 | u32 | `accel_time_speed_27_74_ticks` | inferred |
| 0x264 | u32 | `accel_time_speed_44_64_ticks` | inferred |
| 0x268 | u32 | `accel_time_speed_44_38_ticks` | inferred |
| 0x26C | u32 | `accel_time_distance_402_3_ticks` | inferred |
| 0x270 | u32 | `accel_time_distance_400_ticks` | inferred |
| 0x274 | u32 | `accel_time_distance_1609_3_ticks` | inferred |
| 0x278 | u32 | `accel_time_distance_1000_ticks` | inferred |
| 0x27C | f32x4 | `lap_speed_record_0_3` | inferred |
| 0x28C | f32x4 | `lap_speed_record_4_7` | inferred |
| 0x29C | f32 | `best_lap_speed_record` | inferred |
| 0x2A0 | f32 | `trip_distance` | inferred |

### 计数与 golden

- Racer fields 433→**453**，covered 2328→**2432**/2772（87.73%），unknown 444→**340**，
  gaps 26→**25**（0x23C..0x2A4 消失；剩余最大 gap 0x67C..0x6B0 52 B）。
- 全 layout fields 572→**592**、covered 3036→**3140**、unknown 472→**368**、
  gaps 33→**32**；实例级 unknown 3692→**2860** B（8×340+12+8×8+8×8）。
- 两份 golden 各 8 racer ×20 新键（真实 dump 值；0x258 racer0 五份 dump 为
  558/464/466/668/672；pairfinal 的 8 个 lap-speed 记录见上），逐字段 bitwise 对齐
  pairfinal/gstatecheck2；F32x4 是本轮唯一新用到的既有 type，未改 Rust enum。
- 回归 `tools/memory_recon/test_racer_round673_fields.py`（3 tests），并把 round664..672
  9 个旧测试文件的累计计数改为 453/2432/340/25 与 592/3140/368/32；round664/665 的
  `gaps[16..18]` 索引改为 15..17；round672 的 0x23C..0x2A4 从 `assertIn` 改
  `assertNotIn`、max gap 104→52。quant `build/recon/round673/s1_gap673_quant.json`；
  证据 `s1_gap673_evidence.json`。

## Round674：Racer AI driving/engagement state 0x67C..0x6B0 + glow zero slots（16 字段 / 64 B）

读 5 个 full dump（pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2）×8 racer=40
与两份 numbers-only golden；反编译语料 `re/decompiled/all/*.c`、全 exe 反汇编
`build/recon/round655_nfs4.disasm.txt`；脚本/证据在 `build/recon/round674/`。

### 证据链

- **0x688 `ai_driving_state`**（u32，inferred）：AI `driving_update_function` sub_4123A0
  （0x588==0x4123A0，pairfinal 7 个 AI racer）的 0..7 状态机；`sub_4123A0:28` switch，
  default 分支写 0x6B0 `speed_extrapolation_factor`；1↔2/3/4/5/6 转移；同一字也被
  `sub_40C5F0` switch/写（:29,:46,:65,:71,:89,:102,:120）并被 sub_40BDF0 / sub_417AE0 /
  sub_417B50 置位。40/40 racer = 1。
- **0x68C `ai_driving_state_return`**（u32）：state-2 detour 的返回状态；`sub_4123A0:78-79`,
  `:186-187` 存 0x688 后置 2，`:52-53` 完成时 `0x6A0 = dword_853B5C + 640 + ((320*v12)>>16)`
  并恢复 0x688。40/40 zero。
- **0x684 `ai_alt_driving_state`**（u32）：备用驱动函数 sub_419300（flags 0x1F8 bit 0x10，
  disasm 0x445283 写 0x588=0x419300）的 0..4 状态机；`sub_419300:9` switch、
  `sub_419530:15` 复位 0、`sub_418D60:10` 统计 ==4、`sub_418E70:16` 用其计数做间距判定。
  40/40 zero。
- **0x67C `ai_reposition_target_racer_ptr`**（ptr32）：`sub_4189F0:19,27,33` 选候选 racer
  写入；`sub_418310:6-61` 读目标 racer 的 road_node(+0xF8)/flag(+0x5A9) 并据其把本 racer
  road_node 迁到附近空闲节点；`sub_4188E0:22` 统计引用；`sub_40CB50:9-13` 用 sub_40CA40
  重选（半径 sub_40C9E0），`sub_40CBD0:5` 清零。40/40 zero。
- **0x680 `ai_pending_command_queue_head`**（ptr32）：单链表头，节点 [0]=cmd(1/2)、
  [1]=racer ptr、[2]=next，从 freelist dword_5CCA10 分配；`sub_40A040` append（disasm
  0x40a059/0x40a087），`sub_40A0C0` pop（0x40a0d2/0x40a106）；生产者 `sub_40B510:16-35`
  （leader 指向本 racer 的其它 racer），消费者 `sub_402D90:7-40`。40/40 zero。
- **0x690 `ai_chase_timer`**（u32）：`sub_40A680:21` 在 tick 1153..1215 且末 3 节点时置
  50000，`:27-28` flags504&8 时递减，`:52` 调 sub_40A560；`sub_40A560:23-32` 按
  dword_5CC598[24*grid_slot] 装载/清零；读者 `sub_40D910:163-171`（>0 时 target speed ×
  flt_591588）、`sub_411F30:11-27`（>0 时置 0x5A9 flag 0x40）、`sub_411470:24`。
  40/40 zero。
- **0x694 `ai_chase_counter`**（u32）：`sub_40A560:27` 在 leader==a2 且 target 非
  flags504&0x20 时自增；换 leader（:22-25）、过期（:21）或超过
  dword_5CC594[24*grid_slot]（:29-32）时清零并装载 0x690。40/40 zero。
- **0x698 `ai_pack_proximity_level`**（u32，0..4）：`sub_410F90:61-73` 写
  clamp(4-(最近 racer 节点差 dword_5CCB90-15)/10,0,4)；`sub_410CD0:31` 以非零且 tick
  >0x6A0 为战斗判定输入，`sub_4123A0:171` 非零时调 sub_411890，`sub_4CF560:51` 传
  sub_42F100。40/40 zero。
- **0x69C `ai_awareness_flags`**（u32 低字节位）：bit0 由 `sub_412240:7-16`（dword_661C48
  近车）、bit1 由 `sub_4062D0:21-35`（dword_661AC8 候选）、bit2 由 `sub_405F30:20-31`
  （前向锥 sub_5470C0>dbl_591167，60.0f 内）置/清；读 `sub_412210:3-4`（bit0|1 强制
  state 1）、`sub_403E80:60`、`sub_4DC610:44`、`sub_511790:71`（bit2→sub_5131B0）。
  40/40 zero。
- **0x6A0 `ai_engagement_deadline_tick`**（u32）：`sub_4123A0:52-53`（disasm 0x41275b）
  写 `now + 640 + ((320*v12)>>16)`；`sub_410CD0:31` 要求 `dword_853B5C >` 此值。
  40/40 zero。
- **0x6A4..0x6B0 reserved**（3×u8x4，verified）：全 exe '+0xNNN]' 操作数扫描无 0x6A4..0x6AF
  引用（唯 0x6a4 原样命中为 0x4c109d 的立即数，非 racer 偏移）；40/40 zero。
- **glow zero slots**（u32，inferred）：`sub_44E620:106` 写 0x668=0、`:107` 写 0x674=0
  （disasm 0x44e872、0x44e87f），`sub_44E380:35` 写 0x76C=0（disasm 0x44e45c）；全 exe
  操作数扫描只此 writer、无 reader；40/40 zero。

### 新字段

| offset | type | name | confidence |
|---:|---|---|---|
| 0x668 | u32 | `glow_b_zero_word_0` | inferred |
| 0x674 | u32 | `glow_b_zero_word_1` | inferred |
| 0x67C | ptr32 | `ai_reposition_target_racer_ptr` | inferred |
| 0x680 | ptr32 | `ai_pending_command_queue_head` | inferred |
| 0x684 | u32 | `ai_alt_driving_state` | inferred |
| 0x688 | u32 | `ai_driving_state` | inferred |
| 0x68C | u32 | `ai_driving_state_return` | inferred |
| 0x690 | u32 | `ai_chase_timer` | inferred |
| 0x694 | u32 | `ai_chase_counter` | inferred |
| 0x698 | u32 | `ai_pack_proximity_level` | inferred |
| 0x69C | u32 | `ai_awareness_flags` | inferred |
| 0x6A0 | u32 | `ai_engagement_deadline_tick` | inferred |
| 0x6A4 | u8x4 | `ai_state_reserved_tail_0_3` | verified |
| 0x6A8 | u8x4 | `ai_state_reserved_tail_4_7` | verified |
| 0x6AC | u8x4 | `ai_state_reserved_tail_8_11` | verified |
| 0x76C | u32 | `glow_a_zero_word_0` | inferred |

### 计数与 golden

- Racer fields 453→**469**，covered 2432→**2496**/2772（90.04%），unknown 340→**276**，
  gaps 25→**21**（0x67C..0x6B0、0x668、0x674、0x76C 消失；余最大 gap 0x6B4..0x6E4 48 B）。
- 全 layout fields 592→**608**、covered 3140→**3204**、unknown 368→**304**、gaps 32→**28**；
  实例级 unknown 2860→**2348** B（8×276+12+8×8+8×8）。
- 两份 golden 各 8 racer ×16 新键（真实 dump 值：全部 0 除 0x688=1），逐字段 bitwise 对齐
  pairfinal/gstatecheck2；u8x4 为既有 type，未改 Rust enum。
- 回归 `tools/memory_recon/test_racer_round674_fields.py`（3 tests），并把 round664..673
  10 个旧测试文件的累计计数改为 469/2496/276/21 与 608/3204/304/28。
  quant `build/recon/round674/s1_gap674_quant.json`。

## Round674b（s1-localacc）：Racer 0x428..0x434 handling-frame local acceleration（3 字段 / 12 B）

来源：Round674 s1-capture674 的 active-race 快照（12 个时点 × 8 racer = 96 个 (snapshot,racer)
样本，`build/recon/round674/s1_capture/`）、既有 Hex-Rays 反编译
`re/decompiled/all/0040E0A0_sub_40E0A0.c` / `00501860_sub_501860.c`；候选
`build/recon/round674/local_acceleration_proposed.json` + `s1_capture674_REPORT.md` §3.1。
本轮只落 YAML/golden/回归测试/计数，无新采集、无 cargo、未改 nfs4-align、未写 `E:\NFS4`。

### 证据链

- `sub_40E0A0:22-29`：把 `a1+1064..1072`（0x428/0x42C/0x430）当作 3-vector，按
  basis 列 `right@0x34` / `up@0x40` / `forward@0x4C` 旋转，写入 `a1+720`（0x2D0
  `acceleration`）；`:30-43` 加力项（a1+164/176/188 起的三列），`:55-58` 以
  `dword_5CCA40`（dt）把加速度积分进 `a1+0x14` velocity。
- `sub_501860:102-104` 清零 1064/1068/1072；`:255-256` 由轮/纵向力项写回 1072
  （forward）与 1064（right），1068（up）是中间分量；`:261-269` 用 0x148 handling basis
  把三元组旋转到 0x2D0（+720），`:273-275` 积分速度。与 round354 的
  `local_velocity_*`（0x434..0x43C）同构，只是量纲为加速度。
- 数值：12 时点 × 8 racer = 96 个 (时点,racer) 中 **32 个非零**；tick 544 8 个 racer
  全非零，例如 racer1 local=(-0.240448, 0, 7.351056)，R*local=(6.295733, -0.850234,
  -3.705559)，同 racer 的 world acceleration@0x2D0=(6.258475, -0.850234, -3.768142)；
  32 个非零单元上 `max |world@0x2D0 − R*local| = 0.763768`（差值=力项）。
- pairfinal：racer1..7 forward 7.33..9.68（racer0 只有 f32 位级近零噪声，up 全 0）；
  gstatecheck2：24 个值全 0。

### 新字段

| offset | type | name | confidence |
|---:|---|---|---|
| 0x428 | f32 | `local_acceleration_right` | inferred |
| 0x42C | f32 | `local_acceleration_up` | inferred |
| 0x430 | f32 | `local_acceleration_forward` | inferred |

### 计数与 golden

- Racer fields 469→**472**，covered 2496→**2508**/2772（90.48%），unknown 276→**264**，
  gaps 21→**20**（0x428..0x434 消失；余最大 gap 0x6B4..0x6E4 48 B）。
- 全 layout fields 608→**611**、covered 3204→**3216**、unknown 304→**292**、gaps 28→**27**；
  实例级 unknown 2348→**2252** B（8×264+12+8×8+8×8）。
- 两份 golden 各 8 racer ×3 新键（真实 dump 值，bitwise 对齐 pairfinal/gstatecheck2:
  pairfinal 非零、gstatecheck2 全 0）；f32 为既有 type，未改 Rust enum。
- 回归 `tools/memory_recon/test_racer_round674_localacc_fields.py`（3 tests），并把
  round664..674 11 个旧测试文件的累计计数改为 472/2508/264/20 与 611/3216/292/27；
  round664/665 的 `gaps[15..17]` 索引改为 14..16（0x428..0x434 从 gaps 删除后前移）。
  quant `build/recon/round674/s1_localacc_quant.json`。

## Round675：Racer 三个 gap 的静态闭合（14 fields / 27 B）

只读 5 个 full dump（pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2）× 8 racer = 40、
两份 numbers-only golden、既有 Hex-Rays 语料 `re/decompiled/all/*.c` 与全 exe 反汇编
`build/recon/round655_nfs4.disasm.txt`。**没有新采集、没有写 `E:\NFS4`、没有改
`nfs4-align`、没有跑 cargo**。与 s1-mine674 的范围（0xF0..0xF8、0x1A4..0x1D4、
0x5D0..0x5F4、0x6B4..0x6E4）不重叠。

### 0x89..0x8C — 3 个对齐 padding（verified）

位于 u8 `orientation_renorm_timer`(0x88) 与 4 字节对齐 f32 `orientation_accumulator`(0x8C)
之间的 3 个填充字节。全 exe 反汇编无 `+0x89]`/`+0x8B]` 操作数；101 个 `+0x8a]` 命中全部是
`[ebp+0x8a]` 栈槽（非 racer 访问）；40/40 为 0。命名
`orientation_renorm_align_pad_0/1/2`（u8，`PADDING (static proof, round675)` 证据前缀，
沿用 Round665 FogRegion / Round670 的规则）。

### 0x454..0x460 — 换挡/输入/进度（8 fields）

| offset | type | name | confidence |
|---:|---|---|---|
| 0x454 | u8 | `downshift_flag` | inferred |
| 0x455 | u8 | `input_bit4_flag` | inferred |
| 0x456 | u8 | `input_bit5_flag` | inferred |
| 0x457 | u8 | `gear_shift_align_pad` | verified |
| 0x458 | u16 | `gear_shift_delay_timer` | inferred |
| 0x45A | u8 | `input_action6_flag` | inferred |
| 0x45B | u8 | `input_action1_flag` | inferred |
| 0x45C | i32 | `shift_progress` | inferred |

- **0x454**：`sub_4FE130:85,115,130` 在 current_gear 降到 current-1/current-2 时置 1、
  `:144` 在上挡（current+1）时置 0；`sub_4FEB60:236` 置
  `current_gear > requested_gear && requested_gear > 1`（降挡）为 1；`sub_40E340:22` 清零。
- **0x455/0x456**：`sub_460A90:16-17` 直接写 `(byte_81A897 & 0x10)!=0` /
  `(byte_81A897 & 0x20)!=0`（disasm 0x460b48/0x460b63）。0x455 还门控换挡进度：`sub_4FFA20:488-489`
  / `sub_500F20:115-117` 在该字节为 0 时清 0x45C；`sub_4FFA20:69,512` 在超转/自动换挡时置 1，
  `sub_4FEB60:54` 复位置 1，`sub_40E340:23` 清零；多个 handling 函数分支读取。0x456 另由
  `sub_40AD80:23,27`（每 racer 调度事件状态 1/2）与 `sub_5241C0:53`（AI profile word bit0）
  写入，被 `sub_428C40:80` 读取、`sub_524CB0:39` 拷入快照字节。
- **0x457**：padding（u16 0x458 的对齐间隙），无 `+0x457]` 操作数，40/40 为 0。
- **0x458**：每次换挡从 handling spec `[handling_spec_ptr+20]` 装载（`sub_4FE130:89,119,134,147`、
  `sub_4FEB60:219,229,239`）；`sub_4FEB60:180` 在为正时自减；非零时阻断换挡
  （`sub_4FFA20:194,294,656` 等）。
- **0x45A/0x45B**：`sub_460A90:18-19` 写 `(byte_81A897 & 0xF)==6` / `==1`；前者被
  `sub_40B920:11` 读取（进入 dword_87F364/dword_87F3B0 计时分支），后者被
  `sub_40B800:16`（`dword_7C4BEC==0`）读取。
- **0x45C**：0..384 的换挡进度。0x455==0 时清 0（`sub_4FFA20:488-489`、`sub_500F20:115-117`）；
  `sub_4FFA20:512-539` / `sub_500F20:122-144` 按 spec+224 取 1/2/其他时每 tick 增 1/3/4，
  上限 384；`sub_500EB0:9-13` 用 `sub_500E60(progress/384)*flt_59BCE8` 生成曲线因子，
  `sub_5008C0:150-157` 将其乘入轮胎力。

### 0x5B8..0x5C4 — 两个 AI 0/1/2 门控状态 + reserved（3 fields）

| offset | type | name | confidence |
|---:|---|---|---|
| 0x5B8 | u32 | `ai_update_timeslice_state` | inferred |
| 0x5BC | u32 | `ai_reposition_target_state` | inferred |
| 0x5C0 | u32 | `ai_slot_state_reserved_word` | verified |

- **0x5B8**：`sub_401300:6` 读该 0/1/2 状态；0/1→1（:15,:19），
  `racer_state_flags`(0x5A8) bit0 置位→2 并返回 false（:23），state2 且 bit0 清→1（:15）；
  state1 且 bit0 清时调用 `sub_5191E0(8, racer_index)`（:26；disasm 0x40130d/401326/40133f/
  401350-401364），其返回 `(racer_index + tick/2)%4 != 0`，所以本函数仅在
  `(racer_index+tick/2)%4==0` 的 racer 轮转时隙返回 true。`sub_419530:10` 复位 0；
  `sub_41BC40:7` 在 AI 更新前调用，调用点 0x404cd1/0x4123b0/0x41930d。
  40/40：racer0=0，racers1..7=1。
- **0x5BC**：`sub_41BC40:11` 读该 0/1/2 状态；state1 调 `sub_40CCC0`（flags504 0x10/0x20），
  成功时 `sub_40CC60`（置 racer_state_flags bit2，调用 sub_4189F0/4038A0）后写 2（:20）；
  state2 调 `sub_40CB50`（经 sub_40C9E0/sub_40CA40 判 0x67C target racer），耗尽时
  `sub_40CBD0` 后写 1（:29）；state0 写 2，flags&2 时调 `sub_4F4590(dword_7C4CF0,0)`、
  sub_40CBD0 后写 1（:36-41）。40/40：racer0=0，racers1..7=2。
- **0x5C0**：reserved u32。全 exe 无 racer 访问；3 个 raw `+0x5C0]` 命中中
  0x437b65/0x50c29b 是 `0x5E05B4 + 1512*idx` 的另一对象表，0x539373 是别的对象的
  edx+0x5C0（16-byte 记录数，配 +0x5C4 指针）；40/40 为 0。

### 计数与 golden

- Racer fields 472→**486**，covered 2508→**2535**/2772（91.45%），unknown 264→**237**，
  gaps 20→**17**（0x89..0x8C、0x454..0x460、0x5B8..0x5C4 消失；余最大 gap 0x6B4..0x6E4 48 B）。
- 全 layout fields 611→**625**、covered 3216→**3243**、unknown 292→**265**、gaps 27→**24**；
  实例级 unknown 2252→**2036** B（8×237 + CameraPose 12 + 2×8×8）。
- 两份 golden 各 +14 key×8 racer，逐字段与 raw dump bitwise 一致：只有 0x5B8=1、0x5BC=2
  在 racers1..7 非零（racer0=0），其余新键 40/40 全 0。
- 回归 `tools/memory_recon/test_racer_round675_fields.py`（3 tests）；round664..674 的
  12 个旧测试文件的累计计数改为 486/2535/237/17 与 625/3243/265/24，并把 round664/665 的
  gap 索引断言从 14..16 前移到 12..14（0x89..0x8C、0x454..0x460 从 gaps 删除）。

## Round675b（s1-mine674）：Racer 0xF0/0xF4、0x1A4..0x1D4、0x5D0..0x5F4、0x6B4..0x6E4 的 16 字段

来源：Round674 `build/recon/round674/s1_capture/` 的 12 个 active-race 快照
（ticks 511,544,576,640,704,832,1152,1280,1408,1536,1664,1792；8 racer；`torn=false`），
既有 Hex-Rays `re/decompiled/all/*.c`、全 exe 反汇编 `build/recon/round655_nfs4.disasm.txt`。
本轮没有新采集、没有启动游戏、没有 cargo、没有改 `nfs4-align`、没有写 `E:\NFS4`。

### 新字段（16 fields / 78 B）

| offset | type | name | confidence | 一句话证据 |
|---:|---|---|---|---|
| 0x0F0 | u32 | `last_progress_road_node` | inferred | sub_44DEF0:12-14 `a1[60]=a1[62]`（0xF0←0xF8），旧值用于过阈值/方向判定；快照 95/96 非零 |
| 0x0F4 | u32 | `race_progress` | inferred | sub_44E0D0:12-18 由 road_node+圈数（0x1FC）算进度（反向用 dword_65A9D0−node；0x200>0 时 0），sub_40B240 用其排名；快照 53/96 非零且 53/53 等于 0xF0 |
| 0x1A4 | u16 | `vehicle_reset_flag` | inferred | sub_448680:21 置 1；sub_419780:21 清 0；sub_40FB90:10 等 ~30 处读作物理/驾驶门 |
| 0x1A8 | ptr32 | `collision_other_racer_ptr` | inferred | sub_45B4C0:170 存另一 Racer；sub_40A9A0:11-24 当 Racer 解引用；sub_44DDD0:25 每 tick 清 |
| 0x1AC | f32 | `collision_strength` | inferred | sub_45D8C0:92,108 / sub_45B4C0:167 / sub_430450:306 写；sub_44C430:167-168 传给 sub_4C0440 |
| 0x1B0 | f32x3 | `collision_impulse_vec3` | inferred | sub_45B4C0:177-180 相对速度×冲量因子；sub_45D8C0:94,110 默认 flt_5C3A30.. 三元组；快照 14/96 非零 |
| 0x1BC | f32x3 | `collision_point` | inferred | sub_45D8C0:80-83/116-119 墙碰撞点（y=车 y）；sub_45B4C0:174-176；sub_44C430:210-212 效果坐标；快照 15/96 非零 |
| 0x1C8 | u32 | `collision_event_code` | inferred | sub_45D8C0 / sub_45B4C0 / sub_430450 / sub_4F3E40 写 0x60009/0x50005/0x6000a/0x6000b/0x30001；sub_449B30:33-34 拆高位/低字节 |
| 0x5D0 | u32 | `glow_b_mode_change_tick` | inferred | sub_41BB30:6-7 `tick+64` 并推进 0x5F4 mode；sub_41BBC0:6-18 到点后再推进；全 0 样本 |
| 0x5D4 | u32 | `glow_b_mode_reserved_0_3` | verified | 全 exe 无 +0x5D4 操作数（唯一 0x5d4 是 0x59963b 无关负位移），96/96 + 40/40 零 |
| 0x5D8 | u32 | `gear_ratio_hold_timer` | inferred | sub_40D2E0:33-73 选最近档比；换档时写 `*(spec+20)` 到 0x5D8，>0 时按 dt 减；快照 5/96 小值 {3,4,6,7} |
| 0x5E4 | u32 | `ai_special_state_activation_count` | inferred | sub_40D1E0:9-11 / sub_40D260:10-13：sub_40CF60(a1,2,160) 后 0x834==1 时 ++；全 0 样本 |
| 0x5E8 | u32 | `tire_slip_deadline_tick` | inferred | sub_40A9A0:24-50 用 wheel_slip_coupled + 0x1AC 算 deadline；sub_40FB90:33,44 以 tick>=0x5E8 选分支；快照 14/96=838 |
| 0x5EC | u32 | `ai_nearby_racer_road_node` | inferred | sub_412150:8-17 从 dword_5CCE2C[0..2] 慢车候选取其 0xF8；sub_41B7E0:18 用其索引 84B road-node 表；全 0 样本 |
| 0x6B4 | u32 | `progress_watch_tick` | inferred | sub_4122A0:16-17,25 / sub_4175F0:23-24 / sub_4123A0:86,105,121 / sub_4176E0:146 写 tick；sub_4175F0:26 `+8<now` 返回 1；快照 53/96，tick−2..14 |
| 0x6B8 | u32 | `progress_watch_node` | inferred | sub_4122A0:9-17 0xF4>0x6B8 时更新；sub_4175F0:10-24 |0x6B8−0xF4|<2 时重置；快照 53/96，0x6B8==0xF4 33/53、==0xF4−1 20/53 |

### 关键数值（12 快照 × 8 racer = 96 cells）

- `0xF0`：95/96 非零；prestart = 1065,1068,1071,1074,1077,1080,1083,1086；tick576 racer7 = 0；
  tick640 racer7=2；tick832 racers1..7 = 1,2,4,9,13,16,18。pairfinal/gstatecheck2 均 1065..1086 step 3。
- `0xF4`：53/96 非零；tick511..576 全 0（0x200=1）；tick640 1 个、tick704 3 个、tick832 起
  racers1..7 全有；**53/53 个非零 0xF4 等于同格 0xF0**；pairfinal/gstatecheck2 全 0。
- `0x1B0..0x1B8`：14/96 非零（racers1,2 从 tick832 到 1792 恒定）；
  racer1=(773.84668,815.36804,8292.28906)，racer2=(-773.84674,-815.36804,-8292.28906)。
- `0x1BC..0x1C4`：15/96 非零；racers1,2 = (-1.397734,0.596681,4.660527)；
  racer6@1792 = (-100.14838,6.589226,-505.66235)。
- `0x5D8`：5/96 非零，值域 {3,4,6,7}；`0x5E8`：14/96 非零，全为 838 (=0x346)；
  `0x6B4`：53/96，tick−{2,4,6,8,10,12,14}；`0x6B8`：53/96，33/53==0xF4，20/53==0xF4−1。
- 5 份 full dump（pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2 ×8 racer）40/40：
  除 `0xF0`（39/40 非零；inputlive r6=0）、`0xF4`（3 个：inputlive r7=3；inputlive2 r6=1,r7=4）、
  `0x6B4`（inputlive r7=658；inputlive2 r6=668,r7=658）、`0x6B8`（inputlive r7=3；
  inputlive2 r6=1,r7=3）外，其余 12 个新字段全部为 0。两份 golden 的新值逐 bit 对齐 raw dump。

### 计数与 golden

- Racer：fields 486→**502**，covered 2535→**2613**/2772（94.26%），unknown 237→**159**，gaps 17→**18**。
  新 gap：`0x1A6..0x1A8`(2)、`0x1CC..0x1D4`(8)、`0x5DC..0x5E4`(8)、`0x5F0..0x5F4`(4)、`0x6BC..0x6E4`(40)；
  最大 gap 48→**40 B**。消失：`0xF0..0xF8`。
- 全 layout：fields 625→**641**、covered 3243→**3321**、unknown 265→**187**、gaps 24→**25**；
  实例级 unknown 2036→**1412 B**（8×159+12+8×8+8×8）。
- 两份 golden 每文件 +16 key × 8 racer（并保留 s1-gap675 的 14 个新 key）；golden 值来自 raw
  dump 同 offset（bitwise），不是 capture。
- 回归 `tools/memory_recon/test_racer_round675_mine_fields.py`；合并后 13 个累计计数测试
  （含 s1-gap675 的 `test_racer_round675_fields.py`）改为 502/2613/159/18 与 641/3321/187/25；
  4 个 `max gap 48` 断言改 40，2 个 `0x6B4..0x6E4 in gaps` 改 `0x6BC..0x6E4`。
  quant `build/recon/round675/s1_round675_quant.json`。
## Round676（s1-gap676）：Racer 前缀 / 天气 / 复位锁定 / 相机槽 / AI 控制器 12 字段

来源：既有 5 份 full dump（pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2 ×8=40）、
`re/decompiled/all/*.c`、`build/recon/round655_nfs4.disasm.txt`。没有新采集、没有启动游戏、
没有 cargo、没有改 `nfs4-align`、没有写 `E:\NFS4`。

### 新字段（12 fields / 36 B）

| offset | type | name | confidence | 一句话证据 |
|---:|---|---|---|---|
| 0x0 | u32 | `racer_index` | verified | sub_4F4A20:23 `*(u32*)a1=a2`（edx=槽 i）；sub_401300:26 把 `*(u32*)racer` 传 sub_5191E0；40/40=0..7 |
| 0x4 | u8 | `racer_active_flag` | inferred | sub_4F48D0:28 置 1；sub_40CBD0:13 / sub_431550:101 清 0；sub_45E2B0:12、sub_435BD0:65 等门控 |
| 0x5 | u8 | `flat_road_contact_flag` | inferred | sub_404CC0:180 / sub_40C5F0:83,109 / sub_4123A0:111 按 normal.z>0.99999 & 0x1A4==0 置 1；sub_502370 读 |
| 0x6 | u8 | `dynamics_enabled_flag` | inferred | sub_4448D0:73 置 1；sub_431550:100 清 0；sub_4F60A0:41 等物理门控 |
| 0xE0 | u32 | `weather_type` | inferred | sub_4F4310:12←sub_5425F0→sub_542610:87 dword_8B1BCC=dword_8B1BA8%3；dword_8B1BA8 是 [Weather] Type（sub_4C70A0:601,618-629 0..2）；sub_502600:10,17 / sub_44C430:169 消费 |
| 0x1A6 | u8 | `airborne_flag` | inferred | sub_4F64E0:274 清、:278 当 road_clearance 0xDC≥1058642330 & 0x1A4==0 置 1；sub_44DC60:24 读 |
| 0x1CC | u32 | `reset_lockout_timer` | inferred | 复位/respawn 写 64/256/dword_676128；sub_45E2B0:9-10 每 tick 递减；sub_449B30:35 / sub_44A510:71 / sub_4F5FD0:18 / sub_4F68B0:96 门控 |
| 0x1D0 | u32 | `reset_lockout_duration` | inferred | 与 0x1CC 成对写同值（五个 writer）；sub_50ED00:16,79 的 1−remaining/total fade |
| 0x1F0 | u32 | `camera_slot_index` | inferred | sub_43A990:67-68 写相机槽 v14；sub_444420:52 写 dword_661A70 序号 |
| 0x20C | i32 | `ai_heading_error_q10` | inferred | sub_4FD580:40-74 用 heading_q10 0x208 vs road_heading_q10 0xD4 选 ±10 node，wrap±512，7/8 平滑；:75-100 与 spec+604/608/612 比 |
| 0x210 | i32 | `ai_throttle_brake_command` | inferred | sub_4FD580:39,111-127 = throttle_request(0x44C)+256−brake_request(0x44D)，每调用最多±32；:164-173 限 0x468；40/40=256 |
| 0x5DC | u32 | `ai_reposition_retry_timer` | inferred | sub_40CBD0:12 写随机 1..N（sub_41D840）；sub_4185C0:8-11 到点递减并判 sub_41D850；sub_41BC40:16→sub_40CCC0 |

### 计数与 golden

- Racer fields 502→**514**，covered 2613→**2649**/2772（95.56%），unknown 159→**123**，gaps 18→**14**；
  全 layout fields 641→**653**、covered 3321→**3357**、unknown 187→**151**、gaps 25→**21**；
  实例级 unknown 1412→**1124** B（8×123 + CameraPose 12 + 8×8 + 8×8）。
- 剩余 Racer gap 14 个：`0x7..0x8(1)、0x28..0x34(12)、0x1A7..0x1A8(1)、0x1FC..0x208(12)、0x228..0x22C(4)、
  0x2B4..0x2BC(8)、0x2C0..0x2D0(16)、0x44F..0x450(1)、0x4F0..0x4F4(4)、0x4F8..0x500(8)、0x504..0x50C(8)、
  0x5E0..0x5E4(4)、0x5F0..0x5F4(4)、0x6BC..0x6E4(40)`；max gap 仍 40 B。
- 两份 golden 各 +12 key×8 racer：`racer_index=i`、`racer_active_flag=1`、`dynamics_enabled_flag=1`、
  `ai_throttle_brake_command=256` 之外的新键 40/40 全 0（`flat_road_contact_flag=0` 等）。
  值由 raw dump 同 offset 读取，非 capture。
- 回归 `tools/memory_recon/test_racer_round676_fields.py`（3 tests）；14 个旧测试文件的累计计数改为
  514/2649/123/14 与 653/3357/151/21，round664/665 的 gap 索引 12..14→8..10；两份 Round675 的
  still 列表删掉已闭合的 gap。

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

## Round677（s1-gap677）：Racer 0x28..0x34 / 0x6BC..0x6E4、CameraPose、RacerInfo、AgentBlock 22 字段

来源：既有 5 份 full dump（pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2 ×8=40）、
`re/decompiled/all/*.c`、`build/recon/round655_nfs4.disasm.txt`、exe 常量与指针表。没有新采集、
没有启动游戏、没有 cargo、没有改 `nfs4-align`、没有写 `E:\NFS4`。

### 新字段（22 fields / 80 B）

| layout | offset | type | name | confidence | 一句话证据 |
|---|---:|---|---|---|---|
| Racer | 0x28 | f32 | `surface_grip_factor` | inferred | sub_4F4A20:26 存 a10；sub_4448D0 传 0.87f；sub_431550:35-55 按 source+0x46 选 0.87/0.67/0.75/0.8；40/40 0.87 |
| Racer | 0x2C | f32 | `velocity_damping_factor` | inferred | sub_4F4A20:31 写 0.98f，sub_431550:76 ×0.8；sub_4F39C0:27-59 缩放 0x14 与 0x58；40/40 0.98 |
| Racer | 0x30 | i32 | `surface_type_index` | inferred | sub_4F4A20:25 存 a9；sub_431550:35-55 选 0/2/1/3；与 0x28 配对；40/40 0 |
| Racer | 0x6BC | u32 | `ai_driver_state` | inferred | sub_40BDF0:23-46 / sub_404CC0:59 switch / sub_4047A0:41-169 / sub_4031F0:4；状态 0..11 |
| Racer | 0x6C0 | u32 | `ai_driver_prev_state` | inferred | sub_4031F0:4-5；sub_404CC0:102 恢复、:334 置 1 |
| Racer | 0x6C4 | u8 | `ai_driver_flags_0x6c4` | inferred | bits 0x10/0x20/0x40/0x80；4047A0、404CC0、402400、40C310 |
| Racer | 0x6C5 | u8 | `ai_driver_flags_0x6c5` | inferred | bits 0x01/0x02/0x04/0x08；4013B0、403A30、404CC0、401B30、40B920 |
| Racer | 0x6C6 | u16 | `ai_driver_state_reserved_0x6c6` | verified | 无 '+0x6c6]'/'+0x6c7]' operand / immediate；40/40=0 |
| Racer | 0x6C8 | u32 | `ai_slot_index` | inferred | sub_4013B0:35 j；401B30:4 80*idx；403E80:78/81/91 dword_5CB568[idx] |
| Racer | 0x6CC | u32 | `ai_driver_state_reserved_0x6cc` | verified | 全 exe operand/immediate 0 命中；40/40=0 |
| Racer | 0x6D0 | i32 | `ai_action_index` | inferred | sub_401600 增 <8；sub_403430:136 随机 0..2；sub_4017D0:4 dword_5ABC0C[idx]；4015d0 dec 无 caller |
| Racer | 0x6D4 | u32 | `ai_action_cooldown_tick` | inferred | sub_402400:43/47/59（+192、-2）；sub_40C310:40/62（+24）；bit0x40 gate |
| Racer | 0x6D8 | u32 | `ai_driver_state_reserved_0x6d8` | verified | 全 exe operand/immediate 0 命中；40/40=0 |
| Racer | 0x6DC | u32 | `ai_radio_message_cooldown_tick` | inferred | sub_413E80:20-23：`now<deadline` 返回 0；否则 +120 并 sub_413550 发 39/40 事件 |
| Racer | 0x6E0 | u32 | `ai_state11_deadline_tick` | inferred | sub_4047A0:95-99 state6→11 写 now+384/0；sub_404CC0:321-328 state11 到点 sub_448FC0→state5 |
| CameraPose | 0x10 | u32 | `reserved_zero_u32_0x10` | verified | sub_43CBA0:77（disasm 0x43cdcc）写 0；camera 代码无 reader；5 dump live pose 全 0 |
| CameraPose | 0xDC | u32 | `reserved_zero_u32_0xdc` | verified | camera 段 0x43A000..0x442000 无 '+0xDC]' operand；构造不清该字（BSS 0）；live pose 全 0 |
| CameraPose | 0x160 | f32 | `kind10_tuning_0x160` | inferred | sub_43CBA0:241 仅 kind10 写 0.136f(0x3E0B4396)，:251/:266/:280 kind11-13 写 0；无 reader |
| RacerInfo | 0x24 | u32 | `driver_profile_flag_0x24` | inferred | 4C3570:23 模板 dword7；4C3A20:17/4C3B10:72 写 sub_4C61F0()&1；reader 4D1C80:185 |
| RacerInfo | 0x30 | u32 | `driver_profile_word_0x30` | inferred | 4C3570:51 / 4C3440:36 模板 dword10；4C37A0:97 dword_7C4B58；无 reader |
| AgentBlock | 0x24 | u32 | `join_count_mode3` | inferred | 401940:28 `++v13[a1+6]` a1=3；407BA0:19 `++v2[9]`；401530:15 读、402970:26 +100 |
| AgentBlock | 0x60 | u32 | `unused_reset_word_0x60` | verified | 407BA0:19（disasm 0x407bf4）唯一引用写 0，从不读；40/40=0 |
| — | — | — | **rename** AgentBlock 0x1C → `join_count_mode1` | — | sub_401940:28 的 `++v13[a1+6]`：a1=1 才是 0x1C（a1=0→0x18），旧名 mode0 错位 |

### 计数与 golden

- Racer fields 514→**529**，covered 2649→**2701**/2772（97.44%），unknown 123→**71**，gaps 14→**12**；
  全 layout fields 653→**675**、covered 3357→**3437**、unknown 151→**71**、gaps 21→**12**；
  实例级 unknown 1124→**568** B。CameraPose/RacerInfo/AgentBlock/FogRegion/VRoad 全部 covered=stride。
- 剩余 Racer gap 12 个（见顶部 DUMP_UNKNOWN_GAPS 列表）；max gap 40→16。
- 两份 golden：每文件 +15 Racer key×8（`surface_grip_factor`=0.8700000047683716、
  `velocity_damping_factor`=0.9800000190734863 其余 13 个为 0）；+3 camera_pose key（0 / 0 / 0.0）；
  +2 racer_agents key×8（0/0）；+2 racer_info key×8（0/0）；并 `join_count_mode0`→`join_count_mode1`。
  值由 raw dump 同 offset 读取（指针表 dword_661A88 → racer；+0x5B4 → AgentBlock；+0x218 → RacerInfo；
  dword_660DF0[2*kind+slot] → camera_pose），非 capture。
- 回归 `tools/memory_recon/test_racer_round677_gap_fields.py`（3 tests）；15 个旧 racer 累计计数测试改为
  529/2701/71/12 与 675/3437/71/12、max gap 16；round674/675/676 的 gap 列表断言改为当前 12 个；
  round664/665 的 gaps[8..10] → gaps[7..9]；camera_pose_round663 的 65/388/gaps → 68/400/[]。



### 合并后测试/文档

- 17 个测试文件按并集更新：Racer 534/2718/54/9，全 layout 680/3454/54/9，max gap 16，gap 列表 9 项；
  round664/665 的 gap 索引由 7/8/9 改 4/5/6；round675 的 still 列表只剩 0x5E0/0x5F0；
  round674/674_localacc 断言 0x6BC/0x6E4 已 closed；round676/677 的 gap 列表按并集重写。
- 两边的字段都在 yaml（Racer 534 fields）与 goldens（534/68/19/25 keys）；
  `test_racer_round677_fields.py` 保留 collision 的 5-field 测试，
  s1-gap677 的 3 个测试移到 `test_racer_round677_gap_fields.py`。
- `docs/DUMP_COVERAGE.md` / `docs/DUMP_UNKNOWN_GAPS.md` 顶部同时保留 collision 与 gap
  两个 Round677 分支配额，合并计数以本顶部块为准。

## Round678（s1-gap678）：最后 9 个 Racer gap 清零（18 fields / 54 B）

来源：既有 5 份 full dump（pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2）+ pause_snapshot
（6×8=48 racers；dialog 无 racer 表）、`re/decompiled/all/*.c`、`build/recon/round655_nfs4.disasm.txt`、
exe 常量/指针表。没有新采集、没有启动游戏、没有 cargo、没有改 `nfs4-align`、没有写 `E:\NFS4`。

### 新字段（18 fields / 54 B）

| offset | type | name | confidence | 依据一句话 |
|---:|---|---|---|---|
| 0x07 | u8 | `road_recovery_gate_flag` | inferred | sub_4F3E40:17 / sub_4F64E0:30,296 byte==0 才走 road query 恢复 / sub_4F5FD0；无写 1；48/48=0 |
| 0x2B4 | u32 | `lap_marker_counter` | inferred | sub_402210:30 `++a1[173] == dword_7C4CA8` → state=7/finish；Round644 oracle=1 |
| 0x2B8 | i32 | `lap_max_speed_excess_accumulator` | inferred | sub_402210:39 `a1[174]+=(int)max_speed_excess_mps`；oracle 12.7→12、−3.5→0xFFFFFFFD |
| 0x2C0 | u32 | `reserved_zero_word_0x2c0` | verified | 命中全属 chopper 数组 dword_681DD4（sub_4070A0/sub_462030）；无 racer 访问；48/48=0 |
| 0x2C4 | u32 | `reserved_zero_word_0x2c4` | verified | 7 个 operand 全在 chopper sub_461BA0；无 racer 访问；48/48=0 |
| 0x2C8 | u32 | `reserved_zero_word_0x2c8` | verified | 唯一 operand 在 chopper sub_462030 fild；无 racer 访问；48/48=0 |
| 0x2CC | u32 | `throttle_cut_state_word` | inferred | sub_4FEB60:300 ==2 → throttle_input 0x450=0；写只写 0（4448D0/4FF580/40FF70/501860）；无写 2；48/48=0 |
| 0x44F | u8 | `reverse_gear_flag` | inferred | sub_4FE800:58 置 1（低速低挡等条件）、否则 0；1 且 gear==0 时 :60-68 swap request/brake；48/48=0 |
| 0x4F0 | u32 | `unused_reset_word_0x4f0` | verified | sub_4448D0:140（0x444c84）只写 0、从不读；48/48=0 |
| 0x4F8 | u32 | `unused_reset_word_0x4f8` | verified | sub_4448D0:142（0x444c9e）只写 0、从不读；48/48=0 |
| 0x4FC | u32 | `unused_reset_word_0x4fc` | verified | sub_4448D0:143（0x444cab）只写 0、从不读；48/48=0 |
| 0x504 | u8 | `unused_reset_byte_0x504` | verified | sub_4448D0:145/:193 只写 0、从不读；48/48=0 |
| 0x505 | u8 | `unused_reset_pad_byte_0_0x505` | verified | 全 exe 无 '+0x505]' operand；48/48=0 |
| 0x506 | u8 | `unused_reset_pad_byte_1_0x506` | verified | 全 exe 无 '+0x506]' operand；48/48=0 |
| 0x507 | u8 | `unused_reset_pad_byte_2_0x507` | verified | 全 exe 无 '+0x507]' operand；48/48=0 |
| 0x508 | u32 | `unused_reset_word_0x508` | verified | sub_4448D0:146/:194 只写 0、从不读；48/48=0 |
| 0x5E0 | f32 | `lane_speed_random_addend` | inferred | sub_418740:23 写 flt_5ACE90[LCG idx]；:24 / sub_403430:109-113 加到 0x808；403430:107 先置 1.0f |
| 0x5F0 | u32 | `reserved_zero_word_0x5f0` | verified | '+0x5F0]' 全在 sub_405A00 的另一对象；字面 0x5f0 只是哨兵；无 racer 访问；48/48=0 |

### 计数与 golden

- Racer fields 534→**552**，covered 2718→**2772**/2772（100.00%），unknown 54→**0**，gaps 9→**0**；
  全 layout fields 680→**698**、covered 3454→**3508**、unknown 54→**0**、gaps 9→**0**；
  实例级 unknown 432→**0** B；max gap 16→**0**。
- 两份 golden：每文件 +18 Racer key ×8（全 0；`lane_speed_random_addend` 为 0.0）。值由 raw dump
  `dword_661A88 + 4i` → racer 同 offset 读出（pairfinal / gstatecheck2），非 capture。
- 回归 `tools/memory_recon/test_racer_round678_fields.py`（3 tests）；17 个旧 racer 测试的累计数改为
  552/2772/0/0 与 698/3508/0/0，gap 列表断言改为 `gaps == []`。
- 诚实度：6 个 inferred 中 `road_recovery_gate_flag` 没有找到写 1 的指令（只按读点命名），
  `throttle_cut_state_word` 的 ==2 分支没有静态写者（说明其可达性未知）；12 个 verified 都是
  reserved / reset-only（与 Round675/677 的 absence 证明同一等级：全 exe operand scan + 48/48=0）。
