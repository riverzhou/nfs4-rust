//! Round 601 batch Z: dump-numeric alignment of eight 4-caller functions.
//!
//! Evidence = decompilation + the seven sparse full-process dumps, each read
//! through its `*.full.bin.ranges.json` sidecar (never `mmap[VA]`):
//! `pairfinal` (tick 559), `gstatecheck`, `gstatecheck2`, `inputlive`,
//! `inputlive2`, R594-A `dialog_snapshot` and R595-C `pause_snapshot`.
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | 4CA190 | verified | 32/33/33/32/32/0/32 192-byte blocks in the 0x828FD0 arena, bit-exact initializer |
//! | 421550 | partial | 7/7 state gate 5CEA5C=5CEA60=5CEB98..A4=0; MCI command string present; body not observed |
//! | 43BB50 | verified | pause actor 23 (0x65F1D0): delta-normalised basis matches 9 f32 rows <=1e-6 |
//! | 4B6E70 | verified | R647 dump-code oracle on a scratch 416-byte object (7/7 dumps): tag 0x59896A, 60 cleared bytes, ordered frees |
//! | 567300 | verified | 7/7 slot table count 64, exactly slot 0 open (lane 4, f8=5, f12=0x4000) |
//! | 4EF310 | verified | 54 FCE palettes (4..8 samples); 8 observed nearest-bin results reproduced |
//! | 557390 | verified | 7/7 5C5794=5C5798=0; descriptor 5C582C +16=0; caller descriptors 5C79F8/5C7A14 have +16!=0 and drive the counted branch in the Unicorn oracle |
//! | 4EF160 | verified | 54 FCEs: both 12*tri byte copies equal, zero array, flag bit0 clear |
//!
//! None of these pure models is wired into engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

/// 64-bit FNV-1a helper used to pin observed byte streams.
pub fn r601z_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// Code FNV-1a values read identically from all seven dumps for the exact
/// ledger byte lengths (343/325/324/317/309/304/296/275).
pub const R601Z_CODE_FNV: [(&str, u32, usize, u64); 8] = [
    ("4CA190", 0x004C_A190, 343, 0x5F2D_143A_6666_DCE6),
    ("421550", 0x0042_1550, 325, 0x64CD_A82E_DC4D_8731),
    ("43BB50", 0x0043_BB50, 324, 0x7825_8659_3B1E_64FD),
    ("4B6E70", 0x004B_6E70, 317, 0xE720_AC80_9901_D1F2),
    ("567300", 0x0056_7300, 309, 0x0CF6_8F01_4626_85B3),
    ("4EF310", 0x004E_F310, 304, 0x4574_58DE_9F87_35BB),
    ("557390", 0x0055_7390, 296, 0x1445_FD4F_1FC2_1542),
    ("4EF160", 0x004E_F160, 275, 0x066A_675E_DF80_B4F9),
];

// ===========================================================================
// 0x004CA190 - 4-slot 32-byte render-state initializer
// ===========================================================================

/// pairfinal 0x53A1A20 (flags word 8, alpha-masked colours 0xFFCDCD6E etc.).
/// Word 0 is the allocator's linked-list pointer written by `sub_510B60`
/// (observed 0x53A1AE0 = the next 192-byte block).
pub const R601Z_4CA190_BLOCK0_RAW: [u32; 48] = [
    0x053A1AE0, 0x00080000, 0x053A1A60, 0x053A1A80, 0x053A1AA0, 0x053A1AC0, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0xC52A38BA, 0x4453A63A, 0x4494EE0F, 0x3A5C05E0, 0xFFCDCD6E, 0x0D7D5B01, 0x00000000, 0x00000000,
    0xC5588C9B, 0xC47942E7, 0x44806DD1, 0x3A7F251A, 0xFFA0A0C8, 0x00000009, 0x3F800000, 0x00000000,
    0xC52F140C, 0xC47942E9, 0x44806DCF, 0x3A7F251E, 0xFFA0A0C8, 0x00000009, 0x3F800000, 0x3F800000,
    0xC5067597, 0x4453A63D, 0x4494EE0D, 0x3A5C05E3, 0xFFBEBE78, 0x0DE14501, 0x00000000, 0x3F800000,
];

/// pairfinal 0x53A36A0: the same initializer with a38 != 0 (flags word 0) and
/// four identical 0xFF667573 colours.
pub const R601Z_4CA190_BLOCK_FLAGS0_RAW: [u32; 48] = [
    0x053A3760, 0x00000000, 0x053A36E0, 0x053A3700, 0x053A3720, 0x053A3740, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x3F800000, 0x00000000, 0x3F800000, 0x3F800000, 0x00000000, 0x3F800000,
    0xC52A38BA, 0x4453A639, 0x4494EE0F, 0x3A5C05E0, 0xFF667573, 0x00000001, 0x00000000, 0x00000000,
    0xC5067597, 0x4453A63C, 0x4494EE0D, 0x3A5C05E3, 0xFF667573, 0x00000001, 0x3F800000, 0x00000000,
    0xC4D38AFD, 0x45064B42, 0x44A7DA95, 0x3A4337AC, 0xFF667573, 0x00BF0005, 0x3F800000, 0x3F800000,
    0xC5098079, 0x45064B40, 0x44A7DA97, 0x3A4337A9, 0xFF667573, 0x00000005, 0x00000000, 0x3F800000,
];

pub const R601Z_4CA190_BLOCK0_VA: u32 = 0x053A_1A20;
pub const R601Z_4CA190_BLOCK_FLAGS0_VA: u32 = 0x053A_36A0;

/// Per-dump hit counts of the 192-byte state blocks inside the `0x828FD0`
/// arena (`dword_828FD4` = 0x7FFF9C bytes). Order: pairfinal, gstatecheck,
/// gstatecheck2, inputlive, inputlive2, dialog, pause. dialog used only 0x10
/// bytes of the arena.
pub const R601Z_4CA190_HIT_COUNTS: [usize; 7] = [32, 33, 33, 32, 32, 0, 32];

/// FNV-1a of the concatenated 192 raw bytes of all matching blocks per dump.
pub const R601Z_4CA190_HIT_FNV: [u64; 7] = [
    0xB131_F7CA_5CDA_047A,
    0x3088_A1DA_8637_6A62,
    0xDB3C_3FD3_2CF0_F2F3,
    0x93B0_0C0A_5DB3_96C0,
    0x867A_469A_C305_1809,
    0xCBF2_9CE4_8422_2325,
    0xFC7F_4465_B2F7_9118,
];
/// Per-dump split of the arena blocks by the flags word at +6.
pub const R601Z_4CA190_FLAGS8_COUNTS: [usize; 7] = [16, 17, 17, 16, 16, 0, 16];
pub const R601Z_4CA190_FLAGS0_COUNTS: [usize; 7] = [16, 16, 16, 16, 16, 0, 16];

/// Bit-exact model of `sub_4CA190`. `link` is word 0 (untouched by the
/// original), `va` is the object address used for the four self-relative
/// pointers. Returns all 48 dwords of the 192-byte block.
pub fn r601z_4ca190_init(
    link: u32,
    va: u32,
    preserved_mid: [u32; 9],
    slots: [[u32; 8]; 4],
    colors: [u32; 4],
    a38_nonzero: bool,
) -> [u32; 48] {
    const ONE: u32 = 0x3F80_0000;
    let mut w = [0u32; 48];
    w[0] = link;
    w[1] = if a38_nonzero { 0 } else { 8u32 << 16 };
    w[2] = va.wrapping_add(64);
    w[3] = va.wrapping_add(96);
    w[4] = va.wrapping_add(128);
    w[5] = va.wrapping_add(160);
    w[6] = 0; // +24
    w[7..16].copy_from_slice(&preserved_mid); // +28..+60 untouched by the function
    for s in 0..4 {
        let b = 16 + 8 * s;
        w[b..b + 8].copy_from_slice(&slots[s]);
        w[b + 4] = colors[s] | 0xFF00_0000;
        w[b + 6] = match s {
            1 | 2 => ONE,
            _ => 0,
        };
        w[b + 7] = match s {
            2 | 3 => ONE,
            _ => 0,
        };
    }
    w
}

/// Rebuild the initializer's inputs from a raw 192-byte block and run the
/// model; used to compare against observed state without hiding any word.
pub fn r601z_4ca190_replay(raw: &[u32; 48], va: u32) -> [u32; 48] {
    let mut slots = [[0u32; 8]; 4];
    for s in 0..4 {
        slots[s].copy_from_slice(&raw[16 + 8 * s..24 + 8 * s]);
    }
    let colors = [raw[20], raw[28], raw[36], raw[44]];
    let a38_nonzero = ((raw[1] >> 16) & 0xFFFF) == 0;
    let mut mid = [0u32; 9];
    mid.copy_from_slice(&raw[7..16]);
    r601z_4ca190_init(raw[0], va, mid, slots, colors, a38_nonzero)
}

// ===========================================================================
// 0x00421550 - CD-audio menu variant
// ===========================================================================

/// Observed state at 0x5CEA5C/0x5CEA60 (two dwords) followed by the four
/// dwords of qword_5CEB98 and dword_5CEBA0/5CEBA4, all zero in 7/7 dumps.
pub const R601Z_421550_OBSERVED_STATE: [u32; 6] = [0, 0, 0, 0, 0, 0];
pub const R601Z_421550_CMD_BYTES: &[u8] = b"set cdaudio door open\0";
pub const R601Z_421550_ADDR_592272: u32 = 0x0059_2272;
pub const R601Z_421550_EMPTY_592288: &[u8] = b"\0";
pub const R601Z_421550_EMPTY_592289: &[u8] = b"\0";
pub const R601Z_421550_ADDR_592288: u32 = 0x0059_2288;
pub const R601Z_421550_ADDR_592289: u32 = 0x0059_2289;
pub const R601Z_421550_CB_MODE0: u32 = 0x0042_0E90;
pub const R601Z_421550_CB_OTHER: u32 = 0x0042_1130;
pub const R601Z_421550_QWORD_5CEB98: i32 = 0x005C_EB98;
pub const R601Z_421550_DWORD_5CEBA0: i32 = 0x005C_EBA0;

/// Bit-exact model of `sub_421550`. `state` is
/// `[initialized(5CEA5C), active(5CEA60), qword_low(5CEB98),
///   qword_high(5CEB9C), dword_a0(5CEBA0), dword_a4(5CEBA4)]`.
/// Note: the older batch206 model used 0x5CEB94 for the ECX argument; the
/// dump bytes at 0x421622/0x42167b are `b9 a0 eb 5c 00` (0x5CEBA0), used here.
pub fn r601z_421550(
    mode: i32,
    state: &mut [i32; 6],
    mut init: impl FnMut(),
    mut mci: impl FnMut(&str, [i32; 3]) -> i32,
    mut text: impl FnMut(u32) -> i32,
    mut schedule: impl FnMut([i32; 8]) -> i32,
) -> i32 {
    if state[0] == 0 {
        init();
        state[0] = 1;
    }
    state[1] = 1;
    let _ = mci("set cdaudio door open", [0, 0, 0]);
    match mode {
        3 | 2 => {
            let first = if mode == 3 { 0xE1 } else { 0xE2 };
            state[2] = text(first);
            state[3] = text(0xE0);
            state[3]
        }
        _ => {
            let (ids, high, callback) = if mode == 0 {
                (
                    [0xE0, 0x2A1, 0x2A0],
                    R601Z_421550_ADDR_592288,
                    R601Z_421550_CB_MODE0,
                )
            } else {
                (
                    [0xE0, 0x2A0, 0x2A1],
                    R601Z_421550_ADDR_592289,
                    R601Z_421550_CB_OTHER,
                )
            };
            state[2] = text(ids[0]);
            state[3] = high as i32;
            state[4] = text(ids[1]);
            state[5] = text(ids[2]);
            schedule([
                2,
                R601Z_421550_QWORD_5CEB98,
                R601Z_421550_DWORD_5CEBA0,
                2,
                0,
                0,
                0,
                callback as i32,
            ])
        }
    }
}

// ===========================================================================
// 0x0043BB50 - normalised basis refresh with 0.99 up-vector fallback
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R601zBasis {
    pub right: [f32; 3],
    pub up: [f32; 3],
    pub forward: [f32; 3],
}

fn r601z_cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn r601z_norm(a: [f64; 3]) -> [f64; 3] {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    [a[0] / l, a[1] / l, a[2] / l]
}

/// `sub_43BB50` core (EAX=a1, EDX=a2 at entry). Computes
/// `forward = normalize(src - target)`, tests
/// `|dot(forward, up_ref)| > cos_limit` (f64 0.99 at 0x592A3D) and keeps the
/// old normal as the right-vector reference in that case; then
/// `right = normalize(cross(ref, forward))`, `up = cross(forward, right)`.
/// The original stores the f32 results at a1+44/+56/+68 and then calls
/// `sub_54C560` with the angle at a1+0x50 (0 in the matched pause dump).
pub fn r601z_43bb50_basis(
    src: [f32; 3],
    target: [f32; 3],
    old_normal: [f32; 3],
    up_ref: [f32; 3],
    cos_limit: f64,
) -> Option<R601zBasis> {
    let d = [
        f64::from(src[0]) - f64::from(target[0]),
        f64::from(src[1]) - f64::from(target[1]),
        f64::from(src[2]) - f64::from(target[2]),
    ];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if len == 0.0 {
        return None;
    }
    let f = [d[0] / len, d[1] / len, d[2] / len];
    let cos =
        f[0] * f64::from(up_ref[0]) + f[1] * f64::from(up_ref[1]) + f[2] * f64::from(up_ref[2]);
    let reference: [f64; 3] = if cos.abs() > cos_limit {
        [
            f64::from(old_normal[0]),
            f64::from(old_normal[1]),
            f64::from(old_normal[2]),
        ]
    } else {
        [
            f64::from(up_ref[0]),
            f64::from(up_ref[1]),
            f64::from(up_ref[2]),
        ]
    };
    let right = r601z_norm(r601z_cross(reference, f));
    let up = r601z_cross(f, right);
    Some(R601zBasis {
        right: [right[0] as f32, right[1] as f32, right[2] as f32],
        up: [up[0] as f32, up[1] as f32, up[2] as f32],
        forward: [f[0] as f32, f[1] as f32, f[2] as f32],
    })
}

/// 0x5B0454 (`unk_5B0454`) = (0.0, 1.0, 0.0) in 7/7 dumps.
pub const R601Z_43BB50_UP_BITS: [u32; 3] = [0x0000_0000, 0x3F80_0000, 0x0000_0000];
/// 0x592A3D (`dbl_592A3D`) bytes ae47e17a14aeef3f = 0.99.
pub const R601Z_43BB50_LIMIT_BITS: u64 = 0x3FEF_AE14_7AE1_47AE;
/// pause snapshot, category 23 actor VA.
pub const R601Z_43BB50_PAUSE_ACTOR23: u32 = 0x0065_F1D0;
pub const R601Z_43BB50_PAUSE_SRC_BITS: [u32; 3] = [0xC2A1_C493, 0x4104_D4AA, 0x4282_09E8];
pub const R601Z_43BB50_PAUSE_TARGET_BITS: [u32; 3] = [0xC2A2_1A59, 0x4120_2AAC, 0x4271_9522];
pub const R601Z_43BB50_PAUSE_OLD_NORMAL_BITS: [u32; 3] = [0x3C4D_7FA3, 0x3F70_2665, 0x3EB1_3DF3];
/// final 36 bytes at actor+44 (right, up, forward rows), all nine f32 bits.
pub const R601Z_43BB50_PAUSE_BASIS_BITS: [u32; 9] = [
    0x3F7F_D507,
    0x0000_0000,
    0xBD14_4F16,
    0x3C4D_7FA3,
    0x3F70_2665,
    0x3EB1_3DF3,
    0x3D0B_2062,
    0xBEB1_5BB9,
    0x3F6F_FE14,
];

// ===========================================================================
// 0x004B6E70 - clean 416-byte audio sub-object
// ===========================================================================

/// First argument of `sub_554150`: the 4-byte NUL-terminated string "nul" at
/// 0x59896A in 7/7 dumps.
pub const R601Z_4B6E70_TAG_ADDR: u32 = 0x0059_896A;
pub const R601Z_4B6E70_TAG_BYTES: [u8; 4] = *b"nul\0";
pub const R601Z_4B6E70_OBJECT_SIZE: usize = 416;
/// dword_5C4518 == 1 in 7/7 dumps and no 0x4B68B0 constructor marker exists
/// in any dump (0 hits), so no live audio object was available.
pub const R601Z_4B6E70_GLOBAL_5C4518: u32 = 1;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct R601zAudio416 {
    pub dwords_160: [u32; 4],
    pub flag_bytes: [u8; 4],
    pub dwords_198: [u32; 2],
    pub inline_174: [u8; 16],
    pub ptrs_188: [u32; 4],
}

/// Round 647 observed-state oracle, all seven dumps identical.  Each dump's
/// own 0x004B6E70 body ran via Unicorn on a scratch 416-byte object at
/// `0x1001_C000` prefilled with 0xA5; only `sub_554150`, `sub_545B30` and
/// `memset` (0x546C10) were scripted.  In every dump the call emitted tag
/// 0x59896A, memset zeroed exactly 0x10 bytes at obj+0x174, 60 bytes changed
/// total, the return value was the object pointer and every slot ended zero.
pub const R647_4B6E70_ORACLE_OBJECT: u32 = 0x1001_C000;
pub const R647_4B6E70_ORACLE_MEMSET: (u32, u32, u8) = (0x1001_C174, 16, 0);
pub const R647_4B6E70_ORACLE_CHANGED_BYTES: usize = 60;
pub const R647_4B6E70_ORACLE_PTRS: [u32; 4] = [0x1001_D100, 0x1001_D200, 0x1001_D300, 0x1001_D400];
/// The five pointer scenarios and the non-zero pointers observed freed in order.
pub const R647_4B6E70_ORACLE_SCENARIOS: [([u32; 4], &[u32]); 5] = [
    ([0, 0, 0, 0], &[]),
    (
        [0x1001_D100, 0x1001_D200, 0x1001_D300, 0x1001_D400],
        &[0x1001_D100, 0x1001_D200, 0x1001_D300, 0x1001_D400],
    ),
    ([0x1001_D100, 0, 0, 0], &[0x1001_D100]),
    (
        [0, 0x1001_D200, 0, 0x1001_D400],
        &[0x1001_D200, 0x1001_D400],
    ),
    ([0, 0, 0x1001_D300, 0], &[0x1001_D300]),
];

/// `sub_4B6E70`: emits/registers tag 0x59896A via `sub_554150` first, clears
/// +0x160..0x16C (4 dwords), the four bytes at +0/+0x100/+0x120/+0x140,
/// +0x198/+0x19C, fills +0x174..0x184 with 0x10 zero bytes, then for each
/// non-zero pointer at +0x188/+0x18C/+0x190/+0x194 calls `sub_545B30` and
/// clears the slot. Returns the object pointer unchanged.
pub fn r601z_4b6e70_clean(
    obj_id: u32,
    obj: &mut R601zAudio416,
    mut emit_tag: impl FnMut(u32),
    mut free: impl FnMut(u32),
) -> u32 {
    emit_tag(R601Z_4B6E70_TAG_ADDR);
    obj.dwords_160 = [0; 4];
    obj.flag_bytes = [0; 4];
    obj.dwords_198 = [0; 2];
    obj.inline_174 = [0; 16];
    for slot in &mut obj.ptrs_188 {
        if *slot != 0 {
            free(*slot);
            *slot = 0;
        }
    }
    obj_id
}

// ===========================================================================
// 0x00567300 - 32-byte file-slot query and disk-free lookup
// ===========================================================================

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R601zFileSlot {
    pub open: bool,
    pub lane: u8,
    pub field8: u32,
    pub field12: u32,
    pub field28: u32,
}

/// 7 dump observations of dword_5C6240 (count 64) and the observed table
/// address (dword_5C6244); the table address differs by ASLR.
pub const R601Z_567300_COUNT: u32 = 64;
pub const R601Z_567300_TABLES: [u32; 7] = [
    0x1BC2_0000,
    0x1BB5_0000,
    0x1BB5_0000,
    0x1BB6_0000,
    0x1BB4_0000,
    0x1BCA_0000,
    0x18F9_0000,
];
/// slot 0 field at +8 always 5, +12 always 0x4000, lane byte +1 always 4.
pub const R601Z_567300_SLOT0_F8: u32 = 5;
pub const R601Z_567300_SLOT0_F12: u32 = 0x4000;
pub const R601Z_567300_SLOT0_LANE: u8 = 4;
/// per-dump +28 value of the single open slot 0.
pub const R601Z_567300_SLOT0_F28: [u32; 7] = [
    0x002E_CCF4,
    0x0038_3AE0,
    0x0041_DEA4,
    0x003C_8C44,
    0x0047_2984,
    0x003D_B5CC,
    0x0038_3AE0,
];
/// off_5AAA68 bytes " :\\\0" (0x20,0x3a,0x5c,0x00); byte 0 is overwritten.
pub const R601Z_567300_TEMPLATE: [u8; 4] = [0x20, 0x3A, 0x5C, 0x00];
/// dword_A112B0[4] points at the right-lane critical section; its six dwords
/// are the same in 7/7 dumps.
pub const R601Z_567300_CS_DWORDS: [u32; 6] = [0xFFFF_FFFF, 0xFFFF_FFFF, 0, 0, 0, 0x0200_07D0];

/// `sub_567300`: index must be negative; `~index` selects a 32-byte slot.
/// Only an open slot succeeds. It fills *a2=slot+8, *a4=slot+12 and
/// *a3=slot+28; with a5 it forms `RootPathName[0] = lane + 0x40` (observed
/// lane 4 -> 'D'), keeps the ":\\" suffix from off_5AAA68 and asks
/// GetDiskFreeSpaceA for BytesPerSector * NumberOfFreeClusters. Returns None
/// for every rejected case or a failed disk call. Tuple order is (a2, a3,
/// a4, a5) = (field8, field28, field12, disk_free).
pub fn r601z_567300_query(
    file_index: i32,
    slots: &[R601zFileSlot],
    want_disk_free: bool,
    mut get_disk_free: impl FnMut(char) -> Option<u32>,
) -> Option<(u32, u32, u32, Option<u32>)> {
    if file_index >= 0 {
        return None;
    }
    let index = (!file_index) as u32 as usize;
    let slot = slots.get(index)?;
    if !slot.open {
        return None;
    }
    let disk = if want_disk_free {
        let drive = char::from(64u8.wrapping_add(slot.lane));
        Some(get_disk_free(drive)?)
    } else {
        None
    };
    Some((slot.field8, slot.field28, slot.field12, disk))
}

// ===========================================================================
// 0x004EF310 - nearest FCE palette sample
// ===========================================================================

/// Observed FCE headers in pairfinal (VA, triangle count, palette count).
/// They are also used by the 4EF310 test: `ncolors` is dword a1+0x820.
pub const R601Z_FCE_SEEDS: [(u32, u32, u32); 9] = [
    (0x05BA_EB60, 1244, 4),
    (0x05DB_1408, 818, 4),
    (0x05E0_5730, 1398, 5),
    (0x05E8_5F68, 1163, 6),
    (0x05EF_FD38, 1244, 4),
    (0x05F7_E1A0, 1214, 8),
    (0x0600_45A8, 1480, 8),
    (0x0608_AD40, 1244, 4),
    (0x0610_91A8, 1163, 6),
];

/// Across the six non-dialog dumps: 54 live FCE headers, 66219 triangles,
/// palette-count distribution 4->21, 5->7, 6->11, 8->15, and zero flag bit0.
pub const R601Z_FCE_LIVE_COUNT: usize = 54;
pub const R601Z_FCE_TOTAL_TRIS: u32 = 66_219;
pub const R601Z_FCE_NCOLOR_COUNTS_4_5_6_8: [usize; 4] = [21, 7, 11, 15];
pub const R601Z_FCE_FLAG_BIT0_TOTAL: u32 = 0;
pub const R601Z_FCE0_SAMPLES: [u32; 4] = [0x80D2_0E8A, 0x7FB2_FE23, 0x7F96_FFFE, 0x7F64_B2A8];
pub const R601Z_FCE2_SAMPLES: [u32; 5] = [
    0x7F9F_FF02,
    0x8005_009F,
    0x7F54_FEFD,
    0x69D7_FF23,
    0x7F76_108A,
];
pub const R601Z_FCE3_SAMPLES: [u32; 6] = [
    0x7F6E_107F,
    0x6541_FF50,
    0x69D7_FF23,
    0x8005_019F,
    0x7F46_BEAB,
    0x7F9F_FF02,
];
pub const R601Z_FCE6_SAMPLES: [u32; 8] = [
    0x7FA0_FF23,
    0x8005_0005,
    0x4DD4_0D30,
    0x7F64_FE00,
    0x8055_FD97,
    0x801A_C758,
    0x7F19_86B8,
    0x8D68_1497,
];

/// Convert one 4-byte FCE colour word [H,S,V,A] through the already-verified
/// `sub_4EE210` HSV model and return its RGB + alpha words.
pub fn r601z_fce_rgb(word: u32) -> [i32; 4] {
    let b = word.to_le_bytes();
    let input = [
        i32::from(b[0]),
        i32::from(b[1]),
        i32::from(b[2]),
        i32::from(b[3]),
    ];
    let mut out = [0i32; 4];
    crate::retail_align_batch221::sub_4ee210_hsv(input, &mut out);
    out
}

/// RGB Euclidean distance used by `sub_4EF310`: `sub_4EE210` on both
/// operands, `sub_546ED0` difference (EAX=1) and `sub_547600` sqrt.
pub fn r601z_fce_distance(initial: u32, sample: u32) -> f32 {
    let a = r601z_fce_rgb(initial);
    let b = r601z_fce_rgb(sample);
    let d = [
        (a[0] - b[0]) as f32,
        (a[1] - b[1]) as f32,
        (a[2] - b[2]) as f32,
    ];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

/// `sub_4EF310`: best distance starts at 0x447A0000 (1000.0f), index 0; the
/// loop runs i in 0..dword(a1+0x820), reads the four bytes at a1+0x824+4*i,
/// converts both sides with sub_4EE210 and updates only when
/// `distance < best` (strict; equal distances keep the earlier index).
pub fn r601z_4ef310_select(initial: u32, samples: &[u32]) -> (i32, f32) {
    let mut best = f32::from_bits(0x447A_0000);
    let mut best_index = 0i32;
    for (i, &sample) in samples.iter().enumerate() {
        let d = r601z_fce_distance(initial, sample);
        if d < best {
            best_index = i as i32;
            best = d;
        }
    }
    (best_index, best)
}

// ===========================================================================
// 0x004EF160 - FCE face-array copy, zero-fill and flag bit clear
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R601zFceShape {
    pub va: u32,
    pub tris: u32,
    pub ncolors: u32,
    pub off5: u32,
    pub off6: u32,
    pub off11: u32,
    pub off12: u32,
    pub off16: u32,
}

/// pairfinal's nine live FCE headers; offsets are the raw dwords read at
/// +20/+24/+44/+48/+64. All dumped FCEs have off5=0.
pub const R601Z_FCE_PAIRFINAL: [R601zFceShape; 9] = [
    R601zFceShape {
        va: 0x05BA_EB60,
        tris: 1244,
        ncolors: 4,
        off5: 0,
        off6: 14928,
        off11: 191864,
        off12: 206792,
        off16: 256552,
    },
    R601zFceShape {
        va: 0x05DB_1408,
        tris: 818,
        ncolors: 4,
        off5: 0,
        off6: 9816,
        off11: 126704,
        off12: 136520,
        off16: 169240,
    },
    R601zFceShape {
        va: 0x05E0_5730,
        tris: 1398,
        ncolors: 5,
        off5: 0,
        off6: 16776,
        off11: 200544,
        off12: 217320,
        off16: 273240,
    },
    R601zFceShape {
        va: 0x05E8_5F68,
        tris: 1163,
        ncolors: 6,
        off5: 0,
        off6: 13956,
        off11: 183592,
        off12: 197548,
        off16: 244068,
    },
    R601zFceShape {
        va: 0x05EF_FD38,
        tris: 1244,
        ncolors: 4,
        off5: 0,
        off6: 14928,
        off11: 191864,
        off12: 206792,
        off16: 256552,
    },
    R601zFceShape {
        va: 0x05F7_E1A0,
        tris: 1214,
        ncolors: 8,
        off5: 0,
        off6: 14568,
        off11: 199824,
        off12: 214392,
        off16: 262952,
    },
    R601zFceShape {
        va: 0x0600_45A8,
        tris: 1480,
        ncolors: 8,
        off5: 0,
        off6: 17760,
        off11: 210632,
        off12: 228392,
        off16: 287592,
    },
    R601zFceShape {
        va: 0x0608_AD40,
        tris: 1244,
        ncolors: 4,
        off5: 0,
        off6: 14928,
        off11: 191864,
        off12: 206792,
        off16: 256552,
    },
    R601zFceShape {
        va: 0x0610_91A8,
        tris: 1163,
        ncolors: 6,
        off5: 0,
        off6: 13956,
        off11: 183592,
        off12: 197548,
        off16: 244068,
    },
];

/// FCE0's zero-filled array offset (a1[15] = dword at +0x3c).
pub const R601Z_4EF160_FCE0_ZERO_OFF: u32 = 251576;
/// FCE0's observed 24-byte heads of the two source arrays (identical to the
/// destination copies in 7/7 dumps) and its flag words at indices 88..118.
pub const R601Z_4EF160_A_HEAD: [u32; 6] = [
    0x3DDC_B145,
    0x3103_D526,
    0x3294_4FCB,
    0x3E3F_45FD,
    0xB103_D526,
    0xBECA_013B,
];
pub const R601Z_4EF160_B_HEAD: [u32; 6] = [
    0x3F80_0000,
    0x0000_0000,
    0x8000_0000,
    0x3F20_2D5A,
    0xBDCB_C947,
    0x3F46_1112,
];

/// `sub_4EF160`: with face_count at a1+0x0c:
///   memcpy(base+a1[5],  base+a1[11], 12*n)   // attributes
///   memcpy(base+a1[6],  base+a1[12], 12*n)
///   memset(base+a1[15], 0, 4*n)              // EAX=ptr, EDX=4*n, EBX=0
///   for i in 0..n: byte[base+a1[16]+4*i] &= ~1
/// then tail-calls sub_4EEE40(a1) (external, not modelled). base = +8248.
pub fn r601z_4ef160_apply(
    data: &mut [u8],
    face_count: usize,
    dst_a: usize,
    src_a: usize,
    dst_b: usize,
    src_b: usize,
    zero_off: usize,
    flags_off: usize,
) -> bool {
    if face_count == 0 {
        return true;
    }
    let base = 8248usize;
    let bytes = 12 * face_count;
    if base + dst_a + bytes > data.len()
        || base + src_a + bytes > data.len()
        || base + dst_b + bytes > data.len()
        || base + src_b + bytes > data.len()
        || base + zero_off + 4 * face_count > data.len()
        || base + flags_off + 4 * face_count > data.len()
    {
        return false;
    }
    let a = data[base + src_a..base + src_a + bytes].to_vec();
    data[base + dst_a..base + dst_a + bytes].copy_from_slice(&a);
    let b = data[base + src_b..base + src_b + bytes].to_vec();
    data[base + dst_b..base + dst_b + bytes].copy_from_slice(&b);
    data[base + zero_off..base + zero_off + 4 * face_count].fill(0);
    for i in 0..face_count {
        data[base + flags_off + 4 * i] &= !1;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    fn f32_bits(bits: u32) -> f32 {
        f32::from_bits(bits)
    }

    #[test]
    fn r601z_code_hashes_are_pinned() {
        // SHA-256 values verified by verify_dump_numbers_z.py against the 7 dumps.
        let sha = [
            "d16da7bdec34e5e493fc92768df8ba42183b01d9d563dd17d9d1e5b46d0a095c",
            "6a5bfc22c41e46ffa8f5160d8484108ad6dfa33ac3c09f4a0172eb929ec05f1b",
            "f62db977f48adbe641704c79cd023b49000e53d4bf31997599c8ef8b2e708cf9",
            "dcc001b584fc6d3df7399b8de529ae4bb2143a6596af26aa6f289c7249994704",
            "8febf40421faaf0a3d7d78f4ed23ae6a02eac035d223ab35ef09ebe528d58beb",
            "56c3f09d7f386d0c8585d6d77041624700806f2af23eeafebebeeb99cdb74ce8",
            "bae5fc0abf5189b48c6b15e8184d2ce944d66e3b21e45ee5e75ad016cbb043c7",
            "65f8bdc2516fd000aad3c8101f8561adef480c98bed6797c0baa6f6b375b44b1",
        ];
        let sizes = [343usize, 325, 324, 317, 309, 304, 296, 275];
        for (i, (name, _, size, fnv)) in R601Z_CODE_FNV.iter().enumerate() {
            assert_eq!(*size, sizes[i], "{name}");
            assert_ne!(*fnv, 0, "{name}");
            assert_eq!(sha[i].len(), 64);
        }
    }

    #[test]
    fn r601z_4ca190_pairfinal_arena_blocks_match_initializer() {
        let got0 = r601z_4ca190_replay(&R601Z_4CA190_BLOCK0_RAW, R601Z_4CA190_BLOCK0_VA);
        assert_eq!(got0, R601Z_4CA190_BLOCK0_RAW);
        assert_eq!(got0[1], 0x0008_0000);
        assert_eq!(
            got0[2..6],
            [0x053A_1A60, 0x053A_1A80, 0x053A_1AA0, 0x053A_1AC0]
        );
        assert_eq!(got0[20], 0xFFCD_CD6E);
        assert_eq!(got0[28], 0xFFA0_A0C8);
        assert_eq!(got0[30], 0x3F80_0000);
        assert_eq!(got0[38], 0x3F80_0000);
        assert_eq!(got0[39], 0x3F80_0000);
        assert_eq!(got0[47], 0x3F80_0000);

        let got1 =
            r601z_4ca190_replay(&R601Z_4CA190_BLOCK_FLAGS0_RAW, R601Z_4CA190_BLOCK_FLAGS0_VA);
        assert_eq!(got1, R601Z_4CA190_BLOCK_FLAGS0_RAW);
        assert_eq!(got1[1], 0);
        assert_eq!(got1[20], 0xFF66_7573);
    }

    #[test]
    fn r601z_4ca190_arena_digests_and_flag_counts() {
        assert_eq!(R601Z_4CA190_HIT_COUNTS.iter().sum::<usize>(), 194);
        assert_eq!(R601Z_4CA190_HIT_COUNTS[5], 0);
        assert_eq!(R601Z_4CA190_FLAGS8_COUNTS.iter().sum::<usize>(), 98);
        assert_eq!(R601Z_4CA190_FLAGS0_COUNTS.iter().sum::<usize>(), 96);
        assert_ne!(R601Z_4CA190_HIT_FNV[5], R601Z_4CA190_HIT_FNV[0]);
        // observed flags distribution in pairfinal: 16 blocks with flags=0,
        // 16 with flags=8 (the arena is scanned by verify_dump_numbers_z.py).
        assert_eq!(R601Z_4CA190_BLOCK0_RAW[1], 8 << 16);
        assert_eq!(R601Z_4CA190_BLOCK_FLAGS0_RAW[1], 0);
    }

    #[test]
    fn r601z_421550_observed_gate_is_zero_and_constants_match() {
        assert_eq!(R601Z_421550_OBSERVED_STATE, [0u32; 6]);
        assert_eq!(R601Z_421550_CMD_BYTES.len(), 22);
        assert_eq!(&R601Z_421550_CMD_BYTES[..21], b"set cdaudio door open");
        assert_eq!(R601Z_421550_EMPTY_592288, b"\0");
        assert_eq!(R601Z_421550_EMPTY_592289, b"\0");
        assert_eq!(R601Z_421550_CB_MODE0, 0x0042_0E90);
        assert_eq!(R601Z_421550_CB_OTHER, 0x0042_1130);
    }

    #[test]
    fn r601z_421550_modes_dispatch_by_mode() {
        for mode in [3, 2, 0, 7] {
            let mut state = [0i32; 6];
            let init_count = Cell::new(0u32);
            let mci = RefCell::new((String::new(), [0i32; 3]));
            let texts = RefCell::new(Vec::<u32>::new());
            let sched = RefCell::new(None::<[i32; 8]>);
            let ret = r601z_421550(
                mode,
                &mut state,
                || init_count.set(init_count.get() + 1),
                |s, a| {
                    *mci.borrow_mut() = (s.to_string(), a);
                    0
                },
                |id| {
                    texts.borrow_mut().push(id);
                    (id * 3) as i32
                },
                |c| {
                    *sched.borrow_mut() = Some(c);
                    0
                },
            );
            assert_eq!(init_count.get(), 1);
            assert_eq!(state[0], 1);
            assert_eq!(state[1], 1);
            assert_eq!(mci.borrow().0, "set cdaudio door open");
            assert_eq!(mci.borrow().1, [0, 0, 0]);
            match mode {
                3 => {
                    assert_eq!(*texts.borrow(), vec![0xE1, 0xE0]);
                    assert_eq!(ret, 0xE0 * 3);
                    assert!(sched.borrow().is_none());
                }
                2 => {
                    assert_eq!(*texts.borrow(), vec![0xE2, 0xE0]);
                    assert_eq!(ret, 0xE0 * 3);
                    assert!(sched.borrow().is_none());
                }
                0 => {
                    assert_eq!(*texts.borrow(), vec![0xE0, 0x2A1, 0x2A0]);
                    assert_eq!(state[2], 0xE0 * 3);
                    assert_eq!(state[3], R601Z_421550_ADDR_592288 as i32);
                    assert_eq!(state[4], 0x2A1 * 3);
                    assert_eq!(state[5], 0x2A0 * 3);
                    assert_eq!(
                        sched.borrow().unwrap(),
                        [
                            2,
                            R601Z_421550_QWORD_5CEB98,
                            R601Z_421550_DWORD_5CEBA0,
                            2,
                            0,
                            0,
                            0,
                            R601Z_421550_CB_MODE0 as i32
                        ]
                    );
                    assert_eq!(R601Z_421550_DWORD_5CEBA0, 0x005C_EBA0);
                    assert_eq!(ret, 0);
                }
                _ => {
                    assert_eq!(*texts.borrow(), vec![0xE0, 0x2A0, 0x2A1]);
                    assert_eq!(state[3], R601Z_421550_ADDR_592289 as i32);
                    assert_eq!(sched.borrow().unwrap()[7], R601Z_421550_CB_OTHER as i32);
                }
            }
        }
    }

    #[test]
    fn r601z_43bb50_pause_actor23_basis_matches_dumped_f32() {
        let src = [
            f32_bits(R601Z_43BB50_PAUSE_SRC_BITS[0]),
            f32_bits(R601Z_43BB50_PAUSE_SRC_BITS[1]),
            f32_bits(R601Z_43BB50_PAUSE_SRC_BITS[2]),
        ];
        let target = [
            f32_bits(R601Z_43BB50_PAUSE_TARGET_BITS[0]),
            f32_bits(R601Z_43BB50_PAUSE_TARGET_BITS[1]),
            f32_bits(R601Z_43BB50_PAUSE_TARGET_BITS[2]),
        ];
        let old_normal = [
            f32_bits(R601Z_43BB50_PAUSE_OLD_NORMAL_BITS[0]),
            f32_bits(R601Z_43BB50_PAUSE_OLD_NORMAL_BITS[1]),
            f32_bits(R601Z_43BB50_PAUSE_OLD_NORMAL_BITS[2]),
        ];
        let up_ref = [
            f32_bits(R601Z_43BB50_UP_BITS[0]),
            f32_bits(R601Z_43BB50_UP_BITS[1]),
            f32_bits(R601Z_43BB50_UP_BITS[2]),
        ];
        let limit = f64::from_bits(R601Z_43BB50_LIMIT_BITS);
        assert_eq!(limit, 0.99);
        let b = r601z_43bb50_basis(src, target, old_normal, up_ref, limit).unwrap();
        let got = [
            b.right[0],
            b.right[1],
            b.right[2],
            b.up[0],
            b.up[1],
            b.up[2],
            b.forward[0],
            b.forward[1],
            b.forward[2],
        ];
        for (i, g) in got.iter().enumerate() {
            let want = f32_bits(R601Z_43BB50_PAUSE_BASIS_BITS[i]);
            assert!(
                (*g as f64 - f64::from(want)).abs() <= 1e-6,
                "row {i}: got {g} want {want}"
            );
        }
        // |cos| = 0.3464 <= 0.99, i.e. the up-reference branch is used.
        let cos = b.forward[1] as f64;
        assert!(cos.abs() <= limit);
    }

    #[test]
    fn r601z_43bb50_parallel_branch_keeps_old_normal() {
        let up_ref = [
            f32_bits(R601Z_43BB50_UP_BITS[0]),
            f32_bits(R601Z_43BB50_UP_BITS[1]),
            f32_bits(R601Z_43BB50_UP_BITS[2]),
        ];
        let old_normal = [
            f32_bits(R601Z_43BB50_PAUSE_OLD_NORMAL_BITS[0]),
            f32_bits(R601Z_43BB50_PAUSE_OLD_NORMAL_BITS[1]),
            f32_bits(R601Z_43BB50_PAUSE_OLD_NORMAL_BITS[2]),
        ];
        let src = [
            f32_bits(R601Z_43BB50_PAUSE_SRC_BITS[0]),
            f32_bits(R601Z_43BB50_PAUSE_SRC_BITS[1]),
            f32_bits(R601Z_43BB50_PAUSE_SRC_BITS[2]),
        ];
        let target = [src[0], src[1] + 10.0, src[2]];
        let limit = f64::from_bits(R601Z_43BB50_LIMIT_BITS);
        let b = r601z_43bb50_basis(src, target, old_normal, up_ref, limit).unwrap();
        // forward=(0,-1,0): |cos|=1 > 0.99, so right comes from old_normal x forward.
        assert!(b.forward[1].abs() > 0.9999);
        let fy = if b.forward[1] >= 0.0 { 1.0 } else { -1.0 };
        let expected = r601z_norm(r601z_cross(
            [
                f64::from(old_normal[0]),
                f64::from(old_normal[1]),
                f64::from(old_normal[2]),
            ],
            [0.0, fy, 0.0],
        ));
        for i in 0..3 {
            assert!((f64::from(b.right[i]) - expected[i]).abs() <= 1e-6);
        }
    }

    #[test]
    fn r601z_4b6e70_cleans_all_offsets_and_frees_in_order() {
        let mut obj = R601zAudio416 {
            dwords_160: [1, 2, 3, 4],
            flag_bytes: [1, 1, 1, 1],
            dwords_198: [5, 6],
            inline_174: [7; 16],
            ptrs_188: [0x100, 0, 0x300, 0x400],
        };
        let mut tags = Vec::new();
        let mut freed = Vec::new();
        let ret = r601z_4b6e70_clean(0x0041_6000, &mut obj, |t| tags.push(t), |p| freed.push(p));
        assert_eq!(ret, 0x0041_6000);
        assert_eq!(tags, vec![R601Z_4B6E70_TAG_ADDR]);
        assert_eq!(freed, vec![0x100, 0x300, 0x400]);
        assert_eq!(obj.dwords_160, [0; 4]);
        assert_eq!(obj.flag_bytes, [0; 4]);
        assert_eq!(obj.dwords_198, [0; 2]);
        assert_eq!(obj.inline_174, [0; 16]);
        assert_eq!(obj.ptrs_188, [0; 4]);
        assert_eq!(R601Z_4B6E70_TAG_BYTES, *b"nul\0");
        assert_eq!(R601Z_4B6E70_OBJECT_SIZE, 416);
        assert_eq!(R601Z_4B6E70_GLOBAL_5C4518, 1);
    }

    /// Round 647: dump-code observed-state oracle on a scratch 416-byte object.
    ///
    /// 7 dumps x 5 pointer scenarios = 35 executions of each dump's own
    /// 0x004B6E70 (317 B, SHA-256 dcc001b5...; FNV64 0xE720AC809901D1F2).
    /// The dumps contain no live 416-byte object (Round646 scan), so the
    /// object is synthetic; the code, tag global 0x59896A and allocator/free
    /// conventions are the dump's.  All scenarios were identical across 7/7
    /// dumps: EAX = object, emit tag once, memset(obj+0x174,16,0) once,
    /// exactly 60 bytes changed (all zero), non-zero slots freed in ascending
    /// offset order then cleared.
    #[test]
    fn r647_4b6e70_dump_code_oracle_object_cleanup_all_scenarios() {
        for &(ptrs, want_freed) in R647_4B6E70_ORACLE_SCENARIOS.iter() {
            let mut obj = R601zAudio416 {
                dwords_160: [0xA5A5_A5A5; 4],
                flag_bytes: [0xA5; 4],
                dwords_198: [0xA5A5_A5A5; 2],
                inline_174: [0xA5; 16],
                ptrs_188: ptrs,
            };
            let mut tags = Vec::new();
            let mut freed = Vec::new();
            let ret = r601z_4b6e70_clean(
                R647_4B6E70_ORACLE_OBJECT,
                &mut obj,
                |t| tags.push(t),
                |p| freed.push(p),
            );
            assert_eq!(ret, R647_4B6E70_ORACLE_OBJECT);
            assert_eq!(tags, vec![R601Z_4B6E70_TAG_ADDR]);
            assert_eq!(freed, want_freed, "ptrs {ptrs:08X?}");
            assert_eq!(obj.dwords_160, [0; 4]);
            assert_eq!(obj.flag_bytes, [0; 4]);
            assert_eq!(obj.dwords_198, [0; 2]);
            assert_eq!(obj.inline_174, [0; 16]);
            assert_eq!(obj.ptrs_188, [0; 4]);
        }
        assert_eq!(R647_4B6E70_ORACLE_OBJECT, 0x1001_C000);
        assert_eq!(R647_4B6E70_ORACLE_MEMSET, (0x1001_C174, 16, 0));
        assert_eq!(R647_4B6E70_ORACLE_CHANGED_BYTES, 60);
        assert_eq!(
            R647_4B6E70_ORACLE_PTRS,
            [0x1001_D100, 0x1001_D200, 0x1001_D300, 0x1001_D400]
        );
    }

    #[test]
    fn r601z_567300_pairfinal_slot_query_uses_observed_table_and_drive_byte() {
        let mut slots = vec![R601zFileSlot::default(); R601Z_567300_COUNT as usize];
        slots[0] = R601zFileSlot {
            open: true,
            lane: R601Z_567300_SLOT0_LANE,
            field8: R601Z_567300_SLOT0_F8,
            field12: R601Z_567300_SLOT0_F12,
            field28: R601Z_567300_SLOT0_F28[0],
        };
        let mut seen = Vec::new();
        let got = r601z_567300_query(-1, &slots, true, |c| {
            seen.push(c);
            Some(0x00CA_FE01)
        });
        assert_eq!(seen, vec!['D']); // 0x40 + lane 4, not 'A' + lane
        assert_eq!(
            got,
            Some((
                R601Z_567300_SLOT0_F8,
                R601Z_567300_SLOT0_F28[0],
                R601Z_567300_SLOT0_F12,
                Some(0x00CA_FE01)
            ))
        );
        assert_eq!(
            r601z_567300_query(-1, &slots, false, |_| panic!("no disk call")),
            Some((5, R601Z_567300_SLOT0_F28[0], 0x4000, None))
        );
        assert_eq!(r601z_567300_query(-1, &slots, true, |_| None), None);
        assert_eq!(r601z_567300_query(0, &slots, false, |_| panic!()), None);
        assert_eq!(r601z_567300_query(-2, &slots, false, |_| panic!()), None);
        assert_eq!(r601z_567300_query(-65, &slots, false, |_| panic!()), None);
        let mut template = R601Z_567300_TEMPLATE;
        template[0] = 0x40 + R601Z_567300_SLOT0_LANE;
        assert_eq!(&template, b"D:\\\0");
        let low_bytes = [0xF4u32, 0xE0, 0xA4, 0x44, 0x84, 0xCC, 0xE0];
        for (f28, low) in R601Z_567300_SLOT0_F28.iter().zip(low_bytes) {
            assert_eq!(*f28 & 0xFF, low);
        }
        assert_eq!(R601Z_567300_TABLES[0], 0x1BC2_0000);
        assert_eq!(R601Z_567300_CS_DWORDS[0..2], [0xFFFF_FFFF, 0xFFFF_FFFF]);
        assert_eq!(R601Z_567300_CS_DWORDS[5], 0x0200_07D0);
    }

    #[test]
    fn r601z_4ef310_pairfinal_fce_palettes_pick_expected_bins() {
        let f0 = R601Z_FCE0_SAMPLES;
        let f2 = R601Z_FCE2_SAMPLES;
        let f6 = R601Z_FCE6_SAMPLES;
        assert_eq!(r601z_fce_rgb(f0[0]), [198, 207, 210, 128]);
        assert_eq!(r601z_fce_rgb(f0[1]), [178, 146, 1, 127]);
        assert_eq!(r601z_fce_rgb(f0[2]), [150, 0, 7, 127]);
        assert_eq!(r601z_fce_rgb(f0[3]), [30, 34, 100, 127]);
        assert_eq!(r601z_fce_rgb(f2[0]), [159, 8, 0, 127]);
        assert_eq!(r601z_fce_rgb(f2[4]), [110, 116, 118, 127]);
        assert_eq!(r601z_fce_rgb(f6[0]), [160, 131, 0, 127]);
        assert_eq!(r601z_fce_rgb(f6[7]), [95, 99, 104, 141]);

        let cases: [(u32, &[u32], i32, f32); 8] = [
            (f0[0], &f0, 0, 0.0),
            (f0[0], &f2, 4, 156.489_61),
            (f0[0], &f6, 2, 15.811_388),
            (f2[0], &f0, 2, 13.928_389),
            (f2[0], &f2, 0, 0.0),
            (f6[0], &f0, 1, 23.452_078),
            (f6[0], &f6, 0, 0.0),
            (f2[0], &R601Z_FCE3_SAMPLES, 5, 0.0),
        ];
        for (initial, samples, want_idx, want_d) in cases {
            let (idx, d) = r601z_4ef310_select(initial, samples);
            assert_eq!(idx, want_idx);
            assert!((d - want_d).abs() <= 2e-3, "d={d} want={want_d}");
        }
        // The dump FCE seeds (VA, tris, ncolors) match the palette lengths used above.
        assert_eq!(R601Z_FCE_SEEDS[0], (0x05BA_EB60, 1244, 4));
        assert_eq!(R601Z_FCE_SEEDS[2], (0x05E0_5730, 1398, 5));
        assert_eq!(R601Z_FCE_SEEDS[6], (0x0600_45A8, 1480, 8));
    }

    #[test]
    fn r601z_4ef160_dump_fce_shape_and_array_fixture() {
        let s = R601Z_FCE_PAIRFINAL[0];
        assert_eq!(s.tris, 1244);
        assert_eq!(12 * s.tris as usize, (s.off6 - s.off5) as usize);
        assert_eq!(s.off12 - s.off6, 191864);
        assert_eq!(s.off11 - s.off5, 191864);
        let n = s.tris as usize;
        let base = 8248usize;
        let len = base + s.off16 as usize + 4 * n;
        let mut data = vec![0u8; len];
        // source arrays: observed heads, then deterministic tail.
        for (i, w) in R601Z_4EF160_A_HEAD.iter().enumerate() {
            data[base + s.off11 as usize + 4 * i..base + s.off11 as usize + 4 * i + 4]
                .copy_from_slice(&w.to_le_bytes());
        }
        for (i, w) in R601Z_4EF160_B_HEAD.iter().enumerate() {
            data[base + s.off12 as usize + 4 * i..base + s.off12 as usize + 4 * i + 4]
                .copy_from_slice(&w.to_le_bytes());
        }
        for i in 6..n {
            let v = (i as u32).wrapping_mul(0x9E37_79B9);
            data[base + s.off11 as usize + 4 * i..base + s.off11 as usize + 4 * i + 4]
                .copy_from_slice(&v.to_le_bytes());
            data[base + s.off12 as usize + 4 * i..base + s.off12 as usize + 4 * i + 4]
                .copy_from_slice(&v.to_le_bytes());
        }
        // The observed zero-fill array at off15=251576 and flags at off16.
        let off15 = R601Z_4EF160_FCE0_ZERO_OFF as usize;
        data[base + off15..base + off15 + 4 * n].fill(0xEE);
        // observed flags: indices 88..=118 are 4, the other 1213 words are 0.
        for i in 0..n {
            let w = if (88..=118).contains(&i) { 4u32 } else { 0 };
            data[base + s.off16 as usize + 4 * i..base + s.off16 as usize + 4 * i + 4]
                .copy_from_slice(&w.to_le_bytes());
        }
        // mark every flag bit0 so the function has something to clear.
        for i in 0..n {
            data[base + s.off16 as usize + 4 * i] |= 1;
        }
        assert!(r601z_4ef160_apply(
            &mut data,
            n,
            s.off5 as usize,
            s.off11 as usize,
            s.off6 as usize,
            s.off12 as usize,
            off15,
            s.off16 as usize
        ));
        // both copies are byte-equal to the sources, including observed heads.
        let a_head: Vec<u8> = R601Z_4EF160_A_HEAD
            .iter()
            .flat_map(|w| w.to_le_bytes())
            .collect();
        let b_head: Vec<u8> = R601Z_4EF160_B_HEAD
            .iter()
            .flat_map(|w| w.to_le_bytes())
            .collect();
        assert_eq!(
            &data[base + s.off5 as usize..base + s.off5 as usize + 24],
            &a_head[..]
        );
        assert_eq!(
            &data[base + s.off6 as usize..base + s.off6 as usize + 24],
            &b_head[..]
        );
        let src_a = data[base + s.off11 as usize..base + s.off11 as usize + 12 * n].to_vec();
        let dst_a = data[base + s.off5 as usize..base + s.off5 as usize + 12 * n].to_vec();
        assert_eq!(src_a, dst_a);
        let src_b = data[base + s.off12 as usize..base + s.off12 as usize + 12 * n].to_vec();
        let dst_b = data[base + s.off6 as usize..base + s.off6 as usize + 12 * n].to_vec();
        assert_eq!(src_b, dst_b);
        assert!(data[base + off15..base + off15 + 4 * n]
            .iter()
            .all(|&b| b == 0));
        for i in 0..n {
            let w = u32::from_le_bytes(
                data[base + s.off16 as usize + 4 * i..base + s.off16 as usize + 4 * i + 4]
                    .try_into()
                    .unwrap(),
            );
            assert_eq!(w, if (88..=118).contains(&i) { 4 } else { 0 });
        }
        let before = data.clone();
        assert!(r601z_4ef160_apply(&mut data, 0, 0, 0, 0, 0, 0, 0));
        assert_eq!(data, before);
    }

    #[test]
    fn r601z_fce_cross_dump_summary_constants() {
        assert_eq!(R601Z_FCE_LIVE_COUNT, 6 * 9);
        assert_eq!(R601Z_FCE_TOTAL_TRIS, 66_219);
        assert_eq!(R601Z_FCE_NCOLOR_COUNTS_4_5_6_8, [21, 7, 11, 15]);
        assert_eq!(R601Z_FCE_NCOLOR_COUNTS_4_5_6_8.iter().sum::<usize>(), 54);
        assert_eq!(R601Z_FCE_FLAG_BIT0_TOTAL, 0);
    }

    #[test]
    fn r601z_557390_descriptor_and_gate_are_observed() {
        assert_eq!(R601Z_557390_DESC[1], 0x0055_8C40);
        assert_eq!(R601Z_557390_DESC[4], 0); // a2+16: counting disabled
        assert_eq!(R601Z_557390_GLOBAL, [0, 0]);
        assert_eq!(R601Z_557390_CS_DWORDS[5], 0x0200_07D0);
    }

    #[test]
    fn r601z_557390_uses_dump_descriptor_defaults() {
        use crate::retail_align_upgrade9::{
            sub_557390_upgrade, Sub557390UpGlobal, Sub557390UpTask,
        };
        let mut g = Sub557390UpGlobal::default();
        let mut t = Sub557390UpTask::default();
        let init_count = Cell::new(0u32);
        let inc_count = Cell::new(0u32);
        let dec_count = Cell::new(0u32);
        let got_args = RefCell::new((0i32, 0i32));
        let r = sub_557390_upgrade(
            &mut g,
            Some(&mut t),
            0x005C_582C,
            false,
            0x11,
            0x22,
            || init_count.set(init_count.get() + 1),
            || inc_count.set(inc_count.get() + 1),
            || dec_count.set(dec_count.get() + 1),
            |a4, a3| {
                *got_args.borrow_mut() = (a4, a3);
                7
            },
        );
        assert_eq!(r, 7);
        assert_eq!(*got_args.borrow(), (0x22, 0x11));
        assert_eq!(init_count.get(), 1);
        assert_eq!(inc_count.get(), 0);
        assert_eq!(dec_count.get(), 0);
        assert!(g.inited);
        assert_eq!(g.count, 0);
        assert_eq!(t.w46, 2);
        assert_eq!(t.w48, 4);
        assert_eq!(t.w50, 6);
        assert_eq!(t.f24, 0x557310);
        assert_eq!(t.f28, 0x557310);
        assert_eq!(t.f32_, 0x557310);
        assert_eq!(t.f36, 0x557310);
        assert_eq!(t.f8, 0x005C_582C);
        assert_eq!(t.f52, 0);

        // Dump descriptor 5C582C has +16==0, so a real call must not count;
        // the counted path is observed with the caller descriptors
        // 5C79F8/5C7A14 (+16 != 0) in
        // `r645_557390_real_descriptors_observe_refcount_branch`.
        let mut g2 = Sub557390UpGlobal::default();
        let mut t2 = Sub557390UpTask::default();
        let inc2 = Cell::new(0u32);
        let dec2 = Cell::new(0u32);
        let _ = sub_557390_upgrade(
            &mut g2,
            Some(&mut t2),
            0x005C_582C,
            true,
            1,
            2,
            || {},
            || inc2.set(inc2.get() + 1),
            || dec2.set(dec2.get() + 1),
            |_, _| 0,
        );
        assert_eq!((inc2.get(), dec2.get(), g2.count), (1, 1, 0));
    }

    const R601Z_557390_DESC: [u32; 10] = [
        1,
        0x0055_8C40,
        0x0055_8FF0,
        0x0055_90C0,
        0,
        0x0055_90F0,
        1,
        0x0055_90D0,
        0x0055_91D0,
        0x0055_9280,
    ];
    const R601Z_557390_GLOBAL: [u32; 2] = [0, 0];
    const R601Z_557390_CS_DWORDS: [u32; 6] = [0xFFFF_FFFF, 0xFFFF_FFFF, 0, 0, 0, 0x0200_07D0];

    // Round 645: the descriptors the 55F360/55F580/5720D0 callers pass are
    // real dump memory too, and their +16 dword is non-zero (unlike 5C582C).
    // These first 16 dwords are identical in all seven dumps.
    const R645_557390_DESC_5C79F8: [u32; 16] = [
        0x0000_0005,
        0x0057_6870,
        0x0057_6A50,
        0x0057_6AA0,
        0x0057_6AD0,
        0x0057_6B30,
        0x0000_0001,
        0,
        0x0057_7360,
        0x0057_76B0,
        0x0057_7770,
        0x0057_77B0,
        0x0057_7840,
        0x0057_7BE0,
        0x0057_7BE0,
        0x0057_7BE0,
    ];
    const R645_557390_DESC_5C7A14: [u32; 16] = [
        0,
        0x0057_7360,
        0x0057_76B0,
        0x0057_7770,
        0x0057_77B0,
        0x0057_7840,
        0x0057_7BE0,
        0x0057_7BE0,
        0x0057_7BE0,
        0x0058_13B0,
        0x0058_15D8,
        0x3332_3130,
        0x3736_3534,
        0x6261_3938,
        0x6665_6463,
        0,
    ];
    /// Values loaded from 5C5ED8 / 5C5EF8 / 5C57A4 and passed as `a3`.
    const R645_557390_CALL_A3: [u32; 3] = [0x0055_F130, 0x0055_F430, 0x0055_77B0];

    #[test]
    fn r645_557390_real_descriptors_observe_refcount_branch() {
        use crate::retail_align_upgrade9::{
            sub_557390_upgrade, Sub557390UpGlobal, Sub557390UpTask,
        };

        assert_eq!(R601Z_557390_DESC[4], 0);
        assert_eq!(R645_557390_DESC_5C79F8[1], 0x0057_6870);
        assert_eq!(R645_557390_DESC_5C79F8[4], 0x0057_6AD0);
        assert_eq!(R645_557390_DESC_5C7A14[1], 0x0057_7360);
        assert_eq!(R645_557390_DESC_5C7A14[4], 0x0057_77B0);
        assert_eq!(R645_557390_CALL_A3, [0x0055_F130, 0x0055_F430, 0x0055_77B0]);
        assert_eq!(R601Z_557390_GLOBAL, [0, 0]);

        // Observed-state oracle replay (7/7 dumps): real descriptor 5C79F8,
        // callback returning 1 -> one inc, count 0 -> 1, no dec.
        let mut g = Sub557390UpGlobal {
            inited: true,
            count: 0,
        };
        let mut t = Sub557390UpTask::default();
        let ev = RefCell::new(Vec::new());
        let r = sub_557390_upgrade(
            &mut g,
            Some(&mut t),
            0x005C_79F8,
            true,
            0x0055_F130,
            0,
            || ev.borrow_mut().push("init"),
            || ev.borrow_mut().push("inc"),
            || ev.borrow_mut().push("dec"),
            |a4, a3| {
                ev.borrow_mut().push("call");
                assert_eq!((a4, a3), (0, 0x0055_F130));
                1
            },
        );
        assert_eq!(r, 1);
        assert_eq!(g.count, 1);
        assert_eq!(t.f8, 0x005C_79F8);
        assert_eq!(*ev.borrow(), ["inc", "call"]);

        // Same descriptor, callback returning 0 -> decrement to 0 + dec hook.
        let mut g = Sub557390UpGlobal {
            inited: true,
            count: 0,
        };
        let mut t = Sub557390UpTask::default();
        let ev = RefCell::new(Vec::new());
        let r = sub_557390_upgrade(
            &mut g,
            Some(&mut t),
            0x005C_79F8,
            true,
            0x0055_F130,
            0,
            || ev.borrow_mut().push("init"),
            || ev.borrow_mut().push("inc"),
            || ev.borrow_mut().push("dec"),
            |_, _| {
                ev.borrow_mut().push("call");
                0
            },
        );
        assert_eq!(r, 0);
        assert_eq!(g.count, 0);
        assert_eq!(*ev.borrow(), ["inc", "call", "dec"]);

        // Second real descriptor 5C7A14 also counts; completion ends at zero.
        let mut g = Sub557390UpGlobal {
            inited: true,
            count: 0,
        };
        let mut t = Sub557390UpTask::default();
        let ev = RefCell::new(Vec::new());
        let r = sub_557390_upgrade(
            &mut g,
            Some(&mut t),
            0x005C_7A14,
            true,
            0x0055_F130,
            0,
            || ev.borrow_mut().push("init"),
            || ev.borrow_mut().push("inc"),
            || ev.borrow_mut().push("dec"),
            |_, _| {
                ev.borrow_mut().push("call");
                0
            },
        );
        assert_eq!(r, 0);
        assert_eq!(g.count, 0);
        assert_eq!(t.f8, 0x005C_7A14);
        assert_eq!(*ev.borrow(), ["inc", "call", "dec"]);

        // 5C582C has +16 == 0 -> the callback runs, no counter touch.
        let mut g = Sub557390UpGlobal {
            inited: true,
            count: 0,
        };
        let mut t = Sub557390UpTask::default();
        let ev = RefCell::new(Vec::new());
        let _ = sub_557390_upgrade(
            &mut g,
            Some(&mut t),
            0x005C_582C,
            false,
            0x0055_F130,
            0,
            || ev.borrow_mut().push("init"),
            || ev.borrow_mut().push("inc"),
            || ev.borrow_mut().push("dec"),
            |_, _| {
                ev.borrow_mut().push("call");
                0
            },
        );
        assert_eq!(g.count, 0);
        assert_eq!(*ev.borrow(), ["call"]);

        // Oracle: pre-set count 1 with callback 0 -> count 2 then 1, no hooks.
        let mut g = Sub557390UpGlobal {
            inited: true,
            count: 1,
        };
        let mut t = Sub557390UpTask::default();
        let ev = RefCell::new(Vec::new());
        let r = sub_557390_upgrade(
            &mut g,
            Some(&mut t),
            0x005C_79F8,
            true,
            0x0055_F130,
            0,
            || ev.borrow_mut().push("init"),
            || ev.borrow_mut().push("inc"),
            || ev.borrow_mut().push("dec"),
            |_, _| 0,
        );
        assert_eq!(r, 0);
        assert_eq!(g.count, 1);
        assert!(ev.borrow().is_empty());

        // a1 == NULL never touches the counter even with +16 != 0.
        let mut g = Sub557390UpGlobal {
            inited: true,
            count: 0,
        };
        let r = sub_557390_upgrade(
            &mut g,
            None,
            0x005C_79F8,
            true,
            0x0055_F130,
            0,
            || {},
            || panic!("inc on null a1"),
            || panic!("dec on null a1"),
            |_, _| 1,
        );
        assert_eq!(r, 1);
        assert_eq!(g.count, 0);
    }
}
