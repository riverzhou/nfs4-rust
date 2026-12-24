//! Round 629 Batch JN -- dump-numeric alignment of 12 functions (336..341 B).
//!
//! Evidence is limited to the decompiled bodies, the capstone disassembly of the exact
//! pinned ranges, and the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`, never raw
//! VA indexing).  Eleven of the twelve code ranges are byte-identical in 7/7 dumps
//! (total 3725 bytes); `sub_5448E0` has 339/341 stable bytes and two differing bytes
//! inside the rel32 of the final call at 0x5449D5, which is redirected to a per-process
//! trampoline in every dump (see the constants below).
//!
//! The models below are driven by the dumped globals, tables and immediates in the const
//! tables; external callees are represented by closures / event strings so branch order
//! and dumped numeric values can be checked against one another without the retail binary.

#![allow(dead_code)]

pub const R629JN_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R629JnFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R629JN_FUNCS: [R629JnFn; 12] = [
    R629JnFn {
        name: "sub_455600",
        ea: 0x0045_5600,
        size: 336,
        sha256: "db0c36e44a12894fe4eb657d7301c8fb5585458c77f0d5c57884f6421dba40a9",
        fnv64: 0xD7C8_DB91_DDA7_59B9,
        semantic: "low=a1&a2&a4 bytes@20, high=low&a3; if low&a3!=0 return (high<<8)|low; all zero -> 9E7FEC(a1,a2,a4,a3); else maybe 456C00/9E8014(a1,a2,a4), then low=a1&a4, high=low&a3, if high==0 -> 456C00/9E8014(a1,a4,a3), returns updated word",
        test: "r629jn_455600_flag_dispatch",
    },
    R629JnFn {
        name: "sub_5309F0",
        ea: 0x0053_09F0,
        size: 336,
        sha256: "5b5d6ac637bda910d9ea5e1f64a8af9998b879c8f9c6a5a5389f1f65ded0823a",
        fnv64: 0xF045_FD2A_671D_0F05,
        semantic: "4bpp nibble expand: stride=ceil(a4/2); rows=a3; while j<min(a4,a5): n=(j&1)?byte&15:byte>>4; word=n==0?0:(0x8000|(2n<<10)|(2n<<5)|2n); *a7=1 on zero nibble; when a5>a4 skip a5-a4 words per row; returns a6",
        test: "r629jn_5309f0_nibble_expand",
    },
    R629JnFn {
        name: "sub_55EDD0",
        ea: 0x0055_EDD0,
        size: 336,
        sha256: "e7e7af200693dfdf949f9a464ec75412d7ed607bc94d0a9c2bcdb6ba0f315131",
        fnv64: 0x9846_E0D5_F4A3_61F6,
        semantic: "if a1==0 or 9EEB60==0 return 0; 58CF3C(9EEB54,5C5ECC,0x10004,a1,0,2,buf{len=40}); ret==0 -> len=resp[1], 58CF3C(...buf{len=(len+3)&~3}); ret==0 -> 545990('tapiLineCallParams',112,5C3998), msg{0:112,1:1,4:16,5:1,11:3000}; 58BBA0(9EEB60,9EEB74,buf+*(buf+16),*(buf+32),msg); 545B30(msg); ret<0 -> 9EEB88=15,0; else 1",
        test: "r629jn_55edd0_tapi_exchange",
    },
    R629JnFn {
        name: "sub_51F270",
        ea: 0x0051_F270,
        size: 337,
        sha256: "e787b3c42716d3de057edfc175c92ded54846510670c7b05a137306203c295f1",
        fnv64: 0x3099_E96C_5BD4_F549,
        semantic: "451090/451060/451120 fill v6/v3/v7 from 7C4B80/7C4CE0; idx=(v3[2]==-1?v6[13]:v3[2]); 451150(7C4CE0,idx,v5); r=453090(v5); r==0 -> 520B90(a1); r==1 -> 51F800(a1); r==2 -> 452DA0(v3,idx,v8,-1); for i<741404[0]: obj=4A5850(0,i,0,0); out[i]=v8[*(*(obj+0x218)+0x68)]; 51F3D0(a1,out); else return r",
        test: "r629jn_51f270_mode_dispatch",
    },
    R629JnFn {
        name: "sub_4435C0",
        ea: 0x0044_35C0,
        size: 338,
        sha256: "f248ae5b40b0180a7cb15df4fb8d0047f78f21674f613a54b19e89d8ebeb718b",
        fnv64: 0x37F5_A5FD_2279_FF68,
        semantic: "if a1==0 return; zero 7 dwords 661A30..48; for 7 names CE_ENGINETUNE,CE_BRAKEBAL,CE_STEERINGSPD,CE_BGRRATS,CE_SUSPENSION,CE_AERODYN,CE_TIRES: h=47EE80(a1,name); if h!=0: [slot]=f32(4BC7E0(a1,h))",
        test: "r629jn_4435c0_tunable_table",
    },
    R629JnFn {
        name: "sub_574140",
        ea: 0x0057_4140,
        size: 338,
        sha256: "b10bb55e7d7a9afeadce015983d6ecae1694c51782859679a47edb157feb1e62",
        fnv64: 0xD7DE_028F_7597_AEBE,
        semantic: "a1==255 -> 551130(a2,5 outs) then 56A940(a3,v11,v14,v12,v13,v15,a2); a1==0 return; else 9E7FDC(a1), rec=9E7FF4(); if rec: a3+32=rec0,+40=rec1,+4=rec3,+8=rec4, bpp=+28={2:8,3/11:15,4:16,5:24,6:32,else:16}; 9E7FFC(rec); 9E7FDC(0); eff=bpp==15?16:bpp; +0=0x57494E44,+12/+16=0,+20=+4,+24=+8,+30=a1,+29=56AD10(bpp),+52=a2,+44=56AE10(0,+40,+8,0),+48=56AE10(0,eff,+4,3)",
        test: "r629jn_574140_wind_record",
    },
    R629JnFn {
        name: "sub_570380",
        ea: 0x0057_0380,
        size: 339,
        sha256: "c7762a33fd0880bc5a42934158fd74e71fe0b93ce92d19581f4d72b5e8558373",
        fnv64: 0xDDB6_1AA0_7766_1086,
        semantic: "strtol-like(a1=text,a2=endptr,ecx=flag,ebx=base): skip IsTable[c+1]&2 blanks; sign; base 0 detects 0x->16,0->8,else 10; explicit 2..36 else errno 13, return 0; base 16 allows 0x; digit 0-9/a-z->10..35/other 37; err if v>5C75A4[base] or wrap; endptr=a1 when no digits; flag==1 requires v<0x80000000 or (v==0x80000000 && '-'); overflow/range -> errno 14, flag? (sign?'-':0x80000000:0x7FFFFFFF):-1; else sign applied",
        test: "r629jn_570380_strtol",
    },
    R629JnFn {
        name: "sub_561558",
        ea: 0x0056_1558,
        size: 340,
        sha256: "6585ae9d670705f138ecad52cff93f7396429cb2b0ea50489327eeab4338288d",
        fnv64: 0x7F42_8E0D_A56C_00E0,
        semantic: "scanf spec: dst+22=0x20, +4=0; s=5616AC(); if *s=='*': +4=next vararg, if <0 negate and +30|=8; else width=digits; +8=-1; if '.': +8=0; then '*' -> +8=next vararg (if <0 -> -1); else precision=digits; if +8!=-1 +22=0x20; suffix: 'N' +30|=0x40, 'F' +30|=0x80, 'h' +30|=0x10, 'l'/'w' +30|=0x20, 'I64' or 'L' +31|=1; returns pointer",
        test: "r629jn_561558_scanf_spec",
    },
    R629JnFn {
        name: "sub_49C900",
        ea: 0x0049_C900,
        size: 341,
        sha256: "5c5d3cc0eeda2ddb210fb496d6afbbeb76c7a498db6aee3d58386882f4135a2c",
        fnv64: 0x92E8_1EBC_FEC9_F096,
        semantic: "if (72B4D4&0x7FFFFFFF)!=0 && 476BF0(7C4B80,this)>=72B570: if 72B44C&&72B448: 72B580=1,72B4D4=0,547C8C(72B464,16),547C8C(72B474,64),r=4ED750(72B448), if r: 450CB0(72B450,r,?,72B44C),545B30(r); else 547C8C x2 + 451320(72B450); 72B4F4+=72B570; 451320(72B450); 476B80(7C4B80,?,-72B570); 5057A0(); 49C440(); always 49C670(7C4B40,&72B4B4,&72B574,&72B570,&72B578,&72B57C); 49C730(this); return 2",
        test: "r629jn_49c900_gate",
    },
    R629JnFn {
        name: "sub_52FF20",
        ea: 0x0052_FF20,
        size: 341,
        sha256: "98d2d41be1385ec980675711f76576fd2c09f2bb0dab666298de397bf5538210",
        fnv64: 0x91A6_E304_7882_9DE1,
        semantic: "range dispatch: 2394..2414->487990(id); 2582..2632->676190+256*(id-2582); 2482..2581->68ABE0+40*(id-2482); 2633..2638->682528+128*(id-2633); 2415..2464->4738B0(id-2415)? (472EA0(id-2415)? 530080(0x406):530080(0x407)):472590(id-2415); 2465..2481->479F80(id-2465); 2639..2649->5B6050[id]; else 5A956B",
        test: "r629jn_52ff20_range_dispatch",
    },
    R629JnFn {
        name: "sub_5448E0",
        ea: 0x0054_48E0,
        size: 341,
        sha256: "e122da2fa3bf1e49ec108a79d72519767b2269ccb2daa7728165816343fe77de",
        fnv64: 0x1023_E14F_EA4E_77E9,
        semantic: "if a1[0]==0 && 8B1BCC!=0: [660F70[a1[1]]?542AF0(a1)]; 43C610(a1[1])->+248->542D90->542C90->v10; 7C3D44==1 v10/=2; ==2 v10=trunc/4; 542FF0(a1,v10); v10=v10*8B1BAC/100; 539F30(a1); 8B1BCC==1: 542F50(a1[1]), if v10 544280(a1,v10,&v8,&v6), 542EF0(v8,a1[1]); elif ==2&&v10: 543BA0(a1,v10,&v6); 539F80(a1); *a2=qword v6 (init 829058); return a2",
        test: "r629jn_5448e0_budget",
    },
    R629JnFn {
        name: "sub_569E90",
        ea: 0x0056_9E90,
        size: 341,
        sha256: "a8dd391c1c9bf2a2e39d6b604ea86c6608c09c579be3460828b7a98d321edd16",
        fnv64: 0x2B25_E0E4_AD0A_4487,
        semantic: "width=(byte[a1+16]&0x20)?2:1; if flag&1 read src ptr (flag&4: +8 bytes else +4); skip blanks via 5699A0/IsTable; if flag&2: i=0,goto end; else old=[a1+12]; [a1+12]=old-1; if old!=0 repeat: i++, write byte or wide mbtowc (A12690!=0 && A126A1[v9]&1 -> read 2nd char); c=56A898(); stop c==-1 or whitespace (unget); if flag&1&&i>0 write NUL byte/word; return i",
        test: "r629jn_569e90_stream_width",
    },
];

pub const R629JN_TOTAL_BYTES: u32 = 4064;
/// Bytes common to 7/7 dumps outside the two-byte rel32 site of sub_5448E0.
pub const R629JN_5448E0_STABLE_BYTES: u32 = 339;
pub const R629JN_5448E0_DIFF_OFFSETS: [u32; 2] = [248, 249];
pub const R629JN_5448E0_CALL_SITE: u32 = 0x0054_49D5;
pub const R629JN_5448E0_TRAMPOLINE_TARGETS: [u32; 7] = [
    0x02A7_0000,
    0x06D9_0000,
    0x0BBC_0000,
    0x0796_0000,
    0x0BBB_0000,
    0x0709_0000,
    0x06E3_0000,
];
/// First 7 stable bytes of each per-process trampoline: pushfd, pushad, push [esp+0x1c],
/// call opcode.  The following rel32 differs per process because it enters the hook.
pub const R629JN_5448E0_TRAMPOLINE_HEAD: [u8; 7] = [0x9C, 0x60, 0xFF, 0x74, 0x24, 0x1C, 0xE8];

// ---------------------------------------------------------------------------
// Dump observations (kit.load() / ranges-mapped reads; order = R629JN_DUMPS)
// ---------------------------------------------------------------------------

pub struct R629JnU32Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R629JN_U32_OBS: &[R629JnU32Obs] = &[
    R629JnU32Obs {
        label: "455600.9E7FEC",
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
    R629JnU32Obs {
        label: "455600.9E8014",
        ea: 0x009E_8014,
        vals: [
            0x7122_12E0,
            0x7347_12E0,
            0x7347_12E0,
            0x7347_12E0,
            0x7347_12E0,
            0x7319_12E0,
            0x7319_12E0,
        ],
    },
    R629JnU32Obs {
        label: "55EDD0.9EEB60",
        ea: 0x009E_EB60,
        vals: [0; 7],
    },
    R629JnU32Obs {
        label: "55EDD0.9EEB54",
        ea: 0x009E_EB54,
        vals: [0; 7],
    },
    R629JnU32Obs {
        label: "55EDD0.5C5ECC",
        ea: 0x005C_5ECC,
        vals: [0xFFFF_FFFF; 7],
    },
    R629JnU32Obs {
        label: "55EDD0.5C3998",
        ea: 0x005C_3998,
        vals: [0; 7],
    },
    R629JnU32Obs {
        label: "55EDD0.9EEB74",
        ea: 0x009E_EB74,
        vals: [0; 7],
    },
    R629JnU32Obs {
        label: "55EDD0.9EEB88",
        ea: 0x009E_EB88,
        vals: [0; 7],
    },
    R629JnU32Obs {
        label: "51F270.741404",
        ea: 0x0074_1404,
        vals: [0; 7],
    },
    R629JnU32Obs {
        label: "51F270.7C4B80",
        ea: 0x007C_4B80,
        vals: [1; 7],
    },
    R629JnU32Obs {
        label: "51F270.7C4CE0",
        ea: 0x007C_4CE0,
        vals: [1; 7],
    },
    R629JnU32Obs {
        label: "574140.9E7FDC",
        ea: 0x009E_7FDC,
        vals: [
            0x7129_1CB0,
            0x734E_2420,
            0x734E_2420,
            0x734E_2420,
            0x734E_2420,
            0x7320_1A20,
            0x7320_1A20,
        ],
    },
    R629JnU32Obs {
        label: "574140.9E7FF4",
        ea: 0x009E_7FF4,
        vals: [
            0x7129_16E0,
            0x734E_1E40,
            0x734E_1E40,
            0x734E_1E40,
            0x734E_1E40,
            0x7320_1450,
            0x7320_1450,
        ],
    },
    R629JnU32Obs {
        label: "574140.9E7FFC",
        ea: 0x009E_7FFC,
        vals: [
            0x7129_1C40,
            0x734E_23B0,
            0x734E_23B0,
            0x734E_23B0,
            0x734E_23B0,
            0x7320_19B0,
            0x7320_19B0,
        ],
    },
    R629JnU32Obs {
        label: "569E90.A12690",
        ea: 0x00A1_2690,
        vals: [1; 7],
    },
    R629JnU32Obs {
        label: "49C900.72B4D4",
        ea: 0x0072_B4D4,
        vals: [0; 7],
    },
    R629JnU32Obs {
        label: "49C900.72B570",
        ea: 0x0072_B570,
        vals: [0; 7],
    },
    R629JnU32Obs {
        label: "49C900.72B44C",
        ea: 0x0072_B44C,
        vals: [0; 7],
    },
    R629JnU32Obs {
        label: "49C900.72B448",
        ea: 0x0072_B448,
        vals: [0; 7],
    },
    R629JnU32Obs {
        label: "49C900.72B580",
        ea: 0x0072_B580,
        vals: [0; 7],
    },
    R629JnU32Obs {
        label: "49C900.72B4F4",
        ea: 0x0072_B4F4,
        vals: [0; 7],
    },
    R629JnU32Obs {
        label: "49C900.72B450",
        ea: 0x0072_B450,
        vals: [0; 7],
    },
    R629JnU32Obs {
        label: "49C900.7C4B80",
        ea: 0x007C_4B80,
        vals: [1; 7],
    },
    R629JnU32Obs {
        label: "49C900.7C4B40",
        ea: 0x007C_4B40,
        vals: [10; 7],
    },
    R629JnU32Obs {
        label: "5448E0.8B1BCC",
        ea: 0x008B_1BCC,
        vals: [0; 7],
    },
    R629JnU32Obs {
        label: "5448E0.8B1BAC",
        ea: 0x008B_1BAC,
        vals: [100, 100, 100, 100, 100, 0, 100],
    },
    R629JnU32Obs {
        label: "5448E0.7C3D44",
        ea: 0x007C_3D44,
        vals: [0; 7],
    },
    R629JnU32Obs {
        label: "5448E0.829058.lo",
        ea: 0x0082_9058,
        vals: [0; 7],
    },
    R629JnU32Obs {
        label: "5448E0.829058.hi",
        ea: 0x0082_905C,
        vals: [0; 7],
    },
    R629JnU32Obs {
        label: "5448E0.660F70",
        ea: 0x0066_0F70,
        vals: [0; 7],
    },
];

/// sub_4435C0: seven cleared float slots (bits), all zero in 7/7 dumps.
pub const R629JN_4435C0_TUNE_BITS: [[u32; 7]; 7] = [[0; 7]; 7];
/// sub_4435C0: the seven key names read from the dump (no trailing NUL shown).
pub const R629JN_4435C0_NAMES: [&[u8]; 7] = [
    b"CE_ENGINETUNE",
    b"CE_BRAKEBAL",
    b"CE_STEERINGSPD",
    b"CE_BGRRATS",
    b"CE_SUSPENSION",
    b"CE_AERODYN",
    b"CE_TIRES",
];
pub const R629JN_4435C0_NAME_EAS: [u32; 7] = [
    0x0059_2E6F,
    0x0059_2E7D,
    0x0059_2E89,
    0x0059_2E98,
    0x0059_2EA3,
    0x0059_2EB1,
    0x0059_2EBC,
];
pub const R629JN_4435C0_SLOTS: [u32; 7] = [
    0x0066_1A30,
    0x0066_1A34,
    0x0066_1A38,
    0x0066_1A3C,
    0x0066_1A40,
    0x0066_1A44,
    0x0066_1A48,
];

/// sub_55EDD0: name passed to 545990, read at 0x5AA974 from the dump.
pub const R629JN_55EDD0_NAME: &[u8] = b"tapiLineCallParams";
pub const R629JN_55EDD0_NAME_EA: u32 = 0x005A_A974;

/// sub_570380: the base -> ULONG_MAX/base table at 0x5C75A4 (same in 7/7 dumps).
pub const R629JN_570380_TABLE_5C75A4: [u32; 38] = [
    220, 252, 2147483647, 1431655765, 1073741823, 858993459, 715827882, 613566756, 536870911,
    477218588, 429496729, 390451572, 357913941, 330382099, 306783378, 286331153, 268435455,
    252645135, 238609294, 226050910, 214748364, 204522252, 195225786, 186737708, 178956970,
    171798691, 165191049, 159072862, 153391689, 148102320, 143165576, 138547332, 134217727,
    130150524, 126322567, 122713351, 119304647, 1,
];
/// IsTable at 0x5C4180: the only entries with bit 2 set are 0x0A..=0x0E and 0x21,
/// i.e. IsTable[c+1]&2 is true for c in {09,0A,0B,0C,0D,20}.
pub const R629JN_5C4180_WS_INDEX: [u8; 6] = [0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x21];
pub const R629JN_5C4180_WS_BYTE: [u8; 6] = [1, 3, 3, 3, 3, 1];

/// sub_52FF20: dword_5B6050[2639..2650] as observed (same in 7/7 dumps).
pub const R629JN_52FF20_TABLE_5B6050: [u32; 11] = [
    0x0059_7DE3,
    0x0059_7DE5,
    0x0059_7DE7,
    0x0059_7DE9,
    0x0059_7DEB,
    0x0059_7DED,
    0x0059_7DEF,
    0x0059_7DF1,
    0x0059_7DF3,
    0x0059_7DF5,
    0x0059_7DF7,
];
/// First dword of the three computed table bases is zero in 7/7 dumps.
pub const R629JN_52FF20_HEAD_676190: [u32; 7] = [0; 7];
pub const R629JN_52FF20_HEAD_68ABE0: [u32; 7] = [0; 7];
pub const R629JN_52FF20_HEAD_682528: [u32; 7] = [0; 7];
/// Bytes at the default-return pointer 0x5A956B ("\0eng\0ger\0fre\0spa..." region).
pub const R629JN_52FF20_DEFAULT_5A956B: [u8; 8] = [0x00, 0x65, 0x6E, 0x67, 0x00, 0x67, 0x65, 0x72];

/// sub_569E90: A12690!=0 in 7/7; A126A1[0x81..=0xFE]==1 (126 bytes), all others 0.
pub const R629JN_569E90_A12690: u32 = 1;
pub const R629JN_569E90_A126A1_LEAD_LO: u8 = 0x81;
pub const R629JN_569E90_A126A1_LEAD_HI: u8 = 0xFE;
pub const R629JN_569E90_A126A1_LEAD_COUNT: u32 = 126;

// ---------------------------------------------------------------------------
// Const tables per target (from the disassembly immediates)
// ---------------------------------------------------------------------------

// sub_455600
pub const R629JN_455600_FLAG_OFF: u32 = 0x14; // 20
                                              // sub_5309F0
pub const R629JN_5309F0_NIBBLE_MASK: u8 = 0x0F;
// sub_55EDD0
pub const R629JN_55EDD0_HEADER_LEN: u32 = 40;
pub const R629JN_55EDD0_IOCTL: u32 = 0x0001_0004; // 65540
pub const R629JN_55EDD0_MSG_LEN: u32 = 112; // 0x70
pub const R629JN_55EDD0_MSG_WORDS: [u32; 5] = [112, 1, 16, 1, 3000];
pub const R629JN_55EDD0_ERR: u32 = 15;
// sub_51F270
pub const R629JN_51F270_OBJ_FIELD: u32 = 0x218;
pub const R629JN_51F270_INDEX_FIELD: u32 = 0x68;
// sub_4435C0
pub const R629JN_4435C0_COUNT: u32 = 7;
// sub_574140
pub const R629JN_574140_MAGIC: u32 = 0x5749_4E44;
pub const R629JN_574140_KIND_255: u32 = 255;
pub const R629JN_574140_V4_KIND: u32 = 2; // switch key at record +8
pub const R629JN_574140_FIELD_248: u32 = 0xF8;
// sub_570380
pub const R629JN_570380_EINVAL: u32 = 13;
pub const R629JN_570380_ERANGE: u32 = 14;
// sub_561558
pub const R629JN_561558_SIZE22_INIT: u8 = 0x20;
pub const R629JN_561558_FLAG_NEG_WIDTH: u8 = 0x08;
pub const R629JN_561558_FLAG_N: u8 = 0x40;
pub const R629JN_561558_FLAG_F: u8 = 0x80;
pub const R629JN_561558_FLAG_H: u8 = 0x10;
pub const R629JN_561558_FLAG_LW: u8 = 0x20;
pub const R629JN_561558_FLAG_I64: u8 = 0x01;
// sub_49C900
pub const R629JN_49C900_SIGN_MASK: u32 = 0x7FFF_FFFF;
pub const R629JN_49C900_ARG_16: u32 = 0x10;
pub const R629JN_49C900_ARG_64: u32 = 0x40;
pub const R629JN_49C900_RET: u32 = 2;
// sub_52FF20
pub const R629JN_52FF20_BASE_676190: u32 = 0x0067_6190;
pub const R629JN_52FF20_BASE_68ABE0: u32 = 0x0068_ABE0;
pub const R629JN_52FF20_BASE_682528: u32 = 0x0068_2528;
pub const R629JN_52FF20_DEFAULT: u32 = 0x005A_956B;
pub const R629JN_52FF20_COND_406: u32 = 0x406;
pub const R629JN_52FF20_COND_407: u32 = 0x407;
// sub_5448E0
pub const R629JN_5448E0_PCT: i32 = 100;
pub const R629JN_5448E0_MODE_HALF: u32 = 1;
pub const R629JN_5448E0_MODE_QUARTER: u32 = 2;
// sub_569E90
pub const R629JN_569E90_OBJ_FIELD: u32 = 0x10; // flags byte
pub const R629JN_569E90_COUNT_FIELD: u32 = 0x0C; // remaining count
pub const R629JN_569E90_WIDTH_WIDE_BIT: u8 = 0x20;
pub const R629JN_569E90_SRC_64BIT_BIT: u8 = 0x04;
pub const R629JN_569E90_SRC_32BIT_BIT: u8 = 0x08;

// ---------------------------------------------------------------------------
// Minimal executable models
// ---------------------------------------------------------------------------

// --- sub_455600 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum R629Jn455Out {
    Value(u16),
    Call(&'static str),
}

/// Byte@0x14 of a1/a2/a3/a4 are the four flags; `calls` records the pruned head
/// dispatches in order.
fn r629jn_455600_model(
    a1: u8,
    a2: u8,
    a3: u8,
    a4: u8,
    calls: &mut Vec<&'static str>,
) -> R629Jn455Out {
    let v6 = a1;
    let v7 = a2;
    let v8 = a4;
    let v9 = a3;
    let low = v8 & v7 & v6;
    let mut result = u16::from(low) | (u16::from(low & v9) << 8);
    if low & v9 == 0 {
        if (v8 | v7 | v6 | v9) != 0 {
            if (v7 & v6 & v8) == 0 {
                if (v7 | v6 | v8) != 0 {
                    calls.push("456C00(a1,a2,a4)");
                } else {
                    calls.push("9E8014(a1,a2,a4)");
                }
            }
            let low2 = v8 & v6;
            let high2 = low2 & v9;
            result = u16::from(low2) | (u16::from(high2) << 8);
            if high2 == 0 {
                if (v8 | v6 | v9) != 0 {
                    calls.push("456C00(a1,a4,a3)");
                    return R629Jn455Out::Call("456C00(a1,a4,a3)");
                }
                calls.push("9E8014(a1,a4,a3)");
                return R629Jn455Out::Call("9E8014(a1,a4,a3)");
            }
        } else {
            calls.push("9E7FEC(a1,a2,a4,a3)");
            return R629Jn455Out::Call("9E7FEC(a1,a2,a4,a3)");
        }
    }
    R629Jn455Out::Value(result)
}

// --- sub_5309F0 -----------------------------------------------------------

fn r629jn_5309f0_word(n: u8) -> u16 {
    if n == 0 {
        return 0;
    }
    let t = u16::from(n) << 1;
    0x8000 | (t << 10) | (t << 5) | t
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct R629Jn5309Res {
    words: Vec<u16>,
    advance_words: u32,
    zero_flag: u32,
}

fn r629jn_5309f0_model(
    src: &[u8],
    rows: u32,
    cols: u32,
    out_cols: u32,
    ret_val: u32,
) -> (R629Jn5309Res, u32) {
    let stride = (cols + (cols & 1)) / 2;
    let mut out = R629Jn5309Res::default();
    for i in 0..rows {
        let base = (i * stride) as usize;
        let lim = cols.min(out_cols);
        for j in 0..lim {
            let b = src[base + (j / 2) as usize];
            let n = if j & 1 != 0 { b & 0x0F } else { b >> 4 };
            if n == 0 {
                out.zero_flag = 1;
            }
            out.words.push(r629jn_5309f0_word(n));
        }
        // when out_cols > cols the pointer is advanced without any store.
        out.advance_words = out.advance_words.wrapping_add(out_cols);
    }
    (out, ret_val)
}

// --- sub_55EDD0 -----------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct R629Jn55Trace {
    events: Vec<&'static str>,
    stage1_len: u32,
    stage2_declared: u32,
    stage2_len: u32,
    msg_size: u32,
    msg_fields: [u32; 4], // offsets 4, 16, 20, 44 of the 112-byte message
    err: u32,
}

/// Returns (return value, trace).  `first_ret`/`second_ret`/`send_ret` are the
/// scripted return values of the three network calls.
fn r629jn_55edd0_model(
    a1: u32,
    enabled: bool,
    first_ret: i32,
    resp1: u32,
    second_ret: i32,
    send_ret: i32,
) -> (i32, R629Jn55Trace) {
    let mut t = R629Jn55Trace::default();
    if a1 == 0 {
        return (0, t);
    }
    if !enabled {
        return (0, t);
    }
    t.stage1_len = R629JN_55EDD0_HEADER_LEN;
    t.events.push("58CF3C(40)");
    let mut v7 = first_ret;
    if v7 == 0 {
        t.stage2_declared = resp1;
        t.stage2_len = resp1.wrapping_add(3) & !3;
        t.events.push("58CF3C(size)");
        v7 = second_ret;
        if v7 == 0 {
            t.msg_size = R629JN_55EDD0_MSG_LEN;
            t.msg_fields = [1, 16, 1, 3000];
            t.events.push("545990(112)");
            t.events.push("58BBA0");
            t.events.push("545B30");
            v7 = send_ret;
        }
    }
    if v7 < 0 {
        t.err = R629JN_55EDD0_ERR;
        (0, t)
    } else {
        (1, t)
    }
}

// --- sub_51F270 -----------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
enum R629Jn51Out {
    Call(&'static str),
    Mode2(Vec<u32>),
    Raw(u32),
}

fn r629jn_51f270_idx(v3_2: i32, v6_13: u32) -> u32 {
    if v3_2 == -1 {
        v6_13
    } else {
        v3_2 as u32
    }
}

fn r629jn_51f270_model(r: u32, count: usize, fields: &[usize], v8: &[u32; 9]) -> R629Jn51Out {
    match r {
        0 => R629Jn51Out::Call("520B90"),
        1 => R629Jn51Out::Call("51F800"),
        2 => {
            let mut out = Vec::new();
            for i in 0..count {
                out.push(v8[fields[i]]);
            }
            R629Jn51Out::Mode2(out)
        }
        other => R629Jn51Out::Raw(other),
    }
}

// --- sub_4435C0 -----------------------------------------------------------

fn r629jn_4435c0_model(
    a1_nonzero: bool,
    handles: &[u32; 7],
    parsed: &[f32; 7],
) -> Option<[u32; 7]> {
    if !a1_nonzero {
        return None;
    }
    let mut out = [0u32; 7];
    for i in 0..7 {
        if handles[i] != 0 {
            out[i] = parsed[i].to_bits();
        }
    }
    Some(out)
}

// --- sub_574140 -----------------------------------------------------------

fn r629jn_574140_bpp(rec_kind: u32) -> u8 {
    match rec_kind {
        2 => 8,
        3 | 11 => 15,
        4 => 16,
        5 => 24,
        6 => 32,
        _ => 16,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct R629Jn574Rec {
    f0: u32,
    f1: u32,
    kind: u32,
    f3: u32,
    f4: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct R629Jn574Stage {
    magic: u32,
    bpp: u8,
    eff: u8,
    f4: u32,
    f8: u32,
    f12: u32,
    f16: u32,
    f20: u32,
    f24: u32,
    f29: u8,
    f30: u8,
    f32: u32,
    f40: u32,
    f44: u32,
    f48: u32,
    f52: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum R629Jn574Out {
    None,
    Other(u32),
    Chain([u32; 6]),
    Stage(R629Jn574Stage),
}

/// 551130 writes v11,v13,v12,v14,v15; 56A940 gets (a3,v11,v14,v12,v13,v15,a2).
fn r629jn_574140_chain(outs: [u32; 5], a2: u32) -> [u32; 6] {
    let [v11, v13, v12, v14, v15] = outs;
    [v11, v14, v12, v13, v15, a2]
}

fn r629jn_574140_model(
    kind: u32,
    a2: u32,
    init_bpp: u8,
    rec: Option<R629Jn574Rec>,
    chain_outs: Option<[u32; 5]>,
    ad: &mut impl FnMut(u8) -> u8,
    alloc: &mut impl FnMut(u32, u32, u32, u32) -> u32,
) -> R629Jn574Out {
    if kind == R629JN_574140_KIND_255 {
        return match chain_outs {
            Some(o) => R629Jn574Out::Chain(r629jn_574140_chain(o, a2)),
            None => R629Jn574Out::Other(kind),
        };
    }
    if kind == 0 {
        return R629Jn574Out::None;
    }
    let mut st = R629Jn574Stage::default();
    let mut bpp = init_bpp;
    if let Some(r) = rec {
        st.f32 = r.f0;
        st.f40 = r.f1;
        st.f4 = r.f3;
        st.f8 = r.f4;
        bpp = r629jn_574140_bpp(r.kind);
    }
    let eff = if bpp == 15 { 16 } else { bpp };
    st.magic = R629JN_574140_MAGIC;
    st.f12 = 0;
    st.f16 = 0;
    st.f20 = st.f4;
    st.f24 = st.f8;
    st.bpp = bpp;
    st.eff = eff;
    st.f30 = kind as u8;
    st.f29 = ad(bpp);
    st.f52 = a2;
    st.f44 = alloc(0, st.f40, st.f8, 0);
    st.f48 = alloc(0, u32::from(eff), st.f4, 3);
    R629Jn574Out::Stage(st)
}

// --- sub_570380 -----------------------------------------------------------

fn r629jn_5704f0_digit(c: u8) -> u32 {
    if c.is_ascii_digit() {
        u32::from(c - b'0')
    } else {
        let l = c.to_ascii_lowercase();
        if l.is_ascii_lowercase() {
            u32::from(l - b'a') + 10
        } else {
            37
        }
    }
}

fn r629jn_570380_isspace(c: u8) -> bool {
    matches!(c, 0x09..=0x0D | 0x20)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct R629Jn570Res {
    value: u32,
    end: usize,
    errno: u32,
}

fn r629jn_570380_model(s: &[u8], base_in: u32, flag: u32) -> R629Jn570Res {
    let byte = |i: usize| -> u8 { s.get(i).copied().unwrap_or(0) };
    let n = s.len();
    let mut i = 0usize;
    while i < n && r629jn_570380_isspace(byte(i)) {
        i += 1;
    }
    let sign = byte(i);
    if sign == b'+' || sign == b'-' {
        i += 1;
    }
    let base: u32;
    if base_in == 0 {
        if byte(i) == b'0' && (byte(i + 1) == b'x' || byte(i + 1) == b'X') {
            base = 16;
            i += 2;
        } else if byte(i) == b'0' {
            base = 8;
        } else {
            base = 10;
        }
    } else {
        if !(2..=36).contains(&base_in) {
            return R629Jn570Res {
                value: 0,
                end: 0,
                errno: R629JN_570380_EINVAL,
            };
        }
        base = base_in;
        if base == 16 && byte(i) == b'0' && (byte(i + 1) == b'x' || byte(i + 1) == b'X') {
            i += 2;
        }
    }
    let digits_start = i;
    let mut v: u32 = 0;
    let mut err = false;
    loop {
        let d = r629jn_5704f0_digit(byte(i));
        if d >= base {
            break;
        }
        if v > R629JN_570380_TABLE_5C75A4[base as usize] {
            err = true;
        }
        let old = v;
        v = v.wrapping_mul(base).wrapping_add(d);
        if v < old {
            err = true;
        }
        i += 1;
    }
    let end = if i == digits_start { 0 } else { i };
    let range_bad = flag == 1 && !(v < 0x8000_0000 || (v == 0x8000_0000 && sign == b'-'));
    if err || range_bad {
        let value = if flag == 0 {
            0xFFFF_FFFF
        } else if sign == b'-' {
            0x8000_0000
        } else {
            0x7FFF_FFFF
        };
        return R629Jn570Res {
            value,
            end,
            errno: R629JN_570380_ERANGE,
        };
    }
    R629Jn570Res {
        value: if sign == b'-' { v.wrapping_neg() } else { v },
        end,
        errno: 0,
    }
}

// --- sub_561558 -----------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
struct R629Jn561Fmt {
    size22: u8,
    width: i32,
    prec: i32,
    f30: u8,
    f31: u8,
    end: usize,
    used_args: usize,
}

fn r629jn_561558_model(input: &[u8], args: &[i32]) -> R629Jn561Fmt {
    let byte = |i: usize| -> u8 { input.get(i).copied().unwrap_or(0) };
    let mut fmt = R629Jn561Fmt {
        size22: R629JN_561558_SIZE22_INIT,
        width: 0,
        prec: -1,
        f30: 0,
        f31: 0,
        end: 0,
        used_args: 0,
    };
    let mut i = 0usize;
    let mut k = 0usize;
    if byte(i) == b'*' {
        let v = args[k];
        k += 1;
        fmt.width = v;
        if v < 0 {
            fmt.width = v.wrapping_neg();
            fmt.f30 |= R629JN_561558_FLAG_NEG_WIDTH;
        }
        i += 1;
    } else {
        while byte(i).is_ascii_digit() {
            fmt.width = fmt
                .width
                .wrapping_mul(10)
                .wrapping_add(i32::from(byte(i) - b'0'));
            i += 1;
        }
    }
    fmt.prec = -1;
    if byte(i) == b'.' {
        fmt.prec = 0;
        i += 1;
        if byte(i) == b'*' {
            let v = args[k];
            k += 1;
            fmt.prec = if v < 0 { -1 } else { v };
            i += 1;
        } else {
            while byte(i).is_ascii_digit() {
                fmt.prec = fmt
                    .prec
                    .wrapping_mul(10)
                    .wrapping_add(i32::from(byte(i) - b'0'));
                i += 1;
            }
        }
        if fmt.prec != -1 {
            fmt.size22 = R629JN_561558_SIZE22_INIT;
        }
    }
    let c = byte(i);
    if c >= 0x4E {
        if c == 0x4E {
            fmt.f30 |= R629JN_561558_FLAG_N;
            i += 1;
        } else if c >= 0x6C {
            if c == 0x6C || c == 0x77 {
                fmt.f30 |= R629JN_561558_FLAG_LW;
                i += 1;
            }
        } else if c == 0x68 {
            fmt.f30 |= R629JN_561558_FLAG_H;
            i += 1;
        }
    } else if c < 0x49 {
        if c == 0x46 {
            fmt.f30 |= R629JN_561558_FLAG_F;
            i += 1;
        }
    } else if c == 0x49 {
        if byte(i + 1) == b'6' && byte(i + 2) == b'4' {
            fmt.f31 |= R629JN_561558_FLAG_I64;
            i += 3;
        }
    } else if c == 0x4C {
        fmt.f31 |= R629JN_561558_FLAG_I64;
        i += 1;
    }
    fmt.end = i;
    fmt.used_args = k;
    fmt
}

// --- sub_49C900 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct R629Jn49State {
    g4d4: u32,
    threshold: f32,
    g44c: u32,
    g448: u32,
    g580: u32,
    g4f4: f32,
}

#[derive(Clone, Debug, PartialEq)]
struct R629Jn49Trace {
    events: Vec<&'static str>,
    accum: f32,
    neg_threshold: f32,
    ret: u32,
    g580: u32,
    g4d4: u32,
}

fn r629jn_49c900_model(s: &mut R629Jn49State, cmp_ge: bool, restart_ok: bool) -> R629Jn49Trace {
    let mut ev: Vec<&'static str> = Vec::new();
    if (s.g4d4 & R629JN_49C900_SIGN_MASK) != 0 && cmp_ge {
        if s.g44c != 0 && s.g448 != 0 {
            s.g580 = 1;
            s.g4d4 = 0;
            ev.push("547C8C(72B464,16)");
            ev.push("547C8C(72B474,64)");
            ev.push("4ED750(72B448)");
            if restart_ok {
                ev.push("450CB0(72B450,r,72B44C)");
                ev.push("545B30(r)");
            }
        } else {
            ev.push("547C8C(72B464,16)");
            ev.push("547C8C(72B474,64)");
            ev.push("451320(72B450)");
        }
        s.g4f4 += s.threshold;
        ev.push("451320(72B450)");
        ev.push("476B80(7C4B80,?,-72B570)");
        ev.push("5057A0()");
        ev.push("49C440()");
    }
    ev.push("49C670(7C4B40,72B4B4,72B574,72B570,72B578,72B57C)");
    ev.push("49C730(this)");
    R629Jn49Trace {
        events: ev,
        accum: s.g4f4,
        neg_threshold: -s.threshold,
        ret: R629JN_49C900_RET,
        g580: s.g580,
        g4d4: s.g4d4,
    }
}

// --- sub_52FF20 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum R629Jn52Out {
    Helper(&'static str, u32),
    Addr(u32),
}

fn r629jn_52ff20_model(id: i32, gate_ok: bool, inner_nonzero: bool) -> R629Jn52Out {
    if (2394..=2414).contains(&id) {
        R629Jn52Out::Helper("487990", id as u32)
    } else if (2582..=2632).contains(&id) {
        R629Jn52Out::Addr(
            R629JN_52FF20_BASE_676190.wrapping_add(256u32.wrapping_mul((id - 2582) as u32)),
        )
    } else if (2482..=2581).contains(&id) {
        R629Jn52Out::Addr(
            R629JN_52FF20_BASE_68ABE0.wrapping_add(40u32.wrapping_mul((id - 2482) as u32)),
        )
    } else if (2633..=2638).contains(&id) {
        R629Jn52Out::Addr(
            R629JN_52FF20_BASE_682528.wrapping_add(128u32.wrapping_mul((id - 2633) as u32)),
        )
    } else if (2415..=2464).contains(&id) {
        let arg = (id - 2415) as u32;
        if !gate_ok {
            R629Jn52Out::Helper("472590", arg)
        } else if inner_nonzero {
            R629Jn52Out::Helper("530080", R629JN_52FF20_COND_406)
        } else {
            R629Jn52Out::Helper("530080", R629JN_52FF20_COND_407)
        }
    } else if (2465..=2481).contains(&id) {
        R629Jn52Out::Helper("479F80", (id - 2465) as u32)
    } else if (2639..=2649).contains(&id) {
        R629Jn52Out::Addr(R629JN_52FF20_TABLE_5B6050[(id - 2639) as usize])
    } else {
        R629Jn52Out::Addr(R629JN_52FF20_DEFAULT)
    }
}

// --- sub_5448E0 -----------------------------------------------------------

#[derive(Clone, Debug, Default)]
struct R629Jn544Input {
    f0: u32,
    f1: u32,
    count: u32,
    mode: u32,
    pct: u32,
    table_nonzero: bool,
    raw_budget: i32,
    qword: u64,
    written_qword: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
struct R629Jn544Trace {
    events: Vec<&'static str>,
    budget: i32,
    out_qword: u64,
    called_write: bool,
}

fn r629jn_5448e0_model(i: &R629Jn544Input) -> R629Jn544Trace {
    let mut ev: Vec<&'static str> = Vec::new();
    let mut v10: i32 = 0;
    let mut v6 = i.qword;
    let mut called_write = false;
    if i.f0 == 0 && i.count != 0 {
        if i.table_nonzero {
            ev.push("542AF0(a1)");
        }
        ev.push("43C610(a1[1])");
        ev.push("542D90(+248)");
        ev.push("542C90");
        let mut b = i.raw_budget;
        if i.mode == R629JN_5448E0_MODE_HALF {
            b /= 2;
        }
        if i.mode == R629JN_5448E0_MODE_QUARTER {
            b /= 4;
        }
        v10 = b;
        ev.push("542FF0(a1,v10)");
        v10 = b.wrapping_mul(i.pct as i32) / R629JN_5448E0_PCT;
        ev.push("539F30(a1)");
        if i.count == 1 {
            ev.push("542F50(a1[1])");
            if v10 != 0 {
                ev.push("544280(a1,v10,&v8,&v6)");
                called_write = true;
                v6 = i.written_qword;
            }
            ev.push("542EF0(v8,a1[1])");
        } else if i.count == 2 && v10 != 0 {
            ev.push("543BA0(a1,v10,&v6)");
            called_write = true;
            v6 = i.written_qword;
        }
        ev.push("539F80(a1)");
    }
    ev.push("copy qword 829058 -> a2");
    R629Jn544Trace {
        events: ev,
        budget: v10,
        out_qword: v6,
        called_write,
    }
}

// --- sub_569E90 -----------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct R629Jn569State {
    flags: u8,
    remaining: u32,
}

#[derive(Clone, Debug, Default)]
struct R629Jn569Stream {
    chars: Vec<i32>,
    pos: usize,
    ungot: Vec<i32>,
}

impl R629Jn569Stream {
    fn new(s: &[u8]) -> Self {
        Self {
            chars: s.iter().map(|&b| i32::from(b)).collect(),
            pos: 0,
            ungot: Vec::new(),
        }
    }

    fn next(&mut self) -> i32 {
        if let Some(c) = self.ungot.pop() {
            return c;
        }
        if self.pos < self.chars.len() {
            let c = self.chars[self.pos];
            self.pos += 1;
            c
        } else {
            -1
        }
    }
}

fn r629jn_569e90_isspace(c: u8) -> bool {
    matches!(c, 0x09..=0x0D | 0x20)
}

fn r629jn_569e90_is_lead(c: u8) -> bool {
    (R629JN_569E90_A126A1_LEAD_LO..=R629JN_569E90_A126A1_LEAD_HI).contains(&c)
}

/// Source pointer slot: with flag&1 the arg block cursor advances 8 bytes when
/// flag&4 is set (64-bit slot) and 4 bytes otherwise; the pointer itself is the
/// dword at the pre-advance cursor in both cases.
fn r629jn_569e90_src_slot(flags: u8) -> Option<(u32, bool)> {
    if flags & 1 == 0 {
        None
    } else if flags & R629JN_569E90_SRC_64BIT_BIT != 0 {
        Some((8, true))
    } else {
        Some((4, false))
    }
}

/// `decode(v14)` is mbtowc: None models a -1 conversion error.
fn r629jn_569e90_model(
    state: &mut R629Jn569State,
    stream: &mut R629Jn569Stream,
    decode: &mut impl FnMut(&[u8; 2]) -> Option<u16>,
) -> (usize, Vec<u8>) {
    let flags = state.flags;
    let width: usize = if flags & R629JN_569E90_WIDTH_WIDE_BIT != 0 {
        2
    } else {
        1
    };
    let mut out: Vec<u8> = Vec::new();
    let mut i: usize = 0;
    let mut v9;
    loop {
        v9 = stream.next();
        if !(v9 >= 0 && r629jn_569e90_isspace(v9 as u8)) {
            break;
        }
        i += 1;
    }
    if flags & 2 != 0 {
        return (0, out);
    }
    let old = state.remaining;
    state.remaining = old.wrapping_sub(1);
    if old != 0 {
        loop {
            i += 1;
            if flags & 1 != 0 {
                if width == 1 {
                    out.push(v9 as u8);
                } else {
                    let mut v14 = [v9 as u8, 0u8];
                    if R629JN_569E90_A12690 != 0 && r629jn_569e90_is_lead(v9 as u8) {
                        v14[1] = stream.next() as u8;
                    }
                    match decode(&v14) {
                        None => return (0, out),
                        Some(w) => {
                            out.push((w & 0xff) as u8);
                            out.push((w >> 8) as u8);
                        }
                    }
                }
            }
            let prev = state.remaining;
            state.remaining = prev.wrapping_sub(1);
            if prev == 0 {
                break;
            }
            let nxt = stream.next();
            if nxt == -1 {
                break;
            }
            if !r629jn_569e90_isspace(nxt as u8) {
                v9 = nxt;
                continue;
            }
            stream.ungot.push(nxt);
            break;
        }
    }
    if flags & 1 != 0 && i > 0 {
        out.push(0);
        if width == 2 {
            out.push(0);
        }
    }
    (i, out)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        R629JN_U32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing obs {}", label))
            .vals
    }

    #[test]
    fn r629jn_code_pins_total() {
        assert_eq!(R629JN_FUNCS.len(), 12);
        let mut total = 0u32;
        let mut stable = 0u32;
        for (i, f) in R629JN_FUNCS.iter().enumerate() {
            assert!(f.size >= 336 && f.size <= 341, "size {}", f.size);
            assert!(f.test.starts_with("r629jn_"));
            assert_eq!(f.sha256.len(), 64);
            assert_eq!(f.sha256, f.sha256.to_ascii_lowercase());
            total += u32::from(f.size);
            if i != 10 {
                stable += u32::from(f.size);
            }
        }
        assert_eq!(total, R629JN_TOTAL_BYTES);
        assert_eq!(R629JN_TOTAL_BYTES, 4064);
        assert_eq!(stable, 4064 - 341);
        assert_eq!(stable, 3723);
        assert_eq!(R629JN_FUNCS[10].name, "sub_5448E0");
        assert_eq!(R629JN_FUNCS[10].size, 341);
        // sub_5448E0: 339/341 bytes stable across 7/7; the two diff bytes are 248,249
        // and the rel32 they sit in targets a per-process trampoline.
        assert_eq!(R629JN_5448E0_STABLE_BYTES, 339);
        assert_eq!(R629JN_5448E0_DIFF_OFFSETS, [248, 249]);
        assert_ne!(
            R629JN_5448E0_TRAMPOLINE_TARGETS[0],
            R629JN_5448E0_TRAMPOLINE_TARGETS[1]
        );
        // every dump has its own trampoline address (all seven differ).
        for i in 0..7 {
            for j in (i + 1)..7 {
                assert_ne!(
                    R629JN_5448E0_TRAMPOLINE_TARGETS[i],
                    R629JN_5448E0_TRAMPOLINE_TARGETS[j]
                );
            }
        }
        // target = call site + 5 + signed rel32; the low 16 bits of rel32 are fixed
        // (0xb626) while the high 16 bits (diff bytes 248,249) vary with the process.
        for t in R629JN_5448E0_TRAMPOLINE_TARGETS {
            let rel = t.wrapping_sub(R629JN_5448E0_CALL_SITE + 5);
            assert_eq!(rel & 0x0000_ffff, 0xb626);
        }
        let rel0 = R629JN_5448E0_TRAMPOLINE_TARGETS[0].wrapping_sub(R629JN_5448E0_CALL_SITE + 5);
        assert_eq!(rel0, 0x0252_b626);
        assert_eq!(R629JN_5448E0_TRAMPOLINE_HEAD[0], 0x9C);
        assert_eq!(R629JN_5448E0_TRAMPOLINE_HEAD[1], 0x60);
        // dump observations used by all tests exist and are 7-wide
        for o in R629JN_U32_OBS {
            assert_eq!(o.vals.len(), 7, "{}", o.label);
        }
    }

    #[test]
    fn r629jn_455600_flag_dispatch() {
        assert_eq!(
            obs("455600.9E7FEC"),
            [
                0x7122_1260,
                0x7347_1260,
                0x7347_1260,
                0x7347_1260,
                0x7347_1260,
                0x7319_1260,
                0x7319_1260
            ]
        );
        assert_eq!(
            obs("455600.9E8014"),
            [
                0x7122_12E0,
                0x7347_12E0,
                0x7347_12E0,
                0x7347_12E0,
                0x7347_12E0,
                0x7319_12E0,
                0x7319_12E0
            ]
        );
        assert_eq!(R629JN_455600_FLAG_OFF, 20);
        // all four flags set -> (hi<<8)|lo with no call
        let mut calls = Vec::new();
        assert_eq!(
            r629jn_455600_model(1, 1, 1, 1, &mut calls),
            R629Jn455Out::Value(0x0101)
        );
        assert!(calls.is_empty());
        // all zero -> 4-arg indirect head
        let mut calls = Vec::new();
        assert_eq!(
            r629jn_455600_model(0, 0, 0, 0, &mut calls),
            R629Jn455Out::Call("9E7FEC(a1,a2,a4,a3)")
        );
        assert_eq!(calls, vec!["9E7FEC(a1,a2,a4,a3)"]);
        // a1&a4 still set but a3 clear: one pruning call, then the second 456C00
        let mut calls = Vec::new();
        assert_eq!(
            r629jn_455600_model(1, 0, 0, 1, &mut calls),
            R629Jn455Out::Call("456C00(a1,a4,a3)")
        );
        assert_eq!(calls, vec!["456C00(a1,a2,a4)", "456C00(a1,a4,a3)"]);
        // a1,a3,a4 set and a2 clear: low2=a1&a4=1 and high2=a1&a4&a3=1 -> Value
        let mut calls = Vec::new();
        assert_eq!(
            r629jn_455600_model(1, 0, 1, 1, &mut calls),
            R629Jn455Out::Value(0x0101)
        );
        assert_eq!(calls, vec!["456C00(a1,a2,a4)"]);
        // a1 clear, a2/a4 set: first 456C00, then low2==0 union nonzero -> second call
        let mut calls = Vec::new();
        assert_eq!(
            r629jn_455600_model(0, 1, 1, 1, &mut calls),
            R629Jn455Out::Call("456C00(a1,a4,a3)")
        );
        assert_eq!(calls, vec!["456C00(a1,a2,a4)", "456C00(a1,a4,a3)"]);
        // only a4 set: the union test fails for the first branch -> indirect tail
        let mut calls = Vec::new();
        assert_eq!(
            r629jn_455600_model(0, 0, 0, 1, &mut calls),
            R629Jn455Out::Call("456C00(a1,a4,a3)")
        );
        assert_eq!(calls, vec!["456C00(a1,a2,a4)", "456C00(a1,a4,a3)"]);
        // only a3 set: 9E8014 first (v7|v6|v8 == 0), then low2==0 -> 456C00 tail
        let mut calls = Vec::new();
        assert_eq!(
            r629jn_455600_model(0, 0, 1, 0, &mut calls),
            R629Jn455Out::Call("456C00(a1,a4,a3)")
        );
        assert_eq!(calls, vec!["9E8014(a1,a2,a4)", "456C00(a1,a4,a3)"]);
        // only a1 set: union non-zero, 456C00 head, then 9E8014 tail
        let mut calls = Vec::new();
        assert_eq!(
            r629jn_455600_model(1, 0, 0, 0, &mut calls),
            R629Jn455Out::Call("456C00(a1,a4,a3)")
        );
        assert_eq!(calls, vec!["456C00(a1,a2,a4)", "456C00(a1,a4,a3)"]);
        // a1,a2,a4 set but a3 clear: (v7&v6&v8)!=0 skips the first pruning call;
        // low2=a1&a4=1, high2=0 -> the second 456C00 tail only.
        let mut calls = Vec::new();
        assert_eq!(
            r629jn_455600_model(1, 1, 0, 1, &mut calls),
            R629Jn455Out::Call("456C00(a1,a4,a3)")
        );
        assert_eq!(calls, vec!["456C00(a1,a4,a3)"]);
        // bytes with more than one bit: low=v6&v7&v8=0x06, high=0x06&v9=0x04 -> early return
        let mut calls = Vec::new();
        let r = r629jn_455600_model(0x06, 0x07, 0x0C, 0x0E, &mut calls);
        assert_eq!(r, R629Jn455Out::Value(0x0406));
        assert!(calls.is_empty());
    }

    #[test]
    fn r629jn_5309f0_nibble_expand() {
        assert_eq!(r629jn_5309f0_word(0), 0);
        assert_eq!(r629jn_5309f0_word(1), 0x8842);
        assert_eq!(r629jn_5309f0_word(2), 0x9084);
        assert_eq!(r629jn_5309f0_word(15), 0xFBDE);
        assert_eq!(r629jn_5309f0_word(0xF), 0xFBDE);
        // cols=2, out_cols=3, rows=2 (the classic stride/advance case)
        let src = [0x12u8, 0x34, 0x56, 0x78];
        let (res, ret) = r629jn_5309f0_model(&src, 2, 2, 3, 0x1234);
        assert_eq!(res.words, vec![0x8842, 0x9084, 0x98C6, 0xA108]);
        assert_eq!(res.advance_words, 6);
        assert_eq!(res.zero_flag, 0);
        assert_eq!(ret, 0x1234);
        // cols=4, out_cols=5, rows=2: 4 words/row then one skipped word per row.
        let (res, _) = r629jn_5309f0_model(&src, 2, 4, 5, 7);
        assert_eq!(
            res.words,
            vec![0x8842, 0x9084, 0x98C6, 0xA108, 0xA94A, 0xB18C, 0xB9CE, 0xC210]
        );
        assert_eq!(res.advance_words, 10);
        assert_eq!(res.zero_flag, 0);
        // a zero nibble sets *a7=1 and stores a zero word, later nibbles continue.
        let (res, _) = r629jn_5309f0_model(&[0x10, 0x00], 1, 2, 2, 0);
        assert_eq!(res.words, vec![0x8842, 0]);
        assert_eq!(res.zero_flag, 1);
        // a7 is advised to be reset before the call: model returns a fresh zero flag.
        let (res, _) = r629jn_5309f0_model(&[0x00], 1, 1, 1, 0);
        assert_eq!(res.words, vec![0]);
        assert_eq!(res.zero_flag, 1);
        assert_eq!(R629JN_5309F0_NIBBLE_MASK, 0x0F);
        // out_cols < cols: only out_cols nibbles are consumed per row; advance 1/row.
        let (res, _) = r629jn_5309f0_model(&[0x12, 0x34, 0x34, 0x78], 2, 4, 1, 0);
        assert_eq!(res.words, vec![0x8842, 0x98C6]);
        assert_eq!(res.advance_words, 2);
    }

    #[test]
    fn r629jn_55edd0_tapi_exchange() {
        assert_eq!(obs("55EDD0.9EEB60"), [0; 7]);
        assert_eq!(obs("55EDD0.9EEB54"), [0; 7]);
        assert_eq!(obs("55EDD0.5C5ECC"), [0xFFFF_FFFF; 7]);
        assert_eq!(obs("55EDD0.5C3998"), [0; 7]);
        assert_eq!(obs("55EDD0.9EEB74"), [0; 7]);
        assert_eq!(obs("55EDD0.9EEB88"), [0; 7]);
        assert_eq!(R629JN_55EDD0_NAME, b"tapiLineCallParams");
        assert_eq!(R629JN_55EDD0_NAME_EA, 0x5A_A974);
        assert_eq!(R629JN_55EDD0_HEADER_LEN, 40);
        assert_eq!(R629JN_55EDD0_IOCTL, 65540);
        // dump state: 9EEB60==0 -> immediate 0, no calls at all
        let (ret, t) = r629jn_55edd0_model(0x1234, false, 0, 0, 0, 0);
        assert_eq!(ret, 0);
        assert!(t.events.is_empty());
        assert_eq!(t.err, 0);
        // a1==0 returns 0 even when the device is enabled
        let (ret, t) = r629jn_55edd0_model(0, true, 0, 0, 0, 0);
        assert_eq!(ret, 0);
        assert!(t.events.is_empty());
        // happy path: 40-byte header, (0x23+3)&~3 == 0x24 second request, 112-byte msg
        let (ret, t) = r629jn_55edd0_model(0xAAAA, true, 0, 0x23, 0, 0);
        assert_eq!(ret, 1);
        assert_eq!(t.err, 0);
        assert_eq!(
            t.events,
            vec![
                "58CF3C(40)",
                "58CF3C(size)",
                "545990(112)",
                "58BBA0",
                "545B30"
            ]
        );
        assert_eq!(t.stage1_len, 40);
        assert_eq!(t.stage2_declared, 0x23);
        assert_eq!(t.stage2_len, 0x24);
        assert_eq!(t.msg_size, 112);
        assert_eq!(t.msg_fields, [1, 16, 1, 3000]);
        // rounding: 0x24 -> 0x24, 0x21 -> 0x24
        let (_, t) = r629jn_55edd0_model(1, true, 0, 0x21, 0, 0);
        assert_eq!(t.stage2_len, 0x24);
        // first send fails: only header send, no second request/message
        let (ret, t) = r629jn_55edd0_model(1, true, 0, 0, 7, 0);
        assert_eq!(ret, 1);
        assert_eq!(t.events, vec!["58CF3C(40)", "58CF3C(size)"]);
        let (ret, t) = r629jn_55edd0_model(1, true, 0, 0, -3, 0);
        assert_eq!(ret, 0);
        assert_eq!(t.err, 15);
        // first send fails hard -> no second stage
        let (ret, t) = r629jn_55edd0_model(1, true, -1, 0, 0, 0);
        assert_eq!(ret, 0);
        assert_eq!(t.err, 15);
        assert_eq!(t.events, vec!["58CF3C(40)"]);
        // final 58BBA0 fails
        let (ret, t) = r629jn_55edd0_model(1, true, 0, 1, 0, -7);
        assert_eq!(ret, 0);
        assert_eq!(t.err, 15);
        assert_eq!(t.events.len(), 5);
    }

    #[test]
    fn r629jn_51f270_mode_dispatch() {
        assert_eq!(obs("51F270.741404"), [0; 7]);
        assert_eq!(obs("51F270.7C4B80"), [1; 7]);
        assert_eq!(obs("51F270.7C4CE0"), [1; 7]);
        assert_eq!(R629JN_51F270_OBJ_FIELD, 0x218);
        assert_eq!(R629JN_51F270_INDEX_FIELD, 0x68);
        // index selector: sentinel -1 falls back to v6[13]
        assert_eq!(r629jn_51f270_idx(-1, 77), 77);
        assert_eq!(r629jn_51f270_idx(5, 77), 5);
        // dump state: 741404==0 so the r==2 record loop would run zero times
        let v8 = [10u32, 11, 12, 13, 14, 15, 16, 17, 18];
        assert_eq!(
            r629jn_51f270_model(2, 0, &[], &v8),
            R629Jn51Out::Mode2(vec![])
        );
        assert_eq!(
            r629jn_51f270_model(0, 0, &[], &v8),
            R629Jn51Out::Call("520B90")
        );
        assert_eq!(
            r629jn_51f270_model(1, 0, &[], &v8),
            R629Jn51Out::Call("51F800")
        );
        assert_eq!(r629jn_51f270_model(3, 0, &[], &v8), R629Jn51Out::Raw(3));
        assert_eq!(
            r629jn_51f270_model(0xFFFF_FFFF, 0, &[], &v8),
            R629Jn51Out::Raw(0xFFFF_FFFF)
        );
        // synthetic r==2 with fields from the 4A5850 object table
        let r = r629jn_51f270_model(2, 3, &[1, 5, 8], &v8);
        assert_eq!(r, R629Jn51Out::Mode2(vec![11, 15, 18]));
        // records are dwords taken from the low half of each qword slot.
        let r = r629jn_51f270_model(2, 1, &[0], &v8);
        assert_eq!(r, R629Jn51Out::Mode2(vec![10]));
    }

    #[test]
    fn r629jn_4435c0_tunable_table() {
        for slot in R629JN_4435C0_TUNE_BITS.iter() {
            assert_eq!(*slot, [0; 7]);
        }
        assert_eq!(R629JN_4435C0_COUNT, 7);
        assert_eq!(R629JN_4435C0_NAMES[0], b"CE_ENGINETUNE");
        assert_eq!(R629JN_4435C0_NAMES[1], b"CE_BRAKEBAL");
        assert_eq!(R629JN_4435C0_NAMES[2], b"CE_STEERINGSPD");
        assert_eq!(R629JN_4435C0_NAMES[3], b"CE_BGRRATS");
        assert_eq!(R629JN_4435C0_NAMES[4], b"CE_SUSPENSION");
        assert_eq!(R629JN_4435C0_NAMES[5], b"CE_AERODYN");
        assert_eq!(R629JN_4435C0_NAMES[6], b"CE_TIRES");
        assert_eq!(R629JN_4435C0_NAME_EAS[0], 0x59_2E6F);
        assert_eq!(R629JN_4435C0_NAME_EAS[6], 0x59_2EBC);
        assert_eq!(R629JN_4435C0_SLOTS[0], 0x66_1A30);
        assert_eq!(R629JN_4435C0_SLOTS[6], 0x66_1A48);
        // a1==0: globals untouched (no clearing happens)
        assert_eq!(r629jn_4435c0_model(false, &[1; 7], &[1.0; 7]), None);
        // dump state: all handles 0 -> all seven slots are zero
        assert_eq!(
            r629jn_4435c0_model(true, &[0; 7], &[1.0; 7]),
            Some([0u32; 7])
        );
        // only non-zero handles are loaded; values are stored as raw float bits
        let handles = [0u32, 2, 0, 0, 5, 0, 0];
        let parsed = [0.0f32, 1.5, 2.0, 3.0, 4.0, -5.0, 6.125];
        let out = r629jn_4435c0_model(true, &handles, &parsed).unwrap();
        assert_eq!(out[0], 0);
        assert_eq!(out[1], 1.5f32.to_bits());
        assert_eq!(out[2], 0);
        assert_eq!(out[3], 0);
        assert_eq!(out[4], 4.0f32.to_bits());
        assert_eq!(out[5], 0);
        assert_eq!(out[6], 0);
        // all handles present -> all seven parsed values land in order
        let out = r629jn_4435c0_model(true, &[1; 7], &parsed).unwrap();
        for i in 0..7 {
            assert_eq!(out[i], parsed[i].to_bits());
        }
    }

    #[test]
    fn r629jn_574140_wind_record() {
        assert_eq!(
            obs("574140.9E7FDC"),
            [
                0x7129_1CB0,
                0x734E_2420,
                0x734E_2420,
                0x734E_2420,
                0x734E_2420,
                0x7320_1A20,
                0x7320_1A20
            ]
        );
        assert_eq!(
            obs("574140.9E7FF4"),
            [
                0x7129_16E0,
                0x734E_1E40,
                0x734E_1E40,
                0x734E_1E40,
                0x734E_1E40,
                0x7320_1450,
                0x7320_1450
            ]
        );
        assert_eq!(
            obs("574140.9E7FFC"),
            [
                0x7129_1C40,
                0x734E_23B0,
                0x734E_23B0,
                0x734E_23B0,
                0x734E_23B0,
                0x7320_19B0,
                0x7320_19B0
            ]
        );
        assert_eq!(R629JN_574140_MAGIC, 1464421956);
        assert_eq!(R629JN_574140_MAGIC, u32::from_le_bytes(*b"DNIW"));
        for (k, want) in [(2u32, 8u8), (3, 15), (11, 15), (4, 16), (5, 24), (6, 32)] {
            assert_eq!(r629jn_574140_bpp(k), want);
        }
        for k in [0u32, 1, 7, 10, 12, 0xFFFF_FFFF] {
            assert_eq!(r629jn_574140_bpp(k), 16);
        }
        // kind 0 returns immediately, kind 255 is the 551130/56A940 chain
        let mut ad = |_b: u8| 0u8;
        let mut alloc = |_a: u32, _b: u32, _c: u32, _d: u32| 0u32;
        assert_eq!(
            r629jn_574140_model(0, 0x11, 3, None, None, &mut ad, &mut alloc),
            R629Jn574Out::None
        );
        assert_eq!(
            r629jn_574140_model(
                255,
                0xDEAD_BEEF,
                3,
                None,
                Some([11, 13, 12, 14, 15]),
                &mut ad,
                &mut alloc
            ),
            R629Jn574Out::Chain([11, 14, 12, 13, 15, 0xDEAD_BEEF])
        );
        // record present: copies rec fields, maps kind -> bpp, calls ad + two allocs
        let rec = R629Jn574Rec {
            f0: 0xA0,
            f1: 0xB0,
            kind: 3,
            f3: 0xC0,
            f4: 0xD0,
        };
        let mut ad_calls = Vec::new();
        let mut ad = |b: u8| {
            ad_calls.push(b);
            b.wrapping_add(1)
        };
        let mut allocs = Vec::new();
        let mut alloc = |a: u32, b: u32, c: u32, d: u32| {
            allocs.push((a, b, c, d));
            0x1000 + allocs.len() as u32
        };
        let out = r629jn_574140_model(7, 0x55, 12, Some(rec), None, &mut ad, &mut alloc);
        let R629Jn574Out::Stage(st) = out else {
            panic!("expected stage");
        };
        assert_eq!(st.magic, 0x5749_4E44);
        assert_eq!(st.bpp, 15);
        assert_eq!(st.eff, 16); // 15 is promoted to 16 for the second alloc
        assert_eq!(ad_calls, vec![15]);
        assert_eq!(st.f29, 16);
        assert_eq!((st.f32, st.f40, st.f4, st.f8), (0xA0, 0xB0, 0xC0, 0xD0));
        assert_eq!((st.f20, st.f24), (0xC0, 0xD0));
        assert_eq!((st.f12, st.f16), (0, 0));
        assert_eq!(st.f30, 7);
        assert_eq!(st.f52, 0x55);
        assert_eq!(allocs, vec![(0, 0xB0, 0xD0, 0), (0, 16, 0xC0, 3)]);
        assert_eq!(st.f44, 0x1001);
        assert_eq!(st.f48, 0x1002);
        // record absent: bpp stays as caller's byte (not 15 here), fields zero.
        let mut ad = |b: u8| b;
        let mut alloc = |_a: u32, _b: u32, _c: u32, _d: u32| 0u32;
        let out = r629jn_574140_model(9, 1, 8, None, None, &mut ad, &mut alloc);
        let R629Jn574Out::Stage(st) = out else {
            panic!("expected stage");
        };
        assert_eq!(st.bpp, 8);
        assert_eq!(st.eff, 8);
        assert_eq!((st.f4, st.f8, st.f40), (0, 0, 0));
        assert_eq!(st.f30, 9);
        // init bpp 15 without a record: effective bpp is still promoted to 16.
        let mut ad = |b: u8| b;
        let mut alloc = |_a: u32, _b: u32, _c: u32, _d: u32| 0u32;
        let out = r629jn_574140_model(4, 2, 15, None, None, &mut ad, &mut alloc);
        let R629Jn574Out::Stage(st) = out else {
            panic!("expected stage");
        };
        assert_eq!((st.bpp, st.eff), (15, 16));
    }

    #[test]
    fn r629jn_570380_strtol() {
        assert_eq!(R629JN_570380_TABLE_5C75A4[2], 2147483647);
        assert_eq!(R629JN_570380_TABLE_5C75A4[10], 429496729);
        assert_eq!(R629JN_570380_TABLE_5C75A4[16], 268435455);
        assert_eq!(R629JN_570380_TABLE_5C75A4[36], 119304647);
        for b in 2..=36u32 {
            assert_eq!(
                R629JN_570380_TABLE_5C75A4[b as usize],
                u32::MAX / b,
                "base {}",
                b
            );
        }
        assert_eq!(R629JN_5C4180_WS_INDEX, [0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x21]);
        assert_eq!(R629JN_5C4180_WS_BYTE, [1, 3, 3, 3, 3, 1]);
        for c in [0x09u8, 0x0A, 0x0B, 0x0C, 0x0D, 0x20] {
            assert!(r629jn_570380_isspace(c));
        }
        for c in [0u8, 0x0E, 0x1F, 0x21, b'0'] {
            assert!(!r629jn_570380_isspace(c), "{}", c);
        }
        for (c, d) in [
            (b'0', 0u32),
            (b'9', 9),
            (b'a', 10),
            (b'f', 15),
            (b'z', 35),
            (b'A', 10),
            (b'Z', 35),
            (b'/', 37),
            (b':', 37),
            (0, 37),
        ] {
            assert_eq!(r629jn_5704f0_digit(c), d, "{}", c as char);
        }
        let r = r629jn_570380_model(b"123", 10, 0);
        assert_eq!((r.value, r.end, r.errno), (123, 3, 0));
        let r = r629jn_570380_model(b"  -42xyz", 0, 0);
        assert_eq!((r.value, r.end, r.errno), (0xFFFF_FFD6, 5, 0));
        let r = r629jn_570380_model(b"0x1F", 0, 0);
        assert_eq!((r.value, r.end, r.errno), (31, 4, 0));
        let r = r629jn_570380_model(b"0X1f", 16, 0);
        assert_eq!((r.value, r.end, r.errno), (31, 4, 0));
        let r = r629jn_570380_model(b"077", 0, 0);
        assert_eq!((r.value, r.end, r.errno), (63, 3, 0));
        let r = r629jn_570380_model(b"101", 2, 0);
        assert_eq!((r.value, r.end, r.errno), (5, 3, 0));
        let r = r629jn_570380_model(b"z", 36, 0);
        assert_eq!((r.value, r.end, r.errno), (35, 1, 0));
        let r = r629jn_570380_model(b"Z", 36, 0);
        assert_eq!((r.value, r.end, r.errno), (35, 1, 0));
        // invalid explicit base -> EINVAL, 0, no digit consumption
        let r = r629jn_570380_model(b"10", 1, 0);
        assert_eq!((r.value, r.end, r.errno), (0, 0, 13));
        let r = r629jn_570380_model(b"10", 37, 0);
        assert_eq!((r.value, r.end, r.errno), (0, 0, 13));
        // no digits -> end pointer folds back to the string start
        let r = r629jn_570380_model(b"abc", 10, 0);
        assert_eq!((r.value, r.end, r.errno), (0, 0, 0));
        let r = r629jn_570380_model(b"", 10, 0);
        assert_eq!((r.value, r.end, r.errno), (0, 0, 0));
        let r = r629jn_570380_model(b"+", 10, 0);
        assert_eq!((r.value, r.end, r.errno), (0, 0, 0));
        // overflow: errno 14; flag 0 returns -1, flag 1 saturates by sign
        let r = r629jn_570380_model(b"99999999999999999999", 10, 0);
        assert_eq!((r.value, r.end, r.errno), (0xFFFF_FFFF, 20, 14));
        let r = r629jn_570380_model(b"99999999999999999999", 10, 1);
        assert_eq!((r.value, r.errno), (0x7FFF_FFFF, 14));
        let r = r629jn_570380_model(b"-99999999999999999999", 10, 1);
        assert_eq!((r.value, r.errno), (0x8000_0000, 14));
        // flag==1 range gate: 0x80000000 only allowed with a '-' sign
        let r = r629jn_570380_model(b"0x80000000", 16, 1);
        assert_eq!((r.value, r.errno), (0x7FFF_FFFF, 14));
        let r = r629jn_570380_model(b"-0x80000000", 16, 1);
        assert_eq!((r.value, r.errno), (0x8000_0000, 0));
        let r = r629jn_570380_model(b"-0x80000000", 16, 0);
        assert_eq!((r.value, r.end, r.errno), (0x8000_0000, 11, 0));
        let r = r629jn_570380_model(b"2147483647", 10, 1);
        assert_eq!((r.value, r.errno), (0x7FFF_FFFF, 0));
        let r = r629jn_570380_model(b"2147483648", 10, 1);
        assert_eq!((r.value, r.errno), (0x7FFF_FFFF, 14));
        // 0x prefix with no following hex digit: end pointer is the start again
        let r = r629jn_570380_model(b"0x", 0, 0);
        assert_eq!((r.value, r.end, r.errno), (0, 0, 0));
    }

    #[test]
    fn r629jn_561558_scanf_spec() {
        assert_eq!(R629JN_561558_SIZE22_INIT, 32);
        let f = r629jn_561558_model(b"042.7L", &[]);
        assert_eq!((f.width, f.prec), (42, 7));
        assert_eq!(f.f31, 1);
        assert_eq!(f.f30, 0);
        assert_eq!(f.size22, 0x20);
        assert_eq!(f.end, 6);
        assert_eq!(f.used_args, 0);
        // * width consumed from varargs, negative width sets flag 8 and is negated
        let f = r629jn_561558_model(b"*.*h", &[-12, -3]);
        assert_eq!(f.width, 12);
        assert_eq!(f.f30, 0x08 | 0x10);
        assert_eq!(f.prec, -1);
        assert_eq!(f.end, 4);
        assert_eq!(f.used_args, 2);
        let f = r629jn_561558_model(b"*", &[-7]);
        assert_eq!((f.width, f.f30, f.end), (7, 0x08, 1));
        let f = r629jn_561558_model(b"*.*", &[5, 9]);
        assert_eq!((f.width, f.prec, f.f30, f.end), (5, 9, 0, 3));
        let f = r629jn_561558_model(b"*.*", &[5, -9]);
        assert_eq!((f.width, f.prec, f.f30, f.end), (5, -1, 0, 3));
        // only one suffix branch is taken; returns at the first suffix char
        for (s, f30, f31, end) in [
            (&b"N"[..], 0x40u8, 0u8, 1usize),
            (&b"F"[..], 0x80, 0, 1),
            (&b"h"[..], 0x10, 0, 1),
            (&b"l"[..], 0x20, 0, 1),
            (&b"w"[..], 0x20, 0, 1),
            (&b"L"[..], 0, 1, 1),
            (&b"I64"[..], 0, 1, 3),
            (&b"f"[..], 0, 0, 0),
            (&b"I6"[..], 0, 0, 0),
            (&b"H"[..], 0, 0, 0),
        ] {
            let f = r629jn_561558_model(s, &[]);
            assert_eq!((f.f30, f.f31, f.end), (f30, f31, end), "{:?}", s);
            assert_eq!(f.size22, 0x20);
        }
        // precision digits alone: width 0, prec 5, pointer after the digits
        let f = r629jn_561558_model(b".5", &[]);
        assert_eq!((f.width, f.prec, f.end), (0, 5, 2));
        // trailing dot (no digits, no '*') leaves precision 0 != -1
        let f = r629jn_561558_model(b".", &[]);
        assert_eq!((f.width, f.prec, f.end), (0, 0, 1));
        // '+N' style: compiler does not accept '+'; suffix char is not recognized
        let f = r629jn_561558_model(b"*L", &[3]);
        assert_eq!((f.width, f.f31, f.end), (3, 1, 2));
        // width accumulation wraps as i32 (0x7fffffff*10 + 9)
        let f = r629jn_561558_model(b"9999999999", &[]);
        assert_eq!(f.width, 1_410_065_407); // 9_999_999_999 wraps as i32
        assert_eq!(f.end, 10);
    }

    #[test]
    fn r629jn_49c900_gate() {
        assert_eq!(obs("49C900.72B4D4"), [0; 7]);
        assert_eq!(obs("49C900.72B570"), [0; 7]);
        assert_eq!(obs("49C900.72B44C"), [0; 7]);
        assert_eq!(obs("49C900.72B448"), [0; 7]);
        assert_eq!(obs("49C900.72B580"), [0; 7]);
        assert_eq!(obs("49C900.72B4F4"), [0; 7]);
        assert_eq!(obs("49C900.72B450"), [0; 7]);
        assert_eq!(obs("49C900.7C4B80"), [1; 7]);
        assert_eq!(obs("49C900.7C4B40"), [10; 7]);
        assert_eq!(R629JN_49C900_SIGN_MASK, 0x7FFF_FFFF);
        // dump state: gate bit set never (72B4D4==0), so only the two tail calls run
        let mut s = R629Jn49State::default();
        let t = r629jn_49c900_model(&mut s, true, true);
        assert_eq!(
            t.events,
            vec![
                "49C670(7C4B40,72B4B4,72B574,72B570,72B578,72B57C)",
                "49C730(this)"
            ]
        );
        assert_eq!(t.ret, 2);
        assert_eq!(t.accum, 0.0);
        // sign bit alone is masked away -> still skips
        let mut s = R629Jn49State {
            g4d4: 0x8000_0000,
            threshold: 1.0,
            g44c: 1,
            g448: 1,
            g4f4: 3.0,
            ..Default::default()
        };
        let t = r629jn_49c900_model(&mut s, true, true);
        assert_eq!(t.events.len(), 2);
        assert_eq!(t.accum, 3.0);
        assert_eq!(t.g580, 0);
        // gate bit set but comparison false -> skipped
        let mut s = R629Jn49State {
            g4d4: 1,
            threshold: 1.0,
            g44c: 1,
            g448: 1,
            g4f4: 3.0,
            ..Default::default()
        };
        let t = r629jn_49c900_model(&mut s, false, true);
        assert_eq!(t.events.len(), 2);
        assert_eq!(t.accum, 3.0);
        // full path with restart object: both pointers non-zero and 4ED750 != 0
        let mut s = R629Jn49State {
            g4d4: 1,
            threshold: 0.5,
            g44c: 1,
            g448: 1,
            g580: 0,
            g4f4: 1.0,
        };
        let t = r629jn_49c900_model(&mut s, true, true);
        assert_eq!(
            t.events,
            vec![
                "547C8C(72B464,16)",
                "547C8C(72B474,64)",
                "4ED750(72B448)",
                "450CB0(72B450,r,72B44C)",
                "545B30(r)",
                "451320(72B450)",
                "476B80(7C4B80,?,-72B570)",
                "5057A0()",
                "49C440()",
                "49C670(7C4B40,72B4B4,72B574,72B570,72B578,72B57C)",
                "49C730(this)",
            ]
        );
        assert_eq!(t.accum, 1.5);
        assert_eq!(t.neg_threshold, -0.5);
        assert_eq!((t.g580, t.g4d4, t.ret), (1, 0, 2));
        // restart object present but 4ED750 returns 0 -> no 450CB0/545B30
        let mut s = R629Jn49State {
            g4d4: 1,
            threshold: 0.5,
            g44c: 1,
            g448: 2,
            g580: 0,
            g4f4: 1.0,
        };
        let t = r629jn_49c900_model(&mut s, true, false);
        assert_eq!(
            t.events,
            vec![
                "547C8C(72B464,16)",
                "547C8C(72B474,64)",
                "4ED750(72B448)",
                "451320(72B450)",
                "476B80(7C4B80,?,-72B570)",
                "5057A0()",
                "49C440()",
                "49C670(7C4B40,72B4B4,72B574,72B570,72B578,72B57C)",
                "49C730(this)",
            ]
        );
        assert_eq!(t.accum, 1.5);
        // non-restart path: 72B44C==0 -> 547C8C x2, 451320, then the common tail
        let mut s = R629Jn49State {
            g4d4: 4,
            threshold: 2.0,
            g44c: 0,
            g448: 1,
            g580: 9,
            g4f4: 0.25,
        };
        let t = r629jn_49c900_model(&mut s, true, true);
        assert_eq!(
            t.events,
            vec![
                "547C8C(72B464,16)",
                "547C8C(72B474,64)",
                "451320(72B450)",
                "451320(72B450)",
                "476B80(7C4B80,?,-72B570)",
                "5057A0()",
                "49C440()",
                "49C670(7C4B40,72B4B4,72B574,72B570,72B578,72B57C)",
                "49C730(this)",
            ]
        );
        assert_eq!(t.accum, 2.25);
        assert_eq!((t.g580, t.g4d4), (9, 4));
    }

    #[test]
    fn r629jn_52ff20_range_dispatch() {
        assert_eq!(R629JN_52FF20_TABLE_5B6050[0], 0x59_7DE3);
        assert_eq!(R629JN_52FF20_TABLE_5B6050[10], 0x59_7DF7);
        assert_eq!(R629JN_52FF20_HEAD_676190, [0; 7]);
        assert_eq!(R629JN_52FF20_HEAD_68ABE0, [0; 7]);
        assert_eq!(R629JN_52FF20_HEAD_682528, [0; 7]);
        assert_eq!(
            R629JN_52FF20_DEFAULT_5A956B,
            [0, 0x65, 0x6E, 0x67, 0, 0x67, 0x65, 0x72]
        );
        let off = R629Jn52Out::Addr(0x5A_956B);
        // boundaries around every range
        assert_eq!(r629jn_52ff20_model(2393, false, false), off);
        assert_eq!(
            r629jn_52ff20_model(2394, false, false),
            R629Jn52Out::Helper("487990", 2394)
        );
        assert_eq!(
            r629jn_52ff20_model(2414, false, false),
            R629Jn52Out::Helper("487990", 2414)
        );
        assert_eq!(
            r629jn_52ff20_model(2464, true, true),
            R629Jn52Out::Helper("530080", 0x406)
        );
        assert_eq!(
            r629jn_52ff20_model(2465, false, false),
            R629Jn52Out::Helper("479F80", 0)
        );
        assert_eq!(
            r629jn_52ff20_model(2481, false, false),
            R629Jn52Out::Helper("479F80", 16)
        );
        assert_eq!(
            r629jn_52ff20_model(2482, false, false),
            R629Jn52Out::Addr(0x68ABE0)
        );
        assert_eq!(
            r629jn_52ff20_model(2581, false, false),
            R629Jn52Out::Addr(0x68ABE0 + 40 * 99)
        );
        assert_eq!(
            r629jn_52ff20_model(2582, false, false),
            R629Jn52Out::Addr(0x676190)
        );
        assert_eq!(
            r629jn_52ff20_model(2632, false, false),
            R629Jn52Out::Addr(0x676190 + 256 * 50)
        );
        assert_eq!(
            r629jn_52ff20_model(2633, false, false),
            R629Jn52Out::Addr(0x682528)
        );
        assert_eq!(
            r629jn_52ff20_model(2638, false, false),
            R629Jn52Out::Addr(0x682528 + 128 * 5)
        );
        assert_eq!(
            r629jn_52ff20_model(2639, false, false),
            R629Jn52Out::Addr(0x597DE3)
        );
        assert_eq!(
            r629jn_52ff20_model(2649, false, false),
            R629Jn52Out::Addr(0x597DF7)
        );
        assert_eq!(r629jn_52ff20_model(2650, false, false), off);
        assert_eq!(r629jn_52ff20_model(-5, false, false), off);
        // conditional branch 2415..2464: gate first, then inner result selects 0x406/0x407
        assert_eq!(
            r629jn_52ff20_model(2415, false, true),
            R629Jn52Out::Helper("472590", 0)
        );
        assert_eq!(
            r629jn_52ff20_model(2440, false, true),
            R629Jn52Out::Helper("472590", 25)
        );
        assert_eq!(
            r629jn_52ff20_model(2415, true, true),
            R629Jn52Out::Helper("530080", 0x406)
        );
        assert_eq!(
            r629jn_52ff20_model(2415, true, false),
            R629Jn52Out::Helper("530080", 0x407)
        );
        assert_eq!(
            r629jn_52ff20_model(2464, true, false),
            R629Jn52Out::Helper("530080", 0x407)
        );
        // spot value checks against the three literal bases read from dumps
        assert_eq!(
            r629jn_52ff20_model(2582, false, false),
            R629Jn52Out::Addr(0x676190)
        );
        assert_eq!(
            r629jn_52ff20_model(2482, false, false),
            R629Jn52Out::Addr(0x68ABE0)
        );
        assert_eq!(
            r629jn_52ff20_model(2633, false, false),
            R629Jn52Out::Addr(0x682528)
        );
    }

    fn base5448() -> R629Jn544Input {
        R629Jn544Input {
            f0: 0,
            f1: 0,
            count: 1,
            mode: 0,
            pct: 100,
            table_nonzero: false,
            raw_budget: 1000,
            qword: 0,
            written_qword: 0x1122_3344_5566_7788,
        }
    }

    #[test]
    fn r629jn_5448e0_budget() {
        assert_eq!(obs("5448E0.8B1BCC"), [0; 7]);
        assert_eq!(obs("5448E0.8B1BAC"), [100, 100, 100, 100, 100, 0, 100]);
        assert_eq!(obs("5448E0.7C3D44"), [0; 7]);
        assert_eq!(obs("5448E0.829058.lo"), [0; 7]);
        assert_eq!(obs("5448E0.829058.hi"), [0; 7]);
        assert_eq!(obs("5448E0.660F70"), [0; 7]);
        // dump state: 8B1BCC==0 -> whole body skipped, *a2 gets qword 829058 (0)
        let i = R629Jn544Input {
            count: 0,
            ..base5448()
        };
        let t = r629jn_5448e0_model(&i);
        assert_eq!(t.events, vec!["copy qword 829058 -> a2"]);
        assert_eq!(t.budget, 0);
        assert_eq!(t.out_qword, 0);
        assert!(!t.called_write);
        // a1[0]!=0 also skips the body
        let i = R629Jn544Input {
            f0: 1,
            ..base5448()
        };
        let t = r629jn_5448e0_model(&i);
        assert_eq!(t.events, vec!["copy qword 829058 -> a2"]);
        // full count==1 path, pct=100: raw budget 1000 stays; write callback runs
        let t = r629jn_5448e0_model(&base5448());
        assert_eq!(
            t.events,
            vec![
                "43C610(a1[1])",
                "542D90(+248)",
                "542C90",
                "542FF0(a1,v10)",
                "539F30(a1)",
                "542F50(a1[1])",
                "544280(a1,v10,&v8,&v6)",
                "542EF0(v8,a1[1])",
                "539F80(a1)",
                "copy qword 829058 -> a2",
            ]
        );
        assert_eq!(t.budget, 1000);
        assert!(t.called_write);
        assert_eq!(t.out_qword, 0x1122_3344_5566_7788);
        // table_nonzero inserts the 542AF0(a1) call ahead of everything
        let i = R629Jn544Input {
            table_nonzero: true,
            ..base5448()
        };
        let t = r629jn_5448e0_model(&i);
        assert_eq!(t.events[0], "542AF0(a1)");
        assert_eq!(t.events.len(), 11);
        // mode==1 halves, mode==2 quarters, truncating toward zero
        let i = R629Jn544Input {
            raw_budget: 1001,
            mode: 1,
            pct: 50,
            ..base5448()
        };
        assert_eq!(r629jn_5448e0_model(&i).budget, 250);
        let i = R629Jn544Input {
            raw_budget: 1001,
            mode: 2,
            pct: 50,
            ..base5448()
        };
        assert_eq!(r629jn_5448e0_model(&i).budget, 125);
        let i = R629Jn544Input {
            raw_budget: -1001,
            mode: 2,
            pct: 100,
            ..base5448()
        };
        assert_eq!(r629jn_5448e0_model(&i).budget, -250);
        let i = R629Jn544Input {
            raw_budget: -3,
            mode: 1,
            pct: 100,
            ..base5448()
        };
        assert_eq!(r629jn_5448e0_model(&i).budget, -1);
        // dialog's 8B1BAC==0 makes the scaled budget zero: 544280 is skipped.
        let i = R629Jn544Input {
            pct: 0,
            ..base5448()
        };
        let t = r629jn_5448e0_model(&i);
        assert_eq!(t.budget, 0);
        assert!(!t.called_write);
        assert!(t.events.contains(&"542F50(a1[1])"));
        assert!(t.events.contains(&"542EF0(v8,a1[1])"));
        assert!(!t.events.contains(&"544280(a1,v10,&v8,&v6)"));
        // count==2 and non-zero budget -> 543BA0 instead of the count==1 pair
        let i = R629Jn544Input {
            count: 2,
            raw_budget: 250,
            pct: 80,
            ..base5448()
        };
        let t = r629jn_5448e0_model(&i);
        assert!(t.called_write);
        assert_eq!(t.budget, 200);
        assert_eq!(t.out_qword, 0x1122_3344_5566_7788);
        assert!(t.events.contains(&"543BA0(a1,v10,&v6)"));
        assert!(!t.events.contains(&"542F50(a1[1])"));
        // count==2 with zero budget -> no 543BA0; count==3 -> neither branch
        let i = R629Jn544Input {
            count: 2,
            raw_budget: 0,
            ..base5448()
        };
        let t = r629jn_5448e0_model(&i);
        assert!(!t.called_write);
        assert!(!t.events.contains(&"543BA0(a1,v10,&v6)"));
        let i = R629Jn544Input {
            count: 3,
            raw_budget: 250,
            ..base5448()
        };
        let t = r629jn_5448e0_model(&i);
        assert!(!t.called_write);
        assert_eq!(t.out_qword, 0);
        assert!(t.events.contains(&"539F80(a1)"));
        // count==1 with zero budget: 542F50 and 542EF0 still run, no write helper
        let i = R629Jn544Input {
            count: 1,
            raw_budget: 50,
            pct: 1,
            ..base5448()
        };
        let t = r629jn_5448e0_model(&i);
        assert_eq!(t.budget, 0);
        assert!(!t.called_write);
        assert!(t.events.contains(&"542F50(a1[1])"));
    }

    #[test]
    fn r629jn_569e90_stream_width() {
        assert_eq!(obs("569E90.A12690"), [1; 7]);
        assert_eq!(R629JN_569E90_A12690, 1);
        assert_eq!(R629JN_569E90_A126A1_LEAD_LO, 0x81);
        assert_eq!(R629JN_569E90_A126A1_LEAD_HI, 0xFE);
        assert_eq!(R629JN_569E90_A126A1_LEAD_COUNT, 126);
        assert_eq!(0xFEu32 - 0x81 + 1, 126);
        for c in [0x81u8, 0x90, 0xFE] {
            assert!(r629jn_569e90_is_lead(c));
        }
        for c in [0x80u8, 0xFF, b'a', 0] {
            assert!(!r629jn_569e90_is_lead(c));
        }
        for c in [0x09u8, 0x0A, 0x0B, 0x0C, 0x0D, 0x20] {
            assert!(r629jn_569e90_isspace(c));
        }
        // source-slot selection when flag&1 is set
        assert_eq!(r629jn_569e90_src_slot(0x00), None);
        assert_eq!(r629jn_569e90_src_slot(0x01), Some((4, false)));
        assert_eq!(r629jn_569e90_src_slot(0x09), Some((4, false)));
        assert_eq!(r629jn_569e90_src_slot(0x05), Some((8, true)));
        assert_eq!(r629jn_569e90_src_slot(0x0D), Some((8, true)));
        // narrow, flags=0x01: leading blank counted, copy stops at blank
        let mut st = R629Jn569State {
            flags: 0x01,
            remaining: 3,
        };
        let mut input = R629Jn569Stream::new(b" ab ");
        let mut dec = |_v: &[u8; 2]| Some(0u16);
        let (n, out) = r629jn_569e90_model(&mut st, &mut input, &mut dec);
        assert_eq!(n, 3); // 1 leading blank + 2 copied bytes
        assert_eq!(out, vec![b'a', b'b', 0]);
        assert_eq!(st.remaining, 0);
        assert_eq!(input.ungot, vec![i32::from(b' ')]);
        // narrow, no leading blank: stop at the first blank, unget it
        let mut st = R629Jn569State {
            flags: 0x01,
            remaining: 10,
        };
        let mut input = R629Jn569Stream::new(b"a b");
        let (n, out) = r629jn_569e90_model(&mut st, &mut input, &mut dec);
        assert_eq!(n, 1);
        assert_eq!(out, vec![b'a', 0]);
        assert_eq!(st.remaining, 8);
        assert_eq!(input.ungot, vec![i32::from(b' ')]);
        // flags&2 short-circuits: skip scan happens, i reset to zero, return 0
        let mut st = R629Jn569State {
            flags: 0x03,
            remaining: 1,
        };
        let mut input = R629Jn569Stream::new(b"  a");
        let (n, out) = r629jn_569e90_model(&mut st, &mut input, &mut dec);
        assert_eq!((n, out.len()), (0, 0));
        assert_eq!(st.remaining, 1); // untouched
                                     // remaining==0 after the skip -> copy loop skipped, i still returned
        let mut st = R629Jn569State {
            flags: 0x01,
            remaining: 0,
        };
        let mut input = R629Jn569Stream::new(b"  x");
        let (n, out) = r629jn_569e90_model(&mut st, &mut input, &mut dec);
        assert_eq!(n, 2);
        assert_eq!(out, vec![0]);
        // narrow, no leading blank, remaining==1: one char then 56A898 -> -1
        let mut st = R629Jn569State {
            flags: 0x01,
            remaining: 1,
        };
        let mut input = R629Jn569Stream::new(b"xyz");
        let (n, out) = r629jn_569e90_model(&mut st, &mut input, &mut dec);
        assert_eq!(n, 1);
        assert_eq!(out, vec![b'x', 0]);
        // wide (0x20): ASCII char becomes a 16-bit unit + word terminator
        let mut st = R629Jn569State {
            flags: 0x21,
            remaining: 5,
        };
        let mut input = R629Jn569Stream::new(b"ab");
        let mut seen: Vec<[u8; 2]> = Vec::new();
        let mut dec = |v: &[u8; 2]| {
            seen.push(*v);
            Some(u16::from(v[0]))
        };
        let (n, out) = r629jn_569e90_model(&mut st, &mut input, &mut dec);
        assert_eq!(n, 2);
        assert_eq!(out, vec![b'a', 0, b'b', 0, 0, 0]);
        assert_eq!(seen, vec![[b'a', 0], [b'b', 0]]);
        // wide + DBCS lead byte: second raw char is pulled in and passed to
        // mbtowc; the converted word is stored little-endian, then word NUL.
        let mut st = R629Jn569State {
            flags: 0x21,
            remaining: 5,
        };
        let mut input = R629Jn569Stream::new(&[0x81, 0x40]);
        let mut seen: Vec<[u8; 2]> = Vec::new();
        let mut dec = |v: &[u8; 2]| {
            seen.push(*v);
            Some(u16::from_be_bytes(*v))
        };
        let (n, out) = r629jn_569e90_model(&mut st, &mut input, &mut dec);
        assert_eq!(n, 1);
        assert_eq!(seen, vec![[0x81, 0x40]]);
        assert_eq!(out, vec![0x40, 0x81, 0, 0]);
        // mbtowc failure returns 0 immediately (no terminator)
        let mut st = R629Jn569State {
            flags: 0x21,
            remaining: 5,
        };
        let mut input = R629Jn569Stream::new(&[0x81, 0x40]);
        let mut bad = |_v: &[u8; 2]| None;
        let (n, out) = r629jn_569e90_model(&mut st, &mut input, &mut bad);
        assert_eq!(n, 0);
        assert!(out.is_empty());
        // flags without bit0 (0x20 wide): nothing is written, count still runs
        let mut st = R629Jn569State {
            flags: 0x20,
            remaining: 2,
        };
        let mut input = R629Jn569Stream::new(b"ab");
        let mut seen2: Vec<[u8; 2]> = Vec::new();
        let mut dec2 = |v: &[u8; 2]| {
            seen2.push(*v);
            Some(u16::from(v[0]))
        };
        let (n, out) = r629jn_569e90_model(&mut st, &mut input, &mut dec2);
        assert_eq!(n, 2);
        assert!(out.is_empty());
        assert!(seen2.is_empty()); // no stores -> mbtowc is not called either
    }
}
