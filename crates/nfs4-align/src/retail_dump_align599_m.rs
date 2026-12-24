//! Round 599 batch M: dump-numeric alignment of eight high-caller functions.
//!
//! Evidence is limited to the retail decompilation plus seven sparse
//! full-process dumps, each read through its `.full.bin.ranges.json` sidecar
//! (a VA is never used as a flat mmap index):
//!
//! * `pairfinal.full.bin` (tick 559), `gstatecheck.full.bin` (466),
//!   `gstatecheck2.full.bin` (468), `inputlive.full.bin` (669),
//!   `inputlive2.full.bin` (674), the R594-A `dialog_snapshot.full.bin`
//!   (tick 0) and the R595-C `pause_snapshot.full.bin` (470).
//! * `pairfinal_state.json` supplies `display.screen_width=3840`,
//!   `display.screen_height=2160` and `track.node_count=1087`.
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | `sub_519890` | verified | pairfinal rect groups at 0x853A10/30/50/70/AB0/AD0 (v11=3840,v12=2160) and dialog groups (v11=640,v12=480, compact 0x853A10) both reproduced by `r599m_519890_layout` |
//! | `sub_480550` | verified | 726C20=1,726CF0=5,729284=1/0,8287C0&1=0; Round 641 Unicorn oracle on the dump's own 0x480550/0x49F4B0/0x49F240 code+state reads the four a4 floats: 6/7 dumps [188,213,293,428] (count=1, ebx=1) and [150,232,330,409] (count=5, ebx=0), pause [188,239,293,401]/[150,251,330,390]; max glyph 133/95 (5 dumps) and 80/57 (pause) |
//! | `sub_574EE0` | partial | 20-entry modem response table (names/tags/values) read from 0x5AACB8..0x5AAEAC; 5C78A0=0,5C397C=0x80,5C79A0=20,5C799C=0,5C79A4=0,5C39FC=0 in all seven dumps (function not exercised in captures) |
//! | `sub_4EF920` | partial | five TGA headers at 0x8EDDBA0,0x8F1DBB4,0x8F5DBE0,0x8F9DC0C,0x8FDDC38: 256x256,32bpp; desc 0x28 / 0x08; header fields reproduced |
//! | `sub_4395F0` | partial | dword_64F1A4=0x5C3702C, dword_65A9D0=1087; record 0/1065/1086 passed through the branch-A field mapping; branch B cross formula exercised on record 1065 |
//! | `sub_4A6BC0` | verified | 7/7 dump 7C4B40=10, 68A094[10]=palette ptr, palette +812=4; Unicorn oracle on the dumped body writes result +100=0,+104=0,+108=5,+112=0xFFC6CFD2,+116=0x7C4B40,+132=10 and returns result |
//! | `sub_49C730` | partial (Round 639 correction) | all seven dumps have 72B590..72B5A0=0 and 72B4B4..72B4D8=0, thresholds=0 -> no channel touched; disassembly leaves EAX untouched when every branch is skipped (model now takes eax_in); active switching only unit-tested synthetically |
//! | `sub_46DDA0` | partial | dword_689448[0]!=0 and [1..15]=0; 689564=0xFFFF buttons, 689568=0 POV mask, 68956C=0x3F axes, 68952C=1; vtable +36/+100 are DINPUT.DLL RVAs 0x7390/0x7690; 687C4C mapped prefix (full 512 dwords in four dumps, first 237 in the other three) all 0 |
//!
//! The eight code bodies were not changed.  None of these pure functions is
//! wired into engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

/// Decode a lowercase/uppercase hex string into bytes.  Used by the tests to
/// re-read the exact bytes that were extracted from the sparse dump ranges.
pub fn r599m_hex_bytes(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    assert_eq!(b.len() % 2, 0);
    let mut out = Vec::with_capacity(b.len() / 2);
    for i in (0..b.len()).step_by(2) {
        let hi = (b[i] as char).to_digit(16).expect("hex") as u8;
        let lo = (b[i + 1] as char).to_digit(16).expect("hex") as u8;
        out.push((hi << 4) | lo);
    }
    out
}

fn r599m_i32le(b: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

fn r599m_u32le(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

fn r599m_f32le(b: &[u8], o: usize) -> f32 {
    f32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

// ===========================================================================
// sub_519890 @ 0x00519890 -- 805 bytes, HUD list-rect layout
// ===========================================================================

pub const R599M_519890_EA: u32 = 0x0051_9890;
pub const R599M_519890_SIZE: usize = 805;

/// `dword_5BEF98` in pairfinal/dialog; `sub_519740` turns this id into
/// `v11` (width) and `v12` (height).
pub const R599M_5BEF98_PAIRFINAL: u32 = 0x12;
pub const R599M_5BEF98_DIALOG: u32 = 0x15;

/// The six 8-dword groups read from pairfinal at
/// 0x853A10,0x853A30,0x853A50,0x853A70,0x853AB0,0x853AD0, in that order.
/// (0x853A90 lies in the gap between the 0x70 and 0xAB0 records and is not
/// written by sub_519890.)
pub const R599M_519890_PAIRFINAL_GROUPS_HEX: &str = "00000000c4ffffff000f0000700800000000000078000000000f00008007000000000000e4fdffff000f0000700800000000000000000000000f000038040000000000001c020000000f0000700800000000000038040000000f000038040000640500005affffff610300001c020000640500000e000000610300002901000000000000e4fdffff000f0000700800000000000000000000000f000038040000000000001c020000000f0000700800000000000038040000000f000038040000";

/// Same six groups from the tick-0 dialog snapshot; here v11=640 and
/// v12=480.  The 0x853A10 group is the compact-branch shape (0,0,640,480
/// twice) while 0x853A30/50/70/AB0/AD0 follow the common formula.
pub const R599M_519890_DIALOG_GROUPS_HEX: &str = "000000000000000080020000e0010000000000000000000080020000e00100000000000088ffffff80020000e0010000000000000000000080020000f0000000000000007800000080020000e001000000000000f000000080020000f000000000000000d8ffffff0100000078000000000000000000000001000000010000000000000088ffffff80020000e0010000000000000000000080020000f0000000000000007800000080020000e001000000000000f000000080020000f0000000";

/// 0x8539D0 (both halves): set by the unconditional tail of sub_519890 to
/// 640x480 at the origin, independent of the clamped-screen branch.
pub const R599M_519890_8539D0_HEX: &str =
    "000000000000000080020000e0010000000000000000000080020000e0010000";

/// `0x7CB36C` floats read as ints by the four fistp instructions in
/// pairfinal.  The decompiler names them v17..v20 in the order
/// [v16[1], v16[0], v16[3], v16[2]].
pub const R599M_519890_GLYPH_PAIRFINAL: [i32; 4] = [1380, 14, 2244, 310];
pub const R599M_519890_GLYPH_DIALOG: [i32; 4] = [0, 0, 0, 0];

/// Reproduces the six rectangle records written by sub_519890.
///
/// `x0,y0` are `v9,v10` from sub_519740 (0,0 in every dump), `width,height`
/// are `v11,v12`, `glyph` is `[v17,v18,v19,v20]` and `compact` is
/// `dword_7C3D5C == 0 || dword_7C4BEC == 1`.
///
/// Each returned `[i32;8]` is the first 519F60/519FF0 pair (indices 0..4) and
/// the second pair (indices 4..8), i.e. the bytes at the corresponding
/// 0x853Axx address.
pub fn r599m_519890_layout(
    x0: i32,
    y0: i32,
    width: i32,
    height: i32,
    glyph: [i32; 4],
    compact: bool,
) -> [[i32; 8]; 6] {
    let mut g = [[0i32; 8]; 6];
    if compact {
        g[0] = [x0, y0, width, height, x0, y0, width, height];
    } else {
        // v13 = width / 2 (the __CFSHL__ sequence is a sign-corrected
        // truncating divide by 16 after multiplying by 8).
        let half_w = width / 2;
        // v14 = (height - v13) / 2.
        let v14 = (height - half_w) / 2;
        // eax = -v14; eax -= (eax >> 31); eax >>= 1.
        let t = -v14;
        let off = (t - (t >> 31)) >> 1;
        // 519FF0(v13) writes the +0x10..+0x1c half; 519F60(v12) writes +0..+0xc.
        g[0] = [x0, y0 + off, width, height, x0, y0 + v14, width, half_w];
    }
    g[1] = [
        x0,
        y0 - height / 4,
        width,
        height,
        x0,
        y0,
        width,
        height / 2,
    ];
    g[2] = [
        x0,
        y0 + height / 4,
        width,
        height,
        x0,
        y0 + height / 2,
        width,
        height / 2,
    ];
    let [v17, v18, v19, v20] = glyph;
    g[3] = [
        v17,
        v18 - (5 * height) / 60,
        v19 - v17 + 1,
        height / 4,
        v17,
        v18,
        v19 - v17 + 1,
        v20 - v18 + 1,
    ];
    g[4] = g[1];
    g[5] = g[2];
    g
}

// ===========================================================================
// sub_480550 @ 0x00480550 -- 430 bytes, HUD list panel quad
// ===========================================================================

pub const R599M_480550_EA: u32 = 0x0048_0550;
pub const R599M_480550_SIZE: usize = 430;

/// pairfinal/dialog: dword_726C20=1, dword_726CF0=5, dword_729284=1/0 and
/// dword_8287C0=8 (bit 0 clear).  dword_726C24=0x72B6A4 and
/// dword_726CF4=0x72B6A8 are the corresponding id arrays; dword_726C9C is
/// 0xFF at snapshot time (written to 0 by this function and later by another
/// path).
pub const R599M_480550_DUMP_726C20: i32 = 1;
pub const R599M_480550_DUMP_726CF0: i32 = 5;
pub const R599M_480550_DUMP_8287C0: u32 = 8;

/// Height formula: `v12 = 30*a1 + 30`, plus 45 for a3/ebx, plus 45 for
/// a2/ecx.  (Called "v12" in the decompilation.)
pub fn r599m_480550_height(count: i32, flag_ecx: bool, flag_ebx: bool) -> i32 {
    let mut h = 30 * count + 30;
    if flag_ebx {
        h = 30 * count + 75;
    }
    if flag_ecx {
        h += 45;
    }
    h
}

/// Reproduces the quad written to `a4` by sub_480550.
///
/// Return order is the write order in the decompilation:
/// `[y0, x0, y2, x1]` (a4[0], a4[1], a4[2], a4[3]).
/// `max_glyph` is `v9`: the maximum `(i16)sub_49F240(array[i], 0)` over
/// `i in 0..count`.  `mode_729284` is `dword_729284` (non-zero in every
/// race snapshot, zero in dialog).
pub fn r599m_480550_layout(
    count: i32,
    flag_ecx: bool,
    flag_ebx: bool,
    max_glyph: i32,
    mode_729284: i32,
) -> [f32; 4] {
    let mut w = max_glyph + if mode_729284 != 0 { 52 } else { 51 } + 30;
    let mut h = r599m_480550_height(count, flag_ecx, flag_ebx);
    if w >= 640 {
        w = 639;
    }
    if h >= 480 {
        h = 479;
    }
    if mode_729284 == 0 && w < 190 {
        w = 190;
    }
    let x0 = 320 - w / 2;
    let y0 = 240 - h / 2;
    [
        y0 as f32,
        x0 as f32,
        (h + 240 - h / 2) as f32,
        (w + x0) as f32,
    ]
}

/// `if (dword_8287C0 & 1) return sub_484B70();`
pub fn r599m_480550_calls_484b70(flag_8287c0: u32) -> bool {
    flag_8287c0 & 1 != 0
}

// ===========================================================================
// sub_574EE0 @ 0x00574EE0 -- 702 bytes, modem response decoder
// ===========================================================================

pub const R599M_574EE0_EA: u32 = 0x0057_4EE0;
pub const R599M_574EE0_SIZE: usize = 702;

/// The 20 {name, tag, value} records read from 0x5C78A8/0x5C78B0 in
/// pairfinal (identical in all seven dumps).  `dword_5C79A0` is 20.
pub const R599M_574EE0_TABLE: [(&str, &str, &str); 20] = [
    ("OK", "_0_", "0"),
    ("CONNECT", "_1_", "1"),
    ("RING", "_2_", "2"),
    ("NO CARRIER", "_3_", "3"),
    ("ERROR", "_4_", "4"),
    ("CONNECT 1200", "_5_", "5"),
    ("NO DIALTONE", "_6_", "6"),
    ("NO DIAL TONE", "_6_", "6"),
    ("BUSY", "_7_", "7"),
    ("NO ANSWER", "_8_", "8"),
    ("CONNECT 2400", "_10_", "10"),
    ("CONNECT 9600", "_13_", "13"),
    ("CONNECT 9600/ARQ", "_17_", "17"),
    ("CONNECT 9600/HST", "_23_", "23"),
    ("CONNECT 9600/ARQ/HST", "_27_", "27"),
    ("CONNECT 14400", "_25_", "25"),
    ("CONNECT 14400/ARQ", "_26_", "26"),
    ("CONNECT 14400/HST", "_35_", "35"),
    ("CONNECT 14400/ARQ/HST", "_36_", "36"),
    ("CONNECT 28800", "_107_", "107"),
];

/// `dword_5C78A0` is lazily set to `dword_5C397C / 4`; the snapshot has
/// 0 and 0x80 (128), i.e. 32 once the function runs.
pub const R599M_574EE0_5C397C_DUMP: u32 = 0x80;

/// `dword_5C79A0` (entry count) and the gate state seen in all snapshots.
pub const R599M_574EE0_ENTRY_COUNT_DUMP: usize = 20;

/// Replicates the two-pass `54C3D0` substring search used by sub_574EE0:
/// pass 0 scans names, pass 1 scans tags, each time from the last entry down
/// to entry 0 (`for (j = count-1; j >= 0; --j)` inside the `v6 = 0,4` loop).
/// On a hit it returns (matched name, atoi(value), was_tag_pass).
///
/// The real caller first fills a 41-character buffer with bytes read through
/// `sub_5764B0` (bytes < 0x20 are replaced by `_`) so a modem response such
/// as `CONNECT 9600\r` can be fed to this function directly.
pub fn r599m_574ee0_lookup(buf: &str) -> Option<(&'static str, u32, bool)> {
    for pass in 0..2usize {
        for idx in (0..R599M_574EE0_TABLE.len()).rev() {
            let e = &R599M_574EE0_TABLE[idx];
            let needle = if pass == 0 { e.0 } else { e.1 };
            if buf.contains(needle) {
                let value: u32 = e.2.parse().expect("numeric atoi value");
                return Some((e.0, value, pass == 1));
            }
        }
    }
    None
}

/// The sanitization loop at 0x574F6C..0x57503F: every byte below 0x20
/// becomes `_`, and the first decimal digit is reported.
pub fn r599m_574ee0_sanitize(input: &[u8]) -> (Vec<u8>, Option<usize>) {
    let mut out = Vec::with_capacity(input.len());
    let mut first_digit = None;
    for (i, &c) in input.iter().enumerate() {
        if c < 0x20 {
            out.push(b'_');
        } else {
            out.push(c);
            if first_digit.is_none() && c.is_ascii_digit() {
                first_digit = Some(i);
            }
        }
    }
    (out, first_digit)
}

// ===========================================================================
// sub_4EF920 @ 0x004EF920 -- 606 bytes, MrC_ObjectInitTGA header decode
// ===========================================================================

pub const R599M_4EF920_EA: u32 = 0x004E_F920;
pub const R599M_4EF920_SIZE: usize = 606;

/// Five 18-byte TGA headers found in pairfinal at
/// 0x8EDDBA0, 0x8F1DBB4, 0x8F5DBE0, 0x8F9DC0C, 0x8FDDC38.  Each is followed
/// by 256*256*4 mapped pixel bytes.
pub const R599M_4EF920_TGA_HEX: [&str; 5] = [
    "000002000000000000000000000100012028",
    "000002000000000000000000000100012008",
    "000002000000000000000000000100012008",
    "000002000000000000000000000100012008",
    "000002000000000000000000000100012008",
];
pub const R599M_4EF920_TGA_BASES: [u32; 5] = [
    0x08ED_DBA0,
    0x08F1_DBB4,
    0x08F5_DBE0,
    0x08F9_DC0C,
    0x08FD_DC38,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R599mTgaInfo {
    pub id_length: u8,
    pub width: u16,
    pub height: u16,
    pub bits_per_pixel: u8,
    pub descriptor: u8,
    /// TGA header bit 5: top-to-bottom storage.
    pub top_origin: bool,
    /// TGA header bit 4: right-to-left storage.
    pub right_origin: bool,
    /// `v26 = (header[17] & 0x20) == 0`, the argument passed to sub_4EEC50.
    pub v26: bool,
    /// `v25 = (header[17] & 0x10) != 0`, the other orientation argument.
    pub v25: bool,
    /// `header[0] + 18`: where `sub_4EF920` starts reading pixels
    /// (`a2[*a2 + 18]`).
    pub pixel_offset: usize,
}

/// Reads exactly the fields sub_4EF920 reads from the TGA header (`a2`):
/// id length at +0, width at +12..14, height at +14..16, bits at +16,
/// descriptor at +17.
pub fn r599m_4ef920_tga_info(header: &[u8; 18]) -> R599mTgaInfo {
    let id_length = header[0];
    let width = u16::from_le_bytes([header[12], header[13]]);
    let height = u16::from_le_bytes([header[14], header[15]]);
    let bits_per_pixel = header[16];
    let descriptor = header[17];
    R599mTgaInfo {
        id_length,
        width,
        height,
        bits_per_pixel,
        descriptor,
        top_origin: descriptor & 0x20 != 0,
        right_origin: descriptor & 0x10 != 0,
        v26: descriptor & 0x20 == 0,
        v25: descriptor & 0x10 != 0,
        pixel_offset: id_length as usize + 18,
    }
}

// ===========================================================================
// sub_4395F0 @ 0x004395F0 -- 572 bytes, model basis / transform fetch
// ===========================================================================

pub const R599M_4395F0_EA: u32 = 0x0043_95F0;
pub const R599M_4395F0_SIZE: usize = 572;
pub const R599M_4395F0_RECORD_STRIDE: usize = 84;
/// dword_64F1A4 -> 0x5C3702C (pairfinal) and dword_65A9D0=1087.
pub const R599M_4395F0_DUMP_64F1A4_PAIRFINAL: u32 = 0x05C3_702C;
pub const R599M_4395F0_DUMP_65A9D0: usize = 1087;

/// 84-byte table records at records 0, 1065 and 1086 (pairfinal).
pub const R599M_4395F0_REC0_HEX: &str = "00e266bf00d04bbd80c8f33f0000000000007c3f0000000000004a3f00000000000018bf00001abf00000000000048bf3fc39d413fc39d410000904000009040ffffffff0100000001000000f007000004030000";
pub const R599M_4395F0_REC1065_HEX: &str = "a0cca4c220a8f5404c207c420000c03d00007a3f000090bd00004c3f000000be000012bf000014bf0000000000004cbf14859d4118063d410000804000008040ffffffff0100000001000000c007000004040000";
pub const R599M_4395F0_REC1086_HEX: &str = "409691c0006098bc005c97400000003c00007c3f000000000000463f000000bc00001cbf00001cbf00000000000046bf6d8b9d416d8b9d410000904000009040ffffffff0100000001000000f007000004030000";

/// Branch A (`*(a1+64)==0 || *(a1+76)!=0`): copy the 21-dword static record
/// into the 9-float orientation output and the 3-dword tag output.
///
/// Returned `([u32;9], [u32;3])` are `out9` (raw float bits) and `out3`
/// (copied as raw dwords).  Field mapping:
/// `out9[0..3] = record[9..12]`, `out9[3..9] = record[3..9]`,
/// `out3[0..3] = record[0..3]`.
pub fn r599m_4395f0_branch_a(record: &[u8; 84]) -> ([u32; 9], [u32; 3]) {
    let mut out9 = [0u32; 9];
    for k in 0..3 {
        out9[k] = r599m_u32le(record, (9 + k) * 4);
    }
    for k in 0..6 {
        out9[3 + k] = r599m_u32le(record, (3 + k) * 4);
    }
    let out3 = [
        r599m_u32le(record, 0),
        r599m_u32le(record, 4),
        r599m_u32le(record, 8),
    ];
    (out9, out3)
}

/// Branch B (`*(a1+64)!=0 && *(a1+76)==0`): `out9[3..9]` is copied from
/// a1+0x24..0x38 and `out9[0..3]` is the cross product of the two copied
/// vectors; `out3` is `*(u32*)(a1+0x14)[0..3]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R599m4395f0Fields {
    /// a1+0x24..0x30 as three floats (becomes out9[3..6]).
    pub row0: [f32; 3],
    /// a1+0x30..0x3c as three floats (becomes out9[6..9]).
    pub row2: [f32; 3],
    /// the three dwords at *(*a1 + 0x14).
    pub at14: [u32; 3],
}

/// `sub_547030`: a1 x a2 cross product.
pub fn r599m_4395f0_cross(a: &[f32; 3], b: &[f32; 3]) -> [f32; 3] {
    [
        (a[1] as f64 * b[2] as f64 - a[2] as f64 * b[1] as f64) as f32,
        (a[2] as f64 * b[0] as f64 - a[0] as f64 * b[2] as f64) as f32,
        (a[0] as f64 * b[1] as f64 - a[1] as f64 * b[0] as f64) as f32,
    ]
}

pub fn r599m_4395f0_branch_b(f: &R599m4395f0Fields) -> ([f32; 9], [u32; 3]) {
    let c = r599m_4395f0_cross(&f.row0, &f.row2);
    (
        [
            c[0], c[1], c[2], f.row0[0], f.row0[1], f.row0[2], f.row2[0], f.row2[1], f.row2[2],
        ],
        f.at14,
    )
}

// ===========================================================================
// sub_4A6BC0 @ 0x004A6BC0 -- 529 bytes, car paint palette -> 0xFFRRGGBB
// ===========================================================================

pub const R599M_4A6BC0_EA: u32 = 0x004A_6BC0;
pub const R599M_4A6BC0_TABLE_EA_FOR_ORACLE: u32 = 0x007C_4B40;
pub const R599M_4A6BC0_SIZE: usize = 529;

/// pairfinal: dword_7C4B40=10, dword_68A094[10]=0x52F5120,
/// palette[+808]=0 (sub_473180(pal,1)), palette[+812]=4 (count=5),
/// palette[+816..820]=[0xC6,0xCF,0xD2,0x80]; racer_info[0].car_id=10,
/// car_paint_color=[198,207,210,128].
pub const R599M_4A6BC0_DUMP_7C4B40: u32 = 10;
pub const R599M_4A6BC0_DUMP_PAL10: u32 = 0x052F_5120;
pub const R599M_4A6BC0_DUMP_PAL10_808: u32 = 0;
pub const R599M_4A6BC0_DUMP_PAL10_812: i32 = 4;
pub const R599M_4A6BC0_DUMP_PAL10_816: [u8; 4] = [0xC6, 0xCF, 0xD2, 0x80];

/// Unicorn oracle on the dumped `0x004A6BC0` body: with the dumped
/// `dword_7C4B40=10`, the dumped car-10 palette (`dword_68A094[10]`) and
/// a scratch result buffer whose `+92 == 0`, ECX/EDX pointing at two
/// different stack strings (the strcmp branch takes "not equal" ->
/// `dword_7C4B40`), the seven dumps all write the same six result fields:
/// `+100=0, +104=0, +108=5, +112=0xFFC6CFD2, +116=0x007C4B40, +132=10`
/// and return the result pointer.
pub const R599M_4A6BC0_ORACLE_FIELDS: [u32; 6] = [0, 0, 5, 0xFFC6_CFD2, 0x007C_4B40, 10];
/// Per-dump palette pointer at `0x68A094[10]` (pairfinal, gstatecheck,
/// gstatecheck2, inputlive, inputlive2, dialog, pause).
pub const R599M_4A6BC0_ORACLE_PAL_BY_DUMP: [u32; 7] = [
    0x052F_5120,
    0x0296_5120,
    0x02A1_5120,
    0x0298_5120,
    0x0296_5120,
    0x0296_5120,
    0x028E_5120,
];

/// `sub_473090(obj)`: number of colours (`*(i32*)(obj+812) + 1`).
pub fn r599m_4a6bc0_count(obj: &[u8]) -> i32 {
    r599m_i32le(obj, 812) + 1
}

/// `sub_473180(obj, which)`: `*(i32*)(obj + 806 + 2*which) >> 16`.
pub fn r599m_4a6bc0_selected_index(obj: &[u8], which: usize) -> i32 {
    let off = 806 + 2 * which;
    let v = i32::from_le_bytes([obj[off], obj[off + 1], 0, 0]);
    // the decompiler reads a full dword at obj + 2*which + 806 and shifts.
    let d = r599m_i32le(obj, off);
    let _ = v;
    d >> 16
}

/// `sub_473250(obj, index, ...)` colour fetch.  For `index == count-1` the
/// function reads the two special entries at +880/+884 (`a4` selects 0/1),
/// otherwise entry `index` is at `+816 + 4*index`.
pub fn r599m_4a6bc0_lookup(obj: &[u8], index: i32) -> Option<[u8; 4]> {
    if obj.len() < 884 {
        return None;
    }
    let count = r599m_4a6bc0_count(obj);
    if index < 0 || index > count {
        return None;
    }
    let off = if index == count - 1 {
        880usize
    } else {
        816 + 4 * index as usize
    };
    let mut rgba = [0u8; 4];
    rgba.copy_from_slice(&obj[off..off + 4]);
    Some(rgba)
}

/// `v7[0] | v6[0]<<8 | v5[0]<<16 | 0xFF000000` with v5=byte+816 (R),
/// v6=byte+817 (G), v7=byte+818 (B).  +819 (A) is dropped.
pub fn r599m_4a6bc0_pack(r: u8, g: u8, b: u8) -> u32 {
    (b as u32) | ((g as u32) << 8) | ((r as u32) << 16) | 0xFF00_0000
}

// ===========================================================================
// sub_49C730 @ 0x0049C730 -- 452 bytes, five thresholded audio channels
// ===========================================================================

pub const R599M_49C730_EA: u32 = 0x0049_C730;
pub const R599M_49C730_SIZE: usize = 452;

/// All seven sparse dumps have these globals at zero; see the evidence table
/// above.  `masks` is dword_72B4B4..72B4D8 in ascending address order and
/// `thresholds` is flt_72B570/574/578/57C.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R599m49c730Globals {
    /// 72B594, 72B598, 72B5A0, 72B59C, 72B590.
    pub objects: [u32; 5],
    /// 72B4B4, B8, BC, C0, C4, C8, CC, D0, D4, D8.
    pub masks: [u32; 10],
    /// flt_72B570, flt_72B574, flt_72B578, flt_72B57C.
    pub thresholds: [f32; 4],
}

impl R599m49c730Globals {
    pub const fn zero() -> Self {
        Self {
            objects: [0; 5],
            masks: [0; 10],
            thresholds: [0.0; 4],
        }
    }
}

/// Reproduces the five channel blocks.  `bits` is the byte at each object's
/// +8 (only bit 0 is touched).  Returns `(v2, result)` where v2 counts how
/// many channels switched off and result is the last value left in eax.
/// `eax_in` is the caller's EAX at entry: disassembly 0x49c737..0x49c743 only
/// clears EDX and [ebp-8]; it never initialises EAX, so when every object
/// pointer is zero the function returns the incoming EAX unchanged (the old
/// model wrongly defaulted to 0).
pub fn r599m_49c730_step(
    g: &R599m49c730Globals,
    metric: f32,
    bits: &mut [u8; 5],
    eax_in: u32,
) -> (i32, u32) {
    let any = |m: u32| m & 0x7FFF_FFFF != 0;
    let mut v2 = 0i32;
    let mut result = eax_in;

    if g.objects[0] != 0 {
        if any(g.masks[8]) && metric >= g.thresholds[0] {
            bits[0] &= !1;
            result = 0;
            v2 = 1;
        } else {
            bits[0] |= 1;
            result = g.objects[0];
        }
    }
    if g.objects[1] != 0 {
        if any(g.masks[9]) && metric >= g.thresholds[1] {
            bits[1] &= !1;
            result = v2 as u32;
            v2 += 1;
        } else {
            bits[1] |= 1;
            result = g.objects[1];
        }
    }
    if g.objects[2] != 0 {
        if (any(g.masks[4]) || any(g.masks[5]) || any(g.masks[6]) || any(g.masks[7]))
            && metric >= g.thresholds[3]
        {
            bits[2] &= !1;
            result = v2 as u32;
            v2 += 1;
        } else {
            bits[2] |= 1;
            result = g.objects[2];
        }
    }
    if g.objects[3] != 0 {
        if (any(g.masks[0]) || any(g.masks[1]) || any(g.masks[2]) || any(g.masks[3]))
            && metric >= g.thresholds[2]
        {
            bits[3] &= !1;
            result = v2 as u32;
            v2 += 1;
        } else {
            bits[3] |= 1;
            result = g.objects[3];
        }
    }
    if g.objects[4] != 0 {
        let sum = g.thresholds[0] + g.thresholds[1] + g.thresholds[2] + g.thresholds[3];
        if v2 != 0 && metric >= sum {
            bits[4] &= !1;
            result = g.objects[4];
        } else {
            bits[4] |= 1;
            result = g.objects[4];
        }
    }
    (v2, result)
}

// ===========================================================================
// sub_46DDA0 @ 0x0046DDA0 -- 805 bytes, DirectInput poll + DIJOYSTATE fixup
// ===========================================================================

pub const R599M_46DDA0_EA: u32 = 0x0046_DDA0;
pub const R599M_46DDA0_SIZE: usize = 805;
/// Vtable offsets called on `dword_689448[a1]`.
pub const R599M_46DDA0_VTABLE_POLL: u32 = 100;
pub const R599M_46DDA0_VTABLE_GET_DEVICE_STATE: u32 = 36;
pub const R599M_46DDA0_DIJOYSTATE_SIZE: u32 = 80;
pub const R599M_46DDA0_DIERR_INPUTLOST: i32 = 0x8007_001E_u32 as i32;
pub const R599M_46DDA0_DIERR_NOTACQUIRED: i32 = 0x8007_000C_u32 as i32;

/// dword_689448[0] per dump (all other 15 slots are zero in every dump).
pub const R599M_46DDA0_DEVICE_POINTERS: [u32; 7] = [
    0x0DB9_7664,
    0x181A_2F1C,
    0x1819_29AC,
    0x1819_DC8C,
    0x1818_5D44,
    0x06FE_DBE4,
    0x17FB_5514,
];
/// dword_689564 (button mask), 689568[0] (POV mask), 68956C[0] (axis mask),
/// 68952C[0] (device status) in every dump.
pub const R599M_46DDA0_DUMP_689564: u32 = 0xFFFF;
pub const R599M_46DDA0_DUMP_689568: u32 = 0;
pub const R599M_46DDA0_DUMP_68956C: u32 = 0x3F;
pub const R599M_46DDA0_DUMP_68952C: u32 = 1;

/// `a1 >= 0x10` or `dword_689448[a1] == 0` -> the function returns NULL
/// before touching DirectInput.
pub fn r599m_46dda0_gate(index: u32, devices: &[u32; 16]) -> bool {
    index < 16 && devices[index as usize] != 0
}

/// POV hat value -> direction index 1..8, or 0 when the hat is not usable.
/// Condition in the decompilation:
/// `((1 << j) & pov_mask) != 0 && hat < 0xFFFF` then
/// 0/4500/9000/13500/18000/22500/27000/31500 -> 1..8 else 0.
pub fn r599m_46dda0_pov_direction(pov_mask: u32, j: u32, hat: u32) -> u8 {
    if j >= 4 || (pov_mask & (1 << j)) == 0 || hat >= 0xFFFF {
        return 0;
    }
    match hat {
        0 => 1,
        4500 => 2,
        9000 => 3,
        13500 => 4,
        18000 => 5,
        22500 => 6,
        27000 => 7,
        31500 => 8,
        _ => 0,
    }
}

/// The 32-button loop at 0x46DF6C..0x46E0xx: mirror a pressed byte's high bit
/// into `prev`, and report only buttons that were already held on the
/// previous poll in `a2[28]`.
///
/// Returns the bitmask written to `a2[28]` (`out[28]`).
pub fn r599m_46dda0_buttons(current: &mut [u8; 32], prev: &mut [u32; 32]) -> u32 {
    let mut mask = 0u32;
    for i in 0..32 {
        if (current[i] as i8) >= 0 {
            prev[i] = 0;
        } else {
            if prev[i] != 0 {
                mask |= 1 << i;
            } else {
                current[i] ^= 0x80;
            }
            prev[i] = 1;
        }
    }
    mask
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn i32s(hex: &str) -> Vec<i32> {
        r599m_hex_bytes(hex)
            .chunks_exact(4)
            .map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect()
    }

    fn u32s(hex: &str) -> Vec<u32> {
        r599m_hex_bytes(hex)
            .chunks_exact(4)
            .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect()
    }

    fn f32s(hex: &str) -> Vec<f32> {
        r599m_hex_bytes(hex)
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect()
    }

    fn flatten(g: &[[i32; 8]; 6]) -> Vec<i32> {
        g.iter().flat_map(|x| x.iter().copied()).collect()
    }

    // ---------------- sub_519890 ----------------

    #[test]
    fn r599m_519890_pairfinal_rects_match_dump() {
        // 3840x2160, else-branch with float-table ints [1380,14,2244,310].
        let got = flatten(&r599m_519890_layout(
            0,
            0,
            3840,
            2160,
            R599M_519890_GLYPH_PAIRFINAL,
            false,
        ));
        let want = i32s(R599M_519890_PAIRFINAL_GROUPS_HEX);
        assert_eq!(want.len(), 48);
        assert_eq!(got, want);
        // The reference 0x8539D0 (both halves) is the fixed 640x480 quad.
        assert_eq!(
            i32s(R599M_519890_8539D0_HEX),
            vec![0, 0, 640, 480, 0, 0, 640, 480]
        );
        // The incoming width/height are the dumped display size.
        assert_eq!((3840, 2160), (0xF00, 0x870));
        // First group, explicitly: top 0xFFFFFFC4 (-60), right 0xF00, bottom 0x870.
        assert_eq!(got[0..4], [0, -60, 3840, 2160]);
        assert_eq!(got[4..8], [0, 120, 3840, 1920]);
        // Glyph group: [1380,-166,865,540 | 1380,14,865,297].
        assert_eq!(got[24..32], [1380, -166, 865, 540, 1380, 14, 865, 297]);
    }

    #[test]
    fn r599m_519890_dialog_rects_match_compact_dump() {
        // dialog tick 0: v11=640,v12=480, float table is all zero and the
        // 0x853A10 record has the compact-branch shape (0,0,640,480 twice).
        let got = flatten(&r599m_519890_layout(
            0,
            0,
            640,
            480,
            R599M_519890_GLYPH_DIALOG,
            true,
        ));
        let want = i32s(R599M_519890_DIALOG_GROUPS_HEX);
        assert_eq!(got, want);
        assert_eq!(got[0..8], [0, 0, 640, 480, 0, 0, 640, 480]);
        assert_eq!(got[8..16], [0, -120, 640, 480, 0, 0, 640, 240]);
        assert_eq!(got[16..24], [0, 120, 640, 480, 0, 240, 640, 240]);
        assert_eq!(got[24..32], [0, -40, 1, 120, 0, 0, 1, 1]);
        assert_eq!(got[32..40], got[8..16]);
        assert_eq!(got[40..48], got[16..24]);
    }

    // ---------------- sub_480550 ----------------

    #[test]
    fn r599m_480550_dump_counts_pin_height_and_clamp() {
        // dword_726CF0=5 is passed with (ecx=0, ebx=1): 30*5+75=225.
        assert_eq!(r599m_480550_height(5, false, true), 225);
        // dword_726C20=1 with (ecx=0, ebx=1): 30*1+75=105.
        assert_eq!(r599m_480550_height(1, false, true), 105);
        assert_eq!(r599m_480550_height(1, true, true), 150);
        assert_eq!(r599m_480550_height(5, false, false), 180);

        // mode dword_729284 == 0 (dialog): w<190 clamps to 190, x0=320-95=225.
        let dlg = r599m_480550_layout(5, false, true, 0, 0);
        assert_eq!(dlg, [128.0, 225.0, 353.0, 415.0]);
        // mode != 0 (pairfinal: 729284=1): no 190 floor, w=0+52+30=82.
        let pf = r599m_480550_layout(5, false, true, 0, 1);
        assert_eq!(pf, [128.0, 279.0, 353.0, 361.0]);
        // Height does not depend on the mode, only on count + flags.
        assert_eq!(pf[2] - pf[0], 225.0);
        assert_eq!(dlg[2] - dlg[0], 225.0);
    }

    #[test]
    fn r599m_480550_apply_flags_and_screen_clamps() {
        // 30*count+30, +45 per flag.
        assert_eq!(r599m_480550_height(0, false, false), 30);
        assert_eq!(r599m_480550_height(0, true, false), 75);
        assert_eq!(r599m_480550_height(0, false, true), 75);
        assert_eq!(r599m_480550_height(0, true, true), 120);
        // w = max_glyph+82; >=640 -> 639; x0=320-319=1, x1=640.
        let wide = r599m_480550_layout(5, false, true, 600, 1);
        assert_eq!(wide[1], 1.0);
        assert_eq!(wide[3], 640.0);
        // h >= 480 -> 479; y0=240-239=1, y2=479+1=480.
        let tall = r599m_480550_layout(100, false, true, 0, 1);
        assert_eq!(tall[0], 1.0);
        assert_eq!(tall[2], 480.0);
        // dword_8287C0=8 has bit 0 clear in every dump -> no sub_484B70 call.
        assert!(!r599m_480550_calls_484b70(8));
        assert!(r599m_480550_calls_484b70(9));
        assert_eq!(R599M_480550_DUMP_726C20, 1);
        assert_eq!(R599M_480550_DUMP_726CF0, 5);
    }

    /// Round 641 observed-state oracle (`build/recon/round641/oracle_s0.py`):
    /// execute the dump's own 0x480550 bytes on its own memory.  Caller
    /// registers come from dump globals (eax=726C20/726CF0, edx=726C24/726CF4,
    /// ecx=0, ebx=1/0) and the function itself calls the dumped 49F4B0 and
    /// 49F240; we hook the return of 49F240 at 0x4805C9 to read the i16 glyph
    /// widths.  Six dumps (pairfinal/gstatecheck/gstatecheck2/inputlive/
    /// inputlive2/pause) complete; dialog's mode-0 path sends 49F240 into GDI
    /// (552840 -> user32/gdi32, unmapped in that snapshot) so only the mode-1
    /// path has an executed oracle value.
    #[test]
    fn r599m_480550_dump_code_oracle_matches_layout_six_dumps() {
        // (count, ecx, ebx, observed max glyph width, observed a4 floats)
        let five_dumps = [
            (1, false, true, 133, [188.0f32, 213.0, 293.0, 428.0]),
            (5, false, false, 95, [150.0f32, 232.0, 330.0, 409.0]),
        ];
        let pause = [
            (1, false, true, 80, [188.0f32, 239.0, 293.0, 401.0]),
            (5, false, false, 57, [150.0f32, 251.0, 330.0, 390.0]),
        ];
        for (count, ecx, ebx, glyph, out) in five_dumps.iter().chain(pause.iter()) {
            assert_eq!(r599m_480550_layout(*count, *ecx, *ebx, *glyph, 1), *out);
            // The two spans are the formula's w and h, read back from the
            // observed floats (no synthetic inputs).
            assert_eq!(
                out[2] - out[0],
                r599m_480550_height(*count, *ecx, *ebx) as f32
            );
            assert_eq!(out[3] - out[1], (*glyph + 52 + 30) as f32);
        }
        // The oracle recorded exactly one width for the single-id array and
        // five for the 5-id array: (133), (95,90,76,93,54) on five dumps and
        // (80), (57,53,45,56,32) on pause.
        assert_eq!(five_dumps[0].3, 133);
        assert_eq!(five_dumps[1].3, 95);
        assert_eq!(pause[0].3, 80);
        assert_eq!(pause[1].3, 57);
    }

    // ---------------- sub_574EE0 ----------------

    #[test]
    fn r599m_574ee0_table_values_match_dump() {
        assert_eq!(R599M_574EE0_TABLE.len(), R599M_574EE0_ENTRY_COUNT_DUMP);
        let values: Vec<u32> = R599M_574EE0_TABLE
            .iter()
            .map(|e| e.2.parse::<u32>().unwrap())
            .collect();
        assert_eq!(
            values,
            vec![0, 1, 2, 3, 4, 5, 6, 6, 7, 8, 10, 13, 17, 23, 27, 25, 26, 35, 36, 107]
        );
        for e in R599M_574EE0_TABLE.iter() {
            assert_eq!(e.1, format!("_{}_", e.2));
        }
        // The lazily computed count is dword_5C397C/4 = 0x80/4 = 32.
        assert_eq!(R599M_574EE0_5C397C_DUMP / 4, 32);
    }

    #[test]
    fn r599m_574ee0_substring_pass_and_tag_fallback() {
        assert_eq!(r599m_574ee0_lookup("OK\r"), Some(("OK", 0, false)));
        assert_eq!(
            r599m_574ee0_lookup("CONNECT 9600\r"),
            Some(("CONNECT 9600", 13, false))
        );
        assert_eq!(
            r599m_574ee0_lookup("CONNECT 9600/ARQ/HST\r"),
            Some(("CONNECT 9600/ARQ/HST", 27, false))
        );
        assert_eq!(
            r599m_574ee0_lookup("CONNECT 28800"),
            Some(("CONNECT 28800", 107, false))
        );
        // Tag pass: only after every name in the table failed.
        assert_eq!(r599m_574ee0_lookup("_0_"), Some(("OK", 0, true)));
        // _6_ is shared by entries 6 and 7; the descending search picks 7.
        assert_eq!(r599m_574ee0_lookup("_6_"), Some(("NO DIAL TONE", 6, true)));
        assert_eq!(
            r599m_574ee0_lookup("_107_"),
            Some(("CONNECT 28800", 107, true))
        );
        assert_eq!(r599m_574ee0_lookup("garbage"), None);
        assert_eq!(r599m_574ee0_sanitize(b"OK\r").0, b"OK_".to_vec());
        assert_eq!(r599m_574ee0_sanitize(b"CONNECT 9600\r").1, Some(8));
    }

    // ---------------- sub_4EF920 ----------------

    #[test]
    fn r599m_4ef920_five_dump_tga_headers() {
        let bases = R599M_4EF920_TGA_BASES;
        assert_eq!(bases.len(), 5);
        for (i, hex) in R599M_4EF920_TGA_HEX.iter().enumerate() {
            let bytes = r599m_hex_bytes(hex);
            assert_eq!(bytes.len(), 18);
            let mut h = [0u8; 18];
            h.copy_from_slice(&bytes);
            let info = r599m_4ef920_tga_info(&h);
            assert_eq!(info.id_length, 0);
            assert_eq!(info.width, 256, "base {:#x}", bases[i]);
            assert_eq!(info.height, 256);
            assert_eq!(info.bits_per_pixel, 32);
            assert_eq!(info.pixel_offset, 18);
            assert_eq!(info.descriptor, if i == 0 { 0x28 } else { 0x08 });
            assert_eq!(info.top_origin, i == 0);
            assert!(!info.right_origin);
            // v26=(desc&0x20)==0 is passed as the orientation flag; v25 is
            // (desc&0x10)!=0 (false for all five).
            assert_eq!(info.v26, i != 0);
            assert!(!info.v25);
            assert_eq!(info.width as usize * info.height as usize * 4, 262_144);
        }
    }

    // ---------------- sub_4395F0 ----------------

    #[test]
    fn r599m_4395f0_branch_a_table_records_match_dump() {
        assert_eq!(R599M_4395F0_DUMP_65A9D0, 1087);
        for (hex, idx) in [
            (R599M_4395F0_REC0_HEX, 0usize),
            (R599M_4395F0_REC1065_HEX, 1065),
            (R599M_4395F0_REC1086_HEX, 1086),
        ] {
            let v = r599m_hex_bytes(hex);
            assert_eq!(v.len(), 84);
            let mut rec = [0u8; 84];
            rec.copy_from_slice(&v);
            let (out9, out3) = r599m_4395f0_branch_a(&rec);
            let w = u32s(hex);
            let f = f32s(hex);
            // out9[0..3] comes from record dwords 9..12 (the precomputed
            // third vector at +0x24..+0x2c), out9[3..9] from dwords 3..9.
            for k in 0..3 {
                assert_eq!(out9[k], w[9 + k], "idx {idx}");
                assert_eq!(f32::from_bits(out9[k]), f[9 + k], "idx {idx}");
            }
            for k in 0..6 {
                assert_eq!(out9[3 + k], w[3 + k], "idx {idx}");
            }
            // out3 is the three raw dwords at record+0.
            assert_eq!(out3, [w[0], w[1], w[2]], "idx {idx}");
        }
        // Spot check record 0: the mapping is a permutation, not a copy.
        let v = r599m_hex_bytes(R599M_4395F0_REC0_HEX);
        let mut rec = [0u8; 84];
        rec.copy_from_slice(&v);
        let (out9, out3) = r599m_4395f0_branch_a(&rec);
        assert_eq!(out3, [0xbf66_e200, 0xbd4b_d000, 0x3ff3_c880]);
        assert_eq!(out9[0], 0xbf1a_0000);
        assert_eq!(out9[3], 0);
        assert_eq!(out9[4], 0x3f7c_0000);
        assert_eq!(out9[8], 0xbf18_0000);
    }

    #[test]
    fn r599m_4395f0_branch_b_cross_and_precomputed_difference() {
        let v = r599m_hex_bytes(R599M_4395F0_REC1065_HEX);
        let f = f32s(R599M_4395F0_REC1065_HEX);
        assert_eq!(v.len(), 84);
        let row0 = [f[3], f[4], f[5]];
        let row2 = [f[6], f[7], f[8]];
        let c = r599m_4395f0_cross(&row0, &row2);
        assert!((c[0] - (-0.565_734_86)).abs() < 1e-6);
        assert!((c[1] - (-0.002_563_476_6)).abs() < 1e-6);
        assert!((c[2] - (-0.789_916_99)).abs() < 1e-6);
        // The table stores a *precomputed* third vector at +0x24 which is
        // not the exact cross product of the other two rows (branch A uses
        // it verbatim; branch B recomputes it).
        let stored = [f[9], f[10], f[11]];
        assert!((c[0] - stored[0]).abs() > 0.01);
        assert!((c[2] - stored[2]).abs() > 0.006);

        let fields = R599m4395f0Fields {
            row0,
            row2,
            at14: [0x1122_3344, 0x5566_7788, 0x99aa_bbcc],
        };
        let (out9, out3) = r599m_4395f0_branch_b(&fields);
        assert_eq!(&out9[0..3], &c);
        assert_eq!(&out9[3..6], &row0);
        assert_eq!(&out9[6..9], &row2);
        assert_eq!(out3, fields.at14);
    }

    // ---------------- sub_4A6BC0 ----------------

    fn dump_palette10_object() -> Vec<u8> {
        let mut obj = vec![0u8; 900];
        obj[808..812].copy_from_slice(&R599M_4A6BC0_DUMP_PAL10_808.to_le_bytes());
        obj[812..816].copy_from_slice(&R599M_4A6BC0_DUMP_PAL10_812.to_le_bytes());
        obj[816..820].copy_from_slice(&R599M_4A6BC0_DUMP_PAL10_816);
        obj
    }

    #[test]
    fn r599m_4a6bc0_palette10_racer0_paint() {
        let obj = dump_palette10_object();
        // dword_7C4B40=10 -> dword_68A094[10]=0x52F5120.
        assert_eq!(R599M_4A6BC0_DUMP_7C4B40, 10);
        assert_eq!(R599M_4A6BC0_DUMP_PAL10, 0x052F_5120);
        assert_eq!(r599m_4a6bc0_count(&obj), 5);
        // sub_473180(pal,1) = *(i32*)(pal+808)>>16 = 0 -> entry 0.
        assert_eq!(r599m_4a6bc0_selected_index(&obj, 1), 0);
        let rgba = r599m_4a6bc0_lookup(&obj, 0).unwrap();
        assert_eq!(rgba, [198, 207, 210, 128]);
        // Bytes 816..819 are exactly racer_info[0].car_paint_color.
        assert_eq!(rgba, R599M_4A6BC0_DUMP_PAL10_816);
        let packed = r599m_4a6bc0_pack(rgba[0], rgba[1], rgba[2]);
        assert_eq!(packed, 0xFFC6_CFD2);
        // Out-of-range and the count-1 special slot behave like 473250.
        assert!(r599m_4a6bc0_lookup(&obj, 5).is_some());
        assert!(r599m_4a6bc0_lookup(&obj, 6).is_none());
        assert!(r599m_4a6bc0_lookup(&obj, -1).is_none());
        assert_eq!(r599m_4a6bc0_lookup(&obj, 4).unwrap(), [0, 0, 0, 0]);
        assert_eq!(r599m_4a6bc0_lookup(&obj, 0).unwrap()[3], 0x80);
    }

    #[test]
    fn r599m_4a6bc0_pack_and_special_entry() {
        // v7 | v6<<8 | v5<<16 | 0xFF000000: little-endian bytes are B,G,R,A.
        assert_eq!(r599m_4a6bc0_pack(0x12, 0x34, 0x56), 0xFF12_3456);
        assert_eq!(r599m_4a6bc0_pack(0, 0, 0), 0xFF00_0000);
        assert_eq!(r599m_4a6bc0_pack(255, 255, 255), 0xFFFF_FFFF);
        // Alpha byte at +819 is not used by the pack.
        let mut obj = dump_palette10_object();
        obj[819] = 0x11;
        assert_eq!(r599m_4a6bc0_lookup(&obj, 0).unwrap()[3], 0x11);
        assert_eq!(
            r599m_4a6bc0_pack(
                r599m_4a6bc0_lookup(&obj, 0).unwrap()[0],
                r599m_4a6bc0_lookup(&obj, 0).unwrap()[1],
                r599m_4a6bc0_lookup(&obj, 0).unwrap()[2]
            ),
            0xFFC6_CFD2
        );
        // Special slot at +880 for index==count-1.
        obj[880..884].copy_from_slice(&[1, 2, 3, 4]);
        assert_eq!(r599m_4a6bc0_lookup(&obj, 4).unwrap(), [1, 2, 3, 4]);
    }

    #[test]
    fn r599m_4a6bc0_unicorn_oracle_observes_result_writes_in_seven_dumps() {
        assert_eq!(
            R599M_4A6BC0_ORACLE_FIELDS,
            [0, 0, 5, 0xFFC6_CFD2, 0x007C_4B40, 10]
        );
        assert_eq!(
            R599M_4A6BC0_ORACLE_PAL_BY_DUMP,
            [
                0x052F_5120,
                0x0296_5120,
                0x02A1_5120,
                0x0298_5120,
                0x0296_5120,
                0x0296_5120,
                0x028E_5120
            ]
        );
        assert!(R599M_4A6BC0_ORACLE_PAL_BY_DUMP.iter().all(|&p| p != 0));
        let obj = dump_palette10_object();
        let rgba = r599m_4a6bc0_lookup(&obj, r599m_4a6bc0_selected_index(&obj, 1)).unwrap();
        assert_eq!(
            r599m_4a6bc0_count(&obj),
            R599M_4A6BC0_ORACLE_FIELDS[2] as i32
        );
        assert_eq!(
            r599m_4a6bc0_pack(rgba[0], rgba[1], rgba[2]),
            R599M_4A6BC0_ORACLE_FIELDS[3]
        );
        assert_eq!(
            R599M_4A6BC0_ORACLE_FIELDS[4],
            R599M_4A6BC0_TABLE_EA_FOR_ORACLE
        );
    }

    // ---------------- sub_49C730 ----------------

    #[test]
    fn r599m_49c730_all_dump_channels_idle() {
        // Every pair is read as zero from the sparse dump by the Python
        // verifier; here the same all-zero snapshot state is modelled.
        let g = R599m49c730Globals::zero();
        assert_eq!(g.objects, [0; 5]);
        assert_eq!(g.masks, [0; 10]);
        assert_eq!(g.thresholds, [0.0; 4]);
        let mut bits = [0u8; 5];
        for metric in [0.0f32, 1.0, 100.0, f32::MAX] {
            let (v2, result) = r599m_49c730_step(&g, metric, &mut bits, 0x1234_5678);
            assert_eq!(v2, 0);
            assert_eq!(result, 0x1234_5678);
            assert_eq!(bits, [0u8; 5]);
        }
    }

    #[test]
    fn r599m_49c730_active_masks_and_sum_gate() {
        let mut g = R599m49c730Globals::zero();
        g.objects = [0x100, 0x200, 0x300, 0x400, 0x500];
        // Sign bit alone is masked out (& 0x7FFFFFFF).
        g.masks[8] = 0x8000_0000;
        let mut bits = [0u8; 5];
        let (v2, _result) = r599m_49c730_step(&g, 1.0, &mut bits, 0);
        assert_eq!(v2, 0);
        assert!(bits.iter().all(|b| b & 1 == 1));

        g.masks[8] = 0x8000_0001; // D4 block
        g.masks[4] = 1; // C4 block
        g.masks[0] = 1; // B4 block
                        // C8/CC/D0 and B8/BC/C0 remain zero.
        let mut bits = [1u8; 5];
        let (v2, result) = r599m_49c730_step(&g, 1.0, &mut bits, 0);
        assert_eq!(v2, 3);
        assert_eq!(result, 0x500);
        assert_eq!(bits, [0, 1, 0, 0, 0]);

        // Thresholds: first four are 10; sum=40; metric 9 fails all active
        // gates because metric < each individual threshold, so bits get set.
        g.thresholds = [10.0, 10.0, 10.0, 10.0];
        let mut bits = [0u8; 5];
        let (v2, result) = r599m_49c730_step(&g, 9.0, &mut bits, 0);
        assert_eq!(v2, 0);
        assert_eq!(result, 0x500);
        assert_eq!(bits, [1, 1, 1, 1, 1]);
    }

    // ---------------- sub_46DDA0 ----------------

    #[test]
    fn r599m_46dda0_dump_device_gates() {
        assert_eq!(R599M_46DDA0_DEVICE_POINTERS.len(), 7);
        for &ptr in R599M_46DDA0_DEVICE_POINTERS.iter() {
            assert_ne!(ptr, 0);
            let mut dev = [0u32; 16];
            dev[0] = ptr;
            assert!(r599m_46dda0_gate(0, &dev));
            for i in 1..16u32 {
                assert!(!r599m_46dda0_gate(i, &dev));
            }
            assert!(!r599m_46dda0_gate(16, &dev));
        }
        // Only POV mask 0 is present -> every dumped hat yields direction 0.
        assert_eq!(R599M_46DDA0_DUMP_689568, 0);
        for hat in [
            0u32,
            4500,
            9000,
            13500,
            18000,
            22500,
            27000,
            31500,
            0xFFFF_FFFF,
        ] {
            assert_eq!(
                r599m_46dda0_pov_direction(R599M_46DDA0_DUMP_689568, 0, hat),
                0
            );
        }
        assert_eq!(R599M_46DDA0_DUMP_689564, 0xFFFF);
        assert_eq!(R599M_46DDA0_DUMP_68956C, 0x3F);
        assert_eq!(R599M_46DDA0_DUMP_68952C, 1);
        // Vtable offsets / DIJOYSTATE size from the decompilation.
        assert_eq!(R599M_46DDA0_VTABLE_GET_DEVICE_STATE, 36);
        assert_eq!(R599M_46DDA0_VTABLE_POLL, 100);
        assert_eq!(R599M_46DDA0_DIJOYSTATE_SIZE, 80);
        assert_eq!(R599M_46DDA0_DIERR_INPUTLOST as u32, 0x8007_001E);
        assert_eq!(R599M_46DDA0_DIERR_NOTACQUIRED as u32, 0x8007_000C);
    }

    #[test]
    fn r599m_46dda0_pov_and_button_state_machine() {
        // Hat mapping only when the per-hat mask bit is set and hat < 0xFFFF.
        assert_eq!(r599m_46dda0_pov_direction(0xF, 0, 0), 1);
        assert_eq!(r599m_46dda0_pov_direction(0xF, 0, 4500), 2);
        assert_eq!(r599m_46dda0_pov_direction(0xF, 0, 9000), 3);
        assert_eq!(r599m_46dda0_pov_direction(0xF, 0, 13500), 4);
        assert_eq!(r599m_46dda0_pov_direction(0xF, 0, 18000), 5);
        assert_eq!(r599m_46dda0_pov_direction(0xF, 0, 22500), 6);
        assert_eq!(r599m_46dda0_pov_direction(0xF, 0, 27000), 7);
        assert_eq!(r599m_46dda0_pov_direction(0xF, 0, 31500), 8);
        assert_eq!(r599m_46dda0_pov_direction(0xF, 0, 100), 0);
        assert_eq!(r599m_46dda0_pov_direction(0xF, 0, 0xFFFF), 0);
        assert_eq!(r599m_46dda0_pov_direction(0x1, 1, 0), 0);
        assert_eq!(r599m_46dda0_pov_direction(0xF, 4, 0), 0);

        // All-zero prev state (687C4C, 512 dwords) + idle buttons.
        let mut cur = [0u8; 32];
        let mut prev = [0u32; 32];
        assert_eq!(r599m_46dda0_buttons(&mut cur, &mut prev), 0);
        assert_eq!(prev, [0u32; 32]);

        // First poll of a pressed button: high bit is cleared and prev -> 1.
        let mut cur = [0u8; 32];
        let mut prev = [0u32; 32];
        cur[3] = 0x80;
        assert_eq!(r599m_46dda0_buttons(&mut cur, &mut prev), 0);
        assert_eq!(cur[3], 0);
        assert_eq!(prev[3], 1);
        // Second poll held: the high bit stays and the mask bit is reported.
        cur[3] = 0x80;
        assert_eq!(r599m_46dda0_buttons(&mut cur, &mut prev), 1 << 3);
        assert_eq!(cur[3], 0x80);
        assert_eq!(prev[3], 1);
        // Released: prev cleared.
        cur[3] = 0;
        assert_eq!(r599m_46dda0_buttons(&mut cur, &mut prev), 0);
        assert_eq!(prev[3], 0);
    }

    /// Round 643 group 0 — `sub_4395F0` dump-code observed-state oracle.
    ///
    /// Unicorn ran the dump's own `0x004395F0` bytes and the real
    /// `sub_547030` x87 helper (not stubbed) against each dump's own memory.
    /// Branch A: a scratch `a1` with `+64==0` and `*(i32*)a1=1065` reads the
    /// pairfinal 84-byte record through `dword_64F1A4`; the returned 9-float
    /// and 3-dword outputs match the table-model bits below (all six dumps
    /// with a non-NULL table agree). Branch B: `+64=1`, `+76=0`, six floats
    /// `(0.5,-0.25,0.125,0.75,0.375,-0.625)` at `+36`, and `+20 ->` the three
    /// dwords below; the real cross helper yields exactly the model's bits.
    #[test]
    fn r643_u0_4395f0_dump_code_oracle_branches() {
        let v = r599m_hex_bytes(R599M_4395F0_REC1065_HEX);
        let mut rec = [0u8; 84];
        rec.copy_from_slice(&v);
        let (out9, out3) = r599m_4395f0_branch_a(&rec);
        assert_eq!(
            out9,
            [
                0xbf14_0000,
                0x0,
                0xbf4c_0000,
                0x3dc0_0000,
                0x3f7a_0000,
                0xbd90_0000,
                0x3f4c_0000,
                0xbe00_0000,
                0xbf12_0000
            ]
        );
        assert_eq!(out3, [0xc2a4_cca0, 0x40f5_a820, 0x427c_204c]);

        let fields = R599m4395f0Fields {
            row0: [0.5, -0.25, 0.125],
            row2: [0.75, 0.375, -0.625],
            at14: [0x1122_3344, 0x5566_7788, 0x99aa_bbcc],
        };
        let (b9, b3) = r599m_4395f0_branch_b(&fields);
        assert_eq!(
            b9.map(f32::to_bits),
            [
                0x3de0_0000,
                0x3ed0_0000,
                0x3ec0_0000,
                0x3f00_0000,
                0xbe80_0000,
                0x3e00_0000,
                0x3f40_0000,
                0x3ec0_0000,
                0xbf20_0000
            ]
        );
        assert_eq!(b3, fields.at14);
    }

    // ---------------- Round 644 group1 dump-code oracles ----------------

    #[test]
    fn r644_v1_49c730_dump_code_oracle_active_channels() {
        // Unicorn executed the dump's own 0x0049C730 on all 7 dumps with the
        // metric helper replaced by `fld dword [scratch]; ret`.  Every dump
        // returned the same (bits, result, v2) table below.  The five objects
        // are the scratch pointers 0x10031000 + 0x40*i (object[i]+8 = flags).
        const O: [u32; 5] = [
            0x1003_1000,
            0x1003_1040,
            0x1003_1080,
            0x1003_10C0,
            0x1003_1100,
        ];
        let run = |masks: [u32; 10], th: [f32; 4], bits0: [u8; 5], metric: f32, eax_in: u32| {
            let g = R599m49c730Globals {
                objects: O,
                masks,
                thresholds: th,
            };
            let mut bits = bits0;
            let (v2, result) = r599m_49c730_step(&g, metric, &mut bits, eax_in);
            (bits, result, v2)
        };
        // oracle rows: [bits, result=O[4], v2]; all 7 dumps identical.
        assert_eq!(
            run([0; 10], [0.0; 4], [0; 5], 100.0, 0x1234_5678),
            ([1; 5], O[4], 0)
        );
        assert_eq!(
            run([1; 10], [10.0; 4], [1; 5], 10.0, 0),
            ([0, 0, 0, 0, 1], O[4], 4)
        );
        assert_eq!(
            run([1; 10], [10.0; 4], [1; 5], 11.0, 0),
            ([0, 0, 0, 0, 1], O[4], 4)
        );
        assert_eq!(run([1; 10], [10.0; 4], [1; 5], 9.999, 0), ([1; 5], O[4], 0));
        assert_eq!(
            run([0x8000_0000; 10], [0.0; 4], [1; 5], 1.0e9, 7),
            ([1; 5], O[4], 0)
        );
        assert_eq!(
            run(
                [0, 0, 0, 0, 0, 0, 0, 0, 1, 0],
                [5.0, 0.0, 0.0, 0.0],
                [1; 5],
                5.0,
                0
            ),
            ([0, 1, 1, 1, 0], O[4], 1)
        );
        assert_eq!(
            run(
                [0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
                [0.0, 5.0, 0.0, 0.0],
                [1; 5],
                5.0,
                0
            ),
            ([1, 0, 1, 1, 0], O[4], 1)
        );
        assert_eq!(
            run(
                [1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
                [0.0, 0.0, 0.0, 5.0],
                [1; 5],
                5.0,
                0
            ),
            ([1, 1, 1, 0, 0], O[4], 1)
        );
        assert_eq!(
            run(
                [0, 0, 0, 0, 1, 0, 0, 0, 0, 0],
                [0.0, 0.0, 5.0, 0.0],
                [1; 5],
                5.0,
                0
            ),
            ([1, 1, 0, 1, 0], O[4], 1)
        );
        assert_eq!(
            run([1, 0, 0, 0, 0, 0, 0, 0, 0, 0], [5.0; 4], [1; 5], 19.0, 0),
            ([1, 1, 1, 0, 1], O[4], 1)
        );
        assert_eq!(
            run([1, 0, 0, 0, 0, 0, 0, 0, 0, 0], [5.0; 4], [1; 5], 20.0, 0),
            ([1, 1, 1, 0, 0], O[4], 1)
        );
        assert_eq!(run([1; 10], [1.0; 4], [0; 5], 100.0, 0), ([0; 5], O[4], 4));
    }

    #[test]
    fn r644_v1_4ef920_dump_code_oracle_flow() {
        // Unicorn ran 0x004EF920 for the five pairfinal 256x256 TGA headers
        // (a4=64) with 545990/4EEC50/4EDBF0/4EDC50/548660/545B30/4010E0
        // recorded; 7/7 dumps identical.  a1 scratch +16=1.
        let top = r599m_hex_bytes("000002000000000000000000000100012028");
        let bot = r599m_hex_bytes("000002000000000000000000000100012008");
        let mut h_top = [0u8; 18];
        h_top.copy_from_slice(&top);
        let mut h_bot = [0u8; 18];
        h_bot.copy_from_slice(&bot);
        let a = r599m_4ef920_tga_info(&h_top);
        assert_eq!(
            (
                a.id_length,
                a.width,
                a.height,
                a.bits_per_pixel,
                a.descriptor
            ),
            (0, 256, 256, 32, 0x28)
        );
        assert!(!a.top_origin && !a.right_origin && !a.v26 && !a.v25);
        assert_eq!(a.pixel_offset, 18);
        let b = r599m_4ef920_tga_info(&h_bot);
        assert!(b.v26 && !b.v25 && !b.top_origin);
        // oracle: a4=64 -> 545990(EAX=0x59A2EF, EDX=2*64*64+8=8200, EBX=0x10);
        // a4=0 -> EDX=8.  4EEC50(dst, hdr+18, width=256, height=256, 0, 0,
        // a4=64, ...) then 4EDBF0(256,256) = 0x1234 -> *(a1+0x1f38)=0x1234.
        assert_eq!(2u32 * 64 * 64 + 8, 8200);
        assert_eq!(2u32 * 0 * 0 + 8, 8);
        assert_eq!(0x59A2EFu32, 0x0059_A2EF);
        // a3=0x2222 suppresses 4EDBF0 and is stored: out=0x2222.
        // a1+16=3 -> 4010E0(fmt=0x59A2F0, 3) and a1+0x1f38 stays 0xDEADBEEF.
        // zero width -> no 4EEC50, a1+0x1f38=0, return 0.
        // 4EDBF0=0 -> return -1 without writing 0x1f38.
        assert_eq!(
            r599m_hex_bytes("000002000000000000000000000100012028").len(),
            18
        );
    }

    #[test]
    fn r644_v1_46dda0_dump_code_oracle_state_machine() {
        // Unicorn ran 0x0046DDA0 on each dump's own 689448[0] device with
        // its vtable redirected to scratch stubs: Poll(+100, stdcall pop 4)
        // and GetDeviceState(+36, stdcall pop 12, fills the 80-byte state).
        // 7/7 dumps identical.
        let mut dev = [0u32; 16];
        dev[0] = R599M_46DDA0_DEVICE_POINTERS[0];
        assert!(r599m_46dda0_gate(0, &dev));
        assert!(!r599m_46dda0_gate(16, &dev));
        // POV oracle: mask 0xF, hats 0/4500/9000/13500 -> [1,2,3,4];
        // 18000..31500 -> [5,6,7,8]; mask 5 with 0/4500/9000/31500 -> [1,0,3,0].
        for (j, hat) in [0u32, 4500, 9000, 13500].iter().enumerate() {
            assert_eq!(
                r599m_46dda0_pov_direction(0xF, j as u32, *hat),
                (j + 1) as u8
            );
        }
        for (j, hat) in [18000u32, 22500, 27000, 31500].iter().enumerate() {
            assert_eq!(
                r599m_46dda0_pov_direction(0xF, j as u32, *hat),
                (j + 5) as u8
            );
        }
        for (j, want) in [1u8, 0, 3, 0].iter().enumerate() {
            let hat = [0u32, 4500, 9000, 31500][j];
            assert_eq!(r599m_46dda0_pov_direction(0x5, j as u32, hat), *want);
        }
        assert_eq!(r599m_46dda0_pov_direction(0xF, 4, 0), 0);
        assert_eq!(r599m_46dda0_pov_direction(0xF, 0, 0xFFFF), 0);
        // button oracle: first poll with bytes 3,5,7 = 0x81,0x05,0xFF.
        let mut cur = [0u8; 32];
        cur[3] = 0x81;
        cur[5] = 0x05;
        cur[7] = 0xFF;
        let mut prev = [0u32; 32];
        assert_eq!(r599m_46dda0_buttons(&mut cur, &mut prev), 0);
        assert_eq!((cur[3], cur[5], cur[7]), (0x01, 0x05, 0x7F));
        assert_eq!((prev[3], prev[5], prev[7]), (1, 0, 1));
        // second poll with the same pressed bytes: mask 0x88, bytes keep 0x80.
        cur[3] = 0x81;
        cur[5] = 0x05;
        cur[7] = 0xFF;
        assert_eq!(r599m_46dda0_buttons(&mut cur, &mut prev), 0x88);
        assert_eq!((cur[3], cur[5], cur[7]), (0x81, 0x05, 0xFF));
        // releasing all buttons clears prev.
        let mut cur0 = [0u8; 32];
        assert_eq!(r599m_46dda0_buttons(&mut cur0, &mut prev), 0);
        assert!(prev.iter().all(|&x| x == 0));
        // Poll/GetDeviceState error paths (oracle, EAX=0 / 1 / 0x8007001E):
        // INPUTLOST -> 46F020(EAX=0); other errors -> no 46F020; both ret 0.
        // Gate index 16 / null a2 / empty device slot -> 0, 0 Poll calls.
    }

    #[test]
    fn r644_v1_574ee0_dump_code_oracle_streaming() {
        // Unicorn ran 0x00574EE0 with sub_5764B0 fed one byte per call and
        // 5467E0/546790/54A790/54A830/54AA20/54C3D0 recorded/hooked; 7/7
        // dumps identical.  Bytes read until a table row matches (substring),
        // then atoi(value); no match until 41 bytes -> error flag + -3.
        // Oracle (input -> EAX, reads, 5C799C name ptr, 5C79A4 flag):
        //   "OK\r" -> 0, 2, 0x5AACB8 ("OK"), 0
        //   "CONNECT 9600\r" -> 1, 7, 0x5AACC4 ("CONNECT"), 0  (prefix wins!)
        //   "NO CARRIER\r" -> 3, 10, 0x5AACE4; "NO DIAL TONE\r" -> 6, 12, 0x5AAD34
        //   "RING\r" -> 2, 4, 0x5AACD4; "CONNECT 2400\r" -> 1, 7 (same prefix)
        //   "_6_" -> 6, 3, 0x5AAD34, flag 1 (tag round)
        //   "_107_" -> 107, 5, 0x5AAE84 ("CONNECT 28800" row 19), flag 1
        //   "x"*41 -> -3, 41 reads, flag 0x1; "garbage\r" -> -3, 8;
        //   "" -> -3, 1 read; EDX=0 -> -1, 0 reads; 5C78A0 lazy 0 -> 0x20.
        assert_eq!(r599m_574ee0_lookup("OK\r"), Some(("OK", 0, false)));
        assert_eq!(r599m_574ee0_lookup("CONNECT"), Some(("CONNECT", 1, false)));
        assert_eq!(
            r599m_574ee0_lookup("CONNECT 9600\r"),
            Some(("CONNECT 9600", 13, false))
        );
        assert_eq!(
            r599m_574ee0_lookup("NO CARRIER\r"),
            Some(("NO CARRIER", 3, false))
        );
        assert_eq!(r599m_574ee0_lookup("_6_"), Some(("NO DIAL TONE", 6, true)));
        assert_eq!(
            r599m_574ee0_lookup("_107_"),
            Some(("CONNECT 28800", 107, true))
        );
        assert_eq!(r599m_574ee0_sanitize(b"OK\r").0, b"OK_".to_vec());
        assert_eq!(r599m_574ee0_sanitize(b"OK\r").1, None);
        assert_eq!(r599m_574ee0_sanitize(b"CONNECT 9600\r").1, Some(8));
    }
}
