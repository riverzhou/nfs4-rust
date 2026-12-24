//! Round 630 Batch JR -- dump-numeric alignment of 12 functions (370..381 B, callers=2).
//!
//! All twelve code ranges are byte-identical in 7/7 sparse, ranges-mapped dumps
//! (total 4487 B); pins come from `tools/research/dump_align_kit.py`
//! (`kit.load()`, `kit.code_pin(ea, size)`).  The const tables below hold the
//! pinned metadata, the dumped immediates/globals and the observed strings; the
//! pure, table-driven models are tested against those values and the pinned
//! instruction immediates so no retail binary is needed at test time.

#![allow(dead_code)]

pub const R630JR_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R630JrFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R630JR_FUNCS: [R630JrFn; 12] = [
    R630JrFn {
        name: "sub_453A10",
        ea: 0x0045_3A10,
        size: 370,
        sha256: "f8588ea51d78aefcce1e14b3423aaf2e6b14f4c7225a3a7695b1b713e7d97e41",
        fnv64: 0x1015_4C09_2D19_DFCD,
        semantic: "exception code -> description string: 19-entry decision tree over 0x80000002..0xc00000fd; unknown -> sprintf(67F020, \"Unknown exception code %08X\", code) and return buffer",
        test: "r630jr_453a10_exception_table",
    },
    R630JrFn {
        name: "sub_4FBDC0",
        ea: 0x004F_BDC0,
        size: 370,
        sha256: "7007d9e79c15b32a26b8961909d3d2a7570d9161efb52b5fdd3cb561544edb98",
        fnv64: 0xFDDD_F6E5_72A5_5F5C,
        semantic: "lock if 826514; clear 8 words 8264FC; memcpy 0x3C bytes -> 826544; 8264C2=1; if 82651C==2 loop i<8: sub_517670(a1,a2,a3) low/high vs 826548[hi]; on mismatch append record at 826140+112*n (flag at +0x28 = i<count, value at +0x38 = table[i] or 0); unlock; 826514=1",
        test: "r630jr_4fbdc0_snapshot_filter",
    },
    R630JrFn {
        name: "sub_523CA0",
        ea: 0x0052_3CA0,
        size: 370,
        sha256: "00c0c74a9be61ebe900ebecb49db3510d0864452b750e329403230ae1ade2cb4",
        fnv64: 0x3F0C_0208_963D_6FBA,
        semantic: "v8=byte[a1+1]; if 87EBE0[10*v8]<=u32[a1+2]: if word_82650C && 82651C!=2 broadcast 4FB400(826524[i],a1,a2,a3) for 1<=i<count, i!=v8; if CS 87E3B4: lock, copy 33 bytes from a1+6 to 87EBBC+40*v8, stamp 87EBE0[10*v8]=u32[a1+2], if v8==0 copy record+stamp for j<7C4D54 at 661A70+j, unlock",
        test: "r630jr_523ca0_log_timestamp",
    },
    R630JrFn {
        name: "sub_57E3E4",
        ea: 0x0057_E3E4,
        size: 370,
        sha256: "bfaa13792cc6539d8e576445e1eda12a1d2cb19dcee8fd3b22429fb40a40b2ae",
        fnv64: 0x1366_6E56_7F43_6D4C,
        semantic: "QFS stream decoder: skip 2-byte header (+3 if bit0), return 3-byte big-endian value at p; if a3 decode 32-bit commands: bit7=0 near (lit 0..3 from +2, len 3..10, dist 1..2048); 10 medium (lit 0..3 from +3, len 4..67, dist 14-bit); 110 far (lit 0..3 from +4, len 5..1028, dist 17-bit); 111 dword literals (1..32) or byte>=0xFC terminal copy cmd&3",
        test: "r630jr_57e3e4_qfs_decoder",
    },
    R630JrFn {
        name: "sub_45D740",
        ea: 0x0045_D740,
        size: 371,
        sha256: "f4a3659e68652edbf78b9f0a090d2473ae59b2380f71d4db7cc71e36979b9bbb",
        fnv64: 0x0D58_EA27_4A71_1BCD,
        semantic: "for i<64F194, e=64F1A8+96*i; if e[5C] && e[30]: pos=e[0..8]+e[18..20]*e[3C]; limit=547600(e+38)+a1[9C]; if 4E9830(a1+8,&pos)<limit: 4F4A20(a1[20],e[38],e[3C],e[40],0,0,3F5EB852), copy e[C..30] 9 dwords + e[44..4C], byte=1, 45D610(a1,&buf), a1[1A8]=0.0; return i",
        test: "r630jr_45d740_proximity_scan",
    },
    R630JrFn {
        name: "sub_4C8ED0",
        ea: 0x004C_8ED0,
        size: 371,
        sha256: "88bb715eed5f8902541ca8002c4e7c19c2f29f78c96a9344e63297357a7c7448",
        fnv64: 0xD8B4_FEB7_C663_9F5E,
        semantic: "for i<8: memset(7C851C+12*i,0,12) [547C8C]; if 7C84A8: name = 'H'+(7C4CF8?'N':'D')+(7C4CFC?'W':'C')+decimal i; if 54CFA0(a1,name)!=0 load 5334F0(a1,name,0x40,record,0) else 7C84A8=0; return 7",
        test: "r630jr_4c8ed0_resource_names",
    },
    R630JrFn {
        name: "sub_44DA70",
        ea: 0x0044_DA70,
        size: 372,
        sha256: "c7b4075ce103e04587bf082125482f5407f76e97b3bd1a6cc7426919e80ecbea",
        fnv64: 0x5838_9515_6003_18BB,
        semantic: "for i<4: 539950(dword[a1],i), zero byte a1+2508+i and +2560+i; flags a1+2564/2565/2566 -> 448540(a1, (3,6,8,1), (5,6,10,1), (5,5,10,1), 0.0, 0) and clear; zero dwords a1+2412..2436 (7), +2336,+2344,+2332,+2340; return a1",
        test: "r630jr_44da70_reset_state",
    },
    R630JrFn {
        name: "sub_4610E0",
        ea: 0x0046_10E0,
        size: 372,
        sha256: "16cd5b5ccf9001e964e2b58b7649edd9e8a981733a9301e9b45e14aeecfdc93b",
        fnv64: 0xC38C_3A47_F923_6D11,
        semantic: "zero 681DD4[0], 681DD8=0, memset(6818CC,0x508); for j<7C4D60 rec=6818CC+1288*j, 681DD4[j]=rec, rec[488]=j, ++681DD8, 681DDC=460EE0(); if 0 log 4010E0(\"AMF=%d %s(%d) \",50,copter.c,299); 461060(rec); if rec[1100]: 4F4A20(44FA0000,[ptr+4C..54],0,0,3F5EB852); rec[7]=1,rec[6]=0; 545B30(681DDC); 681DDC=0; return 460D20()",
        test: "r630jr_4610e0_copter_init",
    },
    R630JrFn {
        name: "sub_4041E0",
        ea: 0x0040_41E0,
        size: 379,
        sha256: "a61ad299723bbf6ba04559331e63aff6ec52d331376abf552af722faa0e347f9",
        fnv64: 0x3AD0_3854_1F57_1322,
        semantic: "v=u32[a1+F8]; x=u32[64F1A4+84*v+68], y=u32[64F1A4+84*v+72]; p0/1/2=[a1+5C4,+5C8,+5CC]; return (6-x>p0)||(y+7<p0)||(byte[*[a1+774]]==5 && ((6-x>p1)||(y+7<p1)||(6-x>p2)||(y+7<p2)||(6-x==p0)||(y+7==p0)))",
        test: "r630jr_4041e0_cull_predicate",
    },
    R630JrFn {
        name: "sub_489DC0",
        ea: 0x0048_9DC0,
        size: 380,
        sha256: "a4c89f5f4f4627c20b4f27db865d875457229d723d69cd329794bea690a73a47",
        fnv64: 0xEDF2_D7AF_08A5_B7A1,
        semantic: "walk list a2: x=a3,y=a4,idx=0; if (byte[a1+B]&10)==0 && u32[a1+8C]==idx: if node[6] y+=5; 5374F0(x,y,y+5,x+5,FFFF0000,FFFF0000); if string: measured=(i16)49F240(str,a7); if node[4]/2+x-measured/2 <= y+5 x=y+6; 49F990(str,x+node[4]/2,a7,a3,2,a5|FF000000); y+=node[4]+1; next; return last idx or a2",
        test: "r630jr_489dc0_list_layout",
    },
    R630JrFn {
        name: "sub_47A840",
        ea: 0x0047_A840,
        size: 381,
        sha256: "4abc5a996610181ae24eba1066f80d30408bbdf6e0b99b2cf3ab855a2890fcda",
        fnv64: 0x80D3_9262_DBDA_3453,
        semantic: "v12=i32[a1+A]>>16, v13=i32[a1+C]>>16, h=B4; 4x537820 with push words C0120B37/C00F0532/C015113C, FF0A1A5A x2/FF0851C5 x2, swapped, FF0851C5 x4 around w=(i32)word[5B9256+2*(i32[a1+5A]>>16)]>>16; 3x536A10((i32[a1+AE]>>16),C6,v13-10), ((i32[a1+B0]>>16),C0,v13-16), ((i32[a1+B2]>>16),C6,v13+AC)",
        test: "r630jr_47a840_hud_quads",
    },
    R630JrFn {
        name: "sub_4B79A0",
        ea: 0x004B_79A0,
        size: 381,
        sha256: "a2298420a5fb38cfbfed989e57249104fa5fb9a6e73984291efeb715aa14d0e3",
        fnv64: 0xD9C3_612C_64C8_AF4F,
        semantic: "if u32[a1+188]==0 return 0; p=u32[a1+188]; byte-swap p[0],p[3],p[2] (p[1] unchanged); 510890(p,a1+120,&v6,&v5); if !v5 return 0; if v6!=0 && (a1[190]=545990(5989C2,v6,10))!=0 && (554150(), a1[16C]=5542E0(v5,v6,a1[190]))!=0 return 1; else 0",
        test: "r630jr_4b79a0_swap_init",
    },
];

pub const R630JR_TOTAL_BYTES: u32 = 4487;
pub const R630JR_PIN_DUMPS_AGREE: u8 = 7;

// ---------------------------------------------------------------------------
// Dump observations (kit.load() / ranges-mapped reads only; order = R630JR_DUMPS)
// ---------------------------------------------------------------------------

pub struct R630JrObs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R630JR_U32_OBS: &[R630JrObs] = &[
    // sub_4FBDC0
    R630JrObs {
        label: "4FBDC0.826514",
        ea: 0x0082_6514,
        vals: [0; 7],
    },
    R630JrObs {
        label: "4FBDC0.82651C",
        ea: 0x0082_651C,
        vals: [0; 7],
    },
    R630JrObs {
        label: "4FBDC0.826566",
        ea: 0x0082_6566,
        vals: [0x0001_0000; 7],
    },
    R630JrObs {
        label: "4FBDC0.8264C2",
        ea: 0x0082_64C2,
        vals: [0; 7],
    },
    R630JrObs {
        label: "4FBDC0.826580",
        ea: 0x0082_6580,
        vals: [0; 7],
    },
    // sub_523CA0
    R630JrObs {
        label: "523CA0.82650C",
        ea: 0x0082_650C,
        vals: [1; 7],
    },
    R630JrObs {
        label: "523CA0.7C4D54",
        ea: 0x007C_4D54,
        vals: [7; 7],
    },
    R630JrObs {
        label: "523CA0.661A70",
        ea: 0x0066_1A70,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R630JrObs {
        label: "523CA0.CS_NONNULL",
        ea: 0x0087_E3B4,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    // sub_45D740
    R630JrObs {
        label: "45D740.64F194",
        ea: 0x0064_F194,
        vals: [8, 8, 8, 8, 8, 0, 8],
    },
    R630JrObs {
        label: "45D740.BASE84_NONNULL",
        ea: 0x0064_F1A4,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R630JrObs {
        label: "45D740.BASE96_NONNULL",
        ea: 0x0064_F1A8,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    // sub_4C8ED0
    R630JrObs {
        label: "4C8ED0.7C84A8",
        ea: 0x007C_84A8,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R630JrObs {
        label: "4C8ED0.7C4CF8",
        ea: 0x007C_4CF8,
        vals: [0; 7],
    },
    R630JrObs {
        label: "4C8ED0.7C4CFC",
        ea: 0x007C_4CFC,
        vals: [0; 7],
    },
    R630JrObs {
        label: "4C8ED0.REC0_A",
        ea: 0x007C_851C,
        vals: [
            0x0040_0040,
            0x0040_0040,
            0x0040_0040,
            0x0040_0040,
            0x0040_0040,
            0,
            0x0040_0040,
        ],
    },
    R630JrObs {
        label: "4C8ED0.REC0_B",
        ea: 0x007C_8520,
        vals: [0x10C6, 0x10C6, 0x10C6, 0x10C6, 0x10C6, 0, 0x10C6],
    },
    R630JrObs {
        label: "4C8ED0.REC0_C",
        ea: 0x007C_8524,
        vals: [
            0x0000_FF04,
            0x0000_FF04,
            0x0000_FF04,
            0x0000_FF04,
            0x0000_FF04,
            0,
            0x0000_FF04,
        ],
    },
    // sub_4610E0
    R630JrObs {
        label: "4610E0.7C4D60",
        ea: 0x007C_4D60,
        vals: [0; 7],
    },
    R630JrObs {
        label: "4610E0.681DD4",
        ea: 0x0068_1DD4,
        vals: [0; 7],
    },
    R630JrObs {
        label: "4610E0.681DD8",
        ea: 0x0068_1DD8,
        vals: [0; 7],
    },
    R630JrObs {
        label: "4610E0.681DDC",
        ea: 0x0068_1DDC,
        vals: [0; 7],
    },
    // sub_4041E0 (X0/Y0 are the first entry's +68/+72 fields via 64F1A4)
    R630JrObs {
        label: "4041E0.64F194",
        ea: 0x0064_F194,
        vals: [8, 8, 8, 8, 8, 0, 8],
    },
    // X0/Y0 are read via [64F1A4]+84*0+68/+72 (indirect), not at a fixed VA.
    R630JrObs {
        label: "4041E0.X0",
        ea: 0,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R630JrObs {
        label: "4041E0.Y0",
        ea: 0,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    // sub_4B79A0
    R630JrObs {
        label: "4B79A0.NAME_DW",
        ea: 0x0059_89C2,
        vals: [0x676F_6C00; 7],
    },
];

// 0x5B9256 is a table of uint16 values; 0x47A840 loads a dword at index*2 and
// arithmetic-shifts it right by 16, i.e. it reads the *next* word (signed).
// Observed first 16 words in each dump.
pub const R630JR_47A840_TABLE: [[u16; 16]; 7] = [
    [0, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 90, 90, 90, 90],
    [0, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 90, 90, 90, 90],
    [0, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 90, 90, 90, 90],
    [0, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 90, 90, 90, 90],
    [0, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 90, 90, 90, 90],
    [
        0, 19, 27, 37, 47, 58, 68, 78, 88, 98, 108, 118, 335, 375, 415, 455,
    ],
    [0, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 90, 90, 90, 90],
];

pub const R630JR_45D740_FIELD30: [[u32; 8]; 7] = [[0; 8]; 7];
pub const R630JR_45D740_FIELD5C: [[u32; 8]; 7] = [[0; 8]; 7];

pub const R630JR_4041E0_XY: [[(i32, i32); 8]; 7] = [
    [(1, 1); 8],
    [(1, 1); 8],
    [(1, 1); 8],
    [(1, 1); 8],
    [(1, 1); 8],
    [(0, 0); 8],
    [(1, 1); 8],
];

pub const R630JR_4C8ED0_IDS: [[u32; 8]; 7] = [
    [
        0x10C6, 0x10C7, 0x10C8, 0x10C9, 0x10CA, 0x10CB, 0x10CC, 0x10CD,
    ],
    [
        0x10C6, 0x10C7, 0x10C8, 0x10C9, 0x10CA, 0x10CB, 0x10CC, 0x10CD,
    ],
    [
        0x10C6, 0x10C7, 0x10C8, 0x10C9, 0x10CA, 0x10CB, 0x10CC, 0x10CD,
    ],
    [
        0x10C6, 0x10C7, 0x10C8, 0x10C9, 0x10CA, 0x10CB, 0x10CC, 0x10CD,
    ],
    [
        0x10C6, 0x10C7, 0x10C8, 0x10C9, 0x10CA, 0x10CB, 0x10CC, 0x10CD,
    ],
    [0; 8],
    [
        0x10C6, 0x10C7, 0x10C8, 0x10C9, 0x10CA, 0x10CB, 0x10CC, 0x10CD,
    ],
];

// ---------------------------------------------------------------------------
// sub_453A10: exception-code -> description string
// ---------------------------------------------------------------------------

pub const R630JR_453A10_UNKNOWN_EA: u32 = 0x0059_37C8;
pub const R630JR_453A10_UNKNOWN_FMT: &str = "Unknown exception code %08X";
pub const R630JR_453A10_UNKNOWN_BUF: u32 = 0x0067_F020;
pub const R630JR_453A10_TABLE: [(u32, u32, &str); 19] = [
    (0x8000_0002, 0x0059_35D8, "EXCEPTION_DATATYPE_MISALIGNMENT"),
    (0x8000_0003, 0x0059_35C0, "EXCEPTION_BREAKPOINT"),
    (0x8000_0004, 0x0059_3794, "EXCEPTION_SINGLE_STEP"),
    (0xC000_0006, 0x0059_36E4, "EXCEPTION_IN_PAGE_ERROR"),
    (0xC000_001D, 0x0059_36C4, "EXCEPTION_ILLEGAL_INSTRUCTION"),
    (
        0xC000_0025,
        0x0059_3754,
        "EXCEPTION_NONCONTINUABLE_EXCEPTION",
    ),
    (0xC000_0026, 0x0059_3734, "EXCEPTION_INVALID_DISPOSITION"),
    (0xC000_008C, 0x0059_35A0, "EXCEPTION_ARRAY_BOUNDS_EXCEEDED"),
    (0xC000_008D, 0x0059_35F8, "EXCEPTION_FLT_DENORMAL_OPERAND"),
    (0xC000_008E, 0x0059_3618, "EXCEPTION_FLT_DIVIDE_BY_ZERO"),
    (0xC000_008F, 0x0059_3638, "EXCEPTION_FLT_INEXACT_RESULT"),
    (0xC000_0090, 0x0059_3658, "EXCEPTION_FLT_INVALID_OPERATION"),
    (0xC000_0091, 0x0059_3678, "EXCEPTION_FLT_OVERFLOW"),
    (0xC000_0092, 0x0059_3690, "EXCEPTION_FLT_STACK_CHECK"),
    (0xC000_0093, 0x0059_36AC, "EXCEPTION_FLT_UNDERFLOW"),
    (0xC000_0094, 0x0059_36FC, "EXCEPTION_INT_DIVIDE_BY_ZERO"),
    (0xC000_0095, 0x0059_371C, "EXCEPTION_INT_OVERFLOW"),
    (0xC000_0096, 0x0059_3778, "EXCEPTION_PRIV_INSTRUCTION"),
    (0xC000_00FD, 0x0059_37AC, "EXCEPTION_STACK_OVERFLOW"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jr453Result {
    pub ptr: u32,
    pub known: bool,
}

pub fn r630jr_453a10_model(code: u32, unknown_buf: &mut String) -> R630Jr453Result {
    let mut i = 0;
    while i < R630JR_453A10_TABLE.len() {
        let (c, p, _) = R630JR_453A10_TABLE[i];
        if c == code {
            return R630Jr453Result {
                ptr: p,
                known: true,
            };
        }
        i += 1;
    }
    *unknown_buf = format!("Unknown exception code {code:08X}");
    R630Jr453Result {
        ptr: R630JR_453A10_UNKNOWN_BUF,
        known: false,
    }
}

// ---------------------------------------------------------------------------
// sub_4FBDC0: snapshot header + filtered device records
// ---------------------------------------------------------------------------

pub const R630JR_4FBDC0_RECORD_BASE: u32 = 0x0082_6140;
pub const R630JR_4FBDC0_FLAG_BASE: u32 = 0x0082_6168;
pub const R630JR_4FBDC0_STRIDE: u32 = 112;
pub const R630JR_4FBDC0_FLAG_OFF: u32 = 0x28;
pub const R630JR_4FBDC0_VALUE_OFF: u32 = 0x38;
pub const R630JR_4FBDC0_HEADER_EA: u32 = 0x0082_6544;
pub const R630JR_4FBDC0_HEADER_LEN: usize = 0x3C;
pub const R630JR_4FBDC0_WORD4C2_EA: u32 = 0x0082_64C2;
pub const R630JR_4FBDC0_COUNT_EA: u32 = 0x0082_6566;
pub const R630JR_4FBDC0_TABLE_EA: u32 = 0x0082_6548;
pub const R630JR_4FBDC0_HELPER_EA: u32 = 0x0051_7670;
pub const R630JR_4FBDC0_HELPER_LOCK: u32 = 0x0058_F4F0;
pub const R630JR_4FBDC0_HELPER_UNLOCK: u32 = 0x0058_F5D0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jr4FbIn {
    pub lock_flag: u32,
    pub gate2: bool,
    pub count: u32,
    pub table: [u32; 8],
    pub snapshot: [u8; R630JR_4FBDC0_HEADER_LEN],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R630Jr4FbOut {
    pub lock_enter: bool,
    pub lock_leave: bool,
    pub cleared: [u16; 8],
    pub word_4c2: u16,
    pub copied: [u8; R630JR_4FBDC0_HEADER_LEN],
    pub records: Vec<(u32, u32)>,
    pub final_514: u32,
}

pub fn r630jr_4fbdc0_model(
    inp: &R630Jr4FbIn,
    mut device: impl FnMut(usize) -> (u32, u32),
) -> R630Jr4FbOut {
    let mut out = R630Jr4FbOut {
        lock_enter: inp.lock_flag != 0,
        lock_leave: inp.lock_flag != 0,
        cleared: [0; 8],
        word_4c2: 0,
        copied: inp.snapshot,
        records: Vec::new(),
        final_514: 1,
    };
    out.word_4c2 = 1;
    if inp.gate2 {
        for i in 0..8usize {
            let (lo, hi) = device(i);
            let expected = inp.table.get(hi as usize).copied().unwrap_or(0);
            if lo != expected {
                if inp.count <= i as u32 {
                    out.records.push((0, 0));
                } else {
                    out.records.push((1, inp.table[i]));
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// sub_523CA0: date-gated broadcast + log record copy
// ---------------------------------------------------------------------------

pub const R630JR_523CA0_STAMP_EA: u32 = 0x0087_EBE0;
pub const R630JR_523CA0_RECORD_EA: u32 = 0x0087_EBBC;
pub const R630JR_523CA0_RECORD_STRIDE: u32 = 40;
pub const R630JR_523CA0_RECORD_BYTES: u32 = 33;
pub const R630JR_523CA0_COPY_HELPER_EA: u32 = 0x0054_8660;
pub const R630JR_523CA0_BROADCAST_EA: u32 = 0x004F_B400;
pub const R630JR_523CA0_WORD_82650C: u32 = 0x0082_650C;
pub const R630JR_523CA0_TABLE_EA: u32 = 0x0082_6524;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R630Jr523In {
    pub id: u8,
    pub stamp: u32,
    pub stamps: [u32; 10],
    pub word_82650c: u16,
    pub gate_mode: u32,
    pub count: u32,
    pub table: [u32; 8],
    pub has_cs: bool,
    pub extra_count: u32,
    pub extra_base: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct R630Jr523Out {
    pub gate_passed: bool,
    pub broadcasts: Vec<(u32, u32)>,
    pub locked: bool,
    pub copied_to: Option<u8>,
    pub stamp_set: Option<u32>,
    pub extra_indices: Vec<u32>,
}

pub fn r630jr_523ca0_model(inp: &R630Jr523In) -> R630Jr523Out {
    let mut out = R630Jr523Out::default();
    let id = inp.id as usize & 7;
    if inp.stamps[id] > inp.stamp {
        return out;
    }
    out.gate_passed = true;
    if inp.word_82650c != 0 && inp.gate_mode != 2 {
        let mut i = 1u32;
        while i < inp.count && i < 8 {
            if i as u8 != inp.id {
                out.broadcasts.push((inp.table[i as usize], i));
            }
            i += 1;
        }
    }
    if inp.has_cs {
        out.locked = true;
        out.copied_to = Some(inp.id);
        out.stamp_set = Some(inp.stamp);
        if inp.id == 0 {
            for j in 0..inp.extra_count.min(7) {
                out.extra_indices.push(inp.extra_base.wrapping_add(j));
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// sub_57E3E4: QFS / LZ command-stream decoder (pure)
// ---------------------------------------------------------------------------

pub const R630JR_57E3E4_TERMINAL: u32 = 0xFC;
pub const R630JR_57E3E4_DWORD_LITERAL_BASE: u32 = 0xE0;
pub const R630JR_57E3E4_NEAR_LEN_BASE: u32 = 3;
pub const R630JR_57E3E4_MEDIUM_LEN_BASE: u32 = 4;
pub const R630JR_57E3E4_FAR_LEN_BASE: u32 = 5;

pub fn r630jr_57e3e4_near_distance(cmd: u32) -> u32 {
    ((((cmd >> 5) & 7) << 8) | ((cmd >> 8) & 0xFF)).wrapping_add(1)
}

pub fn r630jr_57e3e4_medium_distance(cmd: u32) -> u32 {
    ((((cmd >> 8) & 0x3F) << 8) | ((cmd >> 16) & 0xFF)).wrapping_add(1)
}

pub fn r630jr_57e3e4_far_distance(cmd: u32) -> u32 {
    (((cmd & 0x10) << 12) | (((cmd >> 8) & 0xFF) << 8) | ((cmd >> 16) & 0xFF)).wrapping_add(1)
}

pub fn r630jr_57e3e4_far_length(cmd: u32) -> u32 {
    (((cmd >> 24) & 0xFF) | (((cmd >> 2) & 3) << 8)).wrapping_add(5)
}

fn r630jr_57e3e4_read_u32(input: &[u8], pos: usize) -> u32 {
    let mut b = [0u8; 4];
    for (i, v) in b.iter_mut().enumerate() {
        if let Some(x) = input.get(pos + i) {
            *v = *x;
        }
    }
    u32::from_le_bytes(b)
}

fn r630jr_57e3e4_literals(input: &[u8], pos: usize, n: usize, out: &mut Vec<u8>) -> bool {
    if pos + n > input.len() {
        return false;
    }
    out.extend_from_slice(&input[pos..pos + n]);
    true
}

fn r630jr_57e3e4_backref(out: &mut Vec<u8>, dist: u32, len: u32) -> bool {
    if dist == 0 || dist as usize > out.len() {
        return false;
    }
    for _ in 0..len {
        let b = out[out.len() - dist as usize];
        out.push(b);
    }
    true
}

pub fn r630jr_57e3e4_decode(input: &[u8], do_decode: bool) -> Option<(u32, Vec<u8>)> {
    if input.len() < 2 {
        return None;
    }
    let mut pos = if input[0] & 1 != 0 { 5 } else { 2 };
    if input.len() < pos + 3 {
        return None;
    }
    let ret =
        ((input[pos] as u32) << 16) | ((input[pos + 1] as u32) << 8) | (input[pos + 2] as u32);
    pos += 3;
    let mut out = Vec::new();
    if !do_decode {
        return Some((ret, out));
    }
    let mut guard = 0usize;
    loop {
        guard += 1;
        if guard > input.len().saturating_mul(4) + 64 {
            return None;
        }
        if pos >= input.len() {
            return Some((ret, out));
        }
        let cmd = r630jr_57e3e4_read_u32(input, pos);
        let b0 = cmd & 0xFF;
        if b0 & 0x80 == 0 {
            // near: n literals at +2, backref len 3..10, dist 1..2048
            let n = (b0 & 3) as usize;
            if !r630jr_57e3e4_literals(input, pos + 2, n, &mut out) {
                return None;
            }
            pos += 2 + n;
            let dist = r630jr_57e3e4_near_distance(cmd);
            let len = ((cmd >> 2) & 7) + 3;
            if !r630jr_57e3e4_backref(&mut out, dist, len) {
                return None;
            }
        } else if b0 & 0x40 == 0 {
            // medium: n literals at +3, backref len 4..67, dist 1..16384
            let n = ((cmd >> 14) & 3) as usize;
            if !r630jr_57e3e4_literals(input, pos + 3, n, &mut out) {
                return None;
            }
            pos += 3 + n;
            let dist = r630jr_57e3e4_medium_distance(cmd);
            let len = (cmd & 0x3F) + 4;
            if !r630jr_57e3e4_backref(&mut out, dist, len) {
                return None;
            }
        } else if b0 & 0x20 == 0 {
            // far: n literals at +4, backref len 5..1028, dist 1..131072
            let n = (b0 & 3) as usize;
            if !r630jr_57e3e4_literals(input, pos + 4, n, &mut out) {
                return None;
            }
            pos += 4 + n;
            let dist = r630jr_57e3e4_far_distance(cmd);
            let len = r630jr_57e3e4_far_length(cmd);
            if !r630jr_57e3e4_backref(&mut out, dist, len) {
                return None;
            }
        } else if b0 >= R630JR_57E3E4_TERMINAL {
            let n = (b0 & 3) as usize;
            if !r630jr_57e3e4_literals(input, pos + 1, n, &mut out) {
                return None;
            }
            return Some((ret, out));
        } else {
            // dword literals: (b0 & 0x1F) + 1 dwords at +1
            let ndw = (cmd & 0x1F) + 1;
            let bytes = (ndw * 4) as usize;
            if !r630jr_57e3e4_literals(input, pos + 1, bytes, &mut out) {
                return None;
            }
            pos += 1 + bytes;
        }
    }
}

// ---------------------------------------------------------------------------
// sub_45D740: proximity scan with scale/offset transform
// ---------------------------------------------------------------------------

pub const R630JR_45D740_STRIDE: u32 = 96;
pub const R630JR_45D740_COUNT_EA: u32 = 0x0064_F194;
pub const R630JR_45D740_TABLE_EA: u32 = 0x0064_F1A8;
pub const R630JR_45D740_CALL_COLOR: u32 = 0x3F5E_B852;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R630Jr45Entry {
    pub active_5c: bool,
    pub active_30: bool,
    pub pos: [f32; 3],
    pub offset: [f32; 3],
    pub p38: u32,
    pub p3c: f32,
    pub p40: u32,
    pub p44: [u32; 3],
    pub payload: [u32; 9],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jr45Call {
    pub entity: u32,
    pub d38: u32,
    pub d3c: u32,
    pub d40: u32,
    pub zero1: u32,
    pub zero2: u32,
    pub last: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct R630Jr45Out {
    pub result: u32,
    pub triggered: Vec<usize>,
    pub calls: Vec<R630Jr45Call>,
    pub notified: Vec<usize>,
    pub a1_1a8: f32,
    pub cleared_1a8: bool,
}

pub fn r630jr_45d740_model(
    entries: &[R630Jr45Entry],
    a1_9c: f32,
    a1_20: u32,
    a1_1a8: f32,
    mut extra: impl FnMut(usize) -> f32,
    mut dist: impl FnMut(usize, [f32; 3]) -> f32,
    mut notify: impl FnMut(usize),
) -> R630Jr45Out {
    let mut out = R630Jr45Out {
        result: entries.len() as u32,
        triggered: Vec::new(),
        calls: Vec::new(),
        notified: Vec::new(),
        a1_1a8,
        cleared_1a8: false,
    };
    for (i, e) in entries.iter().enumerate() {
        if !(e.active_5c && e.active_30) {
            continue;
        }
        let p = [
            e.pos[0] + e.offset[0] * e.p3c,
            e.pos[1] + e.offset[1] * e.p3c,
            e.pos[2] + e.offset[2] * e.p3c,
        ];
        let limit = extra(i) + a1_9c;
        if dist(i, p) < limit {
            out.triggered.push(i);
            out.calls.push(R630Jr45Call {
                entity: a1_20,
                d38: e.p38,
                d3c: e.p3c.to_bits(),
                d40: e.p40,
                zero1: 0,
                zero2: 0,
                last: R630JR_45D740_CALL_COLOR,
            });
            notify(i);
            out.notified.push(i);
            out.a1_1a8 = 0.0;
            out.cleared_1a8 = true;
        }
    }
    out
}

// ---------------------------------------------------------------------------
// sub_4C8ED0: 8 resource-name probes
// ---------------------------------------------------------------------------

pub const R630JR_4C8ED0_RECORD_BASE: u32 = 0x007C_851C;
pub const R630JR_4C8ED0_RECORD_STRIDE: u32 = 12;
pub const R630JR_4C8ED0_RECORD_COUNT: u32 = 8;
pub const R630JR_4C8ED0_NAME_EA: u32 = 0x0059_94C7;
pub const R630JR_4C8ED0_FMT_EA: u32 = 0x0059_94D1;
pub const R630JR_4C8ED0_STRS: [&str; 5] = ["H", "N", "D", "W", "C"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R630Jr4COut {
    pub names: Vec<String>,
    pub loads: Vec<(usize, String)>,
    pub cleared: u32,
    pub final_flag: bool,
    pub ret: u32,
}

pub fn r630jr_4c8ed0_model(
    flag: bool,
    cf8: bool,
    cfc: bool,
    mut lookup: impl FnMut(&str) -> bool,
    mut load: impl FnMut(usize, &str),
) -> R630Jr4COut {
    let mut out = R630Jr4COut {
        names: Vec::new(),
        loads: Vec::new(),
        cleared: 0,
        final_flag: flag,
        ret: 7,
    };
    for i in 0..R630JR_4C8ED0_RECORD_COUNT {
        out.cleared += 1;
        if !out.final_flag {
            continue;
        }
        let name = format!(
            "{}{}{}{}",
            R630JR_4C8ED0_STRS[0],
            if cf8 {
                R630JR_4C8ED0_STRS[1]
            } else {
                R630JR_4C8ED0_STRS[2]
            },
            if cfc {
                R630JR_4C8ED0_STRS[3]
            } else {
                R630JR_4C8ED0_STRS[4]
            },
            i
        );
        out.names.push(name.clone());
        if lookup(&name) {
            load(i as usize, &name);
            out.loads.push((i as usize, name));
        } else {
            out.final_flag = false;
        }
    }
    out
}

// ---------------------------------------------------------------------------
// sub_44DA70: clear 4 slots, reset 3 flags, zero 11 dwords
// ---------------------------------------------------------------------------

pub const R630JR_44DA70_BYTE_BASE_A: u32 = 2508;
pub const R630JR_44DA70_BYTE_BASE_B: u32 = 2560;
pub const R630JR_44DA70_FLAG_OFFS: [u32; 3] = [2564, 2565, 2566];
pub const R630JR_44DA70_ZERO_DWORDS: [u32; 11] = [
    2412, 2416, 2420, 2424, 2428, 2432, 2436, 2336, 2344, 2332, 2340,
];
pub const R630JR_44DA70_RESET_CALL_EA: u32 = 0x0044_8540;
pub const R630JR_44DA70_SLOT_CALL_EA: u32 = 0x0053_9950;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jr44Args {
    pub a: i32,
    pub b: i32,
    pub c: i32,
    pub d: i32,
    pub f_bits: u32,
    pub last: i32,
}

pub const R630JR_44DA70_CALLS: [R630Jr44Args; 3] = [
    R630Jr44Args {
        a: 3,
        b: 6,
        c: 8,
        d: 1,
        f_bits: 0,
        last: 0,
    },
    R630Jr44Args {
        a: 5,
        b: 6,
        c: 10,
        d: 1,
        f_bits: 0,
        last: 0,
    },
    R630Jr44Args {
        a: 5,
        b: 5,
        c: 10,
        d: 1,
        f_bits: 0,
        last: 0,
    },
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R630Jr44Out {
    pub slot_calls: Vec<(u32, i32)>,
    pub clear_bytes: Vec<u32>,
    pub reset_calls: Vec<(usize, R630Jr44Args)>,
    pub cleared_dwords: Vec<u32>,
    pub flags_left: [bool; 3],
    pub ret: u32,
}

pub fn r630jr_44da70_model(a1: u32, fptr: u32, flags: [bool; 3]) -> R630Jr44Out {
    let mut out = R630Jr44Out {
        slot_calls: Vec::new(),
        clear_bytes: Vec::new(),
        reset_calls: Vec::new(),
        cleared_dwords: Vec::new(),
        flags_left: flags,
        ret: a1,
    };
    for i in 0..4u32 {
        out.slot_calls.push((fptr, i as i32));
        out.clear_bytes.push(R630JR_44DA70_BYTE_BASE_A + i);
        out.clear_bytes.push(R630JR_44DA70_BYTE_BASE_B + i);
    }
    for k in 0..3usize {
        if flags[k] {
            out.reset_calls.push((k, R630JR_44DA70_CALLS[k]));
            out.flags_left[k] = false;
        }
    }
    out.cleared_dwords
        .extend_from_slice(&R630JR_44DA70_ZERO_DWORDS);
    out
}

// ---------------------------------------------------------------------------
// sub_4610E0: 8-slot (0x508-byte) copter record init loop
// ---------------------------------------------------------------------------

pub const R630JR_4610E0_RECORD_BASE: u32 = 0x0068_18CC;
pub const R630JR_4610E0_RECORD_STRIDE: u32 = 1288;
pub const R630JR_4610E0_CLEAR_BYTES: u32 = 0x508;
pub const R630JR_4610E0_INDEX_FIELD: u32 = 488;
pub const R630JR_4610E0_PTR_FIELD: u32 = 1100;
pub const R630JR_4610E0_COUNT_EA: u32 = 0x007C_4D60;
pub const R630JR_4610E0_ARRAY_EA: u32 = 0x0068_1DD4;
pub const R630JR_4610E0_COUNTER_EA: u32 = 0x0068_1DD8;
pub const R630JR_4610E0_TMP_EA: u32 = 0x0068_1DDC;
pub const R630JR_4610E0_FMT: &str = "AMF=%d %s(%d) ";
pub const R630JR_4610E0_FILE: &str = "\\nfs4\\game\\copter.c";
pub const R630JR_4610E0_LINE: i32 = 299;
pub const R630JR_4610E0_LOG_CAP: i32 = 50;
pub const R630JR_4610E0_COLOR_ARG: u32 = 0x44FA_0000;
pub const R630JR_4610E0_CALL_LAST: u32 = 0x3F5E_B852;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jr461RecIn {
    pub ptr1100: Option<[u32; 3]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jr461Call {
    pub eax: u32,
    pub edx: u32,
    pub v3: u32,
    pub v4: u32,
    pub v5: u32,
    pub z1: u32,
    pub z2: u32,
    pub last: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R630Jr461Out {
    pub cleared_dd4: bool,
    pub cleared_bytes: u32,
    pub counter: u32,
    pub records: Vec<u32>,
    pub idx_fields: Vec<u32>,
    pub logs: Vec<String>,
    pub calls4f: Vec<R630Jr461Call>,
    pub flag7: Vec<u8>,
    pub flag6: Vec<u8>,
    pub b30_args: Vec<u32>,
    pub tmp_final: u32,
    pub ret: u32,
}

pub fn r630jr_4610e0_model(
    count: u32,
    recs: &[R630Jr461RecIn],
    mut f460ee0: impl FnMut(u32) -> u32,
    mut f460d20: impl FnMut() -> u32,
) -> R630Jr461Out {
    let mut out = R630Jr461Out {
        cleared_dd4: true,
        cleared_bytes: R630JR_4610E0_CLEAR_BYTES,
        counter: 0,
        records: Vec::new(),
        idx_fields: Vec::new(),
        logs: Vec::new(),
        calls4f: Vec::new(),
        flag7: Vec::new(),
        flag6: Vec::new(),
        b30_args: Vec::new(),
        tmp_final: 0,
        ret: 0,
    };
    for j in 0..count {
        let rec = R630JR_4610E0_RECORD_BASE.wrapping_add(R630JR_4610E0_RECORD_STRIDE * j);
        out.records.push(rec);
        out.idx_fields.push(j);
        out.counter = j + 1;
        let tmp = f460ee0(j);
        if tmp == 0 {
            let base = R630JR_4610E0_FILE.rsplit('\\').next().unwrap_or("");
            out.logs.push(format!(
                "AMF={} {}({}) ",
                R630JR_4610E0_LOG_CAP, base, R630JR_4610E0_LINE
            ));
        }
        let r = recs
            .get(j as usize)
            .copied()
            .unwrap_or(R630Jr461RecIn { ptr1100: None });
        if let Some(v) = r.ptr1100 {
            out.calls4f.push(R630Jr461Call {
                eax: R630JR_4610E0_COLOR_ARG,
                edx: j,
                v3: v[0],
                v4: v[1],
                v5: v[2],
                z1: 0,
                z2: 0,
                last: R630JR_4610E0_CALL_LAST,
            });
        }
        out.flag7.push(1);
        out.flag6.push(0);
        out.b30_args.push(tmp);
        out.tmp_final = 0;
    }
    out.ret = f460d20();
    out
}

// ---------------------------------------------------------------------------
// sub_4041E0: culling predicate against one 84-byte table entry
// ---------------------------------------------------------------------------

pub const R630JR_4041E0_TABLE_EA: u32 = 0x0064_F1A4;
pub const R630JR_4041E0_STRIDE: u32 = 84;
pub const R630JR_4041E0_FIELD_X: u32 = 68;
pub const R630JR_4041E0_FIELD_Y: u32 = 72;
pub const R630JR_4041E0_BOUNDS: [u32; 3] = [0x5C4, 0x5C8, 0x5CC];
pub const R630JR_4041E0_MODE_PTR: u32 = 0x774;
pub const R630JR_4041E0_MODE_VALUE: u8 = 5;

pub fn r630jr_4041e0_cull(x: i32, y: i32, bounds: [i32; 3], mode5: bool) -> bool {
    let lo = 6i32.wrapping_sub(x);
    let hi = y.wrapping_add(7);
    let p0 = bounds[0];
    if lo > p0 || hi < p0 {
        return true;
    }
    if !mode5 {
        return false;
    }
    lo > bounds[1] || hi < bounds[1] || lo > bounds[2] || hi < bounds[2] || lo == p0 || hi == p0
}

// ---------------------------------------------------------------------------
// sub_489DC0: linked-list item layout (underline gate, centering, 2 draw calls)
// ---------------------------------------------------------------------------

pub const R630JR_489DC0_FLAG_OFF: u32 = 0x0B;
pub const R630JR_489DC0_FLAG_MASK: u8 = 0x10;
pub const R630JR_489DC0_INDEX_FIELD: u32 = 0x8C;
pub const R630JR_489DC0_WIDTH_FIELD: u32 = 0x10;
pub const R630JR_489DC0_FLAG6_FIELD: u32 = 0x18;
pub const R630JR_489DC0_GAP: i32 = 5;
pub const R630JR_489DC0_GAP_ALT: i32 = 6;
pub const R630JR_489DC0_RECT_COLOR: u32 = 0xFFFF_0000;
pub const R630JR_489DC0_DRAW_KIND: u32 = 2;
pub const R630JR_489DC0_ALPHA: u32 = 255 << 24;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R630Jr489Node {
    pub text: Option<String>,
    pub width: i32,
    pub flag6: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum R630Jr489Event {
    Underline {
        eax: i32,
        edx: i32,
        ecx: i32,
        ebx: i32,
        c1: u32,
        c2: u32,
    },
    Text {
        text: String,
        edx: i32,
        ecx: i32,
        ebx: i32,
        kind: u32,
        color: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R630Jr489Out {
    pub events: Vec<R630Jr489Event>,
    pub ret: u32,
    pub final_y: i32,
}

pub fn r630jr_489dc0_model(
    nodes: &[R630Jr489Node],
    flags11: u8,
    index_8c: i32,
    a2: u32,
    a3: i32,
    a4: i32,
    a5: u32,
    a7: i32,
    mut measure: impl FnMut(&str, i32) -> i16,
) -> R630Jr489Out {
    let mut events = Vec::new();
    let mut y = a4;
    let mut ret = a2;
    let mut idx = 0i32;
    for node in nodes {
        let mut x = y;
        if flags11 & R630JR_489DC0_FLAG_MASK == 0 && index_8c == idx {
            if node.flag6 {
                y += R630JR_489DC0_GAP;
            }
            events.push(R630Jr489Event::Underline {
                eax: x,
                edx: y,
                ecx: y + R630JR_489DC0_GAP,
                ebx: x + R630JR_489DC0_GAP,
                c1: R630JR_489DC0_RECT_COLOR,
                c2: R630JR_489DC0_RECT_COLOR,
            });
        }
        if let Some(text) = &node.text {
            let measured = measure(text, a7) as i32;
            if node.width / 2 + x - measured / 2 <= y + R630JR_489DC0_GAP {
                x = y + R630JR_489DC0_GAP_ALT;
            }
            events.push(R630Jr489Event::Text {
                text: text.clone(),
                edx: x + node.width / 2,
                ecx: a7,
                ebx: a3,
                kind: R630JR_489DC0_DRAW_KIND,
                color: a5 | R630JR_489DC0_ALPHA,
            });
        }
        y = y.wrapping_add(node.width).wrapping_add(1);
        ret = idx as u32;
        idx += 1;
    }
    R630Jr489Out {
        events,
        ret,
        final_y: y,
    }
}

// ---------------------------------------------------------------------------
// sub_47A840: 4 quads + 3 text calls computed from six packed 16.16 fields
// ---------------------------------------------------------------------------

pub const R630JR_47A840_FIELDS: [u32; 6] = [0x0A, 0x0C, 0x5A, 0xAE, 0xB0, 0xB2];
pub const R630JR_47A840_H: i32 = 0xB4;
pub const R630JR_47A840_TABLE_EA: u32 = 0x005B_9256;
pub const R630JR_47A840_STACK0: [u32; 4] = [0xC012_0B37, 0xC00F_0532, 0xC015_113C, 0xC012_0B37];
pub const R630JR_47A840_STACK1: [u32; 4] = [0xFF0A_1A5A, 0xFF0A_1A5A, 0xFF08_51C5, 0xFF08_51C5];
pub const R630JR_47A840_STACK2: [u32; 4] = [0xFF08_51C5, 0xFF08_51C5, 0xFF0A_1A5A, 0xFF0A_1A5A];
pub const R630JR_47A840_STACK3: [u32; 4] = [0xFF08_51C5; 4];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jr47Quad {
    pub eax: u32,
    pub edx: u32,
    pub ecx: u32,
    pub ebx: u32,
    pub stack: [u32; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jr47Line {
    pub eax: u32,
    pub edx: u32,
    pub ebx: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R630Jr47Out {
    pub quads: [R630Jr47Quad; 4],
    pub lines: [R630Jr47Line; 3],
}

pub fn r630jr_47a840_model(fields: [u32; 6], table: &[u16; 16]) -> R630Jr47Out {
    let v12 = ((fields[0] as i32) >> 16) as u32;
    let v13 = ((fields[1] as i32) >> 16) as u32;
    let h = R630JR_47A840_H as u32;
    let idx = ((fields[2] as i32) >> 16) as usize;
    let w = match idx.checked_add(1).and_then(|k| table.get(k)) {
        Some(&v) => (v as i16) as i32 as u32,
        None => 0,
    };
    let quads = [
        R630Jr47Quad {
            eax: v12,
            edx: v13,
            ecx: 0xBB,
            ebx: 0xA3,
            stack: R630JR_47A840_STACK0,
        },
        R630Jr47Quad {
            eax: 0xC6,
            edx: v13.wrapping_sub(8),
            ecx: h / 2,
            ebx: 0x10,
            stack: R630JR_47A840_STACK1,
        },
        R630Jr47Quad {
            eax: 0xC6,
            edx: v13.wrapping_sub(8).wrapping_add(h / 2),
            ecx: h / 2,
            ebx: 0x10,
            stack: R630JR_47A840_STACK2,
        },
        R630Jr47Quad {
            eax: w.wrapping_add(0x8C),
            edx: v13.wrapping_sub(0x10),
            ecx: 0x10,
            ebx: 0xC6u32.wrapping_sub(w.wrapping_add(0x80)),
            stack: R630JR_47A840_STACK3,
        },
    ];
    let lines = [
        R630Jr47Line {
            eax: ((fields[3] as i32) >> 16) as u32,
            edx: 0xC6,
            ebx: v13.wrapping_sub(0x10),
        },
        R630Jr47Line {
            eax: ((fields[4] as i32) >> 16) as u32,
            edx: 0xC0,
            ebx: v13.wrapping_sub(0x16),
        },
        R630Jr47Line {
            eax: ((fields[5] as i32) >> 16) as u32,
            edx: 0xC6,
            ebx: v13.wrapping_add(0xAC),
        },
    ];
    R630Jr47Out { quads, lines }
}

// ---------------------------------------------------------------------------
// sub_4B79A0: byte-swap 3 dwords, resolve v5/v6, init 2 handles
// ---------------------------------------------------------------------------

pub const R630JR_4B79A0_PTR_FIELD: u32 = 0x188;
pub const R630JR_4B79A0_KEY_FIELD: u32 = 0x120;
pub const R630JR_4B79A0_HANDLE_190: u32 = 0x190;
pub const R630JR_4B79A0_HANDLE_16C: u32 = 0x16C;
pub const R630JR_4B79A0_NAME_EA: u32 = 0x0059_89C2;
pub const R630JR_4B79A0_NAME_MODE: u32 = 0x10;
pub const R630JR_4B79A0_510890_EA: u32 = 0x0051_0890;
pub const R630JR_4B79A0_545990_EA: u32 = 0x0054_5990;
pub const R630JR_4B79A0_554150_EA: u32 = 0x0055_4150;
pub const R630JR_4B79A0_5542E0_EA: u32 = 0x0055_42E0;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct R630Jr4B79Out {
    pub swapped: Option<[u32; 4]>,
    pub a1_190: u32,
    pub a1_16c: u32,
    pub ret: u32,
    pub called_510890: bool,
    pub called_545990: bool,
    pub called_554150: bool,
    pub called_5542e0: bool,
    pub tex_545990_args: Option<(u32, u32, u32)>,
    pub obj_5542e0_args: Option<(u32, u32, u32)>,
}

pub fn r630jr_4b79a0_model(
    ptr: Option<[u32; 4]>,
    mut f510890: impl FnMut() -> (u32, u32),
    mut f545990: impl FnMut(u32, u32) -> u32,
    mut f5542e0: impl FnMut(u32, u32, u32) -> u32,
    mut f554150: impl FnMut(),
) -> R630Jr4B79Out {
    let mut out = R630Jr4B79Out::default();
    let mut p = match ptr {
        Some(v) => v,
        None => return out,
    };
    p[0] = p[0].swap_bytes();
    p[3] = p[3].swap_bytes();
    p[2] = p[2].swap_bytes();
    out.swapped = Some(p);
    out.called_510890 = true;
    let (v6, v5) = f510890();
    if v5 == 0 {
        return out;
    }
    out.tex_545990_args = Some((R630JR_4B79A0_NAME_EA, v6, R630JR_4B79A0_NAME_MODE));
    if v6 == 0 {
        return out;
    }
    out.called_545990 = true;
    let tex = f545990(v6, R630JR_4B79A0_NAME_MODE);
    out.a1_190 = tex;
    if tex == 0 {
        return out;
    }
    out.called_554150 = true;
    f554150();
    out.called_5542e0 = true;
    out.obj_5542e0_args = Some((v5, tex, v6));
    let obj = f5542e0(v5, tex, v6);
    out.a1_16c = obj;
    out.ret = u32::from(obj != 0);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        R630JR_U32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing obs {}", label))
            .vals
    }

    #[test]
    fn r630jr_code_pins_total() {
        assert_eq!(R630JR_FUNCS.len(), 12);
        assert_eq!(R630JR_PIN_DUMPS_AGREE, 7);
        assert_eq!(R630JR_TOTAL_BYTES, 4487);
        assert_eq!(R630JR_DUMPS.len(), 7);
        let mut total = 0u32;
        for f in R630JR_FUNCS.iter() {
            assert!(f.size >= 370 && f.size <= 381, "{} size", f.name);
            assert_eq!(f.sha256.len(), 64, "{} sha", f.name);
            assert_eq!(f.fnv64.count_ones() > 10, true, "{} fnv", f.name);
            assert!(f.test.starts_with("r630jr_"), "{} test", f.name);
            total += u32::from(f.size);
        }
        assert_eq!(total, R630JR_TOTAL_BYTES);
        assert_eq!(
            R630JR_FUNCS[0].sha256,
            "f8588ea51d78aefcce1e14b3423aaf2e6b14f4c7225a3a7695b1b713e7d97e41"
        );
        assert_eq!(R630JR_FUNCS[0].fnv64, 0x1015_4C09_2D19_DFCD);
        assert_eq!(
            R630JR_FUNCS[11].sha256,
            "a2298420a5fb38cfbfed989e57249104fa5fb9a6e73984291efeb715aa14d0e3"
        );
        assert_eq!(R630JR_FUNCS[11].fnv64, 0xD9C3_612C_64C8_AF4F);
    }

    #[test]
    fn r630jr_453a10_exception_table() {
        assert_eq!(R630JR_453A10_TABLE.len(), 19);
        assert_eq!(R630JR_453A10_UNKNOWN_FMT, "Unknown exception code %08X");
        assert_eq!(R630JR_453A10_UNKNOWN_EA, 0x0059_37C8);
        assert_eq!(R630JR_453A10_UNKNOWN_BUF, 0x0067_F020);
        let mut buf = String::new();
        for &(code, ea, text) in R630JR_453A10_TABLE.iter() {
            assert!(!text.is_empty());
            let r = r630jr_453a10_model(code, &mut buf);
            assert!(r.known);
            assert_eq!(r.ptr, ea);
            assert!(buf.is_empty());
        }
        for w in R630JR_453A10_TABLE.windows(2) {
            assert!(w[0].0 < w[1].0);
        }
        assert_eq!(R630JR_453A10_TABLE[0].1, 0x0059_35D8);
        assert_eq!(R630JR_453A10_TABLE[7].0, 0xC000_008C);
        assert_eq!(R630JR_453A10_TABLE[7].1, 0x0059_35A0);
        assert_eq!(R630JR_453A10_TABLE[18].1, 0x0059_37AC);
        // decision-tree edges from the pinned comparisons
        assert_eq!(r630jr_453a10_model(0x80000003, &mut buf).ptr, 0x0059_35C0);
        assert_eq!(r630jr_453a10_model(0x80000004, &mut buf).ptr, 0x0059_3794);
        assert_eq!(r630jr_453a10_model(0xC000008E, &mut buf).ptr, 0x0059_3618);
        assert_eq!(r630jr_453a10_model(0xC000008D, &mut buf).ptr, 0x0059_35F8);
        assert_eq!(r630jr_453a10_model(0xC0000093, &mut buf).ptr, 0x0059_36AC);
        assert_eq!(r630jr_453a10_model(0xC00000FD, &mut buf).ptr, 0x0059_37AC);
        for &code in &[
            0u32,
            0x8000_0000,
            0x8000_0005,
            0xC000_0000,
            0xC000_00FE,
            0xFFFF_FFFF,
        ] {
            buf.clear();
            let r = r630jr_453a10_model(code, &mut buf);
            assert!(!r.known);
            assert_eq!(r.ptr, R630JR_453A10_UNKNOWN_BUF);
            assert_eq!(buf, format!("Unknown exception code {code:08X}"));
        }
    }

    #[test]
    fn r630jr_4fbdc0_snapshot_filter() {
        assert_eq!(obs("4FBDC0.826514"), [0; 7]);
        assert_eq!(obs("4FBDC0.82651C"), [0; 7]);
        assert_eq!(obs("4FBDC0.826566"), [0x0001_0000; 7]);
        assert_eq!(obs("4FBDC0.8264C2"), [0; 7]);
        assert_eq!(obs("4FBDC0.826580"), [0; 7]);
        let mut snapshot = [0u8; R630JR_4FBDC0_HEADER_LEN];
        for (i, b) in snapshot.iter_mut().enumerate() {
            *b = (i as u8).wrapping_mul(3).wrapping_add(1);
        }
        for di in 0..7usize {
            let inp = R630Jr4FbIn {
                lock_flag: obs("4FBDC0.826514")[di],
                gate2: obs("4FBDC0.82651C")[di] == 2,
                count: obs("4FBDC0.826566")[di] >> 16,
                table: [0; 8],
                snapshot,
            };
            let mut called = 0usize;
            let out = r630jr_4fbdc0_model(&inp, |_| {
                called += 1;
                (0, 0)
            });
            assert_eq!(called, 0, "dump {}", di);
            assert_eq!(out.cleared, [0; 8]);
            assert_eq!(out.word_4c2, 1);
            assert_eq!(out.copied, snapshot);
            assert!(out.records.is_empty());
            assert_eq!(out.final_514, 1);
            assert!(!out.lock_enter && !out.lock_leave);
        }
        let table = [10u32, 20, 30, 40, 0, 0, 0, 0];
        let inp = R630Jr4FbIn {
            lock_flag: 1,
            gate2: true,
            count: 4,
            table,
            snapshot,
        };
        let responses = [
            (10u32, 0u32),
            (999, 0),
            (30, 2),
            (31, 0),
            (0, 4),
            (7, 0),
            (8, 0),
            (9, 0),
        ];
        let out = r630jr_4fbdc0_model(&inp, |i| responses[i]);
        assert!(out.lock_enter && out.lock_leave);
        assert_eq!(out.records, vec![(1, 20), (1, 40), (0, 0), (0, 0), (0, 0)]);
        assert_eq!(out.word_4c2, 1);
        assert_eq!(out.final_514, 1);
        // Lock was already set -> only Leave is called, then final flag set to 1.
        let mut inp2 = inp;
        inp2.lock_flag = 0;
        let out2 = r630jr_4fbdc0_model(&inp2, |_| (0, 0));
        assert!(!out2.lock_enter && !out2.lock_leave);
        // Gate false still writes word_4c2 and final 514.
        inp2.gate2 = false;
        let out3 = r630jr_4fbdc0_model(&inp2, |_| panic!("must not call"));
        assert!(out3.records.is_empty());
        assert_eq!((out3.word_4c2, out3.final_514), (1, 1));
    }

    #[test]
    fn r630jr_523ca0_log_timestamp() {
        assert_eq!(obs("523CA0.82650C"), [1; 7]);
        assert_eq!(obs("523CA0.7C4D54"), [7; 7]);
        assert_eq!(obs("523CA0.661A70"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("523CA0.CS_NONNULL"), [1, 1, 1, 1, 1, 0, 1]);
        for di in 0..7usize {
            let inp = R630Jr523In {
                id: 0,
                stamp: 0,
                stamps: [0; 10],
                word_82650c: obs("523CA0.82650C")[di] as u16,
                gate_mode: obs("4FBDC0.82651C")[di],
                count: obs("4FBDC0.826566")[di] >> 16,
                table: [0; 8],
                has_cs: obs("523CA0.CS_NONNULL")[di] != 0,
                extra_count: obs("523CA0.7C4D54")[di],
                extra_base: obs("523CA0.661A70")[di],
            };
            let o = r630jr_523ca0_model(&inp);
            assert!(o.gate_passed, "dump {}", di);
            assert!(o.broadcasts.is_empty(), "count=1 -> no i<count");
            assert_eq!(o.locked, di != 5);
            if di != 5 {
                assert_eq!(o.copied_to, Some(0));
                assert_eq!(o.stamp_set, Some(0));
                let b = inp.extra_base;
                assert_eq!(o.extra_indices, (b..b + 7).collect::<Vec<_>>());
            } else {
                assert_eq!(o.copied_to, None);
            }
        }
        let mut inp = R630Jr523In {
            id: 2,
            stamp: 5,
            stamps: [0; 10],
            word_82650c: 1,
            gate_mode: 0,
            count: 4,
            table: [0, 101, 102, 103, 0, 0, 0, 0],
            has_cs: true,
            extra_count: 7,
            extra_base: 1,
        };
        inp.stamps[2] = 6;
        let o = r630jr_523ca0_model(&inp);
        assert!(!o.gate_passed);
        assert!(o.broadcasts.is_empty());
        assert!(!o.locked);
        inp.stamps[2] = 5;
        let o = r630jr_523ca0_model(&inp);
        assert!(o.gate_passed);
        assert_eq!(o.broadcasts, vec![(101, 1), (103, 3)]);
        assert_eq!(o.copied_to, Some(2));
        assert_eq!(o.stamp_set, Some(5));
        assert!(o.extra_indices.is_empty());
        inp.gate_mode = 2;
        assert!(r630jr_523ca0_model(&inp).broadcasts.is_empty());
        inp.gate_mode = 0;
        inp.word_82650c = 0;
        assert!(r630jr_523ca0_model(&inp).broadcasts.is_empty());
        inp.word_82650c = 1;
        inp.id = 0;
        inp.extra_count = 3;
        inp.extra_base = 5;
        let o = r630jr_523ca0_model(&inp);
        assert_eq!(o.extra_indices, vec![5, 6, 7]);
        inp.has_cs = false;
        let o = r630jr_523ca0_model(&inp);
        assert!(!o.locked);
        assert_eq!(o.copied_to, None);
        assert!(o.extra_indices.is_empty());
    }

    fn r630jr_qfs(flag_one: bool, ret: u32, body: &[u8]) -> Vec<u8> {
        let mut v = Vec::new();
        v.push(if flag_one { 1 } else { 0 });
        v.push(0);
        if flag_one {
            v.extend_from_slice(&[0, 0, 0]);
        }
        v.push(((ret >> 16) & 0xFF) as u8);
        v.push(((ret >> 8) & 0xFF) as u8);
        v.push((ret & 0xFF) as u8);
        v.extend_from_slice(body);
        v
    }

    #[test]
    fn r630jr_57e3e4_qfs_decoder() {
        assert_eq!(r630jr_57e3e4_decode(&[], true), None);
        assert_eq!(r630jr_57e3e4_decode(&[0, 0], true), None);
        // header flag=1 skips 3 bytes, 3-byte big-endian value 5, then
        // dword literal ABCD, near copy (lit X at +2, dist 1 len 3), terminal.
        let body1 = [0xE0, b'A', b'B', b'C', b'D', 0x01, 0x00, b'X', 0xFC];
        let s = r630jr_qfs(true, 5, &body1);
        assert_eq!(
            r630jr_57e3e4_decode(&s, true),
            Some((5, b"ABCDXXXX".to_vec()))
        );
        assert_eq!(r630jr_57e3e4_decode(&s, false), Some((5, vec![])));
        // header flag=0 reads the value at +2 (no 3-byte skip)
        let body2 = [0xE0, b'A', b'B', b'C', b'D', 0xFC];
        let s2 = r630jr_qfs(false, 0xABCDEF, &body2);
        assert_eq!(
            r630jr_57e3e4_decode(&s2, true),
            Some((0xABCDEF, b"ABCD".to_vec()))
        );
        // near: n=0, len field 3 (6 bytes), distance field 1 (dist 2)
        assert_eq!(r630jr_57e3e4_near_distance(0x0000_010C), 2);
        assert_eq!(r630jr_57e3e4_near_distance(0x0000_016C), 0x302);
        assert_eq!(r630jr_57e3e4_near_distance(0x0000_0101), 2);
        let body3 = [0xE0, b'A', b'B', b'C', b'D', 0x0C, 0x01, 0xFC];
        let s3 = r630jr_qfs(true, 9, &body3);
        assert_eq!(
            r630jr_57e3e4_decode(&s3, true),
            Some((9, b"ABCDCDCDCD".to_vec()))
        );
        // medium: 3-byte header + 2 literal bytes CD, len 4, dist 4
        let body4 = [
            0xE0, b'A', b'B', b'C', b'D', 0x80, 0x80, 0x03, b'C', b'D', 0xFC,
        ];
        let s4 = r630jr_qfs(true, 10, &body4);
        assert_eq!(
            r630jr_57e3e4_decode(&s4, true),
            Some((10, b"ABCDCDCDCD".to_vec()))
        );
        assert_eq!(r630jr_57e3e4_medium_distance(0x0003_8080), 4);
        // far: 4-byte header (lit 0), len 5, dist 4
        let body5 = [0xE0, b'A', b'B', b'C', b'D', 0xC0, 0x00, 0x03, 0x00, 0xFC];
        let s5 = r630jr_qfs(true, 11, &body5);
        assert_eq!(
            r630jr_57e3e4_decode(&s5, true),
            Some((11, b"ABCDABCDA".to_vec()))
        );
        assert_eq!(r630jr_57e3e4_far_distance(0x0003_00C0), 4);
        assert_eq!(r630jr_57e3e4_far_distance(0x0004_00D0), 0x10005);
        assert_eq!(r630jr_57e3e4_far_length(0x0003_00C0), 5);
        assert_eq!(r630jr_57e3e4_far_length(0xAB03_00CC), 0xAB + 3 * 256 + 5);
        // 2 dwords literal (0xE1 -> 8 bytes)
        let body6 = [0xE1, b'A', b'B', b'C', b'D', b'E', b'F', b'G', b'H', 0xFC];
        let s6 = r630jr_qfs(true, 12, &body6);
        assert_eq!(
            r630jr_57e3e4_decode(&s6, true),
            Some((12, b"ABCDEFGH".to_vec()))
        );
        // terminal 0xFD copies cmd&3 = 1 byte and stops
        let body7 = [0xE0, b'A', b'B', b'C', b'D', 0xFD, b'Z', b'Y'];
        let s7 = r630jr_qfs(true, 13, &body7);
        assert_eq!(
            r630jr_57e3e4_decode(&s7, true),
            Some((13, b"ABCDZ".to_vec()))
        );
    }

    #[test]
    fn r630jr_45d740_proximity_scan() {
        assert_eq!(obs("45D740.64F194"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(obs("45D740.BASE84_NONNULL"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("45D740.BASE96_NONNULL"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R630JR_45D740_STRIDE, 96);
        let cf = f32::from_bits(R630JR_45D740_CALL_COLOR);
        assert!(cf > 0.86 && cf < 0.88, "call float {}", cf);
        for di in 0..7usize {
            let count = obs("45D740.64F194")[di] as usize;
            let mut entries = Vec::new();
            for i in 0..count {
                entries.push(R630Jr45Entry {
                    active_5c: R630JR_45D740_FIELD5C[di][i] != 0,
                    active_30: R630JR_45D740_FIELD30[di][i] != 0,
                    pos: [0.0; 3],
                    offset: [0.0; 3],
                    p38: 0,
                    p3c: 1.0,
                    p40: 0,
                    p44: [0; 3],
                    payload: [0; 9],
                });
            }
            let out = r630jr_45d740_model(
                &entries,
                0.0,
                0,
                7.5,
                |_| panic!("inactive entries must not call 547600"),
                |_, _| panic!("inactive entries must not call 4E9830"),
                |_| panic!("inactive entries must not call 45D610"),
            );
            assert_eq!(out.result, count as u32);
            assert!(out.triggered.is_empty());
            assert!(out.calls.is_empty());
            assert_eq!(out.a1_1a8, 7.5);
            assert!(!out.cleared_1a8);
        }
        let entries = [
            R630Jr45Entry {
                active_5c: true,
                active_30: true,
                pos: [1.0, 2.0, 3.0],
                offset: [0.5, 1.0, 2.0],
                p38: 0xDEAD_BEEF,
                p3c: 2.0,
                p40: 0xCAFE_BABE,
                p44: [7, 8, 9],
                payload: [0; 9],
            },
            R630Jr45Entry {
                active_5c: true,
                active_30: true,
                pos: [0.0; 3],
                offset: [0.0; 3],
                p38: 0,
                p3c: 1.0,
                p40: 0,
                p44: [0; 3],
                payload: [0; 9],
            },
            R630Jr45Entry {
                active_5c: false,
                active_30: true,
                pos: [0.0; 3],
                offset: [0.0; 3],
                p38: 0,
                p3c: 1.0,
                p40: 0,
                p44: [0; 3],
                payload: [0; 9],
            },
        ];
        let mut points = Vec::new();
        let mut notified = Vec::new();
        let out = r630jr_45d740_model(
            &entries,
            10.0,
            0xABCD,
            7.5,
            |i| if i == 0 { 5.0 } else { 100.0 },
            |i, p| {
                points.push((i, p));
                if i == 0 {
                    14.9
                } else {
                    200.0
                }
            },
            |i| notified.push(i),
        );
        assert_eq!(out.result, 3);
        assert_eq!(out.triggered, vec![0]);
        assert_eq!(notified, vec![0]);
        assert_eq!(out.calls.len(), 1);
        let c = out.calls[0];
        assert_eq!(c.entity, 0xABCD);
        assert_eq!(c.d38, 0xDEAD_BEEF);
        assert_eq!(c.d3c, 2.0f32.to_bits());
        assert_eq!(c.d40, 0xCAFE_BABE);
        assert_eq!((c.zero1, c.zero2, c.last), (0, 0, 0x3F5E_B852));
        assert_eq!(points[0], (0, [2.0, 4.0, 7.0]));
        assert_eq!(points[1], (1, [0.0, 0.0, 0.0]));
        assert_eq!(out.a1_1a8, 0.0);
        assert!(out.cleared_1a8);
        // strict <: dist == limit must not trigger
        let out2 = r630jr_45d740_model(
            &entries,
            10.0,
            0xABCD,
            7.5,
            |i| if i == 0 { 5.0 } else { 100.0 },
            |i, _| if i == 0 { 15.0 } else { 200.0 },
            |_| {},
        );
        assert!(out2.triggered.is_empty());
        assert_eq!(out2.a1_1a8, 7.5);
        assert!(!out2.cleared_1a8);
    }

    #[test]
    fn r630jr_4c8ed0_resource_names() {
        assert_eq!(R630JR_4C8ED0_STRS, ["H", "N", "D", "W", "C"]);
        assert_eq!(R630JR_4C8ED0_FMT_EA, 0x0059_94D1);
        assert_eq!(obs("4C8ED0.7C84A8"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("4C8ED0.7C4CF8"), [0; 7]);
        assert_eq!(obs("4C8ED0.7C4CFC"), [0; 7]);
        assert_eq!(
            obs("4C8ED0.REC0_A"),
            [
                0x0040_0040,
                0x0040_0040,
                0x0040_0040,
                0x0040_0040,
                0x0040_0040,
                0,
                0x0040_0040
            ]
        );
        assert_eq!(
            obs("4C8ED0.REC0_B"),
            [0x10C6, 0x10C6, 0x10C6, 0x10C6, 0x10C6, 0, 0x10C6]
        );
        assert_eq!(
            obs("4C8ED0.REC0_C"),
            [
                0x0000_FF04,
                0x0000_FF04,
                0x0000_FF04,
                0x0000_FF04,
                0x0000_FF04,
                0,
                0x0000_FF04
            ]
        );
        for di in 0..7usize {
            assert_eq!(R630JR_4C8ED0_IDS[di][0], obs("4C8ED0.REC0_B")[di]);
            assert_eq!(R630JR_4C8ED0_IDS[di][7], if di == 5 { 0 } else { 0x10CD });
            let flag = obs("4C8ED0.7C84A8")[di] != 0;
            let out = r630jr_4c8ed0_model(flag, false, false, |_| true, |_, _| {});
            assert_eq!(out.ret, 7);
            assert_eq!(out.cleared, 8);
            assert_eq!(out.final_flag, flag);
            if flag {
                assert_eq!(out.names.len(), 8);
                for i in 0..8 {
                    assert_eq!(out.names[i], format!("HDC{}", i));
                }
                assert_eq!(out.loads.len(), 8);
                for (i, name) in out.loads.iter() {
                    assert_eq!(name, &format!("HDC{}", i));
                }
                for i in 0..8usize {
                    assert_eq!(R630JR_4C8ED0_IDS[di][i], 0x10C6 + i as u32);
                }
            } else {
                assert!(out.names.is_empty());
                assert!(out.loads.is_empty());
            }
        }
        // missing probe at index 3: stops after 4 names, then only clears records.
        let out = r630jr_4c8ed0_model(true, false, false, |name| name != "HDC3", |_, _| {});
        assert_eq!(out.names, vec!["HDC0", "HDC1", "HDC2", "HDC3"]);
        assert_eq!(out.loads.len(), 3);
        assert!(!out.final_flag);
        assert_eq!(out.ret, 7);
        assert_eq!(out.cleared, 8);
        // both option flags -> HNW0
        let out = r630jr_4c8ed0_model(true, true, true, |_| true, |_, _| {});
        assert_eq!(out.names[0], "HNW0");
        assert_eq!(out.names[7], "HNW7");
        // disabled gate -> no names, still 8 clears and ret 7
        let out = r630jr_4c8ed0_model(false, false, false, |_| panic!("no lookup"), |_, _| {});
        assert!(out.names.is_empty());
        assert_eq!(out.cleared, 8);
        assert_eq!(out.ret, 7);
    }

    #[test]
    fn r630jr_44da70_reset_state() {
        assert_eq!(R630JR_44DA70_ZERO_DWORDS.len(), 11);
        assert_eq!(
            R630JR_44DA70_ZERO_DWORDS,
            [2412, 2416, 2420, 2424, 2428, 2432, 2436, 2336, 2344, 2332, 2340]
        );
        assert_eq!(
            R630JR_44DA70_CALLS[0],
            R630Jr44Args {
                a: 3,
                b: 6,
                c: 8,
                d: 1,
                f_bits: 0,
                last: 0
            }
        );
        assert_eq!(
            R630JR_44DA70_CALLS[1],
            R630Jr44Args {
                a: 5,
                b: 6,
                c: 10,
                d: 1,
                f_bits: 0,
                last: 0
            }
        );
        assert_eq!(
            R630JR_44DA70_CALLS[2],
            R630Jr44Args {
                a: 5,
                b: 5,
                c: 10,
                d: 1,
                f_bits: 0,
                last: 0
            }
        );
        let out = r630jr_44da70_model(0x1234, 0x5678, [true, false, true]);
        assert_eq!(out.ret, 0x1234);
        assert_eq!(
            out.slot_calls,
            vec![(0x5678, 0), (0x5678, 1), (0x5678, 2), (0x5678, 3)]
        );
        assert_eq!(out.clear_bytes.len(), 8);
        assert_eq!(out.clear_bytes[0], 2508);
        assert_eq!(out.clear_bytes[3], 2561);
        assert_eq!(out.clear_bytes[4], 2510);
        assert_eq!(out.clear_bytes[7], 2563);
        assert_eq!(out.reset_calls.len(), 2);
        assert_eq!(out.reset_calls[0], (0, R630JR_44DA70_CALLS[0]));
        assert_eq!(out.reset_calls[1], (2, R630JR_44DA70_CALLS[2]));
        assert_eq!(out.flags_left, [false, false, false]);
        assert_eq!(out.cleared_dwords, R630JR_44DA70_ZERO_DWORDS.to_vec());
        let out = r630jr_44da70_model(0xABCD, 0x1000, [false, false, false]);
        assert!(out.reset_calls.is_empty());
        assert_eq!(out.flags_left, [false, false, false]);
        assert_eq!(out.cleared_dwords.len(), 11);
        assert_eq!(out.slot_calls.len(), 4);
    }

    #[test]
    fn r630jr_4610e0_copter_init() {
        assert_eq!(R630JR_4610E0_RECORD_STRIDE, 1288);
        assert_eq!(R630JR_4610E0_CLEAR_BYTES, 0x508);
        assert_eq!(R630JR_4610E0_FMT, "AMF=%d %s(%d) ");
        assert_eq!(R630JR_4610E0_FILE.rsplit('\\').next(), Some("copter.c"));
        assert_eq!(obs("4610E0.7C4D60"), [0; 7]);
        assert_eq!(obs("4610E0.681DD4"), [0; 7]);
        assert_eq!(obs("4610E0.681DD8"), [0; 7]);
        assert_eq!(obs("4610E0.681DDC"), [0; 7]);
        for di in 0..7usize {
            let count = obs("4610E0.7C4D60")[di];
            let mut ee_calls = 0usize;
            let out = r630jr_4610e0_model(
                count,
                &[],
                |_| {
                    ee_calls += 1;
                    0
                },
                || 0x77,
            );
            assert_eq!(out.ret, 0x77);
            assert!(out.cleared_dd4);
            assert_eq!(out.cleared_bytes, 1288);
            assert_eq!(out.counter, 0);
            assert_eq!(ee_calls, 0);
            assert!(out.records.is_empty());
            assert!(out.logs.is_empty());
            assert!(out.calls4f.is_empty());
            assert_eq!(out.tmp_final, 0);
        }
        let recs = [
            R630Jr461RecIn {
                ptr1100: Some([11, 22, 33]),
            },
            R630Jr461RecIn { ptr1100: None },
        ];
        let out = r630jr_4610e0_model(2, &recs, |j| if j == 0 { 0 } else { 0x99 }, || 0x1234);
        assert_eq!(out.records, vec![0x6818CC, 0x6818CC + 1288]);
        assert_eq!(out.idx_fields, vec![0, 1]);
        assert_eq!(out.counter, 2);
        assert_eq!(out.logs, vec!["AMF=50 copter.c(299) ".to_string()]);
        assert_eq!(out.calls4f.len(), 1);
        let c = out.calls4f[0];
        assert_eq!(c.eax, 0x44FA_0000);
        assert_eq!(c.edx, 0);
        assert_eq!((c.v3, c.v4, c.v5), (11, 22, 33));
        assert_eq!((c.z1, c.z2, c.last), (0, 0, 0x3F5E_B852));
        assert_eq!(out.flag7, vec![1, 1]);
        assert_eq!(out.flag6, vec![0, 0]);
        assert_eq!(out.b30_args, vec![0, 0x99]);
        assert_eq!(out.tmp_final, 0);
        assert_eq!(out.ret, 0x1234);
    }

    #[test]
    fn r630jr_4041e0_cull_predicate() {
        assert_eq!(R630JR_4041E0_STRIDE, 84);
        assert_eq!((R630JR_4041E0_FIELD_X, R630JR_4041E0_FIELD_Y), (68, 72));
        assert_eq!(obs("4041E0.64F194"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(obs("4041E0.X0"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("4041E0.Y0"), [1, 1, 1, 1, 1, 0, 1]);
        for di in 0..7usize {
            let count = obs("4041E0.64F194")[di];
            if count == 0 {
                assert_eq!(R630JR_4041E0_XY[di][0], (0, 0));
            } else {
                assert_eq!(count, 8);
                for &(x, y) in R630JR_4041E0_XY[di].iter() {
                    assert_eq!(
                        (x, y),
                        (obs("4041E0.X0")[di] as i32, obs("4041E0.Y0")[di] as i32)
                    );
                    assert_eq!((x, y), (1, 1));
                }
            }
        }
        let (x, y) = (obs("4041E0.X0")[0] as i32, obs("4041E0.Y0")[0] as i32);
        assert_eq!((x, y), (1, 1));
        // lo = 6-x = 5, hi = y+7 = 8; interior p0 values are 5..=8.
        assert!(r630jr_4041e0_cull(x, y, [0, 0, 0], false));
        assert!(r630jr_4041e0_cull(x, y, [4, 0, 0], false));
        assert!(r630jr_4041e0_cull(x, y, [9, 0, 0], false));
        assert!(!r630jr_4041e0_cull(x, y, [5, 0, 0], false));
        assert!(r630jr_4041e0_cull(x, y, [5, 0, 0], true)); // lo == p0
        assert!(r630jr_4041e0_cull(x, y, [8, 0, 0], true)); // hi == p0
        assert!(!r630jr_4041e0_cull(x, y, [6, 6, 6], false));
        assert!(!r630jr_4041e0_cull(x, y, [6, 5, 7], true));
        assert!(r630jr_4041e0_cull(x, y, [6, 4, 7], true)); // lo > p1
        assert!(r630jr_4041e0_cull(x, y, [6, 9, 7], true)); // hi < p1
        assert!(r630jr_4041e0_cull(x, y, [6, 5, 4], true)); // lo > p2
        assert!(r630jr_4041e0_cull(x, y, [6, 5, 9], true)); // hi < p2
    }

    #[test]
    fn r630jr_489dc0_list_layout() {
        let empty = r630jr_489dc0_model(&[], 0, 0, 0xDEAD_BEEF, 100, 50, 0x0012_3456, 7, |_, _| {
            panic!("no nodes")
        });
        assert_eq!(empty.ret, 0xDEAD_BEEF);
        assert!(empty.events.is_empty());
        assert_eq!(empty.final_y, 50);
        let nodes = [
            R630Jr489Node {
                text: Some("One".to_string()),
                width: 20,
                flag6: true,
            },
            R630Jr489Node {
                text: None,
                width: 9,
                flag6: false,
            },
        ];
        let out = r630jr_489dc0_model(&nodes, 0, 0, 0xDEAD, 100, 200, 0x0012_3456, 7, |s, a7| {
            assert_eq!(s, "One");
            assert_eq!(a7, 7);
            10
        });
        assert_eq!(out.ret, 1);
        assert_eq!(out.final_y, 236);
        assert_eq!(
            out.events,
            vec![
                R630Jr489Event::Underline {
                    eax: 200,
                    edx: 205,
                    ecx: 210,
                    ebx: 205,
                    c1: 0xFFFF_0000,
                    c2: 0xFFFF_0000,
                },
                R630Jr489Event::Text {
                    text: "One".to_string(),
                    edx: 221,
                    ecx: 7,
                    ebx: 100,
                    kind: 2,
                    color: 0xFF12_3456,
                },
            ]
        );
        let one = [R630Jr489Node {
            text: Some("One".to_string()),
            width: 20,
            flag6: true,
        }];
        let out = r630jr_489dc0_model(&one, 0x10, 0, 0, 100, 200, 0, 7, |_, _| 10);
        assert_eq!(out.events.len(), 1);
        assert!(matches!(out.events[0], R630Jr489Event::Text { .. }));
        let out = r630jr_489dc0_model(&one, 0, 1, 0, 100, 200, 0, 7, |_, _| 10);
        assert_eq!(out.events.len(), 1);
        let hi = [R630Jr489Node {
            text: Some("Hi".to_string()),
            width: 20,
            flag6: false,
        }];
        let out = r630jr_489dc0_model(&hi, 0x10, 0, 0, 100, 100, 0, 0, |_, _| 20);
        match &out.events[0] {
            R630Jr489Event::Text { edx, .. } => assert_eq!(*edx, 116),
            _ => panic!("expected text"),
        }
        let out = r630jr_489dc0_model(&hi, 0x10, 0, 0, 100, 100, 0, 0, |_, _| 0);
        match &out.events[0] {
            R630Jr489Event::Text { edx, .. } => assert_eq!(*edx, 110),
            _ => panic!("expected text"),
        }
    }

    #[test]
    fn r630jr_47a840_hud_quads() {
        assert_eq!(
            R630JR_47A840_STACK0,
            [0xC012_0B37, 0xC00F_0532, 0xC015_113C, 0xC012_0B37]
        );
        assert_eq!(
            R630JR_47A840_STACK1,
            [0xFF0A_1A5A, 0xFF0A_1A5A, 0xFF08_51C5, 0xFF08_51C5]
        );
        assert_eq!(
            R630JR_47A840_STACK2,
            [0xFF08_51C5, 0xFF08_51C5, 0xFF0A_1A5A, 0xFF0A_1A5A]
        );
        assert_eq!(R630JR_47A840_STACK3, [0xFF08_51C5; 4]);
        assert_eq!(R630JR_47A840_TABLE[0][1], 6);
        assert_eq!(R630JR_47A840_TABLE[5][1], 19);
        assert_eq!(R630JR_47A840_TABLE[5][12], 335);
        assert_eq!(R630JR_47A840_TABLE[5][15], 455);
        for di in 0..7usize {
            if di == 5 {
                let want = [19u16, 27, 37, 47, 58, 68, 78, 88, 98, 108, 118];
                assert_eq!(&R630JR_47A840_TABLE[di][1..12], &want);
            } else {
                for k in 1..12 {
                    assert_eq!(R630JR_47A840_TABLE[di][k], 6);
                }
            }
        }
        let fields = [
            0x0012_0000u32,
            0x0034_0000,
            0,
            0x0056_0000,
            0x0078_0000,
            0x009A_0000,
        ];
        for di in 0..7usize {
            let table = &R630JR_47A840_TABLE[di];
            let w = if di == 5 { 19u32 } else { 6u32 };
            let out = r630jr_47a840_model(fields, table);
            assert_eq!(
                out.quads[0],
                R630Jr47Quad {
                    eax: 0x12,
                    edx: 0x34,
                    ecx: 0xBB,
                    ebx: 0xA3,
                    stack: R630JR_47A840_STACK0
                }
            );
            assert_eq!(
                out.quads[1],
                R630Jr47Quad {
                    eax: 0xC6,
                    edx: 0x2C,
                    ecx: 0x5A,
                    ebx: 0x10,
                    stack: R630JR_47A840_STACK1
                }
            );
            assert_eq!(
                out.quads[2],
                R630Jr47Quad {
                    eax: 0xC6,
                    edx: 0x86,
                    ecx: 0x5A,
                    ebx: 0x10,
                    stack: R630JR_47A840_STACK2
                }
            );
            assert_eq!(out.quads[3].eax, w + 0x8C);
            assert_eq!(out.quads[3].edx, 0x24);
            assert_eq!(out.quads[3].ecx, 0x10);
            assert_eq!(out.quads[3].ebx, 0xC6u32.wrapping_sub(w + 0x80));
            assert_eq!(out.quads[3].stack, R630JR_47A840_STACK3);
            assert_eq!(
                out.lines[0],
                R630Jr47Line {
                    eax: 0x56,
                    edx: 0xC6,
                    ebx: 0x24
                }
            );
            assert_eq!(
                out.lines[1],
                R630Jr47Line {
                    eax: 0x78,
                    edx: 0xC0,
                    ebx: 0x1E
                }
            );
            assert_eq!(
                out.lines[2],
                R630Jr47Line {
                    eax: 0x9A,
                    edx: 0xC6,
                    ebx: 0xE0
                }
            );
        }
        for idx in 0..4u32 {
            let mut f = fields;
            f[2] = idx << 16;
            let out = r630jr_47a840_model(f, &R630JR_47A840_TABLE[0]);
            assert_eq!(out.quads[3].eax, 6 + 0x8C);
            assert_eq!(out.quads[3].ebx, 0xC6 - (6 + 0x80));
        }
    }

    #[test]
    fn r630jr_4b79a0_swap_init() {
        assert_eq!(obs("4B79A0.NAME_DW"), [0x676F_6C00; 7]);
        assert_eq!(0x676F_6C00u32 & 0xFF, 0, "name at 0x5989C2 is empty");
        let ptr = [0x0102_0304u32, 0x1122_3344, 0x5566_7788, 0xAABB_CCDD];
        let mut c150 = 0usize;
        let mut c545990 = 0usize;
        let out = r630jr_4b79a0_model(
            Some(ptr),
            || (0x55, 0x66),
            |v6, mode| {
                c545990 += 1;
                assert_eq!((v6, mode), (0x55, 0x10));
                0x77
            },
            |v5, tex, v6| {
                assert_eq!((v5, tex, v6), (0x66, 0x77, 0x55));
                0x88
            },
            || c150 += 1,
        );
        assert_eq!(
            out.swapped,
            Some([0x0403_0201, 0x1122_3344, 0x8877_6655, 0xDDCC_BBAA])
        );
        assert_eq!(out.a1_190, 0x77);
        assert_eq!(out.a1_16c, 0x88);
        assert_eq!(out.ret, 1);
        assert!(out.called_510890 && out.called_545990 && out.called_554150 && out.called_5542e0);
        assert_eq!(c545990, 1);
        assert_eq!(c150, 1);
        assert_eq!(out.tex_545990_args, Some((0x0059_89C2, 0x55, 0x10)));
        assert_eq!(out.obj_5542e0_args, Some((0x66, 0x77, 0x55)));
        let out = r630jr_4b79a0_model(
            None,
            || panic!("none"),
            |_, _| panic!(),
            |_, _, _| panic!(),
            || panic!(),
        );
        assert_eq!(out.ret, 0);
        assert_eq!(out.swapped, None);
        assert!(!out.called_510890);
        // v5 == 0 -> return 0, never call 545990
        let out = r630jr_4b79a0_model(
            Some(ptr),
            || (0x55, 0),
            |_, _| panic!(),
            |_, _, _| panic!(),
            || panic!(),
        );
        assert_eq!(out.ret, 0);
        assert!(out.called_510890);
        assert!(!out.called_545990);
        assert_eq!(out.tex_545990_args, None);
        // v6 == 0 -> return 0
        let out = r630jr_4b79a0_model(
            Some(ptr),
            || (0, 0x66),
            |_, _| panic!(),
            |_, _, _| panic!(),
            || panic!(),
        );
        assert_eq!(out.ret, 0);
        assert!(!out.called_545990);
        assert_eq!(out.tex_545990_args, Some((0x0059_89C2, 0, 0x10)));
        // tex == 0 -> stop before 554150/5542E0
        let out = r630jr_4b79a0_model(
            Some(ptr),
            || (0x55, 0x66),
            |_, _| 0,
            |_, _, _| panic!(),
            || panic!(),
        );
        assert_eq!(out.ret, 0);
        assert!(out.called_545990);
        assert!(!out.called_554150);
        assert_eq!(out.a1_190, 0);
        // obj == 0 -> called 5542e0 but returns 0
        let out = r630jr_4b79a0_model(Some(ptr), || (0x55, 0x66), |_, _| 0x77, |_, _, _| 0, || {});
        assert_eq!(out.ret, 0);
        assert!(out.called_554150 && out.called_5542e0);
        assert_eq!(out.a1_16c, 0);
    }
}
