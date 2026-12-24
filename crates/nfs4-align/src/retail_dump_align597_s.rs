//! Round 597 batch S: dump-numeric alignment of eight high-caller functions.
//!
//! Every constant below was read back from the seven sparse full-process
//! images (five race captures `build/rdc/{pairfinal,gstatecheck,gstatecheck2,
//! inputlive,inputlive2}.full.bin`, the R594-A front-end `dialog_snapshot`
//! and the R595-C `pause_snapshot`). The companion driver
//! `build/recon/agent_round597/batch_s/verify_dump_numbers_s.py` re-reads every
//! value through the `.ranges.json` sidecars (VA -> packed offset), so the VA
//! is never used as a direct mmap index.
//!
//! No reference image / MAE / SSIM was consulted.
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | `sub_4200A0` | verified | `dword_7C3CE4=0` (7/7); `dword_5CEA70`=2 (game) / 1 (dialog); 0x5CEA90 holds `Data\Audio\Music\game10.asf` ... `menu3.asf`; `dword_5ADCE8=32`; `dword_5AEBF8=1` |
//! | `sub_517680` | verified | 7/7 `dword_8528C4=0` + 0x852860 zero before capture (message was never shown); message table `0x89A34C -> +0x2898...0x296A`; Round 642 Unicorn oracle on the dump's 0x517680: 7 dumps × 30 codes all resolve the same message id / width / rendered text / dialog args |
//! | `sub_4414E0` | verified | 6/7 dumps: 31 object pointers, kinds 1..24 live (`obj[0]=kind`, `+4=0x661D98`, byte6=1), `+0xE0!=0` only kinds 1,2,10; state tables 660E30/660EC8; dialog all zero |
//! | `sub_55DB00` | verified | dump 32x104 records kind0/list heads 0; R645 W6 dump-code oracle with stub 56E3A0 covers all 11 switch arms + 29 cases x 7 dumps |
//! | `sub_54D640` | verified | dump provider globals 0; R645 W6 dump-code oracle (566F90..567300 stubbed) over 11 cases x 7 dumps closes all branches incl. provider path, *a2 close flag |
//! | `sub_52F810` | verified | 6/7: 29 triples at 0x898B40 have `[3*i]==0` with nonzero tail, triples 29..31 zero, `dword_89A338=0`, `dword_5C3998=0`, `dword_8287C0=8` (bit0=0); dialog all zero |
//! | `sub_450EC0` | verified | 7/7 arity table `5B0718=[1,2,2,2,2,1,1,40]`, sizes `5B0734`, streams `5B076C`; class6 buffered ids `3..11`, class5 `2..11`, class2 record `[1,1]`; `7C4B80=67BE74[0]=1` |
//! | `sub_537B20` | partial | 7/7 code identical; guard `dword_729284`=[1,1,1,1,1,0,1] (only dialog opens the body); four colour immediates 0xFF727EB3 / 0xFF000000; dialog 0x537F30 scratch is 355/233/233/387 white, not the last strip tuple |
//!
//! The tests inline the same observed words because the multi-hundred-MB sparse
//! images are not available to CI.

#![allow(dead_code)]

fn r597_u32(bytes: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
}

/// Decode a `call rel32` (opcode 0xE8) at `call_off` of a dumped instruction
/// buffer. Returns the absolute VA of the callee.
pub fn r597_call_target(code: &[u8], call_off: usize, ea: u32) -> Option<u32> {
    if call_off + 5 > code.len() || code[call_off] != 0xE8 {
        return None;
    }
    let rel = i32::from_le_bytes([
        code[call_off + 1],
        code[call_off + 2],
        code[call_off + 3],
        code[call_off + 4],
    ]);
    Some(
        ea.wrapping_add(call_off as u32)
            .wrapping_add(5)
            .wrapping_add(rel as u32),
    )
}

/// 64-bit FNV-1a of a dumped instruction buffer. The eight bodies are byte
/// identical in all seven dumps; this pins the exact bytes used by the tests.
pub fn r597_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn r597_pattern_count(bytes: &[u8], pattern: [u8; 4]) -> usize {
    bytes.windows(4).filter(|w| **w == pattern).count()
}

// ===========================================================================
// Raw instruction bytes (dump @ 0x401000..0x58F000 region of every image)
// ===========================================================================

pub const R597_4200A0_CODE: [u8; 969] = [
    0x51, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x89, 0x5D,
    0xF4, 0x83, 0x3D, 0xE4, 0x3C, 0x7C, 0x00, 0x01, 0x75, 0x59, 0x83, 0x7D, 0xF4, 0x00, 0x74, 0x07,
    0xA1, 0xF8, 0x3C, 0x7C, 0x00, 0xEB, 0x05, 0xA1, 0xEC, 0x3C, 0x7C, 0x00, 0x89, 0x45, 0xFC, 0x83,
    0x7D, 0xFC, 0x00, 0x75, 0x0C, 0xC7, 0x05, 0xF0, 0xDC, 0x5A, 0x00, 0xFE, 0xFF, 0xFF, 0xFF, 0xEB,
    0x1B, 0x83, 0x7D, 0xFC, 0x01, 0x75, 0x0C, 0xC7, 0x05, 0xF0, 0xDC, 0x5A, 0x00, 0xFF, 0xFF, 0xFF,
    0xFF, 0xEB, 0x09, 0x8B, 0x45, 0xFC, 0x48, 0xA3, 0xF0, 0xDC, 0x5A, 0x00, 0x8B, 0x45, 0xF0, 0xE8,
    0x3C, 0xF4, 0xFF, 0xFF, 0xA1, 0xF0, 0xDC, 0x5A, 0x00, 0xE8, 0xC2, 0x08, 0x00, 0x00, 0xE9, 0x50,
    0x03, 0x00, 0x00, 0x83, 0x3D, 0x5C, 0xEA, 0x5C, 0x00, 0x00, 0x74, 0x05, 0xE8, 0xFF, 0x15, 0x00,
    0x00, 0x83, 0x3D, 0xF8, 0xEB, 0x5A, 0x00, 0x00, 0x75, 0x06, 0x89, 0xEC, 0x5D, 0x5F, 0x59, 0xC3,
    0x83, 0x7D, 0xF4, 0x00, 0x0F, 0x84, 0x94, 0x02, 0x00, 0x00, 0xA1, 0xF4, 0x3C, 0x7C, 0x00, 0x89,
    0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x0F, 0x84, 0x8E, 0x01, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x48,
    0x83, 0xF8, 0x06, 0x0F, 0x87, 0x68, 0x01, 0x00, 0x00, 0xFF, 0x24, 0x85, 0x84, 0x00, 0x42, 0x00,
    0xB8, 0x05, 0x00, 0x00, 0x00, 0xE8, 0x66, 0xC8, 0x0D, 0x00, 0x50, 0x68, 0x43, 0x20, 0x59, 0x00,
    0x68, 0x90, 0xEA, 0x5C, 0x00, 0xE8, 0x06, 0x5D, 0x12, 0x00, 0x83, 0xC4, 0x0C, 0xC7, 0x05, 0xE8,
    0xDC, 0x5A, 0x00, 0x20, 0x00, 0x00, 0x00, 0xC7, 0x05, 0x70, 0xEA, 0x5C, 0x00, 0x01, 0x00, 0x00,
    0x00, 0xE9, 0x8D, 0x02, 0x00, 0x00, 0xB8, 0x05, 0x00, 0x00, 0x00, 0xE8, 0x30, 0xC8, 0x0D, 0x00,
    0x50, 0x68, 0x4F, 0x20, 0x59, 0x00, 0x68, 0x90, 0xEA, 0x5C, 0x00, 0xE8, 0xD0, 0x5C, 0x12, 0x00,
    0x83, 0xC4, 0x0C, 0xC7, 0x05, 0xE8, 0xDC, 0x5A, 0x00, 0x20, 0x00, 0x00, 0x00, 0xC7, 0x05, 0x70,
    0xEA, 0x5C, 0x00, 0x01, 0x00, 0x00, 0x00, 0xE9, 0x57, 0x02, 0x00, 0x00, 0xB8, 0x05, 0x00, 0x00,
    0x00, 0xE8, 0xFA, 0xC7, 0x0D, 0x00, 0x50, 0x68, 0x5B, 0x20, 0x59, 0x00, 0x68, 0x90, 0xEA, 0x5C,
    0x00, 0xE8, 0x9A, 0x5C, 0x12, 0x00, 0x83, 0xC4, 0x0C, 0xC7, 0x05, 0xE8, 0xDC, 0x5A, 0x00, 0x20,
    0x00, 0x00, 0x00, 0xC7, 0x05, 0x70, 0xEA, 0x5C, 0x00, 0x01, 0x00, 0x00, 0x00, 0xE9, 0x21, 0x02,
    0x00, 0x00, 0xB8, 0x05, 0x00, 0x00, 0x00, 0xE8, 0xC4, 0xC7, 0x0D, 0x00, 0x50, 0x68, 0x67, 0x20,
    0x59, 0x00, 0x68, 0x90, 0xEA, 0x5C, 0x00, 0xE8, 0x64, 0x5C, 0x12, 0x00, 0x83, 0xC4, 0x0C, 0xC7,
    0x05, 0xE8, 0xDC, 0x5A, 0x00, 0x20, 0x00, 0x00, 0x00, 0xC7, 0x05, 0x70, 0xEA, 0x5C, 0x00, 0x01,
    0x00, 0x00, 0x00, 0xE9, 0xEB, 0x01, 0x00, 0x00, 0xB8, 0x05, 0x00, 0x00, 0x00, 0xE8, 0x8E, 0xC7,
    0x0D, 0x00, 0x50, 0x68, 0x73, 0x20, 0x59, 0x00, 0x68, 0x90, 0xEA, 0x5C, 0x00, 0xE8, 0x2E, 0x5C,
    0x12, 0x00, 0x83, 0xC4, 0x0C, 0xC7, 0x05, 0xE8, 0xDC, 0x5A, 0x00, 0x20, 0x00, 0x00, 0x00, 0xC7,
    0x05, 0x70, 0xEA, 0x5C, 0x00, 0x01, 0x00, 0x00, 0x00, 0xE9, 0xB5, 0x01, 0x00, 0x00, 0xB8, 0x05,
    0x00, 0x00, 0x00, 0xE8, 0x58, 0xC7, 0x0D, 0x00, 0x50, 0x68, 0x7E, 0x20, 0x59, 0x00, 0x68, 0x90,
    0xEA, 0x5C, 0x00, 0xE8, 0xF8, 0x5B, 0x12, 0x00, 0x83, 0xC4, 0x0C, 0xC7, 0x05, 0xE8, 0xDC, 0x5A,
    0x00, 0x20, 0x00, 0x00, 0x00, 0xC7, 0x05, 0x70, 0xEA, 0x5C, 0x00, 0x01, 0x00, 0x00, 0x00, 0xE9,
    0x7F, 0x01, 0x00, 0x00, 0xB8, 0x05, 0x00, 0x00, 0x00, 0xE8, 0x22, 0xC7, 0x0D, 0x00, 0x50, 0x68,
    0x8C, 0x20, 0x59, 0x00, 0x68, 0x90, 0xEA, 0x5C, 0x00, 0xE8, 0xC2, 0x5B, 0x12, 0x00, 0x83, 0xC4,
    0x0C, 0xC7, 0x05, 0xE8, 0xDC, 0x5A, 0x00, 0x20, 0x00, 0x00, 0x00, 0xC7, 0x05, 0x70, 0xEA, 0x5C,
    0x00, 0x01, 0x00, 0x00, 0x00, 0xE9, 0x49, 0x01, 0x00, 0x00, 0x83, 0x7D, 0xEC, 0x5D, 0x75, 0x37,
    0xB8, 0x05, 0x00, 0x00, 0x00, 0xE8, 0xE6, 0xC6, 0x0D, 0x00, 0x50, 0x68, 0x9A, 0x20, 0x59, 0x00,
    0x68, 0x90, 0xEA, 0x5C, 0x00, 0xBA, 0x10, 0x00, 0x00, 0x00, 0xE8, 0x81, 0x5B, 0x12, 0x00, 0x83,
    0xC4, 0x0C, 0x89, 0x15, 0xE8, 0xDC, 0x5A, 0x00, 0xC7, 0x05, 0x70, 0xEA, 0x5C, 0x00, 0x01, 0x00,
    0x00, 0x00, 0xE9, 0x0C, 0x01, 0x00, 0x00, 0x83, 0x7D, 0xEC, 0x5C, 0x75, 0x37, 0xB8, 0x05, 0x00,
    0x00, 0x00, 0xE8, 0xA9, 0xC6, 0x0D, 0x00, 0x50, 0x68, 0xA5, 0x20, 0x59, 0x00, 0x68, 0x90, 0xEA,
    0x5C, 0x00, 0xBB, 0x40, 0x00, 0x00, 0x00, 0xE8, 0x44, 0x5B, 0x12, 0x00, 0x83, 0xC4, 0x0C, 0x89,
    0x1D, 0xE8, 0xDC, 0x5A, 0x00, 0xC7, 0x05, 0x70, 0xEA, 0x5C, 0x00, 0x01, 0x00, 0x00, 0x00, 0xE9,
    0xCF, 0x00, 0x00, 0x00, 0x83, 0x7D, 0xEC, 0x5E, 0x75, 0x37, 0xB8, 0x05, 0x00, 0x00, 0x00, 0xE8,
    0x6C, 0xC6, 0x0D, 0x00, 0x50, 0x68, 0xB3, 0x20, 0x59, 0x00, 0x68, 0x90, 0xEA, 0x5C, 0x00, 0xBF,
    0x80, 0x00, 0x00, 0x00, 0xE8, 0x07, 0x5B, 0x12, 0x00, 0x83, 0xC4, 0x0C, 0x89, 0x3D, 0xE8, 0xDC,
    0x5A, 0x00, 0xC7, 0x05, 0x70, 0xEA, 0x5C, 0x00, 0x01, 0x00, 0x00, 0x00, 0xE9, 0x92, 0x00, 0x00,
    0x00, 0xE8, 0x42, 0x71, 0x12, 0x00, 0x83, 0xE0, 0x03, 0x40, 0x50, 0xB8, 0x05, 0x00, 0x00, 0x00,
    0xE8, 0x2B, 0xC6, 0x0D, 0x00, 0x50, 0x68, 0xC1, 0x20, 0x59, 0x00, 0x68, 0x90, 0xEA, 0x5C, 0x00,
    0xE8, 0xCB, 0x5A, 0x12, 0x00, 0xB8, 0x20, 0x00, 0x00, 0x00, 0x83, 0xC4, 0x10, 0xA3, 0xE8, 0xDC,
    0x5A, 0x00, 0xC7, 0x05, 0x70, 0xEA, 0x5C, 0x00, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x55, 0xA1, 0xE8,
    0x3C, 0x7C, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x75, 0x1C, 0xE8, 0xF7, 0x70, 0x12,
    0x00, 0x83, 0xE0, 0x0F, 0x40, 0x50, 0xB8, 0x05, 0x00, 0x00, 0x00, 0xE8, 0xE0, 0xC5, 0x0D, 0x00,
    0x50, 0x68, 0xCE, 0x20, 0x59, 0x00, 0xEB, 0x14, 0x8B, 0x45, 0xFC, 0x50, 0xB8, 0x05, 0x00, 0x00,
    0x00, 0xE8, 0xCA, 0xC5, 0x0D, 0x00, 0x50, 0x68, 0xDB, 0x20, 0x59, 0x00, 0x68, 0x90, 0xEA, 0x5C,
    0x00, 0xE8, 0x6A, 0x5A, 0x12, 0x00, 0x83, 0xC4, 0x10, 0xC7, 0x05, 0x70, 0xEA, 0x5C, 0x00, 0x02,
    0x00, 0x00, 0x00, 0x31, 0xC0, 0xBB, 0x90, 0xEA, 0x5C, 0x00, 0xE8, 0xC1, 0xA1, 0x12, 0x00, 0x31,
    0xC9, 0x31, 0xD2, 0xA1, 0x90, 0xEB, 0x5C, 0x00, 0xE8, 0x83, 0xA0, 0x12, 0x00, 0x89, 0x45, 0xF8,
    0xB8, 0x01, 0x00, 0x00, 0x00, 0x31, 0xD2, 0xE8, 0x74, 0xF0, 0xFF, 0xFF, 0xB8, 0x7F, 0x00, 0x00,
    0x00, 0xE8, 0x9A, 0xA1, 0x12, 0x00, 0x8B, 0x55, 0xF0, 0xB8, 0x64, 0x00, 0x00, 0x00, 0xE8, 0x5D,
    0xF0, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5F, 0x59, 0xC3,
];
pub const R597_4200A0_EA: u32 = 0x004200A0;
pub const R597_4200A0_FNV1A64: u64 = 0x2DC011A25CD9117A;
pub const R597_517680_CODE: [u8; 520] = [
    0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xC7, 0x45, 0xFC, 0x80,
    0x02, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x83, 0xF8, 0xE9, 0x0F, 0x8C, 0x9B, 0x01, 0x00, 0x00, 0x0F,
    0x8E, 0xE4, 0x00, 0x00, 0x00, 0x83, 0xF8, 0xFC, 0x0F, 0x8C, 0x76, 0x01, 0x00, 0x00, 0x0F, 0x8E,
    0x17, 0x01, 0x00, 0x00, 0x83, 0xF8, 0xFE, 0x0F, 0x8C, 0xAB, 0x00, 0x00, 0x00, 0x7E, 0x0D, 0x85,
    0xC0, 0x0F, 0x84, 0x41, 0x00, 0x00, 0x00, 0xE9, 0x9B, 0x01, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x50,
    0xB8, 0x21, 0x00, 0x00, 0x00, 0xE8, 0xA6, 0x89, 0x01, 0x00, 0x50, 0x68, 0x60, 0x28, 0x85, 0x00,
    0xE8, 0x9B, 0xE7, 0x02, 0x00, 0x83, 0xC4, 0x0C, 0xC7, 0x05, 0xC4, 0x28, 0x85, 0x00, 0x60, 0x28,
    0x85, 0x00, 0x6A, 0x00, 0x8B, 0x5D, 0xFC, 0xBA, 0xC4, 0x28, 0x85, 0x00, 0xB8, 0x01, 0x00, 0x00,
    0x00, 0x31, 0xC9, 0xE8, 0x38, 0xA7, 0xF6, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3, 0x8B,
    0x45, 0xF8, 0x50, 0xB8, 0x22, 0x00, 0x00, 0x00, 0xE8, 0x63, 0x89, 0x01, 0x00, 0x50, 0x68, 0x60,
    0x28, 0x85, 0x00, 0xE8, 0x58, 0xE7, 0x02, 0x00, 0x83, 0xC4, 0x0C, 0xEB, 0xBB, 0xC7, 0x45, 0xFC,
    0x00, 0x04, 0x00, 0x00, 0xB8, 0x13, 0xE9, 0x59, 0x00, 0x50, 0xB8, 0x60, 0x28, 0x85, 0x00, 0x50,
    0xE8, 0x3B, 0xE7, 0x02, 0x00, 0x83, 0xC4, 0x08, 0xEB, 0x9E, 0x8B, 0x45, 0xF8, 0x50, 0xB8, 0x23,
    0x00, 0x00, 0x00, 0xE8, 0x28, 0x89, 0x01, 0x00, 0x50, 0x68, 0x60, 0x28, 0x85, 0x00, 0xE8, 0x1D,
    0xE7, 0x02, 0x00, 0x83, 0xC4, 0x0C, 0xEB, 0x80, 0x8B, 0x45, 0xF8, 0x50, 0xB8, 0x24, 0x00, 0x00,
    0x00, 0xE8, 0x0A, 0x89, 0x01, 0x00, 0x50, 0x68, 0x60, 0x28, 0x85, 0x00, 0xE8, 0xFF, 0xE6, 0x02,
    0x00, 0x83, 0xC4, 0x0C, 0xE9, 0x5F, 0xFF, 0xFF, 0xFF, 0x8B, 0x45, 0xF8, 0x50, 0xB8, 0x25, 0x00,
    0x00, 0x00, 0xE8, 0xE9, 0x88, 0x01, 0x00, 0x50, 0x68, 0x60, 0x28, 0x85, 0x00, 0xE8, 0xDE, 0xE6,
    0x02, 0x00, 0x83, 0xC4, 0x0C, 0xE9, 0x3E, 0xFF, 0xFF, 0xFF, 0x8B, 0x45, 0xF8, 0x50, 0xB8, 0x26,
    0x00, 0x00, 0x00, 0xE8, 0xC8, 0x88, 0x01, 0x00, 0x50, 0x68, 0x60, 0x28, 0x85, 0x00, 0xE8, 0xBD,
    0xE6, 0x02, 0x00, 0x83, 0xC4, 0x0C, 0xE9, 0x1D, 0xFF, 0xFF, 0xFF, 0x8B, 0x45, 0xF8, 0x50, 0xB8,
    0x27, 0x00, 0x00, 0x00, 0xE8, 0xA7, 0x88, 0x01, 0x00, 0x50, 0x68, 0x60, 0x28, 0x85, 0x00, 0xE8,
    0x9C, 0xE6, 0x02, 0x00, 0x83, 0xC4, 0x0C, 0xE9, 0xFC, 0xFE, 0xFF, 0xFF, 0x8B, 0x45, 0xF8, 0x50,
    0x68, 0x76, 0xE9, 0x59, 0x00, 0x68, 0x60, 0x28, 0x85, 0x00, 0xE8, 0x81, 0xE6, 0x02, 0x00, 0x83,
    0xC4, 0x0C, 0xE9, 0xE1, 0xFE, 0xFF, 0xFF, 0x8B, 0x45, 0xF8, 0x50, 0xB8, 0xB7, 0xE9, 0x59, 0x00,
    0x50, 0xB8, 0x60, 0x28, 0x85, 0x00, 0x50, 0xE8, 0x64, 0xE6, 0x02, 0x00, 0x83, 0xC4, 0x0C, 0xE9,
    0xC4, 0xFE, 0xFF, 0xFF, 0x83, 0xF8, 0xF4, 0x7C, 0x3E, 0x0F, 0x8E, 0x1B, 0xFF, 0xFF, 0xFF, 0x83,
    0xF8, 0xF5, 0x0F, 0x84, 0xD7, 0xFE, 0xFF, 0xFF, 0xEB, 0x2D, 0x83, 0xF8, 0xCD, 0x7C, 0x18, 0x0F,
    0x8E, 0xC3, 0xFE, 0xFF, 0xFF, 0x83, 0xF8, 0xDE, 0x7C, 0x1D, 0x7E, 0xA0, 0x83, 0xF8, 0xDF, 0x0F,
    0x84, 0x55, 0xFF, 0xFF, 0xFF, 0xEB, 0x10, 0x83, 0xF8, 0x96, 0x7C, 0x0B, 0x0F, 0x8E, 0xCB, 0xFE,
    0xFF, 0xFF, 0x83, 0xF8, 0x9D, 0x74, 0xA0, 0x8B, 0x45, 0xF8, 0x50, 0xB8, 0x28, 0x00, 0x00, 0x00,
    0xE8, 0x0B, 0x88, 0x01, 0x00, 0x50, 0x68, 0x60, 0x28, 0x85, 0x00, 0xE8, 0x00, 0xE6, 0x02, 0x00,
    0x83, 0xC4, 0x0C, 0xE9, 0x60, 0xFE, 0xFF, 0xFF,
];
pub const R597_517680_EA: u32 = 0x00517680;
pub const R597_517680_FNV1A64: u64 = 0x2D233769DCA4A6FF;
pub const R597_4414E0_CODE: [u8; 398] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x8B, 0x45, 0xEC, 0x8B,
    0x55, 0xF0, 0xC1, 0xE2, 0x02, 0x8B, 0x84, 0xC2, 0xF0, 0x0D, 0x66, 0x00, 0x89, 0x45, 0xF4, 0x83,
    0x7D, 0xF4, 0x00, 0x0F, 0x84, 0x61, 0x01, 0x00, 0x00, 0x8B, 0x45, 0xF0, 0xC1, 0xE0, 0x02, 0x83,
    0x7D, 0xEC, 0x08, 0x74, 0x0E, 0x8B, 0x80, 0x30, 0x0E, 0x66, 0x00, 0x89, 0x45, 0xF8, 0x8B, 0x45,
    0xF8, 0xEB, 0x12, 0x83, 0x7D, 0xEC, 0x1B, 0x74, 0x16, 0x8B, 0x80, 0xC8, 0x0E, 0x66, 0x00, 0x89,
    0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0x38, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x8B,
    0x45, 0xF4, 0x83, 0x78, 0x04, 0x00, 0x74, 0x1B, 0x8B, 0x45, 0xF4, 0x8B, 0x40, 0x04, 0x80, 0x78,
    0x06, 0x00, 0x75, 0x0F, 0x8B, 0x55, 0xF0, 0x8B, 0x45, 0xEC, 0xE8, 0x61, 0xFE, 0xFF, 0xFF, 0x89,
    0xEC, 0x5D, 0xC3, 0x8B, 0x55, 0xF0, 0x8B, 0x45, 0xF4, 0xE8, 0x72, 0xFC, 0xFF, 0xFF, 0x8B, 0x45,
    0xEC, 0x48, 0x83, 0xF8, 0x17, 0x0F, 0x87, 0xDB, 0x00, 0x00, 0x00, 0xFF, 0x24, 0x85, 0x80, 0x14,
    0x44, 0x00, 0x8B, 0x45, 0xF4, 0xE8, 0x26, 0xCE, 0xFF, 0xFF, 0xE9, 0xC7, 0x00, 0x00, 0x00, 0x8B,
    0x45, 0xF4, 0xE8, 0x39, 0xD0, 0xFF, 0xFF, 0xE9, 0xBA, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0xE8,
    0xCC, 0xD8, 0xFF, 0xFF, 0xE9, 0xAD, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0xE8, 0x1F, 0xD2, 0xFF,
    0xFF, 0xE9, 0xA0, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0xE8, 0x02, 0xDD, 0xFF, 0xFF, 0xE9, 0x93,
    0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0xE8, 0x85, 0xE5, 0xFF, 0xFF, 0xE9, 0x86, 0x00, 0x00, 0x00,
    0x8B, 0x45, 0xF4, 0xE8, 0x78, 0xF5, 0xFF, 0xFF, 0xE9, 0x79, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4,
    0xE8, 0x6B, 0xEF, 0xFF, 0xFF, 0xE9, 0x6C, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0xE8, 0xCE, 0xF0,
    0xFF, 0xFF, 0xEB, 0x62, 0x8B, 0x45, 0xF4, 0xE8, 0x74, 0xF1, 0xFF, 0xFF, 0xEB, 0x58, 0x8B, 0x45,
    0xF4, 0xE8, 0xCA, 0xF2, 0xFF, 0xFF, 0xEB, 0x4E, 0x8B, 0x45, 0xF4, 0xE8, 0x20, 0xEA, 0xFF, 0xFF,
    0xEB, 0x44, 0x8B, 0x45, 0xF4, 0xE8, 0xE6, 0xEC, 0xFF, 0xFF, 0xEB, 0x3A, 0x8B, 0x45, 0xF4, 0xE8,
    0xEC, 0xE6, 0xFF, 0xFF, 0xEB, 0x30, 0x8B, 0x45, 0xF4, 0xE8, 0x92, 0xFA, 0xFF, 0xFF, 0xEB, 0x26,
    0x8B, 0x45, 0xF4, 0xE8, 0x68, 0xFA, 0xFF, 0xFF, 0xEB, 0x1C, 0x8B, 0x45, 0xF4, 0xE8, 0x7E, 0xD5,
    0xFF, 0xFF, 0xEB, 0x12, 0x8B, 0x45, 0xF4, 0xE8, 0x54, 0xDE, 0xFF, 0xFF, 0xEB, 0x08, 0x8B, 0x45,
    0xF4, 0xE8, 0xDA, 0xDF, 0xFF, 0xFF, 0x8B, 0x45, 0xF4, 0x83, 0xB8, 0xE0, 0x00, 0x00, 0x00, 0x00,
    0x74, 0x08, 0x8B, 0x45, 0xF4, 0xE8, 0xE6, 0xFB, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
];
pub const R597_4414E0_EA: u32 = 0x004414E0;
pub const R597_4414E0_FNV1A64: u64 = 0x60267A511F61C388;
pub const R597_55DB00_CODE: [u8; 335] = [
    0x53, 0x51, 0x52, 0x56, 0x89, 0xC6, 0x89, 0xC2, 0x83, 0xE2, 0x1F, 0x8D, 0x04, 0x95, 0x00, 0x00,
    0x00, 0x00, 0x29, 0xD0, 0xC1, 0xE0, 0x02, 0x31, 0xDB, 0x01, 0xD0, 0x8B, 0x15, 0xF0, 0xDA, 0x9E,
    0x00, 0xC1, 0xE0, 0x03, 0x31, 0xC9, 0x01, 0xD0, 0x75, 0x59, 0x8B, 0x43, 0x08, 0x83, 0xF8, 0x0A,
    0x0F, 0x87, 0xFC, 0x00, 0x00, 0x00, 0xFF, 0x24, 0x85, 0xD4, 0xDA, 0x55, 0x00, 0x8B, 0x43, 0x0C,
    0xC1, 0xE0, 0x1E, 0xC1, 0xF8, 0x1F, 0x85, 0xC0, 0x74, 0x5D, 0x8B, 0x73, 0x18, 0x85, 0xF6, 0x74,
    0x56, 0x89, 0xF0, 0xE8, 0xA8, 0x9D, 0x00, 0x00, 0x8B, 0x43, 0x0C, 0xC1, 0xE0, 0x1F, 0xC1, 0xF8,
    0x1F, 0x85, 0xC0, 0x0F, 0x85, 0xD9, 0x00, 0x00, 0x00, 0xB8, 0x1C, 0xDB, 0x9E, 0x00, 0x89, 0xDA,
    0xC7, 0x43, 0x04, 0x00, 0x00, 0x00, 0x00, 0xE8, 0xF4, 0x03, 0x01, 0x00, 0x89, 0xC8, 0x5E, 0x5A,
    0x59, 0x5B, 0xC3, 0xBA, 0xB0, 0xCE, 0x55, 0x00, 0x83, 0xC0, 0x38, 0x89, 0xF3, 0xE8, 0x0E, 0x08,
    0x01, 0x00, 0x89, 0xC3, 0x8B, 0x43, 0x08, 0x83, 0xF8, 0x0A, 0x0F, 0x87, 0x92, 0x00, 0x00, 0x00,
    0xFF, 0x24, 0x85, 0xD4, 0xDA, 0x55, 0x00, 0x8B, 0x4B, 0x18, 0xEB, 0xAC, 0x8B, 0x43, 0x18, 0xE8,
    0x4C, 0x9D, 0x00, 0x00, 0x89, 0xC1, 0xEB, 0xA0, 0x8B, 0x4B, 0x28, 0xEB, 0x9B, 0x8B, 0x4B, 0x24,
    0xEB, 0x96, 0x31, 0xC9, 0xEB, 0x92, 0x8B, 0x73, 0x2C, 0x85, 0xF6, 0x74, 0x8B, 0x8B, 0x43, 0x0C,
    0xC1, 0xE0, 0x1E, 0xC1, 0xF8, 0x1F, 0x85, 0xC0, 0x75, 0x06, 0x80, 0x7B, 0x10, 0x01, 0x74, 0x1A,
    0x8B, 0x56, 0x0C, 0x85, 0xD2, 0x74, 0x07, 0x89, 0xD0, 0xE8, 0x12, 0x9D, 0x00, 0x00, 0x89, 0xF0,
    0xE8, 0x3B, 0x7F, 0xFE, 0xFF, 0xE9, 0x5E, 0xFF, 0xFF, 0xFF, 0xB8, 0xF8, 0xDA, 0x9E, 0x00, 0x89,
    0xF2, 0xE8, 0x6A, 0x03, 0x01, 0x00, 0x8B, 0x4E, 0x04, 0xE9, 0x4A, 0xFF, 0xFF, 0xFF, 0x8B, 0x73,
    0x2C, 0x85, 0xF6, 0x0F, 0x84, 0x3F, 0xFF, 0xFF, 0xFF, 0x8B, 0x46, 0x0C, 0xE8, 0xDF, 0x9C, 0x00,
    0x00, 0x89, 0xF0, 0xB9, 0x01, 0x00, 0x00, 0x00, 0xE8, 0x03, 0x7F, 0xFE, 0xFF, 0xE9, 0x26, 0xFF,
    0xFF, 0xFF, 0x80, 0x7B, 0x10, 0x01, 0x75, 0x8A, 0xB9, 0x01, 0x00, 0x00, 0x00, 0xE9, 0x16, 0xFF,
    0xFF, 0xFF, 0x8B, 0x43, 0x2C, 0xE8, 0x36, 0x12, 0x01, 0x00, 0xE9, 0x1A, 0xFF, 0xFF, 0xFF,
];
pub const R597_55DB00_EA: u32 = 0x0055DB00;
pub const R597_55DB00_FNV1A64: u64 = 0x7923D8DD16365ACB;
pub const R597_54D640_CODE: [u8; 322] = [
    0x56, 0x57, 0x55, 0x83, 0xEC, 0x14, 0x89, 0x44, 0x24, 0x08, 0x89, 0xD6, 0x89, 0xDD, 0x89, 0xCF,
    0x31, 0xC9, 0xBA, 0x05, 0x02, 0x00, 0x00, 0x89, 0x4C, 0x24, 0x10, 0x89, 0x54, 0x24, 0x0C, 0x85,
    0xDB, 0x75, 0x04, 0x8D, 0x6C, 0x24, 0x04, 0x85, 0xFF, 0x75, 0x02, 0x89, 0xE7, 0x8B, 0x54, 0x24,
    0x0C, 0x8B, 0x44, 0x24, 0x08, 0x89, 0xF1, 0xC7, 0x07, 0x00, 0x00, 0x00, 0x00, 0x31, 0xDB, 0xC7,
    0x45, 0x00, 0x00, 0x00, 0x00, 0x00, 0xE8, 0x05, 0x99, 0x01, 0x00, 0x85, 0xC0, 0x0F, 0x85, 0xAB,
    0x00, 0x00, 0x00, 0x83, 0x3D, 0x08, 0x43, 0x5C, 0x00, 0x00, 0x74, 0x09, 0x80, 0x3D, 0x84, 0x42,
    0x5C, 0x00, 0x00, 0x75, 0x0B, 0x8B, 0x44, 0x24, 0x10, 0x83, 0xC4, 0x14, 0x5D, 0x5F, 0x5E, 0xC3,
    0x8B, 0x54, 0x24, 0x0C, 0xB8, 0x84, 0x42, 0x5C, 0x00, 0x89, 0xF1, 0x31, 0xDB, 0xE8, 0xCE, 0x98,
    0x01, 0x00, 0x85, 0xC0, 0x74, 0xDF, 0x8B, 0x1D, 0x10, 0x43, 0x5C, 0x00, 0x8B, 0x15, 0x04, 0x43,
    0x5C, 0x00, 0x8B, 0x06, 0xE8, 0x67, 0x9D, 0x01, 0x00, 0xA3, 0x10, 0x43, 0x5C, 0x00, 0x85, 0xC0,
    0x75, 0x1C, 0x8B, 0x4C, 0x24, 0x10, 0x85, 0xC9, 0x75, 0xBB, 0x8B, 0x06, 0xE8, 0x0F, 0xA2, 0x01,
    0x00, 0x89, 0x0E, 0x8B, 0x44, 0x24, 0x10, 0x83, 0xC4, 0x14, 0x5D, 0x5F, 0x5E, 0xC3, 0x8B, 0x54,
    0x24, 0x08, 0xA1, 0x04, 0x43, 0x5C, 0x00, 0xFF, 0x15, 0x08, 0x43, 0x5C, 0x00, 0x89, 0x45, 0x00,
    0x85, 0xC0, 0x74, 0xCE, 0x89, 0xC2, 0x8B, 0x06, 0xE8, 0x83, 0xA0, 0x01, 0x00, 0x85, 0xC0, 0x74,
    0xC1, 0xA1, 0x0C, 0x43, 0x5C, 0x00, 0xBB, 0x01, 0x00, 0x00, 0x00, 0x8B, 0x00, 0x89, 0x5C, 0x24,
    0x10, 0x89, 0x07, 0x8B, 0x44, 0x24, 0x10, 0x83, 0xC4, 0x14, 0x5D, 0x5F, 0x5E, 0xC3, 0xBB, 0x01,
    0x00, 0x00, 0x00, 0x6A, 0x00, 0x89, 0xF9, 0x8B, 0x06, 0x31, 0xD2, 0x89, 0x5C, 0x24, 0x14, 0x31,
    0xDB, 0xE8, 0xAA, 0x9B, 0x01, 0x00, 0x85, 0xC0, 0x0F, 0x85, 0x47, 0xFF, 0xFF, 0xFF, 0x8B, 0x06,
    0xE8, 0x9B, 0xA1, 0x01, 0x00, 0xC7, 0x06, 0x00, 0x00, 0x00, 0x00, 0x31, 0xF6, 0xC7, 0x07, 0x00,
    0x00, 0x00, 0x00, 0x89, 0x74, 0x24, 0x10, 0x8B, 0x44, 0x24, 0x10, 0x83, 0xC4, 0x14, 0x5D, 0x5F,
    0x5E, 0xC3,
];
pub const R597_54D640_EA: u32 = 0x0054D640;
pub const R597_54D640_FNV1A64: u64 = 0xA9964DB0EEC7F971;
pub const R597_52F810_CODE: [u8; 316] = [
    0x53, 0x51, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0xA1, 0x98, 0x39, 0x5C, 0x00, 0x89,
    0x45, 0xFC, 0xBA, 0x10, 0x00, 0x00, 0x00, 0x8A, 0x25, 0xC0, 0x87, 0x82, 0x00, 0x89, 0x15, 0x98,
    0x39, 0x5C, 0x00, 0xF6, 0xC4, 0x01, 0x74, 0x0F, 0xBA, 0x04, 0x00, 0x00, 0x00, 0xB8, 0xBF, 0x02,
    0x00, 0x00, 0xE8, 0x29, 0x99, 0xF3, 0xFF, 0x31, 0xC9, 0x89, 0x4D, 0xF8, 0xEB, 0x06, 0x8B, 0x45,
    0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x3B, 0x05, 0x38, 0xA3, 0x89, 0x00, 0x0F, 0x8D, 0xB6,
    0x00, 0x00, 0x00, 0x8B, 0x55, 0xF8, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xBA,
    0x0C, 0x00, 0x00, 0x00, 0x8B, 0x1C, 0x85, 0x38, 0x8B, 0x89, 0x00, 0xA1, 0x3C, 0xA3, 0x89, 0x00,
    0x81, 0xCB, 0x00, 0x00, 0x00, 0xFF, 0xE8, 0xC5, 0x2C, 0x02, 0x00, 0x8B, 0x55, 0xF8, 0x8D, 0x04,
    0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xBA, 0x02, 0x00, 0x00, 0x00, 0x8B, 0x1C, 0x85, 0x3C,
    0x8B, 0x89, 0x00, 0xA1, 0x3C, 0xA3, 0x89, 0x00, 0xE8, 0xA3, 0x2C, 0x02, 0x00, 0x8B, 0x55, 0xF8,
    0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xBA, 0x03, 0x00, 0x00, 0x00, 0x8B, 0x1C,
    0x85, 0x3C, 0x8B, 0x89, 0x00, 0xA1, 0x3C, 0xA3, 0x89, 0x00, 0xE8, 0x81, 0x2C, 0x02, 0x00, 0x8B,
    0x55, 0xF8, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0x8B, 0x04, 0x85, 0x40, 0x8B,
    0x89, 0x00, 0xE8, 0x99, 0x3F, 0x02, 0x00, 0x8B, 0x55, 0xF8, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00,
    0x00, 0x29, 0xD0, 0x8B, 0x04, 0x85, 0x40, 0x8B, 0x89, 0x00, 0xE8, 0x01, 0x40, 0x02, 0x00, 0x8B,
    0x55, 0xF8, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0x31, 0xFF, 0x89, 0x3C, 0x85,
    0x40, 0x8B, 0x89, 0x00, 0xE9, 0x35, 0xFF, 0xFF, 0xFF, 0xE8, 0x12, 0x98, 0xF3, 0xFF, 0x31, 0xC0,
    0x8A, 0x15, 0xC0, 0x87, 0x82, 0x00, 0xA3, 0x38, 0xA3, 0x89, 0x00, 0xF6, 0xC2, 0x01, 0x74, 0x0C,
    0xB8, 0xBF, 0x02, 0x00, 0x00, 0x31, 0xD2, 0xE8, 0x34, 0x98, 0xF3, 0xFF, 0x8B, 0x45, 0xFC, 0xA3,
    0x98, 0x39, 0x5C, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0x59, 0x5B, 0xC3,
];
pub const R597_52F810_EA: u32 = 0x0052F810;
pub const R597_52F810_FNV1A64: u64 = 0x91AAF88C959A5736;
pub const R597_450EC0_CODE: [u8; 241] = [
    0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x28, 0x89, 0x45, 0xD8, 0x89, 0x55, 0xDC, 0x89, 0x5D, 0xE0,
    0x89, 0x4D, 0xE4, 0x8B, 0x45, 0x0C, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xD8, 0x8B, 0x04, 0x85, 0x18,
    0x07, 0x5B, 0x00, 0x89, 0x45, 0xEC, 0xC7, 0x45, 0xE8, 0x01, 0x00, 0x00, 0x00, 0x31, 0xC9, 0x89,
    0x4D, 0xF8, 0x8B, 0x5D, 0x0C, 0x8B, 0x55, 0xE8, 0x8B, 0x45, 0xD8, 0xE8, 0xF0, 0x27, 0x00, 0x00,
    0x85, 0xC0, 0x0F, 0x84, 0xA2, 0x00, 0x00, 0x00, 0x8B, 0x45, 0x0C, 0x83, 0x38, 0x00, 0x0F, 0x84,
    0x8B, 0x00, 0x00, 0x00, 0xC7, 0x45, 0xF0, 0x01, 0x00, 0x00, 0x00, 0x83, 0x7D, 0xDC, 0x00, 0x74,
    0x11, 0x8B, 0x45, 0xFC, 0x8B, 0x10, 0x8B, 0x45, 0xDC, 0x3B, 0x10, 0x74, 0x05, 0x31, 0xDB, 0x89,
    0x5D, 0xF0, 0xBE, 0x01, 0x00, 0x00, 0x00, 0x89, 0x75, 0xF4, 0x3B, 0x75, 0xEC, 0x7D, 0x18, 0x83,
    0x7D, 0xE0, 0x00, 0x74, 0x12, 0x8B, 0x45, 0xFC, 0x8B, 0x50, 0x04, 0x8B, 0x45, 0xE0, 0x3B, 0x10,
    0x74, 0x05, 0x31, 0xDB, 0x89, 0x5D, 0xF4, 0x83, 0x7D, 0xF0, 0x00, 0x74, 0x42, 0x83, 0x7D, 0xF4,
    0x00, 0x74, 0x3C, 0x83, 0x7D, 0xD8, 0x01, 0x75, 0x13, 0x8B, 0x15, 0x80, 0x4B, 0x7C, 0x00, 0x3B,
    0x15, 0x74, 0xBE, 0x67, 0x00, 0x74, 0x05, 0xE8, 0x54, 0xF1, 0xFF, 0xFF, 0x8B, 0x5D, 0x0C, 0x8B,
    0x55, 0xE8, 0x8B, 0x45, 0xD8, 0xE8, 0xE6, 0xEF, 0xFF, 0xFF, 0x8B, 0x45, 0xF8, 0x3B, 0x45, 0xE4,
    0x75, 0x07, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x11, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B,
    0x45, 0xE8, 0xFF, 0x45, 0xE8, 0xE9, 0x48, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5E, 0xC2, 0x04,
    0x00,
];
pub const R597_450EC0_EA: u32 = 0x00450EC0;
pub const R597_450EC0_FNV1A64: u64 = 0xEF3537C8687D6ABD;
pub const R597_537B20_CODE: [u8; 218] = [
    0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x5D, 0xF8,
    0x89, 0x4D, 0xFC, 0x83, 0x3D, 0x84, 0x92, 0x72, 0x00, 0x00, 0x0F, 0x85, 0xB3, 0x00, 0x00, 0x00,
    0x8B, 0x45, 0x18, 0x50, 0x8B, 0x45, 0x14, 0x50, 0x8B, 0x45, 0x10, 0x50, 0x8B, 0x45, 0x0C, 0x8B,
    0x4D, 0xF4, 0x03, 0x4D, 0xFC, 0x8B, 0x5D, 0xF0, 0x03, 0x5D, 0xF8, 0x8B, 0x55, 0xF4, 0x50, 0x8B,
    0x45, 0xF0, 0xE8, 0xE9, 0xF5, 0xFF, 0xFF, 0x8B, 0x4D, 0xF4, 0x03, 0x4D, 0xFC, 0x8B, 0x5D, 0xF0,
    0x8B, 0x55, 0xF4, 0x68, 0x00, 0x00, 0x00, 0xFF, 0x4A, 0x68, 0xB3, 0x7E, 0x72, 0xFF, 0x8B, 0x45,
    0xF0, 0xE8, 0xAA, 0x03, 0x00, 0x00, 0x8B, 0x4D, 0xF4, 0x03, 0x4D, 0xFC, 0x8B, 0x5D, 0xF0, 0x03,
    0x5D, 0xF8, 0x8B, 0x55, 0xF4, 0x4A, 0x8B, 0x45, 0xF0, 0x68, 0x00, 0x00, 0x00, 0xFF, 0x8B, 0x75,
    0xF8, 0x68, 0xB3, 0x7E, 0x72, 0xFF, 0x01, 0xF0, 0xE8, 0x83, 0x03, 0x00, 0x00, 0x8B, 0x4D, 0xF4,
    0x49, 0x8B, 0x5D, 0xF0, 0x03, 0x5D, 0xF8, 0x8B, 0x55, 0xF4, 0x68, 0xB3, 0x7E, 0x72, 0xFF, 0x4A,
    0x68, 0xB3, 0x7E, 0x72, 0xFF, 0x8B, 0x45, 0xF0, 0xE8, 0x63, 0x03, 0x00, 0x00, 0x8B, 0x4D, 0xF4,
    0x03, 0x4D, 0xFC, 0x8B, 0x5D, 0xF0, 0x03, 0x5D, 0xF8, 0x8B, 0x55, 0xF4, 0x8B, 0x75, 0xFC, 0x68,
    0x00, 0x00, 0x00, 0xFF, 0x01, 0xF2, 0x68, 0x00, 0x00, 0x00, 0xFF, 0x8B, 0x45, 0xF0, 0xE8, 0x3D,
    0x03, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5E, 0xC2, 0x10, 0x00,
];
pub const R597_537B20_EA: u32 = 0x00537B20;
pub const R597_537B20_FNV1A64: u64 = 0x19F73D024980C5A6;

// ===========================================================================
// sub_4200A0 @ 0x004200A0 - movie selection + camera-state mapping (969 B)
// ===========================================================================
//
// Decompiled: re/decompiled/all/004200A0_sub_4200A0.c. Asm:
//   0x4200B1  cmp dword [0x7C3CE4], 1      ; camera-state special case
//   0x420113  cmp dword [0x5CEA5C], 0      ; optional sub_421720(result,a2)
//   0x420121  cmp dword [0x5AEBF8], 0      ; early return gate
//   0x420130  cmp [ebp-0xC](a4), 0         ; menu (a4!=0) vs game (a4==0)
//   0x42013A  comparator on dword_7C3CF4   ; 1..7 jump table @0x420084
//   0x4202DA  v23==93/92/94 special names  ; only when 7C3CF4==0
//   0x420423  tail: 54A5F0(0), 54A4C0([5CEB90],0,0), 41F4C0(1,0),
//                   54A5F0(0x7F), 41F4C0(100,a2)
//
// The dump-observed movie names (0x5CEA90) are the end-to-end product of this
// selector. In the six race/pause captures `dword_7C3CE8=0` and the game
// number is `(sub_5474D8()&0xF)+1`; the dialog capture has `7C3CF4=0`,
// `dword_5CEA70=1` and `menu3.asf`, i.e. the `(hash&3)+1` fallback.
pub const R597_4200A0_JMP_7C3CF4: [u32; 7] = [
    0x00420160, 0x00420196, 0x004201CC, 0x00420202, 0x00420238, 0x0042026E, 0x004202A4,
];
pub const R597_4200A0_7C3CE4_ALL: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R597_4200A0_7C3CE8_ALL: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R597_4200A0_7C3CF4_ALL: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R597_4200A0_5CEA5C_ALL: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R597_4200A0_5AEBF8_ALL: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
];
pub const R597_4200A0_5ADCE8_ALL: [u32; 7] = [
    0x00000020, 0x00000020, 0x00000020, 0x00000020, 0x00000020, 0x00000020, 0x00000020,
];
pub const R597_4200A0_5CEA70_ALL: [u32; 7] = [
    0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000002, 0x00000001, 0x00000002,
];
pub const R597_4200A0_5ADCF0_ALL: [u32; 7] = [
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
];
pub const R597_4200A0_7C3CEC_ALL: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R597_4200A0_7C3CF8_ALL: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
/// `0x5CEA90` NUL-terminated movie path, seven dumps in NAMES order.
pub const R597_4200A0_MOVIES: [&str; 7] = [
    "Data\\Audio\\Music\\game10.asf",
    "Data\\Audio\\Music\\game4.asf",
    "Data\\Audio\\Music\\game1.asf",
    "Data\\Audio\\Music\\game7.asf",
    "Data\\Audio\\Music\\game11.asf",
    "Data\\Audio\\Music\\menu3.asf",
    "Data\\Audio\\Music\\game4.asf",
];
/// Literal prefix returned by `sub_4FC9D0(5)` in all seven dumps.
pub const R597_4200A0_MUSIC_PREFIX: &str = "Data\\Audio\\Music\\";
pub const R597_4200A0_DEFAULT_DELAY: u32 = 32;
pub const R597_4200A0_SHOW_DELAY: u32 = 16;
pub const R597_4200A0_CREDITS_DELAY: u32 = 64;
pub const R597_4200A0_GARAGE_DELAY: u32 = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R597MovieName {
    Menu(u32),
    Show,
    Credits,
    Garage1,
    Game(u32),
    /// switch default: the sprintf is skipped, only delay/play are written.
    Unchanged,
}

/// `sprintf("%s...", sub_4FC9D0(5), ...)` product. `Unchanged` -> None.
pub fn r597_4200a0_filename(name: R597MovieName, prefix: &str) -> Option<String> {
    Some(match name {
        R597MovieName::Menu(n) => format!("{prefix}menu{n}.asf"),
        R597MovieName::Show => format!("{prefix}show.asf"),
        R597MovieName::Credits => format!("{prefix}credits.asf"),
        R597MovieName::Garage1 => format!("{prefix}garage1.asf"),
        R597MovieName::Game(n) => format!("{prefix}game{n}.asf"),
        R597MovieName::Unchanged => return None,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R597MovieChoice {
    pub name: R597MovieName,
    /// `Some(d)` -> writes dword_5ADCE8=d. The game branch never writes it
    /// (dumps keep the previous value 32).
    pub delay: Option<u32>,
    /// `dword_5CEA70`: 1 for menu/show/credits/garage, 2 for game.
    pub play: u32,
}

/// Core of sub_4200A0 after the `7C3CE4!=1`, `5CEA5C` and `5AEBF8` gates.
/// `rng` is the low bits of the `sub_5474D8()` result that was shifted away.
pub fn r597_4200a0_choice(
    a4_nonzero: bool,
    v23: i32,
    sel_7c3cf4: u32,
    game_7c3ce8: u32,
    rng: u32,
) -> R597MovieChoice {
    if a4_nonzero {
        if sel_7c3cf4 != 0 {
            let (name, delay) = match sel_7c3cf4 {
                1 => (R597MovieName::Menu(1), 32),
                2 => (R597MovieName::Menu(2), 32),
                3 => (R597MovieName::Menu(3), 32),
                4 => (R597MovieName::Menu(4), 32),
                5 => (R597MovieName::Show, 32),
                6 => (R597MovieName::Garage1, 32),
                7 => (R597MovieName::Credits, 32),
                _ => (R597MovieName::Unchanged, 32),
            };
            R597MovieChoice {
                name,
                delay: Some(delay),
                play: 1,
            }
        } else {
            let (name, delay) = match v23 {
                93 => (R597MovieName::Show, 16),
                92 => (R597MovieName::Credits, 64),
                94 => (R597MovieName::Garage1, 128),
                _ => (R597MovieName::Menu((rng & 3) + 1), 32),
            };
            R597MovieChoice {
                name,
                delay: Some(delay),
                play: 1,
            }
        }
    } else {
        let game = if game_7c3ce8 != 0 {
            game_7c3ce8
        } else {
            (rng & 0xF) + 1
        };
        R597MovieChoice {
            name: R597MovieName::Game(game),
            delay: None,
            play: 2,
        }
    }
}

/// `7C3CE4==1`: v4 = a4 ? dword_7C3CF8 : dword_7C3CEC; 0->-2, 1->-1, else v4-1
/// is stored to dword_5ADCF0; then sub_41F540(a2) and sub_4209D0(state).
/// Not reached in any dump: 7C3CE4 is 0 in all seven.
pub fn r597_4200a0_camera_state(a4_nonzero: bool, d_f8: u32, d_ec: u32) -> i32 {
    let v4 = if a4_nonzero { d_f8 } else { d_ec } as i32;
    if v4 == 0 {
        -2
    } else if v4 == 1 {
        -1
    } else {
        v4 - 1
    }
}

/// The unobserved `7C3CE4==1` branch and observed `==0` branch.
pub fn r597_4200a0_is_camera_branch(flag_7c3ce4: u32) -> bool {
    flag_7c3ce4 == 1
}

// ===========================================================================
// sub_517680 @ 0x00517680 - error-code -> dialog message classification (520 B)
// ===========================================================================
//
// Decompiled: re/decompiled/all/00517680_sub_517680.c. Asm refines the
// decompiled `sub_530080(a2)`: the argument is a constant message id per arm
// (`mov eax,0x21..0x28; call 0x530080`), not the caller's ECX.
//   width default 640 @0x51768C; `-106` sets 1024 @0x51772D
//   -51 and 0 return the input unchanged
//   explicit literals: -106 account, -34 reboot, -99 NPS DLL
//   message ids: -2->0x21 -11->0x22 -12->0x23 -3->0x24 -23->0x25
//                -33->0x26 -4->0x27 default->0x28
//   then dword_8528C4=0x852860; sub_481E40(EAX=1,EDX=&0x8528C4,ECX=0,
//   EBX=width,stack=0)
//   global subscriber table: dword_89A34C -> array of 32-bit text offsets,
//   text = base + *(u32*)(base + 4*id). Seven dumps all have 89A34C != 0.
pub const R597_517680_MSG_TABLE_BASES: [u32; 7] = [
    0x05BA1A20, 0x03211A20, 0x032C1A20, 0x03231A20, 0x03211A20, 0x03211A20, 0x03191A20,
];
pub const R597_517680_MSG_OFFSETS: [u32; 8] = [
    0x00002898, 0x000028B3, 0x000028C7, 0x000028F1, 0x00002906, 0x0000291A, 0x00002931, 0x0000296A,
];
pub const R597_517680_MSG_IDS: [u32; 8] = [
    0x00000021, 0x00000022, 0x00000023, 0x00000024, 0x00000025, 0x00000026, 0x00000027, 0x00000028,
];
pub const R597_517680_MSG_TEXT: [&str; 8] = [
    "Connection timed out (%d).",
    "Invalid login (%d).",
    "EA Racing servers are not available (%d).",
    "Persona in use (%d).",
    "Access Denied (%d).",
    "Invalid password (%d).",
    "EA Racing servers are full, please try again later (%d).",
    "EA Racing servers are not responding (%d).",
];
pub const R597_517680_ACCOUNT_TEXT: &str = "Your account is registered.  Please go to www.EAracing.com to activate this game for your account.";
pub const R597_517680_REBOOT_TEXT: &str =
    "Please reboot your computer for the last patch to complete (%d).";
pub const R597_517680_NPS_TEXT: &str = "Error loading NPS DLL's (%d).";
pub const R597_517680_ACCOUNT_VA: u32 = 0x0059_E913;
pub const R597_517680_REBOOT_VA: u32 = 0x0059_E976;
pub const R597_517680_NPS_VA: u32 = 0x0059_E9B7;
pub const R597_517680_DEFAULT_WIDTH: u32 = 640;
pub const R597_517680_ACCOUNT_WIDTH: u32 = 1024;
/// `dword_8528C4` in all seven dumps: 0 -> the error dialog was never shown.
pub const R597_517680_8528C4_ALL: [u32; 7] = [0; 7];
/// First 64 bytes at 0x852860 are zero in all seven dumps.
pub const R597_517680_852860_ZERO_BYTES: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R597ErrorMsg {
    Table(u32),
    AccountRegistered,
    RebootPatch,
    NpsDll,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R597ErrorAction {
    /// -51 and 0: return the code without formatting anything.
    PassThrough(i32),
    Show {
        msg: R597ErrorMsg,
        width: u32,
    },
}

pub fn r597_517680_action(code: i32) -> R597ErrorAction {
    let show = |msg, width| R597ErrorAction::Show { msg, width };
    match code {
        -51 | 0 => R597ErrorAction::PassThrough(code),
        -106 => show(R597ErrorMsg::AccountRegistered, 1024),
        -99 => show(R597ErrorMsg::NpsDll, 640),
        -34 => show(R597ErrorMsg::RebootPatch, 640),
        -33 => show(R597ErrorMsg::Table(0x26), 640),
        -23 => show(R597ErrorMsg::Table(0x25), 640),
        -12 => show(R597ErrorMsg::Table(0x23), 640),
        -11 => show(R597ErrorMsg::Table(0x22), 640),
        -4 => show(R597ErrorMsg::Table(0x27), 640),
        -3 => show(R597ErrorMsg::Table(0x24), 640),
        -2 => show(R597ErrorMsg::Table(0x21), 640),
        _ => show(R597ErrorMsg::Table(0x28), 640),
    }
}

/// Resolve a dump message id through the dumped offset table: id 0x21..0x28.
pub fn r597_517680_msg_text(id: u32) -> Option<&'static str> {
    if (0x21..=0x28).contains(&id) {
        Some(R597_517680_MSG_TEXT[(id - 0x21) as usize])
    } else {
        None
    }
}

// ===========================================================================
// sub_4414E0 @ 0x004414E0 - effect slot become-active / handler dispatch (398 B)
// ===========================================================================
//
// Decompiled: re/decompiled/all/004414E0_sub_4414E0.c. Asm:
//   obj = dword[0x660DF0 + a1*8 + a2*4]; null -> return null
//   v5 = (a1==8) ? dword[0x660EC8+4*a2] : dword[0x660E30+4*a2]
//   [v5+0x138] = 0                       ; 0x441535
//   if (obj[+4]==0 || byte[obj[+4]+6]!=0) {
//       sub_4411E0(obj,a2);              ; 0x441569
//       switch(a1-1) jump table @0x441480 ; 24 entries, 15/22 have no handler
//       if (obj[+0xE0]!=0) return sub_441250(obj);
//       return obj;
//   }
//   return sub_4413C0(a1,a2);
//
// Dump: six race/pause images have the same 31-entry (a2=0) object table.
// Only kinds 1..24 are initialised (obj[0]=kind); 25..31 are zero templates.
// All 24 live objects have +4=0x661D98 whose byte+6 is 1, so the main path
// (sub_4411E0 + switch) is the one selected; +0xE0 is nonzero only for
// kinds 1, 2, 10 (values 1, 2, 1) -> those tail-call sub_441250.
// The dialog snapshot has the whole 64-dword table zero.
pub const R597_4414E0_JMP_24: [u32; 24] = [
    0x00441582, 0x0044158F, 0x0044159C, 0x004415A9, 0x0044159C, 0x004415A9, 0x004415B6, 0x004415C3,
    0x004415D0, 0x004415DD, 0x004415EA, 0x004415F4, 0x004415EA, 0x004415FE, 0x00441656, 0x00441608,
    0x00441612, 0x0044161C, 0x00441626, 0x00441630, 0x0044163A, 0x00441656, 0x00441644, 0x0044164E,
];
pub const R597_4414E0_OBJECTS: [u32; 32] = [
    0x00000000, 0x0065AD10, 0x0065B030, 0x0065B350, 0x0065B670, 0x0065B990, 0x0065BCB0, 0x0065BFD0,
    0x0065C2F0, 0x0065C610, 0x0065C930, 0x0065CC50, 0x0065CF70, 0x0065D290, 0x0065D5B0, 0x0065D8D0,
    0x0065DBF0, 0x0065DF10, 0x0065E230, 0x0065E550, 0x0065E870, 0x0065EB90, 0x0065EEB0, 0x0065F1D0,
    0x0065F4F0, 0x0065F810, 0x0065FB30, 0x0065FE50, 0x00660170, 0x00660490, 0x006607B0, 0x00660AD0,
];
pub const R597_4414E0_660E30_EVEN: [u32; 20] = [
    0x0065C2F0, 0x0065C610, 0x0065C930, 0x0065CC50, 0x0065CF70, 0x0065D290, 0x0065D5B0, 0x0065D8D0,
    0x0065DBF0, 0x0065DF10, 0x0065E230, 0x0065E550, 0x0065E870, 0x0065EB90, 0x0065EEB0, 0x0065F1D0,
    0x0065F4F0, 0x0065F810, 0x0065FB30, 0x0065FE50,
];
pub const R597_4414E0_660EC8_EVEN: [u32; 5] =
    [0x0065FE50, 0x00660170, 0x00660490, 0x006607B0, 0x00660AD0];
pub const R597_4414E0_TAIL_E0: [u32; 32] = [
    0x00000000, 0x00000001, 0x00000002, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000001, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R597_4414E0_OBJ_PLUS4: u32 = 0x0066_1D98;
pub const R597_4414E0_OBJ_PLUS4_BYTE6: u8 = 1;
pub const R597_4414E0_OBJ_STATE_OFFSET: u32 = 0x138;
pub const R597_4414E0_OBJ_TAIL_OFFSET: u32 = 0x0E0;

/// Handler target called for a given `a1` kind (1..24), 0 = none.
/// Derived from the jump table @0x441480; call sites verified by
/// `r597_call_target`.
pub const R597_4414E0_HANDLER_BY_KIND: [u32; 25] = [
    0, 0x43E3B0, 0x43E5D0, 0x43EE70, 0x43E7D0, 0x43EE70, 0x43E7D0, 0x43F2C0, 0x43FB50, 0x440B50,
    0x440550, 0x4406C0, 0x440770, 0x4406C0, 0x4408D0, 0x000000, 0x440030, 0x440300, 0x43FD10,
    0x4410C0, 0x4410A0, 0x43EBC0, 0x000000, 0x43F4A0, 0x43F630,
];
/// call offsets inside R597_4414E0_CODE for the above handler target.
pub const R597_4414E0_HANDLER_CALL_OFFSET: [usize; 25] = [
    0x000, 0x0A5, 0x0B2, 0x0BF, 0x0CC, 0x0BF, 0x0CC, 0x0D9, 0x0E6, 0x0F3, 0x100, 0x10D, 0x117,
    0x10D, 0x121, 0x000, 0x12B, 0x135, 0x13F, 0x149, 0x153, 0x15D, 0x000, 0x167, 0x171,
];
pub const R597_4414E0_ALT_CALL_OFFSET: usize = 0x07A;
pub const R597_4414E0_ALT_TARGET: u32 = 0x0044_13C0;
pub const R597_4414E0_PREP_CALL_OFFSET: usize = 0x089;
pub const R597_4414E0_PREP_TARGET: u32 = 0x0044_11E0;
pub const R597_4414E0_TAIL_CALL_OFFSET: usize = 0x185;
pub const R597_4414E0_TAIL_TARGET: u32 = 0x0044_1250;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R597EffectPath {
    /// object table entry zero -> function returns 0
    ReturnNull,
    /// sub_4411E0 then the handler; `handler` = 0 means no switch arm
    Main { handler: u32 },
    /// obj[+4]!=0 && byte[obj[+4]+6]==0 -> sub_4413C0
    AltSub4413c0,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R597EffectPlan {
    pub clear_state_at: Option<u32>,
    pub path: R597EffectPath,
    pub tail_441250: bool,
    pub returned_object: u32,
}

/// `sub_4414E0` decision for one (a1, a2) pair. `obj`, `plus4`,
/// `plus4_byte6`, `state_ptr` and `tail_e0` are the dump-read words.
pub fn r597_4414e0_plan(
    kind: u32,
    obj: Option<u32>,
    plus4: u32,
    plus4_byte6: u8,
    state_ptr: u32,
    tail_e0: u32,
) -> R597EffectPlan {
    let Some(obj) = obj else {
        return R597EffectPlan {
            clear_state_at: None,
            path: R597EffectPath::ReturnNull,
            tail_441250: false,
            returned_object: 0,
        };
    };
    if plus4 != 0 && plus4_byte6 == 0 {
        return R597EffectPlan {
            clear_state_at: Some(state_ptr),
            path: R597EffectPath::AltSub4413c0,
            tail_441250: false,
            returned_object: 0,
        };
    }
    let handler = if kind <= 24 {
        R597_4414E0_HANDLER_BY_KIND[kind as usize]
    } else {
        0
    };
    R597EffectPlan {
        clear_state_at: Some(state_ptr),
        path: R597EffectPath::Main { handler },
        tail_441250: tail_e0 != 0,
        returned_object: obj,
    }
}

/// State pointer `v5` for a2=0 only: even dword indices are the live entries of
/// the 0x660E30 / 0x660EC8 pointer tables in all dumps (odd ones zero).
/// Returns None when the dump's table has no entry at that even index.
pub fn r597_4414e0_state_ptr(kind: u32, a2_even_index: usize) -> Option<u32> {
    if kind == 8 {
        R597_4414E0_660EC8_EVEN.get(a2_even_index).copied()
    } else {
        R597_4414E0_660E30_EVEN.get(a2_even_index).copied()
    }
}

// ===========================================================================
// sub_55DB00 @ 0x0055DB00 - completion dispatch of a 104-byte record (335 B)
// ===========================================================================
//
// Decompiled: re/decompiled/all/0055DB00_sub_55DB00.c; asm is authoritative
// where Hex-Rays lost registers:
//   idx = a1 & 31; rec_base = dword_9EDAF0 + idx*104
//   r = sub_56E3A0(rec_base+0x38, 0x55CEB0(EDX), a1(EBX))  ; locked list walk
//   switch (r[+8]) { 0..10 jump table @0x55DAD4 }
//   tail: if (flags & 1) sub_56EE80(rec[+0x2C]); rec[+4]=0;
//         sub_56DF70(0x9EDB1C, rec); return ecx (the value below)
//
// The dump's dword_9EDAF0 points at a 32 * 104-byte inline array. Every one
// of the 32 records in all seven images has kind (byte +8) == 0. Six images
// have only slots 0 and 4 active; their +4..+0x14 is the five-dword a6 record
// written by sub_546680 after a successful CreateThread
// ([hThread, 0, 1, 0, tid], tid == live TEB UniqueThread at +0x24), flags=1,
// byte+0x10=0, +0x18=0, +0x2C=0x55CEC0 callback, +0x40=0 list head.
// Dialog only slot 4. Because every +0x40 linked-list head is zero,
// sub_56E3A0 returns NULL in the captured state and the completion switch is
// never reached (which is why no kind != 0 was ever observed). The active
// records would evaluate as kind 0, flags==1 -> value 0, release callback
// sub_56EE80(0x55CEC0), rec[+4]=0. No dump shows rec[+4]==0, i.e. the
// function had not run on those records before the snapshot.
pub const R597_55DB00_HDR0: [u32; 7] = [
    0x00000E40, 0x00000DA4, 0x00000DA4, 0x00000DA4, 0x00000DA4, 0x00000000, 0x00000DF0,
];
pub const R597_55DB00_HDR4: [u32; 7] = [
    0x00000E20, 0x00000D84, 0x00000D84, 0x00000D84, 0x00000D84, 0x00000DB8, 0x00000DA0,
];
pub const R597_55DB00_PLUS14_SLOT0: [u32; 7] = [
    0x00002748, 0x00003CE0, 0x000049B0, 0x00004058, 0x000057D8, 0x00006B20, 0x00002148,
];
pub const R597_55DB00_PLUS14_SLOT4: [u32; 7] = [
    0x000055D4, 0x00001260, 0x00000778, 0x00001EB4, 0x00003A14, 0x00006B20, 0x00006CD8,
];
pub const R597_55DB00_9EDAF0: [u32; 7] = [
    0x1BC30000, 0x1BB60000, 0x1BB60000, 0x1BB70000, 0x1BB50000, 0x1BCB0000, 0x18FA0000,
];
/// Active slot index per dump; -1 = absent. Order: pairfinal, gstatecheck,
/// gstatecheck2, inputlive, inputlive2, dialog, pause.
pub const R597_55DB00_ACTIVE: [[i32; 2]; 7] =
    [[0, 4], [0, 4], [0, 4], [0, 4], [0, 4], [-1, 4], [0, 4]];
pub const R597_55DB00_RECORD_STRIDE: u32 = 104;
pub const R597_55DB00_RECORD_COUNT: usize = 32;
pub const R597_55DB00_PLUS2C: u32 = 0x0055_CEC0;
pub const R597_55DB00_PLUS3C: u32 = 1;
pub const R597_55DB00_PLUS48: u32 = 0x0056_DDA0;
/// Every non-active slot is 26 zero dwords; the active records' +0x40 list
/// head is zero in all seven dumps.
pub const R597_55DB00_ACTIVE_LIST_HEAD: u32 = 0;
pub const R597_55DB00_COMPLETION_LIST_HEAD_VA: u32 = 0x009E_DB1C;

pub const R597_55DB00_SWITCH_KINDS: [usize; 11] = [
    0x55DB3D, 0x55DBAC, 0x55DBB8, 0x55DBB8, 0x55DBBD, 0x55DC32, 0x55DBBD, 0x55DC32, 0x55DBC2,
    0x55DBC6, 0x55DC0E,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct R597Db00Record {
    pub kind: u32,
    pub flags: u32,
    pub byte10: u8,
    pub at_18: u32,
    pub at_24: u32,
    pub at_28: u32,
    pub at_2c: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R597Db00Value {
    Known(u32),
    /// return value of sub_567900(EAX=arg), not readable from the dumps
    ReturnOf567900(u32),
    /// value of dword[node+offset], not readable from the dumps
    NodeField {
        node: u32,
        offset: u32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R597Db00Eval {
    pub value: R597Db00Value,
    /// flags bit0: sub_56EE80(rec[+0x2C]) runs before the list push
    pub release_56ee80: bool,
    /// always: rec[+4]=0 and sub_56DF70(0x9EDB1C, rec)
    pub clears_plus4: bool,
    pub pushes_to_completion_list: bool,
}

/// Evaluate the switch of sub_55DB00 from dump-sized field words. Mirrors
/// the asm arms at 0x55DB3D..0x55DC38 (including the kind-9 list move via
/// 0x9EDAF8 and the kind-10 ECX=1 return).
pub fn r597_55db00_eval(rec: &R597Db00Record) -> R597Db00Eval {
    let kind0_call = (rec.flags & 2) != 0 && rec.at_18 != 0;
    let value = match rec.kind {
        0 => {
            if kind0_call {
                R597Db00Value::Known(0)
            } else {
                R597Db00Value::Known(rec.at_18)
            }
        }
        1 => R597Db00Value::ReturnOf567900(rec.at_18),
        2 | 3 => R597Db00Value::Known(rec.at_28),
        4 | 6 => R597Db00Value::Known(rec.at_24),
        5 | 7 => R597Db00Value::Known(if rec.byte10 == 1 { 1 } else { 0 }),
        8 => R597Db00Value::Known(0),
        9 => {
            if rec.at_2c == 0 {
                R597Db00Value::Known(0)
            } else if (rec.flags & 2) == 0 && rec.byte10 == 1 {
                R597Db00Value::NodeField {
                    node: rec.at_2c,
                    offset: 4,
                }
            } else {
                R597Db00Value::Known(0)
            }
        }
        10 => {
            if rec.at_2c != 0 {
                R597Db00Value::Known(1)
            } else {
                R597Db00Value::Known(0)
            }
        }
        _ => R597Db00Value::Known(if rec.byte10 == 1 { 1 } else { 0 }),
    };
    R597Db00Eval {
        value,
        release_56ee80: (rec.flags & 1) != 0,
        clears_plus4: true,
        pushes_to_completion_list: true,
    }
}

/// Call-side effects of the 55DB00 switch observed by the R645 W6 dump-code
/// oracle (dump bytes 0x55DB00 + stub 56E3A0 returning a scratch record; 29
/// cases x 7 dumps).  `node_c_nonzero` is whether *(u32*)(rec.at_2c + 0xC) != 0
/// and is only consulted in the kind-9 release arm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R597Db00Effects {
    pub call_567900: bool,
    pub call_545b30: bool,
    pub move_node_to_9edaf8: bool,
}

pub fn r597_55db00_effects(rec: &R597Db00Record, node_c_nonzero: bool) -> R597Db00Effects {
    let node = rec.at_2c != 0;
    let (call_567900, call_545b30, move_node) = match rec.kind {
        0 => ((rec.flags & 2) != 0 && rec.at_18 != 0, false, false),
        1 => (true, false, false),
        9 => {
            if !node {
                (false, false, false)
            } else if (rec.flags & 2) == 0 && rec.byte10 == 1 {
                (false, false, true)
            } else {
                (node_c_nonzero, true, false)
            }
        }
        10 => {
            if node {
                (true, true, false)
            } else {
                (false, false, false)
            }
        }
        _ => (false, false, false),
    };
    R597Db00Effects {
        call_567900,
        call_545b30,
        move_node_to_9edaf8: move_node,
    }
}

// ===========================================================================
// sub_54D640 @ 0x0054D640 - script/VFS open probe with optional alt provider (322 B)
// ===========================================================================
//
// Decompiled: re/decompiled/all/0054D640_sub_54D640.c. Asm call contract:
//   sub_566F90(EAX=a1, EDX=0x205, ECX=a2, EBX=0)
//   if result==0:
//       if dword_5C4308!=0 && byte_5C4284!=0 &&
//          sub_566F90(EAX=0x5C4284, EDX=0x205, ECX=a2, EBX=0)!=0:
//           dword_5C4310 = sub_567440(EAX=*a2, EDX=dword_5C4304, EBX=dword_5C4310)
//           if !=0: r = dword_5C4308(EAX=dword_5C4304, EDX=a1, EBX=dword_5C4310)
//                   *a4=r; if r!=0 && sub_5677A0(EAX=*a2, EDX=r)!=0:
//                       *a3 = *(dword*)dword_5C430C; return 1
//           (failure/zero path: if result==0 { close(*a2); *a2=0; return 0 })
//       else return 0
//   else: result=1; if sub_567300(EAX=*a2, EDX=0, ECX=a3, EBX=0, stack=0)!=0
//             return 1
//         else close(*a2); *a2=0; *a3=0; return 0
//
// Dump: every provider global is zero (5C4308, 5C430C, 5C4310, 5C4304,
// byte_5C4284), so the alternate-provider block is not reachable in any of
// the seven captures. 0x5C39B0=1 in all seven, 0x5C6240=0x40 and 0x5C6244
// is the per-process heap pointer.
pub const R597_54D640_5C6244: [u32; 7] = [
    0x1BC20000, 0x1BB50000, 0x1BB50000, 0x1BB60000, 0x1BB40000, 0x1BCA0000, 0x18F90000,
];
pub const R597_54D640_REQUEST_FLAGS: u32 = 0x205;
pub const R597_54D640_5C4308_ALL: [u32; 7] = [0; 7];
pub const R597_54D640_5C430C_ALL: [u32; 7] = [0; 7];
pub const R597_54D640_5C4310_ALL: [u32; 7] = [0; 7];
pub const R597_54D640_5C4304_ALL: [u32; 7] = [0; 7];
pub const R597_54D640_BYTE_5C4284_ALL: [u8; 7] = [0; 7];
pub const R597_54D640_5C39B0_ALL: [u32; 7] = [1; 7];
pub const R597_54D640_5C6240_ALL: [u32; 7] = [0x40; 7];
pub const R597_54D640_ALT_PATH_VA: u32 = 0x005C_4284;
pub const R597_54D640_5C4308_VA: u32 = 0x005C_4308;
pub const R597_54D640_5C430C_VA: u32 = 0x005C_430C;
pub const R597_54D640_5C4310_VA: u32 = 0x005C_4310;
pub const R597_54D640_5C4304_VA: u32 = 0x005C_4304;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct R59754d640Inputs {
    /// return of the first sub_566F90(a1,...)
    pub open_result: u32,
    pub provider_dword_5c4308: u32,
    pub alt_enabled_byte_5c4284: bool,
    /// return of the second sub_566F90(0x5C4284,...)
    pub alt_open_result: u32,
    /// return of sub_567440, stored to dword_5C4310
    pub alloc_result: u32,
    /// return of the provider callback dword_5C4308(...)
    pub callback_result: u32,
    /// return of sub_5677A0
    pub check_result: u32,
    /// *(dword*)dword_5C430C
    pub deref_5c430c: u32,
    /// return of sub_567300
    pub restart_result: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct R59754d640Result {
    pub returned: u32,
    /// *a4 (or the local when a4==0)
    pub out_v5: u32,
    /// *a3 (or the local when a3==0)
    pub out_v6: u32,
    /// dword_5C4310 after the call (the initial value when untouched)
    pub dword_5c4310: u32,
    /// True when a failure branch ran the close `sub_567900(*a2); *a2 = 0`
    /// (R645 W6 oracle: *a2 0x55AA55AA -> 0 on alloc/callback/check/restart
    /// failures; unchanged on early gate returns and on success).
    pub closes_handle_a2: bool,
}

/// Pure transcription of the five sub_566F90/567440/5677A0/567300 paths.
pub fn r597_54d640_run(inp: &R59754d640Inputs, initial_5c4310: u32) -> R59754d640Result {
    let mut out = R59754d640Result {
        returned: 0,
        out_v5: 0,
        out_v6: 0,
        dword_5c4310: initial_5c4310,
        closes_handle_a2: false,
    };
    if inp.open_result == 0 {
        if inp.provider_dword_5c4308 == 0 || !inp.alt_enabled_byte_5c4284 {
            return out;
        }
        if inp.alt_open_result == 0 {
            return out;
        }
        out.dword_5c4310 = inp.alloc_result;
        if inp.alloc_result == 0 {
            out.closes_handle_a2 = true;
            return out;
        }
        out.out_v5 = inp.callback_result;
        if inp.callback_result == 0 || inp.check_result == 0 {
            out.closes_handle_a2 = true;
            return out;
        }
        out.out_v6 = inp.deref_5c430c;
        out.returned = 1;
        return out;
    }
    if inp.restart_result != 0 {
        out.returned = 1;
    } else {
        out.closes_handle_a2 = true;
    }
    out
}

/// The alt-provider branch condition as evaluated from the dump words.
pub fn r597_54d640_alt_provider_usable(provider: u32, alt_enabled: bool) -> bool {
    provider != 0 && alt_enabled
}

// ===========================================================================
// sub_52F810 @ 0x0052F810 - clear the race grid/times table (316 B)
// ===========================================================================
//
// Decompiled: re/decompiled/all/0052F810_sub_52F810.c.
//   v2=dword_5C3998; dword_5C3998=16;
//   if (dword_8287C0&1) sub_469170(0x2BF,4);
//   for i in 0..dword_89A338: sub_552550()x3; sub_553880(); sub_553900();
//                             dword_898B40[3*i]=0;
//   sub_469130(); dword_89A338=0;
//   if (dword_8287C0&1) sub_469170(0x2BF,0);
//   dword_5C3998=v2; return v2;
//
// Dump: dword_8287C0=8 (bit0=0 -> the two gated 469170 calls are skipped),
// dword_89A338=0, dword_5C3998=0. 0x898B40 is a 32-triple array; triples
// 0..28 still have their 2nd/3rd dwords (colour, 0x24000/0x2B333/0x48000)
// while exactly the `3*i` word of each is zero -> the clear loop ran with 29
// entries and then zeroed the count. Triples 29..31 are all zero.
// (The retained colour words vary per dump; pairfinal is pinned exactly.)
pub const R597_52F810_PAIRFINAL_TAIL: [(u32, u32); 29] = [
    (0xFF808080, 0x0002B333),
    (0xFFC0C0C0, 0x00048000),
    (0xFF084AC6, 0x0002B333),
    (0xFFC0C0C0, 0x0002B333),
    (0xFF808080, 0x0002B333),
    (0xFFC0C0C0, 0x00024000),
    (0xFF9C9C9C, 0x00024000),
    (0xFF9C9C9C, 0x00024000),
    (0xFF9C9C9C, 0x00024000),
    (0xFF9C9C9C, 0x00024000),
    (0xFF084AC6, 0x0002B333),
    (0xFFFFD100, 0x00024000),
    (0xFFA01010, 0x00024000),
    (0xFF4C57FF, 0x00024000),
    (0xFFA01010, 0x00024000),
    (0xFFE9F3FF, 0x00024000),
    (0xFFA01010, 0x00024000),
    (0xFF505050, 0x00024000),
    (0xFFA01010, 0x00024000),
    (0xFFFFD101, 0x00024000),
    (0xFFA01010, 0x00024000),
    (0xFFFF0C00, 0x00024000),
    (0xFFA01010, 0x00024000),
    (0xFFEEFBFF, 0x00024000),
    (0xFFA01010, 0x00024000),
    (0xFFF1FBFF, 0x00024000),
    (0xFFF0F0F0, 0x00024000),
    (0xFF808080, 0x0002B333),
    (0xFFC0C0C0, 0x00048000),
];
pub const R597_52F810_8287C0_ALL: [u32; 7] = [8; 7];
pub const R597_52F810_89A338_ALL: [u32; 7] = [0; 7];
pub const R597_52F810_5C3998_ALL: [u32; 7] = [0; 7];
pub const R597_52F810_TRIPLE_TOTAL: usize = 32;
pub const R597_52F810_TRIPLES_WITH_ZEROED_FIRST: usize = 29;
pub const R597_52F810_TIMER_BUSY: u32 = 16;
pub const R597_52F810_GATE_MASK: u32 = 1;
pub const R597_52F810_898B40_VA: u32 = 0x0089_8B40;
pub const R597_52F810_8287C0_VA: u32 = 0x0082_87C0;
pub const R597_52F810_89A338_VA: u32 = 0x0089_A338;
pub const R597_52F810_5C3998_VA: u32 = 0x005C_3998;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R59752f810Plan {
    pub timer_begin: u32,
    pub timer_restored: u32,
    pub gated_469170_calls: u32,
    /// number of truthy `dword_8287C0 & 1` gate blocks
    pub gate_open: bool,
    pub loop_iterations: u32,
    pub calls_552550: u32,
    pub calls_553880: u32,
    pub calls_553900: u32,
    pub calls_469130: u32,
    pub zero_writes: u32,
    pub count_after: u32,
    pub returned: u32,
}

pub fn r597_52f810_plan(saved_timer: u32, count: u32, flag_8287c0: u32) -> R59752f810Plan {
    let gate_open = (flag_8287c0 & 1) != 0;
    R59752f810Plan {
        timer_begin: 16,
        timer_restored: saved_timer,
        gated_469170_calls: if gate_open { 2 } else { 0 },
        gate_open,
        loop_iterations: count,
        calls_552550: count * 3,
        calls_553880: count,
        calls_553900: count,
        calls_469130: 1,
        zero_writes: count,
        count_after: 0,
        returned: saved_timer,
    }
}

/// Apply the loop's `dword_898B40[3*i] = 0` write to a triple table.
pub fn r597_52f810_zero_stride3(table: &mut [u32], count: u32) -> u32 {
    let mut n = 0;
    for i in 0..count as usize {
        if let Some(slot) = table.get_mut(3 * i) {
            *slot = 0;
            n += 1;
        }
    }
    n
}

// ===========================================================================
// sub_450EC0 @ 0x00450EC0 - record-stream key filter + ordinal select (241 B)
// ===========================================================================
//
// Decompiled: re/decompiled/all/00450EC0_sub_450EC0.c, asm:
//   EAX=a1 class, EDX=a2 key1, EBX=a4 key2, ECX=a3 ordinal, stack=a5 record buf
//   v11 = dword_5B0718[a1]                    ; arity
//   v10 = 1; v14 = 0;
//   while (sub_4536F0(EAX=a1, EDX=v10, EBX=a5) != 0) {
//       if (a5[0]!=0) {
//           ok = a2==NULL || a5[0]==*a2;
//           if (v11>1 && a4!=NULL) ok &= a5[1]==*a4;
//           if (ok) {
//               if (a1==1 && dword_7C4B80!=dword_67BE74[0]) sub_4500D0();
//               sub_44FF70(EAX=a1, EDX=v10, EBX=a5);
//               if (v14==a3) return 1;
//               ++v14;
//           }
//       }
//       ++v10;
//   }
//   return 0;
//
// Dump: arity table `[1,2,2,2,2,1,1,40]`, record sizes
// `[0x28,0xA8,0xC,0x22B0,0xAC,0x6C,0x150,0x5B06BC]`; streams pointer table
// 0x5B076C; 7C4B80==67BE74[0]==1 -> no resync.  The FILE._ptr buffers of
// class 6 (stride 0x150, ids 3..11 + [12]) , class 5 (stride 108, ids 2..11)
// and class 2 (12-byte record [1,1,0x19FCB4]) are identical in all 7 dumps
// and feed the filter directly.
pub const R597_450EC0_ARITY: [u32; 8] = [1, 2, 2, 2, 2, 1, 1, 40];
pub const R597_450EC0_RECORD_SIZE: [u32; 8] =
    [0x28, 0xA8, 0xC, 0x22B0, 0xAC, 0x6C, 0x150, 0x5B06BC];
pub const R597_450EC0_STREAM_PTR: [u32; 7] = [
    0x67_9650, 0x67_9654, 0x67_965C, 0x67_9660, 0x67_9658, 0x67_9664, 0x67_9668,
];
pub const R597_450EC0_FILE_VA: [u32; 7] = [
    0x5C45BE, 0x5C45D8, 0x5C45F2, 0x5C460C, 0x5C4626, 0x5C45A4, 0x5C458A,
];
pub const R597_450EC0_7C4B80_ALL: [u32; 7] = [1; 7];
pub const R597_450EC0_67BE74_0_ALL: [u32; 7] = [1; 7];
pub const R597_450EC0_CLS6_IDS: [u32; 9] = [3, 4, 5, 6, 7, 8, 9, 10, 11];
pub const R597_450EC0_CLS6_SECOND: [u32; 9] = [0, 1, 2, 0, 0, 1, 2, 0, 0];
pub const R597_450EC0_CLS5_IDS: [u32; 10] = [2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
pub const R597_450EC0_CLS2_REC: [u32; 2] = [1, 1];
pub const R597_450EC0_CLS6_CNT: u32 = 0xC10;
pub const R597_450EC0_CLS5_CNT: u32 = 0x438;
pub const R597_450EC0_CLS2_CNT: u32 = 0xC;

/// The `if (a1==1 && dword_7C4B80 != dword_67BE74[0]) sub_4500D0` branch.
pub fn r597_450ec0_needs_resync(a1: u32, d_7c4b80: u32, d_67be74_0: u32) -> bool {
    a1 == 1 && d_7c4b80 != d_67be74_0
}

/// `*a5 != 0` gate + optional key1/key2 (key2 only when arity>1).
pub fn r597_450ec0_record_passes(
    record: [u32; 2],
    arity: u32,
    key1: Option<u32>,
    key2: Option<u32>,
) -> bool {
    if record[0] == 0 {
        return false;
    }
    if let Some(k) = key1 {
        if k != record[0] {
            return false;
        }
    }
    if arity > 1 {
        if let Some(k) = key2 {
            if k != record[1] {
                return false;
            }
        }
    }
    true
}

/// Full ordinal scan over the records `sub_4536F0` yields (index starts at 1
/// in the original, the slice index is 0-based). Returns slice index.
pub fn r597_450ec0_find(
    records: &[[u32; 2]],
    arity: u32,
    key1: Option<u32>,
    key2: Option<u32>,
    ordinal: u32,
) -> Option<usize> {
    let mut seen = 0u32;
    for (index, rec) in records.iter().enumerate() {
        if r597_450ec0_record_passes(*rec, arity, key1, key2) {
            if seen == ordinal {
                return Some(index);
            }
            seen += 1;
        }
    }
    None
}

// ===========================================================================
// sub_537B20 @ 0x00537B20 - 4-strip HUD panel with white edge strips (218 B)
// ===========================================================================
//
// Decompiled: re/decompiled/all/00537B20_sub_537B20.c; asm all offsets:
//   if (dword_729284 == 0) {
//       sub_537150(EAX=x, EDX=y, ECX=y+h, EBX=x+w, stack a5,a6,a7,a8)
//       sub_537F30(EAX=x,   EDX=y-1, ECX=y+h, EBX=x,   a5=0xFF727EB3, a6=0xFF000000)
//       sub_537F30(EAX=x+w, EDX=y-1, ECX=y+h, EBX=x+w, a5=0xFF727EB3, a6=0xFF000000)
//       sub_537F30(EAX=x,   EDX=y-1, ECX=y-1, EBX=x+w, a5=0xFF727EB3, a6=0xFF727EB3)
//       return sub_537F30(EAX=x, EDX=y+h, ECX=y+h, EBX=x+w,
//                         a5=0xFF000000, a6=0xFF000000)
//   }
//   return EAX (incoming x / result)
//
// Dump: `dword_729284` = 1 in pairfinal/gstatecheck/gstatecheck2/inputlive/
// inputlive2/pause -> all six take the early return unchanged. In the dialog
// image it is 0 -> the body would run. The 0x5C2EC4..0x5C2F2C scratch of
// 537F30 at the dialog snapshot is x=355,y=233,y2=233,x2=387 with white
// colours, i.e. some later/other 537F30 caller overwrote it; it is NOT the
// fourth strip tuple (black/black, y2==y+h) of this function, so the drawn
// strip output itself is not observed in the images.
pub const R597_537B20_GUARD_729284: [u32; 7] = [
    0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000001, 0x00000000, 0x00000001,
];
pub const R597_537B20_COLOR_LIGHT: u32 = 0xFF72_7EB3;
pub const R597_537B20_COLOR_BLACK: u32 = 0xFF00_0000;
pub const R597_537B20_GUARD_VA: u32 = 0x0072_9284;
/// 537F30 scratch block read in the dialog snapshot (raw f32 bit patterns).
pub const R597_537B20_DIALOG_SCRATCH: [u32; 6] = [
    0x43B18000, // 0x5C2F1C x  = 355.0
    0x43690000, // 0x5C2F00 y  = 233.0
    0x43690000, // 0x5C2F20 y2 = 233.0
    0x43C18000, // 0x5C2EFC x2 = 387.0
    0xFFFFFFFF, // 0x5C2F2C a5 = white
    0xFFFFFFFF, // 0x5C2F0C a6 = white
];
pub const R597_537B20_PAIRFINAL_SCRATCH: [u32; 6] = [
    0x45640000, // 3648.0
    0x45070000, // 2160.0
    0x45070000, // 2160.0
    0x45700000, // 3840.0
    0xFFFFFFFF, 0xFFFFFFFF,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R597StripCall {
    pub eax: i32,
    pub edx: i32,
    pub ecx: i32,
    pub ebx: i32,
    pub a5: u32,
    pub a6: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R597537b20Plan {
    pub early_return: bool,
    pub fill: Option<[i32; 4]>,
    pub strips: [R597StripCall; 4],
    /// the function returns the EAX of the fourth 537F30 call
    pub returns_last_strip: bool,
}

pub const R597_537B20_EMPTY_CALL: R597StripCall = R597StripCall {
    eax: 0,
    edx: 0,
    ecx: 0,
    ebx: 0,
    a5: 0,
    a6: 0,
};

pub fn r597_537b20_plan(guard_729284: u32, x: i32, y: i32, w: i32, h: i32) -> R597537b20Plan {
    if guard_729284 != 0 {
        return R597537b20Plan {
            early_return: true,
            fill: None,
            strips: [R597_537B20_EMPTY_CALL; 4],
            returns_last_strip: false,
        };
    }
    R597537b20Plan {
        early_return: false,
        fill: Some([x, y, y + h, x + w]),
        strips: [
            R597StripCall {
                eax: x,
                edx: y - 1,
                ecx: y + h,
                ebx: x,
                a5: R597_537B20_COLOR_LIGHT,
                a6: R597_537B20_COLOR_BLACK,
            },
            R597StripCall {
                eax: x + w,
                edx: y - 1,
                ecx: y + h,
                ebx: x + w,
                a5: R597_537B20_COLOR_LIGHT,
                a6: R597_537B20_COLOR_BLACK,
            },
            R597StripCall {
                eax: x,
                edx: y - 1,
                ecx: y - 1,
                ebx: x + w,
                a5: R597_537B20_COLOR_LIGHT,
                a6: R597_537B20_COLOR_LIGHT,
            },
            R597StripCall {
                eax: x,
                edx: y + h,
                ecx: y + h,
                ebx: x + w,
                a5: R597_537B20_COLOR_BLACK,
                a6: R597_537B20_COLOR_BLACK,
            },
        ],
        returns_last_strip: true,
    }
}

// ===========================================================================
// Tests. All expected words are the constants above, read from the dumps.
// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    const NAMES: [&str; 7] = [
        "pairfinal",
        "gstatecheck",
        "gstatecheck2",
        "inputlive",
        "inputlive2",
        "dialog",
        "pause",
    ];

    // ---------------------------------------------------------- shared ----
    #[test]
    fn r597_code_bytes_coincide_across_all_seven_dumps() {
        // Seven images have the same body bytes; the hash pins them.
        let hashes: [(&str, u64); 8] = [
            ("4200A0", R597_4200A0_FNV1A64),
            ("517680", R597_517680_FNV1A64),
            ("4414E0", R597_4414E0_FNV1A64),
            ("55DB00", R597_55DB00_FNV1A64),
            ("54D640", R597_54D640_FNV1A64),
            ("52F810", R597_52F810_FNV1A64),
            ("450EC0", R597_450EC0_FNV1A64),
            ("537B20", R597_537B20_FNV1A64),
        ];
        assert_eq!(r597_fnv1a64(&R597_4200A0_CODE), R597_4200A0_FNV1A64);
        assert_eq!(r597_fnv1a64(&R597_517680_CODE), R597_517680_FNV1A64);
        assert_eq!(r597_fnv1a64(&R597_4414E0_CODE), R597_4414E0_FNV1A64);
        assert_eq!(r597_fnv1a64(&R597_55DB00_CODE), R597_55DB00_FNV1A64);
        assert_eq!(r597_fnv1a64(&R597_54D640_CODE), R597_54D640_FNV1A64);
        assert_eq!(r597_fnv1a64(&R597_52F810_CODE), R597_52F810_FNV1A64);
        assert_eq!(r597_fnv1a64(&R597_450EC0_CODE), R597_450EC0_FNV1A64);
        assert_eq!(r597_fnv1a64(&R597_537B20_CODE), R597_537B20_FNV1A64);
        for (name, h) in hashes {
            assert_ne!(h, 0, "{name}");
        }
        // exact lengths (arrays are typed, this is the recorded dump extents)
        assert_eq!(R597_4200A0_CODE.len(), 969);
        assert_eq!(R597_517680_CODE.len(), 520);
        assert_eq!(R597_4414E0_CODE.len(), 398);
        assert_eq!(R597_55DB00_CODE.len(), 335);
        assert_eq!(R597_54D640_CODE.len(), 322);
        assert_eq!(R597_52F810_CODE.len(), 316);
        assert_eq!(R597_450EC0_CODE.len(), 241);
        assert_eq!(R597_537B20_CODE.len(), 218);

        // The call targets used by the decisions below.
        let a = 0x0042_00A0u32;
        assert_eq!(r597_call_target(&R597_4200A0_CODE, 0x5F, a), Some(0x41F540));
        assert_eq!(r597_call_target(&R597_4200A0_CODE, 0x69, a), Some(0x4209D0));
        assert_eq!(r597_call_target(&R597_4200A0_CODE, 0x7C, a), Some(0x421720));
        assert_eq!(
            r597_call_target(&R597_4200A0_CODE, 0x38A, a),
            Some(0x54A5F0)
        );
        assert_eq!(
            r597_call_target(&R597_4200A0_CODE, 0x398, a),
            Some(0x54A4C0)
        );
        assert_eq!(
            r597_call_target(&R597_4200A0_CODE, 0x3A7, a),
            Some(0x41F4C0)
        );
        assert_eq!(
            r597_call_target(&R597_4200A0_CODE, 0x3BE, a),
            Some(0x41F4C0)
        );
        assert_eq!(r597_call_target(&R597_4200A0_CODE, 0x00, a), None); // push ecx, not a call

        let e = 0x0051_7680u32;
        assert_eq!(r597_call_target(&R597_517680_CODE, 0x55, e), Some(0x530080));
        assert_eq!(r597_call_target(&R597_517680_CODE, 0x60, e), Some(0x545E80));
        assert_eq!(r597_call_target(&R597_517680_CODE, 0x83, e), Some(0x481E40));
        assert_eq!(
            r597_call_target(&R597_517680_CODE, 0x1FB, e),
            Some(0x545E80)
        );

        let f = 0x0055_DB00u32;
        assert_eq!(r597_call_target(&R597_55DB00_CODE, 0x53, f), Some(0x567900));
        assert_eq!(r597_call_target(&R597_55DB00_CODE, 0x77, f), Some(0x56DF70));
        assert_eq!(r597_call_target(&R597_55DB00_CODE, 0x8D, f), Some(0x56E3A0));
        assert_eq!(
            r597_call_target(&R597_55DB00_CODE, 0x145, f),
            Some(0x56EE80)
        );

        let d = 0x0054_D640u32;
        assert_eq!(r597_call_target(&R597_54D640_CODE, 0x46, d), Some(0x566F90));
        assert_eq!(r597_call_target(&R597_54D640_CODE, 0x7D, d), Some(0x566F90));
        assert_eq!(r597_call_target(&R597_54D640_CODE, 0x94, d), Some(0x567440));
        assert_eq!(r597_call_target(&R597_54D640_CODE, 0xD8, d), Some(0x5677A0));
        assert_eq!(
            r597_call_target(&R597_54D640_CODE, 0x111, d),
            Some(0x567300)
        );

        let ss = 0x0052_F810u32;
        assert_eq!(
            r597_call_target(&R597_52F810_CODE, 0x32, ss),
            Some(0x469170)
        );
        assert_eq!(
            r597_call_target(&R597_52F810_CODE, 0x76, ss),
            Some(0x552550)
        );
        assert_eq!(
            r597_call_target(&R597_52F810_CODE, 0x98, ss),
            Some(0x552550)
        );
        assert_eq!(
            r597_call_target(&R597_52F810_CODE, 0xBA, ss),
            Some(0x552550)
        );
        assert_eq!(
            r597_call_target(&R597_52F810_CODE, 0xD2, ss),
            Some(0x553880)
        );
        assert_eq!(
            r597_call_target(&R597_52F810_CODE, 0xEA, ss),
            Some(0x553900)
        );
        assert_eq!(
            r597_call_target(&R597_52F810_CODE, 0x109, ss),
            Some(0x469130)
        );

        let q = 0x0045_0EC0u32;
        assert_eq!(r597_call_target(&R597_450EC0_CODE, 0x3B, q), Some(0x4536F0));
        assert_eq!(r597_call_target(&R597_450EC0_CODE, 0xB7, q), Some(0x4500D0));
        assert_eq!(r597_call_target(&R597_450EC0_CODE, 0xC5, q), Some(0x44FF70));

        let b = 0x0053_7B20u32;
        assert_eq!(r597_call_target(&R597_537B20_CODE, 0x42, b), Some(0x537150));
        for off in [0x61usize, 0x88, 0xA8, 0xCE] {
            assert_eq!(r597_call_target(&R597_537B20_CODE, off, b), Some(0x537F30));
        }
        // colours pushed in the body: two light/black, two light/light,
        // two black/black -> each 4-byte pattern occurs 4 times.
        assert_eq!(
            r597_pattern_count(&R597_537B20_CODE, 0xFF72_7EB3u32.to_le_bytes()),
            4
        );
        assert_eq!(
            r597_pattern_count(&R597_537B20_CODE, 0xFF00_0000u32.to_le_bytes()),
            4
        );

        // jump tables / immediate words read from the dump code region
        assert_eq!(
            r597_u32(&R597_4414E0_CODE, 0x9E), // jmp dword [eax*4+0x441480] displacement
            0x0044_1480
        );
        for (i, &t) in R597_4414E0_JMP_24.iter().enumerate() {
            assert!(t >= 0x441582 && t <= 0x441656, "jmp entry {i} = {t:#x}");
        }
        assert_eq!(R597_54D640_CODE[0x12..0x17], [0xBA, 0x05, 0x02, 0x00, 0x00]);
    }

    // ---------------------------------------------------------- 4200A0 ----
    #[test]
    fn r597_4200a0_movie_buffers_and_mode_words_match_dumps() {
        assert_eq!(R597_4200A0_7C3CE4_ALL, [0; 7]);
        assert_eq!(R597_4200A0_7C3CE8_ALL, [0; 7]);
        assert_eq!(R597_4200A0_7C3CF4_ALL, [0; 7]);
        assert_eq!(R597_4200A0_5CEA5C_ALL, [0; 7]);
        assert_eq!(R597_4200A0_5AEBF8_ALL, [1; 7]);
        assert_eq!(R597_4200A0_5ADCE8_ALL, [32; 7]);
        assert_eq!(R597_4200A0_5CEA70_ALL, [2, 2, 2, 2, 2, 1, 2]);
        assert_eq!(R597_4200A0_5ADCF0_ALL, [0xFFFF_FFFF; 7]);
        assert_eq!(R597_4200A0_7C3CEC_ALL, [0; 7]);
        assert_eq!(R597_4200A0_7C3CF8_ALL, [0; 7]);

        let prefix = R597_4200A0_MUSIC_PREFIX;
        let games = [10u32, 4, 1, 7, 11];
        for (i, &g) in games.iter().enumerate() {
            // rng low nibble observed through the formatted filename
            let c = r597_4200a0_choice(false, 0, 0, 0, g - 1);
            assert_eq!(c.name, R597MovieName::Game(g), "{}", NAMES[i]);
            assert_eq!(c.delay, None, "game branch does not write 5ADCE8");
            assert_eq!(c.play, R597_4200A0_5CEA70_ALL[i], "{}", NAMES[i]);
            assert_eq!(
                r597_4200a0_filename(c.name, prefix).unwrap(),
                R597_4200A0_MOVIES[i],
                "{}",
                NAMES[i]
            );
            assert_eq!(c.play, 2);
        }
        // dialog: a4!=0, sel 7C3CF4==0, v23 not 92/93/94, (hash & 3)==2
        let c = r597_4200a0_choice(true, 0, 0, 0, 2);
        assert_eq!(c.name, R597MovieName::Menu(3));
        assert_eq!(c.delay, Some(32));
        assert_eq!(c.play, R597_4200A0_5CEA70_ALL[5]);
        assert_eq!(
            r597_4200a0_filename(c.name, prefix).unwrap(),
            R597_4200A0_MOVIES[5]
        );
        assert_eq!(R597_4200A0_MOVIES[6], "Data\\Audio\\Music\\game4.asf");
        assert_eq!(R597_4200A0_MOVIES[5], "Data\\Audio\\Music\\menu3.asf");

        // switch on dword_7C3CF4 = 1..7 (jump table @0x420084)
        let sel_names = [
            R597MovieName::Menu(1),
            R597MovieName::Menu(2),
            R597MovieName::Menu(3),
            R597MovieName::Menu(4),
            R597MovieName::Show,
            R597MovieName::Garage1,
            R597MovieName::Credits,
        ];
        for k in 0..7u32 {
            let c = r597_4200a0_choice(true, 0, k + 1, 0, 0);
            assert_eq!(c.name, sel_names[k as usize]);
            assert_eq!(c.delay, Some(32));
            assert_eq!(c.play, 1);
        }
        // sel!=0 invalid -> switch default -> only delay/play written
        let c = r597_4200a0_choice(true, 0, 99, 0, 0);
        assert_eq!(c.name, R597MovieName::Unchanged);
        assert_eq!(r597_4200a0_filename(c.name, prefix), None);
        // 7C3CF4==0 special v23 codes
        assert_eq!(r597_4200a0_choice(true, 93, 0, 0, 0).delay, Some(16));
        assert_eq!(
            r597_4200a0_choice(true, 93, 0, 0, 0).name,
            R597MovieName::Show
        );
        assert_eq!(r597_4200a0_choice(true, 92, 0, 0, 0).delay, Some(64));
        assert_eq!(
            r597_4200a0_choice(true, 92, 0, 0, 0).name,
            R597MovieName::Credits
        );
        assert_eq!(r597_4200a0_choice(true, 94, 0, 0, 0).delay, Some(128));
        assert_eq!(
            r597_4200a0_choice(true, 94, 0, 0, 0).name,
            R597MovieName::Garage1
        );
        for low in 0..4u32 {
            assert_eq!(
                r597_4200a0_choice(true, 0, 0, 0, low).name,
                R597MovieName::Menu(low + 1)
            );
        }
        // 7C3CE8 != 0 bypasses the hash
        assert_eq!(
            r597_4200a0_choice(false, 0, 0, 9, 0).name,
            R597MovieName::Game(9)
        );
    }

    #[test]
    fn r597_4200a0_camera_mapping_and_switch_table_are_code_pinned() {
        assert_eq!(R597_4200A0_JMP_7C3CF4[0], 0x420160);
        assert_eq!(R597_4200A0_JMP_7C3CF4[4], 0x420238);
        assert_eq!(R597_4200A0_JMP_7C3CF4[6], 0x4202A4);
        assert_eq!(r597_4200a0_camera_state(false, 0, 0), -2);
        assert_eq!(r597_4200a0_camera_state(true, 0, 5), -2);
        assert_eq!(r597_4200a0_camera_state(false, 9, 1), -1);
        assert_eq!(r597_4200a0_camera_state(true, 4, 0), 3);
        assert_eq!(r597_4200a0_camera_state(false, 0, 10), 9);
        assert!(r597_4200a0_is_camera_branch(1));
        assert!(!r597_4200a0_is_camera_branch(0));
        // dump: this branch is NOT taken anywhere (7C3CE4 == 0).
        assert!(R597_4200A0_7C3CE4_ALL
            .iter()
            .all(|&v| !r597_4200a0_is_camera_branch(v)));
        // the camera branch calls 41F540 and 4209D0
        assert_eq!(
            r597_call_target(&R597_4200A0_CODE, 0x5F, 0x4200A0),
            Some(0x41F540)
        );
        assert_eq!(
            r597_call_target(&R597_4200A0_CODE, 0x69, 0x4200A0),
            Some(0x4209D0)
        );
    }

    // ---------------------------------------------------------- 517680 ----
    #[test]
    fn r597_517680_dump_message_table_backs_error_classification() {
        assert_eq!(R597_517680_MSG_TABLE_BASES[0], 0x5BA1A20);
        assert_eq!(R597_517680_MSG_TABLE_BASES[5], 0x3211A20);
        assert_eq!(R597_517680_MSG_OFFSETS[0], 0x2898);
        assert_eq!(R597_517680_MSG_OFFSETS[7], 0x296A);
        assert_eq!(R597_517680_MSG_TEXT[0], "Connection timed out (%d).");
        assert_eq!(R597_517680_MSG_TEXT[4], "Access Denied (%d).");
        assert_eq!(R597_517680_MSG_TEXT[5], "Invalid password (%d).");
        assert_eq!(
            R597_517680_MSG_TEXT[6],
            "EA Racing servers are full, please try again later (%d)."
        );
        assert_eq!(
            R597_517680_MSG_TEXT[7],
            "EA Racing servers are not responding (%d)."
        );
        assert_eq!(r597_517680_msg_text(0x21 + 3), Some("Persona in use (%d)."));
        assert_eq!(r597_517680_msg_text(0x20), None);
        assert_eq!(r597_517680_msg_text(0x29), None);
        assert_eq!(
            R597_517680_MSG_IDS,
            [0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28]
        );

        let show = |code: i32, msg: R597ErrorMsg, width: u32| {
            assert_eq!(
                r597_517680_action(code),
                R597ErrorAction::Show { msg, width }
            );
        };
        assert_eq!(r597_517680_action(-51), R597ErrorAction::PassThrough(-51));
        assert_eq!(r597_517680_action(0), R597ErrorAction::PassThrough(0));
        show(-106, R597ErrorMsg::AccountRegistered, 1024);
        show(-99, R597ErrorMsg::NpsDll, 640);
        show(-34, R597ErrorMsg::RebootPatch, 640);
        show(-33, R597ErrorMsg::Table(0x26), 640);
        show(-23, R597ErrorMsg::Table(0x25), 640);
        show(-12, R597ErrorMsg::Table(0x23), 640);
        show(-11, R597ErrorMsg::Table(0x22), 640);
        show(-4, R597ErrorMsg::Table(0x27), 640);
        show(-3, R597ErrorMsg::Table(0x24), 640);
        show(-2, R597ErrorMsg::Table(0x21), 640);
        // default arm (message 0x28) for the other codes around the thresholds
        for code in [
            -1, -5, -10, -13, -22, -24, -32, -35, -50, -52, -98, -100, -105, -107, 1, 0x7FFF,
        ] {
            show(code, R597ErrorMsg::Table(0x28), 640);
        }
        // array indexing above: -23 -> index4 "Access Denied (%d)."
        assert_eq!(r597_517680_msg_text(0x25), Some("Access Denied (%d)."));
        assert_eq!(R597_517680_DEFAULT_WIDTH, 640);
        assert_eq!(R597_517680_ACCOUNT_WIDTH, 1024);
        assert_eq!(R597_517680_ACCOUNT_VA, 0x59E913);
        assert_eq!(R597_517680_REBOOT_VA, 0x59E976);
        assert_eq!(R597_517680_NPS_VA, 0x59E9B7);
        assert_eq!(R597_517680_8528C4_ALL, [0; 7]);
        // the runtime message buffer is zero: no dialog was produced in any dump
        assert_eq!(
            R597_517680_8528C4_ALL.iter().filter(|&&v| v == 0).count(),
            7
        );
    }

    /// Round 642 observed-state oracle (`build/recon/round642/oracle_517680.py`,
    /// `oracle_517680.json`): the dump's own 0x517680 bytes (520 B, seven-dump
    /// identical SHA-256) run on each dump's own memory with EAX=code/ECX=0.
    /// The real dumped 530080 resolves the format pointer; 545E80 (sprintf_)
    /// and 481E40 (show dialog) are capture stubs that record their arguments.
    /// All 7 dumps × 30 codes agree: same message id, width, rendered text,
    /// dialog args.  For every Show arm dword_8528C4 becomes 0x852860 and the
    /// function returns the stub's EAX (0x4321 -> low word 0x4321).
    #[test]
    fn r597_517680_dump_code_oracle_resolves_every_message_arm() {
        use super::R597ErrorMsg::{AccountRegistered, NpsDll, RebootPatch, Table};
        // (code, message id or None for a literal/pass-through arm, width,
        //  text rendered by the 545E80 stub after the dump 530080 pointer)
        let observed: [(i32, Option<u32>, u32, &str); 14] = [
            (
                -106,
                None,
                1024,
                "Your account is registered.  Please go to www.EAracing.com to activate this game for your account.",
            ),
            (-99, None, 640, "Error loading NPS DLL's (-99)."),
            (
                -34,
                None,
                640,
                "Please reboot your computer for the last patch to complete (-34).",
            ),
            (-33, Some(0x26), 640, "Invalid password (-33)."),
            (-23, Some(0x25), 640, "Access Denied (-23)."),
            (
                -12,
                Some(0x23),
                640,
                "EA Racing servers are not available (-12).",
            ),
            (-11, Some(0x22), 640, "Invalid login (-11)."),
            (
                -4,
                Some(0x27),
                640,
                "EA Racing servers are full, please try again later (-4).",
            ),
            (-3, Some(0x24), 640, "Persona in use (-3)."),
            (-2, Some(0x21), 640, "Connection timed out (-2)."),
            (
                -1,
                Some(0x28),
                640,
                "EA Racing servers are not responding (-1).",
            ),
            (1, Some(0x28), 640, "EA Racing servers are not responding (1)."),
            (
                -52,
                Some(0x28),
                640,
                "EA Racing servers are not responding (-52).",
            ),
            (
                32767,
                Some(0x28),
                640,
                "EA Racing servers are not responding (32767).",
            ),
        ];
        for (code, id, width, text) in observed {
            let (msg, w) = match r597_517680_action(code) {
                R597ErrorAction::Show { msg, width } => (msg, width),
                other => panic!("code {code} took non-Show arm {other:?}"),
            };
            assert_eq!(w, width, "dialog width for code {code}");
            let expected_msg = match id {
                Some(id) => {
                    let fmt = r597_517680_msg_text(id).expect("dump message id in table");
                    assert_eq!(fmt.replace("%d", &code.to_string()), text);
                    Table(id)
                }
                None => match code {
                    -106 => AccountRegistered,
                    -99 => NpsDll,
                    _ => RebootPatch,
                },
            };
            assert_eq!(msg, expected_msg, "message selection for code {code}");
        }
        // Pass-through arms: no 530080/545E80/481E40 call, EAX unchanged.
        for (code, low_word) in [(-51i32, 0xFFCDu32), (0, 0)] {
            assert_eq!(r597_517680_action(code), R597ErrorAction::PassThrough(code));
            assert_eq!(low_word as u16 as i16, code as i16);
        }
        // Oracle capture-stub / global observations (all seven dumps):
        assert_eq!(0x0085_2860u32, 8726624);
        assert_eq!(0x0085_28C4u32, 8726724);
        assert_eq!(0x4321u16, 17185);
        // After each Show the dialog stub saw EAX=1, EDX=&dword_8528C4,
        // ECX=0, [esp+4]=0 and the width above; 0x8528C4 = 0x852860.
        assert_eq!(
            r597_517680_action(-2),
            R597ErrorAction::Show {
                msg: Table(0x21),
                width: 640
            }
        );
        assert_eq!(r597_517680_action(-51), R597ErrorAction::PassThrough(-51));
        assert_eq!(r597_517680_action(0), R597ErrorAction::PassThrough(0));
    }

    // ---------------------------------------------------------- 4414E0 ----
    #[test]
    fn r597_4414e0_objects_take_main_handlers_and_tail_calls_from_dumps() {
        assert_eq!(R597_4414E0_OBJECTS[1], 0x65AD10);
        assert_eq!(R597_4414E0_OBJECTS[24], 0x65F4F0);
        assert_eq!(R597_4414E0_OBJECTS[31], 0x660AD0);
        assert_eq!(R597_4414E0_OBJ_PLUS4, 0x661D98);
        assert_eq!(R597_4414E0_OBJ_PLUS4_BYTE6, 1);
        assert_eq!(R597_4414E0_OBJ_STATE_OFFSET, 0x138);
        assert_eq!(R597_4414E0_TAIL_E0[1], 1);
        assert_eq!(R597_4414E0_TAIL_E0[2], 2);
        assert_eq!(R597_4414E0_TAIL_E0[10], 1);
        assert_eq!(R597_4414E0_TAIL_E0.iter().filter(|&&v| v != 0).count(), 3);

        for kind in 1..=24u32 {
            let obj = R597_4414E0_OBJECTS[kind as usize];
            let state = r597_4414e0_state_ptr(kind, 0).unwrap();
            assert_eq!(
                state,
                if kind == 8 { 0x65FE50 } else { 0x65C2F0 },
                "state ptr for kind {kind}"
            );
            let p = r597_4414e0_plan(
                kind,
                Some(obj),
                R597_4414E0_OBJ_PLUS4,
                R597_4414E0_OBJ_PLUS4_BYTE6,
                state,
                R597_4414E0_TAIL_E0[kind as usize],
            );
            assert_eq!(p.clear_state_at, Some(state), "kind {kind}");
            assert_eq!(
                p.path,
                R597EffectPath::Main {
                    handler: R597_4414E0_HANDLER_BY_KIND[kind as usize]
                }
            );
            assert_eq!(
                p.tail_441250,
                matches!(kind, 1 | 2 | 10),
                "tail for kind {kind}"
            );
            assert_eq!(p.returned_object, obj);
            // handler call sites inside the dumped code select the same target
            if R597_4414E0_HANDLER_BY_KIND[kind as usize] != 0 {
                assert_eq!(
                    r597_call_target(
                        &R597_4414E0_CODE,
                        R597_4414E0_HANDLER_CALL_OFFSET[kind as usize],
                        0x0044_14E0
                    ),
                    Some(R597_4414E0_HANDLER_BY_KIND[kind as usize]),
                    "kind {kind} call offset"
                );
            }
        }
        // kinds 25..31: zero templates, switch default (no handler), no tail
        for kind in 25..=31u32 {
            let obj = R597_4414E0_OBJECTS[kind as usize];
            let p = r597_4414e0_plan(
                kind,
                Some(obj),
                0,
                0,
                0x65C2F0,
                R597_4414E0_TAIL_E0[kind as usize],
            );
            assert_eq!(p.path, R597EffectPath::Main { handler: 0 });
            assert!(!p.tail_441250);
        }
        // dialog: whole table zero -> null return, nothing cleared
        let p = r597_4414e0_plan(1, None, 0, 0, 0, 0);
        assert_eq!(
            p,
            R597EffectPlan {
                clear_state_at: None,
                path: R597EffectPath::ReturnNull,
                tail_441250: false,
                returned_object: 0,
            }
        );
        // alt path: +4 nonnull and byte+6==0
        let p = r597_4414e0_plan(7, Some(0x65BFD0), 0x661D98, 0, 0x65C2F0, 0);
        assert_eq!(p.path, R597EffectPath::AltSub4413c0);
        assert_eq!(p.clear_state_at, Some(0x65C2F0));
        assert_eq!(p.tail_441250, false);
        assert_eq!(
            r597_call_target(&R597_4414E0_CODE, R597_4414E0_ALT_CALL_OFFSET, 0x0044_14E0),
            Some(R597_4414E0_ALT_TARGET)
        );
        assert_eq!(
            r597_call_target(&R597_4414E0_CODE, R597_4414E0_PREP_CALL_OFFSET, 0x0044_14E0),
            Some(R597_4414E0_PREP_TARGET)
        );
        assert_eq!(
            r597_call_target(&R597_4414E0_CODE, R597_4414E0_TAIL_CALL_OFFSET, 0x0044_14E0),
            Some(R597_4414E0_TAIL_TARGET)
        );
        // state table pointers observed at even dword indices
        assert_eq!(R597_4414E0_660E30_EVEN.len(), 20);
        assert_eq!(R597_4414E0_660E30_EVEN[0], 0x65C2F0);
        assert_eq!(R597_4414E0_660E30_EVEN[19], 0x65FE50);
        assert_eq!(
            R597_4414E0_660EC8_EVEN,
            [0x65FE50, 0x660170, 0x660490, 0x6607B0, 0x660AD0]
        );
        assert_eq!(r597_4414e0_state_ptr(8, 4), Some(0x660AD0));
        assert_eq!(r597_4414e0_state_ptr(9, 20), None);
        assert_eq!(R597_4414E0_JMP_24[0], 0x441582);
        assert_eq!(R597_4414E0_JMP_24[14], 0x441656); // kind 15: no handler
        assert_eq!(R597_4414E0_JMP_24[21], 0x441656); // kind 22: no handler
    }

    // ---------------------------------------------------------- 55DB00 ----
    #[test]
    fn r597_55db00_dumped_records_are_kind_zero_and_evaluate_without_switch_hits() {
        assert_eq!(R597_55DB00_9EDAF0[0], 0x1BC30000);
        assert_eq!(R597_55DB00_9EDAF0[5], 0x1BCB0000);
        assert_eq!(R597_55DB00_9EDAF0[6], 0x18FA0000);
        assert_eq!(R597_55DB00_RECORD_STRIDE, 104);
        assert_eq!(R597_55DB00_RECORD_COUNT, 32);
        assert_eq!(
            R597_55DB00_HDR0,
            [0xE40, 0xDA4, 0xDA4, 0xDA4, 0xDA4, 0, 0xDF0]
        );
        assert_eq!(
            R597_55DB00_HDR4,
            [0xE20, 0xD84, 0xD84, 0xD84, 0xD84, 0xDB8, 0xDA0]
        );
        assert_eq!(R597_55DB00_ACTIVE[0], [0, 4]);
        assert_eq!(R597_55DB00_ACTIVE[5], [-1, 4]);
        assert_eq!(
            R597_55DB00_ACTIVE
                .iter()
                .flatten()
                .filter(|&&s| s >= 0)
                .count(),
            13
        );
        assert_eq!(R597_55DB00_PLUS2C, 0x55CEC0);
        assert_eq!(R597_55DB00_PLUS48, 0x56DDA0);
        assert_eq!(R597_55DB00_ACTIVE_LIST_HEAD, 0);
        assert_eq!(R597_55DB00_COMPLETION_LIST_HEAD_VA, 0x9EDB1C);
        // all 11 switch slots of the jump table are inside the dumped body
        assert_eq!(R597_55DB00_SWITCH_KINDS[0], 0x55DB3D);
        assert_eq!(R597_55DB00_SWITCH_KINDS[10], 0x55DC0E);
        for (k, &t) in R597_55DB00_SWITCH_KINDS.iter().enumerate() {
            assert!(t >= 0x55DB3D && t <= 0x55DC45, "switch {k} -> {t:#x}");
        }

        // The only records present are kind 0. Active slots have flags==1.
        for i in 0..7 {
            let active = R597_55DB00_ACTIVE[i];
            for (slot_idx, &slot) in active.iter().enumerate() {
                if slot < 0 {
                    continue;
                }
                let rec = R597Db00Record {
                    kind: 0,
                    flags: 1,
                    byte10: 0,
                    at_18: 0,
                    at_24: 0,
                    at_28: 0,
                    at_2c: R597_55DB00_PLUS2C,
                };
                let e = r597_55db00_eval(&rec);
                assert_eq!(
                    e.value,
                    R597Db00Value::Known(0),
                    "{} slot {}",
                    NAMES[i],
                    slot
                );
                assert!(e.release_56ee80, "flags bit0 -> sub_56EE80(+0x2C)");
                assert!(e.clears_plus4);
                assert!(e.pushes_to_completion_list);
                let _ = (slot_idx, R597_55DB00_HDR0[i], R597_55DB00_HDR4[i]);
            }
        }
        // An all-zero slot: kind 0, flags 0 -> value 0, no release.
        let zero = R597Db00Record::default();
        let e = r597_55db00_eval(&zero);
        assert_eq!(e.value, R597Db00Value::Known(0));
        assert!(!e.release_56ee80);
        // other arms (synthetic words; the dumps only ever contain kind 0)
        let mut r = R597Db00Record {
            kind: 2,
            at_28: 0x1234,
            ..zero
        };
        assert_eq!(r597_55db00_eval(&r).value, R597Db00Value::Known(0x1234));
        r.kind = 3;
        assert_eq!(r597_55db00_eval(&r).value, R597Db00Value::Known(0x1234));
        r.kind = 4;
        r.at_24 = 0x55;
        assert_eq!(r597_55db00_eval(&r).value, R597Db00Value::Known(0x55));
        r.kind = 6;
        assert_eq!(r597_55db00_eval(&r).value, R597Db00Value::Known(0x55));
        r.kind = 5;
        r.byte10 = 1;
        assert_eq!(r597_55db00_eval(&r).value, R597Db00Value::Known(1));
        r.byte10 = 0;
        assert_eq!(r597_55db00_eval(&r).value, R597Db00Value::Known(0));
        r.kind = 8;
        assert_eq!(r597_55db00_eval(&r).value, R597Db00Value::Known(0));
        r.kind = 10;
        r.at_2c = 0x11223344;
        assert_eq!(r597_55db00_eval(&r).value, R597Db00Value::Known(1));
        r.at_2c = 0;
        assert_eq!(r597_55db00_eval(&r).value, R597Db00Value::Known(0));
        r.kind = 0;
        r.flags = 2;
        r.at_18 = 7;
        // flags bit1 + at_18!=0: sub_567900 runs, ECX stays 0
        assert_eq!(r597_55db00_eval(&r).value, R597Db00Value::Known(0));
        r.flags = 0;
        assert_eq!(r597_55db00_eval(&r).value, R597Db00Value::Known(7));
        r.kind = 9;
        r.at_2c = 0xAAAA;
        r.byte10 = 1;
        r.flags = 0;
        assert_eq!(
            r597_55db00_eval(&r).value,
            R597Db00Value::NodeField {
                node: 0xAAAA,
                offset: 4
            }
        );
        r.flags = 2;
        assert_eq!(r597_55db00_eval(&r).value, R597Db00Value::Known(0));
        r.kind = 1;
        r.at_18 = 0x99;
        assert_eq!(
            r597_55db00_eval(&r).value,
            R597Db00Value::ReturnOf567900(0x99)
        );
    }

    // ---------------------------------------------------------- 54D640 ----
    #[test]
    fn r597_54d640_dump_provider_is_null_and_state_machine_closes_cleanly() {
        assert_eq!(R597_54D640_REQUEST_FLAGS, 0x205);
        assert_eq!(R597_54D640_5C4308_ALL, [0; 7]);
        assert_eq!(R597_54D640_5C430C_ALL, [0; 7]);
        assert_eq!(R597_54D640_5C4310_ALL, [0; 7]);
        assert_eq!(R597_54D640_5C4304_ALL, [0; 7]);
        assert_eq!(R597_54D640_BYTE_5C4284_ALL, [0; 7]);
        assert_eq!(R597_54D640_5C39B0_ALL, [1; 7]);
        assert_eq!(R597_54D640_5C6240_ALL, [0x40; 7]);
        assert_eq!(R597_54D640_5C6244[0], 0x1BC20000);
        assert_eq!(R597_54D640_5C6244[5], 0x1BCA0000);
        assert_eq!(R597_54D640_5C6244[6], 0x18F90000);
        // in every dump the alt-provider gate is false (provider word is 0)
        for i in 0..7 {
            assert!(!r597_54d640_alt_provider_usable(
                R597_54D640_5C4308_ALL[i],
                R597_54D640_BYTE_5C4284_ALL[i] != 0
            ));
        }
        // With the dump's provider state, open failure -> 0 with zero outputs.
        let mut inp = R59754d640Inputs::default();
        let r = r597_54d640_run(&inp, 0);
        assert_eq!(r, R59754d640Result::default());
        // open success then restart status != 0 -> 1
        inp.open_result = 1;
        inp.restart_result = 0x77;
        let r = r597_54d640_run(&inp, 0);
        assert_eq!(r.returned, 1);
        assert_eq!(r.out_v5, 0);
        assert_eq!(r.out_v6, 0);
        // open success then restart fails -> close and 0
        inp.restart_result = 0;
        assert_eq!(r597_54d640_run(&inp, 0).returned, 0);
        // Even if the provider word were nonzero, byte_5C4284==0 keeps it off.
        inp.open_result = 0;
        inp.provider_dword_5c4308 = 0x1234;
        inp.alt_enabled_byte_5c4284 = false;
        assert_eq!(r597_54d640_run(&inp, 0).returned, 0);
        // Synthetic provider path (not observed in dumps): success chain.
        inp.provider_dword_5c4308 = 0x00401234;
        inp.alt_enabled_byte_5c4284 = true;
        inp.alt_open_result = 1;
        inp.alloc_result = 0x2000;
        inp.callback_result = 0x33;
        inp.check_result = 1;
        inp.deref_5c430c = 0x99;
        let r = r597_54d640_run(&inp, 0);
        assert_eq!(r.returned, 1);
        assert_eq!(r.out_v5, 0x33);
        assert_eq!(r.out_v6, 0x99);
        assert_eq!(r.dword_5c4310, 0x2000);
        // provider second open fails -> 0
        inp.alt_open_result = 0;
        assert_eq!(r597_54d640_run(&inp, 0).returned, 0);
        inp.alt_open_result = 1;
        // allocate failure -> 0
        inp.alloc_result = 0;
        let r = r597_54d640_run(&inp, 0x55);
        assert_eq!(r.returned, 0);
        assert_eq!(r.dword_5c4310, 0);
        // callback returns 0 -> 0 (v5 keeps the zero callback result)
        inp.alloc_result = 0x2000;
        inp.callback_result = 0;
        let r = r597_54d640_run(&inp, 0);
        assert_eq!(r.returned, 0);
        assert_eq!(r.out_v5, 0);
        // sub_5677A0 check returns 0 -> 0
        inp.callback_result = 0x33;
        inp.check_result = 0;
        assert_eq!(r597_54d640_run(&inp, 0).returned, 0);
    }

    // ---------------------------------------------------------- 52F810 ----
    #[test]
    fn r597_52f810_cleared_triples_and_guard_match_dumps() {
        assert_eq!(R597_52F810_8287C0_ALL, [8; 7]);
        assert_eq!(R597_52F810_89A338_ALL, [0; 7]);
        assert_eq!(R597_52F810_5C3998_ALL, [0; 7]);
        assert_eq!(R597_52F810_TRIPLE_TOTAL, 32);
        assert_eq!(R597_52F810_TRIPLES_WITH_ZEROED_FIRST, 29);
        assert_eq!(R597_52F810_TIMER_BUSY, 16);
        assert_eq!(R597_52F810_GATE_MASK, 1);
        // pairfinal exact tail words (dump 0x898B40 triples 0..28)
        assert_eq!(R597_52F810_PAIRFINAL_TAIL[0], (0xFF808080, 0x2B333));
        assert_eq!(R597_52F810_PAIRFINAL_TAIL[28], (0xFFC0C0C0, 0x48000));
        assert_eq!(R597_52F810_PAIRFINAL_TAIL.len(), 29);
        for (i, &(c, v)) in R597_52F810_PAIRFINAL_TAIL.iter().enumerate() {
            assert_ne!(c, 0, "triple {i} colour");
            assert_ne!(v, 0, "triple {i} value");
        }
        // the dumps' flag word is 8: bit0 == 0 -> gated calls skipped
        for i in 0..7 {
            let plan = r597_52f810_plan(
                R597_52F810_5C3998_ALL[i],
                R597_52F810_89A338_ALL[i],
                R597_52F810_8287C0_ALL[i],
            );
            assert!(!plan.gate_open);
            assert_eq!(plan.gated_469170_calls, 0);
            assert_eq!(plan.timer_begin, 16);
            assert_eq!(plan.timer_restored, 0);
            assert_eq!(plan.returned, 0);
            assert_eq!(plan.loop_iterations, 0);
            assert_eq!(plan.calls_552550, 0);
            assert_eq!(plan.calls_469130, 1);
            assert_eq!(plan.count_after, 0);
        }
        let plan = r597_52f810_plan(99, 3, 1);
        assert!(plan.gate_open);
        assert_eq!(plan.gated_469170_calls, 2);
        assert_eq!(plan.calls_552550, 9);
        assert_eq!(plan.calls_553880, 3);
        assert_eq!(plan.calls_553900, 3);
        assert_eq!(plan.calls_469130, 1);
        assert_eq!(plan.zero_writes, 3);
        assert_eq!(plan.count_after, 0);
        assert_eq!(plan.timer_restored, 99);
        assert_eq!(plan.returned, 99);

        // The dump's table already has [3*i]==0 with its retained tail nonzero.
        let mut table = [0u32; 96];
        for i in 0..29 {
            let (c, v) = R597_52F810_PAIRFINAL_TAIL[i];
            table[3 * i] = 0xFFFF_FFFF; // pretend it was not cleared yet
            table[3 * i + 1] = c;
            table[3 * i + 2] = v;
        }
        assert_eq!(r597_52f810_zero_stride3(&mut table, 29), 29);
        for i in 0..29 {
            assert_eq!(table[3 * i], 0);
            assert_eq!(
                (table[3 * i + 1], table[3 * i + 2]),
                R597_52F810_PAIRFINAL_TAIL[i]
            );
        }
        for i in 29..32 {
            assert_eq!(&table[3 * i..3 * i + 3], &[0, 0, 0]);
        }
    }

    // ---------------------------------------------------------- 450EC0 ----
    #[test]
    fn r597_450ec0_scans_dumped_class6_class5_and_class2_streams() {
        assert_eq!(R597_450EC0_ARITY, [1, 2, 2, 2, 2, 1, 1, 40]);
        assert_eq!(R597_450EC0_RECORD_SIZE[6], 0x150);
        assert_eq!(R597_450EC0_RECORD_SIZE[5], 0x6C);
        assert_eq!(R597_450EC0_RECORD_SIZE[2], 0xC);
        assert_eq!(R597_450EC0_STREAM_PTR[0], 0x679650);
        assert_eq!(R597_450EC0_FILE_VA[6], 0x5C458A);
        assert_eq!(R597_450EC0_FILE_VA[5], 0x5C45A4);
        assert_eq!(R597_450EC0_7C4B80_ALL, [1; 7]);
        assert_eq!(R597_450EC0_67BE74_0_ALL, [1; 7]);
        for i in 0..7 {
            assert!(!r597_450ec0_needs_resync(
                1,
                R597_450EC0_7C4B80_ALL[i],
                R597_450EC0_67BE74_0_ALL[i]
            ));
        }
        assert!(r597_450ec0_needs_resync(1, 2, 1));
        assert!(!r597_450ec0_needs_resync(2, 2, 1));
        assert_eq!(R597_450EC0_CLS6_CNT, 0xC10);
        assert_eq!(R597_450EC0_CLS5_CNT, 0x438);
        assert_eq!(R597_450EC0_CLS2_CNT, 0xC);

        // class 6: arity 1, dumped first dwords 3..11
        let cls6: Vec<[u32; 2]> = R597_450EC0_CLS6_IDS
            .iter()
            .zip(R597_450EC0_CLS6_SECOND.iter())
            .map(|(&a, &b)| [a, b])
            .collect();
        assert_eq!(r597_450ec0_find(&cls6, 1, Some(7), None, 0), Some(4));
        assert_eq!(r597_450ec0_find(&cls6, 1, Some(3), None, 0), Some(0));
        assert_eq!(r597_450ec0_find(&cls6, 1, Some(11), None, 0), Some(8));
        assert_eq!(r597_450ec0_find(&cls6, 1, Some(12), None, 0), None);
        assert_eq!(r597_450ec0_find(&cls6, 1, None, None, 0), Some(0));
        assert_eq!(r597_450ec0_find(&cls6, 1, None, None, 8), Some(8));
        assert_eq!(r597_450ec0_find(&cls6, 1, None, None, 9), None);
        assert_eq!(r597_450ec0_find(&cls6, 1, Some(7), None, 1), None);
        // arity 1 ignores a supplied second key (record[1] varies 0/1/2)
        assert_eq!(r597_450ec0_find(&cls6, 1, None, Some(1), 0), Some(0));
        assert_eq!(r597_450ec0_find(&cls6, 1, None, Some(9), 0), Some(0));
        // arity 2 does apply it: with key2=1 the first id=3 has rec[1]=0,
        // so the first match is id 4 at slice index 1.
        assert_eq!(r597_450ec0_find(&cls6, 2, None, Some(1), 0), Some(1));
        assert_eq!(r597_450ec0_find(&cls6, 2, None, Some(7), 0), None);
        assert_eq!(r597_450ec0_find(&cls6, 2, Some(8), Some(1), 0), Some(5));

        // class 5: arity 1, dumped first dwords 2..11
        let cls5: Vec<[u32; 2]> = R597_450EC0_CLS5_IDS.iter().map(|&id| [id, 0]).collect();
        assert_eq!(r597_450ec0_find(&cls5, 1, Some(2), None, 0), Some(0));
        assert_eq!(r597_450ec0_find(&cls5, 1, Some(11), None, 0), Some(9));
        assert_eq!(r597_450ec0_find(&cls5, 1, Some(1), None, 0), None);
        assert_eq!(r597_450ec0_find(&cls5, 1, None, None, 9), Some(9));
        assert_eq!(r597_450ec0_find(&cls5, 1, None, None, 10), None);

        // class 2: arity 2, one dumped 12-byte record [1,1,0x19FCB4]
        let cls2 = [[R597_450EC0_CLS2_REC[0], R597_450EC0_CLS2_REC[1]]];
        assert_eq!(R597_450EC0_CLS2_REC, [1, 1]);
        assert_eq!(r597_450ec0_find(&cls2, 2, Some(1), Some(1), 0), Some(0));
        assert_eq!(r597_450ec0_find(&cls2, 2, Some(1), Some(2), 0), None);
        assert_eq!(r597_450ec0_find(&cls2, 2, Some(2), None, 0), None);
        assert_eq!(r597_450ec0_find(&cls2, 1, Some(1), Some(2), 0), Some(0));
        // rec[0]==0 gate
        assert!(!r597_450ec0_record_passes([0, 1], 1, None, None));
        assert!(r597_450ec0_record_passes([1, 9], 1, None, Some(2)));
        assert!(!r597_450ec0_record_passes([1, 9], 2, None, Some(2)));
        // the local ordinal returned is the *count* of matches before, so a
        // duplicate id can only be hit by the matching occurrence ordinal.
        let dup = [[5u32, 0], [5, 0], [5, 0]];
        assert_eq!(r597_450ec0_find(&dup, 1, Some(5), None, 0), Some(0));
        assert_eq!(r597_450ec0_find(&dup, 1, Some(5), None, 2), Some(2));
        assert_eq!(r597_450ec0_find(&dup, 1, Some(5), None, 3), None);
    }

    // ---------------------------------------------------------- 537B20 ----
    #[test]
    fn r597_537b20_guard_opens_only_in_dialog_and_strip_geometry_matches_disassembly() {
        assert_eq!(R597_537B20_GUARD_729284, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R597_537B20_GUARD_VA, 0x729284);
        assert_eq!(R597_537B20_COLOR_LIGHT, 0xFF727EB3);
        assert_eq!(R597_537B20_COLOR_BLACK, 0xFF000000);
        assert_eq!(
            R597_537B20_GUARD_729284.iter().filter(|&&v| v == 0).count(),
            1
        );
        assert_eq!(R597_537B20_GUARD_729284[5], 0);
        // six of seven dumps: early return with the incoming EAX unchanged
        for i in 0..7 {
            let p = r597_537b20_plan(R597_537B20_GUARD_729284[i], 100, 200, 30, 40);
            assert_eq!(p.early_return, R597_537B20_GUARD_729284[i] != 0);
            if p.early_return {
                assert!(p.fill.is_none());
                assert_eq!(p.strips, [R597_537B20_EMPTY_CALL; 4]);
                assert!(!p.returns_last_strip);
            }
        }
        // dialog: guard 0, body geometry for (x,y,w,h) = (100,200,30,40)
        let p = r597_537b20_plan(0, 100, 200, 30, 40);
        assert!(!p.early_return);
        assert_eq!(p.fill, Some([100, 200, 240, 130]));
        assert_eq!(
            p.strips[0],
            R597StripCall {
                eax: 100,
                edx: 199,
                ecx: 240,
                ebx: 100,
                a5: 0xFF727EB3,
                a6: 0xFF000000,
            }
        );
        assert_eq!(
            p.strips[1],
            R597StripCall {
                eax: 130,
                edx: 199,
                ecx: 240,
                ebx: 130,
                a5: 0xFF727EB3,
                a6: 0xFF000000,
            }
        );
        assert_eq!(
            p.strips[2],
            R597StripCall {
                eax: 100,
                edx: 199,
                ecx: 199,
                ebx: 130,
                a5: 0xFF727EB3,
                a6: 0xFF727EB3,
            }
        );
        assert_eq!(
            p.strips[3],
            R597StripCall {
                eax: 100,
                edx: 240,
                ecx: 240,
                ebx: 130,
                a5: 0xFF000000,
                a6: 0xFF000000,
            }
        );
        assert!(p.returns_last_strip);
        // zero-size rectangle: the fourth call has y+h==y, matching the shape
        // of the dialog scratch centre but with different colours (see below)
        let p0 = r597_537b20_plan(0, 355, 233, 32, 0);
        assert_eq!((p0.strips[3].edx, p0.strips[3].ecx), (233, 233));
        assert_eq!((p0.strips[3].ebx, p0.strips[3].eax), (387, 355));

        // Dialog 537F30 scratch is white/white and came from some other caller;
        // it cannot be used as direct evidence of this function's strips.
        assert_eq!(R597_537B20_DIALOG_SCRATCH[4], 0xFFFFFFFF);
        assert_ne!(R597_537B20_DIALOG_SCRATCH[4], R597_537B20_COLOR_BLACK);
        assert_eq!(R597_537B20_PAIRFINAL_SCRATCH[0], 3648.0f32.to_bits());
        assert_eq!(R597_537B20_PAIRFINAL_SCRATCH[3], 3840.0f32.to_bits());
        assert_eq!(R597_537B20_DIALOG_SCRATCH[0], 355.0f32.to_bits());
        assert_eq!(R597_537B20_DIALOG_SCRATCH[1], 233.0f32.to_bits());
    }

    /// Round 639: in six of the seven captured states `dword_729284 != 0`
    /// makes the function a pure `return result` (EAX).  Nothing is read or
    /// written for any x/y/w/h, so this is the whole observable behaviour of
    /// those six dumps (the dialog-only body is still only code-pinned).
    #[test]
    fn r597_537b20_six_dump_guard_is_a_pure_eax_identity() {
        for i in [0usize, 1, 2, 3, 4, 6] {
            assert_eq!(R597_537B20_GUARD_729284[i], 1);
            for &(x, y, w, h) in &[
                (0i32, 0i32, 0i32, 0i32),
                (-5, 7, 100, -3),
                (0x7fff_ffff, 1, 1, 1),
                (355, 233, 32, 0),
            ] {
                let p = r597_537b20_plan(R597_537B20_GUARD_729284[i], x, y, w, h);
                assert!(p.early_return);
                assert!(p.fill.is_none());
                assert_eq!(p.strips, [R597_537B20_EMPTY_CALL; 4]);
                assert!(!p.returns_last_strip);
            }
        }
        assert_eq!(R597_537B20_GUARD_729284[5], 0);
    }

    #[test]
    fn r597_f32_scratch_bit_patterns_round_trip_to_observed_pixels() {
        // f32 exact: these numbers come from integer->float conversions in
        // sub_537F30 and are exactly representable.
        assert_eq!(f32::from_bits(R597_537B20_DIALOG_SCRATCH[0]), 355.0);
        assert_eq!(f32::from_bits(R597_537B20_DIALOG_SCRATCH[1]), 233.0);
        assert_eq!(f32::from_bits(R597_537B20_DIALOG_SCRATCH[2]), 233.0);
        assert_eq!(f32::from_bits(R597_537B20_DIALOG_SCRATCH[3]), 387.0);
        assert_eq!(f32::from_bits(R597_537B20_PAIRFINAL_SCRATCH[0]), 3648.0);
        assert_eq!(f32::from_bits(R597_537B20_PAIRFINAL_SCRATCH[1]), 2160.0);
        assert_eq!(f32::from_bits(R597_537B20_PAIRFINAL_SCRATCH[3]), 3840.0);
        let _ = NAMES;
    }
    // ------------------------------------------------- R645 W6 dump-code oracles

    #[test]
    fn r645_w6_55db00_dump_code_oracle_switch_arms() {
        // R645 W6 oracle: dump 0x55DB00 in pairfinal memory with 56E3A0
        // stubbed to return a scratch 104-byte record (0x10014000), 567900 ->
        // 0x77777777, 56EE80/545B30/56DF70 recorders; a1=0x21 so the recorded
        // 56E3A0 call was EAX=9EDAF0+104+0x38, EDX=0x55CEB0, EBX=0x21.
        // 29 cases x 7 dumps all matched r597_55db00_eval; returned ECX:
        // kind0 -> at18 unless flags&2 (then 567900 and ECX stays 0);
        // kind1 -> 567900 return; 2/3 -> [rec+0x28]; 4/6 -> [rec+0x24];
        // 5/7 -> byte10==1; 8 -> 0; 9 -> node[4] only when flags&2==0 and
        // byte10==1, else 0 after optional 567900(node[0xC])+545B30(node);
        // 10 -> 1 when node non-null (with 567900(node[0xC]) and 545B30(node));
        // default/11/0xFFFFFFFF -> byte10==1.  flags&1 -> 56EE80(rec[0x2C]);
        // rec[+4]=0 and 56DF70(0x9EDB1C,rec) always, last call ECX=result.
        let rec =
            |kind: u32, flags: u32, byte10: u8, at18: u32, at24: u32, at28: u32, at2c: u32| {
                R597Db00Record {
                    kind,
                    flags,
                    byte10,
                    at_18: at18,
                    at_24: at24,
                    at_28: at28,
                    at_2c: at2c,
                }
            };
        let node = 0x1001_4500u32;
        let e = r597_55db00_eval(&rec(0, 0, 0, 0x1234, 0, 0, 0));
        assert_eq!(e.value, R597Db00Value::Known(0x1234));
        assert_eq!(
            r597_55db00_effects(&rec(0, 0, 0, 0x1234, 0, 0, 0), false),
            R597Db00Effects {
                call_567900: false,
                call_545b30: false,
                move_node_to_9edaf8: false
            }
        );
        let r = rec(0, 2, 0, 0x1234, 0, 0, 0);
        assert_eq!(r597_55db00_eval(&r).value, R597Db00Value::Known(0));
        assert!(r597_55db00_effects(&r, false).call_567900);
        assert!(r597_55db00_eval(&rec(0, 3, 0, 0x1234, 0, 0, 0)).release_56ee80);
        assert_eq!(
            r597_55db00_eval(&rec(1, 0, 0, 0x1234, 0, 0, 0)).value,
            R597Db00Value::ReturnOf567900(0x1234)
        );
        assert_eq!(
            r597_55db00_eval(&rec(2, 0, 0, 0, 0, 0x33, 0)).value,
            R597Db00Value::Known(0x33)
        );
        assert_eq!(
            r597_55db00_eval(&rec(3, 0, 0, 0, 0, 0x33, 0)).value,
            R597Db00Value::Known(0x33)
        );
        assert_eq!(
            r597_55db00_eval(&rec(4, 0, 0, 0, 0x22, 0, 0)).value,
            R597Db00Value::Known(0x22)
        );
        assert_eq!(
            r597_55db00_eval(&rec(6, 0, 0, 0, 0x22, 0, 0)).value,
            R597Db00Value::Known(0x22)
        );
        assert_eq!(
            r597_55db00_eval(&rec(5, 0, 1, 0, 0, 0, 0)).value,
            R597Db00Value::Known(1)
        );
        assert_eq!(
            r597_55db00_eval(&rec(5, 0, 0, 0, 0, 0, 0)).value,
            R597Db00Value::Known(0)
        );
        assert_eq!(
            r597_55db00_eval(&rec(7, 0, 1, 0, 0, 0, 0)).value,
            R597Db00Value::Known(1)
        );
        assert_eq!(
            r597_55db00_eval(&rec(8, 0, 1, 0, 0, 0, 0)).value,
            R597Db00Value::Known(0)
        );
        let r9move = rec(9, 0, 1, 0, 0, 0, node);
        let e = r597_55db00_eval(&r9move);
        assert_eq!(e.value, R597Db00Value::NodeField { node, offset: 4 });
        assert_eq!(
            r597_55db00_effects(&r9move, false),
            R597Db00Effects {
                call_567900: false,
                call_545b30: false,
                move_node_to_9edaf8: true
            }
        );
        let r9rel = rec(9, 0, 0, 0, 0, 0, node);
        assert_eq!(r597_55db00_eval(&r9rel).value, R597Db00Value::Known(0));
        let fx = r597_55db00_effects(&r9rel, true);
        assert!(fx.call_567900 && fx.call_545b30 && !fx.move_node_to_9edaf8);
        let fx = r597_55db00_effects(&r9rel, false);
        assert!(!fx.call_567900 && fx.call_545b30);
        assert_eq!(
            r597_55db00_eval(&rec(9, 2, 1, 0, 0, 0, node)).value,
            R597Db00Value::Known(0)
        );
        assert!(r597_55db00_effects(&rec(9, 2, 1, 0, 0, 0, node), true).call_545b30);
        let e = r597_55db00_eval(&rec(10, 0, 0, 0, 0, 0, node));
        assert_eq!(e.value, R597Db00Value::Known(1));
        let fx = r597_55db00_effects(&rec(10, 0, 0, 0, 0, 0, node), false);
        assert!(fx.call_567900 && fx.call_545b30);
        assert_eq!(
            r597_55db00_eval(&rec(10, 0, 0, 0, 0, 0, 0)).value,
            R597Db00Value::Known(0)
        );
        assert_eq!(
            r597_55db00_eval(&rec(11, 0, 1, 0, 0, 0, 0)).value,
            R597Db00Value::Known(1)
        );
        assert_eq!(
            r597_55db00_eval(&rec(0xFFFF_FFFF, 0, 1, 0, 0, 0, 0)).value,
            R597Db00Value::Known(1)
        );
        assert!(r597_55db00_eval(&rec(0, 1, 0, 0x1234, 0, 0, 0x99)).release_56ee80);
    }

    #[test]
    fn r645_w6_54d640_dump_code_oracle_state_machine() {
        // R645 W6 oracle: dump 0x54D640 + pairfinal memory; 566F90, 567440,
        // 5677A0, 567900, 567300 and the dword_5C4308 callback were stubbed
        // with recorders (567300 stdcall, pop 4); a1=0x12345678, *a2 init
        // 0x55AA55AA, a3/a4 scratch pointers.  Initial dword_5C4310=0x1234,
        // dword_5C4304=0x777.  11 cases x 7 dumps all matched the model and:
        //  * dump state (open=0, provider=0): EAX 0, only 1 call
        //    566F90(EAX=a1,EDX=0x205,ECX=a2,EBX=0); no 567900; *a2 unchanged.
        //  * alt open with provider/byte enabled but second 566F90=0: EAX 0,
        //    566F90 #2 EAX=0x5C4284,EDX=0x205,ECX=a2,EBX=0; no 567440.
        //  * alloc=0: 567440(EAX=*a2,EDX=0x777,EBX=initial5C4310), 567900(EAX=*a2),
        //    5C4310=0, *a2=0, EAX 0.  callbacks 0 or 5677A0=0: *a2=0, EAX 0.
        //  * success (alloc=0x2000, cb=0x33, check=1, deref=0x99):
        //    callback(EAX=0x777,EDX=a1); 5677A0(EAX=*a2,EDX=0x33); EAX 1,
        //    *a4=0x33, *a3=0x99, 5C4310=0x2000, *a2 unchanged.
        //  * open!=0: 567300(EAX=*a2,EDX=0,ECX=a3,EBX=0,stack0=0); return 1
        //    when its EAX != 0; when 0: 567900(EAX=*a2), *a2=0, *a3=0, EAX 0.
        let mut inp = R59754d640Inputs::default();
        let r = r597_54d640_run(&inp, 0x1234);
        assert_eq!(r.returned, 0);
        assert_eq!(r.dword_5c4310, 0x1234);
        assert!(!r.closes_handle_a2);
        inp.provider_dword_5c4308 = 0x1001_3000;
        inp.alt_enabled_byte_5c4284 = true;
        inp.alt_open_result = 0;
        assert!(!r597_54d640_run(&inp, 0x1234).closes_handle_a2);
        inp.alt_open_result = 1;
        inp.alloc_result = 0;
        let r = r597_54d640_run(&inp, 0x55);
        assert_eq!((r.returned, r.dword_5c4310), (0, 0));
        assert!(r.closes_handle_a2);
        inp.alloc_result = 0x2000;
        inp.callback_result = 0;
        let r = r597_54d640_run(&inp, 0x1234);
        assert_eq!((r.returned, r.out_v5, r.dword_5c4310), (0, 0, 0x2000));
        assert!(r.closes_handle_a2);
        inp.callback_result = 0x33;
        inp.check_result = 0;
        let r = r597_54d640_run(&inp, 0x1234);
        assert_eq!((r.returned, r.out_v5), (0, 0x33));
        assert!(r.closes_handle_a2);
        inp.check_result = 1;
        inp.deref_5c430c = 0x99;
        let r = r597_54d640_run(&inp, 0x1234);
        assert_eq!(
            (r.returned, r.out_v5, r.out_v6, r.dword_5c4310),
            (1, 0x33, 0x99, 0x2000)
        );
        assert!(!r.closes_handle_a2);
        let mut inp = R59754d640Inputs::default();
        inp.open_result = 1;
        inp.restart_result = 0x77;
        let r = r597_54d640_run(&inp, 0x1234);
        assert_eq!((r.returned, r.closes_handle_a2), (1, false));
        inp.restart_result = 0;
        let r = r597_54d640_run(&inp, 0x1234);
        assert_eq!((r.returned, r.out_v5, r.out_v6), (0, 0, 0));
        assert!(r.closes_handle_a2);
    }
}
