//! Round 595 batch K: dump-numeric alignment of eight remaining functions.
//!
//! Evidence is decompilation + code bytes + the six sparse full-process
//! captures under `build/` (`pairfinal` tick 559, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, and the R593-A front-end
//! `dialog_snapshot.full.bin` from Round 594 capture_A attempt 6).  The two
//! numbers-only state JSONs (tick 559 and tick 452) supply the racer
//! `road_block_ptr` array used by `sub_4917C0`.
//!
//! No image metric / reference image was used.  The Python driver
//! `build/recon/agent_595/batch_k/verify_dump_numbers_k.py` re-reads every
//! value below from the dumps; the unit tests inline the same observed words
//! (the multi-hundred-MB sparse images are not available to CI).
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | `sub_451320` | verified | 28 code bytes `mov eax,1; call 0x450d70(rel=-1479)`; Round645 w3 7/7 dump-code oracle with scratch record reaches guard, reseed, template match/mismatch and EOF append |
//! | `sub_52E200` | verified | five race views + dialog: STRM ring +64 chain of 121/122/119 packets sums exactly to +60; `-2` consumed marker + length lands on +64; state 2, refill arg 0x96 |
//! | `sub_469130` | verified | 60 dump code bytes are 8 x `mov [global],-1`; applying to live overwritten globals yields 0xFFFFFFFF |
//! | `sub_4917C0` | verified | 8/8 racer road_block_ptr: `*(i16*)(p+4)` = 0,0,0,0,0,1,1,1 -> table 0x68C870 / 0x68C8A0 == dumped 12-dword entries |
//! | `sub_5405E0` | verified | all dumps gate = VidWall branch; aCcor1[5C3758] = fm501 / bz3r1; dialog heap keeps all three `Data\FeArt\VidWall\*.qfs`; draw args peak |
//! | `sub_4FBF90` | verified (observed-state) | dword_826518 == 0 in 7/7 dumps -> entire body skipped, no writes |
//! | `sub_54AE20` | verified | record[17] post-state level=-65536, baseline=-13107, step=-13107 == (`-1<<16` - baseline)/4; lookup + span=4/target=-1 reproduced |
//! | `sub_54CA40` | verified | 6/6 `0x5C4470` 56-byte block equals zero + bytes(5C44C4..C6) + dword(5C44D8), the a1==NULL branch; callback 0x574090 NULL path returns 1 |

#![allow(dead_code)]

/// x86 `idiv` truncates toward zero (Rust `/` on signed integers does too).
fn r595_idiv(a: i32, b: i32) -> i32 {
    a / b
}

// ===========================================================================
// 1. sub_451320 @ 0x00451320 - tail wrapper sub_450D70(1, a1, a2)
// ===========================================================================

/// The 28 bytes at 0x451320 in all six dumps.
pub const R595_451320_CODE: [u8; 28] = [
    0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0xB8, 0x01, 0x00,
    0x00, 0x00, 0xE8, 0x39, 0xFA, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
];
/// `mov eax,1` immediate (index 1 into the 8-entry table).
pub const R595_451320_OPCODE: u32 = 1;
/// Rel32 at code[19..23]; the call target is 0x451337 + (-1479) = 0x450D70.
pub const R595_451320_CALL_REL: i32 = -1479;
pub const R595_450D70_TARGET: u32 = 0x0045_0D70;

/// `dword_5B0718[0..8]` (record field count / key width) in all six dumps.
pub const R595_450D70_FIELD_COUNT: [u32; 8] = [1, 2, 2, 2, 2, 1, 1, 0x28];
/// `dword_5B0734[0..8]` record byte size in all six dumps.
pub const R595_450D70_RECORD_SIZE: [u32; 8] =
    [0x28, 0xA8, 0x0C, 0x22B0, 0xAC, 0x6C, 0x150, 0x5B06BC];
/// `off_5B07A0[0..8]` record-buffer template pointers.
pub const R595_450D70_TEMPLATE_PTR: [u32; 8] = [
    0x679678, 0x6796A0, 0x679748, 0x679754, 0x67BA04, 0x67BAB0, 0x67BB1C, 0x5B06D8,
];
/// `off_5B076C[0..8]` file slot pointers.
pub const R595_450D70_SLOT_PTR: [u32; 8] = [
    0x679650, 0x679654, 0x67965C, 0x679660, 0x679658, 0x679664, 0x679668, 0x02030202,
];
/// Entry 1's template at 0x6796A0: all 168 bytes are zero in six dumps.
pub const R595_450D70_TEMPLATE1_WORDS: [u32; 42] = [0; 42];
pub const R595_450D70_DWORD_7C4B80: u32 = 1;
pub const R595_450D70_DWORD_67BE74_0: u32 = 1;
/// Round 639: `dword_72B450` is passed by EAX to `sub_451320` by ten of its
/// captured call sites; it is 0 in all seven dumps.  Passing NULL reaches the
/// `cmp dword [eax+4],1` guard with eax=0, so the dump cannot show the
/// early-return branch (and a real call would fault on page 0).
pub const R595_450D70_CALLER_RECORD_72B450: [u32; 7] = [0; 7];

/// `sub_450D70`: `if (v6 > 1 && (int)record[1] < 1) return 0`.
///
/// The dump's all-zero 168-byte template has `record[1] == 0`, so a call with
/// that template returns before any file read.
pub fn r595_450d70_field_gate(field_count: u32, record_dword1: i32) -> bool {
    !((field_count as i32) > 1 && record_dword1 < 1)
}

/// `sub_450D70`: when opcode == 1 and `dword_7C4B80 != dword_67BE74[0]`, the
/// ECX "this" object is memset to -1 and 60 keys are re-seeded.  In the dumps
/// both are 1, so that path is not taken.
pub fn r595_450d70_needs_reseed(opcode: u32, dword_7c4b80: u32, dword_67be74_0: u32) -> bool {
    opcode == 1 && dword_7c4b80 != dword_67be74_0
}

/// `sub_450D70` record match: `*record == *template` and, when field_count > 1,
/// `record[1] == template[1]`.
pub fn r595_450d70_record_matches(
    field_count: u32,
    record: (u32, u32),
    template: (u32, u32),
) -> bool {
    let first = record.0 == template.0;
    let second = if field_count > 1 {
        record.1 == template.1
    } else {
        true
    };
    first && second
}

/// Returns the relative call target encoded by the dumped 28 bytes, or None
/// when the opcode at code[18] is not `call rel32`.
pub fn r595_451320_call_target(code: &[u8; 28]) -> Option<u32> {
    if code[18] != 0xE8 {
        return None;
    }
    let rel = i32::from_le_bytes([code[19], code[20], code[21], code[22]]);
    Some(0x0045_1337u32.wrapping_add(rel as u32))
}

// ===========================================================================
// 2. sub_52E200 @ 0x0052E200 - STRM ring-buffer packet consumption
// ===========================================================================

/// Signature checked by `sub_52C700` at `*(a1)`; bytes "STRM".
pub const R595_STRM_MAGIC: u32 = 0x4D52_5453;

/// The live `STRM` object fields relevant to `sub_52E200`, read from each
/// capture.  `obj` is the object VA; `cursor`/`write` are fields +0x40..+0x44
/// (decompiler +64 / +68); `consumed_marker` is the `-2`-tagged packet that
/// ends exactly at `cursor` (+ its length `+4`), when one is present.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R595StrmView {
    pub obj: u32,
    pub base: u32,
    pub end: u32,
    pub state: u32,
    pub f44: u32,
    pub f48: u32,
    pub f52: u32,
    pub f56: u32,
    pub remaining: u32,
    pub cursor: u32,
    pub write: u32,
    pub packets: u32,
    pub n62c: u32,
    pub n64c: u32,
    pub fences: u32,
    pub head_len: u32,
    pub consumed_marker: Option<u32>,
    pub consumed_len: u32,
}

pub const R595_STRM_PAIRFINAL: R595StrmView = R595StrmView {
    obj: 0x0536_F964,
    base: 0x0537_1338,
    end: 0x053A_19FC,
    state: 2,
    f44: 0x96,
    f48: 0x32,
    f52: 0,
    f56: 0,
    remaining: 0x2F24C,
    cursor: 0x0537_5E08,
    write: 0x0537_5190,
    packets: 121,
    n62c: 61,
    n64c: 60,
    fences: 1,
    head_len: 0x62C,
    consumed_marker: Some(0x0537_57BC),
    consumed_len: 0x64C,
};
pub const R595_STRM_GSTATECHECK: R595StrmView = R595StrmView {
    obj: 0x029D_F964,
    base: 0x029E_1338,
    end: 0x02A1_19FC,
    state: 2,
    f44: 0x96,
    f48: 0x32,
    f52: 0,
    f56: 0,
    remaining: 0x2F24C,
    cursor: 0x029E_1FB0,
    write: 0x029E_1338,
    packets: 121,
    n62c: 61,
    n64c: 60,
    fences: 1,
    head_len: 0x62C,
    consumed_marker: Some(0x029E_1964),
    consumed_len: 0x64C,
};
pub const R595_STRM_GSTATECHECK2: R595StrmView = R595StrmView {
    obj: 0x02A8_F964,
    base: 0x02A9_1338,
    end: 0x02AC_19FC,
    state: 2,
    f44: 0x96,
    f48: 0x32,
    f52: 0,
    f56: 0,
    remaining: 0x2F24C,
    cursor: 0x02A9_1FB0,
    write: 0x02A9_1338,
    packets: 121,
    n62c: 61,
    n64c: 60,
    fences: 1,
    head_len: 0x62C,
    consumed_marker: Some(0x02A9_1964),
    consumed_len: 0x64C,
};
pub const R595_STRM_INPUTLIVE: R595StrmView = R595StrmView {
    obj: 0x029F_F964,
    base: 0x02A0_1338,
    end: 0x02A3_19FC,
    state: 2,
    f44: 0x96,
    f48: 0x32,
    f52: 0,
    f56: 0,
    remaining: 0x2F898,
    cursor: 0x02A1_BB28,
    write: 0x02A1_B4FC,
    packets: 122,
    n62c: 61,
    n64c: 61,
    fences: 1,
    head_len: 0x62C,
    consumed_marker: None,
    consumed_len: 0,
};
pub const R595_STRM_INPUTLIVE2: R595StrmView = R595StrmView {
    obj: 0x029D_F964,
    base: 0x029E_1338,
    end: 0x02A1_19FC,
    state: 2,
    f44: 0x96,
    f48: 0x32,
    f52: 0,
    f56: 0,
    remaining: 0x2F898,
    cursor: 0x029F_BB28,
    write: 0x029F_B4FC,
    packets: 122,
    n62c: 61,
    n64c: 61,
    fences: 1,
    head_len: 0x62C,
    consumed_marker: None,
    consumed_len: 0,
};
pub const R595_STRM_DIALOG: R595StrmView = R595StrmView {
    obj: 0x029D_F964,
    base: 0x029E_1338,
    end: 0x02A1_19FC,
    state: 2,
    f44: 0x96,
    f48: 0x32,
    f52: 0,
    f56: 0,
    remaining: 0x2E5F4,
    cursor: 0x02A0_EC94,
    write: 0x02A0_D3C4,
    packets: 119,
    n62c: 59,
    n64c: 60,
    fences: 1,
    head_len: 0x64C,
    consumed_marker: Some(0x02A0_E668),
    consumed_len: 0x62C,
};

pub const R595_STRM_ALL: [R595StrmView; 6] = [
    R595_STRM_PAIRFINAL,
    R595_STRM_GSTATECHECK,
    R595_STRM_GSTATECHECK2,
    R595_STRM_INPUTLIVE,
    R595_STRM_INPUTLIVE2,
    R595_STRM_DIALOG,
];

/// `sub_52C700`: a1 != null and `*(a1)` has the STRM signature.
pub fn r595_52c700_valid(magic: u32) -> bool {
    magic == R595_STRM_MAGIC
}

/// Second half of the `sub_52E200` gate:
/// `a2 >= *(obj+32) && *(obj+36) - 8 >= a2` (unsigned 32-bit).
pub fn r595_52e200_range_ok(view: &R595StrmView, ptr: u32) -> bool {
    ptr >= view.base && view.end.wrapping_sub(8) >= ptr
}

/// `sub_52E200`: `if (*a2 == -2) { error }`; otherwise it writes -2.
/// Returns the value to store (`Some(-2)`) or `None` when already consumed.
pub fn r595_52e200_mark_value(existing: i32) -> Option<i32> {
    if existing == -2 {
        None
    } else {
        Some(-2)
    }
}

/// `sub_52C7B0(v4, a2)`: subtract length from +60 and set +56 when the
/// +52 threshold is crossed from above.
pub fn r595_52c7b0_adjust(remaining: u32, length: u32, threshold: u32, crossed: u32) -> (u32, u32) {
    let old = remaining as i32;
    let new = old.wrapping_sub(length as i32);
    let mut out_crossed = crossed;
    if old >= threshold as i32 && new < threshold as i32 {
        out_crossed = 1;
    }
    (new as u32, out_crossed)
}

/// Result of the pure model of `sub_52E200`'s non-error, not-yet-consumed path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R595StrmConsume {
    pub remaining: u32,
    pub f56: u32,
    pub state: u32,
    /// Argument passed to `sub_52D150(v4, arg)` when the old state was 2.
    pub refill_arg: Option<u32>,
}

/// Pure model of `sub_52E200` after `sub_52C7B0`:
///  * `v6 = *(v4+40)`; if v6 == 2 -> state = 1;
///  * if old state == 2: arg = if (*(v4+56) != 0) { *(v4+48) } else { *(v4+44) };
///    then sub_52D150(v4, arg).
///
/// Returns `None` when the pointer is outside the accepted window or the
/// packet is already marked -2.
pub fn r595_52e200_consume(
    view: &R595StrmView,
    ptr: u32,
    length: u32,
    packet_first_dword: i32,
) -> Option<R595StrmConsume> {
    if !r595_52e200_range_ok(view, ptr) {
        return None;
    }
    if r595_52e200_mark_value(packet_first_dword).is_none() {
        return None;
    }
    let (remaining, f56) = r595_52c7b0_adjust(view.remaining, length, view.f52, view.f56);
    let old_state = view.state;
    let state = if old_state == 2 { 1 } else { old_state };
    let refill_arg = if old_state == 2 {
        Some(if f56 != 0 { view.f48 } else { view.f44 })
    } else {
        None
    };
    Some(R595StrmConsume {
        remaining,
        f56,
        state,
        refill_arg,
    })
}

// ===========================================================================
// 3. sub_469130 @ 0x00469130 - set eight globals to -1
// ===========================================================================

/// The 60 code bytes at 0x469130 in all six dumps.
pub const R595_469130_CODE: [u8; 60] = [
    0x52, 0x55, 0x89, 0xE5, 0xBA, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0x15, 0x94, 0x2B, 0x5B, 0x00, 0x89,
    0x15, 0x98, 0x2B, 0x5B, 0x00, 0x89, 0x15, 0x9C, 0x2B, 0x5B, 0x00, 0x89, 0x15, 0xA0, 0x2B, 0x5B,
    0x00, 0x89, 0x15, 0xA4, 0x2B, 0x5B, 0x00, 0x89, 0x15, 0xA8, 0x2B, 0x5B, 0x00, 0x89, 0x15, 0xAC,
    0x2B, 0x5B, 0x00, 0x89, 0x15, 0x90, 0x2B, 0x5B, 0x00, 0x5D, 0x5A, 0xC3,
];
/// Store order decoded from the 8 x `89 15 <imm32>` instructions.
pub const R595_469130_ADDRS: [u32; 8] = [
    0x005B_2B94,
    0x005B_2B98,
    0x005B_2B9C,
    0x005B_2BA0,
    0x005B_2BA4,
    0x005B_2BA8,
    0x005B_2BAC,
    0x005B_2B90,
];
/// Live globals in store order before the write (pairfinal; later writers have
/// already replaced some -1 values).  See verify_dump_numbers_k.py for all six.
pub const R595_469130_PAIRFINAL_LIVE: [u32; 8] = [0, 1, 0, 1, 0xFF, 0xFF96_96C8, 1, 0x10D6];
/// Dialog live globals in the same order (some still -1).
pub const R595_469130_DIALOG_LIVE: [u32; 8] =
    [0, 0, 0, 0, 0xFFFF_FFFF, 0xFFFF_FFFF, 0xFFFF_FFFF, 0x100B];

/// Model of the eight stores: after the call all eight globals are 0xFFFFFFFF.
pub fn r595_469130_apply(globals: &mut [u32; 8]) {
    for g in globals.iter_mut() {
        *g = u32::MAX;
    }
}

// ===========================================================================
// 4. sub_4917C0 @ 0x004917C0 - 48-byte table lookup from word at a1+4
// ===========================================================================

/// The 41 bytes at 0x4917C0 in all six dumps.
pub const R595_4917C0_CODE: [u8; 41] = [
    0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x50, 0x02,
    0xC1, 0xFA, 0x10, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xC1, 0xE0, 0x04, 0x05,
    0x70, 0xC8, 0x68, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
];
pub const R595_4917C0_TABLE_BASE: u32 = 0x0068_C870;
pub const R595_4917C0_STRIDE: u32 = 48;

/// `sub_4917C0`: `table + 48 * (*(int*)(a1+2) >> 16)` = `table + 48 * i16(a1+4)`.
pub fn r595_4917c0_from_dword(dword_at_plus2: u32) -> u32 {
    let index = (dword_at_plus2 as i32) >> 16;
    let offset = (index as u32).wrapping_mul(R595_4917C0_STRIDE);
    R595_4917C0_TABLE_BASE.wrapping_add(offset)
}

pub fn r595_4917c0_from_word(word_at_plus4: i16) -> u32 {
    let offset = (word_at_plus4 as i32 as u32).wrapping_mul(R595_4917C0_STRIDE);
    R595_4917C0_TABLE_BASE.wrapping_add(offset)
}

/// Racer `road_block_ptr` values from tick-559 and tick-452 state JSONs.
pub const R595_ROAD_BLOCK_PTRS: [u32; 8] = [
    0x0061_173C,
    0x0061_173C,
    0x0061_173C,
    0x0061_1D24,
    0x0061_1D24,
    0x0061_230C,
    0x0061_230C,
    0x0061_230C,
];
/// `(*(int*)(road_block_ptr+2)) >> 16` from the dump (i16 at +4).
pub const R595_ROAD_BLOCK_INDEX: [i16; 8] = [0, 0, 0, 0, 0, 1, 1, 1];
pub const R595_TRACK_NODE_COUNT: u32 = 0x43F;
pub const R595_TABLE_ENTRY0: [u32; 12] = [
    0x0, 0x0, 0x4959E0, 0x496060, 0x495FF0, 0x5973C8, 0x640000, 0x20064, 0, 0, 0, 0,
];
pub const R595_TABLE_ENTRY1: [u32; 12] = [
    0x4702B0, 0x0, 0x470CA0, 0x470DE0, 0x470EF0, 0x71673A, 0xE, 0x20000, 0, 0, 0, 0x5B2D2C,
];

// ===========================================================================
// 5. sub_5405E0 @ 0x005405E0 - VidWall QFS selection (default branch)
// ===========================================================================

/// Six 6-byte strings at aCcor1 (0x5C3568) in all six dumps.
pub const R595_5405E0_CCOR1: [&str; 6] = ["ccor1", "fm501", "bz3r1", "p9111", "jxkr1", "ccam1"];
/// Six 6-byte strings at aHsv91 (0x5C34A0) in all six dumps.
pub const R595_5405E0_HSV91: [&str; 6] = ["hsv91", "ccor1", "fm501", "bz3r1", "p9111", "jxkr1"];
/// `sub_4FC9D0(14)` -> *(0x5BD2DC + 56) = 0x59BB5C.
pub const R595_5405E0_PREFIX: &str = "Data\\FeArt\\VidWall\\";
pub const R595_5405E0_PREFIX_PTR: u32 = 0x0059_BB5C;
pub const R595_5405E0_PREFIX_SLOT: u32 = 0x005B_D314;
/// Heap-resident resolved full paths in dialog capture (one per VidWall name).
pub const R595_5405E0_DIALOG_HEAP_SUFFIXES: [&str; 3] = [
    "Data\\FeArt\\VidWall\\ccor1.qfs",
    "Data\\FeArt\\VidWall\\bz3r1.qfs",
    "Data\\FeArt\\VidWall\\fm501.qfs",
];
pub const R595_5405E0_DWORD_8B1B94: u32 = 0;
pub const R595_5405E0_DWORD_5C37DE: u32 = 0x0002_3F80;
pub const R595_5405E0_DWORD_5C3758_RACE: u32 = 1;
pub const R595_5405E0_DWORD_5C3758_DIALOG: u32 = 2;
pub const R595_5405E0_DWORD_8B0F9C: u32 = 0;
pub const R595_5405E0_DWORD_8B0FA4_RACE: u32 = 4;
pub const R595_5405E0_DWORD_8B0FA4_DIALOG: u32 = 0;
pub const R595_5405E0_DWORD_729290_DIALOG: u32 = 0x0321_D740;

/// Outer gate at 0x5405E0: true = VidWall branch
/// (`if (dword_8B1B94 != 0 || HIWORD(dword_5C37DE) != 2) ... else VidWall`).
pub fn r595_5405e0_vidwall_branch(dword_8b1b94: u32, dword_5c37de: u32) -> bool {
    !(dword_8b1b94 != 0 || (dword_5c37de >> 16) != 2)
}

/// VidWall branch: `&aCcor1[6*dword_5C3758]` (or aHsv91 when 8B0F9C != 0),
/// then `sprintf(v20, "%s%s.qfs", sub_4FC9D0(14), name)`.
pub fn r595_5405e0_vidwall_qfs(dword_5c3758: u32, dword_8b0f9c: u32) -> Option<String> {
    let table: &[&str; 6] = if dword_8b0f9c != 0 {
        &R595_5405E0_HSV91
    } else {
        &R595_5405E0_CCOR1
    };
    table
        .get(dword_5c3758 as usize)
        .map(|name| format!("{}{}.qfs", R595_5405E0_PREFIX, name))
}

/// Draw-call constant arguments `[a2,a3,a4,a5,a6]` that the VidWall branch
/// passes to `sub_53E520`.  The first call always happens; the second
/// (`a2=0,a3=4,scale,scale,0`) only when `a6 == 0`.
pub fn r595_5405e0_draw_args(dword_8b0fa4: u32, dword_5c37de: u32, a6: u32) -> Vec<[u32; 5]> {
    let scale = 2 * (dword_5c37de >> 16);
    let mut calls = vec![[0, 4, dword_8b0fa4, scale, a6]];
    if a6 == 0 {
        calls.push([0, 4, scale, scale, 0]);
    }
    calls
}

// ===========================================================================
// 6. sub_4FBF90 @ 0x004FBF90 - blocking audio-channel wait (gate is 0)
// ===========================================================================

/// `dword_826518` in the six Round-595 dumps (the 7th, pause, adds no value).
pub const R595_4FBF90_DWORD_826518: u32 = 0;
/// Round 639: all seven dumps in the canonical kit order
/// (pairfinal, gstatecheck, gstatecheck2, inputlive, inputlive2, dialog, pause).
pub const R595_4FBF90_DWORD_826518_PER_DUMP: [u32; 7] = [0; 7];
/// Live values of the other body globals in all six dumps.
pub const R595_4FBF90_WORD_82650E: u16 = 0;
pub const R595_4FBF90_WORD_82650C: u16 = 1;
pub const R595_4FBF90_DWORD_826566: u32 = 0x0001_0000; // >>16 == 1 channel
pub const R595_4FBF90_WORD_826512: u16 = 0;
pub const R595_4FBF90_WORD_8264CE: u16 = 0;
pub const R595_4FBF90_DWORD_826584: u32 = 0;
pub const R595_4FBF90_DWORD_826168: u32 = 0;
pub const R595_4FBF90_DWORD_826524_0: u32 = 0;

/// `sub_4FBF90` starts with `if (dword_826518 != 0)`.  0 in 6/6 dumps.
pub fn r595_4fbf90_enters(dword_826518: u32) -> bool {
    dword_826518 != 0
}

/// Number of channels in the list branch: `dword_826566 >> 16`.
pub fn r595_4fbf90_channel_count(dword_826566: u32) -> u32 {
    dword_826566 >> 16
}

// ===========================================================================
// 7. sub_54AE20 @ 0x0054AE20 - audio channel level / per-tick step setter
// ===========================================================================

/// One 100-byte record at 0x9EF3B8 (25 dwords, stride 100).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R595AudioRecord {
    pub id: i32,       // +0x00
    pub active: u8,    // +0x0C
    pub group: u8,     // +0x37
    pub step: i32,     // +0x14 (dword 5)
    pub level: i32,    // +0x18 (dword 6), target << 16
    pub baseline: i32, // +0x1C (dword 7), old level at the call
}

/// The 32 records from pairfinal tick 559 (all six dumps have group==0 for
/// all 32 records).  Generated from the memory image by verify_dump_numbers_k.py.
pub const R595_AUDIO_RECORDS_PAIRFINAL: [R595AudioRecord; 32] = [
    R595AudioRecord {
        id: 1184,
        active: 1,
        group: 0,
        step: 0,
        level: 0,
        baseline: 1572864,
    },
    R595AudioRecord {
        id: 1057,
        active: 1,
        group: 0,
        step: 0,
        level: 0,
        baseline: 917504,
    },
    R595AudioRecord {
        id: 98,
        active: 0,
        group: 0,
        step: -51118,
        level: 0,
        baseline: 51126,
    },
    R595AudioRecord {
        id: 1091,
        active: 1,
        group: 0,
        step: 0,
        level: 0,
        baseline: 655360,
    },
    R595AudioRecord {
        id: 1124,
        active: 1,
        group: 0,
        step: 0,
        level: 0,
        baseline: 524288,
    },
    R595AudioRecord {
        id: 1157,
        active: 1,
        group: 0,
        step: 0,
        level: 0,
        baseline: 1310720,
    },
    R595AudioRecord {
        id: 1222,
        active: 1,
        group: 0,
        step: 0,
        level: 0,
        baseline: 458752,
    },
    R595AudioRecord {
        id: 1255,
        active: 1,
        group: 0,
        step: 0,
        level: 0,
        baseline: 5111808,
    },
    R595AudioRecord {
        id: 1288,
        active: 0,
        group: 0,
        step: 0,
        level: 0,
        baseline: 1703936,
    },
    R595AudioRecord {
        id: 1321,
        active: 0,
        group: 0,
        step: 0,
        level: 0,
        baseline: 1900544,
    },
    R595AudioRecord {
        id: 1354,
        active: 0,
        group: 0,
        step: 0,
        level: 0,
        baseline: 2293760,
    },
    R595AudioRecord {
        id: 1387,
        active: 0,
        group: 0,
        step: 0,
        level: 0,
        baseline: 1769472,
    },
    R595AudioRecord {
        id: 1420,
        active: 0,
        group: 0,
        step: 0,
        level: 0,
        baseline: 6422528,
    },
    R595AudioRecord {
        id: 1453,
        active: 0,
        group: 0,
        step: 0,
        level: 0,
        baseline: 1376256,
    },
    R595AudioRecord {
        id: 1486,
        active: 0,
        group: 0,
        step: 0,
        level: 0,
        baseline: 6422528,
    },
    R595AudioRecord {
        id: 1519,
        active: 0,
        group: 0,
        step: 0,
        level: 0,
        baseline: 6422528,
    },
    R595AudioRecord {
        id: 1552,
        active: 1,
        group: 0,
        step: 0,
        level: 0,
        baseline: 6422528,
    },
    R595AudioRecord {
        id: 1585,
        active: 0,
        group: 0,
        step: -13107,
        level: -65536,
        baseline: -13107,
    },
    R595AudioRecord {
        id: 626,
        active: 0,
        group: 0,
        step: 0,
        level: 0,
        baseline: 2490368,
    },
    R595AudioRecord {
        id: 659,
        active: 0,
        group: 0,
        step: 0,
        level: 0,
        baseline: 2490368,
    },
    R595AudioRecord {
        id: 692,
        active: 0,
        group: 0,
        step: 0,
        level: 0,
        baseline: 2490368,
    },
    R595AudioRecord {
        id: 725,
        active: 0,
        group: 0,
        step: 0,
        level: 0,
        baseline: 2490368,
    },
    R595AudioRecord {
        id: 758,
        active: 0,
        group: 0,
        step: 0,
        level: 0,
        baseline: 2490368,
    },
    R595AudioRecord {
        id: 791,
        active: 0,
        group: 0,
        step: 0,
        level: 0,
        baseline: 2490368,
    },
    R595AudioRecord {
        id: 824,
        active: 0,
        group: 0,
        step: 0,
        level: 0,
        baseline: 2490368,
    },
    R595AudioRecord {
        id: 857,
        active: 0,
        group: 0,
        step: 0,
        level: 0,
        baseline: 2490368,
    },
    R595AudioRecord {
        id: 890,
        active: 0,
        group: 0,
        step: 0,
        level: 0,
        baseline: 2490368,
    },
    R595AudioRecord {
        id: 923,
        active: 0,
        group: 0,
        step: 0,
        level: 0,
        baseline: 2490368,
    },
    R595AudioRecord {
        id: 956,
        active: 0,
        group: 0,
        step: 0,
        level: 0,
        baseline: 2490368,
    },
    R595AudioRecord {
        id: 989,
        active: 0,
        group: 0,
        step: 0,
        level: 0,
        baseline: 2490368,
    },
    R595AudioRecord {
        id: 1022,
        active: 1,
        group: 0,
        step: 0,
        level: 0,
        baseline: 0,
    },
    R595AudioRecord {
        id: 1055,
        active: 1,
        group: 0,
        step: 0,
        level: 0,
        baseline: 1048576,
    },
];

pub const R595_AUDIO_GATE_9EF370: u8 = 1;
/// Dialog capture's BYTE2(dword_9EF372) is 1 (nested lock), race captures 0.
pub const R595_AUDIO_REENTRANCY_RACE: u8 = 0;
pub const R595_AUDIO_REENTRANCY_DIALOG: u8 = 1;
/// Active record indices observed in each capture.
pub const R595_AUDIO_ACTIVE_PAIRFINAL: [usize; 10] = [0, 1, 3, 4, 5, 6, 7, 16, 30, 31];
pub const R595_AUDIO_ACTIVE_DIALOG: [usize; 2] = [1, 16];
pub const R595_AUDIO_ACTIVE_DIALOG_IDS: [i32; 2] = [0x41, 0x230];

/// `sub_564F18(id)`: `idx = id & 0x1F`; accept when `record[idx].active != 0`
/// and `record[idx].id == id`, else -8.  Negative ids return -8.
pub fn r595_564f18_lookup(records: &[R595AudioRecord; 32], id: i32) -> Result<usize, i32> {
    if id < 0 {
        return Err(-8);
    }
    let idx = (id & 0x1F) as usize;
    if records[idx].active != 0 && records[idx].id == id {
        Ok(idx)
    } else {
        Err(-8)
    }
}

/// `sub_54AE20` (EAX=id, EDX=span, EBX=target):
///  * gate byte_9EF370 == 0 -> -10;
///  * sub_564F18(id) < 0 -> -8;
///  * span <= 0 -> 1;
///  * `v8 = target << 16`;
///  * group == 0: `rec.level = v8; rec.step = (v8 - rec.baseline) / span`;
///  * group != 0: do the same for every record with the same group, active
///    byte == 1 and id >= 0.
pub fn r595_54ae20_apply(
    records: &mut [R595AudioRecord; 32],
    gate_9ef370: u8,
    id: i32,
    span: i32,
    target: i32,
) -> Result<(), i32> {
    if gate_9ef370 == 0 {
        return Err(-10);
    }
    let idx = r595_564f18_lookup(records, id)?;
    let span = if span <= 0 { 1 } else { span };
    let level = ((target as u32) << 16) as i32;
    let group = records[idx].group;
    if group != 0 {
        for r in records.iter_mut() {
            if r.group == group && r.active == 1 && r.id >= 0 {
                let diff = level.wrapping_sub(r.baseline);
                r.level = level;
                r.step = r595_idiv(diff, span);
            }
        }
    } else {
        let r = &mut records[idx];
        let diff = level.wrapping_sub(r.baseline);
        r.level = level;
        r.step = r595_idiv(diff, span);
    }
    Ok(())
}

// ===========================================================================
// 8. sub_54CA40 @ 0x0054CA40 - copy 0x38-byte draw state; NULL branch
// ===========================================================================

/// Callback pointer stored at dword_5C6864 in all six dumps.
pub const R595_54CA40_CALLBACK_PTR: u32 = 0x0057_4090;
/// Bytes 0x5740B1..0x5740D1 of sub_574090: `test ebx,ebx; je +0x13; ...;
/// mov eax,1; pop esi; pop edx; pop ebx; ret` (the NULL-argument return path).
pub const R595_574090_NULL_PATH_CODE: [u8; 32] = [
    0x85, 0xDB, 0x74, 0x13, 0x8A, 0x63, 0x1E, 0x84, 0xE4, 0x74, 0x05, 0x80, 0xFC, 0xFF, 0x75, 0x17,
    0x8B, 0x73, 0x34, 0x85, 0xF6, 0x75, 0x1F, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x5E, 0x5A, 0x5B, 0xC3,
];
pub const R595_574090_NULL_RETURN: i32 = 1;
pub const R595_54CA40_DWORD_5C3994: u32 = 0;
pub const R595_54CA40_DWORD_5C3998: u32 = 0;

/// The 56 bytes at 0x5C4470 after the a1 == NULL branch, from pairfinal.
pub const R595_CA40_BLOCK_PAIRFINAL: [u32; 14] =
    [0, 0, 0, 0, 0, 0, 0, 0x0001_7810, 0, 0, 0, 0, 0x052E_0830, 0];
pub const R595_CA40_BLOCK_DIALOG: [u32; 14] =
    [0, 0, 0, 0, 0, 0, 0, 0x0001_7810, 0, 0, 0, 0, 0x0295_0830, 0];

/// `sub_54CA40` a1 == NULL branch:
///  * sub_547C8C zeroes 0x38 bytes at 0x5C4470;
///  * bytes 5C448C..8E <- bytes 5C44C4..C6;
///  * dword 5C44A0 <- dword 5C44D8.
pub fn r595_54ca40_null_branch(three_bytes: [u8; 3], dword_5c44d8: u32) -> [u8; 56] {
    let mut out = [0u8; 56];
    out[0x1C..0x1F].copy_from_slice(&three_bytes);
    out[0x30..0x34].copy_from_slice(&dword_5c44d8.to_le_bytes());
    out
}

/// `sub_574090(a1)` as used through dword_5C6864: for a1 == NULL, the first
/// `test ebx,ebx; je` reaches `mov eax,1`, so the callback returns 1.
pub fn r595_574090_null_arg_return() -> i32 {
    R595_574090_NULL_RETURN
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---------------------------------------------------------------------
    // 1. sub_451320
    // ---------------------------------------------------------------------
    #[test]
    fn r595_451320_wrapper_bytes_and_guard_tables_match_dump() {
        // The caller-visible code is the whole function: mov edx,[ebp-4]; mov eax,1; call rel32.
        assert_eq!(R595_451320_CODE[13..18], [0xB8, 1, 0, 0, 0]);
        assert_eq!(R595_451320_CALL_REL, -1479);
        assert_eq!(
            0x0045_1337u32.wrapping_add(R595_451320_CALL_REL as u32),
            R595_450D70_TARGET
        );
        assert_eq!(
            r595_451320_call_target(&R595_451320_CODE),
            Some(R595_450D70_TARGET)
        );
        assert_eq!(R595_451320_OPCODE, 1);

        // Tables as captured in six dumps (identical values).
        assert_eq!(R595_450D70_FIELD_COUNT, [1, 2, 2, 2, 2, 1, 1, 0x28]);
        assert_eq!(R595_450D70_RECORD_SIZE[1], 0xA8);
        assert_eq!(R595_450D70_TEMPLATE_PTR[1], 0x6796A0);
        assert_eq!(R595_450D70_SLOT_PTR[1], 0x679654);
        assert!(R595_450D70_TEMPLATE1_WORDS.iter().all(|w| *w == 0));
        assert_eq!(R595_450D70_DWORD_7C4B80, 1);
        assert_eq!(R595_450D70_DWORD_7C4B80, R595_450D70_DWORD_67BE74_0);
        assert_eq!(R595_450D70_CALLER_RECORD_72B450, [0u32; 7]);

        // field_count[1]=2 > 1.  The guard compares `record[1]`, where
        // `record` is the caller's EDX parameter (stored at [ebp-4] and read
        // via `cmp dword [eax+4],1` at 0x450D9B), NOT the all-zero template
        // at off_5B07A0[1].  The template is only used for matching later.
        // Round 639 correction: the dump's zero template cannot select the
        // early-return path.
        let field_count = R595_450D70_FIELD_COUNT[1];
        assert_eq!(R595_450D70_TEMPLATE1_WORDS[1], 0);
        assert!(!r595_450d70_field_gate(field_count, 0));
        assert!(!r595_450d70_field_gate(2, 0));
        assert!(r595_450d70_field_gate(2, 1));
        assert!(r595_450d70_field_gate(1, 0));

        // In all dumps dword_7C4B80 == dword_67BE74[0] -> the reseed path is
        // not taken for opcode 1.
        assert!(!r595_450d70_needs_reseed(
            R595_451320_OPCODE,
            R595_450D70_DWORD_7C4B80,
            R595_450D70_DWORD_67BE74_0
        ));
        assert!(r595_450d70_needs_reseed(1, 2, 1));
        // Template first two dwords are zero in all dumps.
        assert!(r595_450d70_record_matches(2, (0, 0), (0, 0)));
        assert!(!r595_450d70_record_matches(2, (0, 0), (0, 1)));
        assert!(r595_450d70_record_matches(2, (0x100, 1), (0x100, 1)));
    }

    #[test]
    fn r645_w3_451320_dump_code_oracle_450d70_paths() {
        // Seven dumps executed 0x451320 with a scratch record (EDX) and
        // ECX=a3.  The real 0x450D70 body ran; 4536F0 / 453660 / 4502A0 /
        // 4500D0 were recorder stubs.  Opcode 1 (field_count=2):
        //  * record[1]=0 or -5 -> return 0 before any lookup;
        //  * record[1]=1, template first dword zero: 4536F0(i=1) -> 1,
        //    again i=2 -> 0; the saved first index (1) is passed to
        //    453660(eax=1, edx=1, ebx=record), no 4502A0, return 1;
        //  * immediate EOF at i=1 -> 4502A0(eax=1, edx=&i, ecx=a3) then
        //    453660(eax=1, edx=1, ebx=record), return 1;
        //  * template (written by the stub at ebx=0x6796A0) 0xAAAA,1 matches
        //    record 0xAAAA,1 -> 453660; its return 1 -> return 1, 0 -> 0;
        //    template 0xAAAA,2 mismatches -> continue, EOF at i=2 calls
        //    4502A0 then 453660(edx=2), return 1;
        //  * 7C4B80=2 != 67BE74[0]=1 -> 4500D0 with ecx=a3 is called.
        assert_eq!(R595_451320_OPCODE, 1);
        assert_eq!(R595_450D70_FIELD_COUNT[1], 2);
        assert_eq!(R595_450D70_TEMPLATE_PTR[1], 0x0067_96A0);
        assert_eq!(R595_450D70_RECORD_SIZE[1], 0xA8);
        assert!(!r595_450d70_field_gate(2, 0));
        assert!(!r595_450d70_field_gate(2, -5));
        assert!(r595_450d70_field_gate(2, 1));
        assert!(r595_450d70_needs_reseed(1, 2, 1));
        assert!(!r595_450d70_needs_reseed(1, 1, 1));
        assert!(r595_450d70_record_matches(2, (0xAAAA, 1), (0xAAAA, 1)));
        assert!(!r595_450d70_record_matches(2, (0xAAAA, 1), (0xAAAA, 2)));
        // Template first dwords in the captured dump are zero, so the loop
        // appends at the first non-matching index instead of breaking.
        assert!(R595_450D70_TEMPLATE1_WORDS.iter().all(|w| *w == 0));
        assert_eq!(R595_450D70_TEMPLATE1_WORDS[0], 0);
    }

    // ---------------------------------------------------------------------
    // 2. sub_52E200
    // ---------------------------------------------------------------------
    #[test]
    fn r595_52e200_stream_ring_consumption_matches_all_dump_observations() {
        assert_eq!(R595_STRM_MAGIC, 0x4D52_5453);
        assert!(r595_52c700_valid(R595_STRM_MAGIC));
        assert!(!r595_52c700_valid(0x1234_5678));
        for v in R595_STRM_ALL.iter() {
            // +40 state, +44/+48 args, +52 threshold, +56 flag; all six dumps.
            assert_eq!(v.state, 2);
            assert_eq!((v.f44, v.f48, v.f52, v.f56), (0x96, 0x32, 0, 0));
            // +60 == sum of the pending packet lengths, split into 0x62c / 0x64c.
            assert_eq!(v.n62c * 0x62C + v.n64c * 0x64C, v.remaining);
            assert_eq!(v.n62c + v.n64c, v.packets);
            assert_eq!(v.fences, 1);
            // Cursor window check (sub_52E200's second condition).
            assert!(r595_52e200_range_ok(v, v.cursor));
            assert!(!r595_52e200_range_ok(v, v.base - 4));
            assert!(!r595_52e200_range_ok(v, v.end - 7));
            assert!(r595_52e200_range_ok(v, v.end - 8));
            // The -2 consumed packet + its length ends exactly on the +64 cursor.
            if let Some(marker) = v.consumed_marker {
                assert_eq!(marker + v.consumed_len, v.cursor);
                assert_eq!(r595_52e200_mark_value(-2), None);
            }
            // Model the very next consume: +64 packet with its dumped head length.
            let consumed = r595_52e200_consume(v, v.cursor, v.head_len, 0x100).unwrap();
            assert_eq!(consumed.remaining, v.remaining - v.head_len);
            assert_eq!(consumed.f56, 0);
            assert_eq!(consumed.state, 1); // 2 -> 1
            assert_eq!(consumed.refill_arg, Some(0x96)); // f56==0 -> *(v4+44)
        }
        // Specific packet counts for the captures.
        assert_eq!(
            (
                R595_STRM_PAIRFINAL.packets,
                R595_STRM_PAIRFINAL.n62c,
                R595_STRM_PAIRFINAL.n64c
            ),
            (121, 61, 60)
        );
        assert_eq!(R595_STRM_PAIRFINAL.remaining, 0x2F24C);
        assert_eq!(
            (
                R595_STRM_INPUTLIVE.packets,
                R595_STRM_INPUTLIVE.n62c,
                R595_STRM_INPUTLIVE.n64c
            ),
            (122, 61, 61)
        );
        assert_eq!(R595_STRM_INPUTLIVE.remaining, 0x2F898);
        assert_eq!(
            (
                R595_STRM_DIALOG.packets,
                R595_STRM_DIALOG.n62c,
                R595_STRM_DIALOG.n64c
            ),
            (119, 59, 60)
        );
        assert_eq!(R595_STRM_DIALOG.remaining, 0x2E5F4);
        assert_eq!(R595_STRM_DIALOG.head_len, 0x64C);
        assert_eq!(R595_STRM_DIALOG.consumed_marker, Some(0x02A0_E668));
        assert_eq!(R595_STRM_DIALOG.consumed_len, 0x62C);

        // Already-branded -2 packet is rejected before any state change.
        assert!(r595_52e200_mark_value(0x100).is_some());
        assert!(
            r595_52e200_consume(&R595_STRM_PAIRFINAL, R595_STRM_PAIRFINAL.cursor, 0x62C, -2)
                .is_none()
        );
        assert!(r595_52e200_consume(
            &R595_STRM_PAIRFINAL,
            R595_STRM_PAIRFINAL.base - 4,
            0x62C,
            0x100
        )
        .is_none());
        // Threshold crossing model (sub_52C7B0): v5=0x2f24c -> v5-a2=0x2ec20, threshold 0 not crossed.
        assert_eq!(
            r595_52c7b0_adjust(0x2F24C, 0x62C, 0, 0),
            (0x2F24C - 0x62C, 0)
        );
        assert_eq!(r595_52c7b0_adjust(0x100, 0x10, 0x80, 0), (0xF0, 0));
        assert_eq!(r595_52c7b0_adjust(0x90, 0x20, 0x80, 0), (0x70, 1));
    }

    // ---------------------------------------------------------------------
    // 3. sub_469130
    // ---------------------------------------------------------------------
    #[test]
    fn r595_469130_immediate_stores_decode_and_overwrite_dump_values() {
        assert_eq!(R595_469130_CODE.len(), 60);
        assert_eq!(&R595_469130_CODE[..4], &[0x52, 0x55, 0x89, 0xE5]);
        assert_eq!(&R595_469130_CODE[4..9], &[0xBA, 0xFF, 0xFF, 0xFF, 0xFF]);
        let mut at = 9usize;
        for (i, addr) in R595_469130_ADDRS.iter().enumerate() {
            assert_eq!(R595_469130_CODE[at], 0x89, "store#{i} opcode");
            assert_eq!(R595_469130_CODE[at + 1], 0x15, "store#{i} modrm");
            let encoded = u32::from_le_bytes([
                R595_469130_CODE[at + 2],
                R595_469130_CODE[at + 3],
                R595_469130_CODE[at + 4],
                R595_469130_CODE[at + 5],
            ]);
            assert_eq!(encoded, *addr, "store#{i} target");
            at += 6;
        }
        assert_eq!(at, 57);
        assert_eq!(&R595_469130_CODE[57..], &[0x5D, 0x5A, 0xC3]);

        // Live pairfinal values in store order are partially overwritten by
        // later writers; the function itself writes all 8 dwords to -1.
        let mut globals = R595_469130_PAIRFINAL_LIVE;
        assert_eq!(globals, [0, 1, 0, 1, 0xff, 0xff96_96c8, 1, 0x10d6]);
        r595_469130_apply(&mut globals);
        assert_eq!(globals, [u32::MAX; 8]);
        let mut dialog = R595_469130_DIALOG_LIVE;
        assert_eq!(dialog[4..7], [u32::MAX; 3]);
        assert_eq!(dialog[7], 0x100B);
        r595_469130_apply(&mut dialog);
        assert_eq!(dialog, [u32::MAX; 8]);
    }

    // ---------------------------------------------------------------------
    // 4. sub_4917C0
    // ---------------------------------------------------------------------
    #[test]
    fn r595_4917c0_road_block_indices_resolve_dumped_table_entries() {
        assert_eq!(R595_4917C0_CODE.len(), 41);
        assert_eq!(&R595_4917C0_CODE[31..36], &[0x05, 0x70, 0xC8, 0x68, 0x00]); // add eax,0x68c870
        assert_eq!(r595_4917c0_from_word(0), 0x0068_C870);
        assert_eq!(r595_4917c0_from_word(1), 0x0068_C8A0);
        assert_eq!(r595_4917c0_from_dword(0x0000_0000), 0x0068_C870);
        assert_eq!(r595_4917c0_from_dword(0x0001_0000), 0x0068_C8A0);
        assert_eq!(r595_4917c0_from_dword(0x0001_FFFF), 0x0068_C8A0); // >>16 == 1
        assert_eq!(R595_4917C0_STRIDE, 48);
        assert_eq!(R595_TRACK_NODE_COUNT, 0x43F);

        // Eight racers, both tick-559 and tick-452 JSONs.
        for (i, p) in R595_ROAD_BLOCK_PTRS.iter().enumerate() {
            let idx = R595_ROAD_BLOCK_INDEX[i];
            let dword_at_plus2 = if idx == 0 { 0 } else { 0x0001_0000 };
            let target = r595_4917c0_from_dword(dword_at_plus2);
            let expect = R595_4917C0_TABLE_BASE + 48 * idx as u32;
            assert_eq!(target, expect, "racer {i} target");
            assert_eq!(r595_4917c0_from_word(idx), expect);
            assert!(*p != 0);
        }
        assert_eq!(R595_ROAD_BLOCK_INDEX, [0, 0, 0, 0, 0, 1, 1, 1]);
        assert_eq!(
            R595_TABLE_ENTRY0,
            [0x0, 0x0, 0x4959E0, 0x496060, 0x495FF0, 0x5973C8, 0x640000, 0x20064, 0, 0, 0, 0]
        );
        assert_eq!(
            R595_TABLE_ENTRY1,
            [
                0x4702B0, 0x0, 0x470CA0, 0x470DE0, 0x470EF0, 0x71673A, 0xE, 0x20000, 0, 0, 0,
                0x5B2D2C
            ]
        );
        // Negative index arithmetic wraps exactly like the 32-bit code.
        assert_eq!(r595_4917c0_from_word(-1), 0x0068_C870u32.wrapping_sub(48));
    }

    // ---------------------------------------------------------------------
    // 5. sub_5405E0
    // ---------------------------------------------------------------------
    #[test]
    fn r595_5405e0_vidwall_name_and_draw_args_follow_dump_state() {
        assert_eq!(
            R595_5405E0_CCOR1,
            ["ccor1", "fm501", "bz3r1", "p9111", "jxkr1", "ccam1"]
        );
        assert_eq!(
            R595_5405E0_HSV91,
            ["hsv91", "ccor1", "fm501", "bz3r1", "p9111", "jxkr1"]
        );
        assert_eq!(R595_5405E0_PREFIX, "Data\\FeArt\\VidWall\\");
        assert_eq!(R595_5405E0_PREFIX_PTR, 0x0059_BB5C);
        assert_eq!(R595_5405E0_PREFIX_SLOT, 0x005B_D314);
        // All six dumps: 8B1B94=0, 5C37DE=0x00023f80 (hi=2) -> VidWall branch.
        for _ in 0..6 {
            assert!(r595_5405e0_vidwall_branch(0, 0x0002_3F80));
        }
        assert!(r595_5405e0_vidwall_branch(0, 0x0002_3F80));
        assert!(!r595_5405e0_vidwall_branch(1, 0x0002_3F80));
        assert!(!r595_5405e0_vidwall_branch(0, 0x0003_3F80));

        // Race dumps: 5C3758=1, 8B0F9C=0 -> aCcor1[1]="fm501".
        assert_eq!(
            r595_5405e0_vidwall_qfs(1, 0).as_deref(),
            Some("Data\\FeArt\\VidWall\\fm501.qfs")
        );
        // Dialog dump: 5C3758=2 -> aCcor1[2]="bz3r1".
        assert_eq!(
            r595_5405e0_vidwall_qfs(2, 0).as_deref(),
            Some("Data\\FeArt\\VidWall\\bz3r1.qfs")
        );
        // Index 0 is the initial menu name that also left a heap copy.
        assert_eq!(
            r595_5405e0_vidwall_qfs(0, 0).as_deref(),
            Some("Data\\FeArt\\VidWall\\ccor1.qfs")
        );
        // 8B0F9C!=0 selects aHsv91 (index 1 -> ccor1; index 0 -> hsv91).
        assert_eq!(
            r595_5405e0_vidwall_qfs(0, 1).as_deref(),
            Some("Data\\FeArt\\VidWall\\hsv91.qfs")
        );
        assert!(r595_5405e0_vidwall_qfs(6, 0).is_none());

        // Every dialog heap full-path suffix contains our prefixes.
        for s in R595_5405E0_DIALOG_HEAP_SUFFIXES {
            assert!(s.starts_with(R595_5405E0_PREFIX));
            assert!(s.ends_with(".qfs"));
        }
        assert_eq!(
            R595_5405E0_DIALOG_HEAP_SUFFIXES,
            [
                "Data\\FeArt\\VidWall\\ccor1.qfs",
                "Data\\FeArt\\VidWall\\bz3r1.qfs",
                "Data\\FeArt\\VidWall\\fm501.qfs",
            ]
        );
        // draw args: pairfinal (8B0FA4=4) -> two identical (a2,a3,a4,a5,a6)=[0,4,4,4,0].
        assert_eq!(
            r595_5405e0_draw_args(4, 0x23F80, 0),
            vec![[0, 4, 4, 4, 0], [0, 4, 4, 4, 0]]
        );
        // dialog (8B0FA4=0) -> first call has a4=0, second 4.
        assert_eq!(
            r595_5405e0_draw_args(0, 0x23F80, 0),
            vec![[0, 4, 0, 4, 0], [0, 4, 4, 4, 0]]
        );
        // a6!=0 -> only the first call.
        assert_eq!(r595_5405e0_draw_args(4, 0x23F80, 7), vec![[0, 4, 4, 4, 7]]);
        assert_eq!(R595_5405E0_DWORD_5C3758_RACE, 1);
        assert_eq!(R595_5405E0_DWORD_5C3758_DIALOG, 2);
        assert_eq!(R595_5405E0_DWORD_729290_DIALOG, 0x0321_D740);
    }

    // ---------------------------------------------------------------------
    // 6. sub_4FBF90
    // ---------------------------------------------------------------------
    #[test]
    fn r595_4fbf90_dump_state_gate_skips_body() {
        // Six captures all have dword_826518 == 0: the top-level if is skipped.
        assert_eq!(R595_4FBF90_DWORD_826518, 0);
        assert!(!r595_4fbf90_enters(R595_4FBF90_DWORD_826518));
        assert!(r595_4fbf90_enters(1));
        // What the body *would* see if the gate were non-zero.
        assert_eq!(R595_4FBF90_WORD_82650E, 0);
        assert_eq!(R595_4FBF90_WORD_82650C, 1);
        assert_eq!(R595_4FBF90_DWORD_826566, 0x0001_0000);
        assert_eq!(r595_4fbf90_channel_count(R595_4FBF90_DWORD_826566), 1);
        assert_eq!(R595_4FBF90_WORD_826512, 0);
        assert_eq!(R595_4FBF90_WORD_8264CE, 0);
        assert_eq!(R595_4FBF90_DWORD_826584, 0);
        assert_eq!(R595_4FBF90_DWORD_826168, 0);
        assert_eq!(R595_4FBF90_DWORD_826524_0, 0);
    }

    /// Round 639: the pause dump fills the 7th slot; its gate is 0 too, and
    /// all body globals read identically.  The whole function body is behind
    /// this one global, so all seven captured states skip it (no writes).
    #[test]
    fn r595_4fbf90_pause_gate_is_zero_and_all_seven_skip_the_body() {
        assert_eq!(R595_4FBF90_DWORD_826518_PER_DUMP, [0u32; 7]);
        for &gate in &R595_4FBF90_DWORD_826518_PER_DUMP {
            assert_eq!(gate, R595_4FBF90_DWORD_826518);
            assert!(!r595_4fbf90_enters(gate));
        }
        assert!(r595_4fbf90_enters(1));
    }

    // ---------------------------------------------------------------------
    // 7. sub_54AE20
    // ---------------------------------------------------------------------
    #[test]
    fn r595_54ae20_lookup_and_level_step_match_dump_records() {
        let recs = R595_AUDIO_RECORDS_PAIRFINAL;
        assert_eq!(R595_AUDIO_GATE_9EF370, 1);
        assert_eq!(R595_AUDIO_REENTRANCY_RACE, 0);
        assert_eq!(R595_AUDIO_REENTRANCY_DIALOG, 1);
        // All 32 records have group byte (+55) == 0 in all six dumps; the
        // pairfinal array mirrors that.
        assert!(recs.iter().all(|r| r.group == 0));
        assert_eq!(recs[31].id, 0x41F);
        assert_eq!(recs[31].id, 1055);
        assert_eq!(recs[0].id, 0x4A0);
        assert_eq!(recs[0].id, 1184);
        assert_eq!(recs[1].id, 0x421);
        // Lookup rule: (id & 0x1f) index, active byte and id both must match.
        assert_eq!(r595_564f18_lookup(&recs, 1184), Ok(0));
        assert_eq!(r595_564f18_lookup(&recs, 1057), Ok(1));
        assert_eq!(r595_564f18_lookup(&recs, 1055), Ok(31));
        assert_eq!(r595_564f18_lookup(&recs, 1157), Ok(5));
        assert_eq!(r595_564f18_lookup(&recs, 7), Err(-8)); // 7 != 0x4e7
        assert_eq!(r595_564f18_lookup(&recs, -1), Err(-8));
        assert_eq!(r595_564f18_lookup(&recs, 1585), Err(-8)); // index 17 inactive

        // Active records in pairfinal; dialog has only indices [1,16].
        let active: Vec<usize> = recs
            .iter()
            .enumerate()
            .filter(|(_, r)| r.active != 0)
            .map(|(i, _)| i)
            .collect();
        assert_eq!(active, R595_AUDIO_ACTIVE_PAIRFINAL.to_vec());
        assert_eq!(R595_AUDIO_ACTIVE_DIALOG, [1, 16]);
        assert_eq!(R595_AUDIO_ACTIVE_DIALOG_IDS, [0x41, 0x230]);

        // Residual post-state: record[17] (id=1585) was left by an earlier
        // sub_54AE20 call with target=-1 (level=-65536) and span=4.
        let r17 = recs[17];
        assert_eq!((r17.id, r17.active, r17.baseline), (1585, 0, -13107));
        assert_eq!((r17.level, r17.step), (-65536, -13107));
        assert_eq!(r17.level, (-1i32) << 16);
        assert_eq!(r17.level % 65536, 0);
        assert_eq!((r17.level - r17.baseline) / 4, r17.step); // -52429 / 4 = -13107
                                                              // Reproduce the same result through the pure model: span=4, target=-1.
        let mut scratch = recs;
        scratch[17].active = 1; // caller-side active flag was set at the time
        assert_eq!(r595_54ae20_apply(&mut scratch, 1, 1585, 4, -1), Ok(()));
        assert_eq!((scratch[17].level, scratch[17].step), (-65536, -13107));
        assert_eq!(scratch[17].baseline, r17.baseline);

        // Fresh single-record branch from current pairfinal values.
        let mut m = recs;
        assert_eq!(r595_54ae20_apply(&mut m, 1, 1055, 5, -1), Ok(()));
        assert_eq!(m[31].level, -65536);
        assert_eq!(m[31].step, -222822); // (-65536 - 1048576) / 5, trunc toward zero
        assert_eq!(m[31].baseline, 1048576);
        assert_eq!(m[30], recs[30]);

        let mut m2 = recs;
        assert_eq!(r595_54ae20_apply(&mut m2, 1, 1184, 3, 16), Ok(()));
        assert_eq!(m2[0].level, 16 << 16);
        assert_eq!(m2[0].step, -174762); // (0x100000 - 0x180000) / 3
        assert_eq!(m2[0].baseline, 1572864);

        // span <= 0 is clamped to 1 (dump rule `if (a1 <= 0) a1 = 1`).
        let mut m3 = recs;
        assert_eq!(r595_54ae20_apply(&mut m3, 1, 1157, 0, 0), Ok(()));
        assert_eq!(m3[5].level, 0);
        assert_eq!(m3[5].step, -1310720); // (0 - 1310720) / 1
        let mut m4 = recs;
        assert_eq!(r595_54ae20_apply(&mut m4, 1, 1157, -7, 0), Ok(()));
        assert_eq!(m4[5], m3[5]);

        // Gate byte 0 -> -10 and no mutation; bad id -> -8 and no mutation.
        let mut m5 = recs;
        assert_eq!(r595_54ae20_apply(&mut m5, 0, 1055, 5, -1), Err(-10));
        assert_eq!(m5, recs);
        assert_eq!(r595_54ae20_apply(&mut m5, 1, 7, 5, -1), Err(-8));
        assert_eq!(m5, recs);
    }

    // ---------------------------------------------------------------------
    // 8. sub_54CA40
    // ---------------------------------------------------------------------
    fn dwords_to_bytes(dw: &[u32; 14]) -> [u8; 56] {
        let mut out = [0u8; 56];
        for (i, w) in dw.iter().enumerate() {
            out[4 * i..4 * i + 4].copy_from_slice(&w.to_le_bytes());
        }
        out
    }

    #[test]
    fn r595_54ca40_null_branch_reconstructs_dumped_global_state() {
        assert_eq!(R595_54CA40_CALLBACK_PTR, 0x0057_4090);
        assert_eq!(R595_54CA40_DWORD_5C3994, 0);
        assert_eq!(R595_54CA40_DWORD_5C3998, 0);

        // sub_574090(EBX=0) path: test ebx,ebx; je +0x13 -> mov eax,1.
        let code = R595_574090_NULL_PATH_CODE;
        assert_eq!(&code[..2], &[0x85, 0xDB]);
        assert_eq!(code[2], 0x74);
        assert_eq!(code[3], 0x13);
        assert_eq!(code[2 + 2 + 0x13], 0xB8); // target offset 23
        assert_eq!(&code[23..28], &[0xB8, 0x01, 0x00, 0x00, 0x00]);
        assert_eq!(&code[28..], &[0x5E, 0x5A, 0x5B, 0xC3]);
        assert_eq!(r595_574090_null_arg_return(), 1);

        // The a1==NULL branch output equals the 56 bytes actually at 0x5C4470.
        let three = [0x10, 0x78, 0x01]; // 5C44C4..C6
        let pair_block = r595_54ca40_null_branch(three, 0x052E_0830); // 5C44D8 pairfinal
        assert_eq!(pair_block, dwords_to_bytes(&R595_CA40_BLOCK_PAIRFINAL));
        assert_eq!(&pair_block[0x1C..0x1F], &[0x10, 0x78, 0x01]);
        assert_eq!(&pair_block[0x30..0x34], &0x052E_0830u32.to_le_bytes());
        assert!(pair_block[..0x1C].iter().all(|b| *b == 0));
        assert!(pair_block[0x1F..0x30].iter().all(|b| *b == 0));
        assert!(pair_block[0x34..].iter().all(|b| *b == 0));
        let dialog_block = r595_54ca40_null_branch(three, 0x0295_0830);
        assert_eq!(dialog_block, dwords_to_bytes(&R595_CA40_BLOCK_DIALOG));
        assert_eq!(R595_CA40_BLOCK_PAIRFINAL[7], 0x0001_7810);
        assert_eq!(R595_CA40_BLOCK_PAIRFINAL[12], 0x052E_0830);
        assert_eq!(R595_CA40_BLOCK_DIALOG[12], 0x0295_0830);
    }
}
