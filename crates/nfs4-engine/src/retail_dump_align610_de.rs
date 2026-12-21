//! Round 610 Batch DE -- dump-numeric alignment of 28 tiny functions (49-58 B).
//!
//! Every number below is read from the seven sparse read-only dumps through
//! their `.full.bin.ranges.json` sidecars (pairfinal, gstatecheck,
//! gstatecheck2, inputlive, inputlive2, dialog, pause) with
//! `tools/research/dump_align_kit.py`, or is an immediate decoded from the
//! dumped x86-32 body.  Sparse VAs are never indexed as `mmap[VA]`.
//!
//! | EA | size | dump observation |
//! |---|---|---|
//! | 0x004194F0 | 49 | 7/7 pin; tail flag byte [a1+0x1f8] & 1 selects sub_410290 |
//! | 0x00451C30 | 49 | 7/7 pin; i32 table 0x67EAC4 [26,99,1,51,...], f64 0x5934FB = 0.01 |
//! | 0x00515890 | 49 | 7/7 pin; object 0x852758 first 16 dwords zero; cb 0x515DE0 |
//! | 0x004736D0 | 52 | 7/7 pin; a1==0 -> -1, else sub_473770(a1+4) then 0 |
//! | 0x00545600 | 52 | 7/7 pin; table 0x9E6C4C slots 0/1 ptrs; +0x30=0, +0x35=0 |
//! | 0x004180F0 | 53 | 7/7 pin; 0x7C4CF8=0 -> 0x4217FD7E=37.997551 else 0x418F0CB3=17.881201 |
//! | 0x004208C0 | 53 | 7/7 pin; cmd "status cdaudio number of tracks"; 0x5CEA78=0 |
//! | 0x00464BB0 | 53 | 7/7 pin; 0x7C4B80[0]=1, 0x7C4CE0=1; sub_476460 takes no arg |
//! | 0x00472940 | 53 | 7/7 pin; return 1 if sub_472CC0 or sub_472D40 nonzero else 0 |
//! | 0x004756A0 | 53 | 7/7 pin; format at 0x594528 "%sCars\\%s\\car.FEC" |
//! | 0x004729A0 | 54 | 7/7 pin; node [0x378] & 0x20, 0 when sub_472EA0 nonzero |
//! | 0x00521740 | 54 | 7/7 pin; 7C4D24=0, 82651C=0, 8574D4=[0x119,0xea,...] -> +2 |
//! | 0x00431820 | 55 | 7/7 pin; alloc tag 0x59284D size 0x30 align 0x10; memset 0x30 |
//! | 0x00472C80 | 56 | 7/7 pin; dword_689FBC=0x16; sub_472D10(a1)!=0 || a1==0x16 |
//! | 0x004735D0 | 56 | 7/7 pin; count i16 at +0, base +4, u32 offsets at +8 |
//! | 0x004738B0 | 56 | 7/7 pin; sub_4734F0(a1) then sub_4737A0(node) if nonzero |
//! | 0x004C65E0 | 56 | 7/7 pin; count 0x78477C=0 -> index -2 -> 0x78475C, stride 18 |
//! | 0x0053D4F0 | 56 | 7/7 pin; bases 0x8B0068/0x8B0770, stride 36, bytes [1;16] |
//! | 0x004206B0 | 57 | 7/7 pin; 5CF0A0 nonzero (7 ptrs), 5CF098=0 -> write -1, zero 5CF0A0 |
//! | 0x0051A320 | 57 | 7/7 pin; unpacks 4 dwords to 6 args of sub_539E60 |
//! | 0x00587EC0 | 57 | 7/7 pin; 0xA11230 32 slots, 1 non-null, first dword 1255... |
//! | 0x004216A0 | 58 | 7/7 pin; 5CEA5C=0, 5CEA60=0, cmd "set cdaudio door closed" |
//! | 0x00431B20 | 58 | 7/7 pin; counts linked list at *(*(a1+4)+0x28) via +0x28 |
//! | 0x0047F180 | 58 | 7/7 pin; 1->0x5B476A, 2->0x5B4792; both tables [1x7,0x9] i16 |
//! | 0x004D1C40 | 58 | 6/7 chain -> v0=16 -> true; dialog chain null; rejects 0x12/0x27/0x31/2 |
//! | 0x0052E300 | 58 | 7/7 pin; success -> [v3+8], failure msg 0x59F603 |
//! | 0x00566A34 | 58 | 7/7 pin; prefix(ebp)+'_'+suffix(ebx), toupper, getenv 0x55B840 |
//! | 0x00576660 | 58 | 7/7 pin; 9EC374/9EC358 zero; nonzero -> clear +0x28, 3 calls |
//!
//! No reference image, perceptual metric or parameter search is involved.
#![allow(dead_code)]

/// Dump order used by every per-dump constant in this module.
pub const R610DE_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R610DE_CODE_EA: [u32; 28] = [
    0x0041_94F0,
    0x0045_1C30,
    0x0051_5890,
    0x0047_36D0,
    0x0054_5600,
    0x0041_80F0,
    0x0042_08C0,
    0x0046_4BB0,
    0x0047_2940,
    0x0047_56A0,
    0x0047_29A0,
    0x0052_1740,
    0x0043_1820,
    0x0047_2C80,
    0x0047_35D0,
    0x0047_38B0,
    0x004C_65E0,
    0x0053_D4F0,
    0x0042_06B0,
    0x0051_A320,
    0x0058_7EC0,
    0x0042_16A0,
    0x0043_1B20,
    0x0047_F180,
    0x004D_1C40,
    0x0052_E300,
    0x0056_6A34,
    0x0057_6660,
];
pub const R610DE_CODE_LEN: [u32; 28] = [
    49, 49, 49, 52, 52, 53, 53, 53, 53, 53, 54, 54, 55, 56, 56, 56, 56, 56, 57, 57, 57, 58, 58, 58,
    58, 58, 58, 58,
];
/// sha256 of the 28 dumped bodies; identical in all seven dumps (`kit.code_pin`).
pub const R610DE_CODE_SHA256: [&str; 28] = [
    "131833f15598201e52bba16d8d60438da7e0a6e370da14ecf35e20c70dab656e",
    "2a3cd852cd2a9c9fa0818f2cf6e6ec697d0e6de62ea141988e6351a56af52a51",
    "86dc1f1cfd06d82cc528c787c2b21a5fafbbc787a2ce65cd92b9cf312a7f7278",
    "d7a38b35ab8d06e937f2b3144dde7c3a1d45161c7bee1e995997c0613cf9bab5",
    "22df62ea8bf600774d015fc94fa9efa40399639e306ce72f06091566b83ce05d",
    "4ff090f6460a5ded37397dcd027e3ab9c73c9da9c33b8a93f029c392c7bfbe66",
    "98723ad0fa92d648aa005d824061d56908923cf910fc1dd8c2b5e582fadeb90e",
    "fb4992c75388a7466b9b264096c7367af402e77602ec09776dc55f8c53243463",
    "b408ae6b71dd24899c23be4ffafd3d76410a4e741e427b7c2f402a8e8ba6a2f4",
    "3f7d05a646e81f1694f12dc15c8ab0a5357f57696cd022b1e4b0371c325ebddd",
    "31658855faba8ff5cec3ab6c707485a8fe60d4c6b4b83d04ca4d58710bf023d9",
    "2b6d7f8c5d90ee9a364365ea88f2f81d0a53ba141c5ba2d49e2c4855f6fca3bf",
    "5ab8c5250092178881d398ffdf8996e9c3665c2cef71b65945ed2e8827d0f619",
    "eddc94c342fa7e9f88e403f5bf26e0699b8bf15c3eef07624df3c6e9ebf513ad",
    "94168e36d4445946fc91bbabf99bd812502a43adc0b0950fd7a70048b1e3dcb2",
    "2f82211ddf1a8739fa9b308bdf758bfd8202de00579ccdfe01b654db58cdbb24",
    "a7c6d142839e38011c419fc96eed518e7e9e9f5102c7a50fd4271e22e55891b8",
    "b91ab9ab35afb20e62870fd849c8f793c7582cf9eadb6591dc19524df8490840",
    "21f3ce5886d9b8cde2dec25e8b31b438920950214734a78f647a0075ba968e9d",
    "fd8de7cb48db7209806c5b079218ae5137190850062dc4eba18763ac078b0ebf",
    "54c682eba4dc2b5f366562db567af7d66a42aa3f9d49bff6474d8d11646e8442",
    "5da95cfa63a3cfcc538c6095cbc972ba34794b9247621714d0d9395fb4448253",
    "3e87bfd53250345fc43c95a4387ecb6a454ba7e01e716d43e515a20389982e9c",
    "c5bac6e0c15325b55f5d5485825d9c6f236cca8021cb77be5aa08923c73f3ed5",
    "41ca2dec85dd6a893158f31e61742cad4f89754ab05db6a7d56c32ba2aaae1c5",
    "3871ad0bfffe25383ca25d637f39ad052ffa52743fc896d503be1d5e1834ea08",
    "62d2cbb68e84ad28338036263fa1b35c9ae5233a50b1e452420814aafee5a4e7",
    "91e5a8e1c7327dd584c5aa7f5c1e5f0f36c0d683dec69afbfc5a0d0c3d25e6c1",
];

// ===========================================================================
// 0x004194F0 -- tail selector on byte [a1+0x1f8] bit 0
// ===========================================================================
pub const R610DE_419_FLAG_OFFSET: u32 = 0x1F8;
pub const R610DE_419_FLAG_MASK: u8 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R610De419Tail {
    ReturnA1,
    CallSub410290,
}

/// sub_4194F0(a1): always calls sub_419530() and sub_40A2F0(a1); if
/// `(*(u8*)(a1+0x1f8) & 1) != 0` returns sub_410290(a1), else returns a1.
pub fn r610de_4194f0(flag_byte_504: u8) -> R610De419Tail {
    if flag_byte_504 & R610DE_419_FLAG_MASK != 0 {
        R610De419Tail::CallSub410290
    } else {
        R610De419Tail::ReturnA1
    }
}

// ===========================================================================
// 0x00451C30 -- 3-stride i32 table * 0.01 rounded through f32
// ===========================================================================
pub const R610DE_451_TABLE_EA: u32 = 0x0067_EAC4;
pub const R610DE_451_INDEX_OFFSET: u32 = 0x64;
pub const R610DE_451_STRIDE: usize = 3;
/// First 12 i32 entries at 0x67EAC4, identical 7/7 dumps.
pub const R610DE_451_TABLE: [i32; 12] = [26, 99, 1, 51, 99, 1, 17, 33, 1, 99, 99, 50];
pub const R610DE_451_SCALE_BITS: u64 = 0x3F84_7AE1_47AE_147B; // 0.01

/// sub_451C30(a1): index = *(u32*)(a1+0x64); returns
/// `(float)((double)i32_table[3*index] * 0.01)` (fild / fmul / fstp f32 / fld).
pub fn r610de_451c30(index: u32) -> f32 {
    let entry = R610DE_451_TABLE
        .get(R610DE_451_STRIDE * index as usize)
        .copied()
        .unwrap_or(0);
    ((entry as f64) * f64::from_bits(R610DE_451_SCALE_BITS)) as f32
}

// ===========================================================================
// 0x00515890 -- sub_4E5350(object 0x852758, a1, sub_515DE0, a1) != 0
// ===========================================================================
pub const R610DE_515_OBJ_EA: u32 = 0x0085_2758;
pub const R610DE_515_CALLBACK_EA: u32 = 0x0051_5DE0;
/// 16 dwords at 0x852758, zero in all seven dumps.
pub const R610DE_515_OBJ_HEAD: [u32; 16] = [0; 16];

/// sub_515890(a1) -> sub_4E5350(&dword_852758, a1, sub_515DE0, a1) != 0.
pub fn r610de_515890(sub_4e5350_result: i32) -> bool {
    sub_4e5350_result != 0
}

// ===========================================================================
// 0x004736D0 -- null guard around sub_473770(a1+4)
// ===========================================================================
pub const R610DE_473_CTX_OFFSET: u32 = 4;

/// sub_4736D0(a1): a1==0 -> -1; otherwise calls sub_473770(a1+4) and returns
/// 0 (the callee result is stored but never returned).
pub fn r610de_4736d0(a1: u32) -> (i32, Option<u32>) {
    if a1 == 0 {
        (-1, None)
    } else {
        (0, Some(a1.wrapping_add(R610DE_473_CTX_OFFSET)))
    }
}

// ===========================================================================
// 0x00545600 -- stream-buffer byte size with optional string tail
// ===========================================================================
pub const R610DE_545_TABLE_EA: u32 = 0x009E_6C4C;
pub const R610DE_545_LEN_OFFSET: u32 = 0x30;
pub const R610DE_545_FLAG_OFFSET: u32 = 0x35;
/// Slot 0 and slot 1 pointers per dump; slots 2..15 are null.
pub const R610DE_545_SLOT0_PTR: [u32; 7] = [
    0x052E_0040,
    0x0295_0040,
    0x02A0_0040,
    0x0297_0040,
    0x0295_0040,
    0x0295_0040,
    0x028D_0040,
];
pub const R610DE_545_SLOT1_PTR: [u32; 7] = [
    0x052E_0040,
    0x0295_0040,
    0x02A0_0040,
    0x0297_0040,
    0x0295_0040,
    0x0295_0040,
    0x028D_0040,
];
pub const R610DE_545_LEN: [u32; 7] = [0; 7];
pub const R610DE_545_FLAG: [u8; 7] = [0; 7];

/// sub_545600(a1, a2): entry = dword_9E6C4C[a2 & 0xF]; if a1 != null and
/// `(entry->byte[0x35] & 1) != 0` returns strlen(a1)+1+entry->dword[0x30],
/// otherwise entry->dword[0x30].
pub fn r610de_545600(a1: Option<&[u8]>, entry_len: u32, entry_flag: u8) -> u32 {
    match a1 {
        Some(s) if entry_flag & 1 != 0 => s.len() as u32 + 1 + entry_len,
        _ => entry_len,
    }
}

// ===========================================================================
// 0x004180F0 -- two-way f32 constant selector
// ===========================================================================
pub const R610DE_418_FIELD_OFFSET: u32 = 0x66C;
pub const R610DE_418_GLOBAL_EA: u32 = 0x007C_4CF8;
pub const R610DE_418_7C4CF8: [u32; 7] = [0; 7];
pub const R610DE_418_F32_A_BITS: u32 = 0x418F_0CB3; // 17.881201
pub const R610DE_418_F32_B_BITS: u32 = 0x4217_FD7E; // 37.997551

/// sub_4180F0(a1): if *(u32*)(a1+0x66c)!=0 || dword_7C4CF8==0 returns
/// 37.997551, otherwise 17.881201.
pub fn r610de_4180f0(field_66c: u32, dword_7c4cf8: u32) -> f32 {
    if field_66c != 0 || dword_7c4cf8 == 0 {
        f32::from_bits(R610DE_418_F32_B_BITS)
    } else {
        f32::from_bits(R610DE_418_F32_A_BITS)
    }
}

// ===========================================================================
// 0x004208C0 -- mciSendStringA(status cdaudio number of tracks) -> atoi
// ===========================================================================
pub const R610DE_420_CMD_EA: u32 = 0x0059_2108;
pub const R610DE_420_CMD: &[u8] = b"status cdaudio number of tracks";
pub const R610DE_420_BUF_LEN: u32 = 0x80;
pub const R610DE_420_5CEA78_EA: u32 = 0x005C_EA78;
pub const R610DE_420_5CEA78: [i32; 7] = [0; 7];

/// atoi semantics of the helper at 0x54AA20 (leading spaces, optional sign,
/// decimal digits).
pub fn r610de_atoi(buf: &[u8]) -> i32 {
    let mut i = 0usize;
    while i < buf.len() && buf[i].is_ascii_whitespace() {
        i += 1;
    }
    let mut neg = false;
    if i < buf.len() && (buf[i] == b'+' || buf[i] == b'-') {
        neg = buf[i] == b'-';
        i += 1;
    }
    let mut v: i32 = 0;
    while i < buf.len() && buf[i].is_ascii_digit() {
        v = v.wrapping_mul(10).wrapping_add((buf[i] - b'0') as i32);
        i += 1;
    }
    if neg {
        -v
    } else {
        v
    }
}

/// sub_4208C0: mciSendStringA(cmd, buf, 0x80, null); r = atoi(buf);
/// dword_5CEA78 = r; return r.
pub fn r610de_4208c0(buf: &[u8]) -> i32 {
    r610de_atoi(buf)
}

// ===========================================================================
// 0x00464BB0 -- filter enumeration + sub_476460() cached result
// ===========================================================================
pub const R610DE_464_B80_EA: u32 = 0x007C_4B80;
pub const R610DE_464_CE0_EA: u32 = 0x007C_4CE0;
pub const R610DE_464_B80_0: [u32; 7] = [1; 7];
pub const R610DE_464_CE0: [u32; 7] = [1; 7];

/// sub_464BB0(a1, a2): calls sub_451060(&7C4B80, &7C4CE0, a1, 0) (result
/// ignored), then result = sub_476460() (takes no argument), *a2 = result,
/// return result.
pub fn r610de_464bb0(
    mut sub_451060: impl FnMut() -> i32,
    mut sub_476460: impl FnMut() -> i32,
) -> (i32, i32) {
    let _ignored = sub_451060();
    let result = sub_476460();
    (result, result)
}

// ===========================================================================
// 0x00472940 -- two non-zero predicates collapsed to 0/1
// ===========================================================================
/// sub_472940(a1): r = sub_473450(a1); if sub_472CC0(r)!=0 return 1;
/// if sub_472D40(r)!=0 return 1; return sub_472D40(r) (==0).
pub fn r610de_472940(sub_472cc0_result: i32, sub_472d40_result: i32) -> i32 {
    if sub_472cc0_result != 0 {
        1
    } else if sub_472d40_result != 0 {
        1
    } else {
        sub_472d40_result
    }
}

// ===========================================================================
// 0x004756A0 -- sprintf("%sCars\\%s\\car.FEC", base, car)
// ===========================================================================
pub const R610DE_475_FMT_EA: u32 = 0x0059_4528;
pub const R610DE_475_FMT: &[u8] = b"%sCars\\%s\\car.FEC";

/// sub_4756A0(a1, a2): v4=sub_472720(a1); v2=sub_4FC9D0(1);
/// sprintf(a2, "%sCars\\%s\\car.FEC", v2, v4).
pub fn r610de_4756a0(base: &str, car: &str) -> String {
    format!("{base}Cars\\{car}\\car.FEC")
}

// ===========================================================================
// 0x004729A0 -- node flag bit 0x20 gated by sub_472EA0
// ===========================================================================
pub const R610DE_472_FLAG_OFFSET: u32 = 0x378;
pub const R610DE_472_FLAG_MASK: u32 = 0x20;

/// sub_4729A0(a1): if sub_472EA0(a1)!=0 return 0; return
/// *(u32*)(sub_4734F0(a1)+0x378) & 0x20.
pub fn r610de_4729a0(sub_472ea0_result: i32, node_dword_378: u32) -> u32 {
    if sub_472ea0_result != 0 {
        0
    } else {
        node_dword_378 & R610DE_472_FLAG_MASK
    }
}

// ===========================================================================
// 0x00521740 -- state-dependent +2 / +48 pointer offset
// ===========================================================================
pub const R610DE_521_7C4D24_EA: u32 = 0x007C_4D24;
pub const R610DE_521_82651C_EA: u32 = 0x0082_651C;
pub const R610DE_521_8574D4_EA: u32 = 0x0085_74D4;
pub const R610DE_521_7C4D24: [u32; 7] = [0; 7];
pub const R610DE_521_82651C: [u32; 7] = [0; 7];
pub const R610DE_521_8574D4: [u32; 7] = [0x119, 0xEA, 0xEA, 0x150, 0x151, 0x0, 0xEC];

/// sub_521740: if dword_7C4D24!=0 && dword_82651C!=0 return 0;
/// if dword_82651C==2 return dword_8574D4+48 else +2.
pub fn r610de_521740(dword_7c4d24: u32, dword_82651c: u32, dword_8574d4: u32) -> u32 {
    if dword_7c4d24 != 0 && dword_82651c != 0 {
        return 0;
    }
    if dword_82651c == 2 {
        dword_8574d4.wrapping_add(48)
    } else {
        dword_8574d4.wrapping_add(2)
    }
}

// ===========================================================================
// 0x00431820 -- allocate 0x30 zeroed bytes (tag 0x59284D, align 0x10)
// ===========================================================================
pub const R610DE_431_TAG_EA: u32 = 0x0059_284D;
pub const R610DE_431_SIZE: u32 = 0x30;
pub const R610DE_431_ALIGN: u32 = 0x10;
pub const R610DE_431_ZERO_BYTES: usize = 0x30;
/// First byte of the tag string at 0x59284D is 0 in all seven dumps.
pub const R610DE_431_TAG_FIRST: [u8; 7] = [0; 7];

/// sub_431820(): p = sub_545990(0x59284D, 0x30, 0x10); sub_546C10(p, 0, 0x30);
/// return p.  Returns (pointer, zeroed byte count).
pub fn r610de_431820(allocated: u32) -> (u32, usize) {
    (allocated, R610DE_431_ZERO_BYTES)
}

// ===========================================================================
// 0x00472C80 -- predicate OR dword_689FBC pointer equality
// ===========================================================================
pub const R610DE_472_689FBC_EA: u32 = 0x0068_9FBC;
pub const R610DE_472_689FBC: [u32; 7] = [0x16; 7];

/// sub_472C80(a1): sub_472D10(a1)!=0 || a1==dword_689FBC.
pub fn r610de_472c80(sub_472d10_result: i32, a1: u32, dword_689fbc: u32) -> bool {
    sub_472d10_result != 0 || a1 == dword_689fbc
}

// ===========================================================================
// 0x004735D0 -- signed i16-count indexed u32 offset lookup
// ===========================================================================
/// View of the struct at a1: i16 count at +0, u32 base at +4, u32* offsets at +8.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R610De4735View<'a> {
    pub count: i16,
    pub base: u32,
    pub offsets: &'a [u32],
}

/// sub_4735D0(a1, a2): if `(i32)(i16)*a1 - 1 >= a2` return
/// `*(u32*)(a1+4) + *(u32*)(*(u32*)(a1+8) + 4*a2)`, else 0.
/// Negative indices would read before the table in x86; guarded to 0 here.
pub fn r610de_4735d0(view: R610De4735View<'_>, index: i32) -> u32 {
    if index < 0 || (view.count as i32 - 1) < index {
        return 0;
    }
    let off = view.offsets.get(index as usize).copied().unwrap_or(0);
    view.base.wrapping_add(off)
}

// ===========================================================================
// 0x004738B0 -- resolve node then delegate to sub_4737A0
// ===========================================================================
/// sub_4738B0(a1): v2=sub_4734F0(a1); return v2 != 0 && sub_4737A0(v2).
pub fn r610de_4738b0(node: Option<u32>, mut sub_4737a0: impl FnMut(u32) -> bool) -> bool {
    match node {
        Some(n) => sub_4737a0(n),
        None => false,
    }
}

// ===========================================================================
// 0x004C65E0 -- 18-byte record index clamp
// ===========================================================================
pub const R610DE_4C_COUNT_EA: u32 = 0x0078_477C;
pub const R610DE_4C_BASE_EA: u32 = 0x0078_4780;
pub const R610DE_4C_STRIDE: i32 = 18;
pub const R610DE_4C_COUNT: [u32; 7] = [0; 7];
/// First two 18-byte records at 0x784780, zero in all seven dumps.
pub const R610DE_4C_FIRST_RECORDS: [[u8; 18]; 2] = [[0; 18]; 2];

/// sub_4C65E0(a1): v1 = (count-1 > a1) ? a1 : count-2; return 0x784780+18*v1.
/// (signed comparison; with the dumped count 0, v1 becomes -2).
pub fn r610de_4c65e0(count: i32, a1: i32) -> u32 {
    let v1 = if count.wrapping_sub(1) > a1 {
        a1
    } else {
        count.wrapping_sub(2)
    };
    R610DE_4C_BASE_EA.wrapping_add(R610DE_4C_STRIDE.wrapping_mul(v1) as u32)
}

// ===========================================================================
// 0x0053D4F0 -- select table by a1==1, byte at 36*a2
// ===========================================================================
pub const R610DE_53_BASE0_EA: u32 = 0x008B_0068;
pub const R610DE_53_BASE1_EA: u32 = 0x008B_0770;
pub const R610DE_53_STRIDE: u32 = 36;
/// Byte at base+36*i for i=0..15 is 1 in all seven dumps (both bases).
pub const R610DE_53_FIRST_BYTES: [u8; 16] = [1; 16];

/// sub_53D4F0(a1, a2): base = (a1==1) ? 0x8B0770 : 0x8B0068;
/// return *(u8*)(base + 36*a2).
pub fn r610de_53d4f0(a1: i32, a2: i32) -> u32 {
    let base = if a1 == 1 {
        R610DE_53_BASE1_EA
    } else {
        R610DE_53_BASE0_EA
    };
    base.wrapping_add(R610DE_53_STRIDE.wrapping_mul(a2 as u32))
}

// ===========================================================================
// 0x004206B0 -- release cached stream handle at 0x5CF0A0
// ===========================================================================
pub const R610DE_420_5CF098_EA: u32 = 0x005C_F098;
pub const R610DE_420_5CF0A0_EA: u32 = 0x005C_F0A0;
pub const R610DE_420_5CF0A0: [u32; 7] = [
    0x0634_EA28,
    0x039C_69C8,
    0x03A7_6D58,
    0x039D_EA28,
    0x039C_5490,
    0x0687_14C8,
    0x0394_69C8,
];
pub const R610DE_420_5CF098: [u32; 7] = [0; 7];

/// sub_4206B0: result = sub_54A8AC(-1); if dword_5CF0A0[0]!=0 {
/// dword_5CF098[0]=-1; result=sub_545B30(dword_5CF0A0[0]); dword_5CF0A0[0]=0; }
/// return result.  Returns (result, final 5CF0A0, written -1 flag).
pub fn r610de_4206b0(
    initial_5cf0a0: u32,
    sub_54a8ac_result: i32,
    sub_545b30_result: i32,
) -> (i32, u32, Option<i32>) {
    if initial_5cf0a0 != 0 {
        (sub_545b30_result, 0, Some(-1))
    } else {
        (sub_54a8ac_result, initial_5cf0a0, None)
    }
}

// ===========================================================================
// 0x0051A320 -- six-argument forwarder unpacking a 4-dword record
// ===========================================================================
/// sub_51A320(s, a2, a3): calls sub_539E60(s[0], s[1], s[2], s[3], a2, a3).
pub fn r610de_51a320(record: [u32; 4], a2: u32, a3: u32) -> [u32; 6] {
    [record[0], record[1], record[2], record[3], a2, a3]
}

// ===========================================================================
// 0x00587EC0 -- linear search of 32 pointer slots calling sub_564F18(*p)
// ===========================================================================
pub const R610DE_58_TABLE_EA: u32 = 0x00A1_1230;
pub const R610DE_58_TABLE_LEN: usize = 32;
pub const R610DE_58_NONNULL_COUNT: [u32; 7] = [1; 7];
pub const R610DE_58_PTR: [u32; 7] = [
    0x0536_EB20,
    0x029D_EB20,
    0x02A8_EB20,
    0x029F_EB20,
    0x029D_EB20,
    0x029D_EB20,
    0x0295_EB20,
];
/// First dword of the single non-null slot per dump (fed to sub_564F18).
pub const R610DE_58_FIRST_DWORD: [u32; 7] = [1255, 1255, 1288, 1255, 1255, 65, 1453];

/// sub_587EC0(a1): for i in 0..32: p=dword_A11230[i]; if p!=null &&
/// sub_564F18(*p)==a1 return i; return -1.
pub fn r610de_587ec0(key: i32, ids: &[Option<i32>]) -> i32 {
    for (i, id) in ids.iter().enumerate().take(R610DE_58_TABLE_LEN) {
        if let Some(v) = id {
            if *v == key {
                return i as i32;
            }
        }
    }
    -1
}

// ===========================================================================
// 0x004216A0 -- lazy init + set cdaudio door closed
// ===========================================================================
pub const R610DE_421_CMD_EA: u32 = 0x0059_228A;
pub const R610DE_421_CMD: &[u8] = b"set cdaudio door closed";
pub const R610DE_421_5CEA5C_EA: u32 = 0x005C_EA5C;
pub const R610DE_421_5CEA60_EA: u32 = 0x005C_EA60;
pub const R610DE_421_5CEA5C: [u32; 7] = [0; 7];
pub const R610DE_421_5CEA60: [u32; 7] = [0; 7];

/// sub_4216A0: if dword_5CEA5C==0 call sub_4216E0(); dword_5CEA60=0;
/// return mciSendStringA("set cdaudio door closed", null, 0, null).
/// Returns (calls_sub_4216E0, final 5CEA60, mci result).
pub fn r610de_4216a0(dword_5cea5c: u32, mci_result: i32) -> (bool, u32, i32) {
    (dword_5cea5c == 0, 0, mci_result)
}

// ===========================================================================
// 0x00431B20 -- count linked-list nodes via next at +0x28
// ===========================================================================
pub const R610DE_431B_LINK_OFFSET: u32 = 0x28;

/// sub_431B20(a1): v = *(*(a1+4)+0x28); count nodes while v!=0, v=*(v+0x28).
pub fn r610de_431b20(first: u32, mut next: impl FnMut(u32) -> u32) -> u32 {
    let mut v = first;
    let mut n = 0u32;
    while v != 0 {
        n = n.wrapping_add(1);
        v = next(v);
    }
    n
}

// ===========================================================================
// 0x0047F180 -- three-way table pointer selector
// ===========================================================================
pub const R610DE_47_TABLE1_EA: u32 = 0x005B_476A;
pub const R610DE_47_TABLE2_EA: u32 = 0x005B_4792;
/// 16 i16 words at each table, identical 7/7 dumps.
pub const R610DE_47_WORDS: [i16; 16] = [1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0];

/// sub_47F180(a1): 0 -> null; 1 -> 0x5B476A; 2 -> 0x5B4792; else null.
pub fn r610de_47f180(a1: u32) -> Option<u32> {
    match a1 {
        1 => Some(R610DE_47_TABLE1_EA),
        2 => Some(R610DE_47_TABLE2_EA),
        _ => None,
    }
}

// ===========================================================================
// 0x004D1C40 -- reject four stream-state type ids
// ===========================================================================
pub const R610DE_4D_7C4D24_EA: u32 = 0x007C_4D24;
pub const R610DE_4D_TABLE_EA: u32 = 0x0066_1A88;
pub const R610DE_4D_TYPE_OFFSET: u32 = 0x10;
pub const R610DE_4D_REJECTED: [u32; 4] = [0x12, 0x27, 0x31, 2];
/// v0 = *(u32*)(*(u32*)(dword_661A88[dword_7C4D24]+0x218)+0x10);
/// dialog dump has dword_661A88[0] == 0 (chain not readable), others = 16.
pub const R610DE_4D_V0: [Option<u32>; 7] = [
    Some(16),
    Some(16),
    Some(16),
    Some(16),
    Some(16),
    None,
    Some(16),
];

/// sub_4D1C40: returns v0 != 18 && v0 != 39 && v0 != 49 && v0 != 2.
pub fn r610de_4d1c40(v0: u32) -> bool {
    !R610DE_4D_REJECTED.contains(&v0)
}

// ===========================================================================
// 0x0052E300 -- stream record getter with error message
// ===========================================================================
pub const R610DE_52_MSG_EA: u32 = 0x0059_F603;
pub const R610DE_52_MSG: &[u8] = b"STREAM_gettable - invalid stream handle\n";

/// sub_52E300(a1): if sub_52C700(a1,&v2,&v3)==0 return *(u32*)(v3+8);
/// else sub_4010E0("STREAM_gettable - invalid stream handle\n"), return 0.
pub fn r610de_52e300(sub_52c700_result: i32, v3_dword8: u32) -> u32 {
    if sub_52c700_result == 0 {
        v3_dword8
    } else {
        0
    }
}

// ===========================================================================
// 0x00566A34 -- env-var name builder: toupper(prefix + '_' + suffix)
// ===========================================================================
pub const R610DE_566_BUFSIZE: usize = 0x100;

/// sub_566A34(prefix@ebp, suffix@ebx): copy prefix, append '_', copy suffix
/// (max 256-byte stack buffer), toupper whole string (0x566AC0), getenv
/// (0x55B840).  Returns the uppercased name.
pub fn r610de_566a34(prefix: &str, suffix: &str) -> String {
    let mut out = format!("{prefix}_{suffix}");
    out.make_ascii_uppercase();
    out
}

// ===========================================================================
// 0x00576660 -- unregister a stream object from 0x9EC374/0x9EC358
// ===========================================================================
pub const R610DE_576_GLOBAL_A_EA: u32 = 0x009E_C374;
pub const R610DE_576_GLOBAL_B_EA: u32 = 0x009E_C358;
pub const R610DE_576_GLOBAL_A: [u32; 4] = [0; 4];
pub const R610DE_576_GLOBAL_B: [u32; 2] = [0; 2];

/// sub_576660(a1): if sub_56E120(&0x9EC374, *a1, a2)!=0 {
/// *(*a1+0x28)=0; (*(*(a1+4)+4))(); (*(*(a1)+0x1c))(); sub_56DF30(&0x9EC358, *a1); }
/// `calls` records the three observed calls in order; returns whether the
/// cleanup branch ran.
pub fn r610de_576660(
    sub_56e120_result: i32,
    obj_field_28: &mut u32,
    calls: &mut Vec<&'static str>,
) -> bool {
    if sub_56e120_result == 0 {
        return false;
    }
    *obj_field_28 = 0;
    calls.push("vtable4");
    calls.push("vt1c");
    calls.push("sub_56df30");
    true
}

// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r610de_code_pins_cover_all_28() {
        assert_eq!(R610DE_CODE_EA.len(), 28);
        assert_eq!(R610DE_CODE_LEN.len(), 28);
        assert_eq!(R610DE_CODE_SHA256.len(), 28);
        assert_eq!(R610DE_DUMPS.len(), 7);
        for i in 0..28 {
            assert_eq!(R610DE_CODE_SHA256[i].len(), 64, "row {i}");
            assert!((49..=58).contains(&R610DE_CODE_LEN[i]), "row {i}");
        }
        let mut sorted = R610DE_CODE_SHA256.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), 28);
    }

    #[test]
    fn r610de_4194f0_dump_flag_504() {
        assert_eq!(R610DE_419_FLAG_OFFSET, 504);
        assert_eq!(r610de_4194f0(0), R610De419Tail::ReturnA1);
        assert_eq!(r610de_4194f0(1), R610De419Tail::CallSub410290);
        assert_eq!(r610de_4194f0(0xFE), R610De419Tail::ReturnA1);
        assert_eq!(r610de_4194f0(0xFF), R610De419Tail::CallSub410290);
    }

    #[test]
    fn r610de_451c30_dump_table_and_scale() {
        assert_eq!(R610DE_451_INDEX_OFFSET, 100);
        assert_eq!(R610DE_451_TABLE[0], 26);
        assert_eq!(f64::from_bits(R610DE_451_SCALE_BITS), 0.01);
        assert_eq!(r610de_451c30(0), 0.26_f32);
        assert_eq!(r610de_451c30(1), 0.51_f32);
        assert_eq!(r610de_451c30(2), 0.17_f32);
        assert_eq!(r610de_451c30(3), 0.99_f32);
        assert_eq!(r610de_451c30(0).to_bits(), 0x3E85_1EB8);
    }

    #[test]
    fn r610de_515890_dump_object_zero_and_callback() {
        assert_eq!(R610DE_515_OBJ_EA, 0x0085_2758);
        assert_eq!(R610DE_515_CALLBACK_EA, 0x0051_5DE0);
        assert!(R610DE_515_OBJ_HEAD.iter().all(|&v| v == 0));
        assert!(!r610de_515890(0));
        assert!(r610de_515890(1));
        assert!(r610de_515890(-1));
    }

    #[test]
    fn r610de_4736d0_null_guard_and_ctx_offset() {
        assert_eq!(R610DE_473_CTX_OFFSET, 4);
        assert_eq!(r610de_4736d0(0), (-1, None));
        assert_eq!(r610de_4736d0(0x1000), (0, Some(0x1004)));
    }

    #[test]
    fn r610de_545600_dump_slots_len_flag() {
        assert_eq!(R610DE_545_LEN_OFFSET, 48);
        assert_eq!(R610DE_545_FLAG_OFFSET, 53);
        for i in 0..7 {
            assert_eq!(R610DE_545_LEN[i], 0);
            assert_eq!(R610DE_545_FLAG[i] & 1, 0);
            assert_ne!(R610DE_545_SLOT0_PTR[i], 0);
            assert_eq!(R610DE_545_SLOT0_PTR[i], R610DE_545_SLOT1_PTR[i]);
        }
        assert_eq!(r610de_545600(Some(b"abc"), 0, 0), 0);
        assert_eq!(r610de_545600(None, 0, 1), 0);
        assert_eq!(r610de_545600(Some(b"abc"), 5, 1), 9);
    }

    #[test]
    fn r610de_4180f0_dump_7c4cf8_zero_selects_38() {
        assert_eq!(R610DE_418_FIELD_OFFSET, 0x66C);
        assert!(R610DE_418_7C4CF8.iter().all(|&v| v == 0));
        for i in 0..7 {
            let v = r610de_4180f0(0, R610DE_418_7C4CF8[i]);
            assert_eq!(v.to_bits(), 0x4217_FD7E);
            assert_eq!(v, 37.997551_f32);
        }
        assert_eq!(r610de_4180f0(0, 1).to_bits(), 0x418F_0CB3);
        assert_eq!(r610de_4180f0(0, 1), 17.881201_f32);
        assert_eq!(r610de_4180f0(7, 1).to_bits(), 0x4217_FD7E);
    }

    #[test]
    fn r610de_4208c0_dump_command_and_atoi() {
        assert_eq!(R610DE_420_CMD, b"status cdaudio number of tracks");
        assert_eq!(R610DE_420_CMD.len(), 31);
        assert_eq!(R610DE_420_BUF_LEN, 0x80);
        assert!(R610DE_420_5CEA78.iter().all(|&v| v == 0));
        assert_eq!(r610de_4208c0(b"12"), 12);
        assert_eq!(r610de_4208c0(b"  -7 tracks"), -7);
        assert_eq!(r610de_4208c0(b"0"), 0);
    }

    #[test]
    fn r610de_464bb0_dump_filter_and_result_flow() {
        assert!(R610DE_464_B80_0.iter().all(|&v| v == 1));
        assert!(R610DE_464_CE0.iter().all(|&v| v == 1));
        let order = std::cell::RefCell::new(Vec::new());
        let (ret, stored) = r610de_464bb0(
            || {
                order.borrow_mut().push("451060");
                77
            },
            || {
                order.borrow_mut().push("476460");
                0x55
            },
        );
        assert_eq!(*order.borrow(), ["451060", "476460"]);
        assert_eq!((ret, stored), (0x55, 0x55));
    }

    #[test]
    fn r610de_472940_two_predicates() {
        assert_eq!(r610de_472940(0, 0), 0);
        assert_eq!(r610de_472940(1, 0), 1);
        assert_eq!(r610de_472940(0, 3), 1);
        assert_eq!(r610de_472940(1, 3), 1);
    }

    #[test]
    fn r610de_4756a0_dump_format_string() {
        assert_eq!(R610DE_475_FMT, b"%sCars\\%s\\car.FEC");
        assert_eq!(R610DE_475_FMT.len(), 17);
        assert_eq!(r610de_4756a0("", "F50"), "Cars\\F50\\car.FEC");
        assert_eq!(
            r610de_4756a0("C:\\NFS4\\", "viper"),
            "C:\\NFS4\\Cars\\viper\\car.FEC"
        );
    }

    #[test]
    fn r610de_4729a0_flag_bit_gate() {
        assert_eq!(R610DE_472_FLAG_OFFSET, 888);
        assert_eq!(R610DE_472_FLAG_MASK, 0x20);
        assert_eq!(r610de_4729a0(1, 0x20), 0);
        assert_eq!(r610de_4729a0(0, 0x20), 0x20);
        assert_eq!(r610de_4729a0(0, 0xFFFFFFFF), 0x20);
        assert_eq!(r610de_4729a0(0, 0x1F), 0);
    }

    #[test]
    fn r610de_521740_dump_globals_and_offsets() {
        assert!(R610DE_521_7C4D24.iter().all(|&v| v == 0));
        assert!(R610DE_521_82651C.iter().all(|&v| v == 0));
        assert_eq!(
            R610DE_521_8574D4,
            [0x119, 0xEA, 0xEA, 0x150, 0x151, 0x0, 0xEC]
        );
        for i in 0..7 {
            assert_eq!(
                r610de_521740(
                    R610DE_521_7C4D24[i],
                    R610DE_521_82651C[i],
                    R610DE_521_8574D4[i]
                ),
                R610DE_521_8574D4[i] + 2,
                "dump {i}"
            );
        }
        assert_eq!(r610de_521740(1, 1, 0x100), 0);
        assert_eq!(r610de_521740(1, 0, 0x100), 0x102);
        assert_eq!(r610de_521740(0, 2, 0x100), 0x130);
    }

    #[test]
    fn r610de_431820_alloc_48_zeroed() {
        assert_eq!(R610DE_431_SIZE, 0x30);
        assert_eq!(R610DE_431_ALIGN, 0x10);
        assert_eq!(R610DE_431_ZERO_BYTES, 48);
        assert!(R610DE_431_TAG_FIRST.iter().all(|&v| v == 0));
        assert_eq!(r610de_431820(0x2000_0000), (0x2000_0000, 48));
    }

    #[test]
    fn r610de_472c80_dump_689fbc_22() {
        assert!(R610DE_472_689FBC.iter().all(|&v| v == 0x16));
        assert!(r610de_472c80(1, 0, 0x16));
        assert!(r610de_472c80(0, 0x16, 0x16));
        assert!(!r610de_472c80(0, 0x17, 0x16));
    }

    #[test]
    fn r610de_4735d0_signed_count_lookup() {
        let view = R610De4735View {
            count: 3,
            base: 0x1000,
            offsets: &[10, 20, 30],
        };
        assert_eq!(r610de_4735d0(view, 0), 0x100A);
        assert_eq!(r610de_4735d0(view, 2), 0x101E);
        assert_eq!(r610de_4735d0(view, 3), 0);
        assert_eq!(r610de_4735d0(view, -1), 0);
        let empty = R610De4735View {
            count: 0,
            base: 0x1000,
            offsets: &[],
        };
        assert_eq!(r610de_4735d0(empty, 0), 0);
        assert_eq!(r610de_4735d0(empty, -1), 0);
    }

    #[test]
    fn r610de_4738b0_node_then_predicate() {
        let mut seen = None;
        assert!(!r610de_4738b0(None, |n| {
            seen = Some(n);
            true
        }));
        assert_eq!(seen, None);
        assert!(r610de_4738b0(Some(0x1234), |n| {
            seen = Some(n);
            n == 0x1234
        }));
        assert_eq!(seen, Some(0x1234));
        assert!(!r610de_4738b0(Some(5), |_| false));
    }

    #[test]
    fn r610de_4c65e0_dump_count_zero_clamp() {
        assert_eq!(R610DE_4C_STRIDE, 18);
        assert!(R610DE_4C_COUNT.iter().all(|&v| v == 0));
        assert!(R610DE_4C_FIRST_RECORDS.iter().flatten().all(|&b| b == 0));
        assert_eq!(r610de_4c65e0(0, 0), 0x0078_475C);
        assert_eq!(r610de_4c65e0(0, -3), 0x0078_474A);
        assert_eq!(r610de_4c65e0(5, 0), 0x0078_4780);
        assert_eq!(r610de_4c65e0(5, 4), 0x0078_4780 + 54);
        assert_eq!(r610de_4c65e0(5, 5), 0x0078_4780 + 54);
    }

    #[test]
    fn r610de_53d4f0_dump_tables_stride36() {
        assert_eq!(R610DE_53_BASE1_EA - R610DE_53_BASE0_EA, 36 * 50);
        assert!(R610DE_53_FIRST_BYTES.iter().all(|&b| b == 1));
        assert_eq!(r610de_53d4f0(0, 0), R610DE_53_BASE0_EA);
        assert_eq!(r610de_53d4f0(1, 0), R610DE_53_BASE1_EA);
        assert_eq!(r610de_53d4f0(2, 0), R610DE_53_BASE0_EA);
        assert_eq!(r610de_53d4f0(0, 3), R610DE_53_BASE0_EA + 108);
        assert_eq!(r610de_53d4f0(1, 3), R610DE_53_BASE1_EA + 108);
    }

    #[test]
    fn r610de_4206b0_dump_nonzero_5cf0a0_cleanup() {
        assert!(R610DE_420_5CF0A0.iter().all(|&p| p != 0));
        assert!(R610DE_420_5CF098.iter().all(|&v| v == 0));
        for i in 0..7 {
            let (ret, final_5cf0a0, written) = r610de_4206b0(R610DE_420_5CF0A0[i], 11, 22);
            assert_eq!(ret, 22, "dump {i}");
            assert_eq!(final_5cf0a0, 0, "dump {i}");
            assert_eq!(written, Some(-1), "dump {i}");
        }
        assert_eq!(r610de_4206b0(0, 11, 22), (11, 0, None));
    }

    #[test]
    fn r610de_51a320_unpack_four_dwords() {
        assert_eq!(
            r610de_51a320([0x11, 0x22, 0x33, 0x44], 0x55, 0x66),
            [0x11, 0x22, 0x33, 0x44, 0x55, 0x66]
        );
    }

    #[test]
    fn r610de_587ec0_dump_table_first_dwords() {
        assert_eq!(R610DE_58_TABLE_LEN, 32);
        assert!(R610DE_58_NONNULL_COUNT.iter().all(|&v| v == 1));
        for i in 0..7 {
            assert_ne!(R610DE_58_PTR[i], 0);
            let mut ids = [None; 32];
            ids[0] = Some(R610DE_58_FIRST_DWORD[i] as i32);
            assert_eq!(
                r610de_587ec0(R610DE_58_FIRST_DWORD[i] as i32, &ids),
                0,
                "dump {i}"
            );
            assert_eq!(r610de_587ec0(-1, &ids), -1);
        }
        let mut ids = [None; 32];
        ids[5] = Some(99);
        ids[31] = Some(7);
        assert_eq!(r610de_587ec0(99, &ids), 5);
        assert_eq!(r610de_587ec0(7, &ids), 31);
    }

    #[test]
    fn r610de_4216a0_dump_command_and_globals() {
        assert_eq!(R610DE_421_CMD, b"set cdaudio door closed");
        assert_eq!(R610DE_421_CMD.len(), 23);
        assert!(R610DE_421_5CEA5C.iter().all(|&v| v == 0));
        assert!(R610DE_421_5CEA60.iter().all(|&v| v == 0));
        for i in 0..7 {
            let (init, final_60, mci) = r610de_4216a0(R610DE_421_5CEA5C[i], 0);
            assert!(init, "dump {i}");
            assert_eq!(final_60, 0, "dump {i}");
            assert_eq!(mci, 0, "dump {i}");
        }
        assert_eq!(r610de_4216a0(1, 5), (false, 0, 5));
    }

    #[test]
    fn r610de_431b20_linked_list_count() {
        assert_eq!(R610DE_431B_LINK_OFFSET, 0x28);
        let nodes = [0x100u32, 0x200, 0x300];
        let next = |v: u32| match v {
            0x100 => 0x200,
            0x200 => 0x300,
            _ => 0,
        };
        assert_eq!(r610de_431b20(nodes[0], next), 3);
        assert_eq!(r610de_431b20(0, next), 0);
    }

    #[test]
    fn r610de_47f180_dump_selector_and_words() {
        assert!(R610DE_47_WORDS[..7].iter().all(|&w| w == 1));
        assert!(R610DE_47_WORDS[7..].iter().all(|&w| w == 0));
        assert_eq!(r610de_47f180(0), None);
        assert_eq!(r610de_47f180(1), Some(0x005B_476A));
        assert_eq!(r610de_47f180(2), Some(0x005B_4792));
        assert_eq!(r610de_47f180(3), None);
        assert_eq!(r610de_47f180(u32::MAX), None);
    }

    #[test]
    fn r610de_4d1c40_dump_chain_and_rejected_types() {
        assert_eq!(R610DE_4D_REJECTED, [0x12, 0x27, 0x31, 2]);
        assert_eq!(R610DE_4D_V0[0], Some(16));
        assert!(R610DE_4D_V0[5].is_none());
        for v in R610DE_4D_V0.iter().flatten() {
            assert!(r610de_4d1c40(*v), "v0={v}");
        }
        for v in R610DE_4D_REJECTED {
            assert!(!r610de_4d1c40(v));
        }
        assert!(r610de_4d1c40(0));
    }

    #[test]
    fn r610de_52e300_dump_message_and_result() {
        assert_eq!(R610DE_52_MSG, b"STREAM_gettable - invalid stream handle\n");
        assert_eq!(R610DE_52_MSG.len(), 40);
        assert_eq!(r610de_52e300(0, 0x1234), 0x1234);
        assert_eq!(r610de_52e300(1, 0x1234), 0);
        assert_eq!(r610de_52e300(-1, 0x1234), 0);
    }

    #[test]
    fn r610de_566a34_env_name_uppercased() {
        assert_eq!(R610DE_566_BUFSIZE, 256);
        assert_eq!(r610de_566a34("Foo", "Bar"), "FOO_BAR");
        assert_eq!(r610de_566a34("", ""), "_");
        assert_eq!(r610de_566a34("nfs4", "data"), "NFS4_DATA");
    }

    #[test]
    fn r610de_576660_dump_globals_and_cleanup_order() {
        assert!(R610DE_576_GLOBAL_A.iter().all(|&v| v == 0));
        assert!(R610DE_576_GLOBAL_B.iter().all(|&v| v == 0));
        let mut field = 0xDEAD;
        let mut calls = Vec::new();
        assert!(!r610de_576660(0, &mut field, &mut calls));
        assert_eq!(field, 0xDEAD);
        assert!(calls.is_empty());
        assert!(r610de_576660(1, &mut field, &mut calls));
        assert_eq!(field, 0);
        assert_eq!(calls, ["vtable4", "vt1c", "sub_56df30"]);
    }
}
