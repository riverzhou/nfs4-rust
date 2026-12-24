//! Round 629 Batch JM -- dump-numeric alignment of 12 functions (324..334 B, callers=2).
//!
//! Evidence is limited to the decompiled bodies, the capstone disassembly of the exact
//! pinned ranges, and the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`; never raw
//! VA indexing).  All twelve code ranges are byte-identical in 7/7 dumps (total 3952 B).
//!
//! The models below are driven by the dumped globals and immediates in the const tables;
//! external callees are represented by booleans/closures and each small pure state
//! machine is executable so branch order and the dumped numeric values can be checked
//! against one another without the retail binary.

#![allow(dead_code)]

pub const R629JM_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R629JmFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R629JM_FUNCS: [R629JmFn; 12] = [
    R629JmFn {
        name: "sub_484FB0",
        ea: 0x0048_4FB0,
        size: 324,
        sha256: "f541bae3533560959f5a3a0d8ad586d9cb96b59f9adab899e2e594ff0fcbb544",
        fnv64: 0x8EDC_BB05_779A_5232,
        semantic: "if 547DE0()==0 return 0; r=548640(a1); if r==0 return 0; idx=7*(i32[r+0xff2]>>16)+49*[r+0x1098]; if u32[5B9F84[idx]]<=0x12 && 4C6D80() && 4C6E30(): sprintf(726EF0,\"%s, %s\",530080(5B7630[[r+0x1098]]),530080(0x30e)); sprintf(726F68,\"%s\",530080(v+0x12d)); sprintf(726FE0,\"%s\",530080(472590([r+112*[r+0x1120]+0x1174]))); 545B30(r)",
        test: "r629jm_484fb0_gate_and_strings",
    },
    R629JmFn {
        name: "sub_508610",
        ea: 0x0050_8610,
        size: 325,
        sha256: "ada327a811f18f1c3d4a6dfceb02a2ef252ff24829eff33cbd6624c2db200ff3",
        fnv64: 0x14D3_6648_214D_FB55,
        semantic: "guard a3&&a2&&a2[0x8e4..0x8e8]==1e be 46 7f; 40A500(a1,&v7,&v11); v7[1]=a3; w=u16[a3+12], h=u16[a3+14]; p=a3+18+a3[0]; for i<w*h: if dword[p]==0xFFBE9664 p=*p=v11; p+=4; for j<16: a2 dword[0x8e4+4j]=v7[0]",
        test: "r629jm_508610_guard_and_texel_replace",
    },
    R629JmFn {
        name: "sub_525C70",
        ea: 0x0052_5C70,
        size: 325,
        sha256: "7a258ede5ebec0bdddfd3ba5cc09a310b895fbc2ff1d720b0335ce85047285cd",
        fnv64: 0x1688_CD93_5A3A_5443,
        semantic: "if (byte[a1+0x1f8]&1) && dword[a1+0x2ac]==3 return 0; scan 661AC8[0..661A64] for dword[+0x2a4]==1 -> v11=4D0760(obj,a1,0); if dword[87EE6C+4*a2]==0: if [a1+0xf4]==0 v11=896; if a3: v11<64 -> 64 (if [a1+0x2a4]!=1); then if <64 && ==1: call 525B60((rand&1)+10,.,4); else if >768: call 525B60((rand&1)+29,.,4); else call 525B60((v11/64)+16+((rand>>4)&1),.,4)",
        test: "r629jm_525c70_mode_and_rng_calls",
    },
    R629JmFn {
        name: "sub_441250",
        ea: 0x0044_1250,
        size: 326,
        sha256: "ba7383bd7844e2fcb14c8ebbe85f8c30b8b9433a94f62f41ee492ad4872b6ceb",
        fnv64: 0xA4A6_4FEB_FE05_E6BA,
        semantic: "a2=[a1+4]; if byte[a2+6]==0 return a2; if dword[a1+0xe0]==1: pitch=clamp([a2+0x444]*-0.05,-0.05,0.05), roll=[a2+0x974]; else pitch=0, roll=[a2+0x978]*0.5; yaw=[a2+0x974]+[a1+0x50]; if i32[a2+0x4f4]>0x42700000 roll*=0.5; 54C7D0(yaw); 54C830(pitch); 54C890(roll); 54B9E0 x3 -> a1+0x2c",
        test: "r629jm_441250_clamped_pose",
    },
    R629JmFn {
        name: "sub_56CBF0",
        ea: 0x0056_CBF0,
        size: 328,
        sha256: "38d81ccb90554829ce52a5d2a58d4e080ac6e437e91dbb792aa0feeac40127bb",
        fnv64: 0x2553_2E14_FB1D_DDC1,
        semantic: "hi=a4&0xFF000000; v8=v9=hi?a4:0; a1[0]=v8,a1[1]=a3,a1[9]=a2,a1[14]=a1[15]=0; a1[2..4]=56CA50(a3,{3,2,1},{1,2,3},v9); a1[5..8]=56CA50(v8,{4,3,2,1},{1,2,3,4},a2); a1[10..13]=56CA50(a2,{4,3,2,1},{1,2,3,4},a3); returns a1[13]",
        test: "r629jm_56cbf0_adjacency_table",
    },
    R629JmFn {
        name: "sub_4067A0",
        ea: 0x0040_67A0,
        size: 330,
        sha256: "1e6f199a81c20289a30a70546a95df1142d3108dc745055f1caa0a5608304088",
        fnv64: 0xAEBF_AB6B_33AA_20AC,
        semantic: "ret=0; [a1+0x29c]=0; byte[a1+0x1f0]&=~1; if [a1+0x298]: v2=[list+8]; if v2&&*v2: v9=v2[4], v10=[v9+0xf8]; reject if v9 invalid or (504&1)&&684 in{3,4} or byte[5CD09C+4*v10+1]&2; v11=41C9C0([a1+0xf8],v10); |v11|>=50 -> if v2[0x3c]!=0: u16[list+2]=v10,u16[list+4]=10,return 1; else [a1+0x29c]=v9, if 7C4CF8||7C4CFC byte[a1+0x1f0]|=1",
        test: "r629jm_4067a0_candidate_gate",
    },
    R629JmFn {
        name: "sub_4DACE0",
        ea: 0x004D_ACE0,
        size: 330,
        sha256: "8ea5b5ade5489c59ab37014f5a95bcd4a59be8a4bba0e0ca774574ae4e03cc96",
        fnv64: 0xDC2B_2A9C_9FAF_D05C,
        semantic: "copy 24 dwords 5BC55C -> v7; v7[0]=a1,v7[1]=a2,v7[4]=a5,v7[8]=a3,v7[9]=a4,v7[12]=a5; clip nibble(byte v7[5]): z=v7[3]<0||>=680F94 ->16 else y(<0||<680F80 ->8 | >680F84 ->4) then x(<0||<680F78 ->1 | >680F7C ->2); same for v7[8..11] into LOBYTE(v7[13]); 469170(1,0); 4543D0(&v7[0],&v7[8])",
        test: "r629jm_4dace0_template_and_clip",
    },
    R629JmFn {
        name: "sub_4A62C0",
        ea: 0x004A_62C0,
        size: 331,
        sha256: "dd06a290952344e5c0f60a57442bfc72867dc6b5ce980348ad515a2d5ea9a074",
        fnv64: 0xFB1A_4974_A321_309F,
        semantic: "if 7C4CE4<9 && (826518==0 || 7C4CE4!=0): for i<5B8B88[7C4CE4]: sprintf(v1,glos[7C4CE4][i]); v3=54CFA0([74146C],v1); w0[i]=535060(v3, 8287C0&1?-1:0); x=dword[v3+12]&0xfff; y=(dword[v3+12]>>16)&0xfff; w3[i]=x+(i32[v3+2]>>16)/2; w4[i]=y+(i32[v3+4]>>16)/2; else zero 741430,741432,741434,741436",
        test: "r629jm_4a62c0_glossary_rects",
    },
    R629JmFn {
        name: "sub_505820",
        ea: 0x0050_5820,
        size: 332,
        sha256: "a6105f4aed9c113ecb183e352c61c9ab809f0a1d44736fc14c49d2d626b07e71",
        fnv64: 0xA8F2_AFCE_0E60_D74C,
        semantic: "488FB0(a1); acc=0,i=0; while 4510F0(&7C4B80,&i): 489410(a1,&id,0); o=473450; 489130(a1,id,472590(o),0); 49C670(o,&q[0..4]); 4892C0(a1,id,1,sum=q0+q1+q2+q3); acc=(u32)(i64)(rint(acc_ext+sum)); i++; sprintf(828DD0,\"%s:  \",530080(0x162)); 49F820(tail,(float)acc)",
        test: "r629jm_505820_weight_accumulator",
    },
    R629JmFn {
        name: "sub_4E7860",
        ea: 0x004E_7860,
        size: 333,
        sha256: "61884360c37947d48970711ade2f913b8ce7e1d52fd70f79db40d124087236e0",
        fnv64: 0xE584_BFF6_EB7A_1B5D,
        semantic: "81DD14=1; 547C8C(81DD1C,3600,16,16); 4694D0(32); h1=551970(32); 54CA40(h1); 5555E0(0xFF000000,16,480); 551990; 551990; h2=551970(640); 54CA40(h2); 551990(byte5C448C==8?255:0); n=551B00(a1,0,0,0); for v4=n..19: for i<15: 5558D0([h1+0x20],v4*32,i*32); 5334F0(0,[h1+0x20],0x20,81DD1C+180*v4+12*i,0); 551E40(h1); 54CA30; 551E40(h2)",
        test: "r629jm_4e7860_grid_loop",
    },
    R629JmFn {
        name: "sub_402C40",
        ea: 0x0040_2C40,
        size: 334,
        sha256: "4dfd00c5faa04b6c369bff4b7a20d2ceefa975a78ac96e638bf1879a6a67f6b9",
        fnv64: 0x00B3_50B9_3220_C60B,
        semantic: "v6=[a1+0x5b4]; if ![a1+0x5b0]||!v6 -> 401670(a1,1.19,0); if dword[v6]==2 || |5CB41C|<=13 -> 4026B0(a1,1); 40CF60(a1,1,0); if 5CB424 !=0 -> 401670(a1,0.80000001,0); f=401630(a1); [a1+0x804]=f; 40CF60; 7C4CF0 -> byte[a1+0x807]^=0x80; byte[a1+0x5a9]&2 -> ^=0x80; if 7C4CF8 && (byte[[a1+0x5b0]+0x1f8]&4) && ![+0x5f4]: [a1+0x804]=f*0.8",
        test: "r629jm_402c40_pose_branch",
    },
    R629JmFn {
        name: "sub_4E9880",
        ea: 0x004E_9880,
        size: 334,
        sha256: "00720da741cb96fcee7bc64791364240cc7e9d76027fc8f659cf2f591bd5ad7d",
        fnv64: 0x8245_7E2E_F3E2_A4BF,
        semantic: "if |a2|!=0: r=sqrt(y^2+z^2), t=(atan2(z,y)/(2pi))+a2, y=cos(t*2pi)*r, z=sin(t*2pi)*r (sin helper K=6.283184714, atan2 K2=0.159154958); if |a3|!=0: r=sqrt(x^2+y^2), t=atan2(x,y)/(2pi)+a3, x=cos*r, y=sin*r; if |a4|!=0: r=sqrt(x^2+z^2), t=atan2(x,z)/(2pi)+a4, x=cos*r, z=sin*r; then 4E9C80 normalize",
        test: "r629jm_4e9880_turn_rotations",
    },
];

pub const R629JM_TOTAL_BYTES: u32 = 3952;

// ---------------------------------------------------------------------------
// Dump observations (kit.load() / ranges-mapped reads only; order = R629JM_DUMPS)
// ---------------------------------------------------------------------------

pub struct R629JmObs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R629JM_U32_OBS: &[R629JmObs] = &[
    // shared branch globals
    R629JmObs {
        label: "7C4CF0",
        ea: 0x007C_4CF0,
        vals: [0; 7],
    },
    R629JmObs {
        label: "7C4CF8",
        ea: 0x007C_4CF8,
        vals: [0; 7],
    },
    R629JmObs {
        label: "7C4CFC",
        ea: 0x007C_4CFC,
        vals: [0; 7],
    },
    R629JmObs {
        label: "5CB41C",
        ea: 0x005C_B41C,
        vals: [0; 7],
    },
    R629JmObs {
        label: "5CB424",
        ea: 0x005C_B424,
        vals: [0; 7],
    },
    R629JmObs {
        label: "5C448C",
        ea: 0x005C_448C,
        vals: [16; 7],
    },
    R629JmObs {
        label: "8287C0",
        ea: 0x0082_87C0,
        vals: [8; 7],
    },
    R629JmObs {
        label: "81DD14",
        ea: 0x0081_DD14,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R629JmObs {
        label: "7C4B80",
        ea: 0x007C_4B80,
        vals: [1; 7],
    },
    R629JmObs {
        label: "7C4CE4",
        ea: 0x007C_4CE4,
        vals: [0; 7],
    },
    R629JmObs {
        label: "826518",
        ea: 0x0082_6518,
        vals: [0; 7],
    },
    R629JmObs {
        label: "74146C",
        ea: 0x0074_146C,
        vals: [0; 7],
    },
    R629JmObs {
        label: "661A64",
        ea: 0x0066_1A64,
        vals: [8, 8, 8, 8, 8, 0, 8],
    },
    R629JmObs {
        label: "87EE6C",
        ea: 0x0087_EE6C,
        vals: [0; 7],
    },
    // 4DACE0 clip bounds, dumped as raw i32/u32 bit patterns
    R629JmObs {
        label: "680F78",
        ea: 0x0068_0F78,
        vals: [0; 7],
    },
    R629JmObs {
        label: "680F7C",
        ea: 0x0068_0F7C,
        vals: [
            1164967936, 1164967936, 1164967936, 1164967936, 1164967936, 1142947840, 1164967936,
        ],
    },
    R629JmObs {
        label: "680F80",
        ea: 0x0068_0F80,
        vals: [1123024896, 1123024896, 0, 1123024896, 1123024896, 0, 0],
    },
    R629JmObs {
        label: "680F84",
        ea: 0x0068_0F84,
        vals: [
            1157562368, 1157562368, 1158086656, 1157562368, 1157562368, 1139802112, 1158086656,
        ],
    },
    R629JmObs {
        label: "680F94",
        ea: 0x0068_0F94,
        vals: [1065353216; 7],
    },
    R629JmObs {
        label: "5BC568",
        ea: 0x005B_C568,
        vals: [1065352960; 7],
    },
    R629JmObs {
        label: "5BC55C.3",
        ea: 0x005B_C568,
        vals: [1065352960; 7],
    },
    R629JmObs {
        label: "5BC55C.11",
        ea: 0x005B_C588,
        vals: [1065352960; 7],
    },
    R629JmObs {
        label: "5B8B88.0",
        ea: 0x005B_8B88,
        vals: [4; 7],
    },
    R629JmObs {
        label: "5CD09C",
        ea: 0x005C_D09C,
        vals: [
            153958008, 110376568, 111097464, 110507640, 110376568, 0, 109852280,
        ],
    },
    R629JmObs {
        label: "5B9F84.0",
        ea: 0x005B_9F84,
        vals: [0; 7],
    },
    R629JmObs {
        label: "5B9F84.6",
        ea: 0x005B_9FA8,
        vals: [3; 7],
    },
    R629JmObs {
        label: "5B7630.0",
        ea: 0x005B_7630,
        vals: [320; 7],
    },
    R629JmObs {
        label: "5B7630.1",
        ea: 0x005B_7634,
        vals: [339; 7],
    },
    R629JmObs {
        label: "5B7630.2",
        ea: 0x005B_7638,
        vals: [321; 7],
    },
    R629JmObs {
        label: "5B7630.3",
        ea: 0x005B_763C,
        vals: [0; 7],
    },
    R629JmObs {
        label: "5ABC40[4]",
        ea: 0x005A_BC50,
        vals: [2146707483; 7],
    },
    R629JmObs {
        label: "5ABC60[0]",
        ea: 0x005A_BC60,
        vals: [4294956403; 7],
    },
    R629JmObs {
        label: "5ABC98[0]",
        ea: 0x005A_BC98,
        vals: [4; 7],
    },
    R629JmObs {
        label: "5ABC9C[0]",
        ea: 0x005A_BC9C,
        vals: [0; 7],
    },
    R629JmObs {
        label: "661AC8.7",
        ea: 0x0066_1AC8 + 4 * 7,
        vals: [
            0x0066_6964,
            0x0066_6964,
            0x0066_6964,
            0x0066_6964,
            0x0066_6964,
            0,
            0x0066_6964,
        ],
    },
    R629JmObs {
        label: "5B8A68.0",
        ea: 0x005B_8A68,
        vals: [0x0059_7E94; 7],
    },
    R629JmObs {
        label: "828DD0.0",
        ea: 0x0082_8DD0,
        vals: [1953722179; 7],
    },
];

/// Raw global words read through the pointer arrays (fields on heap objects, so no fixed ea).
pub const R629JM_OBJ7_244: [u32; 7] = [0, 0, 0, 3, 4, 0, 0];
pub const R629JM_OBJ7_248: [u32; 7] = [1086, 1086, 1086, 3, 4, 0, 1086];
pub const R629JM_OBJ7_504: [u32; 7] = [11, 11, 11, 11, 11, 0, 11];
pub const R629JM_OBJ7_676: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R629JM_OBJ7_684: [u32; 7] = [0; 7];
/// dword[661AC8[i]+0x2a4] for i = 0..8 in the six non-dialog dumps.
pub const R629JM_OBJ_676: [u32; 8] = [8, 7, 6, 5, 4, 3, 2, 1];
/// Number of dwords <= 0x12 in the first 343 dwords at 0x5B9F84.
pub const R629JM_5B9F84_LE18: [u32; 7] = [202, 202, 202, 202, 202, 232, 202];
/// Count of the 4-byte pattern `1e be 46 7f` anywhere in each dump (0 in dialog).
pub const R629JM_508_SIG_HITS: [u32; 7] = [8, 7, 7, 8, 3, 0, 8];
/// 5B8B88[0..9] (strip counts per 7C4CE4).
pub const R629JM_5B8B88: [u32; 9] = [4, 4, 4, 4, 3, 3, 3, 3, 4];

// dumped float / double bit patterns
pub const R629JM_592B02_BITS: u64 = 0xBFA9_9999_9999_999A; // -0.05
pub const R629JM_592B0A_BITS: u32 = 0x3D4C_CCCD; // +0.05
pub const R629JM_592B0E_BITS: u32 = 0xBD4C_CCCD; // -0.05
pub const R629JM_592B12_BITS: u32 = 0x3F00_0000; // 0.5
pub const R629JM_5910B7_BITS: u64 = 0x3FE9_9999_9999_999A; // 0.8
pub const R629JM_5A9E68_BITS: u64 = 0x4019_21FB_2C75_6DAF; // 6.283184714
pub const R629JM_5A9E70_BITS: u64 = 0x4019_21FB_2C75_6DAF; // 6.283184714
pub const R629JM_5A9E78_BITS: u64 = 0x3FC4_5F30_8DCD_99B8; // 0.159154958
pub const R629JM_60F64_BITS: u32 = 0x4270_0000; // 60.0 threshold (i32 compare)
pub const R629JM_402_C119_BITS: u32 = 0x3F98_51EC; // 1.19f
pub const R629JM_402_C080_BITS: u32 = 0x3F4C_CCCD; // 0.80000001f

// 4DACE0 template (24 dwords at 5BC55C)
pub const R629JM_TEMPLATE5BC55C: [u32; 24] = [
    0,
    0,
    0,
    0x3F7F_FF00,
    0xFFFF_FFFF,
    0,
    0,
    0,
    0,
    0,
    0,
    0x3F7F_FF00,
    0xFFFF_FFFF,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
];

// string literals read from the dumps
pub const R629JM_STR_FMT2: &[u8] = b"%s, %s\0"; // 0x5961C4
pub const R629JM_STR_FMT1: &[u8] = b"%s\0"; // 0x5961CB
pub const R629JM_STR_FMT1B: &[u8] = b"%s\0"; // 0x5961CE
pub const R629JM_STR_PS: &[u8] = b"%s:  \0"; // 0x59E061
pub const R629JM_STR_GLOS: [&[u8]; 4] = [b"glo1\0", b"glo2\0", b"glo4\0", b"glo3\0"];
pub const R629JM_STR_COST: &[u8] = b"Cost";

// ---------------------------------------------------------------------------
// Constants per target
// ---------------------------------------------------------------------------

// sub_484FB0
pub const R629JM_484_STRING_ID: u32 = 0x30E; // 782
pub const R629JM_484_TAG_ADD: u32 = 0x12D; // 301
pub const R629JM_484_TABLE_MAX: u32 = 0x12;
pub const R629JM_484_TABLE_STRIDE: u32 = 49; // 196*[r+0x1098]/4
pub const R629JM_484_FIELD_4082: u32 = 0xFF2;
pub const R629JM_484_FIELD_4248: u32 = 0x1098;
pub const R629JM_484_FIELD_4384: u32 = 0x1120;
pub const R629JM_484_FIELD_4468: u32 = 0x1174;

// sub_508610
pub const R629JM_508_SIG_OFF: usize = 0x8E4; // 2276
pub const R629JM_508_SIG: u32 = 0x7F46_BE1E; // bytes 1e be 46 7f
pub const R629JM_508_TEXEL: u32 = 0xFFBE_9664; // bytes 64 96 be ff
pub const R629JM_508_PIX_OFF: usize = 18; // 0x12
pub const R629JM_508_HEADER: usize = 16;

// sub_525C70
pub const R629JM_525_D_244: u32 = 0xF4;
pub const R629JM_525_D_504: u32 = 0x1F8;
pub const R629JM_525_D_676: u32 = 0x2A4;
pub const R629JM_525_D_684: u32 = 0x2AC;
pub const R629JM_525_V_INIT_SKIP: i32 = 896; // 0x380
pub const R629JM_525_V_MIN: i32 = 64;
pub const R629JM_525_V_MAX: i32 = 768; // 0x300
pub const R629JM_525_RNG_LOW: u32 = 10;
pub const R629JM_525_RNG_HIGH: u32 = 29;
pub const R629JM_525_SHIFT: i32 = 6;

// sub_441250
pub const R629JM_441_MODE_OFF: u32 = 0xE0;
pub const R629JM_441_PITCH_OFF: u32 = 0x974;
pub const R629JM_441_ROLL_OFF: u32 = 0x978;
pub const R629JM_441_F444_OFF: u32 = 0x444;
pub const R629JM_441_F4F4_OFF: u32 = 0x4F4;
pub const R629JM_441_F50_OFF: u32 = 0x50;
pub const R629JM_441_OUT_OFF: u32 = 0x2C;

// sub_56CBF0
pub const R629JM_56C_MASK: u32 = 0xFF00_0000;

// sub_4067A0
pub const R629JM_4067_D_298: u32 = 0x298;
pub const R629JM_4067_D_29C: u32 = 0x29C;
pub const R629JM_4067_D_1F0: u32 = 0x1F0;
pub const R629JM_4067_D_F8: u32 = 0xF8;
pub const R629JM_4067_THRESHOLD: i32 = 50;
pub const R629JM_4067_WORD4: u16 = 10;

// sub_4DACE0
pub const R629JM_4D_FLAG_Z: u8 = 16;
pub const R629JM_4D_FLAG_Y_LOW: u8 = 8;
pub const R629JM_4D_FLAG_Y_HIGH: u8 = 4;
pub const R629JM_4D_FLAG_X_LOW: u8 = 1;
pub const R629JM_4D_FLAG_X_HIGH: u8 = 2;

// sub_4A62C0
pub const R629JM_4A_ENTRIES: u32 = 9;
pub const R629JM_4A_STRIDE: u32 = 180; // 7C4CE4*180 bytes
pub const R629JM_4A_ROW_STRIDE: u32 = 12; // i*12 bytes

// sub_505820
pub const R629JM_505_STRING_ID: u32 = 0x162; // 354

// sub_4E7860
pub const R629JM_4E_TABLE: u32 = 0x0081_DD1C;
pub const R629JM_4E_OUTER: u32 = 20;
pub const R629JM_4E_INNER: u32 = 15;
pub const R629JM_4E_STRIDE_Y: u32 = 180;
pub const R629JM_4E_STRIDE_X: u32 = 12;
pub const R629JM_4E_FLAG_5C448C: u8 = 8;

// sub_402C40
pub const R629JM_402_ABS_LIMIT: i32 = 13;
pub const R629JM_402_D_5B4: u32 = 0x5B4;
pub const R629JM_402_D_5B0: u32 = 0x5B0;
pub const R629JM_402_D_804: u32 = 0x804;
pub const R629JM_402_D_807: u32 = 0x807;
pub const R629JM_402_D_5A9: u32 = 0x5A9;

// sub_4E9880
pub const R629JM_4E98_ABS_MASK: u32 = 0x7FFF_FFFF;

// ---------------------------------------------------------------------------
// Minimal executable models
// ---------------------------------------------------------------------------

fn r629jm_le_u32(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

fn r629jm_le_u16(b: &[u8]) -> u16 {
    u16::from_le_bytes([b[0], b[1]])
}

// --- sub_484FB0 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R629Jm484In {
    pub ready: bool,  // sub_547DE0() != 0
    pub handle: bool, // sub_548640(a1) != 0, r
    pub table_value: i32,
    pub gate_6d80: bool,
    pub gate_6e30: bool,
    pub level_id: u32, // 5B7630[[r+0x1098]]
    pub title_id: u32, // dword[r+112*[r+0x1120]+0x1174]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R629Jm484Out {
    pub s1_a: u32,
    pub s1_b: u32,
    pub s2: u32,
    pub s3: u32,
}

pub fn r629jm_484fb0_index(field_4082: i32, field_4248: u32) -> i64 {
    7 * i64::from(field_4082 >> 16) + 49 * i64::from(field_4248)
}

fn r629jm_484fb0_model(i: &R629Jm484In) -> Option<R629Jm484Out> {
    if !i.ready || !i.handle {
        return None;
    }
    if i.table_value < 0 || (i.table_value as u32) > R629JM_484_TABLE_MAX {
        return None;
    }
    if !i.gate_6d80 || !i.gate_6e30 {
        return None;
    }
    Some(R629Jm484Out {
        s1_a: i.level_id,
        s1_b: R629JM_484_STRING_ID,
        s2: i.table_value as u32 + R629JM_484_TAG_ADD,
        s3: i.title_id,
    })
}

// --- sub_508610 -----------------------------------------------------------

/// Returns the number of replaced dwords; `a2` and `a3` are mutated in place.
/// `a2.len() < 0x8e8` / `a3.len() < 18` stand for the null-pointer guard.
fn r629jm_508610_model(a2: &mut [u8], a3: &mut [u8], v7_0: u32, v11: u32) -> u32 {
    if a3.len() < R629JM_508_PIX_OFF || a2.len() < R629JM_508_SIG_OFF + 4 {
        return 0;
    }
    if r629jm_le_u32(&a2[R629JM_508_SIG_OFF..]) != R629JM_508_SIG {
        return 0;
    }
    let off = usize::from(a3[0]);
    let base = R629JM_508_PIX_OFF + off;
    let w = usize::from(r629jm_le_u16(&a3[12..]));
    let h = usize::from(r629jm_le_u16(&a3[14..]));
    let n = w * h;
    if base + 4 * n > a3.len() {
        return 0;
    }
    let mut replaced = 0u32;
    for i in 0..n {
        let p = base + 4 * i;
        if r629jm_le_u32(&a3[p..]) == R629JM_508_TEXEL {
            a3[p..p + 4].copy_from_slice(&v11.to_le_bytes());
            replaced += 1;
        }
    }
    for j in 0..16 {
        let p = R629JM_508_SIG_OFF + 4 * j;
        a2[p..p + 4].copy_from_slice(&v7_0.to_le_bytes());
    }
    replaced
}

// --- sub_525C70 -----------------------------------------------------------

/// Returns (return value, first args of the sub_525B60 calls, matched object index).
pub fn r629jm_525c70_model(
    flag_504: u8,
    d_684: u32,
    d_244: u32,
    d_676: u32,
    obj676: &[u32],
    v11_init: i32,
    lookup: Option<i32>,
    d_87ee6c: u32,
    a3: u32,
    rng: &mut impl FnMut() -> u32,
) -> (i32, Vec<u32>, Option<usize>) {
    if (flag_504 & 1) != 0 && d_684 == 3 {
        return (0, Vec::new(), None);
    }
    let mut v11 = v11_init;
    let mut matched = None;
    for (i, &f676) in obj676.iter().enumerate() {
        if f676 == 1 {
            v11 = lookup.unwrap_or(v11_init);
            matched = Some(i);
            break;
        }
    }
    let mut calls = Vec::new();
    if d_87ee6c != 0 {
        return (v11, calls, matched);
    }
    if d_244 == 0 {
        v11 = R629JM_525_V_INIT_SKIP;
    }
    if a3 != 0 {
        if v11 < R629JM_525_V_MIN && d_676 != 1 {
            v11 = R629JM_525_V_MIN;
        }
        if v11 < R629JM_525_V_MIN && d_676 == 1 {
            let r = rng();
            calls.push((r & 1) + R629JM_525_RNG_LOW);
        } else if v11 > R629JM_525_V_MAX {
            let r = rng();
            calls.push((r & 1) + R629JM_525_RNG_HIGH);
            return (v11, calls, matched);
        } else {
            let r = rng();
            calls.push((v11 / 64 + 16 + (((r >> 4) & 1) as i32)) as u32);
        }
    }
    (v11, calls, matched)
}

// --- sub_441250 -----------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct R629Jm441In {
    pub enabled: bool, // byte[[a1+4]+6]
    pub mode: u32,     // dword[a1+0xe0]
    pub yaw974: f32,   // dword[a2+0x974] read as float bits
    pub pitch978: f32,
    pub f444: f32,
    pub f4f4_bits: u32,
    pub a1_50: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R629Jm441Out {
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
}

fn r629jm_441_clamp(v: f32) -> f32 {
    let hi = f32::from_bits(R629JM_592B0A_BITS);
    let lo = f32::from_bits(R629JM_592B0E_BITS);
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}

fn r629jm_441250_model(i: &R629Jm441In) -> Option<R629Jm441Out> {
    if !i.enabled {
        return None;
    }
    let (pitch, mut roll) = if i.mode == 1 {
        let raw = (f64::from(i.f444) * f64::from_bits(R629JM_592B02_BITS)) as f32;
        (r629jm_441_clamp(raw), i.pitch978)
    } else {
        (0.0f32, (f64::from(i.pitch978) * 0.5) as f32)
    };
    if (i.f4f4_bits as i32) > R629JM_60F64_BITS as i32 {
        roll = (f64::from(roll) * 0.5) as f32;
    }
    Some(R629Jm441Out {
        yaw: (f64::from(i.yaw974) + f64::from(i.a1_50)) as f32,
        pitch,
        roll,
    })
}

// --- sub_56CBF0 -----------------------------------------------------------

/// `f(eax, edx, ecx, ebx)` is sub_56CA50; returns the filled 16-dword table.
pub fn r629jm_56cbf0_model(
    a2: u32,
    a3: u32,
    a4: u32,
    f: &mut impl FnMut(u32, u32, u32, u32) -> u32,
) -> [u32; 16] {
    let (v8, v9) = if (a4 & R629JM_56C_MASK) != 0 {
        (a4, a4)
    } else {
        (0, 0)
    };
    let mut t = [0u32; 16];
    t[0] = v8;
    t[1] = a3;
    t[2] = f(a3, 3, 1, v9);
    t[3] = f(a3, 2, 2, v9);
    t[4] = f(a3, 1, 3, v9);
    t[5] = f(v8, 4, 1, a2);
    t[6] = f(v8, 3, 2, a2);
    t[7] = f(v8, 2, 3, a2);
    t[8] = f(v8, 1, 4, a2);
    t[9] = a2;
    t[10] = f(a2, 4, 1, a3);
    t[11] = f(a2, 3, 2, a3);
    t[12] = f(a2, 2, 3, a3);
    t[13] = f(a2, 1, 4, a3);
    t[14] = 0;
    t[15] = 0;
    t
}

// --- sub_4067A0 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R629Jm4067In {
    pub list: bool,
    pub v2_nonzero: bool,
    pub v2_first_nonzero: bool,
    pub v2_has_3c: bool,
    pub v9_present: bool,
    pub v9_flag_504: bool,
    pub v9_mode: u32,
    pub row_flags: u8,
    pub lookup: i32,
    pub g_7c4cf8: bool,
    pub g_7c4cfc: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R629Jm4067Out {
    pub ret: i32,
    pub out_29c: u32,
    pub flag_1f0: bool,
    pub set_word: Option<(u16, u16)>,
}

fn r629jm_4067a0_model(i: &R629Jm4067In) -> R629Jm4067Out {
    let mut o = R629Jm4067Out::default();
    if !(i.list && i.v2_nonzero && i.v2_first_nonzero && i.v9_present) {
        return o;
    }
    if i.v9_flag_504 && (i.v9_mode == 3 || i.v9_mode == 4) {
        return o;
    }
    if (i.row_flags & 2) != 0 {
        return o;
    }
    let v3 = if i.lookup <= 0 { -i.lookup } else { i.lookup };
    if v3 >= R629JM_4067_THRESHOLD {
        if i.v2_has_3c {
            o.set_word = Some((0, R629JM_4067_WORD4)); // v10 filled in by caller/test
            o.ret = 1;
        }
    } else {
        o.out_29c = 1; // nonzero sentinel for "v9 stored"
        o.flag_1f0 = i.g_7c4cf8 || i.g_7c4cfc;
    }
    o
}

// --- sub_4DACE0 -----------------------------------------------------------

fn r629jm_4dace0_flags(x: u32, y: u32, z: u32, b: &[u32; 5]) -> u8 {
    let zz = z as i32;
    let zmax = b[4] as i32;
    if zz < 0 || zz >= zmax {
        return R629JM_4D_FLAG_Z;
    }
    let mut f = 0u8;
    let yy = y as i32;
    let miny = b[2] as i32;
    let maxy = b[3] as i32;
    if yy < 0 || yy < miny {
        f |= R629JM_4D_FLAG_Y_LOW;
    } else if yy > maxy {
        f |= R629JM_4D_FLAG_Y_HIGH;
    }
    let xx = x as i32;
    let minx = b[0] as i32;
    let maxx = b[1] as i32;
    if xx < 0 || xx < minx {
        f |= R629JM_4D_FLAG_X_LOW;
    } else if xx > maxx {
        f |= R629JM_4D_FLAG_X_HIGH;
    }
    f
}

fn r629jm_4dace0_model(args: [u32; 5], tmpl: &[u32; 24], b: &[u32; 5]) -> [u32; 24] {
    let mut v = *tmpl;
    v[0] = args[0];
    v[1] = args[1];
    v[4] = args[4];
    v[8] = args[2];
    v[9] = args[3];
    v[12] = args[4];
    let f1 = r629jm_4dace0_flags(v[0], v[1], v[3], b);
    let f2 = r629jm_4dace0_flags(v[8], v[9], v[11], b);
    v[5] = (v[5] & 0xFFFF_FF00) | u32::from(f1);
    v[13] = (v[13] & 0xFFFF_FF00) | u32::from(f2);
    v
}

// --- sub_4A62C0 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R629Jm4aLookup {
    pub d3: u32,
    pub d_at2: i32,
    pub d_at4: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R629Jm4aRow {
    pub word: u16,
    pub x: u16,
    pub y: u16,
    pub x2: u16,
    pub y2: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R629Jm4aOut {
    pub active: bool,
    pub rows: Vec<R629Jm4aRow>,
    pub cleared: [u16; 4],
}

fn r629jm_4a62c0_model(
    sel: u32,
    gate: u32,
    counts: &[u32; 9],
    lookups: &[R629Jm4aLookup],
    words: &[u16],
) -> R629Jm4aOut {
    let active = sel < R629JM_4A_ENTRIES && (gate == 0 || sel != 0);
    if !active {
        return R629Jm4aOut {
            active: false,
            rows: Vec::new(),
            cleared: [0; 4],
        };
    }
    let mut rows = Vec::new();
    for i in 0..counts[sel as usize] as usize {
        let l = lookups[i];
        let x = (l.d3 & 0xFFF) as i32;
        let y = ((l.d3 >> 16) & 0xFFF) as i32;
        let x2 = (x + (l.d_at2 >> 16) / 2) as u16;
        let y2 = (y + (l.d_at4 >> 16) / 2) as u16;
        rows.push(R629Jm4aRow {
            word: words[i],
            x: x as u16,
            y: y as u16,
            x2,
            y2,
        });
    }
    R629Jm4aOut {
        active: true,
        rows,
        cleared: [0; 4],
    }
}

// --- sub_505820 -----------------------------------------------------------

fn r629jm_505_quad_f32(q: [f32; 4]) -> f32 {
    (((f64::from(q[0]) + f64::from(q[1])) + f64::from(q[2])) + f64::from(q[3])) as f32
}

fn r629jm_505_quad_ext(q: [f32; 4]) -> f64 {
    ((f64::from(q[0]) + f64::from(q[1])) + f64::from(q[2])) + f64::from(q[3])
}

/// Returns (element count, low-32 accumulator, 4892C0 stack argument per element).
fn r629jm_505820_model(quads: &[[f32; 4]]) -> (u32, u32, Vec<f32>) {
    let mut acc: u32 = 0;
    let mut sums = Vec::new();
    for q in quads {
        let ext = r629jm_505_quad_ext(*q);
        sums.push(r629jm_505_quad_f32(*q));
        let r = ext.round_ties_even() as i64;
        acc = (i64::from(acc) + r) as u32;
    }
    (quads.len() as u32, acc, sums)
}

// --- sub_4E7860 -----------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R629Jm4eOut {
    pub pre: Vec<&'static str>,
    pub grid: Vec<(u32, u32, u32)>, // (outer v4, inner i, ecx table address)
    pub suffix: Vec<&'static str>,
    pub n_5558d0: u32,
    pub n_5334f0: u32,
}

fn r629jm_4e7860_model(start: u32, flag_5c448c: u8) -> R629Jm4eOut {
    let mut pre = vec![
        "81DD14=1",
        "547C8C(16,3600,16,16)",
        "4694D0(32)",
        "551970(32)",
        "54CA40(h1)",
        "5555E0(0xFF000000,16,480)",
        "551990",
        "551970(640)",
        "54CA40(h2)",
        if flag_5c448c == R629JM_4E_FLAG_5C448C {
            "551990(255)"
        } else {
            "551990(0)"
        },
        "551B00(a1)",
    ];
    let mut grid = Vec::new();
    let mut n_5558d0 = 0u32;
    let mut n_5334f0 = 0u32;
    if start < R629JM_4E_OUTER {
        for v4 in start..R629JM_4E_OUTER {
            for i in 0..R629JM_4E_INNER {
                grid.push((v4, i, R629JM_4E_TABLE + 180 * v4 + 12 * i));
                n_5558d0 += 1;
                n_5334f0 += 1;
            }
        }
    }
    let suffix = vec!["551E40(h1)", "54CA30", "551E40(h2)"];
    R629Jm4eOut {
        pre,
        grid,
        suffix,
        n_5558d0,
        n_5334f0,
    }
}

// --- sub_402C40 -----------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R629Jm402State {
    pub has_5b0: bool,
    pub has_5b4: bool,
    pub v6_first: u32,
    pub g_5cb41c: i32,
    pub g_5cb424: u32,
    pub g_7c4cf0: u32,
    pub g_7c4cf8: u32,
    pub flag_5a9_bit2: bool,
    pub obj5b0_flag4: bool,
    pub obj5b0_5f4_zero: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct R629Jm402Out {
    pub call_401670: Option<f32>,
    pub call_4026b0: bool,
    pub stored: Option<f32>,
    pub flips: u8,
    pub n_40cf60: u8,
}

fn r629jm_402c40_model(s: &R629Jm402State, lookup: f32) -> R629Jm402Out {
    let mut o = R629Jm402Out {
        call_401670: None,
        call_4026b0: false,
        stored: None,
        flips: 0,
        n_40cf60: 0,
    };
    if !s.has_5b0 || !s.has_5b4 {
        o.call_401670 = Some(f32::from_bits(R629JM_402_C119_BITS));
        return o;
    }
    if s.v6_first == 2 || s.g_5cb41c.abs() <= R629JM_402_ABS_LIMIT {
        o.call_4026b0 = true;
        return o;
    }
    o.n_40cf60 += 1;
    if s.g_5cb424 != 0 {
        o.call_401670 = Some(f32::from_bits(R629JM_402_C080_BITS));
        return o;
    }
    o.n_40cf60 += 1;
    let mut val = lookup;
    if s.g_7c4cf0 != 0 {
        o.flips += 1;
    }
    if s.flag_5a9_bit2 {
        o.flips += 1;
    }
    if s.g_7c4cf8 != 0 && s.obj5b0_flag4 && s.obj5b0_5f4_zero {
        val = (f64::from(val) * f64::from_bits(R629JM_5910B7_BITS)) as f32;
    }
    o.stored = Some(val);
    o
}

// --- sub_4E9880 -----------------------------------------------------------

fn r629jm_4e9880_model(v: &mut [f32; 3], a2: f32, a3: f32, a4: f32) {
    let k = f64::from_bits(R629JM_5A9E68_BITS);
    let kinv = f64::from_bits(R629JM_5A9E78_BITS);
    if a2.to_bits() & R629JM_4E98_ABS_MASK != 0 {
        let r =
            ((f64::from(v[1]) * f64::from(v[1]) + f64::from(v[2]) * f64::from(v[2])).sqrt()) as f32;
        let theta = f64::from(v[2]).atan2(f64::from(v[1])) * kinv;
        let t = (theta + f64::from(a2)) as f32;
        v[2] = ((f64::from(t) * k).sin() * f64::from(r)) as f32;
        v[1] = ((f64::from(t) * k).cos() * f64::from(r)) as f32;
    }
    if a3.to_bits() & R629JM_4E98_ABS_MASK != 0 {
        let r =
            ((f64::from(v[0]) * f64::from(v[0]) + f64::from(v[1]) * f64::from(v[1])).sqrt()) as f32;
        let theta = f64::from(v[0]).atan2(f64::from(v[1])) * kinv;
        let t = (theta + f64::from(a3)) as f32;
        v[0] = ((f64::from(t) * k).cos() * f64::from(r)) as f32;
        v[1] = ((f64::from(t) * k).sin() * f64::from(r)) as f32;
    }
    if a4.to_bits() & R629JM_4E98_ABS_MASK != 0 {
        let r =
            ((f64::from(v[0]) * f64::from(v[0]) + f64::from(v[2]) * f64::from(v[2])).sqrt()) as f32;
        let theta = f64::from(v[0]).atan2(f64::from(v[2])) * kinv;
        let t = (theta + f64::from(a4)) as f32;
        v[0] = ((f64::from(t) * k).cos() * f64::from(r)) as f32;
        v[2] = ((f64::from(t) * k).sin() * f64::from(r)) as f32;
    }
    let v2 = v[1] * v[1] + v[0] * v[0] + v[2] * v[2];
    let len = v2.sqrt();
    if (len as f64).abs() != 0.0 {
        let inv = 1.0f32 / len;
        v[0] *= inv;
        v[1] *= inv;
        v[2] *= inv;
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        R629JM_U32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing obs {}", label))
            .vals
    }

    #[test]
    fn r629jm_code_pins_total() {
        assert_eq!(R629JM_FUNCS.len(), 12);
        let mut total = 0u32;
        for f in R629JM_FUNCS.iter() {
            assert!(f.size >= 324 && f.size <= 334);
            assert!(f.test.starts_with("r629jm_"));
            assert_eq!(f.sha256.len(), 64);
            total += u32::from(f.size);
        }
        assert_eq!(total, R629JM_TOTAL_BYTES);
        assert_eq!(R629JM_TOTAL_BYTES, 3952);
    }

    #[test]
    fn r629jm_484fb0_gate_and_strings() {
        assert_eq!(obs("5B9F84.0"), [0; 7]);
        assert_eq!(obs("5B9F84.6"), [3; 7]);
        assert_eq!(obs("5B7630.0"), [320; 7]);
        assert_eq!(obs("5B7630.1"), [339; 7]);
        assert_eq!(obs("5B7630.2"), [321; 7]);
        assert_eq!(obs("5B7630.3"), [0; 7]);
        assert_eq!(R629JM_5B9F84_LE18, [202, 202, 202, 202, 202, 232, 202]);
        assert_eq!(R629JM_484_STRING_ID, 782);
        assert_eq!(R629JM_484_TAG_ADD, 301);
        assert_eq!(R629JM_STR_FMT2, b"%s, %s\0");
        assert_eq!(R629JM_STR_FMT1, b"%s\0");
        // index = 7*hi16 + 49*field4248
        assert_eq!(r629jm_484fb0_index(0, 0), 0);
        assert_eq!(r629jm_484fb0_index(0, 1), 49);
        assert_eq!(r629jm_484fb0_index(6 << 16, 0), 42);
        assert_eq!(r629jm_484fb0_index(1 << 16, 2), 7 + 98);
        let base = R629Jm484In {
            ready: true,
            handle: true,
            table_value: 18,
            gate_6d80: true,
            gate_6e30: true,
            level_id: 0x140,
            title_id: 0xABC,
        };
        let out = r629jm_484fb0_model(&base).unwrap();
        assert_eq!(
            (out.s1_a, out.s1_b, out.s2, out.s3),
            (320, 0x30E, 18 + 301, 0xABC)
        );
        // 0x12 <= passes, 0x13 fails; negative is rejected through the unsigned compare.
        assert!(r629jm_484fb0_model(&R629Jm484In {
            table_value: 0x13,
            ..base
        })
        .is_none());
        assert!(r629jm_484fb0_model(&R629Jm484In {
            table_value: -1,
            ..base
        })
        .is_none());
        assert!(r629jm_484fb0_model(&R629Jm484In {
            gate_6d80: false,
            ..base
        })
        .is_none());
        assert!(r629jm_484fb0_model(&R629Jm484In {
            gate_6e30: false,
            ..base
        })
        .is_none());
        assert!(r629jm_484fb0_model(&R629Jm484In {
            ready: false,
            ..base
        })
        .is_none());
        assert!(r629jm_484fb0_model(&R629Jm484In {
            handle: false,
            ..base
        })
        .is_none());
        assert!(r629jm_484fb0_model(&R629Jm484In {
            table_value: 0,
            ..base
        })
        .is_some());
    }

    #[test]
    fn r629jm_508610_guard_and_texel_replace() {
        assert_eq!(R629JM_508_SIG_OFF, 2276);
        assert_eq!(R629JM_508_SIG, 0x7F46_BE1E);
        assert_eq!(R629JM_508_TEXEL, 0xFFBE_9664);
        assert_eq!(obs("5ABC98[0]"), [4; 7]);
        assert_eq!(obs("5ABC9C[0]"), [0; 7]);
        assert_eq!(obs("5ABC40[4]"), [0x7FF4_281B; 7]);
        assert_eq!(obs("5ABC60[0]"), [0xFFFF_D573; 7]);
        // 40A500's two table reads with the dumped index 4 / 0.
        assert_eq!(obs("5ABC40[4]")[0], 0x7FF4_281B);
        // the 4-byte pattern 1e be 46 7f occurs 8/7/7/8/3/0/8 times; pairfinal has it
        // at 0x5BAF444 and 0x5DB1CEC (8 dword copies), dialog has none.
        assert_eq!(R629JM_508_SIG_HITS, [8, 7, 7, 8, 3, 0, 8]);
        assert_eq!(0x7F46_BE1Eu32.to_le_bytes(), [0x1e, 0xbe, 0x46, 0x7f]);

        let mut a2 = vec![0u8; R629JM_508_SIG_OFF + 64];
        a2[R629JM_508_SIG_OFF..R629JM_508_SIG_OFF + 4]
            .copy_from_slice(&R629JM_508_SIG.to_le_bytes());
        let mut a3 = vec![0u8; 18 + 16];
        a3[12..14].copy_from_slice(&2u16.to_le_bytes());
        a3[14..16].copy_from_slice(&2u16.to_le_bytes());
        for (i, v) in [R629JM_508_TEXEL, 0x1122_3344, R629JM_508_TEXEL, 0x0102_0304]
            .iter()
            .enumerate()
        {
            a3[18 + 4 * i..22 + 4 * i].copy_from_slice(&v.to_le_bytes());
        }
        let n = r629jm_508610_model(&mut a2, &mut a3, 0xCAFE_BABE, 0x1234_5678);
        assert_eq!(n, 2);
        assert_eq!(&a3[18..22], &0x1234_5678u32.to_le_bytes());
        assert_eq!(&a3[26..30], &0x1234_5678u32.to_le_bytes());
        assert_eq!(&a3[22..26], &0x1122_3344u32.to_le_bytes());
        for j in 0..16 {
            assert_eq!(
                r629jm_le_u32(&a2[R629JM_508_SIG_OFF + 4 * j..]),
                0xCAFE_BABE
            );
        }
        // guard: each of the four signature bytes is required.
        for k in 0..4 {
            let mut b2 = a2.clone();
            b2[R629JM_508_SIG_OFF + k] ^= 0xFF;
            let mut b3 = vec![0u8; 18 + 4];
            b3[12..14].copy_from_slice(&1u16.to_le_bytes());
            b3[14..16].copy_from_slice(&1u16.to_le_bytes());
            b3[18..22].copy_from_slice(&R629JM_508_TEXEL.to_le_bytes());
            assert_eq!(r629jm_508610_model(&mut b2, &mut b3, 1, 2), 0);
            assert_eq!(&b3[18..22], &R629JM_508_TEXEL.to_le_bytes());
        }
        // a3[0] offset shifts the texel start (a3+18+a3[0]); width*height bounds.
        let mut a3b = vec![0u8; 22 + 4];
        a3b[0] = 4;
        a3b[12..14].copy_from_slice(&1u16.to_le_bytes());
        a3b[14..16].copy_from_slice(&1u16.to_le_bytes());
        a3b[22..26].copy_from_slice(&R629JM_508_TEXEL.to_le_bytes());
        let mut a2b = a2.clone();
        a2b[R629JM_508_SIG_OFF..R629JM_508_SIG_OFF + 4]
            .copy_from_slice(&R629JM_508_SIG.to_le_bytes());
        assert_eq!(r629jm_508610_model(&mut a2b, &mut a3b, 7, 9), 1);
        assert_eq!(&a3b[22..26], &9u32.to_le_bytes());
        // null stand-ins (short slices) do nothing.
        assert_eq!(r629jm_508610_model(&mut [], &mut a3, 1, 2), 0);
    }

    #[test]
    fn r629jm_525c70_mode_and_rng_calls() {
        assert_eq!(obs("661A64"), [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(obs("87EE6C"), [0; 7]);
        assert_eq!(R629JM_OBJ7_244, [0, 0, 0, 3, 4, 0, 0]);
        assert_eq!(R629JM_OBJ7_504, [11, 11, 11, 11, 11, 0, 11]);
        assert_eq!(R629JM_OBJ7_676, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R629JM_OBJ7_684, [0; 7]);
        assert_eq!(R629JM_OBJ_676, [8, 7, 6, 5, 4, 3, 2, 1]);
        assert_eq!(obs("661AC8.7")[0], 0x0066_6964);
        assert_eq!(R629JM_OBJ7_248[3], 3);

        // pairfinal state: object 7 matched, 504=11, 684=0, 244=0 -> 896 > 768.
        let mut rng = || 0u32;
        let (v, calls, matched) =
            r629jm_525c70_model(11, 0, 0, 1, &R629JM_OBJ_676, 0, Some(100), 0, 1, &mut rng);
        assert_eq!((v, calls, matched), (896, vec![29], Some(7)));
        let mut rng1 = || 1u32;
        let (v1, calls1, _) =
            r629jm_525c70_model(11, 0, 0, 1, &R629JM_OBJ_676, 0, Some(100), 0, 1, &mut rng1);
        assert_eq!(v1, 896);
        assert_eq!(calls1, vec![30]);
        // inputlive: 244=3 -> 100 is in (64,768): v11/64+16+bit4(rng).
        let mut rng = || 0u32;
        let (v, calls, _) =
            r629jm_525c70_model(11, 0, 3, 1, &R629JM_OBJ_676, 0, Some(100), 0, 1, &mut rng);
        assert_eq!((v, calls), (100, vec![17]));
        let mut rng = || 0x10u32;
        let (_, calls, _) =
            r629jm_525c70_model(11, 0, 4, 1, &R629JM_OBJ_676, 0, Some(100), 0, 1, &mut rng);
        assert_eq!(calls, vec![18]);
        // 244=0 forces 896; a3==0 skips all sub_525B60 calls.
        let mut rng = || 0u32;
        let (v, calls, _) =
            r629jm_525c70_model(11, 0, 0, 1, &R629JM_OBJ_676, 0, Some(100), 0, 0, &mut rng);
        assert_eq!((v, calls), (896, Vec::<u32>::new()));
        // 87EE6C[a2] nonzero short-circuits before 896/64/768.
        let mut rng = || 0u32;
        let (v, calls, _) =
            r629jm_525c70_model(11, 0, 0, 1, &R629JM_OBJ_676, 0, Some(100), 1, 1, &mut rng);
        assert_eq!((v, calls), (100, Vec::<u32>::new()));
        // <64 && 676==1: call (rng&1)+10; 896 path not taken because 244!=0.
        let mut rng = || 3u32;
        let (v, calls, _) = r629jm_525c70_model(11, 0, 5, 1, &[1], 10, Some(10), 0, 1, &mut rng);
        assert_eq!((v, calls), (10, vec![11]));
        // <64 && 676!=1: v11 raised to 64, then the else-branch: 64/64+16+bit = 17/18.
        let mut rng = || 0u32;
        let (v, calls, _) = r629jm_525c70_model(11, 0, 5, 0, &[0], 10, None, 0, 1, &mut rng);
        assert_eq!((v, calls), (64, vec![17]));
        // early return: flag504 odd && mode 684 == 3 -> 0, no call, no lookup.
        let mut rng = || 0u32;
        let (v, calls, matched) =
            r629jm_525c70_model(1, 3, 3, 1, &R629JM_OBJ_676, 0, Some(100), 0, 1, &mut rng);
        assert_eq!((v, calls, matched), (0, Vec::<u32>::new(), None));
        // odd 504 with mode 4 is not rejected.
        let mut rng = || 0u32;
        let (v, _, m) =
            r629jm_525c70_model(1, 4, 3, 1, &R629JM_OBJ_676, 0, Some(100), 0, 0, &mut rng);
        assert_eq!((v, m), (100, Some(7)));
        // even 504 with mode 3 is not rejected.
        let mut rng = || 0u32;
        let (v, _, m) =
            r629jm_525c70_model(10, 3, 3, 1, &R629JM_OBJ_676, 0, Some(100), 0, 0, &mut rng);
        assert_eq!((v, m), (100, Some(7)));
    }

    #[test]
    fn r629jm_441250_clamped_pose() {
        assert_eq!(f64::from_bits(R629JM_592B02_BITS), -0.05);
        assert_eq!(f32::from_bits(R629JM_592B0A_BITS), 0.05);
        assert_eq!(f32::from_bits(R629JM_592B0E_BITS), -0.05);
        assert_eq!(f32::from_bits(R629JM_592B12_BITS), 0.5);
        assert_eq!(R629JM_60F64_BITS, 0x4270_0000);
        let base = R629Jm441In {
            enabled: true,
            mode: 1,
            yaw974: 0.25,
            pitch978: 0.3,
            f444: 100.0,
            f4f4_bits: 0,
            a1_50: 0.125,
        };
        // mode 1: f444 * -0.05 = -5 -> clamp to -0.05; roll = pitch978.
        let o = r629jm_441250_model(&base).unwrap();
        assert_eq!(o.yaw, 0.375);
        assert_eq!(o.pitch, -0.05);
        assert_eq!(o.roll, 0.3);
        // negative input clamps to +0.05, mid value stays, zero stays.
        for (f444, want) in [(-100.0f32, 0.05f32), (0.2, -0.01), (0.0, 0.0), (1.0, -0.05)] {
            let o = r629jm_441250_model(&R629Jm441In { f444, ..base }).unwrap();
            assert!((o.pitch - want).abs() < 1e-7, "f444={f444}");
        }
        // not mode 1: pitch=0, roll = pitch978 * 0.5.
        let o = r629jm_441250_model(&R629Jm441In { mode: 0, ..base }).unwrap();
        assert_eq!((o.pitch, o.roll), (0.0, 0.15));
        // bits > 60.0f: roll halved.
        let o = r629jm_441250_model(&R629Jm441In {
            f4f4_bits: 0x4270_0001,
            ..base
        })
        .unwrap();
        assert_eq!(o.roll, 0.15);
        let o = r629jm_441250_model(&R629Jm441In {
            f4f4_bits: 0x4270_0000,
            ..base
        })
        .unwrap();
        assert_eq!(o.roll, 0.3);
        let o = r629jm_441250_model(&R629Jm441In {
            mode: 0,
            f4f4_bits: 0x4270_0001,
            ..base
        })
        .unwrap();
        assert_eq!(o.roll, 0.075);
        // negative float bits never pass the signed compare.
        let o = r629jm_441250_model(&R629Jm441In {
            f4f4_bits: 0xBF80_0000,
            ..base
        })
        .unwrap();
        assert_eq!(o.roll, 0.3);
        // disabled: byte[a2+6]==0 returns before all calls.
        assert!(r629jm_441250_model(&R629Jm441In {
            enabled: false,
            ..base
        })
        .is_none());
        assert_eq!(R629JM_441_MODE_OFF, 0xE0);
        assert_eq!(R629JM_441_PITCH_OFF, 2420);
        assert_eq!(R629JM_441_ROLL_OFF, 2424);
        assert_eq!(R629JM_441_F444_OFF, 0x444);
        assert_eq!(R629JM_441_OUT_OFF, 44);
    }

    #[test]
    fn r629jm_56cbf0_adjacency_table() {
        // f(eax,edx,ecx,ebx) = distinct packing of the four call args.
        let mut f =
            |eax: u32, edx: u32, ecx: u32, ebx: u32| (eax << 24) ^ (edx << 16) ^ (ecx << 8) ^ ebx;
        let t = r629jm_56cbf0_model(0x11223344, 0xAABBCCDD, 0x55667788, &mut f);
        let a2 = 0x11223344u32;
        let a3 = 0xAABBCCDDu32;
        let a4 = 0x55667788u32;
        assert_eq!(t[0], a4);
        assert_eq!(t[1], a3);
        assert_eq!(t[2], f(a3, 3, 1, a4));
        assert_eq!(t[3], f(a3, 2, 2, a4));
        assert_eq!(t[4], f(a3, 1, 3, a4));
        assert_eq!(t[5], f(a4, 4, 1, a2));
        assert_eq!(t[6], f(a4, 3, 2, a2));
        assert_eq!(t[7], f(a4, 2, 3, a2));
        assert_eq!(t[8], f(a4, 1, 4, a2));
        assert_eq!(t[9], a2);
        assert_eq!(t[10], f(a2, 4, 1, a3));
        assert_eq!(t[11], f(a2, 3, 2, a3));
        assert_eq!(t[12], f(a2, 2, 3, a3));
        assert_eq!(t[13], f(a2, 1, 4, a3));
        assert_eq!((t[14], t[15]), (0, 0));
        // high byte of a4 clear: v8=v9=0, the 4-edge slot and the 4+3 calls see 0.
        let mut f =
            |eax: u32, edx: u32, ecx: u32, ebx: u32| (eax << 24) ^ (edx << 16) ^ (ecx << 8) ^ ebx;
        let t = r629jm_56cbf0_model(0x11223344, 0xAABBCCDD, 0x00FF_EEBB, &mut f);
        assert_eq!(
            (t[0], t[5], t[8]),
            (0, f(0, 4, 1, 0x11223344), f(0, 1, 4, 0x11223344))
        );
        // a4 with only the high byte set does pass the mask.
        let mut f =
            |eax: u32, edx: u32, ecx: u32, ebx: u32| (eax << 24) ^ (edx << 16) ^ (ecx << 8) ^ ebx;
        let t = r629jm_56cbf0_model(1, 2, 0xFF00_0000, &mut f);
        assert_eq!(t[0], 0xFF00_0000);
    }

    #[test]
    fn r629jm_4067a0_candidate_gate() {
        assert_eq!(obs("7C4CF8"), [0; 7]);
        assert_eq!(obs("7C4CFC"), [0; 7]);
        assert_eq!(R629JM_OBJ7_504[0], 11);
        assert_eq!(R629JM_OBJ7_684[0], 0);
        // 5CD09C points at a row of 4-byte entries; byte +1 has bit 1 clear.
        assert_eq!(obs("5CD09C")[0], 153958008);
        assert_eq!(0x0101_0030u32 & 0x0000_FF00, 0);
        let base = R629Jm4067In {
            list: true,
            v2_nonzero: true,
            v2_first_nonzero: true,
            v2_has_3c: true,
            v9_present: true,
            v9_flag_504: true,
            v9_mode: 0,
            row_flags: 0,
            lookup: 50,
            g_7c4cf8: false,
            g_7c4cfc: false,
        };
        let o = r629jm_4067a0_model(&base);
        assert_eq!(o.ret, 1);
        assert_eq!(o.set_word, Some((0, 10)));
        // exactly 50 / -50 pass; 49 / -49 fall into the stored path.
        for lk in [50i32, -50] {
            let o = r629jm_4067a0_model(&R629Jm4067In { lookup: lk, ..base });
            assert_eq!(o.ret, 1, "lookup={lk}");
        }
        for lk in [49i32, -49] {
            let o = r629jm_4067a0_model(&R629Jm4067In { lookup: lk, ..base });
            assert_eq!((o.ret, o.out_29c, o.flag_1f0), (0, 1, false), "lookup={lk}");
        }
        // flag only when one of the two dump globals is nonzero.
        assert!(!r629jm_4067a0_model(&R629Jm4067In { lookup: 10, ..base }).flag_1f0);
        assert!(
            r629jm_4067a0_model(&R629Jm4067In {
                lookup: 10,
                g_7c4cf8: true,
                ..base
            })
            .flag_1f0
        );
        assert!(
            r629jm_4067a0_model(&R629Jm4067In {
                lookup: 10,
                g_7c4cfc: true,
                ..base
            })
            .flag_1f0
        );
        // rejections: row flag bit1, (504&1)&&684 in {3,4}; missing pointers.
        assert_eq!(
            r629jm_4067a0_model(&R629Jm4067In {
                row_flags: 2,
                ..base
            }),
            R629Jm4067Out::default()
        );
        for m in [3u32, 4] {
            assert_eq!(
                r629jm_4067a0_model(&R629Jm4067In { v9_mode: m, ..base }),
                R629Jm4067Out::default()
            );
        }
        assert_eq!(
            r629jm_4067a0_model(&R629Jm4067In { v9_mode: 5, ..base }).ret,
            1
        );
        for f in [
            R629Jm4067In {
                list: false,
                ..base
            },
            R629Jm4067In {
                v2_nonzero: false,
                ..base
            },
            R629Jm4067In {
                v2_first_nonzero: false,
                ..base
            },
            R629Jm4067In {
                v9_present: false,
                ..base
            },
        ] {
            assert_eq!(r629jm_4067a0_model(&f), R629Jm4067Out::default());
        }
        // 50 branch without v2[0x3c] returns 0 and stores nothing.
        let o = r629jm_4067a0_model(&R629Jm4067In {
            v2_has_3c: false,
            ..base
        });
        assert_eq!(o, R629Jm4067Out::default());
    }

    #[test]
    fn r629jm_4dace0_template_and_clip() {
        assert_eq!(R629JM_TEMPLATE5BC55C[3], 0x3F7F_FF00);
        assert_eq!(R629JM_TEMPLATE5BC55C[11], 0x3F7F_FF00);
        assert_eq!(R629JM_TEMPLATE5BC55C[4], 0xFFFF_FFFF);
        assert_eq!(R629JM_TEMPLATE5BC55C[12], 0xFFFF_FFFF);
        assert_eq!(R629JM_TEMPLATE5BC55C[5], 0);
        assert_eq!(R629JM_TEMPLATE5BC55C[13], 0);
        assert_eq!(obs("680F78"), [f32::to_bits(0.0); 7]);
        assert_eq!(obs("680F7C")[0], f32::to_bits(3840.0));
        assert_eq!(obs("680F80")[0], f32::to_bits(120.0));
        assert_eq!(obs("680F84")[0], f32::to_bits(2040.0));
        assert_eq!(obs("680F94")[0], f32::to_bits(1.0));
        assert_eq!(obs("5BC568")[0], 0x3F7F_FF00);
        assert!(0x3F7F_FF00u32 < obs("680F94")[0]);
        let b = [
            f32::to_bits(0.0),
            f32::to_bits(3840.0),
            f32::to_bits(120.0),
            f32::to_bits(2040.0),
            f32::to_bits(1.0),
        ];
        // flags for one vertex: z first (16 overrides), then y, then x.
        let bx = |x: f32| f32::to_bits(x);
        assert_eq!(r629jm_4dace0_flags(bx(10.0), bx(130.0), 0x3F00_0000, &b), 0);
        assert_eq!(r629jm_4dace0_flags(bx(-1.0), bx(130.0), 0x3F00_0000, &b), 1);
        assert_eq!(
            r629jm_4dace0_flags(bx(3841.0), bx(130.0), 0x3F00_0000, &b),
            2
        );
        assert_eq!(
            r629jm_4dace0_flags(bx(3840.0), bx(130.0), 0x3F00_0000, &b),
            0
        );
        assert_eq!(r629jm_4dace0_flags(bx(10.0), bx(119.0), 0x3F00_0000, &b), 8);
        assert_eq!(
            r629jm_4dace0_flags(bx(10.0), bx(2041.0), 0x3F00_0000, &b),
            4
        );
        assert_eq!(r629jm_4dace0_flags(bx(10.0), bx(120.0), 0x3F00_0000, &b), 0);
        assert_eq!(
            r629jm_4dace0_flags(bx(10.0), bx(2040.0), 0x3F00_0000, &b),
            0
        );
        assert_eq!(r629jm_4dace0_flags(bx(10.0), bx(130.0), bx(1.0), &b), 16);
        assert_eq!(
            r629jm_4dace0_flags(bx(10.0), bx(130.0), 0x8000_0000, &b),
            16
        );
        // combined x/y bits are ORed.
        assert_eq!(
            r629jm_4dace0_flags(bx(3841.0), bx(119.0), 0x3F00_0000, &b),
            2 | 8
        );
        let tmpl = R629JM_TEMPLATE5BC55C;
        let args = [bx(10.0), bx(130.0), bx(0.5), bx(500.0), bx(1.0)];
        let out = r629jm_4dace0_model(args, &tmpl, &b);
        assert_eq!(out[0], bx(10.0));
        assert_eq!(out[1], bx(130.0));
        assert_eq!(out[4], bx(1.0));
        assert_eq!(out[8], bx(0.5));
        assert_eq!(out[9], bx(500.0));
        assert_eq!(out[12], bx(1.0));
        assert_eq!(out[5] & 0xFF, 0);
        assert_eq!(out[13] & 0xFF, 0);
        assert_eq!(out[3], 0x3F7F_FF00);
        // second quad sees v7[8],v7[9],v7[11]; v7[11] stays template 0.99998.
        assert_eq!(out[11], 0x3F7F_FF00);
        let args2 = [bx(-1.0), bx(5000.0), bx(10.0), bx(119.0), bx(1.0)];
        let out = r629jm_4dace0_model(args2, &tmpl, &b);
        assert_eq!(out[5] & 0xFF, 1 | 4);
        assert_eq!(out[13] & 0xFF, 8);
    }

    #[test]
    fn r629jm_4a62c0_glossary_rects() {
        assert_eq!(obs("7C4CE4"), [0; 7]);
        assert_eq!(obs("826518"), [0; 7]);
        assert_eq!(obs("74146C"), [0; 7]);
        assert_eq!(obs("8287C0"), [8; 7]);
        assert_eq!(R629JM_5B8B88, [4, 4, 4, 4, 3, 3, 3, 3, 4]);
        assert_eq!(
            R629JM_STR_GLOS,
            [b"glo1\0", b"glo2\0", b"glo4\0", b"glo3\0"]
        );
        assert_eq!(obs("5B8A68.0"), [0x0059_7E94; 7]);
        assert_eq!(obs("5B8B88.0"), [4; 7]);
        let counts = R629JM_5B8B88;
        let looks = [
            R629Jm4aLookup {
                d3: (0x123 << 16) | 0x2D,
                d_at2: 4 << 16,
                d_at4: 6 << 16,
            },
            R629Jm4aLookup {
                d3: (0x001 << 16) | 0x010,
                d_at2: -3 << 16,
                d_at4: -2 << 16,
            },
            R629Jm4aLookup {
                d3: 0x0000_0FFF,
                d_at2: 0,
                d_at4: 0,
            },
            R629Jm4aLookup {
                d3: 0xFFFF_FFFF,
                d_at2: 0x0002_0000,
                d_at4: -2 << 16,
            },
        ];
        let words = [100u16, 101, 102, 103];
        let out = r629jm_4a62c0_model(0, 0, &counts, &looks, &words);
        assert!(out.active);
        assert_eq!(out.rows.len(), 4);
        assert_eq!(
            out.rows[0],
            R629Jm4aRow {
                word: 100,
                x: 45,
                y: 291,
                x2: 47,
                y2: 294
            }
        );
        // -3 >> 16 = -3; trunc(-3/2) = -1 -> 16 + -1 = 15; -2/2 = -1 -> 1 + -1 = 0.
        assert_eq!(
            out.rows[1],
            R629Jm4aRow {
                word: 101,
                x: 16,
                y: 1,
                x2: 15,
                y2: 0
            }
        );
        assert_eq!(out.rows[2].x2, 0xFFF);
        // low 12 bits + signed half of (dword at +2 >> 16).
        assert_eq!(out.rows[3].x, 0xFFF);
        assert_eq!(out.rows[3].x2, 0x1000);
        assert_eq!(out.rows[3].y, 0xFFF);
        // inactive: sel >= 9, or gate != 0 with sel == 0 -> 4 words cleared.
        for (sel, gate) in [(9u32, 0u32), (0, 1), (9, 1)] {
            let o = r629jm_4a62c0_model(sel, gate, &counts, &looks, &words);
            assert!(!o.active, "sel={sel} gate={gate}");
            assert!(o.rows.is_empty());
            assert_eq!(o.cleared, [0; 4]);
        }
        // gate != 0 is allowed when sel != 0 (condition is gate==0 || sel!=0).
        let o = r629jm_4a62c0_model(1, 1, &counts, &looks, &words);
        assert!(o.active);
        assert_eq!(o.rows.len(), 4);
        assert_eq!(R629JM_4A_ENTRIES, 9);
        assert_eq!(R629JM_4A_STRIDE, 180);
        assert_eq!(R629JM_4A_ROW_STRIDE, 12);
    }

    #[test]
    fn r629jm_505820_weight_accumulator() {
        assert_eq!(obs("7C4B80"), [1; 7]);
        assert_eq!(obs("828DD0.0")[0], u32::from_le_bytes(*b"Cost"));
        assert_eq!(R629JM_STR_PS, b"%s:  \0");
        assert_eq!(R629JM_505_STRING_ID, 0x162);
        assert_eq!(R629JM_STR_COST, b"Cost");
        let quads = [
            [0.5f32, 0.5, 1.0, 2.0],
            [2.5, 0.0, 0.0, 0.0],
            [3.5, 0.0, 0.0, 0.0],
        ];
        let (count, acc, sums) = r629jm_505820_model(&quads);
        assert_eq!(count, 3);
        // sums are passed as f32: 4.0, 2.5, 3.5.
        assert_eq!(sums, vec![4.0, 2.5, 3.5]);
        // rint ties-to-even: 4 + 2 + 4 = 10.
        assert_eq!(acc, 10);
        // negative ties and a negative exact sum.
        let (_, acc, _) = r629jm_505820_model(&[[-2.5, 0.0, 0.0, 0.0], [-0.5, -0.5, 0.0, 0.0]]);
        assert_eq!(acc, (-2i32 - 1i32) as u32);
        // no elements: accumulator stays 0 and the trailing format still runs.
        let (count, acc, sums) = r629jm_505820_model(&[]);
        assert_eq!((count, acc, sums.len()), (0, 0, 0));
        // f32-rounded sum: 0.1 + 0.2 = 0.30000001 in f32.
        let s = r629jm_505_quad_f32([0.1, 0.2, 0.0, 0.0]);
        assert_eq!(s, 0.30000001f32);
        assert_eq!(r629jm_505_quad_f32([1.0, 2.0, 3.0, 4.0]), 10.0);
        // add order is q0+q1+q2+q3 (0x66,0x76,0x6e,0x72).
        assert_eq!(r629jm_505_quad_ext([0.0, 0.0, 1.5, 0.5]), 2.0);
    }

    #[test]
    fn r629jm_4e7860_grid_loop() {
        assert_eq!(obs("81DD14"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("5C448C"), [16; 7]);
        assert_ne!(R629JM_4E_FLAG_5C448C, 16);
        assert_eq!(R629JM_4E_TABLE, 0x0081_DD1C);
        assert_eq!(R629JM_4E_OUTER, 20);
        assert_eq!(R629JM_4E_INNER, 15);
        assert_eq!(R629JM_4E_STRIDE_Y, 180);
        assert_eq!(R629JM_4E_STRIDE_X, 12);
        // live dump: 5C448C=16 -> 551990(0); start=0 -> 20*15 = 300 iterations.
        let full = r629jm_4e7860_model(0, 16);
        assert_eq!(full.pre.len(), 11);
        assert_eq!(full.pre[0], "81DD14=1");
        assert_eq!(full.pre[1], "547C8C(16,3600,16,16)");
        assert_eq!(full.pre[2], "4694D0(32)");
        assert_eq!(full.pre[3], "551970(32)");
        assert_eq!(full.pre[5], "5555E0(0xFF000000,16,480)");
        assert_eq!(full.pre[7], "551970(640)");
        assert_eq!(full.pre[9], "551990(0)");
        assert_eq!(full.n_5558d0, 300);
        assert_eq!(full.n_5334f0, 300);
        assert_eq!(full.grid.len(), 300);
        assert_eq!(full.grid[0], (0, 0, 0x0081_DD1C));
        assert_eq!(full.grid[1], (0, 1, 0x0081_DD1C + 12));
        assert_eq!(full.grid[14], (0, 14, 0x0081_DD1C + 168));
        assert_eq!(full.grid[15], (1, 0, 0x0081_DD1C + 180));
        let last = full.grid[299];
        assert_eq!(last, (19, 14, 0x0081_DD1C + 180 * 19 + 12 * 14));
        assert_eq!(full.suffix, vec!["551E40(h1)", "54CA30", "551E40(h2)"]);
        // start >= 20 skips both loops but keeps the setup/epilogue calls.
        let none = r629jm_4e7860_model(20, 16);
        assert_eq!(none.grid.len(), 0);
        assert_eq!((none.n_5558d0, none.n_5334f0), (0, 0));
        assert_eq!(none.pre.len(), 11);
        assert_eq!(none.suffix.len(), 3);
        // start 19 -> one outer row = 15 iterations.
        let lastrow = r629jm_4e7860_model(19, 16);
        assert_eq!(lastrow.grid.len(), 15);
        assert_eq!(lastrow.grid[0], (19, 0, 0x0081_DD1C + 3420));
        // flag 8 selects the 255 branch.
        let eight = r629jm_4e7860_model(20, 8);
        assert_eq!(eight.pre[9], "551990(255)");
        // index formula as used for 5558D0 (v4*32,i*32) and 5334F0 ecx.
        let (v4, i) = (3u32, 7u32);
        assert_eq!(v4 * 32, 96);
        assert_eq!(i * 32, 224);
        assert_eq!(R629JM_4E_TABLE + 180 * v4 + 12 * i, 0x0081_DD1C + 624);
    }

    #[test]
    fn r629jm_402c40_pose_branch() {
        assert_eq!(obs("5CB41C"), [0; 7]);
        assert_eq!(obs("5CB424"), [0; 7]);
        assert_eq!(obs("7C4CF0"), [0; 7]);
        assert_eq!(obs("7C4CF8"), [0; 7]);
        assert_eq!(f32::from_bits(R629JM_402_C119_BITS), 1.1900001);
        assert_eq!(f32::from_bits(R629JM_402_C080_BITS), 0.80000001);
        assert_eq!(f64::from_bits(R629JM_5910B7_BITS), 0.8);
        let live = R629Jm402State {
            has_5b0: true,
            has_5b4: true,
            v6_first: 0,
            g_5cb41c: 0,
            g_5cb424: 0,
            g_7c4cf0: 0,
            g_7c4cf8: 0,
            flag_5a9_bit2: false,
            obj5b0_flag4: false,
            obj5b0_5f4_zero: true,
        };
        // dump state: |5CB41C| = 0 <= 13 -> 4026B0(a1, 1), no stores.
        let o = r629jm_402c40_model(&live, 0.5);
        assert!(o.call_4026b0);
        assert!(o.call_401670.is_none());
        assert!(o.stored.is_none());
        assert_eq!(o.n_40cf60, 0);
        // missing 5b0/5b4 -> 401670(a1, 1.19, 0).
        for missing in [
            R629Jm402State {
                has_5b0: false,
                ..live
            },
            R629Jm402State {
                has_5b4: false,
                ..live
            },
        ] {
            let o = r629jm_402c40_model(&missing, 0.5);
            assert_eq!(o.call_401670, Some(1.1900001));
            assert!(!o.call_4026b0);
        }
        // v6 first dword == 2 -> 4026B0 regardless of 5CB41C.
        let o = r629jm_402c40_model(
            &R629Jm402State {
                v6_first: 2,
                g_5cb41c: 100,
                ..live
            },
            0.5,
        );
        assert!(o.call_4026b0);
        // abs boundary: 13 hits 4026B0, 14 falls through; -14 has abs 14.
        assert!(
            r629jm_402c40_model(
                &R629Jm402State {
                    g_5cb41c: 13,
                    ..live
                },
                0.5
            )
            .call_4026b0
        );
        assert!(
            r629jm_402c40_model(
                &R629Jm402State {
                    g_5cb41c: -13,
                    ..live
                },
                0.5
            )
            .call_4026b0
        );
        let o = r629jm_402c40_model(
            &R629Jm402State {
                g_5cb41c: 14,
                ..live
            },
            0.5,
        );
        assert!(!o.call_4026b0 && o.call_401670.is_none());
        assert_eq!(o.stored, Some(0.5));
        assert_eq!(o.n_40cf60, 2);
        let o = r629jm_402c40_model(
            &R629Jm402State {
                g_5cb41c: -14,
                ..live
            },
            0.5,
        );
        assert_eq!(o.stored, Some(0.5));
        assert_eq!(o.n_40cf60, 2);
        // 5CB424 != 0: one 40CF60 call then 401670(a1, 0.80000001, 0).
        let o = r629jm_402c40_model(
            &R629Jm402State {
                g_5cb41c: 14,
                g_5cb424: 1,
                ..live
            },
            0.5,
        );
        assert_eq!(o.call_401670, Some(0.80000001));
        assert_eq!(o.n_40cf60, 1);
        assert!(o.stored.is_none());
        // two independent xor-0x80 flips; count them.
        let o = r629jm_402c40_model(
            &R629Jm402State {
                g_5cb41c: 14,
                g_7c4cf0: 1,
                flag_5a9_bit2: true,
                ..live
            },
            0.5,
        );
        assert_eq!(o.flips, 2);
        let o = r629jm_402c40_model(
            &R629Jm402State {
                g_5cb41c: 14,
                g_7c4cf0: 1,
                ..live
            },
            0.5,
        );
        assert_eq!(o.flips, 1);
        // trailing scale: needs 7C4CF8!=0 && byte[obj+0x1f8]&4 && dword[obj+0x5f4]==0.
        let scaled = R629Jm402State {
            g_5cb41c: 14,
            g_7c4cf8: 1,
            obj5b0_flag4: true,
            obj5b0_5f4_zero: true,
            ..live
        };
        let o = r629jm_402c40_model(&scaled, 10.0);
        assert_eq!(o.stored, Some(8.0));
        let o = r629jm_402c40_model(
            &R629Jm402State {
                obj5b0_flag4: false,
                ..scaled
            },
            10.0,
        );
        assert_eq!(o.stored, Some(10.0));
        let o = r629jm_402c40_model(
            &R629Jm402State {
                obj5b0_5f4_zero: false,
                ..scaled
            },
            10.0,
        );
        assert_eq!(o.stored, Some(10.0));
        let o = r629jm_402c40_model(
            &R629Jm402State {
                g_7c4cf8: 0,
                ..scaled
            },
            10.0,
        );
        assert_eq!(o.stored, Some(10.0));
        assert_eq!(R629JM_402_ABS_LIMIT, 13);
        assert_eq!((R629JM_402_D_5B4, R629JM_402_D_5B0), (0x5B4, 0x5B0));
    }

    #[test]
    fn r629jm_4e9880_turn_rotations() {
        assert_eq!(
            f64::from_bits(R629JM_5A9E68_BITS),
            f64::from_bits(R629JM_5A9E70_BITS)
        );
        assert!((f64::from_bits(R629JM_5A9E68_BITS) - 6.283184714).abs() < 1e-9);
        assert!((f64::from_bits(R629JM_5A9E78_BITS) - 0.159154958).abs() < 1e-9);
        let zero = [0.0f32, 0.0, 0.0];
        let mut v = [0.0f32, 1.0, 0.0];
        // quarter turn about x: y -> cos*t*1 ~ 0, z -> sin*t*1 ~ 1.
        r629jm_4e9880_model(&mut v, 0.25, 0.0, 0.0);
        assert!(v[0] == 0.0);
        assert!(v[1].abs() < 1e-5, "v1={}", v[1]);
        assert!((v[2] - 1.0).abs() < 1e-5, "v2={}", v[2]);
        // a3 block uses atan2(x, y): [1,0,0] + quarter turn -> t = 0.25+0.25 = 0.5 -> cos ~ -1.
        let mut v = [1.0f32, 0.0, 0.0];
        r629jm_4e9880_model(&mut v, 0.0, 0.25, 0.0);
        assert!((v[0] + 1.0).abs() < 1e-4, "v0={}", v[0]);
        assert!(v[1].abs() < 1e-4, "v1={}", v[1]);
        // a4 block uses atan2(x, z): same expectation on (x,z).
        let mut v = [1.0f32, 0.0, 0.0];
        r629jm_4e9880_model(&mut v, 0.0, 0.0, 0.25);
        assert!((v[0] + 1.0).abs() < 1e-4, "v0={}", v[0]);
        assert!(v[2].abs() < 1e-4, "v2={}", v[2]);
        // all deltas are turns: 0.25 = quarter circle (not 0.25 rad).
        let mut v = [0.0f32, 1.0, 0.0];
        r629jm_4e9880_model(&mut v, 0.5, 0.0, 0.0);
        assert!((v[1] + 1.0).abs() < 1e-4, "v1={}", v[1]);
        assert!(v[2].abs() < 1e-4, "v2={}", v[2]);
        // abs delta is compared through the 0x7fffffff mask: -0.0 skips.
        let mut v = [3.0f32, 4.0, 0.0];
        r629jm_4e9880_model(&mut v, -0.0, -0.0, -0.0);
        assert!((v[0] - 0.6).abs() < 1e-6, "v0={}", v[0]);
        assert!((v[1] - 0.8).abs() < 1e-6, "v1={}", v[1]);
        // zero vector stays zero through normalize.
        let mut v = zero;
        r629jm_4e9880_model(&mut v, 0.25, 0.25, 0.25);
        assert_eq!(v, zero);
        // combined rotations followed by normalize -> unit length.
        let mut v = [0.3f32, -0.7, 1.1];
        r629jm_4e9880_model(&mut v, 0.1, 0.2, 0.3);
        let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        assert!((n - 1.0).abs() < 1e-5, "norm={n}");
    }
}
