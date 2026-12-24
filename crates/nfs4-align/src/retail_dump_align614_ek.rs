//! Round 614 Batch EK -- dump-numeric alignment of 28 tiny functions (37..41 B).
//!
//! Evidence: code bytes, direct `call rel32` targets, IAT pointer slots and data
//! globals come from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! Every body is byte-identical in 7/7 dumps. No image or perceptual metric is used.
//! IAT slot 0x0058F7B4 = KERNEL32 GetSystemMetrics (`re/ida/out/imports.json`,
//! ea 5830580).  All 28 EAs have zero direct callers in the ledger (indirect /
//! dead code); the dumped code bodies and data globals are still the acceptance
//! evidence.

#![allow(dead_code)]

/// Dump order used by every `R614EK_*` per-dump array.
pub const R614EK_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R614EK_EAS: [u32; 28] = [
    0x00464820, 0x00466700, 0x0046C7F0, 0x0048B650, 0x00497930, 0x00505F10, 0x00571B00, 0x005878D4,
    0x00462600, 0x004875A0, 0x0055FF00, 0x0055FF30, 0x00566170, 0x00551CE0, 0x0055B070, 0x00442100,
    0x00464450, 0x00497960, 0x00497990, 0x00497C60, 0x004D0080, 0x0054F2D0, 0x0045EE00, 0x0046F910,
    0x0049BFE0, 0x004FD550, 0x0053C560, 0x0053C600,
];

pub const R614EK_SIZES: [u16; 28] = [
    37, 37, 37, 37, 37, 37, 37, 37, 38, 38, 38, 38, 38, 39, 39, 40, 40, 40, 40, 40, 40, 40, 41, 41,
    41, 41, 41, 41,
];

pub const R614EK_CODE_SHA256: [&str; 28] = [
    "0998988c7fed18fe4ae1bf5acf62ff7caa66ba632f782c3528ae3f332c83e61d",
    "c4a4f6d3343d889f41c4fd18211ad9716d59e08f68155d7aa18323dcf92dd082",
    "c4b9cda6841bac8b20fe534f6574506768d7848997b0c687990c71f07eb33b52",
    "5a7351bfd49cd7b7a8d128952e7affa7c8fc4d6b132eb828ddaf1df2de412e38",
    "cb1a3a08fc45440eb2ec7be3aceac90a3e9d9cc92dcc242b4d4e08df614d549a",
    "ffdaff7872f5519da385bea7c3c8b4cc284b9df9c2e2133dc836754e01e29152",
    "182065942dcc0d52ff31679a714743cd3d1d14648410ed40221b93d0d48afe21",
    "1419ef13ff1a2469f5cb4247ac5f9e8cd179c9121f672d1f2a0bf32011ff5cd6",
    "27bf92c00c86dec0858ec1af1457928a6977afa6a4cbb73ce3ef0165bd396666",
    "ed609bfc210cfb39395cb11a1c013bfaccb1a5b6b6367328ea6ef5fb4754c937",
    "1ea018029bdd86542444e034485ab0a2aa7d26edab230e4833bebfb753458c7d",
    "a8cb592468069133558590eb829d85fa5cd7629fbc60545afcff89499c0e19a8",
    "a1a9f48a58b3246d3c6f74fa80b1776eb3522098969c80eb41345cfd3b3c5db4",
    "1f2cb5a546de024194ba41b03329f3aea9ae0e3fb0d1e7cf3443ce7d1b7e6162",
    "1fe7d814e2bd493925c6a9294ec6dff8ce0d0a172c07b3690e42053635c0890e",
    "c8ce088292c3c2d485db007265d58f3badbb059ea4941a6f8a21cae11d649004",
    "71ce567313336dce147b0b1bfdc996bd299528718af132a2877ec354478c5d21",
    "85dbc0b5fe6b0b33f91e207cd7d72a6a2b331327032fe8196d5eba2d4630d8aa",
    "249827acf37ae4ed7ffb1d430bcc18968f3c790b0b17a6eecbfb96e83ea973e8",
    "ff943c85b78964ab3d1423f78cae16309ca444e916bda30efd550946ff630dc7",
    "e87a28cc8d8b4f97486c8775d245da8206d2eb3ab7d61f07f7f54370111a9895",
    "5b34eecb2969e5a2d254087245f886fdab177248ab44414fdff815cb52fc0863",
    "e6f6073f139256b735420e2e40095da8d85125bc62d9d058c7061963a06983ed",
    "6043f50319a69d6df8c7f7d2082c5ece5531d83dbbe92a440ea1e8f4adc833ce",
    "3f8701dfd1de5893a279999821963e51644f1f0b5be5be6012101d0c313b0033",
    "8b7dd7fb52138644f5724c7c2f43d06019ec1d9201ec624fa49bee287cb2abc9",
    "f667d067165df390a656b1f283bc6e47e9ce52564ce3faed0a5d38a26fe14c62",
    "e5db8a3c72d76755d17088980745fc4bbd75548efbdd21e2f2d2d098573c82ad",
];

pub const R614EK_CODE_FNV64: [u64; 28] = [
    0x2524E7B75335490C,
    0x8D0648A05B1F55FC,
    0xA8DA5C7C109799E3,
    0xC280664132D7355A,
    0xF31AA2508F21CA65,
    0x8701E49B127A89EC,
    0x15828E9E1954DBF5,
    0xAC1B64485A84E183,
    0x9C94A69ED982CEC7,
    0x59534D77D38AEAE1,
    0xA848E8B300504B50,
    0x06936466E1C6F673,
    0x92876FE3481DD3FB,
    0xD043AF39393A5F58,
    0x5B9977D0D04BAB7F,
    0x70F7DCD7225CD711,
    0xDF6C074D911F89BD,
    0x7651CEF1E1793B04,
    0xBCB1E75524938146,
    0xF370F9858EB3022C,
    0x364E714A774143B4,
    0x9FAC1EFF82994933,
    0x6A0ACC5F403C2D63,
    0xC9DE2C0A54CD33F3,
    0xFEF7DD4530CF7655,
    0x515273DFB80058C9,
    0x83DF99314949202E,
    0xE5DBB66FF46CC08B,
];

/// Dumped body per EA (7/7 identical).
pub const R614EK_CODE: [&[u8]; 28] = [
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xC7, 0x40, 0x2C,
        0xA8, 0x25, 0x5B, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45,
        0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xC7, 0x40, 0x2C,
        0x74, 0x29, 0x5B, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45,
        0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x50,
        0x0C, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x08, 0xE8, 0x65, 0xC9, 0xFF, 0xFF, 0x8B, 0x45, 0xFC,
        0x8B, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xC7, 0x40, 0x2C,
        0x2C, 0x7B, 0x5B, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45,
        0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xC0, 0xE8, 0xD0, 0xEF, 0xFE,
        0xFF, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0xB8, 0x02,
        0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x50,
        0x74, 0xC1, 0xFA, 0x10, 0x8B, 0x45, 0xFC, 0xE8, 0x95, 0xB8, 0xF8, 0xFF, 0xE8, 0x00, 0xF6,
        0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x8B, 0x48, 0x1C, 0x85, 0xC9, 0x75, 0x04, 0x31, 0xC0, 0x59, 0xC3, 0x57, 0x56, 0x89,
        0xCE, 0xB9, 0x0D, 0x00, 0x00, 0x00, 0x8D, 0x7E, 0x54, 0x89, 0xD6, 0xB8, 0x01, 0x00, 0x00,
        0x00, 0xF3, 0xA5, 0x5E, 0x5F, 0x59, 0xC3,
    ],
    &[
        0xC7, 0x00, 0x01, 0x00, 0x00, 0x00, 0xC7, 0x40, 0x04, 0x00, 0x00, 0x00, 0x00, 0xD1, 0xFA,
        0xC7, 0x40, 0x08, 0x00, 0x00, 0x00, 0x00, 0x89, 0x50, 0x0C, 0xB8, 0x10, 0x00, 0x00, 0x00,
        0xC7, 0x03, 0xE0, 0x77, 0x58, 0x00, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0xA1, 0xE0, 0x4C, 0x7C, 0x00,
        0x05, 0xB1, 0x09, 0x00, 0x00, 0xE8, 0x67, 0xDA, 0x0C, 0x00, 0x8B, 0x55, 0xFC, 0x89, 0x42,
        0x58, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x80, 0x48, 0x08,
        0x80, 0x83, 0x3D, 0x10, 0x3C, 0x7C, 0x00, 0x01, 0x75, 0x07, 0x8B, 0x45, 0xFC, 0x80, 0x60,
        0x08, 0x7F, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x52, 0x81, 0xEC, 0x00, 0x04, 0x00, 0x00, 0x89, 0xE3, 0x89, 0xC2, 0xB8, 0x00, 0x01,
        0x00, 0x00, 0xE8, 0xCA, 0x7A, 0x01, 0x00, 0x89, 0xE0, 0xE8, 0x63, 0xFF, 0xFF, 0xFF, 0x81,
        0xC4, 0x00, 0x04, 0x00, 0x00, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x81, 0xEC, 0x00, 0x04, 0x00, 0x00, 0x89, 0xE3, 0x89, 0xC2, 0xB8, 0x00, 0x01,
        0x00, 0x00, 0xE8, 0x9A, 0x7B, 0x01, 0x00, 0x89, 0xE0, 0xE8, 0x33, 0xFF, 0xFF, 0xFF, 0x81,
        0xC4, 0x00, 0x04, 0x00, 0x00, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00, 0x75, 0x06, 0xB8, 0xF6, 0xFF, 0xFF, 0xFF, 0xC3,
        0x52, 0x8B, 0x04, 0x85, 0x30, 0x12, 0xA1, 0x00, 0x0F, 0xBF, 0x50, 0x08, 0x0F, 0xBF, 0x40,
        0x0E, 0x29, 0xC2, 0x8D, 0x42, 0xFF, 0x5A, 0xC3,
    ],
    &[
        0x51, 0x56, 0x8B, 0x08, 0x89, 0xCE, 0xC1, 0xEE, 0x18, 0x85, 0xF6, 0x75, 0x0C, 0x83, 0xC2,
        0x04, 0x83, 0xC0, 0x04, 0x4B, 0x75, 0xEC, 0x5E, 0x59, 0xC3, 0x89, 0x0A, 0x83, 0xC2, 0x04,
        0x83, 0xC0, 0x04, 0x4B, 0x75, 0xDE, 0x5E, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x89, 0xC3, 0x6A, 0x00, 0x2E, 0xFF, 0x15, 0xB4, 0xF7, 0x58, 0x00, 0x6A,
        0x01, 0x89, 0x03, 0x2E, 0xFF, 0x15, 0xB4, 0xF7, 0x58, 0x00, 0xC7, 0x43, 0x08, 0x00, 0x00,
        0x00, 0x00, 0x89, 0x43, 0x04, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xC7, 0x05, 0x08, 0x1A, 0x66, 0x00,
        0x02, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45,
        0xFC, 0xB8, 0x05, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xE8, 0xC2, 0x26, 0x01, 0x00, 0x8B,
        0x45, 0xF8, 0xE8, 0x9A, 0xFD, 0xFF, 0xFF, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45,
        0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8,
        0x9D, 0xEF, 0xFE, 0xFF, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45,
        0xFC, 0xB8, 0x02, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xB8, 0x03, 0x00, 0x00, 0x00, 0xE8,
        0x6D, 0xEF, 0xFE, 0xFF, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45,
        0xFC, 0xB8, 0x02, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xB8, 0x02, 0x00, 0x00, 0x00, 0xE8,
        0x9D, 0xEC, 0xFE, 0xFF, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45,
        0xFC, 0xB8, 0x02, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x8B, 0x1D, 0xB4, 0xB0, 0x7C, 0x00, 0x8D, 0x53, 0x01,
        0xB9, 0x03, 0x00, 0x00, 0x00, 0x89, 0xD0, 0xC1, 0xFA, 0x1F, 0xF7, 0xF9, 0x89, 0xD3, 0x89,
        0x15, 0xB4, 0xB0, 0x7C, 0x00, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x6A, 0x01, 0x2E, 0xFF, 0x15, 0xB4, 0xF7, 0x58, 0x00, 0x6A, 0x00, 0x89,
        0xC3, 0x2E, 0xFF, 0x15, 0xB4, 0xF7, 0x58, 0x00, 0x89, 0xD9, 0x31, 0xD2, 0x89, 0xC3, 0x31,
        0xC0, 0xE8, 0xCC, 0xFE, 0xFF, 0xFF, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x31, 0xD2, 0x30, 0xE4, 0x89,
        0x15, 0x3C, 0x4D, 0x7C, 0x00, 0x88, 0x25, 0x08, 0x18, 0x68, 0x00, 0x8B, 0x45, 0xFC, 0xE8,
        0x5E, 0xB4, 0x0D, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0x89, 0x45, 0xF8,
        0x8B, 0x45, 0xF8, 0xC7, 0x40, 0x74, 0x00, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xF4, 0x89, 0x45,
        0xFC, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x83, 0x3D, 0xF4, 0x4B, 0x7C, 0x00,
        0x03, 0x74, 0x11, 0xE8, 0x99, 0xE4, 0xFF, 0xFF, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC, 0x8B,
        0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x15, 0x64, 0x3B, 0x85,
        0x00, 0x3B, 0x15, 0x5C, 0x3B, 0x85, 0x00, 0x7F, 0x0C, 0x8B, 0x45, 0xF8, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x8B, 0x45, 0xF4,
        0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF0, 0x66, 0x8B, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC,
        0x8B, 0x55, 0xF8, 0x66, 0x89, 0x42, 0x2A, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x8B, 0x45, 0xF8,
        0x89, 0x45, 0xFC, 0x83, 0x7D, 0xF4, 0x00, 0x75, 0x0D, 0x8B, 0x55, 0xFC, 0xB8, 0xB0, 0xF1,
        0x8A, 0x00, 0xE8, 0x7B, 0x8C, 0xFA, 0xFF, 0x89, 0xEC, 0x5D, 0xC3,
    ],
];

/// Direct `call rel32` instructions as `(offset-in-body, target)`.
pub const R614EK_DIRECT_CALLS: [&[(u8, u32)]; 28] = [
    &[],
    &[],
    &[(22, 0x00469170)],
    &[],
    &[(11, 0x00486910)],
    &[(22, 0x004917C0), (27, 0x00505530)],
    &[],
    &[],
    &[(20, 0x00530080)],
    &[],
    &[(17, 0x005779E0), (24, 0x0055FE80)],
    &[(17, 0x00577AE0), (24, 0x0055FE80)],
    &[],
    &[],
    &[],
    &[],
    &[(9, 0x00476B20), (17, 0x00464200)],
    &[(14, 0x00486910)],
    &[(14, 0x00486910)],
    &[(14, 0x00486910)],
    &[],
    &[(31, 0x0054F1C0)],
    &[(29, 0x0053A280)],
    &[],
    &[(18, 0x0049A490)],
    &[],
    &[],
    &[(32, 0x004E52A0)],
];

// ---------------------------------------------------------------------------
// Dump-observed globals (7 values in R614EK_DUMPS order unless noted).
// ---------------------------------------------------------------------------

/// First three dwords at vtable 0x005B25A8 (identical 7/7 dumps).
pub const R614EK_VT_5B25A8: [u32; 3] = [0x0069D37C, 0x00593E5F, 0x005B3200];
/// First three dwords at vtable 0x005B2974 (identical 7/7 dumps).
pub const R614EK_VT_5B2974: [u32; 3] = [0x006BC754, 0x00593FC8, 0x005B3200];
/// First three dwords at vtable 0x005B7B2C (identical 7/7 dumps).
pub const R614EK_VT_5B7B2C: [u32; 3] = [0x00000000, 0x005966C8, 0x00000000];
/// `dword_7C4CE0` (0x007C4CE0).
pub const R614EK_G_7C4CE0: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
/// `dword_7C3C10` (0x007C3C10).
pub const R614EK_G_7C3C10: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// `byte_9EF370` (0x009EF370).
pub const R614EK_G_9EF370: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];
/// `dword_A11230` pointers (0x00A11230).
pub const R614EK_PTR_A11230: [u32; 7] = [
    0x0536EB20, 0x029DEB20, 0x02A8EB20, 0x029FEB20, 0x029DEB20, 0x029DEB20, 0x0295EB20,
];
/// `*(i16 *)(dword_A11230[0] + 8)` per dump.
pub const R614EK_A11230_I16_8: [i16; 7] = [300, 300, 300, 300, 300, 300, 300];
/// `*(i16 *)(dword_A11230[0] + 14)` per dump.
pub const R614EK_A11230_I16_14: [i16; 7] = [120, 120, 120, 121, 121, 118, 119];
/// IAT slot 0x0058F7B4 = KERNEL32 GetSystemMetrics.
pub const R614EK_IAT_58F7B4: [u32; 7] = [
    0x76425710, 0x76425710, 0x76425710, 0x76425710, 0x76425710, 0x77665710, 0x77665710,
];
/// `dword_661A08` (0x00661A08).
pub const R614EK_G_661A08: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// `dword_7CB0B4` (0x007CB0B4).
pub const R614EK_G_7CB0B4: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// `dword_7C4D3C` (0x007C4D3C).
pub const R614EK_G_7C4D3C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// `dword_7C4BF4` (0x007C4BF4).
pub const R614EK_G_7C4BF4: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// `dword_853B64` (0x00853B64).
pub const R614EK_G_853B64: [u32; 7] = [512, 512, 512, 512, 512, 0, 512];
/// `dword_853B5C` (0x00853B5C).
pub const R614EK_G_853B5C: [u32; 7] = [559, 466, 468, 669, 674, 0, 470];
/// `byte_681808` (0x00681808).
pub const R614EK_G_681808: [u8; 7] = [0, 0, 0, 0, 0, 0, 0];
/// Four dwords at 0x008AF1B0 (first dword differs per dump; rest [2,0,1]).
pub const R614EK_8AF1B0_DWORDS: [[u32; 4]; 7] = [
    [0x091FB148, 0x00000002, 0x00000000, 0x00000001],
    [0x0686B148, 0x00000002, 0x00000000, 0x00000001],
    [0x0691B148, 0x00000002, 0x00000000, 0x00000001],
    [0x0688B148, 0x00000002, 0x00000000, 0x00000001],
    [0x0686B148, 0x00000002, 0x00000000, 0x00000001],
    [0x0686B148, 0x00000002, 0x00000000, 0x00000001],
    [0x067EB148, 0x00000002, 0x00000000, 0x00000001],
];
/// First 16 code bytes at callback 0x005877E0 (identical 7/7 dumps).
pub const R614EK_CB_5877E0_16: [u8; 16] = [
    0x51, 0x56, 0x57, 0x55, 0x83, 0xEC, 0x0C, 0x89, 0x54, 0x24, 0x08, 0x89, 0x5C, 0x24, 0x04, 0x8B,
];
pub const R614EK_CB_5877E0_SHA256: &str =
    "31c05f8bc3e35f9f99d412c54b088bf18160c09bce3345213d833de1bb0bd2b5";
pub const R614EK_CB_5877E0_FNV64: u64 = 0xDC7E72902011E7BC;

// Immediates / field offsets decoded from the dumped bodies.
pub const R614EK_464820_VT: u32 = 0x005B25A8;
pub const R614EK_466700_VT: u32 = 0x005B2974;
pub const R614EK_48B650_VT: u32 = 0x005B7B2C;
pub const R614EK_462600_INDEX_ADD: u32 = 0x9B1;
pub const R614EK_462600_FIELD: u32 = 0x58;
pub const R614EK_571B00_FIELD_1C: u32 = 0x1C;
pub const R614EK_571B00_DST_OFF: u32 = 0x54;
pub const R614EK_571B00_LEN: usize = 0x34;
pub const R614EK_566170_FLAG: u32 = 0x009EF370;
pub const R614EK_566170_TABLE: u32 = 0x00A11230;
pub const R614EK_566170_OFF_A: u32 = 8;
pub const R614EK_566170_OFF_B: u32 = 14;
pub const R614EK_5878D4_CB: u32 = 0x005877E0;
pub const R614EK_55FF00_BUF: usize = 0x400;
pub const R614EK_46F910_FIELD: u32 = 0x74;
pub const R614EK_53C560_DST_OFF: u32 = 0x2A;
pub const R614EK_53C600_TABLE: u32 = 0x008AF1B0;
pub const R614EK_55B070_IAT: u32 = 0x0058F7B4;

/// Decode the `call rel32` target at `off` in a dumped body.
pub fn r614ek_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// Function bodies (EA order).
// ===========================================================================

/// `sub_464820` @ 0x00464820: `dword[a1+0x2C] = 0x005B25A8`; return 0.
pub fn r614ek_464820(_a1: u32, field_2c: &mut u32) -> u32 {
    *field_2c = R614EK_464820_VT;
    0
}

/// `sub_466700` @ 0x00466700: `dword[a1+0x2C] = 0x005B2974`; return 0.
pub fn r614ek_466700(_a1: u32, field_2c: &mut u32) -> u32 {
    *field_2c = R614EK_466700_VT;
    0
}

/// `sub_46C7F0` @ 0x0046C7F0: `sub_469170(dword[a1+8], dword[a1+12])`; return dword[a1].
pub fn r614ek_46c7f0(
    self_dword: u32,
    field_8: u32,
    field_c: u32,
    call_469170: impl FnOnce(u32, u32),
) -> u32 {
    call_469170(field_8, field_c);
    self_dword
}

/// `sub_48B650` @ 0x0048B650: `dword[a1+0x2C] = 0x005B7B2C`; return 0.
pub fn r614ek_48b650(_a1: u32, field_2c: &mut u32) -> u32 {
    *field_2c = R614EK_48B650_VT;
    0
}

/// `sub_497930` @ 0x00497930: `sub_486910(eax=0, ecx=this)`; return 2.
pub fn r614ek_497930(this_: u32, call_486910: impl FnOnce(u32, u32)) -> u32 {
    call_486910(0, this_);
    2
}

/// `sub_505F10` @ 0x00505F10: `v1 = sub_4917C0(a1)`;
/// return `sub_505530(v1, (i32)dword[a1+0x74] >> 16)`.
pub fn r614ek_505f10(
    a1: u32,
    field_74: u32,
    call_4917c0: impl FnOnce(u32) -> u32,
    call_505530: impl FnOnce(u32, u32) -> i32,
) -> i32 {
    let v1 = call_4917c0(a1);
    let v2 = (field_74 as i32 >> 16) as u32;
    call_505530(v1, v2)
}

/// `sub_571B00` @ 0x00571B00: `v2 = dword[a1+0x1C]`; if 0 return 0;
/// copy 0x34 bytes from a2 to `v2+0x54`; return 1.
pub fn r614ek_571b00(field_1c: u32, src: &[u8; 52], dst: Option<&mut [u8; 52]>) -> u32 {
    if field_1c == 0 {
        return 0;
    }
    dst.expect("non-null dst").copy_from_slice(src);
    1
}

/// `sub_5878D4` @ 0x005878D4: writes `{1, 0, 0, a2>>1}` at a1, `*a3 = 0x005877E0`,
/// returns 16.
pub fn r614ek_5878d4(a2: u32, out: &mut [u32; 4], cb_out: &mut u32) -> u32 {
    out[0] = 1;
    out[1] = 0;
    out[2] = 0;
    out[3] = a2 >> 1;
    *cb_out = R614EK_5878D4_CB;
    16
}

/// `sub_462600` @ 0x00462600: `dword[a1+0x58] = sub_530080(eax=dword_7C4CE0+0x9B1,
/// ecx=a2)`; return 0.
pub fn r614ek_462600(
    a2_ecx: u32,
    global_7c4ce0: u32,
    field_58: &mut u32,
    call_530080: impl FnOnce(u32, u32) -> u32,
) -> u32 {
    *field_58 = call_530080(global_7c4ce0.wrapping_add(R614EK_462600_INDEX_ADD), a2_ecx);
    0
}

/// `sub_4875A0` @ 0x004875A0: `byte[a1+8] |= 0x80`; if `dword_7C3C10 == 1`
/// then `byte[a1+8] &= 0x7F`; return 0.
pub fn r614ek_4875a0(flags_at_8: &mut u8, global_7c3c10: u32) -> u32 {
    *flags_at_8 |= 0x80;
    if global_7c3c10 == 1 {
        *flags_at_8 &= !0x80;
    }
    0
}

/// `sub_55FF00` @ 0x0055FF00: `sub_5779E0(a2, a1)` into a 0x400-byte stack buffer;
/// return `sub_55FE80(&buf)`.
pub fn r614ek_55ff00(
    a1: u32,
    a2: u32,
    build: impl FnOnce(u32, u32, &mut [u8; 0x400]),
    finish: impl FnOnce(&mut [u8; 0x400]) -> i32,
) -> i32 {
    let mut buf = [0u8; R614EK_55FF00_BUF];
    build(a2, a1, &mut buf);
    finish(&mut buf)
}

/// `sub_55FF30` @ 0x0055FF30: `sub_577AE0(a2, a1)` into a 0x400-byte stack buffer;
/// return `sub_55FE80(&buf)`.
pub fn r614ek_55ff30(
    a1: u32,
    a2: u32,
    build: impl FnOnce(u32, u32, &mut [u8; 0x400]),
    finish: impl FnOnce(&mut [u8; 0x400]) -> i32,
) -> i32 {
    let mut buf = [0u8; R614EK_55FF00_BUF];
    build(a2, a1, &mut buf);
    finish(&mut buf)
}

/// `sub_566170` @ 0x00566170: if `byte_9EF370 == 0` return -10; else return
/// `*(i16 *)(dword_A11230[a1] + 8) - *(i16 *)(dword_A11230[a1] + 14) - 1`.
pub fn r614ek_566170(a1: u32, flag_9ef370: u8, entry: Option<(i16, i16)>) -> i32 {
    let _ = a1;
    if flag_9ef370 == 0 {
        return -10;
    }
    let (at_8, at_14) = entry.expect("dword_A11230[a1] non-null");
    at_8 as i32 - at_14 as i32 - 1
}

/// `sub_551CE0` @ 0x00551CE0: for each of a3 dwords copy to a2 only when the
/// source high byte is non-zero; both pointers always advance.  Returns the
/// advanced source pointer (`result`), i.e. `n` dwords consumed.
pub fn r614ek_551ce0(src: &[u32], dst: &mut [u32], n: u32) -> usize {
    let mut i = 0usize;
    let mut d = 0usize;
    let mut left = n;
    while left != 0 {
        let v = src[i];
        if v >> 24 != 0 {
            dst[d] = v;
        }
        i += 1;
        d += 1;
        left -= 1;
    }
    i
}

/// `sub_55B070` @ 0x0055B070: `a1[0]=GetSystemMetrics(0)`; `a1[1]=GetSystemMetrics(1)`;
/// `a1[2]=0`; return `a1[1]` (IAT 0x0058F7B4).
pub fn r614ek_55b070(mut get_system_metrics: impl FnMut(u32) -> i32, out: &mut [i32; 3]) -> i32 {
    out[0] = get_system_metrics(0);
    let height = get_system_metrics(1);
    out[2] = 0;
    out[1] = height;
    height
}

/// `sub_442100` @ 0x00442100: `dword_661A08 = 2`; return 5.
pub fn r614ek_442100(g_661a08: &mut u32) -> u32 {
    *g_661a08 = 2;
    5
}

/// `sub_464450` @ 0x00464450: `sub_476B20()`; `sub_464200(a1)`; return 0.
pub fn r614ek_464450(a1: u32, call_476b20: impl FnOnce(), call_464200: impl FnOnce(u32)) -> u32 {
    call_476b20();
    call_464200(a1);
    0
}

/// `sub_497960` @ 0x00497960: `sub_486910(eax=1, ecx=this)`; return 2.
pub fn r614ek_497960(this_: u32, call_486910: impl FnOnce(u32, u32)) -> u32 {
    call_486910(1, this_);
    2
}

/// `sub_497990` @ 0x00497990: `sub_486910(eax=3, ecx=this)`; return 2.
pub fn r614ek_497990(this_: u32, call_486910: impl FnOnce(u32, u32)) -> u32 {
    call_486910(3, this_);
    2
}

/// `sub_497C60` @ 0x00497C60: `sub_486910(eax=2, ecx=this)`; return 2.
pub fn r614ek_497c60(this_: u32, call_486910: impl FnOnce(u32, u32)) -> u32 {
    call_486910(2, this_);
    2
}

/// `sub_4D0080` @ 0x004D0080: `result = (dword_7CB0B4 + 1) / 3`;
/// `dword_7CB0B4 = (dword_7CB0B4 + 1) % 3`; return result.
pub fn r614ek_4d0080(state_7cb0b4: &mut i32) -> i32 {
    let x = state_7cb0b4.wrapping_add(1);
    let result = x / 3;
    *state_7cb0b4 = x % 3;
    result
}

/// `sub_54F2D0` @ 0x0054F2D0: `h = GetSystemMetrics(1)`; `w = GetSystemMetrics(0)`;
/// return `sub_54F1C0(0, 0, h, w)`.
pub fn r614ek_54f2d0(
    mut get_system_metrics: impl FnMut(u32) -> i32,
    call_54f1c0: impl FnOnce(i32, i32, i32, i32) -> i32,
) -> i32 {
    let height = get_system_metrics(1);
    let width = get_system_metrics(0);
    call_54f1c0(0, 0, height, width)
}

/// `sub_45EE00` @ 0x0045EE00: `dword_7C4D3C = 0`; `byte_681808 = 0`;
/// `sub_53A280(a1)`; return 0.
pub fn r614ek_45ee00(
    a1: u32,
    g_7c4d3c: &mut u32,
    g_681808: &mut u8,
    call_53a280: impl FnOnce(u32),
) -> u32 {
    *g_7c4d3c = 0;
    *g_681808 = 0;
    call_53a280(a1);
    0
}

/// `sub_46F910` @ 0x0046F910: `dword[result+0x74] = 0`; return result.
pub fn r614ek_46f910(a1: u32, field_74: &mut u32) -> u32 {
    *field_74 = 0;
    a1
}

/// `sub_49BFE0` @ 0x0049BFE0: if `dword_7C4BF4 != 3` call `sub_49A490()`; return 0.
pub fn r614ek_49bfe0(global_7c4bf4: u32, call_49a490: impl FnOnce()) -> u32 {
    if global_7c4bf4 != 3 {
        call_49a490();
    }
    0
}

/// `sub_4FD550` @ 0x004FD550: `edx = dword_853B64`; `cmp edx, dword_853B5C`;
/// `jg` skips the block that reloads eax from `[ebp-8]` and bumps a dead local.
/// Both paths leave eax = a1, so the observable result is the identity `a1`
/// (the decompiler prints the body as empty because the return is elided).
pub fn r614ek_4fd550(a1: u32, g_853b64: u32, g_853b5c: u32) -> u32 {
    let _dead_block_taken = g_853b64 <= g_853b5c;
    a1
}

/// `sub_53C560` @ 0x0053C560: `word[a2+0x2A] = word[a1]`; return that word in ax.
pub fn r614ek_53c560(src: i16, dst_at_2a: &mut u16) -> i16 {
    *dst_at_2a = src as u16;
    src
}

/// `sub_53C600` @ 0x0053C600: result = a2; if a1 == 0 return
/// `sub_4E52A0(0x008AF1B0, a2, a3)`.
pub fn r614ek_53c600(
    a1: u32,
    a2: i32,
    a3: i32,
    call_4e52a0: impl FnOnce(u32, i32, i32) -> i32,
) -> i32 {
    if a1 == 0 {
        call_4e52a0(R614EK_53C600_TABLE, a2, a3)
    } else {
        a2
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn r614ek_dump_code_table_matches_dump_shapes() {
        assert_eq!(R614EK_EAS.len(), 28);
        assert_eq!(R614EK_SIZES.len(), 28);
        assert_eq!(R614EK_CODE_SHA256.len(), 28);
        assert_eq!(R614EK_CODE_FNV64.len(), 28);
        assert_eq!(R614EK_CODE.len(), 28);
        assert_eq!(R614EK_DIRECT_CALLS.len(), 28);
        assert_eq!(R614EK_EAS[0], 0x0046_4820);
        assert_eq!(R614EK_SIZES[0], 37);
        assert_eq!(R614EK_EAS[27], 0x0053_C600);
        assert_eq!(R614EK_SIZES[27], 41);
        let mut calls = 0usize;
        for i in 0..28 {
            assert_eq!(
                R614EK_CODE[i].len(),
                R614EK_SIZES[i] as usize,
                "EA {:#x}",
                R614EK_EAS[i]
            );
            for &(off, target) in R614EK_DIRECT_CALLS[i] {
                assert_eq!(
                    r614ek_call_target(R614EK_CODE[i], R614EK_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} call at +{}",
                    R614EK_EAS[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 18);
        assert_eq!(
            R614EK_CODE_SHA256[0],
            "0998988c7fed18fe4ae1bf5acf62ff7caa66ba632f782c3528ae3f332c83e61d"
        );
        assert_eq!(R614EK_CODE_FNV64[0], 0x2524_E7B7_5335_490C);
        assert_eq!(
            R614EK_CODE_SHA256[27],
            "e5db8a3c72d76755d17088980745fc4bbd75548efbdd21e2f2d2d098573c82ad"
        );
        assert_eq!(R614EK_CODE_FNV64[27], 0xE5DB_B66F_F46C_C08B);
        // The 18 call sites decode to the decompiled callees.
        assert_eq!(R614EK_DIRECT_CALLS[2], &[(22, 0x0046_9170)]);
        assert_eq!(R614EK_DIRECT_CALLS[4], &[(11, 0x0048_6910)]);
        assert_eq!(
            R614EK_DIRECT_CALLS[5],
            &[(22, 0x0049_17C0), (27, 0x0050_5530)]
        );
        assert_eq!(R614EK_DIRECT_CALLS[8], &[(20, 0x0053_0080)]);
        assert_eq!(
            R614EK_DIRECT_CALLS[10],
            &[(17, 0x0057_79E0), (24, 0x0055_FE80)]
        );
        assert_eq!(
            R614EK_DIRECT_CALLS[11],
            &[(17, 0x0057_7AE0), (24, 0x0055_FE80)]
        );
        assert_eq!(
            R614EK_DIRECT_CALLS[16],
            &[(9, 0x0047_6B20), (17, 0x0046_4200)]
        );
        assert_eq!(R614EK_DIRECT_CALLS[17], &[(14, 0x0048_6910)]);
        assert_eq!(R614EK_DIRECT_CALLS[18], &[(14, 0x0048_6910)]);
        assert_eq!(R614EK_DIRECT_CALLS[19], &[(14, 0x0048_6910)]);
        assert_eq!(R614EK_DIRECT_CALLS[21], &[(31, 0x0054_F1C0)]);
        assert_eq!(R614EK_DIRECT_CALLS[22], &[(29, 0x0053_A280)]);
        assert_eq!(R614EK_DIRECT_CALLS[24], &[(18, 0x0049_A490)]);
        assert_eq!(R614EK_DIRECT_CALLS[27], &[(32, 0x004E_52A0)]);
    }

    #[test]
    fn r614ek_464820_stores_vtable_5b25a8() {
        assert_eq!(R614EK_VT_5B25A8, [0x0069_D37C, 0x0059_3E5F, 0x005B_3200]);
        assert_eq!(R614EK_464820_VT, 0x005B_25A8);
        assert_eq!(
            &R614EK_CODE[0][12..18],
            &[0xC7, 0x40, 0x2C, 0xA8, 0x25, 0x5B]
        );
        let mut f = 0xFFFF_FFFFu32;
        assert_eq!(r614ek_464820(0x1000, &mut f), 0);
        assert_eq!(f, 0x005B_25A8);
    }

    #[test]
    fn r614ek_466700_stores_vtable_5b2974() {
        assert_eq!(R614EK_VT_5B2974, [0x006B_C754, 0x0059_3FC8, 0x005B_3200]);
        assert_eq!(R614EK_466700_VT, 0x005B_2974);
        assert_eq!(
            &R614EK_CODE[1][12..18],
            &[0xC7, 0x40, 0x2C, 0x74, 0x29, 0x5B]
        );
        let mut f = 0;
        assert_eq!(r614ek_466700(0x2000, &mut f), 0);
        assert_eq!(f, 0x005B_2974);
    }

    #[test]
    fn r614ek_46c7f0_calls_469170_with_fields_8_c_and_returns_first() {
        let log = RefCell::new(Vec::<(u32, u32)>::new());
        let r = r614ek_46c7f0(0xAAAA_0001, 0x1111, 0x2222, |a, b| {
            log.borrow_mut().push((a, b))
        });
        assert_eq!(r, 0xAAAA_0001);
        assert_eq!(*log.borrow(), [(0x1111, 0x2222)]);
        assert_eq!(
            r614ek_call_target(R614EK_CODE[2], R614EK_EAS[2], 22),
            Some(0x0046_9170)
        );
    }

    #[test]
    fn r614ek_48b650_stores_vtable_5b7b2c() {
        assert_eq!(R614EK_VT_5B7B2C, [0, 0x0059_66C8, 0]);
        assert_eq!(R614EK_48B650_VT, 0x005B_7B2C);
        assert_eq!(
            &R614EK_CODE[3][12..18],
            &[0xC7, 0x40, 0x2C, 0x2C, 0x7B, 0x5B]
        );
        let mut f = 7;
        assert_eq!(r614ek_48b650(0x3000, &mut f), 0);
        assert_eq!(f, 0x005B_7B2C);
    }

    #[test]
    fn r614ek_497930_calls_486910_with_0_and_returns_2() {
        let log = RefCell::new(Vec::<(u32, u32)>::new());
        let r = r614ek_497930(0x5555, |m, t| log.borrow_mut().push((m, t)));
        assert_eq!(r, 2);
        assert_eq!(*log.borrow(), [(0, 0x5555)]);
        assert_eq!(
            r614ek_call_target(R614EK_CODE[4], R614EK_EAS[4], 11),
            Some(0x0048_6910)
        );
    }

    #[test]
    fn r614ek_505f10_calls_4917c0_then_505530_with_shifted_field_74() {
        let log = RefCell::new(Vec::<u32>::new());
        let r = r614ek_505f10(
            0x4444,
            0x1234_5678,
            |a| {
                log.borrow_mut().push(a);
                0x8888_0000
            },
            |v1, v2| {
                log.borrow_mut().push(v1);
                log.borrow_mut().push(v2);
                99
            },
        );
        assert_eq!(r, 99);
        assert_eq!(*log.borrow(), [0x4444, 0x8888_0000, 0x1234]);
        assert_eq!(
            r614ek_call_target(R614EK_CODE[5], R614EK_EAS[5], 22),
            Some(0x0049_17C0)
        );
        assert_eq!(
            r614ek_call_target(R614EK_CODE[5], R614EK_EAS[5], 27),
            Some(0x0050_5530)
        );
        // 8B 50 74 (mov edx,[eax+0x74]); C1 FA 10 (sar edx,16).
        assert_eq!(
            &R614EK_CODE[5][13..19],
            &[0x8B, 0x50, 0x74, 0xC1, 0xFA, 0x10]
        );
    }

    #[test]
    fn r614ek_571b00_copies_52_bytes_to_offset_84_or_returns_0() {
        assert_eq!(R614EK_571B00_FIELD_1C, 0x1C);
        assert_eq!(R614EK_571B00_DST_OFF, 0x54);
        assert_eq!(R614EK_571B00_LEN, 0x34);
        let mut src = [0u8; 52];
        for (i, b) in src.iter_mut().enumerate() {
            *b = i as u8;
        }
        let mut dst = [0u8; 52];
        assert_eq!(r614ek_571b00(0x1000, &src, Some(&mut dst)), 1);
        assert_eq!(dst, src);
        let mut untouched = [0xEEu8; 52];
        assert_eq!(r614ek_571b00(0, &src, Some(&mut untouched)), 0);
        assert_eq!(untouched, [0xEEu8; 52]);
        // 8B 48 1C (mov ecx,[eax+0x1C]); 85 C9; 75 04; 31 C0; ... 8D 7E 54 (lea edi,[esi+0x54]).
        assert_eq!(&R614EK_CODE[6][1..4], &[0x8B, 0x48, 0x1C]);
        assert_eq!(&R614EK_CODE[6][21..24], &[0x8D, 0x7E, 0x54]);
        assert_eq!(R614EK_CODE[6][17], 0x0D);
    }

    #[test]
    fn r614ek_5878d4_fills_four_dwords_and_sets_callback() {
        assert_eq!(
            R614EK_CB_5877E0_SHA256,
            "31c05f8bc3e35f9f99d412c54b088bf18160c09bce3345213d833de1bb0bd2b5"
        );
        assert_eq!(
            R614EK_CB_5877E0_16,
            [
                0x51, 0x56, 0x57, 0x55, 0x83, 0xEC, 0x0C, 0x89, 0x54, 0x24, 0x08, 0x89, 0x5C, 0x24,
                0x04, 0x8B
            ]
        );
        let mut out = [0xFFFF_FFFFu32; 4];
        let mut cb = 0u32;
        assert_eq!(r614ek_5878d4(0x2468_ACE0, &mut out, &mut cb), 16);
        assert_eq!(out, [1, 0, 0, 0x1234_5670]);
        assert_eq!(cb, 0x0058_77E0);
        assert_eq!(R614EK_5878D4_CB, 0x0058_77E0);
        // D1 FA (sar edx,1); 89 50 0C (mov [eax+0xC],edx); C7 03 E0 77 58 00.
        assert_eq!(&R614EK_CODE[7][13..15], &[0xD1, 0xFA]);
        assert_eq!(&R614EK_CODE[7][22..24], &[0x89, 0x50]);
        assert_eq!(&R614EK_CODE[7][30..35], &[0xC7, 0x03, 0xE0, 0x77, 0x58]);
    }

    #[test]
    fn r614ek_462600_stores_530080_result_at_58() {
        assert_eq!(R614EK_G_7C4CE0, [1; 7]);
        assert_eq!(R614EK_462600_INDEX_ADD, 0x9B1);
        assert_eq!(R614EK_462600_FIELD, 0x58);
        let seen = RefCell::new((0u32, 0u32));
        let mut field = 0u32;
        let r = r614ek_462600(0x7777, R614EK_G_7C4CE0[0], &mut field, |a, b| {
            *seen.borrow_mut() = (a, b);
            0xCAFE_0001
        });
        assert_eq!(r, 0);
        assert_eq!(field, 0xCAFE_0001);
        assert_eq!(*seen.borrow(), (0x9B2, 0x7777));
        // A1 E0 4C 7C 00 (mov eax,[0x7C4CE0]); 05 B1 09 00 00 (add eax,0x9B1); 89 42 58.
        assert_eq!(
            &R614EK_CODE[8][10..20],
            &[0xA1, 0xE0, 0x4C, 0x7C, 0x00, 0x05, 0xB1, 0x09, 0x00, 0x00]
        );
        assert_eq!(&R614EK_CODE[8][28..31], &[0x89, 0x42, 0x58]);
    }

    #[test]
    fn r614ek_4875a0_sets_and_clears_bit_7() {
        assert_eq!(R614EK_G_7C3C10, [0; 7]);
        let mut f = 0x05u8;
        assert_eq!(r614ek_4875a0(&mut f, 0), 0);
        assert_eq!(f, 0x85);
        let mut f = 0x05u8;
        assert_eq!(r614ek_4875a0(&mut f, 1), 0);
        assert_eq!(f, 0x05);
        let mut f = 0xFFu8;
        assert_eq!(r614ek_4875a0(&mut f, 1), 0);
        assert_eq!(f, 0x7F);
        // 80 48 08 80 (or [eax+8],0x80); 83 3D 10 3C 7C 00 01; 80 60 08 7F.
        assert_eq!(&R614EK_CODE[9][12..16], &[0x80, 0x48, 0x08, 0x80]);
        assert_eq!(
            &R614EK_CODE[9][16..23],
            &[0x83, 0x3D, 0x10, 0x3C, 0x7C, 0x00, 0x01]
        );
        assert_eq!(&R614EK_CODE[9][28..32], &[0x80, 0x60, 0x08, 0x7F]);
    }

    #[test]
    fn r614ek_55ff00_and_55ff30_build_stack_buffer_then_finish() {
        assert_eq!(R614EK_55FF00_BUF, 0x400);
        let seen = RefCell::new(Vec::<u32>::new());
        let r = r614ek_55ff00(
            0x1111,
            0x2222,
            |a, b, buf| {
                seen.borrow_mut().push(a);
                seen.borrow_mut().push(b);
                assert_eq!(buf.len(), 0x400);
                buf[0] = 0xAB;
            },
            |buf| {
                assert_eq!(buf[0], 0xAB);
                77
            },
        );
        assert_eq!(r, 77);
        assert_eq!(*seen.borrow(), [0x2222, 0x1111]);
        let seen = RefCell::new(Vec::<u32>::new());
        let r = r614ek_55ff30(
            0x3333,
            0x4444,
            |a, b, buf| {
                seen.borrow_mut().push(a);
                seen.borrow_mut().push(b);
                assert_eq!(buf.len(), 0x400);
                buf[0x3FF] = 0xCD;
            },
            |buf| {
                assert_eq!(buf[0x3FF], 0xCD);
                88
            },
        );
        assert_eq!(r, 88);
        assert_eq!(*seen.borrow(), [0x4444, 0x3333]);
        assert_eq!(
            r614ek_call_target(R614EK_CODE[10], R614EK_EAS[10], 17),
            Some(0x0057_79E0)
        );
        assert_eq!(
            r614ek_call_target(R614EK_CODE[10], R614EK_EAS[10], 24),
            Some(0x0055_FE80)
        );
        assert_eq!(
            r614ek_call_target(R614EK_CODE[11], R614EK_EAS[11], 17),
            Some(0x0057_7AE0)
        );
        assert_eq!(
            r614ek_call_target(R614EK_CODE[11], R614EK_EAS[11], 24),
            Some(0x0055_FE80)
        );
        assert_eq!(&R614EK_CODE[10][2..6], &[0x81, 0xEC, 0x00, 0x04]);
        assert_eq!(&R614EK_CODE[11][2..6], &[0x81, 0xEC, 0x00, 0x04]);
    }

    #[test]
    fn r614ek_566170_reads_table_entry_or_returns_minus_10() {
        assert_eq!(R614EK_G_9EF370, [1; 7]);
        assert_eq!(R614EK_A11230_I16_8, [300; 7]);
        assert_eq!(R614EK_A11230_I16_14, [120, 120, 120, 121, 121, 118, 119]);
        let expected = [179, 179, 179, 178, 178, 181, 180];
        for i in 0..7 {
            let got = r614ek_566170(
                0,
                R614EK_G_9EF370[i],
                Some((R614EK_A11230_I16_8[i], R614EK_A11230_I16_14[i])),
            );
            assert_eq!(got, expected[i], "dump {i}");
        }
        assert_eq!(r614ek_566170(0, 0, None), -10);
        assert_eq!(
            &R614EK_CODE[12][0..7],
            &[0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00]
        );
        assert_eq!(&R614EK_CODE[12][9..14], &[0xB8, 0xF6, 0xFF, 0xFF, 0xFF]);
        assert_eq!(
            &R614EK_CODE[12][16..23],
            &[0x8B, 0x04, 0x85, 0x30, 0x12, 0xA1, 0x00]
        );
        assert_eq!(
            &R614EK_CODE[12][23..29],
            &[0x0F, 0xBF, 0x50, 0x08, 0x0F, 0xBF]
        );
        assert_eq!(R614EK_CODE[12][29], 0x40);
        assert_eq!(R614EK_CODE[12][30], 0x0E);
    }

    #[test]
    fn r614ek_551ce0_skips_zero_high_byte_without_copying() {
        let src = [0x0000_0001u32, 0xAA00_0002, 0x0000_0003, 0x0400_0004];
        let mut dst = [0xDEAD_BEEFu32; 4];
        assert_eq!(r614ek_551ce0(&src, &mut dst, 4), 4);
        assert_eq!(dst, [0xDEAD_BEEF, 0xAA00_0002, 0xDEAD_BEEF, 0x0400_0004]);
        // Count 2 stops after the first two entries.
        let mut dst2 = [0x1111_1111u32; 2];
        assert_eq!(r614ek_551ce0(&src, &mut dst2, 2), 2);
        assert_eq!(dst2, [0x1111_1111, 0xAA00_0002]);
        // 8B 08; 89 CE; C1 EE 18; 85 F6; 75 0C (copy path); 83 C2 04; 83 C0 04; 4B.
        assert_eq!(
            &R614EK_CODE[13][2..11],
            &[0x8B, 0x08, 0x89, 0xCE, 0xC1, 0xEE, 0x18, 0x85, 0xF6]
        );
        assert_eq!(&R614EK_CODE[13][11..13], &[0x75, 0x0C]);
        assert_eq!(&R614EK_CODE[13][25..29], &[0x89, 0x0A, 0x83, 0xC2]);
        assert_eq!(R614EK_CODE[13][33], 0x4B);
    }

    #[test]
    fn r614ek_55b070_fills_system_metrics() {
        assert_eq!(
            R614EK_IAT_58F7B4,
            [
                0x7642_5710,
                0x7642_5710,
                0x7642_5710,
                0x7642_5710,
                0x7642_5710,
                0x7766_5710,
                0x7766_5710
            ]
        );
        assert_eq!(R614EK_55B070_IAT, 0x0058_F7B4);
        let calls = RefCell::new(Vec::<u32>::new());
        let mut out = [0i32; 3];
        let r = r614ek_55b070(
            |i| {
                calls.borrow_mut().push(i);
                if i == 0 {
                    1920
                } else {
                    1080
                }
            },
            &mut out,
        );
        assert_eq!(r, 1080);
        assert_eq!(out, [1920, 1080, 0]);
        assert_eq!(*calls.borrow(), [0, 1]);
        // 6A 00 (push 0); 2E FF 15 B4 F7 58 00; 6A 01 (push 1); 89 03; 89 43 04; C7 43 08 0.
        assert_eq!(
            &R614EK_CODE[14][5..14],
            &[0x6A, 0x00, 0x2E, 0xFF, 0x15, 0xB4, 0xF7, 0x58, 0x00]
        );
        assert_eq!(&R614EK_CODE[14][14..17], &[0x6A, 0x01, 0x89]);
        assert_eq!(
            &R614EK_CODE[14][25..32],
            &[0xC7, 0x43, 0x08, 0x00, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R614EK_CODE[14][32..35], &[0x89, 0x43, 0x04]);
    }

    #[test]
    fn r614ek_442100_sets_661a08_to_2_returns_5() {
        assert_eq!(R614EK_G_661A08, [0; 7]);
        let mut g = 0u32;
        assert_eq!(r614ek_442100(&mut g), 5);
        assert_eq!(g, 2);
        assert_eq!(
            &R614EK_CODE[15][9..19],
            &[0xC7, 0x05, 0x08, 0x1A, 0x66, 0x00, 0x02, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R614EK_CODE[15][31..36], &[0xB8, 0x05, 0x00, 0x00, 0x00]);
    }

    #[test]
    fn r614ek_464450_calls_476b20_then_464200() {
        let log = RefCell::new(Vec::<u32>::new());
        let r = r614ek_464450(
            0x4321,
            || log.borrow_mut().push(0),
            |a| log.borrow_mut().push(a),
        );
        assert_eq!(r, 0);
        assert_eq!(*log.borrow(), [0, 0x4321]);
        assert_eq!(
            r614ek_call_target(R614EK_CODE[16], R614EK_EAS[16], 9),
            Some(0x0047_6B20)
        );
        assert_eq!(
            r614ek_call_target(R614EK_CODE[16], R614EK_EAS[16], 17),
            Some(0x0046_4200)
        );
    }

    #[test]
    fn r614ek_497960_497990_497c60_pass_mode_to_486910() {
        let fns: [fn(u32, &mut dyn FnMut(u32, u32)) -> u32; 3] = [
            |t, cb| r614ek_497960(t, cb),
            |t, cb| r614ek_497990(t, cb),
            |t, cb| r614ek_497c60(t, cb),
        ];
        for (i, f) in fns.iter().enumerate() {
            let mode = [1u32, 3, 2][i];
            let idx = [17usize, 18, 19][i];
            let seen = RefCell::new((0u32, 0u32));
            let r = f(0xBEEF, &mut |m, t| *seen.borrow_mut() = (m, t));
            assert_eq!(r, 2);
            assert_eq!(*seen.borrow(), (mode, 0xBEEF));
            assert_eq!(
                r614ek_call_target(R614EK_CODE[idx], R614EK_EAS[idx], 14),
                Some(0x0048_6910)
            );
            assert_eq!(R614EK_CODE[idx][9..14], [0xB8, mode as u8, 0, 0, 0]);
        }
    }

    #[test]
    fn r614ek_4d0080_cycles_mod3_state() {
        assert_eq!(R614EK_G_7CB0B4, [0; 7]);
        let mut s = 0i32;
        assert_eq!(r614ek_4d0080(&mut s), 0);
        assert_eq!(s, 1);
        assert_eq!(r614ek_4d0080(&mut s), 0);
        assert_eq!(s, 2);
        assert_eq!(r614ek_4d0080(&mut s), 1);
        assert_eq!(s, 0);
        let mut s = 5i32;
        assert_eq!(r614ek_4d0080(&mut s), 2);
        assert_eq!(s, 0);
        // 8B 1D B4 B0 7C 00 (mov ebx,[0x7CB0B4]); 8D 53 01; B9 03 00 00 00; F7 F9 (idiv ecx).
        assert_eq!(
            &R614EK_CODE[20][6..12],
            &[0x8B, 0x1D, 0xB4, 0xB0, 0x7C, 0x00]
        );
        assert_eq!(&R614EK_CODE[20][12..14], &[0x8D, 0x53]);
        assert_eq!(&R614EK_CODE[20][15..20], &[0xB9, 0x03, 0x00, 0x00, 0x00]);
        assert_eq!(&R614EK_CODE[20][25..27], &[0xF7, 0xF9]);
        assert_eq!(
            &R614EK_CODE[20][29..35],
            &[0x89, 0x15, 0xB4, 0xB0, 0x7C, 0x00]
        );
    }

    #[test]
    fn r614ek_54f2d0_queries_metrics_and_calls_54f1c0() {
        let calls = RefCell::new(Vec::<u32>::new());
        let seen = RefCell::new((0i32, 0i32, 0i32, 0i32));
        let r = r614ek_54f2d0(
            |i| {
                calls.borrow_mut().push(i);
                if i == 0 {
                    2560
                } else {
                    1440
                }
            },
            |a, b, c, d| {
                *seen.borrow_mut() = (a, b, c, d);
                1440
            },
        );
        assert_eq!(r, 1440);
        assert_eq!(*calls.borrow(), [1, 0]);
        assert_eq!(*seen.borrow(), (0, 0, 1440, 2560));
        // 6A 01; FF 15 B4 F7 58 00; 6A 00; FF 15 B4 F7 58 00; E8 .. to 0x54F1C0.
        assert_eq!(
            &R614EK_CODE[21][3..13],
            &[0x6A, 0x01, 0x2E, 0xFF, 0x15, 0xB4, 0xF7, 0x58, 0x00, 0x6A]
        );
        assert_eq!(R614EK_CODE[21][13], 0x00);
        assert_eq!(
            r614ek_call_target(R614EK_CODE[21], R614EK_EAS[21], 31),
            Some(0x0054_F1C0)
        );
    }

    #[test]
    fn r614ek_45ee00_clears_globals_then_calls_53a280() {
        assert_eq!(R614EK_G_7C4D3C, [0; 7]);
        assert_eq!(R614EK_G_681808, [0; 7]);
        let seen = RefCell::new(0u32);
        let mut g = 0xFFFF_FFFFu32;
        let mut b = 0xFFu8;
        let r = r614ek_45ee00(0x9999, &mut g, &mut b, |a| *seen.borrow_mut() = a);
        assert_eq!(r, 0);
        assert_eq!(g, 0);
        assert_eq!(b, 0);
        assert_eq!(*seen.borrow(), 0x9999);
        // 31 D2; 30 E4; 89 15 3C 4D 7C 00; 88 25 08 18 68 00.
        assert_eq!(&R614EK_CODE[22][10..13], &[0x31, 0xD2, 0x30]);
        assert_eq!(&R614EK_CODE[22][14..19], &[0x89, 0x15, 0x3C, 0x4D, 0x7C]);
        assert_eq!(
            &R614EK_CODE[22][20..26],
            &[0x88, 0x25, 0x08, 0x18, 0x68, 0x00]
        );
        assert_eq!(
            r614ek_call_target(R614EK_CODE[22], R614EK_EAS[22], 29),
            Some(0x0053_A280)
        );
    }

    #[test]
    fn r614ek_46f910_clears_dword_74_returns_arg() {
        assert_eq!(R614EK_46F910_FIELD, 0x74);
        let mut f = 0xFFFF_FFFFu32;
        assert_eq!(r614ek_46f910(0x7777, &mut f), 0x7777);
        assert_eq!(f, 0);
        assert_eq!(
            &R614EK_CODE[23][18..24],
            &[0xC7, 0x40, 0x74, 0x00, 0x00, 0x00]
        );
    }

    #[test]
    fn r614ek_49bfe0_calls_49a490_unless_global_is_3() {
        assert_eq!(R614EK_G_7C4BF4, [0; 7]);
        let calls = RefCell::new(0u32);
        assert_eq!(r614ek_49bfe0(0, || *calls.borrow_mut() += 1), 0);
        assert_eq!(*calls.borrow(), 1);
        assert_eq!(r614ek_49bfe0(3, || *calls.borrow_mut() += 1), 0);
        assert_eq!(*calls.borrow(), 1);
        assert_eq!(r614ek_49bfe0(2, || *calls.borrow_mut() += 1), 0);
        assert_eq!(*calls.borrow(), 2);
        // 83 3D F4 4B 7C 00 03 (cmp dword [0x7C4BF4],3); 74 11 (je skip); E8 .. to 0x49A490.
        assert_eq!(
            &R614EK_CODE[24][9..16],
            &[0x83, 0x3D, 0xF4, 0x4B, 0x7C, 0x00, 0x03]
        );
        assert_eq!(&R614EK_CODE[24][16..18], &[0x74, 0x11]);
        assert_eq!(
            r614ek_call_target(R614EK_CODE[24], R614EK_EAS[24], 18),
            Some(0x0049_A490)
        );
    }

    #[test]
    fn r614ek_4fd550_returns_arg_on_both_branch_outcomes() {
        assert_eq!(R614EK_G_853B64, [512, 512, 512, 512, 512, 0, 512]);
        assert_eq!(R614EK_G_853B5C, [559, 466, 468, 669, 674, 0, 470]);
        for i in 0..7 {
            assert_eq!(
                r614ek_4fd550(0x1234_5678, R614EK_G_853B64[i], R614EK_G_853B5C[i]),
                0x1234_5678,
                "dump {i}"
            );
        }
        // jg path (a > b) and fall-through path (a <= b) both keep eax = a1.
        assert_eq!(r614ek_4fd550(7, 9, 3), 7);
        assert_eq!(r614ek_4fd550(7, 3, 9), 7);
        // 8B 15 64 3B 85 00; 3B 15 5C 3B 85 00; 7F 0C; 8B 45 F8; 89 45 FC; FF 45 FC.
        assert_eq!(
            &R614EK_CODE[25][10..16],
            &[0x8B, 0x15, 0x64, 0x3B, 0x85, 0x00]
        );
        assert_eq!(
            &R614EK_CODE[25][16..22],
            &[0x3B, 0x15, 0x5C, 0x3B, 0x85, 0x00]
        );
        assert_eq!(&R614EK_CODE[25][22..24], &[0x7F, 0x0C]);
        assert_eq!(&R614EK_CODE[25][24..29], &[0x8B, 0x45, 0xF8, 0x89, 0x45]);
        assert_eq!(&R614EK_CODE[25][33..36], &[0xFF, 0x45, 0xFC]);
    }

    #[test]
    fn r614ek_53c560_copies_word_to_offset_2a() {
        assert_eq!(R614EK_53C560_DST_OFF, 0x2A);
        let mut dst = 0u16;
        assert_eq!(r614ek_53c560(-2, &mut dst), -2);
        assert_eq!(dst, 0xFFFE);
        let mut dst = 0u16;
        assert_eq!(r614ek_53c560(0x1234, &mut dst), 0x1234);
        assert_eq!(dst, 0x1234);
        // 66 8B 00 (mov ax,[eax]); 8B 55 F8; 66 89 42 2A (mov [edx+0x2A],ax).
        assert_eq!(&R614EK_CODE[26][21..24], &[0x66, 0x8B, 0x00]);
        assert_eq!(&R614EK_CODE[26][30..35], &[0x8B, 0x55, 0xF8, 0x66, 0x89]);
        assert_eq!(&R614EK_CODE[26][35..39], &[0x42, 0x2A, 0x89, 0xEC]);
    }

    #[test]
    fn r614ek_53c600_dispatches_when_a1_zero() {
        assert_eq!(R614EK_53C600_TABLE, 0x008A_F1B0);
        assert_eq!(R614EK_8AF1B0_DWORDS[0], [0x091F_B148, 2, 0, 1]);
        assert_eq!(R614EK_8AF1B0_DWORDS[5], [0x0686_B148, 2, 0, 1]);
        let seen = RefCell::new((0u32, 0i32, 0i32));
        let r = r614ek_53c600(0, 0x1111, 0x2222, |t, a, b| {
            *seen.borrow_mut() = (t, a, b);
            0x3333
        });
        assert_eq!(r, 0x3333);
        assert_eq!(*seen.borrow(), (0x008A_F1B0, 0x1111, 0x2222));
        let called = RefCell::new(false);
        let r = r614ek_53c600(1, 0x1111, 0x2222, |_, _, _| {
            *called.borrow_mut() = true;
            0
        });
        assert_eq!(r, 0x1111);
        assert!(!*called.borrow());
        // 83 7D F4 00; 75 0D; 8B 55 FC; B8 B0 F1 8A 00; E8 .. to 0x4E52A0.
        assert_eq!(
            &R614EK_CODE[27][18..24],
            &[0x83, 0x7D, 0xF4, 0x00, 0x75, 0x0D]
        );
        assert_eq!(&R614EK_CODE[27][27..32], &[0xB8, 0xB0, 0xF1, 0x8A, 0x00]);
        assert_eq!(
            r614ek_call_target(R614EK_CODE[27], R614EK_EAS[27], 32),
            Some(0x004E_52A0)
        );
    }
}
