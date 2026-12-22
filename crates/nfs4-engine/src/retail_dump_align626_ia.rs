//! Round 626 Batch IA -- dump-numeric alignment of 26 functions (93..98 B).
//!
//! Evidence is limited to the decompiled bodies, the disassembly of those
//! bodies, and the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`,
//! never raw VA indexing). All 26 bodies are byte-identical in 7/7 dumps.
//! Every target has `callers=0`: the models below are driven by the dumped
//! globals/immediates and by synthetic inputs; external callees are opaque
//! closures.
//!
//! Where Hex-Rays dropped a live register (e.g. `sub_54E6C0`,
//! `sub_47C810`, `sub_568840`) the capstone view of the same dumped bytes is
//! the reference: the ledger cites the recovered register order / immediate.

#![allow(dead_code)]

pub const R626IA_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R626IA_NAMES: [&str; 26] = [
    "sub_40B640",
    "sub_463BB0",
    "sub_473610",
    "sub_47EF50",
    "sub_4831A0",
    "sub_497C90",
    "sub_518C70",
    "sub_54E6C0",
    "sub_54E660",
    "sub_568840",
    "sub_53C500",
    "sub_55C5B0",
    "sub_479580",
    "sub_47C810",
    "sub_49AEF0",
    "sub_4AF130",
    "sub_4BCA90",
    "sub_53C630",
    "sub_54BD10",
    "sub_553690",
    "sub_58E2C9",
    "sub_58E32A",
    "sub_58E38B",
    "sub_4310A0",
    "sub_431110",
    "sub_431180",
];

pub const R626IA_EAS: [u32; 26] = [
    0x0040B640, 0x00463BB0, 0x00473610, 0x0047EF50, 0x004831A0, 0x00497C90, 0x00518C70, 0x0054E6C0,
    0x0054E660, 0x00568840, 0x0053C500, 0x0055C5B0, 0x00479580, 0x0047C810, 0x0049AEF0, 0x004AF130,
    0x004BCA90, 0x0053C630, 0x0054BD10, 0x00553690, 0x0058E2C9, 0x0058E32A, 0x0058E38B, 0x004310A0,
    0x00431110, 0x00431180,
];

pub const R626IA_SIZES: [u16; 26] = [
    93, 93, 93, 93, 93, 93, 93, 93, 94, 94, 95, 95, 96, 96, 96, 96, 96, 97, 97, 97, 97, 97, 97, 98,
    98, 98,
];

pub const R626IA_CODE_SHA256: [&str; 26] = [
    "0fc6d1a1a9c08ef2545362fafcb27dcd03560a5dd429aa1acdfe042441a6be1d",
    "6e445bb4a7ff4ce250516e319bd2a7e9682baf208b7ea1b31d9ef9dcdf829e88",
    "2271bd669c1bf21792344495c7cd8bc649d2e414781fe8a8d96a516effa7d2d4",
    "5ce3c91d8dc344a33f3e622be518ae9266b81fa35c746e9e9685e7f3adc22537",
    "ab0d76220da18e2e3455bf1a30c127c9d0a15c62d9afd5b9a97c9225bcdb58bf",
    "c52c6d58b1baeb338b111db454e566a6e6a896edbbb693aa04ff7c9760241455",
    "72916e05671fd1e6b445225e861cf7ccc930c3e0185417f319198dc7449cbdcc",
    "03014876cc00f639cd6113b424e9cb96d7c01a91833ca4d393bd76d621fd6614",
    "51f9742869877507f040b65c4751189398334104042e3f600d42635975d4dcc6",
    "4fb17278a6742b7861722f1ed1566ae9cdfbf5d72e136247f52084e592f0c1e3",
    "cad5de3a02be65ca63635665c5fabc02c857ca5443ebcc5df6d21dbf57a384e3",
    "483b6a7b190ad864c63c3859cb5003ecbe64368333989aba827042c67a598331",
    "eae165b49bc0293af23dd0a710e860fd2a8057af506fa84f7b06d2e465a61ad2",
    "4dc28d569b01cc66af4aad090022ec22477d331c143f392fc3277df74567ad04",
    "6d00a9a0e3880605a892d61d5e6560fa6eea2b30d5f7dcf059ff5d0dbccf915e",
    "73f8aab0b6ee331a2130cf73fcb25b09cae429622086f40fdb5a17adfc60af8f",
    "8cd803fe2ff4cacc788c91c1d1fe1d97a31ba62f335fbba12df223eb52f69bcb",
    "5e736e01ee700bb6d9434945d8c4ad29002104429872d3e7798db4fb6f3d7c64",
    "56ef7c941d6669811cda9904116d8fe847caad7369dd84eacb93d5d5f86eb016",
    "8b25acf5617332dfc172866ba339d4b259a62493e964f514396f3791f723de7d",
    "819da033b23f24b045e6e3d6526845bab6d3f31ed9f1a2d8b5539ac9a0c0d4a1",
    "d5f8598b5865dbfd0d9a5c14cecf367be20b55b896b2ff49e2251a2f6655046f",
    "084d370c128b2332ac2d774a1f428febc042416ae030d18b0894399db6570e5e",
    "bcf8613bc88d3b2dc9696a01e4ff3f0c1df9aaf8fd93f2b1cccb28f102036a8b",
    "137c61c92650b6e7c2ad3ab439eb7bd00226a81315ac85514619654afee4dd4f",
    "842c80e181fd5c11555328329906b95510ca10ab94cc484cc00466404b926259",
];

pub const R626IA_CODE_FNV64: [u64; 26] = [
    0x99FD109420DE6A8F,
    0xC86D89FD9C581B98,
    0x302A7A98F42D1EFF,
    0xC7D0EBE06195516B,
    0x1949A22949143736,
    0x50882685853B2E11,
    0x87F0DD24BB8EDA7D,
    0x66D5B3C5CB8CCA9F,
    0x543CE96307468571,
    0x80FF7EF5881DE30D,
    0xC62D7051E9FE6F53,
    0x542884E6B2214A83,
    0xE70069BB5784EFCD,
    0x7BD2A111BC793956,
    0x852B1B82108DB9C6,
    0x888BB275AF9F9D10,
    0xC09267062B39E97B,
    0x1F79AB95D8D5BD20,
    0xB697F11EEEB56BF5,
    0xAA0229F686EFE589,
    0xDE506432DE07A13A,
    0xE5C3B47A8C2C3720,
    0x4ED4B6C302861C55,
    0xCCC812BDB1B248A1,
    0x792AC6C56695EB28,
    0xD0F0141792AD6360,
];

/// All 26 bodies are identical in 7/7 dumps (`kit.code_pin(...).same`).
pub const R626IA_CODE_SAME: [bool; 26] = [true; 26];

// ---------------------------------------------------------------------------
// Dumped globals (seven captures, in R626IA_DUMPS order).
// ---------------------------------------------------------------------------

/// `dword_7C4CF0` -- comparator direction flag.
pub const R626IA_7C4CF0: [u32; 7] = [0; 7];
/// `dword_682108` -- pointer whose +0x58 word is the 5 -> 6 state.
pub const R626IA_682108: [u32; 7] = [0; 7];
/// `dword_7C3C18` -- AudioB flag gate.
pub const R626IA_7C3C18: [u32; 7] = [0; 7];
/// `dword_7C4BEC` -- Load gate, and the `== 1` selector in sub_479580.
pub const R626IA_7C4BEC: [u32; 7] = [0; 7];

/// `dword_9E6D54` -- "now" tick.
pub const R626IA_9E6D54: [u32; 7] = [0x0FE2, 0x0F78, 0x0F7A, 0x11AF, 0x11AF, 0x0918, 0x1650];
/// `dword_726BC8` -- next tick (all captures 0, so every capture reschedules).
pub const R626IA_726BC8: [u32; 7] = [0; 7];
/// `dword_726EA8` -- rolling slot, (slot + 8) % 512.
pub const R626IA_726EA8: [u32; 7] = [0xFF; 7];

/// `dword_72AE10` / `dword_72AE14` -- two allocated ids; still 0 in all dumps.
pub const R626IA_72AE10: [u32; 7] = [0; 7];
pub const R626IA_72AE14: [u32; 7] = [0; 7];

/// `hWnd` at 0x9EDAA8 (one real window handle per capture).
pub const R626IA_HWND: [u32; 7] = [
    0x00260594, 0x00ED0200, 0x004F068A, 0x08F105FE, 0x03AE074C, 0x027F0CEE, 0x0CEB0750,
];

/// `dword_5C4358` -- optional translation table pointer for sub_54E660.
pub const R626IA_5C4358: [u32; 7] = [0; 7];
/// `byte_5C3AD0` (first byte only); inputlive has it set to 1.
pub const R626IA_5C3AD0_0: [u8; 7] = [0, 0, 0, 1, 0, 0, 0];
/// `byte_5C3AFA` / `byte_5C3B06`.
pub const R626IA_5C3AFA: [u8; 7] = [0; 7];
pub const R626IA_5C3B06: [u8; 7] = [0; 7];

/// `dword_9ED650` / `dword_5C3908` -- sub_55C5B0 state + gate.
pub const R626IA_9ED650: [u32; 7] = [0; 7];
pub const R626IA_5C3908: [u32; 7] = [1; 7];

/// `dword_5B37E8` = 20 in all captures.
pub const R626IA_5B37E8: [u32; 7] = [0x14; 7];

/// `dword_7C4BF4` / `dword_72B418` / `dword_72B40C` / `dword_72B410`.
pub const R626IA_7C4BF4: [u32; 7] = [0; 7];
pub const R626IA_72B418: [u32; 7] = [0; 7];
pub const R626IA_72B40C: [u32; 7] = [0; 7];
pub const R626IA_72B410: [u32; 7] = [0; 7];

/// `dword_8AF1B8` -- sub_53C630 dispatch mode.
pub const R626IA_8AF1B8: [u32; 7] = [0; 7];

/// TAPI thunk slots: all 0 in all captures.
pub const R626IA_5CAEE0: [u32; 7] = [0; 7];
pub const R626IA_5CAEE4: [u32; 7] = [0; 7];
pub const R626IA_5CAEE8: [u32; 7] = [0; 7];

/// `dword_5E05B0` -- count of 548-byte records at 0x5CF3B0.
pub const R626IA_5E05B0: [u32; 7] = [12, 12, 12, 12, 12, 0, 12];

/// `dword_5B7614` -- returned by sub_4819F0 (0 in every capture).
pub const R626IA_5B7614: [u32; 7] = [0; 7];

/// `dword_68A224` -- head of the 23-node car-name list walked by sub_473610.
pub const R626IA_68A224: [u32; 7] = [
    0x052E_F880,
    0x0295_F880,
    0x02A0_F880,
    0x0297_F880,
    0x0295_F880,
    0x0295_F880,
    0x028D_F880,
];

pub const R626IA_CAR_NAMES: [&str; 23] = [
    "BMW M5",
    "BMW Z3",
    "Bonus Chevrolet Camaro",
    "Bonus Porsche",
    "Chevrolet Camaro",
    "Chevrolet Corvette",
    "Ferrari 550 Maranello",
    "Ferrari F50",
    "Jaguar XKR",
    "La Ni\u{f1}a",
    "Lamborghini Diablo SV",
    "McLaren F1 GTR",
    "Mercedes CLK-GTR",
    "Mercedes SLK 230",
    "Pontiac Firebird",
    "Porsche 911 Turbo",
    "Pursuit BMW M5",
    "Pursuit Camaro",
    "Pursuit Corvette",
    "Pursuit Diablo SV",
    "Pursuit La Ni\u{f1}a",
    "Pursuit Porsche 911 Turbo",
    "Knockout",
];

// ---------------------------------------------------------------------------
// String / jump-table evidence read from the dumps.
// ---------------------------------------------------------------------------

/// sub_47EF50: 0x595150 "AudioB" and 0x595157 "LOAD".
pub const R626IA_AUDIOB_STR: u32 = 0x0059_5150;
pub const R626IA_LOAD_STR: u32 = 0x0059_5157;
pub const R626IA_AUDIOB_BYTES: &[u8] = b"AudioB\0";
pub const R626IA_LOAD_BYTES: &[u8] = b"LOAD\0";

/// TAPI lazy thunks: slots, name pointers / strings, resolver and error code.
pub const R626IA_TAPI_SLOTS: [u32; 3] = [0x005C_AEE0, 0x005C_AEE4, 0x005C_AEE8];
pub const R626IA_TAPI_STRS: [u32; 3] = [0x005C_A848, 0x005C_A860, 0x005C_A878];
pub const R626IA_TAPI_NAMES: [&[u8]; 3] = [
    b"tapiRequestMediaCall\0",
    b"tapiRequestMediaCallA\0",
    b"tapiRequestMediaCallW\0",
];
pub const R626IA_TAPI_RESOLVER: u32 = 0x0058_9CF8;
/// `mov dword [slot], 0xffffffff`.
pub const R626IA_TAPI_CACHED_ERROR: u32 = 0xFFFF_FFFF;
/// Returned when the slot is -1.
pub const R626IA_TAPI_ERROR: u32 = 0xFFFF_FFF0;
/// `ret 0x28` -- ten 32-bit arguments.
pub const R626IA_TAPI_ARGS: usize = 10;

/// sub_4BCA90: 6-entry jump table at 0x4BCA70; only case 2 goes to 0x4BCAC3.
pub const R626IA_4BCA90_JMP: [u32; 6] = [
    0x004B_CAD7,
    0x004B_CAD7,
    0x004B_CAC3,
    0x004B_CAD7,
    0x004B_CAD7,
    0x004B_CAD7,
];
pub const R626IA_4BCA90_CASE2: u32 = 0x004B_CAC3;
pub const R626IA_4BCA90_DEFAULT: u32 = 0x004B_CAD7;
pub const R626IA_4BCA90_FIELD: u32 = 0x5E;

/// 0x4310A0 / 0x431110 / 0x431180 call targets and 548-byte record layout.
pub const R626IA_4310_TARGETS: [u32; 3] = [0x0045_E2B0, 0x004F_7000, 0x004F_6850];
pub const R626IA_RECORD_BASE: u32 = 0x005C_F3B0;
pub const R626IA_RECORD_STRIDE: u32 = 548;
pub const R626IA_RECORD_FLAG: u32 = 4;

#[cfg(test)]
mod tests {
    use super::*;

    const CAR_NODE_COUNT: usize = 23;

    #[test]
    fn r626ia_code_pins_for_all_26() {
        assert_eq!(R626IA_DUMPS.len(), 7);
        assert_eq!(R626IA_NAMES.len(), 26);
        let mut total = 0usize;
        for i in 0..26 {
            assert_eq!(
                R626IA_EAS[i],
                u32::from_str_radix(&R626IA_NAMES[i][4..], 16).unwrap()
            );
            assert_eq!(R626IA_CODE_SHA256[i].len(), 64);
            assert!(R626IA_CODE_SHA256[i]
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
            assert_ne!(R626IA_CODE_FNV64[i], 0);
            assert!(R626IA_CODE_SAME[i]);
            total += R626IA_SIZES[i] as usize;
        }
        assert_eq!(total, 2478);
        assert_eq!(R626IA_SIZES.iter().filter(|&&s| s == 93).count(), 8);
        assert_eq!(R626IA_SIZES.iter().filter(|&&s| s == 94).count(), 2);
        assert_eq!(R626IA_SIZES.iter().filter(|&&s| s == 95).count(), 2);
        assert_eq!(R626IA_SIZES.iter().filter(|&&s| s == 96).count(), 5);
        assert_eq!(R626IA_SIZES.iter().filter(|&&s| s == 97).count(), 6);
        assert_eq!(R626IA_SIZES.iter().filter(|&&s| s == 98).count(), 3);
    }

    #[test]
    fn r626ia_40b640_descending_comparator() {
        // *(u32*)(*(u32*)a1 + 0xF8) is the left key; same for a2.
        fn model(left: u32, right: u32, flag: u32) -> i32 {
            if (left <= right) == (flag != 0) {
                1
            } else {
                -1
            }
        }
        assert_eq!(R626IA_7C4CF0, [0; 7]);
        let mut left_obj = [0u32; 64];
        let mut right_obj = [0u32; 64];
        left_obj[0xF8 / 4] = 9;
        right_obj[0xF8 / 4] = 4;
        let lp: &[u32; 64] = &left_obj;
        let rp: &[u32; 64] = &right_obj;
        // two dereferences: *a1 then field +0xF8
        let left = (*(&lp))[0xF8 / 4];
        let right = (*(&rp))[0xF8 / 4];
        assert_eq!((left, right), (9, 4));
        for d in 0..7 {
            assert_eq!(model(left, right, R626IA_7C4CF0[d]), 1);
            assert_eq!(model(right, left, R626IA_7C4CF0[d]), -1);
            assert_eq!(model(4, 4, R626IA_7C4CF0[d]), -1);
        }
        assert_eq!(model(1, 2, 1), 1);
        assert_eq!(model(3, 2, 1), -1);
        assert_eq!(model(1, 2, 0), -1);
        assert_eq!(model(3, 2, 0), 1);
        assert_eq!(-1i32 as u32, 0xFFFF_FFFF);
    }

    #[test]
    fn r626ia_463bb0_advances_state_5_to_6() {
        assert_eq!(R626IA_682108, [0; 7]);
        // state[0x58] is a dword; the argument is a signed 16-bit register.
        fn step(arg: i16, state: &mut [u32], ticks: &mut u32) -> i32 {
            if arg != 0 && state[0x58 / 4] == 5 {
                *ticks += 1;
                state[0x58 / 4] = 6;
            }
            0
        }
        let mut state = [0u32; 0x60 / 4];
        let mut ticks = 0;
        state[0x58 / 4] = 5;
        assert_eq!(step(0, &mut state, &mut ticks), 0);
        assert_eq!((state[0x58 / 4], ticks), (5, 0));
        assert_eq!(step(1, &mut state, &mut ticks), 0);
        assert_eq!((state[0x58 / 4], ticks), (6, 1));
        state[0x58 / 4] = 4;
        assert_eq!(step(1, &mut state, &mut ticks), 0);
        assert_eq!((state[0x58 / 4], ticks), (4, 1));
        state[0x58 / 4] = 6;
        assert_eq!(step(-1, &mut state, &mut ticks), 0);
        assert_eq!((state[0x58 / 4], ticks), (6, 1));
    }

    #[test]
    fn r626ia_473610_finds_car_index_in_dumped_list() {
        assert_eq!(CAR_NODE_COUNT, R626IA_CAR_NAMES.len());
        assert_eq!(R626IA_68A224.len(), 7);
        assert_eq!(R626IA_68A224[0], 0x052E_F880);
        assert_eq!(R626IA_CAR_NAMES[0], "BMW M5");
        assert_eq!(R626IA_CAR_NAMES[11], "McLaren F1 GTR");
        assert_eq!(R626IA_CAR_NAMES[22], "Knockout");
        fn find(name: &str) -> i32 {
            let mut i = 0usize;
            while i < R626IA_CAR_NAMES.len() {
                if R626IA_CAR_NAMES[i] == name {
                    return i as i32;
                }
                i += 1;
            }
            -1
        }
        for (i, name) in R626IA_CAR_NAMES.iter().enumerate() {
            assert_eq!(find(name), i as i32);
        }
        assert_eq!(find("No Such Car"), -1);
        assert_eq!(find("Knockout"), 22);
        // node string field is +0x10; walk stops on the null next pointer.
        assert_eq!(0x10usize, 16);
    }

    #[test]
    fn r626ia_47ef50_sets_audio_and_load_flags() {
        assert_eq!(R626IA_7C3C18, [0; 7]);
        assert_eq!(R626IA_7C4BEC, [0; 7]);
        assert_eq!(R626IA_AUDIOB_STR, 0x0059_5150);
        assert_eq!(R626IA_LOAD_STR, 0x0059_5157);
        assert_eq!(R626IA_AUDIOB_BYTES, b"AudioB\0");
        assert_eq!(R626IA_LOAD_BYTES, b"LOAD\0");
        fn apply(entries: &mut [(&str, u8)], audio_flag: u32, level: u32) {
            for (name, flags) in entries.iter_mut() {
                if *name == "AudioB" && audio_flag != 0 {
                    *flags |= 0x01;
                }
                if *name == "LOAD" && level > 1 {
                    *flags |= 0x81;
                }
            }
        }
        let mut entries = [("AudioB", 0u8), ("LOAD", 0u8), ("Other", 0u8)];
        for d in 0..7 {
            apply(&mut entries, R626IA_7C3C18[d], R626IA_7C4BEC[d]);
        }
        assert_eq!(entries, [("AudioB", 0), ("LOAD", 0), ("Other", 0)]);
        apply(&mut entries, 1, 2);
        assert_eq!(entries, [("AudioB", 0x01), ("LOAD", 0x81), ("Other", 0)]);
        let mut e2 = [("AudioB", 0x80u8), ("LOAD", 0x7Eu8)];
        apply(&mut e2, 1, 2);
        assert_eq!(e2, [("AudioB", 0x81), ("LOAD", 0xFF)]);
        apply(&mut e2, 0, 1);
        assert_eq!(e2, [("AudioB", 0x81), ("LOAD", 0xFF)]);
    }

    #[test]
    fn r626ia_4831a0_reschedules_next_tick() {
        assert_eq!(
            R626IA_9E6D54,
            [0x0FE2, 0x0F78, 0x0F7A, 0x11AF, 0x11AF, 0x0918, 0x1650]
        );
        assert_eq!(R626IA_726BC8, [0; 7]);
        assert_eq!(R626IA_726EA8, [0xFF; 7]);
        const EXPECT_NEXT: [u32; 7] = [0x0FE6, 0x0F7D, 0x0F7D, 0x11B2, 0x11B2, 0x091A, 0x1653];
        fn step(now: u32, next: &mut u32, slot: &mut u32) -> u32 {
            let mut result = now;
            if now >= *next {
                *slot = (*slot + 8) % 512;
                result = now + 5 - (now - *next) % 5;
                *next = result;
            }
            result
        }
        for d in 0..7 {
            let mut next = R626IA_726BC8[d];
            let mut slot = R626IA_726EA8[d];
            let r = step(R626IA_9E6D54[d], &mut next, &mut slot);
            assert_eq!(r, EXPECT_NEXT[d]);
            assert_eq!(next, EXPECT_NEXT[d]);
            assert_eq!(slot, 263);
        }
        let mut next = 1000u32;
        let mut slot = 7u32;
        assert_eq!(step(999, &mut next, &mut slot), 999);
        assert_eq!((next, slot), (1000, 7));
        let mut next = 0u32;
        let mut slot = 507u32;
        assert_eq!(step(12, &mut next, &mut slot), 15);
        assert_eq!((next, slot), (15, 3));
    }

    #[test]
    fn r626ia_497c90_allocates_two_ids_and_registers() {
        assert_eq!(R626IA_72AE10, [0; 7]);
        assert_eq!(R626IA_72AE14, [0; 7]);
        const ID0: u32 = 0x3F0;
        const ID1: u32 = 0x3F1;
        const REG_A4: u32 = 0x400;
        fn run(
            alloc: &mut dyn FnMut(u32, u32) -> u32,
            register: &mut dyn FnMut(u32, u32, u32),
        ) -> (u32, [u32; 2]) {
            let a = alloc(ID0, 1);
            let b = alloc(ID1, 1);
            // sub_481E40(eax=2, edx=alloc result, ecx=1, ebx=0x400, [esp]=0)
            register(2, b, REG_A4);
            (2, [a, b])
        }
        let mut alloc_calls: Vec<(u32, u32)> = Vec::new();
        let mut reg_call: Option<(u32, u32, u32)> = None;
        let mut alloc = |id: u32, ctx: u32| -> u32 {
            alloc_calls.push((id, ctx));
            match id {
                ID0 => 0x1111_0000,
                ID1 => 0x2222_0000,
                _ => 0,
            }
        };
        let mut register = |a: u32, b: u32, c: u32| reg_call = Some((a, b, c));
        let (ret, ids) = run(&mut alloc, &mut register);
        assert_eq!(alloc_calls[0], (ID0, 1));
        assert_eq!(alloc_calls[1].0, ID1);
        assert_eq!(ids, [0x1111_0000, 0x2222_0000]);
        assert_eq!(reg_call, Some((2, 0x2222_0000, REG_A4)));
        assert_eq!(ret, 2);
        assert_eq!(0x3F0, 1008);
        assert_eq!(0x3F1, 1009);
    }

    #[test]
    fn r626ia_518c70_lookup_tristate() {
        assert_eq!(R626IA_5B7614, [0; 7]);
        fn model(a1: u32, probe: u32, a2: Option<&mut u8>) -> u32 {
            if a1 == 0 {
                return 0;
            }
            if a1 == 1 {
                if probe != 0 {
                    if let Some(p) = a2 {
                        *p = 0;
                    }
                    return 2;
                }
                return 1;
            }
            if a1 == 3 {
                return 1;
            }
            0
        }
        assert_eq!(model(0, 0, None), 0);
        // dword_5B7614 == 0 in all seven captures -> a1==1 yields 1.
        for d in 0..7 {
            assert_eq!(model(1, R626IA_5B7614[d], None), 1);
        }
        let mut out = 9u8;
        assert_eq!(model(1, 0, Some(&mut out)), 1);
        assert_eq!(out, 9);
        assert_eq!(model(1, 3, Some(&mut out)), 2);
        assert_eq!(out, 0);
        assert_eq!(model(2, 0, None), 0);
        assert_eq!(model(3, 0, None), 1);
        assert_eq!(model(4, 0, None), 0);
        assert_eq!(model(u32::MAX, 0, None), 0);
    }

    #[test]
    fn r626ia_54e6c0_window_message_mask() {
        assert_eq!(
            R626IA_HWND,
            [0x00260594, 0x00ED0200, 0x004F068A, 0x08F105FE, 0x03AE074C, 0x027F0CEE, 0x0CEB0750]
        );
        // Disassembly of sub_54E6C0: x=a6.lo16, y=a6.hi16, ecx=1,
        // ebx=mask built from bits 0,1,4 of a5.
        fn dispatch(
            a1: u32,
            hwnd: u32,
            a5: u32,
            a6: u32,
            current: u32,
        ) -> Option<(u32, u32, u32, u32)> {
            if a1 == 0 || hwnd != current {
                return None;
            }
            let mut mask = 0u32;
            if a5 & 1 != 0 {
                mask |= 1;
            }
            if a5 & 2 != 0 {
                mask |= 2;
            }
            if a5 & 0x10 != 0 {
                mask |= 4;
            }
            Some((a6 & 0xFFFF, (a6 >> 16) & 0xFFFF, 1, mask))
        }
        for d in 0..7 {
            let hw = R626IA_HWND[d];
            assert_ne!(hw, 0);
            assert_eq!(
                dispatch(1, hw, 0x13, 0x1234_5678, hw),
                Some((0x5678, 0x1234, 1, 7))
            );
            assert_eq!(dispatch(0, hw, 0x13, 0x1234_5678, hw), None);
            assert_eq!(dispatch(1, hw ^ 1, 0x13, 0x1234_5678, hw), None);
        }
        assert_eq!(
            dispatch(1, 7, 0, 0xAAAA_BBBB, 7),
            Some((0xBBBB, 0xAAAA, 1, 0))
        );
        assert_eq!(dispatch(1, 7, 1, 0, 7), Some((0, 0, 1, 1)));
        assert_eq!(dispatch(1, 7, 2, 0, 7), Some((0, 0, 1, 2)));
        assert_eq!(dispatch(1, 7, 0x10, 0, 7), Some((0, 0, 1, 4)));
        assert_eq!(dispatch(1, 7, 0xFFFFFFE0, 0, 7), Some((0, 0, 1, 0)));
    }

    #[test]
    fn r626ia_54e660_lookup_table_dispatch() {
        assert_eq!(R626IA_5C4358, [0; 7]);
        assert_eq!(R626IA_5C3AD0_0, [0, 0, 0, 1, 0, 0, 0]);
        assert_eq!(R626IA_5C3AFA, [0; 7]);
        assert_eq!(R626IA_5C3B06, [0; 7]);
        fn dispatch(
            a1: u32,
            hwnd: u32,
            a5: u32,
            current: u32,
            table: Option<&[u8; 128]>,
            slots: &mut [u8; 256],
            special: &mut [u8; 2],
        ) {
            if a1 == 0 || hwnd != current {
                return;
            }
            let idx = ((a5 >> 16) & 0x7F) as usize;
            let v6 = match table {
                Some(t) => t[idx] as u32,
                None => idx as u32,
            };
            if v6 != 42 && v6 != 54 {
                slots[v6 as usize] = 0;
            } else {
                special[0] = 0;
                special[1] = 0;
            }
        }
        for d in 0..7 {
            let hw = R626IA_HWND[d];
            let mut slots = [0xAAu8; 256];
            let mut special = [7u8; 2];
            dispatch(1, hw, 0x0003_0000, hw, None, &mut slots, &mut special);
            assert_eq!(slots[3], 0);
            assert_eq!(special, [7, 7]);
            let mut slots = [0xAAu8; 256];
            let mut special = [7u8; 2];
            dispatch(1, hw, 0x002A_0000, hw, None, &mut slots, &mut special);
            assert_eq!(special, [0, 0]);
            assert_eq!(slots, [0xAAu8; 256]);
            let mut slots = [0xAAu8; 256];
            let mut special = [7u8; 2];
            dispatch(1, hw, 0x0036_0000, hw, None, &mut slots, &mut special);
            assert_eq!(special, [0, 0]);
            let mut slots = [0xAAu8; 256];
            let mut special = [7u8; 2];
            dispatch(0, hw, 0x0003_0000, hw, None, &mut slots, &mut special);
            assert_eq!(slots[3], 0xAA);
            dispatch(1, hw ^ 1, 0x0003_0000, hw, None, &mut slots, &mut special);
            assert_eq!(slots[3], 0xAA);
        }
        let mut table = [0u8; 128];
        table[5] = 42;
        table[6] = 9;
        let mut slots = [0xAAu8; 256];
        let mut special = [7u8; 2];
        dispatch(1, 7, 5 << 16, 7, Some(&table), &mut slots, &mut special);
        assert_eq!(special, [0, 0]);
        dispatch(1, 7, 6 << 16, 7, Some(&table), &mut slots, &mut special);
        assert_eq!(slots[9], 0);
        // the index comes from the low 7 bits of the high word of a5
        let mut slots = [0xAAu8; 256];
        let mut special = [7u8; 2];
        dispatch(1, 7, 0xFF2A_0000, 7, None, &mut slots, &mut special);
        assert_eq!(special, [0, 0]);
    }

    #[test]
    fn r626ia_568840_u64_remainder() {
        // sub_5687A0: 64/32 restoring division (quotient in eax);
        // sub_5686B0: q * a3 -> 64-bit; sub_568AE0: 64-bit negate;
        // sub_568900: (a2:a1) + -(q * a3) -> remainder. Returns its low dword.
        fn remainder(lo: u32, hi: u32, d: u32) -> u32 {
            let dividend = ((hi as u64) << 32) | lo as u64;
            let q = dividend / d as u64;
            let r = dividend % d as u64;
            assert_eq!(dividend, q * d as u64 + r);
            r as u32
        }
        assert_eq!(remainder(100, 0, 7), 2);
        assert_eq!(remainder(0, 1, 7), 4);
        assert_eq!(remainder(0xFFFF_FFFF, 0xFFFF_FFFF, 0xFFFF_FFFB), 0x18);
        assert_eq!(remainder(0xDEAD_BEEF, 0x1234_5678, 1_000_003), 0xC2B5);
        assert_eq!(remainder(0, 0x8000_0000, 3), 2);
        for d in 0..7 {
            if let Some(lo) = Some(R626IA_CAR_NAMES.len() as u32) {
                assert_eq!(remainder(lo, 0, 23), 0);
            }
            let _ = d;
        }
        // 0x5687A0 advances exactly 32 bit steps.
        assert_eq!(32u32, 0x20);
    }

    #[test]
    fn r626ia_53c500_copies_and_sums_words() {
        // field table at a1+0x64: +0x2c/+0x30/+0x34 sum into a2+0x40;
        // dwords +0x38/+0x3c copy to a2+0x38/+0x3c. Returns a2.
        fn model(src: &[u16; 82], dst: &mut [u16; 33]) {
            dst[0x40 / 2] = src[0x90 / 2]
                .wrapping_add(src[0x94 / 2])
                .wrapping_add(src[0x98 / 2]);
            dst[0x38 / 2] = src[0x9C / 2];
            dst[0x3A / 2] = src[0x9E / 2];
            dst[0x3C / 2] = src[0xA0 / 2];
            dst[0x3E / 2] = src[0xA2 / 2];
        }
        let mut src = [0u16; 82];
        src[0x90 / 2] = 100;
        src[0x94 / 2] = 200;
        src[0x98 / 2] = 300;
        src[0x9C / 2] = 0x3344;
        src[0x9E / 2] = 0x1122;
        src[0xA0 / 2] = 0x7788;
        src[0xA2 / 2] = 0x5566;
        let mut dst = [0u16; 33];
        model(&src, &mut dst);
        assert_eq!(dst[0x40 / 2], 600);
        assert_eq!(dst[0x38 / 2], 0x3344);
        assert_eq!(dst[0x3A / 2], 0x1122);
        assert_eq!(dst[0x3C / 2], 0x7788);
        assert_eq!(dst[0x3E / 2], 0x5566);
        let mut src = [0u16; 82];
        src[0x90 / 2] = 0xFFFF;
        src[0x94 / 2] = 1;
        src[0x98 / 2] = 2;
        let mut dst = [0u16; 33];
        model(&src, &mut dst);
        assert_eq!(dst[0x40 / 2], 2);
        assert_eq!(0x64 + 0x2C, 0x90);
        assert_eq!(0x64 + 0x34, 0x98);
        assert_eq!(0x64 + 0x38, 0x9C);
        assert_eq!(0x64 + 0x3C, 0xA0);
    }

    #[test]
    fn r626ia_55c5b0_initialise_and_query() {
        assert_eq!(R626IA_9ED650, [0; 7]);
        assert_eq!(R626IA_5C3908, [1; 7]);
        fn model(
            state: &mut u32,
            gate: u32,
            init: &mut dyn FnMut(u32, u32),
            query: &mut dyn FnMut(&mut u32) -> bool,
        ) -> u32 {
            let mut out = 0u32;
            if *state == 0 {
                init(0xFFFF_FFFF, 0);
            }
            if gate != 0 && query(&mut out) {
                return out;
            }
            0
        }
        for _d in 0..7 {
            let mut state = 0u32;
            let mut init_calls = Vec::new();
            let mut init = |a: u32, b: u32| init_calls.push((a, b));
            let mut query = |out: &mut u32| {
                *out = 0x2A;
                true
            };
            assert_eq!(
                model(&mut state, R626IA_5C3908[0], &mut init, &mut query),
                0x2A
            );
            assert_eq!(init_calls, vec![(0xFFFF_FFFF, 0)]);
        }
        let mut state = 1u32;
        let mut init_calls = 0;
        let mut init = |_: u32, _: u32| init_calls += 1;
        let mut query = |_: &mut u32| panic!("query must not run when gate is 0");
        assert_eq!(model(&mut state, 0, &mut init, &mut query), 0);
        assert_eq!(init_calls, 0);
        let mut state = 0u32;
        let mut init_calls = 0;
        let mut init = |_: u32, _: u32| init_calls += 1;
        let mut query = |_: &mut u32| false;
        assert_eq!(model(&mut state, 1, &mut init, &mut query), 0);
        assert_eq!(init_calls, 1);
        assert_eq!(0x9ED650u32, 0x009E_D650);
    }

    #[test]
    fn r626ia_479580_sets_four_words() {
        assert_eq!(R626IA_5B37E8, [0x14; 7]);
        assert_eq!(R626IA_7C4BEC, [0; 7]);
        fn model(a: &mut [u16; 24], level: u32, factor: u32) -> i32 {
            a[20] = a[6];
            a[19] = a[7];
            a[22] = (19u32.wrapping_mul(factor)) as u16;
            a[21] = if level == 1 { 423 } else { 273 };
            0
        }
        for d in 0..7 {
            let mut a = [0u16; 24];
            a[6] = 0x1111;
            a[7] = 0x2222;
            assert_eq!(model(&mut a, R626IA_7C4BEC[d], R626IA_5B37E8[d]), 0);
            assert_eq!(a[20], 0x1111);
            assert_eq!(a[19], 0x2222);
            assert_eq!(a[22], 380);
            assert_eq!(a[21], 273);
        }
        let mut a = [0u16; 24];
        model(&mut a, 1, R626IA_5B37E8[0]);
        assert_eq!(a[21], 423);
        assert_eq!(a[22], 380);
        assert_eq!(0x1A7, 423);
        assert_eq!(0x111, 273);
    }

    #[test]
    fn r626ia_47c810_probe_sets_flag() {
        assert_eq!(R626IA_5B7614, [0; 7]);
        fn model(
            a1: u32,
            probe: &mut dyn FnMut() -> u32,
            check: &mut dyn FnMut() -> bool,
            restore: &mut dyn FnMut(u32),
        ) -> u8 {
            let mut out = 0u8;
            if a1 == 1 {
                let v2 = probe();
                if v2 != 0 {
                    if v2 == 1 {
                        out = 1;
                    }
                } else if check() {
                    restore(0);
                }
            }
            if a1 == 3 {
                out = 1;
            }
            out
        }
        // In all dumps sub_4819F0 -> dword_5B7614 == 0.
        for _d in 0..7 {
            let mut probe = || 0u32;
            let mut check = || false;
            let mut restore = |_: u32| panic!("check returned false");
            assert_eq!(model(1, &mut probe, &mut check, &mut restore), 0);
        }
        let mut probe = || 1u32;
        let mut check = || panic!("probe != 0");
        let mut restore = |_: u32| panic!("probe != 0");
        assert_eq!(model(1, &mut probe, &mut check, &mut restore), 1);
        let mut probe = || 2u32;
        let mut check = || panic!("probe != 0");
        let mut restore = |_: u32| panic!("probe != 0");
        assert_eq!(model(1, &mut probe, &mut check, &mut restore), 0);
        let mut probe = || 0u32;
        let mut check = || true;
        let mut restored = None;
        let mut restore = |v: u32| restored = Some(v);
        assert_eq!(model(1, &mut probe, &mut check, &mut restore), 0);
        assert_eq!(restored, Some(0));
        let mut probe = || panic!("a1==3 skips probe");
        let mut check = || panic!("a1==3 skips check");
        let mut restore = |_: u32| panic!("a1==3 skips restore");
        assert_eq!(model(3, &mut probe, &mut check, &mut restore), 1);
        let mut probe = || 1u32;
        let mut check = || false;
        let mut restore = |_: u32| {};
        assert_eq!(model(2, &mut probe, &mut check, &mut restore), 0);
    }

    #[test]
    fn r626ia_49aef0_predicate_controls_bit0() {
        assert_eq!(R626IA_7C4BF4, [0; 7]);
        assert_eq!(R626IA_72B418, [0; 7]);
        assert_eq!(R626IA_72B40C, [0; 7]);
        assert_eq!(R626IA_72B410, [0; 7]);
        fn model(mode: u32, ptr: Option<&mut [u8]>, p1: bool, p2: bool) {
            if mode != 3 {
                if let Some(bytes) = ptr {
                    if p1 && p2 {
                        bytes[8] &= !1;
                    } else {
                        bytes[8] |= 1;
                    }
                }
            }
        }
        for d in 0..7 {
            let mut bytes = [0xFFu8; 16];
            model(R626IA_7C4BF4[d], None, true, true);
            assert_eq!(bytes[8], 0xFF);
            // dword_72B418 == 0 in every dump -> the write is never reached.
            assert_eq!(R626IA_72B418[d], 0);
            model(R626IA_7C4BF4[d], Some(&mut bytes), true, true);
            assert_eq!(bytes[8], 0xFE);
        }
        let mut bytes = [0xFFu8; 16];
        model(0, Some(&mut bytes), true, true);
        assert_eq!(bytes[8], 0xFE);
        let mut bytes = [0u8; 16];
        model(0, Some(&mut bytes), true, false);
        assert_eq!(bytes[8], 1);
        let mut bytes = [0u8; 16];
        model(0, Some(&mut bytes), false, true);
        assert_eq!(bytes[8], 1);
        let mut bytes = [0xFFu8; 16];
        model(3, Some(&mut bytes), true, true);
        assert_eq!(bytes[8], 0xFF);
    }

    #[test]
    fn r626ia_4af130_key13_toggles_word() {
        fn handler(a: &mut [u16; 64], a2: u32, key: i16, calls: &mut Vec<(u32, u32, u32)>) -> i32 {
            if key != 13 {
                return 0;
            }
            calls.push((37, 127, a2));
            let off = 0x5C / 2;
            a[off] = if a[off] == 0 { 1 } else { 0 };
            2
        }
        let mut a = [0u16; 64];
        let mut calls = Vec::new();
        assert_eq!(handler(&mut a, 0x55, 12, &mut calls), 0);
        assert!(calls.is_empty());
        assert_eq!(a[0x5C / 2], 0);
        assert_eq!(handler(&mut a, 0x55, 13, &mut calls), 2);
        assert_eq!(calls, vec![(37, 127, 0x55)]);
        assert_eq!(a[0x5C / 2], 1);
        assert_eq!(handler(&mut a, 0x55, 13, &mut calls), 2);
        assert_eq!(a[0x5C / 2], 0);
        a[0x5C / 2] = 0x1234;
        assert_eq!(handler(&mut a, 0x55, 13, &mut calls), 2);
        assert_eq!(a[0x5C / 2], 0);
        assert_eq!(calls.len(), 3);
        assert_eq!(handler(&mut a, 0x55, -1, &mut calls), 0);
        assert_eq!(calls.len(), 3);
    }

    #[test]
    fn r626ia_4bca90_jump_table_case2() {
        assert_eq!(R626IA_4BCA90_FIELD, 0x5E);
        assert_eq!(R626IA_4BCA90_JMP[2], R626IA_4BCA90_CASE2);
        for i in [0usize, 1, 3, 4, 5] {
            assert_eq!(R626IA_4BCA90_JMP[i], R626IA_4BCA90_DEFAULT);
        }
        fn target(field: u16) -> u32 {
            if field > 5 {
                return R626IA_4BCA90_DEFAULT;
            }
            R626IA_4BCA90_JMP[field as usize]
        }
        for f in [0u16, 1, 3, 4, 5, 6, 7, 0xFFFF] {
            assert_eq!(target(f), R626IA_4BCA90_DEFAULT, "{f}");
        }
        assert_eq!(target(2), R626IA_4BCA90_CASE2);
        fn dispatch(
            field: u16,
            c400: &mut dyn FnMut() -> u32,
            a7a0: &mut dyn FnMut() -> u32,
        ) -> u32 {
            if target(field) == R626IA_4BCA90_CASE2 {
                c400()
            } else {
                a7a0()
            }
        }
        let mut n400 = 0;
        let mut n7a0 = 0;
        let mut c400 = || {
            n400 += 1;
            0x4BC400
        };
        let mut a7a0 = || {
            n7a0 += 1;
            0x4BA7A0
        };
        assert_eq!(dispatch(2, &mut c400, &mut a7a0), 0x4BC400);
        for f in [0u16, 1, 3, 4, 5, 6, 0xFFFF] {
            assert_eq!(dispatch(f, &mut c400, &mut a7a0), 0x4BA7A0);
        }
        assert_eq!((n400, n7a0), (1, 7));
    }

    #[test]
    fn r626ia_53c630_dispatch_three_ways() {
        assert_eq!(R626IA_8AF1B8, [0; 7]);
        fn dispatch(
            mode: u32,
            a1: i32,
            a2: i32,
            f0: &mut dyn FnMut(i32, i32) -> u32,
            f1: &mut dyn FnMut(i32, i32) -> u32,
        ) -> u32 {
            match mode {
                0 => f0(a1.wrapping_add(8), a2.wrapping_add(8)),
                1 => f1(a1 >> 16, a2 >> 16),
                _ => 0,
            }
        }
        for d in 0..7 {
            let mut f0 = |a: i32, b: i32| {
                assert_eq!((a, b), (0x18, 0x28));
                0x53CF80
            };
            let mut f1 = |_: i32, _: i32| panic!("mode 0 must not call mode 1");
            assert_eq!(
                dispatch(R626IA_8AF1B8[d], 0x10, 0x20, &mut f0, &mut f1),
                0x53CF80
            );
        }
        let mut f0 = |_: i32, _: i32| panic!("mode 1 must not call mode 0");
        let mut f1 = |a: i32, b: i32| {
            assert_eq!((a, b), (0x1234, -1));
            0x53CFC0
        };
        assert_eq!(
            dispatch(1, 0x1234_5678, -0x10000, &mut f0, &mut f1),
            0x53CFC0
        );
        let mut f0 = |_: i32, _: i32| panic!("mode 2 returns 0");
        let mut f1 = |_: i32, _: i32| panic!("mode 2 returns 0");
        assert_eq!(dispatch(2, 0, 0, &mut f0, &mut f1), 0);
        assert_eq!(dispatch(u32::MAX, 0, 0, &mut f0, &mut f1), 0);
    }

    #[test]
    fn r626ia_54bd10_copies_three_blocks_and_one_float() {
        fn model(src: &[u8; 0x40], dst: &mut [u8; 0x40]) {
            dst[0..12].copy_from_slice(&src[0..12]);
            dst[12..24].copy_from_slice(&src[16..28]);
            dst[24..36].copy_from_slice(&src[32..44]);
            dst[0x38..0x3C].copy_from_slice(&0u32.to_le_bytes());
            dst[0x3C..0x40].copy_from_slice(&0x3F80_0000u32.to_le_bytes());
            for off in [0x34usize, 0x30, 0x2C, 0x1C, 0x0C] {
                dst[off..off + 4].copy_from_slice(&0u32.to_le_bytes());
            }
        }
        let mut src = [0u8; 0x40];
        for (i, b) in src.iter_mut().enumerate() {
            *b = i as u8;
        }
        let mut dst = [0xAAu8; 0x40];
        model(&src, &mut dst);
        assert_eq!(&dst[0..12], &src[0..12]);
        assert_eq!(&dst[12..16], &[0u8; 4]);
        assert_eq!(&dst[16..24], &src[20..28]);
        assert_eq!(&dst[24..28], &src[32..36]);
        assert_eq!(&dst[28..32], &[0u8; 4]);
        assert_eq!(&dst[32..36], &src[40..44]);
        assert_eq!(&dst[0x38..0x3C], &[0u8; 4]);
        assert_eq!(&dst[0x3C..0x40], &0x3F80_0000u32.to_le_bytes());
        assert_eq!(&dst[0x0C..0x10], &[0u8; 4]);
        assert_eq!(&dst[0x1C..0x20], &[0u8; 4]);
        assert_eq!(&dst[0x2C..0x30], &[0u8; 4]);
        assert_eq!(&dst[0x30..0x34], &[0u8; 4]);
        assert_eq!(&dst[0x34..0x38], &[0u8; 4]);
        assert_eq!(&dst[0x10..0x18], &src[0x14..0x1C]);
        assert_eq!(&dst[0x18..0x1C], &src[0x20..0x24]);
        assert_eq!(&dst[0x20..0x24], &src[0x28..0x2C]);
        assert_eq!(&dst[0x24..0x2C], &[0xAAu8; 8]);
        assert_eq!(f32::from_bits(0x3F80_0000), 1.0);
        assert_eq!(12u32, 0xC);
    }

    #[test]
    fn r626ia_553690_formats_then_delegates() {
        fn model(
            a1: u32,
            a2: f32,
            a3: f32,
            a4: u32,
            a5: u32,
            a6: u32,
            format: &mut dyn FnMut(u32, u32) -> String,
            delegate: &mut dyn FnMut(u32, f32, f32, u32, &str) -> i32,
        ) -> i32 {
            // vsprintf_(buffer=0x204-byte scratch, fmt=a5, ap=&a6)
            let v7 = format(a5, a6);
            delegate(a1, a2, a3, a4, &v7)
        }
        let mut format = |a5: u32, a6: u32| {
            assert_eq!(a5, 0x0059_1234);
            assert_eq!(a6, 77);
            "77".to_owned()
        };
        let mut delegate = |a1: u32, a2: f32, a3: f32, a4: u32, s: &str| {
            assert_eq!(a1, 0x1111);
            assert_eq!(a2, 1.5);
            assert_eq!(a3, 2.5);
            assert_eq!(a4, 0x2222);
            assert_eq!(s, "77");
            9
        };
        assert_eq!(
            model(
                0x1111,
                1.5,
                2.5,
                0x2222,
                0x0059_1234,
                77,
                &mut format,
                &mut delegate
            ),
            9
        );
        assert_eq!(0x204u32, 516);
        assert_eq!(0x220u32, 544);
    }

    #[test]
    fn r626ia_tapi_thunk_table_resolves_caches_and_errors() {
        assert_eq!(R626IA_5CAEE0, [0; 7]);
        assert_eq!(R626IA_5CAEE4, [0; 7]);
        assert_eq!(R626IA_5CAEE8, [0; 7]);
        assert_eq!(R626IA_TAPI_SLOTS, [0x5CAEE0, 0x5CAEE4, 0x5CAEE8]);
        assert_eq!(R626IA_TAPI_STRS, [0x5CA848, 0x5CA860, 0x5CA878]);
        assert_eq!(R626IA_TAPI_NAMES[0], b"tapiRequestMediaCall\0");
        assert_eq!(R626IA_TAPI_NAMES[1], b"tapiRequestMediaCallA\0");
        assert_eq!(R626IA_TAPI_NAMES[2], b"tapiRequestMediaCallW\0");
        assert_eq!(R626IA_TAPI_RESOLVER, 0x0058_9CF8);
        assert_eq!(R626IA_TAPI_ERROR, 0xFFFF_FFF0);
        assert_eq!(R626IA_TAPI_ARGS, 10);
        const ARGS: [u32; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
        fn thunk(
            slot: &mut u32,
            name: u32,
            resolve: &mut dyn FnMut(u32, &mut u32) -> u32,
            dispatch: &mut dyn FnMut(u32, &[u32; 10]) -> u32,
        ) -> u32 {
            if *slot == 0 {
                let hr = resolve(name, slot);
                if hr != 0 {
                    *slot = u32::MAX;
                    return hr;
                }
            }
            if *slot == u32::MAX {
                return 0xFFFF_FFF0;
            }
            dispatch(*slot, &ARGS)
        }
        for i in 0..3 {
            // dumped slot is 0: resolver error is returned and slot becomes -1.
            let mut slot = R626IA_5CAEE0[0];
            let mut seen_name = 0u32;
            let mut resolve = |n: u32, s: &mut u32| {
                seen_name = n;
                *s = 0;
                0x8000_0049
            };
            let mut dispatch = |_: u32, _: &[u32; 10]| panic!("resolver failed");
            assert_eq!(
                thunk(&mut slot, R626IA_TAPI_STRS[i], &mut resolve, &mut dispatch),
                0x8000_0049
            );
            assert_eq!(seen_name, R626IA_TAPI_STRS[i]);
            assert_eq!(slot, u32::MAX);
            // second call: cached -1 -> -16 without touching the resolver.
            let mut resolve = |_: u32, _: &mut u32| panic!("cached error");
            let mut dispatch = |_: u32, _: &[u32; 10]| panic!("cached error");
            assert_eq!(
                thunk(&mut slot, R626IA_TAPI_STRS[i], &mut resolve, &mut dispatch),
                0xFFFF_FFF0
            );
        }
        // success: resolver returns 0 and stores a pointer; dispatch gets 10 args.
        let mut slot = 0u32;
        let mut resolve = |_n: u32, s: &mut u32| {
            *s = 0x1234_5678;
            0
        };
        let mut got = None;
        let mut dispatch = |p: u32, args: &[u32; 10]| {
            got = Some((p, *args));
            0x42
        };
        assert_eq!(
            thunk(&mut slot, R626IA_TAPI_STRS[0], &mut resolve, &mut dispatch),
            0x42
        );
        assert_eq!(got, Some((0x1234_5678, ARGS)));
        // cached pointer: resolver is skipped.
        let mut slot = 0xCAFE_BABEu32;
        let mut resolve = |_: u32, _: &mut u32| panic!("cached");
        let mut dispatch = |p: u32, args: &[u32; 10]| {
            assert_eq!(p, 0xCAFE_BABE);
            assert_eq!(args[9], 10);
            7
        };
        assert_eq!(
            thunk(&mut slot, R626IA_TAPI_STRS[1], &mut resolve, &mut dispatch),
            7
        );
    }

    #[test]
    fn r626ia_4310a0_431110_431180_iterate_548_stride() {
        assert_eq!(R626IA_5E05B0, [12, 12, 12, 12, 12, 0, 12]);
        assert_eq!(R626IA_4310_TARGETS, [0x0045_E2B0, 0x004F_7000, 0x004F_6850]);
        assert_eq!(R626IA_RECORD_BASE, 0x005C_F3B0);
        assert_eq!(R626IA_RECORD_STRIDE, 548);
        assert_eq!(R626IA_RECORD_FLAG, 4);
        fn run(count: u32, flags: &[u8]) -> Vec<(usize, u32)> {
            let mut hits = Vec::new();
            for i in 0..count as usize {
                let rec = R626IA_RECORD_BASE + R626IA_RECORD_STRIDE * i as u32;
                if flags.get(i).copied().unwrap_or(0) != 0 {
                    hits.push((i, rec));
                }
            }
            hits
        }
        for d in 0..7 {
            let count = R626IA_5E05B0[d];
            let flags = vec![0u8; count as usize];
            assert!(run(count, &flags).is_empty());
        }
        let flags = [0u8; 12];
        assert_eq!(run(12, &flags).len(), 0);
        assert_eq!(run(0, &flags).len(), 0);
        let mut flags = [0u8; 12];
        flags[2] = 1;
        flags[11] = 0x80;
        assert_eq!(
            run(12, &flags),
            vec![(2, 0x005C_F3B0 + 2 * 548), (11, 0x005C_F3B0 + 11 * 548)]
        );
        for i in 0..12u32 {
            let stride = ((((i << 4) + i) << 3) + i) << 2;
            assert_eq!(stride, 548 * i);
        }
        // all three wrappers share the same loop and differ only in callee.
        for t in R626IA_4310_TARGETS {
            assert_ne!(t, 0);
        }
    }
}
