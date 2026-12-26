//! Retail car livery tint (Round 319/320 numeric reconstruction).
//!
//! Decompiled chain (4.50, imagebase 0x400000):
//!   sub_508770 -> sub_4EDF60 (RGB->HSV, clamped H/S/V)
//!             -> sub_508610 (livery mask replace + C12 row rewrite)
//!             -> sub_4EF920 -> sub_4EEC50 -> sub_4EE620 (alpha band dispatch)
//!             -> sub_4EE550 (ARGB1555 colorize) -> sub_4EE210 (fixed-point HSV->RGB)
//! The result is uploaded as ARGB1555; the GPU expands that 5-bit value by
//! bit replication ((q << 3) | (q >> 2)) (Round 704; the stage-1 journal
//! shadow RGBA8 PNGs used round(q*255/31)).  Replaying this pipeline over
//! the original `car00.tga` reproduces journal runtime texture slots 209..215
//! after that replication expansion (all seven rivals; see
//! build/recon/agent_round320 report and build/recon/round704).
//!
//! `sub_508610` details (also decompiled): when the FCE template C12 row is
//! (30,190,70,127), every TGA pixel whose BGRA bytes are exactly
//! (100,150,190,255) is replaced by the livery colour derived from the racer
//! palette index (`*(*(racer+536)+108)`), and all 16 C12 dwords are replaced
//! by a second table value.  Those 7x2 values were read from
//! `pairfinal.full.bin` (dword_5ABC40/5ABC60/5ABC98/5ABC9C) and are stored in
//! `RIVAL_LIVERY_*` below (per rival, grid order Ace..Wild 1).

use super::retail_runtime_layers::RIVAL_COUNT;

/// `car_paint_color` (`racer_info+0x28`) in grid order (Ace, Bogey, Scream,
/// Bully, Gotcha, Sleepy, Wild 1) from the pairfinal memory dump.
pub const RIVAL_PAINTS: [[u8; 4]; RIVAL_COUNT] = [
    [110, 116, 118, 127], // Ace
    [159, 8, 0, 127],     // Bogey
    [178, 146, 1, 127],   // Scream
    [5, 5, 5, 127],       // Bully
    [95, 99, 104, 141],   // Gotcha
    [30, 34, 100, 127],   // Sleepy
    [215, 176, 0, 105],   // Wild 1
];

/// New C12 row written by sub_508610 for each rival (bytes = H,S,V,A).
/// Read from `pairfinal.full.bin` runtime FCE copies (live C12): Ace
/// (27,40,244,127), Bogey 0, Scream 0, Bully (39,250,250,127),
/// Gotcha (6,214,210,127), Sleepy 0, Wild 1 (6,202,88,127).
pub const RIVAL_LIVERY_C12: [[u8; 4]; RIVAL_COUNT] = [
    [27, 40, 244, 127],
    [0, 0, 0, 0],
    [0, 0, 0, 0],
    [39, 250, 250, 127],
    [6, 214, 210, 127],
    [0, 0, 0, 0],
    [6, 202, 88, 127],
];

/// Replacement dword written to (B=100,G=150,R=190,A=255) TGA pixels.
/// Stored in raw TGA dword byte order [B,G,R,A], from dword_5ABC60.
pub const RIVAL_LIVERY_MASK_BGRA: [[u8; 4]; RIVAL_COUNT] = [
    [115, 213, 255, 255], // Ace           -> R255 G213 B115
    [86, 202, 210, 255],  // Bogey         -> R210 G202 B86
    [21, 84, 125, 255],   // Scream        -> R125 G84 B21
    [115, 213, 255, 255], // Bully         -> R255 G213 B115
    [92, 91, 150, 255],   // Gotcha        -> R150 G91 B92
    [4, 122, 185, 255],   // Sleepy        -> R185 G122 B4
    [4, 122, 185, 255],   // Wild 1        -> R185 G122 B4
];

/// FCE header color tables used by the tint conversion (palette count at
/// 2080, palette HSV+A at 2084, C10 at 2148, C11 at 2212, C12 at 2276).
#[derive(Debug, Clone)]
pub struct FceTintTables {
    pub palette: Vec<[u8; 4]>,
    pub c10: Vec<[u8; 4]>,
    pub c11: Vec<[u8; 4]>,
    pub c12_template: Vec<[u8; 4]>,
}

impl FceTintTables {
    /// Parse the tables straight from the original `car.fce` bytes.
    pub fn parse(fce: &[u8]) -> Option<Self> {
        if fce.len() < 2340 {
            return None;
        }
        let n = u32::from_le_bytes(fce[2080..2084].try_into().ok()?) as usize;
        if n == 0 || n > 16 {
            return None;
        }
        let row = |off: usize| -> Vec<[u8; 4]> {
            (0..n)
                .map(|i| {
                    let p = off + 4 * i;
                    [fce[p], fce[p + 1], fce[p + 2], fce[p + 3]]
                })
                .collect()
        };
        Some(Self {
            palette: row(2084),
            c10: row(2148),
            c11: row(2212),
            c12_template: row(2276),
        })
    }

    /// sub_508610's guard: the template first C12 dword must be (30,190,70,127).
    pub fn has_livery_template(&self) -> bool {
        self.c12_template.first() == Some(&[30, 190, 70, 127])
    }
}

/// 5-bit UNORM expansion used by the GPU: `(q << 3) | (q >> 2)`.
#[inline]
pub fn expand5(q: u8) -> u8 {
    ((q & 0x1F) << 3) | ((q & 0x1F) >> 2)
}

/// sub_4EDF60 RGB->HSV (clamped S,V to 255). Returned as [H,S,V,0].
/// Mirrors the integer/rounding semantics verified against journal:
/// S = floor(delta*256/max); H = round(hue_fraction * 256 / 6).
pub fn rgb_to_hsv(rgb: [u8; 3]) -> [u8; 4] {
    let (r, g, b) = (rgb[0] as f64, rgb[1] as f64, rgb[2] as f64);
    let mx = r.max(g).max(b);
    let mn = r.min(g).min(b);
    let d = mx - mn;
    if mx == 0.0 || d == 0.0 {
        return [0, 0, mx as u8, 0];
    }
    let s = (d * 256.0 / mx) as i32;
    let mut h = if r == mx {
        ((g - b) / d).rem_euclid(6.0)
    } else if g == mx {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    h = h.rem_euclid(6.0);
    let hv = h * 256.0 / 6.0;
    let hh = (hv.round() as i32) & 255;
    [
        hh as u8,
        s.clamp(0, 255) as u8,
        mx.clamp(0.0, 255.0) as u8,
        0,
    ]
}

/// sub_4EE210 fixed-point HSV->RGB, including the `adc` round-to-nearest
/// of the 16.16 multiply (the exact bit that Round319 was missing).
pub fn hsv_to_rgb(h: u8, s: u8, v: u8) -> [u8; 3] {
    let h = h as i32;
    let s = s as u32;
    let v = v as u32;
    let sector = (6 * h) >> 8;
    let frac = (h * 6 - (sector << 8)) as u32; // 0..255
    let frac16 = frac * 256; // var_1C (16.16 fixed)
    let p = (v * (256 - s)) >> 8;
    // asm 4EE210: product = var_1C * S (64-bit); term = (product>>16) + carry
    // where carry = CF from `shr eax,16` = bit15 of the low dword.
    let term = |a: u32, b: u32| -> u32 {
        let prod = (a as u64) * (b as u64);
        ((prod >> 16) as u32) + (((prod >> 15) & 1) as u32)
    };
    let q = (v * (256 - term(frac16, s))) >> 8;
    let t = (v * (256 - term(65536 - frac16, s))) >> 8;
    let (r, g, b) = match sector {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    [r.min(255) as u8, g.min(255) as u8, b.min(255) as u8]
}

/// Round666: HUD opponent-list name colour, matching `sub_4DC260` +
/// `sub_4CEF70`.  `paint_hsv` is the racer's paint colour (`Racer+0xA20`,
/// the same bytes as the driver record's paint colour): the palette entry is
/// `sub_4EE210(sub_4EDF60(rgb))` after `V *= 4` clamped to [24,255], then
/// `sub_4CEF70` raises any value below 80 to 80.  Verified against the
/// tick451 v4 draw487 row colours (8/8 exact).
pub fn hud_opponent_list_color(paint_hsv: [u8; 3]) -> u32 {
    let c = hud_opponent_raw_palette_color(paint_hsv);
    let rgb = [(c >> 16) as u8, (c >> 8) as u8, c as u8];
    let hsv = rgb_to_hsv(rgb);
    if hsv[2] < 80 {
        let rgb = hsv_to_rgb(hsv[0], hsv[1], 80);
        return 0xFF00_0000 | ((rgb[0] as u32) << 16) | ((rgb[1] as u32) << 8) | rgb[2] as u32;
    }
    c
}

/// Round666: the raw `dword_81A590[grid_slot]` entry built by `sub_4DC260`
/// (paint RGB -> HSV, V*=4 clamp [24,255], HSV->RGB via `sub_4EE210`) WITHOUT
/// the `sub_4CEF70` V>=80 display lift.  The HUD opponent name rows use the
/// lifted colour; the minimap marker quads (`sub_4DBB70`, rows158..165) use
/// this raw palette entry (tick451 slot4 = ff181818 in the v4 draw478).
pub fn hud_opponent_raw_palette_color(paint_hsv: [u8; 3]) -> u32 {
    let v = ((paint_hsv[2] as u32) * 4).clamp(24, 255) as u8;
    let rgb = hsv_to_rgb(paint_hsv[0], paint_hsv[1], v);
    0xFF00_0000 | ((rgb[0] as u32) << 16) | ((rgb[1] as u32) << 8) | rgb[2] as u32
}

/// sub_4EF310 palette index choice: nearest palette HSV->RGB to paint RGB.
/// For the seven rivals this selects the exact matching table entry.
pub fn choose_palette_index(palette: &[[u8; 4]], paint_hsv: [u8; 4]) -> usize {
    let pr = hsv_to_rgb(paint_hsv[0], paint_hsv[1], paint_hsv[2]);
    let mut best = (u32::MAX, 0usize);
    for (i, e) in palette.iter().enumerate() {
        let c = hsv_to_rgb(e[0], e[1], e[2]);
        let d: u32 = (0..3)
            .map(|k| {
                let x = c[k] as i32 - pr[k] as i32;
                (x * x) as u32
            })
            .sum();
        if d < best.0 {
            best = (d, i);
        }
    }
    best.1
}

#[allow(clippy::too_many_arguments)]
fn tint_livery_core(
    tga: &[u8],
    width: u32,
    height: u32,
    tables: &FceTintTables,
    ph: [u8; 4],
    idx: usize,
    c12_row: [u8; 4],
    mask: [u8; 4],
) -> Vec<u8> {
    let width = width as usize;
    let height = height as usize;
    let n = width * height;
    if tga.len() < n * 4 {
        return tga.to_vec();
    }
    let c10 = tables.c10.get(idx).copied().unwrap_or([0; 4]);
    let c11 = tables.c11.get(idx).copied().unwrap_or([0; 4]);
    let guard = tables.has_livery_template();
    let c12 = if guard {
        c12_row
    } else {
        tables.c12_template.get(idx).copied().unwrap_or([0; 4])
    };
    let mut out = Vec::with_capacity(n * 4);
    for px in tga.chunks_exact(4).take(n) {
        let (mut r, mut g, mut b, mut a) = (px[0], px[1], px[2], px[3]);
        // sub_508610 livery mask: raw TGA bytes B100,G150,R190,A255.
        if guard && r == 190 && g == 150 && b == 100 && a == 255 {
            b = mask[0];
            g = mask[1];
            r = mask[2];
            a = mask[3];
        }
        if a == 0 {
            out.extend_from_slice(&[0, 0, 0, 0]);
            continue;
        }
        if a == 255 {
            out.push(expand5(r >> 3));
            out.push(expand5(g >> 3));
            out.push(expand5(b >> 3));
            out.push(255);
            continue;
        }
        let arg: [u8; 4] = if a < 0x40 {
            c12
        } else if a < 0x80 {
            c11
        } else if a < 0xC4 {
            c10
        } else {
            ph
        };
        let mut bright = ((b >> 3) * 8) as f64;
        if arg[3] != 255 {
            bright /= (255 - arg[3]) as f64;
        }
        let vv = ((arg[2] as f64) * bright) as u32;
        let vv = vv.min(255) as u8;
        let rgb = hsv_to_rgb(arg[0], arg[1], vv);
        out.push(expand5(rgb[0] >> 3));
        out.push(expand5(rgb[1] >> 3));
        out.push(expand5(rgb[2] >> 3));
        out.push(255);
    }
    out
}

/// `dword_5ABC40[16]` C12 row, `dword_5ABC60[16]` livery replacement and the
/// `dword_5ABC98` / `dword_5ABC9C` palette-index selectors read from the
/// original `nfs4.exe` .data at VA 0x5ABC40/0x5ABC60/0x5ABC98/0x5ABC9C.
/// The per-rival constants below are this lookup evaluated at the pairfinal
/// queue's palette indices; the captured-state path (Round 696) uses the
/// lookup directly so a run whose grid/queue order or paint differs still gets
/// the palette entry of its own captured paint (racer+0xA20..0xA28).
const LIVERY_C12_TABLE: [u32; 16] = [
    0x0, 0x7fd2d606, 0x7f58ca06, 0x7ffafa27, 0x7ff4281b, 0x7ff4b24a, 0x7fff7f7f, 0x0, 0xffffd573,
    0xff7d5415, 0xfffff9a0, 0xffb97a04, 0xffd2ca56, 0xff965b5c, 0xfffffdfd, 0xff80fffc,
];
const LIVERY_MASK_TABLE: [u32; 16] = [
    0xffffd573, 0xff7d5415, 0xfffff9a0, 0xffb97a04, 0xffd2ca56, 0xff965b5c, 0xfffffdfd, 0xff80fffc,
    0x5912b7, 0x0, 0x2, 0x2, 0x2, 0xffffff, 0x4, 0x0,
];
const LIVERY_C12_SELECT: [u8; 16] = [4, 0, 1, 3, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 7];
const LIVERY_MASK_SELECT: [u8; 16] = [0, 1, 5, 0, 3, 4, 3, 0, 0, 0, 0, 0, 0, 0, 0, 6];

/// Driver table at VA 0x5ABC80 (16 rows x 8 dwords in the original nfs4.exe
/// .data; row layout: +0x00 name pointer, +0x04 extra-driver flag, +0x08
/// class, +0x18 C12 selector, +0x1C mask selector).
///
/// `sub_4C3B10` picks a driver id from the `sub_409F60` pools and writes it to
/// `RacerInfo+0x6C`; `sub_40A4C0(RacerInfo)` returns `row[id].name`, which is
/// where the inline name at RacerInfo+0 comes from.  `sub_508610` then uses
/// that same id for `sub_40A500` (C12 row + mask).  The name and the C12/mask
/// selection therefore travel together: the row id is a property of the
/// driver name, not of the paint colour.
///
/// Names are row 0..15 of the retail table.  Verified against pairfinal and
/// the Round 697 tick451 snapshot RacerInfo records (`+0x6C` = row id).
pub const DRIVER_TABLE_NAMES: [&str; 16] = [
    "Ace", "Scream", "Gotcha", "Bully", "Sleepy", "Bogey", "Wild 1", "Shield", "Smooth", "Trigger",
    "Blue", "Moose", "Blender", "Fancy", "Sterno", "DedBeat",
];

/// Row id of `name` in the original driver table (the value stored in
/// `RacerInfo+0x6C` and read by `sub_508610`'s C12/mask lookup).
pub fn driver_index_for_name(name: &str) -> Option<usize> {
    let name = name.trim();
    DRIVER_TABLE_NAMES.iter().position(|n| *n == name)
}

/// Round 696/697: tint a rival livery page from the captured racer paint HSV
/// (`Racer+0xA20/+0xA24/+0xA28`, the same triple sub_4EDF60 writes from the
/// RacerInfo `car_paint_color` dword).
///
/// Two different lookups happen in retail and must not be conflated:
/// * `sub_4EF920` calls `sub_4EF310` (nearest paint-HSV palette entry) and
///   uses that index for the C10/C11 rows (and the paint-dword alpha comes
///   from the same palette entry, verified for pairfinal 7/7).
/// * `sub_508610` calls `sub_40A500` with `RacerInfo+0x6C` and overwrites all
///   16 C12 entries plus the livery mask dword with the rows selected by that
///   driver id (`dword_5ABC98[8*id]` / `dword_5ABC9C[8*id]`).
///
/// `driver_index` is the second one (`None` keeps the Round 696 behaviour of
/// using the nearest-palette index for the C12/mask tables too).
pub fn tint_rival_texture_hsv(
    tga: &[u8],
    width: u32,
    height: u32,
    tables: &FceTintTables,
    paint_hsv: [u8; 3],
    driver_index: Option<usize>,
) -> Vec<u8> {
    let n = width as usize * height as usize;
    if tga.len() < n * 4 {
        return tga.to_vec();
    }
    let ph = [paint_hsv[0], paint_hsv[1], paint_hsv[2], 0];
    // sub_4EF920: v15 = sub_4EF310(tables, paint) -> C10/C11 rows (and the
    // paint alpha taken from the palette entry) are index by the NEAREST
    // palette entry.
    let idx = choose_palette_index(&tables.palette, ph);
    // sub_508610: the C12 row and the livery mask dword are selected by
    // RacerInfo+0x6C = the driver table row (driver id), not by sub_4EF310.
    let driver_idx = driver_index.filter(|&i| i < 16).unwrap_or(idx);
    let alpha = tables.palette.get(idx).map(|e| e[3]).unwrap_or(255);
    let c12 = LIVERY_C12_TABLE[LIVERY_C12_SELECT[driver_idx] as usize].to_le_bytes();
    let mask = LIVERY_MASK_TABLE[LIVERY_MASK_SELECT[driver_idx] as usize].to_le_bytes();
    tint_livery_core(
        tga,
        width,
        height,
        tables,
        [ph[0], ph[1], ph[2], alpha],
        idx,
        c12,
        mask,
    )
}

/// Convert one original TGA RGBA8 page into the journal-equivalent runtime
/// RGBA8 texture (ARGB1555-rounded values + 0/255 alpha) for rival `rival`.
pub fn tint_rival_texture(
    tga: &[u8],
    width: u32,
    height: u32,
    tables: &FceTintTables,
    rival: usize,
) -> Vec<u8> {
    let width = width as usize;
    let height = height as usize;
    let n = width * height;
    if tga.len() < n * 4 || rival >= RIVAL_COUNT {
        return tga.to_vec();
    }
    let paint = RIVAL_PAINTS[rival];
    let ph = rgb_to_hsv([paint[0], paint[1], paint[2]]);
    let idx = choose_palette_index(&tables.palette, ph);
    tint_livery_core(
        tga,
        width as u32,
        height as u32,
        tables,
        [ph[0], ph[1], ph[2], paint[3]],
        idx,
        RIVAL_LIVERY_C12[rival],
        RIVAL_LIVERY_MASK_BGRA[rival],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_point_hsv_rounding_matches_disassembly_cases() {
        // The two boundary cases that failed with floor-based multiply.
        // H=35,S=254,V=233: var_1C=210*256; term(frac*S)=round(210*254/256)=208? -> use 208.
        // Round-to-nearest is exactly what the adc carry in 4EE210 does.
        let rgb = hsv_to_rgb(35, 254, 233);
        assert_eq!(rgb, [233, 191, 1]);
        // H=35,S=255,V=255 -> G 209 (the 5-bit expansion is 206)
        assert_eq!(hsv_to_rgb(35, 255, 255), [255, 209, 0]);
    }

    #[test]
    fn paint_hsv_constants_match_python_reference() {
        let exp = [
            ([110u8, 116, 118], [139u8, 17, 118]),
            ([159, 8, 0], [2, 255, 159]),
            ([178, 146, 1], [35, 254, 178]),
            ([5, 5, 5], [0, 0, 5]),
            ([95, 99, 104], [152, 22, 104]),
            ([30, 34, 100], [168, 179, 100]),
            ([215, 176, 0], [35, 255, 215]),
        ];
        for p in 0..RIVAL_COUNT {
            // grid order differs from the table order above; look up by paint
            let paint = RIVAL_PAINTS[p];
            let h = rgb_to_hsv([paint[0], paint[1], paint[2]]);
            let want = exp
                .iter()
                .find(|e| e.0 == [paint[0], paint[1], paint[2]])
                .unwrap();
            assert_eq!([h[0], h[1], h[2]], want.1, "rival {p} paint {paint:?}");
        }
    }

    #[test]
    fn expand5_uses_gpu_bit_replication() {
        assert_eq!(expand5(0), 0);
        assert_eq!(expand5(1), 8);
        assert_eq!(expand5(3), 24);
        assert_eq!(expand5(7), 57);
        assert_eq!(expand5(15), 123);
        assert_eq!(expand5(23), 189);
        assert_eq!(expand5(31), 255);
    }
    fn decode_png(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
        let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder.read_info().ok()?;
        let mut buf = vec![0u8; reader.output_buffer_size()?];
        let info = reader.next_frame(&mut buf).ok()?;
        buf.truncate(info.buffer_size());
        Some((info.width, info.height, buf))
    }

    /// Numerical end-to-end check against the journal runtime texture slots
    /// (no images are used for tuning; this is the acceptance assertion).
    /// Silently returns when the external E:/NFS4 or local recon artifacts are
    /// not present (CI machines without the game data).
    #[test]
    fn journal_runtime_slots_round320_if_assets_present() {
        use crate::retail_runtime_layers::RIVAL_CARS;
        use std::path::Path;
        let game_root = Path::new("E:/NFS4");
        if !game_root.exists() {
            return;
        }
        let game = nfs4_vfs::GameData::new(game_root);
        let journal_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../build/recon/extracted/pairfinal_phase1/journal/textures");
        for i in 0..RIVAL_COUNT {
            let slot = 209 + i as u32;
            let jpath = journal_dir.join(format!("slot_{slot:04}_256x256.png"));
            let Ok(jbytes) = std::fs::read(&jpath) else {
                return;
            };
            let Some((jw, jh, mut jr)) = decode_png(&jbytes) else {
                panic!("bad journal png");
            };
            // Round 704: the journal shadow PNGs are round-decoded from UNORM
            // (round(q*255/31)); the GPU expands the uploaded 5-bit texel by
            // bit replication.  Undo the snapshot rounding on the expected
            // side exactly as the upload path does (journal_snapshot_replication_fix).
            crate::journal_snapshot_replication_fix(&mut jr);
            let viv = game
                .open_viv(&format!("DATA/CARS/{}/CAR.VIV", RIVAL_CARS[i]))
                .unwrap();
            let fce = viv.read_member("car.fce").unwrap();
            let tables = FceTintTables::parse(&fce).unwrap();
            let tga = viv.read_member("car00.tga").unwrap();
            let img = nfs4_assets::tga::parse(&tga).unwrap();
            assert_eq!((img.width, img.height), (jw, jh));
            let out = tint_rival_texture(&img.rgba, img.width, img.height, &tables, i);
            assert_eq!(out.len(), jr.len());
            let mut bad = 0usize;
            let mut maxd = 0i32;
            for (a, b) in out.chunks_exact(4).zip(jr.chunks_exact(4)) {
                if a != b {
                    bad += 1;
                    for k in 0..4 {
                        maxd = maxd.max((a[k] as i32 - b[k] as i32).abs());
                    }
                }
            }
            eprintln!(
                "slot {slot} rival {i}: {bad} / {} pixels differ (max ch diff {maxd})",
                jw * jh
            );
            assert_eq!(bad, 0, "slot {slot} rival {i} is not pixel-exact");
        }
    }

    /// Round 696: the nfs4.exe .data tables at 0x5ABC40/60/98/9C must reproduce
    /// the per-rival constants that the pairfinal queue used, and the R505
    /// tick451 paint HSV values must select the same palette entries that the
    /// RacerInfo palette index stored (FF50 idx3, LDIA idx0/idx1, ...).
    #[test]
    fn livery_tables_are_indexed_by_palette_entry_and_match_pairfinal() {
        // pairfinal rival order (Ace..Wild1) palette indices from RacerInfo+0x6C.
        let pairfinal_idx = [0usize, 5, 1, 3, 2, 4, 6];
        for (r, idx) in pairfinal_idx.iter().enumerate() {
            let c12 = LIVERY_C12_TABLE[LIVERY_C12_SELECT[*idx] as usize].to_le_bytes();
            let mask = LIVERY_MASK_TABLE[LIVERY_MASK_SELECT[*idx] as usize].to_le_bytes();
            assert_eq!(c12, RIVAL_LIVERY_C12[r], "rival {r} c12");
            assert_eq!(mask, RIVAL_LIVERY_MASK_BGRA[r], "rival {r} mask");
        }
        // R505 tick451: Scream = FF50 palette idx3 (H35 S255 V215, alpha 105).
        let c12 = LIVERY_C12_TABLE[LIVERY_C12_SELECT[3] as usize].to_le_bytes();
        let mask = LIVERY_MASK_TABLE[LIVERY_MASK_SELECT[3] as usize].to_le_bytes();
        assert_eq!(c12, [39, 250, 250, 127]);
        assert_eq!(mask, [115, 213, 255, 255]);
        assert_eq!(hsv_to_rgb(35, 255, 215), [215, 176, 0]);
    }

    /// VA -> bytes of the original exe (PE section mapping) for the
    /// driver-table assertions; `None` for unmapped addresses.
    fn retail_exe_va(exe: &[u8], va: usize, len: usize) -> Option<Vec<u8>> {
        let u32_at = |off: usize| -> Option<usize> {
            Some(u32::from_le_bytes(exe.get(off..off + 4)?.try_into().ok()?) as usize)
        };
        let pe = u32_at(0x3c)?;
        let n = u16::from_le_bytes(exe.get(pe + 6..pe + 8)?.try_into().ok()?) as usize;
        let opt = u16::from_le_bytes(exe.get(pe + 20..pe + 22)?.try_into().ok()?) as usize;
        let image_base = u32_at(pe + 24 + 28)?;
        let rva = va.checked_sub(image_base)?;
        let sec = pe + 24 + opt;
        for i in 0..n {
            let s = sec + i * 40;
            let vsize = u32_at(s + 8)?;
            let vaddr = u32_at(s + 12)?;
            let raw_size = u32_at(s + 16)?;
            let raw_ptr = u32_at(s + 20)?;
            let span = vsize.max(raw_size);
            if rva >= vaddr && rva + len <= vaddr + span {
                let off = raw_ptr + (rva - vaddr);
                return exe.get(off..off + len).map(|b| b.to_vec());
            }
        }
        None
    }

    /// Round 697: RacerInfo+0x6C is the driver-table row id chosen by
    /// sub_4C3B10 (`v56[i]` from sub_409F60's ids); sub_40A4C0 reads the
    /// inline name from `off_5ABC80[8*id]`.  pairfinal (tick559) and the
    /// Round 697 fresh tick451 snapshot have different rosters and paints,
    /// yet the per-name id is identical — so it belongs to the name.
    #[test]
    fn driver_index_for_name_matches_racerinfo_0x6c_in_two_runs() {
        let pairfinal = [
            ("Ace", 0usize),
            ("Bogey", 5),
            ("Scream", 1),
            ("Bully", 3),
            ("Gotcha", 2),
            ("Sleepy", 4),
            ("Wild 1", 6),
        ];
        // round697/snap_tick451.json: racer slot 0..7 = River, Wild 1, Ace,
        // Bully, Bogey, Gotcha, Scream, Sleepy (different order + paints).
        // (River is the player; its record also holds 0 at +0x6C but the name
        // is not one of the 16 rival-pool table rows.)
        let fresh697 = [
            ("Wild 1", 6usize),
            ("Ace", 0),
            ("Bully", 3),
            ("Bogey", 5),
            ("Gotcha", 2),
            ("Scream", 1),
            ("Sleepy", 4),
        ];
        for (name, id) in pairfinal.into_iter().chain(fresh697) {
            assert_eq!(driver_index_for_name(name), Some(id), "{name}");
        }
        assert_eq!(driver_index_for_name("River"), None);
        assert_eq!(driver_index_for_name("nobody"), None);
    }

    /// Round 697: the exe's driver table (0x5ABC80 + 32*id) carries the names
    /// in DRIVER_TABLE_NAMES order and the +0x18/+0x1C selector columns equal
    /// LIVERY_C12_SELECT / LIVERY_MASK_SELECT — the same tables sub_40A500 uses.
    #[test]
    fn driver_table_names_and_selectors_match_retail_exe() {
        let Ok(exe) = std::fs::read("E:/NFS4/nfs4.exe") else {
            return;
        };
        for (id, want) in DRIVER_TABLE_NAMES.iter().enumerate() {
            let row = retail_exe_va(&exe, 0x5abc80 + 32 * id, 32).expect("driver row");
            let name_va = u32::from_le_bytes(row[0..4].try_into().unwrap()) as usize;
            let name = retail_exe_va(&exe, name_va, 24).expect("driver name");
            let end = name.iter().position(|&b| b == 0).unwrap_or(name.len());
            assert_eq!(
                std::str::from_utf8(&name[..end]).unwrap(),
                *want,
                "driver {id}"
            );
            let c12 = u32::from_le_bytes(row[0x18..0x1c].try_into().unwrap()) as u8;
            let mask = u32::from_le_bytes(row[0x1c..0x20].try_into().unwrap()) as u8;
            assert_eq!(c12, LIVERY_C12_SELECT[id], "driver {id} c12 selector");
            assert_eq!(mask, LIVERY_MASK_SELECT[id], "driver {id} mask selector");
        }
    }
}
