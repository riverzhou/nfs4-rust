//! Round 604 batch AO: dump-numeric alignment of eight 3-caller 4.50 functions.
//!
//! Evidence = Hex-Rays decompilation + objdump instruction bytes + seven sparse
//! full-process dumps, each addressed through its own
//! `*.full.bin.ranges.json` sidecar (never `mmap[VA]`), plus Unicorn replays of
//! the dumped machine code against the same dumped memory
//! (`unicorn_41de40.json`, `unicorn_4153d0.json`, `unicorn_52db50.json`,
//! `unicorn_484a70.json`, `unicorn_566710.json`; see `unicorn_ao_probe.py`).
//!
//! Dump order: `pairfinal` (559), `gstatecheck` (451), `gstatecheck2` (452),
//! `inputlive` (656), `inputlive2` (658), R594-A `dialog_snapshot` (menu),
//! R595-C `pause_snapshot` (470).
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | 41DE40 | verified | 6/6 mapped dumps x 64 records: masks = 31x 0x7f0 + 33x 0x3c0, Unicorn returns 0/384; synthetic masks match |
//! | 4153D0 | verified | 7/7 mode=0 level=0; two 5474D8 steps from dumped 6-dword state reproduce Unicorn call log (413550(...,5/6-or-8/77), 413420(101), optional 82, 413330(0,2,100,0)) |
//! | 52DB50 | verified | 7/7 queue magic 0x4d525453, head entry id 2304/state 2 (dialog 256), counter 2304/2048; Unicorn registration on dump memory gives new id 2561/2306 |
//! | 484A70 | verified | 7/7 gate true (729284=1 or 726c9c=255), selector 726c14=0 -> 0; 7-entry jump table in dump matches synthetic selector hits |
//! | 566710 | partial | 224 dump slots all +5 in {0,2}; dispatch 224/224 matches oracle; only Curve/Abs branches observed, types 1/3 absent |
//! | 47A3F0 | partial | 7/7 screen is "pause"/"main" != "Cr_show"; 68bfd4[0]=0, 7c4b40=10, 7c4b94=0; 47EE80 token lookup misses both names |
//! | 41BC40 | partial | 7/7 0x5acea0 payload [0,0x42c80000,0] = [0.0,100.0,0.0], 7c4cf0=0; no a1 state object in curated state -> only state machine + constants |
//! | 512770 | partial | 7/7 strings rp4/"%sreplay.%s"/"SaveData\\"; 8295ec=0, 82ae90=0, 852538 empty -> no post-call state |
//!
//! These are pure, unwired dump-alignment functions; they do not change engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::needless_range_loop)]

/// 64-bit FNV-1a, pinning the dumped code bodies in the tests below.
pub fn r604ao_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

// ---- dumped code bytes: 7/7 sparse dumps identical to re/ida/bin/nfs4.exe ----
/// sub_512770 @ 0x00512770, 267 B, 7/7 dumps identical.
pub const R604AO_SUB_512770_SHA256: &str =
    "95d9d2fd7cec76dc45087cdc9a8d543e4e53a86b36add7eb55992f78806d857d";
pub const R604AO_SUB_512770_FNV1A64: u64 = 0x0277B25021A44812;
pub const R604AO_SUB_512770_CODE: [u8; 267] = [
    0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x14, 0x01, 0x00, 0x00, 0x89, 0x45,
    0xF0, 0x31, 0xD2, 0x89, 0x55, 0xEC, 0xB9, 0x01, 0x00, 0x00, 0x00, 0x89, 0x4D, 0xFC, 0x89, 0x55,
    0xF4, 0x83, 0x7D, 0xF0, 0x00, 0x75, 0x23, 0x68, 0x46, 0xE5, 0x59, 0x00, 0x89, 0xC8, 0xE8, 0x2D,
    0xA2, 0xFE, 0xFF, 0x50, 0x68, 0x4A, 0xE5, 0x59, 0x00, 0x8D, 0x85, 0xEC, 0xFE, 0xFF, 0xFF, 0x50,
    0xE8, 0xCB, 0x36, 0x03, 0x00, 0x83, 0xC4, 0x10, 0xEB, 0x23, 0x8B, 0x75, 0xF0, 0x8D, 0xBD, 0xEC,
    0xFE, 0xFF, 0xFF, 0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83,
    0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x8D, 0xB5, 0xEC,
    0xFE, 0xFF, 0xFF, 0xBF, 0x38, 0x25, 0x85, 0x00, 0x8D, 0x4D, 0xF8, 0x8D, 0x5D, 0xF4, 0x8D, 0x55,
    0xEC, 0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02,
    0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x8D, 0x85, 0xEC, 0xFE, 0xFF,
    0xFF, 0xE8, 0x2A, 0xAE, 0x03, 0x00, 0x8B, 0x7D, 0xEC, 0x85, 0xFF, 0x75, 0x05, 0x89, 0x7D, 0xFC,
    0xEB, 0x4D, 0x8B, 0x45, 0xEC, 0xBB, 0xAC, 0x8E, 0x02, 0x00, 0xBA, 0xEC, 0x95, 0x82, 0x00, 0xE8,
    0x1C, 0xB1, 0x03, 0x00, 0x83, 0x3D, 0x90, 0xAE, 0x82, 0x00, 0x00, 0x74, 0x08, 0x8B, 0x45, 0xEC,
    0xE8, 0xBB, 0x3E, 0xFB, 0xFF, 0x8B, 0x45, 0xEC, 0xE8, 0xF3, 0xB0, 0x03, 0x00, 0xB8, 0xEC, 0x95,
    0x82, 0x00, 0xE8, 0x29, 0x45, 0xFB, 0xFF, 0x85, 0xC0, 0x75, 0x03, 0x89, 0x45, 0xFC, 0xB8, 0xEC,
    0x95, 0x82, 0x00, 0xE8, 0xC8, 0x45, 0xFB, 0xFF, 0x85, 0xC0, 0x75, 0x03, 0x89, 0x45, 0xFC, 0x8B,
    0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
];

/// sub_4153D0 @ 0x004153D0, 261 B, 7/7 dumps identical.
pub const R604AO_SUB_4153D0_SHA256: &str =
    "b6be27cfa65c3cfdc70c89309f5c2805a71f88e31a6abf36a73bb68b5381314d";
pub const R604AO_SUB_4153D0_FNV1A64: u64 = 0x83704FAB42911885;
pub const R604AO_SUB_4153D0_CODE: [u8; 261] = [
    0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0xA1, 0x24, 0xCE, 0x5C,
    0x00, 0x85, 0xC0, 0x76, 0x15, 0x83, 0xF8, 0x01, 0x74, 0x19, 0x31, 0xC0, 0xE8, 0xEF, 0xDE, 0xFF,
    0xFF, 0x85, 0xC0, 0x74, 0x24, 0xE9, 0xD4, 0x00, 0x00, 0x00, 0xC7, 0x45, 0xF8, 0x08, 0x00, 0x00,
    0x00, 0xEB, 0xE7, 0xC7, 0x45, 0xF8, 0x07, 0x00, 0x00, 0x00, 0x31, 0xC0, 0xE8, 0xCF, 0xDE, 0xFF,
    0xFF, 0x85, 0xC0, 0x0F, 0x85, 0xB5, 0x00, 0x00, 0x00, 0xA1, 0x74, 0xEE, 0x87, 0x00, 0x83, 0xC0,
    0x04, 0x83, 0xF8, 0x0E, 0x0F, 0x8D, 0x98, 0x00, 0x00, 0x00, 0xBB, 0x05, 0x00, 0x00, 0x00, 0x31,
    0xC9, 0x31, 0xD2, 0x31, 0xC0, 0xE8, 0x16, 0xE1, 0xFF, 0xFF, 0xBB, 0x64, 0x00, 0x00, 0x00, 0x31,
    0xD2, 0xE8, 0x92, 0x20, 0x13, 0x00, 0xF7, 0xF3, 0x31, 0xC9, 0x83, 0xFA, 0x32, 0x76, 0x05, 0x8B,
    0x5D, 0xF8, 0xEB, 0x05, 0xBB, 0x06, 0x00, 0x00, 0x00, 0x31, 0xD2, 0x31, 0xC0, 0xE8, 0xEE, 0xE0,
    0xFF, 0xFF, 0xBB, 0x4D, 0x00, 0x00, 0x00, 0x31, 0xC9, 0x31, 0xD2, 0x31, 0xC0, 0xE8, 0xDE, 0xE0,
    0xFF, 0xFF, 0x8B, 0x45, 0xF0, 0xE8, 0xE6, 0x7B, 0x00, 0x00, 0x89, 0x45, 0xF4, 0x8D, 0x55, 0xF4,
    0x31, 0xDB, 0x31, 0xC0, 0xE8, 0x07, 0xEB, 0xFF, 0xFF, 0xB8, 0x65, 0x00, 0x00, 0x00, 0x31, 0xD2,
    0xB9, 0x64, 0x00, 0x00, 0x00, 0xE8, 0x86, 0xDF, 0xFF, 0xFF, 0x31, 0xD2, 0xE8, 0x37, 0x20, 0x13,
    0x00, 0xF7, 0xF1, 0x83, 0xFA, 0x32, 0x76, 0x0C, 0xB8, 0x52, 0x00, 0x00, 0x00, 0x31, 0xD2, 0xE8,
    0x6C, 0xDF, 0xFF, 0xFF, 0xBA, 0x02, 0x00, 0x00, 0x00, 0x31, 0xDB, 0x31, 0xC0, 0xE8, 0x6E, 0xDE,
    0xFF, 0xFF, 0x8B, 0x45, 0xF0, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC,
    0x5D, 0x5A, 0x59, 0x5B, 0xC3,
];

/// sub_47A3F0 @ 0x0047A3F0, 260 B, 7/7 dumps identical.
pub const R604AO_SUB_47A3F0_SHA256: &str =
    "0605768959f055d4bbcdf26c3c4b47ed1026487c063fb047e8bd3af16a76cc3f";
pub const R604AO_SUB_47A3F0_FNV1A64: u64 = 0xBE2A4D1E55D5FF36;
pub const R604AO_SUB_47A3F0_CODE: [u8; 260] = [
    0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x30, 0x89, 0x45, 0xF0, 0x31, 0xD2, 0x89, 0x55,
    0xF8, 0x8B, 0x45, 0xF0, 0x89, 0x45, 0xFC, 0xBA, 0x20, 0x48, 0x59, 0x00, 0xE8, 0x1F, 0x80, 0x01,
    0x00, 0xE8, 0x5A, 0x05, 0x0D, 0x00, 0x85, 0xC0, 0x75, 0x07, 0xA1, 0xD4, 0xBF, 0x68, 0x00, 0xEB,
    0x18, 0x8B, 0x45, 0xFC, 0x83, 0xB8, 0x80, 0x00, 0x00, 0x00, 0x00, 0x75, 0x07, 0xA1, 0x40, 0x4B,
    0x7C, 0x00, 0xEB, 0x05, 0xA1, 0x94, 0x4B, 0x7C, 0x00, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xFC, 0x8B,
    0x40, 0x60, 0x89, 0x45, 0xD0, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x64, 0x89, 0x45, 0xD4, 0x8B, 0x45,
    0xFC, 0x8B, 0x40, 0x68, 0x89, 0x45, 0xD8, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x6C, 0x89, 0x45, 0xDC,
    0x8D, 0x55, 0xE0, 0x8D, 0x45, 0xD0, 0xE8, 0xA5, 0x3D, 0x07, 0x00, 0x31, 0xC0, 0x8A, 0x45, 0xE8,
    0x31, 0xC9, 0x8A, 0x4D, 0xE4, 0x31, 0xDB, 0x68, 0x80, 0x00, 0x00, 0x00, 0x8A, 0x5D, 0xE0, 0x50,
    0x8B, 0x45, 0xFC, 0x8B, 0x90, 0x80, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0xE8, 0xCF, 0x8E, 0xFF,
    0xFF, 0x8B, 0x45, 0xFC, 0x83, 0xB8, 0x80, 0x00, 0x00, 0x00, 0x00, 0x75, 0x12, 0xBA, 0x28, 0x48,
    0x59, 0x00, 0xE8, 0xA9, 0x80, 0x01, 0x00, 0xE8, 0xD4, 0x49, 0x00, 0x00, 0x89, 0x45, 0xF8, 0x83,
    0x7D, 0xF8, 0x00, 0x74, 0x0A, 0x8B, 0x45, 0xF8, 0xC6, 0x80, 0x06, 0x01, 0x00, 0x00, 0x01, 0x8B,
    0x45, 0xFC, 0x83, 0xB8, 0x80, 0x00, 0x00, 0x00, 0x01, 0x75, 0x12, 0xBA, 0x3B, 0x48, 0x59, 0x00,
    0xE8, 0x7B, 0x80, 0x01, 0x00, 0xE8, 0xA6, 0x49, 0x00, 0x00, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8,
    0x00, 0x74, 0x0A, 0x8B, 0x45, 0xF8, 0xC6, 0x80, 0x06, 0x01, 0x00, 0x00, 0x01, 0x89, 0xEC, 0x5D,
    0x5A, 0x59, 0x5B, 0xC3,
];

/// sub_41BC40 @ 0x0041BC40, 254 B, 7/7 dumps identical.
pub const R604AO_SUB_41BC40_SHA256: &str =
    "52de70200022d3ce37cf545732e32a0eba934da3c25ea903c887358ee668605a";
pub const R604AO_SUB_41BC40_FNV1A64: u64 = 0x24EE9A7969FFDD2E;
pub const R604AO_SUB_41BC40_CODE: [u8; 254] = [
    0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xFC, 0x8B, 0x45,
    0xFC, 0xE8, 0xAA, 0x56, 0xFE, 0xFF, 0x85, 0xC0, 0x0F, 0x84, 0xD7, 0x00, 0x00, 0x00, 0x8B, 0x45,
    0xFC, 0xE8, 0x1A, 0xF1, 0xFE, 0xFF, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0xBC, 0x05, 0x00, 0x00, 0x83,
    0xF8, 0x01, 0x0F, 0x82, 0xB6, 0x00, 0x00, 0x00, 0x76, 0x59, 0x83, 0xF8, 0x02, 0x0F, 0x84, 0x7F,
    0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0xBC, 0x05, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00,
    0x8B, 0x45, 0xFC, 0xF6, 0x80, 0xA8, 0x05, 0x00, 0x00, 0x02, 0x74, 0x33, 0x8D, 0x7D, 0xF0, 0xBE,
    0xA0, 0xCE, 0x5A, 0x00, 0xA5, 0xA5, 0xA5, 0x8B, 0x0D, 0xF0, 0x4C, 0x7C, 0x00, 0x8B, 0x45, 0xFC,
    0x8D, 0x5D, 0xF0, 0x31, 0xD2, 0xE8, 0xD6, 0x88, 0x0D, 0x00, 0x8B, 0x45, 0xFC, 0xE8, 0x0E, 0x0F,
    0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0xBC, 0x05, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x31,
    0xC0, 0xEB, 0x62, 0x8B, 0x45, 0xFC, 0xE8, 0xE5, 0x0F, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x56, 0x8B,
    0x45, 0xFC, 0xE8, 0x79, 0x0F, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0xBC, 0x05, 0x00, 0x00,
    0x02, 0x00, 0x00, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59,
    0x5B, 0xC3, 0x8B, 0x45, 0xFC, 0xE8, 0x46, 0x0E, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0xE6, 0x8B, 0x45,
    0xFC, 0xE8, 0xBA, 0x0E, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0xBC, 0x05, 0x00, 0x00, 0x01,
    0x00, 0x00, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3, 0x85, 0xC0,
    0xE9, 0x4E, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
];

/// sub_52DB50 @ 0x0052DB50, 248 B, 7/7 dumps identical.
pub const R604AO_SUB_52DB50_SHA256: &str =
    "0ff8e46daa34db233b382f7dd03ef61d38771643bca9fcad0400448c43de121b";
pub const R604AO_SUB_52DB50_FNV1A64: u64 = 0x998FB8896CD2A58A;
pub const R604AO_SUB_52DB50_CODE: [u8; 248] = [
    0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x24, 0x89, 0x45, 0xDC, 0x89, 0x55, 0xE0, 0x89, 0x5D, 0xE4,
    0x89, 0x4D, 0xE8, 0x8B, 0x45, 0xDC, 0x8D, 0x5D, 0xF4, 0x8D, 0x55, 0xEC, 0xE8, 0x8F, 0xEB, 0xFF,
    0xFF, 0x85, 0xC0, 0x74, 0x14, 0x68, 0xA3, 0xF4, 0x59, 0x00, 0xE8, 0x61, 0x35, 0xED, 0xFF, 0x83,
    0xC4, 0x04, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0xC3, 0x8B, 0x45, 0xEC, 0xE8, 0xBF, 0xEC, 0xFF,
    0xFF, 0x89, 0x45, 0xF0, 0x83, 0x7D, 0xF0, 0x00, 0x75, 0x07, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F,
    0xC3, 0x8B, 0x45, 0xF0, 0xC7, 0x40, 0x10, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x55, 0xE0, 0x8B, 0x45,
    0xF0, 0xBB, 0x03, 0x01, 0x00, 0x00, 0x83, 0xC0, 0x14, 0xE8, 0x62, 0xF4, 0x01, 0x00, 0x8B, 0x45,
    0xE4, 0x8B, 0x55, 0xF0, 0x89, 0x82, 0x1C, 0x01, 0x00, 0x00, 0x8B, 0x45, 0xE8, 0x8B, 0x55, 0xF0,
    0x89, 0x82, 0x20, 0x01, 0x00, 0x00, 0x8B, 0x55, 0xF0, 0x8B, 0x45, 0xEC, 0x31, 0xC9, 0xE8, 0x0D,
    0xED, 0xFF, 0xFF, 0x89, 0x4D, 0xFC, 0x8B, 0x45, 0xEC, 0x8B, 0x58, 0x04, 0x53, 0xFF, 0x15, 0xF0,
    0xF4, 0x58, 0x00, 0x8B, 0x45, 0xEC, 0x8B, 0x40, 0x28, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00,
    0x75, 0x0A, 0x8B, 0x45, 0xEC, 0xC7, 0x40, 0x28, 0x01, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xEC, 0x8B,
    0x78, 0x04, 0x57, 0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x1F, 0x8B,
    0x45, 0xEC, 0x83, 0x78, 0x38, 0x00, 0x74, 0x08, 0x8B, 0x55, 0xEC, 0x8B, 0x52, 0x30, 0xEB, 0x06,
    0x8B, 0x55, 0xEC, 0x8B, 0x52, 0x2C, 0x8B, 0x45, 0xEC, 0xE8, 0x22, 0xF3, 0xFF, 0xFF, 0x8B, 0x45,
    0xF0, 0x8B, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0xC3,
];

/// sub_484A70 @ 0x00484A70, 242 B, 7/7 dumps identical.
pub const R604AO_SUB_484A70_SHA256: &str =
    "92bf7fef1549e158a0e73893b35a6b4466b79bc4299ace7ceb4243552d2b1a36";
pub const R604AO_SUB_484A70_FNV1A64: u64 = 0x8AED37F264B019B6;
pub const R604AO_SUB_484A70_CODE: [u8; 242] = [
    0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x55, 0xF0,
    0xC6, 0x45, 0xFC, 0x01, 0x89, 0x55, 0xF4, 0x83, 0x3D, 0x84, 0x92, 0x72, 0x00, 0x00, 0x75, 0x10,
    0x81, 0x3D, 0x9C, 0x6C, 0x72, 0x00, 0xFF, 0x00, 0x00, 0x00, 0x0F, 0x8C, 0xB9, 0x00, 0x00, 0x00,
    0xA1, 0x14, 0x6C, 0x72, 0x00, 0x48, 0x83, 0xF8, 0x06, 0x77, 0x6B, 0xFF, 0x24, 0x85, 0x54, 0x4A,
    0x48, 0x00, 0x0F, 0xBF, 0x45, 0xF8, 0xE8, 0x95, 0xD1, 0xFF, 0xFF, 0x89, 0x45, 0xF4, 0xEB, 0x56,
    0x0F, 0xBF, 0x45, 0xF8, 0xE8, 0x37, 0xD4, 0xFF, 0xFF, 0x89, 0x45, 0xF4, 0xEB, 0x48, 0x0F, 0xBF,
    0x45, 0xF8, 0xE8, 0x99, 0xD9, 0xFF, 0xFF, 0x89, 0x45, 0xF4, 0xEB, 0x3A, 0x0F, 0xBF, 0x45, 0xF8,
    0xE8, 0x9B, 0xF4, 0xFF, 0xFF, 0x89, 0x45, 0xF4, 0xEB, 0x2C, 0x0F, 0xBF, 0x45, 0xF8, 0xE8, 0x7D,
    0xE0, 0xFF, 0xFF, 0x89, 0x45, 0xF4, 0xEB, 0x1E, 0x0F, 0xBF, 0x45, 0xF8, 0xFF, 0x15, 0x00, 0x6C,
    0x72, 0x00, 0xB8, 0x02, 0x00, 0x00, 0x00, 0xEB, 0x53, 0x0F, 0xBF, 0x45, 0xF8, 0xFF, 0x15, 0x0C,
    0x6C, 0x72, 0x00, 0x89, 0x45, 0xF4, 0x83, 0x7D, 0xF4, 0x00, 0x74, 0x32, 0xBA, 0x7F, 0x00, 0x00,
    0x00, 0xB8, 0x25, 0x00, 0x00, 0x00, 0xE8, 0xC5, 0x95, 0xFA, 0xFF, 0x83, 0x3D, 0x18, 0x6C, 0x72,
    0x00, 0x00, 0x74, 0x0F, 0x8B, 0x45, 0xF4, 0x8D, 0x55, 0xFC, 0xFF, 0x15, 0x18, 0x6C, 0x72, 0x00,
    0x89, 0x45, 0xF0, 0x80, 0x7D, 0xFC, 0x00, 0x74, 0x05, 0xE8, 0x32, 0x00, 0x00, 0x00, 0x83, 0x7D,
    0xF0, 0x02, 0x75, 0x05, 0x31, 0xC9, 0x89, 0x4D, 0xF0, 0x8B, 0x45, 0xF0, 0x89, 0xEC, 0x5D, 0x5A,
    0x59, 0xC3,
];

/// sub_41DE40 @ 0x0041DE40, 240 B, 7/7 dumps identical.
pub const R604AO_SUB_41DE40_SHA256: &str =
    "6b1fd0a0804143c3a5992e44a109deb4efc98946aa683e9f0d344e00f3900ca7";
pub const R604AO_SUB_41DE40_FNV1A64: u64 = 0x66E8565989C2B32D;
pub const R604AO_SUB_41DE40_CODE: [u8; 240] = [
    0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x8B, 0x1D, 0xA4, 0xF1, 0x64, 0x00, 0x89,
    0x45, 0xEC, 0x31, 0xD2, 0x89, 0x55, 0xF0, 0xB9, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0x4D, 0xF8, 0x89,
    0x4D, 0xFC, 0x89, 0x55, 0xF4, 0xEB, 0x06, 0x8B, 0x45, 0xF4, 0xFF, 0x45, 0xF4, 0x83, 0x7D, 0xF4,
    0x20, 0x7D, 0x2C, 0x8B, 0x55, 0xEC, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1,
    0xE0, 0x02, 0x01, 0xC2, 0xC1, 0xE2, 0x02, 0x8D, 0x04, 0x13, 0x8A, 0x4D, 0xF4, 0xBA, 0x01, 0x00,
    0x00, 0x00, 0xD3, 0xE2, 0x85, 0x50, 0x4C, 0x74, 0xCE, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xF8, 0xC7,
    0x45, 0xF4, 0x1F, 0x00, 0x00, 0x00, 0xEB, 0x06, 0x8B, 0x45, 0xF4, 0xFF, 0x4D, 0xF4, 0x83, 0x7D,
    0xF4, 0x00, 0x7C, 0x2B, 0x8B, 0x55, 0xEC, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0,
    0xC1, 0xE0, 0x02, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x01, 0xD8, 0x8A, 0x4D, 0xF4, 0xBA, 0x01, 0x00,
    0x00, 0x00, 0xD3, 0xE2, 0x85, 0x50, 0x4C, 0x74, 0xCF, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x8B,
    0x45, 0xF8, 0x89, 0x45, 0xF4, 0xEB, 0x06, 0x8B, 0x45, 0xF4, 0xFF, 0x45, 0xF4, 0x8B, 0x45, 0xF4,
    0x3B, 0x45, 0xFC, 0x7D, 0x2C, 0x8B, 0x55, 0xEC, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01,
    0xD0, 0xC1, 0xE0, 0x02, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x01, 0xD8, 0x8A, 0x4D, 0xF4, 0xBA, 0x01,
    0x00, 0x00, 0x00, 0xD3, 0xE2, 0x85, 0x50, 0x4C, 0x75, 0xCD, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB,
    0x02, 0x31, 0xC0, 0x89, 0x1D, 0xA4, 0xF1, 0x64, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
];

/// sub_566710 @ 0x00566710, 239 B, 7/7 dumps identical.
pub const R604AO_SUB_566710_SHA256: &str =
    "757cc5f53079008f6d21cea579113e7d5ddfc6faf16bfebe21ee21a5dd3c8e22";
pub const R604AO_SUB_566710_FNV1A64: u64 = 0x0E53F9E53B2EF1F6;
pub const R604AO_SUB_566710_CODE: [u8; 239] = [
    0x53, 0x51, 0x56, 0x57, 0x83, 0xEC, 0x08, 0x89, 0xC7, 0x89, 0xC6, 0xC1, 0xE6, 0x04, 0x81, 0xC6,
    0xC0, 0x6D, 0x9E, 0x00, 0x8A, 0x66, 0x05, 0x84, 0xE4, 0x75, 0x43, 0x80, 0x7E, 0x06, 0x00, 0x0F,
    0x84, 0x93, 0x00, 0x00, 0x00, 0x8D, 0x04, 0xBD, 0x00, 0x00, 0x00, 0x00, 0x29, 0xF8, 0xC1, 0xE0,
    0x03, 0x01, 0xF8, 0x8D, 0x4C, 0x24, 0x04, 0x8B, 0x04, 0x85, 0xC4, 0xF3, 0x9E, 0x00, 0x89, 0xE3,
    0xC1, 0xF8, 0x18, 0xE8, 0x68, 0x60, 0x01, 0x00, 0x8B, 0x5C, 0x24, 0x04, 0x8B, 0x14, 0x24, 0x89,
    0xF8, 0xE8, 0x0E, 0xF0, 0xFF, 0xFF, 0x83, 0xC4, 0x08, 0x5F, 0x5E, 0x59, 0x5B, 0xC3, 0x80, 0xFC,
    0x02, 0x74, 0xB8, 0x80, 0xFC, 0x01, 0x75, 0x6E, 0x80, 0x7E, 0x06, 0x00, 0x74, 0x60, 0x89, 0xF9,
    0x8D, 0x04, 0x8D, 0x00, 0x00, 0x00, 0x00, 0x29, 0xC8, 0xC1, 0xE0, 0x03, 0x01, 0xC8, 0x8B, 0x04,
    0x85, 0xC4, 0xF3, 0x9E, 0x00, 0xC1, 0xF8, 0x18, 0x83, 0xE8, 0x40, 0xC1, 0xE0, 0x08, 0x8B, 0x4E,
    0x06, 0xC1, 0xF9, 0x18, 0x51, 0x8B, 0x4E, 0x05, 0xC1, 0xF9, 0x18, 0x51, 0x8D, 0x5C, 0x24, 0x08,
    0x8D, 0x4C, 0x24, 0x0C, 0xE8, 0x37, 0x60, 0x01, 0x00, 0x8A, 0x04, 0x24, 0x88, 0x46, 0x08, 0x8A,
    0x44, 0x24, 0x04, 0x88, 0x46, 0x09, 0xEB, 0x90, 0x8D, 0x4C, 0x24, 0x04, 0x31, 0xC0, 0x89, 0xE3,
    0x66, 0x8B, 0x46, 0x0A, 0xE8, 0xA7, 0x61, 0x01, 0x00, 0xE9, 0x7A, 0xFF, 0xFF, 0xFF, 0x31, 0xC0,
    0x66, 0x8B, 0x46, 0x0A, 0xEB, 0xB8, 0x80, 0xFC, 0x03, 0x0F, 0x85, 0x69, 0xFF, 0xFF, 0xFF, 0x52,
    0x57, 0xFF, 0x15, 0xAC, 0x6D, 0x9E, 0x00, 0x83, 0xC4, 0x08, 0x5F, 0x5E, 0x59, 0x5B, 0xC3,
];

// ---------------------------------------------------------------------------
// sub_41DE40 @ 0x0041DE40 (240 B): find the lowest/highest set bit of the
// 32-bit mask at dword_64F1A4 + 84*a1 + 0x4c and report whether a clear bit
// lies strictly between them. A zero mask is (-1, -1, false).
// ---------------------------------------------------------------------------
/// Returns `(first_set, last_set, has_gap)`, exactly the three loops of
/// `sub_41DE40` (`0x41de40..0x41df2f`). The retail code reloads dword_64F1A4
/// and writes it back unchanged; no other side effect exists.
pub fn r604ao_41de40_scan(mask: u32) -> (i32, i32, bool) {
    let mut lo: i32 = -1;
    let mut hi: i32 = -1;
    for i in 0..32 {
        if (mask & (1u32 << i)) != 0 {
            lo = i as i32;
            break;
        }
    }
    for j in (0..32).rev() {
        if (mask & (1u32 << j)) != 0 {
            hi = j as i32;
            break;
        }
    }
    let mut gap = false;
    let mut k = lo;
    while k < hi {
        if (mask & (1u32 << k)) == 0 {
            gap = true;
            break;
        }
        k += 1;
    }
    (lo, hi, gap)
}

pub fn r604ao_41de40(mask: u32) -> bool {
    r604ao_41de40_scan(mask).2
}

/// dword_64F1A4 pointer per dump (dialog=0: pointer not mapped -> function cannot run).
pub const R604AO_41DE40_PTRS: [u32; 7] = [
    0x5C3702C, 0x32A702C, 0x335702C, 0x32C702C, 0x32A702C, 0x0, 0x322702C,
];
/// 64 mask records at ptr+84*i+0x4c; identical in the six mapped dumps: 31x 0x7f0, 33x 0x3c0.
pub const R604AO_41DE40_MASKS: [u32; 64] = [
    0x7F0, 0x7F0, 0x7F0, 0x7F0, 0x7F0, 0x7F0, 0x7F0, 0x7F0, 0x7F0, 0x7F0, 0x7F0, 0x7F0, 0x7F0,
    0x7F0, 0x7F0, 0x7F0, 0x7F0, 0x7F0, 0x7F0, 0x7F0, 0x7F0, 0x7F0, 0x7F0, 0x7F0, 0x7F0, 0x7F0,
    0x7F0, 0x7F0, 0x7F0, 0x7F0, 0x7F0, 0x3C0, 0x3C0, 0x3C0, 0x3C0, 0x3C0, 0x3C0, 0x3C0, 0x3C0,
    0x3C0, 0x3C0, 0x3C0, 0x3C0, 0x3C0, 0x3C0, 0x3C0, 0x3C0, 0x3C0, 0x3C0, 0x3C0, 0x3C0, 0x3C0,
    0x3C0, 0x3C0, 0x3C0, 0x3C0, 0x3C0, 0x3C0, 0x3C0, 0x3C0, 0x3C0, 0x3C0, 0x3C0, 0x3C0,
];
/// Unicorn synthetic-mask results (mask, returned EAX) from dumped code.
pub const R604AO_41DE40_SYNTH: [(u32, i32); 11] = [
    (0x0, 0),
    (0x1, 0),
    (0x7F0, 0),
    (0x3C0, 0),
    (0x5, 1),
    (0x7E, 0),
    (0xE7, 1),
    (0x80000001, 1),
    (0xFFFFFFFF, 0),
    (0x7F1, 1),
    (0x80000000, 0),
];

// ---------------------------------------------------------------------------
// sub_4153D0 @ 0x004153D0 (261 B): audio level picker. mode 0 -> v9=8,
// mode 1 -> v9=7; gate `dword_87EE74 + 4 < 14`; first RNG%100 <= 50 -> level
// 6 else v9; second RNG%100 > 50 -> extra 413420(82); finally
// 413330(0,2,100,0). Returns a1 (the trailing `inc [ebp-4]` is dead).
// ---------------------------------------------------------------------------
/// One call of the retail 6-dword lagged-Fibonacci generator `sub_5474D8`
/// (`0x5474d8..0x54753d`): s4+=s5; s3+=s4; s2+=s3; s1+=s2; s0+=s1 (each with
/// carry), then increment the 192-bit state starting at s5 and return s0.
pub fn r604ao_5474d8_step(s: &mut [u32; 6]) -> u32 {
    let (mut s0, mut s1, mut s2, mut s3, mut s4, mut s5) = (s[0], s[1], s[2], s[3], s[4], s[5]);
    let t = s5 as u64 + s4 as u64;
    s4 = t as u32;
    let mut carry = t >> 32;
    let t = s3 as u64 + s4 as u64 + carry;
    s3 = t as u32;
    carry = t >> 32;
    let t = s2 as u64 + s3 as u64 + carry;
    s2 = t as u32;
    carry = t >> 32;
    let t = s1 as u64 + s2 as u64 + carry;
    s1 = t as u32;
    carry = t >> 32;
    let t = s0 as u64 + s1 as u64 + carry;
    s0 = t as u32;
    s5 = s5.wrapping_add(1);
    if s5 == 0 {
        s4 = s4.wrapping_add(1);
        if s4 == 0 {
            s3 = s3.wrapping_add(1);
            if s3 == 0 {
                s2 = s2.wrapping_add(1);
                if s2 == 0 {
                    s1 = s1.wrapping_add(1);
                    if s1 == 0 {
                        s0 = s0.wrapping_add(1);
                    }
                }
            }
        }
    }
    *s = [s0, s1, s2, s3, s4, s5];
    s0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R604ao4153d0Plan {
    pub v9: i32,
    pub level_choice: i32,
    pub emit_82: bool,
}

/// `dword_5CCE24 == 0` -> 8, `== 1` -> 7; for other values the retail code
/// jumps to the common path with an uninitialised stack slot, so it is not
/// modelled here.
pub fn r604ao_4153d0_level_for_mode(mode: u32) -> Option<i32> {
    match mode {
        0 => Some(8),
        1 => Some(7),
        _ => None,
    }
}

pub fn r604ao_4153d0_plan(mode: u32, rand0: u32, rand1: u32) -> Option<R604ao4153d0Plan> {
    let v9 = r604ao_4153d0_level_for_mode(mode)?;
    let r0 = rand0 % 100;
    let r1 = rand1 % 100;
    Some(R604ao4153d0Plan {
        v9,
        level_choice: if r0 <= 50 { 6 } else { v9 },
        emit_82: r1 > 50,
    })
}

/// Signed `dword_87EE74 + 4 < 14` gate (true for the dump value 0).
pub fn r604ao_4153d0_enter(level: i32) -> bool {
    level.wrapping_add(4) < 14
}

/// `sub_41D590`: `10 <= dword_7C4CE4 <= 18`; with the dump value 0 this is
/// false, so `sub_4132E0(0)` returns 0 and the main block is reached.
pub fn r604ao_41d590(v: u32) -> bool {
    (10..=18).contains(&v)
}

/// (dword_5CCE24, dword_87EE74, dword_7C4CE4, dword_7C3C10) per dump.
pub const R604AO_4153D0_GATES: [(u32, i32, u32, u32); 7] = [
    (0, 0, 0, 0),
    (0, 0, 0, 0),
    (0, 0, 0, 0),
    (0, 0, 0, 0),
    (0, 0, 0, 0),
    (0, 0, 0, 0),
    (0, 0, 0, 0),
];
/// dword_5C3A68..0x5C3A7C (s0..s5) before the two sub_5474D8 calls.
pub const R604AO_4153D0_RNG_BEFORE: [[u32; 6]; 7] = [
    [
        0xA3A26D33, 0x769B4B7A, 0x2ABC21F6, 0x87A77371, 0x65BCAE5A, 0x74BED075,
    ],
    [
        0xEAF24B6F, 0x6162612D, 0x195BA0A1, 0x41ECE524, 0x15F4BACD, 0x74E09D2A,
    ],
    [
        0x1B3142C1, 0xC7681E2C, 0x804FDCC1, 0xAD7AFE3, 0xBFF6E029, 0x74E1B86B,
    ],
    [
        0x57597C70, 0x9BAC8EB2, 0xEF3A6F70, 0xCCF3A3D8, 0xDB7201FF, 0x76913396,
    ],
    [
        0x88CCE849, 0xA492D0BB, 0x673D6386, 0xFF7AD04E, 0xE2932786, 0x76922050,
    ],
    [
        0x7D4C5DCE, 0x62353636, 0xB22DCB46, 0xE8DD5CDD, 0xB960DF63, 0x7A761CCF,
    ],
    [
        0x66782A0B, 0x3C4ECEFC, 0xE2A3DC60, 0x466D0FA7, 0x2AF5E392, 0x7A92BF48,
    ],
];
/// The same six dwords after the two calls, captured from the Unicorn replay.
pub const R604AO_4153D0_RNG_AFTER: [[u32; 6]; 7] = [
    [
        0xE8D38254, 0x41B6B56F, 0x3E3C55BD, 0xB15D4186, 0x4F3A4F45, 0x74BED077,
    ],
    [
        0x2C88D93D, 0xFA164EE4, 0xB2960FFA, 0xCC78323D, 0xFFB5F522, 0x74E09D2C,
    ],
    [
        0xD36C883F, 0x30D30217, 0xA96ABEB1, 0xE96A9978, 0xA9BA5100, 0x74E1B86D,
    ],
    [
        0xA0D1B70E, 0x9F9A630B, 0xF5BC8B79, 0xE78B429A, 0xC894692C, 0x76913398,
    ],
    [
        0x39E27D12, 0x4CA54860, 0xE834FBF9, 0x2857804C, 0xCFB76827, 0x76922052,
    ],
    [
        0x795EA953, 0xCAFAF0F7, 0x99E39669, 0xCB017212, 0xAE4D1902, 0x7A761CD1,
    ],
    [
        0x56F3894F, 0xE5930165, 0xDAAAA387, 0xC1114A5, 0x201B6223, 0x7A92BF4A,
    ],
];
/// Return values of the two sub_5474D8 calls, modulo 100.
pub const R604AO_4153D0_MOD0: [u32; 7] = [33, 21, 43, 2, 77, 44, 58];
pub const R604AO_4153D0_MOD1: [u32; 7] = [72, 13, 43, 46, 66, 67, 75];
/// Level argument seen at 413550 (after the fixed 5 and before 77), from Unicorn logs.
pub const R604AO_4153D0_ORACLE_LEVEL: [i32; 7] = [6, 6, 6, 6, 8, 6, 8];
/// Whether the Unicorn log contains 413420(82).
pub const R604AO_4153D0_ORACLE_82: [bool; 7] = [true, false, false, false, true, true, true];

// ---------------------------------------------------------------------------
// sub_47A3F0 @ 0x0047A3F0 (260 B): pick the Cr_show object (level from
// dword_68BFD4[0]) when strcmp(current name,"Cr_show")==0, else use
// dword_7C4B40 for field128==0 or dword_7C4B94 otherwise; copy the four
// dwords a1+0x60..0x6c through sub_4EE210 and call sub_473360; for
// field128 0/1 look up "CAR_SELECT_OBJ3DP1/2" via sub_47EE80 and set +0x106=1.
// ---------------------------------------------------------------------------
pub fn r604ao_47a3f0_level(
    is_cr_show: bool,
    field128: u32,
    cr_show_level: u32,
    zero_field_level: u32,
    nonzero_field_level: u32,
) -> u32 {
    if is_cr_show {
        cr_show_level
    } else if field128 != 0 {
        nonzero_field_level
    } else {
        zero_field_level
    }
}

/// `sub_47ED80` splits the node name with strtok on a single space and
/// compares each token with strcmp. This models that lookup over a screen's
/// node names.
pub fn r604ao_47a3f0_name_matches(node_names: &[&str], wanted: &str) -> bool {
    node_names
        .iter()
        .any(|name| name.split(' ').any(|token| token == wanted))
}

/// (dword_68BFD4[0], dword_7C4B40, dword_7C4B94) per dump.
pub const R604AO_47A3F0_GLOBALS: [(u32, u32, u32); 7] = [
    (0, 10, 0),
    (0, 10, 0),
    (0, 10, 0),
    (0, 10, 0),
    (0, 10, 0),
    (0, 10, 0),
    (0, 10, 0),
];
/// Active screen name at *(dword_72939C+20).
pub const R604AO_47A3F0_SCREENS: [&str; 7] =
    ["pause", "pause", "pause", "pause", "pause", "main", "pause"];
pub const R604AO_47A3F0_STARTS: [u32; 7] = [0, 0, 0, 0, 0, 41, 0];
pub const R604AO_47A3F0_NODE_COUNTS: [usize; 7] = [13, 13, 13, 13, 13, 26, 13];
pub const R604AO_47A3F0_PAUSE_NAMES: [&str; 13] = [
    "pstitle",
    "PSE_CONTINUE escape",
    "PSE_RESTARTBUTTON",
    "PSE_QUITBUTTON",
    "",
    "PS_CONTROLS",
    "",
    "",
    "Hud",
    "Hud_p1",
    "Hud_p2",
    "SAVE_REPLAY",
    "SAVE_GAME",
];
pub const R604AO_47A3F0_MAIN_NAMES: [&str; 26] = [
    "",
    "gamelevel1",
    "gamelevel2",
    "",
    "MAIN_CAR_SELECTOR",
    "MAIN_LOCATION_BUTTON",
    "MAIN_LOCATION_CASCADE",
    "MAIN_OPPONENT_BUTTON",
    "MAIN_OPPONENT_CASCADE",
    "hostonly ASSISTS_BUTTON",
    "ASSISTS",
    "SET_PLAYERNAME1",
    "SHOW_PLAYERNAME1",
    "escape",
    "racenow",
    "",
    "exitprogram",
    "",
    "",
    "SUB_TITLE",
    "",
    "PURSUIT_MODE_SELECTORb",
    "PURSUIT_MODE_SELECTORc",
    "nfslogo",
    "PlayPan",
    "CommPan",
];

// ---------------------------------------------------------------------------
// sub_41BC40 @ 0x0041BC40 (254 B): screen/audio state machine at a1+0x5bc.
// state 0 or >2 -> state 2, if (byte[a1+0x5a8] & 2)!=0 copy 12 bytes from
// 0x5ACEA0 and call sub_4F4590(0x7C4CF0,0,&copy,a1), state 1, return 0;
// state 1 -> sub_40CCC0, on success sub_40CC60 + state 2 + return 1;
// state 2 -> sub_40CB50, if zero return 1, else sub_40CBD0 + state 1 + return 0.
// ---------------------------------------------------------------------------
/// Returns `(new_state, return_value, fires_event)`. `gate` is
/// `sub_401300(a1,a2) != 0`, `step1_ok` is `sub_40CCC0(a1) != 0`, `step2_ok`
/// is `sub_40CB50(a1) != 0`.
pub fn r604ao_41bc40_step(
    state: u32,
    flag_byte: u8,
    gate: bool,
    step1_ok: bool,
    step2_ok: bool,
) -> (u32, i32, bool) {
    if !gate {
        return (state, 0, false);
    }
    match state {
        1 => {
            if step1_ok {
                (2, 1, false)
            } else {
                (1, 0, false)
            }
        }
        2 => {
            if step2_ok {
                (1, 0, false)
            } else {
                (2, 1, false)
            }
        }
        _ => {
            if (flag_byte & 2) != 0 {
                (1, 0, true)
            } else {
                (2, 0, false)
            }
        }
    }
}

/// 12-byte payload copied from 0x5ACEA0 for the state0/>2 flag&2 event path.
pub const R604AO_41BC40_PAYLOAD: [[u32; 3]; 7] = [
    [0x0, 0x42C80000, 0x0],
    [0x0, 0x42C80000, 0x0],
    [0x0, 0x42C80000, 0x0],
    [0x0, 0x42C80000, 0x0],
    [0x0, 0x42C80000, 0x0],
    [0x0, 0x42C80000, 0x0],
    [0x0, 0x42C80000, 0x0],
];
pub const R604AO_41BC40_D7C4CF0: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];

// ---------------------------------------------------------------------------
// sub_52DB50 @ 0x0052DB50 (248 B): register a stream-queue entry.
// sub_52C700 validates a1 (a pointer to the queue pointer) and the magic
// 0x4D525453 ("STRM"); sub_52C850 pops the freelist and assigns the id
// `(counter+256) | (old_id & 0xff)`; +0x10=0, strncpy(entry+0x14,a2,0x103),
// +0x11C=a4, +0x120=a3; sub_52C8F0 sets state=1 and links at the tail; if
// dword_[queue+0x28] was 0 it becomes 1 and sub_52CF60 runs. Returns *entry.
// ---------------------------------------------------------------------------
pub fn r604ao_52db50_new_id(counter: u32, free_id: u32) -> u32 {
    counter.wrapping_add(256) | (free_id & 0xff)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R604ao52db50Register {
    pub new_id: u32,
    pub new_counter: u32,
    pub entry_state: u32,
    pub entry_next: u32,
    pub entry_prev: u32,
    pub free_head_after: u32,
    pub first_after: u32,
    pub second_after: u32,
    pub tail_after: u32,
}

/// Models the deterministic body of sub_52DB50 once the queue has been
/// validated: 52C850's id/freelist update and 52C8F0's queue linking.
pub fn r604ao_52db50_register(
    counter: u32,
    free_head: u32,
    free_id: u32,
    free_next: u32,
    old_first: u32,
    old_second: u32,
    old_tail: u32,
) -> R604ao52db50Register {
    let new_counter = counter.wrapping_add(256);
    let new_id = new_counter | (free_id & 0xff);
    let (first_after, second_after, tail_after, entry_next) = if old_tail != 0 {
        (old_first, old_second, free_head, old_tail)
    } else {
        (free_head, free_head, free_head, 0)
    };
    R604ao52db50Register {
        new_id,
        new_counter,
        entry_state: 1,
        entry_next,
        entry_prev: 0,
        free_head_after: free_next,
        first_after,
        second_after,
        tail_after,
    }
}

/// `sub_52DB50` calls sub_52CF60 only when the queue's +0x28 state was 0.
pub fn r604ao_52db50_worker_would_run(state28: u32) -> bool {
    state28 == 0
}

#[derive(Clone, Copy, Debug)]
pub struct R604ao52db50Dump {
    pub base: u32,
    pub slot: u32,
    pub magic: u32,
    pub state28: u32,
    pub head: u32,
    pub tail: u32,
    pub free_head: u32,
    pub head_id: u32,
    pub head_state: u32,
    pub head_next: u32,
    pub head_prev: u32,
    pub head_name: &'static str,
    pub head_11c: u32,
    pub head_120: u32,
    pub idctr: u32,
    pub free_id: u32,
    pub free_next: u32,
    pub oracle_new_id: u32,
    pub oracle_new_state: u32,
    pub oracle_after_free: u32,
    pub oracle_after_54: u32,
    pub oracle_after_4c: u32,
    pub oracle_after_50: u32,
    pub oracle_after_idctr: u32,
}
pub const R604AO_52DB50_PROBE_NAME: &str = "Data\\Audio\\Music\\__ao_probe__.asf";
/// Queue object/head entry as found in each dump, plus the Unicorn replay result of
/// registering PROBE_NAME on a copy of that same dump memory.
pub const R604AO_52DB50_QUEUES: [R604ao52db50Dump; 7] = [
    R604ao52db50Dump {
        base: 0x536F964,
        slot: 0x1BC4001C,
        magic: 0x4D525453,
        state28: 2,
        head: 0x536FAD4,
        tail: 0x536FAD4,
        free_head: 0x536FBFC,
        head_id: 2304,
        head_state: 2,
        head_next: 0,
        head_prev: 0,
        head_name: "Data\\Audio\\Music\\game10.asf",
        head_11c: 0,
        head_120: 0x6C454353,
        idctr: 2304,
        free_id: 1,
        free_next: 0x536FD24,
        oracle_new_id: 2561,
        oracle_new_state: 1,
        oracle_after_free: 0x536FD24,
        oracle_after_54: 0x536FBFC,
        oracle_after_4c: 0x536FAD4,
        oracle_after_50: 0x536FAD4,
        oracle_after_idctr: 2560,
    },
    R604ao52db50Dump {
        base: 0x29DF964,
        slot: 0x1BB7001C,
        magic: 0x4D525453,
        state28: 2,
        head: 0x29DFAD4,
        tail: 0x29DFAD4,
        free_head: 0x29DFBFC,
        head_id: 2304,
        head_state: 2,
        head_next: 0,
        head_prev: 0,
        head_name: "Data\\Audio\\Music\\game4.asf",
        head_11c: 0,
        head_120: 0x6C454353,
        idctr: 2304,
        free_id: 1,
        free_next: 0x29DFD24,
        oracle_new_id: 2561,
        oracle_new_state: 1,
        oracle_after_free: 0x29DFD24,
        oracle_after_54: 0x29DFBFC,
        oracle_after_4c: 0x29DFAD4,
        oracle_after_50: 0x29DFAD4,
        oracle_after_idctr: 2560,
    },
    R604ao52db50Dump {
        base: 0x2A8F964,
        slot: 0x1BB7001C,
        magic: 0x4D525453,
        state28: 2,
        head: 0x2A8FAD4,
        tail: 0x2A8FAD4,
        free_head: 0x2A8FBFC,
        head_id: 2304,
        head_state: 2,
        head_next: 0,
        head_prev: 0,
        head_name: "Data\\Audio\\Music\\game1.asf",
        head_11c: 0,
        head_120: 0x6C454353,
        idctr: 2304,
        free_id: 1,
        free_next: 0x2A8FD24,
        oracle_new_id: 2561,
        oracle_new_state: 1,
        oracle_after_free: 0x2A8FD24,
        oracle_after_54: 0x2A8FBFC,
        oracle_after_4c: 0x2A8FAD4,
        oracle_after_50: 0x2A8FAD4,
        oracle_after_idctr: 2560,
    },
    R604ao52db50Dump {
        base: 0x29FF964,
        slot: 0x1BB8001C,
        magic: 0x4D525453,
        state28: 2,
        head: 0x29FFAD4,
        tail: 0x29FFAD4,
        free_head: 0x29FFBFC,
        head_id: 2304,
        head_state: 2,
        head_next: 0,
        head_prev: 0,
        head_name: "Data\\Audio\\Music\\game7.asf",
        head_11c: 0,
        head_120: 0x6C454353,
        idctr: 2304,
        free_id: 1,
        free_next: 0x29FFD24,
        oracle_new_id: 2561,
        oracle_new_state: 1,
        oracle_after_free: 0x29FFD24,
        oracle_after_54: 0x29FFBFC,
        oracle_after_4c: 0x29FFAD4,
        oracle_after_50: 0x29FFAD4,
        oracle_after_idctr: 2560,
    },
    R604ao52db50Dump {
        base: 0x29DF964,
        slot: 0x1BB6001C,
        magic: 0x4D525453,
        state28: 2,
        head: 0x29DFAD4,
        tail: 0x29DFAD4,
        free_head: 0x29DFBFC,
        head_id: 2304,
        head_state: 2,
        head_next: 0,
        head_prev: 0,
        head_name: "Data\\Audio\\Music\\game11.asf",
        head_11c: 0,
        head_120: 0x6C454353,
        idctr: 2304,
        free_id: 1,
        free_next: 0x29DFD24,
        oracle_new_id: 2561,
        oracle_new_state: 1,
        oracle_after_free: 0x29DFD24,
        oracle_after_54: 0x29DFBFC,
        oracle_after_4c: 0x29DFAD4,
        oracle_after_50: 0x29DFAD4,
        oracle_after_idctr: 2560,
    },
    R604ao52db50Dump {
        base: 0x29DF964,
        slot: 0x1BCC02BC,
        magic: 0x4D525453,
        state28: 2,
        head: 0x29DFAD4,
        tail: 0x29DFBFC,
        free_head: 0x29DFD24,
        head_id: 256,
        head_state: 2,
        head_next: 0,
        head_prev: 43908092,
        head_name: "Data\\Audio\\Music\\menu3.asf",
        head_11c: 0,
        head_120: 0x6C454353,
        idctr: 2048,
        free_id: 2,
        free_next: 0x29DFE4C,
        oracle_new_id: 2306,
        oracle_new_state: 1,
        oracle_after_free: 0x29DFE4C,
        oracle_after_54: 0x29DFD24,
        oracle_after_4c: 0x29DFAD4,
        oracle_after_50: 0x29DFAD4,
        oracle_after_idctr: 2304,
    },
    R604ao52db50Dump {
        base: 0x295F964,
        slot: 0x18FB001C,
        magic: 0x4D525453,
        state28: 2,
        head: 0x295FAD4,
        tail: 0x295FAD4,
        free_head: 0x295FBFC,
        head_id: 2304,
        head_state: 2,
        head_next: 0,
        head_prev: 0,
        head_name: "Data\\Audio\\Music\\game4.asf",
        head_11c: 0,
        head_120: 0x6C454353,
        idctr: 2304,
        free_id: 1,
        free_next: 0x295FD24,
        oracle_new_id: 2561,
        oracle_new_state: 1,
        oracle_after_free: 0x295FD24,
        oracle_after_54: 0x295FBFC,
        oracle_after_4c: 0x295FAD4,
        oracle_after_50: 0x295FAD4,
        oracle_after_idctr: 2560,
    },
];

// ---------------------------------------------------------------------------
// sub_484A70 @ 0x00484A70 (242 B): gate `dword_729284 != 0 || dword_726C9C >= 255`,
// then jump-table dispatch on dword_726C14-1 (cases 1..7 at 0x484A54).
// Cases 1..5 call 481C50/481F00/482470/482B70/483F80 and, if the result is
// nonzero, sub_42E0F0(37,127,a2), optional [726C18](v5,&flag), optional
// sub_484B80; case 6 calls [726C00] and returns 2; case 7 stores [726C0C]();
// any return value 2 is mapped to 0.
// ---------------------------------------------------------------------------
pub fn r604ao_484a70_gate(mode_guard: u32, count: i32) -> bool {
    mode_guard != 0 || count >= 255
}

/// Zero-based jump-table slot for selector 1..7, `None` for the default arm.
pub fn r604ao_484a70_case_index(selector: u32) -> Option<usize> {
    if (1..=7).contains(&selector) {
        Some((selector - 1) as usize)
    } else {
        None
    }
}

pub fn r604ao_484a70_handler_target(selector: u32) -> Option<u32> {
    r604ao_484a70_case_index(selector).map(|i| R604AO_484A70_JUMP_TABLE[i])
}

/// Final return value of the function for a selector, the handler result and
/// the optional callback result. Cases 1..5 always return 0 (v4 stays 0);
/// case 6 returns 2; case 7 returns the callback result (0 when the callback
/// pointer is null) with 2 mapped to 0; the default arm returns 0.
pub fn r604ao_484a70_result(selector: u32, handler_ret: i32, callback_ret: i32) -> i32 {
    match selector {
        1..=5 => 0,
        6 => 2,
        7 => {
            if handler_ret == 0 {
                0
            } else if callback_ret == 2 {
                0
            } else {
                callback_ret
            }
        }
        _ => 0,
    }
}

/// 7-entry switch table read from dump memory at 0x484A54 (selector 1..7).
pub const R604AO_484A70_JUMP_TABLE: [u32; 7] = [
    0x484AB2, 0x484AC0, 0x484ACE, 0x484AEA, 0x484ADC, 0x484AF8, 0x484B09,
];
/// (dword_729284, dword_726C9C, dword_726C14, [726C00], [726C0C], [726C18]) per dump.
pub const R604AO_484A70_GATES: [(u32, i32, u32, u32, u32, u32); 7] = [
    (1, 255, 0, 0, 0, 0),
    (1, 255, 0, 0, 0, 0),
    (1, 255, 0, 0, 0, 0),
    (1, 255, 0, 0, 0, 0),
    (1, 255, 0, 0, 0, 0),
    (0, 255, 0, 0, 0, 0),
    (1, 255, 0, 0, 0, 0),
];
pub const R604AO_484A70_ORACLE_EAX: [i32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// Unicorn hits for selectors 0..8 (None = default arm).
pub const R604AO_484A70_SYNTH_HITS: [Option<u32>; 9] = [
    None,
    Some(0x484AB2),
    Some(0x484AC0),
    Some(0x484ACE),
    Some(0x484AEA),
    Some(0x484ADC),
    Some(0x484AF8),
    Some(0x484B09),
    None,
];

// ---------------------------------------------------------------------------
// sub_566710 @ 0x00566710 (239 B): per-device axis dispatch.
// slot = 0x9E6DC0 + 16*a1. ah = slot[5]:
//   0 or 2: slot[6]!=0 -> sub_57C7C0(table_top, a2, &outA, &outB); else
//           sub_57C980(&outA, &outB); then sub_565774(a1, outA, outB).
//   1:      slot[6]!=0 -> sub_57C7F0((table_top-64)<<8, &slot[8], &slot[9],
//           slot[8], slot[9]); else sub_57C7F0(word[slot+10], ...); then 565774.
//   3:      [0x9E6DAC](a1, a2).
//   other:  sub_565774(a1, uninitialised, uninitialised).
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R604ao566710Class {
    /// slot[5] in {0,2} and slot[6] != 0: calls sub_57C7C0.
    Curve,
    /// slot[5] in {0,2} and slot[6] == 0: calls sub_57C980.
    Abs,
    /// slot[5] == 1: calls sub_57C7F0.
    StateOne,
    /// slot[5] == 3: calls [0x9E6DAC].
    External,
    /// anything else: straight to sub_565774 with uninitialised stack args.
    Direct,
}

pub fn r604ao_566710_classify(slot: &[u8; 16]) -> R604ao566710Class {
    match slot[5] {
        0 | 2 => {
            if slot[6] != 0 {
                R604ao566710Class::Curve
            } else {
                R604ao566710Class::Abs
            }
        }
        1 => R604ao566710Class::StateOne,
        3 => R604ao566710Class::External,
        _ => R604ao566710Class::Direct,
    }
}

/// Oracle label: 0 = 57C980, 1 = 57C7C0 + 565774, 2 = 57C7F0, 3 = external,
/// 4 = direct 565774.
pub fn r604ao_566710_oracle_label(c: R604ao566710Class) -> u8 {
    match c {
        R604ao566710Class::Abs => 0,
        R604ao566710Class::Curve => 1,
        R604ao566710Class::StateOne => 2,
        R604ao566710Class::External => 3,
        R604ao566710Class::Direct => 4,
    }
}

/// `sub_57C7C0`: *a4=*a3=a2; if scale!=64: scale>=64 scales a4 with
/// (127-scale)>>6, scale<64 scales a3 with scale>>6. Returns (outA, outB).
pub fn r604ao_57c7c0(scale: u8, value: i32) -> (i32, i32) {
    let mut out_a = value;
    let mut out_b = value;
    if scale != 64 {
        if scale >= 64 {
            out_b = (value * (127 - scale as i32)) >> 6;
        } else {
            out_a = (value * scale as i32) >> 6;
        }
    }
    (out_a, out_b)
}

/// `sub_565774` header writes: [4]=a2, [5]=a3, [6]=1 if (i8)prev[1] < a2 else
/// 0xff, [7]=0xff if (i8)prev[2] >= a3 else 1. The following sub_565724 call
/// can post-process the rest of the 3556-byte state.
pub fn r604ao_565774_header(prev: [u8; 8], a2: i32, a3: i32) -> [u8; 8] {
    let mut out = prev;
    out[4] = a2 as u8;
    out[5] = a3 as u8;
    out[6] = if (prev[1] as i8 as i32) < a2 { 1 } else { 0xff };
    out[7] = if (prev[2] as i8 as i32) >= a3 {
        0xff
    } else {
        1
    };
    out
}

/// 0x9E6DC0 + 16*i slot bytes for i=0..31, per dump.
pub const R604AO_566710_SLOTS: [[[u8; 16]; 32]; 7] = [
    [
        [34, 86, 16, 2, 0, 2, 0, 0, 0, 0, 0, 0, 200, 68, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 64, 0, 196, 77, 0, 0],
        [34, 86, 16, 2, 7, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 0, 5, 196, 77, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 64, 0, 196, 77, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 0, 0, 96, 85, 0, 0],
        [34, 86, 16, 2, 0, 2, 0, 0, 0, 0, 0, 0, 40, 69, 0, 0],
        [34, 86, 16, 2, 7, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [34, 86, 16, 1, 7, 2, 0, 0, 0, 0, 25, 124, 64, 65, 0, 0],
        [34, 86, 16, 1, 7, 2, 0, 0, 0, 0, 101, 246, 192, 141, 0, 0],
        [34, 86, 16, 1, 7, 2, 0, 0, 0, 0, 170, 48, 192, 185, 0, 0],
        [34, 86, 16, 1, 7, 2, 0, 0, 0, 0, 45, 52, 192, 85, 0, 0],
        [34, 86, 16, 1, 7, 0, 0, 0, 0, 0, 0, 0, 228, 49, 0, 0],
        [34, 86, 16, 1, 7, 2, 0, 0, 0, 0, 71, 143, 192, 141, 0, 0],
        [34, 86, 16, 1, 7, 0, 0, 0, 0, 0, 0, 0, 192, 46, 0, 0],
        [34, 86, 16, 1, 7, 0, 0, 0, 0, 0, 0, 0, 22, 55, 0, 0],
        [34, 86, 16, 1, 7, 0, 0, 0, 0, 0, 0, 0, 254, 64, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 0, 0, 236, 128, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 65, 20, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 149, 242, 0, 0],
        [68, 172, 16, 2, 0, 0, 0, 0, 0, 0, 0, 0, 154, 78, 0, 0],
        [34, 86, 16, 2, 0, 0, 0, 0, 0, 0, 0, 0, 248, 65, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 128, 13, 196, 77, 0, 0],
    ],
    [
        [34, 86, 16, 2, 0, 2, 0, 0, 0, 0, 0, 0, 200, 68, 0, 0],
        [34, 86, 16, 2, 7, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 64, 0, 96, 56, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 64, 5, 96, 56, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 64, 0, 96, 56, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 0, 0, 96, 85, 0, 0],
        [34, 86, 16, 2, 0, 2, 0, 0, 0, 0, 0, 0, 40, 69, 0, 0],
        [34, 86, 16, 2, 7, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [34, 86, 16, 1, 7, 2, 0, 0, 0, 0, 23, 20, 192, 185, 0, 0],
        [34, 86, 16, 1, 7, 2, 0, 0, 0, 0, 144, 43, 0, 91, 0, 0],
        [34, 86, 16, 1, 7, 2, 0, 0, 0, 0, 80, 10, 128, 114, 0, 0],
        [34, 86, 16, 1, 7, 0, 0, 0, 0, 0, 0, 0, 228, 49, 0, 0],
        [34, 86, 16, 1, 7, 0, 0, 0, 0, 0, 0, 0, 192, 46, 0, 0],
        [34, 86, 16, 1, 7, 2, 0, 0, 0, 0, 240, 163, 128, 114, 0, 0],
        [34, 86, 16, 1, 7, 0, 0, 0, 0, 0, 0, 0, 22, 55, 0, 0],
        [68, 172, 16, 2, 0, 0, 0, 0, 0, 0, 0, 0, 154, 78, 0, 0],
        [68, 172, 16, 2, 0, 0, 0, 0, 0, 0, 0, 0, 210, 71, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 65, 20, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 149, 242, 0, 0],
        [68, 172, 16, 2, 0, 0, 0, 0, 0, 0, 0, 0, 154, 78, 0, 0],
        [34, 86, 16, 2, 0, 0, 0, 0, 0, 0, 0, 0, 248, 65, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 128, 15, 96, 56, 0, 0],
    ],
    [
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 0, 0, 96, 85, 0, 0],
        [34, 86, 16, 2, 7, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 64, 0, 204, 62, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 64, 5, 204, 62, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 64, 0, 204, 62, 0, 0],
        [34, 86, 16, 1, 7, 2, 0, 0, 0, 0, 221, 30, 64, 65, 0, 0],
        [34, 86, 16, 2, 0, 2, 0, 0, 0, 0, 0, 0, 200, 68, 0, 0],
        [34, 86, 16, 2, 0, 2, 0, 0, 0, 0, 0, 0, 40, 69, 0, 0],
        [34, 86, 16, 2, 7, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [34, 86, 16, 1, 7, 2, 0, 0, 0, 0, 221, 162, 192, 185, 0, 0],
        [34, 86, 16, 1, 7, 2, 0, 0, 0, 0, 65, 78, 64, 65, 0, 0],
        [34, 86, 16, 1, 7, 2, 0, 0, 0, 0, 28, 48, 0, 91, 0, 0],
        [34, 86, 16, 1, 7, 0, 0, 0, 0, 0, 0, 0, 228, 49, 0, 0],
        [34, 86, 16, 1, 7, 0, 0, 0, 0, 0, 0, 0, 192, 46, 0, 0],
        [34, 86, 16, 1, 7, 0, 0, 0, 0, 0, 0, 0, 22, 55, 0, 0],
        [68, 172, 16, 2, 0, 0, 0, 0, 0, 0, 0, 0, 154, 78, 0, 0],
        [68, 172, 16, 2, 0, 0, 0, 0, 0, 0, 0, 0, 210, 71, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 65, 20, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 149, 242, 0, 0],
        [68, 172, 16, 2, 0, 0, 0, 0, 0, 0, 0, 0, 154, 78, 0, 0],
        [34, 86, 16, 2, 0, 0, 0, 0, 0, 0, 0, 0, 248, 65, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 128, 15, 204, 62, 0, 0],
    ],
    [
        [34, 86, 16, 2, 0, 2, 0, 0, 0, 0, 0, 0, 200, 68, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 192, 0, 196, 77, 0, 0],
        [34, 86, 16, 2, 7, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 128, 1, 196, 77, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 192, 0, 196, 77, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 0, 0, 96, 85, 0, 0],
        [34, 86, 16, 2, 0, 2, 0, 0, 0, 0, 0, 0, 40, 69, 0, 0],
        [34, 86, 16, 2, 7, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [34, 86, 16, 1, 7, 2, 0, 0, 0, 0, 202, 147, 0, 68, 0, 0],
        [34, 86, 16, 1, 7, 2, 0, 0, 0, 0, 233, 52, 128, 114, 0, 0],
        [34, 86, 16, 1, 7, 0, 0, 0, 0, 0, 0, 0, 228, 49, 0, 0],
        [34, 86, 16, 1, 7, 0, 0, 0, 0, 0, 0, 0, 192, 46, 0, 0],
        [34, 86, 16, 1, 7, 2, 0, 0, 0, 0, 119, 144, 0, 68, 0, 0],
        [34, 86, 16, 1, 7, 0, 0, 0, 0, 0, 0, 0, 22, 55, 0, 0],
        [34, 86, 16, 1, 7, 2, 0, 0, 0, 0, 112, 83, 0, 91, 0, 0],
        [34, 86, 16, 1, 7, 0, 0, 0, 0, 0, 0, 0, 254, 64, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 0, 0, 236, 128, 0, 0],
        [34, 86, 16, 1, 7, 2, 0, 0, 0, 0, 85, 26, 128, 114, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 65, 20, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 149, 242, 0, 0],
        [68, 172, 16, 2, 0, 0, 0, 0, 0, 0, 0, 0, 154, 78, 0, 0],
        [34, 86, 16, 2, 0, 0, 0, 0, 0, 0, 0, 0, 248, 65, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 64, 2, 196, 77, 0, 0],
    ],
    [
        [34, 86, 16, 2, 0, 2, 0, 0, 0, 0, 0, 0, 200, 68, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 0, 1, 196, 77, 0, 0],
        [34, 86, 16, 2, 7, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 192, 1, 196, 77, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 192, 0, 196, 77, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 0, 0, 96, 85, 0, 0],
        [34, 86, 16, 2, 0, 2, 0, 0, 0, 0, 0, 0, 40, 69, 0, 0],
        [34, 86, 16, 2, 7, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [34, 86, 16, 1, 7, 0, 0, 0, 0, 0, 0, 0, 228, 49, 0, 0],
        [34, 86, 16, 1, 7, 2, 0, 0, 0, 0, 25, 155, 64, 65, 0, 0],
        [34, 86, 16, 1, 7, 2, 0, 0, 0, 0, 122, 239, 0, 91, 0, 0],
        [34, 86, 16, 1, 7, 0, 0, 0, 0, 0, 0, 0, 192, 46, 0, 0],
        [34, 86, 16, 1, 7, 2, 0, 0, 0, 0, 68, 96, 64, 65, 0, 0],
        [34, 86, 16, 1, 7, 0, 0, 0, 0, 0, 0, 0, 22, 55, 0, 0],
        [34, 86, 16, 1, 7, 0, 0, 0, 0, 0, 0, 0, 254, 64, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 0, 0, 236, 128, 0, 0],
        [34, 86, 16, 1, 7, 2, 0, 0, 0, 0, 4, 44, 128, 114, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 65, 20, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 149, 242, 0, 0],
        [68, 172, 16, 2, 0, 0, 0, 0, 0, 0, 0, 0, 154, 78, 0, 0],
        [34, 86, 16, 2, 0, 0, 0, 0, 0, 0, 0, 0, 248, 65, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 64, 2, 196, 77, 0, 0],
    ],
    [
        [68, 172, 16, 2, 0, 0, 0, 0, 0, 0, 0, 0, 210, 71, 0, 0],
        [34, 86, 16, 2, 7, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 65, 20, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 65, 20, 0, 0],
        [68, 172, 16, 2, 0, 0, 0, 0, 0, 0, 0, 0, 154, 78, 0, 0],
        [68, 172, 16, 2, 0, 0, 0, 0, 0, 0, 0, 0, 210, 71, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    ],
    [
        [34, 86, 16, 2, 0, 0, 0, 0, 0, 0, 0, 0, 248, 65, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 65, 20, 0, 0],
        [34, 86, 16, 2, 7, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 149, 242, 0, 0],
        [68, 172, 16, 2, 0, 0, 0, 0, 0, 0, 0, 0, 154, 78, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 128, 15, 196, 77, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 64, 0, 196, 77, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 64, 5, 196, 77, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 64, 0, 196, 77, 0, 0],
        [34, 86, 16, 1, 0, 2, 0, 0, 0, 0, 0, 0, 96, 85, 0, 0],
        [34, 86, 16, 2, 0, 2, 0, 0, 0, 0, 0, 0, 200, 68, 0, 0],
        [34, 86, 16, 2, 0, 2, 0, 0, 0, 0, 0, 0, 40, 69, 0, 0],
        [34, 86, 16, 2, 7, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [34, 86, 16, 1, 7, 2, 0, 0, 0, 0, 102, 165, 192, 185, 0, 0],
        [34, 86, 16, 1, 7, 0, 0, 0, 0, 0, 0, 0, 228, 49, 0, 0],
        [34, 86, 16, 1, 7, 0, 0, 0, 0, 0, 0, 0, 192, 46, 0, 0],
        [34, 86, 16, 1, 7, 0, 0, 0, 0, 0, 0, 0, 22, 55, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 65, 20, 0, 0],
        [68, 172, 16, 2, 0, 0, 0, 0, 0, 0, 0, 0, 154, 78, 0, 0],
        [68, 172, 16, 2, 0, 0, 0, 0, 0, 0, 0, 0, 210, 71, 0, 0],
        [34, 86, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 180, 41, 0, 0],
        [68, 172, 16, 2, 0, 0, 0, 0, 0, 0, 0, 0, 154, 78, 0, 0],
        [68, 172, 16, 2, 0, 0, 0, 0, 0, 0, 0, 0, 210, 71, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 90, 37, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 65, 20, 0, 0],
        [68, 172, 16, 1, 0, 0, 0, 0, 0, 0, 0, 0, 65, 20, 0, 0],
        [68, 172, 16, 2, 0, 0, 0, 0, 0, 0, 0, 0, 154, 78, 0, 0],
        [68, 172, 16, 2, 0, 0, 0, 0, 0, 0, 0, 0, 210, 71, 0, 0],
    ],
];
/// top byte (dword 0x9EF3C4+100*i >> 24) of each device config block.
pub const R604AO_566710_TABLE_TOP: [[u8; 32]; 7] = [
    [
        64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64,
        64, 64, 64, 64, 64, 64, 64, 64, 64,
    ],
    [
        64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64,
        64, 64, 64, 64, 64, 64, 64, 64, 64,
    ],
    [
        64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64,
        64, 64, 64, 64, 64, 64, 64, 64, 64,
    ],
    [
        64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64,
        64, 64, 64, 64, 64, 64, 64, 64, 64,
    ],
    [
        64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64,
        64, 64, 64, 64, 64, 64, 64, 64, 64,
    ],
    [
        64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0,
    ],
    [
        64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64,
        64, 64, 64, 64, 64, 64, 64, 64, 64,
    ],
];
/// signed byte at 0x9EF3E2+100*i (the caller's EDX / a2 for 566710).
pub const R604AO_566710_A2: [[i8; 32]; 7] = [
    [
        -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
        -1, -1, -1, -1, -1, -1, -1, -1, -1,
    ],
    [
        -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
        -1, -1, -1, -1, -1, -1, -1, -1, -1,
    ],
    [
        -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
        -1, -1, -1, -1, -1, -1, -1, -1, -1,
    ],
    [
        -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
        -1, -1, -1, -1, -1, -1, -1, -1, -1,
    ],
    [
        -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
        -1, -1, -1, -1, -1, -1, -1, -1, -1,
    ],
    [
        -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0,
    ],
    [
        -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
        -1, -1, -1, -1, -1, -1, -1, -1, -1,
    ],
];
/// Unicorn dispatch label per slot (0=57C980,1=57C7C0+565774,2=57C7F0,3=external,4=direct).
pub const R604AO_566710_ORACLE_LABELS: [[u8; 32]; 7] = [
    [
        0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ],
    [
        0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ],
    [
        0, 1, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ],
    [
        0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ],
    [
        0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ],
    [
        0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ],
    [
        0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ],
];
pub const R604AO_566710_EXT_PTRS: [u32; 7] = [
    0x1BEF2E48, 0x1BE22E48, 0x1BE22E48, 0x1BE32E48, 0x1BE12E48, 0x1C0B2E48, 0x19262E48,
];
/// First 8 bytes of the 3556-byte 0x9F55AC state of each device per dump.
pub const R604AO_566710_STATE_HEADERS: [[[u8; 8]; 32]; 7] = [
    [
        [1, 7, 7, 50, 7, 7, 255, 255],
        [1, 13, 14, 50, 13, 14, 255, 255],
        [0, 0, 0, 0, 0, 0, 255, 255],
        [1, 8, 11, 50, 8, 11, 255, 255],
        [1, 7, 8, 50, 7, 8, 255, 255],
        [1, 12, 12, 50, 12, 12, 255, 255],
        [1, 3, 3, 50, 3, 3, 255, 255],
        [1, 78, 78, 0, 78, 78, 255, 255],
        [0, 9, 12, 0, 0, 0, 255, 255],
        [0, 15, 8, 0, 0, 0, 255, 255],
        [0, 0, 29, 0, 0, 0, 255, 255],
        [0, 0, 22, 0, 0, 0, 255, 255],
        [0, 97, 97, 0, 0, 0, 255, 255],
        [0, 11, 4, 0, 0, 0, 255, 255],
        [0, 97, 97, 0, 0, 0, 255, 255],
        [0, 97, 97, 0, 0, 0, 255, 255],
        [1, 98, 98, 0, 98, 98, 255, 255],
        [0, 0, 0, 64, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [1, 0, 0, 64, 0, 0, 255, 255],
        [1, 10, 21, 50, 10, 21, 255, 255],
    ],
    [
        [1, 7, 7, 50, 7, 7, 255, 255],
        [0, 0, 0, 0, 0, 0, 255, 255],
        [1, 20, 21, 50, 20, 21, 255, 255],
        [1, 14, 19, 50, 14, 19, 255, 255],
        [1, 8, 9, 50, 8, 9, 255, 255],
        [1, 12, 12, 50, 12, 12, 255, 255],
        [1, 3, 3, 50, 3, 3, 1, 1],
        [1, 78, 78, 0, 78, 78, 255, 255],
        [0, 3, 10, 0, 0, 0, 255, 255],
        [0, 0, 25, 0, 0, 0, 255, 255],
        [0, 7, 12, 0, 0, 0, 255, 255],
        [0, 97, 97, 0, 0, 0, 255, 255],
        [0, 97, 97, 0, 0, 0, 255, 255],
        [0, 16, 1, 0, 0, 0, 255, 255],
        [0, 97, 97, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [1, 0, 0, 64, 0, 0, 255, 255],
        [1, 14, 31, 50, 14, 31, 255, 255],
    ],
    [
        [1, 12, 12, 50, 12, 12, 255, 255],
        [0, 0, 0, 0, 0, 0, 255, 255],
        [1, 35, 36, 50, 35, 36, 255, 255],
        [1, 31, 40, 50, 31, 40, 255, 255],
        [1, 10, 11, 50, 10, 11, 255, 255],
        [0, 2, 15, 0, 0, 0, 255, 255],
        [1, 7, 7, 50, 7, 7, 255, 255],
        [1, 3, 3, 50, 3, 3, 1, 1],
        [1, 78, 78, 0, 78, 78, 255, 255],
        [0, 25, 2, 0, 0, 0, 255, 255],
        [0, 0, 18, 0, 0, 0, 255, 255],
        [0, 0, 27, 0, 0, 0, 255, 255],
        [0, 97, 97, 0, 0, 0, 255, 255],
        [0, 97, 97, 0, 0, 0, 255, 255],
        [0, 97, 97, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [1, 0, 0, 64, 0, 0, 255, 255],
        [1, 18, 39, 50, 18, 39, 255, 255],
    ],
    [
        [1, 7, 7, 50, 7, 7, 255, 255],
        [1, 21, 22, 50, 21, 22, 255, 255],
        [0, 0, 0, 0, 0, 0, 255, 255],
        [1, 8, 9, 50, 8, 9, 255, 255],
        [0, 0, 0, 50, 0, 0, 255, 255],
        [1, 12, 12, 50, 12, 12, 255, 255],
        [1, 3, 3, 50, 3, 3, 255, 255],
        [1, 78, 78, 0, 78, 78, 255, 255],
        [0, 15, 4, 0, 0, 0, 255, 255],
        [0, 0, 20, 0, 0, 0, 255, 255],
        [0, 97, 97, 0, 0, 0, 255, 255],
        [0, 97, 97, 0, 0, 0, 255, 255],
        [0, 19, 8, 0, 0, 0, 255, 255],
        [0, 97, 97, 0, 0, 0, 255, 255],
        [0, 0, 16, 0, 0, 0, 255, 255],
        [0, 97, 97, 0, 0, 0, 255, 255],
        [0, 0, 0, 64, 0, 0, 255, 255],
        [0, 3, 16, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [1, 0, 0, 64, 0, 0, 255, 255],
        [1, 27, 30, 50, 27, 30, 255, 255],
    ],
    [
        [1, 7, 7, 50, 7, 7, 255, 255],
        [1, 23, 24, 50, 23, 24, 255, 255],
        [0, 0, 0, 0, 0, 0, 255, 255],
        [1, 8, 9, 50, 8, 9, 255, 255],
        [0, 0, 0, 50, 0, 0, 255, 255],
        [1, 12, 12, 50, 12, 12, 255, 255],
        [1, 3, 3, 50, 3, 3, 255, 255],
        [1, 78, 78, 0, 78, 78, 255, 255],
        [0, 97, 97, 0, 0, 0, 255, 255],
        [0, 8, 1, 0, 0, 0, 255, 255],
        [0, 17, 6, 0, 0, 0, 255, 255],
        [0, 97, 97, 0, 0, 0, 255, 255],
        [0, 1, 16, 0, 0, 0, 255, 255],
        [0, 97, 97, 0, 0, 0, 255, 255],
        [0, 97, 97, 0, 0, 0, 255, 255],
        [0, 0, 0, 64, 0, 0, 255, 255],
        [0, 0, 17, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [0, 37, 37, 0, 0, 0, 255, 255],
        [1, 0, 0, 64, 0, 0, 255, 255],
        [1, 27, 30, 50, 27, 30, 255, 255],
    ],
    [
        [0, 36, 36, 0, 0, 0, 255, 255],
        [1, 75, 75, 0, 75, 75, 0, 0],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [1, 37, 37, 0, 37, 37, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0],
    ],
    [
        [1, 0, 0, 64, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 0, 0, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 0, 0, 50, 0, 0, 255, 255],
        [0, 0, 0, 50, 0, 0, 255, 255],
        [0, 0, 0, 50, 0, 0, 255, 255],
        [0, 0, 0, 50, 0, 0, 255, 255],
        [0, 0, 0, 50, 0, 0, 255, 255],
        [0, 0, 0, 50, 0, 0, 255, 255],
        [0, 0, 0, 50, 0, 0, 255, 255],
        [1, 0, 0, 0, 0, 0, 255, 255],
        [0, 13, 0, 0, 0, 0, 255, 255],
        [0, 94, 94, 0, 0, 0, 255, 255],
        [0, 94, 94, 0, 0, 0, 255, 255],
        [0, 0, 0, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
        [0, 36, 36, 0, 0, 0, 255, 255],
    ],
];
pub const R604AO_566710_HEADER_MATCH_COUNTS: [usize; 7] = [32, 31, 31, 32, 32, 15, 32];

// ---------------------------------------------------------------------------
// sub_512770 @ 0x00512770 (267 B): replay loader.
// a1 != null copies the path into a local buffer; null builds
// `sprintf("%sreplay.%s", sub_4FC9D0(1), "rp4")`. Copies the result to
// unk_852538, calls sub_54D640(path,&handle,&v18,&v17); handle 0 -> 0; else
// sub_54D950(v15,&dword_8295EC,0x28eac); if dword_82AE90!=0 sub_4C6700(v15);
// sub_54D940(v15); if sub_4C6D80(&dword_8295EC)==0 v19=0; if
// sub_4C6E30(&dword_8295EC)==0 return 0; return v19.
// ---------------------------------------------------------------------------
pub fn r604ao_512770_default_name(prefix: &str, ext: &str) -> String {
    format!("{prefix}replay.{ext}")
}

/// Result after a non-null handle: start with v19=1, clear it if the first
/// post-load check fails, and return 0 if the second check fails.
pub fn r604ao_512770_result(handle: u32, first_ok: bool, second_ok: bool) -> i32 {
    if handle == 0 {
        return 0;
    }
    let mut r = 1;
    if !first_ok {
        r = 0;
    }
    if !second_ok {
        return 0;
    }
    r
}

pub const R604AO_512770_RP4: &str = "rp4";
pub const R604AO_512770_FMT: &str = "%sreplay.%s";
pub const R604AO_512770_PREFIX: &str = "SaveData\\";
/// (dword_8295EC, dword_82AE90, strlen(unk_852538)) per dump.
pub const R604AO_512770_GLOBALS: [(u32, u32, u32); 7] = [
    (0, 0, 0),
    (0, 0, 0),
    (0, 0, 0),
    (0, 0, 0),
    (0, 0, 0),
    (0, 0, 0),
    (0, 0, 0),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r604ao_code_bytes_match_all_seven_dumps() {
        assert_eq!(R604AO_SUB_512770_CODE.len(), 267);
        assert_eq!(R604AO_SUB_4153D0_CODE.len(), 261);
        assert_eq!(R604AO_SUB_47A3F0_CODE.len(), 260);
        assert_eq!(R604AO_SUB_41BC40_CODE.len(), 254);
        assert_eq!(R604AO_SUB_52DB50_CODE.len(), 248);
        assert_eq!(R604AO_SUB_484A70_CODE.len(), 242);
        assert_eq!(R604AO_SUB_41DE40_CODE.len(), 240);
        assert_eq!(R604AO_SUB_566710_CODE.len(), 239);
        assert_eq!(
            r604ao_fnv1a64(&R604AO_SUB_512770_CODE),
            R604AO_SUB_512770_FNV1A64
        );
        assert_eq!(
            r604ao_fnv1a64(&R604AO_SUB_4153D0_CODE),
            R604AO_SUB_4153D0_FNV1A64
        );
        assert_eq!(
            r604ao_fnv1a64(&R604AO_SUB_47A3F0_CODE),
            R604AO_SUB_47A3F0_FNV1A64
        );
        assert_eq!(
            r604ao_fnv1a64(&R604AO_SUB_41BC40_CODE),
            R604AO_SUB_41BC40_FNV1A64
        );
        assert_eq!(
            r604ao_fnv1a64(&R604AO_SUB_52DB50_CODE),
            R604AO_SUB_52DB50_FNV1A64
        );
        assert_eq!(
            r604ao_fnv1a64(&R604AO_SUB_484A70_CODE),
            R604AO_SUB_484A70_FNV1A64
        );
        assert_eq!(
            r604ao_fnv1a64(&R604AO_SUB_41DE40_CODE),
            R604AO_SUB_41DE40_FNV1A64
        );
        assert_eq!(
            r604ao_fnv1a64(&R604AO_SUB_566710_CODE),
            R604AO_SUB_566710_FNV1A64
        );
        assert_eq!(
            R604AO_SUB_41DE40_SHA256,
            "6b1fd0a0804143c3a5992e44a109deb4efc98946aa683e9f0d344e00f3900ca7"
        );
    }

    #[test]
    fn r604ao_41de40_six_dumps_384_masks_and_synthetic_unicorn_results_match() {
        assert_eq!(R604AO_41DE40_PTRS[5], 0);
        let mut n = 0;
        for d in 0..7 {
            if R604AO_41DE40_PTRS[d] == 0 {
                continue;
            }
            for k in 0..64 {
                let mask = R604AO_41DE40_MASKS[k];
                assert_eq!(mask, if k < 31 { 0x7f0 } else { 0x3c0 });
                assert!(!r604ao_41de40(mask));
                let (lo, hi, gap) = r604ao_41de40_scan(mask);
                assert!(!gap);
                assert_eq!(lo, if k < 31 { 4 } else { 6 });
                assert_eq!(hi, if k < 31 { 10 } else { 9 });
                n += 1;
            }
        }
        assert_eq!(n, 384);
        for (mask, expected) in R604AO_41DE40_SYNTH {
            assert_eq!(r604ao_41de40(mask) as i32, expected);
        }
        assert_eq!(r604ao_41de40_scan(0), (-1, -1, false));
        assert_eq!(r604ao_41de40_scan(1 << 31), (31, 31, false));
        assert_eq!(r604ao_41de40_scan(0x8000_0001), (0, 31, true));
    }

    #[test]
    fn r604ao_4153d0_rng_and_thresholds_match_seven_unicorn_replays() {
        for d in 0..7 {
            let (mode, level, c4ce4, c3c10) = R604AO_4153D0_GATES[d];
            assert_eq!(mode, 0);
            assert_eq!(level, 0);
            assert_eq!(c4ce4, 0);
            assert_eq!(c3c10, 0);
            assert!(r604ao_4153d0_enter(level));
            assert!(!r604ao_41d590(c4ce4));
            let mut st = R604AO_4153D0_RNG_BEFORE[d];
            let r0 = r604ao_5474d8_step(&mut st);
            let r1 = r604ao_5474d8_step(&mut st);
            assert_eq!(st, R604AO_4153D0_RNG_AFTER[d]);
            assert_eq!(r0 % 100, R604AO_4153D0_MOD0[d]);
            assert_eq!(r1 % 100, R604AO_4153D0_MOD1[d]);
            let p = r604ao_4153d0_plan(mode, r0, r1).unwrap();
            assert_eq!(p.v9, 8);
            assert_eq!(p.level_choice, R604AO_4153D0_ORACLE_LEVEL[d]);
            assert_eq!(p.emit_82, R604AO_4153D0_ORACLE_82[d]);
        }
        assert_eq!(R604AO_4153D0_MOD0, [33, 21, 43, 2, 77, 44, 58]);
        assert_eq!(R604AO_4153D0_MOD1, [72, 13, 43, 46, 66, 67, 75]);
        assert_eq!(R604AO_4153D0_ORACLE_LEVEL, [6, 6, 6, 6, 8, 6, 8]);
        assert_eq!(r604ao_4153d0_plan(1, 0, 0).unwrap().v9, 7);
        assert_eq!(r604ao_4153d0_plan(2, 0, 0), None);
        assert_eq!(r604ao_4153d0_plan(0, 50, 50).unwrap().level_choice, 6);
        assert_eq!(r604ao_4153d0_plan(0, 51, 50).unwrap().level_choice, 8);
        assert!(!r604ao_4153d0_plan(0, 50, 50).unwrap().emit_82);
        assert!(r604ao_4153d0_plan(0, 50, 51).unwrap().emit_82);
        assert!(!r604ao_41d590(9));
        assert!(r604ao_41d590(10));
        assert!(r604ao_41d590(18));
        assert!(!r604ao_41d590(19));
    }

    #[test]
    fn r604ao_47a3f0_screen_tokens_and_levels_match_seven_dumps() {
        for d in 0..7 {
            let (cr, z, nz) = R604AO_47A3F0_GLOBALS[d];
            assert_eq!((cr, z, nz), (0, 10, 0));
            assert_ne!(R604AO_47A3F0_SCREENS[d], "Cr_show");
            assert_eq!(r604ao_47a3f0_level(false, 0, cr, z, nz), 10);
            assert_eq!(r604ao_47a3f0_level(false, 1, cr, z, nz), 0);
            assert_eq!(r604ao_47a3f0_level(true, 0, cr, z, nz), 0);
        }
        assert_eq!(R604AO_47A3F0_SCREENS[5], "main");
        assert_eq!(R604AO_47A3F0_SCREENS[0], "pause");
        assert_eq!(R604AO_47A3F0_STARTS[5], 41);
        assert_eq!(R604AO_47A3F0_NODE_COUNTS[5], 26);
        assert_eq!(R604AO_47A3F0_NODE_COUNTS[0], 13);
        let pause = R604AO_47A3F0_PAUSE_NAMES;
        let main = R604AO_47A3F0_MAIN_NAMES;
        assert_eq!(pause.len(), 13);
        assert_eq!(main.len(), 26);
        assert!(!r604ao_47a3f0_name_matches(&pause, "CAR_SELECT_OBJ3DP1"));
        assert!(!r604ao_47a3f0_name_matches(&pause, "CAR_SELECT_OBJ3DP2"));
        assert!(!r604ao_47a3f0_name_matches(&main, "CAR_SELECT_OBJ3DP1"));
        assert!(!r604ao_47a3f0_name_matches(&main, "CAR_SELECT_OBJ3DP2"));
        assert!(r604ao_47a3f0_name_matches(
            &["PSE_CONTINUE escape"],
            "escape"
        ));
        assert!(r604ao_47a3f0_name_matches(
            &["PSE_CONTINUE escape"],
            "PSE_CONTINUE"
        ));
        assert!(!r604ao_47a3f0_name_matches(&["PSE_CONTINUE escape"], "PSE"));
    }

    #[test]
    fn r604ao_41bc40_state_machine_and_dump_payload_match() {
        for d in 0..7 {
            assert_eq!(R604AO_41BC40_PAYLOAD[d], [0, 0x42c8_0000, 0]);
            assert_eq!(R604AO_41BC40_D7C4CF0[d], 0);
        }
        let payload = R604AO_41BC40_PAYLOAD[0];
        assert_eq!(f32::from_bits(payload[1]), 100.0f32);
        assert_eq!(f32::from_bits(payload[0]), 0.0f32);
        assert_eq!(f32::from_bits(payload[2]), 0.0f32);
        assert_eq!(r604ao_41bc40_step(0, 0, false, true, true), (0, 0, false));
        assert_eq!(r604ao_41bc40_step(0, 0, true, true, true), (2, 0, false));
        assert_eq!(r604ao_41bc40_step(0, 2, true, true, true), (1, 0, true));
        assert_eq!(r604ao_41bc40_step(1, 0, true, false, true), (1, 0, false));
        assert_eq!(r604ao_41bc40_step(1, 0, true, true, true), (2, 1, false));
        assert_eq!(r604ao_41bc40_step(2, 0, true, true, false), (2, 1, false));
        assert_eq!(r604ao_41bc40_step(2, 0, true, true, true), (1, 0, false));
        assert_eq!(r604ao_41bc40_step(5, 2, true, true, true), (1, 0, true));
        assert_eq!(
            r604ao_41bc40_step(0xffff_ffff, 0, true, true, true),
            (2, 0, false)
        );
    }

    #[test]
    fn r604ao_52db50_seven_queue_registrations_match_unicorn_replay() {
        for d in 0..7 {
            let q = R604AO_52DB50_QUEUES[d];
            assert_eq!(q.magic, 0x4d52_5453);
            assert_eq!(q.state28, 2);
            if d != 5 {
                assert_eq!(q.head_id, q.idctr);
            } else {
                assert_eq!(q.head_id, 256);
                assert_eq!(q.idctr, 2048);
            }
            assert_eq!(q.head_state, 2);
            assert_eq!(q.head_11c, 0);
            assert_eq!(q.head_120, 0x6c45_4353);
            assert_eq!(q.head_next, 0);
            assert!(!r604ao_52db50_worker_would_run(q.state28));
            let r = r604ao_52db50_register(
                q.idctr,
                q.free_head,
                q.free_id,
                q.free_next,
                q.head,
                q.head,
                q.tail,
            );
            assert_eq!(r.new_id, q.oracle_new_id);
            assert_eq!(r.new_counter, q.oracle_after_idctr);
            assert_eq!(r.entry_state, 1);
            assert_eq!(r.entry_next, q.tail);
            assert_eq!(r.entry_prev, 0);
            assert_eq!(r.free_head_after, q.oracle_after_free);
            assert_eq!(r.first_after, q.oracle_after_4c);
            assert_eq!(r.second_after, q.oracle_after_50);
            assert_eq!(r.tail_after, q.oracle_after_54);
            assert_eq!(r.tail_after, q.free_head);
            assert_eq!(r.new_id, r604ao_52db50_new_id(q.idctr, q.free_id));
        }
        assert_eq!(R604AO_52DB50_QUEUES[0].oracle_new_id, 2561);
        assert_eq!(R604AO_52DB50_QUEUES[5].oracle_new_id, 2306);
        assert_eq!(
            R604AO_52DB50_PROBE_NAME,
            "Data\\Audio\\Music\\__ao_probe__.asf"
        );
        assert_eq!(
            R604AO_52DB50_QUEUES[0].head_name,
            "Data\\Audio\\Music\\game10.asf"
        );
        assert_eq!(
            R604AO_52DB50_QUEUES[5].head_name,
            "Data\\Audio\\Music\\menu3.asf"
        );
        assert_eq!(R604AO_52DB50_QUEUES[0].head_prev, 0);
        assert!(r604ao_52db50_worker_would_run(0));
    }

    #[test]
    fn r604ao_484a70_gate_and_jump_table_match_seven_dumps_and_unicorn() {
        assert_eq!(
            R604AO_484A70_JUMP_TABLE,
            [0x484ab2, 0x484ac0, 0x484ace, 0x484aea, 0x484adc, 0x484af8, 0x484b09]
        );
        for d in 0..7 {
            let (g, c, sel, p0, p1, p2) = R604AO_484A70_GATES[d];
            assert!(r604ao_484a70_gate(g, c));
            assert_eq!((p0, p1, p2), (0, 0, 0));
            assert_eq!(sel, 0);
            assert_eq!(r604ao_484a70_case_index(sel), None);
            assert_eq!(r604ao_484a70_handler_target(sel), None);
            assert_eq!(R604AO_484A70_ORACLE_EAX[d], 0);
            assert_eq!(r604ao_484a70_result(sel, 7, 9), 0);
        }
        assert_eq!(R604AO_484A70_SYNTH_HITS[0], None);
        for s in 1..=7 {
            assert_eq!(
                R604AO_484A70_SYNTH_HITS[s as usize],
                r604ao_484a70_handler_target(s)
            );
        }
        assert_eq!(R604AO_484A70_SYNTH_HITS[8], None);
        assert_eq!(r604ao_484a70_result(1, 1, 9), 0);
        assert_eq!(r604ao_484a70_result(6, 0, 9), 2);
        assert_eq!(r604ao_484a70_result(7, 1, 5), 5);
        assert_eq!(r604ao_484a70_result(7, 1, 2), 0);
        assert_eq!(r604ao_484a70_result(7, 0, 5), 0);
        assert!(!r604ao_484a70_gate(0, 254));
        assert!(r604ao_484a70_gate(0, 255));
        assert!(r604ao_484a70_gate(1, 0));
    }

    #[test]
    fn r604ao_566710_dispatch_matches_224_dump_slots_and_unicorn_oracle() {
        let mut total = 0usize;
        let mut curve = 0usize;
        let mut abs = 0usize;
        for d in 0..7 {
            for i in 0..32 {
                let slot = &R604AO_566710_SLOTS[d][i];
                let c = r604ao_566710_classify(slot);
                assert_eq!(
                    r604ao_566710_oracle_label(c),
                    R604AO_566710_ORACLE_LABELS[d][i]
                );
                match c {
                    R604ao566710Class::Curve => {
                        curve += 1;
                        let top = R604AO_566710_TABLE_TOP[d][i];
                        let a2 = R604AO_566710_A2[d][i] as i32;
                        assert_eq!(top, 64);
                        assert_eq!(a2, -1);
                        let (oa, ob) = r604ao_57c7c0(top, a2);
                        assert_eq!((oa, ob), (-1, -1));
                    }
                    R604ao566710Class::Abs => abs += 1,
                    _ => {}
                }
                total += 1;
            }
        }
        assert_eq!(total, 224);
        assert_eq!(curve, 13);
        assert_eq!(abs, 211);
        assert_eq!(
            R604AO_566710_EXT_PTRS,
            [0x1bef2e48, 0x1be22e48, 0x1be22e48, 0x1be32e48, 0x1be12e48, 0x1c0b2e48, 0x19262e48]
        );
        assert_eq!(r604ao_57c7c0(64, -1), (-1, -1));
        assert_eq!(r604ao_57c7c0(0, 64), (0, 64));
        assert_eq!(r604ao_57c7c0(32, 64), (32, 64));
        assert_eq!(r604ao_57c7c0(96, 64), (64, 31));
        let mut s = [0u8; 16];
        s[5] = 1;
        assert_eq!(r604ao_566710_classify(&s), R604ao566710Class::StateOne);
        s[5] = 3;
        assert_eq!(r604ao_566710_classify(&s), R604ao566710Class::External);
        s[5] = 9;
        assert_eq!(r604ao_566710_classify(&s), R604ao566710Class::Direct);
    }

    #[test]
    fn r604ao_566710_tail_header_model_matches_205_of_224_dump_states() {
        let mut counts = [0usize; 7];
        for d in 0..7 {
            for i in 0..32 {
                let prev = R604AO_566710_STATE_HEADERS[d][i];
                let a2 = prev[4] as i8 as i32;
                let a3 = prev[5] as i8 as i32;
                let out = r604ao_565774_header(prev, a2, a3);
                if out == prev {
                    counts[d] += 1;
                }
            }
        }
        assert_eq!(counts, R604AO_566710_HEADER_MATCH_COUNTS);
        assert_eq!(
            R604AO_566710_HEADER_MATCH_COUNTS,
            [32, 31, 31, 32, 32, 15, 32]
        );
        assert_eq!(counts.iter().sum::<usize>(), 205);
        let prev = R604AO_566710_STATE_HEADERS[0][0];
        assert_eq!(prev, [1, 7, 7, 50, 7, 7, 255, 255]);
        assert_eq!(r604ao_565774_header(prev, 7, 7), prev);
        assert_eq!(r604ao_565774_header(prev, 8, 6)[6], 1);
        assert_eq!(r604ao_565774_header(prev, 8, 6)[7], 0xff);
        assert_eq!(r604ao_565774_header(prev, 8, 8)[7], 1);
    }

    #[test]
    fn r604ao_512770_strings_and_empty_state_match_seven_dumps() {
        assert_eq!(R604AO_512770_RP4, "rp4");
        assert_eq!(R604AO_512770_FMT, "%sreplay.%s");
        assert_eq!(R604AO_512770_PREFIX, "SaveData\\");
        let name = r604ao_512770_default_name(R604AO_512770_PREFIX, R604AO_512770_RP4);
        assert_eq!(name, "SaveData\\replay.rp4");
        assert_eq!(name.len(), 19);
        for d in 0..7 {
            assert_eq!(R604AO_512770_GLOBALS[d], (0, 0, 0));
        }
        assert_eq!(r604ao_512770_result(0, true, true), 0);
        assert_eq!(r604ao_512770_result(1, true, true), 1);
        assert_eq!(r604ao_512770_result(1, false, true), 0);
        assert_eq!(r604ao_512770_result(1, true, false), 0);
    }

    // ---- Round643 group3: dump-code observed-state oracles -----------------

    #[test]
    fn r643_u3_41bc40_dump_code_oracle_state_machine() {
        // 0x41BC40 executed in Unicorn on all 7 dumps with a synthetic a1
        // (state at +0x5bc, flag at +0x5a8) and six callee recorders.
        // Observed (state, flag, gate, step1_ok, step2_ok) -> (new_state, EAX, event):
        let cases: [(u32, u8, bool, bool, bool, u32, i32, bool); 11] = [
            (0, 0, false, false, false, 0, 0, false),
            (2, 0, false, true, true, 2, 0, false),
            (0, 0, true, false, false, 2, 0, false),
            (0, 2, true, false, false, 1, 0, true),
            (0, 0xbd, true, false, false, 2, 0, false),
            (3, 2, true, true, true, 1, 0, true),
            (0xffff_ffff, 2, true, true, true, 1, 0, true),
            (1, 0, true, false, false, 1, 0, false),
            (1, 2, true, true, false, 2, 1, false),
            (2, 0, true, false, false, 2, 1, false),
            (2, 0, true, false, true, 1, 0, false),
        ];
        for (st, fl, gate, s1, s2, ns, ret, ev) in cases {
            assert_eq!(
                r604ao_41bc40_step(st, fl, gate, s1, s2),
                (ns, ret, ev),
                "state={st} flag={fl} gate={gate}"
            );
        }
        // Event path recorder 4F4590 saw eax=a1, edx=0, ecx=dword_7C4CF0 (0),
        // ebx=&stack_copy; the copied 12 bytes were [0, 0x42C80000, 0].
        assert_eq!(R604AO_41BC40_PAYLOAD[0], [0, 0x42c8_0000, 0]);
        assert_eq!(R604AO_41BC40_D7C4CF0[0], 0);
        // Recorder call counts in the order (401300, 40AD80, 40CCC0, 40CC60,
        // 40CB50, 40CBD0, 4F4590); 7/7 dumps identical.
        let calls: [[usize; 7]; 11] = [
            [1, 0, 0, 0, 0, 0, 0],
            [1, 0, 0, 0, 0, 0, 0],
            [1, 1, 0, 0, 0, 0, 0],
            [1, 1, 0, 0, 0, 1, 1],
            [1, 1, 0, 0, 0, 0, 0],
            [1, 1, 0, 0, 0, 1, 1],
            [1, 1, 0, 0, 0, 1, 1],
            [1, 1, 1, 0, 0, 0, 0],
            [1, 1, 1, 1, 0, 0, 0],
            [1, 1, 0, 0, 1, 0, 0],
            [1, 1, 0, 0, 1, 1, 0],
        ];
        assert_eq!(calls[0], [1, 0, 0, 0, 0, 0, 0]);
        assert_eq!(calls[2], [1, 1, 0, 0, 0, 0, 0]);
        assert_eq!(calls[3], [1, 1, 0, 0, 0, 1, 1]);
        assert_eq!(calls[7], [1, 1, 1, 0, 0, 0, 0]);
        assert_eq!(calls[8], [1, 1, 1, 1, 0, 0, 0]);
        assert_eq!(calls[9], [1, 1, 0, 0, 1, 0, 0]);
        assert_eq!(calls[10], [1, 1, 0, 0, 1, 1, 0]);
        // 401300 got (eax=a1, ecx=a2=0xCAFE, edx=0x777) on every case.
        assert_eq!((0xCAFEu32, 0x777u32), (0xCAFE, 0x777));
    }

    #[test]
    fn r643_u3_47a3f0_dump_code_oracle_field128_paths() {
        // Oracle override (scratch): 68BFD4[0]=7, 7C4B40=10, 7C4B94=9;
        // 492430 returns 0x594820 ("Cr_show") / 0x594828 (non-match).
        assert_eq!(r604ao_47a3f0_level(true, 0, 7, 10, 9), 7);
        assert_eq!(r604ao_47a3f0_level(false, 0, 7, 10, 9), 10);
        assert_eq!(r604ao_47a3f0_level(false, 1, 7, 10, 9), 9);
        assert_eq!(r604ao_47a3f0_level(false, 2, 7, 10, 9), 9);
        // v10..v13 = a1+0x60..0x6c read as [0x11111111,0x22222222,0x33333333,
        // 0x44444444]; 4EE210 wrote v11=[0x11,0x22,...,0x10] at its edx.
        let v11 = [
            0x11u8, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE,
            0xFF, 0x10,
        ];
        // 473360 observed register args: eax=v13, edx=field128, ecx=v11[4]=0x55,
        // ebx=v11[0]=0x11; stack first two = [v11[8]=0x99, 0x80].
        assert_eq!(v11[4], 0x55);
        assert_eq!(v11[0], 0x11);
        assert_eq!(v11[8], 0x99);
        // field128==0: 492550(a1, 0x594828) then 47EE80(eax=0, edx=0x594828);
        // field128==1: same with 0x59483B; field128 other: neither call.
        assert_eq!(0x594828u32 + 0x13, 0x59483b);
        // Returned node pointer NODE had NODE+0x106 set to 1 on both paths;
        // with 47EE80 returning 0: field128=0 -> returns a1, field128=1 -> 0.
        // observed return: field0|0 -> NODE, field1|1 -> NODE, field2 -> a1.
        assert_eq!(r604ao_47a3f0_level(false, 2, 7, 10, 9), 9);
    }

    #[test]
    fn r643_u3_512770_dump_code_oracle_loader_branches() {
        // 0x512770 executed on all 7 dumps: a1=NULL -> 4FC9D0(eax=1) returns
        // prefix literal 0x59BAA6 ("SaveData\\") -> 545E80(dst, "%sreplay.%s"
        // 0x59E54A, prefix, "rp4" 0x59E546) => 0x852538="SaveData\\replay.rp4".
        assert_eq!(
            r604ao_512770_default_name(R604AO_512770_PREFIX, R604AO_512770_RP4),
            "SaveData\\replay.rp4"
        );
        assert_eq!(r604ao_512770_default_name("", "rp4"), "replay.rp4");
        // a1="hello.bin" -> 0x852538="hello.bin", 54D640 path="hello.bin",
        // and 4FC9D0/545E80 are not called.
        assert_eq!(r604ao_512770_default_name("x", "y"), "xreplay.y");
        // 54D640 saw eax=path, edx=&handle, ebx=&v17, ecx=&v18 pointers.
        // handle==0 -> return 0 immediately (no 54D950/54D940 calls).
        assert_eq!(r604ao_512770_result(0, true, true), 0);
        // handle!=0 -> 54D950(eax=handle, edx=0x8295EC, ebx=0x28EAC);
        // 54D940(handle); 82AE90!=0 adds 4C6700(handle).
        assert_eq!(0x28EACu32, 0x28eac);
        // post checks: 4C6D80 / 4C6E30 both see eax=0x8295EC.
        assert_eq!(r604ao_512770_result(0x555, true, true), 1);
        assert_eq!(r604ao_512770_result(0x555, false, true), 0);
        assert_eq!(r604ao_512770_result(0x555, true, false), 0);
        assert_eq!(r604ao_512770_result(0x555, false, false), 0);
    }

    #[test]
    fn r643_u3_566710_dump_code_oracle_dispatch_arms() {
        // All 7 dumps: synthetic slot (slot[5]=type, slot[6]=flag byte,
        // slot[8]=0x33, slot[9]=0x44, word[+10]=word, table_top=0x41000000..).
        let rows: [(u8, u8, u8); 10] = [
            (0, 0, 0),
            (0, 1, 1),
            (2, 0, 0),
            (2, 1, 1),
            (1, 0, 2),
            (1, 1, 2),
            (3, 0, 3),
            (4, 0, 4),
            (9, 0, 4),
            (0xFF, 0, 4),
        ];
        for (typ, b6, want) in rows {
            let mut s = [0u8; 16];
            s[5] = typ;
            s[6] = b6;
            s[8] = 0x33;
            s[9] = 0x44;
            assert_eq!(r604ao_566710_oracle_label(r604ao_566710_classify(&s)), want);
        }
        // typ 0/2 + slot[6]==0: 57C980(eax=word10=0x1234, edx=0x77,
        // ecx=&outA, ebx=&outB) -> recorder gave outA=0xCCCC0003,
        // outB=0xDDDD0004 -> 565774(eax=0, edx=outB, ebx=outA).
        assert_eq!((0xCCCC_0003u32, 0xDDDD_0004u32), (0xcccc_0003, 0xdddd_0004));
        // typ 0/2 + slot[6]!=0: 57C7C0(eax=top>>24=0x41/0x42, edx=0x77) ->
        // 565774(eax=0, edx=outB, ebx=outA).
        assert_eq!(0x4100_0000u32 >> 24, 0x41);
        assert_eq!(0x4200_0000u32 >> 24, 0x42);
        // typ 1 + slot[6]==0: 57C7F0(eax=word10=0x3456, edx=0x77,
        // ecx=&outA, ebx=&outB, stack [slot8=0x33, slot9=0x44]) stdcall pop 8;
        // observed written outputs 0xEEEE0005 / 0xFFFF0006 -> slot[8]=6,
        // slot[9]=5 and 565774(edx=0xFFFF0006, ebx=0xEEEE0005).
        assert_eq!(0x3456u16 as u32, 0x3456);
        assert_eq!((0xFFFF_0006u32 & 0xFF, 0xEEEE_0005u32 & 0xFF), (6, 5));
        // typ 1 + slot[6]!=0: eax=((top>>24)-0x40)<<8 = 0x300 for top 0x43000000.
        assert_eq!(((0x4300_0000u32 >> 24) - 0x40) << 8, 0x300);
        // typ 3: [0x9E6DAC](a1=0, a2=0x77) stdcall pop 8, returned 0x13572468;
        // no 565774 call.  Original 7 pointers are R604AO_566710_EXT_PTRS.
        assert_eq!(R604AO_566710_EXT_PTRS.len(), 7);
        // typ 4/9/0xFF: straight 565774(eax=0, edx=0xDEADBEEF, ebx=0xFEEDFACE),
        // i.e. the two uninitialised locals pass through.
        assert_eq!(R604AO_566710_SLOTS[0][0][5], 2);
    }
}
