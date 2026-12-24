//! Round 635 Batch LF -- dump-numeric alignment of 13 T2 functions (1547..1650 B).
//!
//! Evidence is limited to the Hex-Rays bodies in `re/decompiled/all`, the byte-pinned
//! code in the seven sparse ranges-mapped dumps loaded through the shared
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`), and the
//! observed global words/constants (`R635LF_OBS`, one row per labelled address, seven
//! values in `R635LF_DUMPS` order). All 13 code ranges are byte-identical in 7/7 dumps
//! (20,900 bytes total).

#![allow(dead_code)]

pub const R635LF_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R635LfFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R635LF_FUNCS: [R635LfFn; 13] = [
    R635LfFn {
        name: "sub_4A3810",
        ea: 0x004A_3810,
        size: 1547,
        sha256: "0c754f49a1834e001aabe1286364354c9e6fc621bbd1691c558cc174ba5460fe",
        fnv64: 0x581F5446C6AB23BA,
        semantic: "race standings setup: rank table stride 693 decrement when head rank lower; rank[0]=count; clock=60*rank; 6308-byte state copy; split classification by v16/2+1 against window [v26[0],v26[2]]; result buckets 0/1/2/other; classic sessions scan saved rows via 5B06B0",
        test: "r635lf_4a3810_standings",
    },
    R635LfFn {
        name: "sub_49E0B0",
        ea: 0x0049_E0B0,
        size: 1567,
        sha256: "fac734f646148deaa773c7f589da0398228d325f444dba38de5f3eec5061702f",
        fnv64: 0xE546971D6C0791A2,
        semantic: "audio-test result rows: save/restore 5C3998=16; fade = clamp((v54 - acc/7) truncated /30) with 0.1 floor; full alpha 0xFF000000 else (fade*255)<<24; x = v77*2/3 + base - v77*fade*2/3; trail gate flags&9==0 && 0.2<fade<1: alpha=(fade*20+6)<<24, scale=(1-fade)*4+1, 15 rows step 33/30",
        test: "r635lf_49e0b0_rows",
    },
    R635LfFn {
        name: "sub_478780",
        ea: 0x0047_8780,
        size: 1569,
        sha256: "d5554ccba16dd39c7e8d57a4f22c2933aadc777a828385d31fe75d29e171a1cc",
        fnv64: 0x2CAB31D99322AA39,
        semantic: "standings row list: row ids [594,593,595,273,597,598,599,600,602,601,604,990,603,79,80,1846,1844,1845,81]; row step 20; selected color -1 else -13305387; header 92 offset for classic; header x from 68C438 / hi16(a1+10), y -10; header mode keys 18432/19200/20480/19712; bonus row +19",
        test: "r635lf_478780_rows",
    },
    R635LfFn {
        name: "sub_52E5E0",
        ea: 0x0052_E5E0,
        size: 1584,
        sha256: "2fe0fb2dd53743e65da97c089412c2edbe975702eabd7d540561e42d88ec3943",
        fnv64: 0x9F7777E94DE11DE1,
        semantic: "scrolling list window: clamp current to [0,min(hi16(a1+122),count)-1]; band lo/hi at +128/+130 clamped to count-1; move lo when below view, hi when above; 16-tick repeat gate 898B1C+16<now; colors |0xFF000000, selected 0xFFFFFFFF, disabled 0xFF908080, non-current 0x66000000; classic selected marker -1",
        test: "r635lf_52e5e0_scroll",
    },
    R635LfFn {
        name: "sub_47DDF0",
        ea: 0x0047_DDF0,
        size: 1587,
        sha256: "4ca69e33c109de1d6666e0fbe26e3332a2764073ad005475f7f1c54fe3f795e4",
        fnv64: 0x2C36D556F69C6C0B,
        semantic: "roulette stage machine states 0..4: bar count (480-v)/160+1; spin phase gate (v>>5)&1; thresholds 160/132/112/80/72/60/48; hits 30..200, spins 8 except 9999; hit test px>cx&&px<cx+a4&&py>cy&&py<cy+a4; state3 after 400, state2 ->1 on timeout (spins decrement, latch 68C860/864); state0 after 400; clock advance min(now-last,6)",
        test: "r635lf_47ddf0_machine",
    },
    R635LfFn {
        name: "sub_42A340",
        ea: 0x0042_A340,
        size: 1612,
        sha256: "168641d147933d4a13b8fdf1edbc091eafc85c81bdd455310097da76a795dd8f",
        fnv64: 0xBBC394FF9B8356DA,
        semantic: "shift input handling: flags 0x40/0x80; classic pitch 49152 (local) / 0x3FFF (other) / 0; sound ids 16*a2+sub_429FF0, rand&1+3 / +5, gear+6; timers 5CF020/5CF000/5CF088 and state byte_5CEFF8; 7C4BF4==3 pause gate; active-racer condition v28; sound call params 127,64",
        test: "r635lf_42a340_shift",
    },
    R635LfFn {
        name: "sub_544280",
        ea: 0x0054_4280,
        size: 1619,
        sha256: "b0eaa4170df61998d6ae8cbb72209072a608efc78da4be805aff4189429029ac",
        fnv64: 0xCD8060A810DE6A60,
        semantic: "particle quad emitter: 160-byte records, 3 vertices at +64/+96/+128, color=byte*0x01010101; z in (0,maxz]; clip z->16, y low->8 high->4, x low->1 high->2; respawn x/y/z = rand*span*2 - span + centre; midpoint average 0.5; near threshold z<3.0; third vertex x+=2.0; cursor advance (old+160*n+31)&!31; capacity (cursor-base)+160*n<=cap",
        test: "r635lf_544280_particles",
    },
    R635LfFn {
        name: "sub_4123A0",
        ea: 0x0041_23A0,
        size: 1621,
        sha256: "25e089837022e373ba9f91756b66e91038fbdac47dc33ad8d8628dc93e5e7663",
        fnv64: 0x90BC4912DE789335,
        semantic: "mission state machine states 1..7: state2 toggles bit2 when speed<=20.11635 && event; HUD timer mul=5B2C48*5B2C44, remainder low16, target=((320*((prod&0xFFFF00)>>8))>>16)+now+640; state5->6 gate word420==0 && speed>0.8 && (v2084<3.0 || now>deadline), counter 5CC590[6*idx] cap5; state6 sets byte5 if speed>0.9; state4/7 stamp 1716; default timer=(engine384-67.0545)*0.045774224; 410BE0 1->3, 2->(saved3,state2), 3->(saved1,state2), else state1",
        test: "r635lf_4123a0_states",
    },
    R635LfFn {
        name: "sub_42FA90",
        ea: 0x0042_FA90,
        size: 1626,
        sha256: "782a345b511a2e2018f44dc25850baa3c767e52eb5163f9aab1d40e2e362c98f",
        fnv64: 0x6BDDB4EB6BD56E34,
        semantic: "engine sound bank init: gate 5AEBF4!=0 and slot 5CF390[a2]==0; base+viv, offset 0/22; slot byte=dword_5CF098[3*slot]; load careng.ltb (45) and ctb (44), fallback path+engine+ltb/ctb; reloc 8 entries at +296 and +328 and set +5=1; clear +4, +20 word, +19 byte; scan 16 dwords at +29.. count valid +19; set -1 at 12*j+36 and +228; slot update when (mode!=1&&slot0)||slot1",
        test: "r635lf_42fa90_banks",
    },
    R635LfFn {
        name: "sub_498530",
        ea: 0x0049_8530,
        size: 1626,
        sha256: "0902236e206b4691e829923d79e18e3169baecb7c2c8d8428db75693cfb67127",
        fnv64: 0xC50614B7587B8D67,
        semantic: "menu icon callback: v13 = 7C3DC0 in {2,3} or (4 && 7C3C10!=0); returns 1->150/120 (>2 rejected), 2|8->5, 3->mode==1?3:2, 4->30; label table [3,5,5]; colors -16758122/-13305387/-15041429; offsets 604,612,620,628; x=hi16+5 or hi16+second_hi/2 when label 5; y=low16+second_hi/2-5",
        test: "r635lf_498530_icon",
    },
    R635LfFn {
        name: "sub_4D6FE0",
        ea: 0x004D_6FE0,
        size: 1644,
        sha256: "140e35ddc76265af1327002dddff77d5461b16e9f15aada430ddb19d4ef89d12",
        fnv64: 0x150193C2992DFC9E,
        semantic: "stat bar plot: row step 7CB088*599ACF=18 for main values, x0+72=7CB07C, 2.7 and 2.25 line widths, 8 rows (8108B8); bar spans 216.0, 31.5, 60.75; entry stride 80*a1+5*count; quad dx 7CB08C*599AD3=9.0; classic x shift 853A9C*0.5; sample arrays 8108C0/D0, draw all when 7C4D40!=0",
        test: "r635lf_4d6fe0_plot",
    },
    R635LfFn {
        name: "sub_4FE130",
        ea: 0x004F_E130,
        size: 1648,
        sha256: "8f72cb77f8dd6e6888b3b21cec5532d5d2fb4e0dbe3e48304bb7303a564495ca",
        fnv64: 0x1981E52B2D1E34D2,
        semantic: "gear selection: rpm bands 5/6 and 7/8 of rpm; candidates up (cur<count-1-threshold), down1(cur-2), down2(cur-1) clamped; pitch 49152/0x3FFF/0; threshold from 1268*table; branches use speed gate 0.9, 0.1, 0.05, 0.05f; set 1108 flag, 1106 old gear, 1107 new, word1112=engine+20; notify -1,15,0,0,0,pitch when mode<2 or slot matches",
        test: "r635lf_4fe130_gears",
    },
    R635LfFn {
        name: "sub_503820",
        ea: 0x0050_3820,
        size: 1650,
        sha256: "dfd1a07a72dc8e996dc4a04a8a7a7c91b62bba2c228d43fa430cf8d8813b54ab",
        fnv64: 0x6B000904312EB2C6,
        semantic: "car spec text dump: 81-entry descriptor table (name, flag, offset, type<<16|count); header name(flag)+CRLF; type 0 int,1 u8,2 i16,3 long,4 float,5 int*2^-16 float; comma-separated; entry len = strlen+1; per-entry alloc; total = sum(len-1); concat; free all",
        test: "r635lf_503820_dump",
    },
];

pub struct R635LfObs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R635LF_OBS: [R635LfObs; 255] = [
    R635LfObs {
        label: "4A3810.dword_5B06B0",
        ea: 0x005B06B0,
        vals: [11, 11, 11, 11, 11, 11, 11],
    },
    R635LfObs {
        label: "4A3810.dword_72BBB4",
        ea: 0x0072BBB4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4A3810.dword_72BC28",
        ea: 0x0072BC28,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4A3810.dword_741404",
        ea: 0x00741404,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4A3810.dword_7C3C04",
        ea: 0x007C3C04,
        vals: [6308, 6308, 6308, 6308, 6308, 6308, 6308],
    },
    R635LfObs {
        label: "4A3810.dword_7C4B80",
        ea: 0x007C4B80,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R635LfObs {
        label: "4A3810.byte_7C4BF8",
        ea: 0x007C4BF8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4A3810.dword_7C4CDC",
        ea: 0x007C4CDC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4A3810.dword_7C4CE0",
        ea: 0x007C4CE0,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R635LfObs {
        label: "4A3810.dword_7C4D44",
        ea: 0x007C4D44,
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    R635LfObs {
        label: "49E0B0.unk_59794D",
        ea: 0x0059794D,
        vals: [
            1627414881, 1627414881, 1627414881, 1627414881, 1627414881, 1627414881, 1627414881,
        ],
    },
    R635LfObs {
        label: "49E0B0.unk_597950",
        ea: 0x00597950,
        vals: [
            6387809, 6387809, 6387809, 6387809, 6387809, 6387809, 6387809,
        ],
    },
    R635LfObs {
        label: "49E0B0.flt_597955",
        ea: 0x00597955,
        vals: [
            1041385765, 1041385765, 1041385765, 1041385765, 1041385765, 1041385765, 1041385765,
        ],
    },
    R635LfObs {
        label: "49E0B0.dbl_59795D",
        ea: 0x0059795D,
        vals: [
            286331153, 286331153, 286331153, 286331153, 286331153, 286331153, 286331153,
        ],
    },
    R635LfObs {
        label: "49E0B0.flt_597965",
        ea: 0x00597965,
        vals: [
            1132396544, 1132396544, 1132396544, 1132396544, 1132396544, 1132396544, 1132396544,
        ],
    },
    R635LfObs {
        label: "49E0B0.flt_597969",
        ea: 0x00597969,
        vals: [
            1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824,
        ],
    },
    R635LfObs {
        label: "49E0B0.flt_59796D",
        ea: 0x0059796D,
        vals: [
            1051372203, 1051372203, 1051372203, 1051372203, 1051372203, 1051372203, 1051372203,
        ],
    },
    R635LfObs {
        label: "49E0B0.dbl_597975",
        ea: 0x00597975,
        vals: [
            1431655765, 1431655765, 1431655765, 1431655765, 1431655765, 1431655765, 1431655765,
        ],
    },
    R635LfObs {
        label: "49E0B0.dbl_59797D",
        ea: 0x0059797D,
        vals: [
            2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378,
        ],
    },
    R635LfObs {
        label: "49E0B0.flt_597985",
        ea: 0x00597985,
        vals: [
            1101004800, 1101004800, 1101004800, 1101004800, 1101004800, 1101004800, 1101004800,
        ],
    },
    R635LfObs {
        label: "49E0B0.flt_597989",
        ea: 0x00597989,
        vals: [
            1086324736, 1086324736, 1086324736, 1086324736, 1086324736, 1086324736, 1086324736,
        ],
    },
    R635LfObs {
        label: "49E0B0.dbl_59798D",
        ea: 0x0059798D,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "49E0B0.dword_5B848C",
        ea: 0x005B848C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "49E0B0.dword_5C3998",
        ea: 0x005C3998,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "49E0B0.dword_729284",
        ea: 0x00729284,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R635LfObs {
        label: "49E0B0.dword_72B5BC",
        ea: 0x0072B5BC,
        vals: [0, 0, 0, 0, 0, 1, 0],
    },
    R635LfObs {
        label: "49E0B0.dword_8287C0",
        ea: 0x008287C0,
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    R635LfObs {
        label: "478780.dword_5B37E8",
        ea: 0x005B37E8,
        vals: [20, 20, 20, 20, 20, 20, 20],
    },
    R635LfObs {
        label: "478780.dword_68C304",
        ea: 0x0068C304,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "478780.dword_68C340",
        ea: 0x0068C340,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "478780.dword_68C438",
        ea: 0x0068C438,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "478780.dword_68C43C",
        ea: 0x0068C43C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "478780.dword_68C440",
        ea: 0x0068C440,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "478780.dword_68C448",
        ea: 0x0068C448,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "478780.dword_729284",
        ea: 0x00729284,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R635LfObs {
        label: "478780.dword_72B5B4",
        ea: 0x0072B5B4,
        vals: [13, 13, 13, 13, 13, 13, 13],
    },
    R635LfObs {
        label: "478780.dword_7C4BEC",
        ea: 0x007C4BEC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "478780.dword_821B30",
        ea: 0x00821B30,
        vals: [365, 365, 365, 365, 365, 359, 56],
    },
    R635LfObs {
        label: "52E5E0.dword_661980",
        ea: 0x00661980,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "52E5E0.dword_825D84",
        ea: 0x00825D84,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "52E5E0.dword_898B1C",
        ea: 0x00898B1C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "52E5E0.dword_898B20",
        ea: 0x00898B20,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "52E5E0.dword_9E6D54",
        ea: 0x009E6D54,
        vals: [4066, 3960, 3962, 4527, 4527, 2328, 5712],
    },
    R635LfObs {
        label: "47DDF0.dword_5B3CB8",
        ea: 0x005B3CB8,
        vals: [160, 160, 160, 160, 160, 160, 160],
    },
    R635LfObs {
        label: "47DDF0.dword_5B3CBC",
        ea: 0x005B3CBC,
        vals: [160, 160, 160, 160, 160, 160, 160],
    },
    R635LfObs {
        label: "47DDF0.dword_5B3CC0",
        ea: 0x005B3CC0,
        vals: [30, 30, 30, 30, 30, 30, 30],
    },
    R635LfObs {
        label: "47DDF0.dword_5B3CC4",
        ea: 0x005B3CC4,
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    R635LfObs {
        label: "47DDF0.dword_68C81C",
        ea: 0x0068C81C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "47DDF0.dword_68C82C",
        ea: 0x0068C82C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "47DDF0.dword_68C83C",
        ea: 0x0068C83C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "47DDF0.dword_68C840",
        ea: 0x0068C840,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "47DDF0.dword_68C844",
        ea: 0x0068C844,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "47DDF0.dword_68C848",
        ea: 0x0068C848,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "47DDF0.dword_68C84C",
        ea: 0x0068C84C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "47DDF0.dword_68C850",
        ea: 0x0068C850,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "47DDF0.dword_68C854",
        ea: 0x0068C854,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "47DDF0.dword_68C858",
        ea: 0x0068C858,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "47DDF0.dword_68C85C",
        ea: 0x0068C85C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "47DDF0.dword_68C860",
        ea: 0x0068C860,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "47DDF0.dword_68C864",
        ea: 0x0068C864,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "47DDF0.dword_821B30",
        ea: 0x00821B30,
        vals: [365, 365, 365, 365, 365, 359, 56],
    },
    R635LfObs {
        label: "47DDF0.dword_821B34",
        ea: 0x00821B34,
        vals: [460, 460, 460, 460, 460, 202, 103],
    },
    R635LfObs {
        label: "47DDF0.dword_9E6D54",
        ea: 0x009E6D54,
        vals: [4066, 3960, 3962, 4527, 4527, 2328, 5712],
    },
    R635LfObs {
        label: "47DDF0.B8_0",
        ea: 0x005B3CB8,
        vals: [160, 160, 160, 160, 160, 160, 160],
    },
    R635LfObs {
        label: "47DDF0.BC_0",
        ea: 0x005B3CBC,
        vals: [160, 160, 160, 160, 160, 160, 160],
    },
    R635LfObs {
        label: "47DDF0.C0_0",
        ea: 0x005B3CC0,
        vals: [30, 30, 30, 30, 30, 30, 30],
    },
    R635LfObs {
        label: "47DDF0.C4_0",
        ea: 0x005B3CC4,
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    R635LfObs {
        label: "47DDF0.B8_1",
        ea: 0x005B3CCC,
        vals: [132, 132, 132, 132, 132, 132, 132],
    },
    R635LfObs {
        label: "47DDF0.BC_1",
        ea: 0x005B3CD0,
        vals: [132, 132, 132, 132, 132, 132, 132],
    },
    R635LfObs {
        label: "47DDF0.C0_1",
        ea: 0x005B3CD4,
        vals: [40, 40, 40, 40, 40, 40, 40],
    },
    R635LfObs {
        label: "47DDF0.C4_1",
        ea: 0x005B3CD8,
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    R635LfObs {
        label: "47DDF0.B8_2",
        ea: 0x005B3CE0,
        vals: [112, 112, 112, 112, 112, 112, 112],
    },
    R635LfObs {
        label: "47DDF0.BC_2",
        ea: 0x005B3CE4,
        vals: [112, 112, 112, 112, 112, 112, 112],
    },
    R635LfObs {
        label: "47DDF0.C0_2",
        ea: 0x005B3CE8,
        vals: [50, 50, 50, 50, 50, 50, 50],
    },
    R635LfObs {
        label: "47DDF0.C4_2",
        ea: 0x005B3CEC,
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    R635LfObs {
        label: "47DDF0.B8_3",
        ea: 0x005B3CF4,
        vals: [80, 80, 80, 80, 80, 80, 80],
    },
    R635LfObs {
        label: "47DDF0.BC_3",
        ea: 0x005B3CF8,
        vals: [80, 80, 80, 80, 80, 80, 80],
    },
    R635LfObs {
        label: "47DDF0.C0_3",
        ea: 0x005B3CFC,
        vals: [60, 60, 60, 60, 60, 60, 60],
    },
    R635LfObs {
        label: "47DDF0.C4_3",
        ea: 0x005B3D00,
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    R635LfObs {
        label: "47DDF0.B8_4",
        ea: 0x005B3D08,
        vals: [72, 72, 72, 72, 72, 72, 72],
    },
    R635LfObs {
        label: "47DDF0.BC_4",
        ea: 0x005B3D0C,
        vals: [72, 72, 72, 72, 72, 72, 72],
    },
    R635LfObs {
        label: "47DDF0.C0_4",
        ea: 0x005B3D10,
        vals: [70, 70, 70, 70, 70, 70, 70],
    },
    R635LfObs {
        label: "47DDF0.C4_4",
        ea: 0x005B3D14,
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    R635LfObs {
        label: "47DDF0.B8_5",
        ea: 0x005B3D1C,
        vals: [60, 60, 60, 60, 60, 60, 60],
    },
    R635LfObs {
        label: "47DDF0.BC_5",
        ea: 0x005B3D20,
        vals: [60, 60, 60, 60, 60, 60, 60],
    },
    R635LfObs {
        label: "47DDF0.C0_5",
        ea: 0x005B3D24,
        vals: [80, 80, 80, 80, 80, 80, 80],
    },
    R635LfObs {
        label: "47DDF0.C4_5",
        ea: 0x005B3D28,
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    R635LfObs {
        label: "47DDF0.B8_6",
        ea: 0x005B3D30,
        vals: [48, 48, 48, 48, 48, 48, 48],
    },
    R635LfObs {
        label: "47DDF0.BC_6",
        ea: 0x005B3D34,
        vals: [48, 48, 48, 48, 48, 48, 48],
    },
    R635LfObs {
        label: "47DDF0.C0_6",
        ea: 0x005B3D38,
        vals: [200, 200, 200, 200, 200, 200, 200],
    },
    R635LfObs {
        label: "47DDF0.C4_6",
        ea: 0x005B3D3C,
        vals: [9999, 9999, 9999, 9999, 9999, 9999, 9999],
    },
    R635LfObs {
        label: "42A340.byte_5CEFF8",
        ea: 0x005CEFF8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "42A340.dword_5CF000",
        ea: 0x005CF000,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "42A340.dword_5CF020",
        ea: 0x005CF020,
        vals: [512, 512, 512, 512, 512, 0, 512],
    },
    R635LfObs {
        label: "42A340.dword_5CF088",
        ea: 0x005CF088,
        vals: [5964, 5964, 5964, 5964, 5964, 0, 6006],
    },
    R635LfObs {
        label: "42A340.dword_5CF0EC",
        ea: 0x005CF0EC,
        vals: [4, 4, 4, 4, 4, 4294967295, 4],
    },
    R635LfObs {
        label: "42A340.dword_661A88",
        ea: 0x00661A88,
        vals: [6692248, 6692248, 6692248, 6692248, 6692248, 0, 6692248],
    },
    R635LfObs {
        label: "42A340.dword_661A8C",
        ea: 0x00661A8C,
        vals: [6695020, 6695020, 6695020, 6695020, 6695020, 0, 6695020],
    },
    R635LfObs {
        label: "42A340.dword_7C4BEC",
        ea: 0x007C4BEC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "42A340.dword_7C4BF4",
        ea: 0x007C4BF4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "42A340.dword_7C4CEC",
        ea: 0x007C4CEC,
        vals: [2, 2, 2, 2, 2, 2, 2],
    },
    R635LfObs {
        label: "42A340.dword_7C4D24",
        ea: 0x007C4D24,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "42A340.dword_7C4D30",
        ea: 0x007C4D30,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "42A340.dword_7C4D40",
        ea: 0x007C4D40,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "42A340.dword_7C4D54",
        ea: 0x007C4D54,
        vals: [7, 7, 7, 7, 7, 7, 7],
    },
    R635LfObs {
        label: "42A340.dword_853B5C",
        ea: 0x00853B5C,
        vals: [559, 466, 468, 669, 674, 0, 470],
    },
    R635LfObs {
        label: "544280.dbl_5A9DEB",
        ea: 0x005A9DEB,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "544280.flt_5A9DF3",
        ea: 0x005A9DF3,
        vals: [
            1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824,
        ],
    },
    R635LfObs {
        label: "544280.dbl_5A9DFB",
        ea: 0x005A9DFB,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "544280.dbl_5A9E03",
        ea: 0x005A9E03,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "544280.dword_680F78",
        ea: 0x00680F78,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "544280.dword_680F7C",
        ea: 0x00680F7C,
        vals: [
            1164967936, 1164967936, 1164967936, 1164967936, 1164967936, 1142947840, 1164967936,
        ],
    },
    R635LfObs {
        label: "544280.dword_680F80",
        ea: 0x00680F80,
        vals: [1123024896, 1123024896, 0, 1123024896, 1123024896, 0, 0],
    },
    R635LfObs {
        label: "544280.dword_680F84",
        ea: 0x00680F84,
        vals: [
            1157562368, 1157562368, 1158086656, 1157562368, 1157562368, 1139802112, 1158086656,
        ],
    },
    R635LfObs {
        label: "544280.dword_680F94",
        ea: 0x00680F94,
        vals: [
            1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216, 1065353216,
        ],
    },
    R635LfObs {
        label: "544280.dword_828FD0",
        ea: 0x00828FD0,
        vals: [
            87693840, 44112400, 44833296, 44243472, 44112400, 44112400, 43588112,
        ],
    },
    R635LfObs {
        label: "544280.dword_828FD4",
        ea: 0x00828FD4,
        vals: [
            8388508, 8388508, 8388508, 8388508, 8388508, 8388508, 8388508,
        ],
    },
    R635LfObs {
        label: "544280.dword_828FD8",
        ea: 0x00828FD8,
        vals: [
            87940256, 44367168, 44879488, 44489024, 44359392, 44112416, 43726368,
        ],
    },
    R635LfObs {
        label: "544280.qword_829058",
        ea: 0x00829058,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "544280.dword_8B1BD8",
        ea: 0x008B1BD8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "544280.dword_8B1BEC",
        ea: 0x008B1BEC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "544280.flt_8B1BFC",
        ea: 0x008B1BFC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "544280.flt_8B1C04",
        ea: 0x008B1C04,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "544280.unk_8B1C3C",
        ea: 0x008B1C3C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "544280.dword_8B1C48",
        ea: 0x008B1C48,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "544280.flt_8B6748",
        ea: 0x008B6748,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "544280.flt_8B674C",
        ea: 0x008B674C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "544280.flt_8B6750",
        ea: 0x008B6750,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "544280.unk_8BB248",
        ea: 0x008BB248,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4123A0.dbl_591898",
        ea: 0x00591898,
        vals: [
            3985729651, 3985729651, 3985729651, 3985729651, 3985729651, 3985729651, 3985729651,
        ],
    },
    R635LfObs {
        label: "4123A0.dbl_5918A0",
        ea: 0x005918A0,
        vals: [
            386914136, 386914136, 386914136, 386914136, 386914136, 386914136, 386914136,
        ],
    },
    R635LfObs {
        label: "4123A0.dbl_5918A8",
        ea: 0x005918A8,
        vals: [
            487908285, 487908285, 487908285, 487908285, 487908285, 487908285, 487908285,
        ],
    },
    R635LfObs {
        label: "4123A0.dbl_5918B0",
        ea: 0x005918B0,
        vals: [
            2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378,
        ],
    },
    R635LfObs {
        label: "4123A0.dbl_5918B8",
        ea: 0x005918B8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4123A0.dword_5B2C44",
        ea: 0x005B2C44,
        vals: [46487, 46667, 20007, 43415, 30511, 4168396545, 59935],
    },
    R635LfObs {
        label: "4123A0.dword_5B2C48",
        ea: 0x005B2C48,
        vals: [
            81753235, 83969625, 84042093, 112316563, 112377093, 1, 179530453,
        ],
    },
    R635LfObs {
        label: "4123A0.dword_5CC590",
        ea: 0x005CC590,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4123A0.dword_689DBC",
        ea: 0x00689DBC,
        vals: [
            2900538775, 1780135499, 747195943, 526231959, 266630959, 0, 2095049247,
        ],
    },
    R635LfObs {
        label: "4123A0.dword_853B5C",
        ea: 0x00853B5C,
        vals: [559, 466, 468, 669, 674, 0, 470],
    },
    R635LfObs {
        label: "4123A0.C590_0",
        ea: 0x005CC590,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4123A0.C590_1",
        ea: 0x005CC5A8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4123A0.C590_2",
        ea: 0x005CC5C0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4123A0.C590_3",
        ea: 0x005CC5D8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4123A0.C590_4",
        ea: 0x005CC5F0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4123A0.C590_5",
        ea: 0x005CC608,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "42FA90.dword_5AEBF4",
        ea: 0x005AEBF4,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R635LfObs {
        label: "42FA90.dword_5CF098",
        ea: 0x005CF098,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "42FA90.dword_5CF390",
        ea: 0x005CF390,
        vals: [
            96653256, 53071816, 53792712, 53202888, 53071816, 0, 52547528,
        ],
    },
    R635LfObs {
        label: "42FA90.dword_5CF398",
        ea: 0x005CF398,
        vals: [
            96660224, 53078784, 53799680, 53209856, 53078784, 0, 52554496,
        ],
    },
    R635LfObs {
        label: "42FA90.dword_7C4BEC",
        ea: 0x007C4BEC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "498530.unk_5B82FC",
        ea: 0x005B82FC,
        vals: [3, 3, 3, 3, 3, 3, 3],
    },
    R635LfObs {
        label: "498530.unk_5B8300",
        ea: 0x005B8300,
        vals: [5, 5, 5, 5, 5, 5, 5],
    },
    R635LfObs {
        label: "498530.unk_5B8304",
        ea: 0x005B8304,
        vals: [5, 5, 5, 5, 5, 5, 5],
    },
    R635LfObs {
        label: "498530.dword_7C3C10",
        ea: 0x007C3C10,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "498530.dword_7C3DC0",
        ea: 0x007C3DC0,
        vals: [4, 4, 4, 4, 4, 4, 4],
    },
    R635LfObs {
        label: "498530.byte_7C4B30",
        ea: 0x007C4B30,
        vals: [82, 82, 82, 82, 82, 82, 82],
    },
    R635LfObs {
        label: "498530.byte_7C4B84",
        ea: 0x007C4B84,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "498530.dword_7C4BEC",
        ea: 0x007C4BEC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "498530.dword_7C4D24",
        ea: 0x007C4D24,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4D6FE0.flt_599ACB",
        ea: 0x00599ACB,
        vals: [
            1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608, 1056964608,
        ],
    },
    R635LfObs {
        label: "4D6FE0.flt_599ACF",
        ea: 0x00599ACF,
        vals: [
            1082130432, 1082130432, 1082130432, 1082130432, 1082130432, 1082130432, 1082130432,
        ],
    },
    R635LfObs {
        label: "4D6FE0.flt_599AD3",
        ea: 0x00599AD3,
        vals: [
            1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824, 1073741824,
        ],
    },
    R635LfObs {
        label: "4D6FE0.dword_5BBEFC",
        ea: 0x005BBEFC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4D6FE0.flt_5BBF00",
        ea: 0x005BBF00,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4D6FE0.dword_5BBF0C",
        ea: 0x005BBF0C,
        vals: [
            4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295,
        ],
    },
    R635LfObs {
        label: "4D6FE0.flt_5BBF1C",
        ea: 0x005BBF1C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4D6FE0.flt_5BBF20",
        ea: 0x005BBF20,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4D6FE0.dword_5BBF2C",
        ea: 0x005BBF2C,
        vals: [
            4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295,
        ],
    },
    R635LfObs {
        label: "4D6FE0.flt_5BBF3C",
        ea: 0x005BBF3C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4D6FE0.flt_5BBF40",
        ea: 0x005BBF40,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4D6FE0.dword_5BBF4C",
        ea: 0x005BBF4C,
        vals: [
            4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295,
        ],
    },
    R635LfObs {
        label: "4D6FE0.dword_5BBF5C",
        ea: 0x005BBF5C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4D6FE0.flt_5BBF60",
        ea: 0x005BBF60,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4D6FE0.dword_5BBF6C",
        ea: 0x005BBF6C,
        vals: [
            4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295,
        ],
    },
    R635LfObs {
        label: "4D6FE0.dword_5C09A0",
        ea: 0x005C09A0,
        vals: [
            4290822336, 4290822336, 4290822336, 4290822336, 4290822336, 4294967295, 4294960192,
        ],
    },
    R635LfObs {
        label: "4D6FE0.dword_7C4BEC",
        ea: 0x007C4BEC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4D6FE0.dword_7C4D40",
        ea: 0x007C4D40,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4D6FE0.flt_7CB074",
        ea: 0x007CB074,
        vals: [
            1076677837, 1076677837, 1076677837, 1076677837, 1076677837, 0, 1076677837,
        ],
    },
    R635LfObs {
        label: "4D6FE0.flt_7CB078",
        ea: 0x007CB078,
        vals: [
            1074790400, 1074790400, 1074790400, 1074790400, 1074790400, 0, 1074790400,
        ],
    },
    R635LfObs {
        label: "4D6FE0.flt_7CB07C",
        ea: 0x007CB07C,
        vals: [
            1116733440, 1116733440, 1116733440, 1116733440, 1116733440, 0, 1116733440,
        ],
    },
    R635LfObs {
        label: "4D6FE0.flt_7CB088",
        ea: 0x007CB088,
        vals: [
            1083179008, 1083179008, 1083179008, 1083179008, 1083179008, 0, 1083179008,
        ],
    },
    R635LfObs {
        label: "4D6FE0.flt_7CB08C",
        ea: 0x007CB08C,
        vals: [
            1083179008, 1083179008, 1083179008, 1083179008, 1083179008, 0, 1083179008,
        ],
    },
    R635LfObs {
        label: "4D6FE0.dword_7CB094",
        ea: 0x007CB094,
        vals: [4316, 4316, 4316, 4316, 4316, 0, 4316],
    },
    R635LfObs {
        label: "4D6FE0.dword_7CB0B8",
        ea: 0x007CB0B8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4D6FE0.dword_80BAF0",
        ea: 0x0080BAF0,
        vals: [
            1129840640, 1129840640, 1129840640, 1129840640, 1129840640, 0, 1129840640,
        ],
    },
    R635LfObs {
        label: "4D6FE0.dword_80BAF4",
        ea: 0x0080BAF4,
        vals: [
            1107034112, 1107034112, 1107034112, 1107034112, 1107034112, 0, 1107034112,
        ],
    },
    R635LfObs {
        label: "4D6FE0.flt_80BAFC",
        ea: 0x0080BAFC,
        vals: [
            1114832896, 1114832896, 1114832896, 1114832896, 1114832896, 0, 1114832896,
        ],
    },
    R635LfObs {
        label: "4D6FE0.dword_80BB00",
        ea: 0x0080BB00,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4D6FE0.flt_80BB04",
        ea: 0x0080BB04,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4D6FE0.dword_810630",
        ea: 0x00810630,
        vals: [8, 8, 8, 8, 8, 0, 8],
    },
    R635LfObs {
        label: "4D6FE0.dword_810638",
        ea: 0x00810638,
        vals: [
            1099956224, 1099956224, 1099956224, 1099956224, 1099956224, 0, 1099956224,
        ],
    },
    R635LfObs {
        label: "4D6FE0.dword_81063C",
        ea: 0x0081063C,
        vals: [
            1154310144, 1154310144, 1154310144, 1154310144, 1154310144, 0, 1154310144,
        ],
    },
    R635LfObs {
        label: "4D6FE0.flt_810640",
        ea: 0x00810640,
        vals: [
            1131020288, 1131020288, 1131020288, 1131020288, 1131020288, 0, 1131020288,
        ],
    },
    R635LfObs {
        label: "4D6FE0.dword_810644",
        ea: 0x00810644,
        vals: [
            1154807808, 1154807808, 1154807808, 1154807808, 1154807808, 0, 1154807808,
        ],
    },
    R635LfObs {
        label: "4D6FE0.dword_810648",
        ea: 0x00810648,
        vals: [7, 7, 7, 7, 7, 0, 7],
    },
    R635LfObs {
        label: "4D6FE0.dword_8108B8",
        ea: 0x008108B8,
        vals: [8, 8, 8, 8, 8, 0, 8],
    },
    R635LfObs {
        label: "4D6FE0.dword_8108C0",
        ea: 0x008108C0,
        vals: [
            4294955264, 4293131007, 4294955264, 4294955264, 4294048767, 0, 4293918719,
        ],
    },
    R635LfObs {
        label: "4D6FE0.dword_8108C4",
        ea: 0x008108C4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4D6FE0.dword_8108C8",
        ea: 0x008108C8,
        vals: [
            4288679952, 4288679952, 4288679952, 4288679952, 4288679952, 0, 4288679952,
        ],
    },
    R635LfObs {
        label: "4D6FE0.dword_8108CC",
        ea: 0x008108CC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4D6FE0.dword_8108D0",
        ea: 0x008108D0,
        vals: [7, 7, 7, 7, 7, 0, 7],
    },
    R635LfObs {
        label: "4D6FE0.dword_8108D4",
        ea: 0x008108D4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4D6FE0.dword_853A9C",
        ea: 0x00853A9C,
        vals: [2160, 2160, 2160, 2160, 2160, 480, 2160],
    },
    R635LfObs {
        label: "4D6FE0.dword_9E7FEC",
        ea: 0x009E7FEC,
        vals: [
            1898058336, 1934037600, 1934037600, 1934037600, 1934037600, 1931022944, 1931022944,
        ],
    },
    R635LfObs {
        label: "4D6FE0.C0_0",
        ea: 0x008108C0,
        vals: [
            4294955264, 4293131007, 4294955264, 4294955264, 4294048767, 0, 4293918719,
        ],
    },
    R635LfObs {
        label: "4D6FE0.D0_0",
        ea: 0x008108D0,
        vals: [7, 7, 7, 7, 7, 0, 7],
    },
    R635LfObs {
        label: "4D6FE0.C0_1",
        ea: 0x008108DC,
        vals: [
            4283193343, 4294955264, 4282532351, 4283193343, 4294955264, 0, 4294903553,
        ],
    },
    R635LfObs {
        label: "4D6FE0.D0_1",
        ea: 0x008108EC,
        vals: [6, 6, 6, 6, 6, 0, 6],
    },
    R635LfObs {
        label: "4D6FE0.C0_2",
        ea: 0x008108F8,
        vals: [
            4293522431, 4283193343, 4282335056, 4293522431, 4294048767, 0, 4293918719,
        ],
    },
    R635LfObs {
        label: "4D6FE0.D0_2",
        ea: 0x00810908,
        vals: [5, 5, 5, 5, 5, 0, 5],
    },
    R635LfObs {
        label: "4D6FE0.C0_3",
        ea: 0x00810914,
        vals: [
            4283453520, 4293918719, 4293522431, 4283453520, 4294955264, 0, 4278220543,
        ],
    },
    R635LfObs {
        label: "4D6FE0.D0_3",
        ea: 0x00810924,
        vals: [4, 4, 4, 4, 4, 0, 4],
    },
    R635LfObs {
        label: "4D6FE0.C0_4",
        ea: 0x00810930,
        vals: [
            4294955265, 4294903553, 4294959128, 4294955265, 4282816511, 0, 4294959128,
        ],
    },
    R635LfObs {
        label: "4D6FE0.D0_4",
        ea: 0x00810940,
        vals: [3, 3, 3, 3, 3, 0, 3],
    },
    R635LfObs {
        label: "4D6FE0.C0_5",
        ea: 0x0081094C,
        vals: [
            4294904832, 4294904832, 4293852159, 4294904832, 4283453520, 0, 4283193343,
        ],
    },
    R635LfObs {
        label: "4D6FE0.D0_5",
        ea: 0x0081095C,
        vals: [2, 2, 2, 2, 2, 0, 2],
    },
    R635LfObs {
        label: "4D6FE0.C0_6",
        ea: 0x00810968,
        vals: [
            4293852159, 4294955264, 4294955265, 4293852159, 4294904832, 0, 4294955264,
        ],
    },
    R635LfObs {
        label: "4D6FE0.D0_6",
        ea: 0x00810978,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R635LfObs {
        label: "4D6FE0.C0_7",
        ea: 0x00810984,
        vals: [
            4294048767, 4294048767, 4294048767, 4294048767, 4294048767, 0, 4294048767,
        ],
    },
    R635LfObs {
        label: "4D6FE0.D0_7",
        ea: 0x00810994,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4D6FE0.C8_0",
        ea: 0x008108C8,
        vals: [
            4288679952, 4288679952, 4288679952, 4288679952, 4288679952, 0, 4288679952,
        ],
    },
    R635LfObs {
        label: "4D6FE0.C4_0",
        ea: 0x008108C4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4D6FE0.CC_0",
        ea: 0x008108CC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4FE130.dbl_59BBE0",
        ea: 0x0059BBE0,
        vals: [
            2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378, 2576980378,
        ],
    },
    R635LfObs {
        label: "4FE130.dword_7C4BEC",
        ea: 0x007C4BEC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "4FE130.dword_7C4D24",
        ea: 0x007C4D24,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "503820.flt_59BEBC",
        ea: 0x0059BEBC,
        vals: [
            931135488, 931135488, 931135488, 931135488, 931135488, 931135488, 931135488,
        ],
    },
    R635LfObs {
        label: "503820.off_5BD414",
        ea: 0x005BD414,
        vals: [
            5881543, 5881543, 5881543, 5881543, 5881543, 5881543, 5881543,
        ],
    },
    R635LfObs {
        label: "503820.word_5BD418",
        ea: 0x005BD418,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "503820.dword_5BD41C",
        ea: 0x005BD41C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "503820.dword_5BD420",
        ea: 0x005BD420,
        vals: [65536, 65536, 65536, 65536, 65536, 65536, 65536],
    },
    R635LfObs {
        label: "503820.t0.name",
        ea: 0x005BD414,
        vals: [
            5881543, 5881543, 5881543, 5881543, 5881543, 5881543, 5881543,
        ],
    },
    R635LfObs {
        label: "503820.t0.flag",
        ea: 0x005BD418,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "503820.t0.off",
        ea: 0x005BD41C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R635LfObs {
        label: "503820.t0.typecnt",
        ea: 0x005BD420,
        vals: [65536, 65536, 65536, 65536, 65536, 65536, 65536],
    },
    R635LfObs {
        label: "503820.t1.name",
        ea: 0x005BD428,
        vals: [
            5881557, 5881557, 5881557, 5881557, 5881557, 5881557, 5881557,
        ],
    },
    R635LfObs {
        label: "503820.t1.flag",
        ea: 0x005BD42C,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R635LfObs {
        label: "503820.t1.off",
        ea: 0x005BD430,
        vals: [4, 4, 4, 4, 4, 4, 4],
    },
    R635LfObs {
        label: "503820.t1.typecnt",
        ea: 0x005BD434,
        vals: [65536, 65536, 65536, 65536, 65536, 65536, 65536],
    },
    R635LfObs {
        label: "503820.t2.name",
        ea: 0x005BD43C,
        vals: [
            5881576, 5881576, 5881576, 5881576, 5881576, 5881576, 5881576,
        ],
    },
    R635LfObs {
        label: "503820.t2.flag",
        ea: 0x005BD440,
        vals: [2, 2, 2, 2, 2, 2, 2],
    },
    R635LfObs {
        label: "503820.t2.off",
        ea: 0x005BD444,
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    R635LfObs {
        label: "503820.t2.typecnt",
        ea: 0x005BD448,
        vals: [65540, 65540, 65540, 65540, 65540, 65540, 65540],
    },
    R635LfObs {
        label: "503820.t3.name",
        ea: 0x005BD450,
        vals: [
            5881586, 5881586, 5881586, 5881586, 5881586, 5881586, 5881586,
        ],
    },
    R635LfObs {
        label: "503820.t3.flag",
        ea: 0x005BD454,
        vals: [3, 3, 3, 3, 3, 3, 3],
    },
    R635LfObs {
        label: "503820.t3.off",
        ea: 0x005BD458,
        vals: [12, 12, 12, 12, 12, 12, 12],
    },
    R635LfObs {
        label: "503820.t3.typecnt",
        ea: 0x005BD45C,
        vals: [65536, 65536, 65536, 65536, 65536, 65536, 65536],
    },
    R635LfObs {
        label: "503820.t4.name",
        ea: 0x005BD464,
        vals: [
            5881638, 5881638, 5881638, 5881638, 5881638, 5881638, 5881638,
        ],
    },
    R635LfObs {
        label: "503820.t4.flag",
        ea: 0x005BD468,
        vals: [75, 75, 75, 75, 75, 75, 75],
    },
    R635LfObs {
        label: "503820.t4.off",
        ea: 0x005BD46C,
        vals: [16, 16, 16, 16, 16, 16, 16],
    },
    R635LfObs {
        label: "503820.t4.typecnt",
        ea: 0x005BD470,
        vals: [65536, 65536, 65536, 65536, 65536, 65536, 65536],
    },
    R635LfObs {
        label: "503820.t5.name",
        ea: 0x005BD478,
        vals: [
            5881681, 5881681, 5881681, 5881681, 5881681, 5881681, 5881681,
        ],
    },
    R635LfObs {
        label: "503820.t5.flag",
        ea: 0x005BD47C,
        vals: [4, 4, 4, 4, 4, 4, 4],
    },
    R635LfObs {
        label: "503820.t5.off",
        ea: 0x005BD480,
        vals: [20, 20, 20, 20, 20, 20, 20],
    },
    R635LfObs {
        label: "503820.t5.typecnt",
        ea: 0x005BD484,
        vals: [65536, 65536, 65536, 65536, 65536, 65536, 65536],
    },
];

pub fn r635lf_obs(label: &str) -> [u32; 7] {
    for o in R635LF_OBS {
        if o.label == label {
            return o.vals;
        }
    }
    panic!("unknown observation label: {label}");
}

pub struct R635Lf503820Field {
    pub name: &'static str,
    pub flag: u32,
    pub offset: u32,
    pub kind: u32,
    pub count: u32,
}

pub const R635LF_503820_FIELDS: [R635Lf503820Field; 81] = [
    R635Lf503820Field {
        name: "Serial Number",
        flag: 0,
        offset: 0x0,
        kind: 0,
        count: 1,
    },
    R635Lf503820Field {
        name: "Car Classification",
        flag: 1,
        offset: 0x4,
        kind: 0,
        count: 1,
    },
    R635Lf503820Field {
        name: "mass [kg]",
        flag: 2,
        offset: 0x8,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "number of gears (reverse + neutral + forward gears)",
        flag: 3,
        offset: 0xc,
        kind: 0,
        count: 1,
    },
    R635Lf503820Field {
        name: "number of gears (automatic, r, n, forward)",
        flag: 75,
        offset: 0x10,
        kind: 0,
        count: 1,
    },
    R635Lf503820Field {
        name: "gear shift delay (ticks)",
        flag: 4,
        offset: 0x14,
        kind: 0,
        count: 1,
    },
    R635Lf503820Field {
        name: "shift blip in rpm (size 8)",
        flag: 5,
        offset: 0x18,
        kind: 0,
        count: 8,
    },
    R635Lf503820Field {
        name: "brake blip in rpm (size 8)",
        flag: 6,
        offset: 0x38,
        kind: 0,
        count: 8,
    },
    R635Lf503820Field {
        name: "velocity to rpm ratio (size 8)",
        flag: 7,
        offset: 0x98,
        kind: 4,
        count: 8,
    },
    R635Lf503820Field {
        name: "velocity to rpm ratio automatic(size 8)",
        flag: 76,
        offset: 0xb8,
        kind: 4,
        count: 8,
    },
    R635Lf503820Field {
        name: "gear ratios (size 8)",
        flag: 8,
        offset: 0x58,
        kind: 4,
        count: 8,
    },
    R635Lf503820Field {
        name: "gear ratios automatic (size 8)",
        flag: 77,
        offset: 0x78,
        kind: 4,
        count: 8,
    },
    R635Lf503820Field {
        name: "gear efficiency (size 8)",
        flag: 9,
        offset: 0xd8,
        kind: 4,
        count: 8,
    },
    R635Lf503820Field {
        name: "gear efficiency automatic (size 8)",
        flag: 78,
        offset: 0xf8,
        kind: 4,
        count: 8,
    },
    R635Lf503820Field {
        name: "torque curve (size 21) in 500 rpm increments",
        flag: 10,
        offset: 0x118,
        kind: 4,
        count: 21,
    },
    R635Lf503820Field {
        name: "final gear",
        flag: 11,
        offset: 0x16c,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "final gear automatic",
        flag: 79,
        offset: 0x170,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "engine minimum rpm",
        flag: 12,
        offset: 0x174,
        kind: 0,
        count: 1,
    },
    R635Lf503820Field {
        name: "engine redline in rpm",
        flag: 13,
        offset: 0x178,
        kind: 0,
        count: 1,
    },
    R635Lf503820Field {
        name: "maximum velocity of car [m/s]",
        flag: 14,
        offset: 0x17c,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "top speed cap [m/s]",
        flag: 15,
        offset: 0x180,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "front drive ratio",
        flag: 16,
        offset: 0x184,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "Uses Antilock Brake System",
        flag: 17,
        offset: 0x188,
        kind: 1,
        count: 1,
    },
    R635Lf503820Field {
        name: "maximum braking deceleration",
        flag: 18,
        offset: 0x18c,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "front bias brake ratio",
        flag: 19,
        offset: 0x190,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "gas increasing curve",
        flag: 20,
        offset: 0x194,
        kind: 1,
        count: 8,
    },
    R635Lf503820Field {
        name: "gas decreasing curve",
        flag: 21,
        offset: 0x19c,
        kind: 1,
        count: 8,
    },
    R635Lf503820Field {
        name: "brake increasing curve",
        flag: 22,
        offset: 0x1a4,
        kind: 4,
        count: 8,
    },
    R635Lf503820Field {
        name: "brake decreasing curve",
        flag: 23,
        offset: 0x1c4,
        kind: 4,
        count: 8,
    },
    R635Lf503820Field {
        name: "wheel base",
        flag: 24,
        offset: 0x1e4,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "front grip bias",
        flag: 25,
        offset: 0x1e8,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "power steering (boolean)",
        flag: 26,
        offset: 0x1ec,
        kind: 0,
        count: 1,
    },
    R635Lf503820Field {
        name: "minimum steering acceleration",
        flag: 27,
        offset: 0x1f0,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "turn in ramp",
        flag: 28,
        offset: 0x1f4,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "turn out ramp",
        flag: 29,
        offset: 0x1f8,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "lateral acceleration grip multiplier",
        flag: 30,
        offset: 0x1fc,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "understeer gradient",
        flag: 80,
        offset: 0x200,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "aerodynamic downforce multiplier",
        flag: 31,
        offset: 0x204,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "gas off factor",
        flag: 32,
        offset: 0x208,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "g transfer factor",
        flag: 33,
        offset: 0x20c,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "turning circle radius",
        flag: 34,
        offset: 0x210,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "tire specs front",
        flag: 35,
        offset: 0x214,
        kind: 0,
        count: 3,
    },
    R635Lf503820Field {
        name: "tire specs rear",
        flag: 36,
        offset: 0x220,
        kind: 0,
        count: 3,
    },
    R635Lf503820Field {
        name: "tire wear",
        flag: 37,
        offset: 0x22c,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "Slide Multiplier",
        flag: 38,
        offset: 0x230,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "Spin Velocity Cap",
        flag: 39,
        offset: 0x234,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "Slide Velocity Cap",
        flag: 40,
        offset: 0x238,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "Slide Assistance Factor",
        flag: 41,
        offset: 0x23c,
        kind: 0,
        count: 1,
    },
    R635Lf503820Field {
        name: "Push Factor",
        flag: 42,
        offset: 0x240,
        kind: 0,
        count: 1,
    },
    R635Lf503820Field {
        name: "Low Turn Factor (the lower the figure, the better the turn)",
        flag: 43,
        offset: 0x244,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "High Turn Factor (the lower the figure, the better the turn)",
        flag: 44,
        offset: 0x248,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "pitch roll factor",
        flag: 45,
        offset: 0x24c,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "road bumpiness factor",
        flag: 46,
        offset: 0x250,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "spoiler function type",
        flag: 47,
        offset: 0x254,
        kind: 0,
        count: 1,
    },
    R635Lf503820Field {
        name: "spoiler activation speed [m/s]",
        flag: 48,
        offset: 0x258,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "gradual turn cutoff",
        flag: 49,
        offset: 0x25c,
        kind: 0,
        count: 1,
    },
    R635Lf503820Field {
        name: "medium turn cutoff",
        flag: 50,
        offset: 0x260,
        kind: 0,
        count: 1,
    },
    R635Lf503820Field {
        name: "sharp turn cutoff",
        flag: 51,
        offset: 0x264,
        kind: 0,
        count: 1,
    },
    R635Lf503820Field {
        name: "medium turn speed modifier",
        flag: 52,
        offset: 0x268,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "sharp turn speed modifier",
        flag: 53,
        offset: 0x26c,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "extreme turn speed modifier",
        flag: 54,
        offset: 0x270,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "subdivide level",
        flag: 55,
        offset: 0x274,
        kind: 0,
        count: 1,
    },
    R635Lf503820Field {
        name: "camera arm",
        flag: 56,
        offset: 0x278,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "Body Damage",
        flag: 57,
        offset: 0x27c,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "Engine Damage",
        flag: 58,
        offset: 0x280,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "Suspension Damage",
        flag: 59,
        offset: 0x284,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "Engine Tuning",
        flag: 60,
        offset: 0x288,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "Brake Balance",
        flag: 61,
        offset: 0x28c,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "Steering Speed",
        flag: 62,
        offset: 0x290,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "Gear Rat Factor",
        flag: 63,
        offset: 0x294,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "Suspension Stiffness",
        flag: 64,
        offset: 0x298,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "Aero Factor",
        flag: 65,
        offset: 0x29c,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "Tire Factor",
        flag: 66,
        offset: 0x2a0,
        kind: 4,
        count: 1,
    },
    R635Lf503820Field {
        name: "AI ACC0 acceleration table section",
        flag: 67,
        offset: 0x2a4,
        kind: 4,
        count: 14,
    },
    R635Lf503820Field {
        name: "AI ACC1 acceleration table section",
        flag: 68,
        offset: 0x2dc,
        kind: 4,
        count: 14,
    },
    R635Lf503820Field {
        name: "AI ACC2 acceleration table section",
        flag: 69,
        offset: 0x314,
        kind: 4,
        count: 14,
    },
    R635Lf503820Field {
        name: "AI ACC3 acceleration table section",
        flag: 70,
        offset: 0x34c,
        kind: 4,
        count: 14,
    },
    R635Lf503820Field {
        name: "AI ACC4 acceleration table section",
        flag: 71,
        offset: 0x384,
        kind: 4,
        count: 14,
    },
    R635Lf503820Field {
        name: "AI ACC5 acceleration table section",
        flag: 72,
        offset: 0x3bc,
        kind: 4,
        count: 14,
    },
    R635Lf503820Field {
        name: "AI ACC6 acceleration table section",
        flag: 73,
        offset: 0x3f4,
        kind: 4,
        count: 14,
    },
    R635Lf503820Field {
        name: "AI ACC7 acceleration table section",
        flag: 74,
        offset: 0x42c,
        kind: 4,
        count: 14,
    },
];

// ---------------------------------------------------------------------------
// Shared tiny helpers
// ---------------------------------------------------------------------------

fn r635lf_bits_f32(bits: u32) -> f32 {
    f32::from_bits(bits)
}

fn r635lf_bits_f64(lo: u32, hi: u32) -> f64 {
    f64::from_bits(((hi as u64) << 32) | lo as u64)
}

// ---------------------------------------------------------------------------
// 4A3810 -- race standings / classification setup
// ---------------------------------------------------------------------------

pub const R635LF_4A3810_ROW_STRIDE: usize = 693;
pub const R635LF_4A3810_STATE_BYTES: usize = 6308;

/// One row of the standings normalisation loop: decrement the trailing rank when
/// the head rank is strictly smaller (`if (dword_72BC28[0] < dword_72BC28[693*i]) --...`).
pub fn r635lf_4a3810_rank_adjust(head: i32, row: i32) -> i32 {
    if head < row {
        row - 1
    } else {
        row
    }
}

/// `dword_72BBB4[693*i] = 60 * dword_72BC28[693*i]`.
pub fn r635lf_4a3810_clock(rank: i32) -> i32 {
    60 * rank
}

/// Split classification when `v15 == 2`:
/// probe = v16/2 + 1, compared against v26[0] (lo) and v26[2] (hi).
/// Returns `(v34, v37)`.
pub fn r635lf_4a3810_split(half: i32, lo: i32, hi: i32) -> (u8, bool) {
    let probe = half / 2 + 1;
    if probe <= lo {
        (1, false)
    } else if probe <= hi {
        (2, true)
    } else {
        (0, true)
    }
}

/// Result bucket incremented for `*(&v12[512*v11 + 64*v30])`.
pub fn r635lf_4a3810_bucket(v: u32) -> u32 {
    match v {
        0 => 0,
        1 => 1,
        2 => 2,
        _ => 3,
    }
}

/// `v12[512*v11 + 64*v30 + 4*id]` -> the linear word index into the local grid.
pub fn r635lf_4a3810_window_index(x: usize, y: usize, id: usize) -> usize {
    512 * x + 64 * y + 4 * id
}

/// Classic branch when `v15 == 1`: trial index `v16 - (best - 1)`.
pub fn r635lf_4a3810_classic_rank(v16: i32, best: i32) -> i32 {
    v16 - (best - 1)
}

/// Gate of the standings re-rank block (`sub_52C380() != 0`).
pub fn r635lf_4a3810_rerank_gate(replay: bool) -> bool {
    replay
}

/// Success code of the saved-row scan is non-zero when every candidate row is
/// free; `sub_4510C0` returning 0 re-seeds the selector.
pub fn r635lf_4a3810_rows_clean(scanned: bool, failures: u32) -> bool {
    scanned && failures == 0
}

// ---------------------------------------------------------------------------
// 49E0B0 -- fading text row (audio-test result screen)
// ---------------------------------------------------------------------------

pub const R635LF_49E0B0_FADE_DIV: f32 = 0.14285715;
pub const R635LF_49E0B0_FADE_SCALE: f64 = 0.03333333333333333;
pub const R635LF_49E0B0_ALPHA_SPAN: f32 = 255.0;

/// `v60`: time fade for one character.
/// raw = time - acc * flt_597955; trunc to int; negative/zero -> 0.1 else i/30; cap 1.0.
pub fn r635lf_49e0b0_fade(time: i32, acc: f64) -> f64 {
    let raw = time as f64 - acc * R635LF_49E0B0_FADE_DIV as f64;
    let t = raw as i32;
    let v = if t >= 0 {
        t as f64 * R635LF_49E0B0_FADE_SCALE
    } else {
        0.1
    };
    v.min(1.0)
}

/// Character colour word: full fade gives 0xFF000000, otherwise `(fade*255)<<24`.
pub fn r635lf_49e0b0_alpha(fade: f64) -> u32 {
    if fade == 1.0 {
        0xFF00_0000
    } else {
        (((fade * R635LF_49E0B0_ALPHA_SPAN as f64) as i32) as u32) << 24
    }
}

/// Pen x for one character: `v77*2*(1/3) + base - v77*fade*(2/3)`.
pub fn r635lf_49e0b0_char_x(advance: f64, fade: f64, base: i32) -> i32 {
    let v = advance * 2.0 * (1.0 / 3.0) + base as f64 - advance * fade * (2.0 / 3.0);
    v as i32
}

/// Trail condition `(dword_8287C0 & 8) == 0 && (dword_8287C0 & 1) == 0 && 0.2 < fade < 1.0`.
pub fn r635lf_49e0b0_trail(flags: u32, fade: f64) -> bool {
    (flags & 8) == 0 && (flags & 1) == 0 && fade > 0.2 && fade < 1.0
}

/// Trail alpha `((int)(fade*20 + 6)) << 24`.
pub fn r635lf_49e0b0_trail_alpha(fade: f64) -> u32 {
    (((fade * 20.0 + 6.0) as i32) as u32) << 24
}

/// Trail scale `(1 - fade) * 4.0 + 1.0`.
pub fn r635lf_49e0b0_trail_scale(fade: f64) -> f64 {
    (1.0 - fade) * 4.0 + 1.0
}

/// Trail rectangle corner offsets: x step 33, y step 30, 15 iterations.
pub fn r635lf_49e0b0_trail_x(i: i32, fade: f64, x: i32) -> i32 {
    ((33 * i) as f64 * (1.0 - fade) + x as f64) as i32
}

pub fn r635lf_49e0b0_trail_y(i: i32, fade: f64, y: i32) -> i32 {
    ((30 * i) as f64 * (1.0 - fade) + y as f64) as i32
}

pub fn r635lf_49e0b0_trail_y_back(i: i32, fade: f64, y: i32) -> i32 {
    (y as f64 - (30 * i) as f64 * (1.0 - fade)) as i32
}

// ---------------------------------------------------------------------------
// 478780 -- standings row list renderer
// ---------------------------------------------------------------------------

pub const R635LF_478780_IDS: [i32; 19] = [
    594, 593, 595, 273, 597, 598, 599, 600, 602, 601, 604, 990, 603, 79, 80, 1846, 1844, 1845, 81,
];
pub const R635LF_478780_COLOR: u32 = -13305387i32 as u32;
pub const R635LF_478780_STEP: i32 = 20;
pub const R635LF_478780_ALT_OFFSET: i32 = 92;

pub fn r635lf_478780_row_id(i: usize) -> i32 {
    R635LF_478780_IDS[i]
}

pub fn r635lf_478780_color(selected: bool) -> u32 {
    if selected {
        u32::MAX
    } else {
        R635LF_478780_COLOR
    }
}

/// The second (classic) list is drawn at row + 19.
pub fn r635lf_478780_bonus_row(sel: i32) -> i32 {
    sel + 19
}

/// Row labelling y inside one iteration: +14 after the first text call.
pub fn r635lf_478780_row_y(base: i32) -> i32 {
    base + 14
}

/// `v23 = *(int*)(v22 + 10) >> 16` increments by 14 then the next row is 20 apart.
pub fn r635lf_478780_list_y(base: i32, i: i32) -> i32 {
    base + R635LF_478780_STEP * i
}

/// Header variant keyed by `dword_72B5B4`: 18432/19200 -> group 1, 20480/19712 -> group 2.
pub fn r635lf_478780_header_mode(key: u32) -> u8 {
    match key {
        18432 | 19200 => 1,
        20480 | 19712 => 2,
        _ => 0,
    }
}

pub fn r635lf_478780_header_x(classic: bool, d438: i32, hi10: i32) -> i32 {
    if classic {
        d438
    } else {
        hi10
    }
}

pub fn r635lf_478780_header_y(
    classic: bool,
    d440: i32,
    d43c: i32,
    d438: i32,
    hi10: i32,
    hi40: i32,
) -> i32 {
    if classic {
        d440 + d43c + d438 + hi10 - 10
    } else {
        hi10 + hi40 - 10
    }
}

/// Slot y of the classic bonus list: `dword_68C440 + v23` / second line `+92`.
pub fn r635lf_478780_bonus_y(offset: i32, y: i32, item: i32) -> i32 {
    offset
        + y
        + if item > 0 {
            R635LF_478780_ALT_OFFSET
        } else {
            0
        }
}

// ---------------------------------------------------------------------------
// 52E5E0 -- scrolling selection window
// ---------------------------------------------------------------------------

pub const R635LF_52E5E0_REPEAT: u32 = 16;
pub const R635LF_52E5E0_IDLE_COMMAND: i32 = 109;
pub const R635LF_52E5E0_ACTIVE_COMMAND: i32 = 100;

/// `clamp(v, 0, count - 1)` with a zero count yielding 0.
pub fn r635lf_52e5e0_clamp(v: i32, count: i32) -> i32 {
    if count <= 0 {
        0
    } else {
        v.clamp(0, count - 1)
    }
}

/// `*(a1+126)` (the visible top) = min(current, count).
pub fn r635lf_52e5e0_top(cur: i32, count: i32) -> i32 {
    cur.min(count).max(0)
}

/// Band clamp: current = max(lo, min(hi, current)) in two sequential comparisons.
pub fn r635lf_52e5e0_band(cur: i32, lo: i32, hi: i32) -> i32 {
    let mut c = cur;
    if lo > c {
        c = lo;
    }
    if hi < c {
        c = hi;
    }
    c
}

/// Repeat gate `dword_898B1C + 16 < dword_9E6D54`.
pub fn r635lf_52e5e0_repeat(last: u32, now: u32) -> bool {
    last.wrapping_add(R635LF_52E5E0_REPEAT) < now
}

/// Stepping up while inside the band (i >= 0, band_slack <= i): lo = hi-(top-1).

/// Stepping up while inside the band (i >= 0): hi = clamp(cur+1), lo = hi-(view-1).
pub fn r635lf_52e5e0_window_up(view: i32, count: i32, cur: i32) -> (i32, i32) {
    let hi = r635lf_52e5e0_clamp(cur + 1, count);
    (hi - (view - 1), hi)
}

/// Stepping down (i < 0): lo = top-1, hi = top-1+lo.
pub fn r635lf_52e5e0_window_down(view: i32, count: i32) -> (i32, i32) {
    let lo = r635lf_52e5e0_clamp(view - 1, count);
    (lo, view - 1 + lo)
}

/// Row colour: base | 0xFF000000, 0xFFFFFFFF when selected, 0xFF908080 when
/// inactive, then non-current rows get alpha 0x66.
pub fn r635lf_52e5e0_color(active: bool, base: u32, selected: bool, current: bool) -> u32 {
    let mut c = if active {
        base | 0xFF00_0000
    } else {
        0xFF90_8080
    };
    if selected {
        c = u32::MAX;
    }
    if !current {
        c = (c & 0x00FF_FFFF) | 0x6600_0000;
    }
    c
}

// ---------------------------------------------------------------------------
// 47DDF0 -- roulette stage machine
// ---------------------------------------------------------------------------

pub const R635LF_47DDF0_SPIN_LIMIT: [u32; 7] = [160, 132, 112, 80, 72, 60, 48];
pub const R635LF_47DDF0_HIT_LIMIT: [u32; 7] = [160, 132, 112, 80, 72, 60, 48];
pub const R635LF_47DDF0_SCORE: [u32; 7] = [30, 40, 50, 60, 70, 80, 200];
pub const R635LF_47DDF0_SPINS: [u32; 7] = [8, 8, 8, 8, 8, 8, 9999];
pub const R635LF_47DDF0_MISS_COLOR: u32 = 0xFFFF_0000;
pub const R635LF_47DDF0_DRAW_COLOR: u32 = 0xFFFF_EEEE;

/// `((v) & 1)` on the 32-tick phase: `(dword_68C854 >> 5) & 1`.
pub fn r635lf_47ddf0_phase(v: u32) -> bool {
    ((v >> 5) & 1) != 0
}

/// State 0 progress ticks: `(480 - v) / 160 + 1`.
pub fn r635lf_47ddf0_bar_steps(v: i32) -> i32 {
    (480 - v) / 160 + 1
}

/// Cursor hit test against the square at (cx, cy) with side `size`.
pub fn r635lf_47ddf0_hit(cx: i32, cy: i32, size: i32, px: i32, py: i32) -> bool {
    px > cx && px < cx + size && py > cy && py < cy + size
}

pub fn r635lf_47ddf0_cursor(col: u32, row: u32, size: i32, x0: i32, y0: i32) -> (i32, i32) {
    (x0 + size * col as i32, y0 + size * row as i32)
}

/// `v19 = min(now - last, 6)`, then `last = now`.
pub fn r635lf_47ddf0_tick_delta(now: i32, last: i32) -> i32 {
    (now - last).min(6)
}

/// State 1 -> 2 when `v > dword_5B3CB8[5*idx]`.
pub fn r635lf_47ddf0_spin_done(v: i32, idx: usize) -> bool {
    v > R635LF_47DDF0_SPIN_LIMIT[idx] as i32
}

/// State 2 stays in the hit window while `v <= dword_5B3CBC[5*idx]`.
pub fn r635lf_47ddf0_in_hit_window(v: i32, idx: usize) -> bool {
    v <= R635LF_47DDF0_HIT_LIMIT[idx] as i32
}

/// Re-roll the two cells until the pair differs from the previous one.
pub fn r635lf_47ddf0_roll_retry(pair: (u32, u32), prev: (u32, u32)) -> bool {
    pair == prev
}

/// Hit bookkeeping: score += dword_5B3CC0, hits += 1, done when hits >= spins.
pub fn r635lf_47ddf0_on_hit(score: u32, hits: u32, spins: u32, gain: u32) -> (u32, u32, bool) {
    let h = hits + 1;
    (score + gain, h, h >= spins)
}

/// Draw colour while waiting for the pick (-65536) versus the plain -1.
pub fn r635lf_47ddf0_marker(missed: bool) -> u32 {
    if missed {
        R635LF_47DDF0_MISS_COLOR
    } else {
        u32::MAX
    }
}

pub fn r635lf_47ddf0_high_water(score: u32, high: u32) -> u32 {
    score.max(high)
}

// ---------------------------------------------------------------------------
// 42A340 -- shift input / shift sound
// ---------------------------------------------------------------------------

pub fn r635lf_42a340_pitch(classic: bool, local: bool) -> u32 {
    if classic {
        if local {
            49152
        } else {
            0x3FFF
        }
    } else {
        0
    }
}

pub fn r635lf_42a340_rand_sound(rand_bit: u32) -> u32 {
    (rand_bit & 1) + 3
}

pub fn r635lf_42a340_rand_sound_hi(rand_bit: u32) -> u32 {
    (rand_bit & 1) + 5
}

pub fn r635lf_42a340_gear_sound(gear: u32) -> u32 {
    gear + 6
}

pub fn r635lf_42a340_handler_sound(base: u32, a2: u32) -> u32 {
    16 * a2 + base
}

/// Sound path condition of the gear change block.
pub fn r635lf_42a340_sound_path(
    same_gear: bool,
    new_gear: i32,
    since_change: i32,
    thresh_change: i32,
    since_gear: i32,
    thresh_gear: i32,
) -> bool {
    let outer = same_gear || new_gear <= 0 || (thresh_change != 0 && since_change >= thresh_change);
    if !outer {
        return true;
    }
    if same_gear || new_gear <= 1 {
        return false;
    }
    since_gear < thresh_gear
}

/// `v28`: local racer is the one being updated.
pub fn r635lf_42a340_active_racer(mode: u32, slot0: bool, slot1: bool) -> bool {
    (mode > 1 || slot0) && (mode <= 1 || slot1)
}

/// Update block gate: not classic or not (flag bit0 && mode == 3).
pub fn r635lf_42a340_update_gate(mode: u32, flag: u8, field: u32) -> bool {
    mode != 1 && !((flag & 1) != 0 && field == 3)
}

/// Classic-only random variant used when the timer window is closed.
pub fn r635lf_42a340_classic_variant(classic: bool, a2: u32) -> Option<u32> {
    if classic {
        Some(if a2 != 0 { 49152 } else { 0x3FFF })
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 544280 -- particle quad emitter
// ---------------------------------------------------------------------------

pub const R635LF_544280_RECORD: u32 = 160;
pub const R635LF_544280_ZFAR: f32 = 1.0;
pub const R635LF_544280_NEAR: f64 = 3.0;

pub fn r635lf_544280_color(byte: u8) -> u32 {
    (byte as u32) * 0x0101_0101
}

/// `rand * span * 2 - span + centre` for one respawned axis.
pub fn r635lf_544280_respawn(rand: f32, span: f32, centre: f32) -> f32 {
    rand * span * 2.0 - span + centre
}

/// Position blend when the previous slot was already live: 0.5*(prev + cur).
pub fn r635lf_544280_blend(prev: f32, cur: f32) -> f32 {
    (prev + cur) * 0.5
}

/// Clip code of one vertex: z -> 16, y low -> 8, y high -> 4, x low -> 1, x high -> 2.
pub fn r635lf_544280_clip(
    x: f32,
    y: f32,
    z: f32,
    xlo: f32,
    xhi: f32,
    ylo: f32,
    yhi: f32,
    zhi: f32,
) -> u8 {
    if z < 0.0 || z >= zhi {
        16
    } else if y < 0.0 || y < ylo {
        8
    } else if y > yhi {
        4
    } else if x < 0.0 || x < xlo {
        1
    } else if x > xhi {
        2
    } else {
        0
    }
}

/// Live test of one particle axis: `z > 0 && z <= max_z`.
pub fn r635lf_544280_live(z: f32, max_z: f32) -> bool {
    z > 0.0 && z <= max_z
}

/// Spawn when `z < 3.0` and the collision callback fires.
pub fn r635lf_544280_near(z: f32) -> bool {
    z < R635LF_544280_NEAR as f32
}

/// Cursor bump: `(old + 160*count + 31)` with the low five bits cleared.
pub fn r635lf_544280_advance(old: u32, count: u32) -> u32 {
    old.wrapping_add(160u32.wrapping_mul(count))
        .wrapping_add(31)
        & !0x1F
}

/// Buffer budget check `(cursor - base) + 160*count <= cap`.
pub fn r635lf_544280_fits(cursor: u32, base: u32, cap: u32, count: u32) -> bool {
    let used = cursor as i64 - base as i64 + 160i64 * count as i64;
    used <= cap as i64
}

/// Vertex link offsets written into each 160-byte record.
pub fn r635lf_544280_vertex_offsets() -> [u32; 3] {
    [64, 96, 128]
}

/// Third vertex extends second vertex x by `flt_5A9DF3`.
pub fn r635lf_544280_third_x(x: f32, span: f32) -> f32 {
    x + span
}

// ---------------------------------------------------------------------------
// 4123A0 -- mission state machine
// ---------------------------------------------------------------------------

pub const R635LF_4123A0_SPEED_EPS: f32 = 0.8;
pub const R635LF_4123A0_DIVE_SLOW: f64 = 3.0;
pub const R635LF_4123A0_STATE6_SPEED: f32 = 0.9;

/// State 2 HUD timer: multiply, keep low 16 bits of the multiplier, and derive
/// target = ((320 * ((product & 0xFFFF00) >> 8)) >> 16) + now + 640.
pub fn r635lf_4123a0_hud_timer(mul_a: u32, mul_b: u32, now: u32) -> (u32, u32, u32) {
    let prod = mul_a.wrapping_mul(mul_b);
    let units = (prod & 0x00FF_FF00) >> 8;
    let target = ((320u32.wrapping_mul(units)) >> 16)
        .wrapping_add(now)
        .wrapping_add(640);
    (prod, prod & 0xFFFF, target)
}

/// `sub_410BE0` result -> (state, saved state to store at +1676 or None).
pub fn r635lf_4123a0_phase_push(mode: u32) -> (u32, Option<u32>) {
    match mode {
        1 => (3, None),
        2 => (2, Some(3)),
        3 => (2, Some(1)),
        _ => (1, None),
    }
}

/// State 5 counter bump: min(cur + 1, 5) only if cur + 1 <= 5 else 5.
pub fn r635lf_4123a0_rise_counter(cur: u32) -> u32 {
    let n = cur + 1;
    if n <= 5 {
        n
    } else {
        5
    }
}

pub fn r635lf_4123a0_state5_gate(
    word420: u16,
    speed: f32,
    dive: f32,
    deadline: u32,
    now: u32,
) -> bool {
    word420 == 0 && speed > R635LF_4123A0_SPEED_EPS && (dive < 3.0 || now > deadline)
}

pub fn r635lf_4123a0_state6_speed(speed: f32) -> bool {
    speed > R635LF_4123A0_STATE6_SPEED
}

pub fn r635lf_4123a0_default_window(engine: f64) -> f64 {
    (engine + f64::from_bits(0xC050_C37C_ED91_6873)) * f64::from_bits(0x3FA7_6FB8_170F_D758)
}

pub fn r635lf_4123a0_pause_gate(flag: u8, mode: u32) -> bool {
    (flag & 1) != 0 && (mode == 3 || mode == 4)
}

// ---------------------------------------------------------------------------
// 42FA90 -- engine sound bank initialisation
// ---------------------------------------------------------------------------

pub const R635LF_42FA90_FIXUP1: u32 = 296;
pub const R635LF_42FA90_FIXUP2: u32 = 328;

/// The 22-byte shadow offset used for the second bank.
pub fn r635lf_42fa90_shadow(a2: u32) -> u32 {
    if a2 != 0 {
        22
    } else {
        0
    }
}

pub fn r635lf_42fa90_engine_path(base: &str, ltb: bool, prering: bool) -> String {
    let mut s = String::with_capacity(base.len() + 10);
    s.push_str(base);
    s.push_str(if prering { "engine" } else { "" });
    s.push_str(if ltb { "ltb" } else { "ctb" });
    s
}

/// Eight RVA words at +296 relocated by `base + 296 + 4*j`.
pub fn r635lf_42fa90_fixup1(base: u32, j: u32) -> u32 {
    base + R635LF_42FA90_FIXUP1 + 4 * j
}

pub fn r635lf_42fa90_fixup2(base: u32, j: u32) -> u32 {
    base + R635LF_42FA90_FIXUP2 + 4 * j
}

/// Slot byte initialized from `dword_5CF098[3*slot]`.
pub fn r635lf_42fa90_slot_byte(table: &[u32; 3], slot: usize) -> u8 {
    table[slot % 3] as u8
}

/// Scan of 16 slots mapped onto two flag bytes at +32/+33 (+29 + j/8 dwords).
/// Returns the last index j+1 whose flag byte's top bit is clear.
pub fn r635lf_42fa90_marker_count(flag0: u8, flag1: u8) -> u8 {
    let mut last = 0u8;
    for j in 0..16u32 {
        let byte = if j < 8 { flag0 } else { flag1 };
        if (byte & 0x80) == 0 {
            last = (j + 1) as u8;
        }
    }
    last
}

pub fn r635lf_42fa90_slot_update_allowed(mode: u32, slot: u32) -> bool {
    (mode != 1 && slot == 0) || slot == 1
}

// ---------------------------------------------------------------------------
// 498530 -- menu icon callback
// ---------------------------------------------------------------------------

pub const R635LF_498530_LABELS: [u32; 3] = [3, 5, 5];

pub fn r635lf_498530_classic(mode: u32, flag: u32) -> u32 {
    if mode == 2 || mode == 3 || (mode == 4 && flag != 0) {
        1
    } else {
        0
    }
}

pub fn r635lf_498530_result(action: u32, sub: u32, mode: u32) -> i32 {
    match action {
        1 => {
            if sub == 0 {
                150
            } else if sub <= 2 {
                120
            } else {
                0
            }
        }
        2 | 8 => 5,
        3 => {
            if mode == 1 {
                3
            } else {
                2
            }
        }
        4 => 30,
        _ => 0,
    }
}

pub fn r635lf_498530_color(accent: bool, branch: u8) -> u32 {
    match (branch, accent) {
        (5, true) => -16758122i32 as u32,
        (5, false) => -13305387i32 as u32,
        (6, true) => -16758122i32 as u32,
        (6, false) => -15041429i32 as u32,
        _ => 0,
    }
}

pub fn r635lf_498530_cond_offset(k: u32) -> u32 {
    if k == 0 {
        0
    } else {
        604 + 8 * (k - 1)
    }
}

pub fn r635lf_498530_pick_x(label: u32, x_hi: i32, second_hi: i32) -> i32 {
    if label == 5 {
        x_hi + second_hi / 2
    } else {
        x_hi + 5
    }
}

pub fn r635lf_498530_pick_y(first_low: i32, second_hi: i32) -> i32 {
    first_low + second_hi / 2 - 5
}

// ---------------------------------------------------------------------------
// 4D6FE0 -- stat bar plot
// ---------------------------------------------------------------------------

/// Vertical step of the main values: `flt_7CB088 * flt_599ACF`.
pub fn r635lf_4d6fe0_step(step: f32, scale: f32) -> f32 {
    step * scale
}

/// Main value y of row i: `y0 + i*step`.
pub fn r635lf_4d6fe0_row_y(y0: f32, i: u32, step: f32, scale: f32) -> f32 {
    y0 + i as f32 * r635lf_4d6fe0_step(step, scale)
}

/// x0 of the bars = `x0 + flt_7CB07C` (72.0).
pub fn r635lf_4d6fe0_x0(x0: f32, offset: f32) -> f32 {
    x0 + offset
}

/// Bar spans of one sample: main 216.0, second 31.5, x span 60.75.
pub fn r635lf_4d6fe0_spans(a: f32, b: f32, c: f32) -> [f32; 3] {
    [a, b, c]
}

/// Quad half-width `flt_7CB08C * flt_599AD3` (4.5 * 2.0 = 9.0).
pub fn r635lf_4d6fe0_quad_dx(width: f32, factor: f32) -> f32 {
    width * factor
}

/// Sample slot index: `80*a1 + 5*count`, then count++.
pub fn r635lf_4d6fe0_sample_slot(a1: u32, count: u32) -> usize {
    80 * a1 as usize + 5 * count as usize
}

/// Classic x shift: `dword_853A9C * flt_599ACB` (2160 * 0.5 = 1080).
pub fn r635lf_4d6fe0_classic_shift(delta: i32, factor: f32) -> f64 {
    delta as f64 * factor as f64
}

pub fn r635lf_4d6fe0_len(dx: f32, dy: f32) -> f32 {
    (dx * dx + dy * dy).sqrt()
}

/// Row budget from `dword_8108B8` / `dword_810630`.
pub fn r635lf_4d6fe0_rows(rows: u32, cursor: u32) -> u32 {
    rows.min(8).min(cursor)
}

// ---------------------------------------------------------------------------
// 4FE130 -- gear selection
// ---------------------------------------------------------------------------

pub fn r635lf_4fe130_bands(rpm: i32) -> (i32, i32) {
    let v22 = rpm - rpm / 6;
    let adj = (rpm >> 31) * 8;
    let v23 = rpm - ((rpm - adj) / 8);
    (v22, v23)
}

/// Up candidate, first down candidate, second down candidate.
pub fn r635lf_4fe130_candidates(gear: u32, count: i32, threshold_hit: bool) -> (i32, i32, i32) {
    let g = gear as i32;
    let up = if g >= count - 1 - threshold_hit as i32 {
        g
    } else {
        g + 1
    };
    let down1 = if gear <= 2 { g } else { g - 1 };
    let down2 = if gear <= 3 { g } else { g - 2 };
    (up, down1, down2)
}

/// Wheel target `(int)(scale * table[index])`.
pub fn r635lf_4fe130_wheel(scale: f32, table: f32) -> i32 {
    (scale * table) as i32
}

pub fn r635lf_4fe130_speed_gate(speed: f32) -> bool {
    speed <= 0.9
}

/// `half(rpm) = (rpm - (rpm >> 31)) >> 1` (the decompiler's sign adjust).
pub fn r635lf_4fe130_half(rpm: i32) -> i32 {
    (rpm - (rpm >> 31)) >> 1
}

/// First downshift branch (rpm half > wheel, or wheel < 5/6 rpm on high gear).
pub fn r635lf_4fe130_down1(rpm: i32, wheel: i32, down1: i32, v22: i32, abs_speed: f32) -> bool {
    (r635lf_4fe130_half(rpm) > wheel && down1 == 2) || (wheel < v22 && down1 > 2 && abs_speed < 0.1)
}

/// The second downshift candidate branch uses 0.05 twice.
pub fn r635lf_4fe130_down2_gate(
    rpm: i32,
    wheel: i32,
    down2: i32,
    v22: i32,
    abs_speed: f32,
) -> bool {
    let half = r635lf_4fe130_half(rpm);
    ((half <= wheel || down2 != 2 || abs_speed >= 0.05)
        && (wheel >= v22 || down2 <= 2 || abs_speed >= 0.05))
        || (wheel > half && down2 == 2 && abs_speed < 0.05)
        || (wheel < v22 && down2 > 2 && abs_speed < 0.05)
}

pub fn r635lf_4fe130_pitch(classic: bool, local: bool) -> u32 {
    if classic {
        if local {
            49152
        } else {
            0x3FFF
        }
    } else {
        0
    }
}

pub fn r635lf_4fe130_notify(mode: u32, same_slot: bool) -> bool {
    mode < 2 || same_slot
}

// ---------------------------------------------------------------------------
// 503820 -- car spec text dump
// ---------------------------------------------------------------------------

/// C `%f` default precision: six fraction digits.
pub fn r635lf_503820_scalar(kind: u32, bits: u32, scale: f32) -> String {
    match kind {
        0 | 3 => format!("{}", bits as i32),
        1 => format!("{}", bits as u8),
        2 => format!("{}", bits as i16),
        4 => format!("{:.6}", f32::from_bits(bits)),
        5 => format!("{:.6}", (bits as i32) as f64 * scale as f64),
        _ => String::new(),
    }
}

pub fn r635lf_503820_header(name: &str, flag: u32) -> String {
    format!("{name}({flag})\r\n")
}

pub fn r635lf_503820_entry_len(text: &str) -> u32 {
    text.len() as u32 + 1
}

pub fn r635lf_503820_add_total(total: u32, entry_len: u32) -> u32 {
    total + entry_len - 1
}

pub fn r635lf_503820_tail_len(total: u32) -> u32 {
    total + 1
}

/// Separator inserted between two values of one field is "," for every kind.
pub fn r635lf_503820_separator(remaining: u32) -> &'static str {
    if remaining != 0 {
        ","
    } else {
        ""
    }
}

/// 1/65536 in Q16 scaling for kind 5 (flt_59BEBC = 0x37800000).
pub fn r635lf_503820_scale() -> f32 {
    f32::from_bits(0x3780_0000)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        r635lf_obs(label)
    }

    #[test]
    fn r635lf_tables_well_formed() {
        assert_eq!(R635LF_DUMPS.len(), 7);
        assert_eq!(R635LF_FUNCS.len(), 13);
        let total: usize = R635LF_FUNCS.iter().map(|f| f.size as usize).sum();
        assert_eq!(total, 20900);
        let mut names: Vec<&str> = R635LF_FUNCS.iter().map(|f| f.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 13);
        let mut tests: Vec<&str> = R635LF_FUNCS.iter().map(|f| f.test).collect();
        tests.sort_unstable();
        tests.dedup();
        assert_eq!(tests.len(), 13);
        assert_eq!(R635LF_OBS.len(), 255);
        for f in R635LF_FUNCS {
            assert_eq!(f.sha256.len(), 64);
            assert!(f.fnv64 != 0);
            assert!(f.size >= 1547 && f.size <= 1650);
            let prefix = f.name.trim_start_matches("sub_");
            let own = R635LF_OBS
                .iter()
                .filter(|o| o.label.starts_with(prefix))
                .count();
            assert!(own >= 3, "{prefix} observations {own}");
            assert!(R635LF_OBS
                .iter()
                .any(|o| o.label == format!("{prefix}.dword_7C4BEC") || own > 0));
        }
        for o in R635LF_OBS {
            assert_eq!(o.vals.len(), 7);
        }
        let mut labels: Vec<&str> = R635LF_OBS.iter().map(|o| o.label).collect();
        labels.sort_unstable();
        labels.dedup();
        assert_eq!(labels.len(), R635LF_OBS.len());
    }

    #[test]
    fn r635lf_4a3810_standings() {
        assert_eq!(obs("4A3810.dword_7C4D44"), [8; 7]);
        assert_eq!(obs("4A3810.dword_7C3C04"), [6308; 7]);
        assert_eq!(obs("4A3810.dword_7C4B80"), [1; 7]);
        assert_eq!(obs("4A3810.dword_7C4CE0"), [1; 7]);
        assert_eq!(obs("4A3810.dword_5B06B0"), [11; 7]);
        assert_eq!(obs("4A3810.byte_7C4BF8"), [0; 7]);
        assert_eq!(obs("4A3810.dword_741404"), [0; 7]);
        assert_eq!(
            R635LF_4A3810_STATE_BYTES as u32,
            obs("4A3810.dword_7C3C04")[0]
        );
        assert_eq!(R635LF_4A3810_STATE_BYTES as u32, 6308);
        assert_eq!(R635LF_4A3810_ROW_STRIDE, 693);
        assert_eq!(r635lf_4a3810_rank_adjust(8, 10), 9);
        assert_eq!(r635lf_4a3810_rank_adjust(8, 8), 8);
        assert_eq!(r635lf_4a3810_rank_adjust(8, 3), 3);
        assert_eq!(r635lf_4a3810_clock(8), 480);
        assert_eq!(r635lf_4a3810_split(100, 40, 60), (2, true));
        assert_eq!(r635lf_4a3810_split(100, 60, 70), (1, false));
        assert_eq!(r635lf_4a3810_split(100, 30, 50), (0, true));
        assert_eq!(r635lf_4a3810_bucket(0), 0);
        assert_eq!(r635lf_4a3810_bucket(1), 1);
        assert_eq!(r635lf_4a3810_bucket(2), 2);
        assert_eq!(r635lf_4a3810_bucket(9), 3);
        assert_eq!(r635lf_4a3810_window_index(1, 2, 3), 512 + 128 + 12);
        assert_eq!(r635lf_4a3810_window_index(0, 0, 0), 0);
        assert_eq!(r635lf_4a3810_classic_rank(5, 3), 3);
        assert!(r635lf_4a3810_rerank_gate(true));
        assert!(!r635lf_4a3810_rerank_gate(false));
        assert!(r635lf_4a3810_rows_clean(true, 0));
        assert!(!r635lf_4a3810_rows_clean(true, 1));
    }

    #[test]
    fn r635lf_49e0b0_rows() {
        assert_eq!(obs("49E0B0.flt_597955")[0], 0x3E12_4925);
        assert_eq!(obs("49E0B0.flt_597965")[0], 0x437F_0000);
        assert_eq!(obs("49E0B0.flt_597969")[0], 0x4000_0000);
        assert_eq!(obs("49E0B0.flt_59796D")[0], 0x3EAA_AAAB);
        assert_eq!(obs("49E0B0.flt_597985")[0], 0x41A0_0000);
        assert_eq!(obs("49E0B0.flt_597989")[0], 0x40C0_0000);
        assert_eq!(obs("49E0B0.dbl_59795D")[0], 0x1111_1111);
        assert_eq!(obs("49E0B0.dbl_597975")[0], 0x5555_5555);
        assert_eq!(obs("49E0B0.dbl_59797D")[0], 0x9999_999A);
        assert_eq!(obs("49E0B0.dbl_59798D")[0], 0);
        assert_eq!(obs("49E0B0.dword_729284"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("49E0B0.dword_72B5BC"), [0, 0, 0, 0, 0, 1, 0]);
        assert_eq!(obs("49E0B0.dword_8287C0"), [8; 7]);
        assert_eq!(obs("49E0B0.dword_5C3998"), [0; 7]);
        assert!((R635LF_49E0B0_FADE_DIV - f32::from_bits(0x3E12_4925)).abs() < f32::EPSILON);
        assert_eq!(
            f64::from_bits(0x3FA1_1111_1111_1111),
            R635LF_49E0B0_FADE_SCALE
        );
        assert_eq!(R635LF_49E0B0_ALPHA_SPAN, 255.0);
        assert_eq!(r635lf_49e0b0_fade(30, 0.0), 1.0);
        assert!((r635lf_49e0b0_fade(15, 0.0) - 0.5).abs() < 1e-9);
        assert_eq!(r635lf_49e0b0_fade(0, 0.0), 0.0);
        assert_eq!(r635lf_49e0b0_fade(-1, 0.0), 0.1);
        assert_eq!(r635lf_49e0b0_alpha(1.0), 0xFF00_0000);
        assert_eq!(r635lf_49e0b0_alpha(0.5), 0x7F00_0000);
        assert_eq!(r635lf_49e0b0_char_x(30.0, 0.5, 100), 110);
        assert_eq!(r635lf_49e0b0_char_x(30.0, 1.0, 100), 100);
        assert!(r635lf_49e0b0_trail(0, 0.5));
        assert!(!r635lf_49e0b0_trail(8, 0.5));
        assert!(!r635lf_49e0b0_trail(1, 0.5));
        assert!(!r635lf_49e0b0_trail(0, 0.2));
        assert!(!r635lf_49e0b0_trail(0, 1.0));
        assert_eq!(r635lf_49e0b0_trail_alpha(0.5), 0x1000_0000);
        assert_eq!(r635lf_49e0b0_trail_scale(0.5), 3.0);
        assert_eq!(r635lf_49e0b0_trail_x(1, 0.5, 100), 116);
        assert_eq!(r635lf_49e0b0_trail_y(1, 0.5, 100), 115);
        assert_eq!(r635lf_49e0b0_trail_y_back(1, 0.5, 100), 85);
    }

    #[test]
    fn r635lf_478780_rows() {
        assert_eq!(obs("478780.dword_5B37E8"), [20; 7]);
        assert_eq!(obs("478780.dword_68C340"), [0; 7]);
        assert_eq!(obs("478780.dword_68C304"), [0; 7]);
        assert_eq!(obs("478780.dword_68C448"), [0; 7]);
        assert_eq!(obs("478780.dword_72B5B4"), [13; 7]);
        assert_eq!(obs("478780.dword_7C4BEC"), [0; 7]);
        assert_eq!(obs("478780.dword_68C438"), [0; 7]);
        assert_eq!(obs("478780.dword_68C440"), [0; 7]);
        assert_eq!(obs("478780.dword_729284"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("478780.dword_821B30")[0], 365);
        assert_eq!(R635LF_478780_IDS.len(), 19);
        assert_eq!(r635lf_478780_row_id(0), 594);
        assert_eq!(r635lf_478780_row_id(11), 990);
        assert_eq!(r635lf_478780_row_id(18), 81);
        assert_eq!(r635lf_478780_color(true), u32::MAX);
        assert_eq!(r635lf_478780_color(false), -13305387i32 as u32);
        assert_eq!(r635lf_478780_bonus_row(4), 23);
        assert_eq!(r635lf_478780_row_y(100), 114);
        assert_eq!(r635lf_478780_list_y(100, 3), 160);
        assert_eq!(r635lf_478780_header_mode(18432), 1);
        assert_eq!(r635lf_478780_header_mode(19200), 1);
        assert_eq!(r635lf_478780_header_mode(20480), 2);
        assert_eq!(r635lf_478780_header_mode(19712), 2);
        assert_eq!(r635lf_478780_header_mode(13), 0);
        assert_eq!(r635lf_478780_header_y(false, 0, 0, 0, 100, 40), 130);
        assert_eq!(r635lf_478780_header_y(true, 5, 6, 7, 100, 40), 108);
        assert_eq!(r635lf_478780_header_x(true, 7, 100), 7);
        assert_eq!(r635lf_478780_header_x(false, 7, 100), 100);
        assert_eq!(r635lf_478780_bonus_y(68, 100, 0), 168);
        assert_eq!(r635lf_478780_bonus_y(68, 100, 1), 260);
        assert_eq!(R635LF_478780_ALT_OFFSET, 92);
    }

    #[test]
    fn r635lf_52e5e0_scroll() {
        assert_eq!(obs("52E5E0.dword_825D84"), [0; 7]);
        assert_eq!(obs("52E5E0.dword_661980"), [0; 7]);
        assert_eq!(obs("52E5E0.dword_898B1C"), [0; 7]);
        assert_eq!(obs("52E5E0.dword_898B20"), [0; 7]);
        assert_eq!(obs("52E5E0.dword_9E6D54")[0], 4066);
        assert_eq!(R635LF_52E5E0_REPEAT, 16);
        assert_eq!(R635LF_52E5E0_IDLE_COMMAND, 109);
        assert_eq!(R635LF_52E5E0_ACTIVE_COMMAND, 100);
        assert_eq!(r635lf_52e5e0_clamp(-3, 10), 0);
        assert_eq!(r635lf_52e5e0_clamp(5, 10), 5);
        assert_eq!(r635lf_52e5e0_clamp(20, 10), 9);
        assert_eq!(r635lf_52e5e0_clamp(5, 0), 0);
        assert_eq!(r635lf_52e5e0_top(15, 10), 10);
        assert_eq!(r635lf_52e5e0_top(5, 10), 5);
        assert_eq!(r635lf_52e5e0_band(5, 8, 12), 8);
        assert_eq!(r635lf_52e5e0_band(20, 8, 12), 12);
        assert_eq!(r635lf_52e5e0_band(10, 8, 12), 10);
        assert!(!r635lf_52e5e0_repeat(100, 116));
        assert!(r635lf_52e5e0_repeat(100, 117));
        assert_eq!(r635lf_52e5e0_window_up(5, 10, 5), (2, 6));
        assert_eq!(r635lf_52e5e0_window_down(5, 10), (4, 8));
        assert_eq!(
            r635lf_52e5e0_color(true, 0x1122_3344, false, true),
            0xFF22_3344
        );
        assert_eq!(r635lf_52e5e0_color(true, 0x1122_3344, true, true), u32::MAX);
        assert_eq!(
            r635lf_52e5e0_color(false, 0x1122_3344, false, true),
            0xFF90_8080
        );
        assert_eq!(
            r635lf_52e5e0_color(true, 0x1122_3344, false, false),
            0x6622_3344
        );
        assert_eq!(r635lf_52e5e0_color(false, 0, false, false), 0x6690_8080);
    }

    #[test]
    fn r635lf_47ddf0_machine() {
        assert_eq!(obs("47DDF0.dword_5B3CB8")[0], 160);
        assert_eq!(obs("47DDF0.dword_5B3CC0")[0], 30);
        assert_eq!(obs("47DDF0.dword_5B3CC4")[0], 8);
        assert_eq!(obs("47DDF0.dword_68C82C"), [0; 7]);
        assert_eq!(obs("47DDF0.dword_68C83C"), [0; 7]);
        assert_eq!(obs("47DDF0.dword_821B30")[0], 365);
        assert_eq!(obs("47DDF0.dword_821B34")[0], 460);
        for i in 0..7 {
            assert_eq!(
                obs(&format!("47DDF0.B8_{i}"))[0],
                R635LF_47DDF0_SPIN_LIMIT[i]
            );
            assert_eq!(
                obs(&format!("47DDF0.BC_{i}"))[0],
                R635LF_47DDF0_HIT_LIMIT[i]
            );
            assert_eq!(obs(&format!("47DDF0.C0_{i}"))[0], R635LF_47DDF0_SCORE[i]);
            assert_eq!(obs(&format!("47DDF0.C4_{i}"))[0], R635LF_47DDF0_SPINS[i]);
        }
        assert!(r635lf_47ddf0_phase(32));
        assert!(!r635lf_47ddf0_phase(31));
        assert_eq!(r635lf_47ddf0_bar_steps(480), 1);
        assert_eq!(r635lf_47ddf0_bar_steps(320), 2);
        assert_eq!(r635lf_47ddf0_bar_steps(0), 4);
        assert!(r635lf_47ddf0_hit(0, 0, 10, 5, 5));
        assert!(!r635lf_47ddf0_hit(0, 0, 10, 10, 5));
        assert!(!r635lf_47ddf0_hit(0, 0, 10, 0, 5));
        assert_eq!(r635lf_47ddf0_cursor(2, 1, 30, 100, 200), (160, 230));
        assert_eq!(r635lf_47ddf0_tick_delta(100, 90), 6);
        assert_eq!(r635lf_47ddf0_tick_delta(100, 99), 1);
        assert!(!r635lf_47ddf0_spin_done(160, 0));
        assert!(r635lf_47ddf0_spin_done(161, 0));
        assert!(r635lf_47ddf0_in_hit_window(160, 0));
        assert!(!r635lf_47ddf0_in_hit_window(161, 0));
        assert!(r635lf_47ddf0_roll_retry((1, 2), (1, 2)));
        assert!(!r635lf_47ddf0_roll_retry((1, 2), (1, 3)));
        assert_eq!(r635lf_47ddf0_on_hit(0, 0, 8, 30), (30, 1, false));
        assert_eq!(r635lf_47ddf0_on_hit(30, 7, 8, 30), (60, 8, true));
        assert_eq!(r635lf_47ddf0_marker(true), 0xFFFF_0000);
        assert_eq!(r635lf_47ddf0_marker(false), u32::MAX);
        assert_eq!(r635lf_47ddf0_high_water(10, 20), 20);
        assert_eq!(r635lf_47ddf0_high_water(30, 20), 30);
    }

    #[test]
    fn r635lf_42a340_shift() {
        assert_eq!(obs("42A340.byte_5CEFF8"), [0; 7]);
        assert_eq!(obs("42A340.dword_7C4CEC"), [2; 7]);
        assert_eq!(obs("42A340.dword_7C4D54"), [7; 7]);
        assert_eq!(obs("42A340.dword_7C4D30"), [0; 7]);
        assert_eq!(obs("42A340.dword_5CF0EC")[0], 4);
        assert_eq!(obs("42A340.dword_5CF020")[0], 512);
        assert_eq!(obs("42A340.dword_5CF088")[0], 5964);
        assert_eq!(r635lf_42a340_pitch(true, true), 49152);
        assert_eq!(r635lf_42a340_pitch(true, false), 0x3FFF);
        assert_eq!(r635lf_42a340_pitch(false, true), 0);
        assert_eq!(r635lf_42a340_rand_sound(0), 3);
        assert_eq!(r635lf_42a340_rand_sound(1), 4);
        assert_eq!(r635lf_42a340_rand_sound_hi(0), 5);
        assert_eq!(r635lf_42a340_rand_sound_hi(1), 6);
        assert_eq!(r635lf_42a340_gear_sound(3), 9);
        assert_eq!(r635lf_42a340_handler_sound(3, 2), 35);
        assert_eq!(r635lf_42a340_handler_sound(7, 0), 7);
        assert!(!r635lf_42a340_sound_path(true, 3, 100, 50, 0, 10));
        assert!(r635lf_42a340_sound_path(false, 3, 10, 50, 100, 10));
        assert!(!r635lf_42a340_sound_path(false, 0, 100, 50, 100, 10));
        assert!(!r635lf_42a340_sound_path(false, 3, 60, 50, 20, 10));
        assert!(r635lf_42a340_sound_path(false, 3, 60, 50, 5, 10));
        assert!(r635lf_42a340_active_racer(0, true, false));
        assert!(!r635lf_42a340_active_racer(0, false, false));
        assert!(r635lf_42a340_active_racer(2, true, true));
        assert!(!r635lf_42a340_active_racer(2, true, false));
        assert!(r635lf_42a340_update_gate(0, 0, 0));
        assert!(!r635lf_42a340_update_gate(1, 0, 0));
        assert!(!r635lf_42a340_update_gate(0, 1, 3));
        assert!(r635lf_42a340_update_gate(0, 1, 4));
        assert_eq!(r635lf_42a340_classic_variant(true, 0), Some(0x3FFF));
        assert_eq!(r635lf_42a340_classic_variant(true, 1), Some(49152));
        assert_eq!(r635lf_42a340_classic_variant(false, 1), None);
    }

    #[test]
    fn r635lf_544280_particles() {
        assert_eq!(R635LF_544280_RECORD, 160);
        assert_eq!(obs("544280.dword_680F78"), [0; 7]);
        assert_eq!(obs("544280.dword_680F94"), [0x3F80_0000; 7]);
        assert_eq!(obs("544280.dword_828FD4"), [8388508; 7]);
        assert_eq!(obs("544280.qword_829058"), [0; 7]);
        assert_eq!(obs("544280.flt_5A9DF3"), [0x4000_0000; 7]);
        assert_eq!(obs("544280.dbl_5A9DEB")[0], 0);
        assert_eq!(obs("544280.dbl_5A9DFB")[0], 0);
        assert_eq!(obs("544280.dbl_5A9E03")[0], 0);
        assert_eq!(r635lf_544280_color(0), 0);
        assert_eq!(r635lf_544280_color(0x12), 0x1212_1212);
        assert_eq!(r635lf_544280_color(0xFF), 0xFFFF_FFFF);
        assert_eq!(r635lf_544280_respawn(0.5, 10.0, 100.0), 100.0);
        assert_eq!(r635lf_544280_respawn(0.25, 10.0, 100.0), 95.0);
        assert_eq!(r635lf_544280_respawn(0.75, 10.0, 100.0), 105.0);
        assert_eq!(r635lf_544280_blend(1.0, 3.0), 2.0);
        assert_eq!(r635lf_544280_third_x(10.0, 2.0), 12.0);
        let xlo = f32::from_bits(obs("544280.dword_680F78")[0]);
        let xhi = f32::from_bits(obs("544280.dword_680F7C")[0]);
        let ylo = f32::from_bits(obs("544280.dword_680F80")[0]);
        let yhi = f32::from_bits(obs("544280.dword_680F84")[0]);
        let zhi = f32::from_bits(obs("544280.dword_680F94")[0]);
        let xm = (xlo + xhi) * 0.5;
        let ym = (ylo + yhi) * 0.5;
        assert_eq!(r635lf_544280_clip(xm, ym, 0.5, xlo, xhi, ylo, yhi, zhi), 0);
        assert_eq!(
            r635lf_544280_clip(xm, ym, -1.0, xlo, xhi, ylo, yhi, zhi),
            16
        );
        assert_eq!(r635lf_544280_clip(xm, ym, 1.0, xlo, xhi, ylo, yhi, zhi), 16);
        assert_eq!(
            r635lf_544280_clip(xm, ylo - 1.0, 0.5, xlo, xhi, ylo, yhi, zhi),
            8
        );
        assert_eq!(
            r635lf_544280_clip(xm, yhi + 1.0, 0.5, xlo, xhi, ylo, yhi, zhi),
            4
        );
        assert_eq!(
            r635lf_544280_clip(xlo - 1.0, ym, 0.5, xlo, xhi, ylo, yhi, zhi),
            1
        );
        assert_eq!(
            r635lf_544280_clip(xhi + 1.0, ym, 0.5, xlo, xhi, ylo, yhi, zhi),
            2
        );
        assert!(r635lf_544280_live(0.5, 1.0));
        assert!(r635lf_544280_live(1.0, 1.0));
        assert!(!r635lf_544280_live(0.0, 1.0));
        assert!(!r635lf_544280_live(2.0, 1.0));
        assert!(r635lf_544280_near(2.9));
        assert!(!r635lf_544280_near(3.0));
        assert_eq!(r635lf_544280_advance(0, 1), 160);
        assert_eq!(r635lf_544280_advance(0, 0), 0);
        assert_eq!(r635lf_544280_advance(0, 2), 320);
        let cur = obs("544280.dword_828FD8")[0];
        let base = obs("544280.dword_828FD0")[0];
        let cap = obs("544280.dword_828FD4")[0];
        assert!(r635lf_544280_fits(cur, base, cap, 1));
        assert!(!r635lf_544280_fits(cur, base, cap, 100_000));
        assert_eq!(r635lf_544280_vertex_offsets(), [64, 96, 128]);
    }

    #[test]
    fn r635lf_4123a0_states() {
        assert_eq!(obs("4123A0.dword_5CC590"), [0; 7]);
        assert_eq!(obs("4123A0.dword_5B2C44")[0], 46487);
        assert_eq!(obs("4123A0.dword_5B2C48")[0], 81753235);
        assert_eq!(obs("4123A0.dword_853B5C")[0], 559);
        assert_eq!(
            f64::from_bits(0xC050_C37C_ED91_6873).to_bits() as u32,
            obs("4123A0.dbl_591898")[0]
        );
        assert_eq!(
            f64::from_bits(0x3FA7_6FB8_170F_D758).to_bits() as u32,
            obs("4123A0.dbl_5918A0")[0]
        );
        assert_eq!(
            f64::from_bits(0x4034_1DC9_1D14_E3BD).to_bits() as u32,
            obs("4123A0.dbl_5918A8")[0]
        );
        assert_eq!(
            f64::from_bits(0x3FE9_9999_9999_999A).to_bits() as u32,
            obs("4123A0.dbl_5918B0")[0]
        );
        assert_eq!(
            f64::from_bits(0x4008_0000_0000_0000).to_bits() as u32,
            obs("4123A0.dbl_5918B8")[0]
        );
        let a = obs("4123A0.dword_5B2C48")[0];
        let b = obs("4123A0.dword_5B2C44")[0];
        let now = obs("4123A0.dword_853B5C")[0];
        let prod = a.wrapping_mul(b);
        let (p, rem, target) = r635lf_4123a0_hud_timer(a, b, now);
        assert_eq!(p, prod);
        assert_eq!(rem, prod & 0xFFFF);
        let units = (prod & 0x00FF_FF00) >> 8;
        assert_eq!(target, ((320 * units) >> 16) + now + 640);
        assert_eq!(r635lf_4123a0_phase_push(1), (3, None));
        assert_eq!(r635lf_4123a0_phase_push(2), (2, Some(3)));
        assert_eq!(r635lf_4123a0_phase_push(3), (2, Some(1)));
        assert_eq!(r635lf_4123a0_phase_push(9), (1, None));
        assert_eq!(r635lf_4123a0_rise_counter(0), 1);
        assert_eq!(r635lf_4123a0_rise_counter(4), 5);
        assert_eq!(r635lf_4123a0_rise_counter(5), 5);
        assert_eq!(r635lf_4123a0_rise_counter(10), 5);
        assert!(r635lf_4123a0_state5_gate(0, 1.0, 1.0, 100, 200));
        assert!(!r635lf_4123a0_state5_gate(1, 1.0, 1.0, 100, 200));
        assert!(!r635lf_4123a0_state5_gate(0, 0.5, 1.0, 100, 200));
        assert!(!r635lf_4123a0_state5_gate(0, 1.0, 5.0, 300, 200));
        assert!(r635lf_4123a0_state5_gate(0, 1.0, 5.0, 100, 200));
        assert!(r635lf_4123a0_state6_speed(0.95));
        assert!(!r635lf_4123a0_state6_speed(0.9));
        let want =
            (100.0 + f64::from_bits(0xC050_C37C_ED91_6873)) * f64::from_bits(0x3FA7_6FB8_170F_D758);
        assert_eq!(r635lf_4123a0_default_window(100.0), want);
        assert!(r635lf_4123a0_pause_gate(1, 3));
        assert!(r635lf_4123a0_pause_gate(1, 4));
        assert!(!r635lf_4123a0_pause_gate(1, 2));
        assert!(!r635lf_4123a0_pause_gate(0, 3));
    }

    #[test]
    fn r635lf_42fa90_banks() {
        assert_eq!(obs("42FA90.dword_5AEBF4"), [1; 7]);
        assert_eq!(obs("42FA90.dword_7C4BEC"), [0; 7]);
        assert_ne!(obs("42FA90.dword_5CF390")[0], 0);
        assert_ne!(obs("42FA90.dword_5CF398")[0], 0);
        assert_eq!(obs("42FA90.dword_5CF390")[5], 0);
        assert_eq!(r635lf_42fa90_shadow(0), 0);
        assert_eq!(r635lf_42fa90_shadow(1), 22);
        assert_eq!(r635lf_42fa90_engine_path("x/", true, false), "x/ltb");
        assert_eq!(r635lf_42fa90_engine_path("x/", false, false), "x/ctb");
        assert_eq!(r635lf_42fa90_engine_path("x/", true, true), "x/engineltb");
        assert_eq!(r635lf_42fa90_engine_path("x/", false, true), "x/enginectb");
        assert_eq!(R635LF_42FA90_FIXUP1, 296);
        assert_eq!(R635LF_42FA90_FIXUP2, 328);
        assert_eq!(r635lf_42fa90_fixup1(1000, 0), 1296);
        assert_eq!(r635lf_42fa90_fixup1(1000, 7), 1324);
        assert_eq!(r635lf_42fa90_fixup2(1000, 0), 1328);
        assert_eq!(r635lf_42fa90_slot_byte(&[0x1234_5678, 0, 0], 0), 0x78);
        assert_eq!(r635lf_42fa90_marker_count(0, 0), 16);
        assert_eq!(r635lf_42fa90_marker_count(0x80, 0x80), 0);
        assert_eq!(r635lf_42fa90_marker_count(0, 0x80), 8);
        assert_eq!(r635lf_42fa90_marker_count(0x80, 0), 16);
        assert!(r635lf_42fa90_slot_update_allowed(0, 0));
        assert!(!r635lf_42fa90_slot_update_allowed(1, 0));
        assert!(r635lf_42fa90_slot_update_allowed(1, 1));
        assert!(r635lf_42fa90_slot_update_allowed(0, 1));
    }

    #[test]
    fn r635lf_498530_icon() {
        assert_eq!(obs("498530.unk_5B82FC"), [3; 7]);
        assert_eq!(obs("498530.unk_5B8300"), [5; 7]);
        assert_eq!(obs("498530.unk_5B8304"), [5; 7]);
        assert_eq!(obs("498530.dword_7C3DC0"), [4; 7]);
        assert_eq!(obs("498530.dword_7C3C10"), [0; 7]);
        assert_eq!(obs("498530.byte_7C4B30"), [82; 7]);
        assert_eq!(obs("498530.byte_7C4B84"), [0; 7]);
        assert_eq!(R635LF_498530_LABELS[0], obs("498530.unk_5B82FC")[0]);
        assert_eq!(R635LF_498530_LABELS[1], obs("498530.unk_5B8300")[0]);
        assert_eq!(R635LF_498530_LABELS[2], obs("498530.unk_5B8304")[0]);
        assert_eq!(r635lf_498530_classic(4, 0), 0);
        assert_eq!(r635lf_498530_classic(4, 1), 1);
        assert_eq!(r635lf_498530_classic(2, 0), 1);
        assert_eq!(r635lf_498530_classic(3, 0), 1);
        assert_eq!(r635lf_498530_classic(1, 0), 0);
        assert_eq!(r635lf_498530_result(1, 0, 0), 150);
        assert_eq!(r635lf_498530_result(1, 1, 0), 120);
        assert_eq!(r635lf_498530_result(1, 2, 0), 120);
        assert_eq!(r635lf_498530_result(1, 3, 0), 0);
        assert_eq!(r635lf_498530_result(2, 0, 0), 5);
        assert_eq!(r635lf_498530_result(8, 0, 0), 5);
        assert_eq!(r635lf_498530_result(3, 0, 1), 3);
        assert_eq!(r635lf_498530_result(3, 0, 0), 2);
        assert_eq!(r635lf_498530_result(4, 0, 0), 30);
        assert_eq!(r635lf_498530_result(9, 0, 0), 0);
        assert_eq!(r635lf_498530_color(true, 5), -16758122i32 as u32);
        assert_eq!(r635lf_498530_color(false, 5), -13305387i32 as u32);
        assert_eq!(r635lf_498530_color(true, 6), -16758122i32 as u32);
        assert_eq!(r635lf_498530_color(false, 6), -15041429i32 as u32);
        assert_eq!(r635lf_498530_color(false, 7), 0);
        assert_eq!(r635lf_498530_cond_offset(0), 0);
        assert_eq!(r635lf_498530_cond_offset(1), 604);
        assert_eq!(r635lf_498530_cond_offset(2), 612);
        assert_eq!(r635lf_498530_cond_offset(3), 620);
        assert_eq!(r635lf_498530_cond_offset(4), 628);
        assert_eq!(r635lf_498530_pick_x(5, 100, 20), 110);
        assert_eq!(r635lf_498530_pick_x(3, 100, 20), 105);
        assert_eq!(r635lf_498530_pick_y(50, 20), 55);
    }

    #[test]
    fn r635lf_4d6fe0_plot() {
        assert_eq!(obs("4D6FE0.dword_8108B8"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(obs("4D6FE0.dword_810630"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(obs("4D6FE0.dword_7CB0B8"), [0; 7]);
        assert_eq!(obs("4D6FE0.dword_7C4BEC"), [0; 7]);
        assert_eq!(2.7f32.to_bits(), obs("4D6FE0.flt_7CB074")[0]);
        assert_eq!(2.25f32.to_bits(), obs("4D6FE0.flt_7CB078")[0]);
        assert_eq!(72.0f32.to_bits(), obs("4D6FE0.flt_7CB07C")[0]);
        assert_eq!(4.5f32.to_bits(), obs("4D6FE0.flt_7CB088")[0]);
        assert_eq!(4.5f32.to_bits(), obs("4D6FE0.flt_7CB08C")[0]);
        assert_eq!(0.5f32.to_bits(), obs("4D6FE0.flt_599ACB")[0]);
        assert_eq!(4.0f32.to_bits(), obs("4D6FE0.flt_599ACF")[0]);
        assert_eq!(2.0f32.to_bits(), obs("4D6FE0.flt_599AD3")[0]);
        assert_eq!(216.0f32.to_bits(), obs("4D6FE0.dword_80BAF0")[0]);
        assert_eq!(31.5f32.to_bits(), obs("4D6FE0.dword_80BAF4")[0]);
        assert_eq!(60.75f32.to_bits(), obs("4D6FE0.flt_80BAFC")[0]);
        assert_eq!(obs("4D6FE0.dword_80BB00"), [0; 7]);
        assert_eq!(obs("4D6FE0.flt_80BB04"), [0; 7]);
        assert_eq!(obs("4D6FE0.D0_0")[0], 7);
        assert_eq!(obs("4D6FE0.D0_7")[0], 0);
        assert_eq!(r635lf_4d6fe0_step(4.5, 4.0), 18.0);
        assert_eq!(r635lf_4d6fe0_row_y(100.0, 2, 4.5, 4.0), 136.0);
        assert_eq!(r635lf_4d6fe0_x0(100.0, 72.0), 172.0);
        assert_eq!(
            r635lf_4d6fe0_spans(216.0, 31.5, 60.75),
            [216.0, 31.5, 60.75]
        );
        assert_eq!(r635lf_4d6fe0_quad_dx(4.5, 2.0), 9.0);
        assert_eq!(r635lf_4d6fe0_sample_slot(2, 3), 175);
        assert_eq!(r635lf_4d6fe0_sample_slot(2, 0), 160);
        assert_eq!(r635lf_4d6fe0_classic_shift(2160, 0.5), 1080.0);
        assert_eq!(r635lf_4d6fe0_len(3.0, 4.0), 5.0);
        assert_eq!(r635lf_4d6fe0_rows(8, 8), 8);
        assert_eq!(r635lf_4d6fe0_rows(8, 3), 3);
    }

    #[test]
    fn r635lf_4fe130_gears() {
        assert_eq!(obs("4FE130.dword_7C4BEC"), [0; 7]);
        assert_eq!(
            f64::from_bits(0x3FA9_9999_9999_999A).to_bits() as u32,
            obs("4FE130.dbl_59BBE0")[0]
        );
        assert_eq!(r635lf_4fe130_bands(6000), (5000, 5250));
        assert_eq!(r635lf_4fe130_bands(6001), (5001, 5251));
        assert_eq!(r635lf_4fe130_bands(-8), (-7, -8));
        assert_eq!(r635lf_4fe130_candidates(4, 6, false), (5, 3, 2));
        assert_eq!(r635lf_4fe130_candidates(5, 6, true), (5, 4, 3));
        assert_eq!(r635lf_4fe130_candidates(2, 6, false), (3, 2, 2));
        assert_eq!(r635lf_4fe130_wheel(100.0, 1.5), 150);
        assert_eq!(r635lf_4fe130_wheel(0.5, 4.0), 2);
        assert!(r635lf_4fe130_speed_gate(0.9));
        assert!(!r635lf_4fe130_speed_gate(0.95));
        assert_eq!(r635lf_4fe130_half(6000), 3000);
        assert_eq!(r635lf_4fe130_half(-8), -4);
        assert!(r635lf_4fe130_down1(6000, 2900, 2, 5000, 0.01));
        assert!(!r635lf_4fe130_down1(6000, 3000, 2, 5000, 0.01));
        assert!(r635lf_4fe130_down1(6000, 100, 3, 5000, 0.01));
        assert!(!r635lf_4fe130_down2_gate(6000, 100, 2, 5000, 0.01));
        assert!(r635lf_4fe130_down2_gate(6000, 3000, 2, 5000, 0.01));
        assert!(r635lf_4fe130_down2_gate(6000, 100, 3, 5000, 0.01));
        assert_eq!(r635lf_4fe130_pitch(true, true), 49152);
        assert_eq!(r635lf_4fe130_pitch(true, false), 0x3FFF);
        assert_eq!(r635lf_4fe130_pitch(false, true), 0);
        assert!(r635lf_4fe130_notify(0, false));
        assert!(!r635lf_4fe130_notify(2, false));
        assert!(r635lf_4fe130_notify(2, true));
    }

    #[test]
    fn r635lf_503820_dump() {
        assert_eq!(obs("503820.flt_59BEBC"), [0x3780_0000; 7]);
        assert_eq!(obs("503820.off_5BD414"), [5881543; 7]);
        assert_eq!(obs("503820.word_5BD418"), [0; 7]);
        assert_eq!(obs("503820.dword_5BD41C"), [0; 7]);
        assert_eq!(obs("503820.dword_5BD420"), [65536; 7]);
        assert_eq!(R635LF_503820_FIELDS.len(), 81);
        assert_eq!(R635LF_503820_FIELDS[0].name, "Serial Number");
        assert_eq!(R635LF_503820_FIELDS[0].flag, 0);
        assert_eq!(R635LF_503820_FIELDS[0].offset, 0);
        assert_eq!(R635LF_503820_FIELDS[0].kind, 0);
        assert_eq!(R635LF_503820_FIELDS[0].count, 1);
        assert_eq!(R635LF_503820_FIELDS[1].flag, obs("503820.t1.flag")[0]);
        assert_eq!(R635LF_503820_FIELDS[1].offset, obs("503820.t1.off")[0]);
        assert_eq!(R635LF_503820_FIELDS[2].flag, obs("503820.t2.flag")[0]);
        assert_eq!(R635LF_503820_FIELDS[2].offset, obs("503820.t2.off")[0]);
        assert_eq!(
            R635LF_503820_FIELDS[2].kind | (R635LF_503820_FIELDS[2].count << 16),
            obs("503820.t2.typecnt")[0]
        );
        assert_eq!(R635LF_503820_FIELDS[4].flag, 75);
        assert_eq!(R635LF_503820_FIELDS[4].offset, 16);
        assert_eq!(R635LF_503820_FIELDS[14].count, 21);
        assert_eq!(R635LF_503820_FIELDS[80].flag, 74);
        assert_eq!(R635LF_503820_FIELDS[80].offset, 0x42c);
        assert_eq!(R635LF_503820_FIELDS[80].count, 14);
        assert_eq!(R635LF_503820_FIELDS[41].count, 3);
        assert_eq!(R635LF_503820_FIELDS[22].kind, 1);
        let scale = r635lf_503820_scale();
        assert_eq!(scale, f32::from_bits(obs("503820.flt_59BEBC")[0]));
        assert_eq!(scale, 1.0 / 65536.0);
        assert_eq!(r635lf_503820_scalar(0, 42, scale), "42");
        assert_eq!(r635lf_503820_scalar(0, (-1i32) as u32, scale), "-1");
        assert_eq!(r635lf_503820_scalar(1, 0xFF, scale), "255");
        assert_eq!(r635lf_503820_scalar(2, 0xFFFF, scale), "-1");
        assert_eq!(r635lf_503820_scalar(3, 100, scale), "100");
        assert_eq!(r635lf_503820_scalar(4, 1.5f32.to_bits(), scale), "1.500000");
        assert_eq!(r635lf_503820_scalar(5, 0x8000, scale), "0.500000");
        assert_eq!(r635lf_503820_scalar(9, 7, scale), "");
        assert_eq!(
            r635lf_503820_header("Serial Number", 0),
            "Serial Number(0)\r\n"
        );
        assert_eq!(r635lf_503820_entry_len("abc"), 4);
        assert_eq!(r635lf_503820_add_total(0, 4), 3);
        assert_eq!(r635lf_503820_add_total(3, 5), 7);
        assert_eq!(r635lf_503820_tail_len(7), 8);
        assert_eq!(r635lf_503820_separator(1), ",");
        assert_eq!(r635lf_503820_separator(0), "");
    }
}
