//! Round 622 Batch GZ -- dump-numeric alignment of 14 functions (159-165 B).
//!
//! Evidence: every code byte, direct `call rel32` target and immediate below comes
//! from the seven sparse read-only dumps (`pairfinal`, `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`) read through
//! `tools/research/dump_align_kit.py` (ranges sidecars; never indexed by VA).
//! All 14 bodies are byte-identical in 7/7 dumps (`kit.code_pin(ea, size)`).
//! The dump globals/tables quoted in the tests were read through the same kit.
//! Note: `sub_4DF7D0`'s 14 target globals are zero only in the `dialog` capture;
//! the other six dumps hold exactly the stored constants.

#![allow(dead_code)]

pub const R622GZ_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R622GZ_NAMES: [&str; 14] = [
    "sub_473B80",
    "sub_4F1630",
    "sub_48A0D0",
    "sub_549AC4",
    "sub_49AB30",
    "sub_567B50",
    "sub_475430",
    "sub_486A50",
    "sub_46FAC0",
    "sub_47EFB0",
    "sub_4DF7D0",
    "sub_5302B0",
    "sub_431490",
    "sub_473360",
];

pub const R622GZ_EAS: [u32; 14] = [
    0x00473B80, 0x004F1630, 0x0048A0D0, 0x00549AC4, 0x0049AB30, 0x00567B50, 0x00475430, 0x00486A50,
    0x0046FAC0, 0x0047EFB0, 0x004DF7D0, 0x005302B0, 0x00431490, 0x00473360,
];

pub const R622GZ_SIZES: [u16; 14] = [
    159, 159, 160, 160, 161, 161, 163, 163, 164, 164, 164, 164, 165, 165,
];

pub const R622GZ_CODE_SHA256: [&str; 14] = [
    "0cc3617766169ff2fd5bc6907a0888ca972acdc757bfc2d727475bf7d1bfdb2c",
    "76f7ab7ee546943f375bb27e94138c56f4742ca56959e21747d1d92a01f8e49e",
    "45351fa95edba2db77435620e941ab1878320ef8fd9f48ef66023d44d1ad79ac",
    "fff775c4259ae843e64cd568f754b134954530e2769b9bd0c251f5488e6cd955",
    "55b9b7d215210a9229fbf98c419cd48b400f049e44b098db159d2c2b4ffb0a4d",
    "655f061785683f294a9b4ee6ac0250403c000d1f465b6f07af35d80f20c1cbf2",
    "98eda8600a69da6260bb9739755ee2e712ec0e0ba6312c2444824007ec9dbaf0",
    "3b156f7f9a938fa7b314302b384b2cf7504720555939eb07100bea2d47b13ffc",
    "e62e5db226344ff51a754a75f5dc9bde4e44660abe24c2e6d9cde21830a355a6",
    "f65809f8033bedd7358a97c18024fa9954b42ffa16a49a190a65b0cd8bd8220b",
    "700a0e11da53778694202bcc58932f071d49c5465fbaf3b6e5353aedc0754a67",
    "04f8448f21425c025fbb6b8ec77098b474b1b681b4c18ea65904ee12621f3350",
    "2766530e8320eb741e6cd14808df9984de2cda6a9de9be628d55a24918077b8e",
    "8b83c3e0f652569fb3df80675da2f1aea12a77cca5914efe292563e49a715190",
];

pub const R622GZ_CODE_FNV64: [u64; 14] = [
    0xEBA1_8713_D1A7_3DE3,
    0x7801_3715_FD9A_991B,
    0xE31A_47D1_73C8_89B5,
    0x0C16_1EB0_A2C2_5F52,
    0x3BA4_D823_ADF7_EC54,
    0x2A3E_8204_DAC9_2C8E,
    0x738B_7EFC_F56F_9D5D,
    0xB2A7_63A1_DEFF_48B4,
    0xCEC3_8CFC_E48F_5584,
    0x98FC_C65A_2C61_7839,
    0x4C64_FCBA_C730_1D45,
    0xE964_3B1C_0221_8A32,
    0x27E4_4758_4AA9_A336,
    0x17BD_781C_8595_5D4A,
];

pub const R622GZ_CODE: [&[u8]; 14] = [
    &[
        0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x10, 0x01, 0x00, 0x00, 0x89, 0x45, 0xF4,
        0x83, 0x3D, 0x18, 0x3C, 0x7C, 0x00, 0x00, 0x74, 0x07, 0x31, 0xC0, 0xE9, 0x79, 0x00, 0x00,
        0x00, 0x8B, 0x45, 0xF4, 0x8D, 0x95, 0xF0, 0xFE, 0xFF, 0xFF, 0xE8, 0xA3, 0xDD, 0x02, 0x00,
        0x89, 0x45, 0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x74, 0x09, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F,
        0x5E, 0x5A, 0xC3, 0xBA, 0x2E, 0x00, 0x00, 0x00, 0x8D, 0x85, 0xF0, 0xFE, 0xFF, 0xFF, 0xE8,
        0x51, 0x49, 0x0D, 0x00, 0x89, 0x45, 0xFC, 0x8D, 0x85, 0xF0, 0xFE, 0xFF, 0xFF, 0xE8, 0x03,
        0x42, 0x0D, 0x00, 0x85, 0xC0, 0x75, 0x32, 0x8B, 0x7D, 0xFC, 0xBE, 0x06, 0x45, 0x59, 0x00,
        0x47, 0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6,
        0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x8D, 0x85, 0xF0,
        0xFE, 0xFF, 0xFF, 0xE8, 0xD1, 0x41, 0x0D, 0x00, 0x85, 0xC0, 0x74, 0x05, 0xB8, 0x01, 0x00,
        0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xB8, 0x01, 0x00, 0x00,
        0x00, 0x31, 0xD2, 0xE8, 0x49, 0xA1, 0x00, 0x00, 0x66, 0x89, 0x15, 0x0C, 0x65, 0x82, 0x00,
        0xBB, 0xFE, 0xFF, 0xFF, 0xFF, 0x66, 0x89, 0x15, 0x68, 0x65, 0x82, 0x00, 0x66, 0x89, 0x1D,
        0x6A, 0x65, 0x82, 0x00, 0xE8, 0x3A, 0xFF, 0xFF, 0xFF, 0x85, 0xC0, 0x74, 0x5F, 0xBA, 0x78,
        0xA3, 0x59, 0x00, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0xA7, 0x62, 0x02, 0x00, 0xA1, 0x54,
        0x6D, 0x9E, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x3D, 0x14, 0x65, 0x82, 0x00, 0x00, 0x75, 0x30,
        0xFF, 0x55, 0xF8, 0x85, 0xC0, 0x75, 0x0A, 0x66, 0x83, 0x3D, 0x0E, 0x65, 0x82, 0x00, 0x00,
        0x74, 0x04, 0x31, 0xC0, 0xEB, 0x2A, 0xA1, 0x54, 0x6D, 0x9E, 0x00, 0x8B, 0x55, 0xFC, 0x81,
        0xC2, 0x80, 0x00, 0x00, 0x00, 0x39, 0xD0, 0x7E, 0xD0, 0x31, 0xC0, 0xE8, 0x88, 0xAC, 0x00,
        0x00, 0xEB, 0xBF, 0xA1, 0x7C, 0x65, 0x82, 0x00, 0xA3, 0x1C, 0x65, 0x82, 0x00, 0xB8, 0x01,
        0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x1C, 0xD9, 0xE8, 0xD9, 0xEE, 0xD9, 0x45, 0x0C, 0xD8,
        0xD1, 0xDF, 0xE0, 0x9E, 0x73, 0x04, 0xD9, 0xC9, 0xEB, 0x09, 0xD8, 0xD2, 0xDF, 0xE0, 0x9E,
        0x76, 0x02, 0xD9, 0xCA, 0xDD, 0xC1, 0xDD, 0xC2, 0xD9, 0x5D, 0x0C, 0x8D, 0x45, 0x10, 0x89,
        0x45, 0xE4, 0x8D, 0x45, 0x14, 0x89, 0x45, 0xE8, 0x31, 0xD2, 0x89, 0x55, 0xF4, 0xEB, 0x06,
        0x8B, 0x45, 0xF4, 0xFF, 0x45, 0xF4, 0x83, 0x7D, 0xF4, 0x04, 0x7D, 0x4E, 0x8B, 0x45, 0xE8,
        0x03, 0x45, 0xF4, 0x31, 0xD2, 0x8A, 0x10, 0x8B, 0x45, 0xE4, 0x03, 0x45, 0xF4, 0x8A, 0x00,
        0x25, 0xFF, 0x00, 0x00, 0x00, 0x29, 0xC2, 0x89, 0x55, 0xF8, 0xDB, 0x45, 0xF8, 0xD9, 0x5D,
        0xF0, 0x8B, 0x55, 0xE4, 0x03, 0x55, 0xF4, 0x31, 0xC0, 0x8A, 0x02, 0x89, 0x45, 0xFC, 0xDF,
        0x45, 0xFC, 0xD9, 0x45, 0xF0, 0xD8, 0x4D, 0x0C, 0xDE, 0xC1, 0xE8, 0xD1, 0xCA, 0x0B, 0x00,
        0xDB, 0x5D, 0xF8, 0x8A, 0x45, 0xF8, 0x8B, 0x55, 0xF4, 0x88, 0x44, 0x2A, 0xEC, 0xEB, 0xA6,
        0x8B, 0x45, 0xEC, 0x89, 0xEC, 0x5D, 0x5A, 0xC2, 0x0C, 0x00,
    ],
    &[
        0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00, 0x0F, 0x84, 0x82, 0x00, 0x00, 0x00, 0x83, 0x3D,
        0xB0, 0xF3, 0x9E, 0x00, 0x00, 0x0F, 0x85, 0x7B, 0x00, 0x00, 0x00, 0x83, 0x3D, 0xB4, 0xF3,
        0x9E, 0x00, 0x00, 0x74, 0x06, 0xFF, 0x15, 0xB4, 0xF3, 0x9E, 0x00, 0x83, 0x3D, 0xA8, 0xF3,
        0x9E, 0x00, 0x00, 0x74, 0x06, 0xFF, 0x15, 0xA8, 0xF3, 0x9E, 0x00, 0x83, 0x3D, 0xAC, 0xF3,
        0x9E, 0x00, 0x00, 0x74, 0x06, 0xFF, 0x15, 0xAC, 0xF3, 0x9E, 0x00, 0x83, 0x3D, 0xA4, 0xF3,
        0x9E, 0x00, 0x00, 0x74, 0x06, 0xFF, 0x15, 0xA4, 0xF3, 0x9E, 0x00, 0xE8, 0xD1, 0x14, 0x00,
        0x00, 0x83, 0x3D, 0xA0, 0xF3, 0x9E, 0x00, 0x00, 0x74, 0x0B, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF,
        0xFF, 0x15, 0xA0, 0xF3, 0x9E, 0x00, 0x52, 0x53, 0xE8, 0x02, 0xF8, 0xFF, 0xFF, 0x89, 0xC2,
        0x30, 0xDB, 0xA1, 0x80, 0xF3, 0x9E, 0x00, 0x88, 0x1D, 0x70, 0xF3, 0x9E, 0x00, 0xE8, 0xC2,
        0xB9, 0x00, 0x00, 0x89, 0xD0, 0x5B, 0x5A, 0xC3, 0xB8, 0xF6, 0xFF, 0xFF, 0xFF, 0xC3, 0xFF,
        0x15, 0xB0, 0xF3, 0x9E, 0x00, 0xE9, 0x7A, 0xFF, 0xFF, 0xFF,
    ],
    &[
        0x51, 0x52, 0x56, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x31, 0xD2, 0x89, 0x55, 0xF4, 0x83,
        0x7D, 0xF4, 0x03, 0x0F, 0x8D, 0x82, 0x00, 0x00, 0x00, 0x31, 0xF6, 0x89, 0x75, 0xF0, 0xEB,
        0x1D, 0x8B, 0x45, 0xF4, 0xFF, 0x45, 0xF4, 0x83, 0x7D, 0xF4, 0x03, 0x0F, 0x8D, 0x6B, 0x00,
        0x00, 0x00, 0x31, 0xF6, 0x89, 0x75, 0xF0, 0xEB, 0x06, 0x8B, 0x45, 0xF0, 0xFF, 0x45, 0xF0,
        0x83, 0x7D, 0xF0, 0x13, 0x7D, 0xDD, 0x31, 0xD2, 0x89, 0x55, 0xFC, 0x8B, 0x55, 0xF4, 0x8B,
        0x45, 0xF0, 0xE8, 0xFE, 0xFA, 0xFF, 0xFF, 0xA1, 0xEC, 0xB3, 0x72, 0x00, 0xC7, 0x40, 0x04,
        0x00, 0x00, 0x00, 0x00, 0xB8, 0x04, 0x00, 0x00, 0x00, 0x31, 0xC9, 0xE8, 0xA6, 0xFD, 0xFF,
        0xFF, 0x89, 0x4D, 0xFC, 0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x83, 0x7D, 0xFC,
        0x0A, 0x7D, 0xBB, 0x8B, 0x45, 0xFC, 0xE8, 0x9D, 0xFE, 0xFF, 0xFF, 0x89, 0x45, 0xF8, 0x83,
        0x7D, 0xF8, 0x00, 0x74, 0xE3, 0x8B, 0x45, 0xF8, 0x66, 0xC7, 0x80, 0x20, 0x03, 0x00, 0x00,
        0x00, 0x00, 0xEB, 0xD5, 0x89, 0xEC, 0x5D, 0x5E, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x56, 0x55, 0x89, 0xD5, 0x89, 0xC3, 0x8B, 0x15, 0x44, 0x62, 0x5C, 0x00, 0xF7, 0xD3,
        0x85, 0xD2, 0x74, 0x17, 0x85, 0xDB, 0x7C, 0x13, 0x3B, 0x1D, 0x40, 0x62, 0x5C, 0x00, 0x7D,
        0x0B, 0xC1, 0xE3, 0x05, 0x8D, 0x34, 0x1A, 0x80, 0x3E, 0x00, 0x75, 0x06, 0x31, 0xC0, 0x5D,
        0x5E, 0x5B, 0xC3, 0x57, 0x51, 0x0F, 0xB6, 0x76, 0x01, 0x8B, 0x3C, 0xB5, 0xB0, 0x12, 0xA1,
        0x00, 0x57, 0xFF, 0x15, 0xF0, 0xF4, 0x58, 0x00, 0x6A, 0x00, 0x2E, 0xFF, 0x15, 0x40, 0xF6,
        0x58, 0x00, 0xA1, 0x44, 0x62, 0x5C, 0x00, 0x01, 0xD8, 0x83, 0x78, 0x14, 0x00, 0x75, 0x43,
        0x8B, 0x48, 0x04, 0x51, 0x2E, 0xFF, 0x15, 0x24, 0xF6, 0x58, 0x00, 0x6A, 0x00, 0x6A, 0x00,
        0x89, 0xC7, 0xA1, 0x44, 0x62, 0x5C, 0x00, 0x55, 0x8B, 0x6C, 0x03, 0x04, 0x55, 0x2E, 0xFF,
        0x15, 0x3C, 0xF6, 0x58, 0x00, 0x8B, 0x2D, 0x44, 0x62, 0x5C, 0x00, 0x89, 0x44, 0x2B, 0x18,
        0x8B, 0x04, 0xB5, 0xB0, 0x12, 0xA1, 0x00, 0x50, 0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00, 0x89,
        0xF8, 0x59, 0x5F, 0x5D, 0x5E, 0x5B, 0xC3, 0x31, 0xFF, 0xEB, 0xE6,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x38, 0x01, 0x00, 0x00, 0x89,
        0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xE8, 0xA7, 0xE0, 0xFF, 0xFF, 0x89, 0x45, 0xF8, 0x8B, 0x45,
        0xFC, 0x8D, 0x95, 0xC8, 0xFE, 0xFF, 0xFF, 0xE8, 0x36, 0xD2, 0xFF, 0xFF, 0x8D, 0x85, 0xC8,
        0xFE, 0xFF, 0xFF, 0xE8, 0xDB, 0xB0, 0x02, 0x00, 0x8B, 0x45, 0xFC, 0xE8, 0x13, 0xD3, 0xFF,
        0xFF, 0x8D, 0xBD, 0xC8, 0xFE, 0xFF, 0xFF, 0x89, 0xC6, 0x57, 0x2B, 0xC9, 0x49, 0xB0, 0x00,
        0xF2, 0xAE, 0x4F, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83,
        0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x8B, 0x45,
        0xF8, 0x05, 0xAC, 0x03, 0x00, 0x00, 0x8B, 0x55, 0xF8, 0x50, 0x8D, 0x4D, 0xF4, 0xBB, 0x10,
        0x00, 0x00, 0x00, 0x8D, 0x85, 0xC8, 0xFE, 0xFF, 0xFF, 0x81, 0xC2, 0x30, 0x03, 0x00, 0x00,
        0xE8, 0xB4, 0x88, 0x07, 0x00, 0x8B, 0x45, 0xF4, 0x8B, 0x55, 0xF8, 0x89, 0x82, 0x2C, 0x03,
        0x00, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0x81, 0xEC, 0x08, 0x01, 0x00, 0x00, 0x89, 0x45, 0xFC,
        0x8B, 0x45, 0xFC, 0xBA, 0x5C, 0x00, 0x00, 0x00, 0xE8, 0xB4, 0x1A, 0x0C, 0x00, 0x89, 0x45,
        0xF8, 0x83, 0x7D, 0xF8, 0x00, 0x75, 0x08, 0x8B, 0x45, 0xFC, 0x89, 0x45, 0xF8, 0xEB, 0x06,
        0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x75, 0xF8, 0x8D, 0xBD, 0xF8, 0xFE, 0xFF, 0xFF,
        0xB2, 0x2E, 0x57, 0x8A, 0x06, 0x88, 0x07, 0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83,
        0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7, 0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x8D, 0xB5,
        0xF8, 0xFE, 0xFF, 0xFF, 0x8A, 0x06, 0x3A, 0xC2, 0x74, 0x12, 0x3C, 0x00, 0x74, 0x0C, 0x46,
        0x8A, 0x06, 0x3A, 0xC2, 0x74, 0x07, 0x46, 0x3C, 0x00, 0x75, 0xEA, 0x2B, 0xF6, 0xC6, 0x06,
        0x00, 0x8B, 0x7D, 0xFC, 0x8D, 0xB5, 0xF8, 0xFE, 0xFF, 0xFF, 0x57, 0x8A, 0x06, 0x88, 0x07,
        0x3C, 0x00, 0x74, 0x10, 0x8A, 0x46, 0x01, 0x83, 0xC6, 0x02, 0x88, 0x47, 0x01, 0x83, 0xC7,
        0x02, 0x3C, 0x00, 0x75, 0xE8, 0x5F, 0x89, 0xEC, 0x5D, 0x5F, 0x5E, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x52, 0x57, 0x55, 0x89, 0xE5, 0x8B, 0x15, 0x14, 0x3D, 0x7C, 0x00, 0xA1, 0x10, 0x3D,
        0x7C, 0x00, 0x39, 0xD0, 0x74, 0x08, 0x3B, 0x05, 0x18, 0x3D, 0x7C, 0x00, 0x75, 0x1C, 0x8B,
        0x1D, 0x10, 0x3D, 0x7C, 0x00, 0x43, 0x89, 0x1D, 0x10, 0x3D, 0x7C, 0x00, 0x83, 0xFB, 0x09,
        0x7E, 0xD7, 0x31, 0xFF, 0x89, 0x3D, 0x10, 0x3D, 0x7C, 0x00, 0xEB, 0xCD, 0x8B, 0x15, 0x10,
        0x3D, 0x7C, 0x00, 0xA1, 0x14, 0x3D, 0x7C, 0x00, 0x39, 0xD0, 0x74, 0x08, 0x3B, 0x05, 0x18,
        0x3D, 0x7C, 0x00, 0x75, 0x1C, 0x8B, 0x1D, 0x14, 0x3D, 0x7C, 0x00, 0x43, 0x89, 0x1D, 0x14,
        0x3D, 0x7C, 0x00, 0x83, 0xFB, 0x09, 0x7E, 0xD7, 0x31, 0xFF, 0x89, 0x3D, 0x14, 0x3D, 0x7C,
        0x00, 0xEB, 0xCD, 0x8B, 0x15, 0x10, 0x3D, 0x7C, 0x00, 0xA1, 0x18, 0x3D, 0x7C, 0x00, 0x39,
        0xD0, 0x74, 0x08, 0x3B, 0x05, 0x14, 0x3D, 0x7C, 0x00, 0x75, 0x1C, 0x8B, 0x1D, 0x18, 0x3D,
        0x7C, 0x00, 0x43, 0x89, 0x1D, 0x18, 0x3D, 0x7C, 0x00, 0x83, 0xFB, 0x09, 0x7E, 0xD7, 0x31,
        0xFF, 0x89, 0x3D, 0x18, 0x3D, 0x7C, 0x00, 0xEB, 0xCD, 0x5D, 0x5F, 0x5A, 0x5B, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0xC7, 0x45, 0xFC, 0x44, 0x3D,
        0x5B, 0x00, 0x8B, 0x45, 0xFC, 0x83, 0x38, 0x00, 0x0F, 0x84, 0x82, 0x00, 0x00, 0x00, 0x8B,
        0x45, 0xF8, 0x8B, 0x50, 0x14, 0x8B, 0x45, 0xFC, 0x8B, 0x00, 0xE8, 0xA3, 0x85, 0x0C, 0x00,
        0x85, 0xC0, 0x75, 0x62, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x04, 0x8B, 0x55, 0xF8, 0x89, 0x02,
        0x8B, 0x45, 0xFC, 0x8B, 0x50, 0x08, 0x8B, 0x45, 0xF8, 0x89, 0x50, 0x04, 0x8B, 0x45, 0xFC,
        0x8B, 0x50, 0x0C, 0x8B, 0x45, 0xF8, 0x89, 0x50, 0x08, 0x8B, 0x45, 0xFC, 0x8B, 0x50, 0x10,
        0x8B, 0x45, 0xF8, 0x89, 0x50, 0x0C, 0x8B, 0x45, 0xFC, 0x8B, 0x50, 0x14, 0x8B, 0x45, 0xF8,
        0x89, 0x50, 0x10, 0x8B, 0x45, 0xFC, 0xF6, 0x40, 0x18, 0x01, 0x74, 0x07, 0x8B, 0x45, 0xF8,
        0x80, 0x48, 0x1E, 0x04, 0x8B, 0x45, 0xFC, 0x66, 0x8B, 0x40, 0x18, 0x30, 0xE4, 0x24, 0xF0,
        0x8B, 0x55, 0xF8, 0x66, 0x89, 0x42, 0x20, 0x89, 0xEC, 0x5D, 0x5A, 0xC3, 0x8B, 0x45, 0xFC,
        0x83, 0x45, 0xFC, 0x1C, 0xE9, 0x72, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x56, 0x57, 0x55, 0x89, 0xE5, 0xBA, 0x04, 0x01, 0x00, 0x00, 0xB9, 0x04,
        0x58, 0x00, 0x00, 0xBB, 0x04, 0x57, 0x00, 0x00, 0xBE, 0x04, 0x4E, 0x00, 0x00, 0xBF, 0x04,
        0x4A, 0x00, 0x00, 0xB8, 0x04, 0x0F, 0x00, 0x00, 0x89, 0x15, 0x3C, 0xAB, 0x81, 0x00, 0x89,
        0x0D, 0x54, 0xAB, 0x81, 0x00, 0x89, 0x1D, 0x58, 0xAB, 0x81, 0x00, 0x89, 0x35, 0x74, 0xAB,
        0x81, 0x00, 0x89, 0x3D, 0x78, 0xAB, 0x81, 0x00, 0xA3, 0x70, 0xAB, 0x81, 0x00, 0xBA, 0x04,
        0x3D, 0x00, 0x00, 0xB9, 0x04, 0x3F, 0x00, 0x00, 0xBB, 0x04, 0x40, 0x00, 0x00, 0xBE, 0x04,
        0x41, 0x00, 0x00, 0xBF, 0x04, 0x42, 0x00, 0x00, 0xB8, 0x04, 0x43, 0x00, 0x00, 0x89, 0x15,
        0x5C, 0xAB, 0x81, 0x00, 0x89, 0x0D, 0x68, 0xAB, 0x81, 0x00, 0x89, 0x1D, 0x6C, 0xAB, 0x81,
        0x00, 0x89, 0x35, 0x64, 0xAB, 0x81, 0x00, 0x89, 0x3D, 0x8C, 0xAB, 0x81, 0x00, 0xA3, 0x80,
        0xAB, 0x81, 0x00, 0xBA, 0x04, 0x44, 0x00, 0x00, 0x31, 0xC9, 0x89, 0x15, 0x88, 0xAB, 0x81,
        0x00, 0x89, 0x0D, 0x38, 0xAB, 0x81, 0x00, 0x5D, 0x5F, 0x5E, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x89, 0x55, 0xEC, 0x89, 0x5D, 0xF0,
        0x31, 0xD2, 0x89, 0x55, 0xFC, 0x83, 0x3D, 0xB0, 0x2E, 0x5C, 0x00, 0x00, 0x75, 0x09, 0xB8,
        0x02, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x89, 0x55, 0xF4, 0xEB, 0x06, 0x8B, 0x45,
        0xF4, 0xFF, 0x45, 0xF4, 0x8B, 0x45, 0xF4, 0x3B, 0x45, 0xEC, 0x7D, 0x5B, 0x31, 0xC0, 0x89,
        0x45, 0xF8, 0xEB, 0x0C, 0x8B, 0x45, 0xF8, 0xFF, 0x45, 0xF8, 0x8B, 0x45, 0xE8, 0xFF, 0x45,
        0xE8, 0x8B, 0x45, 0xF8, 0x3B, 0x45, 0xF0, 0x7D, 0xD7, 0x8B, 0x45, 0xE8, 0x80, 0x38, 0xFF,
        0x74, 0x18, 0x8B, 0x45, 0xE8, 0x31, 0xD2, 0x8A, 0x10, 0xA1, 0xB0, 0x2E, 0x5C, 0x00, 0xC1,
        0xE2, 0x02, 0x01, 0xD0, 0x8A, 0x70, 0x03, 0x84, 0xF6, 0x75, 0x09, 0xC7, 0x45, 0xFC, 0x01,
        0x00, 0x00, 0x00, 0xEB, 0xC3, 0x88, 0xF0, 0x25, 0xFF, 0x00, 0x00, 0x00, 0x3D, 0xFF, 0x00,
        0x00, 0x00, 0x7D, 0xB5, 0xB8, 0x02, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x8B, 0x45,
        0xFC, 0x85, 0xC0, 0x74, 0x05, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0xB9, 0x32, 0x00, 0x00, 0x00, 0xBA, 0xF0, 0x11, 0x43,
        0x00, 0xA1, 0x94, 0x3B, 0x85, 0x00, 0x31, 0xDB, 0xE8, 0x54, 0x7E, 0x0E, 0x00, 0xB9, 0x06,
        0x00, 0x00, 0x00, 0xBA, 0x60, 0x0E, 0x43, 0x00, 0xA1, 0x94, 0x3B, 0x85, 0x00, 0x31, 0xDB,
        0xE8, 0x3E, 0x7E, 0x0E, 0x00, 0xB9, 0x1E, 0x00, 0x00, 0x00, 0xBA, 0xD0, 0x0E, 0x43, 0x00,
        0xA1, 0x94, 0x3B, 0x85, 0x00, 0x31, 0xDB, 0xE8, 0x28, 0x7E, 0x0E, 0x00, 0xB9, 0x28, 0x00,
        0x00, 0x00, 0xBA, 0xA0, 0x10, 0x43, 0x00, 0xA1, 0x94, 0x3B, 0x85, 0x00, 0x31, 0xDB, 0xE8,
        0x12, 0x7E, 0x0E, 0x00, 0xB9, 0x32, 0x00, 0x00, 0x00, 0xBA, 0x90, 0x0F, 0x43, 0x00, 0xA1,
        0x94, 0x3B, 0x85, 0x00, 0x31, 0xDB, 0xE8, 0xFC, 0x7D, 0x0E, 0x00, 0xB9, 0x1E, 0x00, 0x00,
        0x00, 0xBA, 0x10, 0x11, 0x43, 0x00, 0xA1, 0x94, 0x3B, 0x85, 0x00, 0x31, 0xDB, 0xE8, 0xE6,
        0x7D, 0x0E, 0x00, 0xB9, 0x1E, 0x00, 0x00, 0x00, 0xBA, 0x80, 0x11, 0x43, 0x00, 0xA1, 0x90,
        0x3B, 0x85, 0x00, 0x31, 0xDB, 0xE8, 0xD0, 0x7D, 0x0E, 0x00, 0x5D, 0x5A, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x18, 0x89, 0x45, 0xE8, 0x89, 0x55, 0xEC, 0x88, 0x5D, 0xF8,
        0x88, 0x4D, 0xFC, 0x8B, 0x45, 0xE8, 0xE8, 0x76, 0x01, 0x00, 0x00, 0x89, 0x45, 0xF0, 0x83,
        0x7D, 0xEC, 0x00, 0x7C, 0x06, 0x83, 0x7D, 0xEC, 0x01, 0x7E, 0x07, 0xB8, 0xFF, 0xFF, 0xFF,
        0xFF, 0xEB, 0x6F, 0x8B, 0x55, 0xEC, 0xC1, 0xE2, 0x02, 0x03, 0x55, 0xF0, 0x8A, 0x45, 0xF8,
        0x88, 0x82, 0x70, 0x03, 0x00, 0x00, 0x8B, 0x45, 0xEC, 0xC1, 0xE0, 0x02, 0x8B, 0x55, 0xF0,
        0x01, 0xC2, 0x8A, 0x45, 0xFC, 0x88, 0x82, 0x71, 0x03, 0x00, 0x00, 0x8B, 0x45, 0xEC, 0xC1,
        0xE0, 0x02, 0x8B, 0x55, 0xF0, 0x01, 0xC2, 0x8A, 0x45, 0x08, 0x88, 0x82, 0x72, 0x03, 0x00,
        0x00, 0x8B, 0x55, 0xEC, 0xC1, 0xE2, 0x02, 0x03, 0x55, 0xF0, 0x8A, 0x45, 0x0C, 0x88, 0x82,
        0x73, 0x03, 0x00, 0x00, 0x8B, 0x45, 0xE8, 0xE8, 0xCC, 0x23, 0x00, 0x00, 0x89, 0x45, 0xF4,
        0x83, 0x7D, 0xF4, 0x00, 0x74, 0x0B, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC2,
        0x08, 0x00, 0xE8, 0x53, 0xE6, 0x04, 0x00, 0x31, 0xC0, 0x89, 0xEC, 0x5D, 0xC2, 0x08, 0x00,
    ],
];

pub const R622GZ_DIRECT_CALLS: [&[(u8, u32)]; 14] = [
    &[
        (0x28, 0x004A1950),
        (0x4A, 0x00548520),
        (0x58, 0x00547DE0),
        (0x8A, 0x00547DE0),
    ],
    &[
        (0x12, 0x004FB790),
        (0x31, 0x004F15A0),
        (0x44, 0x00517920),
        (0x83, 0x004FC340),
    ],
    &[(0x82, 0x00546C28)],
    &[(0x56, 0x0054AFF0), (0x71, 0x0054933C), (0x85, 0x00555510)],
    &[(0x4D, 0x0049A680), (0x65, 0x0049A940), (0x7E, 0x0049AA50)],
    &[],
    &[
        (0x14, 0x004734F0),
        (0x25, 0x00472690),
        (0x30, 0x004A0540),
        (0x38, 0x00472780),
        (0x87, 0x004EDD70),
    ],
    &[(0x17, 0x00548520)],
    &[],
    &[(0x28, 0x00547580)],
    &[],
    &[],
    &[
        (0x17, 0x00519300),
        (0x2D, 0x00519300),
        (0x43, 0x00519300),
        (0x59, 0x00519300),
        (0x6F, 0x00519300),
        (0x85, 0x00519300),
        (0x9B, 0x00519300),
    ],
    &[(0x15, 0x004734F0), (0x7F, 0x004757B0), (0x98, 0x004C1A50)],
];

// ---- sub_473B80: gate 0x7C3C18; path probe; strrchr('.'); extension -> "qfs" ----
pub const R622GZ_473B80_GATE_VA: u32 = 0x007C_3C18;
pub const R622GZ_473B80_GATE_DUMP: [u32; 7] = [0; 7];
pub const R622GZ_473B80_DOT: u8 = 0x2E;
pub const R622GZ_473B80_EXT_STR_VA: u32 = 0x0059_4506;
pub const R622GZ_473B80_EXT_STR: &[u8] = b"qfs\0";
pub const R622GZ_473B80_FRAME: u32 = 0x110;

// ---- sub_4F1630: session reset, "Contacting game host.", 128-tick pump window ----
pub const R622GZ_4F1630_NOW_VA: u32 = 0x009E_6D54;
pub const R622GZ_4F1630_NOW_DUMP: [u32; 7] =
    [0x0FE2, 0x0F78, 0x0F7A, 0x11AF, 0x11AF, 0x0918, 0x1650];
pub const R622GZ_4F1630_W50C_VA: u32 = 0x0082_650C;
pub const R622GZ_4F1630_W50C_DUMP: [u16; 7] = [1; 7];
pub const R622GZ_4F1630_W568_VA: u32 = 0x0082_6568;
pub const R622GZ_4F1630_W568_DUMP: [u16; 7] = [1; 7];
pub const R622GZ_4F1630_W56A_VA: u32 = 0x0082_656A;
pub const R622GZ_4F1630_W56A_DUMP: [u16; 7] = [0; 7];
pub const R622GZ_4F1630_W56A_SET: u16 = 0xFFFE;
pub const R622GZ_4F1630_W514_VA: u32 = 0x0082_6514;
pub const R622GZ_4F1630_W514_DUMP: [u32; 7] = [0; 7];
pub const R622GZ_4F1630_W57C_VA: u32 = 0x0082_657C;
pub const R622GZ_4F1630_W57C_DUMP: [u32; 7] = [0; 7];
pub const R622GZ_4F1630_W51C_VA: u32 = 0x0082_651C;
pub const R622GZ_4F1630_W51C_DUMP: [u32; 7] = [0; 7];
pub const R622GZ_4F1630_W50E_VA: u32 = 0x0082_650E;
pub const R622GZ_4F1630_W50E_DUMP: [u16; 7] = [0; 7];
pub const R622GZ_4F1630_MSG_VA: u32 = 0x0059_A378;
pub const R622GZ_4F1630_MSG: &[u8] = b"Contacting game host.\0";
pub const R622GZ_4F1630_TIMEOUT: u32 = 128;

// ---- sub_48A0D0: clamp t to [0,1], lerp 4 packed bytes, trunc via _CHP ----
pub const R622GZ_48A0D0_CHANNELS: usize = 4;
pub const R622GZ_48A0D0_TAU_MAX_BITS: u32 = 0x3F80_0000;
pub const R622GZ_48A0D0_CHP_EA: u32 = 0x0054_6C28;
pub const R622GZ_48A0D0_CHP_CODE: [u8; 29] = [
    0x50, 0x9B, 0xD9, 0x3C, 0x24, 0x9B, 0xFF, 0x34, 0x24, 0xC6, 0x44, 0x24, 0x01, 0x1F, 0xD9, 0x2C,
    0x24, 0xD9, 0xFC, 0xD9, 0x6C, 0x24, 0x04, 0x9B, 0x8D, 0x64, 0x24, 0x08, 0xC3,
];

// ---- sub_549AC4: teardown; flag 0x9EF370; six optional callbacks; 54933C result ----
pub const R622GZ_549AC4_FLAG_VA: u32 = 0x009E_F370;
pub const R622GZ_549AC4_FLAG_DUMP: [u8; 7] = [1; 7];
pub const R622GZ_549AC4_NOT_READY: i32 = -10;
pub const R622GZ_549AC4_CB_VA: [u32; 6] = [
    0x009E_F3B0,
    0x009E_F3B4,
    0x009E_F3A8,
    0x009E_F3AC,
    0x009E_F3A4,
    0x009E_F3A0,
];
pub const R622GZ_549AC4_CB_DUMP: [[u32; 6]; 7] = [[0, 0, 0, 0x0054_9CB0, 0, 0x0054_A8AC]; 7];
pub const R622GZ_549AC4_TAG_VA: u32 = 0x009E_F380;
pub const R622GZ_549AC4_TAG_DUMP: [u32; 7] = [
    0x00B4_0E40,
    0x001F_0E40,
    0x001F_0E40,
    0x028F_0E40,
    0x001F_0E40,
    0x00A8_0E40,
    0x001F_0E40,
];
pub const R622GZ_549AC4_TAG_LOW16: u32 = 0x0E40;

// ---- sub_49AB30: 3 x 19 reset sweep; 10 slots per pass cleared at +0x320 ----
pub const R622GZ_49AB30_OUTER: u32 = 3;
pub const R622GZ_49AB30_INNER: u32 = 19;
pub const R622GZ_49AB30_SLOTS: u32 = 10;
pub const R622GZ_49AB30_RESET_ARG: u32 = 4;
pub const R622GZ_49AB30_WORD_OFF: u32 = 0x320;
pub const R622GZ_49AB30_OBJ_PTR_VA: u32 = 0x0072_B3EC;
pub const R622GZ_49AB30_OBJ_PTR_DUMP: [u32; 7] = [
    0x052F_C0C4,
    0x0296_C0C4,
    0x02A1_C0C4,
    0x0298_C0C4,
    0x0296_C0C4,
    0x0296_C0C4,
    0x028E_C0C4,
];
pub const R622GZ_49AB30_OBJ_FIRST_DUMP: [u32; 7] = [5964, 5964, 5964, 5964, 5964, 6006, 6006];

// ---- sub_567B50: slot = 32 * ~a1; one-shot EndOfFile + FilePointer on slot 0 ----
pub const R622GZ_567B50_BASE_VA: u32 = 0x005C_6244;
pub const R622GZ_567B50_BASE_DUMP: [u32; 7] = [
    0x1BC2_0000,
    0x1BB5_0000,
    0x1BB5_0000,
    0x1BB6_0000,
    0x1BB4_0000,
    0x1BCA_0000,
    0x18F9_0000,
];
pub const R622GZ_567B50_COUNT_VA: u32 = 0x005C_6240;
pub const R622GZ_567B50_COUNT_DUMP: [u32; 7] = [64; 7];
pub const R622GZ_567B50_SLOT_STRIDE: u32 = 32;
pub const R622GZ_567B50_INUSE_OFF: u32 = 0x00;
pub const R622GZ_567B50_LOCK_OFF: u32 = 0x01;
pub const R622GZ_567B50_HANDLE_OFF: u32 = 0x04;
pub const R622GZ_567B50_BUSY_OFF: u32 = 0x14;
pub const R622GZ_567B50_POS_OFF: u32 = 0x18;
pub const R622GZ_567B50_ENTRY0_INUSE: [u8; 7] = [1; 7];
pub const R622GZ_567B50_ENTRY0_LOCK: [u8; 7] = [4; 7];
pub const R622GZ_567B50_ENTRY0_HANDLE: [u32; 7] =
    [0x0E68, 0x0DC8, 0x0DC8, 0x0DC8, 0x0DC8, 0x0DC4, 0x0E10];
pub const R622GZ_567B50_ENTRY0_F8: [u32; 7] = [5; 7];
pub const R622GZ_567B50_ENTRY0_F12: [u32; 7] = [0x4000; 7];
pub const R622GZ_567B50_ENTRY0_F16: [u32; 7] = [0xFFFF_FFFF; 7];
pub const R622GZ_567B50_ENTRY0_BUSY: [u32; 7] = [0; 7];
pub const R622GZ_567B50_ENTRY0_POS: [u32; 7] = [
    0x0006_8000,
    0x0006_4000,
    0x0006_4000,
    0x0007_E000,
    0x0007_E000,
    0x0009_6000,
    0x0006_C000,
];
pub const R622GZ_567B50_LOCK_TABLE_VA: u32 = 0x00A1_12B0;
pub const R622GZ_567B50_LOCK_PTR_DUMP: [u32; 7] = [
    0x00B4_0E60,
    0x001F_0E60,
    0x001F_0E60,
    0x028F_0E60,
    0x001F_0E60,
    0x00A8_0E60,
    0x001F_0E60,
];
pub const R622GZ_567B50_LOCK_IDX: u32 = 4;

// ---- sub_475430: cached car record; build path, hash 16 bytes into +0x330/+0x3AC ----
pub const R622GZ_475430_CACHE_VA: u32 = 0x0068_A094;
pub const R622GZ_475430_CACHE_SLOTS: u32 = 50;
pub const R622GZ_475430_CACHE_NZ_DUMP: [u32; 7] = [23; 7];
pub const R622GZ_475430_OBJ0_PTR_DUMP: [u32; 7] = [
    0x052E_F880,
    0x0295_F880,
    0x02A0_F880,
    0x0297_F880,
    0x0295_F880,
    0x0295_F880,
    0x028D_F880,
];
pub const R622GZ_475430_BUF_LEN: u32 = 300;
pub const R622GZ_475430_FRAME: u32 = 0x138;
pub const R622GZ_475430_TAG_OFF: u32 = 0x32C;
pub const R622GZ_475430_DIGEST_OFF: u32 = 0x330;
pub const R622GZ_475430_TAIL_OFF: u32 = 0x3AC;
pub const R622GZ_475430_DIGEST_LEN: u32 = 16;
pub const R622GZ_475430_OBJ0_TAG_DUMP: [u32; 7] = [8; 7];
pub const R622GZ_475430_OBJ0_DIGEST_DUMP: [u8; 16] = [
    0xA0, 0x83, 0x00, 0x7F, 0x05, 0x05, 0x05, 0x80, 0xD2, 0xD4, 0xC9, 0x4D, 0x64, 0x00, 0x00, 0x7F,
];
pub const R622GZ_475430_OBJ0_TAIL_DUMP: [u8; 16] = [
    0x66, 0x66, 0x66, 0x3F, 0x5A, 0x2D, 0x35, 0x3F, 0xC3, 0xF5, 0x18, 0x40, 0x00, 0x00, 0x00, 0x00,
];
pub const R622GZ_475430_BS_STR_VA: u32 = 0x0059_7A87;
pub const R622GZ_475430_BS_STR: &[u8] = b"\\\0";
pub const R622GZ_475430_SUFFIX_STR: &[u8] = b"car\0";

// ---- sub_486A50: basename after '\\', strip first '.' in the basename ----
pub const R622GZ_486A50_SEP: u8 = 0x5C;
pub const R622GZ_486A50_DOT: u8 = 0x2E;
pub const R622GZ_486A50_BUF_LEN: u32 = 256;
pub const R622GZ_486A50_FRAME: u32 = 0x108;

// ---- sub_46FAC0: advance three 0..9 counters until pairwise distinct ----
pub const R622GZ_46FAC0_A_VA: u32 = 0x007C_3D10;
pub const R622GZ_46FAC0_B_VA: u32 = 0x007C_3D14;
pub const R622GZ_46FAC0_C_VA: u32 = 0x007C_3D18;
pub const R622GZ_46FAC0_A_DUMP: [u32; 7] = [1; 7];
pub const R622GZ_46FAC0_B_DUMP: [u32; 7] = [2; 7];
pub const R622GZ_46FAC0_C_DUMP: [u32; 7] = [3; 7];
pub const R622GZ_46FAC0_MAX: u32 = 9;

// ---- sub_47EFB0: 65-entry 0x1C-stride screen table; copy 5 dwords, merge flags ----
pub const R622GZ_47EFB0_TABLE_VA: u32 = 0x005B_3D44;
pub const R622GZ_47EFB0_ENTRY_STRIDE: u32 = 0x1C;
pub const R622GZ_47EFB0_ENTRY_COUNT: u32 = 65;
pub const R622GZ_47EFB0_NAME_OFF: u32 = 0x14;
pub const R622GZ_47EFB0_TABLE_SHA256: &str =
    "b9fdcfdcc7a5197506f1306eb1d02ea47be86b94a7ed018377beac57e1725e50";
pub const R622GZ_47EFB0_SAMPLES: [(&str, [u32; 5], u16); 8] = [
    (
        "gridtest",
        [
            0x0048_B650,
            0x0048_B680,
            0x0048_B630,
            0x0048_B700,
            0x0048_B6A0,
        ],
        0x21,
    ),
    ("options", [0, 0, 0x0047_EF50, 0, 0], 0x21),
    (
        "camera",
        [0x0047_15B0, 0, 0x0047_15D0, 0x0047_17C0, 0x0047_1760],
        0x01,
    ),
    ("pause", [0, 0, 0x0049_59E0, 0x0049_6060, 0x0049_5FF0], 0x00),
    (
        "credits",
        [0, 0, 0x0047_EC30, 0x0047_ED60, 0x0047_E9E0],
        0x41,
    ),
    (
        "trkinfo",
        [0, 0, 0x004A_6A50, 0x004A_6B00, 0x004A_69F0],
        0x03,
    ),
    (
        "present",
        [0x0050_6380, 0, 0x0050_63A0, 0x0050_6470, 0x0050_6450],
        0x13,
    ),
    ("car1", [0, 0, 0x0044_2370, 0x0044_2650, 0x0044_2480], 0x10),
];

// ---- sub_4DF7D0: 14 stores + return 0x4304; six dumps hold the exact values ----
pub const R622GZ_4DF7D0_STORES: [(u32, u32); 14] = [
    (0x0081_AB3C, 0x0000_0104),
    (0x0081_AB54, 0x0000_5804),
    (0x0081_AB58, 0x0000_5704),
    (0x0081_AB74, 0x0000_4E04),
    (0x0081_AB78, 0x0000_4A04),
    (0x0081_AB70, 0x0000_0F04),
    (0x0081_AB5C, 0x0000_3D04),
    (0x0081_AB68, 0x0000_3F04),
    (0x0081_AB6C, 0x0000_4004),
    (0x0081_AB64, 0x0000_4104),
    (0x0081_AB8C, 0x0000_4204),
    (0x0081_AB80, 0x0000_4304),
    (0x0081_AB88, 0x0000_4404),
    (0x0081_AB38, 0),
];
pub const R622GZ_4DF7D0_DUMP6: [u32; 14] = [
    0x0104, 0x5804, 0x5704, 0x4E04, 0x4A04, 0x0F04, 0x3D04, 0x3F04, 0x4004, 0x4104, 0x4204, 0x4304,
    0x4404, 0,
];
pub const R622GZ_4DF7D0_DIALOG_DUMP: [u32; 14] = [0; 14];
pub const R622GZ_4DF7D0_RET: u32 = 0x4304;

// ---- sub_5302B0: 2D byte scan; alpha at table[byte*4+3]; FF/0 => "saw FF" ----
pub const R622GZ_5302B0_TABLE_PTR_VA: u32 = 0x005C_2EB0;
pub const R622GZ_5302B0_TABLE_PTR_DUMP: [u32; 7] = [0x0089_A350; 7];
pub const R622GZ_5302B0_TABLE_ENTRIES: u32 = 256;
pub const R622GZ_5302B0_ALPHA_OFF: u32 = 3;
pub const R622GZ_5302B0_TABLE_SHA256: &str =
    "5f70bf18a086007016e948b04aed3b82103a36bea41755b6cddfaf10ace3c6ef";
pub const R622GZ_5302B0_FF: u8 = 0xFF;
pub const R622GZ_5302B0_RET_NONE: u32 = 0;
pub const R622GZ_5302B0_RET_SAW_FF: u32 = 1;
pub const R622GZ_5302B0_RET_BAD: u32 = 2;

// ---- sub_431490: seven 519300 registrations, last on the 0x853B90 queue ----
pub const R622GZ_431490_QUEUE_VA: u32 = 0x0085_3B94;
pub const R622GZ_431490_QUEUE_DUMP: [u32; 7] = [
    0x05C3_0878,
    0x032A_0878,
    0x0335_0878,
    0x032C_0878,
    0x032A_0878,
    0x0000_0000,
    0x0322_0878,
];
pub const R622GZ_431490_QUEUE2_VA: u32 = 0x0085_3B90;
pub const R622GZ_431490_QUEUE2_DUMP: [u32; 7] = [
    0x05C3_3A80,
    0x032A_3A80,
    0x0335_3A80,
    0x032C_3A80,
    0x032A_3A80,
    0x0000_0000,
    0x0322_3A80,
];
pub const R622GZ_431490_QUEUE_LOW16: u32 = 0x0878;
pub const R622GZ_431490_QUEUE2_LOW16: u32 = 0x3A80;
pub const R622GZ_431490_REGS: [(u32, u32, u8); 7] = [
    (0x0043_11F0, 50, 0),
    (0x0043_0E60, 6, 0),
    (0x0043_0ED0, 30, 0),
    (0x0043_10A0, 40, 0),
    (0x0043_0F90, 50, 0),
    (0x0043_1110, 30, 0),
    (0x0043_1180, 30, 1),
];
pub const R622GZ_431490_HANDLER_FIRST: [u8; 7] = [0x53, 0x52, 0x52, 0x52, 0x52, 0x52, 0x52];

// ---- sub_473360: slot in {0,1}, write 4 bytes at 0x370+4*slot, validate, commit ----
pub const R622GZ_473360_STATE_OFF: u32 = 0x370;
pub const R622GZ_473360_SLOT_COUNT: i32 = 2;
pub const R622GZ_473360_FAIL: i32 = -1;
pub const R622GZ_473360_OBJ0_PTR_DUMP: [u32; 7] = [
    0x052E_F880,
    0x0295_F880,
    0x02A0_F880,
    0x0297_F880,
    0x0295_F880,
    0x0295_F880,
    0x028D_F880,
];
pub const R622GZ_473360_OBJ0_STATE_DUMP: [u8; 4] = [0, 0, 0, 0];

mod tests {
    use super::*;

    fn r622gz_fnv64(data: &[u8]) -> u64 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn r622gz_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
        let end = off.checked_add(5)?;
        if code.get(off..end)?.first() != Some(&0xE8) {
            return None;
        }
        let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
        Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
    }

    #[test]
    fn r622gz_dump_code_table_matches_7_of_7_shapes() {
        assert_eq!(
            R622GZ_DUMPS,
            [
                "pairfinal",
                "gstatecheck",
                "gstatecheck2",
                "inputlive",
                "inputlive2",
                "dialog",
                "pause"
            ]
        );
        assert_eq!(R622GZ_NAMES.len(), 14);
        assert_eq!(R622GZ_EAS.len(), 14);
        assert_eq!(R622GZ_SIZES.len(), 14);
        assert_eq!(R622GZ_CODE_SHA256.len(), 14);
        assert_eq!(R622GZ_CODE_FNV64.len(), 14);
        assert_eq!(R622GZ_CODE.len(), 14);
        assert_eq!(R622GZ_DIRECT_CALLS.len(), 14);
        let mut calls = 0usize;
        for i in 0..14 {
            assert_eq!(
                R622GZ_CODE[i].len(),
                R622GZ_SIZES[i] as usize,
                "{}",
                R622GZ_NAMES[i]
            );
            assert_eq!(
                r622gz_fnv64(R622GZ_CODE[i]),
                R622GZ_CODE_FNV64[i],
                "{}",
                R622GZ_NAMES[i]
            );
            assert_eq!(R622GZ_CODE_SHA256[i].len(), 64);
            for &(off, target) in R622GZ_DIRECT_CALLS[i] {
                assert_eq!(
                    r622gz_call_target(R622GZ_CODE[i], R622GZ_EAS[i], off as usize),
                    Some(target),
                    "{} call +{}",
                    R622GZ_NAMES[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 32);
        assert_eq!(R622GZ_EAS[0], 0x0047_3B80);
        assert_eq!(R622GZ_SIZES[0], 159);
        assert_eq!(R622GZ_EAS[1], 0x004F_1630);
        assert_eq!(R622GZ_SIZES[1], 159);
        assert_eq!(R622GZ_EAS[2], 0x0048_A0D0);
        assert_eq!(R622GZ_SIZES[2], 160);
        assert_eq!(R622GZ_EAS[3], 0x0054_9AC4);
        assert_eq!(R622GZ_SIZES[3], 160);
        assert_eq!(R622GZ_EAS[4], 0x0049_AB30);
        assert_eq!(R622GZ_SIZES[4], 161);
        assert_eq!(R622GZ_EAS[5], 0x0056_7B50);
        assert_eq!(R622GZ_SIZES[5], 161);
        assert_eq!(R622GZ_EAS[6], 0x0047_5430);
        assert_eq!(R622GZ_SIZES[6], 163);
        assert_eq!(R622GZ_EAS[7], 0x0048_6A50);
        assert_eq!(R622GZ_SIZES[7], 163);
        assert_eq!(R622GZ_EAS[8], 0x0046_FAC0);
        assert_eq!(R622GZ_SIZES[8], 164);
        assert_eq!(R622GZ_EAS[9], 0x0047_EFB0);
        assert_eq!(R622GZ_SIZES[9], 164);
        assert_eq!(R622GZ_EAS[10], 0x004D_F7D0);
        assert_eq!(R622GZ_SIZES[10], 164);
        assert_eq!(R622GZ_EAS[11], 0x0053_02B0);
        assert_eq!(R622GZ_SIZES[11], 164);
        assert_eq!(R622GZ_EAS[12], 0x0043_1490);
        assert_eq!(R622GZ_SIZES[12], 165);
        assert_eq!(R622GZ_EAS[13], 0x0047_3360);
        assert_eq!(R622GZ_SIZES[13], 165);
        assert_eq!(R622GZ_SIZES.iter().map(|&s| s as u32).sum::<u32>(), 2272);
        assert_eq!(R622GZ_SIZES.iter().filter(|&&s| s == 159).count(), 2);
        assert_eq!(R622GZ_SIZES.iter().filter(|&&s| s == 160).count(), 2);
        assert_eq!(R622GZ_SIZES.iter().filter(|&&s| s == 161).count(), 2);
        assert_eq!(R622GZ_SIZES.iter().filter(|&&s| s == 163).count(), 2);
        assert_eq!(R622GZ_SIZES.iter().filter(|&&s| s == 164).count(), 4);
        assert_eq!(R622GZ_SIZES.iter().filter(|&&s| s == 165).count(), 2);
        assert_eq!(
            R622GZ_CODE_SHA256[0],
            "0cc3617766169ff2fd5bc6907a0888ca972acdc757bfc2d727475bf7d1bfdb2c"
        );
        assert_eq!(R622GZ_CODE_FNV64[0], 0xEBA1_8713_D1A7_3DE3);
        assert_eq!(
            R622GZ_CODE_SHA256[13],
            "8b83c3e0f652569fb3df80675da2f1aea12a77cca5914efe292563e49a715190"
        );
        assert_eq!(R622GZ_CODE_FNV64[13], 0x17BD_781C_8595_5D4A);
    }

    #[test]
    fn r622gz_473b80_gate_path_probe_and_qfs_extension() {
        assert_eq!(R622GZ_473B80_GATE_VA, 0x007C_3C18);
        assert_eq!(R622GZ_473B80_GATE_DUMP, [0u32; 7]);
        assert_eq!(R622GZ_473B80_DOT, 0x2E);
        assert_eq!(R622GZ_473B80_EXT_STR_VA, 0x0059_4506);
        assert_eq!(R622GZ_473B80_EXT_STR, &b"qfs\0"[..]);
        assert_eq!(R622GZ_473B80_FRAME, 0x110);
        assert_eq!(
            &R622GZ_CODE[0][0x0F..0x16],
            &[0x83, 0x3D, 0x18, 0x3C, 0x7C, 0x00, 0x00]
        );
        assert_eq!(&R622GZ_CODE[0][0x3F..0x44], &[0xBA, 0x2E, 0x00, 0x00, 0x00]);
        assert_eq!(&R622GZ_CODE[0][0x64..0x69], &[0xBE, 0x06, 0x45, 0x59, 0x00]);
        assert_eq!(
            &R622GZ_CODE[0][0x06..0x0C],
            &[0x81, 0xEC, 0x10, 0x01, 0x00, 0x00]
        );

        let run = |gate: u32, probe: u32, path: &str, before: bool, after: bool| -> (u32, String) {
            if gate != 0 {
                return (0, path.to_string());
            }
            if probe != 0 {
                return (0, path.to_string());
            }
            let dot = path.rfind('.').expect("caller passes a dotted path");
            if !before {
                return (1, path.to_string());
            }
            let newpath = format!("{}.qfs", &path[..dot]);
            if !after {
                return (1, newpath);
            }
            (0, newpath)
        };
        assert_eq!(run(1, 0, "car.bin", true, true), (0, "car.bin".to_string()));
        assert_eq!(run(0, 1, "car.bin", true, true), (0, "car.bin".to_string()));
        assert_eq!(
            run(0, 0, "car.bin", false, true),
            (1, "car.bin".to_string())
        );
        assert_eq!(run(0, 0, "car.bin", true, true), (0, "car.qfs".to_string()));
        assert_eq!(
            run(0, 0, "dir.v1/car.bin", true, false),
            (1, "dir.v1/car.qfs".to_string())
        );
    }

    #[test]
    fn r622gz_4f1630_contact_loop_and_128_tick_pump() {
        assert_eq!(R622GZ_4F1630_NOW_VA, 0x009E_6D54);
        assert_eq!(
            R622GZ_4F1630_NOW_DUMP,
            [0x0FE2, 0x0F78, 0x0F7A, 0x11AF, 0x11AF, 0x0918, 0x1650]
        );
        assert_eq!(R622GZ_4F1630_W50C_VA, 0x0082_650C);
        assert_eq!(R622GZ_4F1630_W50C_DUMP, [1u16; 7]);
        assert_eq!(R622GZ_4F1630_W568_VA, 0x0082_6568);
        assert_eq!(R622GZ_4F1630_W568_DUMP, [1u16; 7]);
        assert_eq!(R622GZ_4F1630_W56A_VA, 0x0082_656A);
        assert_eq!(R622GZ_4F1630_W56A_DUMP, [0u16; 7]);
        assert_eq!(R622GZ_4F1630_W56A_SET, 0xFFFE);
        assert_eq!(R622GZ_4F1630_W514_VA, 0x0082_6514);
        assert_eq!(R622GZ_4F1630_W514_DUMP, [0u32; 7]);
        assert_eq!(R622GZ_4F1630_W57C_VA, 0x0082_657C);
        assert_eq!(R622GZ_4F1630_W57C_DUMP, [0u32; 7]);
        assert_eq!(R622GZ_4F1630_W51C_VA, 0x0082_651C);
        assert_eq!(R622GZ_4F1630_W51C_DUMP, [0u32; 7]);
        assert_eq!(R622GZ_4F1630_W50E_VA, 0x0082_650E);
        assert_eq!(R622GZ_4F1630_W50E_DUMP, [0u16; 7]);
        assert_eq!(R622GZ_4F1630_MSG_VA, 0x0059_A378);
        assert_eq!(R622GZ_4F1630_MSG, &b"Contacting game host.\0"[..]);
        assert_eq!(R622GZ_4F1630_TIMEOUT, 128);
        assert_eq!(&R622GZ_CODE[1][0x1E..0x23], &[0xBB, 0xFE, 0xFF, 0xFF, 0xFF]);
        assert_eq!(
            &R622GZ_CODE[1][0x23..0x2A],
            &[0x66, 0x89, 0x15, 0x68, 0x65, 0x82, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[1][0x2A..0x31],
            &[0x66, 0x89, 0x1D, 0x6A, 0x65, 0x82, 0x00]
        );
        assert_eq!(&R622GZ_CODE[1][0x3A..0x3F], &[0xBA, 0x78, 0xA3, 0x59, 0x00]);
        assert_eq!(&R622GZ_CODE[1][0x49..0x4E], &[0xA1, 0x54, 0x6D, 0x9E, 0x00]);
        assert_eq!(
            &R622GZ_CODE[1][0x51..0x58],
            &[0x83, 0x3D, 0x14, 0x65, 0x82, 0x00, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[1][0x61..0x69],
            &[0x66, 0x83, 0x3D, 0x0E, 0x65, 0x82, 0x00, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[1][0x77..0x7D],
            &[0x81, 0xC2, 0x80, 0x00, 0x00, 0x00]
        );

        let run = |gate: bool,
                   word514: u32,
                   word50e: u16,
                   word57c: u32,
                   mut now: u32,
                   steps: &[(u32, u32)]|
         -> (u32, u32, u32, u32) {
            if !gate {
                return (0, 0, now, 0);
            }
            let mut last = now;
            let mut pumps = 0u32;
            let mut i = 0usize;
            loop {
                if word514 != 0 {
                    return (1, word57c, last, pumps);
                }
                let (t, cb) = steps[i];
                i += 1;
                now = t;
                if cb != 0 || word50e != 0 {
                    return (0, 0, last, pumps);
                }
                if now > last + R622GZ_4F1630_TIMEOUT {
                    pumps += 1;
                    last = now;
                }
                if i == steps.len() {
                    return (1, word57c, last, pumps);
                }
            }
        };
        assert_eq!(run(false, 1, 0, 9, 0xFE2, &[]), (0, 0, 0xFE2, 0));
        assert_eq!(run(true, 1, 0, 0xABCD, 0xFE2, &[]), (1, 0xABCD, 0xFE2, 0));
        assert_eq!(run(true, 0, 0, 0, 0xFE2, &[(0xFE2, 1)]), (0, 0, 0xFE2, 0));
        assert_eq!(run(true, 0, 1, 0, 0xFE2, &[(0xFE2, 0)]), (0, 0, 0xFE2, 0));
        for &now in R622GZ_4F1630_NOW_DUMP.iter() {
            assert_eq!(run(true, 0, 0, 0, now, &[(now + 128, 0)]), (1, 0, now, 0));
            assert_eq!(
                run(true, 0, 0, 0, now, &[(now + 129, 0)]),
                (1, 0, now + 129, 1)
            );
            assert_eq!(
                run(true, 0, 0, 0, now, &[(now + 129, 0), (now + 257, 0)]),
                (1, 0, now + 129, 1)
            );
            assert_eq!(
                run(true, 0, 0, 0, now, &[(now + 129, 0), (now + 258, 0)]),
                (1, 0, now + 258, 2)
            );
        }
    }

    #[test]
    fn r622gz_48a0d0_clamps_t_and_trunc_lerps_4_bytes() {
        assert_eq!(R622GZ_48A0D0_CHANNELS, 4);
        assert_eq!(R622GZ_48A0D0_TAU_MAX_BITS, 0x3F80_0000);
        assert_eq!(f32::from_bits(R622GZ_48A0D0_TAU_MAX_BITS), 1.0f32);
        assert_eq!(R622GZ_48A0D0_CHP_EA, 0x0054_6C28);
        assert_eq!(R622GZ_48A0D0_CHP_CODE.len(), 29);
        assert_eq!(&R622GZ_48A0D0_CHP_CODE[0x0C..0x0E], &[0x01, 0x1F]);
        assert_eq!(
            &R622GZ_48A0D0_CHP_CODE[0x0D..0x13],
            &[0x1F, 0xD9, 0x2C, 0x24, 0xD9, 0xFC]
        );
        assert_eq!(&R622GZ_CODE[2][0x07..0x0B], &[0xD9, 0xE8, 0xD9, 0xEE]);
        assert_eq!(&R622GZ_CODE[2][0x0B..0x0E], &[0xD9, 0x45, 0x0C]);
        assert_eq!(&R622GZ_CODE[2][0x7D..0x80], &[0xD8, 0x4D, 0x0C]);
        assert_eq!(&R622GZ_CODE[2][0x9D..0xA0], &[0xC2, 0x0C, 0x00]);

        let lerp4 = |t: f32, a: u32, b: u32| -> u32 {
            let t = if t < 0.0 {
                0.0
            } else if t > 1.0 {
                1.0
            } else {
                t
            };
            let mut out = 0u32;
            for i in 0..R622GZ_48A0D0_CHANNELS {
                let ai = ((a >> (8 * i)) & 0xFF) as u8;
                let bi = ((b >> (8 * i)) & 0xFF) as u8;
                let diff = bi as i32 - ai as i32;
                let v = (ai as f64 + (diff as f32 as f64) * (t as f64)).trunc() as i32;
                out |= ((v as u8) as u32) << (8 * i);
            }
            out
        };
        assert_eq!(lerp4(0.0, 0x1122_3344, 0x5566_7788), 0x1122_3344);
        assert_eq!(lerp4(1.0, 0x1122_3344, 0x5566_7788), 0x5566_7788);
        assert_eq!(lerp4(-3.0, 0x1122_3344, 0x5566_7788), 0x1122_3344);
        assert_eq!(lerp4(3.0, 0x1122_3344, 0x5566_7788), 0x5566_7788);
        assert_eq!(lerp4(0.5, 0x0000_0000, 0xFFFF_FFFF), 0x7F7F_7F7F);
        assert_eq!(lerp4(0.5, 0x1020_3040, 0x5060_7080), 0x3040_5060);
        assert_eq!(lerp4(0.5, 0x0000_0000, 0x0000_00FF), 0x0000_007F);
        assert_eq!(lerp4(1.0 / 3.0, 0x0000_0000, 0x0000_00FF), 0x0000_0055);
        assert_eq!(lerp4(0.999, 0x0000_0000, 0x0000_00FF), 0x0000_00FE);
        assert_eq!(lerp4(0.25, 0x0000_0064, 0x0000_00C8), 0x0000_007D);
        assert_eq!(lerp4(0.0, 0x0000_0000, 0x0000_00FF), 0);
    }

    #[test]
    fn r622gz_549ac4_flag_guard_and_teardown_call_order() {
        assert_eq!(R622GZ_549AC4_FLAG_VA, 0x009E_F370);
        assert_eq!(R622GZ_549AC4_FLAG_DUMP, [1u8; 7]);
        assert_eq!(R622GZ_549AC4_NOT_READY, -10);
        assert_eq!(
            R622GZ_549AC4_CB_VA,
            [
                0x009E_F3B0,
                0x009E_F3B4,
                0x009E_F3A8,
                0x009E_F3AC,
                0x009E_F3A4,
                0x009E_F3A0
            ]
        );
        for d in R622GZ_549AC4_CB_DUMP.iter() {
            assert_eq!(d, &[0, 0, 0, 0x0054_9CB0, 0, 0x0054_A8AC]);
        }
        assert_eq!(
            R622GZ_549AC4_CB_DUMP
                .iter()
                .flatten()
                .filter(|&&v| v != 0)
                .count(),
            14
        );
        assert_eq!(R622GZ_549AC4_TAG_VA, 0x009E_F380);
        assert!(R622GZ_549AC4_TAG_DUMP
            .iter()
            .all(|&p| p != 0 && (p & 0xFFFF) == R622GZ_549AC4_TAG_LOW16));
        assert_eq!(
            &R622GZ_CODE[3][0..7],
            &[0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00]
        );
        assert_eq!(&R622GZ_CODE[3][0x8F..0x94], &[0xB8, 0xF6, 0xFF, 0xFF, 0xFF]);
        assert_eq!(
            &R622GZ_CODE[3][0x95..0x9B],
            &[0xFF, 0x15, 0xB0, 0xF3, 0x9E, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[3][0x23..0x29],
            &[0xFF, 0x15, 0xB4, 0xF3, 0x9E, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[3][0x41..0x47],
            &[0xFF, 0x15, 0xAC, 0xF3, 0x9E, 0x00]
        );
        assert_eq!(&R622GZ_CODE[3][0x64..0x69], &[0xB8, 0xFF, 0xFF, 0xFF, 0xFF]);
        assert_eq!(
            &R622GZ_CODE[3][0x69..0x6F],
            &[0xFF, 0x15, 0xA0, 0xF3, 0x9E, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[3][0x7A..0x80],
            &[0xA1, 0x80, 0xF3, 0x9E, 0x00, 0x88]
        );
        assert_eq!(
            &R622GZ_CODE[3][0x7F..0x85],
            &[0x88, 0x1D, 0x70, 0xF3, 0x9E, 0x00]
        );

        let run = |flag: u8, cbs: [bool; 6], ret: i32| -> (i32, Vec<&'static str>, u8) {
            if flag == 0 {
                return (R622GZ_549AC4_NOT_READY, Vec::new(), 0);
            }
            let labels = ["b0", "b4", "a8", "ac", "a4"];
            let mut log = Vec::new();
            for i in 0..5 {
                if cbs[i] {
                    log.push(labels[i]);
                }
            }
            log.push("54AFF0");
            if cbs[5] {
                log.push("A0:-1");
            }
            log.push("54933C");
            log.push("555510");
            (ret, log, 0u8)
        };
        let dump_cfg = [false, false, false, true, false, true];
        let (ret, log, flag_after) = run(1, dump_cfg, 0x1234_5678);
        assert_eq!(ret, 0x1234_5678);
        assert_eq!(log, vec!["ac", "54AFF0", "A0:-1", "54933C", "555510"]);
        assert_eq!(flag_after, 0);
        let (ret0, log0, _) = run(0, [true; 6], 7);
        assert_eq!(ret0, -10);
        assert!(log0.is_empty());
        let (_, log_all, _) = run(1, [true; 6], 0);
        assert_eq!(
            log_all,
            vec!["b0", "b4", "a8", "ac", "a4", "54AFF0", "A0:-1", "54933C", "555510"]
        );
    }

    #[test]
    fn r622gz_49ab30_3x19_sweep_and_10_slot_word_clear() {
        assert_eq!(R622GZ_49AB30_OUTER, 3);
        assert_eq!(R622GZ_49AB30_INNER, 19);
        assert_eq!(R622GZ_49AB30_SLOTS, 10);
        assert_eq!(R622GZ_49AB30_RESET_ARG, 4);
        assert_eq!(R622GZ_49AB30_WORD_OFF, 0x320);
        assert_eq!(R622GZ_49AB30_OBJ_PTR_VA, 0x0072_B3EC);
        assert!(R622GZ_49AB30_OBJ_PTR_DUMP
            .iter()
            .all(|&p| p & 0xFFFF == 0xC0C4));
        assert_eq!(
            R622GZ_49AB30_OBJ_FIRST_DUMP,
            [5964, 5964, 5964, 5964, 5964, 6006, 6006]
        );
        assert_eq!(&R622GZ_CODE[4][0x0E..0x12], &[0x83, 0x7D, 0xF4, 0x03]);
        assert_eq!(&R622GZ_CODE[4][0x3C..0x40], &[0x83, 0x7D, 0xF0, 0x13]);
        assert_eq!(&R622GZ_CODE[4][0x75..0x79], &[0x83, 0x7D, 0xFC, 0x0A]);
        assert_eq!(&R622GZ_CODE[4][0x5E..0x63], &[0xB8, 0x04, 0x00, 0x00, 0x00]);
        assert_eq!(
            &R622GZ_CODE[4][0x57..0x5E],
            &[0xC7, 0x40, 0x04, 0x00, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[4][0x8F..0x98],
            &[0x66, 0xC7, 0x80, 0x20, 0x03, 0x00, 0x00, 0x00, 0x00]
        );

        let run = |slots: &[bool]| -> (u32, u32, u32, Vec<u16>) {
            let mut n_a680 = 0u32;
            let mut n_a940 = 0u32;
            let mut n_a50 = 0u32;
            let mut words = vec![0xFFFFu16; slots.len()];
            for _v3 in 0..R622GZ_49AB30_OUTER {
                for _i in 0..R622GZ_49AB30_INNER {
                    n_a680 += 1;
                    n_a940 += 1;
                    for j in 0..R622GZ_49AB30_SLOTS as usize {
                        n_a50 += 1;
                        if slots[j] {
                            words[j] = 0;
                        }
                    }
                }
            }
            (n_a680, n_a940, n_a50, words)
        };
        let all = run(&[true; 10]);
        assert_eq!((all.0, all.1, all.2), (57, 57, 570));
        assert!(all.3.iter().all(|&w| w == 0));
        let none = run(&[false; 10]);
        assert_eq!((none.0, none.1, none.2), (57, 57, 570));
        assert!(none.3.iter().all(|&w| w == 0xFFFF));
        let alt = run(&[
            true, false, true, false, true, false, true, false, true, false,
        ]);
        assert_eq!(alt.3.iter().filter(|&&w| w == 0).count(), 5);
        assert_eq!(alt.3.iter().filter(|&&w| w == 0xFFFF).count(), 5);
    }

    #[test]
    fn r622gz_567b50_slot_lookup_and_file_pointer_submit() {
        assert_eq!(R622GZ_567B50_BASE_VA, 0x005C_6244);
        assert_eq!(
            R622GZ_567B50_BASE_DUMP,
            [
                0x1BC2_0000,
                0x1BB5_0000,
                0x1BB5_0000,
                0x1BB6_0000,
                0x1BB4_0000,
                0x1BCA_0000,
                0x18F9_0000
            ]
        );
        assert_eq!(R622GZ_567B50_COUNT_VA, 0x005C_6240);
        assert_eq!(R622GZ_567B50_COUNT_DUMP, [64u32; 7]);
        assert_eq!(R622GZ_567B50_SLOT_STRIDE, 32);
        assert_eq!(R622GZ_567B50_INUSE_OFF, 0);
        assert_eq!(R622GZ_567B50_LOCK_OFF, 1);
        assert_eq!(R622GZ_567B50_HANDLE_OFF, 4);
        assert_eq!(R622GZ_567B50_BUSY_OFF, 0x14);
        assert_eq!(R622GZ_567B50_POS_OFF, 0x18);
        assert_eq!(R622GZ_567B50_ENTRY0_INUSE, [1u8; 7]);
        assert_eq!(R622GZ_567B50_ENTRY0_LOCK, [4u8; 7]);
        assert_eq!(
            R622GZ_567B50_ENTRY0_HANDLE,
            [0x0E68, 0x0DC8, 0x0DC8, 0x0DC8, 0x0DC8, 0x0DC4, 0x0E10]
        );
        assert_eq!(R622GZ_567B50_ENTRY0_F8, [5u32; 7]);
        assert_eq!(R622GZ_567B50_ENTRY0_F12, [0x4000u32; 7]);
        assert_eq!(R622GZ_567B50_ENTRY0_F16, [0xFFFF_FFFFu32; 7]);
        assert_eq!(R622GZ_567B50_ENTRY0_BUSY, [0u32; 7]);
        assert_eq!(
            R622GZ_567B50_ENTRY0_POS,
            [
                0x0006_8000,
                0x0006_4000,
                0x0006_4000,
                0x0007_E000,
                0x0007_E000,
                0x0009_6000,
                0x0006_C000
            ]
        );
        assert_eq!(R622GZ_567B50_LOCK_TABLE_VA, 0x00A1_12B0);
        assert!(R622GZ_567B50_LOCK_PTR_DUMP
            .iter()
            .all(|&p| p & 0xFFFF == 0x0E60));
        assert_eq!(R622GZ_567B50_LOCK_IDX, 4);
        assert_eq!(
            &R622GZ_CODE[5][0x07..0x0D],
            &[0x8B, 0x15, 0x44, 0x62, 0x5C, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[5][0x17..0x1D],
            &[0x3B, 0x1D, 0x40, 0x62, 0x5C, 0x00]
        );
        assert_eq!(&R622GZ_CODE[5][0x1F..0x22], &[0xC1, 0xE3, 0x05]);
        assert_eq!(&R622GZ_CODE[5][0x25..0x28], &[0x80, 0x3E, 0x00]);
        assert_eq!(&R622GZ_CODE[5][0x32..0x36], &[0x0F, 0xB6, 0x76, 0x01]);
        assert_eq!(&R622GZ_CODE[5][0x54..0x58], &[0x83, 0x78, 0x14, 0x00]);
        assert_eq!(&R622GZ_CODE[5][0x83..0x87], &[0x89, 0x44, 0x2B, 0x18]);
        assert_eq!(
            &R622GZ_CODE[5][0x3E..0x44],
            &[0xFF, 0x15, 0xF0, 0xF4, 0x58, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[5][0x46..0x4D],
            &[0x2E, 0xFF, 0x15, 0x40, 0xF6, 0x58, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[5][0x5E..0x65],
            &[0x2E, 0xFF, 0x15, 0x24, 0xF6, 0x58, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[5][0x76..0x7D],
            &[0x2E, 0xFF, 0x15, 0x3C, 0xF6, 0x58, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[5][0x8F..0x95],
            &[0xFF, 0x15, 0xD0, 0xF5, 0x58, 0x00]
        );

        let submit = |a1: i32,
                      base_ok: bool,
                      count: u32,
                      inuse: bool,
                      busy: bool,
                      eof_ok: bool,
                      pos0: u32,
                      a2: u32|
         -> (bool, u32) {
            if !base_ok {
                return (false, pos0);
            }
            if a1 >= 0 {
                return (false, pos0);
            }
            let v3 = (!a1) as u32;
            if v3 >= count {
                return (false, pos0);
            }
            if !inuse {
                return (false, pos0);
            }
            if busy {
                return (false, pos0);
            }
            (eof_ok, a2)
        };
        assert_eq!(
            submit(-1, true, 64, true, false, true, 0x68000, 0x1234),
            (true, 0x1234)
        );
        assert_eq!(
            submit(-1, true, 64, true, false, false, 0x68000, 0x1234),
            (false, 0x1234)
        );
        assert_eq!(
            submit(-1, true, 64, true, true, true, 0x68000, 0x1234),
            (false, 0x68000)
        );
        assert_eq!(submit(0, true, 64, true, false, true, 1, 2), (false, 1));
        assert_eq!(submit(-65, true, 64, true, false, true, 1, 2), (false, 1));
        assert_eq!(submit(-2, true, 64, false, false, true, 1, 2), (false, 1));
        assert_eq!(submit(-64, true, 64, true, false, true, 1, 2), (true, 2));
        assert_eq!(submit(-1, false, 64, true, false, true, 1, 2), (false, 1));
        assert_eq!((!(-1i32)) as u32, 0);
        assert_eq!((!(-2i32)) as u32, 1);
        assert_eq!((!(-64i32)) as u32, 63);
        assert_eq!((!(-65i32)) as u32, 64);
    }

    #[test]
    fn r622gz_475430_car_record_hash_fields_and_path_join() {
        assert_eq!(R622GZ_475430_CACHE_VA, 0x0068_A094);
        assert_eq!(R622GZ_475430_CACHE_SLOTS, 50);
        assert_eq!(R622GZ_475430_CACHE_NZ_DUMP, [23u32; 7]);
        assert_eq!(
            R622GZ_475430_OBJ0_PTR_DUMP,
            [
                0x052E_F880,
                0x0295_F880,
                0x02A0_F880,
                0x0297_F880,
                0x0295_F880,
                0x0295_F880,
                0x028D_F880
            ]
        );
        assert_eq!(R622GZ_475430_BUF_LEN, 300);
        assert_eq!(R622GZ_475430_FRAME, 0x138);
        assert_eq!(R622GZ_475430_TAG_OFF, 0x32C);
        assert_eq!(R622GZ_475430_DIGEST_OFF, 0x330);
        assert_eq!(R622GZ_475430_TAIL_OFF, 0x3AC);
        assert_eq!(R622GZ_475430_DIGEST_LEN, 16);
        assert_eq!(R622GZ_475430_OBJ0_TAG_DUMP, [8u32; 7]);
        assert_eq!(
            R622GZ_475430_OBJ0_DIGEST_DUMP,
            [
                0xA0, 0x83, 0x00, 0x7F, 0x05, 0x05, 0x05, 0x80, 0xD2, 0xD4, 0xC9, 0x4D, 0x64, 0x00,
                0x00, 0x7F
            ]
        );
        assert_eq!(
            R622GZ_475430_OBJ0_TAIL_DUMP,
            [
                0x66, 0x66, 0x66, 0x3F, 0x5A, 0x2D, 0x35, 0x3F, 0xC3, 0xF5, 0x18, 0x40, 0x00, 0x00,
                0x00, 0x00
            ]
        );
        assert_eq!(R622GZ_475430_BS_STR_VA, 0x0059_7A87);
        assert_eq!(R622GZ_475430_BS_STR, &b"\\\0"[..]);
        assert_eq!(R622GZ_475430_SUFFIX_STR, &b"car\0"[..]);
        assert_eq!(
            &R622GZ_CODE[6][0x08..0x0E],
            &[0x81, 0xEC, 0x38, 0x01, 0x00, 0x00]
        );
        assert_eq!(&R622GZ_CODE[6][0x6A..0x6F], &[0x05, 0xAC, 0x03, 0x00, 0x00]);
        assert_eq!(
            &R622GZ_CODE[6][0x81..0x87],
            &[0x81, 0xC2, 0x30, 0x03, 0x00, 0x00]
        );
        assert_eq!(&R622GZ_CODE[6][0x76..0x7B], &[0xBB, 0x10, 0x00, 0x00, 0x00]);
        assert_eq!(
            &R622GZ_CODE[6][0x92..0x98],
            &[0x89, 0x82, 0x2C, 0x03, 0x00, 0x00]
        );

        let join = |mut s: String, suffix: &str| -> String {
            if !s.ends_with('\\') {
                s.push('\\');
            }
            s.push_str(suffix);
            s
        };
        assert_eq!(join("Cars\\car".to_string(), "car"), "Cars\\car\\car");
        assert_eq!(join("Cars\\".to_string(), "car"), "Cars\\car");
        let mut digest = R622GZ_475430_OBJ0_DIGEST_DUMP;
        let tag = u32::from_le_bytes([digest[0], digest[1], digest[2], digest[3]]);
        assert_eq!(tag, 0x7F00_83A0);
        assert_ne!(tag, R622GZ_475430_OBJ0_TAG_DUMP[0]);
        digest[0] = 0;
        assert_eq!(digest[0], 0);
    }

    #[test]
    fn r622gz_486a50_basename_and_extension_strip() {
        assert_eq!(R622GZ_486A50_SEP, 0x5C);
        assert_eq!(R622GZ_486A50_DOT, 0x2E);
        assert_eq!(R622GZ_486A50_BUF_LEN, 256);
        assert_eq!(R622GZ_486A50_FRAME, 0x108);
        assert_eq!(&R622GZ_CODE[7][0x12..0x17], &[0xBA, 0x5C, 0x00, 0x00, 0x00]);
        assert_eq!(&R622GZ_CODE[7][0x3C..0x3E], &[0xB2, 0x2E]);
        assert_eq!(
            &R622GZ_CODE[7][0x06..0x0C],
            &[0x81, 0xEC, 0x08, 0x01, 0x00, 0x00]
        );
        assert_eq!(&R622GZ_CODE[7][0x76..0x79], &[0xC6, 0x06, 0x00]);

        let find_dot = |s: &[u8]| -> Option<usize> { s.iter().position(|&c| c == b'.') };
        assert_eq!(find_dot(b"save.gh"), Some(4));
        assert_eq!(find_dot(b"save"), None);
        let strip = |path: &str| -> String {
            let base = match path.rfind('\\') {
                Some(i) => &path[i + 1..],
                None => path,
            };
            let end = base.find('.').unwrap_or(base.len());
            base[..end].to_string()
        };
        assert_eq!(strip("C:\\NFS4\\Saves\\save.gh"), "save");
        assert_eq!(strip("save.bin"), "save");
        assert_eq!(strip("a.b\\c.d"), "c");
        assert_eq!(strip("dir.with.dots\\file"), "file");
    }

    #[test]
    fn r622gz_46fac0_advances_three_counters_to_pairwise_distinct() {
        assert_eq!(R622GZ_46FAC0_A_VA, 0x007C_3D10);
        assert_eq!(R622GZ_46FAC0_B_VA, 0x007C_3D14);
        assert_eq!(R622GZ_46FAC0_C_VA, 0x007C_3D18);
        assert_eq!(R622GZ_46FAC0_A_DUMP, [1u32; 7]);
        assert_eq!(R622GZ_46FAC0_B_DUMP, [2u32; 7]);
        assert_eq!(R622GZ_46FAC0_C_DUMP, [3u32; 7]);
        assert_eq!(R622GZ_46FAC0_MAX, 9);
        assert_eq!(&R622GZ_CODE[8][0x2A..0x2D], &[0x83, 0xFB, 0x09]);
        assert_eq!(&R622GZ_CODE[8][0x5D..0x60], &[0x83, 0xFB, 0x09]);
        assert_eq!(&R622GZ_CODE[8][0x90..0x93], &[0x83, 0xFB, 0x09]);
        assert_eq!(
            &R622GZ_CODE[8][0x06..0x0C],
            &[0x8B, 0x15, 0x14, 0x3D, 0x7C, 0x00]
        );
        assert_eq!(&R622GZ_CODE[8][0x0C..0x11], &[0xA1, 0x10, 0x3D, 0x7C, 0x00]);
        assert_eq!(
            &R622GZ_CODE[8][0x15..0x1B],
            &[0x3B, 0x05, 0x18, 0x3D, 0x7C, 0x00]
        );

        let run = |mut a: u32, mut b: u32, mut c: u32| -> (u32, u32, u32) {
            let mut guard = 0u32;
            while a == b || a == c {
                a += 1;
                if a > R622GZ_46FAC0_MAX {
                    a = 0;
                }
                guard += 1;
                assert!(guard < 100);
            }
            while b == a || b == c {
                b += 1;
                if b > R622GZ_46FAC0_MAX {
                    b = 0;
                }
                guard += 1;
                assert!(guard < 100);
            }
            while c == a || c == b {
                c += 1;
                if c > R622GZ_46FAC0_MAX {
                    c = 0;
                }
                guard += 1;
                assert!(guard < 100);
            }
            (a, b, c)
        };
        assert_eq!(run(1, 2, 3), (1, 2, 3));
        assert_eq!(run(0, 0, 0), (1, 2, 0));
        assert_eq!(run(9, 9, 9), (0, 1, 9));
        assert_eq!(run(8, 9, 8), (0, 9, 8));
        assert_eq!(run(9, 8, 9), (0, 8, 9));
        assert_eq!(run(5, 5, 9), (6, 5, 9));
        assert_eq!(run(0, 0, 9), (1, 0, 9));
        assert_eq!(run(0, 1, 0), (2, 1, 0));
        for &a in R622GZ_46FAC0_A_DUMP.iter() {
            let r = run(a, 2, 3);
            assert_eq!(r, (a, 2, 3));
            assert!(r.0 != r.1 && r.0 != r.2 && r.1 != r.2);
        }
    }

    #[test]
    fn r622gz_47efb0_table_match_copies_5_dwords_and_merges_flags() {
        assert_eq!(R622GZ_47EFB0_TABLE_VA, 0x005B_3D44);
        assert_eq!(R622GZ_47EFB0_ENTRY_STRIDE, 0x1C);
        assert_eq!(R622GZ_47EFB0_ENTRY_COUNT, 65);
        assert_eq!(R622GZ_47EFB0_NAME_OFF, 0x14);
        assert_eq!(R622GZ_47EFB0_TABLE_SHA256.len(), 64);
        assert_eq!(
            R622GZ_47EFB0_SAMPLES[0],
            (
                "gridtest",
                [
                    0x0048_B650,
                    0x0048_B680,
                    0x0048_B630,
                    0x0048_B700,
                    0x0048_B6A0
                ],
                0x21
            )
        );
        assert_eq!(R622GZ_47EFB0_SAMPLES[2].0, "camera");
        assert_eq!(R622GZ_47EFB0_SAMPLES[2].2, 0x01);
        assert_eq!(R622GZ_47EFB0_SAMPLES[3].2, 0x00);
        assert_eq!(R622GZ_47EFB0_SAMPLES[4].2, 0x41);
        assert_eq!(R622GZ_47EFB0_SAMPLES[5].2, 0x03);
        assert_eq!(R622GZ_47EFB0_SAMPLES[6].2, 0x13);
        assert_eq!(R622GZ_47EFB0_SAMPLES[7].2, 0x10);
        assert_eq!(
            &R622GZ_CODE[9][0x0A..0x11],
            &[0xC7, 0x45, 0xFC, 0x44, 0x3D, 0x5B, 0x00]
        );
        assert_eq!(&R622GZ_CODE[9][0x20..0x23], &[0x8B, 0x50, 0x14]);
        assert_eq!(&R622GZ_CODE[9][0x6F..0x73], &[0xF6, 0x40, 0x18, 0x01]);
        assert_eq!(&R622GZ_CODE[9][0x78..0x7C], &[0x80, 0x48, 0x1E, 0x04]);
        assert_eq!(&R622GZ_CODE[9][0x85..0x87], &[0x24, 0xF0]);
        assert_eq!(&R622GZ_CODE[9][0x8A..0x8E], &[0x66, 0x89, 0x42, 0x20]);
        assert_eq!(&R622GZ_CODE[9][0x96..0x9A], &[0x83, 0x45, 0xFC, 0x1C]);

        let run = |current: &str| -> Option<([u32; 5], u8, u16)> {
            for &(name, fields, flags) in R622GZ_47EFB0_SAMPLES.iter() {
                if name.eq_ignore_ascii_case(current) {
                    let mut tail = 0u8;
                    if flags & 1 != 0 {
                        tail |= 4;
                    }
                    return Some((fields, tail, flags & 0xF0));
                }
            }
            None
        };
        assert_eq!(run("gridtest"), Some((R622GZ_47EFB0_SAMPLES[0].1, 4, 0x20)));
        assert_eq!(run("GRIDTEST"), Some((R622GZ_47EFB0_SAMPLES[0].1, 4, 0x20)));
        assert_eq!(run("camera"), Some((R622GZ_47EFB0_SAMPLES[2].1, 4, 0x00)));
        assert_eq!(run("pause"), Some((R622GZ_47EFB0_SAMPLES[3].1, 0, 0x00)));
        assert_eq!(run("credits"), Some((R622GZ_47EFB0_SAMPLES[4].1, 4, 0x40)));
        assert_eq!(run("trkinfo"), Some((R622GZ_47EFB0_SAMPLES[5].1, 4, 0x00)));
        assert_eq!(run("present"), Some((R622GZ_47EFB0_SAMPLES[6].1, 4, 0x10)));
        assert_eq!(run("car1"), Some((R622GZ_47EFB0_SAMPLES[7].1, 0, 0x10)));
        assert_eq!(run("missing"), None);
    }

    #[test]
    fn r622gz_4df7d0_stores_14_globals_and_returns_0x4304() {
        assert_eq!(R622GZ_4DF7D0_STORES.len(), 14);
        assert_eq!(R622GZ_4DF7D0_RET, 0x4304);
        assert_eq!(R622GZ_4DF7D0_STORES[0], (0x0081_AB3C, 0x0104));
        assert_eq!(R622GZ_4DF7D0_STORES[1], (0x0081_AB54, 0x5804));
        assert_eq!(R622GZ_4DF7D0_STORES[5], (0x0081_AB70, 0x0F04));
        assert_eq!(R622GZ_4DF7D0_STORES[11], (0x0081_AB80, 0x4304));
        assert_eq!(R622GZ_4DF7D0_STORES[13], (0x0081_AB38, 0));
        let mut addrs = [0u32; 14];
        for (i, &(va, _)) in R622GZ_4DF7D0_STORES.iter().enumerate() {
            addrs[i] = va;
        }
        addrs.sort_unstable();
        for i in 1..14 {
            assert_ne!(addrs[i - 1], addrs[i]);
        }
        assert_eq!(
            R622GZ_4DF7D0_STORES
                .iter()
                .map(|&(_, v)| v)
                .collect::<Vec<_>>(),
            R622GZ_4DF7D0_DUMP6.to_vec()
        );
        assert_eq!(R622GZ_4DF7D0_DUMP6[11], R622GZ_4DF7D0_RET);
        assert_eq!(R622GZ_4DF7D0_DIALOG_DUMP, [0u32; 14]);
        assert_eq!(R622GZ_4DF7D0_DUMP6.iter().filter(|&&v| v == 0).count(), 1);
        assert_eq!(
            &R622GZ_CODE[10][0x08..0x0D],
            &[0xBA, 0x04, 0x01, 0x00, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[10][0x0D..0x12],
            &[0xB9, 0x04, 0x58, 0x00, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[10][0x12..0x17],
            &[0xBB, 0x04, 0x57, 0x00, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[10][0x17..0x1C],
            &[0xBE, 0x04, 0x4E, 0x00, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[10][0x1C..0x21],
            &[0xBF, 0x04, 0x4A, 0x00, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[10][0x21..0x26],
            &[0xB8, 0x04, 0x0F, 0x00, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[10][0x49..0x4E],
            &[0xBA, 0x04, 0x3D, 0x00, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[10][0x62..0x67],
            &[0xB8, 0x04, 0x43, 0x00, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[10][0x8A..0x8F],
            &[0xBA, 0x04, 0x44, 0x00, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[10][0x97..0x9D],
            &[0x89, 0x0D, 0x38, 0xAB, 0x81, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[10][0x44..0x49],
            &[0xA3, 0x70, 0xAB, 0x81, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[10][0x26..0x2C],
            &[0x89, 0x15, 0x3C, 0xAB, 0x81, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[10][0x2C..0x32],
            &[0x89, 0x0D, 0x54, 0xAB, 0x81, 0x00]
        );

        let mut buf = [0u32; 14];
        for (i, &(_, v)) in R622GZ_4DF7D0_STORES.iter().enumerate() {
            buf[i] = v;
        }
        assert_eq!(buf, R622GZ_4DF7D0_DUMP6);
        assert_eq!(buf[11], R622GZ_4DF7D0_RET);
    }

    #[test]
    fn r622gz_5302b0_two_dimensional_alpha_byte_scan() {
        assert_eq!(R622GZ_5302B0_TABLE_PTR_VA, 0x005C_2EB0);
        assert_eq!(R622GZ_5302B0_TABLE_PTR_DUMP, [0x0089_A350; 7]);
        assert_eq!(R622GZ_5302B0_TABLE_ENTRIES, 256);
        assert_eq!(R622GZ_5302B0_ALPHA_OFF, 3);
        assert_eq!(R622GZ_5302B0_TABLE_SHA256.len(), 64);
        assert_eq!(R622GZ_5302B0_FF, 0xFF);
        assert_eq!(R622GZ_5302B0_RET_NONE, 0);
        assert_eq!(R622GZ_5302B0_RET_SAW_FF, 1);
        assert_eq!(R622GZ_5302B0_RET_BAD, 2);
        assert_eq!(
            &R622GZ_CODE[11][0x14..0x1B],
            &[0x83, 0x3D, 0xB0, 0x2E, 0x5C, 0x00, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[11][0x1D..0x22],
            &[0xB8, 0x02, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R622GZ_CODE[11][0x57..0x5A], &[0x80, 0x38, 0xFF]);
        assert_eq!(&R622GZ_CODE[11][0x68..0x6B], &[0xC1, 0xE2, 0x02]);
        assert_eq!(&R622GZ_CODE[11][0x6D..0x70], &[0x8A, 0x70, 0x03]);
        assert_eq!(
            &R622GZ_CODE[11][0x84..0x89],
            &[0x3D, 0xFF, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[11][0x74..0x7B],
            &[0xC7, 0x45, 0xFC, 0x01, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R622GZ_CODE[11][0x94..0x97], &[0x8B, 0x45, 0xFC]);
        assert_eq!(
            &R622GZ_CODE[11][0x9B..0xA0],
            &[0xB8, 0x01, 0x00, 0x00, 0x00]
        );

        let scan = |input: &[u8], rows: u32, cols: u32, table: Option<&[u32; 256]>| -> u32 {
            let Some(table) = table else {
                return R622GZ_5302B0_RET_BAD;
            };
            let mut saw_ff = false;
            let mut p = 0usize;
            for _ in 0..rows {
                for _ in 0..cols {
                    let c = input[p] as usize;
                    p += 1;
                    if c != 0xFF {
                        let alpha = ((table[c] >> (8 * R622GZ_5302B0_ALPHA_OFF)) & 0xFF) as u8;
                        if alpha != 0 {
                            if alpha != 0xFF {
                                return R622GZ_5302B0_RET_BAD;
                            }
                        } else {
                            saw_ff = true;
                        }
                    } else {
                        saw_ff = true;
                    }
                }
            }
            if saw_ff {
                R622GZ_5302B0_RET_SAW_FF
            } else {
                R622GZ_5302B0_RET_NONE
            }
        };
        let zero = [0u32; 256];
        assert_eq!(scan(&[0xFF], 1, 1, Some(&zero)), 1);
        assert_eq!(scan(&[0], 1, 1, Some(&zero)), 1);
        assert_eq!(scan(&[], 0, 0, Some(&zero)), 0);
        assert_eq!(scan(&[0xFF, 0], 1, 2, Some(&zero)), 1);
        assert_eq!(scan(&[0xFF], 1, 1, None), 2);
        let mut t = [0u32; 256];
        t[5] = 0xFF00_0000;
        assert_eq!(scan(&[5], 1, 1, Some(&t)), 0);
        assert_eq!(scan(&[5, 5], 2, 1, Some(&t)), 0);
        assert_eq!(scan(&[5, 0xFF], 1, 2, Some(&t)), 1);
        t[5] = 0x0100_0000;
        assert_eq!(scan(&[5], 1, 1, Some(&t)), 2);
        assert_eq!(scan(&[0xFF, 5], 1, 2, Some(&t)), 2);
        t[5] = 0;
        assert_eq!(scan(&[5, 0xFF], 1, 2, Some(&t)), 1);
    }

    #[test]
    fn r622gz_431490_registers_seven_handlers_on_two_queues() {
        assert_eq!(R622GZ_431490_QUEUE_VA, 0x0085_3B94);
        assert_eq!(
            R622GZ_431490_QUEUE_DUMP,
            [
                0x05C3_0878,
                0x032A_0878,
                0x0335_0878,
                0x032C_0878,
                0x032A_0878,
                0,
                0x0322_0878
            ]
        );
        assert_eq!(R622GZ_431490_QUEUE2_VA, 0x0085_3B90);
        assert_eq!(
            R622GZ_431490_QUEUE2_DUMP,
            [
                0x05C3_3A80,
                0x032A_3A80,
                0x0335_3A80,
                0x032C_3A80,
                0x032A_3A80,
                0,
                0x0322_3A80
            ]
        );
        for i in 0..7 {
            if i != 5 {
                assert_eq!(
                    R622GZ_431490_QUEUE_DUMP[i] & 0xFFFF,
                    R622GZ_431490_QUEUE_LOW16
                );
                assert_eq!(
                    R622GZ_431490_QUEUE2_DUMP[i] & 0xFFFF,
                    R622GZ_431490_QUEUE2_LOW16
                );
            } else {
                assert_eq!(R622GZ_431490_QUEUE_DUMP[i], 0);
                assert_eq!(R622GZ_431490_QUEUE2_DUMP[i], 0);
            }
        }
        assert_eq!(R622GZ_431490_REGS.len(), 7);
        assert_eq!(
            R622GZ_431490_REGS.iter().map(|&(_, p, _)| p).sum::<u32>(),
            236
        );
        assert_eq!(
            R622GZ_431490_REGS
                .iter()
                .filter(|&&(_, _, q)| q == 0)
                .count(),
            6
        );
        assert_eq!(R622GZ_431490_REGS[6], (0x0043_1180, 30, 1));
        assert_eq!(
            R622GZ_431490_HANDLER_FIRST,
            [0x53, 0x52, 0x52, 0x52, 0x52, 0x52, 0x52]
        );
        assert_eq!(
            &R622GZ_CODE[12][0x06..0x0B],
            &[0xB9, 0x32, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[12][0x0B..0x10],
            &[0xBA, 0xF0, 0x11, 0x43, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[12][0x10..0x15],
            &[0xA1, 0x94, 0x3B, 0x85, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[12][0x21..0x26],
            &[0xBA, 0x60, 0x0E, 0x43, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[12][0x37..0x3C],
            &[0xBA, 0xD0, 0x0E, 0x43, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[12][0x4D..0x52],
            &[0xBA, 0xA0, 0x10, 0x43, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[12][0x63..0x68],
            &[0xBA, 0x90, 0x0F, 0x43, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[12][0x79..0x7E],
            &[0xBA, 0x10, 0x11, 0x43, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[12][0x8A..0x8F],
            &[0xB9, 0x1E, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[12][0x8F..0x94],
            &[0xBA, 0x80, 0x11, 0x43, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[12][0x94..0x99],
            &[0xA1, 0x90, 0x3B, 0x85, 0x00]
        );
        assert_eq!(
            R622GZ_CODE[12]
                .windows(5)
                .filter(|w| *w == &[0xA1, 0x94, 0x3B, 0x85, 0x00][..])
                .count(),
            6
        );

        let run = |q0: u32, q1: u32| -> (Vec<(u32, u32, u32, u32)>, u32) {
            let qs = [q0, q1];
            let mut log = Vec::new();
            let mut ret = 0u32;
            for &(handler, period, q) in R622GZ_431490_REGS.iter() {
                ret = handler.wrapping_add(period);
                log.push((qs[q as usize], handler, period, 0));
            }
            (log, ret)
        };
        let (log, ret) = run(R622GZ_431490_QUEUE_DUMP[0], R622GZ_431490_QUEUE2_DUMP[0]);
        assert_eq!(log.len(), 7);
        assert_eq!(log[0], (0x05C3_0878, 0x0043_11F0, 50, 0));
        assert_eq!(log[5], (0x05C3_0878, 0x0043_1110, 30, 0));
        assert_eq!(log[6], (0x05C3_3A80, 0x0043_1180, 30, 0));
        assert_eq!(ret, 0x0043_1180 + 30);
    }

    #[test]
    fn r622gz_473360_two_slots_four_bytes_then_validation_commit() {
        assert_eq!(R622GZ_473360_STATE_OFF, 0x370);
        assert_eq!(R622GZ_473360_SLOT_COUNT, 2);
        assert_eq!(R622GZ_473360_FAIL, -1);
        assert_eq!(R622GZ_473360_OBJ0_STATE_DUMP, [0u8; 4]);
        assert_eq!(R622GZ_473360_OBJ0_PTR_DUMP, R622GZ_475430_OBJ0_PTR_DUMP);
        assert_eq!(&R622GZ_CODE[13][0x1D..0x21], &[0x83, 0x7D, 0xEC, 0x00]);
        assert_eq!(&R622GZ_CODE[13][0x23..0x27], &[0x83, 0x7D, 0xEC, 0x01]);
        assert_eq!(
            &R622GZ_CODE[13][0x3C..0x42],
            &[0x88, 0x82, 0x70, 0x03, 0x00, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[13][0x50..0x56],
            &[0x88, 0x82, 0x71, 0x03, 0x00, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[13][0x64..0x6A],
            &[0x88, 0x82, 0x72, 0x03, 0x00, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[13][0x76..0x7C],
            &[0x88, 0x82, 0x73, 0x03, 0x00, 0x00]
        );
        assert_eq!(
            &R622GZ_CODE[13][0x29..0x2E],
            &[0xB8, 0xFF, 0xFF, 0xFF, 0xFF]
        );
        assert_eq!(
            &R622GZ_CODE[13][0x8D..0x92],
            &[0xB8, 0xFF, 0xFF, 0xFF, 0xFF]
        );
        assert_eq!(&R622GZ_CODE[13][0x95..0x98], &[0xC2, 0x08, 0x00]);
        assert_eq!(&R622GZ_CODE[13][0xA2..0xA5], &[0xC2, 0x08, 0x00]);

        let run = |slot: i32,
                   a3: u8,
                   a4: u8,
                   a5: u8,
                   a6: u8,
                   check_ret: i32,
                   mut buf: [u8; 4]|
         -> (i32, [u8; 4], bool) {
            if !(0..R622GZ_473360_SLOT_COUNT).contains(&slot) {
                return (R622GZ_473360_FAIL, buf, false);
            }
            let o = slot as usize * 4;
            let _ = o;
            buf[0] = a4;
            buf[1] = a3;
            buf[2] = a5;
            buf[3] = a6;
            if check_ret != 0 {
                return (R622GZ_473360_FAIL, buf, false);
            }
            (0, buf, true)
        };
        assert_eq!(run(-1, 1, 2, 3, 4, 0, [9; 4]), (-1, [9; 4], false));
        assert_eq!(run(2, 1, 2, 3, 4, 0, [9; 4]), (-1, [9; 4], false));
        assert_eq!(
            run(0, 0x11, 0x22, 0x33, 0x44, 0, [0; 4]),
            (0, [0x22, 0x11, 0x33, 0x44], true)
        );
        assert_eq!(
            run(1, 0x11, 0x22, 0x33, 0x44, 0, [0; 4]),
            (0, [0x22, 0x11, 0x33, 0x44], true)
        );
        assert_eq!(
            run(0, 0x11, 0x22, 0x33, 0x44, 5, [0; 4]),
            (-1, [0x22, 0x11, 0x33, 0x44], false)
        );
        let mut slot0 = R622GZ_473360_OBJ0_STATE_DUMP;
        let (rc, new, committed) = run(0, 1, 2, 3, 4, 0, slot0);
        assert_eq!(rc, 0);
        assert!(committed);
        slot0 = new;
        assert_eq!(slot0, [2, 1, 3, 4]);
        let mut slot1 = R622GZ_473360_OBJ0_STATE_DUMP;
        let (rc1, new1, _) = run(1, 1, 2, 3, 4, 0, slot1);
        assert_eq!(rc1, 0);
        slot1 = new1;
        assert_eq!(slot1, [2, 1, 3, 4]);
    }
}
