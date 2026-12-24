//! Round 628 Batch JA -- dump-numeric alignment of 12 functions (257..270 B, callers=2).
//!
//! Evidence is limited to the decompiled bodies, the capstone disassembly of the exact
//! pinned byte ranges, and the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`, never raw
//! VA indexing). Every one of the 12 code ranges is byte-identical in 7/7 dumps (total
//! 3157 bytes). The models below are driven by the dumped globals and immediates in the
//! const tables; external callees are represented by booleans/closures, and the small
//! pure state machines (slot allocator, filter validation, direction wrap, timer state)
//! are executable so the branch order can be checked without the retail binary.
//!
//! All 12 targets have `callers=2`, so most of them read or write a global state block
//! captured in the dumps (for example `dword_9ED650`, `dword_729284`, `dword_87F338`,
//! and the 70-dword callback slots at `dword_68DB34`).

#![allow(dead_code)]

pub const R628JA_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R628JaFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R628JA_FUNCS: [R628JaFn; 12] = [
    R628JaFn {
        name: "sub_4084B0",
        ea: 0x0040_84B0,
        size: 257,
        sha256: "a85982bfdc31c2ccd8b02d9e643ee7e06ebc069631afad432c79f97a791ac61d",
        fnv64: 0x94C9_D9E7_5F7C_284D,
        semantic: "free-slot scan over 4 x 132-dword slots at 5CBD4C: first state==0 -> [2]=0,[0]=1; else first state==2 resets count [128] children (byte +4 cleared) and reuses",
        test: "r628ja_4084b0_slot_allocator_reset",
    },
    R628JaFn {
        name: "sub_49F2F0",
        ea: 0x0049_F2F0,
        size: 257,
        sha256: "4dcad0eb6d4eda8c43d49515f81ba65be3d90e2bcf7cb13320b397fd8e115a91",
        fnv64: 0xDFF4_3171_2425_1371,
        semantic: "save 5C3998, set 16; zero *a3/*a2; if a1&&*a1: 49F4B0(a2); if 729284: *a3=(int)(52F9D0(a1)*640.0/853A98) else 552840(a1)->(v14,v15) -> *a3,*a2; restore 5C3998",
        test: "r628ja_49f2f0_projection_branch",
    },
    R628JaFn {
        name: "sub_55BED0",
        ea: 0x0055_BED0,
        size: 257,
        sha256: "9675fa65730b11e10fd41c34b62afad62ae1d1ad8c24e6a3fb3389064ded197a",
        fnv64: 0x46D6_4D9A_B00E_BBC6,
        semantic: "register 54DB30(1124,55B8A0)/54DB30(1125,55B940); 9ED650==0 defaults 9ED664=640/9ED668=480 when 9EDAB1!=0; 54ECD0(w,h,9EDAB1)!=0 -> 55BA70(0x464,0)+SetForegroundWindow(hWnd) else 'OPEN'; 55C790 if first call; return v6==null",
        test: "r628ja_55bed0_window_state_machine",
    },
    R628JaFn {
        name: "sub_48E800",
        ea: 0x0048_E800,
        size: 258,
        sha256: "6abd857d92afc4faf39c7e2d38566a2aedf0051d815586f5264d19738d5871d7",
        fnv64: 0x5120_202C_493B_BD33,
        semantic: "copy a1; strtok ','; for token index a2: sscanf 'kEnum%d' -> number; else token starts with 'kText' or 'kMenu' -> linear search off_5C09A8[2363] strcmp -> index; token -> next; no match -1",
        test: "r628ja_48e800_token_index_decoder",
    },
    R628JaFn {
        name: "sub_491CB0",
        ea: 0x0049_1CB0,
        size: 258,
        sha256: "fe0b921d9b54b8fdfec5b26a82a70d6a2b23273eaeb48f78eee7dd769826c25f",
        fnv64: 0x751A_4F7F_71FC_250D,
        semantic: "for i=word[a1+24] while dword_68DB34[70*i]!=0: flags &= ~1; v6[12]=(GetTickCount()<<6)/1000; if cb=v6[15]: call cb(a1,a2); word+32 & 729288==0 or word+34 & 729288!=0 -> flags|=0x81; 7C4BEC>1 && 82650C==0 && 47ED80(v6[6],'hostonly') -> flags|=1",
        test: "r628ja_491cb0_callback_table_scan",
    },
    R628JaFn {
        name: "sub_418630",
        ea: 0x0041_8630,
        size: 261,
        sha256: "7fe4567c35634d55854c57410d705ebc5d58820771b0aecea19cf40d057e8e74",
        fnv64: 0x1A1E_54CC_ADFF_7ED2,
        semantic: "41D600; [a1+0x804]+=1.0; if byte[a1+0x1F8]&0x10 and v3=*([a1+0x218]+20): 0x3F -> min(15.64605), 0x40 -> min(11.17575); 4180F0; [0x804]=min([0x804],ret); flip bit 0x80 of byte +0x807 if 7C4CF0!=0 and again if byte[a1+0x5A9]&2",
        test: "r628ja_418630_speed_clamp_and_flip",
    },
    R628JaFn {
        name: "sub_471C90",
        ea: 0x0047_1C90,
        size: 266,
        sha256: "3045edebad91cb2b4600766bd4e313d509911d27f91c6265eb8c9cbae4c9c03e",
        fnv64: 0x0102_87A6_F162_4B8F,
        semantic: "copy a1 to FileName, append '*.*' (5944B1); FindFirstFileA -> dword_68A4B0, INVALID_HANDLE_VALUE -> null; loop FindNextFileA while attr 0x10 dir; first non-dir -> &stru_68A370.cFileName (68A39C); exhausted -> FindClose, handle=0, null",
        test: "r628ja_471c90_find_first_file_suffix",
    },
    R628JaFn {
        name: "sub_526020",
        ea: 0x0052_6020,
        size: 266,
        sha256: "8017fb9c0a246910b8b210c79ffd2714524fe53afd5576ce8ada10e8c108c383",
        fnv64: 0x27C2_C0FB_089F_5186,
        semantic: "if 87F338==0 return; 87F344==0x33 -> teardown (87F348==0 requires 54AFB0(87F334)!=0); 87F348==0 -> 54AFB0 probe, ++87F33C, 55FFA0(87F34C,87F33C), nonzero -> 525FD0; else 55FFA0 failure sets 87F348=1; teardown frees 87F354, clears 87F338/87F340/87F348, 41F4C0(0x64)",
        test: "r628ja_526020_timer_state_machine",
    },
    R628JaFn {
        name: "sub_52D7B0",
        ea: 0x0052_D7B0,
        size: 267,
        sha256: "7c3da16cfe7ba7e3d44fdd1ed2ffd997c714c84c8e585ed4cbab5b04f5a8c420",
        fnv64: 0xC5D7_B2CF_2B7E_368F,
        semantic: "52C700(a1,&v7,&v9)!=0 -> handle error; a2 in [1,v7[5]] else filter-number error; a2==v7[5] && v6!=0 -> last-must-null; tap a5 guard (a5>=1 || (u32)a5>=0xFFFFFFFE) && a5<=v7[7]; v7[10]!=0 -> must-be-idle; else v8=12*(a2-1)+v7[4]; store u64 v6 + u32 a5",
        test: "r628ja_52d7b0_setfilter_validation",
    },
    R628JaFn {
        name: "sub_439B00",
        ea: 0x0043_9B00,
        size: 270,
        sha256: "bf045c96e61db2f1280d02d9b5e63b49b90bcd0690de1af46aad64a701075dd3",
        fnv64: 0x1C09_4015_EBEC_FE8D,
        semantic: "v8=43ADC0; v12=43ACF0; v7=5470C0(a1[44..52]); dir fault = (7C4CF0==0 && v7<0) || (7C4CF0!=0 && v7>0); step -2/2; wrap modulo 65A9D0; 4399D0(a1+8,v3) or if false && v12 !=0 439AB0(a1+8,v9,v12)",
        test: "r628ja_439b00_direction_wrap",
    },
    R628JaFn {
        name: "sub_43BE50",
        ea: 0x0043_BE50,
        size: 270,
        sha256: "e11af22476a62fa88c1873db88e70c24d90399b65f91c19985fc2fd0b141c440",
        fnv64: 0x85EA_0F98_DBC9_6491,
        semantic: "a4[0..2]=a1[5..7]; 43AEA0; if a1[51]: 43B700,43B820,43B500(a1[1]+8..16),43B390, and 43B940 unless a1[51]==2 && [a1[1]+128]>=0.5; if a1[52] 43B0E0(a1[31]); if a1[57] 43BB50; a3==1 -> 43A8A0(a1[1]+52,a2) else memcpy(a2,a1+11,0x24); 43AEA0",
        test: "r628ja_43be50_update_chain",
    },
    R628JaFn {
        name: "sub_4F63D0",
        ea: 0x004F_63D0,
        size: 270,
        sha256: "0be9f436b6831423735af5fb87099ecf4a9004199a43582938cc22bd5cee340f",
        fnv64: 0x9872_5151_2CE9_026B,
        semantic: "if byte[ret+4]: v7[0..2]=ret[44..46]; 4F4C00(ret,v7,a2,ret[32]); 4F4D90(ret); base=dword_64F1A4+84*ret[62]; v8..v10=base[0..2]; v4..v6=ret[2..4]-v8..v10; v7[3..5]=base[36]; ret[104]=5470C0(delta)",
        test: "r628ja_4f63d0_table_distance",
    },
];

pub const R628JA_TOTAL_BYTES: u32 = 3157;

// ---------------------------------------------------------------------------
// Dump observations (all loaded through `kit.load()`; ranges-mapped values only).
// ---------------------------------------------------------------------------

pub struct R628JaU32Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R628JA_U32_OBS: &[R628JaU32Obs] = &[
    // sub_4084B0: 4 slots, stride 132 dwords = 528 bytes, state@+0, field2@+8, count@+512
    R628JaU32Obs {
        label: "4084B0.state[0]",
        ea: 0x005C_BD4C,
        vals: [0; 7],
    },
    R628JaU32Obs {
        label: "4084B0.state[1]",
        ea: 0x005C_BD4C + 528,
        vals: [0; 7],
    },
    R628JaU32Obs {
        label: "4084B0.state[2]",
        ea: 0x005C_BD4C + 1056,
        vals: [0; 7],
    },
    R628JaU32Obs {
        label: "4084B0.state[3]",
        ea: 0x005C_BD4C + 1584,
        vals: [0; 7],
    },
    R628JaU32Obs {
        label: "4084B0.field2[0]",
        ea: 0x005C_BD4C + 8,
        vals: [0; 7],
    },
    R628JaU32Obs {
        label: "4084B0.count[0]",
        ea: 0x005C_BD4C + 512,
        vals: [0; 7],
    },
    // sub_49F2F0
    R628JaU32Obs {
        label: "49F2F0.5C3998",
        ea: 0x005C_3998,
        vals: [0; 7],
    },
    R628JaU32Obs {
        label: "49F2F0.729284",
        ea: 0x0072_9284,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R628JaU32Obs {
        label: "49F2F0.853A98",
        ea: 0x0085_3A98,
        vals: [3840, 3840, 3840, 3840, 3840, 640, 3840],
    },
    // sub_55BED0
    R628JaU32Obs {
        label: "55BED0.9ED650",
        ea: 0x009E_D650,
        vals: [0; 7],
    },
    R628JaU32Obs {
        label: "55BED0.9ED664",
        ea: 0x009E_D664,
        vals: [640; 7],
    },
    R628JaU32Obs {
        label: "55BED0.9ED668",
        ea: 0x009E_D668,
        vals: [480; 7],
    },
    R628JaU32Obs {
        label: "55BED0.hWnd",
        ea: 0x009E_DAA8,
        vals: [
            0x0026_0594,
            0x00ED_0200,
            0x004F_068A,
            0x08F1_05FE,
            0x03AE_074C,
            0x027F_0CEE,
            0x0CEB_0750,
        ],
    },
    // sub_491CB0
    R628JaU32Obs {
        label: "491CB0.729288",
        ea: 0x0072_9288,
        vals: [0; 7],
    },
    R628JaU32Obs {
        label: "491CB0.7C4BEC",
        ea: 0x007C_4BEC,
        vals: [0; 7],
    },
    R628JaU32Obs {
        label: "491CB0.82650C",
        ea: 0x0082_650C,
        vals: [1; 7],
    },
    // sub_526020
    R628JaU32Obs {
        label: "526020.87F338",
        ea: 0x0087_F338,
        vals: [0; 7],
    },
    R628JaU32Obs {
        label: "526020.87F33C",
        ea: 0x0087_F33C,
        vals: [0; 7],
    },
    R628JaU32Obs {
        label: "526020.87F340",
        ea: 0x0087_F340,
        vals: [0; 7],
    },
    R628JaU32Obs {
        label: "526020.87F344",
        ea: 0x0087_F344,
        vals: [0; 7],
    },
    R628JaU32Obs {
        label: "526020.87F348",
        ea: 0x0087_F348,
        vals: [0; 7],
    },
    R628JaU32Obs {
        label: "526020.87F334",
        ea: 0x0087_F334,
        vals: [0; 7],
    },
    R628JaU32Obs {
        label: "526020.87F34C",
        ea: 0x0087_F34C,
        vals: [0; 7],
    },
    R628JaU32Obs {
        label: "526020.87F354",
        ea: 0x0087_F354,
        vals: [0; 7],
    },
    R628JaU32Obs {
        label: "526020.7C3CF0",
        ea: 0x007C_3CF0,
        vals: [100, 100, 100, 100, 100, 97, 97],
    },
    // sub_471C90
    R628JaU32Obs {
        label: "471C90.68A4B0",
        ea: 0x0068_A4B0,
        vals: [0; 7],
    },
    // sub_418630
    R628JaU32Obs {
        label: "418630.7C4CF0",
        ea: 0x007C_4CF0,
        vals: [0; 7],
    },
    // sub_439B00
    R628JaU32Obs {
        label: "439B00.7C4CF0",
        ea: 0x007C_4CF0,
        vals: [0; 7],
    },
    R628JaU32Obs {
        label: "439B00.65A9D0",
        ea: 0x0065_A9D0,
        vals: [1087, 1087, 1087, 1087, 1087, 0, 1087],
    },
    // sub_4F63D0 table base pointer (rebased per capture; dialog has it cleared)
    R628JaU32Obs {
        label: "4F63D0.64F1A4",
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
];

pub const R628JA_55BED0_9EDAB1: [u8; 7] = [1; 7];
pub const R628JA_55BED0_REG_IDS: [u16; 2] = [1124, 1125];
pub const R628JA_55BED0_464: u32 = 0x464;
pub const R628JA_55BED0_DEFAULT_W: u32 = 640;
pub const R628JA_55BED0_DEFAULT_H: u32 = 480;
pub const R628JA_55BED0_OPEN: [u8; 5] = *b"OPEN\0";

// sub_4084B0 geometry
pub const R628JA_4084B0_SLOTS: u32 = 4;
pub const R628JA_4084B0_SLOT_DWORDS: u32 = 132;
pub const R628JA_4084B0_STATE_OFF: u32 = 0;
pub const R628JA_4084B0_FIELD2_OFF: u32 = 8;
pub const R628JA_4084B0_COUNT_OFF: u32 = 512;
pub const R628JA_4084B0_PTRS_OFF: u32 = 516;
pub const R628JA_4084B0_CHILD_CLEAR_OFF: u32 = 4;

// sub_49F2F0
pub const R628JA_49F2F0_5C3998_NEXT: u32 = 0x10;
pub const R628JA_49F2F0_5979A1: f32 = 640.0;

// sub_48E800
pub const R628JA_48E800_SEP: &[u8] = b",\0"; // 0x596FC6
pub const R628JA_48E800_FMT: &[u8] = b"kEnum%d\0"; // 0x596FC8
pub const R628JA_48E800_PREFIX_TEXT: &[u8] = b"kText\0"; // 0x596FD0
pub const R628JA_48E800_PREFIX_MENU: &[u8] = b"kMenu\0"; // 0x596FD6
pub const R628JA_48E800_TABLE: u32 = 0x005C_09A8;
pub const R628JA_48E800_ENTRIES: usize = 2363; // 0x93B
pub const R628JA_48E800_FIRST_PTR: u32 = 0x0059_F8F2;
pub const R628JA_48E800_LAST_PTR: u32 = 0x005A_94F7;
pub const R628JA_48E800_FIRST_NAMES: [&str; 10] = [
    "kTextStartingIndex",
    "kTextSuspension",
    "kTextGoToDisconnect",
    "kTextProdEnded",
    "kTextTractControl",
    "kTextDynamicStab",
    "kText178Limited",
    "kTextSecEst",
    "kTextScrollingCredits",
    "kTextPhotos",
];
pub const R628JA_48E800_LAST_NAMES: [(&str, usize); 3] = [
    ("kTextC252", 2360),
    ("kTextC253", 2361),
    ("kTextCreditsEnd", 2362),
];

// sub_491CB0 callback slots at dword_68DB34 (70 dwords = 280 bytes per slot)
pub const R628JA_491CB0_STRIDE_DWORDS: u32 = 70;
pub const R628JA_491CB0_STRIDE_BYTES: u32 = 280;
pub const R628JA_491CB0_ACTIVE: [u32; 7] = [13, 13, 13, 13, 13, 15, 13];
pub const R628JA_491CB0_IDS_BASE: [u32; 13] = [4, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6];
pub const R628JA_491CB0_FLAGS_BASE: [u8; 13] =
    [72, 64, 64, 64, 64, 64, 64, 64, 64, 192, 192, 65, 193];
pub const R628JA_491CB0_CB_BASE: [u32; 13] = [
    0x004A_B280,
    0x004A_D3E0,
    0x004A_D3E0,
    0x004A_D3E0,
    0x004A_D3E0,
    0x004A_D3E0,
    0x004A_D3E0,
    0x004A_D3E0,
    0x004A_D3E0,
    0x004A_D3E0,
    0x004A_D3E0,
    0x004A_D3E0,
    0x004A_D3E0,
];
pub const R628JA_491CB0_NAMES_BASE: [&str; 13] = [
    "pstitle",
    "PSE_CONTINUE escape",
    "PSE_RESTARTBUTTON",
    "PSE_QUITBUTTON",
    "",
    "PS_CONTROLS",
    "",
    "",
    "Hud",
    "Hud_p1",
    "Hud_p2",
    "SAVE_REPLAY",
    "SAVE_GAME",
];
pub const R628JA_491CB0_IDS_DIALOG: [u32; 15] = [6, 6, 6, 3, 6, 6, 6, 6, 6, 5, 36, 4, 5, 40, 40];
pub const R628JA_491CB0_FLAGS_DIALOG: [u8; 15] =
    [64, 64, 64, 192, 64, 64, 64, 64, 64, 8, 16, 72, 8, 129, 129];
pub const R628JA_491CB0_CB_DIALOG: [u32; 15] = [
    0x004A_D3E0,
    0x004A_D3E0,
    0x004A_D3E0,
    0,
    0x004A_D3E0,
    0x004A_D3E0,
    0x004A_D3E0,
    0x004A_D3E0,
    0x004A_D3E0,
    0x004A_B490,
    0x0054_1920,
    0x004A_B280,
    0x004A_B490,
    0x0049_3CE0,
    0x0049_3CE0,
];
pub const R628JA_491CB0_STAMP_BASE: [u32; 7] = [
    0x000E_51B3,
    0x000E_51B3,
    0x000E_51B3,
    0x000E_51B3,
    0x000E_51B3,
    0x002A_6CD8,
    0x000E_51B3,
];
pub const R628JA_491CB0_STAMP_STRIDE: u32 = 48; // v6[12]
pub const R628JA_491CB0_CB_STRIDE: u32 = 60; // v6[15]
pub const R628JA_491CB0_NAME_STRIDE: u32 = 24; // v6[6]
pub const R628JA_491CB0_WORD16_STRIDE: u32 = 64; // *((u16*)v6+16)
pub const R628JA_491CB0_WORD17_STRIDE: u32 = 66; // *((u16*)v6+17)

// sub_418630
pub const R628JA_418630_CLAMP_3F_BITS: u32 = 0x417A_5639; // 15.646050 f32
pub const R628JA_418630_CLAMP_40_BITS: u32 = 0x4132_CFDF; // 11.175750 f32
pub const R628JA_418630_FIELD_804: u32 = 0x804; // float value
pub const R628JA_418630_FIELD_807: u32 = 0x807; // flags byte, bit 0x80 flipped
pub const R628JA_418630_FIELD_1F8: u32 = 0x1F8; // gate byte & 0x10
pub const R628JA_418630_FIELD_218: u32 = 0x218; // context pointer; mode at +20
pub const R628JA_418630_FIELD_5A9: u32 = 0x5A9; // byte & 2 also flips

// sub_471C90
pub const R628JA_471C90_SUFFIX: &[u8] = b"*.*\0"; // 0x5944B1
pub const R628JA_471C90_WFD: u32 = 0x0068_A370;
pub const R628JA_471C90_WFD_CFILENAME: u32 = 0x0068_A39C; // WFD + 0x2C
pub const R628JA_471C90_ATTR_DIR: u8 = 0x10;
pub const R628JA_471C90_HANDLE: u32 = 0x0068_A4B0;

// sub_526020
pub const R628JA_526020_MODE_33: u32 = 0x33;
pub const R628JA_526020_TICK: u32 = 0x64;

// sub_52D7B0
pub const R628JA_52D7B0_ERR_VA: [u32; 5] = [
    0x0059_F29B,
    0x0059_F2C5,
    0x0059_F2EF,
    0x0059_F31C,
    0x0059_F343,
];
pub const R628JA_52D7B0_ERR: [&[u8]; 5] = [
    b"STREAM_setfilter - invalid stream handle\n\0",
    b"STREAM_setfilter - invalid filter number\n\0",
    b"STREAM_setfilter - last filter must be null\n\0",
    b"STREAM_setfilter - invalid tap number\n\0",
    b"STREAM_setfilter - stream must be idle to set filter\n\0",
];
pub const R628JA_52D7B0_ERR_LEN: [usize; 5] = [42, 42, 45, 39, 54];
pub const R628JA_52D7B0_ENTRY_BYTES: u32 = 12;
pub const R628JA_52D7B0_BASE_FIELD: u32 = 4;
pub const R628JA_52D7B0_FILTER_COUNT_FIELD: u32 = 5;
pub const R628JA_52D7B0_TAP_COUNT_FIELD: u32 = 7;
pub const R628JA_52D7B0_BUSY_FIELD: u32 = 10;

// sub_439B00
pub const R628JA_439B00_STEP: i32 = 2;

// sub_43BE50
pub const R628JA_43BE50_592A4D_BITS: u64 = 0x3FE0_0000_0000_0000; // f64 0.5
pub const R628JA_43BE50_COPY_BYTES: u32 = 0x24;
pub const R628JA_43BE50_SRC_DWORDS: u32 = 11;
pub const R628JA_43BE50_OUT_DWORDS: [u32; 3] = [5, 6, 7];

// sub_4F63D0
pub const R628JA_4F63D0_STRIDE: u32 = 84;
pub const R628JA_4F63D0_INDEX_DWORDS: u32 = 62;
pub const R628JA_4F63D0_RESULT_DWORDS: u32 = 104;
pub const R628JA_4F63D0_OUT_DWORDS: [u32; 3] = [44, 45, 46];
// first four table entries: f32 bits at byte offsets 0, 4, 8 and 36
pub const R628JA_4F63D0_FIRST4: [[u32; 4]; 4] = [
    [0xBF66_E200, 0xBD4B_D000, 0x3FF3_C880, 0xBF1A_0000],
    [0x4031_5480, 0xBD74_E000, 0xBF63_ED00, 0xBF18_0000],
    [0x40CE_30C0, 0xBD8F_0000, 0xC06B_DAC0, 0xBF18_0000],
    [0x4122_3290, 0xBD83_8800, 0xC0CE_7440, 0xBF18_0000],
];

// ---------------------------------------------------------------------------
// Minimal executable models (no retail code/data copied; pure Rust).
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct R628JaSlot4084 {
    state: u32,
    field2: u32,
    count: u32,
}

/// sub_4084B0: first zero slot is claimed; otherwise a state==2 slot is reset
/// (its `count` children have their byte +4 cleared) and claimed.
fn r628ja_4084b0_model(slots: &mut [R628JaSlot4084; 4]) -> Option<(usize, bool)> {
    for i in 0..4 {
        if slots[i].state == 0 {
            slots[i].field2 = 0;
            slots[i].state = 1;
            return Some((i, false));
        }
    }
    for i in 0..4 {
        if slots[i].state == 2 {
            let had_children = slots[i].count != 0;
            slots[i].count = 0;
            slots[i].field2 = 0;
            slots[i].state = 1;
            return Some((i, had_children));
        }
    }
    None
}

/// sub_49F2F0 outcome: (a3, a2, final 5C3998, whether 49F4B0 was called).
fn r628ja_49f2f0_model(
    a1_present: bool,
    a1_first_byte_nonzero: bool,
    mut a3: Option<i32>,
    mut a2: Option<i32>,
    persistent: bool,
    tick: f64,
    denom: u32,
    fallback: (f32, f32),
) -> (Option<i32>, Option<i32>, u32, bool) {
    let saved = R628JA_U32_OBS
        .iter()
        .find(|o| o.label == "49F2F0.5C3998")
        .unwrap()
        .vals[0];
    let mut g = R628JA_49F2F0_5C3998_NEXT;
    if a3.is_some() {
        a3 = Some(0);
    }
    if a2.is_some() {
        a2 = Some(0);
    }
    let mut called_49f4b0 = false;
    if a1_present && a1_first_byte_nonzero {
        called_49f4b0 = true;
        if persistent {
            if a3.is_some() {
                a3 = Some((tick * f64::from(R628JA_49F2F0_5979A1) / f64::from(denom)) as i32);
            }
        } else {
            if a3.is_some() {
                a3 = Some(fallback.0 as i32);
            }
            if a2.is_some() {
                a2 = Some(fallback.1 as i32);
            }
        }
    }
    g = saved;
    (a3, a2, g, called_49f4b0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct R628JaOut55 {
    w: u32,
    h: u32,
    ui_called: bool,
    foreground: bool,
    created: bool,
    window: &'static str,
    ret_null: bool,
}

fn r628ja_55bed0_model(
    g9ed650: u32,
    a1: u32,
    byte9edab1: u8,
    mut w: u32,
    mut h: u32,
    mode_ok: bool,
) -> R628JaOut55 {
    let v8 = g9ed650 == 0;
    let v9 = g9ed650 == 0 || a1 != 0;
    let mut foreground = false;
    let mut created = false;
    let mut window: &'static str = "";
    if v8 && byte9edab1 != 0 {
        if w == 0 {
            w = R628JA_55BED0_DEFAULT_W;
        }
        if h == 0 {
            h = R628JA_55BED0_DEFAULT_H;
        }
    }
    if v9 {
        if mode_ok {
            window = "55BA70";
            foreground = true;
            created = true;
        } else {
            window = "OPEN";
        }
    }
    let ret_null = !v9;
    R628JaOut55 {
        w,
        h,
        ui_called: v8,
        foreground,
        created,
        window,
        ret_null,
    }
}

fn r628ja_48e800_decode(token: &str) -> Option<u32> {
    if let Some(rest) = token.strip_prefix("kEnum") {
        if !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()) {
            if let Ok(v) = rest.parse::<u32>() {
                return Some(v);
            }
        }
    }
    let is_prefix = token.starts_with("kText") || token.starts_with("kMenu");
    if is_prefix {
        for (i, name) in R628JA_48E800_FIRST_NAMES.iter().enumerate() {
            if name == &token {
                return Some(i as u32);
            }
        }
        for (name, i) in R628JA_48E800_LAST_NAMES.iter() {
            if name == &token {
                return Some(*i as u32);
            }
        }
    }
    None
}

fn r628ja_48e800_at(tokens: &[&str], index: usize) -> Option<u32> {
    tokens.get(index).and_then(|t| r628ja_48e800_decode(t))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct R628Ja491Slot {
    id: u32,
    flags: u8,
    stamp: u32,
    cb: u32,
    name: u32,
    w16: u16,
    w17: u16,
}

/// sub_491CB0: scanned slots are `start..` until the first `id == 0` slot.
/// Returns the indices whose callback was invoked.
fn r628ja_491cb0_model(
    slots: &mut [R628Ja491Slot],
    start: usize,
    tick: u32,
    g729288: u32,
    d7c4bec: u32,
    w82650c: u16,
    hostonly_match: impl Fn(u32) -> bool,
) -> Vec<usize> {
    let mut invoked = Vec::new();
    let mut i = start;
    while i < slots.len() {
        if slots[i].id == 0 {
            break;
        }
        let s = &mut slots[i];
        s.flags &= !1;
        s.stamp = ((u64::from(tick) << 6) / 1000) as u32;
        if s.cb != 0 {
            invoked.push(i);
            if s.w16 != 0 && g729288 == 0 {
                s.flags |= 0x81;
            }
            if s.w17 != 0 && g729288 != 0 {
                s.flags |= 0x81;
            }
            if d7c4bec > 1 && w82650c == 0 && hostonly_match(s.name) {
                s.flags |= 1;
            }
        }
        i += 1;
    }
    invoked
}

fn r628ja_418630_clamp(v: f32, mode: u32) -> f32 {
    let a = f32::from_bits(R628JA_418630_CLAMP_3F_BITS);
    let b = f32::from_bits(R628JA_418630_CLAMP_40_BITS);
    if mode == 0x3F {
        if v >= a {
            a
        } else {
            v
        }
    } else if mode == 0x40 {
        if v >= b {
            b
        } else {
            v
        }
    } else {
        v
    }
}

fn r628ja_418630_stage2(v: f32, base: f32) -> f32 {
    if v >= base {
        base
    } else {
        v
    }
}

fn r628ja_418630_flip(byte: u8, g7c4cf0: u32, b1449: u8) -> u8 {
    let mut b = byte;
    if g7c4cf0 != 0 {
        b ^= 0x80;
    }
    if b1449 & 2 != 0 {
        b ^= 0x80;
    }
    b
}

fn r628ja_471c90_model(entries: &[(u8, bool)], first_ok: bool) -> (Option<usize>, bool) {
    if !first_ok {
        return (None, false);
    }
    for (i, &(attr, next_ok)) in entries.iter().enumerate() {
        if attr & R628JA_471C90_ATTR_DIR == 0 {
            return (Some(i), false);
        }
        if !next_ok {
            break;
        }
    }
    (None, true)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct R628Ja526 {
    g338: u32,
    g33c: u32,
    g340: u32,
    g344: u32,
    g348: u32,
    g334: u32,
    g34c: u32,
    g354: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct R628Ja526Trace {
    probe_calls: u32,
    worker_calls: u32,
    shown_calls: u32,
    frees: u32,
    timer: Option<u32>,
}

fn r628ja_526020_model(m: &mut R628Ja526, probe_ok: bool, worker_ok: bool) -> R628Ja526Trace {
    let mut t = R628Ja526Trace::default();
    if m.g338 == 0 {
        return t;
    }
    if m.g344 == R628JA_526020_MODE_33 {
        if m.g348 == 0 {
            t.probe_calls += 1;
            if !probe_ok {
                return t;
            }
        }
        m.g338 = 0;
        m.g340 = 0;
        m.g348 = 0;
        t.timer = Some(R628JA_526020_TICK);
        return t;
    }
    if m.g348 == 0 {
        t.probe_calls += 1;
        if !probe_ok {
            return t;
        }
        m.g33c = m.g33c.wrapping_add(1);
        t.worker_calls += 1;
        if worker_ok {
            t.shown_calls += 1;
            return t;
        }
        m.g348 = 1;
        return t;
    }
    if m.g354 != 0 {
        t.frees += 1;
    }
    m.g354 = 0;
    m.g338 = 0;
    m.g340 = 0;
    m.g348 = 0;
    t.timer = Some(R628JA_526020_TICK);
    t
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct R628JaFilter {
    lo: u32,
    hi: u32,
    tap: u32,
}

fn r628ja_52d7b0_model(
    handle_ok: bool,
    filter_count: u32,
    tap_count: u32,
    busy: bool,
    a2: i32,
    v6: u64,
    a5: i32,
    base: &mut [R628JaFilter],
) -> Result<usize, usize> {
    if !handle_ok {
        return Err(0);
    }
    if !(a2 >= 1 && a2 <= filter_count as i32) {
        return Err(1);
    }
    if a2 == filter_count as i32 && v6 != 0 {
        return Err(2);
    }
    let tap_ok = (a5 >= 1 || (a5 as u32) >= 0xFFFF_FFFE) && (a5 as u32) <= tap_count;
    if !tap_ok {
        return Err(3);
    }
    if busy {
        return Err(4);
    }
    let idx = (a2 - 1) as usize;
    let e = &mut base[idx];
    e.lo = v6 as u32;
    e.hi = (v6 >> 32) as u32;
    e.tap = a5 as u32;
    Ok(idx)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct R628JaOut439b {
    step: i32,
    wrapped: i32,
    flagged: bool,
    lookup_called: bool,
    fallback_called: bool,
}

fn r628ja_439b00_model(
    dir_global: u32,
    v7: f32,
    base: i32,
    wrap: u32,
    lookup_ok: bool,
    second_ok: bool,
) -> R628JaOut439b {
    let flagged = (dir_global == 0 && v7 < 0.0) || (dir_global != 0 && v7 > 0.0);
    let step = if flagged {
        -R628JA_439B00_STEP
    } else {
        R628JA_439B00_STEP
    };
    let v2 = step + base;
    let mut v3 = v2;
    if step < 0 {
        if v2 < 0 {
            v3 += wrap as i32;
        }
    } else if v2 >= wrap as i32 {
        v3 -= wrap as i32;
    }
    R628JaOut439b {
        step,
        wrapped: v3,
        flagged,
        lookup_called: true,
        fallback_called: !lookup_ok && second_ok,
    }
}

fn r628ja_43be50_model(
    stage51: u32,
    stage52: u32,
    stage57: u32,
    a3: i32,
    d128: f32,
    calls: &mut Vec<&'static str>,
) -> bool {
    calls.push("43AEA0");
    if stage51 != 0 {
        calls.push("43B700");
        calls.push("43B820");
        calls.push("43B500");
        calls.push("43B390");
        let threshold = f64::from_bits(R628JA_43BE50_592A4D_BITS);
        if stage51 != 2 || f64::from(d128) < threshold {
            calls.push("43B940");
        }
    }
    if stage52 != 0 {
        calls.push("43B0E0");
    }
    if stage57 != 0 {
        calls.push("43BB50");
    }
    let copied36 = a3 != 1;
    if a3 == 1 {
        calls.push("43A8A0");
    } else {
        calls.push("MEMCPY24");
    }
    calls.push("43AEA0");
    copied36
}

/// sub_4F63D0: returns (v7[0..2] rect, v7[3..5] scalar x3, result, call trace).
fn r628ja_4f63d0_model(
    present: bool,
    obj_2_4: [f32; 3],
    obj_44_46: [f32; 3],
    entry: [f32; 4],
    mut dist: impl FnMut([f32; 3]) -> f32,
) -> ([f32; 3], [f32; 3], Option<f32>, Vec<&'static str>) {
    let mut calls = Vec::new();
    if !present {
        return (obj_44_46, [0.0; 3], None, calls);
    }
    calls.push("4F4C00");
    calls.push("4F4D90");
    let delta = [
        obj_2_4[0] - entry[0],
        obj_2_4[1] - entry[1],
        obj_2_4[2] - entry[2],
    ];
    calls.push("5470C0");
    (obj_44_46, [entry[3]; 3], Some(dist(delta)), calls)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r628ja_code_pins_and_specs() {
        assert_eq!(
            R628JA_DUMPS,
            [
                "pairfinal",
                "gstatecheck",
                "gstatecheck2",
                "inputlive",
                "inputlive2",
                "dialog",
                "pause"
            ]
        );
        assert_eq!(R628JA_FUNCS.len(), 12);
        assert_eq!(R628JA_TOTAL_BYTES, 3157);
        let total: u32 = R628JA_FUNCS.iter().map(|f| u32::from(f.size)).sum();
        assert_eq!(total, R628JA_TOTAL_BYTES);
        assert_eq!(
            R628JA_FUNCS
                .iter()
                .map(|f| u32::from(f.size))
                .collect::<Vec<_>>(),
            vec![257, 257, 257, 258, 258, 261, 266, 266, 267, 270, 270, 270]
        );
        let mut names: Vec<&str> = R628JA_FUNCS.iter().map(|f| f.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 12);
        let mut shas: Vec<&str> = R628JA_FUNCS.iter().map(|f| f.sha256).collect();
        shas.sort_unstable();
        shas.dedup();
        assert_eq!(shas.len(), 12);
        let mut fnvs: Vec<u64> = R628JA_FUNCS.iter().map(|f| f.fnv64).collect();
        fnvs.sort_unstable();
        fnvs.dedup();
        assert_eq!(fnvs.len(), 12);
        for f in R628JA_FUNCS.iter() {
            assert_eq!(f.sha256.len(), 64);
            assert!(f
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
            assert_ne!(f.fnv64, 0);
            assert_eq!(f.name, format!("sub_{:06X}", f.ea & 0x00FF_FFFF));
            assert!(f.test.starts_with("r628ja_"));
            assert!(!f.semantic.is_empty());
        }
        assert_eq!(
            R628JA_FUNCS[0].sha256,
            "a85982bfdc31c2ccd8b02d9e643ee7e06ebc069631afad432c79f97a791ac61d"
        );
        assert_eq!(R628JA_FUNCS[0].fnv64, 0x94C9_D9E7_5F7C_284D);
        assert_eq!(
            R628JA_FUNCS[11].sha256,
            "0be9f436b6831423735af5fb87099ecf4a9004199a43582938cc22bd5cee340f"
        );
        assert_eq!(R628JA_FUNCS[11].fnv64, 0x9872_5151_2CE9_026B);
    }

    #[test]
    fn r628ja_dump_global_table() {
        assert_eq!(R628JA_U32_OBS.len(), 30);
        for obs in R628JA_U32_OBS.iter() {
            assert_eq!(obs.vals.len(), 7, "{}", obs.label);
            // one entry (dialog) has a zero base pointer for 4F63D0; every other
            // observed global is still mapped and non-zero where expected.
            if obs.label == "4F63D0.64F1A4" {
                assert_eq!(obs.vals[5], 0);
                assert_eq!(obs.vals[0], 0x05C3_702C);
                assert_eq!(obs.vals[6], 0x0322_702C);
            }
        }
        for i in 0..4 {
            assert_eq!(R628JA_U32_OBS[i].vals, [0; 7]);
            assert!(R628JA_U32_OBS[i].label.starts_with("4084B0.state"));
        }
        assert_eq!(R628JA_55BED0_9EDAB1, [1; 7]);
        assert_eq!(R628JA_55BED0_REG_IDS, [1124, 1125]);
        assert_eq!(R628JA_55BED0_464, 0x464);
        assert_eq!(R628JA_55BED0_DEFAULT_W, 640);
        assert_eq!(R628JA_55BED0_DEFAULT_H, 480);
        assert_eq!(R628JA_55BED0_OPEN, *b"OPEN\0");
        assert_eq!(R628JA_4084B0_SLOTS, 4);
        assert_eq!(R628JA_4084B0_SLOT_DWORDS, 132);
        assert_eq!(R628JA_4084B0_SLOT_DWORDS * 4, 528);
        assert_eq!(R628JA_4084B0_PTRS_OFF, R628JA_4084B0_COUNT_OFF + 4);
        assert_eq!(R628JA_4084B0_CHILD_CLEAR_OFF, 4);
        assert_eq!(R628JA_49F2F0_5C3998_NEXT, 0x10);
        assert_eq!(R628JA_49F2F0_5979A1, 640.0);
        assert_eq!(R628JA_48E800_SEP, b",\0");
        assert_eq!(R628JA_48E800_FMT, b"kEnum%d\0");
        assert_eq!(R628JA_48E800_PREFIX_TEXT, b"kText\0");
        assert_eq!(R628JA_48E800_PREFIX_MENU, b"kMenu\0");
        assert_eq!(R628JA_48E800_ENTRIES, 0x93B);
        assert_eq!(R628JA_48E800_FIRST_PTR, 0x0059_F8F2);
        assert_eq!(R628JA_48E800_LAST_PTR, 0x005A_94F7);
        assert_eq!(R628JA_48E800_FIRST_NAMES.len(), 10);
        assert_eq!(R628JA_48E800_FIRST_NAMES[0], "kTextStartingIndex");
        assert_eq!(R628JA_48E800_FIRST_NAMES[3], "kTextProdEnded");
        assert_eq!(R628JA_48E800_LAST_NAMES[2], ("kTextCreditsEnd", 2362));
        assert_eq!(R628JA_491CB0_STRIDE_DWORDS, 70);
        assert_eq!(R628JA_491CB0_STRIDE_BYTES, 280);
        assert_eq!(R628JA_491CB0_ACTIVE, [13, 13, 13, 13, 13, 15, 13]);
        assert_eq!(R628JA_491CB0_STRIDE_DWORDS * 4, R628JA_491CB0_STRIDE_BYTES);
        assert_eq!(R628JA_491CB0_STAMP_STRIDE, 48);
        assert_eq!(R628JA_491CB0_CB_STRIDE, 60);
        assert_eq!(R628JA_491CB0_NAME_STRIDE, 24);
        assert_eq!(R628JA_491CB0_WORD16_STRIDE, 64);
        assert_eq!(R628JA_491CB0_WORD17_STRIDE, 66);
        assert_eq!(R628JA_491CB0_WORD17_STRIDE - R628JA_491CB0_WORD16_STRIDE, 2);
        assert_eq!(R628JA_491CB0_IDS_BASE.len(), 13);
        assert_eq!(R628JA_491CB0_FLAGS_BASE.len(), 13);
        assert_eq!(R628JA_491CB0_CB_BASE.len(), 13);
        assert_eq!(R628JA_491CB0_NAMES_BASE.len(), 13);
        assert_eq!(R628JA_491CB0_IDS_BASE[0], 4);
        assert_eq!(R628JA_491CB0_FLAGS_BASE[0], 72);
        assert_eq!(R628JA_491CB0_FLAGS_BASE[9], 192);
        assert_eq!(R628JA_491CB0_FLAGS_BASE[11], 65);
        assert_eq!(R628JA_491CB0_FLAGS_BASE[12], 193);
        assert_eq!(R628JA_491CB0_CB_BASE[0], 0x004A_B280);
        assert_eq!(R628JA_491CB0_CB_BASE[1], 0x004A_D3E0);
        assert_eq!(R628JA_491CB0_NAMES_BASE[0], "pstitle");
        assert_eq!(R628JA_491CB0_NAMES_BASE[12], "SAVE_GAME");
        assert_eq!(R628JA_491CB0_IDS_DIALOG[0], 6);
        assert_eq!(R628JA_491CB0_IDS_DIALOG[15 - 1], 40);
        assert_eq!(R628JA_491CB0_CB_DIALOG[3], 0);
        assert_eq!(R628JA_491CB0_FLAGS_DIALOG[13], 129);
        assert_eq!(R628JA_491CB0_STAMP_BASE[5], 0x002A_6CD8);
        assert_eq!(R628JA_418630_CLAMP_3F_BITS, 0x417A_5639);
        assert_eq!(R628JA_418630_CLAMP_40_BITS, 0x4132_CFDF);
        assert!((f32::from_bits(R628JA_418630_CLAMP_3F_BITS) - 15.646050).abs() < 1e-5);
        assert!((f32::from_bits(R628JA_418630_CLAMP_40_BITS) - 11.175750).abs() < 1e-5);
        assert_eq!(R628JA_418630_FIELD_804, 2052);
        assert_eq!(R628JA_418630_FIELD_807, 2055);
        assert_eq!(R628JA_418630_FIELD_1F8, 504);
        assert_eq!(R628JA_418630_FIELD_218, 536);
        assert_eq!(R628JA_418630_FIELD_5A9, 1449);
        assert_eq!(R628JA_471C90_SUFFIX, b"*.*\0");
        assert_eq!(R628JA_471C90_WFD + 0x2C, R628JA_471C90_WFD_CFILENAME);
        assert_eq!(R628JA_471C90_ATTR_DIR, 0x10);
        assert_eq!(R628JA_526020_MODE_33, 0x33);
        assert_eq!(R628JA_526020_TICK, 100);
        for (i, e) in R628JA_52D7B0_ERR.iter().enumerate() {
            assert_eq!(e.len(), R628JA_52D7B0_ERR_LEN[i], "error {}", i);
            assert_eq!(e[e.len() - 1], 0);
            assert_eq!(e[e.len() - 2], b'\n');
            assert!(e.starts_with(b"STREAM_setfilter - "));
        }
        assert_eq!(R628JA_52D7B0_ENTRY_BYTES, 12);
        assert_eq!(R628JA_52D7B0_BASE_FIELD, 4);
        assert_eq!(R628JA_52D7B0_FILTER_COUNT_FIELD, 5);
        assert_eq!(R628JA_52D7B0_TAP_COUNT_FIELD, 7);
        assert_eq!(R628JA_52D7B0_BUSY_FIELD, 10);
        assert_eq!(R628JA_439B00_STEP, 2);
        assert_eq!(f64::from_bits(R628JA_43BE50_592A4D_BITS), 0.5);
        assert_eq!(R628JA_43BE50_COPY_BYTES, 36);
        assert_eq!(R628JA_43BE50_OUT_DWORDS, [5, 6, 7]);
        assert_eq!(R628JA_43BE50_SRC_DWORDS, 11);
        assert_eq!(R628JA_4F63D0_STRIDE, 84);
        assert_eq!(R628JA_4F63D0_INDEX_DWORDS, 62);
        assert_eq!(R628JA_4F63D0_INDEX_DWORDS * 4, 248);
        assert_eq!(R628JA_4F63D0_RESULT_DWORDS, 104);
        assert_eq!(R628JA_4F63D0_OUT_DWORDS, [44, 45, 46]);
        assert_eq!(f32::from_bits(R628JA_4F63D0_FIRST4[0][0]), -0.901886);
        assert_eq!(f32::from_bits(R628JA_4F63D0_FIRST4[0][3]), -0.6015625);
        assert_eq!(f32::from_bits(R628JA_4F63D0_FIRST4[1][0]), 2.7707825);
    }

    #[test]
    fn r628ja_4084b0_slot_allocator_reset() {
        // dump: all four slot states and child counts are zero in 7/7 captures
        let zeros = R628JA_U32_OBS[0].vals;
        assert_eq!(zeros, [0; 7]);
        assert_eq!(R628JA_U32_OBS[5].vals, [0; 7]); // count[0]
        let mut slots = [R628JaSlot4084::default(); 4];
        assert_eq!(r628ja_4084b0_model(&mut slots), Some((0, false)));
        assert_eq!(
            slots[0],
            R628JaSlot4084 {
                state: 1,
                field2: 0,
                count: 0
            }
        );
        assert_eq!(r628ja_4084b0_model(&mut slots), Some((1, false)));
        assert_eq!(r628ja_4084b0_model(&mut slots), Some((2, false)));
        assert_eq!(r628ja_4084b0_model(&mut slots), Some((3, false)));
        assert_eq!(r628ja_4084b0_model(&mut slots), None);
        // all state==1 is full: nothing is reset
        let mut full = [R628JaSlot4084 {
            state: 1,
            field2: 9,
            count: 4,
        }; 4];
        assert_eq!(r628ja_4084b0_model(&mut full), None);
        // state==2 fallback: count + field2 cleared, state=1, children reported
        let mut reusable = [
            R628JaSlot4084 {
                state: 1,
                field2: 0,
                count: 0,
            },
            R628JaSlot4084 {
                state: 1,
                field2: 0,
                count: 0,
            },
            R628JaSlot4084 {
                state: 2,
                field2: 7,
                count: 3,
            },
            R628JaSlot4084 {
                state: 1,
                field2: 0,
                count: 0,
            },
        ];
        assert_eq!(r628ja_4084b0_model(&mut reusable), Some((2, true)));
        assert_eq!(
            reusable[2],
            R628JaSlot4084 {
                state: 1,
                field2: 0,
                count: 0
            }
        );
        // zero-count state==2 still reuses the slot (loop body runs zero times)
        let mut empty_reuse = [
            R628JaSlot4084 {
                state: 1,
                field2: 0,
                count: 0,
            },
            R628JaSlot4084 {
                state: 1,
                field2: 0,
                count: 0,
            },
            R628JaSlot4084 {
                state: 1,
                field2: 0,
                count: 0,
            },
            R628JaSlot4084 {
                state: 2,
                field2: 5,
                count: 0,
            },
        ];
        assert_eq!(r628ja_4084b0_model(&mut empty_reuse), Some((3, false)));
        assert_eq!(empty_reuse[3].field2, 0);
    }

    #[test]
    fn r628ja_49f2f0_projection_branch() {
        // dump: 5C3998=0 x7; 729284=1 x5 + 0 in dialog; 853A98=3840 x5 + 640 dialog
        assert_eq!(R628JA_U32_OBS[6].vals, [0; 7]);
        assert_eq!(R628JA_U32_OBS[7].vals, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(
            R628JA_U32_OBS[8].vals,
            [3840, 3840, 3840, 3840, 3840, 640, 3840]
        );
        // persistent path: tick*640/3840 = tick/6; output a3 (ebx)
        let (a3, a2, g, called) = r628ja_49f2f0_model(
            true,
            true,
            Some(-1),
            Some(-1),
            true,
            1920.0,
            3840,
            (1.5, 2.5),
        );
        assert_eq!((a3, a2, g, called), (Some(320), Some(0), 0, true));
        // dialog (729284=0) fallback: 552840 writes v14->a3, v15->a2
        let (a3, a2, g, called) = r628ja_49f2f0_model(
            true,
            true,
            Some(-1),
            Some(-1),
            false,
            1920.0,
            640,
            (12.9, 44.2),
        );
        assert_eq!((a3, a2, g, called), (Some(12), Some(44), 0, true));
        // a1 == null: outputs zeroed, 49F4B0 not called
        let (a3, a2, g, called) =
            r628ja_49f2f0_model(false, true, Some(77), Some(88), true, 1.0, 3840, (9.0, 9.0));
        assert_eq!((a3, a2, g, called), (Some(0), Some(0), 0, false));
        // *a1 == 0: outputs zeroed, 49F4B0 not called, 5C3998 restored
        let (a3, a2, g, called) =
            r628ja_49f2f0_model(true, false, Some(77), Some(88), true, 1.0, 3840, (9.0, 9.0));
        assert_eq!((a3, a2, g, called), (Some(0), Some(0), 0, false));
        // null a3 pointer: only a2 is written (a3 stays None)
        let (a3, a2, g, _) =
            r628ja_49f2f0_model(true, true, None, None, false, 1.0, 640, (7.0, 8.0));
        assert_eq!((a3, a2, g), (None, None, 0));
        let (a3, a2, _, _) =
            r628ja_49f2f0_model(true, true, None, Some(0), false, 1.0, 640, (7.0, 8.0));
        assert_eq!((a3, a2), (None, Some(8)));
        // 5C3998 is restored to its saved value on every branch
        let (_, _, g, _) =
            r628ja_49f2f0_model(true, true, Some(0), Some(0), true, 6.0, 3840, (0.0, 0.0));
        assert_eq!(g, R628JA_U32_OBS[6].vals[0]);
    }

    #[test]
    fn r628ja_55bed0_window_state_machine() {
        // dump: 9ED650=0, 9EDAB1=1, 9ED664=640, 9ED668=480 ; hWnd nonzero in 7/7
        for v in R628JA_U32_OBS[12].vals.iter() {
            assert_ne!(*v, 0);
        }
        let dump = r628ja_55bed0_model(0, 0, 1, 640, 480, true);
        assert_eq!(dump.ui_called, true);
        assert_eq!(dump.created, true);
        assert_eq!(dump.foreground, true);
        assert_eq!(dump.window, "55BA70");
        assert_eq!((dump.w, dump.h), (640, 480));
        // mode call fails -> the literal "OPEN" string is used, no foreground call
        let open = r628ja_55bed0_model(0, 0, 1, 640, 480, false);
        assert_eq!(open.window, "OPEN");
        assert_eq!(open.created, false);
        assert_eq!(open.foreground, false);
        // zeroed size fields are defaulted only when the first-call flag is set
        let defaults = r628ja_55bed0_model(0, 1, 1, 0, 0, false);
        assert_eq!((defaults.w, defaults.h), (640, 480));
        let reentrant = r628ja_55bed0_model(5, 0, 1, 0, 0, false);
        assert_eq!((reentrant.w, reentrant.h), (0, 0));
        assert!(!reentrant.ui_called);
        assert_eq!(reentrant.window, "");
        assert!(reentrant.ret_null);
        // dialog-capture pointer is per-process, so only its non-zero-ness matters
        assert_eq!(R628JA_55BED0_OPEN, *b"OPEN\0");
    }

    #[test]
    fn r628ja_48e800_token_index_decoder() {
        assert_eq!(R628JA_48E800_SEP[0], b',');
        assert_eq!(R628JA_48E800_FMT, b"kEnum%d\0");
        let tokens = [
            "kTextSuspension",
            "kEnum42",
            "kTextProdEnded",
            "zzkTextX",
            "kMenuX",
        ];
        assert_eq!(r628ja_48e800_at(&tokens, 0), Some(1));
        assert_eq!(r628ja_48e800_at(&tokens, 1), Some(42));
        assert_eq!(r628ja_48e800_at(&tokens, 2), Some(3));
        assert_eq!(r628ja_48e800_at(&tokens, 3), None); // prefix not at token start
        assert_eq!(r628ja_48e800_at(&tokens, 4), None);
        assert_eq!(r628ja_48e800_at(&tokens, 5), None); // past end -> -1
        assert_eq!(r628ja_48e800_decode("kTextCreditsEnd"), Some(2362));
        assert_eq!(r628ja_48e800_decode("kTextC252"), Some(2360));
        assert_eq!(r628ja_48e800_decode("kEnum"), None);
        assert_eq!(r628ja_48e800_decode("kEnum12x"), None);
        assert_eq!(r628ja_48e800_decode("kText"), None);
        assert_eq!(R628JA_48E800_LAST_PTR - R628JA_48E800_FIRST_PTR > 0, true);
        assert!(R628JA_48E800_LAST_NAMES
            .iter()
            .all(|(_, i)| *i < R628JA_48E800_ENTRIES));
    }

    #[test]
    fn r628ja_491cb0_callback_table_scan() {
        assert_eq!(R628JA_U32_OBS[13].vals, [0; 7]); // 729288
        assert_eq!(R628JA_U32_OBS[14].vals, [0; 7]); // 7C4BEC
        assert_eq!(R628JA_U32_OBS[15].vals, [1; 7]); // 82650C
        let mut slots = [R628Ja491Slot::default(); 14];
        for i in 0..13 {
            let flags = R628JA_491CB0_FLAGS_BASE[i];
            if flags & 0x80 != 0 {
                slots[i].w16 = 0; // dumps hold 0 words; high flag bits come from prior calls
            }
            slots[i] = R628Ja491Slot {
                id: R628JA_491CB0_IDS_BASE[i],
                flags,
                stamp: 0,
                cb: R628JA_491CB0_CB_BASE[i],
                name: i as u32,
                w16: 0,
                w17: 0,
            };
        }
        let invoked = r628ja_491cb0_model(&mut slots, 0, 1000, 0, 0, 1, |_| false);
        assert_eq!(invoked, (0..13).collect::<Vec<usize>>());
        assert_eq!(slots[13].id, 0); // sentinel stops the loop
        for i in 0..13 {
            assert_eq!(slots[i].flags, R628JA_491CB0_FLAGS_BASE[i] & !1);
            assert_eq!(slots[i].stamp, 64); // (1000 << 6) / 1000
        }
        assert_eq!(slots[11].flags, 64); // 65 & !1
        assert_eq!(slots[12].flags, 192); // 193 & !1
                                          // dialog: 15 active slots, slot 3 has cb == 0 -> skipped but still stamped
        let mut dslots = [R628Ja491Slot::default(); 16];
        for i in 0..15 {
            dslots[i] = R628Ja491Slot {
                id: R628JA_491CB0_IDS_DIALOG[i],
                flags: R628JA_491CB0_FLAGS_DIALOG[i],
                cb: R628JA_491CB0_CB_DIALOG[i],
                ..Default::default()
            };
        }
        let dinv = r628ja_491cb0_model(&mut dslots, 0, 1000, 0, 0, 1, |_| false);
        assert_eq!(dinv.len(), 14);
        assert!(!dinv.contains(&3));
        assert_eq!(dslots[3].flags, R628JA_491CB0_FLAGS_DIALOG[3] & !1);
        // start index is word[a1+24], not zero
        let kept = r628ja_491cb0_model(&mut dslots, 4, 1000, 0, 0, 1, |_| false);
        assert!(kept.iter().all(|i| *i >= 4));
        // synthetic flag predicates: word16 / word17 / hostonly
        let mut syn = [R628Ja491Slot {
            id: 1,
            flags: 0,
            stamp: 0,
            cb: 0x1111,
            name: 7,
            w16: 1,
            w17: 1,
        }];
        let _ = r628ja_491cb0_model(&mut syn, 0, 0, 0, 0, 1, |_| false);
        assert_eq!(syn[0].flags, 0x81);
        let mut syn2 = [R628Ja491Slot {
            id: 1,
            flags: 0,
            stamp: 0,
            cb: 0x1111,
            name: 7,
            w16: 1,
            w17: 0,
        }];
        let _ = r628ja_491cb0_model(&mut syn2, 0, 0, 1, 0, 1, |_| false);
        assert_eq!(syn2[0].flags, 0); // word16 requires 729288 == 0
        let mut syn3 = [R628Ja491Slot {
            id: 1,
            flags: 0,
            stamp: 0,
            cb: 0x1111,
            name: 7,
            w16: 0,
            w17: 1,
        }];
        let _ = r628ja_491cb0_model(&mut syn3, 0, 0, 1, 0, 1, |_| false);
        assert_eq!(syn3[0].flags, 0x81);
        let mut syn4 = [R628Ja491Slot {
            id: 1,
            flags: 0,
            stamp: 0,
            cb: 0x1111,
            name: 7,
            w16: 0,
            w17: 0,
        }];
        let _ = r628ja_491cb0_model(&mut syn4, 0, 0, 0, 2, 0, |n| n == 7);
        assert_eq!(syn4[0].flags, 1);
        let mut syn5 = [R628Ja491Slot {
            id: 1,
            flags: 0,
            stamp: 0,
            cb: 0x1111,
            name: 7,
            w16: 0,
            w17: 0,
        }];
        let _ = r628ja_491cb0_model(&mut syn5, 0, 0, 0, 2, 1, |_| true);
        assert_eq!(syn5[0].flags, 0); // 82650C != 0 blocks the hostonly line
    }

    #[test]
    fn r628ja_418630_speed_clamp_and_flip() {
        let a = f32::from_bits(R628JA_418630_CLAMP_3F_BITS);
        let b = f32::from_bits(R628JA_418630_CLAMP_40_BITS);
        assert_eq!(r628ja_418630_clamp(20.0, 0x3F), a);
        assert_eq!(r628ja_418630_clamp(20.0, 0x40), b);
        assert_eq!(r628ja_418630_clamp(10.0, 0x3F), 10.0);
        assert_eq!(r628ja_418630_clamp(10.0, 0x40), 10.0);
        assert_eq!(r628ja_418630_clamp(20.0, 0x3E), 20.0);
        assert_eq!(r628ja_418630_clamp(20.0, 0x41), 20.0);
        assert_eq!(r628ja_418630_clamp(a, 0x3F), a);
        assert_eq!(r628ja_418630_clamp(b, 0x40), b);
        // second stage sub_4180F0: store returned float when value >= returned
        assert_eq!(r628ja_418630_stage2(5.0, 3.0), 3.0);
        assert_eq!(r628ja_418630_stage2(2.0, 3.0), 2.0);
        // flip byte 0x80 of a1+0x807: 7C4CF0 != 0, and again when [a1+0x5A9] & 2
        assert_eq!(r628ja_418630_flip(0x00, 1, 0), 0x80);
        assert_eq!(r628ja_418630_flip(0x00, 0, 2), 0x80);
        assert_eq!(r628ja_418630_flip(0x00, 1, 2), 0x00);
        assert_eq!(r628ja_418630_flip(0x7F, 0, 0), 0x7F);
        // dump: 7C4CF0 == 0 x7, so only the [a1+1449]&2 branch can flip
        assert_eq!(R628JA_U32_OBS[26].vals, [0; 7]);
    }

    #[test]
    fn r628ja_471c90_find_first_file_suffix() {
        assert_eq!(R628JA_471C90_SUFFIX, b"*.*\0");
        assert_eq!(R628JA_471C90_WFD_CFILENAME, 0x0068_A39C);
        // suffix is appended after the copy of a1
        let mut path = String::from("DATA\\TRACKS\\");
        path.push_str(std::str::from_utf8(&R628JA_471C90_SUFFIX[..3]).unwrap());
        assert_eq!(path, "DATA\\TRACKS\\*.*");
        // first non-directory wins
        assert_eq!(r628ja_471c90_model(&[(0x20, true)], true), (Some(0), false));
        assert_eq!(
            r628ja_471c90_model(&[(0x20, true), (0x10, true)], true),
            (Some(0), false)
        );
        assert_eq!(
            r628ja_471c90_model(&[(0x10, true), (0x20, true)], true),
            (Some(1), false)
        );
        // one directory then FindNextFileA fails: FindClose + handle=0, returns null
        assert_eq!(r628ja_471c90_model(&[(0x10, false)], true), (None, true));
        // FindFirstFileA returns INVALID_HANDLE_VALUE: handle cleared, no open directory
        assert_eq!(r628ja_471c90_model(&[(0x10, true)], false), (None, false));
        // dump: the cached handle is 0 in all captures
        assert_eq!(R628JA_U32_OBS[25].vals, [0; 7]);
    }

    #[test]
    fn r628ja_526020_timer_state_machine() {
        // dump: the whole 87F3xx block is zero, so entry returns immediately
        for o in R628JA_U32_OBS
            .iter()
            .filter(|o| o.label.starts_with("526020.87"))
        {
            assert_eq!(o.vals, [0; 7], "{}", o.label);
        }
        let mut idle = R628Ja526::default();
        let t = r628ja_526020_model(&mut idle, true, true);
        assert_eq!(t, R628Ja526Trace::default());
        // probe path: g348==0, g338!=0, g344 != 0x33
        let mut m = R628Ja526 {
            g338: 1,
            g334: 1,
            g34c: 2,
            ..Default::default()
        };
        let t = r628ja_526020_model(&mut m, true, true);
        assert_eq!(t.probe_calls, 1);
        assert_eq!(t.worker_calls, 1);
        assert_eq!(t.shown_calls, 1);
        assert_eq!(m.g33c, 1);
        assert_eq!(m.g348, 0);
        assert_eq!(t.timer, None);
        // probe fails at the g348==0 branch: g33c untouched
        let mut m = R628Ja526 {
            g338: 1,
            g33c: 5,
            g334: 1,
            ..Default::default()
        };
        let t = r628ja_526020_model(&mut m, false, true);
        assert_eq!(t.probe_calls, 1);
        assert_eq!(t.worker_calls, 0);
        assert_eq!(m.g33c, 5);
        assert_eq!(m.g338, 1);
        // worker 55FFA0 returns 0: g348 becomes 1, 525FD0 not called
        let mut m = R628Ja526 {
            g338: 1,
            g334: 1,
            g34c: 2,
            ..Default::default()
        };
        let t = r628ja_526020_model(&mut m, true, false);
        assert_eq!(t.shown_calls, 0);
        assert_eq!(m.g348, 1);
        assert_eq!(m.g33c, 1);
        // next call (g348!=0): teardown, timer 41F4C0(0x64), frees 87F354
        m.g354 = 0x1234;
        let t = r628ja_526020_model(&mut m, true, true);
        assert_eq!(t.timer, Some(0x64));
        assert_eq!(t.frees, 1);
        assert_eq!((m.g338, m.g340, m.g348, m.g354), (0, 0, 0, 0));
        // 87F344 == 0x33: teardown without worker, probe only when g348==0
        let mut m = R628Ja526 {
            g338: 1,
            g344: 0x33,
            g334: 1,
            ..Default::default()
        };
        let t = r628ja_526020_model(&mut m, true, true);
        assert_eq!((t.probe_calls, t.worker_calls, t.timer), (1, 0, Some(0x64)));
        let mut m = R628Ja526 {
            g338: 1,
            g344: 0x33,
            g348: 0,
            ..Default::default()
        };
        let t = r628ja_526020_model(&mut m, false, true);
        assert_eq!(
            t,
            R628Ja526Trace {
                probe_calls: 1,
                ..Default::default()
            }
        );
        assert_eq!(m.g338, 1); // probe failure returns before teardown
                               // timer argument constant 0x64; dumps show 7C3CF0 = 100 or 97
        assert_eq!(R628JA_526020_TICK, 0x64);
        assert_eq!(R628JA_U32_OBS[24].vals, [100, 100, 100, 100, 100, 97, 97]);
    }

    #[test]
    fn r628ja_52d7b0_setfilter_validation() {
        for (i, e) in R628JA_52D7B0_ERR.iter().enumerate() {
            assert_eq!(e.len(), R628JA_52D7B0_ERR_LEN[i]);
        }
        let mut base = [R628JaFilter::default(); 4];
        // invalid stream handle
        assert_eq!(
            r628ja_52d7b0_model(false, 4, 8, false, 1, 0, 1, &mut base),
            Err(0)
        );
        // invalid filter number (1..=filter_count)
        assert_eq!(
            r628ja_52d7b0_model(true, 4, 8, false, 0, 0, 1, &mut base),
            Err(1)
        );
        assert_eq!(
            r628ja_52d7b0_model(true, 4, 8, false, 5, 0, 1, &mut base),
            Err(1)
        );
        // last filter must be null when a2 == v7[5] and v6 != 0
        assert_eq!(
            r628ja_52d7b0_model(true, 4, 8, false, 4, 1, 1, &mut base),
            Err(2)
        );
        assert_eq!(
            r628ja_52d7b0_model(true, 4, 8, false, 4, 0, 1, &mut base),
            Ok(3)
        );
        // invalid tap number
        assert_eq!(
            r628ja_52d7b0_model(true, 4, 8, false, 2, 0, 0, &mut base),
            Err(3)
        );
        assert_eq!(
            r628ja_52d7b0_model(true, 4, 8, false, 2, 0, 9, &mut base),
            Err(3)
        );
        assert_eq!(
            r628ja_52d7b0_model(true, 4, 8, false, 2, 0, -1, &mut base),
            Err(3)
        );
        assert_eq!(
            r628ja_52d7b0_model(true, 4, 8, false, 2, 0, 8, &mut base),
            Ok(1)
        );
        // busy stream blocks the write
        let mut before = [R628JaFilter::default(); 4];
        assert_eq!(
            r628ja_52d7b0_model(true, 4, 8, true, 2, 0x1122334455667788, 3, &mut before),
            Err(4)
        );
        assert_eq!(before[1], R628JaFilter::default());
        // success: 12-byte entry = u64 v6 (lo,hi) + u32 a5
        let mut base = [R628JaFilter::default(); 4];
        assert_eq!(
            r628ja_52d7b0_model(true, 4, 8, false, 2, 0x1122_3344_5566_7788, 3, &mut base),
            Ok(1)
        );
        assert_eq!(
            base[1],
            R628JaFilter {
                lo: 0x5566_7788,
                hi: 0x1122_3344,
                tap: 3
            }
        );
        assert_eq!(base[0], R628JaFilter::default());
        assert_eq!(R628JA_52D7B0_ENTRY_BYTES, 12);
        assert_eq!(R628JA_52D7B0_ERR_VA[0], 0x0059_F29B);
        assert_eq!(R628JA_52D7B0_ERR_VA[4], 0x0059_F343);
    }

    #[test]
    fn r628ja_439b00_direction_wrap() {
        // dump: 7C4CF0==0 x7; 65A9D0==1087 x5, 0 in dialog, 1087 in pause
        assert_eq!(R628JA_U32_OBS[27].vals, [0; 7]);
        assert_eq!(
            R628JA_U32_OBS[28].vals,
            [1087, 1087, 1087, 1087, 1087, 0, 1087]
        );
        // v7 < 0 and 7C4CF0==0 -> flagged -> step -2
        let r = r628ja_439b00_model(0, -1.0, 0, 1087, true, true);
        assert_eq!(
            (r.step, r.wrapped, r.flagged, r.fallback_called),
            (-2, 1085, true, false)
        );
        // wrap for negative step: base 5 -> 3 (no wrap), base 1086 -> 1084
        assert_eq!(
            r628ja_439b00_model(0, -1.0, 5, 1087, false, true).wrapped,
            3
        );
        assert_eq!(
            r628ja_439b00_model(0, -1.0, 1086, 1087, true, true).wrapped,
            1084
        );
        // v7 > 0 -> step +2; wrap at >= 1087
        let r = r628ja_439b00_model(0, 1.0, 0, 1087, false, true);
        assert_eq!(
            (r.step, r.wrapped, r.flagged, r.fallback_called),
            (2, 2, false, true)
        );
        assert_eq!(
            r628ja_439b00_model(0, 1.0, 1086, 1087, true, true).wrapped,
            1
        );
        assert_eq!(
            r628ja_439b00_model(0, 1.0, 1085, 1087, true, true).wrapped,
            0
        );
        // 7C4CF0 != 0 inverts the sign test
        assert_eq!(
            r628ja_439b00_model(1, -1.0, 0, 1087, true, true).flagged,
            false
        );
        assert_eq!(
            r628ja_439b00_model(1, 1.0, 0, 1087, true, true).flagged,
            true
        );
        // dialog capture has 65A9D0==0: the +/-2 step is kept as is
        let d = r628ja_439b00_model(0, -1.0, 0, 0, true, true);
        assert_eq!((d.step, d.wrapped), (-2, -2));
        // v12 (43ACF0) == 0 suppresses the 439AB0 fallback
        assert!(!r628ja_439b00_model(0, 1.0, 0, 1087, false, false).fallback_called);
    }

    #[test]
    fn r628ja_43be50_update_chain() {
        assert_eq!(f64::from_bits(R628JA_43BE50_592A4D_BITS), 0.5);
        assert_eq!(R628JA_43BE50_OUT_DWORDS, [5, 6, 7]);
        assert_eq!(R628JA_43BE50_SRC_DWORDS * 4, 44);
        let mut calls = Vec::new();
        assert!(r628ja_43be50_model(0, 0, 0, 0, 0.0, &mut calls));
        assert_eq!(calls, vec!["43AEA0", "MEMCPY24", "43AEA0"]);
        // a1[51] != 0: 5 calls, float compare only decides 43B940
        let mut calls = Vec::new();
        let copied = r628ja_43be50_model(1, 0, 0, 1, 0.49, &mut calls);
        assert!(!copied); // a3 == 1 takes the 43A8A0 path
        assert_eq!(
            calls,
            vec!["43AEA0", "43B700", "43B820", "43B500", "43B390", "43B940", "43A8A0", "43AEA0"]
        );
        let mut calls = Vec::new();
        r628ja_43be50_model(1, 0, 0, 1, 0.5, &mut calls);
        assert!(calls.contains(&"43B940")); // stage 1 always takes 43B940
                                            // a1[51] == 2: 43B940 only when [a1[1]+128] < 0.5
        let mut calls = Vec::new();
        r628ja_43be50_model(2, 0, 0, 1, 0.5, &mut calls);
        assert!(!calls.contains(&"43B940"));
        let mut calls = Vec::new();
        r628ja_43be50_model(2, 0, 0, 1, 0.1, &mut calls);
        assert!(calls.contains(&"43B940"));
        // a1[52] and a1[57] gates
        let mut calls = Vec::new();
        r628ja_43be50_model(0, 1, 0, 1, 0.0, &mut calls);
        assert_eq!(calls, vec!["43AEA0", "43B0E0", "43A8A0", "43AEA0"]);
        let mut calls = Vec::new();
        r628ja_43be50_model(0, 0, 1, 1, 0.0, &mut calls);
        assert_eq!(calls, vec!["43AEA0", "43BB50", "43A8A0", "43AEA0"]);
        // a3 == 1 uses 43A8A0(a1[1]+52, a2); otherwise copies 0x24 bytes from a1+11
        let mut calls = Vec::new();
        let copied = r628ja_43be50_model(0, 0, 0, 1, 0.0, &mut calls);
        assert!(!copied);
        assert_eq!(R628JA_43BE50_COPY_BYTES, 36);
    }

    #[test]
    fn r628ja_4f63d0_table_distance() {
        // dialog has dword_64F1A4 == 0 (table absent), the other six rebase it
        assert_eq!(R628JA_U32_OBS[29].vals[5], 0);
        for i in [0usize, 1, 2, 3, 4, 6] {
            assert_ne!(R628JA_U32_OBS[29].vals[i], 0);
        }
        let mut table = [[0.0f32; 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                table[i][j] = f32::from_bits(R628JA_4F63D0_FIRST4[i][j]);
            }
        }
        assert_eq!(R628JA_4F63D0_FIRST4[0][0], 0xBF66_E200);
        assert_eq!(table[0][0], -0.901886);
        assert_eq!(table[0][3], -0.6015625);
        assert_eq!(table[1][3], table[2][3]);
        assert_eq!(table[2][3], table[3][3]);
        assert_eq!(R628JA_4F63D0_STRIDE, 84);
        assert_eq!(R628JA_4F63D0_OUT_DWORDS, [44, 45, 46]);
        let probe = [1.5f32, 2.5, 3.5];
        let (out, scalars, res, calls) = r628ja_4f63d0_model(
            true,
            probe,
            [table[0][0], table[0][1], table[0][2]],
            table[0],
            |d| d[0] * d[0] + d[1] * d[1] + d[2] * d[2],
        );
        assert_eq!(calls, vec!["4F4C00", "4F4D90", "5470C0"]);
        assert_eq!(out, [table[0][0], table[0][1], table[0][2]]);
        assert_eq!(scalars, [table[0][3]; 3]);
        let expected = (probe[0] - table[0][0]).powi(2)
            + (probe[1] - table[0][1]).powi(2)
            + (probe[2] - table[0][2]).powi(2);
        assert_eq!(res, Some(expected));
        // index selection: entry i uses the i-th 84-byte record
        for i in 0..4 {
            let (_, s, r, _) = r628ja_4f63d0_model(
                true,
                [0.0; 3],
                [table[i][0], table[i][1], table[i][2]],
                table[i],
                |d| d[0] + d[1] + d[2],
            );
            assert_eq!(s, [table[i][3]; 3]);
            let want = -table[i][0] - table[i][1] - table[i][2];
            assert_eq!(r, Some(want));
        }
        // byte[ret+4] == 0: early return, no calls and no result write
        let (_, _, res, calls) =
            r628ja_4f63d0_model(false, [0.0; 3], [1.0, 2.0, 3.0], table[0], |_| 99.0);
        assert!(calls.is_empty());
        assert_eq!(res, None);
        assert_eq!(R628JA_4F63D0_RESULT_DWORDS, 104);
        assert_eq!(R628JA_4F63D0_INDEX_DWORDS * 4, 248);
    }
}
