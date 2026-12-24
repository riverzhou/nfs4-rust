//! Round 602 batch AG: dump-numeric alignment of eight 4-caller functions.
//!
//! Evidence = Hex-Rays decompilation + the 32-bit machine code read from seven
//! sparse full-process memory dumps, each addressed through its
//! `*.full.bin.ranges.json` sidecar (never `mmap[VA]`).  Dump order:
//! `pairfinal` (tick 559), `gstatecheck`, `gstatecheck2`, `inputlive`,
//! `inputlive2`, R594-A `dialog_snapshot` (tick 0), R595-C `pause_snapshot`
//! (tick 470).
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | 56E2E0 | verified | 8 callback-0x56DDA0 list roots/dump (dialog 7); 40-node chain |
//! | 41AB40 | verified | 7/7 observed-state: both guard conditions false -> two compares and return, E80/E88 unchanged (0); -4 branch synthetic only |
//! | 56E200 | verified | callback 0x56DDA0 is `ret`: returns head, or -1 when empty |
//! | 54DC20 | verified (R645) | 7/7 hWnd != 0; dump-code oracle: 6 probes x 7, API args [hwnd,eax,ebx,edx] |
//! | 548230 | verified | guard 1, 8 occupied BNK slots (dialog 1), next slot 8/1, cb 0x54A8AC |
//! | 49F1A0 | verified | code bytes push 0 / 0x400 and `ret 0x18` -> (.., 1024, 0) |
//! | 42E1A0 | verified | edx 6/7, ecx (127*7C3D00)>>7 = 99/96, eax 5CF0B0, stack 0x40 |
//! | 54B630 | verified | 32 x (handle, a1, bl) from 0x9EF3B8 records; 9F033C = 0x40 |
//!
//! None of these pure functions is wired into engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

/// 64-bit FNV-1a, pinning the dumped code/record bytes below.
pub fn r602ag_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

// ===========================================================================
// Dump-derived constants (collect_observations_ag.py / gen_rust_consts_ag.py).
// ===========================================================================
// ---- code pins (7/7 dumps, identical SHA-256 + FNV-1a-64) ----
pub const R602AG_SUB_56E2E0_SHA256: &str =
    "706514f417ef4eddc85a1b38300dd949b06863e70a10a83aece0c4636021b4a4";
pub const R602AG_SUB_56E2E0_FNV1A64: u64 = 0x36215B9336E56C94;
pub const R602AG_SUB_41AB40_SHA256: &str =
    "a0b69876894ff646d743eb10e82c6f586fa1b7eea4efe1a9a576934452210b46";
pub const R602AG_SUB_41AB40_FNV1A64: u64 = 0xBDD5B256165ED7D8;
pub const R602AG_SUB_56E200_SHA256: &str =
    "0a2591a20f88915ae4e314ec09500527c431e1d0b4d157bd232e336db478d52e";
pub const R602AG_SUB_56E200_FNV1A64: u64 = 0x92E56A5725150560;
pub const R602AG_SUB_54DC20_SHA256: &str =
    "4264668a0be9ee97d31c97547028c89c841fe8b56734807cd72a7c4b91f1206d";
pub const R602AG_SUB_54DC20_FNV1A64: u64 = 0xD8F5E1CFA2335C43;
pub const R602AG_SUB_548230_SHA256: &str =
    "b2b87b695e3f13813bb7dbedd0a07ad060672683c199c2920c11f96d78cf2742";
pub const R602AG_SUB_548230_FNV1A64: u64 = 0x57EA2468FB60488B;
pub const R602AG_SUB_49F1A0_SHA256: &str =
    "e97080b892b3efd146ce0d3e75d26b9ca65217e946404ea3636c10334c878f05";
pub const R602AG_SUB_49F1A0_FNV1A64: u64 = 0x789B07F4DBB5ABE3;
pub const R602AG_SUB_42E1A0_SHA256: &str =
    "c27f97d9bf55dc984c39dff05c141da86e3241eebc2ef5a9d376ddc02df57405";
pub const R602AG_SUB_42E1A0_FNV1A64: u64 = 0x0EABCB3AE6473A98;
pub const R602AG_SUB_54B630_SHA256: &str =
    "406b576a0a119e5478a7c903cb8c9b1fe656f79002d7d4d21f7dcfab356c7862";
pub const R602AG_SUB_54B630_FNV1A64: u64 = 0x638D8F1B9B93617D;
pub const R602AG_56DDA0_SHA256: &str =
    "ae3f4619b0413d70d3004b9131c3752153074e45725be13b9a148978895e359e";
pub const R602AG_56DDA0_FNV1A64: u64 = 0xAF647E4C8602FFD2;
pub const R602AG_56DDA0_BYTES: [u8; 1] = [0xC3];
pub const R602AG_568570_SHA256: &str =
    "251447ee91a9067dcd6ab96703133f617565974cd6c4819021760c4688c91abf";
pub const R602AG_568570_FNV1A64: u64 = 0x437EAA18167BA675;
pub const R602AG_568570_BYTES: [u8; 3] = [0x31, 0xC0, 0xC3];
pub const R602AG_56DDB0_SHA256: &str =
    "fd9e2fdaefb4d75e7fb10fd8b22b1b4decf403513e67d24589bba3cd8d5f02f2";
pub const R602AG_56DDB0_FNV1A64: u64 = 0x7CCC7983A5925D67;
pub const R602AG_56DDB0_BYTES: [u8; 19] = [
    0x8B, 0x00, 0x85, 0xC0, 0x74, 0x0C, 0x4A, 0x83, 0xFA, 0xFF, 0x74, 0x06, 0x8B, 0x00, 0x85, 0xC0,
    0x75, 0xF4, 0xC3,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R602agListRoot {
    pub addr: u32,
    pub count: u32,
    pub flags: u32,
    pub head: u32,
    pub tail: u32,
    pub compare: u32,
    pub context: u32,
    pub crit: u32,
}

/// All 28-byte roots whose +0x10 callback is 0x56DDA0, sorted by address.
/// Dump order: pairfinal, gstatecheck, gstatecheck2, inputlive, inputlive2, dialog, pause.
pub const R602AG_ROOTS: [&[R602agListRoot]; 7] = [
    // pairfinal: 8 roots
    &[
        R602agListRoot {
            addr: 0x009EDAF8,
            count: 0,
            flags: 2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x00B40F20,
        },
        R602agListRoot {
            addr: 0x009EDB1C,
            count: 85,
            flags: 3,
            head: 0x1BC40CC0,
            tail: 0x1BC40CF0,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x00B40F40,
        },
        R602agListRoot {
            addr: 0x052EE0CC,
            count: 40,
            flags: 3,
            head: 0x052EE754,
            tail: 0x052EE13C,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x00B40EE0,
        },
        R602agListRoot {
            addr: 0x052EE0E8,
            count: 0,
            flags: 2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x00B40EC0,
        },
        R602agListRoot {
            addr: 0x052EE104,
            count: 0,
            flags: 2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x00B40EA0,
        },
        R602agListRoot {
            addr: 0x052EE120,
            count: 0,
            flags: 3,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x00B40E80,
        },
        R602agListRoot {
            addr: 0x1BC30038,
            count: 0,
            flags: 1,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x00B40E20,
        },
        R602agListRoot {
            addr: 0x1BC301D8,
            count: 0,
            flags: 1,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x00B40DA0,
        },
    ],
    // gstatecheck: 8 roots
    &[
        R602agListRoot {
            addr: 0x009EDAF8,
            count: 0,
            flags: 2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0F20,
        },
        R602agListRoot {
            addr: 0x009EDB1C,
            count: 85,
            flags: 3,
            head: 0x1BB70E40,
            tail: 0x1BB70E70,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0F40,
        },
        R602agListRoot {
            addr: 0x0295E0CC,
            count: 40,
            flags: 3,
            head: 0x0295E754,
            tail: 0x0295E13C,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0EE0,
        },
        R602agListRoot {
            addr: 0x0295E0E8,
            count: 0,
            flags: 2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0EC0,
        },
        R602agListRoot {
            addr: 0x0295E104,
            count: 0,
            flags: 2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0EA0,
        },
        R602agListRoot {
            addr: 0x0295E120,
            count: 0,
            flags: 3,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0E80,
        },
        R602agListRoot {
            addr: 0x1BB60038,
            count: 0,
            flags: 1,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0E20,
        },
        R602agListRoot {
            addr: 0x1BB601D8,
            count: 0,
            flags: 1,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0DA0,
        },
    ],
    // gstatecheck2: 8 roots
    &[
        R602agListRoot {
            addr: 0x009EDAF8,
            count: 0,
            flags: 2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0F20,
        },
        R602agListRoot {
            addr: 0x009EDB1C,
            count: 85,
            flags: 3,
            head: 0x1BB70DB0,
            tail: 0x1BB70DE0,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0F40,
        },
        R602agListRoot {
            addr: 0x02A0E0CC,
            count: 40,
            flags: 3,
            head: 0x02A0E754,
            tail: 0x02A0E13C,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0EE0,
        },
        R602agListRoot {
            addr: 0x02A0E0E8,
            count: 0,
            flags: 2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0EC0,
        },
        R602agListRoot {
            addr: 0x02A0E104,
            count: 0,
            flags: 2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0EA0,
        },
        R602agListRoot {
            addr: 0x02A0E120,
            count: 0,
            flags: 3,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0E80,
        },
        R602agListRoot {
            addr: 0x1BB60038,
            count: 0,
            flags: 1,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0E20,
        },
        R602agListRoot {
            addr: 0x1BB601D8,
            count: 0,
            flags: 1,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0DA0,
        },
    ],
    // inputlive: 8 roots
    &[
        R602agListRoot {
            addr: 0x009EDAF8,
            count: 0,
            flags: 2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x028F0F20,
        },
        R602agListRoot {
            addr: 0x009EDB1C,
            count: 85,
            flags: 3,
            head: 0x1BB80B40,
            tail: 0x1BB80B70,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x028F0F40,
        },
        R602agListRoot {
            addr: 0x0297E0CC,
            count: 40,
            flags: 3,
            head: 0x0297E754,
            tail: 0x0297E13C,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x028F0EE0,
        },
        R602agListRoot {
            addr: 0x0297E0E8,
            count: 0,
            flags: 2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x028F0EC0,
        },
        R602agListRoot {
            addr: 0x0297E104,
            count: 0,
            flags: 2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x028F0EA0,
        },
        R602agListRoot {
            addr: 0x0297E120,
            count: 0,
            flags: 3,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x028F0E80,
        },
        R602agListRoot {
            addr: 0x1BB70038,
            count: 0,
            flags: 1,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x028F0E20,
        },
        R602agListRoot {
            addr: 0x1BB701D8,
            count: 0,
            flags: 1,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x028F0DA0,
        },
    ],
    // inputlive2: 8 roots
    &[
        R602agListRoot {
            addr: 0x009EDAF8,
            count: 0,
            flags: 2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0F20,
        },
        R602agListRoot {
            addr: 0x009EDB1C,
            count: 85,
            flags: 3,
            head: 0x1BB60BD0,
            tail: 0x1BB60C00,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0F40,
        },
        R602agListRoot {
            addr: 0x0295E0CC,
            count: 40,
            flags: 3,
            head: 0x0295E754,
            tail: 0x0295E13C,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0EE0,
        },
        R602agListRoot {
            addr: 0x0295E0E8,
            count: 0,
            flags: 2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0EC0,
        },
        R602agListRoot {
            addr: 0x0295E104,
            count: 0,
            flags: 2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0EA0,
        },
        R602agListRoot {
            addr: 0x0295E120,
            count: 0,
            flags: 3,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0E80,
        },
        R602agListRoot {
            addr: 0x1BB50038,
            count: 0,
            flags: 1,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0E20,
        },
        R602agListRoot {
            addr: 0x1BB501D8,
            count: 0,
            flags: 1,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0DA0,
        },
    ],
    // dialog: 7 roots
    &[
        R602agListRoot {
            addr: 0x009EDAF8,
            count: 0,
            flags: 2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x00A80F20,
        },
        R602agListRoot {
            addr: 0x009EDB1C,
            count: 85,
            flags: 3,
            head: 0x1BCC0360,
            tail: 0x1BCC0390,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x00A80F40,
        },
        R602agListRoot {
            addr: 0x0295E0CC,
            count: 40,
            flags: 3,
            head: 0x0295E754,
            tail: 0x0295E13C,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x00A80EE0,
        },
        R602agListRoot {
            addr: 0x0295E0E8,
            count: 0,
            flags: 2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x00A80EC0,
        },
        R602agListRoot {
            addr: 0x0295E104,
            count: 0,
            flags: 2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x00A80EA0,
        },
        R602agListRoot {
            addr: 0x0295E120,
            count: 0,
            flags: 3,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x00A80E80,
        },
        R602agListRoot {
            addr: 0x1BCB01D8,
            count: 0,
            flags: 1,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x00A80DA0,
        },
    ],
    // pause: 8 roots
    &[
        R602agListRoot {
            addr: 0x009EDAF8,
            count: 0,
            flags: 2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0F20,
        },
        R602agListRoot {
            addr: 0x009EDB1C,
            count: 85,
            flags: 3,
            head: 0x18FB0750,
            tail: 0x18FB0780,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0F40,
        },
        R602agListRoot {
            addr: 0x028DE0CC,
            count: 40,
            flags: 3,
            head: 0x028DE754,
            tail: 0x028DE13C,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0EE0,
        },
        R602agListRoot {
            addr: 0x028DE0E8,
            count: 0,
            flags: 2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0EC0,
        },
        R602agListRoot {
            addr: 0x028DE104,
            count: 0,
            flags: 2,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0EA0,
        },
        R602agListRoot {
            addr: 0x028DE120,
            count: 0,
            flags: 3,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0E80,
        },
        R602agListRoot {
            addr: 0x18FA0038,
            count: 0,
            flags: 1,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0E20,
        },
        R602agListRoot {
            addr: 0x18FA01D8,
            count: 0,
            flags: 1,
            head: 0x00000000,
            tail: 0x00000000,
            compare: 0x0056DDA0,
            context: 0x00000000,
            crit: 0x001F0DA0,
        },
    ],
];

/// The 40-node chain of the count=40 root (head .. tail, 0x28-byte stride).
pub const R602AG_CHAIN40: [[u32; 40]; 7] = [
    [
        // pairfinal
        0x052EE754, 0x052EE72C, 0x052EE704, 0x052EE6DC, 0x052EE6B4, 0x052EE68C, 0x052EE664,
        0x052EE63C, 0x052EE614, 0x052EE5EC, 0x052EE5C4, 0x052EE59C, 0x052EE574, 0x052EE54C,
        0x052EE524, 0x052EE4FC, 0x052EE4D4, 0x052EE4AC, 0x052EE484, 0x052EE45C, 0x052EE434,
        0x052EE40C, 0x052EE3E4, 0x052EE3BC, 0x052EE394, 0x052EE36C, 0x052EE344, 0x052EE31C,
        0x052EE2F4, 0x052EE2CC, 0x052EE2A4, 0x052EE27C, 0x052EE254, 0x052EE22C, 0x052EE204,
        0x052EE1DC, 0x052EE1B4, 0x052EE18C, 0x052EE164, 0x052EE13C,
    ],
    [
        // gstatecheck
        0x0295E754, 0x0295E72C, 0x0295E704, 0x0295E6DC, 0x0295E6B4, 0x0295E68C, 0x0295E664,
        0x0295E63C, 0x0295E614, 0x0295E5EC, 0x0295E5C4, 0x0295E59C, 0x0295E574, 0x0295E54C,
        0x0295E524, 0x0295E4FC, 0x0295E4D4, 0x0295E4AC, 0x0295E484, 0x0295E45C, 0x0295E434,
        0x0295E40C, 0x0295E3E4, 0x0295E3BC, 0x0295E394, 0x0295E36C, 0x0295E344, 0x0295E31C,
        0x0295E2F4, 0x0295E2CC, 0x0295E2A4, 0x0295E27C, 0x0295E254, 0x0295E22C, 0x0295E204,
        0x0295E1DC, 0x0295E1B4, 0x0295E18C, 0x0295E164, 0x0295E13C,
    ],
    [
        // gstatecheck2
        0x02A0E754, 0x02A0E72C, 0x02A0E704, 0x02A0E6DC, 0x02A0E6B4, 0x02A0E68C, 0x02A0E664,
        0x02A0E63C, 0x02A0E614, 0x02A0E5EC, 0x02A0E5C4, 0x02A0E59C, 0x02A0E574, 0x02A0E54C,
        0x02A0E524, 0x02A0E4FC, 0x02A0E4D4, 0x02A0E4AC, 0x02A0E484, 0x02A0E45C, 0x02A0E434,
        0x02A0E40C, 0x02A0E3E4, 0x02A0E3BC, 0x02A0E394, 0x02A0E36C, 0x02A0E344, 0x02A0E31C,
        0x02A0E2F4, 0x02A0E2CC, 0x02A0E2A4, 0x02A0E27C, 0x02A0E254, 0x02A0E22C, 0x02A0E204,
        0x02A0E1DC, 0x02A0E1B4, 0x02A0E18C, 0x02A0E164, 0x02A0E13C,
    ],
    [
        // inputlive
        0x0297E754, 0x0297E72C, 0x0297E704, 0x0297E6DC, 0x0297E6B4, 0x0297E68C, 0x0297E664,
        0x0297E63C, 0x0297E614, 0x0297E5EC, 0x0297E5C4, 0x0297E59C, 0x0297E574, 0x0297E54C,
        0x0297E524, 0x0297E4FC, 0x0297E4D4, 0x0297E4AC, 0x0297E484, 0x0297E45C, 0x0297E434,
        0x0297E40C, 0x0297E3E4, 0x0297E3BC, 0x0297E394, 0x0297E36C, 0x0297E344, 0x0297E31C,
        0x0297E2F4, 0x0297E2CC, 0x0297E2A4, 0x0297E27C, 0x0297E254, 0x0297E22C, 0x0297E204,
        0x0297E1DC, 0x0297E1B4, 0x0297E18C, 0x0297E164, 0x0297E13C,
    ],
    [
        // inputlive2
        0x0295E754, 0x0295E72C, 0x0295E704, 0x0295E6DC, 0x0295E6B4, 0x0295E68C, 0x0295E664,
        0x0295E63C, 0x0295E614, 0x0295E5EC, 0x0295E5C4, 0x0295E59C, 0x0295E574, 0x0295E54C,
        0x0295E524, 0x0295E4FC, 0x0295E4D4, 0x0295E4AC, 0x0295E484, 0x0295E45C, 0x0295E434,
        0x0295E40C, 0x0295E3E4, 0x0295E3BC, 0x0295E394, 0x0295E36C, 0x0295E344, 0x0295E31C,
        0x0295E2F4, 0x0295E2CC, 0x0295E2A4, 0x0295E27C, 0x0295E254, 0x0295E22C, 0x0295E204,
        0x0295E1DC, 0x0295E1B4, 0x0295E18C, 0x0295E164, 0x0295E13C,
    ],
    [
        // dialog
        0x0295E754, 0x0295E72C, 0x0295E704, 0x0295E6DC, 0x0295E6B4, 0x0295E68C, 0x0295E664,
        0x0295E63C, 0x0295E614, 0x0295E5EC, 0x0295E5C4, 0x0295E59C, 0x0295E574, 0x0295E54C,
        0x0295E524, 0x0295E4FC, 0x0295E4D4, 0x0295E4AC, 0x0295E484, 0x0295E45C, 0x0295E434,
        0x0295E40C, 0x0295E3E4, 0x0295E3BC, 0x0295E394, 0x0295E36C, 0x0295E344, 0x0295E31C,
        0x0295E2F4, 0x0295E2CC, 0x0295E2A4, 0x0295E27C, 0x0295E254, 0x0295E22C, 0x0295E204,
        0x0295E1DC, 0x0295E1B4, 0x0295E18C, 0x0295E164, 0x0295E13C,
    ],
    [
        // pause
        0x028DE754, 0x028DE72C, 0x028DE704, 0x028DE6DC, 0x028DE6B4, 0x028DE68C, 0x028DE664,
        0x028DE63C, 0x028DE614, 0x028DE5EC, 0x028DE5C4, 0x028DE59C, 0x028DE574, 0x028DE54C,
        0x028DE524, 0x028DE4FC, 0x028DE4D4, 0x028DE4AC, 0x028DE484, 0x028DE45C, 0x028DE434,
        0x028DE40C, 0x028DE3E4, 0x028DE3BC, 0x028DE394, 0x028DE36C, 0x028DE344, 0x028DE31C,
        0x028DE2F4, 0x028DE2CC, 0x028DE2A4, 0x028DE27C, 0x028DE254, 0x028DE22C, 0x028DE204,
        0x028DE1DC, 0x028DE1B4, 0x028DE18C, 0x028DE164, 0x028DE13C,
    ],
];

/// Actual chain of the count=85 root (2..5 nodes: the count field is stale/inconsistent).
pub const R602AG_CHAIN85: [&[u32]; 7] = [
    &[0x1BC40CC0, 0x1BC40C90], // pairfinal len=2
    &[0x1BB70E40, 0x1BB70E10], // gstatecheck len=2
    &[0x1BB70DB0, 0x1BB70D80], // gstatecheck2 len=2
    &[0x1BB80B40, 0x1BB80B10], // inputlive len=2
    &[0x1BB60BD0, 0x1BB60BA0], // inputlive2 len=2
    &[0x1BCC0360, 0x1BCC0330, 0x1BCC0300, 0x1BCC02D0, 0x1BCC02A0], // dialog len=5
    &[0x18FB0750, 0x18FB0720, 0x18FB06F0], // pause len=3
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R602ag41ab40 {
    pub e2c: u32,
    pub e34: u32,
    pub e38: u32,
    pub e40: u32,
    pub e80: u32,
    pub e88: u32,
}
pub const R602AG_41AB40: [R602ag41ab40; 7] = [
    R602ag41ab40 {
        e2c: 0x00665E90,
        e34: 0x00000000,
        e38: 0x00000003,
        e40: 0x0000000A,
        e80: 0x00000000,
        e88: 0x00000000,
    }, // pairfinal
    R602ag41ab40 {
        e2c: 0x00000000,
        e34: 0x006653BC,
        e38: 0x0000000A,
        e40: 0x00000003,
        e80: 0x00000000,
        e88: 0x00000000,
    }, // gstatecheck
    R602ag41ab40 {
        e2c: 0x00000000,
        e34: 0x00000000,
        e38: 0x0000000A,
        e40: 0x0000000A,
        e80: 0x00000000,
        e88: 0x00000000,
    }, // gstatecheck2
    R602ag41ab40 {
        e2c: 0x00000000,
        e34: 0x00666964,
        e38: 0x0000000A,
        e40: 0x00000003,
        e80: 0x00000000,
        e88: 0x00000000,
    }, // inputlive
    R602ag41ab40 {
        e2c: 0x00000000,
        e34: 0x00666964,
        e38: 0x0000000A,
        e40: 0x00000009,
        e80: 0x00000000,
        e88: 0x00000000,
    }, // inputlive2
    R602ag41ab40 {
        e2c: 0x00000000,
        e34: 0x00000000,
        e38: 0x00000000,
        e40: 0x00000000,
        e80: 0x00000000,
        e88: 0x00000000,
    }, // dialog
    R602ag41ab40 {
        e2c: 0x00000000,
        e34: 0x00666964,
        e38: 0x0000000A,
        e40: 0x00000003,
        e80: 0x00000000,
        e88: 0x00000000,
    }, // pause
];

pub const R602AG_HWND: [u32; 7] = [
    0x00260594, // pairfinal
    0x00ED0200, // gstatecheck
    0x004F068A, // gstatecheck2
    0x08F105FE, // inputlive
    0x03AE074C, // inputlive2
    0x027F0CEE, // dialog
    0x0CEB0750, // pause
];

pub const R602AG_548230_GUARD: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R602AG_548230_CALLBACK: [u32; 7] = [
    0x0054A8AC, 0x0054A8AC, 0x0054A8AC, 0x0054A8AC, 0x0054A8AC, 0x0054A8AC, 0x0054A8AC,
];
/// bit i set == dword_9F0038[3*i] != 0 (occupied audio BNK slot).
pub const R602AG_548230_OCC_MASK: [u64; 7] = [
    0x00000000000000FF, // pairfinal occ=8
    0x00000000000000FF, // gstatecheck occ=8
    0x00000000000000FF, // gstatecheck2 occ=8
    0x00000000000000FF, // inputlive occ=8
    0x00000000000000FF, // inputlive2 occ=8
    0x0000000000000001, // dialog occ=1
    0x00000000000000FF, // pause occ=8
];
pub const R602AG_548230_SLOT0: [u32; 7] = [
    0x0634EA28, 0x039C69C8, 0x03A76D58, 0x039DEA28, 0x039C5490, 0x068714C8, 0x039469C8,
];
pub const R602AG_548230_SLOT0_THIRD: [u32; 7] = [
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
];

pub const R602AG_49F1A0_PUSH0: [u8; 2] = [0x6A, 0x00];
pub const R602AG_49F1A0_PUSH1024: [u8; 5] = [0x68, 0x00, 0x04, 0x00, 0x00];
pub const R602AG_49F1A0_RET: [u8; 3] = [0xEC, 0x5D, 0xC2];
/// caller 490100 context (dword_729450, 72944c, 9e6d54, 72943c, 729440, 729284).
pub const R602AG_49F1A0_490100: [[u32; 6]; 7] = [
    [
        0x00000000, 0x0000038A, 0x00000FE2, 0x00000079, 0x00000119, 0x00000001,
    ], // pairfinal
    [
        0x00000000, 0x00000373, 0x00000F78, 0x00000079, 0x00000119, 0x00000001,
    ], // gstatecheck
    [
        0x00000000, 0x00000377, 0x00000F7A, 0x00000079, 0x00000119, 0x00000001,
    ], // gstatecheck2
    [
        0x00000000, 0x00000374, 0x000011AF, 0x00000079, 0x00000119, 0x00000001,
    ], // inputlive
    [
        0x00000000, 0x00000376, 0x000011AF, 0x00000079, 0x00000119, 0x00000001,
    ], // inputlive2
    [
        0x00000000, 0x00000884, 0x00000918, 0x00000079, 0x00000119, 0x00000000,
    ], // dialog
    [
        0x00000000, 0x00000C23, 0x00001650, 0x00000070, 0x000000D0, 0x00000001,
    ], // pause
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R602ag42e1a0 {
    pub d7c3d00: u32,
    pub d5cf0b0: u32,
    pub d5cefec: u32,
    pub d5cf0bc: u32,
    pub d5aebf4: u32,
    pub d5cf090: u32,
    pub d7c4ca0: u32,
}
pub const R602AG_42E1A0: [R602ag42e1a0; 7] = [
    R602ag42e1a0 {
        d7c3d00: 0x00000064,
        d5cf0b0: 0x00000002,
        d5cefec: 0x0000004B,
        d5cf0bc: 0x00000005,
        d5aebf4: 0x00000001,
        d5cf090: 0x0000002B,
        d7c4ca0: 0x00000000,
    }, // pairfinal
    R602ag42e1a0 {
        d7c3d00: 0x00000064,
        d5cf0b0: 0x00000002,
        d5cefec: 0x0000004B,
        d5cf0bc: 0x00000005,
        d5aebf4: 0x00000001,
        d5cf090: 0x00000029,
        d7c4ca0: 0x00000000,
    }, // gstatecheck
    R602ag42e1a0 {
        d7c3d00: 0x00000064,
        d5cf0b0: 0x00000002,
        d5cefec: 0x0000004B,
        d5cf0bc: 0x00000005,
        d5aebf4: 0x00000001,
        d5cf090: 0x00000029,
        d7c4ca0: 0x00000000,
    }, // gstatecheck2
    R602ag42e1a0 {
        d7c3d00: 0x00000064,
        d5cf0b0: 0x00000002,
        d5cefec: 0x0000004B,
        d5cf0bc: 0x00000005,
        d5aebf4: 0x00000001,
        d5cf090: 0x0000002A,
        d7c4ca0: 0x00000000,
    }, // inputlive
    R602ag42e1a0 {
        d7c3d00: 0x00000064,
        d5cf0b0: 0x00000002,
        d5cefec: 0x0000004B,
        d5cf0bc: 0x00000005,
        d5aebf4: 0x00000001,
        d5cf090: 0x00000029,
        d7c4ca0: 0x00000000,
    }, // inputlive2
    R602ag42e1a0 {
        d7c3d00: 0x00000061,
        d5cf0b0: 0xFFFFFFFF,
        d5cefec: 0x00000000,
        d5cf0bc: 0xFFFFFFFF,
        d5aebf4: 0x00000001,
        d5cf090: 0x00000010,
        d7c4ca0: 0x00000000,
    }, // dialog
    R602ag42e1a0 {
        d7c3d00: 0x00000061,
        d5cf0b0: 0x00000002,
        d5cefec: 0x0000004B,
        d5cf0bc: 0x00000005,
        d5aebf4: 0x00000001,
        d5cf090: 0x00000028,
        d7c4ca0: 0x00000000,
    }, // pause
];

pub const R602AG_54B630_GUARD: [u8; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R602AG_54B630_HANDLES: [[u32; 32]; 7] = [
    [
        // pairfinal
        0x000004A0, 0x00000421, 0x00000062, 0x00000443, 0x00000464, 0x00000485, 0x000004C6,
        0x000004E7, 0x00000508, 0x00000529, 0x0000054A, 0x0000056B, 0x0000058C, 0x000005AD,
        0x000005CE, 0x000005EF, 0x00000610, 0x00000631, 0x00000272, 0x00000293, 0x000002B4,
        0x000002D5, 0x000002F6, 0x00000317, 0x00000338, 0x00000359, 0x0000037A, 0x0000039B,
        0x000003BC, 0x000003DD, 0x000003FE, 0x0000041F,
    ],
    [
        // gstatecheck
        0x000004A0, 0x00000041, 0x00000422, 0x00000443, 0x00000464, 0x00000485, 0x000004C6,
        0x000004E7, 0x00000508, 0x00000529, 0x0000054A, 0x0000056B, 0x0000058C, 0x000005AD,
        0x000005CE, 0x0000020F, 0x00000230, 0x00000251, 0x00000272, 0x00000293, 0x000002B4,
        0x000002D5, 0x000002F6, 0x00000317, 0x00000338, 0x00000359, 0x0000037A, 0x0000039B,
        0x000003BC, 0x000003DD, 0x000003FE, 0x0000041F,
    ],
    [
        // gstatecheck2
        0x000004A0, 0x00000041, 0x00000422, 0x00000443, 0x00000464, 0x00000485, 0x000004C6,
        0x000004E7, 0x00000508, 0x00000529, 0x0000054A, 0x0000056B, 0x0000058C, 0x000005AD,
        0x000005CE, 0x0000020F, 0x00000230, 0x00000251, 0x00000272, 0x00000293, 0x000002B4,
        0x000002D5, 0x000002F6, 0x00000317, 0x00000338, 0x00000359, 0x0000037A, 0x0000039B,
        0x000003BC, 0x000003DD, 0x000003FE, 0x0000041F,
    ],
    [
        // inputlive
        0x000004A0, 0x00000421, 0x00000062, 0x00000443, 0x00000464, 0x00000485, 0x000004C6,
        0x000004E7, 0x00000508, 0x00000529, 0x0000054A, 0x0000056B, 0x0000058C, 0x000005AD,
        0x000005CE, 0x000005EF, 0x00000610, 0x00000631, 0x00000272, 0x00000293, 0x000002B4,
        0x000002D5, 0x000002F6, 0x00000317, 0x00000338, 0x00000359, 0x0000037A, 0x0000039B,
        0x000003BC, 0x000003DD, 0x000003FE, 0x0000041F,
    ],
    [
        // inputlive2
        0x000004A0, 0x00000421, 0x00000062, 0x00000443, 0x00000464, 0x00000485, 0x000004C6,
        0x000004E7, 0x00000508, 0x00000529, 0x0000054A, 0x0000056B, 0x0000058C, 0x000005AD,
        0x000005CE, 0x000005EF, 0x00000610, 0x00000251, 0x00000272, 0x00000293, 0x000002B4,
        0x000002D5, 0x000002F6, 0x00000317, 0x00000338, 0x00000359, 0x0000037A, 0x0000039B,
        0x000003BC, 0x000003DD, 0x000003FE, 0x0000041F,
    ],
    [
        // dialog
        0x00000020, 0x00000041, 0x00000062, 0x00000083, 0x000000A4, 0x000000C5, 0x000000E6,
        0x00000107, 0x00000128, 0x00000149, 0x0000016A, 0x0000018B, 0x000001AC, 0x000001CD,
        0x000001EE, 0x0000020F, 0x00000230, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    [
        // pause
        0x000004A0, 0x00000421, 0x00000442, 0x00000083, 0x00000464, 0x00000485, 0x000004C6,
        0x000004E7, 0x00000508, 0x00000529, 0x0000054A, 0x0000056B, 0x0000058C, 0x000005AD,
        0x000005CE, 0x000005EF, 0x00000610, 0x00000631, 0x00000272, 0x00000293, 0x000002B4,
        0x000002D5, 0x000002F6, 0x00000317, 0x00000338, 0x00000359, 0x0000037A, 0x0000039B,
        0x000003BC, 0x000003DD, 0x000003FE, 0x0000041F,
    ],
];
pub const R602AG_54B630_B53: [[u8; 32]; 7] = [
    [
        127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127,
        127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127,
    ], // pairfinal
    [
        127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127,
        127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127,
    ], // gstatecheck
    [
        127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127,
        127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127,
    ], // gstatecheck2
    [
        127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127,
        127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127,
    ], // inputlive
    [
        127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127,
        127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127,
    ], // inputlive2
    [
        127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ], // dialog
    [
        127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127,
        127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127,
    ], // pause
];
pub const R602AG_54B630_B54: [[u8; 32]; 7] = [
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ], // pairfinal
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ], // gstatecheck
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ], // gstatecheck2
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ], // inputlive
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ], // inputlive2
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ], // dialog
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0,
    ], // pause
];
pub const R602AG_54B630_SLOT0: [[u32; 4]; 7] = [
    [0x0000000D, 0x00000040, 0xFFFFFFFF, 0xFFFFFFFF], // pairfinal
    [0x0000000D, 0x00000040, 0xFFFFFFFF, 0xFFFFFFFF], // gstatecheck
    [0x0000000D, 0x00000040, 0xFFFFFFFF, 0xFFFFFFFF], // gstatecheck2
    [0x0000000D, 0x00000040, 0xFFFFFFFF, 0xFFFFFFFF], // inputlive
    [0x0000000D, 0x00000040, 0xFFFFFFFF, 0xFFFFFFFF], // inputlive2
    [0x00000000, 0x00000000, 0xFFFFFFFF, 0xFFFFFFFF], // dialog
    [0x0000000D, 0x00000040, 0xFFFFFFFF, 0xFFFFFFFF], // pause
];

// ===========================================================================
// sub_56E2E0 / sub_56E200 @ 0x0056E2E0 / 0x0056E200 — intrusive list header
// ---------------------------------------------------------------------------
// The 28-byte headers scanned in all 7 dumps (callback at +0x10 = 0x56DDA0):
//   +0 count, +4 flags, +8 head, +12 tail, +16 callback, +20 context,
//   +24 CRITICAL_SECTION pointer.
// sub_56E2E0(this, index): EnterCriticalSection(this->cs); head = [this+8];
//   if head == 0 -> Leave; return null.  index == 0 -> return head.
//   index > 0 (unsigned) -> sub_56DDB0(head, index-1) walks `next = *node`.
// sub_56E200(this): EnterCriticalSection(this->cs); if head == 0 -> -1;
//   else eax = head, edx = [this+0x14], call [this+0x10]; return its eax.
//   Every observed header has callback 0x56DDA0 = one-byte `ret`, so the
//   returned eax is the head pointer (or -1 for an empty list).
// ===========================================================================

/// sub_56DDB0: `result = head; while (result != 0) { if (--a2 == -1) break;
/// result = *result; } return result;` (`next` returns 0 for a null link).
pub fn r602ag_56ddb0(head: u32, mut countdown: i32, next: impl Fn(u32) -> u32 + Copy) -> u32 {
    let mut result = head;
    while result != 0 {
        countdown = countdown.wrapping_sub(1);
        if countdown == -1 {
            break;
        }
        result = next(result);
    }
    result
}

/// sub_56E2E0: 0 when the list is empty or the walk runs off the end.
pub fn r602ag_56e2e0(head: u32, index: u32, next: impl Fn(u32) -> u32 + Copy) -> u32 {
    if head == 0 {
        return 0;
    }
    if index == 0 {
        return head;
    }
    r602ag_56ddb0(head, (index - 1) as i32, next)
}

/// sub_56E200: -1 for an empty head, otherwise `callback(head, context)`.
pub fn r602ag_56e200(head: u32, context: u32, callback: impl FnOnce(u32, u32) -> i32) -> i32 {
    if head == 0 {
        -1
    } else {
        callback(head, context)
    }
}

// ===========================================================================
// sub_41AB40 @ 0x0041AB40 — two conditional -4 adjustments.
//   if (dword_5CCE2C != 0 && dword_5CCE38 < 2) dword_5CCE80 -= 4;
//   if (dword_5CCE34 != 0 && dword_5CCE40 < 2) dword_5CCE88 -= 4;
// (both count comparisons are signed `jge` in the 75-byte body).
// ===========================================================================

pub fn r602ag_41ab40(e2c: u32, e38: u32, e80: &mut u32, e34: u32, e40: u32, e88: &mut u32) {
    if e2c != 0 && (e38 as i32) < 2 {
        *e80 = e80.wrapping_sub(4);
    }
    if e34 != 0 && (e40 as i32) < 2 {
        *e88 = e88.wrapping_sub(4);
    }
}

// ===========================================================================
// sub_54DC20 @ 0x0054DC20 — hWnd message dispatcher.
//   hwnd == 0 -> false.
//   a3 != 0 -> SendNotifyMessageA(hwnd, a1, a4, a2); return result == 0.
//   a3 == 0 -> if PostMessageA(hwnd, a1, a4, a2) return true;
//              else return GetLastError() == 0.
// Call-site constants decoded from the dumped code:
//   0x0054933C: msg 0x8200, lparam 1, a3 0, wparam 0
//   0x005492B8: msg 0x8200, lparam 0, a3 0, wparam 0
//   0x0054F100: msg 0x0466, lparam 0, a3 0, wparam 0
// ===========================================================================

// ---- Round 645 dump-code observed-state oracle (7/7 dumps) ----------------
// oracle_w1.py runs the dumped 74 B of 0x0054DC20 on each dump's memory; the
// three import slots 0x58F7D0 (PostMessageA), 0x58F7E0 (SendNotifyMessageA)
// and 0x58F570 (GetLastError) are redirected to recording stubs.  Six probes
// per dump with distinct register values eax=0x1111, ebx=0x3333, edx=0x2222
// showed the API argument vector [hwnd, eax, ebx, edx] and this table
// (use_send, post_result, send_result, last_error, zero_hwnd, ret, api_calls):
pub const R645_54DC20_ORACLE_CASES: [(bool, u32, u32, u32, bool, bool, u8); 6] = [
    (false, 0, 0, 0, false, true, 2),
    (false, 0, 0, 3, false, false, 2),
    (false, 1, 1, 0, false, true, 1),
    (false, 1, 1, 0, true, false, 0),
    (true, 0, 0, 0, false, true, 1),
    (true, 1, 1, 0, false, false, 1),
];
/// Probe registers pinned by the oracle: (eax, ebx, edx).
pub const R645_54DC20_ORACLE_REG_PROBES: [u32; 3] = [0x1111, 0x3333, 0x2222];

pub const R602AG_54DC20_CALLSITES: [[u32; 4]; 3] =
    [[0x8200, 1, 0, 0], [0x8200, 0, 0, 0], [0x0466, 0, 0, 0]];

pub fn r602ag_54dc20(
    hwnd: u32,
    use_send: bool,
    post_result: u32,
    send_result: u32,
    last_error: u32,
) -> bool {
    if hwnd == 0 {
        return false;
    }
    if use_send {
        send_result == 0
    } else if post_result != 0 {
        true
    } else {
        last_error == 0
    }
}

// ===========================================================================
// sub_548230 @ 0x00548230 — allocate the first free BNK slot.
//   guard byte_9EF370 == 0 -> -10.
//   slot = sub_563A90(): first i in 0..64 with dword_9F0038[3*i] == 0
//          (0 when slot 0 is empty, -9 when all 64 are occupied).
//   *a1 = slot; dword_9F0038[3*slot] = a2; [3*slot+1] = a2;
//   dword_9EF3A0 = 0x0054A8AC; return sub_563AD0(a3).
// ===========================================================================

pub const R602AG_548230_CALLBACK_VALUE: u32 = 0x0054_A8AC;

/// sub_563A90: first empty 3-dword slot, or -9 when all 64 are occupied.
pub fn r602ag_563a90(occupied: &[bool; 64]) -> i32 {
    if !occupied[0] {
        return 0;
    }
    for (i, &taken) in occupied.iter().enumerate().skip(1) {
        if !taken {
            return i as i32;
        }
    }
    -9
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R602ag548230Plan {
    pub slot: u32,
    pub callback: u32,
}

pub fn r602ag_548230_plan(guard: u8, occupied: &[bool; 64]) -> Result<R602ag548230Plan, i32> {
    if guard == 0 {
        return Err(-10);
    }
    let slot = r602ag_563a90(occupied);
    if slot < 0 {
        return Err(slot);
    }
    Ok(R602ag548230Plan {
        slot: slot as u32,
        callback: R602AG_548230_CALLBACK_VALUE,
    })
}

/// The two stores at dword_9F0038[3*slot] and [3*slot+1]; the third dword is
/// left untouched.
pub fn r602ag_548230_write(table: &mut [u32], slot: usize, a2: u32) -> Result<(), i32> {
    let at = 3 * slot;
    if at + 2 >= table.len() {
        return Err(-1);
    }
    table[at] = a2;
    table[at + 1] = a2;
    Ok(())
}

// ===========================================================================
// sub_49F1A0 @ 0x0049F1A0 — argument-forwarding wrapper.
// Disassembly pushes 0, 0x400, then the six stack arguments in reverse and
// calls 0x49EE90 with eax/edx/ecx/ebx unchanged: the callee receives
// (a1..a10, 1024, 0) and the wrapper ends with `ret 0x18` (6 stack args).
// ===========================================================================

pub const R602AG_49F1A0_A11: i32 = 1024;
pub const R602AG_49F1A0_A12: i32 = 0;

pub fn r602ag_49f1a0(args: [i32; 10]) -> [i32; 12] {
    let mut out = [0i32; 12];
    out[..10].copy_from_slice(&args);
    out[10] = R602AG_49F1A0_A11;
    out[11] = R602AG_49F1A0_A12;
    out
}

// ===========================================================================
// sub_42E1A0 @ 0x0042E1A0 — 6/7-selector wrapper around sub_42E1F0.
// The Hex-Rays `return sub_42E1F0(64);` hides the register arguments.  The
// 71-byte body is:
//   ecx = ((dword_7C3D00 << 7) - dword_7C3D00) >> 7   (arithmetic)
//   edx = (eax_arg == 0) ? 6 : 7
//   eax = dword_5CF0B0, ebx = 0, push 0x40, call sub_42E1F0
// sub_42E1F0 first returns -1 when dword_5AEBF4 == 0 and returns 0 when
// a1 == -1; otherwise the request byte is a3, or
// ((dword_5CEFEC * dword_7C3D00 * a3) >> 14) when a1 == dword_5CF0BC.
// ===========================================================================

pub fn r602ag_42e1a0_ecx(d7c3d00: u32) -> u32 {
    let v = (d7c3d00 << 7).wrapping_sub(d7c3d00);
    ((v as i32) >> 7) as u32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R602ag42e1a0Plan {
    pub eax: u32,
    pub edx: u32,
    pub ecx: u32,
    pub ebx: u32,
    pub stack_arg: u32,
}

pub fn r602ag_42e1a0_plan(eax_arg: u32, d7c3d00: u32, d5cf0b0: u32) -> R602ag42e1a0Plan {
    R602ag42e1a0Plan {
        eax: d5cf0b0,
        edx: if eax_arg == 0 { 6 } else { 7 },
        ecx: r602ag_42e1a0_ecx(d7c3d00),
        ebx: 0,
        stack_arg: 0x40,
    }
}

/// sub_42E1F0 early exits before touching sub_54B2D0.
pub fn r602ag_42e1f0_early(enabled: u32, a1: u32) -> Option<i32> {
    if enabled == 0 {
        Some(-1)
    } else if a1 == u32::MAX {
        Some(0)
    } else {
        None
    }
}

/// The byte written to the request record when sub_42E1F0 proceeds.
pub fn r602ag_42e1f0_byte(a1: u32, d5cf0bc: u32, a3: u32, d5cefec: u32, d7c3d00: u32) -> u8 {
    if a1 == d5cf0bc {
        (d5cefec.wrapping_mul(d7c3d00).wrapping_mul(a3) as i32 >> 14) as u8
    } else {
        a3 as u8
    }
}

// =======================================================

// ===========================================================================
// sub_54B630 @ 0x0054B630 — write the current selection and notify 32 records.
//   dword_9F033C[4*a1] = a2;
//   probe = sub_568570()  (3 bytes `31 C0 C3`, always 0);
//   if probe < 0 return probe;
//   for i in 0..32: sub_568580(eax = dword_9EF3B8[25*i],
//                              edx = a1,
//                              bl  = (i32)dword[0x9EF3EA + a1 + 100*i] >> 24);
//   return 0.
// For the observed a1 == 0 the byte is record+53 (0x7F in all non-dialog
// records) and the handle is record dword 0.
// ===========================================================================

pub fn r602ag_54b630(
    a1: u32,
    a2: u32,
    probe: i32,
    handles: &[u32; 32],
    notify_bytes: &[u8; 32],
    slot_table: &mut [u32],
    mut notify: impl FnMut(u32, u32, i8),
) -> i32 {
    let at = 4 * a1 as usize + 1;
    if at >= slot_table.len() {
        return -1;
    }
    slot_table[at] = a2;
    if probe < 0 {
        return probe;
    }
    for i in 0..32 {
        notify(handles[i], a1, notify_bytes[i] as i8);
    }
    0
}

// ===========================================================================
// tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn chain_next(chain: &[u32]) -> impl Fn(u32) -> u32 + Copy + '_ {
        move |node| {
            let pos = chain
                .iter()
                .position(|&x| x == node)
                .expect("dump node must be in the recorded chain");
            chain.get(pos + 1).copied().unwrap_or(0)
        }
    }

    #[test]
    fn r602ag_code_pins_match_all_seven_dumps() {
        assert_eq!(r602ag_fnv1a64(&R602AG_56DDA0_BYTES), R602AG_56DDA0_FNV1A64);
        assert_eq!(r602ag_fnv1a64(&R602AG_568570_BYTES), R602AG_568570_FNV1A64);
        assert_eq!(r602ag_fnv1a64(&R602AG_56DDB0_BYTES), R602AG_56DDB0_FNV1A64);
        assert_eq!(R602AG_56DDA0_BYTES, [0xC3]);
        assert_eq!(R602AG_568570_BYTES, [0x31, 0xC0, 0xC3]);
        assert_eq!(
            R602AG_56DDB0_BYTES,
            [
                0x8B, 0x00, 0x85, 0xC0, 0x74, 0x0C, 0x4A, 0x83, 0xFA, 0xFF, 0x74, 0x06, 0x8B, 0x00,
                0x85, 0xC0, 0x75, 0xF4, 0xC3
            ]
        );
        assert_eq!(R602AG_SUB_56E2E0_SHA256.len(), 64);
        assert_eq!(
            R602AG_SUB_56E2E0_SHA256,
            "706514f417ef4eddc85a1b38300dd949b06863e70a10a83aece0c4636021b4a4"
        );
        assert_eq!(
            R602AG_SUB_41AB40_SHA256,
            "a0b69876894ff646d743eb10e82c6f586fa1b7eea4efe1a9a576934452210b46"
        );
        assert_eq!(
            R602AG_SUB_56E200_SHA256,
            "0a2591a20f88915ae4e314ec09500527c431e1d0b4d157bd232e336db478d52e"
        );
        assert_eq!(
            R602AG_SUB_54DC20_SHA256,
            "4264668a0be9ee97d31c97547028c89c841fe8b56734807cd72a7c4b91f1206d"
        );
        assert_eq!(
            R602AG_SUB_548230_SHA256,
            "b2b87b695e3f13813bb7dbedd0a07ad060672683c199c2920c11f96d78cf2742"
        );
        assert_eq!(
            R602AG_SUB_49F1A0_SHA256,
            "e97080b892b3efd146ce0d3e75d26b9ca65217e946404ea3636c10334c878f05"
        );
        assert_eq!(
            R602AG_SUB_42E1A0_SHA256,
            "c27f97d9bf55dc984c39dff05c141da86e3241eebc2ef5a9d376ddc02df57405"
        );
        assert_eq!(
            R602AG_SUB_54B630_SHA256,
            "406b576a0a119e5478a7c903cb8c9b1fe656f79002d7d4d21f7dcfab356c7862"
        );
    }

    #[test]
    fn r602ag_56e2e0_list_lookup_matches_dump_chains() {
        for d in 0..7 {
            let roots = R602AG_ROOTS[d];
            assert_eq!(roots.len(), if d == 5 { 7 } else { 8 });
            for root in roots {
                assert_eq!(root.compare, 0x0056_DDA0);
                assert_eq!(root.context, 0);
                assert_ne!(root.crit, 0);
                assert_eq!(root.crit % 0x20, 0);
                assert!(root.flags <= 3);
                if root.head == 0 {
                    assert_eq!(root.tail, 0);
                    assert_eq!(r602ag_56e2e0(0, 0, |_| 0), 0);
                    assert_eq!(r602ag_56e2e0(0, 7, |_| 0), 0);
                }
            }

            // The count=40 root: 40 consecutive 0x28-byte nodes from head to tail.
            let r40 = roots.iter().find(|r| r.count == 40).unwrap();
            let ch = &R602AG_CHAIN40[d];
            assert_eq!(r40.head, ch[0]);
            assert_eq!(*ch.last().unwrap(), r40.tail);
            assert_eq!(r40.head.wrapping_sub(r40.tail), 39 * 0x28);
            for k in 0..40u32 {
                assert_eq!(ch[k as usize], r40.head - 0x28 * k);
            }
            let next = chain_next(ch);
            assert_eq!(r602ag_56e2e0(r40.head, 0, next), r40.head);
            assert_eq!(r602ag_56e2e0(r40.head, 1, next), r40.head);
            for k in 2..=40u32 {
                assert_eq!(r602ag_56e2e0(r40.head, k, next), ch[(k - 1) as usize]);
            }
            assert_eq!(r602ag_56e2e0(r40.head, 41, next), 0);
            assert_eq!(r602ag_56e2e0(r40.head, 0xFFFF_FFFF, next), 0);

            // The count=85 root: count field is stale; the actual chain is shorter.
            let r85 = roots.iter().find(|r| r.count == 85).unwrap();
            let ch85 = R602AG_CHAIN85[d];
            assert_eq!(ch85.len(), [2usize, 2, 2, 2, 2, 5, 3][d]);
            assert!(ch85.len() < r85.count as usize);
            assert_eq!(r85.head, ch85[0]);
            let next85 = chain_next(ch85);
            for k in 1..=ch85.len() as u32 {
                assert_eq!(r602ag_56e2e0(r85.head, k, next85), ch85[(k - 1) as usize]);
            }
            assert_eq!(r602ag_56e2e0(r85.head, ch85.len() as u32 + 1, next85), 0);
        }
    }

    #[test]
    fn r602ag_56e200_callback_peek_matches_dump_roots() {
        let mut non_empty = 0usize;
        for d in 0..7 {
            for root in R602AG_ROOTS[d] {
                assert_eq!(root.compare, 0x0056_DDA0);
                // callback 0x56DDA0 is a one-byte `ret`: it returns eax = head.
                let got = r602ag_56e200(root.head, root.context, |h, _| h as i32);
                if root.head == 0 {
                    assert_eq!(got, -1);
                } else {
                    assert_eq!(got, root.head as i32);
                    non_empty += 1;
                }
            }
        }
        assert_eq!(non_empty, 14);
        // pairfinal's 40-node root 0x052EE0CC peeks at head 0x052EE754.
        let r40 = R602AG_ROOTS[0].iter().find(|r| r.count == 40).unwrap();
        assert_eq!(r40.addr, 0x052E_E0CC);
        assert_eq!(
            r602ag_56e200(r40.head, r40.context, |h, _| h as i32),
            0x052E_E754
        );
        // synthetic non-null callback: context is passed in edx.
        assert_eq!(r602ag_56e200(0x1234, 0x56, |h, c| (h ^ c) as i32), 0x1262);
    }

    #[test]
    fn r602ag_41ab40_guards_false_in_all_dumps() {
        for d in 0..7 {
            let o = &R602AG_41AB40[d];
            let fire1 = o.e2c != 0 && (o.e38 as i32) < 2;
            let fire2 = o.e34 != 0 && (o.e40 as i32) < 2;
            assert!(!fire1, "dump {d} would decrement 5CCE80");
            assert!(!fire2, "dump {d} would decrement 5CCE88");
            assert_eq!(o.e80, 0);
            assert_eq!(o.e88, 0);
            let (mut e80, mut e88) = (o.e80, o.e88);
            r602ag_41ab40(o.e2c, o.e38, &mut e80, o.e34, o.e40, &mut e88);
            assert_eq!(e80, o.e80);
            assert_eq!(e88, o.e88);
        }
        assert_eq!(R602AG_41AB40[0].e2c, 0x665E90);
        assert_eq!(R602AG_41AB40[0].e38, 3);
        assert_eq!(R602AG_41AB40[1].e34, 0x6653BC);
        assert_eq!(R602AG_41AB40[1].e40, 3);
        assert_eq!(R602AG_41AB40[4].e34, 0x666964);
        assert_eq!(R602AG_41AB40[4].e40, 9);
        assert_eq!(R602AG_41AB40[5].e38, 0);
        assert_eq!(R602AG_41AB40[5].e2c, 0);
        // Branch arithmetic is only exercised synthetically (no dump state hits it).
        let (mut a, mut b) = (20u32, 20u32);
        r602ag_41ab40(1, 1, &mut a, 1, 1, &mut b);
        assert_eq!((a, b), (16, 16));
        r602ag_41ab40(0, 1, &mut a, 1, 2, &mut b);
        assert_eq!((a, b), (16, 16));
        r602ag_41ab40(1, 2, &mut a, 1, 1, &mut b);
        assert_eq!((a, b), (16, 12));
        r602ag_41ab40(1, -1i32 as u32, &mut a, 0, 0, &mut b);
        assert_eq!((a, b), (12, 12));
    }

    #[test]
    fn r602ag_54dc20_dispatch_matches_dump_hwnd_and_callsites() {
        assert_eq!(
            R602AG_HWND,
            [
                0x0026_0594,
                0x00ED_0200,
                0x004F_068A,
                0x08F1_05FE,
                0x03AE_074C,
                0x027F_0CEE,
                0x0CEB_0750
            ]
        );
        for d in 0..7 {
            assert_ne!(R602AG_HWND[d], 0);
            assert!(r602ag_54dc20(R602AG_HWND[d], false, 1, 0, 0));
            assert!(r602ag_54dc20(R602AG_HWND[d], false, 0, 0, 0));
            assert!(!r602ag_54dc20(R602AG_HWND[d], false, 0, 0, 3));
            assert!(r602ag_54dc20(R602AG_HWND[d], true, 0, 0, 0));
            assert!(!r602ag_54dc20(R602AG_HWND[d], true, 0, 5, 0));
        }
        assert!(!r602ag_54dc20(0, false, 1, 0, 0));

        assert!(!r602ag_54dc20(0, true, 0, 0, 0));
        for cs in R602AG_54DC20_CALLSITES {
            let (msg, lparam, send_flag, wparam) = (cs[0], cs[1], cs[2], cs[3]);
            assert_eq!(send_flag, 0);
            assert_eq!(wparam, 0);
            assert!(msg == 0x8200 || msg == 0x0466);
            assert!(lparam <= 1);
            // All three dump call sites take the PostMessageA arm.
            assert!(r602ag_54dc20(R602AG_HWND[0], send_flag != 0, 1, 0, 0));
        }
        assert_eq!(R602AG_54DC20_CALLSITES[0], [0x8200, 1, 0, 0]);
        assert_eq!(R602AG_54DC20_CALLSITES[2], [0x0466, 0, 0, 0]);
    }

    #[test]
    fn r645_54dc20_dump_code_oracle_six_probes_per_dump() {
        for d in 0..7 {
            for &(use_send, post_result, send_result, last_error, zero_hwnd, expect, api_calls) in
                R645_54DC20_ORACLE_CASES.iter()
            {
                let hwnd = if zero_hwnd { 0 } else { R602AG_HWND[d] };
                assert_eq!(
                    r602ag_54dc20(hwnd, use_send, post_result, send_result, last_error),
                    expect,
                    "dump {} use_send {}",
                    d,
                    use_send
                );
                let calls = if hwnd == 0 {
                    0
                } else if use_send {
                    1
                } else if post_result != 0 {
                    1
                } else {
                    2
                };
                assert_eq!(calls, api_calls, "dump {} use_send {}", d, use_send);
            }
        }
        // Distinct register probes: the oracle recorded the API argument vector
        // [hwnd, eax(0x1111), ebx(0x3333), edx(0x2222)] for both Post and Send;
        // GetLastError is called only after a failed PostMessageA.
        assert_eq!(R645_54DC20_ORACLE_REG_PROBES, [0x1111, 0x3333, 0x2222]);
        assert_eq!(R645_54DC20_ORACLE_CASES[0].6, 2);
        assert_eq!(R645_54DC20_ORACLE_CASES[2].6, 1);
        assert_eq!(R645_54DC20_ORACLE_CASES[3].6, 0);
    }

    #[test]
    fn r602ag_548230_slot_allocator_matches_dump_table() {
        for d in 0..7 {
            assert_eq!(R602AG_548230_GUARD[d], 1);
            assert_eq!(R602AG_548230_CALLBACK[d], 0x0054_A8AC);
            assert_eq!(R602AG_548230_CALLBACK[d], R602AG_548230_CALLBACK_VALUE);
            assert_eq!(R602AG_548230_SLOT0_THIRD[d], 0);
            let mut occ = [false; 64];
            for (i, o) in occ.iter_mut().enumerate() {
                *o = (R602AG_548230_OCC_MASK[d] >> i) & 1 != 0;
            }
            let count = occ.iter().filter(|&&b| b).count();
            assert_eq!(count, if d == 5 { 1 } else { 8 });
            // The dump's occupied slots are the contiguous prefix 0..count.
            for (i, &o) in occ.iter().enumerate() {
                assert_eq!(o, i < count, "dump {d} slot {i}");
            }
            let expected = if d == 5 { 1 } else { 8 };
            assert_eq!(r602ag_563a90(&occ), expected);
            let plan = r602ag_548230_plan(R602AG_548230_GUARD[d], &occ).unwrap();
            assert_eq!(plan.slot, expected as u32);
            assert_eq!(plan.callback, 0x0054_A8AC);
            assert!(!occ[plan.slot as usize]);

            // Model the two stores with the dump's slot-0 record pointer as a2.
            let mut table = vec![0u32; 3 * 64];
            table[0] = R602AG_548230_SLOT0[d];
            table[1] = R602AG_548230_SLOT0[d];
            let a2 = R602AG_548230_SLOT0[d];
            assert!(r602ag_548230_write(&mut table, plan.slot as usize, a2).is_ok());
            let at = 3 * plan.slot as usize;
            assert_eq!(table[at], a2);
            assert_eq!(table[at + 1], a2);
            assert_eq!(table[at + 2], 0);
        }
        assert_eq!(R602AG_548230_SLOT0[0], 0x0634_EA28);
        assert_eq!(R602AG_548230_SLOT0[5], 0x0687_14C8);
        assert_eq!(r602ag_563a90(&[true; 64]), -9);
        let mut empty = [false; 64];
        assert_eq!(r602ag_563a90(&empty), 0);
        empty[0] = true;
        assert_eq!(r602ag_563a90(&empty), 1);
        assert_eq!(r602ag_548230_plan(0, &empty), Err(-10));
        assert_eq!(r602ag_548230_plan(1, &[true; 64]), Err(-9));
        assert!(r602ag_548230_write(&mut [0u32; 3], 1, 7).is_err());
    }

    #[test]
    fn r602ag_49f1a0_appends_1024_and_zero_uses_dump_bytes() {
        assert_eq!(R602AG_49F1A0_PUSH0, [0x6A, 0x00]);
        assert_eq!(R602AG_49F1A0_PUSH1024, [0x68, 0x00, 0x04, 0x00, 0x00]);
        assert_eq!(R602AG_49F1A0_RET, [0xEC, 0x5D, 0xC2]);
        for d in 0..7 {
            let c = &R602AG_49F1A0_490100[d];
            assert_eq!(c[0], 0); // dword_729450 == 0: caller 490100 does not call
            let args = [
                c[0] as i32,
                0,
                (c[3] + 7) as i32,
                0xFF00_0008u32 as i32,
                (c[4] - 1) as i32,
                380,
                0,
                0,
                0,
                0,
            ];
            let out = r602ag_49f1a0(args);
            assert_eq!(&out[..10], &args);
            assert_eq!(out[10], 1024);
            assert_eq!(out[11], 0);
        }
        // pairfinal dword_729440 = 281 -> a5 = 280, a6 = 380 (0x17C).
        assert_eq!(R602AG_49F1A0_490100[0][4], 281);
        assert_eq!(R602AG_49F1A0_490100[0][3], 121);
        assert_eq!(R602AG_49F1A0_490100[6][4], 208);
        let out = r602ag_49f1a0([1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
        assert_eq!(out, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 1024, 0]);
    }

    #[test]
    fn r602ag_42e1a0_dispatch_plan_matches_dump_globals() {
        for d in 0..7 {
            let o = &R602AG_42E1A0[d];
            assert_eq!(o.d5aebf4, 1);
            let ecx = r602ag_42e1a0_ecx(o.d7c3d00);
            assert_eq!(ecx, (o.d7c3d00 * 127) / 128);
            assert_eq!(ecx, if o.d7c3d00 == 100 { 99 } else { 96 });
            let p0 = r602ag_42e1a0_plan(0, o.d7c3d00, o.d5cf0b0);
            let p1 = r602ag_42e1a0_plan(1, o.d7c3d00, o.d5cf0b0);
            assert_eq!((p0.edx, p1.edx), (6, 7));
            assert_eq!(p0.ecx, ecx);
            assert_eq!(p0.ebx, 0);
            assert_eq!(p0.stack_arg, 0x40);
            assert_eq!(p0.eax, o.d5cf0b0);
            assert_eq!(p1.eax, o.d5cf0b0);
            // 42E1F0 early exits: dialog has 5CF0B0 == -1 -> return 0.
            assert_eq!(
                r602ag_42e1f0_early(o.d5aebf4, o.d5cf0b0),
                if d == 5 { Some(0) } else { None }
            );
            if d != 5 {
                assert_ne!(o.d5cf0b0, o.d5cf0bc);
                assert_eq!(
                    r602ag_42e1f0_byte(o.d5cf0b0, o.d5cf0bc, ecx, o.d5cefec, o.d7c3d00),
                    ecx as u8
                );
            }
            assert_eq!(o.d7c4ca0, 0);
        }
        assert_eq!(R602AG_42E1A0[0].d7c3d00, 100);
        assert_eq!(R602AG_42E1A0[5].d7c3d00, 97);
        assert_eq!(R602AG_42E1A0[5].d5cf0b0, 0xFFFF_FFFF);
        assert_eq!(R602AG_42E1A0[5].d5cf0bc, 0xFFFF_FFFF);
        assert_eq!(R602AG_42E1A0[6].d7c3d00, 97);
        assert_eq!(r602ag_42e1f0_early(0, 1), Some(-1));
        // synthetic equal-branch scaling: (75 * 100 * 99) >> 14 = 45.
        assert_eq!(
            r602ag_42e1f0_byte(5, 5, 99, 75, 100),
            ((75u32 * 100 * 99) >> 14) as u8
        );
        assert_eq!(r602ag_42e1f0_byte(5, 5, 99, 75, 100), 45);
    }

    #[test]
    fn r602ag_54b630_loop_matches_dump_records() {
        for d in 0..7 {
            assert_eq!(R602AG_54B630_GUARD[d], 1);
            let handles = &R602AG_54B630_HANDLES[d];
            let b53 = &R602AG_54B630_B53[d];
            let mut calls: Vec<(u32, u32, i8)> = Vec::new();
            let mut slot = R602AG_54B630_SLOT0[d];
            let observed_a2 = R602AG_54B630_SLOT0[d][1];
            let ret = r602ag_54b630(0, observed_a2, 0, handles, b53, &mut slot, |h, a, b| {
                calls.push((h, a, b))
            });
            assert_eq!(ret, 0);
            assert_eq!(slot, R602AG_54B630_SLOT0[d]);
            assert_eq!(slot[1], observed_a2);
            assert_eq!(calls.len(), 32);
            for i in 0..32 {
                assert_eq!(calls[i], (handles[i], 0, b53[i] as i8));
            }
            assert_eq!(
                b53.iter().filter(|&&x| x == 0x7F).count(),
                if d == 5 { 17 } else { 32 }
            );
            // a2 write is the only slot-table change: 0x9F033C = a2.
            let mut s2 = R602AG_54B630_SLOT0[d];
            calls.clear();
            let ret2 = r602ag_54b630(0, 0x64, 0, handles, b53, &mut s2, |h, a, b| {
                calls.push((h, a, b))
            });
            assert_eq!(ret2, 0);
            assert_eq!(s2[1], 0x64);
            assert_eq!(s2[0], R602AG_54B630_SLOT0[d][0]);
            assert_eq!(s2[2], R602AG_54B630_SLOT0[d][2]);
            assert_eq!(calls.len(), 32);
        }
        assert_eq!(R602AG_54B630_HANDLES[0][0], 0x4A0);
        assert_eq!(R602AG_54B630_HANDLES[0][1], 0x421);
        assert_eq!(R602AG_54B630_HANDLES[0][31], 0x41F);
        assert_eq!(R602AG_54B630_HANDLES[5][31], 0);
        assert_eq!(R602AG_54B630_B54[0], [0u8; 32]);
        // probe < 0 returns immediately, after the slot store.
        let mut s3 = R602AG_54B630_SLOT0[0];
        let mut n = 0;
        let r = r602ag_54b630(
            0,
            0x77,
            -13,
            &R602AG_54B630_HANDLES[0],
            &R602AG_54B630_B53[0],
            &mut s3,
            |_, _, _| n += 1,
        );
        assert_eq!(r, -13);
        assert_eq!(s3[1], 0x77);
        assert_eq!(n, 0);
    }
}
