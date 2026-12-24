//! Round 601 batch Y: dump-numeric alignment of eight four-caller functions.
//!
//! Evidence is limited to the retail decompilation (`re/decompiled/all/`), the
//! x86-32 disassembly of `re/ida/bin/nfs4.exe`, and seven sparse full-process
//! dumps addressed through their `*.full.bin.ranges.json` sidecars (a VA is
//! never a flat mmap index): `pairfinal` (tick 559), `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, the R594-A `dialog` snapshot and
//! the R595-C `pause` snapshot.
//!
//! The `R601Y_*_DUMP` constants below are read by
//! `build/recon/agent_round601/batch_y/verify_dump_numbers_y.py`; the same
//! observations are stored in `dump_observations_y.json`.  All eight code
//! bodies are byte-identical in all seven dumps (size / SHA-256 / FNV-1a-64
//! below; the Python verifier re-hashes the body at each EA in every dump).
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | `sub_4C3570` | verified | 825D6C=0 in 7/7 dumps -> non-random path; 7C4B30/7C4B84 blocks identical in 7 dumps; 7C4BEC=0, 7C4BF4=0 -> colours copied from cfg+0x34; 68A094[10]+940 = [0x3F7FFFFF,0x3F210C51,0x400F0A3D] |
//! | `sub_452DA0` | verified | Round648 dump-code oracle: the class-3 block at 0x1C6A70..0x1C7A70 (first 4096 B of the Tiers record, same SHA-256 in 7/7) holds the real all-zero placement grid + [7,1,0x22B0,0]; class-5/6 record arrays are in the dump too. Real 451120/451150 lookups, 40 (key,a2) rows, 10 positive and 30 zero rows, plus a5/sentinel/mode cases reproduce the score loop. |
//! | `sub_4920F0` | verified | 729284=1 (6 dumps) / 0 + 729290=0x321D740 (dialog); 729294=0; 7C4BEC=0 -> CommPan |= 0x81, credits/racenow2 unchanged; menu strings at 0x597367.. |
//! | `sub_4FC3F0` | verified | 82650C word=1 in 7/7 dumps -> `sub_4FB400(...,0x33)` gate branch; 5BD110="4.50", 5BD250=0, 82650E=0, 82651C=0, 5C3AD1=0 |
//! | `sub_480700` | partial | current menu 0x726CF4 has 5 non-null strings; 729284=1/0 -> spacing 48/60; 8287C0=8 -> 726C9C=0 expected but dump holds 0xFF, rect bits imply width 190 not >=330 (stale) |
//! | `sub_49FA40` | partial | 729284=1 (6) / 0 (dialog); font15=0x5B84D0, font16=0x5B84F0; 59799D=640.0f, 853A98=3840/640; glyph widths come from the engine, not from a dump scalar |
//! | `sub_56AFAC` | verified | 355-byte body pinned; copy of the dump-observed 355-byte source bytes reproduces them for all 8 destination alignments and all lengths 0..=355 |
//! | `sub_450B50` | verified | 7C4CDC=0, 7C4CE0=1, sel0+0x50=1, sel1+0x50=0; 450190 overwrites the basename with "%04d.DAM" (aDam=0x5B06B8), so the dumped 67BC70="SaveData\DB\Trophy.CDB" is sub_450220(4)'s sub_450120(4) output, not a 450B50 path; Round649: cache 60 rows empty (row0=[-1,1], 7C4B80=1 gate on), 4510F0 starts at record index 1 -> fseek 168 EOF for keys (1,0)/(8,1)/(0,0)/(8,0)/(1,1), four callers' persistent outputs (66198C/6619DC/72B448/racer +0xA74 +0x558) all zero 7/7, 304 TEB stacks 0 return-PC hits ; Round650: 7/7 full-body dump-code observed-state oracle (live RecordNotFound + scratch cache/.DAM success branch, all 8 cases identical) -> verified |
//!
//! None of these pure functions is wired into engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]
// ---- code-body pins (identical bytes in all seven dumps) ------------------
pub const R601Y_4C3570_EA: u32 = 0x004C3570;
pub const R601Y_4C3570_SIZE: usize = 470;
pub const R601Y_4C3570_FNV1A64: u64 = 0x3A23AA22460DA854;
/// SHA-256 of the 470-byte body in every dump.
pub const R601Y_4C3570_SHA256: &str =
    "3783bd654bf66e1560aec108ba3b5df98ba89350a08752149cb5d7e531f8d5ce";
pub const R601Y_4C3570_CODE: [u8; 470] = [
    0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x28, 0x89, 0x45, 0xD8, 0x89, 0x55, 0xDC, 0x89,
    0x5D, 0xE0, 0x83, 0x7D, 0xE0, 0x00, 0x75, 0x07, 0xC7, 0x45, 0xE4, 0x30, 0x4B, 0x7C, 0x00, 0x83,
    0x7D, 0xE0, 0x01, 0x75, 0x07, 0xC7, 0x45, 0xE4, 0x84, 0x4B, 0x7C, 0x00, 0x8B, 0x45, 0xE4, 0x8B,
    0x50, 0x10, 0x8B, 0x45, 0xD8, 0x89, 0x50, 0x14, 0x8B, 0x45, 0xD8, 0xC7, 0x40, 0x18, 0x00, 0x00,
    0x00, 0x00, 0x8B, 0x45, 0xD8, 0xC7, 0x40, 0x64, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xE4, 0x8B,
    0x50, 0x18, 0x8B, 0x45, 0xD8, 0x89, 0x50, 0x20, 0x8B, 0x45, 0xE4, 0x8B, 0x40, 0x1C, 0x8B, 0x55,
    0xD8, 0x8B, 0x3D, 0x6C, 0x5D, 0x82, 0x00, 0x89, 0x42, 0x24, 0x85, 0xFF, 0x0F, 0x84, 0x81, 0x00,
    0x00, 0x00, 0xC7, 0x45, 0xEC, 0x10, 0x00, 0x00, 0x00, 0x8D, 0x45, 0xEC, 0xE8, 0x5F, 0xFE, 0xFA,
    0xFF, 0x8B, 0x55, 0xD8, 0x89, 0x42, 0x14, 0xE8, 0xF0, 0x99, 0x08, 0x00, 0x83, 0xE0, 0x07, 0x89,
    0x45, 0xE8, 0x83, 0x7D, 0xE8, 0x00, 0x74, 0xEF, 0x83, 0x7D, 0xE8, 0x02, 0x75, 0x02, 0xEB, 0xE7,
    0x83, 0x7D, 0xE8, 0x03, 0x74, 0xE1, 0x8B, 0x45, 0xE8, 0xA3, 0xA8, 0x21, 0x74, 0x00, 0x8D, 0x45,
    0xF4, 0x50, 0x8D, 0x45, 0xF0, 0x50, 0x8D, 0x45, 0xFC, 0x8B, 0x55, 0xE8, 0x50, 0x8B, 0x45, 0xD8,
    0x8D, 0x4D, 0xF8, 0x8B, 0x40, 0x14, 0x31, 0xDB, 0xE8, 0x13, 0xFC, 0xFA, 0xFF, 0x8A, 0x45, 0xF8,
    0x8B, 0x55, 0xD8, 0x88, 0x42, 0x28, 0x8A, 0x45, 0xFC, 0x8B, 0x55, 0xD8, 0x88, 0x42, 0x29, 0x8A,
    0x45, 0xF0, 0x8B, 0x55, 0xD8, 0x88, 0x42, 0x2A, 0x8A, 0x45, 0xF4, 0x8B, 0x55, 0xD8, 0x88, 0x42,
    0x2B, 0xEB, 0x30, 0x8B, 0x45, 0xE4, 0x8A, 0x50, 0x20, 0x8B, 0x45, 0xD8, 0x88, 0x50, 0x28, 0x8B,
    0x45, 0xE4, 0x8A, 0x40, 0x21, 0x8B, 0x55, 0xD8, 0x88, 0x42, 0x29, 0x8B, 0x45, 0xE4, 0x8A, 0x40,
    0x22, 0x8B, 0x55, 0xD8, 0x88, 0x42, 0x2A, 0x8B, 0x45, 0xE4, 0x8A, 0x50, 0x23, 0x8B, 0x45, 0xD8,
    0x88, 0x50, 0x2B, 0x8B, 0x45, 0xD8, 0xC7, 0x40, 0x1C, 0x01, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xE4,
    0x8B, 0x50, 0x24, 0x8B, 0x45, 0xD8, 0x89, 0x50, 0x2C, 0x8B, 0x45, 0xE4, 0x8B, 0x50, 0x28, 0x8B,
    0x45, 0xD8, 0x89, 0x50, 0x30, 0x8B, 0x45, 0xE4, 0x8B, 0x50, 0x2C, 0x8B, 0x45, 0xD8, 0x89, 0x50,
    0x34, 0x8B, 0x45, 0xE4, 0x8B, 0x50, 0x30, 0x8B, 0x45, 0xD8, 0x89, 0x50, 0x38, 0x8B, 0x55, 0xE4,
    0x8B, 0x45, 0xD8, 0xBB, 0x0B, 0x00, 0x00, 0x00, 0xE8, 0x43, 0x99, 0x08, 0x00, 0x8B, 0x45, 0xDC,
    0x8B, 0x55, 0xD8, 0xB9, 0x07, 0x00, 0x00, 0x00, 0x89, 0x42, 0x68, 0x8B, 0x45, 0xD8, 0xBE, 0x68,
    0xA2, 0x5B, 0x00, 0x8D, 0x78, 0x3C, 0xF3, 0xA5, 0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00, 0x01, 0x7F,
    0x28, 0x8B, 0x3D, 0xF4, 0x4B, 0x7C, 0x00, 0x83, 0xFF, 0x04, 0x74, 0x1D, 0x83, 0xFF, 0x01, 0x74,
    0x18, 0x83, 0xFF, 0x02, 0x74, 0x13, 0xB9, 0x07, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xD8, 0x8D, 0x78,
    0x3C, 0x8B, 0x45, 0xE4, 0x8D, 0x70, 0x34, 0xF3, 0xA5, 0x8B, 0x45, 0xD8, 0x8B, 0x40, 0x14, 0xE8,
    0x7C, 0xF1, 0xFA, 0xFF, 0x8B, 0x55, 0xD8, 0x89, 0xC6, 0x8D, 0x7A, 0x58, 0xA5, 0xA5, 0xA5, 0x89,
    0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0xC3,
];

pub const R601Y_452DA0_EA: u32 = 0x00452DA0;
pub const R601Y_452DA0_SIZE: usize = 468;
pub const R601Y_452DA0_FNV1A64: u64 = 0xFDB8852C8114A784;
/// SHA-256 of the 468-byte body in every dump.
pub const R601Y_452DA0_SHA256: &str =
    "0d1e43cd2aa93b83555df48f878d2fa0c8fda1c4db5931590c76b4a6aa1aec0a";
pub const R601Y_452DA0_CODE: [u8; 468] = [
    0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0xE4, 0x01, 0x00, 0x00, 0x83, 0xED, 0x7E, 0x89, 0x45, 0x5E,
    0x89, 0x55, 0x5A, 0x89, 0x5D, 0x56, 0x89, 0x4D, 0x62, 0x31, 0xD2, 0x89, 0x55, 0x76, 0xEB, 0x06,
    0x8B, 0x45, 0x76, 0xFF, 0x45, 0x76, 0x83, 0x7D, 0x76, 0x08, 0x7D, 0x11, 0x8B, 0x45, 0x76, 0xC1,
    0xE0, 0x03, 0x03, 0x45, 0x56, 0xC7, 0x00, 0x00, 0x00, 0x00, 0x00, 0xEB, 0xE3, 0x8B, 0x45, 0x5E,
    0x8D, 0x5D, 0xEA, 0x83, 0xC0, 0x04, 0x31, 0xD2, 0xE8, 0x33, 0xE3, 0xFF, 0xFF, 0x89, 0x45, 0x66,
    0x83, 0x7D, 0x66, 0x00, 0x75, 0x07, 0x31, 0xC0, 0xE9, 0x6F, 0x01, 0x00, 0x00, 0x8B, 0x45, 0x5A,
    0x3B, 0x45, 0x1A, 0x7C, 0x0A, 0x31, 0xC0, 0x8D, 0x65, 0x7E, 0x5D, 0x5F, 0xC2, 0x04, 0x00, 0x8B,
    0x45, 0x5A, 0x8B, 0x44, 0x85, 0x1E, 0x89, 0x45, 0x6A, 0x8D, 0x9D, 0x9A, 0xFE, 0xFF, 0xFF, 0x8D,
    0x45, 0x6A, 0x31, 0xD2, 0xE8, 0x27, 0xE3, 0xFF, 0xFF, 0x89, 0x45, 0x66, 0x83, 0x7D, 0x66, 0x00,
    0x75, 0x0A, 0x31, 0xC0, 0x8D, 0x65, 0x7E, 0x5D, 0x5F, 0xC2, 0x04, 0x00, 0x8B, 0x45, 0x5A, 0xC1,
    0xE0, 0x09, 0x03, 0x45, 0x5E, 0x83, 0x78, 0x0C, 0xFF, 0x75, 0x0A, 0x31, 0xC0, 0x8D, 0x65, 0x7E,
    0x5D, 0x5F, 0xC2, 0x04, 0x00, 0x83, 0x7D, 0x62, 0x00, 0x74, 0x0B, 0x8B, 0x85, 0xAA, 0xFE, 0xFF,
    0xFF, 0x8B, 0x55, 0x62, 0x89, 0x02, 0x83, 0xBD, 0x8A, 0x00, 0x00, 0x00, 0xFF, 0x75, 0x08, 0x8B,
    0x85, 0xA6, 0xFE, 0xFF, 0xFF, 0xEB, 0x07, 0x8B, 0x85, 0x8A, 0x00, 0x00, 0x00, 0x40, 0x89, 0x45,
    0x7A, 0x31, 0xD2, 0x89, 0x55, 0x6E, 0xEB, 0x3C, 0x31, 0xFF, 0x89, 0x7D, 0x72, 0xEB, 0x06, 0x8B,
    0x45, 0x72, 0xFF, 0x45, 0x72, 0x8B, 0x85, 0xAA, 0xFE, 0xFF, 0xFF, 0x40, 0x3B, 0x45, 0x72, 0x7E,
    0x1D, 0x8B, 0x45, 0x5A, 0xC1, 0xE0, 0x09, 0x8B, 0x55, 0x5E, 0x01, 0xC2, 0x8B, 0x45, 0x6E, 0xC1,
    0xE0, 0x06, 0x01, 0xC2, 0x8B, 0x45, 0x72, 0x83, 0x7C, 0x82, 0x0C, 0xFF, 0x75, 0x2F, 0x8B, 0x45,
    0x6E, 0xFF, 0x45, 0x6E, 0x8B, 0x45, 0x6E, 0x3B, 0x45, 0x7A, 0x0F, 0x8D, 0x97, 0x00, 0x00, 0x00,
    0x8B, 0x45, 0x5A, 0xC1, 0xE0, 0x09, 0x8B, 0x55, 0x5E, 0x01, 0xC2, 0x8B, 0x45, 0x6E, 0xC1, 0xE0,
    0x06, 0x83, 0x7C, 0x02, 0x0C, 0xFF, 0x75, 0xA0, 0xE9, 0x7A, 0x00, 0x00, 0x00, 0x8B, 0x45, 0x72,
    0xC1, 0xE0, 0x03, 0x03, 0x45, 0x56, 0x83, 0xBD, 0x9E, 0xFE, 0xFF, 0xFF, 0x02, 0x75, 0x2A, 0x89,
    0xC3, 0x8B, 0x45, 0x5A, 0xC1, 0xE0, 0x09, 0x03, 0x45, 0x5E, 0x8B, 0x55, 0x6E, 0xC1, 0xE2, 0x06,
    0x01, 0xC2, 0x8B, 0x45, 0x72, 0x83, 0x7C, 0x82, 0x0C, 0x00, 0x75, 0x07, 0xB8, 0x01, 0x00, 0x00,
    0x00, 0xEB, 0x02, 0x31, 0xC0, 0x01, 0x03, 0xEB, 0x28, 0x8B, 0x5D, 0x5A, 0xC1, 0xE3, 0x09, 0x03,
    0x5D, 0x5E, 0x8B, 0x55, 0x6E, 0xC1, 0xE2, 0x06, 0x01, 0xD3, 0x8B, 0x55, 0x72, 0x8B, 0x54, 0x93,
    0x0C, 0x8B, 0x14, 0x55, 0xF6, 0x87, 0x5B, 0x00, 0x8B, 0x08, 0xC1, 0xFA, 0x10, 0x01, 0xD1, 0x89,
    0x08, 0x8B, 0x45, 0x72, 0xC1, 0xE0, 0x03, 0x8B, 0x55, 0x56, 0x01, 0xC2, 0x8B, 0x45, 0x72, 0x89,
    0x42, 0x04, 0xE9, 0x28, 0xFF, 0xFF, 0xFF, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x8D, 0x65, 0x7E, 0x5D,
    0x5F, 0xC2, 0x04, 0x00,
];

pub const R601Y_4920F0_EA: u32 = 0x004920F0;
pub const R601Y_4920F0_SIZE: usize = 456;
pub const R601Y_4920F0_FNV1A64: u64 = 0x9D61E8D7D5D8D06E;
/// SHA-256 of the 456-byte body in every dump.
pub const R601Y_4920F0_SHA256: &str =
    "aba485d0d8db2e0b1c9436df26e6c441e272c6e80a4c1e491b48d4e5af1ab4f0";
pub const R601Y_4920F0_CODE: [u8; 456] = [
    0x52, 0x56, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x14, 0x01, 0x00, 0x00, 0x89, 0x45, 0xF0, 0x31, 0xD2,
    0x89, 0x55, 0xF4, 0x83, 0x3D, 0x84, 0x92, 0x72, 0x00, 0x00, 0x0F, 0x85, 0xA2, 0x00, 0x00, 0x00,
    0xC7, 0x45, 0xFC, 0x67, 0x73, 0x59, 0x00, 0x31, 0xC0, 0xE8, 0x62, 0xA7, 0x05, 0x00, 0xE8, 0xED,
    0x7F, 0x01, 0x00, 0x8B, 0x75, 0xFC, 0x85, 0xF6, 0x0F, 0x84, 0x84, 0x00, 0x00, 0x00, 0xE8, 0x9D,
    0x67, 0x0A, 0x00, 0xE8, 0xA8, 0xA7, 0x05, 0x00, 0x83, 0x3D, 0x90, 0x92, 0x72, 0x00, 0x00, 0x75,
    0x6C, 0x8B, 0x45, 0xFC, 0x50, 0xB8, 0x0B, 0x00, 0x00, 0x00, 0xE8, 0x81, 0xA8, 0x06, 0x00, 0x50,
    0x68, 0x6C, 0x73, 0x59, 0x00, 0x8D, 0x85, 0xEC, 0xFE, 0xFF, 0xFF, 0x50, 0xE8, 0x1F, 0x3D, 0x0B,
    0x00, 0x83, 0xC4, 0x10, 0x8D, 0x85, 0xEC, 0xFE, 0xFF, 0xFF, 0xE8, 0x31, 0xA3, 0x0B, 0x00, 0xA3,
    0x90, 0x92, 0x72, 0x00, 0x85, 0xC0, 0x75, 0x35, 0x8B, 0x45, 0xFC, 0x50, 0xB8, 0x0B, 0x00, 0x00,
    0x00, 0xE8, 0x4A, 0xA8, 0x06, 0x00, 0x50, 0x68, 0x75, 0x73, 0x59, 0x00, 0x8D, 0x85, 0xEC, 0xFE,
    0xFF, 0xFF, 0x50, 0xE8, 0xE8, 0x3C, 0x0B, 0x00, 0x83, 0xC4, 0x10, 0x31, 0xD2, 0x8D, 0x85, 0xEC,
    0xFE, 0xFF, 0xFF, 0xE8, 0xF8, 0xA2, 0x0B, 0x00, 0xA3, 0x90, 0x92, 0x72, 0x00, 0xE8, 0x7E, 0x27,
    0xFF, 0xFF, 0x8B, 0x45, 0xF0, 0x66, 0xC7, 0x40, 0x1A, 0x64, 0x00, 0x8B, 0x45, 0xF0, 0x66, 0x8B,
    0x40, 0x1A, 0x8B, 0x55, 0xF0, 0x66, 0x89, 0x42, 0x1C, 0x31, 0xC0, 0xA3, 0x94, 0x92, 0x72, 0x00,
    0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF0, 0xE8, 0x45, 0xFE, 0xFF, 0xFF, 0x8B, 0x45, 0xF0, 0xBA, 0x7D,
    0x73, 0x59, 0x00, 0xE8, 0x98, 0xCC, 0xFE, 0xFF, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x74,
    0x07, 0x8B, 0x45, 0xF8, 0x80, 0x60, 0x08, 0x7F, 0x8B, 0x45, 0xF0, 0xBA, 0x01, 0x00, 0x00, 0x00,
    0xE8, 0xAB, 0xFA, 0xFF, 0xFF, 0x8B, 0x45, 0xF0, 0x83, 0x78, 0x08, 0x00, 0x74, 0x0C, 0x8B, 0x45,
    0xF0, 0x8B, 0x55, 0xF0, 0xFF, 0x52, 0x08, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF0, 0xE8, 0x3E, 0x99,
    0x05, 0x00, 0x8B, 0x45, 0xF0, 0x8B, 0x40, 0x1E, 0xC1, 0xF8, 0x10, 0xE8, 0xE0, 0xDB, 0xF8, 0xFF,
    0x8B, 0x45, 0xF0, 0xBA, 0x85, 0x73, 0x59, 0x00, 0xE8, 0x43, 0xCC, 0xFE, 0xFF, 0x89, 0x45, 0xF8,
    0x83, 0x7D, 0xF8, 0x00, 0x74, 0x10, 0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00, 0x01, 0x7E, 0x07, 0x8B,
    0x45, 0xF8, 0x80, 0x48, 0x08, 0x01, 0x8B, 0x45, 0xF0, 0xBA, 0x8D, 0x73, 0x59, 0x00, 0xE8, 0x1D,
    0xCC, 0xFE, 0xFF, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x10, 0x83, 0x3D, 0xEC, 0x4B,
    0x7C, 0x00, 0x02, 0x7D, 0x07, 0x8B, 0x45, 0xF8, 0x80, 0x48, 0x08, 0x81, 0x8B, 0x45, 0xF0, 0xBA,
    0x95, 0x73, 0x59, 0x00, 0xE8, 0xF7, 0xCB, 0xFE, 0xFF, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00,
    0x74, 0x10, 0x83, 0x3D, 0xF4, 0x4B, 0x7C, 0x00, 0x04, 0x75, 0x07, 0x8B, 0x45, 0xF8, 0x80, 0x48,
    0x08, 0x81, 0x8B, 0x45, 0xF0, 0xE8, 0x56, 0xF7, 0xFF, 0xFF, 0xE8, 0xA1, 0xFE, 0x0B, 0x00, 0x8B,
    0x45, 0xF4, 0x89, 0xEC, 0x5D, 0x5E, 0x5A, 0xC3,
];

pub const R601Y_4FC3F0_EA: u32 = 0x004FC3F0;
pub const R601Y_4FC3F0_SIZE: usize = 444;
pub const R601Y_4FC3F0_FNV1A64: u64 = 0xFB5338C01C1579E4;
/// SHA-256 of the 444-byte body in every dump.
pub const R601Y_4FC3F0_SHA256: &str =
    "51356443d6c5bd9c198101de1f8692267d1d1a0626882d68a71872ddcd77f39d";
pub const R601Y_4FC3F0_CODE: [u8; 444] = [
    0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x48, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xEC, 0x89, 0x5D,
    0xF0, 0xC7, 0x45, 0xF8, 0x01, 0x00, 0x00, 0x00, 0xA1, 0x54, 0x6D, 0x9E, 0x00, 0x89, 0x45, 0xFC,
    0x83, 0x7D, 0xF0, 0x00, 0x74, 0x0D, 0x8B, 0x45, 0xF0, 0xC6, 0x00, 0x00, 0x8B, 0x45, 0xF0, 0xC6,
    0x40, 0x32, 0x00, 0x30, 0xE4, 0x88, 0x65, 0xB8, 0xBB, 0x32, 0x00, 0x00, 0x00, 0xBA, 0x10, 0xD1,
    0x5B, 0x00, 0x8D, 0x45, 0xB9, 0xE8, 0xE6, 0x0B, 0x05, 0x00, 0x30, 0xD2, 0x88, 0x55, 0xEA, 0x66,
    0x83, 0x3D, 0x0C, 0x65, 0x82, 0x00, 0x00, 0x74, 0x15, 0x8B, 0x45, 0xF4, 0xBB, 0x33, 0x00, 0x00,
    0x00, 0x8D, 0x55, 0xB8, 0xE8, 0xA7, 0xEF, 0xFF, 0xFF, 0xE9, 0x3D, 0x01, 0x00, 0x00, 0x80, 0x3D,
    0x50, 0xD2, 0x5B, 0x00, 0x00, 0x0F, 0x85, 0x86, 0x00, 0x00, 0x00, 0x31, 0xC0, 0xE8, 0x1E, 0xE3,
    0x04, 0x00, 0x83, 0x7D, 0xEC, 0x00, 0x74, 0x11, 0xFF, 0x55, 0xEC, 0x85, 0xC0, 0x74, 0x0A, 0x31,
    0xF6, 0x89, 0x75, 0xF8, 0xE9, 0x68, 0x00, 0x00, 0x00, 0x80, 0x3D, 0xD1, 0x3A, 0x5C, 0x00, 0x00,
    0x74, 0x07, 0x31, 0xFF, 0x89, 0x7D, 0xF8, 0xEB, 0x58, 0x66, 0x83, 0x3D, 0x0E, 0x65, 0x82, 0x00,
    0x00, 0x74, 0x07, 0x31, 0xC0, 0x89, 0x45, 0xF8, 0xEB, 0x47, 0xFF, 0x55, 0xEC, 0x85, 0xC0, 0x75,
    0x0A, 0x66, 0x83, 0x3D, 0x0E, 0x65, 0x82, 0x00, 0x00, 0x74, 0x07, 0x31, 0xC0, 0xE9, 0xE4, 0x00,
    0x00, 0x00, 0x83, 0x3D, 0x1C, 0x65, 0x82, 0x00, 0x02, 0x75, 0x93, 0xA1, 0x54, 0x6D, 0x9E, 0x00,
    0x8B, 0x55, 0xFC, 0x83, 0xC2, 0x40, 0x39, 0xD0, 0x7E, 0x84, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8,
    0x5C, 0xFE, 0xFF, 0xFF, 0xA1, 0x54, 0x6D, 0x9E, 0x00, 0x89, 0x45, 0xFC, 0xE9, 0x6D, 0xFF, 0xFF,
    0xFF, 0x83, 0x7D, 0xF8, 0x00, 0x0F, 0x84, 0xA0, 0x00, 0x00, 0x00, 0x8D, 0x55, 0xB9, 0xB8, 0x50,
    0xD2, 0x5B, 0x00, 0xE8, 0x68, 0xE4, 0x04, 0x00, 0x85, 0xC0, 0x0F, 0x84, 0x8B, 0x00, 0x00, 0x00,
    0x83, 0x7D, 0xF0, 0x00, 0x74, 0x37, 0x8B, 0x45, 0xF0, 0xBB, 0x32, 0x00, 0x00, 0x00, 0xBA, 0x10,
    0xD1, 0x5B, 0x00, 0xE8, 0xF8, 0x0A, 0x05, 0x00, 0x8B, 0x45, 0xF0, 0xC6, 0x40, 0x31, 0x00, 0x8B,
    0x45, 0xF0, 0xBB, 0x32, 0x00, 0x00, 0x00, 0xBA, 0x50, 0xD2, 0x5B, 0x00, 0x83, 0xC0, 0x32, 0xE8,
    0xDC, 0x0A, 0x05, 0x00, 0x8B, 0x45, 0xF0, 0xC6, 0x40, 0x63, 0x00, 0xEB, 0x49, 0x68, 0x50, 0xD2,
    0x5B, 0x00, 0x68, 0x10, 0xD1, 0x5B, 0x00, 0x68, 0x88, 0x05, 0x00, 0x00, 0xBA, 0x5C, 0x00, 0x00,
    0x00, 0xB8, 0xBD, 0xB9, 0x59, 0x00, 0xE8, 0xB5, 0xBF, 0x04, 0x00, 0x85, 0xC0, 0x74, 0x12, 0xBA,
    0x5C, 0x00, 0x00, 0x00, 0xB8, 0xD1, 0xB9, 0x59, 0x00, 0xE8, 0xA2, 0xBF, 0x04, 0x00, 0x40, 0xEB,
    0x05, 0xB8, 0xE5, 0xB9, 0x59, 0x00, 0x50, 0x6A, 0x00, 0x68, 0xF9, 0xB9, 0x59, 0x00, 0xE8, 0x4D,
    0x4B, 0xF0, 0xFF, 0x83, 0xC4, 0x18, 0x31, 0xF6, 0x89, 0x75, 0xF8, 0x30, 0xFF, 0x88, 0x3D, 0x50,
    0xD2, 0x5B, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0xC3,
];

pub const R601Y_480700_EA: u32 = 0x00480700;
pub const R601Y_480700_SIZE: usize = 399;
pub const R601Y_480700_FNV1A64: u64 = 0x03C3B8004CF48F83;
/// SHA-256 of the 399-byte body in every dump.
pub const R601Y_480700_SHA256: &str =
    "a17e0afde950c27978aa74875b56fb7594aac241a9f31d0f2585752d76d58182";
pub const R601Y_480700_CODE: [u8; 399] = [
    0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x38, 0x89, 0x45, 0xC8, 0x89, 0x55, 0xCC, 0x89, 0x5D, 0xD0,
    0x31, 0xD2, 0x89, 0x55, 0xD4, 0x89, 0x55, 0xDC, 0x31, 0xDB, 0x89, 0x55, 0xE0, 0x89, 0x55, 0xE4,
    0x89, 0x55, 0xE8, 0x89, 0x55, 0xEC, 0x89, 0x55, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x55, 0xF8, 0x89,
    0x55, 0xDC, 0x89, 0x55, 0xE0, 0xC7, 0x45, 0xE4, 0x80, 0x02, 0x00, 0x00, 0xC7, 0x45, 0xE8, 0xE0,
    0x01, 0x00, 0x00, 0x31, 0xC0, 0xB9, 0x0F, 0x00, 0x00, 0x00, 0xE8, 0x61, 0xED, 0x01, 0x00, 0x89,
    0x4D, 0xEC, 0x89, 0x5D, 0xD8, 0xEB, 0x24, 0x8B, 0x45, 0xD4, 0x31, 0xD2, 0xE8, 0xDF, 0xEA, 0x01,
    0x00, 0x98, 0x83, 0xC0, 0x0F, 0x01, 0x45, 0xEC, 0x83, 0x3D, 0x84, 0x92, 0x72, 0x00, 0x00, 0x74,
    0x28, 0x83, 0x45, 0xEC, 0x30, 0x8B, 0x45, 0xD8, 0xFF, 0x45, 0xD8, 0x8B, 0x45, 0xD8, 0x3B, 0x45,
    0xC8, 0x7D, 0x1C, 0x8B, 0x45, 0xD8, 0xC1, 0xE0, 0x02, 0x03, 0x45, 0xCC, 0x8B, 0x00, 0x89, 0x45,
    0xD4, 0x83, 0x7D, 0xD4, 0x00, 0x75, 0xC0, 0xEB, 0xDC, 0x83, 0x45, 0xEC, 0x3C, 0xEB, 0xD6, 0xC7,
    0x45, 0xF0, 0x3C, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xEC, 0x3B, 0x45, 0xE4, 0x7C, 0x07, 0x8B, 0x45,
    0xE4, 0x48, 0x89, 0x45, 0xEC, 0x8B, 0x45, 0xF0, 0x3B, 0x45, 0xE8, 0x7C, 0x07, 0x8B, 0x45, 0xE8,
    0x48, 0x89, 0x45, 0xF0, 0x83, 0x3D, 0x84, 0x92, 0x72, 0x00, 0x00, 0x75, 0x10, 0x81, 0x7D, 0xEC,
    0xBE, 0x00, 0x00, 0x00, 0x7D, 0x07, 0xC7, 0x45, 0xEC, 0xBE, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xE4,
    0x8B, 0x55, 0xE4, 0xC1, 0xFA, 0x1F, 0x2B, 0xC2, 0xD1, 0xF8, 0x8B, 0x5D, 0xDC, 0x01, 0xC3, 0x8B,
    0x45, 0xEC, 0x8B, 0x55, 0xEC, 0xC1, 0xFA, 0x1F, 0x2B, 0xC2, 0xD1, 0xF8, 0x29, 0xC3, 0x8D, 0x43,
    0x06, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xE8, 0x8B, 0x55, 0xE8, 0xC1, 0xFA, 0x1F, 0x2B, 0xC2, 0xD1,
    0xF8, 0x8B, 0x5D, 0xE0, 0x01, 0xC3, 0x8B, 0x45, 0xF0, 0x8B, 0x55, 0xF0, 0xC1, 0xFA, 0x1F, 0x2B,
    0xC2, 0xD1, 0xF8, 0x29, 0xC3, 0x89, 0x5D, 0xF8, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45,
    0xD0, 0xDB, 0x45, 0xFC, 0xD9, 0x18, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xD0, 0xDB,
    0x45, 0xFC, 0xD9, 0x58, 0x04, 0x8B, 0x45, 0xF4, 0x8B, 0x55, 0xEC, 0x01, 0xD0, 0x89, 0x45, 0xFC,
    0x8B, 0x45, 0xD0, 0xDB, 0x45, 0xFC, 0xD9, 0x58, 0x0C, 0x8B, 0x45, 0xF8, 0x8B, 0x4D, 0xF0, 0x01,
    0xC8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xD0, 0xDB, 0x45, 0xFC, 0x31, 0xDB, 0xD9, 0x58, 0x08, 0x8A,
    0x25, 0xC0, 0x87, 0x82, 0x00, 0x89, 0x1D, 0x9C, 0x6C, 0x72, 0x00, 0xF6, 0xC4, 0x01, 0x74, 0x0A,
    0xC7, 0x05, 0x9C, 0x6C, 0x72, 0x00, 0xFF, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x59, 0xC3,
];

pub const R601Y_49FA40_EA: u32 = 0x0049FA40;
pub const R601Y_49FA40_SIZE: usize = 367;
pub const R601Y_49FA40_FNV1A64: u64 = 0xD58DE8318B94ABA1;
/// SHA-256 of the 367-byte body in every dump.
pub const R601Y_49FA40_SHA256: &str =
    "b1bdb2a89e698b89d3dbd18630444248a5d77d208a7f421d2489111f7d7436bb";
pub const R601Y_49FA40_CODE: [u8; 367] = [
    0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x1C, 0x04, 0x00, 0x00, 0x89, 0x45, 0xE4, 0x89, 0x55,
    0xEC, 0x89, 0x5D, 0xE8, 0x89, 0x4D, 0xF0, 0x8B, 0x45, 0xF0, 0xE8, 0x51, 0xFA, 0xFF, 0xFF, 0x8B,
    0x45, 0xE4, 0x89, 0x45, 0xF4, 0x83, 0x7D, 0x10, 0x01, 0x74, 0x06, 0x83, 0x7D, 0x10, 0x04, 0x75,
    0x0E, 0x8B, 0x55, 0xF0, 0x8B, 0x45, 0xF4, 0xE8, 0xC4, 0xF7, 0xFF, 0xFF, 0x98, 0xEB, 0x23, 0x83,
    0x7D, 0x10, 0x02, 0x74, 0x06, 0x83, 0x7D, 0x10, 0x05, 0x75, 0x1A, 0x8B, 0x55, 0xF0, 0x8B, 0x45,
    0xF4, 0xE8, 0xAA, 0xF7, 0xFF, 0xFF, 0x0F, 0xBF, 0xD0, 0x89, 0xD0, 0xC1, 0xFA, 0x1F, 0x2B, 0xC2,
    0xD1, 0xF8, 0x29, 0x45, 0xEC, 0x8B, 0x45, 0x20, 0xE8, 0xC3, 0xE2, 0xFF, 0xFF, 0x8B, 0x45, 0x14,
    0xE8, 0x7B, 0xE0, 0xFF, 0xFF, 0x8B, 0x5D, 0xE8, 0x8B, 0x55, 0xEC, 0x8B, 0x45, 0xF4, 0xE8, 0x0D,
    0xEC, 0xFF, 0xFF, 0x83, 0x7D, 0x24, 0x00, 0x0F, 0x84, 0xDA, 0x00, 0x00, 0x00, 0x8B, 0x7D, 0xE4,
    0x29, 0xC9, 0x49, 0x31, 0xC0, 0xF2, 0xAE, 0xF7, 0xD1, 0x49, 0x8B, 0x5D, 0x18, 0x39, 0xD9, 0x77,
    0x2F, 0x8B, 0x55, 0xF0, 0x8B, 0x45, 0xE4, 0xE8, 0x54, 0xF7, 0xFF, 0xFF, 0x98, 0x89, 0x45, 0xF8,
    0x8B, 0x7D, 0xE4, 0x29, 0xC9, 0x49, 0x31, 0xC0, 0xF2, 0xAE, 0xF7, 0xD1, 0x49, 0x8B, 0x55, 0x18,
    0x29, 0xCA, 0x8D, 0x04, 0xD5, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0x01, 0x45, 0xF8, 0xEB, 0x71,
    0x8B, 0x75, 0xE4, 0x8D, 0xBD, 0xE4, 0xFB, 0xFF, 0xFF, 0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00,
    0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00,
    0x75, 0xE8, 0x5F, 0x8B, 0x45, 0x18, 0x30, 0xD2, 0x88, 0x94, 0x28, 0xE5, 0xFB, 0xFF, 0xFF, 0x8B,
    0x55, 0xF0, 0x8D, 0x85, 0xE4, 0xFB, 0xFF, 0xFF, 0xE8, 0xF3, 0xF6, 0xFF, 0xFF, 0x98, 0x89, 0x45,
    0xFC, 0x8B, 0x45, 0x18, 0x30, 0xF6, 0x88, 0xB4, 0x28, 0xE4, 0xFB, 0xFF, 0xFF, 0x8B, 0x55, 0xF0,
    0x8D, 0x85, 0xE4, 0xFB, 0xFF, 0xFF, 0xE8, 0xD5, 0xF6, 0xFF, 0xFF, 0x98, 0x48, 0x89, 0x45, 0xF8,
    0x8B, 0x45, 0xFC, 0x8B, 0x55, 0xF8, 0x29, 0xD0, 0x89, 0x45, 0x1C, 0x83, 0x7D, 0x1C, 0x01, 0x7D,
    0x07, 0xC7, 0x45, 0x1C, 0x07, 0x00, 0x00, 0x00, 0x8B, 0x45, 0x20, 0x8B, 0x5D, 0x1C, 0x8B, 0x55,
    0xE8, 0x83, 0xC2, 0x02, 0x50, 0x8B, 0x45, 0xEC, 0x8B, 0x75, 0xF8, 0xB9, 0x0C, 0x00, 0x00, 0x00,
    0x01, 0xF0, 0xE8, 0xA9, 0x7D, 0x09, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0xC2, 0x18, 0x00,
];

pub const R601Y_56AFAC_EA: u32 = 0x0056AFAC;
pub const R601Y_56AFAC_SIZE: usize = 355;
pub const R601Y_56AFAC_FNV1A64: u64 = 0x1C25DEDF21EA2004;
/// SHA-256 of the 355-byte body in every dump.
pub const R601Y_56AFAC_SHA256: &str =
    "b41e8c8ae542bf4187b2c8754fa6e8ce49bd7a4eb6aec6b21cf901bf4af2cfc6";
pub const R601Y_56AFAC_CODE: [u8; 355] = [
    0x92, 0x51, 0xA9, 0x07, 0x00, 0x00, 0x00, 0x0F, 0x85, 0x04, 0x01, 0x00, 0x00, 0x81, 0xEB, 0x80,
    0x00, 0x00, 0x00, 0x78, 0x7D, 0xDD, 0x02, 0xDD, 0x42, 0x20, 0xDD, 0x42, 0x40, 0xDD, 0x42, 0x60,
    0xD9, 0xCB, 0xDD, 0x42, 0x10, 0xDD, 0x42, 0x08, 0xDD, 0x42, 0x18, 0xD9, 0xCB, 0xDD, 0x18, 0xDD,
    0x58, 0x08, 0xDD, 0x58, 0x10, 0xDD, 0x58, 0x18, 0xD9, 0xC9, 0xDD, 0x42, 0x30, 0xDD, 0x42, 0x28,
    0xDD, 0x42, 0x38, 0xD9, 0xCB, 0xDD, 0x58, 0x20, 0xDD, 0x58, 0x28, 0xDD, 0x58, 0x30, 0xDD, 0x58,
    0x38, 0xDD, 0x42, 0x50, 0xDD, 0x42, 0x48, 0xDD, 0x42, 0x58, 0xD9, 0xCB, 0xDD, 0x58, 0x40, 0xDD,
    0x58, 0x48, 0xDD, 0x58, 0x50, 0xDD, 0x58, 0x58, 0xDD, 0x42, 0x70, 0xDD, 0x42, 0x68, 0xDD, 0x42,
    0x78, 0xD9, 0xCB, 0xDD, 0x58, 0x60, 0xDD, 0x58, 0x68, 0xDD, 0x58, 0x70, 0xDD, 0x58, 0x78, 0x81,
    0xC2, 0x80, 0x00, 0x00, 0x00, 0x05, 0x80, 0x00, 0x00, 0x00, 0x81, 0xEB, 0x80, 0x00, 0x00, 0x00,
    0x79, 0x83, 0x83, 0xC3, 0x60, 0x78, 0x25, 0xDD, 0x02, 0xDD, 0x42, 0x08, 0xD9, 0xC9, 0xDD, 0x18,
    0xDD, 0x58, 0x08, 0xDD, 0x42, 0x10, 0xDD, 0x42, 0x18, 0xD9, 0xC9, 0xDD, 0x58, 0x10, 0xDD, 0x58,
    0x18, 0x83, 0xC2, 0x20, 0x83, 0xC0, 0x20, 0x83, 0xEB, 0x20, 0x79, 0xDB, 0x83, 0xC3, 0x18, 0x78,
    0x0F, 0xDD, 0x02, 0xDD, 0x18, 0x83, 0xC2, 0x08, 0x83, 0xC0, 0x08, 0x83, 0xEB, 0x08, 0x79, 0xF1,
    0x83, 0xC3, 0x08, 0x75, 0x02, 0x59, 0xC3, 0x83, 0xFB, 0x04, 0x72, 0x0D, 0x8B, 0x0A, 0x83, 0xC2,
    0x04, 0x89, 0x08, 0x83, 0xC0, 0x04, 0x83, 0xEB, 0x04, 0x83, 0xFB, 0x02, 0x72, 0x0F, 0x66, 0x8B,
    0x0A, 0x83, 0xC2, 0x02, 0x66, 0x89, 0x08, 0x83, 0xC0, 0x02, 0x83, 0xEB, 0x02, 0x83, 0xFB, 0x01,
    0x72, 0x0D, 0x8A, 0x0A, 0x83, 0xC2, 0x01, 0x88, 0x08, 0x83, 0xC0, 0x01, 0x83, 0xEB, 0x01, 0x59,
    0xC3, 0xA9, 0x01, 0x00, 0x00, 0x00, 0x74, 0x12, 0x83, 0xFB, 0x01, 0x7C, 0x0D, 0x8A, 0x0A, 0x83,
    0xC2, 0x01, 0x88, 0x08, 0x83, 0xC0, 0x01, 0x83, 0xEB, 0x01, 0xA9, 0x02, 0x00, 0x00, 0x00, 0x74,
    0x14, 0x83, 0xFB, 0x02, 0x7C, 0x0F, 0x66, 0x8B, 0x0A, 0x83, 0xC2, 0x02, 0x66, 0x89, 0x08, 0x83,
    0xC0, 0x02, 0x83, 0xEB, 0x02, 0xA9, 0x04, 0x00, 0x00, 0x00, 0x74, 0x12, 0x83, 0xFB, 0x04, 0x7C,
    0x0D, 0x8B, 0x0A, 0x83, 0xC2, 0x04, 0x89, 0x08, 0x83, 0xC0, 0x04, 0x83, 0xEB, 0x04, 0xE9, 0xAA,
    0xFE, 0xFF, 0xFF,
];

pub const R601Y_450B50_EA: u32 = 0x00450B50;
pub const R601Y_450B50_SIZE: usize = 345;
pub const R601Y_450B50_FNV1A64: u64 = 0x622BAAB1D3164925;
/// SHA-256 of the 345-byte body in every dump.
pub const R601Y_450B50_SHA256: &str =
    "ee2e2e859a3f1012a2505f4ece7bee94fc09068d697040ee7c6943eb9c4e6704";
pub const R601Y_450B50_CODE: [u8; 345] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x44, 0x89, 0x45, 0xE4, 0x89, 0x55, 0xF4, 0x89, 0x5D, 0xE8, 0x89,
    0x4D, 0xEC, 0x8B, 0x45, 0x08, 0xC7, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xEC, 0xC7, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x31, 0xD2, 0x89, 0x55, 0xF8, 0x8B, 0x45, 0xE4, 0x8D, 0x55, 0xBC, 0xE8,
    0x0C, 0x0D, 0x00, 0x00, 0x89, 0x45, 0xF0, 0x83, 0x7D, 0xF0, 0x00, 0x0F, 0x84, 0x10, 0x01, 0x00,
    0x00, 0x8B, 0x4D, 0xE8, 0x8D, 0x55, 0xF4, 0x8D, 0x45, 0xE4, 0x31, 0xDB, 0xE8, 0x4F, 0x05, 0x00,
    0x00, 0x89, 0x45, 0xF0, 0x83, 0x7D, 0xF0, 0x00, 0x75, 0x0A, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE9,
    0xEF, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xE8, 0xBA, 0x70, 0xBC, 0x67, 0x00, 0xE8, 0xCF, 0xF5, 0xFF,
    0xFF, 0x89, 0x45, 0xF0, 0x83, 0x7D, 0xF0, 0x00, 0x0F, 0x84, 0xD3, 0x00, 0x00, 0x00, 0xBA, 0xC7,
    0x34, 0x59, 0x00, 0xB8, 0x70, 0xBC, 0x67, 0x00, 0xE8, 0x3B, 0x55, 0x0F, 0x00, 0x89, 0x45, 0xF8,
    0x83, 0x7D, 0xF8, 0x00, 0x75, 0x0B, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC2, 0x04,
    0x00, 0x8B, 0x45, 0xF8, 0xBB, 0x02, 0x00, 0x00, 0x00, 0x31, 0xD2, 0xE8, 0x98, 0x72, 0x0F, 0x00,
    0x8B, 0x45, 0xF8, 0xE8, 0x48, 0xC4, 0x0F, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF8, 0x31, 0xDB,
    0x31, 0xD2, 0xE8, 0x81, 0x72, 0x0F, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x55, 0x08, 0x89, 0x02, 0x8B,
    0x55, 0x08, 0xBB, 0x10, 0x00, 0x00, 0x00, 0xB8, 0xCA, 0x34, 0x59, 0x00, 0x8B, 0x12, 0xE8, 0x5D,
    0x4D, 0x0F, 0x00, 0x8B, 0x55, 0xEC, 0x89, 0x02, 0x8B, 0x45, 0xEC, 0x83, 0x38, 0x00, 0x74, 0x2F,
    0x8B, 0x4D, 0xF8, 0x8B, 0x55, 0x08, 0x8B, 0x12, 0x8B, 0x45, 0xEC, 0xBB, 0x01, 0x00, 0x00, 0x00,
    0x8B, 0x00, 0xE8, 0xB9, 0x73, 0x0F, 0x00, 0x83, 0xF8, 0x01, 0x75, 0x13, 0x8B, 0x45, 0xF8, 0xE8,
    0x6C, 0x56, 0x0F, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC2, 0x04, 0x00, 0x8B,
    0x45, 0xEC, 0x83, 0x38, 0x00, 0x74, 0x13, 0x8B, 0x45, 0xEC, 0x8B, 0x00, 0xE8, 0xAF, 0x4E, 0x0F,
    0x00, 0x8B, 0x45, 0xEC, 0xC7, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0x08, 0xC7, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x08, 0x8B, 0x45, 0xF8, 0xE8, 0x2F, 0x56, 0x0F,
    0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC2, 0x04, 0x00,
];

// ---- sub_4C3570 dump (all seven dumps) ----------------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R601y4c3570Dump {
    pub g_825d6c: u32,
    pub g_7421a8: u32,
    pub g_7c4bec: i32,
    pub g_7c4bf4: i32,
    pub g_68a15c_16: u32,
    pub ptr0: u32,
    pub ptr10: u32,
    pub res0: [u32; 3],
    pub res10: [u32; 3],
    pub cfg0: [u32; 21],
    pub cfg1: [u32; 21],
    pub default_colors: [u32; 7],
}
pub const R601Y_4C3570_DUMP: [R601y4c3570Dump; 7] = [
    R601y4c3570Dump {
        g_825d6c: 0x0,
        g_7421a8: 0x0,
        g_7c4bec: 0,
        g_7c4bf4: 0,
        g_68a15c_16: 0xA,
        ptr0: 0x52EF880,
        ptr10: 0x52F5120,
        res0: [0x3F666666, 0x3F352D5A, 0x4018F5C3],
        res10: [0x3F7FFFFF, 0x3F210C51, 0x400F0A3D],
        cfg0: [
            0x65766952, 0x310072, 0x0, 0x10, 0xA, 0x0, 0x1, 0x0, 0x80D2CFC6, 0x0, 0x0, 0x0, 0x0,
            0x3F800000, 0x0, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x1,
        ],
        cfg1: [
            0x0, 0x0, 0x0, 0x6, 0x0, 0x0, 0x1, 0x0, 0x7F0083A0, 0x0, 0x0, 0x0, 0x1, 0x3F800000,
            0x0, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x0,
        ],
        default_colors: [
            0x3F800000, 0x0, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
        ],
    },
    R601y4c3570Dump {
        g_825d6c: 0x0,
        g_7421a8: 0x0,
        g_7c4bec: 0,
        g_7c4bf4: 0,
        g_68a15c_16: 0xA,
        ptr0: 0x295F880,
        ptr10: 0x2965120,
        res0: [0x3F666666, 0x3F352D5A, 0x4018F5C3],
        res10: [0x3F7FFFFF, 0x3F210C51, 0x400F0A3D],
        cfg0: [
            0x65766952, 0x310072, 0x0, 0x10, 0xA, 0x0, 0x1, 0x0, 0x80D2CFC6, 0x0, 0x0, 0x0, 0x0,
            0x3F800000, 0x0, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x1,
        ],
        cfg1: [
            0x0, 0x0, 0x0, 0x6, 0x0, 0x0, 0x1, 0x0, 0x7F0083A0, 0x0, 0x0, 0x0, 0x1, 0x3F800000,
            0x0, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x0,
        ],
        default_colors: [
            0x3F800000, 0x0, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
        ],
    },
    R601y4c3570Dump {
        g_825d6c: 0x0,
        g_7421a8: 0x0,
        g_7c4bec: 0,
        g_7c4bf4: 0,
        g_68a15c_16: 0xA,
        ptr0: 0x2A0F880,
        ptr10: 0x2A15120,
        res0: [0x3F666666, 0x3F352D5A, 0x4018F5C3],
        res10: [0x3F7FFFFF, 0x3F210C51, 0x400F0A3D],
        cfg0: [
            0x65766952, 0x310072, 0x0, 0x10, 0xA, 0x0, 0x1, 0x0, 0x80D2CFC6, 0x0, 0x0, 0x0, 0x0,
            0x3F800000, 0x0, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x1,
        ],
        cfg1: [
            0x0, 0x0, 0x0, 0x6, 0x0, 0x0, 0x1, 0x0, 0x7F0083A0, 0x0, 0x0, 0x0, 0x1, 0x3F800000,
            0x0, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x0,
        ],
        default_colors: [
            0x3F800000, 0x0, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
        ],
    },
    R601y4c3570Dump {
        g_825d6c: 0x0,
        g_7421a8: 0x0,
        g_7c4bec: 0,
        g_7c4bf4: 0,
        g_68a15c_16: 0xA,
        ptr0: 0x297F880,
        ptr10: 0x2985120,
        res0: [0x3F666666, 0x3F352D5A, 0x4018F5C3],
        res10: [0x3F7FFFFF, 0x3F210C51, 0x400F0A3D],
        cfg0: [
            0x65766952, 0x310072, 0x0, 0x10, 0xA, 0x0, 0x1, 0x0, 0x80D2CFC6, 0x0, 0x0, 0x0, 0x0,
            0x3F800000, 0x0, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x1,
        ],
        cfg1: [
            0x0, 0x0, 0x0, 0x6, 0x0, 0x0, 0x1, 0x0, 0x7F0083A0, 0x0, 0x0, 0x0, 0x1, 0x3F800000,
            0x0, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x0,
        ],
        default_colors: [
            0x3F800000, 0x0, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
        ],
    },
    R601y4c3570Dump {
        g_825d6c: 0x0,
        g_7421a8: 0x0,
        g_7c4bec: 0,
        g_7c4bf4: 0,
        g_68a15c_16: 0xA,
        ptr0: 0x295F880,
        ptr10: 0x2965120,
        res0: [0x3F666666, 0x3F352D5A, 0x4018F5C3],
        res10: [0x3F7FFFFF, 0x3F210C51, 0x400F0A3D],
        cfg0: [
            0x65766952, 0x310072, 0x0, 0x10, 0xA, 0x0, 0x1, 0x0, 0x80D2CFC6, 0x0, 0x0, 0x0, 0x0,
            0x3F800000, 0x0, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x1,
        ],
        cfg1: [
            0x0, 0x0, 0x0, 0x6, 0x0, 0x0, 0x1, 0x0, 0x7F0083A0, 0x0, 0x0, 0x0, 0x1, 0x3F800000,
            0x0, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x0,
        ],
        default_colors: [
            0x3F800000, 0x0, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
        ],
    },
    R601y4c3570Dump {
        g_825d6c: 0x0,
        g_7421a8: 0x0,
        g_7c4bec: 0,
        g_7c4bf4: 0,
        g_68a15c_16: 0xA,
        ptr0: 0x295F880,
        ptr10: 0x2965120,
        res0: [0x3F666666, 0x3F352D5A, 0x4018F5C3],
        res10: [0x3F7FFFFF, 0x3F210C51, 0x400F0A3D],
        cfg0: [
            0x65766952, 0x310072, 0x0, 0x10, 0xA, 0x0, 0x1, 0x0, 0x80D2CFC6, 0x0, 0x0, 0x0, 0x0,
            0x3F800000, 0x0, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x1,
        ],
        cfg1: [
            0x0, 0x0, 0x0, 0x6, 0x0, 0x0, 0x1, 0x0, 0x7F0083A0, 0x0, 0x0, 0x0, 0x1, 0x3F800000,
            0x0, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x0,
        ],
        default_colors: [
            0x3F800000, 0x0, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
        ],
    },
    R601y4c3570Dump {
        g_825d6c: 0x0,
        g_7421a8: 0x0,
        g_7c4bec: 0,
        g_7c4bf4: 0,
        g_68a15c_16: 0xA,
        ptr0: 0x28DF880,
        ptr10: 0x28E5120,
        res0: [0x3F666666, 0x3F352D5A, 0x4018F5C3],
        res10: [0x3F7FFFFF, 0x3F210C51, 0x400F0A3D],
        cfg0: [
            0x65766952, 0x310072, 0x0, 0x10, 0xA, 0x0, 0x1, 0x0, 0x80D2CFC6, 0x0, 0x0, 0x0, 0x0,
            0x3F800000, 0x0, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x1,
        ],
        cfg1: [
            0x0, 0x0, 0x0, 0x6, 0x0, 0x0, 0x1, 0x0, 0x7F0083A0, 0x0, 0x0, 0x0, 0x1, 0x3F800000,
            0x0, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x0,
        ],
        default_colors: [
            0x3F800000, 0x0, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
        ],
    },
];
pub const R601Y_4C3570_CFG0_DWORDS: [u32; 21] = [
    0x65766952, 0x310072, 0x0, 0x10, 0xA, 0x0, 0x1, 0x0, 0x80D2CFC6, 0x0, 0x0, 0x0, 0x0,
    0x3F800000, 0x0, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x1,
];
pub const R601Y_4C3570_CFG1_DWORDS: [u32; 21] = [
    0x0, 0x0, 0x0, 0x6, 0x0, 0x0, 0x1, 0x0, 0x7F0083A0, 0x0, 0x0, 0x0, 0x1, 0x3F800000, 0x0,
    0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x0,
];
pub const R601Y_4C3570_DEFAULT_COLORS: [u32; 7] = [
    0x3F800000, 0x0, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000, 0x3F800000,
];
pub const R601Y_4C3570_RES0: [u32; 3] = [0x3F666666, 0x3F352D5A, 0x4018F5C3];
pub const R601Y_4C3570_RES10: [u32; 3] = [0x3F7FFFFF, 0x3F210C51, 0x400F0A3D];
pub const R601Y_4C3570_CFG0_NAME: &str = "River";
pub const R601Y_4C3570_CFG0_EA: u32 = 0x007C4B30;
pub const R601Y_4C3570_CFG1_EA: u32 = 0x007C4B84;
pub const R601Y_4C3570_DEFAULT_COLORS_EA: u32 = 0x005BA268;
pub const R601Y_4C3570_G68A15C_EA: u32 = 0x0068A15C;
pub const R601Y_4C3570_G68A094_EA: u32 = 0x0068A094;
pub const R601Y_4C3570_RESOURCE_OFFSET: u32 = 940;
pub const R601Y_4C3570_G825D6C_EA: u32 = 0x00825D6C;
pub const R601Y_4C3570_G7421A8_EA: u32 = 0x007421A8;
pub const R601Y_4C3570_G7C4BEC_EA: u32 = 0x007C4BEC;
pub const R601Y_4C3570_G7C4BF4_EA: u32 = 0x007C4BF4;

// ---- sub_452DA0 dump: score table 0x5B87F8 (i16[8]) ---------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R601y452da0Dump {
    pub score8: [i16; 8],
    pub window: [i16; 56],
    pub prefix: u16,
    pub g_5b0718: [u32; 7],
}
pub const R601Y_452DA0_DUMP: [R601y452da0Dump; 7] = [
    R601y452da0Dump {
        score8: [30, 25, 20, 16, 12, 8, 4, 0],
        window: [
            30, 25, 20, 16, 12, 8, 4, 0, 10, 0, 8, 0, 6, 0, 5, 0, 4, 0, 3, 0, 2, 0, 1, 0, 15, 0,
            12, 0, 9, 0, 6, 0, 4, 0, 3, 0, 2, 0, 1, 0, 20, 0, 15, 0, 12, 0, 10, 0, 8, 0, 4, 0, 3,
            0, 2, 0,
        ],
        prefix: 0,
        g_5b0718: [0x1, 0x2, 0x2, 0x2, 0x2, 0x1, 0x1],
    },
    R601y452da0Dump {
        score8: [30, 25, 20, 16, 12, 8, 4, 0],
        window: [
            30, 25, 20, 16, 12, 8, 4, 0, 10, 0, 8, 0, 6, 0, 5, 0, 4, 0, 3, 0, 2, 0, 1, 0, 15, 0,
            12, 0, 9, 0, 6, 0, 4, 0, 3, 0, 2, 0, 1, 0, 20, 0, 15, 0, 12, 0, 10, 0, 8, 0, 4, 0, 3,
            0, 2, 0,
        ],
        prefix: 0,
        g_5b0718: [0x1, 0x2, 0x2, 0x2, 0x2, 0x1, 0x1],
    },
    R601y452da0Dump {
        score8: [30, 25, 20, 16, 12, 8, 4, 0],
        window: [
            30, 25, 20, 16, 12, 8, 4, 0, 10, 0, 8, 0, 6, 0, 5, 0, 4, 0, 3, 0, 2, 0, 1, 0, 15, 0,
            12, 0, 9, 0, 6, 0, 4, 0, 3, 0, 2, 0, 1, 0, 20, 0, 15, 0, 12, 0, 10, 0, 8, 0, 4, 0, 3,
            0, 2, 0,
        ],
        prefix: 0,
        g_5b0718: [0x1, 0x2, 0x2, 0x2, 0x2, 0x1, 0x1],
    },
    R601y452da0Dump {
        score8: [30, 25, 20, 16, 12, 8, 4, 0],
        window: [
            30, 25, 20, 16, 12, 8, 4, 0, 10, 0, 8, 0, 6, 0, 5, 0, 4, 0, 3, 0, 2, 0, 1, 0, 15, 0,
            12, 0, 9, 0, 6, 0, 4, 0, 3, 0, 2, 0, 1, 0, 20, 0, 15, 0, 12, 0, 10, 0, 8, 0, 4, 0, 3,
            0, 2, 0,
        ],
        prefix: 0,
        g_5b0718: [0x1, 0x2, 0x2, 0x2, 0x2, 0x1, 0x1],
    },
    R601y452da0Dump {
        score8: [30, 25, 20, 16, 12, 8, 4, 0],
        window: [
            30, 25, 20, 16, 12, 8, 4, 0, 10, 0, 8, 0, 6, 0, 5, 0, 4, 0, 3, 0, 2, 0, 1, 0, 15, 0,
            12, 0, 9, 0, 6, 0, 4, 0, 3, 0, 2, 0, 1, 0, 20, 0, 15, 0, 12, 0, 10, 0, 8, 0, 4, 0, 3,
            0, 2, 0,
        ],
        prefix: 0,
        g_5b0718: [0x1, 0x2, 0x2, 0x2, 0x2, 0x1, 0x1],
    },
    R601y452da0Dump {
        score8: [30, 25, 20, 16, 12, 8, 4, 0],
        window: [
            30, 25, 20, 16, 12, 8, 4, 0, 10, 0, 8, 0, 6, 0, 5, 0, 4, 0, 3, 0, 2, 0, 1, 0, 15, 0,
            12, 0, 9, 0, 6, 0, 4, 0, 3, 0, 2, 0, 1, 0, 20, 0, 15, 0, 12, 0, 10, 0, 8, 0, 4, 0, 3,
            0, 2, 0,
        ],
        prefix: 0,
        g_5b0718: [0x1, 0x2, 0x2, 0x2, 0x2, 0x1, 0x1],
    },
    R601y452da0Dump {
        score8: [30, 25, 20, 16, 12, 8, 4, 0],
        window: [
            30, 25, 20, 16, 12, 8, 4, 0, 10, 0, 8, 0, 6, 0, 5, 0, 4, 0, 3, 0, 2, 0, 1, 0, 15, 0,
            12, 0, 9, 0, 6, 0, 4, 0, 3, 0, 2, 0, 1, 0, 20, 0, 15, 0, 12, 0, 10, 0, 8, 0, 4, 0, 3,
            0, 2, 0,
        ],
        prefix: 0,
        g_5b0718: [0x1, 0x2, 0x2, 0x2, 0x2, 0x1, 0x1],
    },
];
pub const R601Y_452DA0_SCORE8: [i16; 8] = [30, 25, 20, 16, 12, 8, 4, 0];
pub const R601Y_452DA0_WINDOW: [i16; 56] = [
    30, 25, 20, 16, 12, 8, 4, 0, 10, 0, 8, 0, 6, 0, 5, 0, 4, 0, 3, 0, 2, 0, 1, 0, 15, 0, 12, 0, 9,
    0, 6, 0, 4, 0, 3, 0, 2, 0, 1, 0, 20, 0, 15, 0, 12, 0, 10, 0, 8, 0, 4, 0, 3, 0, 2, 0,
];
pub const R601Y_452DA0_TABLE_EA: u32 = 0x005B87F6;
pub const R601Y_452DA0_I16_EA: u32 = 0x005B87F8;
pub const R601Y_452DA0_G5B0718_EA: u32 = 0x005B0718;
pub const R601Y_452DA0_ROW_STRIDE: u32 = 512;
pub const R601Y_452DA0_CELL_STRIDE: u32 = 64;
pub const R601Y_452DA0_CELL_OFFSET: u32 = 12;
pub const R601Y_452DA0_SENTINEL: i32 = -1;

// ---------------------------------------------------------------------------
// Round648 dump-data oracle for sub_452DA0 (retail_dump_align601_y)
//
// The seven snapshots each hold the class-3 Tiers FILE block (0x1000 B =
// first 4096 bytes of the 8880-byte record) at the address below.  All
// seven blocks are byte-identical and contain only the header
// [7,1,0x22b0,0]; the 512-byte placement grid (offset 12..4096) is all
// zero.  Bytes past 0x1c7a70 belong to the next allocation, not the record.
pub const R648_452DA0_TIERS_PTR: [u32; 7] = [
    0x001C6A70, 0x001E6818, 0x001E6818, 0x001F6800, 0x001E6800, 0x001F6730, 0x001E6740,
];
pub const R648_452DA0_TIERS_BLOCK_SHA256: &str =
    "bd1b0e3ac66f6f0197bec83def0004c1640de1d6f850e05799c3926f53bbc76a";
pub const R648_452DA0_TIERS_HEADER: [u32; 4] = [7, 1, 0x22b0, 0];
pub const R648_452DA0_TIERS_BLOCK_NONZERO_DWORDS: [u32; 3] = [0, 4, 8];
pub const R648_452DA0_TIERDEF_BASE: [u32; 7] = [
    0x001C29D4, 0x001E277C, 0x001E277C, 0x001F2764, 0x001E2764, 0x001F2694, 0x001E26A4,
];
pub const R648_452DA0_CIRCDEF_BASE: [u32; 7] = [
    0x001C1A88, 0x001E1830, 0x001E1830, 0x001F1818, 0x001E1818, 0x001F1748, 0x001E1758,
];
// 451120(key) over the real class-5 stream (starts at record index 1 -> TierDef id 2)
pub const R648_452DA0_ORACLE_451120_KEYS: [u32; 5] = [1, 2, 3, 11, 12];
pub const R648_452DA0_ORACLE_451120_RET: [u32; 5] = [0, 1, 1, 1, 0];
// 451150(id) over the real class-6 stream
pub const R648_452DA0_ORACLE_451150_IDS: [u32; 4] = [1, 3, 12, 13];
pub const R648_452DA0_ORACLE_451150_RET: [u32; 4] = [0, 1, 1, 0];
// 451060(keys 1,1): the only class-3 record is index 0; lookup starts at index 1 -> EOF.
pub const R648_452DA0_ORACLE_451060_1_1_RET: u32 = 0;
// Running the real 452DA0 with a1 = the dump Tiers record (key1=1) returns 0;
// *a3 stays untouched and acc stays zero (the TierDef lookup cannot resolve id 1).
pub const R648_452DA0_ORACLE_REAL_RECORD_RET: u32 = 0;
pub const R648_452DA0_ORACLE_REAL_RECORD_OUT_SENTINEL: u32 = 0xDEADBEEF;

/// One positive-case row of the full dump-code oracle.  `sums` are the
/// eight acc column sums produced by the dump grid/mode/rows/cols and the
/// dumped score window; mode/rows/cols come from the CircDef record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R648452da0OracleCase {
    pub key: u32,
    pub a2: u32,
    pub mode: i32,
    pub rows: i32,
    pub cols: i32,
    pub out: u32,
    pub sums: [i32; 8],
}
pub const R648_452DA0_ORACLE_POSITIVE: [R648452da0OracleCase; 10] = [
    R648452da0OracleCase {
        key: 2,
        a2: 0,
        mode: 0,
        rows: 4,
        cols: 7,
        out: 7,
        sums: [120, 120, 120, 120, 120, 120, 120, 120],
    },
    R648452da0OracleCase {
        key: 2,
        a2: 1,
        mode: 1,
        rows: 5,
        cols: 5,
        out: 5,
        sums: [150, 150, 150, 150, 150, 150, 0, 0],
    },
    R648452da0OracleCase {
        key: 2,
        a2: 2,
        mode: 2,
        rows: 1,
        cols: 1,
        out: 1,
        sums: [1, 1, 0, 0, 0, 0, 0, 0],
    },
    R648452da0OracleCase {
        key: 3,
        a2: 0,
        mode: 0,
        rows: 2,
        cols: 7,
        out: 7,
        sums: [60, 60, 60, 60, 60, 60, 60, 60],
    },
    R648452da0OracleCase {
        key: 3,
        a2: 1,
        mode: 0,
        rows: 3,
        cols: 4,
        out: 4,
        sums: [90, 90, 90, 90, 90, 0, 0, 0],
    },
    R648452da0OracleCase {
        key: 3,
        a2: 2,
        mode: 1,
        rows: 5,
        cols: 5,
        out: 5,
        sums: [150, 150, 150, 150, 150, 150, 0, 0],
    },
    R648452da0OracleCase {
        key: 3,
        a2: 3,
        mode: 2,
        rows: 1,
        cols: 1,
        out: 1,
        sums: [1, 1, 0, 0, 0, 0, 0, 0],
    },
    R648452da0OracleCase {
        key: 4,
        a2: 0,
        mode: 0,
        rows: 3,
        cols: 5,
        out: 5,
        sums: [90, 90, 90, 90, 90, 90, 0, 0],
    },
    R648452da0OracleCase {
        key: 5,
        a2: 0,
        mode: 0,
        rows: 4,
        cols: 7,
        out: 7,
        sums: [120, 120, 120, 120, 120, 120, 120, 120],
    },
    R648452da0OracleCase {
        key: 5,
        a2: 1,
        mode: 0,
        rows: 4,
        cols: 5,
        out: 5,
        sums: [120, 120, 120, 120, 120, 120, 0, 0],
    },
];
/// The remaining 30 oracle rows: (tier key, a2) return 0 and leave *a3
/// at its sentinel (missing CircDef id or a2 >= TierDef field12).
pub const R648_452DA0_ORACLE_NEGATIVE: [(u32, u32); 30] = [
    (2, 3),
    (3, 4),
    (4, 1),
    (5, 2),
    (5, 3),
    (5, 4),
    (5, 5),
    (6, 0),
    (6, 1),
    (6, 2),
    (6, 3),
    (6, 4),
    (7, 0),
    (7, 1),
    (8, 0),
    (8, 1),
    (8, 2),
    (8, 3),
    (8, 4),
    (8, 5),
    (9, 0),
    (9, 1),
    (9, 2),
    (9, 3),
    (9, 4),
    (9, 5),
    (10, 0),
    (10, 1),
    (11, 0),
    (11, 1),
];
/// a5 row-limit override: (a5, acc[0].sum) for key=2, a2=0, CircDef3
/// (rows=4, cols=7, mode=0, all-zero grid).  a5 != -1 uses a5+1 rows and
/// ignores the declared row count, so a5=10 reads 11 zero rows.
pub const R648_452DA0_ORACLE_A5: [(i32, i32); 6] =
    [(0, 30), (1, 60), (2, 90), (3, 120), (4, 150), (10, 330)];

// ---- sub_4920F0 dump: menu flag gates ------------------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R601y4920f0Dump {
    pub g_729284: u32,
    pub g_729290: u32,
    pub g_729294: u32,
    pub g_7c4bec: i32,
    pub g_7c4bf4: i32,
    pub g_72b5bc: u32,
    pub g_5c3998: u32,
}
pub const R601Y_4920F0_DUMP: [R601y4920f0Dump; 7] = [
    R601y4920f0Dump {
        g_729284: 1,
        g_729290: 0x0,
        g_729294: 0,
        g_7c4bec: 0,
        g_7c4bf4: 0,
        g_72b5bc: 0,
        g_5c3998: 0,
    },
    R601y4920f0Dump {
        g_729284: 1,
        g_729290: 0x0,
        g_729294: 0,
        g_7c4bec: 0,
        g_7c4bf4: 0,
        g_72b5bc: 0,
        g_5c3998: 0,
    },
    R601y4920f0Dump {
        g_729284: 1,
        g_729290: 0x0,
        g_729294: 0,
        g_7c4bec: 0,
        g_7c4bf4: 0,
        g_72b5bc: 0,
        g_5c3998: 0,
    },
    R601y4920f0Dump {
        g_729284: 1,
        g_729290: 0x0,
        g_729294: 0,
        g_7c4bec: 0,
        g_7c4bf4: 0,
        g_72b5bc: 0,
        g_5c3998: 0,
    },
    R601y4920f0Dump {
        g_729284: 1,
        g_729290: 0x0,
        g_729294: 0,
        g_7c4bec: 0,
        g_7c4bf4: 0,
        g_72b5bc: 0,
        g_5c3998: 0,
    },
    R601y4920f0Dump {
        g_729284: 0,
        g_729290: 0x321D740,
        g_729294: 0,
        g_7c4bec: 0,
        g_7c4bf4: 0,
        g_72b5bc: 1,
        g_5c3998: 0,
    },
    R601y4920f0Dump {
        g_729284: 1,
        g_729290: 0x0,
        g_729294: 0,
        g_7c4bec: 0,
        g_7c4bf4: 0,
        g_72b5bc: 0,
        g_5c3998: 0,
    },
];
pub const R601Y_4920F0_STRINGS: [&str; 7] = [
    "mmnu", "%s%s.qfs", "%s%sfsh", "racenow", "credits", "CommPan", "racenow",
];
pub const R601Y_4920F0_STRING_EAS: [u32; 7] = [
    0x00597367, 0x0059736C, 0x00597375, 0x0059737D, 0x00597385, 0x0059738D, 0x00597395,
];
pub const R601Y_4920F0_G729284_EA: u32 = 0x00729284;
pub const R601Y_4920F0_G729290_EA: u32 = 0x00729290;
pub const R601Y_4920F0_G729294_EA: u32 = 0x00729294;
pub const R601Y_4920F0_G7C4BEC_EA: u32 = 0x007C4BEC;
pub const R601Y_4920F0_G7C4BF4_EA: u32 = 0x007C4BF4;

// ---- sub_4FC3F0 dump: version gate ---------------------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R601y4fc3f0Dump {
    pub g_82650c: u16,
    pub g_82650e: u16,
    pub g_82651c: u32,
    pub g_9e6d54: u32,
    pub g_5c3ad1: u8,
    pub g_5bd250: u8,
    pub local_version: [u8; 50],
    pub host_version: [u8; 50],
}
pub const R601Y_4FC3F0_DUMP: [R601y4fc3f0Dump; 7] = [
    R601y4fc3f0Dump {
        g_82650c: 1,
        g_82650e: 0,
        g_82651c: 0,
        g_9e6d54: 4066,
        g_5c3ad1: 0,
        g_5bd250: 0,
        local_version: [
            0x34, 0x2E, 0x35, 0x30, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x32, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0xBA, 0xA6, 0x59, 0x00, 0xC0, 0xA6, 0x59, 0x00, 0xC6, 0xA6,
            0x59, 0x00, 0xCC, 0xA6, 0x59, 0x00, 0xD2, 0xA6,
        ],
        host_version: [
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ],
    },
    R601y4fc3f0Dump {
        g_82650c: 1,
        g_82650e: 0,
        g_82651c: 0,
        g_9e6d54: 3960,
        g_5c3ad1: 0,
        g_5bd250: 0,
        local_version: [
            0x34, 0x2E, 0x35, 0x30, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x32, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0xBA, 0xA6, 0x59, 0x00, 0xC0, 0xA6, 0x59, 0x00, 0xC6, 0xA6,
            0x59, 0x00, 0xCC, 0xA6, 0x59, 0x00, 0xD2, 0xA6,
        ],
        host_version: [
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ],
    },
    R601y4fc3f0Dump {
        g_82650c: 1,
        g_82650e: 0,
        g_82651c: 0,
        g_9e6d54: 3962,
        g_5c3ad1: 0,
        g_5bd250: 0,
        local_version: [
            0x34, 0x2E, 0x35, 0x30, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x32, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0xBA, 0xA6, 0x59, 0x00, 0xC0, 0xA6, 0x59, 0x00, 0xC6, 0xA6,
            0x59, 0x00, 0xCC, 0xA6, 0x59, 0x00, 0xD2, 0xA6,
        ],
        host_version: [
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ],
    },
    R601y4fc3f0Dump {
        g_82650c: 1,
        g_82650e: 0,
        g_82651c: 0,
        g_9e6d54: 4527,
        g_5c3ad1: 0,
        g_5bd250: 0,
        local_version: [
            0x34, 0x2E, 0x35, 0x30, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x32, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0xBA, 0xA6, 0x59, 0x00, 0xC0, 0xA6, 0x59, 0x00, 0xC6, 0xA6,
            0x59, 0x00, 0xCC, 0xA6, 0x59, 0x00, 0xD2, 0xA6,
        ],
        host_version: [
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ],
    },
    R601y4fc3f0Dump {
        g_82650c: 1,
        g_82650e: 0,
        g_82651c: 0,
        g_9e6d54: 4527,
        g_5c3ad1: 0,
        g_5bd250: 0,
        local_version: [
            0x34, 0x2E, 0x35, 0x30, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x32, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0xBA, 0xA6, 0x59, 0x00, 0xC0, 0xA6, 0x59, 0x00, 0xC6, 0xA6,
            0x59, 0x00, 0xCC, 0xA6, 0x59, 0x00, 0xD2, 0xA6,
        ],
        host_version: [
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ],
    },
    R601y4fc3f0Dump {
        g_82650c: 1,
        g_82650e: 0,
        g_82651c: 0,
        g_9e6d54: 2328,
        g_5c3ad1: 0,
        g_5bd250: 0,
        local_version: [
            0x34, 0x2E, 0x35, 0x30, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x32, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0xBA, 0xA6, 0x59, 0x00, 0xC0, 0xA6, 0x59, 0x00, 0xC6, 0xA6,
            0x59, 0x00, 0xCC, 0xA6, 0x59, 0x00, 0xD2, 0xA6,
        ],
        host_version: [
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ],
    },
    R601y4fc3f0Dump {
        g_82650c: 1,
        g_82650e: 0,
        g_82651c: 0,
        g_9e6d54: 5712,
        g_5c3ad1: 0,
        g_5bd250: 0,
        local_version: [
            0x34, 0x2E, 0x35, 0x30, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x32, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0xBA, 0xA6, 0x59, 0x00, 0xC0, 0xA6, 0x59, 0x00, 0xC6, 0xA6,
            0x59, 0x00, 0xCC, 0xA6, 0x59, 0x00, 0xD2, 0xA6,
        ],
        host_version: [
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ],
    },
];
pub const R601Y_4FC3F0_VERSION_TEXT: &str = "4.50";
pub const R601Y_4FC3F0_FORMAT: &str =
    "AMF=%d %s(%d) \nGame Versions Differ:\nLocal = %s\nHost  = %s";
pub const R601Y_4FC3F0_LOCAL_EA: u32 = 0x005BD110;
pub const R601Y_4FC3F0_HOST_EA: u32 = 0x005BD250;
pub const R601Y_4FC3F0_GATE_EA: u32 = 0x0082650C;
pub const R601Y_4FC3F0_GATE2_EA: u32 = 0x0082650E;
pub const R601Y_4FC3F0_MODE_EA: u32 = 0x0082651C;
pub const R601Y_4FC3F0_CLOCK_EA: u32 = 0x009E6D54;
pub const R601Y_4FC3F0_ABORT_EA: u32 = 0x005C3AD1;
pub const R601Y_4FC3F0_FMT_EA: u32 = 0x0059B9F9;
pub const R601Y_4FC3F0_PACKET_LEN: u32 = 0x33;
pub const R601Y_4FC3F0_RETRY_MS: u32 = 64;

// ---- sub_480700 dump: current menu array and (stale) layout globals -----
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R601y480700Dump {
    pub g_729284: u32,
    pub g_8287c0: u32,
    pub g_726c9c: u32,
    pub g_72b5bc: u32,
    pub g_726cf0: u32,
    pub g_726cf4: u32,
    pub item_ptrs: [u32; 5],
    pub rect_bits: [u32; 4],
}
pub const R601Y_480700_DUMP: [R601y480700Dump; 7] = [
    R601y480700Dump {
        g_729284: 1,
        g_8287c0: 0x8,
        g_726c9c: 0xFF,
        g_72b5bc: 0,
        g_726cf0: 5,
        g_726cf4: 0x72B6A8,
        item_ptrs: [0x5BA775D, 0x5BA777D, 0x5BA7774, 0x5BA7769, 0x5BA7661],
        rect_bits: [0x42FF0000, 0x43610000, 0x43B04000, 0x43CF8000],
    },
    R601y480700Dump {
        g_729284: 1,
        g_8287c0: 0x8,
        g_726c9c: 0xFF,
        g_72b5bc: 0,
        g_726cf0: 5,
        g_726cf4: 0x72B6A8,
        item_ptrs: [0x321775D, 0x321777D, 0x3217774, 0x3217769, 0x3217661],
        rect_bits: [0x42FF0000, 0x43610000, 0x43B04000, 0x43CF8000],
    },
    R601y480700Dump {
        g_729284: 1,
        g_8287c0: 0x8,
        g_726c9c: 0xFF,
        g_72b5bc: 0,
        g_726cf0: 5,
        g_726cf4: 0x72B6A8,
        item_ptrs: [0x32C775D, 0x32C777D, 0x32C7774, 0x32C7769, 0x32C7661],
        rect_bits: [0x42FF0000, 0x43610000, 0x43B04000, 0x43CF8000],
    },
    R601y480700Dump {
        g_729284: 1,
        g_8287c0: 0x8,
        g_726c9c: 0xFF,
        g_72b5bc: 0,
        g_726cf0: 5,
        g_726cf4: 0x72B6A8,
        item_ptrs: [0x323775D, 0x323777D, 0x3237774, 0x3237769, 0x3237661],
        rect_bits: [0x42FF0000, 0x43610000, 0x43B04000, 0x43CF8000],
    },
    R601y480700Dump {
        g_729284: 1,
        g_8287c0: 0x8,
        g_726c9c: 0xFF,
        g_72b5bc: 0,
        g_726cf0: 5,
        g_726cf4: 0x72B6A8,
        item_ptrs: [0x321775D, 0x321777D, 0x3217774, 0x3217769, 0x3217661],
        rect_bits: [0x42FF0000, 0x43610000, 0x43B04000, 0x43CF8000],
    },
    R601y480700Dump {
        g_729284: 0,
        g_8287c0: 0x8,
        g_726c9c: 0xFF,
        g_72b5bc: 1,
        g_726cf0: 5,
        g_726cf4: 0x72B6A8,
        item_ptrs: [0x321775D, 0x321777D, 0x3217774, 0x3217769, 0x3217661],
        rect_bits: [0x42FF0000, 0x43610000, 0x43B04000, 0x43CF8000],
    },
    R601y480700Dump {
        g_729284: 1,
        g_8287c0: 0x8,
        g_726c9c: 0xFF,
        g_72b5bc: 0,
        g_726cf0: 5,
        g_726cf4: 0x72B6A8,
        item_ptrs: [0x319775D, 0x319777D, 0x3197774, 0x3197769, 0x3197661],
        rect_bits: [0x42FF0000, 0x43610000, 0x43B04000, 0x43CF8000],
    },
];
pub const R601Y_480700_ITEMS: [&str; 5] = [
    "Single Race",
    "Hot Pursuit",
    "Knockout",
    "Tournament",
    "Cancel",
];
pub const R601Y_480700_RECT_BITS: [u32; 4] = [0x42FF0000, 0x43610000, 0x43B04000, 0x43CF8000];
pub const R601Y_480700_RECT_F32: [f32; 4] = [127.5, 225.0, 352.5, 415.0];
pub const R601Y_480700_G726CF0_EA: u32 = 0x00726CF0;
pub const R601Y_480700_G726CF4_EA: u32 = 0x00726CF4;
pub const R601Y_480700_G729284_EA: u32 = 0x00729284;
pub const R601Y_480700_G8287C0_EA: u32 = 0x008287C0;
pub const R601Y_480700_G726C9C_EA: u32 = 0x00726C9C;
pub const R601Y_480700_RECT_EA: u32 = 0x00726C50;
pub const R601Y_480700_FIRST_FONT: u32 = 15;
pub const R601Y_480700_FONT_CALL_EA: u32 = 0x0049F4B0;

// ---- sub_49FA40 dump: font mode globals ----------------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R601y49fa40Dump {
    pub g_729284: u32,
    pub g_72b5bc: u32,
    pub g_5c3998: u32,
    pub g_59799d: u32,
    pub g_853a98: u32,
    pub font0: u32,
    pub font15: u32,
    pub font16: u32,
}
pub const R601Y_49FA40_DUMP: [R601y49fa40Dump; 7] = [
    R601y49fa40Dump {
        g_729284: 1,
        g_72b5bc: 0,
        g_5c3998: 0,
        g_59799d: 0x44200000,
        g_853a98: 3840,
        font0: 0x0,
        font15: 0x5B84D0,
        font16: 0x5B84F0,
    },
    R601y49fa40Dump {
        g_729284: 1,
        g_72b5bc: 0,
        g_5c3998: 0,
        g_59799d: 0x44200000,
        g_853a98: 3840,
        font0: 0x0,
        font15: 0x5B84D0,
        font16: 0x5B84F0,
    },
    R601y49fa40Dump {
        g_729284: 1,
        g_72b5bc: 0,
        g_5c3998: 0,
        g_59799d: 0x44200000,
        g_853a98: 3840,
        font0: 0x0,
        font15: 0x5B84D0,
        font16: 0x5B84F0,
    },
    R601y49fa40Dump {
        g_729284: 1,
        g_72b5bc: 0,
        g_5c3998: 0,
        g_59799d: 0x44200000,
        g_853a98: 3840,
        font0: 0x0,
        font15: 0x5B84D0,
        font16: 0x5B84F0,
    },
    R601y49fa40Dump {
        g_729284: 1,
        g_72b5bc: 0,
        g_5c3998: 0,
        g_59799d: 0x44200000,
        g_853a98: 3840,
        font0: 0x0,
        font15: 0x5B84D0,
        font16: 0x5B84F0,
    },
    R601y49fa40Dump {
        g_729284: 0,
        g_72b5bc: 1,
        g_5c3998: 0,
        g_59799d: 0x44200000,
        g_853a98: 640,
        font0: 0x686E4B8,
        font15: 0x5B84D0,
        font16: 0x5B84F0,
    },
    R601y49fa40Dump {
        g_729284: 1,
        g_72b5bc: 0,
        g_5c3998: 0,
        g_59799d: 0x44200000,
        g_853a98: 3840,
        font0: 0x0,
        font15: 0x5B84D0,
        font16: 0x5B84F0,
    },
];
pub const R601Y_49FA40_FONT_TABLE_EA: u32 = 0x005B8490;
pub const R601Y_49FA40_G729284_EA: u32 = 0x00729284;
pub const R601Y_49FA40_G72B5BC_EA: u32 = 0x0072B5BC;
pub const R601Y_49FA40_F59799D_EA: u32 = 0x0059799D;
pub const R601Y_49FA40_I853A98_EA: u32 = 0x00853A98;
pub const R601Y_49FA40_F640: f32 = 640.0;

// ---- sub_56AFAC dump-sourced copy payload --------------------------------
pub const R601Y_56AFAC_SOURCE: [u8; 355] = [
    0x92, 0x51, 0xA9, 0x07, 0x00, 0x00, 0x00, 0x0F, 0x85, 0x04, 0x01, 0x00, 0x00, 0x81, 0xEB, 0x80,
    0x00, 0x00, 0x00, 0x78, 0x7D, 0xDD, 0x02, 0xDD, 0x42, 0x20, 0xDD, 0x42, 0x40, 0xDD, 0x42, 0x60,
    0xD9, 0xCB, 0xDD, 0x42, 0x10, 0xDD, 0x42, 0x08, 0xDD, 0x42, 0x18, 0xD9, 0xCB, 0xDD, 0x18, 0xDD,
    0x58, 0x08, 0xDD, 0x58, 0x10, 0xDD, 0x58, 0x18, 0xD9, 0xC9, 0xDD, 0x42, 0x30, 0xDD, 0x42, 0x28,
    0xDD, 0x42, 0x38, 0xD9, 0xCB, 0xDD, 0x58, 0x20, 0xDD, 0x58, 0x28, 0xDD, 0x58, 0x30, 0xDD, 0x58,
    0x38, 0xDD, 0x42, 0x50, 0xDD, 0x42, 0x48, 0xDD, 0x42, 0x58, 0xD9, 0xCB, 0xDD, 0x58, 0x40, 0xDD,
    0x58, 0x48, 0xDD, 0x58, 0x50, 0xDD, 0x58, 0x58, 0xDD, 0x42, 0x70, 0xDD, 0x42, 0x68, 0xDD, 0x42,
    0x78, 0xD9, 0xCB, 0xDD, 0x58, 0x60, 0xDD, 0x58, 0x68, 0xDD, 0x58, 0x70, 0xDD, 0x58, 0x78, 0x81,
    0xC2, 0x80, 0x00, 0x00, 0x00, 0x05, 0x80, 0x00, 0x00, 0x00, 0x81, 0xEB, 0x80, 0x00, 0x00, 0x00,
    0x79, 0x83, 0x83, 0xC3, 0x60, 0x78, 0x25, 0xDD, 0x02, 0xDD, 0x42, 0x08, 0xD9, 0xC9, 0xDD, 0x18,
    0xDD, 0x58, 0x08, 0xDD, 0x42, 0x10, 0xDD, 0x42, 0x18, 0xD9, 0xC9, 0xDD, 0x58, 0x10, 0xDD, 0x58,
    0x18, 0x83, 0xC2, 0x20, 0x83, 0xC0, 0x20, 0x83, 0xEB, 0x20, 0x79, 0xDB, 0x83, 0xC3, 0x18, 0x78,
    0x0F, 0xDD, 0x02, 0xDD, 0x18, 0x83, 0xC2, 0x08, 0x83, 0xC0, 0x08, 0x83, 0xEB, 0x08, 0x79, 0xF1,
    0x83, 0xC3, 0x08, 0x75, 0x02, 0x59, 0xC3, 0x83, 0xFB, 0x04, 0x72, 0x0D, 0x8B, 0x0A, 0x83, 0xC2,
    0x04, 0x89, 0x08, 0x83, 0xC0, 0x04, 0x83, 0xEB, 0x04, 0x83, 0xFB, 0x02, 0x72, 0x0F, 0x66, 0x8B,
    0x0A, 0x83, 0xC2, 0x02, 0x66, 0x89, 0x08, 0x83, 0xC0, 0x02, 0x83, 0xEB, 0x02, 0x83, 0xFB, 0x01,
    0x72, 0x0D, 0x8A, 0x0A, 0x83, 0xC2, 0x01, 0x88, 0x08, 0x83, 0xC0, 0x01, 0x83, 0xEB, 0x01, 0x59,
    0xC3, 0xA9, 0x01, 0x00, 0x00, 0x00, 0x74, 0x12, 0x83, 0xFB, 0x01, 0x7C, 0x0D, 0x8A, 0x0A, 0x83,
    0xC2, 0x01, 0x88, 0x08, 0x83, 0xC0, 0x01, 0x83, 0xEB, 0x01, 0xA9, 0x02, 0x00, 0x00, 0x00, 0x74,
    0x14, 0x83, 0xFB, 0x02, 0x7C, 0x0F, 0x66, 0x8B, 0x0A, 0x83, 0xC2, 0x02, 0x66, 0x89, 0x08, 0x83,
    0xC0, 0x02, 0x83, 0xEB, 0x02, 0xA9, 0x04, 0x00, 0x00, 0x00, 0x74, 0x12, 0x83, 0xFB, 0x04, 0x7C,
    0x0D, 0x8B, 0x0A, 0x83, 0xC2, 0x04, 0x89, 0x08, 0x83, 0xC0, 0x04, 0x83, 0xEB, 0x04, 0xE9, 0xAA,
    0xFE, 0xFF, 0xFF,
];
pub const R601Y_56AFAC_TAIL: [u8; 355] = [
    0x00, 0x51, 0x56, 0x81, 0xEC, 0x00, 0x19, 0x00, 0x00, 0x89, 0xD6, 0x89, 0xD9, 0x89, 0xE2, 0xFF,
    0x15, 0x38, 0x13, 0xA1, 0x00, 0x89, 0xE0, 0x89, 0xCB, 0x89, 0xF2, 0xFF, 0x15, 0x34, 0x13, 0xA1,
    0x00, 0x81, 0xC4, 0x00, 0x19, 0x00, 0x00, 0x5E, 0x59, 0xC3, 0x8D, 0x80, 0x00, 0x00, 0x00, 0x00,
    0x90, 0x56, 0x57, 0x55, 0x83, 0xEC, 0x40, 0x89, 0xC6, 0x89, 0x54, 0x24, 0x0C, 0x89, 0x5C, 0x24,
    0x24, 0x89, 0xCF, 0x8B, 0x00, 0x83, 0xE0, 0x7F, 0x8A, 0x80, 0xFC, 0x6C, 0x5C, 0x00, 0x0F, 0xB6,
    0x2D, 0x8D, 0x44, 0x5C, 0x00, 0x8B, 0x41, 0x18, 0x8B, 0x59, 0x20, 0x31, 0xD2, 0x89, 0x44, 0x24,
    0x10, 0x89, 0x15, 0x38, 0x13, 0xA1, 0x00, 0x89, 0x54, 0x24, 0x08, 0x85, 0xDB, 0x74, 0x02, 0x89,
    0xDD, 0x83, 0x7C, 0x24, 0x10, 0x00, 0x75, 0x40, 0x8B, 0x06, 0x25, 0xFF, 0x00, 0x00, 0x00, 0x39,
    0xE8, 0x74, 0x35, 0x83, 0x7F, 0x1C, 0x02, 0x0F, 0x84, 0x64, 0x02, 0x00, 0x00, 0xBB, 0x01, 0x00,
    0x00, 0x00, 0x89, 0xEA, 0x89, 0xF0, 0xE8, 0x86, 0x10, 0x00, 0x00, 0x89, 0x44, 0x24, 0x10, 0x85,
    0xC0, 0x0F, 0x84, 0x51, 0x02, 0x00, 0x00, 0x83, 0x7F, 0x1C, 0x02, 0x74, 0x0B, 0xA3, 0x38, 0x13,
    0xA1, 0x00, 0x31, 0xC0, 0x89, 0x44, 0x24, 0x10, 0x8D, 0x4E, 0x10, 0x8B, 0x6E, 0x02, 0x89, 0xF0,
    0x8B, 0x56, 0x04, 0x8B, 0x00, 0x83, 0xE0, 0x7F, 0x8A, 0x80, 0xFC, 0x6C, 0x5C, 0x00, 0x40, 0x24,
    0xFE, 0xC1, 0xFD, 0x10, 0x89, 0xC3, 0x89, 0xE8, 0x0F, 0xAF, 0xC3, 0xC1, 0xF8, 0x03, 0x89, 0x44,
    0x24, 0x04, 0x89, 0xF0, 0x8B, 0x74, 0x24, 0x04, 0xE8, 0x44, 0x1A, 0x01, 0x00, 0x29, 0xF0, 0x8B,
    0x74, 0x24, 0x24, 0x89, 0x44, 0x24, 0x20, 0xA1, 0x80, 0x44, 0x5C, 0x00, 0x29, 0xF0, 0xC1, 0xFA,
    0x10, 0x85, 0xC0, 0x7E, 0x15, 0x8B, 0x74, 0x24, 0x04, 0x0F, 0xAF, 0xF0, 0x01, 0xF1, 0x8B, 0x74,
    0x24, 0x24, 0x01, 0xC6, 0x29, 0xC2, 0x89, 0x74, 0x24, 0x24, 0x8B, 0x44, 0x24, 0x24, 0x8B, 0x35,
    0x88, 0x44, 0x5C, 0x00, 0x01, 0xD0, 0x29, 0xF0, 0x85, 0xC0, 0x7E, 0x02, 0x29, 0xC2, 0x8B, 0x74,
    0x24, 0x0C, 0xA1, 0x7C, 0x44, 0x5C, 0x00, 0x29, 0xF0, 0x85, 0xC0, 0x7E, 0x20, 0x89, 0xC6, 0x0F,
    0xAF, 0xF3, 0xC1, 0xFE, 0x03, 0x89, 0x34, 0x24, 0x01, 0xF1, 0x8B, 0x74, 0x24, 0x0C, 0x29, 0xC5,
    0x01, 0xC6, 0x8B, 0x04, 0x24, 0x89, 0x74, 0x24, 0x0C, 0x01, 0x44, 0x24, 0x20, 0x8B, 0x44, 0x24,
    0x0C, 0x8B, 0x35,
];

// ---- sub_450B50 dump: DB path template, selector +0x50, 0x7C4CDC ---------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R601y450b50Dump {
    pub g_7c4cdc: u32,
    pub g_7c4ce0: u32,
    pub sel0_p50: u32,
    pub sel1_p50: u32,
}
pub const R601Y_450B50_DUMP: [R601y450b50Dump; 7] = [
    R601y450b50Dump {
        g_7c4cdc: 0,
        g_7c4ce0: 1,
        sel0_p50: 1,
        sel1_p50: 0,
    },
    R601y450b50Dump {
        g_7c4cdc: 0,
        g_7c4ce0: 1,
        sel0_p50: 1,
        sel1_p50: 0,
    },
    R601y450b50Dump {
        g_7c4cdc: 0,
        g_7c4ce0: 1,
        sel0_p50: 1,
        sel1_p50: 0,
    },
    R601y450b50Dump {
        g_7c4cdc: 0,
        g_7c4ce0: 1,
        sel0_p50: 1,
        sel1_p50: 0,
    },
    R601y450b50Dump {
        g_7c4cdc: 0,
        g_7c4ce0: 1,
        sel0_p50: 1,
        sel1_p50: 0,
    },
    R601y450b50Dump {
        g_7c4cdc: 0,
        g_7c4ce0: 1,
        sel0_p50: 1,
        sel1_p50: 0,
    },
    R601y450b50Dump {
        g_7c4cdc: 0,
        g_7c4ce0: 1,
        sel0_p50: 1,
        sel1_p50: 0,
    },
];
pub const R601Y_450B50_TMPL: [&str; 7] = [
    "Players", "Car", "Unlocked", "Tiers", "Trophy", "TierDef", "CircDef",
];
pub const R601Y_450B50_PATH: &str = "SaveData\\DB\\Trophy.CDB";
pub const R601Y_450B50_RB: &str = "rb";
pub const R601Y_450B50_CDB: &str = "CDB";
/// The second string at 0x5B06B8, immediately after "CDB\0".  sub_450190
/// resolves its `push offset aDam` operand to this "DAM" (disasm 0x4501BA).
pub const R601Y_450B50_DAM: &str = "DAM";
pub const R601Y_450B50_G7C4CDC_EA: u32 = 0x007C4CDC;
pub const R601Y_450B50_G7C4CE0_EA: u32 = 0x007C4CE0;
pub const R601Y_450B50_SEL0_P50_EA: u32 = 0x007C4B80;
pub const R601Y_450B50_SEL1_P50_EA: u32 = 0x007C4BD4;
pub const R601Y_450B50_RB_EA: u32 = 0x005934C7;
pub const R601Y_450B50_CDB_EA: u32 = 0x005B06B4;
pub const R601Y_450B50_DAM_EA: u32 = 0x005B06B8;
pub const R601Y_450B50_TMPL_EA: u32 = 0x005B07BC;
pub const R601Y_450B50_PATH_EA: u32 = 0x0067BC70;

// ---- Round 649: the 450B50 success branch cannot be reached in any dump ----
/// 60-row Car cache at 0x67BE70 (172 B per row).  Row 0 is
/// `[index = -1, 1, ...]`: `nonempty_rows` counts rows whose first dword
/// is not -1; all seven dumps have zero such rows.
pub const R649_450B50_CACHE_NONEMPTY_ROWS: [u32; 7] = [0; 7];
pub const R649_450B50_CACHE_ROW0: [i32; 2] = [-1, 1];
/// sub_44FEE0 scans the cache only while dword_7C4B80 == dword_67BE74 (1 == 1).
pub const R649_450B50_CACHE_GATE_EQUAL: bool = true;
/// dword_5B0734 = [0x28 (Players), 0xA8 (Car)].  Car.CDB has one 168 B record
/// at FILE._ptr(0x5C45D8); 7/7 same head [8, 1, 0xA8] and same SHA-256.
pub const R649_450B50_CLASS_WIDTH: [u32; 2] = [0x28, 0xA8];
pub const R649_450B50_CAR_RECORD_HEAD: [u32; 3] = [8, 1, 0xA8];
/// sub_450EC0 starts the Car scan at record index 1 (v10 = 1), so 4536F0
/// fseek()s to 168 and fread()s 168 B -> EOF.  4510F0 returns 0 for every
/// tested key, including the only live record's own key (8, 1).
pub const R649_450B50_4510F0_START_INDEX: u32 = 1;
pub const R649_450B50_4510F0_KEYS: [[u32; 2]; 5] = [[1, 0], [8, 1], [0, 0], [8, 0], [1, 1]];
pub const R649_450B50_4510F0_RET: [i32; 7] = [0; 7];
/// Full 450B50 with caller-shaped args on the dumps' own code and memory:
/// (a1=1, a2=0) and (1, 1) return 1 with *a3 = *a5 = 0 (RecordNotFound);
/// (8, 1) returns 0 at 451890 (Players has only record 1, field0 == 1).
pub const R649_450B50_FULL_1_0_RET: [i32; 7] = [1; 7];
pub const R649_450B50_FULL_1_1_RET: [i32; 7] = [1; 7];
pub const R649_450B50_FULL_8_1_RET: [i32; 7] = [0; 7];
/// Nothing the four callers would persist after a 450B50 call is nonzero:
/// columns = [0x66198C nonzero bytes (80 B after 0x442290),
///            0x6619DC nonzero bytes (40 B),
///            0x72B448..0x72B580 nonzero dwords (0x138 B after 0x49CD70),
///            8 racers x (+0xA74, +0x558) nonzero dwords (after 0x4458B0)].
pub const R649_450B50_CALLER_RESIDUE_NONZERO: [[u32; 4]; 7] = [[0; 4]; 7];
/// TEB stack scan for the four post-call return addresses
/// 0x4422FC / 0x445AFC / 0x49CDD3 / 0x4C5860: 0 hits in 304 stacks,
/// 19,695,720 bytes (per-dump thread counts and bytes below).
pub const R649_450B50_STACK_RET_HITS: [u32; 7] = [0; 7];
pub const R649_450B50_TEB_THREADS: [u32; 7] = [42, 39, 40, 38, 38, 53, 54];
pub const R649_450B50_TEB_BYTES: [u32; 7] = [
    2_758_656, 2_515_232, 2_524_416, 2_494_464, 2_494_464, 3_398_948, 3_509_540,
];

// ---- Round 650 (a0): full-body dump-code observed-state oracle for 450B50 --
// 7/7 dumps execute their own 0x00450B50 on their own memory (Unicorn).
// Dump-owned functions all run for real: 451890/4515A0/451570/4516E0/4536F0/
// 44FEE0/44FF70/4510F0/450EC0/450190/450120/4FC9D0.  Only the CRT/file
// boundary (fopen/fseek/ftell/fread/fclose/545990/sprintf/strrchr) is a
// recording stub.  The missing success branch is entered with a scratch
// cache row at 0x67BE70 (Round 647 4510F0 technique) plus a scratch 345 B
// .DAM payload.  Case order: success_7, success_12345, fopen_fail,
// alloc_fail, fread_fail, wrong_key2, live_cache_empty, live_no_players.
pub const R650_450B50_ORACLE_DUMPS: u32 = 7;
pub const R650_450B50_ORACLE_SBUF: u32 = 0x1001_E900;
pub const R650_450B50_ORACLE_DAM_BYTES: u32 = 345;
/// scratch cache row = [cache index 1, record field0 = a1 = 1, field1 = a2].
pub const R650_450B50_ORACLE_CACHE_KEY: [u32; 2] = [1, 7];
pub const R650_450B50_ORACLE_CACHE_KEY_12345: [u32; 2] = [1, 12345];
/// First 8 dwords of the scratch payload (byte i = (7*i+3) & 0xff, 345 B).
pub const R650_450B50_ORACLE_PAYLOAD_FIRST: [u32; 8] = [
    0x1811_0A03,
    0x342D_261F,
    0x5049_423B,
    0x6C65_5E57,
    0x8881_7A73,
    0xA49D_968F,
    0xC0B9_B2AB,
    0xDCD5_CEC7,
];
pub const R650_450B50_ORACLE_RET: [i32; 8] = [1, 1, 1, 0, 0, 1, 1, 0];
pub const R650_450B50_ORACLE_OUT3: [u32; 8] = [0x1001_E900, 0x1001_E900, 0, 0, 0, 0, 0, 0];
pub const R650_450B50_ORACLE_OUT5: [u32; 8] = [345, 345, 0, 0, 0, 0, 0, 0];
pub const R650_450B50_ORACLE_PATHS: [&str; 8] = [
    r"SaveData\DB\0007.DAM",
    r"SaveData\DB\12345.DAM",
    r"SaveData\DB\0007.DAM",
    r"SaveData\DB\0007.DAM",
    r"SaveData\DB\0007.DAM",
    r"SaveData\DB\Trophy.CDB",
    r"SaveData\DB\Trophy.CDB",
    r"SaveData\DB\Trophy.CDB",
];
pub const R650_450B50_ORACLE_LOG_LEN: [usize; 8] = [14, 14, 8, 13, 15, 4, 4, 4];
pub const R650_450B50_ORACLE_SUCCESS_LOG: [&str; 14] = [
    "seek",
    "fread",
    "sprintf",
    "sprintf_out",
    "strrchr",
    "sprintf",
    "sprintf_out",
    "fopen",
    "seek",
    "ftell",
    "seek",
    "alloc545990",
    "fread_dam",
    "fclose",
];
pub const R650_450B50_ORACLE_ALLOC_NAME_PTR: u32 = 0x0059_34CA;
pub const R650_450B50_ORACLE_ALLOC_SIZE: u32 = 345;
pub const R650_450B50_ORACLE_ALLOC_FLAGS: u32 = 0x10;
/// 0x450190 has a single `ret` and its only exit sets eax=1 (0x4501D4
/// `mov eax,1`) - the `450190 == 0` PathFailed arm of the flow model is dead
/// in the retail function body.
pub const R650_450B50_450190_ALWAYS_RETURNS_ONE: bool = true;

// ===========================================================================
// sub_4C3570 @ 0x004C3570 — car-selection entry initialisation (470 B, 4 callers)
// ===========================================================================
//
//   a4 == 0 -> v9 = 0x7C4B30 ("River" block)
//   a4 == 1 -> v9 = 0x7C4B84 (blank block)
//   [a1+0x14] = v9[0x10]; [a1+0x18] = 0; [a1+0x64] = 0;
//   [a1+0x20] = v9[0x18]; [a1+0x24] = v9[0x1C];
//   if (dword_825D6C != 0) {                 // random audio mode
//       [a1+0x14] = sub_473450(&{16});       // dword_68A15C[16]
//       do mode = rand() & 7; while (mode==0 || mode==2 || mode==3);
//       dword_7421A8 = mode;
//       sub_473250([a1+0x14], mode, &a1[0x28..0x2B], ...);  // 4 bytes
//   } else {
//       [a1+0x28..0x2B] = v9[0x20..0x23];    // 4-byte colour word
//   }
//   [a1+0x1C] = 1;
//   [a1+0x2C..0x38] = v9[0x24..0x30];        // 4 dwords
//   strncpy_(a3, v9, 0xB);                   // 11-byte name
//   [a1+0x68] = a2;
//   [a1+0x3C..0x57] = flt_5BA268 (7 dwords, 28 B);
//   if (dword_7C4BEC <= 1 && dword_7C4BF4 != 4 && != 1 && != 2)
//       [a1+0x3C..0x57] = v9[0x34..0x4F];
//   [a1+0x58..0x63] = *sub_4728B0([a1+0x14]);  // sub_4734F0(idx)+940, 3 dwords
//
// Dump: dword_825D6C = 0 in 7/7 -> the deterministic branch; dword_7C4BEC = 0
// and dword_7C4BF4 = 0 in 7/7 -> colours come from cfg+0x34.  The 0x7C4B30 /
// 0x7C4B84 blocks are byte-identical in all seven dumps.  sub_4734F0(10)
// returns the dumped record pointer 0x68A094[10]; its +940 triplet is
// [0x3F7FFFFF, 0x3F210C51, 0x400F0A3D] = f32 [0.99999994, 0.6291, 2.2355].

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R601y4c3570Config {
    /// bytes copied by the 0xB-byte strncpy_ (name field).
    pub name_bytes: [u8; 11],
    /// cfg + 0x10 (a1 + 0x14): record index consumed by sub_4728B0.
    pub field_10: u32,
    /// cfg + 0x18 (a1 + 0x20).
    pub field_18: u32,
    /// cfg + 0x1C (a1 + 0x24).
    pub field_1c: u32,
    /// cfg + 0x20..0x23 (a1 + 0x28..0x2B): 4 colour bytes in deterministic mode.
    pub rgb: [u8; 4],
    /// cfg + 0x24..0x30 (a1 + 0x2C..0x38).
    pub field_24: u32,
    pub field_28: u32,
    pub field_2c: u32,
    pub field_30: u32,
    /// cfg + 0x34..0x4F (a1 + 0x3C..0x57): seven dword colour/scale values.
    pub color7: [u32; 7],
    /// cfg + 0x50 (the selector value handed to sub_450B50 as a1).
    pub field_50: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R601y4c3570State {
    pub off_14: u32,
    pub off_18: u32,
    pub off_1c: u32,
    pub off_20: u32,
    pub off_24: u32,
    pub off_28_rgb: [u8; 4],
    pub off_2c: u32,
    pub off_30: u32,
    pub off_34: u32,
    pub off_38: u32,
    pub name_11: [u8; 11],
    pub off_3c_colors: [u32; 7],
    pub off_58_resource: [u32; 3],
    pub off_64_zero: u32,
    pub off_68_a2: u32,
}

/// Decode the 84-byte selector block from its 21 dumped little-endian dwords.
pub fn r601y_4c3570_config_from_dwords(d: &[u32; 21]) -> R601y4c3570Config {
    let mut b = [0u8; 84];
    for (i, w) in d.iter().enumerate() {
        b[4 * i..4 * i + 4].copy_from_slice(&w.to_le_bytes());
    }
    let mut name_bytes = [0u8; 11];
    name_bytes.copy_from_slice(&b[..11]);
    R601y4c3570Config {
        name_bytes,
        field_10: d[4],
        field_18: d[6],
        field_1c: d[7],
        rgb: [b[32], b[33], b[34], b[35]],
        field_24: d[9],
        field_28: d[10],
        field_2c: d[11],
        field_30: d[12],
        color7: [d[13], d[14], d[15], d[16], d[17], d[18], d[19]],
        field_50: d[20],
    }
}

/// `a4` selects 0x7C4B30 (0) or 0x7C4B84 (1).  Any other value leaves the
/// decompiler's `v9` uninitialised in the retail code, so `None` here.
pub fn r601y_4c3570_select_block(a4: i32) -> Option<usize> {
    match a4 {
        0 => Some(0),
        1 => Some(1),
        _ => None,
    }
}

/// The `rand() & 7` loop rejects 0, 2 and 3.
pub fn r601y_4c3570_mode_allowed(mode: i32) -> bool {
    matches!(mode, 1 | 4 | 5 | 6 | 7)
}

/// `if (dword_7C4BEC <= 1 && dword_7C4BF4 != 4 && != 1 && != 2)`.
pub fn r601y_4c3570_color_override(g_7c4bec: i32, g_7c4bf4: i32) -> bool {
    g_7c4bec <= 1 && !matches!(g_7c4bf4, 1 | 2 | 4)
}

/// The colour block finally stored at a1+0x3C (28 bytes = 7 dwords).
pub fn r601y_4c3570_effective_colors(
    cfg: &R601y4c3570Config,
    default_colors: [u32; 7],
    g_7c4bec: i32,
    g_7c4bf4: i32,
) -> [u32; 7] {
    if r601y_4c3570_color_override(g_7c4bec, g_7c4bf4) {
        cfg.color7
    } else {
        default_colors
    }
}

/// Model of the deterministic (dword_825D6C == 0) path of sub_4C3570.
/// `resource` is the 3-dword block at `sub_4728B0(cfg.field_10)` = record+940.
pub fn r601y_4c3570_build_deterministic(
    cfg: &R601y4c3570Config,
    a2: u32,
    default_colors: [u32; 7],
    g_7c4bec: i32,
    g_7c4bf4: i32,
    resource: [u32; 3],
) -> R601y4c3570State {
    R601y4c3570State {
        off_14: cfg.field_10,
        off_18: 0,
        off_1c: 1,
        off_20: cfg.field_18,
        off_24: cfg.field_1c,
        off_28_rgb: cfg.rgb,
        off_2c: cfg.field_24,
        off_30: cfg.field_28,
        off_34: cfg.field_2c,
        off_38: cfg.field_30,
        name_11: cfg.name_bytes,
        off_3c_colors: r601y_4c3570_effective_colors(cfg, default_colors, g_7c4bec, g_7c4bf4),
        off_58_resource: resource,
        off_64_zero: 0,
        off_68_a2: a2,
    }
}

/// `sub_4734F0(index)` accepts 0..=49 only and returns 0 outside that range or
/// when `dword_68A094[index]` is null; `sub_4728B0` then adds 940.
pub fn r601y_4c3570_resource_triplet(
    index: i32,
    record_ptr: u32,
    record_triplet: [u32; 3],
) -> Option<[u32; 3]> {
    if !(0..=49).contains(&index) || record_ptr == 0 {
        None
    } else {
        Some(record_triplet)
    }
}

// ===========================================================================
// sub_452DA0 @ 0x00452DA0 — stat-table score accumulation (468 B, 4 callers)
// ===========================================================================
//
//   memset(acc = a4, 0, 8 * 8);
//   if (!sub_451120(a1+4, 0, v9)) return 0;
//   if (a2 >= v9[12]) return 0;
//   sub_451150(&v9[a2+13], 0, v7);          // v7[1] mode, v7[3] rows, v7[4] cols
//   if (a1[(a2<<9) + 12] == -1) return 0;
//   if (a3) *a3 = v8;                       // v8 = v7[4]
//   v19 = (a5 == -1) ? v7[3] : a5 + 1;
//   for j in 0..v19, rows[j][0] != -1:
//     for k in 0..=v8, rows[j][k] != -1:
//       if (v7[1] == 2) acc[k].sum += (rows[j][k] == 0)
//       else            acc[k].sum += (i16 at 0x5B87F8)[rows[j][k]]
//       acc[k].column = k
//   return 1;
//
// The `else` instruction is `mov 0x5B87F6(,%edx,2),%edx; sar $0x10,%edx`, i.e.
// sign-extend the i16 at 0x5B87F8 + 2*cell.  The dump holds that i16[8] table
// as [30,25,20,16,12,8,4,0] in all seven images (with the two-byte prefix 0).

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R601y452da0Acc {
    pub sum: i32,
    pub column: i32,
}

/// The exact `mov 0x5B87F6(,%edx,2); sar 0x10` high-word extraction.
pub fn r601y_452da0_high_word(raw: u32) -> i32 {
    (raw as i32) >> 16
}

/// Score contributed by one cell value.
/// `mode == 2` counts `cell == 0`; otherwise the dumped i16 table is indexed
/// by the cell.  `None` means the retail read would leave the 8-entry table.
pub fn r601y_452da0_cell_score(mode: i32, cell: i32, window: &[i16]) -> Option<i32> {
    if mode == 2 {
        return Some(if cell == 0 { 1 } else { 0 });
    }
    if cell < 0 {
        return None;
    }
    window.get(cell as usize).map(|&v| i32::from(v))
}

/// `v19 = (a5 == -1) ? row_count : a5 + 1`.
pub fn r601y_452da0_row_limit(row_count: i32, a5: i32) -> i32 {
    if a5 == -1 {
        row_count
    } else {
        a5 + 1
    }
}

/// The two early guards before the loops (`a2 < record_count` and the first
/// row's first cell is not the -1 sentinel).
pub fn r601y_452da0_guards(a2: i32, record_count: i32, first_cell: i32) -> bool {
    a2 < record_count && first_cell != -1
}

/// The nested accumulation loops.  `rows[j][k]` are the dwords at
/// `row_base + 12 + 4*k` (16 dwords per 64-byte cell row).  Only the first
/// eight columns have an `acc` slot in the retail frame.
pub fn r601y_452da0_accumulate(
    mode: i32,
    rows: &[[i32; 16]],
    row_limit: usize,
    col_count: i32,
    acc: &mut [R601y452da0Acc; 8],
    window: &[i16],
) {
    let kmax = (col_count + 1).max(0) as usize;
    for row in rows.iter().take(row_limit) {
        if row[0] == -1 {
            break;
        }
        for (k, &cell) in row.iter().enumerate().take(kmax.min(16)) {
            if cell == -1 {
                break;
            }
            if k < 8 {
                if let Some(score) = r601y_452da0_cell_score(mode, cell, window) {
                    acc[k].sum += score;
                    acc[k].column = k as i32;
                }
            }
        }
    }
}

// ===========================================================================
// sub_4920F0 @ 0x004920F0 — menu item enable flags + RACENOW/CREDITS/CommPan
// ===========================================================================
//
//   if (dword_729284 == 0) { sub_4EC880(0); sub_4AA110();
//     if ("mmnu" != null) { sub_5388D0(); sub_4EC8E0();
//       if (dword_729290 == 0) { sprintf("%s%s.qfs", sub_4FC9D0(), "mmnu");
//         729290 = sub_54C4A0(); if (729290 == 0) { "%s%sfsh"; ... }
//       } sub_484930(); } }
//   word[a1+26] = 100; word[a1+28] = word[a1+26]; dword_729294 = 0;
//   sub_492020(a1);
//   item = sub_47EE80(a1, "racenow"); if (item) item[8] &= ~0x80;
//   sub_491CB0(a1, 1);
//   if (a1->callback) result = a1->callback();
//   sub_4EBB60(); sub_41FE10(a1->word30 >> 16);
//   item = sub_47EE80(a1, "credits");  if (item && dword_7C4BEC > 1)  item[8] |= 0x01;
//   item = sub_47EE80(a1, "CommPan");  if (item && dword_7C4BEC < 2)  item[8] |= 0x81;
//   item = sub_47EE80(a1, "racenow");  if (item && dword_7C4BF4 == 4) item[8] |= 0x81;
//   sub_491A00(a1); sub_552150(); return result;
//
// Dump: dword_7C4BEC = 0 and dword_7C4BF4 = 0 in all seven dumps, so only the
// `CommPan |= 0x81` arm is live; dword_729294 = 0 everywhere.  In six dumps
// dword_729284 = 1 skips the whole file block; the R594 dialog has 729284 = 0
// and 729290 = 0x321D740 (already loaded) -> the QFS/FSH load is skipped too.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R601y4920f0Flags {
    pub credits_or_1: bool,
    pub commpan_or_81: bool,
    pub racenow2_or_81: bool,
}

pub fn r601y_4920f0_menu_flags(g_7c4bec: i32, g_7c4bf4: i32) -> R601y4920f0Flags {
    R601y4920f0Flags {
        credits_or_1: g_7c4bec > 1,
        commpan_or_81: g_7c4bec < 2,
        racenow2_or_81: g_7c4bf4 == 4,
    }
}

/// Apply the three `orb` masks to an item's flags byte (item+8).
pub fn r601y_4920f0_apply_flags(flags: u8, f: &R601y4920f0Flags) -> u8 {
    let mut out = flags;
    if f.credits_or_1 {
        out |= 0x01;
    }
    if f.commpan_or_81 {
        out |= 0x81;
    }
    if f.racenow2_or_81 {
        out |= 0x81;
    }
    out
}

/// The first `racenow` item does `andb $0x7f, [item+8]`.
pub fn r601y_4920f0_racenow1_clear(flags: u8) -> u8 {
    flags & !0x80
}

/// The software-mode block is entered only when dword_729284 == 0.
pub fn r601y_4920f0_enter_asset_block(g_729284: u32) -> bool {
    g_729284 == 0
}

/// Inside that block the QFS/FSH load is attempted only when 729290 == 0.
pub fn r601y_4920f0_needs_asset_load(g_729290: u32) -> bool {
    g_729290 == 0
}

pub const R601Y_4920F0_WORD_INIT: u16 = 100;

// ===========================================================================
// sub_4FC3F0 @ 0x004FC3F0 — connection handshake / version check (444 B)
// ===========================================================================
//
//   result = 1; prev = dword_9E6D54;
//   if (a4) { a4[0] = 0; a4[0x32] = 0; }
//   v9[0] = 0; strncpy_(&v9[1], 0x5BD110, 0x32);     // local version "4.50"
//   if (word_82650C != 0) {
//       sub_4FB400(a1, v9, 0x33);                    // send version packet
//   } else {
//       while (byte_5BD250 == 0) {
//           sub_54A790(0);
//           if (a2 && a2() != 0) { result = 0; break; }
//           if (byte_5C3AD1 != 0) { result = 0; break; }
//           if (word_82650E != 0) { result = 0; break; }
//           if (a2() != 0 || word_82650E != 0) return 0;
//           if (dword_82651C == 2 && dword_9E6D54 > prev + 64) {
//               sub_4FC340(1); prev = dword_9E6D54;
//           }
//       }
//       if (result && strcmp(&v9[1], 0x5BD250) != 0) {
//           if (a4) { copy local/host; } else { sub_4010E0(...); }
//           result = 0;
//       }
//   }
//   byte_5BD250 = 0;
//   return result;
//
// Dump: word_82650C = 1 in 7/7 -> the send-packet branch, result stays 1 and
// byte_5BD250 is cleared to 0.  5BD110 starts with "4.50\0", 5BD250 is all
// zero, word_82650E = 0, dword_82651C = 0, byte_5C3AD1 = 0 in all seven.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R601y4fc3f0Branch {
    /// word_82650C != 0: `sub_4FB400(a1, &v9, 0x33)` and result stays 1.
    SendVersionPacket,
    /// word_82650C == 0: the polling loop.
    Poll,
}

pub fn r601y_4fc3f0_branch(g_82650c: u16) -> R601y4fc3f0Branch {
    if g_82650c != 0 {
        R601y4fc3f0Branch::SendVersionPacket
    } else {
        R601y4fc3f0Branch::Poll
    }
}

/// `strcmp(local, host) == 0`.
pub fn r601y_4fc3f0_version_equal(local: &[u8], host: &[u8]) -> bool {
    local == host
}

/// `dword_82651C == 2 && (i32)dword_9E6D54 > (i32)prev + 64`.
pub fn r601y_4fc3f0_retry_due(g_82651c: u32, now: u32, prev: u32) -> bool {
    g_82651c == 2 && (now as i32) > (prev as i32).wrapping_add(64)
}

/// The two immediate abort predicates inside the polling loop.
pub fn r601y_4fc3f0_loop_abort(g_5c3ad1: u8, g_82650e: u16) -> bool {
    g_5c3ad1 != 0 || g_82650e != 0
}

/// `if (callback() != 0 || word_82650E != 0) return 0;`
pub fn r601y_4fc3f0_callback_returns_zero(callback_value: i32, g_82650e: u16) -> bool {
    callback_value != 0 || g_82650e != 0
}

// ===========================================================================
// sub_480700 @ 0x00480700 — HUD dialogue box width/placement (399 B)
// ===========================================================================
//
//   v9.left = 0; v9.top = 0; v9.width = 0x280; v9.height = 0x1E0;
//   sub_49F4B0(15); acc = ecx;              // ecx is left at 15 by the callee
//   for (i = 0; i < a1; ++i)
//       if (a2[i] != 0) {
//           acc += (i16)sub_49F240(a2[i], 0) + 15;
//           acc += (dword_729284 != 0) ? 0x30 : 0x3C;
//       }
//   height = 0x3C;
//   if (acc >= 0x280) acc = 0x27F;
//   if (height >= 0x1E0) height = 0x1DF;    // disasm; never fires (60)
//   if (dword_729284 == 0 && acc < 0xBE) acc = 0xBE;
//   top    = 0 + 0x1E0/2 - height/2;        // 210
//   left   = 0 + 0x280/2 - acc/2 + 6;
//   bottom = top + height;                  // 270
//   right  = left + acc;
//   a3[0] = top; a3[1] = left; a3[2] = bottom; a3[3] = right;
//   dword_726C9C = (dword_8287C0 & 1) ? 255 : 0;
//
// Dump: dword_726CF0 = 5, dword_726CF4 = 0x72B6A8 -> five non-null strings
// "Single Race", "Hot Pursuit", "Knockout", "Tournament", "Cancel" in all
// seven dumps.  With dword_729284 = 1 and five visible items the loop adds at
// least 5 * (0 + 15 + 48) = 315 on top of 15, so acc >= 330 (and 390 when
// 729284 = 0).  The dumped layout globals 0x726C50..0x726C5C are
// [127.5, 225.0, 352.5, 415.0]; in sub_4820F0 their span 415-225 = 190 is
// max(rect1 height, acc), so acc <= 190 there.  The layout globals therefore
// predate the current five-item menu (stale), and dword_8287C0 = 8 (bit0=0)
// would now write 0 to 0x726C9C while the dump still holds 0xFF.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R601y480700Layout {
    pub acc: i32,
    pub top: i32,
    pub left: i32,
    pub bottom: i32,
    pub right: i32,
    pub color_726c9c: u32,
}

pub fn r601y_480700_layout(
    item_widths: &[i16],
    visible: &[bool],
    g_729284: u32,
    initial: i32,
    g_8287c0: u32,
) -> R601y480700Layout {
    let mut acc = initial;
    for (i, &w) in item_widths.iter().enumerate() {
        if visible.get(i).copied().unwrap_or(false) {
            acc += i32::from(w) + 15;
            acc += if g_729284 != 0 { 48 } else { 60 };
        }
    }
    if acc >= 640 {
        acc = 639;
    }
    if g_729284 == 0 && acc < 190 {
        acc = 190;
    }
    let top = 210;
    let left = 320 - acc / 2 + 6;
    let bottom = 270;
    let right = left + acc;
    let color_726c9c = if g_8287c0 & 1 != 0 { 255 } else { 0 };
    R601y480700Layout {
        acc,
        top,
        left,
        bottom,
        right,
        color_726c9c,
    }
}

pub const R601Y_480700_SPACING_HW: i32 = 48;
pub const R601Y_480700_SPACING_SW: i32 = 60;
pub const R601Y_480700_INITIAL_ACC: i32 = 15;
pub const R601Y_480700_WIDTH_MAX: i32 = 639;
pub const R601Y_480700_WIDTH_MIN_SW: i32 = 190;
pub const R601Y_480700_HEIGHT: i32 = 60;

// ===========================================================================
// sub_49FA40 @ 0x0049FA40 — text draw + alignment + clipped prefix (367 B)
// ===========================================================================
//
//   sub_49F4B0(a3);                          // font index
//   x = a2;
//   if (a5 == 1 || a5 == 4) x -= (i16)sub_49F240(text, a3);
//   if (a5 == 2 || a5 == 5) x -= (i16)sub_49F240(text, a3) / 2;
//   sub_49DD70(a9); sub_49DB30(a6); sub_49E6D0(text, x, a4);
//   if (a10 != 0) {
//       if (strlen(text) <= a7) {
//           adjust = 7 * (a7 - strlen(text)) + (i16)sub_49F240(text, a3);
//           kerning = 7;
//       } else {
//           copy first a7+1 chars to buf, buf[a7+1] = 0;
//           w1 = (i16)sub_49F240(buf, a3);
//           buf[a7] = 0;
//           adjust = (i16)sub_49F240(buf, a3) - 1;
//           kerning = w1 - adjust; if (kerning < 1) kerning = 7;
//       }
//       sub_537950(x + adjust, a4 + 2, 0x0C, kerning, a9);
//   }
//
// Note: the decompiler prints `return sub_537950(a9)` and omits the four
// register/stack arguments; the disassembly at 0x49FB88..0x49FBA2 sets
// eax = x + adjust, edx = [ebp-0x18]+2 (saved EBX = a4), ecx = 0x0C,
// ebx = kerning, pushes a9.  (Round 641 correction: the Hex-Rays
// print "a7 + 2" is wrong: [ebp+0x18] is the strlen threshold, while
// the border y comes from [ebp-0x18], the saved EBX register arg a4.)
// The glyph width helper sub_49F240 switches on dword_729284: software mode
// uses font object 0x5B8490[16*font], hardware mode calls sub_52F9D0 and
// scales by 640.0f / dword_853A98.  Dump: 729284 = 1 in six dumps with
// 853A98 = 3840, dialog has 729284 = 0, 853A98 = 640, 72B5BC = 1;
// 5B8490[15] = 0x5B84D0, 5B8490[16] = 0x5B84F0, 59799D = 640.0f (0x44200000).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R601y49fa40Adjust {
    /// number of text bytes covered by the width call after clipping.
    pub prefix_len: usize,
    pub adjust: i32,
    pub kerning: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R601y49fa40Border {
    /// first argument of sub_537950 (eax).
    pub x: i32,
    /// second argument (edx) = a4 + 2 (saved EBX).
    pub y: i32,
    /// third argument (ecx) = 0x0C.
    pub w: i32,
    /// fourth argument (ebx) = kerning.
    pub h: i32,
    /// stack argument = a9 surface token.
    pub surface: i32,
    pub prefix_len: usize,
    pub adjust: i32,
    pub kerning: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R601y49fa40Plan {
    pub x_after_align: i32,
    pub border: Option<R601y49fa40Border>,
}

/// `a5` is the alignment mode: 1/4 = subtract full width, 2/5 = subtract half.
pub fn r601y_49fa40_align_x(mode: i32, x: i32, full_width: i32) -> i32 {
    match mode {
        1 | 4 => x - full_width,
        2 | 5 => x - full_width / 2,
        _ => x,
    }
}

/// The `a10 != 0` adjustment/kerning computation.  `text` excludes the NUL
/// terminator (it is the strlen count).  `width_of` is the model of
/// sub_49F240 over a NUL-terminated slice (slice length = strlen).
pub fn r601y_49fa40_adjust<F: Fn(&[u8]) -> i32>(
    text: &[u8],
    a7: usize,
    width_of: &F,
) -> R601y49fa40Adjust {
    if text.len() <= a7 {
        let w = width_of(text);
        R601y49fa40Adjust {
            prefix_len: text.len(),
            adjust: w + 7 * (a7 as i32 - text.len() as i32),
            kerning: 7,
        }
    } else {
        let w1 = width_of(&text[..a7 + 1]);
        let w2 = width_of(&text[..a7]) - 1;
        let d = w1 - w2;
        R601y49fa40Adjust {
            prefix_len: a7 + 1,
            adjust: w2,
            kerning: if d < 1 { 7 } else { d },
        }
    }
}

/// Full model of the draw call: alignment then (when `a10 != 0`) the border
/// call `sub_537950(x + adjust, a4 + 2, 0x0C, kerning, a9)`.
pub fn r601y_49fa40_plan<F: Fn(&[u8]) -> i32>(
    text: &[u8],
    x: i32,
    a4: i32,
    a5: i32,
    a7: usize,
    a10: bool,
    a9_surface: i32,
    width_of: &F,
) -> R601y49fa40Plan {
    let full = width_of(text);
    let x_after_align = r601y_49fa40_align_x(a5, x, full);
    let border = if a10 {
        let adj = r601y_49fa40_adjust(text, a7, width_of);
        Some(R601y49fa40Border {
            x: x_after_align + adj.adjust,
            y: a4 + 2,
            w: 0x0C,
            h: adj.kerning,
            surface: a9_surface,
            prefix_len: adj.prefix_len,
            adjust: adj.adjust,
            kerning: adj.kerning,
        })
    } else {
        None
    };
    R601y49fa40Plan {
        x_after_align,
        border,
    }
}

// ===========================================================================
// sub_56AFAC @ 0x0056AFAC — aligned 128/32/8-byte block copy (355 B)
// ===========================================================================
//
//   xchg eax, edx; push ecx            ; a1=src (edx), a2=dst (eax), a3=len (ebx)
//   test eax, 7; jnz align_prologue
// main:
//   while (len >= 128) { 16 x fldl/fstpl; src += 128; dst += 128; len -= 128; }
//   while (len >= 32)  { 4 x 8-byte moves; ... }
//   while (len >= 8)   { 1 x 8-byte move; ... }
//   if (len >= 4) { u32; len -= 4; }
//   if (len >= 2) { u16; len -= 2; }
//   if (len >= 1) { u8; len -= 1; }
//   return dst;
// align_prologue (dst & 7 != 0):
//   if (dst & 1 && len >= 1) { u8; }
//   if (dst & 2 && len >= 2) { u16; }
//   if (dst & 4 && len >= 4) { u32; }
//   jmp main
//
// The x87 fldl/fstpl pairs are plain 8-byte moves (the decompiler prints them
// as `double`); the routine is a memcpy that returns dst + len.  The tests
// feed it the 355 body bytes and the following 355 bytes observed in the
// dumps (R601Y_56AFAC_SOURCE / _TAIL), every destination alignment 0..8 and
// every length 0..=355.

/// Exact model of the copy loop; `dst_off` is the initial destination byte
/// offset (its low three bits select the alignment prologue).  Returns the
/// final destination offset, i.e. the retail return pointer minus `dst`.
pub fn r601y_56afac_copy(dst: &mut [u8], dst_off: usize, src: &[u8], len: usize) -> usize {
    assert!(dst_off + len <= dst.len(), "dst too small");
    assert!(len <= src.len(), "src too small");
    let mut di = dst_off;
    let mut si = 0usize;
    let mut n = len as isize;
    if di & 7 != 0 {
        if di & 1 != 0 && n >= 1 {
            dst[di] = src[si];
            di += 1;
            si += 1;
            n -= 1;
        }
        if di & 2 != 0 && n >= 2 {
            dst[di..di + 2].copy_from_slice(&src[si..si + 2]);
            di += 2;
            si += 2;
            n -= 2;
        }
        if di & 4 != 0 && n >= 4 {
            dst[di..di + 4].copy_from_slice(&src[si..si + 4]);
            di += 4;
            si += 4;
            n -= 4;
        }
    }
    while n >= 128 {
        dst[di..di + 128].copy_from_slice(&src[si..si + 128]);
        di += 128;
        si += 128;
        n -= 128;
    }
    while n >= 32 {
        dst[di..di + 32].copy_from_slice(&src[si..si + 32]);
        di += 32;
        si += 32;
        n -= 32;
    }
    while n >= 8 {
        dst[di..di + 8].copy_from_slice(&src[si..si + 8]);
        di += 8;
        si += 8;
        n -= 8;
    }
    if n >= 4 {
        dst[di..di + 4].copy_from_slice(&src[si..si + 4]);
        di += 4;
        si += 4;
        n -= 4;
    }
    if n >= 2 {
        dst[di..di + 2].copy_from_slice(&src[si..si + 2]);
        di += 2;
        si += 2;
        n -= 2;
    }
    if n >= 1 {
        dst[di] = src[si];
        di += 1;
        si += 1;
        n -= 1;
    }
    debug_assert_eq!(n, 0);
    debug_assert_eq!(si, len);
    di
}

// ===========================================================================
// sub_450B50 @ 0x00450B50 — load one savedata DB file (345 B, 4 callers)
// ===========================================================================
//
//   *a5 = 0; *a3 = 0; file = 0;
//   if (!sub_451890(a1, &v12)) return 0;
//   if (!sub_4510F0(&a1, &a2, a4, 0)) return 1;
//   if (!sub_450190(a4, 0x67BC70)) return 0;  // 450190 always returns 1
//   file = fopen(0x67BC70, "rb");
//   if (!file) return 1;
//   fseek(file, 0, SEEK_SET); size = ftell(file); fseek(file, 0, SEEK_SET);
//   *a5 = size; *a3 = sub_545990(size, tag);
//   if (*a3 != 0 && fread(*a3, size, 1, file) == 1) { fclose(file); return 1; }
//   if (*a3 != 0) { sub_545B30(*a3); *a3 = 0; }
//   *a5 = 0; if (file) fclose(file); return 0;
//
// sub_450190 builds `"%sDB\\%s.%s"` with off_5B07BC[0]="Players" and
// unk_5B06B4="CDB", then overwrites the part after the last backslash with
// `"%04d.DAM"` using dword [a4+4] (0x4501BA pushes aDam=0x5B06B8, not CDB).
// The dumped 67BC70 = "SaveData\DB\Trophy.CDB" is therefore NOT a 450B50
// output: sub_450220(4) calls sub_450120(4, 0x67BC70) with off_5B07BC[4] =
// "Trophy" and unk_5B06B4="CDB" and leaves that path in the shared 50-byte
// buffer.  450190 would have replaced the basename with "%04d.DAM".
// 5934C7="rb", 5B06B4="CDB", 5B06B8="DAM", off_5B07BC = Players/Car/
// Unlocked/Tiers/Trophy/TierDef/CircDef, 7C4CDC = 0, 7C4CE0 = 1, selector
// +0x50 = 1 (River) / 0.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R601y450b50Outcome {
    /// sub_451890 returned 0 -> return 0.
    NoEntry,
    /// sub_4510F0 returned 0 -> return 1 (no saved record).
    RecordNotFound,
    /// sub_450190 returned 0 -> return 0.  Dead in retail: 0x450190 has one
    /// `ret` whose exit sets eax=1 (Round 650).
    PathFailed,
    /// fopen returned 0 -> return 1.
    OpenFailed,
    /// fread returned 1 -> return 1, *a5 = size, *a3 = allocation.
    Loaded { size: u32 },
    /// allocation failed -> cleanup, return 0.
    AllocFailed,
    /// fread != 1 -> free, *a3 = 0, *a5 = 0, return 0.
    ReadFailed,
}

pub fn r601y_450b50_outcome(
    list_has_entry: bool,
    record_found: bool,
    path_built: bool,
    open_ok: bool,
    alloc_ok: bool,
    read_ok: bool,
    size: u32,
) -> R601y450b50Outcome {
    if !list_has_entry {
        return R601y450b50Outcome::NoEntry;
    }
    if !record_found {
        return R601y450b50Outcome::RecordNotFound;
    }
    if !path_built {
        return R601y450b50Outcome::PathFailed;
    }
    if !open_ok {
        return R601y450b50Outcome::OpenFailed;
    }
    if !alloc_ok {
        return R601y450b50Outcome::AllocFailed;
    }
    if !read_ok {
        return R601y450b50Outcome::ReadFailed;
    }
    R601y450b50Outcome::Loaded { size }
}

/// The return value of sub_450B50 for each outcome.
pub fn r601y_450b50_return_value(o: R601y450b50Outcome) -> i32 {
    match o {
        R601y450b50Outcome::NoEntry
        | R601y450b50Outcome::PathFailed
        | R601y450b50Outcome::AllocFailed
        | R601y450b50Outcome::ReadFailed => 0,
        R601y450b50Outcome::RecordNotFound
        | R601y450b50Outcome::OpenFailed
        | R601y450b50Outcome::Loaded { .. } => 1,
    }
}

/// Final (return value, *a5 size, *a3 != 0) for each outcome.
pub fn r601y_450b50_outputs(o: R601y450b50Outcome) -> (i32, u32, bool) {
    match o {
        R601y450b50Outcome::Loaded { size } => (1, size, true),
        R601y450b50Outcome::RecordNotFound | R601y450b50Outcome::OpenFailed => (1, 0, false),
        _ => (0, 0, false),
    }
}

/// `"%04d.DAM"` written over the filename part after the last backslash
/// (0x4501BA pushes aDam; the previous "%04d.CDB" reading was a model error).
pub fn r601y_450b50_db_filename(id: u32) -> String {
    format!("{:04}.{}", id, R601Y_450B50_DAM)
}

/// Final path after sub_450120(0) and sub_450190: `<base>DB\<id>.DAM`.
pub fn r601y_450b50_db_path(base: &str, id: u32) -> String {
    format!("{}DB\\{}", base, r601y_450b50_db_filename(id))
}

/// The `"%sDB\\%s.%s"` template with an explicit name (index 4 = "Trophy"
/// reproduces the dumped 0x67BC70 buffer with base "SaveData\\").
pub fn r601y_450b50_path_with_name(base: &str, name: &str) -> String {
    format!("{}DB\\{}.{}", base, name, R601Y_450B50_CDB)
}

// ===========================================================================
// tests — every numeric literal below is a dump observation (see
// dump_observations_y.json and verify_dump_numbers_y.py).
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn fnv1a64(bytes: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in bytes {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    #[test]
    fn r601y_code_bodies_pin_sizes_hashes_and_first_bytes() {
        let names = [
            (
                "4C3570",
                R601Y_4C3570_SIZE,
                R601Y_4C3570_FNV1A64,
                &R601Y_4C3570_CODE[..],
            ),
            (
                "452DA0",
                R601Y_452DA0_SIZE,
                R601Y_452DA0_FNV1A64,
                &R601Y_452DA0_CODE[..],
            ),
            (
                "4920F0",
                R601Y_4920F0_SIZE,
                R601Y_4920F0_FNV1A64,
                &R601Y_4920F0_CODE[..],
            ),
            (
                "4FC3F0",
                R601Y_4FC3F0_SIZE,
                R601Y_4FC3F0_FNV1A64,
                &R601Y_4FC3F0_CODE[..],
            ),
            (
                "480700",
                R601Y_480700_SIZE,
                R601Y_480700_FNV1A64,
                &R601Y_480700_CODE[..],
            ),
            (
                "49FA40",
                R601Y_49FA40_SIZE,
                R601Y_49FA40_FNV1A64,
                &R601Y_49FA40_CODE[..],
            ),
            (
                "56AFAC",
                R601Y_56AFAC_SIZE,
                R601Y_56AFAC_FNV1A64,
                &R601Y_56AFAC_CODE[..],
            ),
            (
                "450B50",
                R601Y_450B50_SIZE,
                R601Y_450B50_FNV1A64,
                &R601Y_450B50_CODE[..],
            ),
        ];
        for (name, size, fnv, code) in names {
            assert_eq!(code.len(), size, "{name}");
            assert_eq!(fnv1a64(code), fnv, "{name}");
            // the bytes were read at EA from all seven dumps (ranges sidecar)
            assert!(size >= 345 && size <= 470, "{name} size {size}");
        }
        assert_eq!(R601Y_4C3570_EA, 0x004C_3570);
        assert_eq!(R601Y_452DA0_EA, 0x0045_2DA0);
        assert_eq!(R601Y_4920F0_EA, 0x0049_20F0);
        assert_eq!(R601Y_4FC3F0_EA, 0x004F_C3F0);
        assert_eq!(R601Y_480700_EA, 0x0048_0700);
        assert_eq!(R601Y_49FA40_EA, 0x0049_FA40);
        assert_eq!(R601Y_56AFAC_EA, 0x0056_AFAC);
        assert_eq!(R601Y_450B50_EA, 0x0045_0B50);
        // entry opcodes from the disassembly
        assert_eq!(R601Y_4C3570_CODE[..4], [0x51, 0x56, 0x57, 0x55]);
        assert_eq!(R601Y_452DA0_CODE[..3], [0x57, 0x55, 0x89]);
        assert_eq!(R601Y_4920F0_CODE[..3], [0x52, 0x56, 0x55]);
        assert_eq!(R601Y_4FC3F0_CODE[..3], [0x56, 0x57, 0x55]);
        assert_eq!(R601Y_480700_CODE[..3], [0x51, 0x55, 0x89]);
        assert_eq!(R601Y_49FA40_CODE[..3], [0x56, 0x57, 0x55]);
        assert_eq!(R601Y_56AFAC_CODE[..3], [0x92, 0x51, 0xA9]);
        assert_eq!(R601Y_450B50_CODE[..3], [0x55, 0x89, 0xE5]);
    }

    #[test]
    fn r601y_4c3570_dump_config_blocks_and_deterministic_state() {
        for (i, d) in R601Y_4C3570_DUMP.iter().enumerate() {
            assert_eq!(d.g_825d6c, 0, "dump {i} 825D6C");
            assert_eq!(d.g_7421a8, 0, "dump {i} 7421A8");
            assert_eq!(d.g_7c4bec, 0, "dump {i} 7C4BEC");
            assert_eq!(d.g_7c4bf4, 0, "dump {i} 7C4BF4");
            assert_eq!(d.g_68a15c_16, 10, "dump {i} 68A15C[16]");
            assert_eq!(d.cfg0, R601Y_4C3570_CFG0_DWORDS, "dump {i} cfg0");
            assert_eq!(d.cfg1, R601Y_4C3570_CFG1_DWORDS, "dump {i} cfg1");
            assert_eq!(d.default_colors, R601Y_4C3570_DEFAULT_COLORS);
            assert_eq!(d.res0, R601Y_4C3570_RES0);
            assert_eq!(d.res10, R601Y_4C3570_RES10);
            assert_ne!(d.ptr0, 0);
            assert_ne!(d.ptr10, 0);

            let cfg0 = r601y_4c3570_config_from_dwords(&d.cfg0);
            let cfg1 = r601y_4c3570_config_from_dwords(&d.cfg1);
            assert_eq!(
                cfg0.name_bytes,
                [0x52, 0x69, 0x76, 0x65, 0x72, 0x00, 0x31, 0x00, 0x00, 0x00, 0x00]
            );
            assert_eq!(&cfg0.name_bytes[..6], b"River\0");
            assert_eq!(cfg0.field_10, 0x0A);
            assert_eq!(cfg0.field_18, 1);
            assert_eq!(cfg0.field_1c, 0);
            assert_eq!(cfg0.rgb, [0xC6, 0xCF, 0xD2, 0x80]);
            assert_eq!(cfg0.field_24, 0);
            assert_eq!(cfg0.field_28, 0);
            assert_eq!(cfg0.field_2c, 0);
            assert_eq!(cfg0.field_30, 0);
            assert_eq!(
                cfg0.color7,
                [
                    0x3F80_0000,
                    0,
                    0x3F80_0000,
                    0x3F80_0000,
                    0x3F80_0000,
                    0x3F80_0000,
                    0x3F80_0000
                ]
            );
            assert_eq!(cfg0.field_50, 1);

            assert_eq!(cfg1.name_bytes, [0u8; 11]);
            assert_eq!(cfg1.field_10, 0);
            assert_eq!(cfg1.field_18, 1);
            assert_eq!(cfg1.field_1c, 0);
            assert_eq!(cfg1.rgb, [0xA0, 0x83, 0x00, 0x7F]);
            assert_eq!(cfg1.field_24, 0);
            assert_eq!(cfg1.field_28, 0);
            assert_eq!(cfg1.field_2c, 0);
            assert_eq!(cfg1.field_30, 1);
            assert_eq!(cfg1.field_50, 0);

            let st0 = r601y_4c3570_build_deterministic(
                &cfg0,
                0x1122_3344,
                d.default_colors,
                d.g_7c4bec,
                d.g_7c4bf4,
                d.res10,
            );
            assert_eq!(st0.off_14, 10);
            assert_eq!(st0.off_18, 0);
            assert_eq!(st0.off_1c, 1);
            assert_eq!(st0.off_20, 1);
            assert_eq!(st0.off_24, 0);
            assert_eq!(st0.off_28_rgb, [0xC6, 0xCF, 0xD2, 0x80]);
            assert_eq!(
                (st0.off_2c, st0.off_30, st0.off_34, st0.off_38),
                (0, 0, 0, 0)
            );
            assert_eq!(st0.name_11, cfg0.name_bytes);
            assert_eq!(st0.off_3c_colors, cfg0.color7);
            assert_eq!(st0.off_58_resource, d.res10);
            assert_eq!(st0.off_64_zero, 0);
            assert_eq!(st0.off_68_a2, 0x1122_3344);

            let st1 = r601y_4c3570_build_deterministic(
                &cfg1,
                7,
                d.default_colors,
                d.g_7c4bec,
                d.g_7c4bf4,
                d.res0,
            );
            assert_eq!(st1.off_14, 0);
            assert_eq!((st1.off_20, st1.off_24), (1, 0));
            assert_eq!(st1.off_28_rgb, [0xA0, 0x83, 0x00, 0x7F]);
            assert_eq!(
                (st1.off_2c, st1.off_30, st1.off_34, st1.off_38),
                (0, 0, 0, 1)
            );
            assert_eq!(st1.name_11, [0u8; 11]);
            assert_eq!(st1.off_3c_colors, cfg1.color7);
            assert_eq!(st1.off_58_resource, d.res0);
            assert_eq!(st1.off_68_a2, 7);

            assert_eq!(r601y_4c3570_select_block(0), Some(0));
            assert_eq!(r601y_4c3570_select_block(1), Some(1));
            assert_eq!(r601y_4c3570_select_block(-1), None);
            assert_eq!(r601y_4c3570_select_block(2), None);
            assert_eq!(r601y_4c3570_select_block(i32::MIN), None);
        }
        // f32 view of the two dumped resource triplets (exact bit patterns).
        let f10 = [
            f32::from_bits(R601Y_4C3570_RES10[0]),
            f32::from_bits(R601Y_4C3570_RES10[1]),
            f32::from_bits(R601Y_4C3570_RES10[2]),
        ];
        assert_eq!(f10[0], f32::from_bits(0x3F7F_FFFF));
        assert!((f10[0] - 1.0).abs() < 1e-6);
        assert!((f10[1] - 0.629_095_8).abs() < 1e-5);
        assert!((f10[2] - 2.235).abs() < 1e-5);
        let f0 = f32::from_bits(R601Y_4C3570_RES0[0]);
        assert!((f0 - 0.9).abs() < 1e-6);
    }

    #[test]
    fn r601y_4c3570_color_override_mode_filter_and_resource() {
        // dumped state: 7C4BEC=0 <= 1 and 7C4BF4=0 -> override active
        assert!(r601y_4c3570_color_override(0, 0));
        assert!(r601y_4c3570_color_override(1, 0));
        assert!(r601y_4c3570_color_override(1, 3));
        assert!(r601y_4c3570_color_override(-1, 5));
        assert!(!r601y_4c3570_color_override(2, 0));
        assert!(!r601y_4c3570_color_override(0, 1));
        assert!(!r601y_4c3570_color_override(0, 2));
        assert!(!r601y_4c3570_color_override(0, 4));
        let cfg = r601y_4c3570_config_from_dwords(&R601Y_4C3570_CFG0_DWORDS);
        let def = [0xDEAD_BEEF; 7];
        assert_eq!(r601y_4c3570_effective_colors(&cfg, def, 0, 0), cfg.color7);
        assert_eq!(r601y_4c3570_effective_colors(&cfg, def, 2, 0), def);
        assert_eq!(r601y_4c3570_effective_colors(&cfg, def, 0, 4), def);
        assert_eq!(
            r601y_4c3570_effective_colors(&cfg, R601Y_4C3570_DEFAULT_COLORS, 0, 0),
            R601Y_4C3570_DEFAULT_COLORS
        );
        // 825D6C == 0 in all seven dumps: the random-mode loop is not observed
        let allowed: Vec<i32> = (0..8).filter(|&m| r601y_4c3570_mode_allowed(m)).collect();
        assert_eq!(allowed, vec![1, 4, 5, 6, 7]);
        assert_eq!(R601Y_4C3570_DUMP[0].g_825d6c, 0);
        // resource chain: sub_4734F0(10) -> 0x68A094[10], +940 triplet
        assert_eq!(
            r601y_4c3570_resource_triplet(10, 0x052F_5120, R601Y_4C3570_RES10),
            Some(R601Y_4C3570_RES10)
        );
        assert_eq!(
            r601y_4c3570_resource_triplet(0, 0x052E_F880, R601Y_4C3570_RES0),
            Some(R601Y_4C3570_RES0)
        );
        assert_eq!(
            r601y_4c3570_resource_triplet(-1, 0x052F_5120, R601Y_4C3570_RES10),
            None
        );
        assert_eq!(
            r601y_4c3570_resource_triplet(50, 0x052F_5120, R601Y_4C3570_RES10),
            None
        );
        assert_eq!(
            r601y_4c3570_resource_triplet(10, 0, R601Y_4C3570_RES10),
            None
        );
        assert_eq!(R601Y_4C3570_RESOURCE_OFFSET, 940);
    }

    #[test]
    fn r601y_452da0_dump_score_table_and_row_accumulation() {
        for (i, d) in R601Y_452DA0_DUMP.iter().enumerate() {
            assert_eq!(d.score8, [30, 25, 20, 16, 12, 8, 4, 0], "dump {i}");
            assert_eq!(d.window, R601Y_452DA0_WINDOW, "dump {i}");
            assert_eq!(d.prefix, 0, "dump {i}");
            assert_eq!(d.g_5b0718, [1, 2, 2, 2, 2, 1, 1], "dump {i}");
            // reconstruct the raw dword at 0x5B87F6 + 2*cell and shift it.
            for cell in 0..8usize {
                let low = if cell == 0 {
                    0u32
                } else {
                    d.window[cell - 1] as u16 as u32
                };
                let raw = ((d.window[cell] as u16 as u32) << 16) | low;
                assert_eq!(
                    r601y_452da0_high_word(raw),
                    i32::from(d.window[cell]),
                    "dump {i} cell {cell}"
                );
            }
            for cell in 0..8i32 {
                assert_eq!(
                    r601y_452da0_cell_score(1, cell, &d.window),
                    Some(i32::from(d.score8[cell as usize]))
                );
            }
            assert_eq!(r601y_452da0_cell_score(1, 7, &d.window), Some(0));
            assert_eq!(r601y_452da0_cell_score(1, 8, &d.window), Some(10));
            assert_eq!(r601y_452da0_cell_score(1, 56, &d.window), None);
            assert_eq!(r601y_452da0_cell_score(1, -1, &d.window), None);
        }
        // mode 2: cell == 0 counts one, every other cell counts zero
        assert_eq!(r601y_452da0_cell_score(2, 0, &R601Y_452DA0_WINDOW), Some(1));
        assert_eq!(r601y_452da0_cell_score(2, 1, &R601Y_452DA0_WINDOW), Some(0));
        assert_eq!(
            r601y_452da0_cell_score(2, 99, &R601Y_452DA0_WINDOW),
            Some(0)
        );
        // row-limit rule and guards
        assert_eq!(r601y_452da0_row_limit(5, -1), 5);
        assert_eq!(r601y_452da0_row_limit(5, 0), 1);
        assert_eq!(r601y_452da0_row_limit(5, 2), 3);
        assert!(r601y_452da0_guards(0, 5, 7));
        assert!(!r601y_452da0_guards(5, 5, 7));
        assert!(!r601y_452da0_guards(0, 5, -1));
        // rows of 16 dwords at cell offsets +12; -1 terminates a row/column
        let mut r0 = [-1i32; 16];
        r0[0] = 7;
        r0[1] = 5;
        r0[2] = 0;
        let mut r1 = [-1i32; 16];
        r1[0] = 3;
        r1[1] = 2;
        let rows = [r0, r1];
        let mut acc = [R601y452da0Acc::default(); 8];
        r601y_452da0_accumulate(1, &rows, 2, 4, &mut acc, &R601Y_452DA0_WINDOW);
        assert_eq!(acc[0], R601y452da0Acc { sum: 16, column: 0 });
        assert_eq!(acc[1], R601y452da0Acc { sum: 28, column: 1 });
        assert_eq!(acc[2], R601y452da0Acc { sum: 30, column: 2 });
        for slot in &acc[3..] {
            assert_eq!(*slot, R601y452da0Acc::default());
        }
        // mode 2 on the same rows: only cell == 0 contributes
        let mut acc2 = [R601y452da0Acc::default(); 8];
        r601y_452da0_accumulate(2, &rows, 2, 4, &mut acc2, &R601Y_452DA0_WINDOW);
        assert_eq!(acc2[0], R601y452da0Acc { sum: 0, column: 0 });
        assert_eq!(acc2[1], R601y452da0Acc { sum: 0, column: 1 });
        assert_eq!(acc2[2], R601y452da0Acc { sum: 1, column: 2 });
        // sentinel row stops the outer loop immediately
        let stop = [-1i32; 16];
        let mut acc3 = [R601y452da0Acc::default(); 8];
        r601y_452da0_accumulate(1, &[stop], 1, 4, &mut acc3, &R601Y_452DA0_WINDOW);
        assert_eq!(acc3, [R601y452da0Acc::default(); 8]);
        // a -1 at k=1 stops the inner loop after the k=0 cell is scored
        let mut one_cell = [-1i32; 16];
        one_cell[0] = 1;
        let mut acc4 = [R601y452da0Acc::default(); 8];
        r601y_452da0_accumulate(1, &[one_cell], 1, 4, &mut acc4, &R601Y_452DA0_WINDOW);
        assert_eq!(acc4[0], R601y452da0Acc { sum: 25, column: 0 });
        assert_eq!(acc4[1], R601y452da0Acc::default());
    }

    #[test]
    fn r648_452da0_dump_code_oracle_real_records_and_score_loop() {
        // The seven snapshots hold the same 4096-byte FILE block for the class-3
        // Tiers record (the placed table itself; bytes past the block are the
        // next allocation, not the record).
        assert_eq!(R648_452DA0_TIERS_PTR.len(), 7);
        assert_eq!(R648_452DA0_TIERS_PTR[0], 0x001C_6A70);
        assert_eq!(R648_452DA0_TIERS_PTR[1], 0x001E_6818);
        assert_eq!(R648_452DA0_TIERS_PTR[6], 0x001E_6740);
        assert_eq!(R648_452DA0_TIERS_HEADER, [7, 1, 0x22b0, 0]);
        assert_eq!(R648_452DA0_TIERS_BLOCK_NONZERO_DWORDS, [0, 4, 8]);
        assert_eq!(
            R648_452DA0_TIERS_BLOCK_SHA256,
            "bd1b0e3ac66f6f0197bec83def0004c1640de1d6f850e05799c3926f53bbc76a"
        );
        assert_eq!(R648_452DA0_TIERDEF_BASE[0], 0x001C_29D4);
        assert_eq!(R648_452DA0_TIERDEF_BASE[6], 0x001E_26A4);
        assert_eq!(R648_452DA0_CIRCDEF_BASE[0], 0x001C_1A88);
        assert_eq!(R648_452DA0_CIRCDEF_BASE[6], 0x001E_1758);

        // Dump-code lookup oracle with fseek/fread served from the dump own
        // record arrays.  450EC0 starts at record index 1, so 451120(key=1)
        // misses (ids 2..11 are scanned); 451150(id) starts at CircDef id 2.
        assert_eq!(R648_452DA0_ORACLE_451120_KEYS, [1, 2, 3, 11, 12]);
        assert_eq!(R648_452DA0_ORACLE_451120_RET, [0, 1, 1, 1, 0]);
        assert_eq!(R648_452DA0_ORACLE_451150_IDS, [1, 3, 12, 13]);
        assert_eq!(R648_452DA0_ORACLE_451150_RET, [0, 1, 1, 0]);
        assert_eq!(R648_452DA0_ORACLE_451060_1_1_RET, 0);
        assert_eq!(R648_452DA0_ORACLE_REAL_RECORD_RET, 0);
        assert_eq!(R648_452DA0_ORACLE_REAL_RECORD_OUT_SENTINEL, 0xDEAD_BEEF);

        // Full sub_452DA0 dump-code oracle: 40 (key, a2) rows; 10 positive.
        // The positive runs use a scratch copy of the dumped Tiers record with
        // dword[1] set to the real TierDef id; grid bytes are the dump bytes.
        assert_eq!(R648_452DA0_ORACLE_POSITIVE.len(), 10);
        let zero_rows = [[0i32; 16]; 16];
        for c in R648_452DA0_ORACLE_POSITIVE.iter() {
            let mut acc = [R601y452da0Acc::default(); 8];
            r601y_452da0_accumulate(
                c.mode,
                &zero_rows,
                c.rows as usize,
                c.cols,
                &mut acc,
                &R601Y_452DA0_WINDOW,
            );
            assert_eq!(c.out, c.cols as u32);
            for k in 0..8usize {
                assert_eq!(acc[k].sum, c.sums[k], "key {} a2 {} k {}", c.key, c.a2, k);
                if k <= c.cols as usize {
                    assert_eq!(acc[k].column, k as i32);
                } else {
                    assert_eq!(acc[k].column, 0);
                }
            }
        }
        assert_eq!(R648_452DA0_ORACLE_NEGATIVE.len(), 30);
        assert!(R648_452DA0_ORACLE_NEGATIVE.contains(&(2, 3))); // a2 == TierDef field12
        assert!(R648_452DA0_ORACLE_NEGATIVE.contains(&(5, 2))); // CircDef id 13 missing
        assert!(R648_452DA0_ORACLE_NEGATIVE.contains(&(6, 0))); // CircDef id 16 missing
        assert!(R648_452DA0_ORACLE_NEGATIVE.contains(&(11, 1)));

        // a5 != -1 overrides rows (v19 = a5 + 1) even beyond the declared row
        // count: the dump grid stays zero so every extra row still scores 30.
        for &(a5, want) in R648_452DA0_ORACLE_A5.iter() {
            let mut acc = [R601y452da0Acc::default(); 8];
            r601y_452da0_accumulate(
                0,
                &zero_rows,
                (a5 + 1) as usize,
                7,
                &mut acc,
                &R601Y_452DA0_WINDOW,
            );
            assert_eq!(acc[0].sum, want, "a5 {a5}");
            assert_eq!(acc[7].sum, want);
        }

        // Sentinel / cell-score branches on the dumped grid.
        // first cell -1: early return before writing *a3 (oracle left 0xDEADBEEF).
        assert!(!r601y_452da0_guards(0, 3, -1));
        let mut r = [[0i32; 16]; 16];
        r[1][0] = -1;
        let mut acc = [R601y452da0Acc::default(); 8];
        r601y_452da0_accumulate(0, &r, 4, 7, &mut acc, &R601Y_452DA0_WINDOW);
        assert_eq!(acc[0].sum, 30);
        assert_eq!(acc[7].sum, 30);
        let mut r = [[0i32; 16]; 16];
        r[0][2] = -1;
        let mut acc = [R601y452da0Acc::default(); 8];
        r601y_452da0_accumulate(0, &r, 4, 7, &mut acc, &R601Y_452DA0_WINDOW);
        assert_eq!(acc[0].sum, 120);
        assert_eq!(acc[2].sum, 90);
        let mut r = [[0i32; 16]; 16];
        r[0][..8].copy_from_slice(&[0, 1, 2, 3, 4, 5, 6, 7]);
        let mut acc = [R601y452da0Acc::default(); 8];
        r601y_452da0_accumulate(0, &r, 4, 7, &mut acc, &R601Y_452DA0_WINDOW);
        assert_eq!(
            [
                acc[0].sum, acc[1].sum, acc[2].sum, acc[3].sum, acc[4].sum, acc[5].sum, acc[6].sum,
                acc[7].sum
            ],
            [120, 115, 110, 106, 102, 98, 94, 90]
        );
        // mode 2 (real CircDef id 5, key=2, a2=2): a non-zero cell adds 0 but
        // its column slot is still written (column=1, sum=0).
        let mut r = [[0i32; 16]; 16];
        r[0][1] = 1;
        let mut acc = [R601y452da0Acc::default(); 8];
        r601y_452da0_accumulate(2, &r, 1, 1, &mut acc, &R601Y_452DA0_WINDOW);
        assert_eq!(acc[0].sum, 1);
        assert_eq!(acc[1].sum, 0);
        assert_eq!(acc[1].column, 1);
    }

    #[test]
    fn r601y_4920f0_dump_flags_strings_and_load_gate() {
        assert_eq!(
            R601Y_4920F0_STRINGS,
            ["mmnu", "%s%s.qfs", "%s%sfsh", "racenow", "credits", "CommPan", "racenow"]
        );
        assert_eq!(R601Y_4920F0_STRING_EAS.len(), 7);
        assert_eq!(R601Y_4920F0_WORD_INIT, 100);
        let mut zero_mode = 0usize;
        for (i, d) in R601Y_4920F0_DUMP.iter().enumerate() {
            assert_eq!(d.g_729294, 0, "dump {i} 729294");
            assert_eq!(d.g_7c4bec, 0, "dump {i} 7C4BEC");
            assert_eq!(d.g_7c4bf4, 0, "dump {i} 7C4BF4");
            let flags = r601y_4920f0_menu_flags(d.g_7c4bec, d.g_7c4bf4);
            assert!(!flags.credits_or_1, "dump {i} credits");
            assert!(flags.commpan_or_81, "dump {i} CommPan");
            assert!(!flags.racenow2_or_81, "dump {i} racenow2");
            // the only live arm: CommPan |= 0x81
            assert_eq!(r601y_4920f0_apply_flags(0x00, &flags), 0x81);
            assert_eq!(r601y_4920f0_apply_flags(0x80, &flags), 0x81);
            // credits and racenow2 stay untouched in the dumped state
            assert_eq!(
                r601y_4920f0_apply_flags(
                    0x80,
                    &R601y4920f0Flags {
                        credits_or_1: false,
                        commpan_or_81: false,
                        racenow2_or_81: false,
                    }
                ),
                0x80
            );
            assert_eq!(r601y_4920f0_racenow1_clear(0xFF), 0x7F);
            assert_eq!(r601y_4920f0_racenow1_clear(0x7F), 0x7F);
            assert_eq!(r601y_4920f0_racenow1_clear(0x80), 0x00);
            if d.g_729284 == 0 {
                zero_mode += 1;
                assert!(r601y_4920f0_enter_asset_block(d.g_729284));
                assert_ne!(d.g_729290, 0, "dump {i} software mode already loaded");
                assert!(!r601y_4920f0_needs_asset_load(d.g_729290));
                assert_eq!(d.g_729290, 0x0321_D740);
                assert_eq!(d.g_72b5bc, 1);
            } else {
                assert_eq!(d.g_729284, 1);
                assert!(!r601y_4920f0_enter_asset_block(d.g_729284));
                assert_eq!(d.g_729290, 0);
                assert!(r601y_4920f0_needs_asset_load(d.g_729290));
            }
        }
        assert_eq!(zero_mode, 1);
        let f24 = r601y_4920f0_menu_flags(2, 4);
        assert!(f24.credits_or_1 && !f24.commpan_or_81 && f24.racenow2_or_81);
        assert_eq!(r601y_4920f0_apply_flags(0x00, &f24), 0x81);
        assert_eq!(r601y_4920f0_apply_flags(0x80, &f24), 0x81);
        let f1 = r601y_4920f0_menu_flags(1, 3);
        assert!(!f1.credits_or_1 && f1.commpan_or_81 && !f1.racenow2_or_81);
        let fm = r601y_4920f0_menu_flags(-1, 4);
        assert!(!fm.credits_or_1 && fm.commpan_or_81 && fm.racenow2_or_81);
        assert_eq!(r601y_4920f0_apply_flags(0x7E, &fm), 0xFF);
    }

    #[test]
    fn r601y_4fc3f0_dump_version_gate_and_retry() {
        let mut packet_dumps = 0;
        for (i, d) in R601Y_4FC3F0_DUMP.iter().enumerate() {
            assert_eq!(d.g_82650c, 1, "dump {i} 82650C");
            assert_eq!(d.g_82650e, 0, "dump {i} 82650E");
            assert_eq!(d.g_82651c, 0, "dump {i} 82651C");
            assert_eq!(d.g_5c3ad1, 0, "dump {i} 5C3AD1");
            assert_eq!(d.g_5bd250, 0, "dump {i} 5BD250");
            assert_eq!(&d.local_version[..5], b"4.50\0", "dump {i} local");
            assert_eq!(d.local_version[8], 0x04);
            assert_eq!(d.local_version[10], 0x32);
            assert_eq!(d.host_version, [0u8; 50], "dump {i} host");
            assert_eq!(
                r601y_4fc3f0_branch(d.g_82650c),
                R601y4fc3f0Branch::SendVersionPacket
            );
            packet_dumps += 1;
            assert!(!r601y_4fc3f0_loop_abort(d.g_5c3ad1, d.g_82650e));
            assert!(!r601y_4fc3f0_callback_returns_zero(0, d.g_82650e));
            assert!(r601y_4fc3f0_callback_returns_zero(1, d.g_82650e));
            // retry threshold: strictly greater than prev + 64, only in mode 2
            assert!(!r601y_4fc3f0_retry_due(d.g_82651c, d.g_9e6d54, d.g_9e6d54));
            assert!(!r601y_4fc3f0_retry_due(2, d.g_9e6d54 + 64, d.g_9e6d54));
            assert!(r601y_4fc3f0_retry_due(2, d.g_9e6d54 + 65, d.g_9e6d54));
            assert!(!r601y_4fc3f0_retry_due(0, d.g_9e6d54 + 65, d.g_9e6d54));
            assert!(!r601y_4fc3f0_retry_due(1, d.g_9e6d54 + 65, d.g_9e6d54));
        }
        assert_eq!(packet_dumps, 7);
        assert_eq!(R601Y_4FC3F0_DUMP[0].g_9e6d54, 4066);
        assert_eq!(R601Y_4FC3F0_DUMP[1].g_9e6d54, 3960);
        assert_eq!(R601Y_4FC3F0_DUMP[2].g_9e6d54, 3962);
        assert_eq!(R601Y_4FC3F0_DUMP[3].g_9e6d54, 4527);
        assert_eq!(R601Y_4FC3F0_DUMP[4].g_9e6d54, 4527);
        assert_eq!(R601Y_4FC3F0_DUMP[5].g_9e6d54, 2328);
        assert_eq!(R601Y_4FC3F0_DUMP[6].g_9e6d54, 5712);
        assert_eq!(R601Y_4FC3F0_PACKET_LEN, 0x33);
        assert_eq!(R601Y_4FC3F0_RETRY_MS, 64);
        assert_eq!(R601Y_4FC3F0_VERSION_TEXT, "4.50");
        assert!(r601y_4fc3f0_version_equal(b"4.50", b"4.50"));
        assert!(!r601y_4fc3f0_version_equal(b"4.50", b""));
        assert!(!r601y_4fc3f0_version_equal(b"4.50", b"4.51"));
        assert!(r601y_4fc3f0_version_equal(b"", b""));
        // synthetic poll state: 82650C == 0 enters the loop branch
        assert_eq!(r601y_4fc3f0_branch(0), R601y4fc3f0Branch::Poll);
        assert_eq!(
            r601y_4fc3f0_branch(0xFFFF),
            R601y4fc3f0Branch::SendVersionPacket
        );
        assert!(r601y_4fc3f0_loop_abort(1, 0));
        assert!(r601y_4fc3f0_loop_abort(0, 1));
        assert!(R601Y_4FC3F0_FORMAT.contains("Game Versions Differ"));
        assert!(R601Y_4FC3F0_FORMAT.contains("Local = %s"));
        assert!(R601Y_4FC3F0_FORMAT.contains("Host  = %s"));
    }

    #[test]
    fn r601y_480700_dump_items_spacing_and_stale_layout() {
        assert_eq!(
            R601Y_480700_ITEMS,
            [
                "Single Race",
                "Hot Pursuit",
                "Knockout",
                "Tournament",
                "Cancel"
            ]
        );
        let rect_f32 = [
            f32::from_bits(R601Y_480700_RECT_BITS[0]),
            f32::from_bits(R601Y_480700_RECT_BITS[1]),
            f32::from_bits(R601Y_480700_RECT_BITS[2]),
            f32::from_bits(R601Y_480700_RECT_BITS[3]),
        ];
        assert_eq!(rect_f32, R601Y_480700_RECT_F32);
        assert_eq!(rect_f32, [127.5, 225.0, 352.5, 415.0]);
        let dump_span = rect_f32[3] - rect_f32[1];
        assert_eq!(dump_span, 190.0);
        let mut sw_dumps = 0;
        for (i, d) in R601Y_480700_DUMP.iter().enumerate() {
            assert_eq!(d.g_726cf0, 5, "dump {i} count");
            assert_eq!(d.g_726cf4, 0x0072_B6A8, "dump {i} array ptr");
            assert!(d.item_ptrs.iter().all(|&p| p != 0), "dump {i} item ptrs");
            assert_eq!(d.g_8287c0, 8, "dump {i} 8287C0");
            assert_eq!(d.g_726c9c, 0xFF, "dump {i} 726C9C");
            assert_eq!(d.rect_bits, R601Y_480700_RECT_BITS, "dump {i} rect");
            assert_eq!(d.g_72b5bc, if d.g_729284 == 0 { 1 } else { 0 });
            if d.g_729284 == 0 {
                sw_dumps += 1;
            }
            // with the current five non-null items and zero widths the loop
            // already yields acc = 15 + 5*(15+48) = 330 (hw) or 390 (sw)
            let lay = r601y_480700_layout(&[0i16; 5], &[true; 5], d.g_729284, 15, d.g_8287c0);
            let expected = if d.g_729284 != 0 { 330 } else { 390 };
            assert_eq!(lay.acc, expected, "dump {i}");
            assert_eq!(lay.top, 210);
            assert_eq!(lay.bottom, 270);
            assert_eq!(lay.right - lay.left, expected);
            assert_eq!(lay.color_726c9c, 0);
            // dump's 0x726C9C is 0xFF although 8287C0 bit0 is now 0
            assert_ne!(lay.color_726c9c, d.g_726c9c);
            // and the dumped layout span 190 cannot come from this menu
            assert!(lay.acc as f32 > dump_span);
        }
        assert_eq!(sw_dumps, 1);
        assert_eq!(
            r601y_480700_layout(&[], &[], 1, 15, 8),
            R601y480700Layout {
                acc: 15,
                top: 210,
                left: 319,
                bottom: 270,
                right: 334,
                color_726c9c: 0,
            }
        );
        assert_eq!(
            r601y_480700_layout(&[], &[], 0, 15, 8),
            R601y480700Layout {
                acc: 190,
                top: 210,
                left: 231,
                bottom: 270,
                right: 421,
                color_726c9c: 0,
            }
        );
        let wide = r601y_480700_layout(&[100i16; 5], &[true; 5], 1, 15, 8);
        assert_eq!(wide.acc, 639);
        assert_eq!((wide.left, wide.right), (7, 646));
        assert_eq!(wide.top, 210);
        assert_eq!(wide.bottom, 270);
        // the height clamp in the disassembly is dead for the constant 60
        assert_eq!(R601Y_480700_HEIGHT, 60);
        assert!(R601Y_480700_HEIGHT < 480);
        // clamping boundaries
        let at639 = r601y_480700_layout(&[561i16], &[true], 1, 15, 8);
        assert_eq!(at639.acc, 639);
        let at638 = r601y_480700_layout(&[560i16], &[true], 1, 15, 8);
        assert_eq!(at638.acc, 638);
        let over = r601y_480700_layout(&[600i16], &[true], 1, 15, 8);
        assert_eq!(over.acc, 639);
        // visibility mask: hidden items do not contribute
        let masked = r601y_480700_layout(&[100, 100, 100], &[true, false, true], 1, 15, 8);
        assert_eq!(masked.acc, 15 + 2 * (100 + 15 + 48));
        // 0x8287C0 bit0 selects 255 vs 0
        assert_eq!(r601y_480700_layout(&[], &[], 1, 15, 0x9).color_726c9c, 255);
        assert_eq!(r601y_480700_layout(&[], &[], 1, 15, 0x8).color_726c9c, 0);
        assert_eq!(
            r601y_480700_layout(&[], &[], 1, 15, 0xFFFF_FFFF).color_726c9c,
            255
        );
        assert_eq!(r601y_480700_layout(&[], &[], 1, 15, 0).color_726c9c, 0);
        assert_eq!(R601Y_480700_SPACING_HW, 48);
        assert_eq!(R601Y_480700_SPACING_SW, 60);
        assert_eq!(R601Y_480700_INITIAL_ACC, 15);
        assert_eq!(R601Y_480700_WIDTH_MAX, 639);
        assert_eq!(R601Y_480700_WIDTH_MIN_SW, 190);
        assert_eq!(R601Y_480700_FIRST_FONT, 15);
    }

    #[test]
    fn r601y_49fa40_dump_font_mode_and_truncation_math() {
        let mut sw_dumps = 0;
        for (i, d) in R601Y_49FA40_DUMP.iter().enumerate() {
            assert!(d.g_729284 <= 1, "dump {i} 729284");
            assert_eq!(d.g_5c3998, 0, "dump {i} 5C3998");
            assert_eq!(d.g_59799d, 0x4420_0000, "dump {i} 59799D");
            assert_eq!(f32::from_bits(d.g_59799d), 640.0);
            assert_eq!(d.font15, 0x005B_84D0, "dump {i} font15");
            assert_eq!(d.font16, 0x005B_84F0, "dump {i} font16");
            if d.g_729284 == 0 {
                sw_dumps += 1;
                assert_eq!(d.g_853a98, 640, "dump {i} 853A98 software");
                assert_ne!(d.font0, 0, "dump {i} font0 software");
                assert_eq!(d.g_72b5bc, 1);
            } else {
                assert_eq!(d.g_853a98, 3840, "dump {i} 853A98 hardware");
                assert_eq!(d.font0, 0, "dump {i} font0 hardware");
                assert_eq!(d.g_72b5bc, 0);
            }
        }
        assert_eq!(sw_dumps, 1);
        assert_eq!(R601Y_49FA40_DUMP[5].g_853a98, 640);
        assert_eq!(R601Y_49FA40_DUMP[0].g_853a98, 3840);
        assert_eq!(R601Y_49FA40_DUMP[5].font0, 0x0686_E4B8);
        assert_eq!(R601Y_49FA40_F640, 640.0);

        // geometry with a 7-px-per-byte width model (not a dump claim: the
        // glyph width helper is an external dependency of this function)
        let w7 = |s: &[u8]| s.len() as i32 * 7;
        let text = R601Y_480700_ITEMS[0].as_bytes(); // "Single Race", 11 bytes
        assert_eq!(text.len(), 11);
        // clipped prefix: a7 = 8 -> first 9 chars measured, adjust = width(8)-1
        let p = r601y_49fa40_plan(text, 100, 8, 0, 8, true, 0x00AB_C0DE, &w7);
        assert_eq!(p.x_after_align, 100);
        let b = p.border.unwrap();
        assert_eq!(b.prefix_len, 9);
        assert_eq!(b.adjust, 55); // 8*7 - 1
        assert_eq!(b.kerning, 8); // 9*7 - 55
        assert_eq!(b.x, 155);
        assert_eq!(b.y, 10);
        assert_eq!(b.w, 0x0C);
        assert_eq!(b.h, 8);
        assert_eq!(b.surface, 0x00AB_C0DE);
        // non-clipped: "Cancel" (6 bytes) with a7 = 8
        let p2 = r601y_49fa40_plan(b"Cancel", 100, 8, 2, 8, true, 7, &w7);
        assert_eq!(p2.x_after_align, 79); // 100 - 42/2
        let b2 = p2.border.unwrap();
        assert_eq!(b2.prefix_len, 6);
        assert_eq!(b2.adjust, 56); // 42 + 7*(8-6)
        assert_eq!(b2.kerning, 7);
        assert_eq!(b2.x, 135);
        assert_eq!(b2.y, 10);
        assert_eq!(b2.h, 7);
        // alignment modes 1/4 full width, 2/5 half width, others untouched
        assert_eq!(r601y_49fa40_align_x(1, 100, 42), 58);
        assert_eq!(r601y_49fa40_align_x(4, 100, 42), 58);
        assert_eq!(r601y_49fa40_align_x(2, 100, 42), 79);
        assert_eq!(r601y_49fa40_align_x(5, 100, 42), 79);
        assert_eq!(r601y_49fa40_align_x(0, 100, 42), 100);
        assert_eq!(r601y_49fa40_align_x(3, 100, 42), 100);
        // odd width: C division truncates toward zero
        assert_eq!(r601y_49fa40_align_x(2, 100, 7), 97);
        assert_eq!(r601y_49fa40_align_x(5, 100, -7), 103);
        // a10 == 0: only the text draw, no border call
        let p3 = r601y_49fa40_plan(b"Cancel", 100, 8, 1, 8, false, 0, &w7);
        assert_eq!(p3.x_after_align, 58);
        assert_eq!(p3.border, None);
        // len == a7 is the non-clipped branch (adjust = width + 0)
        let p4 = r601y_49fa40_plan(b"Cancel", 0, 8, 0, 6, true, 0, &w7);
        let b4 = p4.border.unwrap();
        assert_eq!(b4.adjust, 42);
        assert_eq!(b4.kerning, 7);
        assert_eq!(b4.prefix_len, 6);
        // kerning fallback: w1 - w2 < 1 -> 7
        let w_fallback = |s: &[u8]| if s.len() <= 8 { 100 } else { 10 };
        let a = r601y_49fa40_adjust(text, 8, &w_fallback);
        assert_eq!(a.adjust, 99);
        assert_eq!(a.kerning, 7);
        // w1 - w2 == 1 is kept as 1 (only < 1 falls back to 7)
        let w_const = |_s: &[u8]| 10;
        let a2 = r601y_49fa40_adjust(text, 8, &w_const);
        assert_eq!(a2.adjust, 9);
        assert_eq!(a2.kerning, 1);
        // w1 - w2 == 0 also falls back to 7
        let w_zero = |s: &[u8]| if s.len() == 9 { 9 } else { 10 };
        let a3 = r601y_49fa40_adjust(text, 8, &w_zero);
        assert_eq!(a3.adjust, 9);
        assert_eq!(a3.kerning, 7);
        // a7 = 0 clips to one byte: adjust = width("") - 1 = -1, kerning = 8
        let a4 = r601y_49fa40_adjust(b"X", 0, &w7);
        assert_eq!(a4.prefix_len, 1);
        assert_eq!(a4.adjust, -1);
        assert_eq!(a4.kerning, 8);
    }

    #[test]
    fn r601y_56afac_dump_bytes_all_alignments_and_lengths() {
        assert_eq!(R601Y_56AFAC_SIZE, 355);
        assert_eq!(R601Y_56AFAC_SOURCE.len(), 355);
        assert_eq!(R601Y_56AFAC_TAIL.len(), 355);
        assert_ne!(R601Y_56AFAC_SOURCE, R601Y_56AFAC_TAIL);
        assert_eq!(R601Y_56AFAC_SOURCE[..3], [0x92, 0x51, 0xA9]);
        for off in 0..8usize {
            for len in 0..=355usize {
                let mut dst = [0u8; 400];
                let end = r601y_56afac_copy(&mut dst, off, &R601Y_56AFAC_SOURCE, len);
                assert_eq!(end, off + len, "off {off} len {len}");
                assert_eq!(&dst[off..off + len], &R601Y_56AFAC_SOURCE[..len]);
                assert!(dst[..off].iter().all(|&b| b == 0));
                assert!(dst[off + len..].iter().all(|&b| b == 0));
            }
            // second dump-observed 355-byte span
            let mut dst = [0u8; 400];
            let end = r601y_56afac_copy(&mut dst, off, &R601Y_56AFAC_TAIL, 355);
            assert_eq!(end, off + 355);
            assert_eq!(&dst[off..off + 355], &R601Y_56AFAC_TAIL[..]);
        }
        // longer source (the 470-byte sub_4C3570 body) across block boundaries
        for off in 0..8usize {
            for len in [
                0usize, 1, 7, 8, 31, 32, 33, 63, 64, 65, 127, 128, 129, 255, 355, 470,
            ] {
                let mut dst = [0u8; 520];
                let end = r601y_56afac_copy(&mut dst, off, &R601Y_4C3570_CODE, len);
                assert_eq!(end, off + len);
                assert_eq!(&dst[off..off + len], &R601Y_4C3570_CODE[..len]);
            }
        }
        // overlapping-free model: 1024-byte payload assembled from dump bytes
        let mut big = Vec::with_capacity(1024);
        for _ in 0..2 {
            big.extend_from_slice(&R601Y_56AFAC_SOURCE);
            big.extend_from_slice(&R601Y_56AFAC_TAIL);
        }
        big.truncate(1024);
        for off in 0..8usize {
            for len in [128usize, 129, 255, 256, 383, 384, 512, 700, 1024] {
                let mut dst = vec![0u8; off + len];
                let end = r601y_56afac_copy(&mut dst, off, &big, len);
                assert_eq!(end, off + len);
                assert_eq!(&dst[off..], &big[..len]);
            }
        }
    }

    #[test]
    fn r601y_450b50_dump_db_path_and_outcome_flow() {
        assert_eq!(R601Y_450B50_RB, "rb");
        assert_eq!(R601Y_450B50_CDB, "CDB");
        assert_eq!(R601Y_450B50_DAM, "DAM");
        assert_eq!(
            R601Y_450B50_TMPL,
            ["Players", "Car", "Unlocked", "Tiers", "Trophy", "TierDef", "CircDef"]
        );
        assert_eq!(R601Y_450B50_PATH, "SaveData\\DB\\Trophy.CDB");
        for (i, d) in R601Y_450B50_DUMP.iter().enumerate() {
            assert_eq!(d.g_7c4cdc, 0, "dump {i} 7C4CDC");
            assert_eq!(d.g_7c4ce0, 1, "dump {i} 7C4CE0");
            assert_eq!(d.sel0_p50, 1, "dump {i} sel0 +0x50");
            assert_eq!(d.sel1_p50, 0, "dump {i} sel1 +0x50");
        }
        assert_eq!(
            r601y_450b50_path_with_name("SaveData\\", "Trophy"),
            R601Y_450B50_PATH
        );
        assert_eq!(r601y_450b50_db_filename(7), "0007.DAM");
        assert_eq!(r601y_450b50_db_filename(0), "0000.DAM");
        assert_eq!(r601y_450b50_db_filename(12345), "12345.DAM");
        assert_eq!(
            r601y_450b50_db_path("SaveData\\", 7),
            "SaveData\\DB\\0007.DAM"
        );
        assert_eq!(
            r601y_450b50_db_path("E:\\NFS4\\SaveData\\", 0),
            "E:\\NFS4\\SaveData\\DB\\0000.DAM"
        );
        let o = r601y_450b50_outcome(true, true, true, true, true, true, 0x1234);
        assert_eq!(o, R601y450b50Outcome::Loaded { size: 0x1234 });
        assert_eq!(r601y_450b50_return_value(o), 1);
        assert_eq!(r601y_450b50_outputs(o), (1, 0x1234, true));
        let cases = [
            (
                r601y_450b50_outcome(false, true, true, true, true, true, 0x1234),
                0,
                (0, 0, false),
            ),
            (
                r601y_450b50_outcome(true, false, true, true, true, true, 0x1234),
                1,
                (1, 0, false),
            ),
            (
                r601y_450b50_outcome(true, true, false, true, true, true, 0x1234),
                0,
                (0, 0, false),
            ),
            (
                r601y_450b50_outcome(true, true, true, false, true, true, 0x1234),
                1,
                (1, 0, false),
            ),
            (
                r601y_450b50_outcome(true, true, true, true, false, true, 0x1234),
                0,
                (0, 0, false),
            ),
            (
                r601y_450b50_outcome(true, true, true, true, true, false, 0x1234),
                0,
                (0, 0, false),
            ),
        ];
        for (outcome, ret, outputs) in cases {
            assert_eq!(r601y_450b50_return_value(outcome), ret);
            assert_eq!(r601y_450b50_outputs(outcome), outputs);
        }
        // early exits also leave *a3 = *a5 = 0
        assert_eq!(
            r601y_450b50_outcome(true, false, false, false, false, false, 9),
            R601y450b50Outcome::RecordNotFound
        );
        assert_eq!(
            r601y_450b50_outcome(false, false, false, false, false, false, 9),
            R601y450b50Outcome::NoEntry
        );
    }

    /// Round 647 group 2: the 0x4501BA operand is `aDam` at 0x5B06B8
    /// ("DAM"), directly after "CDB" at 0x5B06B4, so sub_450190's
    /// filename rewrite is "%04d.DAM" and cannot produce the dumped
    /// 0x67BC70 = "SaveData\DB\Trophy.CDB".  That dumped path is the
    /// output of sub_450220(4) -> sub_450120(4, 0x67BC70) (off_5B07BC[4]
    /// = "Trophy", 0x5B06B4="CDB").  Keeping this test locks the fix.
    #[test]
    fn r647_y2_450b50_450190_uses_dam_suffix_not_dump_cdb_path() {
        assert_eq!(R601Y_450B50_DAM, "DAM");
        assert_eq!(R601Y_450B50_DAM_EA, 0x005B_06B8);
        assert_eq!(R601Y_450B50_DAM_EA, R601Y_450B50_CDB_EA + 4);
        assert_eq!(R601Y_450B50_PATH, "SaveData\\DB\\Trophy.CDB");
        assert!(!R601Y_450B50_PATH.ends_with(".DAM"));
        // 450220(4)'s sub_450120(4) output is the dumped path (name form).
        assert_eq!(R601Y_450B50_TMPL[4], "Trophy");
        assert_eq!(
            r601y_450b50_path_with_name("SaveData\\", R601Y_450B50_TMPL[4]),
            R601Y_450B50_PATH
        );
        // sub_450190 always rewrites the basename to "%04d.DAM".
        assert_eq!(
            r601y_450b50_db_path("SaveData\\", 4),
            "SaveData\\DB\\0004.DAM"
        );
        assert_ne!(r601y_450b50_db_path("SaveData\\", 4), R601Y_450B50_PATH);
        for id in [0u32, 4, 7, 12345] {
            let p = r601y_450b50_db_path("SaveData\\", id);
            assert!(p.ends_with(".DAM"), "{p}");
            assert!(!p.ends_with(".CDB"), "{p}");
        }
    }

    /// Round 649 group a5: the 450B50 success branch is not just missing from
    /// the snapshots - it is unreachable with the live state.  All numbers are
    /// from docs/data/round649_a5_probe.json (dump_align_kit + Unicorn, 7/7).
    #[test]
    fn r649_a5_450b50_live_state_cannot_reach_success_branch() {
        // 60-row cache: row0 = [index -1, 1, ...], every row empty.
        assert_eq!(R649_450B50_CACHE_NONEMPTY_ROWS, [0; 7]);
        assert_eq!(R649_450B50_CACHE_ROW0, [-1, 1]);
        assert!(R649_450B50_CACHE_GATE_EQUAL);
        for d in R601Y_450B50_DUMP {
            assert_eq!(d.sel0_p50, R649_450B50_CACHE_ROW0[1] as u32);
        }
        // Car.CDB: one 168 B record only, head [8, 1, 0xa8, ...].
        assert_eq!(R649_450B50_CLASS_WIDTH, [0x28, 0xA8]);
        assert_eq!(R649_450B50_CAR_RECORD_HEAD, [8, 1, 0xA8]);
        // sub_450EC0 starts the record scan at index 1 -> fseek(168) -> EOF.
        assert_eq!(R649_450B50_4510F0_START_INDEX, 1);
        assert_eq!(
            R649_450B50_4510F0_KEYS,
            [[1, 0], [8, 1], [0, 0], [8, 0], [1, 1]]
        );
        assert_eq!(R649_450B50_4510F0_RET, [0; 7]);
        // Full dump-code 450B50: both live selector values stall at 4510F0.
        assert_eq!(R649_450B50_FULL_1_0_RET, [1; 7]);
        assert_eq!(R649_450B50_FULL_1_1_RET, [1; 7]);
        assert_eq!(R649_450B50_FULL_8_1_RET, [0; 7]);
        let live = r601y_450b50_outcome(true, false, false, false, false, false, 0);
        assert_eq!(live, R601y450b50Outcome::RecordNotFound);
        assert_eq!(r601y_450b50_return_value(live), 1);
        assert_eq!(r601y_450b50_outputs(live), (1, 0, false));
        // The four callers' persistent outputs are zero in 7/7 dumps.
        for row in R649_450B50_CALLER_RESIDUE_NONZERO {
            assert_eq!(row, [0; 4]);
        }
        // 304 TEB stacks (19,695,720 B) contain none of the four return PCs.
        assert_eq!(R649_450B50_STACK_RET_HITS, [0; 7]);
        assert_eq!(R649_450B50_TEB_THREADS.iter().sum::<u32>(), 304);
        assert_eq!(R649_450B50_TEB_BYTES.iter().sum::<u32>(), 19_695_720);
    }

    /// Round 650 group a0: full-body dump-code observed-state oracle for
    /// sub_450B50.  7/7 dumps ran their own 0x00450B50 with the dump's own
    /// 451890/4510F0/450190 chain; only CRT/file boundaries were stubs.
    /// Live state ends in RecordNotFound; a scratch cache row (Round 647
    /// technique) plus a scratch 345 B .DAM payload closes the success branch.
    #[test]
    fn r650_a0_450b50_full_body_dump_code_oracle_success_and_failure_branches() {
        use R601y450b50Outcome::*;
        assert_eq!(R650_450B50_ORACLE_DUMPS, 7);
        assert_eq!(R650_450B50_ORACLE_SBUF, R650_450B50_ORACLE_OUT3[0]);
        assert_eq!(R650_450B50_ORACLE_OUT3[1], R650_450B50_ORACLE_SBUF);
        assert_eq!(R650_450B50_ORACLE_DAM_BYTES, R650_450B50_ORACLE_OUT5[0]);
        assert_eq!(R650_450B50_ORACLE_OUT5[1], 345);
        assert_eq!(R650_450B50_ORACLE_CACHE_KEY, [1, 7]);
        assert_eq!(R650_450B50_ORACLE_CACHE_KEY_12345, [1, 12345]);
        assert_eq!(R650_450B50_ORACLE_LOG_LEN, [14, 14, 8, 13, 15, 4, 4, 4]);
        assert_eq!(R650_450B50_ORACLE_PAYLOAD_FIRST[0], 0x1811_0A03);
        assert_eq!(R650_450B50_ORACLE_PAYLOAD_FIRST[7], 0xDCD5_CEC7);
        for i in 0..8 {
            for j in 0..4 {
                let want = ((7 * (4 * i + j) + 3) & 0xFF) as u8;
                let got = (R650_450B50_ORACLE_PAYLOAD_FIRST[i] >> (8 * j)) as u8;
                assert_eq!(got, want, "payload dword {i} byte {j}");
            }
        }
        assert_eq!(R650_450B50_ORACLE_SUCCESS_LOG.len(), 14);
        assert_eq!(R650_450B50_ORACLE_SUCCESS_LOG[7], "fopen");
        assert_eq!(R650_450B50_ORACLE_SUCCESS_LOG[11], "alloc545990");
        assert_eq!(R650_450B50_ORACLE_SUCCESS_LOG[12], "fread_dam");
        assert_eq!(R650_450B50_ORACLE_SUCCESS_LOG[13], "fclose");
        // 450190's real %04d.DAM output for the two scratch ids, and the live
        // 0x67BC70 buffer left at Trophy.CDB by sub_450220(4).
        assert_eq!(
            R650_450B50_ORACLE_PATHS[0],
            r601y_450b50_db_path("SaveData\\", 7)
        );
        assert_eq!(R650_450B50_ORACLE_PATHS[0], "SaveData\\DB\\0007.DAM");
        assert_eq!(
            R650_450B50_ORACLE_PATHS[1],
            r601y_450b50_db_path("SaveData\\", 12345)
        );
        assert_eq!(R650_450B50_ORACLE_PATHS[1], "SaveData\\DB\\12345.DAM");
        for i in 5..8 {
            assert_eq!(R650_450B50_ORACLE_PATHS[i], R601Y_450B50_PATH);
        }
        // The eight oracle cases map one-to-one onto the flow model's
        // return/output pairs for the same branch conditions.
        let cases = [
            Loaded { size: 345 },
            Loaded { size: 345 },
            OpenFailed,
            AllocFailed,
            ReadFailed,
            RecordNotFound,
            RecordNotFound,
            NoEntry,
        ];
        for i in 0..8 {
            let (ret, size, nz) = r601y_450b50_outputs(cases[i]);
            assert_eq!(ret, R650_450B50_ORACLE_RET[i], "ret case {i}");
            assert_eq!(size, R650_450B50_ORACLE_OUT5[i], "out5 case {i}");
            assert_eq!(
                u32::from(nz),
                u32::from(R650_450B50_ORACLE_OUT3[i] != 0),
                "out3 case {i}"
            );
            assert_eq!(
                r601y_450b50_return_value(cases[i]),
                R650_450B50_ORACLE_RET[i]
            );
        }
        assert_eq!(r601y_450b50_outputs(Loaded { size: 345 }), (1, 345, true));
        assert_eq!(r601y_450b50_outputs(RecordNotFound), (1, 0, false));
        assert_eq!(r601y_450b50_outputs(NoEntry), (0, 0, false));
        assert_eq!(R650_450B50_ORACLE_ALLOC_NAME_PTR, 0x0059_34CA);
        assert_eq!(R650_450B50_ORACLE_ALLOC_SIZE, 345);
        assert_eq!(R650_450B50_ORACLE_ALLOC_FLAGS, 0x10);
        assert!(R650_450B50_450190_ALWAYS_RETURNS_ONE);
    }

    // ---- Round 641 observed-state oracle (build/recon/round641/s5_oracle.py) ----
    #[test]
    fn r641_s5_480700_dump_code_oracle_widths_layout() {
        // Unicorn executed the dumped 0x480700 body and the real 0x49F240 on
        // the seven dump images.  dump order: pairfinal, gstatecheck,
        // gstatecheck2, inputlive, inputlive2, dialog, pause.
        // dialog needed the static 49F240/49E6D0/49F990 bytes restored; the
        // other six dumps are unpatched and match the static exe at this body.
        let widths = [
            [95i16, 90, 76, 93, 54],
            [95, 90, 76, 93, 54],
            [95, 90, 76, 93, 54],
            [95, 90, 76, 93, 54],
            [95, 90, 76, 93, 54],
            [61, 58, 48, 62, 35],
            [57, 53, 45, 56, 32],
        ];
        let out_bits = [
            [0x4352_0000u32, 0x40E0_0000, 0x4387_0000, 0x4421_8000],
            [0x4352_0000, 0x40E0_0000, 0x4387_0000, 0x4421_8000],
            [0x4352_0000, 0x40E0_0000, 0x4387_0000, 0x4421_8000],
            [0x4352_0000, 0x40E0_0000, 0x4387_0000, 0x4421_8000],
            [0x4352_0000, 0x40E0_0000, 0x4387_0000, 0x4421_8000],
            [0x4352_0000, 0x40E0_0000, 0x4387_0000, 0x4421_8000],
            [0x4352_0000, 0x4220_0000, 0x4387_0000, 0x4419_4000],
        ];
        for i in 0..7 {
            let d = &R601Y_480700_DUMP[i];
            let lay = r601y_480700_layout(&widths[i], &[true; 5], d.g_729284, 15, d.g_8287c0);
            assert_eq!(lay.acc, if i == 6 { 573 } else { 639 }, "dump {i}");
            let got = [
                lay.top as f32,
                lay.left as f32,
                lay.bottom as f32,
                lay.right as f32,
            ];
            let want = out_bits[i].map(f32::from_bits);
            assert_eq!(got, want, "dump {i}");
            // all seven executions store 0 (8287C0=8 has bit0 clear); the
            // dumped 0x726C9C=0xFF predates this call.
            assert_eq!(lay.color_726c9c, 0, "dump {i}");
            assert_eq!(d.g_729284, if i == 5 { 0 } else { 1 }, "dump {i}");
        }
    }

    #[test]
    fn r641_s5_49fa40_dump_code_oracle_border_args() {
        // Observed widths from 0x49F240 executed on each dump (6 unpatched
        // dumps; dialog's first software width call returned 49 for "Single Ra"
        // but a second sequential call cannot complete on the snapshot heap).
        fn w6(s: &[u8]) -> i32 {
            match s {
                b"Single Race" => 95,
                b"Single Ra" => 76,
                b"Single R" => 67,
                b"Cancel" => 54,
                b"C" => 12,
                _ => 0,
            }
        }
        // a4=0, x=100, ECX=15; border call is 537950(eax=x+adjust, edx=a4+2,
        // ecx=0x0C, ebx=kerning, [esp]=surface).
        let t = b"Single Race";
        let p = r601y_49fa40_plan(t, 100, 0, 0, 8, true, 0xff80_0000u32 as i32, &w6);
        let b = p.border.unwrap();
        assert_eq!((b.x, b.y, b.w, b.h), (166, 2, 12, 10));
        assert_eq!((b.prefix_len, b.adjust, b.kerning), (9, 66, 10));
        for (mode, want_x) in [(1, 71), (2, 119), (4, 71), (5, 119)] {
            let q = r601y_49fa40_plan(t, 100, 0, mode, 8, true, 0xff80_0000u32 as i32, &w6);
            assert_eq!(q.border.unwrap().x, want_x, "mode {mode}");
        }
        // a7=15 -> len 11 <= 15, non-clipped: adjust = 7*(15-11)+95 = 123.
        let q = r601y_49fa40_plan(t, 100, 0, 0, 15, true, 0xff80_0000u32 as i32, &w6);
        assert_eq!((q.border.unwrap().x, q.border.unwrap().h), (223, 7));
        // "Cancel" (6 bytes) with mode 2 and a7=8: x = 100-27, adjust = 32+14.
        let q = r601y_49fa40_plan(b"Cancel", 100, 0, 2, 8, true, 0xff80_0000u32 as i32, &w6);
        let b = q.border.unwrap();
        assert_eq!((b.x, b.y, b.w, b.h), (141, 2, 12, 7));
        // a7=0 on "Cancel": w1=w("C")=12, w2=w("")-1=-1 -> x=99, h=13.
        let q = r601y_49fa40_plan(b"Cancel", 100, 0, 0, 0, true, 0xff80_0000u32 as i32, &w6);
        let b = q.border.unwrap();
        assert_eq!((b.x, b.h, b.adjust, b.kerning), (99, 13, -1, 13));
        // a10=0: no border call (observed: no 537950 hit).
        let q = r601y_49fa40_plan(t, 100, 0, 0, 8, false, 0xff80_0000u32 as i32, &w6);
        assert_eq!(q.border, None);

        // pause dump: widths 57/45/40, "Cancel"=32.
        fn wp(s: &[u8]) -> i32 {
            match s {
                b"Single Race" => 57,
                b"Single Ra" => 45,
                b"Single R" => 40,
                b"Cancel" => 32,
                b"C" => 8,
                _ => 0,
            }
        }
        let q = r601y_49fa40_plan(t, 100, 0, 0, 8, true, 0xff80_0000u32 as i32, &wp);
        let b = q.border.unwrap();
        assert_eq!((b.x, b.h), (139, 6));
        let q = r601y_49fa40_plan(t, 100, 0, 2, 8, true, 0xff80_0000u32 as i32, &wp);
        assert_eq!(q.border.unwrap().x, 111);
        let q = r601y_49fa40_plan(t, 100, 0, 0, 15, true, 0xff80_0000u32 as i32, &wp);
        assert_eq!(q.border.unwrap().x, 185); // 100 + 57 + 28
        let q = r601y_49fa40_plan(b"Cancel", 100, 0, 2, 8, true, 0xff80_0000u32 as i32, &wp);
        assert_eq!(q.border.unwrap().x, 130); // 100-16 + 32+14
    }
}
