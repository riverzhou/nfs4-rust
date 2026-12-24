//! Round 618 Batch FO -- dump-numeric alignment of 14 functions (65-71 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.
//! No image or perceptual metric is used.

#![allow(dead_code)]

/// Dump order used by every `R618FO_*` per-dump array.
pub const R618FO_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R618FO_NAMES: [&str; 14] = [
    "sub_46FCA0",
    "sub_4721B0",
    "sub_517400",
    "sub_5225D0",
    "sub_558870",
    "sub_55DF60",
    "sub_42F100",
    "sub_4A1620",
    "sub_5217A0",
    "sub_5529E0",
    "sub_57E970",
    "sub_402000",
    "sub_4519C0",
    "sub_459E60",
];

pub const R618FO_EAS: [u32; 14] = [
    0x0046FCA0, 0x004721B0, 0x00517400, 0x005225D0, 0x00558870, 0x0055DF60, 0x0042F100, 0x004A1620,
    0x005217A0, 0x005529E0, 0x0057E970, 0x00402000, 0x004519C0, 0x00459E60,
];

pub const R618FO_SIZES: [u16; 14] = [69, 69, 69, 69, 69, 69, 70, 70, 70, 70, 70, 71, 71, 71];

pub const R618FO_CODE_SHA256: [&str; 14] = [
    "d90c4f96d8ce96e024dbde654aac383d57509dba0bff956498df79a2b0bd8f1b",
    "0ed5488839d721d17aadfee1f976a97269091f6cdf505d9d8bb93c4dfe7b2026",
    "09a1ef467b3838fc3d38fd6fde89e202d62e7aab98585e81a1b0545dce9202ae",
    "a15be1d08ab5d221974336782d0c40b547f1837ff9e039dc98ffbe6c0e67d7ab",
    "33cec926b40fd8f41f6e012ef022d3714085752a25737d92fcad71008a617369",
    "f9a62fb81715620ac605fc3e040794f0c881a6b7aa0a5c711185bbb610d1aa39",
    "97336dea309e31db8b558605235bf44bca2c99652b40ec0ea2ae52f7a6ed7f21",
    "cb8b24ae85a0e5e7e472ebf331f65228c16be7d471cbfc0c6eed65ffce334fec",
    "b6d28feb0958374d4e49615bf9d8e774af29a6185af4ea8badc63cbbdcbc5f0a",
    "88ad15cdd6bf2b39b7e6cbb5570570bd9cf2be523d30fad734ba9e6e455bb4ee",
    "c595d540f86af649532768aa83a00345fa8c421665cc360af09cae7d60a34f25",
    "389aa3fab392cef2d12efc7513710ac1413ea31608595acdec5659b8b34d604b",
    "40d5d54ae769512b6561b3a1725ae0ed99737bd5a70280a847c1ecf49667f5f0",
    "19ed71e41f8a10998011d75f34fae2845c5d3ad7cc0f32953607058e4486bc68",
];

pub const R618FO_CODE_FNV64: [u64; 14] = [
    0xD04CE56E2176E7C1,
    0x6933F96B1042C276,
    0xC705C694D57CC21A,
    0x5155E04799B77E38,
    0x1D3E7EC354AFC688,
    0x623E5AB276622B0F,
    0x6A782CFAE6F698EA,
    0x799CD2FCA8B61375,
    0xA379D03C05206B81,
    0xBC2564FC5DC5F009,
    0x466AC055F835B29A,
    0xEEE1891FD0561710,
    0x21702C3D433CD75A,
    0xE52A30531C27BBC8,
];

pub const R618FO_CODE: [&[u8]; 14] = [
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x15, 0x10,
        0x3D, 0x7C, 0x00, 0xA1, 0x18, 0x3D, 0x7C, 0x00, 0x39, 0xD0, 0x74, 0x08, 0x3B, 0x05, 0x14,
        0x3D, 0x7C, 0x00, 0x75, 0x1B, 0x8B, 0x45, 0xFC, 0xE8, 0xF5, 0x1A, 0x02, 0x00, 0x8B, 0x4D,
        0xFC, 0xBB, 0x0D, 0x00, 0x00, 0x00, 0x89, 0xC2, 0x89, 0xC8, 0xE8, 0x94, 0xCD, 0x03, 0x00,
        0xEB, 0xCE, 0x89, 0xEC, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0xF2, 0x83, 0x7D, 0x10, 0x00, 0x75,
        0x08, 0x8D, 0x7D, 0xF8, 0x8D, 0x75, 0x18, 0xEB, 0x1A, 0x83, 0x7D, 0x18, 0x00, 0x74, 0x0E,
        0x8B, 0x45, 0x18, 0x8B, 0x75, 0x14, 0x89, 0x06, 0x8B, 0x45, 0x1C, 0x89, 0x45, 0x14, 0x8D,
        0x7D, 0xF8, 0x8D, 0x75, 0x10, 0xA5, 0xA5, 0x8D, 0x75, 0xF8, 0x89, 0xD7, 0xA5, 0xA5, 0x89,
        0xD0, 0x89, 0xEC, 0x5D, 0x5F, 0x5A, 0xC2, 0x10, 0x00,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x58, 0xC7, 0x05, 0xD8, 0x35, 0x85, 0x00, 0x01,
        0x00, 0x00, 0x00, 0x8D, 0x5D, 0xA8, 0xB8, 0xE0, 0x35, 0x85, 0x00, 0x31, 0xD2, 0xE8, 0xFF,
        0xDF, 0xFC, 0xFF, 0x85, 0xC0, 0x74, 0x15, 0x83, 0x7D, 0xA8, 0x23, 0x7D, 0xE7, 0x8B, 0x5D,
        0xA8, 0x8D, 0x45, 0xA8, 0xFF, 0x14, 0x9D, 0x08, 0xEF, 0x5B, 0x00, 0xEB, 0xD8, 0xA3, 0xD8,
        0x35, 0x85, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB, 0x06, 0x8B,
        0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x3B, 0x05, 0x88, 0xFA, 0x86, 0x00, 0x7D,
        0x1F, 0x8B, 0x45, 0xFC, 0x8B, 0x04, 0x85, 0x60, 0xFA, 0x86, 0x00, 0x80, 0x78, 0x04, 0x00,
        0x75, 0xDF, 0x8B, 0x45, 0xFC, 0x8B, 0x04, 0x85, 0x60, 0xFA, 0x86, 0x00, 0x89, 0xEC, 0x5D,
        0x5A, 0xC3, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x89, 0xC3, 0x8B, 0x40, 0x4C, 0x50, 0xE8, 0x6C, 0x60, 0x03, 0x00, 0xC7,
        0x43, 0x4C, 0xFF, 0xFF, 0xFF, 0xFF, 0xB8, 0x74, 0xC3, 0x9E, 0x00, 0x89, 0xDA, 0xE8, 0x8F,
        0x58, 0x01, 0x00, 0x85, 0xC0, 0x75, 0x04, 0x5A, 0x59, 0x5B, 0xC3, 0xC7, 0x43, 0x28, 0x00,
        0x00, 0x00, 0x00, 0x89, 0xD8, 0x89, 0xDA, 0xFF, 0x53, 0x1C, 0xB8, 0x58, 0xC3, 0x9E, 0x00,
        0xE8, 0x7F, 0x56, 0x01, 0x00, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x56, 0x57, 0x55, 0x83, 0xEC, 0x04, 0x89, 0xC6, 0x89, 0xD7, 0x89, 0xDD, 0x89, 0x0C, 0x24,
        0x8B, 0x54, 0x24, 0x14, 0x8B, 0x5C, 0x24, 0x18, 0xE8, 0xC4, 0x9C, 0x00, 0x00, 0x89, 0xC1,
        0xB8, 0x02, 0x00, 0x00, 0x00, 0xE8, 0x58, 0xF0, 0xFF, 0xFF, 0x89, 0x70, 0x18, 0x89, 0x78,
        0x24, 0x8B, 0x14, 0x24, 0x89, 0x68, 0x2C, 0x89, 0x50, 0x28, 0xE8, 0x34, 0xF1, 0xFF, 0xFF,
        0x83, 0xC4, 0x04, 0x5D, 0x5F, 0x5E, 0xC2, 0x08, 0x00,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xFC,
        0x8B, 0x04, 0x85, 0x3C, 0xF3, 0x5C, 0x00, 0x3B, 0x45, 0xF8, 0x74, 0x27, 0x8B, 0x45, 0xFC,
        0x8B, 0x04, 0x85, 0x3C, 0xF3, 0x5C, 0x00, 0x3B, 0x45, 0xF8, 0x7D, 0x0B, 0x8B, 0x55, 0xFC,
        0x8B, 0x45, 0xF8, 0xE8, 0x4B, 0xFF, 0xFF, 0xFF, 0x8B, 0x55, 0xFC, 0x8B, 0x45, 0xF8, 0x89,
        0x04, 0x95, 0x3C, 0xF3, 0x5C, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x88, 0x00, 0x00, 0x00, 0x81, 0xED, 0x82, 0x00, 0x00,
        0x00, 0xC7, 0x45, 0x7A, 0xFF, 0xFF, 0xFF, 0xFF, 0xC7, 0x45, 0x7E, 0x01, 0x00, 0x00, 0x00,
        0x83, 0x7D, 0x7E, 0x00, 0x74, 0x16, 0x8B, 0x45, 0x7A, 0xFF, 0x45, 0x7A, 0x8B, 0x45, 0x7A,
        0x8D, 0x55, 0xFA, 0xE8, 0x0B, 0xFF, 0xFF, 0xFF, 0x89, 0x45, 0x7E, 0xEB, 0xE4, 0x8B, 0x45,
        0x7A, 0x8D, 0xA5, 0x82, 0x00, 0x00, 0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0x1C, 0x65, 0x82, 0x00, 0x00, 0x75, 0x29, 0x83, 0x3D,
        0x24, 0x4D, 0x7C, 0x00, 0x00, 0x75, 0x07, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31,
        0xC0, 0x8B, 0x15, 0x24, 0x4D, 0x7C, 0x00, 0x8A, 0x04, 0x85, 0xD4, 0x74, 0x85, 0x00, 0x2A,
        0x04, 0x95, 0xD4, 0x74, 0x85, 0x00, 0x5D, 0x5A, 0xC3, 0x8A, 0x15, 0xD0, 0x74, 0x85, 0x00,
        0xA0, 0xD4, 0x74, 0x85, 0x00, 0x28, 0xD0, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x56, 0x57, 0x55, 0x83, 0xEC, 0x04, 0x89, 0xDD, 0x89, 0xCE, 0xB9, 0x01, 0x00, 0x00, 0x00,
        0x8D, 0x7A, 0xFF, 0x31, 0xDB, 0x89, 0x0C, 0x24, 0x85, 0xFF, 0x76, 0x10, 0x8D, 0x0C, 0x28,
        0x89, 0xCA, 0xFF, 0xD6, 0x85, 0xC0, 0x7E, 0x0F, 0x31, 0xDB, 0x89, 0x1C, 0x24, 0x8B, 0x04,
        0x24, 0x83, 0xC4, 0x04, 0x5D, 0x5F, 0x5E, 0xC3, 0x43, 0x89, 0xC8, 0x39, 0xFB, 0x72, 0xDF,
        0x8B, 0x04, 0x24, 0x83, 0xC4, 0x04, 0x5D, 0x5F, 0x5E, 0xC3,
    ],
    &[
        0x51, 0x52, 0x31, 0xD2, 0x8B, 0x0D, 0x20, 0xE3, 0xA1, 0x00, 0x88, 0xC2, 0x80, 0x3C, 0x11,
        0x00, 0x75, 0x13, 0x8B, 0x15, 0x10, 0xE3, 0xA1, 0x00, 0x42, 0x88, 0x42, 0xFF, 0x89, 0x15,
        0x10, 0xE3, 0xA1, 0x00, 0x5A, 0x59, 0xC3, 0xA1, 0x14, 0xE3, 0xA1, 0x00, 0x8A, 0x04, 0x02,
        0x25, 0xFF, 0x00, 0x00, 0x00, 0xE8, 0xC9, 0xFF, 0xFF, 0xFF, 0xA1, 0x1C, 0xE3, 0xA1, 0x00,
        0x8A, 0x04, 0x02, 0x25, 0xFF, 0x00, 0x00, 0x00, 0xEB, 0xBC,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xFC,
        0xF6, 0x80, 0xF8, 0x01, 0x00, 0x00, 0x04, 0x74, 0x0B, 0x8B, 0x55, 0xFC, 0x8B, 0x45, 0xF8,
        0xE8, 0xAD, 0xF7, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0xE8, 0x95, 0xFD, 0xFF, 0xFF, 0x8B, 0x45,
        0xF8, 0x8B, 0x55, 0xFC, 0x89, 0x82, 0x14, 0x0A, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x55,
        0xF8, 0x89, 0x82, 0x14, 0x0A, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x78, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x55,
        0xFC, 0x8B, 0x55, 0xFC, 0x8D, 0x5D, 0x88, 0x31, 0xC0, 0xE8, 0x43, 0xF7, 0xFF, 0xFF, 0x89,
        0x45, 0xF4, 0x83, 0x7D, 0xF4, 0x00, 0x74, 0x16, 0x8B, 0x55, 0x88, 0x8B, 0x45, 0xF8, 0xE8,
        0x8F, 0x09, 0x00, 0x00, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0xEB, 0xD4,
        0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x31, 0xD2, 0x89, 0x15, 0xBC, 0x13, 0x68, 0x00, 0x83, 0x3D,
        0xB8, 0x13, 0x68, 0x00, 0x00, 0x75, 0x2D, 0xBB, 0x01, 0x00, 0x00, 0x00, 0xB8, 0x10, 0x9E,
        0x45, 0x00, 0x89, 0x1D, 0xB8, 0x13, 0x68, 0x00, 0xE8, 0xE5, 0x36, 0x0F, 0x00, 0x89, 0x15,
        0xAC, 0x13, 0x68, 0x00, 0x89, 0x15, 0xB0, 0x13, 0x68, 0x00, 0x89, 0x15, 0xB4, 0x13, 0x68,
        0x00, 0x89, 0x15, 0xB8, 0xA9, 0x81, 0x00, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
];

pub const R618FO_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[(38, 0x004917C0), (55, 0x004ACA70)],
    &[],
    &[(28, 0x004E5420)],
    &[],
    &[(9, 0x0058E8EA), (28, 0x0056E120), (60, 0x0056DF30)],
    &[(23, 0x00567C40), (35, 0x0055CFE0), (55, 0x0055D0D0)],
    &[(48, 0x0042F080)],
    &[(48, 0x004A1560)],
    &[],
    &[],
    &[(50, 0x0057E970)],
    &[(30, 0x004017D0), (38, 0x00401DC0)],
    &[(24, 0x00451120), (44, 0x00452380)],
    &[(38, 0x0054D570)],
];

// ===========================================================================
// Shared helpers
// ===========================================================================

pub fn r618fo_fnv64(data: &[u8]) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// Decode a direct `call rel32` at byte offset `off` in a dumped body.
pub fn r618fo_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// 0x0046FCA0 -- 69 B: wait while the current slot equals either bound.
// ===========================================================================

/// `dword_7C3D10` / `7C3D14` / `7C3D18` are 1 / 2 / 3 in 7/7 dumps.
pub const R618FO_46FCA0_LO: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R618FO_46FCA0_HI: [u32; 7] = [2, 2, 2, 2, 2, 2, 2];
pub const R618FO_46FCA0_CURRENT: [u32; 7] = [3, 3, 3, 3, 3, 3, 3];
/// The `mov ebx, 0xd` at +0x2E is the third (EBX) argument of sub_4ACA70.
pub const R618FO_46FCA0_DELIVER_EBX: u32 = 13;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R618fo46fca0State {
    pub lo: u32,
    pub hi: u32,
    pub current: u32,
    pub polls: u32,
}

/// `sub_46FCA0`: `while (cur == lo || cur == hi) { v = sub_4917C0(); sub_4ACA70(a1, v, 13); }`
///
/// The loop exits without polling when the currently selected slot differs from
/// both bounds; the exit value is the current slot.
pub fn r618fo_46fca0<F, G>(
    a1: u32,
    st: &mut R618fo46fca0State,
    mut poll_4917c0: F,
    mut deliver_4aca70: G,
) -> u32
where
    F: FnMut(&mut R618fo46fca0State) -> u32,
    G: FnMut(u32, u32, &mut R618fo46fca0State),
{
    loop {
        let cur = st.current;
        if cur != st.lo && cur != st.hi {
            return cur;
        }
        let v = poll_4917c0(st);
        deliver_4aca70(a1, v, st);
        st.polls += 1;
    }
}

// ===========================================================================
// 0x004721B0 -- 69 B: pick one of two 2-word pairs.
// ===========================================================================

/// `sub_4721B0(out, a2, a3, a4, a5)` selects:
/// * a2 != 0 && a4 != 0: `*a3 = a4`, result `[a2, a5]`
/// * a2 != 0 && a4 == 0: result `[a2, *a3]`
/// * a2 == 0:             result `[a4, a5]`
pub fn r618fo_4721b0(out: &mut [u32; 2], a2: u32, a3: &mut u32, a4: u32, a5: u32) -> [u32; 2] {
    let pair = if a2 != 0 {
        if a4 != 0 {
            *a3 = a4;
            [a2, a5]
        } else {
            [a2, *a3]
        }
    } else {
        [a4, a5]
    };
    *out = pair;
    pair
}

// ===========================================================================
// 0x00517400 -- 69 B: poll one command and dispatch through 35-entry table.
// ===========================================================================

pub const R618FO_517400_FLAG_ADDR: u32 = 0x0085_35D8;
pub const R618FO_517400_HEAD_ADDR: u32 = 0x0085_35E0;
/// Dumped dword table at 0x5BEF08 (35 entries, nonzero and identical in 7/7 dumps).
pub const R618FO_517400_TABLE: [u32; 35] = [
    0x00518B40, 0x00517AA0, 0x00517B30, 0x00517BA0, 0x00517C50, 0x00517CE0, 0x00517D70, 0x00517DB0,
    0x00517E10, 0x00517F70, 0x00517FE0, 0x00518060, 0x005180A0, 0x00518100, 0x00518240, 0x005182C0,
    0x00518330, 0x005183B0, 0x005183F0, 0x00518430, 0x00518480, 0x00518510, 0x00518550, 0x00518750,
    0x005187C0, 0x005187E0, 0x00518800, 0x00518830, 0x00518850, 0x00518900, 0x00518990, 0x005189F0,
    0x00518A60, 0x00518B10, 0x00518B30,
];

/// `sub_517400`: `g_8535D8 = 1; while ((r = sub_4E5420(&g_8535E0,0,this,&v2)) != 0)
/// { if (v2[0] < 35) funcs_517431[v2[0]](&v2); } g_8535D8 = 0; return r;`
pub fn r618fo_517400<P, D>(flag_8535d8: &mut u32, mut poll_4e5420: P, mut dispatch: D) -> i32
where
    P: FnMut(&mut [i32; 22]) -> i32,
    D: FnMut(usize, &mut [i32; 22]),
{
    *flag_8535d8 = 1;
    let mut v2 = [0i32; 22];
    loop {
        let result = poll_4e5420(&mut v2);
        if result == 0 {
            *flag_8535d8 = 0;
            return result;
        }
        let cmd = v2[0];
        if cmd < 35 {
            dispatch(cmd as usize, &mut v2);
        }
    }
}

// ===========================================================================
// 0x005225D0 -- 69 B: first table entry whose byte at +4 is zero.
// ===========================================================================

pub const R618FO_5225D0_COUNT: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R618FO_5225D0_TABLE_ENTRY0: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];

/// `sub_5225D0`: `for (i=0; i<dword_86FA88; ++i) { p=dword_86FA60[i];
/// if (*(u8*)(p+4)==0) return p; } return 0;`
pub fn r618fo_5225d0(entries: &[u32], mut used_byte_at_plus4: impl FnMut(u32) -> u8) -> u32 {
    for &p in entries {
        if used_byte_at_plus4(p) == 0 {
            return p;
        }
    }
    0
}

// ===========================================================================
// 0x00558870 -- 69 B: close socket and, on a successful hook lookup, reset.
// ===========================================================================

pub const R618FO_558870_9EC374_WORD0: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R618FO_558870_9EC358_WORD0: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R618fo558870Object {
    pub callback_1c: u32,
    pub field_28: u32,
    pub socket_4c: i32,
}

/// `sub_558870`: closesocket(this+0x4c); this+0x4c = -1;
/// r = sub_56E120(0x9EC374, this); if (r) { this+0x28 = 0; [this+0x1c]();
/// return sub_56DF30(0x9EC358); } return r;
pub fn r618fo_558870<C, S, K, R>(
    this: &mut R618fo558870Object,
    mut close_socket: C,
    mut lookup_56e120: S,
    mut invoke_callback: K,
    mut release_56df30: R,
) -> i32
where
    C: FnMut(i32),
    S: FnMut(u32, &R618fo558870Object) -> i32,
    K: FnMut(&mut R618fo558870Object),
    R: FnMut(u32) -> i32,
{
    close_socket(this.socket_4c);
    this.socket_4c = -1;
    let result = lookup_56e120(0x009E_C374, this);
    if result != 0 {
        this.field_28 = 0;
        invoke_callback(this);
        return release_56df30(0x009E_C358);
    }
    result
}

// ===========================================================================
// 0x0055DF60 -- 69 B: allocate a 104-byte-style node and fill four fields.
// ===========================================================================

/// Dword slots of the node returned by sub_55CFE0.  The target writes slots
/// 6, 9, 10, 11 (offsets 0x18, 0x24, 0x28, 0x2c).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct R618fo55df60Node {
    pub dwords: [u32; 12],
}

/// `sub_55DF60`: v8 = call_567c40(a1,a3,a5,a6) (EDX:EAX);
/// v9 = sub_55CFE0(2, hi(v8), lo(v8), a6); v9[6]=a1; v9[9]=a2; v9[11]=a4;
/// v9[10]=a3; return sub_55D0D0(v9).
pub fn r618fo_55df60<M, N, S>(
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    mut call_567c40: M,
    mut call_55cfe0: N,
    mut call_55d0d0: S,
) -> i32
where
    M: FnMut(u32, u32, u32, u32) -> u64,
    N: FnMut(u32, u32, u32, u32) -> R618fo55df60Node,
    S: FnMut(R618fo55df60Node) -> i32,
{
    let v8 = call_567c40(a1, a3, a5, a6);
    let hi = (v8 >> 32) as u32;
    let lo = v8 as u32;
    let mut node = call_55cfe0(2, hi, lo, a6);
    node.dwords[6] = a1;
    node.dwords[9] = a2;
    node.dwords[11] = a4;
    node.dwords[10] = a3;
    call_55d0d0(node)
}

// ===========================================================================
// 0x0042F100 -- 70 B: monotone per-index score setter.
// ===========================================================================

/// `sub_42F100(a1, a2)`: old = table[a2]; if old == a1 return old;
/// if (old < a1) sub_42F080(a1,a2); table[a2]=a1; return a1.
/// The compare at +0x1B..+0x1E is signed (`jge`).
pub fn r618fo_42f100<F>(a1: i32, a2: usize, table: &mut [i32], mut raise_42f080: F) -> i32
where
    F: FnMut(i32, usize),
{
    let result = table[a2];
    if result != a1 {
        if table[a2] < a1 {
            raise_42f080(a1, a2);
        }
        table[a2] = a1;
        a1
    } else {
        result
    }
}

// ===========================================================================
// 0x004A1620 -- 70 B: count entries until the enumerator returns 0.
// ===========================================================================

/// `sub_4A1620`: v3=-1; i=1; while (i != 0) { ++v3; i=sub_4A1560(v3,v2,this); }
/// return v3; so the result is the first index whose fetch returns 0.
pub fn r618fo_4a1620<F>(this: u32, mut fetch_4a1560: F) -> i32
where
    F: FnMut(i32, &mut [u8; 128], u32) -> i32,
{
    let mut v3: i32 = -1;
    let mut v2 = [0u8; 128];
    let mut i: i32 = 1;
    while i != 0 {
        v3 = v3.wrapping_add(1);
        i = fetch_4a1560(v3, &mut v2, this);
    }
    v3
}

// ===========================================================================
// 0x005217A0 -- 70 B: 8-bit difference of two strided table bytes.
// ===========================================================================

/// LOBYTE of dword 8574D4, dword 8574D8 and dword 8574D0, per dump.
pub const R618FO_5217A0_WORD0_LO: [u8; 7] = [25, 234, 234, 80, 81, 0, 236];
pub const R618FO_5217A0_WORD1_LO: [u8; 7] = [4, 4, 4, 4, 4, 0, 4];
pub const R618FO_5217A0_WORDD0_LO: [u8; 7] = [24, 233, 234, 79, 81, 0, 235];
pub const R618FO_5217A0_G_82651C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R618FO_5217A0_G_7C4D24: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// Result of the dump state (`82651C == 0`, `7C4D24 == 0`) per dump.
pub const R618FO_5217A0_RESULT: [i8; 7] = [-21, 26, 26, -76, -77, 0, 24];

/// `sub_5217A0`:
/// if (82651C != 0) return LO(8574D4[0]) - LO(8574D0);
/// else return LO(8574D4[7C4D24 == 0]) - LO(8574D4[7C4D24]).
/// `words[i][0]` is LOBYTE(dword at 8574D4 + 4*i).
pub fn r618fo_5217a0(g_82651c: u32, g_7c4d24: u32, g_8574d0: u8, words: &[[u8; 4]]) -> i8 {
    if g_82651c != 0 {
        words[0][0].wrapping_sub(g_8574d0) as i8
    } else {
        let pick = usize::from(g_7c4d24 == 0);
        words[pick][0].wrapping_sub(words[g_7c4d24 as usize][0]) as i8
    }
}

// ===========================================================================
// 0x005529E0 -- 70 B: run a positive-test predicate over n-1 strides.
// ===========================================================================

/// `sub_5529E0(a1, a2, a3, a4)`:
/// if (a2 == 1) return 1; do { x = a1 + a4; if (a3(x,x) > 0) return 0; ++n; a1 = x; }
/// while (n < a2 - 1); return 1.
pub fn r618fo_5529e0<F>(a1: u32, a2: u32, mut predicate: F, a4: u32) -> u32
where
    F: FnMut(u32, u32) -> i32,
{
    if a2 == 1 {
        return 1;
    }
    let count = a2.wrapping_sub(1);
    let mut n = 0u32;
    let mut cur = a1;
    loop {
        let x = cur.wrapping_add(a4);
        if predicate(x, x) > 0 {
            return 0;
        }
        n += 1;
        cur = x;
        if n >= count {
            return 1;
        }
    }
}

// ===========================================================================
// 0x0057E970 -- 70 B: recursively emit the left subtree, then walk right.
// ===========================================================================

/// The four 256-entry arrays whose pointers are stored at A1E314 (left),
/// A1E31C (right) and A1E320 (non-leaf flag); A1E310 is the output cursor.
/// All five pointers are 0 in 7/7 dumps (57E9C0 installs stack buffers).
#[derive(Clone, Debug)]
pub struct R618fo57e970Tables {
    pub is_internal: [u8; 256],
    pub left: [u8; 256],
    pub right: [u8; 256],
    pub out: Vec<u8>,
}

impl Default for R618fo57e970Tables {
    fn default() -> Self {
        Self {
            is_internal: [0u8; 256],
            left: [0u8; 256],
            right: [0u8; 256],
            out: Vec::new(),
        }
    }
}

/// `sub_57E970`:
/// while (is_internal[x]) { recurse(left[x]); x = right[x]; }
/// *out++ = x; return x.
pub fn r618fo_57e970(x: u8, tables: &mut R618fo57e970Tables) -> u8 {
    let mut result = x;
    loop {
        if tables.is_internal[result as usize] == 0 {
            tables.out.push(result);
            return result;
        }
        let left = tables.left[result as usize];
        r618fo_57e970(left, tables);
        result = tables.right[result as usize];
    }
}

// ===========================================================================
// 0x00402000 -- 71 B: conditionally prepare and doubly link two nodes.
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R618fo402000Node {
    pub id: u32,
    pub flags_1f8: u32,
    pub link_a14: u32,
}

/// `sub_402000(a1,a2,a3)`: if (*(u8*)(a2+0x1f8) & 4) sub_4017D0(a1,a2,a3);
/// sub_401DC0(a2); *(u32*)(a2+0xa14) = a1; *(u32*)(a1+0xa14) = a2; return a2.
pub fn r618fo_402000<F, G>(
    a1: &mut R618fo402000Node,
    a2: &mut R618fo402000Node,
    a3: u32,
    mut prepare_4017d0: F,
    mut prepare_401dc0: G,
) -> u32
where
    F: FnMut(&R618fo402000Node, &R618fo402000Node, u32),
    G: FnMut(&R618fo402000Node),
{
    if a2.flags_1f8 & 4 != 0 {
        prepare_4017d0(a1, a2, a3);
    }
    prepare_401dc0(a2);
    a2.link_a14 = a1.id;
    a1.link_a14 = a2.id;
    a2.id
}

// ===========================================================================
// 0x004519C0 -- 71 B: enumerate all entries and apply each first word.
// ===========================================================================

/// `sub_4519C0(a1)`: for (i=0;;++i) { r=sub_451120(0,i,v2); if (r==0) break;
/// sub_452380(a1, v2[0]); } return 1.
pub fn r618fo_4519c0<F, G>(a1: u32, mut enum_451120: F, mut apply_452380: G) -> i32
where
    F: FnMut(u32, i32, &mut [u32; 27]) -> u32,
    G: FnMut(u32, u32) -> u32,
{
    let mut v2 = [0u32; 27];
    let mut i = 0i32;
    loop {
        let r = enum_451120(0, i, &mut v2);
        if r == 0 {
            break;
        }
        apply_452380(a1, v2[0]);
        i += 1;
    }
    1
}

// ===========================================================================
// 0x00459E60 -- 71 B: one-shot registration of callback 0x459E10.
// ===========================================================================

/// Dumped 6813B8 / 6813BC / 6813AC / 6813B0 / 6813B4 / 81A9B8 per dump.
pub const R618FO_459E60_G_6813B8: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
pub const R618FO_459E60_G_6813BC: [u32; 7] = [0x48C, 0x436, 0x437, 0x668, 0x66B, 0, 0x4D9];
pub const R618FO_459E60_G_6813AC: [u32; 7] = [0x48C, 0x436, 0x437, 0x668, 0x66B, 0, 0x4D9];
pub const R618FO_459E60_G_6813B0: [u32; 7] = [0x246, 0x21B, 0x21B, 0x334, 0x335, 0, 0x26C];
pub const R618FO_459E60_G_6813B4: [u32; 7] = [0x123, 0x10D, 0x10D, 0x19A, 0x19A, 0, 0x136];
pub const R618FO_459E60_G_81A9B8: [u32; 7] = [0x123, 0x10D, 0x10D, 0x19A, 0x19A, 0, 0x136];
pub const R618FO_459E60_CALLBACK_EA: u32 = 0x0045_9E10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R618fo459e60State {
    pub g_6813b8: u32,
    pub g_6813bc: u32,
    pub g_6813ac: u32,
    pub g_6813b0: u32,
    pub g_6813b4: u32,
    pub g_81a9b8: u32,
}

/// `sub_459E60`: g_6813BC = 0; if (g_6813B8 == 0) { g_6813B8 = 1;
/// call 54D570(0x459E10); store EDX into 6813AC/6813B0/6813B4/81A9B8; } return EAX.
///
/// The body zeroes EDX at +0x3 before the call and sub_54D570 restores its
/// caller's EDX, so those four stores write 0 on the initialisation path.
/// On the guarded path EAX is the caller's entry EAX (the function does not
/// touch it); callers ignore this incidental return value.
pub fn r618fo_459e60<F>(st: &mut R618fo459e60State, entry_eax: u32, mut register_54d570: F) -> u32
where
    F: FnMut(u32) -> u32,
{
    st.g_6813bc = 0;
    if st.g_6813b8 == 0 {
        st.g_6813b8 = 1;
        let eax = register_54d570(R618FO_459E60_CALLBACK_EA);
        st.g_6813ac = 0;
        st.g_6813b0 = 0;
        st.g_6813b4 = 0;
        st.g_81a9b8 = 0;
        return eax;
    }
    entry_eax
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r618fo_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(R618FO_NAMES.len(), 14);
        assert_eq!(R618FO_EAS.len(), 14);
        assert_eq!(R618FO_SIZES.len(), 14);
        assert_eq!(R618FO_CODE_SHA256.len(), 14);
        assert_eq!(R618FO_CODE_FNV64.len(), 14);
        assert_eq!(R618FO_CODE.len(), 14);
        assert_eq!(R618FO_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R618FO_CODE[i].len(),
                R618FO_SIZES[i] as usize,
                "{}",
                R618FO_NAMES[i]
            );
            assert_eq!(
                r618fo_fnv64(R618FO_CODE[i]),
                R618FO_CODE_FNV64[i],
                "{}",
                R618FO_NAMES[i]
            );
            assert_eq!(R618FO_CODE_SHA256[i].len(), 64);
            for &(off, target) in R618FO_DIRECT_CALLS[i] {
                assert_eq!(
                    r618fo_call_target(R618FO_CODE[i], R618FO_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R618FO_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 17);
        assert_eq!(R618FO_EAS[0], 0x0046_FCA0);
        assert_eq!(R618FO_SIZES[0], 69);
        assert_eq!(R618FO_EAS[13], 0x0045_9E60);
        assert_eq!(R618FO_SIZES[13], 71);
        assert_eq!(R618FO_SIZES.iter().map(|&x| u32::from(x)).sum::<u32>(), 977);
        // immediates pinned in the dumped bodies
        assert_eq!(&R618FO_CODE[0][0x2E..0x33], &[0xBB, 0x0D, 0x00, 0x00, 0x00]); // mov ebx,13
        assert_eq!(&R618FO_CODE[1][0x42..0x45], &[0xC2, 0x10, 0x00]); // ret 0x10
        assert_eq!(&R618FO_CODE[2][0x25..0x29], &[0x83, 0x7D, 0xA8, 0x23]); // cmp cmd,35
        assert_eq!(
            &R618FO_CODE[3][0x17..0x1D],
            &[0x3B, 0x05, 0x88, 0xFA, 0x86, 0x00]
        ); // count
        assert_eq!(
            &R618FO_CODE[4][0x0E..0x15],
            &[0xC7, 0x43, 0x4C, 0xFF, 0xFF, 0xFF, 0xFF]
        );
        assert_eq!(&R618FO_CODE[5][0x37..0x3C], &[0xE8, 0x34, 0xF1, 0xFF, 0xFF]); // call 55D0D0
        assert_eq!(&R618FO_CODE[6][0x0F..0x14], &[0x8B, 0x04, 0x85, 0x3C, 0xF3]); // 5CF33C
        assert_eq!(
            &R618FO_CODE[7][0x10..0x16],
            &[0xC7, 0x45, 0x7A, 0xFF, 0xFF, 0xFF]
        ); // v3=-1
        assert_eq!(&R618FO_CODE[8][0x0D..0x12], &[0x83, 0x3D, 0x24, 0x4D, 0x7C]); // 7C4D24
        assert_eq!(&R618FO_CODE[9][0x0F..0x12], &[0x8D, 0x7A, 0xFF]); // lea edi,[edx-1]
        assert_eq!(
            &R618FO_CODE[10][0x04..0x0A],
            &[0x8B, 0x0D, 0x20, 0xE3, 0xA1, 0x00]
        );
        assert_eq!(
            &R618FO_CODE[11][0x0F..0x15],
            &[0xF6, 0x80, 0xF8, 0x01, 0x00, 0x00]
        );
        assert_eq!(
            &R618FO_CODE[12][0x3C..0x41],
            &[0xB8, 0x01, 0x00, 0x00, 0x00]
        ); // mov eax,1
        assert_eq!(
            &R618FO_CODE[13][0x1B..0x20],
            &[0xB8, 0x10, 0x9E, 0x45, 0x00]
        ); // 0x459E10
    }

    #[test]
    fn r618fo_46fca0_dump_wait_condition_and_delivery() {
        // 7/7 dumps: 7C3D10=1, 7C3D14=2, 7C3D18=3 -> the two bounds differ from
        // the current slot, so the dumped state makes no calls and returns 3.
        for i in 0..7 {
            let mut st = R618fo46fca0State {
                lo: R618FO_46FCA0_LO[i],
                hi: R618FO_46FCA0_HI[i],
                current: R618FO_46FCA0_CURRENT[i],
                polls: 0,
            };
            let mut calls = 0;
            let r = r618fo_46fca0(
                i as u32,
                &mut st,
                |_| panic!("poll must not run in the dumped state"),
                |_, _, _| calls += 1,
            );
            assert_eq!(r, 3, "dump {i}");
            assert_eq!(calls, 0);
        }
        // Both equality branches: current 1 -> poll 2, deliver 2 -> current 2 ->
        // poll 3, deliver 3 -> current 3 (not a bound) -> return 3.
        let mut st = R618fo46fca0State {
            lo: 1,
            hi: 2,
            current: 1,
            polls: 0,
        };
        let mut delivered = Vec::new();
        let r = r618fo_46fca0(
            0xA1,
            &mut st,
            |s| s.current + 1,
            |a1, v, s| {
                assert_eq!(a1, 0xA1);
                assert_eq!(R618FO_46FCA0_DELIVER_EBX, 13);
                delivered.push(v);
                s.current = v;
            },
        );
        assert_eq!(r, 3);
        assert_eq!(delivered, [2, 3]);
        assert_eq!(st.polls, 2);
        // A poll result that leaves the bound set exits after one delivery.
        let mut st = R618fo46fca0State {
            lo: 1,
            hi: 2,
            current: 2,
            polls: 0,
        };
        let r = r618fo_46fca0(7, &mut st, |_| 0x77, |_, v, s| s.current = v);
        assert_eq!(r, 0x77);
        assert_eq!(st.polls, 1);
    }

    #[test]
    fn r618fo_4721b0_dump_words_merge() {
        // Words seen through pairfinal 0x68A224 -> 0x052EF880 and its pointee:
        // 0x052F02B8, 0x29, 0x52EFC50, 0x52F0010 (first two words quoted).
        let a2 = 0x052F_02B8u32;
        let a4 = 0x29u32;
        let a5 = 0x052E_FC50u32;
        let mut target = 0x29u32;
        let mut out = [0u32; 2];
        let r = r618fo_4721b0(&mut out, a2, &mut target, a4, a5);
        assert_eq!(r, [a2, a5]);
        assert_eq!(out, [a2, a5]);
        assert_eq!(target, a4); // *a3 = a4 side effect
                                // a2 != 0, a4 == 0 -> second word stays *a3.
        let mut target = 0x1234_5678u32;
        let r = r618fo_4721b0(&mut out, a2, &mut target, 0, a5);
        assert_eq!(r, [a2, 0x1234_5678]);
        assert_eq!(target, 0x1234_5678);
        // a2 == 0 -> the (a4,a5) pair wins; *a3 is untouched.
        let mut target = 0x9999u32;
        let r = r618fo_4721b0(&mut out, 0, &mut target, 0x0031, 0x0032);
        assert_eq!(r, [0x0031, 0x0032]);
        assert_eq!(out, [0x0031, 0x0032]);
        assert_eq!(target, 0x9999);
    }

    #[test]
    fn r618fo_517400_dump_table_and_dispatch_filter() {
        // 7/7 dumps: head 8535E0=0 so sub_4E5420 returns 0 immediately (guard
        // `*a1 == 0`), the flag goes 1 -> 0 and no handler runs.
        let mut flag = 0u32;
        let mut disp = 0;
        let r = r618fo_517400(&mut flag, |_| 0, |_, _| disp += 1);
        assert_eq!(r, 0);
        assert_eq!(flag, 0);
        assert_eq!(disp, 0);
        // 7/7 dumps: the 35-entry table at 5BEF08 is fully populated.
        assert!(R618FO_517400_TABLE.iter().all(|&p| p != 0));
        assert_eq!(R618FO_517400_TABLE[0], 0x0051_8B40);
        assert_eq!(R618FO_517400_TABLE[34], 0x0051_8B30);
        // Synthetic poll: commands 0 and 34 dispatch, 35 does not, 0 ends the loop.
        let seq = [(1i32, 0i32), (1, 34), (1, 35), (0, 0)];
        let mut idx = 0usize;
        let mut seen = Vec::new();
        let mut flag = 0u32;
        let r = r618fo_517400(
            &mut flag,
            |v2| {
                let (r, cmd) = seq[idx];
                idx += 1;
                v2[0] = cmd;
                r
            },
            |cmd, v2| {
                assert_eq!(v2[0] as usize, cmd);
                seen.push(cmd);
            },
        );
        assert_eq!(r, 0);
        assert_eq!(flag, 0);
        assert_eq!(seen, [0, 34]);
        assert_eq!(idx, 4);
    }

    #[test]
    fn r618fo_5225d0_dump_empty_table_and_first_unused() {
        // 7/7 dumps: dword_86FA88 = 0 and dword_86FA60[0] = 0.
        for i in 0..7 {
            assert_eq!(R618FO_5225D0_COUNT[i], 0);
            assert_eq!(R618FO_5225D0_TABLE_ENTRY0[i], 0);
            let entries: [u32; 0] = [];
            let r = r618fo_5225d0(&entries, |_| panic!("no entry in dump state"));
            assert_eq!(r, 0);
        }
        let entries = [0x1000u32, 0x2000, 0x3000];
        let flags = [1u8, 0, 0];
        let r = r618fo_5225d0(&entries, |p| flags[(p - 0x1000) as usize / 0x1000]);
        assert_eq!(r, 0x2000);
        // All used -> the loop falls through to 0.
        assert_eq!(r618fo_5225d0(&entries, |_| 1), 0);
        assert_eq!(r618fo_5225d0(&entries, |_| 0), 0x1000);
    }

    #[test]
    fn r618fo_558870_dump_zero_tables_and_close_paths() {
        for i in 0..7 {
            assert_eq!(R618FO_558870_9EC374_WORD0[i], 0);
            assert_eq!(R618FO_558870_9EC358_WORD0[i], 0);
        }
        // lookup non-zero: socket closed, id cleared, callback called, release(0x9EC358).
        let mut this = R618fo558870Object {
            callback_1c: 0x0040_1234,
            field_28: 5,
            socket_4c: 0x77,
        };
        let mut closed = Vec::new();
        let mut lookups = Vec::new();
        let mut cb = 0;
        let mut released = Vec::new();
        let r = r618fo_558870(
            &mut this,
            |s| closed.push(s),
            |a1, t| {
                lookups.push((a1, t.socket_4c, t.field_28));
                1
            },
            |t| {
                cb += 1;
                assert_eq!(t.callback_1c, 0x0040_1234);
                assert_eq!(t.field_28, 0);
            },
            |a1| {
                released.push(a1);
                0x99
            },
        );
        assert_eq!(r, 0x99);
        assert_eq!(closed, [0x77]);
        assert_eq!(this.socket_4c, -1);
        assert_eq!(this.field_28, 0);
        assert_eq!(lookups, [(0x009E_C374, -1, 5)]);
        assert_eq!(cb, 1);
        assert_eq!(released, [0x009E_C358]);
        // lookup == 0: socket still closed, no callback, no release, returns 0.
        let mut this = R618fo558870Object {
            callback_1c: 0x0040_1234,
            field_28: 5,
            socket_4c: 0x88,
        };
        let mut closed = Vec::new();
        let r = r618fo_558870(
            &mut this,
            |s| closed.push(s),
            |_, _| 0,
            |_| panic!("callback must not run"),
            |_| panic!("release must not run"),
        );
        assert_eq!(r, 0);
        assert_eq!(closed, [0x88]);
        assert_eq!(this.socket_4c, -1);
        assert_eq!(this.field_28, 5);
    }

    #[test]
    fn r618fo_55df60_alloc_call_and_field_offsets() {
        let mut alloc_args = None;
        let mut make_args = None;
        let mut submitted = None;
        let r = r618fo_55df60(
            0x1111_2222,
            0x3333_4444,
            0x5555_6666,
            0x7777_8888,
            0x9999_AAAA,
            0xBBBB_CCCC,
            |a1, a3, a5, a6| {
                alloc_args = Some((a1, a3, a5, a6));
                0x0000_0007_0000_002A
            },
            |a1, hi, lo, a6| {
                make_args = Some((a1, hi, lo, a6));
                R618fo55df60Node::default()
            },
            |node| {
                submitted = Some(node);
                0x5A5A
            },
        );
        assert_eq!(r, 0x5A5A);
        assert_eq!(
            alloc_args,
            Some((0x1111_2222, 0x5555_6666, 0x9999_AAAA, 0xBBBB_CCCC))
        );
        assert_eq!(make_args, Some((2, 7, 0x2A, 0xBBBB_CCCC)));
        let d = submitted.unwrap().dwords;
        assert_eq!(d[6], 0x1111_2222);
        assert_eq!(d[9], 0x3333_4444);
        assert_eq!(d[10], 0x5555_6666);
        assert_eq!(d[11], 0x7777_8888);
        assert_eq!([d[0], d[1], d[2], d[3], d[4], d[5], d[7], d[8]], [0; 8]);
        // The call-site offsets are pinned: +0x18, +0x24, +0x28, +0x2c.
        assert_eq!(&R618FO_CODE[5][0x28..0x2B], &[0x89, 0x70, 0x18]);
        assert_eq!(&R618FO_CODE[5][0x2B..0x2E], &[0x89, 0x78, 0x24]);
        assert_eq!(&R618FO_CODE[5][0x31..0x34], &[0x89, 0x68, 0x2C]);
        assert_eq!(&R618FO_CODE[5][0x34..0x37], &[0x89, 0x50, 0x28]);
        assert_eq!(&R618FO_CODE[5][0x2E..0x31], &[0x8B, 0x14, 0x24]); // mov edx,[esp]
    }

    #[test]
    fn r618fo_42f100_dump_score_table_slots() {
        // pairfinal: 5CF33C[21]=96653256, [23]=96660224, [24]=96653704, all
        // other slots 0. Dialog: all 0.
        let mut table = [0i32; 25];
        table[21] = 96_653_256;
        table[23] = 96_660_224;
        table[24] = 96_653_704;
        let mut raised = Vec::new();
        // equal -> returned unchanged, no sub_42F080 call.
        let r = r618fo_42f100(table[23], 23, &mut table, |a, i| raised.push((a, i)));
        assert_eq!(r, 96_660_224);
        assert!(raised.is_empty());
        // larger -> raise_42f080 then store.
        let r = r618fo_42f100(96_660_225, 23, &mut table, |a, i| raised.push((a, i)));
        assert_eq!(r, 96_660_225);
        assert_eq!(raised, [(96_660_225, 23)]);
        assert_eq!(table[23], 96_660_225);
        // smaller (signed compare) -> store only, no raise.
        let r = r618fo_42f100(96_653_255, 21, &mut table, |a, i| raised.push((a, i)));
        assert_eq!(r, 96_653_255);
        assert_eq!(table[21], 96_653_255);
        assert_eq!(raised.len(), 1);
        // zero slot: 0 -> -1 stores without raise; -1 -> 0 raises.
        let r = r618fo_42f100(-1, 0, &mut table, |a, i| raised.push((a, i)));
        assert_eq!((r, table[0], raised.len()), (-1, -1, 1));
        let r = r618fo_42f100(0, 0, &mut table, |a, i| raised.push((a, i)));
        assert_eq!((r, table[0], raised.len()), (0, 0, 2));
        assert_eq!(raised[1], (0, 0));
        assert_eq!(
            [table[21], table[23], table[24]],
            [96_653_255, 96_660_225, 96_653_704]
        );
    }

    #[test]
    fn r618fo_4a1620_counts_until_fetch_zero() {
        let mut seen = Vec::new();
        let mut buf_seen = Vec::new();
        let r = r618fo_4a1620(0x77, |i, buf, th| {
            assert_eq!(th, 0x77);
            seen.push(i);
            buf_seen.push(buf[0]);
            buf[0] = (i + 1) as u8; // buffer persists between iterations
            if i < 5 {
                1
            } else {
                0
            }
        });
        assert_eq!(r, 5);
        assert_eq!(seen, [0, 1, 2, 3, 4, 5]);
        assert_eq!(buf_seen, [0, 1, 2, 3, 4, 5]);
        // immediate 0 on the first fetch -> index 0 is returned.
        assert_eq!(r618fo_4a1620(0, |_, _, _| 0), 0);
        // caller sub_4A0780 treats >= 12 as "full": 12 successes then a 0 -> 12.
        assert_eq!(r618fo_4a1620(0, |i, _, _| if i < 12 { 1 } else { 0 }), 12);
    }

    #[test]
    fn r618fo_5217a0_dump_byte_differences_per_dump() {
        for i in 0..7 {
            assert_eq!(R618FO_5217A0_G_82651C[i], 0);
            assert_eq!(R618FO_5217A0_G_7C4D24[i], 0);
            let words = [
                [R618FO_5217A0_WORD0_LO[i], 0, 0, 0],
                [R618FO_5217A0_WORD1_LO[i], 0, 0, 0],
            ];
            assert_eq!(
                r618fo_5217a0(0, 0, R618FO_5217A0_WORDD0_LO[i], &words),
                R618FO_5217A0_RESULT[i],
                "dump {i}"
            );
        }
        // 82651C != 0 branch: LO(8574D4[0]) - LO(8574D0) = 25 - 24 = 1.
        let words = [[25u8, 0, 0, 0], [4, 0, 0, 0], [10, 0, 0, 0]];
        assert_eq!(r618fo_5217a0(1, 0, 24, &words), 1);
        // 82651C == 0, 7C4D24 != 0: LO(8574D4[0]) - LO(8574D4[idx]).
        assert_eq!(r618fo_5217a0(0, 1, 24, &words), 25 - 4);
        assert_eq!(r618fo_5217a0(0, 2, 24, &words), 25 - 10);
        // 8-bit wrapping: 4 - 234 = -230 -> 0x1A -> 26 (gstatecheck dump).
        assert_eq!(r618fo_5217a0(0, 0, 0, &[[234, 0, 0, 0], [4, 0, 0, 0]]), 26);
    }

    #[test]
    fn r618fo_5529e0_stride_predicate_and_count_boundary() {
        // a2 == 1 returns 1 before any predicate call (the `test edi,edi; jbe`).
        let calls = std::cell::Cell::new(0);
        assert_eq!(
            r618fo_5529e0(
                100,
                1,
                |_, _| {
                    calls.set(calls.get() + 1);
                    1
                },
                8
            ),
            1
        );
        assert_eq!(calls.get(), 0);
        // a2 == 4 calls n-1 == 3 times with a1 + k*a4 in both slots.
        let mut seen = Vec::new();
        let r = r618fo_5529e0(
            1000,
            4,
            |ecx, edx| {
                assert_eq!(ecx, edx);
                seen.push(ecx);
                0
            },
            8,
        );
        assert_eq!(r, 1);
        assert_eq!(seen, [1008, 1016, 1024]);
        // result > 0 aborts and returns 0 (test eax,eax; jle continue).
        let mut seen = Vec::new();
        let r = r618fo_5529e0(
            1000,
            4,
            |ecx, _| {
                seen.push(ecx);
                if ecx == 1016 {
                    1
                } else {
                    -1
                }
            },
            8,
        );
        assert_eq!(r, 0);
        assert_eq!(seen, [1008, 1016]);
        // a2 == 2 -> exactly one call; a4 == 0 keeps the same address each time.
        let mut n = 0;
        assert_eq!(
            r618fo_5529e0(
                7,
                2,
                |_, _| {
                    n += 1;
                    0
                },
                0
            ),
            1
        );
        assert_eq!(n, 1);
    }

    #[test]
    fn r618fo_57e970_emits_left_subtree_then_walks_right() {
        // Dump state: A1E310/314/318/31C/320 are all 0 in 7/7 dumps; 57E9C0
        // installs stack buffers before any real use.
        let mut t = R618fo57e970Tables::default();
        // 0 -> left 2, right 1; 2 -> left 3, right 4; 1,3,4 are leaves.
        t.is_internal[0] = 1;
        t.is_internal[2] = 1;
        t.left[0] = 2;
        t.right[0] = 1;
        t.left[2] = 3;
        t.right[2] = 4;
        let ret = r618fo_57e970(0, &mut t);
        assert_eq!(ret, 1);
        assert_eq!(t.out, [3, 4, 1]);
        // A leaf emits itself and returns itself.
        assert_eq!(r618fo_57e970(7, &mut t), 7);
        assert_eq!(t.out, [3, 4, 1, 7]);
        // A right chain 9 -> 8 -> 10 (leaf) walks twice; no recursion needed.
        t.is_internal[9] = 1;
        t.right[9] = 8;
        t.is_internal[8] = 1;
        t.right[8] = 10;
        t.left[9] = 11;
        t.left[8] = 12;
        t.out.clear();
        assert_eq!(r618fo_57e970(9, &mut t), 10);
        assert_eq!(t.out, [11, 12, 10]);
    }

    #[test]
    fn r618fo_402000_dump_racer_flags_and_link() {
        // 7/7 dumps pairfinal racer0 @0x661D98: +0x1f8=0x5, racer1 @0x66286C:
        // +0x1f8=0xb, both +0xa14=0. Dialog has 0/0 flags.
        for i in 0..7 {
            let racer0_flags = [5u32, 5, 5, 5, 5, 0, 5][i];
            let racer1_flags = [0xBu32, 0xB, 0xB, 0xB, 0xB, 0, 0xB][i];
            let mut a1 = R618fo402000Node {
                id: 0x0066_1D98,
                flags_1f8: racer0_flags,
                link_a14: 0,
            };
            let mut a2 = R618fo402000Node {
                id: 0x0066_286C,
                flags_1f8: racer1_flags,
                link_a14: 0,
            };
            let mut prepared = 0;
            let mut refreshed = 0;
            let r = r618fo_402000(
                &mut a1,
                &mut a2,
                0x1357,
                |_, b, a3| {
                    assert_eq!(b.flags_1f8, racer1_flags);
                    assert_eq!(a3, 0x1357);
                    prepared += 1;
                },
                |b| {
                    assert_eq!(b.id, 0x0066_286C);
                    refreshed += 1;
                },
            );
            assert_eq!(r, 0x0066_286C);
            assert_eq!(prepared, usize::from(racer1_flags & 4 != 0));
            assert_eq!(refreshed, 1);
            assert_eq!(a2.link_a14, 0x0066_1D98);
            assert_eq!(a1.link_a14, 0x0066_286C);
        }
        // Dialog: flags 0 -> the 0x1f8 test skips sub_4017D0 but still links.
        let mut a1 = R618fo402000Node {
            id: 1,
            flags_1f8: 0,
            link_a14: 0,
        };
        let mut a2 = R618fo402000Node {
            id: 2,
            flags_1f8: 0,
            link_a14: 0,
        };
        let r = r618fo_402000(&mut a1, &mut a2, 0, |_, _, _| panic!("flag4 clear"), |_| {});
        assert_eq!((r, a1.link_a14, a2.link_a14), (2, 2, 1));
        // Bit 0x4 is the trigger; 0x1 and 0x8 alone do not.
        let mut a1 = R618fo402000Node {
            id: 1,
            flags_1f8: 0,
            link_a14: 0,
        };
        let mut a2 = R618fo402000Node {
            id: 2,
            flags_1f8: 0x9,
            link_a14: 0,
        };
        let mut prepared = 0;
        r618fo_402000(&mut a1, &mut a2, 0, |_, _, _| prepared += 1, |_| {});
        assert_eq!(prepared, 0);
    }

    #[test]
    fn r618fo_4519c0_enumerates_then_applies_first_word() {
        // Caller sub_49FF10 passes dword_7C4B80, which is 1 in 7/7 dumps.
        let a1 = 1u32;
        let mut enum_calls = Vec::new();
        let mut applied = Vec::new();
        let r = r618fo_4519c0(
            a1,
            |null, i, v2| {
                enum_calls.push((null, i));
                if i < 3 {
                    v2[0] = 100 + i as u32;
                    1
                } else {
                    0
                }
            },
            |x, v| {
                applied.push((x, v));
                0
            },
        );
        assert_eq!(r, 1);
        assert_eq!(enum_calls, [(0, 0), (0, 1), (0, 2), (0, 3)]);
        assert_eq!(applied, [(1, 100), (1, 101), (1, 102)]);
        // Empty enumeration: no apply call, still returns 1.
        let mut n = 0;
        let r = r618fo_4519c0(
            1,
            |_, _, _| {
                n += 1;
                0
            },
            |_, _| panic!("no apply"),
        );
        assert_eq!((r, n), (1, 1));
        // The result of sub_451120 is only a boolean here: a non-zero value
        // different from 1 still advances and applies v2[0].
        let mut applied = Vec::new();
        let r = r618fo_4519c0(
            1,
            |_, i, v2| {
                if i == 0 {
                    v2[0] = 0x55;
                    7
                } else {
                    0
                }
            },
            |x, v| {
                applied.push((x, v));
                0
            },
        );
        assert_eq!((r, applied), (1, vec![(1, 0x55)]));
    }

    #[test]
    fn r618fo_459e60_initial_state_and_dump_counters() {
        // dialog: 6813B8=0 and all counters 0 -> initialise: guard=1, call
        // 54D570(0x459E10), EDX=0 stores zero in the four fields.
        let mut st = R618fo459e60State {
            g_6813b8: 0,
            g_6813bc: 0,
            g_6813ac: 0,
            g_6813b0: 0,
            g_6813b4: 0,
            g_81a9b8: 0,
        };
        let mut calls = Vec::new();
        let r = r618fo_459e60(&mut st, 0xDEAD_BEEF, |a1| {
            calls.push(a1);
            0x1234
        });
        assert_eq!(calls, [0x0045_9E10]);
        assert_eq!(r, 0x1234);
        assert_eq!(
            st,
            R618fo459e60State {
                g_6813b8: 1,
                g_6813bc: 0,
                g_6813ac: 0,
                g_6813b0: 0,
                g_6813b4: 0,
                g_81a9b8: 0,
            }
        );
        // pairfinal: guard=1, 6813BC=0x48C, AC=0x48C, B0=0x246, B4=0x123,
        // 81A9B8=0x123. Guard hop: the entry EAX is returned, B8/B0/B4 stay,
        // but the unconditional g_6813BC = 0 at +0x7 still happens.
        let mut st = R618fo459e60State {
            g_6813b8: 1,
            g_6813bc: 0x48C,
            g_6813ac: 0x48C,
            g_6813b0: 0x246,
            g_6813b4: 0x123,
            g_81a9b8: 0x123,
        };
        let r = r618fo_459e60(&mut st, 0xABCD, |_| panic!("already registered"));
        assert_eq!(r, 0xABCD);
        assert_eq!(st.g_6813bc, 0);
        assert_eq!(
            [
                st.g_6813b8,
                st.g_6813ac,
                st.g_6813b0,
                st.g_6813b4,
                st.g_81a9b8
            ],
            [1, 0x48C, 0x246, 0x123, 0x123]
        );
        // The per-dump constants themselves satisfy 6813AC == 6813BC and, for
        // the initialised snapshots, B0 == BC/2 and B4 == BC/4 (B8=1).
        for i in [0usize, 1, 2, 3, 4, 6] {
            assert_eq!(R618FO_459E60_G_6813AC[i], R618FO_459E60_G_6813BC[i]);
            assert_eq!(R618FO_459E60_G_6813B0[i], R618FO_459E60_G_6813BC[i] / 2);
            assert_eq!(R618FO_459E60_G_6813B4[i], R618FO_459E60_G_6813BC[i] / 4);
            assert_eq!(R618FO_459E60_G_81A9B8[i], R618FO_459E60_G_6813B4[i]);
            assert_eq!(R618FO_459E60_G_6813B8[i], 1);
        }
        assert_eq!(R618FO_459E60_G_6813B8[5], 0);
    }
}
