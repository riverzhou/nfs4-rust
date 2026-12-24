//! Round 612 Batch DS -- dump-numeric alignment of 28 tiny functions (45..49 B).
//!
//! Code bytes, call targets and observed globals come from the seven sparse
//! read-only dumps (`pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`,
//! `inputlive2`, `dialog`, `pause`) via `tools/research/dump_align_kit.py`,
//! which maps VAs through each `*.full.bin.ranges.json` sidecar.  No reference
//! image or perceptual metric is used.
//!
//! | EA | size | function | dump-disassembly semantics |
//! |---|---|---|---|
//! | 0x005116E0 | 45 | `sub_5116E0` | calls eight helpers in order: 0x46CF20, 0x534030, 0x5223C0, 0x539CE0, 0x4CE860, 0x528D20, 0x539940, 0x5239E0 |
//! | 0x0052A230 | 45 | `sub_52A230` | loop r=sub_52E0F0(a1); while r!=0: sub_52E200(a1,r); return r |
//! | 0x00537AF0 | 45 | `sub_537AF0` | forwards eax/edx/ecx/ebx plus pushed stack arg [ebp+8] to sub_537950; ret 4 pops it |
//! | 0x0054D5C0 | 45 | `sub_54D5C0` | scans dword_9E6CE0[0..8] for a1; zeroes the hit; returns index*4, or 32 on miss |
//! | 0x0054F3C0 | 45 | `sub_54F3C0` | calls DirectDrawCreate via thunk 0x58E89C(edx=a2, &out, 0); ++dword_9EDAC0; returns out |
//! | 0x0057C5C0 | 45 | `sub_57C5C0` | fills dword_A12FB0[(u8)i] = (double)(i8)i * dbl_5AB45C for i=-128..127; returns 128 |
//! | 0x0042E170 | 46 | `sub_42E170` | sub_42E1F0(eax=dword_5CF0B0, edx=5, ecx=((g<<7)-g)>>7, ebx=0, stack=0x40) -- g=100 gives ecx=99 |
//! | 0x00461B40 | 46 | `sub_461B40` | sub_461950(eax=a1, edx=a2, ecx=0x593B92 "main", ebx=0x593B97 "body", stack=0x593B8D "tail") |
//! | 0x00461B70 | 46 | `sub_461B70` | sub_461950(eax=a1, edx=a2, ecx=0x593BA3 ":Lmain", ebx=0x593BAA ":LB", stack=0x593B9C ":Ltail") |
//! | 0x004CEF40 | 46 | `sub_4CEF40` | returns 0x7CB0BC + 160*a1 + 32*a2 (float pointer: 40*a1 + 8*a2) |
//! | 0x004D0010 | 46 | `sub_4D0010` | if dword_7C4BEC != 1 && dword_7C4BE4 == 0: dword_7C3D80 = (dword_7C3D80 == 0) |
//! | 0x0043A620 | 47 | `sub_43A620` | sub_43C260(ecx=a2, edx=a1+8, eax=[a1+4], ebx=[a1]); then eax=a1, call rel32 at +0x24 (per-dump Frida trampoline -> static callee 0x539F80; normalized 7/7) |
//! | 0x00465D30 | 47 | `sub_465D30` | dword_6824B8 = a1; dword[a1+0x58] = 1; sub_546C10(eax=a1+0x5C, edx=0, ebx=0x28); returns a1+0x5C |
//! | 0x0047F150 | 47 | `sub_47F150` | word_5B476A[a1] = dx; word_5B4792[a1] = bx; returns ebx |
//! | 0x00487990 | 47 | `sub_487990` | returns 0x72753C + 276*(a1 - 0x95A) (69-dword records) |
//! | 0x0048E910 | 47 | `sub_48E910` | counts consecutive hits: find(a1, 0), find(a1, 1), ... until sub_48E800 returns -1 |
//! | 0x004CEF10 | 47 | `sub_4CEF10` | returns 0x7CB0BC + 0x10 + 160*a1 + 32*a2 (float pointer: 40*a1 + 4 + 8*a2) |
//! | 0x004DE4F0 | 47 | `sub_4DE4F0` | r=sub_4DE3C0(0, a1); if dword_7C4BEC == 1: return sub_4DE3C0(1, a1); else return r |
//! | 0x004EA5B0 | 47 | `sub_4EA5B0` | toggles dword_821898[a1]: result = (slot == 0); slot = result; returns result |
//! | 0x0054C0C0 | 47 | `sub_54C0C0` | out[0]=0, out[1]=a3; if a2 != 0: sub_54C0B0(a1, a2, &out, 0, 0x9E7F98); returns out[0] |
//! | 0x00412210 | 48 | `sub_412210` | returns ((byte[a1+0x69C] & 1) != 0) || ((byte[a1+0x69C] & 2) != 0) = (byte & 3) != 0 |
//! | 0x004B7080 | 48 | `sub_4B7080` | v2 = a1 != 0 ? dword_7C4B94 : dword_7C4B40; return sub_4727E0(v2, a2) |
//! | 0x00510D90 | 48 | `sub_510D90` | eax = dword_7C4BEC == 1 ? 0x853AB0 + 32*[a1+4] : 0x853A90; return sub_51A360(eax) |
//! | 0x00510DC0 | 48 | `sub_510DC0` | eax = dword_7C4BEC == 1 ? 0x853A30 + 32*[a1+4] : 0x853A10; return sub_51A360(eax) |
//! | 0x00521030 | 48 | `sub_521030` | if dword_7C4BE4 <= 1: 0x5BF26C=1, 0x5BF270=1; call 0x5239F0, 0x51CC50; return 0x521830(); else EAX untouched |
//! | 0x0041C620 | 49 | `sub_41C620` | switch(dword_7C4CE4): 10,11,12,14,15,16,18 -> 0; default -> 1 (jump table at 0x41C5F4) |
//! | 0x00451B30 | 49 | `sub_451B30` | returns (float)((double)dword_67EAC0[3*[a1+0x60]] * dbl_5934DB) |
//! | 0x00451B70 | 49 | `sub_451B70` | returns (float)((double)dword_67EAC4[3*[a1+0x60]] * dbl_5934E3) |

#![allow(dead_code)]

/// Dump order used by every `R612DS_*` per-dump array.
pub const R612DS_DUMPS: [&str; 7] = crate::common::DUMPS;

/// Entry EA, body size, and SHA-256/FNV-1a of the dumped code bytes.
/// All bodies are identical in 7/7 dumps except `sub_43A620` (call rel32 at +0x24).
pub const R612DS_EAS: [u32; 28] = [
    0x005116E0, 0x0052A230, 0x00537AF0, 0x0054D5C0, 0x0054F3C0, 0x0057C5C0, 0x0042E170, 0x00461B40,
    0x00461B70, 0x004CEF40, 0x004D0010, 0x0043A620, 0x00465D30, 0x0047F150, 0x00487990, 0x0048E910,
    0x004CEF10, 0x004DE4F0, 0x004EA5B0, 0x0054C0C0, 0x00412210, 0x004B7080, 0x00510D90, 0x00510DC0,
    0x00521030, 0x0041C620, 0x00451B30, 0x00451B70,
];

pub const R612DS_SIZES: [u16; 28] = [
    45, 45, 45, 45, 45, 45, 46, 46, 46, 46, 46, 47, 47, 47, 47, 47, 47, 47, 47, 47, 48, 48, 48, 48,
    48, 49, 49, 49,
];

pub const R612DS_CODE_SHA256: [&str; 28] = [
    "3affea7f5a326d9229cb7c6f4517efb39a8b00bb255d70cbc07142b12ec67eee",
    "71ba2fd8c1cd4edf882e387c44ec9c0df717c6bc328b752dc3b6ca0bcd49a487",
    "ba171f0c37a7420a0c44212c1004cc93f28c0ba326a0b073e131c36fd0236809",
    "1be84a6e7f3436328683d560a56f36885c8e0a05fac259f61535a621e20db4d3",
    "55b9f84f8317ce7317858bb4aabada80ed31f0f7549b73ac645be83b7d74dadb",
    "65d89d2fefce7c9e210cdb323eecc155d7249d922629fd90edfba14a382647f0",
    "ffb95a634ab360c53c07c72527c7d6612a9eb151682d386fd5f9c04aeec81ec9",
    "616e1f719ee49502bd7f2b1ca7f109dfb36bd9855241d1cba51c62af904511ef",
    "b43f1d85d45be294664bad5d4f0bbaf410b08a61e3e1452e1121216bbe679bb7",
    "4b4dc6f5e85c1cdb91e559f31590c6ad19bd0750e6f5c6498296377d994f5b3f",
    "4766498c685c154c759ca2d6341c8c110d4c39171df224c43d30ede54173f94e",
    "f2105ff4c3a65afb8809cfc289b892e9fb339f69ce935632f1647ed4f7de1a14",
    "8d1bd3289a7a94cdd068254d812ebf9f63f07d2302240a6438b27576a6fa113e",
    "c7e4934c022055bc7f198e6dc2d183e8bedd17fbeb4f042163827d2484ceb95f",
    "b96ec64c2880d3d9db19eef2ea561a724771ae1091231111476663c86a4c344e",
    "93a9f3fb72df2862532ddfb1eaee673c14e2d59bbf89277ca8d0820c16de3804",
    "dcfd8c63b6caad3b491a246e29d22e7363a9efaac74b41d217941cafc74d3578",
    "dd6b716159ec494026bfe6e3423c4b61ca3e540c5d4f33d023e63e6b7d4c7e43",
    "23785966722ed6bc7b92e5f0a1021f6303302f1c57e2dd0ddd096d9ff463d68a",
    "3d5c2a8ccc39278a2079825b9543cd9eff0f42514f64e4e49e69e22f22cbd042",
    "a7d9118f4c76a8056f79a7cfd9a849140d84aedd5edbe1303dbaf137319db1b1",
    "4994d26d6645ec4ca8391fcc71f1b2b8fb24246615a735474b0624cd20cd098b",
    "5222c306b6ebec9f0e26e62e967eaefb3e55c0f66150e5dcff72fc217e6537e6",
    "a6bb40f4ee01a6703d4ec042e9233eac9efac5357caa46fd12086a34be1f1d05",
    "4607aa299e5ff100a7259a1e4312de8f9944ef62135a4267dcae99472a7640f8",
    "0f7552c46820aef06d3d599fbda389fd906879d05a56ddd8a095d66f0babee63",
    "2a8ed6ca70541b0c45f8d6d211d6716c569ad5dbccc8b0e8762c8bb502df9925",
    "adfb5cc1d5c140ac4a901ce3cc50dba67342aa2cae93ed13657cc87bba948724",
];

pub const R612DS_CODE_FNV64: [u64; 28] = [
    0xFBF98CF1B65D2DE2,
    0x4981CB578C3BBF81,
    0xEA1C0B5268D710FE,
    0x7179B6C3DB88419A,
    0x07C0A64E9AC96DA3,
    0x922BBBBA22B31DCF,
    0xD326A16085412F22,
    0x9F984D957F1326B5,
    0x6FEA0AB035D5BB4E,
    0xD689A14101D24727,
    0x49252320700CBEBF,
    0xFB5CE154809AFD9D,
    0xE6C0979ABE78C803,
    0x49087B55917AA9C6,
    0x1105190A2C9EC901,
    0xA3758B40D52324A9,
    0x59186A2BE270084E,
    0x3FF27AB1F64E43B6,
    0x51D5818188ADB417,
    0xDF5902F1287EAFDB,
    0xB7947D3D26A8798C,
    0xF857E4634DB811B3,
    0x6AC7FE39543C316A,
    0x0C56C2B7F6D0685A,
    0xB3BDFE7E4C22047E,
    0x8919286F7CA4C2B8,
    0x202BFF491C7D6ACE,
    0x92F4DD779F23923A,
];

/// The dumped code bytes at each EA (`pairfinal`; identical in 7/7 except index 11).
pub const R612DS_CODE: [&[u8]; 28] = [
    &[
        0x55, 0x89, 0xE5, 0xE8, 0x38, 0xB8, 0xF5, 0xFF, 0xE8, 0x43, 0x29, 0x02, 0x00, 0xE8, 0xCE,
        0x0C, 0x01, 0x00, 0xE8, 0xE9, 0x85, 0x02, 0x00, 0xE8, 0x64, 0xD1, 0xFB, 0xFF, 0xE8, 0x1F,
        0x76, 0x01, 0x00, 0xE8, 0x3A, 0x82, 0x02, 0x00, 0xE8, 0xD5, 0x22, 0x01, 0x00, 0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0xE8, 0xAE,
        0x3E, 0x00, 0x00, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x0D, 0x8B, 0x55, 0xFC,
        0x8B, 0x45, 0xF8, 0xE8, 0xAA, 0x3F, 0x00, 0x00, 0xEB, 0xE2, 0x89, 0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x10, 0x89, 0x45, 0xF0, 0x89, 0x55, 0xF4, 0x89, 0x5D, 0xF8,
        0x89, 0x4D, 0xFC, 0x8B, 0x45, 0x08, 0x8B, 0x4D, 0xFC, 0x8B, 0x5D, 0xF8, 0x8B, 0x55, 0xF4,
        0x50, 0x8B, 0x45, 0xF0, 0xE8, 0x39, 0xFE, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0xC2, 0x04, 0x00,
    ],
    &[
        0x51, 0x52, 0x89, 0xC2, 0x8B, 0x0D, 0xE0, 0x6C, 0x9E, 0x00, 0x31, 0xC0, 0x39, 0xCA, 0x74,
        0x10, 0x83, 0xC0, 0x04, 0x83, 0xF8, 0x20, 0x7D, 0x12, 0x3B, 0x90, 0xE0, 0x6C, 0x9E, 0x00,
        0x75, 0xF0, 0x56, 0x31, 0xF6, 0x89, 0xB0, 0xE0, 0x6C, 0x9E, 0x00, 0x5E, 0x5A, 0x59, 0xC3,
    ],
    &[
        0x53, 0x51, 0x83, 0xEC, 0x04, 0x31, 0xC9, 0x51, 0x8D, 0x44, 0x24, 0x04, 0x50, 0x52, 0x89,
        0x4C, 0x24, 0x0C, 0xE8, 0xC5, 0xF4, 0x03, 0x00, 0x8B, 0x1D, 0xC0, 0xDA, 0x9E, 0x00, 0x43,
        0x8B, 0x04, 0x24, 0x89, 0x1D, 0xC0, 0xDA, 0x9E, 0x00, 0x83, 0xC4, 0x04, 0x59, 0x5B, 0xC3,
    ],
    &[
        0x83, 0xEC, 0x04, 0xB8, 0x80, 0xFF, 0xFF, 0xFF, 0xDD, 0x05, 0x5C, 0xB4, 0x5A, 0x00, 0x89,
        0x04, 0x24, 0x31, 0xD2, 0xDB, 0x04, 0x24, 0xD8, 0xC9, 0x88, 0xC2, 0x40, 0xD9, 0x1C, 0x95,
        0xB0, 0x2F, 0xA1, 0x00, 0x83, 0xF8, 0x7F, 0x7E, 0xE7, 0xDD, 0xD8, 0x83, 0xC4, 0x04, 0xC3,
    ],
    &[
        0x53, 0x51, 0x52, 0x55, 0x89, 0xE5, 0x8B, 0x15, 0x00, 0x3D, 0x7C, 0x00, 0x6A, 0x40, 0x89,
        0xD1, 0xA1, 0xB0, 0xF0, 0x5C, 0x00, 0xC1, 0xE1, 0x07, 0x31, 0xDB, 0x29, 0xD1, 0xBA, 0x05,
        0x00, 0x00, 0x00, 0xC1, 0xF9, 0x07, 0xE8, 0x57, 0x00, 0x00, 0x00, 0x5D, 0x5A, 0x59, 0x5B,
        0xC3,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B,
        0x55, 0xFC, 0x68, 0x8D, 0x3B, 0x59, 0x00, 0x8B, 0x45, 0xF8, 0xB9, 0x92, 0x3B, 0x59, 0x00,
        0xBB, 0x97, 0x3B, 0x59, 0x00, 0xE8, 0xE8, 0xFD, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x59, 0x5B,
        0xC3,
    ],
    &[
        0x53, 0x51, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B,
        0x55, 0xFC, 0x68, 0x9C, 0x3B, 0x59, 0x00, 0x8B, 0x45, 0xF8, 0xB9, 0xA3, 0x3B, 0x59, 0x00,
        0xBB, 0xAA, 0x3B, 0x59, 0x00, 0xE8, 0xB8, 0xFD, 0xFF, 0xFF, 0x89, 0xEC, 0x5D, 0x59, 0x5B,
        0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x55, 0xF8,
        0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xBA, 0xBC, 0xB0, 0x7C, 0x00, 0xC1,
        0xE0, 0x05, 0x01, 0xC2, 0x8B, 0x45, 0xFC, 0xC1, 0xE0, 0x05, 0x01, 0xD0, 0x89, 0xEC, 0x5D,
        0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00, 0x01, 0x74, 0x20, 0x83, 0x3D, 0xE4,
        0x4B, 0x7C, 0x00, 0x00, 0x75, 0x17, 0x83, 0x3D, 0x80, 0x3D, 0x7C, 0x00, 0x00, 0x75, 0x07,
        0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02, 0x31, 0xC0, 0xA3, 0x80, 0x3D, 0x7C, 0x00, 0x5D,
        0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B,
        0x18, 0x8B, 0x55, 0xFC, 0x83, 0xC2, 0x08, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x04, 0xE8, 0x1F,
        0x1C, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0xE8, 0xB7, 0x59, 0x63, 0x02, 0x89, 0xEC, 0x5D, 0x5A,
        0x5B, 0xC3,
    ],
    &[
        0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xA3,
        0xB8, 0x24, 0x68, 0x00, 0x83, 0xC0, 0x5C, 0xBB, 0x28, 0x00, 0x00, 0x00, 0x31, 0xD2, 0xC7,
        0x40, 0xFC, 0x01, 0x00, 0x00, 0x00, 0xE8, 0xB7, 0x0E, 0x0E, 0x00, 0x89, 0xEC, 0x5D, 0x5A,
        0x5B, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x89, 0x5D, 0xFC,
        0x8B, 0x55, 0xF4, 0x8B, 0x45, 0xF8, 0x66, 0x89, 0x04, 0x55, 0x6A, 0x47, 0x5B, 0x00, 0x8B,
        0x55, 0xF4, 0x8B, 0x45, 0xFC, 0x66, 0x89, 0x04, 0x55, 0x92, 0x47, 0x5B, 0x00, 0x89, 0xEC,
        0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0x81, 0xEA,
        0x5A, 0x09, 0x00, 0x00, 0x89, 0xD0, 0xC1, 0xE0, 0x04, 0x01, 0xD0, 0xC1, 0xE0, 0x02, 0x01,
        0xD0, 0xC1, 0xE0, 0x02, 0x05, 0x28, 0x75, 0x72, 0x00, 0x83, 0xC0, 0x14, 0x89, 0xEC, 0x5D,
        0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x31, 0xD2, 0x89, 0x55, 0xFC,
        0xEB, 0x06, 0x8B, 0x45, 0xFC, 0xFF, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0x8B, 0x45, 0xF8, 0xE8,
        0xCE, 0xFE, 0xFF, 0xFF, 0x83, 0xF8, 0xFF, 0x75, 0xEA, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D,
        0x5A, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x89, 0x55, 0xFC, 0x8B, 0x55, 0xF8,
        0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x01, 0xD0, 0xC1, 0xE0, 0x05, 0x05, 0xBC, 0xB0,
        0x7C, 0x00, 0x8B, 0x55, 0xFC, 0xC1, 0xE2, 0x05, 0x01, 0xD0, 0x83, 0xC0, 0x10, 0x89, 0xEC,
        0x5D, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x55, 0xFC, 0x31, 0xC0,
        0xE8, 0xBC, 0xFE, 0xFF, 0xFF, 0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00, 0x01, 0x75, 0x0D, 0x8B,
        0x55, 0xFC, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xE8, 0xA6, 0xFE, 0xFF, 0xFF, 0x89, 0xEC, 0x5D,
        0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x83, 0x3C,
        0x85, 0x98, 0x18, 0x82, 0x00, 0x00, 0x75, 0x07, 0xB8, 0x01, 0x00, 0x00, 0x00, 0xEB, 0x02,
        0x31, 0xC0, 0x8B, 0x55, 0xFC, 0x89, 0x04, 0x95, 0x98, 0x18, 0x82, 0x00, 0x89, 0xEC, 0x5D,
        0x5A, 0xC3,
    ],
    &[
        0x51, 0x83, 0xEC, 0x04, 0x31, 0xC9, 0x89, 0x0C, 0x24, 0x85, 0xD2, 0x75, 0x08, 0x8B, 0x04,
        0x24, 0x83, 0xC4, 0x04, 0x59, 0xC3, 0x53, 0x68, 0x98, 0x7F, 0x9E, 0x00, 0x8D, 0x4C, 0x24,
        0x08, 0x31, 0xDB, 0xE8, 0xCA, 0xFF, 0xFF, 0xFF, 0x5B, 0x8B, 0x04, 0x24, 0x83, 0xC4, 0x04,
        0x59, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0x9C,
        0x06, 0x00, 0x00, 0x01, 0x75, 0x0C, 0x8B, 0x45, 0xFC, 0xF6, 0x80, 0x9C, 0x06, 0x00, 0x00,
        0x02, 0x74, 0x09, 0xB8, 0x01, 0x00, 0x00, 0x00, 0x89, 0xEC, 0x5D, 0xC3, 0x31, 0xC0, 0x89,
        0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x0C, 0x89, 0x45, 0xF4, 0x89, 0x55, 0xF8, 0x83, 0x7D, 0xF4,
        0x00, 0x75, 0x07, 0xA1, 0x40, 0x4B, 0x7C, 0x00, 0xEB, 0x05, 0xA1, 0x94, 0x4B, 0x7C, 0x00,
        0x89, 0x45, 0xFC, 0x8B, 0x55, 0xF8, 0x8B, 0x45, 0xFC, 0xE8, 0x34, 0xB7, 0xFB, 0xFF, 0x89,
        0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00,
        0x01, 0x75, 0x10, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x04, 0xC1, 0xE0, 0x05, 0x05, 0xB0, 0x3A,
        0x85, 0x00, 0xEB, 0x05, 0xB8, 0x90, 0x3A, 0x85, 0x00, 0xE8, 0xA4, 0x95, 0x00, 0x00, 0x89,
        0xEC, 0x5D, 0xC3,
    ],
    &[
        0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x3D, 0xEC, 0x4B, 0x7C, 0x00,
        0x01, 0x75, 0x10, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x04, 0xC1, 0xE0, 0x05, 0x05, 0x30, 0x3A,
        0x85, 0x00, 0xEB, 0x05, 0xB8, 0x10, 0x3A, 0x85, 0x00, 0xE8, 0x74, 0x95, 0x00, 0x00, 0x89,
        0xEC, 0x5D, 0xC3,
    ],
    &[
        0x51, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0xE4, 0x4B, 0x7C, 0x00, 0x01, 0x7F, 0x20, 0xB9, 0x01,
        0x00, 0x00, 0x00, 0x89, 0x0D, 0x6C, 0xF2, 0x5B, 0x00, 0x89, 0x0D, 0x70, 0xF2, 0x5B, 0x00,
        0xE8, 0x9D, 0x29, 0x00, 0x00, 0xE8, 0xF8, 0xBB, 0xFF, 0xFF, 0xE8, 0xD3, 0x07, 0x00, 0x00,
        0x5D, 0x59, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0xA1, 0xE4, 0x4C, 0x7C, 0x00, 0x83, 0xE8, 0x0A,
        0x83, 0xF8, 0x08, 0x77, 0x0E, 0xFF, 0x24, 0x85, 0xF4, 0xC5, 0x41, 0x00, 0x31, 0xD2, 0x89,
        0x55, 0xFC, 0xEB, 0x07, 0xC7, 0x45, 0xFC, 0x01, 0x00, 0x00, 0x00, 0x8B, 0x45, 0xFC, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x50,
        0x60, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xDB, 0x04, 0x85, 0xC0, 0xEA,
        0x67, 0x00, 0xDC, 0x0D, 0xDB, 0x34, 0x59, 0x00, 0xD9, 0x5D, 0xFC, 0xD9, 0x45, 0xFC, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3,
    ],
    &[
        0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x08, 0x89, 0x45, 0xF8, 0x8B, 0x45, 0xF8, 0x8B, 0x50,
        0x60, 0x8D, 0x04, 0x95, 0x00, 0x00, 0x00, 0x00, 0x29, 0xD0, 0xDB, 0x04, 0x85, 0xC4, 0xEA,
        0x67, 0x00, 0xDC, 0x0D, 0xE3, 0x34, 0x59, 0x00, 0xD9, 0x5D, 0xFC, 0xD9, 0x45, 0xFC, 0x89,
        0xEC, 0x5D, 0x5A, 0xC3,
    ],
];

/// Direct `call rel32` instructions as `(offset-in-body, target)` (pairfinal bytes).
pub const R612DS_CALLS: [&[(u8, u32)]; 28] = [
    &[
        (3, 0x46CF20),
        (8, 0x534030),
        (13, 0x5223C0),
        (18, 0x539CE0),
        (23, 0x4CE860),
        (28, 0x528D20),
        (33, 0x539940),
        (38, 0x5239E0),
    ],
    &[(13, 0x52E0F0), (33, 0x52E200)],
    &[(34, 0x537950)],
    &[],
    &[(18, 0x58E89C)],
    &[],
    &[(36, 0x42E1F0)],
    &[(35, 0x461950)],
    &[(35, 0x461950)],
    &[],
    &[],
    &[(28, 0x43C260), (36, 0x2A70000)],
    &[(36, 0x546C10)],
    &[],
    &[],
    &[(29, 0x48E800)],
    &[],
    &[(15, 0x4DE3C0), (37, 0x4DE3C0)],
    &[],
    &[(33, 0x54C0B0)],
    &[],
    &[(39, 0x4727E0)],
    &[(39, 0x51A360)],
    &[(39, 0x51A360)],
    &[(30, 0x5239F0), (35, 0x51CC50), (40, 0x521830)],
    &[],
    &[],
    &[],
];

/// `sub_43A620` is the only target whose body differs across the seven dumps:
/// bytes +0x25..+0x28 are the rel32 of the `call` at +0x24, retargeted by a
/// Frida inline hook in each process.  Round 639: every one of the seven
/// target trampolines contains `... push eax; e8 <rel32>` whose call resolves
/// to the static callee 0x00539F80 (trampoline offset +17).  Restoring the
/// static rel32 `37 f9 0f 00` makes all seven 47-byte bodies byte-identical
/// to the static exe body pinned below.
pub const R612DS_43A620_PREFIX: [u8; 36] = [
    0x53, 0x52, 0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x8B, 0x18,
    0x8B, 0x55, 0xFC, 0x83, 0xC2, 0x08, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x04, 0xE8, 0x1F, 0x1C, 0x00,
    0x00, 0x8B, 0x45, 0xFC,
];

pub const R612DS_43A620_SUFFIX: [u8; 6] = [0x89, 0xEC, 0x5D, 0x5A, 0x5B, 0xC3];

pub const R612DS_43A620_CALL24_TARGETS: [u32; 7] = [
    0x02A70000, 0x06D90000, 0x0BBC0000, 0x07960000, 0x0BBB0000, 0x07090000, 0x06E30000,
];

/// Round 639: the four differing bytes are the rel32 at +0x25 of the call at
/// +0x24 (dump order).  `call_next = 0x43A620 + 0x29`.
pub const R612DS_43A620_PATCH_OFF: usize = 0x25;
pub const R612DS_43A620_REL32: [u32; 7] = [
    0x0263_59B7,
    0x0695_59B7,
    0x0B78_59B7,
    0x0752_59B7,
    0x0B77_59B7,
    0x06C5_59B7,
    0x069F_59B7,
];
/// Per-dump Frida trampoline reached by the patched call.  Each trampoline's
/// E8 call at +17 decodes to `R612DS_43A620_TRAMP_CALLEE`.
pub const R612DS_43A620_TRAMPOLINES: [u32; 7] = [
    0x02A7_0000,
    0x06D9_0000,
    0x0BBC_0000,
    0x0796_0000,
    0x0BBB_0000,
    0x0709_0000,
    0x06E3_0000,
];
pub const R612DS_43A620_TRAMP_CALL_OFF: usize = 17;
pub const R612DS_43A620_TRAMP_CALLEE: u32 = 0x0053_9F80;
/// Static exe body of the call at +0x24: `e8 37 f9 0f 00` -> 0x00539F80.
pub const R612DS_43A620_STATIC_REL32: u32 = 0x000F_F937;
pub const R612DS_43A620_STATIC_SHA256: &str =
    "671323966cf8cafce819640b63d3f210dcf735b6c39959ccf1c87af9c1b789ca";
pub const R612DS_43A620_STATIC_FNV64: u64 = 0x8459_A1EA_9176_1247;
pub const R612DS_43A620_NORMALIZED_DUMPS: usize = 7;

// ---------------------------------------------------------------------------
// Dump-observed globals (7 values in R612DS_DUMPS order).
// ---------------------------------------------------------------------------

pub const R612DS_7C3D00: [u32; 7] = [0x64, 0x64, 0x64, 0x64, 0x64, 0x61, 0x61];
pub const R612DS_5CF0B0: [u32; 7] = [0x2, 0x2, 0x2, 0x2, 0x2, 0xFFFFFFFF, 0x2];
pub const R612DS_7C4BEC: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DS_7C4BE4: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DS_7C3D80: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1];
pub const R612DS_6824B8: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DS_7C4B40: [u32; 7] = [0xA, 0xA, 0xA, 0xA, 0xA, 0xA, 0xA];
pub const R612DS_7C4B94: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DS_853A90: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DS_853AB0: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DS_853A10: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DS_853A30: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DS_5BF26C: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x1, 0x1];
pub const R612DS_5BF270: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x1, 0x0];
pub const R612DS_7C4CE4: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DS_58F4B0_IAT: [u32; 7] = [
    0x7398BED0, 0x73B1BED0, 0x73B1BED0, 0x73B1BED0, 0x73B1BED0, 0x73A2BED0, 0x73A2BED0,
];
pub const R612DS_9EDAC0: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R612DS_5AB45C_BITS: [u64; 7] = [
    0x4070000000000000,
    0x4070000000000000,
    0x4070000000000000,
    0x4070000000000000,
    0x4070000000000000,
    0x4070000000000000,
    0x4070000000000000,
];
pub const R612DS_5934DB_BITS: [u64; 7] = [
    0x3F847AE147AE147B,
    0x3F847AE147AE147B,
    0x3F847AE147AE147B,
    0x3F847AE147AE147B,
    0x3F847AE147AE147B,
    0x3F847AE147AE147B,
    0x3F847AE147AE147B,
];
pub const R612DS_5934E3_BITS: [u64; 7] = [
    0x3F847AE147AE147B,
    0x3F847AE147AE147B,
    0x3F847AE147AE147B,
    0x3F847AE147AE147B,
    0x3F847AE147AE147B,
    0x3F847AE147AE147B,
    0x3F847AE147AE147B,
];
pub const R612DS_9E6CE0: [[u32; 8]; 7] = [
    [0x459E10, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0x459E10, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0x459E10, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0x459E10, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0x459E10, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0x459E10, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
];
pub const R612DS_821898_HEAD: [[u32; 8]; 7] = [
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
    [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0],
];
pub const R612DS_9E7F98_HEAD: [[u32; 8]; 7] = [
    [
        0x0, 0x0, 0x712913B0, 0x71291430, 0x71221240, 0x71221200, 0x71291340, 0x71291D20,
    ],
    [
        0x0, 0x0, 0x734E1B10, 0x734E1B90, 0x73471240, 0x73471200, 0x734E1AA0, 0x734E2490,
    ],
    [
        0x0, 0x0, 0x734E1B10, 0x734E1B90, 0x73471240, 0x73471200, 0x734E1AA0, 0x734E2490,
    ],
    [
        0x0, 0x0, 0x734E1B10, 0x734E1B90, 0x73471240, 0x73471200, 0x734E1AA0, 0x734E2490,
    ],
    [
        0x0, 0x0, 0x734E1B10, 0x734E1B90, 0x73471240, 0x73471200, 0x734E1AA0, 0x734E2490,
    ],
    [
        0x0, 0x0, 0x73201120, 0x732011A0, 0x73191240, 0x73191200, 0x732010B0, 0x73201A90,
    ],
    [
        0x0, 0x0, 0x73201120, 0x732011A0, 0x73191240, 0x73191200, 0x732010B0, 0x73201A90,
    ],
];
pub const R612DS_72753C_HEAD: [[u32; 4]; 7] = [
    [0x20303436, 0x38342078, 0x20782030, 0x28203233],
    [0x20303436, 0x38342078, 0x20782030, 0x28203233],
    [0x20303436, 0x38342078, 0x20782030, 0x28203233],
    [0x20303436, 0x38342078, 0x20782030, 0x28203233],
    [0x20303436, 0x38342078, 0x20782030, 0x28203233],
    [0x20303436, 0x38342078, 0x20782030, 0x28203233],
    [0x20303436, 0x38342078, 0x20782030, 0x28203233],
];
pub const R612DS_67EAC0_HEAD: [[u32; 48]; 7] = [
    [
        0x1, 0x1A, 0x63, 0x1, 0x33, 0x63, 0x1, 0x11, 0x21, 0x1, 0x63, 0x63, 0x32, 0x4B, 0x63, 0x22,
        0x32, 0x42, 0x4B, 0x63, 0x63, 0x22, 0x32, 0x42, 0x43, 0x53, 0x63, 0x43, 0x53, 0x63, 0x43,
        0x53, 0x63, 0x1C18C0, 0x1C18C9, 0x1C18D6, 0x1C18DC, 0x1C18E6, 0x1C18F2, 0x1C18FB, 0x1C1903,
        0x1C1908, 0x1C1911, 0x1C191C, 0x1C1925, 0x0, 0x0, 0x0,
    ],
    [
        0x1, 0x1A, 0x63, 0x1, 0x33, 0x63, 0x1, 0x11, 0x21, 0x1, 0x63, 0x63, 0x32, 0x4B, 0x63, 0x22,
        0x32, 0x42, 0x4B, 0x63, 0x63, 0x22, 0x32, 0x42, 0x43, 0x53, 0x63, 0x43, 0x53, 0x63, 0x43,
        0x53, 0x63, 0x1E1668, 0x1E1671, 0x1E167E, 0x1E1684, 0x1E168E, 0x1E169A, 0x1E16A3, 0x1E16AB,
        0x1E16B0, 0x1E16B9, 0x1E16C4, 0x1E16CD, 0x0, 0x0, 0x0,
    ],
    [
        0x1, 0x1A, 0x63, 0x1, 0x33, 0x63, 0x1, 0x11, 0x21, 0x1, 0x63, 0x63, 0x32, 0x4B, 0x63, 0x22,
        0x32, 0x42, 0x4B, 0x63, 0x63, 0x22, 0x32, 0x42, 0x43, 0x53, 0x63, 0x43, 0x53, 0x63, 0x43,
        0x53, 0x63, 0x1E1668, 0x1E1671, 0x1E167E, 0x1E1684, 0x1E168E, 0x1E169A, 0x1E16A3, 0x1E16AB,
        0x1E16B0, 0x1E16B9, 0x1E16C4, 0x1E16CD, 0x0, 0x0, 0x0,
    ],
    [
        0x1, 0x1A, 0x63, 0x1, 0x33, 0x63, 0x1, 0x11, 0x21, 0x1, 0x63, 0x63, 0x32, 0x4B, 0x63, 0x22,
        0x32, 0x42, 0x4B, 0x63, 0x63, 0x22, 0x32, 0x42, 0x43, 0x53, 0x63, 0x43, 0x53, 0x63, 0x43,
        0x53, 0x63, 0x1F1650, 0x1F1659, 0x1F1666, 0x1F166C, 0x1F1676, 0x1F1682, 0x1F168B, 0x1F1693,
        0x1F1698, 0x1F16A1, 0x1F16AC, 0x1F16B5, 0x0, 0x0, 0x0,
    ],
    [
        0x1, 0x1A, 0x63, 0x1, 0x33, 0x63, 0x1, 0x11, 0x21, 0x1, 0x63, 0x63, 0x32, 0x4B, 0x63, 0x22,
        0x32, 0x42, 0x4B, 0x63, 0x63, 0x22, 0x32, 0x42, 0x43, 0x53, 0x63, 0x43, 0x53, 0x63, 0x43,
        0x53, 0x63, 0x1E1650, 0x1E1659, 0x1E1666, 0x1E166C, 0x1E1676, 0x1E1682, 0x1E168B, 0x1E1693,
        0x1E1698, 0x1E16A1, 0x1E16AC, 0x1E16B5, 0x0, 0x0, 0x0,
    ],
    [
        0x1, 0x1A, 0x63, 0x1, 0x33, 0x63, 0x1, 0x11, 0x21, 0x1, 0x63, 0x63, 0x32, 0x4B, 0x63, 0x22,
        0x32, 0x42, 0x4B, 0x63, 0x63, 0x22, 0x32, 0x42, 0x43, 0x53, 0x63, 0x43, 0x53, 0x63, 0x43,
        0x53, 0x63, 0x1F1580, 0x1F1589, 0x1F1596, 0x1F159C, 0x1F15A6, 0x1F15B2, 0x1F15BB, 0x1F15C3,
        0x1F15C8, 0x1F15D1, 0x1F15DC, 0x1F15E5, 0x0, 0x0, 0x0,
    ],
    [
        0x1, 0x1A, 0x63, 0x1, 0x33, 0x63, 0x1, 0x11, 0x21, 0x1, 0x63, 0x63, 0x32, 0x4B, 0x63, 0x22,
        0x32, 0x42, 0x4B, 0x63, 0x63, 0x22, 0x32, 0x42, 0x43, 0x53, 0x63, 0x43, 0x53, 0x63, 0x43,
        0x53, 0x63, 0x1E1590, 0x1E1599, 0x1E15A6, 0x1E15AC, 0x1E15B6, 0x1E15C2, 0x1E15CB, 0x1E15D3,
        0x1E15D8, 0x1E15E1, 0x1E15EC, 0x1E15F5, 0x0, 0x0, 0x0,
    ],
];
pub const R612DS_67EAC4_HEAD: [[u32; 48]; 7] = [
    [
        0x1A, 0x63, 0x1, 0x33, 0x63, 0x1, 0x11, 0x21, 0x1, 0x63, 0x63, 0x32, 0x4B, 0x63, 0x22,
        0x32, 0x42, 0x4B, 0x63, 0x63, 0x22, 0x32, 0x42, 0x43, 0x53, 0x63, 0x43, 0x53, 0x63, 0x43,
        0x53, 0x63, 0x1C18C0, 0x1C18C9, 0x1C18D6, 0x1C18DC, 0x1C18E6, 0x1C18F2, 0x1C18FB, 0x1C1903,
        0x1C1908, 0x1C1911, 0x1C191C, 0x1C1925, 0x0, 0x0, 0x0, 0x0,
    ],
    [
        0x1A, 0x63, 0x1, 0x33, 0x63, 0x1, 0x11, 0x21, 0x1, 0x63, 0x63, 0x32, 0x4B, 0x63, 0x22,
        0x32, 0x42, 0x4B, 0x63, 0x63, 0x22, 0x32, 0x42, 0x43, 0x53, 0x63, 0x43, 0x53, 0x63, 0x43,
        0x53, 0x63, 0x1E1668, 0x1E1671, 0x1E167E, 0x1E1684, 0x1E168E, 0x1E169A, 0x1E16A3, 0x1E16AB,
        0x1E16B0, 0x1E16B9, 0x1E16C4, 0x1E16CD, 0x0, 0x0, 0x0, 0x0,
    ],
    [
        0x1A, 0x63, 0x1, 0x33, 0x63, 0x1, 0x11, 0x21, 0x1, 0x63, 0x63, 0x32, 0x4B, 0x63, 0x22,
        0x32, 0x42, 0x4B, 0x63, 0x63, 0x22, 0x32, 0x42, 0x43, 0x53, 0x63, 0x43, 0x53, 0x63, 0x43,
        0x53, 0x63, 0x1E1668, 0x1E1671, 0x1E167E, 0x1E1684, 0x1E168E, 0x1E169A, 0x1E16A3, 0x1E16AB,
        0x1E16B0, 0x1E16B9, 0x1E16C4, 0x1E16CD, 0x0, 0x0, 0x0, 0x0,
    ],
    [
        0x1A, 0x63, 0x1, 0x33, 0x63, 0x1, 0x11, 0x21, 0x1, 0x63, 0x63, 0x32, 0x4B, 0x63, 0x22,
        0x32, 0x42, 0x4B, 0x63, 0x63, 0x22, 0x32, 0x42, 0x43, 0x53, 0x63, 0x43, 0x53, 0x63, 0x43,
        0x53, 0x63, 0x1F1650, 0x1F1659, 0x1F1666, 0x1F166C, 0x1F1676, 0x1F1682, 0x1F168B, 0x1F1693,
        0x1F1698, 0x1F16A1, 0x1F16AC, 0x1F16B5, 0x0, 0x0, 0x0, 0x0,
    ],
    [
        0x1A, 0x63, 0x1, 0x33, 0x63, 0x1, 0x11, 0x21, 0x1, 0x63, 0x63, 0x32, 0x4B, 0x63, 0x22,
        0x32, 0x42, 0x4B, 0x63, 0x63, 0x22, 0x32, 0x42, 0x43, 0x53, 0x63, 0x43, 0x53, 0x63, 0x43,
        0x53, 0x63, 0x1E1650, 0x1E1659, 0x1E1666, 0x1E166C, 0x1E1676, 0x1E1682, 0x1E168B, 0x1E1693,
        0x1E1698, 0x1E16A1, 0x1E16AC, 0x1E16B5, 0x0, 0x0, 0x0, 0x0,
    ],
    [
        0x1A, 0x63, 0x1, 0x33, 0x63, 0x1, 0x11, 0x21, 0x1, 0x63, 0x63, 0x32, 0x4B, 0x63, 0x22,
        0x32, 0x42, 0x4B, 0x63, 0x63, 0x22, 0x32, 0x42, 0x43, 0x53, 0x63, 0x43, 0x53, 0x63, 0x43,
        0x53, 0x63, 0x1F1580, 0x1F1589, 0x1F1596, 0x1F159C, 0x1F15A6, 0x1F15B2, 0x1F15BB, 0x1F15C3,
        0x1F15C8, 0x1F15D1, 0x1F15DC, 0x1F15E5, 0x0, 0x0, 0x0, 0x0,
    ],
    [
        0x1A, 0x63, 0x1, 0x33, 0x63, 0x1, 0x11, 0x21, 0x1, 0x63, 0x63, 0x32, 0x4B, 0x63, 0x22,
        0x32, 0x42, 0x4B, 0x63, 0x63, 0x22, 0x32, 0x42, 0x43, 0x53, 0x63, 0x43, 0x53, 0x63, 0x43,
        0x53, 0x63, 0x1E1590, 0x1E1599, 0x1E15A6, 0x1E15AC, 0x1E15B6, 0x1E15C2, 0x1E15CB, 0x1E15D3,
        0x1E15D8, 0x1E15E1, 0x1E15EC, 0x1E15F5, 0x0, 0x0, 0x0, 0x0,
    ],
];
pub const R612DS_41C5F4_JT: [[u32; 9]; 7] = [
    [
        0x41C63B, 0x41C63B, 0x41C63B, 0x41C642, 0x41C63B, 0x41C63B, 0x41C63B, 0x41C642, 0x41C63B,
    ],
    [
        0x41C63B, 0x41C63B, 0x41C63B, 0x41C642, 0x41C63B, 0x41C63B, 0x41C63B, 0x41C642, 0x41C63B,
    ],
    [
        0x41C63B, 0x41C63B, 0x41C63B, 0x41C642, 0x41C63B, 0x41C63B, 0x41C63B, 0x41C642, 0x41C63B,
    ],
    [
        0x41C63B, 0x41C63B, 0x41C63B, 0x41C642, 0x41C63B, 0x41C63B, 0x41C63B, 0x41C642, 0x41C63B,
    ],
    [
        0x41C63B, 0x41C63B, 0x41C63B, 0x41C642, 0x41C63B, 0x41C63B, 0x41C63B, 0x41C642, 0x41C63B,
    ],
    [
        0x41C63B, 0x41C63B, 0x41C63B, 0x41C642, 0x41C63B, 0x41C63B, 0x41C63B, 0x41C642, 0x41C63B,
    ],
    [
        0x41C63B, 0x41C63B, 0x41C63B, 0x41C642, 0x41C63B, 0x41C63B, 0x41C63B, 0x41C642, 0x41C63B,
    ],
];
pub const R612DS_A12FB0_HEAD_BITS: [[u32; 4]; 7] = [
    [0x00000000, 0x43800000, 0x44000000, 0x44400000],
    [0x00000000, 0x43800000, 0x44000000, 0x44400000],
    [0x00000000, 0x43800000, 0x44000000, 0x44400000],
    [0x00000000, 0x43800000, 0x44000000, 0x44400000],
    [0x00000000, 0x43800000, 0x44000000, 0x44400000],
    [0x00000000, 0x43800000, 0x44000000, 0x44400000],
    [0x00000000, 0x43800000, 0x44000000, 0x44400000],
];
pub const R612DS_7CB0BC_HEAD_BITS: [[u32; 8]; 7] = [
    [
        0x00000000, 0x3DCBFFCD, 0x3E22220C, 0x3E48664C, 0x00000000, 0x43BF0000, 0x43AB0000,
        0x443BC000,
    ],
    [
        0x00000000, 0x3DCBFFCD, 0x3E22220C, 0x3E48664C, 0x00000000, 0x43BF0000, 0x43AB0000,
        0x443BC000,
    ],
    [
        0x00000000, 0x3DCBFFCD, 0x3E22220C, 0x3E48664C, 0x00000000, 0x43BF0000, 0x43AB0000,
        0x443BC000,
    ],
    [
        0x00000000, 0x3DCBFFCD, 0x3E22220C, 0x3E48664C, 0x00000000, 0x43BF0000, 0x43AB0000,
        0x443BC000,
    ],
    [
        0x00000000, 0x3DCBFFCD, 0x3E22220C, 0x3E48664C, 0x00000000, 0x43BF0000, 0x43AB0000,
        0x443BC000,
    ],
    [
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000,
    ],
    [
        0x00000000, 0x3DCBFFCD, 0x3E22220C, 0x3E48664C, 0x00000000, 0x43BF0000, 0x43AB0000,
        0x443BC000,
    ],
];
pub const R612DS_7CB0BC_10_HEAD_BITS: [[u32; 4]; 7] = [
    [0x00000000, 0x43BF0000, 0x43AB0000, 0x443BC000],
    [0x00000000, 0x43BF0000, 0x43AB0000, 0x443BC000],
    [0x00000000, 0x43BF0000, 0x43AB0000, 0x443BC000],
    [0x00000000, 0x43BF0000, 0x43AB0000, 0x443BC000],
    [0x00000000, 0x43BF0000, 0x43AB0000, 0x443BC000],
    [0x00000000, 0x00000000, 0x00000000, 0x00000000],
    [0x00000000, 0x43BF0000, 0x43AB0000, 0x443BC000],
];
pub const R612DS_5B476A_HEAD: [[u16; 8]; 7] = [
    [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x0],
    [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x0],
    [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x0],
    [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x0],
    [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x0],
    [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x0],
    [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x0],
];
pub const R612DS_5B4792_HEAD: [[u16; 8]; 7] = [
    [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x0],
    [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x0],
    [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x0],
    [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x0],
    [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x0],
    [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x0],
    [0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x1, 0x0],
];

/// Import thunk at 0x58E89C: `jmp dword ptr [0x58F4B0]` (7/7).
pub const R612DS_THUNK_58E89C: [u8; 6] = [0xFF, 0x25, 0xB0, 0xF4, 0x58, 0x00];

/// String constants read at these VAs in all 7 dumps (NUL included).
pub const R612DS_STR_593B8D: &[u8] = b"tail\0";
pub const R612DS_STR_593B92: &[u8] = b"main\0";
pub const R612DS_STR_593B97: &[u8] = b"body\0";
pub const R612DS_STR_593B9C: &[u8] = b":Ltail\0";
pub const R612DS_STR_593BA3: &[u8] = b":Lmain\0";
pub const R612DS_STR_593BAA: &[u8] = b":LB\0";

/// Decode the `call rel32` target stored at `off` in a dumped body.
pub fn r612ds_call_target(code: &[u8], ea: u32, off: usize) -> Option<u32> {
    let end = off.checked_add(5)?;
    if code.get(off..end)?.first() != Some(&0xE8) {
        return None;
    }
    let rel = i32::from_le_bytes([code[off + 1], code[off + 2], code[off + 3], code[off + 4]]);
    Some(ea.wrapping_add(end as u32).wrapping_add(rel as u32))
}

// ===========================================================================
// Function bodies (EA order)
// ===========================================================================

/// `sub_5116E0` @ 0x005116E0: eight straight-line helper calls, then return.
pub fn r612ds_5116e0(mut call: impl FnMut(u32)) {
    for target in [
        0x0046_CF20u32,
        0x0053_4030,
        0x0052_23C0,
        0x0053_9CE0,
        0x004C_E860,
        0x0052_8D20,
        0x0053_9940,
        0x0052_39E0,
    ] {
        call(target);
    }
}

/// `sub_52A230` @ 0x0052A230: drain a producer until it returns 0.
pub fn r612ds_52a230(
    a1: u32,
    mut next: impl FnMut(u32) -> u32,
    mut consume: impl FnMut(u32, u32),
) -> u32 {
    loop {
        let r = next(a1);
        if r == 0 {
            return r;
        }
        consume(a1, r);
    }
}

/// `sub_537AF0` @ 0x00537AF0: five-argument thunk to `sub_537950`; `ret 4`
/// pops the pushed fifth argument.
pub fn r612ds_537af0(
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    callee: impl FnOnce(u32, u32, u32, u32, u32) -> i16,
) -> i16 {
    callee(a1, a2, a3, a4, a5)
}

/// `sub_54D5C0` @ 0x0054D5C0: find `a1` in `dword_9E6CE0[0..8]`, clear the
/// slot, and return its byte offset (`index * 4`); 32 when absent.
pub fn r612ds_54d5c0(a1: u32, slots: &mut [u32; 8]) -> u32 {
    let mut i = 0usize;
    while i < 8 {
        if a1 == slots[i] {
            slots[i] = 0;
            return (i * 4) as u32;
        }
        i += 1;
    }
    32
}

/// `sub_54F3C0` @ 0x0054F3C0: DirectDrawCreate(guid, &out, null) through the
/// 0x58E89C import thunk; increments dword_9EDAC0; returns the out pointer.
pub fn r612ds_54f3c0(
    guid: u32,
    mut create: impl FnMut(u32, &mut u32, u32) -> u32,
    counter: &mut u32,
) -> u32 {
    let mut out = 0u32;
    create(guid, &mut out, 0);
    *counter = counter.wrapping_add(1);
    out
}

/// `sub_57C5C0` @ 0x0057C5C0: fills `dword_A12FB0[(u8)i]` with
/// `(i8)i as f64 * scale` for i = -128..=127; returns 128.
pub fn r612ds_57c5c0(scale: f64, table: &mut [f32; 256]) -> i32 {
    let mut i = -128i32;
    loop {
        let idx = (i as u8) as usize;
        table[idx] = ((i as f64) * scale) as f32;
        i += 1;
        if i > 127 {
            return i;
        }
    }
}

/// `sub_42E170` @ 0x0042E170: `sub_42E1F0(eax=dword_5CF0B0, edx=5,
/// ecx=((dword_7C3D00 << 7) - dword_7C3D00) >> 7, ebx=0, stack=0x40)`.
pub fn r612ds_42e170(
    g_7c3d00: u32,
    g_5cf0b0: u32,
    callee: impl FnOnce(u32, u32, u32, u32, u32) -> i32,
) -> i32 {
    let ecx = ((g_7c3d00 << 7).wrapping_sub(g_7c3d00) as i32 >> 7) as u32;
    callee(g_5cf0b0, 5, ecx, 0, 0x40)
}

/// `sub_461B40` @ 0x00461B40: sub_461950(a1, a2, "main", "body", "tail").
pub fn r612ds_461b40(a1: u32, a2: u32, callee: impl FnOnce(u32, u32, u32, u32, u32)) {
    callee(a1, a2, 0x0059_3B92, 0x0059_3B97, 0x0059_3B8D);
}

/// `sub_461B70` @ 0x00461B70: sub_461950(a1, a2, ":Lmain", ":LB", ":Ltail").
pub fn r612ds_461b70(a1: u32, a2: u32, callee: impl FnOnce(u32, u32, u32, u32, u32)) {
    callee(a1, a2, 0x0059_3BA3, 0x0059_3BAA, 0x0059_3B9C);
}

/// `sub_4CEF40` @ 0x004CEF40: `&flt_7CB0BC[40*a1 + 8*a2]`.
pub fn r612ds_4cef40(a1: u32, a2: u32) -> u32 {
    0x007C_B0BCu32
        .wrapping_add(160u32.wrapping_mul(a1))
        .wrapping_add(32u32.wrapping_mul(a2))
}

/// `sub_4D0010` @ 0x004D0010: toggles dword_7C3D80 between 0 and 1 when
/// dword_7C4BEC != 1 and dword_7C4BE4 == 0; `None` = no store.
pub fn r612ds_4d0010(g_7c4bec: u32, g_7c4be4: u32, g_7c3d80: u32) -> Option<u32> {
    if g_7c4bec != 1 && g_7c4be4 == 0 {
        Some(u32::from(g_7c3d80 == 0))
    } else {
        None
    }
}

/// `sub_43A620` @ 0x0043A620: first call 0x43C260(ecx=a2, edx=a1+8,
/// eax=[a1+4], ebx=[a1]); then eax=a1 and the per-dump `call rel32` at +0x24.
pub fn r612ds_43a620(
    a1: u32,
    a2: u32,
    field0: u32,
    field4: u32,
    first: impl FnOnce(u32, u32, u32, u32),
    second: impl FnOnce(u32) -> i32,
) -> i32 {
    first(a2, a1.wrapping_add(8), field4, field0);
    second(a1)
}

/// `sub_465D30` @ 0x00465D30: stores dword_6824B8 = a1, dword[a1+0x58] = 1,
/// fills 0x28 bytes at a1+0x5C with zero via sub_546C10, returns a1+0x5C.
pub fn r612ds_465d30(
    a1: u32,
    g_6824b8: &mut u32,
    set_field: impl FnOnce(u32, u32),
    fill: impl FnOnce(u32, u32, u32),
) -> u32 {
    *g_6824b8 = a1;
    set_field(a1.wrapping_add(0x58), 1);
    let ptr = a1.wrapping_add(0x5C);
    fill(ptr, 0, 0x28);
    ptr
}

/// `sub_47F150` @ 0x0047F150: word_5B476A[a1] = dx; word_5B4792[a1] = bx;
/// returns ebx (a3).
pub fn r612ds_47f150(a1: u32, dx: u16, bx: u32, t1: &mut [u16], t2: &mut [u16]) -> u32 {
    t1[a1 as usize] = dx;
    t2[a1 as usize] = bx as u16;
    bx
}

/// `sub_487990` @ 0x00487990: `&dword_727528[69*a1 - 165181]`.
pub fn r612ds_487990(a1: u32) -> u32 {
    let d = a1.wrapping_sub(0x95A);
    0x0072_7528u32
        .wrapping_add(276u32.wrapping_mul(d))
        .wrapping_add(0x14)
}

/// `sub_48E910` @ 0x0048E910: counts consecutive non-(-1) results of
/// `sub_48E800(a1, start, ecx)` with start = 0, 1, 2, ...
pub fn r612ds_48e910(mut find: impl FnMut(u32, u32) -> i32) -> u32 {
    let mut count = 0u32;
    loop {
        if find(0, count) == -1 {
            return count;
        }
        count += 1;
    }
}

/// `sub_4CEF10` @ 0x004CEF10: `&flt_7CB0BC[40*a1 + 4 + 8*a2]`.
pub fn r612ds_4cef10(a1: u32, a2: u32) -> u32 {
    0x007C_B0BCu32
        .wrapping_add(160u32.wrapping_mul(a1))
        .wrapping_add(32u32.wrapping_mul(a2))
        .wrapping_add(0x10)
}

/// `sub_4DE4F0` @ 0x004DE4F0: always calls sub_4DE3C0(0, a1); when
/// dword_7C4BEC == 1 returns sub_4DE3C0(1, a1) instead of the first result.
pub fn r612ds_4de4f0(a1: u32, g_7c4bec: u32, mut callee: impl FnMut(u32, u32) -> i32) -> i32 {
    let result = callee(0, a1);
    if g_7c4bec == 1 {
        callee(1, a1)
    } else {
        result
    }
}

/// `sub_4EA5B0` @ 0x004EA5B0: toggles dword_821898[a1] between 0 and 1.
pub fn r612ds_4ea5b0(a1: u32, slots: &mut [u32]) -> u32 {
    let idx = a1 as usize;
    let result = u32::from(slots[idx] == 0);
    slots[idx] = result;
    result
}

/// `sub_54C0C0` @ 0x0054C0C0: out = [0, a3]; if a2 != null calls
/// sub_54C0B0(a1, a2, &out, 0, 0x9E7F98); returns out[0].
pub fn r612ds_54c0c0(
    a1: u32,
    a2: u32,
    a3: u32,
    out: &mut [u32; 2],
    callee: impl FnOnce(u32, u32, &mut [u32; 2], u32, u32),
) -> u32 {
    out[0] = 0;
    out[1] = a3;
    if a2 != 0 {
        callee(a1, a2, out, 0, 0x009E_7F98);
    }
    out[0]
}

/// `sub_412210` @ 0x00412210: `(byte[a1+0x69C] & 3) != 0`.
pub fn r612ds_412210(flag: u8) -> bool {
    (flag & 1) != 0 || (flag & 2) != 0
}

/// `sub_4B7080` @ 0x004B7080: picks dword_7C4B94 (a1 != 0) or
/// dword_7C4B40 (a1 == 0), then tail-calls sub_4727E0(v2, a2).
pub fn r612ds_4b7080(
    a1: u32,
    a2: u32,
    g_7c4b40: u32,
    g_7c4b94: u32,
    callee: impl FnOnce(u32, u32) -> u8,
) -> u8 {
    let v2 = if a1 != 0 { g_7c4b94 } else { g_7c4b40 };
    callee(v2, a2)
}

/// `sub_510D90` @ 0x00510D90: eax = dword_7C4BEC == 1 ? 0x853AB0 +
/// 32*dword[a1+4] : 0x853A90; returns sub_51A360(eax).
pub fn r612ds_510d90(field4: u32, g_7c4bec: u32, callee: impl FnOnce(u32) -> i32) -> i32 {
    let eax = if g_7c4bec == 1 {
        0x0085_3AB0u32.wrapping_add(32u32.wrapping_mul(field4))
    } else {
        0x0085_3A90
    };
    callee(eax)
}

/// `sub_510DC0` @ 0x00510DC0: eax = dword_7C4BEC == 1 ? 0x853A30 +
/// 32*dword[a1+4] : 0x853A10; returns sub_51A360(eax).
pub fn r612ds_510dc0(field4: u32, g_7c4bec: u32, callee: impl FnOnce(u32) -> i32) -> i32 {
    let eax = if g_7c4bec == 1 {
        0x0085_3A30u32.wrapping_add(32u32.wrapping_mul(field4))
    } else {
        0x0085_3A10
    };
    callee(eax)
}

/// `sub_521030` @ 0x00521030: when dword_7C4BE4 <= 1 sets 0x5BF26C and
/// 0x5BF270 to 1, calls 0x5239F0, 0x51CC50 and returns 0x521830(); else no-op.
pub fn r612ds_521030(
    g_7c4be4: i32,
    g_5bf26c: &mut u32,
    g_5bf270: &mut u32,
    mut callee: impl FnMut(u32) -> i32,
) -> Option<i32> {
    if g_7c4be4 <= 1 {
        *g_5bf26c = 1;
        *g_5bf270 = 1;
        callee(0x0052_39F0);
        callee(0x0051_CC50);
        Some(callee(0x0052_1830))
    } else {
        None
    }
}

/// `sub_41C620` @ 0x0041C620: switch on dword_7C4CE4 via jump table
/// 0x41C5F4: 10,11,12,14,15,16,18 -> 0; default -> 1.
pub fn r612ds_41c620(selector: u32) -> u32 {
    match selector {
        10 | 11 | 12 | 14 | 15 | 16 | 18 => 0,
        _ => 1,
    }
}

/// `sub_451B30` @ 0x00451B30: (float)((double)dword_67EAC0[3*index] * scale).
pub fn r612ds_451b30(index: u32, table: &[i32], scale: f64) -> f32 {
    ((table[(3 * index) as usize] as f64) * scale) as f32
}

/// `sub_451B70` @ 0x00451B70: (float)((double)dword_67EAC4[3*index] * scale).
pub fn r612ds_451b70(index: u32, table: &[i32], scale: f64) -> f32 {
    ((table[(3 * index) as usize] as f64) * scale) as f32
}

// ===========================================================================
// Tests
// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    fn fnv1a64(bytes: &[u8]) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        for &b in bytes {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h
    }

    fn f32_at(row: &[u32; 8], i: usize) -> f32 {
        f32::from_bits(row[i])
    }

    #[test]
    fn r612ds_code_bytes_call_targets_and_hashes_match_dump() {
        assert_eq!(R612DS_EAS.len(), 28);
        assert_eq!(R612DS_SIZES.len(), 28);
        assert_eq!(R612DS_CODE.len(), 28);
        assert_eq!(R612DS_CALLS.len(), 28);
        assert_eq!(R612DS_EAS[0], 0x0051_16E0);
        assert_eq!(R612DS_SIZES[0], 45);
        assert_eq!(R612DS_EAS[27], 0x0045_1B70);
        assert_eq!(R612DS_SIZES[27], 49);
        let mut calls = 0usize;
        for i in 0..28 {
            assert_eq!(
                R612DS_CODE[i].len(),
                R612DS_SIZES[i] as usize,
                "EA {:#x}",
                R612DS_EAS[i]
            );
            assert_eq!(
                fnv1a64(R612DS_CODE[i]),
                R612DS_CODE_FNV64[i],
                "EA {:#x}",
                R612DS_EAS[i]
            );
            for &(off, target) in R612DS_CALLS[i] {
                assert_eq!(
                    r612ds_call_target(R612DS_CODE[i], R612DS_EAS[i], off as usize),
                    Some(target),
                    "EA {:#x} call at +{}",
                    R612DS_EAS[i],
                    off
                );
                calls += 1;
            }
        }
        assert_eq!(calls, 28);
        assert_eq!(R612DS_CODE_SHA256[0].len(), 64);
        assert_eq!(
            R612DS_CODE_SHA256[0],
            "3affea7f5a326d9229cb7c6f4517efb39a8b00bb255d70cbc07142b12ec67eee"
        );
    }

    #[test]
    fn r612ds_5116e0_calls_eight_helpers_in_order() {
        let mut seen = Vec::new();
        r612ds_5116e0(|t| seen.push(t));
        assert_eq!(
            seen,
            [
                0x0046_CF20u32,
                0x0053_4030,
                0x0052_23C0,
                0x0053_9CE0,
                0x004C_E860,
                0x0052_8D20,
                0x0053_9940,
                0x0052_39E0
            ]
        );
    }

    #[test]
    fn r612ds_52a230_drains_until_producer_returns_zero() {
        let mut answers = [7u32, 9, 0].into_iter();
        let mut consumed = Vec::new();
        let r = r612ds_52a230(
            0x1234,
            |_| answers.next().unwrap(),
            |a, v| consumed.push((a, v)),
        );
        assert_eq!(r, 0);
        assert_eq!(consumed, [(0x1234, 7), (0x1234, 9)]);
        let mut none = [0u32].into_iter();
        let mut never = |_: u32, _: u32| panic!("must not consume when first result is 0");
        assert_eq!(
            r612ds_52a230(0x1234, |_| none.next().unwrap(), &mut never),
            0
        );
    }

    #[test]
    fn r612ds_537af0_forwards_five_args_and_ret4() {
        let mut got = (0u32, 0u32, 0u32, 0u32, 0u32);
        let r = r612ds_537af0(1, 2, 3, 4, 5, |a, b, c, d, e| {
            got = (a, b, c, d, e);
            0x1234
        });
        assert_eq!(got, (1, 2, 3, 4, 5));
        assert_eq!(r, 0x1234);
        assert_eq!(&R612DS_CODE[2][42..45], &[0xC2, 0x04, 0x00]);
    }

    #[test]
    fn r612ds_54d5c0_scans_8_slots_and_returns_byte_offset() {
        for row in &R612DS_9E6CE0 {
            let mut slots = *row;
            assert_eq!(r612ds_54d5c0(row[0], &mut slots), 0);
            assert_eq!(slots[0], 0);
        }
        let mut slots = R612DS_9E6CE0[0];
        assert_eq!(slots[0], 0x0045_9E10);
        assert_eq!(r612ds_54d5c0(0x0045_9E10, &mut slots), 0);
        assert_eq!(slots[0], 0);
        assert_eq!(r612ds_54d5c0(0x0045_9E10, &mut slots), 32);
        let mut slots = [0u32; 8];
        slots[5] = 0xAAAA;
        assert_eq!(r612ds_54d5c0(0xAAAA, &mut slots), 20);
        assert_eq!(slots[5], 0);
    }

    #[test]
    fn r612ds_54f3c0_creates_directdraw_via_thunk_and_counts() {
        assert_eq!(R612DS_THUNK_58E89C, [0xFF, 0x25, 0xB0, 0xF4, 0x58, 0x00]);
        assert_eq!(R612DS_9EDAC0, [0u32; 7]);
        let mut seen = (0u32, 0u32, 0u32);
        let mut counter = 0u32;
        let got = r612ds_54f3c0(
            0x1111,
            |guid, out, unk| {
                seen = (guid, *out, unk);
                *out = 0xDEAD_BEEF;
                0
            },
            &mut counter,
        );
        assert_eq!(seen, (0x1111, 0, 0));
        assert_eq!(got, 0xDEAD_BEEF);
        assert_eq!(counter, 1);
        assert!(R612DS_58F4B0_IAT.iter().all(|&v| v != 0));
    }

    #[test]
    fn r612ds_57c5c0_fills_signed_byte_table_with_256_scale() {
        let scale = f64::from_bits(R612DS_5AB45C_BITS[0]);
        assert_eq!(scale, 256.0);
        assert!(R612DS_5AB45C_BITS
            .iter()
            .all(|&b| b == R612DS_5AB45C_BITS[0]));
        let mut table = [0f32; 256];
        assert_eq!(r612ds_57c5c0(scale, &mut table), 128);
        assert_eq!(table[0], 0.0);
        assert_eq!(table[1], 256.0);
        assert_eq!(table[2], 512.0);
        assert_eq!(table[3], 768.0);
        assert_eq!(table[127], 32512.0);
        assert_eq!(table[128], -32768.0);
        assert_eq!(table[255], -256.0);
        for i in 0..4 {
            assert_eq!(table[i].to_bits(), R612DS_A12FB0_HEAD_BITS[0][i]);
        }
        assert_eq!(&R612DS_A12FB0_HEAD_BITS[0], &R612DS_A12FB0_HEAD_BITS[6]);
    }

    #[test]
    fn r612ds_42e170_passes_globals_and_0x40_stack_arg() {
        let mut seen = (0u32, 0u32, 0u32, 0u32, 0u32);
        let r = r612ds_42e170(0x64, 2, |a, b, c, d, e| {
            seen = (a, b, c, d, e);
            7
        });
        assert_eq!(seen, (2, 5, 99, 0, 0x40));
        assert_eq!(r, 7);
        assert_eq!(((0x64u32 << 7).wrapping_sub(0x64) as i32 >> 7) as u32, 99);
        for i in 0..7 {
            let g = R612DS_7C3D00[i];
            let ecx = ((g << 7).wrapping_sub(g) as i32 >> 7) as u32;
            assert_eq!(ecx, if i < 5 { 99 } else { 96 });
            let mut seen = (0u32, 0u32, 0u32, 0u32, 0u32);
            r612ds_42e170(g, R612DS_5CF0B0[i], |a, b, c, d, e| {
                seen = (a, b, c, d, e);
                0
            });
            assert_eq!(seen, (R612DS_5CF0B0[i], 5, ecx, 0, 0x40));
        }
    }

    #[test]
    fn r612ds_461b40_passes_main_body_tail_strings() {
        assert_eq!(R612DS_STR_593B92, b"main\0");
        assert_eq!(R612DS_STR_593B97, b"body\0");
        assert_eq!(R612DS_STR_593B8D, b"tail\0");
        let mut got = (0u32, 0u32, 0u32, 0u32, 0u32);
        r612ds_461b40(0xAA, 0xBB, |a, b, c, d, e| got = (a, b, c, d, e));
        assert_eq!(got, (0xAA, 0xBB, 0x0059_3B92, 0x0059_3B97, 0x0059_3B8D));
        assert_eq!(R612DS_CALLS[7], &[(35, 0x0046_1950)]);
    }

    #[test]
    fn r612ds_461b70_passes_loader_strings() {
        assert_eq!(R612DS_STR_593BA3, b":Lmain\0");
        assert_eq!(R612DS_STR_593BAA, b":LB\0");
        assert_eq!(R612DS_STR_593B9C, b":Ltail\0");
        let mut got = (0u32, 0u32, 0u32, 0u32, 0u32);
        r612ds_461b70(0xAA, 0xBB, |a, b, c, d, e| got = (a, b, c, d, e));
        assert_eq!(got, (0xAA, 0xBB, 0x0059_3BA3, 0x0059_3BAA, 0x0059_3B9C));
        assert_eq!(R612DS_CALLS[8], &[(35, 0x0046_1950)]);
    }

    #[test]
    fn r612ds_4cef40_returns_float_pointer_40_by_8() {
        assert_eq!(r612ds_4cef40(0, 0), 0x007C_B0BC);
        assert_eq!(r612ds_4cef40(1, 0), 0x007C_B0BC + 160);
        assert_eq!(r612ds_4cef40(0, 1), 0x007C_B0BC + 32);
        assert_eq!(r612ds_4cef40(3, 5), 0x007C_B0BC + 3 * 160 + 5 * 32);
        let row = R612DS_7CB0BC_HEAD_BITS[0];
        assert_eq!(f32::from_bits(row[0]), 0.0);
        assert!((f32::from_bits(row[1]) - 0.099_609).abs() < 1e-6);
        assert_eq!(f32::from_bits(row[2]), f32::from_bits(0x3E22_220C));
        assert_eq!(f32::from_bits(row[3]), f32::from_bits(0x3E48_664C));
    }

    #[test]
    fn r612ds_4d0010_toggles_only_when_guards_allow() {
        assert_eq!(R612DS_7C4BEC, [0u32; 7]);
        assert_eq!(R612DS_7C4BE4, [0u32; 7]);
        assert_eq!(R612DS_7C3D80, [1u32; 7]);
        for i in 0..7 {
            assert_eq!(
                r612ds_4d0010(R612DS_7C4BEC[i], R612DS_7C4BE4[i], R612DS_7C3D80[i]),
                Some(0)
            );
        }
        assert_eq!(r612ds_4d0010(0, 0, 0), Some(1));
        assert_eq!(r612ds_4d0010(1, 0, 1), None);
        assert_eq!(r612ds_4d0010(0, 1, 1), None);
        assert_eq!(r612ds_4d0010(0, 2, 0), None);
    }

    #[test]
    fn r612ds_43a620_verified_first_call_and_per_dump_call24_targets() {
        assert_eq!(&R612DS_CODE[11][..0x24], &R612DS_43A620_PREFIX);
        assert_eq!(&R612DS_CODE[11][0x29..], &R612DS_43A620_SUFFIX);
        assert_eq!(R612DS_CALLS[11][0], (28, 0x0043_C260));
        assert_eq!(R612DS_43A620_CALL24_TARGETS[0], 0x02A7_0000);
        assert_eq!(R612DS_43A620_CALL24_TARGETS[6], 0x06E3_0000);
        let mut distinct = R612DS_43A620_CALL24_TARGETS.to_vec();
        distinct.sort_unstable();
        distinct.dedup();
        assert_eq!(distinct.len(), 7);
        assert!(R612DS_43A620_CALL24_TARGETS
            .iter()
            .all(|&t| t != 0x0053_9F80));
        for (i, &t) in R612DS_43A620_CALL24_TARGETS.iter().enumerate() {
            assert_eq!(t & 0xFFFF, 0, "dump {i} target {t:#x}");
        }
        let mut first = (0u32, 0u32, 0u32, 0u32);
        let r = r612ds_43a620(
            0x1000,
            0x2000,
            0x33,
            0x44,
            |a, b, c, d| first = (a, b, c, d),
            |a| {
                assert_eq!(a, 0x1000);
                9
            },
        );
        assert_eq!(first, (0x2000, 0x1008, 0x44, 0x33));
        assert_eq!(r, 9);

        // Round 639: the diff is a single retargeted call at +0x24 whose
        // target is a generated Frida trampoline ending in call 0x539F80.
        assert_eq!(R612DS_43A620_PATCH_OFF, 0x25);
        assert_eq!(R612DS_43A620_STATIC_REL32, 0x000F_F937);
        assert_eq!(R612DS_43A620_TRAMP_CALL_OFF, 17);
        assert_eq!(R612DS_43A620_TRAMP_CALLEE, 0x0053_9F80);
        assert_eq!(R612DS_43A620_NORMALIZED_DUMPS, 7);
        assert_eq!(R612DS_43A620_TRAMPOLINES, R612DS_43A620_CALL24_TARGETS);
        for i in 0..7 {
            assert_eq!(
                0x0043_A620u32
                    .wrapping_add(0x29)
                    .wrapping_add(R612DS_43A620_REL32[i]),
                R612DS_43A620_CALL24_TARGETS[i],
                "dump {i}"
            );
        }
        // R612DS_CODE[11] is the pairfinal (dump 0) body: its rel32 at +0x25
        // must be the first table entry.  Restoring the static 4 bytes gives
        // the static-exe fnv64 pinned above (sha256 is in the evidence row).
        assert_eq!(
            u32::from_le_bytes([
                R612DS_CODE[11][0x25],
                R612DS_CODE[11][0x26],
                R612DS_CODE[11][0x27],
                R612DS_CODE[11][0x28],
            ]),
            R612DS_43A620_REL32[0]
        );
        let mut normalized = R612DS_CODE[11].to_vec();
        normalized[0x25..0x29].copy_from_slice(&R612DS_43A620_STATIC_REL32.to_le_bytes());
        assert_eq!(fnv1a64(&normalized), R612DS_43A620_STATIC_FNV64);
        assert_eq!(R612DS_43A620_STATIC_SHA256.len(), 64);
        assert_eq!(
            r612ds_call_target(&normalized, 0x0043_A620, 0x24),
            Some(0x0053_9F80)
        );
    }

    #[test]
    fn r612ds_465d30_stores_global_sets_flag_and_zero_fills_0x28() {
        assert_eq!(R612DS_6824B8, [0u32; 7]);
        let mut g = 0u32;
        let mut field = (0u32, 0u32);
        let mut fill = (0u32, 0u32, 0u32);
        let r = r612ds_465d30(
            0x8000_0000,
            &mut g,
            |p, v| field = (p, v),
            |p, v, n| fill = (p, v, n),
        );
        assert_eq!(g, 0x8000_0000);
        assert_eq!(field, (0x8000_0058, 1));
        assert_eq!(fill, (0x8000_005C, 0, 0x28));
        assert_eq!(r, 0x8000_005C);
    }

    #[test]
    fn r612ds_47f150_stores_dx_and_bx_into_two_word_tables() {
        for row in &R612DS_5B476A_HEAD {
            assert_eq!(row, &[1, 1, 1, 1, 1, 1, 1, 0]);
        }
        for row in &R612DS_5B4792_HEAD {
            assert_eq!(row, &[1, 1, 1, 1, 1, 1, 1, 0]);
        }
        let mut t1 = R612DS_5B476A_HEAD[0];
        let mut t2 = R612DS_5B4792_HEAD[0];
        let r = r612ds_47f150(7, 0x1234, 0xABCD, &mut t1, &mut t2);
        assert_eq!(r, 0xABCD);
        assert_eq!(t1[7], 0x1234);
        assert_eq!(t2[7], 0xABCD);
        assert_eq!(r612ds_47f150(0, 0, 0, &mut t1, &mut t2), 0);
        assert_eq!((t1[0], t2[0]), (0, 0));
    }

    #[test]
    fn r612ds_487990_returns_69_dword_record_pointer() {
        assert_eq!(R612DS_72753C_HEAD[0][0], 0x2030_3436);
        assert_eq!(r612ds_487990(0x95A), 0x0072_753C);
        assert_eq!(r612ds_487990(0x95B), 0x0072_753C + 276);
        assert_eq!(
            r612ds_487990(0x95A),
            0x0072_7528 + 4 * (69 * 0x95A - 165_181)
        );
        assert_eq!(r612ds_487990(0x1000), 0x0072_753C + 276 * (0x1000 - 0x95A));
    }

    #[test]
    fn r612ds_48e910_counts_consecutive_hits_until_minus_one() {
        assert_eq!(R612DS_CALLS[15], &[(29, 0x0048_E800)]);
        let mut starts = Vec::new();
        let r = r612ds_48e910(|_, s| {
            starts.push(s);
            if s < 2 {
                10
            } else {
                -1
            }
        });
        assert_eq!(r, 2);
        assert_eq!(starts, [0, 1, 2]);
        let mut starts = Vec::new();
        let r = r612ds_48e910(|_, s| {
            starts.push(s);
            -1
        });
        assert_eq!(r, 0);
        assert_eq!(starts, [0]);
    }

    #[test]
    fn r612ds_4cef10_returns_float_pointer_40_by_8_plus_4() {
        assert_eq!(r612ds_4cef10(0, 0), 0x007C_B0CC);
        assert_eq!(r612ds_4cef10(1, 0), 0x007C_B0CC + 160);
        assert_eq!(r612ds_4cef10(0, 1), 0x007C_B0CC + 32);
        assert_eq!(r612ds_4cef10(3, 5), 0x007C_B0CC + 3 * 160 + 5 * 32);
        let row = R612DS_7CB0BC_10_HEAD_BITS[0];
        assert_eq!(f32::from_bits(row[0]), 0.0);
        assert_eq!(f32::from_bits(row[1]), 382.0);
        assert_eq!(f32::from_bits(row[2]), 342.0);
        assert_eq!(f32::from_bits(row[3]), 751.0);
        assert_eq!(r612ds_4cef10(0, 0), 0x007C_B0BC + 0x10);
    }

    #[test]
    fn r612ds_4de4f0_second_call_only_when_7c4bec_is_one() {
        assert_eq!(R612DS_7C4BEC, [0u32; 7]);
        let mut calls = Vec::new();
        let r = r612ds_4de4f0(0x77, 0, |a, b| {
            calls.push((a, b));
            100 + a as i32
        });
        assert_eq!(r, 100);
        assert_eq!(calls, [(0, 0x77)]);
        let mut calls = Vec::new();
        let r = r612ds_4de4f0(0x77, 1, |a, b| {
            calls.push((a, b));
            100 + a as i32
        });
        assert_eq!(r, 101);
        assert_eq!(calls, [(0, 0x77), (1, 0x77)]);
        assert_eq!(R612DS_CALLS[17], &[(15, 0x004D_E3C0), (37, 0x004D_E3C0)]);
    }

    #[test]
    fn r612ds_4ea5b0_toggles_slot_between_one_and_zero() {
        for row in &R612DS_821898_HEAD {
            assert_eq!(row, &[0u32; 8]);
        }
        let mut slots = R612DS_821898_HEAD[0];
        assert_eq!(r612ds_4ea5b0(0, &mut slots), 1);
        assert_eq!(slots[0], 1);
        assert_eq!(r612ds_4ea5b0(0, &mut slots), 0);
        assert_eq!(slots[0], 0);
        slots[3] = 5;
        assert_eq!(r612ds_4ea5b0(3, &mut slots), 0);
        assert_eq!(slots[3], 0);
        assert_eq!(r612ds_4ea5b0(3, &mut slots), 1);
    }

    #[test]
    fn r612ds_54c0c0_zero_init_and_null_short_circuit() {
        assert_eq!(R612DS_9E7F98_HEAD[0][0], 0);
        assert_eq!(R612DS_9E7F98_HEAD[0][1], 0);
        assert_ne!(R612DS_9E7F98_HEAD[0][2], 0);
        let mut out = [9u32; 2];
        let r = r612ds_54c0c0(0x11, 0, 0x55, &mut out, |_, _, _, _, _| {
            panic!("null a2 must skip the call")
        });
        assert_eq!(r, 0);
        assert_eq!(out, [0, 0x55]);
        let mut out = [9u32; 2];
        let mut got = (0u32, 0u32, 0u32, 0u32);
        let r = r612ds_54c0c0(0x11, 0x22, 0x55, &mut out, |a, b, o, c, d| {
            got = (a, b, c, d);
            assert_eq!(o[0], 0);
            assert_eq!(o[1], 0x55);
            o[0] = 7;
        });
        assert_eq!(got, (0x11, 0x22, 0, 0x009E_7F98));
        assert_eq!(r, 7);
        assert_eq!(R612DS_CALLS[19], &[(33, 0x0054_C0B0)]);
    }

    #[test]
    fn r612ds_412210_tests_low_two_bits_of_byte_at_0x69c() {
        for f in 0..=255u8 {
            assert_eq!(r612ds_412210(f), (f & 3) != 0, "flag {f:#x}");
        }
        assert!(!r612ds_412210(0));
        assert!(r612ds_412210(1));
        assert!(r612ds_412210(2));
        assert!(r612ds_412210(3));
        assert!(!r612ds_412210(0xFC));
    }

    #[test]
    fn r612ds_4b7080_selects_global_by_nonzero_a1_and_calls_4727e0() {
        assert_eq!(R612DS_7C4B40, [0xAu32; 7]);
        assert_eq!(R612DS_7C4B94, [0u32; 7]);
        let mut seen = (0u32, 0u32);
        let r = r612ds_4b7080(0, 0x1234, 0xA, 0, |a, b| {
            seen = (a, b);
            0x7F
        });
        assert_eq!(seen, (0xA, 0x1234));
        assert_eq!(r, 0x7F);
        let mut seen = (0u32, 0u32);
        let r = r612ds_4b7080(1, 0x1234, 0xA, 0, |a, b| {
            seen = (a, b);
            0x80
        });
        assert_eq!(seen, (0, 0x1234));
        assert_eq!(r, 0x80);
        assert_eq!(R612DS_CALLS[21], &[(39, 0x0047_27E0)]);
    }

    #[test]
    fn r612ds_510d90_selects_853ab0_or_853a90_and_calls_51a360() {
        assert_eq!(R612DS_7C4BEC, [0u32; 7]);
        assert_eq!(R612DS_853A90, [0u32; 7]);
        assert_eq!(R612DS_853AB0, [0u32; 7]);
        let mut seen = 0u32;
        let r = r612ds_510d90(0x1234, 0, |a| {
            seen = a;
            55
        });
        assert_eq!(seen, 0x0085_3A90);
        assert_eq!(r, 55);
        let mut seen = 0u32;
        let r = r612ds_510d90(2, 1, |a| {
            seen = a;
            56
        });
        assert_eq!(seen, 0x0085_3AB0 + 64);
        assert_eq!(r, 56);
        assert_eq!(R612DS_CALLS[22], &[(39, 0x0051_A360)]);
    }

    #[test]
    fn r612ds_510dc0_selects_853a30_or_853a10_and_calls_51a360() {
        assert_eq!(R612DS_7C4BEC, [0u32; 7]);
        assert_eq!(R612DS_853A10, [0u32; 7]);
        assert_eq!(R612DS_853A30, [0u32; 7]);
        let mut seen = 0u32;
        let r = r612ds_510dc0(0x1234, 0, |a| {
            seen = a;
            55
        });
        assert_eq!(seen, 0x0085_3A10);
        assert_eq!(r, 55);
        let mut seen = 0u32;
        let r = r612ds_510dc0(2, 1, |a| {
            seen = a;
            56
        });
        assert_eq!(seen, 0x0085_3A30 + 64);
        assert_eq!(r, 56);
        assert_eq!(R612DS_CALLS[23], &[(39, 0x0051_A360)]);
    }

    #[test]
    fn r612ds_521030_branch_when_7c4be4_le_one() {
        assert_eq!(R612DS_7C4BE4, [0u32; 7]);
        assert_eq!(R612DS_5BF26C, [0, 0, 0, 0, 0, 1, 1]);
        assert_eq!(R612DS_5BF270, [0, 0, 0, 0, 0, 1, 0]);
        let mut a = 0u32;
        let mut b = 0u32;
        let mut calls = Vec::new();
        let r = r612ds_521030(0, &mut a, &mut b, |t| {
            calls.push(t);
            calls.len() as i32
        });
        assert_eq!((a, b), (1, 1));
        assert_eq!(calls, [0x0052_39F0, 0x0051_CC50, 0x0052_1830]);
        assert_eq!(r, Some(3));
        let mut a = 7u32;
        let mut b = 8u32;
        let r = r612ds_521030(2, &mut a, &mut b, |_| panic!("must not call when g > 1"));
        assert_eq!(r, None);
        assert_eq!((a, b), (7, 8));
        assert_eq!(r612ds_521030(1, &mut a, &mut b, |_| 0), Some(0));
    }

    #[test]
    fn r612ds_41c620_matches_dump_jump_table() {
        assert_eq!(R612DS_7C4CE4, [0u32; 7]);
        let jt = &R612DS_41C5F4_JT[0];
        for i in 0..9u32 {
            let expected = if jt[i as usize] == 0x0041_C63B { 0 } else { 1 };
            assert_eq!(r612ds_41c620(10 + i), expected, "selector {}", 10 + i);
            assert_eq!(
                jt[i as usize] == 0x0041_C63B || jt[i as usize] == 0x0041_C642,
                true
            );
        }
        assert_eq!((r612ds_41c620(13), r612ds_41c620(17)), (1, 1));
        assert_eq!(r612ds_41c620(9), 1);
        assert_eq!(r612ds_41c620(19), 1);
        assert_eq!(r612ds_41c620(0), 1);
    }

    #[test]
    fn r612ds_451b30_multiplies_3_stride_dword_table_by_0_01() {
        assert_eq!(R612DS_5934DB_BITS, [0x3F84_7AE1_47AE_147B; 7]);
        assert_eq!(f64::from_bits(R612DS_5934DB_BITS[0]), 0.01);
        let row = &R612DS_67EAC0_HEAD[0];
        let table: Vec<i32> = row.iter().map(|&v| v as i32).collect();
        let scale = f64::from_bits(R612DS_5934DB_BITS[0]);
        assert_eq!(r612ds_451b30(0, &table, scale), 0.01f32);
        assert_eq!(r612ds_451b30(1, &table, scale), 0.01f32);
        assert_eq!(r612ds_451b30(2, &table, scale), 0.01f32);
        assert_eq!(r612ds_451b30(3, &table, scale), 0.01f32);
        assert_eq!(r612ds_451b30(4, &table, scale), 0.50f32);
        assert_eq!(r612ds_451b30(5, &table, scale), 0.34f32);
        assert_eq!(r612ds_451b30(6, &table, scale), 0.75f32);
        assert_eq!(row[0], 1);
        assert_eq!(row[3], 1);
        assert_eq!(row[6], 1);
        assert_eq!(row[9], 1);
        assert_eq!(row[12], 50);
        assert_eq!(row[15], 34);
        assert_eq!(row[18], 75);
    }

    #[test]
    fn r612ds_451b70_multiplies_shifted_table_by_0_01() {
        assert_eq!(R612DS_5934E3_BITS, [0x3F84_7AE1_47AE_147B; 7]);
        assert_eq!(f64::from_bits(R612DS_5934E3_BITS[0]), 0.01);
        let row = &R612DS_67EAC4_HEAD[0];
        let table: Vec<i32> = row.iter().map(|&v| v as i32).collect();
        let scale = f64::from_bits(R612DS_5934E3_BITS[0]);
        assert_eq!(r612ds_451b70(0, &table, scale), 0.26f32);
        assert_eq!(r612ds_451b70(1, &table, scale), 0.51f32);
        assert_eq!(r612ds_451b70(2, &table, scale), 0.17f32);
        assert_eq!(r612ds_451b70(3, &table, scale), 0.99f32);
        assert_eq!(r612ds_451b70(4, &table, scale), 0.75f32);
        assert_eq!(r612ds_451b70(5, &table, scale), 0.50f32);
        assert_eq!(r612ds_451b70(6, &table, scale), 0.99f32);
        assert_eq!(row[0], 26);
        assert_eq!(row[3], 51);
        assert_eq!(row[6], 17);
        assert_eq!(row[9], 99);
        assert_eq!(row[12], 75);
        assert_eq!(row[15], 50);
        assert_eq!(row[18], 99);
    }
}
