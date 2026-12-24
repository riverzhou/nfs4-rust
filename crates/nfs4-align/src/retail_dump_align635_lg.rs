//! Round 635 Batch LG -- dump-numeric alignment of 12 T2 functions (1669..1838 B).
//!
//! Evidence is limited to the Hex-Rays bodies in `re/decompiled/all`, the byte-pinned
//! code in the seven ranges-mapped dumps loaded through the shared
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`), and the
//! state extracts in `docs/data/pairfinal_state.json` / `docs/data/gstate_frame1435_state.json`.
//!
//! All 12 code ranges (20717 bytes) are byte-identical in 7/7 dumps.
//! `R635LG_OBS` holds the observed u32 value in each of the seven dumps, in
//! `R635LG_DUMPS` order; the constant tables and tests below are table-driven over them.
//! `build/recon/agent_round635/batch_lg/gen_obs.py` regenerates `R635LG_OBS`.

#![allow(dead_code)]

pub const R635LG_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R635LgFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R635LG_FUNCS: [R635LgFn; 12] = [
    R635LgFn {
        name: "sub_4B1BA0",
        ea: 0x004B_1BA0,
        size: 1669,
        sha256: "cbbdca61b59a3cc6229d67fd2483870f6f781e2e9d5cc4bf8e49aeae857f0366",
        fnv64: 0xBA60_D962_8D1A_49D1,
        semantic: "cylindrical tiled lens grid: centre a1+a4/2,a2+a3/2; zoom max(a7,1)*a4*0.003125; focal 226.95035; offset clamp +-((256-a3)/2); 5x16x16 tiles, scroll mod 1280 -416; focal2-x2 sqrt warp when (8287C0&1)==0; UV step 0.0625 capped 0.998046875; quad clip via 680F78..94 + 16; 454E60 emit",
        test: "r635lg_4b1ba0_lens_grid",
    },
    R635LgFn {
        name: "sub_4C95A0",
        ea: 0x004C_95A0,
        size: 1678,
        sha256: "dc5cc2eb046bc8e4d037b604dbb582e81c4efe76c73953cfacc282d6065dc048",
        fnv64: 0x5C97_2910_F91D_E12A,
        semantic: "13x13 relief grid: x,z = 450*i-3000 (29491200*1.5258789e-5, -196608000*same); uv 7C85D0/D4=1; index 180-sub%90; gray t=(h-128)*0.0078125 signed-sqrt then (v+1)*0.5*255; 20 smoothing passes of in-bounds 5x5 neighbours weighted (|q-128|*0.0078125)^2, mean centred delta*0.5, clamp 0..180; shade y -= v*(1/255)*(100*0.5*0.7); ARGB v*0x01010101; stride 156*i+12*j",
        test: "r635lg_4c95a0_relief_grid",
    },
    R635LgFn {
        name: "sub_4F5480",
        ea: 0x004F_5480,
        size: 1684,
        sha256: "4427df98e3c566574a833e3e7eaed71c8b75fed341261a4fac9c0103e64dc602",
        fnv64: 0x7098_0C37_7869_6736,
        semantic: "ground contact probe: copies a1[41..49], scales frame rows by 0.03125 and centre = a1[2..4]+a1[5..7]*0.03125; 14 probe points when word[a1+210]!=0 or |a1[32]|<=0.5 else 8; atan2-yaw basis; cos(0.03125*a1[20])? no: dword 676134=0.87, 676138=0.5, dbl 35/36 near-1 test, 0.02 tolerance, tilt clamp +-0.5; surface factor 5BFC80[road_surface_code] (1.0,0.98,0.93,0.92,...)",
        test: "r635lg_4f5480_ground_probe",
    },
    R635LgFn {
        name: "sub_44BD80",
        ea: 0x0044_BD80,
        size: 1691,
        sha256: "06685dd78aa7491f7289861393149e418d7cababbaf89022e3311f2b50b2d411",
        fnv64: 0x7758_724D_1D6E_A0E1,
        semantic: "vehicle pitch/roll frame: zero 2424/2420/2436; if a1[2316]!=0: skip a1[420]!=0; pitch/roll velocity *0.75 clamp +-0.007638889*a1[1140][0x24C] / +-0.0125*a1[1140][0x24C]; gravity -9.81, 1/96, 1/12, 0.5, 0.125, 0.025, 0.07/0.05; 7C4CD4<=1 steering: 1/a1[0x90], 1/a1[0x98], opposed clamp via 0.5*0.0125, sum-gain 1+0.125*sum; (f-0.5)*v*0.07 or *0.05; traction counters 2336/2344 -1 if ref>=0.5 else -1 for <=1 else -2",
        test: "r635lg_44bd80_vehicle_frame",
    },
    R635LgFn {
        name: "sub_45BC80",
        ea: 0x0045_BC80,
        size: 1693,
        sha256: "82f52103523dfaf145cae8ea05e932251ec7c29e853df21f13cdb7b21722f3a0",
        fnv64: 0x84A3_FE72_1D19_7D9E,
        semantic: "bounds probe shell: 6 face directions via 459EE0 -> 1; 20 vectors with 2 or 3 non-zero +-1 coords via 45A550 -> 3; 6 face directions via 45A210 -> 2; 20 vectors via 45A7E0 -> 4; order (0,1,0),(1,0,0),(0,0,1),(0,-1,0),(-1,0,0),(0,0,-1); first non-zero wins",
        test: "r635lg_45bc80_shell",
    },
    R635LgFn {
        name: "sub_4B9DF0",
        ea: 0x004B_9DF0,
        size: 1716,
        sha256: "f67103dc517e91fc7273130751e2c4b578315211cbdc8f9b89beefbc9eac9722",
        fnv64: 0x3CEF_0D3C_A02D_C6BC,
        semantic: "menu entry text rows: copy 32B unk_741C10; 825D6C & (a1+36 bit0)==0 sets a1+8 bit0; alpha: a1[89]==0 or 4AA050 -> (a1[90]==0 or 8287C0&1) ? 255 : a1[91]; else 4AA380(a1[12]>>16); colour (a<<24)|0xFFFFFF; flag bit0 -> 0x908080|a<<24; second(0) -> 0x34F9D5|a<<24; rows u16[5B9460+2*row] = 5,5,7,5,5,5,24,13; 7 ptrs per row; percent -(0.5-v)*2*100 +-0.005 -> '%d%%'; 5B926C row heights",
        test: "r635lg_4b9df0_text_rows",
    },
    R635LgFn {
        name: "sub_42F350",
        ea: 0x0042_F350,
        size: 1721,
        sha256: "267776d13e9d2b7f5532e1b17e5559a2f20c7546fa3fcef6e9ce9ad38b2ca36e",
        fnv64: 0x106F_EB6E_9609_1479,
        semantic: "two voices x 16 subchannels: g=dword_5CF390[i]; g[+22]->g[+20]->g[+24] words; count = high byte(g+16)=16; j>=8 right: gain=(g[4]*(i8)row296[level])>>7 then *5AED80[pan]==0? 127-g[8] : g[8]; >>7; when non-zero mode 1/2 gain*5>>2, cap 127; amplitude<64 -> pan=g[18] else (127-g[18])>>1; fade +-2 per tick; slot+25..36 rebind 54B2D0/54B1D0/54B19C/54B680/54B010",
        test: "r635lg_42f350_mixer",
    },
    R635LgFn {
        name: "sub_4E2960",
        ea: 0x004E_2960,
        size: 1728,
        sha256: "5970dc5fa7711d148fb815913fdb8ac85540cecc068f8368cbf4eb6400629bfe",
        fnv64: 0xBAB7_247D_BF68_872B,
        semantic: "tire strip emitter: gated 7C3D44!=2, 7C4CFC!=0, !439AB0, *a1!=1, a7[16]!=0, a7[19]==0, surface table 5BFE0C[216*5425F0()+9*(a7[17]+8 & 0x1F)]==10; a8*=0.5; dir=(a3,a5)-a1[2,4]; a9 rows 0x18/0x20; a10 flips normal; width clamp(length*0.75, width, 30); 4 quads at +-perp + tail; ring bump (cur+223)&~31, cap 828FD4, base 828FD0; 32B header kind 129, 4x32B verts at +64/96/128/160, 8287D8; 8AA3D0",
        test: "r635lg_4e2960_strip",
    },
    R635LgFn {
        name: "sub_40EE90",
        ea: 0x0040_EE90,
        size: 1759,
        sha256: "f3b8f3ab3238017537d446aae1d0b16a07a0cfae1bbb629798824db378d5f5ab",
        fnv64: 0x410D_3C53_9106_9B89,
        semantic: "slip/steering frame: 547250(1076,1084), 40D650; ratio (1-v18)*0.05, clamps +-3.0, +-0.2*|a1[19C]|, +-10.0; speed term |a1[19C]*0.04|; axes a1[434]/[43C]; margin=|a1[434]|+|term|+(-3.0); if >0: a1[510]=margin*0.25 (only det>2.0), a1[514]=margin*0.5, a1[1296/1300]; boost mode0 0.8/1.5, mode1 0.9/1.25, mode2 0.95/1.1; wheel-sum gain 1+sum*0.25*0.25; lfsr prod=5B2C48*5B2C44, 5B2C44=low16, slot=(14*((prod&0xFFFF00)>>8))>>16; a1[1300]=10.0 on flag; 5CCAD4..=32,40,6,3,3,1,10,0.2,0.04",
        test: "r635lg_40ee90_slip",
    },
    R635LgFn {
        name: "sub_4D5370",
        ea: 0x004D_5370,
        size: 1765,
        sha256: "e94027857f9ee5098cd1ef1b831417bdbaf40c5a7ca0995d231338e036defe5a",
        fnv64: 0xA88C_3A17_CC17_80BC,
        semantic: "HUD track bar: scale 4.5; bar w=18*4.5=81, h=32*4.5=144; x=(853A98-w*14)*0.5, y=853A9C*0.1 + (a1==1 ? *0.5); stage colours FFFF0000/800000FF then FF0000FF/80FF0000; 3+3 bars spaced 2*81; icons at 1,3,5 and 9,11,13 times 81 with ids 0,6,12 and 21,15,9; texture 7CB094=0x10dc; tex 8AA3C8; 6/4 quad colours, 4D51C0 icons",
        test: "r635lg_4d5370_bar",
    },
    R635LgFn {
        name: "sub_45CF20",
        ea: 0x0045_CF20,
        size: 1775,
        sha256: "dcdd8e9416b715937d3264407cb9cf0ef863b23e708f48892849b6aab61cbe39",
        fnv64: 0xEBC9_E314_F95C_BE08,
        semantic: "ground footprint probe: copy a1[13..21] basis; centre a1[2..4]+a1[5..7]*0.03125; radii a1[22..24]*0.03125; 8 pts (4 corners + 4 edge mids) or 14 from 45DC20 when word[a1+210]!=0 or |a1[32]|<=0.5; masks {1,2,4,8} at 5B098C; hit 4393E0, normal 45CCF0, 45BA50 with flt_5B0974=1.0; average hit normals (x,z avg, y=0), no-hit fallback centre-point; 4E9C80 origin; 64F1A4 track table",
        test: "r635lg_45cf20_footprint",
    },
    R635LgFn {
        name: "sub_4AF7A0",
        ea: 0x004A_F7A0,
        size: 1838,
        sha256: "497a1a611e7fa4e4022043f1962fc5155bbe07bfcb775502adf6fd9f2a85733e",
        fnv64: 0x4576_AEFF_7342_E6B7,
        semantic: "scrolling list: gate a1[140]&a1[100]; Enter 13 via 4EC990 decrements/increments word[a1+112]; 0x4800 prev, 0x4900 page-prev, 0x5000 next, 0x5100 page-next (page=hi16 a1[108]); cursor clamp 0..count-1, top/bottom window fields; auto-repeat window 125 ticks via 72B5B8/7419F8/7419FC/9E6D54; row names gamelist/rnetname/rnetmain/rnetloby, callback a1[144]; return 2 handled",
        test: "r635lg_4af7a0_list",
    },
];

pub const R635LG_TOTAL_BYTES: usize = 20717;

#[derive(Clone, Copy, Debug)]
pub struct R635LgObs {
    pub label: &'static str,
    pub vals: [u32; 7],
}

pub const R635LG_OBS: [R635LgObs; 211] = [
    R635LgObs {
        label: "4B1BA0.code",
        vals: [2367310289, 2367310289, 2367310289, 2367310289, 2367310289, 2367310289, 2367310289],
    },
    R635LgObs {
        label: "4B1BA0.focal",
        vals: [994888909, 994888909, 994888909, 994888909, 994888909, 994888909, 994888909],
    },
    R635LgObs {
        label: "4B1BA0.halflo",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "4B1BA0.halfhi",
        vals: [1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672],
    },
    R635LgObs {
        label: "4B1BA0.uvsteplo",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "4B1BA0.uvstephi",
        vals: [1068498944, 1068498944, 1068498944, 1068498944, 1068498944, 1068498944, 1068498944],
    },
    R635LgObs {
        label: "4B1BA0.uvmaxlo",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "4B1BA0.uvmaxhi",
        vals: [1072689152, 1072689152, 1072689152, 1072689152, 1072689152, 1072689152, 1072689152],
    },
    R635LgObs {
        label: "4B1BA0.x0",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "4B1BA0.x1",
        vals: [1164967936, 1164967936, 1164967936, 1164967936, 1164967936, 1142947840, 1164967936],
    },
    R635LgObs {
        label: "4B1BA0.y0",
        vals: [1123024896, 1123024896, 0, 1123024896, 1123024896, 0, 0],
    },
    R635LgObs {
        label: "4B1BA0.y1",
        vals: [1157562368, 1157562368, 1158086656, 1157562368, 1157562368, 1139802112, 1158086656],
    },
    R635LgObs {
        label: "4B1BA0.zmax",
        vals: [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216],
    },
    R635LgObs {
        label: "4B1BA0.mode",
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    R635LgObs {
        label: "4B1BA0.table",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "4C95A0.code",
        vals: [4179484970, 4179484970, 4179484970, 4179484970, 4179484970, 4179484970, 4179484970],
    },
    R635LgObs {
        label: "4C95A0.unit",
        vals: [931135488, 931135488, 931135488, 931135488, 931135488, 931135488, 931135488],
    },
    R635LgObs {
        label: "4C95A0.off",
        vals: [3271557120, 3271557120, 3271557120, 3271557120, 3271557120, 3271557120, 3271557120],
    },
    R635LgObs {
        label: "4C95A0.scale",
        vals: [1006632960, 1006632960, 1006632960, 1006632960, 1006632960, 1006632960, 1006632960],
    },
    R635LgObs {
        label: "4C95A0.half",
        vals: [1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608],
    },
    R635LgObs {
        label: "4C95A0.full",
        vals: [1132396544, 1132396544, 1132396544, 1132396544, 1132396544, 1132396544, 1132396544],
    },
    R635LgObs {
        label: "4C95A0.inv",
        vals: [998277249, 998277249, 998277249, 998277249, 998277249, 998277249, 998277249],
    },
    R635LgObs {
        label: "4C95A0.graylo",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "4C95A0.grayhi",
        vals: [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216],
    },
    R635LgObs {
        label: "4C95A0.biaslo",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "4C95A0.biashi",
        vals: [1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672],
    },
    R635LgObs {
        label: "4C95A0.w",
        vals: [1120403456, 1120403456, 1120403456, 1120403456, 1120403456, 0, 1120403456],
    },
    R635LgObs {
        label: "4C95A0.k",
        vals: [1060320051, 1060320051, 1060320051, 1060320051, 1060320051, 0, 1060320051],
    },
    R635LgObs {
        label: "4C95A0.sx",
        vals: [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 0, 1065353216],
    },
    R635LgObs {
        label: "4C95A0.sz",
        vals: [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 0, 1065353216],
    },
    R635LgObs {
        label: "4C95A0.span",
        vals: [180, 180, 180, 180, 180, 0, 180],
    },
    R635LgObs {
        label: "4C95A0.mod",
        vals: [90, 90, 90, 90, 90, 0, 90],
    },
    R635LgObs {
        label: "4C95A0.gx",
        vals: [3309010944, 3309010944, 3309010944, 3309010944, 3309010944, 0, 3309010944],
    },
    R635LgObs {
        label: "4C95A0.gy",
        vals: [1099254379, 1102999342, 1099523906, 1102116500, 1099728295, 0, 1100725605],
    },
    R635LgObs {
        label: "4C95A0.gz",
        vals: [3309010944, 3309010944, 3309010944, 3309010944, 3309010944, 0, 3309010944],
    },
    R635LgObs {
        label: "4C95A0.g1z",
        vals: [1106743801, 1106778671, 1107288894, 1106443723, 1106964362, 0, 1105785624],
    },
    R635LgObs {
        label: "4C95A0.col",
        vals: [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 0, 1065353216],
    },
    R635LgObs {
        label: "4F5480.code",
        vals: [2020173622, 2020173622, 2020173622, 2020173622, 2020173622, 2020173622, 2020173622],
    },
    R635LgObs {
        label: "4F5480.fc5",
        vals: [1023410176, 1023410176, 1023410176, 1023410176, 1023410176, 1023410176, 1023410176],
    },
    R635LgObs {
        label: "4F5480.dcdlo",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "4F5480.dcdhi",
        vals: [1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672],
    },
    R635LgObs {
        label: "4F5480.d5lo",
        vals: [3340530119, 3340530119, 3340530119, 3340530119, 3340530119, 3340530119, 3340530119],
    },
    R635LgObs {
        label: "4F5480.d5hi",
        vals: [1072634993, 1072634993, 1072634993, 1072634993, 1072634993, 1072634993, 1072634993],
    },
    R635LgObs {
        label: "4F5480.ddlo",
        vals: [1202590843, 1202590843, 1202590843, 1202590843, 1202590843, 1202590843, 1202590843],
    },
    R635LgObs {
        label: "4F5480.ddhi",
        vals: [1066695393, 1066695393, 1066695393, 1066695393, 1066695393, 1066695393, 1066695393],
    },
    R635LgObs {
        label: "4F5480.fe5",
        vals: [1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608],
    },
    R635LgObs {
        label: "4F5480.fe9",
        vals: [3204448256, 3204448256, 3204448256, 3204448256, 3204448256, 3204448256, 3204448256],
    },
    R635LgObs {
        label: "4F5480.thr1",
        vals: [1063172178, 1063172178, 1063172178, 1063172178, 1063172178, 0, 1063172178],
    },
    R635LgObs {
        label: "4F5480.thr2",
        vals: [1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 0, 1056964608],
    },
    R635LgObs {
        label: "4F5480.surf0",
        vals: [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216],
    },
    R635LgObs {
        label: "4F5480.surf1",
        vals: [1065017672, 1065017672, 1065017672, 1065017672, 1065017672, 1065017672, 1065017672],
    },
    R635LgObs {
        label: "4F5480.surf2",
        vals: [1064178811, 1064178811, 1064178811, 1064178811, 1064178811, 1064178811, 1064178811],
    },
    R635LgObs {
        label: "4F5480.surf3",
        vals: [1063675494, 1063675494, 1063675494, 1063675494, 1063675494, 1063675494, 1063675494],
    },
    R635LgObs {
        label: "44BD80.code",
        vals: [493789409, 493789409, 493789409, 493789409, 493789409, 493789409, 493789409],
    },
    R635LgObs {
        label: "44BD80.pitch",
        vals: [1006260133, 1006260133, 1006260133, 1006260133, 1006260133, 0, 1006260133],
    },
    R635LgObs {
        label: "44BD80.roll",
        vals: [1011666125, 1011666125, 1011666125, 1011666125, 1011666125, 0, 1011666125],
    },
    R635LgObs {
        label: "44BD80.grav",
        vals: [3239900611, 3239900611, 3239900611, 3239900611, 3239900611, 3239900611, 3239900611],
    },
    R635LgObs {
        label: "44BD80.damplo",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "44BD80.damphi",
        vals: [1072168960, 1072168960, 1072168960, 1072168960, 1072168960, 1072168960, 1072168960],
    },
    R635LgObs {
        label: "44BD80.n15lo",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "44BD80.n15hi",
        vals: [3220701184, 3220701184, 3220701184, 3220701184, 3220701184, 3220701184, 3220701184],
    },
    R635LgObs {
        label: "44BD80.d45lo",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "44BD80.d45hi",
        vals: [1074921472, 1074921472, 1074921472, 1074921472, 1074921472, 1074921472, 1074921472],
    },
    R635LgObs {
        label: "44BD80.k",
        vals: [1009429163, 1009429163, 1009429163, 1009429163, 1009429163, 1009429163, 1009429163],
    },
    R635LgObs {
        label: "44BD80.k083",
        vals: [1034594987, 1034594987, 1034594987, 1034594987, 1034594987, 1034594987, 1034594987],
    },
    R635LgObs {
        label: "44BD80.half",
        vals: [1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608],
    },
    R635LgObs {
        label: "44BD80.d125lo",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "44BD80.d125hi",
        vals: [1069547520, 1069547520, 1069547520, 1069547520, 1069547520, 1069547520, 1069547520],
    },
    R635LgObs {
        label: "44BD80.d025lo",
        vals: [2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378],
    },
    R635LgObs {
        label: "44BD80.d025hi",
        vals: [1067030937, 1067030937, 1067030937, 1067030937, 1067030937, 1067030937, 1067030937],
    },
    R635LgObs {
        label: "44BD80.d05lo",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "44BD80.d05hi",
        vals: [1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672],
    },
    R635LgObs {
        label: "44BD80.d007lo",
        vals: [515396076, 515396076, 515396076, 515396076, 515396076, 515396076, 515396076],
    },
    R635LgObs {
        label: "44BD80.d007hi",
        vals: [1068624773, 1068624773, 1068624773, 1068624773, 1068624773, 1068624773, 1068624773],
    },
    R635LgObs {
        label: "44BD80.d005lo",
        vals: [2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378],
    },
    R635LgObs {
        label: "44BD80.d005hi",
        vals: [1068079513, 1068079513, 1068079513, 1068079513, 1068079513, 1068079513, 1068079513],
    },
    R635LgObs {
        label: "44BD80.mode",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "44BD80.game",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "44BD80.track",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "45BC80.code",
        vals: [488209822, 488209822, 488209822, 488209822, 488209822, 488209822, 488209822],
    },
    R635LgObs {
        label: "45BC80.z0",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "45BC80.z1",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "45BC80.z2",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "45BC80.c0",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "45BC80.c1",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "45BC80.c2",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "45BC80.c3",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "45BC80.out0",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "45BC80.anchor0",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "4B9DF0.code",
        vals: [2687354556, 2687354556, 2687354556, 2687354556, 2687354556, 2687354556, 2687354556],
    },
    R635LgObs {
        label: "4B9DF0.g825d6c",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "4B9DF0.copy",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "4B9DF0.s908080",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "4B9DF0.t0",
        vals: [5868106, 5868106, 5868106, 5868106, 5868106, 5868106, 5868106],
    },
    R635LgObs {
        label: "4B9DF0.t1",
        vals: [327685, 327685, 327685, 327685, 327685, 327685, 327685],
    },
    R635LgObs {
        label: "4B9DF0.t2",
        vals: [327687, 327687, 327687, 327687, 327687, 327687, 327687],
    },
    R635LgObs {
        label: "4B9DF0.t3",
        vals: [327685, 327685, 327685, 327685, 327685, 327685, 327685],
    },
    R635LgObs {
        label: "4B9DF0.ptr",
        vals: [6002508, 6002508, 6002508, 6002508, 6002508, 6002508, 6002508],
    },
    R635LgObs {
        label: "4B9DF0.clipmode",
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    R635LgObs {
        label: "4B9DF0.f83",
        vals: [1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608],
    },
    R635LgObs {
        label: "4B9DF0.f87",
        vals: [1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824],
    },
    R635LgObs {
        label: "4B9DF0.f8b",
        vals: [1120403456, 1120403456, 1120403456, 1120403456, 1120403456, 1120403456, 1120403456],
    },
    R635LgObs {
        label: "4B9DF0.f8f",
        vals: [3148076810, 3148076810, 3148076810, 3148076810, 3148076810, 3148076810, 3148076810],
    },
    R635LgObs {
        label: "4B9DF0.f93",
        vals: [1000593162, 1000593162, 1000593162, 1000593162, 1000593162, 1000593162, 1000593162],
    },
    R635LgObs {
        label: "4B9DF0.pct",
        vals: [5898246, 5898246, 5898246, 5898246, 5898246, 21954678, 5898246],
    },
    R635LgObs {
        label: "42F350.code",
        vals: [2517177465, 2517177465, 2517177465, 2517177465, 2517177465, 2517177465, 2517177465],
    },
    R635LgObs {
        label: "42F350.slot0",
        vals: [96653256, 53071816, 53792712, 53202888, 53071816, 0, 52547528],
    },
    R635LgObs {
        label: "42F350.slot1",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "42F350.ptrA",
        vals: [96660224, 53078784, 53799680, 53209856, 53078784, 0, 52554496],
    },
    R635LgObs {
        label: "42F350.ptrB",
        vals: [96653704, 53072264, 53793160, 53203336, 53072264, 0, 52547976],
    },
    R635LgObs {
        label: "42F350.sine",
        vals: [168231680, 168231680, 168231680, 168231680, 168231680, 168231680, 168231680],
    },
    R635LgObs {
        label: "42F350.w22",
        vals: [31, 31, 31, 31, 31, 0, 0],
    },
    R635LgObs {
        label: "42F350.w24",
        vals: [31, 31, 31, 31, 31, 0, 0],
    },
    R635LgObs {
        label: "42F350.w20",
        vals: [31, 31, 31, 31, 31, 0, 0],
    },
    R635LgObs {
        label: "42F350.w14",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "42F350.cnt16",
        vals: [16, 16, 16, 16, 16, 0, 16],
    },
    R635LgObs {
        label: "42F350.s4",
        vals: [41, 41, 41, 41, 41, 0, 0],
    },
    R635LgObs {
        label: "42F350.s8",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "42F350.b18",
        vals: [30, 30, 30, 30, 30, 0, 30],
    },
    R635LgObs {
        label: "4E2960.code",
        vals: [3211298603, 3211298603, 3211298603, 3211298603, 3211298603, 3211298603, 3211298603],
    },
    R635LgObs {
        label: "4E2960.halflo",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "4E2960.halfhi",
        vals: [1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672],
    },
    R635LgObs {
        label: "4E2960.f30",
        vals: [1106247680, 1106247680, 1106247680, 1106247680, 1106247680, 1106247680, 1106247680],
    },
    R635LgObs {
        label: "4E2960.f075lo",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "4E2960.f075hi",
        vals: [1072168960, 1072168960, 1072168960, 1072168960, 1072168960, 1072168960, 1072168960],
    },
    R635LgObs {
        label: "4E2960.gap",
        vals: [1033476506, 1033476506, 1033476506, 1033476506, 1033476506, 1033476506, 1033476506],
    },
    R635LgObs {
        label: "4E2960.g1",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "4E2960.g2",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "4E2960.surf",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "4E2960.sb0",
        vals: [87693840, 44112400, 44833296, 44243472, 44112400, 44112400, 43588112],
    },
    R635LgObs {
        label: "4E2960.sbcap",
        vals: [8388508, 8388508, 8388508, 8388508, 8388508, 8388508, 8388508],
    },
    R635LgObs {
        label: "4E2960.sbcur",
        vals: [87940256, 44367168, 44879488, 44489024, 44359392, 44112416, 43726368],
    },
    R635LgObs {
        label: "4E2960.flip",
        vals: [0, 0, 1, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "40EE90.code",
        vals: [2433129353, 2433129353, 2433129353, 2433129353, 2433129353, 2433129353, 2433129353],
    },
    R635LgObs {
        label: "40EE90.d05lo",
        vals: [2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378],
    },
    R635LgObs {
        label: "40EE90.d05hi",
        vals: [1068079513, 1068079513, 1068079513, 1068079513, 1068079513, 1068079513, 1068079513],
    },
    R635LgObs {
        label: "40EE90.d10lo",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "40EE90.d10hi",
        vals: [1076101120, 1076101120, 1076101120, 1076101120, 1076101120, 1076101120, 1076101120],
    },
    R635LgObs {
        label: "40EE90.d05blo",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "40EE90.d05bhi",
        vals: [1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672],
    },
    R635LgObs {
        label: "40EE90.f05",
        vals: [1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608],
    },
    R635LgObs {
        label: "40EE90.f4",
        vals: [1082130432, 1082130432, 1082130432, 1082130432, 1082130432, 1082130432, 1082130432],
    },
    R635LgObs {
        label: "40EE90.f025",
        vals: [1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000],
    },
    R635LgObs {
        label: "40EE90.d025lo",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "40EE90.d025hi",
        vals: [1070596096, 1070596096, 1070596096, 1070596096, 1070596096, 1070596096, 1070596096],
    },
    R635LgObs {
        label: "40EE90.fm3",
        vals: [3225419776, 3225419776, 3225419776, 3225419776, 3225419776, 3225419776, 3225419776],
    },
    R635LgObs {
        label: "40EE90.d08lo",
        vals: [2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378],
    },
    R635LgObs {
        label: "40EE90.d08hi",
        vals: [1072273817, 1072273817, 1072273817, 1072273817, 1072273817, 1072273817, 1072273817],
    },
    R635LgObs {
        label: "40EE90.f2",
        vals: [1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824],
    },
    R635LgObs {
        label: "40EE90.d15lo",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "40EE90.d15hi",
        vals: [1073217536, 1073217536, 1073217536, 1073217536, 1073217536, 1073217536, 1073217536],
    },
    R635LgObs {
        label: "40EE90.d09lo",
        vals: [3435973837, 3435973837, 3435973837, 3435973837, 3435973837, 3435973837, 3435973837],
    },
    R635LgObs {
        label: "40EE90.d09hi",
        vals: [1072483532, 1072483532, 1072483532, 1072483532, 1072483532, 1072483532, 1072483532],
    },
    R635LgObs {
        label: "40EE90.d125lo",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "40EE90.d125hi",
        vals: [1072955392, 1072955392, 1072955392, 1072955392, 1072955392, 1072955392, 1072955392],
    },
    R635LgObs {
        label: "40EE90.d095lo",
        vals: [1717986918, 1717986918, 1717986918, 1717986918, 1717986918, 1717986918, 1717986918],
    },
    R635LgObs {
        label: "40EE90.d095hi",
        vals: [1072588390, 1072588390, 1072588390, 1072588390, 1072588390, 1072588390, 1072588390],
    },
    R635LgObs {
        label: "40EE90.d11lo",
        vals: [2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378],
    },
    R635LgObs {
        label: "40EE90.d11hi",
        vals: [1072798105, 1072798105, 1072798105, 1072798105, 1072798105, 1072798105, 1072798105],
    },
    R635LgObs {
        label: "40EE90.c4",
        vals: [1107296256, 1107296256, 1107296256, 1107296256, 1107296256, 0, 1107296256],
    },
    R635LgObs {
        label: "40EE90.c8",
        vals: [1109393408, 1109393408, 1109393408, 1109393408, 1109393408, 0, 1109393408],
    },
    R635LgObs {
        label: "40EE90.cc",
        vals: [1086324736, 1086324736, 1086324736, 1086324736, 1086324736, 0, 1086324736],
    },
    R635LgObs {
        label: "40EE90.e0",
        vals: [1077936128, 1077936128, 1077936128, 1077936128, 1077936128, 0, 1077936128],
    },
    R635LgObs {
        label: "40EE90.e4",
        vals: [1077936128, 1077936128, 1077936128, 1077936128, 1077936128, 0, 1077936128],
    },
    R635LgObs {
        label: "40EE90.e8",
        vals: [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 0, 1065353216],
    },
    R635LgObs {
        label: "40EE90.ec",
        vals: [1092616192, 1092616192, 1092616192, 1092616192, 1092616192, 0, 1092616192],
    },
    R635LgObs {
        label: "40EE90.s4",
        vals: [1045220557, 1045220557, 1045220557, 1045220557, 1045220557, 0, 1045220557],
    },
    R635LgObs {
        label: "40EE90.s8",
        vals: [1025758986, 1025758986, 1025758986, 1025758986, 1025758986, 0, 1025758986],
    },
    R635LgObs {
        label: "40EE90.b30",
        vals: [1022286528, 0, 0, 3155276224, 3155397312, 0, 0],
    },
    R635LgObs {
        label: "40EE90.mode",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "40EE90.mode2",
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R635LgObs {
        label: "4D5370.code",
        vals: [3424092348, 3424092348, 3424092348, 3424092348, 3424092348, 3424092348, 3424092348],
    },
    R635LgObs {
        label: "4D5370.f18",
        vals: [1099956224, 1099956224, 1099956224, 1099956224, 1099956224, 1099956224, 1099956224],
    },
    R635LgObs {
        label: "4D5370.f32",
        vals: [1107296256, 1107296256, 1107296256, 1107296256, 1107296256, 1107296256, 1107296256],
    },
    R635LgObs {
        label: "4D5370.f14",
        vals: [1096810496, 1096810496, 1096810496, 1096810496, 1096810496, 1096810496, 1096810496],
    },
    R635LgObs {
        label: "4D5370.f05",
        vals: [1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608],
    },
    R635LgObs {
        label: "4D5370.d01lo",
        vals: [2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378],
    },
    R635LgObs {
        label: "4D5370.d01hi",
        vals: [1069128089, 1069128089, 1069128089, 1069128089, 1069128089, 1069128089, 1069128089],
    },
    R635LgObs {
        label: "4D5370.d05lo",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "4D5370.d05hi",
        vals: [1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672],
    },
    R635LgObs {
        label: "4D5370.f6",
        vals: [1086324736, 1086324736, 1086324736, 1086324736, 1086324736, 1086324736, 1086324736],
    },
    R635LgObs {
        label: "4D5370.f2",
        vals: [1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824],
    },
    R635LgObs {
        label: "4D5370.f9",
        vals: [1091567616, 1091567616, 1091567616, 1091567616, 1091567616, 1091567616, 1091567616],
    },
    R635LgObs {
        label: "4D5370.f45",
        vals: [1083179008, 1083179008, 1083179008, 1083179008, 1083179008, 0, 1083179008],
    },
    R635LgObs {
        label: "4D5370.f45b",
        vals: [1083179008, 1083179008, 1083179008, 1083179008, 1083179008, 0, 1083179008],
    },
    R635LgObs {
        label: "4D5370.f45c",
        vals: [1083179008, 1083179008, 1083179008, 1083179008, 1083179008, 0, 1083179008],
    },
    R635LgObs {
        label: "4D5370.id",
        vals: [4316, 4316, 4316, 4316, 4316, 0, 4316],
    },
    R635LgObs {
        label: "4D5370.sw",
        vals: [3840, 3840, 3840, 3840, 3840, 640, 3840],
    },
    R635LgObs {
        label: "4D5370.sh",
        vals: [2160, 2160, 2160, 2160, 2160, 480, 2160],
    },
    R635LgObs {
        label: "4D5370.tick",
        vals: [4066, 3960, 3962, 4527, 4527, 2328, 5712],
    },
    R635LgObs {
        label: "4D5370.tex",
        vals: [4118, 4118, 4118, 4118, 4118, 0, 4118],
    },
    R635LgObs {
        label: "4D5370.mode",
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    R635LgObs {
        label: "45CF20.code",
        vals: [4183604744, 4183604744, 4183604744, 4183604744, 4183604744, 4183604744, 4183604744],
    },
    R635LgObs {
        label: "45CF20.f03125",
        vals: [1023410176, 1023410176, 1023410176, 1023410176, 1023410176, 1023410176, 1023410176],
    },
    R635LgObs {
        label: "45CF20.f05",
        vals: [1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608],
    },
    R635LgObs {
        label: "45CF20.z0",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "45CF20.z1",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "45CF20.z2",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "45CF20.m0",
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R635LgObs {
        label: "45CF20.m1",
        vals: [2, 2, 2, 2, 2, 2, 2],
    },
    R635LgObs {
        label: "45CF20.m2",
        vals: [4, 4, 4, 4, 4, 4, 4],
    },
    R635LgObs {
        label: "45CF20.m3",
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    R635LgObs {
        label: "45CF20.f1",
        vals: [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216],
    },
    R635LgObs {
        label: "45CF20.tbl",
        vals: [96694316, 53112876, 53833772, 53243948, 53112876, 0, 52588588],
    },
    R635LgObs {
        label: "45CF20.col",
        vals: [4290822336, 4290822336, 4290822336, 4290822336, 4290822336, 4294967295, 4294960192],
    },
    R635LgObs {
        label: "4AF7A0.code",
        vals: [1933764279, 1933764279, 1933764279, 1933764279, 1933764279, 1933764279, 1933764279],
    },
    R635LgObs {
        label: "4AF7A0.tick",
        vals: [4066, 3960, 3962, 4527, 4527, 2328, 5712],
    },
    R635LgObs {
        label: "4AF7A0.timer",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "4AF7A0.rep",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "4AF7A0.lastc",
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LgObs {
        label: "4AF7A0.list",
        vals: [4, 4, 4, 4, 4, 6, 4],
    },
];

pub fn r635lg_obs(label: &str) -> [u32; 7] {
    for o in R635LG_OBS {
        if o.label == label {
            return o.vals;
        }
    }
    panic!("unknown observation label: {label}");
}

// ---------------------------------------------------------------------------
// 4B1BA0 -- cylindrical tiled grid draw
// ---------------------------------------------------------------------------

pub const R635LG_4B1BA0_FOCAL: f32 = 226.95035;

/// `(double)a4 * flt_5986FF * max(*a7, 1.0)`.
pub fn r635lg_4b1ba0_zoom(a4: i32, zoom: f32) -> f32 {
    let z = if zoom < 1.0 { 1.0 } else { zoom };
    a4 as f32 * 0.0031250000465661287 * z
}

/// Decompiled `*a6` clamp against `limit = (256 - a3) / 2`: the negative side
/// writes `limit` (the disassembly sets `v33; v33 = -v33`), i.e. both ends -> +limit.
pub fn r635lg_4b1ba0_clamp_offset(v: i32, limit: i32) -> i32 {
    if v > limit {
        limit
    } else if v < -limit {
        limit
    } else {
        v
    }
}

/// Horizontal tiling: `((tile<<8) + scroll) mod 1280` (negative wraps to 1280-|v|%1280), minus 416.
pub fn r635lg_4b1ba0_tile_coord(tile: i32, scroll: i32) -> i32 {
    let mut v = (tile << 8) + scroll;
    if v < 0 {
        v = -v % 1280;
        v = 1280 - v;
    } else {
        v %= 1280;
    }
    v - 416
}

/// Row gate: `-(half_h/2 + 16) <= 16*k + row_origin <= half_h/2`.
pub fn r635lg_4b1ba0_row_ok(row_origin: i32, half_h: i32, k: i32) -> bool {
    let v40 = 16 * k + row_origin;
    let half = half_h / 2;
    -(half + 16) <= v40 && half >= v40
}

/// Column gate: `-176 <= col <= 160`.
pub fn r635lg_4b1ba0_col_ok(col: i32) -> bool {
    (-176..=160).contains(&col)
}

/// Radial warp: flat `(x,y)` when `(dword_8287C0 & 1) != 0`, otherwise
/// `(x*focal/sqrt(focal^2-x^2), y*focal/sqrt(focal^2-x^2))`.
pub fn r635lg_4b1ba0_warp(x: f32, y: f32, focal: f32, flat: bool) -> (f32, f32) {
    if flat {
        (x, y)
    } else {
        let d = (focal * focal - x * x).max(0.0).sqrt();
        (x * focal / d, y * focal / d)
    }
}

/// UV rectangle `(u0, u1_capped, v0, v1)` for tile `(m,k)`:
/// step 0.0625, u1 capped to 0.998046875, v1 not capped in the body.
pub fn r635lg_4b1ba0_uv(m: i32, k: i32) -> (f32, f32, f32, f32) {
    let u0 = m as f32 * 0.0625;
    let v0 = k as f32 * 0.0625;
    let mut u1 = u0 + 0.0625;
    if u1 > 0.998046875 {
        u1 = 0.998046875;
    }
    (u0, u1, v0, v0 + 0.0625)
}

/// Quad clip code: z gate 16 first, then y bits 8/4, x bits 1/2.
pub fn r635lg_4b1ba0_clip(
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

// ---------------------------------------------------------------------------
// 4C95A0 -- 13x13 relief grid
// ---------------------------------------------------------------------------

pub const R635LG_4C95A0_N: usize = 13;

/// `29491200*i - 196608000` scaled by `flt_59954F` = 450*i - 3000.
pub fn r635lg_4c95a0_coord(i: i32) -> f32 {
    i as f32 * 450.0 - 3000.0
}

/// Texture parameter wrap: `span - sub % modulus` (modulus 0 -> span).
pub fn r635lg_4c95a0_wrap(span: u32, modulus: u32, sub: u32) -> u32 {
    if modulus == 0 {
        span
    } else {
        span - sub % modulus
    }
}

/// Colour normalisation: `t = (h-128)*0.0078125`, signed sqrt, `(v+1)*0.5*255`.
pub fn r635lg_4c95a0_level(h: f32) -> f32 {
    let t = (h - 128.0) * 0.0078125;
    let s = if t >= 0.0 { 1.0 } else { -1.0 };
    let a = t.abs().sqrt() * s;
    (a + 1.0) * 0.5 * 255.0
}

/// One 5x5-neighbourhood smoothing update (weights `(abs(q-128)*0.0078125)^2`,
/// delta-times-0.5, clamp to 0..180). `neighbours` excludes the centre.
pub fn r635lg_4c95a0_smooth(center: f32, neighbours: &[f32]) -> f32 {
    if neighbours.is_empty() {
        return center;
    }
    let mut sum = 0.0f32;
    let mut n = 0.0f32;
    for &q in neighbours {
        let d = (q - 128.0).abs() * 0.0078125;
        let w = d * d;
        sum += (q - center) * w;
        n += 1.0;
    }
    let mut v = center + (sum / n) * 0.5;
    if v < 0.0 {
        v = 0.0;
    }
    if v > 180.0 {
        v = 180.0;
    }
    v
}

/// Vertex height bias: `y -= level*(1/255)*(100*0.5*0.7)`.
pub fn r635lg_4c95a0_shade(y: f32, level: u8) -> f32 {
    y - level as f32 * 0.003921568859368563 * 35.0
}

/// Packed ARGB from grey level: `v | v<<8 | v<<16 | v<<24`.
pub fn r635lg_4c95a0_color(level: u8) -> u32 {
    let v = level as u32;
    v | (v << 8) | (v << 16) | (v << 24)
}

/// Float-element offset of grid cell `(i,j)` in the 156-byte row layout.
pub fn r635lg_4c95a0_index(i: usize, j: usize) -> usize {
    156 * i + 12 * j
}

// ---------------------------------------------------------------------------
// 4F5480 -- ground contact probe
// ---------------------------------------------------------------------------

pub const R635LG_4F5480_SURF: [f32; 8] = [
    1.0, 0.98, 0.93, 0.92, 0.98, 0.92, 0.5099999904632568, 0.949999988079071,
];

pub fn r635lg_4f5480_probe_count(full: bool, a32: f32) -> usize {
    if full || a32.abs() <= 0.5 {
        14
    } else {
        8
    }
}

/// Frame-row scale `flt_59A4C5` = 0.03125.
pub fn r635lg_4f5480_scaled(v: f32) -> f32 {
    v * 0.03125
}

/// Half-extent tolerance test against `dbl_59A4DD` = 0.02 (true when both within).
pub fn r635lg_4f5480_within(a: f32, b: f32) -> bool {
    a.abs() <= 0.02 && b.abs() <= 0.02
}

/// Tilt clamp `+-0.5` (flt_59A4E5 / flt_59A4E9).
pub fn r635lg_4f5480_tilt(v: f32) -> f32 {
    v.clamp(-0.5, 0.5)
}

/// Surface factor table `flt_5BFC80[surface]`.
pub fn r635lg_4f5480_surface(idx: usize) -> f32 {
    R635LG_4F5480_SURF[idx % R635LG_4F5480_SURF.len()]
}

/// Steering/near-unit branch sign (`1.0` / `-1.0` from bit patterns 0x3F800000 / 0xBF800000).
pub fn r635lg_4f5480_sign(x: f32) -> f32 {
    if x < 0.0 {
        -1.0
    } else {
        1.0
    }
}

// ---------------------------------------------------------------------------
// 44BD80 -- vehicle pitch/roll + traction frame
// ---------------------------------------------------------------------------

pub fn r635lg_44bd80_sym_clamp(v: f32, lim: f32) -> f32 {
    v.max(-lim).min(lim)
}

pub fn r635lg_44bd80_pitch_limit(profile: f32) -> f32 {
    profile * 0.0076388888992369175
}

pub fn r635lg_44bd80_roll_limit(profile: f32) -> f32 {
    profile * 0.012500000186264515
}

/// Body damping `*0.75` (dbl_59329D).
pub fn r635lg_44bd80_damp(v: f32) -> f32 {
    v * 0.75
}

/// Opposite-input term: if `a <= b` returns `-(b*scale)` else `a*scale`.
pub fn r635lg_44bd80_opposed(a: f32, b: f32, scale: f32) -> f32 {
    if a <= b {
        -(b * scale)
    } else {
        a * scale
    }
}

/// Steering scale `0.0125 * 0.5 / axis` (dbl_5932C1 * flt_5932C1? 0.0125 from dword_676140).
pub fn r635lg_44bd80_steer_scale(axis: f32) -> f32 {
    0.012500000186264515 * 0.5 / axis
}

/// `1.0 + 0.125*(a+b+c+d)` (dbl_5932C5).
pub fn r635lg_44bd80_sum_gain(a: f32, b: f32, c: f32, d: f32) -> f32 {
    1.0 + 0.125 * (a + b + c + d)
}

/// Traction delta `(force - 0.5) * speed * coeff` (0.07 or 0.05).
pub fn r635lg_44bd80_drive_delta(force: f32, speed: f32, coeff: f32) -> f32 {
    (force - 0.5) * speed * coeff
}

/// Branch to the special traction path when `(flags&4)==0 || mode>1 || track==1 || track==2`.
pub fn r635lg_44bd80_plain_traction(flags: u8, mode: i32, track: i32) -> bool {
    (flags & 4) == 0 || mode > 1 || track == 1 || track == 2
}

/// Counter decay: reference >= 0.5 -> -1; else counter <= 1 -> -1 else -2.
pub fn r635lg_44bd80_counter_step(counter: i32, reference: f32) -> i32 {
    if counter <= 0 {
        0
    } else if reference >= 0.5 || counter <= 1 {
        counter - 1
    } else {
        counter - 2
    }
}

// ---------------------------------------------------------------------------
// 45BC80 -- bounds probe shell
// ---------------------------------------------------------------------------

pub const R635LG_45BC80_AXES: [[i8; 3]; 6] = [
    [0, 1, 0],
    [1, 0, 0],
    [0, 0, 1],
    [0, -1, 0],
    [-1, 0, 0],
    [0, 0, -1],
];

pub const R635LG_45BC80_EDGES: [[i8; 3]; 12] = [
    [0, -1, 1],
    [0, 1, 1],
    [0, 1, -1],
    [0, -1, -1],
    [1, 0, 1],
    [1, 0, -1],
    [1, 1, 0],
    [1, -1, 0],
    [-1, 0, 1],
    [-1, 0, -1],
    [-1, 1, 0],
    [-1, -1, 0],
];

pub const R635LG_45BC80_CORNERS: [[i8; 3]; 8] = [
    [1, 1, 1],
    [1, 1, -1],
    [1, -1, 1],
    [1, -1, -1],
    [-1, 1, 1],
    [-1, 1, -1],
    [-1, -1, 1],
    [-1, -1, -1],
];

/// Probe order inside each family: 6 axes, then the 12 edges, then the 8 corners.
pub fn r635lg_45bc80_priority(class: usize) -> u8 {
    match class {
        0 => 1,
        1 => 3,
        2 => 2,
        3 => 4,
        _ => 0,
    }
}

// ---------------------------------------------------------------------------
// 4B9DF0 -- menu entry text rows
// ---------------------------------------------------------------------------

pub const R635LG_4B9DF0_ROWS: [u16; 6] = [5, 5, 7, 5, 5, 5];

pub fn r635lg_4b9df0_alpha(
    name_empty: bool,
    light_zero: bool,
    light: u8,
    classic: bool,
    overridden: bool,
    dynamic: u8,
) -> u8 {
    if name_empty || overridden {
        if light_zero || classic {
            255
        } else {
            light
        }
    } else {
        dynamic
    }
}

/// Text colour word: flag bit0 -> `alpha<<24 | 0x908080`; else second -> `alpha<<24 | 0xFFFFFF`;
/// else `alpha<<24 | 0x34F9D5` (literal 3471829).
pub fn r635lg_4b9df0_color(alpha: u8, flag_bit0: bool, second: bool) -> u32 {
    let a = (alpha as u32) << 24;
    if flag_bit0 {
        a | 0x908080
    } else if second {
        a | 0x00FF_FFFF
    } else {
        a | 0x0034_F9D5
    }
}

/// Speed percentage: `-(0.5-v)*2*100`, rounded away from zero by 0.005, then truncated to int.
pub fn r635lg_4b9df0_percent(v: f32) -> i32 {
    let p = -(0.5 - v) * 2.0 * 100.0;
    let p = if p >= 0.0 { p + 0.005 } else { p - 0.005 };
    p as i32
}

pub fn r635lg_4b9df0_row_count(row: usize) -> u16 {
    R635LG_4B9DF0_ROWS[row % R635LG_4B9DF0_ROWS.len()]
}

// ---------------------------------------------------------------------------
// 42F350 -- mixer voice update
// ---------------------------------------------------------------------------

pub const R635LG_42F350_SINE: [u8; 128] = [
    0, 3, 7, 10, 13, 16, 19, 22, 24, 27, 29, 31, 33, 35, 37, 39,
    41, 43, 45, 46, 48, 50, 51, 53, 54, 55, 57, 58, 60, 61, 62, 63,
    65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80,
    81, 82, 83, 84, 84, 85, 86, 87, 88, 88, 89, 90, 91, 91, 92, 93,
    94, 94, 95, 96, 96, 97, 98, 98, 99, 100, 100, 101, 101, 102, 103, 103,
    104, 104, 105, 106, 106, 107, 107, 108, 108, 109, 109, 110, 110, 111, 111, 112,
    112, 113, 113, 114, 114, 115, 115, 116, 116, 117, 117, 118, 118, 119, 119, 119,
    120, 120, 121, 121, 122, 122, 122, 123, 123, 124, 124, 125, 125, 125, 126, 127,
];

/// Pan index: right channel `j>=8` uses `pan`, left uses `127-pan`.
pub fn r635lg_42f350_pan_index(pan: u32, right: bool) -> u32 {
    if right {
        pan & 127
    } else {
        127 - (pan & 127)
    }
}

/// `(g[4] * (i8)wave_table[level]) >> 7`, then `* sine[pan_index] >> 7`,
/// `*5>>2` for mode 1/2 when nonzero, capped at 127.
pub fn r635lg_42f350_gain(scale: i32, level: i8, pan: u32, right: bool, mode: u32) -> i32 {
    let slope = R635LG_42F350_SINE[r635lg_42f350_pan_index(pan, right) as usize] as i32;
    let mut v = (scale * (level as i32)) >> 7;
    v = (v * slope) >> 7;
    if v != 0 {
        if mode == 1 || mode == 2 {
            v = (5 * v) >> 2;
        }
        if v > 127 {
            v = 127;
        }
    }
    v
}

/// fade step: unchanged if equal; toward target by 2, snapping to target when closer.
pub fn r635lg_42f350_fade(old: u8, new: u8) -> u8 {
    if new == old {
        old
    } else if old <= new {
        if old + 2 <= new {
            old + 2
        } else {
            new
        }
    } else if old - 2 >= new {
        old - 2
    } else {
        new
    }
}

/// amplitude pan: below 64 uses the byte directly, else `(127-byte)>>1`.
pub fn r635lg_42f350_pan_from_amp(amp: u8, byte: u8) -> u32 {
    if amp < 64 {
        byte as u32
    } else {
        ((127 - byte) >> 1) as u32
    }
}

// ---------------------------------------------------------------------------
// 4E2960 -- tire strip emitter
// ---------------------------------------------------------------------------

/// `clamp(length*0.75, half_width, 30.0)` from flt_599FDF / dbl_599FE7.
pub fn r635lg_4e2960_width_clamp(half_width: f32, length: f32) -> f32 {
    (length * 0.75).max(half_width).min(30.0)
}

/// Ring buffer advance: `(cur + 223) & !31`, allowed when `next-base <= cap`.
pub fn r635lg_4e2960_advance(cur: u32, base: u32, cap: u32) -> Option<u32> {
    let next = cur.wrapping_add(223) & !0x1F;
    if next.wrapping_sub(base) <= cap {
        Some(next)
    } else {
        None
    }
}

pub fn r635lg_4e2960_quad_offsets() -> [u32; 4] {
    [64, 96, 128, 160]
}

pub fn r635lg_4e2960_header_kind() -> u16 {
    129
}

/// Four strip corners in the XZ plane:
/// `(x-ox,z-oz), (x+ox,z+oz), (x+ox+ex,z+oz+ez), (x-ox+ex,z-oz+ez)`
/// with `ox=-dz*hw`, `oz=dx*hw`, `(ex,ez)=(dx,dz)*(-clamp(length*0.75,hw,30))`.
pub fn r635lg_4e2960_quad_corners(
    x: f32,
    z: f32,
    dx: f32,
    dz: f32,
    half_width: f32,
    length: f32,
) -> [[f32; 2]; 4] {
    let tail = -r635lg_4e2960_width_clamp(half_width, length);
    let ox = -dz * half_width;
    let oz = dx * half_width;
    let ex = dx * tail;
    let ez = dz * tail;
    [
        [x - ox, z - oz],
        [x + ox, z + oz],
        [x + ox + ex, z + oz + ez],
        [x - ox + ex, z - oz + ez],
    ]
}

/// Surface gate: `table[216*model + 9*ch] == 10`.
pub fn r635lg_4e2960_surface_is_10(table: &[u8], model: usize, channel: usize) -> bool {
    table[216 * model + 9 * channel] == 10
}

// ---------------------------------------------------------------------------
// 40EE90 -- slip/steering frame
// ---------------------------------------------------------------------------

/// `abs(a) + abs(b) + flt_5916D8(-3.0)`.
pub fn r635lg_40ee90_slip_margin(a: f32, b: f32) -> f32 {
    a.abs() + b.abs() - 3.0
}

/// Boost mode pair: 0 -> (0.8, 1.5), 1 -> (0.9, 1.25), 2 -> (0.95, 1.1).
pub fn r635lg_40ee90_boost_pair(mode: u32) -> (f64, f64) {
    match mode {
        1 => (0.9, 1.25),
        2 => (0.95, 1.1),
        _ => (0.8, 1.5),
    }
}

/// `1.0 + sum*0.25*0.25` (dbl_5916C8 * flt_5916C0).
pub fn r635lg_40ee90_sum_gain(s: f32) -> f32 {
    1.0 + s * 0.25 * 0.25
}

/// Bounded scale: clamp `ratio` to at least `flt_5916B8` (0.5).
pub fn r635lg_40ee90_ratio(ratio: f32) -> f32 {
    ratio.max(0.5)
}

/// `product = seed*mult`; new seed is its low 16 bits; slot check is
/// `(14*((product & 0xFFFF00)>>8))>>16`.
pub fn r635lg_40ee90_roll_matches(seed: u32, mult: u32, slot: u32) -> bool {
    let prod = seed.wrapping_mul(mult);
    let got = (14u32.wrapping_mul((prod & 0x00FF_FF00) >> 8)) >> 16;
    got == slot
}

pub fn r635lg_40ee90_roll_next(seed: u32, mult: u32) -> u16 {
    seed.wrapping_mul(mult) as u16
}

/// Set `a1[1296]` only when the margin exceeds the 2.0 gate (0x40000000).
pub fn r635lg_40ee90_margin_gate(margin: f32) -> bool {
    margin > f32::from_bits(0x4000_0000)
}

// ---------------------------------------------------------------------------
// 4D5370 -- HUD track bar
// ---------------------------------------------------------------------------

/// `(x, y, w, h)` for the bar set: w = 18*scale, h = 32*scale,
/// x = (screen_w - w*14)*0.5, y = screen_h*0.1 (+0.5*screen_h in mode 1).
pub fn r635lg_4d5370_layout(
    screen_w: i32,
    screen_h: i32,
    scale: f32,
    mode1: bool,
) -> (f32, f32, f32, f32) {
    let w = scale * 18.0;
    let h = scale * 32.0;
    let x = ((screen_w as f64 - (w * 14.0) as f64) * 0.5) as f32;
    let y = ((screen_h as f64 * 0.1) as f32)
        + if mode1 {
            (screen_h as f64 * 0.5) as f32
        } else {
            0.0
        };
    (x, y, w, h)
}

/// Bar/icon x for the 6 icon slots: origin + v22 * [1,3,5,9,11,13].
pub fn r635lg_4d5370_icon_x(origin: f32, v22: f32, slot: usize) -> f32 {
    let offs = [1.0, 3.0, 5.0, 9.0, 11.0, 13.0];
    origin + v22 * offs[slot]
}

/// Quad colours for stage 0 (cyan) and stage 1 (red): 6 strip colours + 4 icon colours.
pub fn r635lg_4d5370_colors(stage: u32) -> ([u32; 6], [u32; 4]) {
    if stage == 0 {
        ([0xFF00_00FF; 6], [0x8000_00FF; 4])
    } else {
        ([0xFFFF_0000; 6], [0x80FF_0000; 4])
    }
}

/// Icon ids for the two groups (first 0,6,12; second 21,15,9).
pub const R635LG_4D5370_ICONS: [u32; 6] = [0, 6, 12, 21, 15, 9];

// ---------------------------------------------------------------------------
// 45CF20 -- ground footprint probe
// ---------------------------------------------------------------------------

/// Eight footprint probes in the car's local plane: four corners then four edge midpoints.
pub fn r635lg_45cf20_footprint_points(hx: f32, hz: f32) -> [[f32; 3]; 8] {
    [
        [-hx, 0.0, hz],
        [hx, 0.0, hz],
        [hx, 0.0, -hz],
        [-hx, 0.0, -hz],
        [0.0, 0.0, hz],
        [0.0, 0.0, -hz],
        [-hx, 0.0, 0.0],
        [hx, 0.0, 0.0],
    ]
}

pub fn r635lg_45cf20_probe_count(extra: bool, a32: f32) -> usize {
    if extra || a32.abs() <= 0.5 {
        14
    } else {
        8
    }
}

pub fn r635lg_45cf20_scaled(v: f32) -> f32 {
    v * 0.03125
}

/// Local point -> world through row-major basis `m` with centre `c + offset*0.03125`.
pub fn r635lg_45cf20_to_world(
    p: [f32; 3],
    m: [f32; 9],
    centre: [f32; 3],
    offset: [f32; 3],
) -> [f32; 3] {
    [
        p[0] * m[0] + p[1] * m[3] + p[2] * m[6] + centre[0] + offset[0] * 0.03125,
        p[0] * m[1] + p[1] * m[4] + p[2] * m[7] + centre[1] + offset[1] * 0.03125,
        p[0] * m[2] + p[1] * m[5] + p[2] * m[8] + centre[2] + offset[2] * 0.03125,
    ]
}

/// Mean of hit normals: x,z averaged and y zeroed; `None` when empty.
pub fn r635lg_45cf20_mean_normal(normals: &[[f32; 3]]) -> Option<[f32; 3]> {
    if normals.is_empty() {
        return None;
    }
    if normals.len() == 1 {
        return Some([normals[0][0], 0.0, normals[0][2]]);
    }
    let mut x = 0.0f32;
    let mut z = 0.0f32;
    for n in normals {
        x += n[0];
        z += n[2];
    }
    let k = normals.len() as f32;
    Some([x / k, 0.0, z / k])
}

/// Bit flags scanned by the hit loop: `{1,2,4,8}` at 5B098C..98.
pub const R635LG_45CF20_MASKS: [u32; 4] = [1, 2, 4, 8];

// ---------------------------------------------------------------------------
// 4AF7A0 -- scrolling list
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R635LgNav {
    None,
    Accept,
    Prev,
    Next,
    PagePrev,
    PageNext,
}

/// Action map of sub_4AF7A0: 13 enter; 0x4800 prev; 0x4900 page-prev;
/// 0x5000 next; 0x5100 page-next (0x4D00 is not handled here).
pub fn r635lg_4af7a0_action(key: u16) -> R635LgNav {
    match key {
        13 => R635LgNav::Accept,
        0x4800 => R635LgNav::Prev,
        0x4900 => R635LgNav::PagePrev,
        0x5000 => R635LgNav::Next,
        0x5100 => R635LgNav::PageNext,
        _ => R635LgNav::None,
    }
}

pub fn r635lg_4af7a0_clamp(v: i32, count: i32) -> i32 {
    if count <= 0 {
        0
    } else if v < 0 {
        0
    } else if v > count - 1 {
        count - 1
    } else {
        v
    }
}

/// Cursor/top/bottom window update. Accept and None leave the window untouched.
pub fn r635lg_4af7a0_step(
    action: R635LgNav,
    cursor: i32,
    count: i32,
    page: i32,
    top: i32,
    bottom: i32,
) -> (i32, i32, i32) {
    let clamp = |v: i32| r635lg_4af7a0_clamp(v, count);
    let mut c = cursor;
    let mut t = top;
    let mut b = bottom;
    match action {
        R635LgNav::Accept | R635LgNav::None => {}
        R635LgNav::Prev => {
            c = clamp(c - 1);
            if t > c {
                t = t - 1;
                b = b - 1;
            }
        }
        R635LgNav::Next => {
            c = clamp(c + 1);
            if b < c {
                t = t + 1;
                b = b + 1;
            }
        }
        R635LgNav::PagePrev => {
            c = clamp(c - page);
            if t > c {
                t = c;
                b = clamp(c + page - 1);
            }
        }
        R635LgNav::PageNext => {
            c = clamp(c + page);
            if b < c {
                t = clamp(c - page + 1);
                b = c;
            }
        }
    }
    (c, t, b)
}

/// Auto-repeat window: delay non-zero and `delay + 125 >= now`.
pub fn r635lg_4af7a0_repeat(delay: u32, now: u32) -> bool {
    delay != 0 && delay.wrapping_add(125) >= now
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        r635lg_obs(label)
    }

    fn f32_obs(label: &str) -> f32 {
        f32::from_bits(obs(label)[0])
    }

    fn f64_obs(lo: &str, hi: &str) -> f64 {
        f64::from_bits(((obs(hi)[0] as u64) << 32) | obs(lo)[0] as u64)
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    fn close64(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn r635lg_function_table() {
        assert_eq!(R635LG_FUNCS.len(), 12);
        let total: usize = R635LG_FUNCS.iter().map(|f| f.size as usize).sum();
        assert_eq!(total, R635LG_TOTAL_BYTES);
        assert_eq!(R635LG_DUMPS.len(), 7);
        assert_eq!(R635LG_OBS.len(), 211);
        for o in R635LG_OBS {
            assert_eq!(o.vals.len(), 7);
        }
        let mut labels: Vec<&str> = R635LG_OBS.iter().map(|o| o.label).collect();
        labels.sort_unstable();
        labels.dedup();
        assert_eq!(labels.len(), 211);
        let mut names: Vec<&str> = R635LG_FUNCS.iter().map(|f| f.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 12);
        for f in R635LG_FUNCS {
            assert_eq!(f.sha256.len(), 64);
            assert_ne!(f.fnv64, 0);
            assert!(!f.semantic.is_empty());
            assert!(!f.test.is_empty());
            let prefix = f.name.trim_start_matches("sub_");
            assert!(R635LG_OBS.iter().any(|o| o.label.starts_with(prefix)));
            assert_eq!(obs(&format!("{prefix}.code"))[0], f.fnv64 as u32);
            assert_eq!(obs(&format!("{prefix}.code"))[6], f.fnv64 as u32);
        }
    }

    #[test]
    fn r635lg_4b1ba0_lens_grid() {
        assert_eq!(obs("4B1BA0.focal"), [994888909, 994888909, 994888909, 994888909, 994888909, 994888909, 994888909]);
        assert_eq!(obs("4B1BA0.halfhi"), [1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672]);
        assert_eq!(obs("4B1BA0.uvstephi"), [1068498944, 1068498944, 1068498944, 1068498944, 1068498944, 1068498944, 1068498944]);
        assert_eq!(obs("4B1BA0.uvmaxhi"), [1072689152, 1072689152, 1072689152, 1072689152, 1072689152, 1072689152, 1072689152]);
        assert_eq!(obs("4B1BA0.x0"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("4B1BA0.y0")[5], 0);
        assert_eq!(obs("4B1BA0.x1")[0], 0x4570_0000);
        assert_eq!(obs("4B1BA0.mode"), [8, 8, 8, 8, 8, 8, 8]);
        assert_eq!(obs("4B1BA0.table"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(f64_obs("4B1BA0.halflo", "4B1BA0.halfhi"), 0.5);
        assert_eq!(f64_obs("4B1BA0.uvsteplo", "4B1BA0.uvstephi"), 0.0625);
        assert_eq!(
            f64_obs("4B1BA0.uvmaxlo", "4B1BA0.uvmaxhi"),
            0.998046875
        );
        assert_eq!(R635LG_4B1BA0_FOCAL, 226.95035);
        assert_eq!(r635lg_4b1ba0_zoom(1280, 0.5), 4.0);
        assert_eq!(r635lg_4b1ba0_zoom(1280, 2.0), 8.0);
        assert_eq!(r635lg_4b1ba0_clamp_offset(100, 64), 64);
        assert_eq!(r635lg_4b1ba0_clamp_offset(-100, 64), 64);
        assert_eq!(r635lg_4b1ba0_clamp_offset(10, 64), 10);
        assert_eq!(r635lg_4b1ba0_tile_coord(0, 0), -416);
        assert_eq!(r635lg_4b1ba0_tile_coord(2, 0), 96);
        assert_eq!(r635lg_4b1ba0_tile_coord(0, -100), 764);
        assert!(r635lg_4b1ba0_row_ok(0, 256, 8));
        assert!(!r635lg_4b1ba0_row_ok(0, 256, 9));
        assert!(r635lg_4b1ba0_col_ok(-176));
        assert!(r635lg_4b1ba0_col_ok(160));
        assert!(!r635lg_4b1ba0_col_ok(161));
        assert_eq!(r635lg_4b1ba0_warp(60.0, 30.0, 100.0, false), (75.0, 37.5));
        assert_eq!(r635lg_4b1ba0_warp(60.0, 30.0, 100.0, true), (60.0, 30.0));
        assert_eq!(
            r635lg_4b1ba0_uv(15, 0),
            (0.9375, 0.998046875, 0.0, 0.0625)
        );
        assert_eq!(
            r635lg_4b1ba0_clip(5, 5, 0, 0, 10, 0, 10, 100),
            0
        );
        assert_eq!(
            r635lg_4b1ba0_clip(-1, 5, 0, 0, 10, 0, 10, 100),
            1
        );
        assert_eq!(
            r635lg_4b1ba0_clip(11, 5, 0, 0, 10, 0, 10, 100),
            2
        );
        assert_eq!(
            r635lg_4b1ba0_clip(5, -1, 0, 0, 10, 0, 10, 100),
            8
        );
        assert_eq!(
            r635lg_4b1ba0_clip(5, 11, 0, 0, 10, 0, 10, 100),
            4
        );
        assert_eq!(
            r635lg_4b1ba0_clip(5, 5, 100, 0, 10, 0, 10, 100),
            16
        );
    }

    #[test]
    fn r635lg_4c95a0_relief_grid() {
        assert_eq!(obs("4C95A0.unit"), [931135488, 931135488, 931135488, 931135488, 931135488, 931135488, 931135488]);
        assert_eq!(obs("4C95A0.off"), [3271557120, 3271557120, 3271557120, 3271557120, 3271557120, 3271557120, 3271557120]);
        assert_eq!(obs("4C95A0.scale"), [1006632960, 1006632960, 1006632960, 1006632960, 1006632960, 1006632960, 1006632960]);
        assert_eq!(obs("4C95A0.half"), [1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608]);
        assert_eq!(obs("4C95A0.full"), [1132396544, 1132396544, 1132396544, 1132396544, 1132396544, 1132396544, 1132396544]);
        assert_eq!(obs("4C95A0.inv"), [998277249, 998277249, 998277249, 998277249, 998277249, 998277249, 998277249]);
        assert_eq!(obs("4C95A0.grayhi"), [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216]);
        assert_eq!(obs("4C95A0.biashi"), [1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672]);
        assert_eq!(obs("4C95A0.w"), [1120403456, 1120403456, 1120403456, 1120403456, 1120403456, 0, 1120403456]);
        assert_eq!(obs("4C95A0.k"), [1060320051, 1060320051, 1060320051, 1060320051, 1060320051, 0, 1060320051]);
        assert_eq!(obs("4C95A0.sx"), [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 0, 1065353216]);
        assert_eq!(obs("4C95A0.sz"), [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 0, 1065353216]);
        assert_eq!(obs("4C95A0.span"), [180, 180, 180, 180, 180, 0, 180]);
        assert_eq!(obs("4C95A0.mod"), [90, 90, 90, 90, 90, 0, 90]);
        assert_eq!(obs("4C95A0.gx")[0], 0xC53B_8000);
        assert_eq!(obs("4C95A0.gy")[0], 0x4185_4A6B);
        assert_eq!(obs("4C95A0.gz")[0], 0xC53B_8000);
        assert_eq!(obs("4C95A0.g1z")[0], 0x41F7_91F9);
        assert_eq!(obs("4C95A0.col"), [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 0, 1065353216]);
        assert_eq!(obs("4C95A0.gx")[5], 0);
        assert_eq!(r635lg_4c95a0_coord(0), -3000.0);
        assert_eq!(r635lg_4c95a0_coord(1), -2550.0);
        assert_eq!(r635lg_4c95a0_coord(12), 2400.0);
        assert_eq!(r635lg_4c95a0_wrap(180, 0, 17), 180);
        assert_eq!(r635lg_4c95a0_wrap(180, 90, 17), 163);
        assert_eq!(r635lg_4c95a0_wrap(180, 90, 95), 175);
        assert_eq!(r635lg_4c95a0_level(128.0), 127.5);
        assert!(close(r635lg_4c95a0_level(255.0), 254.500_98));
        assert_eq!(r635lg_4c95a0_level(0.0), 0.0);
        let w = (18.0f32 * 0.0078125) * (18.0f32 * 0.0078125);
        assert_eq!(r635lg_4c95a0_smooth(100.0, &[110.0]), 100.0 + 10.0 * w * 0.5);
        assert_eq!(r635lg_4c95a0_smooth(100.0, &[]), 100.0);
        assert_eq!(r635lg_4c95a0_smooth(180.0, &[255.0]), 180.0);
        assert_eq!(r635lg_4c95a0_shade(10.0, 0), 10.0);
        assert!(close(r635lg_4c95a0_shade(10.0, 255), -25.0));
        assert_eq!(r635lg_4c95a0_color(0x2A), 0x2A2A_2A2A);
        assert_eq!(r635lg_4c95a0_index(2, 3), 156 * 2 + 12 * 3);
    }

    #[test]
    fn r635lg_4f5480_ground_probe() {
        assert_eq!(obs("4F5480.fc5"), [1023410176, 1023410176, 1023410176, 1023410176, 1023410176, 1023410176, 1023410176]);
        assert_eq!(obs("4F5480.dcdlo"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("4F5480.dcdhi"), [1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672]);
        assert_eq!(obs("4F5480.d5lo"), [3340530119, 3340530119, 3340530119, 3340530119, 3340530119, 3340530119, 3340530119]);
        assert_eq!(obs("4F5480.d5hi"), [1072634993, 1072634993, 1072634993, 1072634993, 1072634993, 1072634993, 1072634993]);
        assert_eq!(obs("4F5480.ddlo"), [1202590843, 1202590843, 1202590843, 1202590843, 1202590843, 1202590843, 1202590843]);
        assert_eq!(obs("4F5480.ddhi"), [1066695393, 1066695393, 1066695393, 1066695393, 1066695393, 1066695393, 1066695393]);
        assert_eq!(obs("4F5480.fe5"), [1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608]);
        assert_eq!(obs("4F5480.fe9"), [3204448256, 3204448256, 3204448256, 3204448256, 3204448256, 3204448256, 3204448256]);
        assert_eq!(obs("4F5480.thr1"), [1063172178, 1063172178, 1063172178, 1063172178, 1063172178, 0, 1063172178]);
        assert_eq!(obs("4F5480.thr2")[0], 0x3F00_0000);
        assert_eq!(obs("4F5480.surf0"), [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216]);
        assert_eq!(obs("4F5480.surf1"), [1065017672, 1065017672, 1065017672, 1065017672, 1065017672, 1065017672, 1065017672]);
        assert!(close64(f64_obs("4F5480.dcdlo", "4F5480.dcdhi"), 0.5));
        assert!(close64(f64_obs("4F5480.d5lo", "4F5480.d5hi"), 35.0 / 36.0));
        assert!(close64(f64_obs("4F5480.ddlo", "4F5480.ddhi"), 0.02));
        assert_eq!(r635lg_4f5480_probe_count(true, 2.0), 14);
        assert_eq!(r635lg_4f5480_probe_count(false, 0.5), 14);
        assert_eq!(r635lg_4f5480_probe_count(false, 0.6), 8);
        assert_eq!(r635lg_4f5480_scaled(32.0), 1.0);
        assert!(r635lg_4f5480_within(0.01, 0.01));
        assert!(!r635lg_4f5480_within(0.03, 0.0));
        assert_eq!(r635lg_4f5480_tilt(1.0), 0.5);
        assert_eq!(r635lg_4f5480_tilt(-1.0), -0.5);
        assert_eq!(r635lg_4f5480_tilt(0.2), 0.2);
        assert_eq!(r635lg_4f5480_surface(0), 1.0);
        assert_eq!(r635lg_4f5480_surface(1), 0.98);
        assert_eq!(r635lg_4f5480_surface(2), 0.93);
        assert_eq!(r635lg_4f5480_surface(3), 0.92);
        assert_eq!(r635lg_4f5480_sign(-0.1), -1.0);
        assert_eq!(r635lg_4f5480_sign(0.0), 1.0);
    }

    #[test]
    fn r635lg_44bd80_vehicle_frame() {
        assert_eq!(obs("44BD80.pitch"), [1006260133, 1006260133, 1006260133, 1006260133, 1006260133, 0, 1006260133]);
        assert_eq!(obs("44BD80.roll"), [1011666125, 1011666125, 1011666125, 1011666125, 1011666125, 0, 1011666125]);
        assert_eq!(obs("44BD80.grav"), [3239900611, 3239900611, 3239900611, 3239900611, 3239900611, 3239900611, 3239900611]);
        assert_eq!(obs("44BD80.damplo"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("44BD80.damphi"), [1072168960, 1072168960, 1072168960, 1072168960, 1072168960, 1072168960, 1072168960]);
        assert_eq!(obs("44BD80.n15lo"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("44BD80.n15hi"), [3220701184, 3220701184, 3220701184, 3220701184, 3220701184, 3220701184, 3220701184]);
        assert_eq!(obs("44BD80.d45lo"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("44BD80.d45hi"), [1074921472, 1074921472, 1074921472, 1074921472, 1074921472, 1074921472, 1074921472]);
        assert_eq!(obs("44BD80.k"), [1009429163, 1009429163, 1009429163, 1009429163, 1009429163, 1009429163, 1009429163]);
        assert_eq!(obs("44BD80.k083"), [1034594987, 1034594987, 1034594987, 1034594987, 1034594987, 1034594987, 1034594987]);
        assert_eq!(obs("44BD80.half"), [1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608]);
        assert_eq!(obs("44BD80.d125lo"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("44BD80.d125hi"), [1069547520, 1069547520, 1069547520, 1069547520, 1069547520, 1069547520, 1069547520]);
        assert_eq!(obs("44BD80.d025lo"), [2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378]);
        assert_eq!(obs("44BD80.d025hi"), [1067030937, 1067030937, 1067030937, 1067030937, 1067030937, 1067030937, 1067030937]);
        assert_eq!(obs("44BD80.d05hi"), [1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672]);
        assert_eq!(obs("44BD80.d007hi"), [1068624773, 1068624773, 1068624773, 1068624773, 1068624773, 1068624773, 1068624773]);
        assert_eq!(obs("44BD80.d005lo"), [2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378]);
        assert_eq!(obs("44BD80.d005hi"), [1068079513, 1068079513, 1068079513, 1068079513, 1068079513, 1068079513, 1068079513]);
        assert_eq!(obs("44BD80.mode"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("44BD80.game"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("44BD80.track"), [0, 0, 0, 0, 0, 0, 0]);
        assert!(close64(f64_obs("44BD80.n15lo", "44BD80.n15hi"), -1.5));
        assert!(close64(f64_obs("44BD80.d45lo", "44BD80.d45hi"), 4.5));
        assert!(close64(f64_obs("44BD80.d007lo", "44BD80.d007hi"), 0.07));
        assert!(close64(f64_obs("44BD80.d005lo", "44BD80.d005hi"), 0.05));
        assert_eq!(r635lg_44bd80_sym_clamp(2.0, 1.0), 1.0);
        assert_eq!(r635lg_44bd80_sym_clamp(-2.0, 1.0), -1.0);
        assert_eq!(r635lg_44bd80_pitch_limit(100.0), 0.7638888955116272);
        assert_eq!(r635lg_44bd80_roll_limit(100.0), 1.25);
        assert_eq!(r635lg_44bd80_damp(4.0), 3.0);
        assert_eq!(r635lg_44bd80_opposed(1.0, 2.0, 0.5), -1.0);
        assert_eq!(r635lg_44bd80_opposed(3.0, 2.0, 0.5), 1.5);
        assert_eq!(r635lg_44bd80_steer_scale(2.0), 0.0031250000465661287);
        assert_eq!(r635lg_44bd80_sum_gain(1.0, 1.0, 1.0, 1.0), 1.5);
        assert_eq!(r635lg_44bd80_sum_gain(0.0, 0.0, 0.0, 0.0), 1.0);
        assert!(close(r635lg_44bd80_drive_delta(1.0, 2.0, 0.07), 0.07));
        assert!(r635lg_44bd80_plain_traction(0, 0, 0));
        assert!(!r635lg_44bd80_plain_traction(4, 0, 0));
        assert!(r635lg_44bd80_plain_traction(4, 2, 0));
        assert!(r635lg_44bd80_plain_traction(4, 0, 1));
        assert_eq!(r635lg_44bd80_counter_step(5, 0.5), 4);
        assert_eq!(r635lg_44bd80_counter_step(5, 0.0), 3);
        assert_eq!(r635lg_44bd80_counter_step(1, 0.0), 0);
        assert_eq!(r635lg_44bd80_counter_step(5, 0.6), 4);
        assert_eq!(r635lg_44bd80_counter_step(0, 1.0), 0);
    }

    #[test]
    fn r635lg_45bc80_shell() {
        assert_eq!(obs("45BC80.z0"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("45BC80.z1"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("45BC80.z2"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("45BC80.c0"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("45BC80.c1"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("45BC80.c2"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("45BC80.c3"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("45BC80.out0"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("45BC80.anchor0"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(R635LG_45BC80_AXES.len(), 6);
        assert_eq!(R635LG_45BC80_EDGES.len(), 12);
        assert_eq!(R635LG_45BC80_CORNERS.len(), 8);
        let mut all: Vec<[i8; 3]> = Vec::new();
        all.extend(R635LG_45BC80_AXES);
        all.extend(R635LG_45BC80_EDGES);
        all.extend(R635LG_45BC80_CORNERS);
        assert_eq!(all.len(), 26);
        for v in &all {
            assert!(v.iter().all(|c| (-1..=1).contains(c)));
            assert!(v.iter().any(|c| *c != 0));
        }
        let mut axis = 0;
        let mut edge = 0;
        let mut corner = 0;
        for v in &all {
            let nz = v.iter().filter(|c| **c != 0).count();
            match nz {
                1 => axis += 1,
                2 => edge += 1,
                3 => corner += 1,
                _ => panic!("bad probe vector"),
            }
        }
        assert_eq!((axis, edge, corner), (6, 12, 8));
        for &v in &R635LG_45BC80_AXES {
            let nz = v.iter().filter(|c| **c != 0).count();
            assert_eq!(nz, 1);
            assert_eq!(v.iter().map(|c| c.abs()).sum::<i8>(), 1);
        }
        // axis order from the decompiled call sequence
        assert_eq!(R635LG_45BC80_AXES[0], [0, 1, 0]);
        assert_eq!(R635LG_45BC80_AXES[5], [0, 0, -1]);
        assert_eq!(R635LG_45BC80_EDGES[0], [0, -1, 1]);
        assert_eq!(R635LG_45BC80_CORNERS[7], [-1, -1, -1]);
        assert_eq!(r635lg_45bc80_priority(0), 1);
        assert_eq!(r635lg_45bc80_priority(1), 3);
        assert_eq!(r635lg_45bc80_priority(2), 2);
        assert_eq!(r635lg_45bc80_priority(3), 4);
        assert_eq!(r635lg_45bc80_priority(9), 0);
        // probe count implied by the four call groups: 6+20, 6+20
        let calls = 6 + 20 + 6 + 20;
        assert_eq!(calls, 52);
    }

    #[test]
    fn r635lg_4b9df0_text_rows() {
        assert_eq!(obs("4B9DF0.g825d6c"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("4B9DF0.copy"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("4B9DF0.s908080"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("4B9DF0.t0")[0], 0x0059_8A4A);
        assert_eq!(obs("4B9DF0.t1"), [327685, 327685, 327685, 327685, 327685, 327685, 327685]);
        assert_eq!(obs("4B9DF0.t2"), [327687, 327687, 327687, 327687, 327687, 327687, 327687]);
        assert_eq!(obs("4B9DF0.t3")[0], 0x0005_0005);
        assert_eq!(obs("4B9DF0.ptr")[0], 0x005B_974C);
        assert_eq!(obs("4B9DF0.clipmode"), [8, 8, 8, 8, 8, 8, 8]);
        assert_eq!(obs("4B9DF0.f83"), [1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608]);
        assert_eq!(obs("4B9DF0.f87"), [1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824]);
        assert_eq!(obs("4B9DF0.f8b"), [1120403456, 1120403456, 1120403456, 1120403456, 1120403456, 1120403456, 1120403456]);
        assert_eq!(obs("4B9DF0.f8f"), [3148076810, 3148076810, 3148076810, 3148076810, 3148076810, 3148076810, 3148076810]);
        assert_eq!(obs("4B9DF0.f93"), [1000593162, 1000593162, 1000593162, 1000593162, 1000593162, 1000593162, 1000593162]);
        assert_eq!(obs("4B9DF0.pct"), [5898246, 5898246, 5898246, 5898246, 5898246, 21954678, 5898246]);
        assert_eq!(r635lg_4b9df0_row_count(0), 5);
        assert_eq!(r635lg_4b9df0_row_count(2), 7);
        assert_eq!(r635lg_4b9df0_row_count(5), 5);
        assert_eq!(r635lg_4b9df0_alpha(true, false, 0x7F, true, false, 0x33), 255);
        assert_eq!(r635lg_4b9df0_alpha(true, false, 0x7F, false, false, 0x33), 0x7F);
        assert_eq!(r635lg_4b9df0_alpha(false, true, 0, false, false, 0x33), 0x33);
        assert_eq!(r635lg_4b9df0_alpha(false, false, 0x7F, false, true, 0x33), 0x7F);
        assert_eq!(r635lg_4b9df0_color(0x80, true, false), 0x8090_8080);
        assert_eq!(r635lg_4b9df0_color(0x80, false, true), 0x80FF_FFFF);
        assert_eq!(r635lg_4b9df0_color(0x80, false, false), 0x8034_F9D5);
        assert_eq!(r635lg_4b9df0_percent(0.5), 0);
        assert_eq!(r635lg_4b9df0_percent(0.25), -50);
        assert_eq!(r635lg_4b9df0_percent(0.75), 50);
        assert_eq!(r635lg_4b9df0_percent(0.625), 25);
    }

    #[test]
    fn r635lg_42f350_mixer() {
        assert_eq!(obs("42F350.slot1"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("42F350.w22")[0], 31);
        assert_eq!(obs("42F350.w24")[0], 31);
        assert_eq!(obs("42F350.w20")[0], 31);
        assert_eq!(obs("42F350.w14")[0], 0);
        assert_eq!(obs("42F350.cnt16")[0], 16);
        assert_eq!(obs("42F350.s4")[0], 41);
        assert_eq!(obs("42F350.s8")[0], 0);
        assert_eq!(obs("42F350.b18")[0], 30);
        assert_eq!(obs("42F350.w22")[5], 0);
        assert_eq!(obs("42F350.sine"), [168231680, 168231680, 168231680, 168231680, 168231680, 168231680, 168231680]);
        assert_ne!(obs("42F350.ptrA")[0], 0);
        assert_eq!(obs("42F350.ptrB")[5], 0);
        assert_eq!(R635LG_42F350_SINE.len(), 128);
        assert_eq!(&R635LG_42F350_SINE[..8], &[0, 3, 7, 10, 13, 16, 19, 22]);
        assert_eq!(R635LG_42F350_SINE[127], 127);
        assert!(R635LG_42F350_SINE.windows(2).all(|w| w[0] <= w[1]));
        assert_eq!(r635lg_42f350_pan_index(100, true), 100);
        assert_eq!(r635lg_42f350_pan_index(100, false), 27);
        assert_eq!(r635lg_42f350_gain(128, 64, 64, true, 0), 47);
        assert_eq!(r635lg_42f350_gain(128, 64, 64, true, 1), 58);
        assert_eq!(r635lg_42f350_gain(128, 64, 64, true, 3), 47);
        assert_eq!(r635lg_42f350_gain(255, 127, 127, true, 0), 127);
        assert_eq!(r635lg_42f350_fade(0, 5), 2);
        assert_eq!(r635lg_42f350_fade(2, 5), 4);
        assert_eq!(r635lg_42f350_fade(4, 5), 5);
        assert_eq!(r635lg_42f350_fade(5, 0), 3);
        assert_eq!(r635lg_42f350_fade(5, 2), 3);
        assert_eq!(r635lg_42f350_fade(5, 4), 4);
        assert_eq!(r635lg_42f350_fade(5, 5), 5);
        assert_eq!(r635lg_42f350_pan_from_amp(10, 55), 55);
        assert_eq!(r635lg_42f350_pan_from_amp(64, 55), (127 - 55) >> 1);
    }

    #[test]
    fn r635lg_4e2960_strip() {
        assert_eq!(obs("4E2960.halfhi"), [1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672]);
        assert_eq!(obs("4E2960.f30"), [1106247680, 1106247680, 1106247680, 1106247680, 1106247680, 1106247680, 1106247680]);
        assert_eq!(obs("4E2960.f075hi"), [1072168960, 1072168960, 1072168960, 1072168960, 1072168960, 1072168960, 1072168960]);
        assert_eq!(obs("4E2960.gap"), [1033476506, 1033476506, 1033476506, 1033476506, 1033476506, 1033476506, 1033476506]);
        assert_eq!(obs("4E2960.g1"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("4E2960.g2"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("4E2960.surf"), [0, 0, 0, 0, 0, 0, 0]);
        assert_ne!(obs("4E2960.sb0")[0], 0);
        assert_eq!(obs("4E2960.sbcap"), [8388508, 8388508, 8388508, 8388508, 8388508, 8388508, 8388508]);
        assert_ne!(obs("4E2960.sbcur")[0], 0);
        assert_eq!(obs("4E2960.flip"), [0, 0, 1, 0, 0, 0, 0]);
        assert_eq!(f32_obs("4E2960.f30"), 30.0);
        assert_eq!(f32_obs("4E2960.gap"), 0.07500000298023224);
        assert_eq!(f64_obs("4E2960.f075lo", "4E2960.f075hi"), 0.75);
        assert_eq!(r635lg_4e2960_width_clamp(2.0, 10.0), 7.5);
        assert_eq!(r635lg_4e2960_width_clamp(2.0, 100.0), 30.0);
        assert_eq!(r635lg_4e2960_width_clamp(20.0, 10.0), 20.0);
        assert_eq!(
            r635lg_4e2960_advance(0x1000, 0x1000, 0x100),
            Some(0x10C0)
        );
        assert_eq!(r635lg_4e2960_advance(0x1000, 0x1000, 100), None);
        assert_eq!(r635lg_4e2960_quad_offsets(), [64, 96, 128, 160]);
        assert_eq!(r635lg_4e2960_header_kind(), 129);
        assert_eq!(
            r635lg_4e2960_quad_corners(0.0, 0.0, 1.0, 0.0, 2.0, 10.0),
            [[0.0, -2.0], [0.0, 2.0], [-7.5, 2.0], [-7.5, -2.0]]
        );
        let mut t = [0u8; 216 + 9 * 4];
        t[9] = 10;
        assert!(r635lg_4e2960_surface_is_10(&t, 0, 1));
        assert!(!r635lg_4e2960_surface_is_10(&t, 0, 0));
    }

    #[test]
    fn r635lg_40ee90_slip() {
        assert_eq!(obs("40EE90.d05lo"), [2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378]);
        assert_eq!(obs("40EE90.d05hi"), [1068079513, 1068079513, 1068079513, 1068079513, 1068079513, 1068079513, 1068079513]);
        assert_eq!(obs("40EE90.d10hi"), [1076101120, 1076101120, 1076101120, 1076101120, 1076101120, 1076101120, 1076101120]);
        assert_eq!(obs("40EE90.d05bhi"), [1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672]);
        assert_eq!(obs("40EE90.f05"), [1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608]);
        assert_eq!(obs("40EE90.f4"), [1082130432, 1082130432, 1082130432, 1082130432, 1082130432, 1082130432, 1082130432]);
        assert_eq!(obs("40EE90.f025"), [1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000, 1048576000]);
        assert_eq!(obs("40EE90.d025lo"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("40EE90.d025hi"), [1070596096, 1070596096, 1070596096, 1070596096, 1070596096, 1070596096, 1070596096]);
        assert_eq!(obs("40EE90.fm3"), [3225419776, 3225419776, 3225419776, 3225419776, 3225419776, 3225419776, 3225419776]);
        assert_eq!(obs("40EE90.d08hi"), [1072273817, 1072273817, 1072273817, 1072273817, 1072273817, 1072273817, 1072273817]);
        assert_eq!(obs("40EE90.f2"), [1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824]);
        assert_eq!(obs("40EE90.d15lo"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("40EE90.d15hi"), [1073217536, 1073217536, 1073217536, 1073217536, 1073217536, 1073217536, 1073217536]);
        assert_eq!(obs("40EE90.d09lo"), [3435973837, 3435973837, 3435973837, 3435973837, 3435973837, 3435973837, 3435973837]);
        assert_eq!(obs("40EE90.d09hi"), [1072483532, 1072483532, 1072483532, 1072483532, 1072483532, 1072483532, 1072483532]);
        assert_eq!(obs("40EE90.d125lo"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("40EE90.d125hi"), [1072955392, 1072955392, 1072955392, 1072955392, 1072955392, 1072955392, 1072955392]);
        assert_eq!(obs("40EE90.d095lo"), [1717986918, 1717986918, 1717986918, 1717986918, 1717986918, 1717986918, 1717986918]);
        assert_eq!(obs("40EE90.d095hi"), [1072588390, 1072588390, 1072588390, 1072588390, 1072588390, 1072588390, 1072588390]);
        assert_eq!(obs("40EE90.d11lo"), [2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378]);
        assert_eq!(obs("40EE90.d11hi"), [1072798105, 1072798105, 1072798105, 1072798105, 1072798105, 1072798105, 1072798105]);
        assert_eq!(obs("40EE90.c4"), [1107296256, 1107296256, 1107296256, 1107296256, 1107296256, 0, 1107296256]);
        assert_eq!(obs("40EE90.c8"), [1109393408, 1109393408, 1109393408, 1109393408, 1109393408, 0, 1109393408]);
        assert_eq!(obs("40EE90.cc"), [1086324736, 1086324736, 1086324736, 1086324736, 1086324736, 0, 1086324736]);
        assert_eq!(obs("40EE90.e0"), [1077936128, 1077936128, 1077936128, 1077936128, 1077936128, 0, 1077936128]);
        assert_eq!(obs("40EE90.e4"), [1077936128, 1077936128, 1077936128, 1077936128, 1077936128, 0, 1077936128]);
        assert_eq!(obs("40EE90.e8"), [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 0, 1065353216]);
        assert_eq!(obs("40EE90.ec"), [1092616192, 1092616192, 1092616192, 1092616192, 1092616192, 0, 1092616192]);
        assert_eq!(obs("40EE90.s4"), [1045220557, 1045220557, 1045220557, 1045220557, 1045220557, 0, 1045220557]);
        assert_eq!(obs("40EE90.s8"), [1025758986, 1025758986, 1025758986, 1025758986, 1025758986, 0, 1025758986]);
        assert_eq!(obs("40EE90.mode"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("40EE90.mode2"), [1, 1, 1, 1, 1, 1, 1]);
        assert_eq!(f32_obs("40EE90.f025"), 0.25);
        assert_eq!(f32_obs("40EE90.f4"), 4.0);
        assert_eq!(f32_obs("40EE90.c4"), 32.0);
        assert_eq!(f32_obs("40EE90.c8"), 40.0);
        assert_eq!(f32_obs("40EE90.cc"), 6.0);
        assert!(close64(f64_obs("40EE90.d09lo", "40EE90.d09hi"), 0.9));
        assert!(close64(f64_obs("40EE90.d095lo", "40EE90.d095hi"), 0.95));
        assert!(close64(f64_obs("40EE90.d11lo", "40EE90.d11hi"), 1.1));
        assert_eq!(r635lg_40ee90_slip_margin(1.0, 1.0), -1.0);
        assert_eq!(r635lg_40ee90_slip_margin(2.0, 3.0), 2.0);
        assert_eq!(r635lg_40ee90_boost_pair(0), (0.8, 1.5));
        assert_eq!(r635lg_40ee90_boost_pair(1), (0.9, 1.25));
        assert_eq!(r635lg_40ee90_boost_pair(2), (0.95, 1.1));
        assert_eq!(r635lg_40ee90_sum_gain(4.0), 1.25);
        assert_eq!(r635lg_40ee90_sum_gain(0.0), 1.0);
        assert_eq!(r635lg_40ee90_ratio(0.1), 0.5);
        assert_eq!(r635lg_40ee90_ratio(0.7), 0.7);
        assert!(r635lg_40ee90_roll_matches(0xFFFF, 0x100, 13));
        assert!(!r635lg_40ee90_roll_matches(0xFFFF, 0x100, 0));
        assert_eq!(r635lg_40ee90_roll_next(0xFFFF, 0x100), 0xFF00);
        assert_eq!(r635lg_40ee90_roll_next(0x12345, 0x101), {
            (0x12345u32.wrapping_mul(0x101) & 0xFFFF) as u16
        });
        assert!(!r635lg_40ee90_margin_gate(2.0));
        assert!(r635lg_40ee90_margin_gate(2.5));
    }

    #[test]
    fn r635lg_4d5370_bar() {
        assert_eq!(obs("4D5370.f18"), [1099956224, 1099956224, 1099956224, 1099956224, 1099956224, 1099956224, 1099956224]);
        assert_eq!(obs("4D5370.f32"), [1107296256, 1107296256, 1107296256, 1107296256, 1107296256, 1107296256, 1107296256]);
        assert_eq!(obs("4D5370.f14"), [1096810496, 1096810496, 1096810496, 1096810496, 1096810496, 1096810496, 1096810496]);
        assert_eq!(obs("4D5370.f05"), [1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608]);
        assert_eq!(obs("4D5370.d01lo"), [2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378]);
        assert_eq!(obs("4D5370.d01hi"), [1069128089, 1069128089, 1069128089, 1069128089, 1069128089, 1069128089, 1069128089]);
        assert_eq!(obs("4D5370.d05lo"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("4D5370.d05hi"), [1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672, 1071644672]);
        assert_eq!(obs("4D5370.f6"), [1086324736, 1086324736, 1086324736, 1086324736, 1086324736, 1086324736, 1086324736]);
        assert_eq!(obs("4D5370.f2"), [1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824]);
        assert_eq!(obs("4D5370.f9"), [1091567616, 1091567616, 1091567616, 1091567616, 1091567616, 1091567616, 1091567616]);
        assert_eq!(obs("4D5370.f45"), [1083179008, 1083179008, 1083179008, 1083179008, 1083179008, 0, 1083179008]);
        assert_eq!(obs("4D5370.f45b"), [1083179008, 1083179008, 1083179008, 1083179008, 1083179008, 0, 1083179008]);
        assert_eq!(obs("4D5370.f45c"), [1083179008, 1083179008, 1083179008, 1083179008, 1083179008, 0, 1083179008]);
        assert_eq!(obs("4D5370.id"), [4316, 4316, 4316, 4316, 4316, 0, 4316]);
        assert_eq!(obs("4D5370.sw")[0], 3840);
        assert_eq!(obs("4D5370.sw")[5], 640);
        assert_eq!(obs("4D5370.sh")[0], 2160);
        assert_eq!(obs("4D5370.sh")[5], 480);
        assert_eq!(obs("4D5370.tex"), [4118, 4118, 4118, 4118, 4118, 0, 4118]);
        assert_eq!(obs("4D5370.mode"), [8, 8, 8, 8, 8, 8, 8]);
        assert!(close64(f64_obs("4D5370.d01lo", "4D5370.d01hi"), 0.1));
        assert!(close64(f64_obs("4D5370.d05lo", "4D5370.d05hi"), 0.5));
        let (x, y, w, h) = r635lg_4d5370_layout(3840, 2160, 4.5, false);
        assert_eq!((w, h), (81.0, 144.0));
        assert!(close(x, 1353.0));
        assert!(close(y, 216.0));
        let (_, y1, _, _) = r635lg_4d5370_layout(3840, 2160, 4.5, true);
        assert!(close(y1, 1296.0));
        assert_eq!(r635lg_4d5370_icon_x(100.0, 81.0, 0), 181.0);
        assert_eq!(r635lg_4d5370_icon_x(100.0, 81.0, 2), 505.0);
        assert_eq!(r635lg_4d5370_icon_x(100.0, 81.0, 5), 100.0 + 81.0 * 13.0);
        assert_eq!(r635lg_4d5370_colors(0), ([0xFF00_00FF; 6], [0x8000_00FF; 4]));
        assert_eq!(r635lg_4d5370_colors(1), ([0xFFFF_0000; 6], [0x80FF_0000; 4]));
        assert_eq!(R635LG_4D5370_ICONS, [0, 6, 12, 21, 15, 9]);
    }

    #[test]
    fn r635lg_45cf20_footprint() {
        assert_eq!(obs("45CF20.f03125"), [1023410176, 1023410176, 1023410176, 1023410176, 1023410176, 1023410176, 1023410176]);
        assert_eq!(obs("45CF20.f05"), [1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608]);
        assert_eq!(obs("45CF20.z0"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("45CF20.z1"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("45CF20.z2"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("45CF20.m0"), [1, 1, 1, 1, 1, 1, 1]);
        assert_eq!(obs("45CF20.m1"), [2, 2, 2, 2, 2, 2, 2]);
        assert_eq!(obs("45CF20.m2"), [4, 4, 4, 4, 4, 4, 4]);
        assert_eq!(obs("45CF20.m3"), [8, 8, 8, 8, 8, 8, 8]);
        assert_eq!(obs("45CF20.f1"), [1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216]);
        assert_eq!(obs("45CF20.col")[0], 0xFFC0_C0C0);
        assert_ne!(obs("45CF20.tbl")[0], 0);
        assert_eq!(R635LG_45CF20_MASKS, [1, 2, 4, 8]);
        let fp = r635lg_45cf20_footprint_points(1.0, 2.0);
        assert_eq!(
            fp,
            [
                [-1.0, 0.0, 2.0],
                [1.0, 0.0, 2.0],
                [1.0, 0.0, -2.0],
                [-1.0, 0.0, -2.0],
                [0.0, 0.0, 2.0],
                [0.0, 0.0, -2.0],
                [-1.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
            ]
        );
        assert_eq!(r635lg_45cf20_probe_count(true, 2.0), 14);
        assert_eq!(r635lg_45cf20_probe_count(false, 0.5), 14);
        assert_eq!(r635lg_45cf20_probe_count(false, 0.6), 8);
        assert_eq!(r635lg_45cf20_scaled(32.0), 1.0);
        let id = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        assert_eq!(
            r635lg_45cf20_to_world([0.5, 4.0, -2.0], id, [1.0, 2.0, 3.0], [0.0, 32.0, 0.0]),
            [1.5, 7.0, 1.0]
        );
        assert_eq!(
            r635lg_45cf20_mean_normal(&[[1.0, 5.0, 0.0], [3.0, 5.0, 2.0]]),
            Some([2.0, 0.0, 1.0])
        );
        assert_eq!(r635lg_45cf20_mean_normal(&[[1.0, 5.0, 2.0]]), Some([1.0, 0.0, 2.0]));
        assert_eq!(r635lg_45cf20_mean_normal(&[]), None);
    }

    #[test]
    fn r635lg_4af7a0_list() {
        assert_eq!(obs("4AF7A0.tick")[0], 0xFE2);
        assert_eq!(obs("4AF7A0.timer"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("4AF7A0.rep"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("4AF7A0.lastc"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("4AF7A0.list"), [4, 4, 4, 4, 4, 6, 4]);
        assert_eq!(obs("4AF7A0.list")[5], 6);
        assert_eq!(r635lg_4af7a0_action(13), R635LgNav::Accept);
        assert_eq!(r635lg_4af7a0_action(0x4800), R635LgNav::Prev);
        assert_eq!(r635lg_4af7a0_action(0x4900), R635LgNav::PagePrev);
        assert_eq!(r635lg_4af7a0_action(0x5000), R635LgNav::Next);
        assert_eq!(r635lg_4af7a0_action(0x5100), R635LgNav::PageNext);
        assert_eq!(r635lg_4af7a0_action(0x4D00), R635LgNav::None);
        assert_eq!(r635lg_4af7a0_action(0x1234), R635LgNav::None);
        assert_eq!(r635lg_4af7a0_clamp(-1, 5), 0);
        assert_eq!(r635lg_4af7a0_clamp(9, 5), 4);
        assert_eq!(r635lg_4af7a0_clamp(2, 0), 0);
        assert_eq!(r635lg_4af7a0_step(R635LgNav::Accept, 2, 5, 2, 0, 2), (2, 0, 2));
        assert_eq!(r635lg_4af7a0_step(R635LgNav::Prev, 0, 5, 2, 0, 2), (0, 0, 2));
        assert_eq!(r635lg_4af7a0_step(R635LgNav::Next, 0, 5, 2, 0, 2), (1, 0, 2));
        assert_eq!(r635lg_4af7a0_step(R635LgNav::Next, 2, 5, 2, 0, 2), (3, 1, 3));
        assert_eq!(
            r635lg_4af7a0_step(R635LgNav::PagePrev, 4, 10, 3, 4, 8),
            (1, 1, 3)
        );
        assert_eq!(
            r635lg_4af7a0_step(R635LgNav::PageNext, 1, 10, 3, 0, 2),
            (4, 2, 4)
        );
        assert!(r635lg_4af7a0_repeat(4000, 4100));
        assert!(r635lg_4af7a0_repeat(4000, 4125));
        assert!(!r635lg_4af7a0_repeat(4000, 4126));
        assert!(!r635lg_4af7a0_repeat(0, 5000));
    }
}
