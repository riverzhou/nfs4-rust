//! Round 634 Batch LE -- dump-numeric alignment of 24 T2 functions (1366..1544 B).
//!
//! Evidence is limited to the Hex-Rays bodies in `re/decompiled/all`, the byte-pinned
//! code in the seven sparse ranges-mapped dumps loaded through the shared
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`), and the
//! state extracts in `docs/data/pairfinal_state.json` / `docs/data/gstate_frame1435_state.json`.
//!
//! All 24 code ranges are byte-identical in 7/7 dumps (34943 bytes total).
//! `R634LE_OBS` holds the observed value in each of the seven dumps, in `R634LE_DUMPS`
//! order; the constant tables and tests below are table-driven over those values.

#![allow(dead_code)]

pub const R634LE_DUMPS: [&str; 7] = crate::common::DUMPS;

pub type R634LeFn = crate::common::FnMeta;

pub const R634LE_FUNCS: [R634LeFn; 24] = [
    R634LeFn {
        name: "sub_543640",
        ea: 0x0054_3640,
        size: 1366,
        sha256: "99f814ad973f580ff313965a7ba55d34410f6aa05ca5d5631a8e9a04fce7b035",
        fnv64: 0xF5E7_0119_4952_7AB4,
        semantic: "oriented quad/plank draw: per-row table gate 8B1C18=0; width = count*8B1C24/8B1C1C; 4 corners from sin/cos*width, 5B0950/54 scale and 680F98/9C origin; ARGB pack s|s<<8|s<<16|s<<24; clip bits 16/8/4/1/2 against 680F78..94",
        test: "r634le_543640_quad_test",
    },
    R634LeFn {
        name: "sub_535B40",
        ea: 0x0053_5B40,
        size: 1367,
        sha256: "1fd597a0b9ad5c4bc9f364c24aec07d5674c9e7be1ee810668113f53a45e4f5a",
        fnv64: 0x678A_70A3_DC2A_CC2B,
        semantic: "HUD sprite quad: gate 729284==0 and record 8ACECA[5*i] hi16 != -1; 32*(width hi16)/2 origin; depth -h*32*0.5; 8 corners x*scale+bias +- y*scale; clip bits 16/8/4/1/2; angle scale 1/360 at 5A9704, 32.0 and 0.5",
        test: "r634le_535b40_quad",
    },
    R634LeFn {
        name: "sub_52EDB0",
        ea: 0x0052_EDB0,
        size: 1369,
        sha256: "5297aafdbe0123272caeee902d310325e80cf925446650c454c8114dabe7cfe0",
        fnv64: 0x84FA_EE9A_D982_4EDC,
        semantic: "list navigation: keys 0x4800/0x4B00 prev, 0x4900 page-prev, 0x4D00 page-next, 0x5000 next, 0x5100 restore saved cursor, 13/27 accept; clamp cursor to [0, min(installed,prev)-1]; row y = 38 + 40/2 + 98*(cursor-126); 898B20=0 seed",
        test: "r634le_52edb0_nav",
    },
    R634LeFn {
        name: "sub_4C45C0",
        ea: 0x004C_45C0,
        size: 1370,
        sha256: "2235149c41b073f5504b62cb048f5bcf8dd3f49de21128441afdfc72784cc0fe",
        fnv64: 0x9AEA_376C_B7C1_901D,
        semantic: "race setup slots: switch 7C4BEC 0->1 slot, 1->2 slots, 2..4->scan hi16(826566) entries; table index 49*7C4C9C+7*hi16(7C4BF4) from 5B9F84..9C; row stride 112; total 7C4D54+7C4D4C feeds 4C40E0",
        test: "r634le_4c45c0_slots_test",
    },
    R634LeFn {
        name: "sub_483A20",
        ea: 0x0048_3A20,
        size: 1371,
        sha256: "a97228029725d8a11c05d3fc206033721d500ebbfc620a62cf4ed3903d2b73d8",
        fnv64: 0x5E86_6DF9_4966_0790,
        semantic: "results panel layout: selection min(a12,a10-1); scale clamp 0..10; midpoint 0.5; frame 640x480; width cap 240 then +30; centre via 0.5; row step 15*n; label offsets -30,-42,-17,+15,-140,-120; footer +20",
        test: "r634le_483a20_layout",
    },
    R634LeFn {
        name: "sub_45B4C0",
        ea: 0x0045_B4C0,
        size: 1414,
        sha256: "8872151122dd49351f4cb9ca3864e685867888efb33a2b99c77d09ffd2941bda",
        fnv64: 0xA4EB_5E55_9860_A251,
        semantic: "car-car contact: contact bytes a5/b5 zero only when both nonzero; airborne word+210==0 lifts z by -0.3065625 (0xBE9CF5C3); yaw basis scales by 6.2831855 (0x40C90FDB); inverse mass 1/(w_a+w_b); frame damping scales by 1-share",
        test: "r634le_45b4c0_contact",
    },
    R634LeFn {
        name: "sub_437770",
        ea: 0x0043_7770,
        size: 1415,
        sha256: "3636fe85350b4fcd9e3df1d3dfc965d4eb2fa53a992999490051c5def486fa3f",
        fnv64: 0xB9AB_94CA_3867_8858,
        semantic: "per-racer AI route loop: gate 7C4CF8!=0 && *racer!=1; radius^2 test; bump 32*n bytes 32-aligned; overflow cur-base>cap at 828FD0/4/8; lanes 0,1,7,8,9,10 +6 when v50==4, lane10 only if cf8==0&&cfc==0; flush when sel==2 or acc>400; 6 aabb pairs",
        test: "r634le_437770_route",
    },
    R634LeFn {
        name: "sub_421D80",
        ea: 0x0042_1D80,
        size: 1423,
        sha256: "66d2a04d8be6d038dc08bd2d2394f18090f10da778a63b5e9dea7b2e629928c3",
        fnv64: 0x4A2A_853B_293F_4068,
        semantic: "speed/needle curve: first knot k[0]<=-1 ends search; find t in [k0,k3]; v6 constant plateau on [k1,k2], linear ramp v6/(k1-k0) below k1 and (k3-t)*v6/(k3-k2) above k2; invert when 7C4CF4!=0; 7C4BEC==1 picks 0xC000/0x3FFF alpha; shade (v4<<8)-16128; edges 0x8000,-0x4000,16640",
        test: "r634le_421d80_curve_test",
    },
    R634LeFn {
        name: "sub_4AAC80",
        ea: 0x004A_AC80,
        size: 1424,
        sha256: "6d10b2933248f99fe1024eefa437dd00bad774cd4f5f88820e4d5670e571f4f4",
        fnv64: 0x53B9_DE98_F385_8831,
        semantic: "audio-test row draw: 8-entry colour table (0xFF0B5BC8,0xFF34F9D5,0xFFD59428,0xFF5ABEFF,0xFFFFFFFF,0xFF004A96,0xFF1A7C6B,0xFFFFE440); bit0 flag forces 0xFF908080; font kind 0->0,1->4,2->5; tick delta clamp 2..10; counter 1000 or hi16+delta/2; shadow x-2/x-1 0xFF000008",
        test: "r634le_4aac80_row",
    },
    R634LeFn {
        name: "sub_500F20",
        ea: 0x0050_0F20,
        size: 1426,
        sha256: "b7bfe3c7340ec5018a427f3f376e12cc0dfc8c773e3b438d83d7a55079e6c5f2",
        fnv64: 0x9F97_1F15_049E_5243,
        semantic: "tire/steer integration: progress +1 default,+3 slot1,+4 slot2 cap 384 when byte[1109]!=0; gain 4.0 if byte[1107] else 2.0 times 0.5 abs sin; clamp to +-limit; 0x40400000 (3.0) dash when tick%4==0 else 0; constants 0.5,2.0,4.0,0.02,13.4,127,0.25,0.015,0.8,1.4,10",
        test: "r634le_500f20_step",
    },
    R634LeFn {
        name: "sub_4AE8F0",
        ea: 0x004A_E8F0,
        size: 1438,
        sha256: "36f242e7726957e1ab3efd3edb090103b212df45ddc5b29df7a6a5d360ab46d7",
        fnv64: 0x1301_22A7_4152_8DC6,
        semantic: "list widget: opens on key 13/0x4D00 when closed; 27/13 closes after open; 0x4800/0x4B00 prev, 0x5000 next, 0x4900 page-prev, 0x4D00 page-next, 0x5100 restore saved; clamp to [0,min(installed,prev)-1]; row y = 16*(cursor-start)+base+15",
        test: "r634le_4ae8f0_nav",
    },
    R634LeFn {
        name: "sub_498BC0",
        ea: 0x0049_8BC0,
        size: 1461,
        sha256: "0c50f54211727b23846d28a22ad0b60bc05c350548267394db64eaeeb64055b4",
        fnv64: 0x9178_F371_F9D9_DAFE,
        semantic: "HUD table: mode 2->8,3->3,4->30,8->741408+741404; mode 1 grades 180/120/100 for a2 0/1/2; kind table 5B8308=3,5B830C=5,5B8310=5,5B8314=0x037D02FF, width 5B8318=562; selected when 7C4D24==item488 or 7C4BEC==1&&item488==1; colours 0xFF004A96/0xFF1A7C6B/0xFF34F9D5/0xFFFFFFFF",
        test: "r634le_498bc0_table",
    },
    R634LeFn {
        name: "sub_4BBC50",
        ea: 0x004B_BC50,
        size: 1467,
        sha256: "3d97be3bcef725e649fafaeb4dd6eccfe327f50f08627f3baba8d27c8a8ccec4",
        fnv64: 0x29A3_1ED9_C70F_6D68,
        semantic: "lap timer text: colour 0xFF34F9D5 when a2==0 else 0xFFFFFFFF; 14 bar pairs 5B99C8/5B9A00=0xFF0D0423 alpha-applied; centi floor(sec*100)+0.005 or -0.005; format '(%02d%%, %02d%%)'; row pitch 5; scales 100.0,+/-0.005; 741C70 zero buffer",
        test: "r634le_4bbc50_timer",
    },
    R634LeFn {
        name: "sub_48A170",
        ea: 0x0048_A170,
        size: 1479,
        sha256: "29ca101f5b3a7eb2484263f98fa8c3fd615c0c624e1d2272e5c3101b7ce75845",
        fnv64: 0xDDA2_7025_25B5_22D5,
        semantic: "results row list: first row hi16(a96); stop when index>count-1; row height *(v16+16); y advance v33+=v12; more = marker@98!=0 || hi16(a94)<count; colour 0xFF505050 or 0xFF0849BD; progress (a10-cur)/span; 821B34 desc; 728B08 buffer",
        test: "r634le_48a170_rows",
    },
    R634LeFn {
        name: "sub_41BD90",
        ea: 0x0041_BD90,
        size: 1484,
        sha256: "e570ba0d9c6896c04c8d9f4585f0094861fbf9d776f7ecdd8f1769b1f32a2821",
        fnv64: 0x9D22_9F4E_EC98_7415,
        semantic: "standings rows: 1087 entries; bands flag 5ACEB4==1 -> >500:9,>375:8,>250:7,>125:6,else 1; default -> >402:5,>301:4,>201:3,>100:2,else 1; stride 4 start/count word + class/group bytes; class table 5AD058.. 16B entries select words 2/3,4/5,6/7; 0xFFFF sentinel; spans <20 clear bit1",
        test: "r634le_41bd90_bands",
    },
    R634LeFn {
        name: "sub_4D7770",
        ea: 0x004D_7770,
        size: 1486,
        sha256: "c889dd8e39e1f4e4257162a4a36b595ece5261dcf5a378109d3845d77ba09bfa",
        fnv64: 0x37B8_54E6_2615_8E59,
        semantic: "race HUD column: classic 7C4BEC==1 && 7C4D40==0 shifts x by 0.5*853A9C; x0=slot*4; colours kind4/5 0xFFC0C0C0, 6/7 0x9FFAFA00, else 0xFF505050; y step 4.0*7CB088, 2.0*7CB08C; offsets 80BB00/80BB04/80BAF0/80BB08; 8 slots; 7CB094=4316 tag; 5C09A0",
        test: "r634le_4d7770_column",
    },
    R634LeFn {
        name: "sub_4E8EC0",
        ea: 0x004E_8EC0,
        size: 1490,
        sha256: "33c08573e45eb9622a016b1935cbf7df4f2b9d3358e1ca156dc296ac99056a5b",
        fnv64: 0xCAE9_7936_9744_D200,
        semantic: "loading screen loop: 640x480 centred (a3!=0: 320-w, else (640-w)/2); 16x16 tile loops 821544 x 821540; fixed-point accumulator += 82153C; magic 0x6544414D end and 0x6B44414D break; fast skip <133 ticks, page step <67; 82153C..821554 state",
        test: "r634le_4e8ec0_frame",
    },
    R634LeFn {
        name: "sub_447390",
        ea: 0x0044_7390,
        size: 1512,
        sha256: "e4b604fba83426d5747a41967bee12f9241d4e2347c2ede5c01c0203c43cf3e2",
        fnv64: 0x39E6_DCAC_E5D3_A5B8,
        semantic: "car shadow/sprite submit: bias = 7C3D38?741BA8:0; sprite list v12/data; a12!=0 or (8287C0&1)==0 adds 4 zero-bias submissions; 9 tail submissions (2 gated by struct+276 byte), +2 when 8287C8!=0, +1 when a12==0; final v14/v15 pair returned",
        test: "r634le_447390_plan",
    },
    R634LeFn {
        name: "sub_457EF0",
        ea: 0x0045_7EF0,
        size: 1521,
        sha256: "b20cd424528c99622173abfe2e1cba4ccf4fc3381a1125e6e971df66de192a5e",
        fnv64: 0xB5A1_2D16_A8AD_A2F4,
        semantic: "traffic sprite transform: copies 3 matrix rows from 5B0818 pointers and scales 32/36/40/44/48/52/84/88/92/96/100/104; clip x against 680F68..6C (xlo=0, xhi=3840 in 6/7 dumps, 640 dialog) and y against 680F70..74 (ylo 120/0, yhi 2040/2160/480), cut z=1.0; triangle flags 16/4/8/2/1; interpolation t=(z-cut)/(z-a.z); inverse w=1/z and uv*z; NaN cull; 0x10 mask split",
        test: "r634le_457ef0_sprite",
    },
    R634LeFn {
        name: "sub_495210",
        ea: 0x0049_5210,
        size: 1523,
        sha256: "93998fcc12049bcccfb02ff6c7eb0cd7aa14b5e61ba5573c0b81b8025a2c30ab",
        fnv64: 0xE99C_0DB6_DE9E_D87D,
        semantic: "pause menu button plan: index 817, mode 1->270, 2->271; rows 5 for be8!=0 && mode<=1, 3 for mode>1&&word50c==0 or bf4==4, 4 default; be4>=2 & b40!=0 -> 4 rows (bf4!=4) or 3; tags 269,288,818,819, 2,10,11,12,13; calls 481A00 with count v42",
        test: "r634le_495210_plan",
    },
    R634LeFn {
        name: "sub_407180",
        ea: 0x0040_7180,
        size: 1525,
        sha256: "935501c083f248c9985d1158a73436f701e2e2bcd88b991bb01c02ec3d34a316",
        fnv64: 0xA2DE_C70E_9D27_B5BE,
        semantic: "speed-tacho needle: byte *(a1+166) 3->state3, 4/5->state4/5; chord sqrt(x^2+y^2)*0.01 plus 3.0 if a1[204]==0; *26.8218/6 -> v21 draw span; sign flip by 7C4CF0 vs flag 1449&2; wrap at 65A9D0=1087; mode5 uses v20+2080 and 7C4CA0==1, 1.2 factor",
        test: "r634le_407180_needle",
    },
    R634LeFn {
        name: "sub_428640",
        ea: 0x0042_8640,
        size: 1527,
        sha256: "c3a564170f54f109f2f944dc1a69f3ca1f9bdc8946a6498750763c2dbe192e4f",
        fnv64: 0x0139_FEBC_E4AC_5479,
        semantic: "engine stumble table: 7 dwords/row at 5CED48 (counter,slope,low/high thresholds,seed/flag,hits,cooldown) x4 rows; returns 127*sum/(rpm+2000); counter==0 init 1000, rng 2000/3000, ((rand&7)+4)*i+6, cooldown rand%124-192; cooldown!=0 decays after tick, else trigger when sum>high && slope>0 with count/hits updates",
        test: "r634le_428640_stumble",
    },
    R634LeFn {
        name: "sub_4959E0",
        ea: 0x0049_59E0,
        size: 1541,
        sha256: "64354907ea6094c02c74fdf09fe42375fbe3bbbf70eca23a2aaaf7c0b004dc8b",
        fnv64: 0xE2A5_3ABF_584D_BE31,
        semantic: "pause menu setup: save enabled only mode<=1 && be4==0 && bf4 in {1,2} else flags|=0x81; replay enabled when 513030()==0 clears bit0; restart disabled when mode>1 && (word50c==0||c1c==2) or be4!=0&&853B40==0 or bf4==4; HUD/P1/P2 bit0x80 complement per mode; controls bit0 when mode==1 && v89<640; title 729D78, separators 59746B=' - '",
        test: "r634le_4959e0_menu",
    },
    R634LeFn {
        name: "sub_5619B4",
        ea: 0x0056_19B4,
        size: 1544,
        sha256: "7f8400f4fc97509eec1d9018ddc435515cd631cbca33e30247b6487dd2e60725",
        fnv64: 0xF7EF_5C54_9573_D423,
        semantic: "format engine: conversions C,S,c,d,i,o,p,s,u,x,X; radix 8/10/16; sign '-'/flag4 '+'/flag2 ' '; alt prefix 0x/0X for x/X and leading 0 for o; hex case X; c/s/S/p fetch argument; width/precision at spec+4/+8; A12690=1 A126A1=0",
        test: "r634le_5619b4_format",
    },
];

pub type R634LeObs = crate::common::ObsRow;

pub const R634LE_OBS: [R634LeObs; 327] = [
    R634LeObs {
        label: "543640.count",
        ea: 0x008B1C18,
        vals: [0; 7],
    },
    R634LeObs {
        label: "543640.num",
        ea: 0x008B1C24,
        vals: [0; 7],
    },
    R634LeObs {
        label: "543640.den",
        ea: 0x008B1C1C,
        vals: [0; 7],
    },
    R634LeObs {
        label: "543640.mode",
        ea: 0x008B1BCC,
        vals: [0; 7],
    },
    R634LeObs {
        label: "543640.sx",
        ea: 0x005B0950,
        vals: [
            1152703086, 1152703086, 3282236624, 1152703086, 1152703086, 1141543023, 1152703086,
        ],
    },
    R634LeObs {
        label: "543640.sy",
        ea: 0x005B0954,
        vals: [
            3300186734, 3300186734, 3282236624, 3300186734, 3300186734, 3289026671, 3300186734,
        ],
    },
    R634LeObs {
        label: "543640.ox",
        ea: 0x00680F98,
        vals: [
            1156579328, 1156579328, 1155698688, 1156579328, 1156579328, 1134559232, 1156579328,
        ],
    },
    R634LeObs {
        label: "543640.oy",
        ea: 0x00680F9C,
        vals: [
            1149173760, 1149173760, 1120927744, 1149173760, 1149173760, 1131413504, 1149173760,
        ],
    },
    R634LeObs {
        label: "543640.xlo",
        ea: 0x00680F78,
        vals: [0; 7],
    },
    R634LeObs {
        label: "543640.xhi",
        ea: 0x00680F7C,
        vals: [
            1164967936, 1164967936, 1164967936, 1164967936, 1164967936, 1142947840, 1164967936,
        ],
    },
    R634LeObs {
        label: "543640.ylo",
        ea: 0x00680F80,
        vals: [1123024896, 1123024896, 0, 1123024896, 1123024896, 0, 0],
    },
    R634LeObs {
        label: "543640.yhi",
        ea: 0x00680F84,
        vals: [
            1157562368, 1157562368, 1158086656, 1157562368, 1157562368, 1139802112, 1158086656,
        ],
    },
    R634LeObs {
        label: "543640.zmax",
        ea: 0x00680F94,
        vals: [1065353216; 7],
    },
    R634LeObs {
        label: "543640.code",
        ea: 0x00543640,
        vals: [1448235347; 7],
    },
    R634LeObs {
        label: "535B40.mode",
        ea: 0x00729284,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R634LeObs {
        label: "535B40.anglo",
        ea: 0x005A9704,
        vals: [381774870; 7],
    },
    R634LeObs {
        label: "535B40.anghi",
        ea: 0x005A9704,
        vals: [1063698796; 7],
    },
    R634LeObs {
        label: "535B40.rad",
        ea: 0x005A970C,
        vals: [1107296256; 7],
    },
    R634LeObs {
        label: "535B40.half",
        ea: 0x005A9710,
        vals: [1056964608; 7],
    },
    R634LeObs {
        label: "535B40.gain",
        ea: 0x005C2EB4,
        vals: [1065352960; 7],
    },
    R634LeObs {
        label: "535B40.gain2",
        ea: 0x005C2EB8,
        vals: [931135616; 7],
    },
    R634LeObs {
        label: "535B40.quadx",
        ea: 0x005C2EBC,
        vals: [
            1164181504, 1164181504, 1164181504, 1164181504, 1164181504, 1135706112, 1164181504,
        ],
    },
    R634LeObs {
        label: "535B40.quady",
        ea: 0x005C2EC0,
        vals: [
            1157365760, 1157365760, 1157365760, 1157365760, 1157365760, 1128857600, 1157365760,
        ],
    },
    R634LeObs {
        label: "535B40.recw",
        ea: 0x008ACECA,
        vals: [0; 7],
    },
    R634LeObs {
        label: "535B40.rech",
        ea: 0x008ACECE,
        vals: [0; 7],
    },
    R634LeObs {
        label: "535B40.recpos",
        ea: 0x008ACED2,
        vals: [4294901760; 7],
    },
    R634LeObs {
        label: "535B40.recfield",
        ea: 0x008ACED6,
        vals: [0; 7],
    },
    R634LeObs {
        label: "535B40.recx",
        ea: 0x008ACEDA,
        vals: [7602176; 7],
    },
    R634LeObs {
        label: "535B40.code",
        ea: 0x00535B40,
        vals: [2304071510; 7],
    },
    R634LeObs {
        label: "52EDB0.model",
        ea: 0x00898B20,
        vals: [0; 7],
    },
    R634LeObs {
        label: "52EDB0.code",
        ea: 0x0052EDB0,
        vals: [2212858197; 7],
    },
    R634LeObs {
        label: "4C45C0.state",
        ea: 0x007C4BEC,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4C45C0.mode",
        ea: 0x007C4BF4,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4C45C0.init",
        ea: 0x007C4BF8,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4C45C0.cls",
        ea: 0x007C4C9C,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4C45C0.ce4",
        ea: 0x007C4CE4,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4C45C0.cec",
        ea: 0x007C4CEC,
        vals: [2; 7],
    },
    R634LeObs {
        label: "4C45C0.cf0",
        ea: 0x007C4CF0,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4C45C0.cf4",
        ea: 0x007C4CF4,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4C45C0.cf8",
        ea: 0x007C4CF8,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4C45C0.cfc",
        ea: 0x007C4CFC,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4C45C0.d10",
        ea: 0x007C4D10,
        vals: [1; 7],
    },
    R634LeObs {
        label: "4C45C0.d14",
        ea: 0x007C4D14,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4C45C0.d18",
        ea: 0x007C4D18,
        vals: [3; 7],
    },
    R634LeObs {
        label: "4C45C0.d1c",
        ea: 0x007C4D1C,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4C45C0.d20",
        ea: 0x007C4D20,
        vals: [2; 7],
    },
    R634LeObs {
        label: "4C45C0.d24",
        ea: 0x007C4D24,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4C45C0.d28",
        ea: 0x007C4D28,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4C45C0.d2c",
        ea: 0x007C4D2C,
        vals: [1; 7],
    },
    R634LeObs {
        label: "4C45C0.d44",
        ea: 0x007C4D44,
        vals: [8; 7],
    },
    R634LeObs {
        label: "4C45C0.d48",
        ea: 0x007C4D48,
        vals: [1; 7],
    },
    R634LeObs {
        label: "4C45C0.d4c",
        ea: 0x007C4D4C,
        vals: [1; 7],
    },
    R634LeObs {
        label: "4C45C0.d54",
        ea: 0x007C4D54,
        vals: [7; 7],
    },
    R634LeObs {
        label: "4C45C0.d80",
        ea: 0x007C4D80,
        vals: [1; 7],
    },
    R634LeObs {
        label: "4C45C0.da0",
        ea: 0x007C4DA0,
        vals: [1065353216; 7],
    },
    R634LeObs {
        label: "4C45C0.e3c",
        ea: 0x007C4E3C,
        vals: [1; 7],
    },
    R634LeObs {
        label: "4C45C0.tab9c",
        ea: 0x005B9F9C,
        vals: [3; 7],
    },
    R634LeObs {
        label: "4C45C0.tab84",
        ea: 0x005B9F84,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4C45C0.ba268",
        ea: 0x005BA268,
        vals: [1065353216; 7],
    },
    R634LeObs {
        label: "4C45C0.d64",
        ea: 0x007C4D64,
        vals: [1702259026; 7],
    },
    R634LeObs {
        label: "4C45C0.hi",
        ea: 0x00826566,
        vals: [65536; 7],
    },
    R634LeObs {
        label: "4C45C0.code",
        ea: 0x004C45C0,
        vals: [1448235347; 7],
    },
    R634LeObs {
        label: "483A20.c20",
        ea: 0x00726C20,
        vals: [1; 7],
    },
    R634LeObs {
        label: "483A20.c24",
        ea: 0x00726C24,
        vals: [7517860; 7],
    },
    R634LeObs {
        label: "483A20.cf0",
        ea: 0x00726CF0,
        vals: [5; 7],
    },
    R634LeObs {
        label: "483A20.cf4",
        ea: 0x00726CF4,
        vals: [7517864; 7],
    },
    R634LeObs {
        label: "483A20.cfc",
        ea: 0x00726CFC,
        vals: [320; 7],
    },
    R634LeObs {
        label: "483A20.c50",
        ea: 0x00726C50,
        vals: [1124007936; 7],
    },
    R634LeObs {
        label: "483A20.c54",
        ea: 0x00726C54,
        vals: [1130430464; 7],
    },
    R634LeObs {
        label: "483A20.c58",
        ea: 0x00726C58,
        vals: [1135624192; 7],
    },
    R634LeObs {
        label: "483A20.c5c",
        ea: 0x00726C5C,
        vals: [1137672192; 7],
    },
    R634LeObs {
        label: "483A20.e60",
        ea: 0x00726E60,
        vals: [0; 7],
    },
    R634LeObs {
        label: "483A20.e6c",
        ea: 0x00726E6C,
        vals: [0; 7],
    },
    R634LeObs {
        label: "483A20.e70",
        ea: 0x00726E70,
        vals: [0; 7],
    },
    R634LeObs {
        label: "483A20.e74",
        ea: 0x00726E74,
        vals: [0; 7],
    },
    R634LeObs {
        label: "483A20.b14",
        ea: 0x005B7614,
        vals: [0; 7],
    },
    R634LeObs {
        label: "483A20.b18",
        ea: 0x005B7618,
        vals: [1; 7],
    },
    R634LeObs {
        label: "483A20.c10",
        ea: 0x00726C10,
        vals: [0; 7],
    },
    R634LeObs {
        label: "483A20.c14",
        ea: 0x00726C14,
        vals: [0; 7],
    },
    R634LeObs {
        label: "483A20.cb8",
        ea: 0x00726CB8,
        vals: [19333397; 7],
    },
    R634LeObs {
        label: "483A20.cba",
        ea: 0x00726CBA,
        vals: [4391207; 7],
    },
    R634LeObs {
        label: "483A20.e1c",
        ea: 0x00726E1C,
        vals: [0; 7],
    },
    R634LeObs {
        label: "483A20.hfb",
        ea: 0x0059610B,
        vals: [1119092736; 7],
    },
    R634LeObs {
        label: "483A20.mid",
        ea: 0x0059610F,
        vals: [1056964608; 7],
    },
    R634LeObs {
        label: "483A20.f113",
        ea: 0x00596113,
        vals: [1084227584; 7],
    },
    R634LeObs {
        label: "483A20.f117",
        ea: 0x00596117,
        vals: [1106247680; 7],
    },
    R634LeObs {
        label: "483A20.f123",
        ea: 0x00596123,
        vals: [3257139200; 7],
    },
    R634LeObs {
        label: "483A20.f127",
        ea: 0x00596127,
        vals: [1097859072; 7],
    },
    R634LeObs {
        label: "483A20.f12b",
        ea: 0x0059612B,
        vals: [3246915584; 7],
    },
    R634LeObs {
        label: "483A20.f12f",
        ea: 0x0059612F,
        vals: [3245342720; 7],
    },
    R634LeObs {
        label: "483A20.f133",
        ea: 0x00596133,
        vals: [3272343552; 7],
    },
    R634LeObs {
        label: "483A20.f137",
        ea: 0x00596137,
        vals: [3270508544; 7],
    },
    R634LeObs {
        label: "483A20.fbhi",
        ea: 0x005960FF,
        vals: [1071644672; 7],
    },
    R634LeObs {
        label: "483A20.code",
        ea: 0x00483A20,
        vals: [2304071510; 7],
    },
    R634LeObs {
        label: "483A20.fblo",
        ea: 0x005960FB,
        vals: [0; 7],
    },
    R634LeObs {
        label: "45B4C0.lift",
        ea: 0x005938F9,
        vals: [3197957571; 7],
    },
    R634LeObs {
        label: "45B4C0.tau",
        ea: 0x005938FD,
        vals: [1086918619; 7],
    },
    R634LeObs {
        label: "45B4C0.code",
        ea: 0x0045B4C0,
        vals: [1431787089; 7],
    },
    R634LeObs {
        label: "437770.count",
        ea: 0x005E05B0,
        vals: [12, 12, 12, 12, 12, 0, 12],
    },
    R634LeObs {
        label: "437770.base",
        ea: 0x005E05B4,
        vals: [35, 35, 35, 35, 35, 0, 35],
    },
    R634LeObs {
        label: "437770.obscount",
        ea: 0x0064F194,
        vals: [8, 8, 8, 8, 8, 0, 8],
    },
    R634LeObs {
        label: "437770.objs",
        ea: 0x0064F19C,
        vals: [12, 12, 12, 12, 12, 0, 12],
    },
    R634LeObs {
        label: "437770.obst",
        ea: 0x0064F3C0,
        vals: [2, 2, 2, 2, 2, 0, 2],
    },
    R634LeObs {
        label: "437770.last",
        ea: 0x00655B9C,
        vals: [135, 135, 135, 135, 135, 0, 135],
    },
    R634LeObs {
        label: "437770.cf8",
        ea: 0x007C4CF8,
        vals: [0; 7],
    },
    R634LeObs {
        label: "437770.cfc",
        ea: 0x007C4CFC,
        vals: [0; 7],
    },
    R634LeObs {
        label: "437770.en",
        ea: 0x008287C8,
        vals: [1; 7],
    },
    R634LeObs {
        label: "437770.hit",
        ea: 0x005AEF48,
        vals: [1; 7],
    },
    R634LeObs {
        label: "437770.lim",
        ea: 0x00828FD4,
        vals: [8388508; 7],
    },
    R634LeObs {
        label: "437770.ptr0",
        ea: 0x00828FD0,
        vals: [
            87693840, 44112400, 44833296, 44243472, 44112400, 44112400, 43588112,
        ],
    },
    R634LeObs {
        label: "437770.cur",
        ea: 0x00828FD8,
        vals: [
            87940256, 44367168, 44879488, 44489024, 44359392, 44112416, 43726368,
        ],
    },
    R634LeObs {
        label: "437770.rad",
        ea: 0x00655B94,
        vals: [
            1140457472, 1140457472, 1120403456, 1140457472, 1140457472, 0, 1140457472,
        ],
    },
    R634LeObs {
        label: "437770.code",
        ea: 0x00437770,
        vals: [1431787089; 7],
    },
    R634LeObs {
        label: "421D80.mode",
        ea: 0x007C4BEC,
        vals: [0; 7],
    },
    R634LeObs {
        label: "421D80.invert",
        ea: 0x007C4CF4,
        vals: [0; 7],
    },
    R634LeObs {
        label: "421D80.code",
        ea: 0x00421D80,
        vals: [2304071510; 7],
    },
    R634LeObs {
        label: "4AAC80.dbg",
        ea: 0x00825D84,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4AAC80.dbg0",
        ea: 0x00825D6C,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4AAC80.audio",
        ea: 0x00661980,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4AAC80.flags",
        ea: 0x008287C0,
        vals: [8; 7],
    },
    R634LeObs {
        label: "4AAC80.unk",
        ea: 0x0082FFC4,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4AAC80.mode",
        ea: 0x00729284,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R634LeObs {
        label: "4AAC80.tick",
        ea: 0x009E6D54,
        vals: [4066, 3960, 3962, 4527, 4527, 2328, 5712],
    },
    R634LeObs {
        label: "4AAC80.wtxt",
        ea: 0x005B9274,
        vals: [
            5898330, 5898330, 5898330, 5898330, 5898330, 32440775, 5898330,
        ],
    },
    R634LeObs {
        label: "4AAC80.wtab",
        ea: 0x005B9258,
        vals: [6, 6, 6, 6, 6, 19, 6],
    },
    R634LeObs {
        label: "4AAC80.htab",
        ea: 0x005B926E,
        vals: [90, 90, 90, 90, 90, 335, 90],
    },
    R634LeObs {
        label: "4AAC80.tabword",
        ea: 0x005B9258,
        vals: [393222, 393222, 393222, 393222, 393222, 1769491, 393222],
    },
    R634LeObs {
        label: "4AAC80.code",
        ea: 0x004AAC80,
        vals: [1465274707; 7],
    },
    R634LeObs {
        label: "500F20.f0",
        ea: 0x0059BCEC,
        vals: [1056964608; 7],
    },
    R634LeObs {
        label: "500F20.f1",
        ea: 0x0059BCF0,
        vals: [1073741824; 7],
    },
    R634LeObs {
        label: "500F20.f2",
        ea: 0x0059BCF4,
        vals: [1082130432; 7],
    },
    R634LeObs {
        label: "500F20.f3",
        ea: 0x0059BCF8,
        vals: [1017370378; 7],
    },
    R634LeObs {
        label: "500F20.f4",
        ea: 0x0059BCFC,
        vals: [1096181350; 7],
    },
    R634LeObs {
        label: "500F20.f5",
        ea: 0x0059BD00,
        vals: [1123942400; 7],
    },
    R634LeObs {
        label: "500F20.f6",
        ea: 0x0059BD04,
        vals: [1048576000; 7],
    },
    R634LeObs {
        label: "500F20.f7",
        ea: 0x0059BD08,
        vals: [1014350479; 7],
    },
    R634LeObs {
        label: "500F20.f8",
        ea: 0x0059BD0C,
        vals: [1061997773; 7],
    },
    R634LeObs {
        label: "500F20.f9",
        ea: 0x0059BD10,
        vals: [1068708659; 7],
    },
    R634LeObs {
        label: "500F20.f10",
        ea: 0x0059BD14,
        vals: [1092616192; 7],
    },
    R634LeObs {
        label: "500F20.tick",
        ea: 0x00853B5C,
        vals: [559, 466, 468, 669, 674, 0, 470],
    },
    R634LeObs {
        label: "500F20.code",
        ea: 0x00500F20,
        vals: [1465274707; 7],
    },
    R634LeObs {
        label: "4AE8F0.code",
        ea: 0x004AE8F0,
        vals: [2212858197; 7],
    },
    R634LeObs {
        label: "4AE8F0.code2",
        ea: 0x004AE8F4,
        vals: [1166619884; 7],
    },
    R634LeObs {
        label: "498BC0.a0",
        ea: 0x005B8308,
        vals: [3; 7],
    },
    R634LeObs {
        label: "498BC0.a1",
        ea: 0x005B830C,
        vals: [5; 7],
    },
    R634LeObs {
        label: "498BC0.a2",
        ea: 0x005B8310,
        vals: [5; 7],
    },
    R634LeObs {
        label: "498BC0.a3",
        ea: 0x005B8314,
        vals: [58524415; 7],
    },
    R634LeObs {
        label: "498BC0.a4",
        ea: 0x005B8318,
        vals: [562; 7],
    },
    R634LeObs {
        label: "498BC0.m20",
        ea: 0x0072AF20,
        vals: [0; 7],
    },
    R634LeObs {
        label: "498BC0.d404",
        ea: 0x00741404,
        vals: [0; 7],
    },
    R634LeObs {
        label: "498BC0.d408",
        ea: 0x00741408,
        vals: [0; 7],
    },
    R634LeObs {
        label: "498BC0.mode",
        ea: 0x007C4BEC,
        vals: [0; 7],
    },
    R634LeObs {
        label: "498BC0.sel",
        ea: 0x007C4D24,
        vals: [0; 7],
    },
    R634LeObs {
        label: "498BC0.code",
        ea: 0x00498BC0,
        vals: [1431787089; 7],
    },
    R634LeObs {
        label: "4BBC50.c100",
        ea: 0x00598ACB,
        vals: [1120403456; 7],
    },
    R634LeObs {
        label: "4BBC50.cneg",
        ea: 0x00598ACF,
        vals: [3148076810; 7],
    },
    R634LeObs {
        label: "4BBC50.cpos",
        ea: 0x00598AD3,
        vals: [1000593162; 7],
    },
    R634LeObs {
        label: "4BBC50.offs",
        ea: 0x005B945C,
        vals: [5868106; 7],
    },
    R634LeObs {
        label: "4BBC50.offsz",
        ea: 0x005B9920,
        vals: [6002508; 7],
    },
    R634LeObs {
        label: "4BBC50.bar0",
        ea: 0x005B99C8,
        vals: [4279043107; 7],
    },
    R634LeObs {
        label: "4BBC50.bar1",
        ea: 0x005B9A00,
        vals: [4279043107; 7],
    },
    R634LeObs {
        label: "4BBC50.buf",
        ea: 0x00741C70,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4BBC50.dbg",
        ea: 0x00825D6C,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4BBC50.flags",
        ea: 0x008287C0,
        vals: [8; 7],
    },
    R634LeObs {
        label: "4BBC50.code",
        ea: 0x004BBC50,
        vals: [1465274707; 7],
    },
    R634LeObs {
        label: "48A170.b08",
        ea: 0x00728B08,
        vals: [0; 7],
    },
    R634LeObs {
        label: "48A170.desc",
        ea: 0x00821B34,
        vals: [460, 460, 460, 460, 460, 202, 103],
    },
    R634LeObs {
        label: "48A170.flags",
        ea: 0x008287C0,
        vals: [8; 7],
    },
    R634LeObs {
        label: "48A170.code",
        ea: 0x0048A170,
        vals: [1465274707; 7],
    },
    R634LeObs {
        label: "41BD90.flag",
        ea: 0x005ACEB4,
        vals: [1; 7],
    },
    R634LeObs {
        label: "41BD90.aux",
        ea: 0x005ACEB8,
        vals: [1310720; 7],
    },
    R634LeObs {
        label: "41BD90.cnt",
        ea: 0x0065A9D0,
        vals: [1087, 1087, 1087, 1087, 1087, 0, 1087],
    },
    R634LeObs {
        label: "41BD90.cls",
        ea: 0x007C4CE4,
        vals: [0; 7],
    },
    R634LeObs {
        label: "41BD90.rec",
        ea: 0x0064F1A4,
        vals: [
            96694316, 53112876, 53833772, 53243948, 53112876, 0, 52588588,
        ],
    },
    R634LeObs {
        label: "41BD90.tab",
        ea: 0x005CD09C,
        vals: [
            153958008, 110376568, 111097464, 110507640, 110376568, 0, 109852280,
        ],
    },
    R634LeObs {
        label: "41BD90.t058",
        ea: 0x005AD058,
        vals: [524292; 7],
    },
    R634LeObs {
        label: "41BD90.t228",
        ea: 0x005AD228,
        vals: [2949137; 7],
    },
    R634LeObs {
        label: "41BD90.t108",
        ea: 0x005AD108,
        vals: [131073; 7],
    },
    R634LeObs {
        label: "41BD90.t2c8",
        ea: 0x005AD2C8,
        vals: [10158106; 7],
    },
    R634LeObs {
        label: "41BD90.t378",
        ea: 0x005AD378,
        vals: [14680235; 7],
    },
    R634LeObs {
        label: "41BD90.t4e8",
        ea: 0x005AD4E8,
        vals: [458752; 7],
    },
    R634LeObs {
        label: "41BD90.t778",
        ea: 0x005AD778,
        vals: [65536; 7],
    },
    R634LeObs {
        label: "41BD90.t988",
        ea: 0x005AD988,
        vals: [2752512; 7],
    },
    R634LeObs {
        label: "41BD90.t428",
        ea: 0x005AD428,
        vals: [14680235; 7],
    },
    R634LeObs {
        label: "41BD90.t648",
        ea: 0x005AD648,
        vals: [458752; 7],
    },
    R634LeObs {
        label: "41BD90.t868",
        ea: 0x005AD868,
        vals: [65536; 7],
    },
    R634LeObs {
        label: "41BD90.ta78",
        ea: 0x005ADA78,
        vals: [2752512; 7],
    },
    R634LeObs {
        label: "41BD90.tb38",
        ea: 0x005ADB38,
        vals: [5046272; 7],
    },
    R634LeObs {
        label: "41BD90.w058",
        ea: 0x005AD058,
        vals: [4; 7],
    },
    R634LeObs {
        label: "41BD90.w058b",
        ea: 0x005AD05A,
        vals: [8; 7],
    },
    R634LeObs {
        label: "41BD90.w4e8",
        ea: 0x005AD4E8,
        vals: [0; 7],
    },
    R634LeObs {
        label: "41BD90.w4e8b",
        ea: 0x005AD4EA,
        vals: [7; 7],
    },
    R634LeObs {
        label: "41BD90.w4e8c",
        ea: 0x005AD4EC,
        vals: [67; 7],
    },
    R634LeObs {
        label: "41BD90.w4e8d",
        ea: 0x005AD4EE,
        vals: [99; 7],
    },
    R634LeObs {
        label: "41BD90.code",
        ea: 0x0041BD90,
        vals: [1448235347; 7],
    },
    R634LeObs {
        label: "4D7770.fhalf",
        ea: 0x00599AEF,
        vals: [1056964608; 7],
    },
    R634LeObs {
        label: "4D7770.fmul",
        ea: 0x00599AF3,
        vals: [1082130432; 7],
    },
    R634LeObs {
        label: "4D7770.f2",
        ea: 0x00599AF7,
        vals: [1073741824; 7],
    },
    R634LeObs {
        label: "4D7770.be4",
        ea: 0x007C4BE4,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4D7770.mode",
        ea: 0x007C4BEC,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4D7770.d40",
        ea: 0x007C4D40,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4D7770.cb8",
        ea: 0x007CB0B8,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4D7770.cnt",
        ea: 0x00661A64,
        vals: [8, 8, 8, 8, 8, 0, 8],
    },
    R634LeObs {
        label: "4D7770.xa9c",
        ea: 0x00853A9C,
        vals: [2160, 2160, 2160, 2160, 2160, 480, 2160],
    },
    R634LeObs {
        label: "4D7770.x094",
        ea: 0x007CB094,
        vals: [4316, 4316, 4316, 4316, 4316, 0, 4316],
    },
    R634LeObs {
        label: "4D7770.xf74",
        ea: 0x007CB074,
        vals: [
            1076677837, 1076677837, 1076677837, 1076677837, 1076677837, 0, 1076677837,
        ],
    },
    R634LeObs {
        label: "4D7770.xf78",
        ea: 0x007CB078,
        vals: [
            1074790400, 1074790400, 1074790400, 1074790400, 1074790400, 0, 1074790400,
        ],
    },
    R634LeObs {
        label: "4D7770.xf7c",
        ea: 0x007CB07C,
        vals: [
            1116733440, 1116733440, 1116733440, 1116733440, 1116733440, 0, 1116733440,
        ],
    },
    R634LeObs {
        label: "4D7770.xf88",
        ea: 0x007CB088,
        vals: [
            1083179008, 1083179008, 1083179008, 1083179008, 1083179008, 0, 1083179008,
        ],
    },
    R634LeObs {
        label: "4D7770.xf8c",
        ea: 0x007CB08C,
        vals: [
            1083179008, 1083179008, 1083179008, 1083179008, 1083179008, 0, 1083179008,
        ],
    },
    R634LeObs {
        label: "4D7770.af0",
        ea: 0x0080BAF0,
        vals: [
            1129840640, 1129840640, 1129840640, 1129840640, 1129840640, 0, 1129840640,
        ],
    },
    R634LeObs {
        label: "4D7770.afc",
        ea: 0x0080BAFC,
        vals: [
            1114832896, 1114832896, 1114832896, 1114832896, 1114832896, 0, 1114832896,
        ],
    },
    R634LeObs {
        label: "4D7770.b08",
        ea: 0x0080BB08,
        vals: [
            1131462656, 1131462656, 1131462656, 1131462656, 1131462656, 0, 1131462656,
        ],
    },
    R634LeObs {
        label: "4D7770.n630",
        ea: 0x00810630,
        vals: [8, 8, 8, 8, 8, 0, 8],
    },
    R634LeObs {
        label: "4D7770.n648",
        ea: 0x00810648,
        vals: [7, 7, 7, 7, 7, 0, 7],
    },
    R634LeObs {
        label: "4D7770.c09a0",
        ea: 0x005C09A0,
        vals: [
            4290822336, 4290822336, 4290822336, 4290822336, 4290822336, 4294967295, 4294960192,
        ],
    },
    R634LeObs {
        label: "4D7770.str",
        ea: 0x009E7FEC,
        vals: [
            1898058336, 1934037600, 1934037600, 1934037600, 1934037600, 1931022944, 1931022944,
        ],
    },
    R634LeObs {
        label: "4D7770.code",
        ea: 0x004D7770,
        vals: [1448235347; 7],
    },
    R634LeObs {
        label: "4E8EC0.w",
        ea: 0x005C3928,
        vals: [640; 7],
    },
    R634LeObs {
        label: "4E8EC0.h",
        ea: 0x005C392C,
        vals: [480; 7],
    },
    R634LeObs {
        label: "4E8EC0.g53c",
        ea: 0x0082153C,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4E8EC0.g540",
        ea: 0x00821540,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4E8EC0.g544",
        ea: 0x00821544,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4E8EC0.g548",
        ea: 0x00821548,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4E8EC0.g54c",
        ea: 0x0082154C,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4E8EC0.g550",
        ea: 0x00821550,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4E8EC0.g554",
        ea: 0x00821554,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4E8EC0.code",
        ea: 0x004E8EC0,
        vals: [2304071510; 7],
    },
    R634LeObs {
        label: "447390.g1",
        ea: 0x00741BA8,
        vals: [0; 7],
    },
    R634LeObs {
        label: "447390.g2",
        ea: 0x007C3D38,
        vals: [1; 7],
    },
    R634LeObs {
        label: "447390.flags",
        ea: 0x008287C0,
        vals: [8; 7],
    },
    R634LeObs {
        label: "447390.flag8",
        ea: 0x008287C8,
        vals: [1; 7],
    },
    R634LeObs {
        label: "447390.code",
        ea: 0x00447390,
        vals: [3850982743; 7],
    },
    R634LeObs {
        label: "457EF0.g1",
        ea: 0x007C3D38,
        vals: [1; 7],
    },
    R634LeObs {
        label: "457EF0.tbl",
        ea: 0x005B0818,
        vals: [6811852; 7],
    },
    R634LeObs {
        label: "457EF0.g838",
        ea: 0x005B0838,
        vals: [0; 7],
    },
    R634LeObs {
        label: "457EF0.xlo",
        ea: 0x00680F68,
        vals: [0; 7],
    },
    R634LeObs {
        label: "457EF0.xhi",
        ea: 0x00680F6C,
        vals: [
            1164967936, 1164967936, 1164967936, 1164967936, 1164967936, 1142947840, 1164967936,
        ],
    },
    R634LeObs {
        label: "457EF0.ylo",
        ea: 0x00680F70,
        vals: [1123024896, 1123024896, 0, 1123024896, 1123024896, 0, 0],
    },
    R634LeObs {
        label: "457EF0.yhi",
        ea: 0x00680F74,
        vals: [
            1157562368, 1157562368, 1158086656, 1157562368, 1157562368, 1139802112, 1158086656,
        ],
    },
    R634LeObs {
        label: "457EF0.cut",
        ea: 0x00680F8C,
        vals: [1065353216; 7],
    },
    R634LeObs {
        label: "457EF0.g20",
        ea: 0x00680F20,
        vals: [
            18422025, 18422025, 526336, 18422025, 18422025, 100925444, 67371520,
        ],
    },
    R634LeObs {
        label: "457EF0.tp",
        ea: 0x0067F2B0,
        vals: [
            6811816, 6811816, 6811816, 6811816, 6811816, 6812616, 6811816,
        ],
    },
    R634LeObs {
        label: "457EF0.fcc",
        ea: 0x0067F0CC,
        vals: [0; 7],
    },
    R634LeObs {
        label: "457EF0.f0",
        ea: 0x0067F0D0,
        vals: [0; 7],
    },
    R634LeObs {
        label: "457EF0.f4",
        ea: 0x0067F0D4,
        vals: [0; 7],
    },
    R634LeObs {
        label: "457EF0.g8000",
        ea: 0x009E8000,
        vals: [
            1898058496, 1934037760, 1934037760, 1934037760, 1934037760, 1931023104, 1931023104,
        ],
    },
    R634LeObs {
        label: "457EF0.code",
        ea: 0x00457EF0,
        vals: [1465274707; 7],
    },
    R634LeObs {
        label: "495210.be4",
        ea: 0x007C4BE4,
        vals: [0; 7],
    },
    R634LeObs {
        label: "495210.be8",
        ea: 0x007C4BE8,
        vals: [558, 0, 0, 668, 673, 0, 0],
    },
    R634LeObs {
        label: "495210.bec",
        ea: 0x007C4BEC,
        vals: [0; 7],
    },
    R634LeObs {
        label: "495210.bf4",
        ea: 0x007C4BF4,
        vals: [0; 7],
    },
    R634LeObs {
        label: "495210.w50c",
        ea: 0x0082650C,
        vals: [1; 7],
    },
    R634LeObs {
        label: "495210.b38",
        ea: 0x00853B38,
        vals: [2, 2, 2, 2, 2, 0, 2],
    },
    R634LeObs {
        label: "495210.b40",
        ea: 0x00853B40,
        vals: [0; 7],
    },
    R634LeObs {
        label: "495210.qec",
        ea: 0x00729CEC,
        vals: [0; 7],
    },
    R634LeObs {
        label: "495210.qf0",
        ea: 0x00729CF0,
        vals: [0; 7],
    },
    R634LeObs {
        label: "495210.qf4",
        ea: 0x00729CF4,
        vals: [0; 7],
    },
    R634LeObs {
        label: "495210.qf8",
        ea: 0x00729CF8,
        vals: [0; 7],
    },
    R634LeObs {
        label: "495210.qfc",
        ea: 0x00729CFC,
        vals: [0; 7],
    },
    R634LeObs {
        label: "495210.q00",
        ea: 0x00729D00,
        vals: [0; 7],
    },
    R634LeObs {
        label: "495210.q38",
        ea: 0x00729D38,
        vals: [0; 7],
    },
    R634LeObs {
        label: "495210.q5c",
        ea: 0x00729D5C,
        vals: [0; 7],
    },
    R634LeObs {
        label: "495210.code",
        ea: 0x00495210,
        vals: [1448235347; 7],
    },
    R634LeObs {
        label: "407180.dlo",
        ea: 0x005911FF,
        vals: [1202590843; 7],
    },
    R634LeObs {
        label: "407180.dhi",
        ea: 0x005911FF,
        vals: [1065646817; 7],
    },
    R634LeObs {
        label: "407180.f3",
        ea: 0x00591207,
        vals: [1077936128; 7],
    },
    R634LeObs {
        label: "407180.elo",
        ea: 0x0059120F,
        vals: [2082200145; 7],
    },
    R634LeObs {
        label: "407180.ehi",
        ea: 0x0059120F,
        vals: [1077596769; 7],
    },
    R634LeObs {
        label: "407180.slo",
        ea: 0x00591217,
        vals: [1431655765; 7],
    },
    R634LeObs {
        label: "407180.shi",
        ea: 0x00591217,
        vals: [1069897045; 7],
    },
    R634LeObs {
        label: "407180.tlo",
        ea: 0x0059121F,
        vals: [858993459; 7],
    },
    R634LeObs {
        label: "407180.thi",
        ea: 0x0059121F,
        vals: [1072902963; 7],
    },
    R634LeObs {
        label: "407180.cnt",
        ea: 0x0065A9D0,
        vals: [1087, 1087, 1087, 1087, 1087, 0, 1087],
    },
    R634LeObs {
        label: "407180.ca0",
        ea: 0x007C4CA0,
        vals: [0; 7],
    },
    R634LeObs {
        label: "407180.cf0",
        ea: 0x007C4CF0,
        vals: [0; 7],
    },
    R634LeObs {
        label: "407180.cb0",
        ea: 0x005CBC30,
        vals: [0; 7],
    },
    R634LeObs {
        label: "407180.cb8",
        ea: 0x005CBC38,
        vals: [0; 7],
    },
    R634LeObs {
        label: "407180.code",
        ea: 0x00407180,
        vals: [1448235347; 7],
    },
    R634LeObs {
        label: "428640.r0a",
        ea: 0x005CED48,
        vals: [996, 913, 935, 975, 959, 0, 4298],
    },
    R634LeObs {
        label: "428640.r0b",
        ea: 0x005CED4C,
        vals: [0, 0, 0, 0, 0, 0, 4294967196],
    },
    R634LeObs {
        label: "428640.r0c",
        ea: 0x005CED50,
        vals: [3094, 4374, 3396, 3759, 4036, 0, 4189],
    },
    R634LeObs {
        label: "428640.r0d",
        ea: 0x005CED54,
        vals: [9150, 5661, 6298, 7592, 9812, 0, 7175],
    },
    R634LeObs {
        label: "428640.r0e",
        ea: 0x005CED58,
        vals: [0; 7],
    },
    R634LeObs {
        label: "428640.r0f",
        ea: 0x005CED5C,
        vals: [0, 0, 1, 1, 1, 0, 0],
    },
    R634LeObs {
        label: "428640.r0g",
        ea: 0x005CED60,
        vals: [336, 352, 380, 361, 428, 0, 398],
    },
    R634LeObs {
        label: "428640.r1a",
        ea: 0x005CED64,
        vals: [955, 1103, 2575, 949, 1253, 0, 989],
    },
    R634LeObs {
        label: "428640.r1b",
        ea: 0x005CED68,
        vals: [0, 4294967196, 4294967196, 0, 4294967196, 0, 0],
    },
    R634LeObs {
        label: "428640.r1c",
        ea: 0x005CED6C,
        vals: [3384, 3508, 4619, 3752, 4440, 0, 3459],
    },
    R634LeObs {
        label: "428640.r1d",
        ea: 0x005CED70,
        vals: [6993, 7817, 6918, 6490, 5682, 0, 7651],
    },
    R634LeObs {
        label: "428640.r1e",
        ea: 0x005CED74,
        vals: [0; 7],
    },
    R634LeObs {
        label: "428640.r1f",
        ea: 0x005CED78,
        vals: [2, 0, 0, 1, 2, 0, 2],
    },
    R634LeObs {
        label: "428640.r1g",
        ea: 0x005CED7C,
        vals: [326, 342, 391, 383, 419, 0, 347],
    },
    R634LeObs {
        label: "428640.r2a",
        ea: 0x005CED80,
        vals: [2419, 925, 3041, 953, 900, 0, 970],
    },
    R634LeObs {
        label: "428640.r2b",
        ea: 0x005CED84,
        vals: [4294967196, 0, 4294967196, 0, 0, 0, 0],
    },
    R634LeObs {
        label: "428640.r2c",
        ea: 0x005CED88,
        vals: [4363, 3474, 3672, 4953, 4529, 0, 3829],
    },
    R634LeObs {
        label: "428640.r2d",
        ea: 0x005CED8C,
        vals: [5450, 5307, 7103, 6795, 5403, 0, 6528],
    },
    R634LeObs {
        label: "428640.r2e",
        ea: 0x005CED90,
        vals: [0; 7],
    },
    R634LeObs {
        label: "428640.r2f",
        ea: 0x005CED94,
        vals: [0, 1, 1, 0, 1, 0, 0],
    },
    R634LeObs {
        label: "428640.r2g",
        ea: 0x005CED98,
        vals: [438, 370, 435, 376, 342, 0, 393],
    },
    R634LeObs {
        label: "428640.r3a",
        ea: 0x005CED9C,
        vals: [4, 4, 4, 3, 3, 0, 4],
    },
    R634LeObs {
        label: "428640.r3b",
        ea: 0x005CEDA0,
        vals: [6695020, 6695020, 6695020, 6695020, 6695020, 0, 6695020],
    },
    R634LeObs {
        label: "428640.r3c",
        ea: 0x005CEDA4,
        vals: [15, 14, 14, 39, 40, 0, 14],
    },
    R634LeObs {
        label: "428640.r3d",
        ea: 0x005CEDA8,
        vals: [225, 196, 196, 1521, 1600, 0, 196],
    },
    R634LeObs {
        label: "428640.r3e",
        ea: 0x005CEDAC,
        vals: [0; 7],
    },
    R634LeObs {
        label: "428640.r3f",
        ea: 0x005CEDB0,
        vals: [0; 7],
    },
    R634LeObs {
        label: "428640.r3g",
        ea: 0x005CEDB4,
        vals: [6697792, 6697792, 6697792, 6697792, 6697792, 0, 6697792],
    },
    R634LeObs {
        label: "428640.tick",
        ea: 0x00853B5C,
        vals: [559, 466, 468, 669, 674, 0, 470],
    },
    R634LeObs {
        label: "428640.seed",
        ea: 0x00853B64,
        vals: [512, 512, 512, 512, 512, 0, 512],
    },
    R634LeObs {
        label: "428640.code",
        ea: 0x00428640,
        vals: [1465274707; 7],
    },
    R634LeObs {
        label: "4959E0.be4",
        ea: 0x007C4BE4,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4959E0.bec",
        ea: 0x007C4BEC,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4959E0.bf4",
        ea: 0x007C4BF4,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4959E0.d6c",
        ea: 0x00825D6C,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4959E0.w50c",
        ea: 0x0082650C,
        vals: [1; 7],
    },
    R634LeObs {
        label: "4959E0.c1c",
        ea: 0x0082651C,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4959E0.b40",
        ea: 0x00853B40,
        vals: [0; 7],
    },
    R634LeObs {
        label: "4959E0.s0",
        ea: 0x00729D78,
        vals: [
            1735289171, 1735289171, 1735289171, 1735289171, 1735289171, 0, 1735289171,
        ],
    },
    R634LeObs {
        label: "4959E0.s1",
        ea: 0x00729D7C,
        vals: [
            1377854828, 1377854828, 1377854828, 1377854828, 1377854828, 0, 1377854828,
        ],
    },
    R634LeObs {
        label: "4959E0.s2",
        ea: 0x00729D80,
        vals: [
            543515489, 543515489, 543515489, 543515489, 543515489, 0, 543515489,
        ],
    },
    R634LeObs {
        label: "4959E0.s3",
        ea: 0x00729D84,
        vals: [
            1632641069, 1632641069, 1632641069, 1632641069, 1632641069, 0, 1632641069,
        ],
    },
    R634LeObs {
        label: "4959E0.sep0",
        ea: 0x0059746B,
        vals: [2108704; 7],
    },
    R634LeObs {
        label: "4959E0.sep1",
        ea: 0x0059747B,
        vals: [2108704; 7],
    },
    R634LeObs {
        label: "4959E0.code",
        ea: 0x004959E0,
        vals: [1448235347; 7],
    },
    R634LeObs {
        label: "5619B4.wc",
        ea: 0x00A12690,
        vals: [1; 7],
    },
    R634LeObs {
        label: "5619B4.wcflag",
        ea: 0x00A126A1,
        vals: [0; 7],
    },
    R634LeObs {
        label: "5619B4.code",
        ea: 0x005619B4,
        vals: [1426478934; 7],
    },
];

pub fn r634le_obs(label: &str) -> [u32; 7] {
    for o in R634LE_OBS {
        if o.label == label {
            return o.vals;
        }
    }
    panic!("unknown observation label: {label}");
}
// ---------------------------------------------------------------------------
// 543640 -- oriented quad / plank draw
// ---------------------------------------------------------------------------

pub fn r634le_543640_width(count: u32, num: u32, den: u32) -> u32 {
    if den == 0 {
        0
    } else {
        count.wrapping_mul(num) / den
    }
}

pub fn r634le_543640_quad(
    cx: f32,
    cy: f32,
    width: f32,
    sin: f32,
    cos: f32,
    sx: f32,
    sy: f32,
    ox: f32,
    oy: f32,
) -> [[f32; 2]; 4] {
    let a = sin * width;
    let b = cos * width;
    [
        [(cx - b) * sx + ox, (cy + a) * sy + oy],
        [(cx + a) * sx + ox, (cy + b) * sy + oy],
        [(cx + b) * sx + ox, (cy - a) * sy + oy],
        [(cx - a) * sx + ox, (cy - b) * sy + oy],
    ]
}

pub fn r634le_543640_argb(v: u8) -> u32 {
    let v = v as u32;
    v | (v << 8) | (v << 16) | (v << 24)
}

pub fn r634le_543640_clip(
    x: i32,
    y: i32,
    z: i32,
    xlo: i32,
    xhi: i32,
    ylo: i32,
    yhi: i32,
    zmax: i32,
) -> u8 {
    if z < 0 || z >= zmax {
        return 16;
    }
    let mut f = 0u8;
    if y < 0 || y < ylo {
        f |= 8;
    } else if y > yhi {
        f |= 4;
    }
    if x < 0 || x < xlo {
        f |= 1;
    } else if x > xhi {
        f |= 2;
    }
    f
}

pub fn r634le_543640_row_active(total: u32) -> bool {
    total != 0
}

// ---------------------------------------------------------------------------
// 535B40 -- HUD sprite quad from 8ACECA[5 * index]
// ---------------------------------------------------------------------------

pub fn r634le_535b40_active(index: i32, mode: u32) -> bool {
    index >= 0 && mode == 0
}

pub fn r634le_535b40_pos_valid(pos_hi: i32) -> bool {
    pos_hi != -1
}

pub fn r634le_535b40_origin(center: i32, bias: i32, width: i32) -> i32 {
    center + bias - 32 * width / 2
}

pub fn r634le_535b40_depth(center: i32, h: i32) -> f64 {
    -(h as f64) * 32.0 * 0.5 + center as f64
}

/// Eight floats written to 5C2EBC..5C2F20, in dump order:
/// (left,top,neg), (left,top,pos), (right,top,neg), (right,top,pos),
/// (right,bottom,neg), (right,bottom,pos), (left,bottom,neg), (left,bottom,pos).
pub fn r634le_535b40_vertices(
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
    scale: f64,
    neg_bias: i32,
    pos_bias: i32,
) -> [f32; 8] {
    let n = neg_bias as f64;
    let p = pos_bias as f64;
    [
        (left * scale + n - top * scale) as f32,
        (left * scale + p + top * scale) as f32,
        (right * scale + n - top * scale) as f32,
        (right * scale + p + top * scale) as f32,
        (right * scale + n - bottom * scale) as f32,
        (right * scale + p + bottom * scale) as f32,
        (left * scale + n - bottom * scale) as f32,
        (left * scale + p + bottom * scale) as f32,
    ]
}

/// 16 is the reciprocal-depth reject: `flt_5C2EC8 < 0.0 || bits >= dword_680F94`
/// (680F94 is 1.0f = 0x3F800000; 5C2EC8 comes from 5C2EB8, i.e. the vertex w/rhw bits).
/// The y/x bound tests below use `flt_5C2EC0` / `flt_5C2EBC`. (The earlier transcription
/// compared y against the 1.0f threshold; fixed Round 636 from 00535B40_sub_535B40.c:57.)
pub fn r634le_535b40_clip(
    x: i32,
    y: i32,
    xlo: i32,
    xhi: i32,
    ylo: i32,
    yhi: i32,
    inv_z_bits: i32,
    inv_z_max_bits: i32,
) -> u8 {
    if inv_z_bits < 0 || inv_z_bits >= inv_z_max_bits {
        return 16;
    }
    let mut f = 0u8;
    if y < 0 || y < ylo {
        f |= 8;
    } else if y > yhi {
        f |= 4;
    }
    if x < 0 || x < xlo {
        f |= 1;
    } else if x > xhi {
        f |= 2;
    }
    f
}

pub fn r634le_535b40_focus_alpha(classic: bool, selected: bool) -> u32 {
    if classic {
        if selected {
            0xC000
        } else {
            0x3FFF
        }
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 52EDB0 -- list navigation widget
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R634LeNav {
    None,
    Accept,
    Prev,
    Next,
    PagePrev,
    PageNext,
    Restore,
}

pub fn r634le_52edb0_action(key: u16) -> R634LeNav {
    match key {
        13 | 27 => R634LeNav::Accept,
        0x4800 | 0x4B00 => R634LeNav::Prev,
        0x5000 => R634LeNav::Next,
        0x4900 => R634LeNav::PagePrev,
        0x4D00 => R634LeNav::PageNext,
        0x5100 => R634LeNav::Restore,
        _ => R634LeNav::None,
    }
}

pub fn r634le_52edb0_clamp(v: i32, n: i32) -> i32 {
    if n <= 0 {
        0
    } else if v < 0 {
        0
    } else if v > n - 1 {
        n - 1
    } else {
        v
    }
}

pub fn r634le_52edb0_step(action: R634LeNav, cursor: i32, page: i32, n: i32, saved: i32) -> i32 {
    match action {
        R634LeNav::Prev => r634le_52edb0_clamp(cursor - 1, n),
        R634LeNav::Next => r634le_52edb0_clamp(cursor + 1, n),
        R634LeNav::PagePrev => r634le_52edb0_clamp(cursor - page, n),
        R634LeNav::PageNext => r634le_52edb0_clamp(cursor + page, n),
        R634LeNav::Restore => r634le_52edb0_clamp(saved, n),
        _ => cursor,
    }
}

pub fn r634le_52edb0_row_y(a38_hi: i32, a40_hi: i32, a98_hi: i32, cursor: i32, start: i32) -> i32 {
    a40_hi / 2 + a38_hi + a98_hi * (cursor - start)
}

// ---------------------------------------------------------------------------
// 4C45C0 -- race setup slot plan
// ---------------------------------------------------------------------------

pub fn r634le_4c45c0_slots(mode: u32) -> (u32, u32) {
    match mode {
        0 => (1, 1),
        1 => (2, 2),
        2..=4 => (0, 8),
        _ => (0, 0),
    }
}

pub fn r634le_4c45c0_class_layout(cls: u32) -> (u32, u32, u32) {
    match cls {
        0 => (1, 1, 0),
        1 => (2, 1, 0),
        2 => (2, 1, 1),
        _ => (0, 0, 0),
    }
}

pub fn r634le_4c45c0_table_index(cls: u32, mode: u32) -> usize {
    49 * cls as usize + 7 * mode as usize
}

pub fn r634le_4c45c0_leftover(total: u32) -> i32 {
    8 - total as i32
}

pub fn r634le_4c45c0_total(selected: u32, extra: u32) -> u32 {
    selected + extra
}

// ---------------------------------------------------------------------------
// 483A20 -- race results panel layout
// ---------------------------------------------------------------------------

pub fn r634le_483a20_clamp_sel(a12: i32, a10: u32) -> u32 {
    if a12 < 0 {
        0
    } else {
        (a12 as u32).min(a10.saturating_sub(1))
    }
}

pub fn r634le_483a20_clamp_scale(a13: i32, a10: u32) -> u32 {
    (a13.clamp(0, 10) as u32).min(a10)
}

pub fn r634le_483a20_mid(a: f64, b: f64) -> f64 {
    a + (b - a) * 0.5
}

pub fn r634le_483a20_visible(a10: u32, v16: u32, v15: u32) -> u32 {
    if v16 > a10 {
        0
    } else {
        (a10 - v16).min(v15)
    }
}

pub fn r634le_483a20_title_y(y: f64) -> f64 {
    y - 30.0 - 42.0
}

pub fn r634le_483a20_title2_y(y: f64) -> f64 {
    r634le_483a20_title_y(y) - 17.0
}

pub fn r634le_483a20_name_y(y: f64) -> f64 {
    r634le_483a20_title_y(y) + 15.0
}

pub fn r634le_483a20_bottom_y(y: f64) -> f64 {
    r634le_483a20_name_y(y) - 15.0 - 140.0
}

pub fn r634le_483a20_footer_y(y: f64) -> f64 {
    y - 120.0
}

pub fn r634le_483a20_row_step(count: u32) -> f64 {
    15.0 * count as f64
}

pub fn r634le_483a20_panel_width(raw: f32) -> f32 {
    raw.min(240.0) + 30.0
}

pub fn r634le_483a20_frame() -> (u32, u32) {
    (640, 480)
}

// ---------------------------------------------------------------------------
// 45B4C0 -- car-car contact response
// ---------------------------------------------------------------------------

pub fn r634le_45b4c0_contacts(a5: u8, b5: u8) -> (u32, u32) {
    if a5 != 0 && b5 != 0 {
        (0, 0)
    } else {
        (a5 as u32, b5 as u32)
    }
}

pub fn r634le_45b4c0_air_lift(z: f32, grounded_word: u16) -> f32 {
    if grounded_word == 0 {
        z + f32::from_bits(0xBE9C_F5C3)
    } else {
        z
    }
}

pub fn r634le_45b4c0_turn(angle: f32) -> f32 {
    angle * f32::from_bits(0x40C9_0FDB)
}

pub fn r634le_45b4c0_inv_mass(a: f32, b: f32) -> f32 {
    1.0 / (a + b)
}

// ---------------------------------------------------------------------------
// 437770 -- per-racer AI route loop
// ---------------------------------------------------------------------------

pub fn r634le_437770_active(cf8: u32, racer_kind: u32) -> bool {
    cf8 != 0 && racer_kind != 1
}

pub fn r634le_437770_in_range(radius_sq: f32, dist_sq: f32) -> bool {
    radius_sq >= dist_sq
}

pub fn r634le_437770_bump(cur: u32, n: u32) -> u32 {
    (cur + 32 * n + 31) & !31
}

pub fn r634le_437770_overflow(cur: u32, base: u32, cap: u32) -> bool {
    cur.wrapping_sub(base) > cap
}

pub fn r634le_437770_uses_lane10(cf8: u32, cfc: u32) -> bool {
    cf8 == 0 && cfc == 0
}

pub fn r634le_437770_lane6(v50: u32) -> bool {
    v50 == 4
}

pub fn r634le_437770_force_zero(first_kind: u32, sel: i32) -> i32 {
    if first_kind == 1 {
        0
    } else {
        sel
    }
}

pub fn r634le_437770_flush(sel: i32, acc: u32) -> bool {
    sel == 2 || acc > 400
}

// ---------------------------------------------------------------------------
// 421D80 -- speed / needle piecewise curve
// ---------------------------------------------------------------------------

pub fn r634le_421d80_find(knots: &[[i32; 7]], t: i32) -> Option<usize> {
    for (idx, k) in knots.iter().enumerate() {
        if k[0] <= -1 {
            return None;
        }
        if t >= k[0] && t <= k[3] {
            return Some(idx);
        }
    }
    None
}

pub fn r634le_421d80_curve(t: i32, k: [i32; 4], v6: i32) -> i32 {
    let (k0, k1, k2, k3) = (k[0], k[1], k[2], k[3]);
    if t >= k1 {
        if t <= k2 {
            v6
        } else {
            (k3 - t) * v6 / (k3 - k2)
        }
    } else {
        (t - k0) * v6 / (k1 - k0)
    }
}

pub fn r634le_421d80_invert(value: i32, invert: u32) -> i32 {
    if invert != 0 {
        -value
    } else {
        value
    }
}

pub fn r634le_421d80_classic_alpha(mode: u32, a4: u32) -> u32 {
    if mode == 1 {
        if a4 != 0 {
            0xC000
        } else {
            0x3FFF
        }
    } else {
        0
    }
}

pub fn r634le_421d80_shade(v4: i32) -> i16 {
    ((v4 as i16) << 8).wrapping_sub(16128)
}

// ---------------------------------------------------------------------------
// 4AAC80 -- audio-test row draw
// ---------------------------------------------------------------------------

pub const R634LE_4AAC80_COLORS: [u32; 8] = [
    0xFF0B_5BC8,
    0xFF34_F9D5,
    0xFFD5_9428,
    0xFF5A_BEFF,
    0xFFFF_FFFF,
    0xFF00_4A96,
    0xFF1A_7C6B,
    0xFFFF_E440,
];

pub fn r634le_4aac80_color(index: u32) -> u32 {
    if index < 8 {
        R634LE_4AAC80_COLORS[index as usize]
    } else {
        index
    }
}

pub fn r634le_4aac80_forced(flags: u32, base: u32) -> u32 {
    if flags & 1 != 0 {
        0xFF90_8080
    } else {
        base
    }
}

pub fn r634le_4aac80_font_kind(v: u16) -> u32 {
    match v {
        0 => 0,
        1 => 4,
        2 => 5,
        _ => 0,
    }
}

pub fn r634le_4aac80_step(now: i32, prev: i32) -> i32 {
    (now - prev).clamp(2, 10)
}

pub fn r634le_4aac80_alpha(alpha: u32, base: u32) -> u32 {
    ((alpha & 0xFF) << 24) | (base & 0x00FF_FFFF)
}

pub fn r634le_4aac80_counter(counter_hi: u32, live: bool, now: i32, prev: i32, react: bool) -> i32 {
    if counter_hi >= 1000 || !live {
        1000
    } else {
        let delta = r634le_4aac80_step(now, prev);
        if react {
            counter_hi as i32 + delta / 2
        } else {
            counter_hi as i32
        }
    }
}

// ---------------------------------------------------------------------------
// 500F20 -- tire / steer integration
// ---------------------------------------------------------------------------

pub fn r634le_500f20_progress(cur: u32, slot: u32) -> u32 {
    let inc = match slot {
        1 => 3,
        2 => 4,
        _ => 1,
    };
    (cur + inc).min(384)
}

pub fn r634le_500f20_gain(boost_byte: u8) -> f32 {
    if boost_byte != 0 {
        4.0
    } else {
        2.0
    }
}

pub fn r634le_500f20_clamp_mag(v: f32, lim: f32) -> f32 {
    if v >= 0.0 {
        v.min(lim)
    } else {
        v.max(-lim)
    }
}

pub fn r634le_500f20_abs_half(v: f32) -> f32 {
    v.abs() * 0.5
}

pub fn r634le_500f20_gain_mul(v: f32, boost_byte: u8) -> f32 {
    v * r634le_500f20_gain(boost_byte)
}

pub fn r634le_500f20_dash(tick: u32) -> u32 {
    if tick % 4 == 0 {
        0x4040_0000
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 4AE8F0 -- list widget
// ---------------------------------------------------------------------------

pub fn r634le_4ae8f0_clamp(v: i32, n: i32) -> i32 {
    if n <= 0 {
        0
    } else if v < 0 {
        0
    } else if v > n - 1 {
        n - 1
    } else {
        v
    }
}

pub fn r634le_4ae8f0_open_key(key: u16) -> bool {
    key == 13 || key == 0x4D00
}

pub fn r634le_4ae8f0_close_key(key: u16) -> bool {
    key == 27 || key == 13
}

pub fn r634le_4ae8f0_step(
    key: u16,
    opened: bool,
    cursor: i32,
    page: i32,
    n: i32,
    saved: i32,
) -> i32 {
    if !opened {
        return cursor;
    }
    let v = match key {
        0x4800 | 0x4B00 => cursor - 1,
        0x5000 => cursor + 1,
        0x4900 => cursor - page,
        0x4D00 => cursor + page,
        0x5100 => saved,
        _ => cursor,
    };
    r634le_4ae8f0_clamp(v, n)
}

pub fn r634le_4ae8f0_row_y(row: i32, page: i32, base: i32) -> i32 {
    16 * (row - page) + base + 15
}

// ---------------------------------------------------------------------------
// 498BC0 -- HUD table / button kind switch
// ---------------------------------------------------------------------------

pub const R634LE_498BC0_KINDS: [u32; 4] = [3, 5, 5, 0x037D_02FF];
pub const R634LE_498BC0_WIDTH: i32 = 562;

pub fn r634le_498bc0_mode(a1: u32, a2: u32) -> u32 {
    match a1 {
        1 => match a2 {
            0 => 180,
            1 => 120,
            2 => 100,
            _ => 0,
        },
        2 => 8,
        3 => 3,
        4 => 30,
        8 => 0,
        _ => 0,
    }
}

pub fn r634le_498bc0_is_wide(idx: u32) -> bool {
    idx < 4 && R634LE_498BC0_KINDS[idx as usize] == 5
}

pub fn r634le_498bc0_selected(sel: u32, item: u32, mode: u32) -> bool {
    sel == item || (mode == 1 && item == 1)
}

pub fn r634le_498bc0_color(alt: bool, hot: bool) -> u32 {
    if alt {
        0xFF00_4A96
    } else if hot {
        0xFFFF_FFFF
    } else {
        0xFF34_F9D5
    }
}

pub fn r634le_498bc0_count_sum(d408: u32, d404: u32) -> u32 {
    d408.wrapping_add(d404)
}

// ---------------------------------------------------------------------------
// 4BBC50 -- lap timer text and bars
// ---------------------------------------------------------------------------

pub fn r634le_4bbc50_color(a2: u32) -> u32 {
    if a2 == 0 {
        0xFF34_F9D5
    } else {
        0xFFFF_FFFF
    }
}

pub fn r634le_4bbc50_bar_color(alpha: u32, color: u32) -> u32 {
    ((alpha & 0xFF) << 24) | (color & 0x00FF_FFFF)
}

pub fn r634le_4bbc50_centi(seconds: f32) -> i32 {
    let q = (seconds / 0.01).floor() * 0.01 * 100.0;
    (q + if q >= 0.0 { 0.005 } else { -0.005 }) as i32
}

pub fn r634le_4bbc50_format(a: i32, b: i32) -> String {
    format!("({:02}%, {:02}%)", a, b)
}

pub fn r634le_4bbc50_fastpath(flags: u32) -> bool {
    flags & 1 == 0
}

pub fn r634le_4bbc50_pitch(row: u32) -> u32 {
    5 * row
}

// ---------------------------------------------------------------------------
// 48A170 -- race results row list
// ---------------------------------------------------------------------------

pub fn r634le_48a170_visible(start: i32, limit: i32, count: i32) -> i32 {
    if start >= count {
        0
    } else {
        (count - start).min(limit)
    }
}

pub fn r634le_48a170_highlight(kind: u32, i: i32, offset: i32, sel: i32) -> bool {
    (kind == 1 || kind == 2) && i + offset == sel
}

pub fn r634le_48a170_more(marker: u16, limit: i32, count: i32) -> bool {
    marker != 0 || limit < count
}

pub fn r634le_48a170_color(more: bool) -> u32 {
    if more {
        0xFF08_49BD
    } else {
        0xFF50_5050
    }
}

pub fn r634le_48a170_progress(a10: i32, current: i32, span: i32) -> f32 {
    (current - (a10 >> 16)) as f32 / span as f32
}

pub fn r634le_48a170_advance(y: i32, height: i32) -> i32 {
    y + height
}

// ---------------------------------------------------------------------------
// 41BD90 -- standings row bands and class tables
// ---------------------------------------------------------------------------

pub const R634LE_41BD90_CLASS0: [[u16; 8]; 2] = [
    [0x4, 0x8, 0, 0, 0x20, 0x30, 0x40, 0x40],
    [0x23, 0x40, 1, 1, 0x21, 0x31, 0x41, 0x41],
];
pub const R634LE_41BD90_CLASS11: [[u16; 8]; 2] = [
    [0, 7, 0x43, 0x63, 0x43, 0x63, 0xFFFF, 0xFFFF],
    [8, 0x10, 0x42, 0x62, 0x42, 0x62, 0xFFFF, 0xFFFF],
];

pub fn r634le_41bd90_band(rank: i32, flag: u32) -> u8 {
    if flag == 1 {
        if rank > 500 {
            9
        } else if rank > 375 {
            8
        } else if rank > 250 {
            7
        } else if rank > 125 {
            6
        } else {
            1
        }
    } else if rank > 402 {
        5
    } else if rank > 301 {
        4
    } else if rank > 201 {
        3
    } else if rank > 100 {
        2
    } else {
        1
    }
}

pub fn r634le_41bd90_range(w: &[u16; 8]) -> (i16, i16) {
    (w[0] as i16, w[1] as i16)
}

pub fn r634le_41bd90_label(mode: u8, odd: bool, w: &[u16; 8]) -> u16 {
    match mode {
        0 => {
            if odd {
                w[2]
            } else {
                w[3]
            }
        }
        1 => {
            if odd {
                w[4]
            } else {
                w[5]
            }
        }
        2 => {
            if w[6] == 0xFFFF {
                if odd {
                    w[4]
                } else {
                    w[5]
                }
            } else if odd {
                w[6]
            } else {
                w[7]
            }
        }
        _ => 0,
    }
}

pub fn r634le_41bd90_clear_short_spans(flags: &mut [u8], start: usize, end: usize, limit: usize) {
    if flags.is_empty() || end < start || end - start >= limit {
        return;
    }
    let hi = end.min(flags.len() - 1);
    if start <= hi {
        for f in &mut flags[start..=hi] {
            *f &= !2;
        }
    }
}

pub fn r634le_41bd90_remap_needed(word: i16) -> bool {
    word > 0
}

// ---------------------------------------------------------------------------
// 4D7770 -- race HUD standings column
// ---------------------------------------------------------------------------

pub fn r634le_4d7770_text_color(kind: i32) -> u32 {
    match kind {
        4 | 5 => 0xFFC0_C0C0,
        6 | 7 => 0x9FFA_FA00,
        _ => 0xFF50_5050,
    }
}

pub fn r634le_4d7770_shift(mode: u32, arg: u32, scale: u32) -> f32 {
    if mode == 1 && arg == 1 {
        scale as f32 * 0.5
    } else {
        0.0
    }
}

pub fn r634le_4d7770_y_step(value: f32, mul: f32) -> f32 {
    value * mul
}

pub fn r634le_4d7770_slot_x(slot: u32) -> u32 {
    slot * 4
}

pub fn r634le_4d7770_cap(alpha: u32, color: u32) -> u32 {
    if alpha < 255 {
        ((alpha << 24) | (color & 0x00FF_FFFF)) & 0xFFFF_FFFF
    } else {
        color
    }
}

// ---------------------------------------------------------------------------
// 4E8EC0 -- loading screen loop
// ---------------------------------------------------------------------------

pub fn r634le_4e8ec0_centered(total: i32, content: i32, half_anchor: bool) -> i32 {
    if half_anchor {
        total / 2 - content
    } else {
        (total - content) / 2
    }
}

pub fn r634le_4e8ec0_tiles(width: i32, height: i32) -> u32 {
    let steps = |v: i32| -> u32 {
        if v <= 0 {
            0
        } else {
            ((v - 1) / 16 + 1) as u32
        }
    };
    steps(width) * steps(height)
}

pub fn r634le_4e8ec0_accum(pos: u32, frac: u32, step: u32) -> (u32, u32) {
    let sum = frac + step;
    (pos + (sum >> 16), sum & 0xFFFF)
}

pub fn r634le_4e8ec0_magic_end(w: u32) -> bool {
    w == 0x6544_414D
}

pub fn r634le_4e8ec0_magic_break(w: u32) -> bool {
    w == 0x6B44_414D
}

pub fn r634le_4e8ec0_fast_skip(dt: u32) -> bool {
    dt < 133
}

pub fn r634le_4e8ec0_page_break(dt: u32) -> bool {
    dt < 67
}

// ---------------------------------------------------------------------------
// 447390 -- car shadow / sprite submission plan
// ---------------------------------------------------------------------------

pub fn r634le_447390_bias(g38: u32, g1: u32) -> u32 {
    if g38 != 0 {
        g1
    } else {
        0
    }
}

pub fn r634le_447390_zero_phase(a12: u32, flags: u32) -> bool {
    a12 != 0 || flags & 1 == 0
}

pub fn r634le_447390_submissions(a12: u32, flags: u32, flag8: u32) -> u32 {
    let mut n = if r634le_447390_zero_phase(a12, flags) {
        4
    } else {
        0
    };
    n += 2;
    n += 2;
    if flag8 != 0 {
        n += 2;
    }
    n += 4;
    n += 1;
    if a12 == 0 {
        n += 1;
    }
    n
}

// ---------------------------------------------------------------------------
// 457EF0 -- traffic sprite transform
// ---------------------------------------------------------------------------

pub fn r634le_457ef0_active(a80: u32, flags7: u8) -> bool {
    a80 != 0 && flags7 & 0x40 != 0
}

pub fn r634le_457ef0_split(mask: u8) -> bool {
    mask & 0x10 != 0
}

pub fn r634le_457ef0_flag(x: f32, y: f32, xlo: f32, xhi: f32, ylo: f32, yhi: f32) -> u8 {
    let mut f = 0u8;
    if y >= ylo {
        if y > yhi {
            f |= 4;
        }
    } else {
        f |= 8;
    }
    if x >= xlo {
        if x > xhi {
            f |= 2;
        }
    } else {
        f |= 1;
    }
    f
}

pub fn r634le_457ef0_interp(az: f32, bz: f32, cut: f32) -> f32 {
    (bz - cut) / (bz - az)
}

pub fn r634le_457ef0_blend(a: f32, b: f32, t: f32) -> f32 {
    b - (b - a) * t
}

pub fn r634le_457ef0_w(v: f32, z: f32) -> f32 {
    v / z
}

pub fn r634le_457ef0_inv(z: f32) -> f32 {
    1.0 / z
}

pub fn r634le_457ef0_cull(v: [f32; 3]) -> bool {
    v.iter().any(|x| x.is_nan())
}

pub fn r634le_457ef0_quad_count(vertices: i32) -> i32 {
    if vertices < 3 {
        -1
    } else {
        vertices
    }
}

pub fn r634le_457ef0_clipped_flag() -> u8 {
    16
}

// ---------------------------------------------------------------------------
// 495210 -- pause menu button plan
// ---------------------------------------------------------------------------

pub fn r634le_495210_index(bf4: u32) -> u32 {
    match bf4 {
        1 => 270,
        2 => 271,
        _ => 817,
    }
}

pub fn r634le_495210_rows(mode: u32, word50c: u32, be4: u32, bf4: u32, b40: u32, be8: u32) -> u32 {
    if be4 >= 2 {
        if b40 != 0 {
            if bf4 == 4 {
                3
            } else {
                4
            }
        } else {
            3
        }
    } else if mode > 1 && word50c == 0 {
        3
    } else if mode > 1 && word50c != 0 {
        4
    } else if bf4 == 4 {
        3
    } else if be8 != 0 && mode <= 1 {
        5
    } else {
        4
    }
}

// ---------------------------------------------------------------------------
// 4959E0 -- pause menu setup
// ---------------------------------------------------------------------------

pub fn r634le_4959e0_save_enabled(mode: u32, be4: u32, bf4: u32) -> bool {
    mode <= 1 && be4 == 0 && (bf4 == 1 || bf4 == 2)
}

pub fn r634le_4959e0_replay_enabled(sub_513030: bool) -> bool {
    !sub_513030
}

pub fn r634le_4959e0_restart_disabled(
    mode: u32,
    word50c: u32,
    c1c: u32,
    be4: u32,
    b40: u32,
    bf4: u32,
) -> bool {
    (mode > 1 && (word50c == 0 || c1c == 2)) || (be4 != 0 && b40 == 0) || bf4 == 4
}

/// which: 0 = HUD, 1 = HUD_P1, 2 = HUD_P2. Returns whether the item is shown.
pub fn r634le_4959e0_visible(mode: u32, which: u8) -> bool {
    if mode == 1 {
        which != 0
    } else {
        which == 0
    }
}

pub fn r634le_4959e0_controls_enabled(mode: u32, v89: i32) -> bool {
    mode == 1 && v89 < 640
}

pub fn r634le_4959e0_flag(old: u8, enable: bool, bit: u8) -> u8 {
    if enable {
        old | bit
    } else {
        old & !bit
    }
}

pub fn r634le_4959e0_title(base: &str, suffix: &str) -> String {
    format!("{base} - {suffix}")
}

// ---------------------------------------------------------------------------
// 5619B4 -- format engine
// ---------------------------------------------------------------------------

pub fn r634le_5619b4_is_conv(c: u8) -> bool {
    matches!(
        c,
        b'C' | b'S' | b'c' | b'd' | b'i' | b'o' | b'p' | b's' | b'u' | b'x' | b'X'
    )
}

pub fn r634le_5619b4_radix(c: u8) -> u32 {
    match c {
        b'o' => 8,
        b'x' | b'X' | b'p' => 16,
        _ => 10,
    }
}

pub fn r634le_5619b4_sign(neg: bool, plus: bool, space: bool) -> Option<u8> {
    if neg {
        Some(b'-')
    } else if plus {
        Some(b'+')
    } else if space {
        Some(b' ')
    } else {
        None
    }
}

pub fn r634le_5619b4_alt_prefix(c: u8, alt: bool, nonzero: bool) -> &'static str {
    match c {
        b'x' if alt && nonzero => "0x",
        b'X' if alt && nonzero => "0X",
        b'o' if alt => "0",
        _ => "",
    }
}

pub fn r634le_5619b4_hex_upper(c: u8) -> bool {
    c == b'X'
}

pub fn r634le_5619b4_wide(c: u8) -> bool {
    c == b'C'
}

pub fn r634le_5619b4_width_ok(got: u32, width: i32) -> u32 {
    if width >= 0 && got as i32 > width {
        width as u32
    } else {
        got
    }
}
// ---------------------------------------------------------------------------
// 407180 -- speedometer / tachometer needle geometry
// ---------------------------------------------------------------------------

pub fn r634le_407180_span(chord: f32, a204: u32) -> i32 {
    let mut v = chord * 0.01_f32;
    if a204 == 0 {
        v += 3.0_f32;
    }
    (v * 26.8218_f32 * (1.0_f32 / 6.0_f32)) as i32
}

pub fn r634le_407180_sign(cf0: u32, flag1449: u8) -> i32 {
    if cf0 != (((flag1449 & 2) == 0) as u32) {
        -1
    } else {
        1
    }
}

pub fn r634le_407180_half(span: i32, dir: i32) -> i32 {
    if dir < 0 {
        -span / 2
    } else {
        span / 2
    }
}

pub fn r634le_407180_wrap(pos: i32, limit: i32) -> i32 {
    if pos < 0 {
        pos + limit
    } else if pos >= limit {
        pos - limit
    } else {
        pos
    }
}

// ---------------------------------------------------------------------------
// 428640 -- engine stumble table
// ---------------------------------------------------------------------------

pub const R634LE_428640_STRIDE: usize = 7;

pub fn r634le_428640_output(total: i32, rpm_window: i32) -> i32 {
    127 * total / (rpm_window + 2000)
}

pub fn r634le_428640_decay(sum: i32, slope: i32) -> i32 {
    if sum < 1000 && slope <= 0 {
        0
    } else {
        slope
    }
}

pub fn r634le_428640_trigger(sum: i32, high: i32, slope: i32) -> bool {
    sum > high && slope > 0
}

pub fn r634le_428640_init_cooldown(rand: u32, seed: u32) -> i32 {
    (rand % 124) as i32 + seed as i32 - 192
}

pub fn r634le_428640_init_span(rand: u32, i: u32) -> i32 {
    ((rand & 7) as i32 + 4) * i as i32 + 6
}

pub fn r634le_428640_new_high(rand: u32, rpm: i32) -> i32 {
    (rand % 3000) as i32 + rpm - 2000
}
#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        r634le_obs(label)
    }

    fn f32_obs(label: &str) -> f32 {
        f32::from_bits(obs(label)[0])
    }

    fn f64_from(dlo: [u32; 7], dhi: [u32; 7]) -> f64 {
        f64::from_bits(((dhi[0] as u64) << 32) | dlo[0] as u64)
    }

    #[test]
    fn r634le_function_table() {
        assert_eq!(R634LE_FUNCS.len(), 24);
        let total: usize = R634LE_FUNCS.iter().map(|f| f.size as usize).sum();
        assert_eq!(total, 34943);
        for f in R634LE_FUNCS {
            assert!(f.sha256.len() == 64);
            assert!(f.fnv64 != 0);
            assert!(!f.semantic.is_empty());
            assert!(!f.test.is_empty());
            let prefix = f.name.trim_start_matches("sub_");
            assert!(R634LE_OBS.iter().any(|o| o.label.starts_with(prefix)));
        }
        assert_eq!(R634LE_DUMPS.len(), 7);
        assert_eq!(R634LE_OBS.len(), 327);
        for o in R634LE_OBS {
            assert_eq!(o.vals.len(), 7);
        }
        let mut sorted: Vec<&str> = R634LE_FUNCS.iter().map(|f| f.name).collect();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), 24);
    }

    #[test]
    fn r634le_543640_quad_test() {
        assert_eq!(obs("543640.count"), [0; 7]);
        assert_eq!(obs("543640.num"), [0; 7]);
        assert_eq!(obs("543640.den"), [0; 7]);
        assert_eq!(obs("543640.mode"), [0; 7]);
        assert_eq!(obs("543640.xlo"), [0; 7]);
        assert_eq!(obs("543640.zmax"), [0x3F80_0000; 7]);
        assert_eq!(obs("543640.sx")[2], 3_282_236_624);
        assert_eq!(obs("543640.sx")[5], 1_141_543_023);
        assert_eq!(obs("543640.sy")[2], 3_282_236_624);
        assert_eq!(obs("543640.xhi")[5], 1_142_947_840);
        assert_eq!(obs("543640.oy")[5], 1_131_413_504);
        assert!(!r634le_543640_row_active(0));
        assert!(r634le_543640_row_active(1));
        assert_eq!(r634le_543640_width(7, 3, 2), 10);
        assert_eq!(r634le_543640_width(7, 3, 0), 0);
        assert_eq!(r634le_543640_argb(0x2A), 0x2A2A_2A2A);
        let q = r634le_543640_quad(10.0, 20.0, 2.0, 0.6, 0.8, 1.0, 1.0, 0.0, 0.0);
        assert_eq!(q, [[8.4, 21.2], [11.2, 21.6], [11.6, 18.8], [8.8, 18.4]]);
        assert_eq!(r634le_543640_clip(5, 5, 0, 0, 10, 0, 10, 100), 0);
        assert_eq!(r634le_543640_clip(-1, 5, 0, 0, 10, 0, 10, 100), 1);
        assert_eq!(r634le_543640_clip(11, 5, 0, 0, 10, 0, 10, 100), 2);
        assert_eq!(r634le_543640_clip(5, -1, 0, 0, 10, 0, 10, 100), 8);
        assert_eq!(r634le_543640_clip(5, 11, 0, 0, 10, 0, 10, 100), 4);
        assert_eq!(r634le_543640_clip(5, 5, 100, 0, 10, 0, 10, 100), 16);
    }

    #[test]
    fn r634le_535b40_quad() {
        assert_eq!(obs("535B40.mode")[0], 1);
        assert_eq!(obs("535B40.mode")[5], 0);
        assert_eq!(obs("535B40.anglo"), [0x16C1_6C16; 7]);
        assert_eq!(obs("535B40.anghi"), [0x3F66_C16C; 7]);
        assert_eq!(obs("535B40.rad"), [0x4200_0000; 7]);
        assert_eq!(obs("535B40.half"), [0x3F00_0000; 7]);
        assert_eq!(obs("535B40.gain"), [0x3F7F_FF00; 7]);
        assert_eq!(obs("535B40.gain2"), [0x3780_0080; 7]);
        assert_eq!(obs("535B40.recw"), [0; 7]);
        assert_eq!(obs("535B40.rech"), [0; 7]);
        assert_eq!(obs("535B40.recpos"), [0xFFFF_0000; 7]);
        assert!(r634le_535b40_active(0, 0));
        assert!(!r634le_535b40_active(0, 1));
        assert!(!r634le_535b40_active(-1, 0));
        assert!(!r634le_535b40_pos_valid(-1));
        assert!(r634le_535b40_pos_valid(0));
        assert_eq!(r634le_535b40_origin(100, 50, 4), 86);
        assert_eq!(r634le_535b40_depth(10, 2), -22.0);
        let v = r634le_535b40_vertices(1.0, 2.0, 3.0, 4.0, 2.0, 100, 200);
        assert_eq!(v, [96.0, 208.0, 98.0, 210.0, 96.0, 212.0, 94.0, 210.0]);
        // 5C2EB8 = 0x37800080 (2^-16) passes the 680F94 (1.0f = 0x3F800000) gate 7/7 dumps.
        let w = 0x3780_0080i32;
        let wmax = 0x3F80_0000i32;
        assert_eq!(r634le_535b40_clip(5, 50, 0, 100, 10, 90, w, wmax), 0);
        assert_eq!(r634le_535b40_clip(-1, 50, 0, 100, 10, 90, w, wmax), 1);
        assert_eq!(r634le_535b40_clip(101, 50, 0, 100, 10, 90, w, wmax), 2);
        assert_eq!(r634le_535b40_clip(5, 5, 0, 100, 10, 90, w, wmax), 8);
        assert_eq!(r634le_535b40_clip(5, 91, 0, 100, 10, 90, w, wmax), 4);
        // The 16 reject is the reciprocal-depth gate, not a y bound.
        assert_eq!(r634le_535b40_clip(5, 50, 0, 100, 10, 90, 0x3F80_0000, wmax), 16);
        assert_eq!(r634le_535b40_clip(5, 50, 0, 100, 10, 90, 0x4000_0000, wmax), 16);
        assert_eq!(r634le_535b40_clip(5, 50, 0, 100, 10, 90, -1, wmax), 16);
        assert_eq!(r634le_535b40_clip(5, 50, 0, 100, 10, 90, 0x3F7F_FFFF, wmax), 0);
        // y/x negative sign check (flt < 0.0) comes before the bound comparisons.
        assert_eq!(r634le_535b40_clip(5, -1, 0, 100, 10, 90, w, wmax), 8);
        assert_eq!(r634le_535b40_clip(-1, 50, 0, 100, 10, 90, w, wmax), 1);
        assert_eq!(r634le_535b40_focus_alpha(true, true), 0xC000);
        assert_eq!(r634le_535b40_focus_alpha(true, false), 0x3FFF);
        assert_eq!(r634le_535b40_focus_alpha(false, true), 0);
    }

    #[test]
    fn r634le_52edb0_nav() {
        assert_eq!(obs("52EDB0.model"), [0; 7]);
        assert_eq!(obs("52EDB0.code")[0], 0x83E5_8955);
        assert_eq!(r634le_52edb0_action(13), R634LeNav::Accept);
        assert_eq!(r634le_52edb0_action(27), R634LeNav::Accept);
        assert_eq!(r634le_52edb0_action(0x4800), R634LeNav::Prev);
        assert_eq!(r634le_52edb0_action(0x4B00), R634LeNav::Prev);
        assert_eq!(r634le_52edb0_action(0x4900), R634LeNav::PagePrev);
        assert_eq!(r634le_52edb0_action(0x4D00), R634LeNav::PageNext);
        assert_eq!(r634le_52edb0_action(0x5000), R634LeNav::Next);
        assert_eq!(r634le_52edb0_action(0x5100), R634LeNav::Restore);
        assert_eq!(r634le_52edb0_action(0x1234), R634LeNav::None);
        assert_eq!(r634le_52edb0_clamp(-1, 5), 0);
        assert_eq!(r634le_52edb0_clamp(9, 5), 4);
        assert_eq!(r634le_52edb0_clamp(2, 0), 0);
        assert_eq!(r634le_52edb0_step(R634LeNav::Next, 1, 3, 5, 1), 2);
        assert_eq!(r634le_52edb0_step(R634LeNav::PageNext, 1, 3, 5, 1), 4);
        assert_eq!(r634le_52edb0_step(R634LeNav::PagePrev, 1, 3, 5, 1), 0);
        assert_eq!(r634le_52edb0_step(R634LeNav::Restore, 4, 3, 5, 2), 2);
        assert_eq!(r634le_52edb0_row_y(19, 20, 98, 3, 1), 19 + 10 + 196);
    }

    #[test]
    fn r634le_4c45c0_slots_test() {
        assert_eq!(obs("4C45C0.state"), [0; 7]);
        assert_eq!(obs("4C45C0.mode"), [0; 7]);
        assert_eq!(obs("4C45C0.cls"), [0; 7]);
        assert_eq!(obs("4C45C0.cec"), [2; 7]);
        assert_eq!(obs("4C45C0.d10"), [1; 7]);
        assert_eq!(obs("4C45C0.d18"), [3; 7]);
        assert_eq!(obs("4C45C0.d20"), [2; 7]);
        assert_eq!(obs("4C45C0.d44"), [8; 7]);
        assert_eq!(obs("4C45C0.d48"), [1; 7]);
        assert_eq!(obs("4C45C0.d4c"), [1; 7]);
        assert_eq!(obs("4C45C0.d54"), [7; 7]);
        assert_eq!(obs("4C45C0.da0"), [0x3F80_0000; 7]);
        assert_eq!(obs("4C45C0.e3c"), [1; 7]);
        assert_eq!(obs("4C45C0.hi"), [0x1_0000; 7]);
        assert_eq!(obs("4C45C0.tab9c"), [3; 7]);
        assert_eq!(obs("4C45C0.d64")[0], u32::from_le_bytes(*b"Rive"));
        assert_eq!(r634le_4c45c0_slots(0), (1, 1));
        assert_eq!(r634le_4c45c0_slots(1), (2, 2));
        assert_eq!(r634le_4c45c0_slots(2), (0, 8));
        assert_eq!(r634le_4c45c0_slots(4), (0, 8));
        assert_eq!(r634le_4c45c0_slots(9), (0, 0));
        assert_eq!(r634le_4c45c0_class_layout(0), (1, 1, 0));
        assert_eq!(r634le_4c45c0_class_layout(1), (2, 1, 0));
        assert_eq!(r634le_4c45c0_class_layout(2), (2, 1, 1));
        assert_eq!(r634le_4c45c0_table_index(0, 0), 0);
        assert_eq!(r634le_4c45c0_table_index(2, 3), 98 + 21);
        assert_eq!(
            r634le_4c45c0_leftover(obs("4C45C0.d4c")[0]),
            obs("4C45C0.d54")[0] as i32
        );
        assert_eq!(
            r634le_4c45c0_total(obs("4C45C0.d4c")[0], obs("4C45C0.d54")[0]),
            obs("4C45C0.d44")[0]
        );
    }

    #[test]
    fn r634le_483a20_layout() {
        assert_eq!(obs("483A20.c24"), [0x0072_B6A4; 7]);
        assert_eq!(obs("483A20.cf0"), [5; 7]);
        assert_eq!(obs("483A20.cf4"), [0x0072_B6A8; 7]);
        assert_eq!(obs("483A20.cfc"), [320; 7]);
        assert_eq!(obs("483A20.c50"), [0x42FF_0000; 7]);
        assert_eq!(obs("483A20.c54"), [0x4361_0000; 7]);
        assert_eq!(obs("483A20.c58"), [0x43B0_4000; 7]);
        assert_eq!(obs("483A20.c5c"), [0x43CF_8000; 7]);
        assert_eq!(obs("483A20.fbhi"), [0x3FE0_0000; 7]);
        assert_eq!(obs("483A20.fblo"), [0; 7]);
        assert_eq!(obs("483A20.b14"), [0; 7]);
        assert_eq!(obs("483A20.b18"), [1; 7]);
        assert_eq!(obs("483A20.mid"), [0x3F00_0000; 7]);
        assert_eq!(obs("483A20.hfb"), [0x42B4_0000; 7]);
        assert_eq!(obs("483A20.f113"), [0x40A0_0000; 7]);
        assert_eq!(obs("483A20.f117"), [0x41F0_0000; 7]);
        assert_eq!(obs("483A20.f123"), [0xC224_0000; 7]);
        assert_eq!(obs("483A20.f127"), [0x4170_0000; 7]);
        assert_eq!(obs("483A20.f12b"), [0xC188_0000; 7]);
        assert_eq!(obs("483A20.f12f"), [0xC170_0000; 7]);
        assert_eq!(obs("483A20.f133"), [0xC30C_0000; 7]);
        assert_eq!(obs("483A20.f137"), [0xC2F0_0000; 7]);
        assert_eq!(r634le_483a20_clamp_sel(-1, 10), 0);
        assert_eq!(r634le_483a20_clamp_sel(20, 10), 9);
        assert_eq!(r634le_483a20_clamp_scale(99, 10), 10);
        assert_eq!(r634le_483a20_clamp_scale(-3, 10), 0);
        assert_eq!(r634le_483a20_mid(100.0, 200.0), 150.0);
        assert_eq!(r634le_483a20_visible(10, 3, 4), 4);
        assert_eq!(r634le_483a20_visible(10, 7, 4), 3);
        assert_eq!(r634le_483a20_visible(10, 10, 4), 0);
        assert_eq!(r634le_483a20_row_step(4), 60.0);
        assert_eq!(r634le_483a20_title_y(300.0), 228.0);
        assert_eq!(r634le_483a20_title2_y(300.0), 211.0);
        assert_eq!(r634le_483a20_name_y(300.0), 243.0);
        assert_eq!(r634le_483a20_bottom_y(300.0), 88.0);
        assert_eq!(r634le_483a20_footer_y(300.0), 180.0);
        assert_eq!(r634le_483a20_panel_width(100.0), 130.0);
        assert_eq!(r634le_483a20_panel_width(500.0), 270.0);
        assert_eq!(r634le_483a20_frame(), (640, 480));
    }

    #[test]
    fn r634le_45b4c0_contact() {
        assert_eq!(obs("45B4C0.lift"), [0xBE9C_F5C3; 7]);
        assert_eq!(obs("45B4C0.tau"), [0x40C9_0FDB; 7]);
        assert_eq!(r634le_45b4c0_contacts(0, 1), (0, 1));
        assert_eq!(r634le_45b4c0_contacts(2, 3), (0, 0));
        assert_eq!(
            f32::from_bits(obs("45B4C0.lift")[0]),
            f32::from_bits(0xBE9C_F5C3)
        );
        assert!((f32::from_bits(obs("45B4C0.lift")[0]) + 0.306_562_5).abs() < 1e-6);
        assert_eq!(r634le_45b4c0_turn(1.0), f32::from_bits(0x40C9_0FDB));
        assert!((r634le_45b4c0_turn(1.0) - std::f32::consts::TAU).abs() < 1e-6);
        let lift = r634le_45b4c0_air_lift(1.5, 0);
        assert!((lift - (1.5 + f32::from_bits(0xBE9C_F5C3))).abs() < 1e-6);
        assert_eq!(r634le_45b4c0_air_lift(1.5, 1), 1.5);
        assert!((r634le_45b4c0_inv_mass(1.0, 3.0) - 0.25).abs() < 1e-6);
    }

    #[test]
    fn r634le_437770_route() {
        assert_eq!(obs("437770.count")[0], 12);
        assert_eq!(obs("437770.count")[5], 0);
        assert_eq!(obs("437770.base")[0], 35);
        assert_eq!(obs("437770.obscount")[0], 8);
        assert_eq!(obs("437770.objs")[0], 12);
        assert_eq!(obs("437770.obst")[0], 2);
        assert_eq!(obs("437770.last")[0], 135);
        assert_eq!(obs("437770.cf8"), [0; 7]);
        assert_eq!(obs("437770.cfc"), [0; 7]);
        assert_eq!(obs("437770.en"), [1; 7]);
        assert_eq!(obs("437770.hit"), [1; 7]);
        assert_eq!(obs("437770.lim"), [0x007F_FF9C; 7]);
        assert_eq!(obs("437770.rad")[0], 1_140_457_472);
        assert_eq!(obs("437770.rad")[5], 0);
        assert!(!r634le_437770_active(0, 2));
        assert!(r634le_437770_active(1, 2));
        assert!(!r634le_437770_active(1, 1));
        assert!(r634le_437770_in_range(4.0, 4.0));
        assert!(!r634le_437770_in_range(3.9, 4.0));
        assert_eq!(r634le_437770_bump(1, 2), 96);
        assert_eq!(r634le_437770_bump(0, 1), 32);
        assert!(r634le_437770_overflow(100, 10, 79));
        assert!(!r634le_437770_overflow(100, 10, 90));
        assert!(r634le_437770_uses_lane10(0, 0));
        assert!(!r634le_437770_uses_lane10(1, 0));
        assert!(r634le_437770_lane6(4));
        assert!(!r634le_437770_lane6(3));
        assert_eq!(r634le_437770_force_zero(1, 7), 0);
        assert_eq!(r634le_437770_force_zero(2, 7), 7);
        assert!(r634le_437770_flush(2, 0));
        assert!(!r634le_437770_flush(0, 400));
        assert!(r634le_437770_flush(0, 401));
    }

    #[test]
    fn r634le_421d80_curve_test() {
        assert_eq!(obs("421D80.mode"), [0; 7]);
        assert_eq!(obs("421D80.invert"), [0; 7]);
        let knots = [[0, 10, 20, 30, 0, 0, 1], [100, 110, 120, 130, 0, 0, 2]];
        assert_eq!(r634le_421d80_find(&knots, 15), Some(0));
        assert_eq!(r634le_421d80_find(&knots, 105), Some(1));
        assert_eq!(r634le_421d80_find(&knots, 31), None);
        assert_eq!(r634le_421d80_find(&[[-1, 0, 0, 0, 0, 0, 0]], 0), None);
        // 0x421D80: t in [k1=10, k2=20] returns v11[6] unchanged (plateau), not a linear blend.
        assert_eq!(r634le_421d80_curve(15, [0, 10, 20, 30], 100), 100);
        assert_eq!(r634le_421d80_curve(25, [0, 10, 20, 30], 100), 50);
        assert_eq!(r634le_421d80_curve(5, [0, 10, 20, 30], 100), 50);
        assert_eq!(r634le_421d80_curve(0, [0, 10, 20, 30], 100), 0);
        assert_eq!(r634le_421d80_invert(5, 1), -5);
        assert_eq!(r634le_421d80_invert(5, 0), 5);
        assert_eq!(r634le_421d80_classic_alpha(1, 0), 0x3FFF);
        assert_eq!(r634le_421d80_classic_alpha(1, 1), 0xC000);
        assert_eq!(r634le_421d80_classic_alpha(0, 1), 0);
        assert_eq!(r634le_421d80_shade(64), 0x4000 - 16128);
    }

    #[test]
    fn r634le_4aac80_row() {
        assert_eq!(obs("4AAC80.dbg"), [0; 7]);
        assert_eq!(obs("4AAC80.dbg0"), [0; 7]);
        assert_eq!(obs("4AAC80.audio"), [0; 7]);
        assert_eq!(obs("4AAC80.flags"), [8; 7]);
        assert_eq!(obs("4AAC80.unk"), [0; 7]);
        assert_eq!(obs("4AAC80.mode")[0], 1);
        assert_eq!(obs("4AAC80.mode")[5], 0);
        assert_eq!(obs("4AAC80.tick")[0], 4066);
        assert_eq!(obs("4AAC80.tick")[5], 2328);
        assert_eq!(obs("4AAC80.wtab")[0], 6);
        assert_eq!(obs("4AAC80.wtab")[5], 19);
        assert_eq!(obs("4AAC80.htab")[0], 90);
        assert_eq!(obs("4AAC80.htab")[5], 335);
        assert_eq!(R634LE_4AAC80_COLORS[0], 0xFF0B_5BC8);
        assert_eq!(R634LE_4AAC80_COLORS[4], 0xFFFF_FFFF);
        assert_eq!(r634le_4aac80_color(4), 0xFFFF_FFFF);
        assert_eq!(r634le_4aac80_color(9), 9);
        assert_eq!(r634le_4aac80_forced(1, 0xFF0B_5BC8), 0xFF90_8080);
        assert_eq!(r634le_4aac80_forced(0x10, 0xFF0B_5BC8), 0xFF0B_5BC8);
        assert_eq!(r634le_4aac80_font_kind(0), 0);
        assert_eq!(r634le_4aac80_font_kind(1), 4);
        assert_eq!(r634le_4aac80_font_kind(2), 5);
        assert_eq!(r634le_4aac80_font_kind(7), 0);
        assert_eq!(r634le_4aac80_step(100, 80), 10);
        assert_eq!(r634le_4aac80_step(100, 99), 2);
        assert_eq!(r634le_4aac80_alpha(0x80, 0xFF0B_5BC8), 0x800B_5BC8);
        // 0x4AAC80 sets the high word to hi16 + delta/2 (delta=5 => +2), not hi16 + delta.
        assert_eq!(r634le_4aac80_counter(500, true, 100, 95, true), 502);
        assert_eq!(r634le_4aac80_counter(500, true, 100, 95, false), 500);
        assert_eq!(r634le_4aac80_counter(1000, true, 100, 95, true), 1000);
        assert_eq!(r634le_4aac80_counter(500, false, 100, 95, true), 1000);
    }

    #[test]
    fn r634le_500f20_step() {
        assert_eq!(obs("500F20.f0"), [0x3F00_0000; 7]);
        assert_eq!(obs("500F20.f1"), [0x4000_0000; 7]);
        assert_eq!(obs("500F20.f2"), [0x4080_0000; 7]);
        assert_eq!(obs("500F20.f3"), [0x3CA3_D70A; 7]);
        assert_eq!(obs("500F20.f5"), [0x42FE_0000; 7]);
        assert_eq!(obs("500F20.f6"), [0x3E80_0000; 7]);
        assert_eq!(obs("500F20.f7"), [0x3C75_C28F; 7]);
        assert_eq!(obs("500F20.f8"), [0x3F4C_CCCD; 7]);
        assert_eq!(obs("500F20.f9"), [0x3FB3_3333; 7]);
        assert_eq!(obs("500F20.f10"), [0x4120_0000; 7]);
        assert!((f32_obs("500F20.f4") - 13.4).abs() < 1e-4);
        assert_eq!(obs("500F20.tick")[0], 559);
        assert_eq!(obs("500F20.tick")[2], 468);
        assert_eq!(obs("500F20.tick")[5], 0);
        assert_eq!(r634le_500f20_progress(382, 1), 384);
        assert_eq!(r634le_500f20_progress(10, 2), 14);
        assert_eq!(r634le_500f20_progress(10, 0), 11);
        assert_eq!(r634le_500f20_progress(384, 2), 384);
        assert_eq!(r634le_500f20_gain(1), 4.0);
        assert_eq!(r634le_500f20_gain(0), 2.0);
        assert_eq!(r634le_500f20_clamp_mag(5.0, 2.0), 2.0);
        assert_eq!(r634le_500f20_clamp_mag(-5.0, 2.0), -2.0);
        assert_eq!(r634le_500f20_clamp_mag(1.0, 2.0), 1.0);
        assert_eq!(r634le_500f20_abs_half(-4.0), 2.0);
        assert_eq!(r634le_500f20_gain_mul(0.5, 1), 2.0);
        assert_eq!(r634le_500f20_dash(468), 0x4040_0000);
        assert_eq!(r634le_500f20_dash(559), 0);
        let even = obs("500F20.tick").iter().filter(|t| **t % 4 == 0).count();
        assert_eq!(even, 2);
    }

    #[test]
    fn r634le_4ae8f0_nav() {
        assert!(obs("4AE8F0.code")[0] != 0);
        assert!(obs("4AE8F0.code2")[0] != 0);
        assert_eq!(r634le_4ae8f0_clamp(10, 5), 4);
        assert_eq!(r634le_4ae8f0_clamp(-1, 5), 0);
        assert!(r634le_4ae8f0_open_key(13));
        assert!(r634le_4ae8f0_open_key(0x4D00));
        assert!(!r634le_4ae8f0_open_key(0x5000));
        assert!(r634le_4ae8f0_close_key(27));
        assert_eq!(r634le_4ae8f0_step(0x4800, true, 0, 3, 5, 0), 0);
        assert_eq!(r634le_4ae8f0_step(0x5000, true, 1, 3, 5, 0), 2);
        assert_eq!(r634le_4ae8f0_step(0x4900, true, 1, 3, 5, 0), 0);
        assert_eq!(r634le_4ae8f0_step(0x4D00, true, 1, 3, 5, 0), 4);
        assert_eq!(r634le_4ae8f0_step(0x5100, true, 4, 3, 5, 2), 2);
        assert_eq!(r634le_4ae8f0_step(0x5000, false, 1, 3, 5, 0), 1);
        assert_eq!(r634le_4ae8f0_row_y(3, 1, 40), 40 + 32 + 15);
    }

    #[test]
    fn r634le_498bc0_table() {
        assert_eq!(obs("498BC0.a0"), [3; 7]);
        assert_eq!(obs("498BC0.a1"), [5; 7]);
        assert_eq!(obs("498BC0.a2"), [5; 7]);
        assert_eq!(obs("498BC0.a3"), [0x037D_02FF; 7]);
        assert_eq!(obs("498BC0.a4"), [562; 7]);
        assert_eq!(obs("498BC0.m20"), [0; 7]);
        assert_eq!(obs("498BC0.d404"), [0; 7]);
        assert_eq!(obs("498BC0.d408"), [0; 7]);
        assert_eq!(obs("498BC0.mode"), [0; 7]);
        assert_eq!(obs("498BC0.sel"), [0; 7]);
        assert_eq!(r634le_498bc0_mode(1, 0), 180);
        assert_eq!(r634le_498bc0_mode(1, 1), 120);
        assert_eq!(r634le_498bc0_mode(1, 2), 100);
        assert_eq!(r634le_498bc0_mode(1, 9), 0);
        assert_eq!(r634le_498bc0_mode(2, 0), 8);
        assert_eq!(r634le_498bc0_mode(3, 0), 3);
        assert_eq!(r634le_498bc0_mode(4, 0), 30);
        assert_eq!(r634le_498bc0_mode(8, 0), 0);
        assert!(r634le_498bc0_is_wide(1));
        assert!(r634le_498bc0_is_wide(2));
        assert!(!r634le_498bc0_is_wide(0));
        assert!(r634le_498bc0_selected(3, 3, 0));
        assert!(r634le_498bc0_selected(5, 1, 1));
        assert!(!r634le_498bc0_selected(5, 1, 0));
        assert_eq!(r634le_498bc0_color(true, false), 0xFF00_4A96);
        assert_eq!(r634le_498bc0_color(false, true), 0xFFFF_FFFF);
        assert_eq!(r634le_498bc0_color(false, false), 0xFF34_F9D5);
        assert_eq!(r634le_498bc0_count_sum(0, 0), 0);
        assert_eq!(R634LE_498BC0_WIDTH, 562);
    }

    #[test]
    fn r634le_4bbc50_timer() {
        assert_eq!(obs("4BBC50.c100"), [0x42C8_0000; 7]);
        assert_eq!(obs("4BBC50.cneg"), [0xBBA3_D70A; 7]);
        assert_eq!(obs("4BBC50.cpos"), [0x3BA3_D70A; 7]);
        assert_eq!(obs("4BBC50.bar0"), [0xFF0D_0423; 7]);
        assert_eq!(obs("4BBC50.bar1"), [0xFF0D_0423; 7]);
        assert_eq!(obs("4BBC50.offs"), [0x0059_8A4A; 7]);
        assert_eq!(obs("4BBC50.offsz"), [0x005B_974C; 7]);
        assert_eq!(obs("4BBC50.buf"), [0; 7]);
        assert_eq!(obs("4BBC50.dbg"), [0; 7]);
        assert_eq!(obs("4BBC50.flags"), [8; 7]);
        assert_eq!(r634le_4bbc50_color(0), 0xFF34_F9D5);
        assert_eq!(r634le_4bbc50_color(1), 0xFFFF_FFFF);
        assert_eq!(r634le_4bbc50_bar_color(0x80, 0xFF0D_0423), 0x800D_0423);
        assert_eq!(r634le_4bbc50_centi(1.234), 123);
        assert_eq!(r634le_4bbc50_centi(0.0), 0);
        assert_eq!(r634le_4bbc50_format(7, 12), "(07%, 12%)");
        assert_eq!(r634le_4bbc50_format(0, 0), "(00%, 00%)");
        assert!(r634le_4bbc50_fastpath(8));
        assert!(!r634le_4bbc50_fastpath(9));
        assert_eq!(r634le_4bbc50_pitch(3), 15);
    }

    #[test]
    fn r634le_48a170_rows() {
        assert_eq!(obs("48A170.b08"), [0; 7]);
        assert_eq!(obs("48A170.flags"), [8; 7]);
        assert_eq!(obs("48A170.desc")[0], 460);
        assert_eq!(obs("48A170.desc")[5], 202);
        assert_eq!(obs("48A170.desc")[6], 103);
        assert_eq!(r634le_48a170_visible(10, 4, 30), 4);
        assert_eq!(r634le_48a170_visible(10, 4, 12), 2);
        assert_eq!(r634le_48a170_visible(30, 4, 30), 0);
        assert!(r634le_48a170_highlight(1, 3, 4, 7));
        assert!(r634le_48a170_highlight(2, 3, 4, 7));
        assert!(!r634le_48a170_highlight(0, 3, 4, 7));
        assert_eq!(r634le_48a170_color(true), 0xFF08_49BD);
        assert_eq!(r634le_48a170_color(false), 0xFF50_5050);
        assert_eq!(r634le_48a170_progress(10 << 16 | 2, 16, 40), 0.15);
        assert_eq!(r634le_48a170_advance(100, 12), 112);
        assert!(r634le_48a170_more(1, 10, 30));
        assert!(!r634le_48a170_more(0, 30, 30));
    }

    #[test]
    fn r634le_41bd90_bands() {
        assert_eq!(obs("41BD90.flag"), [1; 7]);
        assert_eq!(obs("41BD90.aux"), [0x0014_0000; 7]);
        assert_eq!(obs("41BD90.cnt")[0], 1087);
        assert_eq!(obs("41BD90.cnt")[5], 0);
        assert_eq!(obs("41BD90.cls"), [0; 7]);
        assert_eq!(obs("41BD90.w058"), [4; 7]);
        assert_eq!(obs("41BD90.w058b"), [8; 7]);
        assert_eq!(obs("41BD90.w4e8"), [0; 7]);
        assert_eq!(obs("41BD90.w4e8b"), [7; 7]);
        assert_eq!(obs("41BD90.w4e8c"), [0x43; 7]);
        assert_eq!(obs("41BD90.w4e8d"), [0x63; 7]);
        assert_eq!(r634le_41bd90_band(501, 1), 9);
        assert_eq!(r634le_41bd90_band(500, 1), 8);
        assert_eq!(r634le_41bd90_band(376, 1), 8);
        assert_eq!(r634le_41bd90_band(251, 1), 7);
        assert_eq!(r634le_41bd90_band(126, 1), 6);
        assert_eq!(r634le_41bd90_band(125, 1), 1);
        assert_eq!(r634le_41bd90_band(402, 0), 4);
        assert_eq!(r634le_41bd90_band(403, 0), 5);
        assert_eq!(r634le_41bd90_band(302, 0), 4);
        assert_eq!(r634le_41bd90_band(202, 0), 3);
        assert_eq!(r634le_41bd90_band(101, 0), 2);
        assert_eq!(r634le_41bd90_band(100, 0), 1);
        assert_eq!(r634le_41bd90_range(&R634LE_41BD90_CLASS0[0]), (4, 8));
        assert_eq!(r634le_41bd90_label(0, true, &R634LE_41BD90_CLASS0[0]), 0);
        assert_eq!(r634le_41bd90_label(0, false, &R634LE_41BD90_CLASS0[0]), 0);
        assert_eq!(r634le_41bd90_label(0, true, &R634LE_41BD90_CLASS0[1]), 1);
        assert_eq!(r634le_41bd90_label(1, true, &R634LE_41BD90_CLASS0[1]), 0x21);
        assert_eq!(
            r634le_41bd90_label(1, false, &R634LE_41BD90_CLASS0[1]),
            0x31
        );
        assert_eq!(
            r634le_41bd90_label(2, true, &R634LE_41BD90_CLASS11[0]),
            0x43
        );
        assert_eq!(
            r634le_41bd90_label(2, false, &R634LE_41BD90_CLASS11[0]),
            0x63
        );
        let mut fl = [2u8, 2, 2, 0, 2, 2, 2];
        r634le_41bd90_clear_short_spans(&mut fl, 0, 2, 20);
        assert_eq!(fl, [0, 0, 0, 0, 2, 2, 2]);
        assert!(r634le_41bd90_remap_needed(3));
        assert!(!r634le_41bd90_remap_needed(0));
    }

    #[test]
    fn r634le_4d7770_column() {
        assert_eq!(obs("4D7770.fhalf"), [0x3F00_0000; 7]);
        assert_eq!(obs("4D7770.fmul"), [0x4080_0000; 7]);
        assert_eq!(obs("4D7770.f2"), [0x4000_0000; 7]);
        assert_eq!(obs("4D7770.be4"), [0; 7]);
        assert_eq!(obs("4D7770.mode"), [0; 7]);
        assert_eq!(obs("4D7770.d40"), [0; 7]);
        assert_eq!(obs("4D7770.cb8"), [0; 7]);
        // dialog_snapshot does not map 0x7CB094; r634le_obs records 0 for unmapped reads.
        assert_eq!(obs("4D7770.x094"), [4316, 4316, 4316, 4316, 4316, 0, 4316]);
        assert_eq!(obs("4D7770.cnt")[0], 8);
        assert_eq!(obs("4D7770.cnt")[5], 0);
        assert_eq!(obs("4D7770.xa9c")[0], 2160);
        assert_eq!(obs("4D7770.xa9c")[5], 480);
        assert_eq!(obs("4D7770.n648")[0], 7);
        assert_eq!(r634le_4d7770_text_color(4), 0xFFC0_C0C0);
        assert_eq!(r634le_4d7770_text_color(7), 0x9FFA_FA00);
        assert_eq!(r634le_4d7770_text_color(0), 0xFF50_5050);
        assert_eq!(r634le_4d7770_shift(1, 1, 2160), 1080.0);
        assert_eq!(r634le_4d7770_shift(1, 2, 2160), 0.0);
        assert_eq!(r634le_4d7770_shift(0, 1, 2160), 0.0);
        assert_eq!(r634le_4d7770_y_step(4.0, 4.0), 16.0);
        assert_eq!(r634le_4d7770_slot_x(3), 12);
        assert_eq!(r634le_4d7770_cap(0x80, 0xFF0D_0423), 0x800D_0423);
        assert_eq!(r634le_4d7770_cap(255, 0xFF0D_0423), 0xFF0D_0423);
    }

    #[test]
    fn r634le_4e8ec0_frame() {
        assert_eq!(obs("4E8EC0.w"), [640; 7]);
        assert_eq!(obs("4E8EC0.h"), [480; 7]);
        assert_eq!(obs("4E8EC0.g53c"), [0; 7]);
        assert_eq!(obs("4E8EC0.g540"), [0; 7]);
        assert_eq!(obs("4E8EC0.g544"), [0; 7]);
        assert_eq!(obs("4E8EC0.g548"), [0; 7]);
        assert_eq!(obs("4E8EC0.g54c"), [0; 7]);
        assert_eq!(obs("4E8EC0.g550"), [0; 7]);
        assert_eq!(obs("4E8EC0.g554"), [0; 7]);
        assert_eq!(r634le_4e8ec0_centered(640, 0, false), 320);
        assert_eq!(r634le_4e8ec0_centered(640, 320, true), 0);
        assert_eq!(r634le_4e8ec0_centered(480, 0, false), 240);
        assert_eq!(r634le_4e8ec0_centered(640, 100, true), 220);
        assert_eq!(r634le_4e8ec0_tiles(32, 48), 6);
        assert_eq!(r634le_4e8ec0_tiles(640, 480), 40 * 30);
        assert_eq!(r634le_4e8ec0_accum(0, 0xFFFF, 2), (1, 1));
        assert_eq!(r634le_4e8ec0_accum(5, 0x1_0000, 0x8000), (6, 0x8000));
        assert!(r634le_4e8ec0_magic_end(0x6544_414D));
        assert!(r634le_4e8ec0_magic_break(0x6B44_414D));
        assert!(r634le_4e8ec0_fast_skip(132));
        assert!(!r634le_4e8ec0_fast_skip(133));
        assert!(r634le_4e8ec0_page_break(66));
        assert!(!r634le_4e8ec0_page_break(67));
    }

    #[test]
    fn r634le_447390_plan() {
        assert_eq!(obs("447390.g1"), [0; 7]);
        assert_eq!(obs("447390.g2"), [1; 7]);
        assert_eq!(obs("447390.flags"), [8; 7]);
        assert_eq!(obs("447390.flag8"), [1; 7]);
        assert_eq!(r634le_447390_bias(1, 0), 0);
        assert_eq!(r634le_447390_bias(0, 0x1234), 0);
        assert_eq!(r634le_447390_bias(1, 0x1234), 0x1234);
        assert!(r634le_447390_zero_phase(0, 8));
        assert!(!r634le_447390_zero_phase(0, 9));
        assert!(r634le_447390_zero_phase(3, 9));
        assert_eq!(r634le_447390_submissions(0, 8, 1), 16);
        assert_eq!(r634le_447390_submissions(1, 8, 0), 13);
        // zero_phase=false: 9 tail calls from 0x447390 + the a12==0 tail call.
        assert_eq!(r634le_447390_submissions(0, 9, 0), 10);
        assert_eq!(r634le_447390_submissions(0, 9, 1), 12);
    }

    #[test]
    fn r634le_457ef0_sprite() {
        assert_eq!(obs("457EF0.g1"), [1; 7]);
        assert_eq!(obs("457EF0.tbl"), [0x0067_F0CC; 7]);
        assert_eq!(obs("457EF0.g838"), [0; 7]);
        assert_eq!(obs("457EF0.xlo"), [0; 7]);
        // 0x680F6C is 3840.0 in six dumps (640.0 in dialog), not the 4000.0 an earlier
        // reading assumed; 0x680F74 is 2040.0/2160.0/480.0 across the dumps.
        assert_eq!(
            obs("457EF0.xhi"),
            [
                0x4570_0000,
                0x4570_0000,
                0x4570_0000,
                0x4570_0000,
                0x4570_0000,
                0x4420_0000,
                0x4570_0000
            ]
        );
        assert_eq!(obs("457EF0.ylo")[0], 0x42F0_0000);
        assert_eq!(
            obs("457EF0.yhi"),
            [
                0x44FF_0000,
                0x44FF_0000,
                0x4507_0000,
                0x44FF_0000,
                0x44FF_0000,
                0x43F0_0000,
                0x4507_0000
            ]
        );
        assert_eq!(obs("457EF0.cut"), [0x3F80_0000; 7]);
        assert_eq!(r634le_457ef0_flag(5.0, 50.0, 0.0, 10.0, 0.0, 100.0), 0);
        assert_eq!(r634le_457ef0_flag(11.0, 50.0, 0.0, 10.0, 0.0, 100.0), 2);
        assert_eq!(r634le_457ef0_flag(-1.0, 50.0, 0.0, 10.0, 0.0, 100.0), 1);
        assert_eq!(r634le_457ef0_flag(5.0, -1.0, 0.0, 10.0, 0.0, 100.0), 8);
        assert_eq!(r634le_457ef0_flag(5.0, 101.0, 0.0, 10.0, 0.0, 100.0), 4);
        assert_eq!(r634le_457ef0_interp(2.0, 6.0, 4.0), 0.5);
        assert_eq!(r634le_457ef0_blend(1.0, 5.0, 0.5), 3.0);
        assert!((r634le_457ef0_w(4.0, 2.0) - 2.0).abs() < 1e-6);
        assert!((r634le_457ef0_inv(2.0) - 0.5).abs() < 1e-6);
        assert!(r634le_457ef0_cull([0.0, f32::NAN, 0.0]));
        assert!(!r634le_457ef0_cull([0.0, 1.0, 0.0]));
        assert_eq!(r634le_457ef0_quad_count(2), -1);
        assert_eq!(r634le_457ef0_quad_count(5), 5);
        assert!(r634le_457ef0_split(0x10));
        assert!(!r634le_457ef0_split(0x08));
        assert_eq!(r634le_457ef0_clipped_flag(), 16);
        assert!(r634le_457ef0_active(1, 0x40));
        assert!(!r634le_457ef0_active(0, 0x40));
    }

    #[test]
    fn r634le_495210_plan() {
        assert_eq!(obs("495210.be4"), [0; 7]);
        assert_eq!(obs("495210.bec"), [0; 7]);
        assert_eq!(obs("495210.bf4"), [0; 7]);
        assert_eq!(obs("495210.w50c"), [1; 7]);
        assert_eq!(obs("495210.b38"), [2, 2, 2, 2, 2, 0, 2]);
        assert_eq!(obs("495210.b40"), [0; 7]);
        assert_eq!(obs("495210.be8")[0], 558);
        assert_eq!(obs("495210.be8")[5], 0);
        assert_eq!(obs("495210.q5c"), [0; 7]);
        assert_eq!(r634le_495210_index(0), 817);
        assert_eq!(r634le_495210_index(1), 270);
        assert_eq!(r634le_495210_index(2), 271);
        assert_eq!(r634le_495210_rows(0, 1, 0, 0, 0, 558), 5);
        assert_eq!(r634le_495210_rows(0, 1, 0, 0, 0, 0), 4);
        assert_eq!(r634le_495210_rows(2, 0, 0, 0, 0, 0), 3);
        assert_eq!(r634le_495210_rows(2, 1, 0, 0, 0, 0), 4);
        assert_eq!(r634le_495210_rows(0, 1, 0, 4, 0, 0), 3);
        assert_eq!(r634le_495210_rows(0, 1, 2, 1, 1, 0), 4);
        assert_eq!(r634le_495210_rows(0, 1, 2, 1, 0, 0), 3);
        assert_eq!(r634le_495210_rows(0, 1, 2, 4, 1, 0), 3);
    }

    #[test]
    fn r634le_407180_needle() {
        let d = f64_from(obs("407180.dlo"), obs("407180.dhi"));
        assert!((d - 0.01).abs() < 1e-12);
        let e = f64_from(obs("407180.elo"), obs("407180.ehi"));
        assert!((e - 26.8218).abs() < 1e-6);
        let s = f64_from(obs("407180.slo"), obs("407180.shi"));
        assert!((s - 1.0 / 6.0).abs() < 1e-12);
        let t = f64_from(obs("407180.tlo"), obs("407180.thi"));
        assert!((t - 1.2).abs() < 1e-12);
        assert_eq!(obs("407180.f3"), [0x4040_0000; 7]);
        assert_eq!(obs("407180.cnt")[0], 1087);
        assert_eq!(obs("407180.cnt")[5], 0);
        assert_eq!(obs("407180.ca0"), [0; 7]);
        assert_eq!(obs("407180.cf0"), [0; 7]);
        let want = ((500.0_f32 * 0.01 + 3.0) * 26.8218_f32 * (1.0_f32 / 6.0_f32)) as i32;
        assert_eq!(r634le_407180_span(500.0, 0), want);
        let want2 = ((500.0_f32 * 0.01) * 26.8218_f32 * (1.0_f32 / 6.0_f32)) as i32;
        assert_eq!(r634le_407180_span(500.0, 1), want2);
        assert_eq!(r634le_407180_sign(0, 2), 1);
        assert_eq!(r634le_407180_sign(0, 0), -1);
        assert_eq!(r634le_407180_half(10, -1), -5);
        assert_eq!(r634le_407180_half(10, 1), 5);
        assert_eq!(r634le_407180_wrap(-5, 1087), 1082);
        assert_eq!(r634le_407180_wrap(1087, 1087), 0);
        assert_eq!(r634le_407180_wrap(20, 1087), 20);
    }

    #[test]
    fn r634le_428640_stumble() {
        assert_eq!(obs("428640.r0a")[0], 996);
        assert_eq!(obs("428640.r0b")[0], 0);
        assert_eq!(obs("428640.r0c")[0], 3094);
        assert_eq!(obs("428640.r0d")[0], 9150);
        assert_eq!(obs("428640.r0e")[0], 0);
        assert_eq!(obs("428640.r0f")[0], 0);
        assert_eq!(obs("428640.r0g")[0], 336);
        assert_eq!(obs("428640.r0a")[5], 0);
        assert_eq!(obs("428640.r1a")[0], 955);
        assert_eq!(obs("428640.r1g")[0], 326);
        assert_eq!(obs("428640.r2b")[0], 0xFFFF_FF9C);
        assert_eq!(obs("428640.r2c")[0], 4363);
        assert_eq!(obs("428640.seed"), [512, 512, 512, 512, 512, 0, 512]);
        assert_eq!(obs("428640.tick")[0], 559);
        assert_eq!(obs("428640.tick")[5], 0);
        assert_eq!(r634le_428640_output(4090, 500), 207);
        assert_eq!(r634le_428640_decay(996, -100), 0);
        assert_eq!(r634le_428640_decay(1500, 5), 5);
        assert_eq!(r634le_428640_decay(1200, -100), -100);
        assert!(r634le_428640_trigger(9200, 9150, 5));
        assert!(!r634le_428640_trigger(9200, 9150, 0));
        assert_eq!(r634le_428640_init_cooldown(200, 512), 200 % 124 + 512 - 192);
        assert_eq!(r634le_428640_init_span(5, 2), ((5 & 7) + 4) * 2 + 6);
        assert_eq!(r634le_428640_new_high(7450, 700), 7450 % 3000 + 700 - 2000);
    }

    #[test]
    fn r634le_4959e0_menu() {
        assert_eq!(obs("4959E0.be4"), [0; 7]);
        assert_eq!(obs("4959E0.bec"), [0; 7]);
        assert_eq!(obs("4959E0.bf4"), [0; 7]);
        assert_eq!(obs("4959E0.d6c"), [0; 7]);
        assert_eq!(obs("4959E0.w50c"), [1; 7]);
        assert_eq!(obs("4959E0.c1c"), [0; 7]);
        assert_eq!(obs("4959E0.b40"), [0; 7]);
        assert_eq!(obs("4959E0.s0")[0], u32::from_le_bytes(*b"Sing"));
        assert_eq!(obs("4959E0.s1")[0], u32::from_le_bytes(*b"le R"));
        assert_eq!(obs("4959E0.s2")[0], u32::from_le_bytes(*b"ace "));
        assert_eq!(obs("4959E0.s3")[0], u32::from_le_bytes(*b"- Pa"));
        assert_eq!(obs("4959E0.s0")[5], 0);
        assert_eq!(obs("4959E0.sep0"), [0x0020_2D20; 7]);
        assert_eq!(obs("4959E0.sep1"), [0x0020_2D20; 7]);
        assert!(r634le_4959e0_save_enabled(0, 0, 1));
        assert!(r634le_4959e0_save_enabled(1, 0, 2));
        assert!(!r634le_4959e0_save_enabled(0, 0, 0));
        assert!(!r634le_4959e0_save_enabled(0, 1, 1));
        assert!(!r634le_4959e0_save_enabled(2, 0, 1));
        assert!(!r634le_4959e0_replay_enabled(true));
        assert!(r634le_4959e0_replay_enabled(false));
        assert!(!r634le_4959e0_restart_disabled(0, 1, 0, 0, 0, 0));
        assert!(r634le_4959e0_restart_disabled(2, 0, 0, 0, 0, 0));
        assert!(r634le_4959e0_restart_disabled(0, 1, 0, 1, 0, 0));
        assert!(r634le_4959e0_restart_disabled(0, 1, 0, 0, 0, 4));
        assert!(r634le_4959e0_restart_disabled(2, 1, 2, 0, 0, 0));
        assert!(!r634le_4959e0_visible(1, 0));
        assert!(r634le_4959e0_visible(1, 1));
        assert!(r634le_4959e0_visible(1, 2));
        assert!(r634le_4959e0_visible(0, 0));
        assert!(!r634le_4959e0_visible(0, 2));
        assert!(r634le_4959e0_controls_enabled(1, 500));
        assert!(!r634le_4959e0_controls_enabled(1, 640));
        assert!(!r634le_4959e0_controls_enabled(0, 100));
        assert_eq!(r634le_4959e0_flag(0x80, false, 0x80), 0);
        assert_eq!(r634le_4959e0_flag(0, true, 0x81), 0x81);
        assert_eq!(
            r634le_4959e0_title("Single Race", "Paused"),
            "Single Race - Paused"
        );
    }

    #[test]
    fn r634le_5619b4_format() {
        assert_eq!(obs("5619B4.wc"), [1; 7]);
        assert_eq!(obs("5619B4.wcflag"), [0; 7]);
        assert!(r634le_5619b4_is_conv(b'd'));
        assert!(r634le_5619b4_is_conv(b'X'));
        assert!(r634le_5619b4_is_conv(b'C'));
        assert!(!r634le_5619b4_is_conv(b'z'));
        assert_eq!(r634le_5619b4_radix(b'o'), 8);
        assert_eq!(r634le_5619b4_radix(b'x'), 16);
        assert_eq!(r634le_5619b4_radix(b'X'), 16);
        assert_eq!(r634le_5619b4_radix(b'p'), 16);
        assert_eq!(r634le_5619b4_radix(b'u'), 10);
        assert_eq!(r634le_5619b4_sign(true, true, true), Some(b'-'));
        assert_eq!(r634le_5619b4_sign(false, true, true), Some(b'+'));
        assert_eq!(r634le_5619b4_sign(false, false, true), Some(b' '));
        assert_eq!(r634le_5619b4_sign(false, false, false), None);
        assert_eq!(r634le_5619b4_alt_prefix(b'x', true, true), "0x");
        assert_eq!(r634le_5619b4_alt_prefix(b'X', true, true), "0X");
        assert_eq!(r634le_5619b4_alt_prefix(b'x', true, false), "");
        assert_eq!(r634le_5619b4_alt_prefix(b'o', true, false), "0");
        assert_eq!(r634le_5619b4_alt_prefix(b'd', true, true), "");
        assert!(r634le_5619b4_hex_upper(b'X'));
        assert!(!r634le_5619b4_hex_upper(b'x'));
        assert!(r634le_5619b4_wide(b'C'));
        assert!(!r634le_5619b4_wide(b'c'));
        assert_eq!(r634le_5619b4_width_ok(10, 5), 5);
        assert_eq!(r634le_5619b4_width_ok(10, -1), 10);
        assert_eq!(r634le_5619b4_width_ok(5, 10), 5);
    }
}
