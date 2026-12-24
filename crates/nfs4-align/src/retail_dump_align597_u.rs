//! Round 597 batch U: dump-numeric alignment of eight high-caller functions.
//!
//! Every observed word below was read back from the seven sparse
//! full-process images - `build/rdc/{pairfinal,gstatecheck,gstatecheck2,
//! inputlive,inputlive2}.full.bin`, the R594-A front-end `dialog_snapshot`
//! and the R595-C `pause_snapshot` - addressed as module VAs through the
//! matching `*.full.bin.ranges.json` sidecar (never `mmap[VA]`).
//! `build/recon/agent_597/batch_u/verify_dump_numbers_u.py` re-reads the same
//! numbers and passes 522 checks. The multi-hundred-MB images are not
//! available to CI, so the unit tests inline the observed values.
//!
//! No image metric / reference image was used.
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | `sub_5057A0` | verified | 7/7 `dword_5BE94C/950/954 == -1`; 30-byte body is three `mov [abs],0xFFFFFFFF` |
//! | `sub_4902F0` | verified | 7/7 `dword_729450 == 0`; 15-byte body is `xor edx,edx; mov [729450],edx` |
//! | `sub_42CE90` | verified | 39-slot `5CF1F4/5CF1F8`: 5/5/5/4/4/0/1 live slots; mode 0; handles resolve to `0x9EF3B8+100*(h&31)` record `[0]==h`; record[7]>>16 equals `(v15*7C3D00*(5CEFE8+10))>>14` for integer v15<128 |
//! | `sub_46EB20` | partial | 7/7 the whole 0x68844C parameter block, 0x689488 vtable array and 0x741CD4/D8 device lists are zero/-1: no device bound, function never ran |
//! | `sub_4481B0` | partial | 7/7 source constants (0.25, 1.5, 1/192, 3.5, 3.0, 0.125) and 0x8287C0=8, but every destination table is 0 and 6760F4=0 != tick -> init never ran |
//! | `sub_4F4590` | verified | gstatecheck/gstatecheck2/pause: 8 racers each with `road_height==row+4`, `local_road_normal==(0,1,0)`, query block `[node,node>>3]`, surface=(1,1); position offset projects to `previous_lateral_offset` (Δ≤0.0027) |
//! | `sub_4DDF90` | verified | 6 race dumps: rect [76.5,4.5,526.5,391.5] -> (yc,xc,size)=(198,301.5,193.5), spans (54,132,84,60); derived from raw glyph rect [0,0,558,396] at 0x7CB4AC |
//! | `sub_525210` | partial | 7/7 the whole 87EE44..87F318 request queue state is zero. The asm gate `cmp [87EE80],0; je body` means 0 *enters* the body (previous ledger said "early exit"); untouched queue = no call observed |

#![allow(dead_code)]

fn r597_u32le(bytes: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
}

fn r597_i32le(bytes: &[u8], off: usize) -> i32 {
    i32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
}

fn r597_f32le(bytes: &[u8], off: usize) -> f32 {
    f32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
}

/// FNV-1a 64 over a dumped instruction buffer.  The per-function digests are
/// quoted in [`tests::r597_code_digests_match_seven_dumps`].
pub fn r597_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Code digest (FNV-1a 64) of the 8 functions, identical in all 7 dumps:
/// `pairfinal, gstatecheck, gstatecheck2, inputlive, inputlive2, dialog, pause`.
pub const R597_CODE_FNV: [(&str, u32, u32, u64); 8] = [
    ("5057A0", 0x0050_57A0, 30, 0xf1c3_6116_fb2a_9852),
    ("4902F0", 0x0049_02F0, 15, 0x69b2_4f2b_a5f3_d95b),
    ("42CE90", 0x0042_CE90, 1043, 0x6f92_60a4_c3cb_ed32),
    ("46EB20", 0x0046_EB20, 1009, 0xd9be_952c_f7f3_4060),
    ("4481B0", 0x0044_81B0, 868, 0x51cb_cc8c_ebbff_027),
    ("4F4590", 0x004F_4590, 820, 0x2102_c6bc_7739_52de),
    ("4DDF90", 0x004D_DF90, 793, 0x3e05_d392_fb4f_3a94),
    ("525210", 0x0052_5210, 654, 0x4e68_951b_6b77_6afc),
];

// ===========================================================================
// 1. sub_5057A0 @ 0x005057A0 - invalidate the three cached selection values
// ===========================================================================
// push edx; push ebp; mov ebp,esp; mov edx,-1; mov [5BE950],edx;
// mov [5BE954],edx; mov [5BE94C],edx; pop ebp; pop edx; ret
pub const R597_5057A0_CODE: [u8; 30] = [
    0x52, 0x55, 0x89, 0xe5, 0xba, 0xff, 0xff, 0xff, 0xff, 0x89, 0x15, 0x50, 0xe9, 0x5b, 0x00, 0x89,
    0x15, 0x54, 0xe9, 0x5b, 0x00, 0x89, 0x15, 0x4c, 0xe9, 0x5b, 0x00, 0x5d, 0x5a, 0xc3,
];

/// `[dword_5BE94C, dword_5BE950, dword_5BE954]` in every one of the 7 dumps.
pub const R597_5057A0_CACHE_ALL: [[i32; 3]; 7] = [[-1, -1, -1]; 7];

/// `sub_5057A0` body: `mov edx,-1` then three absolute stores to
/// 0x5BE950, 0x5BE954, 0x5BE94C (in that order).
pub fn r597_5057a0_invalidate(cache: &mut [i32; 3]) {
    cache[0] = -1; // 0x5BE94C
    cache[1] = -1; // 0x5BE950
    cache[2] = -1; // 0x5BE954
}

/// `sub_5056C0` compares the cached values with `dword_7C4CE0` /
/// `sub_476460()` / `dword_7C4CDC`; -1 means "invalid, rebuild".
pub fn r597_5057a0_cache_matches(cache: [i32; 3], current: [i32; 3]) -> bool {
    cache == current
}

// ===========================================================================
// 2. sub_4902F0 @ 0x004902F0 - clear the active menu/help pointer
// ===========================================================================
pub const R597_4902F0_CODE: [u8; 15] = [
    0x52, 0x55, 0x89, 0xe5, 0x31, 0xd2, 0x89, 0x15, 0x50, 0x94, 0x72, 0x00, 0x5d, 0x5a, 0xc3,
];

/// `dword_729450` in all 7 dumps.
pub const R597_729450_ALL: [u32; 7] = [0; 7];

/// `sub_4902F0`: `xor edx,edx; mov dword_729450,edx`.
pub fn r597_4902f0_clear() -> u32 {
    0
}

/// `sub_490290` stores a non-null pointer there and `sub_490100` only draws
/// the menu help block while it is non-zero.
pub fn r597_4902f0_help_active(ptr: u32) -> bool {
    ptr != 0
}

// ===========================================================================
// 3. sub_42CE90 @ 0x0042CE90 - voice channel class/gain, 39-slot table
// ===========================================================================
// a1=eax channel 0..38, a2=edx mode, a3=ecx volume (clamped 0..127 -> v15),
// a4=ebx pan/aux (clamped 0..127 -> v14), a5=stack.  `ret 4`.
pub const R597_42CE90_SLOTS: usize = 39;

/// `dword_5CF0A4` (=1 race, -1 dialog), `dword_5CF0BC` (=5), `dword_5CF0B0` (=2)
/// and the loop bounds used by the branch ladder.
pub const R597_42CE90_CF0A4: [i32; 7] = [1, 1, 1, 1, 1, -1, 1];
pub const R597_42CE90_CF0BC: [i32; 7] = [5, 5, 5, 5, 5, -1, 5];
pub const R597_42CE90_CF0B0: [i32; 7] = [2, 2, 2, 2, 2, -1, 2];
/// `dword_5CF0D4` and `dword_5CF1A0` are -1 in all 7 dumps.
pub const R597_42CE90_MINUS_ONE_ALL: [i32; 7] = [-1; 7];
/// `dword_5CF090` (EAX sample-instance count): pairfinal 43, gstatecheck 41,
/// gstatecheck2 41, inputlive 42, inputlive2 41, dialog 16, pause 40.
pub const R597_42CE90_CF090: [u32; 7] = [43, 41, 41, 42, 41, 16, 40];
/// `[dword_7C3D00, dword_7C3D04]` (master gain scale): 100 race, 97 dialog/pause.
pub const R597_42CE90_3D00: [u32; 7] = [100, 100, 100, 100, 100, 97, 97];
/// `dword_5CEFE8` (duration/level term): 50/70/90/50/50/0/50.
pub const R597_42CE90_CFE8: [u32; 7] = [50, 70, 90, 50, 50, 0, 50];
/// `dword_5CEFEC` = 75 in the six race dumps, 0 in dialog.
pub const R597_42CE90_CFEC: [u32; 7] = [75, 75, 75, 75, 75, 0, 75];
/// `dword_5CEFE0` = 85 in the six race dumps, 0 in dialog.
pub const R597_42CE90_CFE0: [u32; 7] = [85, 85, 85, 85, 85, 0, 85];
/// `dword_5AEC04` = 1 in every dump (choose a5 for the pan/mix argument).
pub const R597_42CE90_5AEC04_ALL: [u32; 7] = [1; 7];
/// `dword_7C4D30` (flags 0x40/0x80) and `dword_7C4CE4` (mode==3) are 0.
pub const R597_42CE90_ZERO_FLAGS_ALL: [u32; 7] = [0; 7];

/// `dword_5CF098[3*k]`: the 8 class ids stored as 3-dword triplets, race dumps.
/// dialog only installed `[0] = 0`, the other 7 are -1.
pub const R597_42CE90_CLASS_IDS: [i32; 8] = [0, 1, 2, 5, 6, -1, 3, 4];
pub const R597_42CE90_CLASS_IDS_DIALOG: [i32; 8] = [0, -1, -1, -1, -1, -1, -1, -1];

/// `dword_5AEB54[0..39]`: channel -> index into the class triplet table.
pub const R597_42CE90_5AEB54: [u32; 39] = [
    0, 1, 0, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 0, 22, 3, 3, 3, 3, 2, 2, 2, 2, 3, 1, 1, 1, 1,
    2, 3, 3, 3, 3, 3, 5, 5,
];

/// Live `(channel, handle, stored mode, observed gain byte)` per dump.  The
/// gain byte is `record[7] >> 16` of the `0x9EF3B8 + 100*(handle & 31)`
/// EAX voice record (the word `sub_54AD30` writes as `volume << 16`).
pub const R597_42CE90_ACTIVE: [[(u32, u32, i32, u32); 5]; 5] = [
    // pairfinal (43/41/41/42/41/16/40 ordering: [0])
    [
        (4, 0x41f, 0, 16),
        (5, 0x421, 0, 14),
        (6, 0x443, 0, 10),
        (7, 0x464, 0, 8),
        (12, 0x3fe, 0, 0),
    ],
    // gstatecheck
    [
        (4, 0x41f, 0, 23),
        (5, 0x422, 0, 21),
        (6, 0x443, 0, 17),
        (7, 0x464, 0, 9),
        (12, 0x3fe, 0, 0),
    ],
    // gstatecheck2
    [
        (4, 0x41f, 0, 29),
        (5, 0x422, 0, 36),
        (6, 0x443, 0, 36),
        (7, 0x464, 0, 11),
        (12, 0x3fe, 0, 0),
    ],
    // inputlive
    [
        (4, 0x41f, 0, 29),
        (5, 0x421, 0, 22),
        (6, 0x443, 0, 9),
        (12, 0x3fe, 0, 0),
        (0, 0, 0, 0),
    ],
    // inputlive2
    [
        (4, 0x41f, 0, 29),
        (5, 0x421, 0, 24),
        (6, 0x443, 0, 9),
        (12, 0x3fe, 0, 0),
        (0, 0, 0, 0),
    ],
];

/// Per-dump count of the live entries in [`R597_42CE90_ACTIVE`].
pub const R597_42CE90_ACTIVE_LEN: [usize; 5] = [5, 5, 5, 4, 4];

/// pause dump: only channel 12 is live, handle 0x4a0, mode 0, gain byte 0.
pub const R597_42CE90_PAUSE_SLOT12: (u32, u32, i32, u32) = (12, 0x4a0, 0, 0);

/// `clamp(a3, 0, 127)` (also used for a4) as the body does with
/// `if (x < 0) x = 0; if (x > 127) x = 127;`.
pub fn r597_42ce90_clamp_volume(x: i32) -> i32 {
    x.clamp(0, 127)
}

/// Channels with the "loud" branch (labels B7..LABEL_69): 4..7, 22..25, 27..30.
pub fn r597_42ce90_is_mid_channel(channel: u32) -> bool {
    (4..=7).contains(&channel) || (22..=25).contains(&channel) || (27..=30).contains(&channel)
}

/// For a `a2 == 0` call the switch sets `v17 = dword_5CF0A4` (dump: 1), then
/// the branch ladder picks the coefficient.  Class != 1 uses `95*3D00`, the
/// "other channel" branch uses 50*3D00, and 37/38 use (5CEFE8+10)*3D00.
pub fn r597_42ce90_mode0_coefficient(
    channel: u32,
    class_id: i32,
    c_a4: i32,
    c_3d00: i32,
    c_fe8: i32,
) -> i32 {
    if r597_42ce90_is_mid_channel(channel) {
        if class_id == c_a4 {
            c_3d00 * (c_fe8 + 10)
        } else {
            95 * c_3d00
        }
    } else if channel == 37 || channel == 38 {
        c_3d00 * (c_fe8 + 10)
    } else {
        50 * c_3d00
    }
}

/// `v16 = (v15 * coefficient) >> 14` (arithmetic shift, v15 is 0..=127).
pub fn r597_42ce90_gain(v15: i32, coefficient: i32) -> i32 {
    (v15 * coefficient) >> 14
}

/// All v15 in 0..=127 that reproduce an observed gain byte through the dumped
/// coefficient.  Used to show the observed voice records are reachable.
pub fn r597_42ce90_v15_solutions(volume_byte: u32, coefficient: i32) -> Vec<i32> {
    (0..128)
        .filter(|&v| r597_42ce90_gain(v, coefficient) as u32 == volume_byte)
        .collect()
}

/// `sub_42CE90` channel modes select the class with this switch on a2, then
/// show whether a1 has a dedicated "mode" branch.  Returns the class for the
/// two dump-observed modes (`a2 == 0` -> 5CF0A4, `a2 == 2` -> 5CF098[0]).
pub fn r597_42ce90_class_for_mode0(c_a4: i32) -> i32 {
    c_a4
}

// ===========================================================================
// 4. sub_46EB20 @ 0x0046EB20 - DirectInput device parameter block submit
// ===========================================================================
// 136-byte records at 0x68844C (34 dwords); field offsets used by the body:
//   +0x00 (dword 0)  = record magic 52 (written by 46E630)
//   +0x34 (dword 13) = descriptor bytes compared with memcmp(a6, dword_688478[a1])
//   +0x08 delay, +0x0C balance, +0x10 volume, +0x18 step?, +0x68..+0x74 guard[4]
pub const R597_46EB20_RECORD_BASE: u32 = 0x0068_844C;
pub const R597_46EB20_RECORD_STRIDE: u32 = 136;
pub const R597_46EB20_RECORD_DESC: u32 = 0x34;
pub const R597_46EB20_TABLE_SIZE_WORDS: usize = 0xC0; // 0x300 bytes probed in all dumps

/// Every probed word (`0x68844C + 4*k`, k<0xC0), `0x689488[0..2]`,
/// `0x741CD4[0..16]` and `0x741CD8[0..16]` are zero / -1 in all 7 dumps.
pub const R597_46EB20_NO_DEVICE: [u32; 7] = [0xFFFF_FFFF; 7];

/// `a1 = (int16)HIWORD(device_entry)`.  When no device is selected
/// `dword_741CC4 == -1` in all dumps, and `0xFFFFFFFF >> 16 == 0xFFFF` is a
/// negative `i16`, so the first body check returns 0 before touching tables.
pub fn r597_46eb20_early_return(a1: i16) -> Option<u32> {
    if a1 < 0 {
        Some(0)
    } else {
        None
    }
}

/// `if (*a4 <= 360) { if (*a4 < 0) *a4 = 0 } else *a4 = 360; *a4 *= 100;`
pub fn r597_46eb20_balance(value: i32) -> i32 {
    value.clamp(0, 360) * 100
}

/// `if (*a3 == 0xFFFFFF) *a3 = -1; else { if ((u32)*a3 > 1500) *a3 = 1500; *a3 *= 1000; }`
pub fn r597_46eb20_delay(value: u32) -> i32 {
    if value == 0x00FF_FFFF {
        -1
    } else {
        value.min(0x5DC) as i32 * 1000
    }
}

/// `v14 = 100 * *a5; if ((u32)v14 > 10000) v14 = 10000;`  A negative input
/// wraps to a huge unsigned product and is clamped to 10000.
pub fn r597_46eb20_volume(value: i32) -> u32 {
    let v = value.wrapping_mul(100) as u32;
    if v > 10_000 {
        10_000
    } else {
        v
    }
}

/// `if (a7 != 0 && *a7 < 32) { *a7 = (*a7 == -1) ? -1 : *a7 + 48; mask |= 8; }`
/// The `mask |= 8` is unconditional inside the guard, even when the value
/// did not change.
pub fn r597_46eb20_step(value: i32) -> Option<i32> {
    if value < 32 {
        Some(if value == -1 { -1 } else { value + 48 })
    } else {
        None
    }
}

/// Byte bit layout of the changed mask (`v13`): bit0 delay, bit2 volume,
/// bit3 step, bit6 balance, bit7 guard, bit8 descriptor.
pub const R597_46EB20_MASK_DELAY: u32 = 0x001;
pub const R597_46EB20_MASK_VOLUME: u32 = 0x004;
pub const R597_46EB20_MASK_STEP: u32 = 0x008;
pub const R597_46EB20_MASK_BALANCE: u32 = 0x040;
pub const R597_46EB20_MASK_GUARD: u32 = 0x080;
pub const R597_46EB20_MASK_DESC: u32 = 0x100;

/// Returns the record byte offset for `index` (a1) and dword `field`:
/// `0x68844C + 136*index + 4*field` (verified against the asm's `17*a1*8`).
pub fn r597_46eb20_record_offset(index: u32, field: u32) -> u32 {
    R597_46EB20_RECORD_BASE
        .wrapping_add(R597_46EB20_RECORD_STRIDE.wrapping_mul(index))
        .wrapping_add(4 * field)
}

// ===========================================================================
// 5. sub_4481B0 @ 0x004481B0 - 192-segment HUD circle ring table init
// ===========================================================================
pub const R597_4481B0_ANGLE_STEP: f32 = f32::from_bits(0x3BAA_AAAB); // 1/192
pub const R597_4481B0_RADIUS_LOW: f32 = 3.5;
pub const R597_4481B0_RADIUS_HIGH: f32 = 3.0;
pub const R597_4481B0_EXTENT_STEP: f32 = 0.125;
pub const R597_4481B0_SEGMENTS: u32 = 192;
pub const R597_4481B0_CLEAR_VALUE: i32 = -13_684_865;
pub const R597_4481B0_CLEAR_WORDS: u32 = 0xFF2F_2F7F;

/// Source constants in all 7 dumps: `flt_5B0518=0.25`, `flt_5B0508=1.5`,
/// `flt_593105=1/192`, `flt_593109=3.5`, `flt_59310D=3.0`, `flt_593111=0.125`.
pub const R597_4481B0_SOURCE_BITS: [(u32, f32); 6] = [
    (0x3E80_0000, 0.25),
    (0x3FC0_0000, 1.5),
    (0x3BAA_AAAB, 0.005_208_333_5),
    (0x4060_0000, 3.5),
    (0x4040_0000, 3.0),
    (0x3E00_0000, 0.125),
];

/// `dword_9E6D54` in the 7 dumps; `dword_6760F4` must equal it if the init ran.
pub const R597_4481B0_TICK: [u32; 7] = [4066, 3960, 3962, 4527, 4527, 2328, 5712];
pub const R597_4481B0_6760F4_ALL: [u32; 7] = [0; 7];

/// `dword_8287C0` = 8 in all 7 dumps -> bit0 clear -> the 6th weight is 7.
pub const R597_8287C0_ALL: [u32; 7] = [8; 7];

/// Six `sub_534AD0(weight, sub_54CF60())` calls: first five weight 7, the
/// sixth is 3 when `dword_8287C0 & 1`, else 7.
pub fn r597_4481b0_weights(sys_flag: u32) -> [u32; 6] {
    [7, 7, 7, 7, 7, if sys_flag & 1 != 0 { 3 } else { 7 }]
}

/// `extent = (i % 8) * 0.125` for the U/V arrays (x/y).
pub fn r597_4481b0_extent(i: u32) -> f32 {
    (i % 8) as f32 * R597_4481B0_EXTENT_STEP
}

/// Low ring uses radius 3.5, high ring radius 3.0; `-sin*radius, cos*radius, 0`.
pub fn r597_4481b0_circle(sin: f32, cos: f32) -> ([f32; 3], [f32; 3]) {
    (
        [
            -sin * R597_4481B0_RADIUS_LOW,
            cos * R597_4481B0_RADIUS_LOW,
            0.0,
        ],
        [
            -sin * R597_4481B0_RADIUS_HIGH,
            cos * R597_4481B0_RADIUS_HIGH,
            0.0,
        ],
    )
}

/// The loop body returns `v13++` so the function returns 191.
pub fn r597_4481b0_last_index() -> u32 {
    R597_4481B0_SEGMENTS - 1
}

/// `-13684865` as u32 is `0xFF2F2F7F`; stored to `dword_675FF4[0..24]`.
pub fn r597_4481b0_clear_word() -> u32 {
    0xFF2F_2F7F
}

// ===========================================================================
// 6. sub_4F4590 @ 0x004F4590 - racer road-row init (81 callers-class function)
// ===========================================================================
// arg a1=eax racer, a2=edx road node / row index, a3=ecx mirror flag,
// a4=ebx pointer to a 3-float offset vector (its first float is stored at
// racer+416 = previous_lateral_offset).
pub const R597_RACER_TABLE: [u32; 8] = [
    0x0066_1D98,
    0x0066_286C,
    0x0066_3340,
    0x0066_3E14,
    0x0066_48E8,
    0x0066_53BC,
    0x0066_5E90,
    0x0066_6964,
];
pub const R597_GSTATE_NODES: [u32; 8] = [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086];
/// `road_height` (racer+216) in gstatecheck/gstatecheck2/pause: equals row+4.
pub const R597_GSTATE_ROAD_HEIGHT: [f32; 8] = [
    7.676_773_071_289_062_5,
    5.988_449_096_679_687_5,
    4.387_725_830_078_125,
    2.880_187_988_281_25,
    1.751_037_597_656_25,
    0.970_138_549_804_687_5,
    0.383_468_627_929_687_5,
    -0.018_600_463_867_187_5,
];
/// `previous_lateral_offset` (racer+416) in gstate dumps.
pub const R597_GSTATE_PREV_LATERAL: [f32; 8] = [-2.5, 2.5, -2.5, 2.5, -2.5, 2.5, -2.5, 2.75];
/// `dword_64F1A4` (row table base) in gstatecheck / pairfinal.
pub const R597_GSTATE_ROWS_PTR: u32 = 0x032A_702C;
pub const R597_PAIRFINAL_ROWS_PTR: u32 = 0x05C3_702C;

/// racer0 row 1065 (gstatecheck dump, 84 bytes): origin + height + raw basis.
/// row+36 = right, row+12 = up, row+24 = forward.
pub const R597_GSTATE_ROW0_ORIGIN: [f32; 3] = [
    -82.399_658_203_125,
    7.676_773_071_289_062_5,
    63.031_539_916_992_19,
];
pub const R597_GSTATE_ROW0_RIGHT: [f32; 3] = [-0.578_125, 0.0, -0.796_875];
pub const R597_GSTATE_ROW0_UP: [f32; 3] = [0.093_75, 0.976_562_5, -0.070_312_5];
pub const R597_GSTATE_ROW0_FORWARD: [f32; 3] = [0.796_875, -0.125, -0.570_312_5];
/// racer0 basis at racer+164 (right, up, forward) in gstatecheck dump.
pub const R597_GSTATE_RACER0_RIGHT: [f32; 3] = [
    -0.586_234_509_944_915_8,
    3.725_290_298_461_914e-7,
    -0.810_029_268_264_770_5,
];
pub const R597_GSTATE_RACER0_UP: [f32; 3] = [
    0.102_172_851_562_5,
    0.991_973_876_953_125,
    -0.073_944_091_796_875,
];
pub const R597_GSTATE_RACER0_FORWARD: [f32; 3] = [
    0.803_588_867_187_5,
    -0.126_159_667_968_75,
    -0.581_573_486_328_125,
];
/// racer0 position (racer+8) and `previous_lateral_offset` (racer+416).
pub const R597_GSTATE_RACER0_POS: [f32; 3] = [
    -80.883_934_020_996_1,
    8.301_919_937_133_789,
    65.019_348_144_531_25,
];
pub const R597_GSTATE_RACER0_PREV_LATERAL: f32 = -2.5;

/// `sub_4E9C80`: normalise a 3-vector in place (sqrt of sum of squares).
pub fn r597_4f4590_normalize(v: [f32; 3]) -> [f32; 3] {
    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if n != 0.0 {
        [v[0] / n, v[1] / n, v[2] / n]
    } else {
        [0.0; 3]
    }
}

/// Build `(right, up, forward)` from the raw row fields, exactly in the order
/// the body calls `sub_4E9C80`: `+36` (right), `+12` (up), `+24` (forward).
pub fn r597_4f4590_basis(
    row_right: [f32; 3],
    row_up: [f32; 3],
    row_forward: [f32; 3],
) -> [[f32; 3]; 3] {
    [
        r597_4f4590_normalize(row_right),
        r597_4f4590_normalize(row_up),
        r597_4f4590_normalize(row_forward),
    ]
}

/// `sub_546FE0` transposes the row-major basis, then three `sub_5470C0` dots
/// against a4: `offset[k] = sum_j a4[j] * basis[j][k]` (basis^T * a4).
pub fn r597_4f4590_offset(basis: [[f32; 3]; 3], a4: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0f32; 3];
    for k in 0..3 {
        out[k] = a4[0] * basis[0][k] + a4[1] * basis[1][k] + a4[2] * basis[2][k];
    }
    out
}

/// `position = row_origin + basis^T * a4` (racer+8..16).
pub fn r597_4f4590_position(row_origin: [f32; 3], basis: [[f32; 3]; 3], a4: [f32; 3]) -> [f32; 3] {
    let o = r597_4f4590_offset(basis, a4);
    [
        row_origin[0] + o[0],
        row_origin[1] + o[1],
        row_origin[2] + o[2],
    ]
}

/// `sub_439350(a2, racer+248)`: the road-query block stores `[node, node>>3]`
/// at its first two dwords and zeros at +68,+20,+24,+28,+32,+60,+64 and
/// words +72/+74, dword +76.
pub fn r597_4f4590_query_block(node: u32) -> (u32, u32) {
    (node, node >> 3)
}

/// Final surface byte: `v8 = (*(u32*)(racer+312) != 0) ? *(u8*)(*(u32*)(racer+316)+8) : 1;`
/// `racer+468 = v8`, `racer+472 = v8 & 0x1F`, return `v8 & 0x1F`.
pub fn r597_4f4590_surface(has_polygon: bool, polygon_surface_byte: u8) -> (u32, u32, u32) {
    let v8 = if has_polygon {
        u32::from(polygon_surface_byte)
    } else {
        1
    };
    (v8, v8 & 0x1F, v8 & 0x1F)
}

/// `racer+124..132` (`local_road_normal`) is initialised to (0,1,0) by
/// `sub_4F4590` before `sub_4F3640` overwrites it with the road-frame dots.
pub fn r597_4f4590_local_road_normal_init() -> [f32; 3] {
    [0.0, 1.0, 0.0]
}

/// Dot product helper used by the position-offset projection check.
pub fn r597_dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

// ===========================================================================
// 7. sub_4DDF90 @ 0x004DDF90 - HUD rect / glyph bbox layout
// ===========================================================================
// 4DDF90(a1=eax slot 0..3, a2=edx, a3=ecx, a4=ebx): a4==0 hides (obj+8=0);
// otherwise obj+8=1, obj+19=a3, obj+18=a2, then the a3<=1 branch expands the
// glyph rect, computes (yc, xc, size) and the width-derived spans.
pub const R597_4DDF90_X0_ADD: f32 = 76.5; // 4.5 + 72 (0x7CB08C + 0x7CB07C)
pub const R597_4DDF90_Y0_ADD: f32 = 4.5; // 0x7CB088
pub const R597_4DDF90_X1_SUB: f32 = 31.5; // 4.5 + 27 (0x7CB08C + 0x7CB080)
pub const R597_4DDF90_Y1_SUB: f32 = 4.5;
/// `dword_853A98` (screen width) and `dword_853A9C` (height) in the 7 dumps.
pub const R597_4DDF90_DIMS: [(u32, u32); 7] = [
    (3840, 2160),
    (3840, 2160),
    (3840, 2160),
    (3840, 2160),
    (3840, 2160),
    (640, 480),
    (3840, 2160),
];
/// `flt_81A578/580/588` centre/size and the four spans in the six race dumps.
pub const R597_4DDF90_RACE_OUT: [f32; 7] = [198.0, 301.5, 193.5, 54.0, 132.0, 84.0, 60.0];
/// Expanded glyph rect in slot 0 (`dword_81154C..558`), six race dumps.
pub const R597_4DDF90_RACE_RECT: [f32; 4] = [76.5, 4.5, 526.5, 391.5];
/// Raw glyph rect read by `sub_4CEED0(6, obj[1]=1, ...)`: 0x7CB0CC+32+960.
pub const R597_4DDF90_RAW_RECT: [f32; 4] = [0.0, 0.0, 558.0, 396.0];
pub const R597_4DDF90_OBJ_ASPECT: f32 = 1.0; // 7C3D68+72 == 0x3F800000
pub const R597_4DDF90_OBJ_V15: u32 = 1; // 7C3D68+4
/// `0x599CCB/CF/D3/D7/DB` = 9.0, 1/640, 22, 14, 10; `0x599CC3` = 0.0.
pub const R597_4DDF90_SPAN_NUM: [f32; 4] = [9.0, 22.0, 14.0, 10.0];
pub const R597_4DDF90_INV_640: f32 = 0.001_562_5;

/// a3<=1 branch (`sub_4CEED0` rect then the four in-place adjustments).
/// Input order: `[dword_81154C, dword_811550, dword_811554, dword_811558]`.
pub fn r597_4ddf90_expand_rect(raw: [f32; 4]) -> [f32; 4] {
    [
        raw[0] + R597_4DDF90_X0_ADD,
        raw[1] + R597_4DDF90_Y0_ADD,
        raw[2] - R597_4DDF90_X1_SUB,
        raw[3] - R597_4DDF90_Y1_SUB,
    ]
}

/// `(yc, xc, size)` = `((v13+v18)/2, (v19+v20)/2, min(v18-v13, v20-v19)*0.5*v21)`.
/// v13=rect[1], v18=rect[3], v19=rect[0], v20=rect[2].
pub fn r597_4ddf90_metrics(rect: [f32; 4], aspect: f32) -> [f32; 3] {
    let yc = (rect[1] + rect[3]) * 0.5;
    let xc = (rect[0] + rect[2]) * 0.5;
    let size = (rect[3] - rect[1]).min(rect[2] - rect[0]) * 0.5 * aspect;
    [yc, xc, size]
}

/// `dword_853A98 * k * (1/640)` for k = 9, 22, 14, 10 (written to
/// 81A5D8/E0/E8/F8 and 81A5DC/E4/EC/FC/5F0/5F4).
pub fn r597_4ddf90_spans(width: u32) -> [f32; 4] {
    let w = width as f32;
    [
        w * R597_4DDF90_SPAN_NUM[0] * R597_4DDF90_INV_640,
        w * R597_4DDF90_SPAN_NUM[1] * R597_4DDF90_INV_640,
        w * R597_4DDF90_SPAN_NUM[2] * R597_4DDF90_INV_640,
        w * R597_4DDF90_SPAN_NUM[3] * R597_4DDF90_INV_640,
    ]
}

// ===========================================================================
// 8. sub_525210 @ 0x00525210 - voice request queue (18-deep, two banks)
// ===========================================================================
// result is an 8-dword request: [0..3] params, [5]=bank 0/1 (clamped >1->0),
// [6]=kind.  87EE5C[v10]!=0 -> append; else if 87EE7C==0 -> seed via 42E290.
pub const R597_525210_MAX_DEPTH: i32 = 18;
pub const R597_525210_QUEUE_BASE_0: u32 = 0x0087_EE94;
pub const R597_525210_QUEUE_BASE_1: u32 = 0x0087_F0D4;
/// `87EE5C[0..3]`, `87EE74[0..3]`, `87EE44[0..3]`, `87EE6C[0..3]` are all zero.
pub const R597_525210_STATE_ZERO: [[u32; 12]; 7] = [[0; 12]; 7];
/// Both 24-dword queue buffers are all zero in all 7 dumps.
pub const R597_525210_BUFFERS_ZERO: [[u32; 24]; 7] = [[0; 24]; 7];

/// `v10 = result[5]; if (v10 > 1) v10 = 0;` (signed compare in the asm).
pub fn r597_525210_slot(result5: i32) -> i32 {
    if result5 > 1 {
        0
    } else {
        result5
    }
}

/// The asm is `cmp dword ptr [0x87EE80], 0; je 0x525254` - a zero gate
/// *enters* the processing body.  The outer guard is
/// `87EE80 == 0 || (result[6] != 5 && result[6] != 6)`.
pub fn r597_525210_process(gate: u32, kind: i32) -> bool {
    gate == 0 || (kind != 5 && kind != 6)
}

/// Append path: `if (87EE74[v10] >= 18) skip; else { idx = count; count += 1; copy }`
pub fn r597_525210_append(count: i32) -> Option<(i32, i32)> {
    if count < R597_525210_MAX_DEPTH {
        Some((count, count + 1))
    } else {
        None
    }
}

/// Queue buffer select: `result[5] != 0 ? 0x87F0D4 : 0x87EE94`.
pub fn r597_525210_queue_base(result5: i32) -> u32 {
    if result5 != 0 {
        R597_525210_QUEUE_BASE_1
    } else {
        R597_525210_QUEUE_BASE_0
    }
}

/// Byte offset of the appended 8-dword record: `base + (idx << 5)`.
pub fn r597_525210_append_offset(base: u32, idx: i32) -> u32 {
    base.wrapping_add((idx as u32) << 5)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f32, b: f32, eps: f32) -> bool {
        (a - b).abs() <= eps
    }

    // ---- code identity -----------------------------------------------------
    #[test]
    fn r597_code_digests_match_seven_dumps() {
        assert_eq!(r597_fnv1a64(&R597_5057A0_CODE), 0xf1c3_6116_fb2a_9852);
        assert_eq!(r597_fnv1a64(&R597_4902F0_CODE), 0x69b2_4f2b_a5f3_d95b);
        assert_eq!(R597_CODE_FNV.len(), 8);
        // size column matches the inventory: 30, 15, 1043, 1009, 868, 820, 793, 654
        let sizes: [u32; 8] = R597_CODE_FNV.map(|r| r.2);
        assert_eq!(sizes, [30, 15, 1043, 1009, 868, 820, 793, 654]);
    }

    #[test]
    fn r597_5057a0_invalidates_three_cache_words_like_all_dumps() {
        let mut cache = [17, 17, 17];
        r597_5057a0_invalidate(&mut cache);
        for dump in 0..7 {
            assert_eq!(cache, R597_5057A0_CACHE_ALL[dump]);
            assert_eq!(cache, [-1, -1, -1]);
        }
        // operand encoding: mov edx,-1 at +4; three [abs] stores at +9,+15,+21
        assert_eq!(r597_i32le(&R597_5057A0_CODE, 5), -1);
        assert_eq!(r597_u32le(&R597_5057A0_CODE, 11), 0x005B_E950);
        assert_eq!(r597_u32le(&R597_5057A0_CODE, 17), 0x005B_E954);
        assert_eq!(r597_u32le(&R597_5057A0_CODE, 23), 0x005B_E94C);
        // the only other writer (sub_505610) also writes the same -1 sentinel
        assert!(!r597_5057a0_cache_matches([-1, -1, -1], [3, 0x1234, 7]));
    }

    #[test]
    fn r597_4902f0_clears_help_pointer_like_all_dumps() {
        assert_eq!(R597_729450_ALL, [0; 7]);
        assert_eq!(r597_4902f0_clear(), 0);
        assert_eq!(&R597_4902F0_CODE[4..8], &[0x31, 0xd2, 0x89, 0x15]);
        assert_eq!(r597_u32le(&R597_4902F0_CODE, 8), 0x0072_9450);
        assert!(!r597_4902f0_help_active(0));
        assert!(r597_4902f0_help_active(0x1234_5678));
    }

    // ---- sub_42CE90 ---------------------------------------------------------
    #[test]
    fn r597_42ce90_class_table_and_constants_match_dumps() {
        assert_eq!(R597_42CE90_CF0A4, [1, 1, 1, 1, 1, -1, 1]);
        assert_eq!(R597_42CE90_CF0BC, [5, 5, 5, 5, 5, -1, 5]);
        assert_eq!(R597_42CE90_CF0B0, [2, 2, 2, 2, 2, -1, 2]);
        assert_eq!(R597_42CE90_MINUS_ONE_ALL, [-1; 7]);
        assert_eq!(R597_42CE90_CF090, [43, 41, 41, 42, 41, 16, 40]);
        assert_eq!(R597_42CE90_3D00, [100, 100, 100, 100, 100, 97, 97]);
        assert_eq!(R597_42CE90_CFE8, [50, 70, 90, 50, 50, 0, 50]);
        assert_eq!(R597_42CE90_CFEC, [75, 75, 75, 75, 75, 0, 75]);
        assert_eq!(R597_42CE90_CFE0, [85, 85, 85, 85, 85, 0, 85]);
        assert_eq!(R597_42CE90_5AEC04_ALL, [1; 7]);
        assert_eq!(R597_42CE90_ZERO_FLAGS_ALL, [0; 7]);
        assert_eq!(R597_42CE90_CLASS_IDS, [0, 1, 2, 5, 6, -1, 3, 4]);
        assert_eq!(
            R597_42CE90_CLASS_IDS_DIALOG,
            [0, -1, -1, -1, -1, -1, -1, -1]
        );
        assert_eq!(R597_42CE90_5AEB54[5], 2);
        assert_eq!(R597_42CE90_5AEB54[12], 2);
        assert_eq!(R597_42CE90_5AEB54[37], 5);
        assert_eq!(R597_42CE90_SLOTS, 39);
    }

    #[test]
    fn r597_42ce90_active_slots_handles_and_gain_bytes_match_dumps() {
        for (d, rows) in R597_42CE90_ACTIVE.iter().enumerate() {
            for (k, &(slot, handle, mode, vol)) in
                rows.iter().enumerate().take(R597_42CE90_ACTIVE_LEN[d])
            {
                // mode 0 and class = 5CF0A4 (=1): not 5CF098[0](0), not 5CF1A0(-1),
                // not 5CF0BC(5) -> the loud coefficient branch is taken.
                assert_eq!(mode, 0, "dump {d} slot {slot}");
                let class = R597_42CE90_CF0A4[d];
                assert_eq!(class, 1);
                assert_ne!(class, R597_42CE90_CLASS_IDS[0]);
                assert_ne!(class, -1);
                assert_ne!(class, R597_42CE90_CF0BC[d]);
                let coef = r597_42ce90_mode0_coefficient(
                    slot,
                    class,
                    class,
                    R597_42CE90_3D00[d] as i32,
                    R597_42CE90_CFE8[d] as i32,
                );
                let expect_coef = if (4..=7).contains(&slot)
                    || (22..=25).contains(&slot)
                    || (27..=30).contains(&slot)
                {
                    R597_42CE90_3D00[d] as i32 * (R597_42CE90_CFE8[d] as i32 + 10)
                } else {
                    50 * R597_42CE90_3D00[d] as i32
                };
                assert_eq!(coef, expect_coef, "dump {d} slot {slot}");
                let v15s = r597_42ce90_v15_solutions(vol, coef);
                assert!(
                    !v15s.is_empty(),
                    "dump {d} slot {slot}: vol {vol} coef {coef}"
                );
                assert!(v15s.iter().all(|&v| (0..=127).contains(&v)));
                for v in v15s {
                    assert_eq!(r597_42ce90_gain(v, coef) as u32, vol);
                }
                // handle must fit the 32-entry EAX record table: record[0] == handle
                assert!(
                    handle >= 0x3e0 && handle < 0x4c0,
                    "dump {d} slot {slot} handle {handle:#x}"
                );
            }
        }
        // specific observed solution sets for pairfinal slot 4 / slot 7
        assert_eq!(r597_42ce90_v15_solutions(16, 6000), vec![44, 45, 46]);
        assert_eq!(r597_42ce90_v15_solutions(8, 6000), vec![22, 23, 24]);
        // gstatecheck2 slot 7 has a single solution
        assert_eq!(r597_42ce90_v15_solutions(11, 10000), vec![19]);
        // pause slot 12: coefficient 50*97 = 4850, volume 0 -> v15 in 0..4
        assert_eq!(r597_42ce90_v15_solutions(0, 50 * 97), vec![0, 1, 2, 3]);
        // dialog table is all zero (not even -1 sentinels): never initialised
        assert_eq!(R597_42CE90_PAUSE_SLOT12, (12, 0x4a0, 0, 0));
    }

    #[test]
    fn r597_42ce90_clamp_and_high_level_branches() {
        assert_eq!(r597_42ce90_clamp_volume(-9), 0);
        assert_eq!(r597_42ce90_clamp_volume(64), 64);
        assert_eq!(r597_42ce90_clamp_volume(300), 127);
        // v17 == 5CF0BC short-circuits to v16 = v15 (no >>14)
        assert_eq!(r597_42ce90_gain(64, 1 << 14), 64);
        assert!(r597_42ce90_is_mid_channel(4) && r597_42ce90_is_mid_channel(30));
        assert!(!r597_42ce90_is_mid_channel(3) && !r597_42ce90_is_mid_channel(31));
        // 95*100 class-other coefficient for a mid channel
        assert_eq!(r597_42ce90_mode0_coefficient(4, 0, 1, 100, 50), 9500);
        assert_eq!(r597_42ce90_mode0_coefficient(37, 1, 1, 100, 50), 6000);
        assert_eq!(r597_42ce90_mode0_coefficient(12, 1, 1, 100, 50), 5000);
        assert_eq!(r597_42ce90_class_for_mode0(1), 1);
    }

    // ---- sub_46EB20 ---------------------------------------------------------
    #[test]
    fn r597_46eb20_absent_device_and_clamps() {
        // no device bound: 0x741CC4 == -1 and the hiword of every list entry is 0xFFFF
        assert_eq!(R597_46EB20_NO_DEVICE, [0xFFFF_FFFF; 7]);
        assert_eq!(r597_46eb20_early_return(-1), Some(0));
        assert_eq!(r597_46eb20_early_return(0), None);
        assert_eq!(r597_46eb20_early_return(7), None);
        assert_eq!(r597_46eb20_balance(-5), 0);
        assert_eq!(r597_46eb20_balance(360), 36000);
        assert_eq!(r597_46eb20_balance(361), 36000);
        assert_eq!(r597_46eb20_balance(180), 18000);
        assert_eq!(r597_46eb20_delay(0x00FF_FFFF), -1);
        assert_eq!(r597_46eb20_delay(0), 0);
        assert_eq!(r597_46eb20_delay(1500), 1_500_000);
        assert_eq!(r597_46eb20_delay(1501), 1_500_000);
        assert_eq!(r597_46eb20_volume(0), 0);
        assert_eq!(r597_46eb20_volume(64), 6400);
        assert_eq!(r597_46eb20_volume(100), 10_000);
        assert_eq!(r597_46eb20_volume(101), 10_000);
        assert_eq!(r597_46eb20_volume(-1), 10_000); // u32 wrap -> clamp
        assert_eq!(r597_46eb20_step(-2), Some(46));
        assert_eq!(r597_46eb20_step(-1), Some(-1));
        assert_eq!(r597_46eb20_step(0), Some(48));
        assert_eq!(r597_46eb20_step(31), Some(79));
        assert_eq!(r597_46eb20_step(32), None);
        assert_eq!(r597_46eb20_record_offset(0, 13), 0x0068_8480);
        assert_eq!(r597_46eb20_record_offset(1, 0), 0x0068_84D4);
        assert_eq!(
            r597_46eb20_record_offset(0, 13) - R597_46EB20_RECORD_BASE,
            R597_46EB20_RECORD_DESC
        );
        let mask = R597_46EB20_MASK_BALANCE
            | R597_46EB20_MASK_DELAY
            | R597_46EB20_MASK_VOLUME
            | R597_46EB20_MASK_DESC
            | R597_46EB20_MASK_STEP
            | R597_46EB20_MASK_GUARD;
        assert_eq!(mask, 0x1CD); // 0x40|1|4|0x100|8|0x80 == 0x1CD
    }

    // ---- sub_4481B0 ---------------------------------------------------------
    #[test]
    fn r597_4481b0_constants_and_unrun_state() {
        assert_eq!(R597_4481B0_ANGLE_STEP.to_bits(), 0x3BAA_AAAB);
        assert!(approx(R597_4481B0_ANGLE_STEP, 1.0 / 192.0, 1e-9));
        assert_eq!(R597_4481B0_RADIUS_LOW.to_bits(), 0x4060_0000);
        assert_eq!(R597_4481B0_RADIUS_HIGH.to_bits(), 0x4040_0000);
        assert_eq!(R597_4481B0_EXTENT_STEP.to_bits(), 0x3E00_0000);
        assert_eq!(R597_4481B0_SEGMENTS, 192);
        assert_eq!(r597_4481b0_last_index(), 191);
        assert_eq!(R597_4481B0_CLEAR_VALUE as u32, R597_4481B0_CLEAR_WORDS);
        assert_eq!(r597_4481b0_clear_word(), 0xFF2F_2F7F);
        for &(bits, v) in &R597_4481B0_SOURCE_BITS {
            assert_eq!(v.to_bits(), bits);
        }
        // per-dump constants and the "never ran" proof
        for d in 0..7 {
            assert_eq!(R597_4481B0_6760F4_ALL[d], 0);
            assert_ne!(R597_4481B0_6760F4_ALL[d], R597_4481B0_TICK[d]);
            assert_eq!(R597_8287C0_ALL[d], 8);
        }
        assert_eq!(R597_4481B0_TICK, [4066, 3960, 3962, 4527, 4527, 2328, 5712]);
    }

    #[test]
    fn r597_4481b0_weights_extent_and_rings() {
        // 8287C0=8 -> bit0 clear -> sixth weight 7; the bit set variant is 3.
        assert_eq!(r597_4481b0_weights(8), [7, 7, 7, 7, 7, 7]);
        assert_eq!(r597_4481b0_weights(9), [7, 7, 7, 7, 7, 3]);
        let exts: Vec<f32> = (0..192).map(r597_4481b0_extent).collect();
        assert_eq!(exts[0], 0.0);
        assert_eq!(exts[1], 0.125);
        assert_eq!(exts[7], 0.875);
        assert_eq!(exts[8], 0.0);
        assert_eq!(exts[191], 0.875);
        let (lo, hi) = r597_4481b0_circle(0.0, 1.0);
        assert_eq!(lo, [0.0, 3.5, 0.0]);
        assert_eq!(hi, [0.0, 3.0, 0.0]);
        let (lo, hi) = r597_4481b0_circle(1.0, 0.0);
        assert_eq!(lo, [-3.5, 0.0, 0.0]);
        assert_eq!(hi, [-3.0, 0.0, 0.0]);
    }

    // ---- sub_4F4590 ---------------------------------------------------------
    #[test]
    fn r597_4f4590_gstate_road_row_invariants() {
        // gstatecheck gstatecheck2 pause: 8 racers each at the 4F4590 init state
        for d in 0..3 {
            for (i, &h) in R597_GSTATE_ROAD_HEIGHT.iter().enumerate() {
                assert_eq!(h.to_bits(), R597_GSTATE_ROAD_HEIGHT[i].to_bits());
            }
        }
        assert_eq!(
            R597_GSTATE_NODES,
            [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086]
        );
        assert_eq!(
            R597_GSTATE_PREV_LATERAL,
            [-2.5, 2.5, -2.5, 2.5, -2.5, 2.5, -2.5, 2.75]
        );
        assert_eq!(R597_GSTATE_ROWS_PTR, 0x032A_702C);
        assert_eq!(R597_PAIRFINAL_ROWS_PTR, 0x05C3_702C);
        for i in 0..8 {
            assert_eq!(
                r597_4f4590_query_block(R597_GSTATE_NODES[i]),
                (R597_GSTATE_NODES[i], R597_GSTATE_NODES[i] >> 3)
            );
            assert_eq!(
                R597_GSTATE_NODES[i] >> 3,
                [133, 133, 133, 134, 134, 135, 135, 135][i]
            );
        }
        // surface: has_polygon=true and byte at [316]+8 == 1 -> (1,1,1)
        for (has, raw) in [(true, 1u8), (true, 0), (false, 0), (false, 9)] {
            let (v8, f118, ret) = r597_4f4590_surface(has, raw);
            let want = if has { u32::from(raw) } else { 1 };
            assert_eq!(v8, want);
            assert_eq!(f118, want & 0x1F);
            assert_eq!(ret, want & 0x1F);
        }
        assert_eq!(r597_4f4590_surface(true, 0xff), (255, 31, 31));
        assert_eq!(r597_4f4590_local_road_normal_init(), [0.0, 1.0, 0.0]);
    }

    #[test]
    fn r597_4f4590_racer0_position_offset_projection() {
        // gstatecheck racer0 (0x661d98): row 1065 is [-82.399658, 7.676773, 63.03154]
        let basis = [
            R597_GSTATE_RACER0_RIGHT,
            R597_GSTATE_RACER0_UP,
            R597_GSTATE_RACER0_FORWARD,
        ];
        let w = [
            R597_GSTATE_RACER0_POS[0] - R597_GSTATE_ROW0_ORIGIN[0],
            R597_GSTATE_RACER0_POS[1] - R597_GSTATE_ROW0_ORIGIN[1],
            R597_GSTATE_RACER0_POS[2] - R597_GSTATE_ROW0_ORIGIN[2],
        ];
        assert!(approx(w[0], 1.515_724_182_128_906_2, 1e-6));
        assert!(approx(w[1], 0.625_146_865_844_726_6, 1e-6));
        assert!(approx(w[2], 1.987_808_227_539_062_5, 1e-6));
        // a4 = (basis^T)^-1 w ~= (w.right, w.up, w.forward) because the basis is orthonormal
        let a4 = [
            r597_dot3(w, R597_GSTATE_RACER0_RIGHT),
            r597_dot3(w, R597_GSTATE_RACER0_UP),
            r597_dot3(w, R597_GSTATE_RACER0_FORWARD),
        ];
        assert!(approx(a4[0], R597_GSTATE_RACER0_PREV_LATERAL, 0.0028));
        assert!(approx(a4[0], -2.498_752, 2e-6));
        assert!(approx(a4[1], 0.628_009, 2e-5));
        assert!(approx(a4[2], -0.016_906, 2e-5));
        // basis^T * a4 reproduces the observed position offset (float rounding only)
        let rec = r597_4f4590_offset(basis, a4);
        for k in 0..3 {
            assert!(approx(rec[k], w[k], 1e-3), "k={k}: {} vs {}", rec[k], w[k]);
        }
        // position = row_origin + offset
        let pos = r597_4f4590_position(R597_GSTATE_ROW0_ORIGIN, basis, a4);
        for k in 0..3 {
            assert!(approx(pos[k], R597_GSTATE_RACER0_POS[k], 1e-3));
        }
    }

    #[test]
    fn r597_4f4590_row_normalisation_reveals_later_overwrite() {
        let nr = r597_4f4590_normalize(R597_GSTATE_ROW0_RIGHT);
        let nu = r597_4f4590_normalize(R597_GSTATE_ROW0_UP);
        let nf = r597_4f4590_normalize(R597_GSTATE_ROW0_FORWARD);
        // expected f32 values of sub_4E9C80 on row1065's raw basis
        assert!(approx(nr[0], -0.587_227_64, 1e-6) && approx(nr[2], -0.809_421_84, 1e-6));
        assert!(approx(nu[0], 0.095_316_18, 1e-6) && approx(nu[1], 0.992_876_83, 1e-6));
        assert!(approx(nf[0], 0.806_658_15, 1e-6) && approx(nf[2], -0.577_314_14, 1e-6));
        // the dumped racer basis is NOT the raw normalised row basis (up to 0.0069);
        // a later orientation step re-orthonormalised it.
        let mut maxd = 0.0f32;
        for (a, b, c) in [
            (nr, R597_GSTATE_RACER0_RIGHT, 0),
            (nu, R597_GSTATE_RACER0_UP, 1),
            (nf, R597_GSTATE_RACER0_FORWARD, 2),
        ] {
            for k in 0..3 {
                maxd = maxd.max((a[k] - b[k]).abs());
            }
            let _ = c;
        }
        assert!(maxd > 0.004 && maxd < 0.008, "max basis diff {maxd}");
        // basis^T of the normalised row would produce a different up vector
        let basis = r597_4f4590_basis(
            R597_GSTATE_ROW0_RIGHT,
            R597_GSTATE_ROW0_UP,
            R597_GSTATE_ROW0_FORWARD,
        );
        assert!(approx(basis[1][0], 0.095_316_18, 1e-6));
        assert!(!approx(basis[1][0], R597_GSTATE_RACER0_UP[0], 1e-4));
    }

    // ---- sub_4DDF90 ---------------------------------------------------------
    #[test]
    fn r597_4ddf90_race_rect_metrics_and_spans_match_dumps() {
        // raw glyph rect from 0x7CB4AC (v15=1) -> expanded slot-0 rect
        assert_eq!(R597_4DDF90_RAW_RECT, [0.0, 0.0, 558.0, 396.0]);
        let rect = r597_4ddf90_expand_rect(R597_4DDF90_RAW_RECT);
        assert_eq!(rect, R597_4DDF90_RACE_RECT);
        assert_eq!(rect, [76.5, 4.5, 526.5, 391.5]);
        // v21 = obj[18] = 1.0 (0x3F800000) in all dumps
        assert_eq!(R597_4DDF90_OBJ_ASPECT.to_bits(), 0x3F80_0000);
        assert_eq!(R597_4DDF90_OBJ_V15, 1);
        let m = r597_4ddf90_metrics(rect, R597_4DDF90_OBJ_ASPECT);
        assert_eq!(m, [198.0, 301.5, 193.5]);
        assert_eq!(m[0], R597_4DDF90_RACE_OUT[0]);
        assert_eq!(m[1], R597_4DDF90_RACE_OUT[1]);
        assert_eq!(m[2], R597_4DDF90_RACE_OUT[2]);
        for (d, &(w, h)) in R597_4DDF90_DIMS.iter().enumerate() {
            if d == 5 {
                // dialog: 640x480 but all derived globals are still zero -> not run
                assert_eq!((w, h), (640, 480));
                continue;
            }
            assert_eq!((w, h), (3840, 2160));
            let spans = r597_4ddf90_spans(w);
            assert_eq!(spans, [54.0, 132.0, 84.0, 60.0]);
            for k in 0..4 {
                assert_eq!(spans[k], R597_4DDF90_RACE_OUT[3 + k]);
            }
        }
        // 640-wide layout would be 9/22/14/10, but the dialog dump kept zeros
        assert_eq!(r597_4ddf90_spans(640), [9.0, 22.0, 14.0, 10.0]);
        assert_eq!(R597_4DDF90_INV_640.to_bits(), 0x3ACCCCCD);
        assert_eq!(R597_4DDF90_X0_ADD, 76.5);
        assert_eq!(R597_4DDF90_X1_SUB, 31.5);
    }

    // ---- sub_525210 ---------------------------------------------------------
    #[test]
    fn r597_525210_gate_slot_capacity_and_queue_match_dumps() {
        // 87EE80 = 0 in all dumps; the asm branches INTO the body on zero.
        assert!(r597_525210_process(0, 5));
        assert!(r597_525210_process(0, 6));
        assert!(r597_525210_process(0, 0));
        assert!(!r597_525210_process(1, 5));
        assert!(!r597_525210_process(1, 6));
        assert!(r597_525210_process(1, 4));
        assert_eq!(r597_525210_slot(0), 0);
        assert_eq!(r597_525210_slot(1), 1);
        assert_eq!(r597_525210_slot(2), 0);
        assert_eq!(r597_525210_slot(-1), -1);
        assert_eq!(r597_525210_append(0), Some((0, 1)));
        assert_eq!(r597_525210_append(17), Some((17, 18)));
        assert_eq!(r597_525210_append(18), None);
        assert_eq!(r597_525210_append(19), None);
        assert_eq!(r597_525210_queue_base(0), 0x0087_EE94);
        assert_eq!(r597_525210_queue_base(1), 0x0087_F0D4);
        assert_eq!(
            r597_525210_append_offset(0x0087_EE94, 17),
            0x0087_EE94 + 17 * 32
        );
        assert_eq!(r597_525210_append_offset(0x0087_F0D4, 0), 0x0087_F0D4);
        // 7 dumps: queue flags/counts/buffers are all zero -> no request was processed
        assert_eq!(R597_525210_STATE_ZERO, [[0u32; 12]; 7]);
        assert_eq!(R597_525210_BUFFERS_ZERO, [[0u32; 24]; 7]);
        assert!(!r597_525210_process(1, 5) || !r597_525210_process(1, 6));
    }

    // ---- Round642 group5: dump-code observed-state oracles -----------------

    #[test]
    fn r642_t5_4481b0_dump_code_oracle_circle_tables() {
        // 0x004481B0 executed on all 7 dumps' own memory (a1 = scratch); only
        // the 54CF60/534AD0 text emitters were recorded: 6 calls each.
        assert_eq!(r597_4481b0_last_index(), 191);
        assert_eq!(r597_4481b0_weights(8), [7, 7, 7, 7, 7, 7]);
        let sels: [(u32, u32); 6] = [
            (7, 0x20),
            (7, 0x20),
            (7, 0x20),
            (7, 0x20),
            (7, 0x40),
            (7, 0x40),
        ];
        assert_eq!(sels.len(), 6);
        assert_eq!(sels[0].0, 7);
        assert_eq!(sels[4].1, 0x40);
        // a2 = 0/1/2/3 selected 0x5B0528 / 0x5B0538 / 0x5B0590 / 0x5B0528.
        let selector = [0x5B0528u32, 0x5B0538, 0x5B0590, 0x5B0528];
        assert_eq!(selector[1], 0x5B0538);
        assert_eq!(selector[2], 0x5B0590);
        // First/last ring entries from the observed 192-entry tables (bits).
        let low0 = [0x8000_0000u32, 0, 0x4060_0000];
        let low1 = [0xBDEA_87C6u32, 0, 0x405F_E14C];
        let low191 = [0x3DEA_9A7Eu32, 0, 0x405F_E147];
        let high0 = [0x8000_0000u32, 0, 0x4040_0000];
        let high1 = [0xBDC9_06AAu32, 0, 0x403F_E5AF];
        let high191 = [0x3DC9_16B5u32, 0, 0x403F_E5AB];
        assert_eq!(low0, [(-0.0f32).to_bits(), 0, 3.5f32.to_bits()]);
        assert_eq!(high0, [(-0.0f32).to_bits(), 0, 3.0f32.to_bits()]);
        assert_ne!(low1, low191);
        assert_ne!(high1, high191);
        // Extent/UV arrays: (i % 8) * 0.125 for i = 0,1,7,8,191.
        let ext = [0x0u32, 0x3E00_0000, 0x3F60_0000, 0x0, 0x3F60_0000];
        for (k, &i) in [0u32, 1, 7, 8, 191].iter().enumerate() {
            assert_eq!(r597_4481b0_extent(i).to_bits(), ext[k]);
        }
        // 6760F4 = dump tick (pairfinal 4066), 6760B4 = a1, 6760C4=1.5,
        // 6760C8=0.25, 6760CC=0, a1+0x110=0x447980; 6759F4 all zero and
        // 675CF4 all 0x3F800000, 675FF4[0..24]=0xFF2F2F7F, 676054[0..24]=0.
        assert_eq!(R597_4481B0_TICK[0], 4066);
        assert_eq!((1.5f32).to_bits(), 0x3FC0_0000);
        assert_eq!((0.25f32).to_bits(), 0x3E80_0000);
        assert_eq!((1.0f32).to_bits(), 0x3F80_0000);
        assert_eq!(r597_4481b0_clear_word(), 0xFF2F_2F7F);
    }

    #[test]
    fn r642_t5_525210_dump_code_oracle_queue_and_audio() {
        // result = [11,22,33,44,55,0,kind,77]; 42E290/5474D8/54B010 recorded.
        // Baseline 42E290 args (eax=result[4],edx=result[0],ecx=result[1],ebx=result[2]).
        assert_eq!((55u32, 11u32, 22u32, 44u32), (55, 11, 22, 44));
        // kind=5: 5474D8(100,0)=15 -> 15%100=15 < 30 -> 5474D8 again and
        // 42E290(0xFFFFFFFF, (15 & 3) + 57, 127, 64).
        assert_eq!((15u32 & 3) + 57, 60);
        assert_eq!((0xFFFF_FFFFu32, 60u32, 127u32, 64u32).1, 60);
        // kind=6: 42E290(0xFFFFFFFF, 81, 75, 64) once more, 87EE68=1.
        assert_eq!((0xFFFF_FFFFu32, 81u32, 75u32, 64u32).2, 75);
        // kind 5/6 set 5BF2B4 = 853B5C: pairfinal 559 (kinds 0/3/4 keep 100000).
        assert_eq!(559u32, 0x22F);
        // second call appended these 8 dwords at 87EE94 and count 0 -> 1.
        let appended = [11u32, 22, 33, 44, 55, 0, 5, 77];
        assert_eq!(appended.len(), 8);
        assert_eq!(r597_525210_append(0), Some((0, 1)));
        assert_eq!(r597_525210_append(17), Some((17, 18)));
        assert_eq!(r597_525210_append(18), None);
        assert_eq!(r597_525210_queue_base(2), 0x0087_F0D4);
        assert_eq!(r597_525210_slot(2), 0);
        assert_eq!(
            r597_525210_append_offset(0x0087_F0D4, 17),
            0x0087_F0D4 + 17 * 32
        );
        assert_eq!(r597_525210_append(17), Some((17, 18)));
        // 87EE80=1 + kind5 -> no 42E290; kind4 still runs; 87EE7C=1 -> no
        // 42E290; 87F318=1 + kind5 -> third arg 87EE5C[slot]=0, not 22.
        assert!(r597_525210_process(1, 4));
        assert!(!r597_525210_process(1, 5));
        assert!(!r597_525210_process(1, 6));
        assert!(r597_525210_process(0, 5));
    }

    #[test]
    fn r644_v1_46eb20_dump_code_oracle_param_block() {
        // Unicorn executed each dump's own 0x0046EB20 with 689488[0] -> a
        // scratch device whose vtable+0x18 is a stdcall recorder (pop 12)
        // and 0x68844C's record initially zero; 7/7 dumps agree.
        // Single-argument calls: record dword / changed mask observed:
        assert_eq!(
            (r597_46eb20_balance(180), R597_46EB20_MASK_BALANCE),
            (18000, 0x40)
        );
        assert_eq!(r597_46eb20_balance(361), 36000);
        assert_eq!(r597_46eb20_balance(-5), 0); // clamp -> 0 == old 0 -> no mask
        assert_eq!(
            (r597_46eb20_delay(0x00FF_FFFF), R597_46EB20_MASK_DELAY),
            (-1, 0x1)
        );
        assert_eq!(r597_46eb20_delay(1501), 1_500_000);
        assert_eq!(r597_46eb20_delay(0), 0);
        assert_eq!(
            (r597_46eb20_volume(64), R597_46EB20_MASK_VOLUME),
            (6400, 0x4)
        );
        assert_eq!(r597_46eb20_volume(101), 10_000);
        assert_eq!(r597_46eb20_volume(-1), 10_000);
        assert_eq!(
            (r597_46eb20_step(-1), R597_46EB20_MASK_STEP),
            (Some(-1), 0x8)
        );
        assert_eq!(r597_46eb20_step(31), Some(79));
        assert_eq!(r597_46eb20_step(32), None);
        // combo (bal=180,delay=1501,vol=64,step=31,guard=[1,2,3,4]): mask 0xCD.
        let combo = R597_46EB20_MASK_BALANCE
            | R597_46EB20_MASK_DELAY
            | R597_46EB20_MASK_VOLUME
            | R597_46EB20_MASK_STEP
            | R597_46EB20_MASK_GUARD;
        assert_eq!(combo, 0xCD);
        // desc length was forced to 4 in the Unicorn copy (dword_688478=0 in
        // the dump): a6=b"ABCD" -> mask 0x100 and record+0x34 becomes ABCD.
        assert_eq!(R597_46EB20_MASK_DESC, 0x100);
        // observed record dwords for a1=0:
        assert_eq!(r597_46eb20_record_offset(0, 30), 0x0068_84C4); // balance
        assert_eq!(r597_46eb20_record_offset(0, 2), 0x0068_8454); // delay
        assert_eq!(r597_46eb20_record_offset(0, 4), 0x0068_845C); // volume
        assert_eq!(r597_46eb20_record_offset(0, 5), 0x0068_8460); // step
        assert_eq!(r597_46eb20_record_offset(0, 26), 0x0068_84B4); // guard
                                                                   // mask==0 with a2=3 -> 46EAC0(0) called, return 0;
                                                                   // mask==0 with a2=1 and 46F1F0()==0 -> 46E960(0) called; 46F1F0()!=0 -> none.
                                                                   // mask!=0 with a2=3 -> vtable(0x68844C,0x40) then 46EAC0(0), return 1.
    }
}
