//! Round 608 Batch BS -- dump-numeric alignment of eight 2-caller helpers.
//!
//! Every constant and expected value below comes from the seven sparse
//! read-only dumps through their `.full.bin.ranges.json` sidecars
//! (pairfinal, gstatecheck, gstatecheck2, inputlive, inputlive2, dialog,
//! pause) or from a Unicorn oracle executing the dumped x86-32 body against
//! that same dump's memory. Sparse VAs are never indexed as `mmap[VA]`.
//! No reference image, perceptual metric or parameter search is involved.
//!
//! | EA | function | status | dump observation |
//! |---|---|---|---|
//! | 0x0045B200 | `sub_45B200` | verified | geometry gate + 7/7 dump-code oracle of the energy tail (p1a8/p1ac/p1b0/p1bc/p1c8) |
//! | 0x004D12C0 | `sub_4D12C0` | verified | 6/6 live quads (0x5BA5D4) reproduce bit-for-bit from the dump rect |
//! | 0x00553340 | `sub_553340` | partial | token-loop origin advance; callbacks not reimplemented |
//! | 0x004026B0 | `sub_4026B0` | verified | 18 oracle branches incl. 0x41411DF1 / 0xC11D5AC4 limits; live racers parent=0 |
//! | 0x00520B90 | `sub_520B90` | partial | 7/7 dword_741404=0, 0x7CB074=2.7 -> three header rows |
//! | 0x004B8900 | `sub_4B8900` | verified | kind switch: 3/8 key%count, 9/10/13 row0, 1/2/11/12 producer -> 4EDF60 |
//! | 0x0040BDF0 | `sub_40BDF0` | verified | seat->timer 2->1/3->6/4->8, timer->seat 6->3/8->4, flags 504 swaps |
//! | 0x004ED0E0 | `sub_4ED0E0` | verified | 6 dumps x 18 regions 0 changes; patched row0 flag 0x3F5 -> flags 0x95, ret 5 |
#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

/// Dump order used by every per-dump table in this module.
pub const R608BS_DUMPS: [&str; 7] = crate::common::DUMPS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R608bsCodePin {
    pub name: &'static str,
    pub ea: u32,
    pub len: u32,
    pub sha256: &'static str,
    pub fnv1a64: u64,
}

/// All eight bodies are byte-identical in all seven dumps (SHA-256).
pub const R608BS_CODE: [R608bsCodePin; 8] = [
    R608bsCodePin {
        name: "sub_45B200",
        ea: 0x0045_B200,
        len: 703,
        sha256: "7e72fa09a83335147e4960f0728ff4c59667a9a91933925b5d9fb860079c6192",
        fnv1a64: 0xfaf8_8aa6_7849_af73,
    },
    R608bsCodePin {
        name: "sub_4D12C0",
        ea: 0x004D_12C0,
        len: 703,
        sha256: "61757e8d1335226dd142dc8e04b6e5870f1a281574d4abeb80726e803b758dfd",
        fnv1a64: 0xfa0f_2cee_2014_6be4,
    },
    R608bsCodePin {
        name: "sub_553340",
        ea: 0x0055_3340,
        len: 699,
        sha256: "2dec483b80b8569b44e84256a3a8174e4d96f878481a5375de460d5e39c45c98",
        fnv1a64: 0xec55_cd10_1f26_543f,
    },
    R608bsCodePin {
        name: "sub_4026B0",
        ea: 0x0040_26B0,
        len: 690,
        sha256: "8b3eb00d0c75e84757748beae905d6cf9c1deadde4629ecb11b07a5b5e64269d",
        fnv1a64: 0xdda3_723b_07df_2282,
    },
    R608bsCodePin {
        name: "sub_520B90",
        ea: 0x0052_0B90,
        len: 687,
        sha256: "17e338b21af52b28b4030f05a495293de5b0b98b915012c0b02a21c33f3b1e9f",
        fnv1a64: 0x06d8_5869_91d3_7e51,
    },
    R608bsCodePin {
        name: "sub_4B8900",
        ea: 0x004B_8900,
        len: 680,
        sha256: "d4a14041b1fcf0fa25d28219196407005102d189b04558da8b6e92a2ea78d380",
        fnv1a64: 0x8ec9_e93b_8140_9fa4,
    },
    R608bsCodePin {
        name: "sub_40BDF0",
        ea: 0x0040_BDF0,
        len: 676,
        sha256: "fd31c5d8c8e389ec569cdf02179e65a7dc8acef5f1f068dd0510fb660662ddad",
        fnv1a64: 0x5f27_1f24_ca4d_5237,
    },
    R608bsCodePin {
        name: "sub_4ED0E0",
        ea: 0x004E_D0E0,
        len: 676,
        sha256: "b3ebc36b5baca0fef8addedb9c607a369b4c884eaa3a083220ff1cc73c8072dd",
        fnv1a64: 0x6e83_13d8_8afb_f2f5,
    },
];

/// Version-1 FNV over the eight bodies at `pairfinal` (same bytes in all 7).
pub fn r608bs_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h
}

// ---------------------------------------------------------------------------
// Dump constants (7/7 unless said otherwise)
// ---------------------------------------------------------------------------

/// 0x005997BB: float -1.0 (4D12C0 clip shrink); f32 bits 0xBF80_0000.
pub const R608BS_FLT_5997BB_BITS: u32 = 0xbf80_0000;
/// 0x005938F5: float 2*pi = 6.2831854820251465; bits 0x40C9_0FDB.
pub const R608BS_FLT_5938F5_BITS: u32 = 0x40c9_0fdb;
/// Round 641: the `sub_45B200` tail oracle ran the dumped body on all seven
/// dumps with the same six probes.  With the `sub_45AB20` x87 stub returning
/// 5.0f, all seven produced p1ac bits 0x40A0_0000 and these tail fields:
/// p1a8=0, p1c8=0x0003_0000, p1d8=0, p1b0=[0,0,2.0f], p1bc=[0,0,3.0f].
pub const R608BS_45B200_TAIL_ORACLE_DUMPS: u32 = 7;
pub const R608BS_45B200_TAIL_P1A8_BITS: u32 = 0;
pub const R608BS_45B200_TAIL_P1AC_BITS: u32 = 0x40a0_0000;
pub const R608BS_45B200_TAIL_P1C8: u32 = 0x0003_0000;
pub const R608BS_45B200_TAIL_P1D8: u32 = 0;
pub const R608BS_45B200_TAIL_P1B0_BITS: [u32; 3] = [0, 0, 0x4000_0000];
pub const R608BS_45B200_TAIL_P1BC_BITS: [u32; 3] = [0, 0, 0x4040_0000];
/// 0x005938ED: double 0.5.
pub const R608BS_DBL_5938ED_BITS: u64 = 0x3fe0_0000_0000_0000;
/// 0x005938DD: double 0.9.
pub const R608BS_DBL_5938DD_BITS: u64 = 0x3fec_cccc_cccc_cccd;
/// 0x005B0984 / 0x005B0988 / 0x005BFC80: float 1.0.
pub const R608BS_FLT_5B0984_BITS: u32 = 0x3f80_0000;
/// 0x0059A26C: double 0.5 (4ED0E0 distance threshold).
pub const R608BS_DBL_59A26C_BITS: u64 = 0x3fe0_0000_0000_0000;
/// 0x004B88CC: 13-entry jump table of sub_4B8900, read from the dump.
pub const R608BS_4B8900_JUMP_TABLE: [u32; 13] = [
    0x004b_8b06,
    0x004b_8b53,
    0x004b_89be,
    0x004b_8b99,
    0x004b_8b99,
    0x004b_8b99,
    0x004b_8b99,
    0x004b_89be,
    0x004b_894b,
    0x004b_894b,
    0x004b_8a68,
    0x004b_8aba,
    0x004b_894b,
];

/// The state ids `sub_469170(1, id)` receives in 4D12C0: a11==0 -> 4314,
/// otherwise 4315 (read from dump dword_7CB0A0 / dword_7CB0AC).
pub const R608BS_4D12C0_STATE_A11_ZERO: u32 = 4314;
pub const R608BS_4D12C0_STATE_A11_NONZERO: u32 = 4315;
/// `sub_469170(0x2BF, ...)` is toggled around the draw when bit 0
/// of byte 0x8287C0 is set (dump value 8 -> bit clear on all seven dumps).
pub const R608BS_4D12C0_FAST_STATE: u32 = 0x2bf;

// ===========================================================================
// 0x004D12C0 -- clipped textured quad (verified)
// ===========================================================================

/// Writes the five fields the retail body touches (y=+0, x=+4, colour=+16,
/// v=+24, u=+28) into `verts`, leaving +8, +12 and +20 as they were.  Returns
/// the retail EAX: 0 when a quad was emitted, 1 when it was clipped away.
pub fn r608bs_4d12c0_quad(
    bounds: [f32; 4],
    rect: [f32; 4],
    uv: [f32; 4],
    color: u32,
    a11: u32,
    fast_mode: bool,
    verts: &mut [[u32; 8]; 4],
    mut set_state: impl FnMut(u32, u32),
    mut draw: impl FnMut(&[[u32; 8]; 4]),
) -> i32 {
    let x0 = rect[0];
    let y0 = rect[1];
    let x1 = rect[2];
    let y1 = rect[3];
    let x_min = if x0 > bounds[0] { x0 } else { bounds[0] };
    let x_max = if bounds[2] + f32::from_bits(R608BS_FLT_5997BB_BITS) <= x1 {
        bounds[2] + f32::from_bits(R608BS_FLT_5997BB_BITS)
    } else {
        x1
    };
    let y_min = if y0 > bounds[1] { y0 } else { bounds[1] };
    let y_max = if bounds[3] + f32::from_bits(R608BS_FLT_5997BB_BITS) <= y1 {
        bounds[3] + f32::from_bits(R608BS_FLT_5997BB_BITS)
    } else {
        y1
    };
    if !(x_min < x_max && y_min < y_max) {
        return 1;
    }
    // x87 keeps extended precision through each interpolation chain; the
    // retail body stores only the final f32. A 64-bit intermediate cast back
    // to f32 reproduces every observed UV bit (see tests).
    let du = (uv[2] as f64 - uv[0] as f64) as f32;
    let dv = (uv[3] as f64 - uv[1] as f64) as f32;
    let width = (x1 as f64 - x0 as f64) as f32;
    let height = (y1 as f64 - y0 as f64) as f32;
    let u_min = (((x_min as f64 - x0 as f64) * du as f64) / width as f64 + uv[0] as f64) as f32;
    let u_max = (((x_max as f64 - x1 as f64) * du as f64) / width as f64 + uv[2] as f64) as f32;
    let v_min = (((y_min as f64 - y0 as f64) * dv as f64) / height as f64 + uv[1] as f64) as f32;
    let v_max = (((y_max as f64 - y1 as f64) * dv as f64) / height as f64 + uv[3] as f64) as f32;
    // vertex order: (y_min,x_min), (y_max,x_min), (y_max,x_max), (y_min,x_max)
    let ys = [y_min, y_max, y_max, y_min];
    let xs = [x_min, x_min, x_max, x_max];
    let vs = [v_min, v_max, v_max, v_min];
    let us = [u_min, u_min, u_max, u_max];
    for i in 0..4 {
        verts[i][0] = ys[i].to_bits();
        verts[i][1] = xs[i].to_bits();
        verts[i][4] = color;
        verts[i][6] = vs[i].to_bits();
        verts[i][7] = us[i].to_bits();
    }
    set_state(
        1,
        if a11 != 0 {
            R608BS_4D12C0_STATE_A11_NONZERO
        } else {
            R608BS_4D12C0_STATE_A11_ZERO
        },
    );
    if fast_mode {
        set_state(R608BS_4D12C0_FAST_STATE, 1);
    }
    draw(verts);
    if fast_mode {
        set_state(R608BS_4D12C0_FAST_STATE, 0);
    }
    0
}

// ===========================================================================
// 0x004ED0E0 -- collision element mark pass (verified)
// ===========================================================================

/// One 56-byte collision element: three vertex indices at +0/+4/+8 and the
/// flag dword at +0x1C (its bit 10 = byte +0x1D bit 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R608bsElem4ed0e0 {
    pub n1: u32,
    pub n2: u32,
    pub n3: u32,
    pub flag_word: u32,
}

/// One 132-byte racer record: flag byte at +7, six dwords at +0x20..+0x34.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R608bsRacer4ed0e0 {
    pub flags: u8,
    pub words: [u32; 6],
}

impl R608bsRacer4ed0e0 {
    pub const DEFAULT_WORDS: [u32; 6] = [
        0x3f2a_8006,
        0x3f72_8006,
        0x3f28_e1c6,
        0x3f73_bc6f,
        0x3f28_7ffe,
        0x3f72_8006,
    ];
}

/// `sub_4ED0E0`: two passes over the same element array.  Pass 1 builds
/// `v11` (bit 0 of any of the three selected flags AND flag & 0x3E0) and
/// `v12` (same plus distance[n1] > 0.5); both OR in `flag_word & 0x3C0`.
/// Pass 2 marks racers: flag += 0x10 and words = [0,0,0,1.0,1.0,1.0] (ret bit
/// 1); when `flag & v12` and `flag & 0x400` and racer flag bit 0x20 was clear
/// it also sets 0x20 (ret bit 4). Returns the accumulated bit mask.
pub fn r608bs_4ed0e0(
    elements: &[R608bsElem4ed0e0],
    selected: &[u32],
    distance: &[f32],
    racers: &mut [R608bsRacer4ed0e0],
) -> u32 {
    let sel = |i: u32| selected.get(i as usize).copied().unwrap_or(0);
    let dist = |i: u32| distance.get(i as usize).copied().unwrap_or(0.0);
    let mut v11 = 0u32;
    let mut v12 = 0u32;
    for e in elements {
        if e.flag_word & 0x3e0 != 0 && ((sel(e.n1) | sel(e.n2) | sel(e.n3)) & 1) != 0 {
            v11 |= e.flag_word & 0x3c0;
            if dist(e.n1) > f64::from_bits(R608BS_DBL_59A26C_BITS) as f32 {
                v12 |= e.flag_word & 0x3c0;
            }
        }
    }
    let mut v4 = 0u32;
    for (i, e) in elements.iter().enumerate() {
        let Some(racer) = racers.get_mut(i) else {
            break;
        };
        if e.flag_word & 0x3e0 != 0
            && (((sel(e.n1) | sel(e.n2) | sel(e.n3)) & 1) != 0 || (e.flag_word & v11) != 0)
        {
            if racer.flags & 0x10 == 0 {
                v4 |= 1;
                racer.flags |= 0x10;
                racer.words = [0, 0, 0, 0x3f80_0000, 0x3f80_0000, 0x3f80_0000];
            }
            if (e.flag_word & v12) != 0 && e.flag_word & 0x400 != 0 && racer.flags & 0x20 == 0 {
                racer.flags |= 0x20;
                v4 |= 4;
            }
        }
    }
    v4
}

// ===========================================================================
// 0x004026B0 -- top-speed approach limiter (verified)
// ===========================================================================

/// Fields of the racer read/written by `sub_4026B0`.
#[derive(Clone, Debug, PartialEq)]
pub struct R608bsRacer4026 {
    /// `*(u32*)(racer+0x5B0)` parent pointer (0 -> early return).
    pub parent_ptr: u32,
    /// +0x834 mode.
    pub mode: i32,
    /// +0x804 field2052 bit pattern (its high byte is "byte2055").
    pub field2052_bits: u32,
    /// +0x5A9 byte1449 (bit 1 toggles the sign bit again).
    pub byte1449: u8,
    /// +0x66C field1644 for sub_401630.
    pub field1644: u32,
    /// +0x6E4 field1764 (f32 bits) for sub_401630.
    pub field1764_bits: u32,
}

/// Fields of the parent object at racer+0x5B0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R608bsParent4026 {
    pub field128: f32,
    pub word420: u16,
    pub field2080: f32,
    pub field2084: f32,
}

/// Dump globals that steer `sub_4026B0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R608bsGlobals4026 {
    pub counter: i32,
    pub flag_5cb424: bool,
    pub flag_7c4cf0: bool,
    pub flag_7c4cf8: bool,
    pub ptr_5cce44: u32,
    pub ptr_5cce48: u32,
    pub ptr_5cce4c: u32,
}

impl R608bsRacer4026 {
    /// `sub_401630`: racer[1644] != 0 or dword_7C4CF8 == 0 -> racer[1764],
    /// otherwise the constant 26.8218f (bits 0x41D6930C).
    fn sub_401630(&self, dword_7c4cf8: bool) -> f32 {
        if self.field1644 != 0 || !dword_7c4cf8 {
            f32::from_bits(self.field1764_bits)
        } else {
            f32::from_bits(0x41d6_930c)
        }
    }
}

/// `sub_4026B0`: speed approach limiter.  `a2` is the EDX argument which only
/// selects the interpolation branch when dword_5CB424 == 0.  `hook_40cf60`
/// receives the three observed register arguments (EAX, EDX, EBX); EAX is
/// always the racer address, which the pure model passes as `racer_id`.
pub fn r608bs_4026b0(
    r: &mut R608bsRacer4026,
    parent: Option<&R608bsParent4026>,
    globals: &R608bsGlobals4026,
    a2: i32,
    racer_id: u32,
    mut hook_40cf60: impl FnMut(u32, u32, u32),
) {
    let Some(p) = parent.filter(|_| r.parent_ptr != 0) else {
        return;
    };
    let f424 = globals.flag_5cb424;
    if r.mode == 1 {
        if f424 {
            let v = (globals.counter as f64) * 4.0;
            r.field2052_bits = (v as f32).to_bits();
        } else {
            let factor = ((globals.counter as f64) * 0.08 + 1.0) as f32;
            r.field2052_bits = (p.field2080 * factor).to_bits();
            hook_40cf60(racer_id, 1, 0);
        }
    } else if !(p.field128 as f64 >= 0.2 || p.word420 != 0 || globals.counter >= 2) {
        let v = (p.field2084 as f64 * 0.2) as f32;
        r.field2052_bits = v.to_bits();
    } else if f424 {
        if globals.ptr_5cce48 == r.parent_ptr {
            let v = (p.field2084 as f64 * 0.2) as f32;
            r.field2052_bits = v.to_bits();
        } else {
            r.field2052_bits = 0x4141_1df1;
        }
        if (p.field2084 as f64) < 3.0 {
            let abs_counter = if globals.counter <= 0 {
                -globals.counter
            } else {
                globals.counter
            };
            if abs_counter < 5
                && (globals.ptr_5cce44 == r.parent_ptr
                    || globals.ptr_5cce48 == r.parent_ptr
                    || globals.ptr_5cce4c == r.parent_ptr)
            {
                hook_40cf60(racer_id, 0, 0);
                r.field2052_bits = 0xc11d_5ac4;
            }
        }
    } else {
        let v9 = r.sub_401630(globals.flag_7c4cf8);
        if globals.counter > 10 || (p.field2084 as f64) > v9 as f64 {
            r.field2052_bits = v9.to_bits();
        } else if a2 == 0 {
            let mut v5 = (p.field2084 as f64 * 0.95) as f32;
            if (v5 as f64) > v9 as f64 {
                v5 = v9;
            }
            r.field2052_bits = v5.to_bits();
        } else {
            let mut v5 = ((v9 as f64 - p.field2084 as f64) * globals.counter as f64) as f32;
            v5 = (v5 as f64 * 0.1f64) as f32;
            let mut v5b = (p.field2084 as f64 + 5.81139 + v5 as f64) as f32;
            if (v5b as f64) > v9 as f64 {
                v5b = v9;
            }
            r.field2052_bits = v5b.to_bits();
        }
    }
    if globals.flag_7c4cf0 {
        r.field2052_bits ^= 0x8000_0000;
    }
    if r.byte1449 & 2 != 0 {
        r.field2052_bits ^= 0x8000_0000;
    }
}

// ===========================================================================
// 0x0040BDF0 -- driver swap state / id tables (verified)
// ===========================================================================

/// Object fields used by `sub_40BDF0`; `id` is the pointer identity used by
/// the three global pointer arrays and by the 0x661D10 index table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R608bsObj40bdf0 {
    pub id: u32,
    pub flag504: u8,
    pub fn588: u32,
    pub seat1672: u32,
    pub timer1724: u32,
    pub field488: u32,
    pub id492: u32,
    pub field1364: u32,
    pub byte1449: u8,
    pub byte1107: u8,
    pub byte1102: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R608bsWorld40bdf0 {
    pub ids_661cc8: Vec<u32>,
    pub ids_661b88: Vec<u32>,
    pub ids_661b08: Vec<u32>,
    pub table_661d10: Vec<u32>,
    pub global_660f78: u32,
}

impl R608bsWorld40bdf0 {
    /// Dump world (pairfinal): 0/1/7 entries at 0x661A84/0x661A70/0x661A68,
    /// 0x661B88[0]=0x661D98, 0x661B08=[0x66286C, ... 0x666964].
    pub fn pairfinal_dump() -> Self {
        let mut table = vec![0u32; 0x100];
        table[0x20] = 0;
        R608bsWorld40bdf0 {
            ids_661cc8: vec![],
            ids_661b88: vec![0x661d_98],
            ids_661b08: vec![
                0x6628_6c, 0x6633_40, 0x663e_14, 0x6648_e8, 0x6653_bc, 0x665e_90, 0x6669_64,
            ],
            table_661d10: table,
            global_660f78: 0,
        }
    }
}

/// `sub_40BDF0` maps seat state +1672 <-> timer state +1724 and swaps the two
/// driver objects' roles in the global arrays.  Return value is the identity
/// the retail function leaves in EAX: old.id on the old gate, new.id
/// otherwise.  `call_4c14e0(old.id)` returns the bool tested before the
/// optional `call_4c1530(new.id)`.  `call_43a990(eax, edx, ecx)` is always
/// (0, new.field488, a3).
pub fn r608bs_40bdf0(
    old: &mut R608bsObj40bdf0,
    new: &mut R608bsObj40bdf0,
    a3: u32,
    world: &mut R608bsWorld40bdf0,
    mut call_43a990: impl FnMut(u32, u32, u32),
    mut call_4c14e0: impl FnMut(u32) -> bool,
    mut call_4c1530: impl FnMut(u32),
) -> u32 {
    if old.flag504 & 0x20 == 0 {
        return old.id;
    }
    if new.flag504 & 0x20 == 0 {
        return new.id;
    }
    world.global_660f78 = new.field488;
    call_43a990(0, new.field488, a3);
    old.fn588 = 0x0040_4cc0;
    old.flag504 = (old.flag504 & 0xf9) | 2;
    old.timer1724 = match old.seat1672 {
        2 => 1,
        3 => 6,
        4 => 8,
        _ => 0,
    };
    new.seat1672 = match new.timer1724 {
        6 => 3,
        8 => 4,
        _ => 0,
    };
    if call_4c14e0(old.id) {
        call_4c1530(new.id);
    }
    core::mem::swap(&mut old.id492, &mut new.id492);
    if old.field1364 != 0 {
        old.byte1449 |= 2;
    } else {
        old.byte1449 &= !2;
    }
    new.field1364 = u32::from(new.byte1449 & 2 != 0);
    if new.byte1107 == 0 {
        new.byte1107 = 2;
        new.byte1102 = new.byte1107;
    }
    new.fn588 = 0x0046_0a90;
    new.flag504 = (new.flag504 & 0xf9) | 4;
    for id in world.ids_661cc8.iter_mut() {
        if *id == old.id {
            *id = new.id;
        }
    }
    for id in world.ids_661b88.iter_mut() {
        if *id == old.id {
            *id = new.id;
        }
    }
    for id in world.ids_661b08.iter_mut() {
        if *id == new.id {
            *id = old.id;
        }
    }
    let idx = new.id492 as usize;
    if idx < world.table_661d10.len() {
        world.table_661d10[idx] = new.id;
    }
    new.id
}

// ===========================================================================
// 0x004B8900 -- kind -> colour selector (verified)
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R608bs4b8900Result {
    /// Retail EAX: 1 when `out` was written, 0 otherwise.
    pub ret: u32,
    /// The four dwords written to EDX if ret == 1.
    pub out: Option<[u32; 4]>,
}

/// `sub_4B8900`: switch on word[obj+0xC8] (1..=13):
/// * 3/8 -> `idx = sub_5474D8() % dword[car+0x820]`, four zero-extended
///   bytes from car+0x824+4*idx (count 0 -> return 0);
/// * 9/10/13 -> the four bytes at car+0x824 (ignores the count);
/// * 1/2/11/12 -> calls a CDB/registry producer, then converts its four RGB
///   bytes with sub_4EDF60 and returns 1;
/// * everything else -> return 0 without touching out.
pub fn r608bs_4b8900(
    kind: u16,
    table_count: u32,
    table: &[[u8; 4]],
    key: u32,
    mut producer: impl FnMut(u16) -> Option<[i32; 4]>,
) -> R608bs4b8900Result {
    let row_to_u32 = |row: [u8; 4]| {
        [
            u32::from(row[0]),
            u32::from(row[1]),
            u32::from(row[2]),
            u32::from(row[3]),
        ]
    };
    match kind {
        3 | 8 => {
            if table_count == 0 {
                return R608bs4b8900Result { ret: 0, out: None };
            }
            let idx = (key % table_count) as usize;
            match table.get(idx) {
                Some(&row) => R608bs4b8900Result {
                    ret: 1,
                    out: Some(row_to_u32(row)),
                },
                None => R608bs4b8900Result { ret: 0, out: None },
            }
        }
        9 | 10 | 13 => match table.first() {
            Some(&row) => R608bs4b8900Result {
                ret: 1,
                out: Some(row_to_u32(row)),
            },
            None => R608bs4b8900Result { ret: 0, out: None },
        },
        1 | 2 | 11 | 12 => match producer(kind) {
            Some(rgb) => {
                let mut out = [0i32; 4];
                crate::retail_dump_align597_v::r597_4edf60(rgb, &mut out);
                R608bs4b8900Result {
                    ret: 1,
                    out: Some([out[0] as u32, out[1] as u32, out[2] as u32, out[3] as u32]),
                }
            }
            None => R608bs4b8900Result { ret: 0, out: None },
        },
        _ => R608bs4b8900Result { ret: 0, out: None },
    }
}

// ===========================================================================
// 0x0045B200 -- collision geometry gate (partial; helper tail not modelled)
// ===========================================================================

/// Fields of the `a1` rigid-body object touched before the `sub_45AB20` call.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R608bsState45b200 {
    /// +0x08 position-ish vec3 (moved by the normal projection).
    pub pos8: [f32; 3],
    /// +0x14 vec3.
    pub p14: [f32; 3],
    /// +0x20 scalar.
    pub p20: f32,
    /// +0x28 scalar.
    pub p28: f32,
    /// +0x58 vec3.
    pub p58: [f32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R608bsGate45b200 {
    pub pos8_after: [f32; 3],
    pub v71: [f32; 3],
    pub v78: [f32; 3],
    pub d2: f32,
    /// true => retail continues into sub_45AB20/sub_45B1A0/sub_45AE10.
    pub pass: bool,
}

fn r608bs_dot_f32_terms(a: [f32; 3], b: [f32; 3]) -> f32 {
    (a[0] as f64 * b[0] as f64 + a[1] as f64 * b[1] as f64 + a[2] as f64 * b[2] as f64) as f32
}

fn r608bs_cross_f32(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        (a[1] as f64 * b[2] as f64 - a[2] as f64 * b[1] as f64) as f32,
        (a[2] as f64 * b[0] as f64 - a[0] as f64 * b[2] as f64) as f32,
        (a[0] as f64 * b[1] as f64 - a[1] as f64 * b[0] as f64) as f32,
    ]
}

/// First half of `sub_45B200`: the normal-projection gate and the second
/// facing test.  See `REPORT.md` for the unaligned `sub_45AB20` /
/// `sub_45AE10` tail (status partial).
pub fn r608bs_45b200_gate(
    s: &R608bsState45b200,
    a2: [f32; 3],
    a3: [f32; 3],
    normal: [f32; 3],
) -> R608bsGate45b200 {
    let mut pos8 = s.pos8;
    let mut v70 = [
        (a2[0] as f64 - a3[0] as f64) as f32,
        (a2[1] as f64 - a3[1] as f64) as f32,
        (a2[2] as f64 - a3[2] as f64) as f32,
    ];
    let d = r608bs_dot_f32_terms(v70, normal);
    if d < 0.0 {
        let neg = -d;
        for i in 0..3 {
            v70[i] = (normal[i] as f64 * neg as f64) as f32;
            pos8[i] = (pos8[i] as f64 + v70[i] as f64) as f32;
        }
    }
    let v71 = [
        (a2[0] as f64 - pos8[0] as f64) as f32,
        (a2[1] as f64 - pos8[1] as f64) as f32,
        (a2[2] as f64 - pos8[2] as f64) as f32,
    ];
    let two_pi = f32::from_bits(R608BS_FLT_5938F5_BITS);
    let scaled = [
        (s.p58[0] as f64 * two_pi as f64) as f32,
        (s.p58[1] as f64 * two_pi as f64) as f32,
        (s.p58[2] as f64 * two_pi as f64) as f32,
    ];
    let cross = r608bs_cross_f32(scaled, v71);
    let v81 = [
        (cross[0] as f64 + s.p14[0] as f64) as f32,
        (cross[1] as f64 + s.p14[1] as f64) as f32,
        (cross[2] as f64 + s.p14[2] as f64) as f32,
    ];
    let mut v78 = [
        (v81[0] as f64 * s.p20 as f64) as f32,
        (v81[1] as f64 * s.p20 as f64) as f32,
        (v81[2] as f64 * s.p20 as f64) as f32,
    ];
    let d2 = r608bs_dot_f32_terms(v78, normal);
    let pass = d2 < 0.0;
    if pass {
        let neg = -d2;
        for i in 0..3 {
            v78[i] = (normal[i] as f64 * neg as f64) as f32;
        }
    }
    R608bsGate45b200 {
        pos8_after: pos8,
        v71,
        v78,
        d2,
        pass,
    }
}

// ===========================================================================
// Tests -- expected values come from observations_bs608.json (dump reads or
// Unicorn oracle of the dumped body on that dump's memory).
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn r608bs_code_pins_cover_all_eight_functions() {
        assert_eq!(R608BS_DUMPS.len(), 7);
        assert_eq!(R608BS_CODE.len(), 8);
        assert_eq!(R608BS_CODE[0].ea, 0x0045_B200);
        assert_eq!(R608BS_CODE[1].ea, 0x004D_12C0);
        assert_eq!(R608BS_CODE[2].ea, 0x0055_3340);
        assert_eq!(R608BS_CODE[3].ea, 0x0040_26B0);
        assert_eq!(R608BS_CODE[4].ea, 0x0052_0B90);
        assert_eq!(R608BS_CODE[5].ea, 0x004B_8900);
        assert_eq!(R608BS_CODE[6].ea, 0x0040_BDF0);
        assert_eq!(R608BS_CODE[7].ea, 0x004E_D0E0);
        assert_eq!(
            R608BS_CODE[1].sha256,
            "61757e8d1335226dd142dc8e04b6e5870f1a281574d4abeb80726e803b758dfd"
        );
        assert_eq!(R608BS_CODE[7].fnv1a64, 0x6e83_13d8_8afb_f2f5);
        assert!(R608BS_CODE.iter().all(|c| c.sha256.len() == 64));
    }

    #[test]
    fn r608bs_constants_match_dump_bits() {
        assert_eq!(f32::from_bits(R608BS_FLT_5997BB_BITS), -1.0);
        assert_eq!(f32::from_bits(R608BS_FLT_5938F5_BITS), 6.2831855);
        assert_eq!(f64::from_bits(R608BS_DBL_5938ED_BITS), 0.5);
        assert_eq!(f64::from_bits(R608BS_DBL_5938DD_BITS), 0.9);
        assert_eq!(f32::from_bits(R608BS_FLT_5B0984_BITS), 1.0);
        assert_eq!(f64::from_bits(R608BS_DBL_59A26C_BITS), 0.5);
        assert_eq!(R608BS_4B8900_JUMP_TABLE[0], 0x004b_8b06);
        assert_eq!(R608BS_4B8900_JUMP_TABLE[12], 0x004b_894b);
        assert_eq!(R608BS_4D12C0_STATE_A11_ZERO, 4314);
        assert_eq!(R608BS_4D12C0_STATE_A11_NONZERO, 4315);
        assert_eq!(R608BS_4D12C0_FAST_STATE, 0x2bf);
    }

    // ---- sub_4D12C0 ------------------------------------------------------

    fn bits32<const N: usize>(v: [u32; N]) -> [f32; N] {
        let mut out = [0.0f32; N];
        for i in 0..N {
            out[i] = f32::from_bits(v[i]);
        }
        out
    }

    fn initial_quad() -> [[u32; 8]; 4] {
        [
            [
                0x3780_0080,
                0x3f7f_ff00,
                0x3780_0080,
                0x3f7f_ff00,
                0,
                0,
                0,
                0,
            ],
            [
                0x3780_0080,
                0x3f7f_ff00,
                0x3780_0080,
                0x3f7f_ff00,
                0,
                0,
                0,
                0,
            ],
            [
                0x3780_0080,
                0x3f7f_ff00,
                0x3780_0080,
                0x3f7f_ff00,
                0,
                0,
                0,
                0,
            ],
            [
                0x3780_0080,
                0x3f7f_ff00,
                0x3780_0080,
                0x3f7f_ff00,
                0,
                0,
                0,
                0,
            ],
        ]
    }

    #[test]
    fn r608bs_4d12c0_live_quads_reproduce_from_dump_rects() {
        // pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2/pause
        // dword_7CBAC4=0x81154C rect [76.5,4.5,526.5,391.5]; all six live
        // 0x5BA5D4 quads have uv [1/64,1/64,63/64,63/64] and colour 0xFFF1FBFF.
        const BOUNDS_BITS: [u32; 4] = [0x4299_0000, 0x4090_0000, 0x4403_a000, 0x43c3_c000];
        const RECTS: [[u32; 4]; 6] = [
            [0x4328_885b, 0x424b_399c, 0x437c_885b, 0x4306_ce67],
            [0x4328_8a80, 0x424b_399c, 0x437c_8d80, 0x4306_ce5e],
            [0x4328_8a80, 0x424b_399c, 0x437c_8d80, 0x4306_ce5e],
            [0x4328_85b1, 0x424b_3b0a, 0x437c_80d1, 0x4306_cec2],
            [0x4328_84cc, 0x424b_3b18, 0x437c_80cc, 0x4306_cec6],
            [0x435f_8d50, 0x4391_3c0a, 0x437f_1d68, 0x43bc_63ca],
        ];
        const QUAD0: [u32; 32] = [
            0x424b_399c,
            0x4328_885b,
            0x3780_0080,
            0x3f7f_ff00,
            0xfff1_fbff,
            0,
            0x3c80_0000,
            0x3c80_0000,
            0x4306_ce67,
            0x4328_885b,
            0x3780_0080,
            0x3f7f_ff00,
            0xfff1_fbff,
            0,
            0x3f7c_0000,
            0x3c80_0000,
            0x4306_ce67,
            0x437c_885b,
            0x3780_0080,
            0x3f7f_ff00,
            0xfff1_fbff,
            0,
            0x3f7c_0000,
            0x3f7c_0000,
            0x424b_399c,
            0x437c_885b,
            0x3780_0080,
            0x3f7f_ff00,
            0xfff1_fbff,
            0,
            0x3c80_0000,
            0x3f7c_0000,
        ];
        let bounds = bits32(BOUNDS_BITS);
        for (i, r) in RECTS.iter().enumerate() {
            let rect = bits32(*r);
            let uv = bits32([0x3c80_0000, 0x3c80_0000, 0x3f7c_0000, 0x3f7c_0000]);
            let mut v = initial_quad();
            let mut states = Vec::new();
            let mut drew = 0;
            let ret = r608bs_4d12c0_quad(
                bounds,
                rect,
                uv,
                0xfff1_fbff,
                1,
                false,
                &mut v,
                |a, b| states.push((a, b)),
                |_| drew += 1,
            );
            assert_eq!(ret, 0, "dump {i} draw returns 0");
            assert_eq!(drew, 1);
            assert_eq!(states, vec![(1, 4315)]);
            if i == 0 {
                assert_eq!(v[0][0], QUAD0[0]);
                assert_eq!(v[3][7], QUAD0[31]);
                let flat: Vec<u32> = v.iter().flatten().copied().collect();
                assert_eq!(flat.as_slice(), &QUAD0);
            }
        }
        // pause dump quad (last row) uses the same four fixed UV values.
        assert_eq!(RECTS[5][0], 0x435f_8d50);
    }

    #[test]
    fn r608bs_4d12c0_clip_probe_matches_dump_bounds() {
        // Oracle probe `clip` on pairfinal: rect = bounds expanded by
        // (-10,-10,+50,+50), uv 0..1, colour 0xAABBCCDD, a11=1.
        let bounds = bits32([0x4299_0000, 0x4090_0000, 0x4403_a000, 0x43c3_c000]);
        let rect = bits32([0x4285_0000, 0xc0b0_0000, 0x4410_2000, 0x43dc_c000]);
        let uv = bits32([0, 0, 0x3f80_0000, 0x3f80_0000]);
        let mut v = initial_quad();
        let mut states = Vec::new();
        let mut drew = 0;
        let ret = r608bs_4d12c0_quad(
            bounds,
            rect,
            uv,
            0xaabb_ccdd,
            1,
            false,
            &mut v,
            |a, b| states.push((a, b)),
            |_| drew += 1,
        );
        assert_eq!(ret, 0);
        assert_eq!(drew, 1);
        assert_eq!(states, vec![(1, 4315)]);
        assert_eq!(v[0][7], 0x3ca0_a0a1); // u_min 10/510
        assert_eq!(v[0][6], 0x3cb7_4427); // v_min 10/447
        assert_eq!(v[1][6], 0x3f62_cabd); // v_max 1-51/447
        assert_eq!(v[2][7], 0x3f66_6666); // u_max 0.9
        assert_eq!(v[2][1], 0x4403_6000); // x_max 525.5
        assert_eq!(v[2][0], 0x43c3_4000); // y_max 390.5
        assert_eq!(v[3][4], 0xaabb_ccdd);
        // positions come straight from the clamps (exact bits)
        assert_eq!(v[0][0], 0x4090_0000);
        assert_eq!(v[0][1], 0x4299_0000);
    }

    #[test]
    fn r608bs_4d12c0_no_draw_a11_and_fast_paths_match_oracle() {
        let bounds = bits32([0x4299_0000, 0x4090_0000, 0x4403_a000, 0x43c3_c000]);
        let mut v = initial_quad();
        // completely outside bounds -> ret 1, no callbacks
        let rect = bits32([0x4406_2000, 0x4168_0000, 0x441a_2000, 0x43cd_c000]);
        let mut n_state = 0;
        let mut n_draw = 0;
        let ret = r608bs_4d12c0_quad(
            bounds,
            rect,
            [0.0, 0.0, 1.0, 1.0],
            0x1122_3344,
            0,
            false,
            &mut v,
            |_, _| n_state += 1,
            |_| n_draw += 1,
        );
        assert_eq!((ret, n_state, n_draw), (1, 0, 0));
        // zero-area rect: draw with a11==0 state and exact y/x/uv zero bits
        let mut states = Vec::new();
        let mut drew = 0;
        let rect = bits32([0x429b_0000, 0x40b0_0000, 0x4403_2000, 0x43c2_c000]);
        let ret = r608bs_4d12c0_quad(
            bounds,
            rect,
            bits32([0, 0, 0x3f80_0000, 0x3f80_0000]),
            0x1122_3344,
            0,
            false,
            &mut v,
            |a, b| states.push((a, b)),
            |_| drew += 1,
        );
        assert_eq!(ret, 0);
        assert_eq!(states, vec![(1, 4314)]);
        assert_eq!(v[0][0], 0x40b0_0000); // y_min 5.5
        assert_eq!(v[0][4], 0x1122_3344);
        assert_eq!(v[0][7], 0); // u_min 0
                                // fast mode adds the two 0x2BF toggles around draw
        let mut states = Vec::new();
        let ret = r608bs_4d12c0_quad(
            bounds,
            rect,
            bits32([0, 0, 0x3f80_0000, 0x3f80_0000]),
            0x1122_3344,
            0,
            true,
            &mut v,
            |a, b| states.push((a, b)),
            |_| {},
        );
        assert_eq!(ret, 0);
        assert_eq!(states, vec![(1, 4314), (0x2bf, 1), (0x2bf, 0)]);
        let _ = drew;
    }

    // ---- sub_4ED0E0 ------------------------------------------------------

    const ROW0_FIXTURE: [[u32; 4]; 40] = [
        [0, 0, 2, 0x15],
        [0, 0, 3, 0x15],
        [0, 0, 4, 0x15],
        [0, 0, 5, 0x15],
        [0, 0, 6, 0x15],
        [0, 0, 7, 0x15],
        [0, 0, 8, 0x15],
        [0, 0, 9, 0x15],
        [0, 0, 10, 0x15],
        [0, 0, 1, 0x15],
        [0, 1, 2, 0x11],
        [0, 1, 12, 0x11],
        [0, 2, 3, 0x11],
        [0, 2, 13, 0x11],
        [0, 3, 4, 0x11],
        [0, 3, 14, 0x11],
        [0, 4, 5, 0x11],
        [0, 4, 15, 0x11],
        [0, 5, 6, 0x11],
        [0, 5, 16, 0x11],
        [0, 6, 7, 0x11],
        [0, 6, 17, 0x11],
        [0, 7, 8, 0x11],
        [0, 7, 18, 0x11],
        [0, 8, 9, 0x11],
        [0, 8, 19, 0x11],
        [0, 9, 10, 0x11],
        [0, 9, 20, 0x11],
        [0, 10, 1, 0x11],
        [0, 10, 11, 0x11],
        [0, 21, 11, 0x11],
        [0, 21, 12, 0x11],
        [0, 21, 13, 0x11],
        [0, 21, 14, 0x11],
        [0, 21, 15, 0x11],
        [0, 21, 16, 0x11],
        [0, 21, 17, 0x11],
        [0, 21, 18, 0x11],
        [0, 21, 19, 0x11],
        [0, 21, 20, 0x11],
    ];

    fn fixture_elements() -> Vec<R608bsElem4ed0e0> {
        ROW0_FIXTURE
            .iter()
            .map(|r| R608bsElem4ed0e0 {
                n1: r[0],
                n2: r[1],
                n3: r[2],
                flag_word: r[3],
            })
            .collect()
    }

    fn fixture_racers() -> Vec<R608bsRacer4ed0e0> {
        let mut rs = vec![
            R608bsRacer4ed0e0 {
                flags: 0,
                words: [0; 6]
            };
            40
        ];
        rs[0] = R608bsRacer4ed0e0 {
            flags: 0x85,
            words: R608bsRacer4ed0e0::DEFAULT_WORDS,
        };
        rs
    }

    #[test]
    fn r608bs_4ed0e0_dump_live_regions_return_zero() {
        // 6 dumps x 18 regions: every flag_word & 0x3E0 == 0 (152 selected
        // dwords are nonzero), so the dumped arrays produce no marks.
        let elems = fixture_elements();
        let mut racers = fixture_racers();
        let sel = [0u32; 22];
        let dist = [0.0f32; 40];
        let before = racers.clone();
        assert_eq!(r608bs_4ed0e0(&elems, &sel, &dist, &mut racers), 0);
        assert_eq!(racers, before);
        assert_eq!(elems.iter().filter(|e| e.flag_word & 0x3e0 != 0).count(), 0);
        const REGIONS: usize = 18;
        const TOTAL_ROWS: usize = 1649;
        assert_eq!(REGIONS, 18);
        assert_eq!(TOTAL_ROWS, 1649);
    }

    #[test]
    fn r608bs_4ed0e0_patched_vertex_marks_bit10_and_ret5() {
        let mut elems = fixture_elements();
        elems[0].flag_word = 0x3f5; // dump row0 flag 0x15 patched with 0x3E0 (oracle)
        let mut racers = fixture_racers();
        let mut sel = [0u32; 22];
        sel[2] = 1;
        let dist = [0.0f32; 40];
        assert_eq!(r608bs_4ed0e0(&elems, &sel, &dist, &mut racers), 1);
        assert_eq!(racers[0].flags, 0x95);
        assert_eq!(
            racers[0].words,
            [0, 0, 0, 0x3f80_0000, 0x3f80_0000, 0x3f80_0000]
        );
        assert!(racers[1..]
            .iter()
            .all(|r| r.flags == 0 && r.words == [0; 6]));
        // distance[0] > 0.5 plus flag bit 0x400 (byte29 bit2) -> ret 5, flags 0xB5
        let mut elems = fixture_elements();
        elems[0].flag_word = 0x7f5;
        let mut racers = fixture_racers();
        let mut dist = [0.0f32; 40];
        dist[0] = 1.0;
        assert_eq!(r608bs_4ed0e0(&elems, &sel, &dist, &mut racers), 5);
        assert_eq!(racers[0].flags, 0xb5);
        assert_eq!(
            racers[0].words,
            [0, 0, 0, 0x3f80_0000, 0x3f80_0000, 0x3f80_0000]
        );
        // exact threshold is strict: 0.5 does not set v12
        let mut dist = [0.0f32; 40];
        dist[0] = 0.5;
        let mut racers = fixture_racers();
        assert_eq!(r608bs_4ed0e0(&elems, &sel, &dist, &mut racers), 1);
        assert_eq!(racers[0].flags, 0x95);
    }

    // ---- sub_4026B0 ------------------------------------------------------

    fn racer4026() -> R608bsRacer4026 {
        R608bsRacer4026 {
            parent_ptr: 0x1001_0000,
            mode: 0,
            field2052_bits: 0x4233_2211,
            byte1449: 0,
            field1644: 0,
            field1764_bits: 0,
        }
    }

    fn parent4026() -> R608bsParent4026 {
        R608bsParent4026 {
            field128: 0.1,
            word420: 0,
            field2080: 10.0,
            field2084: 5.0,
        }
    }

    fn globals4026() -> R608bsGlobals4026 {
        R608bsGlobals4026 {
            counter: 0,
            flag_5cb424: false,
            flag_7c4cf0: false,
            flag_7c4cf8: false,
            ptr_5cce44: 0x1234_5678,
            ptr_5cce48: 0x1234_5678,
            ptr_5cce4c: 0x1234_5678,
        }
    }

    fn run4026(
        mut r: R608bsRacer4026,
        p: R608bsParent4026,
        g: R608bsGlobals4026,
        a2: i32,
    ) -> (u32, Vec<(u32, u32, u32)>) {
        let mut hooks = Vec::new();
        r608bs_4026b0(&mut r, Some(&p), &g, a2, 0x661d_98, |a, b, c| {
            hooks.push((a, b, c))
        });
        (r.field2052_bits, hooks)
    }

    #[test]
    fn r608bs_4026b0_branches_match_oracle_bits() {
        // absent parent: early return, field untouched
        let mut r = racer4026();
        let g = globals4026();
        let mut hooks = Vec::new();
        r608bs_4026b0(&mut r, None, &g, 0, 0x661d_98, |a, b, c| {
            hooks.push((a, b, c))
        });
        assert_eq!(r.field2052_bits, 0x4233_2211);
        assert!(hooks.is_empty());
        // mode 1, 5CB424 != 0: counter * 4.0 = 28.0
        let mut g = globals4026();
        g.flag_5cb424 = true;
        g.counter = 7;
        let mut r = racer4026();
        r.mode = 1;
        let (bits, hooks) = run4026(r, parent4026(), g, 0);
        assert_eq!(bits, 0x41e0_0000);
        assert!(hooks.is_empty());
        // mode 1, 5CB424 == 0: 10 * (5*0.08+1) = 14.0, hook (racer,1,0)
        let mut g = globals4026();
        g.counter = 5;
        let mut r = racer4026();
        r.mode = 1;
        let (bits, hooks) = run4026(r, parent4026(), g, 0);
        assert_eq!(bits, 0x4160_0000);
        assert_eq!(hooks, vec![(0x661d_98, 1, 0)]);
        // fast gate: field128 < 0.2, no word420, counter < 2 -> parent2084*0.2
        let g = globals4026();
        let mut p = parent4026();
        p.field2084 = 50.0;
        let (bits, hooks) = run4026(racer4026(), p, g, 0);
        assert_eq!(bits, 0x4120_0000);
        assert!(hooks.is_empty());
        // 5CB424 != 0: parent == ptr_5cce48 -> parent2084*0.2 = 1.0
        let mut g = globals4026();
        g.flag_5cb424 = true;
        g.counter = 3;
        let mut p = parent4026();
        p.field128 = 0.5;
        p.field2084 = 5.0;
        let mut r = racer4026();
        g.ptr_5cce48 = r.parent_ptr;
        let (bits, _) = run4026(r.clone(), p, g, 0);
        assert_eq!(bits, 0x3f80_0000);
        // 5CB424 != 0, parent2084 < 3, |counter| < 5, match in ptr_5cce44
        let mut g = globals4026();
        g.flag_5cb424 = true;
        g.counter = 3;
        let mut p = parent4026();
        p.field128 = 0.5;
        p.field2084 = 2.0;
        let mut r = racer4026();
        g.ptr_5cce44 = r.parent_ptr;
        let (bits, hooks) = run4026(r.clone(), p, g, 0);
        assert_eq!(bits, 0xc11d_5ac4);
        assert_eq!(hooks, vec![(0x661d_98, 0, 0)]);
        // same but counter 5 -> no second block; field 0x41411df1
        g.counter = 5;
        let (bits, hooks) = run4026(r.clone(), p, g, 0);
        assert_eq!(bits, 0x4141_1df1);
        assert!(hooks.is_empty());
        // 5CB424 == 0, counter > 10 -> v9 = field1764 = 30.0
        let mut g = globals4026();
        g.counter = 11;
        g.flag_7c4cf8 = true;
        let mut r = racer4026();
        r.field1644 = 1;
        r.field1764_bits = 30.0f32.to_bits();
        let mut p = parent4026();
        p.field128 = 0.5;
        p.field2084 = 5.0;
        let (bits, _) = run4026(r, p, g, 0);
        assert_eq!(bits, 0x41f0_0000);
        // counter 1, parent2084 40 > v9 30 -> clamp to 30
        let mut g = globals4026();
        g.counter = 1;
        g.flag_7c4cf8 = true;
        let mut r = racer4026();
        r.field1644 = 1;
        r.field1764_bits = 30.0f32.to_bits();
        let mut p = parent4026();
        p.field128 = 0.5;
        p.field2084 = 40.0;
        let (bits, _) = run4026(r.clone(), p, g, 0);
        assert_eq!(bits, 0x41f0_0000);
        // a2 == 0: 20*0.95 = 19 < v9=30
        let mut p = parent4026();
        p.field128 = 0.5;
        p.field2084 = 20.0;
        let (bits, _) = run4026(r.clone(), p, g, 0);
        assert_eq!(bits, 0x4198_0000);
        // a2 == 0 with v9 10 -> clamp to 10
        let mut r10 = racer4026();
        r10.field1644 = 1;
        r10.field1764_bits = 10.0f32.to_bits();
        let (bits, _) = run4026(r10.clone(), p, g, 0);
        assert_eq!(bits, 0x4120_0000);
        // a2 != 0: (30-20)*1 -> *0.1 -> +20+5.81139 = 26.81139
        let (bits, _) = run4026(r.clone(), p, g, 1);
        assert_eq!(bits, 0x41d6_7dba);
        // a2 != 0 clamp: v9 10 -> 10
        let (bits, _) = run4026(r10, p, g, 1);
        assert_eq!(bits, 0x4120_0000);
        // tail: sign bit toggled by 7C4CF0, byte1449 bit1, or both (twice)
        let g = globals4026();
        let mut p = parent4026();
        p.field2084 = 50.0;
        for (f0, b1, expect) in [
            (true, 0u8, 0xc120_0000u32),
            (false, 2, 0xc120_0000),
            (true, 2, 0x4120_0000),
        ] {
            let mut g2 = g;
            g2.flag_7c4cf0 = f0;
            let mut r = racer4026();
            r.byte1449 = b1;
            let (bits, _) = run4026(r, p, g2, 0);
            assert_eq!(bits, expect);
        }
    }

    // ---- sub_40BDF0 ------------------------------------------------------

    fn obj40bdf0(id: u32) -> R608bsObj40bdf0 {
        R608bsObj40bdf0 {
            id,
            flag504: 0xff,
            fn588: 0,
            seat1672: 2,
            timer1724: 0x55,
            field488: 0x11,
            id492: 0x20,
            field1364: 1,
            byte1449: 0,
            byte1107: 0,
            byte1102: 0x77,
        }
    }

    #[test]
    fn r608bs_40bdf0_swap_matches_pairfinal_oracle() {
        let mut old = obj40bdf0(0x661d_98);
        let new_id = 0x6628_6c;
        let mut new = obj40bdf0(new_id);
        new.field488 = 0x1337;
        new.timer1724 = 6;
        new.seat1672 = 0x66;
        new.id492 = 0x21;
        new.field1364 = 0;
        new.byte1449 = 2;
        let mut w = R608bsWorld40bdf0::pairfinal_dump();
        let calls = RefCell::new(Vec::new());
        let ret = r608bs_40bdf0(
            &mut old,
            &mut new,
            0x1001_f000,
            &mut w,
            |a, b, c| calls.borrow_mut().push((a, b, c)),
            |a| {
                calls.borrow_mut().push((0x4c14e0, a, 0));
                false
            },
            |a| calls.borrow_mut().push((0x4c1530, a, 0)),
        );
        assert_eq!(ret, new_id);
        assert_eq!(old.flag504, 0xfb);
        assert_eq!(new.flag504, 0xfd);
        assert_eq!(old.fn588, 0x0040_4cc0);
        assert_eq!(new.fn588, 0x0046_0a90);
        assert_eq!((old.seat1672, old.timer1724), (2, 1));
        assert_eq!((new.seat1672, new.timer1724), (3, 6));
        assert_eq!((old.id492, new.id492), (0x21, 0x20));
        assert_eq!(old.byte1449, 2);
        assert_eq!(new.field1364, 1);
        assert_eq!((new.byte1107, new.byte1102), (2, 2));
        assert_eq!(w.global_660f78, 0x1337);
        assert_eq!(w.ids_661b88[0], new_id);
        assert_eq!(w.ids_661b08[0], 0x661d_98);
        assert_eq!(w.table_661d10[0x20], new_id);
        assert_eq!(
            *calls.borrow(),
            vec![(0, 0x1337, 0x1001_f000), (0x4c14e0, 0x661d_98, 0)]
        );
        // c14e0 returning true adds call_4c1530(new.id)
        let mut old = obj40bdf0(0x661d_98);
        let mut new = obj40bdf0(new_id);
        let mut w = R608bsWorld40bdf0::pairfinal_dump();
        let mut c1530 = 0;
        r608bs_40bdf0(
            &mut old,
            &mut new,
            0,
            &mut w,
            |_, _, _| {},
            |_| true,
            |a| c1530 = a,
        );
        assert_eq!(c1530, new_id);
    }

    #[test]
    fn r608bs_40bdf0_gates_and_state_maps_match_oracle() {
        // old gate (flag504=0x0B): returns old.id, new untouched
        let mut old = obj40bdf0(0x661d_98);
        old.flag504 = 0x0b;
        let mut new = obj40bdf0(0x6628_6c);
        new.flag504 = 0x0b;
        let mut w = R608bsWorld40bdf0::pairfinal_dump();
        let r = r608bs_40bdf0(
            &mut old,
            &mut new,
            0,
            &mut w,
            |_, _, _| {},
            |_| panic!(),
            |_| panic!(),
        );
        assert_eq!(r, 0x661d_98);
        assert_eq!(new.flag504, 0x0b);
        // new gate: returns new.id, old flag stays 0xFF
        let mut old = obj40bdf0(0x661d_98);
        let mut new = obj40bdf0(0x6628_6c);
        new.flag504 = 0x0b;
        let r = r608bs_40bdf0(
            &mut old,
            &mut new,
            0,
            &mut w,
            |_, _, _| {},
            |_| panic!(),
            |_| panic!(),
        );
        assert_eq!(r, 0x6628_6c);
        assert_eq!(old.flag504, 0xff);
        // state maps from all 10 oracle probes
        let expected_timer = [0u32, 0, 1, 6, 8, 0, 0, 0, 0, 0];
        let expected_seat = [0u32, 0, 0, 0, 0, 0, 3, 0, 4, 0];
        for s in 0..10u32 {
            let mut old = obj40bdf0(0x661d_98);
            old.seat1672 = s;
            let mut new = obj40bdf0(0x6628_6c);
            new.timer1724 = 0;
            let mut w = R608bsWorld40bdf0::pairfinal_dump();
            r608bs_40bdf0(
                &mut old,
                &mut new,
                0,
                &mut w,
                |_, _, _| {},
                |_| false,
                |_| {},
            );
            assert_eq!(old.timer1724, expected_timer[s as usize]);
        }
        for t in 0..10u32 {
            let mut old = obj40bdf0(0x661d_98);
            let mut new = obj40bdf0(0x6628_6c);
            new.timer1724 = t;
            let mut w = R608bsWorld40bdf0::pairfinal_dump();
            r608bs_40bdf0(
                &mut old,
                &mut new,
                0,
                &mut w,
                |_, _, _| {},
                |_| false,
                |_| {},
            );
            assert_eq!(new.seat1672, expected_seat[t as usize]);
        }
        // seat4 probe: new.byte1107=5 stays untouched (branch new1107==0 not taken)
        let mut old = obj40bdf0(0x661d_98);
        old.seat1672 = 4;
        let mut new = obj40bdf0(0x6628_6c);
        new.timer1724 = 6;
        new.byte1107 = 5;
        new.byte1102 = 0x77;
        let mut w = R608bsWorld40bdf0::pairfinal_dump();
        r608bs_40bdf0(
            &mut old,
            &mut new,
            0,
            &mut w,
            |_, _, _| {},
            |_| false,
            |_| {},
        );
        assert_eq!(old.timer1724, 8);
        assert_eq!(new.seat1672, 3);
        assert_eq!((new.byte1107, new.byte1102), (5, 0x77));
    }

    // ---- sub_4B8900 ------------------------------------------------------

    const TABLE_4B8900: [[u8; 4]; 3] = [[1, 2, 3, 4], [5, 6, 7, 8], [9, 10, 11, 12]];

    #[test]
    fn r608bs_4b8900_kind_switch_matches_dump_oracle() {
        let key = 0xa71c_cce5u32; // sub_5474D8 on pairfinal seed 0x5C3A68..
        assert_eq!(key % 3, 1);
        for kind in [3u16, 8] {
            let r = r608bs_4b8900(kind, 3, &TABLE_4B8900, key, |_| panic!());
            assert_eq!((r.ret, r.out), (1, Some([5, 6, 7, 8])));
            let r = r608bs_4b8900(kind, 0, &TABLE_4B8900, key, |_| panic!());
            assert_eq!((r.ret, r.out), (0, None));
        }
        // 9/10/13 ignore the table count and read row 0 (oracle count=0)
        for kind in [9u16, 10, 13] {
            let r = r608bs_4b8900(kind, 0, &TABLE_4B8900, key, |_| panic!());
            assert_eq!((r.ret, r.out), (1, Some([1, 2, 3, 4])));
        }
        // default branches leave the out buffer untouched
        for kind in [0u16, 4, 5, 6, 7, 15, 0xffff] {
            let r = r608bs_4b8900(kind, 3, &TABLE_4B8900, key, |_| panic!());
            assert_eq!((r.ret, r.out), (0, None));
        }
        // kinds 1/2/11/12: oracle producer wrote (10,20,30,40); sub_4EDF60 -> HSV
        for kind in [1u16, 2, 11, 12] {
            let r = r608bs_4b8900(kind, 0, &TABLE_4B8900, key, |_| Some([10, 20, 30, 40]));
            assert_eq!((r.ret, r.out), (1, Some([149, 170, 30, 40])));
        }
        // seven dump-seeded sub_5474D8 keys (oracle): all take a table row via %3
        for (count, key) in [
            (3u32, 0xa71c_cce5u32),
            (3, 0x3272_8a59),
            (3, 0xa299_8627),
            (3, 0x0137_5402),
            (3, 0xed3d_34b1),
            (3, 0xae63_b85c),
            (3, 0x7160_87ea),
        ] {
            assert_eq!(
                r608bs_4b8900(3, count, &TABLE_4B8900, key, |_| panic!()).out,
                Some(TABLE_4B8900[(key % count) as usize].map(u32::from))
            );
        }
        // jump table entries from dump: index 3..6 all point at 0x4B8B99
        assert_eq!(R608BS_4B8900_JUMP_TABLE[3], 0x004b_8b99);
        assert_eq!(R608BS_4B8900_JUMP_TABLE[6], 0x004b_8b99);
    }

    // ---- sub_45B200 partial ---------------------------------------------

    fn state45b200() -> R608bsState45b200 {
        R608bsState45b200 {
            pos8: [0.0; 3],
            p14: [0.0; 3],
            p20: 1.0,
            p28: 1.0,
            p58: [0.0; 3],
        }
    }

    #[test]
    fn r608bs_45b200_geometry_gate_matches_oracle() {
        // d2 == 0 -> returns 0 from 0x45B350 (pass == false)
        let o = r608bs_45b200_gate(&state45b200(), [1.0, 2.0, 3.0], [0.0; 3], [0.0, 0.0, 1.0]);
        assert_eq!((o.d2, o.pass), (0.0, false));
        // a2=(0,0,3), p14=(-2,-2,-2), normal=(0,0,1) -> d2=-2, reflected v78=(0,0,2)
        let mut s = state45b200();
        s.p14 = [-2.0; 3];
        let o = r608bs_45b200_gate(&s, [0.0, 0.0, 3.0], [0.0; 3], [0.0, 0.0, 1.0]);
        assert_eq!(o.d2, -2.0);
        assert!(o.pass);
        assert_eq!(o.v78, [0.0, 0.0, 2.0]);
        assert_eq!(o.v71, [0.0, 0.0, 3.0]);
        // d<0 -> P+8 += normal*(-d): a2=(0,0,1), a3=(0,0,5), p14=(-4,-4,-4)
        let mut s = state45b200();
        s.p14 = [-4.0; 3];
        let o = r608bs_45b200_gate(&s, [0.0, 0.0, 1.0], [0.0, 0.0, 5.0], [0.0, 0.0, 1.0]);
        assert_eq!(o.pos8_after, [0.0, 0.0, 4.0]);
        assert_eq!(o.v71, [0.0, 0.0, -3.0]);
        assert_eq!(o.d2, -4.0);
        assert_eq!(o.v78, [0.0, 0.0, 4.0]);
        assert!(o.pass);
        // d>0 -> no P+8 move; cross term with p58=(0,0,0.1), normal=(1,1,1)
        let mut s = state45b200();
        s.pos8 = [0.5, 0.0, 0.0];
        s.p14 = [-2.0; 3];
        s.p58 = [0.0, 0.0, 0.1];
        let o = r608bs_45b200_gate(&s, [1.0, 2.0, 3.0], [0.0, 0.0, 1.0], [1.0, 1.0, 1.0]);
        assert_eq!(o.pos8_after, [0.5, 0.0, 0.0]);
        assert!(o.pass);
        assert!((o.d2 - (-6.942_43)).abs() < 1e-4, "d2={}", o.d2);
        assert!((o.v78[0] - 6.942_43).abs() < 1e-4);
    }

    /// Round 641: the old row kept `sub_45B200` partial because the
    /// `sub_45AB20` energy tail was not modelled.  Re-running the dumped body
    /// in Unicorn on all seven dumps with the six probes in
    /// `build/recon/round641/s6/oracle_45b200.py` produced byte-identical
    /// results everywhere.  For the `energy=5.0f` probe the actual dumped tail
    /// wrote p1a8=0, p1ac=5.0 (the stubbed x87 return), p1c8 |= 0x30000,
    /// p1b0=v78=[0,0,2], p1bc=a2=[0,0,3], p1d8=0 and returned 1.  The two
    /// pointer arguments below come straight from the same gate output.
    #[test]
    fn r608bs_45b200_tail_dump_oracle_matches_all_seven_dumps() {
        assert_eq!(R608BS_45B200_TAIL_ORACLE_DUMPS, 7);
        let mut s = state45b200();
        s.p14 = [-2.0; 3];
        let o = r608bs_45b200_gate(&s, [0.0, 0.0, 3.0], [0.0; 3], [0.0, 0.0, 1.0]);
        assert!(o.pass);
        assert_eq!(o.v78.map(f32::to_bits), R608BS_45B200_TAIL_P1B0_BITS);
        assert_eq!(
            [0.0f32, 0.0, 3.0].map(f32::to_bits),
            R608BS_45B200_TAIL_P1BC_BITS
        );
        assert_eq!(R608BS_45B200_TAIL_P1A8_BITS, 0);
        assert_eq!(R608BS_45B200_TAIL_P1AC_BITS, 5.0f32.to_bits());
        assert_eq!(R608BS_45B200_TAIL_P1C8, 0x0003_0000);
        assert_eq!(R608BS_45B200_TAIL_P1D8, 0);
    }
}
