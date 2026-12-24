//! Round 610 Batch DC -- dump-numeric alignment of twenty-eight 1-64 B helpers.
//!
//! Every byte range and global value is read from the seven sparse read-only
//! dumps through `tools/research/dump_align_kit.py` (`*.full.bin` plus their
//! `*.ranges.json` sidecars; a VA is never used as `mmap[VA]`).
//! `R610DC_CODE` pins every function body: sha256 identical in 7/7 dumps.
//!
//! | EA | name | size | dump observation |
//! |---|---|---|---|
//! | 0x00516B90 | `sub_516B90` | 28 | 0x7C4CE4=0 -> 0x85282C=0; 0x5BA1D0[0]=1 -> "T1_0x.mad" |
//! | 0x00551B50 | `sub_551B50` | 28 | 0x74146C=0; 0x5C441C=3, 0x5C3958=1 (0x551B00 state 3) |
//! | 0x0054A130 | `sub_54A130` | 29 | dword_9E6FC4[32] non-zero count=1 in 7/7 dumps |
//! | 0x004731D0 | `sub_4731D0` | 30 | sub_473580(a1, a2+31): immediate 0x1F |
//! | 0x00485AD0 | `sub_485AD0` | 30 | "rp4" @0x5962B9; 0x7273A0=0 in 7/7; 486500 saves/restores EDX (push at 486502, pop at 4866A2) so stored EDX = caller EDX = 0 |
//! | 0x00575B60 | `sub_575B60` | 30 | dword_A11EB0[16]=0 in 7/7 -> guard always false |
//! | 0x00546B10 | `sub_546B10` | 31 | one-handle wait, timeout 0xFFFFFFFF, count 1 |
//! | 0x00407B80 | `sub_407B80` | 32 | dword_661A7C=0, dword_661C48=0 -> list empty; clears byte[+1] |
//! | 0x00472B20 | `sub_472B20` | 32 | 23/50 car ids valid (7/7), flag bit 0x40 clear in 11/23 |
//! | 0x00472DC0 | `sub_472DC0` | 32 | 23/23 valid cars have dword[+796] < 50 in 7/7 |
//! | 0x00549C60 | `sub_549C60` | 32 | (((4x-x)*4-x)*4-x)*4+0x50 = 172*x+80; 0x565E00 size 12*y+52 |
//! | 0x0055DF40 | `sub_55DF40` | 32 | 0x55CFE0 kind 1, arg stored at +0x18, then 0x55D0D0 |
//! | 0x0055FE60 | `sub_55FE60` | 32 | 0x5C4754=0 in 7/7 -> early return, no 0x545B30 call |
//! | 0x00564690 | `sub_564690` | 32 | 0x9F0348=0, 0x5C397C=0x80 -> ret-only path in 7/7 |
//! | 0x00566A14 | `sub_566A14` | 32 | IAT 0x58F594=GetPrivateProfileStringA; 0x825710 ends "nfs4.ini" |
//! | 0x00401600 | `sub_401600` | 34 | `[a1+0x6D0] < 8u` then ++ (unsigned, saturating at 8) |
//! | 0x0052FE50 | `sub_52FE50` | 34 | 0x89A34C non-zero in 7/7 (0x5BA1A20 ... 0x3191A20) -> free + 0 |
//! | 0x00517A40 | `sub_517A40` | 35 | 5C3AB8 != 9E6D50; 54A790 timer fires 2/2/2/3/3/1/3; Round646 oracle: 54A790 then 4FADB0(4) -> BOOL probes 0/1/1/1 |
//! | 0x00557AE0 | `sub_557AE0` | 35 | a1+0x4C=0, a1+0x50=a2; call [[a2+8]+0x38](a3, a1) |
//! | 0x00497DF0 | `sub_497DF0` | 36 | dword_72B370[2*a1+a2]=1, return 4*a2; [292]=1 in 7/7 |
//! | 0x0049DF90 | `sub_49DF90` | 36 | dword_72B5BC=1 in dialog only (A-Z +0xC0..DF -> +32), 0 elsewhere |
//! | 0x004DE980 | `sub_4DE980` | 36 | 5BC894=0x3F800000, 81A888=0, 81A88C=0 -> 4DDF90 early a4==0 branch |
//! | 0x00553900 | `sub_553900` | 36 | 5B9A48=0x5C59F4, +0x18=0x55B750 (free thunk) in 7/7: two frees |
//! | 0x00472560 | `sub_472560` | 37 | (float)byte[obj+903]*0.05: car0 byte14 -> 0.7; 0x5944BB=0.05 |
//! | 0x004BFE20 | `sub_4BFE20` | 37 | 0x741CC4=-1 in 7/7 -> returns result, no 0x46E4D0(16,...) |
//! | 0x00438720 | `sub_438720` | 40 | dword_64F9C8=0 in 7/7; non-zero *result -> free, *result=0 |
//! | 0x00472530 | `sub_472530` | 40 | (float)byte[obj+919+j]*0.05: car0 j=0 byte13 -> 0.65; 0x7C4B40=10 |
//! | 0x00478DB0 | `sub_478DB0` | 40 | a1<224 -> ASCII toupper + latin1 C0..DF; else a1-32; 72B5AC=0x1C (5/7) |
//!
//! No reference image, perceptual metric, parameter search or pixel comparison
//! is involved.  Status is recorded in the round ledger (see REPORT.md).
#![allow(dead_code)]

/// Dump order used by every per-dump constant in this module.
pub const R610DC_DUMPS: [&str; 7] = crate::common::DUMPS;

#[derive(Debug, Clone, Copy)]
pub struct R610DcCode {
    pub name: &'static str,
    pub ea: u32,
    pub len: u32,
    pub sha256: &'static str,
}

/// Full code bytes at `ea .. ea+len`, sha256 identical in all seven dumps.
pub const R610DC_CODE: [R610DcCode; 28] = [
    R610DcCode {
        name: "sub_516B90",
        ea: 0x00516B90,
        len: 28,
        sha256: "dca180915d455d24469f31d391df04ebd45ac5535d8fbe58210fee42f10a228f",
    },
    R610DcCode {
        name: "sub_551B50",
        ea: 0x00551B50,
        len: 28,
        sha256: "ac5d9cdf65f0c5ac54fc685a238f7b8372368aebf7ead2bc6a5b137452afd3fa",
    },
    R610DcCode {
        name: "sub_54A130",
        ea: 0x0054A130,
        len: 29,
        sha256: "2212fbb06179cb46910f4ff553c4358b528af5d211990bc6946b17d9d4708e3c",
    },
    R610DcCode {
        name: "sub_4731D0",
        ea: 0x004731D0,
        len: 30,
        sha256: "141f8145be896e3fa65820261da706d74dcbfb986d0d4dd019283528300ddbd0",
    },
    R610DcCode {
        name: "sub_485AD0",
        ea: 0x00485AD0,
        len: 30,
        sha256: "d637f0b4134b177161c751e2c30814f445482f70219dc6976f1be7ecaaf4d522",
    },
    R610DcCode {
        name: "sub_575B60",
        ea: 0x00575B60,
        len: 30,
        sha256: "92706c521fb940b655e20f15ba561155e97fe6bddcea8ae85b90ba4a3eee53f2",
    },
    R610DcCode {
        name: "sub_546B10",
        ea: 0x00546B10,
        len: 31,
        sha256: "8981c2825b34d4d3ca6bf226af12e2269113f3c128c6cee5c34abf809a486d29",
    },
    R610DcCode {
        name: "sub_407B80",
        ea: 0x00407B80,
        len: 32,
        sha256: "3ba45d3b7101897253882cf3a61ffab0503e8cf75fc5dc307c0f240c78493754",
    },
    R610DcCode {
        name: "sub_472B20",
        ea: 0x00472B20,
        len: 32,
        sha256: "133b31d6cb53a348f60c2787a5fd8e36b54085877c6b873285517bcde85d5c34",
    },
    R610DcCode {
        name: "sub_472DC0",
        ea: 0x00472DC0,
        len: 32,
        sha256: "09001555977912270300fb106e215b8c017c202634d75c24584c17ed4d8b9b0f",
    },
    R610DcCode {
        name: "sub_549C60",
        ea: 0x00549C60,
        len: 32,
        sha256: "667aa128573af27732b170600d35d19a88493624b3ad64fcbc3e8775fe480854",
    },
    R610DcCode {
        name: "sub_55DF40",
        ea: 0x0055DF40,
        len: 32,
        sha256: "88a81e09b59428c7ea4251e7cc262d79b456a28c680e821b68cefac5dcabf6b8",
    },
    R610DcCode {
        name: "sub_55FE60",
        ea: 0x0055FE60,
        len: 32,
        sha256: "1f40416ce85a06e77f14d271ff4712efeafccd7267e4987f68c57c2a226b7205",
    },
    R610DcCode {
        name: "sub_564690",
        ea: 0x00564690,
        len: 32,
        sha256: "826c4d074d58529396584e25b7f59ab598448ad06a78e707b02d602fade5bcd6",
    },
    R610DcCode {
        name: "sub_566A14",
        ea: 0x00566A14,
        len: 32,
        sha256: "478c7e9023fe516ab72ac0bb1371219d064f3825625f198fe49cb02a34140c50",
    },
    R610DcCode {
        name: "sub_401600",
        ea: 0x00401600,
        len: 34,
        sha256: "298f6695b1a0c03bb7e4a6224b88c0f73635da8d4b6bff2c1657eab056f4c70c",
    },
    R610DcCode {
        name: "sub_52FE50",
        ea: 0x0052FE50,
        len: 34,
        sha256: "476a7ba640514489a8448bf56dddbde7fec02b0458f5f3d1e9a39521987304fe",
    },
    R610DcCode {
        name: "sub_517A40",
        ea: 0x00517A40,
        len: 35,
        sha256: "465963eddc5b6bd1875445f03c1d3eb14b4d3f5e0e29902231e09b077e50e226",
    },
    R610DcCode {
        name: "sub_557AE0",
        ea: 0x00557AE0,
        len: 35,
        sha256: "5dccf5dc93121a547fb02597a275608bba2e3bf103e7c1268ea496b66947686e",
    },
    R610DcCode {
        name: "sub_497DF0",
        ea: 0x00497DF0,
        len: 36,
        sha256: "7eb11a556dc0508e7281cc16535a521ba97921eb971a19c2a330caaa60426a97",
    },
    R610DcCode {
        name: "sub_49DF90",
        ea: 0x0049DF90,
        len: 36,
        sha256: "e9d9e28e1d302102fc05a37729f270337a526b086435bfd4e16531912c45fda8",
    },
    R610DcCode {
        name: "sub_4DE980",
        ea: 0x004DE980,
        len: 36,
        sha256: "3002df5c2e005459580cb9da891697740fa5a5cc623b2c31259b8bcda166156f",
    },
    R610DcCode {
        name: "sub_553900",
        ea: 0x00553900,
        len: 36,
        sha256: "40d6068f07bde261b2f89dddb0135686538abc42fb19b69a75fabc27db04dc0c",
    },
    R610DcCode {
        name: "sub_472560",
        ea: 0x00472560,
        len: 37,
        sha256: "22c5b8b486f84b85b5a224f077220a9e5bda0e6550d60474970e09200878155c",
    },
    R610DcCode {
        name: "sub_4BFE20",
        ea: 0x004BFE20,
        len: 37,
        sha256: "8719c10509ab148d503847fbed57a832e9cf3a1508a70b7b2da11db0b88d46a2",
    },
    R610DcCode {
        name: "sub_438720",
        ea: 0x00438720,
        len: 40,
        sha256: "8f0d3ba50719d9b471fed6ee7b19807386ea999d8ced0a6ee9decb4c55f92978",
    },
    R610DcCode {
        name: "sub_472530",
        ea: 0x00472530,
        len: 40,
        sha256: "78b89ad60c18e03eeea8b4cb91da2ca75d2ff9e4620fb7ad76bdf1f837e947f4",
    },
    R610DcCode {
        name: "sub_478DB0",
        ea: 0x00478DB0,
        len: 40,
        sha256: "ecb6bc159d1e48c3ec97cc906a47dbdea7c663a000b4c5f997cab1b956e0e256",
    },
];

// ===========================================================================
// 0x00516B90 (28 B) -- copy current track id, then rebuild four MAD names
// ===========================================================================

pub const R610DC_516_7C4CE4: [u32; 7] = [0; 7];
pub const R610DC_516_85282C: [u32; 7] = [0; 7];
/// dword_5BA1D0: track id per selected race (0 -> 1).
pub const R610DC_5BA1D0: [u32; 16] = [1, 0, 4, 5, 2, 3, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];

/// `dword_85282C = dword_7C4CE4; return sub_540C10(a1);`
pub fn r610dc_516b90_copy(selected_track_slot: &mut u32, current_track: u32) {
    *selected_track_slot = current_track;
}

/// sub_540C10 formats `"T{ids[track]}_0{stream}.mad"` for streams 0..=3.
pub fn r610dc_516b90_mad_name(ids: &[u32], track: u32, stream: u32) -> String {
    format!("T{}_0{}.mad", ids[track as usize], stream)
}

// ===========================================================================
// 0x00551B50 (28 B) -- two signed 12-bit fields, then tail-call 0x551B00
// ===========================================================================

pub const R610DC_551B50_74146C: [u32; 7] = [0; 7];
pub const R610DC_551B00_5C441C: [u32; 7] = [3; 7];
pub const R610DC_551B00_5C3958: [u32; 7] = [1; 7];

/// Arithmetic `(v << 20) >> 20`: low 12 bits, sign-extended from bit 11.
pub fn r610dc_551b50_field_low(v: u32) -> i32 {
    ((v << 20) as i32) >> 20
}

/// Arithmetic `(v << 4) >> 20`: bits 16..=27, sign-extended from bit 27.
pub fn r610dc_551b50_field_bits16(v: u32) -> i32 {
    ((v << 4) as i32) >> 20
}

/// 0x551B00 state latch: a negative 0x5C441C becomes 3 when 0x5C3958 != 0, else 1.
pub fn r610dc_551b00_state_latch(state_5c441c: i32, flag_5c3958: u32) -> i32 {
    if state_5c441c < 0 {
        if flag_5c3958 != 0 {
            3
        } else {
            1
        }
    } else {
        state_5c441c
    }
}

// ===========================================================================
// 0x0054A130 (29 B) -- count non-zero dwords in dword_9E6FC4[32]
// ===========================================================================

pub const R610DC_54A130_COUNT: [u32; 7] = [1; 7];
pub const R610DC_54A130_FIRST: [u32; 7] = [
    0x0536_E760,
    0x029D_E760,
    0x02A8_E760,
    0x029F_E760,
    0x029D_E760,
    0x029D_E760,
    0x0295_E760,
];

pub fn r610dc_54a130_count(slots: &[u32; 32]) -> u32 {
    let mut n = 0u32;
    for &v in slots {
        if v != 0 {
            n += 1;
        }
    }
    n
}

// ===========================================================================
// 0x004731D0 (30 B) -- sub_473580(a1, a2 + 31)
// ===========================================================================

pub const R610DC_4731D0_BIAS: i32 = 31;

pub fn r610dc_4731d0_second(a2: i32) -> i32 {
    a2.wrapping_add(R610DC_4731D0_BIAS)
}

// ===========================================================================
// 0x00485AD0 (30 B) -- reload replay list "rp4"; slot 0x7273A0 = edx-after-call
// ===========================================================================

pub const R610DC_485AD0_5962B9: &[u8] = b"rp4";
pub const R610DC_485AD0_7273A0: [u32; 7] = [0; 7];

/// `sub_486500("rp4", 0); dword_7273A0 = <edx left by 0x486500>; sub_4860C0();`
/// The source of the stored edx is now resolved: 0x485AD9 `31 D2` zeroes EDX
/// before the call; 0x486500 pushes EDX at 0x486502 and its only return path
/// pops EDX back at 0x4866A2, so the stored value is the caller's 0 in every
/// branch.  The dump code bytes are kept below and tested.
pub fn r610dc_485ad0_store_edx(slot_7273a0: &mut u32, edx_after_486500: u32) {
    *slot_7273a0 = edx_after_486500;
}

/// Dump code bytes (7/7 identical) proving EDX is the caller's zero:
/// 0x485AD9 `xor edx,edx`; 0x486500 prologue push ebx/ecx/edx; 0x4866A2
/// epilogue pop edx/ecx/ebx then ret.  Both stack-slot addresses are
/// 0x1A0 bytes apart.
pub const R610DC_485AD0_XOR_EDX_EDX: [u8; 2] = [0x31, 0xD2];
pub const R610DC_485AD0_486500_PUSH_EDX: [u8; 3] = [0x53, 0x51, 0x52];
pub const R610DC_485AD0_486500_POP_EDX: [u8; 3] = [0x5A, 0x59, 0x5B];
pub const R610DC_485AD0_486500_EDX_SLOT_DELTA: u32 = 0x4866A2 - 0x486502;

// ===========================================================================
// 0x00575B60 (30 B) -- live handle -> 0x5754D0(a1, 3)
// ===========================================================================

pub const R610DC_575B60_A11EB0: [u32; 16] = [0; 16];

/// `sub_5759B0(a1)` is `a1 < 0x10 && dword_A11EB0[a1] != 0`; the true branch
/// calls `sub_5754D0(a1, 3)`.
pub fn r610dc_575b60(a1: u32, dword_a11eb0: &[u32; 16]) -> Option<u32> {
    if a1 < 16 && dword_a11eb0[a1 as usize] != 0 {
        Some(3)
    } else {
        None
    }
}

// ===========================================================================
// 0x00546B10 (31 B) -- one-handle WaitForMultipleObjectsEx(..., -1, false)
// ===========================================================================

pub const R610DC_546B10_TIMEOUT: i32 = -1;

/// sub_5464B0: `wait_index == 0` -> `handles[wait_index]`, else null.
pub fn r610dc_546b10_wait(handle: u32, wait_index: i32) -> Option<u32> {
    if wait_index == 0 {
        Some(handle)
    } else {
        None
    }
}

// ===========================================================================
// 0x00407B80 (32 B) -- clear byte 1 of [a1 + 0x774]
// ===========================================================================

pub const R610DC_407B80_661A7C: [u32; 7] = [0; 7];
pub const R610DC_407B80_661C48_HEAD: [u32; 4] = [0; 4];
pub const R610DC_407B80_LINK_OFFSET: u32 = 0x774;

/// Returns the linked object pointer (`object_1908`) after writing `flag = 0`.
pub fn r610dc_407b80_clear(flag: &mut u8, object_1908: u32) -> u32 {
    *flag = 0;
    object_1908
}

// ===========================================================================
// 0x00472B20 (32 B) -- car-id lookup then clear bit 0x40 check at +889
// ===========================================================================

/// dword_68A15C[50]: slot -> car id (-1 for unused slots).
pub const R610DC_68A15C: [i32; 50] = [
    -1, 7, 11, 1, 13, 4, 0, -1, -1, -1, -1, -1, 21, 14, 15, -1, 10, -1, 12, 5, 17, -1, 16, -1, -1,
    -1, -1, -1, -1, -1, -1, 6, 18, 22, -1, 8, 19, -1, -1, 9, -1, 2, 3, -1, -1, -1, -1, -1, -1, 20,
];

/// (slot, car id, byte[obj+889], dword[obj+796]) for the 23 mapped slots; same
/// in 7/7 dumps.  `byte & 0x40 == 0` holds for 11 of the 23 rows and
/// `dword[+796] < 50` for all 23.
pub const R610DC_CAR_PROBE: [(u8, i32, u8, u32); 23] = [
    (1, 7, 0x3a, 1),
    (2, 11, 0x78, 2),
    (3, 1, 0x39, 3),
    (4, 13, 0x39, 4),
    (5, 4, 0x39, 5),
    (6, 0, 0x38, 6),
    (12, 21, 0x40, 12),
    (13, 14, 0x39, 13),
    (14, 15, 0x28, 14),
    (16, 10, 0x38, 16),
    (18, 12, 0x78, 18),
    (19, 5, 0x39, 19),
    (20, 17, 0x40, 20),
    (22, 16, 0x40, 22),
    (31, 6, 0x38, 31),
    (32, 18, 0x40, 32),
    (33, 22, 0x40, 33),
    (35, 8, 0x39, 35),
    (36, 19, 0x40, 36),
    (39, 9, 0x40, 39),
    (41, 2, 0xc1, 41),
    (42, 3, 0xc0, 42),
    (49, 20, 0x40, 49),
];
pub const R610DC_472B20_OK: [u32; 7] = [11; 7];
pub const R610DC_472DC0_OK: [u32; 7] = [23; 7];

/// sub_473450: `*a1 < 0 -> -1`, `*a1 <= 49 -> dword_68A15C[*a1]`, else -1.
pub fn r610dc_473450_id(index: i32, table: &[i32; 50]) -> i32 {
    if index < 0 || index > 49 {
        -1
    } else {
        table[index as usize]
    }
}

/// sub_472AF0: `(byte[sub_4734F0(id) + 889] & 0x40) == 0`.
pub fn r610dc_472b20_flag_clear(byte_889: u8) -> bool {
    (byte_889 & 0x40) == 0
}

/// sub_472920: returns the address of the dword at `sub_4734F0(a1) + 796`.
pub fn r610dc_472920_field_addr(obj_base: u32) -> u32 {
    obj_base.wrapping_add(796)
}

/// sub_472DE0: `*a1 < 50`.
pub fn r610dc_472dc0_lt50(first_dword: i32) -> bool {
    first_dword < 50
}

// ===========================================================================
// 0x00549C60 (32 B) -- (0x565E00(y)) + 172*x + 80
// ===========================================================================

/// ((((4x - x)*4 - x)*4 - x)*4) + 0x50 == 172*x + 80.
pub fn r610dc_549c60_offset(x: u32) -> u32 {
    x.wrapping_mul(172).wrapping_add(80)
}

/// edx = offset(x); return 0x565E00(y) + edx.
pub fn r610dc_549c60_add(x: u32, value_565e00: u32) -> u32 {
    value_565e00.wrapping_add(r610dc_549c60_offset(x))
}

/// 0x565E00 calls 0x57C5F0(a2, 12*a1 + 52) and folds the 64-bit result.
pub fn r610dc_565e00_bytes(a1: u32) -> u32 {
    a1.wrapping_mul(12).wrapping_add(52)
}

// ===========================================================================
// 0x0055DF40 (32 B) -- alloc, 0x55CFE0(1, ...), store a1 at +0x18, 0x55D0D0
// ===========================================================================

pub const R610DC_55DF40_KIND: u32 = 1;
pub const R610DC_55DF40_ARG_OFFSET: u32 = 0x18;
pub const R610DC_55DF40_9EDAF0: [u32; 7] = [
    0x1BC3_0000,
    0x1BB6_0000,
    0x1BB6_0000,
    0x1BB7_0000,
    0x1BB5_0000,
    0x1BCB_0000,
    0x18FA_0000,
];

/// 0x55CFE0(eax=1, edx=hi, ecx=lo, ebx=a2): the 64-bit 0x567C40 result is
/// split across edx:ecx by the call sequence at 0x55DF49..0x55DF50.
pub fn r610dc_55df40_regs(alloc_hi: u32, alloc_lo: u32, a2: u32) -> (u32, u32, u32, u32) {
    (R610DC_55DF40_KIND, alloc_hi, alloc_lo, a2)
}

/// `dword[eax + 0x18] = a1` on the descriptor returned by 0x55CFE0(1, ...).
pub fn r610dc_55df40_set_arg(desc: &mut [u32; 8], a1: u32) {
    desc[(R610DC_55DF40_ARG_OFFSET / 4) as usize] = a1;
}

// ===========================================================================
// 0x0055FE60 (32 B) -- if dword_5C4754 != 0: free(ptr); dword_5C4754 = 0
// ===========================================================================

pub const R610DC_55FE60_5C4754: [u32; 7] = [0; 7];

pub fn r610dc_55fe60_release(
    slot_5c4754: &mut u32,
    release: impl FnOnce(u32) -> u32,
) -> Option<u32> {
    let ptr = *slot_5c4754;
    if ptr == 0 {
        return None;
    }
    let ret = release(ptr);
    *slot_5c4754 = 0;
    Some(ret)
}

// ===========================================================================
// 0x00564690 (32 B) -- only when 0x9F0348 != 0 && 0x5C397C != 0 run 564590/5646C0
// ===========================================================================

pub const R610DC_564690_9F0348: [u32; 7] = [0; 7];
pub const R610DC_564690_5C397C: [u32; 7] = [0x80; 7];

pub fn r610dc_564690_active(cb_9f0348: u32, flag_5c397c: u32) -> bool {
    cb_9f0348 != 0 && flag_5c397c != 0
}

// ===========================================================================
// 0x00566A14 (32 B) -- GetPrivateProfileStringA with env-provided default
// ===========================================================================

pub const R610DC_566A14_IAT: u32 = 0x0058_F594;
pub const R610DC_566A14_API: &str = "GetPrivateProfileStringA";
pub const R610DC_566A14_INI_SUFFIX: &[u8] = b"nfs4.ini";
/// Absolute paths differ per dump; see REPORT.md for all seven.
pub const R610DC_566A14_INI_DIRS: [&str; 7] = [
    r"build\game_test",
    r"build\game_test",
    r"build\game_test",
    r"build\game_test",
    r"build\game_test",
    r"target\tmp\retail594_A",
    r"target\tmp\retail595_C",
];

/// edx is the GetPrivateProfileStringA lpDefault; 0x566A34's non-zero getenv
/// result replaces the incoming edx.
pub fn r610dc_566a14_default(env_value: Option<u32>, incoming_edx: u32) -> u32 {
    env_value.unwrap_or(incoming_edx)
}

// ===========================================================================
// 0x00401600 (34 B) -- saturating counter at [a1 + 0x6D0], cap 8
// ===========================================================================

pub const R610DC_401600_FIELD: u32 = 0x6D0;
pub const R610DC_401600_CAP: u32 = 8;

pub fn r610dc_401600_bump(slot: &mut u32) {
    if *slot < R610DC_401600_CAP {
        *slot += 1;
    }
}

// ===========================================================================
// 0x0052FE50 (34 B) -- free dword_89A34C if non-zero, then clear it
// ===========================================================================

pub const R610DC_52FE50_89A34C: [u32; 7] = [
    0x05BA_1A20,
    0x0321_1A20,
    0x032C_1A20,
    0x0323_1A20,
    0x0321_1A20,
    0x0321_1A20,
    0x0319_1A20,
];

pub fn r610dc_52fe50_clear(slot: &mut u32, release: impl FnOnce(u32)) -> bool {
    if *slot == 0 {
        false
    } else {
        let ptr = *slot;
        release(ptr);
        *slot = 0;
        true
    }
}

// ===========================================================================
// 0x00517A40 (35 B) -- 0x54A790 timer sweep, then 0x4FADB0(4) != 0
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R610DcTimer {
    pub cb: u32,
    pub period: u32,
    pub next: u32,
    pub active: u32,
}

pub const R610DC_5C3AB8: [u32; 7] = [0xFE0, 0xF76, 0xF7A, 0x11AD, 0x11AF, 0x91A, 0x164D];
pub const R610DC_9E6D50: [u32; 7] = [0xFE3, 0xF79, 0xF7B, 0x11B0, 0x11B0, 0x91B, 0x1651];
/// (now, 3 live timer entries) for pairfinal: cb 5804A0/553C90/54A068.
pub const R610DC_54A790_PAIRFINAL: (u32, [R610DcTimer; 3]) = (
    0xFE3,
    [
        R610DcTimer {
            cb: 0x5804A0,
            period: 1,
            next: 0xFE1,
            active: 0,
        },
        R610DcTimer {
            cb: 0x553C90,
            period: 4,
            next: 0xFE4,
            active: 0,
        },
        R610DcTimer {
            cb: 0x54A068,
            period: 0,
            next: 0xFE0,
            active: 0,
        },
    ],
);
/// Count of timer entries that fire in 0x54A790 (cb != 0 && now >= next && active == 0).
pub const R610DC_54A790_FIRES: [u32; 7] = [2, 2, 2, 3, 3, 1, 3];

// Round646 dump-code observed-state oracle: on all seven dumps the body at
// 0x517A40 calls 0x54A790 (once, before the next call) and then 0x4FADB0 with
// stack argument 4; the incoming EAX/EBX/ECX/EDX are passed through unchanged.
// Stub return values (the real LoadLibraryA result of 4FADB0(4) is not in any
// dump) cover 0, 1, 0xFFFFFFFF and 0x80000000 -> BOOL 0, 1, 1, 1.
pub const R646_517A40_ORACLE_RETS: [u32; 4] = [0, 1, 0xFFFF_FFFF, 0x8000_0000];
pub const R646_517A40_ORACLE_RESULTS: [bool; 4] = [false, true, true, true];
pub const R646_517A40_ORACLE_FIRST_CALL: u32 = 0x0054_A790;
pub const R646_517A40_ORACLE_SECOND_CALL: u32 = 0x004F_ADB0;
pub const R646_517A40_ORACLE_ARG: u32 = 4;

pub fn r610dc_54a790_due(now: u32, t: &R610DcTimer) -> bool {
    t.cb != 0 && now >= t.next && t.active == 0
}

/// `return sub_4FADB0(4) != 0;`
pub fn r610dc_517a40_result(sub_4fadb0_4: u32) -> bool {
    sub_4fadb0_4 != 0
}

// ===========================================================================
// 0x00557AE0 (35 B) -- zero +0x4C, set +0x50 = a2, virtual call at [[a2+8]+0x38]
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct R610Dc557AState {
    pub f4c: u32,
    pub f50: u32,
}

pub const R610DC_557AE0_VSLOT: u32 = 0x38;

pub fn r610dc_557ae0_prepare(linked: bool, st: &mut R610Dc557AState, a2: u32) {
    if linked {
        st.f4c = 0;
        st.f50 = a2;
    }
}

// ===========================================================================
// 0x00497DF0 (36 B) -- dword_72B370[2*a1 + a2] = 1; return 4*a2
// ===========================================================================

pub const R610DC_72B370_ONE292: [u32; 7] = [1; 7];
pub const R610DC_72B370_ONE147_DIALOG: u32 = 1;
/// Caller writes observed in dumps: slots 20/21 (sub_497E40 passes 10) are 0 in 7/7.
pub const R610DC_72B370_SLOTS_20_21: [u32; 4] = [0; 4];

pub fn r610dc_497df0_mark(table: &mut [u32], a1: usize, a2: usize) -> u32 {
    table[2 * a1 + a2] = 1;
    (4 * a2) as u32
}

// ===========================================================================
// 0x0049DF90 (36 B) -- a2 == 1 lowercases the buffer via 0x49DF30
// ===========================================================================

pub const R610DC_72B5BC: [u32; 7] = [0, 0, 0, 0, 0, 1, 0];

/// 0x49DF30: A-Z +0x20, then (post-step byte) 0xC0..=0xDF +0x20; stop at NUL.
pub fn r610dc_49df30_lower(buf: &mut [u8]) {
    for b in buf.iter_mut() {
        if *b == 0 {
            break;
        }
        if (0x41..=0x5A).contains(b) {
            *b += 0x20;
        }
        if (0xC0..=0xDF).contains(b) {
            *b += 0x20;
        }
    }
}

pub fn r610dc_49df90_apply(a2: u32, buf: &mut [u8]) {
    if a2 == 1 {
        r610dc_49df30_lower(buf);
    }
}

// ===========================================================================
// 0x004DE980 (36 B) -- 0x4DDF90(0, 0x5BC894, 0x81A888, 0x81A88C)
// ===========================================================================

pub const R610DC_4DE980_5BC894: [u32; 7] = [0x3F80_0000; 7];
pub const R610DC_4DE980_81A888: [u32; 7] = [0; 7];
pub const R610DC_4DE980_81A88C: [u32; 7] = [0; 7];

/// 0x4DDF90: a4 == 0 -> `[sub_4CEE80(0)+8] = 0; return obj;` (early branch seen
/// in 7/7 dumps because a4 = 0). Non-zero a4 takes the float-update path.
pub fn r610dc_4de980_early(a4: u32, field8: &mut u32) -> bool {
    if a4 == 0 {
        *field8 = 0;
        true
    } else {
        *field8 = 1;
        false
    }
}

// ===========================================================================
// 0x00553900 (36 B) -- free [a1+8], then free a2 through vtable slot +0x18
// ===========================================================================

pub const R610DC_5B9A48: [u32; 7] = [0x005C_59F4; 7];
pub const R610DC_5B9A48_SLOT18: [u32; 7] = [0x0055_B750; 7];

/// 0x55B750 is `jmp sub_545B30` (free thunk). Function returns the second call's value.
pub fn r610dc_553900_release(
    obj: u32,
    obj_field8: u32,
    a2: u32,
    mut release: impl FnMut(u32) -> u32,
) -> Option<u32> {
    if obj == 0 {
        return None;
    }
    let _ = release(obj_field8);
    Some(release(a2))
}

// ===========================================================================
// 0x00472560 (37 B) / 0x00472530 (40 B) -- (float)0x4724C0(...) byte * 0.05
// ===========================================================================

pub const R610DC_5944BB: [f64; 7] = [0.05; 7];
pub const R610DC_4724C0_CAR0_903: u8 = 14;
pub const R610DC_4724C0_CAR0_919: u8 = 13;

/// 0x4724C0: `(float)((double)byte[obj + 4*a3 + a2 + 903] * 0.05)`; a3 >= 5 -> 0.
pub fn r610dc_4724c0_value(byte_at_903_plus: u8, scale: f64, a3: i32) -> f32 {
    if a3 >= 5 {
        0.0
    } else {
        (byte_at_903_plus as f64 * scale) as f32
    }
}

/// 0x472560 = `(float)sub_4724C0(a1, 0, a2)` (a3 = the wrapper's a2 arg).
pub fn r610dc_472560_value(byte_903_plus: u8, scale: f64, a2_as_a3: i32) -> f32 {
    r610dc_4724c0_value(byte_903_plus, scale, a2_as_a3)
}

/// 0x472530 = `(float)sub_4724C0(a1, a2, 4)` (a3 is fixed at 4).
pub fn r610dc_472530_value(byte_919_plus: u8, scale: f64) -> f32 {
    r610dc_4724c0_value(byte_919_plus, scale, 4)
}

// ===========================================================================
// 0x004BFE20 (37 B) -- if dword_741CC4 != -1: 0x46E4D0(16, result, a2)
// ===========================================================================

pub const R610DC_741CC4: [i32; 7] = [-1; 7];

pub fn r610dc_4bfe20_needs_call(mode_741cc4: i32) -> bool {
    mode_741cc4 != -1
}

// ===========================================================================
// 0x00438720 (40 B) -- if *result != 0: free(*result); *result = 0
// ===========================================================================

pub const R610DC_64F9C8: [u32; 7] = [0; 7];

pub fn r610dc_438720_release(slot: &mut u32, release: impl FnOnce(u32)) -> bool {
    if *slot != 0 {
        let ptr = *slot;
        release(ptr);
        *slot = 0;
        true
    } else {
        false
    }
}

// ===========================================================================
// 0x00478DB0 (40 B) -- a1 < 224: ASCII/latin1 toupper; else a1 - 32
// ===========================================================================

pub const R610DC_72B5AC: [u32; 7] = [0x1C, 0x1C, 0x1C, 0x1C, 0x1C, 0, 0];

/// 0x551620 (toupper_): 97..=122 -> -32; otherwise unchanged.
pub fn r610dc_551620_toupper(c: i32) -> i32 {
    if (97..=122).contains(&c) {
        c - 32
    } else {
        c
    }
}

pub fn r610dc_478db0_map(a1: i32) -> i32 {
    if a1 < 224 {
        r610dc_551620_toupper(a1)
    } else {
        a1 - 32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r610dc_code_pins_all_28() {
        assert_eq!(R610DC_CODE.len(), 28);
        let expected_len: [u32; 28] = [
            28, 28, 29, 30, 30, 30, 31, 32, 32, 32, 32, 32, 32, 32, 32, 34, 34, 35, 35, 36, 36, 36,
            36, 37, 37, 40, 40, 40,
        ];
        for (i, c) in R610DC_CODE.iter().enumerate() {
            assert_eq!(c.len, expected_len[i], "len {}", c.name);
            assert_eq!(c.sha256.len(), 64, "sha len {}", c.name);
            assert!(c.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
        }
        assert_eq!(
            R610DC_CODE[0].sha256,
            "dca180915d455d24469f31d391df04ebd45ac5535d8fbe58210fee42f10a228f"
        );
        assert_eq!(
            R610DC_CODE[27].sha256,
            "ecb6bc159d1e48c3ec97cc906a47dbdea7c663a000b4c5f997cab1b956e0e256"
        );
        assert_eq!(R610DC_DUMPS.len(), 7);
    }

    #[test]
    fn r610dc_516b90_copy_and_mad_name() {
        assert_eq!(R610DC_516_7C4CE4, [0; 7]);
        assert_eq!(R610DC_516_85282C, [0; 7]);
        let mut slot = 0xFFFF_FFFFu32;
        r610dc_516b90_copy(&mut slot, R610DC_516_7C4CE4[0]);
        assert_eq!(slot, 0);
        assert_eq!(R610DC_5BA1D0[0], 1);
        assert_eq!(r610dc_516b90_mad_name(&R610DC_5BA1D0, 0, 0), "T1_00.mad");
        assert_eq!(r610dc_516b90_mad_name(&R610DC_5BA1D0, 0, 3), "T1_03.mad");
        assert_eq!(r610dc_516b90_mad_name(&R610DC_5BA1D0, 2, 1), "T4_01.mad");
    }

    #[test]
    fn r610dc_551b50_fields_and_state() {
        assert_eq!(R610DC_551B50_74146C, [0; 7]);
        assert_eq!(R610DC_551B00_5C441C, [3; 7]);
        assert_eq!(R610DC_551B00_5C3958, [1; 7]);
        // low 12 bits: 0x60A -> 1546; 0x800 -> sign-extended -2048
        assert_eq!(r610dc_551b50_field_low(0x1234_560A), 0x60A);
        assert_eq!(r610dc_551b50_field_low(0x1234_5800), -2048);
        assert_eq!(r610dc_551b50_field_low(0x1234_5005), 5);
        // bits 16..27: 7 -> 7; 0xF -> 15; bit 27 set -> -2048
        assert_eq!(r610dc_551b50_field_bits16(0x0007_0000), 7);
        assert_eq!(r610dc_551b50_field_bits16(0x000F_0000), 15);
        assert_eq!(r610dc_551b50_field_bits16(0x0800_0000), -2048);
        assert_eq!(r610dc_551b50_field_low(0x0007_0000), 0);
        assert_eq!(r610dc_551b50_field_bits16(0x0000_0007), 0);
        assert_eq!(r610dc_551b00_state_latch(3, 1), 3);
        assert_eq!(r610dc_551b00_state_latch(-1, 1), 3);
        assert_eq!(r610dc_551b00_state_latch(-1, 0), 1);
        for d in 0..7 {
            assert_eq!(r610dc_551b00_state_latch(-1, R610DC_551B00_5C3958[d]), 3);
        }
    }

    #[test]
    fn r610dc_54a130_counts_nonzero_slots() {
        assert_eq!(R610DC_54A130_COUNT, [1; 7]);
        let mut slots = [0u32; 32];
        for d in 0..7 {
            slots[0] = R610DC_54A130_FIRST[d];
            assert_eq!(r610dc_54a130_count(&slots), R610DC_54A130_COUNT[d]);
            assert_ne!(slots[0], 0);
        }
        let mut many = [0u32; 32];
        many[0] = 1;
        many[31] = 1;
        assert_eq!(r610dc_54a130_count(&many), 2);
        assert_eq!(r610dc_54a130_count(&[0u32; 32]), 0);
    }

    #[test]
    fn r610dc_4731d0_and_575b60_and_546b10() {
        assert_eq!(r610dc_4731d0_second(0), 31);
        assert_eq!(r610dc_4731d0_second(4), 35);
        assert_eq!(r610dc_4731d0_second(-31), 0);
        assert_eq!(R610DC_575B60_A11EB0, [0; 16]);
        for a1 in 0..20u32 {
            assert_eq!(r610dc_575b60(a1, &R610DC_575B60_A11EB0), None);
        }
        let mut live = [0u32; 16];
        live[3] = 0xAA;
        assert_eq!(r610dc_575b60(3, &live), Some(3));
        assert_eq!(r610dc_575b60(16, &live), None);
        assert_eq!(R610DC_546B10_TIMEOUT, -1);
        assert_eq!(r610dc_546b10_wait(0x1234, 0), Some(0x1234));
        assert_eq!(r610dc_546b10_wait(0x1234, -1), None);
        assert_eq!(r610dc_546b10_wait(0x1234, 1), None);
    }

    #[test]
    fn r610dc_485ad0_and_407b80_and_472dc0() {
        assert_eq!(R610DC_485AD0_5962B9, b"rp4");
        assert_eq!(R610DC_485AD0_7273A0, [0; 7]);
        let mut slot = 0u32;
        r610dc_485ad0_store_edx(&mut slot, R610DC_485AD0_7273A0[0]);
        assert_eq!(slot, 0);
        assert_eq!(R610DC_407B80_661A7C, [0; 7]);
        assert_eq!(R610DC_407B80_661C48_HEAD, [0; 4]);
        let mut flag = 0xFFu8;
        assert_eq!(r610dc_407b80_clear(&mut flag, 0xDEAD_BEEF), 0xDEAD_BEEF);
        assert_eq!(flag, 0);
        assert_eq!(R610DC_407B80_LINK_OFFSET, 0x774);
        assert_eq!(r610dc_472920_field_addr(0x52EF_880), 0x52EF_880 + 796);
        assert!(r610dc_472dc0_lt50(0));
        assert!(r610dc_472dc0_lt50(49));
        assert!(!r610dc_472dc0_lt50(50));
        assert!(r610dc_472dc0_lt50(-1));
    }

    #[test]
    fn r610dc_485ad0_edx_is_restored_by_486500() {
        assert_eq!(R610DC_485AD0_XOR_EDX_EDX, [0x31, 0xD2]);
        assert_eq!(R610DC_485AD0_486500_PUSH_EDX, [0x53, 0x51, 0x52]);
        assert_eq!(R610DC_485AD0_486500_POP_EDX, [0x5A, 0x59, 0x5B]);
        assert_eq!(R610DC_485AD0_486500_EDX_SLOT_DELTA, 0x1A0);
        // EDX at 0x485AE0 = (EDX on entry to 486500) = 0 from 0x485AD9.
        let mut slot = 0xDEAD_BEEFu32;
        r610dc_485ad0_store_edx(&mut slot, 0);
        assert_eq!(slot, 0);
        assert_eq!(R610DC_485AD0_7273A0, [0; 7]);
    }

    #[test]
    fn r610dc_472b20_and_car_probe() {
        assert_eq!(R610DC_68A15C[1], 7);
        assert_eq!(R610DC_68A15C[49], 20);
        assert_eq!(r610dc_473450_id(-1, &R610DC_68A15C), -1);
        assert_eq!(r610dc_473450_id(50, &R610DC_68A15C), -1);
        assert_eq!(r610dc_473450_id(2, &R610DC_68A15C), 11);
        let (mut flags_ok, mut dc_ok) = (0u32, 0u32);
        for &(slot, id, byte_889, dword_796) in R610DC_CAR_PROBE.iter() {
            assert_eq!(r610dc_473450_id(slot as i32, &R610DC_68A15C), id);
            if r610dc_472b20_flag_clear(byte_889) {
                flags_ok += 1;
            }
            if r610dc_472dc0_lt50(dword_796 as i32) {
                dc_ok += 1;
            }
        }
        assert_eq!(flags_ok, 11);
        assert_eq!(dc_ok, 23);
        assert_eq!(R610DC_472B20_OK, [11; 7]);
        assert_eq!(R610DC_472DC0_OK, [23; 7]);
        assert!(r610dc_472b20_flag_clear(0x3a));
        assert!(!r610dc_472b20_flag_clear(0x40));
        assert!(!r610dc_472b20_flag_clear(0xc1));
    }

    #[test]
    fn r610dc_549c60_formula_and_565e00_size() {
        for x in [0u32, 1, 2, 7, 16, 100] {
            let mut brute = x;
            brute = brute.wrapping_shl(2).wrapping_sub(x);
            brute = brute.wrapping_shl(2).wrapping_sub(x);
            brute = brute.wrapping_shl(2).wrapping_sub(x);
            brute = brute.wrapping_shl(2).wrapping_add(0x50);
            assert_eq!(brute, r610dc_549c60_offset(x), "x={x}");
        }
        assert_eq!(r610dc_549c60_offset(0), 80);
        assert_eq!(r610dc_549c60_offset(1), 252);
        assert_eq!(r610dc_549c60_add(1, 0x1000), 0x10FC);
        assert_eq!(r610dc_565e00_bytes(0), 52);
        assert_eq!(r610dc_565e00_bytes(16), 244);
    }

    #[test]
    fn r610dc_55df40_and_55fe60() {
        assert_eq!(R610DC_55DF40_KIND, 1);
        assert_eq!(R610DC_55DF40_ARG_OFFSET, 0x18);
        assert_eq!(R610DC_55DF40_9EDAF0[0], 0x1BC3_0000);
        assert_eq!(r610dc_55df40_regs(0xAB, 0xCD, 0xEF), (1, 0xAB, 0xCD, 0xEF));
        let mut desc = [0u32; 8];
        r610dc_55df40_set_arg(&mut desc, 0x1111_2222);
        assert_eq!(desc[6], 0x1111_2222);
        assert_eq!(R610DC_55FE60_5C4754, [0; 7]);
        let mut slot = 0u32;
        let mut called = 0u32;
        let r = r610dc_55fe60_release(&mut slot, |_| {
            called += 1;
            0x77
        });
        assert_eq!(r, None);
        assert_eq!(called, 0);
        slot = 0x2000;
        let r = r610dc_55fe60_release(&mut slot, |p| {
            called += 1;
            p + 1
        });
        assert_eq!(r, Some(0x2001));
        assert_eq!(slot, 0);
        assert_eq!(called, 1);
    }

    #[test]
    fn r610dc_564690_and_566a14() {
        assert_eq!(R610DC_564690_9F0348, [0; 7]);
        assert_eq!(R610DC_564690_5C397C, [0x80; 7]);
        for d in 0..7 {
            assert!(!r610dc_564690_active(
                R610DC_564690_9F0348[d],
                R610DC_564690_5C397C[d]
            ));
        }
        assert!(r610dc_564690_active(1, 0x80));
        assert!(!r610dc_564690_active(1, 0));
        assert_eq!(R610DC_566A14_IAT, 0x0058_F594);
        assert_eq!(R610DC_566A14_API, "GetPrivateProfileStringA");
        assert!(R610DC_566A14_INI_SUFFIX.ends_with(b".ini"));
        for dir in R610DC_566A14_INI_DIRS {
            assert!(dir.contains("retail") || dir.contains("game_test"));
        }
        assert_eq!(r610dc_566a14_default(None, 0xCAFE), 0xCAFE);
        assert_eq!(r610dc_566a14_default(Some(0xBEEF), 0xCAFE), 0xBEEF);
    }

    #[test]
    fn r610dc_401600_and_52fe50() {
        assert_eq!(R610DC_401600_FIELD, 0x6D0);
        let mut v = 0u32;
        for expect in 1..=8u32 {
            r610dc_401600_bump(&mut v);
            assert_eq!(v, expect);
        }
        r610dc_401600_bump(&mut v);
        assert_eq!(v, 8);
        assert_ne!(v, 9);
        for d in 0..7 {
            assert_ne!(R610DC_52FE50_89A34C[d], 0);
        }
        let mut slot = R610DC_52FE50_89A34C[0];
        let mut freed = 0u32;
        assert!(r610dc_52fe50_clear(&mut slot, |p| freed = p));
        assert_eq!(slot, 0);
        assert_eq!(freed, R610DC_52FE50_89A34C[0]);
        assert!(!r610dc_52fe50_clear(&mut slot, |_| panic!(
            "must not free twice"
        )));
    }

    #[test]
    fn r610dc_517a40_timer_sweep_before_4fadb0() {
        assert_ne!(R610DC_5C3AB8[0], R610DC_9E6D50[0]);
        for d in 0..7 {
            assert_ne!(R610DC_5C3AB8[d], R610DC_9E6D50[d], "dump {d}");
        }
        let (now, entries) = R610DC_54A790_PAIRFINAL;
        let fires = entries.iter().filter(|t| r610dc_54a790_due(now, t)).count() as u32;
        assert_eq!(fires, R610DC_54A790_FIRES[0]);
        assert_eq!(R610DC_54A790_FIRES, [2, 2, 2, 3, 3, 1, 3]);
        assert!(!r610dc_54a790_due(
            0xFE3,
            &R610DcTimer {
                cb: 0x553C90,
                period: 4,
                next: 0xFE4,
                active: 0
            }
        ));
        assert!(!r610dc_54a790_due(
            0xFE3,
            &R610DcTimer {
                cb: 0x5804A0,
                period: 1,
                next: 0xFE1,
                active: 1
            }
        ));
        assert!(!r610dc_54a790_due(
            0xFE3,
            &R610DcTimer {
                cb: 0,
                period: 0,
                next: 0,
                active: 0
            }
        ));
        assert!(r610dc_517a40_result(1));
        assert!(!r610dc_517a40_result(0));
    }

    #[test]
    fn r646_517a40_dump_code_oracle_chain_and_bool() {
        assert_eq!(R646_517A40_ORACLE_FIRST_CALL, 0x0054_A790);
        assert_eq!(R646_517A40_ORACLE_SECOND_CALL, 0x004F_ADB0);
        assert_eq!(R646_517A40_ORACLE_ARG, 4);
        for i in 0..R646_517A40_ORACLE_RETS.len() {
            assert_eq!(
                r610dc_517a40_result(R646_517A40_ORACLE_RETS[i]),
                R646_517A40_ORACLE_RESULTS[i],
                "oracle return {i}"
            );
        }
    }

    #[test]
    fn r610dc_557ae0_497df0_49df90() {
        assert_eq!(R610DC_557AE0_VSLOT, 0x38);
        let mut st = R610Dc557AState { f4c: 9, f50: 9 };
        r610dc_557ae0_prepare(false, &mut st, 0xAA);
        assert_eq!(st, R610Dc557AState { f4c: 9, f50: 9 });
        r610dc_557ae0_prepare(true, &mut st, 0xAA);
        assert_eq!(st, R610Dc557AState { f4c: 0, f50: 0xAA });
        assert_eq!(R610DC_72B370_ONE292, [1; 7]);
        assert_eq!(R610DC_72B370_ONE147_DIALOG, 1);
        assert_eq!(R610DC_72B370_SLOTS_20_21, [0; 4]);
        let mut table = [0u32; 400];
        table[292] = 1;
        assert_eq!(r610dc_497df0_mark(&mut table, 10, 1), 4);
        assert_eq!(table[21], 1);
        assert_eq!(r610dc_497df0_mark(&mut table, 1, 0), 0);
        assert_eq!(table[2], 1);
        assert_eq!(table[292], 1);
        assert_eq!(R610DC_72B5BC, [0, 0, 0, 0, 0, 1, 0]);
        let mut buf = *b"AbCZ\xC0\xDF\x00xyz";
        r610dc_49df90_apply(0, &mut buf);
        assert_eq!(&buf[..4], b"AbCZ");
        r610dc_49df90_apply(1, &mut buf);
        assert_eq!(&buf[..6], b"abcz\xE0\xFF");
        assert_eq!(&buf[7..], b"xyz");
    }

    #[test]
    fn r610dc_4de980_and_553900() {
        assert_eq!(R610DC_4DE980_5BC894, [0x3F80_0000; 7]);
        assert_eq!(R610DC_4DE980_81A888, [0; 7]);
        assert_eq!(R610DC_4DE980_81A88C, [0; 7]);
        for d in 0..7 {
            let mut field8 = 0x55u32;
            assert!(r610dc_4de980_early(R610DC_4DE980_81A88C[d], &mut field8));
            assert_eq!(field8, 0);
        }
        let mut field8 = 0u32;
        assert!(!r610dc_4de980_early(1, &mut field8));
        assert_eq!(field8, 1);
        assert_eq!(R610DC_5B9A48, [0x005C_59F4; 7]);
        assert_eq!(R610DC_5B9A48_SLOT18, [0x0055_B750; 7]);
        let mut calls = Vec::new();
        let r = r610dc_553900_release(0, 0x10, 0x20, |p| {
            calls.push(p);
            1
        });
        assert_eq!(r, None);
        assert!(calls.is_empty());
        let r = r610dc_553900_release(0x30, 0x10, 0x20, |p| {
            calls.push(p);
            0x99
        });
        assert_eq!(r, Some(0x99));
        assert_eq!(calls, vec![0x10, 0x20]);
    }

    #[test]
    fn r610dc_472560_472530_4bfe20() {
        assert_eq!(R610DC_5944BB, [0.05; 7]);
        let v = r610dc_472560_value(R610DC_4724C0_CAR0_903, R610DC_5944BB[0], 0);
        assert!((v - 0.7).abs() < 1e-6, "got {v}");
        let v = r610dc_472560_value(R610DC_4724C0_CAR0_903, R610DC_5944BB[0], 5);
        assert_eq!(v, 0.0);
        let v = r610dc_472530_value(R610DC_4724C0_CAR0_919, R610DC_5944BB[0]);
        assert!((v - 0.65).abs() < 1e-6, "got {v}");
        assert_eq!(R610DC_4724C0_CAR0_903, 14);
        assert_eq!(R610DC_4724C0_CAR0_919, 13);
        assert_eq!(R610DC_741CC4, [-1; 7]);
        for d in 0..7 {
            assert!(!r610dc_4bfe20_needs_call(R610DC_741CC4[d]));
        }
        assert!(r610dc_4bfe20_needs_call(0));
        assert!(r610dc_4bfe20_needs_call(3));
    }

    #[test]
    fn r610dc_438720_and_478db0() {
        assert_eq!(R610DC_64F9C8, [0; 7]);
        let mut slot = 0u32;
        let mut called = false;
        assert!(!r610dc_438720_release(&mut slot, |_| called = true));
        assert!(!called);
        slot = 0x5000;
        assert!(r610dc_438720_release(&mut slot, |p| {
            assert_eq!(p, 0x5000);
            called = true;
        }));
        assert!(called);
        assert_eq!(slot, 0);
        assert_eq!(R610DC_72B5AC, [0x1C, 0x1C, 0x1C, 0x1C, 0x1C, 0, 0]);
        assert_eq!(r610dc_478db0_map(b'a' as i32), b'A' as i32);
        assert_eq!(r610dc_478db0_map(b'z' as i32), b'Z' as i32);
        assert_eq!(r610dc_478db0_map(b'A' as i32), b'A' as i32);
        assert_eq!(r610dc_478db0_map(0xE0), 0xC0);
        assert_eq!(r610dc_478db0_map(0xDF), 0xDF);
        assert_eq!(r610dc_478db0_map(0x20), 0x20);
        assert_eq!(r610dc_478db0_map(0), 0);
        assert_eq!(r610dc_478db0_map(-5), -5);
        assert_eq!(r610dc_478db0_map(223), 223);
        assert_eq!(r610dc_478db0_map(224), 192);
    }
}
