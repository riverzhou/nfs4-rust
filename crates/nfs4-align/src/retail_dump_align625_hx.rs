//! Round 625 Batch HX -- dump-numeric alignment of 26 functions (82..84 B).
//!
//! Evidence is limited to the decompiled bodies and the seven sparse,
//! ranges-mapped dumps loaded through `tools/research/dump_align_kit.py`
//! (`kit.load()`, `kit.code_pin(ea, size)`, never raw VA indexing). All 26
//! bodies are byte-identical in 7/7 dumps. Every target has `callers=0`, so
//! the models below are driven by the dumped globals/immediates and by
//! synthetic inputs; external callees are represented by opaque closures.
//!
//! Groups:
//! * 18 x 82 B: `sub_558470` (socket shutdown) plus 17 TAPI lazy thunks
//!   (`589EC3..58DB31`) that cache a function pointer in a global slot.
//! * 5 x 83 B:  `465380` (BT%d -> index+1), `48D8B0` (table select + scale),
//!   `4A6200` (four i16 settings), `503100` (table word scan), `568BA0`
//!   (shift16/divide chain, stores first quotient, returns second).
//! * 3 x 84 B:  `4A69F0` (active close), `4B0E40` (predicate -> two words),
//!   `571B30` (resource init/release).

#![allow(dead_code)]

pub const R625HX_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R625HX_NAMES: [&str; 26] = [
    "sub_558470",
    "sub_589EC3",
    "sub_58A38C",
    "sub_58A856",
    "sub_58A9A7",
    "sub_58A9F9",
    "sub_58AA4B",
    "sub_58AC14",
    "sub_58AC66",
    "sub_58B179",
    "sub_58B1CB",
    "sub_58BBF2",
    "sub_58BC44",
    "sub_58C072",
    "sub_58C0C4",
    "sub_58D550",
    "sub_58D5A2",
    "sub_58DB31",
    "sub_465380",
    "sub_48D8B0",
    "sub_4A6200",
    "sub_503100",
    "sub_568BA0",
    "sub_4A69F0",
    "sub_4B0E40",
    "sub_571B30",
];

pub const R625HX_EAS: [u32; 26] = [
    0x00558470, 0x00589EC3, 0x0058A38C, 0x0058A856, 0x0058A9A7, 0x0058A9F9, 0x0058AA4B, 0x0058AC14,
    0x0058AC66, 0x0058B179, 0x0058B1CB, 0x0058BBF2, 0x0058BC44, 0x0058C072, 0x0058C0C4, 0x0058D550,
    0x0058D5A2, 0x0058DB31, 0x00465380, 0x0048D8B0, 0x004A6200, 0x00503100, 0x00568BA0, 0x004A69F0,
    0x004B0E40, 0x00571B30,
];

pub const R625HX_SIZES: [u16; 26] = [
    82, 82, 82, 82, 82, 82, 82, 82, 82, 82, 82, 82, 82, 82, 82, 82, 82, 82, 83, 83, 83, 83, 83, 84,
    84, 84,
];

pub const R625HX_CODE_SHA256: [&str; 26] = [
    "2d50b275934907781fde5708fbbb2ae28e1c879dc0e88e0f285749a0019cb971",
    "b0ff9f8c6ee4e2a34fd525f8f16c97cf1c4b12455c7e6562a41fbaa95b90e583",
    "7ca54c16b91cd234c48a419a1c12b70acb6b25151e8dd0f5de81becfab519a8b",
    "d297788bea492ed4a14dfac4e7b6028173fa1f9a0300490e02602e735cf54275",
    "c5cf8321ba2c2beaccbf2df0b4ea38518275046396e6eebed601eb203614ee42",
    "f424854a1993a4076b437bc586b8db73bc1c679957c69b5b36d7fe8772c698ca",
    "4da736970707ea4592b48c56f474e6513ff4e138aa523bed988f59ba248c3fc9",
    "947b857750a9b9edadc56d72572dbd9fee2e65a4806f2a2a05d9ab7c33707e7f",
    "b036d6c1a690c5ac33bdef8e08090286547b0c05182ba0025d359e94f4b15cb2",
    "9c794bfa5a0e877e5651eaf8740f304b233da946979e24fb8a2ebf49592ec091",
    "47d0b2b71f0773209972fcf458923b8a332da9688145cf93a6d0e65e16009591",
    "9643f605e854cc2f92d6d11f2491afefd3a53e41a12c8b75585379b828ecd9c8",
    "79db951f7b134a3b2b11130d4e9d7b12f8218e8427d90b135557833ed923f94d",
    "0171c39adaf06a613eccd7591b92f1f0048a01dc0002d24893106e5b2a845f55",
    "a679c522088901fff8b48aa41944c7a255842cb4f93328fe92953b6aea9a8c5a",
    "5371873c9b11eb86f285522329c4a7163d099dee972d0758b13ec0b1a4c3fd4f",
    "c825bd79ca078744fac57b7b861bf0d74659edcae6d636c1b2995d2883c60e12",
    "faba07b2a6153670408c556a4c2adaa3ef5772e2852175cf0427af0fa9de47d2",
    "09861a69d1f6c2c2969a8c3e2414fcc88c3358c67446fba102353dc58f1086dc",
    "dc424d0ac37a53dfc4df0a86141103956928e75cd2da336348b6a30c1755c637",
    "6fbb425903fcbe064feceb844dcfab486554e6bd6a54ad770c21c6ba0d6f0ecc",
    "f02a8d5f38a946bbe6a527eb477c0b0993f77dd263a38500beabf179a8decfee",
    "aba58f2707bd6ade926e2d165504e66741a6d087620242c8c6ba7fba463c8361",
    "b05da2cffd5d3a6458c0f089f3ebc8cab9e622e3f515760bce34ca71ed1be915",
    "512df603a53500bbf9d6f80534636b8b670dfc2f2aa9e645a429ce8ef6430b46",
    "f539828adf5639a9f018c5325927af13798f9cdcc06c470c00e9870f9f69b755",
];

pub const R625HX_CODE_FNV64: [u64; 26] = [
    0xC55000C7723A2FA6,
    0xF6365B0577BD0534,
    0x040B91CFC8FF750F,
    0x469FA734DB0BC877,
    0x03CE67FF19926C12,
    0x1AEDBD1188689C19,
    0x28CE4D28ED9B4FB7,
    0x690DDD3E6148E877,
    0x457B07BE1B1E2012,
    0x319FD66A751D8C49,
    0x32D6844F1272F2B7,
    0x9A707AAF66A434AD,
    0x5EF03E3FC791BB33,
    0xEECA7CE10B1025EB,
    0xE863E609F04ABA71,
    0xC7D01BB0FAA84957,
    0x7300940C919B4301,
    0x6BD52C36B5909933,
    0x235B4F939D18516A,
    0x025A4AB26479C56B,
    0x222A5C93568922C5,
    0x0C1079D41F81F031,
    0xDDCFB2EBA855A0EE,
    0x7C25A08EBFA108C1,
    0x7A0B723EA3FE5D70,
    0xF55675C5D128EDD3,
];

/// All 26 bodies are identical in 7/7 dumps (`kit.code_pin(...).same`).
pub const R625HX_CODE_SAME: [bool; 26] = [true; 26];

// ---------------------------------------------------------------------------
// TAPI lazy thunks (indices 1..=17): slot=0 -> resolve; failure -> slot=-1;
// slot=-1 -> error code; otherwise tail-call slot with the five arguments.
// ---------------------------------------------------------------------------
pub const R625HX_THUNK_NAMES: [&str; 17] = [
    "lineAgentSpecific",
    "lineDevSpecific",
    "lineGenerateTone",
    "lineGetAddressID",
    "lineGetAddressIDA",
    "lineGetAddressIDW",
    "lineGetAgentCapsA",
    "lineGetAgentCapsW",
    "lineGetDevCapsA",
    "lineGetDevCapsW",
    "lineMakeCallA",
    "lineMakeCallW",
    "linePickupA",
    "linePickupW",
    "phoneGetDevCaps",
    "phoneGetDevCapsA",
    "phoneInitialize",
];

pub const R625HX_THUNK_GLOBALS: [u32; 17] = [
    0x005C_AB60,
    0x005C_ABA0,
    0x005C_ABDC,
    0x005C_ABEC,
    0x005C_ABF0,
    0x005C_ABF4,
    0x005C_AC0C,
    0x005C_AC10,
    0x005C_AC54,
    0x005C_AC58,
    0x005C_ACE0,
    0x005C_ACE4,
    0x005C_AD18,
    0x005C_AD1C,
    0x005C_AE2C,
    0x005C_AE30,
    0x005C_AE7C,
];

pub const R625HX_THUNK_STRING_PTRS: [u32; 17] = [
    0x005C_97A4,
    0x005C_98E4,
    0x005C_99E0,
    0x005C_9A30,
    0x005C_9A44,
    0x005C_9A58,
    0x005C_9AEC,
    0x005C_9B00,
    0x005C_9C4C,
    0x005C_9C5C,
    0x005C_9EC4,
    0x005C_9ED4,
    0x005C_9FA4,
    0x005C_9FB0,
    0x005C_A514,
    0x005C_A524,
    0x005C_A65C,
];

pub const R625HX_THUNK_ERROR_LINE: u32 = 0x8000_0049;
pub const R625HX_THUNK_ERROR_PHONE: u32 = 0x9000_001D;

pub const R625HX_THUNK_ERRORS: [u32; 17] = [
    0x8000_0049,
    0x8000_0049,
    0x8000_0049,
    0x8000_0049,
    0x8000_0049,
    0x8000_0049,
    0x8000_0049,
    0x8000_0049,
    0x8000_0049,
    0x8000_0049,
    0x8000_0049,
    0x8000_0049,
    0x8000_0049,
    0x8000_0049,
    0x9000_001D,
    0x9000_001D,
    0x9000_001D,
];

/// All 17 cached slots are zero in all seven dumps (byte order is R625HX_DUMPS).
pub const R625HX_THUNK_GLOBAL_DUMP: [[u32; 7]; 17] = [[0; 7]; 17];
pub const R625HX_THUNK_RESOLVER: u32 = 0x0058_9CF8;

// ---------------------------------------------------------------------------
// sub_558470 @ 0x00558470: socket shutdown + tick wait.
// ---------------------------------------------------------------------------
pub const R625HX_558470_9ED3A4_DUMP: [u32; 7] = [0; 7];
pub const R625HX_558470_9ED3A8_DUMP: [u32; 7] = [0; 7];
pub const R625HX_558470_9ED3AC_DUMP: [u32; 7] = [0; 7];
pub const R625HX_558470_CLOSESOCKET_CALL: u32 = 0x0058_E8EA;
pub const R625HX_558470_TICK_CALL: u32 = 0x0054_6790;

// ---------------------------------------------------------------------------
// sub_465380 @ 0x00465380: sscanf(a1[+0x18], "BT%d", &v3); v3=index.
// ---------------------------------------------------------------------------
pub const R625HX_465380_7C4CE0_DUMP: [u32; 7] = [1; 7];
pub const R625HX_465380_68AB08_DUMP: [u32; 7] = [0; 7];
pub const R625HX_465380_FMT_PTR: u32 = 0x0059_3EC6;
pub const R625HX_465380_FMT: &[u8] = b"BT%d\0";
pub const R625HX_465380_LOG_PTR: u32 = 0x0059_3EBF;
pub const R625HX_465380_LOG_STR: &[u8] = b"mainCr";
pub const R625HX_465380_TEXT_OFFSET: u32 = 0x18;
pub const R625HX_465380_RETURN: i32 = 18;
pub const R625HX_465380_LOG_CALL: u32 = 0x0049_2520;
pub const R625HX_465380_SCANF_CALL: u32 = 0x0054_DA18;

// ---------------------------------------------------------------------------
// sub_48D8B0 @ 0x0048D8B0: 7C4BEC==1 ? 7C3DC8 : 7C3D68; [18]=v*3.0+1.0.
// ---------------------------------------------------------------------------
pub const R625HX_48D8B0_7C4BEC_DUMP: [u32; 7] = [0; 7];
pub const R625HX_48D8B0_596BB0_BITS_DUMP: [u32; 7] = [0x4040_0000; 7];
pub const R625HX_48D8B0_7C3DC8_FIELD18: [u32; 7] = [0x3F80_0000; 7];
pub const R625HX_48D8B0_7C3D68_FIELD18: [u32; 7] = [0x3F80_0000; 7];
pub const R625HX_48D8B0_TABLE_IF_ONE: u32 = 0x007C_3DC8;
pub const R625HX_48D8B0_TABLE_ELSE: u32 = 0x007C_3D68;
pub const R625HX_48D8B0_FIELD18_OFFSET: u32 = 0x48;
pub const R625HX_48D8B0_SCALE_CALL: u32 = 0x004B_C7E0;

// ---------------------------------------------------------------------------
// sub_4A6200 @ 0x004A6200: four (i16)sub_534620() results -> 741418..741424.
// ---------------------------------------------------------------------------
pub const R625HX_4A6200_741418_DUMP: [i32; 7] = [33; 7];
pub const R625HX_4A6200_74141C_DUMP: [i32; 7] = [13; 7];
pub const R625HX_4A6200_741420_DUMP: [i32; 7] = [34; 7];
pub const R625HX_4A6200_741424_DUMP: [i32; 7] = [16; 7];
pub const R625HX_4A6200_STRING_PTRS: [u32; 4] =
    [0x0059_7D93, 0x0059_7D98, 0x0059_7D9D, 0x0059_7DA2];
pub const R625HX_4A6200_STRINGS: [&[u8]; 4] = [b"uda3\0", b"dda1\0", b"uda4\0", b"dda2\0"];
pub const R625HX_4A6200_CALL: u32 = 0x0053_4620;

// ---------------------------------------------------------------------------
// sub_503100 @ 0x00503100: scan non-null rows of 0x5BD414 (stride 20) for
// word at +4 == 67; the seven dumps hold 81 rows and row 73 matches.
// ---------------------------------------------------------------------------
pub const R625HX_503100_TABLE: u32 = 0x005B_D414;
pub const R625HX_503100_STRIDE: usize = 20;
pub const R625HX_503100_WORD_OFFSET: usize = 4;
pub const R625HX_503100_ENTRIES: usize = 81;
pub const R625HX_503100_MATCH: u16 = 67;
pub const R625HX_503100_MATCH_INDEX: i32 = 73;
pub const R625HX_503100_MATCH_STRING_PTR: u32 = 0x0059_C54A;
pub const R625HX_503100_MATCH_STRING: &[u8] = b"AI ACC0 acceleration table section\0";
pub const R625HX_503100_FIRST_PTR: u32 = 0x0059_BEC7;
pub const R625HX_503100_FIRST_STRING: &[u8] = b"Serial Number\0";
pub const R625HX_503100_NULL_TERMINATOR: usize = 81;
pub const R625HX_503100_TABLE_END: u32 = 0x005B_DA68;
pub const R625HX_503100_WORDS: [u16; 81] = [
    0, 1, 2, 3, 75, 4, 5, 6, 7, 76, 8, 77, 9, 78, 10, 11, 79, 12, 13, 14, 15, 16, 17, 18, 19, 20,
    21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 80, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43,
    44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67,
    68, 69, 70, 71, 72, 73, 74,
];

// ---------------------------------------------------------------------------
// sub_568BA0 @ 0x00568BA0: two (a1 >> 16) shift/divide passes; *a3 gets the
// first quotient, the function returns the second.
// ---------------------------------------------------------------------------
pub const R625HX_568BA0_SHIFT: u32 = 16;
pub const R625HX_568BA0_CALL_SHIFT: u32 = 0x0056_8B40;
pub const R625HX_568BA0_CALL_DIVIDE_A: u32 = 0x0056_88A0;
pub const R625HX_568BA0_CALL_DIVIDE_B: u32 = 0x0056_87E0;

// ---------------------------------------------------------------------------
// sub_4A69F0 @ 0x004A69F0: if active, clear it and call 526160 + 526230.
// ---------------------------------------------------------------------------
pub const R625HX_4A69F0_74147C_DUMP: [u32; 7] = [0; 7];
pub const R625HX_4A69F0_7C4CE4_DUMP: [u32; 7] = [0; 7];
pub const R625HX_4A69F0_7C3C10_DUMP: [u32; 7] = [0; 7];
pub const R625HX_4A69F0_SECOND_ARG: u32 = 0x33;
pub const R625HX_4A69F0_CALL_FIRST: u32 = 0x0052_6160;
pub const R625HX_4A69F0_CALL_SECOND: u32 = 0x0052_6230;

// ---------------------------------------------------------------------------
// sub_4B0E40 @ 0x004B0E40: predicate then word[+12]=388 and word[+14]=416/45.
// ---------------------------------------------------------------------------
pub const R625HX_4B0E40_PRED_CALL: u32 = 0x004B_0E10;
pub const R625HX_4B0E40_FLAG_OFFSET: u32 = 0x0B;
pub const R625HX_4B0E40_FLAG_MASK: u8 = 0x20;
pub const R625HX_4B0E40_WORD12_OFFSET: u32 = 0x0C;
pub const R625HX_4B0E40_WORD14_OFFSET: u32 = 0x0E;
pub const R625HX_4B0E40_WORD12: u16 = 388;
pub const R625HX_4B0E40_WORD14_HIGH: u16 = 416;
pub const R625HX_4B0E40_WORD14_LOW: u16 = 45;

// ---------------------------------------------------------------------------
// sub_571B30 @ 0x00571B30: optional resource at +0x1C; state +8; first byte
// +0xC; callback is vtable +0x2C; release is sub_545B30.
// ---------------------------------------------------------------------------
pub const R625HX_571B30_SLOT_OFFSET: u32 = 0x1C;
pub const R625HX_571B30_STATE_OFFSET: u32 = 0x08;
pub const R625HX_571B30_FIRST_OFFSET: u32 = 0x0C;
pub const R625HX_571B30_CALLBACK_OFFSET: u32 = 0x2C;
pub const R625HX_571B30_RELEASE_CALL: u32 = 0x0054_5B30;

#[cfg(test)]
mod tests {
    use super::*;

    const ARGS: [u32; 5] = [
        0x1111_0001,
        0x2222_0002,
        0x3333_0003,
        0x4444_0004,
        0x5555_0005,
    ];

    fn thunk_model(
        slot: &mut u32,
        name_ptr: u32,
        err: u32,
        resolver: impl FnOnce(u32, &mut u32) -> i32,
        dispatch: impl FnOnce(u32, &[u32; 5]) -> i32,
    ) -> i32 {
        if *slot == 0 {
            let hr = resolver(name_ptr, slot);
            if hr != 0 {
                *slot = u32::MAX;
                return hr;
            }
        }
        if *slot == u32::MAX {
            return err as i32;
        }
        dispatch(*slot, &ARGS)
    }

    #[test]
    fn r625hx_code_pins_for_all_26() {
        assert_eq!(R625HX_DUMPS.len(), 7);
        assert_eq!(R625HX_NAMES.len(), 26);
        let mut total = 0usize;
        for i in 0..26 {
            assert_eq!(
                R625HX_EAS[i],
                u32::from_str_radix(&R625HX_NAMES[i][4..], 16).unwrap()
            );
            assert_eq!(R625HX_CODE_SHA256[i].len(), 64);
            assert!(R625HX_CODE_SHA256[i].bytes().all(|b| b.is_ascii_hexdigit()));
            assert!(R625HX_CODE_SHA256[i]
                .bytes()
                .all(|b| !b.is_ascii_uppercase()));
            assert_ne!(R625HX_CODE_FNV64[i], 0);
            assert!(R625HX_CODE_SAME[i]);
            total += R625HX_SIZES[i] as usize;
        }
        assert_eq!(total, 2143);
        assert_eq!(R625HX_SIZES.iter().filter(|&&s| s == 82).count(), 18);
        assert_eq!(R625HX_SIZES.iter().filter(|&&s| s == 83).count(), 5);
        assert_eq!(R625HX_SIZES.iter().filter(|&&s| s == 84).count(), 3);
    }

    #[test]
    fn r625hx_tapi_thunk_table_resolves_caches_and_errors() {
        assert_eq!(R625HX_THUNK_NAMES.len(), 17);
        assert_eq!(R625HX_THUNK_GLOBALS.len(), 17);
        assert_eq!(R625HX_THUNK_STRING_PTRS.len(), 17);
        assert!(R625HX_THUNK_GLOBALS.windows(2).all(|w| w[0] < w[1]));
        assert!(R625HX_THUNK_STRING_PTRS.windows(2).all(|w| w[0] < w[1]));
        for i in 0..17 {
            let err = R625HX_THUNK_ERRORS[i];
            if i < 14 {
                assert!(R625HX_THUNK_NAMES[i].starts_with("line"));
                assert_eq!(err, R625HX_THUNK_ERROR_LINE);
                assert_eq!(err as i32, -2_147_483_575);
            } else {
                assert!(R625HX_THUNK_NAMES[i].starts_with("phone"));
                assert_eq!(err, R625HX_THUNK_ERROR_PHONE);
                assert_eq!(err as i32, -1_879_048_163);
            }
            assert_eq!(R625HX_THUNK_GLOBAL_DUMP[i], [0; 7]);

            // Cached non-sentinel slot: resolver is not called; all 5 args pass.
            let mut slot = 0x4000_0000u32 + i as u32 * 0x100;
            let expect = slot;
            let mut seen = (0u32, [0u32; 5]);
            let r = thunk_model(
                &mut slot,
                R625HX_THUNK_STRING_PTRS[i],
                err,
                |_, _| panic!("cached slot must not resolve"),
                |ptr, args| {
                    seen = (ptr, *args);
                    0x5500 + i as i32
                },
            );
            assert_eq!(r, 0x5500 + i as i32);
            assert_eq!(seen, (expect, ARGS));
            assert_eq!(slot, expect);

            // Sentinel slot: straight to the error code, no call.
            let mut sentinel = u32::MAX;
            let r = thunk_model(
                &mut sentinel,
                R625HX_THUNK_STRING_PTRS[i],
                err,
                |_, _| panic!("sentinel must not resolve"),
                |_, _| panic!("sentinel must not dispatch"),
            );
            assert_eq!(r, err as i32);
            assert_eq!(sentinel, u32::MAX);

            // Empty slot, resolver success (0 writes ptr): dispatch via ptr.
            let mut slot = 0u32;
            let mut resolver_seen = (0u32, 0u32);
            let resolved = 0x7000_0000u32 + i as u32;
            let r = thunk_model(
                &mut slot,
                R625HX_THUNK_STRING_PTRS[i],
                err,
                |name, out| {
                    resolver_seen = (name, *out);
                    *out = resolved;
                    0
                },
                |ptr, args| {
                    assert_eq!(ptr, resolved);
                    assert_eq!(*args, ARGS);
                    0x6600 + i as i32
                },
            );
            assert_eq!(r, 0x6600 + i as i32);
            assert_eq!(resolver_seen, (R625HX_THUNK_STRING_PTRS[i], 0));
            assert_eq!(slot, resolved);

            // A filled non-sentinel slot resolves: dispatch again without resolver.
            let r = thunk_model(
                &mut slot,
                R625HX_THUNK_STRING_PTRS[i],
                err,
                |_, _| panic!("filled slot must not resolve"),
                |ptr, args| {
                    assert_eq!(ptr, resolved);
                    assert_eq!(*args, ARGS);
                    0x6700 + i as i32
                },
            );
            assert_eq!(r, 0x6700 + i as i32);
            assert_eq!(slot, resolved);

            // Empty slot, resolver failure: store sentinel and return HRESULT.
            let mut slot = 0u32;
            let hr = 0x8007_007Eu32 as i32;
            let r = thunk_model(
                &mut slot,
                R625HX_THUNK_STRING_PTRS[i],
                err,
                |name, out| {
                    assert_eq!(name, R625HX_THUNK_STRING_PTRS[i]);
                    assert_eq!(*out, 0);
                    hr
                },
                |_, _| panic!("resolver failure must not dispatch"),
            );
            assert_eq!(r, hr);
            assert_eq!(slot, u32::MAX);
        }

        assert_eq!(R625HX_THUNK_NAMES[0], "lineAgentSpecific");
        assert_eq!(R625HX_THUNK_NAMES[13], "linePickupW");
        assert_eq!(R625HX_THUNK_NAMES[14], "phoneGetDevCaps");
        assert_eq!(R625HX_THUNK_NAMES[16], "phoneInitialize");
        assert_eq!(R625HX_THUNK_RESOLVER, 0x0058_9CF8);
    }

    #[test]
    fn r625hx_558470_socket_close_then_wait() {
        assert_eq!(R625HX_558470_9ED3A4_DUMP, [0; 7]);
        assert_eq!(R625HX_558470_9ED3A8_DUMP, [0; 7]);
        assert_eq!(R625HX_558470_9ED3AC_DUMP, [0; 7]);
        assert_eq!(R625HX_558470_CLOSESOCKET_CALL, 0x0058_E8EA);
        assert_eq!(R625HX_558470_TICK_CALL, 0x0054_6790);

        fn model(g: &mut [u32; 3], log: &mut Vec<String>, ticks_until_set: u32) -> i32 {
            // g[0]=9ED3A8, g[1]=9ED3A4, g[2]=9ED3AC
            if g[0] == 0 {
                return 1;
            }
            g[0] = 0;
            log.push(format!("closesocket({:#x})", g[2]));
            if g[1] != 0 {
                return 1;
            }
            let mut n = 0u32;
            loop {
                log.push("546790(1)".to_string());
                n += 1;
                if n >= ticks_until_set {
                    g[1] = 1;
                }
                if g[1] != 0 || n > 1000 {
                    break;
                }
            }
            1
        }

        // Dumped groups: 9ED3A8=0 so the very first branch returns 1 untouched.
        for d in 0..7 {
            let mut g = [
                R625HX_558470_9ED3A8_DUMP[d],
                R625HX_558470_9ED3A4_DUMP[d],
                R625HX_558470_9ED3AC_DUMP[d],
            ];
            let mut log = Vec::new();
            assert_eq!(model(&mut g, &mut log, 1), 1);
            assert_eq!(g, [0, 0, 0]);
            assert!(log.is_empty());
        }

        // Active path closes 9ED3AC, then ticks 546790(1) until 9ED3A4 != 0.
        let mut g = [1, 0, 0x1234_5678];
        let mut log = Vec::new();
        assert_eq!(model(&mut g, &mut log, 3), 1);
        assert_eq!(g[0], 0);
        assert_eq!(g[1], 1);
        assert_eq!(g[2], 0x1234_5678);
        assert_eq!(log[0], "closesocket(0x12345678)");
        assert_eq!(log.iter().filter(|s| *s == "546790(1)").count(), 3);

        let mut g = [1, 1, 0x9ED3_AC];
        let mut log = Vec::new();
        assert_eq!(model(&mut g, &mut log, 5), 1);
        assert_eq!(g, [0, 1, 0x9ED3_AC]);
        assert_eq!(log, vec!["closesocket(0x9ed3ac)"]);
    }

    #[test]
    fn r625hx_465380_bt_format_sets_count() {
        assert_eq!(R625HX_465380_7C4CE0_DUMP, [1; 7]);
        assert_eq!(R625HX_465380_68AB08_DUMP, [0; 7]);
        assert_eq!(R625HX_465380_FMT_PTR, 0x0059_3EC6);
        assert_eq!(R625HX_465380_FMT, b"BT%d\0");
        assert_eq!(R625HX_465380_LOG_PTR, 0x0059_3EBF);
        assert_eq!(R625HX_465380_LOG_STR, b"mainCr");
        assert_eq!(R625HX_465380_TEXT_OFFSET, 0x18);
        assert_eq!(R625HX_465380_RETURN, 18);
        assert_eq!(R625HX_465380_LOG_CALL, 0x0049_2520);
        assert_eq!(R625HX_465380_SCANF_CALL, 0x0054_DA18);

        // Minimal "%d" after the literal BT prefix (optional blanks/sign).
        fn bt_index(s: &str) -> Option<i32> {
            let rest = s.strip_prefix("BT")?;
            let rest = rest.trim_start_matches([' ', '\t', '\r', '\n', '\x0b', '\x0c']);
            let (neg, digits) = if let Some(r) = rest.strip_prefix('-') {
                (true, r)
            } else if let Some(r) = rest.strip_prefix('+') {
                (false, r)
            } else {
                (false, rest)
            };
            let n = digits.bytes().take_while(u8::is_ascii_digit).count();
            if n == 0 {
                return None;
            }
            let v: i32 = digits[..n].parse().ok()?;
            Some(if neg { -v } else { v })
        }

        // Dump post-state 7C4CE0=1 / 68AB08=0 equals v3+1 / v3 for v3=0.
        let v3 = bt_index("BT0").unwrap();
        assert_eq!((v3 + 1, v3), (1, 0));
        for d in 0..7 {
            assert_eq!(R625HX_465380_7C4CE0_DUMP[d], 1);
            assert_eq!(R625HX_465380_68AB08_DUMP[d], 0);
        }
        for (text, want_v3) in [("BT17", 17), ("BT3", 3), ("BT-3", -3), ("BT 42 x", 42)] {
            let v3 = bt_index(text).unwrap();
            assert_eq!((v3 + 1, v3), (want_v3 + 1, want_v3), "{text}");
        }
        assert_eq!(bt_index("BT17").unwrap() + 1, R625HX_465380_RETURN);
        assert!(bt_index("XX1").is_none());
    }

    #[test]
    fn r625hx_48d8b0_selects_table_and_scales_field18() {
        assert_eq!(R625HX_48D8B0_7C4BEC_DUMP, [0; 7]);
        assert_eq!(R625HX_48D8B0_596BB0_BITS_DUMP, [0x4040_0000; 7]);
        assert_eq!(R625HX_48D8B0_7C3DC8_FIELD18, [0x3F80_0000; 7]);
        assert_eq!(R625HX_48D8B0_7C3D68_FIELD18, [0x3F80_0000; 7]);
        assert_eq!(R625HX_48D8B0_TABLE_IF_ONE, 0x007C_3DC8);
        assert_eq!(R625HX_48D8B0_TABLE_ELSE, 0x007C_3D68);
        assert_eq!(R625HX_48D8B0_FIELD18_OFFSET, 0x48);
        assert_eq!(R625HX_48D8B0_SCALE_CALL, 0x004B_C7E0);
        assert_eq!(f32::from_bits(R625HX_48D8B0_596BB0_BITS_DUMP[0]), 3.0);
        assert_eq!(f32::from_bits(R625HX_48D8B0_7C3DC8_FIELD18[0]), 1.0);
        assert_eq!(f32::from_bits(R625HX_48D8B0_7C3D68_FIELD18[0]), 1.0);

        fn model(selector: u32, v: f32) -> (bool, u32, f32) {
            let first = selector == 1;
            let table = if first {
                R625HX_48D8B0_TABLE_IF_ONE
            } else {
                R625HX_48D8B0_TABLE_ELSE
            };
            (first, table, v * 3.0 + 1.0)
        }

        // Dump selector is 0 in all 7 captures -> else table 0x7C3D68.
        for d in 0..7 {
            let (first, table, value) = model(R625HX_48D8B0_7C4BEC_DUMP[d], 0.0);
            assert!(!first);
            assert_eq!(table, R625HX_48D8B0_TABLE_ELSE);
            assert_eq!(value.to_bits(), R625HX_48D8B0_7C3D68_FIELD18[d]);
            assert_eq!(value, 1.0);
        }
        let (first, table, value) = model(1, 2.0);
        assert!(first);
        assert_eq!(table, R625HX_48D8B0_TABLE_IF_ONE);
        assert_eq!(value, 7.0);
        let (first, table, value) = model(2, -1.0);
        assert!(!first);
        assert_eq!(table, R625HX_48D8B0_TABLE_ELSE);
        assert_eq!(value, -2.0);
    }

    #[test]
    fn r625hx_4a6200_reads_four_i16_settings() {
        assert_eq!(R625HX_4A6200_741418_DUMP, [33; 7]);
        assert_eq!(R625HX_4A6200_74141C_DUMP, [13; 7]);
        assert_eq!(R625HX_4A6200_741420_DUMP, [34; 7]);
        assert_eq!(R625HX_4A6200_741424_DUMP, [16; 7]);
        assert_eq!(
            R625HX_4A6200_STRING_PTRS,
            [0x0059_7D93, 0x0059_7D98, 0x0059_7D9D, 0x0059_7DA2]
        );
        assert_eq!(
            R625HX_4A6200_STRINGS,
            [b"uda3\0", b"dda1\0", b"uda4\0", b"dda2\0"]
        );
        assert_eq!(R625HX_4A6200_CALL, 0x0053_4620);

        fn model(raw: [i32; 4]) -> [i32; 4] {
            [
                i32::from(raw[0] as i16),
                i32::from(raw[1] as i16),
                i32::from(raw[2] as i16),
                i32::from(raw[3] as i16),
            ]
        }
        for d in 0..7 {
            let dumped = [
                R625HX_4A6200_741418_DUMP[d],
                R625HX_4A6200_74141C_DUMP[d],
                R625HX_4A6200_741420_DUMP[d],
                R625HX_4A6200_741424_DUMP[d],
            ];
            assert_eq!(dumped, [33, 13, 34, 16]);
            assert_eq!(model(dumped), dumped);
        }
        // cwde sign-extension: low 16 bits are the signed setting.
        assert_eq!(model([-3, 0x0001_0005, -2, 0x7FFF]), [-3, 5, -2, 32767]);
        assert_eq!(i32::from(i16::MIN), -32768);
    }

    #[test]
    fn r625hx_503100_scans_table_for_word_67() {
        assert_eq!(R625HX_503100_TABLE, 0x005B_D414);
        assert_eq!(R625HX_503100_STRIDE, 20);
        assert_eq!(R625HX_503100_WORD_OFFSET, 4);
        assert_eq!(R625HX_503100_ENTRIES, 81);
        assert_eq!(R625HX_503100_WORDS.len(), R625HX_503100_ENTRIES);
        assert_eq!(R625HX_503100_MATCH, 67);
        assert_eq!(R625HX_503100_MATCH_INDEX, 73);
        assert_eq!(R625HX_503100_MATCH_STRING_PTR, 0x0059_C54A);
        assert_eq!(
            R625HX_503100_MATCH_STRING,
            b"AI ACC0 acceleration table section\0"
        );
        assert_eq!(R625HX_503100_FIRST_PTR, 0x0059_BEC7);
        assert_eq!(R625HX_503100_FIRST_STRING, b"Serial Number\0");
        assert_eq!(R625HX_503100_NULL_TERMINATOR, 81);
        assert_eq!(R625HX_503100_TABLE_END, 0x005B_DA68);
        assert_eq!(
            R625HX_503100_TABLE + 20 * R625HX_503100_NULL_TERMINATOR as u32,
            R625HX_503100_TABLE_END
        );
        assert_eq!(R625HX_503100_WORDS[0], 0);
        assert_eq!(R625HX_503100_WORDS[73], 67);
        assert_eq!(R625HX_503100_WORDS.iter().filter(|&&w| w == 67).count(), 1);

        fn model(present: &[bool], words: &[u16]) -> i32 {
            let mut i = 0usize;
            while present[i] {
                if words[i] == R625HX_503100_MATCH {
                    return i as i32;
                }
                i += 1;
            }
            -1
        }

        // 81 rows plus the dumped null terminator checked by the loop condition.
        let mut present = [true; 82];
        present[81] = false;
        // The 81 row words are identical in 7/7 dumps and all pointers nonzero.
        assert_eq!(model(&present, &R625HX_503100_WORDS), 73);
        assert_eq!(
            model(&present, &R625HX_503100_WORDS),
            R625HX_503100_MATCH_INDEX
        );

        // A null row terminates the scan even if the word would match.
        let mut end_before_match = [true; 82];
        end_before_match[81] = false;
        end_before_match[73] = false;
        assert_eq!(model(&end_before_match, &R625HX_503100_WORDS), -1);
        // Missing word 67 -> -1 after all 81 rows.
        let mut words = R625HX_503100_WORDS;
        words[73] = 0;
        assert_eq!(model(&present, &words), -1);
        // Boundary: including row 73 finds it, stopping at row 72 does not.
        let mut up_to_72 = [false; 82];
        for p in up_to_72.iter_mut().take(73) {
            *p = true;
        }
        assert_eq!(model(&up_to_72, &R625HX_503100_WORDS), -1);
        up_to_72[73] = true;
        assert_eq!(model(&up_to_72, &R625HX_503100_WORDS), 73);
    }

    #[test]
    fn r625hx_568ba0_shift_divide_chain() {
        assert_eq!(R625HX_568BA0_SHIFT, 16);
        assert_eq!(R625HX_568BA0_CALL_SHIFT, 0x0056_8B40);
        assert_eq!(R625HX_568BA0_CALL_DIVIDE_A, 0x0056_88A0);
        assert_eq!(R625HX_568BA0_CALL_DIVIDE_B, 0x0056_87E0);

        fn model(
            a1: i32,
            a2: i32,
            a3: &mut i32,
            log: &mut Vec<&'static str>,
            mut shift: impl FnMut(i32, u32) -> (u32, u32),
            mut q_first: impl FnMut(u32, u32, i32) -> i32,
            mut q_second: impl FnMut(u32, u32, i32) -> i32,
        ) -> i32 {
            log.push("568B40(a1,16)");
            let (lo, hi) = shift(a1, R625HX_568BA0_SHIFT);
            log.push("5688A0(lo,hi,a2)");
            let first = q_first(lo, hi, a2);
            *a3 = first;
            log.push("568B40(a1,16)");
            let (lo2, hi2) = shift(a1, R625HX_568BA0_SHIFT);
            log.push("5687E0(lo2,hi2,a2)");
            q_second(lo2, hi2, a2)
        }

        let mut out = 0i32;
        let mut log = Vec::new();
        let mut shift_args = [(0i32, 0u32); 2];
        let mut shift_n = 0usize;
        let mut q_first_args = (0u32, 0u32, 0i32);
        let mut q_second_args = (0u32, 0u32, 0i32);
        let ret = model(
            0x1234_5678,
            -3,
            &mut out,
            &mut log,
            |value, amount| {
                shift_args[shift_n] = (value, amount);
                shift_n += 1;
                (0xAAAA_5555, 0x0000_0011)
            },
            |lo, hi, divisor| {
                q_first_args = (lo, hi, divisor);
                0x1111_2222
            },
            |lo, hi, divisor| {
                q_second_args = (lo, hi, divisor);
                0x3333_4444
            },
        );
        assert_eq!(ret, 0x3333_4444);
        assert_eq!(out, 0x1111_2222);
        assert_eq!(shift_n, 2);
        assert_eq!(shift_args, [(0x1234_5678, 16), (0x1234_5678, 16)]);
        assert_eq!(q_first_args, (0xAAAA_5555, 0x0000_0011, -3));
        assert_eq!(q_second_args, (0xAAAA_5555, 0x0000_0011, -3));
        assert_eq!(
            log,
            vec![
                "568B40(a1,16)",
                "5688A0(lo,hi,a2)",
                "568B40(a1,16)",
                "5687E0(lo2,hi2,a2)"
            ]
        );
    }

    #[test]
    fn r625hx_4a69f0_closes_when_active() {
        assert_eq!(R625HX_4A69F0_74147C_DUMP, [0; 7]);
        assert_eq!(R625HX_4A69F0_7C4CE4_DUMP, [0; 7]);
        assert_eq!(R625HX_4A69F0_7C3C10_DUMP, [0; 7]);
        assert_eq!(R625HX_4A69F0_SECOND_ARG, 0x33);
        assert_eq!(R625HX_4A69F0_CALL_FIRST, 0x0052_6160);
        assert_eq!(R625HX_4A69F0_CALL_SECOND, 0x0052_6230);

        fn model(
            active: &mut u32,
            g_7c3c10: u32,
            g_7c4ce4: u32,
            log: &mut Vec<String>,
            second_arg: u32,
        ) -> i32 {
            if *active != 0 {
                *active = 0;
                log.push(format!("526160({g_7c3c10:#x},{g_7c4ce4:#x})"));
                log.push(format!(
                    "526230(eax=0,edx={second_arg:#x},ebx={g_7c3c10:#x})"
                ));
            }
            0
        }

        // All seven dumps have the active flag 0: early return 0, no calls.
        for d in 0..7 {
            let mut active = R625HX_4A69F0_74147C_DUMP[d];
            let mut log = Vec::new();
            assert_eq!(
                model(
                    &mut active,
                    R625HX_4A69F0_7C3C10_DUMP[d],
                    R625HX_4A69F0_7C4CE4_DUMP[d],
                    &mut log,
                    R625HX_4A69F0_SECOND_ARG
                ),
                0
            );
            assert_eq!(active, 0);
            assert!(log.is_empty());
        }

        let mut active = 1u32;
        let mut log = Vec::new();
        assert_eq!(
            model(&mut active, 0, 0, &mut log, R625HX_4A69F0_SECOND_ARG),
            0
        );
        assert_eq!(active, 0);
        assert_eq!(
            log,
            vec![
                "526160(0x0,0x0)".to_string(),
                "526230(eax=0,edx=0x33,ebx=0x0)".to_string()
            ]
        );
        assert_eq!(R625HX_4A69F0_SECOND_ARG, 0x33);

        let mut active = 0xDEAD_BEEF;
        let mut log = Vec::new();
        assert_eq!(
            model(
                &mut active,
                0x005C_1234,
                0x0066_7788,
                &mut log,
                R625HX_4A69F0_SECOND_ARG
            ),
            0
        );
        assert_eq!(active, 0);
        assert_eq!(log[0], "526160(0x5c1234,0x667788)");
        assert_eq!(log[1], "526230(eax=0,edx=0x33,ebx=0x5c1234)");
    }

    #[test]
    fn r625hx_4b0e40_sets_two_words_on_predicate() {
        assert_eq!(R625HX_4B0E40_PRED_CALL, 0x004B_0E10);
        assert_eq!(R625HX_4B0E40_FLAG_OFFSET, 0x0B);
        assert_eq!(R625HX_4B0E40_FLAG_MASK, 0x20);
        assert_eq!(R625HX_4B0E40_WORD12_OFFSET, 0x0C);
        assert_eq!(R625HX_4B0E40_WORD14_OFFSET, 0x0E);
        assert_eq!(R625HX_4B0E40_WORD12, 388);
        assert_eq!(R625HX_4B0E40_WORD14_HIGH, 416);
        assert_eq!(R625HX_4B0E40_WORD14_LOW, 45);
        assert_eq!(R625HX_4B0E40_WORD12, 0x184);
        assert_eq!(R625HX_4B0E40_WORD14_HIGH, 0x1A0);
        assert_eq!(R625HX_4B0E40_WORD14_LOW, 0x2D);

        fn model(a1: u32, pred: bool, flag_byte: u8, word12: &mut u16, word14: &mut u16) -> u32 {
            if pred {
                *word12 = R625HX_4B0E40_WORD12;
                *word14 = if flag_byte & R625HX_4B0E40_FLAG_MASK != 0 {
                    R625HX_4B0E40_WORD14_HIGH
                } else {
                    R625HX_4B0E40_WORD14_LOW
                };
            }
            a1
        }

        let (mut w12, mut w14) = (0x1111u16, 0x2222u16);
        assert_eq!(
            model(0xABCD_0001, false, 0x20, &mut w12, &mut w14),
            0xABCD_0001
        );
        assert_eq!((w12, w14), (0x1111, 0x2222));

        let (mut w12, mut w14) = (0, 0);
        assert_eq!(model(7, true, 0x00, &mut w12, &mut w14), 7);
        assert_eq!((w12, w14), (388, 45));
        let (mut w12, mut w14) = (0, 0);
        assert_eq!(model(8, true, 0x20, &mut w12, &mut w14), 8);
        assert_eq!((w12, w14), (388, 416));
        let (mut w12, mut w14) = (0, 0);
        assert_eq!(model(9, true, 0xEF, &mut w12, &mut w14), 9);
        assert_eq!((w12, w14), (388, 416));
        let (mut w12, mut w14) = (0, 0);
        assert_eq!(model(10, true, 0x80, &mut w12, &mut w14), 10);
        assert_eq!((w12, w14), (388, 45));
    }

    #[test]
    fn r625hx_571b30_initialises_and_releases_resource() {
        assert_eq!(R625HX_571B30_SLOT_OFFSET, 0x1C);
        assert_eq!(R625HX_571B30_STATE_OFFSET, 0x08);
        assert_eq!(R625HX_571B30_FIRST_OFFSET, 0x0C);
        assert_eq!(R625HX_571B30_CALLBACK_OFFSET, 0x2C);
        assert_eq!(R625HX_571B30_RELEASE_CALL, 0x0054_5B30);

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        struct Resource {
            state: u32,
            first: u8,
            payload: u32,
        }
        fn model(slot: &mut Option<Resource>, a2: u32, log: &mut Vec<&'static str>) -> i32 {
            let Some(resource) = slot.as_mut() else {
                return 0;
            };
            if resource.state == 0 {
                log.push("vtable+0x2c");
                resource.payload = 0xC0DE; // callback-provided content survives
                resource.first = 0xAA; // callback may set this; caller clears it
                resource.first = 0; // byte[w+0xC] = 0
                resource.state = 1; // dword[w+8] = 1
            }
            if a2 != 0 {
                log.push("545b30");
                *slot = None;
            }
            1
        }

        let mut none = None;
        let mut log = Vec::new();
        assert_eq!(model(&mut none, 0, &mut log), 0);
        assert!(log.is_empty());
        assert_eq!(model(&mut none, 1, &mut log), 0);
        assert!(log.is_empty());

        let mut slot = Some(Resource {
            state: 0,
            first: 5,
            payload: 9,
        });
        let mut log = Vec::new();
        assert_eq!(model(&mut slot, 0, &mut log), 1);
        assert_eq!(log, vec!["vtable+0x2c"]);
        assert_eq!(
            slot,
            Some(Resource {
                state: 1,
                first: 0,
                payload: 0xC0DE
            })
        );

        let mut slot = Some(Resource {
            state: 0,
            first: 5,
            payload: 9,
        });
        let mut log = Vec::new();
        assert_eq!(model(&mut slot, 1, &mut log), 1);
        assert_eq!(log, vec!["vtable+0x2c", "545b30"]);
        assert_eq!(slot, None);

        let mut slot = Some(Resource {
            state: 3,
            first: 7,
            payload: 9,
        });
        let mut log = Vec::new();
        assert_eq!(model(&mut slot, 0, &mut log), 1);
        assert!(log.is_empty());
        assert_eq!(
            slot,
            Some(Resource {
                state: 3,
                first: 7,
                payload: 9
            })
        );

        let mut slot = Some(Resource {
            state: 3,
            first: 7,
            payload: 9,
        });
        let mut log = Vec::new();
        assert_eq!(model(&mut slot, 1, &mut log), 1);
        assert_eq!(log, vec!["545b30"]);
        assert_eq!(slot, None);
    }
}
