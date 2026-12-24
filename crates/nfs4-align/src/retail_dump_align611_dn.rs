//! Round 611 Batch DN -- dump-numeric alignment of 28 tiny functions (31-33 bytes).
//!
//! Every instruction byte below was read from the seven sparse read-only dumps
//! (`pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`,
//! `dialog`, `pause`) through `tools/research/dump_align_kit.py`, which maps
//! virtual addresses through each `*.full.bin.ranges.json` sidecar.  Sparse
//! VAs are never indexed as `mmap[VA]`.  No reference image or perceptual
//! metric is involved.  Semantics come from the dumped machine code; where the
//! Hex-Rays C disagrees with the bytes the bytes win (notably `sub_487630` /
//! `sub_487650`, whose `or [eax+8], imm` is four NOPs at 0x00487645..48 in
//! all seven dumps, and `sub_43A930` / `sub_43A960`, which push the float
//! immediates 0xBE800000 / 0x3E800000 that the C prints as 0).
//!
//! | EA | function | bytes | dump-derived semantics |
//! |---|---|---|---|
//! | 0x0047FCA0 | `sub_47FCA0` | 31 | returns sub_47FC70(a1) (true iff 0x20 <= a1 <= 0xFF) |
//! | 0x0047FED0 | `sub_47FED0` | 31 | returns sub_47FC70(a1) (true iff 0x20 <= a1 <= 0xFF) |
//! | 0x004875D0 | `sub_4875D0` | 31 | if byte[0x8287C0]&1 then byte[a1+8] \|= 1; returns 0 |
//! | 0x004875F0 | `sub_4875F0` | 31 | if byte[0x8287C0]&1 then byte[a1+8] \|= 0x80; returns 0 |
//! | 0x00487630 | `sub_487630` | 31 | if byte[0x8287C0]&1 == 0 the body is four NOPs; returns 0 (no store) |
//! | 0x00487650 | `sub_487650` | 31 | if byte[0x8287C0]&1 == 0 the body is four NOPs; returns 0 (no store) |
//! | 0x004C2D50 | `sub_4C2D50` | 31 | index = (a1<<8)+a2 (u32); byte[0x741D88+index] += 1; returns index |
//! | 0x005047A0 | `sub_5047A0` | 31 | calls 5669F0("NFS4","Variant",0); stores result in [0x828798]; returns it |
//! | 0x00522FD0 | `sub_522FD0` | 31 | if [0x8287C8]==0 calls 547C8C(0x8702B4,32000); else returns EAX (a1) |
//! | 0x00523320 | `sub_523320` | 31 | if [0x8287C8]!=0 calls 547C8C(0x877FB4,12800); else returns EAX (a1) |
//! | 0x00561FBC | `sub_561FBC` | 31 | in-place uppercases the NUL-terminated string via 551620; returns last AL |
//! | 0x00566914 | `sub_566914` | 31 | resolves KERNEL32.DLL!SetDllDirectoryA via 5668FC and calls it with a1 |
//! | 0x00472E30 | `sub_472E30` | 32 | v=473450(a1); 472E00(v) = (*(4734F0(v)+0x378) & 1) |
//! | 0x004820C0 | `sub_4820C0` | 32 | [0x726C18] = a1 ? a1 : 0; returns a1 |
//! | 0x004BC640 | `sub_4BC640` | 32 | only clears stack locals; EAX (a1) passes through unchanged |
//! | 0x004BFC30 | `sub_4BFC30` | 32 | calls 4BFB30(a2) then returns 4BFB00(a1) |
//! | 0x0051CC70 | `sub_51CC70` | 32 | result=547C8C(0x855454,16); [0x855460]=32; returns result |
//! | 0x0055E000 | `sub_55E000` | 32 | ecx=567C40(a1); v=55CFE0(4,a2,ecx,a4); [v+0x18]=a1; return 55D0D0(v) |
//! | 0x004318B0 | `sub_4318B0` | 33 | returns (*(u32*)(a1+0x28) == 0) as u32 |
//! | 0x00431AB0 | `sub_431AB0` | 33 | returns 431820(this), or 0 (same value) |
//! | 0x0043A930 | `sub_43A930` | 33 | calls 547340(a1, -0.25f32 (0xBE800000), a2) |
//! | 0x0043A960 | `sub_43A960` | 33 | calls 547340(a1, +0.25f32 (0x3E800000), a2) |
//! | 0x00452560 | `sub_452560` | 33 | forwards eax/edx/ecx/ebx arguments to 452480 and returns its EAX |
//! | 0x004728D0 | `sub_4728D0` | 33 | returns *(u32*)(4734F0(a1) + 0x320) |
//! | 0x00485A70 | `sub_485A70` | 33 | "trn" mode 3: calls 486500, stores preserved EDX=3 in [0x7273A0], returns 4860C0() |
//! | 0x00485AA0 | `sub_485AA0` | 33 | "kot" mode 2: calls 486500, stores preserved EDX=2 in [0x7273A0], returns 4860C0() |
//! | 0x00485AF0 | `sub_485AF0` | 33 | "gst" mode 1: calls 486500, stores preserved EDX=1 in [0x7273A0], returns 4860C0() |
//! | 0x004B0E10 | `sub_4B0E10` | 33 | returns (*(u8*)(a1+0xB) & 0x80) != 0 |

#![allow(dead_code)]

/// Dump order used by every `R611DN_*` seven-element array.
pub const R611DN_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA of each of the 28 bodies, in table order.
pub const R611DN_EAS: [u32; 28] = [
    0x0047FCA0, 0x0047FED0, 0x004875D0, 0x004875F0, 0x00487630, 0x00487650, 0x004C2D50, 0x005047A0,
    0x00522FD0, 0x00523320, 0x00561FBC, 0x00566914, 0x00472E30, 0x004820C0, 0x004BC640, 0x004BFC30,
    0x0051CC70, 0x0055E000, 0x004318B0, 0x00431AB0, 0x0043A930, 0x0043A960, 0x00452560, 0x004728D0,
    0x00485A70, 0x00485AA0, 0x00485AF0, 0x004B0E10,
];

/// Body size in bytes (31, 32 or 33), in table order.
pub const R611DN_SIZES: [usize; 28] = [
    31, 31, 31, 31, 31, 31, 31, 31, 31, 31, 31, 31, 32, 32, 32, 32, 32, 32, 33, 33, 33, 33, 33, 33,
    33, 33, 33, 33,
];

/// SHA-256 of the body bytes in every dump (identical 7/7).
pub const R611DN_CODE_SHA256: [&str; 28] = [
    "5dc31add5398ef5bb95e50b6d5278b55feb07aec460046abe3c404868f8f8676",
    "cc1e9048943b9f44b863fa2a892779268d7592f1c8427534423b5843da50eaee",
    "c7e68e43f5889acd37752ef4c9b723561fe8853ee83cd9db039526b58a28496e",
    "f636f7736a81b572a499d3b242835de00ed5c604cb5f6853170d4c62251f98ef",
    "9f1d376f3243d2afc6c361865ef97a12b70b209914a6f1f2aed742fa6609f461",
    "9f1d376f3243d2afc6c361865ef97a12b70b209914a6f1f2aed742fa6609f461",
    "0e5747346f471ed15ef858f28df953cc463dfd22e5eda5215e2466aa5b99d91f",
    "ce08cac0a968c7e1ce74c477945470a3150f256c1f59c010b60d6c0fbae3b9bf",
    "7fdcbf18168d18c4d5a83db716666e2a9baabedd938ad5e44a2830930117230c",
    "464951233b0e3be624dcf23a76e791c691b74d8dc808df666f1b847ac80d2549",
    "1bdf06ce97d66224bbe5b50f0e65546e6f9b314e951ae7f6eed3ea17daa71673",
    "016c32a2a6b3909861f4ab375a267db4a6707f6e97b48c76d66159a6e307e9ef",
    "8a9472e6d26674109f1a1cc0216dd6466f8c7853afe254f2d224c83ef1f6630b",
    "7618e85e3dac5b6549aa427b67f4a28b858812d374f19dddd7e6a3d599408199",
    "c48d04dbd08e1884ae5727cce13eb82d007639f1566dcbe22ffe1db5c0309c02",
    "2fc68f4186317af712d5d44754d65b1a5265154d3d7601c210d51826be3a0bc0",
    "c4072dcffcd1049c3af61b07ec501f962f1072943acd989da61b36a722cc7c55",
    "616d2d89846663f30e62eac0dfb01cb7f447d611c08609d56559efab2ed8ae7e",
    "ee4875e69ab8b93e828490346638d2e61f1c354d4653dbadda2f912b4a0d1b4f",
    "7b88ae810420a589b8d3491bddaf2ac7e27904e445644cbafe4c65f6ad038942",
    "ad50d2c050e4e8829f64370a5e8653ebbe6fa7fcef5ec42df010861b8b1055b8",
    "c16c007eecb46933e7055ff702d1fb08588e4efd1ee3b91ef1e2a66ee55466dc",
    "87d4165712635eacb28ed9a95d89705934ef857221dd172e66957845913f1cdc",
    "d847f28b9b54871581b46296f7510830d4a2901a566bc8dab98965890bdaef6d",
    "35599a7160b014d946bb9272feff9c5815e5eec854f54739c50cd48ac3bb3c8e",
    "4bdb245604e43cf42e8b18c0c45c8b4b2415623636007690ae291951a98973ed",
    "28a9bd53ff17b9d87f9bc6c1207b0baa595c235c648ebe6e3bf0dec07fb313ee",
    "d4829394473a45655693746a253c9e9737df8714a8fef655705f13340498e9f7",
];

/// The dumped body bytes at each EA (pairfinal; identical 7/7).
pub const R611DN_CODE: [&[u8]; 28] = [
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xC6, 0x45, 0xFC, 0x01, 0x8B, 0x45,
        0xF8, 0xE8, 0xBB, 0xFF, 0xFF, 0xFF, 0x88, 0x45, 0xFC, 0x8A, 0x45, 0xFC, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xC6, 0x45, 0xFC, 0x01, 0x8B, 0x45,
        0xF8, 0xE8, 0x8B, 0xFD, 0xFF, 0xFF, 0x88, 0x45, 0xFC, 0x8A, 0x45, 0xFC, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0xF6, 0x05, 0xC0, 0x87, 0x82, 0x00,
        0x01, 0x74, 0x07, 0x8B, 0x45, 0xFC, 0x80, 0x48, 0x08, 0x01, 0x31, 0xC0, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0xF6, 0x05, 0xC0, 0x87, 0x82, 0x00,
        0x01, 0x74, 0x07, 0x8B, 0x45, 0xFC, 0x80, 0x48, 0x08, 0x80, 0x31, 0xC0, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0xF6, 0x05, 0xC0, 0x87, 0x82, 0x00,
        0x01, 0x75, 0x07, 0x8B, 0x45, 0xFC, 0x90, 0x90, 0x90, 0x90, 0x31, 0xC0, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0xF6, 0x05, 0xC0, 0x87, 0x82, 0x00,
        0x01, 0x75, 0x07, 0x8B, 0x45, 0xFC, 0x90, 0x90, 0x90, 0x90, 0x31, 0xC0, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xF8,
        0xC1, 0xE0, 0x08, 0x03, 0x45, 0xFC, 0xFE, 0x80, 0x88, 0x1D, 0x74, 0x00, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0xBD, 0x10, 0xA7, 0x59, 0x00, 0xBB, 0x68, 0xA7, 0x59, 0x00, 0x31,
        0xD2, 0xE8, 0x3B, 0x22, 0x06, 0x00, 0xA3, 0x98, 0x87, 0x82, 0x00, 0x5D, 0x5A, 0x59, 0x5B,
        0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0xC8, 0x87, 0x82, 0x00, 0x00, 0x75, 0x0F, 0xBA, 0x00,
        0x7D, 0x00, 0x00, 0xB8, 0xB4, 0x02, 0x87, 0x00, 0xE8, 0xA0, 0x4C, 0x02, 0x00, 0x5D, 0x5A,
        0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0xC8, 0x87, 0x82, 0x00, 0x00, 0x74, 0x0F, 0xBA, 0x00,
        0x32, 0x00, 0x00, 0xB8, 0xB4, 0x7F, 0x87, 0x00, 0xE8, 0x50, 0x49, 0x02, 0x00, 0x5D, 0x5A,
        0xC3,
    ],
    &[
        0x53, 0x52, 0x89, 0xC2, 0x80, 0x38, 0x00, 0x74, 0x13, 0x31, 0xC0, 0x8A, 0x02, 0xE8, 0x52,
        0xF6, 0xFE, 0xFF, 0x88, 0x02, 0x8A, 0x5A, 0x01, 0x42, 0x84, 0xDB, 0x75, 0xED, 0x5A, 0x5B,
        0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x89, 0xC3, 0xB8, 0xF8, 0xA7, 0x59, 0x00, 0xBA, 0x20, 0xA8, 0x59, 0x00,
        0xE8, 0xD4, 0xFF, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x03, 0x53, 0xFF, 0xD0, 0x5A, 0x59, 0x5B,
        0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xE8, 0x0F, 0x06,
        0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xE8, 0xB4, 0xFF, 0xFF, 0xFF, 0x89, 0xEC,
        0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x31, 0xD2, 0x83, 0x7D, 0xFC,
        0x00, 0x74, 0x03, 0x8B, 0x55, 0xFC, 0x89, 0x15, 0x18, 0x6C, 0x72, 0x00, 0x89, 0xEC, 0x5D,
        0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x14, 0x89, 0x45, 0xEC, 0x31, 0xD2, 0x89, 0x55, 0xF8,
        0x89, 0x55, 0xFC, 0x89, 0x55, 0xF4, 0x8B, 0x45, 0xEC, 0x89, 0x45, 0xF0, 0x89, 0xEC, 0x5D,
        0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xFC,
        0xE8, 0xEC, 0xFE, 0xFF, 0xFF, 0x8B, 0x45, 0xF8, 0xE8, 0xB4, 0xFE, 0xFF, 0xFF, 0x89, 0xEC,
        0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xBA, 0x10, 0x00, 0x00, 0x00, 0xB8, 0x54, 0x54, 0x85, 0x00, 0xE8,
        0x09, 0xB0, 0x02, 0x00, 0xC7, 0x05, 0x60, 0x54, 0x85, 0x00, 0x20, 0x00, 0x00, 0x00, 0x5D,
        0x5A, 0xC3,
    ],
    &[
        0x51, 0x56, 0x89, 0xC6, 0xE8, 0x37, 0x9C, 0x00, 0x00, 0x89, 0xC1, 0xB8, 0x04, 0x00, 0x00,
        0x00, 0xE8, 0xCB, 0xEF, 0xFF, 0xFF, 0x89, 0x70, 0x18, 0xE8, 0xB3, 0xF0, 0xFF, 0xFF, 0x5E,
        0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x83, 0x78, 0x28,
        0x00, 0x75, 0x09, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x31, 0xC0, 0x89,
        0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0xE8, 0x65, 0xFD, 0xFF, 0xFF, 0x89, 0x45, 0xFC, 0x83,
        0x7D, 0xFC, 0x00, 0x75, 0x06, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45, 0xFC, 0x89,
        0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xFC,
        0x50, 0x8B, 0x45, 0xF8, 0x68, 0x00, 0x00, 0x80, 0xBE, 0xE8, 0xF3, 0xC9, 0x10, 0x00, 0x89,
        0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x45, 0xFC,
        0x50, 0x8B, 0x45, 0xF8, 0x68, 0x00, 0x00, 0x80, 0x3E, 0xE8, 0xC3, 0xC9, 0x10, 0x00, 0x89,
        0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x89, 0x5D, 0xFC,
        0x8B, 0x5D, 0xFC, 0x8B, 0x55, 0xF8, 0x8B, 0x45, 0xF4, 0xE8, 0x03, 0xFF, 0xFF, 0xFF, 0x89,
        0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xE8, 0x0F, 0x0C,
        0x00, 0x00, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x80, 0x20, 0x03, 0x00, 0x00, 0x89,
        0xEC, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xB8, 0xB1, 0x62, 0x59, 0x00, 0xBA, 0x03, 0x00, 0x00, 0x00, 0xE8,
        0x7D, 0x0A, 0x00, 0x00, 0x89, 0x15, 0xA0, 0x73, 0x72, 0x00, 0xE8, 0x32, 0x06, 0x00, 0x00,
        0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xB8, 0xB5, 0x62, 0x59, 0x00, 0xBA, 0x02, 0x00, 0x00, 0x00, 0xE8,
        0x4D, 0x0A, 0x00, 0x00, 0x89, 0x15, 0xA0, 0x73, 0x72, 0x00, 0xE8, 0x02, 0x06, 0x00, 0x00,
        0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0xB8, 0xBD, 0x62, 0x59, 0x00, 0xBA, 0x01, 0x00, 0x00, 0x00, 0xE8,
        0xFD, 0x09, 0x00, 0x00, 0x89, 0x15, 0xA0, 0x73, 0x72, 0x00, 0xE8, 0xB2, 0x05, 0x00, 0x00,
        0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xF6, 0x40, 0x0B,
        0x80, 0x74, 0x09, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x31, 0xC0, 0x89,
        0xEC, 0x5D, 0xC3,
    ],
];

/// Direct `call rel32` targets found in each body (raw 0xE8 scan; exact for these 28).
pub const R611DN_CALLS: [&[u32]; 28] = [
    &[0x0047FC70],
    &[0x0047FC70],
    &[],
    &[],
    &[],
    &[],
    &[],
    &[0x005669F0],
    &[0x00547C8C],
    &[0x00547C8C],
    &[0x00551620],
    &[0x005668FC],
    &[0x00473450, 0x00472E00],
    &[],
    &[],
    &[0x004BFB30, 0x004BFB00],
    &[0x00547C8C],
    &[0x00567C40, 0x0055CFE0, 0x0055D0D0],
    &[],
    &[0x00431820],
    &[0x00547340],
    &[0x00547340],
    &[0x00452480],
    &[0x004734F0],
    &[0x00486500, 0x004860C0],
    &[0x00486500, 0x004860C0],
    &[0x00486500, 0x004860C0],
    &[],
];

// ---------------------------------------------------------------------------
// Dump-observed globals, seven values in R611DN_DUMPS order.
// ---------------------------------------------------------------------------

/// byte[0x8287C0] is 8 in all seven dumps (its LSB is 0).
pub const R611DN_8287C0_BYTE: [u8; 7] = [8, 8, 8, 8, 8, 8, 8];
pub const R611DN_8287C8: [u32; 7] = [1; 7];
pub const R611DN_828798: [u32; 7] = [0; 7];
pub const R611DN_726C18: [u32; 7] = [0; 7];
pub const R611DN_855460: [u32; 7] = [32, 32, 32, 32, 32, 0, 32];
pub const R611DN_7273A0: [u32; 7] = [0; 7];
pub const R611DN_741CB0: [u32; 7] = [49, 49, 49, 49, 49, 0, 50];
pub const R611DN_741CB4: [u32; 7] = [
    0xFF9696C8, 0xFF9696C8, 0xFF9696C8, 0xFF9696C8, 0xFF9696C8, 0x00000000, 0xFF9696C8,
];
pub const R611DN_8287D0: [u32; 7] = [1; 7];
pub const R611DN_5C6240: [u32; 7] = [64; 7];

/// Count of nonzero bytes in the 64 KiB table at 0x00741D88, per dump.
pub const R611DN_741D88_NONZERO: [u32; 7] = [1633, 1467, 1468, 1843, 1857, 0, 1472];
/// Byte at 0x00741D88 + 0x100 per dump (the first nonzero index in six dumps).
pub const R611DN_741D88_BYTE_0100: [u8; 7] = [2, 2, 4, 2, 2, 0, 2];

/// pairfinal lookup chain for sub_472E30: index -> 0x68A15C[index] -> 0x68A094[v] object.
pub const R611DN_472E30_INPUTS: [u32; 2] = [1, 20];
pub const R611DN_472E30_LOOKUP: [u32; 2] = [7, 17];
pub const R611DN_472E30_OBJ: [u32; 2] = [0x052F2A60, 0x052F8C28];
pub const R611DN_472E30_FIELD378: [u32; 2] = [0x3AA2, 0x4013];

/// pairfinal object 0x052EF880 from 0x68A094[0], fields read by 4318B0 / 4728D0 / 4B0E10.
pub const R611DN_OBJ0: u32 = 0x052EF880;
pub const R611DN_OBJ0_FIELD28: u32 = 0;
pub const R611DN_OBJ0_BYTE_B: u8 = 5;
pub const R611DN_OBJ0_FIELD320: u32 = 7;
pub const R611DN_OBJ0_FIELD378: u32 = 0x3802;

/// 7/7 dump bytes at the two zeroed objects passed to sub_547C8C.
pub const R611DN_8702B4_32: [u8; 32] = [0; 32];
pub const R611DN_877FB4_32: [u8; 32] = [0; 32];

/// 7/7 dump strings referenced by the bodies (NUL-terminated, identical in all dumps).
pub const R611DN_S_NFS4: &[u8] = b"NFS4";
pub const R611DN_S_VARIANT: &[u8] = b"Variant";
pub const R611DN_S_KERNEL32: &[u8] = b"KERNEL32.DLL";
pub const R611DN_S_SETDLLDIR: &[u8] = b"SetDllDirectoryA";
pub const R611DN_S_TRN: &[u8] = b"trn";
pub const R611DN_S_KOT: &[u8] = b"kot";
pub const R611DN_S_GST: &[u8] = b"gst";

/// Float immediates pushed by sub_43A930 / sub_43A960 (raw bits).
pub const R611DN_PUSH_BE800000: u32 = 0xBE800000; // -0.25f32
pub const R611DN_PUSH_3E800000: u32 = 0x3E800000; //  0.25f32

/// Decode every `E8 rel32` byte pattern in a dumped body to an absolute target.
pub fn r611dn_call_targets(code: &[u8], ea: u32) -> Vec<u32> {
    let mut out = Vec::new();
    if code.len() < 5 {
        return out;
    }
    for i in 0..=code.len() - 5 {
        if code[i] == 0xE8 {
            let rel = i32::from_le_bytes([code[i + 1], code[i + 2], code[i + 3], code[i + 4]]);
            out.push(ea.wrapping_add(i as u32 + 5).wrapping_add(rel as u32));
        }
    }
    out
}

// ===========================================================================
// Function bodies
// ===========================================================================

/// `sub_47FCA0` @ 0x0047FCA0: returns sub_47FC70(a1); the callee accepts 0x20..=0xFF.
pub fn r611dn_47fca0(a1: i32, callee: impl FnOnce(i32) -> bool) -> bool {
    callee(a1)
}

/// `sub_47FED0` @ 0x0047FED0: returns sub_47FC70(a1); identical to sub_47FCA0.
pub fn r611dn_47fed0(a1: i32, callee: impl FnOnce(i32) -> bool) -> bool {
    callee(a1)
}

/// `sub_47FC70` @ 0x0047FC70 (callee of both wrappers): true iff 0x20 <= a1 <= 0xFF.
pub fn r611dn_47fc70_range(a1: i32) -> bool {
    (0x20..=0xFF).contains(&a1)
}

/// `sub_4875D0` @ 0x004875D0: if byte[0x8287C0]&1 then byte[a1+8] |= 1; returns 0.
pub fn r611dn_4875d0(object: &mut [u8], flag: u8) -> i32 {
    if flag & 1 != 0 {
        object[8] |= 1;
    }
    0
}

/// `sub_4875F0` @ 0x004875F0: if byte[0x8287C0]&1 then byte[a1+8] |= 0x80; returns 0.
pub fn r611dn_4875f0(object: &mut [u8], flag: u8) -> i32 {
    if flag & 1 != 0 {
        object[8] |= 0x80;
    }
    0
}

/// `sub_487630` @ 0x00487630: the conditional `or [eax+8], 1` is four NOPs in all
/// seven dumps (0x00487645..48 = 90 90 90 90); only `test byte[0x8287C0],1` remains.
pub fn r611dn_487630(_object: &mut [u8], _flag: u8) -> i32 {
    0
}

/// `sub_487650` @ 0x00487650: byte-identical to sub_487630 in all seven dumps;
/// the conditional `or [eax+8], 0x80` is likewise four NOPs. Returns 0, no store.
pub fn r611dn_487650(_object: &mut [u8], _flag: u8) -> i32 {
    0
}

/// `sub_4C2D50` @ 0x004C2D50: index = (a1<<8)+a2 (32-bit); byte[0x741D88+index] += 1;
/// returns index in EAX.
pub fn r611dn_4c2d50(a1: u32, a2: u32, table: &mut [u8]) -> u32 {
    let index = a1.wrapping_shl(8).wrapping_add(a2);
    let slot = &mut table[index as usize];
    *slot = slot.wrapping_add(1);
    index
}

/// `sub_5047A0` @ 0x005047A0: calls sub_5669F0 with EBP="NFS4" (0x59A710),
/// EBX="Variant" (0x59A768), EDX=0; stores EAX into dword_828798 and returns it.
pub fn r611dn_5047a0(callee: impl FnOnce(u32, u32, u32) -> u32, dword_828798: &mut u32) -> u32 {
    let result = callee(0x0059_A710, 0x0059_A768, 0);
    *dword_828798 = result;
    result
}

/// `sub_522FD0` @ 0x00522FD0: if dword_8287C8 == 0 then
/// sub_547C8C(0x8702B4, 0x7D00=32000); otherwise EAX (a1) is returned untouched.
pub fn r611dn_522fd0(this_: u32, flag: u32, callee: impl FnOnce(u32, u32) -> u32) -> u32 {
    if flag == 0 {
        callee(0x0087_02B4, 0x7D00)
    } else {
        this_
    }
}

/// `sub_523320` @ 0x00523320: if dword_8287C8 != 0 then
/// sub_547C8C(0x877FB4, 0x3200=12800); otherwise EAX (a1) is returned untouched.
pub fn r611dn_523320(this_: u32, flag: u32, callee: impl FnOnce(u32, u32) -> u32) -> u32 {
    if flag != 0 {
        callee(0x0087_7FB4, 0x3200)
    } else {
        this_
    }
}

/// `sub_551620` @ 0x00551620 (toupper_ callee): if 0x61 <= c <= 0x7A then c - 0x20.
pub fn r611dn_toupper(c: u32) -> u32 {
    if (0x61..=0x7A).contains(&c) {
        c - 0x20
    } else {
        c
    }
}

/// `sub_561FBC` @ 0x00561FBC: walks EDX from EAX until a NUL byte, replacing each
/// byte by toupper_(byte) in place. EAX returns the last toupper result, or a1
/// when the first byte is already NUL.
pub fn r611dn_561fbc(a1: u32, mem: &mut [u8]) -> u32 {
    let mut edx = 0usize;
    let mut eax = a1;
    if mem[0] != 0 {
        loop {
            eax = r611dn_toupper(mem[edx] as u32);
            mem[edx] = eax as u8;
            let bl = mem[edx + 1];
            edx += 1;
            if bl == 0 {
                break;
            }
        }
    }
    eax
}

/// `sub_566914` @ 0x00566914: resolves ("KERNEL32.DLL", "SetDllDirectoryA") through
/// sub_5668FC; if non-null calls it with a1 and returns its BOOL, else returns 0.
pub fn r611dn_566914(
    a1: u32,
    lookup: impl FnOnce(u32, u32) -> Option<u32>,
    invoke: impl FnOnce(u32, u32) -> u32,
) -> u32 {
    match lookup(0x0059_A7F8, 0x0059_A820) {
        Some(proc_) => invoke(proc_, a1),
        None => 0,
    }
}

/// `sub_472E30` @ 0x00472E30: v = sub_473450(a1); returns sub_472E00(v), which is
/// object = sub_4734F0(v); (*(u32*)(object + 0x378) & 1).
pub fn r611dn_472e30(
    a1: u32,
    lookup: impl FnOnce(u32) -> u32,
    resolve: impl FnOnce(u32) -> u32,
    read_field: impl FnOnce(u32) -> u32,
) -> u32 {
    let v = lookup(a1);
    let object = resolve(v);
    read_field(object) & 1
}

/// `sub_4820C0` @ 0x004820C0: dword_726C18 = a1 ? a1 : 0; returns a1 in EAX.
pub fn r611dn_4820c0(a1: u32, dword_726c18: &mut u32) -> u32 {
    let v = if a1 != 0 { a1 } else { 0 };
    *dword_726c18 = v;
    a1
}

/// `sub_4BC640` @ 0x004BC640: only clears four stack locals and stores a1 to a
/// fifth; EAX is never rewritten, so the caller sees a1 returned.
pub fn r611dn_4bc640(a1: u32) -> u32 {
    a1
}

/// `sub_4BFC30` @ 0x004BFC30: calls sub_4BFB30(a2), then returns sub_4BFB00(a1).
pub fn r611dn_4bfc30(
    a1: u32,
    a2: u32,
    first_4bfb30: impl FnOnce(u32),
    second_4bfb00: impl FnOnce(u32) -> i32,
) -> i32 {
    first_4bfb30(a2);
    second_4bfb00(a1)
}

/// `sub_51CC70` @ 0x0051CC70: result = sub_547C8C(0x855454, 0x10=16);
/// dword_855460 = 0x20=32; returns result.
pub fn r611dn_51cc70(callee: impl FnOnce(u32, u32) -> i32, dword_855460: &mut u32) -> i32 {
    let result = callee(0x0085_5454, 0x10);
    *dword_855460 = 0x20;
    result
}

/// `sub_55E000` @ 0x0055E000: ecx = sub_567C40(a1); v = sub_55CFE0(4, a2, ecx, a4);
/// *(u32*)(v + 0x18) = a1; return sub_55D0D0(v).
pub fn r611dn_55e000(
    a1: u32,
    a2: u32,
    a4: u32,
    plib: impl FnOnce(u32) -> u32,
    alloc: impl FnOnce(u32, u32, u32, u32) -> u32,
    write_field_18: impl FnOnce(u32, u32),
    finish: impl FnOnce(u32) -> i32,
) -> i32 {
    let ecx = plib(a1);
    let v = alloc(4, a2, ecx, a4);
    write_field_18(v, a1);
    finish(v)
}

/// `sub_4318B0` @ 0x004318B0: returns (*(u32*)(a1 + 0x28) == 0) as a BOOL.
pub fn r611dn_4318b0(a1: u32, read_u32: impl FnOnce(u32) -> u32) -> u32 {
    u32::from(read_u32(a1.wrapping_add(0x28)) == 0)
}

/// `sub_431AB0` @ 0x00431AB0: v = sub_431820(this); return v != 0 ? v : 0.
pub fn r611dn_431ab0(this: u32, callee: impl FnOnce(u32) -> u32) -> u32 {
    let v = callee(this);
    if v != 0 {
        v
    } else {
        0
    }
}

/// `sub_43A930` @ 0x0043A930: pushes a2, then 0xBE800000 (-0.25f32), EAX=a1;
/// calls sub_547340(a1, -0.25f32, a2).
pub fn r611dn_43a930(a1: u32, a2: u32, callee: impl FnOnce(u32, f32, u32) -> i32) -> i32 {
    callee(a1, f32::from_bits(R611DN_PUSH_BE800000), a2)
}

/// `sub_43A960` @ 0x0043A960: same as sub_43A930 with 0x3E800000 (+0.25f32).
pub fn r611dn_43a960(a1: u32, a2: u32, callee: impl FnOnce(u32, f32, u32) -> i32) -> i32 {
    callee(a1, f32::from_bits(R611DN_PUSH_3E800000), a2)
}

/// `sub_452560` @ 0x00452560: forwards the four register args (eax,edx,ecx,ebx)
/// to sub_452480 and returns its EAX.
pub fn r611dn_452560(
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    callee: impl FnOnce(u32, u32, u32, u32) -> i32,
) -> i32 {
    callee(a1, a2, a3, a4)
}

/// `sub_4728D0` @ 0x004728D0: returns *(u32*)(sub_4734F0(a1) + 0x320).
pub fn r611dn_4728d0(
    a1: u32,
    resolve: impl FnOnce(u32) -> u32,
    read_word: impl FnOnce(u32) -> u32,
) -> u32 {
    let object = resolve(a1);
    read_word(object.wrapping_add(0x320))
}

/// `sub_485A70` @ 0x00485A70: EAX="trn" (0x5962B1), EDX=3; call 486500 (which
/// preserves EDX via push/pop); dword_7273A0 = EDX = 3; return 4860C0().
pub fn r611dn_485a70(
    call_486500: impl FnOnce(u32, u32) -> u32,
    dword_7273a0: &mut u32,
    call_4860c0: impl FnOnce() -> i32,
) -> i32 {
    let edx = call_486500(0x0059_62B1, 3);
    *dword_7273a0 = edx;
    call_4860c0()
}

/// `sub_485AA0` @ 0x00485AA0: EAX="kot" (0x5962B5), EDX=2; call 486500;
/// dword_7273A0 = 2; return 4860C0().
pub fn r611dn_485aa0(
    call_486500: impl FnOnce(u32, u32) -> u32,
    dword_7273a0: &mut u32,
    call_4860c0: impl FnOnce() -> i32,
) -> i32 {
    let edx = call_486500(0x0059_62B5, 2);
    *dword_7273a0 = edx;
    call_4860c0()
}

/// `sub_485AF0` @ 0x00485AF0: EAX="gst" (0x5962BD), EDX=1; call 486500;
/// dword_7273A0 = 1; return 4860C0().
pub fn r611dn_485af0(
    call_486500: impl FnOnce(u32, u32) -> u32,
    dword_7273a0: &mut u32,
    call_4860c0: impl FnOnce() -> i32,
) -> i32 {
    let edx = call_486500(0x0059_62BD, 1);
    *dword_7273a0 = edx;
    call_4860c0()
}

/// `sub_4B0E10` @ 0x004B0E10: returns (*(u8*)(a1 + 0xB) & 0x80) != 0 as a BOOL.
pub fn r611dn_4b0e10(a1: u32, read_u8: impl FnOnce(u32) -> u8) -> u32 {
    u32::from(read_u8(a1.wrapping_add(0x0B)) & 0x80 != 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn r611dn_code_bytes_and_call_targets_match_dump() {
        assert_eq!(R611DN_EAS.len(), 28);
        assert_eq!(R611DN_SIZES.len(), 28);
        assert_eq!(R611DN_CODE.len(), 28);
        assert_eq!(R611DN_CODE_SHA256.len(), 28);
        assert_eq!(R611DN_CALLS.len(), 28);
        assert_eq!(R611DN_EAS[0], 0x0047_FCA0);
        assert_eq!(R611DN_EAS[27], 0x004B_0E10);
        for i in 0..28 {
            assert_eq!(R611DN_CODE[i].len(), R611DN_SIZES[i], "size {i}");
            assert_eq!(R611DN_CODE[i].last(), Some(&0xC3), "ret {i}");
            assert_eq!(R611DN_CODE_SHA256[i].len(), 64, "sha len {i}");
            let got = r611dn_call_targets(R611DN_CODE[i], R611DN_EAS[i]);
            assert_eq!(got.as_slice(), R611DN_CALLS[i], "call targets {i}");
        }
        assert_eq!(
            R611DN_CODE_SHA256[0],
            "5dc31add5398ef5bb95e50b6d5278b55feb07aec460046abe3c404868f8f8676"
        );
        assert_eq!(
            R611DN_CODE_SHA256[4],
            "9f1d376f3243d2afc6c361865ef97a12b70b209914a6f1f2aed742fa6609f461"
        );
        // sub_487630 and sub_487650 are byte-identical; the decompiled OR is four NOPs.
        assert_eq!(R611DN_CODE[4], R611DN_CODE[5]);
        assert_eq!(&R611DN_CODE[4][0x15..0x19], &[0x90u8, 0x90, 0x90, 0x90][..]);
        // sub_43A930 / sub_43A960 push 0xBE800000 / 0x3E800000.
        assert!(R611DN_CODE[20]
            .windows(5)
            .any(|w| w == [0x68, 0x00, 0x00, 0x80, 0xBE].as_slice()));
        assert!(R611DN_CODE[21]
            .windows(5)
            .any(|w| w == [0x68, 0x00, 0x00, 0x80, 0x3E].as_slice()));
    }

    #[test]
    fn r611dn_47fca0_forwards_to_47fc70_range() {
        assert_eq!(R611DN_CALLS[0], &[0x0047_FC70]);
        assert_eq!(R611DN_CALLS[1], &[0x0047_FC70]);
        assert!(r611dn_47fca0(0x20, r611dn_47fc70_range));
        assert!(!r611dn_47fca0(0x1F, r611dn_47fc70_range));
        assert!(r611dn_47fca0(0xFF, r611dn_47fc70_range));
        assert!(!r611dn_47fca0(0x100, r611dn_47fc70_range));
        let seen = Cell::new(0i32);
        let got = r611dn_47fca0(0x1234, |v| {
            seen.set(v);
            true
        });
        assert_eq!((seen.get(), got), (0x1234, true));
    }

    #[test]
    fn r611dn_47fed0_forwards_to_47fc70_range() {
        assert_eq!(R611DN_CALLS[1], &[0x0047_FC70]);
        assert_eq!(
            R611DN_CODE_SHA256[1],
            "cc1e9048943b9f44b863fa2a892779268d7592f1c8427534423b5843da50eaee"
        );
        for a1 in [0x1F, 0x20, 0x7F, 0xFF, 0x100] {
            assert_eq!(
                r611dn_47fed0(a1, r611dn_47fc70_range),
                (0x20..=0xFF).contains(&a1)
            );
        }
    }

    #[test]
    fn r611dn_4875d0_ors_bit0_only_when_8287c0_lsb_set() {
        assert_eq!(R611DN_8287C0_BYTE, [8, 8, 8, 8, 8, 8, 8]);
        for &flag in &R611DN_8287C0_BYTE {
            let mut object = [0u8; 9];
            assert_eq!(r611dn_4875d0(&mut object, flag), 0);
            assert_eq!(object[8], 0, "8 & 1 == 0 in all seven dumps");
        }
        let mut object = [0u8; 9];
        assert_eq!(r611dn_4875d0(&mut object, 9), 0);
        assert_eq!(object[8], 1);
        let mut object = [0x80u8; 9];
        assert_eq!(r611dn_4875d0(&mut object, 9), 0);
        assert_eq!(object[8], 0x81);
    }

    #[test]
    fn r611dn_4875f0_ors_bit7_only_when_8287c0_lsb_set() {
        assert_eq!(R611DN_8287C0_BYTE, [8, 8, 8, 8, 8, 8, 8]);
        for &flag in &R611DN_8287C0_BYTE {
            let mut object = [0u8; 9];
            assert_eq!(r611dn_4875f0(&mut object, flag), 0);
            assert_eq!(object[8], 0, "8 & 1 == 0 in all seven dumps");
        }
        let mut object = [0u8; 9];
        assert_eq!(r611dn_4875f0(&mut object, 9), 0);
        assert_eq!(object[8], 0x80);
        let mut object = [0x01u8; 9];
        assert_eq!(r611dn_4875f0(&mut object, 9), 0);
        assert_eq!(object[8], 0x81);
    }

    #[test]
    fn r611dn_487630_nop_body_returns_zero_without_store() {
        assert!(R611DN_CALLS[4].is_empty());
        for flag in [0u8, 1, 8, 9, 0xFF] {
            let mut object = [0u8; 9];
            assert_eq!(r611dn_487630(&mut object, flag), 0);
            assert_eq!(object, [0u8; 9], "no store with flag {flag}");
        }
    }

    #[test]
    fn r611dn_487650_nop_body_returns_zero_without_store() {
        assert!(R611DN_CALLS[5].is_empty());
        assert_eq!(R611DN_CODE[4], R611DN_CODE[5]);
        for flag in [0u8, 1, 8, 9, 0xFF] {
            let mut object = [0u8; 9];
            assert_eq!(r611dn_487650(&mut object, flag), 0);
            assert_eq!(object, [0u8; 9], "no store with flag {flag}");
        }
    }

    #[test]
    fn r611dn_4c2d50_increments_indexed_table_byte() {
        assert_eq!(
            R611DN_741D88_NONZERO,
            [1633, 1467, 1468, 1843, 1857, 0, 1472]
        );
        assert_eq!(R611DN_741D88_BYTE_0100, [2, 2, 4, 2, 2, 0, 2]);
        let mut table = vec![0u8; 0x10000];
        table[0x100] = R611DN_741D88_BYTE_0100[0];
        assert_eq!(r611dn_4c2d50(1, 0, &mut table), 0x100);
        assert_eq!(table[0x100], 3);
        assert_eq!(r611dn_4c2d50(0x12, 0x34, &mut table), 0x1234);
        assert_eq!(table[0x1234], 1);
        table[0x1234] = 0xFF;
        assert_eq!(r611dn_4c2d50(0x12, 0x34, &mut table), 0x1234);
        assert_eq!(table[0x1234], 0);
        // The 32-bit shl drops the top byte: 0x0100_0000 << 8 == 0.
        let mut wrap = vec![0u8; 0x10000];
        assert_eq!(r611dn_4c2d50(0x0100_0000, 0, &mut wrap), 0);
        assert_eq!(wrap[0], 1);
    }

    #[test]
    fn r611dn_5047a0_reads_nfs4_variant_into_828798() {
        assert_eq!(R611DN_CALLS[7], &[0x0056_69F0]);
        assert_eq!(R611DN_S_NFS4, b"NFS4");
        assert_eq!(R611DN_S_VARIANT, b"Variant");
        assert_eq!(R611DN_828798, [0; 7]);
        let seen = Cell::new((0u32, 0u32, 0u32));
        let mut dst = R611DN_828798[0];
        let got = r611dn_5047a0(
            |section, key, default| {
                seen.set((section, key, default));
                0x1357_2468
            },
            &mut dst,
        );
        assert_eq!(seen.get(), (0x0059_A710, 0x0059_A768, 0));
        assert_eq!((got, dst), (0x1357_2468, 0x1357_2468));
    }

    #[test]
    fn r611dn_522fd0_skips_547c8c_when_8287c8_nonzero() {
        assert_eq!(R611DN_CALLS[8], &[0x0054_7C8C]);
        assert_eq!(R611DN_8287C8, [1; 7]);
        let called = Cell::new(false);
        for &flag in &R611DN_8287C8 {
            let got = r611dn_522fd0(0xCAFE_BABE, flag, |_, _| {
                called.set(true);
                0
            });
            assert_eq!(got, 0xCAFE_BABE);
        }
        assert!(!called.get());
        assert_eq!(R611DN_8702B4_32, [0u8; 32]);
        let got = r611dn_522fd0(0, 0, |base, count| {
            assert_eq!((base, count), (0x0087_02B4, 32000));
            0x99
        });
        assert_eq!(got, 0x99);
    }

    #[test]
    fn r611dn_523320_calls_547c8c_12800_when_8287c8_nonzero() {
        assert_eq!(R611DN_CALLS[9], &[0x0054_7C8C]);
        assert_eq!(R611DN_8287C8, [1; 7]);
        assert_eq!(R611DN_877FB4_32, [0u8; 32]);
        for &flag in &R611DN_8287C8 {
            let got = r611dn_523320(0xCAFE_BABE, flag, |base, count| {
                assert_eq!((base, count), (0x0087_7FB4, 12800));
                0x4242
            });
            assert_eq!(got, 0x4242);
        }
        let got = r611dn_523320(0xCAFE_BABE, 0, |_, _| panic!("must not call"));
        assert_eq!(got, 0xCAFE_BABE);
    }

    #[test]
    fn r611dn_561fbc_uppercases_in_place_via_toupper() {
        assert_eq!(R611DN_CALLS[10], &[0x0055_1620]);
        let mut s = *b"aBc!def\0";
        let ret = r611dn_561fbc(0x1000, &mut s);
        assert_eq!(&s, b"ABC!DEF\0");
        assert_eq!(ret, b'F' as u32);
        let mut empty = *b"\0";
        assert_eq!(r611dn_561fbc(0x1234, &mut empty), 0x1234);
        assert_eq!(empty, [0u8]);
        let mut one = *b"a\0";
        assert_eq!(r611dn_561fbc(0, &mut one), 0x41);
        assert_eq!(one, *b"A\0");
        for c in 0u32..=255 {
            let want = if (0x61..=0x7A).contains(&c) {
                c - 0x20
            } else {
                c
            };
            assert_eq!(r611dn_toupper(c), want);
        }
    }

    #[test]
    fn r611dn_566914_resolves_and_calls_setdlldirectorya() {
        assert_eq!(R611DN_CALLS[11], &[0x0056_68FC]);
        assert_eq!(R611DN_S_KERNEL32, b"KERNEL32.DLL");
        assert_eq!(R611DN_S_SETDLLDIR, b"SetDllDirectoryA");
        let seen = Cell::new((0u32, 0u32));
        let got = r611dn_566914(
            0x1234,
            |dll, name| {
                seen.set((dll, name));
                None
            },
            |_, _| panic!("unresolved must not invoke"),
        );
        assert_eq!(got, 0);
        assert_eq!(seen.get(), (0x0059_A7F8, 0x0059_A820));
        let invoked = Cell::new((0u32, 0u32));
        let got = r611dn_566914(
            0x1234,
            |_, _| Some(0x5555_AAAA),
            |proc_, arg| {
                invoked.set((proc_, arg));
                1
            },
        );
        assert_eq!(got, 1);
        assert_eq!(invoked.get(), (0x5555_AAAA, 0x1234));
    }

    #[test]
    fn r611dn_472e30_resolves_index_then_reads_field_378_bit0() {
        assert_eq!(R611DN_CALLS[12], &[0x0047_3450, 0x0047_2E00]);
        assert_eq!(R611DN_472E30_INPUTS, [1, 20]);
        assert_eq!(R611DN_472E30_LOOKUP, [7, 17]);
        assert_eq!(R611DN_472E30_OBJ, [0x052F_2A60, 0x052F_8C28]);
        assert_eq!(R611DN_472E30_FIELD378, [0x3AA2, 0x4013]);
        let lookup = |i: u32| match i {
            1 => 7,
            20 => 17,
            _ => panic!("unexpected index"),
        };
        let resolve = |v: u32| match v {
            7 => 0x052F_2A60,
            17 => 0x052F_8C28,
            _ => panic!("unexpected index"),
        };
        let read = |o: u32| match o {
            0x052F_2A60 => 0x3AA2,
            0x052F_8C28 => 0x4013,
            _ => panic!("unexpected object"),
        };
        assert_eq!(r611dn_472e30(1, lookup, resolve, read), 0);
        assert_eq!(r611dn_472e30(20, lookup, resolve, read), 1);
    }

    #[test]
    fn r611dn_4820c0_stores_nonzero_or_zero_into_726c18() {
        assert!(R611DN_CALLS[13].is_empty());
        assert_eq!(R611DN_726C18, [0; 7]);
        let mut dst = R611DN_726C18[0];
        assert_eq!(r611dn_4820c0(0, &mut dst), 0);
        assert_eq!(dst, 0);
        let mut dst = R611DN_726C18[0];
        assert_eq!(r611dn_4820c0(0xDEAD_BEEF, &mut dst), 0xDEAD_BEEF);
        assert_eq!(dst, 0xDEAD_BEEF);
    }

    #[test]
    fn r611dn_4bc640_only_clears_stack_and_passes_eax_through() {
        assert!(R611DN_CALLS[14].is_empty());
        assert_eq!(R611DN_SIZES[14], 32);
        for &v in &[0u32, 1, 0xCAFE_BABE, u32::MAX] {
            assert_eq!(r611dn_4bc640(v), v);
        }
    }

    #[test]
    fn r611dn_4bfc30_calls_4bfb30_a2_then_4bfb00_a1() {
        assert_eq!(R611DN_CALLS[15], &[0x004B_FB30, 0x004B_FB00]);
        assert_eq!(R611DN_8287D0, [1; 7]);
        assert_eq!(R611DN_741CB0, [49, 49, 49, 49, 49, 0, 50]);
        assert_eq!(
            R611DN_741CB4,
            [
                0xFF96_96C8,
                0xFF96_96C8,
                0xFF96_96C8,
                0xFF96_96C8,
                0xFF96_96C8,
                0,
                0xFF96_96C8
            ]
        );
        let seen = RefCell::new(Vec::<(&str, u32)>::new());
        let got = r611dn_4bfc30(
            0x1111,
            0x2222,
            |v| seen.borrow_mut().push(("first", v)),
            |v| {
                seen.borrow_mut().push(("second", v));
                0x77
            },
        );
        assert_eq!(got, 0x77);
        assert_eq!(*seen.borrow(), vec![("first", 0x2222), ("second", 0x1111)]);
    }

    #[test]
    fn r611dn_51cc70_sets_855460_to_32_and_forwards_547c8c() {
        assert_eq!(R611DN_CALLS[16], &[0x0054_7C8C]);
        assert_eq!(R611DN_855460, [32, 32, 32, 32, 32, 0, 32]);
        for (i, &initial) in R611DN_855460.iter().enumerate() {
            let mut slot = initial;
            let seen = Cell::new((0u32, 0u32));
            let got = r611dn_51cc70(
                |base, count| {
                    seen.set((base, count));
                    0x1357_2468i32 + i as i32
                },
                &mut slot,
            );
            assert_eq!(seen.get(), (0x0085_5454, 16));
            assert_eq!(slot, 32);
            assert_eq!(got, 0x1357_2468i32 + i as i32);
        }
    }

    #[test]
    fn r611dn_55e000_chains_567c40_55cfe0_store_55d0d0() {
        assert_eq!(R611DN_CALLS[17], &[0x0056_7C40, 0x0055_CFE0, 0x0055_D0D0]);
        assert_eq!(R611DN_5C6240, [64; 7]);
        let log = RefCell::new(Vec::<&str>::new());
        let got = r611dn_55e000(
            0xAAAA,
            0xBBBB,
            0xCCCC,
            |a1| {
                log.borrow_mut().push("plib");
                assert_eq!(a1, 0xAAAA);
                0xDDDD
            },
            |eax, edx, ecx, ebx| {
                log.borrow_mut().push("alloc");
                assert_eq!((eax, edx, ecx, ebx), (4, 0xBBBB, 0xDDDD, 0xCCCC));
                0xEEEE
            },
            |obj, value| {
                log.borrow_mut().push("store");
                assert_eq!((obj, value), (0xEEEE, 0xAAAA));
            },
            |obj| {
                log.borrow_mut().push("finish");
                assert_eq!(obj, 0xEEEE);
                0x7777
            },
        );
        assert_eq!(got, 0x7777);
        assert_eq!(*log.borrow(), vec!["plib", "alloc", "store", "finish"]);
    }

    #[test]
    fn r611dn_4318b0_returns_one_iff_field_28_is_zero() {
        assert!(R611DN_CALLS[18].is_empty());
        assert_eq!(R611DN_OBJ0_FIELD28, 0);
        assert_eq!(R611DN_OBJ0, 0x052E_F880);
        assert_eq!(
            r611dn_4318b0(R611DN_OBJ0, |addr| {
                assert_eq!(addr, R611DN_OBJ0 + 0x28);
                R611DN_OBJ0_FIELD28
            }),
            1
        );
        assert_eq!(r611dn_4318b0(0, |_| 0), 1);
        assert_eq!(r611dn_4318b0(0, |_| 1), 0);
        assert_eq!(r611dn_4318b0(0, |_| 0x8000_0001), 0);
    }

    #[test]
    fn r611dn_431ab0_returns_431820_result_or_zero() {
        assert_eq!(R611DN_CALLS[19], &[0x0043_1820]);
        let seen = Cell::new(0u32);
        let got = r611dn_431ab0(0x77, |this| {
            seen.set(this);
            0x1234
        });
        assert_eq!((seen.get(), got), (0x77, 0x1234));
        assert_eq!(r611dn_431ab0(0x77, |_| 0), 0);
    }

    #[test]
    fn r611dn_43a930_pushes_minus_quarter_and_forwards_a1_a2() {
        assert_eq!(R611DN_CALLS[20], &[0x0054_7340]);
        assert_eq!(R611DN_PUSH_BE800000, (-0.25f32).to_bits());
        let seen = Cell::new((0u32, 0u32));
        let got = r611dn_43a930(0x1111, 0x2222, |a1, angle, a3| {
            seen.set((a1, a3));
            assert_eq!(angle, -0.25f32);
            0x99
        });
        assert_eq!((seen.get(), got), ((0x1111, 0x2222), 0x99));
    }

    #[test]
    fn r611dn_43a960_pushes_plus_quarter_and_forwards_a1_a2() {
        assert_eq!(R611DN_CALLS[21], &[0x0054_7340]);
        assert_eq!(R611DN_PUSH_3E800000, 0.25f32.to_bits());
        let seen = Cell::new((0u32, 0u32));
        let got = r611dn_43a960(0x1111, 0x2222, |a1, angle, a3| {
            seen.set((a1, a3));
            assert_eq!(angle, 0.25f32);
            0x99
        });
        assert_eq!((seen.get(), got), ((0x1111, 0x2222), 0x99));
    }

    #[test]
    fn r611dn_452560_forwards_four_register_args_to_452480() {
        assert_eq!(R611DN_CALLS[22], &[0x0045_2480]);
        let seen = Cell::new([0u32; 4]);
        let got = r611dn_452560(0xA1, 0xA2, 0xA3, 0xA4, |a1, a2, a3, a4| {
            seen.set([a1, a2, a3, a4]);
            0x55
        });
        assert_eq!(seen.get(), [0xA1, 0xA2, 0xA3, 0xA4]);
        assert_eq!(got, 0x55);
    }

    #[test]
    fn r611dn_4728d0_reads_field_320_after_4734f0() {
        assert_eq!(R611DN_CALLS[23], &[0x0047_34F0]);
        assert_eq!(R611DN_OBJ0_FIELD320, 7);
        let got = r611dn_4728d0(
            0,
            |_| R611DN_OBJ0,
            |addr| {
                assert_eq!(addr, R611DN_OBJ0 + 0x320);
                R611DN_OBJ0_FIELD320
            },
        );
        assert_eq!(got, 7);
    }

    #[test]
    fn r611dn_485a70_selects_trn_mode3_then_calls_4860c0() {
        assert_eq!(R611DN_CALLS[24], &[0x0048_6500, 0x0048_60C0]);
        assert_eq!(R611DN_S_TRN, b"trn");
        assert_eq!(R611DN_7273A0, [0; 7]);
        let seen = Cell::new((0u32, 0u32));
        let second = Cell::new(false);
        let mut slot = R611DN_7273A0[0];
        let got = r611dn_485a70(
            |s, mode| {
                seen.set((s, mode));
                mode
            },
            &mut slot,
            || {
                second.set(true);
                0x1357_2468
            },
        );
        assert_eq!(seen.get(), (0x0059_62B1, 3));
        assert!(second.get());
        assert_eq!(slot, 3);
        assert_eq!(got, 0x1357_2468);
    }

    #[test]
    fn r611dn_485aa0_selects_kot_mode2_then_calls_4860c0() {
        assert_eq!(R611DN_CALLS[25], &[0x0048_6500, 0x0048_60C0]);
        assert_eq!(R611DN_S_KOT, b"kot");
        let seen = Cell::new((0u32, 0u32));
        let second = Cell::new(false);
        let mut slot = R611DN_7273A0[0];
        let got = r611dn_485aa0(
            |s, mode| {
                seen.set((s, mode));
                mode
            },
            &mut slot,
            || {
                second.set(true);
                0x2468_1357
            },
        );
        assert_eq!(seen.get(), (0x0059_62B5, 2));
        assert!(second.get());
        assert_eq!(slot, 2);
        assert_eq!(got, 0x2468_1357);
    }

    #[test]
    fn r611dn_485af0_selects_gst_mode1_then_calls_4860c0() {
        assert_eq!(R611DN_CALLS[26], &[0x0048_6500, 0x0048_60C0]);
        assert_eq!(R611DN_S_GST, b"gst");
        let seen = Cell::new((0u32, 0u32));
        let second = Cell::new(false);
        let mut slot = R611DN_7273A0[0];
        let got = r611dn_485af0(
            |s, mode| {
                seen.set((s, mode));
                mode
            },
            &mut slot,
            || {
                second.set(true);
                0x1122_3344
            },
        );
        assert_eq!(seen.get(), (0x0059_62BD, 1));
        assert!(second.get());
        assert_eq!(slot, 1);
        assert_eq!(got, 0x1122_3344);
    }

    #[test]
    fn r611dn_4b0e10_tests_sign_bit_of_byte_at_offset_b() {
        assert!(R611DN_CALLS[27].is_empty());
        assert_eq!(R611DN_OBJ0_BYTE_B, 5);
        let got = r611dn_4b0e10(R611DN_OBJ0, |addr| {
            assert_eq!(addr, R611DN_OBJ0 + 0xB);
            R611DN_OBJ0_BYTE_B
        });
        assert_eq!(got, 0);
        for b in 0u16..=255 {
            let b = b as u8;
            assert_eq!(r611dn_4b0e10(0, |_| b), u32::from(b & 0x80 != 0));
        }
        assert_eq!(r611dn_4b0e10(0, |_| 0x80), 1);
        assert_eq!(r611dn_4b0e10(0, |_| 0xFF), 1);
        assert_eq!(r611dn_4b0e10(0, |_| 0x7F), 0);
    }
}
