//! Round 600 batch U: dump-numeric alignment of eight five-caller leaf helpers.
//!
//! Evidence is limited to the retail decompilation (`re/decompiled/all/`), the
//! x86-32 disassembly of `re/ida/bin/nfs4.exe`, and seven sparse full-process
//! dumps addressed through their `*.full.bin.ranges.json` sidecars (a VA is
//! never a flat mmap index): `pairfinal` (tick 559), `gstatecheck`,
//! `gstatecheck2`, `inputlive`, `inputlive2`, the R594-A `dialog` snapshot and
//! the R595-C `pause` snapshot.
//!
//! The `R600_*_DUMP*` constants below are read by
//! `build/recon/agent_round600/batch_u/verify_dump_numbers_u.py`
//! (3191 checks, 7 dumps); the same observations are stored in
//! `dump_observations_u.json`.  All eight code bodies are byte-identical in all
//! seven dumps (size / SHA-256 / FNV-1a-64 below; the Python verifier re-hashes
//! the body at each EA in every dump).
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | `sub_546BB4` | verified | 9EED30 dword=0 -> `_FiniRtns(0x10,0xff)`; 5C3A28=5C3A2C=0x546BB0 (`ret`), 5C5FDC=5C5F94=0, 5C5F88=0x560B04 (`ret`) |
//! | `sub_5571D0` | verified (observed-state, R650) | 7/7 dump-code oracle: real probe `0x56E180` (97 B) on a scratch list at 0x9EC33C, 11 scenarios reproduce probe index / slot return / comparator call counts; live root still 16 zero dwords (5C7640=0, 826518=0) so no live call |
//! | `sub_548280` | verified | 9EF370=1; 0x9F0038 rows 0..7 = (BNK ptr, same ptr, 0), `BNKl` at ptr, `*(u32*)(ptr+8)` = the 8 BNK sizes, e.g. pairfinal [0x430,0x88,0x9d0,0x8c,0x65c,0x790,0x150,0x894]; dialog only slot0=0x300 |
//! | `sub_56DF00` | verified | 8 live comparator=0x56DDA0 list roots/dump (dialog 7): flags 2/3 have bit1 set, flags=1 roots take the clear-only branch; +24 CS pointers all non-null 0x20-aligned; 555510 freelist has 104 entries (dialog 108) each magic 0x46524545 |
//! | `sub_451750` | verified | 31 B forwards (EAX,EDX,ECX)->EDX=a1,EBX=a2,ECX=a3 then EAX=0 to sub_4516E0; all 7 category records are zero; category0 key_fields=1,size=0x28,ptr=0x679678; 7 dumps identical |
//! | `sub_4800E0` | verified | disasm fixes EAX=0x726C28, EDX=0, EBX=0x28 -> memset_; 40 zero bytes at 0x726C28..0x726C50 in all 7 dumps, next four f32 bits [0x42ff0000,0x43610000,0x43b04000,0x43cf8000] untouched |
//! | `sub_4512A0` | verified | 25 B forwards EAX=0, EDX=a1, ECX=a2 to sub_450D70; category0 row (5B0718[0]=1, 5B0734[0]=0x28, 5B07A0[0]=0x679678) identical in 7 dumps, record block all zero |
//! | `sub_510B00` | verified | zeroes 828FE0 and 828FE4; dump pairs are equal: (0x53a48a0,0x53a48a0) pairfinal, 0x2a148a0 gstatecheck, 0/0 gstatecheck2, 0x2a348a0 inputlive, 0x2a148a0 inputlive2, 0/0 dialog, 0/0 pause; 828FD4=0x7fff9c |
//!
//! None of these pure functions is wired into engine behaviour.

#![allow(dead_code)]

pub const R600_DUMP_NAMES: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// 64-bit FNV-1a; pins the instruction bytes read from the dump at each EA.
pub fn r600_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

// ---- code-body pins (identical bytes in all 7 dumps) --------------------
pub const R600_546BB4_EA: u32 = 0x00546BB4;
pub const R600_546BB4_SIZE: usize = 41;
pub const R600_546BB4_FNV1A64: u64 = 0x7CD2B253347BFE54;
/// SHA-256 of the 41-byte body in every dump.
pub const R600_546BB4_SHA256: &str =
    "6d7b302d5e6fac723bdf5ffbf662c87c2752fad5eaa7daa0c440f610c63c01e0";

pub const R600_5571D0_EA: u32 = 0x005571D0;
pub const R600_5571D0_SIZE: usize = 40;
pub const R600_5571D0_FNV1A64: u64 = 0x17A0640AAAF291B0;
/// SHA-256 of the 40-byte body in every dump.
pub const R600_5571D0_SHA256: &str =
    "0bdaf22273374c578c3b7865c677410b19093cf2783affacae16b5a8de89eb81";

pub const R600_548280_EA: u32 = 0x00548280;
pub const R600_548280_SIZE: usize = 35;
pub const R600_548280_FNV1A64: u64 = 0xFB6946C145070A3C;
/// SHA-256 of the 35-byte body in every dump.
pub const R600_548280_SHA256: &str =
    "12b6d486cf74ddca7f21f5de3b96d907dee4663b35f520fca57d3a5ad1bc93fe";

pub const R600_56DF00_EA: u32 = 0x0056DF00;
pub const R600_56DF00_SIZE: usize = 35;
pub const R600_56DF00_FNV1A64: u64 = 0xA3F07A4CE96F3AFD;
/// SHA-256 of the 35-byte body in every dump.
pub const R600_56DF00_SHA256: &str =
    "20bdb79b67060c4649b7d057ec1f08d8b83fd77595a02ed1e0b522dd9ade0653";

pub const R600_451750_EA: u32 = 0x00451750;
pub const R600_451750_SIZE: usize = 31;
pub const R600_451750_FNV1A64: u64 = 0x1520FFEC75D5642C;
/// SHA-256 of the 31-byte body in every dump.
pub const R600_451750_SHA256: &str =
    "ed84cd97bafb19e9ebc576ff8f82e807158a7f4e4e792695d6ae5e9418a8d45a";

pub const R600_4800E0_EA: u32 = 0x004800E0;
pub const R600_4800E0_SIZE: usize = 26;
pub const R600_4800E0_FNV1A64: u64 = 0xC6DFB97719A0E8D3;
/// SHA-256 of the 26-byte body in every dump.
pub const R600_4800E0_SHA256: &str =
    "375585e3bc3f49b42332420af0f70c8fd6ad17da842c62298f8749d68a2eaa3d";

pub const R600_4512A0_EA: u32 = 0x004512A0;
pub const R600_4512A0_SIZE: usize = 25;
pub const R600_4512A0_FNV1A64: u64 = 0x35FA363B7C4A118B;
/// SHA-256 of the 25-byte body in every dump.
pub const R600_4512A0_SHA256: &str =
    "8af5018fc60708a6d18151c177a88077442d60a3c2fd15df9d2fc456087dd995";

pub const R600_510B00_EA: u32 = 0x00510B00;
pub const R600_510B00_SIZE: usize = 21;
pub const R600_510B00_FNV1A64: u64 = 0x7791FB40FB26859B;
/// SHA-256 of the 21-byte body in every dump.
pub const R600_510B00_SHA256: &str =
    "cb9cb2580728b9a73e2669bea4cf4b87e40db7ac538e52893cdd9500e8674931";

// ---- sub_546BB4 dump (all seven dumps) ----------------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R600546bb4Dump {
    pub fini_flag_dword: u32,
    pub atexit_hook: u32,
    pub exit_helper_hook: u32,
    pub c5fdc: u32,
    pub c5f94: u32,
    pub c5f88: u32,
}
pub const R600_546BB4_DUMP: [R600546bb4Dump; 7] = [
    R600546bb4Dump {
        fini_flag_dword: 0x0,
        atexit_hook: 0x00546BB0,
        exit_helper_hook: 0x00546BB0,
        c5fdc: 0x0,
        c5f94: 0x0,
        c5f88: 0x00560B04,
    },
    R600546bb4Dump {
        fini_flag_dword: 0x0,
        atexit_hook: 0x00546BB0,
        exit_helper_hook: 0x00546BB0,
        c5fdc: 0x0,
        c5f94: 0x0,
        c5f88: 0x00560B04,
    },
    R600546bb4Dump {
        fini_flag_dword: 0x0,
        atexit_hook: 0x00546BB0,
        exit_helper_hook: 0x00546BB0,
        c5fdc: 0x0,
        c5f94: 0x0,
        c5f88: 0x00560B04,
    },
    R600546bb4Dump {
        fini_flag_dword: 0x0,
        atexit_hook: 0x00546BB0,
        exit_helper_hook: 0x00546BB0,
        c5fdc: 0x0,
        c5f94: 0x0,
        c5f88: 0x00560B04,
    },
    R600546bb4Dump {
        fini_flag_dword: 0x0,
        atexit_hook: 0x00546BB0,
        exit_helper_hook: 0x00546BB0,
        c5fdc: 0x0,
        c5f94: 0x0,
        c5f88: 0x00560B04,
    },
    R600546bb4Dump {
        fini_flag_dword: 0x0,
        atexit_hook: 0x00546BB0,
        exit_helper_hook: 0x00546BB0,
        c5fdc: 0x0,
        c5f94: 0x0,
        c5f88: 0x00560B04,
    },
    R600546bb4Dump {
        fini_flag_dword: 0x0,
        atexit_hook: 0x00546BB0,
        exit_helper_hook: 0x00546BB0,
        c5fdc: 0x0,
        c5f94: 0x0,
        c5f88: 0x00560B04,
    },
];
pub const R600_546BB4_FINI_PRIO_LO: u8 = 0x10;
pub const R600_546BB4_FINI_PRIO_HI: u8 = 0xFF;
pub const R600_546BB4_ATEXIT_STUB_BYTE: u8 = 0xC3;
pub const R600_546BB4_FINI_TABLE: u32 = 0x00562A4C;
pub const R600_546BB4_EXIT_HELPER: u32 = 0x00546BE0;

// ---- sub_5571D0 dump: probe root 0x9EC33C is 16 zero dwords in every dump -
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R6005571d0Dump {
    pub probe_root: [u32; 16],
}
pub const R600_5571D0_DUMP: [R6005571d0Dump; 7] = [
    R6005571d0Dump {
        probe_root: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    },
    R6005571d0Dump {
        probe_root: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    },
    R6005571d0Dump {
        probe_root: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    },
    R6005571d0Dump {
        probe_root: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    },
    R6005571d0Dump {
        probe_root: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    },
    R6005571d0Dump {
        probe_root: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    },
    R6005571d0Dump {
        probe_root: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    },
];
pub const R600_5571D0_PROBE_ROOT_EA: u32 = 0x009EC33C;
pub const R600_5571D0_PROBE_FN: u32 = 0x0056E180;
pub const R600_5571D0_VTABLE_SLOT: u32 = 0x2C;
pub const R600_5571D0_ROOT_INIT_FN: u32 = 0x00571590;

// Round 648 z3: the network-session counter that registers/unregisters the
// list-init callback (5715B0/571670) is 0 in every dump, so 571590 -> 56E540
// was never registered; the other direct caller 4F23A0's entry gate is 0 too.
pub const R600_5571D0_SESSION_COUNTER: u32 = 0x005C7640;
pub const R600_5571D0_SESSION_COUNTER_DUMPS: [u32; 7] = [0; 7];
pub const R600_5571D0_REGISTER_GATE_FN: u32 = 0x004F23A0;
pub const R600_5571D0_REGISTER_GATE_826518: [u32; 7] = [0; 7];

// Round 650 a3: 7-dump observed-state oracle with the REAL probe 0x56E180
// (97 B, sha256 2fbb1b84.., FNV64 0x9A5E939D06C3C30E) executed from each
// dump on a scratch list rooted at the live root address 0x9EC33C.
// Name order == scenario order in docs/data/round650_a3_oracle.json.
pub const R650_5571D0_PROBE_EA: u32 = 0x0056_E180;
pub const R650_5571D0_PROBE_SIZE: usize = 97;
pub const R650_5571D0_PROBE_FNV1A64: u64 = 0x9A5E_939D_06C3_C30E;
/// SHA-256 of the 97-byte sub_56E180 body in all seven dumps (== PE).
pub const R650_5571D0_PROBE_SHA256: &str =
    "2fbb1b8470fa7be12c9b4ae29be3a9424d30ca7f4e7b8b774243efb135f03543";
pub const R650_5571D0_ORACLE_NAMES: [&str; 11] = [
    "empty_nullcmp",
    "single_head_is_this",
    "third_is_this",
    "absent_nullcmp",
    "cmp_absent_break_mid",
    "cmp_present_index1",
    "cmp_break_hides_present",
    "cmp_empty_head",
    "this_null",
    "slot_returns_zero",
    "single_absent",
];
pub const R650_5571D0_ORACLE_PROBE: [i32; 11] = [-1, 0, 2, -1, -1, 1, -1, -1, -1, 0, -1];
/// EAX returned by 5571D0; 0x1234ABCD is the scratch vtable slot return.
pub const R650_5571D0_ORACLE_RET: [u32; 11] = [
    0x00000001, 0x1234ABCD, 0x1234ABCD, 0x00000001, 0x00000001, 0x1234ABCD, 0x00000001, 0x00000001,
    0x00000001, 0x00000000, 0x00000001,
];
pub const R650_5571D0_ORACLE_SLOT_CALLS: [u32; 11] = [0, 1, 1, 0, 0, 1, 0, 0, 0, 1, 0];
pub const R650_5571D0_ORACLE_CMP_CALLS: [u32; 11] = [0, 0, 0, 0, 3, 2, 2, 1, 0, 0, 0];
pub const R650_5571D0_ORACLE_SLOT_RET: u32 = 0x1234_ABCD;

// ---- sub_548280 dump: 0x9EF370 byte + eight 0x9F0038 BNK slots -----------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R600548280Dump {
    pub flag: u8,
    pub ptrs: [u32; 8],
    pub sizes: [u32; 8],
    pub magic: [u32; 8],
}
pub const R600_548280_DUMP: [R600548280Dump; 7] = [
    R600548280Dump {
        flag: 1,
        ptrs: [
            104131112, 104787632, 104857640, 106074712, 106104632, 106441624, 107053040, 107125144,
        ],
        sizes: [1072, 136, 2512, 140, 1628, 1936, 336, 2196],
        magic: [
            1816874562, 1816874562, 1816874562, 1816874562, 1816874562, 1816874562, 1816874562,
            1816874562,
        ],
    },
    R600548280Dump {
        flag: 1,
        ptrs: [
            60582344, 61238864, 61304160, 62521232, 62551152, 62888144, 63499560, 63571664,
        ],
        sizes: [1072, 144, 2512, 140, 1628, 1936, 336, 2196],
        magic: [
            1816874562, 1816874562, 1816874562, 1816874562, 1816874562, 1816874562, 1816874562,
            1816874562,
        ],
    },
    R600548280Dump {
        flag: 1,
        ptrs: [
            61304152, 61960672, 62034880, 63251952, 63281872, 63618864, 64230280, 64302384,
        ],
        sizes: [1072, 136, 2512, 140, 1628, 1936, 336, 2196],
        magic: [
            1816874562, 1816874562, 1816874562, 1816874562, 1816874562, 1816874562, 1816874562,
            1816874562,
        ],
    },
    R600548280Dump {
        flag: 1,
        ptrs: [
            60680744, 61337264, 61407272, 62624344, 62654264, 62991256, 63602672, 63674776,
        ],
        sizes: [1072, 136, 2512, 140, 1628, 1936, 336, 2196],
        magic: [
            1816874562, 1816874562, 1816874562, 1816874562, 1816874562, 1816874562, 1816874562,
            1816874562,
        ],
    },
    R600548280Dump {
        flag: 1,
        ptrs: [
            60576912, 61233432, 61303440, 62520512, 62550432, 62887424, 63498840, 63570944,
        ],
        sizes: [1072, 136, 2512, 140, 1628, 1936, 336, 2196],
        magic: [
            1816874562, 1816874562, 1816874562, 1816874562, 1816874562, 1816874562, 1816874562,
            1816874562,
        ],
    },
    R600548280Dump {
        flag: 1,
        ptrs: [109515976, 0, 0, 0, 0, 0, 0, 0],
        sizes: [768, 0, 0, 0, 0, 0, 0, 0],
        magic: [1816874562, 0, 0, 0, 0, 0, 0, 0],
    },
    R600548280Dump {
        flag: 1,
        ptrs: [
            60058056, 60714576, 60784584, 62001656, 62031576, 62368568, 62979984, 63052088,
        ],
        sizes: [1072, 136, 2512, 140, 1628, 1936, 336, 2196],
        magic: [
            1816874562, 1816874562, 1816874562, 1816874562, 1816874562, 1816874562, 1816874562,
            1816874562,
        ],
    },
];
pub const R600_548280_ENTRY_EA: u32 = 0x009F0038;
pub const R600_548280_SLOT_DWORDS: usize = 3;
pub const R600_548280_SIZE_OFFSET: u32 = 8;
pub const R600_548280_BNKL_MAGIC: u32 = 0x6C4B4E42;
pub const R600_548280_DISABLED_RETURN: i32 = -10;
pub const R600_548280_VALID_SLOTS: usize = 8;

// ---- sub_56DF00 dump: live 0x56DDA0 list roots + 555510 freelist ----------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R60056df00Root {
    pub addr: u32,
    pub count: u32,
    pub flags: u32,
    pub head: u32,
    pub tail: u32,
    pub compare: u32,
    pub context: u32,
    pub crit_section: u32,
    pub extra: u32,
}
pub const R600_56DF00_COMPARATOR: u32 = 0x0056DDA0;
pub const R600_56DF00_CLEARED_FIELD_OFFSET: u32 = 0x18;
pub const R600_56DF00_FLAG_MASK: u32 = 2;
pub const R600_56DF00_DUMP_ROOTS: [&[R60056df00Root]; 7] = [
    // pairfinal
    &[
        R60056df00Root {
            addr: 0x009EDAF8,
            count: 0x0,
            flags: 0x2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x00B40F20,
            extra: 0xB40F00,
        },
        R60056df00Root {
            addr: 0x009EDB1C,
            count: 0x55,
            flags: 0x3,
            head: 0x1BC40CC0,
            tail: 0x1BC40CF0,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x00B40F40,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x052EE0CC,
            count: 0x28,
            flags: 0x3,
            head: 0x052EE754,
            tail: 0x052EE13C,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x00B40EE0,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x052EE0E8,
            count: 0x0,
            flags: 0x2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x00B40EC0,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x052EE104,
            count: 0x0,
            flags: 0x2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x00B40EA0,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x052EE120,
            count: 0x0,
            flags: 0x3,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x00B40E80,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x1BC30038,
            count: 0x0,
            flags: 0x1,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x00B40E20,
            extra: 0xE2C,
        },
        R60056df00Root {
            addr: 0x1BC301D8,
            count: 0x0,
            flags: 0x1,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x00B40DA0,
            extra: 0xE18,
        },
    ],
    // gstatecheck
    &[
        R60056df00Root {
            addr: 0x009EDAF8,
            count: 0x0,
            flags: 0x2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0F20,
            extra: 0x1F0F00,
        },
        R60056df00Root {
            addr: 0x009EDB1C,
            count: 0x55,
            flags: 0x3,
            head: 0x1BB70E40,
            tail: 0x1BB70E70,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0F40,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x0295E0CC,
            count: 0x28,
            flags: 0x3,
            head: 0x0295E754,
            tail: 0x0295E13C,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0EE0,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x0295E0E8,
            count: 0x0,
            flags: 0x2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0EC0,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x0295E104,
            count: 0x0,
            flags: 0x2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0EA0,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x0295E120,
            count: 0x0,
            flags: 0x3,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0E80,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x1BB60038,
            count: 0x0,
            flags: 0x1,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0E20,
            extra: 0xD90,
        },
        R60056df00Root {
            addr: 0x1BB601D8,
            count: 0x0,
            flags: 0x1,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0DA0,
            extra: 0xD7C,
        },
    ],
    // gstatecheck2
    &[
        R60056df00Root {
            addr: 0x009EDAF8,
            count: 0x0,
            flags: 0x2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0F20,
            extra: 0x1F0F00,
        },
        R60056df00Root {
            addr: 0x009EDB1C,
            count: 0x55,
            flags: 0x3,
            head: 0x1BB70DB0,
            tail: 0x1BB70DE0,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0F40,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x02A0E0CC,
            count: 0x28,
            flags: 0x3,
            head: 0x02A0E754,
            tail: 0x02A0E13C,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0EE0,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x02A0E0E8,
            count: 0x0,
            flags: 0x2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0EC0,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x02A0E104,
            count: 0x0,
            flags: 0x2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0EA0,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x02A0E120,
            count: 0x0,
            flags: 0x3,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0E80,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x1BB60038,
            count: 0x0,
            flags: 0x1,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0E20,
            extra: 0xD90,
        },
        R60056df00Root {
            addr: 0x1BB601D8,
            count: 0x0,
            flags: 0x1,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0DA0,
            extra: 0xD7C,
        },
    ],
    // inputlive
    &[
        R60056df00Root {
            addr: 0x009EDAF8,
            count: 0x0,
            flags: 0x2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x028F0F20,
            extra: 0x28F0F00,
        },
        R60056df00Root {
            addr: 0x009EDB1C,
            count: 0x55,
            flags: 0x3,
            head: 0x1BB80B40,
            tail: 0x1BB80B70,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x028F0F40,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x0297E0CC,
            count: 0x28,
            flags: 0x3,
            head: 0x0297E754,
            tail: 0x0297E13C,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x028F0EE0,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x0297E0E8,
            count: 0x0,
            flags: 0x2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x028F0EC0,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x0297E104,
            count: 0x0,
            flags: 0x2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x028F0EA0,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x0297E120,
            count: 0x0,
            flags: 0x3,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x028F0E80,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x1BB70038,
            count: 0x0,
            flags: 0x1,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x028F0E20,
            extra: 0xD90,
        },
        R60056df00Root {
            addr: 0x1BB701D8,
            count: 0x0,
            flags: 0x1,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x028F0DA0,
            extra: 0xD7C,
        },
    ],
    // inputlive2
    &[
        R60056df00Root {
            addr: 0x009EDAF8,
            count: 0x0,
            flags: 0x2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0F20,
            extra: 0x1F0F00,
        },
        R60056df00Root {
            addr: 0x009EDB1C,
            count: 0x55,
            flags: 0x3,
            head: 0x1BB60BD0,
            tail: 0x1BB60C00,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0F40,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x0295E0CC,
            count: 0x28,
            flags: 0x3,
            head: 0x0295E754,
            tail: 0x0295E13C,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0EE0,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x0295E0E8,
            count: 0x0,
            flags: 0x2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0EC0,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x0295E104,
            count: 0x0,
            flags: 0x2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0EA0,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x0295E120,
            count: 0x0,
            flags: 0x3,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0E80,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x1BB50038,
            count: 0x0,
            flags: 0x1,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0E20,
            extra: 0xD90,
        },
        R60056df00Root {
            addr: 0x1BB501D8,
            count: 0x0,
            flags: 0x1,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0DA0,
            extra: 0xD7C,
        },
    ],
    // dialog
    &[
        R60056df00Root {
            addr: 0x009EDAF8,
            count: 0x0,
            flags: 0x2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x00A80F20,
            extra: 0xA80F00,
        },
        R60056df00Root {
            addr: 0x009EDB1C,
            count: 0x55,
            flags: 0x3,
            head: 0x1BCC0360,
            tail: 0x1BCC0390,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x00A80F40,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x0295E0CC,
            count: 0x28,
            flags: 0x3,
            head: 0x0295E754,
            tail: 0x0295E13C,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x00A80EE0,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x0295E0E8,
            count: 0x0,
            flags: 0x2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x00A80EC0,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x0295E104,
            count: 0x0,
            flags: 0x2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x00A80EA0,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x0295E120,
            count: 0x0,
            flags: 0x3,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x00A80E80,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x1BCB01D8,
            count: 0x0,
            flags: 0x1,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x00A80DA0,
            extra: 0xDB0,
        },
    ],
    // pause
    &[
        R60056df00Root {
            addr: 0x009EDAF8,
            count: 0x0,
            flags: 0x2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0F20,
            extra: 0x1F0F00,
        },
        R60056df00Root {
            addr: 0x009EDB1C,
            count: 0x55,
            flags: 0x3,
            head: 0x18FB0750,
            tail: 0x18FB0780,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0F40,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x028DE0CC,
            count: 0x28,
            flags: 0x3,
            head: 0x028DE754,
            tail: 0x028DE13C,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0EE0,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x028DE0E8,
            count: 0x0,
            flags: 0x2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0EC0,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x028DE104,
            count: 0x0,
            flags: 0x2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0EA0,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x028DE120,
            count: 0x0,
            flags: 0x3,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0E80,
            extra: 0x0,
        },
        R60056df00Root {
            addr: 0x18FA0038,
            count: 0x0,
            flags: 0x1,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0E20,
            extra: 0xDAC,
        },
        R60056df00Root {
            addr: 0x18FA01D8,
            count: 0x0,
            flags: 0x1,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x0,
            crit_section: 0x001F0DA0,
            extra: 0xD98,
        },
    ],
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R600555510FreelistDump {
    pub head: u32,
    pub count: u32,
    pub lo: u32,
    pub hi: u32,
}
pub const R600_555510_DUMP_FREELIST: [R600555510FreelistDump; 7] = [
    R600555510FreelistDump {
        head: 0x00B40CE0,
        count: 104,
        lo: 0x00B40000,
        hi: 0x00B40CE0,
    },
    R600555510FreelistDump {
        head: 0x001F0CE0,
        count: 104,
        lo: 0x001F0000,
        hi: 0x001F0CE0,
    },
    R600555510FreelistDump {
        head: 0x001F0CE0,
        count: 104,
        lo: 0x001F0000,
        hi: 0x001F0CE0,
    },
    R600555510FreelistDump {
        head: 0x028F0CE0,
        count: 104,
        lo: 0x028F0000,
        hi: 0x028F0CE0,
    },
    R600555510FreelistDump {
        head: 0x001F0CE0,
        count: 104,
        lo: 0x001F0000,
        hi: 0x001F0CE0,
    },
    R600555510FreelistDump {
        head: 0x00A80D20,
        count: 108,
        lo: 0x00A80000,
        hi: 0x00A80D60,
    },
    R600555510FreelistDump {
        head: 0x001F0CE0,
        count: 104,
        lo: 0x001F0000,
        hi: 0x001F0CE0,
    },
];
pub const R600_555510_FREELIST_HEAD_EA: u32 = 0x005C4750;
pub const R600_555510_FREE_MAGIC: u32 = 0x46524545;
pub const R600_555510_NODE_STRIDE: u32 = 0x20;
pub const R600_555510_NEXT_OFFSET: u32 = 0x18;
pub const R600_555510_MAGIC_OFFSET: u32 = 0x1C;

// ---- sub_4800E0 dump: 0x726C28..0x726C50 zero, next 16 B are f32 bits ---
pub const R600_4800E0_ZERO_EA: u32 = 0x00726C28;
pub const R600_4800E0_ZERO_LEN: usize = 0x28;
pub const R600_4800E0_TAIL_EA: u32 = 0x00726C50;
pub const R600_4800E0_DUMP_ZERO_WINDOW: [[u8; 40]; 7] = [[0u8; 40]; 7];
pub const R600_4800E0_DUMP_TAIL_BITS: [[u32; 4]; 7] = [
    [0x42ff0000, 0x43610000, 0x43b04000, 0x43cf8000],
    [0x42ff0000, 0x43610000, 0x43b04000, 0x43cf8000],
    [0x42ff0000, 0x43610000, 0x43b04000, 0x43cf8000],
    [0x42ff0000, 0x43610000, 0x43b04000, 0x43cf8000],
    [0x42ff0000, 0x43610000, 0x43b04000, 0x43cf8000],
    [0x42ff0000, 0x43610000, 0x43b04000, 0x43cf8000],
    [0x42ff0000, 0x43610000, 0x43b04000, 0x43cf8000],
];

// ---- sub_510B00 dump: 0x828FE0 / 0x828FE4 list head+tail, arena values ----
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R600510b00Dump {
    pub base: u32,
    pub size: u32,
    pub bump: u32,
    pub head: u32,
    pub tail: u32,
}
pub const R600_510B00_DUMP: [R600510b00Dump; 7] = [
    R600510b00Dump {
        base: 0x053A1A10,
        size: 0x007FFF9C,
        bump: 0x053DDCA0,
        head: 0x053A48A0,
        tail: 0x053A48A0,
    },
    R600510b00Dump {
        base: 0x02A11A10,
        size: 0x007FFF9C,
        bump: 0x02A4FD40,
        head: 0x02A148A0,
        tail: 0x02A148A0,
    },
    R600510b00Dump {
        base: 0x02AC1A10,
        size: 0x007FFF9C,
        bump: 0x02ACCE80,
        head: 0x00000000,
        tail: 0x00000000,
    },
    R600510b00Dump {
        base: 0x02A31A10,
        size: 0x007FFF9C,
        bump: 0x02A6D940,
        head: 0x02A348A0,
        tail: 0x02A348A0,
    },
    R600510b00Dump {
        base: 0x02A11A10,
        size: 0x007FFF9C,
        bump: 0x02A4DEE0,
        head: 0x02A148A0,
        tail: 0x02A148A0,
    },
    R600510b00Dump {
        base: 0x02A11A10,
        size: 0x007FFF9C,
        bump: 0x02A11A20,
        head: 0x00000000,
        tail: 0x00000000,
    },
    R600510b00Dump {
        base: 0x02991A10,
        size: 0x007FFF9C,
        bump: 0x029B3620,
        head: 0x00000000,
        tail: 0x00000000,
    },
];
pub const R600_510B00_HEAD_EA: u32 = 0x00828FE0;
pub const R600_510B00_TAIL_EA: u32 = 0x00828FE4;

// ---- save tables (sub_451750 / sub_4512A0): identical in all 7 dumps -----
pub const R600_SAVE_KEY_FIELDS: [u32; 7] = [1, 2, 2, 2, 2, 1, 1];
pub const R600_SAVE_RECORD_SIZES: [u32; 7] = [0x28, 0xa8, 0xc, 0x22b0, 0xac, 0x6c, 0x150];
pub const R600_SAVE_RECORD_PTRS: [u32; 7] = [
    0x00679678, 0x006796A0, 0x00679748, 0x00679754, 0x0067BA04, 0x0067BAB0, 0x0067BB1C,
];
pub const R600_SAVE_STREAM_SLOTS: [u32; 7] = [
    0x00679650, 0x00679654, 0x0067965C, 0x00679660, 0x00679658, 0x00679664, 0x00679668,
];
pub const R600_SAVE_STREAM_PTRS: [u32; 7] = [
    0x005C45BE, 0x005C45D8, 0x005C45F2, 0x005C460C, 0x005C4626, 0x005C45A4, 0x005C458A,
];
pub const R600_SAVE_RECORD_NONZERO_BYTES: [[u32; 7]; 7] = [[0u32; 7]; 7];
pub const R600_4512A0_CATEGORY: u32 = 0;
// ===========================================================================
// sub_546BB4 @ 0x00546BB4 — exit wrapper (41 B, 5 callers)
// ===========================================================================
//
//   push ebx; push edx
//   mov ebx, eax                     ; preserve exit code
//   call [0x5C3A28]                  ; currently 0x546BB0: ret (nullsub)
//   cmpb [0x9EED30], 0
//   jne skip
//   mov edx, 0xFF
//   mov eax, 0x10
//   call 0x562A4C                    ; _FiniRtns(al=0x10, dl=0xFF)
// skip:
//   mov eax, ebx
//   call 0x546BE0                    ; process-exit path, never returns
//
// The Hex-Rays line prints `_FiniRtns()` with no arguments; the disassembly
// shows the two registers: the priority filter is [0x10, 0xFF].  The leading
// `call [0x5C3A28]` is the same nullsub that `sub_546BE0` calls on both sides,
// so it is an atexit lock/unlock hook (both pointers are 0x546BB0 in the dumps).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R600546bb4Plan {
    /// `call [0x5C3A28]` before the flag test (nullsub in every dump).
    pub atexit_lock_call: bool,
    /// `Some((al, dl))` when the low byte of `dword_9EED30` is zero.
    pub fini_rtns_args: Option<(u8, u8)>,
    /// `call 0x546BE0` after the optional `_FiniRtns` (noreturn).
    pub exit_helper_call: bool,
}

pub fn r600_546bb4_plan(fini_flag_dword: u32) -> R600546bb4Plan {
    let low_byte_is_zero = (fini_flag_dword as u8) == 0;
    R600546bb4Plan {
        atexit_lock_call: true,
        fini_rtns_args: if low_byte_is_zero {
            Some((R600_546BB4_FINI_PRIO_LO, R600_546BB4_FINI_PRIO_HI))
        } else {
            None
        },
        exit_helper_call: true,
    }
}

// ===========================================================================
// sub_5571D0 @ 0x005571D0 — list probe then vtable+0x2C dispatch (40 B, 5 callers)
// ===========================================================================
//
//   mov ecx, eax; mov edx, eax       ; ecx=edx=this (input a1)
//   mov eax, 0x9EC33C
//   call 0x56E180                    ; probe index in list rooted at 0x9EC33C
//   cmp eax, -1
//   jne dispatch
//   mov eax, 1; ret                  ; not present -> return 1
// dispatch:
//   mov edx, [ecx+8]                 ; vtable
//   mov eax, ecx
//   call [edx+0x2C]                  ; return virtual method slot 11
//
// `sub_56E180` immediately enters `*(root+24)` (`root[6]`) as a critical
// section.  In every dump 0x9EC33C is 16 zero dwords, i.e. the list created by
// `sub_571590` -> `sub_56E540(&unk_9EC33C, sub_571430)` was never initialised in
// these states, so the live snapshots contain no call of this function.
// Round650 ran each dump's own bytes plus the real 56E180 on a scratch list
// injected at 0x9EC33C (emulator copy only): probe == -1 -> return 1 and
// probe in {0,1,2} -> vtable slot return are both observed (R650_5571D0_ORACLE_*,
// docs/data/round650_a3_oracle.json).  The live root stays 16 zero dwords.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R6005571d0AfterProbe {
    /// probe returned -1 -> `mov eax, 1; ret`
    ReturnOne,
    /// probe returned an index -> `call [ [a1+8] + 0x2C ]`
    CallSlot2c,
}

pub fn r600_5571d0_after_probe(probe_index: i32) -> R6005571d0AfterProbe {
    if probe_index == -1 {
        R6005571d0AfterProbe::ReturnOne
    } else {
        R6005571d0AfterProbe::CallSlot2c
    }
}

/// True only if the probe root carries a non-null critical-section pointer at
/// `root + 0x18` (dword index 6), which `sub_56E540` requires before any
/// probe can succeed.  Every observed dump has this dword zero.
pub fn r600_5571d0_probe_root_initialized(root: &[u32; 16]) -> bool {
    root[6] != 0
}

/// Probe-index model for sub_56E180 on a chain of node ids. `this_pos` is the
/// index of the target node (None if absent) and `ordered` selects the
/// id-comparator mode (threshold = this_id): the walk stops at the first node
/// whose id is greater than this_id even if the target is later in the chain.
/// Reproduces the probe column of the seven-dump Round650 oracle.
pub fn r650_5571d0_probe_index(
    chain: &[u32],
    this_id: u32,
    this_pos: Option<usize>,
    ordered: bool,
) -> i32 {
    let mut i = 0usize;
    while i < chain.len() {
        if this_pos == Some(i) {
            return i as i32;
        }
        if ordered && chain[i] > this_id {
            return -1;
        }
        i += 1;
    }
    -1
}

// ===========================================================================
// sub_548280 @ 0x00548280 — BNK bank size lookup (35 B, 5 callers)
// ===========================================================================
//
//   cmpb [0x9EF370], 0 ; je -> return -10 (0xFFFFFFF6)
//   edx = eax
//   shl eax, 2 ; sub eax, edx          ; eax = 3*a1
//   eax = dword_9F0038[eax]            ; table[3*a1]
//   eax = [eax+8]
//   ret
//
// Callers (`sub_4206F0`, `sub_525EB0`) take the result as the size passed to
// `sub_545990(..., size)`.  The objects are BNK archives ("BNKl" magic).  Slot
// i is a 12-byte row (ptr, ptr, 0); all seven dumps populate slots 0..7, and
// the dumped `*(u32*)(ptr+8)` is the header's size word.

pub fn r600_548280_slot_entry(table_dwords: &[u32], index: usize) -> Option<u32> {
    table_dwords.get(index * R600_548280_SLOT_DWORDS).copied()
}

/// Model of the final `[ (dword_9F0038[3*a1]) + 8 ]` with the flag gate.
/// `None` means the table row is null (the retail code would dereference null).
pub fn r600_548280_result(flag: u8, entry: u32, field_plus8: u32) -> Option<i32> {
    if flag == 0 {
        return Some(R600_548280_DISABLED_RETURN);
    }
    if entry == 0 {
        return None;
    }
    Some(field_plus8 as i32)
}

// ===========================================================================
// sub_56DF00 @ 0x0056DF00 — release list critical section / clear field (35 B, 5 callers)
// ===========================================================================
//
//   edx = eax (the list root)
//   test byte [eax+4], 2
//   jne release
//   mov dword [edx+0x18], 0 ; ret          ; clear only
// release:
//   mov eax, [edx+0x18]
//   call 0x555510                          ; DeleteCriticalSection + freelist push
//   mov dword [edx+0x18], 0 ; ret
//
// All live comparator-0x56DDA0 list roots in the seven dumps carry a non-null
// 0x20-aligned critical-section pointer at +0x18; flags are 2/3 (bit1 set ->
// 555510 branch) or 1 (bit1 clear -> clear-only branch).  `sub_555510` writes
// magic 0x46524545 at +28 and links +24; the current 5C4750 freelist has 104
// nodes (dialog: 108), every one carrying that magic and the +24 link.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R60056df00Plan {
    /// flags bit1 clear: only `[root+0x18] = 0`
    ClearField18Only,
    /// flags bit1 set: `sub_555510([root+0x18]); [root+0x18] = 0`
    ReleaseVia555510ThenClear(u32),
}

pub fn r600_56df00_plan(flags: u32, field18: u32) -> R60056df00Plan {
    if flags & R600_56DF00_FLAG_MASK != 0 {
        R60056df00Plan::ReleaseVia555510ThenClear(field18)
    } else {
        R60056df00Plan::ClearField18Only
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R600555510Push {
    pub new_head: u32,
    pub node_next: u32,
    pub node_magic: u32,
}

/// `sub_555510(node)`: delete the critical section, store the old freelist
/// head in `node+0x18` (v1[1].DebugInfo), store the FREE magic 0x46524545 in
/// `node+0x1C` (v1[1].LockCount = 1179796805), then `dword_5C4750 = node`.
pub fn r600_555510_push(old_head: u32, node: u32) -> R600555510Push {
    R600555510Push {
        new_head: node,
        node_next: old_head,
        node_magic: R600_555510_FREE_MAGIC,
    }
}

// ===========================================================================
// sub_451750 @ 0x00451750 — save-record iterator step wrapper (31 B, 5 callers)
// ===========================================================================
//
//   mov ebx, [ebp-4]   ; EBX = incoming EDX = a2 (record buffer)
//   mov edx, [ebp-8]   ; EDX = incoming EAX = a1 (cursor pointer)
//   xor eax, eax       ; EAX = 0
//   call 0x4516E0      ; ECX stays = incoming ECX = a3 (category)
//
// `sub_4516E0(a1@edx cursor, a2@ecx category, a3@ebx buffer)`:
//   if (*cursor == 0) return 0;
//   do { v5 = sub_4536F0(category, *cursor, buffer); ++*cursor;
//        if (v5 != 0 && *buffer != 0) return 1; } while (v5 != 0);
//   *cursor = 0; return 0;
//
// The dump's seven savedata category records are all zero, so *buffer == 0:
// a successful read keeps scanning, and only the cursor reset / exhaust path
// remains.  The function itself is no longer a plain "next" because it tests
// buffer[0] after the read.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R600SaveLayout {
    pub key_fields: u32,
    pub record_size: u32,
    pub record_ptr: u32,
    pub stream_slot: u32,
    pub stream_ptr: u32,
}

pub fn r600_save_layout(category: usize) -> Option<R600SaveLayout> {
    if category >= R600_SAVE_KEY_FIELDS.len() {
        return None;
    }
    Some(R600SaveLayout {
        key_fields: R600_SAVE_KEY_FIELDS[category],
        record_size: R600_SAVE_RECORD_SIZES[category],
        record_ptr: R600_SAVE_RECORD_PTRS[category],
        stream_slot: R600_SAVE_STREAM_SLOTS[category],
        stream_ptr: R600_SAVE_STREAM_PTRS[category],
    })
}

/// Pure model of the `sub_4516E0` loop.  `read(index)` returns true when
/// `sub_4536F0(category, index, buffer)` returned nonzero; `record_first_dword`
/// is `*buffer` (the first dword `sub_4536F0` loaded into the buffer).
pub fn r600_4516e0_advance<R>(cursor: &mut u32, record_first_dword: &mut u32, mut read: R) -> u8
where
    R: FnMut(i32) -> bool,
{
    if *cursor == 0 {
        return 0;
    }
    loop {
        let v5 = read(*cursor as i32);
        *cursor += 1;
        if v5 && *record_first_dword != 0 {
            return 1;
        }
        if !v5 {
            *cursor = 0;
            return 0;
        }
    }
}

// ===========================================================================
// sub_4800E0 @ 0x004800E0 — fixed 40-byte memset of 0x726C28 (26 B, 5 callers)
// ===========================================================================
//
// The Hex-Rays line reads `return memset_(this, 0)` (a __thiscall-looking
// illusion).  The bytes are:
//   push ebx; push edx; push ebp; mov ebp, esp
//   mov ebx, 0x28
//   mov eax, 0x726C28
//   xor edx, edx
//   call 0x546C10                  ; memset_(eax=dest, edx=fill, ebx=len)
//   pop ebp; pop edx; pop ebx; ret
//
// `memset_` at 0x546C10 expands dl into all four fill bytes and forwards
// eax=dest, ecx=len to the dword loop at 0x562AA0.  So this is
// `memset(0x726C28, 0, 0x28)` — a fixed 40-byte global, not `this`.

pub const R600_4800E0_FILL_BYTE: u8 = 0;
pub const R600_4800E0_WINDOW_PLUS_TAIL: usize = 56;

/// Apply the fixed 40-byte zeroing to a 56-byte view of `0x726C28..0x726C60`.
/// The last 16 bytes (four f32 at 0x726C50) are untouched.
pub fn r600_4800e0_apply(window: &mut [u8; R600_4800E0_WINDOW_PLUS_TAIL]) {
    for b in &mut window[..R600_4800E0_ZERO_LEN] {
        *b = R600_4800E0_FILL_BYTE;
    }
}

// ===========================================================================
// sub_4512A0 @ 0x004512A0 — category-0 record write wrapper (25 B, 5 callers)
// ===========================================================================
//
//   mov edx, [ebp-4]   ; EDX = incoming EAX = a1 (key record)
//   xor eax, eax       ; EAX = category 0
//   call 0x450D70      ; ECX stays = incoming ECX = a2 (context)
//
// `sub_450D70(category, key, ctx)`:
//   v6 = dword_5B0718[category]              ; number of key dwords
//   if (v6 > 1 && key[1] < 1) return 0;
//   if (category == 1 && dword_7C4B80 != dword_67BE74[0]) sub_4500D0(ctx);
//   buf = off_5B07A0[category];               ; category record buffer
//   for (i=1; ; ++i) {
//       if (sub_4536F0(category, i, buf)==0) { ... sub_4502A0/sub_453660; return 1; }
//       if (*buf == 0) continue;
//       if (key[0] != buf[0] || (v6>1 && key[1]!=buf[1])) continue;
//       return sub_453660(category, i, ctx) != 0 ? 1 : 0;
//   }
//
// With category 0 the guard is disabled (5B0718[0] == 1); the dump's category
// table and the seven zeroed record blocks are the fixed inputs pinned below.

pub const R600_4512A0_FORWARD_EAX: u32 = R600_4512A0_CATEGORY;

/// True when the `v6 > 1 && key[1] < 1` early-return guard fires.
pub fn r600_450d70_key_guard(key_fields: u32, key_second: u32) -> bool {
    key_fields > 1 && key_second < 1
}

/// The two-dword key equality used after `*buf != 0`.
pub fn r600_450d70_key_matches(key: [u32; 2], record: [u32; 2], key_fields: u32) -> bool {
    key[0] == record[0] && (key_fields <= 1 || key[1] == record[1])
}

// ===========================================================================
// sub_510B00 @ 0x00510B00 — reset the 0x828FE0 block-list globals (21 B, 5 callers)
// ===========================================================================
//
//   xor edx, edx
//   mov [0x828FE4], edx                ; list tail = 0
//   mov [0x828FE0], edx                ; list head = 0
//   ret
//
// `sub_510B60` appends the bump-allocated block (starting at 0x828FD8) to this
// singly linked list (head 828FE0 / tail 828FE4); `sub_510C00` walks/clears it.
// 0x828FD4 = 0x7FFF9C is the arena limit in every dump.  Four dumps have a
// non-null head == tail inside that arena (aligned 0x20); three have both zero.

pub fn r600_510b00_reset(head: &mut u32, tail: &mut u32) {
    *head = 0;
    *tail = 0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r600u_546bb4_dump_fini_flag_hooks_and_prio() {
        for (i, d) in R600_546BB4_DUMP.iter().enumerate() {
            assert_eq!(d.fini_flag_dword, 0, "{}", R600_DUMP_NAMES[i]);
            assert_eq!(d.fini_flag_dword as u8, 0);
            assert_eq!(d.atexit_hook, 0x00546BB0, "{}", R600_DUMP_NAMES[i]);
            assert_eq!(d.exit_helper_hook, 0x00546BB0);
            assert_eq!(d.c5fdc, 0);
            assert_eq!(d.c5f94, 0);
            assert_eq!(d.c5f88, 0x00560B04);
            let p = r600_546bb4_plan(d.fini_flag_dword);
            assert!(p.atexit_lock_call);
            assert_eq!(p.fini_rtns_args, Some((0x10, 0xFF)));
            assert!(p.exit_helper_call);
        }
        assert_eq!(R600_546BB4_ATEXIT_STUB_BYTE, 0xC3);
        assert_eq!(R600_546BB4_FINI_PRIO_LO, 0x10);
        assert_eq!(R600_546BB4_FINI_PRIO_HI, 0xFF);
        assert_eq!(R600_546BB4_FINI_TABLE, 0x00562A4C);
        assert_eq!(R600_546BB4_EXIT_HELPER, 0x00546BE0);
        assert_eq!(R600_546BB4_EA, 0x00546BB4);
        assert_eq!(R600_546BB4_SIZE, 41);
        assert_eq!(R600_546BB4_FNV1A64, 0x7CD2B253347BFE54);
        // only the low byte is compared (`cmpb [0x9EED30], 0`)
        assert_eq!(r600_546bb4_plan(0x100).fini_rtns_args, Some((0x10, 0xFF)));
        assert_eq!(r600_546bb4_plan(0x101).fini_rtns_args, None);
        assert_eq!(
            r600_546bb4_plan(0xFF00_0000).fini_rtns_args,
            Some((0x10, 0xFF))
        );
        assert_eq!(r600_546bb4_plan(0x0000_0001).fini_rtns_args, None);
    }

    #[test]
    fn r648_z3_5571d0_session_counter_and_caller_gate_zero() {
        assert_eq!(R600_5571D0_SESSION_COUNTER, 0x005C_7640);
        assert_eq!(R600_5571D0_SESSION_COUNTER_DUMPS, [0; 7]);
        assert_eq!(R600_5571D0_REGISTER_GATE_FN, 0x004F_23A0);
        assert_eq!(R600_5571D0_REGISTER_GATE_826518, [0; 7]);
        // 5715B0 does `if (++dword_5C7640 == 1) sub_5562A0(sub_571590)`;
        // with the counter 0 in all dumps the init callback was never added.
        assert!(R600_5571D0_SESSION_COUNTER_DUMPS.iter().all(|&v| v == 0));
        // 4F23A0 only enters its body when dword_826518 == 3.
        assert!(R600_5571D0_REGISTER_GATE_826518.iter().all(|&v| v != 3));
    }

    #[test]
    fn r600u_5571d0_dump_probe_root_zero_no_live_dispatch() {
        for (i, d) in R600_5571D0_DUMP.iter().enumerate() {
            assert_eq!(d.probe_root, [0u32; 16], "{}", R600_DUMP_NAMES[i]);
            assert!(!r600_5571d0_probe_root_initialized(&d.probe_root));
        }
        // dword index 6 is root+0x18: the critical section consumed by 56E180.
        assert_eq!(R600_5571D0_DUMP[0].probe_root[6], 0);
        assert_eq!(R600_5571D0_PROBE_ROOT_EA, 0x009EC33C);
        assert_eq!(R600_5571D0_PROBE_FN, 0x0056E180);
        assert_eq!(R600_5571D0_VTABLE_SLOT, 0x2C);
        assert_eq!(R600_5571D0_ROOT_INIT_FN, 0x00571590);
        assert_eq!(R600_5571D0_EA, 0x005571D0);
        assert_eq!(R600_5571D0_SIZE, 40);
        assert_eq!(R600_5571D0_FNV1A64, 0x17A0640AAAF291B0);
        assert_eq!(r600_5571d0_after_probe(-1), R6005571d0AfterProbe::ReturnOne);
        assert_eq!(r600_5571d0_after_probe(0), R6005571d0AfterProbe::CallSlot2c);
        assert_eq!(
            r600_5571d0_after_probe(17),
            R6005571d0AfterProbe::CallSlot2c
        );
        assert_eq!(
            r600_5571d0_after_probe(i32::MIN),
            R6005571d0AfterProbe::CallSlot2c
        );
        let mut synthesized = [0u32; 16];
        synthesized[6] = 0x001F_0EE0;
        assert!(r600_5571d0_probe_root_initialized(&synthesized));
    }

    /// Round 650 group a3: 7/7 dumps ran their own 5571D0 together with the
    /// REAL probe 0x56E180 (97 B) on a scratch list injected at the live root
    /// address 0x9EC33C (only the emulator copy is written).  Both return-1
    /// branches and the vtable+0x2C dispatch are observed, including the
    /// comparator short-circuit.  The live root is still 16 zero dwords, so
    /// these snapshots contain no live call; the oracle closes the previously
    /// stubbed probe.  Numbers: docs/data/round650_a3_oracle.json.
    #[test]
    fn r650_a3_5571d0_seven_dump_oracle_real_probe_both_branches() {
        assert_eq!(R650_5571D0_PROBE_EA, 0x0056_E180);
        assert_eq!(R650_5571D0_PROBE_EA, R600_5571D0_PROBE_FN);
        assert_eq!(R650_5571D0_PROBE_SIZE, 97);
        assert_eq!(R650_5571D0_PROBE_FNV1A64, 0x9A5E_939D_06C3_C30E);
        assert_eq!(
            R650_5571D0_PROBE_SHA256,
            "2fbb1b8470fa7be12c9b4ae29be3a9424d30ca7f4e7b8b774243efb135f03543"
        );
        assert_eq!(R650_5571D0_ORACLE_NAMES.len(), 11);
        assert_eq!(R650_5571D0_ORACLE_RET[0], 1);
        assert_eq!(R650_5571D0_ORACLE_RET[1], R650_5571D0_ORACLE_SLOT_RET);
        // case 9: the vtable slot itself returned 0 and 5571D0 returned 0.
        assert_eq!(R650_5571D0_ORACLE_RET[9], 0);
        assert_eq!(
            R650_5571D0_ORACLE_SLOT_CALLS,
            [0, 1, 1, 0, 0, 1, 0, 0, 0, 1, 0]
        );
        assert_eq!(
            R650_5571D0_ORACLE_CMP_CALLS,
            [0, 0, 0, 0, 3, 2, 2, 1, 0, 0, 0]
        );
        for i in 0..11 {
            let hit = R650_5571D0_ORACLE_PROBE[i] != -1;
            assert_eq!(
                R650_5571D0_ORACLE_SLOT_CALLS[i] as usize,
                usize::from(hit),
                "{}",
                R650_5571D0_ORACLE_NAMES[i]
            );
            assert_eq!(
                r600_5571d0_after_probe(R650_5571D0_ORACLE_PROBE[i]),
                if hit {
                    R6005571d0AfterProbe::CallSlot2c
                } else {
                    R6005571d0AfterProbe::ReturnOne
                },
                "{}",
                R650_5571D0_ORACLE_NAMES[i]
            );
        }
        // Rust probe-index model vs the observed probe EAX, one call per case.
        let p = &R650_5571D0_ORACLE_PROBE;
        assert_eq!(r650_5571d0_probe_index(&[], 0x55, None, false), p[0]);
        assert_eq!(r650_5571d0_probe_index(&[0x77], 0x77, Some(0), false), p[1]);
        assert_eq!(
            r650_5571d0_probe_index(&[0x11, 0x22, 0x33], 0x33, Some(2), false),
            p[2]
        );
        assert_eq!(
            r650_5571d0_probe_index(&[0x11, 0x22, 0x33], 0x99, None, false),
            p[3]
        );
        assert_eq!(r650_5571d0_probe_index(&[10, 20, 30], 15, None, true), p[4]);
        assert_eq!(r650_5571d0_probe_index(&[10, 20], 20, Some(1), true), p[5]);
        assert_eq!(
            r650_5571d0_probe_index(&[10, 20, 5], 5, Some(2), true),
            p[6]
        );
        assert_eq!(r650_5571d0_probe_index(&[], 9, None, true), p[7]);
        assert_eq!(r650_5571d0_probe_index(&[], 0, None, false), p[8]);
        assert_eq!(r650_5571d0_probe_index(&[0x77], 0x77, Some(0), false), p[9]);
        assert_eq!(r650_5571d0_probe_index(&[1], 2, None, false), p[10]);
    }

    #[test]
    fn r600u_548280_dump_bnk_sizes_and_disabled_return() {
        let mut total_valid = 0usize;
        let mut table = [0u32; 24];
        for (di, d) in R600_548280_DUMP.iter().enumerate() {
            assert_eq!(d.flag, 1, "{}", R600_DUMP_NAMES[di]);
            for i in 0..8 {
                table[3 * i] = d.ptrs[i];
                table[3 * i + 1] = d.ptrs[i];
                table[3 * i + 2] = 0;
            }
            for i in 0..8 {
                let entry = r600_548280_slot_entry(&table, i).unwrap();
                assert_eq!(entry, d.ptrs[i], "{} slot {i}", R600_DUMP_NAMES[di]);
                if entry == 0 {
                    assert_eq!(d.sizes[i], 0);
                    assert_eq!(d.magic[i], 0);
                    assert_eq!(r600_548280_result(d.flag, entry, d.sizes[i]), None);
                } else {
                    total_valid += 1;
                    assert_eq!(d.magic[i], R600_548280_BNKL_MAGIC);
                    assert_eq!(d.magic[i], 0x6C4B_4E42); // "BNKl"
                    assert_eq!(
                        r600_548280_result(d.flag, entry, d.sizes[i]),
                        Some(d.sizes[i] as i32),
                        "{} slot {i}",
                        R600_DUMP_NAMES[di]
                    );
                    assert_eq!(
                        d.sizes[i],
                        d.sizes[i] & 0xFFFF_FFFF,
                        "size word is the u32 read at ptr+8"
                    );
                }
            }
        }
        assert_eq!(total_valid, 8 * 6 + 1);
        assert_eq!(
            R600_548280_DUMP[0].sizes,
            [0x430, 0x88, 0x9D0, 0x8C, 0x65C, 0x790, 0x150, 0x894]
        );
        assert_eq!(R600_548280_DUMP[1].sizes[1], 0x90);
        assert_eq!(R600_548280_DUMP[5].sizes, [0x300, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(R600_548280_DUMP[5].ptrs[0], 0x6871_4C8);
        assert_eq!(R600_548280_ENTRY_EA, 0x009F_0038);
        assert_eq!(R600_548280_SIZE_OFFSET, 8);
        assert_eq!(R600_548280_SLOT_DWORDS, 3);
        assert_eq!(R600_548280_VALID_SLOTS, 8);
        assert_eq!(R600_548280_EA, 0x0054_8280);
        assert_eq!(R600_548280_SIZE, 35);
        assert_eq!(R600_548280_FNV1A64, 0xFB69_46C1_4507_0A3C);
        // flag==0 short-circuits to -10 without touching the table
        assert_eq!(r600_548280_result(0, 0, 0), Some(-10));
        assert_eq!(r600_548280_result(0, 0x1234, 0x430), Some(-10));
        assert_eq!(r600_548280_result(1, 0, 0), None);
        assert_eq!(r600_548280_result(1, 0x1234, 0x430), Some(0x430));
        assert_eq!(R600_548280_DISABLED_RETURN, -10);
        // the 8-slot table ends after 24 dwords; index 8 is out of this slice
        assert_eq!(r600_548280_slot_entry(&table, 8), None);
    }

    #[test]
    fn r600u_56df00_dump_root_flags_and_555510_freelist() {
        const RELEASE_COUNTS: [usize; 7] = [6, 6, 6, 6, 6, 6, 6];
        const FREELIST_COUNTS: [u32; 7] = [104, 104, 104, 104, 104, 108, 104];
        for (di, roots) in R600_56DF00_DUMP_ROOTS.iter().enumerate() {
            let mut released = 0usize;
            let mut clear_only = 0usize;
            for r in roots.iter() {
                assert_eq!(r.compare, R600_56DF00_COMPARATOR);
                assert_eq!(r.context, 0);
                assert_ne!(r.crit_section, 0);
                assert_eq!(r.crit_section % 0x20, 0);
                let plan = r600_56df00_plan(r.flags, r.crit_section);
                if r.flags & R600_56DF00_FLAG_MASK != 0 {
                    assert_eq!(
                        plan,
                        R60056df00Plan::ReleaseVia555510ThenClear(r.crit_section)
                    );
                    released += 1;
                } else {
                    assert_eq!(plan, R60056df00Plan::ClearField18Only);
                    clear_only += 1;
                }
                if r.head == 0 {
                    assert_eq!(r.tail, 0);
                    assert_eq!(r.count, 0);
                } else {
                    assert_ne!(r.tail, 0);
                    assert_ne!(r.count, 0);
                }
            }
            assert_eq!(released, RELEASE_COUNTS[di], "{}", R600_DUMP_NAMES[di]);
            assert_eq!(clear_only, roots.len() - released);
            let f = R600_555510_DUMP_FREELIST[di];
            assert_eq!(f.count, FREELIST_COUNTS[di], "{}", R600_DUMP_NAMES[di]);
            assert_eq!(
                f.count,
                (f.hi - f.lo) / R600_555510_NODE_STRIDE + 1,
                "{} freelist covers every 0x20 slot from lo to hi",
                R600_DUMP_NAMES[di]
            );
            assert!(f.head >= f.lo && f.head <= f.hi);
            if di != 5 {
                assert_eq!(f.head, f.hi);
            }
        }
        // pairfinal root list structure: 8 roots, flags [2,3,3,2,2,3,1,1]
        let pf = R600_56DF00_DUMP_ROOTS[0];
        assert_eq!(pf.len(), 8);
        assert_eq!(pf[0].addr, 0x009E_DAF8);
        assert_eq!(pf[1].addr, 0x009E_DB1C);
        assert_eq!(
            pf.iter().map(|r| r.flags).collect::<Vec<_>>(),
            vec![2, 3, 3, 2, 2, 3, 1, 1]
        );
        assert_eq!(pf[1].count, 0x55);
        assert_eq!(pf[2].count, 0x28);
        assert_eq!(pf[0].crit_section, 0x00B4_0F20);
        assert_eq!(R600_56DF00_DUMP_ROOTS[5].len(), 7);
        assert_eq!(R600_56DF00_COMPARATOR, 0x0056_DDA0);
        assert_eq!(R600_56DF00_FLAG_MASK, 2);
        assert_eq!(R600_56DF00_CLEARED_FIELD_OFFSET, 0x18);
        assert_eq!(R600_56DF00_EA, 0x0056_DF00);
        assert_eq!(R600_56DF00_SIZE, 35);
        assert_eq!(R600_56DF00_FNV1A64, 0xA3F0_7A4C_E96F_3AFD);
        // 555510 magic is 1179796805 = 0x46524545 ("FREE")
        assert_eq!(R600_555510_FREE_MAGIC, 1_179_796_805);
        assert_eq!(R600_555510_FREE_MAGIC, 0x4652_4545);
        assert_eq!(R600_555510_NODE_STRIDE, 0x20);
        assert_eq!(R600_555510_NEXT_OFFSET, 0x18);
        assert_eq!(R600_555510_MAGIC_OFFSET, 0x1C);
        assert_eq!(R600_555510_FREELIST_HEAD_EA, 0x005C_4750);
        let p0 = r600_555510_push(0, 0x001F_0000);
        assert_eq!(p0.new_head, 0x001F_0000);
        assert_eq!(p0.node_next, 0);
        assert_eq!(p0.node_magic, 0x4652_4545);
        let p1 = r600_555510_push(p0.new_head, 0x001F_0020);
        assert_eq!(p1.new_head, 0x001F_0020);
        assert_eq!(p1.node_next, 0x001F_0000);
        assert_eq!(p1.node_magic, 0x4652_4545);
        // synthetic clear-only input (flags bit1 clear) and release input
        assert_eq!(r600_56df00_plan(1, 0xABC), R60056df00Plan::ClearField18Only);
        assert_eq!(
            r600_56df00_plan(3, 0xABC),
            R60056df00Plan::ReleaseVia555510ThenClear(0xABC)
        );
        assert_eq!(r600_56df00_plan(0, 0), R60056df00Plan::ClearField18Only);
    }

    #[test]
    fn r600u_451750_dump_save_layout_and_iter_step_model() {
        for (di, row) in R600_SAVE_RECORD_NONZERO_BYTES.iter().enumerate() {
            assert_eq!(*row, [0u32; 7], "{}", R600_DUMP_NAMES[di]);
        }
        assert_eq!(R600_SAVE_KEY_FIELDS, [1, 2, 2, 2, 2, 1, 1]);
        assert_eq!(
            R600_SAVE_RECORD_SIZES,
            [0x28, 0xA8, 0x0C, 0x22B0, 0xAC, 0x6C, 0x150]
        );
        assert_eq!(R600_SAVE_RECORD_PTRS[0], 0x679678);
        assert_eq!(R600_SAVE_RECORD_PTRS[6], 0x67BB1C);
        assert_eq!(R600_SAVE_STREAM_SLOTS[0], 0x679650);
        assert_eq!(R600_SAVE_STREAM_PTRS[0], 0x5C45BE);
        assert_eq!(R600_SAVE_STREAM_PTRS[6], 0x5C458A);
        for i in 0..7 {
            let layout = r600_save_layout(i).unwrap();
            assert_eq!(layout.key_fields, R600_SAVE_KEY_FIELDS[i]);
            assert_eq!(layout.record_size, R600_SAVE_RECORD_SIZES[i]);
            assert_eq!(layout.record_ptr, R600_SAVE_RECORD_PTRS[i]);
            assert_eq!(layout.stream_slot, R600_SAVE_STREAM_SLOTS[i]);
            assert_eq!(layout.stream_ptr, R600_SAVE_STREAM_PTRS[i]);
            if i < 6 {
                assert_eq!(
                    layout.record_ptr + layout.record_size,
                    R600_SAVE_RECORD_PTRS[i + 1],
                    "category {i} record block is adjacent to the next one"
                );
            }
        }
        assert_eq!(r600_save_layout(7), None);
        assert_eq!(R600_451750_EA, 0x0045_1750);
        assert_eq!(R600_451750_SIZE, 31);
        assert_eq!(R600_451750_FNV1A64, 0x1520_FFEC_75D5_642C);
        // `sub_4516E0` loop with the dump's zero first record dword: successful
        // reads keep scanning until the first failed read resets the cursor.
        let mut seen = Vec::new();
        let mut cursor = 1u32;
        let mut first_dword = 0u32; // dump: every category record block is zero
        let ret = r600_4516e0_advance(&mut cursor, &mut first_dword, |i| {
            seen.push(i);
            i <= 2
        });
        assert_eq!(ret, 0);
        assert_eq!(cursor, 0);
        assert_eq!(seen, vec![1, 2, 3]);
        // a nonzero first dword stops after the cursor increment
        let mut cursor = 1u32;
        let mut first_dword = 7u32;
        let ret = r600_4516e0_advance(&mut cursor, &mut first_dword, |_| true);
        assert_eq!(ret, 1);
        assert_eq!(cursor, 2);
        // cursor 0 short-circuits before any read
        let mut cursor = 0u32;
        let mut first_dword = 7u32;
        let mut called = false;
        let ret = r600_4516e0_advance(&mut cursor, &mut first_dword, |_| {
            called = true;
            true
        });
        assert_eq!(ret, 0);
        assert!(!called);
        // first failed read: ++cursor happens, then *cursor is reset to 0
        let mut cursor = 5u32;
        let mut first_dword = 7u32;
        let ret = r600_4516e0_advance(&mut cursor, &mut first_dword, |_| false);
        assert_eq!(ret, 0);
        assert_eq!(cursor, 0);
    }

    #[test]
    fn r600u_4800e0_dump_zero_window_and_float_tail() {
        let expected_tail = [0x42FF_0000u32, 0x4361_0000, 0x43B0_4000, 0x43CF_8000];
        let expected_f32 = [127.5f32, 225.0, 352.5, 415.0];
        for i in 0..7 {
            assert_eq!(R600_4800E0_DUMP_ZERO_WINDOW[i], [0u8; 40]);
            assert_eq!(R600_4800E0_DUMP_TAIL_BITS[i], expected_tail);
            let mut window = [0xA5u8; R600_4800E0_WINDOW_PLUS_TAIL];
            let mut tail_before = [0u8; 16];
            tail_before.copy_from_slice(&window[40..]);
            r600_4800e0_apply(&mut window);
            assert_eq!(&window[..40], &R600_4800E0_DUMP_ZERO_WINDOW[i][..]);
            assert_eq!(&window[40..], &tail_before[..]);
        }
        for (i, bits) in expected_tail.iter().enumerate() {
            let f = f32::from_bits(*bits);
            assert_eq!(f, expected_f32[i]);
            assert_eq!((f - expected_f32[i]).abs(), 0.0_f32);
            assert!((f - expected_f32[i]).abs() <= 1e-6_f32);
        }
        assert_eq!(R600_4800E0_ZERO_LEN, 0x28);
        assert_eq!(R600_4800E0_ZERO_EA, 0x0072_6C28);
        assert_eq!(R600_4800E0_TAIL_EA, 0x0072_6C50);
        assert_eq!(R600_4800E0_FILL_BYTE, 0);
        assert_eq!(R600_4800E0_EA, 0x0048_00E0);
        assert_eq!(R600_4800E0_SIZE, 26);
        assert_eq!(R600_4800E0_FNV1A64, 0xC6DF_B977_19A0_E8D3);
    }

    #[test]
    fn r600u_4512a0_dump_category0_table_and_guard() {
        for (di, row) in R600_SAVE_RECORD_NONZERO_BYTES.iter().enumerate() {
            assert_eq!(*row, [0u32; 7], "{}", R600_DUMP_NAMES[di]);
        }
        assert_eq!(R600_4512A0_CATEGORY, 0);
        assert_eq!(R600_4512A0_FORWARD_EAX, 0);
        assert_eq!(R600_4512A0_EA, 0x0045_12A0);
        assert_eq!(R600_4512A0_SIZE, 25);
        assert_eq!(R600_4512A0_FNV1A64, 0x35FA_363B_7C4A_118B);
        let c0 = r600_save_layout(0).unwrap();
        assert_eq!(c0.key_fields, 1);
        assert_eq!(c0.record_size, 0x28);
        assert_eq!(c0.record_ptr, 0x679678);
        // v6 = 1 for category 0, so the key[1] < 1 early-return never fires.
        assert!(!r600_450d70_key_guard(c0.key_fields, 0));
        assert!(!r600_450d70_key_guard(c0.key_fields, 1));
        // v6 > 1 categories DO use the guard.
        assert!(r600_450d70_key_guard(2, 0));
        assert!(!r600_450d70_key_guard(2, 1));
        // record[0] read from the dump is zero; one-dword key comparison.
        assert!(r600_450d70_key_matches([0, 0], [0, 0], 1));
        assert!(!r600_450d70_key_matches([1, 0], [0, 0], 1));
        assert!(r600_450d70_key_matches([0, 5], [0, 5], 2));
        assert!(!r600_450d70_key_matches([0, 5], [0, 4], 2));
        assert!(r600_450d70_key_matches([0, 9], [0, 0], 1));
        assert_eq!(R600_SAVE_KEY_FIELDS[0], c0.key_fields);
        assert_eq!(R600_SAVE_RECORD_SIZES[0], c0.record_size);
        assert_eq!(R600_SAVE_RECORD_PTRS[0], c0.record_ptr);
    }

    #[test]
    fn r600u_510b00_dump_head_tail_pairs() {
        let mut empty = 0usize;
        for (di, d) in R600_510B00_DUMP.iter().enumerate() {
            assert_eq!(d.size, 0x007F_FF9C, "{}", R600_DUMP_NAMES[di]);
            assert_eq!(d.head, d.tail, "{}", R600_DUMP_NAMES[di]);
            if d.head == 0 {
                empty += 1;
                assert_eq!(d.tail, 0);
            } else {
                assert_eq!(d.head % 0x20, 0);
                assert!(d.base <= d.head && d.head < d.base + d.size);
                assert!(d.base <= d.bump && d.bump < d.base + d.size);
                let mut head = d.head;
                let mut tail = d.tail;
                r600_510b00_reset(&mut head, &mut tail);
                assert_eq!((head, tail), (0, 0));
            }
        }
        assert_eq!(empty, 3);
        assert_eq!(
            [0, 1, 2, 3, 4, 5, 6].map(|i| R600_510B00_DUMP[i].head),
            [0x053A_48A0, 0x02A1_48A0, 0, 0x02A3_48A0, 0x02A1_48A0, 0, 0]
        );
        assert_eq!(R600_510B00_DUMP[0].base, 0x053A_1A10);
        assert_eq!(R600_510B00_DUMP[0].bump, 0x053D_DCA0);
        assert_eq!(R600_510B00_DUMP[5].bump, 0x02A1_1A20);
        assert_eq!(R600_510B00_HEAD_EA, 0x0082_8FE0);
        assert_eq!(R600_510B00_TAIL_EA, 0x0082_8FE4);
        assert_eq!(R600_510B00_EA, 0x0051_0B00);
        assert_eq!(R600_510B00_SIZE, 21);
        assert_eq!(R600_510B00_FNV1A64, 0x7791_FB40_FB26_859B);
        let mut head = 0x053A_48A0u32;
        let mut tail = 0x053A_48A0u32;
        r600_510b00_reset(&mut head, &mut tail);
        assert_eq!(head, 0);
        assert_eq!(tail, 0);
        let mut head = 0u32;
        let mut tail = 0u32;
        r600_510b00_reset(&mut head, &mut tail);
        assert_eq!((head, tail), (0, 0));
    }
}
