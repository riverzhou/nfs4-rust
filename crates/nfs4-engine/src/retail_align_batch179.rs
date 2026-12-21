//! Alignment batch 179: retail 4.50 code in `0x00401000..0x00480000`.
//!
//! Every item restates one `re/decompiled/all/*.c` body as safe Rust.  The
//! tests pin constants read from `build/rdc/pairfinal.full.bin` (module base
//! `0x400000`), or the exact integer and IEEE-754 results written in the
//! decompilation.  Functions that still depend on an unported external
//! subroutine are marked partial in `build/recon/ledger_snippets/p2-r20.md`.
#![allow(dead_code)]

/// `sub_40E0A0`: `flt_5CCB30 = 0x3CEEDAC0` (`0.0291570425`) scales the
/// three-element speed term together with `flt_5915F8 = 0xC1400000` (`-12.0`)
/// and `flt_5915FC = 0x47800000` (`65536.0`).  `dword_5CCA40 = 0x3D000000`
/// (`0.03125`) is the position/velocity integration scale.
pub const R179_KINEMATICS_SPEED_SCALE_BITS: u32 = 0x3cee_dac0;
pub const R179_KINEMATICS_CONVERSION_BITS: u32 = 0xc140_0000;
pub const R179_KINEMATICS_FIXED_BITS: u32 = 0x4780_0000;
pub const R179_KINEMATICS_POSITION_SCALE_BITS: u32 = 0x3d00_0000;
/// `sub_45C790`: `dbl_59390D` read from pairfinal is `0x3FD0000000000000`
/// (`0.25`).
pub const R179_CONTACT_SEPARATION_SCALE_BITS: u64 = 0x3fd0_0000_0000_0000;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RetailKinematics {
    /// Three accumulated local-space values (`a1+720..728`).
    pub local_accum: [f32; 3],
    /// Body-frame displacement (`a1+732..740`).
    pub body_delta: [f32; 3],
    /// Integrated position (`a1+20..28`).
    pub position: [f32; 3],
    /// Integrated velocity-like accumulator (`a1+88..96`).
    pub velocity: [f32; 3],
    /// Nine row-major basis floats (`a1+52..84`).
    pub basis: [f32; 9],
    /// Airflow vector (`a1+1064..1072`).
    pub airflow: [f32; 3],
    /// Three column vectors at `a1+164/168/172`, `176/180/184`,
    /// `188/192/196`; `aero_frame[column][component]`.
    pub aero_frame: [[f32; 3]; 3],
    /// `byte_505 & 2`: skip the speed-scale output when set.
    pub no_engine_brake: bool,
    /// Clamped speed-scale output (`a1+1124`).
    pub velocity_scale_out: i32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RetailKinematicsTuning {
    /// `flt_5CCB3C`, `dword_5CCB40`, `flt_5CCB44` (all zero in pairfinal).
    pub aero: [f32; 3],
    /// `dword_5CCA40 = 0.03125`.
    pub position_scale: f32,
    /// `dword_5CCB38` (zero in pairfinal).
    pub skin_factor: f32,
    /// `dword_5CCA44 = 1` in pairfinal.
    pub skin_repeat: u32,
    /// `[flt_5CCB30, flt_5915F8, flt_5915FC]`.
    pub speed_scale: [f32; 3],
}

pub const R179_PAIRFINAL_KINEMATICS_TUNING: RetailKinematicsTuning = RetailKinematicsTuning {
    aero: [0.0, 0.0, 0.0],
    position_scale: 0.03125,
    skin_factor: 0.0,
    skin_repeat: 1,
    speed_scale: [
        f32::from_bits(0x3cee_dac0),
        f32::from_bits(0xc140_0000),
        f32::from_bits(0x4780_0000),
    ],
};

/// `sub_40E0A0`: rotate airflow and body delta through the 3x3 basis, add the
/// three-column aero term, integrate with the `0.03125` scale, optionally
/// apply the skin factor, then write the clamped signed speed scale.
pub fn sub_40e0a0_update_kinematics(k: &mut RetailKinematics, t: &RetailKinematicsTuning) -> i32 {
    let basis = k.basis;
    let a = k.airflow;
    let local = [
        a[0] * basis[0] + a[1] * basis[3] + a[2] * basis[6],
        a[0] * basis[1] + a[1] * basis[4] + a[2] * basis[7],
        a[0] * basis[2] + a[1] * basis[5] + a[2] * basis[8],
    ];
    k.local_accum = local;
    for axis in 0..3 {
        let wind = t.aero[0] * k.aero_frame[0][axis]
            + t.aero[1] * k.aero_frame[1][axis]
            + t.aero[2] * k.aero_frame[2][axis];
        k.local_accum[axis] += wind;
    }

    let d = k.body_delta;
    k.body_delta = [
        d[0] * basis[0] + d[1] * basis[3] + d[2] * basis[6],
        d[0] * basis[1] + d[1] * basis[4] + d[2] * basis[7],
        d[0] * basis[2] + d[1] * basis[5] + d[2] * basis[8],
    ];

    let scale = t.position_scale;
    for i in 0..3 {
        k.position[i] += k.local_accum[i] * scale;
    }
    for i in 0..3 {
        k.velocity[i] += k.body_delta[i] * scale;
    }

    if (t.skin_factor.to_bits() & 0x7fff_ffff) != 0 {
        for _ in 0..t.skin_repeat {
            for value in &mut k.position {
                *value *= t.skin_factor;
            }
        }
    }

    if !k.no_engine_brake {
        let mixed = t.speed_scale[0] * t.speed_scale[1] * t.speed_scale[2];
        let scaled = (255i32.wrapping_mul(mixed as i32)) >> 16;
        k.velocity_scale_out = scaled.clamp(-127, 127);
    }
    k.velocity_scale_out
}

/// `sub_45C790`: separate two contact bodies.  The mass fractions are
/// `(other.mass / (a.mass + b.mass)) * 0.25`; the contact flags at body+5
/// decide which body (or both) receives the symmetric push.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RetailContactBody {
    pub contact: bool,
    pub mass: f32,
    pub position: [f32; 3],
}

pub fn sub_45c790_separate(
    a: &mut RetailContactBody,
    b: &mut RetailContactBody,
    direction: [f32; 3],
) -> bool {
    let both = a.contact && b.contact;
    let move_b_only = if both { false } else { a.contact };
    let move_a_only = if both { false } else { b.contact };
    let total = a.mass + b.mass;
    let b_fraction = ((b.mass / total) as f64 * 0.25) as f32;
    let a_fraction = ((a.mass / total) as f64 * 0.25) as f32;
    let neg = -(b_fraction as f64);
    let pos = a_fraction as f64;
    let d = direction;
    let before = [
        (d[0] as f64 * neg) as f32,
        (d[1] as f64 * neg) as f32,
        (d[2] as f64 * neg) as f32,
    ];
    let after = [
        (d[0] as f64 * pos) as f32,
        (d[1] as f64 * pos) as f32,
        (d[2] as f64 * pos) as f32,
    ];

    if move_b_only {
        for i in 0..3 {
            b.position[i] = b.position[i] - before[i] + after[i];
        }
        return true;
    }
    if !move_a_only {
        for i in 0..3 {
            a.position[i] += before[i];
            b.position[i] += after[i];
        }
        return true;
    }
    for i in 0..3 {
        a.position[i] += before[i];
        a.position[i] -= after[i];
    }
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetailHitRect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl RetailHitRect {
    /// Strict interior test used by all four rectangle branches.
    fn contains_open(&self, x: i32, y: i32) -> bool {
        self.x < x && x < self.x + self.w && self.y < y && y < self.y + self.h
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetailHitBox {
    pub origin: (i32, i32),
    /// `+156/+154/+158/+160`.
    pub rect1: RetailHitRect,
    /// `+164/+162/+166/+168`; skipped when `flags & 0x20`.
    pub rect2: RetailHitRect,
    /// `+132/+130/+134/+136`, the tapered interior region.
    pub ellipse: RetailHitRect,
    /// `+140/+138/+142/+144`.
    pub rect4: RetailHitRect,
    /// `byte_11`; bit 5 is `0x20`.
    pub flags: u8,
}

/// `sub_47B5B0`: five-way hit test.  `active` stands for the
/// `sub_4EC990(a1) == 0` guard; a false guard returns 5.
pub fn sub_47b5b0_hit_test(hit: &RetailHitBox, x: i32, y: i32, active: bool) -> i32 {
    if !active {
        return 5;
    }
    let dx = x - hit.origin.0;
    let dy = y - hit.origin.1;
    if hit.rect1.contains_open(dx, dy) {
        return 1;
    }
    if hit.flags & 0x20 == 0 && hit.rect2.contains_open(dx, dy) {
        return 2;
    }
    let r = hit.ellipse;
    if r.contains_open(dx, dy) {
        let half = r.w / 2;
        let rel_y = dy - r.y;
        let capped = if rel_y >= 0 {
            if rel_y <= r.h {
                rel_y
            } else {
                r.h
            }
        } else {
            0
        };
        let shade = 255 - 255 * capped / r.h;
        let left = r.x + half - half * shade / 255;
        let right = r.x + half * shade / 255 + half;
        if dx >= left && dx <= right {
            return 3;
        }
    }
    if hit.rect4.contains_open(dx, dy) {
        return 4;
    }
    0
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetailUvTable {
    /// Frames at handle+816, each four bytes; `len()` is the retail count
    /// `u32@handle+812 + 1` (`sub_473090`).
    pub frames: Vec<[u8; 4]>,
    /// The one-past word at `handle+816+4*count`.  The retail guard is
    /// `index > count` (not `>=`), so `index == count` reads this word.
    pub one_past: [u8; 4],
    /// Last-frame variants at handle+880, two four-byte rows.
    pub last: [[u8; 4]; 2],
}

/// `sub_473250`: read a four-byte UV/color entry.  The final table index has
/// two special variants at +880; every earlier index reads +816.  The bound
/// check in the decompiled body is `if (a2 > v12) return -1`, so `index ==
/// count` is *accepted* and reads the one-past word at `+816+4*count`
/// (verified in pairfinal: non-zero for cached objects 2 and 3).  Only
/// `index == count+1` and beyond are rejected.  A negative index is rejected
/// defensively (retail does not test it and would read before +816).
pub fn sub_473250_uv(table: &RetailUvTable, index: i32, variant: u32) -> Option<[u8; 4]> {
    let count = table.frames.len() as i32;
    if index > count || index < 0 {
        return None;
    }
    if count - 1 == index {
        if variant >= 2 {
            return None;
        }
        return Some(table.last[variant as usize]);
    }
    if index == count {
        return Some(table.one_past);
    }
    table.frames.get(index as usize).copied()
}

/// `sub_441670`: derive a vehicle kind selector from the pointed-to dword and
/// the three active flags.  Returns `(new_state, changed)`; `changed` is the
/// `dword_660F70 = 1` marker.
pub fn sub_441670_update_kind(
    record_kind: u32,
    old_state: u32,
    flag_a: bool,
    flag_b: bool,
    flag_c: bool,
) -> (u32, bool) {
    let classify = |override_zero_for_ten: bool| -> u32 {
        let mut state = 0;
        if flag_a && !flag_b && !flag_c {
            state = 1;
        }
        if !flag_a && !flag_b && flag_c {
            state = 2;
        }
        if !flag_a && flag_b && !flag_c {
            state = 3;
        }
        if override_zero_for_ten && record_kind == 10 {
            state = u32::from(flag_a && !flag_b && !flag_c);
        }
        state
    };
    let new_state = match record_kind {
        0 => 0,
        1..=6 | 22 | 26 | 29 => classify(false),
        10 => classify(true),
        19 => old_state,
        _ => 0,
    };
    (new_state, new_state != old_state)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetailCostNode {
    pub total: i32,
    pub kind: u32,
}

/// `sub_40AC30`: append `5 * (byte - 64)` to a running cost per string byte;
/// even string offsets write kind 2, odd offsets write kind 1.  The original
/// walks the existing chain first and bails out when a node with kind 1 or 2
/// is present (`existing_terminal == true`).
pub fn sub_40ac30_append_cost_chain(
    existing_terminal: bool,
    start_cost: i32,
    text: &str,
) -> Option<Vec<RetailCostNode>> {
    if existing_terminal {
        return None;
    }
    let mut total = start_cost;
    let mut out = Vec::new();
    for (i, byte) in text.bytes().enumerate() {
        let kind = if i % 2 == 1 { 1 } else { 2 };
        total = total.wrapping_add(5 * (i32::from(byte) - 64));
        out.push(RetailCostNode { total, kind });
    }
    Some(out)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RetailActorInit {
    pub id: u32,
    pub flags_at_8: u8,
    pub field_88: u32,
}

/// `sub_465D30`: store the actor id in `dword_6824B8`, set actor+88 to 1 and
/// clear the scratch buffer.
pub fn sub_465d30_attach(
    global_actor: &mut u32,
    actor: &mut RetailActorInit,
    scratch: &mut [u8],
) -> usize {
    *global_actor = actor.id;
    actor.field_88 = 1;
    scratch.fill(0);
    scratch.len()
}

/// `sub_463C80`: store the actor id in `dword_682108`, set bit 3 of actor+8,
/// set actor+88 to 1 and clear the scratch buffer.
pub fn sub_463c80_attach(
    global_actor: &mut u32,
    actor: &mut RetailActorInit,
    scratch: &mut [u8],
) -> usize {
    *global_actor = actor.id;
    actor.flags_at_8 |= 8;
    actor.field_88 = 1;
    scratch.fill(0);
    scratch.len()
}

/// `sub_427DD0`: scan the first 39 bytes, turn every value 2 into 0, and
/// return the index of the last visited byte (38 when the range is full).
pub fn sub_427dd0_clear_marked(entries: &mut [u8]) -> usize {
    let mut result = 0;
    for (index, value) in entries.iter_mut().take(39).enumerate() {
        if *value == 2 {
            *value = 0;
        }
        result = index;
    }
    result
}

/// `sub_472110`: insertion position in a name-sorted singly linked list.
/// `strcmp(new_name, existing) < 0` is the Rust `&str` byte ordering for ASCII
/// names.  The original links the new node before the first larger name.
pub fn sub_472110_insert_position(existing: &[&str], name: &str) -> usize {
    existing
        .iter()
        .position(|other| name.cmp(other) == std::cmp::Ordering::Less)
        .unwrap_or(existing.len())
}

/// Owned helper around `sub_472110`; returns the inserted index.
pub fn sub_472110_insert_sorted(existing: &mut Vec<String>, name: &str) -> usize {
    let view: Vec<&str> = existing.iter().map(String::as_str).collect();
    let index = sub_472110_insert_position(&view, name);
    existing.insert(index, name.to_owned());
    index
}

/// `sub_472000`: append a node at the tail of the singly linked list (the
/// safe translation is a `Vec::push`).
pub fn sub_472000_push_back(list: &mut Vec<u32>, value: u32) {
    list.push(value);
}

/// `sub_472070`: walk the list from the head, count nodes and write the count
/// to `dword_68A090` (returned here).
pub fn sub_472070_count(list: &[u32]) -> usize {
    list.len()
}

#[cfg(test)]
mod tests_179_a {
    use super::*;

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() <= 1.0e-6 * b.abs().max(1.0)
    }

    #[test]
    fn kinematics_dump_constants_and_identity_update_match_exact_values() {
        assert_eq!(R179_KINEMATICS_SPEED_SCALE_BITS, 0x3cee_dac0);
        assert_eq!(R179_KINEMATICS_CONVERSION_BITS, 0xc140_0000);
        assert_eq!(R179_KINEMATICS_FIXED_BITS, 0x4780_0000);
        assert_eq!(R179_KINEMATICS_POSITION_SCALE_BITS, 0x3d00_0000);
        let tuning = R179_PAIRFINAL_KINEMATICS_TUNING;
        assert_eq!(tuning.position_scale.to_bits(), 0x3d00_0000);
        assert_eq!(tuning.speed_scale[1], -12.0);
        assert_eq!(tuning.speed_scale[2], 65536.0);

        let mut k = RetailKinematics {
            basis: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            airflow: [0.5, -1.0, 2.0],
            body_delta: [8.0, -4.0, 0.5],
            position: [1.0, 2.0, 3.0],
            velocity: [4.0, 5.0, 6.0],
            ..Default::default()
        };
        let ret = sub_40e0a0_update_kinematics(&mut k, &tuning);
        assert_eq!(ret, -90);
        assert_eq!(k.local_accum, [0.5, -1.0, 2.0]);
        assert_eq!(k.body_delta, [8.0, -4.0, 0.5]);
        assert_eq!(k.position, [1.015625, 1.96875, 3.0625]);
        assert_eq!(k.velocity, [4.25, 4.875, 6.015625]);
        assert_eq!(k.velocity_scale_out, -90);
    }

    #[test]
    fn kinematics_rotates_basis_scales_skin_and_skips_output_when_flagged() {
        let mut k = RetailKinematics {
            basis: [0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0],
            airflow: [1.0, 2.0, 3.0],
            body_delta: [4.0, 5.0, 6.0],
            position: [8.0, 16.0, 32.0],
            velocity: [0.0; 3],
            aero_frame: [[4.0, 5.0, 6.0], [0.0; 3], [0.0; 3]],
            no_engine_brake: true,
            velocity_scale_out: 77,
            ..Default::default()
        };
        let tuning = RetailKinematicsTuning {
            aero: [1.0, 0.0, 0.0],
            position_scale: 0.03125,
            skin_factor: 0.5,
            skin_repeat: 2,
            speed_scale: [0.0; 3],
        };
        assert_eq!(sub_40e0a0_update_kinematics(&mut k, &tuning), 77);
        assert_eq!(k.local_accum, [7.0, 6.0, 8.0]);
        assert_eq!(k.body_delta, [6.0, 4.0, 5.0]);
        assert!(approx(k.position[0], 2.0546875));
        assert!(approx(k.position[1], 4.046875));
        assert!(approx(k.position[2], 8.0625));
        assert_eq!(k.velocity, [0.1875, 0.125, 0.15625]);
    }

    #[test]
    fn contact_separation_matches_mass_fractions_and_all_four_flag_cases() {
        assert_eq!(R179_CONTACT_SEPARATION_SCALE_BITS, 0x3fd0_0000_0000_0000);
        assert_eq!(f64::from_bits(R179_CONTACT_SEPARATION_SCALE_BITS), 0.25);
        let mk = |contact, x| RetailContactBody {
            contact,
            mass: if contact { 1.0 } else { 3.0 },
            position: [x, 0.0, 0.0],
        };
        // Neither body is flagged: both move, 1:3 split, total gap grows 0.25.
        let mut a = RetailContactBody {
            contact: false,
            mass: 1.0,
            position: [0.0; 3],
        };
        let mut b = mk(false, 4.0);
        assert!(sub_45c790_separate(&mut a, &mut b, [1.0, 0.0, 0.0]));
        assert_eq!(a.position[0], -0.1875);
        assert_eq!(b.position[0], 4.0625);
        // Only a is flagged: b alone absorbs the whole 0.25 push.
        let mut a = RetailContactBody {
            contact: true,
            mass: 1.0,
            position: [0.0; 3],
        };
        let mut b = mk(false, 4.0);
        assert!(sub_45c790_separate(&mut a, &mut b, [1.0, 0.0, 0.0]));
        assert_eq!(a.position[0], 0.0);
        assert_eq!(b.position[0], 4.25);
        // Only b is flagged: a alone moves by -0.25.
        let mut a = mk(false, 0.0);
        let mut b = RetailContactBody {
            contact: true,
            mass: 1.5,
            position: [4.0, 0.0, 0.0],
        };
        assert!(sub_45c790_separate(&mut a, &mut b, [1.0, 0.0, 0.0]));
        assert_eq!(a.position[0], -0.25);
        assert_eq!(b.position[0], 4.0);
        // Both flagged: both move with their mass fractions.
        let mut a = RetailContactBody {
            contact: true,
            mass: 1.0,
            position: [0.0; 3],
        };
        let mut b = RetailContactBody {
            contact: true,
            mass: 3.0,
            position: [4.0, 0.0, 0.0],
        };
        assert!(sub_45c790_separate(&mut a, &mut b, [1.0, 0.0, 0.0]));
        assert_eq!(a.position[0], -0.1875);
        assert_eq!(b.position[0], 4.0625);
    }

    #[test]
    fn hit_test_five_branches_and_strict_bounds_match_constants() {
        let base = RetailHitBox {
            origin: (0, 0),
            rect1: RetailHitRect {
                x: 10,
                y: 10,
                w: 20,
                h: 20,
            },
            rect2: RetailHitRect {
                x: 100,
                y: 100,
                w: 10,
                h: 10,
            },
            ellipse: RetailHitRect {
                x: 0,
                y: 0,
                w: 100,
                h: 100,
            },
            rect4: RetailHitRect {
                x: 200,
                y: 200,
                w: 10,
                h: 10,
            },
            flags: 0,
        };
        // rect1 interior, then the open boundary falls through to ellipse.
        assert_eq!(sub_47b5b0_hit_test(&base, 15, 15, true), 1);
        assert_eq!(sub_47b5b0_hit_test(&base, 10, 15, true), 3);
        // rect2 interior and the byte_11 bit 0x20 guard.
        assert_eq!(sub_47b5b0_hit_test(&base, 105, 105, true), 2);
        let mut blocked = base;
        blocked.flags = 0x20;
        assert_eq!(sub_47b5b0_hit_test(&blocked, 105, 105, true), 0);
        assert_eq!(sub_47b5b0_hit_test(&blocked, 50, 25, true), 3);
        // Tapered ellipse: dy=25 gives shade=192, bounds 13..=87.
        let mut ellipse_only = base;
        ellipse_only.rect1 = RetailHitRect {
            x: 0,
            y: 0,
            w: 0,
            h: 0,
        };
        ellipse_only.rect2 = RetailHitRect {
            x: 0,
            y: 0,
            w: 0,
            h: 0,
        };
        ellipse_only.rect4 = RetailHitRect {
            x: 0,
            y: 0,
            w: 0,
            h: 0,
        };
        assert_eq!(sub_47b5b0_hit_test(&ellipse_only, 50, 25, true), 3);
        assert_eq!(sub_47b5b0_hit_test(&ellipse_only, 13, 25, true), 3);
        assert_eq!(sub_47b5b0_hit_test(&ellipse_only, 12, 25, true), 0);
        assert_eq!(sub_47b5b0_hit_test(&ellipse_only, 87, 25, true), 3);
        assert_eq!(sub_47b5b0_hit_test(&ellipse_only, 88, 25, true), 0);
        // At the bottom row shade is 3, so only the centre column remains.
        assert_eq!(sub_47b5b0_hit_test(&ellipse_only, 50, 99, true), 3);
        assert_eq!(sub_47b5b0_hit_test(&ellipse_only, 51, 99, true), 0);
        // rect1/rect2 open bounds are strict when the ellipse is empty.
        let mut rect1_only = base;
        rect1_only.ellipse = RetailHitRect {
            x: 0,
            y: 0,
            w: 0,
            h: 0,
        };
        rect1_only.rect2 = RetailHitRect {
            x: 0,
            y: 0,
            w: 0,
            h: 0,
        };
        rect1_only.rect4 = RetailHitRect {
            x: 0,
            y: 0,
            w: 0,
            h: 0,
        };
        assert_eq!(sub_47b5b0_hit_test(&rect1_only, 15, 15, true), 1);
        assert_eq!(sub_47b5b0_hit_test(&rect1_only, 10, 15, true), 0);
        // rect4 interior and strict upper bound.
        let mut rect4_only = base;
        rect4_only.rect1 = RetailHitRect {
            x: 0,
            y: 0,
            w: 0,
            h: 0,
        };
        rect4_only.rect2 = RetailHitRect {
            x: 0,
            y: 0,
            w: 0,
            h: 0,
        };
        rect4_only.ellipse = RetailHitRect {
            x: 0,
            y: 0,
            w: 0,
            h: 0,
        };
        assert_eq!(sub_47b5b0_hit_test(&rect4_only, 205, 205, true), 4);
        assert_eq!(sub_47b5b0_hit_test(&rect4_only, 210, 205, true), 0);
        // The guard argument models sub_4EC990(a1) == 0.
        assert_eq!(sub_47b5b0_hit_test(&base, 15, 15, false), 5);
        // origin offsets are subtracted before all comparisons.
        let mut shifted = rect1_only;
        shifted.origin = (0x1000, 0x2000);
        assert_eq!(sub_47b5b0_hit_test(&shifted, 0x100f, 0x200f, true), 1);
        assert_eq!(sub_47b5b0_hit_test(&shifted, 0x100a, 0x200f, true), 0);
    }

    #[test]
    fn uv_choice_prefers_last_two_variants_only_for_final_index() {
        let table = RetailUvTable {
            frames: vec![[10, 20, 30, 40], [50, 60, 70, 80]],
            one_past: [9, 10, 11, 12],
            last: [[1, 2, 3, 4], [5, 6, 7, 8]],
        };
        assert_eq!(sub_473250_uv(&table, 0, 0), Some([10, 20, 30, 40]));
        assert_eq!(sub_473250_uv(&table, 1, 0), Some([1, 2, 3, 4]));
        assert_eq!(sub_473250_uv(&table, 1, 1), Some([5, 6, 7, 8]));
        assert_eq!(sub_473250_uv(&table, 1, 2), None);
        // a2 == count is accepted by `a2 > count` and reads +816+4*count;
        // the variant argument only matters at the last real index.
        assert_eq!(sub_473250_uv(&table, 2, 0), Some([9, 10, 11, 12]));
        assert_eq!(sub_473250_uv(&table, 2, 1), Some([9, 10, 11, 12]));
        assert_eq!(sub_473250_uv(&table, 3, 0), None);
        assert_eq!(sub_473250_uv(&table, -1, 0), None);
    }

    #[test]
    fn uv_one_past_word_matches_pairfinal_objects_2_and_3() {
        // pairfinal: 23 cached objects, counts from u32@+812+1 are
        // [9,8,2,2,10,9,7,6,9,6,5,8,8,8,9,9,2,2,1,1,1,2,3] (sum 127 words at
        // +816).  All +880/+884 variants are zero.  The dword at
        // +816+4*count is zero for 21 objects; objects 2 and 3 are
        // [5,51,71,127] and [89,116,151,127].
        let make = |count: usize, one_past: [u8; 4]| RetailUvTable {
            frames: vec![[0; 4]; count],
            one_past,
            last: [[0; 4], [0; 4]],
        };
        let obj2 = make(2, [5, 51, 71, 127]);
        let obj3 = make(2, [89, 116, 151, 127]);
        for table in [&obj2, &obj3] {
            assert_eq!(sub_473250_uv(table, 1, 0), Some([0; 4]));
            assert_eq!(sub_473250_uv(table, 1, 1), Some([0; 4]));
            assert_eq!(sub_473250_uv(table, 1, 2), None);
        }
        assert_eq!(sub_473250_uv(&obj2, 2, 0), Some([5, 51, 71, 127]));
        assert_eq!(sub_473250_uv(&obj3, 2, 0), Some([89, 116, 151, 127]));
        assert_eq!(sub_473250_uv(&obj2, 2, 2), Some([5, 51, 71, 127]));
        assert_eq!(sub_473250_uv(&obj2, 3, 0), None);
        let zero = make(9, [0; 4]);
        assert_eq!(sub_473250_uv(&zero, 9, 0), Some([0; 4]));
        assert_eq!(sub_473250_uv(&zero, 10, 0), None);
    }

    #[test]
    fn kind_transition_uses_1_through_6_22_26_29_10_and_19() {
        let (s, changed) = sub_441670_update_kind(0, 7, true, false, false);
        assert_eq!((s, changed), (0, true));
        assert_eq!(sub_441670_update_kind(1, 0, true, false, false), (1, true));
        assert_eq!(sub_441670_update_kind(6, 1, false, false, true), (2, true));
        assert_eq!(sub_441670_update_kind(22, 2, false, true, false), (3, true));
        assert_eq!(sub_441670_update_kind(26, 3, true, false, false), (1, true));
        assert_eq!(sub_441670_update_kind(29, 1, false, false, true), (2, true));
        assert_eq!(sub_441670_update_kind(7, 3, false, true, false), (0, true));
        assert_eq!(sub_441670_update_kind(10, 3, true, false, false), (1, true));
        assert_eq!(sub_441670_update_kind(10, 1, false, false, true), (0, true));
        assert_eq!(
            sub_441670_update_kind(10, 1, false, false, false),
            (0, true)
        );
        assert_eq!(
            sub_441670_update_kind(19, 2, false, true, false),
            (2, false)
        );
        assert_eq!(sub_441670_update_kind(11, 2, false, true, false), (0, true));
        assert_eq!(sub_441670_update_kind(23, 2, false, true, false), (0, true));
        assert_eq!(sub_441670_update_kind(30, 2, true, false, false), (0, true));
    }

    #[test]
    fn cost_chain_uses_five_times_byte_minus_64_and_alternating_kinds() {
        let nodes = sub_40ac30_append_cost_chain(false, 559, "ABC").unwrap();
        assert_eq!(
            nodes,
            vec![
                RetailCostNode {
                    total: 564,
                    kind: 2
                },
                RetailCostNode {
                    total: 574,
                    kind: 1
                },
                RetailCostNode {
                    total: 589,
                    kind: 2
                },
            ]
        );
        assert_eq!(
            sub_40ac30_append_cost_chain(false, 559, "A").unwrap(),
            vec![RetailCostNode {
                total: 564,
                kind: 2
            }]
        );
        assert_eq!(
            sub_40ac30_append_cost_chain(false, 0, "A\u{80}").unwrap(),
            vec![
                RetailCostNode { total: 5, kind: 2 },
                RetailCostNode {
                    total: 655,
                    kind: 1
                },
                RetailCostNode {
                    total: 975,
                    kind: 2
                },
            ]
        );
        assert_eq!(
            sub_40ac30_append_cost_chain(false, 559, "").unwrap(),
            Vec::new()
        );
        assert!(sub_40ac30_append_cost_chain(true, 559, "ABC").is_none());
    }

    #[test]
    fn attach_helpers_set_global_field_88_and_clear_scratch() {
        let mut global = 0xdead_beef;
        let mut actor = RetailActorInit {
            id: 0x1234_5678,
            flags_at_8: 0x11,
            field_88: 7,
        };
        let mut scratch = [0xaa; 8];
        assert_eq!(sub_465d30_attach(&mut global, &mut actor, &mut scratch), 8);
        assert_eq!(global, 0x1234_5678);
        assert_eq!(actor.field_88, 1);
        assert_eq!(actor.flags_at_8, 0x11);
        assert_eq!(scratch, [0; 8]);

        let mut global = 0;
        let mut actor = RetailActorInit {
            id: 0x8765_4321,
            flags_at_8: 0x11,
            field_88: 9,
        };
        let mut scratch = [0x55; 4];
        assert_eq!(sub_463c80_attach(&mut global, &mut actor, &mut scratch), 4);
        assert_eq!(global, 0x8765_4321);
        assert_eq!(actor.field_88, 1);
        assert_eq!(actor.flags_at_8, 0x19);
        assert_eq!(scratch, [0; 4]);
    }

    #[test]
    fn clear_marked_walks_39_bytes_and_zeroes_only_value_two() {
        let mut bytes = [1u8; 50];
        bytes[0] = 2;
        bytes[5] = 2;
        bytes[38] = 2;
        bytes[39] = 2;
        assert_eq!(sub_427dd0_clear_marked(&mut bytes), 38);
        assert_eq!(bytes[0], 0);
        assert_eq!(bytes[5], 0);
        assert_eq!(bytes[38], 0);
        assert_eq!(bytes[39], 2);
        assert_eq!(bytes[1], 1);
        let mut mark3 = [3u8; 39];
        mark3[2] = 2;
        assert_eq!(sub_427dd0_clear_marked(&mut mark3), 38);
        assert_eq!(mark3[2], 0);
        assert_eq!(mark3[0], 3);
    }

    #[test]
    fn sorted_insert_and_list_helpers_use_byte_order_and_append_semantics() {
        let mut names = vec!["alpha".to_owned(), "gamma".to_owned(), "omega".to_owned()];
        assert_eq!(sub_472110_insert_sorted(&mut names, "beta"), 1);
        assert_eq!(names, ["alpha", "beta", "gamma", "omega"]);
        assert_eq!(sub_472110_insert_sorted(&mut names, "alpha"), 1);
        assert_eq!(sub_472110_insert_position(&["alpha", "gamma"], "zzz"), 2);
        assert_eq!(sub_472110_insert_position(&["alpha", "gamma"], ""), 0);
        let mut list = vec![10u32, 20];
        sub_472000_push_back(&mut list, 30);
        assert_eq!(list, [10, 20, 30]);
        assert_eq!(sub_472070_count(&list), 3);
        assert_eq!(sub_472070_count(&[]), 0);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetailTrafficEntry {
    /// Signed byte at entry+1732; negative entries score a single point.
    pub signed_state: i8,
    /// Byte at entry+1733.
    pub flags: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RetailOvertakeInput {
    pub mode_is_3: bool,
    pub traffic_word_nonzero: bool,
    pub two_player_condition: bool,
    pub player_two: bool,
    pub phase3: bool,
    pub slow_state: bool,
    pub has_flag20: bool,
    /// Fully resolved `dword_5ABC90[8 * *(...+108)]` value.
    pub driver_kind: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RetailOvertakePoints {
    pub dword_5ccec8: [i32; 3],
    pub dword_5ccef8: [i32; 3],
    pub dword_5cce80: [i32; 3],
    pub dword_5cceb0: [i32; 3],
    pub dword_5cced4: [i32; 3],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetailOvertakeScores {
    pub forward: i32,
    pub backward: i32,
    pub threshold: i32,
}

/// `sub_410CD0`: the point-scoring half of the overtake test.  Returns
/// `None` when `mode_is_3` is false (before touching the arrays) or when the
/// two-player/1700 gate is false (after tripling the five three-entry arrays).
pub fn sub_410cd0_scores(
    input: &RetailOvertakeInput,
    passers: &[RetailTrafficEntry],
    targets: &[RetailTrafficEntry],
    points: &mut RetailOvertakePoints,
) -> Option<RetailOvertakeScores> {
    if !input.mode_is_3 {
        return None;
    }
    if input.traffic_word_nonzero {
        for array in [
            &mut points.dword_5ccec8,
            &mut points.dword_5ccef8,
            &mut points.dword_5cce80,
            &mut points.dword_5cceb0,
            &mut points.dword_5cced4,
        ] {
            for value in array {
                *value = value.wrapping_mul(3);
            }
        }
    }
    if !input.two_player_condition {
        return None;
    }
    let mut forward = 0i32;
    let mut backward = 0i32;
    for entry in passers {
        if entry.signed_state >= 0 {
            backward += if entry.flags & 1 != 0 { 30 } else { 10 };
        } else {
            backward += 1;
        }
    }
    for entry in targets {
        if entry.signed_state >= 0 {
            if entry.flags & 4 != 0 {
                forward += 100;
            } else if entry.flags & 8 != 0 {
                forward += 16;
            } else if entry.flags & 1 != 0 {
                forward += 20;
            } else {
                forward += 10;
            }
        } else {
            forward += 1;
        }
    }
    if input.player_two {
        forward += 15;
    }
    if input.phase3 {
        forward += 45;
    }
    if input.has_flag20 {
        backward *= 2;
    } else {
        forward *= 2;
    }
    if input.slow_state {
        forward /= 4;
    }
    let threshold = match input.driver_kind {
        0 => 30,
        1 => 35,
        3 => 45,
        4 => 50,
        5 => 55,
        _ => 40,
    };
    Some(RetailOvertakeScores {
        forward,
        backward,
        threshold,
    })
}

/// `sub_410CD0`: `1` when the directional score gap is larger than the
/// driver-dependent threshold, otherwise `0`.
pub fn sub_410cd0_overtake_decision(
    input: &RetailOvertakeInput,
    passers: &[RetailTrafficEntry],
    targets: &[RetailTrafficEntry],
    points: &mut RetailOvertakePoints,
) -> i32 {
    match sub_410cd0_scores(input, passers, targets, points) {
        Some(scores) => {
            let gap = if input.player_two {
                scores.backward - scores.forward
            } else {
                scores.forward - scores.backward
            };
            i32::from(gap > scores.threshold)
        }
        None => 0,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetailGameNode<'a> {
    /// Name at node+16; the sorted-list key for `sub_472110`.
    pub name: &'a str,
    /// `u32` at node+888 (`v8[222]`).
    pub flags: u32,
    /// Byte at node+896 (`v8[224]`).
    pub byte_896: u8,
}

/// Shared safe model of the `sub_472250/4722D0/472360` list walk: matching
/// nodes are removed from the original order and inserted into a second
/// name-sorted list by `sub_472110`; non-matching nodes keep their order.
fn sub_472110_partition<'a>(
    nodes: &'a [RetailGameNode<'a>],
    matches: impl Fn(&RetailGameNode<'a>) -> bool,
) -> (Vec<&'a RetailGameNode<'a>>, Vec<&'a RetailGameNode<'a>>) {
    let mut kept = Vec::new();
    let mut moved = Vec::new();
    for node in nodes {
        if matches(node) {
            moved.push(node);
        } else {
            kept.push(node);
        }
    }
    moved.sort_by(|a, b| a.name.cmp(b.name));
    (kept, moved)
}

/// `sub_472250`: move every node whose flags at +888 have bit `0x10` into a
/// sorted side list; return `(remaining, sorted_moved)`.
pub fn sub_472250_extract_flag10<'a>(
    nodes: &'a [RetailGameNode<'a>],
) -> (Vec<&'a RetailGameNode<'a>>, Vec<&'a RetailGameNode<'a>>) {
    sub_472110_partition(nodes, |node| node.flags & 0x10 != 0)
}

/// `sub_4722D0`: move every node whose byte at +896 equals 255.
pub fn sub_4722d0_extract_byte255<'a>(
    nodes: &'a [RetailGameNode<'a>],
) -> (Vec<&'a RetailGameNode<'a>>, Vec<&'a RetailGameNode<'a>>) {
    sub_472110_partition(nodes, |node| node.byte_896 == 255)
}

/// `sub_472360`: move every node that is neither byte 255 nor flagged with
/// bit `0x10` or bit `0x08`; the excluded nodes stay in original order.
pub fn sub_472360_extract_clear<'a>(
    nodes: &'a [RetailGameNode<'a>],
) -> (Vec<&'a RetailGameNode<'a>>, Vec<&'a RetailGameNode<'a>>) {
    sub_472110_partition(nodes, |node| node.byte_896 != 255 && node.flags & 0x18 == 0)
}

/// `sub_473610`: first index whose name compares equal to `needle`, else -1.
pub fn sub_473610_find_name(names: &[&str], needle: &str) -> i32 {
    match names.iter().position(|name| *name == needle) {
        Some(index) => index as i32,
        None => -1,
    }
}

/// `sub_476DD0`: six-way condition switch.  `op == 0` compares the primary
/// key, `op == 1` uses `>=`, `op == 3` compares the pointer-derived value,
/// `op == 4` compares the +800 field, `op == 6` is always false and every
/// other opcode is the default true branch.
pub fn sub_476dd0_matches(
    op: u32,
    key: i32,
    pointer_value: i32,
    field_800: i32,
    expected: i32,
) -> bool {
    match op {
        0 => key == expected,
        1 => key >= expected,
        3 => pointer_value == expected,
        4 => field_800 == expected,
        6 => false,
        _ => true,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RetailScrollState {
    /// Word at +12.
    pub value: i16,
    /// Word at +106, the anchored lower bound.
    pub lower_bound: i16,
    /// High word of the dword at +10.
    pub field_10_highword: i32,
    /// `**(_WORD **)(a1 + 124) != 0`.
    pub reverse: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RetailScrollClock {
    /// `flt_681700`; pairfinal dump value is `4.3984375` (`0x408CC000`).
    pub last: f32,
}

/// `sub_45F2E0`: scroll a 16-bit position toward its bound.  Time is
/// `now * 0.0078125`; a gap larger than 0.15 selects step 3, a forward gap
/// of at least one unit selects the truncated gap times 500, and all other
/// rows select step 1.  Low-word zero leaves the stored time untouched.
/// Returns true when the explicit reset word would be cleared.
pub fn sub_45f2e0_scroll(
    now: i32,
    state: &mut RetailScrollState,
    clock: &mut RetailScrollClock,
    reset_flag: &mut i32,
) -> bool {
    let now_units = (now as f32) * 0.0078125_f32;
    let delta_word: u16;
    let update_clock: bool;
    if clock.last <= now_units {
        if now_units + (-0.15000000596046448_f32) <= clock.last {
            let gap = ((now_units - clock.last) * 500.0_f32) as i32;
            delta_word = gap as u16;
            update_clock = delta_word != 0;
        } else {
            delta_word = 3;
            update_clock = true;
        }
    } else {
        delta_word = 1;
        update_clock = true;
    }
    if update_clock {
        clock.last = now_units;
    }
    let signed = delta_word as i16;
    let step = if signed <= 573 { signed } else { 573 };

    if state.reverse {
        if state.value > state.lower_bound {
            state.value = state.value.wrapping_sub(step);
        }
        if state.value < state.lower_bound {
            state.value = state.lower_bound;
        }
        if state.value == state.lower_bound {
            *reset_flag = 0;
            return true;
        }
        return false;
    }

    if state.field_10_highword < 573 {
        state.value = state.value.wrapping_add(step);
    }
    if state.field_10_highword <= 573 {
        if state.value != 573 {
            return false;
        }
    } else {
        state.value = 573;
    }
    *reset_flag = 0;
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RetailOrbitState {
    /// `a1+20..28`.
    pub position: [f32; 3],
    /// `a1+32..40`.
    pub body_axis: [f32; 3],
    /// `a1+216`.
    pub mode_216: i32,
    /// `a1+232`.
    pub mode_232: i32,
    /// `[a1+260, a1+264, a1+268]`.
    pub bob: [f32; 3],
    /// `a1+272`.
    pub phase_step: f32,
    /// `a1+276`.
    pub limit: i32,
    /// `a1+280`.
    pub counter: i32,
    /// `a1+284`.
    pub phase: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RetailOrbitTarget {
    /// Target position at object+8..16.
    pub position: [f32; 3],
    /// Three target matrix rows at object+52, +64 and +76.
    pub matrix: [[f32; 3]; 3],
    /// Byte at object+6.
    pub active_byte6: bool,
    /// Signed dword at object+128 (pairfinal threshold constant
    /// `1060437492 = 0x3F34FDF4`).
    pub threshold_128: i32,
    /// Signed dword at object+2568.
    pub field_2568: i32,
}

/// `sub_43F2C0`: capture the target into the body axis once, advance the
/// 16-entry phase counter when its wrap condition fires, then rebuild the
/// body position from the target position plus the rotated three-component
/// bob vector multiplied by the target matrix.  Uses the CRT `sin`/`cos` on
/// `phase * 6.2831854820251465` as in the decompilation.
pub fn sub_43f2c0_orbit_step(
    s: &mut RetailOrbitState,
    target: &RetailOrbitTarget,
    timer_global_zero: bool,
) -> [f32; 3] {
    let anchor = target.position;
    if target.active_byte6 && target.threshold_128 < 1_060_437_492 {
        if s.mode_232 == 0 {
            s.mode_216 = i32::from(target.field_2568 > 0);
            s.body_axis = [
                anchor[0] - s.position[0],
                anchor[1] - s.position[1],
                anchor[2] - s.position[2],
            ];
        }
        s.mode_232 = 64;
    }
    if timer_global_zero {
        let old = s.counter;
        s.counter = old + 1;
        if old > s.limit {
            s.counter = 0;
            s.phase = s.phase_step + s.phase;
        }
    }
    let angle = (s.phase * 6.2831854820251465_f32) as f64;
    let cos = angle.cos() as f32;
    let sin = angle.sin() as f32;
    let v11 = s.bob[0] * cos;
    let v13 = s.bob[2] * sin;
    let v12 = s.bob[1] + sin;
    let m = target.matrix;
    let v14 = v11 * m[0][0] + v12 * m[1][0] + v13 * m[2][0];
    let v15 = v11 * m[0][1] + v12 * m[1][1] + v13 * m[2][1];
    let v16 = v11 * m[0][2] + v12 * m[1][2] + v13 * m[2][2];
    s.position = [anchor[0] + v14, anchor[1] + v15, anchor[2] + v16];
    anchor
}

#[cfg(test)]
mod tests_179_b {
    use super::*;

    #[test]
    fn overtake_scoring_matches_100_16_20_10_and_shift_weights() {
        let passers = [
            RetailTrafficEntry {
                signed_state: 5,
                flags: 1,
            }, // 30
            RetailTrafficEntry {
                signed_state: 5,
                flags: 0,
            }, // 10
            RetailTrafficEntry {
                signed_state: -1,
                flags: 0xFF,
            }, // 1
        ];
        let targets = [
            RetailTrafficEntry {
                signed_state: 5,
                flags: 4,
            }, // 100
            RetailTrafficEntry {
                signed_state: 5,
                flags: 8,
            }, // 16
            RetailTrafficEntry {
                signed_state: 5,
                flags: 1,
            }, // 20
            RetailTrafficEntry {
                signed_state: 5,
                flags: 0,
            }, // 10
            RetailTrafficEntry {
                signed_state: -1,
                flags: 0,
            }, // 1
        ];
        let mut points = RetailOvertakePoints::default();
        let mut input = RetailOvertakeInput {
            mode_is_3: true,
            two_player_condition: true,
            phase3: true,
            driver_kind: 5,
            ..Default::default()
        };
        let scores = sub_410cd0_scores(&input, &passers, &targets, &mut points).unwrap();
        assert_eq!(scores.backward, 41);
        assert_eq!(scores.forward, (147 + 45) * 2);
        assert_eq!(scores.threshold, 55);
        assert_eq!(
            sub_410cd0_overtake_decision(&input, &passers, &targets, &mut points),
            1
        );
        // slow_state divides forward by 4 (truncating): 384/4=96, gap 55.
        input.slow_state = true;
        let scores = sub_410cd0_scores(&input, &passers, &targets, &mut points).unwrap();
        assert_eq!(scores.forward, 96);
        assert_eq!(scores.threshold, 55);
        assert_eq!(
            sub_410cd0_overtake_decision(&input, &passers, &targets, &mut points),
            0
        );
        input.driver_kind = 3;
        assert_eq!(
            sub_410cd0_overtake_decision(&input, &passers, &targets, &mut points),
            1
        );
    }

    #[test]
    fn overtake_player_two_uses_backward_gap_threshold_and_triples_arrays() {
        let mut points = RetailOvertakePoints {
            dword_5ccec8: [1, 2, 3],
            dword_5ccef8: [4, 5, 6],
            dword_5cce80: [7, 8, 9],
            dword_5cceb0: [10, 11, 12],
            dword_5cced4: [13, 14, 15],
        };
        let passers = [RetailTrafficEntry {
            signed_state: 1,
            flags: 1,
        }];
        let mut input = RetailOvertakeInput {
            mode_is_3: true,
            traffic_word_nonzero: true,
            two_player_condition: false,
            driver_kind: 2,
            ..Default::default()
        };
        assert!(sub_410cd0_scores(&input, &passers, &[], &mut points).is_none());
        assert_eq!(points.dword_5ccec8, [3, 6, 9]);
        assert_eq!(points.dword_5ccef8, [12, 15, 18]);
        assert_eq!(points.dword_5cce80, [21, 24, 27]);
        assert_eq!(points.dword_5cceb0, [30, 33, 36]);
        assert_eq!(points.dword_5cced4, [39, 42, 45]);
        input.two_player_condition = true;
        input.player_two = true;
        input.has_flag20 = true;
        let scores = sub_410cd0_scores(&input, &passers, &[], &mut points).unwrap();
        assert_eq!((scores.forward, scores.backward), (15, 60));
        assert_eq!(
            sub_410cd0_overtake_decision(&input, &passers, &[], &mut points),
            1
        );
        input.driver_kind = 0; // threshold 30, gap 60
        assert_eq!(
            sub_410cd0_scores(&input, &passers, &[], &mut points)
                .unwrap()
                .threshold,
            30
        );
        input.mode_is_3 = false;
        let before = points;
        assert!(sub_410cd0_scores(&input, &passers, &[], &mut points).is_none());
        assert_eq!(points, before);
    }

    #[test]
    fn list_partitions_use_flag_0x10_byte_255_and_flag_0x18() {
        let nodes = [
            RetailGameNode {
                name: "delta",
                flags: 0x10,
                byte_896: 0,
            },
            RetailGameNode {
                name: "alpha",
                flags: 0x10,
                byte_896: 255,
            },
            RetailGameNode {
                name: "charlie",
                flags: 0x8,
                byte_896: 0,
            },
            RetailGameNode {
                name: "bravo",
                flags: 0,
                byte_896: 5,
            },
            RetailGameNode {
                name: "echo",
                flags: 0,
                byte_896: 255,
            },
        ];
        let (kept, moved) = sub_472250_extract_flag10(&nodes);
        assert_eq!(
            moved.iter().map(|n| n.name).collect::<Vec<_>>(),
            ["alpha", "delta"]
        );
        assert_eq!(
            kept.iter().map(|n| n.name).collect::<Vec<_>>(),
            ["charlie", "bravo", "echo"]
        );
        let (kept, moved) = sub_4722d0_extract_byte255(&nodes);
        assert_eq!(
            moved.iter().map(|n| n.name).collect::<Vec<_>>(),
            ["alpha", "echo"]
        );
        assert_eq!(
            kept.iter().map(|n| n.name).collect::<Vec<_>>(),
            ["delta", "charlie", "bravo"]
        );
        let (kept, moved) = sub_472360_extract_clear(&nodes);
        assert_eq!(moved.iter().map(|n| n.name).collect::<Vec<_>>(), ["bravo"]);
        assert_eq!(
            kept.iter().map(|n| n.name).collect::<Vec<_>>(),
            ["delta", "alpha", "charlie", "echo"]
        );
        let unsorted = [
            RetailGameNode {
                name: "zeta",
                flags: 0x10,
                byte_896: 0,
            },
            RetailGameNode {
                name: "beta",
                flags: 0x10,
                byte_896: 0,
            },
        ];
        let (_, moved) = sub_472250_extract_flag10(&unsorted);
        assert_eq!(
            moved.iter().map(|n| n.name).collect::<Vec<_>>(),
            ["beta", "zeta"]
        );
    }

    #[test]
    fn find_name_and_condition_switch_match_exact_offsets() {
        assert_eq!(sub_473610_find_name(&["b", "a", "c"], "a"), 1);
        assert_eq!(sub_473610_find_name(&["b", "a", "c"], "c"), 2);
        assert_eq!(sub_473610_find_name(&["b", "a", "c"], "missing"), -1);
        assert_eq!(sub_473610_find_name(&[], "x"), -1);
        assert!(sub_476dd0_matches(0, 5, 0, 0, 5));
        assert!(!sub_476dd0_matches(0, 5, 0, 0, 6));
        assert!(sub_476dd0_matches(1, 5, 0, 0, 5));
        assert!(!sub_476dd0_matches(1, 4, 0, 0, 5));
        assert!(sub_476dd0_matches(3, 0, 9, 0, 9));
        assert!(!sub_476dd0_matches(3, 0, 8, 0, 9));
        assert!(sub_476dd0_matches(4, 0, 0, -3, -3));
        assert!(!sub_476dd0_matches(4, 0, 0, -2, -3));
        assert!(!sub_476dd0_matches(6, 5, 5, 5, 5));
        assert!(sub_476dd0_matches(2, 0, 0, 0, 999));
        assert!(sub_476dd0_matches(5, 0, 0, 0, 999));
        assert!(sub_476dd0_matches(7, 0, 0, 0, 999));
    }

    #[test]
    fn scroll_uses_0_0078125_step_3_gap_times_500_and_low_word_rules() {
        assert_eq!(0.0078125_f32.to_bits(), 0x3c00_0000);
        assert_eq!(500.0_f32.to_bits(), 0x43fa_0000);
        let mut clock = RetailScrollClock { last: 4.3984375 };
        let mut state = RetailScrollState {
            value: 10,
            lower_bound: 0,
            field_10_highword: 100,
            reverse: false,
        };
        let mut reset = 9;
        assert!(!sub_45f2e0_scroll(0, &mut state, &mut clock, &mut reset));
        assert_eq!(clock.last, 0.0);
        assert_eq!(state.value, 11);
        assert_eq!(reset, 9);

        clock.last = 4.3984375;
        state.value = 10;
        assert!(!sub_45f2e0_scroll(1280, &mut state, &mut clock, &mut reset));
        assert_eq!(clock.last, 10.0);
        assert_eq!(state.value, 13);

        clock.last = 4.3984375;
        state.value = 10;
        assert!(!sub_45f2e0_scroll(576, &mut state, &mut clock, &mut reset));
        assert_eq!(clock.last, 4.5);
        assert_eq!(state.value, 60);

        clock.last = 4.3984375;
        state.value = 10;
        assert!(!sub_45f2e0_scroll(563, &mut state, &mut clock, &mut reset));
        assert_eq!(clock.last, 4.3984375);
        assert_eq!(state.value, 10);

        state.field_10_highword = 100;
        state.value = 523;
        clock.last = 4.3984375;
        assert!(sub_45f2e0_scroll(576, &mut state, &mut clock, &mut reset));
        assert_eq!(state.value, 573);
        assert_eq!(reset, 0);

        state.value = 572;
        clock.last = 4.3984375;
        reset = 8;
        assert!(!sub_45f2e0_scroll(576, &mut state, &mut clock, &mut reset));
        assert_eq!(state.value, 622);
        assert_eq!(reset, 8);

        state.field_10_highword = 600;
        state.value = 10;
        reset = 8;
        assert!(sub_45f2e0_scroll(0, &mut state, &mut clock, &mut reset));
        assert_eq!(state.value, 573);
        assert_eq!(reset, 0);

        state.field_10_highword = 573;
        state.value = 10;
        assert!(!sub_45f2e0_scroll(0, &mut state, &mut clock, &mut reset));
        assert_eq!(state.value, 10);
    }

    #[test]
    fn scroll_reverse_clamps_to_lower_bound_and_clears_reset_once() {
        let mut clock = RetailScrollClock { last: 4.3984375 };
        let mut state = RetailScrollState {
            value: 10,
            lower_bound: 5,
            field_10_highword: 0,
            reverse: true,
        };
        let mut reset = 9;
        assert!(!sub_45f2e0_scroll(0, &mut state, &mut clock, &mut reset));
        assert_eq!(state.value, 9);
        assert_eq!(reset, 9);
        state.value = 6;
        state.lower_bound = 6;
        assert!(sub_45f2e0_scroll(0, &mut state, &mut clock, &mut reset));
        assert_eq!(reset, 0);
        state.value = 5;
        state.lower_bound = 6;
        reset = 7;
        assert!(sub_45f2e0_scroll(0, &mut state, &mut clock, &mut reset));
        assert_eq!(state.value, 6);
        assert_eq!(reset, 0);
    }

    #[test]
    fn orbit_step_matches_identity_bob_anchor_timer_and_matrix_order() {
        let mut state = RetailOrbitState {
            bob: [1.0, 2.0, 3.0],
            ..Default::default()
        };
        let target = RetailOrbitTarget {
            position: [10.0, 20.0, 30.0],
            matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            ..Default::default()
        };
        assert_eq!(
            sub_43f2c0_orbit_step(&mut state, &target, false),
            [10.0, 20.0, 30.0]
        );
        assert_eq!(state.position, [11.0, 22.0, 30.0]);

        // Anchor capture writes target - old position into body_axis.
        let mut state = RetailOrbitState {
            position: [1.0, 2.0, 3.0],
            ..Default::default()
        };
        let target = RetailOrbitTarget {
            position: [4.0, 6.0, 8.0],
            active_byte6: true,
            threshold_128: 100,
            field_2568: 5,
            ..Default::default()
        };
        sub_43f2c0_orbit_step(&mut state, &target, false);
        assert_eq!(state.body_axis, [3.0, 4.0, 5.0]);
        assert_eq!(state.mode_216, 1);
        assert_eq!(state.mode_232, 64);
        assert_eq!(state.position, [4.0, 6.0, 8.0]);

        // Threshold 0x3F34FDF4 is inclusive out: no anchor capture at equality.
        let mut state = RetailOrbitState::default();
        let target = RetailOrbitTarget {
            position: [1.0, 2.0, 3.0],
            active_byte6: true,
            threshold_128: 1_060_437_492,
            field_2568: 1,
            ..Default::default()
        };
        sub_43f2c0_orbit_step(&mut state, &target, false);
        assert_eq!(state.body_axis, [0.0, 0.0, 0.0]);
        assert_eq!(state.mode_216, 0);
        assert_eq!(state.mode_232, 0);

        // Timer wraps only when the old counter is greater than limit.
        let mut state = RetailOrbitState {
            phase_step: 0.25,
            limit: 2,
            ..Default::default()
        };
        let target = RetailOrbitTarget::default();
        for _ in 0..3 {
            sub_43f2c0_orbit_step(&mut state, &target, true);
            assert_eq!(state.phase, 0.0);
        }
        assert_eq!(state.counter, 3);
        sub_43f2c0_orbit_step(&mut state, &target, true);
        assert_eq!(state.counter, 0);
        assert_eq!(state.phase, 0.25);
        state.bob = [0.0, 0.0, 1.0];
        state.position = [0.0; 3];
        let target = RetailOrbitTarget {
            matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            ..Default::default()
        };
        sub_43f2c0_orbit_step(&mut state, &target, false);
        assert!((state.position[1] - 1.0).abs() < 1e-6);
        assert!((state.position[2] - 1.0).abs() < 1e-6);
        assert!(state.position[0].abs() < 1e-6);

        // Matrix rows are stored at +52/+64/+76; row-vector * matrix.
        let mut state = RetailOrbitState {
            bob: [1.0, 2.0, 0.0],
            ..Default::default()
        };
        let target = RetailOrbitTarget {
            position: [10.0, 20.0, 30.0],
            matrix: [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]],
            ..Default::default()
        };
        sub_43f2c0_orbit_step(&mut state, &target, false);
        assert_eq!(state.position, [10.0, 21.0, 32.0]);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RetailPressureSubject {
    /// Float at +152.
    pub field_152: f32,
    /// Byte at +504; bit `0x20` doubles the brake response in sub_4191E0.
    pub flags_504: u8,
    /// Float at +2080.
    pub field_2080: f32,
    /// Float at +2052.
    pub field_2052: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RetailPressureCompanion {
    /// Float at +152.
    pub field_152: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RetailPressureSlot {
    /// `dword_5CCE2C[i]`.
    pub subject: Option<RetailPressureSubject>,
    /// `dword_5CCE44[i]`.
    pub companion: Option<RetailPressureCompanion>,
    /// `dword_5CCE50[i]`.
    pub limit: i32,
    /// `dword_5CCE38[i]`.
    pub phase: i32,
    /// `word_5CCE5C[i]`.
    pub word_5c: u16,
    /// `dword_5CCEEC[i]`.
    pub cycle: i32,
    /// `dword_5CCEF8[i]`.
    pub brake: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RetailPressureState {
    pub slots: [RetailPressureSlot; 3],
    /// Float at self+152.
    pub self_field_152: f32,
    /// Float at self+2080.
    pub self_field_2080: f32,
    /// Float at self+2052.
    pub self_field_2052: f32,
    /// `dword_5CCEC8[0..3]`.
    pub counter_c8: [i32; 3],
    /// `dword_5CCED4[0..3]`.
    pub counter_d4: [i32; 3],
}

/// `sub_4191E0`: per-slot brake-pressure update.  Companion proximity
/// (`(self152 + companion152 + 5.0) * 0.2166666667`) can force step -18;
/// otherwise a present subject uses `phase < 3` with base step -6 (doubled
/// to -24 by byte+504 bit 0x20 and halved when word_5c is zero), while an
/// absent subject adds 5 to the cycle counter.
pub fn sub_4191e0_update(state: &mut RetailPressureState) {
    for i in 0..3 {
        let slot = &mut state.slots[i];
        if i != 1 {
            if let Some(companion) = slot.companion {
                let sum = state.self_field_152 + companion.field_152 + 5.0;
                let v2 = (sum as f64) * 0.21666666666666667;
                if -slot.limit <= v2 as i32 {
                    slot.brake += -18;
                    continue;
                }
            }
        }
        match slot.subject {
            None => slot.cycle += 5,
            Some(subject) => {
                if slot.phase < 3 {
                    let mut step = -6;
                    if subject.flags_504 & 0x20 != 0 {
                        step = -24;
                    }
                    if slot.word_5c == 0 {
                        step /= 2;
                    }
                    slot.brake += step;
                }
            }
        }
    }
}

/// `sub_411E20`: the mirrored per-slot pressure update.  Slot 1 always uses
/// the subject branch; other slots skip the companion test only when the
/// proximity score is smaller than `-limit`.  Subject steps are -12 for
/// `phase < 3`, else -6, halved when word_5c is zero; the proximity branch
/// subtracts 18.
pub fn sub_411e20_update(state: &mut RetailPressureState) {
    for i in 0..3 {
        let slot = &mut state.slots[i];
        let bypass = if i == 1 {
            true
        } else if let Some(companion) = slot.companion {
            let sum = state.self_field_152 + companion.field_152 + 2.5;
            let v2 = (sum as f64) * 0.21666666666666667;
            -slot.limit > v2 as i32
        } else {
            true
        };
        if bypass {
            match slot.subject {
                None => slot.cycle += 5,
                Some(_) => {
                    let mut step = -6;
                    if slot.phase < 3 {
                        step = -12;
                    }
                    if slot.word_5c == 0 {
                        step /= 2;
                    }
                    slot.brake += step;
                }
            }
        } else {
            slot.brake -= 18;
        }
    }
}

/// `sub_41A950`: per-slot closing-speed brake correction.  Only slots with a
/// subject participate.  Opposite signs of self+2080 and subject+2080 apply
/// `-35 - trunc(v8 * -35 * 0.125 - 0.5)`, with `v8 = phase * 6 / gap`; equal
/// signs use the 2052 magnitude difference, the `3.0` cutoff and
/// `phase < 10` to derive the smaller counter decrement.
pub fn sub_41a950_update(state: &mut RetailPressureState) {
    for i in 0..3 {
        let Some(subject) = state.slots[i].subject else {
            continue;
        };
        let self_2080 = state.self_field_2080;
        if (self_2080 < 0.0) != (subject.field_2080 < 0.0) {
            let gap = self_2080 - subject.field_2080;
            if gap.abs() > 1.0 {
                let v2 = (state.slots[i].phase as f64 * 6.0) as f32;
                let v8 = v2 / gap;
                let inner = (v8 as f64) * (-35.0) * 0.125 + (-0.5);
                let mut decrement = -35 - (inner as i32);
                if state.slots[i].word_5c == 0 {
                    decrement /= 2;
                }
                if decrement < 0 {
                    state.counter_c8[i] += decrement;
                }
            }
        } else {
            let v12 = state.self_field_2052.abs() - subject.field_2080.abs();
            if v12 > 0.0 {
                let v13 = state.slots[i].phase;
                if v13 < 10 {
                    let v6 = if v12 < 3.0 {
                        ((v12 as f64) * (-5.0) * 0.3333333333333333 + (-0.5)) as i32 - 3
                    } else {
                        -8
                    };
                    let v1 = if v13 - 5 <= 0 { 0 } else { v13 - 5 };
                    let mut v7 = v1 + v6;
                    if state.slots[i].word_5c == 0 {
                        v7 /= 2;
                    }
                    if v7 < 0 {
                        state.counter_d4[i] += v7;
                    }
                }
            }
        }
    }
}

/// `sub_4725F0`: return the non-null base plus the fixed 789-byte offset,
/// otherwise zero.  The safe translation keeps the pointer as an address.
pub fn sub_4725f0_field789(base: Option<usize>) -> usize {
    base.map_or(0, |pointer| pointer + 789)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RetailLookupRecord {
    /// Dword at record+800 (`sub_4728D0`).
    pub field_800: i32,
}

/// `sub_4728D0`: read the dword at record+800; a null base is returned as 0
/// instead of dereferencing it.
pub fn sub_4728d0_field800(record: Option<&RetailLookupRecord>) -> i32 {
    record.map_or(0, |value| value.field_800)
}

/// `sub_472C80`: helper non-zero OR equality with the global `dword_689FBC`.
pub fn sub_472c80_is_special(helper_nonzero: bool, value: u32, global_689fbc: u32) -> bool {
    helper_nonzero || value == global_689fbc
}

#[cfg(test)]
mod tests_179_c {
    use super::*;

    fn subject_152(value: f32) -> Option<RetailPressureSubject> {
        Some(RetailPressureSubject {
            field_152: value,
            ..Default::default()
        })
    }

    fn companion_152(value: f32) -> Option<RetailPressureCompanion> {
        Some(RetailPressureCompanion { field_152: value })
    }

    #[test]
    fn pressure_4191e0_matches_proximity_and_brake_steps() {
        let mut state = RetailPressureState::default();
        state.self_field_152 = 10.0;
        state.slots[0] = RetailPressureSlot {
            subject: subject_152(0.0),
            companion: companion_152(2.0),
            limit: 10,
            phase: 0,
            word_5c: 0,
            ..Default::default()
        };
        sub_4191e0_update(&mut state);
        assert_eq!(state.slots[0].brake, -18);
        assert_eq!(state.slots[0].cycle, 0);

        let mut state = RetailPressureState::default();
        state.self_field_152 = 10.0;
        state.slots[0] = RetailPressureSlot {
            subject: Some(RetailPressureSubject {
                flags_504: 0,
                ..Default::default()
            }),
            companion: companion_152(2.0),
            limit: -10,
            phase: 0,
            word_5c: 0,
            ..Default::default()
        };
        sub_4191e0_update(&mut state);
        assert_eq!(state.slots[0].brake, -3);
        state.slots[0].word_5c = 1;
        state.slots[0].brake = 0;
        sub_4191e0_update(&mut state);
        assert_eq!(state.slots[0].brake, -6);
        state.slots[0].subject = Some(RetailPressureSubject {
            flags_504: 0x20,
            ..Default::default()
        });
        state.slots[0].brake = 0;
        state.slots[0].word_5c = 0;
        sub_4191e0_update(&mut state);
        assert_eq!(state.slots[0].brake, -12);
        state.slots[0].phase = 3;
        state.slots[0].brake = 0;
        sub_4191e0_update(&mut state);
        assert_eq!(state.slots[0].brake, 0);
        state.slots[0].subject = None;
        state.slots[0].companion = None;
        state.slots[0].cycle = 0;
        sub_4191e0_update(&mut state);
        assert_eq!(state.slots[0].cycle, 5);

        // Slot 1 ignores the companion branch even when it would force -18.
        let mut state = RetailPressureState::default();
        state.self_field_152 = 10.0;
        state.slots[1] = RetailPressureSlot {
            companion: companion_152(2.0),
            limit: 10,
            ..Default::default()
        };
        sub_4191e0_update(&mut state);
        assert_eq!(state.slots[1].brake, 0);
        assert_eq!(state.slots[1].cycle, 5);
    }

    #[test]
    fn pressure_411e20_matches_the_negated_limit_gate_and_steps() {
        let mut state = RetailPressureState::default();
        state.self_field_152 = 10.0;
        state.slots[0] = RetailPressureSlot {
            subject: Some(RetailPressureSubject::default()),
            companion: companion_152(2.0),
            limit: -3,
            phase: 0,
            word_5c: 1,
            ..Default::default()
        };
        sub_411e20_update(&mut state);
        assert_eq!(state.slots[0].brake, -18);

        state.slots[0].brake = 0;
        state.slots[0].limit = -4; // -limit = 4 > trunc(3.1417) = 3
        sub_411e20_update(&mut state);
        assert_eq!(state.slots[0].brake, -12);

        state.slots[0].brake = 0;
        state.slots[0].word_5c = 0;
        sub_411e20_update(&mut state);
        assert_eq!(state.slots[0].brake, -6);

        state.slots[0].brake = 0;
        state.slots[0].phase = 3;
        state.slots[0].word_5c = 1;
        sub_411e20_update(&mut state);
        assert_eq!(state.slots[0].brake, -6);

        state.slots[0].brake = 0;
        state.slots[0].subject = None;
        state.slots[0].cycle = 0;
        state.slots[0].limit = -3; // -limit = 3, not > trunc(3.1417)
        sub_411e20_update(&mut state);
        assert_eq!(state.slots[0].brake, -18);
        assert_eq!(state.slots[0].cycle, 0);

        state.slots[0].companion = None;
        state.slots[0].cycle = 0;
        sub_411e20_update(&mut state);
        assert_eq!(state.slots[0].cycle, 5);

        // Slot 1 is always on the bypass side, even with -limit = 10 > 3.
        let mut state = RetailPressureState::default();
        state.self_field_152 = 10.0;
        state.slots[1] = RetailPressureSlot {
            subject: Some(RetailPressureSubject::default()),
            companion: companion_152(2.0),
            limit: 10,
            phase: 0,
            word_5c: 1,
            ..Default::default()
        };
        sub_411e20_update(&mut state);
        assert_eq!(state.slots[1].brake, -12);
    }

    #[test]
    fn pressure_41a950_matches_gap_35_formula_and_magnitude_branch() {
        let mut state = RetailPressureState::default();
        state.self_field_2080 = -10.0;
        state.self_field_2052 = 10.0;
        state.slots[0] = RetailPressureSlot {
            subject: Some(RetailPressureSubject {
                field_2080: 20.0,
                field_2052: 0.0,
                ..Default::default()
            }),
            phase: 10,
            word_5c: 1,
            ..Default::default()
        };
        sub_41a950_update(&mut state);
        assert_eq!(state.counter_c8[0], -43);
        assert_eq!(state.counter_d4[0], 0);
        state.counter_c8[0] = 0;
        state.slots[0].word_5c = 0;
        sub_41a950_update(&mut state);
        assert_eq!(state.counter_c8[0], -21);

        // Same sign: self2052=10, subject2080=3, phase=8 -> v1=3, v6=-8.
        let mut state = RetailPressureState::default();
        state.self_field_2080 = 5.0;
        state.self_field_2052 = 10.0;
        state.slots[0] = RetailPressureSlot {
            subject: Some(RetailPressureSubject {
                field_2080: 3.0,
                ..Default::default()
            }),
            phase: 8,
            word_5c: 1,
            ..Default::default()
        };
        sub_41a950_update(&mut state);
        assert_eq!(state.counter_d4[0], -5);
        assert_eq!(state.counter_c8[0], 0);
        state.counter_d4[0] = 0;
        state.slots[0].word_5c = 0;
        state.slots[0].phase = 5; // v1 = 0; v6 = -8; -8/2 = -4
        sub_41a950_update(&mut state);
        assert_eq!(state.counter_d4[0], -4);

        // v12=1 < 3: (1 * -5 * 1/3 - 0.5) truncates to -2, minus 3 = -5.
        state.counter_d4[0] = 0;
        state.slots[0].word_5c = 1;
        state.slots[0].phase = 5;
        state.self_field_2052 = 4.0; // |4| - |3| = 1
        sub_41a950_update(&mut state);
        assert_eq!(state.counter_d4[0], -5);

        // phase >= 10, |gap| <= 1.0, or v12 <= 0 all leave counters alone.
        state.counter_d4[0] = 0;
        state.slots[0].phase = 10;
        sub_41a950_update(&mut state);
        assert_eq!(state.counter_d4[0], 0);
        state.slots[0].phase = 5;
        state.self_field_2080 = -0.5;
        state.slots[0].subject.as_mut().unwrap().field_2080 = 0.25;
        state.counter_c8[0] = 0;
        sub_41a950_update(&mut state);
        assert_eq!(state.counter_c8[0], 0);
        state.self_field_2080 = 5.0;
        state.slots[0].subject.as_mut().unwrap().field_2080 = 3.0;
        state.self_field_2052 = 1.0;
        sub_41a950_update(&mut state);
        assert_eq!(state.counter_d4[0], 0);
    }

    #[test]
    fn lookup_getters_keep_789_and_800_offsets_and_selection_or() {
        assert_eq!(sub_4725f0_field789(Some(0x1000)), 0x1315);
        assert_eq!(sub_4725f0_field789(None), 0);
        let record = RetailLookupRecord {
            field_800: 0x1234_5678,
        };
        assert_eq!(sub_4728d0_field800(Some(&record)), 0x1234_5678);
        assert_eq!(sub_4728d0_field800(None), 0);
        assert!(sub_472c80_is_special(true, 9, 0x55));
        assert!(sub_472c80_is_special(false, 0x55, 0x55));
        assert!(!sub_472c80_is_special(false, 0x54, 0x55));
    }
}

/// `sub_473360`: write four bytes into row `index` of the two-row +880 table.
/// Byte order is `a4, a3, a5, a6`; indices >= 2 fail before any write.  The
/// following `sub_4757B0` flush is modeled by `write_failed`, which returns
/// -1 after the table has already been modified.
pub fn sub_473360_store_last(
    lut: &mut [[u8; 4]; 2],
    index: u32,
    a3: u8,
    a4: u8,
    a5: u8,
    a6: u8,
    write_failed: bool,
) -> i32 {
    if index >= 2 {
        return -1;
    }
    let row = &mut lut[index as usize];
    row[0] = a4;
    row[1] = a3;
    row[2] = a5;
    row[3] = a6;
    if write_failed {
        return -1;
    }
    0
}

/// `sub_44F2D0`: mode argument mapping `a6 -> v11`: 0→3, 1→0, 2→1, 3→2,
/// everything else →3.  The string copies and `sub_4E4FC0` tail call are not
/// modeled in this helper (marked partial in the ledger).
pub fn sub_44f2d0_mode_index(a6: u32) -> u32 {
    if a6 < 2 {
        if a6 == 1 {
            0
        } else {
            3
        }
    } else if a6 <= 2 {
        1
    } else if a6 == 3 {
        2
    } else {
        3
    }
}

/// `sub_40B6A0`: given the pre-sort snapshot of the list, return the element
/// that followed `current` in that snapshot, wrapping at the end.  Not found
/// and a missing len>1 slot return element 0; lists of length <= 1 return 0.
/// The qsort side effect on the live array is not modeled here.
pub fn sub_40b6a0_next_in_snapshot(old_order: &[u32], current: u32) -> u32 {
    if old_order.len() <= 1 {
        return 0;
    }
    let next = match old_order.iter().position(|value| *value == current) {
        Some(index) => index + 1,
        None => old_order.len() + 1,
    };
    if next >= old_order.len() {
        old_order[0]
    } else {
        old_order[next]
    }
}

/// `sub_4676C0`: first half of the UI delta update.  `elapsed` is converted
/// to f32 and, if its raw bit pattern is at least `0x43000000` (128.0), both
/// deltas are zero.  Otherwise each delta is
/// `trunc(base * (elapsed * 0.0078125)) - base`.  The follow-up
/// `sub_467770`/`sub_467B40`/`sub_467C40` calls are not modeled.
pub fn sub_4676c0_pair_delta(
    now: i32,
    last: i32,
    rate_factor: f32,
    base_x: i32,
    base_y: i32,
) -> (i32, i32) {
    let elapsed = (now.wrapping_sub(last)) as f32;
    if (elapsed.to_bits() as i32) >= 1_124_073_472 {
        return (0, 0);
    }
    let v6 = (elapsed * rate_factor) as f64;
    let dx = ((base_x as f64) * v6) as i32 - base_x;
    let dy = ((base_y as f64) * v6) as i32 - base_y;
    (dx, dy)
}

/// `sub_4185C0`: ready-gate timer.  The counter at +1500 is decremented only
/// when the clock is ready and the counter is positive; when it reaches zero
/// the 64-bit helper result decides `high < low`.  The helper call is modeled
/// by its two halves and the clock comparison by `ready_clock`.
pub fn sub_4185c0_tick(
    ready_clock: bool,
    remaining: &mut i32,
    helper_low: i32,
    helper_high: i32,
) -> bool {
    if !ready_clock || *remaining <= 0 {
        return false;
    }
    *remaining -= 1;
    if *remaining != 0 {
        return false;
    }
    helper_high < helper_low
}

/// `sub_404120`: three-part gate (`v5 != 0`, `v5+16 != 0`, road words sum
/// <= 3) followed by `0 < helper_value < 104`.
pub fn sub_404120_gate(
    v5_nonzero: bool,
    v5_field16_nonzero: bool,
    road_word_a: u32,
    road_word_b: u32,
    helper_value: i32,
) -> bool {
    if !(v5_nonzero && v5_field16_nonzero && road_word_a.wrapping_add(road_word_b) <= 3) {
        return false;
    }
    helper_value > 0 && helper_value < 104
}

/// `sub_4040A0`: the same helper range gate without the road-word test; the
/// only pointer guards are `v5 != 0` and `v5+16 != 0`.
pub fn sub_4040a0_gate(v5_nonzero: bool, v5_field16_nonzero: bool, helper_value: i32) -> bool {
    if !(v5_nonzero && v5_field16_nonzero) {
        return false;
    }
    helper_value > 0 && helper_value < 104
}

/// `sub_473120`: write one word at offset 804+2*index and return -1 for an
/// index above 1 or a failed `sub_4757B0` write-back.  The extra
/// `sub_4C1A50` notification is outside this helper.
pub fn sub_473120_set_slot(
    fields: &mut [u16; 2],
    index: u32,
    value: u16,
    write_failed: bool,
) -> i32 {
    if index > 1 {
        return -1;
    }
    fields[index as usize] = value;
    if write_failed {
        -1
    } else {
        0
    }
}

/// `sub_4731F0`: the +808 twin of `sub_473120`; same index bound and return
/// convention.
pub fn sub_4731f0_set_slot(
    fields: &mut [u16; 2],
    index: u32,
    value: u16,
    write_failed: bool,
) -> i32 {
    if index > 1 {
        return -1;
    }
    fields[index as usize] = value;
    if write_failed {
        -1
    } else {
        0
    }
}

/// `sub_463BB0`: when `a1 != 0` and the actor state at dword_682108+88 is 5,
/// invoke the `sub_505FF0` callback once and move the state to 6.  Always
/// returns 0.
pub fn sub_463bb0_transition(
    a1_nonzero: bool,
    state: &mut u32,
    on_transition: impl FnOnce(),
) -> i32 {
    if a1_nonzero && *state == 5 {
        on_transition();
        *state = 6;
    }
    0
}

/// `sub_45FCC0`: call the color/raster helper with -16757926 then -1 and
/// return the second result.  The helper itself is modeled by `call`.
pub fn sub_45fcc0_two_calls(call: &mut impl FnMut(i32) -> i32) -> i32 {
    call(-16_757_926);
    call(-1)
}

/// `sub_41FDD0`: run the anchor callback `sub_41FD40(a2)` and return `a1`.
pub fn sub_41fdd0_with_callback<T>(a1: T, callback: impl FnOnce()) -> T {
    callback();
    a1
}

#[cfg(test)]
mod tests_179_d {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn last_uv_store_uses_a4_a3_a5_a6_order_and_bounds() {
        let mut lut = [[0u8; 4]; 2];
        assert_eq!(sub_473360_store_last(&mut lut, 0, 1, 2, 3, 4, false), 0);
        assert_eq!(lut[0], [2, 1, 3, 4]);
        assert_eq!(lut[1], [0; 4]);
        assert_eq!(sub_473360_store_last(&mut lut, 1, 5, 6, 7, 8, true), -1);
        assert_eq!(lut[1], [6, 5, 7, 8]);
        assert_eq!(sub_473360_store_last(&mut lut, 2, 1, 1, 1, 1, false), -1);
        assert_eq!(lut[0], [2, 1, 3, 4]);
    }

    #[test]
    fn mode_index_mapping_matches_all_five_bands() {
        assert_eq!(sub_44f2d0_mode_index(0), 3);
        assert_eq!(sub_44f2d0_mode_index(1), 0);
        assert_eq!(sub_44f2d0_mode_index(2), 1);
        assert_eq!(sub_44f2d0_mode_index(3), 2);
        assert_eq!(sub_44f2d0_mode_index(4), 3);
        assert_eq!(sub_44f2d0_mode_index(u32::MAX), 3);
    }

    #[test]
    fn next_in_snapshot_wraps_and_handles_short_or_missing_items() {
        let old = [10u32, 20, 30];
        assert_eq!(sub_40b6a0_next_in_snapshot(&old, 10), 20);
        assert_eq!(sub_40b6a0_next_in_snapshot(&old, 20), 30);
        assert_eq!(sub_40b6a0_next_in_snapshot(&old, 30), 10);
        assert_eq!(sub_40b6a0_next_in_snapshot(&old, 99), 10);
        assert_eq!(sub_40b6a0_next_in_snapshot(&[7], 7), 0);
        assert_eq!(sub_40b6a0_next_in_snapshot(&[], 1), 0);
    }

    #[test]
    fn timer_pair_delta_uses_128_bit_threshold_and_truncates() {
        assert_eq!(0x4300_0000, 1_124_073_472);
        assert_eq!(sub_4676c0_pair_delta(1000, 0, 0.0078125, 100, -50), (0, 0));
        assert_eq!(sub_4676c0_pair_delta(128, 0, 0.0078125, 100, -50), (0, 0));
        assert_eq!(sub_4676c0_pair_delta(64, 0, 0.0078125, 100, -50), (-50, 25));
        assert_eq!(sub_4676c0_pair_delta(127, 0, 0.0078125, 100, -50), (-1, 1));
    }

    #[test]
    fn counter_timer_decrements_only_when_ready_and_compares_helper_halves() {
        let mut remaining = 2;
        assert!(!sub_4185c0_tick(false, &mut remaining, 5, 3));
        assert_eq!(remaining, 2);
        assert!(!sub_4185c0_tick(true, &mut remaining, 5, 3));
        assert_eq!(remaining, 1);
        assert!(sub_4185c0_tick(true, &mut remaining, 5, 3));
        assert_eq!(remaining, 0);
        // At zero it is not decremented again and the helper is not consulted.
        let mut remaining = 0;
        assert!(!sub_4185c0_tick(true, &mut remaining, 5, 3));
        assert_eq!(remaining, 0);
        let mut remaining = 1;
        assert!(!sub_4185c0_tick(true, &mut remaining, 3, 5));
        assert_eq!(remaining, 0);
    }

    #[test]
    fn road_and_helper_gates_match_3_104_and_pointer_guards() {
        assert!(sub_404120_gate(true, true, 1, 2, 50));
        assert!(!sub_404120_gate(true, true, 2, 2, 50));
        assert!(!sub_404120_gate(false, true, 0, 0, 50));
        assert!(!sub_404120_gate(true, false, 0, 0, 50));
        assert!(!sub_404120_gate(true, true, 0, 0, 0));
        assert!(!sub_404120_gate(true, true, 0, 0, 104));
        assert!(sub_404120_gate(true, true, 0, 0, 103));
        assert!(sub_4040a0_gate(true, true, 1));
        assert!(!sub_4040a0_gate(true, true, 0));
        assert!(!sub_4040a0_gate(true, true, 104));
        assert!(!sub_4040a0_gate(true, false, 50));
        assert!(!sub_4040a0_gate(false, true, 50));
    }

    #[test]
    fn slot_writers_and_mode_transition_match_bounds_and_flags() {
        let mut fields = [0u16; 2];
        assert_eq!(sub_473120_set_slot(&mut fields, 0, 0x1234, false), 0);
        assert_eq!(fields, [0x1234, 0]);
        assert_eq!(sub_473120_set_slot(&mut fields, 1, 0xabcd, true), -1);
        assert_eq!(fields, [0x1234, 0xabcd]);
        assert_eq!(sub_473120_set_slot(&mut fields, 2, 1, false), -1);
        let mut fields = [0u16; 2];
        assert_eq!(sub_4731f0_set_slot(&mut fields, 1, 7, false), 0);
        assert_eq!(fields, [0, 7]);
        assert_eq!(sub_4731f0_set_slot(&mut fields, 2, 9, false), -1);

        let called = RefCell::new(0);
        let mut state = 5u32;
        assert_eq!(
            sub_463bb0_transition(true, &mut state, || *called.borrow_mut() += 1),
            0
        );
        assert_eq!(state, 6);
        assert_eq!(*called.borrow(), 1);
        let mut state = 4u32;
        assert_eq!(
            sub_463bb0_transition(true, &mut state, || *called.borrow_mut() += 1),
            0
        );
        assert_eq!(state, 4);
        assert_eq!(*called.borrow(), 1);
        let mut state = 5u32;
        sub_463bb0_transition(false, &mut state, || *called.borrow_mut() += 1);
        assert_eq!(state, 5);
        assert_eq!(*called.borrow(), 1);
    }

    #[test]
    fn wrapper_call_order_colors_and_pass_through_return() {
        let mut seen = Vec::new();
        let result = sub_45fcc0_two_calls(&mut |value| {
            seen.push(value);
            value
        });
        assert_eq!(seen, [-16_757_926, -1]);
        assert_eq!(result, -1);
        assert_eq!((-16_757_926i32), -0x00ff_b4a6);
        assert_eq!((-16_757_926i32) as u32, 0xff00_4b5a);

        let called = std::cell::Cell::new(false);
        let value = sub_41fdd0_with_callback(0x1234_5678u32, || called.set(true));
        assert_eq!(value, 0x1234_5678);
        assert!(called.get());
    }
}

/// `sub_452280`: set bit 0 at byte +24 per face and return the
/// `sub_4512A0` result modeled by `callback`.
pub fn sub_452280_set_flag0(flags: &mut u8, callback: impl FnOnce() -> i32) -> i32 {
    *flags |= 1;
    callback()
}

/// `sub_43A6F0`: write a1 into `dword_65A9EC`; a2 == 0 calls the
/// `sub_43A620(a1, a3)` path, a2 == 2 calls `sub_43A650(a1)`, and any other
/// value is returned unchanged.
pub fn sub_43a6f0_dispatch(
    global_65a9ec: &mut u32,
    a1: i32,
    a2: i32,
    a3: i32,
    mut on_zero: impl FnMut(i32, i32) -> i32,
    mut on_two: impl FnMut(i32) -> i32,
) -> i32 {
    *global_65a9ec = a1 as u32;
    match a2 {
        0 => on_zero(a1, a3),
        2 => on_two(a1),
        other => other,
    }
}

/// `sub_438720`: if the handle pointer is non-null, invoke the
/// `sub_545B30(a2)` release path, clear the handle and return true.  A null
/// handle is left untouched and returns false.
pub fn sub_438720_release(handle: &mut u32, a2: i32, release: impl FnOnce(i32)) -> bool {
    if *handle != 0 {
        release(a2);
        *handle = 0;
        true
    } else {
        false
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RetailDriverRecord {
    /// First dword returned after the driver callback.
    pub field_0: u32,
    /// Second dword passed as the first callback argument.
    pub field_8: u32,
    /// Third dword passed as the second callback argument.
    pub field_12: u32,
}

/// `sub_46C7F0`: call `sub_469170(record+8, record+12)` and return record+0.
pub fn sub_46c7f0_call(record: &RetailDriverRecord, call: impl FnOnce(u32, u32)) -> u32 {
    call(record.field_8, record.field_12);
    record.field_0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RetailSchedulerEntry {
    /// Signed addend at entry+4 (the entry's `+0` callback pointer is the
    /// non-null sentinel that bounds the ring in the original).
    pub add: i32,
}

/// `sub_446960`: due-time scheduler.  If `entries[index].add + *last < now`,
/// store now in `*last`, invoke the current callback, and when it returns 0
/// advance to the next ring entry (wrapping at the end) and invoke that one;
/// the second callback's result is returned.  Otherwise the due time is
/// returned without calling anything.
pub fn sub_446960_run(
    entries: &[RetailSchedulerEntry],
    index: &mut usize,
    last: &mut i32,
    now: i32,
    mut call: impl FnMut(usize) -> i32,
) -> i32 {
    if entries.is_empty() {
        return 0;
    }
    if *index >= entries.len() {
        *index = 0;
    }
    let current = *index;
    let due = entries[current].add.wrapping_add(*last);
    if due < now {
        *last = now;
        let result = call(current);
        if result == 0 {
            let next = if current + 1 < entries.len() {
                current + 1
            } else {
                0
            };
            *index = next;
            return call(next);
        }
        return result;
    }
    due
}

/// `sub_46CF60`: invoke the first callback with 0, then the second with 2 and
/// return the second result.
pub fn sub_46cf60_callbacks(mut first: impl FnMut(u32), mut second: impl FnMut(u32) -> i32) -> i32 {
    first(0);
    second(2)
}

/// `sub_42E7E0`: toggle `byte_5AEBF1`; the nonzero->zero direction passes 0
/// as the second `sub_41F4C0` argument, the zero->nonzero direction passes
/// `dword_7C3CFC`.
pub fn sub_42e7e0_toggle(
    flag: &mut u8,
    fallback_7c3cfc: i32,
    mut apply: impl FnMut(i32, i32) -> i32,
) -> i32 {
    let second = if *flag != 0 {
        *flag = 0;
        0
    } else {
        *flag = 1;
        fallback_7c3cfc
    };
    apply(0, second)
}

/// `sub_42E0B0`: when `dword_5AEBF4` is nonzero choose callback id 17 only
/// for non-zero `a1` in two-player mode, else id 16; when disabled return
/// `a1` without calling the callback.
pub fn sub_42e0b0_select(
    a1: i32,
    global_enabled: bool,
    two_player: bool,
    mut play: impl FnMut(i32) -> i32,
) -> i32 {
    if global_enabled {
        let id = if a1 != 0 && two_player { 17 } else { 16 };
        play(id)
    } else {
        a1
    }
}

/// `sub_40A9A0`: deterministic timer branch of the bumper response.  Reads
/// four wheel floats, scales their sum by `0.25`, then computes
/// `v6 = (v7 * 0.5 + 1.0) * timer_value` and a `scaled = trunc(v6 * 0.5)`.
/// Target bits 4/0x20 select the 16/20/5/14 multiplier added to `clock`, but
/// only when attacker bit 2 is set (otherwise `None`).  The preceding
/// `sub_403AF0`/`sub_40A560` calls are not modeled here.
pub fn sub_40a9a0_timer_update(
    target_flags: u8,
    attacker_flags: u8,
    timer_value: f32,
    wheels: [f32; 4],
    mode_7c4cd4: i32,
    clock: i32,
) -> Option<i32> {
    if attacker_flags & 2 == 0 {
        return None;
    }
    let v7 = if mode_7c4cd4 != 0 && mode_7c4cd4 != 2 {
        0.0
    } else {
        (wheels[0] + wheels[1] + wheels[2] + wheels[3]) * 0.25_f32
    };
    let v6 = (v7 * 0.5_f32 + 1.0_f32) * timer_value;
    let scaled = (v6 * 0.5_f32) as i32;
    let delta = if target_flags & 0x20 != 0 && target_flags & 4 != 0 {
        20 * scaled
    } else if target_flags & 4 != 0 {
        16 * scaled
    } else if attacker_flags & 0x20 != 0 {
        5 * scaled
    } else {
        14 * scaled
    };
    Some(clock.wrapping_add(delta))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RetailStartGate {
    /// `dword_853B64 - 192 > dword_853B5C`.
    pub too_early: bool,
    /// `dword_7C4BEC`.
    pub mode_7c4bec: i32,
    /// `a1 & 1` is used only when mode is 1.
    pub input_mask: u8,
    /// `sub_43C610()` non-null, byte+6 nonzero and byte+504 bit 1 clear.
    pub selected_ok: bool,
    /// `dword_7C4BE4 == 2`.
    pub flag_7c4be4_eq2: bool,
    /// `dword_661968[0..2]`.
    pub kind_flags: [u32; 2],
    /// `dword_828FCC != 0`.
    pub flag_828fcc_nonzero: bool,
    /// `sub_43DED0()` result.
    pub v3: i32,
    /// `dword_661950[v2] != 0 && *dword_661950[v2] == 19`.
    pub has_kind19: bool,
    /// `*(dword_660E88[v2] + 368)`.
    pub kind19_value: i32,
}

/// `sub_43C490`: start-line eligibility ladder.  Early clock check, mode-1
/// input bit selection, selection validity, `dword_7C4BE4 == 2`, state kinds
/// 1/2/3, `dword_828FCC`, and the kind-19 override; final result is 1 only
/// for v3 in 1..=6.
pub fn sub_43c490_can_start(gate: &RetailStartGate) -> i32 {
    if gate.too_early {
        return 0;
    }
    let index = if gate.mode_7c4bec == 1 {
        usize::from(gate.input_mask & 1)
    } else {
        0
    };
    if !gate.selected_ok || gate.flag_7c4be4_eq2 {
        return 0;
    }
    if matches!(gate.kind_flags[index], 1 | 2 | 3) {
        return 0;
    }
    if gate.flag_828fcc_nonzero {
        return 0;
    }
    let v3 = if gate.has_kind19 {
        gate.kind19_value
    } else {
        gate.v3
    };
    i32::from((1..=6).contains(&v3))
}

#[cfg(test)]
mod tests_179_e {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn flag0_callback_and_dispatch_return_values_match() {
        let mut flags = 0x80u8;
        let result = sub_452280_set_flag0(&mut flags, || 0x55);
        assert_eq!(flags, 0x81);
        assert_eq!(result, 0x55);
        let mut flags = 0x02u8;
        assert_eq!(sub_452280_set_flag0(&mut flags, || -1), -1);
        assert_eq!(flags, 0x03);

        let mut global = 0u32;
        let a = sub_43a6f0_dispatch(&mut global, 11, 0, 22, |x, y| x + y, |_| 999);
        assert_eq!(global, 11);
        assert_eq!(a, 33);
        let b = sub_43a6f0_dispatch(&mut global, 5, 2, 0, |_, _| -1, |x| x * 10);
        assert_eq!(global, 5);
        assert_eq!(b, 50);
        let c = sub_43a6f0_dispatch(&mut global, 7, 1, 0, |_, _| -1, |_| -2);
        assert_eq!(global, 7);
        assert_eq!(c, 1);
    }

    #[test]
    fn release_callback_only_runs_for_nonzero_handle_and_clears_it() {
        let seen = RefCell::new(Vec::new());
        let mut handle = 0xabcdu32;
        assert!(sub_438720_release(&mut handle, 42, |v| {
            seen.borrow_mut().push(v)
        }));
        assert_eq!(handle, 0);
        assert_eq!(*seen.borrow(), [42]);
        assert!(!sub_438720_release(&mut handle, 7, |v| {
            seen.borrow_mut().push(v)
        }));
        assert_eq!(handle, 0);
        assert_eq!(*seen.borrow(), [42]);
    }

    #[test]
    fn driver_and_scheduler_callbacks_receive_ordered_arguments() {
        let record = RetailDriverRecord {
            field_0: 0x1111_2222,
            field_8: 0x33,
            field_12: 0x44,
        };
        let args = RefCell::new((0u32, 0u32));
        let result = sub_46c7f0_call(&record, |a, b| *args.borrow_mut() = (a, b));
        assert_eq!(*args.borrow(), (0x33, 0x44));
        assert_eq!(result, 0x1111_2222);

        let seen = RefCell::new(Vec::new());
        let result = sub_46cf60_callbacks(
            |v| seen.borrow_mut().push(("first", v)),
            |v| {
                seen.borrow_mut().push(("second", v));
                77
            },
        );
        assert_eq!(result, 77);
        assert_eq!(*seen.borrow(), [("first", 0), ("second", 2)]);
    }

    #[test]
    fn scheduler_due_time_advances_ring_on_zero_and_stops_on_nonzero() {
        let entries = [
            RetailSchedulerEntry { add: 2 },
            RetailSchedulerEntry { add: 5 },
            RetailSchedulerEntry { add: 0 },
        ];
        let mut index = 0;
        let mut last = 10;
        let mut calls = Vec::new();
        let result = sub_446960_run(&entries, &mut index, &mut last, 20, |i| {
            calls.push(i);
            if i == 0 {
                0
            } else {
                7
            }
        });
        assert_eq!(result, 7);
        assert_eq!(calls, [0, 1]);
        assert_eq!(index, 1);
        assert_eq!(last, 20);

        let mut index = 0;
        let mut last = 10;
        let mut calls = Vec::new();
        let result = sub_446960_run(&entries, &mut index, &mut last, 20, |i| {
            calls.push(i);
            3
        });
        assert_eq!(result, 3);
        assert_eq!(calls, [0]);
        assert_eq!(index, 0);
        assert_eq!(last, 20);

        // due = 2 + 10 = 12 is not < now=10, so nothing runs and last stays.
        let mut index = 0;
        let mut last = 10;
        let called = Cell::new(false);
        let result = sub_446960_run(&entries, &mut index, &mut last, 10, |_| {
            called.set(true);
            0
        });
        assert_eq!(result, 12);
        assert!(!called.get());
        assert_eq!(index, 0);
        assert_eq!(last, 10);

        // Single-entry ring wraps back to itself and calls it twice.
        let one = [RetailSchedulerEntry { add: 0 }];
        let mut index = 0;
        let mut last = 0;
        let mut calls = Vec::new();
        let result = sub_446960_run(&one, &mut index, &mut last, 5, |i| {
            calls.push(i);
            if calls.len() == 1 {
                0
            } else {
                4
            }
        });
        assert_eq!(result, 4);
        assert_eq!(calls, [0, 0]);
        assert_eq!(index, 0);

        // Last entry wraps to index 0.
        let mut index = 2;
        let mut last = 0;
        let mut calls = Vec::new();
        let result = sub_446960_run(&entries, &mut index, &mut last, 5, |i| {
            calls.push(i);
            if i == 2 {
                0
            } else {
                9
            }
        });
        assert_eq!(result, 9);
        assert_eq!(calls, [2, 0]);
        assert_eq!(index, 0);
        assert_eq!(last, 5);
    }

    #[test]
    fn toggle_and_select_callbacks_match_flag_directions_and_ids() {
        let mut flag = 1u8;
        let mut seen = Vec::new();
        let result = sub_42e7e0_toggle(&mut flag, 0x77, |a, b| {
            seen.push((a, b));
            9
        });
        assert_eq!(flag, 0);
        assert_eq!(seen, [(0, 0)]);
        assert_eq!(result, 9);
        let result = sub_42e7e0_toggle(&mut flag, 0x77, |a, b| {
            seen.push((a, b));
            8
        });
        assert_eq!(flag, 1);
        assert_eq!(seen, [(0, 0), (0, 0x77)]);
        assert_eq!(result, 8);

        let mut ids = Vec::new();
        let r = sub_42e0b0_select(5, true, true, |id| {
            ids.push(id);
            100 + id
        });
        assert_eq!(r, 117);
        let r = sub_42e0b0_select(0, true, true, |id| {
            ids.push(id);
            id
        });
        assert_eq!(r, 16);
        let r = sub_42e0b0_select(5, true, false, |id| {
            ids.push(id);
            id
        });
        assert_eq!(r, 16);
        let r = sub_42e0b0_select(9, false, true, |_| {
            ids.push(999);
            -1
        });
        assert_eq!(r, 9);
        assert_eq!(ids, [17, 16, 16]);
    }

    #[test]
    fn bumper_timer_uses_sixteen_twenty_five_fourteen_scale_constants() {
        let wheels = [1.0, 1.0, 1.0, 1.0];
        // v7=1.0, timer=2 -> v6=3.0, scaled=1.
        assert_eq!(
            sub_40a9a0_timer_update(4, 2, 2.0, wheels, 0, 500),
            Some(516)
        );
        assert_eq!(
            sub_40a9a0_timer_update(0x24, 2, 2.0, wheels, 0, 500),
            Some(520)
        );
        assert_eq!(
            sub_40a9a0_timer_update(0, 0x22, 2.0, wheels, 0, 500),
            Some(505)
        );
        assert_eq!(
            sub_40a9a0_timer_update(0, 2, 2.0, wheels, 0, 500),
            Some(514)
        );
        // Other mode values force v7=0 -> v6=2.0, scaled=1.
        assert_eq!(
            sub_40a9a0_timer_update(0, 2, 2.0, wheels, 1, 500),
            Some(514)
        );
        // timer=3, v7=1 -> v6=4.5, trunc(2.25)=2, 14*2=28.
        assert_eq!(
            sub_40a9a0_timer_update(0, 2, 3.0, wheels, 0, 500),
            Some(528)
        );
        assert_eq!(sub_40a9a0_timer_update(4, 0, 2.0, wheels, 0, 500), None);
    }

    #[test]
    fn start_gate_ladder_matches_early_selection_state_and_kind19_paths() {
        let base = RetailStartGate {
            too_early: false,
            mode_7c4bec: 0,
            input_mask: 0,
            selected_ok: true,
            flag_7c4be4_eq2: false,
            kind_flags: [0, 0],
            flag_828fcc_nonzero: false,
            v3: 3,
            has_kind19: false,
            kind19_value: 0,
        };
        assert_eq!(sub_43c490_can_start(&base), 1);
        let mut gate = base;
        gate.too_early = true;
        assert_eq!(sub_43c490_can_start(&gate), 0);
        let mut gate = base;
        gate.selected_ok = false;
        assert_eq!(sub_43c490_can_start(&gate), 0);
        let mut gate = base;
        gate.flag_7c4be4_eq2 = true;
        assert_eq!(sub_43c490_can_start(&gate), 0);
        let mut gate = base;
        gate.kind_flags = [1, 0];
        assert_eq!(sub_43c490_can_start(&gate), 0);
        let mut gate = base;
        gate.kind_flags = [0, 3];
        gate.mode_7c4bec = 1;
        gate.input_mask = 1;
        assert_eq!(sub_43c490_can_start(&gate), 0);
        gate.input_mask = 0; // index 0 has kind 0; allowed
        assert_eq!(sub_43c490_can_start(&gate), 1);
        let mut gate = base;
        gate.flag_828fcc_nonzero = true;
        assert_eq!(sub_43c490_can_start(&gate), 0);
        for value in [1, 2, 3, 4, 5, 6] {
            let mut gate = base;
            gate.v3 = value;
            assert_eq!(sub_43c490_can_start(&gate), 1);
        }
        for value in [0, 7, -1] {
            let mut gate = base;
            gate.v3 = value;
            assert_eq!(sub_43c490_can_start(&gate), 0);
        }
        let mut gate = base;
        gate.v3 = 99;
        gate.has_kind19 = true;
        gate.kind19_value = 4;
        assert_eq!(sub_43c490_can_start(&gate), 1);
        gate.kind19_value = 14;
        assert_eq!(sub_43c490_can_start(&gate), 0);
    }
}
