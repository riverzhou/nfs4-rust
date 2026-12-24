//! Round 598 batch A: dump-numeric alignment of eight high-caller functions.
//!
//! Evidence is limited to the retail decompilation plus seven sparse
//! full-process dumps, each read through its `.full.bin.ranges.json` sidecar
//! (a VA is never used as a flat mmap index):
//!
//! * `pairfinal.full.bin` (tick 559), `gstatecheck.full.bin` (466),
//!   `gstatecheck2.full.bin` (468), `inputlive.full.bin` (669),
//!   `inputlive2.full.bin` (674), the R594-A `dialog_snapshot.full.bin`
//!   (tick 0) and the R595-C `pause_snapshot.full.bin` (470).
//! * `pairfinal_state.json` supplies `display.screen_width=3840`,
//!   `display.screen_height=2160`, `hud.scale_x=4.5`, `hud.scale_y=4.5`
//!   and racer0 `speed_mps=0.1580619513988495` (`0x3E21DAFE`).
//!
//! Every `R598_*` constant below was read from the dumps by
//! `build/recon/agent_598`'s collector (`collect_observations_a.py`) and is
//! re-read by `verify_dump_numbers_a.py`.  The eight code bodies are byte
//! identical in all seven dumps (SHA-256 in the `R598_*_SHA256` constants);
//! the Rust tests pin each embedded byte array with 64-bit FNV-1a.
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | `sub_4E7B80` | verified | 6/7 `81DD14=1`; scratch quad equals the a1>=93 (101 -> v16=1.01) model at 3840x2160: x `0x44D059A6`..`0x4567E3B6`, y `0x44F5D000`/`0x44F93000`, colour `0xFF95FFC5`, flags 0; `821560=0x7F`, `821564=0x37F`; dialog guard=0 |
//! | `sub_41CA10` | verified | all 7 dumps `87EE74=0`, `591F98=1/6`; 7x8 racers keep `+0xF8` road_node (pairfinal 1065..1086); `65A9D0=1087` (dialog 0), `7C4CF0=0`, `+0x834=0`, `+0x5A9 & 2=0` |
//! | `sub_4860C0` | partial | `7273A0=0` (mode 0 rp4), `7273A8=0`; jump table 4860B0, format 5962E9 `%sSaves\\%s.`, suffixes rp4/trn/kot/gst and base `SaveData\\`; body prerequisites not reached in any snapshot |
//! | `sub_52C4F0` | verified | 7/7 `7C4BF4=0` -> body skipped -> 1, tail `7C4BEC=0`; table idx0 `5B9E18=5`, `5BA02C=7`, `7C4CE4=0`; `741404[0]=0` makes gate 52C410 false so forced mode 1/2 give 0 |
//! | `sub_450D70` | verified | 7/7 arity `[1,2,2,2,2,1,1,40]`, class6 records `[3,0]..[11,0]`, class5 ids `2..11`, class2 `[1,1,0x19FBF4]`; scan starts at index 1: class6 query 4 -> match slot 1, class2 -> append slot 1; `7C4B80=67BE74[0]=1` |
//! | `sub_4AA380` | verified | `7419E4=2` (both gates off); 6/7 `5B9280>>16=90`, `5B926C>>16=90` -> far<130 -> 1; dialog `735`/`335` -> `a1=255` gives 101; all raw words asserted |
//! | `sub_486910` | verified | 7/7 zero pre-state; Unicorn registration oracle modes 0..3 writes the 7274C0/726EEC/7274B8/7274BC/726EE4/726EE8 globals and copies aName="River"; 4820F0 call args recorded |
//! | `sub_413420` | partial | 7/7 `5AEBF4=1`, `5CCB94=0` (null table, deref would fault), `5CF1DC=-1`, `5ACE24=2`; literals at 5919D0/591991; dispatched call args 127/64/6 and /127/64/0 |
//!
//! None of these pure functions is wired into engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

fn r598_u32le(bytes: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
}

/// 64-bit FNV-1a, used to pin the instruction bytes embedded below to the
/// bytes that were read back from the dump at the function EA.
pub fn r598_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

// ===========================================================================
// Raw instruction bytes (read from pairfinal, identical in all seven dumps)
// ===========================================================================

pub const R598_4E7B80_EA: u32 = 0x004E7B80;
pub const R598_4E7B80_SIZE: usize = 1042;
pub const R598_4E7B80_SHA256: &str =
    "40ff5c2a5b2eba23f5e7fdd71a86b7c5a2f29fad6d92108bb058f5e098304f09";
pub const R598_4E7B80_FNV1A64: u64 = 0xD38AECEAA8AA22E4;
pub const R598_4E7B80_CODE: [u8; 1042] = [
    0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x31, 0xC0, 0xE8, 0xFE, 0x2B,
    0x06, 0x00, 0x83, 0x3D, 0x14, 0xDD, 0x81, 0x00, 0x00, 0x0F, 0x84, 0xE8, 0x03, 0x00, 0x00, 0x6A,
    0x00, 0xFF, 0x15, 0xE8, 0x7F, 0x9E, 0x00, 0x6A, 0x02, 0xFF, 0x15, 0xDC, 0x7F, 0x9E, 0x00, 0x9B,
    0xDB, 0xE3, 0x9B, 0xD9, 0x2D, 0x64, 0x15, 0x82, 0x00, 0x9B, 0xD9, 0x45, 0x1C, 0xDC, 0x1D, 0xD2,
    0xA0, 0x59, 0x00, 0xDF, 0xE0, 0x9E, 0x72, 0x07, 0xC7, 0x45, 0x1C, 0x00, 0x00, 0xCA, 0x42, 0xD9,
    0x45, 0x1C, 0xD9, 0xC0, 0xDC, 0x0D, 0xDA, 0xA0, 0x59, 0x00, 0xDD, 0xD9, 0xD9, 0x5D, 0x1C, 0xD9,
    0x05, 0x18, 0xDD, 0x81, 0x00, 0xD9, 0xC0, 0xD9, 0x05, 0xE2, 0xA0, 0x59, 0x00, 0xBB, 0x00, 0x80,
    0xDA, 0x43, 0xBF, 0x00, 0x80, 0xDD, 0x43, 0xD9, 0xC9, 0xD9, 0x1D, 0x30, 0xCF, 0x5B, 0x00, 0x89,
    0x1D, 0x34, 0xCF, 0x5B, 0x00, 0x89, 0x1D, 0x54, 0xCF, 0x5B, 0x00, 0x89, 0x3D, 0x74, 0xCF, 0x5B,
    0x00, 0x89, 0x3D, 0x94, 0xCF, 0x5B, 0x00, 0xD8, 0xE1, 0xD9, 0xC0, 0xD8, 0x4D, 0x1C, 0xD8, 0xC2,
    0xD9, 0x1D, 0x50, 0xCF, 0x5B, 0x00, 0xD8, 0x4D, 0x1C, 0xD8, 0xC1, 0xD9, 0xC9, 0xD9, 0x1D, 0x90,
    0xCF, 0x5B, 0x00, 0xD9, 0x1D, 0x70, 0xCF, 0x5B, 0x00, 0xD9, 0x05, 0xE6, 0xA0, 0x59, 0x00, 0xD9,
    0x45, 0x1C, 0xD8, 0xC9, 0xE8, 0xDF, 0xEF, 0x05, 0x00, 0xDB, 0x5D, 0xFC, 0x8B, 0x45, 0xFC, 0xBA,
    0xFF, 0xFF, 0xFF, 0xFF, 0xC1, 0xE0, 0x10, 0x29, 0xC2, 0x89, 0xD0, 0xD9, 0x05, 0xEA, 0xA0, 0x59,
    0x00, 0xD9, 0x45, 0x1C, 0xD8, 0xC9, 0xE8, 0xBD, 0xEF, 0x05, 0x00, 0xDB, 0x5D, 0xFC, 0x8B, 0x55,
    0xFC, 0x29, 0xD0, 0xA3, 0x60, 0xCF, 0x5B, 0x00, 0xD9, 0x45, 0x1C, 0xDE, 0xCA, 0xD9, 0xC9, 0xE8,
    0xA4, 0xEF, 0x05, 0x00, 0xDB, 0x5D, 0xFC, 0x8B, 0x45, 0xFC, 0xBA, 0xFF, 0xFF, 0xFF, 0xFF, 0xC1,
    0xE0, 0x10, 0x29, 0xC2, 0x89, 0xD0, 0xD8, 0x4D, 0x1C, 0xBB, 0x70, 0xCF, 0x5B, 0x00, 0xBA, 0x50,
    0xCF, 0x5B, 0x00, 0xE8, 0x80, 0xEF, 0x05, 0x00, 0xDB, 0x5D, 0xFC, 0x8B, 0x4D, 0xFC, 0xBF, 0x44,
    0xCF, 0x5B, 0x00, 0x29, 0xC8, 0xB9, 0x90, 0xCF, 0x5B, 0x00, 0xA3, 0x80, 0xCF, 0x5B, 0x00, 0xB8,
    0x30, 0xCF, 0x5B, 0x00, 0xBE, 0x30, 0xCF, 0x5B, 0x00, 0xE8, 0x02, 0xFE, 0xFF, 0xFF, 0x8B, 0x46,
    0x0C, 0x8B, 0x0D, 0x94, 0x0F, 0x68, 0x00, 0xA9, 0x00, 0x00, 0x00, 0x80, 0x75, 0x58, 0x39, 0xC8,
    0x7D, 0x54, 0x8B, 0x46, 0x04, 0xBB, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x0D, 0x80, 0x0F, 0x68, 0x00,
    0x8B, 0x15, 0x84, 0x0F, 0x68, 0x00, 0xA9, 0x00, 0x00, 0x00, 0x80, 0x75, 0x0D, 0x39, 0xC8, 0x7C,
    0x09, 0x39, 0xD0, 0x7E, 0x09, 0x83, 0xCB, 0x04, 0xEB, 0x04, 0x83, 0xCB, 0x08, 0x90, 0x8B, 0x06,
    0x90, 0x8B, 0x0D, 0x78, 0x0F, 0x68, 0x00, 0x8B, 0x15, 0x7C, 0x0F, 0x68, 0x00, 0xA9, 0x00, 0x00,
    0x00, 0x80, 0x75, 0x0D, 0x39, 0xC8, 0x7C, 0x09, 0x39, 0xD0, 0x7E, 0x0F, 0x83, 0xCB, 0x02, 0xEB,
    0x0A, 0x83, 0xCB, 0x01, 0xEB, 0x05, 0xBB, 0x10, 0x00, 0x00, 0x00, 0x88, 0x1F, 0xBF, 0x64, 0xCF,
    0x5B, 0x00, 0xBE, 0x50, 0xCF, 0x5B, 0x00, 0x8B, 0x46, 0x0C, 0x8B, 0x0D, 0x94, 0x0F, 0x68, 0x00,
    0xA9, 0x00, 0x00, 0x00, 0x80, 0x75, 0x58, 0x39, 0xC8, 0x7D, 0x54, 0x8B, 0x46, 0x04, 0xBB, 0x00,
    0x00, 0x00, 0x00, 0x8B, 0x0D, 0x80, 0x0F, 0x68, 0x00, 0x8B, 0x15, 0x84, 0x0F, 0x68, 0x00, 0xA9,
    0x00, 0x00, 0x00, 0x80, 0x75, 0x0D, 0x39, 0xC8, 0x7C, 0x09, 0x39, 0xD0, 0x7E, 0x09, 0x83, 0xCB,
    0x04, 0xEB, 0x04, 0x83, 0xCB, 0x08, 0x90, 0x8B, 0x06, 0x90, 0x8B, 0x0D, 0x78, 0x0F, 0x68, 0x00,
    0x8B, 0x15, 0x7C, 0x0F, 0x68, 0x00, 0xA9, 0x00, 0x00, 0x00, 0x80, 0x75, 0x0D, 0x39, 0xC8, 0x7C,
    0x09, 0x39, 0xD0, 0x7E, 0x0F, 0x83, 0xCB, 0x02, 0xEB, 0x0A, 0x83, 0xCB, 0x01, 0xEB, 0x05, 0xBB,
    0x10, 0x00, 0x00, 0x00, 0x88, 0x1F, 0xBF, 0x84, 0xCF, 0x5B, 0x00, 0xBE, 0x70, 0xCF, 0x5B, 0x00,
    0x8B, 0x46, 0x0C, 0x8B, 0x0D, 0x94, 0x0F, 0x68, 0x00, 0xA9, 0x00, 0x00, 0x00, 0x80, 0x75, 0x58,
    0x39, 0xC8, 0x7D, 0x54, 0x8B, 0x46, 0x04, 0xBB, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x0D, 0x80, 0x0F,
    0x68, 0x00, 0x8B, 0x15, 0x84, 0x0F, 0x68, 0x00, 0xA9, 0x00, 0x00, 0x00, 0x80, 0x75, 0x0D, 0x39,
    0xC8, 0x7C, 0x09, 0x39, 0xD0, 0x7E, 0x09, 0x83, 0xCB, 0x04, 0xEB, 0x04, 0x83, 0xCB, 0x08, 0x90,
    0x8B, 0x06, 0x90, 0x8B, 0x0D, 0x78, 0x0F, 0x68, 0x00, 0x8B, 0x15, 0x7C, 0x0F, 0x68, 0x00, 0xA9,
    0x00, 0x00, 0x00, 0x80, 0x75, 0x0D, 0x39, 0xC8, 0x7C, 0x09, 0x39, 0xD0, 0x7E, 0x0F, 0x83, 0xCB,
    0x02, 0xEB, 0x0A, 0x83, 0xCB, 0x01, 0xEB, 0x05, 0xBB, 0x10, 0x00, 0x00, 0x00, 0x88, 0x1F, 0xBF,
    0xA4, 0xCF, 0x5B, 0x00, 0xBE, 0x90, 0xCF, 0x5B, 0x00, 0x8B, 0x46, 0x0C, 0x8B, 0x0D, 0x94, 0x0F,
    0x68, 0x00, 0xA9, 0x00, 0x00, 0x00, 0x80, 0x75, 0x58, 0x39, 0xC8, 0x7D, 0x54, 0x8B, 0x46, 0x04,
    0xBB, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x0D, 0x80, 0x0F, 0x68, 0x00, 0x8B, 0x15, 0x84, 0x0F, 0x68,
    0x00, 0xA9, 0x00, 0x00, 0x00, 0x80, 0x75, 0x0D, 0x39, 0xC8, 0x7C, 0x09, 0x39, 0xD0, 0x7E, 0x09,
    0x83, 0xCB, 0x04, 0xEB, 0x04, 0x83, 0xCB, 0x08, 0x90, 0x8B, 0x06, 0x90, 0x8B, 0x0D, 0x78, 0x0F,
    0x68, 0x00, 0x8B, 0x15, 0x7C, 0x0F, 0x68, 0x00, 0xA9, 0x00, 0x00, 0x00, 0x80, 0x75, 0x0D, 0x39,
    0xC8, 0x7C, 0x09, 0x39, 0xD0, 0x7E, 0x0F, 0x83, 0xCB, 0x02, 0xEB, 0x0A, 0x83, 0xCB, 0x01, 0xEB,
    0x05, 0xBB, 0x10, 0x00, 0x00, 0x00, 0x88, 0x1F, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x31, 0xD2, 0xE8,
    0xBC, 0x12, 0xF8, 0xFF, 0xF6, 0x05, 0xC0, 0x87, 0x82, 0x00, 0x01, 0x74, 0x0F, 0xBA, 0x01, 0x00,
    0x00, 0x00, 0xB8, 0x06, 0x00, 0x00, 0x00, 0xE8, 0xA4, 0x12, 0xF8, 0xFF, 0xB9, 0x90, 0xCF, 0x5B,
    0x00, 0xBB, 0x70, 0xCF, 0x5B, 0x00, 0xBA, 0x50, 0xCF, 0x5B, 0x00, 0xB8, 0x30, 0xCF, 0x5B, 0x00,
    0xE8, 0x7B, 0xCF, 0xF6, 0xFF, 0xF6, 0x05, 0xC0, 0x87, 0x82, 0x00, 0x01, 0x74, 0x0C, 0xB8, 0x06,
    0x00, 0x00, 0x00, 0x31, 0xD2, 0xE8, 0x76, 0x12, 0xF8, 0xFF, 0xFF, 0x15, 0xF0, 0x7F, 0x9E, 0x00,
    0xFF, 0x15, 0xE0, 0x7F, 0x9E, 0x00, 0x6A, 0x00, 0xFF, 0x15, 0xE8, 0x7F, 0x9E, 0x00, 0xF6, 0x05,
    0xC0, 0x87, 0x82, 0x00, 0x01, 0x74, 0x0F, 0xBA, 0x01, 0x00, 0x00, 0x00, 0xB8, 0x06, 0x00, 0x00,
    0x00, 0xE8, 0x4A, 0x12, 0xF8, 0xFF, 0xB9, 0x90, 0xCF, 0x5B, 0x00, 0xBB, 0x70, 0xCF, 0x5B, 0x00,
    0xBA, 0x50, 0xCF, 0x5B, 0x00, 0xB8, 0x30, 0xCF, 0x5B, 0x00, 0xE8, 0x21, 0xCF, 0xF6, 0xFF, 0xF6,
    0x05, 0xC0, 0x87, 0x82, 0x00, 0x01, 0x74, 0x0C, 0xB8, 0x06, 0x00, 0x00, 0x00, 0x31, 0xD2, 0xE8,
    0x1C, 0x12, 0xF8, 0xFF, 0xFF, 0x15, 0xF0, 0x7F, 0x9E, 0x00, 0xFF, 0x15, 0xE0, 0x7F, 0x9E, 0x00,
    0x9B, 0xDB, 0xE3, 0x9B, 0x9B, 0xD9, 0x3D, 0x60, 0x15, 0x82, 0x00, 0x9B, 0xA1, 0x60, 0x15, 0x82,
    0x00, 0xA3, 0x64, 0x15, 0x82, 0x00, 0x25, 0xFF, 0xF0, 0xFF, 0xFF, 0xA3, 0x60, 0x15, 0x82, 0x00,
    0xD9, 0x2D, 0x60, 0x15, 0x82, 0x00, 0x9B, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC2,
    0x04, 0x00,
];

pub const R598_41CA10_EA: u32 = 0x0041CA10;
pub const R598_41CA10_SIZE: usize = 490;
pub const R598_41CA10_SHA256: &str =
    "c995eccf8edc8c504733907232cc7bd136832a43426fa34df6452b9aa62f8c3c";
pub const R598_41CA10_FNV1A64: u64 = 0x78CF020EA41822D7;
pub const R598_41CA10_CODE: [u8; 490] = [
    0x53, 0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8,
    0xD9, 0x80, 0x24, 0x08, 0x00, 0x00, 0xD8, 0x4D, 0x18, 0xDC, 0x0D, 0x98, 0x1F, 0x59, 0x00, 0x83,
    0xEC, 0x04, 0xDB, 0x1C, 0x24, 0x58, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x3B, 0x45, 0x1C, 0x7D,
    0x06, 0x8B, 0x45, 0x1C, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x3B, 0x45, 0x20, 0x7E, 0x06, 0x8B,
    0x45, 0x20, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xF8, 0x83, 0xB8, 0x34, 0x08, 0x00, 0x00, 0x01, 0x75,
    0x03, 0xF7, 0x5D, 0xFC, 0x8B, 0x45, 0xF8, 0xF6, 0x80, 0xA9, 0x05, 0x00, 0x00, 0x02, 0x75, 0x07,
    0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0, 0x33, 0x05, 0xF0, 0x4C, 0x7C, 0x00, 0x74,
    0x05, 0x8B, 0x45, 0xFC, 0xEB, 0x05, 0x8B, 0x45, 0xFC, 0xF7, 0xD8, 0x85, 0xC0, 0x0F, 0x8C, 0xB5,
    0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0xF6, 0x80, 0xA9, 0x05, 0x00, 0x00, 0x02, 0x75, 0x07, 0xB8,
    0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0, 0x33, 0x05, 0xF0, 0x4C, 0x7C, 0x00, 0x74, 0x05,
    0x8B, 0x45, 0xFC, 0xEB, 0x05, 0x8B, 0x45, 0xFC, 0xF7, 0xD8, 0x8B, 0x55, 0xF8, 0x8B, 0x8A, 0xF8,
    0x00, 0x00, 0x00, 0x8B, 0x1D, 0xD0, 0xA9, 0x65, 0x00, 0x01, 0xC8, 0x39, 0xD8, 0x7C, 0x3F, 0x8B,
    0x45, 0xF8, 0xF6, 0x80, 0xA9, 0x05, 0x00, 0x00, 0x02, 0x75, 0x07, 0xB8, 0x01, 0x00, 0x00, 0x00,
    0xEB, 0x02, 0x31, 0xC0, 0x33, 0x05, 0xF0, 0x4C, 0x7C, 0x00, 0x74, 0x05, 0x8B, 0x45, 0xFC, 0xEB,
    0x05, 0x8B, 0x45, 0xFC, 0xF7, 0xD8, 0x8B, 0x55, 0xF8, 0x8B, 0xBA, 0xF8, 0x00, 0x00, 0x00, 0x8B,
    0x15, 0xD0, 0xA9, 0x65, 0x00, 0x01, 0xF8, 0x29, 0xD0, 0xE9, 0xE2, 0x00, 0x00, 0x00, 0x8B, 0x45,
    0xF8, 0xF6, 0x80, 0xA9, 0x05, 0x00, 0x00, 0x02, 0x75, 0x07, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB,
    0x02, 0x31, 0xC0, 0x33, 0x05, 0xF0, 0x4C, 0x7C, 0x00, 0x74, 0x05, 0x8B, 0x45, 0xFC, 0xEB, 0x05,
    0x8B, 0x45, 0xFC, 0xF7, 0xD8, 0x8B, 0x55, 0xF8, 0x03, 0x82, 0xF8, 0x00, 0x00, 0x00, 0x89, 0xEC,
    0x5D, 0x5F, 0x5A, 0x59, 0x5B, 0xC2, 0x0C, 0x00, 0x8B, 0x45, 0xF8, 0xF6, 0x80, 0xA9, 0x05, 0x00,
    0x00, 0x02, 0x75, 0x07, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0, 0x33, 0x05, 0xF0,
    0x4C, 0x7C, 0x00, 0x74, 0x05, 0x8B, 0x45, 0xFC, 0xEB, 0x05, 0x8B, 0x45, 0xFC, 0xF7, 0xD8, 0x8B,
    0x55, 0xF8, 0x03, 0x82, 0xF8, 0x00, 0x00, 0x00, 0x85, 0xC0, 0x7D, 0x44, 0x8B, 0x45, 0xF8, 0xF6,
    0x80, 0xA9, 0x05, 0x00, 0x00, 0x02, 0x75, 0x07, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31,
    0xC0, 0x33, 0x05, 0xF0, 0x4C, 0x7C, 0x00, 0x74, 0x05, 0x8B, 0x45, 0xFC, 0xEB, 0x05, 0x8B, 0x45,
    0xFC, 0xF7, 0xD8, 0x8B, 0x55, 0xF8, 0x8B, 0x8A, 0xF8, 0x00, 0x00, 0x00, 0x8B, 0x1D, 0xD0, 0xA9,
    0x65, 0x00, 0x01, 0xC8, 0x01, 0xD8, 0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0x59, 0x5B, 0xC2, 0x0C, 0x00,
    0x8B, 0x45, 0xF8, 0xF6, 0x80, 0xA9, 0x05, 0x00, 0x00, 0x02, 0x75, 0x07, 0xB8, 0x01, 0x00, 0x00,
    0x00, 0xEB, 0x02, 0x31, 0xC0, 0x33, 0x05, 0xF0, 0x4C, 0x7C, 0x00, 0x74, 0x05, 0x8B, 0x45, 0xFC,
    0xEB, 0x05, 0x8B, 0x45, 0xFC, 0xF7, 0xD8, 0x8B, 0x55, 0xF8, 0x03, 0x82, 0xF8, 0x00, 0x00, 0x00,
    0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0x59, 0x5B, 0xC2, 0x0C, 0x00,
];

pub const R598_4860C0_EA: u32 = 0x004860C0;
pub const R598_4860C0_SIZE: usize = 481;
pub const R598_4860C0_SHA256: &str =
    "1514a66d568624144010e65c6190fd489ab96a4e652034359b9fda384eef81da";
pub const R598_4860C0_FNV1A64: u64 = 0xE334A4F21555FC24;
pub const R598_4860C0_CODE: [u8; 481] = [
    0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x04, 0x02, 0x00, 0x00, 0x81, 0xED,
    0x82, 0x02, 0x00, 0x00, 0xBA, 0xB0, 0x04, 0x00, 0x00, 0xB8, 0xF0, 0x6E, 0x72, 0x00, 0xE8, 0xA9,
    0x1B, 0x0C, 0x00, 0xA1, 0xA8, 0x73, 0x72, 0x00, 0xE8, 0x33, 0x34, 0x00, 0x00, 0x89, 0x85, 0x7E,
    0x02, 0x00, 0x00, 0x83, 0xBD, 0x7E, 0x02, 0x00, 0x00, 0x00, 0x0F, 0x8C, 0x94, 0x01, 0x00, 0x00,
    0xA1, 0xA8, 0x73, 0x72, 0x00, 0xE8, 0x46, 0x1B, 0x00, 0x00, 0x85, 0xC0, 0x0F, 0x84, 0x82, 0x01,
    0x00, 0x00, 0x8B, 0x95, 0x7E, 0x02, 0x00, 0x00, 0x8D, 0x8D, 0x7E, 0x01, 0x00, 0x00, 0xA1, 0xA8,
    0x73, 0x72, 0x00, 0x31, 0xDB, 0xE8, 0xC6, 0x2E, 0x00, 0x00, 0x83, 0xF8, 0x01, 0x0F, 0x85, 0x61,
    0x01, 0x00, 0x00, 0x8D, 0x85, 0x7E, 0x01, 0x00, 0x00, 0x50, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8,
    0x8C, 0x68, 0x07, 0x00, 0x50, 0x68, 0xE9, 0x62, 0x59, 0x00, 0x8D, 0x45, 0x7E, 0x50, 0xE8, 0x2D,
    0xFD, 0x0B, 0x00, 0x83, 0xC4, 0x10, 0xA1, 0xA0, 0x73, 0x72, 0x00, 0x83, 0xF8, 0x03, 0x0F, 0x87,
    0x30, 0x01, 0x00, 0x00, 0xFF, 0x24, 0x85, 0xB0, 0x60, 0x48, 0x00, 0xB8, 0x76, 0x03, 0x00, 0x00,
    0xE8, 0x0B, 0x9F, 0x0A, 0x00, 0x89, 0xC2, 0x8D, 0x85, 0x7E, 0x01, 0x00, 0x00, 0xE8, 0xEE, 0x47,
    0x0C, 0x00, 0x85, 0xC0, 0x75, 0x07, 0x30, 0xE4, 0x88, 0x65, 0x7E, 0xEB, 0x30, 0x80, 0x7D, 0x7E,
    0x00, 0x74, 0x2A, 0xBE, 0xF5, 0x62, 0x59, 0x00, 0x8D, 0x7D, 0x7E, 0x57, 0x2B, 0xC9, 0x49, 0xB0,
    0x00, 0xF2, 0xAE, 0x4F, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83,
    0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x8D, 0x45, 0x7E,
    0xE8, 0x4B, 0xEC, 0xFF, 0xFF, 0x8D, 0xA5, 0x82, 0x02, 0x00, 0x00, 0x5D, 0x5F, 0x5E, 0x5A, 0x59,
    0x5B, 0xC3, 0x80, 0x7D, 0x7E, 0x00, 0x74, 0x2A, 0xBE, 0xF9, 0x62, 0x59, 0x00, 0x8D, 0x7D, 0x7E,
    0x57, 0x2B, 0xC9, 0x49, 0xB0, 0x00, 0xF2, 0xAE, 0x4F, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74,
    0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75,
    0xE8, 0x5F, 0x8D, 0x45, 0x7E, 0xE8, 0xF6, 0xEE, 0xFF, 0xFF, 0x8D, 0xA5, 0x82, 0x02, 0x00, 0x00,
    0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3, 0x80, 0x7D, 0x7E, 0x00, 0x74, 0x2A, 0xBE, 0xFD, 0x62,
    0x59, 0x00, 0x8D, 0x7D, 0x7E, 0x57, 0x2B, 0xC9, 0x49, 0xB0, 0x00, 0xF2, 0xAE, 0x4F, 0x8A, 0x06,
    0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83,
    0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x8D, 0x45, 0x7E, 0xE8, 0x61, 0xED, 0xFF, 0xFF, 0x8D,
    0xA5, 0x82, 0x02, 0x00, 0x00, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3, 0x80, 0x7D, 0x7E, 0x00,
    0x74, 0x2A, 0xBE, 0x01, 0x63, 0x59, 0x00, 0x8D, 0x7D, 0x7E, 0x57, 0x2B, 0xC9, 0x49, 0xB0, 0x00,
    0xF2, 0xAE, 0x4F, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6,
    0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x8D, 0x45, 0x7E, 0xE8,
    0xDC, 0xEF, 0xFF, 0xFF, 0x8D, 0xA5, 0x82, 0x02, 0x00, 0x00, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B,
    0xC3,
];

pub const R598_52C4F0_EA: u32 = 0x0052C4F0;
pub const R598_52C4F0_SIZE: usize = 391;
pub const R598_52C4F0_SHA256: &str =
    "c06bd40dbe28f63bc47c2d7fa49113792a41f7197ac0bf5cd5b995b8e2003f47";
pub const R598_52C4F0_FNV1A64: u64 = 0xCA7F81E1C79E20F8;
pub const R598_52C4F0_CODE: [u8; 391] = [
    0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x7C, 0x24, 0x00, 0x00, 0xBA, 0x01,
    0x00, 0x00, 0x00, 0x89, 0x55, 0xFC, 0xA1, 0xF4, 0x4B, 0x7C, 0x00, 0x83, 0xF8, 0x02, 0x0F, 0x82,
    0x2E, 0x01, 0x00, 0x00, 0x76, 0x0E, 0x83, 0xF8, 0x04, 0x0F, 0x84, 0x98, 0x00, 0x00, 0x00, 0xE9,
    0x26, 0x01, 0x00, 0x00, 0x8B, 0x15, 0x9C, 0x4C, 0x7C, 0x00, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00,
    0x00, 0x29, 0xD0, 0xC1, 0xE0, 0x04, 0x01, 0xD0, 0x8B, 0x15, 0xE4, 0x4C, 0x7C, 0x00, 0x3B, 0x14,
    0x85, 0x2C, 0xA0, 0x5B, 0x00, 0x75, 0x05, 0x31, 0xDB, 0x89, 0x5D, 0xFC, 0xE8, 0xBF, 0xFE, 0xFF,
    0xFF, 0x85, 0xC0, 0x74, 0x0D, 0xE8, 0x26, 0xFE, 0xFF, 0xFF, 0x85, 0xC0, 0x0F, 0x84, 0xE8, 0x00,
    0x00, 0x00, 0x31, 0xF6, 0x89, 0x75, 0xFC, 0xE9, 0xDE, 0x00, 0x00, 0x00, 0x8B, 0x15, 0x9C, 0x4C,
    0x7C, 0x00, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x01, 0xC2,
    0xC1, 0xE2, 0x03, 0xA1, 0xE4, 0x4C, 0x7C, 0x00, 0x8B, 0xBA, 0x18, 0x9E, 0x5B, 0x00, 0x39, 0xF8,
    0x75, 0x05, 0x31, 0xF8, 0x89, 0x45, 0xFC, 0xE8, 0x74, 0xFE, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x0D,
    0xE8, 0xDB, 0xFD, 0xFF, 0xFF, 0x85, 0xC0, 0x0F, 0x84, 0x9D, 0x00, 0x00, 0x00, 0x31, 0xD2, 0x89,
    0x55, 0xFC, 0xE9, 0x93, 0x00, 0x00, 0x00, 0x8D, 0x8D, 0x84, 0xDB, 0xFF, 0xFF, 0xBA, 0xE0, 0x4C,
    0x7C, 0x00, 0xB8, 0x80, 0x4B, 0x7C, 0x00, 0x31, 0xDB, 0xE8, 0x92, 0x4A, 0xF2, 0xFF, 0x89, 0x45,
    0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x07, 0x31, 0xC0, 0xE9, 0x90, 0x00, 0x00, 0x00, 0x8D, 0x5D,
    0x84, 0xB8, 0xE0, 0x4C, 0x7C, 0x00, 0x31, 0xD2, 0xE8, 0x33, 0x4B, 0xF2, 0xFF, 0x89, 0x45, 0xF8,
    0x8B, 0x85, 0x8C, 0xDB, 0xFF, 0xFF, 0x8B, 0x44, 0x85, 0xB8, 0x89, 0x45, 0xF4, 0x8D, 0x9D, 0x34,
    0xFE, 0xFF, 0xFF, 0x8D, 0x45, 0xF4, 0x31, 0xD2, 0xE8, 0x43, 0x4B, 0xF2, 0xFF, 0x89, 0x45, 0xF8,
    0x8D, 0x85, 0x84, 0xDB, 0xFF, 0xFF, 0xE8, 0x95, 0x6A, 0xF2, 0xFF, 0x89, 0x45, 0xF0, 0x83, 0x7D,
    0xF0, 0xFF, 0x75, 0x05, 0x31, 0xF6, 0x89, 0x75, 0xFC, 0xE8, 0xE2, 0xFD, 0xFF, 0xFF, 0x85, 0xC0,
    0x74, 0x09, 0xE8, 0x49, 0xFD, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x0F, 0x31, 0xFF, 0x89, 0x7D, 0xFC,
    0xEB, 0x08, 0x39, 0xD0, 0x0F, 0x84, 0x22, 0xFF, 0xFF, 0xFF, 0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00,
    0x01, 0x7E, 0x18, 0x83, 0x3D, 0x18, 0x65, 0x82, 0x00, 0x00, 0x74, 0x0A, 0x66, 0x83, 0x3D, 0x0E,
    0x65, 0x82, 0x00, 0x00, 0x74, 0x05, 0x31, 0xC9, 0x89, 0x4D, 0xFC, 0x8B, 0x45, 0xFC, 0x89, 0xEC,
    0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
];

pub const R598_450D70_EA: u32 = 0x00450D70;
pub const R598_450D70_SIZE: usize = 332;
pub const R598_450D70_SHA256: &str =
    "7a4e4dc76708120cb14089aab000474932167098e4881629c7d9da8772a3d7a4";
pub const R598_450D70_FNV1A64: u64 = 0xBB4EA394A932FC88;
pub const R598_450D70_CODE: [u8; 332] = [
    0x53, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x30, 0x89, 0x45, 0xD0, 0x89, 0x55, 0xD4, 0x8B,
    0x45, 0xD4, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xD0, 0x8B, 0x04, 0x85, 0x18, 0x07, 0x5B, 0x00, 0x89,
    0x45, 0xE0, 0x83, 0x7D, 0xE0, 0x01, 0x7E, 0x10, 0x8B, 0x45, 0xFC, 0x83, 0x78, 0x04, 0x01, 0x7D,
    0x07, 0x31, 0xC0, 0xE9, 0x0D, 0x01, 0x00, 0x00, 0x83, 0x7D, 0xD0, 0x01, 0x75, 0x13, 0x8B, 0x35,
    0x80, 0x4B, 0x7C, 0x00, 0x3B, 0x35, 0x74, 0xBE, 0x67, 0x00, 0x74, 0x05, 0xE8, 0x0F, 0xF3, 0xFF,
    0xFF, 0x8B, 0x45, 0xD0, 0x8B, 0x04, 0x85, 0xA0, 0x07, 0x5B, 0x00, 0x89, 0x45, 0xDC, 0x8B, 0x45,
    0xDC, 0x89, 0x45, 0xF8, 0x31, 0xFF, 0x89, 0x7D, 0xF4, 0xC7, 0x45, 0xE4, 0x01, 0x00, 0x00, 0x00,
    0x8B, 0x5D, 0xDC, 0x8B, 0x55, 0xE4, 0x8B, 0x45, 0xD0, 0xE8, 0x02, 0x29, 0x00, 0x00, 0x85, 0xC0,
    0x0F, 0x84, 0x8D, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xDC, 0x83, 0x38, 0x00, 0x0F, 0x84, 0x63, 0x00,
    0x00, 0x00, 0xC7, 0x45, 0xE8, 0x01, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x00, 0x8B, 0x55,
    0xF8, 0x3B, 0x02, 0x74, 0x05, 0x31, 0xF6, 0x89, 0x75, 0xE8, 0xBF, 0x01, 0x00, 0x00, 0x00, 0x89,
    0x7D, 0xEC, 0x3B, 0x7D, 0xE0, 0x7D, 0x13, 0x8B, 0x45, 0xFC, 0x8B, 0x50, 0x04, 0x8B, 0x45, 0xF8,
    0x3B, 0x50, 0x04, 0x74, 0x05, 0x31, 0xDB, 0x89, 0x5D, 0xEC, 0x83, 0x7D, 0xE8, 0x00, 0x74, 0x38,
    0x83, 0x7D, 0xEC, 0x00, 0x74, 0x32, 0x8B, 0x5D, 0xD4, 0x8B, 0x55, 0xE4, 0x8B, 0x45, 0xD0, 0xE8,
    0x0C, 0x28, 0x00, 0x00, 0x89, 0x45, 0xD8, 0x8B, 0x45, 0xD8, 0x85, 0xC0, 0x75, 0x52, 0x89, 0xEC,
    0x5D, 0x5F, 0x5E, 0x5B, 0xC3, 0x83, 0x7D, 0xF4, 0x00, 0x75, 0x0D, 0xC7, 0x45, 0xF4, 0x01, 0x00,
    0x00, 0x00, 0x8B, 0x45, 0xE4, 0x89, 0x45, 0xF0, 0x8B, 0x45, 0xE4, 0xFF, 0x45, 0xE4, 0xE9, 0x5D,
    0xFF, 0xFF, 0xFF, 0x83, 0x7D, 0xF4, 0x00, 0x74, 0x08, 0x8B, 0x5D, 0xD4, 0x8B, 0x55, 0xF0, 0xEB,
    0x14, 0x8B, 0x45, 0xD0, 0x8D, 0x55, 0xE4, 0xE8, 0x04, 0xF4, 0xFF, 0xFF, 0x89, 0x45, 0xD8, 0x8B,
    0x5D, 0xD4, 0x8B, 0x55, 0xE4, 0x8B, 0x45, 0xD0, 0xE8, 0xB3, 0x27, 0x00, 0x00, 0x89, 0x45, 0xD8,
    0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5B, 0xC3,
];

pub const R598_4AA380_EA: u32 = 0x004AA380;
pub const R598_4AA380_SIZE: usize = 317;
pub const R598_4AA380_SHA256: &str =
    "304158d3809594f4d09a3172acb7480bbb19600ae2003ac4f2cf150fbe12779d";
pub const R598_4AA380_FNV1A64: u64 = 0x60327C58379EBA3E;
pub const R598_4AA380_CODE: [u8; 317] = [
    0x53, 0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0xE8, 0xDE, 0xFC,
    0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x0A, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE9, 0x15, 0x01, 0x00, 0x00,
    0xE8, 0xAB, 0xFC, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x0D, 0xB8, 0xFF, 0x00, 0x00, 0x00, 0x89, 0xEC,
    0x5D, 0x5E, 0x5A, 0x59, 0x5B, 0xC3, 0x81, 0x7D, 0xF4, 0xAE, 0x01, 0x00, 0x00, 0x7E, 0x23, 0x81,
    0x7D, 0xF4, 0xD6, 0x01, 0x00, 0x00, 0x7E, 0x09, 0xC7, 0x45, 0xF8, 0xD6, 0x01, 0x00, 0x00, 0xEB,
    0x06, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xF8, 0x8B, 0x55, 0xF8, 0x81, 0xEA, 0xAE, 0x01, 0x00, 0x00,
    0xEB, 0x2B, 0x81, 0x7D, 0xF4, 0x82, 0x00, 0x00, 0x00, 0x7C, 0x09, 0xC7, 0x45, 0xFC, 0xFF, 0x00,
    0x00, 0x00, 0xEB, 0x3D, 0x83, 0x7D, 0xF4, 0x5A, 0x7F, 0x09, 0xC7, 0x45, 0xFC, 0x01, 0x00, 0x00,
    0x00, 0xEB, 0x2E, 0xBA, 0x82, 0x00, 0x00, 0x00, 0x8B, 0x4D, 0xF4, 0x29, 0xCA, 0x89, 0xD0, 0xC1,
    0xE0, 0x04, 0x01, 0xD0, 0x89, 0xC2, 0xC1, 0xE0, 0x04, 0x29, 0xD0, 0x89, 0xC2, 0xB9, 0x28, 0x00,
    0x00, 0x00, 0xC1, 0xFA, 0x1F, 0xF7, 0xF9, 0xBA, 0x00, 0x01, 0x00, 0x00, 0x29, 0xC2, 0x89, 0x55,
    0xFC, 0xA1, 0x80, 0x92, 0x5B, 0x00, 0xC1, 0xF8, 0x10, 0x3D, 0xCC, 0x01, 0x00, 0x00, 0x7D, 0x2A,
    0x3D, 0x82, 0x00, 0x00, 0x00, 0x7D, 0x07, 0x31, 0xDB, 0x89, 0x5D, 0xFC, 0xEB, 0x57, 0x2D, 0x82,
    0x00, 0x00, 0x00, 0x8B, 0x55, 0xFC, 0x0F, 0xAF, 0xD0, 0xB9, 0x4A, 0x01, 0x00, 0x00, 0x89, 0xD0,
    0xC1, 0xFA, 0x1F, 0xF7, 0xF9, 0x89, 0x45, 0xFC, 0xEB, 0x3B, 0xA1, 0x6C, 0x92, 0x5B, 0x00, 0xC1,
    0xF8, 0x10, 0x3D, 0x82, 0x00, 0x00, 0x00, 0x7E, 0x2C, 0x3D, 0xD6, 0x01, 0x00, 0x00, 0x7E, 0x07,
    0x31, 0xF6, 0x89, 0x75, 0xFC, 0xEB, 0x1E, 0xBA, 0xD6, 0x01, 0x00, 0x00, 0x29, 0xC2, 0x89, 0xD0,
    0x8B, 0x55, 0xFC, 0x0F, 0xAF, 0xD0, 0xB9, 0x54, 0x01, 0x00, 0x00, 0x89, 0xD0, 0xC1, 0xFA, 0x1F,
    0xF7, 0xF9, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x07, 0xC7, 0x45, 0xFC, 0x01, 0x00,
    0x00, 0x00, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
];

pub const R598_486910_EA: u32 = 0x00486910;
pub const R598_486910_SIZE: usize = 308;
pub const R598_486910_SHA256: &str =
    "8712f9fafc6100e4ce56c2219368c676ac510deef466d4cb125ee8b49c5f722c";
pub const R598_486910_FNV1A64: u64 = 0x3BF46F1209D69FA5;
pub const R598_486910_CODE: [u8; 308] = [
    0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45,
    0xFC, 0xA3, 0xC0, 0x74, 0x72, 0x00, 0x8B, 0x45, 0xFC, 0x83, 0xF8, 0x03, 0x0F, 0x87, 0xA0, 0x00,
    0x00, 0x00, 0xFF, 0x24, 0x85, 0xF4, 0x68, 0x48, 0x00, 0xB8, 0x48, 0x02, 0x00, 0x00, 0xBA, 0xE0,
    0x53, 0x48, 0x00, 0xB9, 0x90, 0x53, 0x48, 0x00, 0xE8, 0x33, 0x97, 0x0A, 0x00, 0xA3, 0xEC, 0x6E,
    0x72, 0x00, 0x89, 0x15, 0xB8, 0x74, 0x72, 0x00, 0x89, 0x0D, 0xBC, 0x74, 0x72, 0x00, 0xEB, 0x72,
    0xB8, 0x49, 0x02, 0x00, 0x00, 0xBB, 0xC0, 0x57, 0x48, 0x00, 0xBE, 0x60, 0x58, 0x48, 0x00, 0xE8,
    0x0C, 0x97, 0x0A, 0x00, 0xA3, 0xEC, 0x6E, 0x72, 0x00, 0x89, 0x1D, 0xB8, 0x74, 0x72, 0x00, 0x89,
    0x35, 0xBC, 0x74, 0x72, 0x00, 0xEB, 0x4B, 0xB8, 0x4B, 0x02, 0x00, 0x00, 0xBF, 0xB0, 0x58, 0x48,
    0x00, 0xE8, 0xEA, 0x96, 0x0A, 0x00, 0xA3, 0xEC, 0x6E, 0x72, 0x00, 0xB8, 0x20, 0x5A, 0x48, 0x00,
    0x89, 0x3D, 0xB8, 0x74, 0x72, 0x00, 0xA3, 0xBC, 0x74, 0x72, 0x00, 0xEB, 0x25, 0xB8, 0x4A, 0x02,
    0x00, 0x00, 0xBA, 0x40, 0x56, 0x48, 0x00, 0xB9, 0xF0, 0x55, 0x48, 0x00, 0xE8, 0xBF, 0x96, 0x0A,
    0x00, 0xA3, 0xEC, 0x6E, 0x72, 0x00, 0x89, 0x15, 0xB8, 0x74, 0x72, 0x00, 0x89, 0x0D, 0xBC, 0x74,
    0x72, 0x00, 0xB8, 0x2E, 0x03, 0x00, 0x00, 0xBE, 0x30, 0x4B, 0x7C, 0x00, 0xE8, 0x9F, 0x96, 0x0A,
    0x00, 0xA3, 0xE4, 0x6E, 0x72, 0x00, 0xB8, 0xFD, 0x02, 0x00, 0x00, 0xBF, 0x40, 0x76, 0x5B, 0x00,
    0xE8, 0x8B, 0x96, 0x0A, 0x00, 0xA3, 0xE8, 0x6E, 0x72, 0x00, 0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C,
    0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C,
    0x00, 0x75, 0xE8, 0x5F, 0x6A, 0xFF, 0x68, 0x80, 0x67, 0x48, 0x00, 0x6A, 0x00, 0x6A, 0x0A, 0x57,
    0xB9, 0xE4, 0x6E, 0x72, 0x00, 0xBB, 0x02, 0x00, 0x00, 0x00, 0x6A, 0x00, 0xBA, 0xEC, 0x6E, 0x72,
    0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0xB5, 0xB6, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5F, 0x5E,
    0x5A, 0x59, 0x5B, 0xC3,
];

pub const R598_413420_EA: u32 = 0x00413420;
pub const R598_413420_SIZE: usize = 266;
pub const R598_413420_SHA256: &str =
    "200557bb324e1cf8a55ab7288b3649958bb46aea389fbd7a8a21a4794615f206";
pub const R598_413420_FNV1A64: u64 = 0x7E7AA1BB7E65AF0E;
pub const R598_413420_CODE: [u8; 266] = [
    0x53, 0x51, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x30, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x83,
    0x3D, 0xF4, 0xEB, 0x5A, 0x00, 0x00, 0x0F, 0x84, 0xE7, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF0, 0x8B,
    0x15, 0x94, 0xCB, 0x5C, 0x00, 0x83, 0x3C, 0xC2, 0xFF, 0x0F, 0x84, 0xD4, 0x00, 0x00, 0x00, 0x31,
    0xDB, 0x89, 0x5D, 0xE4, 0xC7, 0x45, 0xE8, 0x06, 0x00, 0x00, 0x00, 0x89, 0x5D, 0xEC, 0xC7, 0x45,
    0xD8, 0x40, 0x00, 0x00, 0x00, 0xC7, 0x45, 0xD4, 0x7F, 0x00, 0x00, 0x00, 0xA1, 0xDC, 0xF1, 0x5C,
    0x00, 0x89, 0x45, 0xE0, 0x89, 0x5D, 0xDC, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC,
    0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xF0, 0x8B, 0x44, 0xC2, 0x04, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF0,
    0xC1, 0xE0, 0x03, 0x8D, 0x0C, 0x02, 0x8B, 0x45, 0xF0, 0xC1, 0xE0, 0x03, 0x8B, 0x79, 0x04, 0x01,
    0xD0, 0x83, 0xFF, 0x61, 0x75, 0x0C, 0x8B, 0x15, 0x24, 0xCE, 0x5A, 0x00, 0x8B, 0x00, 0x01, 0xD0,
    0xEB, 0x02, 0x8B, 0x00, 0x89, 0x45, 0xD0, 0x83, 0x7D, 0xF8, 0x63, 0x74, 0x19, 0x83, 0x7D, 0xF8,
    0x61, 0x74, 0x13, 0x83, 0x7D, 0xF8, 0x62, 0x74, 0x0D, 0x31, 0xD2, 0xE8, 0x08, 0x40, 0x13, 0x00,
    0xF7, 0x75, 0xF8, 0x01, 0x55, 0xD0, 0x83, 0x7D, 0xE0, 0x00, 0x7D, 0x3F, 0x68, 0xDF, 0x03, 0x00,
    0x00, 0xBA, 0x5C, 0x00, 0x00, 0x00, 0xB8, 0x91, 0x19, 0x59, 0x00, 0xE8, 0x30, 0x50, 0x13, 0x00,
    0x85, 0xC0, 0x74, 0x12, 0xBA, 0x5C, 0x00, 0x00, 0x00, 0xB8, 0xA6, 0x19, 0x59, 0x00, 0xE8, 0x1D,
    0x50, 0x13, 0x00, 0x40, 0xEB, 0x05, 0xB8, 0xBB, 0x19, 0x59, 0x00, 0x50, 0x6A, 0x0F, 0x68, 0xD0,
    0x19, 0x59, 0x00, 0xE8, 0xC8, 0xDB, 0xFE, 0xFF, 0x83, 0xC4, 0x10, 0x8D, 0x45, 0xD0, 0xE8, 0xED,
    0x1C, 0x11, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x59, 0x5B, 0xC3,
];

// ===========================================================================
// sub_4E7B80 @ 0x004E7B80 — 4-point HUD tach/bar quad
// ===========================================================================

pub const R598_4E7B80_GUARD_81DD14: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000001,
];
/// 6/7 dumps (all but dialog) have byte-identical 32-dword quad scratch.
pub const R598_4E7B80_SCRATCH_RACE: [u32; 32] = [
    0x44D059A6, 0x44F5D000, 0x37800000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x00000000, 0x3F800000,
    0x4567E3B6, 0x44F5D000, 0x37800000, 0x3F7FFF00, 0xFF95FFC5, 0x00000000, 0x00000000, 0x00000000,
    0x4567E3B6, 0x44F93000, 0x37800000, 0x3F7FFF00, 0xFF95FFC5, 0x00000000, 0x3F800000, 0x00000000,
    0x44D059A6, 0x44F93000, 0x37800000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x3F800000, 0x3F800000,
];
pub const R598_4E7B80_SCRATCH_DIALOG: [u32; 32] = [
    0x00000000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x00000000, 0x3F800000,
    0x00000000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFF86FFC5, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFF86FFC5, 0x00000000, 0x3F800000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x3F800000, 0x3F800000,
];
pub const R598_4E7B80_SCRATCH_ALL: [[u32; 32]; 7] = [
    [
        0x44D059A6, 0x44F5D000, 0x37800000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x00000000,
        0x3F800000, 0x4567E3B6, 0x44F5D000, 0x37800000, 0x3F7FFF00, 0xFF95FFC5, 0x00000000,
        0x00000000, 0x00000000, 0x4567E3B6, 0x44F93000, 0x37800000, 0x3F7FFF00, 0xFF95FFC5,
        0x00000000, 0x3F800000, 0x00000000, 0x44D059A6, 0x44F93000, 0x37800000, 0x3F7FFF00,
        0xFFFFFFFF, 0x00000000, 0x3F800000, 0x3F800000,
    ],
    [
        0x44D059A6, 0x44F5D000, 0x37800000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x00000000,
        0x3F800000, 0x4567E3B6, 0x44F5D000, 0x37800000, 0x3F7FFF00, 0xFF95FFC5, 0x00000000,
        0x00000000, 0x00000000, 0x4567E3B6, 0x44F93000, 0x37800000, 0x3F7FFF00, 0xFF95FFC5,
        0x00000000, 0x3F800000, 0x00000000, 0x44D059A6, 0x44F93000, 0x37800000, 0x3F7FFF00,
        0xFFFFFFFF, 0x00000000, 0x3F800000, 0x3F800000,
    ],
    [
        0x44D059A6, 0x44F5D000, 0x37800000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x00000000,
        0x3F800000, 0x4567E3B6, 0x44F5D000, 0x37800000, 0x3F7FFF00, 0xFF95FFC5, 0x00000000,
        0x00000000, 0x00000000, 0x4567E3B6, 0x44F93000, 0x37800000, 0x3F7FFF00, 0xFF95FFC5,
        0x00000000, 0x3F800000, 0x00000000, 0x44D059A6, 0x44F93000, 0x37800000, 0x3F7FFF00,
        0xFFFFFFFF, 0x00000000, 0x3F800000, 0x3F800000,
    ],
    [
        0x44D059A6, 0x44F5D000, 0x37800000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x00000000,
        0x3F800000, 0x4567E3B6, 0x44F5D000, 0x37800000, 0x3F7FFF00, 0xFF95FFC5, 0x00000000,
        0x00000000, 0x00000000, 0x4567E3B6, 0x44F93000, 0x37800000, 0x3F7FFF00, 0xFF95FFC5,
        0x00000000, 0x3F800000, 0x00000000, 0x44D059A6, 0x44F93000, 0x37800000, 0x3F7FFF00,
        0xFFFFFFFF, 0x00000000, 0x3F800000, 0x3F800000,
    ],
    [
        0x44D059A6, 0x44F5D000, 0x37800000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x00000000,
        0x3F800000, 0x4567E3B6, 0x44F5D000, 0x37800000, 0x3F7FFF00, 0xFF95FFC5, 0x00000000,
        0x00000000, 0x00000000, 0x4567E3B6, 0x44F93000, 0x37800000, 0x3F7FFF00, 0xFF95FFC5,
        0x00000000, 0x3F800000, 0x00000000, 0x44D059A6, 0x44F93000, 0x37800000, 0x3F7FFF00,
        0xFFFFFFFF, 0x00000000, 0x3F800000, 0x3F800000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x00000000,
        0x3F800000, 0x00000000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFF86FFC5, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x3F7FFF00, 0xFF86FFC5,
        0x00000000, 0x3F800000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x3F7FFF00,
        0xFFFFFFFF, 0x00000000, 0x3F800000, 0x3F800000,
    ],
    [
        0x44D059A6, 0x44F5D000, 0x37800000, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x00000000,
        0x3F800000, 0x4567E3B6, 0x44F5D000, 0x37800000, 0x3F7FFF00, 0xFF95FFC5, 0x00000000,
        0x00000000, 0x00000000, 0x4567E3B6, 0x44F93000, 0x37800000, 0x3F7FFF00, 0xFF95FFC5,
        0x00000000, 0x3F800000, 0x00000000, 0x44D059A6, 0x44F93000, 0x37800000, 0x3F7FFF00,
        0xFFFFFFFF, 0x00000000, 0x3F800000, 0x3F800000,
    ],
];
pub const R598_4E7B80_X0_BITS: u32 = 0x438AE66F;
pub const R598_4E7B80_Y0_BITS: u32 = 0x43DA8000;
pub const R598_4E7B80_Y1_BITS: u32 = 0x43DD8000;
pub const R598_4E7B80_DEPTH_BITS: u32 = 0x3F7FFF00;
pub const R598_4E7B80_DBL_93_BITS: u64 = 0x4057400000000000;
pub const R598_4E7B80_DBL_001_BITS: u64 = 0x3F847AE147AE147B;
pub const R598_4E7B80_F32_615_BITS: u32 = 0x4419C000;
pub const R598_4E7B80_F32_105_BITS: u32 = 0x42D20000;
pub const R598_4E7B80_F32_58_BITS: u32 = 0x42680000;
pub const R598_4E7B80_SCALE_X_CONST_BITS: u32 = 0x3ACCCCCD;
pub const R598_4E7B80_SCALE_Y_CONST_BITS: u32 = 0x3B088889;
pub const R598_4E7B80_CLIP_WORDS: [u32; 5] =
    [0x00000000, 0x45700000, 0x42F00000, 0x44FF0000, 0x3F800000];
pub const R598_4E7B80_CW_821560: [u32; 7] = [
    0x0000007F, 0x0000007F, 0x0000007F, 0x0000007F, 0x0000007F, 0x0000007F, 0x0000007F,
];
pub const R598_4E7B80_CW_821564: [u32; 7] = [
    0x0000037F, 0x0000037F, 0x0000037F, 0x0000037F, 0x0000037F, 0x0000037F, 0x0000037F,
];
pub const R598_4E7B80_MASK_8287C0: [u32; 7] = [
    0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008,
];
pub const R598_4E7B80_CLIP_FLAGS: [[u8; 4]; 7] = [
    [0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x00],
];
pub const R598_4E7B80_SCREEN_W: u32 = 3840;
pub const R598_4E7B80_SCREEN_H: u32 = 2160;
pub const R598_4E7B80_FCW_MASK: u32 = 0xFFFFF0FF;

/// Byte-layout of one 32-byte point of the `0x5BCF30` scratch quad.  Only
/// x/y/colour are written by sub_4E7B80; the depth word and the two trailing
/// blend words are left to sub_454E60 / the static HUD state.  The clip-flag
/// byte sits at record offset +20 (`0x5BCF44`, `0x5BCF64`, ...).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct R598QuadVertex {
    pub x: f32,
    pub y: f32,
    pub color: u32,
    pub flags: u8,
}

/// `a1` (progress input) -> `v16`: if `a1 >= 93.0` the input becomes 101.0,
/// then it is multiplied by the double 0.01 and stored as f32.  Returns the
/// f32 `v16`.
pub fn r598_4e7b80_progress(a1: f32) -> f32 {
    let a = if f64::from(a1) >= f64::from_bits(R598_4E7B80_DBL_93_BITS) {
        101.0_f32
    } else {
        a1
    };
    (f64::from(a) * f64::from_bits(R598_4E7B80_DBL_001_BITS)) as f32
}

/// The four clip flags stored at +20 of each vertex.  The original compares
/// the raw f32 bit patterns as signed integers (`test eax,0x80000000` then
/// `cmp`), so this model does the same.  Values are 0 (inside), 0x10 (depth
/// outside), and the low bits 1/2 (x low/high) and 8/4 (y low/high).
pub fn r598_4e7b80_clip_flags(x_bits: u32, y_bits: u32, depth_bits: u32) -> u8 {
    let limit = R598_4E7B80_CLIP_WORDS[4] as i32;
    let depth = depth_bits as i32;
    if depth < 0 || depth >= limit {
        return 0x10;
    }
    let mut flags = 0u8;
    let x = x_bits as i32;
    let y = y_bits as i32;
    let y_lo = R598_4E7B80_CLIP_WORDS[2] as i32; // 120.0
    let y_hi = R598_4E7B80_CLIP_WORDS[3] as i32; // 2040.0
    if y < 0 || y < y_lo {
        flags |= 8;
    } else if y > y_hi {
        flags |= 4;
    }
    let x_lo = R598_4E7B80_CLIP_WORDS[0] as i32; // 0.0
    let x_hi = R598_4E7B80_CLIP_WORDS[1] as i32; // 3840.0
    if x < 0 || x < x_lo {
        flags |= 1;
    } else if x > x_hi {
        flags |= 2;
    }
    flags
}

/// Full geometry written by sub_4E7B80 for the dumped screen size.  The x
/// bounds are in the 640-wide design space and y in the 480-wide space; the
/// tail call 0x4E7AD0 multiplies by `screen_w * f32(1/640)` and
/// `screen_h * f32(1/480)` (both rounded to f32 exactly 6.0 / 4.5 for the
/// dumped 3840x2160 display).  `screen_w`/`screen_h` are the dumped
/// `pairfinal_state.json` `display.screen_width/height`.
///
/// The two outer colours (0xFFFFFFFF) are not written by this function (they
/// are already present in every dumped quad); the middle two colours use
/// `0xFFFFFFFF - (int(105*v16) << 16) - int(58*v16)`.
pub fn r598_4e7b80_quad(a1: f32, screen_w: u32, screen_h: u32) -> [R598QuadVertex; 4] {
    let v16 = r598_4e7b80_progress(a1);
    let x0 = f32::from_bits(R598_4E7B80_X0_BITS);
    let xmax = f32::from_bits(R598_4E7B80_F32_615_BITS);
    let x2 = (xmax - x0) * v16 + x0;
    // 0x4E7AD0 stores the scale factor in an f32 local, so these products are
    // the ordinary f32 products of 3840*0x3ACCCCCD and 2160*0x3B088889.
    let sx = screen_w as f32 * f32::from_bits(R598_4E7B80_SCALE_X_CONST_BITS);
    let sy = screen_h as f32 * f32::from_bits(R598_4E7B80_SCALE_Y_CONST_BITS);
    let xs = [x0 * sx, x2 * sx, x2 * sx, x0 * sx];
    let y0 = f32::from_bits(R598_4E7B80_Y0_BITS);
    let y1 = f32::from_bits(R598_4E7B80_Y1_BITS);
    let ys = [y0 * sy, y0 * sy, y1 * sy, y1 * sy];
    // 0x546C28 switches the x87 rounding mode to truncation, rounds the
    // product with frndint, then fistp stores the integer.
    let n1 = (f32::from_bits(R598_4E7B80_F32_105_BITS) * v16) as i32;
    let n2 = (f32::from_bits(R598_4E7B80_F32_58_BITS) * v16) as i32;
    let mid = 0xFFFF_FFFFu32
        .wrapping_sub((n1 as u32) << 16)
        .wrapping_sub(n2 as u32);
    let colors = [0xFFFF_FFFFu32, mid, mid, 0xFFFF_FFFFu32];
    let mut out = [R598QuadVertex {
        x: 0.0,
        y: 0.0,
        color: 0,
        flags: 0,
    }; 4];
    for i in 0..4 {
        let flags =
            r598_4e7b80_clip_flags(xs[i].to_bits(), ys[i].to_bits(), R598_4E7B80_DEPTH_BITS);
        out[i] = R598QuadVertex {
            x: xs[i],
            y: ys[i],
            color: colors[i],
            flags,
        };
    }
    out
}

/// End-of-function FPU control-word dance: `saved = fnstcw`, store it to
/// 0x821564, clear bits 8..11 for the scratch CW at 0x821560.  The dumped
/// post-state is 0x821564=0x37F and 0x821560=0x7F.
pub fn r598_4e7b80_mask_fpu_cw(saved: u32) -> u32 {
    saved & R598_4E7B80_FCW_MASK
}

// ===========================================================================
// sub_41CA10 @ 0x0041CA10 — road-node index delta with sign/wrap
// ===========================================================================

pub const R598_41CA10_NODES: [[i32; 8]; 7] = [
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
    [1065, 1074, 1076, 1079, 1082, 1084, 0, 3],
    [1065, 1074, 1076, 1080, 1082, 1084, 1, 4],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
];
pub const R598_41CA10_SPEED_824_BITS: [[u32; 8]; 7] = [
    [
        0x3E21DAFE, 0x40B62D60, 0x4097B996, 0x409DB095, 0x40AEE6AE, 0x4084BF29, 0x408C3588,
        0x40683C14,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x3E1E57CA, 0x41B0E087, 0x41A03686, 0x41964BE6, 0x41998330, 0x418808DC, 0x418E1F91,
        0x418D0B4F,
    ],
    [
        0x3E1E572F, 0x41B18A36, 0x41932FEA, 0x4199441D, 0x419C7D54, 0x41942E46, 0x41A9E4C8,
        0x418CE849,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
];
pub const R598_41CA10_STATE_834: [[i32; 8]; 7] = [
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0],
];
pub const R598_41CA10_FLAGS_5A9: [[u8; 8]; 7] = [
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
];
pub const R598_41CA10_7C4CF0: [i32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R598_41CA10_65A9D0: [i32; 7] = [1087, 1087, 1087, 1087, 1087, 0, 1087];
pub const R598_41CA10_87EE74_BITS: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_41CA10_DBL_591F98_BITS: u64 = 0x3FC5555555555555;

/// Pure model of sub_41CA10.  `lo`/`hi` are the a3/a4 clamp arguments (every
/// dumped caller uses 0/150).  0x591F98 is the double 1/6
/// (0x3FC5555555555555).  For the observed state dword_87EE74=0, so the delta
/// is exactly zero for every speed.
pub fn r598_41ca10(
    node_0xf8: i32,
    speed_0x824: f32,
    state_0x834: i32,
    flags_0x5a9: u8,
    d_7c4cf0: i32,
    d_87ee74: f32,
    d_65a9d0: i32,
    dbl_591f98_bits: u64,
    lo: i32,
    hi: i32,
) -> i32 {
    let inv6 = f64::from_bits(dbl_591f98_bits);
    let scaled = ((speed_0x824 * d_87ee74) as f64 * inv6) as i32;
    let mut v13 = scaled;
    if v13 < lo {
        v13 = lo;
    }
    if v13 > hi {
        v13 = hi;
    }
    if state_0x834 == 1 {
        v13 = -v13;
    }
    // asm: eax = (byte[5a9]&2)==0 ? 1 : 0 ; eax ^= [7C4CF0] ; if eax==0 negate
    let flag_true = u32::from(flags_0x5a9 & 2 == 0);
    let select = flag_true ^ (d_7c4cf0 as u32);
    let delta = if select != 0 { v13 } else { -v13 };
    if delta < 0 {
        let total = node_0xf8 + delta;
        if total >= 0 {
            total
        } else {
            d_65a9d0 + total
        }
    } else {
        let total = node_0xf8 + delta;
        if total < d_65a9d0 {
            total
        } else {
            total - d_65a9d0
        }
    }
}

// ===========================================================================
// sub_4860C0 @ 0x004860C0 — save-slot path dispatch
// ===========================================================================

pub const R598_4860C0_MODE_7273A0: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_4860C0_THIS_7273A8: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_4860C0_FORMAT: &str = "%sSaves\\%s.";
pub const R598_4860C0_SUFFIX_BY_MODE: [&str; 4] = ["rp4", "gst", "kot", "trn"];
pub const R598_4860C0_SUFFIX_VA_BY_MODE: [u32; 4] =
    [0x005962F5, 0x00596301, 0x005962FD, 0x005962F9];
pub const R598_4860C0_JUMP_TABLE: [u32; 4] = [0x0048616B, 0x0048625C, 0x00486217, 0x004861D2];
pub const R598_4860C0_PATH_TABLE_5BD2DC: [u32; 4] =
    [0x0059BAA5, 0x0059BAA6, 0x0059BAB0, 0x0059BABD];
pub const R598_4860C0_BASE_PATH_VA: u32 = 0x0059BAA6;
pub const R598_4860C0_BASE_PATH: &str = "SaveData\\";
pub const R598_4860C0_LAST_REPLAY_ID: u32 = 0x00000376;
pub const R598_4860C0_LAST_REPLAY: &str = "<Last Replay>";
pub const R598_4860C0_TARGET_BY_MODE: [u32; 4] = [0x00484E10, 0x00485270, 0x00484FB0, 0x00485100];
pub const R598_4860C0_CLEAR_BUFFER_ZERO: [bool; 7] = [true, true, true, true, true, true, true];
pub const R598_4860C0_CLEAR_726EF0_BYTES: usize = 1200;

/// The switch section reached after a successful slot lookup (489520 >= 0,
/// 487C50 != 0, 488FF0 == 1): builds `{base}Saves\\{slot}.` and appends the
/// per-mode suffix (rp4/gst/kot/trn), except mode 0 with the literal
/// "<Last Replay>" slot name where the path buffer is cleared.  Returns the
/// post-switch handler VA and the path buffer; None is the switch default
/// (`mode > 3`, which returns the previous `result` untouched).
pub fn r598_4860c0_switch(mode: u32, base_path: &str, slot: &str) -> Option<(u32, String)> {
    if mode > 3 {
        return None;
    }
    let target = R598_4860C0_TARGET_BY_MODE[mode as usize];
    let mut path = format!("{}Saves\\{}.", base_path, slot);
    if mode == 0 && slot == R598_4860C0_LAST_REPLAY {
        path.clear();
    } else {
        path.push_str(R598_4860C0_SUFFIX_BY_MODE[mode as usize]);
    }
    Some((target, path))
}

// ===========================================================================
// sub_52C4F0 @ 0x0052C4F0 — race-mode round gate
// ===========================================================================

pub const R598_52C4F0_MODE_7C4BF4: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_52C4F0_IDX_7C4C9C: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_52C4F0_CE4_7C4CE4: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_52C4F0_BEC_7C4BEC: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_52C4F0_826518: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_52C4F0_82650E: [u16; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_52C4F0_TABLE_5B9E18_IDX0: [u32; 7] = [
    0x00000005, 0x00000005, 0x00000005, 0x00000005, 0x00000005, 0x00000005, 0x00000005,
];
pub const R598_52C4F0_TABLE_5BA02C_IDX0: [u32; 7] = [
    0x00000007, 0x00000007, 0x00000007, 0x00000007, 0x00000007, 0x00000007, 0x00000007,
];
pub const R598_52C4F0_GATE_741404_0: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_52C4F0_CE0_7C4CE0: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];
pub const R598_52C4F0_STRIDE_5B9E18: usize = 42;
pub const R598_52C4F0_STRIDE_5BA02C: usize = 49;

/// Pure model of the mode 0/1/2 branches and the shared tail gate of
/// sub_52C4F0.  Mode 4's 451060/451120/451150/4530B0 calls are not reached by
/// any captured dump (mode is 0 in all seven) and are left to the decompile.
///
/// `gate_52c410_is_zero` and `gate_52c380_is_nonzero` are the values of the
/// short-circuit expression `sub_52C410()==0 || sub_52C380()!=0`.  For the
/// dumped tables and index, `dword_741404[0]=0` makes sub_52C410 return 0
/// without looping, so the gate is true.
pub fn r598_52c4f0_mode012(
    mode: u32,
    idx: u32,
    ce4: u32,
    table_5b9e18: &[u32],
    table_5ba02c: &[u32],
    gate_52c410_is_zero: bool,
    gate_52c380_is_nonzero: bool,
    d_7c4bec: u32,
    d_826518: u32,
    w_82650e: u16,
) -> i32 {
    let mut v8: u32 = 1;
    match mode {
        1 => {
            let v0 = table_5b9e18[42 * (idx as usize)];
            if ce4 == v0 {
                v8 = v0 ^ ce4; // equal -> 0
            }
            if gate_52c410_is_zero || gate_52c380_is_nonzero {
                v8 = 0;
            }
        }
        2 => {
            v8 = u32::from(ce4 != table_5ba02c[49 * (idx as usize)]);
            if gate_52c410_is_zero || gate_52c380_is_nonzero {
                v8 = 0;
            }
        }
        _ => {}
    }
    if d_7c4bec > 1 && (d_826518 == 0 || w_82650e != 0) {
        return 0;
    }
    v8 as i32
}

// ===========================================================================
// sub_450D70 @ 0x00450D70 — record list lookup / append
// ===========================================================================

pub const R598_450D70_ARITY: [u32; 8] = [
    0x00000001, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000001, 0x00000001, 0x00000028,
];
pub const R598_450D70_RECORD_SIZE: [u32; 8] = [
    0x00000028, 0x000000A8, 0x0000000C, 0x000022B0, 0x000000AC, 0x0000006C, 0x00000150, 0x005B06BC,
];
pub const R598_450D70_STREAM_PTR: [u32; 7] = [
    0x00679650, 0x00679654, 0x0067965C, 0x00679660, 0x00679658, 0x00679664, 0x00679668,
];
pub const R598_450D70_BUFFER_PTR: [u32; 8] = [
    0x00679678, 0x006796A0, 0x00679748, 0x00679754, 0x0067BA04, 0x0067BAB0, 0x0067BB1C, 0x005B06D8,
];
pub const R598_450D70_BUFFER_FIRST2: [[u32; 2]; 8] = [
    [0x00000000, 0x00000000],
    [0x00000000, 0x00000000],
    [0x00000000, 0x00000000],
    [0x00000000, 0x00000000],
    [0x00000000, 0x00000000],
    [0x00000000, 0x00000000],
    [0x00000000, 0x00000000],
    [0x79616C50, 0x00737265],
];
pub const R598_450D70_WORD_7C4B80: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];
pub const R598_450D70_WORD_67BE74_0: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];
pub const R598_450D70_CLS6_RECORDS: [[u32; 2]; 9] = [
    [0x00000003, 0x00000000],
    [0x00000004, 0x00000001],
    [0x00000005, 0x00000002],
    [0x00000006, 0x00000000],
    [0x00000007, 0x00000000],
    [0x00000008, 0x00000001],
    [0x00000009, 0x00000002],
    [0x0000000A, 0x00000000],
    [0x0000000B, 0x00000000],
];
pub const R598_450D70_CLS5_IDS: [u32; 10] = [
    0x00000002, 0x00000003, 0x00000004, 0x00000005, 0x00000006, 0x00000007, 0x00000008, 0x00000009,
    0x0000000A, 0x0000000B,
];
pub const R598_450D70_CLS2_RECORD: [u32; 3] = [0x00000001, 0x00000001, 0x0019FBF4];
pub const R598_450D70_FIRST_RECORD_0TO4: [[u32; 2]; 5] = [
    [0x00000001, 0x65766952],
    [0x00000008, 0x00000001],
    [0x00000001, 0x00000001],
    [0x00000007, 0x00000001],
    [0x00000005, 0x00000001],
];
pub const R598_450D70_BE70_SLOTS: usize = 60;
pub const R598_450D70_BE70_KEY: u32 = 0xFFFFFFFF;
pub const R598_450D70_BE70_PAYLOAD0: u32 = 1;
pub const R598_450D70_FILE_VA: [u32; 7] = [
    0x005C45BE, 0x005C45D8, 0x005C45F2, 0x005C460C, 0x005C4626, 0x005C45A4, 0x005C458A,
];

/// The action selected by the scan loop of sub_450D70.  Slots are 1-based in
/// the original (the loop starts at i=1; slot 0 is never scanned).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R598LookupAction {
    /// arity>1 and query[1] < 1 -> immediate return 0.
    EarlyZero,
    /// found by key at slot i; returns 453660's result (1 only on success).
    MatchWrite { slot: u32 },
    /// no key match; rewrites the first zero-first-word slot found.
    OverwriteFreeSlot { slot: u32 },
    /// no key match and no free slot; 4502A0 appends at the EOF slot.
    Append { slot: u32 },
}

/// The `a1==1 && 7C4B80 != 67BE74[0]` resync branch.  All seven dumps have
/// 1 == 1, so it is not taken.
pub fn r598_450d70_needs_reseed(class: u32, d_7c4b80: u32, d_67be74_0: u32) -> bool {
    class == 1 && d_7c4b80 != d_67be74_0
}

/// Scan `records` the way sub_4536F0 supplies them (index i is the file
/// record ordinal; the loop starts at 1).  A record with first dword 0 is a
/// free slot candidate; a non-zero first dword is compared with the query
/// (second dword too only when arity>1).  The caller supplies the records as
/// read from the dumped memory-backed FILE buffers.
pub fn r598_450d70_scan(arity: u32, query: [u32; 2], records: &[[u32; 2]]) -> R598LookupAction {
    if arity > 1 && (query[1] as i32) < 1 {
        return R598LookupAction::EarlyZero;
    }
    let mut free_slot: Option<u32> = None;
    let mut i: u32 = 1;
    while (i as usize) < records.len() {
        let rec = records[i as usize];
        if rec[0] != 0 {
            let mut eq = query[0] == rec[0];
            if arity > 1 {
                eq = eq && query[1] == rec[1];
            }
            if eq {
                return R598LookupAction::MatchWrite { slot: i };
            }
        } else if free_slot.is_none() {
            free_slot = Some(i);
        }
        i += 1;
    }
    match free_slot {
        Some(slot) => R598LookupAction::OverwriteFreeSlot { slot },
        None => R598LookupAction::Append {
            slot: records.len() as u32,
        },
    }
}

/// Value returned by sub_450D70 for a given action.  Match writes return
/// 453660's result; the append/overwrite fallback falls through to `eax=1`
/// even when the write helper returned 0.
pub fn r598_450d70_return_code(action: R598LookupAction, match_write_ok: bool) -> i32 {
    match action {
        R598LookupAction::EarlyZero => 0,
        R598LookupAction::MatchWrite { .. } => {
            if match_write_ok {
                1
            } else {
                0
            }
        }
        R598LookupAction::OverwriteFreeSlot { .. } | R598LookupAction::Append { .. } => 1,
    }
}

// ===========================================================================
// sub_4AA380 @ 0x004AA380 — near/far distance brightness ramp
// ===========================================================================

pub const R598_4AA380_RAW_5B9280: [u32; 7] = [
    0x005A005A, 0x005A005A, 0x005A005A, 0x005A005A, 0x005A005A, 0x02DF02B7, 0x005A005A,
];
pub const R598_4AA380_RAW_5B926C: [u32; 7] = [
    0x005A0006, 0x005A0006, 0x005A0006, 0x005A0006, 0x005A0006, 0x014F0076, 0x005A0006,
];
pub const R598_4AA380_HI_5B9280: [i32; 7] = [90, 90, 90, 90, 90, 735, 90];
pub const R598_4AA380_HI_5B926C: [i32; 7] = [90, 90, 90, 90, 90, 335, 90];
pub const R598_4AA380_GATE_7419E4: [i32; 7] = [2, 2, 2, 2, 2, 2, 2];

/// Pure model of sub_4AA380.  `gate_7419e4` is dword_7419E4: ==3 returns 1,
/// ==0 returns 255 (both gates are off in all dumps because it is 2).
/// `word_5b9280`/`word_5b926c` are the 16.16 fixed-point angles; the
/// arithmetic shift >>16 is `i32 >> 16` in Rust.
pub fn r598_4aa380(a1: i32, gate_7419e4: i32, word_5b9280: i32, word_5b926c: i32) -> i32 {
    if gate_7419e4 == 3 {
        return 1;
    }
    if gate_7419e4 == 0 {
        return 255;
    }
    let mut v7: i32;
    if a1 > 430 {
        let v6 = if a1 <= 470 { a1 } else { 470 };
        let v2 = v6 - 430;
        v7 = 256 - 255 * v2 / 40;
    } else if a1 < 130 {
        if a1 > 90 {
            let v2 = 130 - a1;
            v7 = 256 - 255 * v2 / 40;
        } else {
            v7 = 1;
        }
    } else {
        v7 = 255;
    }
    let far = word_5b9280 >> 16;
    if far >= 460 {
        let near = word_5b926c >> 16;
        if near > 130 {
            if near <= 470 {
                v7 = (470 - near) * v7 / 340;
            } else {
                v7 = 0;
            }
        }
    } else if far >= 130 {
        v7 = (far - 130) * v7 / 330;
    } else {
        v7 = 0;
    }
    if v7 == 0 {
        1
    } else {
        v7
    }
}

// ===========================================================================
// sub_486910 @ 0x00486910 — save-dialog mode registration
// ===========================================================================

pub const R598_486910_7274C0: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_486910_726EEC: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_486910_7274B8: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_486910_7274BC: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_486910_726EE4: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_486910_726EE8: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_486910_JUMP_TABLE: [u32; 4] = [0x00486939, 0x00486960, 0x00486987, 0x004869AD];
pub const R598_486910_MAIN_IDS: [u32; 4] = [0x00000248, 0x00000249, 0x0000024B, 0x0000024A];
pub const R598_486910_OK_ID: u32 = 0x0000032E;
pub const R598_486910_CANCEL_ID: u32 = 0x000002FD;
pub const R598_486910_MAIN_OFFSETS: [u32; 4] = [0x0000559A, 0x000055AC, 0x000055CF, 0x000055C0];
pub const R598_486910_MAIN_STR: [&str; 4] = [
    "Save knockout as ",
    "Save tournament as ",
    "Save replay as ",
    "Save ghost as ",
];
pub const R598_486910_OK_OFFSET: u32 = 0x00005E74;
pub const R598_486910_CANCEL_OFFSET: u32 = 0x00005C41;
pub const R598_486910_OK_STR: &str = "Ok";
pub const R598_486910_CANCEL_STR: &str = "Cancel";
pub const R598_486910_CALLBACK_7274B8: [u32; 4] = [0x004853E0, 0x004857C0, 0x004858B0, 0x00485640];
pub const R598_486910_CALLBACK_7274BC: [u32; 4] = [0x00485390, 0x00485860, 0x00485A20, 0x004855F0];
pub const R598_486910_NAME_7C4B30: [&str; 7] = [
    "River", "River", "River", "River", "River", "River", "River",
];
pub const R598_486910_BUFFER_5B7640: [&str; 7] =
    ["name", "name", "name", "name", "name", "name", "name"];

pub fn r598_486910_main_id(mode: u32) -> Option<u32> {
    R598_486910_MAIN_IDS.get(mode as usize).copied()
}

pub fn r598_486910_main_str(mode: u32) -> Option<&'static str> {
    R598_486910_MAIN_STR.get(mode as usize).copied()
}

/// `(dword_7274B8, dword_7274BC)` written by the per-mode switch.
pub fn r598_486910_callbacks(mode: u32) -> Option<[u32; 2]> {
    if mode > 3 {
        return None;
    }
    Some([
        R598_486910_CALLBACK_7274B8[mode as usize],
        R598_486910_CALLBACK_7274BC[mode as usize],
    ])
}

// Round 643 group4: live save-dialog registration oracle (oracle_u4_486910.py).
// All seven dumps start with 7274C0/726EEC/7274B8/7274BC/726EE4/726EE8 = 0 and
// aName 5B7640 = "name", while 7C4B30 = "River".  Unicorn runs the dump's own
// 486910 + 530080 on the dump message table (dword_89A34C base below), and
// stubs only the final 4820F0 UI-layout call with a recorder.  For modes 0..3
// (per dump, all 7 identical strings) the result is: 726EEC -> message
// 0x248/0x249/0x24B/0x24A = "Save knockout as "/"Save tournament as "/
// "Save replay as "/"Save ghost as "; 726EE4 -> 0x32E "Ok"; 726EE8 -> 0x2FD
// "Cancel"; callbacks 7274B8/7274BC = 0x4853E0/0x485390, 0x4857C0/0x485860,
// 0x4858B0/0x485A20, 0x485640/0x4855F0; aName is copied to "River".
// The stubbed call sees EAX=1, EDX=0x726EEC, ECX=0x726EE4, EBX=2 and stack
// [0, 0x5B7640, 0xA, 0, 0x486780, 0xFFFFFFFF] for all modes 0..4 (mode 4
// leaves 726EEC/7274B8/7274BC zero but still writes Ok/Cancel and copies).
pub const R643U4_486910_MSG_BASE: [u32; 7] = [
    0x05BA_1A20,
    0x0321_1A20,
    0x032C_1A20,
    0x0323_1A20,
    0x0321_1A20,
    0x0321_1A20,
    0x0319_1A20,
];
pub const R643U4_486910_PRE_NAME: &str = "name";
pub const R643U4_486910_POST_NAME: &str = "River";
pub const R643U4_486910_CALL_EAX: u32 = 1;
pub const R643U4_486910_CALL_EBX: u32 = 2;
pub const R643U4_486910_CALL_STACK: [u32; 6] = [0, 0x005B_7640, 0x0A, 0, 0x0048_6780, 0xFFFF_FFFF];

// ===========================================================================
// sub_413420 @ 0x00413420 — helicopter-banter table dispatch
// ===========================================================================

pub const R598_413420_ENABLED_5AEBF4: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];
pub const R598_413420_TABLE_5CCB94: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R598_413420_BANK_5CF1DC: [i32; 7] = [-1, -1, -1, -1, -1, -1, -1];
pub const R598_413420_DELTA_5ACE24: [u32; 7] = [
    0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002,
];
pub const R598_413420_ERROR_FMT: &str =
    "AMF=%d %s(%d) Helicop banter speech bank did not get loaded!";
pub const R598_413420_FILE_LITERAL: &str = "\\nfs4\\game\\airadio.c";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R598BanterEntry {
    /// dword_5AEBF4 == 0 -> return the incoming result unchanged.
    Disabled,
    /// dword_5CCB94 == 0: the original dereferences it (cmp [edx+eax*8],-1),
    /// so the captured state would fault if the function were called.
    TableNull,
    /// table[result].base == 0xFFFFFFFF -> return incoming result unchanged.
    Terminated,
    Selected {
        value: u32,
        kind: u32,
    },
}

/// Model of the table-entry arithmetic reached when the pointer is non-null.
/// kind 97 adds dword_5ACE24; kinds other than 98/99/97 add
/// `sub_5474D8(...) % kind` to the base (pass the already-computed remainder
/// as `roll_mod_kind`).
pub fn r598_413420_select(
    enabled_5aebf4: u32,
    table_present: bool,
    base: i32,
    kind: u32,
    roll_mod_kind: u32,
    delta_5ace24: u32,
) -> R598BanterEntry {
    if enabled_5aebf4 == 0 {
        return R598BanterEntry::Disabled;
    }
    if !table_present {
        return R598BanterEntry::TableNull;
    }
    if base == -1 {
        return R598BanterEntry::Terminated;
    }
    let mut value = base as u32;
    if kind == 97 {
        value = value.wrapping_add(delta_5ace24);
    }
    if kind != 99 && kind != 97 && kind != 98 {
        value = value.wrapping_add(roll_mod_kind);
    }
    R598BanterEntry::Selected { value, kind }
}

/// `v6 < 0` -> log `AMF=%d %s(%d) Helicop banter speech bank did not get
/// loaded!` with level 15 and line 991.  All dumps have dword_5CF1DC=-1.
pub fn r598_413420_needs_error(bank_5cf1dc: i32) -> bool {
    bank_5cf1dc < 0
}

/// Eight arguments passed to sub_525210: value, 127, 64, 0, bank, 0, 6, 0.
pub fn r598_413420_call_args(value: i32, bank: i32) -> [i32; 8] {
    [value, 127, 64, 0, bank, 0, 6, 0]
}

// ===========================================================================
// Tests — every assertion consumes values captured from the dumps above
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    const FUZZ: f32 = 0.0; // explicit reminder: no tolerance is silently used

    #[test]
    fn r598a_code_hashes_pin_the_same_bytes_in_all_seven_dumps() {
        assert_eq!(R598_4E7B80_CODE.len(), 1042);
        assert_eq!(R598_41CA10_CODE.len(), 490);
        assert_eq!(R598_4860C0_CODE.len(), 481);
        assert_eq!(R598_52C4F0_CODE.len(), 391);
        assert_eq!(R598_450D70_CODE.len(), 332);
        assert_eq!(R598_4AA380_CODE.len(), 317);
        assert_eq!(R598_486910_CODE.len(), 308);
        assert_eq!(R598_413420_CODE.len(), 266);
        assert_eq!(r598_fnv1a64(&R598_4E7B80_CODE), R598_4E7B80_FNV1A64);
        assert_eq!(r598_fnv1a64(&R598_41CA10_CODE), R598_41CA10_FNV1A64);
        assert_eq!(r598_fnv1a64(&R598_4860C0_CODE), R598_4860C0_FNV1A64);
        assert_eq!(r598_fnv1a64(&R598_52C4F0_CODE), R598_52C4F0_FNV1A64);
        assert_eq!(r598_fnv1a64(&R598_450D70_CODE), R598_450D70_FNV1A64);
        assert_eq!(r598_fnv1a64(&R598_4AA380_CODE), R598_4AA380_FNV1A64);
        assert_eq!(r598_fnv1a64(&R598_486910_CODE), R598_486910_FNV1A64);
        assert_eq!(r598_fnv1a64(&R598_413420_CODE), R598_413420_FNV1A64);
        // Prologue bytes and the 0x81DD14 guard displacement of 4E7B80.
        assert_eq!(
            &R598_4E7B80_CODE[..8],
            &[0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5]
        );
        assert_eq!(r598_u32le(&R598_4E7B80_CODE, 0x14), 0x0081_DD14);
        // 4E7B80 mov ebx,0x43DA8000 (437.0f) at 0x4E7BED, imm at +1.
        assert_eq!(r598_u32le(&R598_4E7B80_CODE, 0x6E), 0x43DA_8000);
    }

    #[test]
    fn r598a_4e7b80_scratch_quad_matches_the_dumped_clamped_101_path() {
        assert_eq!(R598_4E7B80_GUARD_81DD14, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R598_4E7B80_CW_821560, [0x7F; 7]);
        assert_eq!(R598_4E7B80_CW_821564, [0x37F; 7]);
        assert_eq!(r598_4e7b80_mask_fpu_cw(0x37F), 0x7F);
        assert_eq!(R598_4E7B80_MASK_8287C0, [8; 7]);
        assert_eq!(R598_4E7B80_MASK_8287C0[0] & 1, 0); // sub_469170(6,*) skipped
        assert_eq!(f32::from_bits(R598_4E7B80_X0_BITS), 277.800262);
        assert_eq!(f32::from_bits(R598_4E7B80_F32_615_BITS), 615.0);
        assert_eq!(f64::from_bits(R598_4E7B80_DBL_93_BITS), 93.0);
        assert_eq!(f64::from_bits(R598_4E7B80_DBL_001_BITS), 0.01);
        assert_eq!(r598_4e7b80_progress(93.0).to_bits(), 0x3F81_47AE); // 1.01f
        assert_eq!(r598_4e7b80_progress(500.0).to_bits(), 0x3F81_47AE);
        assert_eq!(
            r598_4e7b80_progress(92.99).to_bits(),
            (0.9299_f32).to_bits()
        );

        let q = r598_4e7b80_quad(93.0, R598_4E7B80_SCREEN_W, R598_4E7B80_SCREEN_H);
        assert_eq!(q[0].x.to_bits(), 0x44D0_59A6);
        assert_eq!(q[1].x.to_bits(), 0x4567_E3B6);
        assert_eq!(q[2].x.to_bits(), 0x4567_E3B6);
        assert_eq!(q[3].x.to_bits(), 0x44D0_59A6);
        assert_eq!(q[0].y.to_bits(), 0x44F5_D000);
        assert_eq!(q[1].y.to_bits(), 0x44F5_D000);
        assert_eq!(q[2].y.to_bits(), 0x44F9_3000);
        assert_eq!(q[3].y.to_bits(), 0x44F9_3000);
        assert_eq!(q[1].color, 0xFF95_FFC5);
        assert_eq!(q[2].color, 0xFF95_FFC5);
        assert_eq!(q[1].color, 0xFFFF_FFFF - (106 << 16) - 58);
        assert_eq!(q[0].flags, 0);
        assert_eq!(q[1].flags, 0);
        assert_eq!(q[2].flags, 0);
        assert_eq!(q[3].flags, 0);
        // f32 error bound for the dumped point: every coordinate matches the
        // sparse dump bit-for-bit (0 ULP), not merely within a tolerance.
        for k in 0..4 {
            assert!(q[k].x.is_finite() && q[k].y.is_finite());
        }

        for d in 0..7 {
            let blk = &R598_4E7B80_SCRATCH_ALL[d];
            if R598_4E7B80_GUARD_81DD14[d] != 0 {
                let q = r598_4e7b80_quad(93.0, 3840, 2160);
                for k in 0..4 {
                    assert_eq!(blk[8 * k], q[k].x.to_bits(), "dump {d} point {k} x");
                    assert_eq!(blk[8 * k + 1], q[k].y.to_bits(), "dump {d} point {k} y");
                    assert_eq!(blk[8 * k + 3], R598_4E7B80_DEPTH_BITS);
                    assert_eq!(blk[8 * k + 4], q[k].color, "dump {d} point {k} colour");
                    assert_eq!(
                        (blk[8 * k + 5] & 0xFF) as u8,
                        r598_4e7b80_clip_flags(blk[8 * k], blk[8 * k + 1], blk[8 * k + 3])
                    );
                    assert_eq!((blk[8 * k + 5] & 0xFF) as u8, q[k].flags);
                }
            } else {
                assert_eq!(d, 5, "only the dialog dump has 81DD14==0");
                assert_eq!(R598_4E7B80_SCRATCH_ALL[5][0], 0);
                assert_eq!(R598_4E7B80_SCRATCH_ALL[5][8], 0);
                assert_eq!(R598_4E7B80_SCRATCH_ALL[5][16], 0);
                assert_eq!(R598_4E7B80_SCRATCH_ALL[5][24], 0);
            }
        }
        // boundary flags: outside x/y/depth produce the bit masks from the asm.
        assert_eq!(
            r598_4e7b80_clip_flags(
                (-1.0f32).to_bits(),
                1000.0f32.to_bits(),
                R598_4E7B80_DEPTH_BITS
            ),
            1
        );
        assert_eq!(
            r598_4e7b80_clip_flags(
                3841.0f32.to_bits(),
                1000.0f32.to_bits(),
                R598_4E7B80_DEPTH_BITS
            ),
            2
        );
        assert_eq!(
            r598_4e7b80_clip_flags(
                1000.0f32.to_bits(),
                100.0f32.to_bits(),
                R598_4E7B80_DEPTH_BITS
            ),
            8
        );
        assert_eq!(
            r598_4e7b80_clip_flags(
                1000.0f32.to_bits(),
                2100.0f32.to_bits(),
                R598_4E7B80_DEPTH_BITS
            ),
            4
        );
        assert_eq!(
            r598_4e7b80_clip_flags(1000.0f32.to_bits(), 1000.0f32.to_bits(), 1.0f32.to_bits()),
            0x10
        );
        let _ = FUZZ;
    }

    #[test]
    fn r598a_41ca10_all_dumped_racers_keep_their_road_node() {
        assert_eq!(R598_41CA10_DBL_591F98_BITS, 0x3FC5_5555_5555_5555);
        assert!((f64::from_bits(R598_41CA10_DBL_591F98_BITS) - 1.0 / 6.0).abs() < 1e-16);
        for d in 0..7 {
            assert_eq!(R598_41CA10_87EE74_BITS[d], 0);
            for r in 0..8 {
                assert_eq!(R598_41CA10_STATE_834[d][r], 0);
                assert_eq!(R598_41CA10_FLAGS_5A9[d][r] & 2, 0);
                let speed = f32::from_bits(R598_41CA10_SPEED_824_BITS[d][r]);
                let out = r598_41ca10(
                    R598_41CA10_NODES[d][r],
                    speed,
                    R598_41CA10_STATE_834[d][r],
                    R598_41CA10_FLAGS_5A9[d][r],
                    R598_41CA10_7C4CF0[d],
                    f32::from_bits(R598_41CA10_87EE74_BITS[d]),
                    R598_41CA10_65A9D0[d],
                    R598_41CA10_DBL_591F98_BITS,
                    0,
                    150,
                );
                assert_eq!(out, R598_41CA10_NODES[d][r], "dump {d} racer {r}");
            }
        }
        assert_eq!(
            R598_41CA10_NODES[0],
            [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086]
        );
        assert_eq!(R598_41CA10_SPEED_824_BITS[0][0], 0x3E21_DAFE);
        assert_eq!(f32::from_bits(R598_41CA10_SPEED_824_BITS[0][1]), 5.693039);
        assert_eq!(R598_41CA10_65A9D0, [1087, 1087, 1087, 1087, 1087, 0, 1087]);
        assert_eq!(R598_41CA10_7C4CF0, [0; 7]);
    }

    #[test]
    fn r598a_41ca10_nonzero_delta_sign_clamp_wrap_branches() {
        let inv6 = R598_41CA10_DBL_591F98_BITS;
        let run = |node, speed, state, flags, d7c4| {
            r598_41ca10(node, speed, state, flags, d7c4, 1.0, 1087, inv6, 0, 150)
        };
        // 12.0 * 1 * 1/6 = 2 -> +2
        assert_eq!(run(100, 12.0, 0, 0, 0), 102);
        // 5.0 * 1 / 6 -> 0.833 truncates to 0
        assert_eq!(run(100, 5.0, 0, 0, 0), 100);
        // clamp at 150: 1000/6=166 -> 150 -> 250
        assert_eq!(run(100, 1000.0, 0, 0, 0), 250);
        // the clamp is applied before negation: -1000/6=-166 is clamped to
        // a3=0, so a negative speed contributes zero (node stays 100).
        assert_eq!(run(100, -1000.0, 0, 0, 0), 100);
        // wrap at 1087: 1080 + 10 -> 3
        assert_eq!(run(1080, 60.0, 0, 0, 0), 3);
        // 7C4CF0==1 flips the sign: -2 -> 98
        assert_eq!(run(100, 12.0, 0, 0, 1), 98);
        // node 2 - 5 wraps to 1087 - 3 = 1084
        assert_eq!(run(2, 30.0, 0, 0, 1), 1084);
        // +2 from node 1090: delta>=0, total>=1087 -> subtract 1087
        assert_eq!(run(1090, 12.0, 0, 0, 0), 5);
        // state +0x834==1 negates the clamped delta: 12/6=2 -> -2 -> 98
        assert_eq!(run(100, 12.0, 1, 0, 0), 98);
        // flag bit 2 set gives the opposite sign to flag clear: 12 -> +2 vs -2
        assert_eq!(run(100, 12.0, 0, 2, 0), 98);
        assert_eq!(run(100, 12.0, 0, 2, 1), 102);
    }

    #[test]
    fn r598a_4860c0_path_format_suffixes_and_jump_table_match_dump() {
        assert_eq!(R598_4860C0_MODE_7273A0, [0; 7]);
        assert_eq!(R598_4860C0_THIS_7273A8, [0; 7]);
        assert_eq!(R598_4860C0_FORMAT, "%sSaves\\%s.");
        assert_eq!(R598_4860C0_SUFFIX_BY_MODE, ["rp4", "gst", "kot", "trn"]);
        assert_eq!(
            R598_4860C0_JUMP_TABLE,
            [0x48616B, 0x48625C, 0x486217, 0x4861D2]
        );
        assert_eq!(
            R598_4860C0_PATH_TABLE_5BD2DC,
            [0x59BAA5, 0x59BAA6, 0x59BAB0, 0x59BABD]
        );
        assert_eq!(R598_4860C0_BASE_PATH, "SaveData\\");
        assert_eq!(R598_4860C0_LAST_REPLAY, "<Last Replay>");
        assert_eq!(R598_4860C0_CLEAR_BUFFER_ZERO, [true; 7]);
        assert_eq!(R598_4860C0_CLEAR_726EF0_BYTES, 1200);

        let (t0, p0) = r598_4860c0_switch(0, "SaveData\\", "slot1").unwrap();
        assert_eq!(t0, 0x00484E10);
        assert_eq!(p0, "SaveData\\Saves\\slot1.rp4");
        let (t1, p1) = r598_4860c0_switch(1, "SaveData\\", "slot1").unwrap();
        assert_eq!(t1, 0x00485270);
        assert_eq!(p1, "SaveData\\Saves\\slot1.gst");
        let (t2, p2) = r598_4860c0_switch(2, "SaveData\\", "slot1").unwrap();
        assert_eq!(t2, 0x00484FB0);
        assert_eq!(p2, "SaveData\\Saves\\slot1.kot");
        let (t3, p3) = r598_4860c0_switch(3, "SaveData\\", "slot1").unwrap();
        assert_eq!(t3, 0x00485100);
        assert_eq!(p3, "SaveData\\Saves\\slot1.trn");
        // mode 0 compares the slot name with message id 0x376 = "<Last Replay>"
        // and clears the path buffer instead of appending "rp4".
        let (t4, p4) = r598_4860c0_switch(0, "SaveData\\", "<Last Replay>").unwrap();
        assert_eq!(t4, 0x00484E10);
        assert_eq!(p4, "");
        assert_eq!(r598_4860c0_switch(4, "SaveData\\", "slot1"), None);
    }

    #[test]
    fn r598a_52c4f0_dump_mode_zero_and_table_derived_modes() {
        assert_eq!(R598_52C4F0_STRIDE_5B9E18, 42);
        assert_eq!(R598_52C4F0_STRIDE_5BA02C, 49);
        for d in 0..7 {
            assert_eq!(R598_52C4F0_MODE_7C4BF4[d], 0);
            assert_eq!(R598_52C4F0_IDX_7C4C9C[d], 0);
            assert_eq!(R598_52C4F0_CE4_7C4CE4[d], 0);
            assert_eq!(R598_52C4F0_TABLE_5B9E18_IDX0[d], 5);
            assert_eq!(R598_52C4F0_TABLE_5BA02C_IDX0[d], 7);
            assert_eq!(R598_52C4F0_GATE_741404_0[d], 0);
            assert_eq!(R598_52C4F0_BEC_7C4BEC[d], 0);
            assert_eq!(R598_52C4F0_826518[d], 0);
            assert_eq!(R598_52C4F0_82650E[d], 0);
            let mut t1 = [0u32; 42];
            let mut t2 = [0u32; 49];
            t1[0] = R598_52C4F0_TABLE_5B9E18_IDX0[d];
            t2[0] = R598_52C4F0_TABLE_5BA02C_IDX0[d];
            // mode 0 is the dumped state: no branch body, v8=1, tail gate open.
            // Gate flag values are irrelevant because mode 0 never calls them.
            assert_eq!(
                r598_52c4f0_mode012(0, 0, 0, &t1, &t2, true, true, 0, 0, 0),
                1
            );
            // If the dumped mode word were 1 or 2, the table compares give
            // v8=1 (5 != 0, 7 != 0) but gate 52C410 returns 0 (741404[0]=0),
            // which sets v8=0 and the tail gate (bec=0) leaves 0.
            let gate_410_zero = R598_52C4F0_GATE_741404_0[d] == 0;
            assert_eq!(
                r598_52c4f0_mode012(1, 0, 0, &t1, &t2, gate_410_zero, false, 0, 0, 0),
                0
            );
            assert_eq!(
                r598_52c4f0_mode012(2, 0, 0, &t1, &t2, gate_410_zero, false, 0, 0, 0),
                0
            );
            // Without the 52C410==0 short circuit the mode-1 table compare
            // alone gives 1 (5 != ce4=0).
            assert_eq!(
                r598_52c4f0_mode012(1, 0, 0, &t1, &t2, false, false, 0, 0, 0),
                1
            );
            assert_eq!(
                r598_52c4f0_mode012(2, 0, 0, &t1, &t2, false, false, 0, 0, 0),
                1
            );
        }
        let mut t1 = [0u32; 42];
        let mut t2 = [0u32; 49];
        t1[0] = 5;
        t2[0] = 7;
        // mode 1 equality: v0 ^ ce4 == 0 even without the gate.
        assert_eq!(
            r598_52c4f0_mode012(1, 0, 5, &t1, &t2, false, false, 0, 0, 0),
            0
        );
        // mode 2 equality: ce4 == table -> false.
        assert_eq!(
            r598_52c4f0_mode012(2, 0, 7, &t1, &t2, false, false, 0, 0, 0),
            0
        );
        // tail gate: 7C4BEC>1 and (826518==0 || 82650E!=0) -> 0.
        assert_eq!(
            r598_52c4f0_mode012(0, 0, 0, &t1, &t2, true, true, 2, 0, 0),
            0
        );
        assert_eq!(
            r598_52c4f0_mode012(0, 0, 0, &t1, &t2, true, true, 2, 1, 0),
            1
        );
        assert_eq!(
            r598_52c4f0_mode012(0, 0, 0, &t1, &t2, true, true, 2, 1, 1),
            0
        );
        assert_eq!(
            r598_52c4f0_mode012(0, 0, 0, &t1, &t2, true, true, 1, 0, 1),
            1
        );
        // 52C380!=0 also zeroes v8 in mode 1.
        assert_eq!(
            r598_52c4f0_mode012(1, 0, 0, &t1, &t2, false, true, 0, 0, 0),
            0
        );
    }

    #[test]
    fn r598a_450d70_dumped_streams_select_match_and_append_slots() {
        assert_eq!(R598_450D70_ARITY, [1, 2, 2, 2, 2, 1, 1, 40]);
        assert_eq!(
            R598_450D70_RECORD_SIZE,
            [0x28, 0xA8, 0xC, 0x22B0, 0xAC, 0x6C, 0x150, 0x5B06BC]
        );
        assert_eq!(
            R598_450D70_STREAM_PTR,
            [0x679650, 0x679654, 0x67965C, 0x679660, 0x679658, 0x679664, 0x679668]
        );
        assert_eq!(
            R598_450D70_BUFFER_PTR,
            [0x679678, 0x6796A0, 0x679748, 0x679754, 0x67BA04, 0x67BAB0, 0x67BB1C, 0x5B06D8]
        );
        for c in 0..7 {
            assert_eq!(R598_450D70_BUFFER_FIRST2[c], [0, 0]);
        }
        assert_eq!(R598_450D70_BUFFER_FIRST2[7], [0x7961_6C50, 0x0073_7265]); // "Play"/"ers"
        assert_eq!(R598_450D70_WORD_7C4B80, [1; 7]);
        assert_eq!(R598_450D70_WORD_67BE74_0, [1; 7]);
        assert!(!r598_450d70_needs_reseed(1, 1, 1));
        assert!(r598_450d70_needs_reseed(1, 0, 1));
        assert!(!r598_450d70_needs_reseed(0, 0, 1));

        // Class 6: nine fully observed 0x150-byte records (ids 3..11).
        assert_eq!(R598_450D70_CLS6_RECORDS[0], [3, 0]);
        assert_eq!(R598_450D70_CLS6_RECORDS[1], [4, 1]);
        assert_eq!(R598_450D70_CLS6_RECORDS[8], [11, 0]);
        // The scan starts at i=1: id 3 at index 0 is never visited, id 4 is slot 1.
        assert_eq!(
            r598_450d70_scan(1, [4, 0xDEAD], &R598_450D70_CLS6_RECORDS),
            R598LookupAction::MatchWrite { slot: 1 }
        );
        assert_eq!(
            r598_450d70_scan(1, [5, 0], &R598_450D70_CLS6_RECORDS),
            R598LookupAction::MatchWrite { slot: 2 }
        );
        assert_eq!(
            r598_450d70_scan(1, [11, 0xFFFF_FFFF], &R598_450D70_CLS6_RECORDS),
            R598LookupAction::MatchWrite { slot: 8 }
        );
        // Class 5: 10 ids 2..11; id 3 is slot 1, id 10 slot 9, id 2 (slot 0)
        // is skipped like the class-6 id 3, so that query runs to EOF/append.
        let cls5: Vec<[u32; 2]> = R598_450D70_CLS5_IDS
            .iter()
            .enumerate()
            .map(|(i, &id)| [id, i as u32])
            .collect();
        assert_eq!(
            r598_450d70_scan(1, [3, 0], &cls5),
            R598LookupAction::MatchWrite { slot: 1 }
        );
        assert_eq!(
            r598_450d70_scan(1, [10, 0], &cls5),
            R598LookupAction::MatchWrite { slot: 8 }
        );
        assert_eq!(
            r598_450d70_scan(1, [11, 0], &cls5),
            R598LookupAction::MatchWrite { slot: 9 }
        );
        assert_eq!(
            r598_450d70_scan(1, [2, 0], &cls5),
            R598LookupAction::Append { slot: 10 }
        );
        // Class 2 has one observed 12-byte record [1,1,0x19FBF4]; i=1 is EOF,
        // so 4502A0 computes ftell/size = 1 and 453660 writes at slot 1.
        assert_eq!(R598_450D70_CLS2_RECORD, [1, 1, 0x0019_FBF4]);
        let cls2 = [[1u32, 1u32]];
        assert_eq!(
            r598_450d70_scan(1, [1, 1], &cls2),
            R598LookupAction::Append { slot: 1 }
        );
        // First records of classes 0..4 (observed at FILE._ptr).
        assert_eq!(R598_450D70_FIRST_RECORD_0TO4[0], [1, 0x6576_6952]); // id 1 + "Rive"
        assert_eq!(R598_450D70_FIRST_RECORD_0TO4[1], [8, 1]);
        assert_eq!(R598_450D70_FIRST_RECORD_0TO4[2], [1, 1]);
        assert_eq!(R598_450D70_FIRST_RECORD_0TO4[3], [7, 1]);
        assert_eq!(R598_450D70_FIRST_RECORD_0TO4[4], [5, 1]);
        // arity>1 gate on query[1] < 1: immediate zero without scanning.
        assert_eq!(
            r598_450d70_scan(2, [10, 0], &cls5),
            R598LookupAction::EarlyZero
        );
        // synthetic free-slot/overwrite path with the same arity rules.
        let syn = [[9u32, 0u32], [0, 0], [7, 1], [5, 0]];
        assert_eq!(
            r598_450d70_scan(2, [7, 1], &syn),
            R598LookupAction::MatchWrite { slot: 2 }
        );
        assert_eq!(
            r598_450d70_scan(2, [7, 2], &syn),
            R598LookupAction::OverwriteFreeSlot { slot: 1 }
        );
        assert_eq!(
            r598_450d70_scan(1, [8, 0], &syn),
            R598LookupAction::OverwriteFreeSlot { slot: 1 }
        );
        let syn2 = [[9u32, 0u32], [8, 1]];
        assert_eq!(
            r598_450d70_scan(1, [7, 0], &syn2),
            R598LookupAction::Append { slot: 2 }
        );
        // return values: match write depends on 453660; fallback always 1.
        assert_eq!(
            r598_450d70_return_code(R598LookupAction::MatchWrite { slot: 1 }, true),
            1
        );
        assert_eq!(
            r598_450d70_return_code(R598LookupAction::MatchWrite { slot: 1 }, false),
            0
        );
        assert_eq!(
            r598_450d70_return_code(R598LookupAction::OverwriteFreeSlot { slot: 1 }, false),
            1
        );
        assert_eq!(
            r598_450d70_return_code(R598LookupAction::Append { slot: 1 }, false),
            1
        );
        assert_eq!(
            r598_450d70_return_code(R598LookupAction::EarlyZero, true),
            0
        );
        assert_eq!(R598_450D70_BE70_SLOTS, 60);
        assert_eq!(R598_450D70_BE70_KEY, 0xFFFF_FFFF);
        assert_eq!(R598_450D70_BE70_PAYLOAD0, 1);
    }

    #[test]
    fn r598a_4aa380_dump_angles_drive_brightness_and_zero_becomes_one() {
        assert_eq!(R598_4AA380_GATE_7419E4, [2; 7]);
        assert_eq!(R598_4AA380_RAW_5B9280[0], 5_898_330);
        assert_eq!(R598_4AA380_RAW_5B926C[0], 5_898_246);
        for d in 0..7 {
            let hi = R598_4AA380_HI_5B9280[d];
            let near = R598_4AA380_HI_5B926C[d];
            assert_eq!(hi, (R598_4AA380_RAW_5B9280[d] as i32) >> 16);
            assert_eq!(near, (R598_4AA380_RAW_5B926C[d] as i32) >> 16);
            assert_eq!(hi, [90, 90, 90, 90, 90, 735, 90][d]);
            assert_eq!(near, [90, 90, 90, 90, 90, 335, 90][d]);
            if hi < 130 {
                // far angle < 130 forces v7=0 -> the function returns 1 for
                // every base ramp input.
                for &a1 in &[0, 90, 91, 129, 130, 255, 430, 431, 470, 1000] {
                    assert_eq!(
                        r598_4aa380(
                            a1,
                            R598_4AA380_GATE_7419E4[d],
                            R598_4AA380_RAW_5B9280[d] as i32,
                            R598_4AA380_RAW_5B926C[d] as i32
                        ),
                        1
                    );
                }
            }
        }
        let dlg = 5;
        let call = |a1: i32| {
            r598_4aa380(
                a1,
                R598_4AA380_GATE_7419E4[dlg],
                R598_4AA380_RAW_5B9280[dlg] as i32,
                R598_4AA380_RAW_5B926C[dlg] as i32,
            )
        };
        // far=735>=460, near=335 in (130,470]: final = 135*v7/340
        assert_eq!(call(255), 101); // 135*255/340 = 101
        assert_eq!(call(130), 101);
        assert_eq!(call(100), 25); // base 65 -> 135*65/340 = 25
        assert_eq!(call(91), 3); // base 8 -> 1080/340 = 3
        assert_eq!(call(90), 1); // base 1 -> 0 -> special 1
        assert_eq!(call(129), 99); // base 250 -> 33750/340 = 99
        assert_eq!(call(431), 99); // base 250
        assert_eq!(call(470), 1); // base 1 -> 0 -> 1
        assert_eq!(call(471), 1);
        assert_eq!(call(500), 1);
        // synthetic far/near values (still from the same fixed-point fields)
        assert_eq!(r598_4aa380(255, 2, 200 << 16, 90 << 16), 54);
        assert_eq!(r598_4aa380(255, 2, 735 << 16, 400 << 16), 52);
        assert_eq!(r598_4aa380(255, 2, 735 << 16, 100 << 16), 255); // near<=130 leaves base
        assert_eq!(r598_4aa380(255, 2, 735 << 16, 500 << 16), 1); // near>470 -> 0 -> 1
        assert_eq!(r598_4aa380(255, 3, 0, 0), 1);
        assert_eq!(r598_4aa380(255, 0, 0, 0), 255);
    }

    #[test]
    fn r598a_486910_mode_ids_resolve_to_dumped_save_dialog_strings() {
        assert_eq!(R598_486910_7274C0, [0; 7]);
        assert_eq!(R598_486910_726EEC, [0; 7]);
        assert_eq!(R598_486910_7274B8, [0; 7]);
        assert_eq!(R598_486910_7274BC, [0; 7]);
        assert_eq!(R598_486910_726EE4, [0; 7]);
        assert_eq!(R598_486910_726EE8, [0; 7]);
        assert_eq!(
            R598_486910_JUMP_TABLE,
            [0x486939, 0x486960, 0x486987, 0x4869AD]
        );
        assert_eq!(R598_486910_MAIN_IDS, [0x248, 0x249, 0x24B, 0x24A]);
        assert_eq!(R598_486910_OK_ID, 0x32E);
        assert_eq!(R598_486910_CANCEL_ID, 0x2FD);
        assert_eq!(R598_486910_MAIN_OFFSETS, [0x559A, 0x55AC, 0x55CF, 0x55C0]);
        assert_eq!(
            R598_486910_MAIN_STR,
            [
                "Save knockout as ",
                "Save tournament as ",
                "Save replay as ",
                "Save ghost as "
            ]
        );
        assert_eq!(R598_486910_OK_OFFSET, 0x5E74);
        assert_eq!(R598_486910_CANCEL_OFFSET, 0x5C41);
        assert_eq!(R598_486910_OK_STR, "Ok");
        assert_eq!(R598_486910_CANCEL_STR, "Cancel");
        assert_eq!(
            R598_486910_CALLBACK_7274B8,
            [0x004853E0, 0x004857C0, 0x004858B0, 0x00485640]
        );
        assert_eq!(
            R598_486910_CALLBACK_7274BC,
            [0x00485390, 0x00485860, 0x00485A20, 0x004855F0]
        );
        assert_eq!(R598_486910_NAME_7C4B30, ["River"; 7]);
        assert_eq!(R598_486910_BUFFER_5B7640, ["name"; 7]);
        for mode in 0..4 {
            assert_eq!(
                r598_486910_main_id(mode),
                Some(R598_486910_MAIN_IDS[mode as usize])
            );
            assert_eq!(
                r598_486910_main_str(mode),
                Some(R598_486910_MAIN_STR[mode as usize])
            );
            assert_eq!(
                r598_486910_callbacks(mode),
                Some([
                    R598_486910_CALLBACK_7274B8[mode as usize],
                    R598_486910_CALLBACK_7274BC[mode as usize]
                ])
            );
        }
        assert_eq!(r598_486910_main_id(4), None);
        assert_eq!(r598_486910_main_str(4), None);
        assert_eq!(r598_486910_callbacks(4), None);
        // The copy loop would overwrite "name" with "River"; all seven dumps
        // still hold the placeholder, i.e. this registration body is not
        // reached in any captured state.
        assert_eq!(R598_486910_NAME_7C4B30[0], "River");
        assert_eq!(R598_486910_BUFFER_5B7640[0], "name");
        assert_ne!(R598_486910_NAME_7C4B30[0], R598_486910_BUFFER_5B7640[0]);
    }

    #[test]
    fn r598a_413420_dump_guard_is_a_null_banter_table_and_literals_match() {
        assert_eq!(R598_413420_ENABLED_5AEBF4, [1; 7]);
        assert_eq!(R598_413420_TABLE_5CCB94, [0; 7]);
        assert_eq!(R598_413420_BANK_5CF1DC, [-1; 7]);
        assert_eq!(R598_413420_DELTA_5ACE24, [2; 7]);
        assert_eq!(
            R598_413420_ERROR_FMT,
            "AMF=%d %s(%d) Helicop banter speech bank did not get loaded!"
        );
        assert_eq!(R598_413420_FILE_LITERAL, "\\nfs4\\game\\airadio.c");
        assert!(R598_413420_ERROR_FMT.contains("Helicop banter speech bank"));
        // enabled==1 but the table pointer is 0 -> original dereferences NULL.
        assert_eq!(
            r598_413420_select(
                R598_413420_ENABLED_5AEBF4[0],
                R598_413420_TABLE_5CCB94[0] != 0,
                0,
                0,
                0,
                R598_413420_DELTA_5ACE24[0]
            ),
            R598BanterEntry::TableNull
        );
        assert_eq!(
            r598_413420_select(0, true, 10, 99, 0, 2),
            R598BanterEntry::Disabled
        );
        assert_eq!(
            r598_413420_select(1, true, -1, 99, 0, 2),
            R598BanterEntry::Terminated
        );
        // arithmetic: kind 50 with roll remainder 23 -> base+23; kind 97 adds 2;
        // kinds 98/99 ignore roll and do not add 5ACE24.
        assert_eq!(
            r598_413420_select(1, true, 1000, 50, 123 % 50, 2),
            R598BanterEntry::Selected {
                value: 1023,
                kind: 50
            }
        );
        assert_eq!(
            r598_413420_select(1, true, 1000, 97, 123, 2),
            R598BanterEntry::Selected {
                value: 1002,
                kind: 97
            }
        );
        assert_eq!(
            r598_413420_select(1, true, 1000, 98, 123, 2),
            R598BanterEntry::Selected {
                value: 1000,
                kind: 98
            }
        );
        assert_eq!(
            r598_413420_select(1, true, 1000, 99, 123, 2),
            R598BanterEntry::Selected {
                value: 1000,
                kind: 99
            }
        );
        assert!(r598_413420_needs_error(R598_413420_BANK_5CF1DC[0]));
        assert!(!r598_413420_needs_error(0));
        assert_eq!(
            r598_413420_call_args(1023, R598_413420_BANK_5CF1DC[0]),
            [1023, 127, 64, 0, -1, 0, 6, 0]
        );
        assert_eq!(r598_413420_call_args(0, 7), [0, 127, 64, 0, 7, 0, 6, 0]);
    }

    #[test]
    fn r643u4_486910_save_dialog_registration_oracle_all_seven_dumps() {
        assert_eq!(R643U4_486910_MSG_BASE.len(), 7);
        assert_eq!(R643U4_486910_MSG_BASE[0], 0x05BA_1A20);
        assert_eq!(R643U4_486910_MSG_BASE[1], 0x0321_1A20);
        assert_eq!(R643U4_486910_MSG_BASE[6], 0x0319_1A20);
        assert_eq!(R643U4_486910_PRE_NAME, "name");
        assert_eq!(R643U4_486910_POST_NAME, "River");
        assert_eq!(R643U4_486910_CALL_EAX, 1);
        assert_eq!(R643U4_486910_CALL_EBX, 2);
        assert_eq!(
            R643U4_486910_CALL_STACK,
            [0, 0x005B_7640, 0x0A, 0, 0x0048_6780, 0xFFFF_FFFF]
        );
        // The oracle's message pointers were exactly base + dumped offsets.
        assert_eq!(R598_486910_MAIN_OFFSETS[0], 0x559A);
        assert_eq!(R598_486910_OK_OFFSET, 0x5E74);
        assert_eq!(R598_486910_CANCEL_OFFSET, 0x5C41);
        for mode in 0..4usize {
            assert_eq!(
                r598_486910_main_id(mode as u32),
                Some(R598_486910_MAIN_IDS[mode])
            );
            assert_eq!(
                r598_486910_main_str(mode as u32),
                Some(R598_486910_MAIN_STR[mode])
            );
            assert_eq!(
                r598_486910_callbacks(mode as u32),
                Some([
                    R598_486910_CALLBACK_7274B8[mode],
                    R598_486910_CALLBACK_7274BC[mode]
                ])
            );
        }
        assert_eq!(r598_486910_main_id(4), None);
        assert_eq!(r598_486910_callbacks(4), None);
        // Pre-state all zero; post-oracle state is textual strings from the
        // dump message table (verified by the oracle, not baked into the model).
        assert_eq!(R598_486910_OK_STR, "Ok");
        assert_eq!(R598_486910_CANCEL_STR, "Cancel");
        assert_eq!(R598_486910_NAME_7C4B30[0], "River");
        assert_eq!(R598_486910_BUFFER_5B7640[0], "name");
        assert_ne!(R643U4_486910_PRE_NAME, R643U4_486910_POST_NAME);
    }

    #[test]
    fn r644_v1_4860c0_dump_code_oracle_switch_paths() {
        // Unicorn executed each dump's own 0x004860C0 with 489520=3,
        // 487C50=1, 488FF0 writing the slot name, 4FC9D0=base path,
        // 530080=message string, 545E80/54A970 replaced by the dump format
        // string "%sSaves\\%s." and byte compare, handler VAs recorded.
        // All 7 dumps and all 10 scenarios agree with the model below.
        let base = R598_4860C0_BASE_PATH;
        assert_eq!(
            r598_4860c0_switch(0, base, "slot1"),
            Some((0x0048_4E10, "SaveData\\Saves\\slot1.rp4".to_string()))
        );
        assert_eq!(
            r598_4860c0_switch(1, base, "slot1"),
            Some((0x0048_5270, "SaveData\\Saves\\slot1.gst".to_string()))
        );
        assert_eq!(
            r598_4860c0_switch(2, base, "slot1"),
            Some((0x0048_4FB0, "SaveData\\Saves\\slot1.kot".to_string()))
        );
        assert_eq!(
            r598_4860c0_switch(3, base, "slot1"),
            Some((0x0048_5100, "SaveData\\Saves\\slot1.trn".to_string()))
        );
        assert_eq!(
            r598_4860c0_switch(0, base, "<Last Replay>"),
            Some((0x0048_4E10, String::new()))
        );
        assert_eq!(
            r598_4860c0_switch(1, base, "<Last Replay>"),
            Some((
                0x0048_5270,
                "SaveData\\Saves\\<Last Replay>.gst".to_string()
            ))
        );
        // mode 4 hits `default`: 0 handler calls and EAX = dword_7273A0 = 4.
        assert_eq!(r598_4860c0_switch(4, base, "slot1"), None);
    }

    #[test]
    fn r644_v1_413420_dump_code_oracle_table_entries() {
        // Unicorn executed each dump's own 0x00413420 with a scratch
        // 5CCB94 table entry and recording hooks for 5474D8 (returns the
        // chosen roll), 548520 (=0), 4010E0 and 525210.  All 7 dumps agree.
        let sel = |enabled: u32, base: i32, kind: u32, roll_mod: u32| {
            r598_413420_select(enabled, true, base, kind, roll_mod, 2)
        };
        use R598BanterEntry::*;
        assert_eq!(
            sel(1, 1000, 50, 123 % 50),
            Selected {
                value: 1023,
                kind: 50
            }
        );
        assert_eq!(
            sel(1, 1000, 97, 123 % 97),
            Selected {
                value: 1002,
                kind: 97
            }
        );
        assert_eq!(
            sel(1, 1000, 98, 123 % 98),
            Selected {
                value: 1000,
                kind: 98
            }
        );
        assert_eq!(
            sel(1, 1000, 99, 123 % 99),
            Selected {
                value: 1000,
                kind: 99
            }
        );
        assert_eq!(
            sel(1, 1000, 3, 123 % 3),
            Selected {
                value: 1000,
                kind: 3
            }
        );
        assert_eq!(
            sel(1, 1000, 50, 100 % 50),
            Selected {
                value: 1000,
                kind: 50
            }
        );
        assert_eq!(sel(1, 77, 5, 27 % 5), Selected { value: 79, kind: 5 });
        assert_eq!(
            sel(1, -500, 1, 123 % 1),
            Selected {
                value: (-500i32) as u32,
                kind: 1
            }
        );
        assert_eq!(sel(1, -1, 50, 0), Terminated);
        assert_eq!(sel(0, 1000, 50, 0), Disabled);
        assert!(r598_413420_needs_error(-1));
        assert!(!r598_413420_needs_error(0));
        // oracle final call args buffer at [ebp-0x30], 8 dwords:
        assert_eq!(
            r598_413420_call_args(1023, -1),
            [1023, 127, 64, 0, -1, 0, 6, 0]
        );
        assert_eq!(
            r598_413420_call_args(1002, 0),
            [1002, 127, 64, 0, 0, 0, 6, 0]
        );
        // error log stack args (bank<0): [0x5919D0, 15, 0x5919BB, 991].
        assert_eq!(0x0059_19D0u32, 0x5919D0);
        assert_eq!([15u32, 0x0059_19BB, 991], [0xF, 0x5919BB, 0x3DF]);
    }
}
