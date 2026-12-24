//! Round 607 Batch BO -- dump-numeric alignment of eight 2-caller functions.
//!
//! Evidence: Hex-Rays decompilation (`re/decompiled/all/<EA>_sub_*.c`), the
//! matching x86-32 disassembly, the seven sparse full-process dumps addressed
//! via their `.full.bin.ranges.json` sidecars (pairfinal, gstatecheck,
//! gstatecheck2, inputlive, inputlive2, dialog, pause), and a Unicorn oracle
//! executing the dumped retail body against that dump's own mapped memory
//! (`build/recon/agent_round607/batch_bo/oracle_bo607.py`).
//!
//! | EA | function | status | dump observation |
//! |---|---|---|---|
//! | 0x4DE9B0 | `sub_4DE9B0` | verified | 19/38 calls on the two 19-dword records at 0x7C4724/0x7C4770/0x7C47BC; 6/7 dumps 0x81AB40/44/48=0x204/0x304/0x404, dialog still 0 (not called) |
//! | 0x53E770 | `sub_53E770` | verified | 4 x 32B quads at 0x5C3760 == oracle for the inferred final call (a1=0,a2=3,a3=330,a4=537,...,a7=-1); dialog variant a1=5,a2=2,a3=330,a4=441,a7=0x35FFFFFF; thresholds 0x680F78..0x680F94 |
//! | 0x45E640 | `sub_45E640` | verified | gate 0x729284: 6/7 = 1, dialog = 0; 20 descriptor names "PanT".."s_gl"; all 7 tables 0x681724.. are zero; oracle on dialog fills exact 20 x 5 u16 rows |
//! | 0x4ACC60 | `sub_4ACC60` | verified | live widget-table a1 records: Round 642 dump-code oracle on 635/637 callback-reached widgets reproduces geometry + type-0/4 rewrite + +116 alignment exactly (measured widths 49F240/52FD80/52FCB0 are the oracle numbers; dialog 20/21 GDI path unobserved) |
//! | 0x40E610 | `sub_40E610` | partial | all float constants @5CCA4C..5CCA74, 591660..591680, 7C4CF0=0, 48/48 racer byte +0x5A9 bit1=0/+0x1F8>>8=0, +0x834=0; oracle on inputlive/2 racer7 reproduces 0x5CCB44 bit-exact, 0x5CCB3C not; Round647: snapshot 0x2E0 is the 40E0A0-rotation fixed point of var20, 81C>1 predicate fixed in retail_align_upgrade54.rs, pre-call 0x43C not snapshotted |
//! | 0x4B8160 | `sub_4B8160` | verified (Round648) | 9/8-entry jump tables 0x4B811C/0x4B8140; 7/7 0x7C4D04=2; no live object (+0x10C callback) exists in the dumps. Round648 880-case dump-code oracle sweep (wait 0..10 x pending 0..9 x cb/st/pd) is identical on 7/7 dumps and matches r607bo_4b8160_step + call trace |
//! | 0x4927B0 | `sub_4927B0` | verified | 7/7 0x729398=5, 0x729288=0, 0x8ADA84=1, 0x68DB30=9; 0x72939C=0x68C870 in 6 dumps, 0x68C8D0 in dialog; Round 640: the dialog thread 26844 stack holds a live frame (ret 0x4C2BDF at 0x19FCD0, EBP 0x19FCBC, locals a1="setup", v29=1, v30=0, i=20, v35=0, v36=0x68DC4C, v37=100, v38=1, v40=-1) |
//! | 0x464C40 | `sub_464C40` | verified | 7/7 1225 B body pinned; Round652: empty-table dump-code oracle (v14=v15=0, 21 events, 25 calls); Round663: full-body dump-code oracle, oracle-based (scratch selector-3 Tiers index-1 record + CircDef rec1 mode/rows/cols): 9 scenarios x 7 dumps = 63 runs, ret=1; v14=2,v15=1 -> rows 0,1,2 and v19 (mode 0 [90,0,90,1,85,2,75,3,66,4,76,5]); mode 1 v29=4, 452D30 a4=2 (total-1), 4891C0 964,574,800,964,571,964,574,800; mode 2 counts cell==0; rows_m1_skip drops i=1 (cell -1); a3!=0 last column 452D30 / v14+v15-i; duplicate pass: displayed labels 90,90,85 -> sscanf 1 -> 489310(1,1) and 90,85,85 -> 2; the live Tiers table still only has index 0 (real 451060 short-reads, v12 is stale stack) -> oracle-based, not live-entry |
//!
//! No reference image, perceptual metric or parameter search is involved.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

include!("retail_dump_align607_bo_consts.rs");

/// The seven dumps used by every per-dump constant array, in array order.
pub const R607BO_DUMPS: [&str; 7] = crate::common::DUMPS;

/// 64-bit FNV-1a used to pin instruction bytes read from the dumps.
pub fn r607bo_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

// ===========================================================================
// sub_4DE9B0 @ 0x004DE9B0  -- verified
// ===========================================================================
//
// Disassembly (not the abbreviated decompiler listing) shows the real body:
//
//   p = sub_4E0330(dword_7C4BEC);     // returns &record[0] or &record[1]
//   p2 = p + 0x4C;                    // the next 19-dword record
//   emit_field_triplets(p,   FIELD_MAP,    swap = dword_7C4CF4 != 0);
//   if (dword_7C4BEC == 1) emit_field_triplets(p2, FIELD_MAP_19, swap);
//   dword_81AB40 = (f(7C3D10) << 8) + 0x204;
//   dword_81AB44 = (f(7C3D14) << 8) + 0x204;
//   dword_81AB48 = (f(7C3D18) << 8) + 0x204;
//
// with f(v) = v ? v-1 : 9, where each emitted pair is (eax=<slot id>,
// edx=record[dword index]) for sub_4DF780(eax, edx).
pub const R607BO_4DE9B0_FIELD_MAP: [(u32, usize); 19] = [
    (0, 1),
    (1, 0),
    (2, 2),
    (3, 3),
    (0x34, 9),
    (0x35, 7),
    (4, 4),
    (5, 8),
    (8, 5),
    (9, 6),
    (7, 10),
    (0xB, 11),
    (0xA, 12),
    (0x38, 13),
    (0x3A, 14),
    (6, 15),
    (0xC, 16),
    (0xD, 17),
    (0xE, 18),
];
/// The `4DED96` single block used when dword_7C4BEC != 1.  Its order is the
/// same as FIELD_MAP except that (10,12) precedes (11,11).
pub const R607BO_4DE9B0_FIELD_MAP_A: [(u32, usize); 19] = [
    (0, 1),
    (1, 0),
    (2, 2),
    (3, 3),
    (0x34, 9),
    (0x35, 7),
    (4, 4),
    (5, 8),
    (8, 5),
    (9, 6),
    (7, 10),
    (0xA, 12),
    (0xB, 11),
    (0x38, 13),
    (0x3A, 14),
    (6, 15),
    (0xC, 16),
    (0xD, 17),
    (0xE, 18),
];

pub const R607BO_4DE9B0_FIELD_MAP_19: [(u32, usize); 19] = [
    (0xF, 1),
    (0x10, 0),
    (0x11, 2),
    (0x12, 3),
    (0x36, 9),
    (0x37, 7),
    (0x13, 4),
    (0x14, 8),
    (0x17, 5),
    (0x18, 6),
    (0x16, 10),
    (0x1A, 11),
    (0x19, 12),
    (0x39, 13),
    (0x3B, 14),
    (0x15, 15),
    (0x1B, 16),
    (0x1C, 17),
    (0x1D, 18),
];

/// f(v) = v ? v-1 : 9 encoded as ((f(v) << 8) + 516) by the three tail stores.
pub fn r607bo_4de9b0_threshold(v: u32) -> u32 {
    let t = if v != 0 { v - 1 } else { 9 };
    (t << 8) + 516
}

pub fn r607bo_4de9b0_outputs(in_10: u32, in_14: u32, in_18: u32) -> [u32; 3] {
    [
        r607bo_4de9b0_threshold(in_10),
        r607bo_4de9b0_threshold(in_14),
        r607bo_4de9b0_threshold(in_18),
    ]
}

/// Number of sub_4DF780(eax, edx) call sites executed: mode 1 runs both the
/// base record block and the second block, otherwise only one block.
pub fn r607bo_4de9b0_call_count(mode_7c4bec: u32) -> usize {
    if mode_7c4bec == 1 {
        38
    } else {
        19
    }
}

fn r607bo_4de9b0_block(
    rec: &[u32; 19],
    map: &[(u32, usize); 19],
    swap_7c4cf4: bool,
) -> Vec<(u32, u32)> {
    let mut out = Vec::with_capacity(19);
    for (k, &(id, idx)) in map.iter().enumerate() {
        // dword_7C4CF4 != 0 flips the eax ids of the first two calls only;
        // the edx record indices stay (1,0): (1,rec[1]) then (0,rec[0]).
        let id = if k < 2 && swap_7c4cf4 {
            if k == 0 {
                map[1].0
            } else {
                map[0].0
            }
        } else {
            id
        };
        out.push((id, rec[idx]));
    }
    out
}

/// The exact (eax, edx) stream observed at sub_4DF780 in the oracle.
pub fn r607bo_4de9b0_schedule(
    mode_7c4bec: u32,
    swap_7c4cf4: bool,
    recs: &[[u32; 19]; 3],
) -> Vec<(u32, u32)> {
    if mode_7c4bec == 1 {
        let mut v = r607bo_4de9b0_block(&recs[1], &R607BO_4DE9B0_FIELD_MAP, swap_7c4cf4);
        v.extend(r607bo_4de9b0_block(
            &recs[2],
            &R607BO_4DE9B0_FIELD_MAP_19,
            swap_7c4cf4,
        ));
        v
    } else {
        r607bo_4de9b0_block(&recs[0], &R607BO_4DE9B0_FIELD_MAP_A, swap_7c4cf4)
    }
}

// ===========================================================================
// sub_53E770 @ 0x0053E770  -- verified
// ===========================================================================
//
// For i in 0..3*a6, j in 0..3*a5 it writes four 32-byte quads at 0x5C3760:
//   x0 = a4 + (32*j)/a5, y0 = a3 + (30*i)/a6
//   x1 = x0 + 32/a5,     y1 = y0 + 32/a6
//   quad0=(x0,y0), quad1=(x1,y0), quad2=(x1,y1), quad3=(x0,y1)
//   +0x10 = a7, +0x14 = visibility flag, +8/+0xC = 5C2EB4/5C2EB8 (unchanged)
// then sub_469170(1, dword_8B11E8[36*a2 + 12*i + 3*a1 + j]) and
// sub_454E60(&quad0, &quad1, &quad3, &quad2).
//
// Visibility flag (predicate in dump order):
//   selector(sel) < 0 or sel >= 680F94            -> 16
//   else: y<0 or y<680F80 -> 8; else y>680F84 -> 4
//         x<0 or x<680F78 -> 1; else x>680F7C -> 2
//   where selector = quad.+0xC, y = quad.+0x4, x = quad.+0x0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R607bo53e770Quad {
    pub x0: u32,
    pub y0: u32,
    pub x1: u32,
    pub y1: u32,
}

/// Bit-exact f32 conversion: the decompiled arithmetic is done as double then
/// stored into the f32 global; integer divisions happen in int before widening.
pub fn r607bo_53e770_quad(args: [u32; 7], i: u32, j: u32) -> R607bo53e770Quad {
    let a3 = args[2];
    let a4 = args[3];
    let a5 = args[4].max(1);
    let a6 = args[5].max(1);
    let x0 = (a4.wrapping_add((32 * j) / a5)) as f32;
    let y0 = (a3.wrapping_add((30 * i) / a6)) as f32;
    let x1 = x0 + ((32 / a5) as f32);
    let y1 = y0 + ((32 / a6) as f32);
    R607bo53e770Quad {
        x0: x0.to_bits(),
        y0: y0.to_bits(),
        x1: x1.to_bits(),
        y1: y1.to_bits(),
    }
}

pub fn r607bo_53e770_flag(sel_bits: u32, y_bits: u32, x_bits: u32, thr: [u32; 5]) -> u8 {
    let sel = f32::from_bits(sel_bits);
    let y = f32::from_bits(y_bits);
    let x = f32::from_bits(x_bits);
    let x_lo = f32::from_bits(thr[0]);
    let x_hi = f32::from_bits(thr[1]);
    let y_lo = f32::from_bits(thr[2]);
    let y_hi = f32::from_bits(thr[3]);
    let sel_hi = f32::from_bits(thr[4]);
    if sel < 0.0 || sel >= sel_hi {
        return 16;
    }
    let mut f = 0u8;
    if y < 0.0 || y < y_lo {
        f |= 8;
    } else if y > y_hi {
        f |= 4;
    }
    if x < 0.0 || x < x_lo {
        f |= 1;
    } else if x > x_hi {
        f |= 2;
    }
    f
}

/// Build the full 32 dword block of the final (i=3*a6-1, j=3*a5-1) tile.
/// `sel_bits` is the +0xC field (1.5259e-05 in every dump snapshot).
pub fn r607bo_53e770_last_block(
    args: [u32; 7],
    thr: [u32; 5],
    base_x_bits: u32,
    sel_bits: u32,
    uv: [[u32; 2]; 4],
) -> [u32; 32] {
    let a5 = args[4].max(1);
    let a6 = args[5].max(1);
    let q = r607bo_53e770_quad(args, 3 * a6 - 1, 3 * a5 - 1);
    let flags = [
        r607bo_53e770_flag(sel_bits, q.y0, q.x0, thr),
        r607bo_53e770_flag(sel_bits, q.y0, q.x1, thr),
        r607bo_53e770_flag(sel_bits, q.y1, q.x1, thr),
        r607bo_53e770_flag(sel_bits, q.y1, q.x0, thr),
    ];
    let xy = [(q.x0, q.y0), (q.x1, q.y0), (q.x1, q.y1), (q.x0, q.y1)];
    let mut out = [0u32; 32];
    for k in 0..4 {
        out[k * 8] = xy[k].0;
        out[k * 8 + 1] = xy[k].1;
        out[k * 8 + 2] = base_x_bits;
        out[k * 8 + 3] = sel_bits;
        out[k * 8 + 4] = args[6];
        out[k * 8 + 5] = u32::from(flags[k]);
        out[k * 8 + 6] = uv[k][0];
        out[k * 8 + 7] = uv[k][1];
    }
    out
}

// ===========================================================================
// sub_45E640 @ 0x0045E640  -- verified
// ===========================================================================
//
// if (dword_729284 != 0) return;              // gate
// 20 calls: sub_5346E0(eax=<literal 4-byte name>, edx=&out) -> eax=slot id
// for each: dword_681724 + 10*slot gets
//   [0] = d12 & 0xFFF, [1] = (d12 >> 16) & 0xFFF,
//   [2..3] = descriptor w4/w6, or fixed 21 (slots 11,12), 15 (slot 13),
//            16 (slots 14..19),
//   [4] = the sub_5346E0 return value.
// Slot order of the 20 lookups is 0..7, 9..19, then (only when
// dword_8287C0 & 1 == 0) slot 8 last.
pub fn r607bo_45e640_gate(dword_729284: u32) -> bool {
    dword_729284 == 0
}

pub fn r607bo_45e640_slot_order(flag_8287c0: u32) -> Vec<usize> {
    let mut v: Vec<usize> = (0..20).filter(|&i| i != 8).collect();
    if flag_8287c0 & 1 == 0 {
        v.push(8);
    }
    v
}

pub fn r607bo_45e640_row(
    slot: usize,
    d12: u32,
    desc_w4: u16,
    desc_w6: u16,
    call_index: u16,
) -> [u16; 5] {
    let (w2, w3) = match slot {
        11 | 12 => (21, 21),
        13 => (15, 15),
        14..=19 => (16, 16),
        _ => (desc_w4, desc_w6),
    };
    [
        (d12 & 0xFFF) as u16,
        ((d12 >> 16) & 0xFFF) as u16,
        w2,
        w3,
        call_index,
    ]
}

/// `descs[i] = [d12, w4, w6]` in call order (i = 0..19).
pub fn r607bo_45e640_table(descs: &[[u32; 3]; 20], flag_8287c0: u32) -> Vec<[u16; 5]> {
    let mut table = vec![[0u16; 5]; 20];
    for (ci, slot) in r607bo_45e640_slot_order(flag_8287c0)
        .into_iter()
        .enumerate()
    {
        let d = descs[ci];
        table[slot] = r607bo_45e640_row(slot, d[0], d[1] as u16, d[2] as u16, ci as u16);
    }
    table
}

// ===========================================================================
// sub_4ACC60 @ 0x004ACC60  -- geometry + type-0/4 rewrite + +116 alignment
// (Round 642: live widget-table oracle on 635/637 callback records)
// ===========================================================================
//
// Every list record in the dumps has the 20-row lookup tables; rows are read
// as four independent arrays with stride 72 bytes:
//   dword_5B8C2C[18*idx], dword_5B8C30[18*idx],
//   word_5B8C60[36*idx], word_5B8C64[36*idx], word_5B8C68[36*idx],
//   word_5B8C6C[36*idx]
// and written to the record as
//   +40 = in12 + w60 + dw2c            (or in12 - dw2c - w60 - 44 with bit
//                                         0x20 of byte +11 set)
//   +38 = in14 + w64 + dw30
//   +42 = w68, +44 = w6c
// The score path uses v42 = (double)count * 480.0 / 2160.0.
pub fn r607bo_4acc60_geometry(idx: usize, in12: u16, in14: u16, negate_0x20: bool) -> [u16; 4] {
    let row = R607BO_4ACC60_ROWS[idx];
    let dw2c = row[0] as u16;
    let dw30 = row[1] as u16;
    let w60 = row[2] as u16;
    let w64 = row[3] as u16;
    let w68 = row[4] as u16;
    let w6c = row[5] as u16;
    let out40 = if negate_0x20 {
        in12.wrapping_sub(dw2c).wrapping_sub(w60).wrapping_sub(44)
    } else {
        in12.wrapping_add(w60).wrapping_add(dw2c)
    };
    [out40, in14.wrapping_add(w64).wrapping_add(dw30), w68, w6c]
}

/// v33 = count1*480.0/2160.0; result = (int)(count2*480.0/2160.0 + v33).
pub fn r607bo_4acc60_score_y(first: u32, second: u32) -> u16 {
    let v33 = f64::from(first) * 480.0 / 2160.0;
    let v21 = f64::from(second) * 480.0 / 2160.0 + v33;
    (v21 as i32) as u16
}

/// The type-4 row height: (measure + 10) + flt_598328 (48.0) truncated.
pub fn r607bo_4acc60_type4_y(measure: u16) -> u16 {
    (i32::from(measure) + 10 + 48) as u16
}

/// Tail alignment on the record's +116 word (0 = left / keep, 1 = right,
/// 2 = centre) after the type-0/4 branch has written the measured width.
/// Type 4 with `dword_729284 != 0` additionally picks up the +5/+15.0
/// correction on the right-align path and the -5/-15.0 (= -20) rewrite on
/// the other two paths (see the Round-642 live-widget oracle outputs).
pub fn r607bo_4acc60_align_x(x: u16, width: u16, align: u16, typ: u16, mode: bool) -> u16 {
    match align {
        1 => {
            if typ == 4 && mode {
                x.wrapping_sub(width).wrapping_add(20)
            } else {
                x.wrapping_sub(width)
            }
        }
        2 => x.wrapping_sub(width / 2),
        _ => {
            if typ == 4 && mode {
                x.wrapping_sub(20)
            } else {
                x
            }
        }
    }
}

// ===========================================================================
// sub_40E610 @ 0x0040E610  -- partial (mode prologue + constant pin + one
//                                  oracle-matched output)
// ===========================================================================
//
// v45 = dword_7C4CF0 != ((byte[a1+1449] & 2) != 0) ? -1 : 1.
// Player-special branch: (byte[a1+505] & 2) != 0 && dword[a1+2048] == 1.
pub fn r607bo_40e610_v45(dword_7c4cf0: u32, byte_1449: u8) -> i32 {
    if dword_7c4cf0 != u32::from(byte_1449 & 2 != 0) {
        -1
    } else {
        1
    }
}

pub fn r607bo_40e610_player_special(byte_505: u8, dword_2048: u32) -> bool {
    (byte_505 & 2) != 0 && dword_2048 == 1
}

/// 1 + f32(a1+0x43C) * flt_591660 (0.0015), evaluated as the x87 sequence
/// does (wide multiply/add, single rounding to f32 on store).
pub fn r607bo_40e610_var18(accel_43c_bits: u32) -> u32 {
    let c = f32::from_bits(accel_43c_bits) as f64;
    let k = f32::from_bits(R607BO_40E610_591660_BITS) as f64;
    ((c * k + 1.0) as f32).to_bits()
}

// ---------------------------------------------------------------------------
// Round 649: observed-state bracket for the un-snapshotted pre-call +0x43C
// ---------------------------------------------------------------------------
//
// `build/recon/round649/oracle_40e610_solved.py` runs each dump's own
// 0x40E610 on racer7's dump state (inputlive / inputlive2) and injects only
// +0x43C — the one field not snapshotted at call time.  Inside the bracket
// below the dump's own code reproduces BOTH dumped globals bit-exact:
// 5CCB3C = 0xBF017549 / 0xBF178401 and 5CCB44 = 0x40E43DFA / 0x40E50766.
// The immediately adjacent bit patterns (OUTSIDE) give 5CCB3C off by one ULP.
// The snapshot's +0x43C (17.763952 / 17.738611, i.e. 0x418E1C93 / 0x418DE8AD)
// is the post-call value: running the oracle with it alone yields
// 5CCB3C = 0xBEE28EB1 / 0xBF0414CE while 5CCB44 stays exact.
pub const R607BO_649_40E610_PRE_43C_BRACKET: [[u32; 2]; 2] =
    [[0x42E7_0A58, 0x42E7_0A6C], [0x42EC_E212, 0x42EC_E21C]];
pub const R607BO_649_40E610_PRE_43C_OUTSIDE: [[u32; 2]; 2] =
    [[0x42E7_0A57, 0x42E7_0A6D], [0x42EC_E211, 0x42EC_E21D]];
pub const R607BO_649_40E610_SNAPSHOT_43C: [u32; 2] = [0x418E_1C93, 0x418D_E8AD];
pub const R607BO_649_40E610_ORACLE_5CCB3C: [u32; 2] = [0xBF01_7549, 0xBF17_8401];
pub const R607BO_649_40E610_ORACLE_5CCB44: [u32; 2] = [0x40E4_3DFA, 0x40E5_0766];
pub const R607BO_649_40E610_OUTSIDE_5CCB3C: [[u32; 2]; 2] =
    [[0xBF01_7548, 0xBF01_754A], [0xBF17_8400, 0xBF17_8402]];
pub const R607BO_649_40E610_ORACLE_VAR18: [[u32; 2]; 2] =
    [[0x3F96_2E0D, 0x3F96_2E0E], [0x3F96_BDA4, 0x3F96_BDA4]];
pub const R607BO_649_40E610_OUTSIDE_VAR18: [[u32; 2]; 2] =
    [[0x3F96_2E0C, 0x3F96_2E0F], [0x3F96_BDA3, 0x3F96_BDA5]];
pub const R607BO_649_40E610_LIVE_43C_5CCB3C: [u32; 2] = [0xBEE2_8EB1, 0xBF04_14CE];
pub const R607BO_649_40E610_SNAPSHOT_VAR18: [u32; 2] = [0x3F83_6922, 0x3F83_67E3];

// ===========================================================================
// sub_4B8160 @ 0x004B8160  -- verified (Round648 880-case dump-code oracle sweep)
// ===========================================================================
/// Return 0 when [a1+264]==0; return 1 when byte[a1+260]==0; otherwise
/// continue into the switch on [block+408]-1 (see the 9-entry jump table).
pub fn r607bo_4b8160_prefix(ptr_264: u32, byte_260: u8) -> i32 {
    if ptr_264 == 0 {
        0
    } else if byte_260 == 0 {
        1
    } else {
        -1
    }
}

// ---------------------------------------------------------------------------
// Round648 observed-state oracle: sub_4B8160 transition sweep
//
// `oracle_4b8160.py` runs the dumped 0x4B8160 body in Unicorn against the
// dump's own code + memory, with the a1 object on scratch (0x1001_0000) and
// the 416-byte working block on scratch (0x1001_1000).  All nine state
// functions / pending helpers / the +0x10C callback are recording stubs, so
// their return values are the probe inputs.  The 11 x 10 x 2 x 2 x 2 = 880
// sweep was run on all seven dumps: every row was identical across dumps.
//
// Per run: block+0x198 = wait_408, block+0x19C = pending_412,
// byte a1+0x104 = 1, a1+0x10C = callback, a1+0xE4 = 0x1111_1111,
// a1+0xE8 = a1+0xEC = 0.  The recorded tuple is
//   (wait,pending,flag260,a232,a236,ret, call sequence).
// ---------------------------------------------------------------------------
pub const R607BO_4B8160_ORACLE_A228: u32 = 0x1111_1111;
pub const R607BO_4B8160_ORACLE_SWEEP_ROWS: usize = 880;
pub const R607BO_4B8160_ORACLE_SWEEP_BYTES: usize = 45517;
pub const R607BO_4B8160_ORACLE_SWEEP_FNV64: u64 = 0x6765_6D8E_7E2D_CE79;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R607BO4B8160In {
    pub wait_408: u32,
    pub pending_412: u32,
    pub flag_260: bool,
    pub block_present: bool,
    pub callback_ret: bool,
    pub state_fn_ret: bool,
    pub pending_fn_ret: bool,
    pub a228: u32,
    pub a232: u32,
    pub a236: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R607BO4B8160Out {
    pub wait_408: u32,
    pub pending_412: u32,
    pub flag_260: bool,
    pub a232: u32,
    pub a236: u32,
    pub ret: i32,
    pub calls: Vec<&'static str>,
}

/// Pure transition model of the 0x4B8160 state machine as observed by the
/// 880-case dump-code sweep.  `calls` is the ordered stub trace
/// (setup, tick, callback, fn1..fn6, fail_cleanup, waitdone, pend6/7/8,
/// post9/post8).  A missing `state_fn_ret`/`pending_fn_ret` stands for a 0
/// return; `callback_ret` is the a1+0x10C callback's return.
pub fn r607bo_4b8160_step(i: &R607BO4B8160In) -> R607BO4B8160Out {
    let mut o = R607BO4B8160Out {
        wait_408: i.wait_408,
        pending_412: i.pending_412,
        flag_260: i.flag_260,
        a232: i.a232,
        a236: i.a236,
        ret: 1,
        calls: Vec::new(),
    };
    if !i.block_present {
        o.ret = 0;
        return o;
    }
    o.calls.push("setup");
    if !o.flag_260 {
        return o;
    }
    o.calls.push("tick");
    let w = o.wait_408;
    if (1..=9).contains(&w) {
        o.calls.push("callback");
        if w == 9 {
            if !i.callback_ret {
                o.flag_260 = false;
                o.ret = 0;
                return o;
            }
            o.wait_408 = 0;
            o.pending_412 = 8;
            r607bo_4b8160_pending(i, &mut o);
            return o;
        }
        if w <= 6 {
            if i.callback_ret {
                o.calls
                    .push(["fn1", "fn2", "fn3", "fn4", "fn5", "fn6"][(w - 1) as usize]);
                if i.state_fn_ret {
                    if w == 1 {
                        o.wait_408 = 2;
                    } else {
                        o.wait_408 = 0;
                        o.pending_412 = w - 1;
                    }
                    r607bo_4b8160_pending(i, &mut o);
                    return o;
                }
            }
            if w <= 5 {
                o.calls.push("fail_cleanup");
                o.flag_260 = false;
                o.ret = 0;
                return o;
            }
            // wait 6 with a failed callback/state function is the one
            // non-success path that jumps to wait 7 / pending 0 and returns 1.
            o.wait_408 = 7;
            o.pending_412 = 0;
            r607bo_4b8160_pending(i, &mut o);
            return o;
        }
        // wait 7, 8: callback only, then pending 6 / 7.
        if !i.callback_ret {
            o.flag_260 = false;
            o.ret = 0;
            return o;
        }
        o.wait_408 = 0;
        o.pending_412 = w - 1;
        r607bo_4b8160_pending(i, &mut o);
        return o;
    }
    // wait 0, 10, ... take the default arm: straight to the pending switch.
    r607bo_4b8160_pending(i, &mut o);
    o
}

fn r607bo_4b8160_pending(i: &R607BO4B8160In, o: &mut R607BO4B8160Out) {
    let p = o.pending_412;
    if (1..=5).contains(&p) {
        o.calls.extend_from_slice(&["tick", "waitdone"]);
        if !i.pending_fn_ret {
            return;
        }
        o.wait_408 = [3u32, 4, 5, 7, 7][(p - 1) as usize];
        o.pending_412 = 0;
        return;
    }
    if p == 6 {
        o.calls.push("pend6");
        if !i.pending_fn_ret {
            return;
        }
        o.a236 = 0xFFFF_FFFF;
        o.wait_408 = 8;
        o.pending_412 = 0;
        return;
    }
    if p == 7 {
        o.calls.push("pend7");
        if !i.pending_fn_ret {
            return;
        }
        o.calls.push("post9");
        o.wait_408 = 9;
        o.pending_412 = 0;
        return;
    }
    if p == 8 {
        o.calls.push("pend8");
        o.a236 = i.a228;
        if !i.pending_fn_ret {
            return;
        }
        o.a232 = i.a228;
        o.calls.push("post8");
        o.flag_260 = false;
        o.wait_408 = 0;
        o.pending_412 = 0;
    }
}

// ===========================================================================
// sub_4927B0 @ 0x004927B0  -- verified (Round 640 live dialog stack frame)
// ===========================================================================
pub const R607BO_4927B0_DEFAULT_MENU: u32 = 0x0068_C870;
pub const R607BO_4927B0_PROLOGUE_729398: u32 = 5;

/// Round 640 TEB/thread-stack scan: the dialog thread 26844 has stack
/// 0x0018_1000..0x001A_0000.  Its word at 0x0019_FCD0 is `0x004C_2BDF`, the
/// return address of the `call 0x4927B0` at 0x004C_2BDA (`e8 d1 fb fc ff`).
/// After the callee prologue (push ebx/ecx/esi/edi/ebp; mov ebp,esp;
/// sub esp,0x34) the saved EBP is 0x0019_FCBC.  The 13 dwords below are
/// `[ebp-0x34 ..= ebp-0x04]`, i.e. the decompiler's a1..v40 locals, as read
/// from the dialog dump.  They identify the live invocation:
///   a1 = 0x0059_8CA6 -> "setup", a2 = 0,
///   v29 = 1 (loop continues), v30 = 0 (inner while), i = 20 (zero loop did
///   20 iterations), v33 = 8, v34 = 0x0071_66F6, v35 = 0 (first outer pass
///   already ran), v36 = 0x0068_DC4C, v37 = 100, v38 = 1, v39 = 0,
///   v40 = -1 (sub_491990 returned 0xFFFF).
/// The dialog globals are 0x729398=5, 0x729288=0, 0x729290=0x0321D740,
/// 0x8ADA84=1, 0x68DB30=47, 0x72939C=0x0068_C8D0; 0x7293A0 = [0x0068_C870,
/// 0, .., 0] (the prologue zeroed 20 dwords, then the menu-stack push at
/// sub_4925B0 stored the default menu as element 0).
pub const R607BO_4927B0_DIALOG_THREAD: u32 = 26844;
pub const R607BO_4927B0_DIALOG_RET_SLOT: u32 = 0x0019_FCD0;
pub const R607BO_4927B0_DIALOG_RET_ADDR: u32 = 0x004C_2BDF;
pub const R607BO_4927B0_DIALOG_CALL_SITE: u32 = 0x004C_2BDA;
pub const R607BO_4927B0_DIALOG_CALL_BYTES: [u8; 5] = [0xE8, 0xD1, 0xFB, 0xFC, 0xFF];
pub const R607BO_4927B0_DIALOG_EBP: u32 = 0x0019_FCBC;
pub const R607BO_4927B0_DIALOG_LOCALS: [u32; 13] = [
    0x0059_8CA6, // a1 -> "setup"
    0x0000_0000, // a2
    0x0000_0001, // v29
    0x0000_0000, // v30
    0x0000_0014, // i (20)
    0x0000_0008, // v33
    0x0071_66F6, // v34
    0x0000_0000, // v35 (first outer pass consumed)
    0x0068_DC4C, // v36
    0x0000_0064, // v37 (100)
    0x0000_0001, // v38
    0x0000_0000, // v39
    0xFFFF_FFFF, // v40
];
/// Saved registers at EBP: [EBP]=old EBP, then EDI, ESI, ECX, EBX.
pub const R607BO_4927B0_DIALOG_SAVED_REGS: [u32; 5] =
    [0x0019_FD4C, 0x0019_FD10, 0x005B_9D10, 0x0019_FD9C, 0];
/// Dialog prologue-finished menu-stack array: index 0 holds the default menu.
pub const R607BO_4927B0_DIALOG_7293A0: [u32; 20] = [
    0x0068_C870,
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
    0,
    0,
    0,
    0,
    0,
    0,
    0,
    0,
];

pub fn r607bo_4927b0_menu_ptr(a2: u32) -> u32 {
    if a2 == 0 {
        R607BO_4927B0_DEFAULT_MENU
    } else {
        a2
    }
}

// ===========================================================================
// sub_464C40 @ 0x00464C40  -- partial (Round651 correction)
// ===========================================================================
//
// Round646 read the 4651A0 row table as a runtime stay:
//   word_5B26DC[1] = 698 = 1 + 0x2B9, word_5B26DC[2] = 0  -> "v9 = 2".
// Round651 checked nfs4.exe .data: those exact bytes are the static initial
// image loaded at process start (VA 0x5B26DC = [0x0178, 0x02BA, 0, ...],
// word_5B26DE = 0x02BA, word_5B26F2 = [1, 0, ...]).  All seven dumps are
// byte-identical to that image there, so the same bytes are produced by
// "never called" and by "v9=2, v10=0 ran and wrote them back".
//
// Hence the caller stay cannot prove the call instant; the remaining dump
// evidence for sub_464C40 is the 1225-byte body pin plus the static call
// site/argument `sub_464C40(dword_5B2740=0x6C11B4, edx=-1, ebx=0)`
// (`0x46527d..0x465282`).  A full-memory scan of all seven dumps
// (`build/recon/round651/scan_464c40_static.py`) finds the Tiers 8880 B
// record, TierDef record 1 (108 B) and CircDef record 1 (336 B) only once
// each, inside the CDB table image itself: no stack/heap residue of the
// call-instant 8880 B v12 exists in any of the 304 TEB stacks.
pub const R607BO_464C40_STATIC_ROW_5B26DC: [u16; 8] = [0x0178, 0x02BA, 0, 0, 0, 0, 0, 0];
pub const R607BO_464C40_STATIC_WORD_5B26DE: u16 = 0x02BA;
pub const R607BO_464C40_STATIC_FLAGS_5B26F2: [u16; 8] = [1, 0, 0, 0, 0, 0, 0, 0];
/// 4651A0 loop result for (v9, v10) = (2, 0): starts from the initial image,
/// writes index 1 = 1+697 and the index-2 terminator.
pub const R607BO_464C40_ROW_AFTER_V9_2_V10_0: [u16; 3] = [0x0178, 0x02BA, 0];

/// Reproduces the 4651A0 flush loop (`0x4651f7..0x465250`).
pub fn r607bo_4651a0_row_after(row: &mut [u16; 8], flags: &mut [u16; 8], v9: u16, v10: i32) {
    let mut i: usize = 1;
    while i < usize::from(v9) {
        row[i] = (i + 697) as u16;
        flags[i] = (i as i32 - 1 < v10) as u16;
        i += 1;
    }
    if usize::from(v9) < row.len() {
        row[usize::from(v9)] = 0;
    }
    if usize::from(v9) < flags.len() {
        flags[usize::from(v9)] = 0;
    }
}

// ===========================================================================
// sub_464C40 Round652 c0: full-body dump-code oracle with a scratch v12
// Tiers record (row stays partial)
// ===========================================================================
//
// Round650 ran the 1225 B body with only the CRT fseek/fread layer replaced;
// its zeroed stack made v12 = 0, so both 451120 key probes fell through the
// whole TierDef/CircDef tables (126 events, 24 helper calls).  Round652
// repeats that oracle on all seven dumps with the one missing stack input
// filled in: v12 = the 8880 B Tiers record the dump's own FILE buffer holds.
//
// The record truly present in memory is only the first 4096 B (the stdio
// FILE buffer, 7/7 sha256 bd1b0e3a...; Round648).  Reading 8880 B straight
// from the FILE._ptr address 0x1C6A70 picks up 423..463 nonzero bytes of
// neighbouring heap in every dump, so the oracle reconstructs the record as
// 4096 dump bytes + 4784 zero bytes -- which equals the on-disk Tiers.CDB
// (only dwords 0..2 are nonzero: [7, 1, 8880]).
//
// With that v12 the whole body runs deterministically on 7/7 dumps:
//   ret = 1; 21 events (14 fseek/fread); 25 helper calls; 30 segment skips.
//   v13[0] = v12[1] = 1 -> 451120(selector 5) finds TierDef record 1 at
//   index 1 (108 B); its dword13 = 1 -> 451150(selector 6) finds CircDef
//   record 1 (336 B): dword1 = 0 (mode 0), dword3 = 3 (rows), dword4 = 5
//   (columns-1), dword5 = 2, dword6 = 2.  476460 returns v26 = 0.
//   452DA0 then accumulates 3 rows x score(0)=30 = 90 into each of the six
//   columns: v19 = [(90,0),(90,1),...,(90,5),0,0,0,0], v33 = 5 (columns-1).
//   v14 = v12[0x1B50] = 0 and v15 = v12[0x1B5C] = 0, so the main
//   `for (i = 0; v15 + v14 > i; ++i)` loop runs zero times: no 489410 /
//   489200 / 473580 / 489280 / 489850 call occurs.
//   Then 489910 x5 (489580 x6, one of them the final call), 488F30 x1,
//   and 453090 x4 all with v17 = the CircDef record 1 (mode 0).
//   The 0x6C11B4 list widget words +0x84/+0xD4/+0x100/+0x140 and
//   0x682368[3] are unchanged (same as the dumps).
//
// This is NOT closure: the real selector-3 lookup starts at index 1 and the
// Tiers table has only one 8880 B record, so the real fread short-reads and
// leaves v12 as whatever stale stack was there.  The dump's Tiers record is a
// scratch scenario, not the observed call-instant v12; and with v14=v15=0 it
// only exercises the empty-row path.  Row stays partial.
pub const R652_464C40_ORACLE_DUMPS: usize = 7;
pub const R652_464C40_ORACLE_EVENTS: usize = 21;
pub const R652_464C40_ORACLE_FSEEK_FREAD: usize = 14;
pub const R652_464C40_ORACLE_CALLS: usize = 25;
pub const R652_464C40_EVENTS_SHA256: &str =
    "8edab251ba49fdc8de9a2504faff38d2fc8f4752387664b90f423e378fe1c049";
pub const R652_464C40_CALLS_SHA256: &str =
    "1e9404f150c22d6431766725eead3b5890a63da8d7eb6cd409c4e47a973f0da0";
/// dialog only: the two `453090` calls carry a stale EDX (0x686B7C8 /
/// 0x686B888) instead of 0; 453090 returns `[eax+4]` and never reads EDX, so
/// the mask below zeroes EDX for 453090 before cross-dump comparison.
pub const R652_464C40_CALLS_SHA256_DIALOG: &str =
    "da95f1314cf4ae3a13891e5d606775ed43aba98b1c17dbf47f1c75263086f93f";
/// `bd1b0e3a...` = sha256 of the 4096 B stdio FILE-buffer prefix of the Tiers
/// record in every dump (Round648); the remaining 4784 B are zero on disk.
pub const R652_464C40_FILE_BUFFER_SHA256: &str =
    "bd1b0e3ac66f6f0197bec83def0004c1640de1d6f850e05799c3926f53bbc76a";
pub const R652_464C40_FILE_BUFFER_LEN: usize = 4096;
pub const R652_464C40_RECORD_LEN: usize = 8880;
pub const R652_464C40_RECORD_HEADER: [u32; 3] = [7, 1, 8880];
/// `v18` = TierDef record 1 (dword0 = 1 == v12[1], dword13 = 1).
pub const R652_464C40_TIERDEF_REC1: [u32; 27] = [
    1, 1869772101, 1851876720, 1970230304, 114, 0, 0, 0, 0, 0, 0, 1, 2, 1, 2, 0, 0, 0, 0, 2, 0, 0,
    2, 0, 0, 2, 0,
];
/// `v17` = CircDef record 1: mode = dword1 = 0, rows = dword3 = 3,
/// columns-1 = dword4 = 5, dwords 5,6 = 2,2 (the rest are floats).
pub const R652_464C40_CIRCDEF_REC1: [u32; 20] = [
    1, 0, 0, 3, 5, 2, 2, 0, 1167867904, 1163575296, 1159479296, 1153138688, 1150681088, 1120403456,
    0, 0, 0, 0, 0, 0,
];
/// 452DA0's column accumulators: six columns x (3 rows * score(0)=30) = 90.
pub const R652_464C40_V19_ACC: [u32; 16] = [90, 0, 90, 1, 90, 2, 90, 3, 90, 4, 90, 5, 0, 0, 0, 0];
pub const R652_464C40_V33: i32 = 5;
pub const R652_464C40_V26: i32 = 0;
pub const R652_464C40_V14: i32 = 0;
pub const R652_464C40_V15: i32 = 0;
/// Helper call counts of the injected-record oracle, sorted by address.
pub const R652_464C40_HELPER_COUNTS: [(u32, u32); 10] = [
    (0x488fb0, 1),
    (0x464bb0, 1),
    (0x451120, 3),
    (0x451150, 2),
    (0x453090, 4),
    (0x489740, 1),
    (0x452da0, 1),
    (0x489910, 5),
    (0x489580, 6),
    (0x488f30, 1),
];
/// The 25 helper call addresses in order (args are hashed in the oracle JSON).
pub const R652_464C40_CALL_ADDRS: [u32; 25] = [
    0x488fb0, 0x464bb0, 0x451120, 0x451120, 0x451150, 0x453090, 0x489740, 0x452da0, 0x451120,
    0x451150, 0x453090, 0x489910, 0x489580, 0x489910, 0x489580, 0x489910, 0x489580, 0x453090,
    0x489910, 0x489580, 0x489910, 0x489580, 0x453090, 0x488f30, 0x489580,
];
/// 488FB0 clears the 0x6C11B4 list and the body is skipped; the only
/// loop-shaped helpers (489410/489200/473580/489280/489850/489310) never run.
pub const R652_464C40_LOOP_HELPERS: [u32; 6] =
    [0x489410, 0x489200, 0x473580, 0x489280, 0x489850, 0x489310];

// ===========================================================================
// sub_464C40 Round663: full-body dump-code oracle with scratch Tiers rows
// ===========================================================================
//
// Round652 supplied v12 from the dump's own Tiers.CDB record (4096 B FILE
// buffer + zero tail): that produced the empty-table path only (v14 = v15 =
// 0, mode 0, zero loop iterations).  The main loop and the 489410 / 489200 /
// 473580 / 489280 / 4891C0 / 489310 / 488FF0 / 54DA18 rendering and
// duplicate-rank paths were never executed.
//
// Round663 serves the *same* dump code a scratch selector-3 Tiers record at
// index 1 (the tables only hold index 0).  451060(&7C4B80=1, &7C4CE0=1, v12)
// then succeeds and 476460 returns record[2] = v26 = 0.  Record layout used
// by the dump code (disassembly 0x452DA0 / 0x452D30):
//   dword0 = 1 (lookup key), dword1 = 1 (TierDef key), dword2 = v26 (0),
//   row j cell k = dword 3 + 16*j + k (64-byte rows, 8 rows fit in the
//   512-byte block v26<<9); 452DA0 accumulates score(cell) from the 16-bit
//   table at 5B87F6 (30,25,20,16,12,8,4,0) or counts cell == 0 for mode 2;
//   452D30 reads selected row a4, column a3 - the same grid;
//   v14 = dword 0x1B50, v15 = dword 0x1B5C.
// CircDef record 1 is patched only in dword1 (mode), dword3 (rows = 4) and
// dword4 (columns - 1 = 5): row 3 starts at -1, so 4530B0 returns 3 and the
// model's last row is 3 - 1 = 2.
//
// Nine scenarios x seven dumps, all through the dump's untouched body with
// only fseek/fread replaced (helpers are the dump's own code):
//   rows_m0 / rows_m0_nq / rows_m0_dup2  mode 0, v14=2, v15=1
//   rows_m1                              mode 1 (4891C0 964 / 800 highlight)
//   rows_m2                              mode 2 (cell == 0 counting)
//   rows_m0_v23 / rows_m1_v23            edx=2, ebx=1 (465110 call shape:
//                                        a3 != 0 last-column block)
//   rows_m1_sel0                         edx=0, ebx=1: v29 = 6, `v34 != 0`
//                                        false -> "%d" of v14+v15-i
//   rows_m1_skip                         selected-row cell == -1 -> continue
//                                        (no 489410 for i = 1)
//
// Numeric closure (7/7 dumps, v14=2, v15=1, total = row_count = 3):
//   rows_m0:      v19 = [90,0, 90,1, 85,2, 75,3, 66,4, 76,5]; rows 0,1,2;
//                 489280("%d", v19[2i]) = 90,90,85; 4891C0 = 571,572,573,572
//   rows_m0_nq:   v19 = [76,0, 85,1, 80,2, 71,3, 80,4, 71,5]; rows 0,1,2
//   rows_m0_dup2: v19 = [90,0, 85,1, 85,2, 90,3, 90,4, 90,5]; displayed
//                 labels 90,85,85 -> duplicate at i=2 uses previous rank
//                 "2nd" -> sscanf 2 -> 489310(2,2) -> 4891C0(573)
//   rows_m1:      v29 = 4; 452D30 a4 = 2 for all 6 calls; 4891C0 =
//                 964,574,800,964,571,964,574,800 (800 when v29-1 == v30)
//   rows_m2:      v19 = [3,0, 1,1, 2,2, 1,3, 2,4, 2,5]
//   rows_m1_skip: 489410 only i=0,2; 452D30 (a3,a4) = (0,2),(0,2),(1,2),(2,2),(2,2)
//   rows_m1_sel0: v29 = 6; 452D30 a4 = 0; last-column "%d" = 3,2,1
//   rows_m0_v23:  3 x 452D30(a4=2) + 3 x 489280 format-4 values 0,0,0
//   rows_m1_v23:  9 x 452D30(a4=2) + format-4 3,0,3
//
// This is an oracle-based (scratch input) closure, not a live-entry one:
// the seven dumps' Tiers tables still contain only index 0, so the real
// 451060 short-reads and v12 is stale stack.  Same standard as Round652 c1
// 4651A0.  Row status: verified (Round663).
pub const R663_464C40_ORACLE_DUMPS: usize = 7;
pub const R663_464C40_ORACLE_SCENARIOS: usize = 9;
pub const R663_464C40_ORACLE_RUNS: usize = 63;
pub const R663_464C40_V14: i32 = 2;
pub const R663_464C40_V15: i32 = 1;
pub const R663_464C40_TOTAL_ROWS: i32 = 3;
pub const R663_464C40_CIRCDEF_ROWS: i32 = 4;
pub const R663_464C40_COLS_MINUS1: i32 = 5;
pub const R663_464C40_SCENARIO_NAMES: [&str; 9] = [
    "rows_m0",
    "rows_m0_nq",
    "rows_m0_dup2",
    "rows_m1",
    "rows_m2",
    "rows_m0_v23",
    "rows_m1_v23",
    "rows_m1_sel0",
    "rows_m1_skip",
];
/// Accumulator v19 after 452DA0, mode 0 (value, column) pairs.
pub const R663_464C40_V19_M0: [i32; 12] = [90, 0, 90, 1, 85, 2, 75, 3, 66, 4, 76, 5];
pub const R663_464C40_V19_M0_NQ: [i32; 12] = [76, 0, 85, 1, 80, 2, 71, 3, 80, 4, 71, 5];
pub const R663_464C40_V19_M0_DUP2: [i32; 12] = [90, 0, 85, 1, 85, 2, 90, 3, 90, 4, 90, 5];
pub const R663_464C40_V19_M1: [i32; 12] = [62, 0, 75, 1, 66, 2, 80, 3, 80, 4, 65, 5];
pub const R663_464C40_V19_M2: [i32; 12] = [3, 0, 1, 1, 2, 2, 1, 3, 2, 4, 2, 5];
pub const R663_464C40_V19_M1_SEL0: [i32; 12] = [16, 0, 25, 1, 20, 2, 30, 3, 20, 4, 25, 5];
pub const R663_464C40_V19_M1_SKIP: [i32; 12] = [75, 0, 50, 1, 50, 2, 50, 3, 50, 4, 50, 5];
/// 452D30 (a3 = column, a4 = selected row) call sequence, mode 1.
pub const R663_464C40_D30_M1: [(i32, i32); 6] = [(0, 2), (0, 2), (1, 2), (1, 2), (2, 2), (2, 2)];
pub const R663_464C40_D30_M1_SEL0: [(i32, i32); 6] =
    [(0, 0), (0, 0), (1, 0), (1, 0), (2, 0), (2, 0)];
pub const R663_464C40_D30_M1_SKIP: [(i32, i32); 5] = [(0, 2), (0, 2), (1, 2), (2, 2), (2, 2)];
pub const R663_464C40_D30_M0_V23: [(i32, i32); 3] = [(0, 2), (1, 2), (2, 2)];
pub const R663_464C40_D30_M1_V23: [(i32, i32); 9] = [
    (0, 2),
    (0, 2),
    (0, 2),
    (1, 2),
    (1, 2),
    (1, 2),
    (2, 2),
    (2, 2),
    (2, 2),
];
/// 4891C0 text ids (mode 1: 964 = blank rank column, v30 + 571 = "Nth",
/// 800 = highlighted when v29 - 1 == v30; mode 0/2: 571 + row, plus the
/// dedupe rank + 571 from 489310).
pub const R663_464C40_C4891C0_M1: [i32; 8] = [964, 574, 800, 964, 571, 964, 574, 800];
pub const R663_464C40_C4891C0_M1_SEL0: [i32; 6] = [964, 574, 964, 572, 964, 573];
pub const R663_464C40_C4891C0_M0: [i32; 4] = [571, 572, 573, 572];
pub const R663_464C40_C4891C0_M0_DUP2: [i32; 4] = [571, 572, 573, 573];
/// sscanf("%d") outputs in the duplicate loop, in call order.
pub const R663_464C40_SSCANF_M0: [i32; 5] = [90, 90, 1, 85, 90];
pub const R663_464C40_SSCANF_M0_DUP2: [i32; 5] = [85, 90, 85, 85, 2];
pub const R663_464C40_SSCANF_M0_NQ: [i32; 4] = [80, 85, 76, 80];
pub const R663_464C40_SSCANF_M2: [i32; 4] = [2, 3, 1, 2];
/// 488FF0 strings in the duplicate loop, in call order.
pub const R663_464C40_LABELS_M0: [&str; 5] = ["90", "90", "1st", "85", "90"];
pub const R663_464C40_LABELS_M0_DUP2: [&str; 5] = ["85", "90", "85", "85", "2nd"];
pub const R663_464C40_LABELS_M0_NQ: [&str; 4] = ["80", "85", "76", "80"];
pub const R663_464C40_LABELS_M2: [&str; 4] = ["2", "3", "1", "2"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r607bo_code_pins_match_all_seven_dump_hashes() {
        assert_eq!(
            r607bo_fnv1a64(&R607BO_4B8160_CODE),
            R607BO_4B8160_CODE_FNV1A64
        );
        assert_eq!(
            r607bo_fnv1a64(&R607BO_53E770_CODE),
            R607BO_53E770_CODE_FNV1A64
        );
        assert_eq!(
            r607bo_fnv1a64(&R607BO_45E640_CODE),
            R607BO_45E640_CODE_FNV1A64
        );
        assert_eq!(
            r607bo_fnv1a64(&R607BO_4927B0_CODE),
            R607BO_4927B0_CODE_FNV1A64
        );
        assert_eq!(
            r607bo_fnv1a64(&R607BO_4ACC60_CODE),
            R607BO_4ACC60_CODE_FNV1A64
        );
        assert_eq!(
            r607bo_fnv1a64(&R607BO_4DE9B0_CODE),
            R607BO_4DE9B0_CODE_FNV1A64
        );
        assert_eq!(
            r607bo_fnv1a64(&R607BO_40E610_CODE),
            R607BO_40E610_CODE_FNV1A64
        );
        assert_eq!(
            r607bo_fnv1a64(&R607BO_464C40_CODE),
            R607BO_464C40_CODE_FNV1A64
        );
        assert_eq!(
            [
                R607BO_4B8160_CODE.len(),
                R607BO_53E770_CODE.len(),
                R607BO_45E640_CODE.len(),
                R607BO_4927B0_CODE.len(),
                R607BO_4ACC60_CODE.len(),
                R607BO_4DE9B0_CODE.len(),
                R607BO_40E610_CODE.len(),
                R607BO_464C40_CODE.len(),
            ],
            [1899, 1797, 1790, 1694, 1609, 1439, 1424, 1225]
        );
        for s in [
            R607BO_4B8160_CODE_SHA256,
            R607BO_53E770_CODE_SHA256,
            R607BO_45E640_CODE_SHA256,
            R607BO_4927B0_CODE_SHA256,
            R607BO_4ACC60_CODE_SHA256,
            R607BO_4DE9B0_CODE_SHA256,
            R607BO_40E610_CODE_SHA256,
            R607BO_464C40_CODE_SHA256,
        ] {
            assert_eq!(s.len(), 64);
        }
    }

    // ---------------------------------------------------------------------
    #[test]
    fn r607bo_4de9b0_dump_thresholds_and_call_counts() {
        assert_eq!(R607BO_4DE9B0_7C3D10, [1, 1, 1, 1, 1, 1, 1]);
        assert_eq!(R607BO_4DE9B0_7C3D14, [2, 2, 2, 2, 2, 2, 2]);
        assert_eq!(R607BO_4DE9B0_7C3D18, [3, 3, 3, 3, 3, 3, 3]);
        assert_eq!(R607BO_4DE9B0_7C4BEC, [0; 7]);
        assert_eq!(R607BO_4DE9B0_7C4CF4, [0; 7]);
        for i in 0..7 {
            let got = r607bo_4de9b0_outputs(
                R607BO_4DE9B0_7C3D10[i],
                R607BO_4DE9B0_7C3D14[i],
                R607BO_4DE9B0_7C3D18[i],
            );
            assert_eq!(got, [0x204, 0x304, 0x404]);
            // Six snapshots had already run the body; dialog's (index 5)
            // saved outputs are still zero, i.e. the call is what writes them.
            if i != 5 {
                assert_eq!(got, R607BO_4DE9B0_DUMP_OUT[i]);
            } else {
                assert_eq!(R607BO_4DE9B0_DUMP_OUT[i], [0, 0, 0]);
            }
            assert_eq!(r607bo_4de9b0_call_count(R607BO_4DE9B0_7C4BEC[i]), 19);
            assert_eq!(r607bo_4de9b0_call_count(1), 38);
        }
        // threshold fuzz: v==0 and v==10 both fall back to 9 -> 9<<8+516=2820
        assert_eq!(r607bo_4de9b0_threshold(0), 2820);
        assert_eq!(r607bo_4de9b0_threshold(10), 2820);
        assert_eq!(r607bo_4de9b0_threshold(1), 516);
        assert_eq!(r607bo_4de9b0_threshold(4), 1284);
        // oracle probes: patch 7C3D10=0, 7C3D14=10, 7C3D18=1 -> 2820,2820,516
        assert_eq!(r607bo_4de9b0_outputs(0, 10, 1), [2820, 2820, 516]);
    }

    #[test]
    fn r607bo_4de9b0_schedule_matches_dump_records_and_oracle() {
        // 7/7 dumps carry the same three 19-dword records at
        // 0x7C4724 / 0x7C4770 / 0x7C47BC.
        let r = &R607BO_4DE9B0_RECORDS;
        assert_eq!(r[0][0], 0x0080_FF01);
        assert_eq!(r[1][0], 0x0080_FF01);
        assert_eq!(r[2][0], 0x0000_4D04);
        assert_eq!(r[0][18], 0x4B00_2504);
        assert_eq!(r[1][9], 0x4500_1204);
        assert_eq!(r[2][1], 0x0000_4B04);

        let base = r607bo_4de9b0_schedule(0, false, r);
        assert_eq!(base.len(), 19);
        let want_base: Vec<(u32, u32)> = R607BO_4DE9B0_CALLS_PAIRFINAL
            .iter()
            .map(|x| (x[0], x[1]))
            .collect();
        assert_eq!(base, want_base);

        let m1 = r607bo_4de9b0_schedule(1, false, r);
        assert_eq!(m1.len(), 38);
        let want_m1: Vec<(u32, u32)> = R607BO_4DE9B0_CALLS_MODE1
            .iter()
            .map(|x| (x[0], x[1]))
            .collect();
        assert_eq!(m1, want_m1);

        let sw = r607bo_4de9b0_schedule(0, true, r);
        assert_eq!(sw.len(), 19);
        let want_sw: Vec<(u32, u32)> = R607BO_4DE9B0_CALLS_SWAP_7C4CF4
            .iter()
            .map(|x| (x[0], x[1]))
            .collect();
        assert_eq!(sw, want_sw);
        assert_eq!(sw[0], (1, r[0][1]));
        assert_eq!(sw[1], (0, r[0][0]));

        let m1s = r607bo_4de9b0_schedule(1, true, r);
        let want_m1s: Vec<(u32, u32)> = R607BO_4DE9B0_CALLS_MODE1_SWAP
            .iter()
            .map(|x| (x[0], x[1]))
            .collect();
        assert_eq!(m1s, want_m1s);
    }

    // ---------------------------------------------------------------------
    #[test]
    fn r607bo_53e770_block_matches_pairfinal_and_dialog_dump_state() {
        let default_args = R607BO_53E770_DEFAULT_ARGS;
        let pair_thr = R607BO_53E770_THRESH_PAIRFINAL;
        assert_eq!(
            pair_thr,
            [
                0x0000_0000,
                0x4570_0000,
                0x42F0_0000,
                0x44FF_0000,
                0x3F80_0000
            ]
        );
        let built = r607bo_53e770_last_block(
            default_args,
            pair_thr,
            R607BO_53E770_BLOCK_PAIRFINAL[2],
            R607BO_53E770_BLOCK_PAIRFINAL[3],
            [
                [0, 0],
                [0x3F80_0000, 0],
                [0x3F80_0000, 0x3F80_0000],
                [0, 0x3F80_0000],
            ],
        );
        assert_eq!(built, R607BO_53E770_BLOCK_PAIRFINAL);
        assert_eq!(built[0], 0x4416_4000); // 601.0
        assert_eq!(built[1], 0x43C3_0000); // 390.0
        assert_eq!(built[8], 0x441E_4000); // 633.0
        assert_eq!(built[17], 0x43D3_0000); // 422.0
        assert_eq!(&built[5..6], &[0][..]); // all four flags are 0

        let dialog_args = R607BO_53E770_DIALOG_ARGS;
        let dialog_thr = R607BO_53E770_THRESH_DIALOG;
        let dbuilt = r607bo_53e770_last_block(
            dialog_args,
            dialog_thr,
            R607BO_53E770_BLOCK_DIALOG[2],
            R607BO_53E770_BLOCK_DIALOG[3],
            [
                [0, 0],
                [0x3F80_0000, 0],
                [0x3F80_0000, 0x3F80_0000],
                [0, 0x3F80_0000],
            ],
        );
        assert_eq!(dbuilt, R607BO_53E770_BLOCK_DIALOG);
        assert_eq!(dbuilt[0], 505.0f32.to_bits());
        assert_eq!(dbuilt[4], 0x35FF_FFFF); // a7
        assert_eq!(dbuilt[8], 537.0f32.to_bits());
        // dialog thresholds: xhi=640, ylo=0, yhi=480
        assert_eq!(
            dialog_thr,
            [
                0x0000_0000,
                0x4420_0000,
                0x0000_0000,
                0x43F0_0000,
                0x3F80_0000
            ]
        );
    }

    #[test]
    fn r607bo_53e770_469170_argument_indices_match_oracle() {
        // pairfinal args (a1,a2)=(0,3): 36*3 + 12*i + j; dialog (5,2): 87+12*i+j
        for (args, calls) in [
            ((0u32, 3u32), &R607BO_53E770_CALLS49_PAIRFINAL),
            ((5u32, 2u32), &R607BO_53E770_CALLS49_DIALOG),
        ] {
            let (a1, a2) = args;
            let mut k = 0usize;
            for i in 0..3u32 {
                for j in 0..3u32 {
                    let idx = (36 * a2 + 12 * i + 3 * a1 + j) as usize;
                    assert_eq!(R607BO_53E770_TABLE_8B11E8[idx], calls[k][1]);
                    assert!(calls[k][0] == 1);
                    assert_eq!(
                        idx,
                        72 * a2 as usize / 2 + 12 * i as usize + 3 * a1 as usize + j as usize
                    );
                    k += 1;
                }
            }
            assert_eq!(k, 9);
        }
        assert_eq!(R607BO_53E770_TABLE_8B11E8[108], 4373);
        assert_eq!(R607BO_53E770_TABLE_8B11E8[87], 4352);
    }

    #[test]
    fn r607bo_53e770_flag_thresholds_and_probe() {
        let pair_thr = R607BO_53E770_THRESH_PAIRFINAL;
        // xhi=600 probe (oracle): all four corners carry bit 2 (value 2).
        let mut probe = pair_thr;
        probe[1] = 600.0f32.to_bits();
        let q = r607bo_53e770_quad(R607BO_53E770_DEFAULT_ARGS, 2, 2);
        let sel = R607BO_53E770_BLOCK_PAIRFINAL[3];
        assert_eq!(r607bo_53e770_flag(sel, q.y0, q.x0, probe), 2);
        assert_eq!(r607bo_53e770_flag(sel, q.y0, q.x1, probe), 2);
        assert_eq!(r607bo_53e770_flag(sel, q.y1, q.x1, probe), 2);
        assert_eq!(r607bo_53e770_flag(sel, q.y1, q.x0, probe), 2);
        assert_eq!(r607bo_53e770_flag(sel, q.y0, q.x0, pair_thr), 0);
        // selector >= 1.0 -> 16; y<0 -> 8 | ...; y > 2040 -> 4; x>3840 -> 2.
        assert_eq!(
            r607bo_53e770_flag(1.0f32.to_bits(), q.y0, q.x0, pair_thr),
            16
        );
        assert_eq!(
            r607bo_53e770_flag(sel, (-1.0f32).to_bits(), q.x0, pair_thr),
            8
        );
        assert_eq!(
            r607bo_53e770_flag(sel, 2041.0f32.to_bits(), q.x0, pair_thr),
            4
        );
        assert_eq!(
            r607bo_53e770_flag(sel, q.y0, 3841.0f32.to_bits(), pair_thr),
            2
        );
    }

    // ---------------------------------------------------------------------
    #[test]
    fn r607bo_45e640_gate_and_empty_tables_from_dump() {
        assert_eq!(R607BO_45E640_GATE_729284, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(
            R607BO_45E640_DUMP_TABLE_NONZERO,
            [false, false, false, false, false, false, false]
        );
        // Only the dialog snapshot (index 5) has the gate open (729284 == 0).
        for (i, &g) in R607BO_45E640_GATE_729284.iter().enumerate() {
            assert_eq!(r607bo_45e640_gate(g), i == 5);
        }
        assert_eq!(R607BO_45E640_NAMES.len(), 20);
        assert_eq!(R607BO_45E640_NAMES[0], "PanT");
        assert_eq!(R607BO_45E640_NAMES[19], "s_gl");
    }

    #[test]
    fn r607bo_45e640_oracle_table_is_reproduced_row_for_row() {
        let built = r607bo_45e640_table(&R607BO_45E640_ORACLE_DESC, 8);
        assert_eq!(built.len(), 20);
        for slot in 0..20 {
            assert_eq!(built[slot], R607BO_45E640_ORACLE_TABLE[slot]);
        }
        assert_eq!(built[0], [2560, 4044, 36864, 32768, 0]);
        assert_eq!(built[8], [3651, 4045, 36921, 32863, 19]);
        assert_eq!(built[11], [1194, 4046, 21, 21, 10]);
        assert_eq!(built[13], [1740, 4060, 15, 15, 12]);
        assert_eq!(built[14], [2013, 4063, 16, 16, 13]);
        // write order: 0..7, 9..19, then 8 last; with bit0 set slot 8 is skipped
        let order = r607bo_45e640_slot_order(8);
        assert_eq!(order.len(), 20);
        assert_eq!(order[8], 9);
        assert_eq!(order[19], 8);
        assert_eq!(r607bo_45e640_slot_order(9).len(), 19);
        // w4 column == call order index; w0/w1 are 12-bit slices of d12
        let d = R607BO_45E640_ORACLE_DESC[19];
        assert_eq!((d[0] & 0xFFF) as u16, 3651);
        assert_eq!(((d[0] >> 16) & 0xFFF) as u16, 4045);
    }

    // ---------------------------------------------------------------------
    #[test]
    fn r607bo_4acc60_dump_tables_and_geometry() {
        assert_eq!(R607BO_4ACC60_ROWS.len(), 20);
        assert_eq!(R607BO_4ACC60_ROWS[0], [0, 0, 0, 0, 0, 29]);
        assert_eq!(R607BO_4ACC60_ROWS[5], [260, 448, 0, 65534, 140, 29]);
        assert_eq!(R607BO_4ACC60_ROWS[9], [0x205, 0x1C7, 4, 65534, 122, 20]);
        // geometry: in12=100, in14=200 on table row 5
        assert_eq!(
            r607bo_4acc60_geometry(5, 100, 200, false),
            [360, 646, 140, 29]
        );
        assert_eq!(
            r607bo_4acc60_geometry(5, 100, 200, true),
            [65332, 646, 140, 29]
        );
        // dump constants: 480.0 (f64 0x407E000000000000), 2160.0 @853A9C
        assert_eq!(R607BO_4ACC60_598328_BITS, 0x4240_0000); // 48.0
        assert_eq!(R607BO_4ACC60_598338_BITS, 0x4170_0000); // 15.0
        assert_eq!(R607BO_4ACC60_59833C_BITS, 0xC170_0000); // -15.0
        assert_eq!(f64::from_bits(R607BO_4ACC60_DBL_598330_BITS), 480.0);
        assert_eq!(R607BO_4ACC60_DWORD_853A9C_DUMP, 2160);
        assert_eq!(r607bo_4acc60_score_y(9, 18), 6);
        assert_eq!(r607bo_4acc60_score_y(0, 0), 0);
        assert_eq!(r607bo_4acc60_type4_y(7), 65);
    }

    /// Round 642 live-widget oracle (`build/recon/round642/oracle_4acc60.py`):
    /// the 280-byte widget tables of all seven dumps carry 4ACC60 at +0x4C and
    /// 4AD2B0 at +0x54; records reached by that callback are real `a1`
    /// arguments.  Executing the dump's own 0x4ACC60 on 635/637 of them
    /// (race 71 each: 67 type 0, 3 type 4, 1 type 7; dialog 211: 192 type 0,
    /// 8 type 1, 5 type 3, one each 5..10; dialog widgets 20/21 hit the GDI
    /// font path 0x77B37000 and are not observed) reproduces
    /// `r607bo_4acc60_geometry` followed by the type-0/4 rewrite and
    /// `r607bo_4acc60_align_x` exactly.  The measured widths and the
    /// 49F240/52FD80/52FCB0 results below are the oracle's own numbers.
    #[test]
    fn r607bo_4acc60_live_widget_oracle_matches_geometry_and_alignment() {
        // (type, in12, in14, negate_0x20, align@+116, mode_729284_1,
        //  observed measure, score first, score second, [38,40,42,44] after)
        let cases: [(u16, u16, u16, bool, u16, bool, u16, u32, u32, [u16; 4]); 13] = [
            // race type 4: align left / centre / right (pairfinal widgets 0..2)
            (4, 64, 440, false, 0, true, 43, 0, 0, [437, 48, 101, 23]),
            (4, 320, 440, false, 2, true, 54, 0, 0, [437, 268, 112, 23]),
            (4, 550, 440, false, 1, true, 20, 0, 0, [437, 496, 78, 23]),
            // race type 0: align left / centre / right (pairfinal 3, 14, 20)
            (0, 230, 110, false, 0, true, 60, 103, 0, [110, 230, 60, 22]),
            (0, 320, 440, false, 2, true, 54, 103, 0, [440, 293, 54, 22]),
            (0, 290, 313, false, 1, true, 88, 103, 0, [313, 202, 88, 22]),
            // pause: same texts give 49F240 widths 35/32 and 52FD80=62
            (0, 230, 110, false, 0, true, 35, 62, 0, [110, 230, 35, 13]),
            (0, 320, 440, false, 2, true, 32, 62, 0, [440, 304, 32, 13]),
            // dialog mode 0: geometry only (types 1, 3, 8, 0 with measure 0)
            (1, 6, 90, false, 0, false, 0, 0, 0, [90, 6, 153, 22]),
            (3, 19, 335, false, 0, false, 0, 0, 0, [335, 19, 132, 22]),
            (8, 0, 0, false, 0, false, 0, 0, 0, [451, 401, 122, 25]),
            (0, 5, 173, false, 0, false, 0, 0, 0, [173, 5, 0, 29]),
            // race type 7: no type rewrite, geometry is the final layout
            (7, 0, 0, false, 0, true, 0, 0, 0, [453, 521, 124, 20]),
        ];
        for (typ, in12, in14, neg, align, mode, measure, first, second, expected) in cases {
            let g = r607bo_4acc60_geometry(typ as usize, in12, in14, neg);
            let mut out = [g[1], g[0], g[2], g[3]];
            if typ == 4 && mode {
                let y = r607bo_4acc60_type4_y(measure);
                out[0] = out[0].wrapping_sub(1);
                out[1] = r607bo_4acc60_align_x(out[1], y, align, typ, mode);
                out[2] = y;
                out[3] = 23;
            } else if typ == 0 && mode {
                out[1] = r607bo_4acc60_align_x(out[1], measure, align, typ, mode);
                out[2] = measure;
                out[3] = r607bo_4acc60_score_y(first, second);
            } else if typ == 0 {
                out[2] = measure;
            }
            assert_eq!(out, expected, "live widget type {typ}");
        }
        // 49F240 widths in the two dumps: pairfinal 60/54/88 (52FD80=103),
        // pause 35/32 (52FD80=62); 52FD80 is the score_y `first` input.
        assert_eq!(r607bo_4acc60_score_y(103, 0), 22);
        assert_eq!(r607bo_4acc60_score_y(62, 0), 13);
    }

    // ---------------------------------------------------------------------
    #[test]
    fn r607bo_40e610_dump_constants_and_mode_prologue() {
        assert_eq!(R607BO_40E610_7C4CF0, [0; 7]);
        assert_eq!(R607BO_40E610_ALL8_505_ZERO, [true; 7]);
        assert_eq!(R607BO_40E610_ALL8_5A9_BIT1_ZERO, [true; 7]);
        // v45 = 1 for dword_7C4CF0 == 0 and byte 1449 bit1 == 0 (all racers)
        for i in 0..7 {
            assert_eq!(R607BO_40E610_7C4CF0[i], 0);
            assert_eq!(r607bo_40e610_v45(0, 0), 1);
            assert!(!r607bo_40e610_player_special(0, 0));
        }
        assert_eq!(r607bo_40e610_v45(0, 2), -1);
        assert!(r607bo_40e610_player_special(2, 1));
        // field constants read from all seven dumps
        assert_eq!(R607BO_40E610_5CCA54_BITS, 0x4218_0000); // 38.0
        assert_eq!(R607BO_40E610_5CCA58_BITS, 0x4080_0000); // 4.0
        assert_eq!(R607BO_40E610_5CCA5C_BITS, 0x4020_0000); // 2.5
        assert_eq!(R607BO_40E610_5CCA60_BITS, 0x3F4C_CCCD); // 0.8
        assert_eq!(R607BO_40E610_591660_BITS, 0x3AC4_9BA6); // 0.0015
        assert_eq!(f64::from_bits(R607BO_40E610_591670_BITS), 0.25);
        assert_eq!(f64::from_bits(R607BO_40E610_591680_BITS), 0.15);
        // 1 + 17.7639 * 0.0015 = 1.0266459 = 0x3F836922 (oracle intermediate)
        assert_eq!(r607bo_40e610_var18(0x418E_1C93), 0x3F83_6922);
    }

    // ---------------------------------------------------------------------
    #[test]
    fn r607bo_4b8160_jump_tables_and_prefix_gate() {
        assert_eq!(R607BO_4B8160_JT1.len(), 9);
        assert_eq!(R607BO_4B8160_JT2.len(), 8);
        assert_eq!(R607BO_4B8160_JT1[0], 0x004B_81D2);
        assert_eq!(R607BO_4B8160_JT1[8], 0x004B_8577);
        assert_eq!(R607BO_4B8160_JT2[0], 0x004B_85D6);
        assert_eq!(R607BO_4B8160_JT2[7], 0x004B_882D);
        for t in R607BO_4B8160_JT1.iter().chain(R607BO_4B8160_JT2.iter()) {
            assert!(*t >= 0x004B_8160 && *t < 0x004B_88C4);
        }
        assert_eq!(R607BO_4B8160_7C4D04, [2; 7]);
        assert_eq!(r607bo_4b8160_prefix(0, 0), 0);
        assert_eq!(r607bo_4b8160_prefix(0, 1), 0);
        assert_eq!(r607bo_4b8160_prefix(1, 0), 1);
        assert_eq!(r607bo_4b8160_prefix(1, 1), -1);
    }

    #[test]
    fn r607bo_4927b0_dump_prologue_globals() {
        assert_eq!(R607BO_4927B0_729398, [5; 7]);
        assert_eq!(R607BO_4927B0_729288, [0; 7]);
        assert_eq!(R607BO_4927B0_8ADA84, [1; 7]);
        assert_eq!(R607BO_4927B0_68DB30, [9, 9, 9, 9, 9, 47, 9]);
        assert_eq!(R607BO_4927B0_72939C[0], 0x0068_C870);
        assert_eq!(R607BO_4927B0_72939C[5], 0x0068_C8D0);
        assert_eq!(r607bo_4927b0_menu_ptr(0), R607BO_4927B0_DEFAULT_MENU);
        assert_eq!(r607bo_4927b0_menu_ptr(0x1234), 0x1234);
    }

    #[test]
    fn r640_r6_4927b0_dialog_live_stack_frame_closes_loop_state() {
        // Return address 0x004C2BDF belongs to the documented call at 0x4C2BDA.
        assert_eq!(R607BO_4927B0_DIALOG_CALL_BYTES[0], 0xE8);
        let rel = i32::from_le_bytes([
            R607BO_4927B0_DIALOG_CALL_BYTES[1],
            R607BO_4927B0_DIALOG_CALL_BYTES[2],
            R607BO_4927B0_DIALOG_CALL_BYTES[3],
            R607BO_4927B0_DIALOG_CALL_BYTES[4],
        ]);
        assert_eq!(
            (R607BO_4927B0_DIALOG_CALL_SITE as i32 + 5).wrapping_add(rel) as u32,
            0x0049_27B0
        );
        assert_eq!(
            R607BO_4927B0_DIALOG_CALL_SITE + 5,
            R607BO_4927B0_DIALOG_RET_ADDR
        );
        // EBP - 0x34 is the base of the 13 observed locals, ending at EBP-4.
        assert_eq!(
            R607BO_4927B0_DIALOG_EBP - 0x34 + 4 * 12,
            R607BO_4927B0_DIALOG_EBP - 4
        );
        let l = R607BO_4927B0_DIALOG_LOCALS;
        assert_eq!(l[0], 0x0059_8CA6); // "setup\0" in the dump
        assert_eq!(l[1], 0);
        assert_eq!((l[2], l[3]), (1, 0)); // v29/v30: inside inner while
        assert_eq!(l[4], 20); // zero loop finished i=20
        assert_eq!((l[5], l[6], l[7]), (8, 0x0071_66F6, 0)); // v33/v34/v35
        assert_eq!((l[8], l[9], l[10]), (0x0068_DC4C, 100, 1));
        assert_eq!((l[11], l[12]), (0, 0xFFFF_FFFF));
        // The menu stack array was zeroed by the prologue and then pushed.
        assert_eq!(R607BO_4927B0_DIALOG_7293A0[0], R607BO_4927B0_DEFAULT_MENU);
        for &x in &R607BO_4927B0_DIALOG_7293A0[1..] {
            assert_eq!(x, 0);
        }
        // Saved EBP points higher in the same thread stack.
        assert!(R607BO_4927B0_DIALOG_SAVED_REGS[0] > R607BO_4927B0_DIALOG_EBP);
        assert_eq!(R607BO_4927B0_DIALOG_THREAD, 26844);
    }
    #[test]
    fn r648_4b8160_state_machine_sweep_matches_dump_code_oracle() {
        use std::fmt::Write as _;
        let mk = |wait: u32,
                  pending: u32,
                  cb: bool,
                  st: bool,
                  pd: bool,
                  bp: bool,
                  flag: bool,
                  a228: u32,
                  a232: u32,
                  a236: u32| {
            r607bo_4b8160_step(&R607BO4B8160In {
                wait_408: wait,
                pending_412: pending,
                flag_260: flag,
                block_present: bp,
                callback_ret: cb,
                state_fn_ret: st,
                pending_fn_ret: pd,
                a228,
                a232,
                a236,
            })
        };
        // 880-case full sweep: canonical row per line,
        //   "wait,pending,cb,st,pd;out_wait,out_pending,flag,a232,a236,ret;calls\n"
        // This is exactly the text hashed in the Python oracle check.
        let mut text = String::new();
        let mut rows = 0usize;
        for w in 0..11u32 {
            for p in 0..10u32 {
                for cb in 0..=1u32 {
                    for st in 0..=1u32 {
                        for pd in 0..=1u32 {
                            let o = mk(
                                w,
                                p,
                                cb != 0,
                                st != 0,
                                pd != 0,
                                true,
                                true,
                                R607BO_4B8160_ORACLE_A228,
                                0,
                                0,
                            );
                            write!(
                                &mut text,
                                "{},{},{},{},{};{},{},{},{},{},{};{}\n",
                                w,
                                p,
                                cb,
                                st,
                                pd,
                                o.wait_408,
                                o.pending_412,
                                o.flag_260 as u8,
                                o.a232,
                                o.a236,
                                o.ret,
                                o.calls.join("+")
                            )
                            .unwrap();
                            rows += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(rows, R607BO_4B8160_ORACLE_SWEEP_ROWS);
        assert_eq!(text.len(), R607BO_4B8160_ORACLE_SWEEP_BYTES);
        assert_eq!(
            r607bo_fnv1a64(text.as_bytes()),
            R607BO_4B8160_ORACLE_SWEEP_FNV64
        );

        // Prologue gates (separate oracle probes, seven dumps identical):
        // no +0x108 block => return 0, not even 4B7E20; flag 260 == 0 =>
        // 4B7E20 is called and the function returns 1 with the state intact.
        let no_block = mk(1, 0, true, true, true, false, true, 0x1111_1111, 0, 0);
        assert_eq!(no_block.ret, 0);
        assert_eq!((no_block.wait_408, no_block.pending_412), (1, 0));
        assert!(no_block.calls.is_empty());
        let flag_off = mk(1, 0, true, true, true, true, false, 0x1111_1111, 0, 0);
        assert_eq!(flag_off.ret, 1);
        assert_eq!((flag_off.wait_408, flag_off.pending_412), (1, 0));
        assert_eq!(flag_off.calls, vec!["setup"]);

        // Oracle witness rows (wait, pending, cb, st, pd -> output state).
        let o = mk(1, 0, true, true, false, true, true, 0x1111_1111, 0, 0);
        assert_eq!((o.wait_408, o.pending_412, o.ret), (2, 0, 1));
        assert_eq!(o.calls, vec!["setup", "tick", "callback", "fn1"]);
        let o = mk(1, 0, true, false, true, true, true, 0x1111_1111, 0, 0);
        assert_eq!(
            (o.wait_408, o.pending_412, o.flag_260, o.ret),
            (1, 0, false, 0)
        );
        assert_eq!(
            o.calls,
            vec!["setup", "tick", "callback", "fn1", "fail_cleanup"]
        );
        let o = mk(6, 0, false, false, true, true, true, 0x1111_1111, 0, 0);
        assert_eq!((o.wait_408, o.pending_412, o.ret), (7, 0, 1));
        assert_eq!(o.calls, vec!["setup", "tick", "callback"]);
        let o = mk(0, 1, true, true, true, true, true, 0x1111_1111, 0, 0);
        assert_eq!((o.wait_408, o.pending_412, o.ret), (3, 0, 1));
        assert_eq!(o.calls, vec!["setup", "tick", "tick", "waitdone"]);
        let o = mk(0, 1, true, true, false, true, true, 0x1111_1111, 0, 0);
        assert_eq!((o.wait_408, o.pending_412, o.ret), (0, 1, 1));
        let o = mk(0, 6, false, false, true, true, true, 0x1111_1111, 0, 0);
        assert_eq!(
            (o.wait_408, o.pending_412, o.a236, o.a232, o.ret),
            (8, 0, 0xFFFF_FFFF, 0, 1)
        );
        assert_eq!(o.calls, vec!["setup", "tick", "pend6"]);
        let o = mk(9, 2, true, true, true, true, true, 0x1111_1111, 0, 0);
        assert_eq!(
            (o.wait_408, o.pending_412, o.flag_260, o.a232, o.a236),
            (0, 0, false, 0x1111_1111, 0x1111_1111)
        );
        assert_eq!(o.calls, vec!["setup", "tick", "callback", "pend8", "post8"]);
        // pending 8 clears the loop flag on success only; a228 is copied to
        // +0xEC even when 4B7CF0 returns 0, +0xE8 only when it returns 1.
        let o = mk(0, 8, true, false, false, true, true, 0x5566_7788, 0, 0);
        assert_eq!((o.wait_408, o.pending_412, o.flag_260), (0, 8, true));
        assert_eq!((o.a232, o.a236), (0, 0x5566_7788));
        let o = mk(0, 8, true, false, true, true, true, 0x5566_7788, 0, 0);
        assert_eq!((o.wait_408, o.pending_412, o.flag_260), (0, 0, false));
        assert_eq!((o.a232, o.a236), (0x5566_7788, 0x5566_7788));
    }

    // ---------------------------------------------------------------------
    // Round 649: pre-call +0x43C bracket closes 5CCB3C together with 5CCB44
    // (dump-code observed-state oracle on inputlive / inputlive2 racer7).
    // ---------------------------------------------------------------------
    #[test]
    fn r649_40e610_precall_43c_bracket_matches_both_dumped_globals() {
        for i in 0..2 {
            let lo = R607BO_649_40E610_PRE_43C_BRACKET[i][0];
            let hi = R607BO_649_40E610_PRE_43C_BRACKET[i][1];
            // var18 model at both in-bracket endpoints matches the oracle.
            assert_eq!(
                r607bo_40e610_var18(lo),
                R607BO_649_40E610_ORACLE_VAR18[i][0]
            );
            assert_eq!(
                r607bo_40e610_var18(hi),
                R607BO_649_40E610_ORACLE_VAR18[i][1]
            );
            // Adjacent OUTSIDE bit patterns give distinct var18 and 5CCB3C.
            for k in 0..2 {
                let o = R607BO_649_40E610_PRE_43C_OUTSIDE[i][k];
                assert_eq!(
                    r607bo_40e610_var18(o),
                    R607BO_649_40E610_OUTSIDE_VAR18[i][k]
                );
                assert_ne!(
                    R607BO_649_40E610_OUTSIDE_5CCB3C[i][k],
                    R607BO_649_40E610_ORACLE_5CCB3C[i]
                );
            }
            // The snapshot's +0x43C (post-call 17.763952 / 17.738611) is far
            // below the bracket's 115.5202 / 118.4415 and misses only 5CCB3C.
            assert!(R607BO_649_40E610_SNAPSHOT_43C[i] < lo);
            assert_eq!(
                r607bo_40e610_var18(R607BO_649_40E610_SNAPSHOT_43C[i]),
                R607BO_649_40E610_SNAPSHOT_VAR18[i]
            );
            assert_ne!(
                R607BO_649_40E610_LIVE_43C_5CCB3C[i],
                R607BO_649_40E610_ORACLE_5CCB3C[i]
            );
        }
        assert_eq!(R607BO_649_40E610_ORACLE_5CCB3C, [0xBF01_7549, 0xBF17_8401]);
        assert_eq!(R607BO_649_40E610_ORACLE_5CCB44, [0x40E4_3DFA, 0x40E5_0766]);
        assert_eq!(R607BO_649_40E610_PRE_43C_BRACKET[0].len(), 2);
    }

    // ---------------------------------------------------------------------
    // Round651: the 4651A0 row table in all seven dumps is the static .data
    // initial image -> it is no evidence that sub_464C40 was called.
    // ---------------------------------------------------------------------
    #[test]
    fn r651_464c40_row_table_is_static_initial_image() {
        // nfs4.exe .data, VA 0x5B26DC..0x5B26EC (raw 0x1B0CDC):
        //   78 01 ba 02 00 ... ; 0x5B26DE = ba 02 ; 0x5B26F2 = 01 00 ...
        assert_eq!(R607BO_464C40_STATIC_ROW_5B26DC[0], 0x0178);
        assert_eq!(R607BO_464C40_STATIC_ROW_5B26DC[1], 0x02BA);
        assert_eq!(R607BO_464C40_STATIC_ROW_5B26DC[1], 1 + 0x2B9);
        assert_eq!(R607BO_464C40_STATIC_ROW_5B26DC[2], 0);
        assert_eq!(R607BO_464C40_STATIC_WORD_5B26DE, 0x02BA);
        assert_eq!(R607BO_464C40_STATIC_FLAGS_5B26F2, [1, 0, 0, 0, 0, 0, 0, 0]);

        // Running the flush loop with (v9, v10) = (2, 0) on the initial image
        // reproduces exactly the same bytes -> that dump equality cannot
        // distinguish "never called" from "the flush ran".
        let mut row = R607BO_464C40_STATIC_ROW_5B26DC;
        let mut flags = R607BO_464C40_STATIC_FLAGS_5B26F2;
        r607bo_4651a0_row_after(&mut row, &mut flags, 2, 0);
        assert_eq!(row, R607BO_464C40_STATIC_ROW_5B26DC);
        assert_eq!(flags, R607BO_464C40_STATIC_FLAGS_5B26F2);
        assert_eq!(&row[..3], &R607BO_464C40_ROW_AFTER_V9_2_V10_0);

        // A different (v9, v10) does change the image (the loop itself is
        // still the correct static read of 0x4651f7..0x465250).
        let mut row = R607BO_464C40_STATIC_ROW_5B26DC;
        let mut flags = R607BO_464C40_STATIC_FLAGS_5B26F2;
        r607bo_4651a0_row_after(&mut row, &mut flags, 5, 3);
        assert_eq!(&row[1..6], &[698, 699, 700, 701, 0]);
        assert_eq!(&flags[1..6], &[1, 1, 1, 0, 0]);
    }
    // ---------------------------------------------------------------------
    // Round652 c0: full-body dump-code oracle on all seven dumps with the
    // missing 8880 B v12 filled from the dump's own Tiers record
    // (scratch scenario -> the row stays partial).
    // ---------------------------------------------------------------------
    fn r652_u32s<const N: usize>(v: &serde_json::Value) -> [u32; N] {
        let a = v.as_array().expect("u32 array");
        assert_eq!(a.len(), N);
        let mut out = [0u32; N];
        for (i, x) in a.iter().enumerate() {
            out[i] = x.as_u64().expect("u32") as u32;
        }
        out
    }

    #[test]
    fn r652_464c40_full_body_dump_code_oracle_with_scratch_tiers_record() {
        let probe: serde_json::Value = serde_json::from_str(include_str!(
            "../../../docs/data/round652_c0_464c40_oracle.json"
        ))
        .expect("round652 oracle json");
        let dumps = probe["dumps"].as_array().unwrap();
        assert_eq!(dumps.len(), R652_464C40_ORACLE_DUMPS);
        assert_eq!(R652_464C40_FILE_BUFFER_LEN + 4784, R652_464C40_RECORD_LEN);
        assert_eq!(R652_464C40_RECORD_HEADER, [7, 1, 8880]);
        // The 4096 B FILE buffer equals the on-disk CDB prefix; the rest of
        // the file is zero, so 4096 dump bytes + zero tail is the record.
        assert_eq!(R652_464C40_FILE_BUFFER_SHA256.len(), 64);
        assert_eq!(R652_464C40_FILE_BUFFER_LEN, 4096);
        assert_eq!(R652_464C40_RECORD_LEN, 8880);

        let mut all_events: Option<Vec<serde_json::Value>> = None;
        let mut all_calls: Option<Vec<serde_json::Value>> = None;
        for (di, dn) in dumps.iter().enumerate() {
            let name = dn.as_str().unwrap();
            let r = &probe["rows"][name];
            assert_eq!(r["ret_eax"].as_i64().unwrap(), 1, "{name}: ret");
            assert!(r["error"].is_null(), "{name}: no oracle error");
            assert_eq!(
                r["event_count"].as_u64().unwrap() as usize,
                R652_464C40_ORACLE_EVENTS,
                "{name}: event count"
            );
            assert_eq!(
                r["events_fseek_fread"].as_u64().unwrap() as usize,
                R652_464C40_ORACLE_FSEEK_FREAD,
                "{name}: fseek/fread events"
            );
            assert_eq!(
                r["events_sha256"].as_str().unwrap(),
                R652_464C40_EVENTS_SHA256,
                "{name}: event trace sha256"
            );
            assert_eq!(
                r["call_count"].as_u64().unwrap() as usize,
                R652_464C40_ORACLE_CALLS,
                "{name}: helper call count"
            );
            let csha = r["calls_sha256"].as_str().unwrap();
            let expect_csha = if name == "dialog" {
                R652_464C40_CALLS_SHA256_DIALOG
            } else {
                R652_464C40_CALLS_SHA256
            };
            assert_eq!(csha, expect_csha, "{name}: call/arg trace sha256");
            assert_eq!(r["skip_count"].as_u64().unwrap(), 30);

            // Dump state the oracle reads: the two lookup keys are both the
            // 1 in word 7C4CE0 / 7C4B80, the 0x6C11B4 list is empty.
            let before = &r["state_before"];
            assert_eq!(before["7C4CE0"].as_u64().unwrap(), 1);
            assert_eq!(before["7C4B80"].as_u64().unwrap(), 1);
            assert_eq!(before["6C11B4_84"].as_u64().unwrap(), 0);
            assert_eq!(before["6C11B4_D4"].as_u64().unwrap(), 0);
            assert_eq!(before["682368_3"].as_u64().unwrap(), 0);
            assert_eq!(before["Tiers_count"].as_u64().unwrap(), 1);
            assert_eq!(before["Tiers_d0"].as_u64().unwrap(), 7);
            assert_eq!(before["Tiers_d1"].as_u64().unwrap(), 1);
            assert_eq!(before["Tiers_d2"].as_u64().unwrap(), 8880);

            // State after the full body.
            let after = &r["after"];
            assert_eq!(after["v14"].as_i64().unwrap(), R652_464C40_V14 as i64);
            assert_eq!(after["v15"].as_i64().unwrap(), R652_464C40_V15 as i64);
            assert_eq!(after["v26"].as_i64().unwrap(), R652_464C40_V26 as i64);
            assert_eq!(after["v33"].as_i64().unwrap(), R652_464C40_V33 as i64);
            assert_eq!(after["v34"].as_u64().unwrap(), 0xffff_ffff);
            assert_eq!(after["v24"].as_u64().unwrap(), 0x6c11_b4);
            assert_eq!(after["v23"].as_i64().unwrap(), 0);
            assert_eq!(after["v29"].as_i64().unwrap(), 0);
            assert_eq!(after["v30"].as_i64().unwrap(), 0);
            assert_eq!(after["v12_0_12"].as_array().unwrap().len(), 12);
            assert_eq!(
                r652_u32s::<12>(&after["v12_0_12"]),
                [7, 1, 8880, 0, 0, 0, 0, 0, 0, 0, 0, 0]
            );
            assert_eq!(r652_u32s::<27>(&after["v18"]), R652_464C40_TIERDEF_REC1);
            assert_eq!(r652_u32s::<20>(&after["v17"]), R652_464C40_CIRCDEF_REC1);
            assert_eq!(r652_u32s::<16>(&after["v19"]), R652_464C40_V19_ACC);
            // v17[1]=0 -> mode 0; 452DA0 wrote v33 = v17[4] = 5 and
            // six columns x 90.  The still-unchanged list widget and
            // 0x682368[3] match the dump values.
            assert_eq!(after["v17"][1].as_u64().unwrap(), 0);
            assert_eq!(after["v17"][3].as_u64().unwrap(), 3);
            assert_eq!(after["v17"][4].as_u64().unwrap(), 5);
            assert_eq!(after["6C11B4_84"].as_u64().unwrap(), 0);
            assert_eq!(after["6C11B4_D4"].as_u64().unwrap(), 0);
            assert_eq!(after["6C11B4_100"].as_u64().unwrap(), 0);
            assert_eq!(
                after["6C11B4_140"].as_u64().unwrap(),
                before["6C11B4_140"].as_u64().unwrap()
            );
            assert_eq!(after["682368_3"].as_u64().unwrap(), 0);
            assert_eq!(after["68AB04"].as_u64().unwrap(), 0);

            // Helper call counts: exactly these ten helpers ran.
            let hc = r["helper_counts"].as_object().unwrap();
            assert_eq!(hc.len(), R652_464C40_HELPER_COUNTS.len());
            for (addr, count) in R652_464C40_HELPER_COUNTS {
                let k = format!("0x{addr:x}");
                assert_eq!(
                    hc.get(&k).and_then(|v| v.as_u64()),
                    Some(u64::from(count)),
                    "{name}: helper {k}"
                );
            }
            // The row-loop helpers never run: v14+v15 = 0.
            for a in R652_464C40_LOOP_HELPERS {
                assert!(!hc.contains_key(&format!("0x{a:x}")), "{name}: {a:#x} ran");
            }

            // Event trace: 7 lookups, each fseek(selector, 1) + fread; the
            // selector-3 Tiers fread is the short read, the other four
            // (TierDef 108 B x3, CircDef 336 B x2) succeed.
            let ev = r["events"].as_array().unwrap();
            assert_eq!(ev.len(), 21);
            let sel: Vec<u64> = ev
                .iter()
                .filter(|e| e[0] == "450EC0")
                .map(|e| e[1].as_u64().unwrap())
                .collect();
            assert_eq!(sel, [3, 5, 3, 5, 6, 5, 6]);
            let ok: Vec<bool> = ev
                .iter()
                .filter(|e| e[0] == "fread")
                .map(|e| e[4].as_bool().unwrap())
                .collect();
            assert_eq!(ok, [false, true, false, true, true, true, true]);
            for e in ev.iter().filter(|e| e[0] == "fseek") {
                assert_eq!(e[2].as_u64().unwrap(), 1);
            }
            for e in ev.iter().filter(|e| e[0] == "fread") {
                assert_eq!(e[2].as_u64().unwrap(), 1);
            }

            // The 25 helper calls, in order, are the same as the constant
            // and all their argument dwords are byte-identical on 7/7.
            let calls = r["calls"].as_array().unwrap();
            assert_eq!(calls.len(), R652_464C40_ORACLE_CALLS);
            let addrs: Vec<u32> = calls
                .iter()
                .map(|c| c[0].as_u64().unwrap() as u32)
                .collect();
            assert_eq!(addrs, R652_464C40_CALL_ADDRS);
            // dialog's two 453090 calls only differ in a stale EDX that the
            // callee never reads (`mov eax,[eax+4]`).  Zero EDX for 453090.
            let mut norm = calls.clone();
            for c in &mut norm {
                if c[0].as_u64().unwrap() == 0x453090 {
                    c[2] = serde_json::Value::from(0);
                }
            }
            if di == 0 {
                all_events = Some(ev.clone());
                all_calls = Some(norm.clone());
                // 464BB0 gets &v12 = 0x10015AF8, &v26 = 0x10017FCC, &v18.
                assert_eq!(calls[1][1].as_u64().unwrap(), 0x1001_5af8);
                assert_eq!(calls[1][2].as_u64().unwrap(), 0x1001_7fcc);
                assert_eq!(calls[1][3].as_u64().unwrap(), 0x1001_7ef8);
                // 452DA0 gets &v12, v26=0, &v33, &v19, stack v34=-1.
                assert_eq!(calls[7][0].as_u64().unwrap(), 0x452da0);
                assert_eq!(calls[7][2].as_u64().unwrap(), 0);
                assert_eq!(calls[7][1].as_u64().unwrap(), 0x1001_5af8);
            } else {
                assert_eq!(all_events.as_ref().unwrap(), ev);
                assert_eq!(all_calls.as_ref().unwrap(), &norm);
            }
        }
    }

    // ---------------------------------------------------------------------
    // Round663: full-body dump-code oracle with a scratch Tiers index-1
    // record and a patched CircDef record 1 (mode 0/1/2, rows 0..2, row 3
    // sentinel).  Covers the row loop, the 489410/489200/473580/489280/
    // 4891C0/489310 rendering branches, the a3 != 0 last-column block and
    // the 488FF0 + sscanf duplicate-rank pass.  Oracle-based (scratch
    // inputs), not live-entry -- see the constants' header comment.
    // ---------------------------------------------------------------------
    fn r663_i32s(v: &serde_json::Value) -> Vec<i32> {
        v.as_array()
            .expect("i32 array")
            .iter()
            .map(|x| x.as_i64().expect("i32") as i32)
            .collect()
    }

    fn r663_pairs(v: &serde_json::Value) -> Vec<(i32, i32)> {
        v.as_array()
            .expect("pair array")
            .iter()
            .map(|p| (p[0].as_i64().unwrap() as i32, p[1].as_i64().unwrap() as i32))
            .collect()
    }

    fn r663_triples(v: &serde_json::Value) -> Vec<(i32, i32, i32)> {
        v.as_array()
            .expect("triple array")
            .iter()
            .map(|p| {
                (
                    p[0].as_i64().unwrap() as i32,
                    p[1].as_i64().unwrap() as i32,
                    p[2].as_i64().unwrap() as i32,
                )
            })
            .collect()
    }

    fn r663_strings(v: &serde_json::Value) -> Vec<String> {
        v.as_array()
            .expect("string array")
            .iter()
            .map(|x| x.as_str().expect("string").to_string())
            .collect()
    }

    #[test]
    fn r663_464c40_full_body_dump_code_oracle_rows_and_duplicate_rank() {
        use crate::retail_align_batch257::{
            sub_464c40_cursor_span, sub_464c40_last_row, sub_464c40_repeated_labels,
            sub_464c40_row_count,
        };

        let probe: serde_json::Value = serde_json::from_str(include_str!(
            "../../../docs/data/round663_464c40_oracle.json"
        ))
        .expect("round663 oracle json");
        let dumps = probe["dumps"].as_array().unwrap();
        assert_eq!(dumps.len(), R663_464C40_ORACLE_DUMPS);
        let scen = probe["scenarios"].as_object().unwrap();
        assert_eq!(scen.len(), R663_464C40_ORACLE_SCENARIOS);
        for n in R663_464C40_SCENARIO_NAMES {
            assert!(scen.contains_key(n), "missing scenario {n}");
        }

        struct Expected {
            mode: i32,
            v34: i32,
            v23: i32,
            v29: i32,
            v19: &'static [i32],
            rows: &'static [i32],
            d30: &'static [(i32, i32)],
            c4891c0: &'static [i32],
            c489310: &'static [(i32, i32)],
            c489280: &'static [(i32, i32, i32)],
            labels: &'static [&'static str],
            sscanf: &'static [i32],
        }

        let expect = |name: &str| -> Expected {
            match name {
                "rows_m0" => Expected {
                    mode: 0,
                    v34: -1,
                    v23: 0,
                    v29: 0,
                    v19: &R663_464C40_V19_M0,
                    rows: &[0, 1, 2],
                    d30: &[],
                    c4891c0: &R663_464C40_C4891C0_M0,
                    c489310: &[(0, 0), (1, 1), (2, 2), (1, 1)],
                    c489280: &[(0, 3, 90), (1, 3, 90), (2, 3, 85)],
                    labels: &R663_464C40_LABELS_M0,
                    sscanf: &R663_464C40_SSCANF_M0,
                },
                "rows_m0_nq" => Expected {
                    mode: 0,
                    v34: -1,
                    v23: 0,
                    v29: 0,
                    v19: &R663_464C40_V19_M0_NQ,
                    rows: &[0, 1, 2],
                    d30: &[],
                    c4891c0: &[571, 572, 573],
                    c489310: &[(0, 0), (1, 1), (2, 2)],
                    c489280: &[(0, 3, 76), (1, 3, 85), (2, 3, 80)],
                    labels: &R663_464C40_LABELS_M0_NQ,
                    sscanf: &R663_464C40_SSCANF_M0_NQ,
                },
                "rows_m0_dup2" => Expected {
                    mode: 0,
                    v34: -1,
                    v23: 0,
                    v29: 0,
                    v19: &R663_464C40_V19_M0_DUP2,
                    rows: &[0, 1, 2],
                    d30: &[],
                    c4891c0: &R663_464C40_C4891C0_M0_DUP2,
                    c489310: &[(0, 0), (1, 1), (2, 2), (2, 2)],
                    c489280: &[(0, 3, 90), (1, 3, 85), (2, 3, 85)],
                    labels: &R663_464C40_LABELS_M0_DUP2,
                    sscanf: &R663_464C40_SSCANF_M0_DUP2,
                },
                "rows_m1" => Expected {
                    mode: 1,
                    v34: -1,
                    v23: 0,
                    v29: 4,
                    v19: &R663_464C40_V19_M1,
                    rows: &[0, 1, 2],
                    d30: &R663_464C40_D30_M1,
                    c4891c0: &R663_464C40_C4891C0_M1,
                    c489310: &[(0, 3), (1, 0), (2, 3)],
                    c489280: &[],
                    labels: &[],
                    sscanf: &[],
                },
                "rows_m2" => Expected {
                    mode: 2,
                    v34: -1,
                    v23: 0,
                    v29: 0,
                    v19: &R663_464C40_V19_M2,
                    rows: &[0, 1, 2],
                    d30: &[],
                    c4891c0: &[571, 572, 573],
                    c489310: &[(0, 0), (1, 1), (2, 2)],
                    c489280: &[(0, 3, 3), (1, 3, 1), (2, 3, 2)],
                    labels: &R663_464C40_LABELS_M2,
                    sscanf: &R663_464C40_SSCANF_M2,
                },
                "rows_m0_v23" => Expected {
                    mode: 0,
                    v34: 2,
                    v23: 1,
                    v29: 0,
                    v19: &R663_464C40_V19_M0_NQ,
                    rows: &[0, 1, 2],
                    d30: &R663_464C40_D30_M0_V23,
                    c4891c0: &[571, 572, 573],
                    c489310: &[(0, 0), (1, 1), (2, 2)],
                    c489280: &[
                        (0, 3, 76),
                        (0, 4, 0),
                        (1, 3, 85),
                        (1, 4, 0),
                        (2, 3, 80),
                        (2, 4, 0),
                    ],
                    labels: &R663_464C40_LABELS_M0_NQ,
                    sscanf: &R663_464C40_SSCANF_M0_NQ,
                },
                "rows_m1_v23" => Expected {
                    mode: 1,
                    v34: 2,
                    v23: 1,
                    v29: 4,
                    v19: &R663_464C40_V19_M1,
                    rows: &[0, 1, 2],
                    d30: &R663_464C40_D30_M1_V23,
                    c4891c0: &R663_464C40_C4891C0_M1,
                    c489310: &[(0, 3), (1, 0), (2, 3)],
                    c489280: &[(0, 4, 3), (1, 4, 0), (2, 4, 3)],
                    labels: &[],
                    sscanf: &[],
                },
                "rows_m1_sel0" => Expected {
                    mode: 1,
                    v34: 0,
                    v23: 1,
                    v29: 6,
                    v19: &R663_464C40_V19_M1_SEL0,
                    rows: &[0, 1, 2],
                    d30: &R663_464C40_D30_M1_SEL0,
                    c4891c0: &R663_464C40_C4891C0_M1_SEL0,
                    c489310: &[(0, 3), (1, 1), (2, 2)],
                    c489280: &[(0, 4, 3), (1, 4, 2), (2, 4, 1)],
                    labels: &[],
                    sscanf: &[],
                },
                "rows_m1_skip" => Expected {
                    mode: 1,
                    v34: -1,
                    v23: 0,
                    v29: 4,
                    v19: &R663_464C40_V19_M1_SKIP,
                    rows: &[0, 2],
                    d30: &R663_464C40_D30_M1_SKIP,
                    c4891c0: &[964, 572, 964, 572],
                    c489310: &[(0, 1), (1, 1)],
                    c489280: &[],
                    labels: &[],
                    sscanf: &[],
                },
                _ => panic!("unknown scenario {name}"),
            }
        };

        let total = sub_464c40_row_count(R663_464C40_V14, R663_464C40_V15);
        assert_eq!(total, R663_464C40_TOTAL_ROWS);
        let mut runs = 0usize;
        for (sname, sv) in scen {
            let ex = expect(sname);
            let mut event_count: Option<u64> = None;
            let mut helper_norm: Option<Vec<(String, u64)>> = None;
            for dn in dumps {
                let name = dn.as_str().unwrap();
                let r = &sv["rows"][name];
                let tag = format!("{sname}/{name}");
                assert_eq!(r["ret_eax"].as_i64().unwrap(), 1, "{tag}: ret");
                assert!(r["error"].is_null(), "{tag}: error");
                let after = &r["after"];
                assert_eq!(after["v14"].as_i64().unwrap(), i64::from(R663_464C40_V14));
                assert_eq!(after["v15"].as_i64().unwrap(), i64::from(R663_464C40_V15));
                assert_eq!(after["v17_mode"].as_i64().unwrap(), i64::from(ex.mode));
                assert_eq!(
                    after["v17_rows"].as_i64().unwrap(),
                    i64::from(R663_464C40_CIRCDEF_ROWS)
                );
                assert_eq!(
                    after["v17_cols_minus1"].as_i64().unwrap(),
                    i64::from(R663_464C40_COLS_MINUS1)
                );
                assert_eq!(after["v26"].as_i64().unwrap(), 0, "{tag}: v26");
                assert_eq!(
                    after["v33"].as_i64().unwrap(),
                    i64::from(R663_464C40_COLS_MINUS1),
                    "{tag}: v33"
                );
                assert_eq!(after["v34"].as_i64().unwrap(), i64::from(ex.v34));
                assert_eq!(after["v23"].as_i64().unwrap(), i64::from(ex.v23));
                assert_eq!(r663_i32s(&after["v19"]), ex.v19, "{tag}: v19");
                assert_eq!(
                    r663_i32s(&r["after_452da0_v19"]),
                    ex.v19,
                    "{tag}: 452DA0 output"
                );
                assert_eq!(r["after_v29"].as_i64().unwrap(), i64::from(ex.v29));
                assert_eq!(r663_i32s(&r["rows_489410"]), ex.rows, "{tag}: 489410");
                assert_eq!(r663_pairs(&r["d30_args"]), ex.d30, "{tag}: 452D30");
                assert_eq!(r663_pairs(&r["c489310"]), ex.c489310);
                assert_eq!(r663_i32s(&r["c4891c0_ecx"]), ex.c4891c0);
                assert_eq!(
                    r663_strings(&r["labels"]),
                    ex.labels.iter().map(|s| s.to_string()).collect::<Vec<_>>()
                );
                assert_eq!(r663_i32s(&r["sscanf"]), ex.sscanf);
                assert_eq!(r663_triples(&r["c489280"]), ex.c489280);

                // Helper counts agree with the recorded argument sequences.
                let hc = r["helper_counts"].as_object().unwrap();
                let count = |a: u32| -> usize {
                    hc.get(&format!("0x{a:x}"))
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0) as usize
                };
                assert_eq!(count(0x489410), ex.rows.len(), "{tag}: 489410 count");
                assert_eq!(count(0x452D30), ex.d30.len(), "{tag}: 452D30 count");
                assert_eq!(count(0x488FF0), ex.labels.len(), "{tag}: 488FF0 count");
                assert_eq!(count(0x489310), ex.c489310.len(), "{tag}: 489310 count");
                assert_eq!(count(0x4891C0), ex.c4891c0.len(), "{tag}: 4891C0 count");
                assert_eq!(count(0x489280), ex.c489280.len(), "{tag}: 489280 count");

                // 7/7 numeric agreement: the only helper-count difference
                // between dumps is dialog's CRT 0x54DA18 (sscanf) being called
                // internally by its own list helper, never a sub_464C40 branch.
                let ev = r["event_count"].as_u64().unwrap();
                if let Some(prev) = event_count {
                    assert_eq!(prev, ev, "{tag}: event count");
                } else {
                    event_count = Some(ev);
                }
                let mut hn: Vec<(String, u64)> = hc
                    .iter()
                    .filter(|(k, _)| k.as_str() != "0x54da18")
                    .map(|(k, v)| (k.clone(), v.as_u64().unwrap()))
                    .collect();
                hn.sort();
                if let Some(prev) = &helper_norm {
                    assert_eq!(prev, &hn, "{tag}: helper counts");
                } else {
                    helper_norm = Some(hn);
                }
                runs += 1;
            }

            // ---- model <-> dump code ----
            // row_count = v14 + v15 is the loop bound.  489410 runs for all
            // i < total except where the mode-1 pre-check 452D30 hits -1.
            if sname == "rows_m1_skip" {
                assert_eq!(ex.rows, [0i32, 2].as_slice());
            } else {
                let all: Vec<i32> = (0..total).collect();
                assert_eq!(ex.rows, all.as_slice(), "{sname}: row loop count");
            }
            // last_row: selector >= 0 -> selector, -1 -> total - 1.
            for &(col, selected) in ex.d30 {
                assert!((0..total).contains(&col), "{sname}: column {col}");
                assert_eq!(
                    selected,
                    sub_464c40_last_row(ex.v34, total),
                    "{sname}: selected row"
                );
            }
            // cursor_span = (v17[4] + 1) - last_row, only assigned in mode 1.
            if ex.mode == 1 {
                assert_eq!(
                    ex.v29,
                    sub_464c40_cursor_span(R663_464C40_COLS_MINUS1, ex.v34, total),
                    "{sname}: v29"
                );
            } else {
                assert_eq!(ex.v29, 0);
            }

            if ex.mode != 1 {
                // Duplicate pass (skipped in mode 1): rebuild the displayed
                // label order from the sscanf trace -- for each i the first
                // pair is (label[i], label[i-1]) -- and compare the observed
                // dedupe pairs with the model using display ranks 1..=total.
                let total_usize = total as usize;
                let mut display = vec![0i32; total_usize];
                let mut dedupe: Vec<(usize, i32)> = Vec::new();
                let mut idx = 0usize;
                for i in 1..total_usize {
                    let a = ex.sscanf[idx];
                    let b = ex.sscanf[idx + 1];
                    idx += 2;
                    display[i] = a;
                    display[i - 1] = b;
                    if a == b {
                        dedupe.push((i, ex.sscanf[idx]));
                        idx += 1;
                    }
                }
                assert_eq!(idx, ex.sscanf.len(), "{sname}: sscanf trace");
                let ranks: Vec<i32> = (1..=total).collect();
                assert_eq!(
                    dedupe,
                    sub_464c40_repeated_labels(&display, &ranks),
                    "{sname}: duplicate-rank model"
                );
                let mut c310: Vec<(i32, i32)> = (0..total).map(|i| (i, i)).collect();
                c310.extend(dedupe.iter().map(|&(i, r)| (i as i32, r)));
                assert_eq!(ex.c489310, c310.as_slice(), "{sname}: 489310 targets");
                let mut c1c0: Vec<i32> = (0..total).map(|i| i + 571).collect();
                c1c0.extend(dedupe.iter().map(|&(_, r)| r + 571));
                assert_eq!(ex.c4891c0, c1c0.as_slice(), "{sname}: 4891C0 text ids");
                // Mode 0/2 branch: 489280("%d", v19[2i]) writes column 3.
                let col3: Vec<(i32, i32, i32)> =
                    ex.c489280.iter().copied().filter(|t| t.1 == 3).collect();
                let want3: Vec<(i32, i32, i32)> =
                    (0..total).map(|i| (i, 3, ex.v19[2 * i as usize])).collect();
                assert_eq!(col3, want3, "{sname}: 489280 column 3");
            } else {
                // Mode 1 branch: 4891C0(964), then the selected-row cell
                // v30 + 571, then 800 when v29 - 1 == v30.
                let mut want = Vec::new();
                for (k, _) in ex.rows.iter().enumerate() {
                    want.push(964);
                    let v30 = ex.c489310[k].1;
                    want.push(v30 + 571);
                    if ex.v29 - 1 == v30 {
                        want.push(800);
                    }
                }
                assert_eq!(ex.c4891c0, want.as_slice(), "{sname}: 4891C0 highlight");
            }
            // `a3 != 0` last-column block: column 4 comes from 452D30 of the
            // selected row, or v14 + v15 - i when selector == 0.
            if ex.v23 != 0 {
                let col4: Vec<(i32, i32, i32)> =
                    ex.c489280.iter().copied().filter(|t| t.1 == 4).collect();
                assert_eq!(col4.len(), total as usize, "{sname}: column 4");
                if ex.v34 == 0 {
                    let want: Vec<(i32, i32, i32)> =
                        (0..total).map(|i| (i, 4, total - i)).collect();
                    assert_eq!(col4, want, "{sname}: v34 == 0 fallback");
                }
            }
        }
        assert_eq!(runs, R663_464C40_ORACLE_RUNS);
    }
}
