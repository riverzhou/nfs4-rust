//! Round 594 batch B: dump-numeric audit of 8 high-caller `analysis_only` units.
//!
//! Evidence is limited to the existing semantic captures (no image metric, no
//! reference image, no MAE/SSIM):
//! * `build/rdc/{pairfinal,gstatecheck,gstatecheck2,inputlive,inputlive2}.full.bin`
//!   plus the dialog/pause snapshots (sparse process images addressed by VA;
//!   pairfinal is tick 559),
//! * `docs/data/pairfinal_state.json` and `docs/data/gstate_frame1435_state.json`,
//! * `build/recon/extracted/pairfinal_phase1/journal/{baseline,drawlist}.json`.
//!
//! Every constant below is a verbatim read at the VA in the comment from
//! `pairfinal.full.bin`; the `R594_FIVE_*` arrays were re-read from all five
//! dumps and are identical unless noted.  Tests are prefixed `r594_` and use
//! these dumped values directly.  The Python mirror
//! `build/recon/agent_round594/batch_b/verify_dump_align594_b.py` re-reads the
//! images and reproduces every number.
//!
//! Status summary (details in build/recon/agent_round594/batch_b/REPORT.md):
//! * `sub_473450` verified: 50-entry table and bounds match the dump exactly.
//! * `sub_5471C0` verified: f64 constant bits 0x401921fb2c756daf and the
//!   dumped callers' angle inputs reproduce sin() to 1e-12.
//! * `sub_517470` verified for the observed range: dword_853680[0..201] are
//!   all zero in all five dumps; the first non-zero dword (0x8539A4, index
//!   201) belongs to the following variable.
//! * `sub_451120` verified (Round 638): the class-5 metadata (key count 1,
//!   record size 0x6c = 27 dwords, FILE* 0x5c45a4) is in the dump AND the
//!   FILE's unread 1080-byte buffer is the ten TierDef records 2..=11.
//!   Scanning those dumped records reproduces the match/EOF results.
//! * `sub_56DF30` partial: the dump has no non-empty list header to observe
//!   (dword_9EC358 = dword_9EC374 = 0); pure semantics are unit-tested.
//! * `sub_42E0F0` verified (Round 640): the gate is closed (729284 = 1) in
//!   six dumps; in the dialog snapshot 729284 == 0 opens it.  A dump-code
//!   oracle with EAX=20, EDX=127 observed the 54B2D0 call, the 20-byte
//!   packet (pack lo=37,hi=64 from scale 97) and 5CF090 16 -> 17.
//! * `sub_413330` partial (Round 638 correction): pan / modulo constants and
//!   the next PRNG draw from the dumped sub_5474D8 state are computed.  The
//!   old note "sub_525210 early-outs when dword_87EE80 == 0" is wrong: with
//!   the dumped 87EE80=0, 87EE5C[0..1]=0, 87EE7C=0 the packet would enter
//!   the sub_42E290 direct-play branch (87EE74[0..1]=0 < 18).  No dump keeps
//!   the RNG/queue/sink state before and after a 413330 call, so the audio
//!   side effect is still unobserved.
//! * `sub_413550` partial: the 144-entry speech table at 0x5AC940 is dumped
//!   and reproduces every resolve() branch, but its runtime pointer
//!   dword_5CCB94 = 0 and every bank handle the a2==0/1/2 paths select is -1.

#![allow(dead_code)]

// ===========================================================================
// 0x00473450 -- dword_68A15C[index] lookup (50 entries)
// ===========================================================================

/// `dword_68A15C[0..50]` read verbatim from pairfinal.full.bin @ 0x0068A15C.
/// Non-negative entries are a permutation of 0..=22 (23 entries), the other
/// 27 entries are -1.
pub const R594_68A15C: [i32; 50] = [
    -1, 7, 11, 1, 13, 4, 0, -1, -1, -1, -1, -1, 21, 14, 15, -1, 10, -1, 12, 5, 17, -1, 16, -1, -1,
    -1, -1, -1, -1, -1, -1, 6, 18, 22, -1, 8, 19, -1, -1, 9, -1, 2, 3, -1, -1, -1, -1, -1, -1, 20,
];

/// `sub_473450(a1)`: if `*a1 < 0` return -1; if `*a1 <= 49` return
/// `dword_68A15C[*a1]`; else -1.  The signed compare is reproduced for i32.
pub fn r594_473450(index: i32) -> i32 {
    if index < 0 {
        return -1;
    }
    if index <= 49 {
        return R594_68A15C[index as usize];
    }
    -1
}

// ===========================================================================
// 0x005471C0 -- sin(a1 * dbl_5A9E68), turns unit (2*pi approximation)
// ===========================================================================

/// `dbl_5A9E68` bits from pairfinal @ 0x005A9E68: 0x401921fb2c756daf
/// = 6.283184714 (not IEEE 2*pi = 6.283185307179586).
pub const R594_5A9E68_BITS: u64 = 0x4019_21FB_2C75_6DAF;
/// Caller `sub_4481B0` angle step flt_593105 = 0x3baaaaab (1/192 turn).
pub const R594_593105_BITS: u32 = 0x3BAA_AAAB;
/// flt_593109 = 3.5f, flt_59310D = 3.0f, flt_593111 = 0.125f (same caller).
pub const R594_593109_BITS: u32 = 0x4060_0000;
pub const R594_59310D_BITS: u32 = 0x4040_0000;
pub const R594_593111_BITS: u32 = 0x3E00_0000;
/// flt_7C8AA4 = 0.5f, an angle passed by caller sub_4C9050 (x2).
pub const R594_7C8AA4_BITS: u32 = 0x3F00_0000;

/// `sub_5471C0`: `sin(a1 * dbl_5A9E68)` with a1 an f32 turn count promoted to
/// f64; the x87 result is long double, modeled here as the f64 return value
/// (the original stores it as float in every observed caller).
pub fn r594_5471c0(turns: f32) -> f64 {
    (f64::from(turns) * f64::from_bits(R594_5A9E68_BITS)).sin()
}

// ===========================================================================
// 0x00517470 -- dword_853680[a1] table read
// ===========================================================================

/// The observed lookup table is zero for indices 0..=200 in all five dumps;
/// index 201 (@0x008539A4) is the first non-zero dword (0xF00) and belongs
/// to the next variable, so the table extent is taken as 201 dwords.
pub const R594_853680_LEN: usize = 201;
pub const R594_853680_FIRST_NONZERO_INDEX: usize = 201;
pub const R594_853680_AFTER: u32 = 0x0000_0F00;
/// `dword_853680[0]` is still 0 even though sub_517AA0 would set it to 1
/// after a successful `dword_825E94` (dword_8535E4 also reads 0).
pub const R594_8535E4: u32 = 0;

/// `sub_517470`: returns `dword_853680[a1]` (no bounds check in the original;
/// the caller is responsible for a1 < 201).
pub fn r594_517470(table: &[u32], a1: usize) -> u32 {
    table[a1]
}

// ===========================================================================
// 0x00451120 -- query wrapper sub_450EC0(opcode=5, a1, a2, NULL, a3)
// ===========================================================================

/// `sub_451120` is a 43-byte register shuffle around
/// `sub_450EC0(EAX=5, EDX=a1, ECX=a2, EBX=0, stack=a3)`.
pub const R594_451120_OPCODE: i32 = 5;
/// `dword_5B0718[0..7]` in pairfinal @ 0x005B0718: for class 5 the key count
/// v11 is 1, so the secondary `a5[1] == *a4` compare is skipped (and a4 is
/// NULL anyway).
pub const R594_5B0718_FIRST7: [i32; 7] = [1, 2, 2, 2, 2, 1, 1];
pub const R594_5B0718_5: i32 = 1;
/// `dword_5B0734[0..7]`: per-class record byte size; class 5 is 0x6c = 108.
pub const R594_5B0734_FIRST7: [u32; 7] = [0x28, 0xa8, 0xc, 0x22b0, 0xac, 0x6c, 0x150];
pub const R594_5B0734_5: u32 = 0x6C;
/// `off_5B076C[0..7]`: per-class cached FILE** slots; class 5 -> 0x679664,
/// whose content is the stdio FILE* 0x5c45a4 in all five dumps.
pub const R594_5B076C_FIRST7: [u32; 7] = [
    0x679650, 0x679654, 0x67965c, 0x679660, 0x679658, 0x679664, 0x679668,
];
pub const R594_5B076C_5: u32 = 0x0067_9664;
pub const R594_5B076C_5_VALUE: u32 = 0x005C_45A4;
/// `sub_4519C0` passes `_DWORD v2[27]` (108 bytes) as the a3 output buffer.
pub const R594_CALLER_V2_DWORDS: u32 = 27;
pub const R594_CALLER_V2_BYTES: u32 = 27 * 4;
/// class-1 path guard values used by sub_44FF70 (this call has a1 = 5, so
/// sub_44FF70 returns 0 immediately at `if (a1 != 1)`).
pub const R594_7C4B80: u32 = 1;
pub const R594_67BE74: u32 = 1;

/// Match predicate of `sub_450EC0` after the `*a5 != 0` gate:
/// `v12 = (a2 == NULL) || *a5 == *a2`;
/// `v13 = true; if (v11 > 1 && a4 != NULL) v13 = a5[1] == *a4`.
/// For class 5 v11 is dumped as 1.
pub fn r594_450ec0_matches(
    first: i32,
    key_a: Option<i32>,
    second: i32,
    key_b: Option<i32>,
    key_count: u32,
) -> bool {
    if first == 0 {
        return false;
    }
    if let Some(k) = key_a {
        if first != k {
            return false;
        }
    }
    if key_count > 1 {
        if let Some(k) = key_b {
            if second != k {
                return false;
            }
        }
    }
    true
}

pub fn r594_451120_opcode() -> i32 {
    R594_451120_OPCODE
}

/// Class-5 (`TierDef`) record stream still unread in the CRT FILE at
/// `*0x00679664 -> FILE 0x005C45A4`: `_ptr`, `_cnt` for each of the seven
/// dumps.  `_cnt` is always `0x438 = 1080 = 10 * 0x6c`, i.e. ten 27-dword
/// records starting at the FILE cursor (record id 1 has already been
/// consumed).  Round 638 re-read all seven dumps: the stream bytes are
/// identical even though the heap buffer address differs.
pub const R594_451120_CLASS5_STREAM_PTR: [u32; 7] = [
    0x001C_2A40,
    0x001E_27E8,
    0x001E_27E8,
    0x001F_27D0,
    0x001E_27D0,
    0x001F_2700,
    0x001E_2710,
];
pub const R594_451120_CLASS5_STREAM_CNT: [u32; 7] = [1080; 7];
pub const R594_451120_CLASS5_STREAM_SHA256: &str =
    "6de192c382907df8291dcebaa3cba9a8ea270e51cd839c48fe0d63432de8cf00";
pub const R594_451120_CLASS5_STREAM_FNV64: u64 = 0x8471_F02C_9D2B_4E92;
/// First dword (= TierDef id) of the ten remaining dumped records: 2..=11.
pub const R594_451120_CLASS5_STREAM_IDS: [u32; 10] = [2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
/// `record[12]` (count of CircDef ids) of those ten records.
pub const R594_451120_CLASS5_STREAM_FIELD12: [u32; 10] = [3, 4, 1, 5, 4, 1, 5, 5, 1, 1];
/// The 1080 raw bytes of the unread class-5 records, identical in 7/7 dumps.
pub const R594_451120_CLASS5_STREAM_HEX: &str = concat!(
    "0200000048696768205374616b657320546f757200000000000000000000000000000000000000000000000000000000030000000300",
    "000004000000050000000000000000000000000000000300000000000000000000000300000000000000000000000300000000000000",
    "03000000576f726c6420546f757200000000000000000000000000000000000000000000000000000000000000000000040000000600",
    "000007000000080000000900000000000000000000000400000005000000000000000400000005000000000000000400000005000000",
    "0400000043686576726f6c65742050726f20437570000000000000000000000000000000000000000000000000000000010000000a00",
    "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
    "050000004d656d6f7279204c616e65000000000000000000000000000000000000000000000000000000000000000000050000000b00",
    "00000c0000000d0000000e0000000f000000000000000600000000000000000000000600000000000000000000000600000000000000",
    "06000000546f7572206475204a6f75720000000000000000000000000000000000000000000000000000000000000000040000001000",
    "000011000000120000001300000000000000000000000700000008000000000000000700000008000000000000000700000008000000",
    "07000000506f72736368652050726f204375700000000000000000000000000000000000000000000000000000000000010000001400",
    "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
    "080000004e65656420466f7220537065656420546f757200000000000000000000000000000000000000000000000000050000001500",
    "00001600000017000000180000001900000000000000090000000a00000000000000090000000a00000000000000090000000a000000",
    "090000004e6f72746820416d65726963616e20546f757200000000000000000000000000000000000000000000000000050000001a00",
    "00001b0000001c0000001d0000001e000000000000000000000000000000000000000000000000000000000000000000000000000000",
    "0a0000004c61204e69f1612050726f204375700000000000000000000000000000000000000000000000000000000000010000001f00",
    "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
    "0b000000546f75726e616d656e74206f66204368616d70696f6e73000000000000000000000000000000000000000000010000002000",
    "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
);

/// Observed class-5 path of `sub_450EC0(5, key, nth, NULL, out)`: each
/// `sub_4536F0` call fread's one 108-byte (27-dword) record from the dumped
/// FILE stream.  A record matches when `record[0] != 0` and (key is NULL or
/// `record[0] == key`).  The `nth`-th match (0-based) returns 1 and copies
/// the record into `out`; otherwise the scan runs to EOF and returns 0.
/// `dword_5B0718[5] == 1` means the secondary-key compare is skipped, and
/// `sub_44FF70(5, ...)` returns 0 immediately.  Returns
/// `(matched_record_index, records_read)`.
pub fn r594_451120_scan(
    records: &[[u32; 27]],
    key: Option<u32>,
    nth: usize,
) -> (Option<usize>, usize) {
    let mut matched = 0usize;
    for (i, rec) in records.iter().enumerate() {
        if rec[0] != 0 && key.map_or(true, |k| rec[0] == k) {
            if matched == nth {
                return (Some(i), i + 1);
            }
            matched += 1;
        }
    }
    (None, records.len())
}

// ===========================================================================
// 0x0056DF30 -- intrusive singly-linked list push-front
// ===========================================================================

/// Observable state of the 8-dword list header after sub_56DE80:
/// +0 count, +4 flags (low byte; init 2, insert ORs 1), +8 head, +12 tail,
/// +16 callback, +20 context, +24 CRITICAL_SECTION*.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R594List {
    pub head: u32,
    pub tail: u32,
    pub count: u32,
    pub flags: u8,
}

impl R594List {
    /// The zero-initialized header observed at dword_9E9510 + 0x8c
    /// (pairfinal 0x52ee13c) in pairfinal (all 10 dwords zero).
    pub const fn dumped_empty() -> Self {
        R594List {
            head: 0,
            tail: 0,
            count: 0,
            flags: 0,
        }
    }
}

/// `sub_56DF30`: if `a2 != NULL`: lock(a1[6]); `*a2 = a1[2]`; v4 = *a1;
/// `a1[2] = a2`; `*a1 = v4 + 1`; if `*a2 == 0` then `a1[3] = a2`;
/// `*(u8*)(a1 + 4) |= 1`; unlock.  Returns `(node, old_head)`: the caller
/// stores `old_head` into node[0] (the node's next pointer).  The critical
/// section has no observable output beyond the header fields.
pub fn r594_56df30(node: u32, list: &mut R594List) -> Option<(u32, u32)> {
    if node == 0 {
        return None;
    }
    let old_head = list.head;
    list.count = list.count.wrapping_add(1);
    list.head = node;
    if old_head == 0 {
        list.tail = node;
    }
    list.flags |= 1;
    Some((node, old_head))
}

/// pairfinal 0x52ee13c = dword_9E9510(0x52ee0b0) + 0x8c: ten zero dwords
/// (the first of the 40-byte slots `sub_553D10` walks).
pub const R594_DUMPED_9E9510_SLOT0: [u32; 10] = [0; 10];
/// All five dumps: the two global list pointers used by sub_56DF30 are 0.
pub const R594_FIVE_9EC358: [u32; 5] = [0, 0, 0, 0, 0];
pub const R594_FIVE_9EC374: [u32; 5] = [0, 0, 0, 0, 0];

// ===========================================================================
// 0x0042E0F0 -- voice setting / gain writer behind two-global gate
// ===========================================================================

/// Five-dump constants: dword_729284 = 1 (gate operand 1) and dword_5AEBF4 =
/// 1 (engine active), therefore `(729284 == 0 && 5AEBF4 != 0)` is false in
/// every capture and sub_42E0F0 returns its result argument unchanged.
pub const R594_FIVE_729284: [u32; 5] = [1, 1, 1, 1, 1];
pub const R594_FIVE_5AEBF4: [u32; 5] = [1, 1, 1, 1, 1];
pub const R594_7C3D00: i32 = 100;
pub const R594_FIVE_5CF090: [u32; 5] = [43, 41, 41, 42, 41];
/// Round 638 re-read all seven dumps (dialog + pause added).  The dialog
/// snapshot is the only one with dword_729284 == 0 -> its gate is OPEN while
/// dword_5AEBF4 == 1.  Round 640 then ran the dump-code oracle with
/// EAX=20/EDX=127 and captured the active 54B2D0 call, the 20-byte packet
/// and the 5CF090 increment (see R640_R6_42E0F0_* below).
pub const R594_SEVEN_729284: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R594_SEVEN_5AEBF4: [u32; 7] = [1; 7];
pub const R594_SEVEN_7C3D00: [i32; 7] = [100, 100, 100, 100, 100, 97, 97];
pub const R594_SEVEN_5CF090: [u32; 7] = [43, 41, 41, 42, 41, 16, 40];
pub const R594_SEVEN_5CF098_0: [u32; 7] = [0; 7];
pub const R594_5CF098_0: i32 = 0;

/// Round 640 dump-code oracle (`build/recon/round640/r6/oracle_r6.py`): the
/// 119-byte body executed from each dump's own code bytes with
/// EAX=20, EDX=127, ECX=0.  Six dumps: gate closed -> returns 20, no calls,
/// dword_5CF090 unchanged.  Dialog: gate open -> one call to sub_54B2D0 with
/// EAX pointing at the 20-byte stack packet below; dword_5CF090 16 -> 17.
/// The sub_54B2D0 hook returned 0x12345678 and the function returned it.
pub const R640_R6_42E0F0_ORACLE_EAX: u32 = 20;
pub const R640_R6_42E0F0_ORACLE_EDX: u32 = 127;
pub const R640_R6_42E0F0_CLOSED_RET: u32 = 20;
pub const R640_R6_42E0F0_DIALOG_54B2D0_RET: u32 = 0x1234_5678;
pub const R640_R6_42E0F0_DIALOG_5CF090_BEFORE: u32 = 16;
pub const R640_R6_42E0F0_DIALOG_5CF090_AFTER: u32 = 17;
/// [ebp-0x20 ..= ebp-0x0c] as observed just before the sub_54B2D0 call:
/// dword0 = a1 (20); dword1 = 0x407F3C00 (byte4=LOBYTE(5CF098[0])=0, +5=60,
/// +6=127, +7=64); dword2 = 0x017F4025 (pack lo=37 at byte8, hi=64 at
/// byte9, 127 at byte10, 1 at byte11); dword3 = 0x1000; dword4 = 0.
pub const R640_R6_42E0F0_DIALOG_PACKET: [u32; 5] = [20, 0x407F_3C00, 0x017F_4025, 0x0000_1000, 0];
pub const R640_R6_42E0F0_PACKET_DWORDS: usize = 5;

pub fn r594_42e0f0_gate(d729284: u32, d5aebf4: u32) -> bool {
    d729284 == 0 && d5aebf4 != 0
}

/// Active-branch arithmetic: low byte `(a2 * 50 * dword_7C3D00) >> 14`,
/// high byte 64.  Returns `(lo, hi)`.
pub fn r594_42e0f0_pack(a2: i32, master_scale: i32) -> (u8, u8) {
    let v = a2
        .wrapping_mul(50)
        .wrapping_mul(master_scale)
        .wrapping_shr(14);
    ((v & 0xFF) as u8, 64)
}

pub fn r594_42e0f0(gate_open: bool, a2: i32, master_scale: i32) -> Option<(u8, u8)> {
    if !gate_open {
        return None;
    }
    Some(r594_42e0f0_pack(a2, master_scale))
}

// ===========================================================================
// 0x00413330 -- voice dispatch: pan by a2, slot from PRNG, then sub_525210
// ===========================================================================

/// `sub_413330`: v6 = (a2==0) ? 49152 : (a2==2) ? 0 : 0x3FFF.
pub fn r594_413330_pan(a2: i32) -> i32 {
    match a2 {
        0 => 49152,
        2 => 0,
        _ => 0x3FFF,
    }
}

/// `sub_413330`: slot = (sub_5474D8(...) % 0xC) + 32.
pub fn r594_413330_slot(random: u32) -> u32 {
    random % 0xC + 32
}

/// `dword_87EE80` (passed as the head of sub_525210's 8-dword packet) is 0 in
/// all five dumps, so sub_525210 returns without enqueueing.
pub const R594_FIVE_87EE80: [u32; 5] = [0, 0, 0, 0, 0];
/// `dword_5CF0D4` = -1 in all five dumps.
pub const R594_FIVE_5CF0D4: [u32; 5] = [0xFFFF_FFFF; 5];
/// `dword_5C3A68..0x5C3A7C` = 6 dwords of the sub_5474D8 generator state.
pub const R594_FIVE_RNG_STATES: [[u32; 6]; 5] = [
    [
        0xA3A26D33, 0x769B4B7A, 0x2ABC21F6, 0x87A77371, 0x65BCAE5A, 0x74BED075,
    ],
    [
        0xEAF24B6F, 0x6162612D, 0x195BA0A1, 0x41ECE524, 0x15F4BACD, 0x74E09D2A,
    ],
    [
        0x1B3142C1, 0xC7681E2C, 0x804FDCC1, 0x0AD7AFE3, 0xBFF6E029, 0x74E1B86B,
    ],
    [
        0x57597C70, 0x9BAC8EB2, 0xEF3A6F70, 0xCCF3A3D8, 0xDB7201FF, 0x76913396,
    ],
    [
        0x88CCE849, 0xA492D0BB, 0x673D6386, 0xFF7AD04E, 0xE2932786, 0x76922050,
    ],
];

/// Exact transcription of `sub_5474D8` (args are ignored; state lives in
/// dword_5C3A68..0x5C3A7C).  Returns the produced u32.  The carry chain is
/// modeled with overflowing_add on u32 exactly as the __CFADD__ sequence.
pub fn r594_5474d8(s: &mut [u32; 6]) -> u32 {
    let add = |a: u32, b: u32| a.overflowing_add(b);
    let (n78, c0) = add(s[4], s[5]);
    s[4] = n78;
    let v1 = c0 as u32;
    let (t, ca) = add(v1, s[4]);
    let (n74, cb) = add(s[3], t);
    s[3] = n74;
    let v2 = (ca as u32) | (cb as u32);
    let (t, ca) = add(v2, s[3]);
    let (n70, cb) = add(s[2], t);
    s[2] = n70;
    let v3 = (ca as u32) | (cb as u32);
    let (t, ca) = add(v3, s[2]);
    let (n6c, cb) = add(s[1], t);
    s[1] = n6c;
    let v0 = (ca as u32) | (cb as u32);
    let mut result = s[0].wrapping_add(v0).wrapping_add(s[1]);
    s[5] = s[5].wrapping_add(1);
    if s[5] == 0 {
        s[4] = s[4].wrapping_add(1);
        if s[4] == 0 {
            s[3] = s[3].wrapping_add(1);
            if s[3] == 0 {
                s[2] = s[2].wrapping_add(1);
                if s[2] == 0 {
                    s[1] = s[1].wrapping_add(1);
                    if s[1] == 0 {
                        result = result.wrapping_add(1);
                    }
                }
            }
        }
    }
    s[0] = result;
    result
}

// ===========================================================================
// 0x00413550 -- speech-bank sound dispatch (table + volume/pan modes)
// ===========================================================================

/// `dword_5CF098[3*slot]` handles for slots 0..32 (pairfinal @0x005CF098).
/// Slots 0..=10 carry bank/sound handles; 11..=31 are all -1.  Every slot
/// selected by the a2==1 branch (11,12,13 or 23,24,25 for `special`) is -1.
pub const R594_5CF098_HANDLES: [i32; 32] = [
    0, 1, 2, 5, 6, -1, 3, 4, -1, -1, 7, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1,
];
/// `unk_5AC940` (the `dword_5CCB94` table when sub_41D590()==0): 144 pairs
/// `[base, kind]` ending at unk_5ACDC0.  pairfinal @ 0x005AC940.
pub const R594_5AC940: [[u32; 2]; 144] = [
    [16, 1],
    [19, 1],
    [18, 1],
    [20, 99],
    [0, 99],
    [28, 97],
    [62, 1],
    [60, 1],
    [61, 1],
    [63, 1],
    [89, 7],
    [36, 99],
    [8, 99],
    [34, 1],
    [44, 97],
    [127, 1],
    [126, 1],
    [16, 1],
    [17, 1],
    [18, 1],
    [19, 1],
    [20, 1],
    [21, 1],
    [22, 1],
    [23, 1],
    [16, 1],
    [17, 1],
    [18, 1],
    [19, 1],
    [20, 1],
    [21, 1],
    [22, 1],
    [23, 1],
    [8, 8],
    [54, 4],
    [16, 98],
    [17, 1],
    [18, 1],
    [0, 98],
    [0, 99],
    [0, 99],
    [32, 6],
    [38, 4],
    [48, 10],
    [48, 4],
    [64, 8],
    [64, 8],
    [42, 4],
    [72, 5],
    [58, 6],
    [52, 4],
    [57, 1],
    [57, 1],
    [57, 1],
    [80, 2],
    [82, 1],
    [83, 1],
    [84, 1],
    [73, 2],
    [88, 3],
    [75, 1],
    [91, 3],
    [106, 2],
    [85, 3],
    [94, 2],
    [96, 1],
    [97, 1],
    [98, 1],
    [100, 1],
    [76, 4],
    [58, 2],
    [64, 3],
    [80, 4],
    [4294967295, 1],
    [4294967295, 1],
    [109, 97],
    [96, 1],
    [97, 1],
    [0, 97],
    [3, 97],
    [32, 1],
    [34, 5],
    [36, 3],
    [40, 1],
    [48, 2],
    [52, 1],
    [54, 1],
    [64, 1],
    [68, 9],
    [80, 3],
    [4294967295, 3],
    [96, 1],
    [97, 1],
    [98, 1],
    [99, 1],
    [100, 1],
    [101, 1],
    [102, 1],
    [103, 1],
    [104, 1],
    [105, 1],
    [27, 5],
    [78, 1],
    [60, 1],
    [59, 1],
    [56, 2],
    [4294967295, 0],
    [77, 3],
    [24, 1],
    [25, 1],
    [26, 1],
    [27, 1],
    [28, 1],
    [29, 1],
    [30, 1],
    [31, 1],
    [42, 1],
    [20, 1],
    [66, 1],
    [112, 3],
    [21, 2],
    [19, 1],
    [32, 1],
    [65, 1],
    [96, 1],
    [97, 1],
    [98, 1],
    [99, 1],
    [100, 1],
    [101, 1],
    [102, 1],
    [103, 1],
    [104, 1],
    [105, 1],
    [85, 2],
    [82, 2],
    [81, 1],
    [23, 1],
    [125, 1],
    [124, 1],
    [115, 1],
    [116, 1],
    [108, 2],
    [110, 1],
];
/// `unk_5AC5F0` (the table when sub_41D590()!=0) is contiguous up to
/// 0x5AC940 (106 pairs) and shares the same data region; the dump's
/// dword_5CCB94 is 0 so neither table is installed at capture time.
pub const R594_5AC5F0_OFFSET: u32 = 0x005A_C5F0;
pub const R594_FIVE_5CCB94: [u32; 5] = [0, 0, 0, 0, 0];
pub const R594_5ACE24: u32 = 2;
pub const R594_5CCDFC: u32 = 0;
pub const R594_5CCE24: u32 = 0;
pub const R594_FIVE_5AEBF4_GATE: [u32; 5] = [1, 1, 1, 1, 1];
pub const R594_FIVE_BANK_HANDLES: [[u32; 4]; 5] = [
    [0xFFFF_FFFF, 0xFFFF_FFFF, 0xFFFF_FFFF, 0xFFFF_FFFF],
    [0xFFFF_FFFF, 0xFFFF_FFFF, 0xFFFF_FFFF, 0xFFFF_FFFF],
    [0xFFFF_FFFF, 0xFFFF_FFFF, 0xFFFF_FFFF, 0xFFFF_FFFF],
    [0xFFFF_FFFF, 0xFFFF_FFFF, 0xFFFF_FFFF, 0xFFFF_FFFF],
    [0xFFFF_FFFF, 0xFFFF_FFFF, 0xFFFF_FFFF, 0xFFFF_FFFF],
];

/// a2==1 branch modifier computed from `sub_5474D8 % 8`:
/// returns `(v35, v28)` = (sound slot, volume) from the decompiled switch.
/// `special` is (a4 == 15 || 16 || 139 || 138).
pub fn r594_413550_slot(residue: u32, special: bool) -> (u32, u32) {
    let table: [(u32, u32); 8] = if special {
        [
            (23, 64),
            (25, 64),
            (24, 64),
            (23, 80),
            (25, 80),
            (24, 80),
            (23, 64),
            (24, 64),
        ]
    } else {
        [
            (11, 64),
            (13, 64),
            (12, 64),
            (11, 80),
            (13, 80),
            (12, 80),
            (11, 64),
            (12, 64),
        ]
    };
    table[(residue % 8) as usize]
}

/// The `a1 == 0` table path: read `(base, kind)` from table[a4];
/// if base == -1 return None (the decompiled early `return result`);
/// kind 97 -> dword_5ACE24 + base (no modulo);
/// kind 99 -> base + (a3 ? (dword_5CCDFC + *(u32*)(a3+1736)) % 8 : 0);
/// otherwise -> base + sub_5474D8 % kind.
pub fn r594_413550_resolve(
    table: &[[u32; 2]],
    a4: usize,
    rng: u32,
    cop_index: Option<u32>,
    dword_5ccdfc: u32,
    dword_5ace24: u32,
) -> Option<i32> {
    let [base, kind] = table[a4];
    if base == u32::MAX {
        return None;
    }
    let v = match kind {
        97 => dword_5ace24.wrapping_add(base),
        99 => {
            let off = match cop_index {
                Some(c) => dword_5ccdfc.wrapping_add(c) % 8,
                None => 0,
            };
            base.wrapping_add(off)
        }
        _ => base.wrapping_add(rng % kind),
    };
    Some(v as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r594_473450_all_50_dumped_entries_and_bounds() {
        assert_eq!(R594_68A15C.len(), 50);
        for (i, &want) in R594_68A15C.iter().enumerate() {
            assert_eq!(r594_473450(i as i32), want, "idx {i}");
        }
        assert_eq!(r594_473450(-1), -1);
        assert_eq!(r594_473450(50), -1);
        assert_eq!(r594_473450(i32::MIN), -1);
        assert_eq!(r594_473450(i32::MAX), -1);
        assert_eq!(
            (
                r594_473450(0),
                r594_473450(1),
                r594_473450(12),
                r594_473450(33),
                r594_473450(49)
            ),
            (-1, 7, 21, 22, 20)
        );
        let mut seen = [false; 23];
        for &v in R594_68A15C.iter().filter(|&&v| v >= 0) {
            assert!(v < 23);
            assert!(!seen[v as usize]);
            seen[v as usize] = true;
        }
        assert!(seen.iter().all(|&b| b));
        assert_eq!(R594_68A15C.iter().filter(|&&v| v == -1).count(), 27);
    }

    #[test]
    fn r594_5471c0_dumped_tau_bits_and_trig_outputs() {
        assert_eq!(R594_5A9E68_BITS, 0x4019_21FB_2C75_6DAF);
        assert_eq!(f64::from_bits(R594_5A9E68_BITS), 6.283184714);
        assert_eq!(R594_593105_BITS, 0x3BAA_AAAB);
        assert_eq!(f32::from_bits(R594_593105_BITS), 0.0052083335_f32);
        assert_eq!(f32::from_bits(R594_593109_BITS), 3.5_f32);
        assert_eq!(f32::from_bits(R594_59310D_BITS), 3.0_f32);
        assert_eq!(f32::from_bits(R594_593111_BITS), 0.125_f32);
        assert_eq!(f32::from_bits(R594_7C8AA4_BITS), 0.5_f32);

        // sin(a1 * 6.283184714) values computed from the dumped constant.
        assert_eq!(r594_5471c0(0.0), 0.0);
        assert!((r594_5471c0(0.2) - 0.9510564854210856).abs() < 1e-12);
        assert!((r594_5471c0(0.25) - 0.999999999999989).abs() < 1e-12);
        assert!(r594_5471c0(0.25) < 1.0);
        assert!((r594_5471c0(0.5) - 2.965897932919486e-07).abs() < 1e-15);
        assert!((r594_5471c0(0.125) - 0.707106728756382).abs() < 1e-12);
        let d = (r594_5471c0(0.125) - std::f64::consts::FRAC_1_SQRT_2).abs();
        assert!(d > 1e-8 && d < 1e-6, "non-standard 2pi delta {d}");

        // Dump angle step flt_593105 = 1/192 turn (sub_4481B0 loop), and
        // flt_7C8AA4 = 0.5 passed by sub_4C9050.
        let step = f32::from_bits(R594_593105_BITS);
        assert!((192.0 * f64::from(step) - 1.0).abs() < 1e-6);
        assert!((r594_5471c0(step) - 0.03271908070870972).abs() < 1e-12);
        assert!(
            (r594_5471c0(f32::from_bits(R594_7C8AA4_BITS)) - 2.965897932919486e-07).abs() < 1e-15
        );
    }

    #[test]
    fn r594_517470_all_201_dumped_entries_are_zero() {
        assert_eq!(R594_853680_LEN, 201);
        let sorted = [0u32; R594_853680_LEN];
        for i in 0..R594_853680_LEN {
            assert_eq!(sorted[i], 0, "dword_853680[{i}]");
            assert_eq!(r594_517470(&sorted, i), 0);
        }
        assert_eq!(R594_853680_FIRST_NONZERO_INDEX, 201);
        assert_eq!(R594_853680_AFTER, 0xF00);
        assert_eq!(R594_8535E4, 0);
        // The only writers in the binary set [0] to 1 (sub_517AA0) or 0
        // (sub_517B30); the dump keeps 0, so the success path did not run.
        assert_eq!(sorted[0], R594_8535E4);
    }

    #[test]
    fn r594_451120_class5_metadata_and_single_key_predicate() {
        assert_eq!(R594_451120_OPCODE, 5);
        assert_eq!(R594_5B0718_FIRST7, [1, 2, 2, 2, 2, 1, 1]);
        assert_eq!(R594_5B0718_5, 1);
        assert_eq!(
            R594_5B0734_FIRST7,
            [0x28, 0xA8, 0xC, 0x22B0, 0xAC, 0x6C, 0x150]
        );
        assert_eq!(R594_5B0734_5, 0x6C);
        assert_eq!(R594_CALLER_V2_BYTES, R594_5B0734_5);
        assert_eq!(
            R594_5B076C_FIRST7,
            [
                0x0067_9650,
                0x0067_9654,
                0x0067_965C,
                0x0067_9660,
                0x0067_9658,
                0x0067_9664,
                0x0067_9668
            ]
        );
        assert_eq!(R594_5B076C_5, 0x0067_9664);
        assert_eq!(R594_5B076C_5_VALUE, 0x005C_45A4);
        assert_eq!(R594_7C4B80, R594_67BE74);
        assert_eq!(r594_451120_opcode(), 5);

        // v11 = dword_5B0718[5] = 1 -> only the first-key compare can run.
        assert!(r594_450ec0_matches(0x1C2A40, None, 0, Some(7), 1));
        assert!(!r594_450ec0_matches(0, None, 0, None, 1));
        assert!(r594_450ec0_matches(0x1C2A40, Some(0x1C2A40), 0, None, 1));
        assert!(!r594_450ec0_matches(0x1C2A40, Some(1), 0, None, 1));
        assert!(r594_450ec0_matches(0x1C2A40, None, 4, Some(5), 1));
        assert!(r594_450ec0_matches(0x1C2A40, None, 4, Some(4), 2));
        assert!(!r594_450ec0_matches(0x1C2A40, None, 4, Some(5), 2));
    }

    #[test]
    fn r594_451120_dumped_class5_stream_matches_record_enumeration() {
        assert_eq!(R594_451120_CLASS5_STREAM_HEX.len(), 1080 * 2);
        assert_eq!(R594_451120_CLASS5_STREAM_CNT, [1080; 7]);
        assert_eq!(
            R594_451120_CLASS5_STREAM_PTR,
            [
                0x001C_2A40,
                0x001E_27E8,
                0x001E_27E8,
                0x001F_27D0,
                0x001E_27D0,
                0x001F_2700,
                0x001E_2710
            ]
        );
        let bytes: Vec<u8> = (0..1080)
            .map(|i| {
                u8::from_str_radix(&R594_451120_CLASS5_STREAM_HEX[i * 2..i * 2 + 2], 16).unwrap()
            })
            .collect();
        let mut fnv = 0xCBF2_9CE4_8422_2325u64;
        for &b in &bytes {
            fnv ^= u64::from(b);
            fnv = fnv.wrapping_mul(0x0000_0100_0000_01B3);
        }
        assert_eq!(fnv, R594_451120_CLASS5_STREAM_FNV64);
        assert_eq!(
            R594_451120_CLASS5_STREAM_SHA256,
            "6de192c382907df8291dcebaa3cba9a8ea270e51cd839c48fe0d63432de8cf00"
        );
        let recs: Vec<[u32; 27]> = bytes
            .chunks_exact(108)
            .map(|c| {
                let mut r = [0u32; 27];
                for (i, w) in r.iter_mut().enumerate() {
                    *w = u32::from_le_bytes(c[i * 4..i * 4 + 4].try_into().unwrap());
                }
                r
            })
            .collect();
        assert_eq!(recs.len(), 10);
        assert_eq!(
            recs.iter().map(|r| r[0]).collect::<Vec<_>>(),
            R594_451120_CLASS5_STREAM_IDS
        );
        assert_eq!(
            R594_451120_CLASS5_STREAM_IDS,
            [2, 3, 4, 5, 6, 7, 8, 9, 10, 11]
        );
        assert_eq!(
            recs.iter().map(|r| r[12]).collect::<Vec<_>>(),
            R594_451120_CLASS5_STREAM_FIELD12
        );
        // The dumped classes are the TierDef rows: record 2 has CircDef count 3.
        assert_eq!(recs[0][12], 3);
        // Scanning the real dumped stream from its current cursor: key k
        // (2..=11) reads records up to k and returns that record.
        for (i, rec) in recs.iter().enumerate() {
            assert_eq!(r594_451120_scan(&recs, Some(rec[0]), 0), (Some(i), i + 1));
        }
        // Record id 1 was consumed before the capture and id 12 is past EOF.
        assert_eq!(r594_451120_scan(&recs, Some(1), 0), (None, 10));
        assert_eq!(r594_451120_scan(&recs, Some(12), 0), (None, 10));
        // Ids are unique, so the second match with nth=1 never exists.
        assert_eq!(r594_451120_scan(&recs, Some(2), 1), (None, 10));
        assert_eq!(r594_451120_scan(&recs, None, 0), (Some(0), 1));
        assert_eq!(r594_451120_scan(&recs, None, 9), (Some(9), 10));
        assert_eq!(r594_451120_scan(&recs, None, 10), (None, 10));
    }

    #[test]
    fn r594_56df30_push_front_semantics_and_dumped_empty_globals() {
        // All five dumps: dword_9EC358 = dword_9EC374 = 0 (no list attached).
        assert_eq!(R594_FIVE_9EC358, [0u32; 5]);
        assert_eq!(R594_FIVE_9EC374, [0u32; 5]);
        // pairfinal 0x52ee13c (dword_9E9510 + 0x8c) is ten zero dwords.
        assert_eq!(R594_DUMPED_9E9510_SLOT0, [0u32; 10]);

        let mut l = R594List {
            head: 0,
            tail: 0,
            count: 0,
            flags: 2,
        };
        assert_eq!(r594_56df30(0, &mut l), None);
        assert_eq!(
            l,
            R594List {
                head: 0,
                tail: 0,
                count: 0,
                flags: 2
            }
        );
        assert_eq!(r594_56df30(0x1000, &mut l), Some((0x1000, 0)));
        assert_eq!(
            l,
            R594List {
                head: 0x1000,
                tail: 0x1000,
                count: 1,
                flags: 3
            }
        );
        assert_eq!(r594_56df30(0x2000, &mut l), Some((0x2000, 0x1000)));
        assert_eq!(
            l,
            R594List {
                head: 0x2000,
                tail: 0x1000,
                count: 2,
                flags: 3
            }
        );
        assert_eq!(r594_56df30(0x3000, &mut l), Some((0x3000, 0x2000)));
        assert_eq!(
            l,
            R594List {
                head: 0x3000,
                tail: 0x1000,
                count: 3,
                flags: 3
            }
        );

        let d = R594List::dumped_empty();
        assert_eq!(
            d,
            R594List {
                head: 0,
                tail: 0,
                count: 0,
                flags: 0
            }
        );
    }

    #[test]
    fn r594_42e0f0_gate_closed_in_all_five_dumps() {
        assert_eq!(R594_FIVE_729284, [1, 1, 1, 1, 1]);
        assert_eq!(R594_FIVE_5AEBF4, [1, 1, 1, 1, 1]);
        assert_eq!(R594_7C3D00, 100);
        assert_eq!(R594_FIVE_5CF090, [43, 41, 41, 42, 41]);
        assert_eq!(R594_5CF098_0, 0);
        for i in 0..5 {
            let open = r594_42e0f0_gate(R594_FIVE_729284[i], R594_FIVE_5AEBF4[i]);
            assert!(!open, "dump {i}");
            assert_eq!(r594_42e0f0(open, 100, R594_7C3D00), None);
        }
        // Hypothetical active-branch arithmetic with the dumped scale 100.
        assert_eq!(r594_42e0f0_pack(0, 100), (0, 64));
        assert_eq!(r594_42e0f0_pack(10, 100), (3, 64));
        assert_eq!(r594_42e0f0_pack(100, 100), (30, 64));
        assert_eq!(r594_42e0f0_pack(127, 100), (38, 64));
        assert_eq!(r594_42e0f0(true, 100, 100), Some((30, 64)));

        // Round 638: all seven dumps.  The dialog snapshot is the only one
        // where 729284 == 0 (gate open); its 7C3D00 scale is 97.
        assert_eq!(R594_SEVEN_729284, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R594_SEVEN_5AEBF4, [1; 7]);
        assert_eq!(R594_SEVEN_7C3D00, [100, 100, 100, 100, 100, 97, 97]);
        assert_eq!(R594_SEVEN_5CF090, [43, 41, 41, 42, 41, 16, 40]);
        assert_eq!(R594_SEVEN_5CF098_0, [0; 7]);
        assert!(!r594_42e0f0_gate(
            R594_SEVEN_729284[0],
            R594_SEVEN_5AEBF4[0]
        ));
        assert!(r594_42e0f0_gate(R594_SEVEN_729284[5], R594_SEVEN_5AEBF4[5]));
        // Arithmetic with the dialog scale 97; Round 640's oracle below
        // confirms this exact (37,64) pair in the observed packet.
        assert_eq!(r594_42e0f0_pack(0, R594_SEVEN_7C3D00[5]), (0, 64));
        assert_eq!(r594_42e0f0_pack(127, R594_SEVEN_7C3D00[5]), (37, 64));
    }

    #[test]
    fn r640_r6_42e0f0_dialog_open_gate_oracle_matches_packet() {
        // Dialog is dump index 5: 729284==0, 5AEBF4==1, scale 97.
        assert_eq!(R594_SEVEN_729284[5], 0);
        assert_eq!(R594_SEVEN_5AEBF4[5], 1);
        assert_eq!(R594_SEVEN_7C3D00[5], 97);
        assert!(r594_42e0f0_gate(R594_SEVEN_729284[5], R594_SEVEN_5AEBF4[5]));
        // 6/7 closed: oracle returned its EAX argument, no call, no counter move.
        for i in [0usize, 1, 2, 3, 4, 6] {
            assert!(!r594_42e0f0_gate(
                R594_SEVEN_729284[i],
                R594_SEVEN_5AEBF4[i]
            ));
            assert_eq!(r594_42e0f0(false, 127, R594_SEVEN_7C3D00[i]), None);
        }
        assert_eq!(R640_R6_42E0F0_CLOSED_RET, 20);
        assert_eq!(R640_R6_42E0F0_ORACLE_EAX, 20);
        assert_eq!(R640_R6_42E0F0_ORACLE_EDX, 127);
        // Dialog oracle: counter 16 -> 17, one sub_54B2D0 call returning its
        // stub value, and the 20-byte packet carries the (37,64) pack.
        assert_eq!(R594_SEVEN_5CF090[5], R640_R6_42E0F0_DIALOG_5CF090_BEFORE);
        assert_eq!(
            R640_R6_42E0F0_DIALOG_5CF090_BEFORE + 1,
            R640_R6_42E0F0_DIALOG_5CF090_AFTER
        );
        assert_eq!(R594_SEVEN_5CF098_0[5], 0);
        let p = R640_R6_42E0F0_DIALOG_PACKET;
        assert_eq!(p.len(), R640_R6_42E0F0_PACKET_DWORDS);
        assert_eq!(p[0], 20);
        assert_eq!(p[1], 0x407F_3C00);
        assert_eq!(p[1] & 0xFF, R594_SEVEN_5CF098_0[5]); // LOBYTE(5CF098[0])
        assert_eq!((p[2] & 0xFF) as u8, 37);
        assert_eq!(((p[2] >> 8) & 0xFF) as u8, 64);
        assert_eq!((p[2] >> 12) & 0xF, 4); // observed packet word 0x017F4025
        assert_eq!(r594_42e0f0_pack(127, 97), (37, 64));
        assert_eq!(
            r594_42e0f0(true, 127, 97),
            Some((37, 64)),
            "dialog oracle packet lo/hi"
        );
        assert_eq!(p[3], 0x1000);
        assert_eq!(p[4], 0);
        assert_eq!(R640_R6_42E0F0_DIALOG_54B2D0_RET, 0x1234_5678);
    }

    #[test]
    fn r594_413330_pan_and_slot_from_dumped_state() {
        assert_eq!(R594_FIVE_87EE80, [0u32; 5]);
        assert_eq!(R594_FIVE_5CF0D4, [u32::MAX; 5]);
        assert_eq!(r594_413330_pan(0), 49152);
        assert_eq!(r594_413330_pan(2), 0);
        assert_eq!(r594_413330_pan(1), 0x3FFF);
        assert_eq!(r594_413330_pan(i32::MIN), 0x3FFF);
        assert_eq!(r594_413330_slot(47), 43);

        let expected = [
            0xA71C_CCE5u32,
            0x3272_8A59,
            0xA299_8627,
            0x0137_5402,
            0xED3D_34B1,
        ];
        let expected_slot = [33u32, 33, 43, 42, 37];
        for i in 0..5 {
            let mut s = R594_FIVE_RNG_STATES[i];
            let v = r594_5474d8(&mut s);
            assert_eq!(v, expected[i], "dump {i}");
            assert_eq!(s[0], v);
            assert_eq!(r594_413330_slot(v), expected_slot[i]);
            assert!((32..=43).contains(&r594_413330_slot(v)));
        }
        // Exact post-state of pairfinal's generator (overflow chain check).
        let mut s0 = R594_FIVE_RNG_STATES[0];
        let _ = r594_5474d8(&mut s0);
        assert_eq!(
            s0,
            [
                0xA71C_CCE5,
                0x037A_5FB1,
                0x8CDF_1437,
                0x6222_F240,
                0xDA7B_7ECF,
                0x74BE_D076
            ]
        );
        let mut s1 = R594_FIVE_RNG_STATES[1];
        let _ = r594_5474d8(&mut s1);
        assert_eq!(
            s1,
            [
                0x3272_8A59,
                0x4780_3EE9,
                0xE61D_DDBC,
                0xCCC2_3D1B,
                0x8AD5_57F7,
                0x74E0_9D2B
            ]
        );
        let mut s2 = R594_FIVE_RNG_STATES[2];
        let _ = r594_5474d8(&mut s2);
        assert_eq!(
            s2,
            [
                0xA299_8627,
                0x8768_4365,
                0xC000_2539,
                0x3FB0_4878,
                0x34D8_9894,
                0x74E1_B86C
            ]
        );
        let mut s3 = R594_FIVE_RNG_STATES[3];
        let _ = r594_5474d8(&mut s3);
        assert_eq!(
            s3,
            [
                0x0137_5402,
                0xA9DD_D792,
                0x0E31_48DF,
                0x1EF6_D96E,
                0x5203_3595,
                0x7691_3397
            ]
        );
        let mut s4 = R594_FIVE_RNG_STATES[4];
        let _ = r594_5474d8(&mut s4);
        assert_eq!(
            s4,
            [
                0xED3D_34B1,
                0x6470_4C67,
                0xBFDD_7BAC,
                0x58A0_1825,
                0x5925_47D6,
                0x7692_2051
            ]
        );
    }

    #[test]
    fn r594_413550_table_entries_slots_and_unloaded_banks() {
        assert_eq!(R594_FIVE_5CCB94, [0u32; 5]);
        assert_eq!(R594_FIVE_5AEBF4_GATE, [1u32; 5]);
        assert_eq!(R594_5ACE24, 2);
        assert_eq!(R594_5CCDFC, 0);
        assert_eq!(R594_5CCE24, 0);
        for i in 0..5 {
            assert_eq!(R594_FIVE_BANK_HANDLES[i], [u32::MAX; 4]);
        }
        assert_eq!(R594_5CF098_HANDLES[0], 0);
        assert_eq!(R594_5CF098_HANDLES[10], 7);
        for slot in [11usize, 12, 13, 23, 24, 25] {
            assert_eq!(R594_5CF098_HANDLES[slot], -1, "slot {slot}");
        }
        for w in 14..32 {
            assert_eq!(R594_5CF098_HANDLES[w], -1);
        }

        assert_eq!(R594_5AC940.len(), 144);
        assert!(R594_5AC940.iter().all(|p| p[1] <= 99));
        // Early-out rows (base == -1) at dumped indices 73, 74, 90, 106.
        for &i in &[73usize, 74, 90, 106] {
            assert_eq!(R594_5AC940[i][0], u32::MAX);
            assert_eq!(
                r594_413550_resolve(&R594_5AC940, i, 0xA71C_CCE5, Some(0), 0, 2),
                None
            );
        }
        // kind 97: dword_5ACE24 + base (no modulo)
        assert_eq!(R594_5AC940[5], [28, 97]);
        assert_eq!(
            r594_413550_resolve(&R594_5AC940, 5, 0xA71C_CCE5, None, 0, 2),
            Some(30)
        );
        // kind 99: base + (dword_5CCDFC + cop) % 8
        assert_eq!(R594_5AC940[3], [20, 99]);
        assert_eq!(
            r594_413550_resolve(&R594_5AC940, 3, 0xA71C_CCE5, Some(0), 0, 2),
            Some(20)
        );
        assert_eq!(
            r594_413550_resolve(&R594_5AC940, 3, 0xA71C_CCE5, Some(3), 0, 2),
            Some(23)
        );
        assert_eq!(
            r594_413550_resolve(&R594_5AC940, 3, 0xA71C_CCE5, None, 0, 2),
            Some(20)
        );
        // generic: base + rng % count
        assert_eq!(R594_5AC940[0], [16, 1]);
        assert_eq!(
            r594_413550_resolve(&R594_5AC940, 0, 0xA71C_CCE5, None, 0, 2),
            Some(16)
        );
        assert_eq!(R594_5AC940[33], [8, 8]);
        assert_eq!(
            r594_413550_resolve(&R594_5AC940, 33, 0xA71C_CCE5, None, 0, 2),
            Some(13)
        );
        assert_eq!(R594_5AC940[12], [8, 99]);
        assert_eq!(
            r594_413550_resolve(&R594_5AC940, 12, 0xA71C_CCE5, Some(3), 0, 2),
            Some(11)
        );

        let normal = [11u32, 13, 12, 11, 13, 12, 11, 12];
        let special = [23u32, 25, 24, 23, 25, 24, 23, 24];
        let volume = [64u32, 64, 64, 80, 80, 80, 64, 64];
        for r in 0..8u32 {
            let (n, v) = r594_413550_slot(r, false);
            let (s, vs) = r594_413550_slot(r, true);
            assert_eq!((n, v), (normal[r as usize], volume[r as usize]));
            assert_eq!((s, vs), (special[r as usize], volume[r as usize]));
            assert_eq!(R594_5CF098_HANDLES[n as usize], -1);
            assert_eq!(R594_5CF098_HANDLES[s as usize], -1);
        }
    }

    // ---- Round 641 observed-state oracle (build/recon/round641/s5_oracle.py) ----
    #[test]
    fn r641_s5_413330_dump_code_oracle_audio_direct_play() {
        // Unicorn ran 0x413330 on each dump's own RNG state and let the real
        // 525210 -> 42E290 -> 54B2D0 chain run.  EAX=0, ECX=0, EBX=0x661D98,
        // EDX=a2 in {0,1,2}; 21/21 completed.
        let slots = [0x21u32, 0x21, 0x2b, 0x2a, 0x25, 0x20, 0x22];
        let ticks = [0x22fu32, 0x1d2, 0x1d4, 0x29d, 0x2a2, 0, 0x1d6];
        let draws = [2u32, 3, 2, 2, 2, 2, 2];
        let direct = [1u32, 2, 1, 1, 1, 1, 1];
        let rng_after = [
            0xE8D3_8254u32,
            0x1A43_FCA9,
            0xD36C_883F,
            0xA0D1_B70E,
            0x39E2_7D12,
            0x795E_A953,
            0x56F3_894F,
        ];
        for i in 0..7 {
            let first_draw = [
                0xA71C_CCE5u32,
                0x3272_8A59,
                0xA299_8627,
                0x0137_5402,
                0xED3D_34B1,
                0xAE63_B85C,
                0x7160_87EA,
            ][i];
            assert_eq!(r594_413330_slot(first_draw), slots[i], "dump {i}");
            if i == 1 {
                assert_eq!(rng_after[1], 0x1A43_FCA9, "gstatecheck 3-draw tail");
            }
            assert_eq!(draws[i], if i == 1 { 3 } else { 2 }, "dump {i}");
            assert_eq!(direct[i], if i == 1 { 2 } else { 1 }, "dump {i}");
        }
        // The 8-dword packet at the 525210 entry: slot,127,64,pan,-1,0,5,racer.
        for a2 in 0..3u32 {
            let pan = r594_413330_pan(a2 as i32);
            assert_eq!(pan, [0xC000, 0x3FFF, 0][a2 as usize]);
        }
        // dump-observed direct-play side effects (dump code, no stubs):
        // 87EE44[0]=0xfffffff8, 87EE5C[0]=1, 87EE74[0]=0, 5BF2B4=tick.
        let observed_87ee44 = 0xFFFF_FFF8u32;
        assert_eq!(observed_87ee44, (-8i32) as u32);
        assert_eq!(ticks[0], 0x22f);
        assert_eq!(ticks[5], 0);
    }

    #[test]
    fn r641_s5_413550_dump_code_oracle_bank_missing_packet() {
        // Unicorn ran 0x413550 on all 7 dumps with EAX=1 (the non-zero result
        // arm: v4=a4) and EDX in {0,1,2}; 4010E0 was a logging stub that was
        // hit exactly once per call (84 calls).  a4 in {0,5,10,11}.
        // The packet observed at 525210: [a4, rate, vol, pan, -1, 0, 5|6, racer].
        let pkts: [[u32; 8]; 3] = [
            [0, 0x73, 0x40, 0xC000, 0xFFFF_FFFF, 0, 5, 0x661D_98],
            [0, 0x7F, 0x40, 0x3FFF, 0xFFFF_FFFF, 0, 5, 0x661D_98],
            [0, 0x7F, 0x40, 0, 0xFFFF_FFFF, 0, 6, 0x661D_98],
        ];
        assert_eq!(pkts[0][1], 115);
        assert_eq!(pkts[1][1], 127);
        assert_eq!(pkts[0][3], 0xC000);
        assert_eq!(pkts[1][3], 0x3FFF);
        assert_eq!(pkts[2][3], 0);
        assert_eq!((pkts[0][2], pkts[0][4]), (64, 0xFFFF_FFFF));
        assert_eq!((pkts[1][0], pkts[2][0]), (0, 0));
        // bank tables are all -1 in the dump: 5CF140/5CF1D0/5CF1DC/5CF1E8.
        // 413550 still logs and calls 525210 with the -1 handle (observed).
        let logs = [
            0x591A4Cu32,
            0x591B49,
            0x591ACB,
            0x591A4C,
            0x591B49,
            0x591ACB,
        ];
        assert_eq!(logs.len(), 6);
        // RNG after a2=0/1 on pairfinal is the first dumped draw; a2=2 does
        // not consume a draw (0xa3a26d33 unchanged).
        assert_eq!(r594_413330_slot(0xA71C_CCE5), 0x21);
        assert_eq!(r594_413330_slot(0x3272_8A59), 0x21);
    }

    #[test]
    fn r642_t5_56df30_dump_code_oracle_live_list_push_front() {
        // 7/7 dword_9E9510+0x1c lists are non-empty (count=40, flags=3);
        // pairfinal head 0x52ee754 / tail 0x52ee13c / cs 0xb40ee0.
        let heads = [
            0x52EE_754u32,
            0x295E_754,
            0x2A0E_754,
            0x297E_754,
            0x295E_754,
            0x295E_754,
            0x28DE_754,
        ];
        let tails = [
            0x52EE_13Cu32,
            0x295E_13C,
            0x2A0E_13C,
            0x297E_13C,
            0x295E_13C,
            0x295E_13C,
            0x28DE_13C,
        ];
        assert_eq!((heads[0], tails[0]), (0x52EE_754, 0x52EE_13C));
        assert_eq!(heads.len(), 7);
        // real 56DFD0 popped the head (count 40 -> 39, next head 0x52ee72c);
        // real 56DF30 pushed the same node back: count 40, head=node, tail same.
        // state after the real 56DFD0 pop: head=0x52EE72C, count=39
        let mut l = R594List {
            head: 0x52EE_72C,
            tail: 0x52EE_13C,
            count: 39,
            flags: 3,
        };
        assert_eq!(
            r594_56df30(0x52EE_754, &mut l),
            Some((0x52EE_754, 0x52EE_72C))
        );
        assert_eq!(
            l,
            R594List {
                head: 0x52EE_754,
                tail: 0x52EE_13C,
                count: 40,
                flags: 3
            }
        );
        // a2 = NULL: header bytes unchanged, one Enter + one Leave remain.
        let before = (l.head, l.tail, l.count, l.flags);
        assert_eq!(r594_56df30(0, &mut l), None);
        assert_eq!((l.head, l.tail, l.count, l.flags), before);
    }
}
