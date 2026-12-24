//! Round 611 Batch DO -- dump-numeric alignment of 28 tiny (33-35 byte) functions.
//!
//! Every code byte and global value below was read through
//! `tools/research/dump_align_kit.py` from the seven sparse read-only dumps
//! (`pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`,
//! `dialog`, `pause`); addresses are translated through each
//! `*.full.bin.ranges.json` sidecar, never by indexing a sparse `mmap` with a
//! VA.  No reference image or perceptual metric is involved.
//!
//! Each body was read from its 33/34/35 dumped bytes with capstone and every
//! direct `call rel32` is recorded in `R611DO_CALLS` and re-decoded from the
//! same bytes by `tests::r611do_code_bytes_and_call_targets_match_dump`.
//!
//! Dump order for every 7-element array below:
//! `pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`,
//! `dialog`, `pause`.

#![allow(dead_code)]

/// Dump order used by every `R611DO_*` per-dump array.
pub const R611DO_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA of each of the 28 bodies, in table order.
pub const R611DO_EAS: [u32; 28] = [
    0x005217F0, 0x00549C80, 0x004194B0, 0x00439D20, 0x004515C0, 0x00451770, 0x00459EB0, 0x00475B80,
    0x004974A0, 0x004E8980, 0x004ECA90, 0x004F72F0, 0x00503F30, 0x005192D0, 0x005223C0, 0x00525180,
    0x0054D790, 0x0055FE30, 0x00565D9D, 0x00576540, 0x00576C50, 0x00404650, 0x00473770, 0x004C3080,
    0x005115F0, 0x00518800, 0x00533FF0, 0x0053AFD0,
];

/// Dumped body length in bytes (33, 34 or 35).
pub const R611DO_SIZES: [u8; 28] = [
    33, 33, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 35, 35, 35,
    35, 35, 35, 35,
];

/// SHA-256 of the dumped body bytes at each EA; identical in all 7 dumps.
pub const R611DO_CODE_SHA256: [&str; 28] = [
    "ee787ffc6969336315dfcecced501f0c5cd83a63c6fd95fb93ab0b3b5403b562",
    "8b1c708b811291a4d088781560775028f64ffb5efcd8306b4f38488d1c021adf",
    "d01cfa1b322181bfc41a52424f4687b00ffcf5ea36274a88c9c8b0672493927e",
    "b2ace4a6c2ddf432289de2967b6dee395d268405c793e7b35cc0ca2858e50edb",
    "985d338fde82b7f882b09312273b3e011a454572c663ad632fbad91e1818502b",
    "16d0349384949eb23b3eab966a782c89a20588e6f83f42eb19e439a455a220da",
    "0f788c1606b470d4e7670f90ff2aaa0ae91f8d625d442780dafe32052fac22e6",
    "0e340bed896aea58b4d3fd9cb843e20a01c32f27cfcfc67a7cbe2979a79c6bd9",
    "58a1dcc190f3fe714df9bf83037e10a66f21ab44d5ade1fe7bce54b8f0246ce7",
    "e56f78b1f9858076fe18712804db396d08ef980030d0831758b40352fac6aabd",
    "68584ac02688488468c668f474f0501be503adcb6c3bfcab6aebf31e16c78f7d",
    "a5d5693c60a5164fdd1335945ef388bc6012bb74c0c71dc06f2d59fa41930a9e",
    "d392fdbbf7eed7ec0068be78c281a8ba73a74529707d1c5f1994c0fa583119cf",
    "cca4474ab9ddd1ca241750d5394ba7ba080f8dff7fbd8b52b0f73070c21ac8f7",
    "7fbdff763356199ae1f7d61f600611ab32ebfb62a91d452ee4200a722c41b4a1",
    "dba25f4812eef5738fb09cdb988fe606c21164fb30b437dad7c653c3ef1e8d22",
    "8fb2971226d4bc2944c6bacf9ab0269cdc4c72ddc58b38e3caf67cbbe0b274f0",
    "c3bd423782ab75b6112374160e62f62c13cec0de193b29e20a18d5a3be50de94",
    "e6c80763077520a551281d258f8cf533ad5b0ac39a36b26b8408160c89a62c50",
    "15291e39657e0045783b8e1ec4ef1b0c5ccaf07f538ed1c27801b473fc975c1d",
    "ac68f8ec3927f07d40737347de3154f9056896000f96178a65afed0e740b0be8",
    "626ee6dd64de480a6772e783754552157988478363b8fcc7f2b5cdece5242185",
    "52fedc6cf7c45a950fd3453338f69bd305b22faf494f652f69bce1b4095c2a34",
    "16c0a418db8a0c0cc9f893197688d65950f26be1d5bc8da2ee44824c41fd2d9e",
    "629c3857c7ab892837204763215dfe24d29f8c369d6072702353a22e3b06f7c7",
    "b411d082202ab16c9f0006cd0ad280f422dff438841cc852699e83ac77b43783",
    "1c8d947cdb3e45256863095117a6706cb65bc607c1fbafe6fd35ac86c99da6dc",
    "620a9e50aee8a67ec5c7c79bf22e21b607f8cb872c7d37d2860a225878431d44",
];

/// The dumped body bytes at each EA (pairfinal; identical 7/7).
pub const R611DO_CODE: [&[u8]; 28] = [
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x31, 0xC0, 0xA0, 0x00, 0x75, 0x85,
        0x00, 0x3B, 0x45, 0xFC, 0x7D, 0x03, 0x8B, 0x45, 0xFC, 0xA2, 0x00, 0x75, 0x85, 0x00, 0x89,
        0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x56, 0x89, 0xC1, 0xE8, 0xD6, 0xFF, 0xFF, 0xFF, 0xBB, 0x01, 0x00, 0x00, 0x00,
        0x89, 0xC6, 0x8D, 0x41, 0x01, 0x89, 0xDA, 0xE8, 0x85, 0x37, 0xFE, 0xFF, 0x01, 0xF0, 0x5E,
        0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0xBB, 0x48, 0x00, 0x00, 0x00, 0xB8, 0x2C, 0xCE, 0x5C, 0x00,
        0x31, 0xD2, 0xE8, 0x4A, 0xD7, 0x12, 0x00, 0x31, 0xD2, 0x89, 0x15, 0x3C, 0xCA, 0x5C, 0x00,
        0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x8B, 0x15, 0xCC, 0xA9, 0x65, 0x00, 0x85, 0xD2, 0x74, 0x0F,
        0x89, 0xD0, 0x31, 0xC9, 0xE8, 0xF8, 0xBD, 0x10, 0x00, 0x89, 0x0D, 0xCC, 0xA9, 0x65, 0x00,
        0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x5D,
        0xFC, 0x8B, 0x55, 0xF8, 0xB8, 0x05, 0x00, 0x00, 0x00, 0xE8, 0x93, 0xFF, 0xFF, 0xFF, 0x89,
        0xEC, 0x5D, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x5D,
        0xFC, 0x8B, 0x55, 0xF8, 0xB8, 0x05, 0x00, 0x00, 0x00, 0xE8, 0x53, 0xFF, 0xFF, 0xFF, 0x89,
        0xEC, 0x5D, 0x5B, 0xC3,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0xB8, 0x13, 0x68, 0x00, 0x00, 0x74, 0x12, 0x31, 0xC9,
        0xB8, 0x10, 0x9E, 0x45, 0x00, 0x89, 0x0D, 0xB8, 0x13, 0x68, 0x00, 0xE8, 0xF1, 0x36, 0x0F,
        0x00, 0x5D, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0xE8, 0xE5, 0xFE, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x83,
        0x7D, 0xFC, 0x00, 0x74, 0x0A, 0x8B, 0x45, 0xFC, 0x80, 0x88, 0x78, 0x03, 0x00, 0x00, 0x08,
        0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x00, 0xA3,
        0xF4, 0x82, 0x5B, 0x00, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x04, 0xA3, 0xF8, 0x82, 0x5B, 0x00,
        0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x8B, 0x15, 0x48, 0xEB, 0x81, 0x00, 0xA1, 0x4C, 0xEB, 0x81, 0x00,
        0x39, 0xD0, 0x75, 0x05, 0x31, 0xD0, 0x5D, 0x5A, 0xC3, 0x8B, 0x04, 0xC5, 0x60, 0xEB, 0x81,
        0x00, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x8B, 0x15, 0x4C, 0x1C, 0x82, 0x00, 0x85, 0xD2, 0x74, 0x0F,
        0x89, 0xD0, 0x31, 0xC9, 0xE8, 0x88, 0x90, 0x05, 0x00, 0x89, 0x0D, 0x4C, 0x1C, 0x82, 0x00,
        0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0xE8, 0x48, 0xFF, 0xFF, 0xFF, 0x83, 0x3D, 0x5C, 0xEA, 0x5C, 0x00, 0x00,
        0x74, 0x05, 0xE8, 0x1A, 0xA4, 0xF2, 0xFF, 0xE8, 0x15, 0xA4, 0x01, 0x00, 0xE8, 0xF0, 0xD7,
        0x00, 0x00, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74,
        0x0D, 0x8B, 0x45, 0xFC, 0x31, 0xC9, 0xE8, 0xE6, 0x1B, 0x04, 0x00, 0x89, 0x4D, 0xFC, 0x89,
        0xEC, 0x5D, 0x59, 0xC3,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74,
        0x0D, 0x8B, 0x45, 0xFC, 0x31, 0xC9, 0xE8, 0x46, 0xC8, 0x02, 0x00, 0x89, 0x4D, 0xFC, 0x89,
        0xEC, 0x5D, 0x59, 0xC3,
    ],
    &[
        0x51, 0x52, 0x55, 0x89, 0xE5, 0x8B, 0x15, 0x04, 0x75, 0x86, 0x00, 0x85, 0xD2, 0x74, 0x0F,
        0x89, 0xD0, 0x31, 0xC9, 0xE8, 0x58, 0x37, 0x02, 0x00, 0x89, 0x0D, 0x04, 0x75, 0x86, 0x00,
        0x5D, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0x68, 0xEE, 0x87, 0x00, 0x00, 0x74, 0x12, 0xA1, 0x64,
        0xEE, 0x87, 0x00, 0x31, 0xC9, 0xE8, 0x77, 0x5E, 0x02, 0x00, 0x89, 0x0D, 0x68, 0xEE, 0x87,
        0x00, 0x5D, 0x59, 0xC3,
    ],
    &[
        0x56, 0x57, 0x8B, 0x7C, 0x24, 0x0C, 0x8B, 0x35, 0xB0, 0x39, 0x5C, 0x00, 0x89, 0x3D, 0xB0,
        0x39, 0x5C, 0x00, 0xE8, 0x99, 0xFE, 0xFF, 0xFF, 0x89, 0x35, 0xB0, 0x39, 0x5C, 0x00, 0x5F,
        0x5E, 0xC2, 0x04, 0x00,
    ],
    &[
        0x51, 0x89, 0xC1, 0x89, 0xD0, 0x0F, 0xAF, 0xC2, 0x0F, 0xAF, 0xC2, 0x89, 0xCA, 0x85, 0xC0,
        0x7E, 0x0F, 0x48, 0xC7, 0x02, 0xFF, 0xFF, 0xFF, 0xFF, 0x83, 0xC2, 0x04, 0x85, 0xC0, 0x7F,
        0xF2, 0x90, 0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x53, 0x51, 0x52, 0x56, 0x57, 0x8B, 0x45, 0x0C, 0x0F, 0xA2, 0x8B, 0x75,
        0x08, 0x89, 0x06, 0x89, 0x5E, 0x04, 0x89, 0x56, 0x08, 0x89, 0x4E, 0x0C, 0x5F, 0x5E, 0x5A,
        0x59, 0x5B, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x89, 0xC1, 0x8A, 0x58, 0x02, 0x8A, 0x78, 0x03, 0xE8, 0xC1, 0xFF, 0xFF, 0xFF,
        0x66, 0x3B, 0x59, 0x02, 0x75, 0x08, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x59, 0x5B, 0xC3, 0x31,
        0xC0, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x89, 0xC1, 0x8A, 0x58, 0x04, 0x8A, 0x78, 0x05, 0xE8, 0xC1, 0xFF, 0xFF, 0xFF,
        0x66, 0x3B, 0x59, 0x04, 0x75, 0x08, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x59, 0x5B, 0xC3, 0x31,
        0xC0, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xE8, 0xFF, 0xFC,
        0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x0A, 0x8B, 0x45, 0xFC, 0x80, 0x88, 0xA9, 0x05, 0x00, 0x00,
        0x08, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x83, 0x78, 0x04,
        0x00, 0x74, 0x0B, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x04, 0xE8, 0xA3, 0x23, 0x0D, 0x00, 0x31,
        0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0xBB,
        0x07, 0x00, 0x00, 0x00, 0xB8, 0x02, 0x00, 0x00, 0x00, 0xE8, 0x23, 0xFC, 0xFF, 0xFF, 0x89,
        0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xE8, 0x27, 0x2A, 0x02, 0x00, 0x31, 0xD2, 0xE8, 0x40, 0x5D, 0xFE,
        0xFF, 0x89, 0x15, 0xDC, 0x8F, 0x82, 0x00, 0xE8, 0x35, 0x5D, 0xFE, 0xFF, 0xE8, 0xF0, 0xF3,
        0xFF, 0xFF, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x50,
        0x06, 0xC1, 0xFA, 0x10, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x04, 0xE8, 0x42, 0x77, 0xFF, 0xFF,
        0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x30, 0xE4, 0x88, 0x25, 0x50, 0xA3, 0x8A, 0x00, 0xE8, 0x40, 0x33, 0xFC,
        0xFF, 0xE8, 0x7B, 0xFA, 0xFF, 0xFF, 0xE8, 0x36, 0x33, 0xFC, 0xFF, 0x83, 0x3D, 0x1C, 0x58,
        0x82, 0x00, 0x00, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x3D, 0x84, 0x92, 0x72, 0x00,
        0x00, 0x75, 0x0D, 0x8B, 0x45, 0xFC, 0xE8, 0xD6, 0x00, 0x00, 0x00, 0xE8, 0x51, 0x00, 0x00,
        0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
];

/// Direct `call rel32` sites: `(site_ea, target_ea)`, decoded from the bytes above.
pub const R611DO_CALLS: [&[(u32, u32)]; 28] = [
    &[],
    &[(0x00549C85, 0x00549C60), (0x00549C96, 0x0052D420)],
    &[(0x004194C1, 0x00546C10)],
    &[(0x00439D33, 0x00545B30)],
    &[(0x004515D8, 0x00451570)],
    &[(0x00451788, 0x004516E0)],
    &[(0x00459ECA, 0x0054D5C0)],
    &[(0x00475B86, 0x00475A70)],
    &[],
    &[],
    &[(0x004ECAA3, 0x00545B30)],
    &[
        (0x004F72F3, 0x004F7240),
        (0x004F7301, 0x00421720),
        (0x004F7306, 0x00511720),
        (0x004F730B, 0x00504B00),
    ],
    &[(0x00503F45, 0x00545B30)],
    &[(0x005192E5, 0x00545B30)],
    &[(0x005223D3, 0x00545B30)],
    &[(0x00525194, 0x0054B010)],
    &[(0x0054D7A2, 0x0054D640)],
    &[],
    &[],
    &[(0x0057654A, 0x00576510)],
    &[(0x00576C5A, 0x00576C20)],
    &[(0x0040465C, 0x00404360)],
    &[(0x00473788, 0x00545B30)],
    &[(0x004C3098, 0x004C2CC0)],
    &[
        (0x005115F4, 0x00534020),
        (0x005115FB, 0x004F7340),
        (0x00511606, 0x004F7340),
        (0x0051160B, 0x00510A00),
    ],
    &[(0x00518819, 0x0050FF60)],
    &[
        (0x00533FFB, 0x004F7340),
        (0x00534000, 0x00533A80),
        (0x00534005, 0x004F7340),
    ],
    &[(0x0053AFE5, 0x0053B0C0), (0x0053AFEA, 0x0053B040)],
];

// ---------------------------------------------------------------------------
// Dump-observed globals, seven values in R611DO_DUMPS order.
// ---------------------------------------------------------------------------

/// `byte_857500`: 0 in 7/7 dumps.
pub const R611DO_857500: [u8; 7] = [0, 0, 0, 0, 0, 0, 0];
/// `dword_5CCA3C`: 0 in 7/7 dumps.
pub const R611DO_5CCA3C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// `dword_867504`: object pointer, 0 only in the dialog dump.
pub const R611DO_867504: [u32; 7] = [
    0x0618_2F78,
    0x037F_AF18,
    0x038A_B2A8,
    0x0381_2F78,
    0x037F_99E0,
    0,
    0x0377_AF18,
];
/// First dword of the 0x48-byte block at 0x005CCE2C cleared by sub_4194B0.
pub const R611DO_5CCE2C_DW0: [u32; 7] = [0x665E90, 0, 0, 0, 0, 0, 0];
/// `dword_65A9CC`: object pointer, 0 only in the dialog dump.
pub const R611DO_65A9CC: [u32; 7] = [
    0x05BA_DA50,
    0x0321_DA50,
    0x032C_DA50,
    0x0323_DA50,
    0x0321_DA50,
    0,
    0x0319_DA50,
];
/// `dword_6813B8`: registered-callback flag, 0 only in the dialog dump.
pub const R611DO_6813B8: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
/// `dword_5B82F4`: 0xFFFFFFFF in 7/7 dumps.
pub const R611DO_5B82F4: [u32; 7] = [u32::MAX; 7];
/// `dword_5B82F8`: 0xFFFFFFFF in 7/7 dumps.
pub const R611DO_5B82F8: [u32; 7] = [u32::MAX; 7];
/// `dword_81EB48`: 0 in 7/7 dumps.
pub const R611DO_81EB48: [u32; 7] = [0; 7];
/// `dword_81EB4C`: 0 in 7/7 dumps.
pub const R611DO_81EB4C: [u32; 7] = [0; 7];
/// First `(dword, dword)` pair of `dword_81EB60[2*i]`: (0, 0) in 7/7 dumps.
pub const R611DO_81EB60_PAIR0: [[u32; 2]; 7] = [[0, 0]; 7];
/// `dword_821C4C`: 0 in 7/7 dumps.
pub const R611DO_821C4C: [u32; 7] = [0; 7];
/// `dword_5CEA5C`: 0 in 7/7 dumps.
pub const R611DO_5CEA5C: [u32; 7] = [0; 7];
/// `dword_87EE68`: guard flag, 0 in 7/7 dumps.
pub const R611DO_87EE68: [u32; 7] = [0; 7];
/// `dword_87EE64`: object pointer, 0 in 7/7 dumps.
pub const R611DO_87EE64: [u32; 7] = [0; 7];
/// `dword_5C39B0`: current-mode global, 1 in 7/7 dumps.
pub const R611DO_5C39B0: [u32; 7] = [1; 7];
/// `dword_828FDC`: 0 in six dumps, 1 in the pause dump.
pub const R611DO_828FDC: [u32; 7] = [0, 0, 0, 0, 0, 0, 1];
/// `byte_8AA350`: 0x71 in six dumps, 0 in the dialog dump.
pub const R611DO_8AA350: [u8; 7] = [0x71, 0x71, 0x71, 0x71, 0x71, 0, 0x71];
/// `dword_82581C`: 0 in 7/7 dumps.
pub const R611DO_82581C: [u32; 7] = [0; 7];
/// `dword_729284`: 1 in six dumps, 0 in the dialog dump.
pub const R611DO_729284: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];
/// `dword_68A228`: value returned by sub_475A70 and patched by sub_475B80.
pub const R611DO_68A228: [u32; 7] = [
    87013440, 43432000, 44152896, 43563072, 43432000, 43432000, 42907712,
];

/// Byte offset into the object patched by sub_475B80 (888 = 0x378).
pub const R611DO_475B80_OFFSET: u32 = 0x378;
/// Byte offset into the object patched by sub_404650 (1449 = 0x5A9).
pub const R611DO_404650_OFFSET: u32 = 0x5A9;
/// Static callback address passed to sub_54D5C0 by sub_459EB0.
pub const R611DO_459E10: u32 = 0x0045_9E10;
/// Byte count cleared by sub_4194B0 through memset_ (0x546C10).
pub const R611DO_4194B0_BYTES: u32 = 0x48;

/// Decode one `call rel32` at `site` from a dumped body (`None` if not `0xE8`).
pub fn r611do_call_target(code: &[u8], base: u32, site: u32) -> Option<u32> {
    let off = site.checked_sub(base)? as usize;
    if code.get(off) != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([
        *code.get(off + 1)?,
        *code.get(off + 2)?,
        *code.get(off + 3)?,
        *code.get(off + 4)?,
    ]);
    Some(site.wrapping_add(5).wrapping_add(rel as u32))
}

// ===========================================================================
// Function bodies
// ===========================================================================

/// `sub_5217F0` @ 0x005217F0: `byte_857500 = max_signed(byte_857500, a1)`;
/// returns the new 32-bit value.  `a1` arrives in EAX and the `cmp/jge` is
/// signed; only the low byte is written back to the global.
pub fn r611do_5217f0(old: u8, a1: i32) -> (i32, u8) {
    let current = old as i32;
    let result = if current < a1 { a1 } else { current };
    (result, result as u8)
}

/// `sub_549C80` @ 0x00549C80: `sub_549C60(a1) + sub_52D420(a1 + 1, 1, 1)`.
/// sub_549C60 preserves ECX (`push ecx`/`pop ecx`), so `a1 + 1` is the EAX
/// argument; EDX = 1 and EBX = 1 are the other two arguments.
pub fn r611do_549c80(
    a1: u32,
    size_of: impl FnOnce(u32) -> i32,
    layout: impl FnOnce(u32, u32, u32) -> i32,
) -> i32 {
    let v1 = size_of(a1);
    v1.wrapping_add(layout(a1.wrapping_add(1), 1, 1))
}

/// `sub_4194B0` @ 0x004194B0: `memset_(0x005CCE2C, 0, 0x48)` then
/// `dword_5CCA3C = 0` (EAX = 0x005CCE2C, EDX = 0, EBX = 0x48 at the call).
pub fn r611do_4194b0(block: &mut [u8; 0x48], flag: &mut u32) {
    block.fill(0);
    *flag = 0;
}

/// `sub_439D20` @ 0x00439D20: if `dword_65A9CC` is non-null, call
/// `sub_545B30(obj, 0)` and clear the global.  sub_545B30 preserves ECX
/// (`push ecx`/`pop ecx`), so the value stored after the call is the 0 loaded
/// before it.  Returns `None` when the global was already zero.
pub fn r611do_439d20(slot: &mut u32, release: impl FnOnce(u32, u32) -> i32) -> Option<i32> {
    let obj = *slot;
    if obj == 0 {
        return None;
    }
    let result = release(obj, 0);
    *slot = 0;
    Some(result)
}

/// `sub_4515C0` @ 0x004515C0: forwards to `sub_451570` with
/// EAX = 5, EDX = a1, ECX = a3, EBX = a2.
pub fn r611do_4515c0(
    a1: u32,
    a2: u32,
    a3: u32,
    callee: impl FnOnce(u32, u32, u32, u32) -> i32,
) -> i32 {
    callee(5, a1, a3, a2)
}

/// `sub_451770` @ 0x00451770: forwards to `sub_4516E0` with
/// EAX = 5, EDX = a1, ECX = a3, EBX = a2 (identical register setup to
/// sub_4515C0, only the call target differs).
pub fn r611do_451770(
    a1: u32,
    a2: u32,
    a3: u32,
    callee: impl FnOnce(u32, u32, u32, u32) -> i32,
) -> i32 {
    callee(5, a1, a3, a2)
}

/// `sub_459EB0` @ 0x00459EB0: if `dword_6813B8` is non-null, clear the flag
/// first and call `sub_54D5C0(0x00459E10, 0)` (EAX = 0x459E10, ECX = 0).
pub fn r611do_459eb0(slot: &mut u32, unregister: impl FnOnce(u32, u32) -> i32) -> Option<i32> {
    if *slot == 0 {
        return None;
    }
    *slot = 0;
    Some(unregister(R611DO_459E10, 0))
}

/// `sub_475B80` @ 0x00475B80: `found = sub_475A70()` (reads dword_68A228);
/// if non-zero, `*(u8 *)(found + 0x378) |= 8`; returns `found`.
pub fn r611do_475b80(found: u32, set_flag: impl FnOnce(u32)) -> u32 {
    if found != 0 {
        set_flag(found.wrapping_add(R611DO_475B80_OFFSET));
    }
    found
}

/// `sub_4974A0` @ 0x004974A0: `dword_5B82F4 = a1[0]; dword_5B82F8 = a1[1]`;
/// returns `a1[1]`.
pub fn r611do_4974a0(src: [u32; 2], dst: &mut [u32; 2]) -> u32 {
    dst[0] = src[0];
    dst[1] = src[1];
    dst[1]
}

/// `sub_4E8980` @ 0x004E8980: if `dword_81EB4C == dword_81EB48` return their
/// XOR (zero); otherwise return the low dword of the pair at
/// `dword_81EB60 + 8 * dword_81EB4C`.
pub fn r611do_4e8980(begin: u32, end: u32, pairs: &[[u32; 2]]) -> u32 {
    if begin == end {
        begin ^ end
    } else {
        pairs[begin as usize][0]
    }
}

/// `sub_4ECA90` @ 0x004ECA90: same shape as sub_439D20 for `dword_821C4C`.
pub fn r611do_4eca90(slot: &mut u32, release: impl FnOnce(u32, u32) -> i32) -> Option<i32> {
    let obj = *slot;
    if obj == 0 {
        return None;
    }
    let result = release(obj, 0);
    *slot = 0;
    Some(result)
}

/// `sub_4F72F0` @ 0x004F72F0: `sub_4F7240()`; if `dword_5CEA5C != 0`
/// `sub_421720()`; `sub_511720()`; return `sub_504B00()`.
pub fn r611do_4f72f0(
    flag: bool,
    first: impl FnOnce(),
    conditional: impl FnOnce(),
    third: impl FnOnce(),
    last: impl FnOnce() -> i32,
) -> i32 {
    first();
    if flag {
        conditional();
    }
    third();
    last()
}

/// `sub_503F30` @ 0x00503F30: if `arg != 0`, call `sub_545B30(arg, 0)` and
/// return its EAX; otherwise return `arg` (zero) without a call.
pub fn r611do_503f30(arg: u32, release: impl FnOnce(u32, u32) -> u32) -> u32 {
    if arg != 0 {
        release(arg, 0)
    } else {
        arg
    }
}

/// `sub_5192D0` @ 0x005192D0: same shape as sub_503F30.
pub fn r611do_5192d0(arg: u32, release: impl FnOnce(u32, u32) -> u32) -> u32 {
    if arg != 0 {
        release(arg, 0)
    } else {
        arg
    }
}

/// `sub_5223C0` @ 0x005223C0: same shape as sub_439D20 for `dword_867504`.
pub fn r611do_5223c0(slot: &mut u32, release: impl FnOnce(u32, u32) -> i32) -> Option<i32> {
    let obj = *slot;
    if obj == 0 {
        return None;
    }
    let result = release(obj, 0);
    *slot = 0;
    Some(result)
}

/// `sub_525180` @ 0x00525180: if `dword_87EE68 != 0`, call
/// `sub_54B010(dword_87EE64, a2, 0)` (EAX = [0x87EE64], EDX = a2, ECX = 0)
/// and clear the flag.  sub_54B010 restores ECX on both exits, so the store
/// after the call writes 0.
pub fn r611do_525180(
    flag: &mut u32,
    value: u32,
    a2: u32,
    callee: impl FnOnce(u32, u32, u32) -> i32,
) -> Option<i32> {
    if *flag == 0 {
        return None;
    }
    let result = callee(value, a2, 0);
    *flag = 0;
    Some(result)
}

/// `sub_54D790` @ 0x0054D790: saves `dword_5C39B0`, stores the stack argument
/// `a5` there, calls `sub_54D640(a1, a2, a3, a4)`, restores the saved value
/// and returns the callee's EAX.  The `ret 4` pops `a5`.
pub fn r611do_54d790(
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    global: &mut u32,
    callee: impl FnOnce(u32, u32, u32, u32, &mut u32) -> i32,
) -> i32 {
    let saved = *global;
    *global = a5;
    let result = callee(a1, a2, a3, a4, global);
    *global = saved;
    result
}

/// `sub_55FE30` @ 0x0055FE30: fills `a2 * a2 * a2` dwords at `a1` with -1
/// while the 32-bit product is positive; returns the remaining counter.
pub fn r611do_55fe30(out: &mut [u32], n: i32) -> i32 {
    let mut remaining = n.wrapping_mul(n).wrapping_mul(n);
    let mut i = 0usize;
    while remaining > 0 {
        remaining -= 1;
        out[i] = u32::MAX;
        i += 1;
    }
    remaining
}

/// `sub_565D9D` @ 0x00565D9D: CPUID with leaf `a2` (EAX), then stores
/// `(EAX, EBX, EDX, ECX)` into `a1[0..4]`; returns the CPUID EAX.
pub fn r611do_565d9d(leaf: u32, cpuid: impl FnOnce(u32) -> [u32; 4], out: &mut [u32; 4]) -> u32 {
    let regs = cpuid(leaf);
    *out = regs;
    regs[0]
}

/// `sub_576540` @ 0x00576540: snapshot the u16 at `a1 + 2`, call
/// `sub_576510(a1, a2)` and return whether that u16 is unchanged.
pub fn r611do_576540(mem: &mut [u8], a2: u32, callee: impl FnOnce(&mut [u8], u32)) -> bool {
    let before = u16::from_le_bytes([mem[2], mem[3]]);
    callee(mem, a2);
    before == u16::from_le_bytes([mem[2], mem[3]])
}

/// `sub_576C50` @ 0x00576C50: same as sub_576540 at offset 4 with
/// `sub_576C20`.
pub fn r611do_576c50(mem: &mut [u8], a2: u32, callee: impl FnOnce(&mut [u8], u32)) -> bool {
    let before = u16::from_le_bytes([mem[4], mem[5]]);
    callee(mem, a2);
    before == u16::from_le_bytes([mem[4], mem[5]])
}

/// `sub_404650` @ 0x00404650: `r = sub_404360(a1, a2)`; if `r != 0` set
/// bit 3 of `*(u8 *)(a1 + 0x5A9)` and return `a1`; otherwise return `r`.
pub fn r611do_404650(a1: u32, a2: u32, callee: impl FnOnce(u32, u32) -> u32, flag: &mut u8) -> u32 {
    let result = callee(a1, a2);
    if result != 0 {
        *flag |= 8;
        a1
    } else {
        result
    }
}

/// `sub_473770` @ 0x00473770: if `*(u32 *)(a1 + 4) != 0`, call
/// `sub_545B30(*(u32 *)(a1 + 4), a2)`; always returns 0.
pub fn r611do_473770(a1: u32, a2: u32, field: u32, release: impl FnOnce(u32, u32)) -> u32 {
    let _ = a1;
    if field != 0 {
        release(field, a2);
    }
    0
}

/// `sub_4C3080` @ 0x004C3080: forwards to `sub_4C2CC0` with
/// EAX = 2, EDX = a1, EBX = 7 and returns its EAX.
pub fn r611do_4c3080(a1: u32, callee: impl FnOnce(u32, u32, u32) -> i32) -> i32 {
    callee(2, a1, 7)
}

/// `sub_5115F0` @ 0x005115F0: `sub_534020()`; EDX = 0; `sub_4F7340()`;
/// `dword_828FDC = 0` (EDX is preserved by 4F7340's callees); `sub_4F7340()`;
/// return `sub_510A00()`.
pub fn r611do_5115f0(
    slot: &mut u32,
    c1: impl FnOnce(),
    c2: impl FnOnce(),
    c3: impl FnOnce(),
    c4: impl FnOnce() -> i32,
) -> i32 {
    c1();
    c2();
    *slot = 0;
    c3();
    c4()
}

/// `sub_518800` @ 0x00518800: calls
/// `sub_50FF60(*(u32 *)(a1 + 4), *(i32 *)(a1 + 6) >> 16, a2)` (EAX, EDX, ECX)
/// and returns its EAX.  The shift is arithmetic.
pub fn r611do_518800(
    lo: u32,
    field_at_6: i32,
    a2: u32,
    callee: impl FnOnce(u32, i32, u32) -> i32,
) -> i32 {
    callee(lo, field_at_6 >> 16, a2)
}

/// `sub_533FF0` @ 0x00533FF0: `byte_8AA350 = 0`; `sub_4F7340()`;
/// `sub_533A80()`; return `sub_4F7340()`.  The trailing compare of
/// `dword_82581C` does not change EAX.
pub fn r611do_533ff0(
    flag: &mut u8,
    c1: impl FnOnce(),
    c2: impl FnOnce(),
    c3: impl FnOnce() -> i32,
) -> i32 {
    *flag = 0;
    c1();
    c2();
    c3()
}

/// `sub_53AFD0` @ 0x0053AFD0: if `dword_729284 == 0`,
/// `sub_53B0C0(a1)` then return `sub_53B040()`; otherwise return `a1`.
pub fn r611do_53afd0(a1: u32, flag: u32, c1: impl FnOnce(u32), c2: impl FnOnce() -> u32) -> u32 {
    if flag == 0 {
        c1(a1);
        c2()
    } else {
        a1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r611do_code_bytes_and_call_targets_match_dump() {
        assert_eq!(R611DO_EAS.len(), 28);
        assert_eq!(R611DO_SIZES.len(), 28);
        assert_eq!(R611DO_CODE.len(), 28);
        assert_eq!(R611DO_CALLS.len(), 28);
        for i in 0..28 {
            assert_eq!(
                R611DO_CODE[i].len(),
                R611DO_SIZES[i] as usize,
                "EA {:#x}",
                R611DO_EAS[i]
            );
        }
        for i in 0..28 {
            for &(site, target) in R611DO_CALLS[i] {
                assert_eq!(
                    r611do_call_target(R611DO_CODE[i], R611DO_EAS[i], site),
                    Some(target),
                    "call site {site:#x}"
                );
            }
        }
        // cpuid is at 0x565DA8 (body index 11) and is the only 0F A2 pair.
        assert_eq!(&R611DO_CODE[18][11..13], &[0x0F, 0xA2]);
        // sub_55FE30 computes n^3 with two imul eax, edx instructions.
        assert_eq!(
            &R611DO_CODE[17][5..11],
            &[0x0F, 0xAF, 0xC2, 0x0F, 0xAF, 0xC2]
        );
        // sub_54D790 ends with `ret 4` (the a5 stack argument).
        assert_eq!(&R611DO_CODE[16][31..34], &[0xC2, 0x04, 0x00]);
        assert_eq!(
            R611DO_CODE_SHA256[0],
            "ee787ffc6969336315dfcecced501f0c5cd83a63c6fd95fb93ab0b3b5403b562"
        );
    }

    #[test]
    fn r611do_5217f0_max_byte_signed() {
        assert_eq!(R611DO_857500, [0; 7]);
        assert_eq!(r611do_5217f0(0, 0x20), (0x20, 0x20));
        assert_eq!(r611do_5217f0(0x30, 0x20), (0x30, 0x30));
        assert_eq!(r611do_5217f0(0x10, -1), (0x10, 0x10));
        assert_eq!(r611do_5217f0(0, 0x100), (0x100, 0x00));
    }

    #[test]
    fn r611do_549c80_adds_layout_term_for_a1_plus_one() {
        assert_eq!(
            R611DO_CALLS[1],
            &[(0x00549C85, 0x00549C60), (0x00549C96, 0x0052D420)]
        );
        let got = r611do_549c80(
            5,
            |this| {
                assert_eq!(this, 5);
                0x100
            },
            |a1, a2, a3| {
                assert_eq!((a1, a2, a3), (6, 1, 1));
                (12 * a2 + 296 * a1 + 368 + 16 * a3) as i32
            },
        );
        assert_eq!(got, 0x100 + 12 + 296 * 6 + 368 + 16);
    }

    #[test]
    fn r611do_4194b0_clears_0x48_byte_block_and_5cca3c() {
        assert_eq!(R611DO_5CCE2C_DW0[0], 0x665E90);
        assert_eq!(R611DO_5CCA3C, [0; 7]);
        assert_eq!(R611DO_4194B0_BYTES, 0x48);
        let mut block = [0xAAu8; 0x48];
        let mut flag = 0x1234u32;
        r611do_4194b0(&mut block, &mut flag);
        assert!(block.iter().all(|&b| b == 0));
        assert_eq!(flag, 0);
    }

    #[test]
    fn r611do_439d20_releases_dumped_65a9cc_then_clears() {
        assert_eq!(R611DO_65A9CC[5], 0);
        for (i, &v) in R611DO_65A9CC.iter().enumerate() {
            let mut slot = v;
            let got = r611do_439d20(&mut slot, |obj, ecx| {
                assert_eq!((obj, ecx), (v, 0));
                1
            });
            assert_eq!(got, if v != 0 { Some(1) } else { None }, "dump {i}");
            assert_eq!(slot, 0);
        }
    }

    #[test]
    fn r611do_4515c0_forwards_eax5_edx_a1_ecx_a3_ebx_a2() {
        assert_eq!(R611DO_CALLS[4], &[(0x004515D8, 0x00451570)]);
        let mut seen = (0u32, 0u32, 0u32, 0u32);
        let got = r611do_4515c0(0xA1, 0xA2, 0xA3, |eax, edx, ecx, ebx| {
            seen = (eax, edx, ecx, ebx);
            0x77
        });
        assert_eq!(seen, (5, 0xA1, 0xA3, 0xA2));
        assert_eq!(got, 0x77);
    }

    #[test]
    fn r611do_451770_forwards_eax5_edx_a1_ecx_a3_ebx_a2() {
        assert_eq!(R611DO_CALLS[5], &[(0x00451788, 0x004516E0)]);
        let mut seen = (0u32, 0u32, 0u32, 0u32);
        let got = r611do_451770(0xA1, 0xA2, 0xA3, |eax, edx, ecx, ebx| {
            seen = (eax, edx, ecx, ebx);
            0x77
        });
        assert_eq!(seen, (5, 0xA1, 0xA3, 0xA2));
        assert_eq!(got, 0x77);
    }

    #[test]
    fn r611do_459eb0_unregisters_459e10_only_when_6813b8_set() {
        assert_eq!(R611DO_6813B8, [1, 1, 1, 1, 1, 0, 1]);
        let mut slot = R611DO_6813B8[0];
        let got = r611do_459eb0(&mut slot, |eax, ecx| {
            assert_eq!((eax, ecx), (R611DO_459E10, 0));
            4
        });
        assert_eq!(got, Some(4));
        assert_eq!(slot, 0);
        let mut slot = R611DO_6813B8[5];
        assert_eq!(
            r611do_459eb0(&mut slot, |_, _| panic!("must not run")),
            None
        );
        assert_eq!(slot, 0);
    }

    #[test]
    fn r611do_475b80_sets_bit3_at_plus_0x378_when_found() {
        assert_eq!(R611DO_475B80_OFFSET, 888);
        let found = R611DO_68A228[0];
        let mut addr = 0u32;
        assert_eq!(r611do_475b80(found, |a| addr = a), found);
        assert_eq!(addr, found.wrapping_add(0x378));
        let mut called = false;
        assert_eq!(r611do_475b80(0, |_| called = true), 0);
        assert!(!called);
    }

    #[test]
    fn r611do_4974a0_copies_two_dwords_to_5b82f4_and_5b82f8() {
        assert_eq!(R611DO_5B82F4, [u32::MAX; 7]);
        assert_eq!(R611DO_5B82F8, [u32::MAX; 7]);
        let mut dst = [R611DO_5B82F4[0], R611DO_5B82F8[0]];
        assert_eq!(
            r611do_4974a0([0x1111_2222, 0x3333_4444], &mut dst),
            0x3333_4444
        );
        assert_eq!(dst, [0x1111_2222, 0x3333_4444]);
    }

    #[test]
    fn r611do_4e8980_xors_equal_indices_else_reads_pair_low() {
        assert_eq!(R611DO_81EB48, [0; 7]);
        assert_eq!(R611DO_81EB4C, [0; 7]);
        assert_eq!(R611DO_81EB60_PAIR0, [[0, 0]; 7]);
        assert_eq!(r611do_4e8980(R611DO_81EB4C[0], R611DO_81EB48[0], &[]), 0);
        let pairs = [[0x10, 0x11], [0x20, 0x21]];
        assert_eq!(r611do_4e8980(1, 0, &pairs), 0x20);
        assert_eq!(r611do_4e8980(1, 1, &pairs), 0);
        assert_eq!(r611do_4e8980(0x10, 0x10, &[]), 0);
    }

    #[test]
    fn r611do_4eca90_releases_dumped_821c4c_then_clears() {
        assert_eq!(R611DO_821C4C, [0; 7]);
        let mut slot = 0u32;
        assert_eq!(
            r611do_4eca90(&mut slot, |_, _| panic!("must not run")),
            None
        );
        assert_eq!(slot, 0);
        let mut slot = 0x0055_6677;
        let got = r611do_4eca90(&mut slot, |obj, ecx| {
            assert_eq!((obj, ecx), (0x0055_6677, 0));
            1
        });
        assert_eq!(got, Some(1));
        assert_eq!(slot, 0);
    }

    #[test]
    fn r611do_4f72f0_runs_421720_only_when_5cea5c_nonzero() {
        use std::cell::RefCell;
        assert_eq!(R611DO_5CEA5C, [0; 7]);
        assert_eq!(
            R611DO_CALLS[11],
            &[
                (0x004F72F3, 0x004F7240),
                (0x004F7301, 0x00421720),
                (0x004F7306, 0x00511720),
                (0x004F730B, 0x00504B00)
            ]
        );
        for flag in [false, true] {
            let log = RefCell::new(Vec::new());
            let got = r611do_4f72f0(
                flag,
                || log.borrow_mut().push(1),
                || log.borrow_mut().push(2),
                || log.borrow_mut().push(3),
                || {
                    log.borrow_mut().push(4);
                    0x77
                },
            );
            assert_eq!(got, 0x77);
            let want = if flag {
                vec![1, 2, 3, 4]
            } else {
                vec![1, 3, 4]
            };
            assert_eq!(*log.borrow(), want);
        }
    }

    #[test]
    fn r611do_503f30_releases_nonzero_arg_and_returns_callee_eax() {
        assert_eq!(R611DO_CALLS[12], &[(0x00503F45, 0x00545B30)]);
        let got = r611do_503f30(0x1234, |obj, ecx| {
            assert_eq!((obj, ecx), (0x1234, 0));
            1
        });
        assert_eq!(got, 1);
        assert_eq!(r611do_503f30(0, |_, _| panic!("must not run")), 0);
    }

    #[test]
    fn r611do_5192d0_releases_nonzero_arg_and_returns_callee_eax() {
        assert_eq!(R611DO_CALLS[13], &[(0x005192E5, 0x00545B30)]);
        let got = r611do_5192d0(0x1234, |obj, ecx| {
            assert_eq!((obj, ecx), (0x1234, 0));
            1
        });
        assert_eq!(got, 1);
        assert_eq!(r611do_5192d0(0, |_, _| panic!("must not run")), 0);
    }

    #[test]
    fn r611do_5223c0_releases_dumped_867504_then_clears() {
        assert_eq!(R611DO_CALLS[14], &[(0x005223D3, 0x00545B30)]);
        assert_eq!(
            R611DO_867504,
            [
                0x0618_2F78,
                0x037F_AF18,
                0x038A_B2A8,
                0x0381_2F78,
                0x037F_99E0,
                0,
                0x0377_AF18
            ]
        );
        for (i, &v) in R611DO_867504.iter().enumerate() {
            let mut slot = v;
            let got = r611do_5223c0(&mut slot, |obj, ecx| {
                assert_eq!((obj, ecx), (v, 0));
                1
            });
            assert_eq!(got, if v != 0 { Some(1) } else { None }, "dump {i}");
            assert_eq!(slot, 0);
        }
    }

    #[test]
    fn r611do_525180_releases_dumped_87ee64_when_flag_set() {
        assert_eq!(R611DO_87EE68, [0; 7]);
        assert_eq!(R611DO_87EE64, [0; 7]);
        let mut flag = 1;
        let got = r611do_525180(&mut flag, 0x0087_EE64, 0x77, |value, a2, ecx| {
            assert_eq!((value, a2, ecx), (0x0087_EE64, 0x77, 0));
            0x55
        });
        assert_eq!(got, Some(0x55));
        assert_eq!(flag, 0);
        let mut flag = 0;
        assert_eq!(
            r611do_525180(&mut flag, 0, 0, |_, _, _| panic!("must not run")),
            None
        );
        assert_eq!(flag, 0);
    }

    #[test]
    fn r611do_54d790_swaps_5c39b0_around_callee() {
        assert_eq!(R611DO_5C39B0, [1; 7]);
        let mut global = R611DO_5C39B0[0];
        let got = r611do_54d790(1, 2, 3, 4, 0x22, &mut global, |a1, a2, a3, a4, g| {
            assert_eq!((a1, a2, a3, a4), (1, 2, 3, 4));
            assert_eq!(*g, 0x22);
            0x99
        });
        assert_eq!(got, 0x99);
        assert_eq!(global, 1);
    }

    #[test]
    fn r611do_55fe30_fills_n_cubed_dwords_with_minus_one() {
        let mut out = [0xAAu32; 8];
        assert_eq!(r611do_55fe30(&mut out, 2), 0);
        assert_eq!(out, [u32::MAX; 8]);
        let mut out = [0xAAu32; 8];
        assert_eq!(r611do_55fe30(&mut out, 1), 0);
        assert_eq!(out[0], u32::MAX);
        assert_eq!(out[1], 0xAA);
        let mut out = [0xAAu32; 1];
        assert_eq!(r611do_55fe30(&mut out, -2), -8);
        assert_eq!(out, [0xAA]);
        assert_eq!(r611do_55fe30(&mut out, 0), 0);
        assert_eq!(r611do_55fe30(&mut out, 0x10000), 0);
        assert_eq!(out, [0xAA]);
    }

    #[test]
    fn r611do_565d9d_stores_cpuid_leaf_result() {
        let mut out = [0u32; 4];
        let eax = r611do_565d9d(
            0x8000_0001,
            |leaf| {
                assert_eq!(leaf, 0x8000_0001);
                [0x11, 0x22, 0x33, 0x44]
            },
            &mut out,
        );
        assert_eq!(eax, 0x11);
        assert_eq!(out, [0x11, 0x22, 0x33, 0x44]);
    }

    #[test]
    fn r611do_576540_compares_word_at_plus_2_before_after_call() {
        assert_eq!(R611DO_CALLS[19], &[(0x0057654A, 0x00576510)]);
        let mut mem = [0u8, 0, 0x34, 0x12, 0, 0, 0, 0];
        assert!(r611do_576540(&mut mem, 0x77, |_, a2| {
            assert_eq!(a2, 0x77)
        }));
        let mut mem = [0u8, 0, 0x34, 0x12, 0, 0, 0, 0];
        assert!(!r611do_576540(&mut mem, 0x77, |m, _| m[2] = 0x35));
        let mut mem = [0u8, 0, 0x34, 0x12, 0, 0, 0, 0];
        assert!(!r611do_576540(&mut mem, 0x77, |m, _| m[3] = 0x13));
    }

    #[test]
    fn r611do_576c50_compares_word_at_plus_4_before_after_call() {
        assert_eq!(R611DO_CALLS[20], &[(0x00576C5A, 0x00576C20)]);
        let mut mem = [0u8, 0, 0, 0, 0x34, 0x12, 0, 0];
        assert!(r611do_576c50(&mut mem, 0x77, |_, a2| {
            assert_eq!(a2, 0x77)
        }));
        let mut mem = [0u8, 0, 0, 0, 0x34, 0x12, 0, 0];
        assert!(!r611do_576c50(&mut mem, 0x77, |m, _| m[4] = 0x35));
        let mut mem = [0u8, 0, 0, 0, 0x34, 0x12, 0, 0];
        assert!(!r611do_576c50(&mut mem, 0x77, |m, _| m[5] = 0x13));
    }

    #[test]
    fn r611do_404650_sets_bit3_at_plus_5a9_on_success() {
        assert_eq!(R611DO_404650_OFFSET, 1449);
        assert_eq!(R611DO_CALLS[21], &[(0x0040465C, 0x00404360)]);
        let mut flag = 0x40u8;
        let got = r611do_404650(
            0x1234_5678,
            0x9ABC,
            |a1, a2| {
                assert_eq!((a1, a2), (0x1234_5678, 0x9ABC));
                1
            },
            &mut flag,
        );
        assert_eq!(got, 0x1234_5678);
        assert_eq!(flag, 0x48);
        let mut flag = 0x40u8;
        let got = r611do_404650(0x1234_5678, 0, |_, _| 0, &mut flag);
        assert_eq!(got, 0);
        assert_eq!(flag, 0x40);
    }

    #[test]
    fn r611do_473770_releases_field_at_plus_4_and_returns_zero() {
        assert_eq!(R611DO_CALLS[22], &[(0x00473788, 0x00545B30)]);
        let mut hits = 0u32;
        let got = r611do_473770(0x1000, 0x77, 0x2000, |field, ecx| {
            assert_eq!((field, ecx), (0x2000, 0x77));
            hits += 1;
        });
        assert_eq!(got, 0);
        assert_eq!(hits, 1);
        let got = r611do_473770(0x1000, 0x77, 0, |_, _| panic!("must not run"));
        assert_eq!(got, 0);
    }

    #[test]
    fn r611do_4c3080_forwards_2_a1_7_to_4c2cc0() {
        assert_eq!(R611DO_CALLS[23], &[(0x004C3098, 0x004C2CC0)]);
        let got = r611do_4c3080(0x1234_5678, |eax, edx, ebx| {
            assert_eq!((eax, edx, ebx), (2, 0x1234_5678, 7));
            0x55
        });
        assert_eq!(got, 0x55);
    }

    #[test]
    fn r611do_5115f0_calls_in_order_then_clears_828fdc() {
        use std::cell::RefCell;
        assert_eq!(R611DO_828FDC, [0, 0, 0, 0, 0, 0, 1]);
        assert_eq!(
            R611DO_CALLS[24],
            &[
                (0x005115F4, 0x00534020),
                (0x005115FB, 0x004F7340),
                (0x00511606, 0x004F7340),
                (0x0051160B, 0x00510A00)
            ]
        );
        let log = RefCell::new(Vec::new());
        let mut slot = R611DO_828FDC[6];
        let got = r611do_5115f0(
            &mut slot,
            || log.borrow_mut().push(1),
            || log.borrow_mut().push(2),
            || log.borrow_mut().push(3),
            || {
                log.borrow_mut().push(4);
                0x77
            },
        );
        assert_eq!(got, 0x77);
        assert_eq!(*log.borrow(), vec![1, 2, 3, 4]);
        assert_eq!(slot, 0);
    }

    #[test]
    fn r611do_518800_sign_extends_high_word_and_forwards() {
        assert_eq!(R611DO_CALLS[25], &[(0x00518819, 0x0050FF60)]);
        let got = r611do_518800(0x1111, 0x0001_2345, 0x77, |lo, hi, a2| {
            assert_eq!((lo, hi, a2), (0x1111, 1, 0x77));
            0x55
        });
        assert_eq!(got, 0x55);
        let got = r611do_518800(0x1111, 0xFFFF_8000u32 as i32, 0, |_, hi, _| {
            assert_eq!(hi, -1);
            0
        });
        assert_eq!(got, 0);
    }

    #[test]
    fn r611do_533ff0_clears_8aa350_and_calls_in_order() {
        use std::cell::RefCell;
        assert_eq!(R611DO_8AA350[0], 0x71);
        assert_eq!(R611DO_82581C, [0; 7]);
        let log = RefCell::new(Vec::new());
        let mut flag = R611DO_8AA350[0];
        let got = r611do_533ff0(
            &mut flag,
            || log.borrow_mut().push(1),
            || log.borrow_mut().push(2),
            || {
                log.borrow_mut().push(3);
                1
            },
        );
        assert_eq!(got, 1);
        assert_eq!(flag, 0);
        assert_eq!(*log.borrow(), vec![1, 2, 3]);
    }

    #[test]
    fn r611do_53afd0_calls_only_when_729284_is_zero() {
        assert_eq!(R611DO_729284, [1, 1, 1, 1, 1, 0, 1]);
        let mut hits = 0u32;
        let got = r611do_53afd0(
            0x1234,
            R611DO_729284[0],
            |a1| {
                assert_eq!(a1, 0x1234);
                hits += 1;
            },
            || panic!("must not run"),
        );
        assert_eq!((got, hits), (0x1234, 0));
        let got = r611do_53afd0(
            0x1234,
            R611DO_729284[5],
            |a1| {
                assert_eq!(a1, 0x1234);
                hits += 1;
            },
            || 0x77,
        );
        assert_eq!((got, hits), (0x77, 1));
    }
}
