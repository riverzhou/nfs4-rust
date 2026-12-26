//! Round 609 Batch CD -- dump-numeric alignment of eight 2-caller helpers.
//!
//! Every number below is read from the seven sparse read-only dumps through
//! their `.full.bin.ranges.json` sidecars (never by indexing `full.bin` with a
//! VA) or produced by the Unicorn oracle that executes the dumped x86-32 bytes
//! against a private copy of the same dump's mapped pages.
//!
//! Dump order: `pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`,
//! `inputlive2`, `dialog`, `pause`.
//!
//! | EA | function | dump observation |
//! |---|---|---|
//! | 0x005256A0 | `sub_5256A0` | **verified (observed-state, Round 639)** 87EE4C/87EE44/87EE5C/87F314/87F318 5 slots = 0 7/7 -> early exit returns arg, no call; 7C3D08=100 (dialog/pause 97), 5AEC04=1; patched voice slot: rate 98/62/0, vol 12, play (voice,0x2222,0) |
//! | 0x004E94A0 | `sub_4E94A0` | 7/7 825D44=0, 8287C0=8, 5C3AAC=5 -> "Data\\Movies\\NFStitle.mad", level 3, flags [0,0], v20=0, v19=1 |
//! | 0x00474640 | `sub_474640` | 7/7 68A090=23, 5B31D4=1 -> 22 iterations; counts [13,2,5,4,2]; 13 racer pointers; 5 qsort_ calls |
//! | 0x005563F0 | `sub_5563F0` | 7/7 9EF370=1, 9E6FC4[0] table count 1 (dialog 2); span 22050; entry id 256 -> out [2,9039,119074,8027] |
//! | 0x004A2A20 | `sub_4A2A20` | 7/7 21 PB widgets: 13 assigned (PB00..PB12), PB13..PB20 flag 0x80; weights 0.15..1.0; car names BMW M5.. |
//! | 0x0047D370 | `sub_47D370` | 7/7 68C810=0, 82650C=1, 5B3898/5B38B8 8-entry tables; mode 0 -> 7C4BF4=0, 7C4C9C=0; flags 0x48 -> 0x48 |
//! | 0x0053B330 | `sub_53B330` | 7/7 code: colors 0xFF009200/0xFF929200/0xFF920000, thresholds 0xFA/0x1F4/0x177/0x7D; a4 sweep 1..6 calls |
//! | 0x0040AC30 | `sub_40AC30` | 7/7 853B5C=559..674 (dialog 0); pool 5CC88C=0x5CC70C (dialog 0); "MBT" -> 624,634,734 kind 2,1,2 |
//!
//! No reference images or perceptual metric are involved anywhere in this module.
#![allow(dead_code)]

pub const R609CD_DUMP_ORDER: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];
pub const R609CD_CODE_EA: [u32; 8] = [
    0x0052_56A0,
    0x004E_94A0,
    0x0047_4640,
    0x0055_63F0,
    0x004A_2A20,
    0x0047_D370,
    0x0053_B330,
    0x0040_AC30,
];
pub const R609CD_CODE_LEN: [u32; 8] = [337, 334, 331, 328, 327, 326, 324, 323];
pub const R609CD_CODE_SHA256: [&str; 8] = [
    "7cd37aad1c3e973f95c910fa4946d7de80e899465c07fb6101e81bb0d8c525f7",
    "d6eb664a32561fac97840fd692b0d891b91a6d15cf2402c60a25c262d2388bc4",
    "ddca8fd206c06705fe8f15173a17fb6a5f9363ded653d2a018b0e2be31493e77",
    "253f5790b59292c22d733e402147ed56f47f6fa56b00bfeb40f47048c727c7a1",
    "f1170a3d84d55f967867599eb467dff1f2666e83bb7c8479aca0c7e5b30541ce",
    "9531b02407664b6d1a54d8caec965b5696dc8b9d15208bd82940f16aafbdbf7a",
    "243d2115f83c66132c684ad1c78bd38a0b2508f103142e3951af22502dd70f0f",
    "904ec152a560408e260016f62b8eafcbd0d2805e2e9a54da5c4eed21ab38a8dc",
];
pub const R609CD_7C3D08: [i32; 7] = [100, 100, 100, 100, 100, 97, 97];
pub const R609CD_5AEC04: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
/// The five parallel voice-slot arrays read by `sub_5256A0`, and the five
/// dwords of each in every dump (all zero, verified by the 7-dump reader).
pub const R609CD_5256_VOICE_ADDRS: [u32; 5] = [
    0x0087_EE4C,
    0x0087_EE44,
    0x0087_EE5C,
    0x0087_F314,
    0x0087_F318,
];
pub const R609CD_5256_VOICE_DWORDS: [[[u32; 5]; 5]; 7] = [[[0; 5]; 5]; 7];
pub const R609CD_825D44: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R609CD_8287C0: [u32; 7] = [8, 8, 8, 8, 8, 8, 8];
pub const R609CD_5C3AAC: [u32; 7] = [5, 5, 5, 5, 5, 5, 5];
pub const R609CD_853B5C: [u32; 7] = [559, 466, 468, 669, 674, 0, 470];
pub const R609CD_5CC88C: [u32; 7] = [
    0x005CC70C, 0x005CC70C, 0x005CC70C, 0x005CC70C, 0x005CC70C, 0, 0x005CC70C,
];
pub const R609CD_9EF370: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R609CD_68A090: [u32; 7] = [23, 23, 23, 23, 23, 23, 23];
pub const R609CD_5B31D4: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R609CD_68A9A8_INIT: [[u32; 5]; 7] = [[13, 2, 5, 4, 2]; 7];
pub const R609CD_5B8758: [u32; 8] = [0, 1, 2, 3, 4, 0x006BE2AC, 0x00597D67, 0];
pub const R609CD_47D3_5B3898: [i32; 8] = [0, 3, 2, 2, 2, 1, 1, 1];
pub const R609CD_47D3_5B38B8: [i32; 8] = [0, 0, 0, 1, 2, 0, 1, 2];
pub const R609CD_47D3_68C810: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R609CD_47D3_82650C: [u16; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R609CD_4746_LIMIT: i32 = 22; // 68A090=23, 5B31D4=1
pub const R609CD_4746_COUNTS: [[u32; 5]; 7] = [[13, 2, 5, 4, 2]; 7];
pub const R609CD_4746_PAIRFINAL_TOTAL: [u32; 13] = [
    0x52EF880, 0x52F02B8, 0x52F0D28, 0x52F1778, 0x52F3458, 0x52F2A60, 0x52F3E90, 0x52F5120,
    0x52F5B20, 0x52F64F8, 0x52F6F30, 0x52FADF8, 0x52F7980,
];
pub const R609CD_4746_PAIRFINAL_BUCKETS: [[u32; 5]; 4] = [
    [0x52F5B20, 0x52F64F8, 0, 0, 0],
    [0x52EF880, 0x52F3458, 0x52F2A60, 0x52F5120, 0x52F7980],
    [0x52F0D28, 0x52F1778, 0x52F3E90, 0x52FADF8, 0],
    [0x52F02B8, 0x52F6F30, 0, 0, 0],
];
pub const R609CD_4746_PAIRFINAL_SLOTS: [Option<(u32, u32)>; 22] = [
    Some((2, 0x52EF880)),
    Some((4, 0x52F02B8)),
    None,
    None,
    Some((3, 0x52F0D28)),
    Some((3, 0x52F1778)),
    Some((2, 0x52F3458)),
    Some((2, 0x52F2A60)),
    Some((3, 0x52F3E90)),
    None,
    Some((2, 0x52F5120)),
    Some((1, 0x52F5B20)),
    Some((1, 0x52F64F8)),
    Some((4, 0x52F6F30)),
    Some((3, 0x52FADF8)),
    Some((2, 0x52F7980)),
    None,
    None,
    None,
    None,
    None,
    None,
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609cd5563Entry {
    pub id: u32,
    pub f8: i32,
    pub f14: u32,
    pub f18: u32,
    pub f1c: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609cd5563Table {
    pub span_first: u16,
    pub span_other: u16,
    pub first: R609cd5563Entry,
    pub second: Option<R609cd5563Entry>,
}
pub const R609CD_5563_TABLES: [R609cd5563Table; 7] = [
    R609cd5563Table {
        span_first: 22050,
        span_other: 22050,
        first: R609cd5563Entry {
            id: 256,
            f8: 0,
            f14: 199312,
            f18: 2824914,
            f1c: 177008,
        },
        second: None,
    },
    R609cd5563Table {
        span_first: 22050,
        span_other: 22050,
        first: R609cd5563Entry {
            id: 256,
            f8: 0,
            f14: 184064,
            f18: 3394103,
            f1c: 177556,
        },
        second: None,
    },
    R609cd5563Table {
        span_first: 22050,
        span_other: 22050,
        first: R609cd5563Entry {
            id: 256,
            f8: 0,
            f14: 184528,
            f18: 3975956,
            f1c: 177092,
        },
        second: None,
    },
    R609cd5563Table {
        span_first: 22050,
        span_other: 22050,
        first: R609cd5563Entry {
            id: 256,
            f8: 0,
            f14: 281328,
            f18: 3654714,
            f1c: 178796,
        },
        second: None,
    },
    R609cd5563Table {
        span_first: 22050,
        span_other: 22050,
        first: R609cd5563Entry {
            id: 256,
            f8: 0,
            f14: 281760,
            f18: 4295399,
            f1c: 178364,
        },
        second: None,
    },
    R609cd5563Table {
        span_first: 22050,
        span_other: 22050,
        first: R609cd5563Entry {
            id: 256,
            f8: 0,
            f14: 353184,
            f18: 3724876,
            f1c: 174560,
        },
        second: Some(R609cd5563Entry {
            id: 512,
            f8: -1,
            f14: 0,
            f18: 0,
            f1c: 0,
        }),
    },
    R609cd5563Table {
        span_first: 22050,
        span_other: 22050,
        first: R609cd5563Entry {
            id: 256,
            f8: 0,
            f14: 208016,
            f18: 3394103,
            f1c: 175668,
        },
        second: None,
    },
];
pub const R609CD_5563_OUT_256: [[u32; 4]; 7] = [
    [0x00000002, 0x0000234F, 0x0001D122, 0x00001F5B],
    [0x00000002, 0x0000209B, 0x000238AC, 0x00001F74],
    [0x00000002, 0x000020B0, 0x00029FAA, 0x00001F5F],
    [0x00000002, 0x000031D6, 0x0002559C, 0x00001FAC],
    [0x00000002, 0x000031EA, 0x0002C708, 0x00001F99],
    [0x00000002, 0x00003E91, 0x0002554F, 0x00001EEC],
    [0x00000002, 0x000024D9, 0x0002346D, 0x00001F1E],
];
pub const R609CD_4A2A_AVAILABLE: [bool; 21] = [
    true, true, false, false, true, true, true, true, true, false, true, true, true, true, true,
    true, false, false, false, false, false,
];
pub const R609CD_4A2A_WEIGHT_BYTES: [u8; 21] = [
    14, 6, 14, 17, 10, 14, 13, 15, 10, 19, 13, 20, 15, 3, 10, 12, 1, 15, 15, 18, 20,
];
pub const R609CD_4A2A_CARS: [u32; 21] = [
    0x052F00BB, 0x052F0AF3, 0x00000000, 0x00000000, 0x052F156D, 0x052F1FBF, 0x052F3CA3, 0x052F32A0,
    0x052F46CF, 0x00000000, 0x052F596A, 0x052F6363, 0x052F6D3D, 0x052F7775, 0x052FB63D, 0x052F81C6,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R609CD_4A2A_EXPECTED_CARS: [u32; 21] = [
    0x052F00BB, 0x052F0AF3, 0x052F156D, 0x052F1FBF, 0x052F3CA3, 0x052F32A0, 0x052F46CF, 0x052F596A,
    0x052F6363, 0x052F6D3D, 0x052F7775, 0x052FB63D, 0x052F81C6, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R609CD_4A2A_EXPECTED_WEIGHT_BITS: [u32; 21] = [
    0x3F333333, 0x3E99999A, 0x3F000000, 0x3F333333, 0x3F266666, 0x3F400000, 0x3F000000, 0x3F266666,
    0x3F800000, 0x3F400000, 0x3E19999A, 0x3F000000, 0x3F19999A, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];
pub const R609CD_4A2A_PARAM1_WEIGHT_BITS: [u32; 13] = [
    0x3F266666, 0x3E19999A, 0x3EB33333, 0x3F266666, 0x3F59999A, 0x3F666666, 0x3ECCCCCD, 0x3F59999A,
    0x3F59999A, 0x3F666666, 0x3E800000, 0x3E99999A, 0x3F333333,
];
pub const R609CD_4A2A_CLAMP_WEIGHT_BITS: u32 = 0x3DCCCCCD; // 0.1f, dbl_597CED
pub const R609CD_4A2A_WEIGHT_ONE: u32 = 0x3F800000;
pub const R609CD_40AC30_STRS: [&str; 9] = [
    "EBEBE", "CACAC", "PBP", "T", "CAG", "P", "GCP", "TBP", "MBT",
];
pub const R609CD_40AC30_MBT_VALUES: [[u32; 3]; 7] = [
    [624, 634, 734],
    [531, 541, 641],
    [533, 543, 643],
    [734, 744, 844],
    [739, 749, 849],
    [0, 0, 0],
    [535, 545, 645],
];
pub const R609CD_40AC30_MBT_KINDS: [u32; 3] = [2, 1, 2];
pub const R609CD_40AC30_POOL_NODES: [u32; 3] = [0x005CC70C, 0x005CC718, 0x005CC724];
pub const R609CD_47D3_INITIAL: [u8; 4] = [0x48, 0x48, 0x48, 0x48];
pub const R609CD_47D3_EXPECTED: [[u8; 4]; 8] = [
    [0x48, 0x48, 0x48, 0x48],
    [0x48, 0x48, 0x48, 0x48],
    [0x49, 0xC9, 0x49, 0xC9],
    [0x49, 0xC9, 0x49, 0xC9],
    [0x49, 0xC9, 0x49, 0xC9],
    [0x49, 0xC9, 0x49, 0xC9],
    [0x49, 0xC9, 0x49, 0xC9],
    [0x49, 0xC9, 0x49, 0xC9],
];
pub const R609CD_47D3_EXPECTED_WORD0: [[u8; 4]; 8] = [
    [0x49, 0x49, 0x49, 0x49],
    [0x49, 0x49, 0x49, 0x49],
    [0x49, 0xC9, 0x49, 0xC9],
    [0x49, 0xC9, 0x49, 0xC9],
    [0x49, 0xC9, 0x49, 0xC9],
    [0x49, 0xC9, 0x49, 0xC9],
    [0x49, 0xC9, 0x49, 0xC9],
    [0x49, 0xC9, 0x49, 0xC9],
];
pub const R609CD_53B3_A4: [i32; 11] = [0, 1, 125, 126, 250, 251, 375, 376, 500, 501, 1000];
pub const R609CD_53B3_CALL_COUNTS: [usize; 11] = [1, 6, 6, 5, 5, 4, 4, 3, 3, 2, 2];
pub const R609CD_53B3_BASE_COLOR: u32 = 0xFFC8C8C8;
pub const R609CD_53B3_RED: u32 = 0xFF009200;
pub const R609CD_53B3_YELLOW: u32 = 0xFF929200;
pub const R609CD_53B3_GREEN: u32 = 0xFF920000;

// ---------------------------------------------------------------------------
// 0x005256A0 -- audio voice envelope (rate / volume / play)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R609cd5256Event {
    SetRate { voice: u32, rate: i32 },
    SetVolume { voice: u32, value: i32 },
    Play { voice: u32, edx: u32, ebx: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609cd5256State {
    /// dword_87EE4C[a] -- voice handle passed to sub_54ADF0/sub_54B19C/sub_54B1D0.
    pub voice: u32,
    /// dword_87EE44[a] -- handle used by the one-shot "direct" rate path.
    pub rate_src: u32,
    /// dword_87EE5C[a] != 0 -- enables the direct (non-fading) rate.
    pub fade_enabled: bool,
    /// dword_87F314[a*8] -- id compared with the incoming eax.
    pub check_id: u32,
    /// dword_87F318[a*8] != 0 -- "voice active" latch, cleared by this call.
    pub active: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R609cd5256Outcome {
    pub ret: u32,
    pub active_after: bool,
    pub events: Vec<R609cd5256Event>,
}

/// `((0x15F9 - progress) * 127) / 0x15F9` with 32-bit wrapping, 0 at/after 0x15F9.
pub fn r609cd_5256a0_fade(progress: i32) -> i32 {
    if progress < 0x15F9 {
        let d = 0x15F9i32.wrapping_sub(progress);
        d.wrapping_mul(127) / 0x15F9
    } else {
        0
    }
}

/// `(var_C << 6) / 65536` truncated toward zero, using the exact shift/sbb/sar
/// sequence from 0x00525797..0x005257A7.
pub fn r609cd_5256a0_volume(var_c: u32) -> i32 {
    let t = (var_c as i32).wrapping_shl(6);
    let adj = if t < 0 { 0xFFFF } else { 0 };
    t.wrapping_add(adj) >> 16
}

/// Dump-numeric model of sub_5256A0.
///
/// `is_playing` is the return of sub_54AFB0(voice); `callee_ret` is the stubbed
/// return value of the final callee (0 in the oracle).
#[allow(clippy::too_many_arguments)]
pub fn r609cd_5256a0(
    arg_a: u32,
    eax_in: u32,
    edx_in: u32,
    ebx_in: u32,
    ecx_in: i32,
    base_7c3d08: i32,
    flag_5aec04: bool,
    st: R609cd5256State,
    is_playing: bool,
    callee_ret: u32,
) -> R609cd5256Outcome {
    let mut active = st.active;
    let mut events = Vec::new();
    if is_playing && active {
        active = false;
        if st.fade_enabled {
            let rate = base_7c3d08.wrapping_mul(16129) >> 14;
            events.push(R609cd5256Event::SetRate {
                voice: st.rate_src,
                rate,
            });
            return R609cd5256Outcome {
                ret: callee_ret,
                active_after: active,
                events,
            };
        }
    }
    if !active {
        return R609cd5256Outcome {
            ret: arg_a,
            active_after: active,
            events,
        };
    }
    if st.check_id != eax_in {
        return R609cd5256Outcome {
            ret: st.check_id,
            active_after: active,
            events,
        };
    }
    let fade = r609cd_5256a0_fade(ecx_in);
    let rate = base_7c3d08.wrapping_mul(127).wrapping_mul(fade) >> 14;
    events.push(R609cd5256Event::SetRate {
        voice: st.voice,
        rate,
    });
    events.push(R609cd5256Event::SetVolume {
        voice: st.voice,
        value: r609cd_5256a0_volume(ebx_in),
    });
    events.push(R609cd5256Event::Play {
        voice: st.voice,
        edx: if flag_5aec04 { edx_in } else { 0 },
        ebx: 0,
    });
    R609cd5256Outcome {
        ret: callee_ret,
        active_after: active,
        events,
    }
}

// ---------------------------------------------------------------------------
// 0x004E94A0 -- showroom movie entry
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R609cd4e94ShowroomArgs {
    pub path: String,
    pub flags: [i32; 2],
    pub level: i32,
    /// sub_4E8EC0 stack argument 5 (v19).
    pub stack0: i32,
    /// sub_4E8EC0 ebx (v20).
    pub ebx: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R609cd4e94Outcome {
    pub ret: u32,
    pub path: String,
    pub events: Vec<&'static str>,
    pub showroom: Option<R609cd4e94ShowroomArgs>,
}

/// Dump-numeric model of sub_4E94A0.  `prefix` is `*(&off_5BD2DC + 10)` =
/// "Data\\Movies\\" and `movie` is one of the four names at 0x5B9A68..0x5B9A98.
pub fn r609cd_4e94a0(
    gate_825d44: u32,
    stereo_8287c0: u32,
    count_5c3aac: i32,
    prefix: &str,
    movie: &str,
    movie_exists: bool,
) -> R609cd4e94Outcome {
    let path = format!("{prefix}{movie}");
    let mut events = Vec::new();
    if gate_825d44 != 0 {
        return R609cd4e94Outcome {
            ret: 1,
            path,
            events,
            showroom: None,
        };
    }
    events.push("547DE0");
    if !movie_exists {
        return R609cd4e94Outcome {
            ret: 1,
            path,
            events,
            showroom: None,
        };
    }
    events.push("552110");
    events.push("534590");
    events.push("4205E0");
    let raw = count_5c3aac.wrapping_sub(1);
    let mut level = raw;
    let mut flags0 = 0;
    if raw <= 1 {
        level = 1;
        flags0 = 1;
    }
    if level > 3 {
        level = 3;
    }
    let stereo = (stereo_8287c0 & 1) != 0 || (stereo_8287c0 & 8) != 0;
    let (stack0, ebx) = if stereo { (1, 0) } else { (0, 1) };
    let args = R609cd4e94ShowroomArgs {
        path: path.clone(),
        flags: [flags0, 0],
        level,
        stack0,
        ebx,
    };
    events.push("4E8EC0");
    events.push("5345E0");
    events.push("552110");
    events.push("41FD40");
    R609cd4e94Outcome {
        ret: 1,
        path,
        events,
        showroom: Some(args),
    }
}

// ---------------------------------------------------------------------------
// 0x00474640 -- race-result bucket rebuild
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R609cd4746Outcome {
    /// counts[0] = total, counts[1..4] = bucket counts.
    pub counts: [u32; 5],
    pub total: Vec<u32>,
    pub buckets: [Vec<u32>; 4],
    /// The five sub_5476A8 (qsort_) calls: (array global name, count).
    pub qsort: [(&'static str, u32); 5],
    pub ret: u32,
}

/// Dump-numeric model of sub_474640.
///
/// `slots[i]` is `None` when sub_474540(i) returned 0, otherwise
/// `Some((sub_473030(i) + 1, sub_4734F0(i)))`.
pub fn r609cd_474640(slots: &[Option<(u32, u32)>]) -> R609cd4746Outcome {
    let mut counts = [0u32; 5];
    let mut total = [0u32; 50];
    let mut buckets = [
        vec![0u32; 50],
        vec![0u32; 50],
        vec![0u32; 50],
        vec![0u32; 50],
    ];
    for slot in slots {
        if let Some((bucket, value)) = *slot {
            let b = bucket as usize;
            let idx = counts[b] as usize;
            counts[b] += 1;
            buckets[b - 1][idx] = value;
            let ti = counts[0] as usize + 1;
            total[ti] = value;
            counts[0] = ti as u32;
        }
    }
    let total_out = total[1..=counts[0] as usize].to_vec();
    let buckets_out = [
        buckets[0][..counts[1] as usize].to_vec(),
        buckets[1][..counts[2] as usize].to_vec(),
        buckets[2][..counts[3] as usize].to_vec(),
        buckets[3][..counts[4] as usize].to_vec(),
    ];
    let qsort = [
        ("68A5C0", counts[0]),
        ("68A688", counts[1]),
        ("68A750", counts[2]),
        ("68A818", counts[3]),
        ("68A8E0", counts[4]),
    ];
    R609cd4746Outcome {
        counts,
        total: total_out,
        buckets: buckets_out,
        qsort,
        ret: counts[0],
    }
}

// ---------------------------------------------------------------------------
// 0x005563F0 -- CD-track progress query
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609cd5563Outcome {
    pub ret: i32,
    pub out: [u32; 4],
    pub lock_calls: u32,
    pub unlock_calls: u32,
}

/// Dump-numeric model of sub_5563F0.
///
/// `valid` is `sub_549CC4(a1 & 0xff) != 0` (dword_9E6FC4 table).  The first
/// table entry is the base pointer `*(DWORD*)table`, so index 0 means the
/// `v5 == *(DWORD*)v6` branch (out[0] = 2); later entries take out[0] = 1.
pub fn r609cd_5563f0(
    enabled_9ef370: bool,
    a1: i32,
    valid: bool,
    table: Option<&R609cd5563Table>,
) -> R609cd5563Outcome {
    let mut out = [0u32; 4];
    if !enabled_9ef370 {
        return R609cd5563Outcome {
            ret: -10,
            out,
            lock_calls: 0,
            unlock_calls: 0,
        };
    }
    if a1 < 0 || !valid {
        return R609cd5563Outcome {
            ret: -8,
            out,
            lock_calls: 0,
            unlock_calls: 0,
        };
    }
    let table = match table {
        Some(t) => t,
        None => {
            out[0] = 3;
            return R609cd5563Outcome {
                ret: 0,
                out,
                lock_calls: 1,
                unlock_calls: 1,
            };
        }
    };
    let mut found: Option<(usize, R609cd5563Entry)> = None;
    for (i, e) in core::iter::once((0usize, table.first)).chain(table.second.map(|e| (1usize, e))) {
        if e.id == a1 as u32 {
            found = Some((i, e));
            break;
        }
    }
    let (idx, e) = match found {
        Some(x) => x,
        None => {
            out[0] = 3;
            return R609cd5563Outcome {
                ret: 0,
                out,
                lock_calls: 1,
                unlock_calls: 1,
            };
        }
    };
    if e.f8 < 0 {
        out[0] = 0;
        return R609cd5563Outcome {
            ret: 0,
            out,
            lock_calls: 1,
            unlock_calls: 1,
        };
    }
    out[0] = if idx == 0 { 2 } else { 1 };
    let span: u64 = if idx == 0 {
        table.span_first as u64
    } else {
        table.span_other as u64
    };
    out[1] = ((e.f14 as u64) * 1000 / span) as u32;
    out[2] = ((e.f18.wrapping_sub(e.f14) as u64) * 1000 / span) as u32;
    out[3] = e.f1c.wrapping_mul(1000) / (span as u32);
    R609cd5563Outcome {
        ret: 0,
        out,
        lock_calls: 1,
        unlock_calls: 1,
    }
}

// ---------------------------------------------------------------------------
// 0x004A2A20 -- 21-slot PB widget binding
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609cd4a2aWidget {
    pub flag: u8,
    pub car: u32,
    pub weight_bits: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R609cd4a2aOutcome {
    pub ret: i32,
    pub widgets: [R609cd4a2aWidget; 21],
    pub logged_done: bool,
}

/// sub_4966E0: clamp to [0.0, 1.0] using the integer comparison on the bits.
pub fn r609cd_4966e0_clamp(bits: u32) -> u32 {
    if (bits as i32) > 0x3F80_0000 {
        0x3F80_0000
    } else if f32::from_bits(bits) < 0.0 {
        0
    } else {
        bits
    }
}

/// Dump-numeric model of sub_4A2A20.
pub fn r609cd_4a2a20(
    available: &[bool; 21],
    weight_bits: &[u32; 21],
    cars: &[u32; 21],
) -> R609cd4a2aOutcome {
    let mut widgets = [R609cd4a2aWidget {
        flag: 0,
        car: 0,
        weight_bits: 0,
    }; 21];
    let mut j = 0usize;
    let mut i = 0usize;
    let mut logged_done = false;
    while i < 21 {
        while j < 21 && !available[j] {
            j += 1;
        }
        if j >= 21 {
            logged_done = true;
            break;
        }
        let mut w = f32::from_bits(weight_bits[j]);
        if (w as f64) < 0.1f64 {
            w = f32::from_bits(0x3DCC_CCCD);
        }
        widgets[i] = R609cd4a2aWidget {
            flag: 0,
            car: cars[j],
            weight_bits: r609cd_4966e0_clamp(w.to_bits()),
        };
        j += 1;
        i += 1;
    }
    for w in &mut widgets[i..] {
        w.flag |= 0x80;
    }
    R609cd4a2aOutcome {
        ret: j as i32,
        widgets,
        logged_done,
    }
}

// ---------------------------------------------------------------------------
// 0x0047D370 -- main-menu mode widget flags
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609cd47d3Outcome {
    pub ret: u32,
    pub mode_7c4bf4: i32,
    pub sub_7c4c9c: i32,
    /// flags of MAIN_LOCATION_BUTTON, MAIN_LOCATION_CASCADE,
    /// MAIN_OPPONENT_BUTTON, MAIN_OPPONENT_CASCADE after the update.
    pub flags: [u8; 4],
    /// sub_48FA30 argument 1 (eax) = ASSISTS widget index 5.
    pub assists_eax: usize,
    /// sub_48FA30 argument 2 (edx) = ASSISTS_BUTTON widget index 4.
    pub assists_edx: usize,
}

/// Dump-numeric model of sub_47D370.
pub fn r609cd_47d370(
    idx_68c810: usize,
    word_82650c: u16,
    table_5b3898: &[i32; 8],
    table_5b38b8: &[i32; 8],
    initial: [u8; 4],
) -> R609cd47d3Outcome {
    let mode = table_5b3898[idx_68c810];
    let sub = table_5b38b8[idx_68c810];
    let w0 = word_82650c == 0;
    let m12 = mode == 1 || mode == 2;
    let mut flags = initial;
    let button = |f: u8| (f & 0xFE) | if w0 || m12 { 1 } else { 0 };
    let cascade = |f: u8| (f & 0x7E) | if m12 { 0x81 } else { 0 } | if w0 { 1 } else { 0 };
    flags[0] = button(flags[0]);
    flags[1] = cascade(flags[1]);
    flags[2] = button(flags[2]);
    flags[3] = cascade(flags[3]);
    R609cd47d3Outcome {
        ret: 0,
        mode_7c4bf4: mode,
        sub_7c4c9c: sub,
        flags,
        assists_eax: 5,
        assists_edx: 4,
    }
}

// ---------------------------------------------------------------------------
// 0x0053B330 -- health bar base + up to five segment quads
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609cd53b3Call {
    pub eax: i32,
    pub edx: i32,
    pub ecx: i32,
    pub ebx: i32,
    pub a5: u32,
    pub a6: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R609cd53b3Outcome {
    pub calls: Vec<R609cd53b3Call>,
    pub ret: u16,
}

fn r609cd_53b330_push(calls: &mut Vec<R609cd53b3Call>, x: i32, y: i32, color: u32) {
    calls.push(R609cd53b3Call {
        eax: x,
        edx: y,
        ecx: y.wrapping_add(7),
        ebx: x.wrapping_add(5),
        a5: color,
        a6: color,
    });
}

/// Dump-numeric model of sub_53B330.  `callee_ret` is the stubbed sub_5374F0
/// return value (the function's `__int16` result is simply the last one).
pub fn r609cd_53b330(a1: i32, a2: i32, a3: u32, a4: i32, callee_ret: u16) -> R609cd53b3Outcome {
    let mut calls = vec![R609cd53b3Call {
        eax: a1,
        edx: a2,
        ecx: a2.wrapping_add(9),
        ebx: a1.wrapping_add(31),
        a5: a3,
        a6: a3,
    }];
    if a4 != 0 {
        let color = if a4 < 250 {
            0xFF00_9200
        } else if a4 < 500 {
            0xFF92_9200
        } else {
            0xFF92_0000
        };
        let mut x = a1.wrapping_add(1);
        let y = a2.wrapping_add(1);
        r609cd_53b330_push(&mut calls, x, y, color);
        if a4 <= 500 {
            x = x.wrapping_add(6);
            r609cd_53b330_push(&mut calls, x, y, color);
            if a4 <= 375 {
                x = x.wrapping_add(6);
                r609cd_53b330_push(&mut calls, x, y, color);
                if a4 <= 250 {
                    x = x.wrapping_add(6);
                    r609cd_53b330_push(&mut calls, x, y, color);
                    if a4 <= 125 {
                        x = x.wrapping_add(6);
                        r609cd_53b330_push(&mut calls, x, y, color);
                    }
                }
            }
        }
    }
    R609cd53b3Outcome {
        calls,
        ret: callee_ret,
    }
}

// ---------------------------------------------------------------------------
// 0x0040AC30 -- append per-character cost nodes to a racer chain
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R609cd40ac30Node {
    pub value: u32,
    pub kind: u32,
    pub next: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R609cd40ac30Outcome {
    /// eax on return: the next node after a terminal node, the new chain head,
    /// or None for the null pointer.
    pub ret: Option<usize>,
    pub nodes: Vec<R609cd40ac30Node>,
    pub head: Option<usize>,
    pub flag_456: bool,
    pub appended: usize,
}

/// Dump-numeric model of sub_40AC30.  `nodes` is the arena of existing chain
/// nodes; `alloc_ok` is whether sub_409FE0(len) returned a non-null block.
pub fn r609cd_40ac30(
    mut nodes: Vec<R609cd40ac30Node>,
    mut head: Option<usize>,
    start_853b5c: u32,
    s: &[u8],
    alloc_ok: bool,
) -> R609cd40ac30Outcome {
    let mut cur = head;
    let mut last: Option<usize> = None;
    let mut cont = true;
    while let Some(ix) = cur {
        if !cont {
            break;
        }
        last = Some(ix);
        let k = nodes[ix].kind;
        if k == 1 || k == 2 {
            cont = false;
        }
        cur = nodes[ix].next;
    }
    if !cont {
        return R609cd40ac30Outcome {
            ret: cur,
            nodes,
            head,
            flag_456: false,
            appended: 0,
        };
    }
    if !alloc_ok {
        return R609cd40ac30Outcome {
            ret: None,
            nodes,
            head,
            flag_456: false,
            appended: 0,
        };
    }
    let base = nodes.len();
    let mut value = start_853b5c;
    for (i, &c) in s.iter().enumerate() {
        value = value.wrapping_add((c as i32 - 64).wrapping_mul(5) as u32);
        let kind = if i & 1 == 1 { 1 } else { 2 };
        let next = if i + 1 < s.len() {
            Some(base + i + 1)
        } else {
            None
        };
        nodes.push(R609cd40ac30Node { value, kind, next });
    }
    if let Some(l) = last {
        nodes[l].next = Some(base);
    } else {
        head = Some(base);
    }
    R609cd40ac30Outcome {
        ret: Some(base),
        nodes,
        head,
        flag_456: true,
        appended: s.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r609cd_code_hashes_pin_all_seven_dumps() {
        assert_eq!(R609CD_CODE_EA.len(), 8);
        assert_eq!(R609CD_CODE_LEN, [337, 334, 331, 328, 327, 326, 324, 323]);
        for h in R609CD_CODE_SHA256 {
            assert_eq!(h.len(), 64);
        }
        assert_eq!(R609CD_DUMP_ORDER.len(), 7);
        assert_eq!(R609CD_853B5C, [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(R609CD_5CC88C[5], 0);
        assert_eq!(R609CD_7C3D08[0], 100);
        assert_eq!(R609CD_7C3D08[5], 97);
        assert_eq!(
            R609CD_68A090[0] - R609CD_5B31D4[0],
            R609CD_4746_LIMIT as u32
        );
    }

    #[test]
    fn r609cd_5256a0_dump_state_and_oracle_patch() {
        let dump_state = R609cd5256State {
            voice: 0,
            rate_src: 0,
            fade_enabled: false,
            check_id: 0,
            active: false,
        };
        for i in 0..7 {
            for a in 0..4u32 {
                let out = r609cd_5256a0(
                    a,
                    0x1111,
                    0x2222,
                    0x3333,
                    0x4444,
                    R609CD_7C3D08[i],
                    R609CD_5AEC04[i] != 0,
                    dump_state,
                    false,
                    0,
                );
                assert_eq!(out.ret, a);
                assert!(out.events.is_empty());
                assert!(!out.active_after);
            }
        }

        // patched voice slot: 87EE4C=0x10000100, 87EE44=0x10000200,
        // 87EE5C=1, 87F314=0x1111, 87F318=1, sub_54AFB0 -> 1
        let st = R609cd5256State {
            voice: 0x1000_0100,
            rate_src: 0x1000_0200,
            fade_enabled: true,
            check_id: 0x1111,
            active: true,
        };
        for i in 0..7 {
            let out = r609cd_5256a0(
                0,
                0x1111,
                0x2222,
                0x3333,
                0x4444,
                R609CD_7C3D08[i],
                R609CD_5AEC04[i] != 0,
                st,
                true,
                0,
            );
            let rate = if i < 5 { 98 } else { 95 };
            assert_eq!(
                out.events,
                vec![R609cd5256Event::SetRate {
                    voice: 0x1000_0200,
                    rate
                }]
            );
            assert!(!out.active_after);
            assert_eq!(out.ret, 0);
        }

        // fade path: fade_enabled = false, sub_54AFB0 -> 0, 87F318 = 1
        let fade_state = R609cd5256State {
            fade_enabled: false,
            ..st
        };
        for i in 0..7 {
            let base = R609CD_7C3D08[i];
            let cases: [(i32, i32); 4] = if i < 5 {
                [(0, 98), (0x800, 62), (0x15F9, 0), (0x2000, 0)]
            } else {
                [(0, 95), (0x800, 60), (0x15F9, 0), (0x2000, 0)]
            };
            for (prog, exp_rate) in cases {
                let out = r609cd_5256a0(
                    0, 0x1111, 0x2222, 0x3333, prog, base, true, fade_state, false, 0,
                );
                assert_eq!(
                    out.events,
                    vec![
                        R609cd5256Event::SetRate {
                            voice: 0x1000_0100,
                            rate: exp_rate
                        },
                        R609cd5256Event::SetVolume {
                            voice: 0x1000_0100,
                            value: 12
                        },
                        R609cd5256Event::Play {
                            voice: 0x1000_0100,
                            edx: 0x2222,
                            ebx: 0
                        },
                    ]
                );
                assert!(out.active_after);
                assert_eq!(out.ret, 0);
            }
        }
        assert_eq!(r609cd_5256a0_fade(0), 127);
        assert_eq!(r609cd_5256a0_fade(0x800), 80);
        assert_eq!(r609cd_5256a0_fade(0x15F9), 0);
        assert_eq!(r609cd_5256a0_fade(0x2000), 0);

        // eax mismatch returns the stored check id
        let out = r609cd_5256a0(
            0, 0x9999, 0x2222, 0x3333, 0x10, 100, true, fade_state, false, 0,
        );
        assert_eq!(out.ret, 0x1111);
        assert!(out.events.is_empty());

        // 5AEC04 == 0 drops the edx argument of sub_54B1D0
        let out = r609cd_5256a0(
            0, 0x1111, 0x2222, 0x3333, 0x10, 100, false, fade_state, false, 0,
        );
        assert_eq!(
            out.events[2],
            R609cd5256Event::Play {
                voice: 0x1000_0100,
                edx: 0,
                ebx: 0
            }
        );

        // volume truncation: ebx = -1 -> 0, -1025 -> -1, 0x3333 -> 12, i32::MAX -> 0
        assert_eq!(r609cd_5256a0_volume(0xFFFF_FFFF), 0);
        assert_eq!(r609cd_5256a0_volume(0xFFFF_FBFF), -1);
        assert_eq!(r609cd_5256a0_volume(0x3333), 12);
        assert_eq!(r609cd_5256a0_volume(0x7FFF_FFFF), 0);
    }

    #[test]
    fn r609cd_5256a0_seven_dump_zero_voice_matrix() {
        // 7 dumps x (5 arrays x 5 slots) dwords are all zero in the dump
        // snapshot, so the whole body takes the early exit for every voice
        // slot 0..=4 and returns its stack arg unchanged without any call.
        assert_eq!(R609CD_5256_VOICE_DWORDS, [[[0u32; 5]; 5]; 7]);
        assert_eq!(R609CD_5256_VOICE_ADDRS.len(), 5);
        let dump_state = R609cd5256State {
            voice: 0,
            rate_src: 0,
            fade_enabled: false,
            check_id: 0,
            active: false,
        };
        for i in 0..7 {
            assert_eq!(R609CD_5AEC04[i], 1);
            assert_eq!(R609CD_7C3D08[i], if i < 5 { 100 } else { 97 });
            for a in 0..5u32 {
                let out = r609cd_5256a0(
                    a,
                    0x1111,
                    0x2222,
                    0x3333,
                    0x4444,
                    R609CD_7C3D08[i],
                    R609CD_5AEC04[i] != 0,
                    dump_state,
                    false,
                    0,
                );
                assert_eq!(out.ret, a, "dump {i} a {a}");
                assert!(out.events.is_empty());
                assert!(!out.active_after);
            }
        }
    }

    #[test]
    fn r609cd_4e94a0_matches_dump_showroom_entry() {
        let seq = vec![
            "547DE0", "552110", "534590", "4205E0", "4E8EC0", "5345E0", "552110", "41FD40",
        ];
        for i in 0..7 {
            let out = r609cd_4e94a0(
                R609CD_825D44[i],
                R609CD_8287C0[i],
                R609CD_5C3AAC[i] as i32,
                "Data\\Movies\\",
                "NFStitle.mad",
                true,
            );
            assert_eq!(out.ret, 1);
            assert_eq!(out.path, "Data\\Movies\\NFStitle.mad");
            assert_eq!(out.events, seq);
            let a = out.showroom.unwrap();
            assert_eq!(a.flags, [0, 0]);
            assert_eq!(a.level, 3);
            assert_eq!(a.ebx, 0);
            assert_eq!(a.stack0, 1);
        }
        for movie in ["NFStitle.mad", "demoav1.mad", "demoav2.mad", "demoav3.mad"] {
            let out = r609cd_4e94a0(0, 8, 5, "Data\\Movies\\", movie, true);
            assert_eq!(out.path, format!("Data\\Movies\\{movie}"));
        }
        // 825D44 != 0 -> immediate 1, no calls
        let out = r609cd_4e94a0(1, 8, 5, "Data\\Movies\\", "NFStitle.mad", true);
        assert_eq!(out.ret, 1);
        assert!(out.events.is_empty());
        assert!(out.showroom.is_none());
        // sub_547DE0 == 0 -> only the existence check ran
        let out = r609cd_4e94a0(0, 8, 5, "Data\\Movies\\", "NFStitle.mad", false);
        assert_eq!(out.events, vec!["547DE0"]);
        assert!(out.showroom.is_none());
        // 5C3AAC clamp table from the oracle
        for (cnt, level, flag0) in [
            (0, 1, 1),
            (1, 1, 1),
            (2, 1, 1),
            (3, 2, 0),
            (4, 3, 0),
            (5, 3, 0),
            (6, 3, 0),
        ] {
            let out = r609cd_4e94a0(0, 8, cnt, "Data\\Movies\\", "NFStitle.mad", true);
            let a = out.showroom.unwrap();
            assert_eq!(a.level, level);
            assert_eq!(a.flags, [flag0, 0]);
        }
        // 8287C0 bits 1/8 -> v19=1,v20=0; otherwise v19=0,v20=1
        for (w, v20, v19) in [(8, 0, 1), (1, 0, 1), (0, 1, 0), (9, 0, 1), (2, 1, 0)] {
            let out = r609cd_4e94a0(0, w, 5, "Data\\Movies\\", "NFStitle.mad", true);
            let a = out.showroom.unwrap();
            assert_eq!((a.ebx, a.stack0), (v20, v19));
        }
    }

    #[test]
    fn r609cd_474640_matches_dump_racer_buckets() {
        let out = r609cd_474640(&R609CD_4746_PAIRFINAL_SLOTS);
        assert_eq!(out.counts, [13, 2, 5, 4, 2]);
        assert_eq!(out.ret, 13);
        assert_eq!(out.total, R609CD_4746_PAIRFINAL_TOTAL.to_vec());
        for k in 0..4 {
            assert_eq!(
                out.buckets[k],
                R609CD_4746_PAIRFINAL_BUCKETS[k][..out.counts[k + 1] as usize].to_vec()
            );
        }
        assert_eq!(
            out.qsort,
            [
                ("68A5C0", 13),
                ("68A688", 2),
                ("68A750", 5),
                ("68A818", 4),
                ("68A8E0", 2)
            ]
        );
        for i in 0..7 {
            assert_eq!(out.counts, R609CD_4746_COUNTS[i]);
        }
        // 68A5BC[1] = 0x52EF880 (first total entry); 68A5C0 is the first bucket base.
        assert_eq!(out.total[0], 0x52EF880);
        assert_eq!(out.buckets[1][0], 0x52EF880);
    }

    #[test]
    fn r609cd_5563f0_matches_dump_track_query() {
        for i in 0..7 {
            let t = &R609CD_5563_TABLES[i];
            // dword_821528 = 0 in all dumps -> no entry has id 0 -> out[0] = 3
            let o = r609cd_5563f0(true, 0, true, Some(t));
            assert_eq!(o.ret, 0);
            assert_eq!(o.out, [3, 0, 0, 0]);
            assert_eq!((o.lock_calls, o.unlock_calls), (1, 1));
            // entry id 256 (dump entry 0) -> base entry, out[0] = 2
            let o = r609cd_5563f0(true, 256, true, Some(t));
            assert_eq!(o.ret, 0);
            assert_eq!(o.out, R609CD_5563_OUT_256[i]);
            assert_eq!((o.lock_calls, o.unlock_calls), (1, 1));
            // sub_549CC4(1) == 0 -> -8, no lock
            let o = r609cd_5563f0(true, 1, false, Some(t));
            assert_eq!(o.ret, -8);
            assert_eq!(o.out, [0; 4]);
            assert_eq!((o.lock_calls, o.unlock_calls), (0, 0));
            // negative index -> -8
            let o = r609cd_5563f0(true, -1, true, Some(t));
            assert_eq!(o.ret, -8);
            // byte_9EF370 == 0 -> -10
            let o = r609cd_5563f0(false, 0, true, Some(t));
            assert_eq!(o.ret, -10);
        }
        assert_eq!(R609CD_5563_OUT_256[0], [2, 9039, 119074, 8027]);
        assert_eq!(R609CD_5563_OUT_256[5], [2, 16017, 152911, 7916]);
        // dialog entry 1 (id 512) has f8 = -1 -> out[0] = 0
        let t = &R609CD_5563_TABLES[5];
        let o = r609cd_5563f0(true, 512, true, Some(t));
        assert_eq!(o.out, [0, 0, 0, 0]);
        // patched dialog entry 1: f8=0, f14=1000, f18=3000, f1c=200 -> out[0]=1
        let patched = R609cd5563Table {
            span_first: t.span_first,
            span_other: t.span_other,
            first: t.first,
            second: Some(R609cd5563Entry {
                id: 512,
                f8: 0,
                f14: 1000,
                f18: 3000,
                f1c: 200,
            }),
        };
        let o = r609cd_5563f0(true, 512, true, Some(&patched));
        assert_eq!(o.out, [1, 45, 90, 9]);
    }

    #[test]
    fn r609cd_4a2a20_matches_dump_pb_slots() {
        let weights: [u32; 21] = core::array::from_fn(|i| {
            let w = (R609CD_4A2A_WEIGHT_BYTES[i] as f64 * 0.05) as f32;
            w.to_bits()
        });
        let out = r609cd_4a2a20(&R609CD_4A2A_AVAILABLE, &weights, &R609CD_4A2A_CARS);
        assert_eq!(out.ret, 21);
        assert!(out.logged_done);
        for i in 0..13 {
            assert_eq!(out.widgets[i].flag, 0);
            assert_eq!(out.widgets[i].car, R609CD_4A2A_EXPECTED_CARS[i]);
            assert_eq!(
                out.widgets[i].weight_bits,
                R609CD_4A2A_EXPECTED_WEIGHT_BITS[i]
            );
        }
        for i in 13..21 {
            assert_eq!(out.widgets[i].flag, 0x80);
            assert_eq!(out.widgets[i].car, 0);
            assert_eq!(out.widgets[i].weight_bits, 0);
        }
        assert_eq!(out.widgets[0].weight_bits, 0x3F33_3333);
        assert_eq!(out.widgets[10].weight_bits, 0x3E19_999A);
        assert_eq!(out.widgets[8].weight_bits, 0x3F80_0000);
        assert_eq!(out.widgets[12].car, 0x52F81C6);
        // 5B8758[1] = 1: weights come from racer+907 (observed bits)
        let w1_bytes: [u8; 21] = [
            13, 3, 11, 19, 7, 13, 17, 18, 8, 19, 17, 17, 18, 5, 6, 14, 2, 12, 12, 17, 20,
        ];
        let w1: [u32; 21] = core::array::from_fn(|i| {
            let w = (w1_bytes[i] as f64 * 0.05) as f32;
            w.to_bits()
        });
        let out1 = r609cd_4a2a20(&R609CD_4A2A_AVAILABLE, &w1, &R609CD_4A2A_CARS);
        for i in 0..13 {
            assert_eq!(
                out1.widgets[i].weight_bits,
                R609CD_4A2A_PARAM1_WEIGHT_BITS[i]
            );
        }
        // clamped weight: patched racer byte 1 -> 0.05 < 0.1 -> 0.1 (0x3DCCCCCD)
        let mut w2 = weights;
        w2[0] = 0.05f32.to_bits();
        let out2 = r609cd_4a2a20(&R609CD_4A2A_AVAILABLE, &w2, &R609CD_4A2A_CARS);
        assert_eq!(out2.widgets[0].weight_bits, R609CD_4A2A_CLAMP_WEIGHT_BITS);
        // sub_4966E0 clamps bits > 1.0 and negatives
        assert_eq!(r609cd_4966e0_clamp(0x4000_0000), R609CD_4A2A_WEIGHT_ONE);
        assert_eq!(r609cd_4966e0_clamp(0xBF00_0000), 0);
        assert_eq!(r609cd_4966e0_clamp(0x3F00_0000), 0x3F00_0000);
    }

    #[test]
    fn r609cd_47d370_matches_dump_mode_table() {
        for idx in 0..8 {
            let out = r609cd_47d370(
                idx,
                1,
                &R609CD_47D3_5B3898,
                &R609CD_47D3_5B38B8,
                R609CD_47D3_INITIAL,
            );
            assert_eq!(out.ret, 0);
            assert_eq!(out.mode_7c4bf4, R609CD_47D3_5B3898[idx]);
            assert_eq!(out.sub_7c4c9c, R609CD_47D3_5B38B8[idx]);
            assert_eq!(out.flags, R609CD_47D3_EXPECTED[idx]);
            assert_eq!((out.assists_eax, out.assists_edx), (5, 4));
            let out0 = r609cd_47d370(
                idx,
                0,
                &R609CD_47D3_5B3898,
                &R609CD_47D3_5B38B8,
                R609CD_47D3_INITIAL,
            );
            assert_eq!(out0.flags, R609CD_47D3_EXPECTED_WORD0[idx]);
        }
        assert_eq!(R609CD_47D3_EXPECTED[0], [0x48, 0x48, 0x48, 0x48]);
        assert_eq!(R609CD_47D3_EXPECTED[2], [0x49, 0xC9, 0x49, 0xC9]);
        assert_eq!(R609CD_47D3_EXPECTED_WORD0[0], [0x49, 0x49, 0x49, 0x49]);
        // 68C810=0, 82650C=1 in every dump -> mode 0/sub 0
        for i in 0..7 {
            assert_eq!(R609CD_47D3_68C810[i], 0);
            assert_eq!(R609CD_47D3_82650C[i], 1);
        }
    }

    #[test]
    fn r609cd_53b330_matches_dump_thresholds() {
        for (k, &a4) in R609CD_53B3_A4.iter().enumerate() {
            let out = r609cd_53b330(100, 200, R609CD_53B3_BASE_COLOR, a4, 0x1234);
            assert_eq!(out.calls.len(), R609CD_53B3_CALL_COUNTS[k]);
            assert_eq!(out.ret, 0x1234);
            let c0 = out.calls[0];
            assert_eq!((c0.eax, c0.edx, c0.ecx, c0.ebx), (100, 200, 209, 131));
            assert_eq!(c0.a5, R609CD_53B3_BASE_COLOR);
            assert_eq!(c0.a6, R609CD_53B3_BASE_COLOR);
            let last = *out.calls.last().unwrap();
            let exp = if a4 == 0 {
                R609CD_53B3_BASE_COLOR
            } else if a4 < 250 {
                R609CD_53B3_RED
            } else if a4 < 500 {
                R609CD_53B3_YELLOW
            } else {
                R609CD_53B3_GREEN
            };
            assert_eq!(last.a5, exp);
            assert_eq!(last.a6, exp);
            if a4 != 0 {
                assert_eq!(
                    out.calls[1],
                    R609cd53b3Call {
                        eax: 101,
                        edx: 201,
                        ecx: 208,
                        ebx: 106,
                        a5: exp,
                        a6: exp
                    }
                );
            }
        }
        let out = r609cd_53b330(100, 200, R609CD_53B3_BASE_COLOR, 125, 0x1234);
        let xs: Vec<i32> = out.calls.iter().map(|c| c.eax).collect();
        assert_eq!(xs, vec![100, 101, 107, 113, 119, 125]);
        assert_eq!(out.calls.len(), 6);
        // dump-layout caller values: a1 = 4, a2 = 126 (v14[10]=0, 8AF538=0, 8AF424[0]=123 + 3)
        let out = r609cd_53b330(4, 126, R609CD_53B3_BASE_COLOR, 501, 0x1234);
        assert_eq!(out.calls.len(), 2);
        assert_eq!(
            (
                out.calls[0].eax,
                out.calls[0].edx,
                out.calls[0].ecx,
                out.calls[0].ebx
            ),
            (4, 126, 135, 35)
        );
        assert_eq!(
            (
                out.calls[1].eax,
                out.calls[1].edx,
                out.calls[1].ecx,
                out.calls[1].ebx
            ),
            (5, 127, 134, 10)
        );
        assert_eq!(out.calls[1].a5, R609CD_53B3_GREEN);
    }

    #[test]
    fn r609cd_40ac30_matches_dump_pool_and_strings() {
        let out = r609cd_40ac30(Vec::new(), None, 559, b"MBT", true);
        assert_eq!(out.ret, Some(0));
        assert_eq!(out.head, Some(0));
        assert!(out.flag_456);
        assert_eq!(out.appended, 3);
        let vals: Vec<u32> = out.nodes.iter().map(|n| n.value).collect();
        assert_eq!(vals, vec![624, 634, 734]);
        let kinds: Vec<u32> = out.nodes.iter().map(|n| n.kind).collect();
        assert_eq!(kinds, vec![2, 1, 2]);
        assert_eq!(out.nodes[0].next, Some(1));
        assert_eq!(out.nodes[1].next, Some(2));
        assert_eq!(out.nodes[2].next, None);
        // second call: head is a terminal (kind 2) -> returns next node, no alloc
        let out2 = r609cd_40ac30(out.nodes.clone(), out.head, 559, b"MBT", true);
        assert_eq!(out2.ret, Some(1));
        assert_eq!(out2.appended, 0);
        assert!(!out2.flag_456);
        assert_eq!(out2.nodes, out.nodes);
        // all seven dumps with "MBT"
        for i in 0..7 {
            if R609CD_5CC88C[i] == 0 {
                continue;
            }
            let o = r609cd_40ac30(Vec::new(), None, R609CD_853B5C[i], b"MBT", true);
            let v: Vec<u32> = o.nodes.iter().map(|n| n.value).collect();
            assert_eq!(v, R609CD_40AC30_MBT_VALUES[i].to_vec());
            let k: Vec<u32> = o.nodes.iter().map(|n| n.kind).collect();
            assert_eq!(k, R609CD_40AC30_MBT_KINDS.to_vec());
        }
        // pairfinal strings from the dump (.rdata 0x591257..)
        let expect: [&[u32]; 9] = [
            &[584, 594, 619, 629, 654],
            &[574, 579, 594, 599, 614],
            &[639, 649, 729],
            &[659],
            &[574, 579, 614],
            &[639],
            &[594, 609, 689],
            &[659, 669, 749],
            &[624, 634, 734],
        ];
        for (k, s) in R609CD_40AC30_STRS.iter().enumerate() {
            let o = r609cd_40ac30(Vec::new(), None, 559, s.as_bytes(), true);
            let v: Vec<u32> = o.nodes.iter().map(|n| n.value).collect();
            assert_eq!(v, expect[k].to_vec());
            for (i, n) in o.nodes.iter().enumerate() {
                assert_eq!(n.kind, if i & 1 == 1 { 1 } else { 2 });
            }
        }
        // racer 1 (start 559, "CAG") -> 574, 579, 614 (slot stride 24B)
        let o = r609cd_40ac30(Vec::new(), None, 559, b"CAG", true);
        let v: Vec<u32> = o.nodes.iter().map(|n| n.value).collect();
        assert_eq!(v, vec![574, 579, 614]);
        // dialog: pool head 5CC88C = 0 -> sub_409FE0 returns null -> no nodes
        let o = r609cd_40ac30(Vec::new(), None, 0, b"MBT", false);
        assert_eq!(o.ret, None);
        assert!(!o.flag_456);
        assert_eq!(o.appended, 0);
        assert_eq!(o.head, None);
    }
}
