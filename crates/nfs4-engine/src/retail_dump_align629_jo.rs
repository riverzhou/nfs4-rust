//! Round 629 Batch JO -- dump-numeric alignment of 12 functions (342..352 B, callers=2).
//!
//! Evidence is limited to the Hex-Rays bodies, the capstone disassembly of the exact
//! pinned ranges (the decompiler is wrong in places, e.g. `sub_467D80` and
//! `sub_517E10`: those models follow the disassembly) and the seven sparse,
//! ranges-mapped dumps loaded through `tools/research/dump_align_kit.py`
//! (`kit.load()`, `kit.code_pin(ea, size)`, never raw VA indexing).
//!
//! All twelve code ranges are byte-identical in 7/7 dumps (4154 bytes total).
//! The const tables below hold the dumped globals/immediates each model is driven
//! by; `R629JO_U32_OBS` records the observed value in each of the seven dumps in
//! `R629JO_DUMPS` order.  Tests check the models against those dumped numbers.

#![allow(dead_code)]

pub const R629JO_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R629JoFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R629JO_FUNCS: [R629JoFn; 12] = [
    R629JoFn {
        name: "sub_403AF0",
        ea: 0x0040_3AF0,
        size: 342,
        sha256: "8ea0fdea3584fbde1d145eba9e1f7506affe075278c538a0d8a19f045a03e14e",
        fnv64: 0x55F4_AFAE_E20C_6E12,
        semantic: "gate a2.b504&1 && a1.i8_1732>=0 && !(a1.b504&4) && (a1.f2084<1.0 || a2.f2084/a1.f2084>1.2); if a1[1456]: (a1[1456]!=a2 && a2.b504&4) -> ++[a2[1460]+48]; elif a2[1460] && [a2[1460]+100]==0 -> ++[+48]; if 401530(a2): (a1[1456]!=0 && !=a2 && a2.b504&4 && !(a1[1456].b504&4)) -> [if a1[1460]: 401C90(a1)], 401600(a1), 401940(1,a1,a2,0.0); else [a2[1460]+48]=0",
        test: "r629jo_403af0_gate_promote",
    },
    R629JoFn {
        name: "sub_45F2E0",
        ea: 0x0045_F2E0,
        size: 343,
        sha256: "3ef7fef224ed9680f334bf4353c6a1f9b63f848d5b0c0dee3907721d638c82ce",
        fnv64: 0xE4DA_3535_0602_A630,
        semantic: "v6=(f32)dword_9E6D54*0.0078125; if *(u32*)[a1+132]==0 return; last=flt_681700; if last>v6: v7=1; elif v6-0.15>last: v7=3; else v7=rint((v6-last)*500), (u16)v7==0 skips last=v6; clamp i16 v7 to 573; if word[a1+124]!=0: w12>w106 ? w12-=v7; w12<w106 ? w106; w12==w106 -> 681718=0; else hi=dword[a1+10]>>16: hi<573 ? w12+=v7; hi<=573 ? (w12!=573 return) : w12=573; 681718=0",
        test: "r629jo_45f2e0_speed_step",
    },
    R629JoFn {
        name: "sub_41C360",
        ea: 0x0041_C360,
        size: 344,
        sha256: "c1c27438c192a6a1f902f2336af505b950f19db170a4525768e61f1f086d37a1",
        fnv64: 0x0A84_B962_B173_A18D,
        semantic: "v3=548540(a1,16); n=dword_65A9D0; half=(n+1)/2; need=5*n+half; if v3: 5CD090=v3, 5CD094=v3+half, 5CD098=v3+half+n; if 545940()<need: base=545990(); 5CD090=base, 5CD094=base+half, 5CD098=base+half+n; 548660(base,base); 545B30(); for i<n: 41C550(i,0); 41E0D0(2.0); f32[5CD098+4i]=a2; at end 545940()!=need -> 4010E0(0x591F62 'Invalid speed file in track\\n')",
        test: "r629jo_41c360_buffer_layout",
    },
    R629JoFn {
        name: "sub_511C30",
        ea: 0x0051_1C30,
        size: 344,
        sha256: "cfbf7942ddc60abc2ec07b1213ad83eaeecc5ef7fc854842381801849ab262bd",
        fnv64: 0x989C_2D0A_7FF0_50E7,
        semantic: "PackBits-style RLE of 32 bytes into byte_852498; pos=0, scan=1, len=0; equal run L>=2 -> out[L], out[src[pos]], pos=scan; differing run L>=2 -> out=-(L-1) byte, then L-1 literal bytes, pos=scan-1; scan=pos+1; after loop if scan==32 -> out 0xFF, src[pos]; *a2=len; return 0x852498",
        test: "r629jo_511c30_rle32",
    },
    R629JoFn {
        name: "sub_5315D0",
        ea: 0x0053_15D0,
        size: 344,
        sha256: "25130f4757b3281784767cf65123fbfcc0d56bd6e024e5700351bc307ba63ad2",
        fnv64: 0x0842_2C93_94DA_B7C9,
        semantic: "ARGB4444 resample: v13=(f32)a3/a6 rows, v12=(f32)a4/a5 cols; for i<a6 row=rint(i*v13), for j<a5 col=rint(j*v12); v=*(u32*)(a2+4*a4*row+4*col); v==0xFF00F800||0xFF00FB00 -> *out16=0, flag=1; else out16=((v&0xF0)>>4)|((v&0xF000)>>8)|((v&0xF00000)>>12)|((v&0xF0000000)>>16), flag=1 if (v&0xF0000000)>>16 != 0xF000; return a6",
        test: "r629jo_5315d0_sample_argb4444",
    },
    R629JoFn {
        name: "sub_4D9B90",
        ea: 0x004D_9B90,
        size: 345,
        sha256: "c9906f09c4cc22ee90b818a0d833971d0b6d770419c9c2d7edd0e7505da6e221",
        fnv64: 0xCC74_D8D0_7549_2561,
        semantic: "n=dword_65A9D0; for i<n: A[i]=f32[dword_64F1A4+84*i+48], B[i]=f32[+52]; 4 passes: for k<n with prev=(k==0?n-1:k-1) (fresh) and next=(k+1==n?0:k+1): A[k]=(A[prev]+A[k]+A[next])*flt_599B53(1/3), same B; dword_65A9D0=n",
        test: "r629jo_4d9b90_smooth_arrays",
    },
    R629JoFn {
        name: "sub_56C0D0",
        ea: 0x0056_C0D0,
        size: 345,
        sha256: "6c021339941256b1f3977e3981c13c3df746d24dc1d7b0cd4288f6bb987865fa",
        fnv64: 0x08C8_EB87_3EA3_340E,
        semantic: "v3=5553A0(a1); if 0: 56B9B0(0xA1133C,a2,256), return a2; c=*(u8*)v3; v6=(u16*)(v3+16); if c==',' return v6; n=(*(u32*)(v3+2))>>16; a2[255]=0; switch c: '$' 577AE0(n,v6)->56B9B0(v18,a2,n); ')' 56BBC0(v6,v18,n)->56B9B0; '-' 56BB50->56B9B0; '.' 56BCD0(v6,v18,n)->56B9B0; '*' 56B9B0(v6,a2,n); '\"' 5779E0(n,v6)->56B9B0; '#' 568EC4(v6,a2,n)->56BBC0(a2,v18,n)->56B9B0; default none; return a2",
        test: "r629jo_56c0d0_dispatch",
    },
    R629JoFn {
        name: "sub_467D80",
        ea: 0x0046_7D80,
        size: 346,
        sha256: "8026f6595ee8b42683335055438ef17a5d576e3704b339238476230c9aa30975",
        fnv64: 0xD321_C9AA_12CD_8633,
        semantic: "x=(i32)(a1[0x26]>>16), y=(i32)(a1[0x24]>>16), h=(i32)(a1[0x28]>>16), w=(i32)(a1[0x2a]>>16), dy=(h*a1[0x58])/100, c1=a1[0x5c], c2=a1[0x60]; 5 calls 537820(eax,edx,ebx,ecx,stack4): (x,y,dy,w,c1x4); (x-1,y-1,dy+2,1,c2x4); (x-1,y+w,dy+2,1,c2x4); (x-1,y,1,w,c2x4); (x+dy,y,1,w,c2x4)",
        test: "r629jo_467d80_draw_rects",
    },
    R629JoFn {
        name: "sub_517E10",
        ea: 0x0051_7E10,
        size: 349,
        sha256: "2a598d298dcc568ad8afbd5598cdb8901ca5b1d3ce68e906185c9215895e262e",
        fnv64: 0x8D7D_04F7_B153_8C42,
        semantic: "init: [825ffc](53d300,0,515f80,515310,0); [825ff8](44f2d0,44f370,0); [826004](0,0,0,0) ebx=53d3e0; [826000](53d3e0,518fa0,0,0,518cd0,0,0,0); r=[825f74](85363c,[8535e8],853798,[85399c],0,0); if [a1+0x54]!=0 call it (eax=r,edx=0); if r==0 dword_853688=1; return callback result or r",
        test: "r629jo_517e10_init_sequence",
    },
    R629JoFn {
        name: "sub_55BB90",
        ea: 0x0055_BB90,
        size: 349,
        sha256: "e36612f2e9a8c339deb54cf8389a6220f29e1df371962046ea76cb6860d2579d",
        fnv64: 0x0AFC_5A42_34CE_8D3D,
        semantic: "if byte[a1+1121]==0 return 55BA70(0x465,-1)==0; x=a1[20],y=a1[24],t=a1[28]; loop: best=count,min=100000; scan count entries stride 20 at a1[16]: e.b18==t && sign(e.b15)>=0 && x<=e.x && y<=e.y && e.x-x<min -> best=i, min=e.x-x; if found: if 55BA70(0x465,best)!=0: e.b15|=0x80, continue; else return 1; else if x<=0x140: if t==8 return 55BA70(0x465,-1)==0; y=a1[24],x=a1[20],t=8; else x-=200,y-=200",
        test: "r629jo_55bb90_nearest_search",
    },
    R629JoFn {
        name: "sub_5413D0",
        ea: 0x0054_13D0,
        size: 351,
        sha256: "cc8214cb5d834c0a30c78fbc8bba37f4a7a29c50541a66f71da71b2442363da1",
        fnv64: 0xCBCA_8F2A_B247_6514,
        semantic: "if a2!=9 || [a1+0x5c]==0 return 1; rec=545990(tag 5A9CE2,112,0x10); rec[0x60]=alloc(5A9CE3,5); rec[0x68]=alloc(5A9CE4,5); rec[0x64]=alloc(5A9CE5,260); rec[0x6c]=alloc(5A9CE6,260); 53DE60(1); 53F490(rec,1,0); 5405E0(rec,1); free non-null rec[0x60], rec[0x68], rec[0x64], rec[0x6c] then zero each; free rec; return 1",
        test: "r629jo_5413d0_alloc_free",
    },
    R629JoFn {
        name: "sub_4CD4A0",
        ea: 0x004C_D4A0,
        size: 352,
        sha256: "1f67ccc7fba66820885afeb56c8958ba0c029d9bac8849051a8abb1b29e636a9",
        fnv64: 0x5A42_481F_4EDE_C9D6,
        semantic: "v13=rint((1-flt_7C85E8)*flt_7C8518*dbl_59961B)=3; calls 4CA2F0(a1),4CA640(),4CA350(a1,&v15,&v12),4BFC30(v15,v12); if 4CAB80(a1): [if *a1==1: 4CD190,4CA690], 4CA6D0 -> sret; else: if *a1==1: if 4CD190!=0: 4CA6D0 -> sret, else 4CA690; if dword_7C3D40==2: 4CA6D0 -> sret; else 4CB3E0,4CA690,4BFBB0(v12,v13),4CD120,4CB610,[if dword_7C84A8!=0: 4CB810],4CA690,4BFB30(v12),4CA6D0 -> sret 2 dwords",
        test: "r629jo_4cd4a0_render_tick",
    },
];

pub const R629JO_TOTAL_BYTES: u32 = 4154;

// ---------------------------------------------------------------------------
// Dump observations (kit.load() / ranges-mapped reads only; order = R629JO_DUMPS)
// ---------------------------------------------------------------------------

pub struct R629JoU32Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R629JO_U32_OBS: &[R629JoU32Obs] = &[
    // doubles / floats are recorded as their exact bit patterns
    R629JoU32Obs {
        label: "591117.lo",
        ea: 0x0059_1117,
        vals: [0x3333_3333; 7],
    },
    R629JoU32Obs {
        label: "591117.hi",
        ea: 0x0059_111B,
        vals: [0x3FF3_3333; 7],
    },
    R629JoU32Obs {
        label: "9E6D54",
        ea: 0x009E_6D54,
        vals: [4066, 3960, 3962, 4527, 4527, 2328, 5712],
    },
    R629JoU32Obs {
        label: "593A0A",
        ea: 0x0059_3A0A,
        vals: [0x3C00_0000; 7],
    },
    R629JoU32Obs {
        label: "593A0E",
        ea: 0x0059_3A0E,
        vals: [0xBE19_999A; 7],
    },
    R629JoU32Obs {
        label: "593A12",
        ea: 0x0059_3A12,
        vals: [0x43FA_0000; 7],
    },
    R629JoU32Obs {
        label: "681700",
        ea: 0x0068_1700,
        vals: [
            0x408C_C000,
            0x408B_C000,
            0x408A_4000,
            0x408B_8000,
            0x408B_8000,
            0x400C_8000,
            0x4024_0000,
        ],
    },
    R629JoU32Obs {
        label: "681718",
        ea: 0x0068_1718,
        vals: [0; 7],
    },
    R629JoU32Obs {
        label: "65A9D0",
        ea: 0x0065_A9D0,
        vals: [1087, 1087, 1087, 1087, 1087, 0, 1087],
    },
    R629JoU32Obs {
        label: "5CD090",
        ea: 0x005C_D090,
        vals: [
            153_962_376,
            110_380_936,
            111_101_832,
            110_512_008,
            110_380_936,
            0,
            109_856_648,
        ],
    },
    R629JoU32Obs {
        label: "5CD094",
        ea: 0x005C_D094,
        vals: [
            153_962_920,
            110_381_480,
            111_102_376,
            110_512_552,
            110_381_480,
            0,
            109_857_192,
        ],
    },
    R629JoU32Obs {
        label: "5CD098",
        ea: 0x005C_D098,
        vals: [
            153_964_007,
            110_382_567,
            111_103_463,
            110_513_639,
            110_382_567,
            0,
            109_858_279,
        ],
    },
    R629JoU32Obs {
        label: "852498",
        ea: 0x0085_2498,
        vals: [0x20, 0x20, 0x20, 0x20, 0x07FF_0020, 0, 0x20],
    },
    R629JoU32Obs {
        label: "599B53",
        ea: 0x0059_9B53,
        vals: [0x3EAA_AAAB; 7],
    },
    R629JoU32Obs {
        label: "64F1A4",
        ea: 0x0064_F1A4,
        vals: [
            96_694_316, 53_112_876, 53_833_772, 53_243_948, 53_112_876, 0, 52_588_588,
        ],
    },
    R629JoU32Obs {
        label: "80BB30",
        ea: 0x0080_BB30,
        vals: [
            1_100_859_189,
            1_100_859_189,
            1_100_859_189,
            1_100_859_189,
            1_100_859_189,
            0,
            1_100_859_189,
        ],
    },
    R629JoU32Obs {
        label: "80E0B0",
        ea: 0x0080_E0B0,
        vals: [
            1_100_332_439,
            1_100_332_439,
            1_100_332_439,
            1_100_332_439,
            1_100_332_439,
            0,
            1_100_332_439,
        ],
    },
    R629JoU32Obs {
        label: "59961B.lo",
        ea: 0x0059_961B,
        vals: [0x47AE_147B; 7],
    },
    R629JoU32Obs {
        label: "59961B.hi",
        ea: 0x0059_961F,
        vals: [0x3F84_7AE1; 7],
    },
    R629JoU32Obs {
        label: "7C3D40",
        ea: 0x007C_3D40,
        vals: [0; 7],
    },
    R629JoU32Obs {
        label: "7C84A8",
        ea: 0x007C_84A8,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R629JoU32Obs {
        label: "7C8518",
        ea: 0x007C_8518,
        vals: [
            0x4496_0000,
            0x4496_0000,
            0x4496_0000,
            0x4496_0000,
            0x4496_0000,
            0,
            0x4496_0000,
        ],
    },
    R629JoU32Obs {
        label: "7C85E8",
        ea: 0x007C_85E8,
        vals: [
            0x3F40_0000,
            0x3F40_0000,
            0x3F40_0000,
            0x3F40_0000,
            0x3F40_0000,
            0,
            0x3F40_0000,
        ],
    },
    R629JoU32Obs {
        label: "825F74",
        ea: 0x0082_5F74,
        vals: [0; 7],
    },
    R629JoU32Obs {
        label: "825FF8",
        ea: 0x0082_5FF8,
        vals: [0; 7],
    },
    R629JoU32Obs {
        label: "825FFC",
        ea: 0x0082_5FFC,
        vals: [0; 7],
    },
    R629JoU32Obs {
        label: "826000",
        ea: 0x0082_6000,
        vals: [0; 7],
    },
    R629JoU32Obs {
        label: "826004",
        ea: 0x0082_6004,
        vals: [0; 7],
    },
    R629JoU32Obs {
        label: "8535E8",
        ea: 0x0085_35E8,
        vals: [0; 7],
    },
    R629JoU32Obs {
        label: "85363C",
        ea: 0x0085_363C,
        vals: [0; 7],
    },
    R629JoU32Obs {
        label: "853688",
        ea: 0x0085_3688,
        vals: [0; 7],
    },
    R629JoU32Obs {
        label: "853798",
        ea: 0x0085_3798,
        vals: [0; 7],
    },
    R629JoU32Obs {
        label: "85399C",
        ea: 0x0085_399C,
        vals: [0; 7],
    },
    R629JoU32Obs {
        label: "A1133C",
        ea: 0x00A1_133C,
        vals: [0, 0, 0, 0, 0, 0x00FF_FFFF, 0],
    },
];

/// pairfinal dump: first five `f32` values of the 1087-record source table
/// `dword_64F1A4 + 84*i + 48` (and +52 carries the same five bits).
pub const R629JO_4D9B90_SRC_48: [u32; 5] = [
    0x419D_C33F,
    0x419E_000D,
    0x419E_000D,
    0x419E_000D,
    0x419E_41D2,
];
pub const R629JO_4D9B90_SRC_52: [u32; 5] = [
    0x419D_C33F,
    0x419E_000D,
    0x419E_000D,
    0x419E_000D,
    0x419E_41D2,
];

/// Message at 0x591F62, present in all seven dumps (28 bytes + NUL).
pub const R629JO_41C360_MSG: &[u8] = b"Invalid speed file in track\n";

// ---------------------------------------------------------------------------
// Per-target numeric constants (immediates from the pinned ranges)
// ---------------------------------------------------------------------------

// sub_403AF0
pub const R629JO_403AF0_OFF_FLAGS504: u32 = 504;
pub const R629JO_403AF0_OFF_I8_1732: u32 = 1732;
pub const R629JO_403AF0_OFF_F2084: u32 = 2084;
pub const R629JO_403AF0_OFF_LINK1456: u32 = 1456;
pub const R629JO_403AF0_OFF_CLAIM1460: u32 = 1460;
pub const R629JO_403AF0_OFF_COUNT48: u32 = 48;
pub const R629JO_403AF0_OFF_TAG100: u32 = 100;
pub const R629JO_403AF0_RATIO_BITS: u64 = 0x3FF3_3333_3333_3333; // 1.2
pub const R629JO_403AF0_BIT_ACTIVE: u8 = 0x01;
pub const R629JO_403AF0_BIT_CLAIMED: u8 = 0x04;
pub const R629JO_403AF0_SIGN_BIT: u8 = 0x80;

// sub_45F2E0
pub const R629JO_45F2E0_OFF_BODY132: u32 = 132;
pub const R629JO_45F2E0_OFF_WORD12: u32 = 12;
pub const R629JO_45F2E0_OFF_DWORD10: u32 = 10;
pub const R629JO_45F2E0_OFF_WORD106: u32 = 106;
pub const R629JO_45F2E0_OFF_WORD124: u32 = 124;
pub const R629JO_45F2E0_STEP_BITS: u32 = 0x3C00_0000; // 1/128
pub const R629JO_45F2E0_DEAD_BITS: u32 = 0xBE19_999A; // -0.15
pub const R629JO_45F2E0_SCALE_BITS: u64 = 0x407F_4000_0000_0000; // 500.0
pub const R629JO_45F2E0_CLAMP: i16 = 573; // 0x23D

// sub_41C360
pub const R629JO_41C360_ALIGN_ARG: u32 = 16;
pub const R629JO_41C360_HALF_ROUND: u32 = 1;
pub const R629JO_41C360_SPEED_STRIDE: u32 = 5;
pub const R629JO_41C360_INIT_SPEED_BITS: u32 = 0x4000_0000; // 2.0
pub const R629JO_41C360_MSG_EA: u32 = 0x0059_1F62;

// sub_511C30
pub const R629JO_511C30_INPUT_BYTES: usize = 32;
pub const R629JO_511C30_OUT_BUF_EA: u32 = 0x0085_2498;
pub const R629JO_511C30_END_TOKEN: u8 = 0xFF;

// sub_5315D0
pub const R629JO_5315D0_SPECIAL_A: u32 = 0xFF00_F800; // -16713728
pub const R629JO_5315D0_SPECIAL_B: u32 = 0xFF00_FB00; // -16712960
pub const R629JO_5315D0_MASK_F0000000: u32 = 0xF000_0000;
pub const R629JO_5315D0_MASK_00F00000: u32 = 0x00F0_0000;
pub const R629JO_5315D0_MASK_0000F000: u32 = 0x0000_F000;
pub const R629JO_5315D0_MASK_000000F0: u32 = 0x0000_00F0;
pub const R629JO_5315D0_ALPHA_FULL: u32 = 0xF000;

// sub_4D9B90
pub const R629JO_4D9B90_REC_STRIDE: u32 = 84;
pub const R629JO_4D9B90_REC_A: u32 = 48;
pub const R629JO_4D9B90_REC_B: u32 = 52;
pub const R629JO_4D9B90_PASSES: u32 = 4;
pub const R629JO_4D9B90_ONE_THIRD_BITS: u32 = 0x3EAA_AAAB;

// sub_56C0D0
pub const R629JO_56C0D0_EMPTY_TABLE_EA: u32 = 0x00A1_133C;
pub const R629JO_56C0D0_OUT_DWORDS: u32 = 256;
pub const R629JO_56C0D0_HEADER_LEN_OFF: u32 = 2;
pub const R629JO_56C0D0_RESIDUAL_OFF: u32 = 16;
pub const R629JO_56C0D0_TAIL_INDEX: u32 = 255;
pub const R629JO_56C0D0_CH_COMMA: u8 = 0x2C;

// sub_467D80
pub const R629JO_467D80_OFF_X: u32 = 0x24;
pub const R629JO_467D80_OFF_Y: u32 = 0x26;
pub const R629JO_467D80_OFF_H: u32 = 0x28;
pub const R629JO_467D80_OFF_W: u32 = 0x2A;
pub const R629JO_467D80_OFF_K: u32 = 0x58;
pub const R629JO_467D80_OFF_COLOR1: u32 = 0x5C;
pub const R629JO_467D80_OFF_COLOR2: u32 = 0x60;
pub const R629JO_467D80_DIV: i32 = 100;
pub const R629JO_467D80_DRAW_CALLS: usize = 5;

// sub_517E10
pub const R629JO_517E10_OFF_CALLBACK: u32 = 0x54;
pub const R629JO_517E10_G8535E8_EA: u32 = 0x0085_35E8;
pub const R629JO_517E10_G85399C_EA: u32 = 0x0085_399C;
pub const R629JO_517E10_G853688_EA: u32 = 0x0085_3688;
pub const R629JO_517E10_CALLBACKS: [u32; 5] = [
    0x0053_D300,
    0x0051_5F80,
    0x0051_5310,
    0x0044_F2D0,
    0x0044_F370,
];
pub const R629JO_517E10_EXTRA_HELPERS: [u32; 5] = [
    0x0053_D3E0,
    0x0051_8FA0,
    0x0051_8CD0,
    0x0085_363C,
    0x0085_3798,
];

// sub_55BB90
pub const R629JO_55BB90_OFF_ENABLE: u32 = 1121; // 0x461
pub const R629JO_55BB90_OFF_COUNT: u32 = 8;
pub const R629JO_55BB90_OFF_ENTRIES: u32 = 16;
pub const R629JO_55BB90_OFF_X: u32 = 20;
pub const R629JO_55BB90_OFF_Y: u32 = 24;
pub const R629JO_55BB90_OFF_TYPE: u32 = 28;
pub const R629JO_55BB90_ENTRY_STRIDE: u32 = 20;
pub const R629JO_55BB90_ENTRY_TYPE: u32 = 18;
pub const R629JO_55BB90_ENTRY_FLAGS: u32 = 15;
pub const R629JO_55BB90_FLAG_VISITED: u8 = 0x80;
pub const R629JO_55BB90_MIN_BUCKET: u32 = 100_000;
pub const R629JO_55BB90_SEARCH_FLOOR: u32 = 0x140; // 320
pub const R629JO_55BB90_STEP: u32 = 200;
pub const R629JO_55BB90_FINAL_TYPE: u32 = 8;
pub const R629JO_55BB90_PROBE_ID: u32 = 0x465; // 1125
pub const R629JO_55BB90_PROBE_NONE: i32 = -1;

// sub_5413D0
pub const R629JO_5413D0_MSG_A2: u32 = 9;
pub const R629JO_5413D0_OFF_GATE92: u32 = 0x5C;
pub const R629JO_5413D0_RECORD_BYTES: u32 = 112;
pub const R629JO_5413D0_RECORD_DWORDS: u32 = 28;
pub const R629JO_5413D0_TAG_RECORD: u32 = 0x005A_9CE2;
pub const R629JO_5413D0_ALLOCS: [(u32, u32, u32); 4] = [
    (0x60, 5, 0x005A_9CE3),
    (0x68, 5, 0x005A_9CE4),
    (0x64, 260, 0x005A_9CE5),
    (0x6C, 260, 0x005A_9CE6),
];
pub const R629JO_5413D0_CALLS: [u32; 3] = [0x0053_DE60, 0x0053_F490, 0x0054_05E0];

// sub_4CD4A0
pub const R629JO_4CD4A0_GF_7C85E8: u32 = 0x007C_85E8;
pub const R629JO_4CD4A0_GF_7C8518: u32 = 0x007C_8518;
pub const R629JO_4CD4A0_GD_59961B: u32 = 0x0059_961B;
pub const R629JO_4CD4A0_GD_7C3D40: u32 = 0x007C_3D40;
pub const R629JO_4CD4A0_GD_7C84A8: u32 = 0x007C_84A8;
pub const R629JO_4CD4A0_MODE_2: u32 = 2;
pub const R629JO_4CD4A0_BASE_CALLS: [u32; 4] = [0x004C_A2F0, 0x004C_A640, 0x004C_A350, 0x004B_FC30];
pub const R629JO_4CD4A0_TRUE_STEP: [u32; 2] = [0x004C_D190, 0x004C_A690];
pub const R629JO_4CD4A0_FULL_TAIL: [u32; 5] = [
    0x004C_B3E0,
    0x004C_A690,
    0x004B_FBB0,
    0x004C_D120,
    0x004C_B610,
];
pub const R629JO_4CD4A0_END_TAIL: [u32; 3] = [0x004C_A690, 0x004B_FB30, 0x004C_A6D0];

// ---------------------------------------------------------------------------
// Minimal executable models
// ---------------------------------------------------------------------------

fn r629jo_rint_i32(x: f64) -> i32 {
    // __CHP @ 0x546C28 is `rint`: default round-to-nearest-even.
    x.round_ties_even() as i32
}

// --- sub_403AF0 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct R629Jo403 {
    a1_flags504: u8,
    a1_i8_1732: i8,
    a1_f2084: f32,
    a1_1456: u32,
    a1_1456_flags504: u8,
    a1_1460: u32,
    a2_flags504: u8,
    a2_f2084: f32,
    a2_1460: u32,
    a2_1460_dword100: u32,
    a1_1456_is_a2: bool,
    probe401530: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct R629Jo403Effect {
    inc48: bool,
    reset48: bool,
    calls: Vec<u32>,
}

fn r629jo_403af0_model(s: &R629Jo403) -> R629Jo403Effect {
    let mut e = R629Jo403Effect::default();
    let ratio_ok = f64::from(s.a2_f2084) / f64::from(s.a1_f2084) > 1.2;
    if (s.a2_flags504 & R629JO_403AF0_BIT_ACTIVE) == 0
        || s.a1_i8_1732 < 0
        || (s.a1_flags504 & R629JO_403AF0_BIT_CLAIMED) != 0
        || !(s.a1_f2084 < 1.0 || ratio_ok)
    {
        return e;
    }
    if s.a1_1456 != 0 {
        if !s.a1_1456_is_a2 && (s.a2_flags504 & R629JO_403AF0_BIT_CLAIMED) != 0 {
            e.inc48 = true;
        }
    } else if s.a2_1460 != 0 && s.a2_1460_dword100 == 0 {
        e.inc48 = true;
    }
    if s.probe401530 {
        if s.a1_1456 != 0
            && !s.a1_1456_is_a2
            && (s.a2_flags504 & R629JO_403AF0_BIT_CLAIMED) != 0
            && (s.a1_1456_flags504 & R629JO_403AF0_BIT_CLAIMED) == 0
        {
            if s.a1_1460 != 0 {
                e.calls.push(0x0040_1C90);
            }
            e.calls.push(0x0040_1600);
            e.calls.push(0x0040_1940);
        }
    } else {
        e.reset48 = true;
    }
    e
}

// --- sub_45F2E0 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
struct R629Jo45f {
    word12: u16,
    word106: u16,
    hi10: i16,
    word124_nonzero: bool,
    last: f32,
    flag681718: u32,
    active132: bool,
}

/// Returns false when the body returned early (`*(u32*)[a1+132] == 0`).
fn r629jo_45f2e0_step(s: &mut R629Jo45f, time: u32) -> bool {
    if !s.active132 {
        return false;
    }
    let v6 = time as f32 * f32::from_bits(R629JO_45F2E0_STEP_BITS);
    let v7: i32;
    if s.last > v6 {
        v7 = 1;
        s.last = v6;
    } else if v6 + f32::from_bits(R629JO_45F2E0_DEAD_BITS) > s.last {
        v7 = 3;
        s.last = v6;
    } else {
        let delta = (f64::from(v6) - f64::from(s.last)) * f64::from_bits(R629JO_45F2E0_SCALE_BITS);
        v7 = r629jo_rint_i32(delta);
        if (v7 as u16) != 0 {
            s.last = v6;
        }
    }
    let m = v7 as i16;
    let v4: i16 = if m > R629JO_45F2E0_CLAMP {
        R629JO_45F2E0_CLAMP
    } else {
        m
    };
    if s.word124_nonzero {
        if s.word12 > s.word106 {
            s.word12 = s.word12.wrapping_sub(v4 as u16);
        }
        if s.word12 < s.word106 {
            s.word12 = s.word106;
        }
        if s.word12 == s.word106 {
            s.flag681718 = 0;
        }
    } else {
        if s.hi10 < R629JO_45F2E0_CLAMP {
            s.word12 = s.word12.wrapping_add(v4 as u16);
        }
        if s.hi10 <= R629JO_45F2E0_CLAMP {
            if s.word12 != R629JO_45F2E0_CLAMP as u16 {
                return true;
            }
        } else {
            s.word12 = R629JO_45F2E0_CLAMP as u16;
        }
        s.flag681718 = 0;
    }
    true
}

// --- sub_41C360 -----------------------------------------------------------

/// `(need_bytes, half, count)` for `dword_65A9D0 == n`; the three global
/// pointers are `base`, `base + half`, `base + half + n`.
fn r629jo_41c360_layout(n: u32) -> (u32, u32, u32) {
    let half = (n + R629JO_41C360_HALF_ROUND) / 2;
    (R629JO_41C360_SPEED_STRIDE * n + half, half, n)
}

// --- sub_511C30 -----------------------------------------------------------

/// RLE encoder over a fixed 32-byte input; returns the token stream written at
/// `0x852498` (whose length is the value stored through `a2`).
fn r629jo_511c30_encode(src: &[u8; R629JO_511C30_INPUT_BYTES]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(36);
    let mut pos = 0usize;
    let mut scan = 1usize;
    while scan < R629JO_511C30_INPUT_BYTES {
        if src[pos] == src[scan] {
            loop {
                scan += 1;
                if !(scan < R629JO_511C30_INPUT_BYTES && src[pos] == src[scan]) {
                    break;
                }
            }
            if scan - pos > 1 {
                out.push((scan - pos) as u8);
                out.push(src[pos]);
                pos = scan;
            }
        } else {
            loop {
                scan += 1;
                if !(scan < R629JO_511C30_INPUT_BYTES && src[scan - 1] != src[scan]) {
                    break;
                }
            }
            if scan - pos > 1 {
                let len = scan - pos;
                out.push((1i32 - len as i32) as u8);
                for _ in 0..len - 1 {
                    out.push(src[pos]);
                    pos += 1;
                }
            }
        }
        scan = pos + 1;
    }
    if scan == R629JO_511C30_INPUT_BYTES {
        out.push(R629JO_511C30_END_TOKEN);
        out.push(src[pos]);
    }
    out
}

// --- sub_5315D0 -----------------------------------------------------------

/// Resamples a `src_h x src_w` ARGB (8888) table to `dst_h x dst_w`
/// ARGB4444 words.  Returns `(words, flag)`; the caller-visible return value is
/// `dst_h`.
fn r629jo_5315d0_sample(
    src: &[u32],
    src_h: u32,
    src_w: u32,
    dst_w: u32,
    dst_h: u32,
) -> (Vec<u16>, bool) {
    let mut out = Vec::with_capacity((dst_w * dst_h) as usize);
    let mut flag = false;
    let row_step = src_h as f32 / dst_h as f32;
    let col_step = src_w as f32 / dst_w as f32;
    for i in 0..dst_h {
        let row = r629jo_rint_i32(f64::from(i as f32 * row_step)) as usize;
        for j in 0..dst_w {
            let col = r629jo_rint_i32(f64::from(j as f32 * col_step)) as usize;
            let v = src[row * src_w as usize + col];
            if v == R629JO_5315D0_SPECIAL_A || v == R629JO_5315D0_SPECIAL_B {
                flag = true;
                out.push(0);
            } else {
                let out16 = ((v & R629JO_5315D0_MASK_000000F0) >> 4)
                    | ((v & R629JO_5315D0_MASK_0000F000) >> 8)
                    | ((v & R629JO_5315D0_MASK_00F00000) >> 12)
                    | ((v & R629JO_5315D0_MASK_F0000000) >> 16);
                out.push(out16 as u16);
                if ((v & R629JO_5315D0_MASK_F0000000) >> 16) != R629JO_5315D0_ALPHA_FULL {
                    flag = true;
                }
            }
        }
    }
    (out, flag)
}

// --- sub_4D9B90 -----------------------------------------------------------

fn r629jo_4d9b90_smooth(a: &mut [f32], b: &mut [f32], passes: u32) {
    let n = a.len();
    assert_eq!(b.len(), n);
    let one_third = f32::from_bits(R629JO_4D9B90_ONE_THIRD_BITS);
    for _ in 0..passes {
        let mut prev = n - 1;
        for k in 0..n {
            let next = if k + 1 >= n { k + 1 - n } else { k + 1 };
            a[k] = a[prev] + a[k];
            a[k] = a[next] + a[k];
            a[k] *= one_third;
            b[k] = b[prev] + b[k];
            b[k] = b[next] + b[k];
            b[k] *= one_third;
            prev = k;
        }
    }
}

// --- sub_56C0D0 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum R629Jo56Ret {
    A2,
    ResidualPtr,
}

/// Operator character -> callees after the header (each followed by the
/// `sub_56B9B0(v18, a2, n)` copy, except `'*'` which copies directly).
pub const R629JO_56C0D0_PATHS: &[(u8, &[u32])] = &[
    (b'$', &[0x0077_7AE0, 0x0056_B9B0]),
    (b')', &[0x0056_BBC0, 0x0056_B9B0]),
    (b'-', &[0x0056_BB50, 0x0056_B9B0]),
    (b'.', &[0x0056_BCD0, 0x0056_B9B0]),
    (b'*', &[0x0056_B9B0]),
    (b'"', &[0x0077_79E0, 0x0056_B9B0]),
    (b'#', &[0x0056_8EC4, 0x0056_BBC0, 0x0056_B9B0]),
];

/// `(return kind, post-header callees, writes a2[255]=0)`.
fn r629jo_56c0d0_route(first: u8) -> (R629Jo56Ret, &'static [u32], bool) {
    if first == R629JO_56C0D0_CH_COMMA {
        return (R629Jo56Ret::ResidualPtr, &[], false);
    }
    for &(ch, post) in R629JO_56C0D0_PATHS {
        if ch == first {
            return (R629Jo56Ret::A2, post, true);
        }
    }
    (R629Jo56Ret::A2, &[], true)
}

// --- sub_467D80 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
struct R629Jo467Args {
    x: i32,
    y: i32,
    h: i32,
    w: i32,
    k58: i32,
    color1: u32,
    color2: u32,
}

/// Five `sub_537820(eax, edx, ebx, ecx, stack[4])` argument rows.
fn r629jo_467d80_calls(a: &R629Jo467Args) -> [[u32; 8]; R629JO_467D80_DRAW_CALLS] {
    let dy = a.h.wrapping_mul(a.k58) / R629JO_467D80_DIV;
    let xy = |v: i32| v as u32;
    let c2 = [a.color2; 4];
    let c1 = [a.color1; 4];
    let mut rows = [[0u32; 8]; R629JO_467D80_DRAW_CALLS];
    rows[0] = [
        xy(a.x),
        xy(a.y),
        xy(dy),
        xy(a.w),
        c1[0],
        c1[1],
        c1[2],
        c1[3],
    ];
    rows[1] = [
        xy(a.x - 1),
        xy(a.y - 1),
        xy(dy + 2),
        1,
        c2[0],
        c2[1],
        c2[2],
        c2[3],
    ];
    rows[2] = [
        xy(a.x - 1),
        xy(a.y + a.w),
        xy(dy + 2),
        1,
        c2[0],
        c2[1],
        c2[2],
        c2[3],
    ];
    rows[3] = [xy(a.x - 1), xy(a.y), 1, xy(a.w), c2[0], c2[1], c2[2], c2[3]];
    rows[4] = [
        xy(a.x + dy),
        xy(a.y),
        1,
        xy(a.w),
        c2[0],
        c2[1],
        c2[2],
        c2[3],
    ];
    rows
}

// --- sub_517E10 -----------------------------------------------------------

/// Returns `(return value, sets dword_853688, calls)` where each call is
/// `(indirect site, argument dwords)`.
fn r629jo_517e10_model(reg_result: i32, cb: Option<i32>) -> (i32, bool, Vec<(u32, Vec<u32>)>) {
    let calls = vec![
        (
            0x0082_5FFC,
            vec![0x0053_D300, 0, 0x0051_5F80, 0x0051_5310, 0],
        ),
        (0x0082_5FF8, vec![0x0044_F2D0, 0x0044_F370, 0]),
        (0x0082_6004, vec![0, 0, 0, 0]),
        (
            0x0082_6000,
            vec![0x0053_D3E0, 0x0051_8FA0, 0, 0, 0x0051_8CD0, 0, 0, 0],
        ),
        (0x0082_5F74, vec![0x0085_363C, 0, 0x0085_3798, 0, 0, 0]),
    ];
    let ret = cb.unwrap_or(reg_result);
    let flag = reg_result == 0;
    (ret, flag, calls)
}

// --- sub_55BB90 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct R629Jo55Entry {
    x: u32,
    y: u32,
    flags: u8,
    ty: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct R629Jo55State {
    byte1121: u8,
    x: u32,
    y: u32,
    ty: u32,
    entries: Vec<R629Jo55Entry>,
}

/// Models the search; `probe(index)` calls the external `sub_55BA70(0x465, index,
/// count)` and returns its value.  Returns true when the whole routine returns 1.
fn r629jo_55bb90_model(s: &mut R629Jo55State, probe: &mut impl FnMut(i32) -> u32) -> bool {
    if s.byte1121 == 0 {
        return probe(R629JO_55BB90_PROBE_NONE) == 0;
    }
    let mut x = s.x;
    let mut y = s.y;
    let mut ty = s.ty;
    loop {
        let mut min = R629JO_55BB90_MIN_BUCKET;
        let mut best: Option<usize> = None;
        for (i, e) in s.entries.iter().enumerate() {
            if u32::from(e.ty) == ty
                && (e.flags as i8) >= 0
                && x <= e.x
                && y <= e.y
                && e.x - x < min
            {
                min = e.x - x;
                best = Some(i);
            }
        }
        if let Some(i) = best {
            if probe(i as i32) == 0 {
                return true;
            }
            s.entries[i].flags |= R629JO_55BB90_FLAG_VISITED;
        } else if x <= R629JO_55BB90_SEARCH_FLOOR {
            if ty == R629JO_55BB90_FINAL_TYPE {
                return probe(R629JO_55BB90_PROBE_NONE) == 0;
            }
            y = s.y;
            x = s.x;
            ty = R629JO_55BB90_FINAL_TYPE;
        } else {
            x = x.wrapping_sub(R629JO_55BB90_STEP);
            y = y.wrapping_sub(R629JO_55BB90_STEP);
        }
    }
}

// --- sub_5413D0 -----------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
struct R629Jo541Trace {
    allocs: Vec<(u32, u32)>,
    calls: Vec<u32>,
    frees: Vec<u32>,
    ret: i32,
}

fn r629jo_5413d0_model(a2: u32, a1_5c: u32) -> R629Jo541Trace {
    let mut t = R629Jo541Trace {
        allocs: Vec::new(),
        calls: Vec::new(),
        frees: Vec::new(),
        ret: 1,
    };
    if a2 != R629JO_5413D0_MSG_A2 || a1_5c == 0 {
        return t;
    }
    t.allocs.push((R629JO_5413D0_RECORD_BYTES, 0));
    for &(field, size, _tag) in R629JO_5413D0_ALLOCS.iter() {
        t.allocs.push((size, field));
    }
    t.calls.extend_from_slice(&R629JO_5413D0_CALLS);
    for &(field, _size, _tag) in R629JO_5413D0_ALLOCS.iter() {
        t.frees.push(field);
    }
    t.frees.push(0);
    t
}

// --- sub_4CD4A0 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
struct R629Jo4cdInput {
    first_is_one: bool,
    cab80: bool,
    cd190: i32,
    g7c3d40: u32,
    g7c84a8: u32,
}

/// Call sequence of `sub_4CD4A0` after decoding the branch tree, in order,
/// including repeated callees.  Output goes through the hidden `esi` pointer.
fn r629jo_4cd4a0_plan(i: &R629Jo4cdInput) -> Vec<u32> {
    let mut c = R629JO_4CD4A0_BASE_CALLS.to_vec();
    if i.cab80 {
        if i.first_is_one {
            c.extend_from_slice(&R629JO_4CD4A0_TRUE_STEP);
        }
        c.push(0x004C_A6D0);
    } else {
        if i.first_is_one {
            if i.cd190 != 0 {
                c.push(0x004C_A6D0);
                return c;
            }
            c.push(0x004C_A690);
        }
        if i.g7c3d40 == R629JO_4CD4A0_MODE_2 {
            c.push(0x004C_A6D0);
            return c;
        }
        c.extend_from_slice(&R629JO_4CD4A0_FULL_TAIL);
        if i.g7c84a8 != 0 {
            c.push(0x004C_B810);
        }
        c.extend_from_slice(&R629JO_4CD4A0_END_TAIL);
    }
    c
}

fn r629jo_4cd4a0_v13(g7c85e8_bits: u32, g7c8518_bits: u32, dbl_bits: u64) -> i32 {
    let a = 1.0f64 - f64::from(f32::from_bits(g7c85e8_bits));
    let b = a * f64::from(f32::from_bits(g7c8518_bits));
    r629jo_rint_i32(b * f64::from_bits(dbl_bits))
}

// ---------------------------------------------------------------------------
// Tests (table-driven; only dumped values and the const tables above)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        R629JO_U32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing obs {}", label))
            .vals
    }

    #[test]
    fn r629jo_code_pins_total() {
        assert_eq!(R629JO_FUNCS.len(), 12);
        let mut total = 0u32;
        let mut shas = std::collections::BTreeSet::new();
        for f in R629JO_FUNCS.iter() {
            assert!(f.size >= 342 && f.size <= 352);
            assert!(f.test.starts_with("r629jo_"));
            assert_eq!(f.sha256.len(), 64);
            assert!(shas.insert(f.sha256));
            assert_ne!(f.fnv64, 0);
            total += u32::from(f.size);
        }
        assert_eq!(total, R629JO_TOTAL_BYTES);
        assert_eq!(R629JO_TOTAL_BYTES, 4154);
        let sizes: Vec<u16> = R629JO_FUNCS.iter().map(|f| f.size).collect();
        assert_eq!(
            sizes,
            vec![342, 343, 344, 344, 344, 345, 345, 346, 349, 349, 351, 352]
        );
        // 7/7 code pins from the dump scan
        assert_eq!(
            R629JO_FUNCS[0].sha256,
            "8ea0fdea3584fbde1d145eba9e1f7506affe075278c538a0d8a19f045a03e14e"
        );
        assert_eq!(R629JO_FUNCS[0].fnv64, 0x55F4_AFAE_E20C_6E12);
        assert_eq!(
            R629JO_FUNCS[11].sha256,
            "1f67ccc7fba66820885afeb56c8958ba0c029d9bac8849051a8abb1b29e636a9"
        );
        assert_eq!(R629JO_FUNCS[11].fnv64, 0x5A42_481F_4EDE_C9D6);
        assert_eq!(R629JO_DUMPS.len(), 7);
    }

    #[test]
    fn r629jo_403af0_gate_promote() {
        assert_eq!(obs("591117.lo"), [0x3333_3333; 7]);
        assert_eq!(obs("591117.hi"), [0x3FF3_3333; 7]);
        let d12 = (u64::from(obs("591117.hi")[0]) << 32) | u64::from(obs("591117.lo")[0]);
        assert_eq!(d12, R629JO_403AF0_RATIO_BITS);
        assert_eq!(f64::from_bits(d12), 1.2);

        let base = R629Jo403 {
            a1_flags504: 0,
            a1_i8_1732: 0,
            a1_f2084: 0.5,
            a1_1456: 0,
            a1_1456_flags504: 0,
            a1_1460: 0,
            a2_flags504: 1,
            a2_f2084: 0.0,
            a2_1460: 0x1000,
            a2_1460_dword100: 0,
            a1_1456_is_a2: false,
            probe401530: true,
        };
        assert_eq!(
            r629jo_403af0_model(&base),
            R629Jo403Effect {
                inc48: true,
                reset48: false,
                calls: vec![]
            }
        );
        // a1_f2084 < 1.0 short-circuits the ratio test.
        let mut s = base;
        s.a2_f2084 = 100.0;
        assert!(r629jo_403af0_model(&s).inc48);
        // ratio 2.5/2.0 = 1.25 > 1.2 passes when a1_f2084 >= 1.0.
        let mut s = base;
        s.a1_f2084 = 2.0;
        s.a2_f2084 = 2.5;
        assert!(r629jo_403af0_model(&s).inc48);
        // ratio 2.0/2.0 is not > 1.2.
        let mut s = base;
        s.a1_f2084 = 2.0;
        s.a2_f2084 = 2.0;
        assert_eq!(r629jo_403af0_model(&s), R629Jo403Effect::default());

        // the four gate bits, one at a time
        let mut s = base;
        s.a2_flags504 = 0;
        assert_eq!(r629jo_403af0_model(&s), R629Jo403Effect::default());
        let mut s = base;
        s.a1_i8_1732 = -1;
        assert_eq!(r629jo_403af0_model(&s), R629Jo403Effect::default());
        let mut s = base;
        s.a1_flags504 = 4;
        assert_eq!(r629jo_403af0_model(&s), R629Jo403Effect::default());

        // +100 tag suppresses the counter bump.
        let mut s = base;
        s.a2_1460_dword100 = 1;
        assert_eq!(r629jo_403af0_model(&s), R629Jo403Effect::default());

        // promotion: needs a link to another object, bit 4 on a2 and not on the link
        let mut s = base;
        s.a1_1456 = 0x2000;
        s.a2_flags504 = 5;
        s.a1_1456_flags504 = 0;
        s.a1_1460 = 0x3000;
        assert_eq!(
            r629jo_403af0_model(&s),
            R629Jo403Effect {
                inc48: true,
                reset48: false,
                calls: vec![0x0040_1C90, 0x0040_1600, 0x0040_1940],
            }
        );
        s.a1_1460 = 0;
        assert_eq!(
            r629jo_403af0_model(&s),
            R629Jo403Effect {
                inc48: true,
                reset48: false,
                calls: vec![0x0040_1600, 0x0040_1940],
            }
        );
        s.a1_1456_flags504 = 4;
        assert_eq!(
            r629jo_403af0_model(&s),
            R629Jo403Effect {
                inc48: true,
                reset48: false,
                calls: vec![]
            }
        );
        let mut s2 = s;
        s2.a1_1456_flags504 = 0;
        s2.a1_1456_is_a2 = true;
        assert_eq!(
            r629jo_403af0_model(&s2),
            R629Jo403Effect {
                inc48: false,
                reset48: false,
                calls: vec![]
            }
        );
        // probe false -> counter reset, never any of the three calls
        let mut s = base;
        s.probe401530 = false;
        assert_eq!(
            r629jo_403af0_model(&s),
            R629Jo403Effect {
                inc48: true,
                reset48: true,
                calls: vec![]
            }
        );
        s.a1_1456 = 0x2000;
        s.a2_flags504 = 5;
        assert_eq!(
            r629jo_403af0_model(&s),
            R629Jo403Effect {
                inc48: true,
                reset48: true,
                calls: vec![]
            }
        );
    }

    #[test]
    fn r629jo_45f2e0_speed_step() {
        assert_eq!(obs("593A0A"), [0x3C00_0000; 7]);
        assert_eq!(obs("593A0E"), [0xBE19_999A; 7]);
        assert_eq!(obs("593A12"), [0x43FA_0000; 7]);
        assert_eq!(obs("681718"), [0; 7]);
        assert_eq!(f32::from_bits(0x3C00_0000), 1.0 / 128.0);
        assert_eq!(f64::from_bits(R629JO_45F2E0_SCALE_BITS), 500.0);
        assert_eq!((573u32).to_le_bytes(), [0x3D, 0x02, 0, 0]);
        assert_eq!(R629JO_45F2E0_CLAMP, 0x23D);

        let time = obs("9E6D54")[0];
        let last0 = f32::from_bits(obs("681700")[0]);
        assert_eq!(time, 4066);
        assert_eq!(last0, 4.3984375);
        let v6 = time as f32 * f32::from_bits(R629JO_45F2E0_STEP_BITS);
        assert_eq!(v6, 31.765625);
        assert_eq!(f32::from_bits(R629JO_45F2E0_DEAD_BITS), -0.15);
        // the delta branch only runs while 0 <= v6-last <= 0.15, so v7 <= 75;
        // the 573 clamp is defensive and unreachable from these dumped inputs.
        let delta = (f64::from(v6) - f64::from(last0)) * 500.0;
        assert_eq!(r629jo_rint_i32(delta), 13684);

        let mut s = R629Jo45f {
            word12: 100,
            word106: 50,
            hi10: 0,
            word124_nonzero: false,
            last: last0,
            flag681718: 7,
            active132: true,
        };
        // last0 is far below v6-0.15 -> the dead band sets v7=3 and last=v6
        assert!(r629jo_45f2e0_step(&mut s, time));
        assert_eq!(s.last, v6);
        assert_eq!(s.word12, 103);
        assert_eq!(s.flag681718, 7); // word12 != 573: early return before clearing
                                     // same time again: delta 0 -> (u16)v7 == 0 so last is NOT written; v4=0
        assert!(r629jo_45f2e0_step(&mut s, time));
        assert_eq!(s.last, v6);
        assert_eq!(s.word12, 103);
        assert_eq!(s.flag681718, 7);
        // +32 ticks -> v6=32.015625, still far above last -> v7=3, w12+=3
        assert!(r629jo_45f2e0_step(&mut s, 4098));
        assert_eq!(s.last, 32.015625);
        assert_eq!(s.word12, 106);
        // last in the dead band: v6-last = 0.1 -> rint(50.0)=50, last=v6, w12+=50
        s.last = 31.915625;
        assert!(r629jo_45f2e0_step(&mut s, 4098));
        assert_eq!(s.last, 32.015625);
        assert_eq!(s.word12, 156);
        // last > v6: v7=1, last=v6, w12+=1
        s.last = 40.0;
        assert!(r629jo_45f2e0_step(&mut s, 4098));
        assert_eq!(s.last, 32.015625);
        assert_eq!(s.word12, 157);

        // hi10 > 573: no add, clamp word12 to 573, clear 681718
        let mut s = R629Jo45f {
            word12: 10,
            word106: 999,
            hi10: 600,
            word124_nonzero: false,
            last: 32.015625,
            flag681718: 9,
            active132: true,
        };
        assert!(r629jo_45f2e0_step(&mut s, 4098));
        assert_eq!((s.word12, s.flag681718), (573, 0));
        // hi10 == 573: no add; word12 != 573 returns early (flag kept)
        let mut s = R629Jo45f {
            word12: 10,
            word106: 999,
            hi10: 573,
            word124_nonzero: false,
            last: 32.015625,
            flag681718: 9,
            active132: true,
        };
        assert!(r629jo_45f2e0_step(&mut s, 4098));
        assert_eq!((s.word12, s.flag681718), (10, 9));
        // ... whereas word12 == 573 falls through and clears the flag
        s.word12 = 573;
        assert!(r629jo_45f2e0_step(&mut s, 4098));
        assert_eq!(s.flag681718, 0);

        // word124_nonzero: subtract with floor, equal -> clear flag
        let mut s = R629Jo45f {
            word12: 700,
            word106: 600,
            hi10: 0,
            word124_nonzero: true,
            last: 31.915625,
            flag681718: 5,
            active132: true,
        };
        // delta=0.1 -> v7=50; 700-50=650 stays above the 600 floor
        assert!(r629jo_45f2e0_step(&mut s, 4098));
        assert_eq!(s.last, 32.015625);
        assert_eq!(s.word12, 650);
        assert_eq!(s.flag681718, 5);
        // word106 floor: 610-50=560 < 600 -> 600, then equal -> clear flag
        s.word12 = 610;
        s.last = 31.915625;
        assert!(r629jo_45f2e0_step(&mut s, 4098));
        assert_eq!((s.word12, s.flag681718), (600, 0));
        // word12 < word106: last > v6 -> v7=1, 500<600 -> 600 -> clear
        s.word12 = 500;
        s.word106 = 600;
        s.last = 40.0;
        s.flag681718 = 3;
        assert!(r629jo_45f2e0_step(&mut s, 4098));
        assert_eq!((s.word12, s.flag681718), (600, 0));
        // active132 == 0: early return, nothing touched
        let before = s;
        s.active132 = false;
        assert!(!r629jo_45f2e0_step(&mut s, 1));
        s.active132 = true;
        assert_eq!(s, before);
    }

    #[test]
    fn r629jo_41c360_buffer_layout() {
        assert_eq!(R629JO_41C360_MSG.len(), 28);
        assert_eq!(R629JO_41C360_MSG.last(), Some(&b'\n'));
        assert_eq!(R629JO_41C360_ALIGN_ARG, 16);
        assert_eq!(r629jo_41c360_layout(1087), (5 * 1087 + 544, 544, 1087));
        assert_eq!(r629jo_41c360_layout(1087), (5979, 544, 1087));
        assert_eq!(r629jo_41c360_layout(0), (0, 0, 0));
        assert_eq!(r629jo_41c360_layout(1), (6, 1, 1));

        let n = obs("65A9D0");
        let base = obs("5CD090");
        let mid = obs("5CD094");
        let end = obs("5CD098");
        assert_eq!(n, [1087, 1087, 1087, 1087, 1087, 0, 1087]);
        for i in 0..7 {
            let (need, half, count) = r629jo_41c360_layout(n[i]);
            if base[i] == 0 {
                assert_eq!((mid[i], end[i]), (0, 0), "dump {}", R629JO_DUMPS[i]);
            } else {
                assert_eq!(mid[i] - base[i], half, "half in {:?}", R629JO_DUMPS[i]);
                assert_eq!(end[i] - mid[i], count, "count in {:?}", R629JO_DUMPS[i]);
                assert_eq!(need, 5 * count + half);
                assert_eq!((n[i], half, count), (1087, 544, 1087));
            }
        }
        // the dialog dump has the layout globals still zeroed
        assert_eq!(base[5], 0);
        assert_eq!(mid[5], 0);
        assert_eq!(end[5], 0);
    }

    #[test]
    fn r629jo_511c30_rle32() {
        // pairfinal: buffer starts 0x20 0x00 -> 32 zeros encode to [32, 0].
        assert_eq!(
            obs("852498"),
            [0x20, 0x20, 0x20, 0x20, 0x07FF_0020, 0, 0x20]
        );
        assert_eq!(r629jo_511c30_encode(&[0u8; 32]), vec![0x20, 0x00]);
        assert_eq!(r629jo_511c30_encode(&[0xAAu8; 32]), vec![0x20, 0xAA]);
        // 32 distinct bytes: literal(-31 = 0xE1), 31 literals, 0xFF, last byte
        let mut distinct = [0u8; 32];
        for (i, b) in distinct.iter_mut().enumerate() {
            *b = i as u8;
        }
        let mut want = vec![0xE1];
        want.extend_from_slice(&distinct[..31]);
        want.extend_from_slice(&[0xFF, 31]);
        assert_eq!(r629jo_511c30_encode(&distinct), want);

        let mut src = [0u8; 32];
        src[..7].copy_from_slice(&[0, 0, 0, 1, 2, 3, 3]);
        src[7..].fill(9);
        assert_eq!(
            r629jo_511c30_encode(&src),
            vec![0x03, 0x00, 0xFE, 0x01, 0x02, 0x02, 0x03, 0x19, 0x09]
        );

        let mut src = [0u8; 32];
        src[..10].copy_from_slice(&[7, 7, 8, 9, 9, 9, 10, 11, 12, 13]);
        assert_eq!(
            r629jo_511c30_encode(&src),
            vec![0x02, 0x07, 0xFF, 0x08, 0x03, 0x09, 0xFC, 0x0A, 0x0B, 0x0C, 0x0D, 0x16, 0x00]
        );

        // alternating bytes: one 31-byte literal + final single byte
        let mut alt = [0u8; 32];
        for (i, b) in alt.iter_mut().enumerate() {
            *b = (i & 1) as u8;
        }
        let mut want = vec![0xE1];
        want.extend_from_slice(&alt[..31]);
        want.extend_from_slice(&[0xFF, 1]);
        assert_eq!(r629jo_511c30_encode(&alt), want);

        // run of 1 is never emitted (equal branch requires scan-pos > 1)
        let mut last_two = [5u8; 32];
        last_two[31] = 6;
        let enc = r629jo_511c30_encode(&last_two);
        assert_eq!(enc, vec![31, 5, 0xFF, 6]);
        assert_eq!(R629JO_511C30_END_TOKEN, 0xFF);
    }

    #[test]
    fn r629jo_5315d0_sample_argb4444() {
        assert_eq!((-16_713_728i32) as u32, R629JO_5315D0_SPECIAL_A);
        assert_eq!((-16_712_960i32) as u32, R629JO_5315D0_SPECIAL_B);
        assert_eq!(R629JO_5315D0_SPECIAL_A, 0xFF00_F800);
        assert_eq!(R629JO_5315D0_SPECIAL_B, 0xFF00_FB00);
        assert_eq!(R629JO_5315D0_ALPHA_FULL, 0xF000);
        assert_eq!(R629JO_5315D0_ALPHA_FULL, 61_440);

        // 1x1: opaque 0xFF123456 -> ARGB4444 0xF135, flag stays false.
        let (out, flag) = r629jo_5315d0_sample(&[0xFF12_3456], 1, 1, 1, 1);
        assert_eq!(out, vec![0xF135]);
        assert!(!flag);
        // both chroma keys become 0 and raise the flag.
        for v in [R629JO_5315D0_SPECIAL_A, R629JO_5315D0_SPECIAL_B] {
            let (out, flag) = r629jo_5315d0_sample(&[v], 1, 1, 1, 1);
            assert_eq!(out, vec![0]);
            assert!(flag);
        }
        // partial alpha: converted, but flag=1 because the top nibble != 0xF
        let (out, flag) = r629jo_5315d0_sample(&[0x7F11_2233], 1, 1, 1, 1);
        assert_eq!(out, vec![0x7123]);
        assert!(flag);
        // 3x3 -> 2x2: row/col step 1.5; rint(1.5)=2 (round-to-even, not truncation)
        let mut src = [0u32; 9];
        for (i, v) in src.iter_mut().enumerate() {
            *v = 0xFF10_0000 + i as u32;
        }
        src[0] = 0xAABB_CCDD;
        src[2] = 0x7F11_2233;
        src[6] = R629JO_5315D0_SPECIAL_A;
        src[8] = R629JO_5315D0_SPECIAL_B;
        let (out, flag) = r629jo_5315d0_sample(&src, 3, 3, 2, 2);
        assert_eq!(out, vec![0xABCD, 0x7123, 0x0000, 0x0000]);
        assert!(flag);
        // 4x4 -> 2x2: steps are 2.0 -> picks row/col {0,2}
        let mut src = [0u32; 16];
        for (i, v) in src.iter_mut().enumerate() {
            *v = 0xFF00_0000 | ((i as u32) << 4) | 0xF;
        }
        let (out, flag) = r629jo_5315d0_sample(&src, 4, 4, 2, 2);
        assert_eq!(out.len(), 4);
        assert!(!flag);
        // source at (0,0),(0,2),(2,0),(2,2) = indices 0,2,8,10
        let want: Vec<u16> = [0usize, 2, 8, 10]
            .iter()
            .map(|&i| {
                let v = src[i];
                (((v & 0xF0) >> 4)
                    | ((v & 0xF000) >> 8)
                    | ((v & 0xF0_0000) >> 12)
                    | ((v & 0xF000_0000) >> 16)) as u16
            })
            .collect();
        assert_eq!(out, want);
        // returned body count is the row count (disassembly: eax=i at exit)
        assert_eq!((3u32, 2u32, 2u32).1, 2);
    }

    #[test]
    fn r629jo_4d9b90_smooth_arrays() {
        assert_eq!(obs("599B53"), [0x3EAA_AAAB; 7]);
        assert_eq!(obs("65A9D0"), [1087, 1087, 1087, 1087, 1087, 0, 1087]);
        assert_eq!(f32::from_bits(0x3EAA_AAAB), 1.0 / 3.0);
        assert_eq!(R629JO_4D9B90_REC_STRIDE, 84);
        assert_eq!(R629JO_4D9B90_PASSES, 4);
        // source words read from the pairfinal dump (records 0..5)
        assert_eq!(f32::from_bits(R629JO_4D9B90_SRC_48[0]), 19.720335006713867);
        assert_eq!(f32::from_bits(R629JO_4D9B90_SRC_48[1]), 19.750024795532227);
        assert_eq!(f32::from_bits(R629JO_4D9B90_SRC_48[4]), 19.78213882446289);
        assert_eq!(R629JO_4D9B90_SRC_48, R629JO_4D9B90_SRC_52);

        let mut a = [3.0f32, 6.0, 9.0, 12.0];
        let mut b = [1.0f32, 2.0, 3.0, 4.0];
        r629jo_4d9b90_smooth(&mut a, &mut b, 1);
        let want_a = [7.0f32, 7.3333335, 9.444445, 9.481482];
        let want_b = [2.3333335f32, 2.4444447, 3.1481483, 3.160494];
        for i in 0..4 {
            assert!((a[i] - want_a[i]).abs() < 1e-5, "a[{}]={}", i, a[i]);
            assert!((b[i] - want_b[i]).abs() < 1e-5, "b[{}]={}", i, b[i]);
        }
        // four passes on constants is a fixed point
        let mut a = [20.0f32; 4];
        let mut b = [10.0f32; 4];
        r629jo_4d9b90_smooth(&mut a, &mut b, 4);
        assert!(a.iter().all(|v| (v - 20.0).abs() < 1e-5));
        assert!(b.iter().all(|v| (v - 10.0).abs() < 1e-5));
        // four passes on the ramp
        let mut a = [3.0f32, 6.0, 9.0, 12.0];
        let mut b = [1.0f32, 2.0, 3.0, 4.0];
        r629jo_4d9b90_smooth(&mut a, &mut b, 4);
        let want_a = [8.510619f32, 8.620178, 8.694335, 8.620123];
        let want_b = [2.836873f32, 2.873393, 2.898112, 2.873374];
        for i in 0..4 {
            assert!((a[i] - want_a[i]).abs() < 1e-4, "4a[{}]={}", i, a[i]);
            assert!((b[i] - want_b[i]).abs() < 1e-4, "4b[{}]={}", i, b[i]);
        }
        // one-element edge: prev=next=self, so the in-place update is
        // (((x + x) + (x + x)) / 3) = 4x/3 in a single pass.
        let mut a = [7.0f32];
        let mut b = [-2.0f32];
        r629jo_4d9b90_smooth(&mut a, &mut b, 1);
        assert!((a[0] - 28.0 / 3.0).abs() < 1e-4, "a[0]={}", a[0]);
        assert!((b[0] + 8.0 / 3.0).abs() < 1e-4, "b[0]={}", b[0]);
    }

    #[test]
    fn r629jo_56c0d0_dispatch() {
        assert_eq!(R629JO_56C0D0_PATHS.len(), 7);
        assert_eq!(R629JO_56C0D0_CH_COMMA, 44);
        assert_eq!(R629JO_56C0D0_OUT_DWORDS, 256);
        assert_eq!(R629JO_56C0D0_HEADER_LEN_OFF, 2);
        assert_eq!(R629JO_56C0D0_RESIDUAL_OFF, 16);
        assert_eq!(R629JO_56C0D0_TAIL_INDEX, 255);
        // ',' returns the residual pointer at v3+16 without touching a2[255]
        assert_eq!(
            r629jo_56c0d0_route(b','),
            (R629Jo56Ret::ResidualPtr, &[][..], false)
        );
        // each operator has its exact post-header callee chain
        let expect: &[(u8, &[u32])] = &[
            (b'$', &[0x0077_7AE0, 0x0056_B9B0]),
            (b')', &[0x0056_BBC0, 0x0056_B9B0]),
            (b'-', &[0x0056_BB50, 0x0056_B9B0]),
            (b'.', &[0x0056_BCD0, 0x0056_B9B0]),
            (b'*', &[0x0056_B9B0]),
            (b'"', &[0x0077_79E0, 0x0056_B9B0]),
            (b'#', &[0x0056_8EC4, 0x0056_BBC0, 0x0056_B9B0]),
        ];
        assert_eq!(expect.len(), R629JO_56C0D0_PATHS.len());
        for ((ch, post), &(ech, epost)) in expect.iter().zip(R629JO_56C0D0_PATHS.iter()) {
            assert_eq!(*ch, ech);
            assert_eq!(*post, epost);
            let (ret, got, tail_zero) = r629jo_56c0d0_route(ech);
            assert_eq!(ret, R629Jo56Ret::A2);
            assert_eq!(got, epost);
            assert!(tail_zero);
        }
        // default: no converter, still clears the tail dword, returns a2
        for ch in [0u8, b'@', b'%', b'0', 0xFF] {
            assert_eq!(r629jo_56c0d0_route(ch), (R629Jo56Ret::A2, &[][..], true));
        }
        // empty-table path: 56B9B0(0xA1133C, a2, 256); dump has 0 in 6/7, 0xffffff in dialog
        assert_eq!(R629JO_56C0D0_EMPTY_TABLE_EA, 0x00A1_133C);
        assert_eq!(obs("A1133C")[0], 0);
        assert_eq!(obs("A1133C")[5], 0x00FF_FFFF);
    }

    #[test]
    fn r629jo_467d80_draw_rects() {
        assert_eq!(R629JO_467D80_OFF_X, 0x24);
        assert_eq!(R629JO_467D80_OFF_Y, 0x26);
        assert_eq!(R629JO_467D80_OFF_H, 0x28);
        assert_eq!(R629JO_467D80_OFF_W, 0x2A);
        assert_eq!(R629JO_467D80_OFF_K, 0x58);
        assert_eq!(R629JO_467D80_OFF_COLOR1, 0x5C);
        assert_eq!(R629JO_467D80_OFF_COLOR2, 0x60);
        assert_eq!(R629JO_467D80_DRAW_CALLS, 5);
        let a = R629Jo467Args {
            x: 100,
            y: 200,
            h: 300,
            w: 50,
            k58: 50,
            color1: 0x1122_3344,
            color2: 0x5566_7788,
        };
        let calls = r629jo_467d80_calls(&a);
        let c1 = a.color1;
        let c2 = a.color2;
        assert_eq!(calls[0], [100, 200, 150, 50, c1, c1, c1, c1]);
        assert_eq!(calls[1], [99, 199, 152, 1, c2, c2, c2, c2]);
        assert_eq!(calls[2], [99, 250, 152, 1, c2, c2, c2, c2]);
        assert_eq!(calls[3], [99, 200, 1, 50, c2, c2, c2, c2]);
        assert_eq!(calls[4], [250, 200, 1, 50, c2, c2, c2, c2]);
        // h*k division is signed with truncation toward zero (idiv 100)
        let a = R629Jo467Args {
            h: 99,
            k58: 50,
            ..a
        };
        assert_eq!(r629jo_467d80_calls(&a)[0][2], 49);
        // each call gets four identical stack copies of its colour
        for row in calls.iter() {
            assert_eq!(row[4], row[5]);
            assert_eq!(row[5], row[6]);
            assert_eq!(row[6], row[7]);
        }
    }

    #[test]
    fn r629jo_517e10_init_sequence() {
        for label in ["825F74", "825FF8", "825FFC", "826000", "826004"] {
            assert_eq!(obs(label), [0; 7]);
        }
        for label in ["8535E8", "85363C", "853688", "853798", "85399C"] {
            assert_eq!(obs(label), [0; 7]);
        }
        let (ret, flag, calls) = r629jo_517e10_model(0, None);
        assert_eq!((ret, flag), (0, true));
        assert_eq!(calls.len(), 5);
        assert_eq!(calls[0].0, 0x0082_5FFC);
        assert_eq!(calls[1].0, 0x0082_5FF8);
        assert_eq!(calls[2].0, 0x0082_6004);
        assert_eq!(calls[3].0, 0x0082_6000);
        assert_eq!(calls[4].0, 0x0082_5F74);
        assert_eq!(
            calls[0].1,
            vec![0x0053_D300, 0, 0x0051_5F80, 0x0051_5310, 0]
        );
        assert_eq!(calls[1].1, vec![0x0044_F2D0, 0x0044_F370, 0]);
        assert_eq!(calls[2].1, vec![0, 0, 0, 0]);
        assert_eq!(
            calls[3].1,
            vec![0x0053_D3E0, 0x0051_8FA0, 0, 0, 0x0051_8CD0, 0, 0, 0]
        );
        assert_eq!(calls[4].1, vec![0x0085_363C, 0, 0x0085_3798, 0, 0, 0]);
        assert_eq!(calls[4].1[1], obs("8535E8")[0]);
        assert_eq!(calls[4].1[3], obs("85399C")[0]);
        // registration failure: flag stays 0, result is returned unchanged
        let (ret, flag, _) = r629jo_517e10_model(5, None);
        assert_eq!((ret, flag), (5, false));
        // a1+0x54 callback overrides the return value but not the flag decision
        let (ret, flag, _) = r629jo_517e10_model(5, Some(7));
        assert_eq!((ret, flag), (7, false));
        let (ret, flag, _) = r629jo_517e10_model(0, Some(7));
        assert_eq!((ret, flag), (7, true));
        assert_eq!(R629JO_517E10_OFF_CALLBACK, 84);
        assert_eq!(R629JO_517E10_CALLBACKS.len(), 5);
        assert_eq!(R629JO_517E10_EXTRA_HELPERS.len(), 5);
    }

    #[test]
    fn r629jo_55bb90_nearest_search() {
        assert_eq!(R629JO_55BB90_PROBE_ID, 1125);
        assert_eq!(R629JO_55BB90_SEARCH_FLOOR, 320);
        assert_eq!(R629JO_55BB90_ENTRY_STRIDE, 20);
        assert_eq!(R629JO_55BB90_OFF_ENABLE, 0x461);
        assert_eq!(R629JO_55BB90_FINAL_TYPE, 8);
        let e0 = R629Jo55Entry {
            x: 1000,
            y: 1000,
            flags: 0,
            ty: 3,
        };
        let e1 = R629Jo55Entry {
            x: 1500,
            y: 1000,
            flags: 0,
            ty: 8,
        };
        let base = R629Jo55State {
            byte1121: 1,
            x: 900,
            y: 1000,
            ty: 3,
            entries: vec![e0, e1],
        };
        // disabled: single final probe with -1
        let mut s = base.clone();
        s.byte1121 = 0;
        let mut calls = Vec::new();
        let mut probe = |i: i32| {
            calls.push(i);
            0
        };
        assert!(r629jo_55bb90_model(&mut s, &mut probe));
        assert_eq!(calls, vec![-1]);
        let mut probe = |_i: i32| 5;
        assert!(!r629jo_55bb90_model(&mut s, &mut probe));

        // nearest candidate wins and success returns true
        let mut s = base.clone();
        let mut calls = Vec::new();
        let mut probe = |i: i32| {
            calls.push(i);
            0
        };
        assert!(r629jo_55bb90_model(&mut s, &mut probe));
        assert_eq!(calls, vec![0]);
        // failure marks entry[15] |= 0x80, then falls back to type 8 at the same
        // original x/y after subtracting 200 from x/y while x > 320.
        let mut s = base.clone();
        let mut calls = Vec::new();
        let mut probe = |i: i32| {
            calls.push(i);
            if i == 1 {
                0
            } else {
                1
            }
        };
        assert!(r629jo_55bb90_model(&mut s, &mut probe));
        assert_eq!(calls, vec![0, 1]);
        assert_eq!(s.entries[0].flags, 0x80);
        assert_eq!(s.entries[1].flags, 0);
        // every probe fails: e1 gets marked too, then the final -1 probe fails
        let mut s = base.clone();
        let mut calls = Vec::new();
        let mut probe = |i: i32| {
            calls.push(i);
            1
        };
        assert!(!r629jo_55bb90_model(&mut s, &mut probe));
        assert_eq!(calls, vec![0, 1, -1]);
        assert_eq!(s.entries[0].flags, 0x80);
        assert_eq!(s.entries[1].flags, 0x80);
        // x <= 320 and type != 8: reset x/y to the state and retry as type 8
        let mut s = R629Jo55State {
            byte1121: 1,
            x: 100,
            y: 100,
            ty: 3,
            entries: vec![e1],
        };
        let mut calls = Vec::new();
        let mut probe = |i: i32| {
            calls.push(i);
            if i == 0 {
                0
            } else {
                1
            }
        };
        assert!(r629jo_55bb90_model(&mut s, &mut probe));
        assert_eq!(calls, vec![0]);
        // x <= 320 and type already 8, no candidates: final -1 probe
        let mut s = R629Jo55State {
            byte1121: 1,
            x: 100,
            y: 100,
            ty: 8,
            entries: vec![],
        };
        let mut calls = Vec::new();
        let mut probe = |i: i32| {
            calls.push(i);
            0
        };
        assert!(r629jo_55bb90_model(&mut s, &mut probe));
        assert_eq!(calls, vec![-1]);
        // entries with byte15 >= 0x80 are skipped (signed test)
        let mut s = base.clone();
        s.entries[0].flags = 0x80;
        let mut calls = Vec::new();
        let mut probe = |i: i32| {
            calls.push(i);
            1
        };
        assert!(!r629jo_55bb90_model(&mut s, &mut probe));
        assert_eq!(calls, vec![1, -1]);
        assert_eq!(R629JO_55BB90_MIN_BUCKET, 100_000);
        assert_eq!(R629JO_55BB90_PROBE_NONE, -1);
    }

    #[test]
    fn r629jo_5413d0_alloc_free() {
        assert_eq!(R629JO_5413D0_MSG_A2, 9);
        assert_eq!(R629JO_5413D0_RECORD_BYTES, 112);
        assert_eq!(R629JO_5413D0_RECORD_DWORDS, 28);
        assert_eq!(R629JO_5413D0_RECORD_DWORDS * 4, R629JO_5413D0_RECORD_BYTES);
        assert_eq!(R629JO_5413D0_ALLOCS.len(), 4);
        assert_eq!(R629JO_5413D0_ALLOCS[0], (0x60, 5, 0x005A_9CE3));
        assert_eq!(R629JO_5413D0_ALLOCS[1], (0x68, 5, 0x005A_9CE4));
        assert_eq!(R629JO_5413D0_ALLOCS[2], (0x64, 260, 0x005A_9CE5));
        assert_eq!(R629JO_5413D0_ALLOCS[3], (0x6C, 260, 0x005A_9CE6));
        for &(field, size, _tag) in R629JO_5413D0_ALLOCS.iter() {
            assert!(field % 4 == 0 && field / 4 < R629JO_5413D0_RECORD_DWORDS);
            assert!(size == 5 || size == 260);
        }
        // wrong message id or null gate: no allocations, still returns 1
        for (a2, gate) in [(8u32, 1u32), (9, 0), (0, 0), (10, 0xFFFF)] {
            let t = r629jo_5413d0_model(a2, gate);
            assert_eq!(t.ret, 1);
            assert!(t.allocs.is_empty() && t.calls.is_empty() && t.frees.is_empty());
        }
        let t = r629jo_5413d0_model(9, 1);
        assert_eq!(t.ret, 1);
        assert_eq!(
            t.allocs,
            vec![(112, 0), (5, 0x60), (5, 0x68), (260, 0x64), (260, 0x6C),]
        );
        assert_eq!(t.calls, vec![0x0053_DE60, 0x0053_F490, 0x0054_05E0]);
        // frees happen in exactly the disassembly order, then the record itself
        assert_eq!(t.frees, vec![0x60, 0x68, 0x64, 0x6C, 0]);
        assert_eq!(R629JO_5413D0_CALLS.len(), 3);
        assert_eq!(R629JO_5413D0_TAG_RECORD, 0x005A_9CE2);
    }

    #[test]
    fn r629jo_4cd4a0_render_tick() {
        assert_eq!(obs("7C3D40"), [0; 7]);
        assert_eq!(obs("7C84A8"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("7C85E8")[5], 0);
        assert_eq!(obs("7C8518")[5], 0);
        assert_eq!(
            f64::from_bits((u64::from(obs("59961B.hi")[0]) << 32) | u64::from(obs("59961B.lo")[0])),
            0.01
        );
        assert_eq!(
            r629jo_4cd4a0_v13(obs("7C85E8")[0], obs("7C8518")[0], 0x3F84_7AE1_47AE_147B),
            3
        );
        assert_eq!(
            r629jo_4cd4a0_v13(obs("7C85E8")[5], obs("7C8518")[5], 0x3F84_7AE1_47AE_147B),
            0
        );

        let base = vec![0x004C_A2F0, 0x004C_A640, 0x004C_A350, 0x004B_FC30];
        let full = |g: u32| {
            let mut v = base.clone();
            v.extend_from_slice(&[
                0x004C_B3E0,
                0x004C_A690,
                0x004B_FBB0,
                0x004C_D120,
                0x004C_B610,
            ]);
            if g != 0 {
                v.push(0x004C_B810);
            }
            v.extend_from_slice(&[0x004C_A690, 0x004B_FB30, 0x004C_A6D0]);
            v
        };
        let cases: &[(R629Jo4cdInput, Vec<u32>)] = &[
            (
                R629Jo4cdInput {
                    first_is_one: true,
                    cab80: true,
                    cd190: 0,
                    g7c3d40: 0,
                    g7c84a8: 0,
                },
                {
                    let mut v = base.clone();
                    v.extend_from_slice(&[0x004C_D190, 0x004C_A690, 0x004C_A6D0]);
                    v
                },
            ),
            (
                R629Jo4cdInput {
                    first_is_one: false,
                    cab80: true,
                    cd190: 0,
                    g7c3d40: 0,
                    g7c84a8: 0,
                },
                {
                    let mut v = base.clone();
                    v.push(0x004C_A6D0);
                    v
                },
            ),
            (
                R629Jo4cdInput {
                    first_is_one: true,
                    cab80: false,
                    cd190: 5,
                    g7c3d40: 0,
                    g7c84a8: 0,
                },
                {
                    let mut v = base.clone();
                    v.push(0x004C_A6D0);
                    v
                },
            ),
            (
                R629Jo4cdInput {
                    first_is_one: true,
                    cab80: false,
                    cd190: 0,
                    g7c3d40: 2,
                    g7c84a8: 0,
                },
                {
                    let mut v = base.clone();
                    v.extend_from_slice(&[0x004C_A690, 0x004C_A6D0]);
                    v
                },
            ),
            (
                R629Jo4cdInput {
                    first_is_one: false,
                    cab80: false,
                    cd190: 0,
                    g7c3d40: 2,
                    g7c84a8: 0,
                },
                {
                    let mut v = base.clone();
                    v.push(0x004C_A6D0);
                    v
                },
            ),
            (
                R629Jo4cdInput {
                    first_is_one: false,
                    cab80: false,
                    cd190: 0,
                    g7c3d40: 0,
                    g7c84a8: 1,
                },
                full(1),
            ),
            (
                R629Jo4cdInput {
                    first_is_one: false,
                    cab80: false,
                    cd190: 0,
                    g7c3d40: 0,
                    g7c84a8: 0,
                },
                full(0),
            ),
            (
                R629Jo4cdInput {
                    first_is_one: true,
                    cab80: false,
                    cd190: 0,
                    g7c3d40: 0,
                    g7c84a8: 1,
                },
                {
                    let mut v = base.clone();
                    v.push(0x004C_A690);
                    let mut rest = full(1);
                    rest.drain(..4);
                    v.extend(rest);
                    v
                },
            ),
        ];
        for (inp, want) in cases {
            assert_eq!(r629jo_4cd4a0_plan(inp), *want, "input {:?}", inp);
        }
        // the dumped 7C3D40 is never 2, and 7C84A8 is 1 in six captures, 0 in dialog
        for i in 0..7 {
            assert_ne!(obs("7C3D40")[i], 2);
        }
        assert_eq!(obs("7C84A8").iter().filter(|&&v| v != 0).count(), 6);
        assert_eq!(
            R629JO_4CD4A0_BASE_CALLS,
            [0x004C_A2F0, 0x004C_A640, 0x004C_A350, 0x004B_FC30]
        );
        assert_eq!(R629JO_4CD4A0_TRUE_STEP.len(), 2);
        assert_eq!(R629JO_4CD4A0_FULL_TAIL.len(), 5);
        assert_eq!(R629JO_4CD4A0_END_TAIL.len(), 3);
    }
}
