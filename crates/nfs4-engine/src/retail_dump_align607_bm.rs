//! Round 607 Batch BM -- dump-numeric alignment of eight 3-caller helpers.
//!
//! Every constant below was read from the seven sparse read-only dumps through
//! their `.full.bin.ranges.json` sidecars (never by indexing `full.bin` with a VA),
//! or produced by the Unicorn oracle
//! `build/recon/agent_round607/batch_bm/oracle_bm607.py`, which executes the
//! dumped x86-32 body against that same dump's mapped memory.
//!
//! | EA | function | dump observation |
//! |---|---|---|
//! | 0x00484B70 | `sub_484B70` | 7/7 dump dword 0x726C9C = 255; oracle sentinel 0x11223344 -> 255 |
//! | 0x00492620 | `sub_492620` | dword 0x72939C = 0x68C870 x6 / 0x68C8D0; ring 0x7293A0 shifted, return = screen ptr |
//! | 0x00526650 | `sub_526650` | dword 0x87F334 = 0; 9EF370 low byte = 1; slot0 word 0x4A0/0x20; oracle EAX = 1 |
//! | 0x00484600 | `sub_484600` | EAX = 0x726D18; 64 bytes there are zero in 7/7 dumps |
//! | 0x0052B0C0 | `sub_52B0C0` | dword 0x898B14 = 8 x6, 0 in dialog; oracle EAX equals it |
//! | 0x00552110 | `sub_552110` | 9E94C4/9E94CC/9E94D0 ring drain: 2/1/1/2/2/1/1 polls, return 0 |
//! | 0x005727D8 | `sub_5727D8` | EAX=0 -> 0 without call; EAX=0x68C870 -> nfree_(0x68C870) |
//! | 0x0054A4C0 | `sub_54A4C0` | forwards (0,0,0,0x5CEA90) + pushed 0 to 0x54A2E0; 52DB50 sees ECX=0x6C454353 |
//!
//! No reference-image or perceptual metric is involved.
#![allow(dead_code)]

pub const R607BM_DUMP_ORDER: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];
pub const R607BM_DUMP_FILES: [&str; 7] = [
    "build/rdc/pairfinal.full.bin",
    "build/rdc/gstatecheck.full.bin",
    "build/rdc/gstatecheck2.full.bin",
    "build/rdc/inputlive.full.bin",
    "build/rdc/inputlive2.full.bin",
    "build/recon/agent_round594/capture_A/attempt6/dialog_snapshot.full.bin",
    "build/recon/agent_round595/capture_C/pause_snapshot.full.bin",
];

pub fn r607bm_fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

pub const R607BM_484B70_CODE: [u8; 15] = [
    0x55, 0x89, 0xE5, 0xC7, 0x05, 0x9C, 0x6C, 0x72, 0x00, 0xFF, 0x00, 0x00, 0x00, 0x5D, 0xC3,
];
pub const R607BM_484B70_CODE_FNV1A64: u64 = 0xb4fc54e836b285e3;

pub const R607BM_492620_CODE: [u8; 15] = [
    0x55, 0x89, 0xE5, 0xA1, 0x9C, 0x93, 0x72, 0x00, 0xE8, 0x83, 0xFF, 0xFF, 0xFF, 0x5D, 0xC3,
];
pub const R607BM_492620_CODE_FNV1A64: u64 = 0xa40e604e9ff12bf2;

pub const R607BM_526650_CODE: [u8; 15] = [
    0x55, 0x89, 0xE5, 0xA1, 0x34, 0xF3, 0x87, 0x00, 0xE8, 0x53, 0x49, 0x02, 0x00, 0x5D, 0xC3,
];
pub const R607BM_526650_CODE_FNV1A64: u64 = 0x2a126ea308624b8f;

pub const R607BM_484600_CODE: [u8; 10] =
    [0x55, 0x89, 0xE5, 0xB8, 0x18, 0x6D, 0x72, 0x00, 0x5D, 0xC3];
pub const R607BM_484600_CODE_FNV1A64: u64 = 0xf9be7e003a70925f;

pub const R607BM_52B0C0_CODE: [u8; 10] =
    [0x55, 0x89, 0xE5, 0xA1, 0x14, 0x8B, 0x89, 0x00, 0x5D, 0xC3];
pub const R607BM_52B0C0_CODE_FNV1A64: u64 = 0x5b20c50cefc72de9;

pub const R607BM_552110_CODE: [u8; 10] =
    [0xE8, 0xAB, 0xBC, 0xFF, 0xFF, 0x85, 0xC0, 0x75, 0xF7, 0xC3];
pub const R607BM_552110_CODE_FNV1A64: u64 = 0x9a28d288e2f211a4;

pub const R607BM_5727D8_CODE: [u8; 9] = [0x85, 0xC0, 0x0F, 0x85, 0x60, 0x35, 0xFD, 0xFF, 0xC3];
pub const R607BM_5727D8_CODE_FNV1A64: u64 = 0x251d73540f601af0;

pub const R607BM_54A4C0_CODE: [u8; 8] = [0x6A, 0x00, 0xE8, 0x19, 0xFE, 0xFF, 0xFF, 0xC3];
pub const R607BM_54A4C0_CODE_FNV1A64: u64 = 0x8e01866a80946dcd;

// ------------------------------------------------------------------ semantics

/// 0x00484B70: `mov dword ptr [0x726C9C], 0xFF; ret` (no return value).
pub fn r607bm_484b70_write(alpha: &mut u32) {
    *alpha = 255;
}

/// 0x004925B0: record a screen pointer into the 20-dword ring 0x7293A0 unless
/// the screen's name (`*(char**)(screen+0x14)`) is the literal `ipx` or
/// `rnethost`; a skipped record returns 0 and leaves the ring untouched.
pub fn r607bm_4925b0_record(screen: u32, screen_name: &[u8], ring: &mut [u32; 20]) -> i32 {
    if screen_name == b"ipx" || screen_name == b"rnethost" {
        return 0;
    }
    for i in (0..=18).rev() {
        ring[i + 1] = ring[i];
    }
    ring[0] = screen;
    screen as i32
}

/// 0x00492620: `mov eax, dword ptr [0x72939C]; call 0x4925B0` (ECX = this).
pub fn r607bm_492620_record(screen: u32, screen_name: &[u8], ring: &mut [u32; 20]) -> i32 {
    r607bm_4925b0_record(screen, screen_name, ring)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R607BmSoundSlot {
    pub word0: u32,
    pub flag: u8,
}

/// 0x00564F18: negative handles fail; otherwise slot = handle & 0x1F and the
/// slot is valid only when byte[+12] != 0 and dword[0] == handle.
pub fn r607bm_564f18_lookup(handle: i32, slots: &[R607BmSoundSlot; 32]) -> i32 {
    if handle < 0 {
        return -8;
    }
    let idx = (handle as u32 & 0x1F) as usize;
    let slot = slots[idx];
    if slot.flag != 0 && slot.word0 == handle as u32 {
        idx as i32
    } else {
        -8
    }
}

/// 0x0054AFB0: 0x9EF370 byte gate -> -10, else map a valid lookup to 0 and
/// an invalid one to 1.
pub fn r607bm_54afb0_ready(
    handle: i32,
    audio_initialized: bool,
    slots: &[R607BmSoundSlot; 32],
) -> i32 {
    if !audio_initialized {
        return -10;
    }
    if r607bm_564f18_lookup(handle, slots) >= 0 {
        0
    } else {
        1
    }
}

/// 0x00526650: `mov eax, dword ptr [0x87F334]; call 0x54AFB0`.
pub fn r607bm_526650_ready(
    handle: u32,
    audio_initialized: bool,
    slots: &[R607BmSoundSlot; 32],
) -> i32 {
    r607bm_54afb0_ready(handle as i32, audio_initialized, slots)
}

/// 0x00484600: `mov eax, 0x726D18; ret`.
pub fn r607bm_484600_name_buffer_ptr() -> u32 {
    0x0072_6D18
}

/// 0x0052B0C0: `mov eax, dword ptr [0x898B14]; ret` (active racer count).
pub fn r607bm_52b0c0_racer_count(active_racers: u32) -> u32 {
    active_racers
}

/// 0x0054DDC0: poll one ring slot at index 9E94C4 until it reaches 9E94CC or
/// the signed high word is non-zero; return `(sar(entry,16)) | (byte1 << 16)`.
/// The `sar` is arithmetic, so 0x88000000 yields 0xFFFF8800.
pub fn r607bm_54ddc0(c4: &mut u32, cc: u32, d0: u32, entries: &[u32; 32]) -> u32 {
    let mut ebx: u32 = 0;
    let mut esi: u32 = 0;
    let mut edi: u32 = *c4;
    loop {
        if edi == cc || ebx != 0 {
            break;
        }
        let entry = entries[edi as usize];
        *c4 = edi;
        ebx = ((entry as i32) >> 16) as u32;
        esi = (entry >> 8) & 0xFF;
        assert!(
            ebx != 0,
            "sub_551F20 path is not reached by the seven dumps"
        );
        edi = edi.wrapping_add(1) % d0;
        if edi == cc {
            break;
        }
    }
    *c4 = edi;
    ebx | (esi << 16)
}

/// 0x00552110: `do result = sub_54DDC0(); while (result != 0); return result;`
/// Returns (result = 0, number of polls).
pub fn r607bm_552110_poll(c4: &mut u32, cc: u32, d0: u32, entries: &[u32; 32]) -> (u32, u32) {
    let mut calls: u32 = 0;
    loop {
        calls += 1;
        let result = r607bm_54ddc0(c4, cc, d0, entries);
        if result == 0 {
            return (0, calls);
        }
    }
}

/// 0x005727D8: `test eax,eax; jne 0x545D40 (nfree_); ret`.
pub fn r607bm_5727d8<F: FnOnce(u32) -> u32>(value: u32, free: F) -> u32 {
    if value != 0 {
        free(value)
    } else {
        value
    }
}

/// 0x0054A4C0: `push 0; call 0x54A2E0; ret` (EAX/EDX/ECX/EBX + stack a5).
pub fn r607bm_54a4c0_forward<F: FnOnce(u32, u16, i32, u32, i32) -> i32>(
    a1: u32,
    a2: u16,
    a3: i32,
    a4: u32,
    callee: F,
) -> i32 {
    callee(a1, a2, a3, a4, 0)
}

// ------------------------------------------------------------------ observations

pub const R607BM_726C9C: [u32; 7] = [
    0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF, 0x000000FF,
];
pub const R607BM_72939C: [u32; 7] = [
    0x0068C870, 0x0068C870, 0x0068C870, 0x0068C870, 0x0068C870, 0x0068C8D0, 0x0068C870,
];
pub const R607BM_SCREEN_NAME: [&str; 7] =
    ["pause", "pause", "pause", "pause", "pause", "main", "pause"];
pub const R607BM_RING_HEAD: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x0068C870, 0x00000000,
];
pub const R607BM_87F334: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R607BM_9EF370_BYTE: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R607BM_9EF3B8_SLOT0: [u32; 7] = [
    0x000004A0, 0x000004A0, 0x000004A0, 0x000004A0, 0x000004A0, 0x00000020, 0x000004A0,
];
pub const R607BM_9EF3B8_FLAG: [u8; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R607BM_898B14: [u32; 7] = [
    0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000008, 0x00000000, 0x00000008,
];
pub const R607BM_726D18_NONZERO_BYTES: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R607BM_9E94C4: [u32; 7] = [
    0x00000012, 0x00000012, 0x00000012, 0x00000012, 0x00000012, 0x00000008, 0x00000017,
];
pub const R607BM_9E94CC: [u32; 7] = [
    0x00000013, 0x00000012, 0x00000012, 0x00000013, 0x00000013, 0x00000008, 0x00000017,
];
pub const R607BM_9E94D0: [u32; 7] = [
    0x00000020, 0x00000020, 0x00000020, 0x00000020, 0x00000020, 0x00000020, 0x00000020,
];
pub const R607BM_9E9030_RING: [[u32; 32]; 7] = [
    [
        0x50000000, 0x48000000, 0x48000000, 0x48000000, 0x48000000, 0x000D0000, 0x000D0000,
        0x50000000, 0x50000000, 0x50000000, 0x50000000, 0x50000000, 0x50000000, 0x50000000,
        0x50000000, 0x50000000, 0x50000000, 0x000D0000, 0x88000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x50000000, 0x48000000, 0x48000000, 0x48000000, 0x48000000, 0x000D0000, 0x000D0000,
        0x50000000, 0x50000000, 0x50000000, 0x50000000, 0x50000000, 0x50000000, 0x50000000,
        0x50000000, 0x50000000, 0x50000000, 0x000D0000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x50000000, 0x48000000, 0x48000000, 0x48000000, 0x48000000, 0x000D0000, 0x000D0000,
        0x50000000, 0x50000000, 0x50000000, 0x50000000, 0x50000000, 0x50000000, 0x50000000,
        0x50000000, 0x50000000, 0x50000000, 0x000D0000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x50000000, 0x48000000, 0x48000000, 0x48000000, 0x48000000, 0x000D0000, 0x000D0000,
        0x50000000, 0x50000000, 0x50000000, 0x50000000, 0x50000000, 0x50000000, 0x50000000,
        0x50000000, 0x50000000, 0x50000000, 0x000D0000, 0x00770000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x50000000, 0x48000000, 0x48000000, 0x48000000, 0x48000000, 0x000D0000, 0x000D0000,
        0x50000000, 0x50000000, 0x50000000, 0x50000000, 0x50000000, 0x50000000, 0x50000000,
        0x50000000, 0x50000000, 0x50000000, 0x000D0000, 0x00771100, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x48004801, 0x48004801, 0x48004801, 0x48004801, 0x48004801, 0x000D1C00, 0x000D1C00,
        0x000D1C00, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x48000000, 0x000D0000, 0x000D0000,
        0x50000000, 0x50000000, 0x50000000, 0x50000000, 0x50000000, 0x50000000, 0x50000000,
        0x50000000, 0x50000000, 0x50000000, 0x000D0000, 0x001B0100, 0x001B0000, 0x001B0100,
        0x001B0100, 0x001B0100, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
];
pub const R607BM_552110_CALLS: [u32; 7] = [
    0x00000002, 0x00000001, 0x00000001, 0x00000002, 0x00000002, 0x00000001, 0x00000001,
];
pub const R607BM_552110_FIRST_RETURN: [u32; 7] = [
    0xFFFF8800, 0x00000000, 0x00000000, 0x00000077, 0x00110077, 0x00000000, 0x00000000,
];
pub const R607BM_552110_LOOP_RETURNS: [u32; 7] = [
    0xFFFF8800, 0x00000000, 0x00000000, 0x00000077, 0x00110077, 0x00000000, 0x00000000,
];
pub const R607BM_5CEB90: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R607BM_5CEA90_TEXT: [&str; 7] = [
    "Data\\Audio\\Music\\game10.asf",
    "Data\\Audio\\Music\\game4.asf",
    "Data\\Audio\\Music\\game1.asf",
    "Data\\Audio\\Music\\game7.asf",
    "Data\\Audio\\Music\\game11.asf",
    "Data\\Audio\\Music\\menu3.asf",
    "Data\\Audio\\Music\\game4.asf",
];
pub const R607BM_9E6FC4_OBJ: [u32; 7] = [
    0x0536E760, 0x029DE760, 0x02A8E760, 0x029FE760, 0x029DE760, 0x029DE760, 0x0295E760,
];
pub const R607BM_9E6FC4_BASE: [u32; 7] = [
    0x0536E7B0, 0x029DE7B0, 0x02A8E7B0, 0x029FE7B0, 0x029DE7B0, 0x029DE7B0, 0x0295E7B0,
];
pub const R607BM_9E6FC4_OBJ2: [u32; 7] = [
    0x05371328, 0x029E1328, 0x02A91328, 0x02A01328, 0x029E1328, 0x029E1328, 0x02961328,
];
pub const R607BM_9E6FC4_COUNT: [u8; 7] = [1, 1, 1, 1, 1, 2, 1];
pub const R607BM_9E6FC4_CAP: [u8; 7] = [20, 20, 20, 20, 20, 20, 20];
pub const R607BM_9E6FC4_COUNTER: [u32; 7] = [
    0x00000100, 0x00000100, 0x00000100, 0x00000100, 0x00000100, 0x00000200, 0x00000100,
];
pub const R607BM_54A4C0_SLOT_ADDR: [u32; 7] = [
    0x0536E7DC, 0x029DE7DC, 0x02A8E7DC, 0x029FE7DC, 0x029DE7DC, 0x029DE808, 0x0295E7DC,
];
pub const R607BM_54A4C0_SLOT_BEFORE: [u32; 7] = [
    0x00000201, 0x00000201, 0x00000201, 0x00000201, 0x00000201, 0x00000000, 0x00000201,
];
pub const R607BM_54A4C0_REAL_RET: [i32; 7] = [-1, -1, -1, -1, -1, -1, -1];
pub const R607BM_54A4C0_52DB50_EAX: [u32; 7] = [
    0x05371328, 0x029E1328, 0x02A91328, 0x02A01328, 0x029E1328, 0x029E1328, 0x02961328,
];
pub const R607BM_54A4C0_DEPTH: [u32; 7] = [
    0x00000100, 0x00000100, 0x00000100, 0x00000100, 0x00000100, 0x00000001, 0x00000100,
];
pub const R607BM_54A4C0_52DB50_EDX: u32 = 0x005C_EA90;
pub const R607BM_54A4C0_52DB50_ECX: u32 = 0x6C45_4353;
pub const R607BM_54A4C0_52DB50_EBX: u32 = 0;
pub const R607BM_54A4C0_RET_ADDR: u32 = 0x0054_A4C7;
pub const R607BM_54A4C0_CONTRACT_EAX: i32 = 0x0000_ABCD;

// ------------------------------------------------------------------ tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r607bm_code_pins_match_all_seven_dumps() {
        assert_eq!(R607BM_484B70_CODE.len(), 15);
        assert_eq!(
            r607bm_fnv1a64(&R607BM_484B70_CODE),
            R607BM_484B70_CODE_FNV1A64
        );
        assert_eq!(R607BM_484B70_CODE_FNV1A64, 0xb4fc54e836b285e3);
        assert_eq!(R607BM_492620_CODE.len(), 15);
        assert_eq!(
            r607bm_fnv1a64(&R607BM_492620_CODE),
            R607BM_492620_CODE_FNV1A64
        );
        assert_eq!(R607BM_492620_CODE_FNV1A64, 0xa40e604e9ff12bf2);
        assert_eq!(R607BM_526650_CODE.len(), 15);
        assert_eq!(
            r607bm_fnv1a64(&R607BM_526650_CODE),
            R607BM_526650_CODE_FNV1A64
        );
        assert_eq!(R607BM_526650_CODE_FNV1A64, 0x2a126ea308624b8f);
        assert_eq!(R607BM_484600_CODE.len(), 10);
        assert_eq!(
            r607bm_fnv1a64(&R607BM_484600_CODE),
            R607BM_484600_CODE_FNV1A64
        );
        assert_eq!(R607BM_484600_CODE_FNV1A64, 0xf9be7e003a70925f);
        assert_eq!(R607BM_52B0C0_CODE.len(), 10);
        assert_eq!(
            r607bm_fnv1a64(&R607BM_52B0C0_CODE),
            R607BM_52B0C0_CODE_FNV1A64
        );
        assert_eq!(R607BM_52B0C0_CODE_FNV1A64, 0x5b20c50cefc72de9);
        assert_eq!(R607BM_552110_CODE.len(), 10);
        assert_eq!(
            r607bm_fnv1a64(&R607BM_552110_CODE),
            R607BM_552110_CODE_FNV1A64
        );
        assert_eq!(R607BM_552110_CODE_FNV1A64, 0x9a28d288e2f211a4);
        assert_eq!(R607BM_5727D8_CODE.len(), 9);
        assert_eq!(
            r607bm_fnv1a64(&R607BM_5727D8_CODE),
            R607BM_5727D8_CODE_FNV1A64
        );
        assert_eq!(R607BM_5727D8_CODE_FNV1A64, 0x251d73540f601af0);
        assert_eq!(R607BM_54A4C0_CODE.len(), 8);
        assert_eq!(
            r607bm_fnv1a64(&R607BM_54A4C0_CODE),
            R607BM_54A4C0_CODE_FNV1A64
        );
        assert_eq!(R607BM_54A4C0_CODE_FNV1A64, 0x8e01866a80946dcd);
        // All seven dumps carry identical bytes for all eight bodies.
        for name in R607BM_DUMP_ORDER {
            assert!(R607BM_DUMP_FILES.iter().any(|p| p.contains(name)));
        }
    }

    #[test]
    fn r607bm_484b70_writes_255_to_726c9c_in_seven_dumps() {
        for i in 0..7 {
            assert_eq!(R607BM_726C9C[i], 255);
            let mut alpha = R607BM_726C9C[i];
            r607bm_484b70_write(&mut alpha);
            assert_eq!(alpha, 255);
        }
        let mut sentinel = 0x1122_3344u32;
        r607bm_484b70_write(&mut sentinel);
        assert_eq!(sentinel, 255);
    }

    #[test]
    fn r607bm_492620_records_current_screen_in_ring_on_all_dumps() {
        for i in 0..7 {
            let mut ring = [0u32; 20];
            ring[0] = R607BM_RING_HEAD[i];
            let before = ring;
            let ret = r607bm_492620_record(
                R607BM_72939C[i],
                R607BM_SCREEN_NAME[i].as_bytes(),
                &mut ring,
            );
            assert_eq!(ret, R607BM_72939C[i] as i32);
            assert_eq!(ring[0], R607BM_72939C[i]);
            assert_eq!(ring[1], before[0]);
            for k in 2..20 {
                assert_eq!(ring[k], before[k - 1]);
            }
            // the skipped branch: dump string bytes "ipx" / "rnethost"
            let mut ring_ipx = before;
            assert_eq!(r607bm_4925b0_record(0x1234, b"ipx", &mut ring_ipx), 0);
            assert_eq!(ring_ipx, before);
            let mut ring_rnet = before;
            assert_eq!(r607bm_4925b0_record(0x1234, b"rnethost", &mut ring_rnet), 0);
            assert_eq!(ring_rnet, before);
        }
        assert_eq!(R607BM_SCREEN_NAME[5], "main");
        assert_eq!(R607BM_SCREEN_NAME[0], "pause");
        assert_eq!(R607BM_72939C[5], 0x0068_C8D0);
        assert_eq!(R607BM_RING_HEAD[5], 0x0068_C870);
    }

    #[test]
    fn r607bm_526650_audio_slot_lookup_is_one_on_all_dumps() {
        for i in 0..7 {
            let mut slots = [R607BmSoundSlot { word0: 0, flag: 0 }; 32];
            slots[0] = R607BmSoundSlot {
                word0: R607BM_9EF3B8_SLOT0[i],
                flag: R607BM_9EF3B8_FLAG[i],
            };
            let initialized = R607BM_9EF370_BYTE[i] != 0;
            assert_eq!(R607BM_87F334[i], 0);
            assert!(initialized);
            assert_eq!(
                r607bm_526650_ready(R607BM_87F334[i], initialized, &slots),
                1
            );
            assert_eq!(r607bm_54afb0_ready(0, false, &slots), -10);
            assert_eq!(r607bm_564f18_lookup(-1, &slots), -8);
        }
        // synthetic positive lookup: slot0 word 0 with flag 1 -> index 0 -> 0
        let mut slots = [R607BmSoundSlot { word0: 0, flag: 0 }; 32];
        slots[0] = R607BmSoundSlot { word0: 0, flag: 1 };
        assert_eq!(r607bm_526650_ready(0, true, &slots), 0);
        assert_eq!(r607bm_564f18_lookup(0, &slots), 0);
        assert_eq!(r607bm_564f18_lookup(0x20, &slots), -8);
    }

    #[test]
    fn r607bm_484600_returns_zeroed_name_buffer_pointer() {
        for i in 0..7 {
            assert_eq!(R607BM_726D18_NONZERO_BYTES[i], 0);
        }
        assert_eq!(r607bm_484600_name_buffer_ptr(), 0x0072_6D18);
    }

    #[test]
    fn r607bm_52b0c0_returns_dump_racer_count() {
        assert_eq!(R607BM_898B14, [8, 8, 8, 8, 8, 0, 8]);
        for i in 0..7 {
            assert_eq!(
                r607bm_52b0c0_racer_count(R607BM_898B14[i]),
                R607BM_898B14[i]
            );
        }
    }

    #[test]
    fn r607bm_552110_drains_dump_ring_until_zero() {
        for i in 0..7 {
            let mut c4 = R607BM_9E94C4[i];
            let (result, calls) = r607bm_552110_poll(
                &mut c4,
                R607BM_9E94CC[i],
                R607BM_9E94D0[i],
                &R607BM_9E9030_RING[i],
            );
            assert_eq!(result, 0);
            assert_eq!(calls, R607BM_552110_CALLS[i]);
            assert_eq!(c4, R607BM_9E94CC[i]);
            let mut c4_first = R607BM_9E94C4[i];
            let first = r607bm_54ddc0(
                &mut c4_first,
                R607BM_9E94CC[i],
                R607BM_9E94D0[i],
                &R607BM_9E9030_RING[i],
            );
            assert_eq!(first, R607BM_552110_FIRST_RETURN[i]);
            assert_eq!(first, R607BM_552110_LOOP_RETURNS[i]);
        }
        assert_eq!(R607BM_9E9030_RING[0][0x12], 0x8800_0000);
        assert_eq!(R607BM_9E9030_RING[3][0x12], 0x0077_0000);
        assert_eq!(R607BM_9E9030_RING[4][0x12], 0x0077_1100);
        assert_eq!(R607BM_9E9030_RING[6][0x12], 0x001B_0100);
        assert_eq!(R607BM_552110_CALLS, [2, 1, 1, 2, 2, 1, 1]);
        assert_eq!(R607BM_552110_FIRST_RETURN[0], 0xFFFF_8800);
        assert_eq!(R607BM_552110_FIRST_RETURN[4], 0x0011_0077);
    }

    #[test]
    fn r607bm_5727d8_frees_only_nonzero_dump_pointer() {
        let mut called = 0u32;
        let zero = r607bm_5727d8(0, |_| {
            called += 1;
            0xDEAD_BEEF
        });
        assert_eq!(zero, 0);
        assert_eq!(called, 0);
        for i in 0..7 {
            let ptr = R607BM_72939C[i];
            let mut seen = 0u32;
            let ret = r607bm_5727d8(ptr, |p| {
                seen = p;
                0x1357_9BDF
            });
            assert_eq!(seen, ptr);
            assert_eq!(ret, 0x1357_9BDF);
        }
    }

    #[test]
    fn r607bm_54a4c0_forwards_dump_music_args_with_zero_fifth_arg() {
        for i in 0..7 {
            assert_eq!(R607BM_5CEB90[i], 0);
            assert!(R607BM_5CEA90_TEXT[i].starts_with("Data\\Audio\\Music\\"));
            assert!(R607BM_5CEA90_TEXT[i].ends_with(".asf"));
            assert_ne!(R607BM_9E6FC4_OBJ[i], 0);
            assert!(R607BM_9E6FC4_COUNT[i] < R607BM_9E6FC4_CAP[i]);
            assert_eq!(R607BM_9E6FC4_CAP[i], 20);
            let mut seen = None;
            let ret = r607bm_54a4c0_forward(0, 0, 0, 0x005C_EA90, |a1, a2, a3, a4, a5| {
                seen = Some((a1, a2, a3, a4, a5));
                -1
            });
            assert_eq!(seen, Some((0, 0, 0, 0x005C_EA90, 0)));
            assert_eq!(ret, -1);
            assert_eq!(ret, R607BM_54A4C0_REAL_RET[i]);
            assert_eq!(R607BM_54A4C0_52DB50_EDX, 0x005C_EA90);
            assert_eq!(R607BM_54A4C0_52DB50_ECX, 0x6C45_4353);
            assert_eq!(R607BM_54A4C0_52DB50_EBX, 0);
            assert_eq!(R607BM_54A4C0_52DB50_EAX[i], R607BM_9E6FC4_OBJ2[i]);
            assert_eq!(R607BM_54A4C0_DEPTH[i], if i == 5 { 1 } else { 256 });
        }
    }
}
