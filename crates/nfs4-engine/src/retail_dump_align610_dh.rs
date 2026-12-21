//! Round 610 Batch DH -- dump-numeric alignment of 28 ten-byte thunks.
//!
//! Every byte and word below was read from the seven sparse read-only dumps
//! (`pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`,
//! `dialog`, `pause`) through `tools/research/dump_align_kit.py`, which maps
//! virtual addresses through each `*.full.bin.ranges.json` sidecar.  Sparse
//! VAs are never indexed as `mmap[VA]`.  No reference image or perceptual
//! metric is involved.
//!
//! | EA | function | 10-byte body / dump observation |
//! |---|---|---|
//! | 0x004392C0 | `sub_4392C0` | `call rel32` -> 0x439120 |
//! | 0x0044F0E0 | `sub_44F0E0` | `call rel32` -> 0x445C30 |
//! | 0x0044FED0 | `sub_44FED0` | `call rel32` -> 0x4500D0 |
//! | 0x004534E0 | `sub_4534E0` | `mov eax,0x61A8` = 25000 |
//! | 0x00466DF0 | `sub_466DF0` | `mov eax,0x686168` (object is zero in all 7 dumps) |
//! | 0x00466E00 | `sub_466E00` | `mov eax,0x686068` (object is zero in all 7 dumps) |
//! | 0x00493420 | `sub_493420` | `call rel32` -> 0x484B80 |
//! | 0x0049FCE0 | `sub_49FCE0` | `call rel32` -> 0x51B750 |
//! | 0x004BFAC0 | `sub_4BFAC0` | `mov eax,[0x741CB0]`; 7-dump values in table below |
//! | 0x004BFC90 | `sub_4BFC90` | `mov [0x5B9A48],eax`; all 7 dumps hold 0x005C59F4 before |
//! | 0x004BFCB0 | `sub_4BFCB0` | `call rel32` -> 0x552C90 |
//! | 0x004CD6B0 | `sub_4CD6B0` | `call rel32` -> 0x4CD670 |
//! | 0x004CE860 | `sub_4CE860` | `call rel32` -> 0x52F4F0 |
//! | 0x004F2490 | `sub_4F2490` | `mov eax,[0x8244D8]`; 7-dump values in table below |
//! | 0x00504B50 | `sub_504B50` | `mov eax,[0x8287E4]`; 7-dump values in table below |
//! | 0x00505FA0 | `sub_505FA0` | `mov eax,[0x8288B0]`; 7-dump values in table below |
//! | 0x005113C0 | `sub_5113C0` | `call rel32` -> 0x492F30 |
//! | 0x0051BB40 | `sub_51BB40` | `call rel32` -> 0x4C1EA0 |
//! | 0x00521780 | `sub_521780` | `mov eax,[0x8574D0]`; 7-dump values in table below |
//! | 0x00521790 | `sub_521790` | `mov eax,[0x8574D4]`; 7-dump values in table below |
//! | 0x005239D0 | `sub_5239D0` | `call rel32` -> 0x523900 |
//! | 0x00534020 | `sub_534020` | `call rel32` -> 0x46CEA0 |
//! | 0x00534030 | `sub_534030` | `call rel32` -> 0x533F60 |
//! | 0x00542510 | `sub_542510` | `call rel32` -> 0x542610 |
//! | 0x00545050 | `sub_545050` | `mov eax,[0x8C1984]`; 7-dump values in table below |
//! | 0x0056CA30 | `sub_56CA30` | `mov eax,[eax+0x2C]; mov eax,[eax+0xC]; and eax,2` |
//! | 0x0056CA40 | `sub_56CA40` | `mov eax,[eax+0x2C]; mov eax,[eax+0xC]; and eax,4` |
//! | 0x00578C90 | `sub_578C90` | `call [0x005C5F4C]; add eax,4`; all 7 dumps hold 0x00560AFC |

#![allow(dead_code)]

/// Dump order used by every `R610DH_*` per-dump array.
pub const R610DH_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// Entry EA of each of the 28 ten-byte bodies, in table order.
pub const R610DH_EAS: [u32; 28] = [
    0x004392C0, 0x0044F0E0, 0x0044FED0, 0x004534E0, 0x00466DF0, 0x00466E00, 0x00493420, 0x0049FCE0,
    0x004BFAC0, 0x004BFC90, 0x004BFCB0, 0x004CD6B0, 0x004CE860, 0x004F2490, 0x00504B50, 0x00505FA0,
    0x005113C0, 0x0051BB40, 0x00521780, 0x00521790, 0x005239D0, 0x00534020, 0x00534030, 0x00542510,
    0x00545050, 0x0056CA30, 0x0056CA40, 0x00578C90,
];

/// SHA-256 of the 10 dumped bytes at each EA; identical in all 7 dumps.
pub const R610DH_CODE_SHA256: [&str; 28] = [
    "2033179f9b695bf09e0749123ebd71ac7f11c1be72b1f772dfd79cee9d6b68bb",
    "b633429d75542749249031c44634471935233de14a0c14b1ff025ada309cd913",
    "6b4056075f3d28e4eba6ecb5796b5686e4c5dae19fb7115712dc74b39f61ad03",
    "a7be8e9f785766bf5f6f7e9d5e8cf8d17df1075a1226694a409899c050efb2a4",
    "be08395f2eff8df96a8ecb90453ff25c1b2a6d96f4d28b93865d7565b6d27fa9",
    "f7a79112b022848e52137d0126b2843444fcb2a2826e241a4246c3d467ac1210",
    "3d76ac3490d5ccd17be318d25ebcae08738979b5d4b76e04c2f9b52adaa9d937",
    "0f8e66272bb42f74d35657f77e6d655c9ee091fed73a568178785e7876691ab4",
    "6fb46cb5af8fa8b13f9e525fdfa55f1588f662903972f2e17a5a420d7b20f52a",
    "a3cd01b5fa44ca71c8f9bc27a4de9684c9cbce2ed9ab14e6105ce995a814715f",
    "be8c2c18fa8fcba90d2cab3df227c7dc830ac97cfb7ee45dfefe1082ba2179f1",
    "d240410b555fb354a608c07f25a4fc86e56096024500d6274155b10c99097c38",
    "82fd9630b71e319a6e5e37091b3d40b2a96e45a754fa9c14148a1f315a3b2367",
    "ff99cc3fa134ec990387162b5e241c039a0e934e3731cc9a24a2d83b156e560b",
    "35b1074ee9c888487033b04bf642b89c32ba903bfcd5f878db713491f2ce6a67",
    "f1ec749f559407d501ff0738cc24579c7b0528346bcfda171085195ffde7606e",
    "a80b87029805ed58aec66d0acbc797f854d9409d8b02de460bc49c0cdf9cb5b0",
    "809778db4ce7fff8ee7aa01dec5991f478cc35d3261473fbbaa51226cfaad2bc",
    "f13867a6b9b10334e3582180f667ee6a7944c57e85e298957069657adf88676f",
    "836ae8d186e47f87356b7f8bb38c5b54e2b2f9cce6b203beb6f8787514dd87d6",
    "ac59b119e51f31ff8fc4876fa29ad5a627090f7c99e9b1724634da6b6221a513",
    "b30f910dc0ff87ddc1581c0a7878f63b740ba2e6b67d0c6ce1f4c70a574d35f4",
    "ac59b119e51f31ff8fc4876fa29ad5a627090f7c99e9b1724634da6b6221a513",
    "aed81f3916f925638b2affd4bd346bf9b7ae70705c96f72e1155ef4f4709374b",
    "ec1c31a012ee14310f278e979d671fb7102dfb84a501add80535f81bda541d09",
    "cc4bd88e8d3f3c27560eed8d190a3275c0da32d57d43811391adde0505b6ea39",
    "1e5b16b65488cd707c0a016cb487d546f7e98616188f3a9d4d36aac73e88bc0c",
    "5bd30cc5bd3803d0148b1ef4888646054e07b20114af7b510714870af9eeb241",
];

/// The 10 dumped code bytes at each EA (pairfinal; identical 7/7).
pub const R610DH_CODE: [[u8; 10]; 28] = [
    [0x55, 0x89, 0xE5, 0xE8, 0x58, 0xFE, 0xFF, 0xFF, 0x5D, 0xC3],
    [0x55, 0x89, 0xE5, 0xE8, 0x48, 0x6B, 0xFF, 0xFF, 0x5D, 0xC3],
    [0x55, 0x89, 0xE5, 0xE8, 0xF8, 0x01, 0x00, 0x00, 0x5D, 0xC3],
    [0x55, 0x89, 0xE5, 0xB8, 0xA8, 0x61, 0x00, 0x00, 0x5D, 0xC3],
    [0x55, 0x89, 0xE5, 0xB8, 0x68, 0x61, 0x68, 0x00, 0x5D, 0xC3],
    [0x55, 0x89, 0xE5, 0xB8, 0x68, 0x60, 0x68, 0x00, 0x5D, 0xC3],
    [0x55, 0x89, 0xE5, 0xE8, 0x58, 0x17, 0xFF, 0xFF, 0x5D, 0xC3],
    [0x55, 0x89, 0xE5, 0xE8, 0x68, 0xBA, 0x07, 0x00, 0x5D, 0xC3],
    [0x55, 0x89, 0xE5, 0xA1, 0xB0, 0x1C, 0x74, 0x00, 0x5D, 0xC3],
    [0x55, 0x89, 0xE5, 0xA3, 0x48, 0x9A, 0x5B, 0x00, 0x5D, 0xC3],
    [0x55, 0x89, 0xE5, 0xE8, 0xD8, 0x2F, 0x09, 0x00, 0x5D, 0xC3],
    [0x55, 0x89, 0xE5, 0xE8, 0xB8, 0xFF, 0xFF, 0xFF, 0x5D, 0xC3],
    [0x55, 0x89, 0xE5, 0xE8, 0x88, 0x0C, 0x06, 0x00, 0x5D, 0xC3],
    [0x55, 0x89, 0xE5, 0xA1, 0xD8, 0x44, 0x82, 0x00, 0x5D, 0xC3],
    [0x55, 0x89, 0xE5, 0xA1, 0xE4, 0x87, 0x82, 0x00, 0x5D, 0xC3],
    [0x55, 0x89, 0xE5, 0xA1, 0xB0, 0x88, 0x82, 0x00, 0x5D, 0xC3],
    [0x55, 0x89, 0xE5, 0xE8, 0x68, 0x1B, 0xF8, 0xFF, 0x5D, 0xC3],
    [0x55, 0x89, 0xE5, 0xE8, 0x58, 0x63, 0xFA, 0xFF, 0x5D, 0xC3],
    [0x55, 0x89, 0xE5, 0xA1, 0xD0, 0x74, 0x85, 0x00, 0x5D, 0xC3],
    [0x55, 0x89, 0xE5, 0xA1, 0xD4, 0x74, 0x85, 0x00, 0x5D, 0xC3],
    [0x55, 0x89, 0xE5, 0xE8, 0x28, 0xFF, 0xFF, 0xFF, 0x5D, 0xC3],
    [0x55, 0x89, 0xE5, 0xE8, 0x78, 0x8E, 0xF3, 0xFF, 0x5D, 0xC3],
    [0x55, 0x89, 0xE5, 0xE8, 0x28, 0xFF, 0xFF, 0xFF, 0x5D, 0xC3],
    [0x55, 0x89, 0xE5, 0xE8, 0xF8, 0x00, 0x00, 0x00, 0x5D, 0xC3],
    [0x55, 0x89, 0xE5, 0xA1, 0x84, 0x19, 0x8C, 0x00, 0x5D, 0xC3],
    [0x8B, 0x40, 0x2C, 0x8B, 0x40, 0x0C, 0x83, 0xE0, 0x02, 0xC3],
    [0x8B, 0x40, 0x2C, 0x8B, 0x40, 0x0C, 0x83, 0xE0, 0x04, 0xC3],
    [0xFF, 0x15, 0x4C, 0x5F, 0x5C, 0x00, 0x83, 0xC0, 0x04, 0xC3],
];

/// Direct rel32 call target of each body (`None` when the body is not a call).
pub const R610DH_CALL_TARGET: [Option<u32>; 28] = [
    Some(0x439120),
    Some(0x445C30),
    Some(0x4500D0),
    None,
    None,
    None,
    Some(0x484B80),
    Some(0x51B750),
    None,
    None,
    Some(0x552C90),
    Some(0x4CD670),
    Some(0x52F4F0),
    None,
    None,
    None,
    Some(0x492F30),
    Some(0x4C1EA0),
    None,
    None,
    Some(0x523900),
    Some(0x46CEA0),
    Some(0x533F60),
    Some(0x542610),
    None,
    None,
    None,
    None,
];

// ---------------------------------------------------------------------------
// Dump-observed globals, seven values in R610DH_DUMPS order.
// ---------------------------------------------------------------------------

pub const R610DH_741CB0: [u32; 7] = [0x31, 0x31, 0x31, 0x31, 0x31, 0, 0x32];
pub const R610DH_5B9A48: [u32; 7] = [
    0x005C59F4, 0x005C59F4, 0x005C59F4, 0x005C59F4, 0x005C59F4, 0x005C59F4, 0x005C59F4,
];
pub const R610DH_8244D8: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R610DH_8287E4: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R610DH_8288B0: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R610DH_8574D0: [u32; 7] = [0x118, 0xE9, 0xEA, 0x14F, 0x151, 0, 0xEB];
pub const R610DH_8574D4: [u32; 7] = [0x119, 0xEA, 0xEA, 0x150, 0x151, 0, 0xEC];
pub const R610DH_8C1984: [u32; 7] = [2, 2, 2, 2, 2, 2, 2];
pub const R610DH_5C5F4C: [u32; 7] = [
    0x00560AFC, 0x00560AFC, 0x00560AFC, 0x00560AFC, 0x00560AFC, 0x00560AFC, 0x00560AFC,
];

/// Dialog objects whose field chain is read by sub_56CA30 / sub_56CA40.
/// 0x686E4B8 -> [+0x2C] 0x686E5A8 -> [+0xC] 0, and
/// 0x686BBB0 -> [+0x2C] 0x686BCA0 -> [+0xC] 1 (gstatecheck, inputlive2, dialog).
pub const R610DH_OBJ0: u32 = 0x0686_E4B8;
pub const R610DH_OBJ0_PTR: u32 = 0x0686_E5A8;
pub const R610DH_OBJ0_FLAGS: u32 = 0;
pub const R610DH_OBJ1: u32 = 0x0686_BBB0;
pub const R610DH_OBJ1_PTR: u32 = 0x0686_BCA0;
pub const R610DH_OBJ1_FLAGS: u32 = 1;

/// `_wcpp_1_unwind_leave__51` @ 0x00533F60: push ebp; mov ebp,esp; pop ebp; ret.
pub const R610DH_533F60_BYTES: [u8; 5] = [0x55, 0x89, 0xE5, 0x5D, 0xC3];

/// `sub_560AFC` @ 0x00560AFC (the function pointer stored at 0x005C5F4C):
/// mov eax,[0x9EED3C]; lea eax,[eax]; ret.
pub const R610DH_560AFC_BYTES: [u8; 8] = [0xA1, 0x3C, 0xED, 0x9E, 0x00, 0x8D, 0x40, 0x00];

/// Decode the `call rel32` at offset 3 of a ten-byte body (`None` otherwise).
pub fn r610dh_call_target(code: &[u8; 10], ea: u32) -> Option<u32> {
    if code[3] != 0xE8 {
        return None;
    }
    let rel = i32::from_le_bytes([code[4], code[5], code[6], code[7]]);
    Some(ea.wrapping_add(8).wrapping_add(rel as u32))
}

// ===========================================================================
// Function bodies
// ===========================================================================

/// `sub_4392C0` @ 0x004392C0: tail-call thunk to sub_439120 (no argument touched).
pub fn r610dh_4392c0(callee: impl FnOnce() -> i32) -> i32 {
    callee()
}

/// `sub_44F0E0` @ 0x0044F0E0: __thiscall tail-call thunk to sub_445C30 (this in ECX passes through).
pub fn r610dh_44f0e0(this: u32, callee: impl FnOnce(u32) -> i32) -> i32 {
    callee(this)
}

/// `sub_44FED0` @ 0x0044FED0: __thiscall tail-call thunk to sub_4500D0 (this in ECX passes through).
pub fn r610dh_44fed0(this: u32, callee: impl FnOnce(u32) -> i32) -> i32 {
    callee(this)
}

/// `sub_4534E0` @ 0x004534E0: returns constant 25000 (0x61A8).
pub fn r610dh_4534e0() -> u32 {
    25000
}

/// `sub_466DF0` @ 0x00466DF0: returns address 0x00686168 of a zero-initialised object.
pub fn r610dh_466df0() -> u32 {
    0x00686168
}

/// `sub_466E00` @ 0x00466E00: returns address 0x00686068 of a zero-initialised object.
pub fn r610dh_466e00() -> u32 {
    0x00686068
}

/// `sub_493420` @ 0x00493420: void tail-call thunk to sub_484B80 (dialog-state reset).
pub fn r610dh_493420(callee: impl FnOnce()) {
    callee()
}

/// `sub_49FCE0` @ 0x0049FCE0: __thiscall tail-call thunk to sub_51B750 (this in ECX passes through).
pub fn r610dh_49fce0(this: u32, callee: impl FnOnce(u32) -> i32) -> i32 {
    callee(this)
}

/// `sub_4BFAC0` @ 0x004BFAC0: global getter: returns dword_741CB0.
pub fn r610dh_4bfac0(dword_741cb0: u32) -> u32 {
    dword_741cb0
}

/// `sub_4BFC90` @ 0x004BFC90: setter: stores EAX into off_5B9A48 and returns EAX unchanged.
pub fn r610dh_4bfc90(result: u32, off_5b9a48: &mut u32) -> u32 {
    *off_5b9a48 = result;
    result
}

/// `sub_4BFCB0` @ 0x004BFCB0: tail-call thunk to sub_552C90.
pub fn r610dh_4bfcb0(callee: impl FnOnce() -> i32) -> i32 {
    callee()
}

/// `sub_4CD6B0` @ 0x004CD6B0: tail-call thunk to sub_4CD670.
pub fn r610dh_4cd6b0(callee: impl FnOnce() -> i32) -> i32 {
    callee()
}

/// `sub_4CE860` @ 0x004CE860: tail-call thunk to sub_52F4F0.
pub fn r610dh_4ce860(callee: impl FnOnce() -> i32) -> i32 {
    callee()
}

/// `sub_4F2490` @ 0x004F2490: global getter: returns dword_8244D8.
pub fn r610dh_4f2490(dword_8244d8: u32) -> u32 {
    dword_8244d8
}

/// `sub_504B50` @ 0x00504B50: global getter: returns dword_8287E4.
pub fn r610dh_504b50(dword_8287e4: u32) -> u32 {
    dword_8287e4
}

/// `sub_505FA0` @ 0x00505FA0: global getter: returns dword_8288B0.
pub fn r610dh_505fa0(dword_8288b0: u32) -> u32 {
    dword_8288b0
}

/// `sub_5113C0` @ 0x005113C0: tail-call thunk to sub_492F30.
pub fn r610dh_5113c0(callee: impl FnOnce() -> i32) -> i32 {
    callee()
}

/// `sub_51BB40` @ 0x0051BB40: void __thiscall tail-call thunk to sub_4C1EA0 (this in ECX passes through).
pub fn r610dh_51bb40(this: u32, callee: impl FnOnce(u32)) {
    callee(this)
}

/// `sub_521780` @ 0x00521780: global getter: returns dword_8574D0.
pub fn r610dh_521780(dword_8574d0: u32) -> u32 {
    dword_8574d0
}

/// `sub_521790` @ 0x00521790: global getter: returns dword_8574D4.
pub fn r610dh_521790(dword_8574d4: u32) -> u32 {
    dword_8574d4
}

/// `sub_5239D0` @ 0x005239D0: tail-call thunk to sub_523900.
pub fn r610dh_5239d0(callee: impl FnOnce() -> i32) -> i32 {
    callee()
}

/// `sub_534020` @ 0x00534020: tail-call thunk to sub_46CEA0.
pub fn r610dh_534020(callee: impl FnOnce() -> i32) -> i32 {
    callee()
}

/// `sub_534030` @ 0x00534030: void tail-call thunk to _wcpp_1_unwind_leave__51 @ 0x533F60 (no-op).
pub fn r610dh_534030(callee: impl FnOnce()) {
    callee()
}

/// `sub_542510` @ 0x00542510: __thiscall tail-call thunk to sub_542610 (this in ECX passes through).
pub fn r610dh_542510(this: u32, callee: impl FnOnce(u32) -> i32) -> i32 {
    callee(this)
}

/// `sub_545050` @ 0x00545050: global getter: returns dword_8C1984.
pub fn r610dh_545050(dword_8c1984: u32) -> u32 {
    dword_8c1984
}

/// `sub_56CA30` @ 0x0056CA30: returns (*(a1+44)+12) & 2.
pub fn r610dh_56ca30(a1: u32, read: impl Fn(u32) -> u32) -> u32 {
    let flags = read(read(a1.wrapping_add(44)).wrapping_add(12));
    flags & 2
}

/// `sub_56CA40` @ 0x0056CA40: returns (*(a1+44)+12) & 4.
pub fn r610dh_56ca40(a1: u32, read: impl Fn(u32) -> u32) -> u32 {
    let flags = read(read(a1.wrapping_add(44)).wrapping_add(12));
    flags & 4
}

/// `sub_578C90` @ 0x00578C90: calls [0x5C5F4C] and returns EAX + 4.
pub fn r610dh_578c90(off_5c5f4c: impl FnOnce() -> u32) -> u32 {
    off_5c5f4c().wrapping_add(4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r610dh_code_bytes_and_call_targets_match_dump() {
        assert_eq!(R610DH_EAS.len(), 28);
        assert_eq!(R610DH_CODE.len(), 28);
        assert_eq!(R610DH_CALL_TARGET.len(), 28);
        for i in 0..28 {
            assert_eq!(
                R610DH_CALL_TARGET[i],
                r610dh_call_target(&R610DH_CODE[i], R610DH_EAS[i]),
                "EA {:#x}",
                R610DH_EAS[i]
            );
        }
        // The non-call families have fixed opcode shapes in all seven dumps.
        assert_eq!(
            R610DH_CODE[25],
            [0x8B, 0x40, 0x2C, 0x8B, 0x40, 0x0C, 0x83, 0xE0, 0x02, 0xC3]
        );
        assert_eq!(
            R610DH_CODE[26],
            [0x8B, 0x40, 0x2C, 0x8B, 0x40, 0x0C, 0x83, 0xE0, 0x04, 0xC3]
        );
        assert_eq!(
            R610DH_CODE[27],
            [0xFF, 0x15, 0x4C, 0x5F, 0x5C, 0x00, 0x83, 0xC0, 0x04, 0xC3]
        );
        assert_eq!(
            R610DH_CODE[9],
            [0x55, 0x89, 0xE5, 0xA3, 0x48, 0x9A, 0x5B, 0x00, 0x5D, 0xC3]
        );
        assert_eq!(
            R610DH_CODE_SHA256[0],
            "2033179f9b695bf09e0749123ebd71ac7f11c1be72b1f772dfd79cee9d6b68bb"
        );
    }

    /// Dumped pointer chain used by both mask helpers (gstatecheck/inputlive2/dialog).
    fn dialog_read(addr: u32) -> u32 {
        match addr {
            x if x == R610DH_OBJ0 + 0x2C => R610DH_OBJ0_PTR,
            x if x == R610DH_OBJ0_PTR + 0xC => R610DH_OBJ0_FLAGS,
            x if x == R610DH_OBJ1 + 0x2C => R610DH_OBJ1_PTR,
            x if x == R610DH_OBJ1_PTR + 0xC => R610DH_OBJ1_FLAGS,
            other => panic!("unexpected dumped address {other:#x}"),
        }
    }

    #[test]
    fn r610dh_4392c0_forwards_to_439120() {
        assert_eq!(R610DH_CALL_TARGET[0], Some(0x439120));
        assert_eq!(r610dh_4392c0(|| 0x1357_2468), 0x1357_2468);
    }

    #[test]
    fn r610dh_44f0e0_forwards_this_to_445c30() {
        assert_eq!(R610DH_CALL_TARGET[1], Some(0x445C30));
        let mut seen = 0u32;
        let got = r610dh_44f0e0(0x0686_E4B8, |this| {
            seen = this;
            0x1357_2468
        });
        assert_eq!((seen, got), (0x0686_E4B8, 0x1357_2468));
    }

    #[test]
    fn r610dh_44fed0_forwards_this_to_4500d0() {
        assert_eq!(R610DH_CALL_TARGET[2], Some(0x4500D0));
        let mut seen = 0u32;
        let got = r610dh_44fed0(0x0686_E4B8, |this| {
            seen = this;
            0x1357_2468
        });
        assert_eq!((seen, got), (0x0686_E4B8, 0x1357_2468));
    }

    #[test]
    fn r610dh_4534e0_returns_25000() {
        assert_eq!(r610dh_4534e0(), 25_000);
        assert_eq!(r610dh_4534e0(), 0x61A8);
    }

    #[test]
    fn r610dh_466df0_returns_686168() {
        assert_eq!(r610dh_466df0(), 0x00686168);
    }

    #[test]
    fn r610dh_466e00_returns_686068() {
        assert_eq!(r610dh_466e00(), 0x00686068);
    }

    #[test]
    fn r610dh_493420_forwards_to_484b80() {
        assert_eq!(R610DH_CALL_TARGET[6], Some(0x484B80));
        let hit = std::cell::Cell::new(false);
        r610dh_493420(|| hit.set(true));
        assert!(hit.get());
    }

    #[test]
    fn r610dh_49fce0_forwards_this_to_51b750() {
        assert_eq!(R610DH_CALL_TARGET[7], Some(0x51B750));
        let mut seen = 0u32;
        let got = r610dh_49fce0(0x0686_E4B8, |this| {
            seen = this;
            0x1357_2468
        });
        assert_eq!((seen, got), (0x0686_E4B8, 0x1357_2468));
    }

    #[test]
    fn r610dh_4bfac0_reads_dumped_741cb0() {
        assert_eq!(R610DH_741CB0, [0x31, 0x31, 0x31, 0x31, 0x31, 0x0, 0x32]);
        for &v in &R610DH_741CB0 {
            assert_eq!(r610dh_4bfac0(v), v);
        }
    }

    #[test]
    fn r610dh_4bfc90_stores_eax_into_dumped_5b9a48() {
        assert_eq!(R610DH_5B9A48, [0x005C_59F4; 7]);
        let mut slot = R610DH_5B9A48[0];
        assert_eq!(r610dh_4bfc90(0x1234_5678, &mut slot), 0x1234_5678);
        assert_eq!(slot, 0x1234_5678);
    }

    #[test]
    fn r610dh_4bfcb0_forwards_to_552c90() {
        assert_eq!(R610DH_CALL_TARGET[10], Some(0x552C90));
        assert_eq!(r610dh_4bfcb0(|| 0x1357_2468), 0x1357_2468);
    }

    #[test]
    fn r610dh_4cd6b0_forwards_to_4cd670() {
        assert_eq!(R610DH_CALL_TARGET[11], Some(0x4CD670));
        assert_eq!(r610dh_4cd6b0(|| 0x1357_2468), 0x1357_2468);
    }

    #[test]
    fn r610dh_4ce860_forwards_to_52f4f0() {
        assert_eq!(R610DH_CALL_TARGET[12], Some(0x52F4F0));
        assert_eq!(r610dh_4ce860(|| 0x1357_2468), 0x1357_2468);
    }

    #[test]
    fn r610dh_4f2490_reads_dumped_8244d8() {
        assert_eq!(R610DH_8244D8, [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0]);
        for &v in &R610DH_8244D8 {
            assert_eq!(r610dh_4f2490(v), v);
        }
    }

    #[test]
    fn r610dh_504b50_reads_dumped_8287e4() {
        assert_eq!(R610DH_8287E4, [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1]);
        for &v in &R610DH_8287E4 {
            assert_eq!(r610dh_504b50(v), v);
        }
    }

    #[test]
    fn r610dh_505fa0_reads_dumped_8288b0() {
        assert_eq!(R610DH_8288B0, [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0]);
        for &v in &R610DH_8288B0 {
            assert_eq!(r610dh_505fa0(v), v);
        }
    }

    #[test]
    fn r610dh_5113c0_forwards_to_492f30() {
        assert_eq!(R610DH_CALL_TARGET[16], Some(0x492F30));
        assert_eq!(r610dh_5113c0(|| 0x1357_2468), 0x1357_2468);
    }

    #[test]
    fn r610dh_51bb40_forwards_this_to_4c1ea0() {
        assert_eq!(R610DH_CALL_TARGET[17], Some(0x4C1EA0));
        let mut seen = 0u32;
        let hit = std::cell::Cell::new(false);
        r610dh_51bb40(0x0686_E4B8, |this| {
            seen = this;
            hit.set(true);
        });
        assert_eq!(seen, 0x0686_E4B8);
        assert!(hit.get());
    }

    #[test]
    fn r610dh_521780_reads_dumped_8574d0() {
        assert_eq!(R610DH_8574D0, [0x118, 0xE9, 0xEA, 0x14F, 0x151, 0x0, 0xEB]);
        for &v in &R610DH_8574D0 {
            assert_eq!(r610dh_521780(v), v);
        }
    }

    #[test]
    fn r610dh_521790_reads_dumped_8574d4() {
        assert_eq!(R610DH_8574D4, [0x119, 0xEA, 0xEA, 0x150, 0x151, 0x0, 0xEC]);
        for &v in &R610DH_8574D4 {
            assert_eq!(r610dh_521790(v), v);
        }
    }

    #[test]
    fn r610dh_5239d0_forwards_to_523900() {
        assert_eq!(R610DH_CALL_TARGET[20], Some(0x523900));
        assert_eq!(r610dh_5239d0(|| 0x1357_2468), 0x1357_2468);
    }

    #[test]
    fn r610dh_534020_forwards_to_46cea0() {
        assert_eq!(R610DH_CALL_TARGET[21], Some(0x46CEA0));
        assert_eq!(r610dh_534020(|| 0x1357_2468), 0x1357_2468);
    }

    #[test]
    fn r610dh_534030_forwards_to_noop_unwind_leave() {
        assert_eq!(R610DH_CALL_TARGET[22], Some(0x533F60));
        let hit = std::cell::Cell::new(false);
        r610dh_534030(|| hit.set(true));
        assert!(hit.get());
        assert_eq!(R610DH_533F60_BYTES, [0x55, 0x89, 0xE5, 0x5D, 0xC3]);
    }

    #[test]
    fn r610dh_542510_forwards_this_to_542610() {
        assert_eq!(R610DH_CALL_TARGET[23], Some(0x542610));
        let mut seen = 0u32;
        let got = r610dh_542510(0x0686_E4B8, |this| {
            seen = this;
            0x1357_2468
        });
        assert_eq!((seen, got), (0x0686_E4B8, 0x1357_2468));
    }

    #[test]
    fn r610dh_545050_reads_dumped_8c1984() {
        assert_eq!(R610DH_8C1984, [0x2, 0x2, 0x2, 0x2, 0x2, 0x2, 0x2]);
        for &v in &R610DH_8C1984 {
            assert_eq!(r610dh_545050(v), v);
        }
    }

    #[test]
    fn r610dh_56ca30_reads_object_chain_and_masks_bit1() {
        assert_eq!(r610dh_56ca30(R610DH_OBJ0, dialog_read), 0);
        assert_eq!(r610dh_56ca30(R610DH_OBJ1, dialog_read), 0);
        assert_eq!(r610dh_56ca30(0, |_| 0x7), 2);
    }

    #[test]
    fn r610dh_56ca40_reads_object_chain_and_masks_bit2() {
        assert_eq!(r610dh_56ca40(R610DH_OBJ0, dialog_read), 0);
        assert_eq!(r610dh_56ca40(R610DH_OBJ1, dialog_read), 0);
        assert_eq!(r610dh_56ca40(0, |_| 0x7), 4);
    }

    #[test]
    fn r610dh_578c90_calls_dumped_5c5f4c_and_adds_4() {
        assert_eq!(R610DH_5C5F4C, [0x0056_0AFC; 7]);
        assert_eq!(R610DH_560AFC_BYTES[0], 0xA1);
        assert_eq!(r610dh_578c90(|| R610DH_5C5F4C[0]), 0x0056_0B00);
        assert_eq!(r610dh_578c90(|| 0x100), 0x104);
    }
}
