//! Round 630 Batch JT -- T2 dump-numeric alignment of 12 functions (393..401 B, callers=2).
//!
//! Code bytes and globals were read through `tools/research/dump_align_kit.py`
//! (`kit.load()`, `kit.code_pin(ea, size)`, ranges-mapped scalar reads).  All
//! twelve pins are byte-identical in 7/7 dumps, 4761 B total.
//!
//! Live-code note: `sub_51A390` differs from the on-disk exe at two 6-byte branch
//! sites (`0x51A4AF` and `0x51A4DA`).  The seven dumps NOP the 3:4 ratio and
//! capacity filters there, so the model keeps a `live_patch` switch for both.

#![allow(dead_code)]

pub const R630JT_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R630JtFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R630JT_FUNCS: [R630JtFn; 12] = [
    R630JtFn {
        name: "sub_56F147",
        ea: 0x0056_F147,
        size: 393,
        sha256: "8e87b7dd8f3a67f7c6bca48b79b678e817dc034d0aadd765811578de60505f29",
        fnv64: 0xF843_9EE2_E23D_39DB,
        semantic: "8x8 two-phase IDCT wrapper: 5C7160=4*a2; 8 rows 56EEE0(5C72AC+0x20*r -> 5C718C+4*r); then 8 rows 56F03D(5C718C+0x24*r -> a1+4*a2*r); 5C7164 ends at a1+7*4*a2",
        test: "r630jt_56f147_two_phase_layout",
    },
    R630JtFn {
        name: "sub_430CD0",
        ea: 0x0043_0CD0,
        size: 394,
        sha256: "34e2190cd2187f3bafd195ef5d929e9583a0e7335c2adb8f1abe1506244af017",
        fnv64: 0x2100_C022_F568_883A,
        semantic: "4 slots (stride 132 dwords) x 3 entries (stride 39 dwords at +0x2C): active slot; ready when 853B5C+60<=entry.tick; measure<60 (or 7C4BEC==1 and second measure<60) latches marked for rest of scan; emits 5277D0(1.0,&v6,&v8,&flt_5C3A30) at 5AEE94(entry+0x2C) and 5AEE04(entry+0x2C, entry+0x14); v6=[r5471E0,0,r5471C0], v8=[r5471C0,0,r5471E0]; returns 3",
        test: "r630jt_430cd0_slot_trigger",
    },
    R630JtFn {
        name: "sub_531F80",
        ea: 0x0053_1F80,
        size: 394,
        sha256: "e1fb2a681f64217abdff4e9bd66f7815ffc51cf907b42e98558d41aeef6d9b11",
        fnv64: 0xE7F9_560C_AE70_36B2,
        semantic: "resample dst_h x dst_w from src_w x src_h (int truncation via _CHP+fistp); sentinel 83E0/83C0 -> 0+flag; else (w&7C00)>>10 <<11 | (w&3E0)>>4 <<5 | (w&1F)",
        test: "r630jt_531f80_shifted_1555",
    },
    R630JtFn {
        name: "sub_4829E0",
        ea: 0x0048_29E0,
        size: 395,
        sha256: "c7394ce2616ecccdd2c278a830ad84938ed7e1f0dd278d2cea4b8d224ed0b6e5",
        fnv64: 0x9FD2_4EAC_0F8E_1807,
        semantic: "list pass 0..726E50 skipping null slots; alt 729284!=0: 5B761C match -> -1 else -13305387, 537910(0x8000 if label nonempty else 0x800000); normal: 480B70/480B90 colors, 536110 with 5B7608/5B760C and x=hi+{0,3}, y=lo+{0,-1,+2}; 49F990 at (hi+10,lo,color); returns loop count",
        test: "r630jt_4829e0_item_colors",
    },
    R630JtFn {
        name: "sub_4D47F0",
        ea: 0x004D_47F0,
        size: 396,
        sha256: "678a376ee45933ee128cf7f77169faabd2c9e2ef28b779a8dbd1ecfb8901c0a9",
        fnv64: 0x3508_3DBB_6ACA_82A2,
        semantic: "a1-row gradient: step=(a5-a4)/(a1+2), first y=a5-52FA80(); colors selected a2==-1/-i / normal 0xFF808080 / a3-1 special 0x9FFA0000 (853B5C&0x10) or 0x9FFAFA00; a1+2 draws via 530080(38B/38A)+52F670; final color a2==0 ? selected : normal",
        test: "r630jt_4d47f0_gradient_plan",
    },
    R630JtFn {
        name: "sub_4B7810",
        ea: 0x004B_7810,
        size: 397,
        sha256: "cbb996cb051ead9a77f66a83b6f6dac4b569ffca3025f97b2c0e21a1b4ca3cb8",
        fnv64: 0x97FF_20A6_086C_242C,
        semantic: "a1[0x188]!=0: bswap block dwords 0,3,2 (not 1); 510890(&v6,a1+0x100,&v5); v5==0 or v6==0 -> 0; 545990(0x5989C1,v6,0x10) -> a1[0x18C], a1[0x184]=v6; 554150(a1); 5542E0(v5,a1+0x18C,v6) -> a1[0x168]; 1 iff handle nonnull",
        test: "r630jt_4b7810_bswap_flow",
    },
    R630JtFn {
        name: "sub_4EB5D0",
        ea: 0x004E_B5D0,
        size: 397,
        sha256: "2f52ffa90cf4b094783d16ab0031a867c45b2301f4866057a8f906fbb5d001d3",
        fnv64: 0x9AB5_540D_2632_EBF3,
        semantic: "path from 472690/4A0540 + \"carp.txt\"; copy; strrchr+1 overwritten with \"car.VIV\"; 510890 on the basename; +8=v24[0], +4=*(entry+0x378), +2=472FD0, +3=473030; strcpy(472590) to 0x8219E8; 4FB400; return v24[1]",
        test: "r630jt_4eb5d0_paths",
    },
    R630JtFn {
        name: "sub_41D3C0",
        ea: 0x0041_D3C0,
        size: 398,
        sha256: "755eb80ed919d50487a457a9f22e499abdf14727c0dd635c59b5078de52041aa",
        fnv64: 0xF5D6_61B0_6F7E_75D8,
        semantic: "5CCF48=41D170(); 5CCF50[0]=0, [i]=1/(i*0.591FC0) for i=1..79; 5CCF38=max over 41C500(j,0/1) (strict >); 5ACEB4=41C620(); 41BD90(); mode3 -> 41C850(); 5CCF34=7C4CE4 in {7,8,9}; 5ACEB0=41C5D0(); if 7C4BF4==3 && 7C4BEC==0 && 7C4CA0==1: 689DBC=5B2C44*5B2C48, 5B2C44=low16, 5CCF4C=((count-200)*((prod&0xFFFF00)>>8)>>16)+50 until 41DDA0()==0",
        test: "r630jt_41d3c0_harmonics_max",
    },
    R630JtFn {
        name: "sub_4DB280",
        ea: 0x004D_B280,
        size: 398,
        sha256: "2c7952d5a1b68bc487ee856bcf0dfaed0ac52f807b2a52d25f2152975c875ca6",
        fnv64: 0xA66A_6741_447B_BD4C,
        semantic: "entry=5BC674+48*a5 (12 f32): sx=a2-a1, sy=a4-a3, x0=E0*sx+a1, y0=E1*sy+a3, x1=E2*sx+x0, y1=E3*sy+y0; three 8-float vertices (x1,y0,E6,E7),(x1,y1,E8,E9),(x0,y1,E10,E11); fp bits 0x37800080/0x3F7FFF00; color bits a6?0xFFDCDB58:0xFF797C93 then a7?0xFF666666; call dword[0x9E7FEC]",
        test: "r630jt_4db280_affine_quad",
    },
    R630JtFn {
        name: "sub_531AC0",
        ea: 0x0053_1AC0,
        size: 399,
        sha256: "835239a7f8bf30e46847502d5e5b0a7851235c653083662e8a0a839a7a607fd1",
        fnv64: 0x1FFF_7AC2_7BF4_0F41,
        semantic: "same resampler; sentinel 7C0/7E0 -> 0+flag; else r5=(w&F800)>>11, g5=(w&7C0)>>6, b5=w&1F; out=0x8000|r5<<10|g5<<5|b5 (blue retained by disasm OR [ebp-4]; decompiler dropped it)",
        test: "r630jt_531ac0_argb1555",
    },
    R630JtFn {
        name: "sub_531C50",
        ea: 0x0053_1C50,
        size: 399,
        sha256: "ae3ecdcb73e142cf23b82e6cde639ddfcb34ee610392e83c0afbcaa56d4c04f0",
        fnv64: 0x11AF_9CFD_033A_27F3,
        semantic: "same resampler; sentinel 7C0/7E0 -> 0+flag; else r4=(w&7800)>>11, g4=(w&3C0)>>6, b4=w&F; out=0xF000|r4<<8|g4<<4|b4 (blue retained by disasm OR [ebp-4]; decompiler dropped it)",
        test: "r630jt_531c50_argb4444",
    },
    R630JtFn {
        name: "sub_51A390",
        ea: 0x0051_A390,
        size: 401,
        sha256: "ff6831e011b61f8f2a0488b55e7d610909f5ad594b88f6d769749d3f0fcb483a",
        fnv64: 0x2B13_341A_70D1_81C3,
        semantic: "guard=8287C0&1; t=9E801C(a1): count=t[0x3C], records=t[0x40]+40*i; filters field20>=7C3D54+2, 3w==4h, code 15/16 or 32&guard==0, flags bit0=1 bit1=0, 2wh<=5BEFA4/(7C3D54+2); callback(i,w,h,code,field24>=7C3D54+2); returns count+1; live dumps NOP both 6-byte branches at 51A4AF/51A4DA so ratio and capacity filters are skipped",
        test: "r630jt_51a390_scan_patch",
    },
];

pub const R630JT_TOTAL_BYTES: u32 = 4761;
pub const R630JT_PIN_DUMPS_AGREE: u8 = 7;

// ---------------------------------------------------------------------------
// Dump observations (kit.load() / ranges-mapped reads only; order = R630JT_DUMPS)
// ---------------------------------------------------------------------------

#[rustfmt::skip]
pub const R630JT_U32_OBS: &[(&str, u32, [u32; 7])] = &[
    ("5C7160", 0x005C_7160, [64, 64, 64, 64, 64, 64, 32]),
    ("5C7164", 0x005C_7164, [10_404_552, 10_404_552, 10_404_552, 10_404_520, 10_404_520, 10_404_552, 10_399_176]),
    ("853B5C", 0x0085_3B5C, [559, 466, 468, 669, 674, 0, 470]),
    ("5CBD4C.s0", 0x005C_BD4C, [0; 7]),
    ("5CBD4C.s1", 0x005C_BD4C + 528, [0; 7]),
    ("5CBD4C.s2", 0x005C_BD4C + 1056, [0; 7]),
    ("5CBD4C.s3", 0x005C_BD4C + 1584, [0; 7]),
    ("7C4BEC", 0x007C_4BEC, [0; 7]),
    ("5C3A30", 0x005C_3A30, [0; 7]),
    ("5AEE94", 0x005A_EE94, [0xFFFF_FFFF; 7]),
    ("5AEE04", 0x005A_EE04, [0xFFFF_FFFE; 7]),
    ("7CB074", 0x007C_B074, [1_076_677_837, 1_076_677_837, 1_076_677_837, 1_076_677_837, 1_076_677_837, 0, 1_076_677_837]),
    ("591FC0", 0x0059_1FC0, [0x3E80_0000; 7]),
    ("41D3C0.65A9D0", 0x0065_A9D0, [1087, 1087, 1087, 1087, 1087, 0, 1087]),
    ("41D3C0.5CCF38", 0x005C_CF38, [0x42A8_0000, 0x42A8_0000, 0x42A8_0000, 0x42A8_0000, 0x42A8_0000, 0, 0x42A8_0000]),
    ("41D3C0.5CCF48", 0x005C_CF48, [0x3F61_47AE, 0x3F61_47AE, 0x3F61_47AE, 0x3F61_47AE, 0x3F61_47AE, 0, 0x3F61_47AE]),
    ("41D3C0.5ACEB4", 0x005A_CEB4, [1; 7]),
    ("41D3C0.5ACEB0", 0x005A_CEB0, [0xFFFF_FFFF, 0xFFFF_FFFF, 0xFFFF_FFFF, 0xFFFF_FFFF, 0xFFFF_FFFF, 1, 0xFFFF_FFFF]),
    ("41D3C0.5CCF4C", 0x005C_CF4C, [0; 7]),
    ("41D3C0.5CCF34", 0x005C_CF34, [0; 7]),
    ("41D3C0.7C4BF4", 0x007C_4BF4, [0; 7]),
    ("41D3C0.7C4CE4", 0x007C_4CE4, [0; 7]),
    ("41D3C0.7C4CA0", 0x007C_4CA0, [0; 7]),
    ("5B2C44", 0x005B_2C44, [46_487, 46_667, 20_007, 43_415, 30_511, 4_168_396_545, 59_935]),
    ("5B2C48", 0x005B_2C48, [81_753_235, 83_969_625, 84_042_093, 112_316_563, 112_377_093, 1, 179_530_453]),
    ("689DBC", 0x0068_9DBC, [2_900_538_775, 1_780_135_499, 747_195_943, 526_231_959, 266_630_959, 0, 2_095_049_247]),
    ("5CCF50[0]", 0x005C_CF50, [0; 7]),
    ("5CCF50[1]", 0x005C_CF50 + 4, [0x4080_0000, 0x4080_0000, 0x4080_0000, 0x4080_0000, 0x4080_0000, 0, 0x4080_0000]),
    ("5CCF50[2]", 0x005C_CF50 + 8, [0x4000_0000, 0x4000_0000, 0x4000_0000, 0x4000_0000, 0x4000_0000, 0, 0x4000_0000]),
    ("5CCF50[3]", 0x005C_CF50 + 12, [0x3FAA_AAAB, 0x3FAA_AAAB, 0x3FAA_AAAB, 0x3FAA_AAAB, 0x3FAA_AAAB, 0, 0x3FAA_AAAB]),
    ("5CCF50[4]", 0x005C_CF50 + 16, [0x3F80_0000, 0x3F80_0000, 0x3F80_0000, 0x3F80_0000, 0x3F80_0000, 0, 0x3F80_0000]),
    ("5CCF50[79]", 0x005C_CF50 + 316, [0x3D4F_6475, 0x3D4F_6475, 0x3D4F_6475, 0x3D4F_6475, 0x3D4F_6475, 0, 0x3D4F_6475]),
    ("729284", 0x0072_9284, [1, 1, 1, 1, 1, 0, 1]),
    ("5B761C", 0x005B_761C, [0xFFFF_FFFF; 7]),
    ("726E50", 0x0072_6E50, [0; 7]),
    ("726E54", 0x0072_6E54, [0; 7]),
    ("726E58", 0x0072_6E58, [0; 7]),
    ("726C9C", 0x0072_6C9C, [255; 7]),
    ("5B7608", 0x005B_7608, [7; 7]),
    ("5B760C", 0x005B_760C, [8; 7]),
    ("5989C1", 0x0059_89C1, [1_869_348_864; 7]),
    ("8219E8", 0x0082_19E8, [0; 7]),
    ("821B20", 0x0082_1B20, [0; 7]),
    ("8287C0", 0x0082_87C0, [8; 7]),
    ("7C3D54", 0x007C_3D54, [1; 7]),
    ("5BEFA4", 0x005B_EFA4, [0x2000_0000; 7]),
    ("9E801C", 0x009E_801C, [1_898_516_784, 1_934_497_936, 1_934_497_936, 1_934_497_936, 1_934_497_936, 1_931_480_736, 1_931_480_736]),
    ("9E7FEC", 0x009E_7FEC, [1_898_058_336, 1_934_037_600, 1_934_037_600, 1_934_037_600, 1_934_037_600, 1_931_022_944, 1_931_022_944]),
    ("5BC674[0]", 0x005B_C674, [1_036_831_949; 7]),
];

// ---------------------------------------------------------------------------
// 0x0056F147: two-phase 8x8 IDCT wrapper
// ---------------------------------------------------------------------------

pub const R630JT_56F147_PHASE1_DST: u32 = 0x005C_718C;
pub const R630JT_56F147_PHASE1_SRC: u32 = 0x005C_72AC;
pub const R630JT_56F147_PHASE1_DST_STEP: u32 = 4;
pub const R630JT_56F147_PHASE1_SRC_STEP: u32 = 0x20;
pub const R630JT_56F147_PHASE2_SRC_STEP: u32 = 0x24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jt56f147Plan {
    pub row_bytes: u32,
    pub phase1: [(u32, u32); 8],
    pub phase2: [(u32, u32); 8],
    pub last_dest: u32,
}

pub fn r630jt_56f147_plan(a1: u32, a2: u32) -> R630Jt56f147Plan {
    let row_bytes = a2.wrapping_mul(4);
    let mut phase1 = [(0, 0); 8];
    let mut phase2 = [(0, 0); 8];
    for r in 0..8u32 {
        phase1[r as usize] = (
            R630JT_56F147_PHASE1_SRC + r * R630JT_56F147_PHASE1_SRC_STEP,
            R630JT_56F147_PHASE1_DST + r * R630JT_56F147_PHASE1_DST_STEP,
        );
        phase2[r as usize] = (
            R630JT_56F147_PHASE1_DST + r * R630JT_56F147_PHASE2_SRC_STEP,
            a1.wrapping_add(r * row_bytes),
        );
    }
    R630Jt56f147Plan {
        row_bytes,
        phase1,
        phase2,
        last_dest: a1.wrapping_add(7 * row_bytes),
    }
}

// ---------------------------------------------------------------------------
// 0x00430CD0: 4-slot trigger scan
// ---------------------------------------------------------------------------

pub const R630JT_430CD0_SLOT_STRIDE: u32 = 528;
pub const R630JT_430CD0_ENTRY_BASE: u32 = 0x2C;
pub const R630JT_430CD0_ENTRY_STRIDE: u32 = 156;
pub const R630JT_430CD0_READY_WINDOW: i32 = 60;
pub const R630JT_430CD0_LIMIT: f32 = 60.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R630Jt430Entry {
    pub ready_tick: i32,
    pub first: f32,
    pub second: f32,
}

impl R630Jt430Entry {
    pub const fn new(ready_tick: i32, first: f32, second: f32) -> Self {
        Self {
            ready_tick,
            first,
            second,
        }
    }
}

impl Default for R630Jt430Entry {
    fn default() -> Self {
        Self {
            ready_tick: 0,
            first: 0.0,
            second: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct R630Jt430Slot {
    pub active: bool,
    pub entries: [R630Jt430Entry; 3],
}

pub fn r630jt_430cd0_scan(
    tick: i32,
    slots: &[R630Jt430Slot; 4],
    mode_one: bool,
) -> (i32, Vec<(u8, u8)>) {
    let mut marked = false;
    let mut emits = Vec::new();
    for (i, slot) in slots.iter().enumerate() {
        if !slot.active {
            continue;
        }
        for (j, entry) in slot.entries.iter().enumerate() {
            if tick + R630JT_430CD0_READY_WINDOW > entry.ready_tick {
                continue;
            }
            if entry.first < R630JT_430CD0_LIMIT || (mode_one && entry.second < R630JT_430CD0_LIMIT)
            {
                marked = true;
            }
            if marked {
                emits.push((i as u8, j as u8));
            }
        }
    }
    (3, emits)
}

pub fn r630jt_430cd0_vectors(r5471e0: f32, r5471c0: f32) -> ([f32; 3], [f32; 3]) {
    ([r5471e0, 0.0, r5471c0], [r5471c0, 0.0, r5471e0])
}

// ---------------------------------------------------------------------------
// 0x00531F80 / 0x00531AC0 / 0x00531C50: 16-bit resample converters
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R630Jt12Fmt {
    /// sub_531F80: sentinels 0x83E0 / 0x83C0.
    Shifted1555,
    /// sub_531AC0: sentinels 0x07C0 / 0x07E0.
    Argb1555,
    /// sub_531C50: sentinels 0x07C0 / 0x07E0.
    Argb4444,
}

impl R630Jt12Fmt {
    pub const fn sentinels(self) -> [u16; 2] {
        match self {
            R630Jt12Fmt::Shifted1555 => [0x83E0, 0x83C0],
            R630Jt12Fmt::Argb1555 | R630Jt12Fmt::Argb4444 => [0x07C0, 0x07E0],
        }
    }

    pub fn convert(self, w: u16) -> (u16, bool) {
        let s = self.sentinels();
        if w == s[0] || w == s[1] {
            return (0, true);
        }
        match self {
            R630Jt12Fmt::Shifted1555 => {
                let r5 = (w & 0x7C00) >> 10;
                let g5 = (w & 0x03E0) >> 4;
                ((r5 << 11) | (g5 << 5) | (w & 0x1F), false)
            }
            R630Jt12Fmt::Argb1555 => {
                let r5 = (w & 0xF800) >> 11;
                let g5 = (w & 0x07C0) >> 6;
                (0x8000 | (r5 << 10) | (g5 << 5) | (w & 0x1F), false)
            }
            R630Jt12Fmt::Argb4444 => {
                let r4 = (w & 0x7800) >> 11;
                let g4 = (w & 0x03C0) >> 6;
                (0xF000 | (r4 << 8) | (g4 << 4) | (w & 0xF), false)
            }
        }
    }
}

/// Nearest-neighbour resample using the original f32 accumulators and the
/// truncating `_CHP` + `fistp` cast (round-to-zero control word).
pub fn r630jt_resample_12(
    fmt: R630Jt12Fmt,
    src: &[u16],
    src_w: i32,
    src_h: i32,
    dst_w: i32,
    dst_h: i32,
) -> (Vec<u16>, bool) {
    if src_w <= 0 || src_h <= 0 || dst_w <= 0 || dst_h <= 0 {
        return (Vec::new(), false);
    }
    let row_scale = src_h as f32 / dst_h as f32;
    let col_scale = src_w as f32 / dst_w as f32;
    let mut out = Vec::with_capacity((dst_w * dst_h) as usize);
    let mut flagged = false;
    for row in 0..dst_h {
        let sy = (row as f32 * row_scale) as i32;
        let mut col = 0.0f32;
        for _ in 0..dst_w {
            let sx = col as i32;
            let w = src[(sy * src_w + sx) as usize];
            let (v, f) = fmt.convert(w);
            out.push(v);
            flagged |= f;
            col += col_scale;
        }
    }
    (out, flagged)
}

// ---------------------------------------------------------------------------
// 0x004829E0: list-item colour pass
// ---------------------------------------------------------------------------

pub const R630JT_4829E0_ALT_SELECTED: i32 = -1;
pub const R630JT_4829E0_ALT_NORMAL: i32 = -13_305_387;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R630JtLabel {
    Absent,
    Present,
    Empty,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R630Jt4829Item {
    pub word: u32,
    pub label: R630JtLabel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jt4829Out {
    pub color: i32,
    pub text_x: i32,
    pub text_y: i32,
    pub draw_kind: u32,
    pub draw_x: i32,
    pub draw_y: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jt4829Colors {
    pub normal_selected: i32,
    pub normal_normal: i32,
}

pub fn r630jt_4829e0(
    alt_mode: bool,
    selected: i32,
    items: &[R630Jt4829Item],
    colors: R630Jt4829Colors,
) -> (i32, Vec<R630Jt4829Out>) {
    let mut out = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        let hi = (item.word as i32) >> 16;
        let lo = (item.word as u16 as i16) as i32;
        let is_selected = selected == i as i32;
        let color = if alt_mode {
            if is_selected {
                R630JT_4829E0_ALT_SELECTED
            } else {
                R630JT_4829E0_ALT_NORMAL
            }
        } else if is_selected {
            colors.normal_selected
        } else {
            colors.normal_normal
        };
        let (draw_kind, draw_x, draw_y) = if alt_mode {
            let arg = if item.label == R630JtLabel::Present {
                0x8000
            } else {
                0x0080_0000
            };
            (arg, hi, lo)
        } else {
            match item.label {
                R630JtLabel::Present => (7, hi, lo - 1),
                R630JtLabel::Empty => (8, hi + 3, lo + 2),
                R630JtLabel::Absent => (8, hi, lo),
            }
        };
        out.push(R630Jt4829Out {
            color,
            text_x: hi + 10,
            text_y: lo,
            draw_kind,
            draw_x,
            draw_y,
        });
    }
    // The loop returns its counter after the i >= dword_726E50 test: count.
    (items.len() as i32, out)
}

// ---------------------------------------------------------------------------
// 0x004D47F0: slider gradient plan
// ---------------------------------------------------------------------------

pub const R630JT_4D47F0_SELECTED: u32 = 0xFFC0_C0C0;
pub const R630JT_4D47F0_NORMAL: u32 = 0xFF80_8080;
pub const R630JT_4D47F0_SPECIAL_LIT: u32 = 0x9FFA_0000;
pub const R630JT_4D47F0_SPECIAL_DIM: u32 = 0x9FFA_FA00;
pub const R630JT_4D47F0_FONT_BITS: u32 = 0x402C_CCCD; // 2.7
pub const R630JT_4D47F0_FIRST_TEXT_ID: u32 = 0x38B;
pub const R630JT_4D47F0_LAST_TEXT_ID: u32 = 0x38A;

#[derive(Clone, Debug, PartialEq)]
pub struct R630Jt4d47Plan {
    pub colors: Vec<u32>,
    pub ys: Vec<f32>,
}

pub fn r630jt_4d47f0(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: f32,
    a5: f32,
    flags_853b5c: u32,
    first_measure: f32,
) -> R630Jt4d47Plan {
    let step = (a5 - a4) / ((a1 + 2) as f32);
    let mut colors = Vec::with_capacity((a1 + 2).max(0) as usize);
    let mut ys = Vec::with_capacity((a1 + 2).max(0) as usize);
    let mut color = if a2 == -1 {
        R630JT_4D47F0_SELECTED
    } else {
        R630JT_4D47F0_NORMAL
    };
    let mut y = a5 - first_measure;
    colors.push(color);
    ys.push(y);
    y -= step;
    let mut v17 = a1 + 1;
    loop {
        v17 -= 1;
        if v17 == 0 {
            break;
        }
        if v17 == a2 {
            color = R630JT_4D47F0_SELECTED;
        } else if a3 - 1 == v17 {
            color = if flags_853b5c & 0x10 != 0 {
                R630JT_4D47F0_SPECIAL_LIT
            } else {
                R630JT_4D47F0_SPECIAL_DIM
            };
        } else {
            color = R630JT_4D47F0_NORMAL;
        }
        colors.push(color);
        ys.push(y);
        y -= step;
    }
    color = if a2 != 0 {
        R630JT_4D47F0_NORMAL
    } else {
        R630JT_4D47F0_SELECTED
    };
    colors.push(color);
    ys.push(y);
    R630Jt4d47Plan { colors, ys }
}

// ---------------------------------------------------------------------------
// 0x004B7810: texture-block byte swap + parse/allocate/create flow
// ---------------------------------------------------------------------------

pub const R630JT_4B7810_OFF_PTR: u32 = 0x188;
pub const R630JT_4B7810_OFF_INFO: u32 = 0x100;
pub const R630JT_4B7810_OFF_SIZE: u32 = 0x184;
pub const R630JT_4B7810_OFF_ALLOC: u32 = 0x18C;
pub const R630JT_4B7810_OFF_HANDLE: u32 = 0x168;
pub const R630JT_4B7810_TAG: u32 = 0x0059_89C1;
pub const R630JT_4B7810_ALIGN: u32 = 0x10;

pub fn r630jt_4b7810_bswap(words: [u32; 4]) -> [u32; 4] {
    [
        words[0].swap_bytes(),
        words[1],
        words[2].swap_bytes(),
        words[3].swap_bytes(),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jt4b7810Flow {
    pub ok: bool,
    pub words: [u32; 4],
    pub size: u32,
    pub allocated: bool,
    pub create_called: bool,
}

pub fn r630jt_4b7810_flow(
    ptr_present: bool,
    words: [u32; 4],
    v5: u32,
    v6: u32,
    alloc_ok: bool,
    create_ok: bool,
) -> R630Jt4b7810Flow {
    if !ptr_present {
        return R630Jt4b7810Flow {
            ok: false,
            words,
            size: 0,
            allocated: false,
            create_called: false,
        };
    }
    let words = r630jt_4b7810_bswap(words);
    if v5 == 0 || v6 == 0 {
        return R630Jt4b7810Flow {
            ok: false,
            words,
            size: 0,
            allocated: false,
            create_called: false,
        };
    }
    if !alloc_ok {
        return R630Jt4b7810Flow {
            ok: false,
            words,
            size: v6,
            allocated: false,
            create_called: false,
        };
    }
    R630Jt4b7810Flow {
        ok: create_ok,
        words,
        size: v6,
        allocated: true,
        create_called: true,
    }
}

// ---------------------------------------------------------------------------
// 0x004EB5D0: car path builder
// ---------------------------------------------------------------------------

pub const R630JT_4EB5D0_TXT: &str = "carp.txt";
pub const R630JT_4EB5D0_VIV: &str = "car.VIV";

pub fn r630jt_4eb5d0_build_paths(prefix: &str) -> Option<(String, String)> {
    let text = format!("{prefix}{}", R630JT_4EB5D0_TXT);
    let sep = text.rfind(['\\', '/'])?;
    let mut viv = String::with_capacity(sep + 1 + R630JT_4EB5D0_VIV.len());
    viv.push_str(&text[..=sep]);
    viv.push_str(R630JT_4EB5D0_VIV);
    Some((text, viv))
}

// ---------------------------------------------------------------------------
// 0x0041D3C0: harmonic table, max cache and product loop
// ---------------------------------------------------------------------------

pub const R630JT_41D3C0_HARMONICS: usize = 80;
pub const R630JT_41D3C0_SCALE_BITS: u32 = 0x3E80_0000; // 0.25

pub fn r630jt_41d3c0_harmonics(scale: f32) -> [f32; R630JT_41D3C0_HARMONICS] {
    let mut t = [0.0f32; R630JT_41D3C0_HARMONICS];
    for (i, v) in t.iter_mut().enumerate().skip(1) {
        *v = 1.0f32 / (i as f32 * scale);
    }
    t
}

pub fn r630jt_41d3c0_max(values: &[f32]) -> f32 {
    let mut m = 0.0f32;
    for &v in values {
        if v > m {
            m = v;
        }
    }
    m
}

pub fn r630jt_41d3c0_status(mode_7c4ce4: u32) -> u32 {
    u32::from(matches!(mode_7c4ce4, 7 | 8 | 9))
}

pub fn r630jt_41d3c0_loop_enabled(mode_7c4bf4: u32, flag_7c4bec: u32, flag_7c4ca0: u32) -> bool {
    mode_7c4bf4 == 3 && flag_7c4bec == 0 && flag_7c4ca0 == 1
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jt41Step {
    pub product: u32,
    pub low16: u32,
    pub value: u32,
}

pub fn r630jt_41d3c0_product_value(product: u32, count: u32) -> u32 {
    let t = ((product & 0x00FF_FF00) >> 8).wrapping_mul(count.wrapping_sub(200));
    (t >> 16).wrapping_add(50)
}

pub fn r630jt_41d3c0_product_step(prev: u32, seed: u32, count: u32) -> R630Jt41Step {
    let product = prev.wrapping_mul(seed);
    R630Jt41Step {
        product,
        low16: product & 0xFFFF,
        value: r630jt_41d3c0_product_value(product, count),
    }
}

// ---------------------------------------------------------------------------
// 0x004DB280: affine texture quad
// ---------------------------------------------------------------------------

pub const R630JT_4DB280_TABLE: u32 = 0x005B_C674;
pub const R630JT_4DB280_STRIDE: u32 = 48;
pub const R630JT_4DB280_ENTRY0_BITS: [u32; 12] = [
    1_036_831_949,
    1_036_831_949,
    1_040_858_481,
    1_061_997_773,
    1_059_760_811,
    1_063_313_633,
    1_062_129_359,
    1_063_313_633,
    1_062_129_359,
    1_065_353_216,
    1_059_760_811,
    1_065_353_216,
];
pub const R630JT_4DB280_PREC_BITS: [u32; 2] = [0x3780_0080, 0x3F7F_FF00];
pub const R630JT_4DB280_COLOR_NORMAL: u32 = 0xFF79_7C93;
pub const R630JT_4DB280_COLOR_A6: u32 = 0xFFDC_DB58; // NaN
pub const R630JT_4DB280_COLOR_A7: u32 = 0xFF66_6666;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R630Jt4dbVertex {
    pub x: f32,
    pub y: f32,
    pub u: f32,
    pub v: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R630Jt4dbQuad {
    pub color: u32,
    pub verts: [R630Jt4dbVertex; 3],
}

pub fn r630jt_4db280(
    entry: &[u32; 12],
    a1: f32,
    a2: f32,
    a3: f32,
    a4: f32,
    a6: i32,
    a7: i32,
) -> R630Jt4dbQuad {
    let e: [f32; 12] = std::array::from_fn(|i| f32::from_bits(entry[i]));
    let sx = a2 - a1;
    let sy = a4 - a3;
    let color = if a7 != 0 {
        R630JT_4DB280_COLOR_A7
    } else if a6 != 0 {
        R630JT_4DB280_COLOR_A6
    } else {
        R630JT_4DB280_COLOR_NORMAL
    };
    let x0 = e[0] * sx + a1;
    let y0 = e[1] * sy + a3;
    let x1 = e[2] * sx + x0;
    let y1 = e[3] * sy + y0;
    R630Jt4dbQuad {
        color,
        verts: [
            R630Jt4dbVertex {
                x: x1,
                y: y0,
                u: e[6],
                v: e[7],
            },
            R630Jt4dbVertex {
                x: x1,
                y: y1,
                u: e[8],
                v: e[9],
            },
            R630Jt4dbVertex {
                x: x0,
                y: y1,
                u: e[10],
                v: e[11],
            },
        ],
    }
}

// ---------------------------------------------------------------------------
// 0x0051A390: image-descriptor scan (live-patched ratio/capacity filters)
// ---------------------------------------------------------------------------

pub const R630JT_51A390_RECORD_STRIDE: u32 = 40;
pub const R630JT_51A390_COUNT_FIELD: u32 = 0x3C;
pub const R630JT_51A390_RECORDS_FIELD: u32 = 0x40;
pub const R630JT_51A390_FIELD_W: u32 = 0;
pub const R630JT_51A390_FIELD_H: u32 = 4;
pub const R630JT_51A390_FIELD_CODE: u32 = 8;
pub const R630JT_51A390_FIELD_FLAGS: u32 = 0x10;
pub const R630JT_51A390_FIELD20: u32 = 0x14;
pub const R630JT_51A390_FIELD24: u32 = 0x18;

/// Two 6-byte branch sites where the live dumps differ from `nfs4.exe`.
pub const R630JT_51A390_PATCHES: [(u32, [u8; 6], [u8; 6]); 2] = [
    (
        0x0051_A4AF,
        [0x0F, 0x84, 0x05, 0xFF, 0xFF, 0xFF],
        [0xE9, 0x06, 0xFF, 0xFF, 0xFF, 0x90],
    ),
    (
        0x0051_A4DA,
        [0x0F, 0x8F, 0x08, 0xFF, 0xFF, 0xFF],
        [0x90, 0x90, 0x90, 0x90, 0x90, 0x90],
    ),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R630Jt51aRecord {
    pub w: i32,
    pub h: i32,
    pub code: u32,
    pub flags: u32,
    pub field20: u32,
    pub field24: u32,
}

pub fn r630jt_51a390_scan(
    guard_8287c0: u32,
    denom_7c3d54: u32,
    budget_5befa4: u32,
    records: &[R630Jt51aRecord],
    live_patch: bool,
) -> (i32, Vec<(i32, i32, i32, u32, bool)>) {
    let guard = guard_8287c0 & 1;
    let denom = denom_7c3d54.wrapping_add(2);
    let mut out = Vec::new();
    for (idx, r) in records.iter().enumerate() {
        let i = idx as i32 + 1;
        if r.field20 < denom {
            continue;
        }
        if !live_patch && r.w.wrapping_mul(3) != r.h.wrapping_mul(4) {
            continue;
        }
        if !(r.code == 15 || r.code == 16 || (r.code == 32 && guard == 0)) {
            continue;
        }
        if (r.flags & 1) == 0 || (r.flags & 2) != 0 {
            continue;
        }
        if !live_patch {
            let area2 = r.w.wrapping_mul(r.h).wrapping_mul(2);
            let cap = (budget_5befa4 / denom) as i32;
            if area2 > cap {
                continue;
            }
        }
        out.push((i, r.w, r.h, r.code, r.field24 >= denom));
    }
    (records.len() as i32 + 1, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str) -> [u32; 7] {
        R630JT_U32_OBS
            .iter()
            .find(|o| o.0 == label)
            .unwrap_or_else(|| panic!("missing obs {}", label))
            .2
    }

    fn obs_f32(label: &str) -> [f32; 7] {
        obs(label).map(f32::from_bits)
    }

    fn close(a: f32, b: f32) {
        assert!((a - b).abs() <= 1e-5, "{a} != {b}");
    }

    #[test]
    fn r630jt_code_pins_total() {
        assert_eq!(R630JT_FUNCS.len(), 12);
        assert_eq!(R630JT_PIN_DUMPS_AGREE, 7);
        assert_eq!(R630JT_DUMPS.len(), 7);
        assert_eq!(R630JT_TOTAL_BYTES, 4761);
        let mut total = 0u32;
        for f in R630JT_FUNCS.iter() {
            assert!(f.size >= 393 && f.size <= 401, "{} size", f.name);
            assert_eq!(f.sha256.len(), 64, "{} sha", f.name);
            assert!(f.test.starts_with("r630jt_"), "{} test", f.name);
            total += u32::from(f.size);
        }
        assert_eq!(total, R630JT_TOTAL_BYTES);
        assert_eq!(
            R630JT_FUNCS[0].sha256,
            "8e87b7dd8f3a67f7c6bca48b79b678e817dc034d0aadd765811578de60505f29"
        );
        assert_eq!(R630JT_FUNCS[0].fnv64, 0xF843_9EE2_E23D_39DB);
        assert_eq!(
            R630JT_FUNCS[11].sha256,
            "ff6831e011b61f8f2a0488b55e7d610909f5ad594b88f6d769749d3f0fcb483a"
        );
        assert_eq!(R630JT_FUNCS[11].fnv64, 0x2B13_341A_70D1_81C3);
        let labels: std::collections::HashSet<_> = R630JT_U32_OBS.iter().map(|o| o.0).collect();
        assert_eq!(labels.len(), R630JT_U32_OBS.len());
    }

    #[test]
    fn r630jt_56f147_two_phase_layout() {
        let stride = obs("5C7160");
        assert_eq!(stride, [64, 64, 64, 64, 64, 64, 32]);
        let after = obs("5C7164");
        let a1s = [
            0x009E_C108u32,
            0x009E_C108,
            0x009E_C108,
            0x009E_C0E8,
            0x009E_C0E8,
            0x009E_C108,
            0x009E_ACE8,
        ];
        for d in 0..7 {
            assert_eq!(stride[d] % 4, 0);
            let p = r630jt_56f147_plan(a1s[d], stride[d] / 4);
            assert_eq!(p.row_bytes, stride[d]);
            assert_eq!(p.phase1[0], (0x005C_72AC, 0x005C_718C));
            assert_eq!(p.phase1[7], (0x005C_738C, 0x005C_71A8));
            assert_eq!(p.phase2[0], (0x005C_718C, a1s[d]));
            assert_eq!(p.phase2[7], (0x005C_7288, after[d]));
            assert_eq!(p.last_dest, after[d]);
        }
        assert_eq!(r630jt_56f147_plan(0, 8).row_bytes, 32);
        assert_eq!(r630jt_56f147_plan(0, 16).row_bytes, 64);
    }

    #[test]
    fn r630jt_430cd0_slot_trigger() {
        let ticks = obs("853B5C");
        assert_eq!(ticks, [559, 466, 468, 669, 674, 0, 470]);
        for s in 0..4 {
            assert_eq!(obs(&format!("5CBD4C.s{s}")), [0; 7]);
        }
        assert_eq!(obs("7C4BEC"), [0; 7]);
        assert_eq!(obs("5AEE94"), [0xFFFF_FFFF; 7]);
        assert_eq!(obs("5AEE04"), [0xFFFF_FFFE; 7]);
        assert_eq!(obs("5C3A30"), [0; 7]);
        assert_eq!(R630JT_430CD0_SLOT_STRIDE, 132 * 4);
        assert_eq!(R630JT_430CD0_ENTRY_STRIDE, 39 * 4);
        assert_eq!(R630JT_430CD0_READY_WINDOW, 60);
        // All slots are inactive in the dumps: nothing is emitted for any tick.
        let dead = [R630Jt430Slot::default(); 4];
        for &t in &ticks {
            assert_eq!(r630jt_430cd0_scan(t as i32, &dead, false), (3, vec![]));
            assert_eq!(r630jt_430cd0_scan(t as i32, &dead, true), (3, vec![]));
        }
        // Synthetic active slot: tick+60 == ready qualifies, marked latches.
        let mut slots = dead;
        slots[0].active = true;
        slots[0].entries = [
            R630Jt430Entry::new(160, 59.0, 100.0),
            R630Jt430Entry::new(170, 100.0, 100.0),
            R630Jt430Entry::new(180, 100.0, 100.0),
        ];
        assert_eq!(
            r630jt_430cd0_scan(100, &slots, false),
            (3, vec![(0, 0), (0, 1), (0, 2)])
        );
        // tick 101: first entry misses the window; mode 0 does not re-measure.
        assert_eq!(r630jt_430cd0_scan(101, &slots, false), (3, vec![]));
        let mut slots2 = dead;
        slots2[0].active = true;
        slots2[0].entries = [
            R630Jt430Entry::new(161, 100.0, 59.0),
            R630Jt430Entry::new(161, 100.0, 100.0),
            R630Jt430Entry::new(161, 100.0, 100.0),
        ];
        // mode_one re-measures only entries whose first measure was < 60;
        // slots' remaining entries are all 100, so still nothing is emitted.
        assert_eq!(r630jt_430cd0_scan(101, &slots, true), (3, vec![]));
        // slots2 entry 0 has first=100 but second=59: mode 0 stays silent,
        // mode_one latches it and the mark persists through entries 1 and 2.
        assert_eq!(r630jt_430cd0_scan(101, &slots2, false), (3, vec![]));
        assert_eq!(
            r630jt_430cd0_scan(101, &slots2, true),
            (3, vec![(0, 0), (0, 1), (0, 2)])
        );
        assert_eq!(
            r630jt_430cd0_vectors(0.2, 0.3),
            ([0.2, 0.0, 0.3], [0.3, 0.0, 0.2])
        );
    }

    #[test]
    fn r630jt_531f80_shifted_1555() {
        let cases = [
            (0x0000u16, 0x0000u16, false),
            (0x0421, 0x0841, false),
            (0x1234, 0x2454, false),
            (0x7FFF, 0xFFDF, false),
            (0x8000, 0x0000, false),
            (0xABCD, 0x578D, false),
            (0xFFFF, 0xFFDF, false),
            (0x83E0, 0x0000, true),
            (0x83C0, 0x0000, true),
            (0x07C0, 0x0F80, false),
            (0x07E0, 0x0FC0, false),
        ];
        for (w, want, flag) in cases {
            assert_eq!(
                R630Jt12Fmt::Shifted1555.convert(w),
                (want, flag),
                "{w:#06x}"
            );
        }
        // Resample: 2x2 -> 1x1 picks (0,0), 2x2 -> 2x2 is a copy.
        let src = [0x1234u16, 0x83E0, 0xABCD, 0x0000];
        let (out, fl) = r630jt_resample_12(R630Jt12Fmt::Shifted1555, &src, 2, 2, 2, 2);
        assert_eq!(out, vec![0x2454, 0, 0x578D, 0]);
        assert!(fl);
        let (one, _) = r630jt_resample_12(R630Jt12Fmt::Shifted1555, &src, 2, 2, 1, 1);
        assert_eq!(one, vec![0x2454]);
    }

    #[test]
    fn r630jt_531ac0_argb1555() {
        let cases = [
            (0x0000u16, 0x8000u16, false),
            (0x0421, 0x8201, false),
            (0x1234, 0x8914, false),
            (0x7FFF, 0xBFFF, false),
            (0x8000, 0xC000, false),
            (0xABCD, 0xD5ED, false),
            (0xFFFF, 0xFFFF, false),
            (0x83E0, 0xC1E0, false),
            (0x83C0, 0xC1E0, false),
            (0x07C0, 0x0000, true),
            (0x07E0, 0x0000, true),
        ];
        for (w, want, flag) in cases {
            assert_eq!(R630Jt12Fmt::Argb1555.convert(w), (want, flag), "{w:#06x}");
        }
        // The blue channel is OR-ed from [ebp-4] in the pinned disassembly.
        assert_eq!(R630Jt12Fmt::Argb1555.convert(0x1234).0 & 0x1F, 0x14);
        let src = [0x1234u16, 0x07E0, 0xABCD, 0x07C0];
        let (out, fl) = r630jt_resample_12(R630Jt12Fmt::Argb1555, &src, 2, 2, 2, 2);
        assert_eq!(out, vec![0x8914, 0, 0xD5ED, 0]);
        assert!(fl);
    }

    #[test]
    fn r630jt_531c50_argb4444() {
        let cases = [
            (0x0000u16, 0xF000u16, false),
            (0x0421, 0xF001, false),
            (0x1234, 0xF284, false),
            (0x7FFF, 0xFFFF, false),
            (0x8000, 0xF000, false),
            (0xABCD, 0xF5FD, false),
            (0xFFFF, 0xFFFF, false),
            (0x83E0, 0xF0F0, false),
            (0x83C0, 0xF0F0, false),
            (0x07C0, 0x0000, true),
            (0x07E0, 0x0000, true),
        ];
        for (w, want, flag) in cases {
            assert_eq!(R630Jt12Fmt::Argb4444.convert(w), (want, flag), "{w:#06x}");
        }
        // Blue nibble retained, from pinned OR [ebp-4].
        assert_eq!(R630Jt12Fmt::Argb4444.convert(0x1234).0 & 0xF, 0x4);
        let src = [0x1234u16, 0x07E0, 0xABCD, 0x07C0];
        let (out, fl) = r630jt_resample_12(R630Jt12Fmt::Argb4444, &src, 2, 2, 2, 2);
        assert_eq!(out, vec![0xF284, 0, 0xF5FD, 0]);
        assert!(fl);
    }

    #[test]
    fn r630jt_4829e0_item_colors() {
        assert_eq!(obs("729284"), [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(obs("5B761C"), [0xFFFF_FFFF; 7]);
        assert_eq!(obs("726E50"), [0; 7]);
        assert_eq!(obs("726C9C"), [255; 7]);
        assert_eq!(obs("5B7608"), [7; 7]);
        assert_eq!(obs("5B760C"), [8; 7]);
        // Empty list in every dump: returns the counter (0).
        let r = r630jt_4829e0(
            true,
            -1,
            &[],
            R630Jt4829Colors {
                normal_selected: 1,
                normal_normal: 2,
            },
        );
        assert_eq!(r, (0, vec![]));
        // Alt mode (729284 != 0) with all three label kinds.
        let items = [
            R630Jt4829Item {
                word: 0x0010_0020,
                label: R630JtLabel::Present,
            },
            R630Jt4829Item {
                word: 0x0020_0030,
                label: R630JtLabel::Empty,
            },
            R630Jt4829Item {
                word: 0x0030_0040,
                label: R630JtLabel::Absent,
            },
            R630Jt4829Item {
                word: 0,
                label: R630JtLabel::Absent,
            },
        ];
        let colors = R630Jt4829Colors {
            normal_selected: 111,
            normal_normal: 222,
        };
        let (ret, out) = r630jt_4829e0(true, 1, &items, colors);
        assert_eq!(ret, 4);
        let expect = [
            (-13_305_387, 0x1A, 0x20, 0x8000u32, 0x10, 0x20),
            (-1, 0x2A, 0x30, 0x0080_0000, 0x20, 0x30),
            (-13_305_387, 0x3A, 0x40, 0x0080_0000, 0x30, 0x40),
            (-13_305_387, 10, 0, 0x0080_0000, 0, 0),
        ];
        for (o, e) in out.iter().zip(expect) {
            assert_eq!(
                (o.color, o.text_x, o.text_y, o.draw_kind, o.draw_x, o.draw_y),
                e
            );
        }
        // Normal mode (729284 == 0): signed hi/lo, label-dependent positions.
        let normal_items = [
            R630Jt4829Item {
                word: 0xFFFF_FFFE,
                label: R630JtLabel::Present,
            },
            R630Jt4829Item {
                word: 0xFFFF_FFFE,
                label: R630JtLabel::Empty,
            },
            R630Jt4829Item {
                word: 0xFFFF_FFFE,
                label: R630JtLabel::Absent,
            },
        ];
        let (ret, out) = r630jt_4829e0(false, 1, &normal_items, colors);
        assert_eq!(ret, 3);
        let expect = [
            (222, 9, -2, 7u32, -1, -3),
            (111, 9, -2, 8u32, 2, 0),
            (222, 9, -2, 8u32, -1, -2),
        ];
        for (o, e) in out.iter().zip(expect) {
            assert_eq!(
                (o.color, o.text_x, o.text_y, o.draw_kind, o.draw_x, o.draw_y),
                e
            );
        }
    }

    #[test]
    fn r630jt_4d47f0_gradient_plan() {
        assert_eq!(
            obs_f32("7CB074"),
            [
                2.700000047683716,
                2.700000047683716,
                2.700000047683716,
                2.700000047683716,
                2.700000047683716,
                0.0,
                2.700000047683716
            ]
        );
        assert_eq!(R630JT_4D47F0_FONT_BITS, f32::to_bits(2.7));
        assert_eq!(R630JT_4D47F0_SELECTED, -4_144_960i32 as u32);
        assert_eq!(R630JT_4D47F0_NORMAL, -8_355_712i32 as u32);
        assert_eq!(R630JT_4D47F0_SPECIAL_LIT, -1_611_005_952i32 as u32);
        assert_eq!(R630JT_4D47F0_SPECIAL_DIM, -1_610_941_952i32 as u32);
        let p = r630jt_4d47f0(3, 1, 2, 0.0, 1.0, 0x10, 0.0);
        assert_eq!(
            p.colors,
            vec![
                R630JT_4D47F0_NORMAL,
                R630JT_4D47F0_NORMAL,
                R630JT_4D47F0_NORMAL,
                R630JT_4D47F0_SELECTED,
                R630JT_4D47F0_NORMAL
            ]
        );
        for (i, y) in p.ys.iter().enumerate() {
            close(*y, 1.0 - 0.2 * i as f32);
        }
        // Dump flags drive the a3-1 special colour choice.
        let ticks = obs("853B5C");
        for t in ticks {
            let p = r630jt_4d47f0(1, -1, 2, 0.0, 1.0, t, 0.0);
            assert_eq!(p.colors.len(), 3);
            assert_eq!(p.colors[0], R630JT_4D47F0_SELECTED);
            let special = if t & 0x10 != 0 {
                R630JT_4D47F0_SPECIAL_LIT
            } else {
                R630JT_4D47F0_SPECIAL_DIM
            };
            assert_eq!(p.colors[1], special, "tick {t}");
            assert_eq!(p.colors[2], R630JT_4D47F0_NORMAL);
        }
        // a2 == 0 selects the selected colour for the final draw.
        let p = r630jt_4d47f0(1, 0, 2, 2.0, 4.0, 0, 0.5);
        assert_eq!(p.colors.len(), 3);
        assert_eq!(p.colors[2], R630JT_4D47F0_SELECTED);
        close(p.ys[0], 3.5);
    }

    #[test]
    fn r630jt_4b7810_bswap_flow() {
        assert_eq!(R630JT_4B7810_OFF_PTR, 0x188);
        assert_eq!(R630JT_4B7810_OFF_INFO, 0x100);
        assert_eq!(R630JT_4B7810_OFF_SIZE, 0x184);
        assert_eq!(R630JT_4B7810_OFF_ALLOC, 0x18C);
        assert_eq!(R630JT_4B7810_OFF_HANDLE, 0x168);
        assert_eq!(R630JT_4B7810_ALIGN, 0x10);
        assert_eq!(R630JT_4B7810_TAG, 0x0059_89C1);
        let obs_tag = obs("5989C1");
        for v in obs_tag {
            assert_eq!(v, 1_869_348_864);
            assert_eq!(v & 0xFF, 0);
        }
        assert_eq!(
            r630jt_4b7810_bswap([0x1122_3344, 0xAABB_CCDD, 0x0102_0304, 0x0506_0708]),
            [0x4433_2211, 0xAABB_CCDD, 0x0403_0201, 0x0807_0605]
        );
        let flush = [0x1122_3344, 0xAABB_CCDD, 0x0102_0304, 0x0506_0708];
        let f = r630jt_4b7810_flow(false, flush, 9, 9, true, true);
        assert!(!f.ok && !f.allocated && !f.create_called);
        assert_eq!(f.words, flush);
        for (v5, v6, alloc_ok, create_ok, ok) in [
            (0, 9, true, true, false),
            (9, 0, true, true, false),
            (9, 8, false, true, false),
            (9, 8, true, false, false),
            (9, 8, true, true, true),
        ] {
            let f = r630jt_4b7810_flow(true, flush, v5, v6, alloc_ok, create_ok);
            assert_eq!(f.ok, ok, "{v5}/{v6}/{alloc_ok}/{create_ok}");
            assert_eq!(f.words[0], 0x4433_2211);
            if v5 != 0 && v6 != 0 {
                assert_eq!(f.size, v6);
                assert_eq!(f.allocated, alloc_ok);
                assert_eq!(f.create_called, alloc_ok);
            } else {
                assert_eq!(f.size, 0);
                assert!(!f.allocated && !f.create_called);
            }
        }
    }

    #[test]
    fn r630jt_4eb5d0_paths() {
        assert_eq!(R630JT_4EB5D0_TXT, "carp.txt");
        assert_eq!(R630JT_4EB5D0_VIV, "car.VIV");
        let cases = [
            (
                "C:\\CARS\\",
                Some((
                    "C:\\CARS\\carp.txt".to_string(),
                    "C:\\CARS\\car.VIV".to_string(),
                )),
            ),
            (
                "data/",
                Some(("data/carp.txt".to_string(), "data/car.VIV".to_string())),
            ),
            (
                r"C:\CARS",
                Some((r"C:\CARScarp.txt".to_string(), r"C:\car.VIV".to_string())),
            ),
            ("", None),
        ];
        for (prefix, want) in cases {
            assert_eq!(r630jt_4eb5d0_build_paths(prefix), want, "{prefix:?}");
        }
        assert_eq!(obs("8219E8"), [0; 7]);
        assert_eq!(obs("821B20"), [0; 7]);
    }

    #[test]
    fn r630jt_41d3c0_harmonics_max() {
        assert_eq!(obs("591FC0"), [0x3E80_0000; 7]);
        let scale = f32::from_bits(R630JT_41D3C0_SCALE_BITS);
        assert_eq!(scale, 0.25);
        let table = r630jt_41d3c0_harmonics(scale);
        assert_eq!(table[0].to_bits(), 0);
        for (i, label) in [
            (1usize, "5CCF50[1]"),
            (2, "5CCF50[2]"),
            (3, "5CCF50[3]"),
            (4, "5CCF50[4]"),
            (79, "5CCF50[79]"),
        ] {
            let bits = obs(label);
            for d in 0..7 {
                let want = if obs("41D3C0.65A9D0")[d] == 0 {
                    0
                } else {
                    table[i].to_bits()
                };
                assert_eq!(want, bits[d], "{i} dump {d}");
            }
        }
        // Dialog (65A9D0=0) never filled the table: all stored words are zero.
        assert_eq!(obs("41D3C0.65A9D0")[5], 0);
        for label in [
            "5CCF50[0]",
            "5CCF50[1]",
            "5CCF50[2]",
            "5CCF50[3]",
            "5CCF50[4]",
            "5CCF50[79]",
        ] {
            assert_eq!(obs(label)[5], 0, "{label}");
        }
        // Max cache: strict greater, dump holds 84.0.
        assert_eq!(
            r630jt_41d3c0_max(&[0.0, 0.9, 0.5, 0.9, 0.4]).to_bits(),
            0.9f32.to_bits()
        );
        for d in 0..7 {
            let want = if obs("41D3C0.65A9D0")[d] == 0 {
                0
            } else {
                0x42A8_0000
            };
            assert_eq!(obs("41D3C0.5CCF38")[d], want, "d{d}");
        }
        assert_eq!(f32::from_bits(0x42A8_0000), 84.0);
        // Status flag: 7C4CE4 in {7,8,9}.
        for d in 0..7 {
            assert_eq!(
                r630jt_41d3c0_status(obs("41D3C0.7C4CE4")[d]),
                obs("41D3C0.5CCF34")[d]
            );
        }
        for (m, want) in [(0, 0), (6, 0), (7, 1), (8, 1), (9, 1), (10, 0)] {
            assert_eq!(r630jt_41d3c0_status(m), want);
        }
        // Product loop gate is false in every dump, so 5CCF4C stayed 0 while the
        // formula from the recorded 689DBC state would yield nonzero values.
        let expected_values = [835u32, 142, 525, 374, 841, 0, 825];
        for d in [0usize, 1, 2, 3, 4, 6] {
            // Dump state is AFTER the last iteration: 5B2C44 is the low 16 bits
            // of 689DBC, not of a product recomputed from the current values.
            let prev = obs("5B2C44")[d];
            let product = obs("689DBC")[d];
            let count = obs("41D3C0.65A9D0")[d];
            assert_eq!(product & 0xFFFF, prev & 0xFFFF, "d{d}");
            assert_eq!(
                r630jt_41d3c0_product_value(product, count),
                expected_values[d],
                "d{d}"
            );
            assert!(!r630jt_41d3c0_loop_enabled(
                obs("41D3C0.7C4BF4")[d],
                obs("7C4BEC")[d],
                obs("41D3C0.7C4CA0")[d]
            ));
        }
        let seed = obs("5B2C48")[0];
        let s = r630jt_41d3c0_product_step(0x1234_5678, seed, 1087);
        assert_eq!(s.product, 0x1234_5678u32.wrapping_mul(seed));
        assert_eq!(s.low16, s.product & 0xFFFF);
        assert_eq!(s.value, r630jt_41d3c0_product_value(s.product, 1087));
        assert_eq!(obs("41D3C0.5CCF4C"), [0; 7]);
        for d in 0..7 {
            let want = if obs("41D3C0.65A9D0")[d] == 0 {
                0
            } else {
                0x3F61_47AE
            };
            assert_eq!(obs("41D3C0.5CCF48")[d], want, "d{d}");
        }
        assert_eq!(obs("41D3C0.5ACEB4"), [1; 7]);
    }

    #[test]
    fn r630jt_4db280_affine_quad() {
        assert_eq!(obs("5BC674[0]"), [R630JT_4DB280_ENTRY0_BITS[0]; 7]);
        assert_eq!(R630JT_4DB280_STRIDE, 12 * 4);
        let e = R630JT_4DB280_ENTRY0_BITS;
        let q = r630jt_4db280(&e, 10.0, 50.0, 20.0, 120.0, 0, 0);
        assert_eq!(q.color, R630JT_4DB280_COLOR_NORMAL);
        for (v, wx, wy) in [
            (&q.verts[0], 19.399_999_618_530_273f32, 30.0f32),
            (&q.verts[1], 19.399_999_618_530_273, 110.0),
            (&q.verts[2], 14.0, 110.0),
        ] {
            close(v.x, wx);
            close(v.y, wy);
        }
        assert_eq!(q.verts[0].u.to_bits(), e[6]);
        assert_eq!(q.verts[0].v.to_bits(), e[7]);
        assert_eq!(q.verts[1].u.to_bits(), e[8]);
        assert_eq!(q.verts[1].v.to_bits(), e[9]);
        assert_eq!(q.verts[2].u.to_bits(), e[10]);
        assert_eq!(q.verts[2].v.to_bits(), e[11]);
        let unit = r630jt_4db280(&e, 0.0, 1.0, 0.0, 1.0, 0, 0);
        close(unit.verts[0].x, 0.235_000_014_305_114_75);
        close(unit.verts[0].y, 0.100_000_001_490_116_12);
        close(unit.verts[1].y, 0.900_000_035_762_786_9);
        close(unit.verts[2].x, 0.100_000_001_490_116_12);
        assert_eq!(
            r630jt_4db280(&e, 0.0, 1.0, 0.0, 1.0, 1, 0).color,
            R630JT_4DB280_COLOR_A6
        );
        assert_eq!(
            r630jt_4db280(&e, 0.0, 1.0, 0.0, 1.0, 0, 1).color,
            R630JT_4DB280_COLOR_A7
        );
        assert_eq!(
            r630jt_4db280(&e, 0.0, 1.0, 0.0, 1.0, 1, 1).color,
            R630JT_4DB280_COLOR_A7
        );
        assert!(f32::from_bits(R630JT_4DB280_COLOR_A6).is_nan());
        assert_eq!(R630JT_4DB280_PREC_BITS, [931_135_616, 1_065_352_960]);
        assert_eq!(R630JT_4DB280_COLOR_NORMAL, 0xFF79_7C93);
        assert_eq!(obs("9E7FEC")[0], 1_898_058_336);
    }

    #[test]
    fn r630jt_51a390_scan_patch() {
        assert_eq!(obs("8287C0"), [8; 7]);
        assert_eq!(obs("7C3D54"), [1; 7]);
        assert_eq!(obs("5BEFA4"), [0x2000_0000; 7]);
        assert_eq!(obs("9E801C")[0], 1_898_516_784);
        let guard = obs("8287C0")[0];
        let denom = obs("7C3D54")[0];
        let budget = obs("5BEFA4")[0];
        assert_eq!(guard & 1, 0);
        let (ret, out) = r630jt_51a390_scan(guard, denom, budget, &[], false);
        assert_eq!((ret, out), (1, vec![]));
        let rec = |w, h, code, flags, f20, f24| R630Jt51aRecord {
            w,
            h,
            code,
            flags,
            field20: f20,
            field24: f24,
        };
        let records = [
            rec(4, 3, 15, 1, 3, 3), // 1: passes both paths
            rec(5, 4, 15, 1, 5, 5), // 2: wrong 3:4, live only
            rec(4, 3, 16, 1, 2, 2), // 3: field20 < denom
            rec(4, 3, 16, 2, 3, 3), // 4: flags bit1 set
            rec(4, 3, 16, 1, 3, 2), // 5: passes, field24 flag false
            rec(4, 3, 32, 1, 3, 3), // 6: code 32 only when guard&1 == 0
            rec(4, 3, 20, 1, 3, 3), // 7: bad code
        ];
        let (ret_exe, exe) = r630jt_51a390_scan(guard, denom, budget, &records, false);
        assert_eq!(ret_exe, 8);
        assert_eq!(
            exe,
            vec![
                (1, 4, 3, 15, true),
                (5, 4, 3, 16, false),
                (6, 4, 3, 32, true)
            ]
        );
        let (ret_live, live) = r630jt_51a390_scan(guard, denom, budget, &records, true);
        assert_eq!(ret_live, 8);
        assert_eq!(
            live,
            vec![
                (1, 4, 3, 15, true),
                (2, 5, 4, 15, true),
                (5, 4, 3, 16, false),
                (6, 4, 3, 32, true)
            ]
        );
        // guard bit0 set removes code 32.
        let (_, live_guard) = r630jt_51a390_scan(1, denom, budget, &records, true);
        assert!(live_guard.iter().all(|r| r.3 != 32));
        // Small budget: exe capacity filter removes the 8x6 record, live keeps it.
        let cap = [rec(8, 6, 15, 1, 3, 3)];
        assert_eq!(
            r630jt_51a390_scan(guard, denom, 100, &cap, false).1.len(),
            0
        );
        assert_eq!(r630jt_51a390_scan(guard, denom, 100, &cap, true).1.len(), 1);
        assert_eq!(R630JT_51A390_RECORD_STRIDE, 40);
        assert_eq!(R630JT_51A390_PATCHES.len(), 2);
        assert_eq!(R630JT_51A390_PATCHES[0].2[0], 0xE9);
        assert_eq!(R630JT_51A390_PATCHES[1].2, [0x90; 6]);
        let diff_bytes: usize = R630JT_51A390_PATCHES
            .iter()
            .map(|(_, exe, live)| exe.iter().zip(live.iter()).filter(|(a, b)| a != b).count())
            .sum();
        assert_eq!(diff_bytes, 10);
    }
}
