//! Retail 4.50 alignment batch 207 (`0x00480000..0x00500000`).
//!
//! Each item restates one Hex-Rays body from `re/decompiled/all/*.c` for an
//! entry that was still `untouched`, non-library, non-thunk and
//! `decompiled_ok` in `docs/data/function_inventory.json`.  Constants marked
//! "pairfinal" were read from the `pairfinal.full.bin` memory snapshot at the
//! original virtual address; the tests assert the integer / float bit patterns,
//! loop bounds, thresholds, offsets and colour values numerically.  No
//! screenshot, MAE or SSIM signal is involved.

#![allow(dead_code)]

/// `sub_4801D0` (0x004801D0): colour ramp for the HUD level bar.
///
/// The decompiled body computes `v7 = (176 * level / 255) << 24` for
/// `level < 255` and then emits four fixed four-colour fill tuples.  At
/// `level >= 255` two fixed palettes are used.  Returns the five quads in
/// call order together with the final text colour `(level << 24) + 0xFFFFFF`;
/// the UI branch additionally reports the positions computed from pairfinal
/// `flt_596023 = 105.0` and `flt_596027 = 35.0`.
#[derive(Debug, Clone, PartialEq)]
pub struct HudBarPlan {
    pub palette: [[i32; 4]; 5],
    pub final_color: i32,
    pub x: i32,
    pub y: i32,
    /// UI text call: `[x1, x2, y_raw, x2]`, eight float bit patterns, texture
    /// selector (pairfinal `dword_7CB094 = 0x10DC`) and final colour.
    pub glyph: Option<([i32; 4], [u32; 8], u32, i32)>,
}

pub fn sub_4801d0(anchor: [f32; 2], level: i32, ui_mode: bool) -> HudBarPlan {
    let x = anchor[0] as i32;
    let y = anchor[1] as i32;
    let first = hud_bar_palette(level);
    let palette = [
        first,
        [-871_890_896; 4],
        [-16_299_363, -16_446_909, -16_446_909, -16_299_363],
        [-871_890_896; 4],
        [-16_299_363, -16_299_363, -16_446_909, -16_446_909],
    ];
    let final_color = level.wrapping_shl(24).wrapping_add(0x00FF_FFFF);
    let glyph = if ui_mode {
        let y_raw = y.wrapping_sub(51);
        let x2 = x.wrapping_sub(27);
        let gy = (y_raw as f64 + 105.0) as i32;
        let gx = (x2 as f64 + 35.0) as i32;
        Some((
            [gy, gx, y_raw, gx],
            [
                1_058_406_400,
                1_059_192_832,
                1_065_287_680,
                1_059_192_832,
                1_065_287_680,
                1_061_486_592,
                1_058_406_400,
                1_061_486_592,
            ],
            0x10DC,
            final_color,
        ))
    } else {
        None
    };
    HudBarPlan {
        palette,
        final_color,
        x,
        y,
        glyph,
    }
}

fn hud_bar_palette(level: i32) -> [i32; 4] {
    if level >= 255 {
        [
            -1_342_177_092,
            -1_342_177_092,
            -1_338_101_672,
            -1_338_101_672,
        ]
    } else {
        let v = (176i32.wrapping_mul(level) / 255).wrapping_shl(24);
        [
            v.wrapping_add(188),
            v.wrapping_add(188),
            v.wrapping_add(4_075_608),
            v.wrapping_add(4_075_608),
        ]
    }
}

/// `sub_481C50` (0x00481C50): keyboard navigation for one list.
///
/// Key codes are compared as unsigned 16-bit values exactly like the
/// decompiler: `13` activates, `27` returns 3, `0x4800` / `19200` move to the
/// previous valid row and `0x4D00` / `20480` move to the next valid row.  The
/// loops wrap at `count` and skip rows rejected by `valid`.
pub fn sub_481c50(
    key: u16,
    current: &mut i32,
    count: i32,
    mut valid: impl FnMut(i32) -> bool,
    mut on_activate: impl FnMut(i32) -> bool,
    mut changed: impl FnMut(i32),
) -> i32 {
    if key < 0x4800 {
        if key == 13 {
            if *current == -1 || valid(*current) {
                let _ = on_activate(*current);
                return 1;
            }
        } else if key == 27 {
            return 3;
        }
        return 0;
    }
    if key == 0x4800 || key == 19200 {
        loop {
            let v = if current.wrapping_sub(1) < 0 {
                count - 1
            } else {
                current.wrapping_sub(1)
            };
            *current = v;
            if valid(v) {
                changed(v);
                break;
            }
        }
        return 0;
    }
    if key == 0x4D00 || key == 20480 {
        loop {
            let mut v = current.wrapping_add(1);
            if v > count - 1 {
                v = 0;
            }
            *current = v;
            if valid(v) {
                changed(v);
                break;
            }
        }
        return 0;
    }
    0
}

/// The two global save blocks touched by `sub_485550`, `sub_485480` and
/// `sub_4856F0`: a 3868-byte block starting at `dword_7C3C10` and the eight
/// dwords `dword_7C4B54..7C4B60` / `dword_7C4BA8..7C4BB4`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RetailSaveBlock {
    pub payload: [u8; 3868],
    pub aux: [i32; 8],
}

impl RetailSaveBlock {
    pub fn zeroed() -> Self {
        Self {
            payload: [0u8; 3868],
            aux: [0; 8],
        }
    }

    pub fn payload_i32(&self, offset: usize) -> i32 {
        i32::from_le_bytes(
            self.payload[offset..offset + 4]
                .try_into()
                .expect("four-byte field"),
        )
    }

    fn set_payload_i32(&mut self, offset: usize, value: i32) {
        self.payload[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }
}

/// `sub_485550` (0x00485550): save a 3868-byte + 8-dword snapshot, run the
/// setup and commit callbacks and, only on a nonzero commit result, restore
/// the snapshot and write the sign-extended 16-bit score to both
/// `dword_7C3C14` (payload +4) and `dword_7C4B28` (payload +3864).
pub fn sub_485550(
    current: &mut RetailSaveBlock,
    mut prepare: impl FnMut(&mut RetailSaveBlock),
    mut commit: impl FnMut(&mut RetailSaveBlock) -> i32,
    score: impl FnOnce() -> i16,
) -> i32 {
    let snapshot = *current;
    prepare(current);
    let result = commit(current);
    if result != 0 {
        *current = snapshot;
        let v = score() as i32;
        current.set_payload_i32(4, v);
        current.set_payload_i32(3864, v);
        1
    } else {
        result
    }
}

/// `sub_485480` (0x00485480): the direct-load variant of the 3868-byte save
/// block.  Missing device (`sub_547DE0()==0`) or missing save
/// (`sub_548640(payload[0])==0`) returns 0 without touching the block.
pub fn sub_485480(
    current: &mut RetailSaveBlock,
    mut device_ready: impl FnMut() -> bool,
    mut lookup_save: impl FnMut(u32) -> bool,
    mut compatible: impl FnMut() -> bool,
    mut flush_967: impl FnMut(i32),
    mut close: impl FnMut(i32),
) -> i32 {
    let snapshot = *current;
    if !device_ready() {
        return 0;
    }
    let id = u32::from_le_bytes(snapshot.payload[0..4].try_into().expect("id"));
    if !lookup_save(id) {
        return 0;
    }
    if compatible() {
        flush_967(967);
        *current = snapshot;
        close(0);
        1
    } else {
        0
    }
}

/// `sub_4856F0` (0x004856F0): same snapshot strategy as `sub_485480`, with the
/// extra `dword_7C3C04` header passed to `sub_548660(967, ...)` and
/// `sub_545B30(0)` called after the successful restore path.
pub fn sub_4856f0(
    current: &mut RetailSaveBlock,
    mut mounted: impl FnMut() -> bool,
    mut lookup_save: impl FnMut(u32) -> bool,
    mut compatible: impl FnMut() -> bool,
    mut write_967: impl FnMut(i32),
    mut release_zero: impl FnMut(i32),
) -> i32 {
    let snapshot = *current;
    if !mounted() {
        return 0;
    }
    let id = u32::from_le_bytes(snapshot.payload[0..4].try_into().expect("id"));
    if lookup_save(id) {
        let mut restored = 0;
        if compatible() {
            write_967(967);
            *current = snapshot;
            restored = 1;
        }
        release_zero(0);
        restored
    } else {
        0
    }
}

/// `sub_48B550` (0x0048B550): create the `Cell(i,j)` labels for the ten rows.
/// The decompiled loop runs `i = 0..10` and `j = 0..sub_487C70(a1)`, formats
/// `"Cell(%d,%d)"`, allocates `strlen(label)+1` bytes and registers the cell
/// with `sub_489130(a1, i, label, j, 1)`.  Returns the original result (0).
pub fn sub_48b550(
    mut init: impl FnMut(i32),
    mut row_begin: impl FnMut(i32),
    mut column_count: impl FnMut(i32) -> i32,
    mut each_cell: impl FnMut(i32, i32, &str),
    cells: &mut Vec<String>,
) -> i32 {
    init(1);
    for i in 0..10 {
        row_begin(i);
        let columns = column_count(i);
        for j in 0..columns {
            let label = format!("Cell({},{})", i, j);
            each_cell(i, j, &label);
            cells.push(label);
        }
    }
    0
}

/// Input words read by `sub_48D5C0` from the `dword_728B14..728B38` globals.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MenuStateInput {
    pub b14: i32,
    pub b18: i32,
    pub b1c: i32,
    pub b20: i32,
    pub b24: i32,
    pub b28: i32,
    pub b2c: i32,
    pub b30: i32,
    pub b34: i32,
    pub b38: i32,
}

/// `sub_48D5C0` (0x0048D5C0): copy the menu selection globals into the wide
/// (`unk_7C3DC8`) or normal (`unk_7C3D68`) 24-dword state.  The `5 -> 4`,
/// `3 -> 2`, `v-1` remapping and the `flags & 0x20` conditional branch are
/// preserved verbatim; `select` models `sub_4DDF90` and `on_cancel` is the
/// `qmemcpy` + two `sub_4DDF90` cancel block when the PSHUD cancel item is
/// present.
#[allow(clippy::too_many_arguments)]
pub fn sub_48d5c0(
    wide_state: &mut [i32; 24],
    normal_state: &mut [i32; 24],
    wide: bool,
    flags_20: bool,
    input: &MenuStateInput,
    has_cancel: bool,
    mut select: impl FnMut(i32, i32, i32),
    mut on_cancel: impl FnMut(bool),
) -> i32 {
    let v9: &mut [i32; 24] = if wide { wide_state } else { normal_state };
    v9[0] = input.b18;
    v9[1] = input.b14;
    let v1 = input.b1c;
    if v1 == 5 {
        v9[4] = 1;
        v9[2] = 0;
        v9[22] = 4;
    } else {
        v9[4] = 0;
        if v1 != 0 {
            v9[2] = 1;
            v9[22] = v1 - 1;
        } else {
            v9[2] = 0;
        }
    }
    let v2 = input.b20;
    if v2 == 3 {
        v9[5] = 1;
        v9[3] = 0;
        v9[20] = 2;
    } else {
        v9[5] = 0;
        if v2 != 0 {
            v9[3] = 1;
            v9[20] = v2 - 1;
        } else {
            v9[3] = 0;
        }
    }
    let v3 = input.b38;
    if v3 != 0 {
        v9[7] = 1;
        v9[23] = v3 - 1;
    } else {
        v9[7] = 0;
    }
    if input.b28 != 0 {
        select(v9[18], input.b28 - 1, 1);
    } else {
        select(v9[18], v9[19], 0);
    }
    if flags_20 {
        v9[10] = i32::from(input.b30 != 0);
    } else {
        v9[9] = i32::from(input.b2c != 0);
    }
    let v5 = input.b34;
    if v5 != 0 {
        v9[12] = 1;
        v9[21] = v5 - 1;
    } else {
        v9[12] = 0;
    }
    if !wide {
        v9[6] = i32::from(input.b24 != 0);
    }
    if has_cancel {
        on_cancel(wide);
    }
    0
}

/// `sub_48EF10` (0x0048EF10): read one `key = value` line from an INI-like
/// stream.  Trailing CR/LF are removed (10/13), empty lines and lines whose
/// first byte is `;` (59) are skipped, key bytes stop at `=` (61) or are
/// compacted across spaces/tabs (32/9), and the remainder is the value after
/// skipping leading spaces/tabs.  A line ending directly after the key is
/// accepted only for section headers whose last key byte is `]` (93).
/// `line_count` is incremented for every fetched line, like `++*v13`.
pub fn sub_48ef10(
    next_line: &mut impl FnMut() -> Option<Vec<u8>>,
    line_count: &mut u32,
) -> Option<(String, String)> {
    loop {
        let mut line = next_line()?;
        *line_count = line_count.wrapping_add(1);
        while line.last().is_some_and(|b| *b == 10 || *b == 13) {
            line.pop();
        }
        if line.is_empty() || line[0] == b';' {
            continue;
        }
        let mut key: Vec<u8> = Vec::new();
        let mut i = 0usize;
        while i < line.len() {
            let c = line[i];
            i += 1;
            key.push(c);
            if c == b'=' {
                key.pop();
                break;
            }
            if c == b' ' || c == b'\t' {
                key.pop();
            }
        }
        if key.is_empty() {
            continue;
        }
        let accepted = i < line.len() || key.last() == Some(&b']');
        if !accepted {
            continue;
        }
        while i < line.len() {
            let c = line[i];
            i += 1;
            if c != b' ' && c != b'\t' {
                i -= 1;
                break;
            }
        }
        return Some((
            String::from_utf8_lossy(&key).into_owned(),
            String::from_utf8_lossy(&line[i..]).into_owned(),
        ));
    }
}

/// State words updated by `sub_490100`.  `anchor_*` are the `v1` / `v3`
/// results of `sub_49F1F0`, `cursor_*` are `dword_821B30/4`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HintLayoutState {
    pub active: bool,
    pub wide: bool,
    pub ui_mode: bool,
    pub now: i32,
    pub deadline: i32,
    pub anchor_x: i32,
    pub anchor_y: i32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub alpha_bits: u32,
    pub cursor_x: i32,
    pub cursor_y: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HintDraw {
    pub color_pair: Option<[i32; 2]>,
    pub underline: Option<i32>,
    pub ui_text: bool,
    pub highlight: Option<i32>,
}

/// `sub_490100` (0x00490100): hint rectangle layout.  On the ready branch it
/// computes `x = v1 + 14`, `y = v3 + 3`, clamps the width at the 630 column and
/// adjusts the height by `height - y - 8` when `y + height > 460`, sets alpha
/// to `1.0f` (or first `0.9f` in narrow mode), draws the two colours
/// `0xFFACFFFF` / `0xFF9DC2FB`, the `0xFF000000` underline and the UI
/// highlight `4754685`.  Before the deadline it copies the cursor position and
/// returns `cursor_y + 20`.
pub fn sub_490100(s: &mut HintLayoutState, wide_alpha: bool) -> (i32, HintDraw) {
    let mut draw = HintDraw::default();
    if !s.active {
        return (0, draw);
    }
    if s.now >= s.deadline {
        s.alpha_bits = if wide_alpha {
            1.0f32.to_bits()
        } else {
            0.9f32.to_bits()
        };
        s.x = s.anchor_x.wrapping_add(14);
        s.y = s.anchor_y.wrapping_add(3);
        if s.x.wrapping_add(s.w) > 630 {
            s.w = 630 - s.x;
        }
        if s.y.wrapping_add(s.h) > 460 {
            s.h = s.h - s.y - 8;
        }
        draw.color_pair = Some([-5_439_489, -6_438_149]);
        draw.underline = Some(-16_777_216);
        if s.ui_mode {
            draw.ui_text = false;
            draw.highlight = Some(4_754_685);
        } else {
            draw.ui_text = true;
        }
        s.alpha_bits = 1.0f32.to_bits();
        (0, draw)
    } else {
        s.w = s.cursor_x;
        s.h = s.cursor_y.wrapping_add(20);
        (s.h, draw)
    }
}

/// `sub_493FB0` (0x00493FB0): per-frame HUD banner update.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BannerInput {
    pub a2: i32,
    pub a3: i32,
    pub has_ptr120: bool,
    pub ptr120_value: i32,
    pub flags_byte: u8,
    pub state88: u16,
    pub word104: u16,
    pub overlay124: bool,
    pub overlay132: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BannerPlan {
    pub reset_100: bool,
    pub call_490430: bool,
    pub call_5061f0: bool,
    pub call_45f990: bool,
    pub call_4915b0: Option<(i32, i32, f32, f32, i32)>,
    pub call_490100: bool,
}

pub fn sub_493fb0(i: &BannerInput) -> BannerPlan {
    let mut plan = BannerPlan::default();
    if i.a2 == 0 && i.has_ptr120 {
        plan.reset_100 = true;
    }
    if (i.flags_byte as i8) >= 0 {
        if i.flags_byte & 1 == 0 {
            plan.call_490430 = true;
        }
        if i.state88 != 0 {
            if i.state88 <= 1 {
                plan.call_5061f0 = true;
            } else if i.state88 == 2 {
                plan.call_45f990 = true;
            }
        }
        if i.word104 == 0 || i.overlay124 || i.overlay132 {
            plan.call_4915b0 = Some((
                i.ptr120_value,
                i.a3,
                0.999_984_74_f32,
                0.000_015_259_022_f32,
                i.a2,
            ));
        }
        plan.call_490100 = true;
    }
    plan
}

/// `sub_496260` (0x00496260): install the gamma callback and set the renderer
/// feature visibility bits.  Names are the literal strings recovered from
/// `re/ida/out/function_strings.json`; callback addresses are the immediate
/// operands in the decompiled body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FeatureWidgetPlan {
    pub name: &'static str,
    pub or_mask: u8,
    pub and_mask: u8,
    pub callback: Option<u32>,
}

pub fn sub_496260(
    gfx_bit0: bool,
    fog_global_zero: bool,
    widescreen: bool,
    zbuffer_flag: bool,
) -> Vec<FeatureWidgetPlan> {
    let mut out = vec![FeatureWidgetPlan {
        name: "GAMMA_INTENSITY",
        or_mask: 0,
        and_mask: 0xFF,
        callback: Some(0x0048_7B20),
    }];
    out.push(FeatureWidgetPlan {
        name: if gfx_bit0 {
            "GRAPH_LENSFLARE"
        } else {
            "GRAPH_PERSP"
        },
        or_mask: 1,
        and_mask: 0xFF,
        callback: None,
    });
    if fog_global_zero {
        out.push(FeatureWidgetPlan {
            name: "GRAPH_FOG",
            or_mask: 1,
            and_mask: 0xFF,
            callback: None,
        });
    }
    out.push(FeatureWidgetPlan {
        name: "WIDESCREEN_BUTTON",
        or_mask: u8::from(widescreen),
        and_mask: 0xFF,
        callback: if widescreen { None } else { Some(0x0049_6230) },
    });
    out.push(FeatureWidgetPlan {
        name: "CARSHADE",
        or_mask: u8::from(gfx_bit0),
        and_mask: 0xFF,
        callback: None,
    });
    let (or_mask, and_mask) = if zbuffer_flag { (0, 0xFE) } else { (1, 0xFF) };
    out.push(FeatureWidgetPlan {
        name: "Z_BUFFER",
        or_mask,
        and_mask,
        callback: None,
    });
    out.push(FeatureWidgetPlan {
        name: "PROJ_TEX",
        or_mask,
        and_mask,
        callback: None,
    });
    out
}

/// One 804-byte slot used by `sub_49ABE0`; the first dword is the slot index.
pub const RETAIL_SLOT_BYTES: usize = 804;
pub const RETAIL_SLOT_COUNT: usize = 10;

/// `sub_49ABE0` (0x0049ABE0): append an 804-byte record to a 10-slot table.
/// With `len == 10` the decompiler overwrites slot 9 (`sub_49AA50(9)`) and
/// does not increment the counter; otherwise it writes at `804*count + base+4`
/// and increments the count.  The trailing loop writes `*slot = i` for every
/// non-null slot and returns the null slot pointer as 0, or the last index 9
/// when all ten slots are present (mirrored by `Option<usize>`).
pub fn sub_49abe0(
    slots: &mut Vec<[u8; RETAIL_SLOT_BYTES]>,
    payload: [u8; RETAIL_SLOT_BYTES],
) -> Option<usize> {
    if slots.len() == RETAIL_SLOT_COUNT {
        slots[9] = payload;
    } else {
        slots.push(payload);
    }
    let n = slots.len();
    for (i, slot) in slots.iter_mut().enumerate() {
        slot[0..4].copy_from_slice(&(i as u32).to_le_bytes());
    }
    if n == RETAIL_SLOT_COUNT {
        Some(9)
    } else {
        None
    }
}

/// `sub_49D260` (0x0049D260): HUD four-bar layout.  `sub_49C5F0` yields
/// `v13, v10, v14, v11`; the four bars are emitted with ids 3..6 and the
/// positions in the order `[v13, v14, v10, v11]`, each carrying the matching
/// weight.  `sub_49DBA0` is called first with `0.30000001` and last with 0.
#[derive(Clone, Debug, PartialEq)]
pub struct FourBarPlan {
    pub opacity_begin: f32,
    pub opacity_end: f32,
    pub scale: f32,
    pub total: f32,
    pub bars: [(i32, f32, f32, f32); 4],
    pub summary: String,
}

pub fn sub_49d260(
    scale: f32,
    positions: [f32; 4],
    weights: [f32; 4],
    title: &str,
    value: &str,
) -> FourBarPlan {
    let mut total = weights[0];
    total += weights[1];
    total += weights[2];
    total += weights[3];
    let mut bars = [(0, 0.0, 0.0, 0.0); 4];
    for k in 0..4 {
        bars[k] = ((3 + k as i32), positions[k], weights[k], scale);
    }
    FourBarPlan {
        opacity_begin: 0.300_000_01_f32,
        opacity_end: 0.0,
        scale,
        total,
        bars,
        summary: format!("{}: {}", title, value),
    }
}

/// `sub_49F2F0` (0x0049F2F0): convert a HUD anchor to two integer screen
/// coordinates.  The UI mode uses `sub_52F9D0() * 640.0 / (double)dword_853A98`;
/// the normal mode takes `(v14, v15)` from `sub_552840` and stores `v14` into
/// `a3` and `v15` into `a2`.  `dword_5C3998` is saved as 16 and restored.
#[allow(clippy::too_many_arguments)]
pub fn sub_49f2f0(
    a1_nonzero: bool,
    a2_out: bool,
    a3_out: bool,
    ui_mode: bool,
    saved_5c3998: &mut i32,
    ui_value: f64,
    denominator: i32,
    mut layout: impl FnMut() -> (f32, f32),
) -> (Option<i32>, Option<i32>) {
    let mut a2 = if a2_out { Some(0) } else { None };
    let mut a3 = if a3_out { Some(0) } else { None };
    let old = *saved_5c3998;
    *saved_5c3998 = 16;
    if a1_nonzero {
        if ui_mode {
            if let Some(v) = a3.as_mut() {
                *v = (ui_value * 640.0 / denominator as f64) as i32;
            }
            *saved_5c3998 = old;
        } else {
            let (v14, v15) = layout();
            *saved_5c3998 = old;
            if let Some(v) = a3.as_mut() {
                *v = v14 as i32;
            }
            if let Some(v) = a2.as_mut() {
                *v = v15 as i32;
            }
        }
    } else {
        *saved_5c3998 = old;
    }
    (a2, a3)
}

/// Result of the text layout performed by `sub_49FBB0`.
#[derive(Clone, Debug, PartialEq)]
pub struct GlyphPlacement {
    pub text: String,
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GlyphLayout {
    pub step: i32,
    pub start_y: i32,
    pub glyphs: Vec<GlyphPlacement>,
    pub returned: i32,
}

/// `sub_49FBB0` (0x0049FBB0): lay out one glyph per character.  The step is
/// `(int)(scale * dbl_597A75)` with pairfinal `dbl_597A75 = 0.4`; alignments
/// 1/4 start at `a4 - step*len`, 2/5 at `a4 - step*len/2`, and each glyph's
/// centred x is `a2 - (int16)measure("%c ")/2`.
pub fn sub_49fbb0(
    text: &str,
    a2_center_x: i32,
    a4_base_y: i32,
    a5_align: i32,
    scale: f64,
    mut measure: impl FnMut(&str) -> i32,
) -> GlyphLayout {
    let step = (scale * 0.4_f64) as i32;
    let len = text.len() as i32;
    let start_y = if a5_align == 1 || a5_align == 4 {
        a4_base_y.wrapping_sub(step.wrapping_mul(len))
    } else if a5_align == 2 || a5_align == 5 {
        a4_base_y.wrapping_sub(step.wrapping_mul(len) / 2)
    } else {
        a4_base_y
    };
    let mut glyphs = Vec::new();
    for (i, ch) in text.chars().enumerate() {
        let s = format!("{} ", ch);
        let w = measure(&s) as i16 as i32;
        let x = a2_center_x.wrapping_sub(w / 2);
        let y = start_y.wrapping_add(step.wrapping_mul(i as i32));
        glyphs.push(GlyphPlacement { text: s, x, y });
    }
    GlyphLayout {
        step,
        start_y,
        glyphs,
        returned: len,
    }
}

/// `sub_4A3200` (0x004A3200): build the two label buffers.  The main buffer is
/// always a `%s` copy of `sub_530080(v3)`; the secondary buffer is a plain
/// `%s` copy when `dword_7C3C10 == 1`, otherwise `"%s..."`.
pub fn sub_4a3200(mode: i32, name: &str, sub_text: &str) -> (String, String) {
    let main = name.to_string();
    let sub = if mode == 1 {
        sub_text.to_string()
    } else {
        format!("{}...", sub_text)
    };
    (main, sub)
}

/// One named call in the `sub_4A4B50` initialization sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InitEvent {
    pub name: &'static str,
    pub arg: i32,
}

/// `sub_4A4B50` (0x004A4B50): mode dependent initialization.  The gate
/// `dword_7C4BE4 == 0`, the `sub_547C8C(..., 8)` argument, the mode switch
/// (1→`4A3E20`, 2→`4A3FC0`, 4→`4A3810`), and the two `sub_52C380` checks are
/// reproduced in order.
pub fn sub_4a4b50(
    gate: i32,
    mode: i32,
    alt: i32,
    mut check_52c380: impl FnMut() -> i32,
) -> Vec<InitEvent> {
    let mut out = Vec::new();
    if gate != 0 {
        return out;
    }
    let mut push = |name: &'static str, arg: i32| out.push(InitEvent { name, arg });
    push("sub_523FA0", 0);
    push("sub_497DD0", 0);
    push("sub_547C8C", 8);
    if mode == 3 {
        push("sub_4A40D0", 0);
    }
    push("sub_4A4850", 0);
    push("sub_4A4900", 0);
    push("sub_4A5700", 0);
    push("sub_4A5700", 0);
    push("sub_4A49B0", 0);
    match mode {
        1 => push("sub_4A3E20", 0),
        2 => push("sub_4A3FC0", 0),
        4 => push("sub_4A3810", 0),
        _ => {}
    }
    push("sub_4A4540", 0);
    push("sub_49AB30", 0);
    if check_52c380() == 0 {
        if mode != 3 {
            push("sub_49C330", 0);
        }
        push("sub_497E40", 0);
        if alt == 1 {
            push("sub_497E40", 1);
        }
    }
    push("sub_49A490", 0);
    if check_52c380() == 0 {
        push("sub_4A3430", 0);
    }
    out
}

/// Fade state shared by `sub_4A6410` and `sub_4A67B0`
/// (`dword_741464` step, `dword_741468` phase).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FadeAnimation {
    pub step: i32,
    pub phase: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FadeBarCall {
    pub x: i32,
    pub color1: i32,
    pub color2: i32,
}

/// `sub_4A6410` (0x004A6410): HUD level-bar fade animation.  Uses the
/// pairfinal constants 1/256, ±0.6000000238418579, ±0.03999999910593033,
/// 206.0 and 50.0; the 15 bars are drawn with `v18 + v19 / 2` and the last bar
/// (`v12 == 14`) carries `-1, -1` instead of `1090519039, 1090519039`.
pub fn sub_4a6410(
    state: &mut FadeAnimation,
    advance: bool,
    bars: [i16; 15],
    mut draw: impl FnMut(FadeBarCall),
) -> i32 {
    let mut v17 = 1;
    let mut v14: f32;
    if state.phase != 0 {
        if state.phase <= 1 {
            let v2 = state.step;
            if v2 < 256 {
                state.step += 12;
                if v2 + 12 > 256 {
                    state.step = 256;
                }
            }
            v17 = 0;
            v14 = (state.step as f64 * 0.003_906_25 - 0.600_000_023_841_857_9) as f32;
        } else if state.phase == 2 {
            let v3 = state.step;
            if v3 != 0 {
                state.step -= 20;
                if v3 - 20 <= 0 {
                    state.step = 0;
                } else {
                    v17 = 0;
                }
            }
            v14 = (state.step as f64 * 0.003_906_25 + 0.600_000_023_841_857_9) as f32;
        } else {
            v14 = 0.0;
        }
    } else {
        state.step += 1;
        v14 = 0.0;
    }
    let mut v12 = 0i32;
    loop {
        let i = state.phase;
        if i != 0 {
            if i <= 1 {
                if state.step == 256 {
                    v14 = 1.0;
                    v12 = 14;
                } else {
                    v14 += 0.039_999_999_105_930_33_f32;
                }
                if advance {
                    state.phase += 1;
                }
            } else if i == 2 {
                v14 += -0.039_999_999_105_930_33_f32;
            }
        } else {
            if state.step == 60 {
                state.step = 0;
                state.phase = 1;
            }
            v14 = 0.0;
            v12 = 14;
        }
        if v14 >= 0.0 && v14 <= 1.0 {
            let bar = bars[v12 as usize] as f64;
            let inv = 1.0f64 - v14 as f64;
            let v6 = bar * inv + 250.0 * v14 as f64;
            let v18 = v6 as i32;
            let v8 = v14 as f64 * 206.0 + 50.0;
            let v19 = v8 as i32;
            let call = FadeBarCall {
                x: v18 + v19 / 2,
                color1: if v12 == 14 { -1 } else { 1_090_519_039 },
                color2: if v12 == 14 { -1 } else { 1_090_519_039 },
            };
            draw(call);
        }
        v12 += 1;
        if v12 >= 15 {
            break;
        }
    }
    v17
}

/// State of `sub_4A67B0`: current/target racer, progress counter
/// (`dword_74142C`), 512-cycle timer (`dword_741478`), flag (`dword_741428`),
/// phase (`dword_741470`) and the nested `sub_4A6410` fade state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FadeCueState {
    pub current_racer: i32,
    pub target_racer: i32,
    pub progress: i32,
    pub timer: i32,
    pub flag: i32,
    pub phase: i32,
    pub last_6950: i32,
    pub fade: FadeAnimation,
}

/// `sub_4A67B0` (0x004A67B0): per-racer HUD fade cue.  `sub_4AA050` guards the
/// whole body, a racer mismatch returns 9, progress grows by 4 and is passed
/// to `sub_5354F0(progress, 1.0f)`, the timer advances by 16 modulo 512 and
/// folds through `min(timer, 511-timer)`.  Returns 0 like the original.
#[allow(clippy::too_many_arguments)]
pub fn sub_4a67b0(
    st: &mut FadeCueState,
    bars: [i16; 15],
    scene_ready: bool,
    limit: i32,
    mut on_racer: impl FnMut(i32),
    mut on_progress: impl FnMut(i32, f32),
    mut poll_526220: impl FnMut() -> i32,
    mut get_6950: impl FnMut() -> i32,
    mut on_extra_step: impl FnMut(),
    mut table_word_nonzero: impl FnMut(i32) -> bool,
    mut table_y: impl FnMut(i32) -> i32,
    mut draw_text: impl FnMut(i32, i32),
    mut draw_fade: impl FnMut(FadeBarCall),
) -> i32 {
    if !scene_ready {
        return 0;
    }
    if st.current_racer != st.target_racer {
        return 9;
    }
    on_racer(st.current_racer);
    st.progress = st.progress.wrapping_add(4);
    on_progress(st.progress, 1.0);
    st.timer = (st.timer + 16) % 512;
    let v7 = if st.timer >= 256 {
        511 - st.timer
    } else {
        st.timer
    };
    if poll_526220() != 0 && st.flag != 0 {
        st.phase += 1;
        if st.phase < 5 {
            st.last_6950 = get_6950();
        }
        st.fade.phase = 0;
        st.fade.step = 0;
        if st.phase <= limit {
            on_extra_step();
        }
    }
    let colour = v7.wrapping_shl(24).wrapping_add(0x00FF_FFFF);
    st.flag = 1;
    if st.phase <= limit && st.phase > 0 {
        if table_word_nonzero(st.phase) {
            draw_text(colour, table_y(st.phase));
        }
        let advance = poll_526220() != 0;
        st.flag = sub_4a6410(&mut st.fade, advance, bars, |call| draw_fade(call));
    }
    0
}

/// Description of a single HUD line drawn by `sub_4A9450` / `sub_4A99E0`.
#[derive(Clone, Copy, Debug, Default)]
pub struct HudTextSpec<'a> {
    pub main: Option<&'a str>,
    pub raw_mode: bool,
    pub precision: i32,
    pub unit_selector: u8,
    pub unit1: Option<&'a str>,
    pub unit2: Option<&'a str>,
    pub x: i32,
    pub y: i32,
    pub raw_string: Option<&'a str>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HudTextPlan {
    pub color: i32,
    pub main: Option<(String, i32, i32)>,
    pub value: Option<(String, i32, i32)>,
    pub value_extra: Option<i32>,
}

fn hud_text_color(a2_nonzero: bool) -> i32 {
    let base = if a2_nonzero { -7104 } else { -13_305_387 };
    base | (-16_777_216)
}

fn hud_text_plan(
    spec: &HudTextSpec<'_>,
    has_value: bool,
    value: f64,
    a2_nonzero: bool,
    raw_marker: i32,
    mut measure: impl FnMut(&str) -> i32,
) -> HudTextPlan {
    let color = hud_text_color(a2_nonzero);
    let mut main_width = 0i32;
    let main = spec.main.map(|text| {
        main_width = measure(text) as i32;
        (text.to_string(), spec.x, spec.y)
    });
    let mut value_line = None;
    let mut value_extra = None;
    if has_value {
        if spec.raw_mode {
            let text = spec.raw_string.unwrap_or("").to_string();
            value_line = Some((text, spec.x.wrapping_add(main_width), spec.y));
            value_extra = Some(raw_marker);
        } else {
            let precision = if spec.precision <= 0 || spec.precision > 6 {
                6
            } else {
                spec.precision
            };
            let unit = if spec.unit_selector == 1 {
                spec.unit1
            } else if spec.unit_selector == 2 {
                spec.unit2
            } else {
                None
            };
            let text = match unit {
                Some(unit) => format!("{:.*} {}", precision as usize, value, unit),
                None => format!("{:.*}", precision as usize, value),
            };
            value_line = Some((text, spec.x.wrapping_add(main_width), spec.y));
        }
    }
    HudTextPlan {
        color,
        main,
        value: value_line,
        value_extra,
    }
}

/// `sub_4A9450` (0x004A9450): format and colour one game HUD line.  The main
/// string is measured with `sub_49F240` (returned width is 16-bit), the numeric
/// value uses precision clamped to `1..=6` defaulting to 6, and the raw mode
/// (`*(a1+92)==1`) uses `%s` with `-1` as the extra `sub_49FA40` colour.
pub fn sub_4a9450(
    spec: &HudTextSpec<'_>,
    has_value: bool,
    value: f32,
    a2_nonzero: bool,
    measure: impl FnMut(&str) -> i32,
) -> HudTextPlan {
    hud_text_plan(spec, has_value, value as f64, a2_nonzero, -1, measure)
}

/// `sub_4A99E0` (0x004A99E0): same line formatter with a raw 16.16 fixed
/// point value scaled by pairfinal `flt_59810B = 0.0000152587890625` and a
/// `-8388608` marker for the raw `sub_49FA40` path.
pub fn sub_4a99e0(
    spec: &HudTextSpec<'_>,
    has_value: bool,
    raw_value: i32,
    a2_nonzero: bool,
    measure: impl FnMut(&str) -> i32,
) -> HudTextPlan {
    hud_text_plan(
        spec,
        has_value,
        raw_value as f64 * (1.0 / 65_536.0),
        a2_nonzero,
        -8_388_608,
        measure,
    )
}

/// Per-item visibility change for `sub_4AA640`: the decompiled body applies
/// either `|= 1`, `|= 0x81` or `&= 0x7E` to the byte at item+8.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HudItemMask {
    pub name: &'static str,
    pub or_mask: u8,
    pub and_mask: u8,
}

/// `sub_4AA640` (0x004AA640): show/hide the CO assist, braking, collision and
/// traction HUD widgets for the menu/render modes.  The branch condition is
/// `!(dword_7C4BF4 == 3 && dword_7C4BEC == 0)`.
pub fn sub_4aa640(mode: i32, render_mode: i32) -> Vec<HudItemMask> {
    let mut out = Vec::new();
    let mut push = |name: &'static str, or_mask: u8, and_mask: u8| {
        out.push(HudItemMask {
            name,
            or_mask,
            and_mask,
        })
    };
    if !(mode == 3 && render_mode == 0) {
        if mode == 1 || mode == 2 {
            push("copassist1", 1, 0xFF);
            push("copassist2", 0x81, 0xFF);
            push("braking1", 1, 0xFF);
            push("braking2", 0x81, 0xFF);
            push("collision1", 1, 0xFF);
            push("collision2", 0x81, 0xFF);
            push("traction1", 1, 0xFF);
            push("traction2", 0x81, 0xFF);
        } else {
            push("copassist1", 1, 0xFF);
            push("copassist2", 0x81, 0xFF);
            push("braking1", 0, 0x7E);
            push("braking2", 0, 0x7E);
            push("collision1", 0, 0x7E);
            push("collision2", 0, 0x7E);
            push("traction1", 0, 0x7E);
            push("traction2", 0, 0x7E);
        }
    } else {
        push("copassist1", 0, 0x7E);
        push("copassist2", 0, 0x7E);
        push("braking1", 1, 0xFF);
        push("braking2", 0x81, 0xFF);
        push("collision1", 1, 0xFF);
        push("collision2", 0x81, 0xFF);
        push("traction1", 1, 0xFF);
        push("traction2", 0x81, 0xFF);
    }
    out
}

/// Inputs for `sub_4AA970` (`a1` widget record + the two predicate globals).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HudFillInput {
    pub mode: u16,
    pub colors: [i32; 4],
    pub scene_ready: bool,
    pub overlay_present: bool,
    pub hud_available: bool,
    pub render_flag: bool,
    pub has_callback: bool,
    pub callback: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HudFillPlan {
    pub fills: Vec<[i32; 4]>,
    pub special_rect: Option<[i32; 4]>,
    pub wide_call: bool,
    pub callback: Option<u32>,
}

/// `sub_4AA970` (0x004AA970): draw the widget fill according to the low word
/// at `a1+116`.  Mode 0 fills once, modes 1/5 fill four times, mode 2 draws
/// the fixed four-colour rect `[-1610612640, -1610612656, -805306336,
/// -805306352]` only when `sub_4AA050()` and `!sub_490430()`, mode 4 calls
/// `sub_9E8010` on the wide flag, and any set `v3` invokes the callback at
/// `a1+112`.  Returns true in `HudFillPlan::callback` form and always 0 in
/// the original.
pub fn sub_4aa970(i: &HudFillInput) -> HudFillPlan {
    let mut plan = HudFillPlan::default();
    let mut v3 = false;
    match i.mode {
        0 => {
            plan.fills.push(i.colors);
            v3 = true;
        }
        1 => {
            for _ in 0..4 {
                plan.fills.push(i.colors);
            }
            v3 = true;
        }
        2 => {
            if i.scene_ready && !i.overlay_present {
                plan.special_rect =
                    Some([-1_610_612_640, -1_610_612_656, -805_306_336, -805_306_352]);
                v3 = true;
            }
        }
        3 => v3 = true,
        4 => {
            if i.render_flag {
                plan.wide_call = true;
            }
            v3 = true;
        }
        5 => {
            if i.scene_ready && i.hud_available {
                for _ in 0..4 {
                    plan.fills.push(i.colors);
                }
                v3 = true;
            }
        }
        _ => {}
    }
    if v3 && i.has_callback {
        plan.callback = Some(i.callback);
    }
    plan
}

/// `sub_4BCDA0` (0x004BCDA0): first selected list item result.  The first
/// loop returns 1 when the selected item has a non-null record whose field
/// 171 is not 4; afterwards (unless the menu mode is 3) a second scan returns
/// 2 for an existing record, 0 when the record is null, and 0 when nothing is
/// selected.
pub fn sub_4bcda0(
    count: i32,
    base: i32,
    menu_mode: i32,
    mut is_selected: impl FnMut() -> bool,
    mut item_state: impl FnMut(i32) -> Option<i32>,
) -> i32 {
    let mut i = 0i32;
    while i < count {
        if is_selected() {
            if let Some(v171) = item_state(base.wrapping_add(i)) {
                if v171 != 4 {
                    return 1;
                }
            }
            break;
        }
        i += 1;
    }
    if menu_mode != 3 {
        let mut j = 0i32;
        while j < count {
            if is_selected() {
                return match item_state(base.wrapping_add(j)) {
                    Some(_) => 2,
                    None => 0,
                };
            }
            j += 1;
        }
    }
    0
}

/// One controller profile written by `sub_4BFF10`.  Entries not assigned by
/// the decompiled body are left as [`MOTION_UNSPECIFIED`] instead of being
/// invented; the assigned fields are checked by the tests.
pub const MOTION_UNSPECIFIED: i32 = i32::MIN;

/// `sub_4BFF10` (0x004BFF10): when `sub_4BFE50(this) != 0`, submit four
/// controller configuration blocks through `sub_46E630(controller, &cfg)` and
/// store their low/high words in `dword_741CD4[2*c]` / `dword_741CD8[2*c]`.
/// Only the fields explicitly assigned by the decompiler are populated; stack
/// residue fields remain `MOTION_UNSPECIFIED` (partial).
pub fn sub_4bff10(
    ready: bool,
    controller: i32,
    flags_and_2: bool,
    mut submit: impl FnMut(i32, &[i32; 20]) -> i32,
    mut finish: impl FnMut(i32) -> i32,
) -> ([u16; 4], i32) {
    if !ready {
        return ([0; 4], 0);
    }
    let mut cfg = [MOTION_UNSPECIFIED; 20];
    let mut words = [0u16; 4];
    cfg[0] = 0;
    cfg[1] = 10_000;
    cfg[13] = 200;
    cfg[14] = 10_000;
    cfg[15] = 2;
    cfg[16] = -1;
    cfg[17] = 0;
    cfg[18] = if flags_and_2 { 90 } else { 0 };
    words[0] = submit(controller, &cfg) as u16;

    let mut cfg = [MOTION_UNSPECIFIED; 20];
    cfg[0] = 3;
    cfg[1] = 10_000;
    cfg[2] = 0;
    cfg[3] = 0;
    cfg[4] = 29_412;
    cfg[13] = 0x00FF_FFFF;
    words[1] = submit(controller, &cfg) as u16;

    let mut cfg = [MOTION_UNSPECIFIED; 20];
    cfg[0] = 4;
    cfg[1] = 2_000;
    cfg[2] = 0;
    cfg[3] = 0;
    cfg[4] = 100_000;
    cfg[13] = 0x00FF_FFFF;
    words[2] = submit(controller, &cfg) as u16;

    let mut cfg = [MOTION_UNSPECIFIED; 20];
    cfg[0] = 9;
    cfg[1] = 0;
    cfg[2] = 10_000;
    cfg[3] = 10_000;
    cfg[4] = 10_000;
    cfg[5] = 10_000;
    cfg[6] = 0;
    cfg[7] = 0;
    cfg[8] = 10_000;
    cfg[9] = 10_000;
    cfg[10] = 10_000;
    cfg[11] = 10_000;
    cfg[12] = 0;
    words[3] = submit(controller, &cfg) as u16;

    let end = finish(controller);
    (words, end)
}

/// `sub_4C11B0` (0x004C11B0): derive gear and target RPM from the speed
/// returned by `sub_4C18C0()`.  The float bits are compared against the
/// decompiled thresholds 2, 5, 10, 15, 20, 30, 40, 60, 80, 100, 140, 170 and
/// 200; the state word then adjusts the pair with the numeric cases 2..20.
/// Dispatch result is `[v11, 0, 0, (int)(1_000_000.0 / v8 + 0.5)]`.
pub fn sub_4c11b0(
    speed: f32,
    state: i32,
    mut emit: impl FnMut([i32; 4]),
    mut fallback: impl FnMut(),
    has_emitted: &mut bool,
    last8: &mut i32,
    last11: &mut i32,
) -> i32 {
    let bits = speed.to_bits() as i32;
    if bits < 0x4000_0000 {
        fallback();
        return *last11;
    }
    let (mut v8, mut v11): (i32, i32) = if bits >= 0x4120_0000 {
        if bits < 0x4170_0000 {
            (7, 3500)
        } else if bits < 0x41A0_0000 {
            (8, 4000)
        } else if bits < 0x41F0_0000 {
            (9, 4500)
        } else if bits < 0x4220_0000 {
            (10, 5000)
        } else if bits < 0x4270_0000 {
            (11, 4500)
        } else if bits < 0x42A0_0000 {
            (12, 4000)
        } else if bits < 0x42C8_0000 {
            (13, 4000)
        } else if bits < 0x430C_0000 {
            (14, 3500)
        } else if bits < 0x432A_0000 {
            (15, 3500)
        } else if bits < 0x4348_0000 {
            (16, 3500)
        } else {
            (17, 3000)
        }
    } else if bits >= 0x40A0_0000 {
        (6, 3000)
    } else {
        (5, 2500)
    };
    let mut v10 = 0i32;
    match state {
        2 => {
            v11 -= 500;
            v8 += 1;
            v10 = 1;
        }
        3 => {
            v11 -= 1000;
            v8 -= 2;
            v10 = 1;
        }
        4 | 6 | 11 => {}
        5 | 13 => {
            v11 -= 1500;
            v8 += 4;
            v10 = 1;
        }
        7 | 12 => {
            v11 += 2000;
            v8 -= 5;
            v10 = 1;
        }
        9 | 15 => {
            v8 -= 3;
            v10 = 1;
        }
        16 => {
            v11 += 1000;
            v8 += 1;
            v10 = 1;
        }
        18 => {
            v11 += 6000;
            v8 = if ((v8 - 5) as u32) <= 10 { v8 - 5 } else { 10 };
            v10 = 1;
        }
        20 => {
            v11 -= 2000;
            v8 = if ((v8 - 5) as u32) <= 5 { v8 - 5 } else { 5 };
            v10 = 1;
        }
        _ => fallback(),
    }
    if v10 != 0 && (!*has_emitted || *last8 != v8 || *last11 != v11) {
        let ratio = (1_000_000.0_f64 / v8 as f64 + 0.5) as i32;
        emit([v11, 0, 0, ratio]);
        *has_emitted = true;
    }
    *last8 = v8;
    *last11 = v11;
    v11
}

/// `sub_4C8ED0` (0x004C8ED0): try up to eight cache entries.  Every iteration
/// calls `sub_547C8C(a2, 12)`; while the load flag is true it builds a name
/// from the two flag-selected suffixes, opens it, and on failure clears the
/// flag and calls `sub_5334F0(0)`.  Returns the last loop index 7.
pub fn sub_4c8ed0(
    load_flag: &mut bool,
    use_a: bool,
    use_b: bool,
    mut purge: impl FnMut(i32),
    mut name: impl FnMut(i32, bool, bool) -> String,
    mut open: impl FnMut(&str) -> bool,
    mut on_success_lookup: impl FnMut(),
) -> i32 {
    let mut result = 0i32;
    for i in 0..8 {
        result = i;
        purge(12);
        if *load_flag {
            let s = name(i, use_a, use_b);
            if open(&s) {
                on_success_lookup();
            } else {
                *load_flag = false;
            }
        }
    }
    result
}

/// `sub_4C93B0` (0x004C93B0): load `sky.qfs`, register it through
/// `sub_4C8ED0`, look up texture ids 7 and 4/7 (4 when `dword_8287C0 & 1`),
/// and select one of `SNNW`, `SUNN`, `SUNW`, `SUND` from the two condition
/// flags `dword_7C4CF8` / `dword_7C4CFC`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkyLoadPlan {
    pub ids: [i32; 2],
    pub weather: &'static str,
}

pub fn sub_4c93b0(
    opened: Option<i32>,
    wide: bool,
    cf8: bool,
    cfc: bool,
    mut register: impl FnMut(i32),
) -> Option<SkyLoadPlan> {
    let id = opened?;
    if id == 0 {
        return None;
    }
    register(id);
    let ids = [7, if wide { 4 } else { 7 }];
    let weather = if cf8 {
        if cfc {
            "SNNW"
        } else {
            "SUNN"
        }
    } else if cfc {
        "SUNW"
    } else {
        "SUND"
    };
    Some(SkyLoadPlan { ids, weather })
}

/// `sub_4CE9B0` (0x004CE9B0): open `%shud98.qfs`, run the fixed texture
/// lookups 3, 3, then 3 on the wide path or 7 otherwise, and release the
/// loaded base handle through `sub_545B30`.
pub fn sub_4ce9b0(
    path_base: &str,
    wide: bool,
    mut load: impl FnMut(&str) -> i32,
    mut lookup: impl FnMut(i32) -> i32,
    mut release: impl FnMut(i32),
) -> Option<i32> {
    let path = format!("{}hud98.qfs", path_base);
    let id = load(&path);
    if id == 0 {
        return None;
    }
    lookup(3);
    lookup(3);
    lookup(if wide { 3 } else { 7 });
    release(id);
    Some(id)
}

/// Inputs of `sub_4D09B0` (the HUD paper sheet).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HudPaperInput {
    pub mode: i32,
    pub submenu_flag: bool,
    pub mode2: i32,
    pub dword_853b74: i32,
    pub sub_51eda0: bool,
    pub clock_853b5c: i32,
    pub base_853b64: i32,
    pub page_5aebf0: u8,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HudPaperPlan {
    pub vertices: [[f32; 2]; 4],
    pub sheet_calls: [[f32; 2]; 4],
    pub text_call: Option<[f32; 3]>,
}

/// `sub_4D09B0` (0x004D09B0): draw the HUD paper sheet.  The gating predicates,
/// the four scaled vertices (`4.5 * 224 = 1008`, `4.5 * (192+224) = 1872`,
/// `4.5 * 144 = 648`, `4.5 * (48+144) = 864`), the four `sub_4D0D20` calls at
/// x = 224, 272, 320, 368 and the `sub_4D0C10(72.0, ..., 136.0)` tail are
/// reproduced.  The decompiler lost the value feeding `v6 = v0`; the caller
/// supplies that x origin explicitly, so this item is **partial** (the tail x
/// is not closed by an independent dump read).
pub fn sub_4d09b0(i: &HudPaperInput, origin_x: f32) -> HudPaperPlan {
    let eligible = (i.mode != 3 || i.submenu_flag)
        && (i.mode2 != 2 || i.dword_853b74 == 0 || i.sub_51eda0)
        && i.base_853b64.wrapping_add(32) > i.clock_853b5c
        && i.base_853b64.wrapping_sub(224) < i.clock_853b5c
        && i.page_5aebf0 <= 3;
    if !eligible {
        return HudPaperPlan::default();
    }
    let x0 = 4.5_f32 * 224.0;
    let x1 = 4.5_f32 * (192.0 + 224.0);
    let y0 = 4.5_f32 * 144.0;
    let y1 = 4.5_f32 * (48.0 + 144.0);
    let delta = match i.page_5aebf0 {
        0 => 144.0,
        1 => 96.0,
        2 => 48.0,
        _ => 0.0,
    };
    HudPaperPlan {
        vertices: [[x0, y0], [x1, y0], [x1, y1], [x0, y1]],
        sheet_calls: [
            [224.0, 144.0],
            [272.0, 144.0],
            [320.0, 144.0],
            [368.0, 144.0],
        ],
        text_call: Some([72.0, origin_x + delta - 12.0, 136.0]),
    }
}

/// `sub_4D7650` (0x004D7650): two-line HUD lap/time layout.  The first line
/// uses `v14[3] - sub_52FA80() - 4.5 * 4.0` and `*v14`; after switching colour
/// to `0xFF808080` the second line subtracts the text height and shifts x by
/// `4.5 * 3.0`.  Returns the final `(x, y)` rectangle origin.
pub fn sub_4d7650(v14: [f32; 4], first_text_width: f32, second_text_width: f32) -> (i32, i32) {
    let y_first = (v14[3] as f64 - first_text_width as f64 - 4.5_f64 * 4.0) as i32;
    let x_first = v14[0] as i32;
    let y_second = (y_first as f64 - second_text_width as f64) as i32;
    let x_second = (x_first as f64 - 4.5_f64 * 3.0) as i32;
    (x_second, y_second)
}

/// `sub_4DA810` (0x004DA810) / `sub_4DAAE0` (0x004DAAE0) clip flags.
pub const RETAIL_CLIP_X_MIN: i32 = 0;
pub const RETAIL_CLIP_X_MAX: i32 = 0x4570_0000;
pub const RETAIL_CLIP_Y_MIN: i32 = 0x42F0_0000;
pub const RETAIL_CLIP_Y_MAX: i32 = 0x44FF_0000;
pub const RETAIL_CLIP_RHW_MIN: i32 = 0;
pub const RETAIL_CLIP_RHW_LIMIT: i32 = 0x3F80_0000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClipLimits {
    pub x_min: i32,
    pub x_max: i32,
    pub y_min: i32,
    pub y_max: i32,
    pub rhw_min: i32,
    pub rhw_limit: i32,
}

pub const RETAIL_CLIP_LIMITS: ClipLimits = ClipLimits {
    x_min: RETAIL_CLIP_X_MIN,
    x_max: RETAIL_CLIP_X_MAX,
    y_min: RETAIL_CLIP_Y_MIN,
    y_max: RETAIL_CLIP_Y_MAX,
    rhw_min: RETAIL_CLIP_RHW_MIN,
    rhw_limit: RETAIL_CLIP_RHW_LIMIT,
};

/// The 32-byte CPU vertex laid out at `unk_5BC4FC` in pairfinal: x,y,z,rhw,
/// colour,specular,u,v.  The template has rhw bits `0x3F7FFF00` and colour
/// `0xFFFFFFFF`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClipVertex {
    pub x: u32,
    pub y: u32,
    pub z: u32,
    pub rhw: u32,
    pub color: u32,
    pub specular: u32,
    pub u: u32,
    pub v: u32,
}

impl ClipVertex {
    pub const RETAIL_TEMPLATE: Self = Self {
        x: 0,
        y: 0,
        z: 0,
        rhw: 0x3F7F_FF00,
        color: 0xFFFF_FFFF,
        specular: 0,
        u: 0,
        v: 0,
    };

    fn clip_flags(&self, limits: &ClipLimits) -> u8 {
        let rhw = self.rhw as i32;
        if rhw < limits.rhw_min || rhw >= limits.rhw_limit {
            return 16;
        }
        let mut f = 0u8;
        let y = self.y as i32;
        if y < 0 || y < limits.y_min {
            f = 8;
        } else if y > limits.y_max {
            f = 4;
        }
        let x = self.x as i32;
        if x < 0 || x < limits.x_min {
            f |= 1;
        } else if x > limits.x_max {
            f |= 2;
        }
        f
    }
}

/// `sub_4DAAE0` (0x004DAAE0): fill three vertices from the pairfinal template,
/// set x/y/colour, compute the three clip flags and either call the 3-vertex
/// draw (`a7 != 0`) or the three 2-vertex edge draws.
pub fn sub_4daae0(
    points: [[i32; 2]; 3],
    color: u32,
    a7: i32,
    limits: &ClipLimits,
    mut draw3: impl FnMut(&[ClipVertex; 3]),
    mut draw2: impl FnMut(&ClipVertex, &ClipVertex),
) -> [u8; 3] {
    let mut out = [ClipVertex::RETAIL_TEMPLATE; 3];
    let mut flags = [0u8; 3];
    for k in 0..3 {
        let x = points[k][0] as u32;
        let y = points[k][1] as u32;
        out[k] = ClipVertex {
            x,
            y,
            color,
            ..ClipVertex::RETAIL_TEMPLATE
        };
        flags[k] = out[k].clip_flags(limits);
    }
    if a7 != 0 {
        draw3(&out);
    } else {
        draw2(&out[0], &out[1]);
        draw2(&out[1], &out[2]);
        draw2(&out[2], &out[0]);
    }
    flags
}

/// `sub_4DA810` (0x004DA810): four-vertex variant.  `deduce = a9 != 0` selects
/// one 4-vertex call (`sub_454E60`) instead of the chained `sub_4543D0`
/// edges (0→1, 1→2, 2→3, 3→0).
pub fn sub_4da810(
    points: [[i32; 2]; 4],
    color: u32,
    deduce: i32,
    limits: &ClipLimits,
    mut draw4: impl FnMut(&[ClipVertex; 4]),
    mut draw2: impl FnMut(&ClipVertex, &ClipVertex),
) -> [u8; 4] {
    let mut out = [ClipVertex::RETAIL_TEMPLATE; 4];
    let mut flags = [0u8; 4];
    for k in 0..4 {
        out[k] = ClipVertex {
            x: points[k][0] as u32,
            y: points[k][1] as u32,
            color,
            ..ClipVertex::RETAIL_TEMPLATE
        };
        flags[k] = out[k].clip_flags(limits);
    }
    if deduce != 0 {
        draw4(&out);
    } else {
        draw2(&out[0], &out[1]);
        draw2(&out[1], &out[2]);
        draw2(&out[2], &out[3]);
        draw2(&out[3], &out[0]);
    }
    flags
}

/// `sub_4E5BA0` (0x004E5BA0): player HUD selection clamp.  Returns 0.  When
/// `sub_480190() == 0 && sub_4AA050()` it stores `a1` and `v7 = clamp(...)`
/// into the counters at +150/+152 using the `v7 - field140` comparison.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SelectionClampState {
    pub field140: i32,
    pub field148: i32,
    pub word150_low: i32,
    pub word150_high: i32,
    pub word152: i32,
    pub dword172: i32,
    pub byte158: u8,
    pub dword180: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectionClampInput {
    pub gate_480190_zero: bool,
    pub scene_ready: bool,
    pub v7: i32,
    pub a1: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SelectionClampPlan {
    pub updated: bool,
    pub callback_mode: i32,
    pub call_4e6380: bool,
    pub call_4e64c0: bool,
    pub call_4e6720: bool,
    pub call_4e5cf0: bool,
}

pub fn sub_4e5ba0(
    state: &mut SelectionClampState,
    input: SelectionClampInput,
    mut call_4e5630: impl FnMut(i32, i32),
) -> SelectionClampPlan {
    let mut plan = SelectionClampPlan::default();
    if !(input.gate_480190_zero && input.scene_ready) {
        return plan;
    }
    plan.updated = true;
    let v7 = input.v7;
    if state.word150_low != 0 {
        let v1 = state.field140 >> 16;
        if (state.field148 >> 16) >= v7 - v1 {
            let v2 = if v7 - v1 <= 0 {
                0
            } else {
                (v7 - v1) as i16 as i32
            };
            state.word150_low = v2;
        }
    }
    if state.word150_high > v7 - (state.field148 >> 16) {
        state.word152 = state.word150_low;
    }
    plan.call_4e6380 = true;
    plan.call_4e64c0 = true;
    plan.call_4e6720 = true;
    if state.dword172 != 0 {
        let mode = if state.byte158 != 0 { 2 } else { 3 };
        plan.callback_mode = mode;
        call_4e5630(state.dword172, mode);
    }
    if state.dword180 != 0 {
        plan.call_4e5cf0 = true;
    }
    let _ = input.a1;
    plan
}

/// `sub_4E79B0` (0x004E79B0): format `%sSlides\T%d_%02d.qfs` with the
/// per-track value from `dword_5BA1D0[dword_7C4CE4]` and the slide index 0,
/// copy the current state word and clear bits `0x0F00` (`&= 0xFFFFF0FF`).
pub fn sub_4e79b0(
    base_path: &str,
    track_value: i32,
    state_82581c: i32,
    state_821560: &mut u32,
    state_821564: &mut u32,
) -> Option<String> {
    if state_82581c != 0 {
        return None;
    }
    let path = format!("{}Slides\\T{}_00.qfs", base_path, track_value);
    *state_821564 = *state_821560;
    *state_821560 &= 0xFFFF_F0FF;
    Some(path)
}

/// `sub_4E8A30` (0x004E8A30): consume the first `a1` ticks of the schedule,
/// compact the remaining entries (`dword_81EB4C -= i`), advance
/// `dword_81EB58`, and return 1 on success / 0 when no schedule exists or
/// `a1 < first threshold`.  `draw` models the `dword_81EB44 != 0` quad pass.
pub fn sub_4e8a30(
    a1: i32,
    schedule: &mut Vec<(i32, i32, i32)>, // (threshold, value, spare)
    elapsed: &mut i32,
    cursor: &mut i32,
    frames: &mut i32,
    draws: &mut usize,
) -> i32 {
    if schedule.is_empty() {
        return 0;
    }
    if a1 < schedule[0].0 {
        return 0;
    }
    let mut i = 1usize;
    while i < schedule.len() && a1 >= schedule[i].0 {
        i += 1;
    }
    *draws += i;
    *elapsed = elapsed.wrapping_add(a1 - schedule[i - 1].0);
    *cursor = cursor.wrapping_add(i as i32 - 1);
    *frames += 1;
    let keep = schedule.len().saturating_sub(i);
    let mut next = Vec::with_capacity(keep);
    for m in 0..keep {
        next.push(schedule[m + i]);
    }
    *schedule = next;
    1
}

/// `sub_4EA920` (0x004EA920): state-gated transition with closure callbacks.
#[allow(clippy::too_many_arguments)]
pub fn sub_4ea920(
    gate_826518: i32,
    word_82650c: u16,
    word_8264ce: u16,
    word_8264ca: u16,
    state_7c4d3c: &mut i32,
    mut probe: impl FnMut() -> i32,
    mut setup: impl FnMut(),
    mut check: impl FnMut() -> i32,
    mut rollback: impl FnMut(),
    mut pre_commit: impl FnMut(),
    mut commit: impl FnMut(),
    mut finish: impl FnMut(i32),
) -> i32 {
    if gate_826518 == 0 {
        return 1;
    }
    if word_82650c == 0 {
        if word_8264ce != 1 {
            return 0;
        }
    } else {
        if *state_7c4d3c == 0 {
            return 0;
        }
        let result = probe();
        if result == 0 {
            return result;
        }
        setup();
        if check() == 0 || word_8264ca != 0 {
            rollback();
            return 0;
        }
        pre_commit();
    }
    *state_7c4d3c = 1;
    commit();
    finish(1);
    1
}

/// `sub_4EB760` (0x004EB760): read `a4` bytes in chunks of at most 248,
/// logging/submitting every chunk; on a short read return -1.  After the
/// read phase either flush `sub_510850` or close, then copy exactly 300 bytes
/// from the static table into `dest + 1` in the same 248-byte chunking.
pub fn sub_4eb760(
    dest: &mut [u8; 301],
    payload300: &[u8; 300],
    total: i32,
    mut read_chunk: impl FnMut(usize) -> bool,
    mut log: impl FnMut(),
    mut submit: impl FnMut(),
    mut on_tail: impl FnMut(),
) -> i32 {
    let mut remaining = total;
    while remaining > 0 {
        let chunk = remaining.min(248) as usize;
        if !read_chunk(chunk) {
            return -1;
        }
        log();
        submit();
        remaining -= chunk as i32;
    }
    on_tail();
    let mut written = 0usize;
    let mut remaining = 300i32;
    while remaining > 0 {
        let chunk = remaining.min(248) as usize;
        dest[1 + written..1 + written + chunk]
            .copy_from_slice(&payload300[written..written + chunk]);
        written += chunk;
        log();
        submit();
        remaining -= chunk as i32;
    }
    0
}

/// `sub_4F7720` (0x004F7720): fixed initialization order.  The three
/// selector calls are 2, 1, 0 with `sub_5344E0` after each, and `a1 != 0`
/// triggers `sub_4E7FA0` before the final three calls.
pub fn sub_4f7720(a1: i32) -> Vec<&'static str> {
    let mut out = vec![
        "sub_429F20",
        "sub_51A710",
        "sub_51A320(0)",
        "sub_51A360",
        "sub_46D6E0(0,0,480,640)",
        "sub_469170(3,0)",
        "dword_9E7FDC(2)",
        "sub_5344E0",
        "dword_9E7FDC(1)",
        "sub_5344E0",
        "dword_9E7FDC(0)",
    ];
    if a1 != 0 {
        out.push("sub_4E7FA0");
    }
    out.extend_from_slice(&[
        "sub_5116E0",
        "sub_459EB0",
        "sub_51BB50",
        "sub_4CA170",
        "sub_438750",
    ]);
    out
}

/// `sub_4FE800` (0x004FE800): drift-state selector.  The gating conditions
/// (races action 1, timer window 60, byte flags 1103/1107) and the pairs of
/// thresholds (`flt_59BBE8 = 0.5`, byte `0x80`, offsets 1100..1140) are kept.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DriftState {
    pub byte_1100: u8,
    pub byte_1101: u8,
    pub byte_1102: u8,
    pub byte_1103: u8,
    pub byte_1104: u8,
    pub byte_1107: u8,
    pub byte_1135: u8,
    pub gate_action_exists: bool,
    pub gate_table_7c4d84: i32,
    pub gate_853b58: i32,
    pub gate_853b64: i32,
    pub gate_853b5c: i32,
    pub field_1248: i32,
    pub field_1140_372: i32,
}

/// Returns the new value of byte 1103 (the original `return *(a1+1103)`).
pub fn sub_4fe800(s: &mut DriftState, fabs_547600: f32) -> u8 {
    let blocked = !s.gate_action_exists
        || s.gate_table_7c4d84 != 1
        || s.byte_1135 != 0
        || s.gate_853b58 == 0
        || s.gate_853b64.wrapping_add(60) > s.gate_853b5c;
    if blocked {
        s.byte_1103 = 0;
        return 0;
    }
    if s.byte_1107 != 0 {
        s.byte_1103 = 0;
    }
    if s.byte_1102 == s.byte_1107 {
        let near = fabs_547600 < 0.5_f32;
        if near
            || s.byte_1101 <= 0x80
            || s.byte_1104 != 0
            || (s.byte_1107 != 2 && s.byte_1107 != 1)
            || s.byte_1135 != 0
            || s.byte_1103 != 0
        {
            let cond = (near
                && ((s.byte_1100 > 0x80 && s.byte_1107 == 0)
                    || (s.byte_1100 != 0 && s.byte_1107 == 1))
                && s.byte_1104 == 0
                && ((s.byte_1107 == 0 && s.byte_1103 != 0)
                    || (s.byte_1107 == 1 && s.byte_1103 == 0)))
                || (s.byte_1100 != 0
                    && s.byte_1107 == 1
                    && s.byte_1104 == 0
                    && s.gate_table_7c4d84 == 1);
            if cond {
                s.byte_1102 = 2;
                s.byte_1103 = 0;
            } else if near
                && s.byte_1104 == 0
                && s.byte_1103 == 0
                && s.byte_1100 < 8
                && (s.byte_1107 == 0 || s.byte_1107 == 2)
                && s.field_1140_372 + 50 > s.field_1248
            {
                s.byte_1102 = 1;
                s.byte_1103 = 0;
            }
        } else {
            s.byte_1102 = 0;
            s.byte_1103 = 1;
        }
        if s.byte_1103 != 0 {
            if s.byte_1107 != 0 {
                return s.byte_1103;
            }
            let v3 = s.byte_1101;
            s.byte_1101 = s.byte_1100;
            s.byte_1100 = v3;
        }
    } else {
        s.byte_1103 = 0;
    }
    s.byte_1103
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    fn bits(v: f32) -> i32 {
        v.to_bits() as i32
    }

    fn pattern_block() -> RetailSaveBlock {
        let mut b = RetailSaveBlock::zeroed();
        for (i, byte) in b.payload.iter_mut().enumerate() {
            *byte = (i & 0xFF) as u8;
        }
        b.aux = [11, 22, 33, 44, 55, 66, 77, 88];
        b
    }

    #[test]
    fn sub_4801d0_computes_the_level_palette_ramp_and_ui_offsets() {
        let p = sub_4801d0([100.9, 200.1], 0, false);
        assert_eq!((p.x, p.y), (100, 200));
        assert_eq!(p.palette[0], [188, 188, 4_075_608, 4_075_608]);
        assert_eq!(p.palette[1], [-871_890_896; 4]);
        assert_eq!(
            p.palette[2],
            [-16_299_363, -16_446_909, -16_446_909, -16_299_363]
        );
        assert_eq!(
            p.palette[4],
            [-16_299_363, -16_299_363, -16_446_909, -16_446_909]
        );
        assert_eq!(p.final_color, 0x00FF_FFFF);
        assert_eq!(p.glyph, None);

        let p = sub_4801d0([0.0, 0.0], 128, false);
        assert_eq!(
            p.palette[0],
            [1_476_395_196, 1_476_395_196, 1_480_470_616, 1_480_470_616]
        );
        assert_eq!(p.final_color, -2_130_706_433);

        let p = sub_4801d0([37.9, 91.2], 255, true);
        assert_eq!(
            p.palette[0],
            [
                -1_342_177_092,
                -1_342_177_092,
                -1_338_101_672,
                -1_338_101_672
            ]
        );
        assert_eq!(p.final_color, -1);
        let g = p.glyph.expect("UI glyph");
        assert_eq!(g.0, [145, 45, 40, 45]);
        assert_eq!(
            g.1,
            [
                1_058_406_400,
                1_059_192_832,
                1_065_287_680,
                1_059_192_832,
                1_065_287_680,
                1_061_486_592,
                1_058_406_400,
                1_061_486_592,
            ]
        );
        assert_eq!(g.2, 0x10DC);
        assert_eq!(g.3, -1);
    }

    #[test]
    fn sub_481c50_handles_enter_escape_prev_and_next_key_codes() {
        let valid = |v: i32| v == 1 || v == 3;
        let mut cur = 0;
        assert_eq!(sub_481c50(13, &mut cur, 5, valid, |_| true, |_| {}), 0);
        assert_eq!(cur, 0);
        cur = -1;
        assert_eq!(sub_481c50(13, &mut cur, 5, valid, |_| true, |_| {}), 1);
        assert_eq!(cur, -1);
        assert_eq!(sub_481c50(27, &mut cur, 5, valid, |_| true, |_| {}), 3);
        assert_eq!(sub_481c50(0x4801, &mut cur, 5, valid, |_| true, |_| {}), 0);
        assert_eq!(cur, -1);

        let mut changed = Vec::new();
        cur = 0;
        assert_eq!(
            sub_481c50(0x4800, &mut cur, 5, valid, |_| true, |v| changed.push(v)),
            0
        );
        assert_eq!(cur, 3);
        assert_eq!(changed, vec![3]);
        assert_eq!(
            sub_481c50(19200, &mut cur, 5, valid, |_| true, |v| changed.push(v)),
            0
        );
        assert_eq!(cur, 1);
        assert_eq!(changed, vec![3, 1]);
        assert_eq!(
            sub_481c50(20480, &mut cur, 5, valid, |_| true, |v| changed.push(v)),
            0
        );
        assert_eq!(cur, 3);
        assert_eq!(changed, vec![3, 1, 3]);
        assert_eq!(
            sub_481c50(0x4D00, &mut cur, 5, valid, |_| true, |v| changed.push(v)),
            0
        );
        assert_eq!(cur, 1);
    }

    #[test]
    fn sub_485550_restores_the_snapshot_and_writes_score_on_commit() {
        let snapshot = pattern_block();
        let mut cur = snapshot;
        let called = Cell::new(false);
        let r = sub_485550(
            &mut cur,
            |c| c.payload[0] = 0xAA,
            |c| {
                c.payload[0] = 0xAA;
                c.aux[0] = 99;
                0
            },
            || {
                called.set(true);
                -2
            },
        );
        assert_eq!(r, 0);
        assert!(!called.get());
        assert_eq!(cur.payload[0], 0xAA);
        assert_eq!(cur.aux[0], 99);

        let mut cur = snapshot;
        let r = sub_485550(
            &mut cur,
            |_| {},
            |c| {
                c.payload[0] = 0x55;
                c.aux[1] = 123;
                7
            },
            || -2,
        );
        assert_eq!(r, 1);
        assert_eq!(
            cur,
            RetailSaveBlock {
                payload: {
                    let mut p = snapshot.payload;
                    p[4..8].copy_from_slice(&(-2i32).to_le_bytes());
                    p[3864..3868].copy_from_slice(&(-2i32).to_le_bytes());
                    p
                },
                aux: snapshot.aux,
            }
        );
        assert_eq!(cur.payload_i32(4), -2);
        assert_eq!(cur.payload_i32(3864), -2);

        let mut cur = snapshot;
        let r = sub_485550(&mut cur, |_| {}, |_| 1, || 0x1234);
        assert_eq!(r, 1);
        assert_eq!(cur.payload_i32(4), 0x1234);
        assert_eq!(cur.payload_i32(3864), 0x1234);
        assert_eq!(&cur.payload[8..3864], &snapshot.payload[8..3864]);
    }

    #[test]
    fn sub_485480_and_sub_4856f0_gate_and_restore_the_snapshot() {
        let mut cur = pattern_block();
        let events = RefCell::new(Vec::<&'static str>::new());
        assert_eq!(
            sub_485480(
                &mut cur,
                || false,
                |_| {
                    events.borrow_mut().push("lookup");
                    true
                },
                || {
                    events.borrow_mut().push("compatible");
                    true
                },
                |n| events
                    .borrow_mut()
                    .push(if n == 967 { "flush967" } else { "flush?" }),
                |n| events
                    .borrow_mut()
                    .push(if n == 0 { "close0" } else { "close?" }),
            ),
            0
        );
        assert!(events.borrow().is_empty());

        let events = RefCell::new(Vec::<&'static str>::new());
        let mut cur2 = cur;
        assert_eq!(
            sub_485480(
                &mut cur2,
                || true,
                |_| true,
                || false,
                |_| events.borrow_mut().push("flush"),
                |_| events.borrow_mut().push("close"),
            ),
            0
        );
        assert!(events.borrow().is_empty());
        assert_eq!(cur2, cur);

        let events = RefCell::new(Vec::<&'static str>::new());
        let snapshot = cur;
        assert_eq!(
            sub_485480(
                &mut cur,
                || true,
                |id| {
                    events
                        .borrow_mut()
                        .push(if id == u32::from_le_bytes([0, 1, 2, 3]) {
                            "id"
                        } else {
                            "bad-id"
                        });
                    id == u32::from_le_bytes([0, 1, 2, 3])
                },
                || true,
                |n| events
                    .borrow_mut()
                    .push(if n == 967 { "flush967" } else { "flush?" }),
                |n| events
                    .borrow_mut()
                    .push(if n == 0 { "close0" } else { "close?" }),
            ),
            1
        );
        assert_eq!(*events.borrow(), vec!["id", "flush967", "close0"]);
        assert_eq!(cur, snapshot);

        let mut cur = pattern_block();
        let events = RefCell::new(Vec::<&'static str>::new());
        assert_eq!(
            sub_4856f0(
                &mut cur,
                || true,
                |_| false,
                || {
                    events.borrow_mut().push("compatible");
                    true
                },
                |_| events.borrow_mut().push("write"),
                |_| events.borrow_mut().push("release"),
            ),
            0
        );
        assert!(events.borrow().is_empty());

        let snapshot = cur;
        assert_eq!(
            sub_485480(&mut cur, || true, |_| true, || true, |_| {}, |_| {},),
            1
        );
        let events = RefCell::new(Vec::<&'static str>::new());
        assert_eq!(
            sub_4856f0(
                &mut cur,
                || true,
                |_| true,
                || true,
                |n| events
                    .borrow_mut()
                    .push(if n == 967 { "write967" } else { "write?" }),
                |n| events
                    .borrow_mut()
                    .push(if n == 0 { "release0" } else { "release?" }),
            ),
            1
        );
        assert_eq!(*events.borrow(), vec!["write967", "release0"]);
        assert_eq!(cur, snapshot);
    }

    #[test]
    fn sub_48b550_emits_ten_rows_of_cell_labels() {
        let mut init = Vec::new();
        let mut rows = Vec::new();
        let mut log = Vec::new();
        let mut cells = Vec::new();
        let r = sub_48b550(
            |v| init.push(v),
            |i| rows.push(i),
            |i| {
                if i == 0 {
                    2
                } else if i == 4 {
                    1
                } else {
                    0
                }
            },
            |i, j, s| log.push((i, j, s.to_string())),
            &mut cells,
        );
        assert_eq!(r, 0);
        assert_eq!(init, vec![1]);
        assert_eq!(rows, (0..10).collect::<Vec<_>>());
        assert_eq!(cells, vec!["Cell(0,0)", "Cell(0,1)", "Cell(4,0)"]);
        assert_eq!(
            log,
            vec![
                (0, 0, "Cell(0,0)".to_string()),
                (0, 1, "Cell(0,1)".to_string()),
                (4, 0, "Cell(4,0)".to_string()),
            ]
        );
        assert_eq!(cells[0].len(), 9);
    }

    #[test]
    fn sub_48d5c0_remaps_selection_words_and_selects_the_state_array() {
        let mut wide_state = [0xAAi32; 24];
        let mut normal_state = [0xBBi32; 24];
        let input = MenuStateInput {
            b14: 11,
            b18: 22,
            b1c: 5,
            b20: 3,
            b24: 1,
            b28: 0,
            b2c: 0,
            b30: 1,
            b34: 2,
            b38: 4,
        };
        let mut selected = Vec::new();
        let mut cancel = Vec::new();
        assert_eq!(
            sub_48d5c0(
                &mut wide_state,
                &mut normal_state,
                true,
                true,
                &input,
                true,
                |a, b, c| selected.push((a, b, c)),
                |w| cancel.push(w),
            ),
            0
        );
        assert_eq!(&wide_state[0..2], &[22, 11]);
        assert_eq!(&wide_state[2..6], &[0, 0, 1, 1]);
        assert_eq!(&wide_state[20..24], &[2, 1, 4, 3]);
        assert_eq!(wide_state[7], 1);
        assert_eq!(wide_state[10], 1);
        assert_eq!(wide_state[12], 1);
        assert_eq!(wide_state[9], 0xAA);
        assert_eq!(normal_state, [0xBB; 24]);
        assert_eq!(selected, vec![(0xAA, 0xAA, 0)]);
        assert_eq!(cancel, vec![true]);

        let mut wide_state = [0xCCi32; 24];
        let mut normal_state = [0xAAi32; 24];
        let input = MenuStateInput {
            b14: 5,
            b18: 6,
            b1c: 2,
            b20: 1,
            b24: 1,
            b28: 7,
            b2c: 1,
            b30: 0,
            b34: 0,
            b38: 0,
        };
        let mut selected = Vec::new();
        let mut cancel = Vec::new();
        assert_eq!(
            sub_48d5c0(
                &mut wide_state,
                &mut normal_state,
                false,
                false,
                &input,
                false,
                |a, b, c| selected.push((a, b, c)),
                |w| cancel.push(w),
            ),
            0
        );
        assert_eq!(&normal_state[0..4], &[6, 5, 1, 1]);
        assert_eq!(&normal_state[4..6], &[0, 0]);
        assert_eq!(normal_state[20], 0);
        assert_eq!(normal_state[22], 1);
        assert_eq!(normal_state[7], 0);
        assert_eq!(normal_state[9], 1);
        assert_eq!(normal_state[12], 0);
        assert_eq!(normal_state[6], 1);
        assert_eq!(&wide_state, &[0xCC; 24]);
        assert_eq!(selected, vec![(0xAA, 6, 1)]);
        assert!(cancel.is_empty());
    }

    #[test]
    fn sub_48ef10_parses_ini_lines_with_comments_sections_and_whitespace() {
        let lines = vec![
            b"; comment\r\n".to_vec(),
            b"\r\n".to_vec(),
            b"[SECTION]\r\n".to_vec(),
            b"key = value\r\n".to_vec(),
            b"other=two words\r\n".to_vec(),
            b"badline\n".to_vec(),
            b" a\tb = 2 \n".to_vec(),
        ];
        let mut it = lines.into_iter();
        let mut next = || it.next();
        let mut count = 0u32;
        assert_eq!(
            sub_48ef10(&mut next, &mut count),
            Some(("[SECTION]".to_string(), String::new()))
        );
        assert_eq!(count, 3);
        assert_eq!(
            sub_48ef10(&mut next, &mut count),
            Some(("key".to_string(), "value".to_string()))
        );
        assert_eq!(count, 4);
        assert_eq!(
            sub_48ef10(&mut next, &mut count),
            Some(("other".to_string(), "two words".to_string()))
        );
        assert_eq!(count, 5);
        assert_eq!(
            sub_48ef10(&mut next, &mut count),
            Some(("ab".to_string(), "2 ".to_string()))
        );
        assert_eq!(count, 7);
        assert_eq!(sub_48ef10(&mut next, &mut count), None);
        assert_eq!(count, 7);
    }

    #[test]
    fn sub_490100_clamps_hint_geometry_and_sets_alpha_and_colours() {
        let mut s = HintLayoutState {
            active: false,
            wide: false,
            ui_mode: false,
            now: 0,
            deadline: 10,
            anchor_x: 0,
            anchor_y: 0,
            x: 1,
            y: 2,
            w: 3,
            h: 4,
            alpha_bits: 0x1234,
            cursor_x: 123,
            cursor_y: 7,
        };
        let snapshot = s;
        assert_eq!(sub_490100(&mut s, false).0, 0);
        assert_eq!(s, snapshot);

        let mut s = HintLayoutState {
            active: true,
            wide: false,
            ui_mode: false,
            now: 20,
            deadline: 20,
            anchor_x: 100,
            anchor_y: 50,
            x: 1,
            y: 2,
            w: 600,
            h: 500,
            alpha_bits: 0x3F666666,
            cursor_x: 123,
            cursor_y: 7,
        };
        let (ret, draw) = sub_490100(&mut s, false);
        assert_eq!(ret, 0);
        assert_eq!((s.x, s.y), (114, 53));
        assert_eq!(s.w, 630 - 114);
        assert_eq!(s.h, 500 - 53 - 8);
        assert_eq!(s.alpha_bits, 1.0f32.to_bits());
        assert_eq!(draw.color_pair, Some([-5_439_489, -6_438_149]));
        assert_eq!(draw.underline, Some(-16_777_216));
        assert!(draw.ui_text);
        assert_eq!(draw.highlight, None);

        let mut s = HintLayoutState {
            active: true,
            wide: true,
            ui_mode: true,
            now: 20,
            deadline: 20,
            anchor_x: 0,
            anchor_y: 0,
            x: 0,
            y: 0,
            w: 10,
            h: 10,
            alpha_bits: 0,
            cursor_x: 0,
            cursor_y: 0,
        };
        let (ret, draw) = sub_490100(&mut s, true);
        assert_eq!(ret, 0);
        assert_eq!((s.x, s.y), (14, 3));
        assert_eq!((s.w, s.h), (10, 10));
        assert_eq!(draw.highlight, Some(4_754_685));
        assert!(!draw.ui_text);
        assert_eq!(s.alpha_bits, 1.0f32.to_bits());

        let mut s = HintLayoutState {
            active: true,
            wide: false,
            ui_mode: false,
            now: 1,
            deadline: 20,
            anchor_x: 999,
            anchor_y: 999,
            x: 7,
            y: 8,
            w: 9,
            h: 10,
            alpha_bits: 0,
            cursor_x: 123,
            cursor_y: 7,
        };
        let (ret, draw) = sub_490100(&mut s, false);
        assert_eq!(ret, 27);
        assert_eq!((s.x, s.y, s.w, s.h), (7, 8, 123, 27));
        assert_eq!(draw, HintDraw::default());
    }

    #[test]
    fn sub_493fb0_builds_banner_plan_with_offsets_and_float_constants() {
        let mut i = BannerInput {
            a2: 0,
            a3: 0,
            has_ptr120: true,
            ptr120_value: 0x77,
            flags_byte: 0x80,
            state88: 2,
            word104: 0,
            overlay124: false,
            overlay132: false,
        };
        let p = sub_493fb0(&i);
        assert!(p.reset_100);
        assert!(!p.call_490430);
        assert!(!p.call_5061f0);
        assert!(!p.call_45f990);
        assert_eq!(p.call_4915b0, None);
        assert!(!p.call_490100);

        i.a2 = 1;
        i.a3 = 0x33;
        i.flags_byte = 0;
        i.state88 = 2;
        i.word104 = 1;
        let p = sub_493fb0(&i);
        assert!(!p.reset_100);
        assert!(p.call_490430);
        assert!(p.call_45f990);
        assert!(!p.call_5061f0);
        assert_eq!(p.call_4915b0, None);
        assert!(p.call_490100);

        i.word104 = 0;
        let p = sub_493fb0(&i);
        let (x, y, f1, f2, a2) = p.call_4915b0.expect("4915b0");
        assert_eq!((x, y, a2), (0x77, 0x33, 1));
        assert_eq!(f1.to_bits(), 0x3F7F_FF00);
        assert_eq!(f2.to_bits(), 0x3780_0080);

        i.flags_byte = 1;
        i.state88 = 1;
        i.overlay124 = true;
        i.word104 = 5;
        let p = sub_493fb0(&i);
        assert!(!p.call_490430);
        assert!(p.call_5061f0);
        assert!(p.call_4915b0.is_some());
    }

    #[test]
    fn sub_496260_installs_gamma_and_feature_visibility_bits() {
        let a = sub_496260(false, false, false, false);
        let names: Vec<_> = a.iter().map(|p| p.name).collect();
        assert_eq!(
            names,
            vec![
                "GAMMA_INTENSITY",
                "GRAPH_PERSP",
                "WIDESCREEN_BUTTON",
                "CARSHADE",
                "Z_BUFFER",
                "PROJ_TEX"
            ]
        );
        assert_eq!(a[0].callback, Some(0x0048_7B20));
        assert_eq!((a[1].or_mask, a[1].and_mask), (1, 0xFF));
        assert_eq!(a[2].callback, Some(0x0049_6230));
        assert_eq!(a[2].or_mask, 0);
        assert_eq!(a[3].or_mask, 0);
        assert_eq!((a[4].or_mask, a[4].and_mask), (1, 0xFF));
        assert_eq!((a[5].or_mask, a[5].and_mask), (1, 0xFF));
        assert_eq!(0.6f32.to_bits(), 0x3F19_999A);

        let b = sub_496260(true, true, true, true);
        let names: Vec<_> = b.iter().map(|p| p.name).collect();
        assert_eq!(
            names,
            vec![
                "GAMMA_INTENSITY",
                "GRAPH_LENSFLARE",
                "GRAPH_FOG",
                "WIDESCREEN_BUTTON",
                "CARSHADE",
                "Z_BUFFER",
                "PROJ_TEX"
            ]
        );
        assert_eq!(b[3].callback, None);
        assert_eq!(b[3].or_mask, 1);
        assert_eq!(b[4].or_mask, 1);
        assert_eq!((b[5].or_mask, b[5].and_mask), (0, 0xFE));
        assert_eq!((b[6].or_mask, b[6].and_mask), (0, 0xFE));
        assert_eq!(0xFFu8 & b[5].and_mask | b[5].or_mask, 0xFE);
    }

    #[test]
    fn sub_49abe0_fills_ten_804_byte_slots_and_overwrites_slot_nine() {
        let mut slots: Vec<[u8; RETAIL_SLOT_BYTES]> = Vec::new();
        for i in 0..9u8 {
            let mut p = [0u8; RETAIL_SLOT_BYTES];
            p[4] = i;
            assert_eq!(sub_49abe0(&mut slots, p), None);
            assert_eq!(slots.len(), i as usize + 1);
        }
        let mut last = [0u8; RETAIL_SLOT_BYTES];
        last[4] = 0x77;
        assert_eq!(sub_49abe0(&mut slots, last), Some(9));
        assert_eq!(slots.len(), 10);
        for (i, s) in slots.iter().enumerate() {
            assert_eq!(i32::from_le_bytes(s[0..4].try_into().unwrap()), i as i32);
        }
        assert_eq!(slots[9][4], 0x77);
        let mut extra = [0u8; RETAIL_SLOT_BYTES];
        extra[4] = 0xEE;
        assert_eq!(sub_49abe0(&mut slots, extra), Some(9));
        assert_eq!(slots.len(), 10);
        assert_eq!(slots[9][0..4], 9u32.to_le_bytes());
        assert_eq!(slots[9][4], 0xEE);
        assert_eq!(slots[8][4], 8);
    }

    #[test]
    fn sub_49d260_sums_weights_and_pairs_bar_ids_three_to_six() {
        let p = sub_49d260(
            2.5,
            [10.0, 20.0, 30.0, 40.0],
            [1.5, 2.25, 3.0, 4.5],
            "LAP",
            "1:23",
        );
        assert_eq!(p.opacity_begin.to_bits(), 0x3E99_999A);
        assert_eq!(p.opacity_end, 0.0);
        assert_eq!(p.scale, 2.5);
        assert_eq!(p.total, 11.25);
        assert_eq!(
            p.bars,
            [
                (3, 10.0, 1.5, 2.5),
                (4, 20.0, 2.25, 2.5),
                (5, 30.0, 3.0, 2.5),
                (6, 40.0, 4.5, 2.5),
            ]
        );
        assert_eq!(p.summary, "LAP: 1:23");
    }

    #[test]
    fn sub_49f2f0_converts_ui_and_layout_coordinates_and_restores_state() {
        let mut saved = 0x55;
        let r = sub_49f2f0(true, true, true, true, &mut saved, 7.5, 3, || {
            panic!("UI branch must not call layout")
        });
        assert_eq!(r, (Some(0), Some(1600)));
        assert_eq!(saved, 0x55);

        let mut saved = 0x55;
        let r = sub_49f2f0(true, true, true, false, &mut saved, 0.0, 1, || {
            (12.75, -3.2)
        });
        assert_eq!(r, (Some(-3), Some(12)));
        assert_eq!(saved, 0x55);

        let mut saved = 0x55;
        let r = sub_49f2f0(true, false, true, false, &mut saved, 0.0, 1, || (9.9, 8.8));
        assert_eq!(r, (None, Some(9)));
        assert_eq!(saved, 0x55);

        let mut saved = 0x55;
        let r = sub_49f2f0(false, true, true, false, &mut saved, 0.0, 1, || {
            panic!("a1==0 must not call layout")
        });
        assert_eq!(r, (Some(0), Some(0)));
        assert_eq!(saved, 0x55);
    }

    #[test]
    fn sub_49fbb0_lays_out_centred_glyphs_with_alignment_branches() {
        let mut measure = |s: &str| s.len() as i32 * 2;
        let l = sub_49fbb0("ABC", 100, 100, 1, 10.0, &mut measure);
        assert_eq!(l.step, 4);
        assert_eq!(l.start_y, 88);
        assert_eq!(l.returned, 3);
        assert_eq!(
            l.glyphs,
            vec![
                GlyphPlacement {
                    text: "A ".to_string(),
                    x: 98,
                    y: 88
                },
                GlyphPlacement {
                    text: "B ".to_string(),
                    x: 98,
                    y: 92
                },
                GlyphPlacement {
                    text: "C ".to_string(),
                    x: 98,
                    y: 96
                },
            ]
        );
        let l = sub_49fbb0("ABC", 100, 100, 2, 10.0, &mut measure);
        assert_eq!(l.start_y, 94);
        assert_eq!(l.glyphs[0].y, 94);
        let l = sub_49fbb0("ABC", 100, 100, 0, 10.0, &mut measure);
        assert_eq!(l.start_y, 100);
        assert_eq!(l.glyphs[2].y, 108);
        let l = sub_49fbb0("AB", 50, 20, 4, 3.0, &mut measure);
        assert_eq!(l.step, 1);
        assert_eq!(l.start_y, 18);
        assert_eq!(l.returned, 2);
    }

    #[test]
    fn sub_4a3200_copies_or_ellipsises_the_secondary_label() {
        assert_eq!(
            sub_4a3200(1, "GlamSub", "Toyota"),
            ("GlamSub".to_string(), "Toyota".to_string())
        );
        assert_eq!(
            sub_4a3200(0, "GlamSub", "Toyota"),
            ("GlamSub".to_string(), "Toyota...".to_string())
        );
        assert_eq!(
            sub_4a3200(2, "GlamSub", "Toyota"),
            ("GlamSub".to_string(), "Toyota...".to_string())
        );
    }

    #[test]
    fn sub_4a4b50_runs_the_mode_switch_and_checks_in_order() {
        assert!(sub_4a4b50(1, 1, 0, || panic!()).is_empty());

        let mut checks = [0i32, 1].into_iter();
        let events = sub_4a4b50(0, 1, 1, || checks.next().unwrap());
        let names: Vec<_> = events.iter().map(|e| e.name).collect();
        assert_eq!(names[0..3], ["sub_523FA0", "sub_497DD0", "sub_547C8C"]);
        assert_eq!(events[2].arg, 8);
        assert!(names.contains(&"sub_4A3E20"));
        assert!(!names.contains(&"sub_4A40D0"));
        assert_eq!(names.iter().filter(|n| **n == "sub_497E40").count(), 2);
        assert_eq!(
            events
                .iter()
                .filter(|e| e.name == "sub_497E40")
                .map(|e| e.arg)
                .collect::<Vec<_>>(),
            vec![0, 1]
        );
        assert!(!names.contains(&"sub_4A3430"));
        assert_eq!(*names.last().unwrap(), "sub_49A490");

        let mut checks = [0i32, 1].into_iter();
        let events = sub_4a4b50(0, 3, 0, || checks.next().unwrap());
        let names: Vec<_> = events.iter().map(|e| e.name).collect();
        assert!(names.contains(&"sub_4A40D0"));
        assert!(!names.contains(&"sub_49C330"));
        assert_eq!(
            events
                .iter()
                .filter(|e| e.name == "sub_497E40")
                .map(|e| e.arg)
                .collect::<Vec<_>>(),
            vec![0]
        );
        assert!(!names.contains(&"sub_4A3430"));
        assert!(!names
            .iter()
            .any(|n| *n == "sub_4A3E20" || *n == "sub_4A3FC0" || *n == "sub_4A3810"));

        let mut checks = [1i32, 1].into_iter();
        let events = sub_4a4b50(0, 2, 0, || checks.next().unwrap());
        assert!(events.iter().any(|e| e.name == "sub_4A3FC0"));
        let mut checks = [1i32, 1].into_iter();
        let events = sub_4a4b50(0, 4, 0, || checks.next().unwrap());
        assert!(events.iter().any(|e| e.name == "sub_4A3810"));
    }

    #[test]
    fn sub_4a6410_advances_and_draws_the_fifteen_bar_fade() {
        let bars: [i16; 15] = std::array::from_fn(|i| i as i16);
        let mut state = FadeAnimation { step: 59, phase: 0 };
        let mut calls = Vec::new();
        let r = sub_4a6410(&mut state, false, bars, |c| calls.push(c));
        assert_eq!(r, 1);
        assert_eq!(state, FadeAnimation { step: 0, phase: 1 });
        assert_eq!(
            calls,
            vec![FadeBarCall {
                x: 14 + 25,
                color1: -1,
                color2: -1
            }]
        );

        let mut state = FadeAnimation { step: 0, phase: 1 };
        let mut calls = Vec::new();
        let r = sub_4a6410(&mut state, true, bars, |c| calls.push(c));
        assert_eq!(r, 0);
        assert_eq!(state, FadeAnimation { step: 12, phase: 2 });
        assert!(calls.is_empty());

        let mut state = FadeAnimation {
            step: 256,
            phase: 1,
        };
        let mut calls = Vec::new();
        let r = sub_4a6410(&mut state, true, bars, |c| calls.push(c));
        assert_eq!(r, 0);
        assert_eq!(state.phase, 2);
        assert_eq!(
            calls,
            vec![FadeBarCall {
                x: 378,
                color1: -1,
                color2: -1
            }]
        );

        let mut state = FadeAnimation { step: 0, phase: 0 };
        let mut calls = Vec::new();
        let r = sub_4a6410(&mut state, false, [5; 15], |c| calls.push(c));
        assert_eq!(r, 1);
        assert_eq!(calls.len(), 1);
        assert_eq!(
            calls[0],
            FadeBarCall {
                x: 30,
                color1: -1,
                color2: -1
            }
        );
        assert_eq!(state.step, 1);
    }

    #[test]
    fn sub_4a67b0_advances_progress_timer_and_phase_cue() {
        let bars = [0i16; 15];
        let mut st = FadeCueState {
            current_racer: 2,
            target_racer: 2,
            progress: 0,
            timer: 0,
            flag: 0,
            phase: 0,
            last_6950: 0,
            fade: FadeAnimation::default(),
        };
        let mut polls = [1i32, 1, 0].into_iter();
        let mut racers = Vec::new();
        let mut progress = Vec::new();
        let mut extra = 0;
        let mut texts = Vec::new();
        let mut fades = Vec::new();
        let r = sub_4a67b0(
            &mut st,
            bars,
            true,
            3,
            |c| racers.push(c),
            |p, w| progress.push((p, w)),
            || polls.next().unwrap_or(0),
            || 0x1234,
            || extra += 1,
            |phase| phase == 1,
            |phase| 100 + phase,
            |c, y| texts.push((c, y)),
            |call| fades.push(call),
        );
        assert_eq!(r, 0);
        assert_eq!(racers, vec![2]);
        assert_eq!(progress, vec![(4, 1.0)]);
        assert_eq!((st.progress, st.timer, st.flag, st.phase), (4, 16, 1, 0));
        assert_eq!(extra, 0);
        assert!(texts.is_empty());
        assert!(fades.is_empty());

        let r = sub_4a67b0(
            &mut st,
            bars,
            true,
            3,
            |c| racers.push(c),
            |p, w| progress.push((p, w)),
            || polls.next().unwrap_or(0),
            || 0x1234,
            || extra += 1,
            |phase| phase == 1,
            |phase| 100 + phase,
            |c, y| texts.push((c, y)),
            |call| fades.push(call),
        );
        assert_eq!(r, 0);
        assert_eq!((st.progress, st.timer, st.phase), (8, 32, 1));
        assert_eq!(st.last_6950, 0x1234);
        assert_eq!(extra, 1);
        assert_eq!(texts, vec![(0x20FF_FFFF, 101)]);
        assert_eq!(fades.len(), 1);
        assert_eq!(
            fades[0],
            FadeBarCall {
                x: 25,
                color1: -1,
                color2: -1
            }
        );

        let mut st = FadeCueState {
            current_racer: 1,
            target_racer: 2,
            ..FadeCueState::default()
        };
        assert_eq!(
            sub_4a67b0(
                &mut st,
                bars,
                true,
                3,
                |_| panic!(),
                |_, _| panic!(),
                || panic!(),
                || panic!(),
                || panic!(),
                |_| panic!(),
                |_| panic!(),
                |_, _| panic!(),
                |_| panic!(),
            ),
            9
        );
    }

    #[test]
    fn sub_4a9450_formats_number_lines_with_precision_units_and_colour() {
        let spec = HudTextSpec {
            main: Some("LAP"),
            raw_mode: false,
            precision: 9,
            unit_selector: 1,
            unit1: Some("sec"),
            unit2: None,
            x: 12,
            y: 34,
            raw_string: None,
        };
        let mut measure = |s: &str| s.len() as i32 * 10;
        let p = sub_4a9450(&spec, true, 1.5, false, &mut measure);
        assert_eq!(p.color, -13_305_387);
        assert_eq!(p.main, Some(("LAP".to_string(), 12, 34)));
        assert_eq!(p.value, Some(("1.500000 sec".to_string(), 42, 34)));
        assert_eq!(p.value_extra, None);

        let mut measure = |s: &str| s.len() as i32 * 10;
        let spec2 = HudTextSpec {
            precision: 2,
            ..spec
        };
        let p = sub_4a9450(&spec2, true, 1.5, true, &mut measure);
        assert_eq!(p.color, -7104);
        assert_eq!(p.value, Some(("1.50 sec".to_string(), 42, 34)));

        let mut measure = |_: &str| 30;
        let raw = HudTextSpec {
            main: Some("LAP"),
            raw_mode: true,
            precision: 2,
            unit_selector: 0,
            unit1: None,
            unit2: None,
            x: 12,
            y: 34,
            raw_string: Some("A: 1"),
        };
        let p = sub_4a9450(&raw, true, 0.0, false, &mut measure);
        assert_eq!(p.value, Some(("A: 1".to_string(), 42, 34)));
        assert_eq!(p.value_extra, Some(-1));
        let p = sub_4a9450(&raw, false, 0.0, false, &mut measure);
        assert_eq!(p.value, None);
        assert_eq!(p.main, Some(("LAP".to_string(), 12, 34)));
    }

    #[test]
    fn sub_4a99e0_scales_raw_values_by_one_over_65536() {
        let spec = HudTextSpec {
            main: Some("SPD"),
            raw_mode: false,
            precision: 1,
            unit_selector: 2,
            unit1: None,
            unit2: Some("km"),
            x: 5,
            y: 9,
            raw_string: None,
        };
        let mut measure = |s: &str| s.len() as i32 * 10;
        let p = sub_4a99e0(&spec, true, 65_536, true, &mut measure);
        assert_eq!(p.color, -7104);
        assert_eq!(p.value, Some(("1.0 km".to_string(), 35, 9)));
        assert_eq!(p.value_extra, None);

        let mut measure = |_: &str| 30;
        let raw = HudTextSpec {
            raw_mode: true,
            raw_string: Some("A: 1"),
            x: 5,
            y: 9,
            ..spec
        };
        let p = sub_4a99e0(&raw, true, 0, false, &mut measure);
        assert_eq!(p.value, Some(("A: 1".to_string(), 35, 9)));
        assert_eq!(p.value_extra, Some(-8_388_608));
        assert_eq!(p.color, -13_305_387);
    }

    #[test]
    fn sub_4aa640_applies_the_visibility_masks_for_each_mode() {
        let masks = sub_4aa640(1, 1);
        assert_eq!(masks.len(), 8);
        let names: Vec<_> = masks.iter().map(|m| m.name).collect();
        assert_eq!(
            names,
            vec![
                "copassist1",
                "copassist2",
                "braking1",
                "braking2",
                "collision1",
                "collision2",
                "traction1",
                "traction2"
            ]
        );
        let mut flags = [0u8; 8];
        for (f, m) in flags.iter_mut().zip(masks.iter()) {
            *f = (*f & m.and_mask) | m.or_mask;
        }
        assert_eq!(flags, [1, 0x81, 1, 0x81, 1, 0x81, 1, 0x81]);

        let masks = sub_4aa640(0, 0);
        assert_eq!(
            masks
                .iter()
                .map(|m| (m.or_mask, m.and_mask))
                .collect::<Vec<_>>(),
            vec![
                (1, 0xFF),
                (0x81, 0xFF),
                (0, 0x7E),
                (0, 0x7E),
                (0, 0x7E),
                (0, 0x7E),
                (0, 0x7E),
                (0, 0x7E),
            ]
        );
        let mut flags = [0xFFu8; 8];
        for (f, m) in flags.iter_mut().zip(masks.iter()) {
            *f = (*f & m.and_mask) | m.or_mask;
        }
        assert_eq!(flags, [0xFF, 0xFF, 0x7E, 0x7E, 0x7E, 0x7E, 0x7E, 0x7E]);

        let masks = sub_4aa640(3, 0);
        assert_eq!(
            masks
                .iter()
                .map(|m| (m.or_mask, m.and_mask))
                .collect::<Vec<_>>(),
            vec![
                (0, 0x7E),
                (0, 0x7E),
                (1, 0xFF),
                (0x81, 0xFF),
                (1, 0xFF),
                (0x81, 0xFF),
                (1, 0xFF),
                (0x81, 0xFF),
            ]
        );
        let masks = sub_4aa640(2, 1);
        assert_eq!((masks[0].or_mask, masks[0].and_mask), (1, 0xFF));
        assert_eq!((masks[7].or_mask, masks[7].and_mask), (0x81, 0xFF));
    }

    #[test]
    fn sub_4aa970_dispatches_the_widget_fill_modes_and_callback() {
        let base = HudFillInput {
            mode: 0,
            colors: [1, 2, 3, 4],
            scene_ready: true,
            overlay_present: false,
            hud_available: true,
            render_flag: true,
            has_callback: true,
            callback: 0x55,
        };
        let p = sub_4aa970(&base);
        assert_eq!(p.fills, vec![[1, 2, 3, 4]]);
        assert_eq!(p.callback, Some(0x55));
        let p = sub_4aa970(&HudFillInput { mode: 1, ..base });
        assert_eq!(p.fills.len(), 4);
        assert!(p.fills.iter().all(|c| *c == [1, 2, 3, 4]));
        let p = sub_4aa970(&HudFillInput { mode: 2, ..base });
        assert_eq!(
            p.special_rect,
            Some([-1_610_612_640, -1_610_612_656, -805_306_336, -805_306_352])
        );
        assert_eq!(p.callback, Some(0x55));
        let p = sub_4aa970(&HudFillInput {
            mode: 2,
            overlay_present: true,
            ..base
        });
        assert_eq!(p.special_rect, None);
        assert_eq!(p.callback, None);
        let p = sub_4aa970(&HudFillInput {
            mode: 2,
            scene_ready: false,
            ..base
        });
        assert_eq!(p.special_rect, None);
        let p = sub_4aa970(&HudFillInput { mode: 3, ..base });
        assert!(p.fills.is_empty());
        assert_eq!(p.callback, Some(0x55));
        let p = sub_4aa970(&HudFillInput {
            mode: 4,
            render_flag: true,
            ..base
        });
        assert!(p.wide_call);
        let p = sub_4aa970(&HudFillInput {
            mode: 4,
            render_flag: false,
            ..base
        });
        assert!(!p.wide_call);
        assert_eq!(p.callback, Some(0x55));
        let p = sub_4aa970(&HudFillInput { mode: 5, ..base });
        assert_eq!(p.fills.len(), 4);
        let p = sub_4aa970(&HudFillInput {
            mode: 5,
            hud_available: false,
            ..base
        });
        assert!(p.fills.is_empty());
        assert_eq!(p.callback, None);
        let p = sub_4aa970(&HudFillInput { mode: 6, ..base });
        assert_eq!(p.callback, None);
        assert!(p.fills.is_empty());
    }

    #[test]
    fn sub_4bcda0_returns_one_two_or_zero_for_selected_items() {
        let mut selected = [true].into_iter();
        assert_eq!(
            sub_4bcda0(3, 10, 0, || selected.next().unwrap_or(false), |_| Some(3)),
            1
        );
        let mut selected = [false, true, true].into_iter();
        assert_eq!(
            sub_4bcda0(
                3,
                10,
                0,
                || selected.next().unwrap_or(false),
                |idx| if idx == 11 { Some(4) } else { Some(0) }
            ),
            2
        );
        let mut selected = [false, true, true].into_iter();
        assert_eq!(
            sub_4bcda0(
                3,
                10,
                0,
                || selected.next().unwrap_or(false),
                |idx| if idx == 11 { Some(4) } else { None }
            ),
            0
        );
        let mut selected = [false, true].into_iter();
        assert_eq!(
            sub_4bcda0(
                3,
                10,
                3,
                || selected.next().unwrap_or(false),
                |idx| if idx == 11 { Some(4) } else { None }
            ),
            0
        );
    }

    #[test]
    fn sub_4bff10_submits_four_controller_configs_and_collects_words() {
        let mut seen = Vec::new();
        let (words, end) = sub_4bff10(
            true,
            2,
            true,
            |controller, cfg| {
                seen.push((controller, *cfg));
                100 * seen.len() as i32
            },
            |c| 70 + c,
        );
        assert_eq!(words, [100, 200, 300, 400]);
        assert_eq!(end, 72);
        assert_eq!(seen.len(), 4);
        assert!(seen.iter().all(|(c, _)| *c == 2));
        let c0 = &seen[0].1;
        assert_eq!((c0[0], c0[1], c0[13], c0[14]), (0, 10_000, 200, 10_000));
        assert_eq!((c0[15], c0[16], c0[17], c0[18]), (2, -1, 0, 90));
        assert_eq!(c0[2], MOTION_UNSPECIFIED);
        let c1 = &seen[1].1;
        assert_eq!(
            (c1[0], c1[1], c1[2], c1[3], c1[4]),
            (3, 10_000, 0, 0, 29_412)
        );
        assert_eq!(c1[13], 0x00FF_FFFF);
        let c2 = &seen[2].1;
        assert_eq!(
            (c2[0], c2[1], c2[4], c2[13]),
            (4, 2_000, 100_000, 0x00FF_FFFF)
        );
        let c3 = &seen[3].1;
        assert_eq!(c3[0], 9);
        assert_eq!(c3[1], 0);
        assert_eq!(&c3[2..6], &[10_000, 10_000, 10_000, 10_000]);
        assert_eq!(&c3[6..13], &[0, 0, 10_000, 10_000, 10_000, 10_000, 0]);

        let mut any = false;
        let (words, _) = sub_4bff10(
            true,
            0,
            false,
            |_, cfg| {
                any |= cfg[18] == 0;
                0
            },
            |_| 0,
        );
        assert_eq!(words, [0; 4]);
        assert!(any);
        let (words, end) = sub_4bff10(false, 2, true, |_, _| panic!(), |_| panic!());
        assert_eq!((words, end), ([0; 4], 0));
    }

    #[test]
    fn sub_4c11b0_maps_speed_thresholds_and_engine_state_adjustments() {
        let mut emitted = Vec::new();
        let mut fallbacks = 0;
        let mut has = false;
        let mut last8 = 0;
        let mut last11 = 0;
        let r = sub_4c11b0(
            2.0,
            2,
            |a| emitted.push(a),
            || fallbacks += 1,
            &mut has,
            &mut last8,
            &mut last11,
        );
        assert_eq!(r, 2000);
        assert_eq!(emitted, vec![[2000, 0, 0, 166_667]]);
        assert_eq!((has, last8, last11), (true, 6, 2000));
        assert_eq!(fallbacks, 0);
        let r = sub_4c11b0(
            2.0,
            2,
            |a| emitted.push(a),
            || fallbacks += 1,
            &mut has,
            &mut last8,
            &mut last11,
        );
        assert_eq!(r, 2000);
        assert_eq!(emitted.len(), 1);

        let r = sub_4c11b0(
            250.0,
            18,
            |a| emitted.push(a),
            || fallbacks += 1,
            &mut has,
            &mut last8,
            &mut last11,
        );
        assert_eq!(r, 9000);
        assert_eq!(*emitted.last().unwrap(), [9000, 0, 0, 100_000]);
        let r = sub_4c11b0(
            250.0,
            20,
            |a| emitted.push(a),
            || fallbacks += 1,
            &mut has,
            &mut last8,
            &mut last11,
        );
        assert_eq!(r, 1000);
        assert_eq!(*emitted.last().unwrap(), [1000, 0, 0, 200_000]);

        let before = (has, last8, last11, emitted.len());
        let r = sub_4c11b0(
            1.0,
            2,
            |a| emitted.push(a),
            || fallbacks += 1,
            &mut has,
            &mut last8,
            &mut last11,
        );
        assert_eq!(fallbacks, 1);
        assert_eq!(
            (has, last8, last11, emitted.len(), r),
            (before.0, before.1, before.2, before.3, last11)
        );

        let r = sub_4c11b0(
            7.0,
            0,
            |a| emitted.push(a),
            || fallbacks += 1,
            &mut has,
            &mut last8,
            &mut last11,
        );
        assert_eq!(r, 3000);
        assert_eq!((last8, last11), (6, 3000));
        assert_eq!(fallbacks, 2);
        assert_eq!(emitted.len(), 3);
    }

    #[test]
    fn sub_4c8ed0_retries_eight_times_and_clears_the_flag_on_failure() {
        let mut flag = true;
        let mut purges = Vec::new();
        let mut names = Vec::new();
        let mut opens = Vec::new();
        let mut success = 0;
        let r = sub_4c8ed0(
            &mut flag,
            true,
            false,
            |n| purges.push(n),
            |i, a, b| {
                names.push((i, a, b));
                format!("f{}", i)
            },
            |s| {
                opens.push(s.to_string());
                s != "f2"
            },
            || success += 1,
        );
        assert_eq!(r, 7);
        assert_eq!(purges, vec![12; 8]);
        assert_eq!(names.len(), 3);
        assert_eq!(names[2], (2, true, false));
        assert_eq!(opens, vec!["f0", "f1", "f2"]);
        assert_eq!(success, 2);
        assert!(!flag);

        let mut flag = false;
        let mut purges = 0;
        let r = sub_4c8ed0(
            &mut flag,
            false,
            true,
            |n| {
                assert_eq!(n, 12);
                purges += 1
            },
            |_, _, _| panic!("name must not be built once the flag is clear"),
            |_| panic!("open must not be called once the flag is clear"),
            || panic!(),
        );
        assert_eq!(r, 7);
        assert_eq!(purges, 8);
        assert!(!flag);
    }

    #[test]
    fn sub_4c93b0_selects_sky_weather_and_texture_ids() {
        assert_eq!(sub_4c93b0(None, false, false, false, |_| {}), None);
        assert_eq!(sub_4c93b0(Some(0), false, false, false, |_| {}), None);
        let mut registered = Vec::new();
        let p = sub_4c93b0(Some(0x44), true, true, true, |id| registered.push(id)).unwrap();
        assert_eq!(registered, vec![0x44]);
        assert_eq!(p.ids, [7, 4]);
        assert_eq!(p.weather, "SNNW");
        assert_eq!(
            sub_4c93b0(Some(1), false, false, false, |_| {})
                .unwrap()
                .weather,
            "SUND"
        );
        assert_eq!(
            sub_4c93b0(Some(1), false, true, false, |_| {})
                .unwrap()
                .weather,
            "SUNN"
        );
        assert_eq!(
            sub_4c93b0(Some(1), false, false, true, |_| {})
                .unwrap()
                .weather,
            "SUNW"
        );
        assert_eq!(
            sub_4c93b0(Some(1), false, false, false, |_| {})
                .unwrap()
                .ids,
            [7, 7]
        );
    }

    #[test]
    fn sub_4ce9b0_opens_hud98_and_runs_the_three_lookups() {
        let mut paths = Vec::new();
        let r = sub_4ce9b0(
            "DATA/",
            true,
            |p| {
                paths.push(p.to_string());
                0
            },
            |_| panic!("failed open must not lookup"),
            |_| panic!(),
        );
        assert_eq!(r, None);
        assert_eq!(paths, vec!["DATA/hud98.qfs"]);

        let mut lookups = Vec::new();
        let mut released = Vec::new();
        let r = sub_4ce9b0(
            "DATA/",
            true,
            |p| {
                assert_eq!(p, "DATA/hud98.qfs");
                0x1234
            },
            |t| {
                lookups.push(t);
                t
            },
            |id| released.push(id),
        );
        assert_eq!(r, Some(0x1234));
        assert_eq!(lookups, vec![3, 3, 3]);
        assert_eq!(released, vec![0x1234]);
        let mut lookups = Vec::new();
        let r = sub_4ce9b0(
            "X/",
            false,
            |_| 7,
            |t| {
                lookups.push(t);
                t
            },
            |_| {},
        );
        assert_eq!(r, Some(7));
        assert_eq!(lookups, vec![3, 3, 7]);
    }

    #[test]
    fn sub_4d09b0_checks_the_gates_and_builds_the_scaled_paper_rectangles() {
        let mut i = HudPaperInput {
            mode: 0,
            submenu_flag: false,
            mode2: 0,
            dword_853b74: 0,
            sub_51eda0: false,
            clock_853b5c: 100,
            base_853b64: 100,
            page_5aebf0: 0,
        };
        let p = sub_4d09b0(&i, 10.0);
        assert_eq!(
            p.vertices,
            [
                [1008.0, 648.0],
                [1872.0, 648.0],
                [1872.0, 864.0],
                [1008.0, 864.0]
            ]
        );
        assert_eq!(
            p.sheet_calls,
            [
                [224.0, 144.0],
                [272.0, 144.0],
                [320.0, 144.0],
                [368.0, 144.0]
            ]
        );
        assert_eq!(p.text_call, Some([72.0, 142.0, 136.0]));
        i.page_5aebf0 = 1;
        assert_eq!(sub_4d09b0(&i, 10.0).text_call, Some([72.0, 94.0, 136.0]));
        i.page_5aebf0 = 2;
        assert_eq!(sub_4d09b0(&i, 10.0).text_call, Some([72.0, 46.0, 136.0]));
        i.page_5aebf0 = 3;
        assert_eq!(sub_4d09b0(&i, 10.0).text_call, Some([72.0, -2.0, 136.0]));
        i.page_5aebf0 = 4;
        assert_eq!(sub_4d09b0(&i, 10.0), HudPaperPlan::default());

        let good = HudPaperInput {
            page_5aebf0: 0,
            ..i
        };
        assert_eq!(
            sub_4d09b0(
                &HudPaperInput {
                    mode: 3,
                    submenu_flag: false,
                    ..good
                },
                0.0
            ),
            HudPaperPlan::default()
        );
        assert_ne!(
            sub_4d09b0(
                &HudPaperInput {
                    mode: 3,
                    submenu_flag: true,
                    ..good
                },
                0.0
            ),
            HudPaperPlan::default()
        );
        assert_eq!(
            sub_4d09b0(
                &HudPaperInput {
                    clock_853b5c: 132,
                    ..good
                },
                0.0
            ),
            HudPaperPlan::default()
        );
        assert_eq!(
            sub_4d09b0(
                &HudPaperInput {
                    clock_853b5c: -125,
                    ..good
                },
                0.0
            ),
            HudPaperPlan::default()
        );
        assert_eq!(
            sub_4d09b0(
                &HudPaperInput {
                    clock_853b5c: -124,
                    ..good
                },
                0.0
            ),
            HudPaperPlan::default()
        );
        assert_ne!(
            sub_4d09b0(
                &HudPaperInput {
                    clock_853b5c: -123,
                    ..good
                },
                0.0
            ),
            HudPaperPlan::default()
        );
        assert_ne!(
            sub_4d09b0(
                &HudPaperInput {
                    mode2: 2,
                    dword_853b74: 0,
                    sub_51eda0: false,
                    ..good
                },
                0.0,
            ),
            HudPaperPlan::default()
        );
        assert_eq!(
            sub_4d09b0(
                &HudPaperInput {
                    mode2: 2,
                    dword_853b74: 1,
                    sub_51eda0: false,
                    ..good
                },
                0.0,
            ),
            HudPaperPlan::default()
        );
        assert_ne!(
            sub_4d09b0(
                &HudPaperInput {
                    mode2: 2,
                    dword_853b74: 1,
                    sub_51eda0: true,
                    ..good
                },
                0.0,
            ),
            HudPaperPlan::default()
        );
    }

    #[test]
    fn sub_4d7650_subtracts_widths_and_the_four_point_five_scale() {
        let (x, y) = sub_4d7650([1000.5, 0.0, 0.0, 800.25], 50.5, 30.25);
        assert_eq!((x, y), (986, 700));
    }

    #[test]
    fn sub_4daae0_and_sub_4da810_fill_template_vertices_and_clip_flags() {
        let inside = || {
            [
                [bits(100.0), bits(300.0)],
                [bits(500.0), bits(500.0)],
                [bits(700.0), bits(800.0)],
            ]
        };
        let mut draw3 = 0;
        let mut draw2 = 0;
        let flags = sub_4daae0(
            inside(),
            0x1122_3344,
            1,
            &RETAIL_CLIP_LIMITS,
            |tri| {
                draw3 += 1;
                assert_eq!(tri[0].x, 100.0f32.to_bits());
                assert_eq!(tri[1].y, 500.0f32.to_bits());
                assert!(tri.iter().all(|v| v.color == 0x1122_3344));
                assert!(tri.iter().all(|v| v.rhw == 0x3F7F_FF00));
                assert!(tri.iter().all(|v| v.specular == 0 && v.u == 0 && v.v == 0));
            },
            |_, _| draw2 += 1,
        );
        assert_eq!(flags, [0, 0, 0]);
        assert_eq!((draw3, draw2), (1, 0));
        let mut pairs = 0;
        let _ = sub_4daae0(
            inside(),
            1,
            0,
            &RETAIL_CLIP_LIMITS,
            |_| panic!(),
            |_, _| pairs += 1,
        );
        assert_eq!(pairs, 3);

        let mut bad = inside();
        bad[0][0] = bits(-1.0);
        bad[1][0] = bits(5000.0);
        bad[2][1] = bits(3000.0);
        let flags = sub_4daae0(bad, 1, 1, &RETAIL_CLIP_LIMITS, |_| {}, |_, _| {});
        assert_eq!(flags, [1, 2, 4]);
        let mut bad = inside();
        bad[0][1] = bits(100.0);
        let flags = sub_4daae0(bad, 1, 1, &RETAIL_CLIP_LIMITS, |_| {}, |_, _| {});
        assert_eq!(flags[0], 8);

        let v = ClipVertex {
            rhw: 0x3F80_0000,
            ..ClipVertex::RETAIL_TEMPLATE
        };
        assert_eq!(v.clip_flags(&RETAIL_CLIP_LIMITS), 16);
        let v = ClipVertex {
            rhw: 0xFFFF_FFFF,
            ..ClipVertex::RETAIL_TEMPLATE
        };
        assert_eq!(v.clip_flags(&RETAIL_CLIP_LIMITS), 16);
        assert_eq!(ClipVertex::RETAIL_TEMPLATE.rhw, 0x3F7F_FF00);
        assert_eq!(ClipVertex::RETAIL_TEMPLATE.color, 0xFFFF_FFFF);
        assert_eq!(bits(3840.0), RETAIL_CLIP_X_MAX);
        assert_eq!(bits(120.0), RETAIL_CLIP_Y_MIN);
        assert_eq!(bits(2040.0), RETAIL_CLIP_Y_MAX);
        assert_eq!(bits(1.0), RETAIL_CLIP_RHW_LIMIT);

        let quad = [
            [bits(100.0), bits(300.0)],
            [bits(500.0), bits(500.0)],
            [bits(700.0), bits(800.0)],
            [bits(-2.0), bits(300.0)],
        ];
        let mut draw4 = 0;
        let flags = sub_4da810(
            quad,
            0xAABB_CCDD,
            1,
            &RETAIL_CLIP_LIMITS,
            |q| {
                draw4 += 1;
                assert!(q.iter().all(|v| v.color == 0xAABB_CCDD));
            },
            |_, _| panic!(),
        );
        assert_eq!(flags, [0, 0, 0, 1]);
        assert_eq!(draw4, 1);
        let mut edges = Vec::new();
        let _ = sub_4da810(
            quad,
            1,
            0,
            &RETAIL_CLIP_LIMITS,
            |_| panic!(),
            |a, b| edges.push((a.x, b.x)),
        );
        assert_eq!(edges.len(), 4);
        assert_eq!(edges[0], (100.0f32.to_bits(), 500.0f32.to_bits()));
        assert_eq!(edges[3].0, (-2.0f32).to_bits());
        assert_eq!(edges[3].1, 100.0f32.to_bits());
    }

    #[test]
    fn sub_4e5ba0_clamps_selection_word_and_reports_callbacks() {
        let mut st = SelectionClampState {
            field140: 10 << 16,
            field148: 20 << 16,
            word150_low: 7,
            word150_high: 25,
            word152: 0,
            dword172: 0x1234,
            byte158: 0,
            dword180: 5,
        };
        let mut cb = Vec::new();
        let plan = sub_4e5ba0(
            &mut st,
            SelectionClampInput {
                gate_480190_zero: true,
                scene_ready: true,
                v7: 30,
                a1: 0x99,
            },
            |p, mode| cb.push((p, mode)),
        );
        assert!(plan.updated);
        assert_eq!((st.word150_low, st.word152), (20, 20));
        assert_eq!(cb, vec![(0x1234, 3)]);
        assert!(plan.call_4e6380 && plan.call_4e64c0 && plan.call_4e6720 && plan.call_4e5cf0);
        assert_eq!(plan.callback_mode, 3);

        let mut st = SelectionClampState {
            field140: 10 << 16,
            field148: 20 << 16,
            word150_low: 7,
            word150_high: 5,
            word152: 0,
            dword172: 0x1234,
            byte158: 1,
            dword180: 0,
        };
        let mut cb = Vec::new();
        let plan = sub_4e5ba0(
            &mut st,
            SelectionClampInput {
                gate_480190_zero: true,
                scene_ready: true,
                v7: 30,
                a1: 0,
            },
            |p, mode| cb.push((p, mode)),
        );
        assert_eq!(cb, vec![(0x1234, 2)]);
        assert!(!plan.call_4e5cf0);

        let snapshot = st;
        let plan = sub_4e5ba0(
            &mut st,
            SelectionClampInput {
                gate_480190_zero: false,
                scene_ready: true,
                v7: 30,
                a1: 0,
            },
            |_, _| panic!(),
        );
        assert_eq!(st, snapshot);
        assert_eq!(plan, SelectionClampPlan::default());
    }

    #[test]
    fn sub_4e79b0_formats_slide_path_and_clears_0x0f00() {
        let mut cur = 0x1234_5678u32;
        let mut prev = 0u32;
        let p = sub_4e79b0("DATA/", 3, 0, &mut cur, &mut prev);
        assert_eq!(p.unwrap(), "DATA/Slides\\T3_00.qfs");
        assert_eq!(prev, 0x1234_5678);
        assert_eq!(cur, 0x1234_5078);
        let mut cur2 = cur;
        let mut prev2 = prev;
        assert_eq!(sub_4e79b0("DATA/", 3, 1, &mut cur2, &mut prev2), None);
        assert_eq!((cur2, prev2), (cur, prev));
    }

    #[test]
    fn sub_4e8a30_consumes_schedule_entries_and_compacts_the_queue() {
        let mut schedule = vec![(10, 100, 0), (20, 200, 0), (40, 300, 0)];
        let mut elapsed = 0;
        let mut cursor = 0;
        let mut frames = 0;
        let mut draws = 0;
        assert_eq!(
            sub_4e8a30(
                25,
                &mut schedule,
                &mut elapsed,
                &mut cursor,
                &mut frames,
                &mut draws
            ),
            1
        );
        assert_eq!(schedule, vec![(40, 300, 0)]);
        assert_eq!((elapsed, cursor, frames, draws), (5, 1, 1, 2));
        assert_eq!(
            sub_4e8a30(
                50,
                &mut schedule,
                &mut elapsed,
                &mut cursor,
                &mut frames,
                &mut draws
            ),
            1
        );
        assert_eq!(schedule, vec![]);
        assert_eq!((elapsed, cursor, frames, draws), (15, 1, 2, 3));
        assert_eq!(
            sub_4e8a30(
                99,
                &mut schedule,
                &mut elapsed,
                &mut cursor,
                &mut frames,
                &mut draws
            ),
            0
        );
        let mut schedule = vec![(10, 1, 0)];
        let (mut e, mut c, mut f, mut d) = (0, 0, 0, 0);
        assert_eq!(
            sub_4e8a30(5, &mut schedule, &mut e, &mut c, &mut f, &mut d),
            0
        );
        assert_eq!(schedule, vec![(10, 1, 0)]);
    }

    #[test]
    fn sub_4ea920_takes_the_gate_commit_or_rollback_paths() {
        let mut st = 0;
        let trace = RefCell::new(Vec::<&'static str>::new());
        let r = sub_4ea920(
            0,
            0,
            0,
            0,
            &mut st,
            || {
                trace.borrow_mut().push("probe");
                1
            },
            || trace.borrow_mut().push("setup"),
            || 1,
            || trace.borrow_mut().push("rollback"),
            || trace.borrow_mut().push("pre"),
            || trace.borrow_mut().push("commit"),
            |_| trace.borrow_mut().push("finish"),
        );
        assert_eq!(r, 1);
        assert!(trace.borrow().is_empty());
        assert_eq!(st, 0);

        let mut st = 0;
        let trace = RefCell::new(Vec::<&'static str>::new());
        let r = sub_4ea920(
            1,
            0,
            1,
            0,
            &mut st,
            || {
                trace.borrow_mut().push("probe");
                1
            },
            || trace.borrow_mut().push("setup"),
            || 1,
            || trace.borrow_mut().push("rollback"),
            || trace.borrow_mut().push("pre"),
            || trace.borrow_mut().push("commit"),
            |_| trace.borrow_mut().push("finish"),
        );
        assert_eq!(r, 1);
        assert_eq!(st, 1);
        assert_eq!(*trace.borrow(), vec!["commit", "finish"]);

        let mut st = 0;
        let trace = RefCell::new(Vec::<&'static str>::new());
        assert_eq!(
            sub_4ea920(
                1,
                1,
                0,
                0,
                &mut st,
                || panic!(),
                || panic!(),
                || panic!(),
                || panic!(),
                || panic!(),
                || panic!(),
                |_| panic!(),
            ),
            0
        );
        assert!(trace.borrow().is_empty());

        let mut st = 1;
        let trace = RefCell::new(Vec::<&'static str>::new());
        let r = sub_4ea920(
            1,
            1,
            0,
            0,
            &mut st,
            || {
                trace.borrow_mut().push("probe");
                0
            },
            || trace.borrow_mut().push("setup"),
            || 1,
            || trace.borrow_mut().push("rollback"),
            || trace.borrow_mut().push("pre"),
            || trace.borrow_mut().push("commit"),
            |_| trace.borrow_mut().push("finish"),
        );
        assert_eq!(r, 0);
        assert_eq!(*trace.borrow(), vec!["probe"]);

        let mut st = 1;
        let trace = RefCell::new(Vec::<&'static str>::new());
        let r = sub_4ea920(
            1,
            1,
            0,
            0,
            &mut st,
            || {
                trace.borrow_mut().push("probe");
                5
            },
            || trace.borrow_mut().push("setup"),
            || 0,
            || trace.borrow_mut().push("rollback"),
            || trace.borrow_mut().push("pre"),
            || trace.borrow_mut().push("commit"),
            |_| trace.borrow_mut().push("finish"),
        );
        assert_eq!(r, 0);
        assert_eq!(*trace.borrow(), vec!["probe", "setup", "rollback"]);

        let mut st = 1;
        let trace = RefCell::new(Vec::<&'static str>::new());
        let r = sub_4ea920(
            1,
            1,
            0,
            1,
            &mut st,
            || {
                trace.borrow_mut().push("probe");
                5
            },
            || trace.borrow_mut().push("setup"),
            || 1,
            || trace.borrow_mut().push("rollback"),
            || trace.borrow_mut().push("pre"),
            || trace.borrow_mut().push("commit"),
            |_| trace.borrow_mut().push("finish"),
        );
        assert_eq!(r, 0);
        assert_eq!(*trace.borrow(), vec!["probe", "setup", "rollback"]);

        let mut st = 1;
        let trace = RefCell::new(Vec::<&'static str>::new());
        let r = sub_4ea920(
            1,
            1,
            0,
            0,
            &mut st,
            || {
                trace.borrow_mut().push("probe");
                5
            },
            || trace.borrow_mut().push("setup"),
            || 1,
            || trace.borrow_mut().push("rollback"),
            || trace.borrow_mut().push("pre"),
            || trace.borrow_mut().push("commit"),
            |v| {
                trace
                    .borrow_mut()
                    .push(if v == 1 { "finish1" } else { "finish?" })
            },
        );
        assert_eq!(r, 1);
        assert_eq!(
            *trace.borrow(),
            vec!["probe", "setup", "pre", "commit", "finish1"]
        );
    }

    #[test]
    fn sub_4eb760_reads_in_248_byte_chunks_and_writes_300_bytes() {
        let payload: [u8; 300] = std::array::from_fn(|i| (i * 7) as u8);
        let mut dest = [0xAAu8; 301];
        let mut chunks = Vec::new();
        let mut logs = 0;
        let mut submits = 0;
        let mut tail = 0;
        let r = sub_4eb760(
            &mut dest,
            &payload,
            600,
            |n| {
                chunks.push(n);
                true
            },
            || logs += 1,
            || submits += 1,
            || tail += 1,
        );
        assert_eq!(r, 0);
        assert_eq!(chunks, vec![248, 248, 104]);
        assert_eq!((logs, submits, tail), (5, 5, 1));
        assert_eq!(dest[0], 0xAA);
        assert_eq!(&dest[1..], &payload);

        let mut dest = [0xAAu8; 301];
        let mut calls = 0;
        let r = sub_4eb760(
            &mut dest,
            &payload,
            600,
            |_| {
                calls += 1;
                calls == 1
            },
            || {},
            || {},
            || panic!(),
        );
        assert_eq!(r, -1);
        assert_eq!(calls, 2);
        assert_eq!(dest, [0xAA; 301]);

        let mut dest = [0u8; 301];
        let mut logs = 0;
        let mut submits = 0;
        let r = sub_4eb760(
            &mut dest,
            &payload,
            0,
            |_| panic!("no read when total is zero"),
            || logs += 1,
            || submits += 1,
            || {},
        );
        assert_eq!(r, 0);
        assert_eq!((logs, submits), (2, 2));
        assert_eq!(&dest[1..], &payload);
    }

    #[test]
    fn sub_4f7720_emits_the_fixed_initialization_order() {
        let a = sub_4f7720(0);
        assert_eq!(a.len(), 16);
        assert!(!a.contains(&"sub_4E7FA0"));
        assert_eq!(a[0], "sub_429F20");
        assert_eq!(a[2], "sub_51A320(0)");
        assert_eq!(a[4], "sub_46D6E0(0,0,480,640)");
        assert_eq!(a.iter().filter(|s| **s == "sub_5344E0").count(), 2);
        let p2 = a.iter().position(|s| *s == "dword_9E7FDC(2)").unwrap();
        let p1 = a.iter().position(|s| *s == "dword_9E7FDC(1)").unwrap();
        let p0 = a.iter().position(|s| *s == "dword_9E7FDC(0)").unwrap();
        assert!(p2 < p1 && p1 < p0);
        assert_eq!(*a.last().unwrap(), "sub_438750");
        let b = sub_4f7720(1);
        assert_eq!(b.len(), 17);
        let extra = b.iter().position(|s| *s == "sub_4E7FA0").unwrap();
        assert!(extra > p0);
        assert_eq!(b[extra + 1], "sub_5116E0");
        assert_eq!(b.last(), Some(&"sub_438750"));
    }

    #[test]
    fn sub_4fe800_gates_and_selects_the_slide_state() {
        fn enabled() -> DriftState {
            DriftState {
                byte_1100: 0x90,
                byte_1101: 0x90,
                byte_1102: 2,
                byte_1103: 0,
                byte_1104: 0,
                byte_1107: 2,
                byte_1135: 0,
                gate_action_exists: true,
                gate_table_7c4d84: 1,
                gate_853b58: 1,
                gate_853b64: 100,
                gate_853b5c: 160,
                field_1248: 120,
                field_1140_372: 100,
            }
        }
        let mut s = enabled();
        assert_eq!(sub_4fe800(&mut s, 0.6), 1);
        assert_eq!((s.byte_1102, s.byte_1103), (0, 1));

        let mut s = enabled();
        s.gate_853b64 = 101;
        assert_eq!(sub_4fe800(&mut s, 0.1), 0);
        assert_eq!((s.byte_1102, s.byte_1103), (2, 0));

        let mut s = enabled();
        s.byte_1102 = 0;
        assert_eq!(sub_4fe800(&mut s, 0.1), 0);
        assert_eq!(s.byte_1103, 0);

        let mut s = enabled();
        s.byte_1107 = 1;
        s.byte_1102 = 1;
        s.byte_1100 = 0xFF;
        s.byte_1103 = 0;
        assert_eq!(sub_4fe800(&mut s, 0.1), 0);
        assert_eq!((s.byte_1102, s.byte_1103), (2, 0));

        let mut s = enabled();
        s.byte_1107 = 0;
        s.byte_1102 = 0;
        s.byte_1101 = 0x90;
        s.byte_1100 = 3;
        s.byte_1103 = 0;
        s.field_1140_372 = 100;
        s.field_1248 = 120;
        assert_eq!(sub_4fe800(&mut s, 0.1), 0);
        assert_eq!((s.byte_1102, s.byte_1103), (1, 0));

        let mut s = enabled();
        s.byte_1135 = 1;
        assert_eq!(sub_4fe800(&mut s, 0.1), 0);
        assert_eq!(s.byte_1103, 0);
        let mut s = enabled();
        s.gate_table_7c4d84 = 0;
        assert_eq!(sub_4fe800(&mut s, 0.1), 0);
        let mut s = enabled();
        s.gate_853b58 = 0;
        assert_eq!(sub_4fe800(&mut s, 0.1), 0);
        let mut s = enabled();
        s.gate_action_exists = false;
        assert_eq!(sub_4fe800(&mut s, 0.1), 0);
    }
}
