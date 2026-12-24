//! Round 621 Batch GN -- dump-numeric alignment of 14 functions (121-123 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.

#![allow(dead_code)]

pub const R621GN_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R621GN_NAMES: [&str; 14] = [
    "sub_40A040",
    "sub_40A0C0",
    "sub_40BB50",
    "sub_42EBA0",
    "sub_4E89B0",
    "sub_567C80",
    "sub_43DB00",
    "sub_5179C0",
    "sub_408380",
    "sub_420630",
    "sub_420840",
    "sub_4274A0",
    "sub_4774A0",
    "sub_4FC370",
];

pub const R621GN_EAS: [u32; 14] = [
    0x0040A040, 0x0040A0C0, 0x0040BB50, 0x0042EBA0, 0x004E89B0, 0x00567C80, 0x0043DB00, 0x005179C0,
    0x00408380, 0x00420630, 0x00420840, 0x004274A0, 0x004774A0, 0x004FC370,
];

pub const R621GN_SIZES: [u16; 14] = [
    121, 121, 121, 121, 121, 121, 122, 122, 123, 123, 123, 123, 123, 123,
];

pub const R621GN_CODE_SHA256: [&str; 14] = [
    "a147a617878172a2d04c85978eea39504b057459a93d81872259b19f9daca11b",
    "1d58c2c876371c69194bb6539f3108ace9d4b4da0ad676e86ebb30947561b455",
    "6d616f75e919ec81487cc307eb54dec2249bcff26090362d475d5d54b795d65f",
    "347ac8e07289bd5153242ae70cc3cbffc518ab17df5e55fbe0e08d2ed8f72db7",
    "4118d308ace271cff9b9c5e29897cf79c368ad1de12e1d8dbe732b46847b6aca",
    "19908c29b4f24c8f98aaec14322925b35f4ff0a3e518c7275e17f7860a4a7866",
    "c9f7a5409d44701d422effec2ea8b2d04d1540ea7603eea03552d8e69c1eda2a",
    "6366ff24bba810524a16f27a0c8663629aefa0ad88d516adbe8524aa56bed585",
    "6b8d3493b221a3c2a80b7099fba8af23f34cbc1641f7599de90cfc20407c65cd",
    "393b2e6c93c6d4ac0c2eb61a3632b78444e10c74052490319ffd67a09b10c379",
    "f35160dde00ddc650b872600fb2796560690adbaa81ce477a2bba9e90157a8f0",
    "c2ff48b09b96e2328dc308d2138f657d5799fa06c3ee5c9508f828a7d57bfe39",
    "530fbb4535d87079adaf95fbd7a74bc2ade7cb85fd1aafc567cd74b2bca0cd8b",
    "65ed6e677314531a2dc2ad6b7c1cd78197aaee0cc9948865c7961c119edb0bac",
];

pub const R621GN_CODE_FNV64: [u64; 14] = [
    0xDBF2FC02CA71219E,
    0x8793DDFD1C888F50,
    0xDB8750146D56F893,
    0x25EF88205DDD0FE5,
    0xA5E89DBD81A0CEB0,
    0x359CF8E5B0F9D69F,
    0x1865D8464B623F77,
    0x14D787442BBEE541,
    0xD96BC72B7A760A92,
    0x239983023CB26495,
    0x403C5AD506856F41,
    0x3C2DF56B38380775,
    0xB886A254DEECC8BD,
    0x29BD9F5DAE089E5C,
];

pub const R621GN_DIRECT_CALLS: [&[(u16, u32)]; 14] = [
    &[],
    &[],
    &[],
    &[(77, 0x0054AE20), (109, 0x0054AE20)],
    &[],
    &[],
    &[
        (13, 0x00438590),
        (37, 0x00548640),
        (103, 0x00548660),
        (111, 0x00545B30),
    ],
    &[
        (7, 0x0054A790),
        (14, 0x004FADB0),
        (28, 0x0054A790),
        (35, 0x004FADB0),
        (49, 0x0054A790),
        (56, 0x004FADB0),
        (70, 0x0054A790),
        (77, 0x004FADB0),
        (108, 0x0054A790),
    ],
    &[(44, 0x00407CD0), (59, 0x00407C60), (108, 0x00407AA0)],
    &[(90, 0x00545B30)],
    &[(72, 0x0054A970)],
    &[(26, 0x005470C0), (61, 0x005470C0), (106, 0x0054AF00)],
    &[(18, 0x00451A10), (29, 0x00451A70), (69, 0x00546C28)],
    &[(97, 0x004FBBF0), (111, 0x004FC3F0)],
];

pub const R621GN_CODE: [&[u8]; 14] = [
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x8B, 0x0D, 0x10, 0xCA, 0x5C, 0x00, 0x89, 0x45,
        0xF0, 0x89, 0x55, 0xF4, 0x89, 0x5D, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x80, 0x80, 0x06, 0x00,
        0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x1C, 0x8B, 0x45, 0xFC, 0x83, 0x78,
        0x08, 0x00, 0x74, 0x0B, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x08, 0x89, 0x45, 0xFC, 0xEB, 0xEC,
        0x8B, 0x45, 0xFC, 0x89, 0x48, 0x08, 0xEB, 0x09, 0x8B, 0x45, 0xF8, 0x89, 0x88, 0x80, 0x06,
        0x00, 0x00, 0x89, 0x4D, 0xFC, 0x8B, 0x49, 0x08, 0x8B, 0x45, 0xF4, 0x8B, 0x55, 0xFC, 0x89,
        0x02, 0x8B, 0x45, 0xF0, 0x8B, 0x55, 0xFC, 0x89, 0x42, 0x04, 0x8B, 0x45, 0xFC, 0xC7, 0x40,
        0x08, 0x00, 0x00, 0x00, 0x00, 0x89, 0x0D, 0x10, 0xCA, 0x5C, 0x00, 0x89, 0xEC, 0x5D, 0x59,
        0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0, 0x89, 0x5D, 0xF4,
        0x8B, 0x45, 0xEC, 0x8B, 0x80, 0x80, 0x06, 0x00, 0x00, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8,
        0x89, 0x45, 0xFC, 0x8B, 0x55, 0xF8, 0x85, 0xD2, 0x74, 0x41, 0x8B, 0x45, 0xF8, 0x8B, 0x00,
        0x8B, 0x55, 0xF0, 0x89, 0x02, 0x8B, 0x45, 0xF8, 0x8B, 0x50, 0x04, 0x8B, 0x45, 0xF4, 0x89,
        0x10, 0x8B, 0x45, 0xF8, 0x8B, 0x50, 0x08, 0x8B, 0x45, 0xEC, 0x89, 0x90, 0x80, 0x06, 0x00,
        0x00, 0x8B, 0x15, 0x10, 0xCA, 0x5C, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x50, 0x08, 0x8B, 0x45,
        0xFC, 0xA3, 0x10, 0xCA, 0x5C, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
        0x8B, 0x45, 0xF0, 0x89, 0x10, 0x8B, 0x45, 0xF4, 0x89, 0x10, 0x31, 0xC0, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x80, 0xB8, 0x56,
        0x04, 0x00, 0x00, 0x00, 0x74, 0x56, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0xA8, 0x05, 0x00, 0x00,
        0x10, 0x75, 0x54, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0xC4, 0x06, 0x00, 0x00, 0x10, 0x74, 0x19,
        0x8B, 0x45, 0xFC, 0x80, 0xA0, 0xC4, 0x06, 0x00, 0x00, 0xEF, 0x8B, 0x45, 0xFC, 0xC7, 0x80,
        0xEC, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xEB, 0x17, 0x8B, 0x45, 0xFC, 0x80, 0x88,
        0xC4, 0x06, 0x00, 0x00, 0x10, 0x8B, 0x45, 0xFC, 0xC7, 0x80, 0xEC, 0x06, 0x00, 0x00, 0x01,
        0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x80, 0x88, 0xA8, 0x05, 0x00, 0x00, 0x10, 0x89, 0xEC,
        0x5D, 0xC3, 0x8B, 0x45, 0xFC, 0x80, 0xA0, 0xA8, 0x05, 0x00, 0x00, 0xEF, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    &[
        0x53, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC,
        0x31, 0xD2, 0x89, 0x14, 0x85, 0x60, 0xF3, 0x5C, 0x00, 0x8B, 0x45, 0xFC, 0x89, 0x14, 0x85,
        0x78, 0xF3, 0x5C, 0x00, 0x83, 0x7D, 0xFC, 0x04, 0x75, 0x11, 0xBB, 0xFF, 0xFF, 0xFF, 0xFF,
        0xBA, 0x05, 0x00, 0x00, 0x00, 0xA1, 0x74, 0xF2, 0x5C, 0x00, 0xEB, 0x34, 0x8B, 0x75, 0xFC,
        0x83, 0xFE, 0x05, 0x75, 0x18, 0xBB, 0xFF, 0xFF, 0xFF, 0xFF, 0xA1, 0x7C, 0xF2, 0x5C, 0x00,
        0x89, 0xF2, 0xE8, 0x2E, 0xC2, 0x11, 0x00, 0x89, 0xEC, 0x5D, 0x5E, 0x5A, 0x5B, 0xC3, 0x8B,
        0x45, 0xFC, 0xBB, 0xFF, 0xFF, 0xFF, 0xFF, 0xBA, 0x05, 0x00, 0x00, 0x00, 0x8B, 0x04, 0xC5,
        0xCC, 0xF2, 0x5C, 0x00, 0xE8, 0x0E, 0xC2, 0x11, 0x00, 0x89, 0xEC, 0x5D, 0x5E, 0x5A, 0x5B,
        0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x8B, 0x0D, 0x4C, 0xEB, 0x81,
        0x00, 0x89, 0x45, 0xF4, 0x8B, 0x04, 0xCD, 0x60, 0xEB, 0x81, 0x00, 0x89, 0x45, 0xF8, 0x89,
        0x4D, 0xFC, 0xEB, 0x19, 0x8B, 0x45, 0xFC, 0x8B, 0x75, 0xFC, 0x8D, 0x3C, 0xF5, 0x5C, 0xEB,
        0x81, 0x00, 0x8D, 0x34, 0xC5, 0x54, 0xEB, 0x81, 0x00, 0xA5, 0xA5, 0xFF, 0x4D, 0xFC, 0x83,
        0x7D, 0xFC, 0x00, 0x7E, 0x0F, 0x8B, 0x55, 0xFC, 0x8B, 0x45, 0xF4, 0x3B, 0x04, 0xD5, 0x54,
        0xEB, 0x81, 0x00, 0x7E, 0xD2, 0x8B, 0x55, 0xFC, 0x8B, 0x45, 0xF4, 0x89, 0x04, 0xD5, 0x5C,
        0xEB, 0x81, 0x00, 0x8B, 0x55, 0xFC, 0x8B, 0x45, 0xF8, 0x41, 0x89, 0x04, 0xD5, 0x60, 0xEB,
        0x81, 0x00, 0x89, 0x0D, 0x4C, 0xEB, 0x81, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59,
        0xC3,
    ],
    &[
        0x52, 0xBA, 0x00, 0x10, 0x00, 0x00, 0x3D, 0xB0, 0x04, 0x00, 0x00, 0x7C, 0x0F, 0x2D, 0xB0,
        0x04, 0x00, 0x00, 0x01, 0xD2, 0x3D, 0xB0, 0x04, 0x00, 0x00, 0x7D, 0xF2, 0x90, 0x3D, 0x50,
        0xFB, 0xFF, 0xFF, 0x7F, 0x09, 0xD1, 0xFA, 0x05, 0xB0, 0x04, 0x00, 0x00, 0xEB, 0xF0, 0x69,
        0xC0, 0x9D, 0x36, 0x00, 0x00, 0xC1, 0xF8, 0x10, 0x3D, 0x01, 0xFF, 0xFF, 0xFF, 0x7D, 0x1F,
        0xB8, 0x01, 0xFF, 0xFF, 0xFF, 0x8A, 0x80, 0x4C, 0x64, 0x5C, 0x00, 0x25, 0xFF, 0x00, 0x00,
        0x00, 0x05, 0x00, 0x01, 0x00, 0x00, 0x0F, 0xAF, 0xD0, 0xC1, 0xFA, 0x09, 0x89, 0xD0, 0x5A,
        0xC3, 0x85, 0xC0, 0x7C, 0xE2, 0x8A, 0x80, 0x4C, 0x63, 0x5C, 0x00, 0x25, 0xFF, 0x00, 0x00,
        0x00, 0x05, 0x00, 0x01, 0x00, 0x00, 0x0F, 0xAF, 0xD0, 0xC1, 0xFA, 0x08, 0x89, 0xD0, 0x5A,
        0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0xB8, 0x55, 0x2A, 0x59, 0x00, 0xE8, 0x7E,
        0xAA, 0xFF, 0xFF, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x15, 0xB8, 0x0F, 0x66, 0x00, 0x8B,
        0x45, 0xF8, 0xBA, 0x10, 0x00, 0x00, 0x00, 0xE8, 0x16, 0xAB, 0x10, 0x00, 0x89, 0x45, 0xFC,
        0x83, 0x7D, 0xFC, 0x00, 0x74, 0x41, 0x8B, 0x45, 0xFC, 0x8B, 0x00, 0xA3, 0xB8, 0x0F, 0x66,
        0x00, 0x83, 0xF8, 0x20, 0x7E, 0x0A, 0xC7, 0x05, 0xB8, 0x0F, 0x66, 0x00, 0x20, 0x00, 0x00,
        0x00, 0x8B, 0x15, 0xB8, 0x0F, 0x66, 0x00, 0x89, 0xD3, 0xC1, 0xE3, 0x04, 0x01, 0xD3, 0xC1,
        0xE3, 0x02, 0x8B, 0x45, 0xFC, 0xBA, 0xBC, 0x0F, 0x66, 0x00, 0x83, 0xC0, 0x04, 0xE8, 0xF4,
        0xAA, 0x10, 0x00, 0x8B, 0x45, 0xFC, 0xE8, 0xBC, 0x7F, 0x10, 0x00, 0x89, 0xEC, 0x5D, 0x5A,
        0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x31, 0xC0, 0xE8, 0xC4, 0x2D, 0x03, 0x00, 0x6A, 0x01, 0xE8,
        0xDD, 0x33, 0xFE, 0xFF, 0x83, 0xC4, 0x04, 0x85, 0xC0, 0x74, 0x5C, 0x31, 0xC0, 0xE8, 0xAF,
        0x2D, 0x03, 0x00, 0x6A, 0x03, 0xE8, 0xC8, 0x33, 0xFE, 0xFF, 0x83, 0xC4, 0x04, 0x85, 0xC0,
        0x74, 0x47, 0x31, 0xC0, 0xE8, 0x9A, 0x2D, 0x03, 0x00, 0x6A, 0x00, 0xE8, 0xB3, 0x33, 0xFE,
        0xFF, 0x83, 0xC4, 0x04, 0x85, 0xC0, 0x74, 0x32, 0x31, 0xC0, 0xE8, 0x85, 0x2D, 0x03, 0x00,
        0x6A, 0x02, 0xE8, 0x9E, 0x33, 0xFE, 0xFF, 0x83, 0xC4, 0x04, 0x85, 0xC0, 0x75, 0x07, 0xA3,
        0xDC, 0x35, 0x85, 0x00, 0xEB, 0x0A, 0xC7, 0x05, 0xDC, 0x35, 0x85, 0x00, 0x01, 0x00, 0x00,
        0x00, 0x31, 0xC0, 0xE8, 0x5F, 0x2D, 0x03, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x5D, 0x5A,
        0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x31, 0xD2, 0x89, 0x55, 0xFC,
        0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x3B, 0x05, 0x7C, 0x1A,
        0x66, 0x00, 0x7D, 0x20, 0x8B, 0x45, 0xFC, 0x8B, 0x04, 0x85, 0x48, 0x1C, 0x66, 0x00, 0xE8,
        0x1F, 0xF9, 0xFF, 0xFF, 0x8B, 0x45, 0xFC, 0x8B, 0x04, 0x85, 0x48, 0x1C, 0x66, 0x00, 0xE8,
        0xA0, 0xF8, 0xFF, 0xFF, 0xEB, 0xCF, 0x31, 0xF6, 0x89, 0x75, 0xFC, 0xEB, 0x06, 0x8B, 0x45,
        0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x3B, 0x05, 0xD8, 0x1D, 0x68, 0x00, 0x7D, 0x19,
        0x6A, 0x00, 0xB9, 0x32, 0x00, 0x00, 0x00, 0xBA, 0x01, 0x00, 0x00, 0x00, 0x6A, 0x01, 0x31,
        0xDB, 0x31, 0xC0, 0xE8, 0xAF, 0xF6, 0xFF, 0xFF, 0xEB, 0xD6, 0x89, 0xEC, 0x5D, 0x5E, 0x5A,
        0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0xEB, 0x06, 0x8B,
        0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x1D, 0x7D, 0x5C, 0x8B, 0x55, 0xFC, 0x8D,
        0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0x83, 0x3C, 0x85, 0xA0, 0xF0, 0x5C, 0x00,
        0x00, 0x74, 0xDE, 0x8B, 0x55, 0xFC, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0,
        0xC7, 0x04, 0x85, 0x98, 0xF0, 0x5C, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0x8B, 0x55, 0xFC, 0x8D,
        0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0x8B, 0x04, 0x85, 0xA0, 0xF0, 0x5C, 0x00,
        0xE8, 0xA1, 0x54, 0x12, 0x00, 0x8B, 0x55, 0xFC, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00,
        0x29, 0xD0, 0x31, 0xD2, 0x89, 0x14, 0x85, 0xA0, 0xF0, 0x5C, 0x00, 0xEB, 0x98, 0x89, 0xEC,
        0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x88, 0x00, 0x00, 0x00, 0x81, 0xED, 0x82,
        0x00, 0x00, 0x00, 0x31, 0xD2, 0x89, 0x55, 0x7A, 0x89, 0x55, 0x7E, 0x83, 0x3D, 0x64, 0xEA,
        0x5C, 0x00, 0x00, 0x75, 0x4D, 0x8B, 0x75, 0x7A, 0x85, 0xF6, 0x75, 0x46, 0x56, 0x68, 0x80,
        0x00, 0x00, 0x00, 0x8D, 0x45, 0xFA, 0x50, 0x68, 0xEE, 0x20, 0x59, 0x00, 0x2E, 0xFF, 0x15,
        0xA8, 0xF6, 0x58, 0x00, 0x8D, 0x55, 0xFA, 0xB8, 0x03, 0x21, 0x59, 0x00, 0xE8, 0xE3, 0xA0,
        0x12, 0x00, 0x85, 0xC0, 0x75, 0x07, 0xC7, 0x45, 0x7A, 0x01, 0x00, 0x00, 0x00, 0x8B, 0x45,
        0x7E, 0xFF, 0x45, 0x7E, 0x81, 0x7D, 0x7E, 0xF4, 0x01, 0x00, 0x00, 0x7E, 0xBC, 0xC7, 0x45,
        0x7A, 0x01, 0x00, 0x00, 0x00, 0xEB, 0xB3, 0x8D, 0xA5, 0x82, 0x00, 0x00, 0x00, 0x5D, 0x5E,
        0x5A, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x8B, 0x55, 0xF0,
        0x83, 0xC2, 0x0C, 0x8B, 0x45, 0xF4, 0x05, 0xBC, 0x00, 0x00, 0x00, 0xE8, 0x01, 0xFC, 0x11,
        0x00, 0xD8, 0x0D, 0xC9, 0x22, 0x59, 0x00, 0x83, 0xEC, 0x04, 0xDB, 0x1C, 0x24, 0x58, 0x89,
        0x45, 0xF8, 0x8B, 0x55, 0xF0, 0x83, 0xC2, 0x24, 0x8B, 0x45, 0xF4, 0x05, 0xBC, 0x00, 0x00,
        0x00, 0xE8, 0xDE, 0xFB, 0x11, 0x00, 0xD8, 0x0D, 0xC9, 0x22, 0x59, 0x00, 0x83, 0xEC, 0x04,
        0xDB, 0x1C, 0x24, 0x58, 0x89, 0x45, 0xFC, 0x83, 0x3D, 0xF4, 0x4C, 0x7C, 0x00, 0x00, 0x74,
        0x03, 0xF7, 0x5D, 0xF8, 0x8B, 0x55, 0xFC, 0xC1, 0xFA, 0x08, 0x8B, 0x45, 0xF8, 0xC1, 0xF8,
        0x08, 0xE8, 0xF1, 0x39, 0x12, 0x00, 0xC1, 0xE0, 0x06, 0x25, 0xFF, 0xFF, 0x00, 0x00, 0x89,
        0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x31, 0xD2, 0x89, 0x55, 0xF0,
        0x8B, 0x45, 0xE8, 0xE8, 0x59, 0xA5, 0xFD, 0xFF, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xE8, 0xE8,
        0xAE, 0xA5, 0xFD, 0xFF, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xEC, 0xEB, 0x29, 0x8B, 0x45, 0xEC,
        0xC1, 0xE0, 0x02, 0x8B, 0x55, 0xE8, 0x01, 0xC2, 0x8B, 0x45, 0xF0, 0x89, 0x45, 0xFC, 0xDB,
        0x45, 0xFC, 0xD9, 0xC0, 0xD8, 0x42, 0x20, 0xDD, 0xD9, 0xE8, 0x3E, 0xF7, 0x0C, 0x00, 0xDB,
        0x5D, 0xF0, 0x8B, 0x45, 0xEC, 0xFF, 0x45, 0xEC, 0x83, 0x7D, 0xEC, 0x08, 0x7D, 0x1A, 0x83,
        0x7D, 0xEC, 0x00, 0x75, 0x06, 0x83, 0x7D, 0xF4, 0x00, 0x75, 0xE8, 0x83, 0x7D, 0xEC, 0x00,
        0x75, 0xBF, 0x83, 0x7D, 0xF8, 0xFF, 0x75, 0xDC, 0xEB, 0xB7, 0x8B, 0x45, 0xF0, 0x89, 0xEC,
        0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x89, 0x55, 0xF0,
        0x89, 0x5D, 0xF4, 0x8B, 0x45, 0xF0, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0x83,
        0x7D, 0xEC, 0x00, 0x74, 0x1E, 0x8B, 0x75, 0xEC, 0xB9, 0x04, 0x00, 0x00, 0x00, 0x8D, 0x7D,
        0xFC, 0x83, 0xC6, 0x38, 0x57, 0x89, 0xC8, 0xC1, 0xE9, 0x02, 0xF2, 0xA5, 0x8A, 0xC8, 0x80,
        0xE1, 0x03, 0xF2, 0xA4, 0x5F, 0x66, 0x83, 0x3D, 0x0C, 0x65, 0x82, 0x00, 0x00, 0x74, 0x0F,
        0x8B, 0x45, 0xF8, 0x8B, 0x40, 0x04, 0x85, 0xC0, 0x76, 0x0C, 0x83, 0xF8, 0x01, 0x74, 0x0E,
        0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x59, 0xC3, 0xE8, 0x1A, 0xF8, 0xFF, 0xFF, 0xEB, 0xF2, 0x8B,
        0x45, 0xEC, 0x31, 0xDB, 0x31, 0xD2, 0xE8, 0x0C, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5F,
        0x5E, 0x59, 0xC3,
    ],
];

// ---- sub_40A040 / sub_40A0C0: shared 32-node free list at 0x5CC890 (stride 12) ----
pub const R621GN_40A040_HEAD_VA: u32 = 0x005C_CA10;
pub const R621GN_40A040_HEAD: [u32; 7] = [
    0x005C_C890,
    0x005C_C890,
    0x005C_C890,
    0x005C_C890,
    0x005C_C890,
    0,
    0x005C_C890,
];
pub const R621GN_40A040_POOL_BASE: u32 = 0x005C_C890;
pub const R621GN_40A040_NODE_BYTES: u32 = 12;
pub const R621GN_40A040_NODE_COUNT: u32 = 32;
pub const R621GN_40A040_LAST_NODE: u32 = 0x005C_CA04;
pub const R621GN_40A040_LAST_NEXT: u32 = 0;
pub const R621GN_40A040_OBJ_LIST_OFF: u32 = 0x680;
pub const R621GN_40A040_NODE_NEXT_OFF: u32 = 8;

// ---- sub_40BB50: enable-gated 0x10 latch with inner toggle + value ----
pub const R621GN_40BB50_ENABLE_OFF: u32 = 0x456;
pub const R621GN_40BB50_OUTER_OFF: u32 = 0x5A8;
pub const R621GN_40BB50_INNER_OFF: u32 = 0x6C4;
pub const R621GN_40BB50_VALUE_OFF: u32 = 0x6EC;
pub const R621GN_40BB50_BIT: u8 = 0x10;
pub const R621GN_40BB50_CLEAR_MASK: u8 = 0xEF;

// ---- sub_42EBA0: clear two 8-dword arrays, pick channel, call 54AE20(5,-1) ----
pub const R621GN_42EBA0_A_VA: u32 = 0x005C_F360;
pub const R621GN_42EBA0_B_VA: u32 = 0x005C_F378;
pub const R621GN_42EBA0_B6: [u32; 7] = [
    0x05C2_CFC8,
    0x0329_CFC8,
    0x0334_CFC8,
    0x032B_CFC8,
    0x0329_CFC8,
    0,
    0x0321_CFC8,
];
pub const R621GN_42EBA0_PTR4_VA: u32 = 0x005C_F274;
pub const R621GN_42EBA0_PTR5_VA: u32 = 0x005C_F27C;
pub const R621GN_42EBA0_PTR4: [u32; 7] = [
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0,
    0xFFFF_FFFF,
];
pub const R621GN_42EBA0_PTR5: [u32; 7] = [
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    0,
    0xFFFF_FFFF,
];
pub const R621GN_42EBA0_TABLE_VA: u32 = 0x005C_F2CC;
pub const R621GN_42EBA0_TABLE_STRIDE: u32 = 8;
pub const R621GN_42EBA0_TABLE: [u32; 8] = [0xFFFF_FFFF; 8];
pub const R621GN_42EBA0_TABLE_DIALOG: [u32; 8] = [0; 8];
pub const R621GN_42EBA0_ARG_EDX: u32 = 5;
pub const R621GN_42EBA0_ARG_EBX: i32 = -1;

// ---- sub_4E89B0: insertion into sorted {key,value} array at 0x81EB5C stride 8 ----
pub const R621GN_4E89B0_COUNT_VA: u32 = 0x0081_EB4C;
pub const R621GN_4E89B0_COUNT: [u32; 7] = [0; 7];
pub const R621GN_4E89B0_KEY_VA: u32 = 0x0081_EB5C;
pub const R621GN_4E89B0_VALUE_VA: u32 = 0x0081_EB60;
pub const R621GN_4E89B0_RECORD_BYTES: u32 = 8;
pub const R621GN_4E89B0_FIRST_RECORDS: [u32; 16] = [0; 16];

// ---- sub_567C80: fold by 1200, 13981/65536 triangle, table 0x5C634C ----
pub const R621GN_567C80_TABLE_VA: u32 = 0x005C_634C;
pub const R621GN_567C80_TABLE_END_VA: u32 = 0x005C_644C;
pub const R621GN_567C80_TABLE_SHA256: &str =
    "24e944a9313649312e7251afb205894bcf816f2e8005ae004e5a30a5806baa15";
pub const R621GN_567C80_PERIOD: i32 = 1200;
pub const R621GN_567C80_INIT_SCALE: i32 = 4096;
pub const R621GN_567C80_MUL: i32 = 13981;
pub const R621GN_567C80_MIN_INDEX: i32 = -255;
pub const R621GN_567C80_INPUTS: [i32; 17] = [
    -3600, -2400, -1200, -1199, -600, -1, 0, 1, 300, 599, 600, 1199, 1200, 1500, 2400, 3600, 10000,
];
pub const R621GN_567C80_OUTPUTS: [i32; 17] = [
    512, 1024, 2048, 2056, 2904, 4088, 4096, 4096, 4864, 5792, 5792, 8176, 8192, 9728, 16384,
    32768, 1323008,
];
pub const R621GN_567C80_TABLE: [u8; 256] = [
    0, 1, 2, 2, 3, 4, 4, 5, 6, 7, 7, 8, 9, 9, 10, 11, 12, 12, 13, 14, 14, 15, 16, 17, 17, 18, 19,
    20, 20, 21, 22, 23, 23, 24, 25, 26, 26, 27, 28, 29, 30, 30, 31, 32, 33, 33, 34, 35, 36, 37, 37,
    38, 39, 40, 41, 41, 42, 43, 44, 45, 45, 46, 47, 48, 49, 50, 50, 51, 52, 53, 54, 55, 55, 56, 57,
    58, 59, 60, 61, 61, 62, 63, 64, 65, 66, 67, 67, 68, 69, 70, 71, 72, 73, 74, 75, 75, 76, 77, 78,
    79, 80, 81, 82, 83, 84, 85, 86, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100,
    101, 102, 103, 104, 105, 106, 107, 108, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 119,
    120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138,
    139, 140, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 154, 155, 156, 157, 158, 159,
    160, 161, 163, 164, 165, 166, 167, 168, 169, 171, 172, 173, 174, 175, 176, 178, 179, 180, 181,
    182, 183, 185, 186, 187, 188, 189, 191, 192, 193, 194, 196, 197, 198, 199, 200, 202, 203, 204,
    205, 207, 208, 209, 210, 212, 213, 214, 216, 217, 218, 219, 221, 222, 223, 225, 226, 227, 229,
    230, 231, 232, 234, 235, 236, 238, 239, 240, 242, 243, 245, 246, 247, 249, 250, 251, 253, 254,
    255,
];

// ---- sub_43DB00: open ".cam", alloc 0x10, clamp count to 32, copy 0x44*count ----
pub const R621GN_43DB00_FILE_VA: u32 = 0x0059_2A55;
pub const R621GN_43DB00_FILE: &str = ".cam";
pub const R621GN_43DB00_COUNT_VA: u32 = 0x0066_0FB8;
pub const R621GN_43DB00_COUNT: [u32; 7] = [7, 7, 7, 7, 7, 0, 7];
pub const R621GN_43DB00_TABLE_VA: u32 = 0x0066_0FBC;
pub const R621GN_43DB00_RECORD_BYTES: u32 = 0x44;
pub const R621GN_43DB00_CLAMP: u32 = 32;
pub const R621GN_43DB00_TABLE_SHA256: &str =
    "673b500c8a6e7db4853327b87e18b55120d7ac239ee22b0feda22ec0b66e5b18";
pub const R621GN_43DB00_RECORD_FLAGS: [u32; 7] = [1, 0, 1, 1, 1, 1, 1];
pub const R621GN_43DB00_RECORD0_FLOAT_BITS: [u32; 3] = [0x4336_E2D6, 0x414D_B341, 0xC2E9_F351];
pub const R621GN_43DB00_RECORD0_TAIL: [u32; 3] = [30, 45, 60];

// ---- sub_5179C0: probes 1,3,0 gate; flag = probe(2)!=0; return 1 else 0 ----
pub const R621GN_5179C0_FLAG_VA: u32 = 0x0085_35DC;
pub const R621GN_5179C0_FLAG: [u32; 7] = [0; 7];
pub const R621GN_5179C0_ORDER: [u32; 4] = [1, 3, 0, 2];

// ---- sub_408380: two count loops; blit call args 0,1,50,0,1,0; returns second count ----
pub const R621GN_408380_COUNT1_VA: u32 = 0x0066_1A7C;
pub const R621GN_408380_COUNT1: [u32; 7] = [0; 7];
pub const R621GN_408380_ARRAY_VA: u32 = 0x0066_1C48;
pub const R621GN_408380_ARRAY0: [u32; 7] = [0; 7];
pub const R621GN_408380_COUNT2_VA: u32 = 0x0068_1DD8;
pub const R621GN_408380_COUNT2: [u32; 7] = [0; 7];
pub const R621GN_408380_BLIT_ARGS: [u32; 6] = [0, 1, 50, 0, 1, 0];

// ---- sub_420630: 29 records stride 12 {id, flag, ptr}; free ptr; return 28 ----
pub const R621GN_420630_RECORD_VA: u32 = 0x005C_F098;
pub const R621GN_420630_ID_OFF: u32 = 0;
pub const R621GN_420630_FLAG_OFF: u32 = 4;
pub const R621GN_420630_PTR_OFF: u32 = 8;
pub const R621GN_420630_RECORD_BYTES: u32 = 12;
pub const R621GN_420630_ENTRIES: usize = 29;
pub const R621GN_420630_NONZERO_PTR_INDICES: [usize; 8] = [0, 1, 2, 3, 4, 6, 7, 10];
pub const R621GN_420630_IDS: [u32; 11] = [
    0,
    1,
    2,
    5,
    6,
    0xFFFF_FFFF,
    3,
    4,
    0xFFFF_FFFF,
    0xFFFF_FFFF,
    7,
];
pub const R621GN_420630_PAIRFINAL_PTRS: [u32; 8] = [
    0x0634_EA28,
    0x063E_EEB0,
    0x0640_0028,
    0x0658_2B98,
    0x0661_7FF0,
    0x0652_9258,
    0x0653_0738,
    0x0662_9998,
];
pub const R621GN_420630_PTR_NONZERO_COUNTS: [u8; 7] = [8, 8, 8, 8, 8, 1, 8];
pub const R621GN_420630_DIALOG_PTR: u32 = 0x0687_14C8;
pub const R621GN_420630_RETURN: u32 = 28;

// ---- sub_420840: poll mciSendStringA("status cdaudio ready") until "true" or 501 ----
pub const R621GN_420840_GATE_VA: u32 = 0x005C_EA64;
pub const R621GN_420840_GATE: [u32; 7] = [0; 7];
pub const R621GN_420840_CMD_VA: u32 = 0x0059_20EE;
pub const R621GN_420840_CMD: &str = "status cdaudio ready";
pub const R621GN_420840_EXPECT_VA: u32 = 0x0059_2103;
pub const R621GN_420840_EXPECT: &str = "true";
pub const R621GN_420840_BUF_SIZE: u32 = 0x80;
pub const R621GN_420840_MAX_TRIES: u32 = 500;
pub const R621GN_420840_MCI_IAT_VA: u32 = 0x0058_F6A8;
pub const R621GN_420840_MCI_IAT: [u32; 7] = [
    0x74C7_2160,
    0x74DC_2160,
    0x74DC_2160,
    0x74DC_2160,
    0x74DC_2160,
    0x73D8_2160,
    0x73D8_2160,
];

// ---- sub_4274A0: dot(a2+0xBC, a1+0xC/+0x24) * 65536 -> angle<<6 & 0xFFFF ----
pub const R621GN_4274A0_SCALE_VA: u32 = 0x0059_22C9;
pub const R621GN_4274A0_SCALE_BITS: u32 = 0x4780_0000;
pub const R621GN_4274A0_SCALE: f32 = 65536.0;
pub const R621GN_4274A0_NEGATE_FLAG_VA: u32 = 0x007C_4CF4;
pub const R621GN_4274A0_NEGATE_FLAG: [u32; 7] = [0; 7];
pub const R621GN_4274A0_OFF_A: u32 = 0x0C;
pub const R621GN_4274A0_OFF_B: u32 = 0x24;
pub const R621GN_4274A0_OFF_V: u32 = 0xBC;
pub const R621GN_4274A0_ATAN_TABLE_VA: u32 = 0x005C_6248;
pub const R621GN_4274A0_ATAN_TABLE_FIRST8: [u8; 8] = [0, 1, 1, 2, 3, 3, 4, 4];

// ---- sub_4774A0: field0 skip rule via 0x5B07D8 / 0x5B07E0, truncated 8-float sum ----
pub const R621GN_4774A0_SKIP_A_VA: u32 = 0x005B_07D8;
pub const R621GN_4774A0_SKIP_A: [i32; 2] = [41, 42];
pub const R621GN_4774A0_SKIP_B_VA: u32 = 0x005B_07E0;
pub const R621GN_4774A0_SKIP_B: [i32; 8] = [-1, -1, 4, 35, 31, 16, 18, 2];
pub const R621GN_4774A0_X9_RETURN: i32 = 39;
pub const R621GN_4774A0_FIELD0_OFF: u32 = 0x20;
pub const R621GN_4774A0_KIND_OFF: u32 = 4;
pub const R621GN_4774A0_FIELD_COUNT: u32 = 8;
pub const R621GN_4774A0_KIND_EXPECTED: i32 = 2;

// ---- sub_4FC370: word 0x82650C gate; kind 0 -> 4FBBF0, kind 1 -> 4FC3F0(a3,0) ----
pub const R621GN_4FC370_WORD_VA: u32 = 0x0082_650C;
pub const R621GN_4FC370_WORD: [u16; 7] = [1; 7];
pub const R621GN_4FC370_KIND_OFF: u32 = 4;
pub const R621GN_4FC370_FORCED_RESULT: i32 = 4;

#[cfg(test)]
mod tests {
    use super::*;

    fn r621gn_fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r621gn_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    #[test]
    fn r621gn_code_pins_14_bodies_7_of_7() {
        assert_eq!(R621GN_DUMPS.len(), 7);
        assert_eq!(R621GN_NAMES.len(), 14);
        assert_eq!(R621GN_EAS.len(), 14);
        assert_eq!(R621GN_SIZES.len(), 14);
        assert_eq!(R621GN_CODE_SHA256.len(), 14);
        assert_eq!(R621GN_CODE_FNV64.len(), 14);
        assert_eq!(R621GN_CODE.len(), 14);
        assert_eq!(R621GN_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R621GN_CODE[i].len(),
                R621GN_SIZES[i] as usize,
                "{}",
                R621GN_NAMES[i]
            );
            assert_eq!(
                r621gn_fnv64(R621GN_CODE[i]),
                R621GN_CODE_FNV64[i],
                "{}",
                R621GN_NAMES[i]
            );
            assert_eq!(R621GN_CODE_SHA256[i].len(), 64);
            for &(off, target) in R621GN_DIRECT_CALLS[i] {
                assert_eq!(
                    r621gn_call_target(R621GN_CODE[i], R621GN_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R621GN_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 28);
        assert_eq!(R621GN_EAS[0], 0x0040_A040);
        assert_eq!(R621GN_SIZES[0], 121);
        assert_eq!(R621GN_EAS[5], 0x0056_7C80);
        assert_eq!(R621GN_SIZES[5], 121);
        assert_eq!(R621GN_EAS[6], 0x0043_DB00);
        assert_eq!(R621GN_SIZES[6], 122);
        assert_eq!(R621GN_EAS[7], 0x0051_79C0);
        assert_eq!(R621GN_SIZES[7], 122);
        assert_eq!(R621GN_EAS[8], 0x0040_8380);
        assert_eq!(R621GN_SIZES[8], 123);
        assert_eq!(R621GN_EAS[13], 0x004F_C370);
        assert_eq!(R621GN_SIZES[13], 123);
        assert_eq!(R621GN_SIZES.iter().map(|&s| s as u32).sum::<u32>(), 1708);
        assert_eq!(R621GN_SIZES.iter().filter(|&&s| s == 121).count(), 6);
        assert_eq!(R621GN_SIZES.iter().filter(|&&s| s == 122).count(), 2);
        assert_eq!(R621GN_SIZES.iter().filter(|&&s| s == 123).count(), 6);
        assert_eq!(
            R621GN_CODE_SHA256[0],
            "a147a617878172a2d04c85978eea39504b057459a93d81872259b19f9daca11b"
        );
        assert_eq!(R621GN_CODE_FNV64[0], 0xDBF2_FC02_CA71_219E);
        assert_eq!(
            R621GN_CODE_SHA256[13],
            "65ed6e677314531a2dc2ad6b7c1cd78197aaee0cc9948865c7961c119edb0bac"
        );
        assert_eq!(R621GN_CODE_FNV64[13], 0x29BD_9F5D_AE08_9E5C);
    }

    #[test]
    fn r621gn_40a040_alloc_appends_object_list_and_pops_free_list() {
        assert_eq!(R621GN_40A040_HEAD_VA, 0x005C_CA10);
        assert_eq!(R621GN_40A040_POOL_BASE, 0x005C_C890);
        assert_eq!(R621GN_40A040_HEAD[0], R621GN_40A040_POOL_BASE);
        assert_eq!(R621GN_40A040_HEAD[5], 0);
        assert_eq!(
            R621GN_40A040_POOL_BASE + R621GN_40A040_NODE_BYTES * R621GN_40A040_NODE_COUNT,
            R621GN_40A040_HEAD_VA
        );
        assert_eq!(R621GN_40A040_LAST_NODE, R621GN_40A040_POOL_BASE + 12 * 31);
        assert_eq!(R621GN_40A040_LAST_NEXT, 0);
        let mut pool = [[0u32; 3]; 32];
        for i in 0..31 {
            pool[i][2] = R621GN_40A040_POOL_BASE + 12 * (i as u32 + 1);
        }
        assert_eq!(pool[0][2], 0x005C_C89C);
        assert_eq!(pool[31][2], 0);
        fn alloc(
            head: &mut u32,
            list: &mut u32,
            pool: &mut [[u32; 3]; 32],
            a1: u32,
            a2: u32,
        ) -> u32 {
            let node = *head;
            assert_ne!(node, 0);
            let ni = ((node - R621GN_40A040_POOL_BASE) / 12) as usize;
            if *list == 0 {
                *list = node;
            } else {
                let mut tail = *list;
                loop {
                    let ti = ((tail - R621GN_40A040_POOL_BASE) / 12) as usize;
                    if pool[ti][2] == 0 {
                        pool[ti][2] = node;
                        break;
                    }
                    tail = pool[ti][2];
                }
            }
            let next = pool[ni][2];
            pool[ni] = [a2, a1, 0];
            *head = next;
            node
        }
        let mut head = R621GN_40A040_HEAD[0];
        let mut list = 0u32;
        let n0 = alloc(&mut head, &mut list, &mut pool, 0x1111, 0x2222);
        assert_eq!(n0, 0x005C_C890);
        assert_eq!(list, n0);
        assert_eq!(head, 0x005C_C89C);
        assert_eq!(pool[0], [0x2222, 0x1111, 0]);
        let n1 = alloc(&mut head, &mut list, &mut pool, 0x3333, 0x4444);
        assert_eq!(n1, 0x005C_C89C);
        assert_eq!(list, n0);
        assert_eq!(pool[0][2], n1);
        assert_eq!(pool[1], [0x4444, 0x3333, 0]);
        assert_eq!(head, 0x005C_C8A8);
        assert_eq!(&R621GN_CODE[0][0x1B..0x1F], &[0x80, 0x06, 0x00, 0x00]);
        assert_eq!(&R621GN_CODE[0][0x70..0x74], &[0x10, 0xCA, 0x5C, 0x00]);
    }

    #[test]
    fn r621gn_40a0c0_free_pops_object_list_and_recycles_node() {
        assert_eq!(R621GN_40A040_OBJ_LIST_OFF, 0x680);
        let mut pool = [[0u32; 3]; 32];
        for i in 0..31 {
            pool[i][2] = R621GN_40A040_POOL_BASE + 12 * (i as u32 + 1);
        }
        let n0 = 0x005C_C890u32;
        let n1 = 0x005C_C89Cu32;
        pool[0] = [0x2222, 0x1111, 0];
        pool[1] = [0x4444, 0x3333, 0];
        let mut list = n0;
        pool[0][2] = n1;
        let mut head = 0x005C_C8A8u32;
        fn free(
            head: &mut u32,
            list: &mut u32,
            pool: &mut [[u32; 3]; 32],
            out0: &mut u32,
            out1: &mut u32,
        ) -> u32 {
            let node = *list;
            if node == 0 {
                *out0 = 0;
                *out1 = 0;
                return 0;
            }
            let ni = ((node - R621GN_40A040_POOL_BASE) / 12) as usize;
            *out0 = pool[ni][0];
            *out1 = pool[ni][1];
            *list = pool[ni][2];
            pool[ni][2] = *head;
            *head = node;
            1
        }
        let (mut o0, mut o1) = (0u32, 0u32);
        assert_eq!(free(&mut head, &mut list, &mut pool, &mut o0, &mut o1), 1);
        assert_eq!((o0, o1), (0x2222, 0x1111));
        assert_eq!(list, n1);
        assert_eq!(head, n0);
        assert_eq!(pool[0][2], 0x005C_C8A8);
        assert_eq!(free(&mut head, &mut list, &mut pool, &mut o0, &mut o1), 1);
        assert_eq!((o0, o1), (0x4444, 0x3333));
        assert_eq!(list, 0);
        assert_eq!(head, n1);
        assert_eq!(pool[1][2], n0);
        assert_eq!(free(&mut head, &mut list, &mut pool, &mut o0, &mut o1), 0);
        assert_eq!((o0, o1), (0, 0));
        assert_eq!(list, 0);
        assert_eq!(head, n1);
        assert_eq!(&R621GN_CODE[1][0x14..0x18], &[0x80, 0x06, 0x00, 0x00]);
        assert_eq!(&R621GN_CODE[1][0x48..0x4C], &[0x80, 0x06, 0x00, 0x00]);
    }

    #[test]
    fn r621gn_40bb50_enable_latch_toggles_inner_bit_and_value() {
        assert_eq!(R621GN_40BB50_ENABLE_OFF, 0x456);
        assert_eq!(R621GN_40BB50_OUTER_OFF, 0x5A8);
        assert_eq!(R621GN_40BB50_INNER_OFF, 0x6C4);
        assert_eq!(R621GN_40BB50_VALUE_OFF, 0x6EC);
        assert_eq!(R621GN_40BB50_BIT, 0x10);
        assert_eq!(R621GN_40BB50_CLEAR_MASK, 0xEF);
        #[derive(Clone, Copy, Default)]
        struct Obj {
            enable: u8,
            outer: u8,
            inner: u8,
            value: u32,
        }
        fn toggle(s: &mut Obj) -> *const Obj {
            if s.enable != 0 {
                if s.outer & R621GN_40BB50_BIT == 0 {
                    if s.inner & R621GN_40BB50_BIT != 0 {
                        s.inner &= R621GN_40BB50_CLEAR_MASK;
                        s.value = 0;
                    } else {
                        s.inner |= R621GN_40BB50_BIT;
                        s.value = 1;
                    }
                    s.outer |= R621GN_40BB50_BIT;
                }
            } else {
                s.outer &= R621GN_40BB50_CLEAR_MASK;
            }
            s as *const Obj
        }
        let mut o = Obj {
            enable: 0,
            outer: 0x10,
            inner: 0x10,
            value: 9,
        };
        assert_eq!(toggle(&mut o), &o as *const Obj);
        assert_eq!((o.enable, o.outer, o.inner, o.value), (0, 0, 0x10, 9));
        let mut o = Obj {
            enable: 1,
            outer: 0,
            inner: 0,
            value: 0,
        };
        let p = &o as *const Obj;
        assert_eq!(toggle(&mut o), p);
        assert_eq!((o.outer, o.inner, o.value), (0x10, 0x10, 1));
        assert_eq!(toggle(&mut o), p);
        assert_eq!((o.outer, o.inner, o.value), (0x10, 0x10, 1));
        o.enable = 0;
        toggle(&mut o);
        assert_eq!((o.outer, o.inner, o.value), (0, 0x10, 1));
        o.enable = 1;
        toggle(&mut o);
        assert_eq!((o.outer, o.inner, o.value), (0x10, 0, 0));
        assert_eq!(&R621GN_CODE[2][0x0E..0x12], &[0x56, 0x04, 0x00, 0x00]);
        assert_eq!(&R621GN_CODE[2][0x1A..0x1E], &[0xA8, 0x05, 0x00, 0x00]);
        assert_eq!(&R621GN_CODE[2][0x26..0x2A], &[0xC4, 0x06, 0x00, 0x00]);
        assert_eq!(&R621GN_CODE[2][0x3C..0x40], &[0xEC, 0x06, 0x00, 0x00]);
    }

    #[test]
    fn r621gn_42eba0_clears_two_tables_and_selects_channel_pointer() {
        assert_eq!(R621GN_42EBA0_A_VA, 0x005C_F360);
        assert_eq!(R621GN_42EBA0_B_VA, 0x005C_F378);
        assert_eq!(R621GN_42EBA0_B6[0], 0x05C2_CFC8);
        assert_eq!(R621GN_42EBA0_B6[5], 0);
        assert_eq!(R621GN_42EBA0_TABLE_STRIDE, 8);
        assert_eq!(R621GN_42EBA0_ARG_EDX, 5);
        assert_eq!(R621GN_42EBA0_ARG_EBX, -1);
        assert_eq!(R621GN_42EBA0_TABLE, [0xFFFF_FFFF; 8]);
        assert_eq!(R621GN_42EBA0_TABLE_DIALOG, [0; 8]);
        let mut a = [0xAAAA_AAAAu32; 8];
        let mut b = [0xBBBB_BBBBu32; 8];
        fn clear(a: &mut [u32; 8], b: &mut [u32; 8], idx: usize) {
            a[idx] = 0;
            b[idx] = 0;
        }
        clear(&mut a, &mut b, 5);
        assert_eq!((a[5], b[5], a[4]), (0, 0, 0xAAAA_AAAA));
        fn channel(a1: usize, p4: u32, p5: u32, table: &[u32; 8]) -> u32 {
            if a1 == 4 {
                p4
            } else if a1 == 5 {
                p5
            } else {
                table[a1]
            }
        }
        for a1 in 0..8usize {
            assert_eq!(
                channel(
                    a1,
                    R621GN_42EBA0_PTR4[0],
                    R621GN_42EBA0_PTR5[0],
                    &R621GN_42EBA0_TABLE
                ),
                0xFFFF_FFFF,
                "a1 {}",
                a1
            );
            assert_eq!(
                channel(
                    a1,
                    R621GN_42EBA0_PTR4[5],
                    R621GN_42EBA0_PTR5[5],
                    &R621GN_42EBA0_TABLE_DIALOG
                ),
                0,
                "a1 {}",
                a1
            );
        }
        assert_eq!(&R621GN_CODE[3][0x14..0x18], &[0x60, 0xF3, 0x5C, 0x00]);
        assert_eq!(&R621GN_CODE[3][0x1E..0x22], &[0x78, 0xF3, 0x5C, 0x00]);
        assert_eq!(&R621GN_CODE[3][0x25..0x26], &[0x04]);
        assert_eq!(&R621GN_CODE[3][0x2E..0x32], &[0x05, 0x00, 0x00, 0x00]);
    }

    #[test]
    fn r621gn_4e89b0_inserts_key_into_sorted_record_array() {
        assert_eq!(R621GN_4E89B0_COUNT_VA, 0x0081_EB4C);
        assert_eq!(R621GN_4E89B0_COUNT, [0; 7]);
        assert_eq!(R621GN_4E89B0_KEY_VA + 4, R621GN_4E89B0_VALUE_VA);
        assert_eq!(R621GN_4E89B0_RECORD_BYTES, 8);
        assert_eq!(R621GN_4E89B0_FIRST_RECORDS, [0; 16]);
        fn insert(rec: &mut [(i32, i32); 8], count: &mut usize, a1: i32) -> i32 {
            let v5 = rec[*count].1;
            let mut i = *count as i32;
            while i > 0 && a1 <= rec[(i - 1) as usize].0 {
                rec[i as usize] = rec[(i - 1) as usize];
                i -= 1;
            }
            rec[i as usize] = (a1, v5);
            *count += 1;
            v5
        }
        let mut rec = [(0i32, 0i32); 8];
        let mut count = 0usize;
        assert_eq!(insert(&mut rec, &mut count, 7), 0);
        assert_eq!((count, rec[0]), (1, (7, 0)));
        rec[1] = (0, 555);
        assert_eq!(insert(&mut rec, &mut count, 5), 555);
        assert_eq!((count, rec[0], rec[1]), (2, (5, 555), (7, 0)));
        rec[2] = (0, 777);
        assert_eq!(insert(&mut rec, &mut count, 5), 777);
        assert_eq!(count, 3);
        assert_eq!(&rec[0..3], &[(5, 777), (5, 555), (7, 0)]);
        rec[3] = (0, 888);
        assert_eq!(insert(&mut rec, &mut count, 9), 888);
        assert_eq!(count, 4);
        assert_eq!(&rec[0..4], &[(5, 777), (5, 555), (7, 0), (9, 888)]);
        assert_eq!(&R621GN_CODE[4][0x0C..0x10], &[0x4C, 0xEB, 0x81, 0x00]);
        assert_eq!(&R621GN_CODE[4][0x16..0x1A], &[0x60, 0xEB, 0x81, 0x00]);
        assert_eq!(&R621GN_CODE[4][0x2B..0x2F], &[0x5C, 0xEB, 0x81, 0x00]);
        assert_eq!(&R621GN_CODE[4][0x32..0x36], &[0x54, 0xEB, 0x81, 0x00]);
    }

    #[test]
    fn r621gn_567c80_period_1200_table_scale_and_clamp() {
        assert_eq!(R621GN_567C80_TABLE.len(), 256);
        assert_eq!(R621GN_567C80_TABLE_SHA256.len(), 64);
        assert_eq!(R621GN_567C80_TABLE_END_VA, R621GN_567C80_TABLE_VA + 256);
        assert_eq!(R621GN_567C80_TABLE[0], 0);
        assert_eq!(R621GN_567C80_TABLE[1], 1);
        assert_eq!(R621GN_567C80_TABLE[128], 107);
        assert_eq!(R621GN_567C80_TABLE[255], 255);
        fn eval(a1: i32) -> i32 {
            let mut a = a1;
            let mut i: i32 = R621GN_567C80_INIT_SCALE;
            while a >= R621GN_567C80_PERIOD {
                a -= R621GN_567C80_PERIOD;
                i *= 2;
            }
            while a <= -R621GN_567C80_PERIOD {
                i >>= 1;
                a += R621GN_567C80_PERIOD;
            }
            let mut v2 = (R621GN_567C80_MUL * a) >> 16;
            if v2 < R621GN_567C80_MIN_INDEX {
                v2 = R621GN_567C80_MIN_INDEX;
            }
            if v2 < 0 {
                (((R621GN_567C80_TABLE[(256 + v2) as usize] as i32) + 256) * i) >> 9
            } else {
                (((R621GN_567C80_TABLE[v2 as usize] as i32) + 256) * i) >> 8
            }
        }
        for k in 0..R621GN_567C80_INPUTS.len() {
            assert_eq!(
                eval(R621GN_567C80_INPUTS[k]),
                R621GN_567C80_OUTPUTS[k],
                "input {}",
                R621GN_567C80_INPUTS[k]
            );
        }
        assert_eq!((R621GN_567C80_MUL * -1199) >> 16, -256);
        assert_eq!((R621GN_567C80_MUL * 1199) >> 16, 255);
        assert_eq!(&R621GN_CODE[5][0x2E..0x32], &[0x9D, 0x36, 0x00, 0x00]);
        assert_eq!(&R621GN_CODE[5][0x43..0x47], &[0x4C, 0x64, 0x5C, 0x00]);
        assert_eq!(&R621GN_CODE[5][0x61..0x65], &[0x4C, 0x63, 0x5C, 0x00]);
    }

    #[test]
    fn r621gn_43db00_loads_cam_records_clamped_to_32() {
        assert_eq!(R621GN_43DB00_FILE_VA, 0x0059_2A55);
        assert_eq!(R621GN_43DB00_FILE, ".cam");
        assert_eq!(R621GN_43DB00_FILE.len(), 4);
        assert_eq!(R621GN_43DB00_COUNT[0], 7);
        assert_eq!(R621GN_43DB00_COUNT[5], 0);
        assert_eq!(R621GN_43DB00_RECORD_BYTES, 0x44);
        assert_eq!(R621GN_43DB00_CLAMP, 32);
        fn copied_bytes(count: u32) -> u32 {
            let c = count.min(R621GN_43DB00_CLAMP);
            ((c << 4) + c) << 2
        }
        assert_eq!(copied_bytes(7), 7 * 0x44);
        assert_eq!(copied_bytes(33), 32 * 0x44);
        assert_eq!(copied_bytes(0), 0);
        assert_eq!(R621GN_43DB00_RECORD_FLAGS, [1, 0, 1, 1, 1, 1, 1]);
        assert_eq!(R621GN_43DB00_RECORD0_FLOAT_BITS[0], 0x4336_E2D6);
        assert!((f32::from_bits(R621GN_43DB00_RECORD0_FLOAT_BITS[0]) - 182.88608).abs() < 1e-3);
        assert_eq!(R621GN_43DB00_RECORD0_TAIL, [30, 45, 60]);
        assert_eq!(R621GN_43DB00_TABLE_SHA256.len(), 64);
        assert_eq!(&R621GN_CODE[6][0x09..0x0D], &[0x55, 0x2A, 0x59, 0x00]);
        assert_eq!(&R621GN_CODE[6][0x19..0x1D], &[0xB8, 0x0F, 0x66, 0x00]);
        assert_eq!(&R621GN_CODE[6][0x48..0x4C], &[0x20, 0x00, 0x00, 0x00]);
        assert_eq!(
            &R621GN_CODE[6][0x54..0x5C],
            &[0xC1, 0xE3, 0x04, 0x01, 0xD3, 0xC1, 0xE3, 0x02]
        );
    }

    #[test]
    fn r621gn_5179c0_sequential_probe_sets_flag_from_fourth_probe() {
        assert_eq!(R621GN_5179C0_FLAG_VA, 0x0085_35DC);
        assert_eq!(R621GN_5179C0_FLAG, [0; 7]);
        assert_eq!(R621GN_5179C0_ORDER, [1, 3, 0, 2]);
        fn run(results: [u32; 4]) -> (u32, u32, u32, u32) {
            let mut probes = 0u32;
            let mut ticks = 0u32;
            let mut flag = 0xAAu32;
            for &k in &R621GN_5179C0_ORDER[0..3] {
                ticks += 1;
                probes += 1;
                if results[k as usize] == 0 {
                    return (0, flag, probes, ticks);
                }
            }
            ticks += 1;
            probes += 1;
            flag = u32::from(results[2] != 0);
            ticks += 1;
            (1, flag, probes, ticks)
        }
        assert_eq!(run([1, 1, 1, 1]), (1, 1, 4, 5));
        assert_eq!(run([1, 1, 0, 1]), (1, 0, 4, 5));
        assert_eq!(run([1, 0, 1, 1]), (0, 0xAA, 1, 1));
        assert_eq!(run([1, 1, 1, 0]), (0, 0xAA, 2, 2));
        assert_eq!(run([0, 1, 1, 1]), (0, 0xAA, 3, 3));
        assert_eq!(&R621GN_CODE[7][0x0C..0x0E], &[0x6A, 0x01]);
        assert_eq!(&R621GN_CODE[7][0x21..0x23], &[0x6A, 0x03]);
        assert_eq!(&R621GN_CODE[7][0x36..0x38], &[0x6A, 0x00]);
        assert_eq!(&R621GN_CODE[7][0x4B..0x4D], &[0x6A, 0x02]);
        assert_eq!(&R621GN_CODE[7][0x5A..0x5E], &[0xDC, 0x35, 0x85, 0x00]);
    }

    #[test]
    fn r621gn_408380_two_loops_dispatch_and_blit_count() {
        assert_eq!(R621GN_408380_COUNT1_VA, 0x0066_1A7C);
        assert_eq!(R621GN_408380_COUNT1, [0; 7]);
        assert_eq!(R621GN_408380_ARRAY_VA, 0x0066_1C48);
        assert_eq!(R621GN_408380_ARRAY0, [0; 7]);
        assert_eq!(R621GN_408380_COUNT2_VA, 0x0068_1DD8);
        assert_eq!(R621GN_408380_COUNT2, [0; 7]);
        assert_eq!(R621GN_408380_BLIT_ARGS, [0, 1, 50, 0, 1, 0]);
        fn run(count1: u32, count2: u32) -> (u32, u32, u32, u32) {
            let (mut a, mut b, mut c) = (0u32, 0u32, 0u32);
            for _ in 0..count1 {
                a += 1;
                b += 1;
            }
            for _ in 0..count2 {
                c += 1;
            }
            (count2, a, b, c)
        }
        assert_eq!(run(0, 0), (0, 0, 0, 0));
        assert_eq!(run(2, 3), (3, 2, 2, 3));
        assert_eq!(&R621GN_CODE[8][0x1C..0x20], &[0x7C, 0x1A, 0x66, 0x00]);
        assert_eq!(&R621GN_CODE[8][0x54..0x58], &[0xD8, 0x1D, 0x68, 0x00]);
        assert_eq!(&R621GN_CODE[8][0x5D..0x61], &[0x32, 0x00, 0x00, 0x00]);
    }

    #[test]
    fn r621gn_420630_frees_29_slot_table_and_returns_28() {
        assert_eq!(R621GN_420630_RECORD_VA, 0x005C_F098);
        assert_eq!(R621GN_420630_ID_OFF, 0);
        assert_eq!(R621GN_420630_FLAG_OFF, 4);
        assert_eq!(R621GN_420630_PTR_OFF, 8);
        assert_eq!(R621GN_420630_RECORD_BYTES, 12);
        assert_eq!(R621GN_420630_ENTRIES, 29);
        assert_eq!(R621GN_420630_PTR_NONZERO_COUNTS, [8, 8, 8, 8, 8, 1, 8]);
        assert_eq!(R621GN_420630_DIALOG_PTR, 0x0687_14C8);
        assert_eq!(R621GN_420630_RETURN, 28);
        let mut recs = [(0xFFFF_FFFFu32, 0u32, 0u32); 29];
        for (i, id) in R621GN_420630_IDS.iter().enumerate() {
            recs[i].0 = *id;
        }
        for (k, &i) in R621GN_420630_NONZERO_PTR_INDICES.iter().enumerate() {
            recs[i].2 = R621GN_420630_PAIRFINAL_PTRS[k];
        }
        fn sweep(recs: &mut [(u32, u32, u32); 29]) -> (u32, u32) {
            let mut freed = 0u32;
            for i in 0..29 {
                if recs[i].2 != 0 {
                    recs[i].0 = 0xFFFF_FFFF;
                    freed += 1;
                    recs[i].2 = 0;
                }
            }
            (freed, 28)
        }
        let (freed, ret) = sweep(&mut recs);
        assert_eq!(freed, 8);
        assert_eq!(ret, R621GN_420630_RETURN);
        for i in 0..29 {
            assert_eq!(recs[i].2, 0);
        }
        for &i in &R621GN_420630_NONZERO_PTR_INDICES {
            assert_eq!(recs[i].0, 0xFFFF_FFFF);
        }
        assert_eq!(R621GN_420630_IDS[5], 0xFFFF_FFFF);
        assert_eq!(&R621GN_CODE[9][0x17..0x18], &[0x1D]);
        assert_eq!(&R621GN_CODE[9][0x29..0x2D], &[0xA0, 0xF0, 0x5C, 0x00]);
        assert_eq!(&R621GN_CODE[9][0x3F..0x43], &[0x98, 0xF0, 0x5C, 0x00]);
        assert_eq!(&R621GN_CODE[9][0x43..0x47], &[0xFF, 0xFF, 0xFF, 0xFF]);
    }

    #[test]
    fn r621gn_420840_polls_mci_status_until_true_or_501() {
        assert_eq!(R621GN_420840_GATE_VA, 0x005C_EA64);
        assert_eq!(R621GN_420840_GATE, [0; 7]);
        assert_eq!(R621GN_420840_CMD, "status cdaudio ready");
        assert_eq!(R621GN_420840_CMD.len(), 20);
        assert_eq!(R621GN_420840_EXPECT, "true");
        assert_eq!(R621GN_420840_EXPECT.len(), 4);
        assert_eq!(R621GN_420840_BUF_SIZE, 0x80);
        assert_eq!(R621GN_420840_MAX_TRIES, 500);
        assert_eq!(R621GN_420840_MCI_IAT[0], 0x74C7_2160);
        assert_eq!(R621GN_420840_MCI_IAT[5], 0x73D8_2160);
        fn poll<F: FnMut(u32) -> bool>(gate: u32, mut reply: F) -> (u32, u32) {
            if gate != 0 {
                return (0, 0);
            }
            let mut tries = 0u32;
            let mut done = 0u32;
            while done == 0 {
                let ok = reply(tries);
                tries += 1;
                if ok {
                    done = 1;
                }
                if tries > R621GN_420840_MAX_TRIES {
                    done = 1;
                }
            }
            (tries, done)
        }
        assert_eq!(poll(1, |_| false), (0, 0));
        assert_eq!(poll(0, |_| false), (501, 1));
        assert_eq!(poll(0, |n| n == 0), (1, 1));
        assert_eq!(poll(0, |n| n == 499), (500, 1));
        assert_eq!(poll(0, |n| n == 500), (501, 1));
        assert_eq!(poll(0, |_| true), (1, 1));
        assert_eq!(&R621GN_CODE[10][0x1C..0x20], &[0x64, 0xEA, 0x5C, 0x00]);
        assert_eq!(&R621GN_CODE[10][0x2C..0x30], &[0x80, 0x00, 0x00, 0x00]);
        assert_eq!(&R621GN_CODE[10][0x35..0x39], &[0xEE, 0x20, 0x59, 0x00]);
        assert_eq!(&R621GN_CODE[10][0x44..0x48], &[0x03, 0x21, 0x59, 0x00]);
        assert_eq!(&R621GN_CODE[10][0x61..0x65], &[0xF4, 0x01, 0x00, 0x00]);
    }

    #[test]
    fn r621gn_4274a0_dot_products_scale_65536_and_angle_bits() {
        assert_eq!(R621GN_4274A0_SCALE_VA, 0x0059_22C9);
        assert_eq!(R621GN_4274A0_SCALE_BITS, 0x4780_0000);
        assert_eq!(R621GN_4274A0_SCALE_BITS, R621GN_4274A0_SCALE.to_bits());
        assert_eq!(R621GN_4274A0_SCALE, 65536.0);
        assert_eq!(R621GN_4274A0_NEGATE_FLAG, [0; 7]);
        assert_eq!(R621GN_4274A0_OFF_A, 0x0C);
        assert_eq!(R621GN_4274A0_OFF_B, 0x24);
        assert_eq!(R621GN_4274A0_OFF_V, 0xBC);
        assert_eq!(R621GN_4274A0_ATAN_TABLE_FIRST8, [0, 1, 1, 2, 3, 3, 4, 4]);
        fn scaled_dot(a: &[f32; 3], b: &[f32; 3]) -> i32 {
            ((a[0] * b[0] + a[1] * b[1] + a[2] * b[2]) * R621GN_4274A0_SCALE) as i32
        }
        fn pack(angle: u32) -> u32 {
            (angle << 6) & 0xFFFF
        }
        let v = [1.0f32, 2.0, 4.0];
        let a = [0.5f32, 0.25, -0.5];
        assert_eq!(scaled_dot(&v, &a), -65536);
        assert_eq!(scaled_dot(&v, &a) >> 8, -256);
        assert_eq!(-scaled_dot(&v, &a), 65536);
        assert_eq!(scaled_dot(&[0.5, 0.0, 0.0], &[1.0, 0.0, 0.0]), 32768);
        assert_eq!(pack(128), 8192);
        assert_eq!(pack(256), 16384);
        assert_eq!(pack(1024), 0);
        assert_eq!(pack(1023), 65472);
        assert_eq!(&R621GN_CODE[11][0x21..0x25], &[0xC9, 0x22, 0x59, 0x00]);
        assert_eq!(&R621GN_CODE[11][0x54..0x58], &[0xF4, 0x4C, 0x7C, 0x00]);
        assert_eq!(&R621GN_CODE[11][0x6F..0x72], &[0xC1, 0xE0, 0x06]);
        assert_eq!(&R621GN_CODE[11][0x73..0x77], &[0xFF, 0xFF, 0x00, 0x00]);
    }

    #[test]
    fn r621gn_4774a0_truncated_field_sum_with_field0_skip_rules() {
        assert_eq!(R621GN_4774A0_SKIP_A, [41, 42]);
        assert_eq!(R621GN_4774A0_SKIP_B, [-1, -1, 4, 35, 31, 16, 18, 2]);
        assert_eq!(R621GN_4774A0_FIELD0_OFF, 0x20);
        assert_eq!(R621GN_4774A0_KIND_OFF, 4);
        assert_eq!(R621GN_4774A0_FIELD_COUNT, 8);
        assert_eq!(R621GN_4774A0_KIND_EXPECTED, 2);
        fn skip_a(x: i32) -> i32 {
            if x <= 0 {
                0
            } else if x == 9 {
                R621GN_4774A0_X9_RETURN
            } else if x <= 2 {
                R621GN_4774A0_SKIP_A[(x - 1) as usize]
            } else {
                0
            }
        }
        fn skip_b(kind: i32, x: i32) -> i32 {
            if kind != R621GN_4774A0_KIND_EXPECTED {
                -1
            } else if x <= 0 || x > 8 {
                -1
            } else {
                R621GN_4774A0_SKIP_B[(x - 1) as usize]
            }
        }
        assert_eq!(skip_a(-3), 0);
        assert_eq!(skip_a(0), 0);
        assert_eq!(skip_a(1), 41);
        assert_eq!(skip_a(2), 42);
        assert_eq!(skip_a(3), 0);
        assert_eq!(skip_a(8), 0);
        assert_eq!(skip_a(9), 39);
        assert_eq!(skip_a(10), 0);
        assert_eq!(skip_b(1, 3), -1);
        assert_eq!(skip_b(2, 0), -1);
        assert_eq!(skip_b(2, 1), -1);
        assert_eq!(skip_b(2, 2), -1);
        assert_eq!(skip_b(2, 3), 4);
        assert_eq!(skip_b(2, 4), 35);
        assert_eq!(skip_b(2, 5), 31);
        assert_eq!(skip_b(2, 6), 16);
        assert_eq!(skip_b(2, 7), 18);
        assert_eq!(skip_b(2, 8), 2);
        assert_eq!(skip_b(2, 9), -1);
        fn field_sum(fields: &[f32; 8], kind: i32, start: usize) -> i32 {
            let x = fields[0] as i32;
            let v9 = skip_a(x);
            let v10 = skip_b(kind, x);
            let mut acc = 0i32;
            for i in start..8 {
                if (i != 0 || v9 == 0) && (i != 0 || v10 == -1) {
                    acc = ((acc as f64) + fields[i] as f64) as i32;
                }
            }
            acc
        }
        assert_eq!(
            field_sum(&[3.9, 0.9, 0.9, 0.9, 0.9, 0.9, 0.9, 0.9], 1, 0),
            3
        );
        assert_eq!(
            field_sum(&[3.9, 0.9, 0.9, 0.9, 0.9, 0.9, 0.9, 0.9], 2, 0),
            0
        );
        assert_eq!(
            field_sum(&[9.9, 1.5, 1.5, 1.5, 1.5, 1.5, 1.5, 1.5], 1, 0),
            7
        );
        assert_eq!(field_sum(&[0.6; 8], 1, 0), 0);
        assert_eq!(
            field_sum(&[0.0, 0.0, 0.0, 0.0, 0.0, 2.5, 2.5, 2.5], 2, 5),
            6
        );
        assert_eq!(field_sum(&[0.0; 8], 2, 8), 0);
        assert_eq!(&R621GN_CODE[12][0x42..0x43], &[0x20]);
        assert_eq!(&R621GN_CODE[12][0x56..0x57], &[0x08]);
        assert_eq!(&R621GN_CODE[12][0x62..0x63], &[0x00]);
        assert_eq!(&R621GN_CODE[12][0x6E..0x6F], &[0xFF]);
    }

    #[test]
    fn r621gn_4fc370_word_82650c_dispatches_on_kind() {
        assert_eq!(R621GN_4FC370_WORD_VA, 0x0082_650C);
        assert_eq!(R621GN_4FC370_WORD, [1; 7]);
        assert_eq!(R621GN_4FC370_KIND_OFF, 4);
        assert_eq!(R621GN_4FC370_FORCED_RESULT, 4);
        #[derive(Debug, PartialEq)]
        enum Dispatch {
            Init,
            Step(i32),
        }
        fn dispatch(
            a1_nonzero: bool,
            word: u16,
            kind: i32,
            a3: i32,
            a2_ptr: i32,
        ) -> (i32, Option<Dispatch>) {
            let mut result = a2_ptr;
            let mut a3v = a3;
            if a1_nonzero {
                result = R621GN_4FC370_FORCED_RESULT;
                a3v = 0;
            }
            if word != 0 {
                result = kind;
                if kind == 0 {
                    return (0, Some(Dispatch::Init));
                }
                if kind == 1 {
                    return (0, Some(Dispatch::Step(a3v)));
                }
            }
            (result, None)
        }
        assert_eq!(
            dispatch(false, 1, 0, 0x77, 0x1234),
            (0, Some(Dispatch::Init))
        );
        assert_eq!(
            dispatch(false, 1, 1, 0x77, 0x1234),
            (0, Some(Dispatch::Step(0x77)))
        );
        assert_eq!(dispatch(false, 1, 2, 0x77, 0x1234), (2, None));
        assert_eq!(dispatch(false, 1, -1, 0x77, 0x1234), (-1, None));
        assert_eq!(
            dispatch(true, 1, 1, 0x77, 0x1234),
            (0, Some(Dispatch::Step(0)))
        );
        assert_eq!(dispatch(true, 1, 2, 0x77, 0x1234), (2, None));
        assert_eq!(dispatch(false, 0, 1, 0x77, 0x1234), (0x1234, None));
        assert_eq!(dispatch(true, 0, 1, 0x77, 0x1234), (4, None));
        assert_eq!(&R621GN_CODE[13][0x44..0x48], &[0x0C, 0x65, 0x82, 0x00]);
        assert_eq!(&R621GN_CODE[13][0x4E..0x51], &[0x8B, 0x40, 0x04]);
        assert_eq!(&R621GN_CODE[13][0x6B..0x6F], &[0x31, 0xDB, 0x31, 0xD2]);
    }
}
