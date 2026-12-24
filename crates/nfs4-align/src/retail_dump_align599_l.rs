//! Round 599 batch L — dump-number alignment for eight remaining `analysis_only`
//! functions.
//!
//! Every number below was read (read-only) out of seven sparse full-process dumps
//! through their own `*.full.bin.ranges.json` sidecars:
//!
//!   pairfinal, gstatecheck, gstatecheck2, inputlive, inputlive2,
//!   R594-A dialog_snapshot, R595-C pause_snapshot
//!
//! No image, screenshot, MAE or SSIM value is used anywhere.  The seven images
//! pin the same 47/46/38/29/15/8/3/2632-byte code bodies at the eight VAs.
//!
//! Functions covered
//! -----------------
//! * `sub_526130` @ 0x00526130 (47 B, 6 callers, audio gate).  All seven dumps
//!   have `dword_87F338 == 0`, so only the "disabled, return incoming EAX"
//!   path is observable.  The enabled path (flag `87F348 = 1`, `sub_526020`,
//!   `sub_41F4C0(100, dword_7C3CF0, ecx)`) comes from the decompilation only.
//! * `sub_4C0410` @ 0x004C0410 (46 B, 6 callers, game controller).  All seven
//!   dumps have `dword_741CC4 == -1`: the gate is closed; the three stores
//!   (`741D64/741D6C/741D60`) are skipped and stay 0.
//! * `sub_55B040` @ 0x0055B040 (38 B, 6 callers).  Both gates are non-zero in
//!   all seven dumps, so the predicted return value is 1.
//! * `sub_486E90` @ 0x00486E90 (29 B, 6 callers).  `dword_729284 == 0` only in
//!   the dialog dump.  There the six objects referenced by 0x5B7654..0x5B76E0
//!   (fields +0x5C of the six debug descriptors) all have byte +0x59 == 1.
//!   In the six other dumps the gate is 1 and the bytes stay 0.  This is a
//!   directly observed write side effect, not merely a static reading.
//! * `sub_510A00` @ 0x00510A00 (15 B, 6 callers).  `dword_828FD0` is an arena
//!   base and `dword_828FD8` its 32-aligned bump cursor; `dword_828FD4` is the
//!   0x7FFF9C limit.  All seven snapshots are mid-frame (cursor > base), so the
//!   copy itself is not observed; the arena invariants are checked numerically.
//! * `sub_5699A8` @ 0x005699A8 (8 B, 6 callers).  This is the printf-family
//!   "unget a character" thunk: `ebx = edx; call [ebx+4]`.  The pairfinal and
//!   pause stacks hold a live vsscanf stream object at 0x198BCC whose +4 slot
//!   is `uncget_string_` (0x54D9EC, bytes FF 4A 08 C3 = dec [edx+8]; ret).
//! * `sub_56E170` @ 0x0056E170 (3 B, 6 callers).  Plain getter `mov eax,[eax]`.
//!   No live connection/queue object was found in the snapshots, so only the
//!   code hash and the model are pinned (partial).
//! * `sub_532920` @ 0x00532920 (2632 B, 5 callers, text/font glyph renderer).
//!   The runtime `_THRASH_about@0` descriptor is located in all seven dumps:
//!   signature 0x44334438, size 208, version 115, caps 0x121,
//!   min texture 8x8, max texture 8192x8192, 34 texture-format flags
//!   `[1;32] ++ [0,0]`, memory_size 0x40000000, memory_type 0.  Its bits drive
//!   the glyph height fitting and the blend-state selection modelled here.
//!   The per-pixel helper fills (`sub_530xxx`..`sub_5322B0`) and the source
//!   glyph bitmap bytes are passed in as `content_class`; no glyph record was
//!   captured, so that pixel-level part remains the existing helper coverage.

#![allow(dead_code)]

/// Dump order used by every observed array below.
pub const R599L_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog_snapshot",
    "pause_snapshot",
];

pub const fn r599l_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    let mut i = 0;
    while i < bytes.len() {
        h ^= bytes[i] as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
        i += 1;
    }
    h
}

// ===========================================================================
// Code bodies (all seven dumps agree byte for byte; FNV-1a64 pins them)
// ===========================================================================

pub const R599L_526130_CODE: [u8; 47] = [
    0x52, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0x38, 0xF3, 0x87, 0x00, 0x00, 0x74, 0x1F, 0xC7, 0x05, 0x48,
    0xF3, 0x87, 0x00, 0x01, 0x00, 0x00, 0x00, 0xE8, 0xD4, 0xFE, 0xFF, 0xFF, 0xB8, 0x64, 0x00, 0x00,
    0x00, 0x8B, 0x15, 0xF0, 0x3C, 0x7C, 0x00, 0xE8, 0x64, 0x93, 0xEF, 0xFF, 0x5D, 0x5A, 0xC3,
];
pub const R599L_526130_FNV1A64: u64 = 0xC3AE_A93B_A4F5_BA53;

pub const R599L_4C0410_CODE: [u8; 46] = [
    0x51, 0x55, 0x89, 0xE5, 0x83, 0x3D, 0xC4, 0x1C, 0x74, 0x00, 0xFF, 0x74, 0x1E, 0xE8, 0x2E, 0x14,
    0x00, 0x00, 0x31, 0xC9, 0xE8, 0x67, 0x14, 0x00, 0x00, 0x89, 0x0D, 0x64, 0x1D, 0x74, 0x00, 0x89,
    0x0D, 0x6C, 0x1D, 0x74, 0x00, 0x89, 0x0D, 0x60, 0x1D, 0x74, 0x00, 0x5D, 0x59, 0xC3,
];
pub const R599L_4C0410_FNV1A64: u64 = 0x3912_892C_0780_4171;

pub const R599L_55B040_CODE: [u8; 38] = [
    0x83, 0x3D, 0x4C, 0xD6, 0x9E, 0x00, 0x00, 0x0F, 0x84, 0x5B, 0xFF, 0xFF, 0xFF, 0x83, 0x3D, 0xA8,
    0xDA, 0x9E, 0x00, 0x00, 0x0F, 0x84, 0x4E, 0xFF, 0xFF, 0xFF, 0x8D, 0x80, 0x00, 0x00, 0x00, 0x00,
    0xB8, 0x01, 0x00, 0x00, 0x00, 0xC3,
];
pub const R599L_55B040_FNV1A64: u64 = 0x7617_56B1_099A_A9FD;

pub const R599L_486E90_CODE: [u8; 29] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x3D, 0x84, 0x92, 0x72, 0x00, 0x00,
    0x75, 0x07, 0x8B, 0x45, 0xFC, 0xC6, 0x40, 0x59, 0x01, 0x89, 0xEC, 0x5D, 0xC3,
];
pub const R599L_486E90_FNV1A64: u64 = 0x6670_6F6D_094A_24F2;

pub const R599L_510A00_CODE: [u8; 15] = [
    0x55, 0x89, 0xE5, 0xA1, 0xD0, 0x8F, 0x82, 0x00, 0xA3, 0xD8, 0x8F, 0x82, 0x00, 0x5D, 0xC3,
];
pub const R599L_510A00_FNV1A64: u64 = 0x5CC8_4DB0_A833_4160;

pub const R599L_5699A8_CODE: [u8; 8] = [0x53, 0x89, 0xD3, 0xFF, 0x53, 0x04, 0x5B, 0xC3];
pub const R599L_5699A8_FNV1A64: u64 = 0x4649_FC5A_03FE_B95A;

/// `uncget_string_` @ 0x0054D9EC as read from the dumps: dec dword [edx+8]; ret.
pub const R599L_5699A8_UNCGET_CODE: [u8; 4] = [0xFF, 0x4A, 0x08, 0xC3];

pub const R599L_56E170_CODE: [u8; 3] = [0x8B, 0x00, 0xC3];
pub const R599L_56E170_FNV1A64: u64 = 0x7BFF_241B_0C35_3147;

/// `sub_532920` is 2632 bytes; pin the whole body by hash rather than a large array.
pub const R599L_532920_SIZE: usize = 2632;
pub const R599L_532920_FNV1A64: u64 = 0x3831_EF85_2D2B_A0BF;

// ===========================================================================
// sub_526130 @ 0x00526130 — disabled audio-track callback gate
// ===========================================================================

/// `dword_87F338` in the seven dumps: the gate is 0 in every snapshot.
pub const R599L_526130_GATE_87F338: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// `dword_87F348` (sticky "cue active" flag): 0 in every snapshot.
pub const R599L_526130_FLAG_87F348: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// Argument to `sub_41F4C0` if the enabled branch ran: 100 in five race dumps,
/// 97 in the dialog and pause dumps.
pub const R599L_526130_7C3CF0: [u32; 7] = [100, 100, 100, 100, 100, 97, 97];

/// `if (dword_87F338 != 0)` — the only branch the snapshot can pin.
pub fn r599l_526130_enabled(gate_87f338: u32) -> bool {
    gate_87f338 != 0
}

/// Enabled branch writes `dword_87F348 = 1` before `sub_526020`; the disabled
/// branch leaves both the flag and the incoming EAX untouched.
pub fn r599l_526130_flag_after(gate_87f338: u32, flag_before: u32) -> u32 {
    if gate_87f338 != 0 {
        1
    } else {
        flag_before
    }
}

// ===========================================================================
// sub_4C0410 @ 0x004C0410 — controller reset gate
// ===========================================================================

/// `dword_741CC4`: -1 in every dump, so `je 0x4C043B` skips the reset.
pub const R599L_4C0410_GATE_741CC4: [u32; 7] = [u32::MAX; 7];
pub const R599L_4C0410_OUT_741D64: [u32; 7] = [0; 7];
pub const R599L_4C0410_OUT_741D6C: [u32; 7] = [0; 7];
pub const R599L_4C0410_OUT_741D60: [u32; 7] = [0; 7];

/// `gate != -1`.  In the enabled branch `sub_4C1890` ends with
/// `xor ecx,ecx; mov [741D64],ecx; pop ecx` and restores the caller's ECX
/// (which was zeroed by `xor ecx,ecx` before the call), so all three stores
/// are zero.
pub fn r599l_4c0410_applies(gate_741cc4: u32) -> bool {
    gate_741cc4 != u32::MAX
}

pub fn r599l_4c0410_value_written() -> u32 {
    0
}

// ===========================================================================
// sub_55B040 @ 0x0055B040 — window/display ready predicate
// ===========================================================================

/// `dword_9ED64C`: 1 in all seven snapshots.
pub const R599L_55B040_DEVICE_9ED64C: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
/// `hWnd` at `dword_9EDAA8`: non-zero in all seven snapshots.
pub const R599L_55B040_HWND_9EDAA8: [u32; 7] = [
    0x0026_0594,
    0x00ED_0200,
    0x004F_068A,
    0x08F1_05FE,
    0x03AE_074C,
    0x027F_0CEE,
    0x0CEB_0750,
];

/// `dword_9ED64C != 0 && hWnd != 0` -> 1; either zero jumps to 0x0055AFA8
/// (`xor eax,eax; ret`) -> 0.
pub fn r599l_55b040(device_9ed64c: u32, hwnd_9edaa8: u32) -> u32 {
    if device_9ed64c != 0 && hwnd_9edaa8 != 0 {
        1
    } else {
        0
    }
}

// ===========================================================================
// sub_486E90 @ 0x00486E90 — language-gated dirty byte write
// ===========================================================================

/// `dword_729284`: 1 in six dumps, 0 only in R594-A dialog.
pub const R599L_486E90_GATE_729284: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];

/// Six debug-descriptor records at 0x5B7654 + 0x1C*i; each record's first dword
/// is the object pointer handed to the callback (`sub_486EB0`, ...).
pub const R599L_486E90_RECORD_VAS: [u32; 6] = [
    0x005B_7654,
    0x005B_7670,
    0x005B_768C,
    0x005B_76A8,
    0x005B_76C4,
    0x005B_76E0,
];

/// Object pointers read from those six records, per dump.  The six race/input
/// dumps and pause share the 0x694xxx objects; the dialog uses 0x6C9xxx.
pub const R599L_486E90_OBJECT_PTRS: [[u32; 6]; 7] = [
    [
        0x0069_4894,
        0x0069_49AC,
        0x0069_4AC4,
        0x0069_4BDC,
        0x0069_4CF4,
        0x0069_4E0C,
    ],
    [
        0x0069_4894,
        0x0069_49AC,
        0x0069_4AC4,
        0x0069_4BDC,
        0x0069_4CF4,
        0x0069_4E0C,
    ],
    [
        0x0069_4894,
        0x0069_49AC,
        0x0069_4AC4,
        0x0069_4BDC,
        0x0069_4CF4,
        0x0069_4E0C,
    ],
    [
        0x0069_4894,
        0x0069_49AC,
        0x0069_4AC4,
        0x0069_4BDC,
        0x0069_4CF4,
        0x0069_4E0C,
    ],
    [
        0x0069_4894,
        0x0069_49AC,
        0x0069_4AC4,
        0x0069_4BDC,
        0x0069_4CF4,
        0x0069_4E0C,
    ],
    [
        0x006C_9094,
        0x006C_91AC,
        0x006C_92C4,
        0x006C_93DC,
        0x006C_94F4,
        0x006C_960C,
    ],
    [
        0x0069_4894,
        0x0069_49AC,
        0x0069_4AC4,
        0x0069_4BDC,
        0x0069_4CF4,
        0x0069_4E0C,
    ],
];

/// Byte at object+0x59 in each dump.  Only the dialog dump has 1 in all six.
pub const R599L_486E90_BYTE_89: [[u8; 6]; 7] = [
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [1, 1, 1, 1, 1, 1],
    [0, 0, 0, 0, 0, 0],
];

/// Word at object+0x5C: dialog holds the 0,2,3,4,6,7 ids seeded by `sub_487050`;
/// the other dumps have zero.
pub const R599L_486E90_WORD_92: [[u16; 6]; 7] = [
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0],
    [0, 2, 3, 4, 6, 7],
    [0, 0, 0, 0, 0, 0],
];

/// `if (dword_729284 == 0) byte[result + 0x59] = 1; return result`.
pub fn r599l_486e90_apply(gate_729284: u32, byte_at_89_before: u8) -> u8 {
    if gate_729284 == 0 {
        1
    } else {
        byte_at_89_before
    }
}

// ===========================================================================
// sub_510A00 @ 0x00510A00 — arena cursor reset
// ===========================================================================

/// `dword_828FD0`: arena base (allocated once by `sub_545990`).
pub const R599L_510A00_BASE_828FD0: [u32; 7] = [
    0x053A_1A10,
    0x02A1_1A10,
    0x02AC_1A10,
    0x02A3_1A10,
    0x02A1_1A10,
    0x02A1_1A10,
    0x0299_1A10,
];
/// `dword_828FD8`: 32-byte-aligned bump cursor, mid-frame in all seven dumps.
pub const R599L_510A00_CURSOR_828FD8: [u32; 7] = [
    0x053D_DCA0,
    0x02A4_FD40,
    0x02AC_CE80,
    0x02A6_D940,
    0x02A4_DEE0,
    0x02A1_1A20,
    0x029B_3620,
];
/// `dword_828FD4`: byte budget of the arena (0x7FFF9C in every dump).
pub const R599L_510A00_LIMIT_828FD4: [u32; 7] = [0x007F_FF9C; 7];
/// `cursor - base` per dump (all `<= 0x7FFF9C`, all low 5 bits zero).
pub const R599L_510A00_USED: [u32; 7] = [246416, 254768, 46192, 245552, 246992, 16, 138256];

/// Result of the two instructions: `eax = [0x828FD0]; [0x828FD8] = eax`.
pub fn r599l_510a00_reset(base_828fd0: u32, cursor_before: u32) -> (u32, u32) {
    let _ = cursor_before;
    (base_828fd0, base_828fd0)
}

/// The arena invariants all seven mid-frame snapshots satisfy: cursor at or
/// above the base, inside the byte budget, and 32-byte aligned.
pub fn r599l_510a00_arena_consistent(base: u32, cursor: u32, limit: u32) -> bool {
    cursor >= base && cursor - base <= limit && (cursor & 31) == 0
}

// ===========================================================================
// sub_5699A8 @ 0x005699A8 — printf stream "ungetc" dispatch
// ===========================================================================

/// A vsscanf stream object captured on the stack at 0x00198BCC in pairfinal
/// and pause: +0 cget_string_, +4 uncget_string_, +8 cursor, +12 last char,
/// +16 flags (bit 1 = 0x2 = hit NUL), +20 lookahead start pointer.
pub const R599L_5699A8_STREAM_VA: u32 = 0x0019_8BCC;
pub const R599L_5699A8_STREAM_PAIRFINAL: [u32; 6] = [
    0x0054_D9C0,
    0x0054_D9EC,
    0x0019_8C5C,
    0xFFFF_FFFD,
    0x0000_0003,
    0x0019_8E5C,
];
pub const R599L_5699A8_STREAM_PAUSE: [u32; 6] = [
    0x0054_D9C0,
    0x0054_D9EC,
    0x0019_8C5C,
    0xFFFF_FFFD,
    0x0000_0003,
    0x0019_8E5C,
];

/// `sub_5699A8(a1, a2)` sets EBX = EDX (a2) and calls the dword at a2+4; this
/// returns that target.  Observed value: 0x0054D9EC.
pub fn r599l_5699a8_target(stream_ungetc_slot: u32) -> u32 {
    stream_ungetc_slot
}

/// The observed target `uncget_string_(a1, a2)` is exactly
/// `dec dword [edx + 8]`, i.e. it rewinds the stream cursor by one byte.
pub fn r599l_5699a8_ungetc(cursor: u32, first_byte_of_stream: u32) -> u32 {
    let _ = first_byte_of_stream;
    cursor.wrapping_sub(1)
}

// ===========================================================================
// sub_56E170 @ 0x0056E170 — plain dword getter (no live object located)
// ===========================================================================

/// `mov eax,[eax]; ret`.
pub fn r599l_56e170_getter(dword_at_a1: u32) -> u32 {
    dword_at_a1
}

// ===========================================================================
// sub_532920 @ 0x00532920 — glyph height fitting & blend-state selection
// ===========================================================================

/// The `RendererModuleDescriptor2` returned by `_THRASH_about@0` (the pointer
/// stored in dword_9E801C) as found in all seven dumps.
pub const R599L_532920_ABOUT_PTR: [u32; 7] = [
    0x7129_1130,
    0x734E_1890,
    0x734E_1890,
    0x734E_1890,
    0x734E_1890,
    0x7320_0EA0,
    0x7320_0EA0,
];
/// Descriptor address found by scanning each dump for signature/size/version
/// and the exact field pattern (one hit per dump).
pub const R599L_532920_DESC_VA: [u32; 7] = [
    0x0470_9500,
    0x0BC0_8F60,
    0x0BAD_7980,
    0x07AE_A898,
    0x07AB_69C8,
    0x0722_AF18,
    0x00AC_2110,
];
/// `*(u32*)(desc + 0x30)` — pointer to the 34-entry texture-format flag table.
pub const R599L_532920_FORMAT_PTR: [u32; 7] = [
    0x0472_1318,
    0x00CE_0300,
    0x00D3_15E0,
    0x00B4_E120,
    0x0D7_D780,
    0x00AE_BC38,
    0x00AF_C760,
];

pub const R599L_532920_SIGNATURE: u32 = 0x4433_4438;
pub const R599L_532920_SIZE_FIELD: u32 = 208;
pub const R599L_532920_VERSION: u32 = 115;
pub const R599L_532920_CAPS: u32 = 0x121;
pub const R599L_532920_MIN_TEXTURE_W: u32 = 8;
pub const R599L_532920_MAX_TEXTURE_W: u32 = 8192;
pub const R599L_532920_MULTIPLE_W: u32 = 1;
pub const R599L_532920_MIN_TEXTURE_H: u32 = 8;
pub const R599L_532920_MAX_TEXTURE_H: u32 = 8192;
pub const R599L_532920_MULTIPLE_H: u32 = 1;
pub const R599L_532920_CLIP_ALIGN: u32 = 0;
pub const R599L_532920_FORMAT_COUNT: u32 = 34;
pub const R599L_532920_UNKNOWN_COUNT: u32 = 10;
pub const R599L_532920_MODE_COUNT: u32 = 44;
pub const R599L_532920_MAX_SIMULTANEOUS_TEXTURES: u32 = 8;
pub const R599L_532920_MEMORY_SIZE: u32 = 0x4000_0000;
pub const R599L_532920_MEMORY_TYPE: u32 = 0;
pub const R599L_532920_AUTHOR: u32 = 0x4000_0000;
pub const R599L_532920_DXV: u32 = 8;
pub const R599L_532920_NAME_DWORD: u32 = 0x2038_5844; // "DX8 "

/// Texture-format flags read from the table (identical in all 7 dumps).
pub const R599L_532920_FORMAT_FLAGS: [u32; 34] = [
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    0, 0,
];

/// The fields of the runtime THRASH descriptor that sub_532920 reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R599lFontCaps {
    pub min_w: u32,
    pub max_w: u32,
    pub min_h: u32,
    pub max_h: u32,
    pub format_flags: [u32; 34],
    pub memory_size: u32,
    pub memory_type: u32,
}

/// Caps built only from values observed in the seven dumps.
pub const R599L_532920_CAPS_FROM_DUMPS: R599lFontCaps = R599lFontCaps {
    min_w: R599L_532920_MIN_TEXTURE_W,
    max_w: R599L_532920_MAX_TEXTURE_W,
    min_h: R599L_532920_MIN_TEXTURE_H,
    max_h: R599L_532920_MAX_TEXTURE_H,
    format_flags: R599L_532920_FORMAT_FLAGS,
    memory_size: R599L_532920_MEMORY_SIZE,
    memory_type: R599L_532920_MEMORY_TYPE,
};

/// v26 = the glyph class selected from the low byte of `*(u32*)a2`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum R599lGlyphClass {
    /// 'z' -> v26 = 1, content probe `sub_530240` (nibble zero scan).
    Z = 1,
    /// '{' -> v26 = 2, `sub_5302B0` (palette alpha probe).
    OpenBrace = 2,
    /// '~' -> v26 = 3, `sub_530360` (signed u16 high-byte probe).
    Tilde = 3,
    /// 'x' -> v26 = 4, `sub_5303C0` (word == 1984 / 2016 probe).
    X = 4,
    /// '}' -> v26 = 6, `sub_5301B0` (u32 high-byte alpha probe).
    CloseBrace = 6,
    /// 'm' -> v26 = 7, `sub_530120` (u16 high-nibble probe).
    M = 7,
}

impl R599lGlyphClass {
    /// Low byte of `*(u32*)a2` -> class.  The retail function leaves v26/v28
    /// uninitialized for any other first byte, so those are `None` here.
    pub fn from_first_byte(b: u8) -> Option<Self> {
        match b {
            b'z' => Some(Self::Z),
            b'{' => Some(Self::OpenBrace),
            b'~' => Some(Self::Tilde),
            b'x' => Some(Self::X),
            b'}' => Some(Self::CloseBrace),
            b'm' => Some(Self::M),
            _ => None,
        }
    }

    pub fn kind(self) -> u32 {
        self as u32
    }
}

/// First half of the state normalisation: `if *a5 not in {3,4,7,6,0} *a5=0`.
pub fn r599l_532920_allowed_state(state: u32) -> u32 {
    if matches!(state, 3 | 4 | 7 | 6 | 0) {
        state
    } else {
        0
    }
}

fn r599l_532920_has_memory(caps: &R599lFontCaps) -> bool {
    // disasm: test byte [desc+0x75],0x80 ; (type&0xf)==1 && size>0x200000 ; size>0x400000
    ((caps.memory_type >> 8) & 0x80) != 0
        || ((caps.memory_type & 0xF) == 1 && (caps.memory_size as i32) > 0x0020_0000)
        || (caps.memory_size as i32) > 0x0040_0000
}

/// `sub_532920` height fitting for a non-zero requested size (`a3 != 0`).
/// `glyph_extent` is `*(i16*)(a2 + 4)` (v25).  Returns v30 (also stored into
/// both output height/width words as v29).
///
/// Observed caps: max(min_w,min_h)=8, min(max_w,max_h)=8192 (both signed i16).
pub fn r599l_532920_fit(caps: &R599lFontCaps, requested_a3: i32, glyph_extent: i16) -> i32 {
    let v32 = caps.min_w.max(caps.min_h) as i16;
    let v31 = caps.max_w.min(caps.max_h) as i16;
    let mut v7: i32 = if (v31 as i32) >= requested_a3 {
        requested_a3
    } else {
        v31 as i32
    };
    let mut v30: i32;
    loop {
        v30 = v7;
        if (v30 as i16 as i32) <= glyph_extent as i32 || (v30 as i16) < v32 {
            break;
        }
        v7 = ((v30 as i16) >> 1) as i32;
    }
    if (v30 as i16) < v32 {
        v30 = v32 as i32;
    }
    v30
}

/// The two 16-bit words written to `a1+4` / `a1+6` (`v30`, `v29`).
/// For `a3 == 0` they are simply the glyph's two i16 words at a2+4 / a2+6;
/// otherwise both become the fitted value.
pub fn r599l_532920_extent(
    caps: &R599lFontCaps,
    requested_a3: i32,
    word_at_a2_4: i16,
    word_at_a2_6: i16,
) -> (u16, u16) {
    if requested_a3 != 0 {
        let f = r599l_532920_fit(caps, requested_a3, word_at_a2_4) as u16;
        (f, f)
    } else {
        (word_at_a2_4 as u16, word_at_a2_6 as u16)
    }
}

/// Blend-state normalisation + default-slot selection of `sub_532920`.
///
/// `content_class` is v28 returned by the class-specific pixel probe
/// (0 = fully opaque / no marker, 1 = a transparent/marker pixel exists,
/// 2 = partial alpha / mixed pixels).  `state` is the incoming `*a5`.
///
/// With the dumped descriptor (`format_flags = [1;32] ++ [0,0]`,
/// memory_size = 0x40000000) and an incoming state of 0 this gives:
///   '{' -> 2, 'm' -> 7, '}' -> 6,
///   'z'/'~'/'x' with content 0/1/2 -> 4/3/7.
/// A valid non-zero incoming state (3,4,6,7) is preserved (format bit 2 is
/// clear for every state in the dumped table).
pub fn r599l_532920_state(
    caps: &R599lFontCaps,
    class: R599lGlyphClass,
    content_class: u32,
    state: u32,
) -> u32 {
    let tf = |i: usize| caps.format_flags[i];
    let mut s = r599l_532920_allowed_state(state);
    if s != 0 && tf(s as usize) == 0 {
        s = 0;
    }
    if s != 0 && content_class != 0 && (tf(s as usize) & 4) != 0 {
        s = 0;
    } else if s != 0 {
        return s;
    }

    if class == R599lGlyphClass::CloseBrace && (tf(6) & 1) != 0 && r599l_532920_has_memory(caps) {
        return 6;
    }

    if class == R599lGlyphClass::OpenBrace && tf(2) != 0 {
        s = 2;
    } else if class == R599lGlyphClass::M {
        s = 7;
    } else {
        match content_class {
            0 => {
                if (tf(4) & 1) != 0 {
                    s = 4;
                } else if (tf(11) & 1) != 0 {
                    s = 11;
                } else if (tf(3) & 1) != 0 {
                    s = 3;
                } else if (tf(7) & 1) != 0 {
                    s = 7;
                }
            }
            1 => {
                if tf(3) != 0 && (tf(3) & 4) == 0 {
                    s = 3;
                } else if tf(7) != 0 && (tf(7) & 4) == 0 {
                    s = 7;
                } else if tf(6) != 0 && (tf(6) & 4) == 0 {
                    s = 6;
                }
            }
            2 => {
                if tf(7) != 0 && (tf(7) & 4) == 0 {
                    s = 7;
                } else if tf(6) != 0 && (tf(6) & 4) == 0 {
                    s = 6;
                }
            }
            _ => {}
        }
    }

    if s == 0 {
        if tf(4) != 0 {
            s = 4;
        } else if tf(11) != 0 {
            s = 11;
        } else if tf(3) != 0 {
            s = 3;
        } else if tf(7) != 0 {
            s = 7;
        } else if tf(6) != 0 {
            s = 6;
        }
    }
    s
}

// ===========================================================================
// Tests — every assertion consumes values captured from the seven dumps.
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r599l_code_hashes_pin_the_same_bytes_in_all_seven_dumps() {
        assert_eq!(R599L_526130_CODE.len(), 47);
        assert_eq!(R599L_4C0410_CODE.len(), 46);
        assert_eq!(R599L_55B040_CODE.len(), 38);
        assert_eq!(R599L_486E90_CODE.len(), 29);
        assert_eq!(R599L_510A00_CODE.len(), 15);
        assert_eq!(R599L_5699A8_CODE.len(), 8);
        assert_eq!(R599L_56E170_CODE.len(), 3);
        assert_eq!(R599L_532920_SIZE, 2632);

        assert_eq!(r599l_fnv1a64(&R599L_526130_CODE), R599L_526130_FNV1A64);
        assert_eq!(r599l_fnv1a64(&R599L_4C0410_CODE), R599L_4C0410_FNV1A64);
        assert_eq!(r599l_fnv1a64(&R599L_55B040_CODE), R599L_55B040_FNV1A64);
        assert_eq!(r599l_fnv1a64(&R599L_486E90_CODE), R599L_486E90_FNV1A64);
        assert_eq!(r599l_fnv1a64(&R599L_510A00_CODE), R599L_510A00_FNV1A64);
        assert_eq!(r599l_fnv1a64(&R599L_5699A8_CODE), R599L_5699A8_FNV1A64);
        assert_eq!(r599l_fnv1a64(&R599L_56E170_CODE), R599L_56E170_FNV1A64);
        assert_eq!(
            r599l_fnv1a64(&R599L_5699A8_UNCGET_CODE),
            0xE849_1D63_26A6_FB1D
        );

        // 526130: cmp dword [0x87F338],0 / je +0x1F / mov dword [0x87F348],1
        assert_eq!(
            &R599L_526130_CODE[4..13],
            &[0x83, 0x3D, 0x38, 0xF3, 0x87, 0x00, 0x00, 0x74, 0x1F]
        );
        assert_eq!(
            &R599L_526130_CODE[13..26],
            &[0xC7, 0x05, 0x48, 0xF3, 0x87, 0x00, 0x01, 0x00, 0x00, 0x00, 0xE8, 0xD4, 0xFE]
        );
        assert_eq!(
            &R599L_526130_CODE[26..33],
            &[0xFF, 0xFF, 0xB8, 0x64, 0x00, 0x00, 0x00]
        );
        assert_eq!(
            &R599L_526130_CODE[33..41],
            &[0x8B, 0x15, 0xF0, 0x3C, 0x7C, 0x00, 0xE8, 0x64]
        );
        assert_eq!(&R599L_526130_CODE[39..44], &[0xE8, 0x64, 0x93, 0xEF, 0xFF]);
        // 4C0410: cmp dword [0x741CC4],-1 ; then xor ecx,ecx before 4C1890
        assert_eq!(
            &R599L_4C0410_CODE[4..13],
            &[0x83, 0x3D, 0xC4, 0x1C, 0x74, 0x00, 0xFF, 0x74, 0x1E]
        );
        assert_eq!(&R599L_4C0410_CODE[13..17], &[0xE8, 0x2E, 0x14, 0x00]);
        assert_eq!(&R599L_4C0410_CODE[18..21], &[0x31, 0xC9, 0xE8]);
        // 55B040: two zero gates, then mov eax,1; ret
        assert_eq!(
            &R599L_55B040_CODE[0..7],
            &[0x83, 0x3D, 0x4C, 0xD6, 0x9E, 0x00, 0x00]
        );
        assert_eq!(
            &R599L_55B040_CODE[13..20],
            &[0x83, 0x3D, 0xA8, 0xDA, 0x9E, 0x00, 0x00]
        );
        assert_eq!(
            &R599L_55B040_CODE[32..38],
            &[0xB8, 0x01, 0x00, 0x00, 0x00, 0xC3]
        );
        // 486E90: test dword [0x729284],0 ; jne +7 ; mov byte [eax+0x59],1
        assert_eq!(
            &R599L_486E90_CODE[9..17],
            &[0x83, 0x3D, 0x84, 0x92, 0x72, 0x00, 0x00, 0x75]
        );
        assert_eq!(
            &R599L_486E90_CODE[17..25],
            &[0x07, 0x8B, 0x45, 0xFC, 0xC6, 0x40, 0x59, 0x01]
        );
        // 510A00: mov eax,[0x828FD0] ; mov [0x828FD8],eax ; ret
        assert_eq!(
            &R599L_510A00_CODE[3..9],
            &[0xA1, 0xD0, 0x8F, 0x82, 0x00, 0xA3]
        );
        assert_eq!(
            &R599L_510A00_CODE[9..15],
            &[0xD8, 0x8F, 0x82, 0x00, 0x5D, 0xC3]
        );
        // 5699A8: push ebx ; mov ebx,edx ; call [ebx+4] ; pop ebx ; ret
        assert_eq!(
            R599L_5699A8_CODE,
            [0x53, 0x89, 0xD3, 0xFF, 0x53, 0x04, 0x5B, 0xC3]
        );
        assert_eq!(R599L_5699A8_UNCGET_CODE, [0xFF, 0x4A, 0x08, 0xC3]);
        assert_eq!(R599L_56E170_CODE, [0x8B, 0x00, 0xC3]);
    }

    #[test]
    fn r599l_526130_dump_gate_is_disabled_and_flag_stays_clear() {
        assert_eq!(R599L_526130_GATE_87F338, [0; 7]);
        assert_eq!(R599L_526130_FLAG_87F348, [0; 7]);
        assert_eq!(R599L_526130_7C3CF0, [100, 100, 100, 100, 100, 97, 97]);
        for i in 0..7 {
            assert!(!r599l_526130_enabled(R599L_526130_GATE_87F338[i]));
            assert_eq!(
                r599l_526130_flag_after(R599L_526130_GATE_87F338[i], R599L_526130_FLAG_87F348[i]),
                R599L_526130_FLAG_87F348[i]
            );
        }
        // enabled branch is decompilation-only (never observed in the dumps)
        assert!(r599l_526130_enabled(1));
        assert_eq!(r599l_526130_flag_after(1, 0), 1);
        assert_eq!(r599l_526130_flag_after(1, 7), 1);
        // the control-flow displacement: 0x52613B + 2 + 0x1F = 0x52615C (skip body)
        assert_eq!(0x0052_613B_u32 + 2 + 0x1F, 0x0052_615C);
    }

    #[test]
    fn r599l_4c0410_dump_gate_is_minus_one_and_three_outputs_zero() {
        assert_eq!(R599L_4C0410_GATE_741CC4, [u32::MAX; 7]);
        assert_eq!(R599L_4C0410_OUT_741D64, [0; 7]);
        assert_eq!(R599L_4C0410_OUT_741D6C, [0; 7]);
        assert_eq!(R599L_4C0410_OUT_741D60, [0; 7]);
        for i in 0..7 {
            assert!(!r599l_4c0410_applies(R599L_4C0410_GATE_741CC4[i]));
        }
        assert!(r599l_4c0410_applies(0));
        assert!(r599l_4c0410_applies(0xFFFF_FFFE));
        assert_eq!(r599l_4c0410_value_written(), 0);
    }

    #[test]
    fn r599l_55b040_all_dumped_devices_and_hwnds_are_nonzero() {
        assert_eq!(R599L_55B040_DEVICE_9ED64C, [1; 7]);
        for i in 0..7 {
            assert_ne!(R599L_55B040_HWND_9EDAA8[i], 0);
            assert_eq!(
                r599l_55b040(R599L_55B040_DEVICE_9ED64C[i], R599L_55B040_HWND_9EDAA8[i]),
                1
            );
        }
        assert_eq!(R599L_55B040_HWND_9EDAA8[0], 0x0026_0594);
        assert_eq!(R599L_55B040_HWND_9EDAA8[5], 0x027F_0CEE);
        // failure tail (decompiled only): either zero jumps to 0x0055AFA8
        assert_eq!(r599l_55b040(0, 0), 0);
        assert_eq!(r599l_55b040(0, 0x0026_0594), 0);
        assert_eq!(r599l_55b040(1, 0), 0);
        assert_eq!(0x0055_B047_u32 + 6 - 0xA5, 0x0055_AFA8);
        assert_eq!(0x0055_B054_u32 + 6 - 0xB2, 0x0055_AFA8);
    }

    #[test]
    fn r599l_486e90_dialog_flag_write_is_visible_at_all_six_objects() {
        assert_eq!(R599L_486E90_GATE_729284, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R599L_486E90_RECORD_VAS.len(), 6);
        for dump in 0..7 {
            for obj in 0..6 {
                let before = R599L_486E90_BYTE_89[dump][obj];
                let expected = if R599L_486E90_GATE_729284[dump] == 0 {
                    1
                } else {
                    before
                };
                assert_eq!(
                    r599l_486e90_apply(R599L_486E90_GATE_729284[dump], before),
                    expected
                );
            }
        }
        assert_eq!(R599L_486E90_BYTE_89[5], [1, 1, 1, 1, 1, 1]);
        for dump in [0, 1, 2, 3, 4, 6] {
            assert_eq!(R599L_486E90_BYTE_89[dump], [0; 6]);
        }
        assert_eq!(R599L_486E90_WORD_92[5], [0, 2, 3, 4, 6, 7]);
        for dump in [0, 1, 2, 3, 4, 6] {
            assert_eq!(R599L_486E90_WORD_92[dump], [0; 6]);
        }
        assert_eq!(R599L_486E90_OBJECT_PTRS[5][0], 0x006C_9094);
        assert_eq!(R599L_486E90_OBJECT_PTRS[0][0], 0x0069_4894);
        // 0x486EA0 + 2 + 7 = 0x486EA9 (skip the store when gate != 0)
        assert_eq!(0x0048_6EA0_u32 + 2 + 7, 0x0048_6EA9);
    }

    #[test]
    fn r599l_510a00_dumped_arena_cursor_is_the_reset_target_mid_frame() {
        for i in 0..7 {
            let base = R599L_510A00_BASE_828FD0[i];
            let cursor = R599L_510A00_CURSOR_828FD8[i];
            let limit = R599L_510A00_LIMIT_828FD4[i];
            assert_eq!(limit, 0x007F_FF9C);
            assert!(cursor > base, "all seven snapshots are mid-frame");
            assert!(r599l_510a00_arena_consistent(base, cursor, limit));
            assert_eq!(cursor & 31, 0);
            assert_eq!(cursor - base, R599L_510A00_USED[i]);
            assert_eq!(r599l_510a00_reset(base, cursor), (base, base));
        }
        assert_eq!(
            R599L_510A00_USED,
            [246416, 254768, 46192, 245552, 246992, 16, 138256]
        );
        assert_eq!(R599L_510A00_USED[5], 16); // dialog is closest to the base
        assert!(!r599l_510a00_arena_consistent(0x1000, 0x1001, 0x100)); // not 32-aligned
    }

    #[test]
    fn r599l_5699a8_stream_call_slot_is_uncget_string_in_pairfinal_and_pause() {
        assert_eq!(R599L_5699A8_STREAM_VA, 0x0019_8BCC);
        assert_eq!(R599L_5699A8_STREAM_PAIRFINAL, R599L_5699A8_STREAM_PAUSE);
        let f = R599L_5699A8_STREAM_PAIRFINAL;
        assert_eq!(f[0], 0x0054_D9C0); // cget_string_
        assert_eq!(f[1], 0x0054_D9EC); // uncget_string_
        assert_eq!(f[2], 0x0019_8C5C); // cursor -> an empty stack string
        assert_eq!(f[3], 0xFFFF_FFFD);
        assert_eq!(f[4] & 2, 2); // EOF bit, cget_string_ set it at the NUL
        assert_eq!(f[5], 0x0019_8E5C);
        assert_eq!(r599l_5699a8_target(f[1]), 0x0054_D9EC);
        assert_eq!(r599l_5699a8_ungetc(f[2], 0), 0x0019_8C5B);
        assert_eq!(r599l_5699a8_ungetc(0, 0), 0xFFFF_FFFF);
        // The 8-byte body at 0x5699A8 and the 4-byte callee at 0x54D9EC.
        let mut whole = R599L_5699A8_CODE.to_vec();
        whole.extend_from_slice(&R599L_5699A8_UNCGET_CODE);
        assert_eq!(whole.len(), 12);
    }

    #[test]
    fn r599l_56e170_getter_loads_the_first_dword_without_side_effects() {
        assert_eq!(R599L_56E170_CODE, [0x8B, 0x00, 0xC3]);
        // generic load model: it returns exactly the dword already in memory.
        assert_eq!(r599l_56e170_getter(0x1234_5678), 0x1234_5678);
        assert_eq!(r599l_56e170_getter(R599L_526130_7C3CF0[0]), 100);
        assert_eq!(
            r599l_56e170_getter(R599L_55B040_HWND_9EDAA8[0]),
            0x0026_0594
        );
        assert_eq!(r599l_56e170_getter(0), 0);
        // partial: no live connection/queue object with a +168/+196 queue was
        // observed in the dumps, so only the code hash above pins the function.
    }

    #[test]
    fn r599l_532920_dumped_thrash_descriptor_drives_state_and_fit() {
        assert_eq!(R599L_532920_SIGNATURE, 0x4433_4438);
        assert_eq!(R599L_532920_SIZE_FIELD, 208);
        assert_eq!(R599L_532920_VERSION, 115);
        assert_eq!(R599L_532920_CAPS, 0x121);
        assert_eq!(R599L_532920_MIN_TEXTURE_W, 8);
        assert_eq!(R599L_532920_MAX_TEXTURE_W, 8192);
        assert_eq!(R599L_532920_MIN_TEXTURE_H, 8);
        assert_eq!(R599L_532920_MAX_TEXTURE_H, 8192);
        assert_eq!(R599L_532920_FORMAT_COUNT, 34);
        assert_eq!(R599L_532920_UNKNOWN_COUNT, 10);
        assert_eq!(R599L_532920_MODE_COUNT, 44);
        assert_eq!(R599L_532920_MEMORY_SIZE, 0x4000_0000);
        assert_eq!(R599L_532920_MEMORY_TYPE, 0);
        assert_eq!(R599L_532920_AUTHOR, 0x4000_0000);
        assert_eq!(R599L_532920_DXV, 8);
        assert_eq!(R599L_532920_NAME_DWORD, 0x2038_5844);
        assert_eq!(R599L_532920_FORMAT_FLAGS[32], 0);
        assert_eq!(R599L_532920_FORMAT_FLAGS[33], 0);
        assert_eq!(&R599L_532920_FORMAT_FLAGS[..32], &[1u32; 32]);
        assert_eq!(R599L_532920_FORMAT_FLAGS.len(), 34);
        for i in 0..7 {
            assert_ne!(R599L_532920_ABOUT_PTR[i], 0);
            assert_eq!(R599L_532920_DESC_VA[i] & 3, 0);
            assert_eq!(R599L_532920_FORMAT_PTR[i] & 3, 0);
        }
        assert_eq!(R599L_532920_ABOUT_PTR[5], 0x7320_0EA0); // dialog's vulkana about
        assert_eq!(R599L_532920_ABOUT_PTR[0], 0x7129_1130); // pairfinal's vulkana about
        assert_eq!(R599L_532920_DESC_VA[0], 0x0470_9500);
        assert_eq!(R599L_532920_FORMAT_PTR[0], 0x0472_1318);

        let caps = R599L_532920_CAPS_FROM_DUMPS;
        assert_eq!(caps.min_w.max(caps.min_h), 8);
        assert_eq!(caps.max_w.min(caps.max_h), 8192);

        // Height fitting with the dumped 8-byte minimum and 8192-byte maximum.
        assert_eq!(r599l_532920_fit(&caps, 32, 16), 16);
        assert_eq!(r599l_532920_fit(&caps, 64, 16), 16);
        assert_eq!(r599l_532920_fit(&caps, 32, 100), 32);
        assert_eq!(r599l_532920_fit(&caps, 600, 32), 18);
        assert_eq!(r599l_532920_fit(&caps, 5, 0), 8); // clamped up to min
        assert_eq!(r599l_532920_fit(&caps, 8193, 0), 8); // max 8192 then halving
        assert_eq!(r599l_532920_fit(&caps, 1, 0), 8);
        assert_eq!(r599l_532920_fit(&caps, 17, 17), 17);
        assert_eq!(r599l_532920_extent(&caps, 0, 13, 27), (13, 27));
        assert_eq!(r599l_532920_extent(&caps, 32, 13, 27), (8, 8));
        assert_eq!(r599l_532920_extent(&caps, 600, 32, 99), (18, 18));
        assert_eq!(r599l_532920_extent(&caps, 5, 0, 0), (8, 8));

        // Glyph class -> v26, from the low byte of *(u32*)a2.
        assert_eq!(
            R599lGlyphClass::from_first_byte(b'z').map(|c| c.kind()),
            Some(1)
        );
        assert_eq!(
            R599lGlyphClass::from_first_byte(b'{').map(|c| c.kind()),
            Some(2)
        );
        assert_eq!(
            R599lGlyphClass::from_first_byte(b'~').map(|c| c.kind()),
            Some(3)
        );
        assert_eq!(
            R599lGlyphClass::from_first_byte(b'x').map(|c| c.kind()),
            Some(4)
        );
        assert_eq!(
            R599lGlyphClass::from_first_byte(b'}').map(|c| c.kind()),
            Some(6)
        );
        assert_eq!(
            R599lGlyphClass::from_first_byte(b'm').map(|c| c.kind()),
            Some(7)
        );
        assert_eq!(R599lGlyphClass::from_first_byte(b'a'), None);

        // Default slot with *a5 == 0 and the dumped format table.
        for (class, expected) in [
            (R599lGlyphClass::OpenBrace, 2u32),
            (R599lGlyphClass::M, 7u32),
            (R599lGlyphClass::CloseBrace, 6u32),
        ] {
            for content in 0..=2 {
                assert_eq!(r599l_532920_state(&caps, class, content, 0), expected);
            }
        }
        for class in [
            R599lGlyphClass::Z,
            R599lGlyphClass::Tilde,
            R599lGlyphClass::X,
        ] {
            assert_eq!(r599l_532920_state(&caps, class, 0, 0), 4);
            assert_eq!(r599l_532920_state(&caps, class, 1, 0), 3);
            assert_eq!(r599l_532920_state(&caps, class, 2, 0), 7);
            assert_eq!(r599l_532920_state(&caps, class, 3, 0), 4);
        }
        // Incoming nonzero states are normalised to {0,3,4,6,7} and preserved.
        assert_eq!(r599l_532920_allowed_state(11), 0);
        assert_eq!(r599l_532920_allowed_state(2), 0);
        for s in [3u32, 4, 6, 7] {
            for content in 0..=2 {
                assert_eq!(r599l_532920_state(&caps, R599lGlyphClass::Z, content, s), s);
            }
        }
        // format_flags[11] is 1, so a valid incoming 11 would be kept by the
        // early check, but the entry normalisation has already turned it to 0.
        assert_eq!(r599l_532920_state(&caps, R599lGlyphClass::Z, 1, 11), 3);
        // With the memory gate off, '}' no longer forces 6.
        let mut small = caps;
        small.memory_size = 0x0030_0000;
        small.memory_type = 0;
        assert_eq!(
            r599l_532920_state(&small, R599lGlyphClass::CloseBrace, 0, 0),
            4
        );
        assert_eq!(
            r599l_532920_state(&small, R599lGlyphClass::CloseBrace, 1, 0),
            3
        );
        small.memory_type = 0x0000_8000; // byte +0x75 bit 7
        small.memory_size = 0;
        assert_eq!(
            r599l_532920_state(&small, R599lGlyphClass::CloseBrace, 0, 0),
            6
        );
        let mut flags = caps;
        flags.format_flags[4] = 0;
        flags.format_flags[11] = 0;
        flags.format_flags[3] = 0;
        flags.format_flags[7] = 0;
        flags.format_flags[6] = 0;
        assert_eq!(r599l_532920_state(&flags, R599lGlyphClass::Z, 0, 0), 0);
    }
}

// ===========================================================================
// Round 640 group 5 — observed-state (dump-code oracle) checks.
// Unicorn executed the dumped bytes against the dumped memory; nothing was
// written back to any dump file.
// ===========================================================================
#[cfg(test)]
mod round640_r5_oracle {
    use super::*;

    /// `sub_510A00`: 7/7 dump-code executions returned EAX = dword_828FD0 and
    /// wrote dword_828FD8 = dword_828FD0.  `CHANGED` counts the cursor bytes
    /// that differed from the mid-frame input (high bytes may coincide).
    pub const R640_R5_510A00_ORACLE_EAX: [u32; 7] = [
        87693840, 44112400, 44833296, 44243472, 44112400, 44112400, 43588112,
    ];
    pub const R640_R5_510A00_ORACLE_CHANGED: [u8; 7] = [3, 3, 2, 3, 3, 1, 3];

    /// `sub_56E170`: 6 dumped dword addresses x 7 dumps = 42 oracle calls,
    /// every return equals the dword stored at the probe address.
    pub const R640_R5_56E170_PROBE_EAS: [u32; 6] = [
        0x009E_D64C,
        0x007C_3CF0,
        0x009E_DAA8,
        0x007C_3CEC,
        0x005C_5798,
        0x0082_651C,
    ];

    /// Passed-through EAX marker for the two gate-closed executions.
    pub const R640_R5_4C0410_ORACLE_EAX: [u32; 7] = [0x1234_5678; 7];
    pub const R640_R5_4C0410_ORACLE_CHANGED: usize = 0;
    pub const R640_R5_526130_ORACLE_EAX: [u32; 7] = [0x1234_5678; 7];
    pub const R640_R5_526130_ORACLE_CHANGED: usize = 0;

    #[test]
    fn r640_r5_510a00_dump_code_oracle_sets_cursor_to_base() {
        assert_eq!(R640_R5_510A00_ORACLE_EAX, R599L_510A00_BASE_828FD0);
        for i in 0..7 {
            let (eax, cursor) =
                r599l_510a00_reset(R599L_510A00_BASE_828FD0[i], R599L_510A00_CURSOR_828FD8[i]);
            assert_eq!(eax, R640_R5_510A00_ORACLE_EAX[i]);
            assert_eq!(cursor, R599L_510A00_BASE_828FD0[i]);
            assert_eq!(cursor, R640_R5_510A00_ORACLE_EAX[i]);
            // The oracle observed only the cursor dword changing (2..3 bytes);
            // the limit at +4 and the base at +0 stayed byte-identical.
            assert!(R640_R5_510A00_ORACLE_CHANGED[i] >= 1);
            assert!(R640_R5_510A00_ORACLE_CHANGED[i] <= 4);
        }
    }

    #[test]
    fn r640_r5_56e170_dump_code_oracle_reads_dumped_dwords() {
        assert_eq!(
            R640_R5_56E170_PROBE_EAS,
            [
                0x009E_D64C,
                0x007C_3CF0,
                0x009E_DAA8,
                0x007C_3CEC,
                0x005C_5798,
                0x0082_651C
            ]
        );
        for i in 0..7 {
            assert_eq!(r599l_56e170_getter(R599L_55B040_DEVICE_9ED64C[i]), 1);
            assert_eq!(
                r599l_56e170_getter(R599L_526130_7C3CF0[i]),
                R599L_526130_7C3CF0[i]
            );
            assert_eq!(
                r599l_56e170_getter(R599L_55B040_HWND_9EDAA8[i]),
                R599L_55B040_HWND_9EDAA8[i]
            );
            assert_eq!(r599l_56e170_getter(0), 0);
        }
    }

    #[test]
    fn r640_r5_4c0410_526130_dump_code_gate_closed_is_pure() {
        assert_eq!(R640_R5_4C0410_ORACLE_EAX, [0x1234_5678; 7]);
        assert_eq!(R640_R5_4C0410_ORACLE_CHANGED, 0);
        assert_eq!(R640_R5_526130_ORACLE_EAX, [0x1234_5678; 7]);
        assert_eq!(R640_R5_526130_ORACLE_CHANGED, 0);
        for i in 0..7 {
            assert!(!r599l_4c0410_applies(R599L_4C0410_GATE_741CC4[i]));
            assert!(!r599l_526130_enabled(R599L_526130_GATE_87F338[i]));
            assert_eq!(
                r599l_526130_flag_after(R599L_526130_GATE_87F338[i], 0),
                R599L_526130_FLAG_87F348[i]
            );
        }
    }
}
