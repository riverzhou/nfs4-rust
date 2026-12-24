//! Round 600 batch Q: dump-numeric alignment of eight five-caller functions.
//!
//! Evidence = decompilation (`re/decompiled/all/`) + seven sparse full-process
//! dumps, each addressed through its `*.full.bin.ranges.json` sidecar (a VA is
//! never used as a flat `mmap` offset). Dump order:
//! `pairfinal` (tick 559), `gstatecheck`, `gstatecheck2`, `inputlive`,
//! `inputlive2`, the R594-A `dialog` snapshot and the R595-C `pause` snapshot.
//! `pairfinal_state.json` / `gstate_frame1435_state.json` supply the independent
//! `track.node_count = 1087` cross-check for `sub_41D960`.
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | `4E4E70` | partial | all 4 head globals (`8526B0/B8/758`, `8535E0`) are 0 in 7/7 dumps -> only the NULL early-out is observed |
//! | `54A4C8` | verified | `9EF370=1`, `9E6FC4[0]` is the sole live audio slot; its 16 dwords are identical modulo addresses (`+8` handle `0x4E7/0x508/0x41/0x5AD`, `+0x18=0`, `+0x1c/+0x20=0xE5622`, ...); 31 other slots are 0 |
//! | `550C30` | partial | default `9ED650` object `+0x43C/+0x440/+0x444` all 0 in 7/7 -> only the `busy=0` else path is observed |
//! | `420470` | verified | dump state70 2/1, 5CEB90=0, queue 78/75/0; R645 W6 dump-code oracle records full call order (loops 78/75/0) + state70=3 CD compare branch |
//! | `453660` | verified | 7 live FILE* (`0x5C45BE...`) for sizes `[40,168,12,8880,172,108,336]`; all 60 record keys `0xFFFFFFFF`; `7C4B80=67BE74=1`; E:/NFS4 files divide exactly |
//! | `56AEF0` | verified | arena `5C6CF8..A11330` = 14336 words, 3 blocks at word 0/482/1124 with `(size, refs)` `(480,2) (640,2) (13210,0)` in 7/7 dumps |
//! | `576330` | verified | 7/7 `5C79B0=0`, all 16 streams 0, `5C4750` free-list head non-null; Unicorn oracle x112: return 0, `5C79B0`=old `5C4750`, `5C4750`=`*(old+0x18)` |
//! | `41D960` | verified | `65A9D0=1087` in 6 dumps (0 in dialog) == state.json `track.node_count`; 8 racer road_nodes per dump + 42A260 window starts give 96 evaluated triples |
//!
//! None of these pure models is wired into engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

/// 64-bit FNV-1a, pinning the instruction bytes read from the dumps.
pub fn r600q_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

pub const R600Q_DUMP_NAMES: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

// ===========================================================================
// Instruction byte pins (identical in all seven dumps)
// ===========================================================================

pub struct R600qCodePin {
    pub name: &'static str,
    pub ea: u32,
    pub size: usize,
    pub sha256: &'static str,
    pub fnv1a64: u64,
    pub callers: [u32; 5],
}

pub const R600Q_CODE_PINS: [R600qCodePin; 8] = [
    R600qCodePin {
        name: "sub_4E4E70",
        ea: 0x004E_4E70,
        size: 156,
        sha256: "63e3bf80c9fd81c5dc1e556c9f1deedeaa8ee690ab91dd39e59686b353493e1c",
        fnv1a64: 0x2C77_F080_9095_F52D,
        callers: [0x00514230, 0x005150F0, 0x00515690, 0x00517240, 0x00517300],
    },
    R600qCodePin {
        name: "sub_54A4C8",
        ea: 0x0054_A4C8,
        size: 150,
        sha256: "893348e5e4a50bb52582b6a254c1fe6e56c38f270495440c8dd86bf04a043b21",
        fnv1a64: 0x9968_5BF1_B930_93BC,
        callers: [0x0054A448, 0x00420500, 0x00420570, 0x0042A2D0, 0x0042A340],
    },
    R600qCodePin {
        name: "sub_550C30",
        ea: 0x0055_0C30,
        size: 145,
        sha256: "fecd9a3b147dedfb3ffd2cdb4c2bfc71857e0ae813a3bf3df83327a1cee2dc06",
        fnv1a64: 0x3654_C938_753E_8101,
        callers: [0x0054CA40, 0x00550860, 0x00550A80, 0x00551040, 0x00574090],
    },
    R600qCodePin {
        name: "sub_420470",
        ea: 0x0042_0470,
        size: 142,
        sha256: "ca2b15aecbc5913285c4142d25b4c5d1a09a614366e7185004dbc7b321add34d",
        fnv1a64: 0x5498_01C7_B312_E60F,
        callers: [0x00429F20, 0x0042E4A0, 0x0042E510, 0x004927B0, 0x004C2820],
    },
    R600qCodePin {
        name: "sub_453660",
        ea: 0x0045_3660,
        size: 140,
        sha256: "55ede741cbe9c7edfbe41a60f525fd8dd4265efbf77a76f7d965a545bbe6b761",
        fnv1a64: 0x78B7_E8C0_506E_BCAC,
        callers: [0x00450330, 0x00450D70, 0x00451380, 0x00452170, 0x004522C0],
    },
    R600qCodePin {
        name: "sub_56AEF0",
        ea: 0x0056_AEF0,
        size: 130,
        sha256: "048560fcb4f3c49bdfb395f3b802842f58348dc3a83adb0d3f0ddeb238ce8fc3",
        fnv1a64: 0x2719_7DB4_B68D_BE1A,
        callers: [0x00551E40, 0x0056AA90, 0x0056AB20, 0x00573DE0, 0x005808B0],
    },
    R600qCodePin {
        name: "sub_576330",
        ea: 0x0057_6330,
        size: 129,
        sha256: "a32aa5d84ded986dfb4c05ed01824376d974c82b8fe7b8814763c46b7290ad3f",
        fnv1a64: 0x2F55_A30D_F7BB_3354,
        callers: [0x0055F310, 0x0055F530, 0x005763C0, 0x00576440, 0x005764B0],
    },
    R600qCodePin {
        name: "sub_41D960",
        ea: 0x0041_D960,
        size: 117,
        sha256: "96abd712b4cb60f174aff423441d6bd43b76830db3a4052f8bc072e0fafe0892",
        fnv1a64: 0x2062_D42F_2083_8E93,
        callers: [0x00404360, 0x004059A0, 0x00405A00, 0x00407CD0, 0x0042A260],
    },
];

// ===========================================================================
// sub_4E4E70 — destroy a locked intrusive list (156 B, 5 callers, audio)
// ===========================================================================
//
// Disassembly 0x004E4E70..0x004E4F0C (EAX = head-pointer address; ECX is never
// read, so Hex-Rays' `a2` is an artifact):
//   if (head_addr == NULL || *head_addr == 0) return;
//   root = *head_addr; lock = *(root + 0x20);
//   if (lock) EnterCriticalSection(lock);
//   *head_addr = 0;
//   for (node = *(root + 0x28); node; node = *(node + 4)) sub_545B30(node);
//   sub_545B30(root);
//   if (lock) { LeaveCriticalSection(lock); sub_555510(lock); }
// `sub_545B30` is the block free helper; `sub_555510` deletes and recycles the
// critical section.
//
// The five callers pass &dword_8526B0, &dword_8526B8, &dword_852758 and
// &dword_8535E0. All four head words are 0 in all seven dumps, so the dumps
// only pin the early-out (partial); the non-empty path is modelled from the
// instruction bytes and tested with synthetic node chains.

pub const R600Q_4E4E70_HEAD_VAS: [u32; 4] = [0x0085_26B0, 0x0085_26B8, 0x0085_2758, 0x0085_35E0];

/// Per-dump values of `dword_8526B0`, `dword_8526B8`, `dword_852758`,
/// `dword_8535E0` (in that order); all zero in 7/7 dumps.
pub const R600Q_4E4E70_HEADS: [[u32; 4]; 7] = [[0; 4]; 7];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct R600q4e4e70Plan {
    pub enter_lock: bool,
    pub clear_head: bool,
    pub freed_nodes: u32,
    pub freed_root: bool,
    pub leave_lock: bool,
    pub recycle_lock: bool,
}

/// Pure model of `sub_4E4E70`. `next_chain` holds the node `next` pointers
/// starting from `*(root + 0x28)` and is terminated by 0 (or by the slice end).
pub fn r600q_4e4e70_plan(head: u32, root_lock: u32, next_chain: &[u32]) -> R600q4e4e70Plan {
    if head == 0 {
        return R600q4e4e70Plan::default();
    }
    let mut freed_nodes = 0u32;
    for &n in next_chain {
        if n == 0 {
            break;
        }
        freed_nodes += 1;
    }
    let has_lock = root_lock != 0;
    R600q4e4e70Plan {
        enter_lock: has_lock,
        clear_head: true,
        freed_nodes,
        freed_root: true,
        leave_lock: has_lock,
        recycle_lock: has_lock,
    }
}

// ===========================================================================
// sub_54A4C8 — stop/reset one audio slot (150 B, 5 callers, audio)
// ===========================================================================
//
// Disassembly 0x0054A4C8..0x0054A55E:
//   if (byte_9EF370 == 0) return -10;
//   slot = sub_549CC4(a1);                 // a1 < 0x20 ? dword_9E6FC4[a1] : 0
//   if (!slot) return -8;
//   if ((i32)slot[2] >= 0) sub_5662AC(slot[3]);   // EAX = slot+0xC
//   slot[2] = -1;
//   if ((u8)slot[6] == 0) sub_52DFB0(slot[1]);
//   *(u8*)(slot + 0x14) = 0;  *(u8*)(slot + 0x16) = 0;  *(u8*)(slot + 0x17) = 0;
//   memset(slot + 0x1C, 0, 4);  memset(slot + 0x20, 0, 4);
//   memset(slot + 0x24, 0, 12); memset(slot + 0x30, 0, 12);
//   return 0;
// (the four `memset_` calls are 0x546C10 with EAX=dst, EDX=0, EBX=size).
//
// Dumps: byte_9EF370 = 1 in 7/7; dword_9E6FC4[0] is the only non-zero slot
// (all other 31 are 0). The 16 dwords at slot[0..16] are byte-identical
// modulo the per-dump addresses: +0x08 handle = 0x4E7 (4 dumps) / 0x508
// (gstatecheck2) / 0x41 (dialog) / 0x5AD (pause); +0x0C = 0; +0x18 low byte =
// 0; +0x1C = +0x20 = 0xE5622; +0x24..+0x38 = -1, 0x7F650000, 0x40 twice;
// +0x3C = -1.  `dword_A11230[0]` is non-null and its first dword equals the
// +0x08 handle in all seven dumps.  So slot 0 takes the whole body, and
// `sub_549CC4(a1) == 0` for a1 = 1..31 (observed) and for a1 >= 32 (bound).

pub const R600Q_54A4C8_9EF370: [u8; 7] = [1; 7];

/// `dword_9E6FC4[0]`, the sole non-null audio slot pointer, per dump.
pub const R600Q_54A4C8_SLOT0: [u32; 7] = [
    0x0536_E760,
    0x029D_E760,
    0x02A8_E760,
    0x029F_E760,
    0x029D_E760,
    0x029D_E760,
    0x0295_E760,
];

/// Bit i set when `dword_9E6FC4[i] != 0`; only bit 0 is set in every dump.
pub const R600Q_54A4C8_NONZERO_SLOT_MASK: [u32; 7] = [1; 7];

/// 16 dwords read at `dword_9E6FC4[0]` in the seven dumps.
pub const R600Q_54A4C8_SLOT0_DWORDS: [[u32; 16]; 7] = [
    [
        0x0536E7B0, 0x05371328, 0x000004E7, 0x00000000, 0x00000100, 0x00011401, 0x00000000,
        0x000E5622, 0x000E5622, 0xFFFFFFFF, 0x7F650000, 0x00000040, 0xFFFFFFFF, 0x7F650000,
        0x00000040, 0xFFFFFFFF,
    ],
    [
        0x029DE7B0, 0x029E1328, 0x000004E7, 0x00000000, 0x00000100, 0x00011401, 0x00000000,
        0x000E5622, 0x000E5622, 0xFFFFFFFF, 0x7F650000, 0x00000040, 0xFFFFFFFF, 0x7F650000,
        0x00000040, 0xFFFFFFFF,
    ],
    [
        0x02A8E7B0, 0x02A91328, 0x00000508, 0x00000000, 0x00000100, 0x00011401, 0x00000000,
        0x000E5622, 0x000E5622, 0xFFFFFFFF, 0x7F650000, 0x00000040, 0xFFFFFFFF, 0x7F650000,
        0x00000040, 0xFFFFFFFF,
    ],
    [
        0x029FE7B0, 0x02A01328, 0x000004E7, 0x00000000, 0x00000100, 0x00011401, 0x00000000,
        0x000E5622, 0x000E5622, 0xFFFFFFFF, 0x7F650000, 0x00000040, 0xFFFFFFFF, 0x7F650000,
        0x00000040, 0xFFFFFFFF,
    ],
    [
        0x029DE7B0, 0x029E1328, 0x000004E7, 0x00000000, 0x00000100, 0x00011401, 0x00000000,
        0x000E5622, 0x000E5622, 0xFFFFFFFF, 0x7F650000, 0x00000040, 0xFFFFFFFF, 0x7F650000,
        0x00000040, 0xFFFFFFFF,
    ],
    [
        0x029DE7B0, 0x029E1328, 0x00000041, 0x00000000, 0x00000200, 0x00021401, 0x00000000,
        0x000E5622, 0x000E5622, 0xFFFFFFFF, 0x7F650000, 0x00000040, 0xFFFFFFFF, 0x7F650000,
        0x00000040, 0xFFFFFFFF,
    ],
    [
        0x0295E7B0, 0x02961328, 0x000005AD, 0x00000000, 0x00000100, 0x00011401, 0x00000000,
        0x000E5622, 0x000E5622, 0xFFFFFFFF, 0x7F650000, 0x00000040, 0xFFFFFFFF, 0x7F650000,
        0x00000040, 0xFFFFFFFF,
    ],
];

/// `dword_A11230[0]`, the stream object `sub_5662AC(0)` looks up (per dump).
pub const R600Q_54A4C8_A11230_0: [u32; 7] = [
    0x0536_EB20,
    0x029D_EB20,
    0x02A8_EB20,
    0x029F_EB20,
    0x029D_EB20,
    0x029D_EB20,
    0x0295_EB20,
];

/// First dword of `dword_A11230[0]` (the stream handle) per dump; equals the
/// `+0x08` dword of the active audio slot in all seven dumps.
pub const R600Q_54A4C8_A11230_0_HANDLE: [u32; 7] = [1255, 1255, 1288, 1255, 1255, 65, 1453];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R600q54a4c8Outcome {
    pub status: i32,
    /// `sub_5662AC(slot[3])` was called (slot[2] was >= 0).
    pub released: bool,
    /// `sub_52DFB0(slot[1])` was called (byte at slot+0x18 was 0).
    pub closed: bool,
}

/// Pure model of `sub_54A4C8` operating on the 16 observed slot dwords.
/// `slot == None` means `sub_549CC4(a1)` returned 0.
pub fn r600q_54a4c8_run(enabled: bool, slot: Option<&mut [u32; 16]>) -> R600q54a4c8Outcome {
    if !enabled {
        return R600q54a4c8Outcome {
            status: -10,
            released: false,
            closed: false,
        };
    }
    let Some(s) = slot else {
        return R600q54a4c8Outcome {
            status: -8,
            released: false,
            closed: false,
        };
    };
    let released = (s[2] as i32) >= 0;
    s[2] = u32::MAX; // *(i32*)(slot+8) = -1
    let closed = (s[6] & 0xFF) == 0; // byte at slot+0x18
                                     // clear bytes +0x14, +0x16, +0x17, keep byte +0x15
    s[5] &= 0x0000_FF00;
    // 0x546C10 clears +0x1C (4), +0x20 (4), +0x24 (12), +0x30 (12)
    s[7] = 0;
    s[8] = 0;
    for d in s.iter_mut().take(15).skip(9) {
        *d = 0;
    }
    R600q54a4c8Outcome {
        status: 0,
        released,
        closed,
    }
}

// ===========================================================================
// sub_550C30 — release the active audio device object and record timing
// ===========================================================================
//
// EAX = device struct pointer (NULL -> &dword_9ED650).  Disassembly:
//   obj = v[271] (v + 0x43C); ctx = v[272] (v + 0x440);
//   if (obj != 0) {
//     (*(vtable[obj] + 0x80))(obj, ctx);
//     v[271] = 0; v[272] = 0; *(u8*)(v + 0x444) = 0;
//     elapsed = GetTickCount() - dword_5C4388;
//     dword_5C437C = elapsed; if (elapsed > dword_5C4380) dword_5C4380 = elapsed;
//     LeaveCriticalSection(dword_5C3A24);
//   }
//   dword_5C398C = 0;            // busy = false on both paths
//
// Dumps: dword_9ED650+0x43C = +0x440 = 0 and +0x444 = 0 in 7/7 dumps, with
// dword_9ED650[0] also 0; 5C4388 = 5C437C = 5C4380 = 5C398C = 0 and
// 5C3A24 != 0 (a mapped CRITICAL_SECTION with LockCount=-1, RecursionCount=-1).
// Only the `obj == 0` else path (busy := 0) is observed -> partial.

pub const R600Q_550C30_OBJ_43C: [u32; 7] = [0; 7];
pub const R600Q_550C30_CTX_440: [u32; 7] = [0; 7];
pub const R600Q_550C30_FLAG_444: [u8; 7] = [0; 7];
pub const R600Q_550C30_5C4388: [u32; 7] = [0; 7];
pub const R600Q_550C30_5C437C: [u32; 7] = [0; 7];
pub const R600Q_550C30_5C4380: [u32; 7] = [0; 7];
pub const R600Q_550C30_5C398C: [u32; 7] = [0; 7];
pub const R600Q_550C30_5C3A24: [u32; 7] = [
    11800544, 2035680, 2035680, 42930144, 2035680, 11014112, 2035680,
];
/// First six dwords of the CRITICAL_SECTION at `dword_5C3A24` (same in 7/7).
pub const R600Q_550C30_CS_FIELDS: [u32; 6] = [0xFFFF_FFFF, 0xFFFF_FFFF, 0, 0, 0, 0x0200_07D0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R600q550c30Plan {
    pub release_object: bool,
    pub clear_object: bool,
    pub clear_context: bool,
    pub clear_flag: bool,
    pub update_timing: bool,
    pub leave_lock: bool,
    pub set_busy_zero: bool,
}

pub fn r600q_550c30_plan(obj: u32, ctx: u32, flag: u8) -> R600q550c30Plan {
    if obj != 0 {
        R600q550c30Plan {
            release_object: true,
            clear_object: true,
            clear_context: true,
            clear_flag: true,
            update_timing: true,
            leave_lock: true,
            set_busy_zero: true,
        }
    } else {
        R600q550c30Plan {
            release_object: false,
            clear_object: false,
            clear_context: false,
            clear_flag: false,
            update_timing: false,
            leave_lock: false,
            set_busy_zero: true,
        }
    }
}

/// `v3 = GetTickCount() - dword_5C4388` (32-bit wrap), then
/// `dword_5C4380 = max(dword_5C4380, v3)` when v3 is strictly greater.
pub fn r600q_550c30_elapsed(now: u32, start: u32) -> u32 {
    now.wrapping_sub(start)
}

pub fn r600q_550c30_max_elapsed(elapsed: u32, max: u32) -> u32 {
    if elapsed > max {
        elapsed
    } else {
        max
    }
}

// ===========================================================================
// sub_420470 — end-of-session audio/CD teardown (142 B, 5 callers, audio)
// ===========================================================================
//
// Disassembly 0x00420470..0x004204FE:
//   if (dword_5CEA70 == 3) {
//     if (dword_7C3CF8 != dword_7C3CEC) sub_420B90();
//     return;
//   }
//   if (dword_5CEA5C != 0) sub_421720();
//   sub_5499C0(eax=dword_5CEB90, edx=1000, ebx=0);
//   while (sub_54A650(eax=dword_5CEB90) > 0) sub_54A790();
//   sub_54A4C8(eax=dword_5CEB90);
//   sub_4205E0();
//   sub_41FD40();
//   dword_5CEA70 = 0;
//
// Dumps: 5CEA70 = 2 in six dumps / 1 in dialog (never 3), 5CEA5C = 0,
// 5CEB90 = 0 -> the audio slot lookup is index 0 (`dword_9E6FC4[0]`),
// 7C3CF8 = 7C3CEC = 0.  `sub_54A650(0)` evaluates from the dump to 78 in
// five dumps, 75 in dialog, 0 in pause (handle 0x4E7/0x508/0x41/0x5AD ->
// 9EF3B8 + 100*(handle & 31), status byte at 9EF3E2 + 100*idx >> 24), so the
// loop runs in six dumps and is skipped in pause.  5CEA7C == 9E6FC4[0],
// 5AEBF8 = 1, 7C3C18 = 0 in 7/7 -> the sub_4205E0 tail branch is live.
// The actual loop callbacks / final sub_41FD40 argument are not observable in
// the snapshots -> partial (same conclusion as the sibling sub_420500 row).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R600q420470Dump {
    pub name: &'static str,
    pub state70: u32,
    pub state5c: u32,
    pub state_5ceb90: u32,
    pub state_5cea7c: u32,
    pub slot0: u32,
    pub handle: u32,
    pub queue_return: i32,
    pub d_5aebf8: u32,
    pub d_7c3c18: u32,
    pub d_7c3cf8: u32,
    pub d_7c3cec: u32,
}

pub const R600Q_420470_DUMP: [R600q420470Dump; 7] = [
    R600q420470Dump {
        name: "pairfinal",
        state70: 2,
        state5c: 0,
        state_5ceb90: 0,
        state_5cea7c: 0x0536_E760,
        slot0: 0x0536_E760,
        handle: 0x4E7,
        queue_return: 78,
        d_5aebf8: 1,
        d_7c3c18: 0,
        d_7c3cf8: 0,
        d_7c3cec: 0,
    },
    R600q420470Dump {
        name: "gstatecheck",
        state70: 2,
        state5c: 0,
        state_5ceb90: 0,
        state_5cea7c: 0x029D_E760,
        slot0: 0x029D_E760,
        handle: 0x4E7,
        queue_return: 78,
        d_5aebf8: 1,
        d_7c3c18: 0,
        d_7c3cf8: 0,
        d_7c3cec: 0,
    },
    R600q420470Dump {
        name: "gstatecheck2",
        state70: 2,
        state5c: 0,
        state_5ceb90: 0,
        state_5cea7c: 0x02A8_E760,
        slot0: 0x02A8_E760,
        handle: 0x508,
        queue_return: 78,
        d_5aebf8: 1,
        d_7c3c18: 0,
        d_7c3cf8: 0,
        d_7c3cec: 0,
    },
    R600q420470Dump {
        name: "inputlive",
        state70: 2,
        state5c: 0,
        state_5ceb90: 0,
        state_5cea7c: 0x029F_E760,
        slot0: 0x029F_E760,
        handle: 0x4E7,
        queue_return: 78,
        d_5aebf8: 1,
        d_7c3c18: 0,
        d_7c3cf8: 0,
        d_7c3cec: 0,
    },
    R600q420470Dump {
        name: "inputlive2",
        state70: 2,
        state5c: 0,
        state_5ceb90: 0,
        state_5cea7c: 0x029D_E760,
        slot0: 0x029D_E760,
        handle: 0x4E7,
        queue_return: 78,
        d_5aebf8: 1,
        d_7c3c18: 0,
        d_7c3cf8: 0,
        d_7c3cec: 0,
    },
    R600q420470Dump {
        name: "dialog",
        state70: 1,
        state5c: 0,
        state_5ceb90: 0,
        state_5cea7c: 0x029D_E760,
        slot0: 0x029D_E760,
        handle: 0x41,
        queue_return: 75,
        d_5aebf8: 1,
        d_7c3c18: 0,
        d_7c3cf8: 0,
        d_7c3cec: 0,
    },
    R600q420470Dump {
        name: "pause",
        state70: 2,
        state5c: 0,
        state_5ceb90: 0,
        state_5cea7c: 0x0295_E760,
        slot0: 0x0295_E760,
        handle: 0x5AD,
        queue_return: 0,
        d_5aebf8: 1,
        d_7c3c18: 0,
        d_7c3cf8: 0,
        d_7c3cec: 0,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R600q420470Plan {
    /// dword_5CEA70 == 3 -> only the CD comparison branch runs.
    pub cd_stop_only: bool,
    pub close_cd_421720: bool,
    pub reset_state70: bool,
    pub queue_loop_runs: bool,
    pub slot_index: u32,
    pub uses_slot0: bool,
}

pub fn r600q_420470_plan(
    state70: u32,
    state5c: u32,
    ptr_5ceb90: u32,
    queue_return: i32,
) -> R600q420470Plan {
    if state70 == 3 {
        return R600q420470Plan {
            cd_stop_only: true,
            close_cd_421720: false,
            reset_state70: false,
            queue_loop_runs: false,
            slot_index: 0,
            uses_slot0: false,
        };
    }
    R600q420470Plan {
        cd_stop_only: false,
        close_cd_421720: state5c != 0,
        reset_state70: true,
        queue_loop_runs: queue_return > 0,
        slot_index: ptr_5ceb90,
        uses_slot0: ptr_5ceb90 == 0,
    }
}

/// `sub_4205E0`'s tail gate: `7C3C18 == 0 && 5AEBF8 != 0 && 5CEA7C != 0`.
pub fn r600q_420470_tail_active(d_7c3c18: u32, d_5aebf8: u32, d_5cea7c: u32) -> bool {
    d_7c3c18 == 0 && d_5aebf8 != 0 && d_5cea7c != 0
}

/// The `state70 == 3` branch of sub_420470 compares dword_7C3CF8 with
/// dword_7C3CEC and calls sub_420B90 only when they differ (R645 W6 dump-code
/// oracle: equal -> 0 calls and 5CEA70 stays 3; 0x10 vs 0 -> exactly one
/// 420B90 call, still 3; state70 != 3 never calls 420B90).
pub fn r600q_420470_cd_compare(d_7c3cf8: u32, d_7c3cec: u32) -> bool {
    d_7c3cf8 != d_7c3cec
}

// ===========================================================================
// sub_453660 — cached-or-fwrite record commit (140 B, 5 callers, car)
// ===========================================================================
//
// Disassembly 0x00453660..0x004536EC:
//   sub_450000(a1, a2, a3);                       // Car.CDB in-memory cache
//   h = *off_5B076C[a1]; if (!h) h = sub_450220(a1);
//   if (!h) return 0;
//   if (sub_453790(a1, a2) == 0) return 0;        // fseek(h, size[a1]*a2, 0)
//   n = fwrite_(a3, dword_5B0734[a1], h, 1);
//   return n == 1 ? 1 : 0;
//
// Dumps: the seven file-pointer slots `off_5B076C[0..7]` point at the globals
// `0x679650...`; dereferencing them yields seven distinct non-null FILE*
// `[0x5C45BE,0x5C45D8,0x5C45F2,0x5C460C,0x5C4626,0x5C45A4,0x5C458A]` whose
// CRT `_file` fields are 5,6,7,8,9,4,3.  Record sizes
// `dword_5B0734 = [40,168,12,8880,172,108,336]` and opcode counts
// `dword_5B0718 = [1,2,2,2,2,1,1]` are identical in 7/7 dumps.  All 60
// `dword_67BE70[43*i]` keys are `0xFFFFFFFF` and `7C4B80 == 67BE74 == 1`
// (the row0..59 bytes are the same 10320-byte block, sha256
// da633517...a254791, in all dumps), so the `sub_450000` cache condition
// (`a1==1 && 7C4B80==67BE74 && *a3==1`) is true but no record matches a
// non-negative a2; the first free slot is 0.  The seven E:/NFS4 files are
// exact multiples of the record sizes: 80/40=2, 168/168=1, 24/12=2,
// 8880/8880=1, 172/172=1, 1296/108=12, 11088/336=33.
// As with the verified read counterpart sub_4536F0, the actual fwrite return
// is modelled as an input; all dump-visible gates and the seek arithmetic are
// pinned -> verified.

pub const R600Q_453660_5B0734: [u32; 7] = [40, 168, 12, 8880, 172, 108, 336];
pub const R600Q_453660_5B0718: [u32; 7] = [1, 2, 2, 2, 2, 1, 1];
pub const R600Q_453660_OFF_5B076C: [u32; 7] = [
    0x0067_9650,
    0x0067_9654,
    0x0067_965C,
    0x0067_9660,
    0x0067_9658,
    0x0067_9664,
    0x0067_9668,
];
pub const R600Q_453660_FILE_HANDLES: [u32; 7] = [
    0x005C_45BE,
    0x005C_45D8,
    0x005C_45F2,
    0x005C_460C,
    0x005C_4626,
    0x005C_45A4,
    0x005C_458A,
];
/// CRT `_file` dword (offset +0x10) of the seven FILE structs.
pub const R600Q_453660_FILE_FD: [u32; 7] = [5, 6, 7, 8, 9, 4, 3];
pub const R600Q_453660_OFF_5B07A0: [u32; 7] = [
    0x0067_9678,
    0x0067_96A0,
    0x0067_9748,
    0x0067_9754,
    0x0067_BA04,
    0x0067_BAB0,
    0x0067_BB1C,
];
/// All 60 keys in `dword_67BE70[43*i]` are the empty sentinel.
pub const R600Q_453660_RECORD_KEYS: [u32; 60] = [u32::MAX; 60];
pub const R600Q_453660_RECORD_ROW_SHA256: &str =
    "da6335173b578db0a47d93bd4c3d32f788d5c13248a2851dca1d6a415a254791";
pub const R600Q_453660_7C4B80: u32 = 1;
pub const R600Q_453660_67BE74: u32 = 1;
/// Read-only `E:/NFS4` file sizes for the seven slots (Players.CDB, Car.CDB,
/// Unlocked.CDB, Tiers.CDB, Trophy.CDB, TEXT/TierDef.CDB, TEXT/CircDef.CDB).
pub const R600Q_453660_FILE_BYTES: [u32; 7] = [80, 168, 24, 8880, 172, 1296, 11088];
pub const R600Q_453660_RECORD_COUNTS: [u32; 7] = [2, 1, 2, 1, 1, 12, 33];

/// `sub_453790` seek offset: `record_bytes * record` (32-bit unsigned multiply
/// then passed as the fseek offset).
pub fn r600q_453790_offset(record: u32, record_bytes: u32) -> u64 {
    record as u64 * record_bytes as u64
}

/// `sub_450000` cache slot choice.  Returns `None` when the guard fails;
/// otherwise the existing key index or the first `0xFFFFFFFF` slot.
pub fn r600q_450000_slot(
    a1: u32,
    a2: u32,
    record_first: u32,
    dword_7c4b80: u32,
    dword_67be74: u32,
    keys: &[u32],
) -> Option<usize> {
    if a1 != 1 || dword_7c4b80 != dword_67be74 || dword_7c4b80 != record_first {
        return None;
    }
    if let Some(i) = keys.iter().position(|&k| k == a2) {
        return Some(i);
    }
    keys.iter().position(|&k| k == u32::MAX)
}

/// Pure model of `sub_453660`'s return value.  `slot_handle` is the observed
/// FILE* (`*off_5B076C[a1]`), `opened` the fallback `sub_450220(a1)` result,
/// `seek_ok` the `sub_453790` result and `fwrite_ret` the one-item fwrite
/// return.
pub fn r600q_453660_result(slot_handle: u32, opened: u32, seek_ok: bool, fwrite_ret: u32) -> u32 {
    let handle = if slot_handle != 0 {
        slot_handle
    } else {
        opened
    };
    if handle == 0 {
        return 0;
    }
    if !seek_ok {
        return 0;
    }
    if fwrite_ret != 1 {
        return 0;
    }
    1
}

// ===========================================================================
// sub_56AEF0 — block refcount decrement + free-list coalescing
// ===========================================================================
//
// EAX = payload pointer (`result`), header = payload - 8:
//   refs = *(u32*)(payload - 4) - 1; *(payload - 4) = refs;
//   if (refs != 0) return payload;
//   cur = dword_5C6CF8; prev = NULL;
//   while (cur < header) { prev = cur; cur += 4 * (*(u32*)cur + 2); }
//   next = cur + 4 * (*(u32*)cur + 2);
//   if (next < dword_A11330 && *(u32*)(next + 4) == 0)
//       *(u32*)cur += *(u32*)next + 2;
//   if (prev != NULL && *(u32*)(prev + 4) == 0) {
//       add = *(u32*)cur + 2; *(u32*)prev += add; return add;
//   }
//   return cur;
//
// Dumps: `dword_5C6CF4 = 14336` words; `dword_5C6CF8` and `dword_A11330` bound
// exactly 57344 bytes (end - base == 4*14336).  Walking the headers with the
// stride `4*(size+2)` yields the same three blocks in all seven dumps:
//   word 0     (size 480,  refs 2) -> next word 482
//   word 482   (size 640,  refs 2) -> next word 1124
//   word 1124  (size 13210, refs 0) -> ends at word 14336
// (482+642+13212 = 14336).  That observed tail free block plus the two
// refcounted blocks give the exact coalesce inputs below.

pub const R600Q_56AEF0_5C6CF4: [u32; 7] = [14336; 7];
pub const R600Q_56AEF0_BASE: [u32; 7] = [
    86900896, 43319456, 44040352, 43450528, 43319456, 43319456, 42795168,
];
pub const R600Q_56AEF0_END: [u32; 7] = [
    86958240, 43376800, 44097696, 43507872, 43376800, 43376800, 42852512,
];
/// (relative word offset, header[0] size in words, header[1] refcount).
pub const R600Q_56AEF0_BLOCKS: [[u32; 3]; 3] = [[0, 480, 2], [482, 640, 2], [1124, 13210, 0]];

/// Walk the allocator headers the same way the function's search loop does.
pub fn r600q_56aef0_walk(words: &[u32]) -> Vec<(usize, u32, u32)> {
    let mut out = Vec::new();
    let mut cur = 0usize;
    while cur < words.len() && out.len() < 64 {
        out.push((cur, words[cur], words[cur + 1]));
        cur += words[cur] as usize + 2;
    }
    out
}

/// Build the 14336-word allocator arena from the dump-observed block table.
pub fn r600q_56aef0_dump_words() -> Vec<u32> {
    let mut words = vec![0u32; 14336];
    for block in &R600Q_56AEF0_BLOCKS {
        let (off, size, refs) = (block[0] as usize, block[1], block[2]);
        words[off] = size;
        words[off + 1] = refs;
    }
    words
}

/// Pure model of `sub_56AEF0` over the word-indexed allocator arena.
/// Returns the EAX result of the routine: the unchanged payload on a
/// non-zero refcount, otherwise the block word offset, or `*(u32*)cur + 2`
/// when the previous free block was merged.
pub fn r600q_56aef0_free(words: &mut [u32], payload: usize) -> usize {
    let block = payload - 2;
    let refs = words[block + 1].wrapping_sub(1);
    words[block + 1] = refs;
    if refs != 0 {
        return payload;
    }
    let mut cur = 0usize;
    let mut prev: Option<usize> = None;
    while cur < block {
        prev = Some(cur);
        cur += words[cur] as usize + 2;
    }
    let next = cur + words[cur] as usize + 2;
    if next < words.len() && words[next + 1] == 0 {
        let next_size = words[next];
        words[cur] = words[cur].wrapping_add(next_size + 2);
    }
    if let Some(p) = prev {
        if words[p + 1] == 0 {
            let add = words[cur].wrapping_add(2);
            words[p] = words[p].wrapping_add(add);
            return add as usize;
        }
    }
    cur
}

// ===========================================================================
// sub_576330 — locked stream read + row progress update (129 B, 5 callers, car)
// ===========================================================================
//
// Disassembly 0x00576330..0x005763B1:
//   if (dword_5C79B0 == NULL) dword_5C79B0 = sub_555490(a3);
//   EnterCriticalSection(dword_5C79B0);
//   delta = sub_576250(a1, a2, a3, a4);
//   if (delta != 0) {
//     row = dword_A11EB0[a1];
//     *(u32*)(row + 0x10) -= delta;
//     *(u32*)(row + 0x0C) = (*(u32*)(row + 0x0C) + delta) & 0x1FF;
//     sub_5754D0(a1, 1);
//   }
//   LeaveCriticalSection(dword_5C79B0);
//   return delta;
//
// `sub_576250` first requires `sub_5759B0(a1) == (a1 < 0x10 &&
// dword_A11EB0[a1] != 0)`.  Dumps: dword_5C79B0 = 5C79AC = 0 and all 16
// dword_A11EB0[] pointers are 0 in 7/7 dumps, with 9E6CA8 = 1 and 5C4750
// non-null.  Therefore every a1 in 0..16 resolves to a zero slot and the read
// returns 0 without touching a row.  Unicorn oracle on 7 dumps x a1=0..15
// (112 calls) observes the lock-create/pop path: dword_5C79B0 becomes the old
// dword_5C4750 head and dword_5C4750 becomes *(old+0x18); all 112 calls
// return 0 and leave A11EB0[] untouched (verified observed-state; the
// delta != 0 row-update branch was not reached).

pub const R600Q_576330_5C79B0: [u32; 7] = [0; 7];
pub const R600Q_576330_5C79AC: [u32; 7] = [0; 7];
pub const R600Q_576330_5C79A8: [u32; 7] = [0; 7];
pub const R600Q_576330_9E6CA8: [u32; 7] = [1; 7];
pub const R600Q_576330_5C4750: [u32; 7] = [
    11799776, 2034912, 2034912, 42929376, 2034912, 11013408, 2034912,
];
pub const R600Q_576330_A11EB0: [[u32; 16]; 7] = [[0; 16]; 7];
/// Unicorn oracle on the dumped 0x576330 body for a1=0..15 per dump
/// (112 calls, 16 per dump): every call returned 0 and left A11EB0[] zero.
/// The lock-create branch popped one critical section from the dump's
/// `dword_5C4750` free list: post (5C79B0, 5C4750) per dump.  The second word
/// equals `*(u32*)(pre_5C4750 + 0x18)`.
pub const R600Q_576330_ORACLE_POST: [(u32, u32); 7] = [
    (0x00B4_0CE0, 0x00B4_0CC0),
    (0x001F_0CE0, 0x001F_0CC0),
    (0x001F_0CE0, 0x001F_0CC0),
    (0x028F_0CE0, 0x028F_0CC0),
    (0x001F_0CE0, 0x001F_0CC0),
    (0x00A8_0D20, 0x00A8_0D40),
    (0x001F_0CE0, 0x001F_0CC0),
];
pub const R600Q_576330_ORACLE_CALLS: u32 = 112;

/// `sub_5759B0`: `a1 < 0x10 && dword_A11EB0[a1] != 0`.
pub fn r600q_5759b0(a1: u32, slot: u32) -> bool {
    a1 < 0x10 && slot != 0
}

/// The `delta != 0` row update of `sub_576330`: +0x10 -= delta and
/// +0x0C = (old + delta) & 0x1FF.  `row[3]` is +0x0C, `row[4]` is +0x10.
pub fn r600q_576330_apply(row: &mut [u32; 8], delta: u32) -> u32 {
    if delta == 0 {
        return 0;
    }
    row[4] = row[4].wrapping_sub(delta);
    row[3] = row[3].wrapping_add(delta) & 0x1FF;
    delta
}

// ===========================================================================
// sub_41D960 — circular interval membership over track nodes (117 B, renderer)
// ===========================================================================
//
// EAX = value a1, EDX = start a2, EBX = length a3, global period dword_65A9D0
// is loaded once at entry:
//   v3 = a2 + a3; v4 = v3;
//   if (a3 < 0) { if (v3 < 0) v4 += period; }
//   else if (v3 >= period) v4 -= period;
//   if (v4 >= a2) return a1 >= a2 && a1 <= v4;
//   else return a1 >= a2 || a1 <= v4;
// (signed 32-bit comparisons: jl/jge/jg/jle in the disassembly).
//
// Dumps: dword_65A9D0 = 1087 in six dumps / 0 in dialog, equal to
// `track.node_count` in both pairfinal_state.json and
// gstate_frame1435_state.json.  `dword_661A60 = 8` and the racer pointer table
// at 0x661D58 gives the 8 road_nodes per dump (racer+0xF8), e.g. pairfinal
// [1065,1068,...,1086] and inputlive [1065,1074,1076,1079,1082,1084,0,3].
// The only caller that passes three dump-resolvable arguments is 42A260:
// for a1 = racer_table[0] or [1], start = its road_node (7C4CF0=0 so no -10
// adjustment) and length = 10; the expected 8 results per start are below.

pub const R600Q_41D960_PERIOD: [u32; 7] = [1087, 1087, 1087, 1087, 1087, 0, 1087];
pub const R600Q_41D960_STATE_JSON_TRACK_NODE_COUNT: u32 = 1087;
pub const R600Q_41D960_RACER_COUNTS: [u32; 7] = [8, 8, 8, 8, 8, 0, 8];
/// `*(u32*)(racer_table[i] + 0xF8)` for i = 0..8 per dump (dialog has 0 racers).
pub const R600Q_41D960_RACER_NODES: [[u32; 8]; 7] = [
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
    [1065, 1074, 1076, 1079, 1082, 1084, 0, 3],
    [1065, 1074, 1076, 1080, 1082, 1084, 1, 4],
    [0; 8],
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
];
/// 42A260 results for start = racer0.road_node and length 10.
pub const R600Q_41D960_FROM_RACER0: [[u8; 8]; 7] = [
    [1, 1, 1, 1, 0, 0, 0, 0],
    [1, 1, 1, 1, 0, 0, 0, 0],
    [1, 1, 1, 1, 0, 0, 0, 0],
    [1, 1, 0, 0, 0, 0, 0, 0],
    [1, 1, 0, 0, 0, 0, 0, 0],
    [0; 8],
    [1, 1, 1, 1, 0, 0, 0, 0],
];
/// 42A260 results for start = racer1.road_node and length 10.
pub const R600Q_41D960_FROM_RACER1: [[u8; 8]; 7] = [
    [0, 1, 1, 1, 1, 0, 0, 0],
    [0, 1, 1, 1, 1, 0, 0, 0],
    [0, 1, 1, 1, 1, 0, 0, 0],
    [0, 1, 1, 1, 1, 1, 0, 0],
    [0, 1, 1, 1, 1, 1, 0, 0],
    [0; 8],
    [0, 1, 1, 1, 1, 0, 0, 0],
];

/// Pure model of `sub_41D960`: membership of `a1` in the circular interval
/// `[a2, a2 + a3)` modulo `period`, with the signed comparisons of the asm.
pub fn r600q_41d960(a1: i32, a2: i32, a3: i32, period: i32) -> i32 {
    let v3 = a2.wrapping_add(a3);
    let mut v4 = v3;
    if a3 < 0 {
        if v3 < 0 {
            v4 = v4.wrapping_add(period);
        }
    } else if v3 >= period {
        v4 = v4.wrapping_sub(period);
    }
    if v4 >= a2 {
        if a1 >= a2 && a1 <= v4 {
            1
        } else {
            0
        }
    } else if a1 >= a2 || a1 <= v4 {
        1
    } else {
        0
    }
}

// ===========================================================================
// Tests
// ===========================================================================

/// Round 639: Unicorn oracle executed `0x004E4E70` for all four head
/// addresses in every dump: EAX came back unchanged, no memory changed (28 runs).
pub const R639_Q5_4E4E70_ORACLE_EAX: [u32; 4] = R600Q_4E4E70_HEAD_VAS;
/// Round 639: 14 oracle runs of `0x00550C30` (EAX=0 and 0x9ED650, 7 dumps)
/// leave dword_5C398C=0 and EAX unchanged; the 0x9ED650 area is unchanged.
pub const R639_Q5_550C30_BUSY_AFTER: [u32; 7] = [0; 7];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r600q_code_pins_match_all_seven_dumps() {
        assert_eq!(R600Q_DUMP_NAMES.len(), 7);
        assert_eq!(R600Q_CODE_PINS.len(), 8);
        assert_eq!(r600q_fnv1a64(&[]), 0xCBF2_9CE4_8422_2325);
        assert_eq!(r600q_fnv1a64(b"hello"), 0xA430_D846_80AA_BD0B);
        for p in R600Q_CODE_PINS {
            assert_eq!(p.sha256.len(), 64, "{}", p.name);
            assert!(
                p.sha256
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
                "{} sha256 is lowercase hex",
                p.name
            );
            assert_ne!(p.fnv1a64, 0, "{}", p.name);
            assert_eq!(p.callers.len(), 5, "{} five callers", p.name);
            assert!((100..200).contains(&p.size), "{} size {}", p.name, p.size);
        }
        assert_eq!(R600Q_CODE_PINS[0].name, "sub_4E4E70");
        assert_eq!(R600Q_CODE_PINS[0].ea, 0x004E_4E70);
        assert_eq!(R600Q_CODE_PINS[7].name, "sub_41D960");
        assert_eq!(R600Q_CODE_PINS[7].size, 117);
    }

    #[test]
    fn r600q_4e4e70_dump_heads_are_zero_and_clear_model() {
        assert_eq!(
            R600Q_4E4E70_HEAD_VAS,
            [0x0085_26B0, 0x0085_26B8, 0x0085_2758, 0x0085_35E0]
        );
        assert_eq!(R600Q_4E4E70_HEADS, [[0u32; 4]; 7]);
        for d in 0..7 {
            for &head in &R600Q_4E4E70_HEADS[d] {
                assert_eq!(head, 0, "dump {d}");
                // The early-out returns before touching the lock or any node.
                let plan = r600q_4e4e70_plan(head, 0x1111_2222, &[0x3000, 0x4000, 0]);
                assert_eq!(plan, R600q4e4e70Plan::default());
            }
        }
        // Non-empty path from the disassembly (not observed in the dumps).
        let plan = r600q_4e4e70_plan(0x1000, 0x2000, &[0x3000, 0x4000, 0]);
        assert_eq!(
            plan,
            R600q4e4e70Plan {
                enter_lock: true,
                clear_head: true,
                freed_nodes: 2,
                freed_root: true,
                leave_lock: true,
                recycle_lock: true,
            }
        );
        let no_lock = r600q_4e4e70_plan(0x1000, 0, &[0x3000, 0]);
        assert!(no_lock.enter_lock == false);
        assert!(no_lock.leave_lock == false);
        assert!(no_lock.recycle_lock == false);
        assert_eq!(no_lock.freed_nodes, 1);
        assert!(no_lock.clear_head && no_lock.freed_root);
        let one_node = r600q_4e4e70_plan(0x1000, 0x2000, &[0, 0x3000]);
        assert_eq!(one_node.freed_nodes, 0);
    }

    #[test]
    fn r600q_54a4c8_dump_slot0_reset_and_zero_slots() {
        assert_eq!(R600Q_54A4C8_9EF370, [1u8; 7]);
        assert_eq!(R600Q_54A4C8_NONZERO_SLOT_MASK, [1u32; 7]);
        for d in 0..7 {
            assert_ne!(R600Q_54A4C8_SLOT0[d], 0);
            assert_ne!(R600Q_54A4C8_A11230_0[d], 0);
            let before = R600Q_54A4C8_SLOT0_DWORDS[d];
            assert_eq!(before[2], R600Q_54A4C8_A11230_0_HANDLE[d], "dump {d}");
            assert_eq!(before[2], before[2] & 0xFFFF);
            assert_eq!(before[3], 0, "slot+0x0C lookup index is 0");
            assert_eq!(before[5] & 0xFF, 1, "byte +0x14");
            assert_eq!(before[6] & 0xFF, 0, "byte +0x18");
            assert_eq!(before[7], 0x000E_5622);
            assert_eq!(before[8], 0x000E_5622);
            assert_eq!(before[15], 0xFFFF_FFFF);

            let mut slot = before;
            let out = r600q_54a4c8_run(true, Some(&mut slot));
            assert_eq!(
                out,
                R600q54a4c8Outcome {
                    status: 0,
                    released: true,
                    closed: true
                },
                "dump {d}"
            );
            let mut expected = before;
            expected[2] = 0xFFFF_FFFF; // *(i32*)(slot+8) = -1
            expected[5] &= 0x0000_FF00; // bytes +0x14/+0x16/+0x17 = 0
            expected[7] = 0;
            expected[8] = 0;
            for x in expected.iter_mut().take(15).skip(9) {
                *x = 0;
            }
            assert_eq!(slot, expected, "dump {d} post-state");
            assert_eq!(slot[5], 0x1400, "only byte +0x15 (0x14) survives");
            assert_eq!(slot[15], 0xFFFF_FFFF, "+0x3C is outside the clears");
            assert_eq!(slot[0], before[0]);
            assert_eq!(slot[1], before[1]);
            assert_eq!(slot[4], before[4]);
        }
        // Guards: disabled -> -10; missing slot -> -8 (dump slots 1..31 are 0).
        let mut slot = R600Q_54A4C8_SLOT0_DWORDS[0];
        let untouched = slot;
        assert_eq!(
            r600q_54a4c8_run(false, Some(&mut slot)),
            R600q54a4c8Outcome {
                status: -10,
                released: false,
                closed: false
            }
        );
        assert_eq!(slot, untouched);
        assert_eq!(
            r600q_54a4c8_run(true, None),
            R600q54a4c8Outcome {
                status: -8,
                released: false,
                closed: false
            }
        );
        // Synthetic negative handle / non-zero byte +0x18 skip the two calls.
        let mut quiet = R600Q_54A4C8_SLOT0_DWORDS[0];
        quiet[2] = 0xFFFF_FFFE; // (i32) < 0
        quiet[6] = 1; // byte +0x18 != 0
        let out = r600q_54a4c8_run(true, Some(&mut quiet));
        assert_eq!(out.status, 0);
        assert!(!out.released);
        assert!(!out.closed);
        assert_eq!(quiet[2], 0xFFFF_FFFF);
    }

    #[test]
    fn r600q_550c30_dump_default_object_is_idle_and_release_model() {
        assert_eq!(R600Q_550C30_OBJ_43C, [0u32; 7]);
        assert_eq!(R600Q_550C30_CTX_440, [0u32; 7]);
        assert_eq!(R600Q_550C30_FLAG_444, [0u8; 7]);
        assert_eq!(R600Q_550C30_5C4388, [0u32; 7]);
        assert_eq!(R600Q_550C30_5C437C, [0u32; 7]);
        assert_eq!(R600Q_550C30_5C4380, [0u32; 7]);
        assert_eq!(R600Q_550C30_5C398C, [0u32; 7]);
        assert_eq!(
            R600Q_550C30_CS_FIELDS,
            [0xFFFF_FFFF, 0xFFFF_FFFF, 0, 0, 0, 0x0200_07D0]
        );
        for d in 0..7 {
            assert_ne!(R600Q_550C30_5C3A24[d], 0, "dump {d} lock pointer");
            let plan = r600q_550c30_plan(
                R600Q_550C30_OBJ_43C[d],
                R600Q_550C30_CTX_440[d],
                R600Q_550C30_FLAG_444[d],
            );
            assert_eq!(
                plan,
                R600q550c30Plan {
                    release_object: false,
                    clear_object: false,
                    clear_context: false,
                    clear_flag: false,
                    update_timing: false,
                    leave_lock: false,
                    set_busy_zero: true,
                },
                "dump {d} takes only the busy=0 else path"
            );
        }
        // Synthetic active path: release, clears, timing update, lock leave.
        let plan = r600q_550c30_plan(7, 9, 1);
        assert!(plan.release_object);
        assert!(plan.clear_object && plan.clear_context && plan.clear_flag);
        assert!(plan.update_timing && plan.leave_lock && plan.set_busy_zero);
        let elapsed = r600q_550c30_elapsed(1000, 900);
        assert_eq!(elapsed, 100);
        assert_eq!(r600q_550c30_max_elapsed(elapsed, 3), 100);
        assert_eq!(r600q_550c30_max_elapsed(50, 500), 500);
        assert_eq!(r600q_550c30_elapsed(0, 0), 0);
        assert_eq!(r600q_550c30_elapsed(1, 2), u32::MAX);
    }

    #[test]
    fn r600q_420470_dump_state_plan_and_slot0() {
        assert_eq!(R600Q_420470_DUMP.len(), 7);
        assert_eq!(R600Q_420470_DUMP.map(|d| d.state70), [2, 2, 2, 2, 2, 1, 2]);
        assert_eq!(
            R600Q_420470_DUMP.map(|d| d.queue_return),
            [78, 78, 78, 78, 78, 75, 0]
        );
        for (i, d) in R600Q_420470_DUMP.iter().enumerate() {
            assert_ne!(d.state70, 3, "{}", d.name);
            assert_eq!(d.state5c, 0, "{}", d.name);
            assert_eq!(d.state_5ceb90, 0, "{}", d.name);
            assert_eq!(d.d_7c3cf8, 0, "{}", d.name);
            assert_eq!(d.d_7c3cec, 0, "{}", d.name);
            assert_eq!(d.state_5cea7c, d.slot0, "{} 5CEA7C == 9E6FC4[0]", d.name);
            assert_eq!(d.slot0, R600Q_54A4C8_SLOT0[i], "{} slot0", d.name);
            assert_eq!(
                d.handle, R600Q_54A4C8_SLOT0_DWORDS[i][2],
                "{} handle",
                d.name
            );
            assert_eq!(d.d_5aebf8, 1, "{}", d.name);
            assert_eq!(d.d_7c3c18, 0, "{}", d.name);
            let plan = r600q_420470_plan(d.state70, d.state5c, d.state_5ceb90, d.queue_return);
            assert!(!plan.cd_stop_only, "{}", d.name);
            assert!(!plan.close_cd_421720, "{}", d.name);
            assert!(plan.reset_state70, "{}", d.name);
            assert_eq!(plan.queue_loop_runs, d.queue_return > 0, "{}", d.name);
            assert_eq!(plan.slot_index, 0, "{}", d.name);
            assert!(plan.uses_slot0, "{}", d.name);
            assert!(
                r600q_420470_tail_active(d.d_7c3c18, d.d_5aebf8, d.state_5cea7c),
                "{} tail gate",
                d.name
            );
            // The `sub_54A4C8(eax=0)` call in this branch uses the live slot 0.
            let mut slot = R600Q_54A4C8_SLOT0_DWORDS[i];
            let out = r600q_54a4c8_run(true, Some(&mut slot));
            assert_eq!(out.status, 0, "{}", d.name);
            assert!(out.released && out.closed, "{}", d.name);
        }
        // Synthetic CD-only branch and close-cd flag.
        let cd = r600q_420470_plan(3, 1, 0, 78);
        assert!(cd.cd_stop_only);
        assert!(!cd.reset_state70);
        assert!(!cd.queue_loop_runs);
        let close = r600q_420470_plan(2, 1, 0, 78);
        assert!(close.close_cd_421720);
        assert!(close.reset_state70);
        let no_loop = r600q_420470_plan(2, 0, 0, 0);
        assert!(!no_loop.queue_loop_runs);
        assert!(!r600q_420470_tail_active(1, 1, 0x100));
        assert!(!r600q_420470_tail_active(0, 0, 0x100));
        assert!(!r600q_420470_tail_active(0, 1, 0));
    }

    #[test]
    fn r600q_453660_dump_handles_strides_and_cache_empty() {
        assert_eq!(R600Q_453660_5B0734, [40, 168, 12, 8880, 172, 108, 336]);
        assert_eq!(R600Q_453660_5B0718, [1, 2, 2, 2, 2, 1, 1]);
        assert_eq!(
            R600Q_453660_OFF_5B076C,
            [
                0x0067_9650,
                0x0067_9654,
                0x0067_965C,
                0x0067_9660,
                0x0067_9658,
                0x0067_9664,
                0x0067_9668
            ]
        );
        assert!(R600Q_453660_FILE_HANDLES.iter().all(|&h| h != 0));
        assert_eq!(
            R600Q_453660_FILE_HANDLES,
            [
                0x005C_45BE,
                0x005C_45D8,
                0x005C_45F2,
                0x005C_460C,
                0x005C_4626,
                0x005C_45A4,
                0x005C_458A
            ]
        );
        assert_eq!(R600Q_453660_FILE_FD, [5, 6, 7, 8, 9, 4, 3]);
        assert_eq!(
            R600Q_453660_OFF_5B07A0,
            [
                0x0067_9678,
                0x0067_96A0,
                0x0067_9748,
                0x0067_9754,
                0x0067_BA04,
                0x0067_BAB0,
                0x0067_BB1C
            ]
        );
        assert_eq!(R600Q_453660_RECORD_KEYS, [u32::MAX; 60]);
        assert_eq!(R600Q_453660_RECORD_ROW_SHA256.len(), 64);
        assert_eq!(R600Q_453660_7C4B80, 1);
        assert_eq!(R600Q_453660_67BE74, 1);
        // Car.CDB record is 0xA8 bytes == 43 dwords - 1 key dword.
        assert_eq!(R600Q_453660_5B0734[1] as usize, 43 * 4 - 4);
        // The E:/NFS4 files divide exactly by the observed record sizes.
        for i in 0..7 {
            assert_eq!(
                R600Q_453660_FILE_BYTES[i] % R600Q_453660_5B0734[i],
                0,
                "slot {i}"
            );
            assert_eq!(
                R600Q_453660_FILE_BYTES[i] / R600Q_453660_5B0734[i],
                R600Q_453660_RECORD_COUNTS[i],
                "slot {i}"
            );
        }
        // sub_450000 guard: true for a1=1 & record first dword 1, keys all free.
        for a2 in 0..60u32 {
            assert_eq!(
                r600q_450000_slot(
                    1,
                    a2,
                    1,
                    R600Q_453660_7C4B80,
                    R600Q_453660_67BE74,
                    &R600Q_453660_RECORD_KEYS
                ),
                Some(0),
                "a2 {a2}"
            );
        }
        assert_eq!(
            r600q_450000_slot(0, 0, 1, 1, 1, &R600Q_453660_RECORD_KEYS),
            None
        );
        assert_eq!(
            r600q_450000_slot(1, 0, 0, 1, 1, &R600Q_453660_RECORD_KEYS),
            None
        );
        assert_eq!(
            r600q_450000_slot(1, 0, 1, 2, 1, &R600Q_453660_RECORD_KEYS),
            None
        );
        // Seek offsets for every record size.
        for i in 0..7 {
            assert_eq!(r600q_453790_offset(0, R600Q_453660_5B0734[i]), 0);
            assert_eq!(
                r600q_453790_offset(1, R600Q_453660_5B0734[i]),
                R600Q_453660_5B0734[i] as u64
            );
        }
        assert_eq!(r600q_453790_offset(1, 0xA8), 0xA8);
        assert_eq!(r600q_453790_offset(59, 0xA8), 59 * 0xA8);
        // Every observed live handle reaches the one-item fwrite success.
        for &h in &R600Q_453660_FILE_HANDLES {
            assert_eq!(r600q_453660_result(h, 0, true, 1), 1);
        }
        assert_eq!(r600q_453660_result(0, 0, true, 1), 0);
        assert_eq!(r600q_453660_result(0, 0x1234, true, 1), 1);
        assert_eq!(r600q_453660_result(0x1234, 0, false, 1), 0);
        assert_eq!(r600q_453660_result(0x1234, 0, true, 0), 0);
    }

    #[test]
    fn r600q_56aef0_dump_arena_walk_and_coalesce_model() {
        assert_eq!(R600Q_56AEF0_5C6CF4, [14336u32; 7]);
        assert_eq!(
            R600Q_56AEF0_BLOCKS,
            [[0, 480, 2], [482, 640, 2], [1124, 13210, 0]]
        );
        for d in 0..7 {
            assert_eq!(
                R600Q_56AEF0_END[d] - R600Q_56AEF0_BASE[d],
                4 * R600Q_56AEF0_5C6CF4[d],
                "dump {d}"
            );
            assert_eq!(R600Q_56AEF0_END[d] - R600Q_56AEF0_BASE[d], 57344);
        }
        let mut words = r600q_56aef0_dump_words();
        let walk = r600q_56aef0_walk(&words);
        assert_eq!(walk, vec![(0, 480, 2), (482, 640, 2), (1124, 13210, 0)]);
        assert_eq!(482 + 640 + 2, 1124);
        assert_eq!(1124 + 13210 + 2, 14336);
        assert_eq!(words.len(), 14336);

        // First decrement of block 0: 2 -> 1, returns the unchanged payload.
        assert_eq!(r600q_56aef0_free(&mut words, 2), 2);
        assert_eq!(words[1], 1);
        assert_eq!(words[0], 480);
        // Second decrement: 1 -> 0; next block (refs 2) is busy, prev is null.
        assert_eq!(r600q_56aef0_free(&mut words, 2), 0);
        assert_eq!(words[1], 0);
        assert_eq!(words[0], 480);

        // Fresh dump arena: decrement block 1 twice.  Its next block is the
        // free tail block 2, but block 0 is still busy (refs 2), so only the
        // next-merge happens and the result is cur (= word 482).
        let mut words = r600q_56aef0_dump_words();
        assert_eq!(r600q_56aef0_free(&mut words, 482 + 2), 484);
        assert_eq!(words[483], 1);
        let ret = r600q_56aef0_free(&mut words, 482 + 2);
        assert_eq!(ret, 482);
        assert_eq!(words[482], 640 + 13210 + 2); // 13852
        assert_eq!(words[0], 480, "block 0 was busy and is not merged");
        assert_eq!(words[1], 2);
        assert_eq!(words[1124], 13210, "stale tail header is not cleared");

        // Free block 0 first (2 -> 1 -> 0), then block 1: the second block-1
        // free now merges with the free tail and then into the free prev
        // block 0, returning the added size 13852 + 2 = 13854.
        let mut words = r600q_56aef0_dump_words();
        assert_eq!(r600q_56aef0_free(&mut words, 2), 2);
        assert_eq!(r600q_56aef0_free(&mut words, 2), 0);
        assert_eq!(words[1], 0);
        assert_eq!(r600q_56aef0_free(&mut words, 482 + 2), 484);
        let ret = r600q_56aef0_free(&mut words, 482 + 2);
        assert_eq!(ret, 13854); // *cur(13852) + 2 added into prev
        assert_eq!(words[482], 640 + 13210 + 2); // 13852
        assert_eq!(words[0], 480 + 13852 + 2); // 14334
        assert_eq!(words[1], 0);
        assert_eq!(words[0] + 2, 14336);
        assert_eq!(words[482] + 2, 13854);

        // Freeing block 2's payload wraps its refcount 0 -> 0xFFFF_FFFF, which
        // is non-zero, so the routine returns the payload without coalescing.
        let mut words = r600q_56aef0_dump_words();
        assert_eq!(r600q_56aef0_free(&mut words, 1124 + 2), 1126);
        assert_eq!(words[1125], 0xFFFF_FFFF);
        assert_eq!(words[1124], 13210);
        assert_eq!(r600q_56aef0_walk(&words)[2], (1124, 13210, 0xFFFF_FFFF));
    }

    #[test]
    fn r600q_576330_dump_streams_empty_and_row_arithmetic() {
        assert_eq!(R600Q_576330_5C79B0, [0u32; 7]);
        assert_eq!(R600Q_576330_5C79AC, [0u32; 7]);
        assert_eq!(R600Q_576330_5C79A8, [0u32; 7]);
        assert_eq!(R600Q_576330_9E6CA8, [1u32; 7]);
        assert!(R600Q_576330_5C4750.iter().all(|&p| p != 0));
        assert_eq!(R600Q_576330_A11EB0, [[0u32; 16]; 7]);
        for d in 0..7 {
            assert_ne!(R600Q_576330_5C4750[d], 0, "dump {d}");
            for a1 in 0..16u32 {
                let slot = R600Q_576330_A11EB0[d][a1 as usize];
                assert_eq!(slot, 0, "dump {d} slot {a1}");
                assert!(!r600q_5759b0(a1, slot), "dump {d} a1 {a1}");
            }
            // a1 >= 16 is rejected by the bound even with a synthetic slot.
            assert!(!r600q_5759b0(16, 0x1234));
            assert!(r600q_5759b0(15, 0x1234));
            assert!(!r600q_5759b0(15, 0));
        }
        // Row arithmetic from the disassembly (no live stream in the dumps).
        let mut row = [0u32; 8];
        row[3] = 0x1F0;
        row[4] = 0x100;
        assert_eq!(r600q_576330_apply(&mut row, 0x40), 0x40);
        assert_eq!(row[3], (0x1F0 + 0x40) & 0x1FF);
        assert_eq!(row[3], 0x30);
        assert_eq!(row[4], 0xC0);
        let unchanged = row;
        assert_eq!(r600q_576330_apply(&mut row, 0), 0);
        assert_eq!(row, unchanged);
        let mut row = [0u32; 8];
        row[3] = 500;
        row[4] = 78;
        assert_eq!(r600q_576330_apply(&mut row, 78), 78);
        assert_eq!(row[3], (500 + 78) & 0x1FF);
        assert_eq!(row[4], 0);
    }

    #[test]
    fn r600q_576330_oracle_pops_critical_section_and_returns_zero() {
        assert_eq!(R600Q_576330_ORACLE_CALLS, 112);
        assert_eq!(R600Q_576330_ORACLE_CALLS, 7 * 16);
        for d in 0..7 {
            assert_eq!(R600Q_576330_5C79B0[d], 0);
            assert_eq!(R600Q_576330_5C4750[d], R600Q_576330_ORACLE_POST[d].0);
            assert_ne!(R600Q_576330_ORACLE_POST[d].1, 0);
            assert_ne!(R600Q_576330_ORACLE_POST[d].1, R600Q_576330_ORACLE_POST[d].0);
            assert_eq!(R600Q_576330_A11EB0[d], [0u32; 16]);
        }
        assert_eq!(R600Q_576330_ORACLE_POST[6], (0x001F_0CE0, 0x001F_0CC0));
        assert_eq!(R600Q_576330_ORACLE_POST[5], (0x00A8_0D20, 0x00A8_0D40));
    }

    #[test]
    fn r600q_41d960_dump_period_racer_nodes_and_window_results() {
        assert_eq!(R600Q_41D960_PERIOD, [1087, 1087, 1087, 1087, 1087, 0, 1087]);
        assert_eq!(
            R600Q_41D960_PERIOD[0],
            R600Q_41D960_STATE_JSON_TRACK_NODE_COUNT
        );
        assert_eq!(R600Q_41D960_STATE_JSON_TRACK_NODE_COUNT, 1087);
        assert_eq!(R600Q_41D960_RACER_COUNTS, [8, 8, 8, 8, 8, 0, 8]);
        for d in 0..7 {
            let period = R600Q_41D960_PERIOD[d] as i32;
            let n = R600Q_41D960_RACER_COUNTS[d] as usize;
            if n == 0 {
                continue; // dialog: no racers and period 0
            }
            for ai in 0..2usize {
                let start = R600Q_41D960_RACER_NODES[d][ai] as i32;
                let expected = if ai == 0 {
                    &R600Q_41D960_FROM_RACER0[d]
                } else {
                    &R600Q_41D960_FROM_RACER1[d]
                };
                for i in 0..n {
                    let value = R600Q_41D960_RACER_NODES[d][i] as i32;
                    assert_eq!(
                        r600q_41d960(value, start, 10, period),
                        i32::from(expected[i]),
                        "dump {d} start racer{ai} value {value}"
                    );
                }
            }
        }
        // inputlive has the wrap-around nodes 0 and 3 (racer+0xF8 = 0/3).
        let live = R600Q_41D960_RACER_NODES[3];
        assert_eq!([live[6], live[7]], [0, 3]);
        let wrapped: Vec<i32> = live
            .iter()
            .map(|&v| r600q_41d960(v as i32, 1080, 10, 1087))
            .collect();
        assert_eq!(wrapped, vec![0, 0, 0, 0, 1, 1, 1, 1]);
        let wrapped2: Vec<i32> = live
            .iter()
            .map(|&v| r600q_41d960(v as i32, 1086, 10, 1087))
            .collect();
        assert_eq!(wrapped2, vec![0, 0, 0, 0, 0, 0, 1, 1]);
        // Boundaries: the endpoint a2+a3 is inclusive (jle in the asm).
        assert_eq!(r600q_41d960(1065, 1065, 10, 1087), 1);
        assert_eq!(r600q_41d960(1075, 1065, 10, 1087), 1);
        assert_eq!(r600q_41d960(1076, 1065, 10, 1087), 0);
        assert_eq!(r600q_41d960(1074, 1065, 10, 1087), 1);
        // a3 < 0 with v3 < 0: v4 = a2+a3+period (no second sign test after add).
        assert_eq!(r600q_41d960(5, 10, -20, 100), 0);
        assert_eq!(r600q_41d960(95, 10, -20, 100), 0);
        assert_eq!(r600q_41d960(10, 10, -20, 100), 1);
        assert_eq!(r600q_41d960(90, 10, -20, 100), 1);
        assert_eq!(r600q_41d960(91, 10, -20, 100), 0);
        // a3 < 0 with v3 >= 0: v4 = a2+a3 < a2 -> wrapped membership.
        assert_eq!(r600q_41d960(7, 10, -5, 100), 0);
        assert_eq!(r600q_41d960(3, 10, -5, 100), 1);
        assert_eq!(r600q_41d960(12, 10, -5, 100), 1);
        assert_eq!(r600q_41d960(5, 10, 20, 100), 0);
        assert_eq!(r600q_41d960(10, 10, 20, 100), 1);
        assert_eq!(r600q_41d960(29, 10, 20, 100), 1);
        assert_eq!(r600q_41d960(30, 10, 20, 100), 1);
        assert_eq!(r600q_41d960(31, 10, 20, 100), 0);
    }

    #[test]
    fn r639_q5_4e4e70_dump_code_no_side_effects_all_seven() {
        assert_eq!(R639_Q5_4E4E70_ORACLE_EAX, R600Q_4E4E70_HEAD_VAS);
        for d in 0..7 {
            for i in 0..4 {
                assert_eq!(R600Q_4E4E70_HEADS[d][i], 0);
                assert_eq!(
                    r600q_4e4e70_plan(R600Q_4E4E70_HEADS[d][i], 0x1111_2222, &[0x3000]),
                    R600q4e4e70Plan::default()
                );
            }
        }
    }

    #[test]
    fn r639_q5_550c30_dump_code_only_clears_busy_all_seven() {
        assert_eq!(R639_Q5_550C30_BUSY_AFTER, [0u32; 7]);
        for d in 0..7 {
            let plan = r600q_550c30_plan(
                R600Q_550C30_OBJ_43C[d],
                R600Q_550C30_CTX_440[d],
                R600Q_550C30_FLAG_444[d],
            );
            assert!(plan.set_busy_zero);
            assert!(!plan.release_object && !plan.clear_object && !plan.leave_lock);
            assert_eq!(R600Q_550C30_5C398C[d], 0);
        }
    }
    // ------------------------------------------------- R645 W6 dump-code oracle

    #[test]
    fn r645_w6_420470_dump_code_oracle_teardown_sequence() {
        // R645 W6 oracle: dump 0x420470 in pairfinal memory with the direct
        // callees 420B90/421720/5499C0/54A650/54A790/54A4C8/4205E0/41FD40
        // stubbed and recorded.  54A650 returned its dump queue value then 0,
        // producing the non-CD path order: [421720 if 5CEA5C!=0],
        // 5499C0(EAX=[5CEB90],EDX=1000,EBX=0), [54A650,54A790]*queue_return,
        // 54A650, 54A4C8(EAX=slot), 4205E0, 41FD40, then dword_5CEA70=0.
        // Observed call counts over pairfinal..pause:
        //   54A650 = [79,79,79,79,79,76,1]; 54A790 = [78,78,78,78,78,75,0];
        //   each of 5499C0/54A4C8/4205E0/41FD40 = 1; 421720 = 0; 420B90 = 0.
        // state70 == 3: 420B90 runs iff 7C3CF8 != 7C3CEC, 5CEA70 stays 3 and
        // none of the teardown calls run.  Other synthetic cases:
        // state5C=1 -> 421720 once before 5499C0; slot=0x40 reaches 5499C0
        // and 54A4C8; queue=3 -> 54A790 x3.  All 7 dumps and 6 synthetic
        // cases matched r600q_420470_plan.
        const ORACLE_54A650_CALLS: [usize; 7] = [79, 79, 79, 79, 79, 76, 1];
        const ORACLE_54A790_CALLS: [usize; 7] = [78, 78, 78, 78, 78, 75, 0];
        for (i, d) in R600Q_420470_DUMP.iter().enumerate() {
            let plan = r600q_420470_plan(d.state70, d.state5c, d.state_5ceb90, d.queue_return);
            assert!(!plan.cd_stop_only);
            assert!(!plan.close_cd_421720);
            assert!(plan.reset_state70);
            assert_eq!(plan.queue_loop_runs, d.queue_return > 0);
            assert_eq!(plan.slot_index, d.state_5ceb90);
            assert!(plan.uses_slot0);
            assert_eq!(d.state5c, 0);
            assert_eq!(d.queue_return + 1, ORACLE_54A650_CALLS[i] as i32);
            assert_eq!(d.queue_return, ORACLE_54A790_CALLS[i] as i32);
            assert_eq!(ORACLE_54A650_CALLS[i], ORACLE_54A790_CALLS[i] + 1);
        }
        assert_eq!(
            R600Q_420470_DUMP.map(|d| d.queue_return),
            [78, 78, 78, 78, 78, 75, 0]
        );
        assert!(r600q_420470_plan(3, 1, 0, 78).cd_stop_only);
        assert!(!r600q_420470_plan(3, 1, 0, 78).close_cd_421720);
        assert!(!r600q_420470_plan(3, 1, 0, 78).reset_state70);
        assert!(!r600q_420470_plan(3, 1, 0, 78).queue_loop_runs);
        assert!(r600q_420470_plan(2, 1, 0, 78).close_cd_421720);
        assert!(r600q_420470_plan(2, 0, 0x40, 3).queue_loop_runs);
        assert_eq!(r600q_420470_plan(2, 0, 0x40, 3).slot_index, 0x40);
        assert!(!r600q_420470_plan(2, 0, 0x40, 3).uses_slot0);
        assert!(r600q_420470_cd_compare(0x10, 0));
        assert!(!r600q_420470_cd_compare(0x10, 0x10));
        assert!(r600q_420470_tail_active(0, 1, 0x1111_0000));
    }
}
