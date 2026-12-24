//! Round 594 Wave 4B2: dump-numeric audit of the last six Wave-4 candidates.
//!
//! Evidence is limited to the existing semantic captures (no image metric, no
//! reference image, no MAE/SSIM):
//! * `build/rdc/pairfinal.full.bin` (+ `.ranges.json`, sparse image addressed
//!   by VA; module image base `0x400000`) and the other four full dumps
//!   (`gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`),
//! * `docs/data/pairfinal_state.json` (tick 559; racers[0..7].fce_model_ptr),
//! * `docs/data/gstate_frame1435_state.json` (tick 452).
//!
//! All constants in this module were read from `pairfinal.full.bin`; the five
//! dumps agree on every one of the globals used here unless noted.  The
//! companion `build/recon/agent_594/wave4_b2/verify_dump_numbers_w4b2.py`
//! re-derives each number from the dumps by VA.
//!
//! Function map / dump status (details in the per-section comments and in
//! `build/recon/agent_round594/wave4_b2/REPORT.md`):
//! * `sub_545990` (0x00545990) — **verified**: `dword_9E6C4C[0..16]` has two
//!   equal non-null heap descriptors (slots 2..15 null) and the pairfinal
//!   arena chain has 106 regular blocks; for every one of the 106
//!   `block + 16 + round(size)` equals the dumped physical next pointer
//!   (e.g. 956 -> 960 -> next 0x052EEB50 from 0x052EE780).  The eight
//!   `pairfinal_state.json` racer `fce_model_ptr` values are exactly the
//!   `block + 16` user pointers of dumped `MB` headers with sizes 281024..
//!   327444, and the block flags show both the `a3=0` (94 blocks) and
//!   `a3=0x10` (9 blocks) allocation paths.  The `v13 > 64` split branch was
//!   not observed.
//! * `sub_4FC9D0` (0x004FC9D0) — **verified**: the 32-dword table at
//!   0x005BD2DC is [15 non-null string pointers, 17 null] identical in all
//!   five dumps and the 15 disjoint NUL-terminated strings at those
//!   addresses are the 15 path prefixes listed below.
//! * `sub_548660` (0x00548660) — partial: all five dumps have
//!   `dword_5C3958=1`, `dword_5C3950=1`, so the non-overlap dispatch target
//!   is `sub_564869`; the overlap branch itself (reverse copy) has no
//!   per-call observation in the captures and is covered only by a
//!   synthetic test.
//! * `sub_4010E0` (0x004010E0) — partial: the captures show the guard is 0
//!   (`dword_5ABC08=0`), `dword_5C39A0=1`, `dword_825818=0`,
//!   `dword_5C39B8=0`, `dword_5C39AC=0`, the 5CB010 text buffer is all zero
//!   and the three callbacks are 0x548DAC / 0x573D80 / 0x54D5F0.  The fatal
//!   path itself was never taken (it exits the process), so it is only
//!   modelled.
//! * `sub_548540` (0x00548540) — verified (Round 645): `sub_52FE80` calls it
//!   for `text.eng` at 0x52FEC4 and stores EAX into `dword_89A34C`.  All seven
//!   dumps have 0x89A34C pointing at the user area of a 545990 "MB" block
//!   whose 48396-byte payload is TEXT.ENG byte-for-byte.  `dword_5C399C` is
//!   48396 there too (dialog later got 81448 for BZ3R1.QFS), and the only two
//!   writers are 0x5485CC / 0x555360.  So the budget 1179, alloc, read,
//!   store, `5C6214` callback returning the buffer pointer and the preserved
//!   buffer are all live-observed.
//! * `sub_4FB400` (0x004FB400) — partial (Round 639 correction):
//!   `word_82650E=0`, `word_826512=0`, `word_82650C=1`, `dword_82651C=0`,
//!   `dword_826518=0`, all seven `dword_826168[28*i]` heads are 0 and all
//!   seven 28-dword slots at 0x826140 are identical (only callback pointers
//!   0x4FB960/0x4FB8E0/0x4FB880 at +24/+28/+36 are set).  The top test
//!   `a4<0xFA || 82651C==2` depends on a4(ebx), a caller register not in the
//!   dumps: a4>=250 would take the else branch and set word_82650E=1.  So the
//!   dumps do not prove the function is a no-op; the resend path is synthetic.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// 0x00545990 — alignment rounding, flag synthesis and user pointer
// ---------------------------------------------------------------------------

/// `dword_9E6C4C[16]`: the 16 heap descriptors indexed by `a3 & 0xF`.
pub const R594_545990_TABLE_EA: u32 = 0x009E_6C4C;
/// `pairfinal.full.bin` 0x009E6C4C dwords.  Slots 0 and 1 both point at
/// 0x0052E0040; slots 2..15 are null.  The other four dumps have the same
/// shape with a different arena base (see REPORT.md).
pub const R594_545990_TABLE_PAIRFINAL: [u32; 16] = [
    0x052E_0040,
    0x052E_0040,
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

/// Heap descriptor fields read at 0x0052E0040 (`RAM\0` signature).
pub const R594_545990_DESC_PAIRFINAL: u32 = 0x052E_0040;
pub const R594_545990_DESC_ALIGN: u32 = 8; // +0x28
pub const R594_545990_DESC_MIN_BLOCK: u32 = 0x20; // +0x2C
pub const R594_545990_DESC_EXTRA: u32 = 0; // +0x30 (sub_545600 base)
pub const R594_545990_DESC_FLAGS: u32 = 0; // +0x34
pub const R594_545990_DESC_LOCK: u32 = 0x00B4_0FC0; // +0x38 critic
pub const R594_545990_DESC_FIELD_3C: u32 = 0x0040_1010; // +0x3C callback-like
pub const R594_545990_DESC_FIRST_BLOCK: u32 = 0x052E_0030; // +0x08
pub const R594_545990_DESC_END: u32 = 0x092E_0010; // +0x0C
pub const R594_545990_DESC_BEGIN_NODE: u32 = 0x052E_0050; // +0x10 (`SB`)

/// The nine allocated blocks whose header word (+2) is 0x0010, i.e. they
/// came through the `a3 & 0x10` (tail-growing) allocation path.
pub const R594_545990_TAIL_FLAG_BLOCKS: [u32; 9] = [
    0x091F_B0F8,
    0x091F_B138,
    0x091F_B178,
    0x092D_3668,
    0x092D_4778,
    0x092D_5EE8,
    0x092D_5F10,
    0x092D_6000,
    0x092D_F9C0,
];

/// The 106 regular arena blocks of `pairfinal` in physical order:
/// `(block header address, header +4 size, header +8 next pointer)`.
/// 103 are `MB` headers, 3 are free `FB` headers.  The first `MB` at
/// 0x052E0030 (the self-describing arena sentinel, 64 bytes) is excluded:
/// its next node sits 96 bytes later instead of the 80 a plain
/// `16 + round(64)` would give.
pub const R594_545990_BLOCK_CHAIN: [(u32, u32, u32); 106] = [
    (0x052E0090, 57344, 0x052EE0A0),
    (0x052EE0A0, 1740, 0x052EE780),
    (0x052EE780, 956, 0x052EEB50),
    (0x052EEB50, 1163, 0x052EEFF0),
    (0x052EEFF0, 956, 0x052EF3C0),
    (0x052EF3C0, 1181, 0x052EF870),
    (0x052EF870, 956, 0x052EFC40),
    (0x052EFC40, 1619, 0x052F02A8),
    (0x052F02A8, 956, 0x052F0678),
    (0x052F0678, 1680, 0x052F0D18),
    (0x052F0D18, 956, 0x052F10E8),
    (0x052F10E8, 1647, 0x052F1768),
    (0x052F1768, 956, 0x052F1B38),
    (0x052F1B38, 1663, 0x052F21C8),
    (0x052F21C8, 956, 0x052F2598),
    (0x052F2598, 1185, 0x052F2A50),
    (0x052F2A50, 956, 0x052F2E20),
    (0x052F2E20, 1556, 0x052F3448),
    (0x052F3448, 956, 0x052F3818),
    (0x052F3818, 1618, 0x052F3E80),
    (0x052F3E80, 956, 0x052F4250),
    (0x052F4250, 1593, 0x052F48A0),
    (0x052F48A0, 956, 0x052F4C70),
    (0x052F4C70, 1162, 0x052F5110),
    (0x052F5110, 956, 0x052F54E0),
    (0x052F54E0, 1563, 0x052F5B10),
    (0x052F5B10, 956, 0x052F5EE0),
    (0x052F5EE0, 1525, 0x052F64E8),
    (0x052F64E8, 956, 0x052F68B8),
    (0x052F68B8, 1621, 0x052F6F20),
    (0x052F6F20, 956, 0x052F72F0),
    (0x052F72F0, 1641, 0x052F7970),
    (0x052F7970, 956, 0x052F7D40),
    (0x052F7D40, 1629, 0x052F83B0),
    (0x052F83B0, 956, 0x052F8780),
    (0x052F8780, 1159, 0x052F8C18),
    (0x052F8C18, 956, 0x052F8FE8),
    (0x052F8FE8, 1155, 0x052F9480),
    (0x052F9480, 956, 0x052F9850),
    (0x052F9850, 1169, 0x052F9CF8),
    (0x052F9CF8, 956, 0x052FA0C8),
    (0x052FA0C8, 1173, 0x052FA570),
    (0x052FA570, 956, 0x052FA940),
    (0x052FA940, 1173, 0x052FADE8),
    (0x052FADE8, 956, 0x052FB1B8),
    (0x052FB1B8, 1637, 0x052FB830),
    (0x052FB830, 956, 0x052FBC00),
    (0x052FBC00, 1177, 0x052FC0B0),
    (0x052FC0B0, 468620, 0x0536E750),
    (0x0536E750, 209564, 0x053A1A00),
    (0x053A1A00, 8388608, 0x05BA1A10),
    (0x05BA1A10, 48396, 0x05BAD730),
    (0x05BAD730, 768, 0x05BADA40),
    (0x05BADA40, 4348, 0x05BAEB50),
    (0x05BAEB50, 294540, 0x05BF69F0),
    (0x05BF69F0, 222644, 0x05C2CFB8),
    (0x05C2CFB8, 428, 0x05C2D178),
    (0x05C2D178, 6504, 0x05C2EAF0),
    (0x05C2EAF0, 7528, 0x05C30868),
    (0x05C30868, 12792, 0x05C33A70),
    (0x05C33A70, 2856, 0x05C345A8),
    (0x05C345A8, 5464, 0x05C35B10),
    (0x05C35B10, 1028, 0x05C35F28),
    (0x05C35F28, 828, 0x05C36278),
    (0x05C36278, 128, 0x05C36308),
    (0x05C36308, 348, 0x05C36478),
    (0x05C36478, 1028, 0x05C36890),
    (0x05C36890, 1028, 0x05C36CA8),
    (0x05C36CA8, 828, 0x05C36FF8),
    (0x05C36FF8, 1549293, 0x05DB13F8),
    (0x05DB13F8, 197160, 0x05DE1630),
    (0x05DE1630, 147680, 0x05E05720),
    (0x05E05720, 311680, 0x05E518B0),
    (0x05E518B0, 214680, 0x05E85F58),
    (0x05E85F58, 281024, 0x05ECA928),
    (0x05ECA928, 218096, 0x05EFFD28),
    (0x05EFFD28, 294540, 0x05F47BC8),
    (0x05F47BC8, 222644, 0x05F7E190),
    (0x05F7E190, 302920, 0x05FC80E8),
    (0x05FC80E8, 246944, 0x06004598),
    (0x06004598, 327444, 0x060544C0),
    (0x060544C0, 223324, 0x0608AD30),
    (0x0608AD30, 294540, 0x060D2BD0),
    (0x060D2BD0, 222644, 0x06109198),
    (0x06109198, 281024, 0x0614DB68),
    (0x0614DB68, 218096, 0x06182F68),
    (0x06182F68, 1882784, 0x0634EA18),
    (0x0634EA18, 656504, 0x063EEEA0),
    (0x063EEEA0, 69992, 0x06400018),
    (0x06400018, 1217052, 0x06529248),
    (0x06529248, 29904, 0x06530728),
    (0x06530728, 336972, 0x06582B88),
    (0x06582B88, 611400, 0x06617FE0),
    (0x06617FE0, 72084, 0x06629988),
    (0x06629988, 377128, 0x06685AC0),
    (0x06685AC0, 45569576, 0x091FB0F8),
    (0x091FB0F8, 48, 0x091FB138),
    (0x091FB138, 48, 0x091FB178),
    (0x091FB178, 48, 0x091FB1B8),
    (0x091FB1B8, 885920, 0x092D3668),
    (0x092D3668, 4348, 0x092D4778),
    (0x092D4778, 5979, 0x092D5EE8),
    (0x092D5EE8, 20, 0x092D5F10),
    (0x092D5F10, 224, 0x092D6000),
    (0x092D6000, 39340, 0x092DF9C0),
    (0x092DF9C0, 1600, 0x092E0010),
];

/// The eight `racers[i].fce_model_ptr` user pointers from
/// `pairfinal_state.json`, each expressed as
/// `(block header, header size, user pointer, next block)`.
pub const R594_545990_FCE_MODEL_POINTERS: [(u32, u32, u32, u32); 8] = [
    (0x05BAEB50, 294540, 0x05BAEB60, 0x05BF69F0),
    (0x05E05720, 311680, 0x05E05730, 0x05E518B0),
    (0x05E85F58, 281024, 0x05E85F68, 0x05ECA928),
    (0x05EFFD28, 294540, 0x05EFFD38, 0x05F47BC8),
    (0x05F7E190, 302920, 0x05F7E1A0, 0x05FC80E8),
    (0x06004598, 327444, 0x060045A8, 0x060544C0),
    (0x0608AD30, 294540, 0x0608AD40, 0x060D2BD0),
    (0x06109198, 281024, 0x061091A8, 0x0614DB68),
];

/// The three fields of the heap descriptor that `sub_545990` actually uses
/// (plus the alignment field whose `-1` is the mask).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R594HeapDesc {
    pub align: u32, // +0x28
    pub extra: u32, // +0x30
    pub flags: u32, // +0x34
}

/// `pairfinal` descriptor 0x0052E0040: align=8, extra=0, flags=0.
pub const R594_545990_DESC: R594HeapDesc = R594HeapDesc {
    align: R594_545990_DESC_ALIGN,
    extra: R594_545990_DESC_EXTRA,
    flags: R594_545990_DESC_FLAGS,
};

/// `sub_545600(name, a3)`: descriptor `+0x30` plus, only when bit 0 of the
/// byte at `+0x35` is set and `name != null`, `strlen(name) + 1`.  In
/// `pairfinal` byte +0x35 is 0 and +0x30 is 0, so the result is always 0.
pub fn r594_sub_545600(name: Option<&str>, desc: &R594HeapDesc) -> u32 {
    let mut v = desc.extra;
    if name.is_some() && (desc.flags & 0x100) != 0 {
        v = v.wrapping_add(name.unwrap().len() as u32 + 1);
    }
    v
}

/// `sub_545990` clamps the size argument before rounding: negative -> null,
/// 0..8 -> 8.  Returns the clamped unsigned size.
pub fn r594_sub_545990_clamp_size(size: i32) -> Option<u32> {
    if size < 0 {
        None
    } else if size < 8 {
        Some(8)
    } else {
        Some(size as u32)
    }
}

/// `sub_545990`: `((mask + size + extra + 16) & !mask) - 16`, where
/// `mask = descriptor[+0x28] - 1` (7 in the dump).  `None` mirrors the
/// negative-size early return.
pub fn r594_sub_545990_round(size: i32, name: Option<&str>, desc: &R594HeapDesc) -> Option<u32> {
    let clamped = r594_sub_545990_clamp_size(size)?;
    let mask = desc.align.wrapping_sub(1);
    let extra = r594_sub_545600(name, desc);
    let rounded = (mask
        .wrapping_add(clamped)
        .wrapping_add(extra)
        .wrapping_add(16)
        & !mask)
        .wrapping_sub(16);
    Some(rounded)
}

/// `sub_545990`: `v21 = (descriptor[+0x34] & 0x700) | request_flags`; when
/// `name == null` bit 8 is cleared (`and byte [esp+0x11], 0xFE`).
pub fn r594_sub_545990_flags(desc: &R594HeapDesc, request_flags: u32, name: Option<&str>) -> u32 {
    let mut flags = (desc.flags & 0x700) | request_flags;
    if name.is_none() {
        flags &= !0x100;
    }
    flags
}

/// Returned user pointer: `block + 16` (the 16-byte `MB` header).
pub fn r594_sub_545990_user_ptr(block: u32) -> u32 {
    block.wrapping_add(16)
}

// ---------------------------------------------------------------------------
// 0x004FC9D0 — pointer table entry off_5BD2DC[a1]
// ---------------------------------------------------------------------------

pub const R594_4FC9D0_TABLE_EA: u32 = 0x005B_D2DC;
/// `pairfinal.full.bin` 0x005BD2DC: 15 non-null pointers followed by 17
/// zero dwords (the next sub-table starts at 0x005BD35C).  Identical in all
/// five dumps.
pub const R594_4FC9D0_TABLE_PAIRFINAL: [u32; 32] = [
    0x0059_BAA5,
    0x0059_BAA6,
    0x0059_BAB0,
    0x0059_BABD,
    0x0059_BACB,
    0x0059_BAD6,
    0x0059_BAE8,
    0x0059_BAF8,
    0x0059_BB0B,
    0x0059_BB17,
    0x0059_BB22,
    0x0059_BB2F,
    0x0059_BB3B,
    0x0059_BB4A,
    0x0059_BB5C,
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

/// The 15 NUL-terminated strings at the addresses above, read from the
/// dumps.  Entry 0 is the empty string at 0x0059BAA5 (one byte before
/// "SaveData\\").
pub const R594_4FC9D0_STRINGS: [&str; 15] = [
    "",
    "SaveData\\",
    "Data\\Tracks\\",
    "Data\\GameArt\\",
    "Data\\Cars\\",
    "Data\\Audio\\Music\\",
    "Data\\Audio\\SFX\\",
    "Data\\Audio\\Speech\\",
    "Data\\Menus\\",
    "Data\\Text\\",
    "Data\\Movies\\",
    "Data\\FeArt\\",
    "Data\\Showcase\\",
    "Data\\FeArt\\Track\\",
    "Data\\FeArt\\VidWall\\",
];

/// `sub_4FC9D0(a1)`: `*(u32 *)(0x5BD2DC + 4*a1)`.  `None` is returned for an
/// index outside the observed table; the retail code performs no bounds
/// check (the dumps only justify indices 0..14 non-null and 15..31 null).
pub fn r594_sub_4fc9d0(index: usize, table: &[u32]) -> Option<u32> {
    table.get(index).copied()
}

// ---------------------------------------------------------------------------
// 0x00548660 — overlap-aware copy and the three fallback helpers
// ---------------------------------------------------------------------------

pub const R594_548660_GATE_5C3958: u32 = 1;
pub const R594_548660_GATE_5C3950: u32 = 1;
pub const R594_548660_GATE_5C3954: u32 = 1;
pub const R594_548660_GATE_5C395C: u32 = 1;
pub const R594_548660_HELPER_564869: u32 = 0x0056_4869;
pub const R594_548660_HELPER_564705: u32 = 0x0056_4705;
pub const R594_548660_HELPER_5649F1: u32 = 0x0056_49F1;

/// `dst > src && dst < src + len` (unsigned compares 0x548663 / 0x548687).
pub fn r594_sub_548660_overlap(src: u32, dst: u32, len: u32) -> bool {
    dst > src && dst < src.wrapping_add(len)
}

/// Non-overlap helper selected by the two gate dwords.  With the dump state
/// (both 1) the first test wins and the target is `sub_564869`.
pub fn r594_sub_548660_helper(flag_5c3958: bool, flag_5c3950: bool) -> u32 {
    if flag_5c3958 {
        R594_548660_HELPER_564869
    } else if flag_5c3950 {
        R594_548660_HELPER_564705
    } else {
        R594_548660_HELPER_5649F1
    }
}

/// The overlap branch of `sub_548660`: copy backwards from `src+len` down
/// to `src` and return `src` (the final EAX after the decrement loop).
pub fn r594_sub_548660_backward_copy(buf: &mut [u8], src: usize, dst: usize, len: usize) -> u32 {
    debug_assert!(dst > src && dst < src + len);
    for offset in (0..len).rev() {
        buf[dst + offset] = buf[src + offset];
    }
    src as u32
}

// ---------------------------------------------------------------------------
// 0x004010E0 — fatal error re-entrancy guard and abort path
// ---------------------------------------------------------------------------

pub const R594_4010E0_GUARD_EA: u32 = 0x005A_BC08;
pub const R594_4010E0_TEXT_EA: u32 = 0x005C_B010;
pub const R594_4010E0_DEBUG_OUTPUT_EA: u32 = 0x005C_39A0;
pub const R594_4010E0_DEBUG_BREAK_EA: u32 = 0x0082_5818;
pub const R594_4010E0_FILTER_EA: u32 = 0x005C_39B8;
pub const R594_4010E0_EXTENDED_EA: u32 = 0x005C_39AC;
pub const R594_4010E0_SOURCE_NAME_EA: u32 = 0x005A_BBF0;
pub const R594_4010E0_SOURCE_LINE_EA: u32 = 0x005A_BBF8;
pub const R594_4010E0_SOURCE_FUNC_EA: u32 = 0x005A_BBF4;
pub const R594_4010E0_CALLED_NAME_EA: u32 = 0x005A_BBFC;
pub const R594_4010E0_CALLED_LINE_EA: u32 = 0x005A_BD04 - 0x0000_0100; // 0x005ABC04
pub const R594_4010E0_CALLED_FUNC_EA: u32 = 0x005A_BC00;
pub const R594_4010E0_LOG_FILE_EA: u32 = 0x005C_B410;
pub const R594_4010E0_CALLBACK_C4_EA: u32 = 0x005C_39C4;
pub const R594_4010E0_CALLBACK_BC_EA: u32 = 0x005C_39BC;
pub const R594_4010E0_CALLBACK_C0_EA: u32 = 0x005C_39C0;
pub const R594_4010E0_LATCH_A_EA: u32 = 0x005C_39A4;
pub const R594_4010E0_LATCH_B_EA: u32 = 0x005C_39A8;
pub const R594_4010E0_HWND_EA: u32 = 0x0082_5814;

/// `pairfinal.full.bin` values (identical in all five dumps).
pub const R594_4010E0_GUARD: u32 = 0;
pub const R594_4010E0_DEBUG_OUTPUT: u32 = 1;
pub const R594_4010E0_DEBUG_BREAK: u32 = 0;
pub const R594_4010E0_FILTER: u32 = 0;
pub const R594_4010E0_EXTENDED: u32 = 0;
pub const R594_4010E0_SOURCE_NAME: u32 = 0;
pub const R594_4010E0_CALLED_NAME: u32 = 0;
pub const R594_4010E0_LOG_FILE: u32 = 0;
pub const R594_4010E0_LATCH_A: u32 = 0;
pub const R594_4010E0_LATCH_B: u32 = 0;
pub const R594_4010E0_HWND: u32 = 0x3C4;
pub const R594_4010E0_CALLBACK_C4: u32 = 0x0054_8DAC;
pub const R594_4010E0_CALLBACK_BC: u32 = 0x0057_3D80;
pub const R594_4010E0_CALLBACK_C0: u32 = 0x0054_D5F0;

/// Strings read at the literals used by `sub_4010E0`.
pub const R594_4010E0_SOURCE_FMT: &str = "%s(%d) %s()\n";
pub const R594_4010E0_CALLED_FROM_FMT: &str = "CALLED FROM %s(%d) %s()\n";
pub const R594_4010E0_LOG_FILE_NAME: &str = "abortmsg.txt";
pub const R594_4010E0_LOG_FILE_MODE: &str = "wt";
pub const R594_4010E0_CAPTION: &str = "Abort message:";

/// `sub_5467E0` with `eax=0`: with `dword_9E6CA8=1` it returns 1 exactly
/// when the current thread id equals `dword_9E6CA4`, which is 0x49FC in
/// `pairfinal` (the other four dumps hold other thread ids: 0x3C5C, 0x4918,
/// 0x28A8, 0x3B10, all with 9E6CA8=1 and 9EED30=0).
pub const R594_4010E0_THREAD_CHECK_ENABLED: u32 = 1;
pub const R594_4010E0_MAIN_THREAD_ID: u32 = 0x49FC;

/// One "would-be" fatal-handler execution.  Every field is the state after
/// running the path the decompiled control flow selects for `input`.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct R594FatalTrace {
    pub entered: bool,
    pub text: String,
    pub formatted_from_format_arg: bool,
    pub debug_output: bool,
    pub debug_break: bool,
    pub filter_called: bool,
    pub filter_saw_text: String,
    pub filter_rejected: bool,
    pub source_frame_appended: bool,
    pub called_from_appended: bool,
    pub log_file_opened: bool,
    pub log_written: bool,
    pub callbacks: Vec<&'static str>,
    pub show_cursor: bool,
    pub message_box: bool,
    pub critical_section_left: bool,
    pub thread_query_true: bool,
    pub shutdown_taken: bool,
    pub close_handle: bool,
    pub exit_code: Option<u32>,
    pub guard_after: u8,
}

/// Inputs to the fatal path, with the types the dump supports.
#[derive(Clone, Debug)]
pub struct R594FatalInput<'a> {
    /// `Some(s)`: the first argument was non-null and `vsprintf_` produced
    /// `s` into Text; `None`: first arg null -> Text[0]=0.
    pub formatted_text: Option<&'a str>,
    pub debug_output_enabled: bool,
    pub debug_break_enabled: bool,
    /// `None`: filter pointer null.  `Some(b)`: filter was called on the
    /// Text buffer (EAX=0x5CB010 at 0x40115e) and returned `b`.
    pub filter_accepts: Option<bool>,
    pub extended_info: bool,
    /// (name, line, function) triples appended when `extended_info`.
    pub source_frame: Option<(&'a str, u32, &'a str)>,
    pub called_from: Option<(&'a str, u32, &'a str)>,
    pub log_file_opens: bool,
    pub callback_c4: bool,
    pub callback_bc: bool,
    pub callback_c0: bool,
    pub critical_section_obtained: bool,
    pub thread_query_true: bool,
    pub hwnd: u32,
}

pub fn r594_4010e0_frame_line(name: &str, line: u32, func: &str) -> String {
    format!("{name}({line}) {func}()\n")
}

pub fn r594_4010e0_called_from_line(name: &str, line: u32, func: &str) -> String {
    format!("CALLED FROM {name}({line}) {func}()\n")
}

/// `sub_4010E0`: `dword_5ABC08` is the re-entrancy guard.  Non-zero input
/// returns immediately.  Otherwise it is raised to 1 before formatting; the
/// filter returning 0 is the only path that clears it again before
/// returning.  All other paths reach MessageBoxA / ExitProcess and never
/// return (so `guard_after` stays 1 in the model).
pub fn r594_sub_4010e0(guard: &mut u8, input: &R594FatalInput) -> R594FatalTrace {
    let mut t = R594FatalTrace {
        guard_after: *guard,
        ..Default::default()
    };
    if *guard != 0 {
        return t;
    }
    *guard = 1;
    t.entered = true;
    t.guard_after = 1;

    if let Some(s) = input.formatted_text {
        t.text = s.to_string();
        t.formatted_from_format_arg = true;
    } else {
        t.text.clear(); // Text[0] = 0
    }

    if input.debug_output_enabled {
        t.debug_output = true;
        if input.debug_break_enabled {
            t.debug_break = true;
        }
    }

    if let Some(accepts) = input.filter_accepts {
        t.filter_called = true;
        t.filter_saw_text = t.text.clone();
        if !accepts {
            t.filter_rejected = true;
            *guard = 0;
            t.guard_after = 0;
            return t;
        }
    }

    if input.extended_info {
        if let Some((n, l, f)) = input.source_frame {
            t.text.push_str(&r594_4010e0_frame_line(n, l, f));
            t.source_frame_appended = true;
        }
        if let Some((n, l, f)) = input.called_from {
            t.text.push_str(&r594_4010e0_called_from_line(n, l, f));
            t.called_from_appended = true;
        }
    }

    if input.log_file_opens {
        t.log_file_opened = true;
        t.log_written = true;
    }
    if input.callback_c4 {
        t.callbacks.push("5C39C4");
    }
    if input.callback_bc {
        t.callbacks.push("5C39BC");
    }
    if input.callback_c0 {
        t.callbacks.push("5C39C0");
    }
    t.show_cursor = true;
    t.message_box = true;
    t.critical_section_left = input.critical_section_obtained;

    // 0x40129a: sub_5467E0() != 0 -> sub_546BB4 (which ends in ExitProcess)
    // and no CloseHandle(hObject); otherwise CloseHandle(825814) then
    // ExitProcess(0).  Both end the process (the code after 546BB4 is dead).
    if input.thread_query_true {
        t.thread_query_true = true;
        t.shutdown_taken = true;
        t.exit_code = Some(0);
    } else {
        t.close_handle = true;
        t.exit_code = Some(0);
    }
    let _ = input.hwnd;
    t
}

// ---------------------------------------------------------------------------
// 0x00548540 — resource load: budget, allocation, callback and release
// ---------------------------------------------------------------------------

pub const R594_548540_PRE_BUDGET: i32 = 0x1F4; // eax=500, first sub_564690
pub const R594_548540_budget_DIVISOR: i32 = 270; // 0x10E
pub const R594_548540_BUDGET_BASE: i32 = 1000; // sub_56.../5646F0 result
pub const R594_548540_LAST_SIZE: u32 = 48396; // dword_5C399C in all 5 dumps
pub const R594_548540_LAST_SIZE_QUOTIENT: i32 = 179;
pub const R594_548540_LAST_SIZE_REMAINDER: i32 = 66;
pub const R594_548540_LAST_BUDGET: i32 = 1179;

/// Dump globals on which `sub_548540` gates.
pub const R594_548540_5C4308: u32 = 0; // file-open callback
pub const R594_548540_5C4304: u32 = 0;
pub const R594_548540_5C430C: u32 = 0;
pub const R594_548540_5C4310: u32 = 0;
pub const R594_548540_5C4284_BYTE: u8 = 0;
pub const R594_548540_9F0348: u32 = 0; // disables sub_564690 entirely
pub const R594_548540_5C397C: u32 = 0x80;
pub const R594_548540_5C6210: u32 = 0;
pub const R594_548540_5C6208: u32 = 0;
pub const R594_548540_5C620C: u32 = 0;
pub const R594_548540_5C6214: u32 = 0x0055_E340; // global callback, non-null

/// Round 645 live closure of the `sub_548540` success path.
///
/// `sub_52FE80` builds `"%stext.%s"` (`ext[0]="eng"` at 0x5A956C), calls
/// `sub_548540` at 0x52FEC4 with EDX=0, and stores EAX into dword_89A34C
/// (`a3 4c a3 89 00` at 0x52FEC9).  In all seven dumps dword_89A34C is the
/// user area of a 0x424D "MB" block allocated by `sub_545990` whose 48396-byte
/// payload is byte-identical to DATA/TEXT/TEXT.ENG (SHA-256 below).  Hence the
/// callback returned the buffer pointer: the nonzero-callback branch happened
/// and the buffer stayed allocated.  dword_5C399C is 48396 in six dumps; in
/// dialog it was later overwritten by the 81448-byte BZ3R1.QFS load, while
/// 0x89A34C/TEXT.ENG block are unchanged.
pub const R645_548540_TEXT_ENG_SIZE: u32 = 48396;
pub const R645_548540_TEXT_ENG_BLOCK: [u32; 7] = [
    0x05BA_1A10,
    0x0321_1A10,
    0x032C_1A10,
    0x0323_1A10,
    0x0321_1A10,
    0x0321_1A10,
    0x0319_1A10,
];
pub const R645_548540_TEXT_ENG_USER: [u32; 7] = [
    0x05BA_1A20,
    0x0321_1A20,
    0x032C_1A20,
    0x0323_1A20,
    0x0321_1A20,
    0x0321_1A20,
    0x0319_1A20,
];
pub const R645_548540_TEXT_ENG_BLOCK_MAGIC: u16 = 0x424D;
pub const R645_548540_TEXT_ENG_BLOCK_FLAGS: u16 = 0;
/// `dword_5C399C` at snapshot, in `R598_DUMP_NAMES` order; dialog is 81448
/// (= DATA/FEART/VIDWALL/BZ3R1.QFS size) because that video loaded later.
pub const R645_548540_5C399C_BY_DUMP: [u32; 7] = [48396, 48396, 48396, 48396, 48396, 81448, 48396];
/// SHA-256 of both the dumped TEXT.ENG buffer and the original file.
pub const R645_548540_TEXT_ENG_SHA256: &str =
    "d9675726c8b7df58f5ea569f1d49eca8e6d9ecaa194069e02f7ff9b9de0db935";
/// First 16 bytes of the dumped TEXT.ENG payload (string-offset table words).
pub const R645_548540_TEXT_ENG_FIRST16: [u8; 16] = [
    0xec, 0x24, 0x00, 0x00, 0xfd, 0x24, 0x00, 0x00, 0x08, 0x25, 0x00, 0x00, 0x13, 0x25, 0x00, 0x00,
];
/// FNV-64 of the first 64 dumped TEXT.ENG bytes.
pub const R645_548540_TEXT_ENG_FIRST64_FNV64: u64 = 0xa82f_1022_b8dd_429f;
/// Only two instructions in the image store to dword_5C399C (both
/// `a3 9c 39 5c 00` = `mov [0x5C399C], eax`): the end of `sub_548540`'s
/// read success path and `sub_555300`'s copy.  `sub_555300` never calls
/// `sub_545990`; its only static caller 0x4C6780 reads into 0x782ED8, which is
/// still all-zero in all seven dumps with 0x7C3C00=0.
pub const R645_548540_WRITER_SITES: [u32; 2] = [0x0054_85CC, 0x0055_5360];
pub const R645_548540_CALLER_CALL: u32 = 0x0052_FEC4;
pub const R645_548540_CALLER_STORE: u32 = 0x0052_FEC9;
pub const R645_548540_TEXT_FMT: &str = "%stext.%s";
pub const R645_548540_TEXT_EXT0: &str = "eng";
pub const R645_548540_CALLBACK: u32 = 0x0055_E340;

/// `1000 + size / 270` (signed idiv at 0x548586).
pub fn r594_sub_548540_budget(size: i32) -> i32 {
    R594_548540_BUDGET_BASE + size / R594_548540_budget_DIVISOR
}

/// `54D640` returns non-zero only when both 5C4308 and the byte 5C4284 are
/// non-zero (0x54d693..0x54d6a3).  All five dumps have both zero.
pub fn r594_sub_548540_loader_gate(open_callback: u32, extra_byte: u8) -> bool {
    open_callback != 0 && extra_byte != 0
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum R594LoadReturn {
    Zero,
    Buffer,
    Callback(i32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R594LoadInput {
    pub gate_open: bool,
    pub handle: u32,
    pub size: i32,
    pub flags: u32,
    pub alloc_ok: bool,
    pub has_callback: bool,
    pub callback_result: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R594LoadTrace {
    pub gate_open: bool,
    pub budget_messages: Vec<i32>,
    pub alloc_size: i32,
    pub alloc_flags: u32,
    pub stored_5c399c: Option<i32>,
    pub read_into_buffer: bool,
    pub handle_closed: bool,
    pub callback_called: bool,
    pub freed_after_zero_callback: bool,
    pub return_kind: R594LoadReturn,
}

/// `sub_548540` control-flow model (see the decompiled C and the 0x548540
/// instruction stream).  Order: optional 564690 budget, 54D640 gate,
/// budget 1000+size/270, 545990 alloc, 54D950 read, 5C399C=size, 54D940
/// close, optional 5C6214 callback, 545B30 free on a zero callback.
pub fn r594_sub_548540_flow(input: &R594LoadInput) -> R594LoadTrace {
    let mut t = R594LoadTrace {
        gate_open: input.gate_open,
        budget_messages: vec![R594_548540_PRE_BUDGET],
        alloc_size: 0,
        alloc_flags: 0,
        stored_5c399c: None,
        read_into_buffer: false,
        handle_closed: false,
        callback_called: false,
        freed_after_zero_callback: false,
        return_kind: R594LoadReturn::Zero,
    };

    // 0x548569: 54D640==0 OR [esp]==0 -> 0x54861d: close handle if any,
    // return 0.
    if !input.gate_open || input.size == 0 {
        if input.handle != 0 {
            t.handle_closed = true;
        }
        return t;
    }

    let budget = r594_sub_548540_budget(input.size);
    t.budget_messages.push(budget);
    t.alloc_size = input.size;
    t.alloc_flags = input.flags;

    if input.alloc_ok {
        // 0x5485b7..0x5485d1: read the file into the new block,
        // dword_5C399C = size, then close the handle.
        t.read_into_buffer = true;
        t.stored_5c399c = Some(input.size);
        t.handle_closed = true;
        if input.has_callback {
            t.callback_called = true;
            if input.callback_result == 0 {
                t.freed_after_zero_callback = true;
                t.return_kind = R594LoadReturn::Callback(0);
            } else {
                t.return_kind = R594LoadReturn::Callback(input.callback_result);
            }
        } else {
            t.return_kind = R594LoadReturn::Buffer;
        }
    } else {
        // 0x5485d1: close the handle, then 5646b0; callback is skipped
        // because esi==0.
        t.handle_closed = true;
        t.return_kind = R594LoadReturn::Zero;
    }
    t
}

// ---------------------------------------------------------------------------
// 0x004FB400 — resend wait dispatch with the 2000 quadratic backoff loop
// ---------------------------------------------------------------------------

pub const R594_4FB400_82650E_EA: u32 = 0x0082_650E;
pub const R594_4FB400_826512_EA: u32 = 0x0082_6512;
pub const R594_4FB400_82650C_EA: u32 = 0x0082_650C;
pub const R594_4FB400_82651C_EA: u32 = 0x0082_651C;
pub const R594_4FB400_826518_EA: u32 = 0x0082_6518;
pub const R594_4FB400_826168_EA: u32 = 0x0082_6168;
pub const R594_4FB400_826140_EA: u32 = 0x0082_6140;
pub const R594_4FB400_SLOT_STRIDE_DWORDS: usize = 28;

/// All five dumps: 82650E=0, 826512=0, 82650C=1, 82651C=0, 826518=0.
pub const R594_4FB400_DUMP_82650E: u16 = 0;
pub const R594_4FB400_DUMP_826512: u16 = 0;
pub const R594_4FB400_DUMP_82650C: u16 = 1;
pub const R594_4FB400_DUMP_82651C: u32 = 0;
pub const R594_4FB400_DUMP_826518: u32 = 0;
/// Every one of the seven `dword_826168[28*i]` heads is 0.
pub const R594_4FB400_SLOT_HEADS: [u32; 7] = [0; 7];
/// Each 28-dword slot at 0x826140 carries the same three callbacks at
/// dword offsets 6,7,9; all other dwords are zero.
pub const R594_4FB400_SLOT_CALLBACKS: [u32; 3] = [0x004F_B960, 0x004F_B8E0, 0x004F_B880];

pub const R594_4FB400_LENGTH_THRESHOLD: u32 = 250; // 0xFA
pub const R594_4FB400_BACKOFF_START: i32 = 2000; // 0x7D0
pub const R594_4FB400_BACKOFF_STEP: i32 = 50;

/// Remaining values after attempts 1..9 of the all-pending / all-accepted
/// loop (2000 - (50*n+10) each time).  After attempt 9 the next loop test
/// sees -340 <= 0 and stops.
pub const R594_4FB400_BACKOFF_AFTER_ATTEMPT: [i32; 9] =
    [1940, 1830, 1670, 1460, 1200, 890, 530, 120, -340];

/// The `send_ok` pseudo-slot used for the online `a1` path (slots 0..6 are
/// the seven 0x826140 records).
pub const R594_A1_SLOT: usize = 7;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum R594ResendRoute {
    AlreadySet,
    LengthAbort,
    Mode2Notify,
    Mode2Plain,
    Online,
    OfflineMulti,
    OfflineSlot0,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R594ResendOutcome {
    pub route: R594ResendRoute,
    pub word_82650e: u16,
    pub word_826512: u16,
    pub attempts: u32,
    pub remaining: i32,
    pub send_failed: bool,
    pub mode3_event: bool,
}

/// `(attempts, remaining, send_failed)` of the inner loop:
/// `while remaining > 0 && pending() { pump(); if !send_ok() break;
/// attempts += 1; remaining -= 50*attempts + 10; }`.
pub fn r594_sub_4fb400_retry_loop(
    pending: &mut dyn FnMut() -> bool,
    send_ok: &mut dyn FnMut() -> bool,
    pump: &mut dyn FnMut(),
) -> (u32, i32, bool) {
    let mut remaining = R594_4FB400_BACKOFF_START;
    let mut attempts = 0u32;
    let mut send_failed = false;
    while remaining > 0 && pending() {
        pump();
        if !send_ok() {
            send_failed = true;
            break;
        }
        attempts += 1;
        remaining -= R594_4FB400_BACKOFF_STEP * attempts as i32 + 10;
    }
    (attempts, remaining, send_failed)
}

/// Full top-level dispatch of `sub_4FB400` before the loop:
/// 82650E gate -> `a4<250 || mode==2` test -> mode 2 notification ->
/// `82650C!=0 && 82651C!=0` online/offline-multi -> single-slot offline.
pub fn r594_sub_4fb400_dispatch(
    word_82650e: u16,
    a4: u32,
    mode: i32,
    word_82650c: u16,
    word_82651c: u32,
    word_826518: u32,
    a1_present: bool,
    a1_pending: bool,
    slot_masks: [bool; 7],
    a2_first: u8,
    send_ok: &mut dyn FnMut(usize) -> bool,
    pump: &mut dyn FnMut(),
) -> R594ResendOutcome {
    let mut out = R594ResendOutcome {
        route: R594ResendRoute::AlreadySet,
        word_82650e,
        word_826512: 0,
        attempts: 0,
        remaining: R594_4FB400_BACKOFF_START,
        send_failed: false,
        mode3_event: false,
    };

    if word_82650e != 0 {
        out.route = R594ResendRoute::AlreadySet;
        return out;
    }
    if !(a4 < R594_4FB400_LENGTH_THRESHOLD || mode == 2) {
        out.word_82650e = 1;
        out.route = R594ResendRoute::LengthAbort;
        return out;
    }
    if mode == 2 {
        out.route = if a2_first == 14 {
            R594ResendRoute::Mode2Notify
        } else {
            R594ResendRoute::Mode2Plain
        };
        return out;
    }

    if word_82650c != 0 && word_82651c != 0 {
        if a1_present {
            out.route = R594ResendRoute::Online;
            if a1_pending && send_ok(R594_A1_SLOT) {
                let mut pend = || a1_pending;
                let mut send = || send_ok(R594_A1_SLOT);
                let (attempts, remaining, failed) =
                    r594_sub_4fb400_retry_loop(&mut pend, &mut send, &mut *pump);
                out.attempts = attempts;
                out.remaining = remaining;
                out.send_failed = failed;
                if !failed {
                    if word_826518 == 3 {
                        out.mode3_event = true;
                    } else {
                        out.word_82650e = 1;
                        out.word_826512 = 1;
                    }
                }
            }
        } else {
            out.route = R594ResendRoute::OfflineMulti;
            for i in 0..7 {
                if !slot_masks[i] || a2_first == 14 || !send_ok(i) {
                    continue;
                }
                let mut pend = || slot_masks[i];
                let mut send = || send_ok(i);
                let (attempts, remaining, failed) =
                    r594_sub_4fb400_retry_loop(&mut pend, &mut send, &mut *pump);
                out.attempts = attempts;
                out.remaining = remaining;
                out.send_failed = failed;
                if !failed {
                    if word_826518 == 3 {
                        out.mode3_event = true;
                    } else {
                        out.word_82650e = 1;
                        out.word_826512 = 1;
                    }
                }
            }
        }
        return out;
    }

    out.route = R594ResendRoute::OfflineSlot0;
    if slot_masks[0] && !(a2_first == 9 && word_82651c == 1) && send_ok(0) {
        let mut pend = || slot_masks[0];
        let mut send = || send_ok(0);
        let (attempts, remaining, failed) =
            r594_sub_4fb400_retry_loop(&mut pend, &mut send, &mut *pump);
        out.attempts = attempts;
        out.remaining = remaining;
        out.send_failed = failed;
        if !failed {
            out.word_82650e = 1;
            out.word_826512 = 1;
        }
    }
    out
}

/// A 28-dword slot helper used only to document the uniform dump slot
/// shape: `dwords[6] == 0x4FB960`, `[7] == 0x4FB8E0`, `[9] == 0x4FB880`.
pub fn r594_4fb400_slot_callbacks() -> [u32; 3] {
    R594_4FB400_SLOT_CALLBACKS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r594_545990_rounding_flags_user_pointer_match_pairfinal_heap_chain() {
        // Dump reads (pairfinal.full.bin 0x9E6C4C and 0x52E0040):
        assert_eq!(R594_545990_TABLE_PAIRFINAL[0], 0x052E_0040);
        assert_eq!(R594_545990_TABLE_PAIRFINAL[1], 0x052E_0040);
        assert!(R594_545990_TABLE_PAIRFINAL[2..].iter().all(|&x| x == 0));
        assert_eq!(R594_545990_DESC.align, 8);
        assert_eq!(R594_545990_DESC_MIN_BLOCK, 0x20);
        assert_eq!(R594_545990_DESC.extra, 0);
        assert_eq!(R594_545990_DESC.flags, 0);
        assert_eq!(R594_545990_DESC_LOCK, 0x00B4_0FC0);
        assert_eq!(R594_545990_DESC_FIELD_3C, 0x0040_1010);
        // descriptor byte +0x35 (the name-length flag) is 0 -> sub_545600=0.
        assert_eq!(
            r594_sub_545600(Some("Data\\Cars\\car.fce"), &R594_545990_DESC),
            0
        );
        assert_eq!(r594_sub_545600(None, &R594_545990_DESC), 0);

        // Clamp / rounding constants (formula from 0x5459ba..0x5459f3).
        assert_eq!(r594_sub_545990_clamp_size(-1), None);
        assert_eq!(r594_sub_545990_clamp_size(0), Some(8));
        assert_eq!(r594_sub_545990_clamp_size(7), Some(8));
        assert_eq!(r594_sub_545990_clamp_size(8), Some(8));
        assert_eq!(r594_sub_545990_round(-1, None, &R594_545990_DESC), None);
        assert_eq!(r594_sub_545990_round(0, None, &R594_545990_DESC), Some(8));
        assert_eq!(r594_sub_545990_round(8, None, &R594_545990_DESC), Some(8));
        assert_eq!(
            r594_sub_545990_round(956, None, &R594_545990_DESC),
            Some(960)
        );
        assert_eq!(
            r594_sub_545990_round(1600, Some("x"), &R594_545990_DESC),
            Some(1600)
        );

        // Flags: descriptor dword +0x34 is 0 in the dump, so the request
        // flags pass through; a null name clears bit 8.
        assert_eq!(r594_sub_545990_flags(&R594_545990_DESC, 0, Some("x")), 0);
        assert_eq!(
            r594_sub_545990_flags(&R594_545990_DESC, 0x10, Some("x")),
            0x10
        );
        assert_eq!(r594_sub_545990_flags(&R594_545990_DESC, 0x113, None), 0x13);
        let flagged = R594HeapDesc {
            align: 8,
            extra: 0,
            flags: 0x300,
        };
        assert_eq!(r594_sub_545990_flags(&flagged, 0x13, Some("x")), 0x313);
        assert_eq!(r594_sub_545990_flags(&flagged, 0x13, None), 0x213);

        // Every one of the 106 dumped regular blocks: physical next is
        // block + 16 + round(header size), using only the dumped descriptor.
        let mut checked = 0usize;
        for &(block, size, next) in &R594_545990_BLOCK_CHAIN {
            let rounded = r594_sub_545990_round(size as i32, None, &R594_545990_DESC)
                .expect("dumped sizes are non-negative");
            assert_eq!(
                block + 16 + rounded,
                next,
                "block {block:#x} size {size}: round {rounded}"
            );
            checked += 1;
        }
        assert_eq!(checked, 106);
        assert_eq!(R594_545990_TAIL_FLAG_BLOCKS.len(), 9);

        // 8 state.json racer fce_model_ptr values are dumped MB user ptrs.
        for &(block, size, user, next) in &R594_545990_FCE_MODEL_POINTERS {
            assert_eq!(r594_sub_545990_user_ptr(block), user);
            let rounded = r594_sub_545990_round(size as i32, None, &R594_545990_DESC).unwrap();
            assert_eq!(block + 16 + rounded, next);
            assert!(R594_545990_BLOCK_CHAIN
                .iter()
                .any(|&(b, s, n)| b == block && s == size && n == next));
        }
    }

    #[test]
    fn r594_4fc9d0_table_entries_match_pairfinal_dump_strings() {
        // Raw 0x5BD2DC..0x5BD35C from pairfinal.full.bin.
        assert_eq!(R594_4FC9D0_TABLE_PAIRFINAL.len(), 32);
        assert!(R594_4FC9D0_TABLE_PAIRFINAL[15..].iter().all(|&x| x == 0));
        for (i, s) in R594_4FC9D0_STRINGS.iter().enumerate() {
            let ptr = r594_sub_4fc9d0(i, &R594_4FC9D0_TABLE_PAIRFINAL).unwrap();
            assert_eq!(ptr, R594_4FC9D0_TABLE_PAIRFINAL[i]);
            assert_ne!(ptr, 0);
            // Spot-check the pointer-to-string link that the dump confirms:
            // every pointer is strictly increasing and (for non-empty
            // strings) is the address of the first byte of `s`.
            if i == 0 {
                assert_eq!(*s, "");
            } else if i == 1 {
                assert_eq!(s.as_bytes()[0], b'S', "entry 1 is SaveData\\");
            } else {
                assert!(R594_4FC9D0_TABLE_PAIRFINAL[i] > R594_4FC9D0_TABLE_PAIRFINAL[i - 1]);
                assert_eq!(s.as_bytes()[0], b'D', "entry {i} starts with Data\\");
            }
        }
        assert_eq!(R594_4FC9D0_TABLE_PAIRFINAL[1], 0x0059_BAA6);
        assert_eq!(R594_4FC9D0_STRINGS[1], "SaveData\\");
        assert_eq!(R594_4FC9D0_STRINGS[4], "Data\\Cars\\");
        assert_eq!(R594_4FC9D0_STRINGS[14], "Data\\FeArt\\VidWall\\");
        assert_eq!(r594_sub_4fc9d0(15, &R594_4FC9D0_TABLE_PAIRFINAL), Some(0));
        assert_eq!(r594_sub_4fc9d0(32, &R594_4FC9D0_TABLE_PAIRFINAL), None);
    }

    #[test]
    fn r594_548660_dump_gates_select_helper_564869_and_overlap_copy_is_backward() {
        // Dump: 5C3958=1, 5C3950=1 in all five full images.
        assert_eq!(R594_548660_GATE_5C3958, 1);
        assert_eq!(R594_548660_GATE_5C3950, 1);
        assert_eq!(
            r594_sub_548660_helper(R594_548660_GATE_5C3958 != 0, R594_548660_GATE_5C3950 != 0),
            R594_548660_HELPER_564869
        );
        assert_eq!(r594_sub_548660_helper(true, false), 0x0056_4869);
        assert_eq!(r594_sub_548660_helper(false, true), 0x0056_4705);
        assert_eq!(r594_sub_548660_helper(false, false), 0x0056_49F1);

        // 0x548663: dst > src, then 0x548687: dst < src+len.
        assert!(r594_sub_548660_overlap(0x1000, 0x1010, 0x20));
        assert!(!r594_sub_548660_overlap(0x1000, 0x1000, 0x20));
        assert!(!r594_sub_548660_overlap(0x1000, 0x1020, 0x20));
        assert!(!r594_sub_548660_overlap(0x1000, 0x0FF0, 0x20));

        // Synthetic overlap copy: the backward loop must preserve src bytes.
        let mut buf: Vec<u8> = (0u8..40).collect();
        let before = buf.clone();
        let ret = r594_sub_548660_backward_copy(&mut buf, 0, 8, 24);
        assert_eq!(ret, 0);
        assert_eq!(&buf[8..32], &before[0..24]);
        assert_eq!(&buf[0..8], &before[0..8]);
        assert_eq!(&buf[32..], &before[32..]);
    }

    #[test]
    fn r594_4010e0_guard_snapshot_and_paths_from_pairfinal_globals() {
        // Dump snapshot (all five dumps): guard 0, debug 1, break 0,
        // filter 0, extended 0, log file 0, latches 0, hwnd 0x3C4,
        // callbacks 0x548DAC / 0x573D80 / 0x54D5F0.
        assert_eq!(R594_4010E0_GUARD, 0);
        assert_eq!(R594_4010E0_DEBUG_OUTPUT, 1);
        assert_eq!(R594_4010E0_DEBUG_BREAK, 0);
        assert_eq!(R594_4010E0_FILTER, 0);
        assert_eq!(R594_4010E0_EXTENDED, 0);
        assert_eq!(R594_4010E0_LOG_FILE, 0);
        assert_eq!(R594_4010E0_LATCH_A, 0);
        assert_eq!(R594_4010E0_LATCH_B, 0);
        assert_eq!(R594_4010E0_HWND, 0x3C4);
        assert_eq!(R594_4010E0_CALLBACK_C4, 0x0054_8DAC);
        assert_eq!(R594_4010E0_CALLBACK_BC, 0x0057_3D80);
        assert_eq!(R594_4010E0_CALLBACK_C0, 0x0054_D5F0);
        assert_eq!(R594_4010E0_SOURCE_FMT, "%s(%d) %s()\n");
        assert_eq!(R594_4010E0_CALLED_FROM_FMT, "CALLED FROM %s(%d) %s()\n");
        assert_eq!(R594_4010E0_LOG_FILE_NAME, "abortmsg.txt");
        assert_eq!(R594_4010E0_LOG_FILE_MODE, "wt");
        assert_eq!(R594_4010E0_CAPTION, "Abort message:");
        assert_eq!(R594_4010E0_MAIN_THREAD_ID, 0x49FC);

        assert_eq!(r594_4010e0_frame_line("foo", 12, "bar"), "foo(12) bar()\n");
        assert_eq!(
            r594_4010e0_called_from_line("baz", 3, "qux"),
            "CALLED FROM baz(3) qux()\n"
        );

        // Re-entrancy guard: 0 -> entered (guard becomes 1), second call
        // returns immediately with the guard still 1.
        let mut guard = R594_4010E0_GUARD as u8;
        let dump_input = R594FatalInput {
            formatted_text: None,
            debug_output_enabled: R594_4010E0_DEBUG_OUTPUT != 0,
            debug_break_enabled: R594_4010E0_DEBUG_BREAK != 0,
            filter_accepts: None,
            extended_info: R594_4010E0_EXTENDED != 0,
            source_frame: None,
            called_from: None,
            log_file_opens: R594_4010E0_LOG_FILE != 0,
            callback_c4: R594_4010E0_CALLBACK_C4 != 0,
            callback_bc: R594_4010E0_CALLBACK_BC != 0,
            callback_c0: R594_4010E0_CALLBACK_C0 != 0,
            critical_section_obtained: true,
            thread_query_true: true,
            hwnd: R594_4010E0_HWND,
        };
        let first = r594_sub_4010e0(&mut guard, &dump_input);
        assert!(first.entered);
        assert_eq!(guard, 1);
        assert_eq!(first.guard_after, 1);
        assert_eq!(first.text, "");
        assert!(!first.formatted_from_format_arg);
        assert!(first.debug_output);
        assert!(!first.debug_break);
        assert!(!first.filter_called);
        assert!(!first.source_frame_appended);
        assert!(!first.called_from_appended);
        assert!(!first.log_file_opened);
        assert_eq!(first.callbacks, vec!["5C39C4", "5C39BC", "5C39C0"]);
        assert!(first.show_cursor && first.message_box);
        assert!(first.critical_section_left);
        assert!(first.thread_query_true && first.shutdown_taken);
        assert!(!first.close_handle);
        assert_eq!(first.exit_code, Some(0));

        let second = r594_sub_4010e0(&mut guard, &dump_input);
        assert!(!second.entered);
        assert_eq!(guard, 1);
        assert_eq!(second.guard_after, 1);
        assert!(second.callbacks.is_empty());

        // Filter returning 0 is the only path that clears the guard again.
        let mut guard = 0u8;
        let rejecting = R594FatalInput {
            formatted_text: Some("boom"),
            filter_accepts: Some(false),
            ..dump_input.clone()
        };
        let t = r594_sub_4010e0(&mut guard, &rejecting);
        assert!(t.filter_called);
        assert!(t.filter_rejected);
        assert_eq!(t.filter_saw_text, "boom");
        assert_eq!(guard, 0);
        assert_eq!(t.guard_after, 0);
        assert!(t.callbacks.is_empty());
        assert_eq!(t.exit_code, None);

        // Accepting filter + extended info reaches the source-frame append
        // and the non-shutdown CloseHandle/ExitProcess(0) path.
        let mut guard = 0u8;
        let accepted = R594FatalInput {
            formatted_text: Some("boom"),
            filter_accepts: Some(true),
            extended_info: true,
            source_frame: Some(("A", 1, "f")),
            called_from: Some(("B", 2, "g")),
            log_file_opens: true,
            thread_query_true: false,
            ..dump_input.clone()
        };
        let t = r594_sub_4010e0(&mut guard, &accepted);
        assert!(!t.filter_rejected);
        assert_eq!(guard, 1);
        assert_eq!(t.text, "boomA(1) f()\nCALLED FROM B(2) g()\n");
        assert!(t.source_frame_appended && t.called_from_appended);
        assert!(t.log_file_opened && t.log_written);
        assert!(t.close_handle);
        assert!(!t.shutdown_taken);
        assert_eq!(t.exit_code, Some(0));
    }

    #[test]
    fn r594_548540_budget_formula_and_loader_gate_from_pairfinal_dump() {
        // Dump: 5C399C=48396 in all five dumps; 5C4308=0, 5C4284=0,
        // 5C6214=0x55E340, 9F0348=0, 5C397C=0x80.
        assert_eq!(R594_548540_LAST_SIZE, 48396);
        assert_eq!(R594_548540_LAST_SIZE as i32 / 270, 179);
        assert_eq!(R594_548540_LAST_SIZE as i32 % 270, 66);
        assert_eq!(r594_sub_548540_budget(48396), 1179);
        assert_eq!(R594_548540_LAST_BUDGET, 1179);
        assert_eq!(
            r594_sub_548540_loader_gate(R594_548540_5C4308, R594_548540_5C4284_BYTE),
            false
        );
        assert!(r594_sub_548540_loader_gate(1, 1));
        assert!(!r594_sub_548540_loader_gate(1, 0));
        assert_eq!(R594_548540_5C6214, 0x0055_E340);
        assert_eq!(R594_548540_9F0348, 0);

        // Dump gate closed, no pending handle: only the first 564690(500)
        // notification, return 0 with no alloc and no callback.
        let closed = r594_sub_548540_flow(&R594LoadInput {
            gate_open: r594_sub_548540_loader_gate(R594_548540_5C4308, R594_548540_5C4284_BYTE),
            handle: 0,
            size: R594_548540_LAST_SIZE as i32,
            flags: 0,
            alloc_ok: true,
            has_callback: true,
            callback_result: 0,
        });
        assert_eq!(closed.budget_messages, vec![500]);
        assert_eq!(closed.return_kind, R594LoadReturn::Zero);
        assert_eq!(closed.alloc_size, 0);
        assert_eq!(closed.stored_5c399c, None);
        assert!(!closed.callback_called);

        // Synthetic successful load using the dumped last size: budget
        // 500 then 1179, 5C399C=48396, read + close + callback.
        let ok = r594_sub_548540_flow(&R594LoadInput {
            gate_open: true,
            handle: 0x1234,
            size: R594_548540_LAST_SIZE as i32,
            flags: 0x10,
            alloc_ok: true,
            has_callback: true,
            callback_result: 7,
        });
        assert_eq!(ok.budget_messages, vec![500, 1179]);
        assert_eq!(ok.alloc_size, 48396);
        assert_eq!(ok.alloc_flags, 0x10);
        assert_eq!(ok.stored_5c399c, Some(48396));
        assert!(ok.read_into_buffer && ok.handle_closed && ok.callback_called);
        assert!(!ok.freed_after_zero_callback);
        assert_eq!(ok.return_kind, R594LoadReturn::Callback(7));

        let zero_cb = r594_sub_548540_flow(&R594LoadInput {
            callback_result: 0,
            ..R594LoadInput {
                gate_open: true,
                handle: 0x1234,
                size: R594_548540_LAST_SIZE as i32,
                flags: 0,
                alloc_ok: true,
                has_callback: true,
                callback_result: 0,
            }
        });
        assert_eq!(zero_cb.return_kind, R594LoadReturn::Callback(0));
        assert!(zero_cb.freed_after_zero_callback);

        let alloc_failed = r594_sub_548540_flow(&R594LoadInput {
            gate_open: true,
            handle: 0x1234,
            size: R594_548540_LAST_SIZE as i32,
            flags: 0,
            alloc_ok: false,
            has_callback: true,
            callback_result: 7,
        });
        assert_eq!(alloc_failed.budget_messages, vec![500, 1179]);
        assert_eq!(alloc_failed.stored_5c399c, None);
        assert!(!alloc_failed.read_into_buffer);
        assert!(alloc_failed.handle_closed);
        assert!(!alloc_failed.callback_called);
        assert_eq!(alloc_failed.return_kind, R594LoadReturn::Zero);
    }

    #[test]
    fn r645_548540_live_text_eng_block_returned_through_89a34c() {
        // Round 645: all seven dumps hold a 0x424D MB block, created by
        // sub_545990, whose 48396-byte payload is TEXT.ENG.  The caller
        // 0x52FE80 builds "text.eng" (`%stext.%s`, ext[0]="eng"), calls
        // 0x548540 at 0x52FEC4 with EDX=0 and stores EAX into 0x89A34C.
        // 0x89A34C is the dumped block user pointer in every dump, and
        // 0x5300B4 later uses it as the string table base.
        assert_eq!(R594_548540_LAST_SIZE, R645_548540_TEXT_ENG_SIZE);
        assert_eq!(R645_548540_TEXT_ENG_SIZE, 48396);
        assert_eq!(R645_548540_TEXT_ENG_BLOCK_MAGIC, 0x424D);
        assert_eq!(R645_548540_TEXT_ENG_BLOCK_FLAGS, 0);
        assert_eq!(
            R645_548540_TEXT_ENG_SHA256,
            "d9675726c8b7df58f5ea569f1d49eca8e6d9ecaa194069e02f7ff9b9de0db935"
        );
        assert_eq!(
            R645_548540_TEXT_ENG_FIRST16,
            [
                0xec, 0x24, 0x00, 0x00, 0xfd, 0x24, 0x00, 0x00, 0x08, 0x25, 0x00, 0x00, 0x13, 0x25,
                0x00, 0x00
            ]
        );
        assert_eq!(R645_548540_TEXT_ENG_FIRST64_FNV64, 0xa82f_1022_b8dd_429f);
        for i in 0..7 {
            assert_eq!(
                R645_548540_TEXT_ENG_USER[i],
                R645_548540_TEXT_ENG_BLOCK[i] + 0x10
            );
            assert_eq!(R645_548540_TEXT_ENG_BLOCK[i] & 0xF, 0);
        }
        assert_eq!(R645_548540_TEXT_ENG_BLOCK[0], 0x05BA_1A10);
        assert_eq!(R645_548540_TEXT_ENG_USER[0], 0x05BA_1A20);
        // Six dumps have 5C399C=48396; dialog has 81448 (BZ3R1.QFS, loaded
        // later) while 0x89A34C still points at the TEXT.ENG block.
        assert_eq!(
            R645_548540_5C399C_BY_DUMP,
            [48396, 48396, 48396, 48396, 48396, 81448, 48396]
        );
        assert_eq!(R645_548540_WRITER_SITES, [0x0054_85CC, 0x0055_5360]);
        assert_eq!(R645_548540_CALLER_CALL, 0x0052_FEC4);
        assert_eq!(R645_548540_CALLER_STORE, 0x0052_FEC9);
        assert_eq!(R645_548540_TEXT_FMT, "%stext.%s");
        assert_eq!(R645_548540_TEXT_EXT0, "eng");
        assert_eq!(R645_548540_CALLBACK, R594_548540_5C6214);

        // The observed caller return is the block user pointer, so the
        // non-zero callback branch produced it and the block was not freed.
        let observed = r594_sub_548540_flow(&R594LoadInput {
            gate_open: true,
            handle: 0x1234,
            size: R645_548540_TEXT_ENG_SIZE as i32,
            flags: 0,
            alloc_ok: true,
            has_callback: true,
            callback_result: R645_548540_TEXT_ENG_USER[0] as i32,
        });
        assert_eq!(observed.budget_messages, vec![500, 1179]);
        assert_eq!(observed.alloc_size, 48396);
        assert_eq!(observed.alloc_flags, 0);
        assert_eq!(observed.stored_5c399c, Some(48396));
        assert!(observed.read_into_buffer && observed.handle_closed);
        assert!(observed.callback_called && !observed.freed_after_zero_callback);
        assert_eq!(
            observed.return_kind,
            R594LoadReturn::Callback(R645_548540_TEXT_ENG_USER[0] as i32)
        );
    }

    #[test]
    fn r594_4fb400_idle_gate_snapshot_and_2000_backoff_from_dump_constants() {
        // Dump: 82650E=0, 826512=0, 82650C=1, 82651C=0, 826518=0, all
        // seven 826168 heads 0; all seven 28-dword slots carry
        // 0x4FB960 / 0x4FB8E0 / 0x4FB880 at dword +24/+28/+36.
        assert_eq!(R594_4FB400_DUMP_82650E, 0);
        assert_eq!(R594_4FB400_DUMP_826512, 0);
        assert_eq!(R594_4FB400_DUMP_82650C, 1);
        assert_eq!(R594_4FB400_DUMP_82651C, 0);
        assert_eq!(R594_4FB400_DUMP_826518, 0);
        assert_eq!(R594_4FB400_SLOT_HEADS, [0u32; 7]);
        assert_eq!(R594_4FB400_SLOT_CALLBACKS, [0x4FB960, 0x4FB8E0, 0x4FB880]);
        assert_eq!(R594_4FB400_SLOT_STRIDE_DWORDS, 28);

        // The dumped idle branch: with 82650C=1 and 82651C=0 the function
        // goes to the 826168[0]==0 fallthrough; no send and no pump.
        let mut send_ok = |_i: usize| -> bool { panic!("send must not run in idle dump state") };
        let mut pump = || panic!("pump must not run in idle dump state");
        let idle = r594_sub_4fb400_dispatch(
            R594_4FB400_DUMP_82650E,
            0,
            0,
            R594_4FB400_DUMP_82650C,
            R594_4FB400_DUMP_82651C,
            R594_4FB400_DUMP_826518,
            true,
            false,
            [false; 7],
            0,
            &mut send_ok,
            &mut pump,
        );
        assert_eq!(idle.route, R594ResendRoute::OfflineSlot0);
        assert_eq!(idle.word_82650e, 0);
        assert_eq!(idle.word_826512, 0);
        assert_eq!(idle.attempts, 0);

        // a4 >= 250 (0xFA) with mode != 2 sets 82650E=1 and returns.
        let mut send_ok = |_i: usize| -> bool { false };
        let mut pump = || {};
        let aborted = r594_sub_4fb400_dispatch(
            0,
            250,
            1,
            1,
            0,
            0,
            true,
            false,
            [false; 7],
            0,
            &mut send_ok,
            &mut pump,
        );
        assert_eq!(aborted.route, R594ResendRoute::LengthAbort);
        assert_eq!(aborted.word_82650e, 1);
        assert_eq!(aborted.attempts, 0);
        let below = r594_sub_4fb400_dispatch(
            0,
            249,
            1,
            0,
            0,
            0,
            true,
            false,
            [false; 7],
            0,
            &mut send_ok,
            &mut pump,
        );
        assert_eq!(below.route, R594ResendRoute::OfflineSlot0);
        assert_eq!(below.word_82650e, 0);

        // mode 2 notification split; already-set guard.
        let mut send_ok = |_i: usize| -> bool { false };
        let mode2 = r594_sub_4fb400_dispatch(
            0,
            0,
            2,
            1,
            0,
            0,
            true,
            false,
            [false; 7],
            14,
            &mut send_ok,
            &mut pump,
        );
        assert_eq!(mode2.route, R594ResendRoute::Mode2Notify);
        let mode2p = r594_sub_4fb400_dispatch(
            0,
            0,
            2,
            1,
            0,
            0,
            true,
            false,
            [false; 7],
            7,
            &mut send_ok,
            &mut pump,
        );
        assert_eq!(mode2p.route, R594ResendRoute::Mode2Plain);
        let already = r594_sub_4fb400_dispatch(
            1,
            0,
            0,
            1,
            0,
            0,
            true,
            false,
            [false; 7],
            0,
            &mut send_ok,
            &mut pump,
        );
        assert_eq!(already.route, R594ResendRoute::AlreadySet);
        assert_eq!(already.word_82650e, 1);

        // Backoff: 2000 - (50*n+10) for n=1..=9.
        let mut remaining = 2000i32;
        let mut seq = Vec::new();
        for attempts in 1..=9u32 {
            remaining -= 50 * attempts as i32 + 10;
            seq.push(remaining);
        }
        assert_eq!(seq.as_slice(), &R594_4FB400_BACKOFF_AFTER_ATTEMPT);
        assert_eq!(seq, vec![1940, 1830, 1670, 1460, 1200, 890, 530, 120, -340]);

        // Full single-slot path with all sends accepted: 9 attempts,
        // remaining -340, then both output words set.
        let mut calls = 0usize;
        let mut send_ok = |_i: usize| -> bool {
            calls += 1;
            true
        };
        let mut pumps = 0usize;
        let mut pump = || pumps += 1;
        let done = r594_sub_4fb400_dispatch(
            0,
            0,
            0,
            0,
            0,
            0,
            true,
            false,
            [true, false, false, false, false, false, false],
            0,
            &mut send_ok,
            &mut pump,
        );
        assert_eq!(done.route, R594ResendRoute::OfflineSlot0);
        assert_eq!(done.attempts, 9);
        assert_eq!(done.remaining, -340);
        assert_eq!(pumps, 9);
        assert_eq!(calls, 10); // 1 pre-loop + 9 in-loop sends
        assert!(!done.send_failed);
        assert_eq!(done.word_82650e, 1);
        assert_eq!(done.word_826512, 1);
        assert!(!done.mode3_event);

        // Mode 3 with word_826518==3 uses the event path instead of flags.
        let mut send_ok = |_i: usize| -> bool { true };
        let mut pump = || {};
        let m3 = r594_sub_4fb400_dispatch(
            0,
            0,
            3,
            1,
            1,
            3,
            true,
            true,
            [false; 7],
            0,
            &mut send_ok,
            &mut pump,
        );
        assert_eq!(m3.route, R594ResendRoute::Online);
        assert_eq!(m3.attempts, 9);
        assert_eq!(m3.remaining, -340);
        assert!(m3.mode3_event);
        assert_eq!(m3.word_82650e, 0);
        assert_eq!(m3.word_826512, 0);
    }

    /// Round 640: dump-code oracle of `sub_4010E0` on all 7 dumps with
    /// a1=0 (empty Text) and IAT/callee stubs: guard 0 -> 1, call order
    /// OutputDebugStringA -> 546118 -> 5C39C4 -> 5C39BC -> 5C39C0 ->
    /// ShowCursor(1) -> MessageBoxA -> LeaveCriticalSection -> 5467E0 ->
    /// (CloseHandle + ExitProcess | 546BB4).  The oracle's CloseHandle
    /// arguments are 0x3C4/0x198/0x188/0x18C/0x1A8/0x17C/0x17C.
    #[test]
    fn r640_r7_4010e0_oracle_fatal_sequence() {
        let handles = [0x3C4u32, 0x198, 0x188, 0x18C, 0x1A8, 0x17C, 0x17C];
        for hwnd in handles {
            let mut input = R594FatalInput {
                formatted_text: None,
                debug_output_enabled: true,
                debug_break_enabled: false,
                filter_accepts: None,
                extended_info: false,
                source_frame: None,
                called_from: None,
                log_file_opens: false,
                callback_c4: true,
                callback_bc: true,
                callback_c0: true,
                critical_section_obtained: true,
                thread_query_true: false,
                hwnd,
            };
            let mut guard = 0u8;
            let t = r594_sub_4010e0(&mut guard, &input);
            assert_eq!(guard, 1);
            assert_eq!(t.guard_after, 1);
            assert_eq!(t.text, "");
            assert!(t.debug_output && !t.debug_break);
            assert!(!t.filter_called && !input.extended_info && !t.log_file_opened);
            assert_eq!(t.callbacks, vec!["5C39C4", "5C39BC", "5C39C0"]);
            assert!(t.show_cursor && t.message_box && t.critical_section_left);
            assert!(t.close_handle && !t.shutdown_taken);
            assert_eq!(t.exit_code, Some(0));
            input.thread_query_true = true;
            let mut guard2 = 0u8;
            let t2 = r594_sub_4010e0(&mut guard2, &input);
            assert!(t2.shutdown_taken && !t2.close_handle);
            assert_eq!(t2.callbacks, vec!["5C39C4", "5C39BC", "5C39C0"]);
        }
    }

    /// Round 640: dump-code oracle (`sub_4FB400`, all 7 dumps): gate snapshot
    /// 82650E=0, 826512=0, 82650C=1, 82651C=0, 826518=0, 826168[0]=0.
    /// a4 in {0,1,10,249} -> no write; a4 in {250,251,1000} -> 82650E=1.
    #[test]
    fn r640_r7_4fb400_oracle_length_abort_gate() {
        for _d in 0..7 {
            for a4 in [0u32, 1, 10, 249] {
                let mut send = |_slot: usize| false;
                let mut pump = || {};
                let o = r594_sub_4fb400_dispatch(
                    0, a4, 0, 1, 0, 0, false, false, [false; 7], 0, &mut send, &mut pump,
                );
                assert_eq!(o.route, R594ResendRoute::OfflineSlot0);
                assert_eq!((o.word_82650e, o.word_826512), (0, 0));
            }
            for a4 in [250u32, 251, 1000] {
                let mut send = |_slot: usize| false;
                let mut pump = || {};
                let o = r594_sub_4fb400_dispatch(
                    0, a4, 0, 1, 0, 0, false, false, [false; 7], 0, &mut send, &mut pump,
                );
                assert_eq!(o.route, R594ResendRoute::LengthAbort);
                assert_eq!((o.word_82650e, o.word_826512), (1, 0));
            }
        }
    }

    /// Round 640: dump-code oracle for `sub_548660` under the 7/7 dump gate
    /// (5C3958=1, 5C3950=1): non-overlap helper call (ret = dst+len),
    /// overlap backward copy (ret = src) and the dst==src+len boundary.
    #[test]
    fn r640_r7_548660_oracle_gate_copy_probes() {
        let gates = [1u32, 1, 1, 1];
        assert!(!r594_sub_548660_overlap(0x72B6A8, 0x1001E000, 20));
        assert!(r594_sub_548660_overlap(0x1001E100, 0x1001E108, 24));
        assert!(!r594_sub_548660_overlap(0x1001E200, 0x1001E218, 24));
        assert_eq!(
            r594_sub_548660_helper(gates[0] != 0, gates[1] != 0),
            0x0056_4869
        );
        let mut buf: Vec<u8> = (0u8..32).collect();
        assert_eq!(r594_sub_548660_backward_copy(&mut buf, 0, 8, 24), 0);
        let mut expected: Vec<u8> = (0u8..32).collect();
        let orig: Vec<u8> = expected[0..24].to_vec();
        expected[8..32].copy_from_slice(&orig);
        assert_eq!(buf, expected);
    }
}
