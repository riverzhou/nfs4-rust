//! Round 606 Batch BF -- dump-numeric alignment of eight remaining
//! analysis_only 3-caller helpers (all bodies 54..59 bytes).
//!
//! Every numeric constant below was produced by `collect_observations_bf.py`
//! (dump reads through `*.full.bin.ranges.json`) or `oracle_bf.py` (Unicorn
//! executing the dumped x86-32 body against the same dump's mapped memory).
//! Seven sparse snapshots were read: pairfinal, gstatecheck, gstatecheck2,
//! inputlive, inputlive2, dialog (Round594 capture A attempt6), pause
//! (Round595 capture C).
//!
//! | EA | status | one-line dump fact |
//! |---|---|---|
//! | 0x0041C550 | verified | 6/6 race dumps: 0x5CCF3C=0, 0x65A9D0=1087, 0x5CD094 table high-nibble histogram {4:13,5:24,6:492,7:446,8:106,9:6}; oracle 8/8 indices + forced flag -> 7 |
//! | 0x004031B0 | verified | racer0 0x661D98 +1448: 0x00010000 -> 0x00011200 -> 0x00011000, byte 0/18/16, EAX=0x661D98 both calls |
//! | 0x00487D30 | verified | dialog live objects 0x006D70CC/0x006D752C (+0x84=2/3) expose real +0xD4 node lists; dump-code oracle matches every free |
//! | 0x00574A60 | verified | 7/7 256-word table SHA 961656ea...; 1087-byte speed table -> 17013 (0x4275), dialog 12B -> 3607 (0xE17), empty -> 64490 |
//! | 0x004C1850 | verified | 7/7 guard=0, 741CC4=-1, 741CCC=0; forced guard=1/index0 table 0xFFFFFFFF -> sub_46E9D0 arg 0xFFFF -> EAX 0xFFFFFFFF; state cleared |
//! | 0x004E55E0 | verified | 7/7 0x8526B0/B8/758 first dword=0 -> returns 0; forced real chain 0x5CD090 -> head, [head+0x24] 0x4A4B4B4B -> 1, EAX=1 |
//! | 0x0050D6B0 | verified | oracle 42 cases (7 dumps x 6 a1) match every lighting global; pairfinal a1=0xBF15495A -> 823CA0=7, 823CA4=0x18, 823CA8=0x2D, 5BD000=0xFF15495A, 5BD004=0xFF07182D |
//! | 0x0053CFC0 | verified | oracle 56 pairs (7 dumps x 8): dumped 0xBF15495A vs 0x3F4F1BBD -> 1, reversed -> -1, equal -> 0, (-1,0) -> 1 |
//!
//! No reference image / perceptual metric / parameter search is involved.
#![allow(dead_code)]

pub fn r606bf_fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

// ======================= retail code pins (7/7 equal) =======================
pub const R606BF_41C550_CODE: [u8; 59] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x83, 0x3D, 0x3C, 0xCF,
    0x5C, 0x00, 0x00, 0x74, 0x09, 0xB8, 0x07, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0xC7, 0x45,
    0xFC, 0x01, 0x00, 0x00, 0x00, 0xA1, 0x94, 0xD0, 0x5C, 0x00, 0x03, 0x45, 0xF8, 0x8A, 0x00, 0x25,
    0xFF, 0x00, 0x00, 0x00, 0xC1, 0xF8, 0x04, 0x89, 0xEC, 0x5D, 0xC3,
];
pub const R606BF_41C550_CODE_FNV1A64: u64 = 0x622F5210A08C60CB;
pub const R606BF_41C550_CODE_SHA256: &str =
    "5d2bb8f2aef624ff5fd7d04e95599f989a3d9694a840c1cdd86ea934dfad51ea";
pub const R606BF_4031B0_CODE: [u8; 57] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0xA9, 0x05,
    0x00, 0x00, 0x02, 0x74, 0x0C, 0x8B, 0x45, 0xFC, 0x80, 0xA0, 0xA9, 0x05, 0x00, 0x00, 0xFD, 0xEB,
    0x0A, 0x8B, 0x45, 0xFC, 0x80, 0x88, 0xA9, 0x05, 0x00, 0x00, 0x02, 0x8B, 0x45, 0xFC, 0x80, 0x88,
    0xA9, 0x05, 0x00, 0x00, 0x10, 0x89, 0xEC, 0x5D, 0xC3,
];
pub const R606BF_4031B0_CODE_FNV1A64: u64 = 0xB003533664146746;
pub const R606BF_4031B0_CODE_SHA256: &str =
    "b8296c9332a2e11cabce4faca3089b7a719c24418b5977025488b2b16dab43f3";
pub const R606BF_487D30_CODE: [u8; 57] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0x8B, 0x40, 0x04, 0x89,
    0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x15, 0x8B, 0x45, 0xF8, 0x8B, 0x00, 0x89, 0x45, 0xFC,
    0x8B, 0x45, 0xF8, 0xE8, 0x98, 0xFF, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xEB, 0xE2, 0x8B, 0x45, 0xF4,
    0xE8, 0xCB, 0xDD, 0x0B, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
];
pub const R606BF_487D30_CODE_FNV1A64: u64 = 0x521A4C50ACCBE252;
pub const R606BF_487D30_CODE_SHA256: &str =
    "05f898df642bb2855a5711cc277a8a7f8699914dcfb1c483e21bf54bcf5540d2";
pub const R606BF_574A60_CODE: [u8; 57] = [
    0x51, 0x56, 0x89, 0xC1, 0x8D, 0x34, 0x10, 0xBA, 0xEA, 0xFB, 0x00, 0x00, 0x39, 0xF0, 0x73, 0x24,
    0x53, 0x31, 0xC9, 0x31, 0xDB, 0x88, 0xD1, 0x8A, 0x18, 0x31, 0xD9, 0x66, 0x8B, 0x0C, 0x4D, 0xA0,
    0x76, 0x5C, 0x00, 0x81, 0xE1, 0xFF, 0xFF, 0x00, 0x00, 0xC1, 0xEA, 0x08, 0x40, 0x31, 0xCA, 0x39,
    0xF0, 0x72, 0xDE, 0x5B, 0x89, 0xD0, 0x5E, 0x59, 0xC3,
];
pub const R606BF_574A60_CODE_FNV1A64: u64 = 0x738D9BF6AF0425EB;
pub const R606BF_574A60_CODE_SHA256: &str =
    "90d4de68571520de9553fec573a24437867d5a925366efd8e461272ed094bd58";
pub const R606BF_4C1850_CODE: [u8; 56] = [
    0x51, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0x54, 0x1D, 0x74, 0x00, 0x00, 0x74, 0x14, 0xA1, 0xC4, 0x1C,
    0x74, 0x00, 0x8B, 0x04, 0xC5, 0xD4, 0x1C, 0x74, 0x00, 0xC1, 0xF8, 0x10, 0xE8, 0x5F, 0xD1, 0xFA,
    0xFF, 0x31, 0xC9, 0x89, 0x0D, 0x58, 0x1D, 0x74, 0x00, 0x89, 0x0D, 0x5C, 0x1D, 0x74, 0x00, 0x89,
    0x0D, 0x54, 0x1D, 0x74, 0x00, 0x5D, 0x59, 0xC3,
];
pub const R606BF_4C1850_CODE_FNV1A64: u64 = 0x54469A46642B820B;
pub const R606BF_4C1850_CODE_SHA256: &str =
    "99bdbfe99bf2ea3636d60ac36f1ec85b4d5caed5d1da42aad0572f42901acf29";
pub const R606BF_4E55E0_CODE: [u8; 56] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x08, 0x8B,
    0x45, 0xF8, 0x83, 0x38, 0x00, 0x75, 0x06, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xF8,
    0x8B, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC7, 0x40, 0x24, 0x01, 0x00, 0x00, 0x00, 0xB8,
    0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
];
pub const R606BF_4E55E0_CODE_FNV1A64: u64 = 0xF532CC8A204126B6;
pub const R606BF_4E55E0_CODE_SHA256: &str =
    "a9a19adfa0765f70c9e0ef7d8ffe9d664fe2f296bfa119f893c5356729d0a4b7";
pub const R606BF_50D6B0_CODE: [u8; 54] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x3D, 0x34, 0x3D, 0x7C, 0x00, 0x00,
    0x74, 0x07, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0, 0xE8, 0x70, 0x2B, 0xFE, 0xFF,
    0xB8, 0xFC, 0xA2, 0x5B, 0x00, 0xE8, 0x86, 0x2B, 0xFE, 0xFF, 0x8B, 0x45, 0xFC, 0xE8, 0x8E, 0x2C,
    0xFE, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
];
pub const R606BF_50D6B0_CODE_FNV1A64: u64 = 0x08DBBA4CE1D17C5F;
pub const R606BF_50D6B0_CODE_SHA256: &str =
    "e7fba3ef11311e2785edca244269d1c2ca6a250cd18a0e0390592dcbe320b20f";
pub const R606BF_53CFC0_CODE: [u8; 54] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xF8, 0x8B,
    0x55, 0xFC, 0x39, 0xD0, 0x75, 0x06, 0x31, 0xD0, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xF8, 0x3B,
    0x45, 0xFC, 0x7E, 0x09, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3, 0xB8, 0x01, 0x00,
    0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
];
pub const R606BF_53CFC0_CODE_FNV1A64: u64 = 0xC9E8CA285F5E500F;
pub const R606BF_53CFC0_CODE_SHA256: &str =
    "ff51b80ae1fd0ba6c950287155e6c83d666aa2fb3b89788b9f52669193e90cc9";

// ===========================================================================
// sub_41C550 @ 0x0041C550 -- speed-limit table lookup (byte >> 4)
// ===========================================================================
// 7/7 dump bytes equal re/ida/bin/nfs4.exe .text slice 0x0041C550 (verified
// off-line, all seven SHA-256 equal 5d2bb8f2...).  EAX=a1 index, EDX is stored
// into a dead local ([ebp-4]=1) and never influences the result:
//   if (dword_5CCF3C != 0) return 7;
//   return (u8)[dword_5CD094 + a1] >> 4;      // movzx + sar 4
// dword_65A9D0 is the node count (1087).  Layout: 5CD090 = u8[ceil(n/2)],
// 5CD094 = high-nibble table[n] (low nibble always 0), 5CD098 = f32[n].
pub const R606BF_41C550_TABLE: [u8; 1087] = [
    0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70,
    0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70,
    0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70,
    0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70,
    0x70, 0x70, 0x70, 0x80, 0x80, 0x80, 0x80, 0x80, 0x70, 0x70, 0x70, 0x70, 0x70, 0x60, 0x60, 0x60,
    0x50, 0x50, 0x50, 0x50, 0x50, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40,
    0x40, 0x40, 0x50, 0x50, 0x50, 0x50, 0x60, 0x60, 0x60, 0x70, 0x70, 0x70, 0x80, 0x80, 0x80, 0x80,
    0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x70, 0x70, 0x70, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x80, 0x80, 0x70, 0x70, 0x70, 0x70, 0x70,
    0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x70, 0x70, 0x70, 0x70, 0x70, 0x80,
    0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80,
    0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80,
    0x80, 0x80, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x70, 0x70, 0x70, 0x70, 0x70, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80,
    0x80, 0x80, 0x80, 0x80, 0x80, 0x70, 0x70, 0x70, 0x70, 0x70, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x60, 0x70, 0x70, 0x70, 0x80, 0x80, 0x80, 0x80, 0x80, 0x90, 0x90, 0x90,
    0x90, 0x90, 0x90, 0x80, 0x70, 0x70, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70,
    0x60, 0x60, 0x60, 0x60, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70,
    0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70,
    0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70,
    0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70,
    0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70,
    0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70,
    0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70,
    0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70,
    0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70,
    0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70,
    0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x50, 0x50, 0x50, 0x50, 0x50, 0x50, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70,
    0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70,
    0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70,
    0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70,
    0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x80, 0x80, 0x80,
    0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x70, 0x70, 0x70,
    0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x70,
    0x70, 0x70, 0x70, 0x70, 0x80, 0x80, 0x70, 0x70, 0x70, 0x70, 0x70, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x70, 0x70, 0x70, 0x70, 0x70, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80,
    0x80, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70,
    0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70,
    0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x70, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
    0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x60,
];
pub const R606BF_41C550_SAMPLE_INDICES: [u32; 8] = [
    0x00000000, 0x00000014, 0x00000053, 0x00000064, 0x00000065, 0x0000019D, 0x0000021F, 0x0000043E,
];
pub const R606BF_41C550_SAMPLE_NIBBLES: [u32; 8] = [
    0x00000006, 0x00000007, 0x00000008, 0x00000005, 0x00000004, 0x00000009, 0x00000006, 0x00000006,
];
pub const R606BF_41C550_G_5CCF3C: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BF_41C550_G_65A9D0: [u32; 7] = [
    0x0000043F, 0x0000043F, 0x0000043F, 0x0000043F, 0x0000043F, 0x00000000, 0x0000043F,
];
pub const R606BF_41C550_G_5CD090: [u32; 7] = [
    0x092D4788, 0x06944788, 0x069F4788, 0x06964788, 0x06944788, 0x00000000, 0x068C4788,
];
pub const R606BF_41C550_G_5CD094: [u32; 7] = [
    0x092D49A8, 0x069449A8, 0x069F49A8, 0x069649A8, 0x069449A8, 0x00000000, 0x068C49A8,
];
pub const R606BF_41C550_G_5CD098: [u32; 7] = [
    0x092D4DE7, 0x06944DE7, 0x069F4DE7, 0x06964DE7, 0x06944DE7, 0x00000000, 0x068C4DE7,
];
pub const R606BF_41C550_TABLE_SHA256: &str =
    "6a0ae1a605c97cee9f98728b09a781975d36fb972c78280bfab0ae171021a3b1";
pub const R606BF_41C550_ORACLE_FLAG0: [[u32; 8]; 6] = [
    [6, 7, 8, 5, 4, 9, 6, 6],
    [6, 7, 8, 5, 4, 9, 6, 6],
    [6, 7, 8, 5, 4, 9, 6, 6],
    [6, 7, 8, 5, 4, 9, 6, 6],
    [6, 7, 8, 5, 4, 9, 6, 6],
    [6, 7, 8, 5, 4, 9, 6, 6],
];
pub const R606BF_41C550_ORACLE_FLAG1: [u32; 7] = [
    0x00000007, 0x00000007, 0x00000007, 0x00000007, 0x00000007, 0x00000007, 0x00000007,
];

pub fn r606bf_41c550(global_5ccf3c: u32, table: &[u8], index: usize) -> i32 {
    if global_5ccf3c != 0 {
        7
    } else {
        i32::from(table[index] >> 4)
    }
}

// ===========================================================================
// sub_4031B0 @ 0x004031B0 -- toggle racer flag bit 1 and force bit 4
// ===========================================================================
// EAX=racer.  test byte[rax+0x5A9],2: if set AND ~2 else OR 2; then OR 0x10;
// returns EAX unchanged (the racer pointer).  byte 1449 of racer0 is 0 in
// six dumps; the dialog snapshot has an all-null racer table (skipped).
// Racer stride 2772 = 0xAD4; racer_table at 0x661AC8.
pub const R606BF_4031B0_RACER0: [u32; 7] = [
    0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0x00000000, 0x00661D98,
];
pub const R606BF_4031B0_STRIDE: u32 = 2772;
pub const R606BF_4031B0_BEFORE_U32_1448: u32 = 0x00010000;
pub const R606BF_4031B0_AFTER1_U32_1448: u32 = 0x00011200;
pub const R606BF_4031B0_AFTER2_U32_1448: u32 = 0x00011000;
pub const R606BF_4031B0_RET: u32 = 0x00661D98;
pub const R606BF_4031B0_BYTE1449_BEFORE: [u32; 6] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BF_4031B0_BYTE1449_AFTER1: [u32; 6] = [
    0x00000012, 0x00000012, 0x00000012, 0x00000012, 0x00000012, 0x00000012,
];
pub const R606BF_4031B0_BYTE1449_AFTER2: [u32; 6] = [
    0x00000010, 0x00000010, 0x00000010, 0x00000010, 0x00000010, 0x00000010,
];

pub fn r606bf_4031b0(byte_1449: u8) -> u8 {
    let toggled = if byte_1449 & 0x02 != 0 {
        byte_1449 & !0x02
    } else {
        byte_1449 | 0x02
    };
    toggled | 0x10
}

// ===========================================================================
// sub_487D30 @ 0x00487D30 -- free a 12-byte-node list plus its header
// ===========================================================================
// header = EAX.  for (node = *(u32*)(header+4); node; node = saved_next) {
//     saved_next = *(u32*)node;
//     sub_487CF0(node); }              // frees payload at node+4 iff
//                                      // payload!=0 && (byte[node+8]&1)
// return sub_545B30(header);           // sub_545B30 returns 1
// The decompiler's ecx (`a2`) is never read: disassembly uses only EAX.
//
// Round 648 corrected the object base.  The twelve blocks that start with
// the seven method addresses (0x48AF50/0x48B0C0/...) are objects whose inline
// method table is at object+0x34, not vtable bases.  Using table-0x34 as the
// object base exposes the real fields: in the dialog snapshot objects
// 0x006D70CC and 0x006D752C have +0x84 counts 2 / 3 and live +0xD4 lists
// (0x0067E4EE0 / 0x0067E5010).  Round646/647 checked +0xD4 at the table
// address (object+0x108) and therefore wrongly concluded every object was
// empty.  The dump-code oracle below runs the five *live* top-level nodes;
// the old scratch-list oracle is kept as the branch-coverage case.
pub const R606BF_487D30_SCRATCH: [u32; 7] = [
    0x1001C000, 0x1001C040, 0x1001C050, 0x1001C060, 0x1001C100, 0x1001C120, 0x1001C140,
];
pub const R606BF_487D30_ORACLE_FREES: [u32; 5] =
    [0x1001C100, 0x1001C040, 0x1001C050, 0x1001C060, 0x1001C000];
pub const R606BF_487D30_ORACLE_EMPTY_FREES: [u32; 1] = [0x1001C000];
// References to the first method-table address are zero, but that is not
// evidence against live instances: the live objects keep the table inline
// at object+0x34 (see LIVE_OBJECTS below).
pub const R606BF_487D30_VTABLE_REFS: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R606bfListNode {
    pub node: u32,
    pub next: u32,
    pub payload: u32,
    pub flags: u8,
}

/// Round 648: the two live objects in the dialog snapshot that expose a
/// non-empty +0xD4 list (the list consumed by sub_487D70 -> sub_487D30).
pub const R606BF_487D30_LIVE_OBJECTS: [u32; 2] = [0x006D70CC, 0x006D752C];
pub const R606BF_487D30_LIVE_COUNTS: [u32; 2] = [2, 3];
pub const R606BF_487D30_LIVE_HEADS: [u32; 2] = [0x0067E4EE0, 0x0067E5010];
/// Object +0xD8 / +0xDC / +0xE0 (freed by sub_487D70 through sub_487CB0 or
/// sub_545B30); all three are non-zero for the two live dialog objects.
pub const R606BF_487D30_LIVE_D8_DC_E0: [[u32; 3]; 2] = [
    [0x00686B378, 0x00686B348, 0x0067E4D78],
    [0x00686B258, 0x00686B228, 0x0067E4CA0],
];
/// The five live top-level nodes (linked through +0) in object order.
pub const R606BF_487D30_LIVE_TOP_NODES: [&[u32]; 2] = [
    &[0x0067E4EE0, 0x0067E4E40],
    &[0x0067E5010, 0x0067E4F00, 0x0067E4D00],
];
/// Flat list of the live top-level nodes and their +4 child-chain heads.
pub const R606BF_487D30_LIVE_TOPS: [u32; 5] = [
    0x0067E4EE0,
    0x0067E4E40,
    0x0067E5010,
    0x0067E4F00,
    0x0067E4D00,
];
pub const R606BF_487D30_LIVE_CHILD_HEADS: [u32; 5] = [
    0x0067E4EC0,
    0x0067E4E20,
    0x0067E4F98,
    0x0067E4D58,
    0x0067E4CE0,
];
/// Child chains of the five live top-level nodes (4 + 4 + 2 + 2 + 2).
pub const R606BF_487D30_LIVE_CHILDREN: [R606bfListNode; 14] = [
    R606bfListNode {
        node: 0x0067E4EC0,
        next: 0x0067E4EA0,
        payload: 0x03216F6E,
        flags: 0,
    },
    R606bfListNode {
        node: 0x0067E4EA0,
        next: 0x0067E4E80,
        payload: 0x03216417,
        flags: 0,
    },
    R606bfListNode {
        node: 0x0067E4E80,
        next: 0x0067E4E60,
        payload: 0x0067E4F80,
        flags: 1,
    },
    R606bfListNode {
        node: 0x0067E4E60,
        next: 0,
        payload: 0x0067E4F48,
        flags: 1,
    },
    R606bfListNode {
        node: 0x0067E4E20,
        next: 0x0067E4E00,
        payload: 0x03216F72,
        flags: 0,
    },
    R606bfListNode {
        node: 0x0067E4E00,
        next: 0x0067E4DE0,
        payload: 0x03216417,
        flags: 0,
    },
    R606bfListNode {
        node: 0x0067E4DE0,
        next: 0x0067E4DC0,
        payload: 0x0067E4FF8,
        flags: 1,
    },
    R606bfListNode {
        node: 0x0067E4DC0,
        next: 0,
        payload: 0x0067E4D20,
        flags: 1,
    },
    R606bfListNode {
        node: 0x0067E4F98,
        next: 0x0067E4F60,
        payload: 0x03216F6E,
        flags: 0,
    },
    R606bfListNode {
        node: 0x0067E4F60,
        next: 0,
        payload: 0x0059E08C,
        flags: 0,
    },
    R606bfListNode {
        node: 0x0067E4D58,
        next: 0x0067E4D38,
        payload: 0x03216F72,
        flags: 0,
    },
    R606bfListNode {
        node: 0x0067E4D38,
        next: 0,
        payload: 0x0059E08C,
        flags: 0,
    },
    R606bfListNode {
        node: 0x0067E4CE0,
        next: 0x0067E4CC0,
        payload: 0x03216F76,
        flags: 0,
    },
    R606bfListNode {
        node: 0x0067E4CC0,
        next: 0,
        payload: 0x0059E08C,
        flags: 0,
    },
];
/// Per top-level node, the free order observed by executing the dump
/// 0x487D30 body with that live node as EAX (sub_545B30 stubbed to record
/// EAX and return 1).  Same order as the pure `free_sequence` model.
pub const R606BF_487D30_LIVE_FREES: [&[u32]; 5] = [
    &[
        0x0067E4EC0,
        0x0067E4EA0,
        0x0067E4F80,
        0x0067E4E80,
        0x0067E4F48,
        0x0067E4E60,
        0x0067E4EE0,
    ],
    &[
        0x0067E4E20,
        0x0067E4E00,
        0x0067E4FF8,
        0x0067E4DE0,
        0x0067E4D20,
        0x0067E4DC0,
        0x0067E4E40,
    ],
    &[0x0067E4F98, 0x0067E4F60, 0x0067E5010],
    &[0x0067E4D58, 0x0067E4D38, 0x0067E4F00],
    &[0x0067E4CE0, 0x0067E4CC0, 0x0067E4D00],
];

/// Pure model of sub_487D30: walk `head` through `nodes` (matching on
/// `node`), collecting the exact order in which sub_545B30 would be called.
/// A non-zero payload is freed only when bit 0 of its node flag byte is set.
pub fn r606bf_487d30_free_sequence(header: u32, head: u32, nodes: &[R606bfListNode]) -> Vec<u32> {
    let mut out = Vec::new();
    let mut cur = head;
    let mut steps = 0usize;
    while cur != 0 {
        let found = nodes.iter().find(|n| n.node == cur);
        let Some(n) = found else { break };
        if n.payload != 0 && (n.flags & 1) != 0 {
            out.push(n.payload);
        }
        out.push(n.node);
        cur = n.next;
        steps += 1;
        if steps > nodes.len() {
            break;
        }
    }
    out.push(header);
    out
}

// ===========================================================================
// sub_574A60 @ 0x00574A60 -- 16-bit CRC-like checksum (table at 0x5C76A0)
// ===========================================================================
// EAX=ptr, EDX=len.  i = 0xFBEA; for each byte: i = (i >> 8) ^
// table[(i & 0xFF) ^ byte] (u16 table entry); return i (zero-extended).
// Only the first 256 words of the 0x5C76A0 table are addressed
// (`mov cx, word[ecx*2+5c76a0]` after `xor ecx, ebx` with 8-bit parts).
// The 512-byte 256-word table is identical in all seven dumps
// (SHA-256 961656ea...), T[0]=0, T[1]=0xC0C1, T[255]=0x4040.
// Buffers: the 1087-byte speed-limit table (6 race dumps) and the 12 bytes at
// 0x005BA2FC in the dialog snapshot (where 5CD094 is 0).
pub const R606BF_574A60_TABLE: [u16; 256] = [
    0x0000, 0xC0C1, 0xC181, 0x0140, 0xC301, 0x03C0, 0x0280, 0xC241, 0xC601, 0x06C0, 0x0780, 0xC741,
    0x0500, 0xC5C1, 0xC481, 0x0440, 0xCC01, 0x0CC0, 0x0D80, 0xCD41, 0x0F00, 0xCFC1, 0xCE81, 0x0E40,
    0x0A00, 0xCAC1, 0xCB81, 0x0B40, 0xC901, 0x09C0, 0x0880, 0xC841, 0xD801, 0x18C0, 0x1980, 0xD941,
    0x1B00, 0xDBC1, 0xDA81, 0x1A40, 0x1E00, 0xDEC1, 0xDF81, 0x1F40, 0xDD01, 0x1DC0, 0x1C80, 0xDC41,
    0x1400, 0xD4C1, 0xD581, 0x1540, 0xD701, 0x17C0, 0x1680, 0xD641, 0xD201, 0x12C0, 0x1380, 0xD341,
    0x1100, 0xD1C1, 0xD081, 0x1040, 0xF001, 0x30C0, 0x3180, 0xF141, 0x3300, 0xF3C1, 0xF281, 0x3240,
    0x3600, 0xF6C1, 0xF781, 0x3740, 0xF501, 0x35C0, 0x3480, 0xF441, 0x3C00, 0xFCC1, 0xFD81, 0x3D40,
    0xFF01, 0x3FC0, 0x3E80, 0xFE41, 0xFA01, 0x3AC0, 0x3B80, 0xFB41, 0x3900, 0xF9C1, 0xF881, 0x3840,
    0x2800, 0xE8C1, 0xE981, 0x2940, 0xEB01, 0x2BC0, 0x2A80, 0xEA41, 0xEE01, 0x2EC0, 0x2F80, 0xEF41,
    0x2D00, 0xEDC1, 0xEC81, 0x2C40, 0xE401, 0x24C0, 0x2580, 0xE541, 0x2700, 0xE7C1, 0xE681, 0x2640,
    0x2200, 0xE2C1, 0xE381, 0x2340, 0xE101, 0x21C0, 0x2080, 0xE041, 0xA001, 0x60C0, 0x6180, 0xA141,
    0x6300, 0xA3C1, 0xA281, 0x6240, 0x6600, 0xA6C1, 0xA781, 0x6740, 0xA501, 0x65C0, 0x6480, 0xA441,
    0x6C00, 0xACC1, 0xAD81, 0x6D40, 0xAF01, 0x6FC0, 0x6E80, 0xAE41, 0xAA01, 0x6AC0, 0x6B80, 0xAB41,
    0x6900, 0xA9C1, 0xA881, 0x6840, 0x7800, 0xB8C1, 0xB981, 0x7940, 0xBB01, 0x7BC0, 0x7A80, 0xBA41,
    0xBE01, 0x7EC0, 0x7F80, 0xBF41, 0x7D00, 0xBDC1, 0xBC81, 0x7C40, 0xB401, 0x74C0, 0x7580, 0xB541,
    0x7700, 0xB7C1, 0xB681, 0x7640, 0x7200, 0xB2C1, 0xB381, 0x7340, 0xB101, 0x71C0, 0x7080, 0xB041,
    0x5000, 0x90C1, 0x9181, 0x5140, 0x9301, 0x53C0, 0x5280, 0x9241, 0x9601, 0x56C0, 0x5780, 0x9741,
    0x5500, 0x95C1, 0x9481, 0x5440, 0x9C01, 0x5CC0, 0x5D80, 0x9D41, 0x5F00, 0x9FC1, 0x9E81, 0x5E40,
    0x5A00, 0x9AC1, 0x9B81, 0x5B40, 0x9901, 0x59C0, 0x5880, 0x9841, 0x8801, 0x48C0, 0x4980, 0x8941,
    0x4B00, 0x8BC1, 0x8A81, 0x4A40, 0x4E00, 0x8EC1, 0x8F81, 0x4F40, 0x8D01, 0x4DC0, 0x4C80, 0x8C41,
    0x4400, 0x84C1, 0x8581, 0x4540, 0x8701, 0x47C0, 0x4680, 0x8641, 0x8201, 0x42C0, 0x4380, 0x8341,
    0x4100, 0x81C1, 0x8081, 0x4040,
];
pub const R606BF_574A60_ORACLE_RET: [u32; 7] = [
    0x00004275, 0x00004275, 0x00004275, 0x00004275, 0x00004275, 0x00000E17, 0x00004275,
];
pub const R606BF_574A60_ORACLE_ONE_BYTE: [u32; 7] = [
    0x0000A77A, 0x0000A77A, 0x0000A77A, 0x0000A77A, 0x0000A77A, 0x00008F7A, 0x0000A77A,
];
pub const R606BF_574A60_ORACLE_EMPTY: u32 = 0x0000FBEA;
pub const R606BF_574A60_DIALOG_INPUT: [u8; 12] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x47, 0x00, 0x00, 0x00, 0x00,
];

pub fn r606bf_574a60(data: &[u8], table: &[u16; 256]) -> u32 {
    let mut i: u32 = 0xFBEA;
    for &byte in data {
        let index = usize::from(byte ^ (i as u8));
        i = (i >> 8) ^ u32::from(table[index]);
    }
    i & 0xFFFF
}

// ===========================================================================
// sub_4C1850 @ 0x004C1850 -- reset the UI stream state
// ===========================================================================
// if (dword_741D54 != 0) {
//     eax = dword_741CD4[2*dword_741CC4] >> 16;   // dword stride 8 bytes
//     result = sub_46E9D0(eax);                  // no live stream in snapshots
// }
// dword_741D58 = dword_741D5C = dword_741D54 = 0;
// On the guard==0 path EAX is returned untouched (not initialised by the
// function).  dword_741CC4 is -1 in all seven dumps; the C index expression
// wraps to dword_741CCC (== 0).  All 741CD4 entries are 0xFFFFFFFF.
pub const R606BF_4C1850_G_741CC4: [u32; 7] = [
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
];
pub const R606BF_4C1850_G_741CCC: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BF_4C1850_G_741CD0: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BF_4C1850_G_741CD4_0: [u32; 7] = [
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
];
pub const R606BF_4C1850_G_741D54: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BF_4C1850_G_741D58: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BF_4C1850_G_741D5C: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BF_4C1850_G_741D50: [u32; 7] = [
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
];
pub const R606BF_4C1850_FORCED_IDX0_RET: u32 = 0xFFFFFFFF;
pub const R606BF_4C1850_FORCED_REALIDX_ARG: u32 = 0;
pub const R606BF_4C1850_TABLE_BASE: u32 = 0x741CD4;

/// Address of `dword_741CD4[2 * index]` using the retail 32-bit wrapping
/// index arithmetic (index 0xFFFFFFFF reads dword_741CCC).
pub fn r606bf_4c1850_table_va(index: u32) -> u32 {
    0x741CD4u32.wrapping_add(index.wrapping_mul(8))
}

/// The argument handed to sub_46E9D0 (`table_word >> 16`), None when the
/// guard is 0 and sub_46E9D0 is not called.  The three state dwords are
/// written to zero on both paths.
pub fn r606bf_4c1850_arg(guard: u32, table_word: u32) -> Option<u16> {
    if guard != 0 {
        Some((table_word >> 16) as u16)
    } else {
        None
    }
}

// ===========================================================================
// sub_4E55E0 @ 0x004E55E0 -- mark a dynamically linked lobby list as dirty
// ===========================================================================
// EAX=a1.  if (a1 == 0 || *(u32*)a1 == 0) return 0;
//          p = *(u32*)a1; *(u32*)(p+0x24) = 1; return 1;
// The three call-site globals 0x8526B0 / 0x8526B8 / 0x852758 have first
// dword 0 in all seven dumps -> natural snapshot state returns 0.  The
// positive path was exercised with another real dump pointer chain:
// 0x5CD090 -> head (0x092D4788 in pairfinal), where [head+0x24] is
// 0x4A4B4B4B before and 1 after the dumped code runs.
pub const R606BF_4E55E0_G_8526B0: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BF_4E55E0_G_8526B8: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BF_4E55E0_G_852758: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BF_4E55E0_G_8526BC: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BF_4E55E0_G_852754: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BF_4E55E0_G_5CD090: [u32; 7] = [
    0x092D4788, 0x06944788, 0x069F4788, 0x06964788, 0x06944788, 0x00000000, 0x068C4788,
];
pub const R606BF_4E55E0_HEAD_P24_BEFORE: [u32; 7] = [
    0x4A4B4B4B, 0x4A4B4B4B, 0x4A4B4B4B, 0x4A4B4B4B, 0x4A4B4B4B, 0x00000000, 0x4A4B4B4B,
];
pub const R606BF_4E55E0_FIELD_OFFSET: u32 = 0x24;
pub const R606BF_4E55E0_HEAD_P24_AFTER: u32 = 1;
pub const R606BF_4E55E0_HEAD_P24_BEFORE_VALUE: u32 = 0x4A4B4B4B;

/// If the chain is valid, returns the address that the retail function writes
/// 1 to (`*(u32*)a1 + 0x24`); None means the early `return 0` path.
pub fn r606bf_4e55e0_write_va(a1: u32, head: u32) -> Option<u32> {
    if a1 == 0 || head == 0 {
        None
    } else {
        Some(head.wrapping_add(0x24))
    }
}

// ===========================================================================
// sub_50D6B0 @ 0x0050D6B0 -- ambient-light colour setup wrapper
// ===========================================================================
// sub_4F0240(dword_7C3D34 != 0)  -> dword_823C9C = 0/1
// sub_4F0260(&dword_5BA2FC)      -> 5BCFCC/D0/D4 = 5BA2FC/300/304
// sub_4F0370(a1)                 -> the 14 scaled/byte fields below; EAX is
//                                   dword_823CA8 = (a1 & 0xFF) >> 1
// v1=BYTE2(a1), v2=BYTE1(a1), v3=a1&0xFF:
//   823CA0=v1/3, 823CA4=v2/3, 823CA8=v3>>1;
//   5BCFE4=min(2*v1,255), 5BCFE8=min(2*v2,255), 5BCFEC=min(2*v3,255);
//   5BCFF0=5BCFE4-823CA0, 5BCFF4=5BCFE8-823CA4, 5BCFF8=5BCFEC-823CA8;
//   5BCFD8=v1, 5BCFDC=v2, 5BCFE0=v3;
//   5BD000 = v3 | v1<<16 | old&0xFF000000 | v2<<8
//   5BD004 = 823CA8 | old&0xFF000000 | 823CA0<<16 | 823CA4<<8
// 42 oracle cases (7 dumps x 6 a1 values) match, plus forced gate=0 -> 0.
pub const R606BF_50D6B0_G_7C3D34: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];
pub const R606BF_50D6B0_G_823C9C_BEFORE: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000001,
];
pub const R606BF_50D6B0_C_5BA2FC: [u32; 7] = [
    0xBF15495A, 0xBF15495A, 0xBF15495A, 0xBF15495A, 0xBF15495A, 0x00000000, 0xBF15495A,
];
pub const R606BF_50D6B0_C_5BA300: [u32; 7] = [
    0x3F4F1BBD, 0x3F4F1BBD, 0x3F4F1BBD, 0x3F4F1BBD, 0x3F4F1BBD, 0x47800000, 0x3F4F1BBD,
];
pub const R606BF_50D6B0_C_5BA304: [u32; 7] = [
    0x3D96DFA9, 0x3D96DFA9, 0x3D96DFA9, 0x3D96DFA9, 0x3D96DFA9, 0x00000000, 0x3D96DFA9,
];
pub const R606BF_50D6B0_G_5BD000_BEFORE: [u32; 7] = [
    0xFFA0A9EF, 0xFF9CA5EB, 0xFF414683, 0xFF5C6299, 0xFFA0A9EF, 0xFF7F7F7F, 0xFF6F75B0,
];
pub const R606BF_50D6B0_G_5BD004_BEFORE: [u32; 7] = [
    0xFF353877, 0xFF343775, 0xFF151741, 0xFF1E204C, 0xFF353877, 0xFF000000, 0xFF252758,
];
pub const R606BF_50D6B0_G_5BCFCC_BEFORE: [u32; 7] = [
    0xBF15495A, 0xBF15495A, 0xBF15495A, 0xBF15495A, 0xBF15495A, 0x00000000, 0xBF15495A,
];
pub const R606BF_50D6B0_G_5BCFD0_BEFORE: [u32; 7] = [
    0x3F4F1BBD, 0x3F4F1BBD, 0x3F4F1BBD, 0x3F4F1BBD, 0x3F4F1BBD, 0xBF800000, 0x3F4F1BBD,
];
pub const R606BF_50D6B0_G_5BCFD4_BEFORE: [u32; 7] = [
    0x3D96DFA9, 0x3D96DFA9, 0x3D96DFA9, 0x3D96DFA9, 0x3D96DFA9, 0x00000000, 0x3D96DFA9,
];
pub const R606BF_50D6B0_G_5BCFFC_BEFORE: [u32; 7] = [
    0xC3B4B4C3, 0xC0B1B1C0, 0x877C7C87, 0xA29595A2, 0xC6B7B7C6, 0x7F7F7F7F, 0x90858590,
];

/// The 19 globals written by sub_50D6B0/sub_4F0370, in the oracle's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R606bf50d6b0State {
    pub g_823c9c: u32,
    pub g_823ca0: u32,
    pub g_823ca4: u32,
    pub g_823ca8: u32,
    pub g_5bcfcc: u32,
    pub g_5bcfd0: u32,
    pub g_5bcfd4: u32,
    pub g_5bcfd8: u32,
    pub g_5bcfdc: u32,
    pub g_5bcfe0: u32,
    pub g_5bcfe4: u32,
    pub g_5bcfe8: u32,
    pub g_5bcfec: u32,
    pub g_5bcff0: u32,
    pub g_5bcff4: u32,
    pub g_5bcff8: u32,
    pub g_5bcffc: u32,
    pub g_5bd000: u32,
    pub g_5bd004: u32,
}

impl R606bf50d6b0State {
    pub fn to_array(self) -> [u32; 19] {
        [
            self.g_823c9c,
            self.g_823ca0,
            self.g_823ca4,
            self.g_823ca8,
            self.g_5bcfcc,
            self.g_5bcfd0,
            self.g_5bcfd4,
            self.g_5bcfd8,
            self.g_5bcfdc,
            self.g_5bcfe0,
            self.g_5bcfe4,
            self.g_5bcfe8,
            self.g_5bcfec,
            self.g_5bcff0,
            self.g_5bcff4,
            self.g_5bcff8,
            self.g_5bcffc,
            self.g_5bd000,
            self.g_5bd004,
        ]
    }
}

/// One unicorn oracle case: dword_7C3D34 is 1 in all seven dumps, ambient is
/// the three dumped 0x5BA2FC words, old0/old1 are the dumped 5BD000/5BD004
/// words whose top byte is preserved.
#[derive(Clone, Copy, Debug)]
pub struct R606bf50d6b0Case {
    pub dump: u8,
    pub a1: u32,
    pub ret: u32,
    pub state: [u32; 19],
}

pub fn r606bf_50d6b0(
    gate_7c3d34: u32,
    a1: u32,
    ambient: [u32; 3],
    old_5bd000: u32,
    old_5bd004: u32,
    old_5bcffc: u32,
) -> (u32, R606bf50d6b0State) {
    let v1 = (a1 >> 16) & 0xFF;
    let v2 = (a1 >> 8) & 0xFF;
    let v3 = a1 & 0xFF;
    let g_823ca0 = v1 / 3;
    let g_823ca4 = v2 / 3;
    let g_823ca8 = v3 >> 1;
    let g_5bcfe4 = (2 * v1).min(0xFF);
    let g_5bcfe8 = (2 * v2).min(0xFF);
    let g_5bcfec = (2 * v3).min(0xFF);
    let state = R606bf50d6b0State {
        g_823c9c: u32::from(gate_7c3d34 != 0),
        g_823ca0,
        g_823ca4,
        g_823ca8,
        g_5bcfcc: ambient[0],
        g_5bcfd0: ambient[1],
        g_5bcfd4: ambient[2],
        g_5bcfd8: v1,
        g_5bcfdc: v2,
        g_5bcfe0: v3,
        g_5bcfe4,
        g_5bcfe8,
        g_5bcfec,
        g_5bcff0: g_5bcfe4 - g_823ca0,
        g_5bcff4: g_5bcfe8 - g_823ca4,
        g_5bcff8: g_5bcfec - g_823ca8,
        g_5bcffc: old_5bcffc,
        g_5bd000: v3 | (v1 << 16) | (old_5bd000 & 0xFF00_0000) | (v2 << 8),
        g_5bd004: g_823ca8 | (old_5bd004 & 0xFF00_0000) | (g_823ca0 << 16) | (g_823ca4 << 8),
    };
    (g_823ca8, state)
}
pub const R606BF_50D6B0_ORACLE_RET: [u32; 42] = [
    0x0000002D, 0x0000005E, 0x00000054, 0x0000007F, 0x00000000, 0x00000077, 0x0000002D, 0x0000005E,
    0x00000054, 0x0000007F, 0x00000000, 0x00000077, 0x0000002D, 0x0000005E, 0x00000054, 0x0000007F,
    0x00000000, 0x00000077, 0x0000002D, 0x0000005E, 0x00000054, 0x0000007F, 0x00000000, 0x00000077,
    0x0000002D, 0x0000005E, 0x00000054, 0x0000007F, 0x00000000, 0x00000077, 0x00000000, 0x00000000,
    0x00000000, 0x0000007F, 0x00000000, 0x00000077, 0x0000002D, 0x0000005E, 0x00000054, 0x0000007F,
    0x00000000, 0x00000077,
];
pub const R606BF_50D6B0_ORACLE_STATE: [[u32; 19]; 42] = [
    [
        0x00000001, 0x00000007, 0x00000018, 0x0000002D, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x00000015, 0x00000049, 0x0000005A, 0x0000002A, 0x00000092, 0x000000B4, 0x00000023,
        0x0000007A, 0x00000087, 0xC3B4B4C3, 0xFF15495A, 0xFF07182D,
    ],
    [
        0x00000001, 0x0000001A, 0x00000009, 0x0000005E, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x0000004F, 0x0000001B, 0x000000BD, 0x0000009E, 0x00000036, 0x000000FF, 0x00000084,
        0x0000002D, 0x000000A1, 0xC3B4B4C3, 0xFF4F1BBD, 0xFF1A095E,
    ],
    [
        0x00000001, 0x00000032, 0x0000004A, 0x00000054, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x00000096, 0x000000DF, 0x000000A9, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000CD,
        0x000000B5, 0x000000AB, 0xC3B4B4C3, 0xFF96DFA9, 0xFF324A54,
    ],
    [
        0x00000001, 0x00000055, 0x00000055, 0x0000007F, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000AA,
        0x000000AA, 0x00000080, 0xC3B4B4C3, 0xFFFFFFFF, 0xFF55557F,
    ],
    [
        0x00000001, 0x00000000, 0x00000000, 0x00000000, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0xC3B4B4C3, 0xFF000000, 0xFF000000,
    ],
    [
        0x00000001, 0x00000035, 0x00000038, 0x00000077, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x000000A0, 0x000000A9, 0x000000EF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000CA,
        0x000000C7, 0x00000088, 0xC3B4B4C3, 0xFFA0A9EF, 0xFF353877,
    ],
    [
        0x00000001, 0x00000007, 0x00000018, 0x0000002D, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x00000015, 0x00000049, 0x0000005A, 0x0000002A, 0x00000092, 0x000000B4, 0x00000023,
        0x0000007A, 0x00000087, 0xC0B1B1C0, 0xFF15495A, 0xFF07182D,
    ],
    [
        0x00000001, 0x0000001A, 0x00000009, 0x0000005E, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x0000004F, 0x0000001B, 0x000000BD, 0x0000009E, 0x00000036, 0x000000FF, 0x00000084,
        0x0000002D, 0x000000A1, 0xC0B1B1C0, 0xFF4F1BBD, 0xFF1A095E,
    ],
    [
        0x00000001, 0x00000032, 0x0000004A, 0x00000054, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x00000096, 0x000000DF, 0x000000A9, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000CD,
        0x000000B5, 0x000000AB, 0xC0B1B1C0, 0xFF96DFA9, 0xFF324A54,
    ],
    [
        0x00000001, 0x00000055, 0x00000055, 0x0000007F, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000AA,
        0x000000AA, 0x00000080, 0xC0B1B1C0, 0xFFFFFFFF, 0xFF55557F,
    ],
    [
        0x00000001, 0x00000000, 0x00000000, 0x00000000, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0xC0B1B1C0, 0xFF000000, 0xFF000000,
    ],
    [
        0x00000001, 0x00000035, 0x00000038, 0x00000077, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x000000A0, 0x000000A9, 0x000000EF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000CA,
        0x000000C7, 0x00000088, 0xC0B1B1C0, 0xFFA0A9EF, 0xFF353877,
    ],
    [
        0x00000001, 0x00000007, 0x00000018, 0x0000002D, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x00000015, 0x00000049, 0x0000005A, 0x0000002A, 0x00000092, 0x000000B4, 0x00000023,
        0x0000007A, 0x00000087, 0x877C7C87, 0xFF15495A, 0xFF07182D,
    ],
    [
        0x00000001, 0x0000001A, 0x00000009, 0x0000005E, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x0000004F, 0x0000001B, 0x000000BD, 0x0000009E, 0x00000036, 0x000000FF, 0x00000084,
        0x0000002D, 0x000000A1, 0x877C7C87, 0xFF4F1BBD, 0xFF1A095E,
    ],
    [
        0x00000001, 0x00000032, 0x0000004A, 0x00000054, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x00000096, 0x000000DF, 0x000000A9, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000CD,
        0x000000B5, 0x000000AB, 0x877C7C87, 0xFF96DFA9, 0xFF324A54,
    ],
    [
        0x00000001, 0x00000055, 0x00000055, 0x0000007F, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000AA,
        0x000000AA, 0x00000080, 0x877C7C87, 0xFFFFFFFF, 0xFF55557F,
    ],
    [
        0x00000001, 0x00000000, 0x00000000, 0x00000000, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x877C7C87, 0xFF000000, 0xFF000000,
    ],
    [
        0x00000001, 0x00000035, 0x00000038, 0x00000077, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x000000A0, 0x000000A9, 0x000000EF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000CA,
        0x000000C7, 0x00000088, 0x877C7C87, 0xFFA0A9EF, 0xFF353877,
    ],
    [
        0x00000001, 0x00000007, 0x00000018, 0x0000002D, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x00000015, 0x00000049, 0x0000005A, 0x0000002A, 0x00000092, 0x000000B4, 0x00000023,
        0x0000007A, 0x00000087, 0xA29595A2, 0xFF15495A, 0xFF07182D,
    ],
    [
        0x00000001, 0x0000001A, 0x00000009, 0x0000005E, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x0000004F, 0x0000001B, 0x000000BD, 0x0000009E, 0x00000036, 0x000000FF, 0x00000084,
        0x0000002D, 0x000000A1, 0xA29595A2, 0xFF4F1BBD, 0xFF1A095E,
    ],
    [
        0x00000001, 0x00000032, 0x0000004A, 0x00000054, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x00000096, 0x000000DF, 0x000000A9, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000CD,
        0x000000B5, 0x000000AB, 0xA29595A2, 0xFF96DFA9, 0xFF324A54,
    ],
    [
        0x00000001, 0x00000055, 0x00000055, 0x0000007F, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000AA,
        0x000000AA, 0x00000080, 0xA29595A2, 0xFFFFFFFF, 0xFF55557F,
    ],
    [
        0x00000001, 0x00000000, 0x00000000, 0x00000000, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0xA29595A2, 0xFF000000, 0xFF000000,
    ],
    [
        0x00000001, 0x00000035, 0x00000038, 0x00000077, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x000000A0, 0x000000A9, 0x000000EF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000CA,
        0x000000C7, 0x00000088, 0xA29595A2, 0xFFA0A9EF, 0xFF353877,
    ],
    [
        0x00000001, 0x00000007, 0x00000018, 0x0000002D, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x00000015, 0x00000049, 0x0000005A, 0x0000002A, 0x00000092, 0x000000B4, 0x00000023,
        0x0000007A, 0x00000087, 0xC6B7B7C6, 0xFF15495A, 0xFF07182D,
    ],
    [
        0x00000001, 0x0000001A, 0x00000009, 0x0000005E, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x0000004F, 0x0000001B, 0x000000BD, 0x0000009E, 0x00000036, 0x000000FF, 0x00000084,
        0x0000002D, 0x000000A1, 0xC6B7B7C6, 0xFF4F1BBD, 0xFF1A095E,
    ],
    [
        0x00000001, 0x00000032, 0x0000004A, 0x00000054, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x00000096, 0x000000DF, 0x000000A9, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000CD,
        0x000000B5, 0x000000AB, 0xC6B7B7C6, 0xFF96DFA9, 0xFF324A54,
    ],
    [
        0x00000001, 0x00000055, 0x00000055, 0x0000007F, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000AA,
        0x000000AA, 0x00000080, 0xC6B7B7C6, 0xFFFFFFFF, 0xFF55557F,
    ],
    [
        0x00000001, 0x00000000, 0x00000000, 0x00000000, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0xC6B7B7C6, 0xFF000000, 0xFF000000,
    ],
    [
        0x00000001, 0x00000035, 0x00000038, 0x00000077, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x000000A0, 0x000000A9, 0x000000EF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000CA,
        0x000000C7, 0x00000088, 0xC6B7B7C6, 0xFFA0A9EF, 0xFF353877,
    ],
    [
        0x00000001, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x47800000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x7F7F7F7F, 0xFF000000, 0xFF000000,
    ],
    [
        0x00000001, 0x0000002A, 0x00000000, 0x00000000, 0x00000000, 0x47800000, 0x00000000,
        0x00000080, 0x00000000, 0x00000000, 0x000000FF, 0x00000000, 0x00000000, 0x000000D5,
        0x00000000, 0x00000000, 0x7F7F7F7F, 0xFF800000, 0xFF2A0000,
    ],
    [
        0x00000001, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x47800000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x7F7F7F7F, 0xFF000000, 0xFF000000,
    ],
    [
        0x00000001, 0x00000055, 0x00000055, 0x0000007F, 0x00000000, 0x47800000, 0x00000000,
        0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000AA,
        0x000000AA, 0x00000080, 0x7F7F7F7F, 0xFFFFFFFF, 0xFF55557F,
    ],
    [
        0x00000001, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x47800000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x7F7F7F7F, 0xFF000000, 0xFF000000,
    ],
    [
        0x00000001, 0x00000035, 0x00000038, 0x00000077, 0x00000000, 0x47800000, 0x00000000,
        0x000000A0, 0x000000A9, 0x000000EF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000CA,
        0x000000C7, 0x00000088, 0x7F7F7F7F, 0xFFA0A9EF, 0xFF353877,
    ],
    [
        0x00000001, 0x00000007, 0x00000018, 0x0000002D, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x00000015, 0x00000049, 0x0000005A, 0x0000002A, 0x00000092, 0x000000B4, 0x00000023,
        0x0000007A, 0x00000087, 0x90858590, 0xFF15495A, 0xFF07182D,
    ],
    [
        0x00000001, 0x0000001A, 0x00000009, 0x0000005E, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x0000004F, 0x0000001B, 0x000000BD, 0x0000009E, 0x00000036, 0x000000FF, 0x00000084,
        0x0000002D, 0x000000A1, 0x90858590, 0xFF4F1BBD, 0xFF1A095E,
    ],
    [
        0x00000001, 0x00000032, 0x0000004A, 0x00000054, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x00000096, 0x000000DF, 0x000000A9, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000CD,
        0x000000B5, 0x000000AB, 0x90858590, 0xFF96DFA9, 0xFF324A54,
    ],
    [
        0x00000001, 0x00000055, 0x00000055, 0x0000007F, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000AA,
        0x000000AA, 0x00000080, 0x90858590, 0xFFFFFFFF, 0xFF55557F,
    ],
    [
        0x00000001, 0x00000000, 0x00000000, 0x00000000, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x90858590, 0xFF000000, 0xFF000000,
    ],
    [
        0x00000001, 0x00000035, 0x00000038, 0x00000077, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9,
        0x000000A0, 0x000000A9, 0x000000EF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000CA,
        0x000000C7, 0x00000088, 0x90858590, 0xFFA0A9EF, 0xFF353877,
    ],
];
pub const R606BF_50D6B0_ORACLE_A1: [u32; 42] = [
    0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9, 0xFFFFFFFF, 0x00000000, 0xFFA0A9EF, 0xBF15495A, 0x3F4F1BBD,
    0x3D96DFA9, 0xFFFFFFFF, 0x00000000, 0xFFA0A9EF, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9, 0xFFFFFFFF,
    0x00000000, 0xFFA0A9EF, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9, 0xFFFFFFFF, 0x00000000, 0xFFA0A9EF,
    0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9, 0xFFFFFFFF, 0x00000000, 0xFFA0A9EF, 0x00000000, 0x47800000,
    0x00000000, 0xFFFFFFFF, 0x00000000, 0xFFA0A9EF, 0xBF15495A, 0x3F4F1BBD, 0x3D96DFA9, 0xFFFFFFFF,
    0x00000000, 0xFFA0A9EF,
];
pub const R606BF_50D6B0_ORACLE_DUMP: [u8; 42] = [
    0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 4, 4, 4, 4, 4, 4, 5, 5,
    5, 5, 5, 5, 6, 6, 6, 6, 6, 6,
];
pub const R606BF_50D6B0_ORACLE_GATE0_RET: [u32; 7] = [
    0x0000002D, 0x0000002D, 0x0000002D, 0x0000002D, 0x0000002D, 0x0000002D, 0x0000002D,
];
pub const R606BF_50D6B0_ORACLE_GATE0_823C9C: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

// ===========================================================================
// sub_53CFC0 @ 0x0053CFC0 -- signed 3-way comparator
// ===========================================================================
// EAX=a, EDX=b.  if (a == b) return a^b (0); if (a <= b) return 1; else -1.
// The three dispatchers pick this comparator only for some mode globals:
// 0x8AF098==0, 0x8AF1B8==0 (also selects sub_53CF80), 0x8AF2D8==0.  All
// three mode dwords are 0 in all seven dumps; the 0x8AF098 switch case 0
// therefore executes exactly sub_53CFC0's body.
pub const R606BF_53CFC0_MODE_8AF098: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BF_53CFC0_MODE_8AF1B8: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BF_53CFC0_MODE_8AF2D8: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R606BF_53CFC0_ORACLE: [(u32, u32, i32); 56] = [
    (0xBF15495A, 0x3F4F1BBD, 1),
    (0x3F4F1BBD, 0xBF15495A, -1),
    (0xBF15495A, 0xBF15495A, 0),
    (0x3F4F1BBD, 0x3F4F1BBD, 0),
    (0xFFFFFFFF, 0x00000000, 1),
    (0x00000000, 0xFFFFFFFF, -1),
    (0xBF15495A, 0x3D96DFA9, 1),
    (0x3D96DFA9, 0xBF15495A, -1),
    (0xBF15495A, 0x3F4F1BBD, 1),
    (0x3F4F1BBD, 0xBF15495A, -1),
    (0xBF15495A, 0xBF15495A, 0),
    (0x3F4F1BBD, 0x3F4F1BBD, 0),
    (0xFFFFFFFF, 0x00000000, 1),
    (0x00000000, 0xFFFFFFFF, -1),
    (0xBF15495A, 0x3D96DFA9, 1),
    (0x3D96DFA9, 0xBF15495A, -1),
    (0xBF15495A, 0x3F4F1BBD, 1),
    (0x3F4F1BBD, 0xBF15495A, -1),
    (0xBF15495A, 0xBF15495A, 0),
    (0x3F4F1BBD, 0x3F4F1BBD, 0),
    (0xFFFFFFFF, 0x00000000, 1),
    (0x00000000, 0xFFFFFFFF, -1),
    (0xBF15495A, 0x3D96DFA9, 1),
    (0x3D96DFA9, 0xBF15495A, -1),
    (0xBF15495A, 0x3F4F1BBD, 1),
    (0x3F4F1BBD, 0xBF15495A, -1),
    (0xBF15495A, 0xBF15495A, 0),
    (0x3F4F1BBD, 0x3F4F1BBD, 0),
    (0xFFFFFFFF, 0x00000000, 1),
    (0x00000000, 0xFFFFFFFF, -1),
    (0xBF15495A, 0x3D96DFA9, 1),
    (0x3D96DFA9, 0xBF15495A, -1),
    (0xBF15495A, 0x3F4F1BBD, 1),
    (0x3F4F1BBD, 0xBF15495A, -1),
    (0xBF15495A, 0xBF15495A, 0),
    (0x3F4F1BBD, 0x3F4F1BBD, 0),
    (0xFFFFFFFF, 0x00000000, 1),
    (0x00000000, 0xFFFFFFFF, -1),
    (0xBF15495A, 0x3D96DFA9, 1),
    (0x3D96DFA9, 0xBF15495A, -1),
    (0x00000000, 0x47800000, 1),
    (0x47800000, 0x00000000, -1),
    (0x00000000, 0x00000000, 0),
    (0x47800000, 0x47800000, 0),
    (0xFFFFFFFF, 0x00000000, 1),
    (0x00000000, 0xFFFFFFFF, -1),
    (0x00000000, 0x00000000, 0),
    (0x00000000, 0x00000000, 0),
    (0xBF15495A, 0x3F4F1BBD, 1),
    (0x3F4F1BBD, 0xBF15495A, -1),
    (0xBF15495A, 0xBF15495A, 0),
    (0x3F4F1BBD, 0x3F4F1BBD, 0),
    (0xFFFFFFFF, 0x00000000, 1),
    (0x00000000, 0xFFFFFFFF, -1),
    (0xBF15495A, 0x3D96DFA9, 1),
    (0x3D96DFA9, 0xBF15495A, -1),
];

pub fn r606bf_53cfc0(a: i32, b: i32) -> i32 {
    if a == b {
        a ^ b
    } else if a <= b {
        1
    } else {
        -1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r606bf_code_pins_match_seven_dumps() {
        assert_eq!(
            r606bf_fnv1a64(&R606BF_41C550_CODE),
            R606BF_41C550_CODE_FNV1A64
        );
        assert_eq!(
            r606bf_fnv1a64(&R606BF_4031B0_CODE),
            R606BF_4031B0_CODE_FNV1A64
        );
        assert_eq!(
            r606bf_fnv1a64(&R606BF_487D30_CODE),
            R606BF_487D30_CODE_FNV1A64
        );
        assert_eq!(
            r606bf_fnv1a64(&R606BF_574A60_CODE),
            R606BF_574A60_CODE_FNV1A64
        );
        assert_eq!(
            r606bf_fnv1a64(&R606BF_4C1850_CODE),
            R606BF_4C1850_CODE_FNV1A64
        );
        assert_eq!(
            r606bf_fnv1a64(&R606BF_4E55E0_CODE),
            R606BF_4E55E0_CODE_FNV1A64
        );
        assert_eq!(
            r606bf_fnv1a64(&R606BF_50D6B0_CODE),
            R606BF_50D6B0_CODE_FNV1A64
        );
        assert_eq!(
            r606bf_fnv1a64(&R606BF_53CFC0_CODE),
            R606BF_53CFC0_CODE_FNV1A64
        );
    }

    #[test]
    fn r606bf_41c550_speed_table_matches_dump_and_oracle() {
        assert_eq!(R606BF_41C550_TABLE.len(), 1087);
        assert!(R606BF_41C550_TABLE.iter().all(|b| b & 0x0F == 0));
        let mut hist = [0usize; 16];
        for (i, &b) in R606BF_41C550_TABLE.iter().enumerate() {
            hist[usize::from(b >> 4)] += 1;
            assert_eq!(r606bf_41c550(0, &R606BF_41C550_TABLE, i), i32::from(b >> 4));
        }
        assert_eq!(hist[4], 13);
        assert_eq!(hist[5], 24);
        assert_eq!(hist[6], 492);
        assert_eq!(hist[7], 446);
        assert_eq!(hist[8], 106);
        assert_eq!(hist[9], 6);
        for (&idx, &want) in R606BF_41C550_SAMPLE_INDICES
            .iter()
            .zip(R606BF_41C550_SAMPLE_NIBBLES.iter())
        {
            assert_eq!(
                r606bf_41c550(0, &R606BF_41C550_TABLE, idx as usize),
                want as i32
            );
            assert_eq!(
                i32::from(R606BF_41C550_TABLE[idx as usize] >> 4),
                want as i32
            );
        }
        assert_eq!(R606BF_41C550_G_5CCF3C, [0u32; 7]);
        assert_eq!(
            R606BF_41C550_G_65A9D0,
            [1087u32, 1087, 1087, 1087, 1087, 0, 1087]
        );
        for i in 0..7 {
            if R606BF_41C550_G_5CD094[i] != 0 {
                assert_eq!(R606BF_41C550_G_5CD094[i] - R606BF_41C550_G_5CD090[i], 0x220);
                assert_eq!(R606BF_41C550_G_5CD098[i] - R606BF_41C550_G_5CD094[i], 1087);
            }
        }
        for row in R606BF_41C550_ORACLE_FLAG0.iter() {
            for (j, &want) in row.iter().enumerate() {
                assert_eq!(row.len(), 8);
                assert_eq!(
                    r606bf_41c550(
                        0,
                        &R606BF_41C550_TABLE,
                        R606BF_41C550_SAMPLE_INDICES[j] as usize
                    ),
                    want as i32
                );
            }
        }
        assert_eq!(R606BF_41C550_ORACLE_FLAG1, [7u32; 7]);
        for i in 0..8 {
            assert_eq!(r606bf_41c550(1, &R606BF_41C550_TABLE, i), 7);
        }
    }

    #[test]
    fn r606bf_4031b0_toggles_dumped_racer_byte() {
        assert_eq!(R606BF_4031B0_BEFORE_U32_1448, 0x0001_0000);
        assert_eq!(R606BF_4031B0_AFTER1_U32_1448, 0x0001_1200);
        assert_eq!(R606BF_4031B0_AFTER2_U32_1448, 0x0001_1000);
        assert_eq!(R606BF_4031B0_RET, 0x0066_1D98);
        for v in R606BF_4031B0_BYTE1449_BEFORE.iter() {
            assert_eq!(r606bf_4031b0(*v as u8), 0x12);
        }
        for v in R606BF_4031B0_BYTE1449_AFTER1.iter() {
            assert_eq!(*v, 0x12);
            assert_eq!(r606bf_4031b0(*v as u8), 0x10);
        }
        for v in R606BF_4031B0_BYTE1449_AFTER2.iter() {
            assert_eq!(*v, 0x10);
        }
        assert_eq!(r606bf_4031b0(0xFE), 0xFC);
        assert_eq!(r606bf_4031b0(0x02), 0x10);
        assert_eq!(r606bf_4031b0(0x10), 0x12);
        assert_eq!(r606bf_4031b0(0x12), 0x10);
    }

    #[test]
    fn r606bf_487d30_free_sequence_matches_oracle() {
        let s = R606BF_487D30_SCRATCH;
        let nodes = [
            R606bfListNode {
                node: s[1],
                next: s[2],
                payload: s[4],
                flags: 1,
            },
            R606bfListNode {
                node: s[2],
                next: s[3],
                payload: s[5],
                flags: 0,
            },
            R606bfListNode {
                node: s[3],
                next: 0,
                payload: 0,
                flags: 1,
            },
        ];
        let seq = r606bf_487d30_free_sequence(s[0], s[1], &nodes);
        assert_eq!(seq, R606BF_487D30_ORACLE_FREES.to_vec());
        assert_eq!(seq.len(), 5);
        assert_eq!(seq[0], s[4]);
        assert_eq!(seq[4], s[0]);
        let empty = r606bf_487d30_free_sequence(s[0], 0, &[]);
        assert_eq!(empty, R606BF_487D30_ORACLE_EMPTY_FREES.to_vec());
        assert_eq!(R606BF_487D30_VTABLE_REFS, [0u32; 7]);
    }

    #[test]
    fn r606bf_487d30_live_dialog_objects_match_dump_code_oracle() {
        assert_eq!(R606BF_487D30_LIVE_OBJECTS, [0x006D70CC, 0x006D752C]);
        assert_eq!(R606BF_487D30_LIVE_COUNTS, [2, 3]);
        assert_eq!(R606BF_487D30_LIVE_HEADS, [0x0067E4EE0, 0x0067E5010]);
        assert_eq!(
            R606BF_487D30_LIVE_D8_DC_E0,
            [
                [0x00686B378, 0x00686B348, 0x0067E4D78],
                [0x00686B258, 0x00686B228, 0x0067E4CA0],
            ]
        );
        assert_eq!(R606BF_487D30_LIVE_TOP_NODES[0].len(), 2);
        assert_eq!(R606BF_487D30_LIVE_TOP_NODES[1].len(), 3);
        for (i, &top) in R606BF_487D30_LIVE_TOPS.iter().enumerate() {
            let (which, off) = if i < 2 { (0, i) } else { (1, i - 2) };
            assert_eq!(R606BF_487D30_LIVE_TOP_NODES[which][off], top);
        }
        assert_eq!(R606BF_487D30_LIVE_TOPS[0], R606BF_487D30_LIVE_HEADS[0]);
        assert_eq!(R606BF_487D30_LIVE_TOPS[2], R606BF_487D30_LIVE_HEADS[1]);

        let bounds = [0usize, 4, 8, 10, 12, 14];
        for k in 0..5 {
            let nodes = &R606BF_487D30_LIVE_CHILDREN[bounds[k]..bounds[k + 1]];
            assert_eq!(nodes[0].node, R606BF_487D30_LIVE_CHILD_HEADS[k]);
            let seq = r606bf_487d30_free_sequence(
                R606BF_487D30_LIVE_TOPS[k],
                R606BF_487D30_LIVE_CHILD_HEADS[k],
                nodes,
            );
            assert_eq!(seq, R606BF_487D30_LIVE_FREES[k].to_vec());
            assert_eq!(*seq.last().unwrap(), R606BF_487D30_LIVE_TOPS[k]);
        }
        assert_eq!(R606BF_487D30_LIVE_FREES[0].len(), 7);
        assert_eq!(R606BF_487D30_LIVE_FREES[1].len(), 7);
        assert_eq!(R606BF_487D30_LIVE_FREES[2].len(), 3);

        // Whole-object 487D70 dump-code run appends the +0xE0 free after the
        // five per-top-node 487D30 sequences (15 / 10 frees in the dialog).
        let mut obj0 = Vec::new();
        for k in 0..2 {
            obj0.extend_from_slice(R606BF_487D30_LIVE_FREES[k]);
        }
        obj0.push(R606BF_487D30_LIVE_D8_DC_E0[0][2]);
        assert_eq!(obj0.len(), 15);
        let mut obj1 = Vec::new();
        for k in 2..5 {
            obj1.extend_from_slice(R606BF_487D30_LIVE_FREES[k]);
        }
        obj1.push(R606BF_487D30_LIVE_D8_DC_E0[1][2]);
        assert_eq!(obj1.len(), 10);
    }

    #[test]
    fn r606bf_574a60_table_and_dump_buffers_match_oracle() {
        assert_eq!(R606BF_574A60_TABLE[0], 0x0000);
        assert_eq!(R606BF_574A60_TABLE[1], 0xC0C1);
        assert_eq!(R606BF_574A60_TABLE[255], 0x4040);
        assert_eq!(R606BF_574A60_ORACLE_EMPTY, 0xFBEA);
        assert_eq!(r606bf_574a60(&[], &R606BF_574A60_TABLE), 0xFBEA);
        for i in 0..7 {
            if i == 5 {
                assert_eq!(R606BF_574A60_ORACLE_RET[5], 0x0E17);
                assert_eq!(
                    r606bf_574a60(&R606BF_574A60_DIALOG_INPUT, &R606BF_574A60_TABLE),
                    R606BF_574A60_ORACLE_RET[5]
                );
                assert_eq!(
                    r606bf_574a60(&R606BF_574A60_DIALOG_INPUT[..1], &R606BF_574A60_TABLE),
                    R606BF_574A60_ORACLE_ONE_BYTE[5]
                );
            } else {
                assert_eq!(
                    r606bf_574a60(&R606BF_41C550_TABLE, &R606BF_574A60_TABLE),
                    R606BF_574A60_ORACLE_RET[i]
                );
                assert_eq!(
                    r606bf_574a60(&R606BF_41C550_TABLE[..1], &R606BF_574A60_TABLE),
                    R606BF_574A60_ORACLE_ONE_BYTE[i]
                );
            }
        }
        assert_eq!(
            R606BF_574A60_ORACLE_RET,
            [17013, 17013, 17013, 17013, 17013, 3607, 17013]
        );
    }

    #[test]
    fn r606bf_4c1850_guard_and_table_index_match_dump_oracle() {
        for i in 0..7 {
            assert_eq!(R606BF_4C1850_G_741D54[i], 0);
            assert!(r606bf_4c1850_arg(R606BF_4C1850_G_741D54[i], 0xFFFF_FFFF).is_none());
            assert_eq!(R606BF_4C1850_G_741CC4[i], 0xFFFF_FFFF);
            assert_eq!(R606BF_4C1850_G_741CD4_0[i], 0xFFFF_FFFF);
            assert_eq!(R606BF_4C1850_G_741CD0[i], 0);
            assert_eq!(R606BF_4C1850_G_741D50[i], 0xFFFF_FFFF);
        }
        assert_eq!(R606BF_4C1850_G_741D58, [0u32; 7]);
        assert_eq!(R606BF_4C1850_G_741D5C, [0u32; 7]);
        // C index -1 wraps to dword_741CCC (zero in all snapshots)
        assert_eq!(r606bf_4c1850_table_va(0xFFFF_FFFF), 0x741CCC);
        assert_eq!(R606BF_4C1850_G_741CCC, [0u32; 7]);
        assert_eq!(r606bf_4c1850_arg(1, R606BF_4C1850_G_741CCC[0]), Some(0));
        // forced guard=1, index0 -> table 0xFFFFFFFF >> 16 == 0xFFFF; the
        // dumped sub_46E9D0 sign-extends 0xFFFF to 0xFFFFFFFF as its EAX.
        assert_eq!(r606bf_4c1850_arg(1, 0xFFFF_FFFF), Some(0xFFFF));
        assert_eq!(R606BF_4C1850_FORCED_IDX0_RET, 0xFFFF_FFFF);
        assert_eq!(R606BF_4C1850_FORCED_REALIDX_ARG, 0);
        // guard==0 leaves EAX untouched; the function only zeroes three dwords
        assert_ne!(R606BF_4C1850_FORCED_IDX0_RET, 0xDEAD_BEEF);
    }

    #[test]
    fn r606bf_4e55e0_dump_gate_and_forced_real_chain() {
        assert_eq!(R606BF_4E55E0_G_8526B0, [0u32; 7]);
        assert_eq!(R606BF_4E55E0_G_8526B8, [0u32; 7]);
        assert_eq!(R606BF_4E55E0_G_852758, [0u32; 7]);
        assert_eq!(R606BF_4E55E0_G_8526BC, [0u32; 7]);
        assert_eq!(R606BF_4E55E0_G_852754, [0u32; 7]);
        assert_eq!(r606bf_4e55e0_write_va(0, 0), None);
        assert_eq!(r606bf_4e55e0_write_va(0x8526B0, 0), None);
        assert_eq!(r606bf_4e55e0_write_va(0x8526B8, 0), None);
        assert_eq!(r606bf_4e55e0_write_va(0x852758, 0), None);
        for i in 0..7 {
            if R606BF_4E55E0_G_5CD090[i] != 0 {
                assert_eq!(
                    r606bf_4e55e0_write_va(0x5CD090, R606BF_4E55E0_G_5CD090[i]),
                    Some(R606BF_4E55E0_G_5CD090[i] + 0x24)
                );
                assert_eq!(R606BF_4E55E0_HEAD_P24_BEFORE[i], 0x4A4B4B4B);
                assert_eq!(R606BF_4E55E0_HEAD_P24_AFTER, 1);
            }
        }
    }

    #[test]
    fn r606bf_50d6b0_oracle_cases_match_every_lighting_global() {
        assert_eq!(R606BF_50D6B0_G_7C3D34, [1u32; 7]);
        assert_eq!(R606BF_50D6B0_G_823C9C_BEFORE, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R606BF_50D6B0_C_5BA2FC[0], 0xBF15_495A);
        assert_eq!(R606BF_50D6B0_C_5BA300[0], 0x3F4F_1BBD);
        assert_eq!(R606BF_50D6B0_C_5BA304[0], 0x3D96_DFA9);
        assert_eq!(R606BF_50D6B0_G_5BCFCC_BEFORE[0], R606BF_50D6B0_C_5BA2FC[0]);
        assert_eq!(R606BF_50D6B0_G_5BCFD0_BEFORE[0], R606BF_50D6B0_C_5BA300[0]);
        assert_eq!(R606BF_50D6B0_G_5BCFD4_BEFORE[0], R606BF_50D6B0_C_5BA304[0]);
        assert_eq!(R606BF_50D6B0_ORACLE_DUMP.len(), 42);
        assert_eq!(R606BF_50D6B0_ORACLE_A1.len(), 42);
        for (k, &dump) in R606BF_50D6B0_ORACLE_DUMP.iter().enumerate() {
            let d = dump as usize;
            let a1 = R606BF_50D6B0_ORACLE_A1[k];
            // ambient words and old 5BD000/5BD004 for this dump
            // (pairfinal/gstatecheck/.../pause share C5BA2FC[] in 0..5 and 6)
            let amb = [
                R606BF_50D6B0_C_5BA2FC[d],
                R606BF_50D6B0_C_5BA300[d],
                R606BF_50D6B0_C_5BA304[d],
            ];
            let (ret, st) = r606bf_50d6b0(
                1,
                a1,
                amb,
                R606BF_50D6B0_G_5BD000_BEFORE[d],
                R606BF_50D6B0_G_5BD004_BEFORE[d],
                R606BF_50D6B0_G_5BCFFC_BEFORE[d],
            );
            assert_eq!(ret, R606BF_50D6B0_ORACLE_RET[k], "case {k}");
            assert_eq!(st.to_array(), R606BF_50D6B0_ORACLE_STATE[k], "case {k}");
        }
        // forced gate=0 oracle: dword_823C9C becomes 0, the a1-derived fields stay
        for i in 0..7 {
            assert_eq!(R606BF_50D6B0_ORACLE_GATE0_823C9C[i], 0);
            assert_eq!(R606BF_50D6B0_ORACLE_GATE0_RET[i], 45);
        }
        let (ret, st) = r606bf_50d6b0(
            0,
            0xBF15_495A,
            [
                R606BF_50D6B0_C_5BA2FC[0],
                R606BF_50D6B0_C_5BA300[0],
                R606BF_50D6B0_C_5BA304[0],
            ],
            R606BF_50D6B0_G_5BD000_BEFORE[0],
            R606BF_50D6B0_G_5BD004_BEFORE[0],
            R606BF_50D6B0_G_5BCFFC_BEFORE[0],
        );
        assert_eq!(ret, 45);
        assert_eq!(st.g_823c9c, 0);
        assert_eq!(st.g_823ca0, 7);
        assert_eq!(st.g_823ca8, 0x2D);
        assert_eq!(st.g_5bd000, 0xFF15_495A);
        assert_eq!(st.g_5bd004, 0xFF07_182D);
    }

    #[test]
    fn r606bf_53cfc0_signed_comparator_matches_dump_oracle() {
        assert_eq!(R606BF_53CFC0_MODE_8AF098, [0u32; 7]);
        assert_eq!(R606BF_53CFC0_MODE_8AF1B8, [0u32; 7]);
        assert_eq!(R606BF_53CFC0_MODE_8AF2D8, [0u32; 7]);
        assert_eq!(R606BF_53CFC0_ORACLE.len(), 56);
        for &(a, b, want) in R606BF_53CFC0_ORACLE.iter() {
            assert_eq!(r606bf_53cfc0(a as i32, b as i32), want);
        }
        assert_eq!(
            r606bf_53cfc0(0xBF15_495Au32 as i32, 0x3F4F_1BBDu32 as i32),
            1
        );
        assert_eq!(
            r606bf_53cfc0(0x3F4F_1BBDu32 as i32, 0xBF15_495Au32 as i32),
            -1
        );
        assert_eq!(r606bf_53cfc0(-1, 0), 1);
        assert_eq!(r606bf_53cfc0(0, -1), -1);
        assert_eq!(r606bf_53cfc0(123, 123), 0);
    }
}
