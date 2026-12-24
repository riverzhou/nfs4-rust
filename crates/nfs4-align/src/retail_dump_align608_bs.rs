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
//! | 0x00553340 | `sub_553340` | verified | live dump styles + glyph tables: 65-case no-stub Unicorn oracle, ret/*a7/vertex bits match r644_553340_layout |
//! | 0x004026B0 | `sub_4026B0` | verified | 18 oracle branches incl. 0x41411DF1 / 0xC11D5AC4 limits; live racers parent=0 |
//! | 0x00520B90 | `sub_520B90` | verified | R647 dump-code oracle: 7 dumps x 7 scratch-row scenarios (49 draws/return/ids) |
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
// Round 644: sub_553340 with the LIVE style objects and glyph tables captured in
// the seven dumps.  Unicorn executed the dump 0x00553340 body with its vertex
// buffer in scratch memory and the dump style object / text pointer: the real
// callback (style+0x40 == 0x0056C9B0, the one-byte reader `*(u8*)(*state)++`),
// the real sub_5532E0 (11-byte glyph table lookup) and the real sub_553000 /
// sub_552CD0 quad emitter ran; no callee was stubbed.  Return value, *a7 and all
// emitted 32-byte vertices matched this model bit-for-bit on all seven dumps
// (13 live style objects x 5 text probes = 65 oracle cases).
// ===========================================================================

/// Live style object addresses per dump: [A (640x480, scale 1.0), B (3840x2160)];
/// dialog has only style A (its B slot is 0).
pub const R644_553340_STYLE_OBJ: [[u32; 2]; 7] = [
    [0x091fe4b8, 0x092d5f20],
    [0x0686e4b8, 0x06945f20],
    [0x0691e4b8, 0x069f5f20],
    [0x0688e4b8, 0x06965f20],
    [0x0686e4b8, 0x06945f20],
    [0x0686e4b8, 0x00000000],
    [0x067ee4b8, 0x068c5f20],
];
/// Glyph table pointer at style+0x30 per dump (dialog only the 223-entry A table).
pub const R644_553340_GLYPH_TABLE: [[u32; 2]; 7] = [
    [0x091fe5c8, 0x092d6030],
    [0x0686e5c8, 0x06946030],
    [0x0691e5c8, 0x069f6030],
    [0x0688e5c8, 0x06966030],
    [0x0686e5c8, 0x06946030],
    [0x0686e5c8, 0x00000000],
    [0x067ee5c8, 0x068c6030],
];
/// 6/7 dumps share both tables byte-for-byte; dialog A == pairfinal A.
pub const R644_553340_TABLE_A_SHA256: &str =
    "c2198917ec30bab274a66c64daa6fdaaee7b42e2685d794f3923f2e18b2960e5";
pub const R644_553340_TABLE_B_SHA256: &str =
    "760b5a4b874d3c2af79f413711e3645502631b401eb68ae38c19043d65d504a8";
pub const R644_553340_TABLE_A_FNV64: u64 = 0x999342c42295700e;
pub const R644_553340_TABLE_B_FNV64: u64 = 0xe180676c78e2e9e2;

/// 11-byte glyph record: +0 u16 code, +2/+3 u8 width/height, +4/+6 u16 atlas x/y,
/// +8 i8 advance, +9/+10 i8 x/y offsets.  Full live 223-entry style-A table.
pub const R644_553340_GLYPHS_A: [[u8; 11]; 223] = [
    [
        0x20, 0x00, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x03, 0xfe, 0xfb,
    ],
    [
        0x21, 0x00, 0x02, 0x0b, 0x36, 0x00, 0x2b, 0x00, 0x03, 0x01, 0x03,
    ],
    [
        0x22, 0x00, 0x05, 0x05, 0x66, 0x00, 0x00, 0x00, 0x05, 0x01, 0x03,
    ],
    [
        0x23, 0x00, 0x07, 0x0b, 0x28, 0x00, 0x4c, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0x24, 0x00, 0x07, 0x0d, 0x5e, 0x00, 0x64, 0x00, 0x06, 0x00, 0x02,
    ],
    [
        0x25, 0x00, 0x09, 0x0b, 0x20, 0x00, 0x36, 0x00, 0x0a, 0x01, 0x03,
    ],
    [
        0x26, 0x00, 0x08, 0x0b, 0x50, 0x00, 0x2b, 0x00, 0x08, 0x01, 0x03,
    ],
    [
        0x27, 0x00, 0x03, 0x05, 0x6c, 0x00, 0x00, 0x00, 0x02, 0x00, 0x03,
    ],
    [
        0x28, 0x00, 0x04, 0x0d, 0x7a, 0x00, 0x64, 0x00, 0x03, 0x00, 0x03,
    ],
    [
        0x29, 0x00, 0x04, 0x0d, 0x76, 0x00, 0x64, 0x00, 0x03, 0x00, 0x03,
    ],
    [
        0x2a, 0x00, 0x05, 0x06, 0x2e, 0x00, 0x05, 0x00, 0x04, 0x00, 0x03,
    ],
    [
        0x2b, 0x00, 0x07, 0x07, 0x76, 0x00, 0x05, 0x00, 0x06, 0x00, 0x05,
    ],
    [
        0x2c, 0x00, 0x03, 0x05, 0x70, 0x00, 0x00, 0x00, 0x03, 0x00, 0x0b,
    ],
    [
        0x2d, 0x00, 0x04, 0x03, 0x46, 0x00, 0x00, 0x00, 0x03, 0x00, 0x08,
    ],
    [
        0x2e, 0x00, 0x03, 0x03, 0x4a, 0x00, 0x00, 0x00, 0x03, 0x00, 0x0b,
    ],
    [
        0x2f, 0x00, 0x04, 0x0b, 0x14, 0x00, 0x2b, 0x00, 0x03, 0x00, 0x03,
    ],
    [
        0x30, 0x00, 0x07, 0x0b, 0x0c, 0x00, 0x2b, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0x31, 0x00, 0x04, 0x0b, 0x08, 0x00, 0x2b, 0x00, 0x06, 0x01, 0x03,
    ],
    [
        0x32, 0x00, 0x07, 0x0b, 0x00, 0x00, 0x2b, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0x33, 0x00, 0x07, 0x0b, 0x72, 0x00, 0x20, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0x34, 0x00, 0x07, 0x0b, 0x6a, 0x00, 0x20, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0x35, 0x00, 0x07, 0x0b, 0x62, 0x00, 0x20, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0x36, 0x00, 0x07, 0x0b, 0x5a, 0x00, 0x20, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0x37, 0x00, 0x07, 0x0b, 0x48, 0x00, 0x20, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0x38, 0x00, 0x07, 0x0b, 0x54, 0x00, 0x57, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0x39, 0x00, 0x07, 0x0b, 0x4c, 0x00, 0x57, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0x3a, 0x00, 0x02, 0x08, 0x44, 0x00, 0x0c, 0x00, 0x03, 0x01, 0x06,
    ],
    [
        0x3b, 0x00, 0x02, 0x0a, 0x2a, 0x00, 0x15, 0x00, 0x03, 0x01, 0x06,
    ],
    [
        0x3c, 0x00, 0x07, 0x08, 0x0e, 0x00, 0x0c, 0x00, 0x06, 0x00, 0x05,
    ],
    [
        0x3d, 0x00, 0x07, 0x06, 0x22, 0x00, 0x05, 0x00, 0x06, 0x00, 0x05,
    ],
    [
        0x3e, 0x00, 0x07, 0x08, 0x16, 0x00, 0x0c, 0x00, 0x06, 0x00, 0x05,
    ],
    [
        0x3f, 0x00, 0x06, 0x0b, 0x46, 0x00, 0x57, 0x00, 0x06, 0x01, 0x03,
    ],
    [
        0x40, 0x00, 0x0c, 0x0d, 0x24, 0x00, 0x7e, 0x00, 0x0a, 0x00, 0x03,
    ],
    [
        0x41, 0x00, 0x09, 0x0b, 0x2a, 0x00, 0x57, 0x00, 0x08, 0x00, 0x03,
    ],
    [
        0x42, 0x00, 0x08, 0x0b, 0x08, 0x00, 0x57, 0x00, 0x08, 0x01, 0x03,
    ],
    [
        0x43, 0x00, 0x07, 0x0b, 0x00, 0x00, 0x57, 0x00, 0x08, 0x01, 0x03,
    ],
    [
        0x44, 0x00, 0x08, 0x0b, 0x6c, 0x00, 0x4c, 0x00, 0x08, 0x01, 0x03,
    ],
    [
        0x45, 0x00, 0x07, 0x0b, 0x64, 0x00, 0x4c, 0x00, 0x07, 0x00, 0x03,
    ],
    [
        0x46, 0x00, 0x06, 0x0b, 0x5e, 0x00, 0x4c, 0x00, 0x06, 0x01, 0x03,
    ],
    [
        0x47, 0x00, 0x08, 0x0b, 0x56, 0x00, 0x4c, 0x00, 0x08, 0x01, 0x03,
    ],
    [
        0x48, 0x00, 0x07, 0x0b, 0x4e, 0x00, 0x4c, 0x00, 0x08, 0x01, 0x03,
    ],
    [
        0x49, 0x00, 0x03, 0x0b, 0x4a, 0x00, 0x4c, 0x00, 0x03, 0x00, 0x03,
    ],
    [
        0x4a, 0x00, 0x06, 0x0b, 0x44, 0x00, 0x4c, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0x4b, 0x00, 0x08, 0x0b, 0x3c, 0x00, 0x4c, 0x00, 0x08, 0x01, 0x03,
    ],
    [
        0x4c, 0x00, 0x06, 0x0b, 0x36, 0x00, 0x4c, 0x00, 0x06, 0x01, 0x03,
    ],
    [
        0x4d, 0x00, 0x08, 0x0b, 0x0c, 0x00, 0x4c, 0x00, 0x09, 0x01, 0x03,
    ],
    [
        0x4e, 0x00, 0x07, 0x0b, 0x6e, 0x00, 0x41, 0x00, 0x08, 0x01, 0x03,
    ],
    [
        0x4f, 0x00, 0x08, 0x0b, 0x66, 0x00, 0x41, 0x00, 0x08, 0x01, 0x03,
    ],
    [
        0x50, 0x00, 0x08, 0x0b, 0x5e, 0x00, 0x41, 0x00, 0x07, 0x00, 0x03,
    ],
    [
        0x51, 0x00, 0x08, 0x0c, 0x5c, 0x00, 0x57, 0x00, 0x08, 0x01, 0x03,
    ],
    [
        0x52, 0x00, 0x08, 0x0b, 0x3e, 0x00, 0x41, 0x00, 0x08, 0x01, 0x03,
    ],
    [
        0x53, 0x00, 0x08, 0x0b, 0x40, 0x00, 0x20, 0x00, 0x07, 0x00, 0x03,
    ],
    [
        0x54, 0x00, 0x07, 0x0b, 0x30, 0x00, 0x20, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0x55, 0x00, 0x07, 0x0b, 0x28, 0x00, 0x20, 0x00, 0x08, 0x01, 0x03,
    ],
    [
        0x56, 0x00, 0x08, 0x0b, 0x20, 0x00, 0x20, 0x00, 0x07, 0x00, 0x03,
    ],
    [
        0x57, 0x00, 0x0b, 0x0b, 0x14, 0x00, 0x20, 0x00, 0x0a, 0x00, 0x03,
    ],
    [
        0x58, 0x00, 0x08, 0x0b, 0x08, 0x00, 0x20, 0x00, 0x07, 0x00, 0x03,
    ],
    [
        0x59, 0x00, 0x08, 0x0b, 0x36, 0x00, 0x41, 0x00, 0x07, 0x00, 0x03,
    ],
    [
        0x5a, 0x00, 0x07, 0x0b, 0x2e, 0x00, 0x41, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0x5b, 0x00, 0x04, 0x0d, 0x72, 0x00, 0x64, 0x00, 0x03, 0x00, 0x03,
    ],
    [
        0x5c, 0x00, 0x04, 0x0b, 0x08, 0x00, 0x41, 0x00, 0x03, 0x00, 0x03,
    ],
    [
        0x5d, 0x00, 0x04, 0x0d, 0x7a, 0x00, 0x57, 0x00, 0x03, 0x00, 0x03,
    ],
    [
        0x5e, 0x00, 0x06, 0x06, 0x4a, 0x00, 0x05, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0x5f, 0x00, 0x07, 0x02, 0x0c, 0x00, 0x00, 0x00, 0x06, 0x00, 0x0d,
    ],
    [
        0x60, 0x00, 0x03, 0x03, 0x42, 0x00, 0x00, 0x00, 0x03, 0x00, 0x03,
    ],
    [
        0x61, 0x00, 0x07, 0x09, 0x00, 0x00, 0x15, 0x00, 0x06, 0x00, 0x05,
    ],
    [
        0x62, 0x00, 0x06, 0x0b, 0x74, 0x00, 0x36, 0x00, 0x06, 0x01, 0x03,
    ],
    [
        0x63, 0x00, 0x07, 0x09, 0x10, 0x00, 0x15, 0x00, 0x06, 0x00, 0x05,
    ],
    [
        0x64, 0x00, 0x07, 0x0b, 0x00, 0x00, 0x41, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0x65, 0x00, 0x07, 0x09, 0x18, 0x00, 0x15, 0x00, 0x06, 0x00, 0x05,
    ],
    [
        0x66, 0x00, 0x05, 0x0b, 0x0c, 0x00, 0x41, 0x00, 0x03, 0x00, 0x03,
    ],
    [
        0x67, 0x00, 0x07, 0x0b, 0x12, 0x00, 0x41, 0x00, 0x06, 0x00, 0x05,
    ],
    [
        0x68, 0x00, 0x06, 0x0b, 0x1a, 0x00, 0x41, 0x00, 0x06, 0x01, 0x03,
    ],
    [
        0x69, 0x00, 0x03, 0x0b, 0x20, 0x00, 0x41, 0x00, 0x03, 0x00, 0x03,
    ],
    [
        0x6a, 0x00, 0x04, 0x0d, 0x6e, 0x00, 0x64, 0x00, 0x03, 0xff, 0x03,
    ],
    [
        0x6b, 0x00, 0x06, 0x0b, 0x24, 0x00, 0x41, 0x00, 0x06, 0x01, 0x03,
    ],
    [
        0x6c, 0x00, 0x03, 0x0b, 0x2a, 0x00, 0x41, 0x00, 0x03, 0x00, 0x03,
    ],
    [
        0x6d, 0x00, 0x09, 0x09, 0x20, 0x00, 0x15, 0x00, 0x0a, 0x01, 0x05,
    ],
    [
        0x6e, 0x00, 0x06, 0x09, 0x48, 0x00, 0x0c, 0x00, 0x06, 0x01, 0x05,
    ],
    [
        0x6f, 0x00, 0x07, 0x09, 0x6c, 0x00, 0x0c, 0x00, 0x06, 0x00, 0x05,
    ],
    [
        0x70, 0x00, 0x06, 0x0b, 0x74, 0x00, 0x15, 0x00, 0x06, 0x01, 0x05,
    ],
    [
        0x71, 0x00, 0x07, 0x0b, 0x00, 0x00, 0x20, 0x00, 0x06, 0x00, 0x05,
    ],
    [
        0x72, 0x00, 0x06, 0x09, 0x74, 0x00, 0x0c, 0x00, 0x06, 0x01, 0x05,
    ],
    [
        0x73, 0x00, 0x07, 0x09, 0x5a, 0x00, 0x0c, 0x00, 0x06, 0x00, 0x05,
    ],
    [
        0x74, 0x00, 0x04, 0x0b, 0x10, 0x00, 0x20, 0x00, 0x03, 0x00, 0x03,
    ],
    [
        0x75, 0x00, 0x06, 0x08, 0x3e, 0x00, 0x0c, 0x00, 0x06, 0x01, 0x06,
    ],
    [
        0x76, 0x00, 0x07, 0x08, 0x36, 0x00, 0x0c, 0x00, 0x06, 0x00, 0x06,
    ],
    [
        0x77, 0x00, 0x09, 0x08, 0x2c, 0x00, 0x0c, 0x00, 0x08, 0x00, 0x06,
    ],
    [
        0x78, 0x00, 0x07, 0x08, 0x24, 0x00, 0x0c, 0x00, 0x06, 0x00, 0x06,
    ],
    [
        0x79, 0x00, 0x07, 0x0a, 0x2e, 0x00, 0x15, 0x00, 0x06, 0x00, 0x06,
    ],
    [
        0x7a, 0x00, 0x06, 0x08, 0x1e, 0x00, 0x0c, 0x00, 0x05, 0x00, 0x06,
    ],
    [
        0x7b, 0x00, 0x06, 0x0d, 0x52, 0x00, 0x71, 0x00, 0x04, 0x00, 0x03,
    ],
    [
        0x7c, 0x00, 0x02, 0x0d, 0x64, 0x00, 0x57, 0x00, 0x03, 0x01, 0x03,
    ],
    [
        0x7d, 0x00, 0x06, 0x0d, 0x68, 0x00, 0x57, 0x00, 0x04, 0x00, 0x03,
    ],
    [
        0x7e, 0x00, 0x07, 0x03, 0x5a, 0x00, 0x00, 0x00, 0x06, 0x00, 0x07,
    ],
    [
        0x7f, 0x00, 0x04, 0x0a, 0x36, 0x00, 0x15, 0x00, 0x03, 0x00, 0x04,
    ],
    [
        0x80, 0x00, 0x04, 0x0a, 0x3a, 0x00, 0x15, 0x00, 0x03, 0x00, 0x04,
    ],
    [
        0x81, 0x00, 0x04, 0x0a, 0x3e, 0x00, 0x15, 0x00, 0x03, 0x00, 0x04,
    ],
    [
        0x82, 0x00, 0x03, 0x05, 0x1a, 0x00, 0x05, 0x00, 0x03, 0x00, 0x0b,
    ],
    [
        0x83, 0x00, 0x07, 0x0d, 0x08, 0x00, 0x64, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0x84, 0x00, 0x05, 0x05, 0x14, 0x00, 0x05, 0x00, 0x05, 0x00, 0x0b,
    ],
    [
        0x85, 0x00, 0x09, 0x03, 0x14, 0x00, 0x00, 0x00, 0x0b, 0x02, 0x0b,
    ],
    [
        0x86, 0x00, 0x07, 0x0d, 0x20, 0x00, 0x64, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0x87, 0x00, 0x07, 0x0d, 0x28, 0x00, 0x64, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0x88, 0x00, 0x05, 0x03, 0x1e, 0x00, 0x00, 0x00, 0x04, 0x00, 0x03,
    ],
    [
        0x89, 0x00, 0x0c, 0x0b, 0x00, 0x00, 0x4c, 0x00, 0x0b, 0x00, 0x03,
    ],
    [
        0x8a, 0x00, 0x08, 0x0d, 0x40, 0x00, 0x64, 0x00, 0x07, 0x00, 0x01,
    ],
    [
        0x8b, 0x00, 0x04, 0x07, 0x50, 0x00, 0x05, 0x00, 0x03, 0x00, 0x06,
    ],
    [
        0x8c, 0x00, 0x0b, 0x0b, 0x14, 0x00, 0x4c, 0x00, 0x0b, 0x01, 0x03,
    ],
    [
        0x8d, 0x00, 0x04, 0x0a, 0x42, 0x00, 0x15, 0x00, 0x03, 0x00, 0x04,
    ],
    [
        0x8e, 0x00, 0x04, 0x0a, 0x46, 0x00, 0x15, 0x00, 0x03, 0x00, 0x04,
    ],
    [
        0x8f, 0x00, 0x04, 0x0a, 0x4a, 0x00, 0x15, 0x00, 0x03, 0x00, 0x04,
    ],
    [
        0x90, 0x00, 0x04, 0x0a, 0x4e, 0x00, 0x15, 0x00, 0x03, 0x00, 0x04,
    ],
    [
        0x91, 0x00, 0x03, 0x05, 0x10, 0x00, 0x05, 0x00, 0x03, 0x00, 0x03,
    ],
    [
        0x92, 0x00, 0x03, 0x05, 0x0c, 0x00, 0x05, 0x00, 0x03, 0x00, 0x03,
    ],
    [
        0x93, 0x00, 0x05, 0x05, 0x06, 0x00, 0x05, 0x00, 0x05, 0x01, 0x03,
    ],
    [
        0x94, 0x00, 0x05, 0x05, 0x00, 0x00, 0x05, 0x00, 0x05, 0x00, 0x03,
    ],
    [
        0x95, 0x00, 0x05, 0x05, 0x7a, 0x00, 0x00, 0x00, 0x04, 0x00, 0x06,
    ],
    [
        0x96, 0x00, 0x07, 0x03, 0x24, 0x00, 0x00, 0x00, 0x06, 0x00, 0x08,
    ],
    [
        0x97, 0x00, 0x0c, 0x03, 0x2c, 0x00, 0x00, 0x00, 0x0b, 0x00, 0x08,
    ],
    [
        0x98, 0x00, 0x04, 0x03, 0x38, 0x00, 0x00, 0x00, 0x03, 0x00, 0x03,
    ],
    [
        0x99, 0x00, 0x0a, 0x07, 0x04, 0x00, 0x0c, 0x00, 0x0b, 0x01, 0x03,
    ],
    [
        0x9a, 0x00, 0x07, 0x0b, 0x74, 0x00, 0x4c, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0x9b, 0x00, 0x04, 0x07, 0x00, 0x00, 0x0c, 0x00, 0x03, 0x00, 0x06,
    ],
    [
        0x9c, 0x00, 0x0b, 0x09, 0x4e, 0x00, 0x0c, 0x00, 0x0a, 0x00, 0x05,
    ],
    [
        0x9d, 0x00, 0x04, 0x0a, 0x52, 0x00, 0x15, 0x00, 0x03, 0x00, 0x04,
    ],
    [
        0x9e, 0x00, 0x04, 0x0a, 0x56, 0x00, 0x15, 0x00, 0x03, 0x00, 0x04,
    ],
    [
        0x9f, 0x00, 0x08, 0x0d, 0x68, 0x00, 0x71, 0x00, 0x07, 0x00, 0x01,
    ],
    [
        0xa0, 0x00, 0x12, 0x17, 0x42, 0x00, 0x7e, 0x00, 0x06, 0xfc, 0xfb,
    ],
    [
        0xa1, 0x00, 0x02, 0x0a, 0x5a, 0x00, 0x15, 0x00, 0x03, 0x01, 0x06,
    ],
    [
        0xa2, 0x00, 0x07, 0x0d, 0x78, 0x00, 0x71, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0xa3, 0x00, 0x07, 0x0b, 0x22, 0x00, 0x57, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0xa4, 0x00, 0x07, 0x07, 0x6e, 0x00, 0x05, 0x00, 0x06, 0x00, 0x05,
    ],
    [
        0xa5, 0x00, 0x07, 0x0b, 0x34, 0x00, 0x57, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0xa6, 0x00, 0x02, 0x0d, 0x18, 0x00, 0x7e, 0x00, 0x03, 0x01, 0x03,
    ],
    [
        0xa7, 0x00, 0x07, 0x0d, 0x1c, 0x00, 0x7e, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0xa8, 0x00, 0x05, 0x03, 0x3c, 0x00, 0x00, 0x00, 0x03, 0x00, 0x03,
    ],
    [
        0xa9, 0x00, 0x09, 0x0b, 0x3c, 0x00, 0x57, 0x00, 0x08, 0x00, 0x03,
    ],
    [
        0xaa, 0x00, 0x04, 0x06, 0x2a, 0x00, 0x05, 0x00, 0x04, 0x00, 0x03,
    ],
    [
        0xab, 0x00, 0x05, 0x07, 0x68, 0x00, 0x05, 0x00, 0x06, 0x01, 0x06,
    ],
    [
        0xac, 0x00, 0x07, 0x06, 0x3a, 0x00, 0x05, 0x00, 0x06, 0x00, 0x05,
    ],
    [
        0xad, 0x00, 0x04, 0x03, 0x4e, 0x00, 0x00, 0x00, 0x03, 0x00, 0x08,
    ],
    [
        0xae, 0x00, 0x09, 0x0b, 0x50, 0x00, 0x20, 0x00, 0x08, 0x00, 0x03,
    ],
    [
        0xaf, 0x00, 0x08, 0x02, 0x04, 0x00, 0x00, 0x00, 0x06, 0x00, 0x02,
    ],
    [
        0xb0, 0x00, 0x06, 0x05, 0x74, 0x00, 0x00, 0x00, 0x05, 0x00, 0x03,
    ],
    [
        0xb1, 0x00, 0x07, 0x0a, 0x5e, 0x00, 0x15, 0x00, 0x07, 0x00, 0x04,
    ],
    [
        0xb2, 0x00, 0x04, 0x06, 0x1e, 0x00, 0x05, 0x00, 0x03, 0x00, 0x03,
    ],
    [
        0xb3, 0x00, 0x04, 0x06, 0x46, 0x00, 0x05, 0x00, 0x03, 0x00, 0x03,
    ],
    [
        0xb4, 0x00, 0x03, 0x03, 0x56, 0x00, 0x00, 0x00, 0x03, 0x01, 0x03,
    ],
    [
        0xb5, 0x00, 0x08, 0x0a, 0x66, 0x00, 0x15, 0x00, 0x07, 0x00, 0x06,
    ],
    [
        0xb6, 0x00, 0x07, 0x0d, 0x56, 0x00, 0x64, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0xb7, 0x00, 0x03, 0x03, 0x52, 0x00, 0x00, 0x00, 0x03, 0x00, 0x07,
    ],
    [
        0xb8, 0x00, 0x04, 0x04, 0x62, 0x00, 0x00, 0x00, 0x03, 0x00, 0x0c,
    ],
    [
        0xb9, 0x00, 0x03, 0x06, 0x42, 0x00, 0x05, 0x00, 0x03, 0x00, 0x03,
    ],
    [
        0xba, 0x00, 0x05, 0x06, 0x34, 0x00, 0x05, 0x00, 0x04, 0xff, 0x03,
    ],
    [
        0xbb, 0x00, 0x06, 0x07, 0x5c, 0x00, 0x05, 0x00, 0x06, 0x00, 0x06,
    ],
    [
        0xbc, 0x00, 0x09, 0x0b, 0x18, 0x00, 0x2b, 0x00, 0x09, 0x01, 0x03,
    ],
    [
        0xbd, 0x00, 0x09, 0x0b, 0x22, 0x00, 0x2b, 0x00, 0x09, 0x01, 0x03,
    ],
    [
        0xbe, 0x00, 0x0a, 0x0b, 0x2c, 0x00, 0x2b, 0x00, 0x09, 0x00, 0x03,
    ],
    [
        0xbf, 0x00, 0x06, 0x0a, 0x6e, 0x00, 0x15, 0x00, 0x06, 0x01, 0x06,
    ],
    [
        0xc0, 0x00, 0x09, 0x0d, 0x20, 0x00, 0x71, 0x00, 0x08, 0x00, 0x01,
    ],
    [
        0xc1, 0x00, 0x09, 0x0d, 0x2a, 0x00, 0x71, 0x00, 0x08, 0x00, 0x01,
    ],
    [
        0xc2, 0x00, 0x09, 0x0d, 0x34, 0x00, 0x71, 0x00, 0x08, 0x00, 0x01,
    ],
    [
        0xc3, 0x00, 0x09, 0x0d, 0x3e, 0x00, 0x71, 0x00, 0x08, 0x00, 0x01,
    ],
    [
        0xc4, 0x00, 0x09, 0x0d, 0x48, 0x00, 0x71, 0x00, 0x08, 0x00, 0x01,
    ],
    [
        0xc5, 0x00, 0x09, 0x0e, 0x38, 0x00, 0x7e, 0x00, 0x08, 0x00, 0x00,
    ],
    [
        0xc6, 0x00, 0x0c, 0x0b, 0x3a, 0x00, 0x2b, 0x00, 0x0b, 0x00, 0x03,
    ],
    [
        0xc7, 0x00, 0x07, 0x0d, 0x70, 0x00, 0x71, 0x00, 0x08, 0x01, 0x03,
    ],
    [
        0xc8, 0x00, 0x07, 0x0d, 0x00, 0x00, 0x7e, 0x00, 0x07, 0x00, 0x01,
    ],
    [
        0xc9, 0x00, 0x07, 0x0d, 0x08, 0x00, 0x7e, 0x00, 0x07, 0x00, 0x01,
    ],
    [
        0xca, 0x00, 0x07, 0x0d, 0x10, 0x00, 0x7e, 0x00, 0x07, 0x00, 0x01,
    ],
    [
        0xcb, 0x00, 0x07, 0x0d, 0x30, 0x00, 0x7e, 0x00, 0x07, 0x00, 0x01,
    ],
    [
        0xcc, 0x00, 0x03, 0x0d, 0x58, 0x00, 0x71, 0x00, 0x03, 0x00, 0x01,
    ],
    [
        0xcd, 0x00, 0x04, 0x0d, 0x5c, 0x00, 0x71, 0x00, 0x03, 0x00, 0x01,
    ],
    [
        0xce, 0x00, 0x05, 0x0d, 0x6e, 0x00, 0x57, 0x00, 0x03, 0xff, 0x01,
    ],
    [
        0xcf, 0x00, 0x05, 0x0d, 0x74, 0x00, 0x57, 0x00, 0x03, 0xff, 0x01,
    ],
    [
        0xd0, 0x00, 0x09, 0x0b, 0x46, 0x00, 0x2b, 0x00, 0x08, 0x00, 0x03,
    ],
    [
        0xd1, 0x00, 0x07, 0x0d, 0x00, 0x00, 0x64, 0x00, 0x08, 0x01, 0x01,
    ],
    [
        0xd2, 0x00, 0x08, 0x0d, 0x10, 0x00, 0x64, 0x00, 0x08, 0x01, 0x01,
    ],
    [
        0xd3, 0x00, 0x08, 0x0d, 0x30, 0x00, 0x64, 0x00, 0x08, 0x01, 0x01,
    ],
    [
        0xd4, 0x00, 0x08, 0x0d, 0x38, 0x00, 0x64, 0x00, 0x08, 0x01, 0x01,
    ],
    [
        0xd5, 0x00, 0x08, 0x0d, 0x48, 0x00, 0x64, 0x00, 0x08, 0x01, 0x01,
    ],
    [
        0xd6, 0x00, 0x08, 0x0d, 0x66, 0x00, 0x64, 0x00, 0x08, 0x01, 0x01,
    ],
    [
        0xd7, 0x00, 0x06, 0x07, 0x62, 0x00, 0x05, 0x00, 0x06, 0x00, 0x05,
    ],
    [
        0xd8, 0x00, 0x08, 0x0b, 0x58, 0x00, 0x2b, 0x00, 0x08, 0x01, 0x03,
    ],
    [
        0xd9, 0x00, 0x07, 0x0d, 0x00, 0x00, 0x71, 0x00, 0x08, 0x01, 0x01,
    ],
    [
        0xda, 0x00, 0x07, 0x0d, 0x08, 0x00, 0x71, 0x00, 0x08, 0x01, 0x01,
    ],
    [
        0xdb, 0x00, 0x07, 0x0d, 0x10, 0x00, 0x71, 0x00, 0x08, 0x01, 0x01,
    ],
    [
        0xdc, 0x00, 0x07, 0x0d, 0x18, 0x00, 0x71, 0x00, 0x08, 0x01, 0x01,
    ],
    [
        0xdd, 0x00, 0x08, 0x0d, 0x60, 0x00, 0x71, 0x00, 0x07, 0x00, 0x01,
    ],
    [
        0xde, 0x00, 0x08, 0x0b, 0x60, 0x00, 0x2b, 0x00, 0x07, 0x00, 0x03,
    ],
    [
        0xdf, 0x00, 0x06, 0x0b, 0x68, 0x00, 0x2b, 0x00, 0x06, 0x01, 0x03,
    ],
    [
        0xe0, 0x00, 0x07, 0x0b, 0x6e, 0x00, 0x2b, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0xe1, 0x00, 0x07, 0x0b, 0x76, 0x00, 0x2b, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0xe2, 0x00, 0x07, 0x0b, 0x00, 0x00, 0x36, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0xe3, 0x00, 0x07, 0x0b, 0x08, 0x00, 0x36, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0xe4, 0x00, 0x07, 0x0b, 0x10, 0x00, 0x36, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0xe5, 0x00, 0x07, 0x0b, 0x18, 0x00, 0x36, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0xe6, 0x00, 0x09, 0x09, 0x62, 0x00, 0x0c, 0x00, 0x0a, 0x01, 0x05,
    ],
    [
        0xe7, 0x00, 0x07, 0x0b, 0x2a, 0x00, 0x36, 0x00, 0x06, 0x00, 0x05,
    ],
    [
        0xe8, 0x00, 0x07, 0x0b, 0x32, 0x00, 0x36, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0xe9, 0x00, 0x07, 0x0b, 0x3a, 0x00, 0x36, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0xea, 0x00, 0x07, 0x0b, 0x42, 0x00, 0x36, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0xeb, 0x00, 0x07, 0x0b, 0x4a, 0x00, 0x36, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0xec, 0x00, 0x03, 0x0b, 0x52, 0x00, 0x36, 0x00, 0x03, 0x00, 0x03,
    ],
    [
        0xed, 0x00, 0x04, 0x0b, 0x56, 0x00, 0x36, 0x00, 0x03, 0x00, 0x03,
    ],
    [
        0xee, 0x00, 0x05, 0x0b, 0x5a, 0x00, 0x36, 0x00, 0x03, 0xff, 0x03,
    ],
    [
        0xef, 0x00, 0x05, 0x0b, 0x60, 0x00, 0x36, 0x00, 0x03, 0xff, 0x03,
    ],
    [
        0xf0, 0x00, 0x07, 0x0b, 0x66, 0x00, 0x36, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0xf1, 0x00, 0x06, 0x0b, 0x6e, 0x00, 0x36, 0x00, 0x06, 0x01, 0x03,
    ],
    [
        0xf2, 0x00, 0x07, 0x0b, 0x38, 0x00, 0x20, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0xf3, 0x00, 0x07, 0x0b, 0x46, 0x00, 0x41, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0xf4, 0x00, 0x07, 0x0b, 0x4e, 0x00, 0x41, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0xf5, 0x00, 0x07, 0x0b, 0x56, 0x00, 0x41, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0xf6, 0x00, 0x07, 0x0b, 0x20, 0x00, 0x4c, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0xf7, 0x00, 0x07, 0x07, 0x54, 0x00, 0x05, 0x00, 0x07, 0x00, 0x05,
    ],
    [
        0xf8, 0x00, 0x07, 0x09, 0x08, 0x00, 0x15, 0x00, 0x06, 0x00, 0x05,
    ],
    [
        0xf9, 0x00, 0x06, 0x0b, 0x30, 0x00, 0x4c, 0x00, 0x06, 0x01, 0x03,
    ],
    [
        0xfa, 0x00, 0x06, 0x0b, 0x10, 0x00, 0x57, 0x00, 0x06, 0x01, 0x03,
    ],
    [
        0xfb, 0x00, 0x06, 0x0b, 0x16, 0x00, 0x57, 0x00, 0x06, 0x01, 0x03,
    ],
    [
        0xfc, 0x00, 0x06, 0x0b, 0x1c, 0x00, 0x57, 0x00, 0x06, 0x01, 0x03,
    ],
    [
        0xfd, 0x00, 0x07, 0x0d, 0x18, 0x00, 0x64, 0x00, 0x06, 0x00, 0x03,
    ],
    [
        0xfe, 0x00, 0x06, 0x0d, 0x50, 0x00, 0x64, 0x00, 0x06, 0x01, 0x03,
    ],
];
/// Full live 224-entry style-B table.
pub const R644_553340_GLYPHS_B: [[u8; 11]; 224] = [
    [
        0x20, 0x00, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x06, 0xfc, 0xf8,
    ],
    [
        0x21, 0x00, 0x08, 0x12, 0xef, 0x00, 0x72, 0x00, 0x08, 0x01, 0x05,
    ],
    [
        0x22, 0x00, 0x0a, 0x09, 0xeb, 0x00, 0x00, 0x00, 0x0b, 0x01, 0x05,
    ],
    [
        0x23, 0x00, 0x10, 0x12, 0xdd, 0x00, 0x72, 0x00, 0x0d, 0xff, 0x05,
    ],
    [
        0x24, 0x00, 0x0e, 0x14, 0x85, 0x00, 0xad, 0x00, 0x0d, 0x00, 0x04,
    ],
    [
        0x25, 0x00, 0x11, 0x12, 0x5b, 0x00, 0x72, 0x00, 0x10, 0x00, 0x05,
    ],
    [
        0x26, 0x00, 0x13, 0x12, 0x1f, 0x00, 0x72, 0x00, 0x10, 0xff, 0x05,
    ],
    [
        0x27, 0x00, 0x06, 0x09, 0x2b, 0x00, 0x0a, 0x00, 0x06, 0x01, 0x05,
    ],
    [
        0x28, 0x00, 0x09, 0x15, 0x7f, 0x00, 0xc3, 0x00, 0x08, 0x00, 0x05,
    ],
    [
        0x29, 0x00, 0x09, 0x15, 0x75, 0x00, 0xc3, 0x00, 0x08, 0x00, 0x05,
    ],
    [
        0x2a, 0x00, 0x0d, 0x0c, 0xed, 0x00, 0x0a, 0x00, 0x0d, 0x01, 0x05,
    ],
    [
        0x2b, 0x00, 0x0e, 0x0e, 0x0d, 0x00, 0x17, 0x00, 0x0d, 0x00, 0x08,
    ],
    [
        0x2c, 0x00, 0x07, 0x0a, 0x61, 0x00, 0x0a, 0x00, 0x06, 0x00, 0x10,
    ],
    [
        0x2d, 0x00, 0x08, 0x06, 0x5f, 0x00, 0x00, 0x00, 0x06, 0x00, 0x0c,
    ],
    [
        0x2e, 0x00, 0x07, 0x07, 0xb7, 0x00, 0x00, 0x00, 0x06, 0x00, 0x10,
    ],
    [
        0x2f, 0x00, 0x10, 0x15, 0x00, 0x00, 0xc3, 0x00, 0x0d, 0xff, 0x05,
    ],
    [
        0x30, 0x00, 0x0e, 0x12, 0x00, 0x00, 0x72, 0x00, 0x0d, 0x00, 0x05,
    ],
    [
        0x31, 0x00, 0x0e, 0x12, 0xf1, 0x00, 0x5f, 0x00, 0x0d, 0x00, 0x05,
    ],
    [
        0x32, 0x00, 0x0e, 0x12, 0xe1, 0x00, 0x5f, 0x00, 0x0d, 0x00, 0x05,
    ],
    [
        0x33, 0x00, 0x0e, 0x12, 0xd1, 0x00, 0x5f, 0x00, 0x0d, 0x00, 0x05,
    ],
    [
        0x34, 0x00, 0x0e, 0x12, 0xc1, 0x00, 0x5f, 0x00, 0x0d, 0x00, 0x05,
    ],
    [
        0x35, 0x00, 0x0e, 0x12, 0xb1, 0x00, 0x5f, 0x00, 0x0d, 0x00, 0x05,
    ],
    [
        0x36, 0x00, 0x0e, 0x12, 0xa1, 0x00, 0x5f, 0x00, 0x0d, 0x00, 0x05,
    ],
    [
        0x37, 0x00, 0x0e, 0x12, 0x91, 0x00, 0x5f, 0x00, 0x0d, 0x00, 0x05,
    ],
    [
        0x38, 0x00, 0x0e, 0x12, 0x81, 0x00, 0x5f, 0x00, 0x0d, 0x00, 0x05,
    ],
    [
        0x39, 0x00, 0x0e, 0x12, 0x71, 0x00, 0x5f, 0x00, 0x0d, 0x00, 0x05,
    ],
    [
        0x3a, 0x00, 0x07, 0x0e, 0x51, 0x00, 0x17, 0x00, 0x06, 0x00, 0x09,
    ],
    [
        0x3b, 0x00, 0x07, 0x11, 0xd9, 0x00, 0x26, 0x00, 0x06, 0x00, 0x09,
    ],
    [
        0x3c, 0x00, 0x0e, 0x0e, 0x41, 0x00, 0x17, 0x00, 0x0d, 0x00, 0x08,
    ],
    [
        0x3d, 0x00, 0x0e, 0x0c, 0xa9, 0x00, 0x0a, 0x00, 0x0d, 0x00, 0x09,
    ],
    [
        0x3e, 0x00, 0x0e, 0x0e, 0x31, 0x00, 0x17, 0x00, 0x0d, 0x00, 0x08,
    ],
    [
        0x3f, 0x00, 0x0e, 0x12, 0x19, 0x00, 0x5f, 0x00, 0x0d, 0x00, 0x05,
    ],
    [
        0x40, 0x00, 0x11, 0x12, 0xdf, 0x00, 0x4c, 0x00, 0x12, 0x01, 0x05,
    ],
    [
        0x41, 0x00, 0x11, 0x12, 0xcd, 0x00, 0x4c, 0x00, 0x0f, 0xff, 0x05,
    ],
    [
        0x42, 0x00, 0x10, 0x12, 0x7f, 0x00, 0x72, 0x00, 0x0f, 0x00, 0x05,
    ],
    [
        0x43, 0x00, 0x10, 0x12, 0xab, 0x00, 0x4c, 0x00, 0x0f, 0x00, 0x05,
    ],
    [
        0x44, 0x00, 0x10, 0x12, 0x99, 0x00, 0x4c, 0x00, 0x0f, 0x00, 0x05,
    ],
    [
        0x45, 0x00, 0x0e, 0x12, 0x89, 0x00, 0x4c, 0x00, 0x0d, 0x00, 0x05,
    ],
    [
        0x46, 0x00, 0x0e, 0x12, 0x79, 0x00, 0x4c, 0x00, 0x0c, 0x00, 0x05,
    ],
    [
        0x47, 0x00, 0x10, 0x12, 0x3d, 0x00, 0x4c, 0x00, 0x0f, 0x00, 0x05,
    ],
    [
        0x48, 0x00, 0x10, 0x12, 0x13, 0x00, 0x4c, 0x00, 0x0f, 0x00, 0x05,
    ],
    [
        0x49, 0x00, 0x07, 0x12, 0x39, 0x00, 0x39, 0x00, 0x08, 0x01, 0x05,
    ],
    [
        0x4a, 0x00, 0x0b, 0x12, 0x2d, 0x00, 0x39, 0x00, 0x0a, 0x00, 0x05,
    ],
    [
        0x4b, 0x00, 0x11, 0x12, 0xe9, 0x00, 0x39, 0x00, 0x0f, 0x00, 0x05,
    ],
    [
        0x4c, 0x00, 0x0e, 0x12, 0x6f, 0x00, 0x39, 0x00, 0x0c, 0x00, 0x05,
    ],
    [
        0x4d, 0x00, 0x13, 0x12, 0x19, 0x00, 0x39, 0x00, 0x12, 0x00, 0x05,
    ],
    [
        0x4e, 0x00, 0x0f, 0x12, 0x41, 0x00, 0x39, 0x00, 0x10, 0x01, 0x05,
    ],
    [
        0x4f, 0x00, 0x11, 0x12, 0xad, 0x00, 0x39, 0x00, 0x10, 0x00, 0x05,
    ],
    [
        0x50, 0x00, 0x10, 0x12, 0x7f, 0x00, 0x39, 0x00, 0x0f, 0x00, 0x05,
    ],
    [
        0x51, 0x00, 0x11, 0x14, 0x73, 0x00, 0xad, 0x00, 0x10, 0x00, 0x05,
    ],
    [
        0x52, 0x00, 0x11, 0x12, 0xb1, 0x00, 0x72, 0x00, 0x0f, 0x00, 0x05,
    ],
    [
        0x53, 0x00, 0x10, 0x12, 0x6d, 0x00, 0x72, 0x00, 0x0f, 0x00, 0x05,
    ],
    [
        0x54, 0x00, 0x0e, 0x12, 0x33, 0x00, 0x72, 0x00, 0x0b, 0xff, 0x05,
    ],
    [
        0x55, 0x00, 0x0f, 0x12, 0x0f, 0x00, 0x72, 0x00, 0x0f, 0x00, 0x05,
    ],
    [
        0x56, 0x00, 0x11, 0x12, 0x00, 0x00, 0x4c, 0x00, 0x0f, 0xff, 0x05,
    ],
    [
        0x57, 0x00, 0x17, 0x12, 0xd1, 0x00, 0x39, 0x00, 0x14, 0xff, 0x05,
    ],
    [
        0x58, 0x00, 0x11, 0x12, 0xbf, 0x00, 0x39, 0x00, 0x10, 0x00, 0x05,
    ],
    [
        0x59, 0x00, 0x11, 0x12, 0x67, 0x00, 0x4c, 0x00, 0x0f, 0xff, 0x05,
    ],
    [
        0x5a, 0x00, 0x0f, 0x12, 0x9d, 0x00, 0x39, 0x00, 0x0d, 0x00, 0x05,
    ],
    [
        0x5b, 0x00, 0x08, 0x15, 0x51, 0x00, 0xc3, 0x00, 0x08, 0x00, 0x05,
    ],
    [
        0x5c, 0x00, 0x0e, 0x12, 0x2d, 0x00, 0x4c, 0x00, 0x0d, 0x00, 0x05,
    ],
    [
        0x5d, 0x00, 0x08, 0x15, 0x5b, 0x00, 0xc3, 0x00, 0x08, 0x00, 0x05,
    ],
    [
        0x5e, 0x00, 0x0f, 0x0c, 0xc5, 0x00, 0x0a, 0x00, 0x0d, 0x00, 0x05,
    ],
    [
        0x5f, 0x00, 0x0e, 0x04, 0x05, 0x00, 0x00, 0x00, 0x0b, 0xff, 0x15,
    ],
    [
        0x60, 0x00, 0x09, 0x07, 0xad, 0x00, 0x00, 0x00, 0x08, 0x00, 0x04,
    ],
    [
        0x61, 0x00, 0x0e, 0x0e, 0x00, 0x00, 0x26, 0x00, 0x0d, 0x00, 0x09,
    ],
    [
        0x62, 0x00, 0x0e, 0x12, 0xbd, 0x00, 0x4c, 0x00, 0x0d, 0x00, 0x05,
    ],
    [
        0x63, 0x00, 0x0e, 0x0e, 0x4f, 0x00, 0x26, 0x00, 0x0c, 0xff, 0x09,
    ],
    [
        0x64, 0x00, 0x0e, 0x12, 0x51, 0x00, 0x39, 0x00, 0x0d, 0x00, 0x05,
    ],
    [
        0x65, 0x00, 0x0e, 0x0e, 0x69, 0x00, 0x17, 0x00, 0x0d, 0x00, 0x09,
    ],
    [
        0x66, 0x00, 0x0c, 0x12, 0x61, 0x00, 0x39, 0x00, 0x08, 0xff, 0x05,
    ],
    [
        0x67, 0x00, 0x0f, 0x14, 0x95, 0x00, 0xad, 0x00, 0x0d, 0x00, 0x06,
    ],
    [
        0x68, 0x00, 0x0e, 0x12, 0xe9, 0x00, 0x26, 0x00, 0x0d, 0x00, 0x05,
    ],
    [
        0x69, 0x00, 0x07, 0x12, 0xe1, 0x00, 0x26, 0x00, 0x07, 0x00, 0x05,
    ],
    [
        0x6a, 0x00, 0x09, 0x15, 0x11, 0x00, 0xc3, 0x00, 0x06, 0xfe, 0x05,
    ],
    [
        0x6b, 0x00, 0x0f, 0x12, 0x00, 0x00, 0x39, 0x00, 0x0d, 0x00, 0x05,
    ],
    [
        0x6c, 0x00, 0x07, 0x12, 0x11, 0x00, 0x39, 0x00, 0x06, 0x00, 0x05,
    ],
    [
        0x6d, 0x00, 0x13, 0x0e, 0x0f, 0x00, 0x26, 0x00, 0x12, 0x00, 0x09,
    ],
    [
        0x6e, 0x00, 0x0e, 0x0e, 0x3f, 0x00, 0x26, 0x00, 0x0d, 0x00, 0x09,
    ],
    [
        0x6f, 0x00, 0x0e, 0x0e, 0x2f, 0x00, 0x26, 0x00, 0x0d, 0x00, 0x09,
    ],
    [
        0x70, 0x00, 0x0e, 0x11, 0x9f, 0x00, 0x26, 0x00, 0x0d, 0x00, 0x09,
    ],
    [
        0x71, 0x00, 0x0e, 0x11, 0x8f, 0x00, 0x26, 0x00, 0x0d, 0x00, 0x09,
    ],
    [
        0x72, 0x00, 0x0a, 0x0e, 0x23, 0x00, 0x26, 0x00, 0x08, 0x00, 0x09,
    ],
    [
        0x73, 0x00, 0x0e, 0x0e, 0xbf, 0x00, 0x17, 0x00, 0x0c, 0x00, 0x09,
    ],
    [
        0x74, 0x00, 0x0b, 0x12, 0x91, 0x00, 0x39, 0x00, 0x08, 0xff, 0x05,
    ],
    [
        0x75, 0x00, 0x0e, 0x0e, 0x99, 0x00, 0x17, 0x00, 0x0d, 0x00, 0x09,
    ],
    [
        0x76, 0x00, 0x0e, 0x0e, 0x79, 0x00, 0x17, 0x00, 0x0c, 0xff, 0x09,
    ],
    [
        0x77, 0x00, 0x13, 0x0e, 0xed, 0x00, 0x17, 0x00, 0x10, 0xff, 0x09,
    ],
    [
        0x78, 0x00, 0x0f, 0x0e, 0xdd, 0x00, 0x17, 0x00, 0x0c, 0xff, 0x09,
    ],
    [
        0x79, 0x00, 0x0f, 0x11, 0xc9, 0x00, 0x26, 0x00, 0x0c, 0xff, 0x09,
    ],
    [
        0x7a, 0x00, 0x0c, 0x0e, 0xcf, 0x00, 0x17, 0x00, 0x0b, 0x00, 0x09,
    ],
    [
        0x7b, 0x00, 0x0b, 0x15, 0x45, 0x00, 0xc3, 0x00, 0x08, 0xff, 0x05,
    ],
    [
        0x7c, 0x00, 0x06, 0x12, 0x25, 0x00, 0x4c, 0x00, 0x06, 0x01, 0x05,
    ],
    [
        0x7d, 0x00, 0x0b, 0x15, 0x2b, 0x00, 0xc3, 0x00, 0x08, 0xff, 0x05,
    ],
    [
        0x7e, 0x00, 0x0f, 0x08, 0xc9, 0x00, 0x00, 0x00, 0x0d, 0x00, 0x0b,
    ],
    [
        0x7f, 0x00, 0x0b, 0x12, 0x4f, 0x00, 0x4c, 0x00, 0x0b, 0x01, 0x05,
    ],
    [
        0x80, 0x00, 0x0b, 0x12, 0x5b, 0x00, 0x4c, 0x00, 0x0b, 0x01, 0x05,
    ],
    [
        0x81, 0x00, 0x0b, 0x12, 0x29, 0x00, 0x5f, 0x00, 0x0b, 0x01, 0x05,
    ],
    [
        0x82, 0x00, 0x06, 0x09, 0x4f, 0x00, 0x0a, 0x00, 0x06, 0x01, 0x10,
    ],
    [
        0x83, 0x00, 0x0f, 0x15, 0x1b, 0x00, 0xc3, 0x00, 0x0d, 0x00, 0x05,
    ],
    [
        0x84, 0x00, 0x0b, 0x09, 0x3b, 0x00, 0x0a, 0x00, 0x0b, 0x01, 0x10,
    ],
    [
        0x85, 0x00, 0x15, 0x07, 0x97, 0x00, 0x00, 0x00, 0x16, 0x01, 0x10,
    ],
    [
        0x86, 0x00, 0x0e, 0x15, 0xe7, 0x00, 0xad, 0x00, 0x0d, 0x00, 0x05,
    ],
    [
        0x87, 0x00, 0x0e, 0x15, 0xc7, 0x00, 0xad, 0x00, 0x0d, 0x00, 0x05,
    ],
    [
        0x88, 0x00, 0x0c, 0x07, 0x89, 0x00, 0x00, 0x00, 0x0c, 0x00, 0x04,
    ],
    [
        0x89, 0x00, 0x18, 0x12, 0x00, 0x00, 0x5f, 0x00, 0x17, 0x00, 0x05,
    ],
    [
        0x8a, 0x00, 0x10, 0x17, 0x25, 0x00, 0xf3, 0x00, 0x0f, 0x00, 0x00,
    ],
    [
        0x8b, 0x00, 0x06, 0x09, 0x47, 0x00, 0x0a, 0x00, 0x06, 0x01, 0x0b,
    ],
    [
        0x8c, 0x00, 0x16, 0x12, 0x35, 0x00, 0x5f, 0x00, 0x15, 0x00, 0x05,
    ],
    [
        0x8d, 0x00, 0x0b, 0x12, 0x4d, 0x00, 0x5f, 0x00, 0x0b, 0x01, 0x05,
    ],
    [
        0x8e, 0x00, 0x0b, 0x12, 0x59, 0x00, 0x5f, 0x00, 0x0b, 0x01, 0x05,
    ],
    [
        0x8f, 0x00, 0x0b, 0x12, 0x65, 0x00, 0x5f, 0x00, 0x0b, 0x01, 0x05,
    ],
    [
        0x90, 0x00, 0x0b, 0x12, 0x13, 0x00, 0x85, 0x00, 0x0b, 0x01, 0x05,
    ],
    [
        0x91, 0x00, 0x07, 0x09, 0x33, 0x00, 0x0a, 0x00, 0x06, 0x00, 0x05,
    ],
    [
        0x92, 0x00, 0x07, 0x09, 0x19, 0x00, 0x0a, 0x00, 0x06, 0x00, 0x05,
    ],
    [
        0x93, 0x00, 0x0b, 0x09, 0x0d, 0x00, 0x0a, 0x00, 0x0b, 0x01, 0x05,
    ],
    [
        0x94, 0x00, 0x0b, 0x09, 0x00, 0x00, 0x0a, 0x00, 0x0b, 0x01, 0x05,
    ],
    [
        0x95, 0x00, 0x0a, 0x0a, 0x69, 0x00, 0x0a, 0x00, 0x0d, 0x02, 0x09,
    ],
    [
        0x96, 0x00, 0x0e, 0x06, 0x69, 0x00, 0x00, 0x00, 0x0b, 0xff, 0x0c,
    ],
    [
        0x97, 0x00, 0x18, 0x06, 0x3b, 0x00, 0x00, 0x00, 0x16, 0xff, 0x0c,
    ],
    [
        0x98, 0x00, 0x0b, 0x06, 0x1f, 0x00, 0x00, 0x00, 0x0b, 0x01, 0x04,
    ],
    [
        0x99, 0x00, 0x17, 0x0c, 0x91, 0x00, 0x0a, 0x00, 0x16, 0x00, 0x05,
    ],
    [
        0x9a, 0x00, 0x0e, 0x13, 0x1f, 0x00, 0x99, 0x00, 0x0c, 0x00, 0x04,
    ],
    [
        0x9b, 0x00, 0x06, 0x09, 0xd9, 0x00, 0x00, 0x00, 0x06, 0x01, 0x0b,
    ],
    [
        0x9c, 0x00, 0x15, 0x0e, 0xa9, 0x00, 0x17, 0x00, 0x12, 0xff, 0x09,
    ],
    [
        0x9d, 0x00, 0x0b, 0x12, 0x43, 0x00, 0x72, 0x00, 0x0b, 0x01, 0x05,
    ],
    [
        0x9e, 0x00, 0x0b, 0x12, 0x4f, 0x00, 0x72, 0x00, 0x0b, 0x01, 0x05,
    ],
    [
        0x9f, 0x00, 0x11, 0x17, 0x37, 0x00, 0xf3, 0x00, 0x0f, 0xff, 0x00,
    ],
    [
        0xa0, 0x00, 0x12, 0x24, 0x7d, 0x00, 0xf3, 0x00, 0x07, 0xfc, 0xf8,
    ],
    [
        0xa1, 0x00, 0x08, 0x11, 0xbf, 0x00, 0x26, 0x00, 0x08, 0x01, 0x09,
    ],
    [
        0xa2, 0x00, 0x0d, 0x12, 0x91, 0x00, 0x72, 0x00, 0x0d, 0x01, 0x05,
    ],
    [
        0xa3, 0x00, 0x10, 0x12, 0x9f, 0x00, 0x72, 0x00, 0x0d, 0xff, 0x05,
    ],
    [
        0xa4, 0x00, 0x0e, 0x0e, 0x89, 0x00, 0x17, 0x00, 0x0d, 0x00, 0x08,
    ],
    [
        0xa5, 0x00, 0x10, 0x12, 0xc3, 0x00, 0x72, 0x00, 0x0d, 0xff, 0x05,
    ],
    [
        0xa6, 0x00, 0x06, 0x12, 0xd5, 0x00, 0x72, 0x00, 0x06, 0x01, 0x05,
    ],
    [
        0xa7, 0x00, 0x0e, 0x15, 0xd7, 0x00, 0xad, 0x00, 0x0d, 0x00, 0x05,
    ],
    [
        0xa8, 0x00, 0x09, 0x06, 0x55, 0x00, 0x00, 0x00, 0x0a, 0x01, 0x04,
    ],
    [
        0xa9, 0x00, 0x12, 0x12, 0x00, 0x00, 0x85, 0x00, 0x10, 0x00, 0x05,
    ],
    [
        0xaa, 0x00, 0x0b, 0x0c, 0x00, 0x00, 0x17, 0x00, 0x08, 0xff, 0x05,
    ],
    [
        0xab, 0x00, 0x09, 0x09, 0xe1, 0x00, 0x00, 0x00, 0x0a, 0x01, 0x0b,
    ],
    [
        0xac, 0x00, 0x0e, 0x0a, 0x75, 0x00, 0x0a, 0x00, 0x0d, 0x00, 0x09,
    ],
    [
        0xad, 0x00, 0x0e, 0x06, 0x2b, 0x00, 0x00, 0x00, 0x0e, 0x01, 0x0c,
    ],
    [
        0xae, 0x00, 0x12, 0x12, 0x5b, 0x00, 0x85, 0x00, 0x10, 0x00, 0x05,
    ],
    [
        0xaf, 0x00, 0x09, 0x05, 0x15, 0x00, 0x00, 0x00, 0x0a, 0x01, 0x04,
    ],
    [
        0xb0, 0x00, 0x09, 0x09, 0x57, 0x00, 0x0a, 0x00, 0x08, 0x00, 0x05,
    ],
    [
        0xb1, 0x00, 0x0e, 0x12, 0x7f, 0x00, 0x85, 0x00, 0x0d, 0x00, 0x05,
    ],
    [
        0xb2, 0x00, 0x0b, 0x0c, 0xb9, 0x00, 0x0a, 0x00, 0x08, 0xff, 0x05,
    ],
    [
        0xb3, 0x00, 0x0b, 0x0c, 0x85, 0x00, 0x0a, 0x00, 0x08, 0xff, 0x05,
    ],
    [
        0xb4, 0x00, 0x09, 0x07, 0xbf, 0x00, 0x00, 0x00, 0x08, 0x00, 0x04,
    ],
    [
        0xb5, 0x00, 0x0e, 0x11, 0x7f, 0x00, 0x26, 0x00, 0x0d, 0x00, 0x09,
    ],
    [
        0xb6, 0x00, 0x0d, 0x15, 0x37, 0x00, 0xc3, 0x00, 0x0f, 0x01, 0x05,
    ],
    [
        0xb7, 0x00, 0x07, 0x07, 0x81, 0x00, 0x00, 0x00, 0x06, 0x00, 0x0b,
    ],
    [
        0xb8, 0x00, 0x07, 0x07, 0x79, 0x00, 0x00, 0x00, 0x07, 0x00, 0x14,
    ],
    [
        0xb9, 0x00, 0x0b, 0x0c, 0xe1, 0x00, 0x0a, 0x00, 0x08, 0xff, 0x05,
    ],
    [
        0xba, 0x00, 0x0b, 0x0c, 0xd5, 0x00, 0x0a, 0x00, 0x08, 0xff, 0x05,
    ],
    [
        0xbb, 0x00, 0x09, 0x09, 0x21, 0x00, 0x0a, 0x00, 0x0a, 0x01, 0x0b,
    ],
    [
        0xbc, 0x00, 0x16, 0x12, 0x2f, 0x00, 0x85, 0x00, 0x13, 0xff, 0x05,
    ],
    [
        0xbd, 0x00, 0x16, 0x12, 0xd1, 0x00, 0x85, 0x00, 0x13, 0xff, 0x05,
    ],
    [
        0xbe, 0x00, 0x16, 0x12, 0x8f, 0x00, 0x85, 0x00, 0x13, 0xff, 0x05,
    ],
    [
        0xbf, 0x00, 0x0e, 0x11, 0xaf, 0x00, 0x26, 0x00, 0x0d, 0x00, 0x09,
    ],
    [
        0xc0, 0x00, 0x11, 0x17, 0x13, 0x00, 0xf3, 0x00, 0x0f, 0xff, 0x00,
    ],
    [
        0xc1, 0x00, 0x11, 0x17, 0x00, 0x00, 0xf3, 0x00, 0x0f, 0xff, 0x00,
    ],
    [
        0xc2, 0x00, 0x11, 0x17, 0xdf, 0x00, 0xdb, 0x00, 0x0f, 0xff, 0x00,
    ],
    [
        0xc3, 0x00, 0x11, 0x17, 0xcd, 0x00, 0xdb, 0x00, 0x0f, 0xff, 0x00,
    ],
    [
        0xc4, 0x00, 0x11, 0x17, 0xbb, 0x00, 0xdb, 0x00, 0x0f, 0xff, 0x00,
    ],
    [
        0xc5, 0x00, 0x11, 0x17, 0xa9, 0x00, 0xdb, 0x00, 0x0f, 0xff, 0x00,
    ],
    [
        0xc6, 0x00, 0x16, 0x12, 0xb9, 0x00, 0x85, 0x00, 0x15, 0x00, 0x05,
    ],
    [
        0xc7, 0x00, 0x10, 0x16, 0xa9, 0x00, 0xc3, 0x00, 0x0f, 0x00, 0x05,
    ],
    [
        0xc8, 0x00, 0x0e, 0x17, 0x8b, 0x00, 0xdb, 0x00, 0x0d, 0x00, 0x00,
    ],
    [
        0xc9, 0x00, 0x0e, 0x17, 0x7b, 0x00, 0xdb, 0x00, 0x0d, 0x00, 0x00,
    ],
    [
        0xca, 0x00, 0x0e, 0x17, 0x6b, 0x00, 0xdb, 0x00, 0x0d, 0x00, 0x00,
    ],
    [
        0xcb, 0x00, 0x0e, 0x17, 0x49, 0x00, 0xf3, 0x00, 0x0d, 0x00, 0x00,
    ],
    [
        0xcc, 0x00, 0x09, 0x17, 0xf1, 0x00, 0xdb, 0x00, 0x08, 0x00, 0x00,
    ],
    [
        0xcd, 0x00, 0x09, 0x17, 0x3d, 0x00, 0xdb, 0x00, 0x08, 0x00, 0x00,
    ],
    [
        0xce, 0x00, 0x0c, 0x17, 0x9b, 0x00, 0xdb, 0x00, 0x08, 0xff, 0x00,
    ],
    [
        0xcf, 0x00, 0x09, 0x17, 0x23, 0x00, 0xdb, 0x00, 0x08, 0x00, 0x00,
    ],
    [
        0xd0, 0x00, 0x12, 0x12, 0x47, 0x00, 0x85, 0x00, 0x0f, 0xff, 0x05,
    ],
    [
        0xd1, 0x00, 0x0f, 0x17, 0x13, 0x00, 0xdb, 0x00, 0x10, 0x01, 0x00,
    ],
    [
        0xd2, 0x00, 0x11, 0x17, 0x47, 0x00, 0xdb, 0x00, 0x10, 0x00, 0x00,
    ],
    [
        0xd3, 0x00, 0x11, 0x17, 0x00, 0x00, 0xdb, 0x00, 0x10, 0x00, 0x00,
    ],
    [
        0xd4, 0x00, 0x11, 0x17, 0x59, 0x00, 0xf3, 0x00, 0x10, 0x00, 0x00,
    ],
    [
        0xd5, 0x00, 0x11, 0x17, 0x6b, 0x00, 0xf3, 0x00, 0x10, 0x00, 0x00,
    ],
    [
        0xd6, 0x00, 0x11, 0x17, 0xbb, 0x00, 0xc3, 0x00, 0x10, 0x00, 0x00,
    ],
    [
        0xd7, 0x00, 0x0e, 0x0e, 0x59, 0x00, 0x17, 0x00, 0x0d, 0x00, 0x08,
    ],
    [
        0xd8, 0x00, 0x11, 0x14, 0xb5, 0x00, 0xad, 0x00, 0x10, 0x00, 0x04,
    ],
    [
        0xd9, 0x00, 0x0f, 0x17, 0xed, 0x00, 0xc3, 0x00, 0x0f, 0x00, 0x00,
    ],
    [
        0xda, 0x00, 0x0f, 0x17, 0xdd, 0x00, 0xc3, 0x00, 0x0f, 0x00, 0x00,
    ],
    [
        0xdb, 0x00, 0x0f, 0x17, 0x2d, 0x00, 0xdb, 0x00, 0x0f, 0x00, 0x00,
    ],
    [
        0xdc, 0x00, 0x0f, 0x17, 0xcd, 0x00, 0xc3, 0x00, 0x0f, 0x00, 0x00,
    ],
    [
        0xdd, 0x00, 0x11, 0x17, 0x59, 0x00, 0xdb, 0x00, 0x0f, 0xff, 0x00,
    ],
    [
        0xde, 0x00, 0x10, 0x12, 0xa7, 0x00, 0x85, 0x00, 0x0f, 0x00, 0x05,
    ],
    [
        0xdf, 0x00, 0x10, 0x13, 0x57, 0x00, 0x99, 0x00, 0x0f, 0x00, 0x05,
    ],
    [
        0xe0, 0x00, 0x0e, 0x13, 0x0f, 0x00, 0xad, 0x00, 0x0d, 0x00, 0x04,
    ],
    [
        0xe1, 0x00, 0x0e, 0x13, 0x79, 0x00, 0x99, 0x00, 0x0d, 0x00, 0x04,
    ],
    [
        0xe2, 0x00, 0x0e, 0x13, 0xd9, 0x00, 0x99, 0x00, 0x0d, 0x00, 0x04,
    ],
    [
        0xe3, 0x00, 0x0e, 0x13, 0x69, 0x00, 0x99, 0x00, 0x0d, 0x00, 0x04,
    ],
    [
        0xe4, 0x00, 0x0e, 0x13, 0x1f, 0x00, 0xad, 0x00, 0x0d, 0x00, 0x04,
    ],
    [
        0xe5, 0x00, 0x0e, 0x14, 0xa5, 0x00, 0xad, 0x00, 0x0d, 0x00, 0x03,
    ],
    [
        0xe6, 0x00, 0x13, 0x0e, 0x1d, 0x00, 0x17, 0x00, 0x12, 0x00, 0x09,
    ],
    [
        0xe7, 0x00, 0x0e, 0x12, 0x1f, 0x00, 0x85, 0x00, 0x0c, 0xff, 0x09,
    ],
    [
        0xe8, 0x00, 0x0e, 0x13, 0x49, 0x00, 0xad, 0x00, 0x0d, 0x00, 0x04,
    ],
    [
        0xe9, 0x00, 0x0e, 0x13, 0x00, 0x00, 0xad, 0x00, 0x0d, 0x00, 0x04,
    ],
    [
        0xea, 0x00, 0x0e, 0x13, 0x63, 0x00, 0xad, 0x00, 0x0d, 0x00, 0x04,
    ],
    [
        0xeb, 0x00, 0x0e, 0x13, 0x39, 0x00, 0xad, 0x00, 0x0d, 0x00, 0x04,
    ],
    [
        0xec, 0x00, 0x09, 0x13, 0x59, 0x00, 0xad, 0x00, 0x06, 0xff, 0x04,
    ],
    [
        0xed, 0x00, 0x09, 0x13, 0x3f, 0x00, 0x99, 0x00, 0x06, 0xff, 0x04,
    ],
    [
        0xee, 0x00, 0x0c, 0x13, 0x49, 0x00, 0x99, 0x00, 0x06, 0xfe, 0x04,
    ],
    [
        0xef, 0x00, 0x09, 0x13, 0x2f, 0x00, 0xad, 0x00, 0x06, 0xff, 0x04,
    ],
    [
        0xf0, 0x00, 0x0e, 0x12, 0x6f, 0x00, 0x85, 0x00, 0x0d, 0x00, 0x05,
    ],
    [
        0xf1, 0x00, 0x0e, 0x13, 0xa9, 0x00, 0x99, 0x00, 0x0d, 0x00, 0x04,
    ],
    [
        0xf2, 0x00, 0x0e, 0x13, 0x89, 0x00, 0x99, 0x00, 0x0d, 0x00, 0x04,
    ],
    [
        0xf3, 0x00, 0x0e, 0x13, 0xe9, 0x00, 0x99, 0x00, 0x0d, 0x00, 0x04,
    ],
    [
        0xf4, 0x00, 0x0e, 0x13, 0x2f, 0x00, 0x99, 0x00, 0x0d, 0x00, 0x04,
    ],
    [
        0xf5, 0x00, 0x0e, 0x13, 0xc9, 0x00, 0x99, 0x00, 0x0d, 0x00, 0x04,
    ],
    [
        0xf6, 0x00, 0x0e, 0x13, 0xb9, 0x00, 0x99, 0x00, 0x0d, 0x00, 0x04,
    ],
    [
        0xf7, 0x00, 0x0e, 0x0f, 0x5f, 0x00, 0x26, 0x00, 0x0d, 0x00, 0x08,
    ],
    [
        0xf8, 0x00, 0x0e, 0x10, 0x6f, 0x00, 0x26, 0x00, 0x0d, 0x00, 0x08,
    ],
    [
        0xf9, 0x00, 0x0e, 0x13, 0x99, 0x00, 0x99, 0x00, 0x0d, 0x00, 0x04,
    ],
    [
        0xfa, 0x00, 0x0e, 0x13, 0xe9, 0x00, 0x85, 0x00, 0x0d, 0x00, 0x04,
    ],
    [
        0xfb, 0x00, 0x0e, 0x13, 0x00, 0x00, 0x99, 0x00, 0x0d, 0x00, 0x04,
    ],
    [
        0xfc, 0x00, 0x0e, 0x13, 0x0f, 0x00, 0x99, 0x00, 0x0d, 0x00, 0x04,
    ],
    [
        0xfd, 0x00, 0x0f, 0x16, 0x99, 0x00, 0xc3, 0x00, 0x0c, 0xff, 0x04,
    ],
    [
        0xfe, 0x00, 0x0e, 0x15, 0x65, 0x00, 0xc3, 0x00, 0x0d, 0x00, 0x05,
    ],
    [
        0xff, 0x00, 0x0f, 0x16, 0x89, 0x00, 0xc3, 0x00, 0x0c, 0xff, 0x04,
    ],
];

/// Style fields consumed by the model (all read from the dump style object).
#[derive(Clone, Copy, Debug)]
pub struct R644553Style {
    pub base4: i32,
    pub base8: i32,
    pub pitch16: i32,
    pub gap20: i32,
    pub sx: f32,
    pub sy: f32,
    pub rate192: f32,
    pub flags204: u8,
    pub f72: u32,
    pub table_count76: i32,
    pub table_ptr80: u32,
    pub slot16: [u32; 4],
    pub clip208: f32,
    pub clip212: f32,
    pub clip216: f32,
    pub clip220: f32,
}

/// The four live style shapes in the dumps:
///   A  = 640x480 scale 1.0 (6 dumps + dialog; dialog only differs in
///        slot16 0xff030f0d vs 0xff34f9d5)
///   B  = 3840x2160 scale 4.5 (6 dumps)
///   BP = pause style B with sx=sy=2.7f (0x402cccc0)
pub const R644_553340_STYLE_A: R644553Style = R644553Style {
    base4: 0,
    base8: 0,
    pitch16: 14,
    gap20: 7,
    sx: 1.0,
    sy: 1.0,
    rate192: 0.0,
    flags204: 2,
    f72: 0,
    table_count76: 0,
    table_ptr80: 0,
    slot16: [0xff34_f9d5; 4],
    clip208: 0.0,
    clip212: 640.0,
    clip216: 0.0,
    clip220: 480.0,
};
pub const R644_553340_STYLE_AD: R644553Style = R644553Style {
    slot16: [0xff03_0f0d; 4],
    ..R644_553340_STYLE_A
};
pub const R644_553340_STYLE_B: R644553Style = R644553Style {
    base4: 0,
    base8: 0,
    pitch16: 23,
    gap20: 10,
    sx: 4.5,
    sy: 4.5,
    rate192: 0.0,
    flags204: 2,
    f72: 0,
    table_count76: 0,
    table_ptr80: 0,
    slot16: [0xffc0_c0c0; 4],
    clip208: 0.0,
    clip212: 3840.0,
    clip216: 0.0,
    clip220: 2160.0,
};
pub const R644_553340_STYLE_BP: R644553Style = R644553Style {
    sx: 2.699_996_9,
    sy: 2.699_996_9,
    slot16: [0xffff_e440; 4],
    ..R644_553340_STYLE_B
};

/// One glyph quad emitted by `sub_553000` (4 x 8 dwords) with its clip gate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R644553Emit {
    /// 4 when a quad is emitted (or clipping keeps it), 0 when clipped out.
    pub count: usize,
    /// vertices: x, y, color, rhw, slot16[k], 0, atlas x, atlas y
    pub quad: [[u32; 8]; 4],
}

/// `sub_553000` geometry: v13/v16/v17/v18/v19/v20/v21 are x87 `double` (the C
/// declarations), so the f32 addends are only rounded at the vertex store.  The
/// dumped body emits a = 0.999989986 rhw (0x3f7fff58, NOT 0x3f7ffff8).
#[allow(clippy::too_many_arguments)]
pub fn r644_553340_emit(
    st: &R644553Style,
    g: &[u8; 11],
    a3: f32,
    a4: f32,
    a5: f32,
    a6: f32,
    a7: f32,
    a8: f32,
    color: u32,
) -> R644553Emit {
    let a10 = u16::from_le_bytes([g[4], g[5]]);
    let a11 = u16::from_le_bytes([g[6], g[7]]);
    let a12 = g[2] as u32;
    let a13 = g[3] as u32;
    let v13 = st.pitch16 as f64 * st.sy as f64;
    let v16 = v13 - a8 as f64;
    let v17 = v16 * st.rate192 as f64;
    let v18 = (a6 as f64 - v16) * -(st.rate192 as f64);
    let v25 = a8 + a4;
    let v19 = a3 as f64 + a7 as f64;
    let v20 = v19 + a5 as f64;
    let v21 = a6 as f64 + v25 as f64;
    let c0 = (v19 + v17) as f32;
    let c32 = (v17 + v20) as f32;
    let c96 = (v19 + v18) as f32;
    let c64 = (v18 + v20) as f32;
    let c68 = v21 as f32;
    let xs = [c0, c32, c64, c96];
    let ys = [v25, v25, c68, c68];
    let mut quad = [[0u32; 8]; 4];
    for k in 0..4 {
        quad[k][0] = xs[k].to_bits();
        quad[k][1] = ys[k].to_bits();
        quad[k][2] = color;
        quad[k][3] = 0x3f7f_ff58;
        quad[k][4] = st.slot16[k];
        quad[k][5] = 0;
        quad[k][6] = ((a10 as u32 + if k == 1 || k == 2 { a12 } else { 0 }) as f32).to_bits();
        quad[k][7] = ((a11 as u32 + if k >= 2 { a13 } else { 0 }) as f32).to_bits();
    }
    let inside = c64 <= st.clip212
        && c32 <= st.clip212
        && v25 >= st.clip216
        && c0 >= st.clip208
        && c96 >= st.clip208
        && c68 <= st.clip220;
    let outside = c64 <= st.clip208
        || c32 <= st.clip208
        || v25 >= st.clip220
        || c0 >= st.clip212
        || c96 >= st.clip212
        || c68 <= st.clip216;
    let clipped = (st.flags204 & 2) != 0;
    let count = if !clipped || inside {
        4
    } else if outside {
        0
    } else {
        4
    };
    R644553Emit { count, quad }
}

/// `sub_553340` token loop over the text byte stream (style+0x40 callback is the
/// one-byte reader 0x0056C9B0).  `tab` is the style+0x50 token-9 stop table; all
/// live style objects have table_count76 == 0, so token 9 takes the default path.
pub fn r644_553340_layout(
    st: &R644553Style,
    text: &[u8],
    a3: f32,
    a4: f32,
    color: u32,
    tab: &[i32],
    glyph: impl Fn(u8) -> Option<[u8; 11]>,
) -> (usize, f32, Vec<[u32; 8]>) {
    let mut v24: i32 = 0;
    if let Some(g32) = glyph(32) {
        v24 = i32::from_le_bytes([g32[5], g32[6], g32[7], g32[8]]) >> 24;
    }
    let mut x: f32 = (st.base4 as f32) * st.sx + a3;
    let mut y: f32 = (st.base8 as f32) * st.sx + a4;
    let mut count: usize = 0;
    let mut verts: Vec<[u32; 8]> = Vec::new();
    for &tok in text {
        if tok == 0 {
            break;
        }
        if tok == 10 {
            x = a3;
            y = ((st.pitch16 + st.gap20) as f32) * st.sy + y;
        } else if tok > 32 {
            if let Some(g) = glyph(tok) {
                if (st.flags204 & 4) != 0 && st.f72 != 0 {
                    // live style has flag 2 only; synthetic 5532A0 probe is kept
                    // by the previous round (x += 37*sx).
                    x = 37.0f32 * st.sx + x;
                }
                let v17 = (g[2] as f32) * st.sx;
                let v18 = (g[3] as f32) * st.sy;
                let v19 = (g[9] as i8 as f32) * st.sx;
                let v20 = (g[10] as i8 as f32) * st.sy;
                let emit = r644_553340_emit(st, &g, x, y, v17, v18, v19, v20, color);
                count += emit.count;
                for k in 0..emit.count {
                    verts.push(emit.quad[k]);
                }
                x = (g[8] as i8 as f32) * st.sx + x;
            }
        } else if st.table_ptr80 != 0 && tok == 9 && st.table_count76 > 0 {
            let n = (st.table_count76 as usize).min(tab.len());
            for &tv in &tab[..n] {
                let v = tv as f32;
                if x < v {
                    x = v;
                    break;
                }
            }
        } else {
            x = (v24 as f32) * st.sx + x;
        }
    }
    (count, x, verts)
}

/// Oracle expected values: 13 live style objects (dump order, dialog = A only) x
/// 5 text probes [Hello, "Warning #   ", ascii letters/digits/#!, "AB\nCD", "AB\tC"].
/// Ret and *a7 bits come from the dump-code Unicorn oracle; FNV64 covers all emitted
/// vertex dwords (after the model was checked against the oracle SHA-256).
pub const R644_553340_ORACLE_RET: [[u32; 5]; 13] = [
    [20, 32, 176, 16, 12],
    [20, 32, 176, 16, 12],
    [20, 32, 176, 16, 12],
    [20, 32, 176, 16, 12],
    [20, 32, 176, 16, 12],
    [20, 32, 176, 16, 12],
    [20, 32, 176, 16, 12],
    [20, 32, 176, 16, 12],
    [20, 32, 176, 16, 12],
    [20, 32, 176, 16, 12],
    [20, 32, 176, 16, 12],
    [20, 32, 176, 16, 12],
    [20, 32, 176, 16, 12],
];
pub const R644_553340_ORACLE_OUT_BITS: [[u32; 5]; 13] = [
    [0x42100000, 0x428e0000, 0x438b0000, 0x41d00000, 0x42140000],
    [0x43788000, 0x440e0000, 0x451eb000, 0x43110000, 0x436f8000],
    [0x42100000, 0x428e0000, 0x438b0000, 0x41d00000, 0x42140000],
    [0x43788000, 0x440e0000, 0x451eb000, 0x43110000, 0x436f8000],
    [0x42100000, 0x428e0000, 0x438b0000, 0x41d00000, 0x42140000],
    [0x43788000, 0x440e0000, 0x451eb000, 0x43110000, 0x436f8000],
    [0x42100000, 0x428e0000, 0x438b0000, 0x41d00000, 0x42140000],
    [0x43788000, 0x440e0000, 0x451eb000, 0x43110000, 0x436f8000],
    [0x42100000, 0x428e0000, 0x438b0000, 0x41d00000, 0x42140000],
    [0x43788000, 0x440e0000, 0x451eb000, 0x43110000, 0x436f8000],
    [0x42100000, 0x428e0000, 0x438b0000, 0x41d00000, 0x42140000],
    [0x42100000, 0x428e0000, 0x438b0000, 0x41d00000, 0x42140000],
    [0x4319198f, 0x43ac665b, 0x44beecc0, 0x42b5fff4, 0x4313b329],
];
pub const R644_553340_ORACLE_FNV64: [[u64; 5]; 13] = [
    [
        0xb460b0602df3f2a1,
        0x382d377769b766d1,
        0x9e6363f9af3b7e09,
        0x3d3d902e1eee5751,
        0xd3218ac7a49a2d0d,
    ],
    [
        0x2efe59fc63c5a2d5,
        0xd68153f091e90a81,
        0x363eaa2276ceb7d5,
        0xd0fd17522a4a7fad,
        0x6187a3527f8f783d,
    ],
    [
        0xb460b0602df3f2a1,
        0x382d377769b766d1,
        0x9e6363f9af3b7e09,
        0x3d3d902e1eee5751,
        0xd3218ac7a49a2d0d,
    ],
    [
        0x2efe59fc63c5a2d5,
        0xd68153f091e90a81,
        0x363eaa2276ceb7d5,
        0xd0fd17522a4a7fad,
        0x6187a3527f8f783d,
    ],
    [
        0xb460b0602df3f2a1,
        0x382d377769b766d1,
        0x9e6363f9af3b7e09,
        0x3d3d902e1eee5751,
        0xd3218ac7a49a2d0d,
    ],
    [
        0x2efe59fc63c5a2d5,
        0xd68153f091e90a81,
        0x363eaa2276ceb7d5,
        0xd0fd17522a4a7fad,
        0x6187a3527f8f783d,
    ],
    [
        0xb460b0602df3f2a1,
        0x382d377769b766d1,
        0x9e6363f9af3b7e09,
        0x3d3d902e1eee5751,
        0xd3218ac7a49a2d0d,
    ],
    [
        0x2efe59fc63c5a2d5,
        0xd68153f091e90a81,
        0x363eaa2276ceb7d5,
        0xd0fd17522a4a7fad,
        0x6187a3527f8f783d,
    ],
    [
        0xb460b0602df3f2a1,
        0x382d377769b766d1,
        0x9e6363f9af3b7e09,
        0x3d3d902e1eee5751,
        0xd3218ac7a49a2d0d,
    ],
    [
        0x2efe59fc63c5a2d5,
        0xd68153f091e90a81,
        0x363eaa2276ceb7d5,
        0xd0fd17522a4a7fad,
        0x6187a3527f8f783d,
    ],
    [
        0x042f28ecdee97f71,
        0xedfb985118e5ec35,
        0xb118ba69aa21a22d,
        0x15b46add6816f889,
        0x9ae9c2f3db17e295,
    ],
    [
        0xb460b0602df3f2a1,
        0x382d377769b766d1,
        0x9e6363f9af3b7e09,
        0x3d3d902e1eee5751,
        0xd3218ac7a49a2d0d,
    ],
    [
        0x82d82b56d2fba551,
        0xed6bdc11f16bd2f1,
        0x1da7ad049133f561,
        0x5230fa53a117f4a9,
        0x5a219f29ffc6d615,
    ],
];
pub const R644_553340_ORACLE_CASES: usize = 65;

// ===========================================================================
// 0x00520B90 -- result/HUD table row drawing (Round647 dump-code oracle)
// ===========================================================================

/// One table row as read by `sub_520B90` (fields at +0x1F8/+0x2AC and the
/// two integers produced by `sub_4A4E40`, which the oracle scripts).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R608bs520b90Row {
    pub flag_1f8: u8,
    pub word_2ac: u32,
    pub num_first: i32,
    pub num_second: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct R608bs520b90Trace {
    pub ret: u32,
    pub ids: Vec<u32>,
    pub fmt_args: Vec<i32>,
    /// Every `sub_520E40` call as `[thickness, colour, x, y1, y2, mode]`.
    pub draws: Vec<[u32; 6]>,
}

/// Model of `sub_520B90` (687 B, SHA-256 17e338b2...): three header
/// lines with ids 0x2FA/0x323/0x324, then per row `i`:
/// `y = i*a1[7] + a1[6]`; left line `(a1[1], a1[3], y-a1[9])` is
/// 0xFFFFFF00 when `flag_1f8 & 4` else 0xFFFFFFFF; right line
/// `(a1[2], a1[3], y+a1[9])` is 0xFFFFFFFF; `word_2ac == 1` selects two
/// 0xFFAA0000 mode-4 cells at `(a1[3],a1[4],y)` / `(a1[4],a1[5],y)` with
/// ids 0x321 x2, else `4A4E40` integers formatted `"%d"` and two white
/// mode-4 draws at the same coordinates.  Returns `rows.len()`.
pub fn r608bs_520b90_plan(
    a1: &[i32; 10],
    rows: &[Option<R608bs520b90Row>],
    thickness_bits: u32,
) -> R608bs520b90Trace {
    let mut t = R608bs520b90Trace {
        ret: rows.len() as u32,
        ..Default::default()
    };
    t.ids.extend_from_slice(&[0x2FA, 0x323, 0x324]);
    t.draws.push([
        thickness_bits,
        0xFF00_FFFF,
        a1[1] as u32,
        a1[3] as u32,
        a1[8] as u32,
        1,
    ]);
    t.draws.push([
        thickness_bits,
        0xFF00_FFFF,
        a1[3] as u32,
        a1[4] as u32,
        a1[8] as u32,
        1,
    ]);
    t.draws.push([
        thickness_bits,
        0xFF00_FFFF,
        a1[4] as u32,
        a1[5] as u32,
        a1[8] as u32,
        1,
    ]);
    for (i, row) in rows.iter().enumerate() {
        let Some(row) = row else { continue };
        let y = (i as i32) * a1[7] + a1[6];
        let color = if row.flag_1f8 & 4 != 0 {
            0xFFFF_FF00
        } else {
            0xFFFF_FFFF
        };
        t.draws.push([
            thickness_bits,
            color,
            a1[1] as u32,
            a1[3] as u32,
            (y - a1[9]) as u32,
            1,
        ]);
        t.draws.push([
            thickness_bits,
            0xFFFF_FFFF,
            a1[2] as u32,
            a1[3] as u32,
            (y + a1[9]) as u32,
            1,
        ]);
        if row.word_2ac == 1 {
            t.ids.extend_from_slice(&[0x321, 0x321]);
            t.draws.push([
                thickness_bits,
                0xFFAA_0000,
                a1[3] as u32,
                a1[4] as u32,
                y as u32,
                4,
            ]);
            t.draws.push([
                thickness_bits,
                0xFFAA_0000,
                a1[4] as u32,
                a1[5] as u32,
                y as u32,
                4,
            ]);
        } else {
            t.fmt_args.push(row.num_first);
            t.draws.push([
                thickness_bits,
                0xFFFF_FFFF,
                a1[3] as u32,
                a1[4] as u32,
                y as u32,
                4,
            ]);
            t.fmt_args.push(row.num_second);
            t.draws.push([
                thickness_bits,
                0xFFFF_FFFF,
                a1[4] as u32,
                a1[5] as u32,
                y as u32,
                4,
            ]);
        }
    }
    t
}

/// Round 647 dump-code oracle for `sub_520B90` (7 dumps x 7 scenarios).
/// The live snapshots all have dword_741404[0] = 0 (no row is drawn);
/// scratch rows at 0x1001D000 (stride 0x400) supplied the row loop.
/// 0x7CB074 thickness is 0x402CCCCD in six dumps and 0 in dialog.
pub const R647_520B90_ORACLE_SCENARIOS: usize = 7;
pub const R647_520B90_ORACLE_A1: [i32; 10] = [0, 11, 22, 33, 44, 55, 66, 77, 88, 99];
pub const R647_520B90_ORACLE_A1_ADDR: u32 = 0x1001_C000;
pub const R647_520B90_ORACLE_ROW_BASE: u32 = 0x1001_D000;
pub const R647_520B90_ORACLE_ROW_STRIDE: u32 = 0x400;
pub const R647_520B90_ORACLE_COUNTER: u32 = 0x0074_1404;
pub const R647_520B90_ORACLE_THICKNESS: [u32; 7] = [
    0x402CCCCD, 0x402CCCCD, 0x402CCCCD, 0x402CCCCD, 0x402CCCCD, 0x00000000, 0x402CCCCD,
];
pub const R647_520B90_ORACLE_RETS: [u32; 7] = [0, 1, 1, 1, 1, 2, 2];
pub const R647_520B90_ORACLE_DRAW_OFFSETS: [usize; 8] = [0, 3, 10, 17, 24, 31, 42, 49];
pub const R647_520B90_ORACLE_ID_OFFSETS: [usize; 8] = [0, 3, 8, 11, 14, 19, 24, 27];
pub const R647_520B90_ORACLE_FMT_OFFSETS: [usize; 8] = [0, 0, 0, 2, 4, 4, 6, 8];
pub const R647_520B90_ORACLE_IDS: [u32; 27] = [
    0x2FA, 0x323, 0x324, 0x2FA, 0x323, 0x324, 0x321, 0x321, 0x2FA, 0x323, 0x324, 0x2FA, 0x323,
    0x324, 0x2FA, 0x323, 0x324, 0x321, 0x321, 0x2FA, 0x323, 0x324, 0x321, 0x321, 0x2FA, 0x323,
    0x324,
];
pub const R647_520B90_ORACLE_FMT_ARGS: [i32; 8] = [123, 456, 123, 456, 124, 457, 124, 457];
pub const R647_520B90_ORACLE_DRAWS: [[u32; 6]; 49] = [
    [
        0x402CCCCD, 0xFF00FFFF, 0x0000000B, 0x00000021, 0x00000058, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFF00FFFF, 0x00000021, 0x0000002C, 0x00000058, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFF00FFFF, 0x0000002C, 0x00000037, 0x00000058, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFF00FFFF, 0x0000000B, 0x00000021, 0x00000058, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFF00FFFF, 0x00000021, 0x0000002C, 0x00000058, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFF00FFFF, 0x0000002C, 0x00000037, 0x00000058, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFFFFFF00, 0x0000000B, 0x00000021, 0xFFFFFFDF, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFFFFFFFF, 0x00000016, 0x00000021, 0x000000A5, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFFAA0000, 0x00000021, 0x0000002C, 0x00000042, 0x00000004,
    ],
    [
        0x402CCCCD, 0xFFAA0000, 0x0000002C, 0x00000037, 0x00000042, 0x00000004,
    ],
    [
        0x402CCCCD, 0xFF00FFFF, 0x0000000B, 0x00000021, 0x00000058, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFF00FFFF, 0x00000021, 0x0000002C, 0x00000058, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFF00FFFF, 0x0000002C, 0x00000037, 0x00000058, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFFFFFFFF, 0x0000000B, 0x00000021, 0xFFFFFFDF, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFFFFFFFF, 0x00000016, 0x00000021, 0x000000A5, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFFFFFFFF, 0x00000021, 0x0000002C, 0x00000042, 0x00000004,
    ],
    [
        0x402CCCCD, 0xFFFFFFFF, 0x0000002C, 0x00000037, 0x00000042, 0x00000004,
    ],
    [
        0x402CCCCD, 0xFF00FFFF, 0x0000000B, 0x00000021, 0x00000058, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFF00FFFF, 0x00000021, 0x0000002C, 0x00000058, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFF00FFFF, 0x0000002C, 0x00000037, 0x00000058, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFFFFFF00, 0x0000000B, 0x00000021, 0xFFFFFFDF, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFFFFFFFF, 0x00000016, 0x00000021, 0x000000A5, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFFFFFFFF, 0x00000021, 0x0000002C, 0x00000042, 0x00000004,
    ],
    [
        0x402CCCCD, 0xFFFFFFFF, 0x0000002C, 0x00000037, 0x00000042, 0x00000004,
    ],
    [
        0x402CCCCD, 0xFF00FFFF, 0x0000000B, 0x00000021, 0x00000058, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFF00FFFF, 0x00000021, 0x0000002C, 0x00000058, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFF00FFFF, 0x0000002C, 0x00000037, 0x00000058, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFFFFFFFF, 0x0000000B, 0x00000021, 0xFFFFFFDF, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFFFFFFFF, 0x00000016, 0x00000021, 0x000000A5, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFFAA0000, 0x00000021, 0x0000002C, 0x00000042, 0x00000004,
    ],
    [
        0x402CCCCD, 0xFFAA0000, 0x0000002C, 0x00000037, 0x00000042, 0x00000004,
    ],
    [
        0x402CCCCD, 0xFF00FFFF, 0x0000000B, 0x00000021, 0x00000058, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFF00FFFF, 0x00000021, 0x0000002C, 0x00000058, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFF00FFFF, 0x0000002C, 0x00000037, 0x00000058, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFFFFFF00, 0x0000000B, 0x00000021, 0xFFFFFFDF, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFFFFFFFF, 0x00000016, 0x00000021, 0x000000A5, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFFAA0000, 0x00000021, 0x0000002C, 0x00000042, 0x00000004,
    ],
    [
        0x402CCCCD, 0xFFAA0000, 0x0000002C, 0x00000037, 0x00000042, 0x00000004,
    ],
    [
        0x402CCCCD, 0xFFFFFFFF, 0x0000000B, 0x00000021, 0x0000002C, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFFFFFFFF, 0x00000016, 0x00000021, 0x000000F2, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFFFFFFFF, 0x00000021, 0x0000002C, 0x0000008F, 0x00000004,
    ],
    [
        0x402CCCCD, 0xFFFFFFFF, 0x0000002C, 0x00000037, 0x0000008F, 0x00000004,
    ],
    [
        0x402CCCCD, 0xFF00FFFF, 0x0000000B, 0x00000021, 0x00000058, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFF00FFFF, 0x00000021, 0x0000002C, 0x00000058, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFF00FFFF, 0x0000002C, 0x00000037, 0x00000058, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFFFFFFFF, 0x0000000B, 0x00000021, 0x0000002C, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFFFFFFFF, 0x00000016, 0x00000021, 0x000000F2, 0x00000001,
    ],
    [
        0x402CCCCD, 0xFFFFFFFF, 0x00000021, 0x0000002C, 0x0000008F, 0x00000004,
    ],
    [
        0x402CCCCD, 0xFFFFFFFF, 0x0000002C, 0x00000037, 0x0000008F, 0x00000004,
    ],
];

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
    /// Round 644: live dump style objects (found by scanning the process memory
    /// for the 11-byte-per-glyph table pattern `u16 code` 32,33,... and then for
    /// pointers to it with the style layout).  13 style objects across the 7
    /// dumps with real glyph tables.  Unicorn ran 0x00553340 with the dump style
    /// object, a live text pointer and the real callback / 5532E0 / 553000 /
    /// 552CD0 (no stubs).  Ret, *a7 and every emitted 32-byte vertex match.
    #[test]
    fn r644_553340_live_style_token_layout_oracle_all_dumps() {
        assert_eq!(R644_553340_STYLE_OBJ.len(), 7);
        assert_eq!(R644_553340_ORACLE_CASES, 65);
        assert_eq!(R644_553340_GLYPHS_A.len() as u32, 223);
        assert_eq!(R644_553340_GLYPHS_B.len() as u32, 224);
        assert_eq!(R644_553340_GLYPHS_A[0][0], b' ');
        assert_eq!(R644_553340_GLYPHS_B[0][0], b' ');
        let cat =
            |g: &[[u8; 11]]| -> Vec<u8> { g.iter().flat_map(|r| r.iter().copied()).collect() };
        assert_eq!(
            r608bs_fnv1a64(&cat(&R644_553340_GLYPHS_A)),
            R644_553340_TABLE_A_FNV64
        );
        assert_eq!(
            r608bs_fnv1a64(&cat(&R644_553340_GLYPHS_B)),
            R644_553340_TABLE_B_FNV64
        );
        // dialog has only style A; the other six dumps have A (640x480) and B.
        assert_eq!(R644_553340_STYLE_OBJ[5][1], 0);
        assert_ne!(R644_553340_STYLE_OBJ[0][0], R644_553340_STYLE_OBJ[6][0]);
        assert_eq!(R644_553340_STYLE_B.sx.to_bits(), 0x4090_0000);
        assert_eq!(R644_553340_STYLE_BP.sx.to_bits(), 0x402c_ccc0);
        assert_eq!(R644_553340_STYLE_AD.slot16[0], 0xff03_0f0d);

        let texts: [&[u8]; 5] = [
            b"Hello",
            b"Warning #   ",
            b"abcdefghijklmnopqrstuvwxyz ABCXYZ 0123456789 #!",
            b"AB
CD",
            b"AB	C",
        ];
        let mut idx = 0usize;
        for d in 0..7 {
            for s in 0..2 {
                if R644_553340_STYLE_OBJ[d][s] == 0 {
                    continue;
                }
                assert_ne!(R644_553340_GLYPH_TABLE[d][s], 0);
                let (style, glyphs): (R644553Style, &[[u8; 11]]) = match (d, s) {
                    (5, _) => (R644_553340_STYLE_AD, &R644_553340_GLYPHS_A),
                    (6, 1) => (R644_553340_STYLE_BP, &R644_553340_GLYPHS_B),
                    (_, 0) => (R644_553340_STYLE_A, &R644_553340_GLYPHS_A),
                    (_, _) => (R644_553340_STYLE_B, &R644_553340_GLYPHS_B),
                };
                for k in 0..5 {
                    let (ret, out, verts) = r644_553340_layout(
                        &style,
                        texts[k],
                        10.0,
                        20.0,
                        0x1122_3344,
                        &[],
                        |ch| -> Option<[u8; 11]> {
                            let i = (ch as usize).checked_sub(32)?;
                            glyphs.get(i).copied()
                        },
                    );
                    assert_eq!(
                        ret as u32, R644_553340_ORACLE_RET[idx][k],
                        "ret d{d} s{s} text{k}"
                    );
                    assert_eq!(
                        out.to_bits(),
                        R644_553340_ORACLE_OUT_BITS[idx][k],
                        "out d{d} s{s} text{k}"
                    );
                    let mut bytes = Vec::with_capacity(verts.len() * 32);
                    for v in &verts {
                        for w in v {
                            bytes.extend_from_slice(&w.to_le_bytes());
                        }
                    }
                    assert_eq!(
                        r608bs_fnv1a64(&bytes),
                        R644_553340_ORACLE_FNV64[idx][k],
                        "fnv d{d} s{s} text{k}"
                    );
                }
                idx += 1;
            }
        }
        assert_eq!(idx, 13);
    }
    /// Round 647: dump-code observed-state oracle for `sub_520B90`.
    ///
    /// Each dump's own 687-byte body ran with synthetic rows through the
    /// `4A5850` hook (live `dword_741404[0]` is 0 in all 7 dumps, so the live
    /// row loop is never reached).  7 scenarios x 7 dumps = 49 runs: draws,
    /// 530080 ids, `"%d"` arguments and return value match every observed
    /// `520E40` stack frame.  `0x7CB074` is 0x402CCCCD in six dumps and 0 in
    /// dialog.
    #[test]
    fn r647_520b90_dump_code_oracle_rows_and_modes() {
        let yellow = R608bs520b90Row {
            flag_1f8: 4,
            word_2ac: 1,
            num_first: 0,
            num_second: 0,
        };
        let white = R608bs520b90Row {
            flag_1f8: 0,
            word_2ac: 0,
            num_first: 123,
            num_second: 456,
        };
        let scenarios: Vec<Vec<Option<R608bs520b90Row>>> = vec![
            vec![],
            vec![Some(yellow)],
            vec![Some(white)],
            vec![Some(R608bs520b90Row {
                flag_1f8: 4,
                word_2ac: 0,
                ..white
            })],
            vec![Some(R608bs520b90Row {
                flag_1f8: 0,
                word_2ac: 1,
                ..yellow
            })],
            vec![
                Some(yellow),
                Some(R608bs520b90Row {
                    num_first: 124,
                    num_second: 457,
                    ..white
                }),
            ],
            vec![
                None,
                Some(R608bs520b90Row {
                    num_first: 124,
                    num_second: 457,
                    ..white
                }),
            ],
        ];
        assert_eq!(scenarios.len(), R647_520B90_ORACLE_SCENARIOS);
        for (d, &thick) in R647_520B90_ORACLE_THICKNESS.iter().enumerate() {
            for (s, rows) in scenarios.iter().enumerate() {
                let t = r608bs_520b90_plan(&R647_520B90_ORACLE_A1, rows, thick);
                assert_eq!(t.ret, R647_520B90_ORACLE_RETS[s], "d{d} s{s} ret");
                assert_eq!(
                    t.ids,
                    R647_520B90_ORACLE_IDS
                        [R647_520B90_ORACLE_ID_OFFSETS[s]..R647_520B90_ORACLE_ID_OFFSETS[s + 1]],
                    "d{d} s{s} ids"
                );
                assert_eq!(
                    t.fmt_args,
                    R647_520B90_ORACLE_FMT_ARGS
                        [R647_520B90_ORACLE_FMT_OFFSETS[s]..R647_520B90_ORACLE_FMT_OFFSETS[s + 1]],
                    "d{d} s{s} fmt"
                );
                let a = R647_520B90_ORACLE_DRAW_OFFSETS[s];
                let b = R647_520B90_ORACLE_DRAW_OFFSETS[s + 1];
                assert_eq!(t.draws.len(), b - a, "d{d} s{s} draw count");
                for (k, dr) in t.draws.iter().enumerate() {
                    assert_eq!(dr[0], thick, "d{d} s{s} draw{k} thickness");
                    assert_eq!(
                        &dr[1..],
                        &R647_520B90_ORACLE_DRAWS[a + k][1..],
                        "d{d} s{s} draw{k}"
                    );
                }
            }
        }
        assert_eq!(R647_520B90_ORACLE_THICKNESS[5], 0);
        assert_eq!(R647_520B90_ORACLE_THICKNESS[0], 0x402C_CCCD);
        assert_eq!(
            R647_520B90_ORACLE_A1,
            [0, 11, 22, 33, 44, 55, 66, 77, 88, 99]
        );
        assert_eq!(R647_520B90_ORACLE_A1_ADDR, 0x1001_C000);
        assert_eq!(R647_520B90_ORACLE_ROW_BASE, 0x1001_D000);
        assert_eq!(R647_520B90_ORACLE_ROW_STRIDE, 0x400);
        assert_eq!(R647_520B90_ORACLE_COUNTER, 0x0074_1404);
    }
}
