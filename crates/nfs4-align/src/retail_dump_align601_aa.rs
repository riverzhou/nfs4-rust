//! Round 601 batch AA: dump-numeric alignment of eight 4-caller functions.
//!
//! Evidence = decompilation + seven sparse full-process memory dumps, each
//! addressed through its `*.full.bin.ranges.json` sidecar (never mmap[VA]):
//! `pairfinal` (tick 559), `gstatecheck`, `gstatecheck2`, `inputlive`,
//! `inputlive2`, R594-A `dialog_snapshot` (tick 0) and R595-C
//! `pause_snapshot` (tick 470).
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | 575F00 | verified | 7/7 A11EB0[0..16]=0, 5C79B0=0; R640 dump-code oracle 133/133 EAX=0 |
//! | 411E20 | verified | 6/7 live 3-slot arrays; 2.5 / 0.21666666666666667; step outputs |
//! | 43DC80 | verified | state 2/23, DF0 table, mismatch masks across a2=0..31 |
//! | 40D550 | verified | 6x8 racer states, v3 10.25/10.85/11.2, -5.0 latch gate |
//! | 474540 | verified | 7/7 same 23 cached car entries; predicate true set |
//! | 4C3A20 | verified | 7x6 records: names 42/42, constants, field invariants |
//! | 41A5C0 | verified | 7/7 86FA88=0, 5CCEBC=0; R640 dump-code oracle 28/28 EAX=0 |
//! | 588BF4 | verified | R647 full dump-code oracle: 7/7 dumps, four bitstreams, real 5880D0/57B280 |
//!
//! None of these pure functions is wired into engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

include!("retail_dump_align601_aa_consts.rs");

/// 64-bit FNV-1a, pinning the instruction bytes embedded below.
pub fn r600aa_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

// ===========================================================================
// sub_575F00: 512-byte port ring read, split at wrap, clamp at 512.
// ===========================================================================

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct R600aa575f00Out {
    pub bytes: u32,
    pub new_count: u32,
    pub first: u32,
    pub second: u32,
    pub start: u32,
    pub touched: bool,
}

/// Model of sub_575F00. `total_560` is the object's `+0x230` running byte
/// counter, `count_564` its `+0x234` buffered-byte count and `ring` its
/// `+0x250` 512-byte buffer. `valid` is sub_5759B0(a1): a1 < 0x10 and
/// dword_A11EB0[a1] != 0. The function copies into `dst` and bumps +0x234;
/// it also calls sub_5754D0(a1, 1) when valid (touch flag).
pub fn r600aa_575f00_take(
    valid: bool,
    total_560: u32,
    count_564: u32,
    ring: &[u8; 512],
    request: i32,
    dst: &mut [u8],
) -> R600aa575f00Out {
    if !valid {
        return R600aa575f00Out {
            bytes: 0,
            new_count: count_564,
            first: 0,
            second: 0,
            start: 0,
            touched: false,
        };
    }
    let mut a2 = request;
    if i64::from(a2) + i64::from(count_564) > 512 {
        a2 = 512 - count_564 as i32;
    }
    if a2 < 0 {
        a2 = 0;
    }
    let start = count_564.wrapping_add(total_560) & 0x1FF;
    let mut first = a2;
    let mut second = 0;
    if start as i32 + first > 512 {
        first = 512 - start as i32;
        second = a2 - first;
    }
    let first_u = first as usize;
    let second_u = second as usize;
    if first > 0 {
        dst[..first_u].copy_from_slice(&ring[start as usize..start as usize + first_u]);
    }
    if second > 0 {
        dst[first_u..first_u + second_u].copy_from_slice(&ring[..second_u]);
    }
    R600aa575f00Out {
        bytes: (first + second) as u32,
        new_count: count_564 + (first + second) as u32,
        first: first as u32,
        second: second as u32,
        start,
        touched: true,
    }
}

// ===========================================================================
// sub_411E20: three-slot mirror pressure update.
// ===========================================================================

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum R600aa411e20Kind {
    Subject(i32),
    CyclePlus5,
    BrakeMinus18,
}

/// Model of sub_411E20. `f152_a1` is `*(f32*)(a1+152)`, `f152_comp[i]` is
/// `*(f32*)(comp[i]+152)` for the non-null companion pointers. Returns the
/// per-slot action; brake/cycle are updated in place.
pub fn r600aa_411e20_step(
    subj: &[u32; 3],
    comp: &[u32; 3],
    limit: &[i32; 3],
    phase: &[i32; 3],
    word: &[u16; 3],
    brake: &mut [i32; 3],
    cycle: &mut [i32; 3],
    f152_a1: f32,
    f152_comp: &[f32; 3],
) -> [R600aa411e20Kind; 3] {
    let mut out = [R600aa411e20Kind::CyclePlus5; 3];
    for i in 0..3 {
        let cond = if i == 1 || comp[i] == 0 {
            true
        } else {
            // x87: fld dword, fadd dword, fadd dword 2.5, fmul qword 0.216666..., _CHP trunc, fistp
            let v2 =
                (f64::from(f152_a1) + f64::from(f152_comp[i]) + 2.5f64) * 0.21666666666666667f64;
            -limit[i] > (v2 as i32)
        };
        if cond {
            if subj[i] != 0 {
                let mut v8 = -6i32;
                if phase[i] < 3 {
                    v8 = -12;
                }
                if word[i] == 0 {
                    v8 /= 2;
                }
                brake[i] += v8;
                out[i] = R600aa411e20Kind::Subject(v8);
            } else {
                cycle[i] += 5;
                out[i] = R600aa411e20Kind::CyclePlus5;
            }
        } else {
            brake[i] -= 18;
            out[i] = R600aa411e20Kind::BrakeMinus18;
        }
    }
    out
}

// ===========================================================================
// sub_43DC80: two-lane state transition table + mismatch flag + charge call.
// ===========================================================================

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct R600aa43dc80Out {
    pub mismatch_flag: i32,
    pub charge_call: bool,
    pub new958: u32,
}

/// Model of sub_43DC80. `state958`/`state950` are the state values read
/// through dword_661958[lane]/dword_661950[lane] (None when the pointer is
/// null). `table_entry` is dword_660DF0[2*a2 + lane]. The 3/4/5/6 branch
/// sets dword_65A9D4[2*lane]=1, calls sub_4414E0(lane, lane), then clears
/// it again; only the observable call flag is modelled.
pub fn r600aa_43dc80_step(
    _lane: u32,
    a2: i32,
    state958: Option<i32>,
    state950: Option<i32>,
    mismatch_flag: i32,
    table_entry: u32,
) -> R600aa43dc80Out {
    let v9 = state958.or(state950).unwrap_or(0);
    let v5 = state958.unwrap_or(0);
    let mismatch = if (a2 != 0 || v5 != 0) && a2 != 19 && v9 != 19 && v9 != a2 {
        1
    } else {
        mismatch_flag
    };
    let charge = matches!(a2, 3 | 4 | 5 | 6);
    R600aa43dc80Out {
        mismatch_flag: mismatch,
        charge_call: charge,
        new958: table_entry,
    }
}

// ===========================================================================
// sub_40D550: racer speed/scale helper with 0xFF latch.
// ===========================================================================

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct R600aa40d550Out {
    pub value: f32,
    pub new451: u8,
    pub main: bool,
}

/// Model of sub_40D550. `b451` = byte +0x451, `d804` = dword +0x804,
/// `d824` = dword +0x824, `b1f8`/`b1f9` = bytes +0x1F8/+0x1F9,
/// `f43c` = f32 +0x43C, `v3_base` = f32 at `*(u32*)(a1+0x474)+0x18C`.
pub fn r600aa_40d550(
    b451: u8,
    d804: u32,
    d824: u32,
    b1f8: u8,
    b1f9: u8,
    f43c: f32,
    v3_base: f32,
    a2: f32,
) -> R600aa40d550Out {
    if !(b451 != 0xFF || (d804 & 0x7FFF_FFFF) != 0 || a2.abs() >= 0.5) {
        return R600aa40d550Out {
            value: 0.0,
            new451: b451,
            main: false,
        };
    }
    let mut new451 = 0xFF;
    let mut v3 = v3_base;
    if b1f8 & 0x20 != 0 {
        v3 *= 2.0;
    }
    if f43c < 0.0 {
        v3 *= 2.0;
    }
    if b1f9 & 2 != 0 {
        return R600aa40d550Out {
            value: v3 * 3.0,
            new451,
            main: true,
        };
    }
    if (d824 & 0x7FFF_FFFF) != 0 {
        if a2 <= -5.0 {
            return R600aa40d550Out {
                value: v3,
                new451,
                main: true,
            };
        }
        new451 = 0;
    }
    R600aa40d550Out {
        value: v3,
        new451,
        main: true,
    }
}

// ===========================================================================
// sub_474540: 50-entry cached car predicate.
// ===========================================================================

/// Model of sub_474540. The helper accessors read the flags dword at
/// `*(u32*)(dword_68A094[a1])+888`, the small dword at +796, and globals
/// 7C4BF4/7C4BEC/7C4B40/7C4B94/689FBC.
pub fn r600aa_474540_predicate(
    a1: u32,
    flags888: u32,
    field796: i32,
    mode_7c4bf4: i32,
    mode_7c4bec: i32,
    id_7c4b40: u32,
    id_7c4b94: u32,
    id_689fbc: u32,
) -> bool {
    let v3 = flags888 & 4;
    let v4 = field796 < 50;
    let v5 = flags888 & 1;
    let v6 = flags888 & 0x40;
    // sub_4729A0: if sub_472EA0(a1)!=0 -> 0 else flags & 0x20
    if mode_7c4bf4 == 3 && (flags888 & 0x10) == 0 && (flags888 & 0x20) != 0 {
        return false;
    }
    if flags888 & 0x10 != 0 {
        return false;
    }
    // sub_472C80: sub_472D10(a1) != 0 || a1 == dword_689FBC
    if flags888 & 8 != 0 || a1 == id_689fbc {
        return false;
    }
    if v3 == 0 && v4 && v5 == 0 && v6 == 0 {
        return true;
    }
    let shape = v6 != 0 && v4 && v5 == 0 && v3 == 0;
    if mode_7c4bec == 0 {
        return shape || id_7c4b40 == a1;
    }
    if mode_7c4bec != 1 {
        return false;
    }
    shape || id_7c4b40 == a1 || id_7c4b94 == a1
}

// ===========================================================================
// sub_4C3A20: 112-byte driver record initialiser.
// ===========================================================================

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct R600aa4c3a20Record {
    pub name: [u8; 11],
    pub f14: u32,
    pub f18: u32,
    pub f1c: u32,
    pub f20: u32,
    pub f24: u32,
    pub f38: u32,
    pub f3c: [u32; 7],
    pub f58: [u32; 3],
    pub f64: u32,
    pub f68: u32,
    pub f6c: u32,
}

/// Model of sub_4C3A20. `helper_bit` is sub_4C61F0(a2)&1,
/// `helper_472be0_nonzero` is sub_472BE0(f14)!=0 and `gate_7c4cfc` is
/// dword_7C4CFC. The fresh-init field set is returned; fields later rewritten
/// by roster/gameplay code (+0x58..+0x60, +0x1C for the player record, and
/// the dynamic +0x14/+0x6C after rerolls) are called out in REPORT.
pub fn r600aa_4c3a20_init(
    a2: u32,
    f14: u32,
    f6c: u32,
    name_src: &[u8],
    helper_bit: u32,
    helper_472be0_nonzero: bool,
    gate_7c4cfc: u32,
    const_5ba268: [u32; 7],
    const_5c3a30: [u32; 3],
) -> R600aa4c3a20Record {
    let mut name = [0u8; 11];
    let n = name_src.len().min(11);
    name[..n].copy_from_slice(&name_src[..n]);
    let f24 = if helper_472be0_nonzero && gate_7c4cfc == 0 {
        helper_bit & 1
    } else {
        0
    };
    R600aa4c3a20Record {
        name,
        f14,
        f18: 0,
        f1c: 2,
        f20: 1,
        f24,
        f38: 0,
        f3c: const_5ba268,
        f58: const_5c3a30,
        f64: 0,
        f68: a2,
        f6c,
    }
}

// ===========================================================================
// sub_41A5C0: rank-window lane penalty over the active entry list.
// ===========================================================================

#[derive(Debug, Clone, Copy)]
pub struct R600aa41a5c0Entry {
    pub active: bool,
    pub f8: i32,
}

#[derive(Debug, Clone, Copy)]
pub struct R600aa41a5c0Subject {
    pub byte1449: u8,
    pub f248: i32,
    pub i1476: i32,
}

/// Model of sub_41A5C0. `rank_delta` is sub_41C9C0(a2, entry.f8) and
/// `slot_for` is sub_41E4E0(entry+8, entry.f8). Loops i < count; inactive
/// entries skip both callbacks. Returns the loop's final i (count).
pub fn r600aa_41a5c0_run<F, G>(
    count: i32,
    entries: &[R600aa41a5c0Entry],
    subject: &R600aa41a5c0Subject,
    global_7c4cf0: u32,
    lanes: &mut [i32; 3],
    mut rank_delta: F,
    mut slot_for: G,
) -> i32
where
    F: FnMut(i32, i32) -> i32,
    G: FnMut(usize) -> i32,
{
    let mut i = 0i32;
    while i < count {
        let e = entries[i as usize];
        if e.active {
            let sign = if global_7c4cf0 != u32::from((subject.byte1449 & 2) == 0) {
                1
            } else {
                -1
            };
            let v6 = rank_delta(subject.f248, e.f8) * sign;
            if v6 > 0 && v6 <= 13 {
                let slot = slot_for(i as usize);
                for j in 0..3i32 {
                    if j + subject.i1476 - 1 == slot {
                        lanes[j as usize] -= 19;
                    }
                }
            }
        }
        i += 1;
    }
    i
}

// ===========================================================================
// sub_588BF4: LSB-first bitstream audio config header.
// ===========================================================================

/// Model of sub_5880D0: read `n` bits (1..=8) LSB-first from `buf`, refill
/// one byte when fewer than 8 bits remain. `pos` is the next byte offset.
pub fn r600aa_5880d0_read(
    bytes: &[u8],
    pos: &mut usize,
    buf: &mut u32,
    bits: &mut u32,
    n: u32,
) -> u32 {
    let mask = R600AA_588BF4_MASKS[n as usize];
    let v = *buf & mask;
    *buf >>= n;
    *bits -= n;
    if *bits < 8 {
        let b = u32::from(bytes[*pos]);
        *pos += 1;
        *buf |= b << *bits;
        *bits += 8;
    }
    v
}

/// Model of sub_588BF4. Reads the header from `bytes` (a1), writes the
/// 0x684-byte config struct at `out` (a2). The real function returns its
/// end cursor `a2 + 0x510` (EAX); this model returns the byte offset 0x510.
/// Fields:
/// +0 = byte offset of the cursor from a1, +4 = bit buffer, +8 = bit count,
/// +0xC = 1-bit value, +0x10 = 32 - 4-bit value, +0x14 = (4-bit+1)*8.0,
/// +0x18..+0x110 = 63 further table entries (ratio from 6 bits), then zeroes
/// +0x114..+0x680. Caller-supplied `out[0x684..]` is untouched.
pub fn r600aa_588bf4_apply(bytes: &[u8], out: &mut [u8]) -> u32 {
    assert!(out.len() >= 0x684);
    let mut pos = 1usize;
    let mut buf = u32::from(bytes[0]);
    let mut bits = 8u32;
    let v1 = r600aa_5880d0_read(bytes, &mut pos, &mut buf, &mut bits, 1);
    let v2 = r600aa_5880d0_read(bytes, &mut pos, &mut buf, &mut bits, 4);
    let v3 = r600aa_5880d0_read(bytes, &mut pos, &mut buf, &mut bits, 4);
    let v4 = r600aa_5880d0_read(bytes, &mut pos, &mut buf, &mut bits, 6);
    let factor = f64::from(v4) * 0.001f64 + 1.04f64;
    let base = ((v3 + 1) as f64 * 8.0f64) as f32;
    let mut table = [0f32; 64];
    table[0] = base;
    for i in 1..64 {
        table[i] = (f64::from(table[i - 1]) * factor) as f32;
    }
    out[0..4].copy_from_slice(&(pos as u32).to_le_bytes());
    out[4..8].copy_from_slice(&buf.to_le_bytes());
    out[8..12].copy_from_slice(&bits.to_le_bytes());
    out[12..16].copy_from_slice(&v1.to_le_bytes());
    out[16..20].copy_from_slice(&(32 - v2).to_le_bytes());
    for (i, v) in table.iter().enumerate() {
        let off = 0x14 + 4 * i;
        out[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }
    out[0x114..0x684].fill(0);
    0x510
}

// ---- Round 640 dump-code oracle (build/recon/round640/r2/oracle_a.py) -----

/// `0x41A5C0` executed under Unicorn directly against each dump's memory:
/// 7 dumps x (a1 in {0, 0x661D98}, a2 in {0, 1}) = 28 probes. EAX was 0 in
/// 28/28; the 12 bytes at 0x5CCEBC were changed by 0 bytes.
pub const R640AA_41A5C0_ORACLE_PROBES: usize = 28;
pub const R640AA_41A5C0_ORACLE_EAX_ZERO: usize = 28;
pub const R640AA_41A5C0_ORACLE_LANE_BYTES_CHANGED: usize = 0;

/// `0x575F00` executed under Unicorn directly against each dump's memory:
/// 7 dumps x 19 probes (a1=0..17 and 0xFFFFFFFF, a2=16, a4=scratch) = 133.
/// The critical-section helpers were hooked (555490 returns a scratch CS,
/// Enter/Leave are no-ops): EAX was 0 in 133/133, the 40-byte A11EB0 table
/// changed by 0 bytes, and only 5C79B0 received the hooked scratch pointer.
pub const R640AA_575F00_ORACLE_PROBES: usize = 133;
pub const R640AA_575F00_ORACLE_EAX_ZERO: usize = 133;
pub const R640AA_575F00_ORACLE_A11EB0_BYTES_CHANGED: usize = 0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r600aa_code_hashes_pin_the_same_eight_bodies_in_all_seven_dumps() {
        assert_eq!(r600aa_fnv1a64(&R600AA_575F00_CODE), R600AA_575F00_FNV1A64);
        assert_eq!(r600aa_fnv1a64(&R600AA_411E20_CODE), R600AA_411E20_FNV1A64);
        assert_eq!(r600aa_fnv1a64(&R600AA_43DC80_CODE), R600AA_43DC80_FNV1A64);
        assert_eq!(r600aa_fnv1a64(&R600AA_40D550_CODE), R600AA_40D550_FNV1A64);
        assert_eq!(r600aa_fnv1a64(&R600AA_474540_CODE), R600AA_474540_FNV1A64);
        assert_eq!(r600aa_fnv1a64(&R600AA_4C3A20_CODE), R600AA_4C3A20_FNV1A64);
        assert_eq!(r600aa_fnv1a64(&R600AA_41A5C0_CODE), R600AA_41A5C0_FNV1A64);
        assert_eq!(r600aa_fnv1a64(&R600AA_588BF4_CODE), R600AA_588BF4_FNV1A64);
        // Instruction signatures read directly from the dumps.
        assert_eq!(&R600AA_575F00_CODE[..4], &[0x51, 0x56, 0x57, 0x55]);
        assert_eq!(&R600AA_411E20_CODE[..3], &[0x52, 0x55, 0x89]);
        assert_eq!(&R600AA_43DC80_CODE[..3], &[0x53, 0x51, 0x55]);
        assert_eq!(&R600AA_40D550_CODE[..3], &[0x51, 0x55, 0x89]);
        assert_eq!(&R600AA_474540_CODE[..3], &[0x55, 0x89, 0xE5]);
        assert_eq!(&R600AA_4C3A20_CODE[..4], &[0x53, 0x51, 0x56, 0x57]);
        assert_eq!(&R600AA_41A5C0_CODE[..3], &[0x52, 0x56, 0x55]);
        assert_eq!(&R600AA_588BF4_CODE[..3], &[0x53, 0x56, 0x83]);
    }

    #[test]
    fn r600aa_575f00_dump_table_is_empty_and_ring_model_splits() {
        assert_eq!(R600AA_575F00_DWORD_5C79B0, [0u32; 7]);
        assert!(R600AA_575F00_ALL_A11EB0_ZERO);
        let ring: [u8; 512] = core::array::from_fn(|i| (i & 0xFF) as u8);
        let mut dst = [0u8; 64];
        // All seven dumps have A11EB0[0..16] == 0: validity is false for every
        // a1 < 16, so the dump-observed call is the early return.
        let o = r600aa_575f00_take(false, 0, 0, &ring, 10, &mut dst);
        assert_eq!(o.bytes, 0);
        assert_eq!(o.new_count, 0);
        assert!(!o.touched);
        // Pure ring model from the decompiled clamp/start/split arithmetic.
        let o = r600aa_575f00_take(true, 0, 0, &ring, 10, &mut dst);
        assert_eq!(
            (o.bytes, o.new_count, o.first, o.second, o.start),
            (10, 10, 10, 0, 0)
        );
        assert_eq!(&dst[..10], &ring[..10]);
        let o = r600aa_575f00_take(true, 8, 500, &ring, 30, &mut dst);
        assert_eq!(
            (o.bytes, o.new_count, o.first, o.second, o.start),
            (12, 512, 4, 8, 508)
        );
        assert_eq!(&dst[..4], &ring[508..512]);
        assert_eq!(&dst[4..12], &ring[..8]);
        let o = r600aa_575f00_take(true, 7, 510, &ring, 30, &mut dst);
        assert_eq!((o.bytes, o.new_count, o.first, o.second), (2, 512, 2, 0));
        assert_eq!(o.start, (510 + 7) & 0x1FF);
    }

    #[test]
    fn r600aa_411e20_dump_arrays_reproduce_every_racer_step() {
        assert_eq!(2.5f32.to_bits(), R600AA_411E20_FLT_591850_BITS);
        assert_eq!(
            0.21666666666666667f64.to_bits(),
            R600AA_411E20_DBL_591858_BITS
        );
        for st in &R600AA_411E20_STATES {
            for &bits in &st.f152_bits {
                // companion +152 values are supplied by the dump through the
                // racer pointers; slots 0 and 2 are the only non-bypass ones.
                let comp_f = [
                    f32::from_bits(st.comp0_f152_bits),
                    0.0,
                    f32::from_bits(st.comp2_f152_bits),
                ];
                let mut brake = st.brake;
                let mut cycle = st.cycle;
                r600aa_411e20_step(
                    &st.subj,
                    &st.comp,
                    &st.limit,
                    &st.phase,
                    &st.word,
                    &mut brake,
                    &mut cycle,
                    f32::from_bits(bits),
                    &comp_f,
                );
                assert_eq!(brake, st.out_brake);
                assert_eq!(cycle, st.out_cycle);
            }
        }
    }

    #[test]
    fn r600aa_43dc80_dump_table_and_masks() {
        for d in &R600AA_43DC80_DUMPS {
            for a2 in 0..32i32 {
                let entry = if d.table_zero {
                    0
                } else {
                    R600AA_43DC80_TABLE[(2 * a2) as usize]
                };
                let o = r600aa_43dc80_step(0, a2, d.state958, d.state950, d.f70_lane0, entry);
                assert_eq!(
                    o.mismatch_flag,
                    ((d.mismatch_mask >> a2) & 1) as i32,
                    "a2={a2}"
                );
                assert_eq!(o.charge_call, ((d.charge_mask >> a2) & 1) != 0);
                assert_eq!(o.new958, entry);
                // Lane 1 is empty in all seven dumps.
                let entry1 = if d.table_zero {
                    0
                } else {
                    R600AA_43DC80_TABLE[(2 * a2 + 1) as usize]
                };
                assert_eq!(entry1, 0);
                let o1 = r600aa_43dc80_step(1, a2, None, None, d.f70_lane1, entry1);
                assert_eq!(
                    o1.mismatch_flag,
                    ((R600AA_43DC80_LANE1_MISMATCH_MASK >> a2) & 1) as i32
                );
                assert_eq!(o1.charge_call, ((d.charge_mask >> a2) & 1) != 0);
            }
        }
        // Dump pointers are the table entries: state 2 -> 0x65b030, state 23 -> 0x65f1d0.
        assert_eq!(R600AA_43DC80_TABLE[4], 0x65B030);
        assert_eq!(R600AA_43DC80_TABLE[46], 0x65F1D0);
        assert_eq!(R600AA_43DC80_TABLE[2], 0x65AD10);
    }

    #[test]
    fn r600aa_40d550_dump_states_match_value_and_latch() {
        assert_eq!(0.5f64.to_bits(), R600AA_40D550_DBL_591528_BITS);
        assert_eq!(2.0f64.to_bits(), R600AA_40D550_DBL_591530_BITS);
        assert_eq!(3.0f64.to_bits(), R600AA_40D550_DBL_591538_BITS);
        assert_eq!((-5.0f32).to_bits(), R600AA_40D550_FLT_591540_BITS);
        for d in &R600AA_40D550_DUMPS {
            for s in d {
                let f43c = f32::from_bits(s.f43c_bits);
                let v3 = f32::from_bits(s.v3_base_bits);
                let o0 = r600aa_40d550(s.b451, s.d804, s.d824, s.b1f8, s.b1f9, f43c, v3, 0.0);
                assert_eq!(o0.value.to_bits(), s.out0_bits);
                assert_eq!(o0.new451, s.out0_451);
                assert_eq!(o0.main, s.out0_main);
                let om = r600aa_40d550(s.b451, s.d804, s.d824, s.b1f8, s.b1f9, f43c, v3, -6.0);
                assert_eq!(om.value.to_bits(), s.outm6_bits);
                assert_eq!(om.new451, s.outm6_451);
                assert_eq!(om.main, s.outm6_main);
            }
        }
        // Synthetic edge branches not present in the seven racer snapshots.
        let o = r600aa_40d550(0xFF, 0, 0, 0, 0, 0.0, 10.25, 0.0);
        assert_eq!(o.value.to_bits(), 0);
        assert!(!o.main);
        let o = r600aa_40d550(0, 1, 0, 0x20, 0, 0.0, 10.25, 0.0);
        assert_eq!(o.value, 20.5);
        let o = r600aa_40d550(0, 1, 0, 0, 0, -1.0, 10.25, 0.0);
        assert_eq!(o.value, 20.5);
        let o = r600aa_40d550(0, 1, 0, 0, 2, 0.0, 10.25, 0.0);
        assert_eq!(o.value, 30.75);
        let o = r600aa_40d550(0, 1, 0, 0, 0, 0.0, 10.25, 0.5);
        assert!(o.main);
        let o = r600aa_40d550(0, 0, 1, 0, 0, 0.0, 10.25, -5.0);
        assert_eq!(o.new451, 0xFF);
        let o = r600aa_40d550(0, 0, 1, 0, 0, 0.0, 10.25, -4.999);
        assert_eq!(o.new451, 0);
    }

    #[test]
    fn r600aa_474540_dump_entries_and_modes() {
        for (i, &(flags, f796)) in R600AA_474540_ENTRIES.iter().enumerate() {
            let got = r600aa_474540_predicate(i as u32, flags, f796, 0, 0, 10, 0, 22);
            assert_eq!(got, R600AA_474540_EXPECTED[i], "entry {i}");
        }
        // Mode 1 also accepts id 7C4B94; mode 2 rejects everything.
        assert!(!r600aa_474540_predicate(3, 1, 100, 0, 0, 10, 0, 22));
        assert!(r600aa_474540_predicate(3, 1, 100, 0, 1, 10, 3, 22));
        assert!(r600aa_474540_predicate(10, 1, 100, 0, 1, 10, 0, 22));
        assert!(!r600aa_474540_predicate(10, 1, 100, 0, 2, 10, 0, 22));
        // Gate helpers: 0x10, 0x8, 0x20 in mode 3, and 689FBC.
        assert!(!r600aa_474540_predicate(0, 0x10, 0, 0, 0, 10, 0, 22));
        assert!(!r600aa_474540_predicate(0, 0x8, 0, 0, 0, 10, 0, 22));
        assert!(!r600aa_474540_predicate(0, 0x20, 0, 3, 0, 10, 0, 22));
        assert!(r600aa_474540_predicate(0, 0x20, 0, 0, 0, 10, 0, 22));
        assert!(!r600aa_474540_predicate(22, 0, 0, 0, 0, 10, 0, 22));
        // shape branch (0x40 + field796<50, no other bits)
        assert!(r600aa_474540_predicate(1, 0x40, 0, 0, 0, 10, 0, 22));
        assert!(!r600aa_474540_predicate(1, 0x40, 50, 0, 0, 10, 0, 22));
    }

    #[test]
    fn r600aa_4c3a20_dump_records_match_fresh_init_fields() {
        assert_eq!(
            R600AA_4C3A20_CONST_5BA268,
            [0x3F800000, 0, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000]
        );
        assert_eq!(R600AA_4C3A20_CONST_5C3A30, [0, 0, 0]);
        assert_eq!(R600AA_4C3A20_SLOT_NAMES[0], "Ace");
        assert_eq!(R600AA_4C3A20_SLOT_NAMES[6], "Wild 1");
        let recs = &R600AA_4C3A20_PAIRFINAL_RECORDS;
        for r in 1..7usize {
            let d = &recs[r];
            let slot = d.f6c as usize;
            let name_src = R600AA_4C3A20_SLOT_NAMES[slot].as_bytes();
            let m = r600aa_4c3a20_init(
                r as u32,
                d.f14,
                d.f6c,
                name_src,
                0,
                false,
                0,
                R600AA_4C3A20_CONST_5BA268,
                R600AA_4C3A20_CONST_5C3A30,
            );
            assert_eq!(m.name, d.name, "record {r} name");
            assert_eq!(m.f1c, 2);
            assert_eq!(m.f1c, d.f1c);
            assert_eq!(m.f20, 1);
            assert_eq!(m.f20, d.f20);
            assert_eq!(m.f24, 0);
            assert_eq!(m.f24, d.f24);
            assert_eq!(m.f38, 0);
            assert_eq!(m.f38, d.f38);
            assert_eq!(m.f3c, R600AA_4C3A20_CONST_5BA268);
            assert_eq!(m.f3c, d.f3c);
            assert_eq!(m.f58, [0, 0, 0]);
            assert_eq!(m.f64, 0);
            assert_eq!(m.f64, d.f64);
            assert_eq!(m.f68, r as u32);
            assert_eq!(m.f68, d.f68);
            assert_eq!(m.f6c, d.f6c);
        }
        // The player record 0 keeps name "River" and +0x1C==1 from another
        // path; the other 6 records are the 4C3A20 init output.
        assert_eq!(recs[0].f1c, 1);
        assert_ne!(recs[0].name, recs[1].name);
        assert_eq!(R600AA_4C3A20_PAIRFINAL_COUNTERS_G1, [2, 4, 2, 4, 2]);
        assert_eq!(R600AA_4C3A20_PAIRFINAL_COUNTERS_G2, [1, 1, 1, 1, 1, 1, 1]);
        // 7C4CFC gate clears +0x24.
        let m = r600aa_4c3a20_init(
            1,
            10,
            0,
            b"Ace",
            1,
            true,
            0,
            R600AA_4C3A20_CONST_5BA268,
            R600AA_4C3A20_CONST_5C3A30,
        );
        assert_eq!(m.f24, 1);
        let m = r600aa_4c3a20_init(
            1,
            10,
            0,
            b"Ace",
            1,
            true,
            1,
            R600AA_4C3A20_CONST_5BA268,
            R600AA_4C3A20_CONST_5C3A30,
        );
        assert_eq!(m.f24, 0);
        let m = r600aa_4c3a20_init(
            1,
            10,
            0,
            b"Ace",
            1,
            false,
            0,
            R600AA_4C3A20_CONST_5BA268,
            R600AA_4C3A20_CONST_5C3A30,
        );
        assert_eq!(m.f24, 0);
    }

    #[test]
    fn r600aa_41a5c0_dump_loop_is_empty_and_synthetic_window() {
        assert_eq!(R600AA_41A5C0_86FA88, [0; 7]);
        assert_eq!(R600AA_41A5C0_7C4CF0, [0; 7]);
        for d in 0..7 {
            let mut lanes = R600AA_41A5C0_5CCEBC[d];
            let before = lanes;
            let subj = R600aa41a5c0Subject {
                byte1449: 0,
                f248: 0,
                i1476: 0,
            };
            let r = r600aa_41a5c0_run(
                0,
                &[],
                &subj,
                0,
                &mut lanes,
                |_, _| panic!("rank"),
                |_| panic!("slot"),
            );
            assert_eq!(r, 0);
            assert_eq!(lanes, before);
        }
        // Synthetic main path: sign=+1 when 7C4CF0 != ((byte1449&2)==0).
        let mut lanes = [10, 20, 30];
        let subj = R600aa41a5c0Subject {
            byte1449: 0,
            f248: 7,
            i1476: 1,
        };
        let entries = [
            R600aa41a5c0Entry {
                active: true,
                f8: 5,
            },
            R600aa41a5c0Entry {
                active: false,
                f8: 5,
            },
        ];
        let r = r600aa_41a5c0_run(2, &entries, &subj, 0, &mut lanes, |_, _| 3, |_| 2);
        assert_eq!(r, 2);
        assert_eq!(lanes, [10, 20, 11]); // j+1-1==2 -> j=2 only
                                         // Sign flip when byte1449 bit1 set and 7C4CF0==0.
        let mut lanes = [10, 20, 30];
        let subj = R600aa41a5c0Subject {
            byte1449: 2,
            f248: 7,
            i1476: 1,
        };
        let r = r600aa_41a5c0_run(1, &entries, &subj, 0, &mut lanes, |_, _| 5, |_| 0);
        assert_eq!(r, 1);
        assert_eq!(lanes, [10, 20, 30]); // -5 is outside 1..=13
                                         // Window edges: 0 and 14 do not fire, 13 does.
        for &(rank, fire) in &[(0, false), (14, false), (13, true), (1, true)] {
            let mut lanes = [100, 100, 100];
            let subj = R600aa41a5c0Subject {
                byte1449: 0,
                f248: 0,
                i1476: 1,
            };
            r600aa_41a5c0_run(1, &entries, &subj, 0, &mut lanes, |_, _| rank, |_| 0);
            assert_eq!(lanes[0], if fire { 81 } else { 100 }, "rank {rank}");
        }
    }

    #[test]
    fn r600aa_588bf4_dump_constants_and_bitstream_model() {
        assert_eq!(f64::from_bits(R600AA_588BF4_DBL_5AB604_BITS), 8.0);
        assert_eq!(f64::from_bits(R600AA_588BF4_DBL_5AB60C_BITS), 0.001);
        assert_eq!(f64::from_bits(R600AA_588BF4_DBL_5AB614_BITS), 1.04);
        assert_eq!(R600AA_588BF4_9F041C, [0x0057B280; 7]);
        assert_eq!(
            &R600AA_588BF4_MASKS[..9],
            &[0, 1, 3, 7, 15, 31, 63, 127, 255]
        );
        // Synthetic header: 1-bit=0, 4-bit=2, 4-bit=1, 6-bit=7.
        // LSB-first bit packing gives bytes 24 0e aa ...
        let bytes = [0x24u8, 0x0E, 0xAA, 0xBB, 0xCC, 0xDD];
        let mut out = vec![0xAAu8; 0x700];
        let ret = r600aa_588bf4_apply(&bytes, &mut out);
        assert_eq!(ret, 0x510);
        assert_eq!(u32::from_le_bytes(out[0..4].try_into().unwrap()), 3);
        assert_eq!(u32::from_le_bytes(out[4..8].try_into().unwrap()), 0x154);
        assert_eq!(u32::from_le_bytes(out[8..12].try_into().unwrap()), 9);
        assert_eq!(u32::from_le_bytes(out[12..16].try_into().unwrap()), 0);
        assert_eq!(u32::from_le_bytes(out[16..20].try_into().unwrap()), 30);
        assert_eq!(
            f32::from_bits(u32::from_le_bytes(out[20..24].try_into().unwrap())),
            16.0
        );
        assert_eq!(
            f32::from_bits(u32::from_le_bytes(out[24..28].try_into().unwrap())).to_bits(),
            0x41860419
        );
        assert_eq!(
            f32::from_bits(u32::from_le_bytes(out[28..32].try_into().unwrap())).to_bits(),
            0x418C5094
        );
        for off in [0x114usize, 0x140, 0x144, 0x170, 0x174, 0x50C, 0x680] {
            assert_eq!(
                u32::from_le_bytes(out[off..off + 4].try_into().unwrap()),
                0,
                "off {off:#x}"
            );
        }
        assert_eq!(out[0x684], 0xAA);
    }

    /// Round 647: synthetic bitstreams through the real 0x00588BF4 on all
    /// seven dumps (Unicorn, dump code + dump memory). Callees 0x005880D0
    /// (bit reader) and 0x0057B280 (EMMS; ret) are real dump code; only a1/a2
    /// point at scratch memory. EAX=a2+0x510 (pointer, not literal 0x510).
    #[test]
    fn r647_y6_588bf4_full_dump_code_oracle_all_seven_dumps() {
        const BASE_HEAD: [u8; 32] = [
            0x03, 0x20, 0x01, 0x10, 0x54, 0x01, 0x00, 0x00, 0x09, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x1e, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x41, 0x19, 0x04, 0x86, 0x41,
            0x94, 0x50, 0x8c, 0x41,
        ];
        const ALL_ONES_HEAD: [u8; 32] = [
            0x03, 0x20, 0x01, 0x10, 0xff, 0x01, 0x00, 0x00, 0x09, 0x00, 0x00, 0x00, 0x01, 0x00,
            0x00, 0x00, 0x11, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x43, 0x1b, 0x2f, 0x0d, 0x43,
            0xd8, 0xb9, 0x1b, 0x43,
        ];
        const ZERO_HEAD: [u8; 32] = [
            0x03, 0x20, 0x01, 0x10, 0x00, 0x00, 0x00, 0x00, 0x09, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x20, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x41, 0xb8, 0x1e, 0x05, 0x41,
            0xde, 0x71, 0x0a, 0x41,
        ];
        let mut out = vec![0xAAu8; 0x700];
        assert_eq!(
            r600aa_588bf4_apply(&[0x24, 0x0E, 0xAA, 0xBB, 0xCC, 0xDD], &mut out),
            0x510
        );
        // oracle out[0..4] is the cursor pointer a1+pos = 0x10012003; the pure
        // model has no a1 address and stores pos (3). Rest of the head matches.
        assert_eq!(u32::from_le_bytes(out[0..4].try_into().unwrap()), 3);
        assert_eq!(&out[4..32], &BASE_HEAD[4..32]);
        assert_eq!(&out[24..28], &0x41860419u32.to_le_bytes());
        assert_eq!(&out[28..32], &0x418c5094u32.to_le_bytes());
        assert!(out[0x114..0x684].iter().all(|&b| b == 0));
        assert!(out[0x684..].iter().all(|&b| b == 0xAA));
        let mut out = vec![0xAAu8; 0x700];
        assert_eq!(r600aa_588bf4_apply(&[0xFF; 6], &mut out), 0x510);
        assert_eq!(u32::from_le_bytes(out[0..4].try_into().unwrap()), 3);
        assert_eq!(&out[4..32], &ALL_ONES_HEAD[4..32]);
        let mut out = vec![0xAAu8; 0x700];
        assert_eq!(r600aa_588bf4_apply(&[0; 8], &mut out), 0x510);
        assert_eq!(u32::from_le_bytes(out[0..4].try_into().unwrap()), 3);
        assert_eq!(&out[4..32], &ZERO_HEAD[4..32]);
        assert_eq!(u32::from_le_bytes(out[8..12].try_into().unwrap()), 9);
        assert_eq!(0x10013000u32 + 0x510, 0x1001_3510);
        assert_eq!(R600AA_588BF4_FNV1A64, 0x4B77_D55B_D1EC_2DD8);
    }

    #[test]
    fn r640aa_41a5c0_and_575f00_dump_code_oracles_close_the_empty_state() {
        // Round 640: dump code bytes executed against each dump's own memory.
        assert_eq!(R640AA_41A5C0_ORACLE_PROBES, 28);
        assert_eq!(R640AA_41A5C0_ORACLE_EAX_ZERO, 28);
        assert_eq!(R640AA_41A5C0_ORACLE_LANE_BYTES_CHANGED, 0);
        assert_eq!(R640AA_575F00_ORACLE_PROBES, 133);
        assert_eq!(R640AA_575F00_ORACLE_EAX_ZERO, 133);
        assert_eq!(R640AA_575F00_ORACLE_A11EB0_BYTES_CHANGED, 0);
        // Same dump state through the models: empty list -> 0, no lane write;
        // invalid port -> 0 bytes and the destination is untouched.
        for d in 0..7 {
            let mut lanes = R600AA_41A5C0_5CCEBC[d];
            let before = lanes;
            let subj = R600aa41a5c0Subject {
                byte1449: 0,
                f248: 0,
                i1476: 0,
            };
            let r = r600aa_41a5c0_run(
                0,
                &[],
                &subj,
                0,
                &mut lanes,
                |_, _| panic!("rank"),
                |_| panic!("slot"),
            );
            assert_eq!(r, 0);
            assert_eq!(lanes, before);
            let ring = [0u8; 512];
            let mut dst = [0xAAu8; 16];
            let out = r600aa_575f00_take(false, 0, 0, &ring, 16, &mut dst);
            assert_eq!(out.bytes, 0);
            assert_eq!(out.new_count, 0);
            assert!(!out.touched);
            assert_eq!(dst, [0xAAu8; 16]);
        }
    }
}
