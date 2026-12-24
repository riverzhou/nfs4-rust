//! Round 628 Batch JC -- dump-numeric alignment of 12 functions (257..292 B, callers=2).
//!
//! Evidence comes only from the decompiled bodies, capstone over the pinned byte
//! ranges, and the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`,
//! never raw VA indexing). 11 of the 12 ranges are byte-identical in 7/7 dumps
//! (total 3200 B). `sub_51E420` is identical in 6/7 dumps; the `pause` capture
//! holds a different 257-byte body (fnv64 `0x1BD1_4430_BBB6_0801`).
//!
//! The module is a const table (`R628JC_FUNCS`, `R628JC_U32_OBS`) plus small,
//! table-driven executable models. External callees are represented by closures
//! or call-log sinks; dumped globals and immediates drive every branch checked
//! below. No reference image / similarity metric is consulted anywhere.

#![allow(dead_code)]

pub const R628JC_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R628JcFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub same_dumps: u8,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R628JC_FUNCS: [R628JcFn; 12] = [
    R628JcFn {
        name: "sub_41B2D0",
        ea: 0x0041_B2D0,
        size: 289,
        sha256: "276908b15c51a476c55e59a377c58a47448067f5bdb0951d79fbcf1a08807095",
        fnv64: 0xD258_162E_6DB0_42F8,
        same_dumps: 7,
        semantic: "sign=([a1+0x5A9]&2) xor 7C4CF0 -> +/-1; v8=[a1+0xF8], speed=41CA10(a1,1.7f,4,20); mode==10 && 548<v8<566 -> speed; else wrap(v8+4*sign,65A9D0); loop while 41C9C0(v,speed)!=0 && |i|>0.6: v=wrap(v+sign), i=41D8D0(v8,v)",
        test: "r628jc_41b2d0_position_wrap",
    },
    R628JcFn {
        name: "sub_46F5E0",
        ea: 0x0046_F5E0,
        size: 292,
        sha256: "a3dd38f2ceacdf4a37495444d95ede50a78cd7adff201d571927a19bd3b6ae03",
        fnv64: 0xADC4_DB41_CD5F_B3F6,
        same_dumps: 7,
        semantic: "5B2C44=0xF874AF01; 46F5A0(a1,3*a1) sets m=a1|1, x=(3*a1)|1; 8 rounds x=mul(x,m) then x=low16; 5B2C44=low16(last), 689DBC=last, return (last&0xFFFF00)>>8",
        test: "r628jc_46f5e0_lcg_state",
    },
    R628JcFn {
        name: "sub_4FF580",
        ea: 0x004F_F580,
        size: 292,
        sha256: "56ccb9cc349540f135712a235cda6775f59696f3b6feb9724b59b531f7a08654",
        fnv64: 0x81D2_EC59_40A9_7E48,
        same_dumps: 7,
        semantic: "row=[a1+0x1E8]; reads dword [0x7C4D84+0x70*row]==1 (value unused); byte +0x44E=2,+0x453=2,+0x44F=0; 17 dwords zero at 0x2CC, 0x2D0..0x2E4, 0x434..0x448, 0x4E4, 0x500, 0x510, 0x514",
        test: "r628jc_4ff580_reset_fields",
    },
    R628JcFn {
        name: "sub_466E90",
        ea: 0x0046_6E90,
        size: 257,
        sha256: "12f5110f8b8901798c1486ddf34e2a9bc87a861dd2772bb11bef08de7ee37885",
        fnv64: 0x553E_B8FD_6B92_7B8E,
        same_dumps: 7,
        semantic: "for i in 0..16: sprintf 'xs%02d'; 5346E0 -> (word,v7) stored at 0x683448+28*i: +0=word,+4=v7[3]&0xFFF,+8=(v7[3]>>16)&0xFFF,+0x14=(i32)(v7[1] as i16),+0x18=(i32)v7[1]>>16; then 'xsbk' -> 0x683608",
        test: "r628jc_466e90_xs_table",
    },
    R628JcFn {
        name: "sub_51E420",
        ea: 0x0051_E420,
        size: 257,
        sha256: "0a187f2681e5b63d479aa376b70462d890970c4b8aa332ef5cbc91dd7ce736e3",
        fnv64: 0xC2B2_7DF6_25F7_CBD0,
        same_dumps: 6,
        semantic: "519FA0(853A90,&v18,&v20,&v19,&v21) copies 4 dwords; uses v20=view[2] (3840 normal, 640 dialog); A..D=v20*a{1..4}/640 truncated; 51E030(A,B,B,A+D,A+D,B+C,A,B+C,a5..a12,a13,a14,0)",
        test: "r628jc_51e420_view_rect",
    },
    R628JcFn {
        name: "sub_438F10",
        ea: 0x0043_8F10,
        size: 258,
        sha256: "9520c8002b16aac1acc180aa019108666502ab6ed14c0c06645cf9928d3b355c",
        fnv64: 0xF066_F66C_63A7_2317,
        same_dumps: 7,
        semantic: "base=64F1A4, stride 84 B; best=0; d0=(a1[0]-rec0.x)^2+(a1[2]-rec0.z)^2; for i=4;i<65A9D0;i+=4: d=(a1[0]-rec[i].x)^2+(a1[2]-rec[i].z)^2; if d<bestd -> best=i",
        test: "r628jc_438f10_nearest_record",
    },
    R628JcFn {
        name: "sub_461DC0",
        ea: 0x0046_1DC0,
        size: 258,
        sha256: "abc2e63cd587ef717eb740e1b6b20de35753bebae63e9996ee97f7f2a9210485",
        fnv64: 0xB4A5_0B61_D682_B76E,
        same_dumps: 7,
        semantic: "if 853B5C>=853B64 && byte[a1+4]: d8=4E9A50(a1+8,a1+0xA4,a1+0xC8); dc=4F3FC0(a1); +0x19C=sqrt(a1[0x14]^2+a1[0x1C]^2); if (i32)dc_bits>=0x3F19999A: a1[0x18]+=f32(0xBE9CF5C3),4F5F20; else [a1+0x330]?a1[0x18]=max(...,0):a1[0x18]=0; if [a1+0x138]&&![a1+0x144]:4F63D0",
        test: "r628jc_461dc0_gate_and_update",
    },
    R628JcFn {
        name: "sub_563C28",
        ea: 0x0056_3C28,
        size: 258,
        sha256: "9bcc72b03cabf1a52e30968b9c32baf39ac47f07bb9c92c8517c678267e101fb",
        fnv64: 0xA05E_3760_E760_AF81,
        same_dumps: 7,
        semantic: "zero 38 dwords at a2; set 31 dword fields of a1 (offset 4: 0, 8:127, 0x1C:60, 0x30:64, 0x14/0x20:-1, 0x24/0x2C/0x94:1, ...) and a1[25]=0x5C61FC",
        test: "r628jc_563c28_init_fields",
    },
    R628JcFn {
        name: "sub_421440",
        ea: 0x0042_1440,
        size: 259,
        sha256: "fc5e609ed5d1ba0491d7c1dc90ca619919a68e1857db055a087232f7182b7534",
        fnv64: 0x9410_D94B_E428_1BDD,
        same_dumps: 7,
        semantic: "if 5CEA5C==0: 4216E0; 5CEA60=1; 530080(0xAB); 481E40; 15x 5113E0 if 729284 else 15x 492760; mciSendStringA('set cdaudio door open'); 481E20; 530080(0xDE,0xDF,0x32E,0x2FD) -> 5CEB98/9C/A0/A4; 481A00 callback 421130",
        test: "r628jc_421440_cd_init",
    },
    R628JcFn {
        name: "sub_45FD10",
        ea: 0x0045_FD10,
        size: 259,
        sha256: "b87c31f0e26e2ac7fba1ba353c5ef5cb877e96c23918c007d9a80dcea142ff5e",
        fnv64: 0xA8AC_4449_B790_C41C,
        same_dumps: 7,
        semantic: "x=eax,y=edx,w=ebx,h=ecx; 3 frame 537950 calls (y+1,h-2; colors 0xFF004BBE then 0xFF000006 x2); if !(8287C0&1): x+=2,y+=2,w-=4,h-=4; while v10<h: 537F30(x,y,x+w,y, i%4>=2?0xFF000F26:0xFF02132A), ++y",
        test: "r628jc_45fd10_stripe_rows",
    },
    R628JcFn {
        name: "sub_414C70",
        ea: 0x0041_4C70,
        size: 260,
        sha256: "b5484ddc79b4bfcb11f0a950ee53488ae437c0643b719e382cfa89eec99b60b6",
        fnv64: 0xBD75_13BD_CE94_BD6A,
        same_dumps: 7,
        semantic: "if 87EE74+3>=14 return; 413E80(a1)!=0 -> 413DA0(a1,0); if 4132E0(1) || rand%100>50 -> 413550(0,1,a1,41) else 413550(...,122)+v8=[a1+0x5B0]->[0x1E8], 413A80(0,1,?,rand%100<=50?121:120,v8); 413330; 413DA0(a1,10); 413330",
        test: "r628jc_414c70_branch_flow",
    },
    R628JcFn {
        name: "sub_4EB760",
        ea: 0x004E_B760,
        size: 261,
        sha256: "7d4dd9619bc16dbbc574d5dcf804d06a16af0b2df79fa49e406653753ee2ea07",
        fnv64: 0x5C0F_10D5_4030_F269,
        same_dumps: 7,
        semantic: "first loop fread_ into a1+1 in <=248 B chunks (a4 bytes), each 54A790 + 4FB400(size+1), fread 0 -> -1; then 821B20?510850(a2):fclose(a2); copy 300 B from 8219E8 to a1+1 in <=248 B chunks with same hooks; return 0",
        test: "r628jc_4eb760_chunked_copy",
    },
];

pub const R628JC_TOTAL_BYTES: u32 = 3200; // 289+292+292+257+257+258+258+258+259+259+260+261
pub const R628JC_TOTAL_PINNED: u32 = 7 * 3200 - 257; // pause copy of sub_51E420 differs

// ---------------------------------------------------------------------------
// Dump observations. Columns follow R628JC_DUMPS.
// ---------------------------------------------------------------------------

pub struct R628JcObs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R628JC_U32_OBS: &[R628JcObs] = &[
    R628JcObs {
        label: "41B2D0.7C4CF0",
        ea: 0x007C_4CF0,
        vals: [0; 7],
    },
    R628JcObs {
        label: "41B2D0.7C4CE4",
        ea: 0x007C_4CE4,
        vals: [0; 7],
    },
    R628JcObs {
        label: "41B2D0.65A9D0",
        ea: 0x0065_A9D0,
        vals: [0x43F, 0x43F, 0x43F, 0x43F, 0x43F, 0, 0x43F],
    },
    R628JcObs {
        label: "46F5E0.5B2C44",
        ea: 0x005B_2C44,
        vals: [0xB597, 0xB64B, 0x4E27, 0xA997, 0x772F, 0xF874_AF01, 0xEA1F],
    },
    R628JcObs {
        label: "46F5E0.5B2C48",
        ea: 0x005B_2C48,
        vals: [
            0x04DF_7493,
            0x0501_4659,
            0x0502_616D,
            0x06B1_D093,
            0x06B2_BD05,
            0x0000_0001,
            0x0AB3_6AD5,
        ],
    },
    R628JcObs {
        label: "46F5E0.689DBC",
        ea: 0x0068_9DBC,
        vals: [
            0xACE2_B597,
            0x6A1A_B64B,
            0x2C89_4E27,
            0x1F5D_A997,
            0x0FE4_772F,
            0,
            0x7CDF_EA1F,
        ],
    },
    R628JcObs {
        label: "4FF580.7C4D84",
        ea: 0x007C_4D84,
        vals: [1; 7],
    },
    R628JcObs {
        label: "4FF580.7C4DF4",
        ea: 0x007C_4DF4,
        vals: [1; 7],
    },
    R628JcObs {
        label: "4FF580.7C4E64",
        ea: 0x007C_4E64,
        vals: [1; 7],
    },
    R628JcObs {
        label: "4FF580.7C4ED4",
        ea: 0x007C_4ED4,
        vals: [1; 7],
    },
    R628JcObs {
        label: "466E90.683448",
        ea: 0x0068_3448,
        vals: [0; 7],
    },
    R628JcObs {
        label: "466E90.683608",
        ea: 0x0068_3608,
        vals: [0; 7],
    },
    R628JcObs {
        label: "51E420.853A90",
        ea: 0x0085_3A90,
        vals: [0; 7],
    },
    R628JcObs {
        label: "51E420.853A94",
        ea: 0x0085_3A94,
        vals: [0; 7],
    },
    R628JcObs {
        label: "51E420.853A98",
        ea: 0x0085_3A98,
        vals: [3840, 3840, 3840, 3840, 3840, 640, 3840],
    },
    R628JcObs {
        label: "51E420.853A9C",
        ea: 0x0085_3A9C,
        vals: [2160, 2160, 2160, 2160, 2160, 480, 2160],
    },
    R628JcObs {
        label: "438F10.64F1A4",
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
    R628JcObs {
        label: "438F10.65A9D0",
        ea: 0x0065_A9D0,
        vals: [0x43F, 0x43F, 0x43F, 0x43F, 0x43F, 0, 0x43F],
    },
    R628JcObs {
        label: "461DC0.853B5C",
        ea: 0x0085_3B5C,
        vals: [0x22F, 0x1D2, 0x1D4, 0x29D, 0x2A2, 0, 0x1D6],
    },
    R628JcObs {
        label: "461DC0.853B64",
        ea: 0x0085_3B64,
        vals: [0x200, 0x200, 0x200, 0x200, 0x200, 0, 0x200],
    },
    R628JcObs {
        label: "563C28.5C61FC",
        ea: 0x005C_61FC,
        vals: [0x7FFF_FFFF; 7],
    },
    R628JcObs {
        label: "563C28.5C6200",
        ea: 0x005C_6200,
        vals: [0x7F; 7],
    },
    R628JcObs {
        label: "421440.5CEA5C",
        ea: 0x005C_EA5C,
        vals: [0; 7],
    },
    R628JcObs {
        label: "421440.5CEA60",
        ea: 0x005C_EA60,
        vals: [0; 7],
    },
    R628JcObs {
        label: "421440.5CEB98",
        ea: 0x005C_EB98,
        vals: [0; 7],
    },
    R628JcObs {
        label: "421440.5CEB9C",
        ea: 0x005C_EB9C,
        vals: [0; 7],
    },
    R628JcObs {
        label: "421440.5CEBA0",
        ea: 0x005C_EBA0,
        vals: [0; 7],
    },
    R628JcObs {
        label: "421440.5CEBA4",
        ea: 0x005C_EBA4,
        vals: [0; 7],
    },
    R628JcObs {
        label: "421440.729284",
        ea: 0x0072_9284,
        vals: [1, 1, 1, 1, 1, 0, 1],
    },
    R628JcObs {
        label: "45FD10.8287C0",
        ea: 0x0082_87C0,
        vals: [8; 7],
    },
    R628JcObs {
        label: "414C70.87EE74",
        ea: 0x0087_EE74,
        vals: [0; 7],
    },
    R628JcObs {
        label: "4EB760.821B20",
        ea: 0x0082_1B20,
        vals: [0; 7],
    },
    R628JcObs {
        label: "4EB760.8219E8",
        ea: 0x0082_19E8,
        vals: [0; 7],
    },
];

// Float/double observations read through the same ranges-mapped dumps.
pub const R628JC_41B2D0_EPS_BITS: u64 = 0x3FE3_3333_3333_3333; // 0.6 at 0x591F48
pub const R628JC_41B2D0_SPEED_BITS: u32 = 0x3FD9_999A; // 1.7
pub const R628JC_41B2D0_DIVISOR_2: u32 = 0x3FD9_999A; // same 1.7 immediate
pub const R628JC_461DC0_STEP_BITS: u32 = 0xBE9C_F5C3; // -0.30656251 at 0x593BD5
pub const R628JC_461DC0_DC_MIN_BITS: u32 = 0x3F19_999A; // 0.6
pub const R628JC_438F10_REC0_HEAD: [u32; 9] = [
    0xBF66_E200,
    0xBD4B_D000,
    0x3FF3_C880,
    0,
    0x3F7C_0000,
    0,
    0x3F4A_0000,
    0,
    0xBF18_0000,
];
pub const R628JC_438F10_REC1086_HEAD: [u32; 9] = [
    0xC091_9640,
    0xBC98_6000,
    0x4097_5C00,
    0x3C00_0000,
    0x3F7C_0000,
    0,
    0x3F46_0000,
    0xBC00_0000,
    0xBF1C_0000,
];
pub const R628JC_438F10_REC0_NEAREST: usize = 1086;
pub const R628JC_438F10_REC0_DIST_BITS: u32 = 0x41AA_4F69; // 21.288774
pub const R628JC_438F10_REC0_WEIGHT_BITS: u32 = 0x3F79_A400; // 0.97515869

// String bytes observed in the dumps (same 7/7).
pub const R628JC_466E90_FMT: &[u8] = b"xs%02d\0";
pub const R628JC_466E90_SINGLE: &[u8] = b"xsbk\0";
pub const R628JC_421440_MCI_STR: &[u8] = b"set cdaudio door open\0";
pub const R628JC_421440_MCI_STR_VA: u32 = 0x0059_225C;

// ---------------------------------------------------------------------------
// sub_41B2D0 @ 0x0041B2D0: direction sign, early return and wrapped scan.
// ---------------------------------------------------------------------------
pub const R628JC_41B2D0_FLAG_OFF: u32 = 0x5A9;
pub const R628JC_41B2D0_INDEX_OFF: u32 = 0xF8;
pub const R628JC_41B2D0_MODE_10: u32 = 10;
pub const R628JC_41B2D0_INDEX_LO: i32 = 548; // 0x224
pub const R628JC_41B2D0_INDEX_HI: i32 = 566; // 0x236
pub const R628JC_41B2D0_SPEED_MIN: i32 = 4;
pub const R628JC_41B2D0_SPEED_MAX: i32 = 20;
pub const R628JC_41B2D0_FIRST_STEP: i32 = 4;
pub const R628JC_41B2D0_LOOP_STEP: i32 = 1;

/// `sub_41D8D0` weight: dot product of record[index] and record[candidate] at
/// byte offsets +0x18 and +0x20. Supplied as a closure in the model.
pub fn r628jc_41b2d0_wrap_add(v: i32, step: i32, count: i32) -> i32 {
    let s = v.wrapping_add(step);
    if step < 0 {
        if s < 0 {
            s.wrapping_add(count)
        } else {
            s
        }
    } else if s >= count {
        s.wrapping_sub(count)
    } else {
        s
    }
}

/// `sub_41C9C0`: signed modular difference in [-count/2, count/2].
pub fn r628jc_41b2d0_diff(a: i32, b: i32, count: i32) -> i32 {
    let half = count >> 1;
    let mut d = a.wrapping_sub(b);
    if d > half {
        d = d.wrapping_sub(count);
    } else if -half > d {
        d = d.wrapping_add(count);
    }
    d
}

pub fn r628jc_41b2d0_model(
    mode: u32,
    index: i32,
    flag_bit: bool,
    global_flag: bool,
    count: i32,
    speed: i32,
    mut weight: impl FnMut(i32, i32) -> f32,
) -> i32 {
    let sign = if global_flag != flag_bit { -1 } else { 1 };
    if mode == R628JC_41B2D0_MODE_10
        && index > R628JC_41B2D0_INDEX_LO
        && index < R628JC_41B2D0_INDEX_HI
    {
        return speed;
    }
    let mut v = r628jc_41b2d0_wrap_add(index, R628JC_41B2D0_FIRST_STEP * sign, count);
    let eps = f64::from_bits(R628JC_41B2D0_EPS_BITS);
    let mut i: f32 = 1.0;
    loop {
        if r628jc_41b2d0_diff(v, speed, count) == 0 {
            break;
        }
        if f64::from(i.abs()) <= eps {
            break;
        }
        v = r628jc_41b2d0_wrap_add(v, R628JC_41B2D0_LOOP_STEP * sign, count);
        i = weight(index, v);
    }
    v
}

// ---------------------------------------------------------------------------
// sub_46F5E0 @ 0x0046F5E0: 8-round 16-bit LCG state update.
// ---------------------------------------------------------------------------
pub const R628JC_46F5E0_SEED_INIT: u32 = 0xF874_AF01; // -126570751
pub const R628JC_46F5E0_ROUNDS: usize = 8;
pub const R628JC_46F5E0_STATE: u32 = 0x005B_2C44;
pub const R628JC_46F5E0_MULT: u32 = 0x005B_2C48;
pub const R628JC_46F5E0_FULL: u32 = 0x0068_9DBC;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R628Jc46Result {
    pub full: u32,
    pub state16: u32,
    pub ret: u16,
}

pub fn r628jc_46f5e0_model(a1: u32) -> R628Jc46Result {
    let m = a1 | 1;
    let mut x = (3u32.wrapping_mul(a1)) | 1;
    let mut last = 0u32;
    for _ in 0..R628JC_46F5E0_ROUNDS {
        last = x.wrapping_mul(m);
        x = last & 0xFFFF;
    }
    R628Jc46Result {
        full: last,
        state16: last & 0xFFFF,
        ret: ((last & 0x00FF_FF00) >> 8) as u16,
    }
}

// ---------------------------------------------------------------------------
// sub_4FF580 @ 0x004FF580: fixed field reset.
// ---------------------------------------------------------------------------
pub const R628JC_4FF580_ROW_INDEX_OFF: u32 = 0x1E8;
pub const R628JC_4FF580_ROW_READ: u32 = 0x007C_4D84;
pub const R628JC_4FF580_ROW_STRIDE: u32 = 0x70;
pub const R628JC_4FF580_BYTE_WRITES: &[(u32, u8)] = &[(0x44E, 2), (0x453, 2), (0x44F, 0)];
pub const R628JC_4FF580_DWORD_WRITES: &[u32] = &[
    0x2CC, 0x2D0, 0x2D4, 0x2D8, 0x2DC, 0x2E0, 0x2E4, 0x434, 0x438, 0x43C, 0x440, 0x444, 0x448,
    0x4E4, 0x500, 0x510, 0x514,
];

/// Applies the reset to a caller-provided byte image and returns the address
/// of the (discarded) row predicate read.
pub fn r628jc_4ff580_model(buf: &mut [u8], row: u32) -> u32 {
    for &(off, val) in R628JC_4FF580_BYTE_WRITES {
        buf[off as usize] = val;
    }
    for &off in R628JC_4FF580_DWORD_WRITES {
        buf[off as usize..off as usize + 4].copy_from_slice(&0u32.to_le_bytes());
    }
    R628JC_4FF580_ROW_READ.wrapping_add(R628JC_4FF580_ROW_STRIDE.wrapping_mul(row))
}

// ---------------------------------------------------------------------------
// sub_466E90 @ 0x00466E90: 16 named "xsNN" records + one "xsbk" record.
// ---------------------------------------------------------------------------
pub const R628JC_466E90_BASE: u32 = 0x0068_3448;
pub const R628JC_466E90_TAIL: u32 = 0x0068_3608;
pub const R628JC_466E90_STRIDE: u32 = 28;
pub const R628JC_466E90_ENTRIES: usize = 16;
pub const R628JC_466E90_OFF_D4: u32 = 4;
pub const R628JC_466E90_OFF_D8: u32 = 8;
pub const R628JC_466E90_OFF_D14: u32 = 0x14;
pub const R628JC_466E90_OFF_D18: u32 = 0x18;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R628JcXRecord {
    pub word0: u16,
    pub d4: u32,
    pub d8: u32,
    pub d14: i32,
    pub d18: i32,
}

pub fn r628jc_466e90_decode(word0: u16, v7: [u32; 4]) -> R628JcXRecord {
    R628JcXRecord {
        word0,
        d4: v7[3] & 0xFFF,
        d8: (v7[3] << 4) >> 20,
        d14: i32::from(v7[1] as u16 as i16),
        d18: (v7[1] as i32) >> 16,
    }
}

// ---------------------------------------------------------------------------
// sub_51E420 @ 0x0051E420: view-scaled rectangle for sub_51E030.
// ---------------------------------------------------------------------------
pub const R628JC_51E420_VIEW: u32 = 0x0085_3A90;
pub const R628JC_51E420_VIEW_W_OFF: u32 = 8;
pub const R628JC_51E420_DIV: i32 = 640; // 0x280

pub fn r628jc_51e420_model(v20: i32, a1: i32, a2: i32, a3: i32, a4: i32) -> [i32; 8] {
    let scale = |v: i32| v.wrapping_mul(v20) / R628JC_51E420_DIV;
    let a = scale(a1);
    let b = scale(a2);
    let c = scale(a3);
    let d = scale(a4);
    [
        a,
        b,
        b,
        a.wrapping_add(d),
        a.wrapping_add(d),
        b.wrapping_add(c),
        a,
        b.wrapping_add(c),
    ]
}

// ---------------------------------------------------------------------------
// sub_438F10 @ 0x00438F10: nearest XZ record from index 4 of the 84-byte table.
// ---------------------------------------------------------------------------
pub const R628JC_438F10_BASE_PTR: u32 = 0x0064_F1A4;
pub const R628JC_438F10_STRIDE: usize = 84;
pub const R628JC_438F10_FIRST: usize = 4;
pub const R628JC_438F10_COUNT: usize = 1087; // 0x43F

pub fn r628jc_438f10_dist(px: f32, pz: f32, x: f32, z: f32) -> f32 {
    let dx = px - x;
    let dz = pz - z;
    dx * dx + dz * dz
}

pub fn r628jc_438f10_model(
    px: f32,
    pz: f32,
    count: usize,
    mut record: impl FnMut(usize) -> (f32, f32),
) -> usize {
    let (x0, z0) = record(0);
    let mut best = 0usize;
    let mut best_d = r628jc_438f10_dist(px, pz, x0, z0);
    let mut i = R628JC_438F10_FIRST;
    while i < count {
        let (x, z) = record(i);
        let d = r628jc_438f10_dist(px, pz, x, z);
        if d < best_d {
            best = i;
            best_d = d;
        }
        i += R628JC_438F10_FIRST;
    }
    best
}

// ---------------------------------------------------------------------------
// sub_461DC0 @ 0x00461DC0: gate, three derived floats and state update.
// ---------------------------------------------------------------------------
pub const R628JC_461DC0_GATE_A: u32 = 0x0085_3B5C;
pub const R628JC_461DC0_GATE_B: u32 = 0x0085_3B64;
pub const R628JC_461DC0_GATE_BYTE: u32 = 4;
pub const R628JC_461DC0_OFF_D8: u32 = 0xD8;
pub const R628JC_461DC0_OFF_DC: u32 = 0xDC;
pub const R628JC_461DC0_OFF_19C: u32 = 0x19C;
pub const R628JC_461DC0_OFF_18: u32 = 0x18;
pub const R628JC_461DC0_OFF_330: u32 = 0x330;
pub const R628JC_461DC0_OFF_138: u32 = 0x138;
pub const R628JC_461DC0_OFF_144: u32 = 0x144;
pub const R628JC_461DC0_OFF_14: u32 = 0x14;
pub const R628JC_461DC0_OFF_1C: u32 = 0x1C;

#[derive(Clone, Copy, Debug, Default)]
pub struct R628Jc461State {
    pub byte4: u8,
    pub d8: f32,
    pub dc: f32,
    pub dist2: f32,
    pub val18: f32,
    pub f330: u32,
    pub f138: u32,
    pub f144: u32,
    pub f14: f32,
    pub f1c: f32,
}

pub fn r628jc_461dc0_model(
    st: &mut R628Jc461State,
    gate_a: u32,
    gate_b: u32,
    d8: f32,
    dc: f32,
    mut call: impl FnMut(&'static str),
) -> bool {
    if gate_a < gate_b || st.byte4 == 0 {
        return false;
    }
    call("4E9A50");
    st.d8 = d8;
    call("4F3FC0");
    st.dc = dc;
    st.dist2 = (st.f14 * st.f14 + st.f1c * st.f1c).sqrt();
    // The retail code compares the float bit pattern as a signed int (`cmp
    // dword [a1+0xdc], 0x3F19999A; jge`), not with an FP compare.
    if (st.dc.to_bits() as i32) >= (R628JC_461DC0_DC_MIN_BITS as i32) {
        st.val18 += f32::from_bits(R628JC_461DC0_STEP_BITS);
        call("4F5F20");
    } else if st.f330 != 0 {
        if st.val18 < 0.0 {
            st.val18 = 0.0;
        }
    } else {
        st.val18 = 0.0;
    }
    if st.f138 != 0 && st.f144 == 0 {
        call("4F63D0");
    }
    true
}

// ---------------------------------------------------------------------------
// sub_563C28 @ 0x00563C28: zero 38-dword target block and initialise 31 fields.
// ---------------------------------------------------------------------------
pub const R628JC_563C28_ZERO_DWORDS: usize = 38; // 0x98 bytes
pub const R628JC_563C28_FILE_PTR: u32 = 0x005C_61FC;
pub const R628JC_563C28_FIELDS: &[(u32, u32)] = &[
    (4, 0),
    (8, 127),
    (0xC, 0),
    (0x10, 127),
    (0x14, 0xFFFF_FFFF),
    (0x18, 0),
    (0x1C, 60),
    (0x20, 0xFFFF_FFFF),
    (0x24, 1),
    (0x28, 0),
    (0x2C, 1),
    (0x30, 64),
    (0x34, 0),
    (0x38, 127),
    (0x3C, 0),
    (0x40, 0),
    (0x44, 0),
    (0x48, 0),
    (0x4C, 0),
    (0x54, 0),
    (0x5C, 0),
    (0x64, R628JC_563C28_FILE_PTR),
    (0x70, 127),
    (0x74, 0),
    (0x78, 0),
    (0x7C, 0),
    (0x80, 0),
    (0x84, 0),
    (0x88, 0),
    (0x8C, 0),
    (0x94, 1),
];

pub fn r628jc_563c28_model(a1: &mut [u32], a2: &mut [u32]) {
    for w in a2.iter_mut().take(R628JC_563C28_ZERO_DWORDS) {
        *w = 0;
    }
    for &(off, val) in R628JC_563C28_FIELDS {
        a1[(off / 4) as usize] = val;
    }
}

// ---------------------------------------------------------------------------
// sub_421440 @ 0x00421440: CD audio init and sound-id allocation.
// ---------------------------------------------------------------------------
pub const R628JC_421440_INIT: u32 = 0x005C_EA5C;
pub const R628JC_421440_ACTIVE: u32 = 0x005C_EA60;
pub const R628JC_421440_IDS: u32 = 0x005C_EB98;
pub const R628JC_421440_CALLBACK: u32 = 0x0042_1130;
pub const R628JC_421440_ALLOC_INIT: u32 = 0xAB;
pub const R628JC_421440_ALLOC_CD: [u32; 4] = [0xDE, 0xDF, 0x32E, 0x2FD];
pub const R628JC_421440_TRACK_LOOPS: usize = 15;
pub const R628JC_421440_WAIT: u32 = 1000; // 0x3E8

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R628Jc421State {
    pub g5cea5c: u32,
    pub g5cea60: u32,
    pub g5ceb98: u64,
    pub g5ceb9c: u32,
    pub g5ceba0: u32,
    pub g5ceba4: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct R628Jc421Trace {
    pub init_calls: u32,
    pub track_calls: u32,
    pub bgm_calls: u32,
    pub allocs: Vec<u32>,
    pub calls: Vec<&'static str>,
    pub mci_ret: i32,
    pub register_tail: u32,
}

pub fn r628jc_421440_model(
    st: &mut R628Jc421State,
    mode_729284: u32,
    mci_ret: i32,
    mut alloc: impl FnMut(u32) -> u32,
    mut call: impl FnMut(&'static str),
) -> R628Jc421Trace {
    let mut t = R628Jc421Trace {
        mci_ret,
        ..Default::default()
    };
    if st.g5cea5c == 0 {
        t.init_calls += 1;
        call("4216E0");
    }
    st.g5cea60 = 1;
    let v6 = alloc(R628JC_421440_ALLOC_INIT);
    t.allocs.push(R628JC_421440_ALLOC_INIT);
    call("481E40");
    if mode_729284 != 0 {
        for _ in 0..R628JC_421440_TRACK_LOOPS {
            t.track_calls += 1;
            call("5113E0");
        }
    } else {
        for _ in 0..R628JC_421440_TRACK_LOOPS {
            t.bgm_calls += 1;
            call("492760");
        }
    }
    call("mciSendStringA");
    t.calls.push("mciSendStringA");
    call("481E20");
    let lo = alloc(R628JC_421440_ALLOC_CD[0]);
    let hi = alloc(R628JC_421440_ALLOC_CD[1]);
    let a = alloc(R628JC_421440_ALLOC_CD[2]);
    let b = alloc(R628JC_421440_ALLOC_CD[3]);
    t.allocs.extend_from_slice(&R628JC_421440_ALLOC_CD);
    st.g5ceb98 = u64::from(lo) | (u64::from(hi) << 32);
    st.g5ceb9c = hi;
    st.g5ceba0 = a;
    st.g5ceba4 = b;
    call("481A00");
    t.register_tail = R628JC_421440_CALLBACK;
    let _ = v6;
    t
}

// ---------------------------------------------------------------------------
// sub_45FD10 @ 0x0045FD10: three frame calls + striped scanline rows.
// ---------------------------------------------------------------------------
pub const R628JC_45FD10_COLOR_FRAME: u32 = 0xFF00_4BBE;
pub const R628JC_45FD10_COLOR_FILL: u32 = 0xFF00_0006;
pub const R628JC_45FD10_COLOR_STRIPE_A: u32 = 0xFF02_132A;
pub const R628JC_45FD10_COLOR_STRIPE_B: u32 = 0xFF00_0F26;
pub const R628JC_45FD10_FLAG_MASK: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R628Jc45Call {
    pub kind: u8, // 0 = 537950 frame, 1 = 537F30 row
    pub x: i32,
    pub y: i32,
    pub x2: i32,
    pub y2: i32,
    pub color: u32,
}

pub fn r628jc_45fd10_model(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    flag_8287c0: u32,
    mut emit: impl FnMut(R628Jc45Call),
) -> u32 {
    y += 1;
    h -= 2;
    emit(R628Jc45Call {
        kind: 0,
        x,
        y,
        x2: x + w,
        y2: y + h,
        color: R628JC_45FD10_COLOR_FRAME,
    });
    w -= 2;
    h -= 2;
    y += 1;
    x += 1;
    emit(R628Jc45Call {
        kind: 0,
        x,
        y,
        x2: x + w,
        y2: y + h,
        color: R628JC_45FD10_COLOR_FILL,
    });
    w -= 2;
    h -= 2;
    y += 1;
    x += 1;
    emit(R628Jc45Call {
        kind: 0,
        x,
        y,
        x2: x + w,
        y2: y + h,
        color: R628JC_45FD10_COLOR_FILL,
    });
    let mut count = 3u32;
    if (flag_8287c0 & R628JC_45FD10_FLAG_MASK) == 0 {
        x += 2;
        y += 2;
        w -= 4;
        h -= 4;
        let mut v10 = 0i32;
        let mut i = 1i32;
        while v10 < h {
            let color = if i % 4 >= 2 {
                R628JC_45FD10_COLOR_STRIPE_B
            } else {
                R628JC_45FD10_COLOR_STRIPE_A
            };
            emit(R628Jc45Call {
                kind: 1,
                x,
                y,
                x2: x + w,
                y2: y,
                color,
            });
            v10 += 1;
            i += 1;
            y += 1;
            count += 1;
        }
    }
    count
}

// ---------------------------------------------------------------------------
// sub_414C70 @ 0x00414C70: audio branch selection.
// ---------------------------------------------------------------------------
pub const R628JC_414C70_STATE: u32 = 0x0087_EE74;
pub const R628JC_414C70_OFFSET: u32 = 3;
pub const R628JC_414C70_LIMIT: u32 = 14;
pub const R628JC_414C70_BRANCH_41: u32 = 41;
pub const R628JC_414C70_BRANCH_122: u32 = 122;
pub const R628JC_414C70_VAR_120: i32 = 120;
pub const R628JC_414C70_VAR_121: i32 = 121;
pub const R628JC_414C70_THRESHOLD: u32 = 50;
pub const R628JC_414C70_CLASS_OFF: u32 = 0x5B0;
pub const R628JC_414C70_CLASS_FIELD: u32 = 0x1E8;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct R628Jc414Trace {
    pub calls: Vec<(&'static str, i32)>,
    pub branch: u32,
    pub var_code: i32,
    pub v8: u32,
    pub rand1_calls: u32,
    pub rand2_calls: u32,
}

pub fn r628jc_414c70_model(
    g_87ee74: u32,
    probe_413e80: bool,
    probe_4132e0: bool,
    mut rand1_rem: impl FnMut() -> u32,
    mut rand2_rem: impl FnMut(u32) -> u32,
    v8: u32,
    mut call: impl FnMut(&'static str, i32),
) -> Option<R628Jc414Trace> {
    if g_87ee74.wrapping_add(R628JC_414C70_OFFSET) >= R628JC_414C70_LIMIT {
        return None;
    }
    let mut t = R628Jc414Trace {
        v8,
        ..Default::default()
    };
    if probe_413e80 {
        t.calls.push(("413DA0", 0));
        call("413DA0", 0);
    }
    let take_41 = if probe_4132e0 {
        true
    } else {
        t.rand1_calls += 1;
        let r = rand1_rem() % 100;
        r > R628JC_414C70_THRESHOLD
    };
    if take_41 {
        t.branch = R628JC_414C70_BRANCH_41;
        t.calls.push(("413550", 41));
        call("413550", 41);
    } else {
        t.branch = R628JC_414C70_BRANCH_122;
        t.calls.push(("413550", 122));
        call("413550", 122);
        t.rand2_calls += 1;
        let r = rand2_rem(v8) % 100;
        let code = if r <= R628JC_414C70_THRESHOLD {
            R628JC_414C70_VAR_121
        } else {
            R628JC_414C70_VAR_120
        };
        t.var_code = code;
        t.calls.push(("413A80", code));
        call("413A80", code);
    }
    t.calls.push(("413330", 1));
    call("413330", 1);
    t.calls.push(("413DA0", 10));
    call("413DA0", 10);
    t.calls.push(("413330", 0));
    call("413330", 0);
    Some(t)
}

// ---------------------------------------------------------------------------
// sub_4EB760 @ 0x004EB760: chunked read + 300-byte copy with hooks.
// ---------------------------------------------------------------------------
pub const R628JC_4EB760_CHUNK: u32 = 248; // 0xF8
pub const R628JC_4EB760_TAIL: u32 = 300; // 0x12C
pub const R628JC_4EB760_SRC: u32 = 0x0082_19E8;
pub const R628JC_4EB760_HANDLE_MODE: u32 = 0x0082_1B20;

/// `read_ok(n)` stands for `fread_(a1+1, n)` returning non-zero.
/// `hook(name, arg)` records 54A790 / 4FB400 / close / 510850 calls.
pub fn r628jc_4eb760_model(
    a4: u32,
    mut read_ok: impl FnMut(u32) -> bool,
    mut hook: impl FnMut(&'static str, u32),
    g821b20: bool,
    src: &[u8; R628JC_4EB760_TAIL as usize],
    dst: &mut [u8],
) -> Result<(), i32> {
    let mut remaining = a4;
    while remaining > 0 {
        let take = remaining.min(R628JC_4EB760_CHUNK);
        hook("fread", take);
        if !read_ok(take) {
            return Err(-1);
        }
        hook("54A790", 0);
        hook("4FB400", take + 1);
        remaining -= take;
    }
    hook(if g821b20 { "510850" } else { "fclose" }, 0);
    let mut remaining = R628JC_4EB760_TAIL;
    let mut off = 0usize;
    while remaining > 0 {
        let take = remaining.min(R628JC_4EB760_CHUNK);
        let n = take as usize;
        dst[1 + off..1 + off + n].copy_from_slice(&src[off..off + n]);
        off += n;
        hook("54A790", 0);
        hook("4FB400", take + 1);
        remaining -= take;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r628jc_obs(label: &str) -> [u32; 7] {
        for o in R628JC_U32_OBS {
            if o.label == label {
                return o.vals;
            }
        }
        panic!("missing observation {label}");
    }

    fn f32_of(bits: u32) -> f32 {
        f32::from_bits(bits)
    }

    #[test]
    fn r628jc_func_table_metadata() {
        assert_eq!(R628JC_FUNCS.len(), 12);
        assert_eq!(R628JC_DUMPS.len(), 7);
        let mut total = 0u32;
        let mut pinned = 0u32;
        for f in &R628JC_FUNCS {
            total += u32::from(f.size);
            pinned += u32::from(f.size) * u32::from(f.same_dumps);
            assert_eq!(f.sha256.len(), 64);
            assert_ne!(f.fnv64, 0);
            assert!(f.test.starts_with("r628jc_"));
            assert!(f.ea >= 0x0040_0000 && f.ea < 0x0060_0000);
        }
        assert_eq!(total, R628JC_TOTAL_BYTES);
        assert_eq!(pinned, R628JC_TOTAL_PINNED);
        // only sub_51E420 has a differing capture body (pause)
        assert_eq!(R628JC_FUNCS[4].name, "sub_51E420");
        assert_eq!(R628JC_FUNCS[4].same_dumps, 6);
        assert!(R628JC_FUNCS
            .iter()
            .enumerate()
            .all(|(i, f)| i == 4 || f.same_dumps == 7));
    }

    #[test]
    fn r628jc_41b2d0_position_wrap() {
        assert_eq!(f64::from_bits(R628JC_41B2D0_EPS_BITS), 0.6);
        assert_eq!(f32_of(R628JC_41B2D0_SPEED_BITS), 1.7);
        assert_eq!(r628jc_obs("41B2D0.7C4CF0"), [0; 7]);
        assert_eq!(r628jc_obs("41B2D0.7C4CE4"), [0; 7]);
        assert_eq!(
            r628jc_obs("41B2D0.65A9D0"),
            [1087, 1087, 1087, 1087, 1087, 0, 1087]
        );
        // early return: mode 10 and 548 < index < 566 returns the speed int
        let r = r628jc_41b2d0_model(10, 557, true, false, 1087, 42, |_, _| -> f32 {
            panic!("weight must not be called on the mode-10 early return")
        });
        assert_eq!(r, 42);
        assert_eq!(
            r628jc_41b2d0_model(10, 548, false, false, 1087, 552, |_, _| 0.0),
            552
        );
        assert_eq!(
            r628jc_41b2d0_model(10, 566, false, false, 1087, 570, |_, _| 0.0),
            570
        );
        // sign = (flag & 2 != 0) xor 7C4CF0; 7C4CF0 is zero in all 7 dumps
        assert_eq!(
            r628jc_41b2d0_model(0, 0, false, false, 1087, 4, |_, _| 0.0),
            4
        );
        assert_eq!(
            r628jc_41b2d0_model(0, 0, true, false, 1087, 1083, |_, _| 0.0),
            1083
        );
        assert_eq!(
            r628jc_41b2d0_model(0, 0, false, true, 1087, 1083, |_, _| 0.0),
            1083
        );
        assert_eq!(
            r628jc_41b2d0_model(0, 0, true, true, 1087, 4, |_, _| 0.0),
            4
        );
        // forward: index 0 -> +4 = 4; weight 0 ends the loop after one step to 5
        let mut calls = 0;
        let r = r628jc_41b2d0_model(0, 0, false, false, 1087, 1, |a, b| {
            calls += 1;
            assert_eq!((a, b), (0, 5));
            let _ = calls;
            0.0
        });
        assert_eq!(r, 5);
        assert_eq!(calls, 1);
        // backward: index 0 + 4*(-1) = -4 -> 1083 (wrap by 1087); speed 1083 exits
        let r = r628jc_41b2d0_model(0, 0, true, false, 1087, 1083, |_, _| -> f32 {
            panic!("diff == 0 ends the loop before any weight call")
        });
        assert_eq!(r, 1083);
        // wrap at the top: index 1086 -> 1090 - 1087 = 3; one step -> 4
        assert_eq!(
            r628jc_41b2d0_model(0, 1086, false, false, 1087, 0, |_, _| 0.0),
            4
        );
        // 0.6f32 promotes to 0.6000000238 > 0.6f64, so it keeps scanning
        let mut calls = 0;
        let r = r628jc_41b2d0_model(0, 0, false, false, 1087, 500, |_, _| {
            calls += 1;
            0.6f32
        });
        assert_eq!((r, calls), (500, 496));
        // the next f32 below 0.6 ends the loop after one step
        let mut calls = 0;
        let r = r628jc_41b2d0_model(0, 0, false, false, 1087, 500, |_, _| {
            calls += 1;
            f32::from_bits(0x3F19_9999)
        });
        assert_eq!((r, calls), (5, 1));
        // 0x3F19999B is > 0.6, so one more step runs before the next weight
        let mut calls = 0;
        let r = r628jc_41b2d0_model(0, 0, false, false, 1087, 500, |_, _| {
            calls += 1;
            if calls == 1 {
                f32::from_bits(0x3F19_999B)
            } else {
                0.0
            }
        });
        assert_eq!((r, calls), (6, 2));
        // 41C9C0 signed modular difference
        assert_eq!(r628jc_41b2d0_diff(4, 500, 1087), -496);
        assert_eq!(r628jc_41b2d0_diff(1085, 0, 1087), -2);
        assert_eq!(r628jc_41b2d0_diff(600, 0, 1087), -487);
    }

    #[test]
    fn r628jc_46f5e0_lcg_state() {
        assert_eq!(R628JC_46F5E0_SEED_INIT, 0xF874_AF01);
        assert_eq!(R628JC_46F5E0_ROUNDS, 8);
        let st = r628jc_obs("46F5E0.5B2C44");
        let mult = r628jc_obs("46F5E0.5B2C48");
        let full = r628jc_obs("46F5E0.689DBC");
        // dialog holds the initial seed, so the state is still 0 and m is 1
        assert_eq!((st[5], mult[5], full[5]), (0xF874_AF01, 1, 0));
        // The state matches the 8-round LCG for one of the two a1 values that
        // satisfy a1|1 == dumped multiplier.
        for i in [0usize, 1, 2, 3, 4, 6] {
            let mut hit = false;
            for a in [mult[i], mult[i].wrapping_sub(1)] {
                let r = r628jc_46f5e0_model(a);
                assert_eq!(r.full & 0xFFFF, r.state16);
                assert_eq!(r.ret, ((r.full >> 8) & 0xFFFF) as u16);
                if r.state16 == st[i] {
                    hit = true;
                }
            }
            assert!(hit, "no a1 reproduces dumped state at column {i}");
            assert_eq!(full[i] & 0xFFFF, st[i]);
        }
        // all-zero a1 gives m=1, x=1 and stays 1 through all 8 rounds
        let r = r628jc_46f5e0_model(0);
        assert_eq!((r.full, r.state16, r.ret), (1, 1, 0));
        // a1 = 2 -> m = 3, x = 7; check the full recurrence explicitly
        let mut x = 7u32;
        for _ in 0..8 {
            x = (x.wrapping_mul(3)) & 0xFFFF;
        }
        let r = r628jc_46f5e0_model(2);
        assert_eq!(r.state16, x);
    }

    #[test]
    fn r628jc_4ff580_reset_fields() {
        assert_eq!(R628JC_4FF580_DWORD_WRITES.len(), 17);
        assert_eq!(R628JC_4FF580_BYTE_WRITES.len(), 3);
        for label in [
            "4FF580.7C4D84",
            "4FF580.7C4DF4",
            "4FF580.7C4E64",
            "4FF580.7C4ED4",
        ] {
            assert_eq!(r628jc_obs(label), [1; 7]);
        }
        let mut buf = [0xCCu8; 0x520];
        let read = r628jc_4ff580_model(&mut buf, 2);
        assert_eq!(read, 0x007C_4D84 + 0x70 * 2);
        assert_eq!(buf[0x44E], 2);
        assert_eq!(buf[0x453], 2);
        assert_eq!(buf[0x44F], 0);
        for &off in R628JC_4FF580_DWORD_WRITES {
            assert_eq!(
                &buf[off as usize..off as usize + 4],
                &[0u8, 0, 0, 0],
                "{off:#x}"
            );
        }
        // untouched gaps keep the sentinel
        for off in [0x44Cusize, 0x44D, 0x450, 0x452, 0x454, 0x2C8, 0x518] {
            assert_eq!(buf[off], 0xCC, "{off:#x}");
        }
        // 3 byte writes + 17 dword writes = 71 changed bytes
        assert_eq!(3 + 17 * 4, 71);
        assert_eq!(buf.iter().filter(|&&b| b != 0xCC).count(), 71);
    }

    #[test]
    fn r628jc_466e90_xs_table() {
        assert_eq!(R628JC_466E90_FMT, b"xs%02d\0");
        assert_eq!(R628JC_466E90_SINGLE, b"xsbk\0");
        assert_eq!(R628JC_466E90_TAIL - R628JC_466E90_BASE, 448);
        assert_eq!(448, R628JC_466E90_STRIDE * R628JC_466E90_ENTRIES as u32);
        assert_eq!(
            r628jc_obs("466E90.683448"),
            [0; 7],
            "all 16 records are still zero in the 7 captures"
        );
        assert_eq!(r628jc_obs("466E90.683608"), [0; 7]);
        for i in 0..R628JC_466E90_ENTRIES {
            let s = format!("xs{i:02}");
            assert_eq!(s.len(), 4);
        }
        assert_eq!(format!("xs{:02}", 0), "xs00");
        assert_eq!(format!("xs{:02}", 15), "xs15");
        assert_eq!(&R628JC_466E90_FMT[..5], b"xs%02");
        let r = r628jc_466e90_decode(0xFFFF, [0x1234_5678, 0x9ABC_DEF0, 0, 0xABCD_1234]);
        assert_eq!(r.word0, 0xFFFF);
        assert_eq!(r.d4, 0x234);
        assert_eq!(r.d8, 0xBCD);
        assert_eq!(r.d14, -8464);
        assert_eq!(r.d18, -25924);
        let r = r628jc_466e90_decode(0, [0x0001_0000, 0x7FFF_FFFF, 0, 0]);
        assert_eq!((r.d14, r.d18), (-1, 0x7FFF));
        // low word is sign-extended to +0x14, high word to +0x18
        let r = r628jc_466e90_decode(0, [0x8000_0000, 0x8000_0000, 0, 0]);
        assert_eq!((r.d14, r.d18), (0, -0x8000));
    }

    #[test]
    fn r628jc_51e420_view_rect() {
        assert_eq!(
            r628jc_obs("51E420.853A98"),
            [3840, 3840, 3840, 3840, 3840, 640, 3840]
        );
        assert_eq!(
            r628jc_obs("51E420.853A9C"),
            [2160, 2160, 2160, 2160, 2160, 480, 2160]
        );
        assert_eq!(r628jc_obs("51E420.853A90"), [0; 7]);
        assert_eq!(r628jc_obs("51E420.853A94"), [0; 7]);
        // 3840 / 640 = 6: left, top, right, bottom rectangle
        assert_eq!(
            r628jc_51e420_model(3840, 10, 20, 30, 50),
            [60, 120, 120, 360, 360, 300, 60, 300]
        );
        // dialog capture: v20 = 640 -> scale 1
        assert_eq!(
            r628jc_51e420_model(640, 10, 20, 30, 50),
            [10, 20, 20, 60, 60, 50, 10, 50]
        );
        // coordinates are truncated toward zero (idiv), not floored
        let r = r628jc_51e420_model(1, -1, 0, 0, 0);
        assert_eq!((r[0], r[3], r[6]), (0, 0, 0));
        let r = r628jc_51e420_model(3840, -11, -12, -13, -14);
        assert_eq!(r, [-66, -72, -72, -150, -150, -150, -66, -150]);
    }

    #[test]
    fn r628jc_438f10_nearest_record() {
        assert_eq!(
            r628jc_obs("438F10.64F1A4"),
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
            r628jc_obs("438F10.65A9D0"),
            [1087, 1087, 1087, 1087, 1087, 0, 1087]
        );
        assert_eq!(R628JC_438F10_STRIDE, 84);
        assert_eq!(R628JC_438F10_FIRST, 4);
        let px = f32_of(R628JC_438F10_REC0_HEAD[0]);
        let pz = f32_of(R628JC_438F10_REC0_HEAD[2]);
        assert_eq!((px.to_bits(), pz.to_bits()), (0xBF66_E200, 0x3FF3_C880));
        let x1086 = f32_of(R628JC_438F10_REC1086_HEAD[0]);
        let z1086 = f32_of(R628JC_438F10_REC1086_HEAD[2]);
        assert_eq!(
            r628jc_438f10_dist(px, pz, x1086, z1086).to_bits(),
            R628JC_438F10_REC0_DIST_BITS
        );
        assert!((r628jc_438f10_dist(px, pz, x1086, z1086) - 21.288774).abs() < 1e-5);
        let w =
            f32_of(R628JC_438F10_REC0_HEAD[6]).powi(2) + f32_of(R628JC_438F10_REC0_HEAD[8]).powi(2);
        assert_eq!(w.to_bits(), R628JC_438F10_REC0_WEIGHT_BITS);
        // synthetic table: index 0 is the baseline, loop starts at 4 and is strict
        let recs = [
            (0.0f32, 0.0f32),
            (9.0, 0.0),
            (99.0, 99.0),
            (99.0, 99.0),
            (10.0, 0.0),
            (99.0, 99.0),
            (99.0, 99.0),
            (99.0, 99.0),
            (0.0, 10.0),
            (99.0, 99.0),
            (99.0, 99.0),
        ];
        let find = |px: f32, pz: f32| r628jc_438f10_model(px, pz, 11, |i| recs[i]);
        assert_eq!(find(0.0, 0.0), 0);
        assert_eq!(find(9.0, 0.0), 4);
        assert_eq!(find(0.0, 9.0), 8);
        // index 1 at (9,0) would win at (9,0), but 0..3 are never scanned
        assert_eq!(find(9.0, 0.0), 4);
        // count == 4 means the loop body never runs
        assert_eq!(r628jc_438f10_model(99.0, 99.0, 4, |i| (i as f32, 0.0)), 0);
        // equal distance: the earlier index is kept (strict `<`)
        let tie = [
            (100.0f32, 100.0f32),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (1.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (-1.0, 0.0),
        ];
        assert_eq!(r628jc_438f10_model(0.0, 0.0, 9, |i| tie[i]), 4);
    }

    #[test]
    fn r628jc_461dc0_gate_and_update() {
        assert!((f32_of(R628JC_461DC0_STEP_BITS) + 0.3065625).abs() < 1e-7);
        assert_eq!(f32_of(R628JC_461DC0_DC_MIN_BITS), 0.6);
        assert_eq!(
            r628jc_obs("461DC0.853B5C"),
            [0x22F, 0x1D2, 0x1D4, 0x29D, 0x2A2, 0, 0x1D6]
        );
        assert_eq!(
            r628jc_obs("461DC0.853B64"),
            [0x200, 0x200, 0x200, 0x200, 0x200, 0, 0x200]
        );
        // gate fails (466 < 512 in gstatecheck): no writes, no calls
        let mut st = R628Jc461State {
            byte4: 1,
            val18: 7.0,
            f14: 3.0,
            f1c: 4.0,
            ..Default::default()
        };
        let mut calls = Vec::new();
        assert!(!r628jc_461dc0_model(&mut st, 0x1D2, 0x200, 1.0, 2.0, |c| {
            calls.push(c)
        }));
        assert!(calls.is_empty());
        assert_eq!((st.d8, st.dc, st.dist2, st.val18), (0.0, 0.0, 0.0, 7.0));
        // gate passes but byte4 == 0
        st.byte4 = 0;
        assert!(!r628jc_461dc0_model(&mut st, 0x22F, 0x200, 1.0, 2.0, |c| {
            calls.push(c)
        }));
        assert!(calls.is_empty());
        // gate passes: d8/dc stored, dist2 = sqrt(3^2+4^2) = 5, val18 grows by
        // the dumped negative step, 4F5F20 called; then 4F63D0 follow-up
        st.byte4 = 1;
        st.f138 = 1;
        st.f144 = 0;
        let mut calls = Vec::new();
        assert!(r628jc_461dc0_model(&mut st, 0x22F, 0x200, 1.25, 0.6, |c| {
            calls.push(c)
        }));
        assert_eq!(calls, vec!["4E9A50", "4F3FC0", "4F5F20", "4F63D0"]);
        assert_eq!((st.d8, st.dc, st.dist2), (1.25, 0.6, 5.0));
        assert_eq!(st.val18, 7.0 + f32_of(R628JC_461DC0_STEP_BITS));
        // [a1+0x138] != 0 but [a1+0x144] != 0 suppresses 4F63D0
        st.val18 = 0.0;
        st.f144 = 1;
        let mut calls = Vec::new();
        r628jc_461dc0_model(&mut st, 0x22F, 0x200, 0.0, 0.6, |c| calls.push(c));
        assert_eq!(calls, vec!["4E9A50", "4F3FC0", "4F5F20"]);
        // dc below 0.6: [a1+0x330]!=0 clamps only below zero
        st.f144 = 0;
        st.f138 = 0;
        st.f330 = 1;
        st.val18 = -2.0;
        let mut calls = Vec::new();
        r628jc_461dc0_model(&mut st, 0x22F, 0x200, 0.0, 0.59, |c| calls.push(c));
        assert_eq!(calls, vec!["4E9A50", "4F3FC0"]);
        assert_eq!(st.val18, 0.0);
        st.val18 = 3.0;
        r628jc_461dc0_model(&mut st, 0x22F, 0x200, 0.0, 0.59, |_| {});
        assert_eq!(st.val18, 3.0);
        // [a1+0x330] == 0 clears +0x18 regardless of its old value
        st.f330 = 0;
        st.val18 = 3.0;
        r628jc_461dc0_model(&mut st, 0x22F, 0x200, 0.0, 0.59, |_| {});
        assert_eq!(st.val18, 0.0);
        // the 0.6 test is a signed integer compare of the float bits
        st.f330 = 1;
        st.val18 = 1.0;
        let mut calls = Vec::new();
        r628jc_461dc0_model(&mut st, 0x22F, 0x200, 0.0, -1.0, |c| calls.push(c));
        assert_eq!(calls, vec!["4E9A50", "4F3FC0"]);
        assert_eq!(st.val18, 1.0);
    }

    #[test]
    fn r628jc_563c28_init_fields() {
        assert_eq!(R628JC_563C28_ZERO_DWORDS, 38);
        assert_eq!(R628JC_563C28_FIELDS.len(), 31);
        assert_eq!(r628jc_obs("563C28.5C61FC"), [0x7FFF_FFFF; 7]);
        assert_eq!(r628jc_obs("563C28.5C6200"), [0x7F; 7]);
        let mut a1 = [0xAAAA_AAAAu32; 38];
        let mut a2 = [0x5555_5555u32; 38];
        r628jc_563c28_model(&mut a1, &mut a2);
        assert!(a2.iter().all(|&w| w == 0));
        for idx in 0..38usize {
            let off = (idx * 4) as u32;
            match R628JC_563C28_FIELDS.iter().find(|&&(o, _)| o == off) {
                Some(&(_, v)) => assert_eq!(a1[idx], v, "field {off:#x}"),
                None => assert_eq!(a1[idx], 0xAAAA_AAAA, "unset field {off:#x}"),
            }
        }
        assert_eq!(a1[25], 0x005C_61FC);
        assert_eq!((a1[2], a1[4], a1[7], a1[12], a1[37]), (127, 127, 60, 64, 1));
        assert_eq!(
            (a1[5], a1[8], a1[20], a1[22], a1[24], a1[26], a1[27], a1[36]),
            (
                0xFFFF_FFFF,
                0xFFFF_FFFF,
                0xAAAA_AAAA,
                0xAAAA_AAAA,
                0xAAAA_AAAA,
                0xAAAA_AAAA,
                0xAAAA_AAAA,
                0xAAAA_AAAA
            )
        );
    }

    #[test]
    fn r628jc_421440_cd_init() {
        assert_eq!(R628JC_421440_MCI_STR, b"set cdaudio door open\0");
        assert_eq!(R628JC_421440_MCI_STR_VA, 0x0059_225C);
        assert_eq!(R628JC_421440_ALLOC_INIT, 0xAB);
        assert_eq!(R628JC_421440_ALLOC_CD, [0xDE, 0xDF, 0x32E, 0x2FD]);
        assert_eq!(R628JC_421440_TRACK_LOOPS, 15);
        assert_eq!(R628JC_421440_WAIT, 0x3E8);
        for label in [
            "421440.5CEA5C",
            "421440.5CEA60",
            "421440.5CEB98",
            "421440.5CEB9C",
            "421440.5CEBA0",
            "421440.5CEBA4",
        ] {
            assert_eq!(r628jc_obs(label), [0; 7], "{label}");
        }
        assert_eq!(r628jc_obs("421440.729284"), [1, 1, 1, 1, 1, 0, 1]);
        let mut st = R628Jc421State::default();
        let mut next = 0x100u32;
        let mut alloc_ids = Vec::new();
        let trace = r628jc_421440_model(
            &mut st,
            1,
            5,
            |_| {
                let v = next;
                next += 1;
                alloc_ids.push(v);
                v
            },
            |_| {},
        );
        assert_eq!(trace.init_calls, 1);
        assert_eq!(trace.track_calls, 15);
        assert_eq!(trace.bgm_calls, 0);
        assert_eq!(trace.mci_ret, 5);
        assert_eq!(trace.allocs, vec![0xAB, 0xDE, 0xDF, 0x32E, 0x2FD]);
        assert_eq!(alloc_ids, vec![0x100, 0x101, 0x102, 0x103, 0x104]);
        assert_eq!(st.g5cea60, 1);
        assert_eq!(st.g5ceb98, 0x0000_0102_0000_0101);
        assert_eq!(st.g5ceb9c, 0x102);
        assert_eq!(st.g5ceba0, 0x103);
        assert_eq!(st.g5ceba4, 0x104);
        assert_eq!(trace.register_tail, 0x0042_1130);
        // mode 729284 == 0 (dialog capture): 15 x 492760 instead
        let mut st = R628Jc421State::default();
        let mut next = 0x200u32;
        let trace = r628jc_421440_model(
            &mut st,
            0,
            0,
            |_| {
                let v = next;
                next += 1;
                v
            },
            |_| {},
        );
        assert_eq!((trace.track_calls, trace.bgm_calls), (0, 15));
        assert_eq!(st.g5cea60, 1);
        // already-initialised 5CEA5C skips 4216E0
        let mut st = R628Jc421State {
            g5cea5c: 1,
            ..Default::default()
        };
        let mut next = 0x300u32;
        let trace = r628jc_421440_model(
            &mut st,
            1,
            0,
            |_| {
                let v = next;
                next += 1;
                v
            },
            |_| {},
        );
        assert_eq!(trace.init_calls, 0);
    }

    #[test]
    fn r628jc_45fd10_stripe_rows() {
        assert_eq!(R628JC_45FD10_COLOR_FRAME, 0xFF00_4BBE);
        assert_eq!(R628JC_45FD10_COLOR_FILL, 0xFF00_0006);
        assert_eq!(R628JC_45FD10_COLOR_STRIPE_A, 0xFF02_132A);
        assert_eq!(R628JC_45FD10_COLOR_STRIPE_B, 0xFF00_0F26);
        assert_eq!(r628jc_obs("45FD10.8287C0"), [8; 7]);
        let mut calls = Vec::new();
        let n = r628jc_45fd10_model(10, 20, 100, 14, 0x8, |c| calls.push(c));
        assert_eq!(n, 7);
        assert_eq!(
            calls[0],
            R628Jc45Call {
                kind: 0,
                x: 10,
                y: 21,
                x2: 110,
                y2: 33,
                color: 0xFF00_4BBE
            }
        );
        assert_eq!(
            calls[1],
            R628Jc45Call {
                kind: 0,
                x: 11,
                y: 22,
                x2: 109,
                y2: 32,
                color: 0xFF00_0006
            }
        );
        assert_eq!(
            calls[2],
            R628Jc45Call {
                kind: 0,
                x: 12,
                y: 23,
                x2: 108,
                y2: 31,
                color: 0xFF00_0006
            }
        );
        for (j, c) in calls[3..].iter().enumerate() {
            assert_eq!(c.kind, 1);
            assert_eq!((c.x, c.y), (14, 25 + j as i32));
            assert_eq!((c.x2, c.y2), (106, c.y));
            assert_eq!(c.y, 25 + j as i32);
            let want = if (j + 1) % 4 >= 2 {
                R628JC_45FD10_COLOR_STRIPE_B
            } else {
                R628JC_45FD10_COLOR_STRIPE_A
            };
            assert_eq!(c.color, want, "row {j}");
        }
        assert_eq!(
            calls[3..].iter().map(|c| c.color).collect::<Vec<_>>(),
            vec![
                R628JC_45FD10_COLOR_STRIPE_A,
                R628JC_45FD10_COLOR_STRIPE_B,
                R628JC_45FD10_COLOR_STRIPE_B,
                R628JC_45FD10_COLOR_STRIPE_A
            ]
        );
        // flag bit 0 set skips the row loop entirely
        let mut calls = Vec::new();
        let n = r628jc_45fd10_model(10, 20, 100, 14, 0x9, |c| calls.push(c));
        assert_eq!((n, calls.len()), (3, 3));
        assert!(calls.iter().all(|c| c.kind == 0));
        // h after preprocessing <= 0: no rows
        let mut calls = Vec::new();
        let n = r628jc_45fd10_model(10, 20, 100, 6, 0, |c| calls.push(c));
        assert_eq!((n, calls.len()), (3, 3));
    }

    #[test]
    fn r628jc_414c70_branch_flow() {
        assert_eq!(R628JC_414C70_LIMIT, 14);
        assert_eq!(R628JC_414C70_OFFSET, 3);
        assert_eq!(R628JC_414C70_BRANCH_41, 41);
        assert_eq!(R628JC_414C70_BRANCH_122, 122);
        assert_eq!((R628JC_414C70_VAR_120, R628JC_414C70_VAR_121), (120, 121));
        assert_eq!(R628JC_414C70_THRESHOLD, 50);
        assert_eq!(
            r628jc_obs("414C70.87EE74"),
            [0; 7],
            "active in all captures"
        );
        // 87EE74 + 3 >= 14: immediate return, no calls
        let t = r628jc_414c70_model(11, false, false, || 0, |_| 0, 0, |_, _| panic!());
        assert!(t.is_none());
        assert!(r628jc_414c70_model(10, false, false, || 0, |_| 0, 0, |_, _| {}).is_some());
        // probe 413E80 true -> first 413DA0(a1, 0)
        let mut calls = Vec::new();
        let t = r628jc_414c70_model(
            0,
            true,
            false,
            || 50,
            |_| 50,
            0x77,
            |n, a| {
                calls.push((n, a));
            },
        )
        .unwrap();
        assert_eq!(calls[0], ("413DA0", 0));
        assert_eq!(t.calls, calls);
        assert_eq!((t.branch, t.var_code, t.v8), (122, 121, 0x77));
        assert_eq!(t.rand1_calls, 1);
        assert_eq!(t.rand2_calls, 1);
        // remainder 50 is not > 50 -> 122 branch; rand2 == 50 -> 121
        assert_eq!(
            t.calls,
            vec![
                ("413DA0", 0),
                ("413550", 122),
                ("413A80", 121),
                ("413330", 1),
                ("413DA0", 10),
                ("413330", 0)
            ]
        );
        // rand2 remainder 51 -> var code 120
        let t = r628jc_414c70_model(0, false, false, || 50, |_| 51, 0x77, |_, _| {}).unwrap();
        assert_eq!((t.branch, t.var_code), (122, 120));
        // rand1 remainder 51 -> 41 branch, no second random and no 413A80
        let mut calls = Vec::new();
        let t = r628jc_414c70_model(
            0,
            false,
            false,
            || 51,
            |_| panic!("no rand2 on 41"),
            0,
            |n, a| {
                calls.push((n, a));
            },
        )
        .unwrap();
        assert_eq!(t.branch, 41);
        assert_eq!((t.rand1_calls, t.rand2_calls), (1, 0));
        assert_eq!(
            calls,
            vec![("413550", 41), ("413330", 1), ("413DA0", 10), ("413330", 0)]
        );
        // probe 4132E0 true short-circuits rand1 entirely
        let t = r628jc_414c70_model(
            0,
            false,
            true,
            || panic!("no rand1"),
            |_| panic!(),
            0,
            |_, _| {},
        )
        .unwrap();
        assert_eq!(t.branch, 41);
        assert_eq!((t.rand1_calls, t.rand2_calls), (0, 0));
        assert_eq!(t.var_code, 0);
    }

    #[test]
    fn r628jc_4eb760_chunked_copy() {
        assert_eq!(R628JC_4EB760_CHUNK, 248);
        assert_eq!(R628JC_4EB760_TAIL, 300);
        assert_eq!(R628JC_4EB760_SRC, 0x0082_19E8);
        assert_eq!(R628JC_4EB760_HANDLE_MODE, 0x0082_1B20);
        assert_eq!(r628jc_obs("4EB760.821B20"), [0; 7]);
        assert_eq!(r628jc_obs("4EB760.8219E8"), [0; 7]);
        let mut src = [0u8; 300];
        for (i, b) in src.iter_mut().enumerate() {
            *b = (i as u8).wrapping_mul(3).wrapping_add(1);
        }
        let mut dst = [0xEEu8; 305];
        let mut hooks = Vec::new();
        let r = r628jc_4eb760_model(
            0,
            |_| panic!("no fread for a4=0"),
            |n, a| hooks.push((n, a)),
            false,
            &src,
            &mut dst,
        );
        assert_eq!(r, Ok(()));
        assert_eq!(hooks[0], ("fclose", 0));
        let tail_hooks: Vec<_> = hooks[1..].to_vec();
        assert_eq!(tail_hooks[0], ("54A790", 0));
        assert_eq!(tail_hooks[1], ("4FB400", 249));
        assert_eq!(tail_hooks[2], ("54A790", 0));
        assert_eq!(tail_hooks[3], ("4FB400", 53));
        assert_eq!(tail_hooks.len(), 4);
        assert_eq!(&dst[1..301], &src[..]);
        assert_eq!(dst[0], 0xEE);
        assert_eq!(dst[301], 0xEE);
        // 300 bytes read: 248 + 52
        let mut dst = [0u8; 301];
        let mut reads = Vec::new();
        let mut hooks = Vec::new();
        let r = r628jc_4eb760_model(
            300,
            |n| {
                reads.push(n);
                true
            },
            |n, a| hooks.push((n, a)),
            false,
            &src,
            &mut dst,
        );
        assert_eq!(r, Ok(()));
        assert_eq!(reads, vec![248, 52]);
        assert_eq!(&dst[1..301], &src[..]);
        // 600 bytes: 248 + 248 + 104
        let mut reads = Vec::new();
        let r = r628jc_4eb760_model(
            600,
            |n| {
                reads.push(n);
                true
            },
            |_, _| {},
            false,
            &src,
            &mut dst,
        );
        assert_eq!(r, Ok(()));
        assert_eq!(reads, vec![248, 248, 104]);
        // fread return 0 on the second call -> -1 immediately, no close/copy
        let mut dst = [0xEEu8; 305];
        let mut n = 0;
        let mut hooks = Vec::new();
        let r = r628jc_4eb760_model(
            300,
            |_| {
                n += 1;
                n != 2
            },
            |name, a| hooks.push((name, a)),
            false,
            &src,
            &mut dst,
        );
        assert_eq!(r, Err(-1));
        assert!(hooks.iter().all(|&(name, _)| name != "fclose"));
        assert_eq!(dst[1], 0xEE);
        assert_eq!(hooks.last(), Some(&("fread", 52)));
        // 821B20 != 0 selects 510850 instead of fclose
        let mut hooks = Vec::new();
        r628jc_4eb760_model(0, |_| true, |n, a| hooks.push((n, a)), true, &src, &mut dst).unwrap();
        assert_eq!(hooks[0], ("510850", 0));
    }
}
