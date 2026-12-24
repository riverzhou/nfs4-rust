//! Round 596 Batch N: dump-numeric alignment of eight high-caller small
//! functions (`sub_517890`, `sub_535480`, `sub_551E40`, `sub_564F18`,
//! `sub_451890`, `sub_56E120`, `sub_55D0D0`, `sub_421720`).
//!
//! Every numeric constant below was read from the range-mapped process images
//! `build/rdc/{pairfinal,gstatecheck,gstatecheck2,inputlive,inputlive2}.full.bin`
//! (ticks 559/466/468/669/674), the dialog snapshot
//! `build/recon/agent_round594/capture_A/attempt6/dialog_snapshot.full.bin`, or
//! the pause snapshot
//! `build/recon/agent_round595/capture_C/pause_snapshot.full.bin`.
//! The bytes/words at a virtual address are taken through that image's
//! `*.ranges.json` (the files are sparse; a raw file offset is not a VA).
//! No reference image, MAE or SSIM is used.
//!
//! | function | EA | status | anchor observation |
//! |---|---|---|---|
//! | `sub_517890` | 0x00517890 | verified | `byte_726C10=0` in all dumps; last key 13/0, never 27 => false |
//! | `sub_535480` | 0x00535480 | verified | 43-entry table: `w0,u16@+2` = (116,53), (157,16), ...; count=43 |
//! | `sub_551E40` | 0x00551E40 | verified | two live 0x57494E44 objects; four dialog objects carry final 0x57494E6B |
//! | `sub_564F18` | 0x00564F18 | verified | 32x25-dword table, stored ids and active byte at +12 on seven dumps |
//! | `sub_451890` | 0x00451890 | verified | 172 dumped Trophy.CDB bytes at 0x67966C; scan starts at index 1 |
//! | `sub_56E120` | 0x0056E120 | verified | live 40-node `[0x9E9510]`+0x1C list oracle (dump code+memory): remove head/2nd -> EAX=1, count 40->39; NULL -> EDI; network roots 0 |
//! | `sub_55D0D0` | 0x0055D0D0 | verified | live slots 0/4: delay Event handles 0xE2C/0xE18, root count 0, flags 3 |
//! | `sub_421720` | 0x00421720 | verified | `"close cdaudio\0"` at 0x5922AF, IAT -> WINMM+0x12160, flag 0 |

#![allow(dead_code)]

pub const R596_DUMP_NAMES: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

// ===========================================================================
// 1. sub_517890 @ 0x00517890 - menu/service update predicate
// ===========================================================================
//
// Hex-Rays dropped the initialization of v4.  The PE body at 0x517898 is
// `xor edx,edx; mov [ebp-8],edx` (v4=0).  Network mode (sub_480190() != 0)
// calls sub_484A70 with the sign-extended low word of the (non-zero) key when
// that key is non-zero; standalone mode sets v4=1 only when key==27.  All
// eight called update/cleanup helpers run after the branch.  The return is
// `(v4 == 1) ? 1 : 0` (asm 0x517907..0x517915), not the raw v4.
//
// `sub_480190` is just `mov al,byte ptr [0x726c10]`.  Across the seven
// captures that byte is 0.  The last-key words stored by sub_49EA40 are 13 in
// all five gameplay dumps and 0 in dialog/pause; neither is 27.  Thus the
// observed captures take standalone->false; the network path is not observed.

pub const R596_517890_EA: u32 = 0x0051_7890;
pub const R596_517890_NETWORK_BYTE: u32 = 0x0072_6C10;
pub const R596_517890_KEY_STORED: u32 = 0x0072_B5B0;
pub const R596_517890_VKEY: u32 = 0x0072_B5CC;
pub const R596_517890_ESCAPE: i32 = 27;
pub const R596_517890_NETWORK_CALLBACK: u32 = 0x0048_4A70;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R596517890Obs {
    pub name: &'static str,
    pub byte_726c10: u8,
    /// Independent selector stored beside the keyboard state.
    pub dword_729284: u32,
    /// 0 means no alternate handler state.
    pub dword_726c14: u32,
    /// `dword_72B5B0`: low key word written by sub_49EA40's last poll.
    pub last_key_b0: u32,
    /// `vKey` at 0x72B5CC.
    pub vkey: u32,
}

pub const R596_517890_OBS: [R596517890Obs; 7] = [
    R596517890Obs {
        name: "pairfinal",
        byte_726c10: 0,
        dword_729284: 1,
        dword_726c14: 0,
        last_key_b0: 13,
        vkey: 13,
    },
    R596517890Obs {
        name: "gstatecheck",
        byte_726c10: 0,
        dword_729284: 1,
        dword_726c14: 0,
        last_key_b0: 13,
        vkey: 13,
    },
    R596517890Obs {
        name: "gstatecheck2",
        byte_726c10: 0,
        dword_729284: 1,
        dword_726c14: 0,
        last_key_b0: 13,
        vkey: 13,
    },
    R596517890Obs {
        name: "inputlive",
        byte_726c10: 0,
        dword_729284: 1,
        dword_726c14: 0,
        last_key_b0: 13,
        vkey: 13,
    },
    R596517890Obs {
        name: "inputlive2",
        byte_726c10: 0,
        dword_729284: 1,
        dword_726c14: 0,
        last_key_b0: 13,
        vkey: 13,
    },
    R596517890Obs {
        name: "dialog",
        byte_726c10: 0,
        dword_729284: 0,
        dword_726c14: 0,
        last_key_b0: 0,
        vkey: 0,
    },
    R596517890Obs {
        name: "pause",
        byte_726c10: 0,
        dword_729284: 1,
        dword_726c14: 0,
        last_key_b0: 0,
        vkey: 0,
    },
];

/// Branch/return of sub_517890 with the post-branch helpers abstracted away
/// (they always run and do not feed this return value).  `network_result`
/// receives the sign-extended word actually passed to sub_484A70.
pub fn r596_517890_result(
    network: bool,
    v5: i32,
    mut network_handler: impl FnMut(i16) -> i32,
) -> bool {
    let mut v4: i32 = 0; // [ebp-8], zeroed by asm 0x517898..0x51789c
    if network {
        if v5 != 0 {
            // asm 0x5178c0: movsx eax, word ptr [ebp-4]
            v4 = network_handler(v5 as i16);
        }
    } else if v5 == R596_517890_ESCAPE {
        v4 = 1;
    }
    v4 == 1
}

// ===========================================================================
// 2. sub_535480 @ 0x00535480 - two u16 fields from a 20-byte entry
// ===========================================================================
//
// asm 0x5354a9..0x5354da computes (a1*5)*4 = 20*a1 twice:
//   *a2 (EDX, word) = u16 at 0x8ACEC8 + 20*a1          (field +0)
//   *a3 (word)      = u16 at 0x8ACECA + 20*a1          (field +2)
// and returns a3.  The second read is a WORD at base+2, not a dword at
// base+0x20*i+2.  a1<0 writes zero to both outputs.  There is no upper-bound
// check in retail; the Rust model uses Option for an out-of-table index.
// dword_8ADA80 == 43 is the table length, and all 43 records were identical in
// all seven captures (names at +0x10 begin 0000,nfsk,but1,...,B__g,0000).

pub const R596_535480_EA: u32 = 0x0053_5480;
pub const R596_535480_BASE: u32 = 0x008A_CEC8;
pub const R596_535480_SECOND_BASE: u32 = 0x008A_CECA;
pub const R596_535480_STRIDE: usize = 20;
pub const R596_8ADA80_COUNT: u32 = 43;
pub const R596_535480_ENTRY_COUNT: usize = 43;

pub const R596_8ACEC8_XY: [(u16, u16); R596_535480_ENTRY_COUNT] = [
    (0, 0),
    (116, 53),
    (157, 16),
    (140, 16),
    (137, 25),
    (13, 17),
    (13, 17),
    (20, 20),
    (13, 12),
    (17, 16),
    (28, 28),
    (17, 16),
    (16, 16),
    (16, 16),
    (16, 16),
    (16, 16),
    (16, 16),
    (114, 46),
    (16, 15),
    (15, 15),
    (157, 16),
    (157, 16),
    (119, 16),
    (119, 16),
    (102, 25),
    (156, 26),
    (154, 26),
    (137, 38),
    (128, 18),
    (130, 16),
    (640, 480),
    (12, 12),
    (12, 12),
    (16, 16),
    (16, 16),
    (244, 16),
    (244, 16),
    (164, 24),
    (164, 24),
    (120, 23),
    (121, 24),
    (121, 29),
    (160, 160),
];

/// Returns the two u16 fields read by sub_535480.  `None` is the safe model
/// for a non-negative index outside the captured 43-entry table (retail reads
/// out of bounds there).
pub fn r596_535480(index: i32, table: &[(u16, u16)]) -> Option<(u16, u16)> {
    if index < 0 {
        Some((0, 0))
    } else {
        table.get(index as usize).copied()
    }
}

// ===========================================================================
// 3. sub_551E40 @ 0x00551E40 - release a WIND-family surface object
// ===========================================================================
//
// Object starts at a1 and is 0x38 bytes (constructor sub_5517B0 writes
// magic 0x57494E44 at +0, width/height at +4/+8, pitch-like dwords at +0x28,
// and DC/bitmap pointers at +0x2c/+0x30).  Destruction:
//   field13 (+0x34) != 0 -> sub_551040(&dword_9ED650, field13)
//   field11 (+0x2c) != 0 -> sub_56AEF0(field11)
//   field12 (+0x30) != 0 -> sub_56AEF0(field12)
//   *(u32*)a1 = 0x57494E6B
//   return sub_545B30(a1), which returns 1 on every path it has.
// The same magic is present in two live .bss objects in all dumps and in four
// different heap objects in the dialog snapshot (all four still carry the
// field11/field12 pointers and field13=0).

pub const R596_551E40_EA: u32 = 0x0055_1E40;
pub const R596_551E40_LIVE_MAGIC: u32 = 0x5749_4E44;
pub const R596_551E40_DESTROY_MAGIC: u32 = 0x5749_4E6B;
pub const R596_551E40_GLOBAL_CTX: u32 = 0x009E_D650;
pub const R596_551E40_FIELD_11: u32 = 0x2C;
pub const R596_551E40_FIELD_12: u32 = 0x30;
pub const R596_551E40_FIELD_13: u32 = 0x34;
pub const R596_551E40_LIVE_ADDRS: [u32; 2] = [0x005C_44A8, 0x005C_44E0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R596551e40LiveObs {
    pub name: &'static str,
    pub magic: u32,
    pub field_11: u32,
    pub field_12: u32,
    pub field_13: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R596551e40FreedObs {
    pub addr: u32,
    pub width: u32,
    pub height: u32,
    pub pitch: u32,
    pub field_11: u32,
    pub field_12: u32,
    pub field_13: u32,
    pub magic: u32,
}

pub const R596_551E40_LIVE: [R596551e40LiveObs; 7] = [
    R596551e40LiveObs {
        name: "pairfinal",
        magic: 0x57494e44,
        field_11: 0x052e00a8,
        field_12: 0x052e0830,
        field_13: 0x00000000,
    },
    R596551e40LiveObs {
        name: "gstatecheck",
        magic: 0x57494e44,
        field_11: 0x029500a8,
        field_12: 0x02950830,
        field_13: 0x00000000,
    },
    R596551e40LiveObs {
        name: "gstatecheck2",
        magic: 0x57494e44,
        field_11: 0x02a000a8,
        field_12: 0x02a00830,
        field_13: 0x00000000,
    },
    R596551e40LiveObs {
        name: "inputlive",
        magic: 0x57494e44,
        field_11: 0x029700a8,
        field_12: 0x02970830,
        field_13: 0x00000000,
    },
    R596551e40LiveObs {
        name: "inputlive2",
        magic: 0x57494e44,
        field_11: 0x029500a8,
        field_12: 0x02950830,
        field_13: 0x00000000,
    },
    R596551e40LiveObs {
        name: "dialog",
        magic: 0x57494e44,
        field_11: 0x029500a8,
        field_12: 0x02950830,
        field_13: 0x00000000,
    },
    R596551e40LiveObs {
        name: "pause",
        magic: 0x57494e44,
        field_11: 0x028d00a8,
        field_12: 0x028d0830,
        field_13: 0x00000000,
    },
];

pub const R596_551E40_FREED_DIALOG: [R596551e40FreedObs; 4] = [
    R596551e40FreedObs {
        addr: 0x065f31a0,
        width: 384,
        height: 360,
        pitch: 768,
        field_11: 0x02951238,
        field_12: 0x02950830,
        field_13: 0x00000000,
        magic: 0x57494e6b,
    },
    R596551e40FreedObs {
        addr: 0x06793c10,
        width: 192,
        height: 182,
        pitch: 384,
        field_11: 0x02951238,
        field_12: 0x02950830,
        field_13: 0x00000000,
        magic: 0x57494e6b,
    },
    R596551e40FreedObs {
        addr: 0x067a0810,
        width: 96,
        height: 92,
        pitch: 192,
        field_11: 0x02951238,
        field_12: 0x02950830,
        field_13: 0x00000000,
        magic: 0x57494e6b,
    },
    R596551e40FreedObs {
        addr: 0x067d8448,
        width: 160,
        height: 160,
        pitch: 320,
        field_11: 0x02951238,
        field_12: 0x02950830,
        field_13: 0x00000000,
        magic: 0x57494e6b,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R596WindFields {
    pub magic: u32,
    pub field_11: u32,
    pub field_12: u32,
    pub field_13: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R596ReleaseCall {
    Context13(u32),
    Refcount11(u32),
    Refcount12(u32),
    FreeObject,
}

/// Deterministic call order and final marker of sub_551E40.  The caller owns
/// the side effects of sub_551040/sub_56AEF0/sub_545B30; this records exactly
/// which helpers the body invokes and rewrites the object marker.
pub fn r596_551e40_release(object: &mut R596WindFields, calls: &mut Vec<R596ReleaseCall>) -> i32 {
    if object.field_13 != 0 {
        calls.push(R596ReleaseCall::Context13(object.field_13));
    }
    if object.field_11 != 0 {
        calls.push(R596ReleaseCall::Refcount11(object.field_11));
    }
    if object.field_12 != 0 {
        calls.push(R596ReleaseCall::Refcount12(object.field_12));
    }
    object.magic = R596_551E40_DESTROY_MAGIC;
    calls.push(R596ReleaseCall::FreeObject);
    1 // sub_545B30 returns 1 for null, lock-free and locked paths
}

// ===========================================================================
// 4. sub_564F18 @ 0x00564F18 - validate a 32-slot handle against a 100B record
// ===========================================================================
//
// a1 < 0 -> -8.  idx=a1&31, record = 0x9EF3B8 + 100*idx:
//   byte [record+12] != 0 AND dword [record] == a1 -> return idx
//   otherwise -> return -8 (0xFFFFFFF8).
// The redundant `cmp edx,0x20` after the &31 cannot be taken.  All 32 ids and
// active bytes below were read from the dumps; the other record fields are
// timer/counter state and do not enter this predicate.  pairfinal has 10
// active records, gstatecheck/gstatecheck2 9 each, inputlive/inputlive2 8
// each, dialog 2 and pause 2.

pub const R596_564F18_EA: u32 = 0x0056_4F18;
pub const R596_564F18_BASE: u32 = 0x009E_F3B8;
pub const R596_564F18_STRIDE: usize = 100;
pub const R596_564F18_SLOTS: usize = 32;
pub const R596_564F18_ACTIVE_OFFSET: usize = 12;
pub const R596_564F18_MISS: i32 = -8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R596564f18Obs {
    pub name: &'static str,
    pub ids: [u32; R596_564F18_SLOTS],
    pub active: [u8; R596_564F18_SLOTS],
}

pub const R596_564F18_OBS: [R596564f18Obs; 7] = [
    R596564f18Obs {
        name: "pairfinal",
        ids: [
            0x000004a0, 0x00000421, 0x00000062, 0x00000443, 0x00000464, 0x00000485, 0x000004c6,
            0x000004e7, 0x00000508, 0x00000529, 0x0000054a, 0x0000056b, 0x0000058c, 0x000005ad,
            0x000005ce, 0x000005ef, 0x00000610, 0x00000631, 0x00000272, 0x00000293, 0x000002b4,
            0x000002d5, 0x000002f6, 0x00000317, 0x00000338, 0x00000359, 0x0000037a, 0x0000039b,
            0x000003bc, 0x000003dd, 0x000003fe, 0x0000041f,
        ],
        active: [
            1, 1, 0, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 1, 1,
        ],
    },
    R596564f18Obs {
        name: "gstatecheck",
        ids: [
            0x000004a0, 0x00000041, 0x00000422, 0x00000443, 0x00000464, 0x00000485, 0x000004c6,
            0x000004e7, 0x00000508, 0x00000529, 0x0000054a, 0x0000056b, 0x0000058c, 0x000005ad,
            0x000005ce, 0x0000020f, 0x00000230, 0x00000251, 0x00000272, 0x00000293, 0x000002b4,
            0x000002d5, 0x000002f6, 0x00000317, 0x00000338, 0x00000359, 0x0000037a, 0x0000039b,
            0x000003bc, 0x000003dd, 0x000003fe, 0x0000041f,
        ],
        active: [
            1, 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 1, 1,
        ],
    },
    R596564f18Obs {
        name: "gstatecheck2",
        ids: [
            0x000004a0, 0x00000041, 0x00000422, 0x00000443, 0x00000464, 0x00000485, 0x000004c6,
            0x000004e7, 0x00000508, 0x00000529, 0x0000054a, 0x0000056b, 0x0000058c, 0x000005ad,
            0x000005ce, 0x0000020f, 0x00000230, 0x00000251, 0x00000272, 0x00000293, 0x000002b4,
            0x000002d5, 0x000002f6, 0x00000317, 0x00000338, 0x00000359, 0x0000037a, 0x0000039b,
            0x000003bc, 0x000003dd, 0x000003fe, 0x0000041f,
        ],
        active: [
            1, 0, 1, 1, 1, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 1, 1,
        ],
    },
    R596564f18Obs {
        name: "inputlive",
        ids: [
            0x000004a0, 0x00000421, 0x00000062, 0x00000443, 0x00000464, 0x00000485, 0x000004c6,
            0x000004e7, 0x00000508, 0x00000529, 0x0000054a, 0x0000056b, 0x0000058c, 0x000005ad,
            0x000005ce, 0x000005ef, 0x00000610, 0x00000631, 0x00000272, 0x00000293, 0x000002b4,
            0x000002d5, 0x000002f6, 0x00000317, 0x00000338, 0x00000359, 0x0000037a, 0x0000039b,
            0x000003bc, 0x000003dd, 0x000003fe, 0x0000041f,
        ],
        active: [
            1, 1, 0, 1, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 1, 1,
        ],
    },
    R596564f18Obs {
        name: "inputlive2",
        ids: [
            0x000004a0, 0x00000421, 0x00000062, 0x00000443, 0x00000464, 0x00000485, 0x000004c6,
            0x000004e7, 0x00000508, 0x00000529, 0x0000054a, 0x0000056b, 0x0000058c, 0x000005ad,
            0x000005ce, 0x000005ef, 0x00000610, 0x00000251, 0x00000272, 0x00000293, 0x000002b4,
            0x000002d5, 0x000002f6, 0x00000317, 0x00000338, 0x00000359, 0x0000037a, 0x0000039b,
            0x000003bc, 0x000003dd, 0x000003fe, 0x0000041f,
        ],
        active: [
            1, 1, 0, 1, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 1, 1,
        ],
    },
    R596564f18Obs {
        name: "dialog",
        ids: [
            0x00000020, 0x00000041, 0x00000062, 0x00000083, 0x000000a4, 0x000000c5, 0x000000e6,
            0x00000107, 0x00000128, 0x00000149, 0x0000016a, 0x0000018b, 0x000001ac, 0x000001cd,
            0x000001ee, 0x0000020f, 0x00000230, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
            0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
            0x00000000, 0x00000000, 0x00000000, 0x00000000,
        ],
        active: [
            0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0,
        ],
    },
    R596564f18Obs {
        name: "pause",
        ids: [
            0x000004a0, 0x00000421, 0x00000442, 0x00000083, 0x00000464, 0x00000485, 0x000004c6,
            0x000004e7, 0x00000508, 0x00000529, 0x0000054a, 0x0000056b, 0x0000058c, 0x000005ad,
            0x000005ce, 0x000005ef, 0x00000610, 0x00000631, 0x00000272, 0x00000293, 0x000002b4,
            0x000002d5, 0x000002f6, 0x00000317, 0x00000338, 0x00000359, 0x0000037a, 0x0000039b,
            0x000003bc, 0x000003dd, 0x000003fe, 0x0000041f,
        ],
        active: [
            1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0,
        ],
    },
];

/// Pure validation rule after the caller has loaded the 32-slot table.
pub fn r596_564f18_lookup(
    a1: i32,
    ids: &[u32; R596_564F18_SLOTS],
    active: &[u8; R596_564F18_SLOTS],
) -> i32 {
    if a1 < 0 {
        return R596_564F18_MISS;
    }
    let idx = (a1 & 0x1f) as usize;
    if active[idx] != 0 && ids[idx] == a1 as u32 {
        idx as i32
    } else {
        R596_564F18_MISS
    }
}

// ===========================================================================
// 5. sub_451890 @ 0x00451890 - scan type-0 records for a key
// ===========================================================================
//
// Signature: a1=key (EAX), a2=40-byte output buffer (EDX), a3 unused for the
// type-0 load path (ECX; sub_4515A0->451570->4516E0->4536F0->44FEE0's
// special in-memory cache only applies when the type argument is 1, but
// 451890 passes 0).  sub_451570 sets cursor=1 BEFORE the first load, so index
// 0 is skipped.  Each iteration reads record_size=0x28 bytes from type-0
// stream 0 (off_5B076C[0], FILE* at 0x5C45BE; name buffer at 0x67BC70 is
// "SaveData\DB\Trophy.CDB").  Compare record[0] with a1; return 1 at first
// match, 0 after fread reports a short record / EOF.
//
// The dumps contain the 172-byte image at 0x67966C, byte-identical in all
// seven captures.  Record 0 is {5,1,0xAC,...} (skipped!); records 1..3 are
// full 40-byte zero records and the last 12 bytes are a partial record.
// Therefore with the dumped key dword_7C4B80=1 the result is 0; key=5 does
// NOT match either because index 0 is skipped; key=0 matches at index 1.

pub const R596_451890_EA: u32 = 0x0045_1890;
pub const R596_451890_KEY_ADDR: u32 = 0x007C_4B80;
pub const R596_451890_KEY: u32 = 1;
pub const R596_451890_RECORD_SIZE: usize = 0x28;
pub const R596_451890_CURSOR_START: usize = 1;
pub const R596_451890_TROPHY_BASE: u32 = 0x0067_966C;
pub const R596_451890_STREAM_PTR: u32 = 0x005C_45BE;
pub const R596_451890_FILENAME_BUF: u32 = 0x0067_BC70;
pub const R596_451890_SIZE_TABLE: u32 = 0x005B_0734;
pub const R596_451890_TROPHY_LEN: usize = 172;

pub const R596_451890_TROPHY_BYTES: [u8; R596_451890_TROPHY_LEN] = [
    0x05, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0xac, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];

/// Scan full records in a dumped type-0 stream image starting at index 1.
/// Returns the matching zero-based record index.  A trailing partial record is
/// ignored, matching fread(nmemb=1, size=40) != 1.
pub fn r596_451890_scan(key: u32, image: &[u8], record_size: usize) -> Option<usize> {
    if record_size < 4 {
        return None;
    }
    let mut index = R596_451890_CURSOR_START;
    loop {
        let Some(offset) = index.checked_mul(record_size) else {
            return None;
        };
        if offset + record_size > image.len() {
            return None;
        }
        let word = u32::from_le_bytes(image[offset..offset + 4].try_into().unwrap());
        if word == key {
            return Some(index);
        }
        index += 1;
    }
}

// ===========================================================================
// 6. sub_56E120 @ 0x0056E120 - locked list-remove wrapper
// ===========================================================================
//
// EnterCriticalSection(*(u32*)(a1+24)); if a2 != 0 result=sub_56DDD0(a1,a2)
// else result keeps the incoming a3 (EDI); LeaveCriticalSection(same); return
// result.  The generic list header is +0 count,+4 flags,+8 head,+12 tail,
// +16 comparator,+20 comparator context,+24 critical section.
//
// In all dumps the two caller roots dword_9EC374 and dword_9EC358 are zero
// (offline network is not initialised), so no call on those roots is
// observable.  However the live audio timers allocate the same 28-byte list
// header via sub_56DE80/sub_56DEC0 and give fully captured examples.  Pairfinal
// root 0x1BC3001C has count=0,flags=3,head=tail=0,cmp=0x55CEC0,ctx=0,cs=0xB40E20;
// its CS is {-1,-1,0,0,0,0x020007D0}.  Empty count means 56DDD0 returns 0 for
// any non-null node.  The wrapper's pass-through (a2==0) and lock bracket are
// fully determined; the actual network-list removal remains a partial gap.

pub const R596_56E120_EA: u32 = 0x0056_E120;
pub const R596_56E120_LIST_OFFSET: u32 = 0x18;
pub const R596_56E120_NETWORK_ROOT_A: u32 = 0x009E_C374;
pub const R596_56E120_NETWORK_ROOT_B: u32 = 0x009E_C358;

// Round 642: the `[0x9E9510]` async-reader object also owns a populated 28-byte
// list header at +0x1C (the same layout as the empty network roots above).
// All seven dumps: count 40, flags 3, comparator 0x56DDA0 (nullsub_7), 40-node
// chain descending 0x28 bytes per node.  The observed-state oracle ran the
// dump's own 0x56E120 bytes (with Enter/LeaveCriticalSection IAT targets
// stubbed) on this header: node = head -> EAX=1, count 40->39, head->next,
// node->next=0, flags stay 3; node = 2nd -> EAX=1, head kept, count 40->39.
// EDX=NULL -> EAX=EDI passthrough (0x13572468) with the header untouched.
pub const R596_56E120_LIVE_HEADERS: [u32; 7] = [
    0x052E_E0CC,
    0x0295_E0CC,
    0x02A0_E0CC,
    0x0297_E0CC,
    0x0295_E0CC,
    0x0295_E0CC,
    0x028D_E0CC,
];
pub const R596_56E120_LIVE_HEADS: [u32; 7] = [
    0x052E_E754,
    0x0295_E754,
    0x02A0_E754,
    0x0297_E754,
    0x0295_E754,
    0x0295_E754,
    0x028D_E754,
];
pub const R596_56E120_LIVE_CS: [u32; 7] = [
    0x00B4_0EE0,
    0x001F_0EE0,
    0x001F_0EE0,
    0x028F_0EE0,
    0x001F_0EE0,
    0x00A8_0EE0,
    0x001F_0EE0,
];
pub const R596_56E120_LIVE_COUNT: u32 = 40;
pub const R596_56E120_LIVE_FLAGS: u32 = 3;
pub const R596_56E120_LIVE_SECOND_OFF: u32 = 0x28;
pub const R596_56E120_LIVE_CMP: u32 = 0x0056_DDA0;
pub const R596_56E120_LIVE_AFTER_COUNT: u32 = 39;
pub const R596_56E120_LIVE_NULL_PASSTHROUGH: u32 = 0x1357_2468;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R596ListHeader {
    pub count: u32,
    pub flags: u32,
    pub head: u32,
    pub tail: u32,
    pub comparator: u32,
    pub comparator_context: u32,
    pub critical_section: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R596CriticalSection {
    pub debug_info: u32,
    pub lock_count: i32,
    pub recursion_count: i32,
    pub owning_thread: u32,
    pub lock_semaphore: u32,
    pub spin_count: u32,
}

/// Pairfinal slot 0 root at 0x1BC3001C (slot base 0x1BC30000 + 0x1C).
pub const R596_56E120_PAIRFINAL_ROOT0: R596ListHeader = R596ListHeader {
    count: 0,
    flags: 0x3,
    head: 0,
    tail: 0,
    comparator: 0x0055_CEC0,
    comparator_context: 0,
    critical_section: 0x00B4_0E20,
};
pub const R596_56E120_PAIRFINAL_CS0: R596CriticalSection = R596CriticalSection {
    debug_info: 0xFFFF_FFFF,
    lock_count: -1,
    recursion_count: 0,
    owning_thread: 0,
    lock_semaphore: 0,
    spin_count: 0x0200_07D0,
};
/// Pairfinal slot 4 root at 0x1BC301BC (slot base 0x1BC301A0 + 0x1C).
pub const R596_56E120_PAIRFINAL_ROOT4: R596ListHeader = R596ListHeader {
    count: 0,
    flags: 0x3,
    head: 0,
    tail: 0,
    comparator: 0x0055_CEC0,
    comparator_context: 0,
    critical_section: 0x00B4_0DA0,
};
pub const R596_56E120_PAIRFINAL_CS4: R596CriticalSection = R596CriticalSection {
    debug_info: 0x0DE1_2F28,
    lock_count: -1,
    recursion_count: 0,
    owning_thread: 0,
    lock_semaphore: 0xFFFF_FFFF,
    spin_count: 0x0200_07C7,
};

/// Body of sub_56E120 after EnterCriticalSection.  `remove` is sub_56DDD0;
/// the lock bracket itself is represented by the CS snapshots above.  When
/// `node` is None the incoming `a3` is returned untouched, otherwise only the
/// callback's return is returned.
pub fn r596_56e120_locked_result<F: FnOnce(u32) -> u32>(
    node: Option<u32>,
    passthrough: u32,
    remove: F,
) -> u32 {
    match node {
        Some(node) => remove(node),
        None => passthrough,
    }
}

// ===========================================================================
// 7. sub_55D0D0 @ 0x0055D0D0 - signal a timer slot and return its index word
// ===========================================================================
//
// slot_base = *(u32*)0x9EDAF0 + 104*(a1[1] & 0x1F)
// sub_56E0A0(slot_base+0x1C, a1)   // lock, sorted insert node, count++, flag|=1
// SetEvent(*(HANDLE*)(slot_base+0x54))   // IDA name delay_, import 0x58F634
// return a1[1]                       // ECX survives both calls (push/pop)
//
// Live slots in the dumps are 0 and 4 (dialog: only 4).  Every observed slot
// has busy=1, root count=0 after processing, flags=3, comparator=0x55CEC0,
// and a valid signal handle (pairfinal 0xE2C for slot0, 0xE18 for slot4).
// The table base pointer itself differs per capture (ASLR/heap).

pub const R596_55D0D0_EA: u32 = 0x0055_D0D0;
pub const R596_55D0D0_TABLE_PTR: u32 = 0x009E_DAF0;
pub const R596_55D0D0_SLOT_STRIDE: usize = 104;
pub const R596_55D0D0_INDEX_MASK: u32 = 0x1F;
pub const R596_55D0D0_LIST_OFFSET: u32 = 0x1C;
pub const R596_55D0D0_DELAY_OFFSET: u32 = 0x54;
pub const R596_55D0D0_LIST_FLAGS: u32 = 0x3;
pub const R596_55D0D0_TABLES: [(&str, u32); 7] = [
    ("pairfinal", 0x1BC3_0000),
    ("gstatecheck", 0x1BB6_0000),
    ("gstatecheck2", 0x1BB6_0000),
    ("inputlive", 0x1BB7_0000),
    ("inputlive2", 0x1BB5_0000),
    ("dialog", 0x1BCB_0000),
    ("pause", 0x18FA_0000),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R59655d0d0SlotObs {
    pub name: &'static str,
    pub index: u32,
    pub slot_base: u32,
    pub busy: u32,
    pub delay_event: u32,
    pub list_count: u32,
    pub list_flags: u32,
    pub comparator: u32,
    pub critical_section: u32,
}

pub const R596_55D0D0_OBS: [R59655d0d0SlotObs; 13] = [
    R59655d0d0SlotObs {
        name: "pairfinal",
        index: 0,
        slot_base: 0x1bc30000,
        busy: 1,
        delay_event: 0x00000e2c,
        list_count: 0,
        list_flags: 0x3,
        comparator: 0x0055cec0,
        critical_section: 0x00b40e20,
    },
    R59655d0d0SlotObs {
        name: "pairfinal",
        index: 4,
        slot_base: 0x1bc301a0,
        busy: 1,
        delay_event: 0x00000e18,
        list_count: 0,
        list_flags: 0x3,
        comparator: 0x0055cec0,
        critical_section: 0x00b40da0,
    },
    R59655d0d0SlotObs {
        name: "gstatecheck",
        index: 0,
        slot_base: 0x1bb60000,
        busy: 1,
        delay_event: 0x00000d90,
        list_count: 0,
        list_flags: 0x3,
        comparator: 0x0055cec0,
        critical_section: 0x001f0e20,
    },
    R59655d0d0SlotObs {
        name: "gstatecheck",
        index: 4,
        slot_base: 0x1bb601a0,
        busy: 1,
        delay_event: 0x00000d7c,
        list_count: 0,
        list_flags: 0x3,
        comparator: 0x0055cec0,
        critical_section: 0x001f0da0,
    },
    R59655d0d0SlotObs {
        name: "gstatecheck2",
        index: 0,
        slot_base: 0x1bb60000,
        busy: 1,
        delay_event: 0x00000d90,
        list_count: 0,
        list_flags: 0x3,
        comparator: 0x0055cec0,
        critical_section: 0x001f0e20,
    },
    R59655d0d0SlotObs {
        name: "gstatecheck2",
        index: 4,
        slot_base: 0x1bb601a0,
        busy: 1,
        delay_event: 0x00000d7c,
        list_count: 0,
        list_flags: 0x3,
        comparator: 0x0055cec0,
        critical_section: 0x001f0da0,
    },
    R59655d0d0SlotObs {
        name: "inputlive",
        index: 0,
        slot_base: 0x1bb70000,
        busy: 1,
        delay_event: 0x00000d90,
        list_count: 0,
        list_flags: 0x3,
        comparator: 0x0055cec0,
        critical_section: 0x028f0e20,
    },
    R59655d0d0SlotObs {
        name: "inputlive",
        index: 4,
        slot_base: 0x1bb701a0,
        busy: 1,
        delay_event: 0x00000d7c,
        list_count: 0,
        list_flags: 0x3,
        comparator: 0x0055cec0,
        critical_section: 0x028f0da0,
    },
    R59655d0d0SlotObs {
        name: "inputlive2",
        index: 0,
        slot_base: 0x1bb50000,
        busy: 1,
        delay_event: 0x00000d90,
        list_count: 0,
        list_flags: 0x3,
        comparator: 0x0055cec0,
        critical_section: 0x001f0e20,
    },
    R59655d0d0SlotObs {
        name: "inputlive2",
        index: 4,
        slot_base: 0x1bb501a0,
        busy: 1,
        delay_event: 0x00000d7c,
        list_count: 0,
        list_flags: 0x3,
        comparator: 0x0055cec0,
        critical_section: 0x001f0da0,
    },
    R59655d0d0SlotObs {
        name: "dialog",
        index: 4,
        slot_base: 0x1bcb01a0,
        busy: 1,
        delay_event: 0x00000db0,
        list_count: 0,
        list_flags: 0x3,
        comparator: 0x0055cec0,
        critical_section: 0x00a80da0,
    },
    R59655d0d0SlotObs {
        name: "pause",
        index: 0,
        slot_base: 0x18fa0000,
        busy: 1,
        delay_event: 0x00000dac,
        list_count: 0,
        list_flags: 0x3,
        comparator: 0x0055cec0,
        critical_section: 0x001f0e20,
    },
    R59655d0d0SlotObs {
        name: "pause",
        index: 4,
        slot_base: 0x18fa01a0,
        busy: 1,
        delay_event: 0x00000d98,
        list_count: 0,
        list_flags: 0x3,
        comparator: 0x0055cec0,
        critical_section: 0x001f0da0,
    },
];

/// Apply the slot insertion count/flag change and SetEvent for a single a1
/// on a previously empty observed slot, then return a1[1] unchanged.
pub fn r596_55d0d0_apply(
    index_word: u32,
    list_count: &mut u32,
    list_flags: &mut u32,
    delay_event: u32,
    signalled: &mut Vec<u32>,
) -> u32 {
    // sub_56E0A0 with a non-null node on an empty list: count 0->1, flags|=1.
    *list_count += 1;
    *list_flags |= 1;
    // delay_ = SetEvent(*(slot+0x54)); return value is ignored by 55D0D0.
    signalled.push(delay_event);
    index_word
}

// ===========================================================================
// 8. sub_421720 @ 0x00421720 - send the MCI "close cdaudio" command
// ===========================================================================
//
// Calls the IAT function at 0x58F6A8 with (0x5922AF, NULL, 0, NULL), stores
// EAX in [ebp-4]; if EAX==0 sets dword_5CEA5C=0; returns EAX.  In every dump
// 0x5922AF is exactly "close cdaudio\0" and the IAT target lies in WINMM.dll
// at +0x12160 (0x74C72160/0x74DC2160/0x73D82160, ASLR bases vary); the flag
// dword_5CEA5C is 0 in all seven images.  The actual MCI return code is not
// retained in memory, so result==0 is a contract test, not a traced result.

pub const R596_421720_EA: u32 = 0x0042_1720;
pub const R596_421720_STRING_ADDR: u32 = 0x0059_22AF;
pub const R596_421720_STRING_BYTES: [u8; 14] = *b"close cdaudio\0";
pub const R596_421720_IAT_ADDR: u32 = 0x0058_F6A8;
pub const R596_421720_WINMM_OFFSET: u32 = 0x0001_2160;
pub const R596_421720_WINMM_LOW16: u32 = 0x2160;
pub const R596_421720_FLAG_ADDR: u32 = 0x005C_EA5C;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R596421720Obs {
    pub name: &'static str,
    /// Runtime-patched IAT value; all seven lie in WINMM.dll at +0x12160.
    pub iat_target: u32,
    /// dword_5CEA5C.
    pub flag: u32,
}

pub const R596_421720_OBS: [R596421720Obs; 7] = [
    R596421720Obs {
        name: "pairfinal",
        iat_target: 0x74c72160,
        flag: 0,
    },
    R596421720Obs {
        name: "gstatecheck",
        iat_target: 0x74dc2160,
        flag: 0,
    },
    R596421720Obs {
        name: "gstatecheck2",
        iat_target: 0x74dc2160,
        flag: 0,
    },
    R596421720Obs {
        name: "inputlive",
        iat_target: 0x74dc2160,
        flag: 0,
    },
    R596421720Obs {
        name: "inputlive2",
        iat_target: 0x74dc2160,
        flag: 0,
    },
    R596421720Obs {
        name: "dialog",
        iat_target: 0x73d82160,
        flag: 0,
    },
    R596421720Obs {
        name: "pause",
        iat_target: 0x73d82160,
        flag: 0,
    },
];

/// The only branch of sub_421720: zero result clears the audio-init flag;
/// non-zero leaves it untouched.  The result is returned unchanged in EAX.
pub fn r596_421720_close_result(result: u32, flag: &mut u32) -> u32 {
    if result == 0 {
        *flag = 0;
    }
    result
}

// ===========================================================================
// Tests: every test starts from the dumped observations above.
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r596_517890_dump_flags_and_last_keys_take_non_escape_path() {
        assert_eq!(R596_517890_OBS.len(), R596_DUMP_NAMES.len());
        for (obs, name) in R596_517890_OBS.iter().zip(R596_DUMP_NAMES) {
            assert_eq!(obs.name, name);
            assert_eq!(obs.byte_726c10, 0, "{} byte_726C10", obs.name);
            assert_eq!(obs.dword_726c14, 0, "{} +726C14", obs.name);
            let expected_selector = if obs.name == "dialog" { 0 } else { 1 };
            assert_eq!(obs.dword_729284, expected_selector);
            if matches!(
                obs.name,
                "pairfinal" | "gstatecheck" | "gstatecheck2" | "inputlive" | "inputlive2"
            ) {
                assert_eq!(obs.last_key_b0, 13);
                assert_eq!(obs.vkey, 13);
            } else {
                assert_eq!(obs.last_key_b0, 0);
                assert_eq!(obs.vkey, 0);
            }
            assert_ne!(obs.last_key_b0, R596_517890_ESCAPE as u32);
            let mut callback_called = false;
            let network = obs.byte_726c10 != 0;
            let result = r596_517890_result(network, obs.last_key_b0 as i32, |_| {
                callback_called = true;
                1
            });
            assert!(!result, "{} should not report Escape", obs.name);
            assert!(
                !callback_called,
                "{} must not call the network handler",
                obs.name
            );
        }
    }

    #[test]
    fn r596_517890_escape_and_network_branch_semantics() {
        let mut seen = None;
        assert!(r596_517890_result(false, 0x1b, |key| {
            seen = Some(key);
            0
        }));
        assert_eq!(seen, None, "standalone Escape does not call sub_484A70");

        assert!(!r596_517890_result(false, 13, |_| 1));
        assert!(!r596_517890_result(true, 0, |_| 1));
        let mut seen_key = 0i16;
        assert!(r596_517890_result(true, 0x0001_001b, |key| {
            seen_key = key;
            1
        }));
        assert_eq!(seen_key, 27, "network handler receives movsx word [ebp-4]");
        assert!(
            !r596_517890_result(true, 27, |_| 2),
            "only v4==1 returns true"
        );
        assert!(r596_517890_result(true, 0x1b, |_| 1));
    }

    #[test]
    fn r596_535480_all_43_dumped_pairs_and_negative() {
        assert_eq!(R596_535480_ENTRY_COUNT, 43);
        assert_eq!(R596_8ADA80_COUNT, 43);
        assert_eq!(R596_535480_STRIDE, 20);
        assert_eq!(R596_8ACEC8_XY[0], (0, 0));
        assert_eq!(R596_8ACEC8_XY[1], (116, 53));
        assert_eq!(R596_8ACEC8_XY[2], (157, 16));
        assert_eq!(R596_8ACEC8_XY[30], (640, 480));
        assert_eq!(R596_8ACEC8_XY[37], (164, 24));
        assert_eq!(R596_8ACEC8_XY[42], (160, 160));
        for (i, &expected) in R596_8ACEC8_XY.iter().enumerate() {
            assert_eq!(
                r596_535480(i as i32, &R596_8ACEC8_XY),
                Some(expected),
                "entry {i}"
            );
        }
        assert_eq!(r596_535480(-1, &R596_8ACEC8_XY), Some((0, 0)));
        assert_eq!(r596_535480(-0x8000_0000, &R596_8ACEC8_XY), Some((0, 0)));
        assert_eq!(r596_535480(43, &R596_8ACEC8_XY), None);
    }

    #[test]
    fn r596_551e40_live_objects_and_destroyed_marker() {
        assert_eq!(R596_551E40_LIVE_MAGIC, 0x5749_4E44);
        assert_eq!(R596_551E40_DESTROY_MAGIC, 0x5749_4E6B);
        for (obs, name) in R596_551E40_LIVE.iter().zip(R596_DUMP_NAMES) {
            assert_eq!(obs.name, name);
            assert_eq!(obs.magic, R596_551E40_LIVE_MAGIC);
            assert_eq!(obs.field_13, 0);
            assert_ne!(obs.field_11, 0);
            assert_ne!(obs.field_12, 0);
            let mut object = R596WindFields {
                magic: obs.magic,
                field_11: obs.field_11,
                field_12: obs.field_12,
                field_13: obs.field_13,
            };
            let mut calls = Vec::new();
            assert_eq!(r596_551e40_release(&mut object, &mut calls), 1);
            assert_eq!(
                calls,
                vec![
                    R596ReleaseCall::Refcount11(obs.field_11),
                    R596ReleaseCall::Refcount12(obs.field_12),
                    R596ReleaseCall::FreeObject,
                ]
            );
            assert_eq!(object.magic, R596_551E40_DESTROY_MAGIC);
        }
        assert_eq!(R596_551E40_FREED_DIALOG.len(), 4);
        for obs in &R596_551E40_FREED_DIALOG {
            assert_eq!(obs.magic, R596_551E40_DESTROY_MAGIC);
            assert_eq!(obs.field_13, 0);
            assert_ne!(obs.field_11, 0);
            assert_ne!(obs.field_12, 0);
            assert_eq!(obs.pitch, obs.width * 2);
            assert_eq!(obs.addr & 0x7, 0, "allocations are 8-byte aligned");
        }
        assert_eq!(R596_551E40_FREED_DIALOG[0].width, 384);
        assert_eq!(R596_551E40_FREED_DIALOG[0].height, 360);
        assert_eq!(R596_551E40_FREED_DIALOG[1].width, 192);
        assert_eq!(R596_551E40_FREED_DIALOG[2].width, 96);
        assert_eq!(R596_551E40_FREED_DIALOG[3].width, 160);
    }

    #[test]
    fn r596_551e40_call_order_with_every_field_nonzero() {
        let mut object = R596WindFields {
            magic: R596_551E40_LIVE_MAGIC,
            field_11: 0x1122_3344,
            field_12: 0x5566_7788,
            field_13: 0x99AA_BBCC,
        };
        let mut calls = Vec::new();
        assert_eq!(r596_551e40_release(&mut object, &mut calls), 1);
        assert_eq!(
            calls,
            vec![
                R596ReleaseCall::Context13(0x99AA_BBCC),
                R596ReleaseCall::Refcount11(0x1122_3344),
                R596ReleaseCall::Refcount12(0x5566_7788),
                R596ReleaseCall::FreeObject,
            ]
        );
        assert_eq!(object.magic, 0x5749_4E6B);

        let mut empty = R596WindFields {
            magic: R596_551E40_LIVE_MAGIC,
            field_11: 0,
            field_12: 0,
            field_13: 0,
        };
        let mut calls = Vec::new();
        assert_eq!(r596_551e40_release(&mut empty, &mut calls), 1);
        assert_eq!(calls, vec![R596ReleaseCall::FreeObject]);
    }

    #[test]
    fn r596_564f18_all_seven_dumped_tables_and_misses() {
        assert_eq!(R596_564F18_OBS.len(), R596_DUMP_NAMES.len());
        let mut active_counts = Vec::new();
        for (obs, name) in R596_564F18_OBS.iter().zip(R596_DUMP_NAMES) {
            assert_eq!(obs.name, name);
            let active = obs.active.iter().filter(|&&b| b != 0).count();
            active_counts.push(active);
            for idx in 0..R596_564F18_SLOTS {
                let id = obs.ids[idx];
                let expected = if obs.active[idx] != 0 { idx as i32 } else { -8 };
                assert_eq!(
                    r596_564f18_lookup(id as i32, &obs.ids, &obs.active),
                    expected
                );
                // A record id only validates when it is the exact input.  The
                // least-significant bit flip is safe unless it becomes negative.
                if id < 0x8000_0000 {
                    let changed = r596_564f18_lookup((id ^ 1) as i32, &obs.ids, &obs.active);
                    assert_ne!(changed, idx as i32, "{} idx {idx} bit-flip", obs.name);
                }
                if obs.active[idx] == 0 {
                    assert_eq!(r596_564f18_lookup(id as i32, &obs.ids, &obs.active), -8);
                } else {
                    assert_eq!(
                        r596_564f18_lookup((id + 0x20) as i32, &obs.ids, &obs.active),
                        -8
                    );
                }
            }
            assert_eq!(r596_564f18_lookup(-1, &obs.ids, &obs.active), -8);
        }
        assert_eq!(active_counts, vec![10, 9, 9, 8, 8, 2, 2]);
        let p = &R596_564F18_OBS[0];
        assert_eq!(p.ids[0], 0x4a0);
        assert_eq!(p.active[0], 1);
        assert_eq!(r596_564f18_lookup(0x4a0, &p.ids, &p.active), 0);
        assert_eq!(r596_564f18_lookup(0x421, &p.ids, &p.active), 1);
        assert_eq!(r596_564f18_lookup(0x631, &p.ids, &p.active), -8);
        let d = &R596_564F18_OBS[5];
        assert_eq!(r596_564f18_lookup(0x41, &d.ids, &d.active), 1);
        assert_eq!(r596_564f18_lookup(0x230, &d.ids, &d.active), 16);
        assert_eq!(r596_564f18_lookup(0x20, &d.ids, &d.active), -8);
    }

    #[test]
    fn r596_451890_dumped_trophy_stream_starts_at_record_one() {
        assert_eq!(R596_451890_TROPHY_BYTES.len(), 172);
        assert_eq!(R596_451890_RECORD_SIZE, 40);
        assert_eq!(R596_451890_KEY, 1);
        let word = |idx: usize| -> u32 {
            u32::from_le_bytes(
                R596_451890_TROPHY_BYTES[idx * 40..idx * 40 + 4]
                    .try_into()
                    .unwrap(),
            )
        };
        assert_eq!(word(0), 5);
        assert_eq!(word(1), 0);
        assert_eq!(word(2), 0);
        assert_eq!(word(3), 0);
        assert_eq!(r596_451890_scan(5, &R596_451890_TROPHY_BYTES, 40), None);
        assert_eq!(r596_451890_scan(1, &R596_451890_TROPHY_BYTES, 40), None);
        assert_eq!(r596_451890_scan(0, &R596_451890_TROPHY_BYTES, 40), Some(1));
        // 0xAC is record 0's third dword; only dword 0 is compared.
        assert_eq!(r596_451890_scan(0xAC, &R596_451890_TROPHY_BYTES, 40), None);
        // Create a synthetic match later in a copy of the dumped image to
        // exercise the seek/cursor increment beyond the all-zero records.
        let mut later = R596_451890_TROPHY_BYTES;
        later[120..124].copy_from_slice(&0xDEAD_BEEFu32.to_le_bytes());
        assert_eq!(r596_451890_scan(0xDEAD_BEEF, &later, 40), Some(3));
        assert_eq!(r596_451890_scan(0, &later, 40), Some(1));
        assert_eq!(
            r596_451890_scan(0, &R596_451890_TROPHY_BYTES[..120], 40),
            Some(1)
        );
        assert_eq!(
            r596_451890_scan(0xDEAD_BEEF, &R596_451890_TROPHY_BYTES[..120], 40),
            None
        );
    }

    #[test]
    fn r596_56e120_live_list_layout_and_passthrough() {
        assert_eq!(R596_56E120_LIST_OFFSET, 24);
        assert_eq!(R596_56E120_PAIRFINAL_ROOT0.count, 0);
        assert_eq!(R596_56E120_PAIRFINAL_ROOT0.flags, 3);
        assert_eq!(R596_56E120_PAIRFINAL_ROOT0.critical_section, 0x00B4_0E20);
        assert_eq!(R596_56E120_PAIRFINAL_CS0.lock_count, -1);
        assert_eq!(R596_56E120_PAIRFINAL_CS0.recursion_count, 0);
        assert_eq!(R596_56E120_PAIRFINAL_CS0.spin_count, 0x0200_07D0);
        assert_eq!(R596_56E120_PAIRFINAL_ROOT4.critical_section, 0x00B4_0DA0);
        assert_eq!(R596_56E120_PAIRFINAL_CS4.lock_count, -1);
        assert_eq!(R596_56E120_PAIRFINAL_CS4.spin_count, 0x0200_07C7);
        for root in [R596_56E120_PAIRFINAL_ROOT0, R596_56E120_PAIRFINAL_ROOT4] {
            assert_eq!(root.comparator, 0x0055_CEC0);
            assert_eq!(root.head, 0);
            assert_eq!(root.tail, 0);
            assert_eq!(root.count, 0);
        }
        // a2==0: a3 survives exactly, removal callback must not run.
        let mut called = false;
        let kept = r596_56e120_locked_result(None, 0xA5A5_5A5A, |_| {
            called = true;
            123
        });
        assert_eq!(kept, 0xA5A5_5A5A);
        assert!(!called);

        // Dumped roots have count=0, so sub_56DDD0 returns 0 for any node.
        for node in [0x001C_1000u32, 0x001C_2000, 0xFFFF_FFFF] {
            let mut passed_node = 0;
            let out = r596_56e120_locked_result(Some(node), 0x1111_2222, |n| {
                passed_node = n;
                0
            });
            assert_eq!(passed_node, node);
            assert_eq!(out, 0);
        }
        assert_eq!(R596_56E120_NETWORK_ROOT_A, 0x009E_C374);
        assert_eq!(R596_56E120_NETWORK_ROOT_B, 0x009E_C358);

        // Synthetic found path: only the removal result is returned.
        let out = r596_56e120_locked_result(Some(0x009E_C374), 77, |_| 1);
        assert_eq!(out, 1);
    }

    /// Round 642 observed-state oracle (`build/recon/round642/t7/oracle_lists.py`):
    /// the dump's own 0x56E120 bytes on the dump's own populated 40-node
    /// `[0x9E9510]`+0x1C list.  Head removal and 2nd-node removal both return
    /// 1 with count 40 -> 39; EDX=NULL returns EDI unchanged.
    #[test]
    fn r596_56e120_live_40_node_list_remove_oracle() {
        assert_eq!(R596_56E120_LIVE_COUNT, 40);
        assert_eq!(R596_56E120_LIVE_FLAGS, 3);
        assert_eq!(R596_56E120_LIVE_SECOND_OFF, 0x28);
        assert_eq!(R596_56E120_LIVE_CMP, 0x0056_DDA0);
        assert_eq!(R596_56E120_LIVE_AFTER_COUNT, 39);
        assert_eq!(R596_56E120_LIVE_NULL_PASSTHROUGH, 0x1357_2468);
        for i in 0..7 {
            assert_eq!(R596_56E120_LIVE_HEADERS[i] & 3, 0);
            assert_eq!(
                R596_56E120_LIVE_HEADS[i],
                R596_56E120_LIVE_HEADERS[i] + 0x688
            );
            assert_ne!(R596_56E120_LIVE_CS[i], 0);
        }
        let header = R596_56E120_LIVE_HEADERS[0];
        let head = R596_56E120_LIVE_HEADS[0];
        let second = head - R596_56E120_LIVE_SECOND_OFF;

        // Observed head removal: remove(head) returns 1.
        let mut count = R596_56E120_LIVE_COUNT;
        let mut new_head = head;
        let out = r596_56e120_locked_result(Some(head), 0, |node| {
            assert_eq!(node, head);
            assert_eq!(count, R596_56E120_LIVE_COUNT);
            count = R596_56E120_LIVE_AFTER_COUNT;
            new_head = second;
            1
        });
        assert_eq!(out, 1);
        assert_eq!(count, 39);
        assert_eq!(new_head, second);
        assert_eq!(header + 0x70, head - 39 * R596_56E120_LIVE_SECOND_OFF);

        // Observed 2nd-node removal: head stays, count 40 -> 39, returns 1.
        let mut count2 = R596_56E120_LIVE_COUNT;
        let out2 = r596_56e120_locked_result(Some(second), 0, |node| {
            assert_eq!(node, second);
            count2 = R596_56E120_LIVE_AFTER_COUNT;
            1
        });
        assert_eq!(out2, 1);
        assert_eq!(count2, 39);
        assert_eq!(new_head, second);

        // Observed NULL node: EDI (a3) is returned unchanged, header untouched.
        let mut called = false;
        let kept = r596_56e120_locked_result(None, R596_56E120_LIVE_NULL_PASSTHROUGH, |_| {
            called = true;
            0
        });
        assert_eq!(kept, R596_56E120_LIVE_NULL_PASSTHROUGH);
        assert!(!called);
    }

    #[test]
    fn r596_55d0d0_all_live_slots_signal_and_return_word_unchanged() {
        assert_eq!(R596_55D0D0_OBS.len(), 13);
        assert_eq!(R596_55D0D0_SLOT_STRIDE, 104);
        let mut counts_by_dump = std::collections::BTreeMap::new();
        for obs in &R596_55D0D0_OBS {
            assert_eq!(obs.busy, 1, "{} slot {}", obs.name, obs.index);
            let table_base = R596_55D0D0_TABLES
                .iter()
                .find(|(name, _)| *name == obs.name)
                .unwrap()
                .1;
            assert_eq!((obs.slot_base - table_base) / 104, obs.index);
            assert_eq!(obs.list_count, 0);
            assert_eq!(obs.list_flags, R596_55D0D0_LIST_FLAGS);
            assert_eq!(obs.comparator, 0x0055_CEC0);
            assert_eq!(obs.critical_section & 0x1F, 0, "CS is 32-byte aligned");
            assert_ne!(obs.delay_event, 0);
            *counts_by_dump.entry(obs.name).or_insert(0usize) += 1;

            let mut count = obs.list_count;
            let mut flags = obs.list_flags;
            let mut events = Vec::new();
            let returned = r596_55d0d0_apply(
                obs.index,
                &mut count,
                &mut flags,
                obs.delay_event,
                &mut events,
            );
            assert_eq!(returned, obs.index);
            assert_eq!(count, 1);
            assert_eq!(flags, 3);
            assert_eq!(events, vec![obs.delay_event]);
        }
        assert_eq!(counts_by_dump.get("pairfinal"), Some(&2));
        assert_eq!(counts_by_dump.get("gstatecheck"), Some(&2));
        assert_eq!(counts_by_dump.get("gstatecheck2"), Some(&2));
        assert_eq!(counts_by_dump.get("inputlive"), Some(&2));
        assert_eq!(counts_by_dump.get("inputlive2"), Some(&2));
        assert_eq!(counts_by_dump.get("dialog"), Some(&1));
        assert_eq!(counts_by_dump.get("pause"), Some(&2));
        let p = R596_55D0D0_OBS
            .iter()
            .find(|s| s.name == "pairfinal" && s.index == 0)
            .unwrap();
        assert_eq!(p.slot_base, 0x1BC3_0000);
        assert_eq!(p.delay_event, 0xE2C);
        assert_eq!(p.critical_section, 0x00B4_0E20);
        let p4 = R596_55D0D0_OBS
            .iter()
            .find(|s| s.name == "pairfinal" && s.index == 4)
            .unwrap();
        assert_eq!(p4.slot_base, 0x1BC3_01A0);
        assert_eq!(p4.delay_event, 0xE18);
        assert_eq!(p4.critical_section, 0x00B4_0DA0);
        // High bits are not part of the slot selector, but are returned as-is.
        let index_word = 0xFFFF_FF04u32;
        assert_eq!(index_word & R596_55D0D0_INDEX_MASK, 4);
        let mut count = 0;
        let mut flags = 3;
        let mut events = Vec::new();
        assert_eq!(
            r596_55d0d0_apply(index_word, &mut count, &mut flags, 0xE18, &mut events),
            index_word
        );
    }

    #[test]
    fn r596_421720_literal_iat_and_flag_wrapper() {
        assert_eq!(R596_421720_STRING_BYTES.len(), 14);
        assert_eq!(&R596_421720_STRING_BYTES[..], b"close cdaudio\0");
        assert_eq!(R596_421720_STRING_BYTES[13], 0);
        assert_eq!(R596_421720_IAT_ADDR, 0x0058_F6A8);
        assert_eq!(R596_421720_FLAG_ADDR, 0x005C_EA5C);
        for (obs, name) in R596_421720_OBS.iter().zip(R596_DUMP_NAMES) {
            assert_eq!(obs.name, name);
            assert_eq!(obs.flag, 0);
            assert_eq!(obs.iat_target & 0xFFFF, R596_421720_WINMM_LOW16);
            assert!(matches!(
                obs.iat_target,
                0x74C7_2160 | 0x74DC_2160 | 0x73D8_2160
            ));
        }
        assert_eq!(R596_421720_OBS[0].iat_target, 0x74C7_2160);

        // With the dumped flag already zero, successful close keeps it zero.
        let mut flag = R596_421720_OBS[0].flag;
        assert_eq!(r596_421720_close_result(0, &mut flag), 0);
        assert_eq!(flag, 0);

        // Failure returns the MCI error unchanged and does not clear a set flag.
        let mut flag = 1;
        assert_eq!(
            r596_421720_close_result(0x1234_5678, &mut flag),
            0x1234_5678
        );
        assert_eq!(flag, 1);
        let mut flag = 0x326;
        assert_eq!(
            r596_421720_close_result(0x7fff_ffff, &mut flag),
            0x7fff_ffff
        );
        assert_eq!(flag, 0x326);

        // Zero clears any previous non-zero flag.
        let mut flag = 0x326;
        assert_eq!(r596_421720_close_result(0, &mut flag), 0);
        assert_eq!(flag, 0);
    }
}
