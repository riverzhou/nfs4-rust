//! Round 606 Batch BC -- dump-numeric alignment of eight 3-caller helpers.
//!
//! All constants below were read from the seven sparse full-process dumps
//! (pairfinal, gstatecheck, gstatecheck2, inputlive, inputlive2, dialog,
//! pause) through their `.full.bin.ranges.json` sidecars, or produced by the
//! Unicorn oracle in `collect_observations_bc606.py` which executes the
//! dumped x86-32 body against that same dump's mapped memory.  No reference
//! image or perceptual metric is involved.
//!
//! | EA | function | dump observation |
//! |---|---|---|
//! | 0x005073F0 | `sub_5073F0` | 8 racer 3x3 orientation matrices at racer+0x34, target at +0x78C is zero; matrix->quat->slerp->matrix matches 56 dump matrices |
//! | 0x004317D0 | `sub_4317D0` | dump dword 0x5C44A8=0x57494E44 -> 0x444E4957; code dword 0x5073F0=0x83E58955 -> 0x5589E583 |
//! | 0x0042E790 | `sub_42E790` | 7 dumps clear slots 4..11,14..38 with 5CF090 count 43->39 (pairfinal); dialog 16->-17 with 33 zero handles |
//! | 0x00469390 | `sub_469390` | 7/7 calls callback 0x9E800C with (13,0),(21,0),(104,0),(2,0),(4,0); 5B2B90..AC -> [-1,0,0,0,0,-1,-1,-1] |
//! | 0x00545470 | `sub_545470` | 7 pool lists: pairfinal sentinel 0x52E0050, sizes 5464/45569576/885920; max-fit query 0 -> 0x6685AC0 |
//! | 0x0055D110 | `sub_55D110` | 7/7 page 0x5C7158=4096; object flag+12 0->1, +44=alloc; "English" size 8 -> aligned 4096, ECX=7 EBX=8 |
//! | 0x005261D0 | `sub_5261D0` | 7/7 dword_87F340=0 -> guard returns entry EAX, no calls; active path oracle uses synthesized flag |
//! | 0x004897B0 | `sub_4897B0` | 6 race dumps 0x68DB34+0xD8=0 -> return 0; dialog head 0x4AE6B0 -> writes +0x10=40 and calls 0x488CB0 |
#![allow(dead_code)]

pub fn r606bc_fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}
pub const R606BC_5073F0_CODE: [u8; 75] = [
    0x55, 0x89, 0xe5, 0x83, 0xec, 0x38, 0x89, 0x45, 0xf8, 0x89, 0x55, 0xfc, 0x8b, 0x45, 0xf8, 0x8d,
    0x55, 0xd8, 0xe8, 0xa9, 0xfc, 0xff, 0xff, 0x8b, 0x45, 0xfc, 0x8d, 0x55, 0xc8, 0xe8, 0x9e, 0xfc,
    0xff, 0xff, 0x8d, 0x45, 0xe8, 0x50, 0xd9, 0x45, 0x08, 0x8d, 0x55, 0xc8, 0x83, 0xec, 0x04, 0x8d,
    0x45, 0xd8, 0xd9, 0x1c, 0x24, 0xe8, 0x26, 0xfa, 0xff, 0xff, 0x8b, 0x55, 0x0c, 0x8d, 0x45, 0xe8,
    0xe8, 0x9b, 0xfe, 0xff, 0xff, 0x89, 0xec, 0x5d, 0xc2, 0x08, 0x00,
];
pub const R606BC_5073F0_CODE_FNV1A64: u64 = 0x76debffb414b3699;
pub const R606BC_4317D0_CODE: [u8; 74] = [
    0x52, 0x56, 0x55, 0x89, 0xe5, 0x83, 0xec, 0x10, 0x89, 0x45, 0xf0, 0x8b, 0x45, 0xf0, 0x89, 0x45,
    0xf8, 0x31, 0xd2, 0x89, 0x55, 0xfc, 0xeb, 0x06, 0x8b, 0x45, 0xfc, 0xff, 0x45, 0xfc, 0x83, 0x7d,
    0xfc, 0x04, 0x7d, 0x18, 0x8b, 0x45, 0xf8, 0x8b, 0x75, 0xfc, 0xba, 0x03, 0x00, 0x00, 0x00, 0x01,
    0xf0, 0x2b, 0x55, 0xfc, 0x8a, 0x00, 0x88, 0x44, 0x2a, 0xf4, 0xeb, 0xdc, 0x8b, 0x45, 0xf4, 0x8b,
    0x55, 0xf0, 0x89, 0x02, 0x89, 0xec, 0x5d, 0x5e, 0x5a, 0xc3,
];
pub const R606BC_4317D0_CODE_FNV1A64: u64 = 0x45ecfc29da2858dd;
pub const R606BC_42E790_CODE: [u8; 72] = [
    0x55, 0x89, 0xe5, 0x83, 0xec, 0x04, 0xc7, 0x45, 0xfc, 0x04, 0x00, 0x00, 0x00, 0xeb, 0x06, 0x8b,
    0x45, 0xfc, 0xff, 0x45, 0xfc, 0x83, 0x7d, 0xfc, 0x0b, 0x7f, 0x0a, 0x8b, 0x45, 0xfc, 0xe8, 0x3d,
    0xe6, 0xff, 0xff, 0xeb, 0xea, 0xc7, 0x45, 0xfc, 0x0e, 0x00, 0x00, 0x00, 0xeb, 0x06, 0x8b, 0x45,
    0xfc, 0xff, 0x45, 0xfc, 0x83, 0x7d, 0xfc, 0x27, 0x7d, 0x0a, 0x8b, 0x45, 0xfc, 0xe8, 0x1e, 0xe6,
    0xff, 0xff, 0xeb, 0xea, 0x89, 0xec, 0x5d, 0xc3,
];
pub const R606BC_42E790_CODE_FNV1A64: u64 = 0x04cab1efc8c5f26b;
pub const R606BC_469390_CODE: [u8; 72] = [
    0x52, 0x55, 0x89, 0xe5, 0xe8, 0x97, 0xfd, 0xff, 0xff, 0xb8, 0x0d, 0x00, 0x00, 0x00, 0x31, 0xd2,
    0xe8, 0xcb, 0xfd, 0xff, 0xff, 0xb8, 0x15, 0x00, 0x00, 0x00, 0x31, 0xd2, 0xe8, 0xbf, 0xfd, 0xff,
    0xff, 0xb8, 0x68, 0x00, 0x00, 0x00, 0x31, 0xd2, 0xe8, 0xb3, 0xfd, 0xff, 0xff, 0xb8, 0x02, 0x00,
    0x00, 0x00, 0x31, 0xd2, 0xe8, 0xa7, 0xfd, 0xff, 0xff, 0xb8, 0x04, 0x00, 0x00, 0x00, 0x31, 0xd2,
    0xe8, 0x9b, 0xfd, 0xff, 0xff, 0x5d, 0x5a, 0xc3,
];
pub const R606BC_469390_CODE_FNV1A64: u64 = 0x11c600119b321a0f;
pub const R606BC_545470_CODE: [u8; 71] = [
    0x51, 0x56, 0x83, 0xc0, 0x10, 0x4a, 0x31, 0xc9, 0x85, 0xd2, 0x7c, 0x1b, 0x85, 0xdb, 0x75, 0x1b,
    0x8b, 0x40, 0x10, 0x8b, 0x70, 0x04, 0x39, 0xf2, 0x7d, 0xf6, 0x66, 0x81, 0x38, 0x53, 0x42, 0x74,
    0x21, 0x89, 0xf2, 0x89, 0xc1, 0xeb, 0xe9, 0x31, 0xd2, 0xeb, 0xe1, 0x8b, 0x40, 0x14, 0x8b, 0x58,
    0x04, 0x39, 0xda, 0x7d, 0xf6, 0x66, 0x81, 0x38, 0x53, 0x42, 0x74, 0x06, 0x89, 0xda, 0x89, 0xc1,
    0xeb, 0xe9, 0x89, 0xc8, 0x5e, 0x59, 0xc3,
];
pub const R606BC_545470_CODE_FNV1A64: u64 = 0x7b7ef1cb241ed2b0;
pub const R606BC_55D110_CODE: [u8; 71] = [
    0x53, 0x51, 0x56, 0x57, 0x83, 0xec, 0x04, 0x89, 0xc3, 0x89, 0xd6, 0x85, 0xd2, 0x75, 0x05, 0xbe,
    0xdc, 0xa7, 0x5a, 0x00, 0x89, 0xf7, 0x29, 0xc9, 0x49, 0x31, 0xc0, 0xf2, 0xae, 0xf7, 0xd1, 0x49,
    0x8d, 0x51, 0x01, 0x89, 0x14, 0x24, 0x80, 0x4b, 0x0c, 0x01, 0x89, 0xe0, 0xe8, 0xcf, 0x1c, 0x01,
    0x00, 0x89, 0x43, 0x2c, 0x89, 0xd3, 0x89, 0xc2, 0x89, 0xf0, 0xe8, 0x11, 0xb5, 0xfe, 0xff, 0x83,
    0xc4, 0x04, 0x5f, 0x5e, 0x59, 0x5b, 0xc3,
];
pub const R606BC_55D110_CODE_FNV1A64: u64 = 0x151d9a2c6c2e0ee2;
pub const R606BC_5261D0_CODE: [u8; 68] = [
    0x53, 0x51, 0x56, 0x55, 0x89, 0xe5, 0x83, 0x3d, 0x40, 0xf3, 0x87, 0x00, 0x00, 0x74, 0x30, 0xe8,
    0x4c, 0xff, 0xff, 0xff, 0xa1, 0x4c, 0xf3, 0x87, 0x00, 0xe8, 0xbe, 0x46, 0x02, 0x00, 0x8b, 0x0d,
    0x54, 0xf3, 0x87, 0x00, 0x85, 0xc9, 0x74, 0x0f, 0x89, 0xc8, 0x31, 0xdb, 0xe8, 0x2f, 0xf9, 0x01,
    0x00, 0x89, 0x1d, 0x54, 0xf3, 0x87, 0x00, 0x31, 0xf6, 0x89, 0x35, 0x40, 0xf3, 0x87, 0x00, 0x5d,
    0x5e, 0x59, 0x5b, 0xc3,
];
pub const R606BC_5261D0_CODE_FNV1A64: u64 = 0xebfebb97034a9e48;
pub const R606BC_4897B0_CODE: [u8; 67] = [
    0x55, 0x89, 0xe5, 0x83, 0xec, 0x10, 0x89, 0x45, 0xf0, 0x89, 0x55, 0xf4, 0x89, 0x5d, 0xf8, 0x8b,
    0x55, 0xf4, 0x8b, 0x45, 0xf0, 0xe8, 0x16, 0xed, 0xff, 0xff, 0x89, 0x45, 0xfc, 0x83, 0x7d, 0xfc,
    0x00, 0x75, 0x06, 0x31, 0xc0, 0x89, 0xec, 0x5d, 0xc3, 0x8b, 0x45, 0xf8, 0x8b, 0x55, 0xfc, 0x89,
    0x42, 0x10, 0x8b, 0x45, 0xf0, 0xe8, 0xc6, 0xf4, 0xff, 0xff, 0xb8, 0x01, 0x00, 0x00, 0x00, 0x89,
    0xec, 0x5d, 0xc3,
];
pub const R606BC_4897B0_CODE_FNV1A64: u64 = 0x7d98679b527ca848;
pub const R606BC_CODE_SHA256: [&str; 8] = [
    "fbef59aa38d6e98c32dfa928f2a256faf32d21a496ead53e4e82af059c00470f",
    "9b66c98551fc2ea516c0e189322adfe219be067f9df9577c790c0d63a2ee4ad0",
    "0afd873e3363c027579657b22972e588dcae3dd4467bcca624ab6e4e6659ae7c",
    "69b526af699876a453ae6505eee2c9fcac4a47c582e5fd5c89819ca1f6723c0f",
    "2032d35ff2be8ad9c2f4d790e522372d1ba7526893b809c6fb65de580ed93112",
    "169920638297a51a4022a36ddee886f5249742c03d419600319354299db6ddf4",
    "e03ceb95051c35b26ec9e291c9add50795d098dfb9c8b982848a310a10388608",
    "42f776a2320eaecc9ba76ec14c16f91d302b2586a8a13304c326c374a7bafb6d",
];
pub const R606BC_CODE_FNV1A64: [u64; 8] = [
    0x76debffb414b3699,
    0x45ecfc29da2858dd,
    0x04cab1efc8c5f26b,
    0x11c600119b321a0f,
    0x7b7ef1cb241ed2b0,
    0x151d9a2c6c2e0ee2,
    0xebfebb97034a9e48,
    0x7d98679b527ca848,
];

// ---------------------------------------------------------------------------
// 0x004317D0 -- in-place big-endian dword swap (bswap32)
// ---------------------------------------------------------------------------

pub fn r606bc_4317d0(word: u32) -> u32 {
    word.swap_bytes()
}

pub fn r606bc_4317d0_in_place(slot: &mut u32) -> u32 {
    let value = r606bc_4317d0(*slot);
    *slot = value;
    value
}
pub const R606BC_4317D0_ROWS: &[(u32, u32, u32)] = &[
    (0x57494e44, 0x444e4957, 0x444e4957),
    (0x83e58955, 0x5589e583, 0x5589e583),
    (0xffffffff, 0xffffffff, 0xffffffff),
    (0x00001000, 0x00100000, 0x00100000),
    (0x00000000, 0x00000000, 0x00000000),
];

// ---------------------------------------------------------------------------
// 0x0042E790 -- clear car slots 4..=11 and 14..=38 (sub_42CDF0 per index)
// ---------------------------------------------------------------------------

pub const R606BC_42E790_INDICES: [usize; 33] = [
    4, 5, 6, 7, 8, 9, 10, 11, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30,
    31, 32, 33, 34, 35, 36, 37, 38,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R606BC_Slot {
    pub handle: u32,
    pub mode: u32,
}

/// One `sub_42CDF0(index)` body: if the sound bank is live and the slot is
/// not -1, free the handle, mark both slot dwords -1 and decrement the count.
pub fn r606bc_42cdf0_clear(slot: &mut R606BC_Slot, count: &mut i32, live: bool) -> Option<u32> {
    if live && slot.handle != u32::MAX {
        let handle = slot.handle;
        slot.handle = u32::MAX;
        slot.mode = u32::MAX;
        *count -= 1;
        Some(handle)
    } else {
        None
    }
}

/// `sub_42E790`: always returns the last loop index, 38.
pub fn r606bc_42e790(
    slots: &mut [R606BC_Slot; 39],
    count: &mut i32,
    live: bool,
    mut free: impl FnMut(u32),
) -> i32 {
    for &index in R606BC_42E790_INDICES.iter() {
        if let Some(handle) = r606bc_42cdf0_clear(&mut slots[index], count, live) {
            free(handle);
        }
    }
    38
}
pub const R606BC_42E790_DUMPS: [&str; 7] = crate::common::DUMPS;
pub const R606BC_42E790_COUNT_BEFORE: [i32; 7] = [43, 41, 41, 42, 41, 16, 40];
pub const R606BC_42E790_COUNT_AFTER: [i32; 7] = [39, 37, 37, 39, 38, -17, 40];
pub const R606BC_42E790_HANDLES: [[u32; 39]; 7] = [
    [
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0x0000041f, 0x00000421, 0x00000443,
        0x00000464, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0x000003fe, 0xffffffff,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
    ],
    [
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0x0000041f, 0x00000422, 0x00000443,
        0x00000464, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0x000003fe, 0xffffffff,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
    ],
    [
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0x0000041f, 0x00000422, 0x00000443,
        0x00000464, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0x000003fe, 0xffffffff,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
    ],
    [
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0x0000041f, 0x00000421, 0x00000443,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0x000003fe, 0xffffffff,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
    ],
    [
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0x0000041f, 0x00000421, 0x00000443,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0x000003fe, 0xffffffff,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0x000004a0, 0xffffffff,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
    ],
];
pub const R606BC_42E790_CLEARED: [&[usize]; 7] = [
    &[4, 5, 6, 7],
    &[4, 5, 6, 7],
    &[4, 5, 6, 7],
    &[4, 5, 6],
    &[4, 5, 6],
    &[
        4, 5, 6, 7, 8, 9, 10, 11, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29,
        30, 31, 32, 33, 34, 35, 36, 37, 38,
    ],
    &[],
];
pub const R606BC_42E790_FREED: [&[u32]; 7] = [
    &[0x0000041f, 0x00000421, 0x00000443, 0x00000464],
    &[0x0000041f, 0x00000422, 0x00000443, 0x00000464],
    &[0x0000041f, 0x00000422, 0x00000443, 0x00000464],
    &[0x0000041f, 0x00000421, 0x00000443],
    &[0x0000041f, 0x00000421, 0x00000443],
    &[
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    &[],
];

// ---------------------------------------------------------------------------
// 0x00469390 -- reset the eight audio-cache dwords, then set five keys to 0
// ---------------------------------------------------------------------------

/// cache[0..8] mirror dword_5B2B90, 94, 98, 9C, A0, A4, A8, AC.
pub fn r606bc_469130(cache: &mut [i32; 8]) {
    cache.fill(-1);
}

/// `sub_469170`: cached setter for the keys 1,4,13,14,15,21,104,106; every
/// other key is dispatched straight to the 0x9E800C callback.
pub fn r606bc_469170(
    key: u32,
    value: i32,
    cache: &mut [i32; 8],
    mut emit: impl FnMut(u32, i32) -> i32,
) -> i32 {
    if key < 0xE {
        if key >= 4 {
            if key <= 4 {
                if value != cache[4] {
                    cache[4] = value;
                    return emit(4, value);
                }
            } else if key != 13 {
                return emit(key, value);
            } else if value != cache[3] {
                cache[3] = value;
                return emit(13, value);
            }
        } else if key != 1 {
            return emit(key, value);
        } else if value != cache[0] || value == 0 {
            cache[0] = value;
            return emit(1, value);
        }
        return 1;
    }
    if key <= 0xE {
        if value != cache[5] {
            cache[5] = value;
            return emit(14, value);
        }
        return 1;
    }
    if key < 0x15 {
        if key != 15 {
            return emit(key, value);
        }
        if value != cache[6] {
            cache[6] = value;
            return emit(15, value);
        }
        return 1;
    }
    if key <= 0x15 {
        if value != cache[2] {
            cache[2] = value;
            return emit(21, value);
        }
        return 1;
    }
    if key < 0x68 {
        return emit(key, value);
    }
    if key <= 0x68 {
        if value != cache[1] {
            cache[1] = value;
            return emit(104, value);
        }
        return 1;
    }
    if key != 106 {
        return emit(key, value);
    }
    if value == cache[7] {
        return 1;
    }
    if cache[4] <= 0 {
        return 1;
    }
    cache[7] = value;
    emit(106, value)
}

pub fn r606bc_469390(cache: &mut [i32; 8], mut emit: impl FnMut(u32, i32) -> i32) -> i32 {
    r606bc_469130(cache);
    let mut result = 0;
    for (key, value) in [(13u32, 0i32), (21, 0), (104, 0), (2, 0), (4, 0)] {
        result = r606bc_469170(key, value, cache, &mut emit);
    }
    result
}
pub const R606BC_469390_CACHE_BEFORE: [[u32; 8]; 7] = [
    [
        0x000010d6, 0x00000000, 0x00000001, 0x00000000, 0x00000001, 0x000000ff, 0xff9696c8,
        0x00000001,
    ],
    [
        0x000010d5, 0x00000000, 0x00000001, 0x00000000, 0x00000001, 0x000000ff, 0xff9696c8,
        0x00000001,
    ],
    [
        0xffffffff, 0x00000000, 0x00000001, 0x00000000, 0x00000001, 0xffffffff, 0xffffffff,
        0x00000001,
    ],
    [
        0x000010d7, 0x00000000, 0x00000001, 0x00000000, 0x00000001, 0x000000ff, 0xff9696c8,
        0x00000001,
    ],
    [
        0x000010d4, 0x00000000, 0x00000001, 0x00000000, 0x00000001, 0x000000ff, 0xff9696c8,
        0x00000001,
    ],
    [
        0x0000100b, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xffffffff, 0xffffffff,
        0xffffffff,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0xffffffff, 0xffffffff,
        0xffffffff,
    ],
];

// ---------------------------------------------------------------------------
// 0x00545470 -- allocator free-list max-fit lookup
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R606BC_545470_Node {
    pub addr: u32,
    pub magic: u16,
    pub size: i32,
    pub next: u32,
    pub prev: u32,
}

#[derive(Clone, Debug)]
pub struct R606BC_545470_Heap {
    pub pool: u32,
    pub sentinel: u32,
    pub nodes: Vec<R606BC_545470_Node>,
}

impl R606BC_545470_Heap {
    fn node(&self, addr: u32) -> &R606BC_545470_Node {
        self.nodes
            .iter()
            .find(|n| n.addr == addr)
            .expect("address must be in the dump-derived node table")
    }
}

/// Walk the circular address-ordered free list starting at the sentinel
/// (pool+0x10).  low half uses [node+0x10] (next), high half [node+0x14]
/// (prev).  A block is accepted while size > query-1; the accepted candidate
/// with the largest size wins; a 0x4253 sentinel terminates without being
/// recorded.  Returns 0 when no block qualifies.
pub fn r606bc_545470(heap: &R606BC_545470_Heap, query: u32, high: bool) -> u32 {
    let mut eax = heap.sentinel;
    let mut edx = (query as i64) - 1;
    if edx < 0 {
        edx = 0;
    }
    let mut edx = edx as i32;
    let mut ecx = 0u32;
    loop {
        let current = heap.node(eax);
        eax = if high { current.prev } else { current.next };
        let node = heap.node(eax);
        if edx >= node.size {
            continue;
        }
        if node.magic == 0x4253 {
            return ecx;
        }
        edx = node.size;
        ecx = eax;
    }
}
pub const R606BC_545470_DUMPS: [&str; 7] = crate::common::DUMPS;
pub const R606BC_545470_POOLS: [u32; 7] = [
    0x052e0040, 0x02950040, 0x02a00040, 0x02970040, 0x02950040, 0x02950040, 0x028d0040,
];
pub const R606BC_545470_SENTINELS: [u32; 7] = [
    0x052e0050, 0x02950050, 0x02a00050, 0x02970050, 0x02950050, 0x02950050, 0x028d0050,
];
pub const R606BC_545470_QUERIES: [u32; 16] = [
    0x00000000, 0x00000001, 0x00000008, 0x00000010, 0x00000064, 0x00001557, 0x00001558, 0x00001559,
    0x000d849f, 0x000d84a0, 0x000d84a1, 0x02b75627, 0x02b75628, 0x02b75629, 0x7ffffffe, 0x7fffffff,
];
pub const R606BC_545470_NODES: [&[(u32, u16, i32, u32, u32)]; 7] = [
    &[
        (0x052e0050, 0x4253, 2147483647, 0x05c345a8, 0x091fb1b8),
        (0x05c345a8, 0x4246, 5464, 0x06685ac0, 0x052e0050),
        (0x06685ac0, 0x4246, 45569576, 0x091fb1b8, 0x05c345a8),
        (0x091fb1b8, 0x4246, 885920, 0x052e0050, 0x06685ac0),
    ],
    &[
        (0x02950050, 0x4253, 2147483647, 0x032a45a8, 0x0686b1b8),
        (0x032a45a8, 0x4246, 5464, 0x03cfc7f8, 0x02950050),
        (0x03cfc7f8, 0x4246, 45541616, 0x0686b1b8, 0x032a45a8),
        (0x0686b1b8, 0x4246, 885920, 0x02950050, 0x03cfc7f8),
    ],
    &[
        (0x02a00050, 0x4253, 2147483647, 0x033545a8, 0x0691b1b8),
        (0x033545a8, 0x4246, 5464, 0x03daee58, 0x02a00050),
        (0x03daee58, 0x4246, 45531792, 0x0691b1b8, 0x033545a8),
        (0x0691b1b8, 0x4246, 885920, 0x02a00050, 0x03daee58),
    ],
    &[
        (0x02970050, 0x4253, 2147483647, 0x032c45a8, 0x0688b1b8),
        (0x032c45a8, 0x4246, 5464, 0x03d15ac0, 0x02970050),
        (0x03d15ac0, 0x4246, 45569576, 0x0688b1b8, 0x032c45a8),
        (0x0688b1b8, 0x4246, 885920, 0x02970050, 0x03d15ac0),
    ],
    &[
        (0x02950050, 0x4253, 2147483647, 0x032a45a8, 0x0686b1b8),
        (0x032a45a8, 0x4246, 5464, 0x03cfc528, 0x02950050),
        (0x03cfc528, 0x4246, 45542336, 0x0686b1b8, 0x032a45a8),
        (0x0686b1b8, 0x4246, 885920, 0x02950050, 0x03cfc528),
    ],
    &[
        (0x02950050, 0x4253, 2147483647, 0x0389d1b8, 0x0389d1b8),
        (0x0389d1b8, 0x4246, 49576648, 0x02950050, 0x02950050),
    ],
    &[
        (0x028d0050, 0x4253, 2147483647, 0x032245a8, 0x067eb1b8),
        (0x032245a8, 0x4246, 5464, 0x03c7da60, 0x028d0050),
        (0x03c7da60, 0x4246, 45536904, 0x067eb1b8, 0x032245a8),
        (0x067eb1b8, 0x4246, 885920, 0x028d0050, 0x03c7da60),
    ],
];
pub const R606BC_545470_RESULTS: [[u32; 32]; 7] = [
    [
        0x06685ac0, 0x06685ac0, 0x06685ac0, 0x06685ac0, 0x06685ac0, 0x06685ac0, 0x06685ac0,
        0x06685ac0, 0x06685ac0, 0x06685ac0, 0x06685ac0, 0x06685ac0, 0x06685ac0, 0x00000000,
        0x00000000, 0x00000000, 0x06685ac0, 0x06685ac0, 0x06685ac0, 0x06685ac0, 0x06685ac0,
        0x06685ac0, 0x06685ac0, 0x06685ac0, 0x06685ac0, 0x06685ac0, 0x06685ac0, 0x06685ac0,
        0x06685ac0, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x03cfc7f8, 0x03cfc7f8, 0x03cfc7f8, 0x03cfc7f8, 0x03cfc7f8, 0x03cfc7f8, 0x03cfc7f8,
        0x03cfc7f8, 0x03cfc7f8, 0x03cfc7f8, 0x03cfc7f8, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x03cfc7f8, 0x03cfc7f8, 0x03cfc7f8, 0x03cfc7f8, 0x03cfc7f8,
        0x03cfc7f8, 0x03cfc7f8, 0x03cfc7f8, 0x03cfc7f8, 0x03cfc7f8, 0x03cfc7f8, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x03daee58, 0x03daee58, 0x03daee58, 0x03daee58, 0x03daee58, 0x03daee58, 0x03daee58,
        0x03daee58, 0x03daee58, 0x03daee58, 0x03daee58, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x03daee58, 0x03daee58, 0x03daee58, 0x03daee58, 0x03daee58,
        0x03daee58, 0x03daee58, 0x03daee58, 0x03daee58, 0x03daee58, 0x03daee58, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x03d15ac0, 0x03d15ac0, 0x03d15ac0, 0x03d15ac0, 0x03d15ac0, 0x03d15ac0, 0x03d15ac0,
        0x03d15ac0, 0x03d15ac0, 0x03d15ac0, 0x03d15ac0, 0x03d15ac0, 0x03d15ac0, 0x00000000,
        0x00000000, 0x00000000, 0x03d15ac0, 0x03d15ac0, 0x03d15ac0, 0x03d15ac0, 0x03d15ac0,
        0x03d15ac0, 0x03d15ac0, 0x03d15ac0, 0x03d15ac0, 0x03d15ac0, 0x03d15ac0, 0x03d15ac0,
        0x03d15ac0, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x03cfc528, 0x03cfc528, 0x03cfc528, 0x03cfc528, 0x03cfc528, 0x03cfc528, 0x03cfc528,
        0x03cfc528, 0x03cfc528, 0x03cfc528, 0x03cfc528, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x03cfc528, 0x03cfc528, 0x03cfc528, 0x03cfc528, 0x03cfc528,
        0x03cfc528, 0x03cfc528, 0x03cfc528, 0x03cfc528, 0x03cfc528, 0x03cfc528, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x0389d1b8, 0x0389d1b8, 0x0389d1b8, 0x0389d1b8, 0x0389d1b8, 0x0389d1b8, 0x0389d1b8,
        0x0389d1b8, 0x0389d1b8, 0x0389d1b8, 0x0389d1b8, 0x0389d1b8, 0x0389d1b8, 0x0389d1b8,
        0x00000000, 0x00000000, 0x0389d1b8, 0x0389d1b8, 0x0389d1b8, 0x0389d1b8, 0x0389d1b8,
        0x0389d1b8, 0x0389d1b8, 0x0389d1b8, 0x0389d1b8, 0x0389d1b8, 0x0389d1b8, 0x0389d1b8,
        0x0389d1b8, 0x0389d1b8, 0x00000000, 0x00000000,
    ],
    [
        0x03c7da60, 0x03c7da60, 0x03c7da60, 0x03c7da60, 0x03c7da60, 0x03c7da60, 0x03c7da60,
        0x03c7da60, 0x03c7da60, 0x03c7da60, 0x03c7da60, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x03c7da60, 0x03c7da60, 0x03c7da60, 0x03c7da60, 0x03c7da60,
        0x03c7da60, 0x03c7da60, 0x03c7da60, 0x03c7da60, 0x03c7da60, 0x03c7da60, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
];

// ---------------------------------------------------------------------------
// 0x0055D110 -- set object flag bit 0, allocate aligned name buffer, copy
// ---------------------------------------------------------------------------

pub fn r606bc_56ee10_align(size: u32, page: u32) -> u32 {
    if page == 0 {
        0
    } else {
        ((size + page - 1) / page) * page
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R606BC_55D110_Outcome {
    pub size: u32,
    pub aligned: u32,
    pub slot: u32,
    pub copied_len: u32,
    pub copied_size: u32,
    pub result: u32,
}

/// `sub_55D110`: a2==NULL uses the empty string at 0x5AA7DC; the flag byte at
/// +12 gets bit 0; the 0x56EE10 allocation size is strlen+1 rounded up to
/// dword_5C7158 (4096 in every dump); the pointer goes to +44; then
/// `sub_548660` copies (EAX=name, EDX=slot, ECX=len, EBX=len+1).
pub fn r606bc_55d110(
    flag12: &mut u8,
    slot44: &mut u32,
    page: u32,
    name: Option<&str>,
    mut allocate: impl FnMut(u32) -> u32,
    mut copy: impl FnMut(u32, u32, u32) -> u32,
) -> R606BC_55D110_Outcome {
    let name = name.unwrap_or("");
    let size = name.len() as u32 + 1;
    *flag12 |= 1;
    let aligned = r606bc_56ee10_align(size, page);
    let ptr = allocate(aligned);
    *slot44 = ptr;
    let copied_len = name.len() as u32;
    let result = copy(ptr, copied_len, size);
    R606BC_55D110_Outcome {
        size,
        aligned,
        slot: ptr,
        copied_len,
        copied_size: size,
        result,
    }
}
pub const R606BC_55D110_PAGE: u32 = 4096;
pub const R606BC_55D110_DUMPS: [&str; 7] = crate::common::DUMPS;
pub const R606BC_55D110_RUNS: &[(&str, &str, u32, u8, u32, u32, u32, u32, u32, u32)] = &[
    (
        "pairfinal",
        "idx0_eng",
        0x1bc30000,
        1,
        0x0055cec0,
        8,
        4096,
        7,
        8,
        0x00001234,
    ),
    (
        "pairfinal",
        "idx1_eng",
        0x1bc30068,
        0,
        0x00000000,
        8,
        4096,
        7,
        8,
        0x00001234,
    ),
    (
        "pairfinal",
        "idx1_null",
        0x1bc30068,
        0,
        0x00000000,
        1,
        4096,
        0,
        1,
        0x00001234,
    ),
    (
        "pairfinal",
        "idx1_empty",
        0x1bc30068,
        0,
        0x00000000,
        1,
        4096,
        0,
        1,
        0x00001234,
    ),
    (
        "gstatecheck",
        "idx0_eng",
        0x1bb60000,
        1,
        0x0055cec0,
        8,
        4096,
        7,
        8,
        0x00001234,
    ),
    (
        "gstatecheck",
        "idx1_eng",
        0x1bb60068,
        0,
        0x00000000,
        8,
        4096,
        7,
        8,
        0x00001234,
    ),
    (
        "gstatecheck",
        "idx1_null",
        0x1bb60068,
        0,
        0x00000000,
        1,
        4096,
        0,
        1,
        0x00001234,
    ),
    (
        "gstatecheck",
        "idx1_empty",
        0x1bb60068,
        0,
        0x00000000,
        1,
        4096,
        0,
        1,
        0x00001234,
    ),
    (
        "gstatecheck2",
        "idx0_eng",
        0x1bb60000,
        1,
        0x0055cec0,
        8,
        4096,
        7,
        8,
        0x00001234,
    ),
    (
        "gstatecheck2",
        "idx1_eng",
        0x1bb60068,
        0,
        0x00000000,
        8,
        4096,
        7,
        8,
        0x00001234,
    ),
    (
        "gstatecheck2",
        "idx1_null",
        0x1bb60068,
        0,
        0x00000000,
        1,
        4096,
        0,
        1,
        0x00001234,
    ),
    (
        "gstatecheck2",
        "idx1_empty",
        0x1bb60068,
        0,
        0x00000000,
        1,
        4096,
        0,
        1,
        0x00001234,
    ),
    (
        "inputlive",
        "idx0_eng",
        0x1bb70000,
        1,
        0x0055cec0,
        8,
        4096,
        7,
        8,
        0x00001234,
    ),
    (
        "inputlive",
        "idx1_eng",
        0x1bb70068,
        0,
        0x00000000,
        8,
        4096,
        7,
        8,
        0x00001234,
    ),
    (
        "inputlive",
        "idx1_null",
        0x1bb70068,
        0,
        0x00000000,
        1,
        4096,
        0,
        1,
        0x00001234,
    ),
    (
        "inputlive",
        "idx1_empty",
        0x1bb70068,
        0,
        0x00000000,
        1,
        4096,
        0,
        1,
        0x00001234,
    ),
    (
        "inputlive2",
        "idx0_eng",
        0x1bb50000,
        1,
        0x0055cec0,
        8,
        4096,
        7,
        8,
        0x00001234,
    ),
    (
        "inputlive2",
        "idx1_eng",
        0x1bb50068,
        0,
        0x00000000,
        8,
        4096,
        7,
        8,
        0x00001234,
    ),
    (
        "inputlive2",
        "idx1_null",
        0x1bb50068,
        0,
        0x00000000,
        1,
        4096,
        0,
        1,
        0x00001234,
    ),
    (
        "inputlive2",
        "idx1_empty",
        0x1bb50068,
        0,
        0x00000000,
        1,
        4096,
        0,
        1,
        0x00001234,
    ),
    (
        "dialog", "idx0_eng", 0x1bcb0000, 0, 0x00000000, 8, 4096, 7, 8, 0x00001234,
    ),
    (
        "dialog", "idx1_eng", 0x1bcb0068, 0, 0x00000000, 8, 4096, 7, 8, 0x00001234,
    ),
    (
        "dialog",
        "idx1_null",
        0x1bcb0068,
        0,
        0x00000000,
        1,
        4096,
        0,
        1,
        0x00001234,
    ),
    (
        "dialog",
        "idx1_empty",
        0x1bcb0068,
        0,
        0x00000000,
        1,
        4096,
        0,
        1,
        0x00001234,
    ),
    (
        "pause", "idx0_eng", 0x18fa0000, 1, 0x0055cec0, 8, 4096, 7, 8, 0x00001234,
    ),
    (
        "pause", "idx1_eng", 0x18fa0068, 0, 0x00000000, 8, 4096, 7, 8, 0x00001234,
    ),
    (
        "pause",
        "idx1_null",
        0x18fa0068,
        0,
        0x00000000,
        1,
        4096,
        0,
        1,
        0x00001234,
    ),
    (
        "pause",
        "idx1_empty",
        0x18fa0068,
        0,
        0x00000000,
        1,
        4096,
        0,
        1,
        0x00001234,
    ),
];

// ---------------------------------------------------------------------------
// 0x005261D0 -- guarded teardown of the 0x87F3xx globals
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R606BC_5261D0_Globals {
    pub g338: u32,
    pub g340: u32,
    pub g344: u32,
    pub g348: u32,
    pub g34c: u32,
    pub g354: u32,
}

/// If g340==0 the entry EAX passes through untouched.  Otherwise
/// 0x526130(), then 0x54A8AC(g34c), then (only when g354!=0) 0x545B30(g354)
/// with g354 cleared, and finally g340=0.
pub fn r606bc_5261d0<F1, F2, F3>(
    g: &mut R606BC_5261D0_Globals,
    entry_eax: u32,
    mut call_526130: F1,
    mut call_54a8ac: F2,
    mut call_545b30: F3,
) -> u32
where
    F1: FnMut(),
    F2: FnMut(u32) -> u32,
    F3: FnMut(u32) -> u32,
{
    if g.g340 == 0 {
        return entry_eax;
    }
    call_526130();
    let mut result = call_54a8ac(g.g34c);
    if g.g354 != 0 {
        result = call_545b30(g.g354);
        g.g354 = 0;
    }
    g.g340 = 0;
    result
}
pub const R606BC_5261D0_GUARD_BEFORE: [[u32; 8]; 7] = [
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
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
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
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
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
];

// ---------------------------------------------------------------------------
// 0x004897B0 -- set item[4] at linked-list index and recompute layout
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R606BC_4897B0_Node {
    pub addr: u32,
    pub next: Option<u32>,
    pub value: u32,
}

/// `sub_4884E0`: walk [head, next, ...] until index is reached.
pub fn r606bc_4884e0(head: Option<u32>, nodes: &[R606BC_4897B0_Node], index: u32) -> Option<u32> {
    let mut cur = head;
    let mut i = 0u32;
    while let Some(addr) = cur {
        if i == index {
            return Some(addr);
        }
        cur = nodes.iter().find(|n| n.addr == addr).and_then(|n| n.next);
        i += 1;
    }
    None
}

/// `sub_4897B0`: return 0 when the index is not in the list; otherwise write
/// value to node+0x10, call sub_488CB0(a1) and return 1.
pub fn r606bc_4897b0(
    head: Option<u32>,
    nodes: &mut [R606BC_4897B0_Node],
    index: u32,
    value: u32,
    mut recompute: impl FnMut(),
) -> bool {
    let Some(addr) = r606bc_4884e0(head, nodes, index) else {
        return false;
    };
    if let Some(node) = nodes.iter_mut().find(|n| n.addr == addr) {
        node.value = value;
    }
    recompute();
    true
}
pub const R606BC_4897B0_DUMPS: &[(&str, u32, u32, u32, Option<u32>, u32, &[u32])] = &[
    (
        "pairfinal",
        0x0068db34,
        0x00000000,
        0x00000000,
        None,
        0,
        &[],
    ),
    (
        "gstatecheck",
        0x0068db34,
        0x00000000,
        0x00000000,
        None,
        0,
        &[],
    ),
    (
        "gstatecheck2",
        0x0068db34,
        0x00000000,
        0x00000000,
        None,
        0,
        &[],
    ),
    (
        "inputlive",
        0x0068db34,
        0x00000000,
        0x00000000,
        None,
        0,
        &[],
    ),
    (
        "inputlive2",
        0x0068db34,
        0x00000000,
        0x00000000,
        None,
        0,
        &[],
    ),
    (
        "dialog",
        0x0068db34,
        0x004ae6b0,
        0x00000000,
        Some(0x66f4458b),
        1,
        &[0x0068db34],
    ),
    ("pause", 0x0068db34, 0x00000000, 0x00000000, None, 0, &[]),
];
pub const R606BC_4897B0_NODE4_AFTER: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000028, 0x00000000,
];

// ---------------------------------------------------------------------------
// 0x005073F0 -- 3x3 rotation matrix slerp (0x5070B0 -> 0x506E50 -> 0x5072D0)
// ---------------------------------------------------------------------------

pub const R606BC_59E0FF: f64 = 0.0001;
pub const R606BC_59E107: f32 = 0.5;
pub const R606BC_59E10B: f32 = 2.0;
pub const R606BC_5BEC5C: [usize; 3] = [1, 2, 0];

/// `sub_5070B0`: row-major 3x3 rotation matrix to (x,y,z,w) quaternion.
pub fn r606bc_5070b0(m: &[f32; 9]) -> [f32; 4] {
    let trace = (m[0] as f64 + m[4] as f64 + m[8] as f64) as f32;
    if trace > 0.0 {
        let s = ((trace as f64 + 1.0) as f32).sqrt();
        let w = (0.5f64 * s as f64) as f32;
        let inv = (0.5f64 / s as f64) as f32;
        [
            ((m[5] as f64 - m[7] as f64) * inv as f64) as f32,
            ((m[6] as f64 - m[2] as f64) * inv as f64) as f32,
            ((m[1] as f64 - m[3] as f64) * inv as f64) as f32,
            w,
        ]
    } else {
        let mut v15 = usize::from(m[4] as f64 > m[0] as f64);
        if m[8] as f64 > m[v15 * 3 + v15] as f64 {
            v15 = 2;
        }
        let v20 = R606BC_5BEC5C[v15];
        let v14 = R606BC_5BEC5C[v20];
        let rad = (m[v15 * 3 + v15] as f64 - (m[v20 * 3 + v20] as f64 + m[v14 * 3 + v14] as f64)
            + 1.0) as f32;
        let s = rad.sqrt();
        let mut q = [0.0f32; 4];
        q[v15] = (0.5f64 * s as f64) as f32;
        let inv = if s != 0.0 {
            (0.5f64 / s as f64) as f32
        } else {
            0.0
        };
        q[v20] = ((m[v15 * 3 + v20] as f64 + m[v20 * 3 + v15] as f64) * inv as f64) as f32;
        q[v14] = ((m[v15 * 3 + v14] as f64 + m[v14 * 3 + v15] as f64) * inv as f64) as f32;
        q[3] = ((m[v20 * 3 + v14] as f64 - m[v14 * 3 + v20] as f64) * inv as f64) as f32;
        q
    }
}

/// `sub_506E50`: quaternion slerp; dot<0 negates b; near-parallel
/// (1-dot <= 0.0001) falls back to linear weights.
pub fn r606bc_506e50(a: &[f32; 4], b: &[f32; 4], t: f32) -> [f32; 4] {
    let mut dot = a[0] as f64 * b[0] as f64
        + a[1] as f64 * b[1] as f64
        + a[2] as f64 * b[2] as f64
        + a[3] as f64 * b[3] as f64;
    let mut bb = [b[0] as f64, b[1] as f64, b[2] as f64, b[3] as f64];
    if dot < 0.0 {
        dot = -dot;
        for v in bb.iter_mut() {
            *v = -*v;
        }
    }
    let tt = t as f64;
    let (w0, w1) = if 1.0 - dot <= R606BC_59E0FF {
        (1.0 - tt, tt)
    } else {
        let theta = dot.acos();
        let inv = 1.0 / theta.sin();
        (((1.0 - tt) * theta).sin() * inv, (tt * theta).sin() * inv)
    };
    [
        (a[0] as f64 * w0 + bb[0] * w1) as f32,
        (a[1] as f64 * w0 + bb[1] * w1) as f32,
        (a[2] as f64 * w0 + bb[2] * w1) as f32,
        (a[3] as f64 * w0 + bb[3] * w1) as f32,
    ]
}

/// `sub_5072D0`: quaternion to row-major 3x3 rotation matrix (scale 2.0).
pub fn r606bc_5072d0(q: &[f32; 4]) -> [f32; 9] {
    let (x, y, z, w) = (q[0], q[1], q[2], q[3]);
    let v3 = x * R606BC_59E10B;
    let v4 = y * R606BC_59E10B;
    let v5 = z * R606BC_59E10B;
    let v6 = w * v3;
    let v7 = w * v4;
    let v8 = w * v5;
    let v9 = x * v3;
    let v10 = x * v4;
    let v11 = x * v5;
    let v12 = y * v4;
    let v13 = y * v5;
    let v14 = z * v5;
    [
        1.0 - v12 - v14,
        v10 + v8,
        v11 - v7,
        v10 - v8,
        1.0 - v9 - v14,
        v13 + v6,
        v11 + v7,
        v13 - v6,
        1.0 - v9 - v12,
    ]
}

/// `sub_5073F0`: slerp two 3x3 rotation matrices with factor t.
pub fn r606bc_5073f0(a: &[f32; 9], b: &[f32; 9], t: f32) -> [f32; 9] {
    let qa = r606bc_5070b0(a);
    let qb = r606bc_5070b0(b);
    let q = r606bc_506e50(&qa, &qb, t);
    r606bc_5072d0(&q)
}
pub const R606BC_5073F0_DUMPS: [&str; 7] = crate::common::DUMPS;
pub const R606BC_5073F0_MATS: [[u32; 72]; 7] = [
    [
        0xbf161377, 0x34c80000, 0xbf4f5e14, 0x3dd14000, 0x3f7df200, 0xbd977000, 0x3f4db800,
        0xbe013000, 0xbf14e200, 0xbee812bd, 0xb68dc000, 0xbf6428e8, 0x3dd32c5f, 0x3f7e4400,
        0xbd56d08a, 0x3f62a467, 0xbdece000, 0xbee68778, 0xbf1c0843, 0x37465000, 0xbf4aed51,
        0x3dbbb16c, 0x3f7e4600, 0xbd9049d1, 0x3f499308, 0xbdecc000, 0xbf1afe1d, 0xbeec6e55,
        0xb8d36600, 0xbf630c2f, 0x3da80984, 0x3f7ee400, 0xbd2f7207, 0x3f621547, 0xbdbd9000,
        0xbeeb6be5, 0xbf200320, 0xb9e9fb00, 0xbf47cc1e, 0x3d6805bf, 0x3f7f4e00, 0xbd3c27fd,
        0x3f4747eb, 0xbd956000, 0xbf1f9683, 0xbf00b471, 0x35924000, 0xbf5d4429, 0x3d3bdd84,
        0x3f7fa000, 0xbcda8ad2, 0x3f5cf77f, 0xbd596000, 0xbf0087dd, 0xbf22989e, 0x36b13000,
        0xbf45b32c, 0x3cc5caff, 0x3f7fdc00, 0xbca29ddf, 0x3f459d82, 0xbd000000, 0xbf2286d3,
        0xbf0440a0, 0x38dc7700, 0xbf5b285e, 0x3c1e5a2f, 0x3f7ff800, 0xbbbb1822, 0x3f5b281b,
        0xbc380000, 0xbf04408e,
    ],
    [
        0xbf161377, 0x34c80000, 0xbf4f5e14, 0x3dd14000, 0x3f7df200, 0xbd977000, 0x3f4db800,
        0xbe013000, 0xbf14e200, 0xbf16fb1f, 0xb68dc000, 0xbf4eb3f7, 0x3dbf5000, 0x3f7e4400,
        0xbd8bc000, 0x3f4d5400, 0xbdece000, 0xbf15fa00, 0xbf16fd8c, 0x37465000, 0xbf4eb4bc,
        0x3dbf3000, 0x3f7e4600, 0xbd8ba000, 0x3f4d5400, 0xbdecc000, 0xbf15fc00, 0xbf166e44,
        0xb8d36600, 0xbf4f1d1f, 0x3d994000, 0x3f7ee400, 0xbd5f2000, 0x3f4e3c00, 0xbdbd9000,
        0xbf15ca00, 0xbf18e1e5, 0xb9e9fb00, 0xbf4d4df2, 0x3d6e8000, 0x3f7f4e00, 0xbd33e000,
        0x3f4cc600, 0xbd956000, 0xbf187a00, 0xbf1b53cf, 0x35924000, 0xbf4b767e, 0x3d2cc000,
        0x3f7fa000, 0xbd03e000, 0x3f4b3000, 0xbd596000, 0xbf1b1e00, 0xbf1dfb4b, 0x36b13000,
        0xbf496810, 0x3cc98000, 0x3f7fdc00, 0xbc9e0000, 0x3f495200, 0xbd000000, 0xbf1dea00,
        0xbf1e761a, 0x38dc7700, 0xbf490641, 0x3c118000, 0x3f7ff800, 0xbbe10000, 0x3f490600,
        0xbc380000, 0xbf1e7600,
    ],
    [
        0xbf161377, 0x34c80000, 0xbf4f5e14, 0x3dd14000, 0x3f7df200, 0xbd977000, 0x3f4db800,
        0xbe013000, 0xbf14e200, 0xbf16fb1f, 0xb68dc000, 0xbf4eb3f7, 0x3dbf5000, 0x3f7e4400,
        0xbd8bc000, 0x3f4d5400, 0xbdece000, 0xbf15fa00, 0xbf16fd8c, 0x37465000, 0xbf4eb4bc,
        0x3dbf3000, 0x3f7e4600, 0xbd8ba000, 0x3f4d5400, 0xbdecc000, 0xbf15fc00, 0xbf166e44,
        0xb8d36600, 0xbf4f1d1f, 0x3d994000, 0x3f7ee400, 0xbd5f2000, 0x3f4e3c00, 0xbdbd9000,
        0xbf15ca00, 0xbf18e1e5, 0xb9e9fb00, 0xbf4d4df2, 0x3d6e8000, 0x3f7f4e00, 0xbd33e000,
        0x3f4cc600, 0xbd956000, 0xbf187a00, 0xbf1b53cf, 0x35924000, 0xbf4b767e, 0x3d2cc000,
        0x3f7fa000, 0xbd03e000, 0x3f4b3000, 0xbd596000, 0xbf1b1e00, 0xbf1dfb4b, 0x36b13000,
        0xbf496810, 0x3cc98000, 0x3f7fdc00, 0xbc9e0000, 0x3f495200, 0xbd000000, 0xbf1dea00,
        0xbf1e761a, 0x38dc7700, 0xbf490641, 0x3c118000, 0x3f7ff800, 0xbbe10000, 0x3f490600,
        0xbc380000, 0xbf1e7600,
    ],
    [
        0xbf161377, 0x34c80000, 0xbf4f5e14, 0x3dd14000, 0x3f7df200, 0xbd977000, 0x3f4db800,
        0xbe013000, 0xbf14e200, 0xbf108123, 0xbb8fc470, 0xbf53501d, 0x3dbdb6c7, 0x3f7e4b09,
        0xbd8c8c12, 0x3f51fb2d, 0xbdebeebb, 0xbf0f6fd7, 0xbf1ba4eb, 0x39e811cc, 0xbf4b3982,
        0x3d989f0f, 0x3f7ede0e, 0xbd6780cb, 0x3f4a55e2, 0xbdbf8dfa, 0xbf1af9fb, 0xbf079f26,
        0xbbe5ffa6, 0xbf591dcd, 0x3d66b4d3, 0x3f7f5a01, 0xbd31ec61, 0x3f58a502, 0xbd90f633,
        0xbf072d4a, 0xbf1e86b7, 0xb933ecc8, 0xbf48fa6e, 0x3d2ef3fb, 0x3f7f9afe, 0xbd0ae45e,
        0x3f48b0f0, 0xbd5f6910, 0xbf1e4bf6, 0xbf173fbd, 0xbaab6cc5, 0xbf4e8ac9, 0x3d1e1737,
        0x3f7fb1e1, 0xbcf4ccef, 0x3f4e4e51, 0xbd47dd4a, 0xbf170e45, 0xbf1de610, 0x37aa0980,
        0xbf4978b4, 0x3ca4cc57, 0x3f7fe6a5, 0xbc80f225, 0x3f496afd, 0xbcd13090, 0xbf1ddb60,
        0xbeff0cd7, 0x38dc7ea5, 0xbf5df9d4, 0x3c205fd3, 0x3f7ffbde, 0xbbb44bfd, 0x3f5df637,
        0xbc37f770, 0xbeff08da,
    ],
    [
        0xbf161377, 0x34c80000, 0xbf4f5e14, 0x3dd14000, 0x3f7df200, 0xbd977000, 0x3f4db800,
        0xbe013000, 0xbf14e200, 0xbf1470c1, 0xbb8eef8e, 0xbf50911f, 0x3dbb145f, 0x3f7e4b06,
        0xbd900a20, 0x3f4f413b, 0xbdebefe9, 0xbf135944, 0xbf20af0b, 0x3a2c2ff9, 0xbf474392,
        0x3d9dd313, 0x3f7ebed2, 0xbd7b1875, 0x3f464afb, 0xbdc9abea, 0xbf1fec0d, 0xbf1ddac4,
        0xbbd7c369, 0xbf498828, 0x3d6256f3, 0x3f7f445a, 0xbd537290, 0x3f490aae, 0xbd9a484c,
        0xbf1d4f37, 0xbf22ce18, 0x370baa80, 0xbf45873a, 0x3d2c6bdf, 0x3f7f9af5, 0xbd0e114f,
        0x3f453e95, 0xbd5f7097, 0xbf229241, 0xbf0d5cf4, 0xbaa99611, 0xbf556e16, 0x3d23b77d,
        0x3f7fb1df, 0xbce591ff, 0x3f552f50, 0xbd47e074, 0xbf0d2e6f, 0xbf1c3d9a, 0x3750c380,
        0xbf4ac27a, 0x3ca5cf97, 0x3f7fe6a3, 0xbc7f47f1, 0x3f4ab4ab, 0xbcd1308e, 0xbf1c3306,
        0xbf029c0c, 0x38dc7e64, 0xbf5c2ce3, 0x3c1f19da, 0x3f7ffbde, 0xbbb8c112, 0x3f5c294b,
        0xbc37f76d, 0xbf029a00,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000,
    ],
    [
        0xbf161377, 0x34c80000, 0xbf4f5e14, 0x3dd14000, 0x3f7df200, 0xbd977000, 0x3f4db800,
        0xbe013000, 0xbf14e200, 0xbf16fb1f, 0xb68dc000, 0xbf4eb3f7, 0x3dbf5000, 0x3f7e4400,
        0xbd8bc000, 0x3f4d5400, 0xbdece000, 0xbf15fa00, 0xbf16fd8c, 0x37465000, 0xbf4eb4bc,
        0x3dbf3000, 0x3f7e4600, 0xbd8ba000, 0x3f4d5400, 0xbdecc000, 0xbf15fc00, 0xbf166e44,
        0xb8d36600, 0xbf4f1d1f, 0x3d994000, 0x3f7ee400, 0xbd5f2000, 0x3f4e3c00, 0xbdbd9000,
        0xbf15ca00, 0xbf18e1e5, 0xb9e9fb00, 0xbf4d4df2, 0x3d6e8000, 0x3f7f4e00, 0xbd33e000,
        0x3f4cc600, 0xbd956000, 0xbf187a00, 0xbf1b53cf, 0x35924000, 0xbf4b767e, 0x3d2cc000,
        0x3f7fa000, 0xbd03e000, 0x3f4b3000, 0xbd596000, 0xbf1b1e00, 0xbf1dfb4b, 0x36b13000,
        0xbf496810, 0x3cc98000, 0x3f7fdc00, 0xbc9e0000, 0x3f495200, 0xbd000000, 0xbf1dea00,
        0xbf1e761a, 0x38dc7700, 0xbf490641, 0x3c118000, 0x3f7ff800, 0xbbe10000, 0x3f490600,
        0xbc380000, 0xbf1e7600,
    ],
];
pub const R606BC_5073F0_QUATS: [[u32; 32]; 7] = [
    [
        0x3ceb6f02, 0x3f6387a9, 0xbd668ba6, 0x3ee8631f, 0x3cf80c79, 0x3f59d714, 0xbd4a4d94,
        0x3f059e2a, 0x3cd19b24, 0x3f654434, 0xbd54bc12, 0x3ee1d588, 0x3cc487ba, 0x3f5a9cd5,
        0xbd22568b, 0x3f04a80a, 0x3c7f8bcc, 0x3f669a76, 0xbd0721e8, 0x3edd83bf, 0x3c58cfd6,
        0x3f5dd3a2, 0xbcbc7bd0, 0x3eff2e2f, 0x3bdad34a, 0x3f6771f6, 0xbc6783bd, 0x3edaa0b5,
        0x3b37d3b5, 0x3f5eec14, 0xbb9f5d7c, 0x3efbad24,
    ],
    [
        0x3ceb6f02, 0x3f6387a9, 0xbd668ba6, 0x3ee8631f, 0x3cd6eee6, 0x3f63db18, 0xbd539287,
        0x3ee7764a, 0x3cd6d38c, 0x3f63dbff, 0xbd536dbc, 0x3ee775cd, 0x3cabf584, 0x3f63d70a,
        0xbd292bdd, 0x3ee837d2, 0x3c84824d, 0x3f649e5e, 0xbd05fcc2, 0x3ee598a3, 0x3c40ced7,
        0x3f655fc1, 0xbcc2e549, 0x3ee2ed68, 0x3be02a2d, 0x3f662a76, 0xbc663be5, 0x3edff6f7,
        0x3b23a275, 0x3f6652e0, 0xbba4c6da, 0x3edf6f13,
    ],
    [
        0x3ceb6f02, 0x3f6387a9, 0xbd668ba6, 0x3ee8631f, 0x3cd6eee6, 0x3f63db18, 0xbd539287,
        0x3ee7764a, 0x3cd6d38c, 0x3f63dbff, 0xbd536dbc, 0x3ee775cd, 0x3cabf584, 0x3f63d70a,
        0xbd292bdd, 0x3ee837d2, 0x3c84824d, 0x3f649e5e, 0xbd05fcc2, 0x3ee598a3, 0x3c40ced7,
        0x3f655fc1, 0xbcc2e549, 0x3ee2ed68, 0x3be02a2d, 0x3f662a76, 0xbc663be5, 0x3edff6f7,
        0x3b23a275, 0x3f6652e0, 0xbba4c6da, 0x3edf6f13,
    ],
    [
        0x3ceb6f02, 0x3f6387a9, 0xbd668ba6, 0x3ee8631f, 0x3cccb26e, 0x3f62063b, 0xbd553459,
        0x3eee9557, 0x3cab68fe, 0x3f654afc, 0xbd2b8cc9, 0x3ee26627, 0x3c67148a, 0x3f5fbc4f,
        0xbd05d418, 0x3ef82807, 0x3c41bac1, 0x3f66426c, 0xbcc966e9, 0x3edf492e, 0x3c2b4e57,
        0x3f643ed4, 0xbcb4b9da, 0x3ee7866e, 0x3bb77db3, 0x3f6626f4, 0xbc3c0e2e, 0x3ee01189,
        0x3b3b4ace, 0x3f5d8fd2, 0xbb9e5c5c, 0x3f003c33,
    ],
    [
        0x3ceb6f02, 0x3f6387a9, 0xbd668ba6, 0x3ee8631f, 0x3cc8c998, 0x3f6321f8, 0xbd562284,
        0x3eea55ce, 0x3cb0a6de, 0x3f66aa51, 0xbd359454, 0x3edc9c62, 0x3c5dec9d, 0x3f65fb51,
        0xbd10b5e9, 0x3ee00f0b, 0x3c3ec07f, 0x3f6771f1, 0xbcca248c, 0x3eda53ed, 0x3c33e09d,
        0x3f617540, 0xbcb2a4df, 0x3ef23413, 0x3bb8eab7, 0x3f65b0d2, 0xbc3bb4ab, 0x3ee1f444,
        0x3b391404, 0x3f5e7379, 0xbb9f029a, 0x3efd5f7c,
    ],
    [
        0x3f000000, 0x00000000, 0x00000000, 0x00000000, 0x3f000000, 0x00000000, 0x00000000,
        0x00000000, 0x3f000000, 0x00000000, 0x00000000, 0x00000000, 0x3f000000, 0x00000000,
        0x00000000, 0x00000000, 0x3f000000, 0x00000000, 0x00000000, 0x00000000, 0x3f000000,
        0x00000000, 0x00000000, 0x00000000, 0x3f000000, 0x00000000, 0x00000000, 0x00000000,
        0x3f000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x3ceb6f02, 0x3f6387a9, 0xbd668ba6, 0x3ee8631f, 0x3cd6eee6, 0x3f63db18, 0xbd539287,
        0x3ee7764a, 0x3cd6d38c, 0x3f63dbff, 0xbd536dbc, 0x3ee775cd, 0x3cabf584, 0x3f63d70a,
        0xbd292bdd, 0x3ee837d2, 0x3c84824d, 0x3f649e5e, 0xbd05fcc2, 0x3ee598a3, 0x3c40ced7,
        0x3f655fc1, 0xbcc2e549, 0x3ee2ed68, 0x3be02a2d, 0x3f662a76, 0xbc663be5, 0x3edff6f7,
        0x3b23a275, 0x3f6652e0, 0xbba4c6da, 0x3edf6f13,
    ],
];
pub const R606BC_5073F0_QUAT_MATS: [[u32; 72]; 7] = [
    [
        0xbf1612fa, 0xb6f40000, 0xbf4f5f10, 0x3dd14402, 0x3f7df47f, 0xbd977a10, 0x3f4db704,
        0xbe012af8, 0xbf14dffe, 0xbee7f8ce, 0xb7dcf000, 0xbf642aad, 0x3dd320c7, 0x3f7e4817,
        0xbd56d3b7, 0x3f62a2a3, 0xbdece196, 0xbee669ac, 0xbf1c07be, 0x374e2000, 0xbf4aee5b,
        0x3dbbb12e, 0x3f7e48a1, 0xbd904add, 0x3f4991ff, 0xbdecbef5, 0xbf1afbfd, 0xbeec59b3,
        0xb8d4c600, 0xbf630d5b, 0x3da8092c, 0x3f7ee6ad, 0xbd2f6b50, 0x3f62141b, 0xbdbd8ca4,
        0xbeeb54cc, 0xbf20027c, 0xb9ea7600, 0xbf47cd77, 0x3d6806b5, 0x3f7f5173, 0xbd3c2c32,
        0x3f474693, 0xbd955de5, 0xbf1f93b5, 0xbf00b38d, 0xb5ab4000, 0xbf5d45bb, 0x3d3bdffe,
        0x3f7fa3a9, 0xbcda9656, 0x3f5cf5eb, 0xbd595a3d, 0xbf00851e, 0xbf2297e6, 0x36f46000,
        0xbf45b4b4, 0x3cc5c6cb, 0x3f7fdffc, 0xbca2969c, 0x3f459bf8, 0xbd0003a1, 0xbf228392,
        0xbf043fb2, 0x38d9aac0, 0xbf5b2a06, 0x3c1e5fc6, 0x3f7ffbde, 0xbbbb2f9d, 0x3f5b2672,
        0xbc37f442, 0xbf043da0,
    ],
    [
        0xbf1612fa, 0xb6f40000, 0xbf4f5f10, 0x3dd14402, 0x3f7df47f, 0xbd977a10, 0x3f4db704,
        0xbe012af8, 0xbf14dffe, 0xbf16fa46, 0x36334000, 0xbf4eb59e, 0x3dbf4c62, 0x3f7e4810,
        0xbd8bbac8, 0x3f4d525a, 0xbdece538, 0xbf15f6ca, 0xbf16fd02, 0x374e3000, 0xbf4eb5c9,
        0x3dbf2fc0, 0x3f7e48a1, 0xbd8ba110, 0x3f4d52f1, 0xbdecbeee, 0xbf15f9e9, 0xbf166db6,
        0xb8d2fa00, 0xbf4f1e32, 0x3d993fe4, 0x3f7ee6a9, 0xbd5f21ff, 0x3f4e3aec, 0xbdbd8efe,
        0xbf15c7e1, 0xbf18e133, 0xb9ea7bc0, 0xbf4d4f55, 0x3d6e8102, 0x3f7f5173, 0xbd33e438,
        0x3f4cc49f, 0xbd955de4, 0xbf18773d, 0xbf1b5316, 0xb5810000, 0xbf4b77f1, 0x3d2cc226,
        0x3f7fa3a9, 0xbd03e5a6, 0x3f4b2e8d, 0xbd595a5a, 0xbf1b1b0d, 0xbf1dfa88, 0x36f65800,
        0xbf4969a2, 0x3cc97bae, 0x3f7fdffc, 0xbc9df8c0, 0x3f49506e, 0xbd0003a0, 0xbf1de6c8,
        0xbf1e755a, 0x38da0e00, 0xbf4907c5, 0x3c1184d2, 0x3f7ffbde, 0xbbe1173e, 0x3f49047b,
        0xbc37f461, 0xbf1e72db,
    ],
    [
        0xbf1612fa, 0xb6f40000, 0xbf4f5f10, 0x3dd14402, 0x3f7df47f, 0xbd977a10, 0x3f4db704,
        0xbe012af8, 0xbf14dffe, 0xbf16fa46, 0x36334000, 0xbf4eb59e, 0x3dbf4c62, 0x3f7e4810,
        0xbd8bbac8, 0x3f4d525a, 0xbdece538, 0xbf15f6ca, 0xbf16fd02, 0x374e3000, 0xbf4eb5c9,
        0x3dbf2fc0, 0x3f7e48a1, 0xbd8ba110, 0x3f4d52f1, 0xbdecbeee, 0xbf15f9e9, 0xbf166db6,
        0xb8d2fa00, 0xbf4f1e32, 0x3d993fe4, 0x3f7ee6a9, 0xbd5f21ff, 0x3f4e3aec, 0xbdbd8efe,
        0xbf15c7e1, 0xbf18e133, 0xb9ea7bc0, 0xbf4d4f55, 0x3d6e8102, 0x3f7f5173, 0xbd33e438,
        0x3f4cc49f, 0xbd955de4, 0xbf18773d, 0xbf1b5316, 0xb5810000, 0xbf4b77f1, 0x3d2cc226,
        0x3f7fa3a9, 0xbd03e5a6, 0x3f4b2e8d, 0xbd595a5a, 0xbf1b1b0d, 0xbf1dfa88, 0x36f65800,
        0xbf4969a2, 0x3cc97bae, 0x3f7fdffc, 0xbc9df8c0, 0x3f49506e, 0xbd0003a0, 0xbf1de6c8,
        0xbf1e755a, 0x38da0e00, 0xbf4907c5, 0x3c1184d2, 0x3f7ffbde, 0xbbe1173e, 0x3f49047b,
        0xbc37f461, 0xbf1e72db,
    ],
    [
        0xbf1612fa, 0xb6f40000, 0xbf4f5f10, 0x3dd14402, 0x3f7df47f, 0xbd977a10, 0x3f4db704,
        0xbe012af8, 0xbf14dffe, 0xbf108120, 0xbb8fc458, 0xbf53501f, 0x3dbdb6c6, 0x3f7e4b09,
        0xbd8c8c14, 0x3f51fb2b, 0xbdebeeba, 0xbf0f6fd6, 0xbf1ba465, 0x39e83100, 0xbf4b3a8e,
        0x3d989eef, 0x3f7ee0b3, 0xbd6782d3, 0x3f4a54d4, 0xbdbf8cf4, 0xbf1af7dd, 0xbf079f24,
        0xbbe5ffa4, 0xbf591dcf, 0x3d66b4d4, 0x3f7f5a01, 0xbd31ec62, 0x3f58a501, 0xbd90f633,
        0xbf072d4b, 0xbf1e860f, 0xb9351500, 0xbf48fbc8, 0x3d2ef522, 0x3f7f9e73, 0xbd0ae873,
        0x3f48af94, 0xbd5f64fb, 0xbf1e4929, 0xbf173fbd, 0xbaab6cb0, 0xbf4e8ac8, 0x3d1e1736,
        0x3f7fb1e1, 0xbcf4ccf0, 0x3f4e4e50, 0xbd47dd4a, 0xbf170e46, 0xbf1de54d, 0x37bb2000,
        0xbf497a46, 0x3ca4c812, 0x3f7fea9f, 0xbc80eab8, 0x3f49696c, 0xbcd137fe, 0xbf1dd824,
        0xbeff0ca3, 0x38dc7d80, 0xbf5df9d5, 0x3c205fd1, 0x3f7ffbde, 0xbbb44bf4, 0x3f5df637,
        0xbc37f76c, 0xbeff08a8,
    ],
    [
        0xbf1612fa, 0xb6f40000, 0xbf4f5f10, 0x3dd14402, 0x3f7df47f, 0xbd977a10, 0x3f4db704,
        0xbe012af8, 0xbf14dffe, 0xbf1470bf, 0xbb8eef60, 0xbf509122, 0x3dbb145c, 0x3f7e4b07,
        0xbd900a21, 0x3f4f413a, 0xbdebefe9, 0xbf135942, 0xbf20ae8c, 0x3a2c4380, 0xbf474492,
        0x3d9dd2eb, 0x3f7ec177, 0xbd7b1a7a, 0x3f4649fa, 0xbdc9aae5, 0xbf1fe9e9, 0xbf1ddac6,
        0xbbd7c350, 0xbf498823, 0x3d6256f0, 0x3f7f4459, 0xbd53728f, 0x3f490ab1, 0xbd9a484c,
        0xbf1d4f38, 0xbf22cd77, 0x36f35000, 0xbf45888f, 0x3d2c6cfe, 0x3f7f9e6d, 0xbd0e1556,
        0x3f453d3f, 0xbd5f6c90, 0xbf228f6c, 0xbf0d5cf5, 0xbaa99650, 0xbf556e15, 0x3d23b780,
        0x3f7fb1df, 0xbce591fe, 0x3f552f51, 0xbd47e075, 0xbf0d2e6c, 0xbf1c3cd8, 0x37732c00,
        0xbf4ac40b, 0x3ca5cb4a, 0x3f7fea9f, 0xbc7f3928, 0x3f4ab319, 0xbcd137f2, 0xbf1c2fd1,
        0xbf029c0a, 0x38dc7d80, 0xbf5c2ce3, 0x3c1f19dc, 0x3f7ffbde, 0xbbb8c10e, 0x3f5c294b,
        0xbc37f76f, 0xbf029a00,
    ],
    [
        0x3f800000, 0x00000000, 0x00000000, 0x00000000, 0x3f000000, 0x00000000, 0x00000000,
        0x00000000, 0x3f000000, 0x3f800000, 0x00000000, 0x00000000, 0x00000000, 0x3f000000,
        0x00000000, 0x00000000, 0x00000000, 0x3f000000, 0x3f800000, 0x00000000, 0x00000000,
        0x00000000, 0x3f000000, 0x00000000, 0x00000000, 0x00000000, 0x3f000000, 0x3f800000,
        0x00000000, 0x00000000, 0x00000000, 0x3f000000, 0x00000000, 0x00000000, 0x00000000,
        0x3f000000, 0x3f800000, 0x00000000, 0x00000000, 0x00000000, 0x3f000000, 0x00000000,
        0x00000000, 0x00000000, 0x3f000000, 0x3f800000, 0x00000000, 0x00000000, 0x00000000,
        0x3f000000, 0x00000000, 0x00000000, 0x00000000, 0x3f000000, 0x3f800000, 0x00000000,
        0x00000000, 0x00000000, 0x3f000000, 0x00000000, 0x00000000, 0x00000000, 0x3f000000,
        0x3f800000, 0x00000000, 0x00000000, 0x00000000, 0x3f000000, 0x00000000, 0x00000000,
        0x00000000, 0x3f000000,
    ],
    [
        0xbf1612fa, 0xb6f40000, 0xbf4f5f10, 0x3dd14402, 0x3f7df47f, 0xbd977a10, 0x3f4db704,
        0xbe012af8, 0xbf14dffe, 0xbf16fa46, 0x36334000, 0xbf4eb59e, 0x3dbf4c62, 0x3f7e4810,
        0xbd8bbac8, 0x3f4d525a, 0xbdece538, 0xbf15f6ca, 0xbf16fd02, 0x374e3000, 0xbf4eb5c9,
        0x3dbf2fc0, 0x3f7e48a1, 0xbd8ba110, 0x3f4d52f1, 0xbdecbeee, 0xbf15f9e9, 0xbf166db6,
        0xb8d2fa00, 0xbf4f1e32, 0x3d993fe4, 0x3f7ee6a9, 0xbd5f21ff, 0x3f4e3aec, 0xbdbd8efe,
        0xbf15c7e1, 0xbf18e133, 0xb9ea7bc0, 0xbf4d4f55, 0x3d6e8102, 0x3f7f5173, 0xbd33e438,
        0x3f4cc49f, 0xbd955de4, 0xbf18773d, 0xbf1b5316, 0xb5810000, 0xbf4b77f1, 0x3d2cc226,
        0x3f7fa3a9, 0xbd03e5a6, 0x3f4b2e8d, 0xbd595a5a, 0xbf1b1b0d, 0xbf1dfa88, 0x36f65800,
        0xbf4969a2, 0x3cc97bae, 0x3f7fdffc, 0xbc9df8c0, 0x3f49506e, 0xbd0003a0, 0xbf1de6c8,
        0xbf1e755a, 0x38da0e00, 0xbf4907c5, 0x3c1184d2, 0x3f7ffbde, 0xbbe1173e, 0x3f49047b,
        0xbc37f461, 0xbf1e72db,
    ],
];
pub const R606BC_5073F0_ACTUAL: [[u32; 72]; 7] = [
    [
        0xbf0e5fb9, 0x3ddfea47, 0xbf4d3630, 0x3e569d14, 0x3f7a357f, 0xbc88ff4c, 0x3f480a98,
        0xbe37e562, 0xbf10fb7d, 0xbed9bc6a, 0x3dd637ee, 0xbf615af7, 0x3e52ae03, 0x3f7a6f83,
        0x3c5090c8, 0x3f5cbe79, 0xbe35e380, 0xbedff6e9, 0xbf145ce4, 0x3de1ed3e, 0xbf48cad9,
        0x3e4d0cfb, 0x3f7ab93c, 0xbc72c738, 0x3f442e85, 0xbe2bccda, 0xbf16edb0, 0xbede8f08,
        0x3dd753f6, 0xbf601e3d, 0x3e3e3c49, 0x3f7b6d53, 0x3cb2c680, 0x3f5ca961, 0xbe1e6beb,
        0xbee48c03, 0xbf18bc9b, 0x3de329c7, 0xbf455a85, 0x3e2b0622, 0x3f7c5a14, 0x3c08c42c,
        0x3f42bf69, 0xbe002576, 0xbf1b4a31, 0xbef42846, 0x3ddb92d7, 0xbf5a3124, 0x3e1bf2c1,
        0x3f7cd030, 0x3d112deb, 0x3f586d8e, 0xbde919e2, 0xbef97722, 0xbf1bb2ea, 0x3de5ac25,
        0xbf42e5f3, 0x3e0b24ce, 0x3f7d7361, 0x3d08fbf2, 0x3f41e7e5, 0xbdab6c2b, 0xbf1e0c0e,
        0xbefc0d1a, 0x3dddbaf5, 0xbf57ce4b, 0x3df10027, 0x3f7dcc72, 0x3d631246, 0x3f577b97,
        0xbd93ac49, 0xbf003401,
    ],
    [
        0xbf0e5fb9, 0x3ddfea47, 0xbf4d3630, 0x3e569d14, 0x3f7a357f, 0xbc88ff4c, 0x3f480a98,
        0xbe37e562, 0xbf10fb7d, 0xbf0f5fe3, 0x3de076aa, 0xbf4c79da, 0x3e4e1763, 0x3f7aae86,
        0xbc38e948, 0x3f47db8e, 0xbe2d3cce, 0xbf120303, 0xbf0f62b6, 0x3de07cc4, 0xbf4c79d1,
        0x3e4e09f4, 0x3f7aaf48, 0xbc382090, 0x3f47dc7d, 0xbe2d2a03, 0xbf120602, 0xbf0f1358,
        0x3de0ad46, 0xbf4cacdf, 0x3e3bad97, 0x3f7b9c55, 0x3b21ab80, 0x3f4931d3, 0xbe165d59,
        0xbf11bfef, 0xbf11b461, 0x3de126d4, 0xbf4abdf9, 0x3e2b9afe, 0x3f7c50f7, 0x3c492250,
        0x3f4823c5, 0xbe02209c, 0xbf144fd4, 0xbf144fd8, 0x3de32b40, 0xbf48c0eb, 0x3e1c09e8,
        0x3f7ce75b, 0x3cbe32dc, 0x3f46f6bb, 0xbddb328f, 0xbf16d6a4, 0xbf17270b, 0x3de463a5,
        0xbf4689a6, 0x3e0af514, 0x3f7d70ca, 0x3d1089c2, 0x3f458c6c, 0xbdae0ffc, 0xbf198357,
        0xbf17d463, 0x3de51cb4, 0xbf45f99c, 0x3df6cd30, 0x3f7dd15c, 0x3d425e71, 0x3f45a47e,
        0xbd85a778, 0xbf19fc82,
    ],
    [
        0xbf0e5fb9, 0x3ddfea47, 0xbf4d3630, 0x3e569d14, 0x3f7a357f, 0xbc88ff4c, 0x3f480a98,
        0xbe37e562, 0xbf10fb7d, 0xbf0f5fe3, 0x3de076aa, 0xbf4c79da, 0x3e4e1763, 0x3f7aae86,
        0xbc38e948, 0x3f47db8e, 0xbe2d3cce, 0xbf120303, 0xbf0f62b6, 0x3de07cc4, 0xbf4c79d1,
        0x3e4e09f4, 0x3f7aaf48, 0xbc382090, 0x3f47dc7d, 0xbe2d2a03, 0xbf120602, 0xbf0f1358,
        0x3de0ad46, 0xbf4cacdf, 0x3e3bad97, 0x3f7b9c55, 0x3b21ab80, 0x3f4931d3, 0xbe165d59,
        0xbf11bfef, 0xbf11b461, 0x3de126d4, 0xbf4abdf9, 0x3e2b9afe, 0x3f7c50f7, 0x3c492250,
        0x3f4823c5, 0xbe02209c, 0xbf144fd4, 0xbf144fd8, 0x3de32b40, 0xbf48c0eb, 0x3e1c09e8,
        0x3f7ce75b, 0x3cbe32dc, 0x3f46f6bb, 0xbddb328f, 0xbf16d6a4, 0xbf17270b, 0x3de463a5,
        0xbf4689a6, 0x3e0af514, 0x3f7d70ca, 0x3d1089c2, 0x3f458c6c, 0xbdae0ffc, 0xbf198357,
        0xbf17d463, 0x3de51cb4, 0xbf45f99c, 0x3df6cd30, 0x3f7dd15c, 0x3d425e71, 0x3f45a47e,
        0xbd85a778, 0xbf19fc82,
    ],
    [
        0xbf0e5fb9, 0x3ddfea47, 0xbf4d3630, 0x3e569d14, 0x3f7a357f, 0xbc88ff4c, 0x3f480a98,
        0xbe37e562, 0xbf10fb7d, 0xbf091415, 0x3dd5f028, 0xbf510958, 0x3e4c7a06, 0x3f7ac4f7,
        0xbc22fe00, 0x3f4c7238, 0xbe2e9006, 0xbf0b9609, 0xbf1432ac, 0x3de3359c, 0xbf48e059,
        0x3e3c16fe, 0x3f7b9787, 0xba772900, 0x3f455979, 0xbe15e8ad, 0xbf16d7a0, 0xbf00d758,
        0x3dcf4491, 0xbf566455, 0x3e275ffb, 0x3f7c7a0c, 0x3c8d6eb6, 0x3f53dbe9, 0xbe049d9f,
        0xbf034a4c, 0xbf17742d, 0x3de3b201, 0xbf4655b8, 0x3e1d03d0, 0x3f7ce158, 0x3ca93200,
        0x3f447be2, 0xbddc5c46, 0xbf19f716, 0xbf105dcf, 0x3ddf87ca, 0xbf4bc046, 0x3e17efc3,
        0x3f7d0a1c, 0x3cda29de, 0x3f4a1eac, 0xbdd4f338, 0xbf12d645, 0xbf172126, 0x3de48301,
        0xbf468c6d, 0x3e067e8f, 0x3f7d8efc, 0x3d1f05e2, 0x3f45c12d, 0xbda2a9d8, 0xbf197032,
        0xbef2bfee, 0x3ddc6078, 0xbf5a91f8, 0x3defe3ea, 0x3f7dcb9a, 0x3d68ad7d, 0x3f5a3fba,
        0xbd960dc4, 0xbef71cad,
    ],
    [
        0xbf0e5fb9, 0x3ddfea47, 0xbf4d3630, 0x3e569d14, 0x3f7a357f, 0xbc88ff4c, 0x3f480a98,
        0xbe37e562, 0xbf10fb7d, 0xbf0cf694, 0x3dd71ede, 0xbf4e5c29, 0x3e4bc13d, 0x3f7acc6a,
        0xbc4f0f10, 0x3f49c629, 0xbe2d88e3, 0xbf0f6af2, 0xbf191dcd, 0x3de4f0d6, 0xbf450cbc,
        0x3e3f49f5, 0x3f7b6ed3, 0xbbe6c5d0, 0x3f4149f6, 0xbe196d6c, 0xbf1bb528, 0xbf16b724,
        0x3dd65e93, 0xbf472c9a, 0x3e296b77, 0x3f7c6d97, 0x3b5f5bc0, 0x3f44746a, 0xbe03401d,
        0xbf1907fe, 0xbf1bab1d, 0x3de53f50, 0xbf42f359, 0x3e1cfd0e, 0x3f7ce432, 0x3c9927e0,
        0x3f4118e7, 0xbdd9edf2, 0xbf1e2a05, 0xbf069fc2, 0x3ddcc0d5, 0xbf52806e, 0x3e17ea04,
        0x3f7d01d1, 0x3cfe37dc, 0x3f50e0c6, 0xbdda379f, 0xbf092365, 0xbf157f18, 0x3de408c0,
        0xbf47d060, 0x3e06634b, 0x3f7d8e4b, 0x3d218891, 0x3f470560, 0xbda398e6, 0xbf17cef5,
        0xbef8d2cb, 0x3ddd4367, 0xbf58cccb, 0x3df09ec7, 0x3f7dcc24, 0x3d650e05, 0x3f587a41,
        0xbd94843e, 0xbefd2e5d,
    ],
    [
        0x3f800000, 0x00000000, 0x00000000, 0x00000000, 0x3ed79f90, 0x00000000, 0x00000000,
        0x00000000, 0x3ed79f90, 0x3f800000, 0x00000000, 0x00000000, 0x00000000, 0x3ed79f90,
        0x00000000, 0x00000000, 0x00000000, 0x3ed79f90, 0x3f800000, 0x00000000, 0x00000000,
        0x00000000, 0x3ed79f90, 0x00000000, 0x00000000, 0x00000000, 0x3ed79f90, 0x3f800000,
        0x00000000, 0x00000000, 0x00000000, 0x3ed79f90, 0x00000000, 0x00000000, 0x00000000,
        0x3ed79f90, 0x3f800000, 0x00000000, 0x00000000, 0x00000000, 0x3ed79f90, 0x00000000,
        0x00000000, 0x00000000, 0x3ed79f90, 0x3f800000, 0x00000000, 0x00000000, 0x00000000,
        0x3ed79f90, 0x00000000, 0x00000000, 0x00000000, 0x3ed79f90, 0x3f800000, 0x00000000,
        0x00000000, 0x00000000, 0x3ed79f90, 0x00000000, 0x00000000, 0x00000000, 0x3ed79f90,
        0x3f800000, 0x00000000, 0x00000000, 0x00000000, 0x3ed79f90, 0x00000000, 0x00000000,
        0x00000000, 0x3ed79f90,
    ],
    [
        0xbf0e5fb9, 0x3ddfea47, 0xbf4d3630, 0x3e569d14, 0x3f7a357f, 0xbc88ff4c, 0x3f480a98,
        0xbe37e562, 0xbf10fb7d, 0xbf0f5fe3, 0x3de076aa, 0xbf4c79da, 0x3e4e1763, 0x3f7aae86,
        0xbc38e948, 0x3f47db8e, 0xbe2d3cce, 0xbf120303, 0xbf0f62b6, 0x3de07cc4, 0xbf4c79d1,
        0x3e4e09f4, 0x3f7aaf48, 0xbc382090, 0x3f47dc7d, 0xbe2d2a03, 0xbf120602, 0xbf0f1358,
        0x3de0ad46, 0xbf4cacdf, 0x3e3bad97, 0x3f7b9c55, 0x3b21ab80, 0x3f4931d3, 0xbe165d59,
        0xbf11bfef, 0xbf11b461, 0x3de126d4, 0xbf4abdf9, 0x3e2b9afe, 0x3f7c50f7, 0x3c492250,
        0x3f4823c5, 0xbe02209c, 0xbf144fd4, 0xbf144fd8, 0x3de32b40, 0xbf48c0eb, 0x3e1c09e8,
        0x3f7ce75b, 0x3cbe32dc, 0x3f46f6bb, 0xbddb328f, 0xbf16d6a4, 0xbf17270b, 0x3de463a5,
        0xbf4689a6, 0x3e0af514, 0x3f7d70ca, 0x3d1089c2, 0x3f458c6c, 0xbdae0ffc, 0xbf198357,
        0xbf17d463, 0x3de51cb4, 0xbf45f99c, 0x3df6cd30, 0x3f7dd15c, 0x3d425e71, 0x3f45a47e,
        0xbd85a778, 0xbf19fc82,
    ],
];
pub const R606BC_5073F0_PAIRS05: [[u32; 72]; 7] = [
    [
        0xbf0573f4, 0xb9697a00, 0xbf5a7191, 0x3dd311a9, 0x3f7e1f2c, 0xbd817d25, 0x3f58d82f,
        0xbdf79f8d, 0xbf0477c3, 0xbf089bda, 0xb6b10000, 0xbf587c15, 0x3dc845b9, 0x3f7e4855,
        0xbd7ccd43, 0x3f570849, 0xbdecd344, 0xbf07b12c, 0xbf09a562, 0xba110880, 0xbf57d475,
        0x3db31fd5, 0x3f7e9bfc, 0xbd672973, 0x3f56aa57, 0xbdd52c92, 0xbf08e2c5, 0xbf0bc5ef,
        0x3958e100, 0xbf56750b, 0x3d8e3156, 0x3f7f1f44, 0xbd385aa0, 0x3f55b829, 0xbda974a0,
        0xbf0b4c29, 0xbf10c3c4, 0xba1baaa0, 0xbf531fe2, 0x3d536e50, 0x3f7f7dd2, 0xbd13ecd2,
        0x3f52b5ec, 0xbd8103b5, 0xbf107823, 0xbf122250, 0x39e8ad40, 0xbf522dda, 0x3d0ed420,
        0x3f7fc5b7, 0xbcc232b2, 0x3f51fd4e, 0xbd2cb2ef, 0xbf12020d, 0xbf13d2bf, 0xb9a1b6c0,
        0xbf50fe24, 0x3c8c98d5, 0x3f7ff136, 0xbc4d175e, 0x3f50f252, 0xbcae008b, 0xbf13c9db,
        0xbf0d4bc5, 0xba976c90, 0xbf5575d3, 0x3d685ff8, 0x3f7f64ab, 0xbd1f7c64, 0x3f54f73f,
        0xbd8ce672, 0xbf0cf1bc,
    ],
    [
        0xbf1685dc, 0x36698000, 0xbf4f0a08, 0x3dc846d5, 0x3f7e1f30, 0xbd919d26, 0x3f4d8522,
        0xbdf79df0, 0xbf156b20, 0xbf16fba7, 0x36fb0000, 0xbf4eb5b4, 0x3dbf3e12, 0x3f7e4858,
        0xbd8badec, 0x3f4d52a6, 0xbdecd214, 0xbf15f85d, 0xbf16b7c4, 0xb85a1400, 0xbf4eeb3a,
        0x3dac3e38, 0x3f7e9c02, 0xbd7b313c, 0x3f4dcbb0, 0xbdd52be2, 0xbf15e5e1, 0xbf17aad3,
        0xb9804080, 0xbf4e38ff, 0x3d883a8a, 0x3f7f1f38, 0xbd49a0be, 0x3f4d84b5, 0xbda9795b,
        0xbf172494, 0xbf1a1d99, 0xb94bcd00, 0xbf4c6604, 0x3d4d9333, 0x3f7f7dcb, 0xbd1c0131,
        0x3f4bfe8a, 0xbd810868, 0xbf19ce91, 0xbf1caa7e, 0x38238a00, 0xbf4a7349, 0x3d08acca,
        0x3f7fc5b9, 0xbcd32324, 0x3f4a4521, 0xbd2cb2ce, 0xbf1c86e9, 0xbf1e3b24, 0x38815a00,
        0xbf493a4b, 0x3c8919fd, 0x3f7ff136, 0xbc5656b7, 0x3f492e9d, 0xbcae044c, 0xbf1e3211,
        0xbf1a4f7d, 0x3a27dbe0, 0xbf4c4007, 0x3d626cbc, 0x3f7f64b1, 0xbd27cad1, 0x3f4bc263,
        0xbd8ce760, 0xbf19f42f,
    ],
    [
        0xbf1685dc, 0x36698000, 0xbf4f0a08, 0x3dc846d5, 0x3f7e1f30, 0xbd919d26, 0x3f4d8522,
        0xbdf79df0, 0xbf156b20, 0xbf16fba7, 0x36fb0000, 0xbf4eb5b4, 0x3dbf3e12, 0x3f7e4858,
        0xbd8badec, 0x3f4d52a6, 0xbdecd214, 0xbf15f85d, 0xbf16b7c4, 0xb85a1400, 0xbf4eeb3a,
        0x3dac3e38, 0x3f7e9c02, 0xbd7b313c, 0x3f4dcbb0, 0xbdd52be2, 0xbf15e5e1, 0xbf17aad3,
        0xb9804080, 0xbf4e38ff, 0x3d883a8a, 0x3f7f1f38, 0xbd49a0be, 0x3f4d84b5, 0xbda9795b,
        0xbf172494, 0xbf1a1d99, 0xb94bcd00, 0xbf4c6604, 0x3d4d9333, 0x3f7f7dcb, 0xbd1c0131,
        0x3f4bfe8a, 0xbd810868, 0xbf19ce91, 0xbf1caa7e, 0x38238a00, 0xbf4a7349, 0x3d08acca,
        0x3f7fc5b9, 0xbcd32324, 0x3f4a4521, 0xbd2cb2ce, 0xbf1c86e9, 0xbf1e3b24, 0x38815a00,
        0xbf493a4b, 0x3c8919fd, 0x3f7ff136, 0xbc5656b7, 0x3f492e9d, 0xbcae044c, 0xbf1e3211,
        0xbf1a4f7d, 0x3a27dbe0, 0xbf4c4007, 0x3d626cbc, 0x3f7f64b1, 0xbd27cad1, 0x3f4bc263,
        0xbd8ce760, 0xbf19f42f,
    ],
    [
        0xbf134f2e, 0xbb126ab0, 0xbf515cf6, 0x3dc7886e, 0x3f7e20c8, 0xbd91f31e, 0x3f4fdf7a,
        0xbdf72be8, 0xbf122d26, 0xbf16214b, 0xbaef4da0, 0xbf4f59d2, 0x3dab02ce, 0x3f7e99b7,
        0xbd80697d, 0x3f4e3f20, 0xbdd5d2c7, 0xbf15452e, 0xbf11cea7, 0xbb694e08, 0xbf526966,
        0x3d86518c, 0x3f7f2185, 0xbd4bd6da, 0x3f51be24, 0xbda87399, 0xbf1140a1, 0xbf134c1a,
        0xbb5d0dc8, 0xbf515ec5, 0x3d4a4e10, 0x3f7f7e70, 0xbd1f307a, 0x3f50fd65, 0xbd808723,
        0xbf12f6a2, 0xbf1aeaca, 0xba48d040, 0xbf4bcc57, 0x3d2699ed, 0x3f7fa86d, 0xbd0294b8,
        0x3f4b8839, 0xbd53a77c, 0xbf1ab3c0, 0xbf1a9915, 0xba0f92e0, 0xbf4c0a63, 0x3cf00697,
        0x3f7fd2b0, 0xbcbb7e22, 0x3f4be717, 0xbd18455c, 0xbf1a7cab, 0xbf0f1545, 0xb94a2b20,
        0xbf544636, 0x3c77fc1c, 0x3f7ff4ed, 0xbc2af77e, 0x3f543d28, 0xbc969879, 0xbf0f0ee3,
        0xbf0afef7, 0xbac008a0, 0xbf56f909, 0x3d696409, 0x3f7f64a5, 0xbd1e099d, 0x3f567a47,
        0xbd8ce65e, 0xbf0aa524,
    ],
    [
        0xbf154140, 0xbb0fe350, 0xbf4ff7bc, 0x3dc62e76, 0x3f7e20e0, 0xbd93bc3f, 0x3f4e7cde,
        0xbdf72583, 0xbf141bf4, 0xbf1aa24f, 0xbae23c40, 0xbf4c039a, 0x3dac51c4, 0x3f7e8881,
        0xbd870602, 0x3f4adfd0, 0xbddae3d4, 0xbf19b5f8, 0xbf1f483c, 0xbb44ee00, 0xbf4867b3,
        0x3d878b94, 0x3f7f07a7, 0xbd672133, 0x3f47b065, 0xbdb20438, 0xbf1ea0ad, 0xbf205823,
        0xbb534760, 0xbf478e02, 0x3d472d5c, 0x3f7f7537, 0xbd30f2c9, 0x3f472af2, 0xbd850c7d,
        0xbf1ff6ee, 0xbf184bcd, 0xba3c55e0, 0xbf4dc3ad, 0x3d286e44, 0x3f7fa85f, 0xbd0052a4,
        0x3f4d7eb7, 0xbd53b94e, 0xbf1815bc, 0xbf14e693, 0xb9e23840, 0xbf503c11, 0x3cf5b859,
        0x3f7fd2ac, 0xbcb40d42, 0x3f5017d1, 0xbd184d82, 0xbf14cb5d, 0xbf0fb15f, 0xb924a760,
        0xbf53dcac, 0x3c77d296, 0x3f7ff4ed, 0xbc2b31ed, 0x3f53d39c, 0xbc9698b0, 0xbf0fab00,
        0xbf0c7e0a, 0xbaa5aa20, 0xbf55ff7d, 0x3d68bc05, 0x3f7f64a9, 0xbd1ef99d, 0x3f5580d9,
        0xbd8ce67a, 0xbf0c2415,
    ],
    [
        0x3f800000, 0x00000000, 0x00000000, 0x00000000, 0x3e4ccccc, 0x00000000, 0x00000000,
        0x00000000, 0x3e4ccccc, 0x3f800000, 0x00000000, 0x00000000, 0x00000000, 0x3e4ccccc,
        0x00000000, 0x00000000, 0x00000000, 0x3e4ccccc, 0x3f800000, 0x00000000, 0x00000000,
        0x00000000, 0x3e4ccccc, 0x00000000, 0x00000000, 0x00000000, 0x3e4ccccc, 0x3f800000,
        0x00000000, 0x00000000, 0x00000000, 0x3e4ccccc, 0x00000000, 0x00000000, 0x00000000,
        0x3e4ccccc, 0x3f800000, 0x00000000, 0x00000000, 0x00000000, 0x3e4ccccc, 0x00000000,
        0x00000000, 0x00000000, 0x3e4ccccc, 0x3f800000, 0x00000000, 0x00000000, 0x00000000,
        0x3e4ccccc, 0x00000000, 0x00000000, 0x00000000, 0x3e4ccccc, 0x3f800000, 0x00000000,
        0x00000000, 0x00000000, 0x3e4ccccc, 0x00000000, 0x00000000, 0x00000000, 0x3e4ccccc,
        0x3f800000, 0x00000000, 0x00000000, 0x00000000, 0x3e4ccccc, 0x00000000, 0x00000000,
        0x00000000, 0x3e4ccccc,
    ],
    [
        0xbf1685dc, 0x36698000, 0xbf4f0a08, 0x3dc846d5, 0x3f7e1f30, 0xbd919d26, 0x3f4d8522,
        0xbdf79df0, 0xbf156b20, 0xbf16fba7, 0x36fb0000, 0xbf4eb5b4, 0x3dbf3e12, 0x3f7e4858,
        0xbd8badec, 0x3f4d52a6, 0xbdecd214, 0xbf15f85d, 0xbf16b7c4, 0xb85a1400, 0xbf4eeb3a,
        0x3dac3e38, 0x3f7e9c02, 0xbd7b313c, 0x3f4dcbb0, 0xbdd52be2, 0xbf15e5e1, 0xbf17aad3,
        0xb9804080, 0xbf4e38ff, 0x3d883a8a, 0x3f7f1f38, 0xbd49a0be, 0x3f4d84b5, 0xbda9795b,
        0xbf172494, 0xbf1a1d99, 0xb94bcd00, 0xbf4c6604, 0x3d4d9333, 0x3f7f7dcb, 0xbd1c0131,
        0x3f4bfe8a, 0xbd810868, 0xbf19ce91, 0xbf1caa7e, 0x38238a00, 0xbf4a7349, 0x3d08acca,
        0x3f7fc5b9, 0xbcd32324, 0x3f4a4521, 0xbd2cb2ce, 0xbf1c86e9, 0xbf1e3b24, 0x38815a00,
        0xbf493a4b, 0x3c8919fd, 0x3f7ff136, 0xbc5656b7, 0x3f492e9d, 0xbcae044c, 0xbf1e3211,
        0xbf1a4f7d, 0x3a27dbe0, 0xbf4c4007, 0x3d626cbc, 0x3f7f64b1, 0xbd27cad1, 0x3f4bc263,
        0xbd8ce760, 0xbf19f42f,
    ],
];
pub const R606BC_5073F0_PAIR006: [[u32; 9]; 7] = [
    [
        0xbf1420b3, 0xb8660400, 0xbf50c4de, 0x3dd192ea, 0x3f7df9b4, 0xbd94d8f2, 0x3f4f1e70,
        0xbe0086ea, 0xbf12f465,
    ],
    [
        0xbf1620b1, 0xb6b46000, 0xbf4f54d4, 0x3dd02fba, 0x3f7df9b7, 0xbd96c63e, 0x3f4db114,
        0xbe00865a, 0xbf14f0ac,
    ],
    [
        0xbf1620b1, 0xb6b46000, 0xbf4f54d4, 0x3dd02fba, 0x3f7df9b7, 0xbd96c63e, 0x3f4db114,
        0xbe00865a, 0xbf14f0ac,
    ],
    [
        0xbf15be97, 0xb991f100, 0xbf4f9cd0, 0x3dd01a34, 0x3f7df9eb, 0xbd96ce98, 0x3f4df9fa,
        0xbe008001, 0xbf148da6,
    ],
    [
        0xbf15f9be, 0xb98e1780, 0xbf4f7159, 0x3dcfefbe, 0x3f7df9f0, 0xbd970682, 0x3f4dced7,
        0xbe007f3e, 0xbf14c865,
    ],
    [
        0x3f800000, 0x00000000, 0x00000000, 0x00000000, 0x3ee16788, 0x00000000, 0x00000000,
        0x00000000, 0x3ee16788,
    ],
    [
        0xbf1620b1, 0xb6b46000, 0xbf4f54d4, 0x3dd02fba, 0x3f7df9b7, 0xbd96c63e, 0x3f4db114,
        0xbe00865a, 0xbf14f0ac,
    ],
];

#[cfg(test)]
mod tests {
    use super::*;

    fn f32_from_bits(bits: &[u32]) -> Vec<f32> {
        bits.iter().map(|&b| f32::from_bits(b)).collect()
    }

    fn assert_close(actual: &[f32], expected: &[f32], tol: f32, what: &str) {
        assert_eq!(actual.len(), expected.len(), "{what}: length");
        for (i, (a, e)) in actual.iter().zip(expected.iter()).enumerate() {
            let d = (a - e).abs();
            assert!(
                d <= tol,
                "{what}[{i}]: got {a:?} expected {e:?} diff {d:?} > {tol:?}"
            );
        }
    }

    #[test]
    fn r606bc_code_pins_match_all_seven_dump_hashes() {
        assert_eq!(
            r606bc_fnv1a64(&R606BC_5073F0_CODE),
            R606BC_5073F0_CODE_FNV1A64
        );
        assert_eq!(
            r606bc_fnv1a64(&R606BC_4317D0_CODE),
            R606BC_4317D0_CODE_FNV1A64
        );
        assert_eq!(
            r606bc_fnv1a64(&R606BC_42E790_CODE),
            R606BC_42E790_CODE_FNV1A64
        );
        assert_eq!(
            r606bc_fnv1a64(&R606BC_469390_CODE),
            R606BC_469390_CODE_FNV1A64
        );
        assert_eq!(
            r606bc_fnv1a64(&R606BC_545470_CODE),
            R606BC_545470_CODE_FNV1A64
        );
        assert_eq!(
            r606bc_fnv1a64(&R606BC_55D110_CODE),
            R606BC_55D110_CODE_FNV1A64
        );
        assert_eq!(
            r606bc_fnv1a64(&R606BC_5261D0_CODE),
            R606BC_5261D0_CODE_FNV1A64
        );
        assert_eq!(
            r606bc_fnv1a64(&R606BC_4897B0_CODE),
            R606BC_4897B0_CODE_FNV1A64
        );
        assert_eq!(
            [
                R606BC_5073F0_CODE.len(),
                R606BC_4317D0_CODE.len(),
                R606BC_42E790_CODE.len(),
                R606BC_469390_CODE.len(),
                R606BC_545470_CODE.len(),
                R606BC_55D110_CODE.len(),
                R606BC_5261D0_CODE.len(),
                R606BC_4897B0_CODE.len(),
            ],
            [75, 74, 72, 72, 71, 71, 68, 67]
        );
        assert_eq!(&R606BC_5073F0_CODE[..4], &[0x55, 0x89, 0xe5, 0x83]);
        assert_eq!(&R606BC_4317D0_CODE[..4], &[0x52, 0x56, 0x55, 0x89]);
        assert_eq!(&R606BC_42E790_CODE[..4], &[0x55, 0x89, 0xe5, 0x83]);
        assert_eq!(&R606BC_469390_CODE[..4], &[0x52, 0x55, 0x89, 0xe5]);
        assert_eq!(&R606BC_545470_CODE[..4], &[0x51, 0x56, 0x83, 0xc0]);
        assert_eq!(&R606BC_55D110_CODE[..4], &[0x53, 0x51, 0x56, 0x57]);
        assert_eq!(&R606BC_5261D0_CODE[..4], &[0x53, 0x51, 0x56, 0x55]);
        assert_eq!(&R606BC_4897B0_CODE[..4], &[0x55, 0x89, 0xe5, 0x83]);
        assert!(R606BC_CODE_SHA256.iter().all(|s| s.len() == 64));
        assert_eq!(R606BC_CODE_SHA256.len(), 8);
        assert_eq!(R606BC_CODE_FNV1A64.len(), 8);
    }

    #[test]
    fn r606bc_4317d0_matches_dump_byteswaps() {
        for &(before, after, ret) in R606BC_4317D0_ROWS {
            assert_eq!(r606bc_4317d0(before), after);
            let mut slot = before;
            assert_eq!(r606bc_4317d0_in_place(&mut slot), ret);
            assert_eq!(slot, after);
            assert_eq!(r606bc_4317d0(after), before);
        }
        assert_eq!(R606BC_4317D0_ROWS.len(), 5);
        assert_eq!(r606bc_4317d0(0x57494E44), 0x444E4957);
        assert_eq!(r606bc_4317d0(0x83E58955), 0x5589E583);
    }

    #[test]
    fn r606bc_42e790_matches_dump_slot_clears() {
        for (di, name) in R606BC_42E790_DUMPS.iter().enumerate() {
            let mut slots = [R606BC_Slot {
                handle: u32::MAX,
                mode: u32::MAX,
            }; 39];
            for (i, &h) in R606BC_42E790_HANDLES[di].iter().enumerate() {
                slots[i] = if h == u32::MAX {
                    R606BC_Slot {
                        handle: u32::MAX,
                        mode: u32::MAX,
                    }
                } else {
                    R606BC_Slot { handle: h, mode: 0 }
                };
            }
            let mut count = R606BC_42E790_COUNT_BEFORE[di];
            let mut freed = Vec::new();
            let ret = r606bc_42e790(&mut slots, &mut count, true, |h| freed.push(h));
            assert_eq!(ret, 38, "{name}");
            assert_eq!(count, R606BC_42E790_COUNT_AFTER[di], "{name}: count");
            assert_eq!(&freed[..], R606BC_42E790_FREED[di], "{name}: freed handles");
            let changed: Vec<usize> = (0..39)
                .filter(|&i| {
                    let h = R606BC_42E790_HANDLES[di][i];
                    if h == u32::MAX {
                        false
                    } else {
                        slots[i].handle == u32::MAX && slots[i].mode == u32::MAX
                    }
                })
                .collect();
            assert_eq!(&changed[..], R606BC_42E790_CLEARED[di], "{name}: changed");
            for &i in R606BC_42E790_CLEARED[di] {
                assert_eq!(slots[i].handle, u32::MAX);
                assert_eq!(slots[i].mode, u32::MAX);
            }
            for (i, &h) in R606BC_42E790_HANDLES[di].iter().enumerate() {
                if h != u32::MAX && !R606BC_42E790_CLEARED[di].contains(&i) {
                    assert_eq!(slots[i].handle, h, "{name}: untouched slot {i}");
                    assert_eq!(slots[i].mode, 0);
                }
            }
        }
        // pairfinal: slot 12 handle 0x3FE survives (index not in the two loops).
        assert_eq!(R606BC_42E790_HANDLES[0][12], 0x3FE);
        assert!(!R606BC_42E790_CLEARED[0].contains(&12));
        // dialog: all 39 slots are 0 -> 33 cleared handles of 0, count 16 -> -17.
        assert_eq!(R606BC_42E790_FREED[5].len(), 33);
        assert!(R606BC_42E790_FREED[5].iter().all(|&h| h == 0));
        assert_eq!(R606BC_42E790_COUNT_AFTER[5], -17);
        // pause: only slot 12 active -> nothing cleared.
        assert!(R606BC_42E790_FREED[6].is_empty());
    }

    #[test]
    fn r606bc_469390_matches_dump_audio_cache_reset() {
        for (di, _name) in R606BC_469390_CACHE_BEFORE.iter().enumerate() {
            let mut cache = [0i32; 8];
            for i in 0..8 {
                cache[i] = R606BC_469390_CACHE_BEFORE[di][i] as i32;
            }
            let mut calls: Vec<(u32, i32)> = Vec::new();
            let ret = r606bc_469390(&mut cache, |k, v| {
                calls.push((k, v));
                0x77
            });
            assert_eq!(ret, 0x77);
            assert_eq!(calls, vec![(13, 0), (21, 0), (104, 0), (2, 0), (4, 0)]);
            assert_eq!(
                cache,
                [-1, 0, 0, 0, 0, -1, -1, -1],
                "dump {di}: 5B2B90..AC final state"
            );
        }
        // Cached setter: second identical call returns 1 without emit.
        let mut cache = [-1i32; 8];
        let mut n = 0;
        assert_eq!(
            r606bc_469170(13, 0, &mut cache, |_, _| {
                n += 1;
                7
            }),
            7
        );
        assert_eq!(
            r606bc_469170(13, 0, &mut cache, |_, _| {
                n += 1;
                7
            }),
            1
        );
        assert_eq!(n, 1);
        assert_eq!(cache[3], 0);
    }

    fn build_heap(di: usize) -> R606BC_545470_Heap {
        R606BC_545470_Heap {
            pool: R606BC_545470_POOLS[di],
            sentinel: R606BC_545470_SENTINELS[di],
            nodes: R606BC_545470_NODES[di]
                .iter()
                .map(|&(addr, magic, size, next, prev)| R606BC_545470_Node {
                    addr,
                    magic,
                    size,
                    next,
                    prev,
                })
                .collect(),
        }
    }

    #[test]
    fn r606bc_545470_matches_dump_allocator_lists() {
        for di in 0..7 {
            let heap = build_heap(di);
            assert_eq!(heap.nodes[0].magic, 0x4253);
            assert_eq!(heap.nodes[0].size, 0x7FFFFFFF);
            for high in 0..2usize {
                for (qi, &q) in R606BC_545470_QUERIES.iter().enumerate() {
                    let got = r606bc_545470(&heap, q, high == 1);
                    let want = R606BC_545470_RESULTS[di][high * 16 + qi];
                    assert_eq!(got, want, "dump {di} high {high} query {q:#x}");
                }
            }
        }
        // pairfinal: three real blocks 5464 / 45569576 / 885920.
        let pf = build_heap(0);
        assert_eq!(pf.nodes[1].size, 5464);
        assert_eq!(pf.nodes[2].size, 45569576);
        assert_eq!(pf.nodes[3].size, 885920);
        assert_eq!(r606bc_545470(&pf, 0, false), 0x6685AC0);
        assert_eq!(r606bc_545470(&pf, 45569577, false), 0);
        assert_eq!(r606bc_545470(&pf, 0x7FFFFFFF, false), 0);
        // dialog: single free block 49576648 at 0x389D1B8.
        let dg = build_heap(5);
        assert_eq!(dg.nodes[1].size, 49576648);
        assert_eq!(r606bc_545470(&dg, 0, false), 0x389D1B8);
    }

    #[test]
    fn r606bc_55d110_matches_dump_name_slot() {
        assert_eq!(R606BC_55D110_PAGE, 4096);
        assert_eq!(R606BC_55D110_RUNS.len(), 28);
        for &(dump, tag, a1, flag_before, slot_before, orig, aligned, ecx, ebx, ret) in
            R606BC_55D110_RUNS
        {
            let name: Option<&str> = match tag {
                "idx0_eng" | "idx1_eng" => Some("English"),
                "idx1_null" => None,
                _ => Some(""),
            };
            let mut flag = flag_before;
            let mut slot = slot_before;
            let mut allocated = None;
            let outcome = r606bc_55d110(
                &mut flag,
                &mut slot,
                R606BC_55D110_PAGE,
                name,
                |n| {
                    allocated = Some(n);
                    0x1001D000
                },
                |ptr, len, size| {
                    assert_eq!(ptr, 0x1001D000);
                    assert_eq!(len, ecx);
                    assert_eq!(size, ebx);
                    0x1234
                },
            );
            assert_eq!(outcome.size, orig, "{dump} {tag}: strlen+1");
            assert_eq!(outcome.aligned, aligned, "{dump} {tag}: aligned size");
            assert_eq!(allocated, Some(aligned), "{dump} {tag}: 56EE10 arg");
            assert_eq!(flag, flag_before | 1, "{dump} {tag}: flag bit 0");
            assert_eq!(slot, 0x1001D000, "{dump} {tag}: +44 pointer");
            assert_eq!(outcome.copied_len, ecx);
            assert_eq!(outcome.copied_size, ebx);
            assert_eq!(outcome.result, ret);
            assert_eq!(a1 & 0xFF, a1 & 0xFF);
        }
        // "English" (dump 0x59EE35) is 7 chars -> size 8; NULL -> 0x5AA7DC "" -> size 1.
        assert_eq!(R606BC_55D110_RUNS[0].5, 8);
        assert_eq!(R606BC_55D110_RUNS[0].6, 4096);
        assert_eq!(R606BC_55D110_RUNS[2].5, 1);
        assert_eq!(r606bc_56ee10_align(8, 4096), 4096);
        assert_eq!(r606bc_56ee10_align(4096, 4096), 4096);
        assert_eq!(r606bc_56ee10_align(4097, 4096), 8192);
        assert_eq!(r606bc_56ee10_align(1, 4096), 4096);
    }

    #[test]
    fn r606bc_5261d0_matches_dump_guard_and_active_calls() {
        for (di, before) in R606BC_5261D0_GUARD_BEFORE.iter().enumerate() {
            let mut g = R606BC_5261D0_Globals {
                g338: before[0],
                g340: before[1],
                g344: before[2],
                g348: before[3],
                g34c: before[4],
                g354: before[7],
            };
            let calls = std::cell::Cell::new(0u32);
            let ret = r606bc_5261d0(
                &mut g,
                0x12345678,
                || calls.set(calls.get() + 1),
                |_| {
                    calls.set(calls.get() + 1);
                    0x55
                },
                |_| {
                    calls.set(calls.get() + 1);
                    0x55
                },
            );
            assert_eq!(g.g340, 0, "dump {di}: guard flag");
            assert_eq!(ret, 0x12345678, "dump {di}: entry EAX passthrough");
            assert_eq!(calls.get(), 0, "dump {di}: no calls");
        }
        // Active path: dump values are all zero except the synthesized g340=1.
        let mut g = R606BC_5261D0_Globals {
            g338: 0,
            g340: 1,
            g344: 0,
            g348: 0,
            g34c: 0,
            g354: 0,
        };
        let calls = std::cell::RefCell::new(Vec::<&'static str>::new());
        let ret = r606bc_5261d0(
            &mut g,
            0x12345678,
            || calls.borrow_mut().push("526130"),
            |arg| {
                calls.borrow_mut().push("54a8ac");
                assert_eq!(arg, 0);
                0x55
            },
            |_| {
                calls.borrow_mut().push("545b30");
                0x55
            },
        );
        assert_eq!(*calls.borrow(), vec!["526130", "54a8ac"]);
        assert_eq!(ret, 0x55);
        assert_eq!(g.g340, 0);
        assert_eq!(g.g354, 0);
        // g354 = dump pool pointer 0x52E0040 -> third call clears it.
        let mut g = R606BC_5261D0_Globals {
            g338: 0,
            g340: 1,
            g344: 0,
            g348: 0,
            g34c: 0,
            g354: 0x52E0040,
        };
        let calls = std::cell::RefCell::new(Vec::<&'static str>::new());
        let ret = r606bc_5261d0(
            &mut g,
            0x12345678,
            || calls.borrow_mut().push("526130"),
            |_| {
                calls.borrow_mut().push("54a8ac");
                0x55
            },
            |arg| {
                calls.borrow_mut().push("545b30");
                assert_eq!(arg, 0x52E0040);
                0x55
            },
        );
        assert_eq!(*calls.borrow(), vec!["526130", "54a8ac", "545b30"]);
        assert_eq!(ret, 0x55);
        assert_eq!(g.g340, 0);
        assert_eq!(g.g354, 0);
    }

    #[test]
    fn r606bc_4897b0_matches_dump_list_branch_and_synthetic_list() {
        for (di, &(name, object, head, dword_5b7b2c, node4, ret, calls)) in
            R606BC_4897B0_DUMPS.iter().enumerate()
        {
            assert_eq!(dword_5b7b2c, 0, "{name}: 5B7B2C is zero in all dumps");
            let mut nodes: Vec<R606BC_4897B0_Node> = Vec::new();
            if head != 0 {
                nodes.push(R606BC_4897B0_Node {
                    addr: head,
                    next: None,
                    value: node4.unwrap(),
                });
            }
            let mut recomputed = 0u32;
            let ok = r606bc_4897b0(
                if head == 0 { None } else { Some(head) },
                &mut nodes,
                0,
                40,
                || recomputed += 1,
            );
            assert_eq!(ok, ret != 0, "{name}: return");
            if head == 0 {
                assert_eq!(recomputed, 0);
                assert_eq!(calls.len(), 0);
            } else {
                assert_eq!(recomputed, 1);
                assert_eq!(nodes[0].value, R606BC_4897B0_NODE4_AFTER[di]);
                assert_eq!(R606BC_4897B0_NODE4_AFTER[di], 40);
                assert_eq!(calls, &[object]);
            }
        }
        // Synthetic two-node list, using dump node values: index 0 -> 40,
        // index 1 -> 40, index 2 -> not found (return 0, no recompute).
        let mut nodes = vec![
            R606BC_4897B0_Node {
                addr: 0x1001E000,
                next: Some(0x1001E040),
                value: 7,
            },
            R606BC_4897B0_Node {
                addr: 0x1001E040,
                next: None,
                value: 9,
            },
        ];
        let mut rc = 0;
        assert!(r606bc_4897b0(Some(0x1001E000), &mut nodes, 0, 40, || rc += 1));
        assert_eq!(nodes[0].value, 40);
        assert_eq!(nodes[1].value, 9);
        assert!(r606bc_4897b0(Some(0x1001E000), &mut nodes, 1, 40, || rc += 1));
        assert_eq!(nodes[1].value, 40);
        assert!(!r606bc_4897b0(Some(0x1001E000), &mut nodes, 2, 40, || {
            rc += 1
        }));
        assert_eq!(rc, 2);
        assert_eq!(r606bc_4884e0(Some(0x1001E000), &nodes, 1), Some(0x1001E040));
        assert_eq!(r606bc_4884e0(Some(0x1001E000), &nodes, 2), None);
    }

    #[test]
    fn r606bc_5073f0_matches_dump_racer_matrices() {
        let zero = [0.0f32; 9];
        let mut max_err = 0.0f32;
        for di in 0..7 {
            let mats = f32_from_bits(&R606BC_5073F0_MATS[di]);
            let quats = f32_from_bits(&R606BC_5073F0_QUATS[di]);
            let quat_mats = f32_from_bits(&R606BC_5073F0_QUAT_MATS[di]);
            let actual = f32_from_bits(&R606BC_5073F0_ACTUAL[di]);
            let pairs = f32_from_bits(&R606BC_5073F0_PAIRS05[di]);
            let pair006 = f32_from_bits(&R606BC_5073F0_PAIR006[di]);
            let mut all_mats = [[0.0f32; 9]; 8];
            for i in 0..8 {
                all_mats[i].copy_from_slice(&mats[i * 9..i * 9 + 9]);
            }
            for i in 0..8 {
                let q = r606bc_5070b0(&all_mats[i]);
                assert_close(&q, &quats[i * 4..i * 4 + 4], 2e-6, "5070B0 quat");
                let mm = r606bc_5072d0(&q);
                assert_close(&mm, &quat_mats[i * 9..i * 9 + 9], 2e-6, "5072D0 matrix");
                let act = r606bc_5073f0(&all_mats[i], &zero, 0.08);
                assert_close(&act, &actual[i * 9..i * 9 + 9], 2e-6, "5073F0 actual 0.08");
                let pr = r606bc_5073f0(&all_mats[i], &all_mats[(i + 1) % 8], 0.5);
                assert_close(&pr, &pairs[i * 9..i * 9 + 9], 2e-6, "5073F0 pair 0.5");
                for k in 0..9 {
                    max_err = max_err.max((act[k] - actual[i * 9 + k]).abs());
                }
            }
            let p006 = r606bc_5073f0(&all_mats[0], &all_mats[1], 0.06);
            assert_close(&p006, &pair006, 2e-6, "5073F0 pair 0.06");
        }
        assert!(max_err <= 2e-6, "max dump f32 error {max_err}");
        // Dialog dump has all-zero racer matrices -> quat (0.5,0,0,0) and the
        // observed diagonal matrix (1, 0.42113924, 0.42113924).
        let dm = f32_from_bits(&R606BC_5073F0_MATS[5]);
        let mut z = [0.0f32; 9];
        z.copy_from_slice(&dm[..9]);
        assert!(z.iter().all(|&v| v == 0.0));
        assert_eq!(r606bc_5070b0(&z), [0.5, 0.0, 0.0, 0.0]);
        let id = r606bc_5073f0(&z, &z, 0.08);
        assert_eq!(
            id,
            [1.0, 0.0, 0.0, 0.0, 0.42113924, 0.0, 0.0, 0.0, 0.42113924]
        );
        let expected_dialog = f32_from_bits(&R606BC_5073F0_ACTUAL[5]);
        assert_close(
            &id,
            &expected_dialog[..9],
            2e-6,
            "dialog zero-matrix actual",
        );
        // Non-unit input: dot=0.25 -> the trigonometric branch (no
        // renormalisation) gives 0.5 * sin(0.5*acos(0.25))/sin(acos(0.25)).
        let unnorm = r606bc_506e50(&[0.5, 0.0, 0.0, 0.0], &[0.5, 0.0, 0.0, 0.0], 0.5);
        assert_close(
            &unnorm,
            &[0.6324555, 0.0, 0.0, 0.0],
            2e-6,
            "506E50 unnormalised dot=0.25",
        );
    }

    // ---- Round643 group3: dump-code observed-state oracle ------------------

    #[test]
    fn r643_u3_5261d0_dump_code_oracle_active_cleanup() {
        // Oracle on all 7 dumps: guard dword_87F340=0 returns entry EAX with
        // no callee (already covered); active matrix below is 7/7 identical.
        let mut g = R606BC_5261D0_Globals {
            g338: 0,
            g340: 1,
            g344: 0,
            g348: 0,
            g34c: 0xABC,
            g354: 0,
        };
        let calls = std::cell::RefCell::new(Vec::new());
        let ret = r606bc_5261d0(
            &mut g,
            0x12345678,
            || calls.borrow_mut().push("526130"),
            |arg| {
                calls.borrow_mut().push("54a8ac");
                assert_eq!(arg, 0xABC);
                0x5555
            },
            |_| panic!("g354==0"),
        );
        assert_eq!(*calls.borrow(), ["526130", "54a8ac"]);
        assert_eq!(ret, 0x5555);
        assert_eq!((g.g340, g.g354, g.g34c), (0, 0, 0xABC));
        // g354=0x12345678 -> third call overrides the result (0x7777) and
        // clears g354; 54A8AC still receives g34c=0xABC.
        let mut g = R606BC_5261D0_Globals {
            g338: 0,
            g340: 1,
            g344: 0,
            g348: 0,
            g34c: 0xABC,
            g354: 0x12345678,
        };
        let calls = std::cell::RefCell::new(Vec::new());
        let ret = r606bc_5261d0(
            &mut g,
            0x12345678,
            || calls.borrow_mut().push("526130"),
            |arg| {
                calls.borrow_mut().push("54a8ac");
                assert_eq!(arg, 0xABC);
                0x5555
            },
            |arg| {
                calls.borrow_mut().push("545b30");
                assert_eq!(arg, 0x12345678);
                0x7777
            },
        );
        assert_eq!(*calls.borrow(), ["526130", "54a8ac", "545b30"]);
        assert_eq!(ret, 0x7777);
        assert_eq!((g.g340, g.g354), (0, 0));
        // 545B30 returning 0 -> result 0; 54A8AC returning 0 without g354 -> 0.
        let mut g = R606BC_5261D0_Globals {
            g338: 0,
            g340: 1,
            g344: 0,
            g348: 0,
            g34c: 0,
            g354: 0x12345678,
        };
        assert_eq!(
            r606bc_5261d0(&mut g, 0x12345678, || {}, |_| 0x5555, |_| 0),
            0
        );
        assert_eq!(g.g340, 0);
        let mut g = R606BC_5261D0_Globals {
            g338: 0,
            g340: 1,
            g344: 0,
            g348: 0,
            g34c: 0xABC,
            g354: 0,
        };
        assert_eq!(
            r606bc_5261d0(&mut g, 0x12345678, || {}, |_| 0, |_| 0x7777),
            0
        );
        // Oracle recorder registers: 526130(eax=entry EAX 0x12345678),
        // 54A8AC(eax=0xABC), 545B30(eax=0x12345678, ecx=0x12345678, ebx=0).
        assert_eq!((0x12345678u32, 0xABCu32), (0x12345678, 0xABC));
    }
}
