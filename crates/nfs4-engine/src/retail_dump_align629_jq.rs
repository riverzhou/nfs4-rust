//! Round 629 Batch JQ -- dump-numeric alignment of 12 functions (362..370 B, callers=2).
//!
//! Every one of the twelve code ranges is byte-identical in 7/7 sparse, ranges-mapped
//! dumps (total 4392 B); the pins come from `tools/research/dump_align_kit.py`
//! (`kit.load()`, `kit.code_pin(ea, size)`).  The const tables below hold both the
//! pinned bytes and the dumped immediates/globals; the executable models are pure
//! and table-driven so branch order, arithmetic and the dumped numeric values are
//! checked against each other without the retail binary.

#![allow(dead_code)]

pub const R629JQ_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R629JqFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R629JQ_FUNCS: [R629JqFn; 12] = [
    R629JqFn {
        name: "sub_5657C8",
        ea: 0x0056_57C8,
        size: 362,
        sha256: "968ef53f9594630689a089a2a773f7e30f8c1aae12a1442392f43f98abf1b1c1",
        fnv64: 0xE03C_8A59_8CB8_00FE,
        semantic: "32 x 889-dword entries at 9F55AC, first byte gates; first active entry with sub_565598(entry,a2)==a2 stops; otherwise delta=a2-v11, entry[877](entry+857,delta), a3=entry[874](); a3<0 -> 5656D4(idx,a3); a3>0 -> entry[878](entry+857,delta,9F55A4+16,&9F55A8), entry[880](entry+868,delta,v9,9F55A0+4*(v11<<byte(9F0352))), optional 9F035C(v11,delta); after loop optional 9F0360(a3,9F55A0), 9F0418(a2,9F55A0,a1); return 9F0354(9F55A0,2*a2)",
        test: "r629jq_5657c8_scan_state_machine",
    },
    R629JqFn {
        name: "sub_479CF0",
        ea: 0x0047_9CF0,
        size: 363,
        sha256: "7c591c2d5a836e2883d17bb6e4319b1128907c775a2ed1b33bb20e9bf0579fa0",
        fnv64: 0x75A9_7C56_7447_4D91,
        semantic: "key=(a1<<8)>>16; 15-entry map key->id (611..624, 0x4C->591); id!=0: word-copy NUL-terminated sub_530080(id) into a2; id==0: v=sub_478DB0(HIBYTE(a1)), sprintf(a2,\"%c\",v)",
        test: "r629jq_479cf0_key_map",
    },
    R629JqFn {
        name: "sub_54E920",
        ea: 0x0054_E920,
        size: 363,
        sha256: "df07453984028a67cf6462c5b3ae42307d42b7b895b39c48179aa3d766e6b837",
        fnv64: 0xEA02_E8D8_1FFE_33AF,
        semantic: "fullscreen byte[a1+1121]: zero saved x/y, ex=8, style=5C434C|80000000, w/h=GetSystemMetrics(0/1); else ex=(mode20?40000:40100), style=mode20? 5C434C|CF0000 : 5C434C|800000|CA0000; rect from saved/or -8192, +client w/h, AdjustWindowRect, store x/y, w/h=extent; CreateWindowExA; success: SetCursor(0), fullscreen ShowCursor(false), 5C3ACC=0",
        test: "r629jq_54e920_window_layout",
    },
    R629JqFn {
        name: "sub_505C00",
        ea: 0x0050_5C00,
        size: 365,
        sha256: "47409261a81e31ebfc9cf900df85337e6dc21a652b1c26add538cef2a39bdf05",
        fnv64: 0x638F_B6E0_9460_4F8B,
        semantic: "488FB0(a1); store 828830 at [*[5BEB54]+1C]+58; 451120(7C4CE0,0,v9)!=0 then 451060(7C4B80,7C4CE0,v7,0), v10=476460(), [*[5BEB54]+58]=530080(v10+1CB), 451150(&v9[v10+13],0,v8), prefix=530080(38F)+\": \"+477380(); for i<v8[3]: 489410(a1,&v15,0,0), 489310(a1,v15,i,0), v16=452D30(*7C4CE0,v10,0,i); v16>=0?489360:489130(dash); result=i",
        test: "r629jq_505c00_row_list",
    },
    R629JqFn {
        name: "sub_51D380",
        ea: 0x0051_D380,
        size: 365,
        sha256: "9fcd891d78b4dacecd6b625394fd60c2022f817a040885240e3f93d9eefbb121",
        fnv64: 0x1929_7C91_48BF_E74C,
        semantic: "switch(dword[a2+4]): 0: word82650C!=0 -> CS855450, if 85545C==0 {85545C=521740(a1,a2), dword[a2+8]=85545C, 4FB400(0,a2,?,0xC)}; else 85545C=dword[a2+8]; 855454=1. 1: 82650C!=0 -> 855458=1 else 8264CE=9. 2: 8264CE=10. 3: 82650C!=0 -> CS826584, v8=(i16)4FBB50(a1), 0<=v8<8 -> word[8264EC+2*v8]=11; else 8264CE=11. return a3",
        test: "r629jq_51d380_event_switch",
    },
    R629JqFn {
        name: "sub_43B390",
        ea: 0x0043_B390,
        size: 366,
        sha256: "b8c471269eb4a09ff9f26897b81595784aad53205484cc5d8280996e38ac99f3",
        fnv64: 0x6568_0B0C_AE6D_5BE4,
        semantic: "v12=dword[a1+120]; v7=(has184? byte[dword[a1+188]+8]:1)&0x1F; v11=439AB0(a2,v12,a1+120)? float[65A9CC][v12] : (7C4D60<=0?25.0:125.0); if !has184||dword[a1+196]!=0||v7==0||v7==14: v4=float[64F1A4 + 84*v12 + 4] else 4E9B50(12 dwords from a1+140..152), v4=4E9A50(); v13=v4+v11+dbl_592A25; a2[1]=max(a2[1],v13); return a2",
        test: "r629jq_43b390_height_update",
    },
    R629JqFn {
        name: "sub_4302A0",
        ea: 0x0043_02A0,
        size: 367,
        sha256: "3a5527b66b09c64d3e482c601e2d77deb9ac05eb98a741ebfb745c99e9ef0b96",
        fnv64: 0x4F73_2815_B9B2_882A,
        semantic: "zero a1[0..0x2B], set [4]=853B5C+100000, identity 3x3 at 8/18/28, [2C,30,34]=caller words read at ebp+14/18/1C, [30]+=0.2f; if 5CF3A8==0 lazily load \"%sflare.art\" (548540 id=16) into 5CF3AC and \"%sflare.fce\" into 5CF3A8 (548540 id=32), 4EF280, 4EF730; [98]=5CF3A8, [44]=float[30], return 439350(edx=a2,eax=fourth word, a1+48)",
        test: "r629jq_4302a0_flare_init",
    },
    R629JqFn {
        name: "sub_47AD00",
        ea: 0x0047_AD00,
        size: 367,
        sha256: "2fa4c0cfbe455063f802b72c79baf009c8b19189ad593cba003a7609bab6036e",
        fnv64: 0xD7FC_639D_6F22_1611,
        semantic: "v5=a1[24],v6=a1[25],v7=a1[26]; v4=(i32@0C>>16)+(i32@8A>>16)+((i32@90>>16)*v5)/255-3; v3=(i32@8C>>16)+(i32@0A>>16)-3; paint 537950(v3+1,v4+1,6,(i32@8E>>16)+6, 7F000000) then (v3,v4,6,h, FF7F7FFF); 47A650((i32@86>>16,(i32@88>>16),v7,v6,&v3,&v4); v3+=(i32@84>>16)+(i32@0A>>16)-3; v4+=(i32@82>>16)+(i32@0C>>16)-3; paint (v3+1,v4+1,6,6,7F000000) and (v3,v4,6,6,FF7F7FFF)",
        test: "r629jq_47ad00_two_pass_rects",
    },
    R629JqFn {
        name: "sub_485100",
        ea: 0x0048_5100,
        size: 368,
        sha256: "62e4b986d38d4c29045edb98d8019e813065fc71f8d8114633a92d29058abdf4",
        fnv64: 0x7A96_8D79_8CCD_7237,
        semantic: "547DE0()==0 -> 0; v13=548640(a1); 0 -> 0; v2=dword[5B9D8C + 4*(42*dword[v13+1098] + 7*(dword[v13+1034]>>16))]; if 0<=v2<=18 && 4C6D80() && 4C6E30(): format 726EF0=\"%s, %s\"(530080(5B7630[field1098]),530080(30D)), 726F68=530080(v2+12D), 726FE0=472590(dword[v13+1174+112*field1120]), 727058=\"%s %d\"(530080(324), dword[v13+1076]>>16); return 545B30(v2)",
        test: "r629jq_485100_field_lookup",
    },
    R629JqFn {
        name: "sub_53AE60",
        ea: 0x0053_AE60,
        size: 368,
        sha256: "237419291bb4e31fa3a0a2e9fc8dcb47cced7239526f92da71802e7020b73095",
        fnv64: 0xF2E7_EBC2_C35E_270C,
        semantic: "idx=*dword_8AF08C; base=&unk_8AF090+288*idx; idx==0 -> return 0; v4=4E5530(base)-8; a1 cases: 4700 -> f110=0,f114=0; 4800 -> --f110,f114=0; 4900 -> f110-=8,f114=0; 4F00 -> f110=v4,f114=0; 5000 -> ++f110,f114=0; 5100 -> f110+=8,f114=0; then if f110<0 {f110=0; return base} else return min(f110,v4) storing v4 when clamped",
        test: "r629jq_53ae60_clamped_field",
    },
    R629JqFn {
        name: "sub_56C230",
        ea: 0x0056_C230,
        size: 368,
        sha256: "c885929181af85234c6aab74a6d18ed468a5007475f8dc8576d14d855a78d889",
        fnv64: 0x0694_2659_8876_AC50,
        semantic: "k(a)=56BE80(a); idx=k(*a1)*8+k(a2); v16=byte_5C6F8C[idx]; if a2!=v16 return 0; ptr=(a3? off_5C6D8C : off_5C6E8C)[idx]; if byte_5C6CFC[*a1&7F]>8 || byte_5C6CFC[v16&7F]<=8 return ptr; v13=56BEE0(a1), dword_5C6D88=v13, v15=1<<byte_5C6CFC[*a1&7F]; a3==0: a2==6D || v16class==16 ? 56B8C0 : class==15 ? 56B760 : 56B860; a3!=0: a2==6D?56B8C0: class==15?56B700:class==16?56B800; return ptr",
        test: "r629jq_56c230_key_dispatch",
    },
    R629JqFn {
        name: "sub_437D00",
        ea: 0x0043_7D00,
        size: 370,
        sha256: "08f0ce727c2bececc768d9051da745968aec470384229d46f67ebce1f4cc527a",
        fnv64: 0x489C_E3E1_B8A3_1EE6,
        semantic: "v11=429420(a1+8,a2,&v7); v12=((v11>>12)^2)>>10; v13=v12?min(127,0x10000/v12):127; v16=trunc(v7/1024)+64, if 7C4CF4!=0 v16=127-v16; v15=42E310(v16,v8); if word[a2+0E]==1: ((686378&3F)>>3)==5AEF44 -> 421C10(mode=13,ebx=40,ecx=10000,edx=word[a2+0C],v13,v15,*655B94-16), 5AEF44=5474D8()&7; else if a3==0: a3=1, 421C10(mode=12,...,*655B94-16); return a3",
        test: "r629jq_437d00_luma_call",
    },
];

pub const R629JQ_TOTAL_BYTES: u32 = 4392;
pub const R629JQ_PIN_DUMPS_AGREE: u8 = 7;

// ---------------------------------------------------------------------------
// Dump observations (kit.load() / ranges-mapped reads only; order = R629JQ_DUMPS)
// ---------------------------------------------------------------------------

pub struct R629JqU32Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R629JQ_U32_OBS: &[R629JqU32Obs] = &[
    // sub_5657C8
    R629JqU32Obs {
        label: "5657C8.9F55A0",
        ea: 0x009F_55A0,
        vals: [0x009F_0420; 7],
    },
    R629JqU32Obs {
        label: "5657C8.9F55A4",
        ea: 0x009F_55A4,
        vals: [0x009F_0C28; 7],
    },
    R629JqU32Obs {
        label: "5657C8.9F55A8",
        ea: 0x009F_55A8,
        vals: [0x009F_4D90; 7],
    },
    R629JqU32Obs {
        label: "5657C8.9F034F",
        ea: 0x009F_034F,
        vals: [0x0004_0000; 7],
    },
    R629JqU32Obs {
        label: "5657C8.9F0354",
        ea: 0x009F_0354,
        vals: [0x0057_B220; 7],
    },
    R629JqU32Obs {
        label: "5657C8.9F035C",
        ea: 0x009F_035C,
        vals: [
            0x0054_B4AC,
            0x0054_B4AC,
            0x0054_B4AC,
            0x0054_B4AC,
            0x0054_B4AC,
            0,
            0x0054_B4AC,
        ],
    },
    R629JqU32Obs {
        label: "5657C8.9F0360",
        ea: 0x009F_0360,
        vals: [
            0x0054_B4F4,
            0x0054_B4F4,
            0x0054_B4F4,
            0x0054_B4F4,
            0x0054_B4F4,
            0,
            0x0054_B4F4,
        ],
    },
    R629JqU32Obs {
        label: "5657C8.9F0418",
        ea: 0x009F_0418,
        vals: [0x0057_B1A0; 7],
    },
    // sub_54E920
    R629JqU32Obs {
        label: "54E920.5C434C",
        ea: 0x005C_434C,
        vals: [0x1000_0000; 7],
    },
    R629JqU32Obs {
        label: "54E920.5C3934",
        ea: 0x005C_3934,
        vals: [1, 1, 1, 1, 1, 5, 1],
    },
    R629JqU32Obs {
        label: "54E920.5C4360",
        ea: 0x005C_4360,
        vals: [0x005B_D084; 7],
    },
    R629JqU32Obs {
        label: "54E920.9ED648",
        ea: 0x009E_D648,
        vals: [0x0040_0000; 7],
    },
    R629JqU32Obs {
        label: "54E920.5C3ACC",
        ea: 0x005C_3ACC,
        vals: [0; 7],
    },
    // sub_505C00
    R629JqU32Obs {
        label: "505C00.7C4CE0",
        ea: 0x007C_4CE0,
        vals: [1; 7],
    },
    R629JqU32Obs {
        label: "505C00.7C4B80",
        ea: 0x007C_4B80,
        vals: [1; 7],
    },
    R629JqU32Obs {
        label: "505C00.5BEB54",
        ea: 0x005B_EB54,
        vals: [0x005B_E9C8; 7],
    },
    // sub_51D380
    R629JqU32Obs {
        label: "51D380.82650C",
        ea: 0x0082_650C,
        vals: [1; 7],
    },
    R629JqU32Obs {
        label: "51D380.8264CE",
        ea: 0x0082_64CE,
        vals: [0; 7],
    },
    R629JqU32Obs {
        label: "51D380.855454",
        ea: 0x0085_5454,
        vals: [0; 7],
    },
    R629JqU32Obs {
        label: "51D380.855458",
        ea: 0x0085_5458,
        vals: [0; 7],
    },
    R629JqU32Obs {
        label: "51D380.85545C",
        ea: 0x0085_545C,
        vals: [0; 7],
    },
    R629JqU32Obs {
        label: "51D380.855450",
        ea: 0x0085_5450,
        vals: [
            0x00B4_0D00,
            0x001F_0D00,
            0x001F_0D00,
            0x028F_0D00,
            0x001F_0D00,
            0,
            0x001F_0D00,
        ],
    },
    // sub_43B390
    R629JqU32Obs {
        label: "43B390.7C4D60",
        ea: 0x007C_4D60,
        vals: [0; 7],
    },
    R629JqU32Obs {
        label: "43B390.65A9CC",
        ea: 0x0065_A9CC,
        vals: [
            0x05BA_DA50,
            0x0321_DA50,
            0x032C_DA50,
            0x0323_DA50,
            0x0321_DA50,
            0,
            0x0319_DA50,
        ],
    },
    R629JqU32Obs {
        label: "43B390.64F1A4",
        ea: 0x0064_F1A4,
        vals: [
            0x05C3_702C,
            0x032A_702C,
            0x0335_702C,
            0x032C_702C,
            0x032A_702C,
            0,
            0x0322_702C,
        ],
    },
    // sub_4302A0
    R629JqU32Obs {
        label: "4302A0.853B5C",
        ea: 0x0085_3B5C,
        vals: [559, 466, 468, 669, 674, 0, 470],
    },
    R629JqU32Obs {
        label: "4302A0.5CF3A8",
        ea: 0x005C_F3A8,
        vals: [0; 7],
    },
    R629JqU32Obs {
        label: "4302A0.5CF3AC",
        ea: 0x005C_F3AC,
        vals: [0; 7],
    },
    R629JqU32Obs {
        label: "4302A0.5927A4",
        ea: 0x0059_27A4,
        vals: [0x3E4C_CCCD; 7],
    },
    // sub_485100
    R629JqU32Obs {
        label: "485100.5B7630_0",
        ea: 0x005B_7630,
        vals: [0x140; 7],
    },
    R629JqU32Obs {
        label: "485100.5B7630_1",
        ea: 0x005B_7634,
        vals: [0x153; 7],
    },
    R629JqU32Obs {
        label: "485100.5B7630_2",
        ea: 0x005B_7638,
        vals: [0x141; 7],
    },
    R629JqU32Obs {
        label: "485100.5B7630_3",
        ea: 0x005B_763C,
        vals: [0; 7],
    },
    // sub_53AE60
    R629JqU32Obs {
        label: "53AE60.8AF088",
        ea: 0x008A_F088,
        vals: [0; 7],
    },
    R629JqU32Obs {
        label: "53AE60.8AF08C",
        ea: 0x008A_F08C,
        vals: [0x008A_F088; 7],
    },
    R629JqU32Obs {
        label: "53AE60.8AF1A0",
        ea: 0x008A_F1A0,
        vals: [0; 7],
    },
    R629JqU32Obs {
        label: "53AE60.8AF1A4",
        ea: 0x008A_F1A4,
        vals: [0; 7],
    },
    // sub_56C230
    R629JqU32Obs {
        label: "56C230.5C6D88",
        ea: 0x005C_6D88,
        vals: [0x00A1_133C; 7],
    },
    R629JqU32Obs {
        label: "56C230.5C6D8C_0",
        ea: 0x005C_6D8C,
        vals: [0x0056_B560; 7],
    },
    R629JqU32Obs {
        label: "56C230.5C6D8C_1",
        ea: 0x005C_6D90,
        vals: [0x0056_B5E0; 7],
    },
    R629JqU32Obs {
        label: "56C230.5C6D8C_9",
        ea: 0x005C_6DB0,
        vals: [0x0056_B570; 7],
    },
    R629JqU32Obs {
        label: "56C230.5C6E8C_0",
        ea: 0x005C_6E8C,
        vals: [0x0056_B560; 7],
    },
    R629JqU32Obs {
        label: "56C230.5C6E8C_1",
        ea: 0x005C_6E90,
        vals: [0x0056_B5E0; 7],
    },
    R629JqU32Obs {
        label: "56C230.5C6E8C_9",
        ea: 0x005C_6EB0,
        vals: [0x0056_B570; 7],
    },
    R629JqU32Obs {
        label: "56C230.A1173C",
        ea: 0x00A1_173C,
        vals: [0; 7],
    },
    // sub_437D00
    R629JqU32Obs {
        label: "437D00.7C4CF4",
        ea: 0x007C_4CF4,
        vals: [0; 7],
    },
    R629JqU32Obs {
        label: "437D00.686378",
        ea: 0x0068_6378,
        vals: [491, 424, 429, 611, 613, 0, 455],
    },
    R629JqU32Obs {
        label: "437D00.5AEF44",
        ea: 0x005A_EF44,
        vals: [1; 7],
    },
    R629JqU32Obs {
        label: "437D00.655B94",
        ea: 0x0065_5B94,
        vals: [
            0x0065_5A54,
            0x0065_5A54,
            0x0065_5AA4,
            0x0065_5A54,
            0x0065_5A54,
            0,
            0x0065_5A54,
        ],
    },
    R629JqU32Obs {
        label: "437D00.655B94_DEREF",
        ea: 0x0065_5A54,
        vals: [0x10, 0x10, 0x10, 0x10, 0x10, 0, 0x10],
    },
];

// sub_5657C8: active-entry sets of the 32-entry table at 0x9F55AC, per dump.
pub const R629JQ_5657C8_ACTIVE: [&[u8]; 7] = [
    &[0, 1, 3, 4, 5, 6, 7, 16, 30, 31],
    &[0, 2, 3, 4, 5, 6, 7, 30, 31],
    &[0, 2, 3, 4, 6, 7, 8, 30, 31],
    &[0, 1, 3, 5, 6, 7, 30, 31],
    &[0, 1, 3, 5, 6, 7, 30, 31],
    &[1, 16],
    &[0, 13],
];
pub const R629JQ_5657C8_ENTRIES: u32 = 32;
pub const R629JQ_5657C8_STRIDE: u32 = 0x0DE4; // 3556 bytes per entry
pub const R629JQ_5657C8_OFF_857: u32 = 0x0D64; // 857 dwords
pub const R629JQ_5657C8_OFF_868: u32 = 0x0D90; // 868 dwords
pub const R629JQ_5657C8_CB_877: u32 = 0x0DB4;
pub const R629JQ_5657C8_CB_874: u32 = 0x0DA8;
pub const R629JQ_5657C8_CB_878: u32 = 0x0DB8;
pub const R629JQ_5657C8_CB_880: u32 = 0x0DC0;
pub const R629JQ_5657C8_SHIFT_EA: u32 = 0x009F_0352;
pub const R629JQ_5657C8_TWICE: u32 = 2;

// sub_479CF0
pub const R629JQ_479CF0_MAP: [(u16, u16); 15] = [
    (0x39, 611),
    (0x1C, 612),
    (0x52, 613),
    (0x53, 614),
    (0x47, 615),
    (0x4F, 616),
    (0x49, 617),
    (0x51, 618),
    (0x48, 619),
    (0x50, 620),
    (0x4B, 621),
    (0x4D, 622),
    (0x0E, 623),
    (0x0F, 624),
    (0x4C, 591),
];
pub const R629JQ_479CF0_FMT_EA: u32 = 0x0059_47D3; // "%c"
pub const R629JQ_479CF0_FMT: &[u8] = b"%c\0";

// sub_54E920
pub const R629JQ_54E920_TITLE: &[u8] = b"Need For Speed 4: High Stakes\0";
pub const R629JQ_54E920_FULLSCREEN_EX: u32 = 8;
pub const R629JQ_54E920_EX_BASE: u32 = 0x0004_0000;
pub const R629JQ_54E920_EX_OTHER: u32 = 0x0004_0100; // 262400
pub const R629JQ_54E920_STYLE_CA: u32 = 0x00CA_0000;
pub const R629JQ_54E920_STYLE_CF: u32 = 0x00CF_0000;
pub const R629JQ_54E920_STYLE_LOGGED: u32 = 0x0080_0000;
pub const R629JQ_54E920_STYLE_FS: u32 = 0x8000_0000;
pub const R629JQ_54E920_MODE20_BIT: u32 = 0x20;
pub const R629JQ_54E920_DEFAULT_POS: i32 = -8192; // 0xFFFFE000
pub const R629JQ_54E920_FIELD_FULLSCREEN: u32 = 0x461; // 1121
pub const R629JQ_54E920_FIELD_SAVED: u32 = 0x458; // 1112
pub const R629JQ_54E920_FIELD_X: u32 = 0x468; // 1128
pub const R629JQ_54E920_FIELD_Y: u32 = 0x46C; // 1132
pub const R629JQ_54E920_FIELD_W: u32 = 0x14; // 20
pub const R629JQ_54E920_FIELD_H: u32 = 0x18; // 24

// sub_505C00
pub const R629JQ_505C00_STATUS: &[u8] = b"Status: Eligible\0";
pub const R629JQ_505C00_FMT_PREFIX: &[u8] = b"%s: \0"; // 0x59E084
pub const R629JQ_505C00_FMT_PLAIN: &[u8] = b"%s\0"; // 0x59E089
pub const R629JQ_505C00_DASH: &[u8] = b"-\0"; // 0x59E08C
pub const R629JQ_505C00_STATUS_EA: u32 = 0x0082_8830;
pub const R629JQ_505C00_TAG: u32 = 0x38F;
pub const R629JQ_505C00_STR_OFFSET: u32 = 0x1CB;

// sub_51D380
pub const R629JQ_51D380_CASE_NEW: u16 = 9;
pub const R629JQ_51D380_CASE_END: u16 = 10;
pub const R629JQ_51D380_CASE_CLOSE: u16 = 11;
pub const R629JQ_51D380_EVENT_COUNT: u32 = 8;
pub const R629JQ_51D380_FIELD8: u32 = 8;
pub const R629JQ_51D380_FIELD_CASE: u32 = 4;
pub const R629JQ_51D380_CLEAR_LEN: u32 = 0xC;

// sub_43B390
pub const R629JQ_43B390_DBL_592A25_BITS: u64 = 0xBFF8_0000_0000_0000; // -1.5
pub const R629JQ_43B390_FIELD_120: u32 = 0x78;
pub const R629JQ_43B390_FIELD_184: u32 = 0xB8;
pub const R629JQ_43B390_FIELD_188: u32 = 0xBC;
pub const R629JQ_43B390_FIELD_196: u32 = 0xC4;
pub const R629JQ_43B390_FIELDS_140: u32 = 0x8C;
pub const R629JQ_43B390_FIELDS_144: u32 = 0x90;
pub const R629JQ_43B390_FIELDS_148: u32 = 0x94;
pub const R629JQ_43B390_FIELDS_152: u32 = 0x98;
pub const R629JQ_43B390_FALLBACK_25_BITS: u32 = 0x41C8_0000; // 25.0
pub const R629JQ_43B390_FALLBACK_125_BITS: u32 = 0x42FA_0000; // 125.0
pub const R629JQ_43B390_TABLE_STRIDE: u32 = 84; // 21 dwords per v12

// sub_4302A0
pub const R629JQ_4302A0_ADD_BASE: u32 = 100_000; // 0x186A0
pub const R629JQ_4302A0_FLT_5927A4_BITS: u32 = 0x3E4C_CCCD; // 0.2
pub const R629JQ_4302A0_WORDS: usize = 40;
pub const R629JQ_4302A0_FIELD_ART: u32 = 0x2C; // 11
pub const R629JQ_4302A0_FIELD_FC: u32 = 0x30; // 12
pub const R629JQ_4302A0_FIELD_34: u32 = 0x34; // 13
pub const R629JQ_4302A0_FIELD_FC_ALIAS: u32 = 0x44; // 17
pub const R629JQ_4302A0_FIELD_HANDLE: u32 = 0x98; // 38
pub const R629JQ_4302A0_CALLEE_OFF: u32 = 0x48; // 18
pub const R629JQ_4302A0_FA_EA: u32 = 0x0059_278C;
pub const R629JQ_4302A0_FA_FMT: &[u8] = b"%sflare.art\0";
pub const R629JQ_4302A0_FC_FMT: &[u8] = b"%sflare.fce\0";
pub const R629JQ_4302A0_ART_MODE: u32 = 0x10; // edx at first 548540
pub const R629JQ_4302A0_FCE_MODE: u32 = 0x20; // ebx at second 548540
pub const R629JQ_4302A0_STRING_ID: u32 = 3; // eax before 4FC9D0

// sub_47AD00
pub const R629JQ_47AD00_COLOR_FILL: u32 = 0x7F00_0000; // 2130706432
pub const R629JQ_47AD00_COLOR_EDGE: u32 = 0xFF7F_7FFF; // -8421377
pub const R629JQ_47AD00_RECT_W: i32 = 6;
pub const R629JQ_47AD00_RECT_H0: i32 = 6;
pub const R629JQ_47AD00_BLACK: u32 = 0x0000_0000;
pub const R629JQ_47AD00_DIV: i32 = 255;

// sub_485100
pub const R629JQ_485100_IDS: [(u32, &[u8]); 4] = [
    (0x0059_61D1, b"%s, %s\0"),
    (0x0059_61D8, b"%s\0"),
    (0x0059_61DB, b"%s\0"),
    (0x0059_61DE, b"%s %d\0"),
];
pub const R629JQ_485100_ID_30D: u32 = 0x30D; // 781
pub const R629JQ_485100_ID_324: u32 = 0x324; // 804
pub const R629JQ_485100_ID_OFFSET: u32 = 0x12D; // 301
pub const R629JQ_485100_TABLE_EA: u32 = 0x005B_9D8C;
pub const R629JQ_485100_TABLE_STRIDE_ROW: u32 = 42; // 42 * 4 bytes
pub const R629JQ_485100_TABLE_STRIDE_COL: u32 = 7; // 7 * 4 bytes
pub const R629JQ_485100_FIELD_1098: u32 = 0x1098;
pub const R629JQ_485100_FIELD_1120: u32 = 0x1120;
pub const R629JQ_485100_FIELD_1034: u32 = 0x1034;
pub const R629JQ_485100_FIELD_1076: u32 = 0x1076;
pub const R629JQ_485100_FIELD_4214: u32 = 0x1076; // same offset, hi word
pub const R629JQ_485100_FIELD_1174: u32 = 0x1174; // 4468
pub const R629JQ_485100_SLOT_STRIDE: u32 = 112;
pub const R629JQ_485100_MAX_ID: i32 = 0x12; // <= 18
pub const R629JQ_485100_BUF_A: u32 = 0x0072_6EF0;
pub const R629JQ_485100_BUF_B: u32 = 0x0072_6F68;
pub const R629JQ_485100_BUF_C: u32 = 0x0072_6FE0;
pub const R629JQ_485100_BUF_D: u32 = 0x0072_7058;

// sub_53AE60
pub const R629JQ_53AE60_ENTRY_BYTES: u32 = 288;
pub const R629JQ_53AE60_FIELD_110: u32 = 0x110; // 68 dwords
pub const R629JQ_53AE60_FIELD_114: u32 = 0x114; // 69 dwords
pub const R629JQ_53AE60_CASE_ZERO: u32 = 0x4700;
pub const R629JQ_53AE60_CASE_SUB1: u32 = 0x4800;
pub const R629JQ_53AE60_CASE_SUB8: u32 = 0x4900;
pub const R629JQ_53AE60_CASE_LOAD: u32 = 0x4F00;
pub const R629JQ_53AE60_CASE_ADD1: u32 = 0x5000;
pub const R629JQ_53AE60_CASE_ADD8: u32 = 0x5100;

// sub_56C230
pub const R629JQ_56C230_KEYS: [u8; 64] = [
    122, 123, 126, 120, 123, 123, 123, 126, 122, 123, 126, 120, 127, 125, 109, 126, 120, 120, 126,
    120, 120, 125, 125, 66, 123, 123, 126, 120, 127, 125, 109, 126, 125, 125, 125, 125, 127, 125,
    125, 125, 120, 120, 126, 120, 127, 125, 109, 126, 125, 125, 125, 125, 125, 125, 109, 125, 126,
    126, 126, 126, 126, 126, 126, 66,
];
pub const R629JQ_56C230_CLASS_FILE: [u8; 16] = [0; 16]; // byte_5C6CFC (all 128 read zero)
pub const R629JQ_56C230_KEY_NONZERO: [u8; 7] = [20; 7];
pub const R629JQ_56C230_CLASS_NONZERO: [u8; 7] = [0; 7];
pub const R629JQ_56C230_KEYS_EA: u32 = 0x005C_6F8C;
pub const R629JQ_56C230_CLASS_EA: u32 = 0x005C_6CFC;
pub const R629JQ_56C230_PTR_A: u32 = 0x005C_6D8C;
pub const R629JQ_56C230_PTR_B: u32 = 0x005C_6E8C;
pub const R629JQ_56C230_D88: u32 = 0x005C_6D88;
pub const R629JQ_56C230_TARGET: u32 = 0x00A1_173C;
pub const R629JQ_56C230_PTR_COUNT: usize = 64;
pub const R629JQ_56C230_KEY_6D: u32 = 0x6D;
pub const R629JQ_56C230_CLASS_15: u8 = 15;
pub const R629JQ_56C230_CLASS_16: u8 = 16;

// sub_437D00
pub const R629JQ_437D00_BIAS: i32 = 64;
pub const R629JQ_437D00_SHIFT: u32 = 10; // v7 division by 1024
pub const R629JQ_437D00_SCALE: i32 = 0x10000;
pub const R629JQ_437D00_MAX: i32 = 127;
pub const R629JQ_437D00_MODE_A: u32 = 0x13;
pub const R629JQ_437D00_MODE_B: u32 = 0x12;
pub const R629JQ_437D00_EBX: u32 = 0x40;
pub const R629JQ_437D00_ECX: u32 = 0x10000;
pub const R629JQ_437D00_GATE_MASK: u32 = 0x3F;
pub const R629JQ_437D00_GATE_SHIFT: u32 = 3;
pub const R629JQ_437D00_STACK_SUB: u32 = 16;
pub const R629JQ_437D00_CASE_NEW: u16 = 1;
pub const R629JQ_437D00_WORD_0C: u32 = 0xC;
pub const R629JQ_437D00_WORD_0E: u32 = 0xE;

// ---------------------------------------------------------------------------
// Minimal executable models
// ---------------------------------------------------------------------------

use std::fmt;

fn r629jq_le_u32(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

// --- sub_5657C8 -----------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum R629Jq5657Event {
    Call877 {
        idx: u32,
        delta: u32,
    },
    Handler {
        idx: u32,
        ret: i32,
    },
    Negative {
        idx: u32,
        code: i32,
    },
    Call878 {
        idx: u32,
        delta: u32,
        arg3: u32,
    },
    Call880 {
        idx: u32,
        delta: u32,
        v9: u32,
        table_off: u32,
    },
    Hook {
        v11: u32,
        delta: u32,
    },
    Final360 {
        table: u32,
    },
    Final418 {
        a2: u32,
        table: u32,
        a1: u32,
    },
    Final354 {
        n: u32,
    },
}

#[allow(clippy::too_many_arguments)]
fn r629jq_5657c8_model(
    active: &[bool; 32],
    a2: u32,
    a1: u32,
    shift: u32,
    mut size_of: impl FnMut(usize, u32) -> u32,
    mut handler: impl FnMut(usize) -> i32,
    table_ptr: u32,
    arg3_ptr: u32,
    v9: u32,
    has_360: bool,
    has_hook: bool,
    events: &mut Vec<R629Jq5657Event>,
) -> u32 {
    let mut i = 0usize;
    while i < 32 {
        if !active[i] {
            i += 1;
            continue;
        }
        let v11 = size_of(i, a2);
        let v7 = a2.wrapping_sub(v11);
        if v7 == 0 {
            break;
        }
        events.push(R629Jq5657Event::Call877 {
            idx: i as u32,
            delta: v7,
        });
        let a3 = handler(i);
        events.push(R629Jq5657Event::Handler {
            idx: i as u32,
            ret: a3,
        });
        if a3 < 0 {
            events.push(R629Jq5657Event::Negative {
                idx: i as u32,
                code: a3,
            });
        }
        if a3 > 0 {
            events.push(R629Jq5657Event::Call878 {
                idx: i as u32,
                delta: v7,
                arg3: arg3_ptr,
            });
            let table_off = table_ptr.wrapping_add(4u32.wrapping_mul(v11.wrapping_shl(shift)));
            events.push(R629Jq5657Event::Call880 {
                idx: i as u32,
                delta: v7,
                v9,
                table_off,
            });
            if has_hook {
                events.push(R629Jq5657Event::Hook { v11, delta: v7 });
            }
        }
        i += 1;
    }
    if has_360 {
        events.push(R629Jq5657Event::Final360 { table: table_ptr });
    }
    events.push(R629Jq5657Event::Final418 {
        a2,
        table: table_ptr,
        a1,
    });
    events.push(R629Jq5657Event::Final354 {
        n: a2.wrapping_mul(R629JQ_5657C8_TWICE),
    });
    a2.wrapping_mul(R629JQ_5657C8_TWICE)
}

// --- sub_479CF0 -----------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
enum R629Jq479Out {
    Text(Vec<u8>),
    Char(u8),
}

fn r629jq_479cf0_id(key: u16) -> u16 {
    let mut id = 0u16;
    let mut i = 0;
    while i < R629JQ_479CF0_MAP.len() {
        if R629JQ_479CF0_MAP[i].0 == key {
            id = R629JQ_479CF0_MAP[i].1;
        }
        i += 1;
    }
    id
}

fn r629jq_479cf0_model(
    a1: u32,
    lookup: impl Fn(u16) -> Vec<u8>,
    fallback: impl Fn(u8) -> u8,
) -> R629Jq479Out {
    let key = ((a1 << 8) >> 16) as u16;
    let id = r629jq_479cf0_id(key);
    if id != 0 {
        let src = lookup(id);
        let mut out = Vec::new();
        for b in src {
            out.push(b);
            if b == 0 {
                break;
            }
        }
        R629Jq479Out::Text(out)
    } else {
        R629Jq479Out::Char(fallback((a1 >> 24) as u8))
    }
}

// --- sub_54E920 -----------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct R629Jq54Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct R629Jq54Out {
    ex_style: u32,
    style: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    metrics: Option<(i32, i32)>,
    success: bool,
    show_cursor_called: bool,
    hide_cursor: bool,
    cleared_5c3acc: bool,
}

#[allow(clippy::too_many_arguments)]
fn r629jq_54e920_model(
    fullscreen: bool,
    mode_20: bool,
    saved: bool,
    client_w: i32,
    client_h: i32,
    old_x: i32,
    old_y: i32,
    metrics_w: i32,
    metrics_h: i32,
    mut adjust: impl FnMut(&mut R629Jq54Rect, u32, bool),
    create_ok: bool,
) -> R629Jq54Out {
    let mut out = R629Jq54Out::default();
    if fullscreen {
        out.ex_style = R629JQ_54E920_FULLSCREEN_EX;
        out.style = 0x1000_0000 | R629JQ_54E920_STYLE_FS;
        out.x = 0;
        out.y = 0;
        out.w = metrics_w;
        out.h = metrics_h;
        out.metrics = Some((metrics_w, metrics_h));
    } else {
        if mode_20 {
            out.ex_style = R629JQ_54E920_EX_BASE;
            out.style = 0x1000_0000 | R629JQ_54E920_STYLE_CF;
        } else {
            out.ex_style = R629JQ_54E920_EX_OTHER;
            out.style = 0x1000_0000 | R629JQ_54E920_STYLE_LOGGED | R629JQ_54E920_STYLE_CA;
        }
        let mut rect = if saved {
            R629Jq54Rect {
                left: old_x,
                top: old_y,
                right: old_x.wrapping_add(client_w),
                bottom: old_y.wrapping_add(client_h),
            }
        } else {
            R629Jq54Rect {
                left: R629JQ_54E920_DEFAULT_POS,
                top: R629JQ_54E920_DEFAULT_POS,
                right: R629JQ_54E920_DEFAULT_POS.wrapping_add(client_w),
                bottom: R629JQ_54E920_DEFAULT_POS.wrapping_add(client_h),
            }
        };
        adjust(&mut rect, out.style, false);
        out.x = rect.left;
        out.y = rect.top;
        out.w = rect.right.wrapping_sub(rect.left);
        out.h = rect.bottom.wrapping_sub(rect.top);
    }
    out.success = create_ok;
    if create_ok {
        out.show_cursor_called = true;
        out.hide_cursor = fullscreen;
        out.cleared_5c3acc = true;
    }
    out
}

// --- sub_505C00 -----------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum R629Jq505Event {
    S488FB0,
    StoreStatusPtr,
    S451120,
    S451060,
    S476460,
    S530080Name,
    StoreNamePtr,
    S451150,
    S530080Status,
    SprintfPrefix,
    S477380,
    SprintfValue,
    Loop489410(u32),
    Loop489310(u32),
    Loop452D30(u32),
    RowSet(u32),
    RowDash(u32),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct R629Jq505Out {
    ret: u32,
    events: Vec<R629Jq505Event>,
}

fn r629jq_505c00_model(first_nonzero: bool, count: u32, v10: u32, row_ok: &[bool]) -> R629Jq505Out {
    let mut out = R629Jq505Out::default();
    out.events.push(R629Jq505Event::S488FB0);
    out.events.push(R629Jq505Event::StoreStatusPtr);
    out.events.push(R629Jq505Event::S451120);
    if !first_nonzero {
        return out;
    }
    out.events.push(R629Jq505Event::S451060);
    out.events.push(R629Jq505Event::S476460);
    out.events.push(R629Jq505Event::S530080Name);
    out.events.push(R629Jq505Event::StoreNamePtr);
    out.events.push(R629Jq505Event::S451150);
    out.events.push(R629Jq505Event::S530080Status);
    out.events.push(R629Jq505Event::SprintfPrefix);
    out.events.push(R629Jq505Event::S477380);
    out.events.push(R629Jq505Event::SprintfValue);
    let _ = v10;
    let mut i = 0u32;
    while i < count {
        out.events.push(R629Jq505Event::Loop489410(i));
        out.events.push(R629Jq505Event::Loop489310(i));
        out.events.push(R629Jq505Event::Loop452D30(i));
        if row_ok[i as usize] {
            out.events.push(R629Jq505Event::RowSet(i));
        } else {
            out.events.push(R629Jq505Event::RowDash(i));
        }
        i += 1;
    }
    out.ret = i;
    out
}

// --- sub_51D380 -----------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct R629Jq51State {
    word_82650c: u16,
    word_8264ce: u16,
    word_8264ec: [u16; 8],
    dword_855454: u32,
    dword_855458: u32,
    dword_85545c: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum R629Jq51Event {
    EnterCS855450,
    Call521740,
    Call4FB400(u32),
    LeaveCS855450,
    EnterCS826584,
    Call4FBB50(i32),
    LeaveCS826584,
}

fn r629jq_51d380_model(
    s: &mut R629Jq51State,
    field8: &mut u32,
    case_: u32,
    a3: u32,
    lookup_ret: u32,
    word_ret: i32,
    events: &mut Vec<R629Jq51Event>,
) -> u32 {
    match case_ {
        0 => {
            if s.word_82650c != 0 {
                events.push(R629Jq51Event::EnterCS855450);
                if s.dword_85545c == 0 {
                    events.push(R629Jq51Event::Call521740);
                    s.dword_85545c = lookup_ret;
                    *field8 = lookup_ret;
                    events.push(R629Jq51Event::Call4FB400(R629JQ_51D380_CLEAR_LEN));
                }
                events.push(R629Jq51Event::LeaveCS855450);
            } else {
                s.dword_85545c = *field8;
            }
            s.dword_855454 = 1;
        }
        1 => {
            if s.word_82650c != 0 {
                s.dword_855458 = 1;
            } else {
                s.word_8264ce = R629JQ_51D380_CASE_NEW;
            }
        }
        2 => {
            s.word_8264ce = R629JQ_51D380_CASE_END;
        }
        3 => {
            if s.word_82650c != 0 {
                events.push(R629Jq51Event::EnterCS826584);
                let v8 = word_ret;
                events.push(R629Jq51Event::Call4FBB50(v8));
                if (0..8).contains(&v8) {
                    s.word_8264ec[v8 as usize] = R629JQ_51D380_CASE_CLOSE;
                }
                events.push(R629Jq51Event::LeaveCS826584);
            } else {
                s.word_8264ce = R629JQ_51D380_CASE_CLOSE;
            }
        }
        _ => {}
    }
    a3
}

// --- sub_43B390 -----------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
struct R629Jq43Out {
    v7: u8,
    v11: f32,
    v4: f32,
    v13: f32,
    new_y: f32,
    used_calc: bool,
    probed: bool,
}

fn r629jq_43b390_model(
    a2_y: f32,
    field120: u32,
    has184: bool,
    byte8: u8,
    f196: bool,
    probe_ok: bool,
    probe_val: f32,
    g7c4d60: i32,
    flat_v4: f32,
    calc_v4: f32,
) -> R629Jq43Out {
    let v7 = if has184 { byte8 & 0x1F } else { 1 };
    let v11 = if probe_ok {
        probe_val
    } else if g7c4d60 <= 0 {
        f32::from_bits(R629JQ_43B390_FALLBACK_25_BITS)
    } else {
        f32::from_bits(R629JQ_43B390_FALLBACK_125_BITS)
    };
    let flat = !has184 || f196 || v7 == 0 || v7 == 14;
    let v4 = if flat { flat_v4 } else { calc_v4 };
    let dbl = f64::from_bits(R629JQ_43B390_DBL_592A25_BITS);
    let sum = (v4 as f64) + (v11 as f64) + dbl;
    let v13 = sum as f32;
    let new_y = if a2_y >= v13 { v13 } else { a2_y };
    R629Jq43Out {
        v7,
        v11,
        v4,
        v13,
        new_y,
        used_calc: !flat,
        probed: probe_ok,
    }
}

// --- sub_4302A0 -----------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
struct R629Jq4302Out {
    words: [u32; R629JQ_4302A0_WORDS],
    final_5cf3a8: u32,
    final_5cf3ac: u32,
    a2: u32,
    eax_arg: u32,
    callee_offset: u32,
    events: Vec<&'static str>,
}

#[allow(clippy::too_many_arguments)]
fn r629jq_4302a0_model(
    a2: u32,
    stack: [u32; 4],
    g853b5c: u32,
    g5cf3a8_in: u32,
    g5cf3ac_in: u32,
    art_handle: u32,
    fce_handle: u32,
) -> R629Jq4302Out {
    let mut words = [0u32; R629JQ_4302A0_WORDS];
    words[0] = 0;
    words[1] = g853b5c.wrapping_add(R629JQ_4302A0_ADD_BASE);
    words[2] = 0x3F80_0000; // 1.0
    words[3] = 0;
    words[4] = 0;
    words[5] = 0;
    words[6] = 0x3F80_0000;
    words[7] = 0;
    words[8] = 0;
    words[9] = 0;
    words[10] = 0x3F80_0000;
    words[11] = stack[0];
    words[12] = stack[1];
    words[13] = stack[2];
    let f = f32::from_bits(words[12]) + f32::from_bits(R629JQ_4302A0_FLT_5927A4_BITS);
    words[12] = f.to_bits();
    let mut events = Vec::new();
    let mut final_5cf3a8 = g5cf3a8_in;
    let mut final_5cf3ac = g5cf3ac_in;
    if g5cf3a8_in == 0 {
        events.push("4FC9D0(3)");
        events.push("sprintf(art)");
        events.push("548540(16)");
        events.push("4FC9D0(3)");
        events.push("sprintf(fce)");
        events.push("548540(32)");
        events.push("4EF280");
        events.push("4EF730");
        final_5cf3ac = art_handle;
        final_5cf3a8 = fce_handle;
    }
    words[38] = final_5cf3a8;
    words[17] = words[12];
    events.push("439350");
    R629Jq4302Out {
        words,
        final_5cf3a8,
        final_5cf3ac,
        a2,
        eax_arg: stack[3],
        callee_offset: R629JQ_4302A0_CALLEE_OFF,
        events,
    }
}

// --- sub_47AD00 -----------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct R629Jq47Input {
    w0c: i32,
    w8a: i32,
    w8c: i32,
    w90: i32,
    w86: i32,
    w88: i32,
    w8e: i32,
    w82: i32,
    w84: i32,
    w0a: i32,
    w3: i32,
    w60: i32,
    w64: i32,
    w68: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct R629Jq47Paint {
    color: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct R629Jq47Out {
    v3: i32,
    v4: i32,
    quad: (i32, i32, i32, i32, i32, i32),
    paints: [R629Jq47Paint; 4],
    events: Vec<&'static str>,
}

fn r629jq_47ad00_model(x: &R629Jq47Input) -> R629Jq47Out {
    let v5 = x.w60;
    let v6 = x.w64;
    let v7 = x.w68;
    let hi90 = x.w90 >> 16;
    let mut v4 = (x.w3 >> 16) + (x.w8a >> 16) + (hi90.wrapping_mul(v5) / R629JQ_47AD00_DIV) - 3;
    let mut v3 = (x.w8c >> 16) + (x.w0a >> 16) - 3;
    let h0 = (x.w8e >> 16) + 6;
    let mut events = Vec::new();
    let mut paints = [R629Jq47Paint {
        color: 0,
        x: 0,
        y: 0,
        w: 0,
        h: 0,
    }; 4];
    paints[0] = R629Jq47Paint {
        color: R629JQ_47AD00_COLOR_FILL,
        x: v3 + 1,
        y: v4 + 1,
        w: R629JQ_47AD00_RECT_W,
        h: h0,
    };
    events.push("537950(7F000000)");
    paints[1] = R629Jq47Paint {
        color: R629JQ_47AD00_COLOR_EDGE,
        x: v3,
        y: v4,
        w: R629JQ_47AD00_RECT_W,
        h: h0,
    };
    events.push("537950(FF7F7FFF)");
    let quad = (x.w86 >> 16, x.w88 >> 16, v7, v6, v3, v4);
    events.push("47A650");
    v3 = (x.w84 >> 16) + (x.w0a >> 16) + v3 - 3;
    v4 = (x.w82 >> 16) + v4 + (x.w3 >> 16) - 3;
    paints[2] = R629Jq47Paint {
        color: R629JQ_47AD00_COLOR_FILL,
        x: v3 + 1,
        y: v4 + 1,
        w: R629JQ_47AD00_RECT_W,
        h: R629JQ_47AD00_RECT_H0,
    };
    events.push("537950(7F000000)");
    paints[3] = R629Jq47Paint {
        color: R629JQ_47AD00_COLOR_EDGE,
        x: v3,
        y: v4,
        w: R629JQ_47AD00_RECT_W,
        h: R629JQ_47AD00_RECT_H0,
    };
    events.push("537950(FF7F7FFF)");
    R629Jq47Out {
        v3,
        v4,
        quad,
        paints,
        events,
    }
}

// --- sub_485100 -----------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Default)]
struct R629Jq485Out {
    ret: i32,
    v2: i32,
    table_index: usize,
    buf_a: String,
    buf_b: String,
    buf_c: String,
    buf_d: String,
    events: Vec<&'static str>,
}

#[allow(clippy::too_many_arguments)]
fn r629jq_485100_model(
    pre_ok: bool,
    get_ok: bool,
    f1098: u32,
    f1120: u32,
    f1034: i32,
    f1076: i32,
    table: impl Fn(usize) -> i32,
    c6d80: bool,
    c6e30: bool,
    id_5b7630: u32,
    name_of: impl Fn(u32) -> String,
    radix_of: impl Fn(u32) -> String,
    v14: u32,
    events: &mut Vec<&'static str>,
) -> R629Jq485Out {
    events.push("547DE0");
    if !pre_ok {
        return R629Jq485Out::default();
    }
    events.push("548640");
    if !get_ok {
        return R629Jq485Out::default();
    }
    let index = (R629JQ_485100_TABLE_STRIDE_ROW as usize).wrapping_mul(f1098 as usize)
        + (R629JQ_485100_TABLE_STRIDE_COL as usize).wrapping_mul((f1034 >> 16) as usize);
    let v2 = table(index);
    let mut out = R629Jq485Out {
        v2,
        table_index: index,
        ..Default::default()
    };
    let _ = f1120;
    if (0..=R629JQ_485100_MAX_ID).contains(&v2) && c6d80 && c6e30 {
        events.push("530080(30D)");
        events.push("530080(5B7630)");
        out.buf_a = format!("{}, {}", name_of(id_5b7630), name_of(R629JQ_485100_ID_30D));
        events.push("545E80(726EF0)");
        events.push("530080(v2+12D)");
        out.buf_b = name_of(v2 as u32 + R629JQ_485100_ID_OFFSET);
        events.push("545E80(726F68)");
        events.push("472590");
        out.buf_c = radix_of(v14);
        events.push("545E80(726FE0)");
        events.push("530080(324)");
        out.buf_d = format!("{} {}", name_of(R629JQ_485100_ID_324), f1076 >> 16);
        events.push("545E80(727058)");
    }
    events.push("545B30");
    out.ret = v2;
    out
}

// --- sub_53AE60 -----------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct R629Jq53State {
    idx: u32,
    f110: i32,
    f114: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum R629Jq53Ret {
    Scalar(i32),
    BasePointer,
}

fn r629jq_53ae60_model(s: &mut R629Jq53State, a1: u32, v4: i32) -> R629Jq53Ret {
    if s.idx == 0 {
        return R629Jq53Ret::Scalar(0);
    }
    match a1 {
        R629JQ_53AE60_CASE_ZERO => {
            s.f110 = 0;
            s.f114 = 0;
        }
        R629JQ_53AE60_CASE_SUB1 => {
            s.f110 = s.f110.wrapping_sub(1);
            s.f114 = 0;
        }
        R629JQ_53AE60_CASE_SUB8 => {
            s.f110 = s.f110.wrapping_sub(8);
            s.f114 = 0;
        }
        R629JQ_53AE60_CASE_LOAD => {
            s.f110 = v4;
            s.f114 = 0;
        }
        R629JQ_53AE60_CASE_ADD1 => {
            s.f110 = s.f110.wrapping_add(1);
            s.f114 = 0;
        }
        R629JQ_53AE60_CASE_ADD8 => {
            s.f110 = s.f110.wrapping_add(8);
            s.f114 = 0;
        }
        _ => {}
    }
    if s.f110 >= 0 {
        if s.f110 > v4 {
            s.f110 = v4;
            R629Jq53Ret::Scalar(v4)
        } else {
            R629Jq53Ret::Scalar(s.f110)
        }
    } else {
        s.f110 = 0;
        R629Jq53Ret::BasePointer
    }
}

// --- sub_56C230 -----------------------------------------------------------------

fn r629jq_56be80(a1: u32) -> i32 {
    if a1 < 0x78 {
        if a1 < 0x42 {
            if a1 >= 0x40 {
                return i32::from(a1 > 0x40);
            }
            return -1;
        }
        if a1 <= 0x42 {
            return 7;
        }
        if a1 > 0x43 {
            if a1 == 109 {
                return 6;
            }
            return -1;
        }
        return 4;
    }
    if a1 <= 0x78 {
        return 3;
    }
    if a1 < 0x7D {
        if a1 >= 0x7A {
            if a1 <= 0x7A {
                return 0;
            }
            if a1 == 123 {
                return 1;
            }
        }
        return -1;
    }
    if a1 <= 0x7D {
        return 5;
    }
    if a1 > 0x7E {
        if a1 == 127 {
            return 4;
        }
        return -1;
    }
    return 2;
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
struct R629Jq56Out {
    ret: u32,
    v16: u8,
    v11: u8,
    v15: u32,
    dispatched: Option<&'static str>,
    events: Vec<&'static str>,
}

#[allow(clippy::too_many_arguments)]
fn r629jq_56c230_model(
    a1_low: u8,
    a2: u32,
    a3: u32,
    key_of: impl Fn(u32) -> i32,
    key_at: impl Fn(usize) -> u8,
    class_of: impl Fn(u8) -> u8,
    d8c: &[u32],
    e8c: &[u32],
    v13: u32,
) -> R629Jq56Out {
    let mut out = R629Jq56Out::default();
    let k1 = key_of(a1_low as u32);
    let k2 = key_of(a2);
    if k1 < 0 || k2 < 0 {
        return out;
    }
    let idx = (k1 as usize) * 8 + k2 as usize;
    let v16 = key_at(idx);
    out.v16 = v16;
    if a2 != v16 as u32 {
        return out;
    }
    let ptr = if a3 != 0 {
        d8c.get(idx).copied().unwrap_or(0)
    } else {
        e8c.get(idx).copied().unwrap_or(0)
    };
    out.ret = ptr;
    let v11 = class_of(v16 & 0x7F);
    let c_first = class_of(a1_low & 0x7F);
    out.v11 = v11;
    if c_first > 8 {
        return out;
    }
    if v11 <= 8 {
        return out;
    }
    let _ = v13;
    out.v15 = 1u32 << (c_first & 31);
    out.events.push("56BEE0");
    let dispatch = if a3 == 0 {
        if a2 == R629JQ_56C230_KEY_6D {
            "56B8C0"
        } else if v11 == R629JQ_56C230_CLASS_15 {
            "56B760"
        } else if v11 == R629JQ_56C230_CLASS_16 {
            "56B860"
        } else {
            return out;
        }
    } else if a2 == R629JQ_56C230_KEY_6D {
        "56B8C0"
    } else if v11 == R629JQ_56C230_CLASS_15 {
        "56B700"
    } else if v11 == R629JQ_56C230_CLASS_16 {
        "56B800"
    } else {
        return out;
    };
    out.dispatched = Some(dispatch);
    out.events.push(dispatch);
    out
}

// --- sub_437D00 -----------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct R629Jq437In {
    v11: i32,
    v7: i32,
    v8: i32,
    word0e: u16,
    word0c: u16,
    v10: i32,
    g7c4cf4: u32,
    g686378: u32,
    g5aef44: u32,
    g655b94_deref: u32,
    rand: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct R629Jq437Call {
    mode: u32,
    ebx: u32,
    ecx: u32,
    edx: u16,
    v13: i32,
    v15: i32,
    arg: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct R629Jq437Out {
    v12: i32,
    v13: i32,
    v16: i32,
    v15: i32,
    v10: i32,
    call: Option<R629Jq437Call>,
    new_5aef44: Option<u32>,
}

fn r629jq_437d00_model(x: &R629Jq437In, luma: impl Fn(i32, i32) -> i32) -> R629Jq437Out {
    let shifted = x.v11 >> 12;
    let v12 = shifted.wrapping_mul(shifted) >> R629JQ_437D00_SHIFT;
    let v13 = if v12 != 0 {
        let q = R629JQ_437D00_SCALE / v12;
        if q >= R629JQ_437D00_MAX {
            R629JQ_437D00_MAX
        } else {
            q
        }
    } else {
        R629JQ_437D00_MAX
    };
    let mut v16 = x.v7 / 1024 + R629JQ_437D00_BIAS;
    if x.g7c4cf4 != 0 {
        v16 = R629JQ_437D00_MAX - v16;
    }
    let v15 = luma(v16, x.v8);
    let mut out = R629Jq437Out {
        v12,
        v13,
        v16,
        v15,
        v10: x.v10,
        call: None,
        new_5aef44: None,
    };
    let arg = x.g655b94_deref.wrapping_sub(R629JQ_437D00_STACK_SUB);
    if x.word0e == R629JQ_437D00_CASE_NEW {
        if ((x.g686378 & R629JQ_437D00_GATE_MASK) >> R629JQ_437D00_GATE_SHIFT) == x.g5aef44 {
            out.call = Some(R629Jq437Call {
                mode: R629JQ_437D00_MODE_A,
                ebx: R629JQ_437D00_EBX,
                ecx: R629JQ_437D00_ECX,
                edx: x.word0c,
                v13,
                v15,
                arg,
            });
            out.new_5aef44 = Some(x.rand & 7);
        }
    } else if x.v10 == 0 {
        out.v10 = 1;
        out.call = Some(R629Jq437Call {
            mode: R629JQ_437D00_MODE_B,
            ebx: R629JQ_437D00_EBX,
            ecx: R629JQ_437D00_ECX,
            edx: x.word0c,
            v13,
            v15,
            arg,
        });
    }
    out
}

fn _r629jq_use_fmt<T: fmt::Debug>(_x: &T) {}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        R629JQ_U32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing obs {}", label))
            .vals
    }

    fn active_mask(i: usize) -> [bool; 32] {
        let mut m = [false; 32];
        for &e in R629JQ_5657C8_ACTIVE[i] {
            m[e as usize] = true;
        }
        m
    }

    #[test]
    fn r629jq_code_pins_total() {
        assert_eq!(R629JQ_FUNCS.len(), 12);
        assert_eq!(R629JQ_PIN_DUMPS_AGREE, 7);
        assert_eq!(R629JQ_TOTAL_BYTES, 4392);
        let mut total = 0u32;
        for f in R629JQ_FUNCS.iter() {
            assert!(f.size >= 362 && f.size <= 370, "{} size", f.name);
            assert_eq!(f.sha256.len(), 64, "{} sha", f.name);
            assert!(f.test.starts_with("r629jq_"), "{} test", f.name);
            total += u32::from(f.size);
        }
        assert_eq!(total, R629JQ_TOTAL_BYTES);
        // sha256 / fnv64 of the first dump are the pinned constants in R629JQ_FUNCS.
        assert_eq!(
            R629JQ_FUNCS[0].sha256,
            "968ef53f9594630689a089a2a773f7e30f8c1aae12a1442392f43f98abf1b1c1"
        );
        assert_eq!(R629JQ_FUNCS[0].fnv64, 0xE03C_8A59_8CB8_00FE);
        assert_eq!(
            R629JQ_FUNCS[11].sha256,
            "08f0ce727c2bececc768d9051da745968aec470384229d46f67ebce1f4cc527a"
        );
        assert_eq!(R629JQ_FUNCS[11].fnv64, 0x489C_E3E1_B8A3_1EE6);
        assert_eq!(R629JQ_5657C8_ACTIVE[5], &[1, 16]);
        assert_eq!(R629JQ_5657C8_ACTIVE[6], &[0, 13]);
    }

    #[test]
    fn r629jq_5657c8_scan_state_machine() {
        assert_eq!(obs("5657C8.9F55A0"), [0x009F_0420; 7]);
        assert_eq!(obs("5657C8.9F55A4"), [0x009F_0C28; 7]);
        assert_eq!(obs("5657C8.9F55A8"), [0x009F_4D90; 7]);
        assert_eq!(obs("5657C8.9F034F"), [0x0004_0000; 7]);
        assert_eq!(obs("5657C8.9F035C")[5], 0);
        assert_eq!(obs("5657C8.9F035C")[0], 0x0054_B4AC);
        assert_eq!(obs("5657C8.9F0360")[5], 0);
        assert_eq!(obs("5657C8.9F0360")[0], 0x0054_B4F4);
        assert_eq!(R629JQ_5657C8_STRIDE, 0xDE4);
        assert_eq!(889 * 4, 0xDE4);
        // byte 0x9F0352 is the top byte of the misaligned dword at 0x9F034F.
        assert_eq!((obs("5657C8.9F034F")[0] >> 24) & 0xFF, 0);
        let shift = (obs("5657C8.9F034F")[0] >> 24) & 0xFF;
        let table_ptr = obs("5657C8.9F55A0")[0];
        let arg3_ptr = obs("5657C8.9F55A4")[0].wrapping_add(16);
        let v9 = obs("5657C8.9F55A8")[0];
        assert_eq!(arg3_ptr, 0x009F_0C38);
        for (i, &list) in R629JQ_5657C8_ACTIVE.iter().enumerate() {
            let mask = active_mask(i);
            assert_eq!(mask.iter().filter(|&&b| b).count(), list.len());
            assert_eq!(list[0] as usize, mask.iter().position(|&b| b).unwrap());
            let first = list[0] as usize;
            let has360 = obs("5657C8.9F0360")[i] != 0;
            let has_hook = obs("5657C8.9F035C")[i] != 0;
            // size_of == a2 at the first active entry -> immediate finalization.
            let mut ev = Vec::new();
            let ret = r629jq_5657c8_model(
                &mask,
                0x1_0000,
                0x1122_3344,
                shift,
                |_, a2| a2,
                |_| 1,
                table_ptr,
                arg3_ptr,
                v9,
                has360,
                has_hook,
                &mut ev,
            );
            assert_eq!(ret, 0x2_0000);
            assert!(!ev
                .iter()
                .any(|e| matches!(e, R629Jq5657Event::Handler { .. })));
            assert_eq!(ev.len(), if has360 { 3 } else { 2 });
            // The first active entry yields delta=1 and a positive handler: callbacks run,
            // then the next active entry (size==a2) stops the loop.
            let mut ev = Vec::new();
            let ret = r629jq_5657c8_model(
                &mask,
                0x1_0000,
                0x1122_3344,
                shift,
                |idx, a2| if idx == first { a2 - 1 } else { a2 },
                |_| 1,
                table_ptr,
                arg3_ptr,
                v9,
                has360,
                has_hook,
                &mut ev,
            );
            assert_eq!(ret, 0x2_0000);
            assert_eq!(
                ev[0],
                R629Jq5657Event::Call877 {
                    idx: first as u32,
                    delta: 1
                }
            );
            assert_eq!(
                ev[1],
                R629Jq5657Event::Handler {
                    idx: first as u32,
                    ret: 1
                }
            );
            assert_eq!(
                ev[2],
                R629Jq5657Event::Call878 {
                    idx: first as u32,
                    delta: 1,
                    arg3: 0x009F_0C38
                }
            );
            let want_off = 0x009F_0420u32 + 4 * ((0x1_0000u32 - 1) << shift);
            assert_eq!(
                ev[3],
                R629Jq5657Event::Call880 {
                    idx: first as u32,
                    delta: 1,
                    v9,
                    table_off: want_off
                }
            );
            assert_eq!(
                has_hook,
                ev.contains(&R629Jq5657Event::Hook {
                    v11: 0xFFFF,
                    delta: 1
                })
            );
            // negative handler: log 5656D4, skip 878/880, continue to the next active entry.
            let mut ev = Vec::new();
            r629jq_5657c8_model(
                &mask,
                0x1_0000,
                0,
                shift,
                |idx, a2| if idx == first { a2 - 7 } else { a2 },
                |_| -4,
                table_ptr,
                arg3_ptr,
                v9,
                false,
                false,
                &mut ev,
            );
            assert_eq!(
                ev[0],
                R629Jq5657Event::Call877 {
                    idx: first as u32,
                    delta: 7
                }
            );
            assert_eq!(
                ev[1],
                R629Jq5657Event::Handler {
                    idx: first as u32,
                    ret: -4
                }
            );
            assert_eq!(
                ev[2],
                R629Jq5657Event::Negative {
                    idx: first as u32,
                    code: -4
                }
            );
            assert!(!ev
                .iter()
                .any(|e| matches!(e, R629Jq5657Event::Call878 { .. })));
            // zero-return handler: neither negative call nor positive callbacks.
            let mut ev = Vec::new();
            r629jq_5657c8_model(
                &mask,
                0x1_0000,
                0,
                shift,
                |idx, a2| if idx == first { a2 - 1 } else { a2 },
                |_| 0,
                table_ptr,
                arg3_ptr,
                v9,
                false,
                false,
                &mut ev,
            );
            assert_eq!(ev.len(), 4); // 877, handler, final418, final354
            assert_eq!(
                ev[2],
                R629Jq5657Event::Final418 {
                    a2: 0x1_0000,
                    table: table_ptr,
                    a1: 0
                }
            );
            assert_eq!(ev[3], R629Jq5657Event::Final354 { n: 0x2_0000 });
        }
        // all-inactive table: finalization only.
        let mut ev = Vec::new();
        let ret = r629jq_5657c8_model(
            &[false; 32],
            3,
            0,
            0,
            |_, a2| a2,
            |_| 1,
            table_ptr,
            arg3_ptr,
            v9,
            true,
            true,
            &mut ev,
        );
        assert_eq!(ret, 6);
        assert_eq!(
            ev,
            vec![
                R629Jq5657Event::Final360 { table: table_ptr },
                R629Jq5657Event::Final418 {
                    a2: 3,
                    table: table_ptr,
                    a1: 0
                },
                R629Jq5657Event::Final354 { n: 6 }
            ]
        );
    }

    #[test]
    fn r629jq_479cf0_key_map() {
        assert_eq!(R629JQ_479CF0_FMT, b"%c\0");
        assert_eq!(R629JQ_479CF0_MAP.len(), 15);
        let mut keys = [false; 0x10000];
        for &(key, id) in R629JQ_479CF0_MAP.iter() {
            assert!(!keys[key as usize]);
            keys[key as usize] = true;
            assert!(id >= 591 && id <= 624);
            let a1 = 0xAB00_0000u32 | ((key as u32) << 8) | 0x5A;
            let out = r629jq_479cf0_model(
                a1,
                |asked| {
                    assert_eq!(asked, id);
                    let mut v = format!("#{}", asked).into_bytes();
                    v.push(0);
                    v
                },
                |_| b'?',
            );
            let want = format!("#{}\0", id).into_bytes();
            assert_eq!(out, R629Jq479Out::Text(want), "key {:#x} id {}", key, id);
        }
        // The 0x4C entry is special-cased first in the switch and maps to 591.
        assert_eq!(r629jq_479cf0_id(0x4C), 591);
        assert_eq!(r629jq_479cf0_id(0x39), 611);
        assert_eq!(r629jq_479cf0_id(0x0F), 624);
        assert_eq!(r629jq_479cf0_id(0x1234), 0);
        // unknown key: fallback uses HIBYTE(a1) through sub_478DB0 and sprintf("%c").
        let out = r629jq_479cf0_model(
            0xAB00_1234,
            |_| panic!("must not lookup"),
            |hb| {
                assert_eq!(hb, 0xAB);
                b'Z'
            },
        );
        assert_eq!(out, R629Jq479Out::Char(b'Z'));
        // copy loop stops at the first NUL and includes it in the output.
        let out = r629jq_479cf0_model(
            0x0000_3900,
            |id| {
                assert_eq!(id, 611);
                b"AB\0CD".to_vec()
            },
            |_| b'?',
        );
        assert_eq!(out, R629Jq479Out::Text(b"AB\0".to_vec()));
    }

    #[test]
    fn r629jq_54e920_window_layout() {
        assert_eq!(R629JQ_54E920_TITLE, b"Need For Speed 4: High Stakes\0");
        assert_eq!(obs("54E920.5C434C"), [0x1000_0000; 7]);
        assert_eq!(obs("54E920.5C3934"), [1, 1, 1, 1, 1, 5, 1]);
        assert_eq!(obs("54E920.5C4360"), [0x005B_D084; 7]);
        assert_eq!(obs("54E920.9ED648"), [0x0040_0000; 7]);
        assert_eq!(obs("54E920.5C3ACC"), [0; 7]);
        assert!(R629JQ_54E920_FULLSCREEN_EX == 8);
        assert_eq!(R629JQ_54E920_EX_BASE, 0x40000);
        assert_eq!(R629JQ_54E920_EX_OTHER, 262400);
        assert_eq!(0x1000_0000u32 | R629JQ_54E920_STYLE_CF, 0x10CF_0000);
        assert_eq!(
            0x1000_0000u32 | R629JQ_54E920_STYLE_LOGGED | R629JQ_54E920_STYLE_CA,
            0x10CA_0000
        );
        assert_eq!(0x1000_0000u32 | R629JQ_54E920_STYLE_FS, 0x9000_0000);
        // All dumped mode flags have bit 0x20 clear, so the windowed dumps take 0x10CA0000.
        for i in 0..7 {
            assert_eq!(obs("54E920.5C3934")[i] & R629JQ_54E920_MODE20_BIT, 0);
        }
        // fullscreen: zeroed x/y, ex=8, style=0x90000000, client size = GetSystemMetrics(0/1).
        let fs = r629jq_54e920_model(
            true,
            false,
            false,
            800,
            600,
            0,
            0,
            1920,
            1080,
            |_, _, _| panic!("no AdjustWindowRect in fullscreen"),
            true,
        );
        assert_eq!((fs.x, fs.y, fs.w, fs.h), (0, 0, 1920, 1080));
        assert_eq!((fs.ex_style, fs.style), (8, 0x9000_0000));
        assert_eq!(fs.metrics, Some((1920, 1080)));
        assert!(fs.success && fs.show_cursor_called && fs.hide_cursor && fs.cleared_5c3acc);
        // failed CreateWindowExA does not touch cursor state / 5C3ACC.
        let bad = r629jq_54e920_model(
            true,
            false,
            false,
            800,
            600,
            0,
            0,
            1920,
            1080,
            |_, _, _| {},
            false,
        );
        assert!(!bad.success && !bad.show_cursor_called && !bad.hide_cursor && !bad.cleared_5c3acc);
        // windowed mode-0x20:
        let adj = |r: &mut R629Jq54Rect, style: u32, menu: bool| {
            assert_eq!(style, 0x10CF_0000);
            assert!(!menu);
            r.left -= 8;
            r.right += 8;
            r.top -= 31;
            r.bottom += 8;
        };
        let w20 = r629jq_54e920_model(false, true, false, 800, 600, 0, 0, 0, 0, adj, true);
        assert_eq!((w20.ex_style, w20.style), (0x40000, 0x10CF_0000));
        assert_eq!((w20.x, w20.y, w20.w, w20.h), (-8200, -8223, 816, 639));
        // saved window position: rect starts at (100,50).
        let saved = r629jq_54e920_model(false, true, true, 800, 600, 100, 50, 0, 0, adj, true);
        assert_eq!((saved.x, saved.y, saved.w, saved.h), (92, 19, 816, 639));
        // default windowed, no adjustment: rect stays at -8192 and client size passes through.
        let wd = r629jq_54e920_model(
            false,
            false,
            false,
            800,
            600,
            0,
            0,
            0,
            0,
            |_, _, _| {},
            true,
        );
        assert_eq!((wd.ex_style, wd.style), (0x40100, 0x10CA_0000));
        assert_eq!((wd.x, wd.y, wd.w, wd.h), (-8192, -8192, 800, 600));
        assert_eq!(wd.metrics, None);
        assert!(!wd.hide_cursor);
        let wd_saved = r629jq_54e920_model(
            false,
            false,
            true,
            800,
            600,
            100,
            50,
            0,
            0,
            |_, _, _| {},
            true,
        );
        assert_eq!((wd_saved.x, wd_saved.y), (100, 50));
    }

    #[test]
    fn r629jq_505c00_row_list() {
        assert_eq!(R629JQ_505C00_STATUS, b"Status: Eligible\0");
        assert_eq!(R629JQ_505C00_FMT_PREFIX, b"%s: \0");
        assert_eq!(R629JQ_505C00_FMT_PLAIN, b"%s\0");
        assert_eq!(R629JQ_505C00_DASH, b"-\0");
        assert_eq!(obs("505C00.7C4CE0"), [1; 7]);
        assert_eq!(obs("505C00.7C4B80"), [1; 7]);
        assert_eq!(obs("505C00.5BEB54"), [0x005B_E9C8; 7]);
        assert_eq!(R629JQ_505C00_STATUS_EA, 0x0082_8830);
        assert_eq!(R629JQ_505C00_STR_OFFSET, 0x1CB);
        assert_eq!(R629JQ_505C00_TAG, 0x38F);
        // 451120 returns 0: no list rendering at all.
        let o = r629jq_505c00_model(false, 3, 1, &[true, true, true]);
        assert_eq!(o.ret, 0);
        assert_eq!(
            o.events,
            vec![
                R629Jq505Event::S488FB0,
                R629Jq505Event::StoreStatusPtr,
                R629Jq505Event::S451120
            ]
        );
        // zero rows: setup runs, loop does not, result is 0.
        let o = r629jq_505c00_model(true, 0, 1, &[]);
        assert_eq!(o.ret, 0);
        assert_eq!(o.events.len(), 12);
        assert_eq!(o.events[11], R629Jq505Event::SprintfValue);
        // mixed rows: each row gets 489410, 489310, 452D30 then 489360 or the dash branch.
        let rows = [true, false, true];
        let o = r629jq_505c00_model(true, 3, 1, &rows);
        assert_eq!(o.ret, 3);
        for i in 0..3u32 {
            let base = 12 + (i as usize) * 4;
            assert_eq!(o.events[base], R629Jq505Event::Loop489410(i));
            assert_eq!(o.events[base + 1], R629Jq505Event::Loop489310(i));
            assert_eq!(o.events[base + 2], R629Jq505Event::Loop452D30(i));
            let want = if rows[i as usize] {
                R629Jq505Event::RowSet(i)
            } else {
                R629Jq505Event::RowDash(i)
            };
            assert_eq!(o.events[base + 3], want);
        }
        assert_eq!(o.events.len(), 12 + 12);
        // count comes from v8[3]; callback/row_ok length must match the count.
        let all = [true; 5];
        let o = r629jq_505c00_model(true, 5, 0, &all);
        assert_eq!(o.ret, 5);
        assert_eq!(o.events.len(), 12 + 20);
    }

    #[test]
    fn r629jq_51d380_event_switch() {
        assert_eq!(obs("51D380.82650C"), [1; 7]);
        assert_eq!(obs("51D380.8264CE"), [0; 7]);
        assert_eq!(obs("51D380.855454"), [0; 7]);
        assert_eq!(obs("51D380.855458"), [0; 7]);
        assert_eq!(obs("51D380.85545C"), [0; 7]);
        assert_eq!(obs("51D380.855450")[0], 0x00B4_0D00);
        assert_eq!(obs("51D380.855450")[5], 0);
        assert_eq!(R629JQ_51D380_CASE_NEW, 9);
        assert_eq!(R629JQ_51D380_CASE_END, 10);
        assert_eq!(R629JQ_51D380_CASE_CLOSE, 11);
        let dump_state = R629Jq51State {
            word_82650c: 1,
            ..Default::default()
        };
        // case 0 first hit: CS, 521740 (return 0x1234), store into [a2+8] and 85545C, 4FB400(...,0xC).
        let mut s = dump_state;
        let mut f8 = 0u32;
        let mut ev = Vec::new();
        assert_eq!(
            r629jq_51d380_model(&mut s, &mut f8, 0, 0xABC, 0x1234, 0, &mut ev),
            0xABC
        );
        assert_eq!(s.dword_85545c, 0x1234);
        assert_eq!(f8, 0x1234);
        assert_eq!(s.dword_855454, 1);
        assert_eq!(
            ev,
            vec![
                R629Jq51Event::EnterCS855450,
                R629Jq51Event::Call521740,
                R629Jq51Event::Call4FB400(0xC),
                R629Jq51Event::LeaveCS855450
            ]
        );
        // case 0 second hit: 85545C != 0 so only the tail copy 85545C = dword[a2+8], no CS calls.
        let mut ev = Vec::new();
        let mut f8b = 0x99u32;
        assert_eq!(
            r629jq_51d380_model(&mut s, &mut f8b, 0, 7, 0xDEAD, 0, &mut ev),
            7
        );
        assert_eq!(s.dword_85545c, 0x1234); // non-zero 85545C is left untouched
        assert_eq!(f8b, 0x99);
        assert_eq!(s.dword_855454, 1);
        assert_eq!(
            ev,
            vec![R629Jq51Event::EnterCS855450, R629Jq51Event::LeaveCS855450]
        );
        // case 0 with word82650C==0: no lock, 85545C = dword[a2+8].
        let mut s0 = R629Jq51State::default();
        let mut f8c = 0x55u32;
        let mut ev = Vec::new();
        r629jq_51d380_model(&mut s0, &mut f8c, 0, 1, 0x1234, 0, &mut ev);
        assert_eq!(s0.dword_85545c, 0x55);
        assert_eq!(s0.dword_855454, 1);
        assert!(ev.is_empty());
        // case 1: word82650C gates 855458 vs word 8264CE=9.
        let mut s = dump_state;
        let mut f8 = 0;
        let mut ev = Vec::new();
        r629jq_51d380_model(&mut s, &mut f8, 1, 3, 0, 0, &mut ev);
        assert_eq!((s.dword_855458, s.word_8264ce), (1, 0));
        let mut s = R629Jq51State::default();
        r629jq_51d380_model(&mut s, &mut f8, 1, 3, 0, 0, &mut ev);
        assert_eq!((s.dword_855458, s.word_8264ce), (0, 9));
        // case 2: word 8264CE=10, unconditional.
        let mut s = dump_state;
        assert_eq!(
            r629jq_51d380_model(&mut s, &mut f8, 2, 0x33, 0, 0, &mut ev),
            0x33
        );
        assert_eq!(s.word_8264ce, 10);
        // case 3: 0 <= v8 < 8 sets word_8264EC[v8]=11; negatives and 8 are ignored.
        let mut s = dump_state;
        let mut ev = Vec::new();
        assert_eq!(
            r629jq_51d380_model(&mut s, &mut f8, 3, 0x44, 0, 3, &mut ev),
            0x44
        );
        assert_eq!(s.word_8264ec[3], 11);
        assert_eq!(s.word_8264ce, 0);
        assert_eq!(
            ev,
            vec![
                R629Jq51Event::EnterCS826584,
                R629Jq51Event::Call4FBB50(3),
                R629Jq51Event::LeaveCS826584
            ]
        );
        for &bad in &[-1i32, 8, 100] {
            let mut s = dump_state;
            let mut ev = Vec::new();
            r629jq_51d380_model(&mut s, &mut f8, 3, 0, 0, bad, &mut ev);
            assert!(s.word_8264ec.iter().all(|&w| w == 0), "bad v8 {}", bad);
            assert_eq!(s.word_8264ce, 0);
            assert_eq!(ev.len(), 3);
        }
        // case 3 with word82650C==0: 8264CE=11 directly.
        let mut s = R629Jq51State::default();
        r629jq_51d380_model(&mut s, &mut f8, 3, 0, 0, 1, &mut ev);
        assert_eq!(s.word_8264ce, 11);
        assert!(s.word_8264ec.iter().all(|&w| w == 0));
        // out-of-range cases fall to the default and return a3 unchanged.
        for &case_ in &[4u32, 0xFFFF_FFFF] {
            let mut s = dump_state;
            let mut f8d = 0u32;
            let mut ev = Vec::new();
            let before = s;
            assert_eq!(
                r629jq_51d380_model(&mut s, &mut f8d, case_, 0xFACE, 0x1234, 1, &mut ev),
                0xFACE
            );
            assert_eq!(s, before);
            assert_eq!(f8d, 0);
            assert!(ev.is_empty());
        }
    }

    #[test]
    fn r629jq_43b390_height_update() {
        assert_eq!(obs("43B390.7C4D60"), [0; 7]);
        assert_eq!(obs("43B390.65A9CC")[0], 0x05BA_DA50);
        assert_eq!(obs("43B390.65A9CC")[5], 0);
        assert_eq!(obs("43B390.64F1A4")[0], 0x05C3_702C);
        assert_eq!(obs("43B390.64F1A4")[5], 0);
        assert_eq!(R629JQ_43B390_DBL_592A25_BITS, 0xBFF8_0000_0000_0000);
        assert_eq!(f64::from_bits(R629JQ_43B390_DBL_592A25_BITS), -1.5);
        assert_eq!(f32::from_bits(R629JQ_43B390_FALLBACK_25_BITS), 25.0);
        assert_eq!(f32::from_bits(R629JQ_43B390_FALLBACK_125_BITS), 125.0);
        assert_eq!(84, 21 * 4);
        // probe true -> table value, regardless of 7C4D60.
        let o = r629jq_43b390_model(100.0, 2, false, 0, false, true, 12.5, 1, 2.0, 99.0);
        assert_eq!((o.v11, o.v4, o.v13, o.new_y), (12.5, 2.0, 13.0, 13.0));
        assert!(o.probed && !o.used_calc);
        // probe false + 7C4D60<=0 -> 25.0 (all dumps hold 0); >0 -> 125.0.
        let o = r629jq_43b390_model(30.0, 0, false, 0, false, false, 0.0, 0, 2.0, 0.0);
        assert_eq!((o.v11, o.v4, o.v13, o.new_y), (25.0, 2.0, 25.5, 25.5));
        let o = r629jq_43b390_model(30.0, 0, false, 0, false, false, 0.0, 1, 2.0, 0.0);
        assert_eq!((o.v11, o.v13), (125.0, 125.5));
        // clamp: smaller existing a2[1] is kept; equal/larger takes v13.
        let o = r629jq_43b390_model(20.0, 0, false, 0, false, false, 0.0, 0, 2.0, 0.0);
        assert_eq!(o.new_y, 20.0);
        let o = r629jq_43b390_model(25.5, 0, false, 0, false, false, 0.0, 0, 2.0, 0.0);
        assert_eq!(o.new_y, 25.5);
        // flat-table path conditions: no object, mode 0, mode 14, or field196 != 0.
        let flat = |has184, b8, f196| {
            r629jq_43b390_model(100.0, 0, has184, b8, f196, false, 0.0, 0, 3.0, 8.0)
        };
        assert_eq!(flat(false, 0, false).v4, 3.0);
        assert!(!flat(false, 0, false).used_calc);
        assert_eq!(flat(true, 0, false).v4, 3.0);
        assert_eq!(flat(true, 14, false).v4, 3.0);
        assert_eq!(flat(true, 0xE2, false).v7, 2);
        // byte8 is masked by 0x1F before the 0/14 checks.
        assert_eq!(flat(true, 0xE2, false).v4, 8.0);
        assert!(flat(true, 0xE2, false).used_calc);
        assert_eq!(flat(true, 0xE0, false).v7, 0);
        assert_eq!(flat(true, 0xE0, false).v4, 3.0);
        assert_eq!(flat(true, 3, true).v4, 3.0);
        assert!(flat(true, 3, false).used_calc);
        assert_eq!(flat(true, 0xEE, false).v7, 14);
        assert_eq!(flat(true, 0xEE, false).v4, 3.0);
        // calc branch: v4 = calc_v4, v13 still adds v11 and -1.5.
        let o = r629jq_43b390_model(100.0, 5, true, 3, false, false, 0.0, 0, 3.0, 8.0);
        assert_eq!((o.v4, o.v13, o.new_y), (8.0, 31.5, 31.5));
    }

    #[test]
    fn r629jq_4302a0_flare_init() {
        assert_eq!(R629JQ_4302A0_FA_FMT, b"%sflare.art\0");
        assert_eq!(R629JQ_4302A0_FC_FMT, b"%sflare.fce\0");
        assert_eq!(R629JQ_4302A0_ADD_BASE, 100_000);
        assert_eq!(f32::from_bits(R629JQ_4302A0_FLT_5927A4_BITS), 0.2);
        assert_eq!(obs("4302A0.5CF3A8"), [0; 7]);
        assert_eq!(obs("4302A0.5CF3AC"), [0; 7]);
        assert_eq!(obs("4302A0.5927A4"), [0x3E4C_CCCD; 7]);
        let g853b5c = obs("4302A0.853B5C");
        assert_eq!(g853b5c, [559, 466, 468, 669, 674, 0, 470]);
        let stack = [0x1111u32, 0x4000_0000, 0x3333, 0x4444];
        // a4 bits 0x40000000 = 2.0f; +0.2f stored back into [0x30] and copied to [0x44].
        let want_f = 2.0f32 + 0.2f32;
        for i in 0..7 {
            let o = r629jq_4302a0_model(0xA2, stack, g853b5c[i], 0, 0, 0xAAAA, 0xBBBB);
            assert_eq!(o.words[0], 0);
            assert_eq!(o.words[1], g853b5c[i] + 100_000);
            assert_eq!(o.words[2], 0x3F80_0000);
            assert_eq!(o.words[3], 0);
            assert_eq!(o.words[4], 0);
            assert_eq!(o.words[5], 0);
            assert_eq!(o.words[6], 0x3F80_0000);
            assert_eq!(o.words[7], 0);
            assert_eq!(o.words[8], 0);
            assert_eq!(o.words[9], 0);
            assert_eq!(o.words[10], 0x3F80_0000);
            assert_eq!(o.words[11], stack[0]);
            assert_eq!(o.words[12], want_f.to_bits());
            assert_eq!(o.words[13], stack[2]);
            assert_eq!(o.words[17], o.words[12]);
            assert_eq!(o.words[38], 0xBBBB);
            assert_eq!((o.final_5cf3a8, o.final_5cf3ac), (0xBBBB, 0xAAAA));
            assert_eq!(
                o.events,
                vec![
                    "4FC9D0(3)",
                    "sprintf(art)",
                    "548540(16)",
                    "4FC9D0(3)",
                    "sprintf(fce)",
                    "548540(32)",
                    "4EF280",
                    "4EF730",
                    "439350"
                ]
            );
            assert_eq!((o.a2, o.eax_arg, o.callee_offset), (0xA2, 0x4444, 0x48));
        }
        // Already loaded: no lazy calls, handle copied to [0x98] and 5CF3AC untouched.
        let o = r629jq_4302a0_model(0, stack, 559, 0x7777, 0x8888, 0xAAAA, 0xBBBB);
        assert_eq!(o.words[38], 0x7777);
        assert_eq!((o.final_5cf3a8, o.final_5cf3ac), (0x7777, 0x8888));
        assert_eq!(o.events, vec!["439350"]);
        // a4 = 0 -> 0 + 0.2f.
        let z = r629jq_4302a0_model(0, [1, 0, 2, 3], 0, 1, 2, 0, 0);
        assert_eq!(z.words[12], (0.2f32).to_bits());
        assert_eq!(z.words[12], 0x3E4C_CCCD);
    }

    #[test]
    fn r629jq_47ad00_two_pass_rects() {
        assert_eq!(R629JQ_47AD00_COLOR_FILL, 2_130_706_432);
        assert_eq!(R629JQ_47AD00_COLOR_EDGE as i32, -8_421_377);
        assert_eq!(R629JQ_47AD00_DIV, 255);
        let base = R629Jq47Input {
            w0c: 5 << 16,
            w8a: 2 << 16,
            w8c: 2 << 16,
            w90: 255 << 16,
            w86: 7 << 16,
            w88: 8 << 16,
            w8e: 3 << 16,
            w82: 4 << 16,
            w84: 6 << 16,
            w0a: 1 << 16,
            w3: 5 << 16,
            w60: 51,
            w64: 0x1122,
            w68: 0x3344,
        };
        let o = r629jq_47ad00_model(&base);
        assert_eq!((o.quad), (7, 8, 0x3344, 0x1122, 0, 55));
        assert_eq!(
            o.paints[0],
            R629Jq47Paint {
                color: 0x7F00_0000,
                x: 1,
                y: 56,
                w: 6,
                h: 9
            }
        );
        assert_eq!(
            o.paints[1],
            R629Jq47Paint {
                color: 0xFF7F_7FFF,
                x: 0,
                y: 55,
                w: 6,
                h: 9
            }
        );
        assert_eq!(
            o.paints[2],
            R629Jq47Paint {
                color: 0x7F00_0000,
                x: 5,
                y: 62,
                w: 6,
                h: 6
            }
        );
        assert_eq!(
            o.paints[3],
            R629Jq47Paint {
                color: 0xFF7F_7FFF,
                x: 4,
                y: 61,
                w: 6,
                h: 6
            }
        );
        assert_eq!((o.v3, o.v4), (4, 61));
        assert_eq!(
            o.events,
            vec![
                "537950(7F000000)",
                "537950(FF7F7FFF)",
                "47A650",
                "537950(7F000000)",
                "537950(FF7F7FFF)"
            ]
        );
        // (w90>>16)*v5/255 truncates toward zero and is signed; a negative product is allowed.
        let neg = R629Jq47Input {
            w90: (-255) << 16,
            w60: 51,
            ..base
        };
        let o = r629jq_47ad00_model(&neg);
        assert_eq!(o.paints[1].y, 5 + 2 - 51 - 3);
        assert_eq!(o.paints[0].y, 5 + 2 - 51 - 3 + 1);
        // truncation example: 1000*7/255 = 27 (not 27.45 rounded up).
        let tr = R629Jq47Input {
            w90: 1000 << 16,
            w60: 7,
            ..base
        };
        let o = r629jq_47ad00_model(&tr);
        assert_eq!(o.paints[1].y, 5 + 2 + 27 - 3);
        // every arithmetic input appears via its exact >>16 word offset.
        let alt = R629Jq47Input {
            w0c: 0x1234_5678,
            w8a: 0x0010_0000,
            w8c: 0x0020_0000,
            w90: 0x00FF_0000,
            w86: 0x0033_0000,
            w88: 0x0044_0000,
            w8e: 0x000A_0000,
            w82: 0x0001_0000,
            w84: 0x0002_0000,
            w0a: 0x0003_0000,
            w3: 0x0004_0000,
            w60: 10,
            w64: 9,
            w68: 8,
        };
        let o = r629jq_47ad00_model(&alt);
        let want_v4 = 4 + 0x10 + (0xFF * 10) / 255 - 3;
        let want_v3 = 0x20 + 3 - 3;
        assert_eq!(o.quad, (0x33, 0x44, 8, 9, want_v3, want_v4));
        assert_eq!(o.paints[0].h, 0x0A + 6);
        assert_eq!(
            (o.paints[2].x, o.paints[2].y),
            (want_v3 + 2 + 3 - 3 + 1, want_v4 + 1 + 4 - 3 + 1)
        );
        assert_eq!((o.paints[2].w, o.paints[2].h), (6, 6));
        assert_eq!(o.paints[2].color, R629JQ_47AD00_COLOR_FILL);
    }

    #[test]
    fn r629jq_485100_field_lookup() {
        assert_eq!(
            R629JQ_485100_IDS,
            [
                (0x0059_61D1, b"%s, %s\0" as &[u8]),
                (0x0059_61D8, b"%s\0"),
                (0x0059_61DB, b"%s\0"),
                (0x0059_61DE, b"%s %d\0"),
            ]
        );
        assert_eq!(obs("485100.5B7630_0"), [0x140; 7]);
        assert_eq!(obs("485100.5B7630_1"), [0x153; 7]);
        assert_eq!(obs("485100.5B7630_2"), [0x141; 7]);
        assert_eq!(obs("485100.5B7630_3"), [0; 7]);
        assert_eq!(R629JQ_485100_TABLE_STRIDE_ROW, 42);
        assert_eq!(R629JQ_485100_TABLE_STRIDE_COL, 7);
        assert_eq!(R629JQ_485100_FIELD_4214, 0x1076);
        assert_eq!(R629JQ_485100_MAX_ID, 18);
        let mut ev = Vec::new();
        // 547DE0()==0 -> immediate 0, only one call.
        let o = r629jq_485100_model(
            false,
            true,
            0,
            0,
            0,
            0,
            |_| panic!("no lookup"),
            true,
            true,
            0,
            |_| panic!(),
            |_| panic!(),
            0,
            &mut ev,
        );
        assert_eq!((o.ret, ev.clone()), (0, vec!["547DE0"]));
        // 548640()==0 -> 0, no table lookup, no 545B30.
        ev.clear();
        let o = r629jq_485100_model(
            true,
            false,
            0,
            0,
            0,
            0,
            |_| panic!("no lookup"),
            true,
            true,
            0,
            |_| panic!(),
            |_| panic!(),
            0,
            &mut ev,
        );
        assert_eq!((o.ret, ev.clone()), (0, vec!["547DE0", "548640"]));
        // normal: field1098=0, (field1034>>16)=1 -> index 42*0 + 7*1 = 7.
        let table = |idx: usize| {
            assert_eq!(idx, 7);
            7
        };
        let name = |id: u32| format!("n{}", id);
        let radix = |id: u32| format!("r{}", id);
        ev.clear();
        let o = r629jq_485100_model(
            true,
            true,
            0,
            3,
            1 << 16,
            5 << 16,
            table,
            true,
            true,
            0x140,
            name,
            radix,
            0x777,
            &mut ev,
        );
        assert_eq!(o.table_index, 7);
        assert_eq!(o.v2, 7);
        assert_eq!(o.buf_a, format!("n{}, n{}", 0x140, 0x30D));
        assert_eq!(o.buf_b, format!("n{}", 7 + 0x12D));
        assert_eq!(o.buf_c, format!("r{}", 0x777));
        assert_eq!(o.buf_d, format!("n{} {}", 0x324, 5));
        assert_eq!(o.ret, 7);
        assert_eq!(
            ev,
            vec![
                "547DE0",
                "548640",
                "530080(30D)",
                "530080(5B7630)",
                "545E80(726EF0)",
                "530080(v2+12D)",
                "545E80(726F68)",
                "472590",
                "545E80(726FE0)",
                "530080(324)",
                "545E80(727058)",
                "545B30"
            ]
        );
        // boundary v2=18 passes, v2=19 and negatives skip the formatting block.
        for &(val, should_format) in &[(18i32, true), (19, false), (-1, false), (0, true)] {
            let mut ev = Vec::new();
            let o = r629jq_485100_model(
                true,
                true,
                0,
                0,
                0,
                0,
                |_| val,
                true,
                true,
                0x140,
                name,
                radix,
                0,
                &mut ev,
            );
            assert_eq!(o.ret, val);
            assert_eq!(!o.buf_a.is_empty(), should_format, "v2={}", val);
            assert!(ev.contains(&"545B30"));
        }
        // both renderer gates must be non-zero.
        for &(a, b) in &[(false, true), (true, false), (false, false)] {
            let mut ev = Vec::new();
            let o = r629jq_485100_model(
                true,
                true,
                0,
                0,
                0,
                0,
                |_| 3,
                a,
                b,
                0x140,
                name,
                radix,
                0,
                &mut ev,
            );
            assert_eq!(o.ret, 3);
            assert!(
                o.buf_a.is_empty()
                    && o.buf_b.is_empty()
                    && o.buf_c.is_empty()
                    && o.buf_d.is_empty()
            );
        }
        // index = 42*field1098 + 7*(field1034>>16): 42*2 + 7*3 = 105.
        let mut ev = Vec::new();
        let o = r629jq_485100_model(
            true,
            true,
            2,
            0,
            3 << 16,
            0,
            |idx| {
                assert_eq!(idx, 105);
                5
            },
            true,
            true,
            0x153,
            name,
            radix,
            0,
            &mut ev,
        );
        assert_eq!(o.table_index, 105);
        assert_eq!(o.buf_a, format!("n{}, n{}", 0x153, 0x30D));
        assert_eq!(o.ret, 5);
    }

    #[test]
    fn r629jq_53ae60_clamped_field() {
        assert_eq!(obs("53AE60.8AF088"), [0; 7]);
        assert_eq!(obs("53AE60.8AF08C"), [0x008A_F088; 7]);
        assert_eq!(obs("53AE60.8AF1A0"), [0; 7]);
        assert_eq!(obs("53AE60.8AF1A4"), [0; 7]);
        assert_eq!(R629JQ_53AE60_ENTRY_BYTES, 288);
        assert_eq!(0x110 / 4, 68);
        assert_eq!(0x114 / 4, 69);
        assert_eq!(R629JQ_53AE60_CASE_LOAD, 20224);
        assert_eq!(R629JQ_53AE60_CASE_ADD8, 20736);
        // idx==0 in all seven dumps: the nine early-return before reading a1 at all.
        for a1 in [0x4700u32, 0x4800, 0x4900, 0x4F00, 0x5000, 0x5100, 0x1234] {
            let mut s = R629Jq53State::default();
            assert_eq!(r629jq_53ae60_model(&mut s, a1, 40), R629Jq53Ret::Scalar(0));
            assert_eq!(s, R629Jq53State::default());
        }
        // idx==1, v4=40, f110=0: each case's exact update.
        let cases: [(u32, i32, R629Jq53Ret); 7] = [
            (0x4700, 0, R629Jq53Ret::Scalar(0)),
            (0x4800, 0, R629Jq53Ret::BasePointer),
            (0x4900, 0, R629Jq53Ret::BasePointer),
            (0x4F00, 40, R629Jq53Ret::Scalar(40)),
            (0x5000, 1, R629Jq53Ret::Scalar(1)),
            (0x5100, 8, R629Jq53Ret::Scalar(8)),
            (0x1234, 0, R629Jq53Ret::Scalar(0)),
        ];
        for &(a1, want, ret) in cases.iter() {
            let mut s = R629Jq53State {
                idx: 1,
                f110: 0,
                f114: 7,
            };
            assert_eq!(r629jq_53ae60_model(&mut s, a1, 40), ret, "a1={:#x}", a1);
            assert_eq!(s.f110, want, "a1={:#x}", a1);
            if a1 != 0x1234 {
                assert_eq!(s.f114, 0, "a1={:#x}", a1);
            } else {
                assert_eq!(s.f114, 7);
            }
        }
        // clamp to v4: f110=35, v4=10 -> 58 (unknown/add8) and 35 all clamp to 10.
        let mut s = R629Jq53State {
            idx: 2,
            f110: 35,
            f114: 9,
        };
        assert_eq!(
            r629jq_53ae60_model(&mut s, 0x5100, 10),
            R629Jq53Ret::Scalar(10)
        );
        assert_eq!(s.f110, 10);
        assert_eq!(s.f114, 0);
        let mut s = R629Jq53State {
            idx: 2,
            f110: 35,
            f114: 0,
        };
        assert_eq!(
            r629jq_53ae60_model(&mut s, 0x1234, 10),
            R629Jq53Ret::Scalar(10)
        );
        assert_eq!(s.f110, 10);
        // LOAD sets f110=v4 (no clamp needed); SUB8 from 5 goes negative -> clamp 0, return base.
        let mut s = R629Jq53State {
            idx: 1,
            f110: 5,
            f114: 4,
        };
        assert_eq!(
            r629jq_53ae60_model(&mut s, 0x4900, 40),
            R629Jq53Ret::BasePointer
        );
        assert_eq!((s.f110, s.f114), (0, 0));
        let mut s = R629Jq53State {
            idx: 1,
            f110: 30,
            f114: 4,
        };
        assert_eq!(
            r629jq_53ae60_model(&mut s, 0x4F00, 12),
            R629Jq53Ret::Scalar(12)
        );
        assert_eq!((s.f110, s.f114), (12, 0));
        // SUB1 from 0: -1 -> clamp to 0 -> base pointer.
        let mut s = R629Jq53State {
            idx: 1,
            f110: 0,
            f114: 0,
        };
        assert_eq!(
            r629jq_53ae60_model(&mut s, 0x4800, 40),
            R629Jq53Ret::BasePointer
        );
        assert_eq!(s.f110, 0);
    }

    #[test]
    fn r629jq_56c230_key_dispatch() {
        assert_eq!(R629JQ_56C230_KEYS.len(), 64);
        assert_eq!(
            &R629JQ_56C230_KEYS[..16],
            &[122, 123, 126, 120, 123, 123, 123, 126, 122, 123, 126, 120, 127, 125, 109, 126]
        );
        assert_eq!(R629JQ_56C230_KEYS[56], 0x7E);
        assert_eq!(R629JQ_56C230_CLASS_FILE, [0u8; 16]);
        assert_eq!(R629JQ_56C230_KEY_NONZERO, [20; 7]);
        assert_eq!(R629JQ_56C230_CLASS_NONZERO, [0; 7]);
        assert_eq!(obs("56C230.5C6D88"), [0x00A1_133C; 7]);
        assert_eq!(obs("56C230.5C6D8C_0"), [0x0056_B560; 7]);
        assert_eq!(obs("56C230.5C6D8C_1"), [0x0056_B5E0; 7]);
        assert_eq!(obs("56C230.5C6D8C_9"), [0x0056_B570; 7]);
        assert_eq!(obs("56C230.5C6E8C_0"), [0x0056_B560; 7]);
        assert_eq!(obs("56C230.5C6E8C_1"), [0x0056_B5E0; 7]);
        assert_eq!(obs("56C230.5C6E8C_9"), [0x0056_B570; 7]);
        assert_eq!(obs("56C230.A1173C"), [0; 7]);
        // sub_56BE80 ranges.
        let map = [
            (0x39u32, -1i32),
            (0x40, 0),
            (0x41, 1),
            (0x42, 7),
            (0x43, 4),
            (0x6D, 6),
            (0x78, 3),
            (0x79, -1),
            (0x7A, 0),
            (0x7B, 1),
            (0x7C, -1),
            (0x7D, 5),
            (0x7E, 2),
            (0x7F, 4),
            (0x80, -1),
        ];
        for &(a, want) in map.iter() {
            assert_eq!(r629jq_56be80(a), want, "key {:#x}", a);
        }
        for a in 0..=255u32 {
            let k = r629jq_56be80(a);
            assert!((k == -1) || (0..=7).contains(&k), "key {:#x} -> {}", a, k);
        }
        // dump helpers: real key table, zero class table, first pointer table entries.
        let d8c = [
            0x56B560u32,
            0x56B5E0,
            0x568F35,
            0x568F35,
            0x56B5E0,
            0x56B5E0,
            0x56B5E0,
            0x568F35,
            0x56B580,
            0x56B570,
        ];
        let e8c = d8c;
        let zero_class = |_: u8| 0u8;
        let keys = R629JQ_56C230_KEYS;
        let key_at = |idx: usize| keys[idx];
        let o = r629jq_56c230_model(
            0x7A,
            0x7A,
            0,
            r629jq_56be80,
            key_at,
            zero_class,
            &d8c,
            &e8c,
            0xA1133C,
        );
        assert_eq!((o.ret, o.v16, o.events.len()), (0x56B560, 0x7A, 0));
        assert_eq!(o.dispatched, None);
        let o = r629jq_56c230_model(
            0x7B,
            0x7B,
            0,
            r629jq_56be80,
            key_at,
            zero_class,
            &d8c,
            &e8c,
            0,
        );
        assert_eq!((o.ret, o.v16), (0x56B570, 0x7B)); // index 8+1=9
        let o = r629jq_56c230_model(
            0x7A,
            0x7B,
            1,
            r629jq_56be80,
            key_at,
            zero_class,
            &d8c,
            &e8c,
            0,
        );
        assert_eq!(o.ret, 0x56B5E0); // index 0*8+1=1; a3 selects the same pointer table here
        let o = r629jq_56c230_model(
            0x42,
            0x7A,
            0,
            r629jq_56be80,
            key_at,
            zero_class,
            &d8c,
            &e8c,
            0,
        );
        assert_eq!(o.ret, 0); // index 7*8+0=56 points to key 0x7E != a2
                              // dispatch: class(0x7a)=8 (<=8), class(0x7b)=0x10 (>8) -> a1=0x7a, a2=0x7b (idx 1).
        let class = |k: u8| match k {
            0x7A => 8u8,
            0x7B => 0x10,
            _ => 0,
        };
        let o = r629jq_56c230_model(
            0x7A,
            0x7B,
            0,
            r629jq_56be80,
            key_at,
            class,
            &d8c,
            &e8c,
            0xA1133C,
        );
        assert_eq!(o.ret, 0x56B5E0);
        assert_eq!(o.dispatched, Some("56B860"));
        assert_eq!(o.v15, 1 << 8);
        assert_eq!(o.events, vec!["56BEE0", "56B860"]);
        let o = r629jq_56c230_model(0x7A, 0x7B, 1, r629jq_56be80, key_at, class, &d8c, &e8c, 0);
        assert_eq!(o.dispatched, Some("56B800"));
        assert_eq!(o.v15, 1 << 8);
        // class(a1)>8 -> early return, even with class(v16)>8.
        let class_hi = |k: u8| match k {
            0x7A => 0x10u8,
            0x7B => 0x10,
            _ => 0,
        };
        let o = r629jq_56c230_model(
            0x7B,
            0x7A,
            0,
            r629jq_56be80,
            key_at,
            class_hi,
            &d8c,
            &e8c,
            0,
        );
        assert_eq!(o.dispatched, None);
        assert_eq!(o.ret, 0x56B580); // idx 1*8+0=8 -> key 0x7A, a2=0x7A
                                     // the exact boundary: class(a1)==9 is already >8.
        let class_9a = |k: u8| match k {
            0x7A => 9u8,
            0x7B => 0x10,
            _ => 0,
        };
        let o = r629jq_56c230_model(
            0x7A,
            0x7B,
            0,
            r629jq_56be80,
            key_at,
            class_9a,
            &d8c,
            &e8c,
            0,
        );
        assert_eq!(o.dispatched, None);
        assert!(o.events.is_empty());
        assert_eq!(o.v15, 0);
        // class(a1)<=8 and class(v16)<=8 -> early return.
        let class_lo = |k: u8| match k {
            0x7A => 8u8,
            0x7B => 8u8,
            _ => 0,
        };
        let o = r629jq_56c230_model(
            0x7A,
            0x7B,
            0,
            r629jq_56be80,
            key_at,
            class_lo,
            &d8c,
            &e8c,
            0,
        );
        assert_eq!(o.dispatched, None);
        assert!(o.events.is_empty());
        assert_eq!(o.v15, 0);
        // class 0x0F / 0x10 with a2 != 0x6d.
        let class_f = |k: u8| match k {
            0x7A => 8u8,
            0x7B => 0x0Fu8,
            _ => 0,
        };
        let o = r629jq_56c230_model(0x7A, 0x7B, 0, r629jq_56be80, key_at, class_f, &d8c, &e8c, 0);
        assert_eq!(o.dispatched, Some("56B760"));
        let o = r629jq_56c230_model(0x7A, 0x7B, 1, r629jq_56be80, key_at, class_f, &d8c, &e8c, 0);
        assert_eq!(o.dispatched, Some("56B700"));
        // a2==0x6d wins over the class-15 dispatch: index 6 needs key 0x6d (synthetic key_at).
        let key_at_m = |idx: usize| if idx == 6 { 0x6Du8 } else { keys[idx] };
        let class_m = |k: u8| match k {
            0x7A => 8u8,
            0x6D => 0x0Fu8,
            _ => 0,
        };
        let o = r629jq_56c230_model(
            0x7A,
            0x6D,
            0,
            r629jq_56be80,
            key_at_m,
            class_m,
            &d8c,
            &e8c,
            0,
        );
        assert_eq!(o.v16, 0x6D);
        assert_eq!(o.dispatched, Some("56B8C0"));
        let o = r629jq_56c230_model(
            0x7A,
            0x6D,
            1,
            r629jq_56be80,
            key_at_m,
            class_m,
            &d8c,
            &e8c,
            0,
        );
        assert_eq!(o.dispatched, Some("56B8C0"));
        // class 9 (>8 but not 15/16): only 56BEE0, no dispatch call.
        let class_9 = |k: u8| match k {
            0x7A => 8u8,
            0x7B => 9u8,
            _ => 0,
        };
        let o = r629jq_56c230_model(0x7A, 0x7B, 0, r629jq_56be80, key_at, class_9, &d8c, &e8c, 0);
        assert_eq!(o.dispatched, None);
        assert_eq!(o.v15, 1 << 8);
        assert_eq!(o.events, vec!["56BEE0"]);
        assert_eq!(o.ret, 0x56B5E0);
    }

    #[test]
    fn r629jq_437d00_luma_call() {
        assert_eq!(obs("437D00.7C4CF4"), [0; 7]);
        assert_eq!(obs("437D00.686378"), [491, 424, 429, 611, 613, 0, 455]);
        assert_eq!(obs("437D00.5AEF44"), [1; 7]);
        assert_eq!(obs("437D00.655B94")[5], 0);
        assert_eq!(
            obs("437D00.655B94_DEREF"),
            [0x10, 0x10, 0x10, 0x10, 0x10, 0, 0x10]
        );
        for i in 0..7 {
            assert_ne!(
                (obs("437D00.686378")[i] & 0x3F) >> 3,
                obs("437D00.5AEF44")[i],
                "dump {}",
                i
            );
        }
        let base = R629Jq437In {
            v11: 736 << 12,
            v7: 0,
            v8: 0x1234,
            word0e: 1,
            word0c: 0xABCD,
            v10: 0,
            g7c4cf4: 0,
            g686378: 0x0B,
            g5aef44: 1,
            g655b94_deref: 0x10,
            rand: 0x1F,
        };
        let luma = |v16: i32, v8: i32| v16 + v8;
        // v11=736<<12 -> shifted=736, v12=736*736>>10=529, v13=65536/529=123.
        let o = r629jq_437d00_model(&base, luma);
        assert_eq!((o.v12, o.v13, o.v16, o.v15), (529, 123, 64, 64 + 0x1234));
        assert_eq!(
            o.call,
            Some(R629Jq437Call {
                mode: 0x13,
                ebx: 0x40,
                ecx: 0x10000,
                edx: 0xABCD,
                v13: 123,
                v15: 64 + 0x1234,
                arg: 0,
            })
        );
        assert_eq!(o.new_5aef44, Some(7));
        assert_eq!(o.v10, 0);
        // gate: ((686378 & 0x3F) >> 3) == 5AEF44; dump values miss, so no call/update.
        for i in 0..7 {
            let mut x = base;
            x.g686378 = obs("437D00.686378")[i];
            x.g5aef44 = obs("437D00.5AEF44")[i];
            x.g655b94_deref = obs("437D00.655B94_DEREF")[i];
            let o = r629jq_437d00_model(&x, luma);
            assert_eq!(o.call, None, "dump {}", i);
            assert_eq!(o.new_5aef44, None, "dump {}", i);
            assert_eq!(o.v10, 0, "dump {}", i);
        }
        // word0e != 1 and v10==0 -> v10=1 and one call with mode 0x12 (no 5AEF44 update).
        let mut x = base;
        x.word0e = 0;
        x.g686378 = 0;
        let o = r629jq_437d00_model(&x, luma);
        assert_eq!(o.v10, 1);
        assert_eq!(o.new_5aef44, None);
        assert_eq!(o.call.unwrap().mode, 0x12);
        assert_eq!(o.call.unwrap().arg, 0);
        // word0e != 1 and v10 != 0 -> no call, v10 unchanged.
        x.v10 = 7;
        let o = r629jq_437d00_model(&x, luma);
        assert_eq!((o.v10, o.call), (7, None));
        // word0e==1 and gate false with nonzero v10: no call, v10 unchanged.
        let mut x = base;
        x.g686378 = 0;
        x.v10 = 5;
        let o = r629jq_437d00_model(&x, luma);
        assert_eq!((o.v10, o.call), (5, None));
        // 7C4CF4 != 0 inverts v16: 127 - (v7/1024 + 64).
        for &(v7, want) in &[(0i32, 63), (-1, 63), (1024, 62), (-1024, 64)] {
            let mut x = base;
            x.g7c4cf4 = 1;
            x.v7 = v7;
            let o = r629jq_437d00_model(&x, luma);
            assert_eq!(o.v16, want, "v7={}", v7);
        }
        // v12==0 -> v13=127; small v12 clamps to 127; v11=0 is the zero case.
        for &(v11, v12, v13) in &[(0i32, 0i32, 127), (0x4000, 0, 127), (0x40000, 4, 127)] {
            let mut x = base;
            x.v11 = v11;
            let o = r629jq_437d00_model(&x, luma);
            assert_eq!((o.v12, o.v13), (v12, v13), "v11={}", v11);
        }
        // stack argument = *655B94 - 16 (dumps hold 0x10 -> 0).
        let mut x = base;
        x.g655b94_deref = 0x30;
        assert_eq!(r629jq_437d00_model(&x, luma).call.unwrap().arg, 0x20);
    }
}
