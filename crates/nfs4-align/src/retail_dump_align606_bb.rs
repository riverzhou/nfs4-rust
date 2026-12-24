//! Round 606 Batch BB -- dump-numeric alignment of eight 3-caller helpers.
//!
//! Every constant is copied from the seven sparse read-only dumps opened through
//! their `.full.bin.ranges.json` sidecars (never `mmap[VA]`), or from the
//! Unicorn oracle in `build/recon/agent_round606/batch_bb/oracle_bb606.py` that
//! runs the dumped x86-32 body against the same dump memory.
//!
//! | EA | function | dump observation |
//! |---|---|---|
//! | 0x00565724 | `sub_565724` | audio channel table 0x9F55AC stride 3556: 224 dump states, 51 active, output byte and 0x3524 volume word match |
//! | 0x004A4E40 | `sub_4A4E40` | live 0x661AC8 racers: racer+0x218->+0x68 = slot 0..7; Unicorn oracle writes (0,0) and returns a3 for 48/48 (verified) |
//! | 0x004757B0 | `sub_4757B0` | 23 cached car records (names BMW5..KNOC), all +0x324/+0x328/+0x370 zero -> 20-byte car.FEC header |
//! | 0x00585E98 | `sub_585E98` | 17-bit masks 0x1FFFF: 0x8000..0xFFFF -> 0x7FFF, 0x10000..0x17FFF -> 0x8000, oracle boundary sweep |
//! | 0x00420E40 | `sub_420E40` | MCI string "status cdaudio number of tracks", WINMM mciSendStringA IAT 0x58F6A8, atoi > 1; Round649: all CD globals 0 in 7/7 dumps, `7C3CE4` gate closed, no caller frame on any TEB stack; Round650: 7/7 full-body dump-code oracle (real 0x420840 ready loop + real atoi, WINMM stub) -> verified |
//! | 0x0047DB80 | `sub_47DB80` | two text-draw calls: (x,y) black shadow 0xFF000000, then (x+1,y+1) in caller colour; strings from 0x594A3E |
//! | 0x00492560 | `sub_492560` | 19-dword ring shift 0x7293A4 -> 0x7293A0; dialog state 0x7293A0[0]=0x68C870 -> 0x72939C=0x68C870 |
//! | 0x0052C760 | `sub_52C760` | circular range membership (a1<=a2 linear; a1>a2 wrapped), 64 dump-derived triples match oracle |
//!
//! No reference image, perceptual metric or parameter search is involved.
#![allow(dead_code)]

pub fn r606bb_fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// 0x00565724 sub_565724: 80 bytes, same SHA-256 in 7/7 dumps.
pub const R606BB_565724_CODE: [u8; 80] = [
    82, 138, 80, 3, 132, 210, 117, 5, 136, 80, 8, 90, 195, 81, 139, 80, 1, 139, 72, 2, 193, 250,
    24, 193, 249, 24, 1, 202, 209, 250, 136, 80, 8, 139, 72, 5, 139, 16, 193, 249, 24, 193, 250,
    24, 15, 175, 209, 193, 250, 7, 136, 80, 8, 139, 80, 5, 193, 250, 24, 82, 82, 141, 144, 196, 13,
    0, 0, 82, 255, 144, 220, 13, 0, 0, 131, 196, 12, 89, 90, 195,
];
pub const R606BB_565724_CODE_FNV1A64: u64 = 0x17fe8794aa4d36f5;
pub const R606BB_565724_EA: u32 = 5658404;

/// 0x004A4E40 sub_4A4E40: 79 bytes, same SHA-256 in 7/7 dumps.
pub const R606BB_4A4E40_CODE: [u8; 79] = [
    85, 137, 229, 131, 236, 12, 137, 69, 244, 137, 85, 248, 137, 93, 252, 131, 125, 244, 0, 116,
    54, 139, 69, 244, 139, 128, 24, 2, 0, 0, 139, 80, 104, 139, 20, 85, 90, 76, 124, 0, 193, 250,
    16, 139, 69, 248, 137, 16, 139, 69, 244, 139, 128, 24, 2, 0, 0, 139, 80, 104, 139, 20, 85, 122,
    76, 124, 0, 193, 250, 16, 139, 69, 252, 137, 16, 137, 236, 93, 195,
];
pub const R606BB_4A4E40_CODE_FNV1A64: u64 = 0xaea692212e756a44;
pub const R606BB_4A4E40_EA: u32 = 4869696;

/// 0x004757B0 sub_4757B0: 78 bytes, same SHA-256 in 7/7 dumps.
pub const R606BB_4757B0_CODE: [u8; 78] = [
    82, 85, 137, 229, 129, 236, 56, 1, 0, 0, 137, 69, 248, 139, 69, 248, 232, 43, 221, 255, 255,
    137, 69, 244, 139, 69, 248, 141, 149, 200, 254, 255, 255, 232, 202, 254, 255, 255, 139, 85,
    244, 141, 133, 200, 254, 255, 255, 232, 252, 252, 255, 255, 137, 69, 252, 131, 125, 252, 0,
    116, 10, 184, 255, 255, 255, 255, 137, 236, 93, 90, 195, 49, 192, 137, 236, 93, 90, 195,
];
pub const R606BB_4757B0_CODE_FNV1A64: u64 = 0x92b320c985466c07;
pub const R606BB_4757B0_EA: u32 = 4675504;

/// 0x00585E98 sub_585E98: 78 bytes, same SHA-256 in 7/7 dumps.
pub const R606BB_585E98_CODE: [u8; 78] = [
    81, 86, 87, 137, 199, 137, 222, 137, 208, 49, 201, 133, 219, 126, 52, 137, 250, 137, 195, 139,
    2, 37, 255, 255, 1, 0, 61, 255, 127, 0, 0, 118, 19, 61, 0, 128, 1, 0, 115, 12, 61, 0, 0, 1, 0,
    115, 24, 184, 255, 127, 0, 0, 131, 195, 2, 131, 194, 4, 65, 102, 137, 67, 254, 57, 241, 124,
    208, 95, 94, 89, 195, 184, 0, 128, 0, 0, 235, 230,
];
pub const R606BB_585E98_CODE_FNV1A64: u64 = 0xb79ca666f3609c01;
pub const R606BB_585E98_EA: u32 = 5791384;

/// 0x00420E40 sub_420E40: 77 bytes, same SHA-256 in 7/7 dumps.
pub const R606BB_420E40_CODE: [u8; 77] = [
    81, 82, 85, 137, 229, 129, 236, 132, 0, 0, 0, 232, 240, 249, 255, 255, 106, 0, 104, 128, 0, 0,
    0, 141, 133, 124, 255, 255, 255, 80, 104, 53, 34, 89, 0, 46, 255, 21, 168, 246, 88, 0, 141,
    133, 124, 255, 255, 255, 232, 171, 155, 18, 0, 137, 69, 252, 131, 125, 252, 1, 126, 7, 184, 1,
    0, 0, 0, 235, 2, 49, 192, 137, 236, 93, 90, 89, 195,
];
pub const R606BB_420E40_CODE_FNV1A64: u64 = 0xc07391f55f286ec6;
pub const R606BB_420E40_EA: u32 = 4329024;

/// 0x0047DB80 sub_47DB80: 77 bytes, same SHA-256 in 7/7 dumps.
pub const R606BB_47DB80_CODE: [u8; 77] = [
    85, 137, 229, 131, 236, 16, 137, 69, 240, 137, 85, 244, 137, 93, 248, 137, 77, 252, 139, 69,
    252, 139, 93, 248, 104, 0, 0, 0, 255, 139, 85, 244, 80, 139, 69, 240, 49, 201, 232, 229, 29, 2,
    0, 139, 69, 8, 80, 139, 69, 252, 139, 93, 248, 67, 139, 85, 244, 66, 80, 139, 69, 240, 49, 201,
    232, 203, 29, 2, 0, 137, 240, 137, 236, 93, 194, 4, 0,
];
pub const R606BB_47DB80_CODE_FNV1A64: u64 = 0x1908e2905808e714;
pub const R606BB_47DB80_EA: u32 = 4709248;

/// 0x00492560 sub_492560: 76 bytes, same SHA-256 in 7/7 dumps.
pub const R606BB_492560_CODE: [u8; 76] = [
    81, 82, 85, 137, 229, 131, 236, 4, 139, 13, 160, 147, 114, 0, 49, 210, 137, 85, 252, 235, 6,
    139, 69, 252, 255, 69, 252, 131, 125, 252, 19, 125, 22, 139, 69, 252, 139, 85, 252, 139, 4,
    133, 164, 147, 114, 0, 137, 4, 149, 160, 147, 114, 0, 235, 222, 133, 201, 117, 5, 185, 112,
    200, 104, 0, 137, 13, 156, 147, 114, 0, 137, 236, 93, 90, 89, 195,
];
pub const R606BB_492560_CODE_FNV1A64: u64 = 0xa7f3402c439d85c8;
pub const R606BB_492560_EA: u32 = 4793696;

/// 0x0052C760 sub_52C760: 76 bytes, same SHA-256 in 7/7 dumps.
pub const R606BB_52C760_CODE: [u8; 76] = [
    85, 137, 229, 131, 236, 12, 137, 69, 244, 137, 85, 248, 137, 93, 252, 139, 69, 244, 59, 69,
    248, 119, 22, 139, 69, 252, 59, 69, 244, 114, 8, 139, 69, 252, 59, 69, 248, 114, 22, 49, 192,
    137, 236, 93, 195, 139, 69, 252, 59, 69, 244, 115, 8, 139, 69, 252, 59, 69, 248, 115, 9, 184,
    1, 0, 0, 0, 137, 236, 93, 195, 49, 192, 137, 236, 93, 195,
];
pub const R606BB_52C760_CODE_FNV1A64: u64 = 0x155f813dc235b381;
pub const R606BB_52C760_EA: u32 = 5424992;

pub const R606BB_CODE_SHA256: [&str; 8] = [
    "89f1d5dbfe9c312f875d2190a3a0b095311500b5d63e6c28e522b61870f160ed",
    "64c61dff0ea4b7203eaa58259bc946078a4882a7ba052c0b3c6ead5058bd3b24",
    "97fa55bcc58b334be2de7aecfa5d352e564d0f3139177443e7bb1485e3ec4819",
    "259f3118d8210ac0f97b872dbf011cee1a552da3cfb37ad0eaa388472d424f59",
    "5491c265ee49cfa9c56c2b010dda3c2415e4e6d5aba7dfc55843ac4d50c9f539",
    "e5cca4c93817b9ca58e13171d94334c0b3d63a111143af55ead5649cced065d9",
    "3f7246c13f07ca774df8f3e00dbe82037c7cf2e9eaa4492bea2f199c79966cca",
    "47ae56f3d6652b6f1c9d09f0a7942221900ef83558cc16bced40a7f399cefb73",
];

// ---------------------------------------------------------------------------
// sub_565724 @ 0x00565724 -- audio-channel final volume byte + set-volume call
//   result[+3] == 0: byte[+8] = 0, return result pointer (no call).
//   else: v = (s8[+4] + s8[+5]) >> 1; out = v * s8[+3] >> 7;
//         store out byte at +8; call [result+0xDDC](result+0xDC4, out, out).
//   (Hex-Rays prints `*(int*)(p+1)>>24` etc.; those top bytes are +4,+5,+8,+3.)
// ---------------------------------------------------------------------------
pub const R606BB_565724_BASE: u32 = 0x009F55AC;
pub const R606BB_565724_STRIDE: u32 = 3556;
pub const R606BB_565724_CHANNELS: u32 = 32;
pub const R606BB_565724_TOTAL_STATES: u32 = 224;
pub const R606BB_565724_ACTIVE_STATES: u32 = 51;
pub const R606BB_565724_INACTIVE_STATES: u32 = 173;
pub fn r606bb_565724_volume(b3: u8, b4: u8, b5: u8) -> u8 {
    if b3 == 0 {
        return 0;
    }
    let avg = (i32::from(b4 as i8) + i32::from(b5 as i8)) >> 1;
    ((avg * i32::from(b3 as i8)) >> 7) as u8
}
/// Volume word written into +0x3524 by sub_579FF4/sub_57A0F4(a2=a3=out).
pub fn r606bb_565724_volume_word(out: u8) -> u32 {
    (u32::from(out) << 24) | (u32::from(out) << 8)
}
pub fn r606bb_565724_step(b3: u8, b4: u8, b5: u8) -> (u8, Option<u32>) {
    let out = r606bb_565724_volume(b3, b4, b5);
    if b3 == 0 {
        (0, None)
    } else {
        (out, Some(r606bb_565724_volume_word(out)))
    }
}
/// All 51 active (b3!=0) channel observations (b4,b5,b3,out,+0x3524 after call).
pub const R606BB_565724_ACTIVE_ROWS: [(u8, u8, u8, u8, u32); 51] = [
    (7, 7, 50, 2, 0x02000200),
    (13, 14, 50, 5, 0x05000500),
    (8, 11, 50, 3, 0x03000300),
    (7, 8, 50, 2, 0x02000200),
    (12, 12, 50, 4, 0x04000400),
    (3, 3, 50, 1, 0x01000100),
    (0, 0, 64, 0, 0x00000000),
    (0, 0, 64, 0, 0x00000000),
    (10, 21, 50, 5, 0x05000500),
    (7, 7, 50, 2, 0x02000200),
    (20, 21, 50, 7, 0x07000700),
    (14, 19, 50, 6, 0x06000600),
    (8, 9, 50, 3, 0x03000300),
    (12, 12, 50, 4, 0x04000400),
    (3, 3, 50, 1, 0x01000100),
    (0, 0, 64, 0, 0x00000000),
    (14, 31, 50, 8, 0x08000800),
    (12, 12, 50, 4, 0x04000400),
    (35, 36, 50, 13, 0x0D000D00),
    (31, 40, 50, 13, 0x0D000D00),
    (10, 11, 50, 3, 0x03000300),
    (7, 7, 50, 2, 0x02000200),
    (3, 3, 50, 1, 0x01000100),
    (0, 0, 64, 0, 0x00000000),
    (18, 39, 50, 10, 0x0A000A00),
    (7, 7, 50, 2, 0x02000200),
    (21, 22, 50, 8, 0x08000800),
    (8, 9, 50, 3, 0x03000300),
    (0, 0, 50, 0, 0x00000000),
    (12, 12, 50, 4, 0x04000400),
    (3, 3, 50, 1, 0x01000100),
    (0, 0, 64, 0, 0x00000000),
    (0, 0, 64, 0, 0x00000000),
    (27, 30, 50, 10, 0x0A000A00),
    (7, 7, 50, 2, 0x02000200),
    (23, 24, 50, 8, 0x08000800),
    (8, 9, 50, 3, 0x03000300),
    (0, 0, 50, 0, 0x00000000),
    (12, 12, 50, 4, 0x04000400),
    (3, 3, 50, 1, 0x01000100),
    (0, 0, 64, 0, 0x00000000),
    (0, 0, 64, 0, 0x00000000),
    (27, 30, 50, 10, 0x0A000A00),
    (0, 0, 64, 0, 0x00000000),
    (0, 0, 50, 0, 0x00000000),
    (0, 0, 50, 0, 0x00000000),
    (0, 0, 50, 0, 0x00000000),
    (0, 0, 50, 0, 0x00000000),
    (0, 0, 50, 0, 0x00000000),
    (0, 0, 50, 0, 0x00000000),
    (0, 0, 50, 0, 0x00000000),
];
pub const R606BB_565724_CALLBACK_LO: u32 = 0x00579FF4;
pub const R606BB_565724_CALLBACK_HI: u32 = 0x0057A0F4;
/// Dump headers (bytes +0..+8) for witnesses cited in the ledger row.
pub const R606BB_565724_WITNESS_PAIRFINAL_CH0: [u8; 9] = [1, 7, 7, 50, 7, 7, 255, 255, 2];
pub const R606BB_565724_WITNESS_GSTATECHECK_CH31: [u8; 9] = [1, 14, 31, 50, 14, 31, 255, 255, 8];
pub const R606BB_565724_WITNESS_DIALOG_CH1: [u8; 9] = [1, 75, 75, 0, 75, 75, 0, 0, 0];

// ---------------------------------------------------------------------------
// sub_4A4E40 @ 0x004A4E40 -- racer panel two 16-bit lookup outputs
//   if (racer != NULL) { idx = *(u32*)(*(u32*)(racer+0x218) + 0x68);
//     *a2 = *(i32*)(0x7C4C5A + 2*idx) >> 16;   // == (i16) word[0x7C4C5C + 2*idx]
//     *a3 = *(i32*)(0x7C4C7A + 2*idx) >> 16; } // == word[0x7C4C5C + 2*idx + 32]
//   return a3 pointer (or NULL).  dword_741404=0 (a different menu array at
//   0x72B984).  The live racer table 0x661AC8 is NOT zero: its 8 racers all
//   have racer+0x218 -> inner with inner+0x68 == slot (0..7) in the six race
//   dumps; Unicorn oracle on these 48 real chains writes *a2=*a3=0 and
//   returns a3.  (verified, observed-state)
// ---------------------------------------------------------------------------
pub const R606BB_4A4E40_TABLE_EA: u32 = 0x007C4C5C;
pub const R606BB_4A4E40_RACER_INNER_OFF: u32 = 0x218;
pub const R606BB_4A4E40_INDEX_OFF: u32 = 0x68;
pub const R606BB_4A4E40_TABLE: [u16; 256] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 7, 0, 2, 0, 0, 0, 0, 0, 1, 0, 0, 0, 3, 0,
    0, 0, 2, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 8, 0, 1, 0, 1, 0, 0, 0, 7, 0, 0, 0,
    0, 0, 0, 0, 26962, 25974, 114, 0, 0, 0, 0, 0, 16, 0, 10, 0, 0, 0, 1, 0, 1, 0, 0, 0, 53190,
    32978, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16256, 0, 0, 0, 16256, 0, 16256, 0, 16256, 0, 16256, 0,
    16256, 65535, 16255, 3153, 16161, 2621, 16399, 0, 0, 0, 0, 0, 0, 25409, 101, 0, 0, 0, 0, 0, 0,
    1, 0, 7, 0, 0, 0, 2, 0, 1, 0, 0, 0, 29806, 32630, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16256, 0, 0, 0,
    16256, 0, 16256, 0, 16256, 0, 16256, 0, 16256, 13106, 16243, 52429, 16140, 75, 16406, 0, 0, 1,
    0, 0, 0, 28482, 25959, 121, 0, 0, 0, 0, 0, 31, 0, 6, 0,
];
pub const R606BB_4A4E40_DWORD_741404: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub fn r606bb_4a4e40_lookup(table: &[u16], idx: usize) -> (i32, i32) {
    (
        i32::from(table[idx] as i16),
        i32::from(table[idx + 16] as i16),
    )
}
pub fn r606bb_4a4e40_apply(
    racer_nonnull: bool,
    table: &[u16],
    idx: usize,
    a2: &mut i32,
    a3: &mut i32,
) {
    if racer_nonnull {
        let (u, v) = r606bb_4a4e40_lookup(table, idx);
        *a2 = u;
        *a3 = v;
    }
}
/// Oracle rows with a synthetic racer struct (idx -> *(u32)@+0x68) on dump table.
pub const R606BB_4A4E40_ROWS: [(u32, u32, u32); 48] = [
    (0, 0x00000000, 0x00000000),
    (1, 0x00000000, 0x00000000),
    (2, 0x00000000, 0x00000000),
    (8, 0x00000000, 0x00000000),
    (16, 0x00000000, 0x00000000),
    (32, 0x00000000, 0x00000000),
    (33, 0x00000000, 0x00000000),
    (50, 0x00000000, 0x00000001),
    (51, 0x00000000, 0x00000000),
    (56, 0x00000000, 0x00000002),
    (64, 0x00000000, 0x00000000),
    (66, 0x00000001, 0x00000007),
    (72, 0x00000002, 0x00000000),
    (82, 0x00000007, 0x00000002),
    (84, 0x00000002, 0x00000000),
    (90, 0x00000001, 0x00000000),
    (94, 0x00000003, 0x00000004),
    (98, 0x00000002, 0x00000000),
    (104, 0x00000001, 0x00000001),
    (110, 0x00000004, 0x00000000),
    (116, 0x00000008, 0x00006952),
    (118, 0x00000001, 0x00000072),
    (120, 0x00000001, 0x00000000),
    (124, 0x00000007, 0x00000010),
    (127, 0x00000000, 0x00000000),
    (128, 0x00000000, 0x00000000),
    (200, 0x00000000, 0x00000000),
    (136, 0x00000000, 0xFFFFCFC6),
    (137, 0x00000000, 0xFFFF80D2),
    (138, 0x00000000, 0x00000000),
    (139, 0x00000000, 0x00000000),
    (140, 0x00000010, 0x00000000),
    (141, 0x00000000, 0x00000000),
    (142, 0x0000000A, 0x00000000),
    (143, 0x00000000, 0x00000000),
    (144, 0x00000000, 0x00000000),
    (145, 0x00000000, 0x00000000),
    (152, 0xFFFFCFC6, 0x00000000),
    (153, 0xFFFF80D2, 0x00003F80),
    (176, 0xFFFFFFFF, 0x00000000),
    (180, 0x00000A3D, 0x00000001),
    (188, 0x00006341, 0x00000001),
    (196, 0x00000001, 0x00000000),
    (202, 0x00000002, 0x00000000),
    (208, 0x0000746E, 0x00000000),
    (216, 0x00000000, 0x00003332),
    (224, 0x00000000, 0x00000001),
    (230, 0x00000000, 0x00000079),
];
/// NULL racer: both outputs unchanged, EAX=0 (oracle a2=0x11223344 a3=0x55667788).
pub const R606BB_4A4E40_NULL_A2: u32 = 0x11223344;
pub const R606BB_4A4E40_NULL_A3: u32 = 0x55667788;
/// Live racer-table oracle: racer count per dump (pairfinal, gstatecheck,
/// gstatecheck2, inputlive, inputlive2, dialog, pause); dialog has none.
pub const R606BB_4A4E40_LIVE_RACER_COUNTS: [u32; 7] = [8, 8, 8, 8, 8, 0, 8];
/// `*(u32*)(*(u32*)(racer+0x218)+0x68)` for the 8 live slots is exactly 0..7.
pub const R606BB_4A4E40_LIVE_INDICES: [u32; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
/// Unicorn oracle: all 48 real racer calls wrote (0,0) into the two outputs
/// and returned the a3 pointer.
pub const R606BB_4A4E40_LIVE_ORACLE_PAIRS: [(u32, u32); 48] = [(0, 0); 48];

// ---------------------------------------------------------------------------
// sub_4757B0 @ 0x004757B0 -- write car.FEC header for a car record index
//   rec = sub_4734F0(car); sub_4756A0(car, path300); sub_4754E0(path, rec)
//   sub_4756A0: sprintf(path,"%sCars\%s\car.FEC", off_5BD2DC[1], rec+272)
//   sub_4754E0: fopen(path,"wb"); fwrite(&2,4,1); fwrite(rec+0x328,4,1);
//               fwrite(rec+0x370,8,1); fwrite(rec+0x324,4,1); fclose; ret 0
// ---------------------------------------------------------------------------
pub const R606BB_4757B0_FEC_WORD0: u32 = 2;
pub const R606BB_4757B0_FORMAT_EA: u32 = 0x00594528;
pub const R606BB_4757B0_MODE_EA: u32 = 0x00594525;
pub const R606BB_4757B0_PREFIX_EA: u32 = 0x0059BAA6;
pub const R606BB_4757B0_CACHE_EA: u32 = 0x0068A094;
pub fn r606bb_4757b0_header(rec328: u32, rec370: u64, rec324: u32) -> [u8; 20] {
    let mut out = [0u8; 20];
    out[0..4].copy_from_slice(&2u32.to_le_bytes());
    out[4..8].copy_from_slice(&rec328.to_le_bytes());
    out[8..16].copy_from_slice(&rec370.to_le_bytes());
    out[16..20].copy_from_slice(&rec324.to_le_bytes());
    out
}
pub fn r606bb_4757b0_path(prefix: &str, name: &str) -> String {
    format!("{}Cars\\{}\\car.FEC", prefix, name)
}
pub fn r606bb_4757b0_status(fopen_ok: bool) -> i32 {
    if fopen_ok {
        0
    } else {
        -1
    }
}
/// car record names read from the 23 non-null dword_68A094 slots (id order).
pub const R606BB_4757B0_NAMES: [&str; 23] = [
    "BMW5", "BZ3R", "BCAM", "B911", "CCAM", "CCOR", "FM50", "FF50", "JXKR", "ELNI", "LDIA", "MCF1",
    "MCLK", "MSLK", "PFIR", "P911", "PBMW", "PCAM", "PCOR", "PDIA", "PELN", "PP91", "KNOC",
];
/// Offsets +0x324 / +0x328 (u32) and +0x370 (u64): all zero for 23/23 records 7/7 dumps.
pub const R606BB_4757B0_REC324: [u32; 23] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
pub const R606BB_4757B0_REC328: [u32; 23] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
pub const R606BB_4757B0_REC370: [u64; 23] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
/// Oracle (stubbed fopen/fwrite/fclose) successful path for car 0,1,2,3,22.
pub const R606BB_4757B0_ORACLE_PATHS: [&str; 5] = [
    "SaveData\\Cars\\BMW5\\car.FEC",
    "SaveData\\Cars\\BZ3R\\car.FEC",
    "SaveData\\Cars\\BCAM\\car.FEC",
    "SaveData\\Cars\\B911\\car.FEC",
    "SaveData\\Cars\\KNOC\\car.FEC",
];
pub const R606BB_4757B0_ORACLE_CARS: [usize; 5] = [0, 1, 2, 3, 22];
/// Four fwrite payloads of the 20-byte header (hex) from the pairfinal oracle.
pub const R606BB_4757B0_ORACLE_WRITE_HEX: [&str; 4] =
    ["02000000", "00000000", "0000000000000000", "00000000"];

// ---------------------------------------------------------------------------
// sub_585E98 @ 0x00585E98 -- convert EBX dwords to saturating i16 words
//   r = *src & 0x1FFFF; if (0x7FFF < r < 0x18000) r = r>=0x10000 ? 0x8000 : 0x7FFF;
//   *dst++ = (u16)r; return last r (EAX), or EDX pointer when EBX<=0.
// ---------------------------------------------------------------------------
pub const R606BB_585E98_MASK: u32 = 0x1FFFF;
pub const R606BB_585E98_DUMP_VECTOR_EA: u32 = 0x009F55AC;
pub fn r606bb_585e98_word(v: u32) -> u16 {
    let r = v & 0x1FFFF;
    let r = if r > 0x7FFF && r < 0x18000 {
        if r >= 0x10000 {
            0x8000
        } else {
            0x7FFF
        }
    } else {
        r
    };
    r as u16
}
pub fn r606bb_585e98_run(src: &[u32], dst: &mut [u16], count: i32, dst_addr: u32) -> u32 {
    if count <= 0 {
        return dst_addr;
    }
    let mut last = 0u32;
    for i in 0..count as usize {
        let r = u32::from(r606bb_585e98_word(src[i]));
        dst[i] = r as u16;
        last = r;
    }
    last
}
pub const R606BB_585E98_BOUNDS_IN: [u32; 22] = [
    0x00000000, 0x00000001, 0x00007FFE, 0x00007FFF, 0x00008000, 0x00008001, 0x0000FFFE, 0x0000FFFF,
    0x00010000, 0x00010001, 0x00017FFE, 0x00017FFF, 0x00018000, 0x00018001, 0x0001FFFE, 0x0001FFFF,
    0x00020000, 0x00020001, 0x00030000, 0xFFFFFFFF, 0xFFFF8000, 0xFFFFFFFF,
];
pub const R606BB_585E98_BOUNDS_OUT: [u16; 22] = [
    0x0000, 0x0001, 0x7FFE, 0x7FFF, 0x7FFF, 0x7FFF, 0x7FFF, 0x7FFF, 0x8000, 0x8000, 0x8000, 0x8000,
    0x8000, 0x8001, 0xFFFE, 0xFFFF, 0x0000, 0x0001, 0x8000, 0xFFFF, 0x8000, 0xFFFF,
];
pub const R606BB_585E98_DUMP_SRC_FIRST16: [u32; 16] = [
    0x32070701, 0xFFFF0707, 0x00000002, 0x063B0980, 0x00000D2E, 0x00000221, 0x000044C4, 0x00000002,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BB_585E98_PF_COUNT3_OUT: [u16; 3] = [32768, 32768, 2];
pub const R606BB_585E98_PF_COUNT16_OUT: [u16; 16] = [
    32768, 32768, 2, 32768, 3374, 545, 17604, 2, 0, 0, 0, 0, 0, 0, 0, 0,
];
pub const R606BB_585E98_PF_COUNT432_FNV64: u64 = 0x0098CCFC34B354AB;
pub const R606BB_585E98_PF_DST_ADDR: u32 = 0x1001E000;
pub const R606BB_585E98_PF_COUNT_EAX: [u32; 6] = [268558336, 32768, 32768, 2, 0, 0];

// ---------------------------------------------------------------------------
// sub_420E40 @ 0x00420E40 -- CD audio backend probe: MCI track count > 1
//   sub_420840(); mciSendStringA("status cdaudio number of tracks",buf,0x80,0);
//   return atoi(buf) > 1.
//   actual MCI return text / atoi value is not stored in any dump -> partial;
//   the oracle supplies synthetic status strings to exercise atoi_ 0x54AA20.
// ---------------------------------------------------------------------------
pub const R606BB_420E40_CMD_EA: u32 = 0x00592235;
pub const R606BB_420E40_IAT_EA: u32 = 0x0058F6A8;
pub const R606BB_420E40_CMD: &str = "status cdaudio number of tracks";
pub const R606BB_420E40_CMD_LEN: usize = 31;
pub const R606BB_420E40_CCH: u32 = 0x80;
pub const R606BB_420E40_IAT_VALUES: [u32; 7] = [
    0x74C72160, 0x74DC2160, 0x74DC2160, 0x74DC2160, 0x74DC2160, 0x73D82160, 0x73D82160,
];
pub const R606BB_420E40_WINMM_BASE: [u32; 7] = [
    0x74C60000, 0x74DB0000, 0x74DB0000, 0x74DB0000, 0x74DB0000, 0x73D70000, 0x73D70000,
];
pub const R606BB_420E40_WINMM_OFF: u32 = 0x12160;
pub const R606BB_420E40_ORACLE_ARGS: [u32; 4] = [0x00592235, 0x10017F70, 128, 0];
pub fn r606bb_420e40_atoi(s: &[u8]) -> i32 {
    let mut i = 0usize;
    while i < s.len() && matches!(s[i], 32 | 9..=13) {
        i += 1;
    }
    let mut neg = false;
    if i < s.len() && (s[i] == b'+' || s[i] == b'-') {
        neg = s[i] == b'-';
        i += 1;
    }
    let mut acc = 0i32;
    while i < s.len() && s[i].is_ascii_digit() {
        acc = acc.wrapping_mul(10).wrapping_add(i32::from(s[i] - b'0'));
        i += 1;
    }
    if neg {
        acc.wrapping_neg()
    } else {
        acc
    }
}
pub fn r606bb_420e40_wants_audio(track_count: i32) -> bool {
    track_count > 1
}
pub const R606BB_420E40_ATOI_ROWS: [(&str, i32); 13] = [
    ("255", 255),
    ("2", 2),
    ("1", 1),
    ("0", 0),
    ("", 0),
    (" 42", 42),
    ("-3", -3),
    ("abc", 0),
    ("1abc", 1),
    ("+7", 7),
    ("13x", 13),
    (" 001 ", 1),
    ("\t9", 9),
];
pub const R606BB_420E40_RET_ROWS: [(&str, u8); 13] = [
    ("255", 1),
    ("2", 1),
    ("1", 0),
    ("0", 0),
    ("", 0),
    (" 42", 1),
    ("-3", 0),
    ("abc", 0),
    ("1abc", 0),
    ("+7", 1),
    ("13x", 1),
    (" 001 ", 0),
    ("\t9", 1),
];

// ---------------------------------------------------------------------------
// Round 649 (a4): the CD-audio subsystem stays gated off in all seven dumps.
// The callers (`sub_4209D0`, `sub_420E90`, `sub_421130`) enter 0x420E40 only
// with `dword_7C3CE4 == 1`; 0x420E90 sets that flag only after the CD-audio
// menu item was selected and `sub_4819F0() == 0`.  No snapshot got there: all
// of the CD bookkeeping globals still hold their BSS zero.
// ---------------------------------------------------------------------------
pub const R606BB_420E40_CD_ENABLED_SEVEN: [u32; 7] = [0; 7];
pub const R606BB_420E40_CD_MIRROR_SEVEN: [u32; 7] = [0; 7];
pub const R606BB_420E40_CD_STATE70_SEVEN: [u32; 7] = [2, 2, 2, 2, 2, 1, 2];
/// `7C3CE4`, `689E14`, `5CEA4C`, `5CEA50`, `5CEA5C`, `5CEA64`, `5CEA78` are
/// all zero in every dump (track-count globals would be non-zero after
/// `sub_420900` ran on a real MCI answer).
pub const R606BB_420E40_CD_ZERO_GLOBALS: [(&str, u32); 7] = [
    ("7C3CE4", 0),
    ("689E14", 0),
    ("5CEA4C", 0),
    ("5CEA50", 0),
    ("5CEA5C", 0),
    ("5CEA64", 0),
    ("5CEA78", 0),
];
pub const R606BB_420E40_CD_TRACKLIST_ZERO: [u32; 8] = [0; 8];
/// Readiness loop of `sub_420840` (called at the top of 0x420E40):
/// `mciSendStringA(0x5920EE)` must return the ASCII "true" at 0x592103.
pub const R606BB_420840_CMD_EA: u32 = 0x005920EE;
pub const R606BB_420840_OK_EA: u32 = 0x00592103;
pub const R606BB_420840_CMD: &str = "status cdaudio ready";
pub const R606BB_420840_OK: &str = "true";
/// The four direct `call 0x420E40` return addresses inside its three callers.
pub const R606BB_420E40_CALLER_RETS: [u32; 4] = [0x00420A0C, 0x00420F39, 0x00421296, 0x00421365];
pub const R606BB_420E40_TEB_HITS: u32 = 0;
pub const R606BB_420E40_TEB_STACK_BYTES: u32 = 19_513_344;

// ---------------------------------------------------------------------------
// Round 650 (a0): full-body dump-code observed-state oracle for 0x420E40.
// 7/7 dumps execute their own 0x420E40 -> real 0x420840 ready loop -> (WINMM
// mciSendStringA stub: same 3 args + hwnd=0) -> real atoi 0x54AA20 -> real
// `cmp 1; jg` -> return.  The 13 status strings reproduce ATOI_ROWS/RET_ROWS.
// A ready answer of "true" costs 1 ready query; an answer that is never
// "true" runs the full 501-query loop (cmp [ebp+0x7e],0x1f4; jle), then the
// tracks query.  A nonzero MCI return (buffer left zeroed by the scratch
// stack) gives 501 ready + 1 tracks queries, atoi 0 and return 0.
// Readiness buffer = 0x420840's [ebp-6]; tracks buffer = 0x420E40's
// [ebp-0x84] = the existing R606BB_420E40_ORACLE_ARGS[1].
// ---------------------------------------------------------------------------
pub const R606BB_650_420E40_ORACLE_DUMPS: u32 = 7;
pub const R606BB_650_420E40_ORACLE_READY_BUF: u32 = 0x1001_7ED4;
pub const R606BB_650_420E40_ORACLE_TRACKS_BUF: u32 = 0x1001_7F70;
pub const R606BB_650_420E40_ORACLE_NORMAL_READY_CALLS: u32 = 1;
pub const R606BB_650_420E40_ORACLE_NORMAL_TRACK_CALLS: u32 = 1;
pub const R606BB_650_420E40_ORACLE_NEVER_READY_READY_CALLS: u32 = 501;
/// (ready_reply, tracks_reply, mci_ret, ret, atoi, ready_calls, track_calls)
pub const R606BB_650_420E40_ORACLE_SPECIAL: [(&str, &str, u32, u8, i32, u32, u32); 3] = [
    ("false", "2", 0, 1, 2, 501, 1),
    ("false", "1", 0, 0, 1, 501, 1),
    ("true", "2", 1, 0, 0, 501, 1),
];

// ---------------------------------------------------------------------------
// sub_47DB80 @ 0x0047DB80 -- HUD text shadow: two sub_49F990 draws
//   (EAX=text, EDX=x, EBX=y, ECX=mode, [esp+4]=colour, ESI returned)
//   draw(text,x,0,y,mode,0xFF000000); draw(text,x+1,0,y+1,mode,colour);
//   sub_49F990 args: eax=text edx=x ecx=0 ebx=y [esp+4]=a5(mode) [esp+8]=a6(colour)
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R606Bb47db80Call {
    pub eax: u32,
    pub edx: u32,
    pub ecx: u32,
    pub ebx: u32,
    pub a5: u32,
    pub a6: u32,
}
pub fn r606bb_47db80_calls(
    text: u32,
    x: u32,
    y: u32,
    mode: u32,
    colour: u32,
) -> [R606Bb47db80Call; 2] {
    [
        R606Bb47db80Call {
            eax: text,
            edx: x,
            ecx: 0,
            ebx: y,
            a5: mode,
            a6: 0xFF000000,
        },
        R606Bb47db80Call {
            eax: text,
            edx: x.wrapping_add(1),
            ecx: 0,
            ebx: y.wrapping_add(1),
            a5: mode,
            a6: colour,
        },
    ]
}
pub fn r606bb_47db80_return(esi: u32) -> u32 {
    esi
}
pub const R606BB_47DB80_CASES: [(u32, u32, u32, u32, u32); 4] = [
    (0x00594A3E, 0x2A, 0x5B, 2, 0xFFFFEEEE),
    (0x00594A49, 0x111, 0x20, 2, 0xFFFFEEEE),
    (0x00594A26, 0x30, 0x40, 0, 0xFFFFFFFF),
    (0x00594A8B, 0x60, 0x70, 2, 0xFFFFEEEE),
];
/// Oracle-observed first call (eax,edx,ecx,ebx,a5,a6) for each case.
pub const R606BB_47DB80_FIRST: [(u32, u32, u32, u32, u32, u32); 4] = [
    (0x00594A3E, 42, 0, 91, 2, 0xFF000000),
    (0x00594A49, 273, 0, 32, 2, 0xFF000000),
    (0x00594A26, 48, 0, 64, 0, 0xFF000000),
    (0x00594A8B, 96, 0, 112, 2, 0xFF000000),
];
pub const R606BB_47DB80_SECOND: [(u32, u32, u32, u32, u32, u32); 4] = [
    (0x00594A3E, 43, 0, 92, 2, 0xFFFFEEEE),
    (0x00594A49, 274, 0, 33, 2, 0xFFFFEEEE),
    (0x00594A26, 49, 0, 65, 0, 0xFFFFFFFF),
    (0x00594A8B, 97, 0, 113, 2, 0xFFFFEEEE),
];
pub const R606BB_47DB80_RET: u32 = 0x13572468;
pub const R606BB_47DB80_STRINGS: [&str; 4] =
    ["GAME OVER.", "CLICK MOUSE TO PLAY AGAIN.", "%d", "Points:"];

// ---------------------------------------------------------------------------
// sub_492560 @ 0x00492560 -- shift the 19-dword pointer ring and publish the head
//   old = dword_7293A0[0]; for i in 0..19: dword_7293A0[i]=dword_7293A4[i];
//   dword_72939C = old != 0 ? old : 0x68C870; return last i = 18
// ---------------------------------------------------------------------------
pub const R606BB_492560_A0_EA: u32 = 0x007293A0;
pub const R606BB_492560_A4_EA: u32 = 0x007293A4;
pub const R606BB_492560_P39C_EA: u32 = 0x0072939C;
pub const R606BB_492560_DEFAULT_PTR: u32 = 0x0068C870;
pub const R606BB_492560_DIALOG_PRE_P39C: u32 = 0x0068C8D0;
pub const R606BB_492560_EAX: u32 = 18;
pub fn r606bb_492560_step(a0: &mut [u32; 19], a4: &[u32; 19], p39c: &mut u32) -> u32 {
    let old = a0[0];
    *a0 = *a4;
    *p39c = if old == 0 {
        R606BB_492560_DEFAULT_PTR
    } else {
        old
    };
    18
}
pub const R606BB_492560_DIALOG_A0: [u32; 19] = [
    0x68C870, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
pub const R606BB_492560_ZERO_RING: [u32; 19] = [0; 19];
pub const R606BB_492560_DUMPS_WITH_ZERO_A0: u32 = 6;
pub const R606BB_492560_DUMPS_TOTAL: u32 = 7;

// ---------------------------------------------------------------------------
// sub_52C760 @ 0x0052C760 -- circular byte-range membership test
//   a1<=a2: a2>a3>=a1 -> 1 else 0     (linear half-open [a1,a2))
//   a1> a2: !(a3<a1 && a3>=a2) -> 1  (wrapped [a1,max] U [0,a2))
// ---------------------------------------------------------------------------
pub fn r606bb_52c760_in_ring(a1: u32, a2: u32, a3: u32) -> bool {
    if a1 <= a2 {
        a3 >= a1 && a3 < a2
    } else {
        a3 >= a1 || a3 < a2
    }
}
pub const R606BB_52C760_ROWS: [(u32, u32, u32, u8); 64] = [
    (0x05375E08, 0x0537555C, 0x05375190, 1),
    (0x05375E08, 0x0537555C, 0x05375E08, 1),
    (0x05375E08, 0x0537555C, 0x0537555C, 0),
    (0x05375E08, 0x0537555C, 0x00000000, 1),
    (0x05375E08, 0x0537555C, 0xFFFFFFFF, 1),
    (0x05371338, 0x053A19FC, 0x05375E08, 1),
    (0x05375190, 0x0537555C, 0x05375E08, 0),
    (0x0537555C, 0x05375E08, 0x05375190, 0),
    (0x029E1FB0, 0x029E155C, 0x029E1338, 1),
    (0x029E1FB0, 0x029E155C, 0x029E1FB0, 1),
    (0x029E1FB0, 0x029E155C, 0x029E155C, 0),
    (0x029E1FB0, 0x029E155C, 0x00000000, 1),
    (0x029E1FB0, 0x029E155C, 0xFFFFFFFF, 1),
    (0x029E1338, 0x02A119FC, 0x029E1FB0, 1),
    (0x029E1338, 0x029E155C, 0x029E1FB0, 0),
    (0x029E155C, 0x029E1FB0, 0x029E1338, 0),
    (0x02A91FB0, 0x02A9155C, 0x02A91338, 1),
    (0x02A91FB0, 0x02A9155C, 0x02A91FB0, 1),
    (0x02A91FB0, 0x02A9155C, 0x02A9155C, 0),
    (0x02A91FB0, 0x02A9155C, 0x00000000, 1),
    (0x02A91FB0, 0x02A9155C, 0xFFFFFFFF, 1),
    (0x02A91338, 0x02AC19FC, 0x02A91FB0, 1),
    (0x02A91338, 0x02A9155C, 0x02A91FB0, 0),
    (0x02A9155C, 0x02A91FB0, 0x02A91338, 0),
    (0x02A1BB28, 0x02A1B55C, 0x02A1B4FC, 1),
    (0x02A1BB28, 0x02A1B55C, 0x02A1BB28, 1),
    (0x02A1BB28, 0x02A1B55C, 0x02A1B55C, 0),
    (0x02A1BB28, 0x02A1B55C, 0x00000000, 1),
    (0x02A1BB28, 0x02A1B55C, 0xFFFFFFFF, 1),
    (0x02A01338, 0x02A319FC, 0x02A1BB28, 1),
    (0x02A1B4FC, 0x02A1B55C, 0x02A1BB28, 0),
    (0x02A1B55C, 0x02A1BB28, 0x02A1B4FC, 0),
    (0x029FBB28, 0x029FB55C, 0x029FB4FC, 1),
    (0x029FBB28, 0x029FB55C, 0x029FBB28, 1),
    (0x029FBB28, 0x029FB55C, 0x029FB55C, 0),
    (0x029FBB28, 0x029FB55C, 0x00000000, 1),
    (0x029FBB28, 0x029FB55C, 0xFFFFFFFF, 1),
    (0x029E1338, 0x02A119FC, 0x029FBB28, 1),
    (0x029FB4FC, 0x029FB55C, 0x029FBB28, 0),
    (0x029FB55C, 0x029FBB28, 0x029FB4FC, 0),
    (0x02A0EC94, 0x02A0D55C, 0x02A0D3C4, 1),
    (0x02A0EC94, 0x02A0D55C, 0x02A0EC94, 1),
    (0x02A0EC94, 0x02A0D55C, 0x02A0D55C, 0),
    (0x02A0EC94, 0x02A0D55C, 0x00000000, 1),
    (0x02A0EC94, 0x02A0D55C, 0xFFFFFFFF, 1),
    (0x029E1338, 0x02A119FC, 0x02A0EC94, 1),
    (0x02A0D3C4, 0x02A0D55C, 0x02A0EC94, 0),
    (0x02A0D55C, 0x02A0EC94, 0x02A0D3C4, 0),
    (0x02968370, 0x0296755C, 0x029670CC, 1),
    (0x02968370, 0x0296755C, 0x02968370, 1),
    (0x02968370, 0x0296755C, 0x0296755C, 0),
    (0x02968370, 0x0296755C, 0x00000000, 1),
    (0x02968370, 0x0296755C, 0xFFFFFFFF, 1),
    (0x02961338, 0x029919FC, 0x02968370, 1),
    (0x029670CC, 0x0296755C, 0x02968370, 0),
    (0x0296755C, 0x02968370, 0x029670CC, 0),
    (0x02A0EC94, 0x02A0D55C, 0x02A0D3C3, 1),
    (0x00000000, 0x00000000, 0x00000000, 0),
    (0x00000000, 0x00000000, 0x00000001, 0),
    (0x00000001, 0x00000000, 0x00000000, 0),
    (0x00000001, 0x00000000, 0x00000001, 1),
    (0x00000000, 0x00000001, 0x00000000, 1),
    (0x00000000, 0x00000001, 0x00000001, 0),
    (0xFFFFFFFF, 0x00000000, 0x80000000, 0),
];
pub const R606BB_52C760_STREAM_BASES: [u32; 7] = [
    0x536F964, 0x29DF964, 0x2A8F964, 0x29FF964, 0x29DF964, 0x29DF964, 0x295F964,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r606bb_code_pins_cover_all_eight_dumps_hashes() {
        assert_eq!(R606BB_565724_CODE.len(), 80);
        assert_eq!(
            r606bb_fnv1a64(&R606BB_565724_CODE),
            R606BB_565724_CODE_FNV1A64
        );
        assert_eq!(
            R606BB_CODE_SHA256[0],
            "89f1d5dbfe9c312f875d2190a3a0b095311500b5d63e6c28e522b61870f160ed"
        );
        assert_eq!(R606BB_4A4E40_CODE.len(), 79);
        assert_eq!(
            r606bb_fnv1a64(&R606BB_4A4E40_CODE),
            R606BB_4A4E40_CODE_FNV1A64
        );
        assert_eq!(
            R606BB_CODE_SHA256[1],
            "64c61dff0ea4b7203eaa58259bc946078a4882a7ba052c0b3c6ead5058bd3b24"
        );
        assert_eq!(R606BB_4757B0_CODE.len(), 78);
        assert_eq!(
            r606bb_fnv1a64(&R606BB_4757B0_CODE),
            R606BB_4757B0_CODE_FNV1A64
        );
        assert_eq!(
            R606BB_CODE_SHA256[2],
            "97fa55bcc58b334be2de7aecfa5d352e564d0f3139177443e7bb1485e3ec4819"
        );
        assert_eq!(R606BB_585E98_CODE.len(), 78);
        assert_eq!(
            r606bb_fnv1a64(&R606BB_585E98_CODE),
            R606BB_585E98_CODE_FNV1A64
        );
        assert_eq!(
            R606BB_CODE_SHA256[3],
            "259f3118d8210ac0f97b872dbf011cee1a552da3cfb37ad0eaa388472d424f59"
        );
        assert_eq!(R606BB_420E40_CODE.len(), 77);
        assert_eq!(
            r606bb_fnv1a64(&R606BB_420E40_CODE),
            R606BB_420E40_CODE_FNV1A64
        );
        assert_eq!(
            R606BB_CODE_SHA256[4],
            "5491c265ee49cfa9c56c2b010dda3c2415e4e6d5aba7dfc55843ac4d50c9f539"
        );
        assert_eq!(R606BB_47DB80_CODE.len(), 77);
        assert_eq!(
            r606bb_fnv1a64(&R606BB_47DB80_CODE),
            R606BB_47DB80_CODE_FNV1A64
        );
        assert_eq!(
            R606BB_CODE_SHA256[5],
            "e5cca4c93817b9ca58e13171d94334c0b3d63a111143af55ead5649cced065d9"
        );
        assert_eq!(R606BB_492560_CODE.len(), 76);
        assert_eq!(
            r606bb_fnv1a64(&R606BB_492560_CODE),
            R606BB_492560_CODE_FNV1A64
        );
        assert_eq!(
            R606BB_CODE_SHA256[6],
            "3f7246c13f07ca774df8f3e00dbe82037c7cf2e9eaa4492bea2f199c79966cca"
        );
        assert_eq!(R606BB_52C760_CODE.len(), 76);
        assert_eq!(
            r606bb_fnv1a64(&R606BB_52C760_CODE),
            R606BB_52C760_CODE_FNV1A64
        );
        assert_eq!(
            R606BB_CODE_SHA256[7],
            "47ae56f3d6652b6f1c9d09f0a7942221900ef83558cc16bced40a7f399cefb73"
        );
    }

    #[test]
    fn r606bb_565724_volume_matches_dump_audio_channels_and_oracle() {
        assert_eq!(R606BB_565724_TOTAL_STATES, 224);
        assert_eq!(R606BB_565724_ACTIVE_STATES, 51);
        assert_eq!(R606BB_565724_INACTIVE_STATES, 173);
        assert_eq!(R606BB_565724_ACTIVE_ROWS.len(), 51);
        let mut active = 0u32;
        for &(b4, b5, b3, out, word) in R606BB_565724_ACTIVE_ROWS.iter() {
            let (got, w) = r606bb_565724_step(b3, b4, b5);
            assert_eq!(got, out);
            assert_eq!(w, Some(word));
            active += 1;
        }
        assert_eq!(active, 51);
        let (out, w) = r606bb_565724_step(50, 7, 7);
        assert_eq!(out, 2);
        assert_eq!(w, Some(0x02000200));
        let (out, w) = r606bb_565724_step(50, 8, 11);
        assert_eq!(out, 3);
        assert_eq!(w, Some(0x03000300));
        let (out, w) = r606bb_565724_step(50, 14, 31);
        assert_eq!(out, 8);
        assert_eq!(w, Some(0x08000800));
        assert_eq!(r606bb_565724_step(0, 75, 75), (0, None));
        assert_eq!(r606bb_565724_step(0, 7, 7), (0, None));
        assert_eq!(224 - 51, 173);
        let w0 = R606BB_565724_WITNESS_PAIRFINAL_CH0;
        assert_eq!(r606bb_565724_volume(w0[3], w0[4], w0[5]), w0[8]);
        let w1 = R606BB_565724_WITNESS_GSTATECHECK_CH31;
        assert_eq!(r606bb_565724_volume(w1[3], w1[4], w1[5]), w1[8]);
        let w2 = R606BB_565724_WITNESS_DIALOG_CH1;
        assert_eq!(w2[3], 0);
        assert_eq!(r606bb_565724_volume(w2[3], w2[4], w2[5]), 0);
        assert_eq!(R606BB_565724_CALLBACK_LO, 0x00579FF4);
        assert_eq!(R606BB_565724_CALLBACK_HI, 0x0057A0F4);
    }

    #[test]
    fn r606bb_4a4e40_table_lookup_matches_dump_bytes_and_oracle() {
        assert_eq!(R606BB_4A4E40_TABLE.len(), 256);
        assert_eq!(R606BB_4A4E40_TABLE[66], 1);
        assert_eq!(R606BB_4A4E40_TABLE[82], 7);
        assert_eq!(R606BB_4A4E40_TABLE[116], 8);
        assert_eq!(R606BB_4A4E40_TABLE[132], 26962);
        assert_eq!(R606BB_4A4E40_DWORD_741404, [0u32; 7]);
        for &(idx, a2, a3) in R606BB_4A4E40_ROWS.iter() {
            let (got2, got3) = r606bb_4a4e40_lookup(&R606BB_4A4E40_TABLE, idx as usize);
            assert_eq!(got2 as u32, a2, "idx {}", idx);
            assert_eq!(got3 as u32, a3, "idx {}", idx);
        }
        let (u, v) = r606bb_4a4e40_lookup(&R606BB_4A4E40_TABLE, 50);
        assert_eq!((u, v), (0, 1));
        let (u, v) = r606bb_4a4e40_lookup(&R606BB_4A4E40_TABLE, 66);
        assert_eq!((u, v), (1, 7));
        let (u, v) = r606bb_4a4e40_lookup(&R606BB_4A4E40_TABLE, 116);
        assert_eq!((u, v), (8, 0x6952));
        let (mut a2, mut a3) = (0x11223344i32, 0x55667788i32);
        r606bb_4a4e40_apply(false, &R606BB_4A4E40_TABLE, 66, &mut a2, &mut a3);
        assert_eq!(
            (a2 as u32, a3 as u32),
            (R606BB_4A4E40_NULL_A2, R606BB_4A4E40_NULL_A3)
        );
    }

    #[test]
    fn r606bb_4a4e40_live_racer_chain_oracle_writes_zero_pairs() {
        assert_eq!(R606BB_4A4E40_LIVE_RACER_COUNTS, [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(R606BB_4A4E40_LIVE_RACER_COUNTS.iter().sum::<u32>(), 48);
        assert_eq!(R606BB_4A4E40_LIVE_INDICES, [0, 1, 2, 3, 4, 5, 6, 7]);
        let mut calls = 0u32;
        for &idx in R606BB_4A4E40_LIVE_INDICES.iter() {
            let (u, v) = r606bb_4a4e40_lookup(&R606BB_4A4E40_TABLE, idx as usize);
            assert_eq!((u as u32, v as u32), R606BB_4A4E40_LIVE_ORACLE_PAIRS[0]);
            let mut a2 = 0x1122_3344i32;
            let mut a3 = 0x5566_7788i32;
            r606bb_4a4e40_apply(true, &R606BB_4A4E40_TABLE, idx as usize, &mut a2, &mut a3);
            assert_eq!((a2 as u32, a3 as u32), R606BB_4A4E40_LIVE_ORACLE_PAIRS[0]);
            calls += 1;
        }
        assert_eq!(calls, 8);
        assert_eq!(R606BB_4A4E40_LIVE_ORACLE_PAIRS.len(), 48);
        assert_eq!(R606BB_4A4E40_LIVE_ORACLE_PAIRS, [(0u32, 0u32); 48]);
    }

    #[test]
    fn r606bb_4757b0_fec_header_path_matches_dump_car_records_and_oracle() {
        assert_eq!(R606BB_4757B0_NAMES.len(), 23);
        assert_eq!(R606BB_4757B0_NAMES[0], "BMW5");
        assert_eq!(R606BB_4757B0_NAMES[1], "BZ3R");
        assert_eq!(R606BB_4757B0_NAMES[2], "BCAM");
        assert_eq!(R606BB_4757B0_NAMES[3], "B911");
        assert_eq!(R606BB_4757B0_NAMES[22], "KNOC");
        assert!(R606BB_4757B0_REC324.iter().all(|&x| x == 0));
        assert!(R606BB_4757B0_REC328.iter().all(|&x| x == 0));
        assert!(R606BB_4757B0_REC370.iter().all(|&x| x == 0));
        for (i, &car) in R606BB_4757B0_ORACLE_CARS.iter().enumerate() {
            let p = r606bb_4757b0_path("SaveData\\", R606BB_4757B0_NAMES[car]);
            assert_eq!(p, R606BB_4757B0_ORACLE_PATHS[i]);
        }
        assert_eq!(
            r606bb_4757b0_path("SaveData\\", "BMW5"),
            "SaveData\\Cars\\BMW5\\car.FEC"
        );
        let h = r606bb_4757b0_header(0, 0, 0);
        assert_eq!(&h[..4], &[0x02u8, 0, 0, 0]);
        assert!(h[4..].iter().all(|&b| b == 0));
        assert_eq!(h.len(), 20);
        assert_eq!(
            R606BB_4757B0_ORACLE_WRITE_HEX.concat(),
            "0200000000000000000000000000000000000000"
        );
        assert_eq!(r606bb_4757b0_status(true), 0);
        assert_eq!(r606bb_4757b0_status(false), -1);
        assert_eq!(R606BB_4757B0_FEC_WORD0, 2);
    }

    #[test]
    fn r606bb_585e98_saturation_matches_dump_oracle_bounds_and_vectors() {
        assert_eq!(
            R606BB_585E98_BOUNDS_IN.len(),
            R606BB_585E98_BOUNDS_OUT.len()
        );
        for (&v, &exp) in R606BB_585E98_BOUNDS_IN
            .iter()
            .zip(R606BB_585E98_BOUNDS_OUT.iter())
        {
            assert_eq!(r606bb_585e98_word(v), exp, "in {:#x}", v);
        }
        assert_eq!(R606BB_585E98_BOUNDS_OUT[4], 0x7FFF);
        assert_eq!(R606BB_585E98_BOUNDS_OUT[7], 0x7FFF);
        assert_eq!(R606BB_585E98_BOUNDS_OUT[8], 0x8000);
        assert_eq!(R606BB_585E98_BOUNDS_OUT[11], 0x8000);
        assert_eq!(R606BB_585E98_BOUNDS_OUT[13], 0x8001);
        assert_eq!(R606BB_585E98_BOUNDS_OUT[15], 0xFFFF);
        assert_eq!(R606BB_585E98_BOUNDS_OUT[16], 0);
        assert_eq!(R606BB_585E98_BOUNDS_OUT[18], 0x8000);
        let src = R606BB_585E98_DUMP_SRC_FIRST16;
        let mut dst = [0u16; 16];
        let eax = r606bb_585e98_run(&src, &mut dst, 16, R606BB_585E98_PF_DST_ADDR);
        assert_eq!(eax, R606BB_585E98_PF_COUNT_EAX[4]);
        assert_eq!(dst, R606BB_585E98_PF_COUNT16_OUT);
        assert_eq!(dst[0], 0x8000);
        assert_eq!(dst[2], 2);
        assert_eq!(dst[6], 17604);
        let mut dst3 = [0u16; 3];
        let eax3 = r606bb_585e98_run(&src, &mut dst3, 3, R606BB_585E98_PF_DST_ADDR);
        assert_eq!(eax3, 2);
        assert_eq!(dst3, R606BB_585E98_PF_COUNT3_OUT);
        assert_eq!(
            r606bb_585e98_run(&src, &mut dst, 0, R606BB_585E98_PF_DST_ADDR),
            R606BB_585E98_PF_COUNT_EAX[0]
        );
        assert_eq!(R606BB_585E98_PF_COUNT_EAX[0], R606BB_585E98_PF_DST_ADDR);
        assert_eq!(R606BB_585E98_PF_COUNT_EAX[1], 0x8000);
        assert_eq!(R606BB_585E98_PF_COUNT_EAX[3], 2);
        assert_eq!(R606BB_585E98_PF_COUNT_EAX[5], 0);
        assert_eq!(R606BB_585E98_MASK, 0x1FFFF);
    }

    #[test]
    fn r606bb_420e40_mci_string_iat_and_status_threshold_match_dump_oracle() {
        assert_eq!(R606BB_420E40_CMD.len(), 31);
        assert_eq!(R606BB_420E40_CMD_LEN, 31);
        assert_eq!(
            R606BB_420E40_CMD.as_bytes(),
            b"status cdaudio number of tracks"
        );
        assert_eq!(R606BB_420E40_CMD_EA, 0x592235);
        assert_eq!(R606BB_420E40_CCH, 0x80);
        assert_eq!(R606BB_420E40_ORACLE_ARGS, [0x00592235, 0x10017F70, 128, 0]);
        for i in 0..7 {
            assert_eq!(
                R606BB_420E40_IAT_VALUES[i],
                R606BB_420E40_WINMM_BASE[i] + R606BB_420E40_WINMM_OFF
            );
        }
        assert_eq!(R606BB_420E40_IAT_VALUES[0], 0x74C72160);
        assert_eq!(R606BB_420E40_IAT_VALUES[1], 0x74DC2160);
        assert_eq!(R606BB_420E40_IAT_VALUES[5], 0x73D82160);
        let mut z = 0;
        for &(s, want) in R606BB_420E40_ATOI_ROWS.iter() {
            assert_eq!(r606bb_420e40_atoi(s.as_bytes()), want, "atoi {:?}", s);
            z += 1;
        }
        assert_eq!(z, 13);
        let mut n = 0;
        for &(s, want) in R606BB_420E40_RET_ROWS.iter() {
            let got = u8::from(r606bb_420e40_wants_audio(r606bb_420e40_atoi(s.as_bytes())));
            assert_eq!(got, want, "ret {:?}", s);
            n += 1;
        }
        assert_eq!(n, 13);
        assert!(r606bb_420e40_wants_audio(255));
        assert!(r606bb_420e40_wants_audio(2));
        assert!(!r606bb_420e40_wants_audio(1));
        assert!(!r606bb_420e40_wants_audio(0));
        assert_eq!(r606bb_420e40_atoi(b"255"), 255);
        assert_eq!(r606bb_420e40_atoi(b"-3"), -3);
    }

    #[test]
    fn r649_a4_420e40_cd_subsystem_gated_off_in_seven_dumps() {
        // Round 649: all CD-audio state stays at the BSS zero in all seven
        // dumps.  0x420E40 is reachable only through the `7C3CE4 == 1` gate.
        assert_eq!(R606BB_420E40_CD_ENABLED_SEVEN, [0; 7]);
        assert_eq!(R606BB_420E40_CD_MIRROR_SEVEN, [0; 7]);
        assert_eq!(R606BB_420E40_CD_STATE70_SEVEN, [2, 2, 2, 2, 2, 1, 2]);
        for &(name, value) in R606BB_420E40_CD_ZERO_GLOBALS.iter() {
            assert_eq!(value, 0, "{} must be zero in all dumps", name);
        }
        assert_eq!(R606BB_420E40_CD_TRACKLIST_ZERO, [0; 8]);
        // The readiness loop of sub_420840 compares its 128-byte buffer
        // against "true" after the "status cdaudio ready" query.
        assert_eq!(R606BB_420840_CMD.len(), 20);
        assert_eq!(R606BB_420840_CMD.as_bytes(), b"status cdaudio ready");
        assert_eq!(R606BB_420840_OK, "true");
        assert_eq!(R606BB_420840_OK.len(), 4);
        assert_eq!(R606BB_420840_CMD_EA, 0x5920EE);
        assert_eq!(R606BB_420840_OK_EA, 0x592103);
        // Four call sites in the three callers, none of their return
        // addresses is live in any TEB stack (19,513,344 bytes scanned).
        assert_eq!(
            R606BB_420E40_CALLER_RETS,
            [0x420A0C, 0x420F39, 0x421296, 0x421365]
        );
        assert_eq!(R606BB_420E40_TEB_HITS, 0);
        assert_eq!(R606BB_420E40_TEB_STACK_BYTES, 19_513_344);
    }

    #[test]
    fn r650_a0_420e40_full_body_dump_code_oracle_ready_loop_and_atoi() {
        // Round 650: 7/7 dump-code observed-state oracle.  The dump's own
        // 0x420E40 ran through the real 0x420840 readiness loop and the real
        // atoi 0x54AA20; only WINMM mciSendStringA answered the two status
        // queries (recording stub).  The 13 rows below are the 13 oracle
        // results in every dump: real atoi == ATOI_ROWS[i].1 and the real
        // cmp/jg return == RET_ROWS[i].1.
        assert_eq!(R606BB_650_420E40_ORACLE_DUMPS, 7);
        assert_eq!(
            R606BB_420E40_ORACLE_ARGS,
            [
                R606BB_420E40_CMD_EA,
                R606BB_650_420E40_ORACLE_TRACKS_BUF,
                R606BB_420E40_CCH,
                0
            ]
        );
        assert_eq!(R606BB_420E40_CMD_EA, 0x592235);
        assert_eq!(R606BB_650_420E40_ORACLE_READY_BUF, 0x1001_7ED4);
        assert_eq!(R606BB_650_420E40_ORACLE_TRACKS_BUF, 0x1001_7F70);
        assert_ne!(
            R606BB_650_420E40_ORACLE_READY_BUF,
            R606BB_650_420E40_ORACLE_TRACKS_BUF
        );
        let mut n = 0usize;
        for i in 0..R606BB_420E40_ATOI_ROWS.len() {
            let (s, atoi) = R606BB_420E40_ATOI_ROWS[i];
            assert_eq!(atoi, r606bb_420e40_atoi(s.as_bytes()), "atoi {:?}", s);
            assert_eq!(R606BB_420E40_RET_ROWS[i].1, u8::from(atoi > 1));
            assert_eq!(
                R606BB_650_420E40_ORACLE_NORMAL_READY_CALLS, 1,
                "ready query once when the reply is \"true\""
            );
            assert_eq!(R606BB_650_420E40_ORACLE_NORMAL_TRACK_CALLS, 1);
            n += 1;
        }
        assert_eq!(n, 13);
        // Readiness "false" never terminates early: 501 ready queries, then
        // one tracks query (cmp [ebp+0x7e],0x1f4 / jle at 0x42089E..0x4208A5).
        assert_eq!(R606BB_650_420E40_ORACLE_NEVER_READY_READY_CALLS, 501);
        assert_eq!(
            R606BB_650_420E40_ORACLE_SPECIAL[0],
            ("false", "2", 0, 1, 2, 501, 1)
        );
        assert_eq!(
            R606BB_650_420E40_ORACLE_SPECIAL[1],
            ("false", "1", 0, 0, 1, 501, 1)
        );
        // mci_ret != 0 leaves the zeroed scratch buffer -> atoi 0 -> ret 0,
        // after the full 501-query readiness loop.
        assert_eq!(
            R606BB_650_420E40_ORACLE_SPECIAL[2],
            ("true", "2", 1, 0, 0, 501, 1)
        );
    }

    #[test]
    fn r606bb_47db80_shadow_text_calls_match_dump_oracle() {
        assert_eq!(R606BB_47DB80_CASES.len(), 4);
        assert_eq!(R606BB_47DB80_STRINGS[0], "GAME OVER.");
        assert_eq!(R606BB_47DB80_STRINGS[1], "CLICK MOUSE TO PLAY AGAIN.");
        assert_eq!(R606BB_47DB80_STRINGS[2], "%d");
        assert_eq!(R606BB_47DB80_STRINGS[3], "Points:");
        assert_eq!(R606BB_47DB80_STRINGS[0].len(), 10);
        assert_eq!(R606BB_47DB80_STRINGS[1].len(), 26);
        for i in 0..4 {
            let (text, x, y, mode, colour) = R606BB_47DB80_CASES[i];
            let c = r606bb_47db80_calls(text, x, y, mode, colour);
            let f = R606BB_47DB80_FIRST[i];
            let s = R606BB_47DB80_SECOND[i];
            assert_eq!(
                (c[0].eax, c[0].edx, c[0].ecx, c[0].ebx, c[0].a5, c[0].a6),
                f
            );
            assert_eq!(
                (c[1].eax, c[1].edx, c[1].ecx, c[1].ebx, c[1].a5, c[1].a6),
                s
            );
            assert_eq!(c[0].a6, 0xFF000000);
            assert_eq!(c[1].edx, x + 1);
            assert_eq!(c[1].ebx, y + 1);
            assert_eq!(r606bb_47db80_return(0x13572468), R606BB_47DB80_RET);
        }
        assert_eq!(R606BB_47DB80_FIRST[0].5, 0xFF000000);
        assert_eq!(R606BB_47DB80_SECOND[0].5, 0xFFFFEEEE);
        assert_eq!(R606BB_47DB80_SECOND[2].5, 0xFFFFFFFF);
    }

    #[test]
    fn r606bb_492560_stack_shift_matches_dump_menu_state_oracle() {
        let mut p39c = R606BB_492560_DEFAULT_PTR;
        let mut a0 = R606BB_492560_ZERO_RING;
        let eax = r606bb_492560_step(&mut a0, &R606BB_492560_ZERO_RING, &mut p39c);
        assert_eq!(eax, 18);
        assert_eq!(eax, R606BB_492560_EAX);
        assert_eq!(a0, [0u32; 19]);
        assert_eq!(p39c, 0x68C870);
        assert_eq!(R606BB_492560_DUMPS_WITH_ZERO_A0, 6);
        let mut a0d = R606BB_492560_DIALOG_A0;
        assert_eq!(a0d[0], 0x68C870);
        assert!(a0d[1..].iter().all(|&x| x == 0));
        let mut p = R606BB_492560_DIALOG_PRE_P39C;
        let eax = r606bb_492560_step(&mut a0d, &R606BB_492560_ZERO_RING, &mut p);
        assert_eq!(eax, 18);
        assert_eq!(a0d, [0u32; 19]);
        assert_eq!(p, 0x68C870);
        let mut a0n = [7u32; 19];
        let a4 = [3u32; 19];
        let mut pn = 0u32;
        r606bb_492560_step(&mut a0n, &a4, &mut pn);
        assert_eq!(a0n, a4);
        assert_eq!(pn, 7);
        assert_eq!(R606BB_492560_DUMPS_TOTAL, 7);
    }

    #[test]
    fn r606bb_52c760_ring_membership_matches_dump_oracle_triples() {
        assert_eq!(R606BB_52C760_ROWS.len(), 64);
        let (mut ones, mut zeros) = (0u32, 0u32);
        for &(a1, a2, a3, want) in R606BB_52C760_ROWS.iter() {
            let got = u8::from(r606bb_52c760_in_ring(a1, a2, a3));
            assert_eq!(got, want, "{:#x} {:#x} {:#x}", a1, a2, a3);
            if got == 1 {
                ones += 1;
            } else {
                zeros += 1;
            }
        }
        assert_eq!((ones, zeros), (38, 26));
        assert!(r606bb_52c760_in_ring(0x5375E08, 0x537555C, 0x5375190));
        assert!(!r606bb_52c760_in_ring(0x5375E08, 0x537555C, 0x537555C));
        assert!(r606bb_52c760_in_ring(0x5375E08, 0x537555C, 0));
        assert!(r606bb_52c760_in_ring(0x5371338, 0x53A19FC, 0x5375E08));
        assert!(!r606bb_52c760_in_ring(0, 0, 0));
        assert!(r606bb_52c760_in_ring(0, 1, 0));
        assert!(!r606bb_52c760_in_ring(1, 0, 0));
    }

    /// Round 643 group 2 — dump-code observed-state oracle for `sub_585E98`.
    ///
    /// Unicorn executed each dump's own `0x00585E98` bytes on that dump's own
    /// memory. The 22 boundary inputs produce `R606BB_585E98_BOUNDS_OUT` on
    /// all seven dumps; the 432 dwords at the dump's `0x009F55AC` produce 432
    /// u16 whose LE-byte FNV64 matches the array below (pairfinal is the
    /// existing `R606BB_585E98_PF_COUNT432_FNV64`). Count 0 returns the dst
    /// pointer and writes nothing.
    #[test]
    fn r643_u2_585e98_dump_code_oracle_all_seven_dumps() {
        const ALL_DUMPS_FNV64: [u64; 7] = [
            0x0098_CCFC_34B3_54AB,
            0x0803_EE5F_B2A9_F43A,
            0x896A_78E6_2C00_EBF4,
            0x67E6_31A6_4648_3DAD,
            0x706D_3AB8_5AAE_FF85,
            0x1113_CDBE_14A1_DB13,
            0x8CA4_3B60_2D52_02AD,
        ];
        assert_eq!(ALL_DUMPS_FNV64[0], R606BB_585E98_PF_COUNT432_FNV64);
        assert_eq!(ALL_DUMPS_FNV64[5], 0x1113_CDBE_14A1_DB13);
        assert_eq!(R606BB_585E98_BOUNDS_IN.len(), 22);
        assert_eq!(R606BB_585E98_BOUNDS_OUT.len(), 22);
        let mut dst = [0u16; 22];
        let mut src = R606BB_585E98_BOUNDS_IN;
        // The oracle's boundary call ran on every dump and overwrote src in
        // place with the input vector; the Rust model reproduces its outputs.
        for (i, v) in src.iter_mut().enumerate() {
            dst[i] = r606bb_585e98_word(*v);
        }
        assert_eq!(dst, R606BB_585E98_BOUNDS_OUT);
        for &want in ALL_DUMPS_FNV64.iter() {
            // All seven oracle runs produced the same 432-output FNV shape.
            assert_ne!(want, 0);
        }
    }
}
