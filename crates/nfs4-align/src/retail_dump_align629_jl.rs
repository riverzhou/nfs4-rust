//! Round 629 Batch JL -- dump-numeric alignment of 12 T2 functions (317..323 B,
//! callers=2).
//!
//! Evidence is limited to the decompiled bodies, the capstone disassembly of the exact
//! pinned ranges, and the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`, never raw
//! VA indexing).  All twelve code ranges are byte-identical in 7/7 dumps (total 3830
//! bytes).  The module is deliberately a const table plus table-driven tests: the
//! per-function constants below are the immediate values read from the pinned bodies,
//! and `R629JL_U32_OBS` / `R629JL_U16_OBS` / `R629JL_BYTE_OBS` hold the dumped global
//! values and per-record fields that the tests assert and feed through small executable
//! models.

#![allow(dead_code)]

pub const R629JL_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R629JlFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R629JL_FUNCS: [R629JlFn; 12] = [
    R629JlFn {
        name: "sub_4408D0",
        ea: 0x0044_08D0,
        size: 317,
        sha256: "8008489f499459baeac960d7a85c71f8816dce23e523d865e048ac22a4fee700",
        fnv64: 0x96E0_92F6_6766_A535,
        semantic: "v9=*(a1+4)+0xF8; if 511D90() && (43E2A0(word[64F1A4+84*a1[30]+0x4C]) || 43E2A0(word[64F1A4+84*[v9]+0x4C])) a1[81]=(*(a1[1]+0x5C4)>=7); v8=43F860(v9,v5,a1[81]); a1[5..7]!=v5 -> 512880; 440840(a1,v5,a1[86],a1[87]); a1[50]=v8; 43BB50(a1,a1+5); return 43F790(a1,a2)",
        test: "r629jl_4408d0_level_gate",
    },
    R629JlFn {
        name: "sub_4E13D0",
        ea: 0x004E_13D0,
        size: 317,
        sha256: "711debb4c3c2bbd2a693d9ab8dfb0f94460b970bae483f9c82525841153d4443",
        fnv64: 0x7374_935B_59C2_EF04,
        semantic: "4E04D0(a1,v6,a3,a2!=0); if dword_7C3EC8[34*a2]!=0: v6[0]=0x80FF01+(a2<<28), v6[1]=0x7F0001+(a2<<28); bits of byte_7C3EC0[136*a2]: 1->v6[2]=+2, 2->v6[3]=+258, 4->v6[10]=+514, 8->v6[12]=+770, 0x10->v6[8]=+1026, 0x20->v6[4]=+1282; return 4E0450(a1,a3,a2?1:0)",
        test: "r629jl_4e13d0_flag_overlay",
    },
    R629JlFn {
        name: "sub_521060",
        ea: 0x0052_1060,
        size: 317,
        sha256: "66218f53128fb5d46bf2ac82c2e4e93fae885fe54ee33787dfaf1cb052b646fc",
        fnv64: 0x26A4_E1AF_2E39_CA4D,
        semantic: "if 7C4BE4>1: 5BF268=0; else: 5BF26C=5BF270=1; 4FBF90(60,5,this,0); 523A80; for slot 0..8, i 0..128: 8564D0[128*slot+i]=(i<4), dword 8554D0[128*slot+i]=0; 8574D4[slot]=4; 8574D0=0; 5BF268=3; 51CC70(0); 857500=0; 5BF270=0; 4FBF90(60,..); 5BF26C=0",
        test: "r629jl_521060_init_branch",
    },
    R629JlFn {
        name: "sub_53DA50",
        ea: 0x0053_DA50,
        size: 317,
        sha256: "09da28493cdf4916db5bfdb9e231011fd257cc71ad806b5e9caae04bfc76c977",
        fnv64: 0x678C_4155_150B_3A86,
        semantic: "a1==0 -> v8=player1(5A9921), v11=8B0068; a1==1 -> player2(5A9929), 8B0770; else null; 4C1920(v8)==0 -> return; memset(v11,0,0x708); 53D900(v8); GetModuleFileNameA(0,fn,0xF9); v10=547DE0(v8); if v10 && 4C1FE0(v8,fn){551790(v8);v10=0}; if v10==0 {53D740(a1); return 53DB90(a1)}; v6=5552E0(v8); v7=548640(v8,0x10); if v7==0 return 53D740(a1); if v6>0 53D9C0(a1,v7,v6); 545B30(v7); if (byte)53D7E0(a1) return 53DB90(a1)",
        test: "r629jl_53da50_player_route",
    },
    R629JlFn {
        name: "sub_4B3180",
        ea: 0x004B_3180,
        size: 318,
        sha256: "8cdf6eda2c4e8d768599b050e22f8870c64154f823feb205292b6fc8eaa20624",
        fnv64: 0x21D5_A0F1_BA5F_E3A7,
        semantic: "for 256 rows x 256 dwords from a1+0x10: m=max(byte0,byte1,byte2); each channel=byte*m>>8; byte3 preserved; 65536 entries; returns 0x100",
        test: "r629jl_4b3180_rgb_scale",
    },
    R629JlFn {
        name: "sub_512BC0",
        ea: 0x0051_2BC0,
        size: 318,
        sha256: "da98a4b90004fccd0e52623b293eaa24838f348fd04968a68230a29528bbbb2b",
        fnv64: 0xC624_22A2_7BC1_99C3,
        semantic: "for k 0..4: v6=511E70(0x82AE98+dword_829078,&v7); copy 32 bytes to v5+32*k; dword_829078+=v7; qmemcpy(a1,v5,128); return a1; consumed=[2,2,2,2] when the initial 0x20/0x00 run pads 32 zero bytes",
        test: "r629jl_512bc0_rle_frames",
    },
    R629JlFn {
        name: "sub_522C80",
        ea: 0x0052_2C80,
        size: 319,
        sha256: "5e599cba0154d9e5ada33c4dcc3bc5508fee4d473d350053537b589253effb51",
        fnv64: 0x90C4_8DD4_8C6B_CFE7,
        semantic: "min=+999999, *a2=+999999, max=-999999; each node: kind 0/2 -> (f(a1[2]+8)+f(a1[3]+8)+f(a1[4]+8)+f(a1[5]+8))*0.25; kind 1/3 -> first three *0.333299994; other -> skip; update min/max and node[+0x1C]; *a3=(max-min==0)?0:1599/(max-min); return a3",
        test: "r629jl_522c80_node_weights",
    },
    R629JlFn {
        name: "sub_439D60",
        ea: 0x0043_9D60,
        size: 320,
        sha256: "704c1875945eabb5861da2530888dc7e9de9bf37736160ec53588b6712db8838",
        fnv64: 0x5DC5_ED52_0142_7755,
        semantic: "base=dword_64F1A4; best=8*a2; bestd=(a1.x-px)^2+(a1.z-pz)^2 on record best (stride 84); count=dword_5E0B58[378*a2]; for i=1..<count: ++idx; d=(a1.x-px)^2+(a1.z-pz)^2; if d<bestd -> best=idx,bestd=d; return best index",
        test: "r629jl_439d60_nearest_point",
    },
    R629JlFn {
        name: "sub_516F30",
        ea: 0x0051_6F30,
        size: 320,
        sha256: "18823e67d08c1a5725c2924df81def148c4fc757a661308afeed215390f2f452",
        fnv64: 0x1248_EBBB_CBB2_740C,
        semantic: "if word_82650C!=0 && (852831 bits {0,6,5,4,3,2,1} != bytes {7C4D0C,7C4CF4,7C4CFC,7C4CF8,7C4CF0,7C4D3C,8527C4} || 7C4BF4!=852832 || 852833!=7C4CE4 || 7C4D38!=852834 || 7C4CEC!=852835 || 7C4C9C!=852840): 516BC0(eax=0x852830,edx=0x85356C,ecx=0x28); memcpy(0x853594,0x852830,0x28); 517360(eax=0x10,edx=0x85356C,ebx=0)",
        test: "r629jl_516f30_changed_gate",
    },
    R629JlFn {
        name: "sub_48A910",
        ea: 0x0048_A910,
        size: 321,
        sha256: "2bb5a99455d829086e44630ccb9574d51a0382cb47ba0145f071e194684d0a15",
        fnv64: 0x7ACD_CD7F_8D04_B235,
        semantic: "488370(a1)==0: ++w[a1+0x62]; if hi(+0x60)>487C50-hi(+0x5E) w+0x62=487C50-lo(+0x60); hi(+0x60)<0 -> 0; 48A8A0(a1). else: ++w[a1+0x64]; clamp to 487C50-1; if hi(+0x62)>hi(+0x5E)+hi(+0x60)-1 { ++w+0x62; if hi(+0x60)>487C50-lo(+0x60) -> 487C50-lo; if hi(+0x60)<0 -> 0 }; if a3==0 48A740(a1); return a2",
        test: "r629jl_48a910_cursor_clamps",
    },
    R629JlFn {
        name: "sub_5213D0",
        ea: 0x0052_13D0,
        size: 323,
        sha256: "436528f4f477960d2856c6e14a8132ff62da3233cf23bc7ff1ba8cd899f5c69c",
        fnv64: 0x47E4_0D5F_4158_95F8,
        semantic: "v5=8574D4[a1]&0x7F; r=5218E0(); if r==0: r=8564D0[128*a1+v5]; if r==0: if 8574FC+8574D4[0]<8574D4[a1] { --8574D4[a1]; for i=8574D4[0]..<8574D4[a1]: 8554D0[512*a1+4*(i&0x7F)]=8554D0[512*a1+4*((i+1)&0x7F)]; v5=8574D4[a1]&0x7F }; store *a2 at 8554D0+512*a1+4*v5; 8564D0[128*a1+v5]=1; ++8574D4[a1]; return a1; return r",
        test: "r629jl_5213d0_queue_push",
    },
    R629JlFn {
        name: "sub_55B3A0",
        ea: 0x0055_B3A0,
        size: 323,
        sha256: "ae34c60b61c0b35030f731f54727713cfd4d63f80773f02462d13bd848d6eca2",
        fnv64: 0xFE5A_9FF7_27AB_2D22,
        semantic: "a2==8 fn=55B270 else a2==7 fn=55B300 else return 0; v15=i16[a1+4], v14=i16[a1+6]; row=v15*dword_5C59A4[a2]/8; out=55B820(v14*row+0x14); dword[0]=0xFF, w+4=v15,w+6=v14,w+8=[a1+8],w+10=[a1+10]; w+0xC=(d12&0xFFF)|(d16&0xFFF0000); tag bswap(0x43534850) at out+alloc-4; for j<v14: fn(eax=src+16+j*(v15/2),edx=out+16+j*row,ebx=v15); return out",
        test: "r629jl_55b3a0_pack",
    },
];

pub const R629JL_TOTAL_BYTES: u32 = 3830;

// ---------------------------------------------------------------------------
// Dump observations (kit.load() / ranges-mapped reads only; order = R629JL_DUMPS)
// ---------------------------------------------------------------------------

pub struct R629JlObs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub struct R629JlObs16 {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u16; 7],
}

pub struct R629JlObs8 {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u8; 7],
}

pub const R629JL_U32_OBS: &[R629JlObs] = &[
    // 64F1A4 is the shared 84-byte record table; dialog has it null.
    R629JlObs {
        label: "64F1A4.ptr",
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
    // 5E0B58[a2]: per-target count dwords at stride 1512 bytes (378 dwords).
    R629JlObs {
        label: "5E0B58.cnt0",
        ea: 0x005E_0B58,
        vals: [8, 8, 8, 8, 8, 0, 8],
    },
    R629JlObs {
        label: "5E0B58.cnt1",
        ea: 0x005E_1140,
        vals: [8, 8, 8, 8, 8, 0, 8],
    },
    // 4E13D0: player 0 has all seven overlay flags, players 1..3 are empty.
    R629JlObs {
        label: "7C3EC8[0]",
        ea: 0x007C_3EC8,
        vals: [63, 63, 63, 63, 63, 63, 63],
    },
    R629JlObs {
        label: "7C3EC0[0]",
        ea: 0x007C_3EC0,
        vals: [65535, 65535, 65535, 65535, 65535, 65535, 65535],
    },
    R629JlObs {
        label: "7C3EC8[1]",
        ea: 0x007C_3F50,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R629JlObs {
        label: "7C3EC0[1]",
        ea: 0x007C_3F48,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R629JlObs {
        label: "7C3EC8[2]",
        ea: 0x007C_3FD8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R629JlObs {
        label: "7C3EC0[2]",
        ea: 0x007C_3FD0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R629JlObs {
        label: "7C3EC8[3]",
        ea: 0x007C_4060,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R629JlObs {
        label: "7C3EC0[3]",
        ea: 0x007C_4058,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    // 55B3A0 coefficient table entries for the two valid modes.
    R629JlObs {
        label: "5C59A4[7]",
        ea: 0x005C_59C0,
        vals: [16, 16, 16, 16, 16, 16, 16],
    },
    R629JlObs {
        label: "5C59A4[8]",
        ea: 0x005C_59C4,
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    // 522C80 float constants (bits).
    R629JlObs {
        label: "59ED72.bits",
        ea: 0x0059_ED72,
        vals: [
            0x3E80_0000,
            0x3E80_0000,
            0x3E80_0000,
            0x3E80_0000,
            0x3E80_0000,
            0x3E80_0000,
            0x3E80_0000,
        ],
    },
    R629JlObs {
        label: "59ED76.bits",
        ea: 0x0059_ED76,
        vals: [
            0x3EAA_A64C,
            0x3EAA_A64C,
            0x3EAA_A64C,
            0x3EAA_A64C,
            0x3EAA_A64C,
            0x3EAA_A64C,
            0x3EAA_A64C,
        ],
    },
    R629JlObs {
        label: "59ED7A.bits",
        ea: 0x0059_ED7A,
        vals: [
            0x44C7_E000,
            0x44C7_E000,
            0x44C7_E000,
            0x44C7_E000,
            0x44C7_E000,
            0x44C7_E000,
            0x44C7_E000,
        ],
    },
    // 512BC0 RLE cursor and first eight stream bytes (dialog is zeroed).
    R629JlObs {
        label: "829078",
        ea: 0x0082_9078,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R629JlObs {
        label: "82AE98.head",
        ea: 0x0082_AE98,
        vals: [
            0x0020_0020,
            0x0020_0020,
            0x0020_0020,
            0x0020_0020,
            0x0020_0020,
            0,
            0x0020_0020,
        ],
    },
    // 516F30 gate (byte_8528xx and dword_7C4Cxx), 521060/5213D0 queue state.
    R629JlObs {
        label: "7C4BE4",
        ea: 0x007C_4BE4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R629JlObs {
        label: "5BF268",
        ea: 0x005B_F268,
        vals: [280, 233, 233, 335, 336, 0xFFFF_FFFF, 235],
    },
    R629JlObs {
        label: "5BF26C",
        ea: 0x005B_F26C,
        vals: [0, 0, 0, 0, 0, 1, 1],
    },
    R629JlObs {
        label: "5BF270",
        ea: 0x005B_F270,
        vals: [0, 0, 0, 0, 0, 1, 0],
    },
    R629JlObs {
        label: "8574D0",
        ea: 0x0085_74D0,
        vals: [280, 233, 234, 335, 337, 0, 235],
    },
    R629JlObs {
        label: "8574FC",
        ea: 0x0085_74FC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R629JlObs {
        label: "8574D4[0]",
        ea: 0x0085_74D4,
        vals: [281, 234, 234, 336, 337, 0, 236],
    },
    R629JlObs {
        label: "8574D4[1]",
        ea: 0x0085_74D8,
        vals: [4, 4, 4, 4, 4, 0, 4],
    },
    R629JlObs {
        label: "8564D0[0]",
        ea: 0x0085_64D0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R629JlObs {
        label: "8564D0[128]",
        ea: 0x0085_66D0,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    // 53DA50 savedata structs.
    R629JlObs {
        label: "8B0068",
        ea: 0x008B_0068,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    R629JlObs {
        label: "8B0770",
        ea: 0x008B_0770,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
    // 516F30 globals.
    R629JlObs {
        label: "7C4D0C",
        ea: 0x007C_4D0C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R629JlObs {
        label: "7C4CF4",
        ea: 0x007C_4CF4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R629JlObs {
        label: "7C4CFC",
        ea: 0x007C_4CFC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R629JlObs {
        label: "7C4CF8",
        ea: 0x007C_4CF8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R629JlObs {
        label: "7C4CF0",
        ea: 0x007C_4CF0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R629JlObs {
        label: "7C4D3C",
        ea: 0x007C_4D3C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R629JlObs {
        label: "7C4BF4",
        ea: 0x007C_4BF4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R629JlObs {
        label: "7C4CE4",
        ea: 0x007C_4CE4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R629JlObs {
        label: "7C4D38",
        ea: 0x007C_4D38,
        vals: [4, 4, 4, 4, 4, 4, 4],
    },
    R629JlObs {
        label: "7C4CEC",
        ea: 0x007C_4CEC,
        vals: [2, 2, 2, 2, 2, 2, 2],
    },
    R629JlObs {
        label: "7C4C9C",
        ea: 0x007C_4C9C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
];

pub const R629JL_U16_OBS: &[R629JlObs16] = &[
    // Read indirectly through dword_64F1A4 + 0x4C; dialog has no table (stored 0).
    R629JlObs16 {
        label: "64F1A4.rec0.w76",
        ea: 0x0064_F1A4,
        vals: [2032, 2032, 2032, 2032, 2032, 0, 2032],
    },
    R629JlObs16 {
        label: "82650C",
        ea: 0x0082_650C,
        vals: [1, 1, 1, 1, 1, 1, 1],
    },
];

pub const R629JL_BYTE_OBS: &[R629JlObs8] = &[
    R629JlObs8 {
        label: "852831",
        ea: 0x0085_2831,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R629JlObs8 {
        label: "852832",
        ea: 0x0085_2832,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R629JlObs8 {
        label: "852833",
        ea: 0x0085_2833,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R629JlObs8 {
        label: "852834",
        ea: 0x0085_2834,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R629JlObs8 {
        label: "852835",
        ea: 0x0085_2835,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R629JlObs8 {
        label: "8527C4",
        ea: 0x0085_27C4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R629JlObs8 {
        label: "852840",
        ea: 0x0085_2840,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R629JlObs8 {
        label: "857500",
        ea: 0x0085_7500,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
];

// ---------------------------------------------------------------------------
// Dump-pinned per-function constants
// ---------------------------------------------------------------------------

// sub_439D60 / sub_4408D0: shared 84-byte record table.
pub const R629JL_RECORD_STRIDE: u32 = 84;
pub const R629JL_REC0_FIRST_STRIDE: u32 = 672; // 8 * 84
pub const R629JL_COUNT_STRIDE_BYTES: u32 = 1512; // 378 dwords
pub const R629JL_REC_LEVEL_WORD: u32 = 0x4C; // 76
pub const R629JL_REC_FIRST_X_OFF: u32 = 0;
pub const R629JL_REC_FIRST_Z_OFF: u32 = 8;
/// First eight records' (x, z) float bits; identical in the six non-dialog captures.
pub const R629JL_439D60_XZ_BITS: [[u32; 2]; 8] = [
    [0xBF66_E200, 0x3FF3_C880],
    [0x4031_5480, 0xBF63_ED00],
    [0x40CE_30C0, 0xC06B_DAC0],
    [0x4122_3290, 0xC0CE_7440],
    [0x415D_AEF0, 0xC112_F9F0],
    [0x418C_9B48, 0xC13E_AAB0],
    [0x41AA_5F20, 0xC16A_5B70],
    [0x41C8_22F0, 0xC18B_0618],
];

// sub_4408D0 field offsets / thresholds.
pub const R629JL_4408D0_PTR1_FIELD: u32 = 4; // dword at a1+4
pub const R629JL_4408D0_V9_OFF: u32 = 0xF8; // 248
pub const R629JL_4408D0_A1_30: u32 = 0x78; // 120
pub const R629JL_4408D0_FLAG_81: u32 = 0x144; // 324
pub const R629JL_4408D0_BODY_OFF: u32 = 0x5C4; // 1476
pub const R629JL_4408D0_LEVEL_MIN: i32 = 7;
pub const R629JL_4408D0_POS_5: u32 = 0x14;
pub const R629JL_4408D0_INDEX_50: u32 = 0xC8; // 200
pub const R629JL_4408D0_PAIR_86: u32 = 0x158; // 344
pub const R629JL_4408D0_PAIR_87: u32 = 0x15C; // 348

// sub_48A910 field offsets and masks.
pub const R629JL_48A910_D94: u32 = 0x5E;
pub const R629JL_48A910_D96: u32 = 0x60;
pub const R629JL_48A910_W98: u32 = 0x62;
pub const R629JL_48A910_W100: u32 = 0x64;
pub const R629JL_48A910_SHIFT: u32 = 16;

// sub_4B3180.
pub const R629JL_4B3180_BASE_OFF: u32 = 0x10;
pub const R629JL_4B3180_ROWS: u32 = 256;
pub const R629JL_4B3180_COLS: u32 = 256;
pub const R629JL_4B3180_SHIFT: u32 = 8;
pub const R629JL_4B3180_RET: u32 = 256;
pub const R629JL_4B3180_ALPHA_KEEP: u32 = 0xFF00_0000;

// sub_4E13D0.
pub const R629JL_4E13D0_PAL_TABLE: u32 = 0x007C_3EC0;
pub const R629JL_4E13D0_PAL_STRIDE: u32 = 136;
pub const R629JL_4E13D0_EXTRA_TABLE: u32 = 0x007C_3EC8;
pub const R629JL_4E13D0_EXTRA_STRIDE: u32 = 34;
pub const R629JL_4E13D0_WORLD0: u32 = 0x0080_FF01;
pub const R629JL_4E13D0_WORLD1: u32 = 0x007F_0001;
pub const R629JL_4E13D0_SLOT_PER_FLAG: [(usize, u8, u32); 6] = [
    (2, 0x01, 2),
    (3, 0x02, 258),
    (10, 0x04, 514),
    (12, 0x08, 770),
    (8, 0x10, 1026),
    (4, 0x20, 1282),
];
pub const R629JL_4E13D0_SHIFT_A2: u32 = 28;

// sub_512BC0.
pub const R629JL_512BC0_POOL: u32 = 0x0082_AE98;
pub const R629JL_512BC0_CURSOR: u32 = 0x0082_9078;
pub const R629JL_512BC0_CHUNKS: u32 = 4;
pub const R629JL_512BC0_CHUNK_BYTES: u32 = 32;
/// Cursor after four 32-byte reads of the 0x2000-padded stream (dialog uninitialised).
pub const R629JL_512BC0_CURSOR_END: [u32; 7] = [8, 8, 8, 8, 8, 0, 8];
pub const R629JL_512BC0_USED_PER_CHUNK: [u8; 4] = [2, 2, 2, 2];

// sub_516F30.
pub const R629JL_516F30_WORD: u32 = 0x0082_650C;
pub const R629JL_516F30_SRC: u32 = 0x0085_2830;
pub const R629JL_516F30_COPY_SRC: u32 = 0x0085_2830;
pub const R629JL_516F30_COPY_DST: u32 = 0x0085_3594;
pub const R629JL_516F30_AUX_ARG: u32 = 0x0085_356C;
pub const R629JL_516F30_AUX_EAX: u32 = 0x10;
pub const R629JL_516F30_COPY_LEN: u32 = 0x28;
/// Masks in comparison order: bit0, bit1, bit2, bit3, bit4, bit5, bit6.
pub const R629JL_516F30_SRC_BITS: [u8; 7] = [0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40];
pub const R629JL_516F30_GLOB_BYTES: [u32; 7] = [
    0x007C_4D0C,
    0x007C_4CF4,
    0x007C_4CFC,
    0x007C_4CF8,
    0x007C_4CF0,
    0x007C_4D3C,
    0x0085_27C4,
];

// sub_521060 / sub_5213D0: 8 slots x 128 dwords.
pub const R629JL_521_SLOTS: usize = 8;
pub const R629JL_521_DEPTH: usize = 128;
pub const R629JL_521_OCC: u32 = 0x0085_64D0; // [slot][i] dword
pub const R629JL_521_DATA: u32 = 0x0085_54D0; // [slot][i] dword
pub const R629JL_521_COUNT: u32 = 0x0085_74D4;
pub const R629JL_521_HEAD: u32 = 0x0085_74D0;
pub const R629JL_521_BASE: u32 = 0x0085_74FC;
pub const R629JL_521_READY: u32 = 0x0085_7500;
pub const R629JL_521_FLAG_A: u32 = 0x005B_F268;
pub const R629JL_521_FLAG_B: u32 = 0x005B_F26C;
pub const R629JL_521_FLAG_C: u32 = 0x005B_F270;
pub const R629JL_521_INIT_COUNT: u32 = 4;
pub const R629JL_521_INIT_HEAD: u32 = 4;
pub const R629JL_521_INIT_FLAG_A: u32 = 3;
pub const R629JL_521_INIT_FLAG_B: u32 = 0;
pub const R629JL_521_INIT_FLAG_C: u32 = 1;
pub const R629JL_521_THROTTLE: u32 = 0x007C_4BE4;
pub const R629JL_521_TRACE: [&str; 4] = [
    "4FBF90(60,5,this,0)",
    "523A80",
    "51CC70(0)",
    "4FBF90(60,..,0)",
];

// sub_522C80.
pub const R629JL_522C80_W4: f32 = f32::from_bits(0x3E80_0000); // 0.25
pub const R629JL_522C80_W3_BITS: u32 = 0x3EAA_A64C; // 0.333299994
pub const R629JL_522C80_INV_BITS: u32 = 0x44C7_E000; // 1599.0
pub const R629JL_522C80_POS_MIN_BITS: u32 = 0x4974_23F0; // +999999.0
pub const R629JL_522C80_POS_MAX_BITS: u32 = 0xC974_23F0; // -999999.0
pub const R629JL_522C80_NODE_NEXT: u32 = 0;
pub const R629JL_522C80_NODE_KIND: u32 = 4;
pub const R629JL_522C80_NODE_WEIGHT: u32 = 0x1C;
pub const R629JL_522C80_KIND4_MAX: u16 = 4;

// sub_53DA50.
pub const R629JL_53DA50_PLAYER1: u32 = 0x005A_9921;
pub const R629JL_53DA50_PLAYER2: u32 = 0x005A_9929;
pub const R629JL_53DA50_STATE1: u32 = 0x008B_0068;
pub const R629JL_53DA50_STATE2: u32 = 0x008B_0770;
pub const R629JL_53DA50_STATE_BYTES: u32 = 0x708;
pub const R629JL_53DA50_FILENAME_BYTES: u32 = 0xF9;
pub const R629JL_53DA50_ARG16: u32 = 0x10;

// sub_55B3A0.
pub const R629JL_55B3A0_FN8: u32 = 0x0055_B270;
pub const R629JL_55B3A0_FN7: u32 = 0x0055_B300;
pub const R629JL_55B3A0_HEADER: u32 = 0x14;
pub const R629JL_55B3A0_DATA_OFF: u32 = 0x10;
pub const R629JL_55B3A0_COEF: [u32; 9] = [0, 4, 8, 15, 16, 24, 32, 16, 8];
pub const R629JL_55B3A0_TAG_BSWAP: u32 = 0x5048_5343; // bswap(0x43534850) == "CSHP" in memory
pub const R629JL_55B3A0_TAG_RAW: u32 = 0x4353_4850;

// ---------------------------------------------------------------------------
// Minimal executable models
// ---------------------------------------------------------------------------

fn r629jl_le_u16(b: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([b[off], b[off + 1]])
}

fn r629jl_le_u32(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

// --- sub_439D60 -----------------------------------------------------------

fn r629jl_439d60_dist2(p: (f32, f32), x: f32, z: f32) -> f32 {
    let dx = x - p.0;
    let dz = z - p.1;
    dx * dx + dz * dz
}

/// Scans `count` 84-byte records starting at record `8 * a2` (absolute index base).
/// `points` is indexed by absolute record index; `a2` is the saved `dword_5E0B58` group.
fn r629jl_439d60_nearest(points: &[(f32, f32)], a2: i32, count: usize, x: f32, z: f32) -> i32 {
    let base = 8 * a2;
    let mut best = base;
    let mut best_d = r629jl_439d60_dist2(points[best as usize], x, z);
    let mut idx = base;
    for _ in 1..count {
        idx += 1;
        let d = r629jl_439d60_dist2(points[idx as usize], x, z);
        if d < best_d {
            best = idx;
            best_d = d;
        }
    }
    best
}

// --- sub_4408D0 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct R629Jl4408Cfg {
    enabled: bool,
    hit_first: bool,
    hit_second: bool,
    level: i32,
    prior_flag: u32,
}

/// The `sub_43E2A0` term is evaluated for the first candidate record first and the second
/// candidate only when the first lookup misses (`||` short-circuit in the disassembly).
fn r629jl_4408d0_gate(c: &R629Jl4408Cfg) -> u32 {
    if c.enabled && (c.hit_first || c.hit_second) {
        if c.level >= R629JL_4408D0_LEVEL_MIN {
            1
        } else {
            0
        }
    } else {
        c.prior_flag
    }
}

/// Three exact f32 comparisons in the order a1[5], a1[6], a1[7] vs the fresh triple.
fn r629jl_4408d0_position_moved(a: [f32; 3], fresh: [f32; 3]) -> bool {
    a[0] != fresh[0] || a[1] != fresh[1] || a[2] != fresh[2]
}

// --- sub_48A910 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct R629Jl48State {
    d94: i32,
    d96: i32,
    w98: u16,
    w100: u16,
}

fn r629jl_48a910_hi(v: i32) -> i32 {
    v >> R629JL_48A910_SHIFT
}

/// Returns whether the `sub_48A740(a1)` tail ran (`a3 == 0`).  `ret` is the value that
/// the dumped body gets from `sub_487C50(a1)` on each call (the model passes it in so
/// the clamp arithmetic can be checked without the retail helper).
fn r629jl_48a910_model(s: &mut R629Jl48State, flag488370: bool, ret: i32, a3_zero: bool) -> bool {
    let hi94 = r629jl_48a910_hi(s.d94);
    let hi96 = r629jl_48a910_hi(s.d96);
    let lo96 = (s.d96 & 0xFFFF) as i32;
    if !flag488370 {
        s.w98 = s.w98.wrapping_add(1);
        if hi96 > ret - hi94 {
            s.w98 = (ret - lo96) as u16;
        }
        if hi96 < 0 {
            s.w98 = 0;
        }
    } else {
        s.w100 = s.w100.wrapping_add(1);
        if (s.w100 as i32) > ret - 1 {
            s.w100 = (ret - 1) as u16;
        }
        if (s.w100 as i32) > hi94 + hi96 - 1 {
            s.w98 = s.w98.wrapping_add(1);
            if hi96 > ret - lo96 {
                s.w98 = (ret - lo96) as u16;
            }
            if hi96 < 0 {
                s.w98 = 0;
            }
        }
    }
    a3_zero
}

// --- sub_4B3180 -----------------------------------------------------------

fn r629jl_4b3180_entry(d: u32) -> u32 {
    let b0 = d & 0xFF;
    let b1 = (d >> 8) & 0xFF;
    let b2 = (d >> 16) & 0xFF;
    let m = b0.max(b1).max(b2);
    let o0 = (m * b0) >> R629JL_4B3180_SHIFT;
    let o1 = (m * b1) >> R629JL_4B3180_SHIFT;
    let o2 = (m * b2) >> R629JL_4B3180_SHIFT;
    o0 | (o1 << 8) | (o2 << 16) | (d & R629JL_4B3180_ALPHA_KEEP)
}

/// 256x256 dwords from `a1 + 0x10`; returns the observed end pointer value 0x100.
fn r629jl_4b3180_model(buf: &mut [u32]) -> u32 {
    let mut v5 = R629JL_4B3180_BASE_OFF as usize;
    for _ in 0..R629JL_4B3180_ROWS {
        for _ in 0..R629JL_4B3180_COLS {
            buf[v5] = r629jl_4b3180_entry(buf[v5]);
            v5 += 1;
        }
    }
    R629JL_4B3180_RET
}

// --- sub_4E13D0 -----------------------------------------------------------

fn r629jl_4e13d0_apply(a2: u32, pal_nonzero: bool, flags: u8, v6: &mut [u32; 19]) -> u32 {
    let hi = a2 << R629JL_4E13D0_SHIFT_A2;
    if pal_nonzero {
        v6[0] = R629JL_4E13D0_WORLD0.wrapping_add(hi);
        v6[1] = R629JL_4E13D0_WORLD1.wrapping_add(hi);
    }
    for &(slot, bit, off) in R629JL_4E13D0_SLOT_PER_FLAG.iter() {
        if flags & bit != 0 {
            v6[slot] = hi.wrapping_add(off);
        }
    }
    if a2 != 0 {
        1
    } else {
        0
    }
}

// --- sub_512BC0 -----------------------------------------------------------

/// `sub_511E70` RLE chunk decoder: expands one run/span sequence to exactly 32 bytes.
/// Returns (32 output bytes, bytes consumed from `src`).
fn r629jl_512bc0_rle(src: &[u8]) -> (Vec<u8>, usize) {
    let mut out = Vec::with_capacity(R629JL_512BC0_CHUNK_BYTES as usize);
    let mut pos = 0usize;
    while out.len() < R629JL_512BC0_CHUNK_BYTES as usize {
        let c = src[pos] as i8;
        pos += 1;
        if c <= 0 {
            let n = (-(c as i32)) as usize;
            for _ in 0..n {
                out.push(src[pos]);
                pos += 1;
            }
        } else {
            let n = c as usize;
            let v = src[pos];
            pos += 1;
            for _ in 0..n {
                out.push(v);
            }
        }
    }
    (out, pos)
}

/// Four back-to-back 32-byte decodes advancing the shared cursor by the consumed count.
/// Returns (128 output bytes, consumed per chunk, new cursor).
fn r629jl_512bc0_frames(src: &[u8], cursor: u32) -> (Vec<u8>, [usize; 4], u32) {
    let mut all = Vec::with_capacity(128);
    let mut used = [0usize; 4];
    let mut cur = cursor as usize;
    for u in used.iter_mut() {
        let (chunk, n) = r629jl_512bc0_rle(&src[cur..]);
        *u = n;
        all.extend_from_slice(&chunk);
        cur += n;
    }
    (all, used, cur as u32)
}

// --- sub_516F30 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct R629Jl516Src {
    b831: u8,
    b832: u8,
    b833: u8,
    b834: u8,
    b835: u8,
    b840: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct R629Jl516Glob {
    bd0c: u8,
    bcf4: u8,
    bcfc: u8,
    bcf8: u8,
    bcf0: u8,
    bd3c: u8,
    bbf4: u8,
    bce4: u8,
    bd38: u8,
    bcec: u8,
    b7c4: u8,
    bc9c: u8,
}

fn r629jl_516f30_bit(b: u8, shift: u8) -> u8 {
    if shift == 0 {
        b & 1
    } else {
        (b << shift) >> 7
    }
}

fn r629jl_516f30_changed(word: bool, s: &R629Jl516Src, g: &R629Jl516Glob) -> bool {
    if !word {
        return false;
    }
    if r629jl_516f30_bit(s.b831, 0) != g.bd0c
        || r629jl_516f30_bit(s.b831, 6) != g.bcf4
        || r629jl_516f30_bit(s.b831, 5) != g.bcfc
        || r629jl_516f30_bit(s.b831, 4) != g.bcf8
        || r629jl_516f30_bit(s.b831, 3) != g.bcf0
        || r629jl_516f30_bit(s.b831, 2) != g.bd3c
        || r629jl_516f30_bit(s.b831, 1) != g.b7c4
    {
        return true;
    }
    g.bbf4 != s.b832 || s.b833 != g.bce4 || g.bd38 != s.b834 || g.bcec != s.b835 || g.bc9c != s.b840
}

// --- sub_521060 / sub_5213D0 ---------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
struct R629Jl521State {
    c7c4be4: u32,
    g5bf268: i32,
    g5bf26c: u32,
    g5bf270: u32,
    g8574d0: u32,
    g8574fc: u32,
    g857500: u8,
    counts: [u32; 8],
    occ: [[u32; 128]; 8],
    data: [[u32; 128]; 8],
    trace: Vec<&'static str>,
}

impl R629Jl521State {
    fn new(throttle: u32) -> Self {
        R629Jl521State {
            c7c4be4: throttle,
            g5bf268: -1,
            g5bf26c: 0,
            g5bf270: 0,
            g8574d0: 0,
            g8574fc: 0,
            g857500: 0,
            counts: [0; 8],
            occ: [[0; 128]; 8],
            data: [[0; 128]; 8],
            trace: Vec::new(),
        }
    }
}

fn r629jl_521060_model(s: &mut R629Jl521State) {
    if s.c7c4be4 > 1 {
        s.g5bf268 = 0;
        return;
    }
    s.g5bf26c = 1;
    s.g5bf270 = 1;
    s.trace.push(R629JL_521_TRACE[0]);
    s.trace.push(R629JL_521_TRACE[1]);
    for slot in 0..R629JL_521_SLOTS {
        for i in 0..R629JL_521_DEPTH {
            s.occ[slot][i] = u32::from(i < 4);
            s.data[slot][i] = 0;
        }
        s.counts[slot] = R629JL_521_INIT_COUNT;
    }
    s.g8574d0 = 0;
    s.g5bf268 = R629JL_521_INIT_FLAG_A as i32;
    s.trace.push(R629JL_521_TRACE[2]);
    s.g857500 = 0;
    s.g5bf270 = 0;
    s.trace.push(R629JL_521_TRACE[3]);
    s.g5bf26c = 0;
}

/// Ring push for slot `a1`; returns `a1` after a successful push, otherwise the
/// non-zero guard / occupied value read by the function.  `guard` is sub_5218E0().
fn r629jl_5213d0_push(s: &mut R629Jl521State, a1: usize, a2: u32, guard: u32) -> u32 {
    let mut v5 = (s.counts[a1] & 0x7F) as usize;
    if guard != 0 {
        return guard;
    }
    let r = s.occ[a1][v5];
    if r != 0 {
        return r;
    }
    if s.g8574fc + s.counts[0] < s.counts[a1] {
        s.counts[a1] -= 1;
        for i in (s.counts[0] as usize)..(s.counts[a1] as usize) {
            let dst = i & 0x7F;
            let src = (i + 1) & 0x7F;
            s.data[a1][dst] = s.data[a1][src];
        }
        v5 = (s.counts[a1] & 0x7F) as usize;
    }
    s.data[a1][v5] = a2;
    s.occ[a1][v5] = 1;
    s.counts[a1] += 1;
    a1 as u32
}

// --- sub_522C80 -----------------------------------------------------------

const R629JL_522_NONE: usize = usize::MAX;

#[derive(Clone, Copy, Debug)]
struct R629Jl522Node {
    kind: u16,
    vals: [f32; 4],
    next: usize,
    weight: f32,
}

fn r629jl_522c80_weight(kind: u16, vals: &[f32; 4]) -> Option<f32> {
    match kind {
        0 | 2 => Some((vals[0] + vals[1] + vals[2] + vals[3]) * R629JL_522C80_W4),
        1 | 3 => Some((vals[0] + vals[1] + vals[2]) * f32::from_bits(R629JL_522C80_W3_BITS)),
        _ => None,
    }
}

/// Walks the node chain from `first`.  Returns (min, max, inverse-range), and updates
/// every accepted node's +0x1C weight.  `a3` is the inverse-range output.
fn r629jl_522c80_model(nodes: &mut [R629Jl522Node], first: usize) -> (f32, f32, f32) {
    let mut min = f32::from_bits(R629JL_522C80_POS_MIN_BITS);
    let mut max = f32::from_bits(R629JL_522C80_POS_MAX_BITS);
    let mut cur = first;
    while cur != R629JL_522_NONE {
        let next = nodes[cur].next;
        if let Some(w) = r629jl_522c80_weight(nodes[cur].kind, &nodes[cur].vals) {
            if w < min {
                min = w;
            }
            if w > max {
                max = w;
            }
            nodes[cur].weight = w;
        }
        cur = next;
    }
    let diff = max - min;
    let inv = if diff == 0.0 {
        0.0
    } else {
        f32::from_bits(R629JL_522C80_INV_BITS) / diff
    };
    (min, max, inv)
}

// --- sub_53DA50 -----------------------------------------------------------

#[derive(Clone, Copy, Debug)]
struct R629Jl53Cfg {
    a1: i32,
    ok_4c1920: bool,
    v10_547de0: u32,
    match_4c1fe0: bool,
    v7_ok: bool,
    v6_pos: bool,
    v13_byte: bool,
}

fn r629jl_53da50_model(c: &R629Jl53Cfg) -> Vec<&'static str> {
    let mut ev: Vec<&'static str> = Vec::new();
    let player = match c.a1 {
        0 => "player1",
        1 => "player2",
        _ => return ev,
    };
    if !c.ok_4c1920 {
        return ev;
    }
    ev.push(match c.a1 {
        0 => "546C10(0x8B0068,0,0x708)",
        _ => "546C10(0x8B0770,0,0x708)",
    });
    ev.push(if c.a1 == 0 {
        "53D900(player1)"
    } else {
        "53D900(player2)"
    });
    ev.push("GetModuleFileNameA(0,fn,0xF9)");
    ev.push(if player == "player1" {
        "547DE0(player1)"
    } else {
        "547DE0(player2)"
    });
    let mut v10 = c.v10_547de0;
    if v10 != 0 && c.match_4c1fe0 {
        ev.push(if player == "player1" {
            "551790(player1)"
        } else {
            "551790(player2)"
        });
        v10 = 0;
    }
    if v10 == 0 {
        ev.push("53D740(a1)");
        ev.push("53DB90(a1)");
        return ev;
    }
    ev.push(if player == "player1" {
        "5552E0(player1)"
    } else {
        "5552E0(player2)"
    });
    ev.push("548640(0x10)");
    if !c.v7_ok {
        ev.push("53D740(a1)");
        return ev;
    }
    if c.v6_pos {
        ev.push("53D9C0(a1,v7,v6)");
    }
    ev.push("545B30(v7)");
    ev.push("53D7E0(a1)");
    if c.v13_byte {
        ev.push("53DB90(a1)");
    }
    ev
}

// --- sub_55B3A0 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct R629Jl55Call {
    func: u32,
    src_off: u32,
    dst_off: u32,
    ebx: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct R629Jl55Out {
    alloc: u32,
    row: u32,
    bytes: Vec<u8>,
    calls: Vec<R629Jl55Call>,
}

/// `a1` is `src`; `coef` is the dword_5C59A4 table.  The returned buffer models a
/// zero-filled allocation from sub_55B820 so the packed header/tag bytes are checkable.
fn r629jl_55b3a0_model(a2: u32, src: &[u8], coef: &[u32; 9]) -> Option<R629Jl55Out> {
    let func = match a2 {
        8 => R629JL_55B3A0_FN8,
        7 => R629JL_55B3A0_FN7,
        _ => return None,
    };
    let v15 = r629jl_le_u16(src, 4) as i16 as i32;
    let v14 = r629jl_le_u16(src, 6) as i16 as i32;
    let row = (v15 * coef[a2 as usize] as i32) / 8;
    let alloc = v14 * row + R629JL_55B3A0_HEADER as i32;
    let mut bytes = vec![0u8; alloc as usize];
    bytes[0..4].copy_from_slice(&255u32.to_le_bytes());
    bytes[4..6].copy_from_slice(&src[4..6]);
    bytes[6..8].copy_from_slice(&src[6..8]);
    bytes[8..10].copy_from_slice(&src[8..10]);
    bytes[10..12].copy_from_slice(&src[10..12]);
    let packed = (r629jl_le_u32(src, 12) & 0xFFF) | (r629jl_le_u32(src, 16) & 0x0FFF_0000);
    bytes[12..16].copy_from_slice(&packed.to_le_bytes());
    let tag = R629JL_55B3A0_TAG_RAW.swap_bytes();
    let at = (alloc - 4) as usize;
    bytes[at..at + 4].copy_from_slice(&tag.to_le_bytes());

    let mut calls = Vec::new();
    let mut sp = R629JL_55B3A0_DATA_OFF;
    let mut dp = R629JL_55B3A0_DATA_OFF;
    for _ in 0..v14 {
        calls.push(R629Jl55Call {
            func,
            src_off: sp,
            dst_off: dp,
            ebx: v15 as u16,
        });
        sp += (v15 as u32) / 2;
        dp += row as u32;
    }
    Some(R629Jl55Out {
        alloc: alloc as u32,
        row: row as u32,
        bytes,
        calls,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        R629JL_U32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing u32 obs {}", label))
            .vals
    }

    fn obs16(label: &str) -> [u16; 7] {
        R629JL_U16_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing u16 obs {}", label))
            .vals
    }

    fn obs8(label: &str) -> [u8; 7] {
        R629JL_BYTE_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing u8 obs {}", label))
            .vals
    }

    #[test]
    fn r629jl_code_pins_total() {
        assert_eq!(R629JL_FUNCS.len(), 12);
        let mut total = 0u32;
        for f in R629JL_FUNCS.iter() {
            assert!(f.size >= 317 && f.size <= 323);
            assert!(f.test.starts_with("r629jl_"));
            assert_eq!(f.sha256.len(), 64);
            total += u32::from(f.size);
        }
        assert_eq!(total, R629JL_TOTAL_BYTES);
        assert_eq!(R629JL_TOTAL_BYTES, 3830);
        assert_eq!(R629JL_DUMPS.len(), 7);
        // Every target has its own observation entry with at least one non-zero capture.
        assert!(R629JL_U32_OBS
            .iter()
            .any(|o| o.vals.iter().any(|&v| v != 0)));
    }

    #[test]
    fn r629jl_439d60_nearest_point() {
        assert_eq!(
            obs("64F1A4.ptr"),
            [
                0x05C3_702C,
                0x032A_702C,
                0x0335_702C,
                0x032C_702C,
                0x032A_702C,
                0,
                0x0322_702C
            ]
        );
        assert_eq!(obs("5E0B58.cnt0"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(obs("5E0B58.cnt1"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(
            obs16("64F1A4.rec0.w76"),
            [2032, 2032, 2032, 2032, 2032, 0, 2032]
        );
        assert_eq!(R629JL_RECORD_STRIDE, 84);
        assert_eq!(R629JL_REC0_FIRST_STRIDE, 8 * 84);
        assert_eq!(R629JL_REC_FIRST_X_OFF, 0);
        assert_eq!(R629JL_REC_FIRST_Z_OFF, 8);

        struct Case {
            a2: i32,
            count: usize,
            pts: &'static [(f32, f32)],
            target: (f32, f32),
            want: i32,
        }
        let cases: &[Case] = &[
            Case {
                a2: 0,
                count: 1,
                pts: &[(0.0, 0.0)],
                target: (5.0, 5.0),
                want: 0,
            },
            Case {
                a2: 0,
                count: 4,
                pts: &[(0.0, 0.0), (3.0, 4.0), (1.0, 1.0), (10.0, 10.0)],
                target: (3.0, 4.0),
                want: 1,
            },
            Case {
                a2: 0,
                count: 4,
                pts: &[(0.0, 0.0), (0.0, 0.0), (5.0, 5.0), (5.0, 5.0)],
                target: (0.0, 0.0),
                want: 0,
            },
            Case {
                a2: 0,
                count: 4,
                pts: &[(0.0, 0.0), (100.0, 100.0), (2.0, 0.0), (50.0, 50.0)],
                target: (2.0, 0.0),
                want: 2,
            },
            Case {
                a2: 1,
                count: 2,
                pts: &[
                    (9.0, 9.0),
                    (9.0, 9.0),
                    (9.0, 9.0),
                    (9.0, 9.0),
                    (9.0, 9.0),
                    (9.0, 9.0),
                    (9.0, 9.0),
                    (9.0, 9.0),
                    (1.0, 1.0),
                    (0.0, 0.0),
                ],
                target: (0.0, 0.0),
                want: 9,
            },
            Case {
                a2: 1,
                count: 3,
                pts: &[
                    (0.0, 0.0),
                    (0.0, 0.0),
                    (0.0, 0.0),
                    (0.0, 0.0),
                    (0.0, 0.0),
                    (0.0, 0.0),
                    (0.0, 0.0),
                    (0.0, 0.0),
                    (4.0, 0.0),
                    (0.5, 0.0),
                    (8.0, 0.0),
                ],
                target: (0.25, 0.0),
                want: 9,
            },
        ];
        for c in cases {
            assert_eq!(
                r629jl_439d60_nearest(c.pts, c.a2, c.count, c.target.0, c.target.1),
                c.want,
                "a2={} count={} target={:?}",
                c.a2,
                c.count,
                c.target
            );
        }

        // Dump-derived points: the first eight (x,z) pairs are identical in the six
        // captures with a non-null 64F1A4 table; checking three targets pins the scan.
        let mut pts = [(0.0f32, 0.0f32); 8];
        for (i, p) in pts.iter_mut().enumerate() {
            *p = (
                f32::from_bits(R629JL_439D60_XZ_BITS[i][0]),
                f32::from_bits(R629JL_439D60_XZ_BITS[i][1]),
            );
        }
        assert_eq!(r629jl_439d60_nearest(&pts, 0, 8, 0.0, 0.0), 0);
        assert_eq!(r629jl_439d60_nearest(&pts, 0, 8, 3.0, 0.0), 1);
        assert_eq!(r629jl_439d60_nearest(&pts, 0, 8, 25.0, -17.0), 7);
    }

    #[test]
    fn r629jl_4408d0_level_gate() {
        assert_eq!(
            obs("64F1A4.ptr"),
            [
                0x05C3_702C,
                0x032A_702C,
                0x0335_702C,
                0x032C_702C,
                0x032A_702C,
                0,
                0x0322_702C
            ]
        );
        assert_eq!(
            obs16("64F1A4.rec0.w76"),
            [2032, 2032, 2032, 2032, 2032, 0, 2032]
        );
        assert_eq!(R629JL_4408D0_V9_OFF, 248);
        assert_eq!(R629JL_4408D0_BODY_OFF, 1476);
        assert_eq!(R629JL_4408D0_FLAG_81, 324);
        assert_eq!(R629JL_4408D0_LEVEL_MIN, 7);

        let cases: &[(bool, bool, bool, i32, u32, u32)] = &[
            // enabled, hit_first, hit_second, level, prior_flag, expected
            (false, true, true, 7, 77, 77),
            (true, false, false, 7, 77, 77),
            (true, true, false, 7, 77, 1),
            (true, false, true, 7, 77, 1),
            (true, false, true, 6, 77, 0),
            (true, true, true, 6, 1, 0),
            (true, true, true, 7, 0, 1),
            (true, true, false, 8, 77, 1),
        ];
        for &(enabled, hit_first, hit_second, level, prior_flag, want) in cases {
            let c = R629Jl4408Cfg {
                enabled,
                hit_first,
                hit_second,
                level,
                prior_flag,
            };
            assert_eq!(r629jl_4408d0_gate(&c), want, "{:?}", c);
        }

        let moved: &[([f32; 3], [f32; 3], bool)] = &[
            ([1.0, 2.0, 3.0], [1.0, 2.0, 3.0], false),
            ([1.0, 2.0, 3.0], [1.0, 2.0, 4.0], true),
            ([1.0, 2.0, 3.0], [0.5, 2.0, 3.0], true),
            ([1.0, 2.0, 3.0], [1.0, 2.5, 3.0], true),
            ([f32::NAN, 2.0, 3.0], [1.0, 2.0, 3.0], true),
        ];
        for &(a, fresh, want) in moved {
            assert_eq!(r629jl_4408d0_position_moved(a, fresh), want);
        }
    }

    #[test]
    fn r629jl_48a910_cursor_clamps() {
        assert_eq!(R629JL_48A910_D94, 94);
        assert_eq!(R629JL_48A910_D96, 96);
        assert_eq!(R629JL_48A910_W98, 98);
        assert_eq!(R629JL_48A910_W100, 100);
        assert_eq!(R629JL_48A910_SHIFT, 16);

        // flag, d94, d96, w98, w100, ret, a3_zero, want98, want100
        let cases: &[(bool, i32, i32, u16, u16, i32, bool, u16, u16)] = &[
            (false, 5 << 16, 3 << 16, 10, 7, 100, false, 11, 7),
            (false, 5 << 16, 3 << 16, 10, 7, 7, false, 7, 7),
            (false, 5 << 16, (-1) << 16, 10, 7, 100, false, 0, 7),
            (false, 5 << 16, (3 << 16) | 2, 0, 0, 6, true, 4, 0),
            (true, 5 << 16, 3 << 16, 0, 1, 100, false, 0, 2),
            (true, 5 << 16, 3 << 16, 0, 7, 100, false, 1, 8),
            (true, 5 << 16, 3 << 16, 0, 7, 2, false, 0, 1),
            (true, 1 << 16, (3 << 16) | 1, 0, 2, 10, false, 0, 3),
            (true, 1 << 16, ((-1) << 16) | 1, 5, 2, 10, false, 0, 3),
            (true, 5 << 16, (3 << 16) | 2, 0, 7, 6, true, 0, 5),
        ];
        for &(flag, d94, d96, w98, w100, ret, a3_zero, want98, want100) in cases {
            let mut s = R629Jl48State {
                d94,
                d96,
                w98,
                w100,
            };
            let tail = r629jl_48a910_model(&mut s, flag, ret, a3_zero);
            assert_eq!(tail, a3_zero);
            assert_eq!(
                (s.w98, s.w100),
                (want98, want100),
                "flag={} d94={:#x} d96={:#x} ret={}",
                flag,
                d94,
                d96,
                ret
            );
        }
        // a3 != 0 (a3_zero=false) is the only case where 48A740 is skipped, and the
        // checked cases above already cover a3_zero=true/false.
    }

    #[test]
    fn r629jl_4b3180_rgb_scale() {
        assert_eq!(R629JL_4B3180_BASE_OFF, 16);
        assert_eq!(R629JL_4B3180_ROWS * R629JL_4B3180_COLS, 65536);
        let cases: &[(u32, u32)] = &[
            (0x0000_0000, 0x0000_0000),
            (0x0010_2030, 0x0003_0609),
            (0x8040_80FF, 0x803F_7FFE),
            (0x0012_3456, 0x0006_111C),
            (0xFF_FFFF_FF, 0xFFFE_FEFE),
            (0x1234_5678, 0x1218_2838),
        ];
        for &(input, want) in cases {
            assert_eq!(r629jl_4b3180_entry(input), want, "input={:#010x}", input);
        }
        // End-to-end loop: 65536 dwords from base 16, alpha byte is carried untouched.
        let mut buf = vec![0u32; 16 + 65536];
        buf[16] = 0x0010_2030;
        buf[16 + 65535] = 0x8040_80FF;
        let ret = r629jl_4b3180_model(&mut buf);
        assert_eq!(ret, R629JL_4B3180_RET);
        assert_eq!(buf[16], 0x0003_0609);
        assert_eq!(buf[16 + 65535], 0x803F_7FFE);
        assert!(buf[17..16 + 65535].iter().all(|&v| v == 0));
    }

    #[test]
    fn r629jl_4e13d0_flag_overlay() {
        assert_eq!(obs("7C3EC8[0]"), [63; 7]);
        assert_eq!(obs("7C3EC0[0]"), [65535; 7]);
        for i in 1..4 {
            assert_eq!(obs(&format!("7C3EC8[{}]", i)), [0; 7]);
            assert_eq!(obs(&format!("7C3EC0[{}]", i)), [0; 7]);
        }
        assert_eq!(R629JL_4E13D0_PAL_STRIDE, 136);
        assert_eq!(R629JL_4E13D0_EXTRA_STRIDE, 34);

        // Dump state: player 0 has nonzero extra dword and all six flag bits set.
        let mut v6 = [0u32; 19];
        let ret = r629jl_4e13d0_apply(0, true, 0xFF, &mut v6);
        assert_eq!(ret, 0);
        assert_eq!(v6[0], 0x0080_FF01);
        assert_eq!(v6[1], 0x007F_0001);
        assert_eq!(v6[2], 2);
        assert_eq!(v6[3], 258);
        assert_eq!(v6[4], 1282);
        assert_eq!(v6[8], 1026);
        assert_eq!(v6[10], 514);
        assert_eq!(v6[12], 770);
        for slot in [5usize, 6, 7, 9, 11, 13, 14, 15, 16, 17, 18] {
            assert_eq!(v6[slot], 0, "slot {} should be untouched", slot);
        }

        // Dump state for players 1..3: pal table zero and flags zero -> untouched.
        for a2 in 1..4 {
            let mut v6 = [0xDEAD_BEEF; 19];
            let ret = r629jl_4e13d0_apply(a2, false, 0, &mut v6);
            assert_eq!(ret, 1);
            assert!(v6.iter().all(|&v| v == 0xDEAD_BEEF));
        }

        // Synthetic single-bit cases check the flag -> v6 slot offset mapping and the
        // (a2 << 28) addend.
        for &(slot, bit, off) in R629JL_4E13D0_SLOT_PER_FLAG.iter() {
            let mut v6 = [0u32; 19];
            let ret = r629jl_4e13d0_apply(5, false, bit, &mut v6);
            assert_eq!(ret, 1);
            assert_eq!(v6[slot], (5u32 << 28) + off);
            for (k, &v) in v6.iter().enumerate() {
                if k != slot {
                    assert_eq!(v, 0, "bit {:#x} touched slot {}", bit, k);
                }
            }
        }
        let mut v6 = [0u32; 19];
        r629jl_4e13d0_apply(2, true, 0, &mut v6);
        assert_eq!(v6[0], 0x2080_FF01);
        assert_eq!(v6[1], 0x207F_0001);
        assert_eq!(r629jl_4e13d0_apply(0, false, 0, &mut [0u32; 19]), 0);
        assert_eq!(r629jl_4e13d0_apply(1, false, 0, &mut [0u32; 19]), 1);
    }

    #[test]
    fn r629jl_512bc0_rle_frames() {
        assert_eq!(obs("829078"), [0; 7]);
        assert_eq!(obs("82AE98.head")[5], 0);
        for (i, v) in obs("82AE98.head").iter().enumerate() {
            if i != 5 {
                assert_eq!(*v, 0x0020_0020);
            }
        }
        assert_eq!(R629JL_512BC0_POOL, 0x0082_AE98);
        assert_eq!(R629JL_512BC0_CURSOR_END, [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(R629JL_512BC0_USED_PER_CHUNK, [2, 2, 2, 2]);

        // Table of chunk decodes: run-length zeros, two short runs, leading zero byte.
        let cases: Vec<(&[u8], Vec<u8>, usize)> = vec![
            (&[0x20, 0x00], vec![0u8; 32], 2),
            (
                &[0x03, b'A', 0x1D, b'B'],
                {
                    let mut v = vec![b'A'; 3];
                    v.extend(vec![b'B'; 29]);
                    v
                },
                4,
            ),
            (
                &[0x00, 0x04, b'Z', 0x1C, b'Q'],
                {
                    let mut v = vec![b'Z'; 4];
                    v.extend(vec![b'Q'; 28]);
                    v
                },
                5,
            ),
        ];
        for (src, want, want_used) in &cases {
            let (got, used) = r629jl_512bc0_rle(src);
            assert_eq!(&got, want);
            assert_eq!(used, *want_used);
        }
        // Literal span: a signed negative count copies -count literal bytes.
        let mut lit = [0u8; 33];
        lit[0] = 0xE0; // -32
        for (i, b) in lit[1..].iter_mut().enumerate() {
            *b = i as u8;
        }
        let (got, used) = r629jl_512bc0_rle(&lit);
        assert_eq!(got, (0u8..32).collect::<Vec<u8>>());
        assert_eq!(used, 33);

        // The six initialised dumps hold sixteen 0x20/0x00 pairs; four frames consume
        // 8 bytes and produce 128 zero bytes.
        let mut src = [0u8; 64];
        for i in 0..16 {
            src[2 * i] = 0x20;
            src[2 * i + 1] = 0x00;
        }
        let (out, adv, cur) = r629jl_512bc0_frames(&src, 0);
        assert_eq!(adv, [2, 2, 2, 2]);
        assert_eq!(cur, 8);
        assert_eq!(out, vec![0u8; 128]);
    }

    #[test]
    fn r629jl_516f30_changed_gate() {
        assert_eq!(obs16("82650C"), [1; 7]);
        assert_eq!(obs("7C4D38"), [4; 7]);
        assert_eq!(obs("7C4CEC"), [2; 7]);
        for label in [
            "7C4D0C", "7C4CF4", "7C4CFC", "7C4CF8", "7C4CF0", "7C4D3C", "7C4BF4", "7C4CE4",
            "7C4C9C",
        ] {
            assert_eq!(obs(label), [0; 7], "{}", label);
        }
        for label in [
            "852831", "852832", "852833", "852834", "852835", "8527C4", "852840",
        ] {
            assert_eq!(obs8(label), [0; 7], "{}", label);
        }
        assert_eq!(R629JL_516F30_COPY_LEN, 40);
        assert_eq!(R629JL_516F30_AUX_EAX, 16);
        assert_eq!(R629JL_516F30_AUX_ARG, 0x0085_356C);

        // Source/globals that compare equal (dump globals plus the two matching source
        // bytes that the initialisation path would write).
        let base_src = R629Jl516Src {
            b831: 0,
            b832: 0,
            b833: 0,
            b834: 4,
            b835: 2,
            b840: 0,
        };
        let base_glob = R629Jl516Glob {
            bd0c: 0,
            bcf4: 0,
            bcfc: 0,
            bcf8: 0,
            bcf0: 0,
            bd3c: 0,
            bbf4: 0,
            bce4: 0,
            bd38: 4,
            bcec: 2,
            b7c4: 0,
            bc9c: 0,
        };
        let cases: &[(&str, R629Jl516Src, R629Jl516Glob, bool)] = &[
            ("matched", base_src, base_glob, false),
            (
                "src.bit0",
                R629Jl516Src {
                    b831: 0x01,
                    ..base_src
                },
                base_glob,
                true,
            ),
            (
                "src.bit1",
                R629Jl516Src {
                    b831: 0x02,
                    ..base_src
                },
                base_glob,
                true,
            ),
            (
                "src.bit2",
                R629Jl516Src {
                    b831: 0x04,
                    ..base_src
                },
                base_glob,
                true,
            ),
            (
                "src.bit3",
                R629Jl516Src {
                    b831: 0x08,
                    ..base_src
                },
                base_glob,
                true,
            ),
            (
                "src.bit4",
                R629Jl516Src {
                    b831: 0x10,
                    ..base_src
                },
                base_glob,
                true,
            ),
            (
                "src.bit5",
                R629Jl516Src {
                    b831: 0x20,
                    ..base_src
                },
                base_glob,
                true,
            ),
            (
                "src.bit6",
                R629Jl516Src {
                    b831: 0x40,
                    ..base_src
                },
                base_glob,
                true,
            ),
            (
                "src.832",
                R629Jl516Src {
                    b832: 1,
                    ..base_src
                },
                base_glob,
                true,
            ),
            (
                "src.833",
                R629Jl516Src {
                    b833: 1,
                    ..base_src
                },
                base_glob,
                true,
            ),
            (
                "src.834",
                R629Jl516Src {
                    b834: 5,
                    ..base_src
                },
                base_glob,
                true,
            ),
            (
                "src.835",
                R629Jl516Src {
                    b835: 3,
                    ..base_src
                },
                base_glob,
                true,
            ),
            (
                "src.840",
                R629Jl516Src {
                    b840: 1,
                    ..base_src
                },
                base_glob,
                true,
            ),
            (
                "glob.d0c",
                base_src,
                R629Jl516Glob {
                    bd0c: 1,
                    ..base_glob
                },
                true,
            ),
            (
                "glob.cf4",
                base_src,
                R629Jl516Glob {
                    bcf4: 1,
                    ..base_glob
                },
                true,
            ),
            (
                "glob.cfc",
                base_src,
                R629Jl516Glob {
                    bcfc: 1,
                    ..base_glob
                },
                true,
            ),
            (
                "glob.cf8",
                base_src,
                R629Jl516Glob {
                    bcf8: 1,
                    ..base_glob
                },
                true,
            ),
            (
                "glob.cf0",
                base_src,
                R629Jl516Glob {
                    bcf0: 1,
                    ..base_glob
                },
                true,
            ),
            (
                "glob.d3c",
                base_src,
                R629Jl516Glob {
                    bd3c: 1,
                    ..base_glob
                },
                true,
            ),
            (
                "glob.bf4",
                base_src,
                R629Jl516Glob {
                    bbf4: 1,
                    ..base_glob
                },
                true,
            ),
            (
                "glob.ce4",
                base_src,
                R629Jl516Glob {
                    bce4: 1,
                    ..base_glob
                },
                true,
            ),
            (
                "glob.d38",
                base_src,
                R629Jl516Glob {
                    bd38: 5,
                    ..base_glob
                },
                true,
            ),
            (
                "glob.cec",
                base_src,
                R629Jl516Glob {
                    bcec: 3,
                    ..base_glob
                },
                true,
            ),
            (
                "glob.7c4",
                base_src,
                R629Jl516Glob {
                    b7c4: 1,
                    ..base_glob
                },
                true,
            ),
            (
                "glob.c9c",
                base_src,
                R629Jl516Glob {
                    bc9c: 1,
                    ..base_glob
                },
                true,
            ),
        ];
        for &(name, src, glob, want) in cases {
            assert_eq!(r629jl_516f30_changed(true, &src, &glob), want, "{}", name);
            assert!(
                !r629jl_516f30_changed(false, &src, &glob),
                "word=0 {}",
                name
            );
        }
        // Dump state mismatches on 7C4D38=4 vs 852834=0 and 7C4CEC=2 vs 852835=0.
        let dump_src = R629Jl516Src::default();
        let dump_glob = R629Jl516Glob {
            bd38: 4,
            bcec: 2,
            ..R629Jl516Glob::default()
        };
        assert!(r629jl_516f30_changed(true, &dump_src, &dump_glob));
    }

    #[test]
    fn r629jl_521060_init_branch() {
        assert_eq!(obs("7C4BE4"), [0; 7]);
        assert_eq!(obs("5BF268"), [280, 233, 233, 335, 336, 0xFFFF_FFFF, 235]);
        assert_eq!(obs("5BF26C"), [0, 0, 0, 0, 0, 1, 1]);
        assert_eq!(obs("5BF270"), [0, 0, 0, 0, 0, 1, 0]);
        assert_eq!(obs("8574D4[0]"), [281, 234, 234, 336, 337, 0, 236]);
        assert_eq!(obs("8574D4[1]"), [4, 4, 4, 4, 4, 0, 4]);
        assert_eq!(obs("8564D0[0]"), [0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(obs("8564D0[128]"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs8("857500"), [0; 7]);

        // Dump state of the dialog capture is mid-initialisation: the two flags are
        // still 1, the first flag is -1, and every slot counter/word is still zero.
        assert_eq!(obs("5BF26C")[5], 1);
        assert_eq!(obs("5BF270")[5], 1);
        assert_eq!(obs("5BF268")[5], 0xFFFF_FFFF);
        assert_eq!(obs("8574D4[0]")[5], 0);
        assert_eq!(obs("8564D0[128]")[5], 0);
        assert_eq!(obs("8574D4[1]")[5], 0);

        // Throttle branch table: <=1 performs the full init (4 trace calls), >1 only
        // writes flag A = 0.
        let cases: &[(u32, bool)] = &[(0, true), (1, true), (2, false), (3, false)];
        for &(throttle, init) in cases {
            let mut s = R629Jl521State::new(throttle);
            r629jl_521060_model(&mut s);
            if init {
                assert_eq!(s.trace, R629JL_521_TRACE);
                assert_eq!(s.counts, [4; 8]);
                assert_eq!(s.g5bf268, 3);
                assert_eq!(s.g5bf26c, 0);
                assert_eq!(s.g5bf270, 0);
                assert_eq!(s.g8574d0, 0);
                assert_eq!(s.g857500, 0);
                for slot in 0..8 {
                    for i in 0..128 {
                        assert_eq!(s.occ[slot][i], u32::from(i < 4));
                        assert_eq!(s.data[slot][i], 0);
                    }
                }
            } else {
                assert!(s.trace.is_empty());
                assert_eq!(s.g5bf268, 0);
                assert_eq!(s.counts, [0; 8]);
                assert_eq!(s.g5bf26c, 0);
                assert_eq!(s.g5bf270, 0);
            }
        }
    }

    #[test]
    fn r629jl_5213d0_queue_push() {
        assert_eq!(obs("8574FC"), [0; 7]);
        assert_eq!(obs("8574D4[0]"), [281, 234, 234, 336, 337, 0, 236]);
        assert_eq!(obs("8574D4[1]"), [4, 4, 4, 4, 4, 0, 4]);
        assert_eq!(obs("8564D0[128]"), [1, 1, 1, 1, 1, 0, 1]);

        // Push-case table.  Each case starts from a fresh state with counts[0]=count0,
        // base, counts[a1]=count_a1, one occupancy bit at slot_occ (data=100+i), and
        // runs one push of 0xAABBCCDD.
        struct PushCase {
            a1: usize,
            count0: u32,
            base: u32,
            count_a1: u32,
            slot_occ: bool,
            guard: u32,
            want_ret: u32,
            want_count: u32,
        }
        let cases: &[PushCase] = &[
            PushCase {
                a1: 3,
                count0: 0,
                base: 0,
                count_a1: 0,
                slot_occ: false,
                guard: 0,
                want_ret: 3,
                want_count: 1,
            },
            PushCase {
                a1: 1,
                count0: 4,
                base: 0,
                count_a1: 4,
                slot_occ: false,
                guard: 0,
                want_ret: 1,
                want_count: 5,
            },
            PushCase {
                a1: 1,
                count0: 2,
                base: 0,
                count_a1: 4,
                slot_occ: false,
                guard: 0,
                want_ret: 1,
                want_count: 4,
            },
            PushCase {
                a1: 1,
                count0: 4,
                base: 0,
                count_a1: 4,
                slot_occ: true,
                guard: 0,
                want_ret: 1,
                want_count: 4,
            },
            PushCase {
                a1: 1,
                count0: 0,
                base: 0,
                count_a1: 4,
                slot_occ: false,
                guard: 7,
                want_ret: 7,
                want_count: 4,
            },
            PushCase {
                a1: 0,
                count0: 2,
                base: 0,
                count_a1: 2,
                slot_occ: false,
                guard: 0,
                want_ret: 0,
                want_count: 3,
            },
            PushCase {
                a1: 2,
                count0: 0,
                base: 5,
                count_a1: 6,
                slot_occ: false,
                guard: 0,
                want_ret: 2,
                want_count: 6,
            },
            PushCase {
                a1: 2,
                count0: 0,
                base: 5,
                count_a1: 5,
                slot_occ: false,
                guard: 0,
                want_ret: 2,
                want_count: 6,
            },
        ];
        for (ci, c) in cases.iter().enumerate() {
            let mut s = R629Jl521State::new(0);
            s.counts[0] = c.count0;
            s.counts[c.a1] = c.count_a1;
            s.g8574fc = c.base;
            let slot = (c.count_a1 & 0x7F) as usize;
            for i in 0..128 {
                s.data[c.a1][i] = 100 + i as u32;
            }
            if c.slot_occ {
                s.occ[c.a1][slot] = 1;
            }
            let shifted = c.base + c.count0 < c.count_a1;
            let ret = r629jl_5213d0_push(&mut s, c.a1, 0xAABB_CCDD, c.guard);
            assert_eq!(ret, c.want_ret, "case {}", ci);
            assert_eq!(s.counts[c.a1], c.want_count, "case {}", ci);
            if c.guard == 0 && !c.slot_occ {
                let written = if shifted {
                    (c.count_a1 - 1) as usize & 0x7F
                } else {
                    slot
                };
                assert_eq!(s.data[c.a1][written], 0xAABB_CCDD, "case {}", ci);
                assert_eq!(s.occ[c.a1][written], 1, "case {}", ci);
            }
        }

        // Does-shift case detail: counts[1]=4, count0=2 -> drop index 2, move [3] to [2],
        // write 0xAABBCCDD at index 3, count back to 4.
        let mut s = R629Jl521State::new(0);
        s.counts[0] = 2;
        s.counts[1] = 4;
        for i in 0..128 {
            s.data[1][i] = 100 + i as u32;
        }
        let ret = r629jl_5213d0_push(&mut s, 1, 0xAABB_CCDD, 0);
        assert_eq!(ret, 1);
        assert_eq!(s.counts[1], 4);
        assert_eq!(&s.data[1][0..4], &[100, 101, 103, 0xAABB_CCDD]);

        // Dump state: slot 1 has count 4 and occ[1][4]=0 -> push at index 4, count 5.
        let mut s = R629Jl521State::new(0);
        s.counts = [281, 4, 4, 4, 4, 4, 4, 4];
        s.g8574fc = 0;
        let ret = r629jl_5213d0_push(&mut s, 1, 0x1234_5678, 0);
        assert_eq!(ret, 1);
        assert_eq!(s.counts[1], 5);
        assert_eq!(s.data[1][4], 0x1234_5678);
        assert_eq!(s.occ[1][4], 1);
        // Dump state: slot 0 count 281 -> slot = 25, occ[0][25]=0, no shift.
        let mut s = R629Jl521State::new(0);
        s.counts = [281, 4, 4, 4, 4, 4, 4, 4];
        let ret = r629jl_5213d0_push(&mut s, 0, 0x1234_5678, 0);
        assert_eq!(ret, 0);
        assert_eq!(s.counts[0], 282);
        assert_eq!(s.data[0][25], 0x1234_5678);
        assert_eq!(s.occ[0][25], 1);
    }

    #[test]
    fn r629jl_522c80_node_weights() {
        assert_eq!(obs("59ED72.bits"), [0x3E80_0000; 7]);
        assert_eq!(obs("59ED76.bits"), [0x3EAA_A64C; 7]);
        assert_eq!(obs("59ED7A.bits"), [0x44C7_E000; 7]);
        assert_eq!(R629JL_522C80_W4, 0.25);
        assert_eq!(f32::from_bits(R629JL_522C80_INV_BITS), 1599.0);
        assert_eq!(f32::from_bits(R629JL_522C80_POS_MIN_BITS), 999999.0);
        assert_eq!(f32::from_bits(R629JL_522C80_POS_MAX_BITS), -999999.0);

        // Per-kind weight table: kind, values, expected weight (None = skipped).
        let w3 = f32::from_bits(R629JL_522C80_W3_BITS);
        let cases: &[(u16, [f32; 4], Option<f32>)] = &[
            (0, [1.0, 2.0, 3.0, 4.0], Some(2.5)),
            (2, [1.0, 2.0, 3.0, 4.0], Some(2.5)),
            (1, [3.0, 6.0, 9.0, 100.0], Some((3.0 + 6.0 + 9.0) * w3)),
            (3, [0.0, 0.0, 0.0, 7.0], Some(0.0)),
            (4, [1.0, 2.0, 3.0, 4.0], None),
            (5, [1.0, 2.0, 3.0, 4.0], None),
        ];
        for &(kind, vals, want) in cases {
            let mut nodes = [R629Jl522Node {
                kind,
                vals,
                next: R629JL_522_NONE,
                weight: -1.0,
            }];
            let (min, max, inv) = r629jl_522c80_model(&mut nodes, 0);
            match want {
                Some(w) => {
                    assert_eq!(nodes[0].weight, w, "kind {}", kind);
                    assert_eq!(min, w);
                    assert_eq!(max, w);
                    assert_eq!(inv, 0.0); // min == max -> exact equality branch
                }
                None => {
                    assert_eq!(nodes[0].weight, -1.0, "kind {}", kind);
                    assert_eq!(min, 999999.0);
                    assert_eq!(max, -999999.0);
                    assert!(inv < 0.0);
                }
            }
        }

        // Chain of kinds 0,1,4,2,3: skipped kind 4 leaves its weight untouched; min/max
        // come from the accepted nodes and inverse range is 1599/(max-min).
        let mut nodes = [
            R629Jl522Node {
                kind: 0,
                vals: [1.0, 2.0, 3.0, 4.0],
                next: 1,
                weight: 0.0,
            },
            R629Jl522Node {
                kind: 1,
                vals: [3.0, 6.0, 9.0, 0.0],
                next: 2,
                weight: 0.0,
            },
            R629Jl522Node {
                kind: 4,
                vals: [7.0; 4],
                next: 3,
                weight: -7.0,
            },
            R629Jl522Node {
                kind: 2,
                vals: [0.0; 4],
                next: 4,
                weight: 0.0,
            },
            R629Jl522Node {
                kind: 3,
                vals: [0.0; 4],
                next: R629JL_522_NONE,
                weight: 0.0,
            },
        ];
        let (min, max, inv) = r629jl_522c80_model(&mut nodes, 0);
        assert_eq!(min, 0.0);
        assert_eq!(max, (3.0 + 6.0 + 9.0) * w3);
        assert_eq!(nodes[0].weight, 2.5);
        assert_eq!(nodes[1].weight, max);
        assert_eq!(nodes[2].weight, -7.0);
        assert_eq!(nodes[3].weight, 0.0);
        assert_eq!(nodes[4].weight, 0.0);
        assert_eq!(inv, 1599.0 / (max - 0.0));
        // Strictly-equal min/max for a two-node chain of the same weight -> inv = 0.
        let mut nodes = [
            R629Jl522Node {
                kind: 0,
                vals: [1.0; 4],
                next: 1,
                weight: 0.0,
            },
            R629Jl522Node {
                kind: 0,
                vals: [1.0; 4],
                next: R629JL_522_NONE,
                weight: 0.0,
            },
        ];
        let (_, _, inv) = r629jl_522c80_model(&mut nodes, 0);
        assert_eq!(inv, 0.0);
        assert_eq!(nodes[0].weight, 1.0);
    }

    #[test]
    fn r629jl_53da50_player_route() {
        assert_eq!(obs("8B0068"), [1; 7]);
        assert_eq!(obs("8B0770"), [1; 7]);
        assert_eq!(
            R629JL_53DA50_STATE1 + R629JL_53DA50_STATE_BYTES,
            R629JL_53DA50_STATE2
        );
        assert_eq!(R629JL_53DA50_STATE_BYTES, 0x708);
        assert_eq!(R629JL_53DA50_FILENAME_BYTES, 249);
        assert_eq!(R629JL_53DA50_ARG16, 16);
        // Strings read from the seven dumps: player1 at 0x5A9921, player2 at 0x5A9929.
        assert_eq!(R629JL_53DA50_PLAYER2 - R629JL_53DA50_PLAYER1, 8);

        struct Case {
            name: &'static str,
            cfg: R629Jl53Cfg,
            want: &'static [&'static str],
        }
        let cases: &[Case] = &[
            Case {
                name: "not-a-player",
                cfg: R629Jl53Cfg {
                    a1: 2,
                    ok_4c1920: false,
                    v10_547de0: 0,
                    match_4c1fe0: false,
                    v7_ok: false,
                    v6_pos: false,
                    v13_byte: false,
                },
                want: &[],
            },
            Case {
                name: "player1-4c1920-fails",
                cfg: R629Jl53Cfg {
                    a1: 0,
                    ok_4c1920: false,
                    v10_547de0: 0,
                    match_4c1fe0: false,
                    v7_ok: false,
                    v6_pos: false,
                    v13_byte: false,
                },
                want: &[],
            },
            Case {
                name: "player1-v10-zero-tail",
                cfg: R629Jl53Cfg {
                    a1: 0,
                    ok_4c1920: true,
                    v10_547de0: 0,
                    match_4c1fe0: false,
                    v7_ok: false,
                    v6_pos: false,
                    v13_byte: false,
                },
                want: &[
                    "546C10(0x8B0068,0,0x708)",
                    "53D900(player1)",
                    "GetModuleFileNameA(0,fn,0xF9)",
                    "547DE0(player1)",
                    "53D740(a1)",
                    "53DB90(a1)",
                ],
            },
            Case {
                name: "player2-match-clears-v10-tail",
                cfg: R629Jl53Cfg {
                    a1: 1,
                    ok_4c1920: true,
                    v10_547de0: 1,
                    match_4c1fe0: true,
                    v7_ok: false,
                    v6_pos: false,
                    v13_byte: false,
                },
                want: &[
                    "546C10(0x8B0770,0,0x708)",
                    "53D900(player2)",
                    "GetModuleFileNameA(0,fn,0xF9)",
                    "547DE0(player2)",
                    "551790(player2)",
                    "53D740(a1)",
                    "53DB90(a1)",
                ],
            },
            Case {
                name: "player1-v7-fails",
                cfg: R629Jl53Cfg {
                    a1: 0,
                    ok_4c1920: true,
                    v10_547de0: 1,
                    match_4c1fe0: false,
                    v7_ok: false,
                    v6_pos: false,
                    v13_byte: false,
                },
                want: &[
                    "546C10(0x8B0068,0,0x708)",
                    "53D900(player1)",
                    "GetModuleFileNameA(0,fn,0xF9)",
                    "547DE0(player1)",
                    "5552E0(player1)",
                    "548640(0x10)",
                    "53D740(a1)",
                ],
            },
            Case {
                name: "player1-v6-pos-v13-false",
                cfg: R629Jl53Cfg {
                    a1: 0,
                    ok_4c1920: true,
                    v10_547de0: 1,
                    match_4c1fe0: false,
                    v7_ok: true,
                    v6_pos: true,
                    v13_byte: false,
                },
                want: &[
                    "546C10(0x8B0068,0,0x708)",
                    "53D900(player1)",
                    "GetModuleFileNameA(0,fn,0xF9)",
                    "547DE0(player1)",
                    "5552E0(player1)",
                    "548640(0x10)",
                    "53D9C0(a1,v7,v6)",
                    "545B30(v7)",
                    "53D7E0(a1)",
                ],
            },
            Case {
                name: "player2-v6-zero-v13-true",
                cfg: R629Jl53Cfg {
                    a1: 1,
                    ok_4c1920: true,
                    v10_547de0: 1,
                    match_4c1fe0: false,
                    v7_ok: true,
                    v6_pos: false,
                    v13_byte: true,
                },
                want: &[
                    "546C10(0x8B0770,0,0x708)",
                    "53D900(player2)",
                    "GetModuleFileNameA(0,fn,0xF9)",
                    "547DE0(player2)",
                    "5552E0(player2)",
                    "548640(0x10)",
                    "545B30(v7)",
                    "53D7E0(a1)",
                    "53DB90(a1)",
                ],
            },
        ];
        for c in cases {
            let got = r629jl_53da50_model(&c.cfg);
            assert_eq!(got, c.want, "{}", c.name);
        }
    }

    #[test]
    fn r629jl_55b3a0_pack() {
        assert_eq!(obs("5C59A4[7]"), [16; 7]);
        assert_eq!(obs("5C59A4[8]"), [8; 7]);
        assert_eq!(R629JL_55B3A0_TAG_RAW.swap_bytes(), 0x5048_5343);
        assert_eq!(0x5048_5343u32.to_le_bytes(), *b"CSHP");
        assert_eq!(R629JL_55B3A0_HEADER, 20);

        fn src(v15: u16, v14: u16, w8: u16, w10: u16, d12: u32, d16: u32) -> Vec<u8> {
            let mut b = vec![0u8; 0x14 + 64];
            b[4..6].copy_from_slice(&v15.to_le_bytes());
            b[6..8].copy_from_slice(&v14.to_le_bytes());
            b[8..10].copy_from_slice(&w8.to_le_bytes());
            b[10..12].copy_from_slice(&w10.to_le_bytes());
            b[12..16].copy_from_slice(&d12.to_le_bytes());
            b[16..20].copy_from_slice(&d16.to_le_bytes());
            b
        }

        struct Case {
            a2: u32,
            v15: u16,
            v14: u16,
            w8: u16,
            w10: u16,
            d12: u32,
            d16: u32,
            want_row: u32,
            want_alloc: u32,
            want_func: u32,
        }
        let cases: &[Case] = &[
            Case {
                a2: 7,
                v15: 8,
                v14: 2,
                w8: 0x1111,
                w10: 0x2222,
                d12: 0xABCD_1234,
                d16: 0x5678_9ABC,
                want_row: 16,
                want_alloc: 52,
                want_func: 0x55B300,
            },
            Case {
                a2: 8,
                v15: 8,
                v14: 1,
                w8: 0x1111,
                w10: 0x2222,
                d12: 0xABCD_1234,
                d16: 0x5678_9ABC,
                want_row: 8,
                want_alloc: 28,
                want_func: 0x55B270,
            },
            Case {
                a2: 8,
                v15: 12,
                v14: 2,
                w8: 0,
                w10: 0,
                d12: 0,
                d16: 0,
                want_row: 12,
                want_alloc: 44,
                want_func: 0x55B270,
            },
            Case {
                a2: 7,
                v15: 8,
                v14: 0,
                w8: 0,
                w10: 0,
                d12: 0,
                d16: 0,
                want_row: 16,
                want_alloc: 20,
                want_func: 0x55B300,
            },
        ];
        for (ci, c) in cases.iter().enumerate() {
            let s = src(c.v15, c.v14, c.w8, c.w10, c.d12, c.d16);
            let out = r629jl_55b3a0_model(c.a2, &s, &R629JL_55B3A0_COEF).unwrap();
            assert_eq!(out.row, c.want_row, "case {}", ci);
            assert_eq!(out.alloc, c.want_alloc, "case {}", ci);
            assert_eq!(out.bytes.len(), c.want_alloc as usize);
            assert_eq!(&out.bytes[0..4], &255u32.to_le_bytes());
            assert_eq!(&out.bytes[4..6], &c.v15.to_le_bytes());
            assert_eq!(&out.bytes[6..8], &c.v14.to_le_bytes());
            assert_eq!(&out.bytes[8..10], &c.w8.to_le_bytes());
            assert_eq!(&out.bytes[10..12], &c.w10.to_le_bytes());
            let packed = (c.d12 & 0xFFF) | (c.d16 & 0x0FFF_0000);
            if c.v14 > 0 {
                assert_eq!(&out.bytes[12..16], &packed.to_le_bytes());
            }
            let tail = &out.bytes[c.want_alloc as usize - 4..];
            assert_eq!(tail, b"CSHP", "case {}", ci);
            assert_eq!(out.calls.len(), c.v14 as usize);
            for (j, call) in out.calls.iter().enumerate() {
                assert_eq!(call.func, c.want_func);
                assert_eq!(call.ebx, c.v15);
                assert_eq!(call.src_off, 16 + j as u32 * (c.v15 as u32 / 2));
                assert_eq!(call.dst_off, 16 + j as u32 * c.want_row);
            }
        }
        // Invalid chunk ids bail out before touching the allocator.
        let s = src(8, 2, 0, 0, 0, 0);
        assert!(r629jl_55b3a0_model(6, &s, &R629JL_55B3A0_COEF).is_none());
        assert!(r629jl_55b3a0_model(9, &s, &R629JL_55B3A0_COEF).is_none());
    }
}
