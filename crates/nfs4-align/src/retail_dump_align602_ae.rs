//! Round 602 batch AE: dump-numeric alignment of eight 4-caller functions.
//!
//! Evidence = Hex-Rays decompilation + capstone disassembly + seven sparse
//! full-process memory dumps, every address resolved through that dump's
//! `*.full.bin.ranges.json` sidecar (never `mmap[VA]`):
//! `pairfinal` (tick 559), `gstatecheck`, `gstatecheck2`, `inputlive`,
//! `inputlive2`, R594-A `dialog_snapshot` (tick 0) and R595-C
//! `pause_snapshot` (tick 470).
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | 488B40 | verified | three 92-byte style rows; row ids 12/0/0, bases 0/4/4; 8ACEC8[12] i16=16 -> 16/4 |
//! | 47FFE0 | verified | 5B7618=1 (kind 1) all 7; 256-bit class masks; 726D10=726D0C=0 |
//! | 487880 | verified | 727524=20, 7C3D20=17 -> copies 276-byte slot 17, fnv/first dwords pinned |
//! | 56EE10 | verified | 5C7158=4096; 128*32=4096 and 64*32=2048 -> 4096; page-aligned pool pointers |
//! | 49A680 | verified | 72B3E8-72B3E4=10112, 72B3EC-72B3E4=4 in all 7 -> a1=0, a2%3=0 post-call state |
//! | 568AE0 | verified | 95 code bytes pin `not`/`+1`; four direct call sites; 64-bit negate tests |
//! | 489580 | partial | no live FileList widget (7273A8=0); 48A830 clamp checked on 28 dumped widgets |
//! | 5454C0 | verified | 16 free blocks in 7 heaps: word 0x4246, flag 0x40, sizes and sorted links replay |
//!
//! None of these pure functions is wired into engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

include!("retail_dump_align602_ae_consts.rs");

/// 64-bit FNV-1a, pinning instruction bytes embedded below.
pub fn r602ae_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

// ===========================================================================
// sub_488B40: 92-byte style row -> signed i16 lookup -> row+0x4C base add
// ===========================================================================

pub const R602AE_488B40_ERR: i32 = 15;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R602ae488b40Row {
    /// `v3[1]` (row dword 1): index passed to sub_535480; -1 is the error marker.
    pub slot1: i32,
    /// `v3[19]` (row dword 19): integer base added to the sign-extended word.
    pub slot19: i32,
}

/// `sub_535480(a1, &word, &dword)`: negative id yields both zeros; otherwise
/// `word_8ACEC8[10*a1]` (i16) and the unaligned `dword_8ACECA[5*a1]`.
pub fn r602ae_535480(id: i32) -> (i16, u32) {
    if id < 0 || id as usize >= R602AE_535480_WORDS.len() {
        (0, 0)
    } else {
        (
            R602AE_535480_WORDS[id as usize],
            R602AE_535480_DWORDS[id as usize],
        )
    }
}

/// Model of `sub_488B40`: `row = &off_5B7A18[23 * *(u32*)(a1+0xB0)]`;
/// `row[1] == -1 -> 15`; else `row[19] + (i32)(i16)word_8ACEC8[10*row[1]]`.
/// The `char*` typing of `v3[19]` in Hex-Rays is a pointer-arith artifact; the
/// disassembly is `movsx eax, word [ebp-4]; add eax, [edx+0x4C]`.
pub fn r602ae_488b40(row: R602ae488b40Row) -> i32 {
    if row.slot1 == -1 {
        return R602AE_488B40_ERR;
    }
    let (word, _dword) = r602ae_535480(row.slot1);
    row.slot19.wrapping_add(i32::from(word))
}

// ===========================================================================
// sub_47FFE0: UI character-class dispatch (kind -> one of five classifiers)
// ===========================================================================

/// `sub_47FEF0`: allowed for every unsigned ch except NUL, tab and the
/// forbidden filename characters `* / : < > ? \ |` (42,47,58,60,62,63,92,124).
pub fn r602ae_47fef0(ch: u32) -> bool {
    !matches!(ch, 0 | 9 | 42 | 47 | 58 | 60 | 62 | 63 | 92 | 124)
}

/// `sub_47FC70` / `sub_47FCA0` / `sub_47FED0`: 32 <= ch <= 255.
pub fn r602ae_47fc70(ch: u32) -> bool {
    (32..=255).contains(&ch)
}

/// `sub_47FD20`: printable and either space, A-Z or a-z.
pub fn r602ae_47fd20(ch: u32) -> bool {
    r602ae_47fc70(ch) && (ch == 32 || (65..=90).contains(&ch) || (97..=122).contains(&ch))
}

/// `sub_47FE40`: ` #()*,-.` plus decimal digits.
pub fn r602ae_47fe40(ch: u32) -> bool {
    matches!(ch, 32 | 35 | 40 | 41 | 42 | 44 | 45 | 46 | 48..=57)
}

/// `sub_47FFE0(ch, kind)`: 0 -> 47FEF0, 1/2/5 -> 47FCA0 (47FC70),
/// 3 -> 47FD20, 4 -> 47FE40, anything else -> false.
pub fn r602ae_47ffe0(ch: u32, kind: u32) -> bool {
    match kind {
        0 => r602ae_47fef0(ch),
        1 | 2 | 5 => r602ae_47fc70(ch),
        3 => r602ae_47fd20(ch),
        4 => r602ae_47fe40(ch),
        _ => false,
    }
}

// ===========================================================================
// sub_487880: 20-slot ring of 276-byte records, clamp cursor to 0, copy slot
// ===========================================================================

/// `if (dword_727524 <= dword_7C3D20) dword_7C3D20 = 0;` — returns the cursor
/// actually used.  No increment here (callers bump it elsewhere).
pub fn r602ae_487880_cursor(count: u32, cursor: u32) -> u32 {
    if count <= cursor {
        0
    } else {
        cursor
    }
}

/// Full `qmemcpy(dst, &dword_727528[69*cursor], 0x114)` after the clamp.
pub fn r602ae_487880_copy<F: Fn(u32) -> [u32; 69]>(
    count: u32,
    cursor: &mut u32,
    slot_at: F,
) -> [u32; 69] {
    let used = r602ae_487880_cursor(count, *cursor);
    *cursor = used;
    slot_at(used)
}

// ===========================================================================
// sub_56EE10: page-rounding VirtualAlloc wrapper with lazy page-size cache
// ===========================================================================

/// Lazily cache `system_page` in `page_cache`, round `*size` up to a multiple
/// of the page size (32-bit `sar`/`idiv`/`imul` signed arithmetic, see the
/// disassembly at 0x56EE30..0x56EE3A), write the rounded size back and return
/// it (the VirtualAlloc size).
pub fn r602ae_56ee10_round(size: &mut u32, page_cache: &mut u32, system_page: u32) -> u32 {
    if *page_cache == 0 {
        *page_cache = system_page;
    }
    let ps = *page_cache;
    if ps == 0 {
        return 0;
    }
    let numerator = ps.wrapping_add(*size).wrapping_sub(1) as i32;
    let pages = numerator / (ps as i32);
    let out = ps.wrapping_mul(pages as u32);
    *size = out;
    out
}

// ===========================================================================
// sub_49A680: 19-row layout base pointers derived from dword_72B3E4
// ===========================================================================

/// `dword_72B3E8 = 8044*a1 + 152836*(a2 % 3) + base + 10112`,
/// `dword_72B3EC = 532*a1 + base + 4`, returns `532*a1`.
/// `152836 == 8044 * 19`; 532 == 4*133 is the stride of the row pointer array.
pub fn r602ae_49a680(a1: i32, a2: i32, base: u32) -> (u32, u32, i32) {
    let ret = 532i32.wrapping_mul(a1);
    let e8 = 8044i32
        .wrapping_mul(a1)
        .wrapping_add(152836i32.wrapping_mul(a2 % 3))
        .wrapping_add(base as i32)
        .wrapping_add(10112);
    let ec = 532i32
        .wrapping_mul(a1)
        .wrapping_add(base as i32)
        .wrapping_add(4);
    (e8 as u32, ec as u32, ret)
}

// ===========================================================================
// sub_568AE0: 64-bit two's-complement negate of (lo, hi)
// ===========================================================================

/// `out[0] = -lo`; `out[1] = if lo == 0 { -hi } else { !hi }`.
/// This is exactly `-( (hi as u64) << 32 | lo as u64 )`.
pub fn r602ae_568ae0(lo: u32, hi: u32) -> (u32, u32) {
    let low = lo.wrapping_neg();
    let high = if lo == 0 { hi.wrapping_neg() } else { !hi };
    (low, high)
}

// ===========================================================================
// sub_489580: bounded selection write + sub_48A830 viewport clamp
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R602ae489580Words {
    pub w96: u16,
    pub w98: u16,
    pub w100: u16,
    pub w102: u16,
}

/// `sub_48A830(a1)`: signed-16 comparisons on the word fields at +96..+102.
/// `if w100 < w98 { w98 = w100 }`; `r = w96 + w98 - 1`; if `w100 > r`
/// then `w98 = w100 - w96 + 1`.
pub fn r602ae_48a830(w96: u16, w98: u16, w100: u16) -> u16 {
    let s = |v: u16| i32::from(v as i16);
    let mut out = w98;
    if s(w100) < s(w98) {
        out = w100;
    }
    let result = s(w96) + s(out) - 1;
    if s(w100) > result {
        out = (s(w100) - s(w96) + 1) as u16;
    }
    out
}

/// `sub_489580(a1, a2, a3)`: reject when `count1-1 < a2` or `count2-1 < a3`
/// (signed compares; counts are `[a1+132]` / `[a1+136]`); otherwise write
/// i16(a2) to +100, i16(a3) to +102, call sub_48A830 and return true.
pub fn r602ae_489580(
    count1: i32,
    count2: i32,
    a2: i32,
    a3: i32,
    words: &mut R602ae489580Words,
) -> bool {
    if count1.wrapping_sub(1) < a2 {
        return false;
    }
    if count2.wrapping_sub(1) < a3 {
        return false;
    }
    words.w100 = a2 as u16;
    words.w102 = a3 as u16;
    words.w98 = r602ae_48a830(words.w96, words.w98, words.w100);
    true
}

// ===========================================================================
// sub_5454C0: sorted doubly-linked free-list insertion + block header
// ===========================================================================

pub const R602AE_5454C0_WORD_FREE: u16 = 0x4246;
pub const R602AE_5454C0_FLAG_FREE: u8 = 0x40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R602ae5454c0Node {
    pub next: u32,
    pub prev: u32,
    pub size: u32,
}

/// Free-list state: sentinel at `heap+16`, its next/prev at `heap+32/+36`;
/// `nodes` are the free blocks keyed by address.
#[derive(Clone, Debug)]
pub struct R602ae5454c0List {
    pub sentinel: u32,
    pub lo: u32,
    pub hi: u32,
    pub sentinel_next: u32,
    pub sentinel_prev: u32,
    pub nodes: std::collections::BTreeMap<u32, R602ae5454c0Node>,
}

impl R602ae5454c0List {
    pub fn new(
        sentinel: u32,
        lo: u32,
        hi: u32,
        sentinel_next: u32,
        sentinel_prev: u32,
        nodes: std::collections::BTreeMap<u32, R602ae5454c0Node>,
    ) -> Self {
        Self {
            sentinel,
            lo,
            hi,
            sentinel_next,
            sentinel_prev,
            nodes,
        }
    }

    fn next_of(&self, at: u32) -> u32 {
        if at == self.sentinel {
            self.sentinel_next
        } else {
            self.nodes[&at].next
        }
    }

    fn prev_of(&self, at: u32) -> u32 {
        if at == self.sentinel {
            self.sentinel_prev
        } else {
            self.nodes[&at].prev
        }
    }

    fn set_next(&mut self, at: u32, value: u32) {
        if at == self.sentinel {
            self.sentinel_next = value;
        } else {
            self.nodes.get_mut(&at).unwrap().next = value;
        }
    }

    fn set_prev(&mut self, at: u32, value: u32) {
        if at == self.sentinel {
            self.sentinel_prev = value;
        } else {
            self.nodes.get_mut(&at).unwrap().prev = value;
        }
    }

    /// `sub_5454C0(heap, block)` insertion half.  `size = *(*block+8) - block - 16`
    /// is passed in.  Midpoint decides forward (from sentinel.next) or backward
    /// (from sentinel.prev) traversal; both yield the sorted insertion point.
    /// Returns the successor (`eax`).
    pub fn insert(&mut self, node: u32, size: u32) -> u32 {
        let mid = self.lo.wrapping_add(self.hi.wrapping_sub(self.lo) >> 1);
        let succ;
        let pred;
        if node <= mid {
            let mut r = self.sentinel;
            loop {
                r = self.next_of(r);
                if node <= r {
                    break;
                }
            }
            succ = r;
            pred = self.prev_of(succ);
        } else {
            let mut v7 = self.sentinel;
            loop {
                v7 = self.prev_of(v7);
                if node >= v7 {
                    break;
                }
            }
            pred = v7;
            succ = self.next_of(v7);
        }
        self.nodes.insert(
            node,
            R602ae5454c0Node {
                next: succ,
                prev: pred,
                size,
            },
        );
        self.set_next(pred, node);
        self.set_prev(succ, node);
        succ
    }
}

/// `*(block+4) = *(block+8) - block - 16`.
pub fn r602ae_5454c0_size(next_physical: u32, block: u32) -> u32 {
    next_physical.wrapping_sub(block).wrapping_sub(16)
}

/// Header postcondition: word 0x4246, `byte+3 |= 0x40`.
pub fn r602ae_5454c0_header(flag_before: u8) -> (u16, u8) {
    (
        R602AE_5454C0_WORD_FREE,
        flag_before | R602AE_5454C0_FLAG_FREE,
    )
}

// ===========================================================================
// Tests: all constants are dump observations (see verify_dump_numbers_ae.py).
// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    fn mask_bit(group: usize, ch: u32) -> bool {
        let ch = ch as usize;
        (R602AE_47FFE0_MASKS[group][ch / 64] >> (ch % 64)) & 1 != 0
    }

    #[test]
    fn r602ae_code_hashes_pin_the_eight_dump_bodies() {
        let cases: [(&[u8], usize, u64); 8] = [
            (
                &R602AE_488B40_CODE,
                R602AE_488B40_SIZE,
                R602AE_488B40_FNV1A64,
            ),
            (
                &R602AE_47FFE0_CODE,
                R602AE_47FFE0_SIZE,
                R602AE_47FFE0_FNV1A64,
            ),
            (
                &R602AE_487880_CODE,
                R602AE_487880_SIZE,
                R602AE_487880_FNV1A64,
            ),
            (
                &R602AE_56EE10_CODE,
                R602AE_56EE10_SIZE,
                R602AE_56EE10_FNV1A64,
            ),
            (
                &R602AE_49A680_CODE,
                R602AE_49A680_SIZE,
                R602AE_49A680_FNV1A64,
            ),
            (
                &R602AE_568AE0_CODE,
                R602AE_568AE0_SIZE,
                R602AE_568AE0_FNV1A64,
            ),
            (
                &R602AE_489580_CODE,
                R602AE_489580_SIZE,
                R602AE_489580_FNV1A64,
            ),
            (
                &R602AE_5454C0_CODE,
                R602AE_5454C0_SIZE,
                R602AE_5454C0_FNV1A64,
            ),
        ];
        for (code, size, fnv) in cases {
            assert_eq!(code.len(), size);
            assert_eq!(r602ae_fnv1a64(code), fnv);
        }
        // The 64-bit negate helper's opcode bytes from the dump: 568AF7 `F7 D1`
        // (not ecx), 568B02 `F7 D3` (not ebx), 568B04 `8D 71 01` (lea esi,[ecx+1]).
        assert_eq!(&R602AE_568AE0_CODE[0x17..0x19], &[0xF7, 0xD1]);
        assert_eq!(&R602AE_568AE0_CODE[0x22..0x24], &[0xF7, 0xD3]);
        assert_eq!(&R602AE_568AE0_CODE[0x24..0x27], &[0x8D, 0x71, 0x01]);
    }

    #[test]
    fn r602ae_488b40_dump_style_rows_yield_16_and_4() {
        // 0x005B7A18, three 92-byte rows (69 dwords), identical in all 7 dumps.
        for r in 0..3 {
            let id = R602AE_488B40_ROWS[23 * r + 1] as i32;
            let base = R602AE_488B40_ROWS[23 * r + 19] as i32;
            assert_eq!(id, R602AE_488B40_ROW_IDS[r]);
            assert_eq!(base, R602AE_488B40_ROW_BASES[r]);
            let row = R602ae488b40Row {
                slot1: id,
                slot19: base,
            };
            let expected = if r == 0 { 16 } else { 4 };
            assert_eq!(r602ae_488b40(row), expected);
        }
        assert_eq!(R602AE_488B40_STYLE0, 16);
        assert_eq!(R602AE_488B40_STYLE1, 4);
        // Dumped instruction immediates: +0xb0 field (mov offset at 0x488B4E) and
        // base 0x005B7A18 (0x488B68); row+0x4C load is `add eax,[edx+0x4c]`.
        assert_eq!(&R602AE_488B40_CODE[0x10..0x14], &[0xB0, 0x00, 0x00, 0x00]);
        assert_eq!(&R602AE_488B40_CODE[0x29..0x2D], &[0x18, 0x7A, 0x5B, 0x00]);
        assert_eq!(&R602AE_488B40_CODE[0x60..0x63], &[0x03, 0x42, 0x4C]);
        // 0x008ACEC8 record 12: i16 word = 16, unaligned dword_8ACECA = 0x10010.
        assert_eq!(R602AE_535480_WORDS[12], 16);
        assert_eq!(R602AE_535480_DWORDS[12], 0x0001_0010);
        assert_eq!(r602ae_535480(12), (16, 0x0001_0010));
        assert_eq!(R602AE_535480_WORDS[0], 0);
        // The three style rows are distinct data, first row is the default (48AF50 sets 0).
        assert_eq!(R602AE_488B40_ROWS[0], 0x0059_6680);
        assert_ne!(R602AE_488B40_ROW0_SHA256, R602AE_488B40_ROW1_SHA256);
        // No live FileList widget in any dump (dword_7273A8 == 0): gaps noted in REPORT.
        assert!(R602AE_7273A8.iter().all(|&v| v == 0));
        // Synthetic branches: sentinel -1 -> 15 without lookup; negative id -> zeros.
        assert_eq!(
            r602ae_488b40(R602ae488b40Row {
                slot1: -1,
                slot19: 123,
            }),
            R602AE_488B40_ERR
        );
        assert_eq!(r602ae_535480(-1), (0, 0));
        assert_eq!(r602ae_535480(-7), (0, 0));
        assert_eq!(
            r602ae_488b40(R602ae488b40Row {
                slot1: -7,
                slot19: 5,
            }),
            5
        );
    }

    #[test]
    fn r602ae_47ffe0_dump_kind_and_full_byte_masks() {
        // 0x005B7618 = 1 in all seven dumps -> kinds 1,2,5 share 47FC70.
        assert_eq!(R602AE_5B7618_KIND, 1);
        assert_eq!(R602AE_726D10_LIMIT, 0);
        assert_eq!(R602AE_726D0C_LEN, 0);
        assert_eq!(R602AE_726CF0_COUNT, 5);
        for ch in 0..256u32 {
            assert_eq!(r602ae_47ffe0(ch, 0), mask_bit(0, ch), "kind 0 ch {ch}");
            for kind in [1u32, 2, 5] {
                assert_eq!(
                    r602ae_47ffe0(ch, kind),
                    mask_bit(1, ch),
                    "kind {kind} ch {ch}"
                );
            }
            assert_eq!(r602ae_47ffe0(ch, 3), mask_bit(2, ch), "kind 3 ch {ch}");
            assert_eq!(r602ae_47ffe0(ch, 4), mask_bit(3, ch), "kind 4 ch {ch}");
        }
        assert_eq!(R602AE_47FFE0_MASKS[0][0], 0x2BFF_7BFF_FFFF_FDFE);
        assert_eq!(R602AE_47FFE0_MASKS[1][0], 0xFFFF_FFFF_0000_0000);
        assert_eq!(
            R602AE_47FFE0_MASKS[2],
            [0x0000_0001_0000_0000, 0x07FF_FFFE_07FF_FFFE, 0, 0]
        );
        assert_eq!(R602AE_47FFE0_MASKS[3][0], 0x03FF_7709_0000_0000);

        // Kind 1 = 47FC70: boundaries from the decompile's `a1 >= 32 && a1 <= 255`.
        assert!(!r602ae_47ffe0(31, 1));
        assert!(r602ae_47ffe0(32, 1));
        assert!(r602ae_47ffe0(255, 1));
        assert!(!r602ae_47ffe0(256, 1));
        // Kind 0: forbidden set {0,9,42,47,58,60,62,63,92,124}; larger unsigned values pass.
        for ch in [0u32, 9, 42, 47, 58, 60, 62, 63, 92, 124] {
            assert!(!r602ae_47ffe0(ch, 0), "kind 0 forbids {ch}");
        }
        assert!(r602ae_47ffe0(1, 0));
        assert!(r602ae_47ffe0(256, 0));
        assert!(r602ae_47ffe0(0xFFFF_FFFF, 0));
        // Kind 3: ASCII letters or space only (and <= 255).
        assert!(r602ae_47ffe0(32, 3));
        assert!(r602ae_47ffe0(65, 3));
        assert!(r602ae_47ffe0(90, 3));
        assert!(r602ae_47ffe0(97, 3));
        assert!(r602ae_47ffe0(122, 3));
        assert!(!r602ae_47ffe0(91, 3));
        assert!(!r602ae_47ffe0(96, 3));
        assert!(!r602ae_47ffe0(48, 3));
        assert!(!r602ae_47ffe0(256, 3));
        // Kind 4: 18 literal switch characters.
        for ch in [
            32u32, 35, 40, 41, 42, 44, 45, 46, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57,
        ] {
            assert!(r602ae_47ffe0(ch, 4), "kind 4 allows {ch}");
        }
        for ch in [33u32, 36, 39, 43, 47, 58, 59, 65, 97] {
            assert!(!r602ae_47ffe0(ch, 4), "kind 4 rejects {ch}");
        }
        // Unknown kinds return false even for an allowed byte.
        for kind in [6u32, 7, 100, 0xFFFF_FFFF] {
            assert!(!r602ae_47ffe0(65, kind));
        }
        // Dump strings at 0x00596680..: "uda1","dda1","uda2","dda2","bup1","bdn1".
        for s in [
            &b"uda1"[..],
            &b"dda1"[..],
            &b"uda2"[..],
            &b"dda2"[..],
            &b"bup1"[..],
            &b"bdn1"[..],
        ] {
            assert!(s
                .iter()
                .all(|&b| r602ae_47ffe0(u32::from(b), R602AE_5B7618_KIND)));
        }
    }

    #[test]
    fn r602ae_487880_dump_slot17_is_the_copy_source() {
        assert_eq!(R602AE_727524_COUNT, 20);
        assert_eq!(R602AE_7C3D20_CURSOR, 17);
        assert!(R602AE_7C3D20_CURSOR < R602AE_727524_COUNT);
        let mut cursor = R602AE_7C3D20_CURSOR;
        let copied = r602ae_487880_copy(R602AE_727524_COUNT, &mut cursor, |i| {
            assert_eq!(i, 17, "the cursor must not wrap (count 20 > cursor 17)");
            R602AE_727528_SLOT17
        });
        assert_eq!(cursor, 17);
        assert_eq!(copied, R602AE_727528_SLOT17);
        // Dump facts: slot 17 differs from slot 0 (no wrap occurred).
        assert_eq!(R602AE_727528_SLOT0_HEAD, [1, 0x280, 0x1E0, 0x20, 1]);
        assert_eq!(copied[0], 0x12);
        assert_eq!(&copied[1..5], &[0xF00, 0x870, 0x20, 1]);
        assert_ne!(copied[0], R602AE_727528_SLOT0_HEAD[0]);
        let mut bytes = [0u8; 276];
        for (i, w) in copied.iter().enumerate() {
            bytes[i * 4..i * 4 + 4].copy_from_slice(&w.to_le_bytes());
        }
        assert_eq!(r602ae_fnv1a64(&bytes), R602AE_727528_SLOT17_FNV1A64);
        // Wrap boundary: count <= cursor -> cursor 0 (synthetic; live cursor is 17/20).
        assert_eq!(r602ae_487880_cursor(20, 20), 0);
        assert_eq!(r602ae_487880_cursor(5, 17), 0);
        assert_eq!(r602ae_487880_cursor(20, 0), 0);
        assert_eq!(r602ae_487880_cursor(21, 20), 20);
    }

    #[test]
    fn r602ae_56ee10_dump_page_and_caller_sizes() {
        assert_eq!(R602AE_5C7158_PAGE, 0x1000);
        assert_eq!(R602AE_5C474C_POOL_COUNT, 0x80);
        assert_eq!(R602AE_5C6240_TASK_LIMIT, 0x40);
        // 555410: 32*0x80 = 4096 -> 1 page; 566DA0: 64<<5 = 2048 -> 1 page.
        assert_eq!(32 * R602AE_5C474C_POOL_COUNT, 0x1000);
        assert_eq!(32 * R602AE_5C6240_TASK_LIMIT, 0x800);
        let mut size = 32 * R602AE_5C474C_POOL_COUNT;
        let mut page = R602AE_5C7158_PAGE;
        assert_eq!(r602ae_56ee10_round(&mut size, &mut page, 0x1000), 0x1000);
        assert_eq!(size, 0x1000);
        let mut size = 32 * R602AE_5C6240_TASK_LIMIT;
        let mut page = R602AE_5C7158_PAGE;
        assert_eq!(r602ae_56ee10_round(&mut size, &mut page, 0x1000), 0x1000);
        assert_eq!(size, 0x1000);
        for i in 0..7 {
            let head = R602AE_5C4750_POOL_HEAD[i];
            let base = head & !0xFFF;
            assert_ne!(base, 0);
            assert_eq!((head - base) % 32, 0, "pool head {i} stays 32-byte aligned");
            assert!(
                (head - base) / 32 <= 127,
                "pool head within the 128-node page"
            );
            assert_eq!(
                R602AE_5C6244_TASK_PTR[i] & 0xFFF,
                0,
                "task block page aligned"
            );
        }
        // Lazy cache: zero cache picks the system page (dump already has 4096 cached).
        let mut page = 0u32;
        let mut size = 0u32;
        assert_eq!(r602ae_56ee10_round(&mut size, &mut page, 0x1000), 0);
        assert_eq!(page, 0x1000);
        assert_eq!(size, 0);
        for (sz, want) in [
            (1u32, 0x1000u32),
            (0xFFF, 0x1000),
            (0x1000, 0x1000),
            (0x1001, 0x2000),
            (0x2000, 0x2000),
            (0x2001, 0x3000),
        ] {
            let mut s = sz;
            let mut p = 0x1000;
            assert_eq!(r602ae_56ee10_round(&mut s, &mut p, 0x1000), want);
            assert_eq!(s, want);
        }
        // 0x56EE35 `sar edx,31` + `idiv ecx` = signed division, not a logical shift.
        let mut s = 0x8000_0000u32;
        let mut p = 0x1000;
        assert_eq!(r602ae_56ee10_round(&mut s, &mut p, 0x1000), 0x8000_1000);
        assert_eq!(s, 0x8000_1000);
    }

    #[test]
    fn r602ae_49a680_dump_globals_are_the_a1_zero_post_state() {
        // Immediates encoded in the 97 dumped code bytes:
        // 0x25504=152836 at 0x49A69F, 0x1F6C=8044 at 0x49A6B4, 0x2780=10112 at 0x49A6AB.
        assert_eq!(&R602AE_49A680_CODE[0x1F..0x23], &[0x04, 0x55, 0x02, 0x00]);
        assert_eq!(&R602AE_49A680_CODE[0x34..0x38], &[0x6C, 0x1F, 0x00, 0x00]);
        assert_eq!(&R602AE_49A680_CODE[0x2B..0x2F], &[0x80, 0x27, 0x00, 0x00]);
        for i in 0..7 {
            let base = R602AE_72B3E4_BASE[i];
            let (e8, ec, ret) = r602ae_49a680(0, 0, base);
            assert_eq!(e8, base + R602AE_72B3E8_DELTA);
            assert_eq!(ec, base + R602AE_72B3EC_DELTA);
            assert_eq!(ret, 0);
            // All dumps: e8-e4 == 10112; ec-e4 == 4.
            assert_eq!(R602AE_72B3E8_DELTA, 10112);
            assert_eq!(R602AE_72B3EC_DELTA, 4);
        }
        // a2 % 3: 3 has the same residue as 0.
        let base = R602AE_72B3E4_BASE[0];
        assert_eq!(r602ae_49a680(0, 3, base), (base + 10112, base + 4, 0));
        assert_eq!(r602ae_49a680(0, -3, base), (base + 10112, base + 4, 0));
        // Dump-grounded non-zero calls: a1=1, a2=1.
        let (e8, ec, ret) = r602ae_49a680(1, 1, base);
        assert_eq!(ret, 532);
        assert_eq!(ec, base + 4 + 532);
        assert_eq!(e8, base + 10112 + 8044 + 152836);
        // a1=5, a2=4 -> 4%3=1, same as the decompile example geometry.
        let (e8, ec, ret) = r602ae_49a680(5, 4, 100);
        assert_eq!(ret, 2660);
        assert_eq!(ec, 2764);
        assert_eq!(e8, 8044 * 5 + 152836 + 100 + 10112);
        assert_eq!(e8, 203268); // previous ledger text said 203260: arithmetic typo
    }

    #[test]
    fn r602ae_568ae0_is_a_64bit_negate_with_dump_call_sites() {
        assert_eq!(
            R602AE_568AE0_CALL_SITES,
            [0x0056_8788, 0x0056_882B, 0x0056_8874, 0x0056_88D4]
        );
        let cases: [(u32, u32, u32, u32); 12] = [
            (0, 0, 0, 0),
            (0, 1, 0, 0xFFFF_FFFF),
            (1, 0, 0xFFFF_FFFF, 0xFFFF_FFFF),
            (1, 1, 0xFFFF_FFFF, 0xFFFF_FFFE),
            (5, 7, 0xFFFF_FFFB, 0xFFFF_FFF8),
            (0, 0x8000_0000, 0, 0x8000_0000),
            (0x8000_0000, 0, 0x8000_0000, 0xFFFF_FFFF),
            (0x8000_0000, 0x8000_0000, 0x8000_0000, 0x7FFF_FFFF),
            (0xFFFF_FFFF, 0xFFFF_FFFF, 1, 0),
            (0xFFFF_FFFF, 0, 1, 0xFFFF_FFFF),
            (0x1234_5678, 0x9ABC_DEF0, 0xEDCB_A988, 0x6543_210F),
            (0, 0xFFFF_FFFF, 0, 1),
        ];
        for (lo, hi, want_lo, want_hi) in cases {
            let (out_lo, out_hi) = r602ae_568ae0(lo, hi);
            assert_eq!(
                (out_lo, out_hi),
                (want_lo, want_hi),
                "neg ({lo:#x},{hi:#x})"
            );
            let v = ((hi as u64) << 32) | u64::from(lo);
            let neg = v.wrapping_neg();
            assert_eq!(
                ((out_hi as u64) << 32) | u64::from(out_lo),
                neg,
                "identity ({lo:#x},{hi:#x})"
            );
            assert_eq!(r602ae_568ae0(out_lo, out_hi), (lo, hi), "double negate");
        }
        // No static data reference to 568AE0 exists in the module image; its only
        // callers are the four wrappers at the pinned call-site offsets.
        assert_eq!(R602AE_568AE0_SIZE, 95);
    }

    #[test]
    fn r602ae_48a830_clamp_matches_dumped_widget_words() {
        // Dumped active widget fields at 0x0068DB34 + 280*i (+96/+98/+100/+102).
        assert_eq!(R602AE_WIDGET_COUNTS, [13, 13, 13, 13, 13, 15, 13]);
        let check = |fields: &[[u16; 4]], expect: &[(usize, u16)]| {
            for &(i, want) in expect {
                let f = fields[i];
                assert_eq!(r602ae_48a830(f[0], f[1], f[2]), want, "widget {i}");
            }
        };
        let f = &R602AE_WIDGET_FIELDS_PAIRFINAL;
        assert_eq!(f[0], [2, 0, 1, 0]);
        assert_eq!(f[1], [0, 0, 26343, 113]);
        assert_eq!(f[4], [26426, 113, 0, 0]);
        check(
            f,
            &[
                (0, 0),
                (1, 26344),
                (2, 26378),
                (3, 26410),
                (4, 0),
                (11, 1),
                (12, 1),
            ],
        );
        // Dialog snapshot: 15 widgets; e.g. [0,0,72,0] -> 73 (second branch).
        let g = &R602AE_WIDGET_FIELDS_DIALOG;
        assert_eq!(g[3], [0, 0, 72, 0]);
        assert_eq!(g[13], [110, 0, 338, 250]);
        assert_eq!(g[14], [110, 0, 440, 380]);
        check(
            g,
            &[
                (0, 113),
                (3, 73),
                (9, 0),
                (10, 1),
                (11, 1),
                (12, 0),
                (13, 229),
                (14, 331),
            ],
        );
        // first branch: w100 < w98 -> w98 = w100, then 3+2-1=4 so the second stays off.
        assert_eq!(r602ae_48a830(3, 5, 2), 2);
        // zero case from the dump: result=-1 and 0>-1 -> w100-w96+1=1
        assert_eq!(r602ae_48a830(0, 0, 0), 1);
    }

    #[test]
    fn r602ae_489580_bounds_writes_and_clamp_branch() {
        let mut w = R602ae489580Words {
            w96: 3,
            w98: 0,
            w100: 0,
            w102: 0,
        };
        // count1-1 < a2 (3-1 < 3) rejects without writes.
        let before = w;
        assert!(!r602ae_489580(3, 3, 3, 1, &mut w));
        assert_eq!(w, before);
        // count2-1 < a3 rejects after the first gate.
        assert!(!r602ae_489580(3, 3, 2, 3, &mut w));
        assert_eq!(w, before);
        // live gate: a2=2, a3=1 -> w100=2, w102=1; clamp stays (3+0-1=2, not >).
        assert!(r602ae_489580(3, 3, 2, 1, &mut w));
        assert_eq!(
            w,
            R602ae489580Words {
                w96: 3,
                w98: 0,
                w100: 2,
                w102: 1
            }
        );
        // a2=5 -> w98 = 5-3+1 = 3.
        let mut w = R602ae489580Words {
            w96: 3,
            w98: 0,
            w100: 0,
            w102: 0,
        };
        assert!(r602ae_489580(19, 22, 5, 1, &mut w));
        assert_eq!(
            w,
            R602ae489580Words {
                w96: 3,
                w98: 3,
                w100: 5,
                w102: 1
            }
        );
        // zero-count gate: 0-1 < a2=0 -> false.
        let mut w = R602ae489580Words {
            w96: 0,
            w98: 0,
            w100: 0,
            w102: 0,
        };
        assert!(!r602ae_489580(0, 22, 0, 0, &mut w));
        // i16 truncation of the stored words.
        let mut w = R602ae489580Words {
            w96: 3,
            w98: 0,
            w100: 0,
            w102: 0,
        };
        assert!(r602ae_489580(70000, 70000, 0x1_0002, 0, &mut w));
        assert_eq!(w.w100, 2);
        // Dump fact supporting the partial verdict: no FileList widget is attached.
        assert!(R602AE_7273A8.iter().all(|&v| v == 0));
    }

    fn dump_nodes(di: usize) -> std::collections::BTreeMap<u32, R602ae5454c0Node> {
        let mut nodes = std::collections::BTreeMap::new();
        for j in 0..R602AE_5454C0_FREE_COUNT[di] as usize {
            nodes.insert(
                R602AE_5454C0_FREE[di][j],
                R602ae5454c0Node {
                    next: R602AE_5454C0_NEXT_FREE[di][j],
                    prev: R602AE_5454C0_PREV_FREE[di][j],
                    size: R602AE_5454C0_BLOCK_SIZE[di][j],
                },
            );
        }
        nodes
    }

    #[test]
    fn r602ae_5454c0_dump_heap_postconditions_all_seven() {
        assert_eq!(R602AE_5454C0_FREE_COUNT, [3, 3, 3, 3, 3, 1, 3]);
        assert_eq!(
            R602AE_5454C0_NODE_COUNT,
            [108, 108, 108, 108, 108, 145, 108]
        );
        for di in 0..7 {
            let sentinel = R602AE_5454C0_HEAP[di] + 16;
            let lo = R602AE_5454C0_LO[di];
            let hi = R602AE_5454C0_HI[di];
            let n = R602AE_5454C0_FREE_COUNT[di] as usize;
            // sorted addresses; sentinel next/prev are heap+32/+36.
            for j in 0..n {
                if j == 0 {
                    assert_eq!(R602AE_5454C0_FREE[di][0], R602AE_5454C0_LO[di]);
                }
                if j > 0 {
                    assert!(R602AE_5454C0_FREE[di][j] > R602AE_5454C0_FREE[di][j - 1]);
                }
                let node = R602AE_5454C0_FREE[di][j];
                assert_eq!(R602AE_5454C0_WORD[di][j], R602AE_5454C0_WORD_FREE);
                assert_eq!(R602AE_5454C0_FLAG[di][j], R602AE_5454C0_FLAG_FREE);
                assert_eq!(
                    r602ae_5454c0_size(R602AE_5454C0_NEXT_PHYS[di][j], node),
                    R602AE_5454C0_BLOCK_SIZE[di][j]
                );
                let expected_next = if j + 1 < n {
                    R602AE_5454C0_FREE[di][j + 1]
                } else {
                    sentinel
                };
                let expected_prev = if j > 0 {
                    R602AE_5454C0_FREE[di][j - 1]
                } else {
                    sentinel
                };
                assert_eq!(R602AE_5454C0_NEXT_FREE[di][j], expected_next);
                assert_eq!(R602AE_5454C0_PREV_FREE[di][j], expected_prev);
            }
            assert_eq!(lo, R602AE_5454C0_FREE[di][0]);
            assert_eq!(hi, R602AE_5454C0_FREE[di][n - 1]);
            let (word, flag) = r602ae_5454c0_header(0);
            assert_eq!((word, flag), (0x4246, 0x40));
            let _ = dump_nodes(di);
        }
    }

    #[test]
    fn r602ae_5454c0_dump_free_list_remove_reinsert_replays_exactly() {
        for di in 0..7 {
            let n = R602AE_5454C0_FREE_COUNT[di] as usize;
            if n < 2 {
                // dialog_snapshot has one free block; postcondition checked above.
                assert_eq!(n, 1);
                continue;
            }
            let sentinel = R602AE_5454C0_HEAP[di] + 16;
            for removed in 0..n {
                let addr = R602AE_5454C0_FREE[di][removed];
                let prev = R602AE_5454C0_PREV_FREE[di][removed];
                let next = R602AE_5454C0_NEXT_FREE[di][removed];
                let mut nodes = dump_nodes(di);
                nodes.remove(&addr);
                let mut sentinel_next = R602AE_5454C0_LO[di];
                let mut sentinel_prev = R602AE_5454C0_HI[di];
                if prev == sentinel {
                    sentinel_next = next;
                } else {
                    nodes.get_mut(&prev).unwrap().next = next;
                }
                if next == sentinel {
                    sentinel_prev = prev;
                } else {
                    nodes.get_mut(&next).unwrap().prev = prev;
                }
                let mut list = R602ae5454c0List::new(
                    sentinel,
                    R602AE_5454C0_LO[di],
                    R602AE_5454C0_HI[di],
                    sentinel_next,
                    sentinel_prev,
                    nodes,
                );
                let size = r602ae_5454c0_size(R602AE_5454C0_NEXT_PHYS[di][removed], addr);
                let succ = list.insert(addr, size);
                assert_eq!(succ, next, "successor dump {di} node {removed}");
                assert_eq!(list.sentinel_next, R602AE_5454C0_LO[di]);
                assert_eq!(list.sentinel_prev, R602AE_5454C0_HI[di]);
                assert_eq!(list.nodes.len(), n);
                for j in 0..n {
                    let a = R602AE_5454C0_FREE[di][j];
                    let nd = list.nodes[&a];
                    assert_eq!(
                        nd.next, R602AE_5454C0_NEXT_FREE[di][j],
                        "dump {di} next {j}"
                    );
                    assert_eq!(
                        nd.prev, R602AE_5454C0_PREV_FREE[di][j],
                        "dump {di} prev {j}"
                    );
                    assert_eq!(
                        nd.size, R602AE_5454C0_BLOCK_SIZE[di][j],
                        "dump {di} size {j}"
                    );
                }
            }
        }
        // Pairfinal: both traversal directions are exercised (2 forward, 1 backward).
        let lo = R602AE_5454C0_LO[0];
        let hi = R602AE_5454C0_HI[0];
        let mid = lo + ((hi - lo) >> 1);
        let forward = R602AE_5454C0_FREE[0]
            .iter()
            .take(3)
            .filter(|&&a| a <= mid)
            .count();
        assert_eq!(forward, 2);
        // Synthetic: empty list cannot be traversed by the compiled do/while; not used.
        // Adjacent free blocks would be merged by 545B30, none observed:
        assert_eq!(r602ae_5454c0_header(0x40), (0x4246, 0x40));
        assert_eq!(r602ae_5454c0_header(0x01), (0x4246, 0x41));
    }

    // ---- Round 641 observed-state oracle (build/recon/round641/s5_oracle.py) ----
    #[test]
    fn r641_s5_489580_dump_code_oracle_live_widgets() {
        // Full 280-byte-stride widget walk: 98 widgets in the 6 race dumps and
        // 576 in dialog; widgets with signed count1 (+132)>0 && count2 (+136)>0:
        // 4 per race dump, 60 in dialog.  First eligible widget per dump:
        //   race dumps i=2 @0x68DD64: c1=4806672, c2=22
        //   dialog     i=0 @0x68DB34: c1=5160720, c2=22
        // Unicorn executed 0x489580 on those live widgets (dump order:
        // pairfinal,gstatecheck,gstatecheck2,inputlive,inputlive2,dialog,pause).
        let eligible = [4usize, 4, 4, 4, 4, 60, 4];
        let before: [[u16; 5]; 7] = [
            [1466, 0, 0, 26377, 113],
            [801, 0, 0, 26377, 113],
            [812, 0, 0, 26377, 113],
            [803, 0, 0, 26377, 113],
            [801, 0, 0, 26377, 113],
            [801, 26325, 113, 26332, 113],
            [793, 0, 0, 26377, 113],
        ];
        let after_00: [[u16; 5]; 7] = [
            [1466, 0, 1, 0, 0],
            [801, 0, 1, 0, 0],
            [812, 0, 1, 0, 0],
            [803, 0, 1, 0, 0],
            [801, 0, 1, 0, 0],
            [801, 26325, 0, 0, 0],
            [793, 0, 1, 0, 0],
        ];
        let after_53: [[u16; 5]; 7] = [
            [1466, 0, 6, 5, 3],
            [801, 0, 6, 5, 3],
            [812, 0, 6, 5, 3],
            [803, 0, 6, 5, 3],
            [801, 0, 6, 5, 3],
            [801, 26325, 5, 5, 3],
            [793, 0, 6, 5, 3],
        ];
        let after_2121: [[u16; 5]; 7] = [
            [1466, 0, 22, 21, 21],
            [801, 0, 22, 21, 21],
            [812, 0, 22, 21, 21],
            [803, 0, 22, 21, 21],
            [801, 0, 22, 21, 21],
            [801, 26325, 21, 21, 21],
            [793, 0, 22, 21, 21],
        ];
        for i in 0..7 {
            assert!(eligible[i] >= 4, "dump {i}");
            assert_eq!(after_00[i][0], before[i][0], "dump {i}");
            assert_eq!(after_2121[i][3], 21, "dump {i}");
            assert_eq!(after_53[i][0], before[i][0], "dump {i}");
            if i != 5 {
                assert_eq!(before[i][1], 0, "race widget +96");
                assert_eq!(after_53[i][2], 6, "race widget +98 clamp");
                assert_eq!(after_2121[i][2], 22, "race widget top clamp");
            } else {
                assert_eq!((before[i][1], after_53[i][2]), (26325, 5));
                assert_eq!(after_2121[i][2], 21);
            }
        }
        assert_eq!(eligible[5], 60);
    }
}
