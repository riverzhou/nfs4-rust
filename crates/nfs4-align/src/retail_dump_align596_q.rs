//! Round 596 Batch Q -- dump-numeric alignment of eight small high-caller helpers.
//!
//! Evidence is limited to Hex-Rays decompilation (`re/decompiled/all/...`), the
//! disassembly read back from the read-only full-process dumps, and numeric
//! memory observations in:
//!
//! * `build/rdc/{pairfinal,gstatecheck,gstatecheck2,inputlive,inputlive2}.full.bin`
//!   (sparse full-process dumps; guest VA == preferred image base 0x400000),
//! * the R593-A dialog snapshot
//!   `build/recon/agent_round594/capture_A/attempt6/dialog_snapshot.full.bin`,
//! * the R595-C pause snapshot
//!   `build/recon/agent_round595/capture_C/pause_snapshot.full.bin`.
//!
//! No image / reference / MAE / SSIM input is used.
//!
//! | function | status | dump observation |
//! |---|---|---|
//! | `sub_43C660` | verified | 0x7C4BEC=0, 0x661950[0]=0x65B030, *(0x65B030+8)=0x661D98, byte 0x661D9E=1, fallback 0x661A88[0]=0x661D98 in all five dumps |
//! | `sub_473180` | verified | dword_68A094[0..23] = 23 pointers; dword@+806=0 / @+810=0x80000..0x90000; both `a2=0` and `a2=1` return 0, so reading @+810 instead of unaligned @+808 would wrongly give 8 |
//! | `sub_489410` | verified | dialog snapshot table 0x6D752C: count@+0x84=3, cols@+0x88=2, head@+0xD4=0x67E5010, index array 0x67E4CA0=[0,1,2], 3 rows x 2 children; table 0x6D70CC: 2 rows x 4 children |
//! | `sub_4FBBA0` | partial | 0x82656C..= eight zero words in all seven snapshots (0x826566=0x00010000, 0x82656A=0); only zero-table lookup/no-match is observable; non-zero scan order is decompile-only |
//! | `sub_510AB0` | verified | pure register/stack pair selector (no memory read); test vectors are dump dwords: 7C4B80=1, 661950[0]=0x65B030, 661A88[0]=0x661D98, rec0+810=0x00080000; 8702AC/B0=0, 8287C8=1 |
//! | `sub_517920` | verified | mode state 0x8ADBF4=1, 0x8ADBF8=0 in all five dumps; `sub_4EC880(1)` -> (1,1), `sub_4EC880(2)` -> (2,1); 15 `sub_517890` calls and return 14 pinned by disassembly at 0x517920..0x517973 |
//! | `sub_54AFB0` | verified | 0x9EF370=1, refcount byte 0x9EF374=0, CS ptr 0x9EF380=0xB40E40; 32-entry 100-byte record table 0x9EF3B8 has 10 active handles in pairfinal, handle&31 selects the slot |
//! | `sub_56DFD0` | verified | dword_9E9510=0x52EE0B0; list +0x1C count=40 flags=3 head=0x52EE754 tail=0x52EE13C CS=0xB40EE0; 40-node head chain stride 0x28 ends in tail; empty lists +0x38/+0x54/+0x70 observed too |
//!
//! Python re-reader: `build/recon/agent_round596/batch_q/verify_dump_align596_q.py`.
//! Unit tests inline the same dump-observed words (full sparse images are not
//! available to CI). Nothing here changes engine default behaviour.

#![allow(dead_code)]

use std::collections::BTreeMap;

/// The five sparse gameplay dumps in `build/rdc/`, in the order used below.
pub const R596Q_DUMP_NAMES: [&str; 5] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
];

/// Write a u32 into a byte buffer the way the game memory holds it (little
/// endian). Kept private; only tests use it.
fn r596q_write_u32(buf: &mut [u8], off: usize, value: u32) {
    buf[off..off + 4].copy_from_slice(&value.to_le_bytes());
}

// ===========================================================================
// 1. sub_43C660 @ 0x0043C660 -- select the local player/control lane object
// ===========================================================================
//
// 0x43C660..0x43C6AC (77 bytes), 10 callers.  EAX=a1 (byte).
//   if (dword_7C4BEC == 1) lane = a1 & 1; else lane = 0;
//   obj = dword_661950[lane]; inner = *(obj + 8);
//   if (*(byte *)(inner + 6) != 0) return inner; else return dword_661A88[0];
//
// There is no null check in the retail code: with 7C4BEC==1 and lane 1 the
// observed dword_661950[1]==0 would fault.  The helper therefore returns
// Option so the model can state that pre-condition instead of inventing a
// branch that does not exist in the binary.

pub const R596Q_43C660_7C4BEC: u32 = 0; // all five dumps + dialog + pause snapshots
pub const R596Q_43C660_661950: [u32; 2] = [0x0065_B030, 0];
/// `*(dword_661950[0] + 8)`: observed dword at 0x65B030+8.
pub const R596Q_43C660_INNER: [u32; 2] = [0x0066_1D98, 0];
/// byte at inner+6: 0x661D98 dword+4 = 0x00010001, so +6 = 0x01.
pub const R596Q_43C660_FLAG6: [u8; 2] = [1, 0];
/// dword_661A88[0] (and dword_661A88[1]=0x0066286C).
pub const R596Q_43C660_FALLBACK: u32 = 0x0066_1D98;
pub const R596Q_43C660_FALLBACK_1: u32 = 0x0066_286C;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R596qLaneTable {
    pub dword_7c4bec: u32,
    /// dword_661950[0..2] (pointers to lane descriptors).
    pub slot_ptrs: [u32; 2],
    /// `*(slot_ptrs[lane] + 8)`.
    pub inner_ptrs: [u32; 2],
    /// `*(byte *)(inner_ptrs[lane] + 6)`.
    pub inner_flag6: [u8; 2],
    /// dword_661A88[0].
    pub fallback: u32,
}

impl R596qLaneTable {
    pub fn pairfinal() -> Self {
        Self {
            dword_7c4bec: R596Q_43C660_7C4BEC,
            slot_ptrs: R596Q_43C660_661950,
            inner_ptrs: R596Q_43C660_INNER,
            inner_flag6: R596Q_43C660_FLAG6,
            fallback: R596Q_43C660_FALLBACK,
        }
    }
}

/// Model of `sub_43C660` (decompiled `re/decompiled/all/0043C660_sub_43C660.c`).
///
/// `None` means the retail code would dereference a null lane descriptor; the
/// binary has no guard for that case.
pub fn r596q_43c660(a1: u32, table: &R596qLaneTable) -> Option<u32> {
    let lane = if table.dword_7c4bec == 1 {
        (a1 & 1) as usize
    } else {
        0
    };
    if table.slot_ptrs[lane] == 0 || table.inner_ptrs[lane] == 0 {
        return None;
    }
    if table.inner_flag6[lane] != 0 {
        Some(table.inner_ptrs[lane])
    } else {
        Some(table.fallback)
    }
}

// ===========================================================================
// 2. sub_473180 @ 0x00473180 -- high 16 bits of unaligned dword at record+806+2*a2
// ===========================================================================
//
// 0x473180..0x4731C0 (65 bytes), 10 callers, one callee sub_4734F0.
//   v4 = sub_4734F0(a1)              ; valid a1 in 0..49 -> dword_68A094[a1]
//   if (a2 > 1u) return -1;
//   return *(int *)(v4 + 2*a2 + 806) >> 16;   ; arithmetic SAR
//
// `sub_4731F0` is the writer: it stores a WORD at v6 + 2*a2 + 808.  Hence the
// reader is equivalent to the word at record+808+2*a2 (the *high* half of the
// unaligned dword at 806+2*a2).  Observed records: dword@806=0 and
// dword@810=0x80000..0x90000, which makes the offset distinction testable:
// a2=1 reads the dword at +808 (high half = word@810 = 0), NOT the dword at
// +810 (whose high half would be 8).

/// dword_68A094[0..23] in pairfinal.  Entries 23..49 are zero in the dump and
/// sub_4734F0 would lazily enumerate them; the 23 cached pointers are
/// non-null in all five dumps (heap addresses are ASLR-shifted in the others).
pub const R596Q_68A094_PAIRFINAL: [u32; 23] = [
    0x052E_F880,
    0x052F_02B8,
    0x052E_F000,
    0x052E_E790,
    0x052F_0D28,
    0x052F_1778,
    0x052F_3458,
    0x052F_2A60,
    0x052F_3E90,
    0x052F_21D8,
    0x052F_5120,
    0x052F_5B20,
    0x052F_64F8,
    0x052F_6F30,
    0x052F_ADF8,
    0x052F_7980,
    0x052F_83C0,
    0x052F_8C28,
    0x052F_9490,
    0x052F_9D08,
    0x052F_A580,
    0x052F_B840,
    0x052F_48B0,
];
pub const R596Q_68A094_CACHE_SLOTS: usize = 50;

/// `(dword @ record+806, dword @ record+810)` for all 23 cached records in
/// pairfinal.  Identical numbers in all five dumps.
pub const R596Q_473180_RECORD_DWORDS: [(u32, u32); 23] = [
    (0x0000_0000, 0x0008_0000),
    (0x0000_0000, 0x0007_0000),
    (0x0000_0000, 0x0001_0000),
    (0x0000_0000, 0x0001_0000),
    (0x0000_0000, 0x0009_0000),
    (0x0000_0000, 0x0008_0000),
    (0x0000_0000, 0x0006_0000),
    (0x0000_0000, 0x0005_0000),
    (0x0000_0000, 0x0008_0000),
    (0x0000_0000, 0x0005_0000),
    (0x0000_0000, 0x0004_0000),
    (0x0000_0000, 0x0007_0000),
    (0x0000_0000, 0x0007_0000),
    (0x0000_0000, 0x0007_0000),
    (0x0000_0000, 0x0008_0000),
    (0x0000_0000, 0x0008_0000),
    (0x0000_0000, 0x0001_0000),
    (0x0000_0000, 0x0001_0000),
    (0x0000_0000, 0x0000_0000),
    (0x0000_0000, 0x0000_0000),
    (0x0000_0000, 0x0000_0000),
    (0x0000_0000, 0x0001_0000),
    (0x0000_0000, 0x0002_0000),
];

/// Resolve an index through the cached `dword_68A094` array only (the cache
/// hit path of `sub_4734F0`; cache miss enumeration is outside this helper).
pub fn r596q_4734f0_cached(index: i32, cache: &[u32]) -> Option<u32> {
    if !(0..49).contains(&index) {
        return None;
    }
    cache.get(index as usize).copied().filter(|p| *p != 0)
}

/// Model of `sub_473180`: returns `None` when the resolved record lacks the
/// bytes the retail function would read (in the binary that is an unmapped
/// dereference; the function has no null/size check).
pub fn r596q_473180(record: Option<&[u8]>, a2: u32) -> Option<i32> {
    if a2 > 1 {
        return Some(-1);
    }
    let rec = record?;
    let off = 806usize + 2 * a2 as usize;
    let b = rec.get(off..off + 4)?;
    Some(i32::from_le_bytes([b[0], b[1], b[2], b[3]]) >> 16)
}

// ===========================================================================
// 3. sub_489410 @ 0x00489410 -- append a table row and report its index
// ===========================================================================
//
// 0x489410..0x48945E (79 bytes), 10 callers.
//   v8 = 0; result = sub_488960(a1, &v8, a3);  // allocates row (12B) + for
//                                              // i<*(u32*)(a1+136): one 12B
//                                              // child via sub_4888E0, zeroed
//   if (result == 0) return 0;                 // allocation failure
//   *(u32*)(v8+8) = a4;
//   sub_488700(a1, v8, v5);                    // ++*(a1+132), append via
//                                              // *(a1+212) tail, sub_488620
//                                              // rebuilds index array (a1+224)
//   if (a2 != 0) *a2 = sub_487C50(a1) - 1;     // count - 1 after append
//   return 1;
//
// Table layout (from disassembly): count +0x84 (132), column_count +0x88
// (136), row head +0xD4 (212), index-array ptr +0xE0 (224).  Row node:
// +0 next row, +4 child-list head, +8 value.  Child node: +0 next child.
// `sub_487C50` returns count.  `sub_488620` copies the old count-1 index
// entries and writes count-1 for the new row.

pub const R596Q_489410_OFF_COUNT: u32 = 0x84;
pub const R596Q_489410_OFF_COLUMNS: u32 = 0x88;
pub const R596Q_489410_OFF_HEAD: u32 = 0xD4;
pub const R596Q_489410_OFF_INDEX_ARRAY: u32 = 0xE0;

/// Dialog snapshot list object `0x6D752C` (validated in
/// `dialog_snapshot.full.bin`): count=3, columns=2, index array [0,1,2].
pub const R596Q_489410_DIALOG_TABLE: u32 = 0x006D_752C;
pub const R596Q_489410_DIALOG_COUNT: u32 = 3;
pub const R596Q_489410_DIALOG_COLUMNS: u32 = 2;
pub const R596Q_489410_DIALOG_HEAD: u32 = 0x067E_5010;
/// Row nodes in linked order: (node, next, child_head, value@+8), all 2 children.
pub const R596Q_489410_DIALOG_ROWS: [(u32, u32, u32, u32); 3] = [
    (0x067E_5010, 0x067E_4F00, 0x067E_4F98, 0),
    (0x067E_4F00, 0x067E_4D00, 0x067E_4D58, 0),
    (0x067E_4D00, 0x0000_0000, 0x067E_4CE0, 0),
];
pub const R596Q_489410_DIALOG_INDEX_ARRAY: u32 = 0x067E_4CA0;
pub const R596Q_489410_DIALOG_INDEX_VALUES: [u32; 3] = [0, 1, 2];
/// Second non-empty dialog table: 2 rows, 4 children, index array [0,1].
pub const R596Q_489410_DIALOG_TABLE_2: u32 = 0x006D_70CC;
pub const R596Q_489410_DIALOG_COUNT_2: u32 = 2;
pub const R596Q_489410_DIALOG_COLUMNS_2: u32 = 4;
pub const R596Q_489410_DIALOG_HEAD_2: u32 = 0x067E_4EE0;
pub const R596Q_489410_DIALOG_INDEX_VALUES_2: [u32; 2] = [0, 1];

/// `sub_489410`'s table model, restricted to the row/child/index fields that
/// the instruction sequence touches.  Row pointers are represented by their
/// order (allocation results), which is enough for the numeric assertions.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct R596qTable {
    pub column_count: u32,
    pub row_values: Vec<u32>,
    pub child_counts: Vec<u32>,
    /// Index array rebuilt by `sub_488620` (identity on dump observations).
    pub index_array: Vec<u32>,
}

impl R596qTable {
    pub fn from_dialog_snapshot() -> Self {
        Self {
            column_count: R596Q_489410_DIALOG_COLUMNS,
            row_values: R596Q_489410_DIALOG_ROWS.iter().map(|r| r.3).collect(),
            child_counts: vec![2; R596Q_489410_DIALOG_ROWS.len()],
            index_array: R596Q_489410_DIALOG_INDEX_VALUES.to_vec(),
        }
    }

    /// Row count is `sub_487C50`'s `*(u32*)(a1+0x84)`.
    pub fn row_count(&self) -> u32 {
        self.row_values.len() as u32
    }

    /// Model of `sub_489410(a1, a2, a3, a4)`.
    ///
    /// `alloc_budget` is the number of 12-byte allocations that may succeed
    /// (one row node + one per column child).  `sub_488960` returns 0 when the
    /// row or any child allocation fails, so the whole call returns 0 and the
    /// table is unchanged.  On success the return value is `Some(index)`,
    /// where `index == count - 1` is also what would be stored through `a2`.
    pub fn append_row(&mut self, a4: u32, alloc_budget: &mut u32) -> Option<u32> {
        let needed = 1u32 + self.column_count;
        if *alloc_budget < needed {
            return None;
        }
        *alloc_budget -= needed;
        let index = self.row_count();
        self.row_values.push(a4);
        self.child_counts.push(self.column_count);
        // sub_488620: copy old entries, write count-1 into the last slot.
        self.index_array.push(index);
        Some(index)
    }
}

// ===========================================================================
// 4. sub_4FBBA0 @ 0x004FBBA0 -- search 8 words at 0x82656C for a1
// ===========================================================================
//
// 0x4FBBA0..0x4FBBE3 (68 bytes), 10 callers.
//   for (i = 0; (i16)i < 8; ++i)
//     if (*(u16 *)(0x82656C + 2*i) == a1) return i;
//   return -1;
//
// `*((_WORD *)&dword_82656A + i + 1)` is exactly the word at 0x82656C + 2*i
// (the 32-bit dword at 0x82656A spans 0x82656A..0x82656D; its HIWORD is the
// first table word).  All seven captured images have eight zero words, so
// only lookup(0)->0 and lookup(nonzero)->-1 are observable; the scan order
// for distinct non-zero entries is decompile-only.

pub const R596Q_4FBBA0_TABLE_VA: u32 = 0x0082_656C;
pub const R596Q_4FBBA0_PAIRFINAL_WORDS: [u16; 8] = [0, 0, 0, 0, 0, 0, 0, 0];
pub const R596Q_4FBBA0_DWORD_82656A: u32 = 0;
pub const R596Q_4FBBA0_DWORD_826566: u32 = 0x0001_0000;
pub const R596Q_4FBBA0_WORD_82650C: u16 = 1;

/// Model of `sub_4FBBA0`; `table[i]` is the word at 0x82656C + 2*i.
pub fn r596q_4fbba0(a1: u16, table: &[u16; 8]) -> i32 {
    let mut i: i32 = 0;
    while i < 8 {
        if table[i as usize] == a1 {
            return i;
        }
        i += 1;
    }
    -1
}

// ===========================================================================
// 5. sub_510AB0 @ 0x00510AB0 -- pick one of two 64-bit pairs (in/out)
// ===========================================================================
//
// 0x510AB0..0x510AF2 (69 bytes), 10 callers.  Signature from disassembly:
//   __usercall(int *a1@<esi>, u32 a2, u32 *a3, u32 a4, u32 a5)
//   if (a2 != 0) {
//     if (a4 != 0) { *a3 = a4; a3 = a5; }   // esi = &a2 slot, store a4 into *a3
//     v6 = &a2;                             // copy (a2, a3) pair
//   } else {
//     v6 = &a4;                             // copy (a4, a5) pair
//   }
//   out[0] = v6[0]; out[1] = v6[1]; return out;
//
// The disassembly shows `movsd; movsd`: when a2!=0 && a4!=0 the pair is
// (a2, a5) (a3 is replaced by a5 after *a3=a4); when a2!=0 && a4==0 it is
// (a2, *a3); when a2==0 it is (a4, a5).  The function reads no globals.

/// Observed 32-bit arguments used as test vectors, all read from pairfinal.
pub const R596Q_510AB0_A2: u32 = 1; // dword_7C4B80 = 1
pub const R596Q_510AB0_A3_INIT: u32 = 0x0066_1D98; // dword_661A88[0]
pub const R596Q_510AB0_A4: u32 = 0x0065_B030; // dword_661950[0]
pub const R596Q_510AB0_A5: u32 = 0x0066_1D98; // dword_661A88[0]
/// A second observed nonzero 32-bit word (record0 + 0x32A? no: dword@+810).
pub const R596Q_510AB0_A3_ALT: u32 = 0x0008_0000;
/// Caller state observed in all five dumps (sub_5237A0 / sub_522FF0 gates).
pub const R596Q_510AB0_DWORD_8702AC: u32 = 0;
pub const R596Q_510AB0_DWORD_8702B0: u32 = 0;
pub const R596Q_510AB0_DWORD_8287C8: u32 = 1;

/// Model of `sub_510AB0`.
pub fn r596q_510ab0(out: &mut [u32; 2], a2: u32, a3: &mut u32, a4: u32, a5: u32) {
    if a2 != 0 {
        if a4 != 0 {
            *a3 = a4;
            out[0] = a2;
            out[1] = a5;
        } else {
            out[0] = a2;
            out[1] = *a3;
        }
    } else {
        out[0] = a4;
        out[1] = a5;
    }
}

// ===========================================================================
// 6. sub_517920 @ 0x00517920 -- mode setup then 15 UI/network pumps
// ===========================================================================
//
// 0x517920..0x517973 (84 bytes), 10 callers.  Disassembly (Hex-Rays refines
// the loop count to 15 and the return value to 14):
//   if (a1 != 0) { sub_518BD0(a1); mode = 2; } else mode = 1;
//   sub_4EC880(mode);
//   v3 = 0;
//   if (v3 < 15) {
//     do {
//       sub_517890();
//       result = v3++;
//     } while (v3 < 15);
//   } else result = ?;   // unreachable, v3 starts at 0
//   return result;       // 14, with 15 poll calls
//
// sub_4EC880 @ 0x4EC880 is the 2-dword mode state machine (globals 0x8ADBF4
// and 0x8ADBF8): for any input except -1 and -3 it does
// `new_low = x % 9; new_high = old_low; return x / 9;`; -1 copies old_high
// into both; -3 leaves the state unchanged.  Both dumps observe low=1,
// high=0, so mode=1 gives (1,1) and mode=2 gives (2,1).

pub const R596Q_517920_8ADBF4: u32 = 1;
pub const R596Q_517920_8ADBF8: u32 = 0;
pub const R596Q_517920_POLL_CALLS: u32 = 15;
pub const R596Q_517920_RETURN: i32 = 14;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R596qModeState {
    /// dword_8ADBF4.
    pub low: u32,
    /// dword_8ADBF8.
    pub high: u32,
}

impl R596qModeState {
    /// Observed at 0x008ADBF4 / 0x008ADBF8 in all five dumps.
    pub const fn pairfinal() -> Self {
        Self {
            low: R596Q_517920_8ADBF4,
            high: R596Q_517920_8ADBF8,
        }
    }
}

/// Model of `sub_4EC880` from its disassembly (0x4EC880..0x4EC8D8).
pub fn r596q_4ec880(x: i32, state: &mut R596qModeState) -> i32 {
    let old_low = state.low;
    let old_high = state.high;
    if x == -3 {
        return x;
    }
    if x == -1 {
        state.low = old_high;
        state.high = old_high;
        return x;
    }
    let quotient = x / 9;
    let remainder = x % 9;
    state.low = remainder as u32;
    state.high = old_low;
    quotient
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R596qR88Outcome {
    pub mode: u32,
    /// Some(a1) iff the a1 != 0 branch called sub_518BD0.
    pub setup_arg: Option<u32>,
    pub poll_calls: u32,
    pub result: i32,
    pub state_low: u32,
    pub state_high: u32,
}

/// Model of `sub_517920`.  `poll` models `sub_517890`; `setup` models
/// `sub_518BD0(a1)`.  Both are closures because they are observed separate
/// retail functions (not part of this helper's arithmetic).
pub fn r596q_517920(
    a1: u32,
    state: &mut R596qModeState,
    mut setup: impl FnMut(u32),
    mut poll: impl FnMut(),
) -> R596qR88Outcome {
    let mut setup_arg = None;
    let mode: u32 = if a1 != 0 {
        setup(a1);
        setup_arg = Some(a1);
        2
    } else {
        1
    };
    let _ = r596q_4ec880(mode as i32, state);
    poll(); // 0x517957
    let mut poll_calls = 1u32;
    let mut v3 = 0i32;
    loop {
        let result = v3;
        v3 += 1;
        if v3 >= 15 {
            return R596qR88Outcome {
                mode,
                setup_arg,
                poll_calls,
                result,
                state_low: state.low,
                state_high: state.high,
            };
        }
        poll(); // 0x517968
        poll_calls += 1;
    }
}

// ===========================================================================
// 7. sub_54AFB0 @ 0x0054AFB0 -- validate a handle under a refcount guard
// ===========================================================================
//
// 0x54AFB0..0x54AFEB (60 bytes), 10 callers.  Hex-Rays is misleading here
// (`return v1` uninitialised): the disassembly sets EDX explicitly.
//   if (byte_9EF370 == 0) return -10;
//   sub_54B904();          // EnterCriticalSection(*(0x9EF380)); ++byte 0x9EF374
//   sub_564F18(input);     // input restored into EAX from EDX at 0x54AFC8
//   if (result < 0) edx = 1; else edx = 0;
//   sub_54B91C();          // --byte 0x9EF374; LeaveCriticalSection
//   return edx;            // 0 valid, 1 not found
//
// sub_564F18 @ 0x564F18: if (a1 < 0) return -8; slot = a1 & 0x1F;
//   rec = dword_9EF3B8 + 25*slot (100 bytes);
//   if (*(byte*)(rec+12) != 0 && *(u32*)rec == a1) return slot; else return -8;
//
// Table observed in pairfinal: 32 records of 100 bytes; 10 active.  Other
// dumps have slightly different active sets (e.g. gstatecheck slot2=0x422);
// all active handles satisfy handle & 31 == slot.

pub const R596Q_54AFB0_BYTE_9EF370: u8 = 1;
pub const R596Q_54AFB0_BYTE_9EF374: u8 = 0;
pub const R596Q_54AFB0_CS_9EF380: u32 = 0x00B4_0E40;
pub const R596Q_54AFB0_TABLE_9EF3B8: u32 = 0x009E_F3B8;
pub const R596Q_54AFB0_RECORD_STRIDE: u32 = 100;
pub const R596Q_54AFB0_SLOT_COUNT: usize = 32;

/// First dword (handle) of each 100-byte record in pairfinal.
pub const R596Q_54AFB0_PAIRFINAL_HANDLES: [u32; 32] = [
    0x4A0, 0x421, 0x062, 0x443, 0x464, 0x485, 0x4C6, 0x4E7, 0x508, 0x529, 0x54A, 0x56B, 0x58C,
    0x5AD, 0x5CE, 0x5EF, 0x610, 0x631, 0x272, 0x293, 0x2B4, 0x2D5, 0x2F6, 0x317, 0x338, 0x359,
    0x37A, 0x39B, 0x3BC, 0x3DD, 0x3FE, 0x41F,
];
/// Byte at record+12 (active flag) for each slot in pairfinal.
pub const R596Q_54AFB0_PAIRFINAL_VALID: [u8; 32] = [
    1, 1, 0, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1,
];

/// Model of `sub_564F18` (handle -> slot or -8).
pub fn r596q_564f18(handle: i32, handles: &[u32; 32], valid: &[u8; 32]) -> i32 {
    if handle < 0 {
        return -8;
    }
    let slot = (handle as u32 & 0x1F) as usize;
    if valid[slot] != 0 && handles[slot] == handle as u32 {
        slot as i32
    } else {
        -8
    }
}

/// Model of `sub_54AFB0`; `refcount` is the byte at 0x9EF374 (incremented and
/// decremented across the lookup).
pub fn r596q_54afb0(
    enabled: u8,
    refcount: &mut u8,
    handles: &[u32; 32],
    valid: &[u8; 32],
    handle: i32,
) -> i32 {
    if enabled == 0 {
        return -10;
    }
    *refcount = refcount.wrapping_add(1); // sub_54B904
    let found = r596q_564f18(handle, handles, valid);
    let result = if found >= 0 { 0 } else { 1 };
    *refcount = refcount.wrapping_sub(1); // sub_54B91C
    result
}

// ===========================================================================
// 8. sub_56DFD0 @ 0x0056DFD0 -- pop the front of a guarded pool list
// ===========================================================================
//
// 0x56DFD0..0x56E01C (81 bytes), 10 callers.  Layout:
//   +0 count, +4 flags byte (bit 0 set on every pop), +8 head, +12 tail,
//   +24 pointer to CRITICAL_SECTION.  Nodes link through their first dword.
//   EnterCriticalSection(*(a1+24));
//   v2 = *(a1+8);
//   if (v2) {
//     if (v2 == *(a1+12)) { *(a1+12)=0; v3=*(a1+12); }  // last node
//     else v3 = *v2;
//     *(a1+8)=v3; --*(a1+0); *v2=0;
//   }
//   *(u8*)(a1+4) |= 1; LeaveCriticalSection(*(a1+24)); return v2;
//
// Live instance in pairfinal: dword_9E9510 = 0x52EE0B0; list at +0x1C has
// count=40, flags=3, head=0x52EE754, tail=0x52EE13C, CS=0xB40EE0.  The 40
// nodes form a chain 0x52EE754, 0x52EE72C, ... stride 0x28, ending in the
// tail with next=0.  Empty lists at +0x38/+0x54/+0x70 have count=0/head=0,
// flags=2/2/3, CS=0xB40EC0/0xB40EA0/0xB40E80.  All five dumps show the same
// relative offsets (heap base ASLR-shifted).

pub const R596Q_56DFD0_GLOBAL_9E9510: u32 = 0x0052_EE0B0;
pub const R596Q_56DFD0_LIST_TAIL_OFFSET: u32 = 0x1C;
pub const R596Q_56DFD0_COUNT: u32 = 40;
pub const R596Q_56DFD0_FLAGS: u8 = 3;
pub const R596Q_56DFD0_HEAD: u32 = 0x052E_E754;
pub const R596Q_56DFD0_TAIL: u32 = 0x052E_E13C;
pub const R596Q_56DFD0_CS: u32 = 0x00B4_0EE0;
pub const R596Q_56DFD0_HEAD_NEXT: u32 = 0x052E_E72C;
pub const R596Q_56DFD0_NODE_STRIDE: u32 = 0x28;
/// The 40 nodes of the pairfinal +0x1C pool list in head -> tail order.
pub const R596Q_56DFD0_CHAIN: [u32; 40] = [
    0x052E_E754,
    0x052E_E72C,
    0x052E_E704,
    0x052E_E6DC,
    0x052E_E6B4,
    0x052E_E68C,
    0x052E_E664,
    0x052E_E63C,
    0x052E_E614,
    0x052E_E5EC,
    0x052E_E5C4,
    0x052E_E59C,
    0x052E_E574,
    0x052E_E54C,
    0x052E_E524,
    0x052E_E4FC,
    0x052E_E4D4,
    0x052E_E4AC,
    0x052E_E484,
    0x052E_E45C,
    0x052E_E434,
    0x052E_E40C,
    0x052E_E3E4,
    0x052E_E3BC,
    0x052E_E394,
    0x052E_E36C,
    0x052E_E344,
    0x052E_E31C,
    0x052E_E2F4,
    0x052E_E2CC,
    0x052E_E2A4,
    0x052E_E27C,
    0x052E_E254,
    0x052E_E22C,
    0x052E_E204,
    0x052E_E1DC,
    0x052E_E1B4,
    0x052E_E18C,
    0x052E_E164,
    0x052E_E13C,
];
/// Three empty sibling lists inside the same object in pairfinal:
/// (+0x38, flags=2, CS=0xB40EC0), (+0x54, flags=2, CS=0xB40EA0),
/// (+0x70, flags=3, CS=0xB40E80).
pub const R596Q_56DFD0_EMPTY_LIST_FLAGS: [u8; 3] = [2, 2, 3];
pub const R596Q_56DFD0_EMPTY_LIST_CS: [u32; 3] = [0x00B4_0EC0, 0x00B4_0EA0, 0x00B4_0E80];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R596qPoolList {
    pub count: u32,
    pub flags: u8,
    pub head: Option<u32>,
    pub tail: Option<u32>,
    /// node pointer -> next node pointer (0 = null; absent = unknown/unset).
    pub next: BTreeMap<u32, u32>,
}

impl R596qPoolList {
    /// Observed pairfinal +0x1C pool list header, with the full 40-node chain
    /// from the dump.
    pub fn pairfinal_40() -> Self {
        let mut next = BTreeMap::new();
        for w in R596Q_56DFD0_CHAIN.windows(2) {
            next.insert(w[0], w[1]);
        }
        next.insert(R596Q_56DFD0_TAIL, 0);
        Self {
            count: R596Q_56DFD0_COUNT,
            flags: R596Q_56DFD0_FLAGS,
            head: Some(R596Q_56DFD0_HEAD),
            tail: Some(R596Q_56DFD0_TAIL),
            next,
        }
    }

    /// Observed empty sibling (e.g. pairfinal +0x38: flags=2, CS=0xB40EC0).
    pub fn empty(flags: u8) -> Self {
        Self {
            count: 0,
            flags,
            head: None,
            tail: None,
            next: BTreeMap::new(),
        }
    }

    /// Model of `sub_56DFD0`; returns the popped node pointer or `None`.
    pub fn pop_front(&mut self) -> Option<u32> {
        let v2 = self.head;
        if let Some(node) = v2 {
            if Some(node) == self.tail {
                // 0x56DFED: *(a1+12)=0; v3=*(a1+12)=0
                self.tail = None;
                self.head = None;
            } else {
                // 0x56E01D: v3=*v2
                let v3 = self.next.get(&node).copied().unwrap_or(0);
                self.head = if v3 == 0 { None } else { Some(v3) };
            }
            self.count = self.count.wrapping_sub(1);
            self.next.insert(node, 0); // *v2 = 0
        }
        self.flags |= 1; // set either way
        v2
    }
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    // -----------------------------------------------------------------------
    // sub_43C660
    // -----------------------------------------------------------------------

    #[test]
    fn r596q_43c660_observed_gameplay_lane0_returns_661d98() {
        let table = R596qLaneTable::pairfinal();
        // Observed route: 0x7C4BEC==0 -> lane 0 -> slot 0x65B030 -> +8 0x661D98
        // -> byte[+6] == 1 -> return 0x661D98 (= also dword_661A88[0]).
        assert_eq!(table.dword_7c4bec, 0);
        assert_eq!(table.slot_ptrs[0], 0x0065_B030);
        assert_eq!(table.slot_ptrs[1], 0);
        assert_eq!(table.inner_ptrs[0], 0x0066_1D98);
        assert_eq!(table.inner_flag6[0], 1);
        assert_eq!(table.fallback, 0x0066_1D98);
        assert_eq!(r596q_43c660(0, &table), Some(0x0066_1D98));
        assert_eq!(r596q_43c660(1, &table), Some(0x0066_1D98));
        assert_eq!(r596q_43c660(0xFFFF_FFFF, &table), Some(0x0066_1D98));
    }

    #[test]
    fn r596q_43c660_lane_selection_and_flag6_fallback() {
        // Decompiled branch guards: only 7C4BEC==1 indexes by a1&1; inner
        // flag6==0 returns dword_661A88[0]; a missing lane would fault.
        let base = R596qLaneTable {
            dword_7c4bec: 1,
            slot_ptrs: [0x65B030, 0x662000],
            inner_ptrs: [0x661D98, 0x662100],
            inner_flag6: [1, 0],
            fallback: 0x661D98,
        };
        assert_eq!(r596q_43c660(0, &base), Some(0x661D98));
        assert_eq!(r596q_43c660(1, &base), Some(0x661D98)); // lane1 flag6=0 -> fallback
        assert_eq!(r596q_43c660(3, &base), Some(0x661D98));
        let mut flagged = base;
        flagged.inner_flag6[1] = 1;
        assert_eq!(r596q_43c660(1, &flagged), Some(0x662100));
        assert_eq!(r596q_43c660(2, &flagged), Some(0x661D98)); // even a1 -> lane 0
        let mut missing = base;
        missing.slot_ptrs[1] = 0;
        assert_eq!(r596q_43c660(1, &missing), None);
    }

    // -----------------------------------------------------------------------
    // sub_473180
    // -----------------------------------------------------------------------

    fn r596q_record_from_dwords(d806: u32, d810: u32) -> Vec<u8> {
        let mut rec = vec![0u8; 814];
        r596q_write_u32(&mut rec, 806, d806);
        r596q_write_u32(&mut rec, 810, d810);
        rec
    }

    #[test]
    fn r596q_473180_matches_all_23_cached_records() {
        let cache = R596Q_68A094_PAIRFINAL;
        for (i, &ptr) in cache.iter().enumerate() {
            assert_eq!(r596q_4734f0_cached(i as i32, &cache), Some(ptr));
        }
        assert_eq!(r596q_4734f0_cached(23, &cache), None);
        assert_eq!(r596q_4734f0_cached(49, &cache), None); // zero slot, needs enumeration
        assert_eq!(r596q_4734f0_cached(-1, &cache), None);
        assert_eq!(r596q_4734f0_cached(50, &cache), None);

        for (i, &(d806, d810)) in R596Q_473180_RECORD_DWORDS.iter().enumerate() {
            let rec = r596q_record_from_dwords(d806, d810);
            // The values that are actually at record+806 and record+810.
            assert_eq!(
                i32::from_le_bytes(rec[806..810].try_into().unwrap()),
                d806 as i32
            );
            assert_eq!(
                i32::from_le_bytes(rec[810..814].try_into().unwrap()),
                d810 as i32
            );
            // sub_473180 reads the unaligned dword at 806+2*a2 and >>16.
            assert_eq!(r596q_473180(Some(&rec), 0), Some(0), "record {i} a2=0");
            assert_eq!(r596q_473180(Some(&rec), 1), Some(0), "record {i} a2=1");
            // The naive "read dword@810 >>16" would return 8 for record 0;
            // documented here so the offset assertion is falsifiable.
            if i == 0 {
                assert_eq!(d810, 0x0008_0000);
                assert_eq!(
                    i32::from_le_bytes(rec[810..814].try_into().unwrap()) >> 16,
                    8
                );
                assert_eq!(r596q_473180(Some(&rec), 1), Some(0));
            }
            assert_eq!(r596q_473180(Some(&rec), 2), Some(-1));
            assert_eq!(r596q_473180(Some(&rec), 0x8000_0000), Some(-1));
        }
    }

    #[test]
    fn r596q_473180_bounds_null_record_and_arithmetic_shift() {
        // -1 is returned before touching the record when a2>1.
        assert_eq!(r596q_473180(None, 2), Some(-1));
        assert_eq!(r596q_473180(None, 0), None);
        assert_eq!(r596q_473180(None, 1), None);
        // Synthetic sign-extension check of the arithmetic SAR at 0x4731B1.
        let mut rec = vec![0u8; 814];
        r596q_write_u32(&mut rec, 806, 0x8000_0000); // high word 0x8000
        r596q_write_u32(&mut rec, 810, 0x0000_8000); // low half becomes word@810=0x8000 for a2=1
        assert_eq!(r596q_473180(Some(&rec), 0), Some(-32768));
        assert_eq!(r596q_473180(Some(&rec), 1), Some(-32768));
        assert_eq!(r596q_473180(Some(&rec[..808]), 1), None); // short read guard
    }

    // -----------------------------------------------------------------------
    // sub_489410
    // -----------------------------------------------------------------------

    #[test]
    fn r596q_489410_dialog_table_rows_match_decompile() {
        let table = R596qTable::from_dialog_snapshot();
        assert_eq!(R596Q_489410_DIALOG_TABLE, 0x006D_752C);
        assert_eq!(table.row_count(), R596Q_489410_DIALOG_COUNT);
        assert_eq!(table.column_count, R596Q_489410_DIALOG_COLUMNS);
        assert_eq!(table.index_array, vec![0, 1, 2]);
        // Walk the dump-observed row list: each row has value 0 and 2 children.
        for (i, row) in R596Q_489410_DIALOG_ROWS.iter().enumerate() {
            let next = if i + 1 < R596Q_489410_DIALOG_ROWS.len() {
                R596Q_489410_DIALOG_ROWS[i + 1].0
            } else {
                0
            };
            assert_eq!(row.1, next, "row {i} linked-list next");
            assert_eq!(row.3, 0, "row {i} +8 value");
            assert_eq!(table.child_counts[i], 2, "row {i} child count");
            assert_eq!(table.row_values[i], row.3);
        }
        assert_eq!(R596Q_489410_DIALOG_ROWS[2].1, 0);
        // Second observed dialog table: 2 rows x 4 children.
        assert_eq!(R596Q_489410_DIALOG_COUNT_2, 2);
        assert_eq!(R596Q_489410_DIALOG_COLUMNS_2, 4);
        let children_sum: usize = 2 * 4;
        assert_eq!(children_sum, 8);
    }

    #[test]
    fn r596q_489410_append_row_uses_dump_table_shape_and_reports_index() {
        let mut table = R596qTable::from_dialog_snapshot(); // count 3, cols 2
                                                            // One 12-byte row node + one per column child: 1 + 2 allocations.
        let mut budget = 3u32;
        assert_eq!(table.append_row(0, &mut budget), Some(3));
        assert_eq!(budget, 0);
        assert_eq!(table.row_count(), 4);
        assert_eq!(table.row_values, vec![0, 0, 0, 0]);
        assert_eq!(table.child_counts, vec![2, 2, 2, 2]);
        // sub_487C50 returns the new count 4; *a2 gets count-1 == 3 and
        // sub_488620 has rebuilt the index array.
        assert_eq!(table.index_array, vec![0, 1, 2, 3]);

        // Empty pairfinal table object 0x6D6E9C: count 0, columns 4, head 0.
        let mut empty = R596qTable {
            column_count: 4,
            ..Default::default()
        };
        let mut budget = 5u32; // 1 row + 4 children
        assert_eq!(empty.append_row(7, &mut budget), Some(0));
        assert_eq!(budget, 0);
        assert_eq!(empty.row_count(), 1);
        assert_eq!(empty.row_values, vec![7]);
        assert_eq!(empty.child_counts, vec![4]);
        assert_eq!(empty.index_array, vec![0]);
        assert_eq!(empty.row_values[0], 7);
    }

    #[test]
    fn r596q_489410_allocation_failure_returns_zero_without_append() {
        let before = R596qTable::from_dialog_snapshot();
        // Row allocation succeeds, first child fails -> sub_488960 returns 0.
        for budget in [0u32, 1, 2] {
            let mut table = before.clone();
            let mut b = budget;
            assert_eq!(table.append_row(0x55, &mut b), None, "budget {budget}");
            assert_eq!(table, before, "budget {budget} must not mutate the table");
        }
        // Exactly enough succeeds.
        let mut table = before.clone();
        let mut b = 3u32;
        assert_eq!(table.append_row(0x55, &mut b), Some(3));
        assert_eq!(table.row_count(), 4);
        assert_eq!(table.row_values[3], 0x55);
    }

    // -----------------------------------------------------------------------
    // sub_4FBBA0
    // -----------------------------------------------------------------------

    #[test]
    fn r596q_4fbba0_zero_table_lookup_and_no_match() {
        // pairfinal 0x82656C..0x82657C = eight zero words (all five dumps and
        // both R593-A/R595-C snapshots).  The word at 0x82656A is also zero.
        assert_eq!(R596Q_4FBBA0_PAIRFINAL_WORDS, [0u16; 8]);
        let words = R596Q_4FBBA0_PAIRFINAL_WORDS;
        assert_eq!(r596q_4fbba0(0, &words), 0);
        assert_eq!(r596q_4fbba0(1, &words), -1);
        assert_eq!(r596q_4fbba0(0xFFFF, &words), -1);
        assert_eq!(R596Q_4FBBA0_DWORD_82656A, 0);
        assert_eq!(R596Q_4FBBA0_DWORD_826566, 0x0001_0000);
        assert_eq!(R596Q_4FBBA0_WORD_82650C, 1);
    }

    #[test]
    fn r596q_4fbba0_scan_order_first_match_is_decompile_only() {
        // Same-word values as the init writer 0x4F15A0 writes when network UI
        // opens (word[0]=0, word[1..]=0xFFFF); NOT observed in the dumps.
        let mut words = [0xFFFFu16; 8];
        words[0] = 0;
        assert_eq!(r596q_4fbba0(0, &words), 0);
        assert_eq!(r596q_4fbba0(0xFFFF, &words), 1);
        let mut distinct = [0u16; 8];
        distinct[3] = 0x1234;
        distinct[6] = 0x1234;
        assert_eq!(r596q_4fbba0(0x1234, &distinct), 3); // first match
        assert_eq!(r596q_4fbba0(0x9999, &distinct), -1);
    }

    // -----------------------------------------------------------------------
    // sub_510AB0
    // -----------------------------------------------------------------------

    #[test]
    fn r596q_510ab0_observed_dword_selectors() {
        // Values are dump dwords, see the R596Q_510AB0_* constants.
        assert_eq!(R596Q_510AB0_A2, 1);
        assert_eq!(R596Q_510AB0_A4, 0x0065_B030);
        let a2 = R596Q_510AB0_A2;
        let a4 = R596Q_510AB0_A4;
        let a5 = R596Q_510AB0_A5;

        // a2!=0 && a4!=0: *a3=a4, out=(a2,a5).
        let mut out = [0u32; 2];
        let mut a3 = R596Q_510AB0_A3_INIT;
        r596q_510ab0(&mut out, a2, &mut a3, a4, a5);
        assert_eq!(a3, a4);
        assert_eq!(out, [a2, a5]);

        // a2!=0 && a4==0: out=(a2,*a3), *a3 untouched.
        let mut out = [0u32; 2];
        let mut a3 = R596Q_510AB0_A3_ALT; // 0x00080000 from record0 dword@810
        r596q_510ab0(&mut out, a2, &mut a3, 0, a5);
        assert_eq!(out, [a2, 0x0008_0000]);
        assert_eq!(a3, 0x0008_0000);

        // a2==0: out=(a4,a5), *a3 untouched.
        let mut out = [0u32; 2];
        let mut a3 = R596Q_510AB0_A3_INIT;
        r596q_510ab0(&mut out, 0, &mut a3, a4, a5);
        assert_eq!(out, [a4, a5]);
        assert_eq!(a3, R596Q_510AB0_A3_INIT);

        // Caller state: the cached pair globals are zero and the gate is set.
        assert_eq!(R596Q_510AB0_DWORD_8702AC, 0);
        assert_eq!(R596Q_510AB0_DWORD_8702B0, 0);
        assert_eq!(R596Q_510AB0_DWORD_8287C8, 1);
    }

    #[test]
    fn r596q_510ab0_all_selector_branches_boundaries() {
        let cases = [
            // (a2, a3_init, a4, a5) -> (out0, out1, a3_final)
            (0, 7, 0, 0, (0, 0, 7)),
            (0, 7, 0xAA, 0xBB, (0xAA, 0xBB, 7)),
            (1, 7, 0, 0, (1, 7, 7)),
            (1, 7, 0xAA, 0xBB, (1, 0xBB, 0xAA)),
            (
                0xFFFF_FFFF,
                0,
                0x8000_0000,
                0xDEAD_BEEF,
                (0xFFFF_FFFF, 0xDEAD_BEEF, 0x8000_0000),
            ),
        ];
        for (a2, a3_init, a4, a5, (e0, e1, e3)) in cases {
            let mut out = [0u32; 2];
            let mut a3 = a3_init;
            r596q_510ab0(&mut out, a2, &mut a3, a4, a5);
            assert_eq!(out, [e0, e1], "a2={a2} a4={a4}");
            assert_eq!(a3, e3, "a2={a2} a4={a4}");
        }
    }

    // -----------------------------------------------------------------------
    // sub_517920 / sub_4EC880
    // -----------------------------------------------------------------------

    #[test]
    fn r596q_4ec880_observed_state_transitions() {
        let mut s = R596qModeState::pairfinal();
        assert_eq!((s.low, s.high), (1, 0));
        assert_eq!(r596q_4ec880(1, &mut s), 0);
        assert_eq!((s.low, s.high), (1, 1));
        assert_eq!(r596q_4ec880(2, &mut s), 0);
        assert_eq!((s.low, s.high), (2, 1));
        // Special inputs from disassembly: -1 copies high into low; -3 is a
        // no-op that returns the input.
        let mut s = R596qModeState { low: 8, high: 5 };
        assert_eq!(r596q_4ec880(-1, &mut s), -1);
        assert_eq!((s.low, s.high), (5, 5));
        assert_eq!(r596q_4ec880(-3, &mut s), -3);
        assert_eq!((s.low, s.high), (5, 5));
        // All other values (including -2) take the idiv-by-9 path.
        let mut s = R596qModeState { low: 9, high: 7 };
        assert_eq!(r596q_4ec880(10, &mut s), 1);
        assert_eq!((s.low, s.high), (1, 9));
        let mut s = R596qModeState { low: 9, high: 7 };
        assert_eq!(r596q_4ec880(-2, &mut s), 0);
        assert_eq!((s.low, s.high), (0xFFFF_FFFE, 9));
    }

    #[test]
    fn r596q_517920_zero_arg_uses_mode_one_and_polls_15() {
        let mut state = R596qModeState::pairfinal(); // (1, 0)
        let mut setup_calls = Vec::new();
        let mut polls = 0u32;
        let out = r596q_517920(0, &mut state, |a| setup_calls.push(a), || polls += 1);
        assert!(setup_calls.is_empty());
        assert_eq!(polls, R596Q_517920_POLL_CALLS);
        assert_eq!(polls, 15);
        assert_eq!(out.poll_calls, 15);
        assert_eq!(out.result, R596Q_517920_RETURN);
        assert_eq!(out.result, 14);
        assert_eq!(out.mode, 1);
        assert_eq!(out.setup_arg, None);
        assert_eq!((out.state_low, out.state_high), (1, 1));
    }

    #[test]
    fn r596q_517920_nonzero_arg_calls_setup_uses_mode_two() {
        let mut state = R596qModeState::pairfinal();
        let mut setup_calls = Vec::new();
        let mut polls = 0u32;
        let arg = 0x0066_1D98u32; // observed object pointer
        let out = r596q_517920(arg, &mut state, |a| setup_calls.push(a), || polls += 1);
        assert_eq!(setup_calls, vec![arg]);
        assert_eq!(out.setup_arg, Some(arg));
        assert_eq!(out.mode, 2);
        assert_eq!(polls, 15);
        assert_eq!(out.result, 14);
        assert_eq!((out.state_low, out.state_high), (2, 1));
        assert_eq!((state.low, state.high), (2, 1));
    }

    // -----------------------------------------------------------------------
    // sub_54AFB0
    // -----------------------------------------------------------------------

    #[test]
    fn r596q_54afb0_active_handles_return_zero_and_refcount_is_balanced() {
        let handles = &R596Q_54AFB0_PAIRFINAL_HANDLES;
        let valid = &R596Q_54AFB0_PAIRFINAL_VALID;
        let active: Vec<usize> = valid
            .iter()
            .enumerate()
            .filter_map(|(i, &v)| (v != 0).then_some(i))
            .collect();
        assert_eq!(active, vec![0, 1, 3, 4, 5, 6, 7, 16, 30, 31]);
        assert_eq!(active.len(), 10);
        for &slot in &active {
            assert_eq!(handles[slot] & 0x1F, slot as u32); // slot = handle & 31
            let mut refcount = R596Q_54AFB0_BYTE_9EF374; // observed 0
            assert_eq!(
                r596q_54afb0(
                    R596Q_54AFB0_BYTE_9EF370,
                    &mut refcount,
                    handles,
                    valid,
                    handles[slot] as i32
                ),
                0,
                "handle {:#x}",
                handles[slot]
            );
            assert_eq!(refcount, 0, "refcount increments then decrements");
        }
        // The whole 32-slot table: valid flag selects 0 vs 1.
        for slot in 0..32usize {
            let mut refcount = 0u8;
            let expected = if valid[slot] != 0 { 0 } else { 1 };
            assert_eq!(
                r596q_54afb0(1, &mut refcount, handles, valid, handles[slot] as i32),
                expected,
                "slot {slot} handle {:#x} flag {}",
                handles[slot],
                valid[slot]
            );
            assert_eq!(refcount, 0);
        }
    }

    #[test]
    fn r596q_54afb0_inactive_unknown_and_negative_handles_fail() {
        let handles = &R596Q_54AFB0_PAIRFINAL_HANDLES;
        let valid = &R596Q_54AFB0_PAIRFINAL_VALID;
        let mut refcount = 0u8;
        // slot 2 record exists (0x62) but flag at +12 is 0.
        assert_eq!(valid[2], 0);
        assert_eq!(handles[2], 0x62);
        assert_eq!(r596q_54afb0(1, &mut refcount, handles, valid, 0x62), 1);
        // slot 8 also inactive although record0 == 0x508.
        assert_eq!(valid[8], 0);
        assert_eq!(r596q_54afb0(1, &mut refcount, handles, valid, 0x508), 1);
        // slot 1 is active but the handle must equal record[0] exactly.
        assert_eq!(valid[1], 1);
        assert_eq!(r596q_54afb0(1, &mut refcount, handles, valid, 0x401), 1);
        // negative input: sub_564F18 returns -8 immediately.
        assert_eq!(r596q_564f18(-1, handles, valid), -8);
        assert_eq!(r596q_54afb0(1, &mut refcount, handles, valid, -1), 1);
        // handle 0x401 & 31 == 1; slot 1 active check: (0x401+0x20)=0x421.
        assert_eq!(r596q_564f18(0x421, handles, valid), 1);
        assert_eq!(refcount, 0);
    }

    #[test]
    fn r596q_54afb0_disabled_gate_returns_minus_10() {
        let handles = &R596Q_54AFB0_PAIRFINAL_HANDLES;
        let valid = &R596Q_54AFB0_PAIRFINAL_VALID;
        let mut refcount = 0xABu8;
        assert_eq!(r596q_54afb0(0, &mut refcount, handles, valid, 0x4A0), -10);
        assert_eq!(refcount, 0xAB, "the disabled path touches no refcount");
        // Padding: the gate byte is separate from the refcount byte.
        assert_eq!(R596Q_54AFB0_BYTE_9EF370, 1);
        assert_eq!(R596Q_54AFB0_BYTE_9EF374, 0);
        assert_eq!(R596Q_54AFB0_CS_9EF380, 0x00B4_0E40);
    }

    // -----------------------------------------------------------------------
    // sub_56DFD0
    // -----------------------------------------------------------------------

    #[test]
    fn r596q_56dfd0_live_pool_pop_preserves_observed_header() {
        let mut list = R596qPoolList::pairfinal_40();
        assert_eq!(list.count, 40);
        assert_eq!(list.flags, 3);
        assert_eq!(list.head, Some(0x052E_E754));
        assert_eq!(list.tail, Some(0x052E_E13C));
        let popped = list.pop_front();
        assert_eq!(popped, Some(0x052E_E754));
        assert_eq!(list.count, 39);
        assert_eq!(list.flags, 3); // 3 | 1 == 3
        assert_eq!(list.head, Some(0x052E_E72C)); // next observed at 0x52EE754
        assert_eq!(list.tail, Some(0x052E_E13C)); // unchanged: head != tail
        assert_eq!(list.next.get(&0x052E_E754), Some(&0)); // *v2 = 0
                                                           // Pop the rest of the observed 40-node chain.
        let mut remaining = 39u32;
        while let Some(node) = list.pop_front() {
            remaining -= 1;
            assert!((0x052E_E000..=0x052E_FFFF).contains(&node));
        }
        assert_eq!(remaining, 0);
        assert_eq!(list.count, 0);
        assert_eq!(list.head, None);
        assert_eq!(list.tail, None);
        assert_eq!(list.flags, 3);
        assert_eq!(list.pop_front(), None); // empty list, flags unchanged 3
        assert_eq!(list.count, 0);
    }

    #[test]
    fn r596q_56dfd0_empty_and_single_node_lists() {
        // Observed empty siblings: flags 2/2/3, head=tail=0, CS pointers
        // 0xB40EC0/0xB40EA0/0xB40E80.
        for (i, &flags) in R596Q_56DFD0_EMPTY_LIST_FLAGS.iter().enumerate() {
            let mut empty = R596qPoolList::empty(flags);
            assert_eq!(empty.pop_front(), None);
            assert_eq!(empty.count, 0);
            assert_eq!(empty.flags, flags | 1);
            assert_eq!(empty.head, None);
            assert_eq!(empty.tail, None);
            let _ = R596Q_56DFD0_EMPTY_LIST_CS[i];
        }
        // Last-node branch (head == tail): use the observed tail node/last
        // chain entry, with count mutated to 1.
        let mut single = R596qPoolList::pairfinal_40();
        single.count = 1;
        single.head = Some(R596Q_56DFD0_TAIL);
        single.next.insert(R596Q_56DFD0_TAIL, 0);
        assert_eq!(single.pop_front(), Some(0x052E_E13C));
        assert_eq!(single.count, 0);
        assert_eq!(single.head, None);
        assert_eq!(single.tail, None);
        assert_eq!(single.flags, 3);
    }

    #[test]
    fn r596q_56dfd0_chain_matches_observed_40_node_pool() {
        let chain = R596Q_56DFD0_CHAIN;
        assert_eq!(chain.len(), 40);
        assert_eq!(chain[0], R596Q_56DFD0_HEAD);
        assert_eq!(chain[39], R596Q_56DFD0_TAIL);
        for w in chain.windows(2) {
            assert_eq!(w[0] - w[1], R596Q_56DFD0_NODE_STRIDE); // 0x28
        }
        let list = R596qPoolList::pairfinal_40();
        for i in 0..39 {
            assert_eq!(list.next.get(&chain[i]), Some(&chain[i + 1]));
        }
        assert_eq!(list.next.get(&chain[39]), Some(&0));
        // All five dumps show the same offsets from the 0x9E9510 object:
        // head=base+0x6A4, tail=base+0x8C, 40 nodes.  Here we pin the
        // pairfinal base so those offsets can be re-read by the verifier.
        assert_eq!(R596Q_56DFD0_GLOBAL_9E9510, 0x0052_EE0B0);
        assert_eq!(R596Q_56DFD0_HEAD - R596Q_56DFD0_GLOBAL_9E9510, 0x6A4);
        assert_eq!(R596Q_56DFD0_TAIL - R596Q_56DFD0_GLOBAL_9E9510, 0x8C);
        assert_eq!(R596Q_56DFD0_CS, 0x00B4_0EE0);
    }

    // ---- Round643 group3: dump-code observed-state oracle ------------------

    #[test]
    fn r643_u3_4fbba0_dump_code_oracle_table() {
        // 0x4FBBA0 executed on all 7 dumps with table words overwritten in
        // the oracle memory copy only.
        let distinct = [
            0x1111u16, 0x2222, 0x3333, 0x4444, 0x5555, 0x6666, 0x7777, 0x8888,
        ];
        assert_eq!(r596q_4fbba0(0x1111, &distinct), 0);
        assert_eq!(r596q_4fbba0(0x3333, &distinct), 2);
        assert_eq!(r596q_4fbba0(0x8888, &distinct), 7);
        assert_eq!(r596q_4fbba0(0x9999, &distinct), -1);
        // first match wins: table entry 3 and 6 both 0x1234 -> 3.
        let dup = [0u16, 0, 0, 0x1234, 0, 0, 0x1234, 0];
        assert_eq!(r596q_4fbba0(0x1234, &dup), 3);
        assert_eq!(r596q_4fbba0(0x0000, &dup), 0);
        // 16-bit compare: table [0xFFFE, 0xFFFF, ...] matches through AX only.
        let signed = [0xFFFEu16, 0xFFFF, 0, 0, 0, 0, 0, 0];
        assert_eq!(r596q_4fbba0(0xFFFE, &signed), 0);
        assert_eq!(r596q_4fbba0(0xFFFF, &signed), 1);
        // dump all-zero table: a1=0x10000 (low16=0) still returns index 0.
        let zeros = [0u16; 8];
        assert_eq!(r596q_4fbba0(0, &zeros), 0);
        assert_eq!(r596q_4fbba0(1, &zeros), -1);
    }
}
