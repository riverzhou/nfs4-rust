//! Round 628 Batch JF -- dump-numeric alignment of 12 functions (272..283 B, callers=2).
//!
//! Evidence is restricted to the decompiled bodies, the capstone disassembly of the exact
//! pinned byte ranges, and the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`, never raw
//! VA indexing). 11 of the 12 code ranges are byte-identical in 7/7 dumps; `sub_51BDA0`
//! is identical in 6/7 and has a 5-byte `e9 5f 7a d1 0b` hook at its entry in `pause`
//! (remainder of the 281 bytes identical). Total pinned bytes: 3320.
//!
//! The models below are driven by the constants and dump globals in the const tables.
//! External callees are closures / flags; the small pure state machines (glyph grid,
//! title formatting, colour decode, timer roll, key latch, speed flag) are executable
//! so the branch order is checked without the retail binary.

#![allow(dead_code)]

pub const R628JF_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R628JfFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R628JF_FUNCS: [R628JfFn; 12] = [
    R628JfFn {
        name: "sub_5382E0",
        ea: 0x0053_82E0,
        size: 272,
        sha256: "292d94ac3a436c4167b170768f5eb9a85f92bceebb30c65e591c6fd45039ae77",
        fnv64: 0xF92A_AA37_43AC_E73E,
        semantic: "9 rows x 10 glyphs: sprintf 'c%02d%d', lookup 54CFA0; on hit store *(int*)(v+6)>>16 and (int)v[2]>>16 at dword_8ADC04/8ADC08[20*row+2*col] and 534AD0(&dword_8ADA8C[10*row+col],v,0,32); 551970(0)/551E40 fence",
        test: "r628jf_5382e0_glyph_grid",
    },
    R628JfFn {
        name: "sub_46F7A0",
        ea: 0x0046_F7A0,
        size: 273,
        sha256: "c8644a3aea928267906cff3649396d2dabdc06338ec0c4a3de63a84d690d51f6",
        fnv64: 0xEA3C_3E2D_661B_0A91,
        semantic: "if dword[a1+88]!=0: v10=(byte[a1+11]&8)?64:255; sprintf '%s%0*d'(a1+92, 4-strlen(a1+92), dword[a1+116]); if byte[a1+100]: sprintf '%s%s'(4FC9D0(),a1+100) and 729290=4922C0(); sub_534620()>0 -> 536110((v10<<24)|0xFFFFFF, *(int*)(a1+10)>>16); restore 729290; *a2+=1; return 0",
        test: "r628jf_46f7a0_title_text",
    },
    R628JfFn {
        name: "sub_4709A0",
        ea: 0x0047_09A0,
        size: 274,
        sha256: "dd53a2689b229542c34983138e0762e0d24602f7a69212c34f33037582b17a29",
        fnv64: 0x2D39_B097_2386_76A8,
        semantic: "47EE80(this,'audiotestText'); switch 7C3D0C: 0 -> [v+88]=530080(0x26d), 42E1F0(5CF098[0],8,127,64) with ebx=0xC000, 689DF0=ret, 689DF4=0; 1 -> 530080(0x114), ebx=0, 689DF0=ret; 2 -> 530080(0x116), ebx=0xE000, 689DF0=ret, 689DF4=0; >2 return 7C3D0C",
        test: "r628jf_4709a0_audiotest_branches",
    },
    R628JfFn {
        name: "sub_524B90",
        ea: 0x0052_4B90,
        size: 274,
        sha256: "ff79a3cb39fe18ec1fec60af67bcfffcdfe666162380c0ae016d766d916a7600",
        fnv64: 0xE3A4_1B9F_7B59_B15A,
        semantic: "6-byte 16-bit colour -> 3 floats at a2/a2+4/a2+8: ((w0&0x7F)<<16 | highbyte(w1)<<8), ((2*w0>>9)<<16 | lowbyte(w1)<<8), ((w1&0x7F)<<16 | highbyte(w2)<<8), each * flt_59EDD2 (bits 0x37800000 = 2^-16); sign bit of out+3/+7/+11 toggled by high bit of source byte 0/1/2; return a2 when byte[a1+2]&0x80 else a1",
        test: "r628jf_524b90_rgb555_decode",
    },
    R628JfFn {
        name: "sub_485270",
        ea: 0x0048_5270,
        size: 275,
        sha256: "d888800b177acf42f89355c6aff3b3d2b94d83e82d3f12d0906a53dc95d9fe58",
        fnv64: 0x36BF_67C3_8F03_26E0,
        semantic: "if 547DE0(): v8=548640(a1,0x10); v9=4C6760(v8); if v8: v2=[v9+4320]; if 0<=v2<=0x12 && 4C6D80() && 4C6E30(): 10=[v9+112*[v9+4384]+4468]; 726EF0='%s' 530080(v2); 726F68='%d %s' [v9+4328],530080(0x20D); 726FE0='%s' 472590(10); return 545B30(v8)",
        test: "r628jf_485270_panel_labels",
    },
    R628JfFn {
        name: "sub_41FE10",
        ea: 0x0041_FE10,
        size: 276,
        sha256: "72f0961f10e91c6b8f335dd9042a6190d0015d7eff9f2cae69a2ef4666b466f0",
        fnv64: 0x56DF_512A_A04B_0A3F,
        semantic: "result=7C3CF4; if 7C3CE4==1 || a1==0 || 7C3CF4>0 return; if a1==5ADCE8 return a1; key 0x10: (7C3CF4!=5 -> 420500; 4200A0(0x5d,7C3CF0)); 0x20 -> 0x62; 0x40: (7C3CF4!=7 -> 0x5c); 0x80: (7C3CF4!=6 -> 0x5e); store 5ADCE8=a1; return a1",
        test: "r628jf_41fe10_refresh_key_state",
    },
    R628JfFn {
        name: "sub_4D3950",
        ea: 0x004D_3950,
        size: 276,
        sha256: "289583aab29ede5d587658c6374c9d472ed760b026d7190a12ca9c294a3de516",
        fnv64: 0xB1F4_D647_77B2_B560,
        semantic: "v11=4CEE80(a1); if v11[4]!=0 && v11[1]==1: v12=min(|float[a2+1084]|, float[*(a2+1140)+384]); 4CEED0(2,1,&v3); 5BAFC4/C8=v4/v3, 5BAFE4/E8=v6/v3, 5BB004/08=v6/v5, 5BB024/28=v4/v5; 469170(1,dword_7CB094); [0x9E7FEC](&5BAFC4,&5BAFE4,&5BB004,&5BB024); return 4D3A70(v12)",
        test: "r628jf_4d3950_screen_quad_update",
    },
    R628JfFn {
        name: "sub_550CD0",
        ea: 0x0055_0CD0,
        size: 277,
        sha256: "6cde6d54e76885a12ba1727c3d6564bac09116f3e2c6f5afdc80fa7180ed566e",
        fnv64: 0xE50B_6597_0EAC_08D9,
        semantic: "[a1+1084]==0 -> return 1; vtbl[0x80](v2,[a1+1088]); tick delta -> 5C437C, max -> 5C4380; leave/enter 5C3A24, 5C4388=tick; if 54F4E0(a1,v4,&v7)==0: if v8==[a1+1088] keep, [a1+1092]=0, return 1; else vtbl[0x80](v4,v8); clear [a1+1092]/[a1+1088]/[a1+1084], 5C437C=0, leave CS, 54CA40(dword_5C3994), return 0",
        test: "r628jf_550cd0_request_state_machine",
    },
    R628JfFn {
        name: "sub_4E79B0",
        ea: 0x004E_79B0,
        size: 279,
        sha256: "c98de7f7b2cf4fd9005f843146074bac8f8101459cb2f4d640bf95d2675cfeeb",
        fnv64: 0xA0C3_3DC6_1F60_69DE,
        semantic: "if 82581C==0: sprintf '%sSlides\\T%d_%02d.qfs'(4FC9D0(), dword_5BA1D0[7C4CE4], (u8)82581C); 54C4A0(...,16); 54CF60(...,'back'); 469100; 4CE5E0; 4E7860; 545B30 if handle; 3x {46CE10(0 then 1,1), [0x9E8010], 4E75D0, 46CE60}; 469100; fninit; 821564=821560; 821560 &= 0xFFFFF0FF",
        test: "r628jf_4e79b0_slides_and_fpu_cw",
    },
    R628JfFn {
        name: "sub_42EC20",
        ea: 0x0042_EC20,
        size: 280,
        sha256: "70bc381b46cc92fc5c05e3403414a215bb5fe99755bfb0ae2c0e2f9919fbec70",
        fnv64: 0x9AB5_ED28_9542_E233,
        semantic: "if 5CF348[i]==0: =1; a2!=0 -> 5CF360[i]=1, 5AED68[i]=-1, 42EA40; else if 7C4CE4 in {0,1,4,5} -> 5CF360=1, 5AED68=-1, 42EAF0; else rand(100)%100<=50 -> 5AED50[i]=rand(120)%120+240, 5CF360=0, 42E8C0; else 5CF360=1, 5AED68[i]=rand(60)%60+120, 42E9C0",
        test: "r628jf_42ec20_timer_roll",
    },
    R628JfFn {
        name: "sub_51BDA0",
        ea: 0x0051_BDA0,
        size: 281,
        sha256: "c6b151a08983b84615cf20e4ab49f66f7eabd1e324e03159257533471db75332",
        fnv64: 0x50CF_1EB7_36C3_E55F,
        semantic: "if 853B70!=0 && (4DF590(1,1) || 4DF6E0(59,1)): 49EA00(27), 853B70=0; else if 853B70==0 && 4DF6E0(59,1): 853B70=1; if 4DF6E0(61,1): flip 661970, latch<->saved copy 661974<->853B98; if 4DF6E0(60,0): 853B98=661974=-1 return -1; if 4DF6E0(62,0): both=1 return 1; if 661970!=0: 661974=0; return 0",
        test: "r628jf_51bda0_input_latch",
    },
    R628JfFn {
        name: "sub_416FE0",
        ea: 0x0041_6FE0,
        size: 283,
        sha256: "2f420bd1f0533a707b84b4257321a2ceba429f0fae9248cc4c27c392939d9583",
        fnv64: 0xECAB_351E_B702_E50C,
        semantic: "byte[+1918]&2 -> byte[+1449] bit2; abs(float[+2036]) >= flt_591E10 (bits 0x400F0CB3): [+2052]=[+2036]; if 7C4CF0 != (bit2==0) && [+2052]>0 -> [+2100]=0 else 1; else [+2052]=0x400F0CB3; if 7C4CF0 != (dword[+1448]&0x200) byte[+2055]^=0x80; if (int[+2042]>>16)<=0 || bit2==0 -> 0 else 1",
        test: "r628jf_416fe0_speed_flag",
    },
];

pub const R628JF_TOTAL_BYTES: u32 = 3320;

// ---------------------------------------------------------------------------
// Dump observations (all loaded through `kit.load()`; ranges-mapped values only).
// Column order is R628JF_DUMPS: pairfinal, gstatecheck, gstatecheck2, inputlive,
// inputlive2, dialog, pause.
// ---------------------------------------------------------------------------

pub struct R628JfU32Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R628JF_U32_OBS: &[R628JfU32Obs] = &[
    // sub_5382E0: glyph arrays (first row, even index 0)
    R628JfU32Obs {
        label: "5382E0.glyph_id0",
        ea: 0x008A_DA8C,
        vals: [0, 0, 0, 0, 0, 0x1003, 0],
    },
    R628JfU32Obs {
        label: "5382E0.w0",
        ea: 0x008A_DC04,
        vals: [4; 7],
    },
    R628JfU32Obs {
        label: "5382E0.h0",
        ea: 0x008A_DC08,
        vals: [1; 7],
    },
    // sub_46F7A0
    R628JfU32Obs {
        label: "46F7A0.729290",
        ea: 0x0072_9290,
        vals: [0, 0, 0, 0, 0, 52549440, 0],
    },
    // sub_4709A0
    R628JfU32Obs {
        label: "4709A0.7C3D0C",
        ea: 0x007C_3D0C,
        vals: [0; 7],
    },
    R628JfU32Obs {
        label: "4709A0.5CF098",
        ea: 0x005C_F098,
        vals: [0; 7],
    },
    R628JfU32Obs {
        label: "4709A0.689DF0",
        ea: 0x0068_9DF0,
        vals: [0; 7],
    },
    R628JfU32Obs {
        label: "4709A0.689DF4",
        ea: 0x0068_9DF4,
        vals: [0; 7],
    },
    // sub_41FE10
    R628JfU32Obs {
        label: "41FE10.5ADCE8",
        ea: 0x005A_DCE8,
        vals: [32; 7],
    },
    R628JfU32Obs {
        label: "41FE10.7C3CF4",
        ea: 0x007C_3CF4,
        vals: [0; 7],
    },
    R628JfU32Obs {
        label: "41FE10.7C3CE4",
        ea: 0x007C_3CE4,
        vals: [0; 7],
    },
    R628JfU32Obs {
        label: "41FE10.7C3CF0",
        ea: 0x007C_3CF0,
        vals: [100, 100, 100, 100, 100, 97, 97],
    },
    // sub_4D3950
    R628JfU32Obs {
        label: "4D3950.7CB094",
        ea: 0x007C_B094,
        vals: [4316, 4316, 4316, 4316, 4316, 0, 4316],
    },
    R628JfU32Obs {
        label: "4D3950.9E7FEC",
        ea: 0x009E_7FEC,
        vals: [
            0x7122_1260,
            0x7347_1260,
            0x7347_1260,
            0x7347_1260,
            0x7347_1260,
            0x7319_1260,
            0x7319_1260,
        ],
    },
    R628JfU32Obs {
        label: "4D3950.5BAFC4",
        ea: 0x005B_AFC4,
        vals: [
            0x4553_5000,
            0x4553_5000,
            0x4553_5000,
            0x4553_5000,
            0x4553_5000,
            0,
            0x4553_5000,
        ],
    },
    R628JfU32Obs {
        label: "4D3950.5BAFC8",
        ea: 0x005B_AFC8,
        vals: [
            0x44DB_6000,
            0x44DB_6000,
            0x44DB_6000,
            0x44DB_6000,
            0x44DB_6000,
            0,
            0x44DB_6000,
        ],
    },
    R628JfU32Obs {
        label: "4D3950.5BAFE4",
        ea: 0x005B_AFE4,
        vals: [
            0x456F_3000,
            0x456F_3000,
            0x456F_3000,
            0x456F_3000,
            0x456F_3000,
            0,
            0x456F_3000,
        ],
    },
    R628JfU32Obs {
        label: "4D3950.5BAFE8",
        ea: 0x005B_AFE8,
        vals: [
            0x44DB_6000,
            0x44DB_6000,
            0x44DB_6000,
            0x44DB_6000,
            0x44DB_6000,
            0,
            0x44DB_6000,
        ],
    },
    R628JfU32Obs {
        label: "4D3950.5BB004",
        ea: 0x005B_B004,
        vals: [
            0x456F_3000,
            0x456F_3000,
            0x456F_3000,
            0x456F_3000,
            0x456F_3000,
            0,
            0x456F_3000,
        ],
    },
    R628JfU32Obs {
        label: "4D3950.5BB008",
        ea: 0x005B_B008,
        vals: [
            0x4506_7000,
            0x4506_7000,
            0x4506_7000,
            0x4506_7000,
            0x4506_7000,
            0,
            0x4506_7000,
        ],
    },
    R628JfU32Obs {
        label: "4D3950.5BB024",
        ea: 0x005B_B024,
        vals: [
            0x4553_5000,
            0x4553_5000,
            0x4553_5000,
            0x4553_5000,
            0x4553_5000,
            0,
            0x4553_5000,
        ],
    },
    R628JfU32Obs {
        label: "4D3950.5BB028",
        ea: 0x005B_B028,
        vals: [
            0x4506_7000,
            0x4506_7000,
            0x4506_7000,
            0x4506_7000,
            0x4506_7000,
            0,
            0x4506_7000,
        ],
    },
    // sub_550CD0
    R628JfU32Obs {
        label: "550CD0.5C4388",
        ea: 0x005C_4388,
        vals: [0; 7],
    },
    R628JfU32Obs {
        label: "550CD0.5C4380",
        ea: 0x005C_4380,
        vals: [0; 7],
    },
    R628JfU32Obs {
        label: "550CD0.5C437C",
        ea: 0x005C_437C,
        vals: [0; 7],
    },
    R628JfU32Obs {
        label: "550CD0.5C3A24",
        ea: 0x005C_3A24,
        vals: [
            11800544, 2035680, 2035680, 42930144, 2035680, 11014112, 2035680,
        ],
    },
    R628JfU32Obs {
        label: "550CD0.5C3994",
        ea: 0x005C_3994,
        vals: [0; 7],
    },
    // sub_4E79B0
    R628JfU32Obs {
        label: "4E79B0.82581C",
        ea: 0x0082_581C,
        vals: [0; 7],
    },
    R628JfU32Obs {
        label: "4E79B0.7C4CE4",
        ea: 0x007C_4CE4,
        vals: [0; 7],
    },
    R628JfU32Obs {
        label: "4E79B0.821560",
        ea: 0x0082_1560,
        vals: [127; 7],
    },
    R628JfU32Obs {
        label: "4E79B0.821564",
        ea: 0x0082_1564,
        vals: [895; 7],
    },
    // sub_42EC20
    R628JfU32Obs {
        label: "42EC20.5CF348",
        ea: 0x005C_F348,
        vals: [0; 7],
    },
    R628JfU32Obs {
        label: "42EC20.5CF360",
        ea: 0x005C_F360,
        vals: [0; 7],
    },
    R628JfU32Obs {
        label: "42EC20.5AED68",
        ea: 0x005A_ED68,
        vals: [120; 7],
    },
    R628JfU32Obs {
        label: "42EC20.5AED50",
        ea: 0x005A_ED50,
        vals: [240; 7],
    },
    // sub_51BDA0
    R628JfU32Obs {
        label: "51BDA0.853B70",
        ea: 0x0085_3B70,
        vals: [0; 7],
    },
    R628JfU32Obs {
        label: "51BDA0.661970",
        ea: 0x0066_1970,
        vals: [0; 7],
    },
    R628JfU32Obs {
        label: "51BDA0.661974",
        ea: 0x0066_1974,
        vals: [0; 7],
    },
    R628JfU32Obs {
        label: "51BDA0.853B98",
        ea: 0x0085_3B98,
        vals: [0; 7],
    },
    // sub_416FE0
    R628JfU32Obs {
        label: "416FE0.7C4CF0",
        ea: 0x007C_4CF0,
        vals: [0; 7],
    },
];

// ---------------------------------------------------------------------------
// Constant tables (decompiled immediates + dump values).
// ---------------------------------------------------------------------------

// sub_5382E0: 9 x 10 glyph grid. Width/height come from dword_8ADC04/8ADC08 at the
// even positions 20*row+2*col; ids are the dword_8ADA8C[10*row+col] entries observed
// in the dialog capture (the other six captures hold zero there).
pub const R628JF_5382E0_FMT: &[u8] = b"c%02d%d\0"; // 0x5A9714
pub const R628JF_5382E0_ROWS: usize = 9;
pub const R628JF_5382E0_COLS: usize = 10;
pub const R628JF_5382E0_SLOT_DWORDS: u32 = 20;
pub const R628JF_5382E0_GLYPH_ROW_DWORDS: u32 = 10;
pub const R628JF_5382E0_W: [[u32; 10]; 9] = [
    [4, 4, 4, 4, 4, 4, 4, 4, 4, 0],
    [14, 14, 14, 14, 14, 14, 14, 14, 0, 0],
    [4, 4, 4, 4, 4, 4, 4, 4, 4, 0],
    [13, 13, 13, 13, 13, 13, 13, 13, 13, 13],
    [13, 13, 13, 13, 14, 13, 13, 13, 13, 0],
    [8, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [8, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [7, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [13, 0, 0, 0, 0, 0, 0, 0, 0, 0],
];
pub const R628JF_5382E0_H: [[u32; 10]; 9] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 0],
    [11, 11, 11, 11, 11, 11, 11, 11, 0, 0],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [19, 19, 19, 19, 19, 19, 19, 19, 19, 0],
    [10, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [10, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [13, 0, 0, 0, 0, 0, 0, 0, 0, 0],
];
pub const R628JF_5382E0_ID: [[u32; 10]; 9] = [
    [
        0x1003, 0x1004, 0x1005, 0x1006, 0x1007, 0x1008, 0x1009, 0x100A, 0x100B, 0,
    ],
    [
        0x100C, 0x100D, 0x100E, 0x100F, 0x1010, 0x1011, 0x1012, 0x1013, 0, 0,
    ],
    [
        0x1014, 0x1015, 0x1016, 0x1017, 0x1018, 0x1019, 0x101A, 0x101B, 0x101C, 0,
    ],
    [
        0x101D, 0x101E, 0x101F, 0x1020, 0x1021, 0x1022, 0x1023, 0x1024, 0x1025, 0x1026,
    ],
    [
        0x1027, 0x1028, 0x1029, 0x102A, 0x102B, 0x102C, 0x102D, 0x102E, 0x102F, 0,
    ],
    [0x1030, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0x1031, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0x1032, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0x1033, 0, 0, 0, 0, 0, 0, 0, 0, 0],
];

// sub_46F7A0
pub const R628JF_46F7A0_FMT_TITLE: &[u8] = b"%s%0*d\0"; // 0x5941A3
pub const R628JF_46F7A0_FMT_PRE: &[u8] = b"%s%s\0"; // 0x5941AA
pub const R628JF_46F7A0_COLOR_LO: u32 = 0x00FF_FFFF;
pub const R628JF_46F7A0_COLOR_HI: u32 = 0x40FF_FFFF;
pub const R628JF_46F7A0_FLAG_8: u8 = 8;
pub const R628JF_46F7A0_TITLE_WIDTH: u32 = 4;
pub const R628JF_46F7A0_FIELD_88: u32 = 88;
pub const R628JF_46F7A0_FIELD_11: u32 = 11;
pub const R628JF_46F7A0_FIELD_92: u32 = 92;
pub const R628JF_46F7A0_FIELD_100: u32 = 100;
pub const R628JF_46F7A0_FIELD_10: u32 = 10;
pub const R628JF_46F7A0_FIELD_116: u32 = 116;

// sub_4709A0
pub const R628JF_4709A0_NAME: &[u8] = b"audiotestText\0"; // 0x594304
pub const R628JF_4709A0_TEXT_IDS: [u32; 4] = [0x026D, 0x0114, 0x0116, 0];
pub const R628JF_4709A0_EXTRA: [u32; 4] = [0xC000, 0, 0xE000, 0];
pub const R628JF_4709A0_CLEAR_DF4: [bool; 4] = [true, false, true, false];
pub const R628JF_4709A0_CALL_ARGS: [u32; 3] = [8, 127, 64];
pub const R628JF_4709A0_FIELD_ICON: u32 = 88;

// sub_524B90
pub const R628JF_524B90_SCALE_BITS: u32 = 0x3780_0000; // 1.5258789e-5 = 2^-16
pub const R628JF_524B90_SCALE: f32 = 1.525_878_9e-5;

// sub_485270
pub const R628JF_485270_MAX: u32 = 0x12; // 18
pub const R628JF_485270_SECOND_ARG: u32 = 0x20D; // 525
pub const R628JF_485270_FIELD_V2: u32 = 4320; // 0x10E0
pub const R628JF_485270_FIELD_COUNT: u32 = 4328; // 0x10E8
pub const R628JF_485270_FIELD_SEL: u32 = 4384; // 0x1120
pub const R628JF_485270_FIELD_VALUE: u32 = 4468; // 0x1174
pub const R628JF_485270_ROW_BYTES: u32 = 112;
pub const R628JF_485270_FMT_TITLE: &[u8] = b"%s\0"; // 0x5961E4
pub const R628JF_485270_FMT_COUNT: &[u8] = b"%d %s\0"; // 0x5961E7
pub const R628JF_485270_FMT_VALUE: &[u8] = b"%s\0"; // 0x5961ED
pub const R628JF_485270_BUF_TITLE: u32 = 0x0072_6EF0;
pub const R628JF_485270_BUF_COUNT: u32 = 0x0072_6F68;
pub const R628JF_485270_BUF_VALUE: u32 = 0x0072_6FE0;

// sub_41FE10
pub const R628JF_41FE10_KEYS: [u32; 4] = [0x10, 0x20, 0x40, 0x80];
pub const R628JF_41FE10_CODES: [u32; 4] = [0x5D, 0x62, 0x5C, 0x5E];
pub const R628JF_41FE10_GATES: [u32; 4] = [5, 0, 7, 6]; // 0 = no gate compare
pub const R628JF_41FE10_INITIAL: u32 = 32;

// sub_4D3950
pub const R628JF_4D3950_FIELD_43C: u32 = 0x43C; // a2 + 1084
pub const R628JF_4D3950_FIELD_474: u32 = 0x474; // a2 + 1140
pub const R628JF_4D3950_LIMIT_180: u32 = 0x180; // +384
pub const R628JF_4D3950_GROUPS: [u32; 4] = [0x005B_AFC4, 0x005B_AFE4, 0x005B_B004, 0x005B_B024];
pub const R628JF_4D3950_VTABLE: u32 = 0x009E_7FEC;
pub const R628JF_4D3950_7CB094: u32 = 0x007C_B094;

// sub_550CD0
pub const R628JF_550CD0_OBJ: u32 = 0x43C; // 1084
pub const R628JF_550CD0_REQ: u32 = 0x440; // 1088
pub const R628JF_550CD0_FLAG: u32 = 0x444; // 1092
pub const R628JF_550CD0_AUX: u32 = 0x466;
pub const R628JF_550CD0_VTBL_SLOT: u32 = 0x80; // 128
pub const R628JF_550CD0_TICK_LAST: u32 = 0x005C_4388;
pub const R628JF_550CD0_TICK_DELTA: u32 = 0x005C_437C;
pub const R628JF_550CD0_TICK_MAX: u32 = 0x005C_4380;
pub const R628JF_550CD0_CS: u32 = 0x005C_3A24;
pub const R628JF_550CD0_QUEUE: u32 = 0x005C_3994;

// sub_4E79B0
pub const R628JF_4E79B0_FMT: &[u8] = b"%sSlides\\T%d_%02d.qfs\0"; // 0x59A0AA
pub const R628JF_4E79B0_BACK: &[u8] = b"back\0"; // 0x59A0C0
pub const R628JF_4E79B0_TABLE: [u32; 16] = [1, 0, 4, 5, 2, 3, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
pub const R628JF_4E79B0_RES_TYPE: u32 = 16;
pub const R628JF_4E79B0_CW_AFTER: [u32; 2] = [127, 895]; // 0x821560, 0x821564
pub const R628JF_4E79B0_CW_MASK: u32 = 0xFFFF_F0FF;

// sub_42EC20
pub const R628JF_42EC20_SPECIAL_MODES: [u32; 4] = [0, 1, 4, 5];
pub const R628JF_42EC20_SHORT_BASE: u32 = 240;
pub const R628JF_42EC20_LONG_BASE: u32 = 120;
pub const R628JF_42EC20_SHORT_MOD: u32 = 120;
pub const R628JF_42EC20_LONG_MOD: u32 = 60;
pub const R628JF_42EC20_THRESHOLD: u32 = 50;
pub const R628JF_42EC20_DIE: u32 = 100;

// sub_51BDA0
pub const R628JF_51BDA0_GLITCH: u32 = 0x0085_3B70;
pub const R628JF_51BDA0_LATCH: u32 = 0x0066_1970;
pub const R628JF_51BDA0_SAVED: u32 = 0x0066_1974;
pub const R628JF_51BDA0_VALUE: u32 = 0x0085_3B98;
pub const R628JF_51BDA0_KEY_TOGGLE: u32 = 0x3B; // 59
pub const R628JF_51BDA0_KEY_SWAP: u32 = 0x3D; // 61
pub const R628JF_51BDA0_KEY_RESET: u32 = 0x3C; // 60
pub const R628JF_51BDA0_KEY_SET: u32 = 0x3E; // 62
pub const R628JF_51BDA0_EVENT: u32 = 0x1B; // 27
pub const R628JF_51BDA0_PAUSE_HOOK: [u8; 5] = [0xE9, 0x5F, 0x7A, 0xD1, 0x0B];

// sub_416FE0
pub const R628JF_416FE0_FLAGSRC: u32 = 0x77E; // 1918
pub const R628JF_416FE0_WORD1448: u32 = 0x5A8; // 1448 (bit 0x200 == byte 1449 & 2)
pub const R628JF_416FE0_FLAGS: u32 = 0x5A9; // 1449
pub const R628JF_416FE0_FIELD_7F4: u32 = 0x7F4; // 2036
pub const R628JF_416FE0_FIELD_7FA: u32 = 0x7FA; // 2042
pub const R628JF_416FE0_FIELD_804: u32 = 0x804; // 2052
pub const R628JF_416FE0_FIELD_807: u32 = 0x807; // 2055
pub const R628JF_416FE0_FIELD_834: u32 = 0x834; // 2100
pub const R628JF_416FE0_THRESHOLD_BITS: u32 = 0x400F_0CB3; // 2.2351501
pub const R628JF_416FE0_IMM_2052: u32 = 1074728115; // 0x400F0CB3
pub const R628JF_416FE0_WORD_MASK: u32 = 0x200;

// ---------------------------------------------------------------------------
// Minimal executable models (pure Rust; no retail code/data copied).
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R628JfGlyph {
    pub w: u32,
    pub h: u32,
    pub id: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R628Jf5382Out {
    pub w: [[u32; 10]; 9],
    pub h: [[u32; 10]; 9],
    pub id: [[u32; 10]; 9],
    pub hits: u32,
    pub names: u32,
}

/// sub_5382E0: visit `c{row:02}{col}` for row 0..8 and col 0..9; on a lookup hit copy the
/// two shifted dwords and the 534AD0 glyph word at the row-major slots.
fn r628jf_5382e0_model(mut lookup: impl FnMut(&str) -> Option<R628JfGlyph>) -> R628Jf5382Out {
    let mut out = R628Jf5382Out {
        w: [[0; 10]; 9],
        h: [[0; 10]; 9],
        id: [[0; 10]; 9],
        hits: 0,
        names: 0,
    };
    for row in 0..R628JF_5382E0_ROWS {
        for col in 0..R628JF_5382E0_COLS {
            let name = format!("c{:02}{}", row, col);
            out.names += 1;
            if let Some(g) = lookup(&name) {
                out.w[row][col] = g.w;
                out.h[row][col] = g.h;
                out.id[row][col] = g.id;
                out.hits += 1;
            }
        }
    }
    out
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R628Jf46Input {
    pub has88: bool,
    pub flags11: u8,
    pub text92: &'static str,
    pub num116: u32,
    pub pre100: &'static str,
    pub word10: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct R628Jf46Out {
    pub title: String,
    pub combined: Option<String>,
    pub color: u32,
    pub coord: i32,
    pub draw_calls: u32,
    pub global_peak: u32,
    pub global_after: u32,
    pub v14: i32,
    pub ret: i32,
}

/// sub_46F7A0: updates the per-draw text prefix and optionally the 729290 global.
fn r628jf_46f7a0_model(
    inp: &R628Jf46Input,
    a2: i32,
    g729290: u32,
    prefix: &str,
    new_global: u32,
    sub_534620_ret: i32,
) -> R628Jf46Out {
    let mut out = R628Jf46Out {
        global_after: g729290,
        v14: a2,
        ..Default::default()
    };
    if !inp.has88 {
        return out;
    }
    let v10 = if inp.flags11 & R628JF_46F7A0_FLAG_8 != 0 {
        0x40u32
    } else {
        0xFFu32
    };
    let width = R628JF_46F7A0_TITLE_WIDTH as i32 - inp.text92.len() as i32;
    out.title = format!(
        "{}{:0>width$}",
        inp.text92,
        inp.num116,
        width = width.max(0) as usize
    );
    if !inp.pre100.is_empty() {
        out.combined = Some(format!("{}{}", prefix, inp.pre100));
        out.global_peak = new_global;
    }
    if sub_534620_ret > 0 {
        out.color = (v10 << 24) | R628JF_46F7A0_COLOR_LO;
        out.coord = inp.word10 >> 16;
        out.draw_calls = 1;
    }
    out.global_after = g729290;
    out.v14 = a2.wrapping_add(1);
    out.ret = 0;
    out
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R628Jf4709Out {
    pub icon_id: u32,
    pub assigned_icon: bool,
    pub e1f0_calls: u32,
    pub e1f0_extra: u32,
    pub out_689df0: u32,
    pub out_689df4: Option<u32>,
    pub ret: u32,
}

/// sub_4709A0: mode-switched "audiotestText" button setup.
fn r628jf_4709a0_model(mode: u32, found: bool, e1f0_ret: u32) -> R628Jf4709Out {
    let mut out = R628Jf4709Out::default();
    if mode > 2 {
        out.ret = mode;
        return out;
    }
    let m = mode as usize;
    if found {
        out.icon_id = R628JF_4709A0_TEXT_IDS[m];
        out.assigned_icon = true;
    }
    out.e1f0_calls = 1;
    out.e1f0_extra = R628JF_4709A0_EXTRA[m];
    out.out_689df0 = e1f0_ret;
    if R628JF_4709A0_CLEAR_DF4[m] {
        out.out_689df4 = Some(0);
    }
    out.ret = e1f0_ret;
    out
}

/// sub_524B90: expand one packed 6-byte colour into three floats (scaled by 2^-16)
/// and toggle the sign bit of each output float from the high bit of src[0..3].
/// Returns true when the function returns `a2` (sign bit of src[2] set).
fn r628jf_524b90_decode(src: &[u8; 6], out: &mut [u8; 12]) -> bool {
    let w0 = u16::from_le_bytes([src[0], src[1]]) as u32;
    let w1 = u16::from_le_bytes([src[2], src[3]]) as u32;
    let w2 = u16::from_le_bytes([src[4], src[5]]) as u32;
    let scale = f64::from(f32::from_bits(R628JF_524B90_SCALE_BITS));
    let x = ((((w0 & 0x7F) << 16) | (u32::from(src[3]) << 8)) as i32) as f64 * scale;
    let y =
        ((((w0.wrapping_mul(2) & 0xFFFF) >> 9) << 16) | ((w1 & 0xFF) << 8)) as i32 as f64 * scale;
    let z = ((((w1 & 0x7F) << 16) | (u32::from(src[5]) << 8)) as i32) as f64 * scale;
    let vals = [x as f32, y as f32, z as f32];
    for (i, v) in vals.iter().enumerate() {
        out[4 * i..4 * i + 4].copy_from_slice(&v.to_bits().to_le_bytes());
    }
    if src[0] & 0x80 != 0 {
        out[3] ^= 0x80;
    }
    if src[1] & 0x80 != 0 {
        out[7] ^= 0x80;
    }
    if src[2] & 0x80 != 0 {
        out[11] ^= 0x80;
        return true;
    }
    false
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct R628Jf485Out {
    pub title: Option<String>,
    pub count_line: Option<String>,
    pub value_line: Option<String>,
    pub release_calls: u32,
    pub ret: u32,
}

/// sub_485270: update three on-screen strings from the selected car record.
fn r628jf_485270_model(
    gate: bool,
    v8: bool,
    v2: i32,
    sub_4c6d80: bool,
    sub_4c6e30: bool,
    count: i32,
    row_value: u32,
    label_of: impl Fn(u32) -> String,
    value_of: impl Fn(u32) -> String,
) -> R628Jf485Out {
    let mut out = R628Jf485Out::default();
    if !gate || !v8 {
        return out;
    }
    out.release_calls = 1;
    out.ret = 1;
    if v2 < 0 || v2 as u32 > R628JF_485270_MAX || !sub_4c6d80 || !sub_4c6e30 {
        return out;
    }
    out.title = Some(label_of(v2 as u32));
    out.count_line = Some(format!("{} {}", count, label_of(R628JF_485270_SECOND_ARG)));
    out.value_line = Some(value_of(row_value));
    out
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R628Jf41Out {
    pub stored: u32,
    pub ret: u32,
    pub tone: Option<u32>,
    pub refreshed: bool,
}

/// sub_41FE10: refresh/tone-key handler with the 5ADCE8 last-key cache.
fn r628jf_41fe10_model(a1: u32, g_cf4: u32, g_ce4: u32, g_ce8: u32) -> R628Jf41Out {
    let mut out = R628Jf41Out {
        stored: g_ce8,
        ret: g_cf4,
        tone: None,
        refreshed: false,
    };
    if g_ce4 == 1 || a1 == 0 || g_cf4 > 0 {
        return out;
    }
    if a1 == g_ce8 {
        out.ret = a1;
        return out;
    }
    if let Some(i) = R628JF_41FE10_KEYS.iter().position(|k| *k == a1) {
        let gate = R628JF_41FE10_GATES[i];
        if gate == 0 || g_cf4 != gate {
            out.tone = Some(R628JF_41FE10_CODES[i]);
            out.refreshed = true;
        }
    }
    out.stored = a1;
    out.ret = a1;
    out
}

#[derive(Clone, Debug, PartialEq)]
pub struct R628Jf4DOut {
    pub applied: bool,
    pub v12: f32,
    pub globals: [u32; 8],
    pub calls: Vec<&'static str>,
}

/// sub_4D3950: min-clamped screen-space quad update through the 9E7FEC callback.
fn r628jf_4d3950_model(
    flag16_nonzero: bool,
    v11_1: u32,
    x_43c: f32,
    limit_180: f32,
    mut quads: impl FnMut(u32, u32) -> [u32; 4],
) -> R628Jf4DOut {
    let mut out = R628Jf4DOut {
        applied: false,
        v12: 0.0,
        globals: [0; 8],
        calls: Vec::new(),
    };
    if !flag16_nonzero || v11_1 != 1 {
        return out;
    }
    out.applied = true;
    out.v12 = if x_43c.abs() >= limit_180 {
        limit_180
    } else {
        x_43c.abs()
    };
    out.calls.push("4CEED0");
    let q = quads(2, v11_1);
    // v3=q[0], v4=q[1], v5=q[2], v6=q[3]
    out.globals = [q[1], q[0], q[3], q[0], q[3], q[2], q[1], q[2]];
    out.calls.push("469170");
    out.calls.push("9E7FEC");
    out.calls.push("4D3A70");
    out
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R628Jf550State {
    pub obj: u32,
    pub req: u32,
    pub flag: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct R628Jf550Out {
    pub ret: u32,
    pub calls: Vec<&'static str>,
    pub tick_delta: u32,
    pub tick_max: u32,
    pub tick_last: u32,
}

/// sub_550CD0: async request completion. `ctx.0` holds 5C4388 (last tick), `ctx.1`
/// holds 5C4380 (max delta), `ctx.2` holds 5C437C (current delta).
fn r628jf_550cd0_model(
    st: &mut R628Jf550State,
    ctx: &mut [u32; 3],
    tick_now: u32,
    upd_rc: u32,
    upd_id: u32,
) -> R628Jf550Out {
    let mut out = R628Jf550Out {
        ret: 1,
        calls: Vec::new(),
        tick_delta: ctx[2],
        tick_max: ctx[1],
        tick_last: ctx[0],
    };
    if st.obj == 0 {
        return out;
    }
    out.calls.push("vtbl_128_start");
    let delta = tick_now.wrapping_sub(ctx[0]);
    ctx[2] = delta;
    if delta > ctx[1] {
        ctx[1] = delta;
    }
    out.calls.push("leave_cs");
    out.calls.push("enter_cs");
    ctx[0] = tick_now;
    out.calls.push("54F4E0");
    if upd_rc == 0 && upd_id == st.req {
        st.flag = 0;
        out.tick_delta = ctx[2];
        out.tick_max = ctx[1];
        out.tick_last = ctx[0];
        return out;
    }
    if upd_rc == 0 {
        out.calls.push("vtbl_128_cancel");
    }
    st.flag = 0;
    st.req = 0;
    st.obj = 0;
    ctx[2] = 0;
    out.calls.push("leave_cs");
    out.calls.push("54CA40");
    out.ret = 0;
    out.tick_delta = 0;
    out.tick_max = ctx[1];
    out.tick_last = ctx[0];
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R628Jf4EOut {
    pub ran: bool,
    pub filename: String,
    pub calls: Vec<&'static str>,
    pub release: bool,
    pub cw_saved: u32,
    pub cw_active: u32,
}

/// sub_4E79B0: slide fades plus the x87 control-word save/mask at the end.
fn r628jf_4e79b0_model(
    guard: u32,
    idx: usize,
    prefix: &str,
    cw_before: u32,
    handle: bool,
) -> R628Jf4EOut {
    let mut out = R628Jf4EOut {
        ran: false,
        filename: String::new(),
        calls: Vec::new(),
        release: false,
        cw_saved: cw_before,
        cw_active: cw_before & R628JF_4E79B0_CW_MASK,
    };
    if guard != 0 {
        return out;
    }
    out.ran = true;
    out.filename = format!(
        "{}Slides\\T{}_{:02}.qfs",
        prefix,
        R628JF_4E79B0_TABLE[idx],
        guard & 0xFF
    );
    out.calls.extend([
        "4FC9D0", "545E80", "54C4A0", "54CF60", "469100", "4CE5E0", "4E7860",
    ]);
    if handle {
        out.release = true;
        out.calls.push("545B30");
    }
    for (i, pair) in [(0u32, 0u32), (1, 1), (1, 1)].iter().enumerate() {
        let _ = (i, pair);
        out.calls.extend(["46CE10", "9E8010", "4E75D0", "46CE60"]);
    }
    out.calls.push("469100");
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R628Jf42Path {
    Already,
    Armed,
    Special,
    Short,
    Long,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R628Jf42State {
    pub first: [u32; 6],
    pub flag: [u32; 6],
    pub t68: [u32; 6],
    pub t50: [u32; 6],
}

/// sub_42EC20: per-player timer arming; the two random branches pick 240..359 or 120..179.
fn r628jf_42ec20_model(
    st: &mut R628Jf42State,
    idx: usize,
    a2: bool,
    mode: u32,
    r100: u32,
    r_extra: u32,
) -> R628Jf42Path {
    if st.first[idx] != 0 {
        return R628Jf42Path::Already;
    }
    st.first[idx] = 1;
    if a2 {
        st.flag[idx] = 1;
        st.t68[idx] = u32::MAX;
        return R628Jf42Path::Armed;
    }
    if R628JF_42EC20_SPECIAL_MODES.contains(&mode) {
        st.flag[idx] = 1;
        st.t68[idx] = u32::MAX;
        return R628Jf42Path::Special;
    }
    if r100 % R628JF_42EC20_DIE <= R628JF_42EC20_THRESHOLD {
        st.t50[idx] = r_extra % R628JF_42EC20_SHORT_MOD + R628JF_42EC20_SHORT_BASE;
        st.flag[idx] = 0;
        R628Jf42Path::Short
    } else {
        st.flag[idx] = 1;
        st.t68[idx] = r_extra % R628JF_42EC20_LONG_MOD + R628JF_42EC20_LONG_BASE;
        R628Jf42Path::Long
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R628Jf51State {
    pub g70: u32,
    pub latch: u32,
    pub saved: u32,
    pub value: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct R628Jf51Out {
    pub ret: i32,
    pub event27: u32,
    pub calls: Vec<&'static str>,
}

/// sub_51BDA0: debug "glitch" toggle + latched camera value with extra hotkeys.
fn r628jf_51bda0_model(
    st: &mut R628Jf51State,
    f590: bool,
    k59: bool,
    k61: bool,
    k60: bool,
    k62: bool,
) -> R628Jf51Out {
    let mut out = R628Jf51Out::default();
    if st.g70 != 0 && (f590 || k59) {
        out.event27 = R628JF_51BDA0_EVENT;
        out.calls.push("49EA00");
        st.g70 = 0;
    } else if st.g70 == 0 && k59 {
        st.g70 = 1;
    }
    if k61 {
        st.latch = if st.latch == 0 { 1 } else { 0 };
        if st.latch != 0 {
            st.value = st.saved;
        } else {
            st.saved = st.value;
        }
    }
    if k60 {
        st.value = u32::MAX;
        st.saved = u32::MAX;
        out.ret = -1;
        return out;
    }
    if k62 {
        st.value = 1;
        st.saved = 1;
        out.ret = 1;
        return out;
    }
    // tail of the function: `if (661970 != 0) 661974 = result(0)`
    if st.latch != 0 {
        st.saved = 0;
    }
    out.ret = 0;
    out
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R628Jf416State {
    pub word1448: u32,
    pub f2036: f32,
    pub f2052: f32,
    pub s2042: i32,
    pub out2100: u32,
}

/// sub_416FE0: speed flag, abs-threshold clamp and the two conditionally negated paths.
fn r628jf_416fe0_model(st: &mut R628Jf416State, src1918_bit2: bool, g7c4cf0: u32) -> u32 {
    if src1918_bit2 {
        st.word1448 |= R628JF_416FE0_WORD_MASK;
    } else {
        st.word1448 &= !R628JF_416FE0_WORD_MASK;
    }
    let flag = st.word1448 & R628JF_416FE0_WORD_MASK != 0;
    let threshold = f32::from_bits(R628JF_416FE0_THRESHOLD_BITS);
    let abs = st.f2036.abs();
    if abs >= threshold {
        st.f2052 = st.f2036;
        let cond = if flag { 0u32 } else { 1u32 };
        if g7c4cf0 != cond && st.f2052 > 0.0 {
            st.out2100 = 0;
            return 0;
        }
        st.out2100 = 1;
        1
    } else {
        st.f2052 = f32::from_bits(R628JF_416FE0_IMM_2052);
        if g7c4cf0 != (st.word1448 & R628JF_416FE0_WORD_MASK) {
            st.f2052 = f32::from_bits(st.f2052.to_bits() ^ 0x8000_0000);
        }
        if (st.s2042 >> 16) <= 0 || !flag {
            st.out2100 = 0;
            return 0;
        }
        st.out2100 = 1;
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> &'static R628JfU32Obs {
        R628JF_U32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing observation {label}"))
    }

    #[test]
    fn r628jf_code_pins_and_specs() {
        assert_eq!(
            R628JF_DUMPS,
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
        assert_eq!(R628JF_FUNCS.len(), 12);
        assert_eq!(R628JF_TOTAL_BYTES, 3320);
        let total: u32 = R628JF_FUNCS.iter().map(|f| u32::from(f.size)).sum();
        assert_eq!(total, R628JF_TOTAL_BYTES);
        assert_eq!(
            R628JF_FUNCS
                .iter()
                .map(|f| u32::from(f.size))
                .collect::<Vec<_>>(),
            vec![272, 273, 274, 274, 275, 276, 276, 277, 279, 280, 281, 283]
        );
        let mut names: Vec<&str> = R628JF_FUNCS.iter().map(|f| f.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 12);
        let mut shas: Vec<&str> = R628JF_FUNCS.iter().map(|f| f.sha256).collect();
        shas.sort_unstable();
        shas.dedup();
        assert_eq!(shas.len(), 12);
        let mut fnvs: Vec<u64> = R628JF_FUNCS.iter().map(|f| f.fnv64).collect();
        fnvs.sort_unstable();
        fnvs.dedup();
        assert_eq!(fnvs.len(), 12);
        for f in R628JF_FUNCS.iter() {
            assert_eq!(f.sha256.len(), 64);
            assert!(f
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
            assert_ne!(f.fnv64, 0);
            assert_eq!(f.name, format!("sub_{:06X}", f.ea & 0x00FF_FFFF));
            assert!(f.test.starts_with("r628jf_"));
            assert!(!f.semantic.is_empty());
        }
        assert_eq!(
            R628JF_FUNCS[0].sha256,
            "292d94ac3a436c4167b170768f5eb9a85f92bceebb30c65e591c6fd45039ae77"
        );
        assert_eq!(R628JF_FUNCS[0].fnv64, 0xF92A_AA37_43AC_E73E);
        assert_eq!(
            R628JF_FUNCS[11].sha256,
            "2f420bd1f0533a707b84b4257321a2ceba429f0fae9248cc4c27c392939d9583"
        );
        assert_eq!(R628JF_FUNCS[11].fnv64, 0xECAB_351E_B702_E50C);
        // sub_51BDA0 is the only differing pin: 6/7 share its sha256, pause has a hook.
        assert_eq!(
            R628JF_FUNCS[10].sha256,
            "c6b151a08983b84615cf20e4ab49f66f7eabd1e324e03159257533471db75332"
        );
        assert_eq!(R628JF_51BDA0_PAUSE_HOOK[0], 0xE9);
        assert_eq!(R628JF_51BDA0_PAUSE_HOOK[4], 0x0B);
    }

    #[test]
    fn r628jf_consts_and_obs_table() {
        assert_eq!(R628JF_U32_OBS.len(), 40);
        for o in R628JF_U32_OBS.iter() {
            assert_eq!(o.vals.len(), 7, "{}", o.label);
        }
        assert_eq!(obs("5382E0.glyph_id0").vals, [0, 0, 0, 0, 0, 0x1003, 0]);
        assert_eq!(obs("5382E0.w0").vals, [4; 7]);
        assert_eq!(obs("5382E0.h0").vals, [1; 7]);
        assert_eq!(obs("46F7A0.729290").vals, [0, 0, 0, 0, 0, 52549440, 0]);
        for label in [
            "4709A0.7C3D0C",
            "4709A0.5CF098",
            "4709A0.689DF0",
            "4709A0.689DF4",
        ] {
            assert_eq!(obs(label).vals, [0; 7], "{label}");
        }
        assert_eq!(obs("41FE10.5ADCE8").vals, [32; 7]);
        assert_eq!(obs("41FE10.7C3CF4").vals, [0; 7]);
        assert_eq!(obs("41FE10.7C3CE4").vals, [0; 7]);
        assert_eq!(obs("41FE10.7C3CF0").vals, [100, 100, 100, 100, 100, 97, 97]);
        assert_eq!(
            obs("4D3950.7CB094").vals,
            [4316, 4316, 4316, 4316, 4316, 0, 4316]
        );
        assert_eq!(obs("4D3950.9E7FEC").vals[5], 0x7319_1260);
        for (label, v) in [
            ("4D3950.5BAFC4", 0x4553_5000u32),
            ("4D3950.5BAFC8", 0x44DB_6000),
            ("4D3950.5BAFE4", 0x456F_3000),
            ("4D3950.5BAFE8", 0x44DB_6000),
            ("4D3950.5BB004", 0x456F_3000),
            ("4D3950.5BB008", 0x4506_7000),
            ("4D3950.5BB024", 0x4553_5000),
            ("4D3950.5BB028", 0x4506_7000),
        ] {
            let o = obs(label);
            assert_eq!(o.vals[5], 0, "{label}");
            for i in [0usize, 1, 2, 3, 4, 6] {
                assert_eq!(o.vals[i], v, "{label}[{i}]");
            }
        }
        for label in [
            "550CD0.5C4388",
            "550CD0.5C4380",
            "550CD0.5C437C",
            "550CD0.5C3994",
        ] {
            assert_eq!(obs(label).vals, [0; 7], "{label}");
        }
        for v in obs("550CD0.5C3A24").vals.iter() {
            assert_ne!(*v, 0);
        }
        assert_eq!(obs("4E79B0.82581C").vals, [0; 7]);
        assert_eq!(obs("4E79B0.7C4CE4").vals, [0; 7]);
        assert_eq!(obs("4E79B0.821560").vals, [127; 7]);
        assert_eq!(obs("4E79B0.821564").vals, [895; 7]);
        assert_eq!(obs("42EC20.5CF348").vals, [0; 7]);
        assert_eq!(obs("42EC20.5CF360").vals, [0; 7]);
        assert_eq!(obs("42EC20.5AED68").vals, [120; 7]);
        assert_eq!(obs("42EC20.5AED50").vals, [240; 7]);
        for label in [
            "51BDA0.853B70",
            "51BDA0.661970",
            "51BDA0.661974",
            "51BDA0.853B98",
        ] {
            assert_eq!(obs(label).vals, [0; 7], "{label}");
        }
        assert_eq!(obs("416FE0.7C4CF0").vals, [0; 7]);

        assert_eq!(R628JF_5382E0_FMT, b"c%02d%d\0");
        assert_eq!(R628JF_46F7A0_FMT_TITLE, b"%s%0*d\0");
        assert_eq!(R628JF_46F7A0_FMT_PRE, b"%s%s\0");
        assert_eq!(R628JF_46F7A0_COLOR_HI, 0x40FF_FFFF);
        assert_eq!(R628JF_4709A0_NAME, b"audiotestText\0");
        assert_eq!(R628JF_4709A0_TEXT_IDS, [621, 276, 278, 0]);
        assert_eq!(R628JF_4709A0_EXTRA, [0xC000, 0, 0xE000, 0]);
        assert_eq!(R628JF_4709A0_CALL_ARGS, [8, 127, 64]);
        assert_eq!(R628JF_524B90_SCALE_BITS, 0x3780_0000);
        assert_eq!(
            f32::from_bits(R628JF_524B90_SCALE_BITS),
            R628JF_524B90_SCALE
        );
        assert_eq!(f32::from_bits(R628JF_524B90_SCALE_BITS), 2f32.powi(-16));
        assert_eq!(R628JF_485270_MAX, 18);
        assert_eq!(R628JF_485270_SECOND_ARG, 525);
        assert_eq!(R628JF_485270_FMT_TITLE, b"%s\0");
        assert_eq!(R628JF_485270_FMT_COUNT, b"%d %s\0");
        assert_eq!(R628JF_485270_FMT_VALUE, b"%s\0");
        assert_eq!(R628JF_485270_ROW_BYTES, 112);
        assert_eq!(R628JF_41FE10_KEYS, [0x10, 0x20, 0x40, 0x80]);
        assert_eq!(R628JF_41FE10_CODES, [0x5D, 0x62, 0x5C, 0x5E]);
        assert_eq!(R628JF_41FE10_GATES, [5, 0, 7, 6]);
        assert_eq!(R628JF_41FE10_INITIAL, 32);
        assert_eq!(R628JF_4D3950_GROUPS[0], 0x005B_AFC4);
        assert_eq!(R628JF_4D3950_GROUPS[3], 0x005B_B024);
        assert_eq!(R628JF_4D3950_LIMIT_180, 384);
        assert_eq!(R628JF_550CD0_VTBL_SLOT, 128);
        assert_eq!(R628JF_4E79B0_FMT, b"%sSlides\\T%d_%02d.qfs\0");
        assert_eq!(R628JF_4E79B0_BACK, b"back\0");
        assert_eq!(R628JF_4E79B0_TABLE[0], 1);
        assert_eq!(R628JF_4E79B0_TABLE[1], 0);
        assert_eq!(R628JF_4E79B0_TABLE[15], 15);
        assert_eq!(R628JF_4E79B0_TABLE[5], 3);
        assert_eq!(R628JF_4E79B0_CW_MASK, 0xFFFF_F0FF);
        assert_eq!(895 & R628JF_4E79B0_CW_MASK, 127);
        assert_eq!(R628JF_4E79B0_CW_AFTER, [127, 895]);
        assert_eq!(R628JF_42EC20_SPECIAL_MODES, [0, 1, 4, 5]);
        assert_eq!(R628JF_42EC20_SHORT_BASE, 240);
        assert_eq!(R628JF_42EC20_LONG_BASE, 120);
        assert_eq!(R628JF_42EC20_SHORT_MOD, 120);
        assert_eq!(R628JF_42EC20_LONG_MOD, 60);
        assert_eq!(R628JF_42EC20_THRESHOLD, 50);
        assert_eq!(R628JF_42EC20_DIE, 100);
        assert_eq!(R628JF_51BDA0_EVENT, 27);
        assert_eq!(R628JF_51BDA0_KEY_TOGGLE, 59);
        assert_eq!(R628JF_51BDA0_KEY_SWAP, 61);
        assert_eq!(R628JF_51BDA0_KEY_RESET, 60);
        assert_eq!(R628JF_51BDA0_KEY_SET, 62);
        assert_eq!(R628JF_416FE0_THRESHOLD_BITS, R628JF_416FE0_IMM_2052);
        assert_eq!(R628JF_416FE0_IMM_2052, 1074728115);
        assert!((f32::from_bits(R628JF_416FE0_THRESHOLD_BITS) - 2.2351501).abs() < 1e-6);
        assert_eq!(R628JF_416FE0_WORD_MASK, 0x200);
        assert_eq!(0x200u32.to_le_bytes()[1] & 2, 2);
    }

    #[test]
    fn r628jf_5382e0_glyph_grid() {
        // dump: dialog holds the 49 populated ids 0x1003..0x1033, the other six are zero
        assert_eq!(obs("5382E0.glyph_id0").vals, [0, 0, 0, 0, 0, 0x1003, 0]);
        assert_eq!(
            R628JF_5382E0_ID
                .iter()
                .map(|r| r.iter().filter(|v| **v != 0).count())
                .collect::<Vec<_>>(),
            vec![9, 8, 9, 10, 9, 1, 1, 1, 1]
        );
        let mut seen = vec![false; 90];
        let out = r628jf_5382e0_model(|name| {
            let row: usize = name[1..3].parse().unwrap();
            let col: usize = name[3..].parse().unwrap();
            assert_eq!(name, format!("c{:02}{}", row, col));
            assert!(row < 9 && col < 10);
            seen[row * 10 + col] = true;
            if R628JF_5382E0_ID[row][col] != 0 {
                Some(R628JfGlyph {
                    w: R628JF_5382E0_W[row][col],
                    h: R628JF_5382E0_H[row][col],
                    id: R628JF_5382E0_ID[row][col],
                })
            } else {
                None
            }
        });
        assert!(seen.iter().all(|v| *v));
        assert_eq!(out.names, 90);
        assert_eq!(out.hits, 49);
        assert_eq!(out.w, R628JF_5382E0_W);
        assert_eq!(out.h, R628JF_5382E0_H);
        assert_eq!(out.id, R628JF_5382E0_ID);
        assert_eq!(out.w[0][0], obs("5382E0.w0").vals[0]);
        assert_eq!(out.h[0][0], obs("5382E0.h0").vals[0]);
        // pairfinal has no glyph objects: lookup misses -> everything stays zero
        let miss = r628jf_5382e0_model(|_| None);
        assert_eq!(miss.hits, 0);
        assert_eq!(miss.names, 90);
        assert_eq!(miss.id[3][5], 0);
        assert_eq!(miss.w, [[0; 10]; 9]);
        assert_eq!(R628JF_5382E0_ROWS * R628JF_5382E0_COLS, 90);
        assert_eq!(R628JF_5382E0_SLOT_DWORDS, 20);
        assert_eq!(R628JF_5382E0_GLYPH_ROW_DWORDS, 10);
    }

    #[test]
    fn r628jf_46f7a0_title_text() {
        assert_eq!(obs("46F7A0.729290").vals[5], 52549440);
        assert_eq!(obs("46F7A0.729290").vals[0], 0);
        let base = R628Jf46Input {
            has88: true,
            flags11: 0,
            text92: "AB",
            num116: 7,
            pre100: "",
            word10: 0x0005_0000,
        };
        let out = r628jf_46f7a0_model(&base, 3, 0, "PC", 52549440, 1);
        assert_eq!(out.title, "AB07"); // %s%0*d, width 4 - len("AB") = 2
        assert_eq!(out.combined, None);
        assert_eq!(out.global_peak, 0);
        assert_eq!(out.global_after, 0);
        assert_eq!(out.color, 0xFFFF_FFFF);
        assert_eq!(out.coord, 5);
        assert_eq!(out.draw_calls, 1);
        assert_eq!(out.v14, 4);
        assert_eq!(out.ret, 0);
        let hi = r628jf_46f7a0_model(
            &R628Jf46Input { flags11: 8, ..base },
            3,
            0,
            "PC",
            52549440,
            1,
        );
        assert_eq!(hi.color, 0x40FF_FFFF);
        assert_eq!(hi.title, "AB07");
        let pre = r628jf_46f7a0_model(
            &R628Jf46Input {
                pre100: "X",
                text92: "S",
                num116: 12,
                ..base
            },
            0,
            0,
            "PC",
            52549440,
            0,
        );
        assert_eq!(pre.title, "S012"); // width 3
        assert_eq!(pre.combined, Some("PCX".to_string()));
        assert_eq!(pre.global_peak, 52549440);
        assert_eq!(pre.global_after, 0); // 729290 restored
        assert_eq!(pre.draw_calls, 0);
        assert_eq!(pre.color, 0);
        let missing = r628jf_46f7a0_model(
            &R628Jf46Input {
                has88: false,
                ..base
            },
            9,
            0,
            "PC",
            1,
            1,
        );
        assert_eq!(missing.title, "");
        assert_eq!(missing.v14, 9);
        assert_eq!(missing.draw_calls, 0);
        assert_eq!(missing.global_peak, 0);
        // 534620() <= 0: no 536110 tail call
        assert_eq!(
            r628jf_46f7a0_model(&base, 3, 0, "PC", 52549440, 0).draw_calls,
            0
        );
    }

    #[test]
    fn r628jf_4709a0_audiotest_branches() {
        assert_eq!(obs("4709A0.7C3D0C").vals, [0; 7]);
        assert_eq!(obs("4709A0.5CF098").vals, [0; 7]);
        assert_eq!(obs("4709A0.689DF0").vals, [0; 7]);
        assert_eq!(obs("4709A0.689DF4").vals, [0; 7]);
        let mut rows = Vec::new();
        for mode in 0..4u32 {
            rows.push(r628jf_4709a0_model(mode, true, 0x1234));
        }
        assert_eq!(rows[0].icon_id, 0x26D);
        assert_eq!(rows[1].icon_id, 0x114);
        assert_eq!(rows[2].icon_id, 0x116);
        assert_eq!(rows[0].e1f0_extra, 0xC000);
        assert_eq!(rows[1].e1f0_extra, 0);
        assert_eq!(rows[2].e1f0_extra, 0xE000);
        for r in rows[..3].iter() {
            assert!(r.assigned_icon);
            assert_eq!(r.e1f0_calls, 1);
            assert_eq!(r.out_689df0, 0x1234);
            assert_eq!(r.ret, 0x1234);
        }
        assert_eq!(rows[0].out_689df4, Some(0));
        assert_eq!(rows[1].out_689df4, None);
        assert_eq!(rows[2].out_689df4, Some(0));
        assert_eq!(
            rows[3],
            R628Jf4709Out {
                ret: 3,
                ..Default::default()
            }
        );
        // not found: 42E1F0 still runs for modes 0..2, icon untouched
        let miss = r628jf_4709a0_model(0, false, 0x99);
        assert!(!miss.assigned_icon);
        assert_eq!(miss.icon_id, 0);
        assert_eq!(miss.e1f0_calls, 1);
        assert_eq!(miss.out_689df4, Some(0));
        assert_eq!(r628jf_4709a0_model(1, false, 7).out_689df4, None);
        assert_eq!(R628JF_4709A0_FIELD_ICON, 88);
    }

    #[test]
    fn r628jf_524b90_rgb555_decode() {
        let mut out = [0u8; 12];
        assert!(!r628jf_524b90_decode(&[0, 0, 0, 0, 0, 0], &mut out));
        assert_eq!(out, [0u8; 12]);
        // w0 = 0x00FF -> x = 0x7F0000 * 2^-16 = 127.0, all other terms 0
        assert!(!r628jf_524b90_decode(
            &[0x7F, 0x00, 0x00, 0x00, 0x00, 0x00],
            &mut out
        ));
        let f = |o: &[u8], i: usize| f32::from_le_bytes(o[4 * i..4 * i + 4].try_into().unwrap());
        assert_eq!(f(&out, 0), 127.0);
        assert_eq!(f(&out, 1), 0.0);
        assert_eq!(f(&out, 2), 0.0);
        // high bit of src[1] flips the sign of the y float (out byte 7)
        assert!(!r628jf_524b90_decode(
            &[0x00, 0x80, 0x00, 0x00, 0x00, 0x00],
            &mut out
        ));
        assert_eq!(f(&out, 0), 0.0);
        assert_eq!(f(&out, 1), -0.0);
        assert_eq!(out[7] ^ 0x80, 0);
        // w1 = 0x8000: x = src[3]<<8 = 0x8000 -> 0.5 ; y uses low byte 0
        assert!(!r628jf_524b90_decode(
            &[0x00, 0x00, 0x00, 0x80, 0x00, 0x00],
            &mut out
        ));
        assert_eq!(f(&out, 0), 0.5);
        assert_eq!(f(&out, 1), 0.0);
        // w1=0x007F -> z = 0x7F0000*2^-16 = 127.0; src[2] high bit (0x7F has 0)
        assert!(!r628jf_524b90_decode(
            &[0x00, 0x00, 0x7F, 0x00, 0x00, 0x00],
            &mut out
        ));
        assert_eq!(f(&out, 2), 127.0);
        // all sign bits set -> returns true (a2) and all three floats negated
        assert!(r628jf_524b90_decode(
            &[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF],
            &mut out
        ));
        assert!(f(&out, 0) < 0.0 && f(&out, 1) < 0.0 && f(&out, 2) < 0.0);
        for i in 0..3 {
            let v = f(&out, i);
            let raw = [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF];
            let w0 = u16::from_le_bytes([raw[0], raw[1]]) as f64;
            let w1 = u16::from_le_bytes([raw[2], raw[3]]) as f64;
            let expected = match i {
                0 => (((u32::from(raw[0]) & 0x7F) << 16) | (u32::from(raw[3]) << 8)) as f64,
                1 => {
                    ((((2.0 * w0) as u16 >> 9) as u32) << 16 | ((raw[3] as u32) & 0xFF) << 8) as f64
                }
                _ => (((u32::from(raw[2]) & 0x7F) << 16) | (u32::from(raw[5]) << 8)) as f64,
            };
            assert_eq!(
                v,
                -(expected * f64::from(R628JF_524B90_SCALE)) as f32,
                "channel {i}"
            );
            let _ = w1;
        }
    }

    #[test]
    fn r628jf_485270_panel_labels() {
        assert_eq!(R628JF_485270_SECOND_ARG, 525);
        let label = |id: u32| format!("L{id}");
        let value = |id: u32| format!("V{id}");
        let ok = r628jf_485270_model(true, true, 18, true, true, 42, 0x77, label, value);
        assert_eq!(ok.title, Some("L18".to_string()));
        assert_eq!(ok.count_line, Some("42 L525".to_string()));
        assert_eq!(ok.value_line, Some("V119".to_string()));
        assert_eq!(ok.release_calls, 1);
        for (v2, writes) in [
            (-1i32, false),
            (0, true),
            (18, true),
            (19, false),
            (100, false),
        ] {
            let o = r628jf_485270_model(true, true, v2, true, true, 1, 2, label, value);
            assert_eq!(o.title.is_some(), writes, "v2={v2}");
            assert_eq!(o.release_calls, 1);
        }
        let gate_off = r628jf_485270_model(false, true, 1, true, true, 1, 2, label, value);
        assert_eq!(gate_off, R628Jf485Out::default());
        let no_v8 = r628jf_485270_model(true, false, 1, true, true, 1, 2, label, value);
        assert_eq!(no_v8.release_calls, 0);
        assert!(no_v8.title.is_none());
        for (a, b) in [(false, true), (true, false), (false, false)] {
            let o = r628jf_485270_model(true, true, 3, a, b, 1, 2, label, value);
            assert!(o.title.is_none());
            assert_eq!(o.release_calls, 1);
        }
        assert_eq!(R628JF_485270_FIELD_V2, 4320);
        assert_eq!(R628JF_485270_FIELD_COUNT, 4328);
        assert_eq!(R628JF_485270_FIELD_SEL, 4384);
        assert_eq!(R628JF_485270_FIELD_VALUE, 4468);
        assert_eq!(4468 - 112, 4356);
    }

    #[test]
    fn r628jf_41fe10_refresh_key_state() {
        assert_eq!(obs("41FE10.7C3CF4").vals, [0; 7]);
        assert_eq!(obs("41FE10.7C3CE4").vals, [0; 7]);
        assert_eq!(obs("41FE10.5ADCE8").vals, [32; 7]);
        assert_eq!(obs("41FE10.7C3CF0").vals, [100, 100, 100, 100, 100, 97, 97]);
        // dump state: cf4=0, ce4=0, ce8=32. a1==32 hits the cache and does nothing.
        let same = r628jf_41fe10_model(32, 0, 0, 32);
        assert_eq!(same.tone, None);
        assert!(!same.refreshed);
        assert_eq!(same.stored, 32);
        assert_eq!(same.ret, 32);
        for (i, key) in R628JF_41FE10_KEYS.iter().enumerate() {
            let o = r628jf_41fe10_model(*key, 0, 0, 0);
            assert_eq!(o.tone, Some(R628JF_41FE10_CODES[i]), "key {key:#x}");
            assert!(o.refreshed);
            assert_eq!(o.stored, *key);
            assert_eq!(o.ret, *key);
        }
        // gate compare: cf4 > 0 returns before the switch, so gate values 5/7/6 are
        // structurally unreachable; only cf4 == 0 reaches the key handler.
        assert_eq!(r628jf_41fe10_model(0x10, 5, 0, 0).tone, None);
        assert_eq!(r628jf_41fe10_model(0x40, 7, 0, 0).tone, None);
        assert_eq!(r628jf_41fe10_model(0x80, 6, 0, 0).tone, None);
        assert_eq!(r628jf_41fe10_model(0x10, 0, 0, 0).tone, Some(0x5D));
        assert_eq!(r628jf_41fe10_model(0x40, 0, 0, 0).tone, Some(0x5C));
        assert_eq!(r628jf_41fe10_model(0x80, 0, 0, 0).tone, Some(0x5E));
        assert_eq!(r628jf_41fe10_model(0x20, 0, 0, 0).tone, Some(0x62));
        // generic keys just store and return
        let other = r628jf_41fe10_model(0x33, 0, 0, 32);
        assert_eq!((other.tone, other.stored, other.ret), (None, 0x33, 0x33));
        // guards: ce4==1, a1==0, cf4>0 return cf4
        let g = r628jf_41fe10_model(0x20, 3, 1, 32);
        assert_eq!((g.ret, g.stored, g.tone), (3, 32, None));
        let z = r628jf_41fe10_model(0, 0, 0, 32);
        assert_eq!((z.ret, z.stored, z.tone), (0, 32, None));
        let pos = r628jf_41fe10_model(0x20, 4, 0, 32);
        assert_eq!((pos.ret, pos.stored, pos.tone), (4, 32, None));
    }

    #[test]
    fn r628jf_4d3950_screen_quad_update() {
        // decoded dump floats: v4=3381, v3=1755, v6=3827, v5=2151
        let v3 = f32::from_bits(0x44DB_6000);
        let v4 = f32::from_bits(0x4553_5000);
        let v5 = f32::from_bits(0x4506_7000);
        let v6 = f32::from_bits(0x456F_3000);
        assert_eq!((v3, v4, v5, v6), (1755.0, 3381.0, 2151.0, 3827.0));
        let out = r628jf_4d3950_model(true, 1, -12.5, 7.25, |a, b| {
            assert_eq!((a, b), (2, 1));
            [v3.to_bits(), v4.to_bits(), v5.to_bits(), v6.to_bits()]
        });
        assert!(out.applied);
        assert_eq!(out.v12, 7.25);
        assert_eq!(out.calls, vec!["4CEED0", "469170", "9E7FEC", "4D3A70"]);
        for (i, label) in [
            "4D3950.5BAFC4",
            "4D3950.5BAFC8",
            "4D3950.5BAFE4",
            "4D3950.5BAFE8",
            "4D3950.5BB004",
            "4D3950.5BB008",
            "4D3950.5BB024",
            "4D3950.5BB028",
        ]
        .iter()
        .enumerate()
        {
            assert_eq!(out.globals[i], obs(label).vals[0], "{label}");
            assert_eq!(out.globals[i], obs(label).vals[6], "{label} pause");
            assert_eq!(obs(label).vals[5], 0, "{label} dialog");
        }
        // min selection: x smaller than the limit keeps |x|
        let small = r628jf_4d3950_model(true, 1, -3.25, 7.25, |_, _| [0; 4]);
        assert_eq!(small.v12, 3.25);
        let equal = r628jf_4d3950_model(true, 1, -7.25, 7.25, |_, _| [0; 4]);
        assert_eq!(equal.v12, 7.25);
        let pos = r628jf_4d3950_model(true, 1, 2.5, 7.25, |_, _| [0; 4]);
        assert_eq!(pos.v12, 2.5);
        // early returns: v11[4]==0 or v11[1]!=1
        let off = r628jf_4d3950_model(false, 1, 1.0, 1.0, |_, _| [1; 4]);
        assert!(!off.applied);
        assert!(off.calls.is_empty());
        assert_eq!(off.globals, [0; 8]);
        let wrong = r628jf_4d3950_model(true, 2, 1.0, 1.0, |_, _| [1; 4]);
        assert!(!wrong.applied);
        assert_eq!(R628JF_4D3950_FIELD_43C, 1084);
        assert_eq!(R628JF_4D3950_FIELD_474, 1140);
        assert_eq!(R628JF_4D3950_LIMIT_180, 384);
    }

    #[test]
    fn r628jf_550cd0_request_state_machine() {
        for label in [
            "550CD0.5C4388",
            "550CD0.5C4380",
            "550CD0.5C437C",
            "550CD0.5C3994",
        ] {
            assert_eq!(obs(label).vals, [0; 7], "{label}");
        }
        let mut st = R628Jf550State::default();
        let mut ctx = [0u32; 3];
        let idle = r628jf_550cd0_model(&mut st, &mut ctx, 50, 0, 0);
        assert_eq!(idle.ret, 1);
        assert!(idle.calls.is_empty());
        assert_eq!(ctx, [0; 3]);
        // success: tick delta recorded, peak raised, request id kept, flag cleared
        st = R628Jf550State {
            obj: 0x1234,
            req: 0x55,
            flag: 1,
        };
        ctx = [1000, 0, 0];
        let ok = r628jf_550cd0_model(&mut st, &mut ctx, 1017, 0, 0x55);
        assert_eq!(ok.ret, 1);
        assert_eq!(
            ok.calls,
            vec!["vtbl_128_start", "leave_cs", "enter_cs", "54F4E0"]
        );
        assert_eq!((ctx[0], ctx[1], ctx[2]), (1017, 17, 17));
        assert_eq!((st.obj, st.req, st.flag), (0x1234, 0x55, 0));
        // second shorter delta: current delta updated, max stays 17
        let ok2 = r628jf_550cd0_model(&mut st, &mut ctx, 1026, 0, 0x55);
        assert_eq!(ok2.ret, 1);
        assert_eq!((ctx[0], ctx[1], ctx[2]), (1026, 17, 9));
        // mismatch id: cancel callback via vtable slot 0x80, full clear, 54CA40(queue)
        let bad = r628jf_550cd0_model(&mut st, &mut ctx, 1030, 0, 0x66);
        assert_eq!(bad.ret, 0);
        assert!(bad.calls.contains(&"vtbl_128_cancel"));
        assert_eq!(*bad.calls.last().unwrap(), "54CA40");
        assert_eq!((st.obj, st.req, st.flag), (0, 0, 0));
        assert_eq!((ctx[0], ctx[1], ctx[2]), (1030, 17, 0));
        // nonzero 54F4E0 return: no cancel call, still clears
        st = R628Jf550State {
            obj: 7,
            req: 8,
            flag: 1,
        };
        ctx = [0, 0, 0];
        let err = r628jf_550cd0_model(&mut st, &mut ctx, 5, 4, 8);
        assert_eq!(err.ret, 0);
        assert!(!err.calls.contains(&"vtbl_128_cancel"));
        assert_eq!((st.obj, st.req, st.flag), (0, 0, 0));
        assert_eq!((ctx[0], ctx[1], ctx[2]), (5, 5, 0));
        assert_eq!(R628JF_550CD0_VTBL_SLOT, 128);
        assert_eq!(R628JF_550CD0_OBJ, 1084);
        assert_eq!(R628JF_550CD0_REQ, 1088);
        assert_eq!(R628JF_550CD0_FLAG, 1092);
    }

    #[test]
    fn r628jf_4e79b0_slides_and_fpu_cw() {
        assert_eq!(obs("4E79B0.821560").vals, [127; 7]);
        assert_eq!(obs("4E79B0.821564").vals, [895; 7]);
        assert_eq!(obs("4E79B0.82581C").vals, [0; 7]);
        assert_eq!(obs("4E79B0.7C4CE4").vals, [0; 7]);
        let out = r628jf_4e79b0_model(0, 0, "", 895, true);
        assert!(out.ran);
        assert_eq!(out.filename, "Slides\\T1_00.qfs");
        assert_eq!(out.cw_saved, 895);
        assert_eq!(out.cw_active, 127);
        assert!(out.release);
        assert_eq!(
            out.calls,
            vec![
                "4FC9D0", "545E80", "54C4A0", "54CF60", "469100", "4CE5E0", "4E7860", "545B30",
                "46CE10", "9E8010", "4E75D0", "46CE60", "46CE10", "9E8010", "4E75D0", "46CE60",
                "46CE10", "9E8010", "4E75D0", "46CE60", "469100"
            ]
        );
        let off = r628jf_4e79b0_model(1, 0, "", 895, true);
        assert!(!off.ran);
        assert!(off.calls.is_empty());
        assert_eq!(off.filename, "");
        assert_eq!((off.cw_saved, off.cw_active), (895, 127));
        // prefix comes from 4FC9D0(); 7C4CE4 indexes the 5BA1D0 table (dump idx 0 -> T1)
        let pre = r628jf_4e79b0_model(0, 5, "PC:", 895, false);
        assert_eq!(pre.filename, "PC:Slides\\T3_00.qfs");
        assert!(!pre.release);
        assert!(!pre.calls.contains(&"545B30"));
        for idx in 0..16usize {
            let f = r628jf_4e79b0_model(0, idx, "", 895, false).filename;
            assert_eq!(
                f,
                format!("Slides\\T{}_{:02}.qfs", R628JF_4E79B0_TABLE[idx], 0)
            );
        }
        for cw in [0x037Fu32, 0x027F, 0x007F, 0xF07F, 0xFFFF] {
            let o = r628jf_4e79b0_model(0, 0, "", cw, false);
            assert_eq!(o.cw_saved, cw);
            assert_eq!(o.cw_active, cw & 0xFFFF_F0FF);
        }
        assert_eq!(R628JF_4E79B0_RES_TYPE, 16);
    }

    #[test]
    fn r628jf_42ec20_timer_roll() {
        assert_eq!(obs("42EC20.5CF348").vals, [0; 7]);
        assert_eq!(obs("42EC20.5CF360").vals, [0; 7]);
        assert_eq!(obs("42EC20.5AED68").vals, [120; 7]);
        assert_eq!(obs("42EC20.5AED50").vals, [240; 7]);
        let empty = R628Jf42State {
            first: [0; 6],
            flag: [0; 6],
            t68: [0; 6],
            t50: [0; 6],
        };
        // r100 % 100 == 50 -> short branch, r_extra % 120 + 240
        let mut st = empty;
        assert_eq!(
            r628jf_42ec20_model(&mut st, 0, false, 3, 10050, 10000),
            R628Jf42Path::Short
        );
        assert_eq!(st.first[0], 1);
        assert_eq!(st.t50[0], 10000 % 120 + 240);
        assert_eq!(st.flag[0], 0);
        assert_eq!(st.t50[0], 280);
        assert_eq!(st.t68[0], 0);
        // r100 % 100 == 51 -> long branch, r_extra % 60 + 120
        let mut st = empty;
        assert_eq!(
            r628jf_42ec20_model(&mut st, 1, false, 6, 10051, 10000),
            R628Jf42Path::Long
        );
        assert_eq!(st.t68[1], 10000 % 60 + 120);
        assert_eq!(st.t68[1], 160);
        assert_eq!(st.flag[1], 1);
        // second call never changes state
        let before = st;
        assert_eq!(
            r628jf_42ec20_model(&mut st, 1, true, 0, 0, 0),
            R628Jf42Path::Already
        );
        assert_eq!(st, before);
        // a2 != 0 -> armed with -1
        let mut st = empty;
        assert_eq!(
            r628jf_42ec20_model(&mut st, 2, true, 3, 0, 0),
            R628Jf42Path::Armed
        );
        assert_eq!((st.first[2], st.flag[2], st.t68[2]), (1, 1, u32::MAX));
        // 7C4CE4 in {0,1,4,5} -> special branch (dump value is 0)
        for mode in 0..7u32 {
            let mut st = empty;
            let got = r628jf_42ec20_model(&mut st, 3, false, mode, 0, 0);
            if R628JF_42EC20_SPECIAL_MODES.contains(&mode) {
                assert_eq!(got, R628Jf42Path::Special, "mode {mode}");
                assert_eq!((st.flag[3], st.t68[3]), (1, u32::MAX));
            } else {
                assert_eq!(got, R628Jf42Path::Short, "mode {mode}");
            }
        }
        // thresholds through the %100 die: 49/50/51
        for (r, want) in [
            (10049u32, R628Jf42Path::Short),
            (10050, R628Jf42Path::Short),
            (10051, R628Jf42Path::Long),
        ] {
            let mut st = empty;
            assert_eq!(r628jf_42ec20_model(&mut st, 4, false, 2, r, 7), want);
        }
        assert_eq!(R628JF_42EC20_SHORT_MOD + R628JF_42EC20_SHORT_BASE, 360);
        assert_eq!(R628JF_42EC20_LONG_MOD + R628JF_42EC20_LONG_BASE, 180);
    }

    #[test]
    fn r628jf_51bda0_input_latch() {
        for label in [
            "51BDA0.853B70",
            "51BDA0.661970",
            "51BDA0.661974",
            "51BDA0.853B98",
        ] {
            assert_eq!(obs(label).vals, [0; 7], "{label}");
        }
        let mut st = R628Jf51State::default();
        let none = r628jf_51bda0_model(&mut st, false, false, false, false, false);
        assert_eq!(none.ret, 0);
        assert_eq!(none.event27, 0);
        assert_eq!(st, R628Jf51State::default());
        // toggle key 59 sets the flag when zero, then (with flag set) clears it + event 27
        let on = r628jf_51bda0_model(&mut st, false, true, false, false, false);
        assert_eq!(st.g70, 1);
        assert_eq!(on.event27, 0);
        let off = r628jf_51bda0_model(&mut st, false, true, false, false, false);
        assert_eq!(st.g70, 0);
        assert_eq!(off.event27, 27);
        assert_eq!(off.calls, vec!["49EA00"]);
        // f590(1,1) also forces the toggle off with the event
        st.g70 = 1;
        let forced = r628jf_51bda0_model(&mut st, true, false, false, false, false);
        assert_eq!(st.g70, 0);
        assert_eq!(forced.event27, 27);
        // 61 swaps latch/saved in both directions; saved <- value when going to 0
        st = R628Jf51State {
            g70: 0,
            latch: 0,
            saved: 0xABC,
            value: 0x123,
        };
        r628jf_51bda0_model(&mut st, false, false, true, false, false);
        // latch=1 copies saved->value, then the tail (latch != 0) writes saved = 0
        assert_eq!((st.latch, st.saved, st.value), (1, 0, 0xABC));
        r628jf_51bda0_model(&mut st, false, false, true, false, false);
        assert_eq!((st.latch, st.saved, st.value), (0, 0xABC, 0xABC));
        st.value = 0x456;
        r628jf_51bda0_model(&mut st, false, false, true, false, false);
        assert_eq!((st.latch, st.saved, st.value), (1, 0, 0xABC));
        // 60 resets both to -1, returns -1
        let reset = r628jf_51bda0_model(&mut st, false, false, false, true, false);
        assert_eq!(reset.ret, -1);
        assert_eq!((st.value, st.saved), (u32::MAX, u32::MAX));
        // 62 sets both to 1, returns 1 (overrides the latch copy)
        let set = r628jf_51bda0_model(&mut st, false, false, false, false, true);
        assert_eq!(set.ret, 1);
        assert_eq!((st.value, st.saved), (1, 1));
        // 60 wins over 62 when both are pressed
        let both = r628jf_51bda0_model(&mut st, false, false, false, true, true);
        assert_eq!(both.ret, -1);
        assert_eq!((st.value, st.saved), (u32::MAX, u32::MAX));
        // latch set and no 60/62: saved is cleared but ret stays 0
        st = R628Jf51State {
            g70: 0,
            latch: 1,
            saved: 99,
            value: 99,
        };
        let hold = r628jf_51bda0_model(&mut st, false, false, false, false, false);
        assert_eq!(hold.ret, 0);
        assert_eq!(st.saved, 0);
    }

    #[test]
    fn r628jf_416fe0_speed_flag() {
        assert_eq!(obs("416FE0.7C4CF0").vals, [0; 7]);
        let t = f32::from_bits(R628JF_416FE0_THRESHOLD_BITS);
        let mk = || R628Jf416State {
            word1448: 0,
            f2036: 0.0,
            f2052: 0.0,
            s2042: 0,
            out2100: 0,
        };
        // large positive with the flag set and 7C4CF0==0: cond=0, not >0? f2052=3>0 and 0!=0 false -> 1
        let mut st = R628Jf416State { f2036: 3.0, ..mk() };
        assert_eq!(r628jf_416fe0_model(&mut st, true, 0), 1);
        assert_eq!(st.word1448, 0x200);
        assert_eq!(st.f2052, 3.0);
        assert_eq!(st.out2100, 1);
        // flag clear, positive, 7C4CF0=0: cond=1 != 0 and f2052>0 -> 0
        let mut st = R628Jf416State { f2036: 3.0, ..mk() };
        assert_eq!(r628jf_416fe0_model(&mut st, false, 0), 0);
        assert_eq!(st.f2052, 3.0);
        assert_eq!(st.word1448, 0);
        // flag clear, negative [2052]: early-out comparison blocks -> 1
        let mut st = R628Jf416State {
            f2036: -3.0,
            ..mk()
        };
        assert_eq!(r628jf_416fe0_model(&mut st, false, 0), 1);
        assert_eq!(st.f2052, -3.0);
        // flag set, negative: cond=0 == 7C4CF0 -> 1
        let mut st = R628Jf416State {
            f2036: -3.0,
            ..mk()
        };
        assert_eq!(r628jf_416fe0_model(&mut st, true, 0), 1);
        // 7C4CF0=1 with flag clear: cond=1 == 7C4CF0 -> 1
        let mut st = R628Jf416State { f2036: 3.0, ..mk() };
        assert_eq!(r628jf_416fe0_model(&mut st, false, 1), 1);
        // threshold boundary uses >= : f2036 == t is the large branch
        let mut st = R628Jf416State { f2036: -t, ..mk() };
        assert_eq!(r628jf_416fe0_model(&mut st, true, 0), 1);
        assert_eq!(st.f2052, -t);
        // small |x|: f2052 := 0x400F0CB3; with flag set, 7C4CF0=0 != 0x200 -> sign flipped;
        // s2042>>16 > 0 and flag set -> 1
        let mut st = R628Jf416State {
            f2036: 1.0,
            s2042: 0x0001_0000,
            ..mk()
        };
        assert_eq!(r628jf_416fe0_model(&mut st, true, 0), 1);
        assert_eq!(
            st.f2052.to_bits(),
            R628JF_416FE0_THRESHOLD_BITS | 0x8000_0000
        );
        assert_eq!(st.f2052, -t);
        assert_eq!(st.out2100, 1);
        // small, flag set, 7C4CF0=0x200: equal -> no flip
        let mut st = R628Jf416State {
            f2036: 1.0,
            s2042: 0x0001_0000,
            ..mk()
        };
        assert_eq!(r628jf_416fe0_model(&mut st, true, 0x200), 1);
        assert_eq!(st.f2052.to_bits(), R628JF_416FE0_THRESHOLD_BITS);
        // small, flag clear: s2042 test blocks -> 0
        let mut st = R628Jf416State {
            f2036: 1.0,
            s2042: 0x0001_0000,
            ..mk()
        };
        assert_eq!(r628jf_416fe0_model(&mut st, false, 0), 0);
        assert_eq!(st.f2052.to_bits(), R628JF_416FE0_THRESHOLD_BITS); // 0 == 0 -> no flip
                                                                      // small, flag set but s2042>>16 <= 0 -> 0
        let mut st = R628Jf416State {
            f2036: 1.0,
            s2042: 0x0000_FFFF,
            ..mk()
        };
        assert_eq!(r628jf_416fe0_model(&mut st, true, 0), 0);
        assert_eq!(st.out2100, 0);
        // first block clears the bit again when byte[1918]&2 is clear
        let mut st = R628Jf416State {
            word1448: 0x200,
            f2036: 3.0,
            ..mk()
        };
        assert_eq!(r628jf_416fe0_model(&mut st, false, 0), 0);
        assert_eq!(st.word1448, 0);
    }
}
