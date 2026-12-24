//! Round 591 stage-2 batch: per-function numeric re-alignment against the two
//! existing semantic memory dumps (`docs/data/pairfinal_state.json`, tick 559,
//! and `docs/data/gstate_frame1435_state.json`, tick 452).
//!
//! Nothing in this file uses an image metric.  Every assertion is a numeric
//! relation between fields that the decompiled function writes and fields that
//! the dump extractor already knows (`docs/memory_symbols.yaml`).  The VRoad
//! rows (stride 84 bytes, `dword_64F1A4` pointer, `dword_65A9D0 = 1087` nodes)
//! and the lane lookup (`dword_5CCF50`, 24 f32 values) were read from
//! `build/rdc/pairfinal.full.bin` (image base `0x400000`); only the eight
//! road rows needed by the grid snapshot are embedded below.
//!
//! Both snapshots are taken *inside* a tick.  A handful of derived values
//! still carry the previous tick's inputs; those tests say so explicitly and
//! mark the function `partial` in the ledger addendum instead of claiming an
//! exact match.  `gstate` is the cleaner snapshot for the road lane / heading
//! values, `pairfinal` is the cleaner snapshot for velocity-derived values.
//!
//! Function map (retail 4.50):
//! * `sub_547600` → [`r591_vec3_length`]
//! * `sub_4F4A20` → [`r591_box_inertia`] (+ inverse mass / inverse inertia)
//! * `sub_547250` → [`r591_atan2_turns`]
//! * `sub_44E150` → [`r591_heading_q10`] (writes +0x208 / +0x820 / +0x824)
//! * `sub_4F3C90` → [`r591_heading_q10`] on VRoad ref-point pairs
//! * `sub_4F67D0` → [`r591_lateral_offset`]
//! * `sub_41CCE0` → [`r591_lane_index`]
//! * `sub_41D0D0` → three [`r591_lane_index`] calls (+0x5C4/+0x5C8/+0x5CC)
//! * `sub_44EE00` → [`r591_road_order`]
//! * `sub_52B400` → [`r591_grid_progress`]
//! * `sub_4F3640` → [`r591_local_road_normal`]
//! * `sub_4F4310` → [`r591_surface_code`]
//! * `sub_439FE0` → [`r591_road_block_index`] / [`r591_road_block_ptr`]
//! * `sub_43AEA0` → the camera road-query context equals racer0's
//! * `sub_4F3BF0` → `last_road_position` copy (`gstate` 8/8 exact)
//! * `sub_403430` → speed signed → abs copy
//! * `sub_44DFD0` → [`r591_support_radius`] (`gstate` 8/8 exact, dir=right)
//! * `sub_4E9A50` / `sub_4F3DD0` → [`r591_road_height`] (partial: lag)
//! * `sub_4F64E0` → [`r591_planar_speed`] (verified: Round642 dump-code oracle,
//!   24/24 fsqrt inputs, 32 zero-state early returns)
//! * `sub_4FEB60` → [`r591_steering_magnitude`] (the `+0x548` writer, verified row;
//!   dump racer0 = |smoothed+1|/128, racers 1..7 keep 0.0)
//! * `sub_460A90` → input mapping only (`retail_align_upgrade32::sub_460a90_upgrade`);
//!   it does NOT write `+0x548` (Round640 correction of the old annotation)
//! * `sub_40E340` → [`r642_40e340_apply`] (verified: Round642 dump-code
//!   oracle 48/48 gate-open racers; damps the local components and rebuilds
//!   the world velocity/angular velocity from the vehicle basis)
//! * `sub_44E070` → [`r591_road_forward_speed`] (verified: Round642 dump-code
//!   oracle, 56/56 x87 f32 returns; x,y,z order with f32 partial stores)

#![allow(dead_code)]

/// `dbl_59A495` = 4.0 in the pairfinal dump (`0x4010000000000000`).
pub const R591_DBL_59A495: f64 = 4.0;
/// `dbl_59A49D` = 0x3FB55554C62AF21C = 0.0833333 (the retail 1/12 box factor).
pub const R591_DBL_59A49D: f64 = f64::from_bits(0x3FB5_5554_C62A_F21C);
/// `dbl_5933AD` = 1024.0 used for the heading write at racer+0x208.
pub const R591_DBL_5933AD: f64 = 1024.0;
/// `dbl_59A485` = 1024.0 used for the road heading return.
pub const R591_DBL_59A485: f64 = 1024.0;
/// `dbl_5A9E78` = 0x3FC45F308DCD99B8 = 0.159154958 (turns per radian).
pub const R591_DBL_5A9E78: f64 = f64::from_bits(0x3FC4_5F30_8DCD_99B8);
/// `flt_591FA0` = 0.5 (lane half-width factor).
pub const R591_FLT_591FA0: f32 = 0.5;
/// `flt_591FA4` = 4.0 (lane lookup index factor).
pub const R591_FLT_591FA4: f32 = 4.0;
/// `dbl_591FB0` = 0.5 (left lane-extent probe offset).
pub const R591_DBL_591FB0: f64 = 0.5;
/// `dbl_591FB8` = -0.5 (right lane-extent probe offset).
pub const R591_DBL_591FB8: f64 = -0.5;

/// The 24 f32 words of `dword_5CCF50` (VA `0x005CCF50`), stored as raw bits.
pub const R591_LANE_LOOKUP_BITS: [u32; 24] = [
    0x0000_0000,
    0x4080_0000,
    0x4000_0000,
    0x3FAA_AAAB,
    0x3F80_0000,
    0x3F4C_CCCD,
    0x3F2A_AAAB,
    0x3F12_4925,
    0x3F00_0000,
    0x3EE3_8E39,
    0x3ECC_CCCD,
    0x3EBA_2E8C,
    0x3EAA_AAAB,
    0x3E9D_89D9,
    0x3E92_4925,
    0x3E88_8889,
    0x3E80_0000,
    0x3E70_F0F1,
    0x3E63_8E39,
    0x3E57_9436,
    0x3E4C_CCCD,
    0x3E43_0C31,
    0x3E3A_2E8C,
    0x3E32_1643,
];

/// One VRoad row (84 bytes) that the grid snapshot needs: refpoint xyz
/// (`+0`), lane width at `+56` (used for negative lateral offset) and `+60`
/// (used for non-negative lateral offset), plus the `next - current`
/// refpoint delta used by `sub_4F3C90`.
#[derive(Clone, Copy, Debug)]
pub struct R591RoadRow {
    pub node: i32,
    pub refpoint: [f32; 3],
    pub lane_width_left: f32,
    pub lane_width_right: f32,
    pub next_dx: f32,
    pub next_dz: f32,
}

/// The 8 road rows for the two grid snapshots (nodes 1065..1086 step 3).
/// Lane widths and refpoints are identical in pairfinal and gstate.
pub const R591_ROAD_ROWS: [R591RoadRow; 8] = [
    R591RoadRow {
        node: 1065,
        refpoint: [
            -82.399_658_203_125,
            7.676_773_071_289_062_5,
            63.031_539_916_992_19,
        ],
        lane_width_left: 4.0,
        lane_width_right: 4.0,
        next_dx: 3.708_786_010_742_187_5,
        next_dz: -2.684_204_101_562_5,
    },
    R591RoadRow {
        node: 1068,
        refpoint: [
            -71.281_768_798_828_12,
            5.988_449_096_679_687_5,
            54.955_184_936_523_44,
        ],
        lane_width_left: 4.0,
        lane_width_right: 4.0,
        next_dx: 3.701_736_450_195_312_5,
        next_dz: -2.703_979_492_187_5,
    },
    R591RoadRow {
        node: 1071,
        refpoint: [
            -60.176_559_448_242_19,
            4.387_725_830_078_125,
            46.843_261_718_75,
        ],
        lane_width_left: 4.0,
        lane_width_right: 4.0,
        next_dx: 3.701_736_450_195_312_5,
        next_dz: -2.703_979_492_187_5,
    },
    R591RoadRow {
        node: 1074,
        refpoint: [
            -49.057_052_612_304_69,
            2.880_187_988_281_25,
            38.734_390_258_789_06,
        ],
        lane_width_left: 4.0,
        lane_width_right: 4.0,
        next_dx: 3.715_454_101_562_5,
        next_dz: -2.705_291_748_046_875,
    },
    R591RoadRow {
        node: 1077,
        refpoint: [
            -37.947_219_848_632_81,
            1.751_037_597_656_25,
            30.551_269_531_25,
        ],
        lane_width_left: 4.0,
        lane_width_right: 4.0,
        next_dx: 3.677_413_940_429_687_5,
        next_dz: -2.772_750_854_492_187_5,
    },
    R591RoadRow {
        node: 1080,
        refpoint: [
            -26.943_557_739_257_812,
            0.970_138_549_804_687_5,
            22.185_485_839_843_75,
        ],
        lane_width_left: 4.0,
        lane_width_right: 4.0,
        next_dx: 3.663_131_713_867_187_5,
        next_dz: -2.796_524_047_851_562_5,
    },
    R591RoadRow {
        node: 1083,
        refpoint: [
            -16.003_753_662_109_375,
            0.383_468_627_929_687_5,
            13.721_618_652_343_75,
        ],
        lane_width_left: 4.0,
        lane_width_right: 4.0,
        next_dx: 3.629_486_083_984_375,
        next_dz: -2.846_923_828_125,
    },
    R591RoadRow {
        node: 1086,
        refpoint: [
            -4.549_591_064_453_125,
            -0.018_600_463_867_187_5,
            4.729_980_468_75,
        ],
        lane_width_left: 4.5,
        lane_width_right: 4.5,
        next_dx: 3.647_705_078_125,
        next_dz: -2.825_424_194_335_937_5,
    },
];

/// Find the embedded VRoad row for a grid node.
pub fn r591_road_row(node: i32) -> Option<&'static R591RoadRow> {
    R591_ROAD_ROWS.iter().find(|row| row.node == node)
}

/// `sub_547600`: `sqrt(a[1]^2 + a[0]^2 + a[2]^2)` in the decompiled summation
/// order (the three products are f32, the square root is double and the result
/// is stored back to f32 by the caller).  `sub_4F4A20` stores this at racer+0x9C
/// (`bounding_radius`).
pub fn r591_vec3_length(v: [f32; 3]) -> f32 {
    let sum_sq = v[1] * v[1] + v[0] * v[0] + v[2] * v[2];
    f64::from(sum_sq).sqrt() as f32
}

/// `sub_4F4A20`, `body_shape_type` 0/1/3 branch: the diagonal of the box
/// inertia tensor.  `a5/a6/a7` are the three body extents, `a4` the mass.
/// The dump constants are `dbl_59A495 = 4.0` and `dbl_59A49D = 0.0833333`.
pub fn r591_box_inertia(mass: f32, extents: [f32; 3]) -> [f32; 3] {
    let v18 = (f64::from(extents[0] * extents[0]) * R591_DBL_59A495) as f32;
    let v19 = (f64::from(extents[1] * extents[1]) * R591_DBL_59A495) as f32;
    let v16 = (R591_DBL_59A495 * f64::from(extents[2] * extents[2])) as f32;
    let m = f64::from(mass);
    let c = R591_DBL_59A49D;
    let i_xx = m * c * f64::from(v19 + v16);
    let i_yy = m * c * f64::from(v18 + v16);
    let i_zz = c * m * f64::from(v18 + v19);
    [i_xx as f32, i_yy as f32, i_zz as f32]
}

/// `sub_547250`: `atan2(a1, a2) / (2*pi)` in turns using the retail constant
/// `dbl_5A9E78 = 0.159154958` (not the f64-accurate 1/(2*pi)).
pub fn r591_atan2_turns(a1: f32, a2: f32) -> f64 {
    f64::from(a1).atan2(f64::from(a2)) * R591_DBL_5A9E78
}

/// `sub_44E150` heading write (and the `sub_4F3C90` return): the x87 code does
/// `fistp` after `fmul dbl_5933AD`, i.e. round-to-nearest-even, not a C
/// truncation.  `a1` is the forward x component, `a2` the forward z component.
pub fn r591_heading_q10(a1: f32, a2: f32) -> i32 {
    (r591_atan2_turns(a1, a2) * R591_DBL_5933AD).round_ties_even() as i32
}

/// `sub_5470C0` retail dot product (z, then y, then x; all f32) as called by
/// `sub_4F67D0` / `sub_4F3640` / `sub_44DFD0`.
pub fn r591_dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[2] * b[2] + a[1] * b[1] + a[0] * b[0]
}

/// `sub_4F67D0`: `(position - VRoad[road_node].refpoint) . road_frame_right`.
/// `sub_44E150` stores the result at racer+0x818 (`lateral_offset`).
pub fn r591_lateral_offset(position: [f32; 3], refpoint: [f32; 3], right: [f32; 3]) -> f32 {
    let delta = [
        position[0] - refpoint[0],
        position[1] - refpoint[1],
        position[2] - refpoint[2],
    ];
    r591_dot3(delta, right)
}

/// `sub_44DFD0`: weighted support radius of the oriented box along `dir`.
/// `sub_44E150` stores it at racer+0x214 (`support_radius`).
pub fn r591_support_radius(
    dir: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    forward: [f32; 3],
    extents: [f32; 3],
) -> f32 {
    let t0 = r591_dot3(dir, right).abs() * extents[0];
    let t1 = r591_dot3(dir, up).abs() * extents[1] + t0;
    r591_dot3(dir, forward).abs() * extents[2] + t1
}

/// `sub_41CCE0`: signed lateral offset → road lane / zone index (0..=13).
/// Positive offsets start from 7 (right lanes), negative ones from 6 (left
/// lanes); the width-scaled lookup is `dword_5CCF50`.  The x87 code uses
/// `fistp` for both conversions.
pub fn r591_lane_index(lateral_offset: f32, lane_width: f32, lookup: &[f32; 24]) -> i32 {
    let (base, residual) = if lateral_offset >= 0.0 {
        (7, lateral_offset - lane_width * R591_FLT_591FA0)
    } else {
        (6, lane_width * R591_FLT_591FA0 + lateral_offset)
    };
    let idx = (lane_width * R591_FLT_591FA4).round_ties_even() as i32;
    let scale = lookup[idx.clamp(0, 23) as usize];
    let v7 = (residual * scale).round_ties_even() as i32 + base;
    v7.clamp(0, 13)
}

/// Clamp the lane index to the game's 0..=13 range.  `sub_41CCE0` returns
/// `v7` if `v7 >= 0`, else 0, and caps at 13.
pub fn r591_lane_clamped(index: i32) -> i32 {
    index.clamp(0, 13)
}

/// `sub_4F3640`: the world road normal expressed in the racer basis
/// (`right`, `up`, `forward`), stored at racer+0x7C.
pub fn r591_local_road_normal(
    normal: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    forward: [f32; 3],
) -> [f32; 3] {
    [
        r591_dot3(right, normal),
        r591_dot3(up, normal),
        r591_dot3(forward, normal),
    ]
}

/// `sub_44EE00`: stable index order of `road_node` ascending.  The reverse
/// mode (`dword_7C4CF0`) reverses the list first; both dumps have it cleared.
pub fn r591_road_order(road_nodes: &[i32]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..road_nodes.len()).collect();
    order.sort_by_key(|&i| road_nodes[i]);
    order
}

/// `sub_52B400` grid case: while the racer has not passed the start line,
/// `progress_nodes` is `road_node - node_count` (1087 in both dumps).
pub fn r591_grid_progress(road_node: i32, node_count: i32) -> i32 {
    road_node - node_count
}

/// `sub_4F4310`: the 5-bit surface code is the raw polygon surface byte masked
/// with 0x1F.
pub fn r591_surface_code(raw: u32) -> u32 {
    raw & 0x1F
}

/// `sub_439FE0`: the hit block index is `road_node >> 3`.
pub fn r591_road_block_index(road_node: u32) -> u32 {
    road_node >> 3
}

/// `dword_5E05B4` base of the 378-dword (1512-byte) road block records.
pub const R591_ROAD_BLOCK_BASE: u64 = 0x005E_05B4;
/// One road block record: 378 dwords = 1512 bytes.
pub const R591_ROAD_BLOCK_STRIDE: u64 = 1512;

/// `sub_439FE0`: `road_block_ptr = dword_5E05B4 + 4*378*block_index`.
pub fn r591_road_block_ptr(block_index: u32) -> u64 {
    R591_ROAD_BLOCK_BASE + R591_ROAD_BLOCK_STRIDE * u64::from(block_index)
}

// ---------------------------------------------------------------------------
// Partial relations (documented update lag — the tests bound the residual).
// ---------------------------------------------------------------------------

/// `sub_4F3DD0` returns `-32000.0` (bits `0xC6FA0000`) when the signed
/// `road_frame_normal.y` bits are `<= 0x3DCCCCCD` (0.1f32); otherwise this is
/// `sub_4E9A50(racer+0xA4, racer+0xC8, racer+0x08)`.
pub const R591_ROAD_NORMAL_THRESHOLD_BITS: u32 = 0x3DCC_CCCD;
pub const R591_ROAD_HEIGHT_FAR_SENTINEL_BITS: u32 = 0xC6FA_0000;

/// `sub_4E9A50`: y component `origin.y + (d . right) * right.y + (d . forward)
/// * forward.y` (the `up` row is masked to zero by `v10 = 0`).
///
/// The x87 rounding sequence matters for the dump comparison: the two dot
/// results are stored with `fstp dword` (f32) before the second pass, the
/// weighted sum is rounded to f32, then `origin.y` is added and stored.  `d`
/// is an f32 difference.  `sub_4F3DD0` stores the result at racer+0xD8
/// (`road_height`); pairfinal/inputlive/inputlive2 match bit-exactly when the
/// position argument is the query-time copy kept at racer+0xE4
/// (`last_road_position`) — racer+0x08 has already been integrated further.
pub fn r591_road_height(
    origin: [f32; 3],
    right: [f32; 3],
    forward: [f32; 3],
    position: [f32; 3],
) -> f32 {
    let d = [
        position[0] - origin[0],
        position[1] - origin[1],
        position[2] - origin[2],
    ];
    let v9 = (f64::from(d[0]) * f64::from(right[0])
        + f64::from(d[1]) * f64::from(right[1])
        + f64::from(d[2]) * f64::from(right[2])) as f32;
    let v11 = (f64::from(d[0]) * f64::from(forward[0])
        + f64::from(d[1]) * f64::from(forward[1])
        + f64::from(d[2]) * f64::from(forward[2])) as f32;
    let planar =
        (f64::from(v9) * f64::from(right[1]) + f64::from(v11) * f64::from(forward[1])) as f32;
    (f64::from(planar) + f64::from(origin[1])) as f32
}

/// `sub_4F64E0`: planar speed `sqrt(vx^2 + vz^2)` (double square root, f32
/// result) stored at racer+0x19C.
pub fn r591_planar_speed(velocity: [f32; 3]) -> f32 {
    (f64::from(velocity[0]) * f64::from(velocity[0])
        + f64::from(velocity[2]) * f64::from(velocity[2]))
    .sqrt() as f32
}

/// `sub_4FEB60` (NOT `sub_460A90`): `steering_magnitude = |smoothed_steering + 1| / 128`.
/// The store at `[eax+0x548]` is the tail of `sub_4FEB60` (`a1[1124]+1`,
/// `fabs`, `* flt_59BBFC`); `sub_460A90` (0x460A90..0x460C92) only writes
/// `+0x44C..+0x46E` and `+0x5F4` and input-maps the controller.
pub fn r591_steering_magnitude(smoothed_steering: i32) -> f32 {
    ((smoothed_steering + 1).abs() as f32) / 128.0
}

/// Round591 inverse-view helper: the component of the stored world velocity
/// along the handling-frame axes.  Round642 correction: `sub_40E340` does
/// **not** compute this projection — it damps the already-stored local
/// components at racer+0x434/+0x438/+0x43C and rebuilds the world velocity
/// at +0x14/+0x18/+0x1C from the vehicle basis (+0x34/+0x40/+0x4C).  See
/// [`r642_40e340_apply`] for the verified model.  This helper is retained
/// because its orthonormal relation still describes the handling-frame
/// semantics of the locals (with the documented tick lag in the dumps).
pub fn r591_local_velocity(
    velocity: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    forward: [f32; 3],
) -> [f32; 3] {
    [
        r591_dot3(velocity, right),
        r591_dot3(velocity, up),
        r591_dot3(velocity, forward),
    ]
}

/// `dbl_591600` = 22.3515 (planar-speed threshold for the forward damping).
pub const R642_DBL_591600: f64 = f64::from_bits(0x4036_59FB_E76C_8B44);
/// `dbl_591608` = 0.95, `dbl_591610` = 0.98 (forward damping).
pub const R642_DBL_591608: f64 = f64::from_bits(0x3FEE_6666_6666_6666);
pub const R642_DBL_591610: f64 = f64::from_bits(0x3FEF_5C28_F5C2_8F5C);
/// `dbl_591618` = 0.85 (right damping), `dbl_591620` = 0.5.
pub const R642_DBL_591618: f64 = f64::from_bits(0x3FEB_3333_3333_3333);
pub const R642_DBL_591620: f64 = f64::from_bits(0x3FE0_0000_0000_0000);
/// `dbl_591628` = 5.0, `dbl_591630` = -10.0 (keep/reduce forward band).
pub const R642_DBL_591628: f64 = f64::from_bits(0x4014_0000_0000_0000);
pub const R642_DBL_591630: f64 = f64::from_bits(0xC024_0000_0000_0000);
/// `dbl_591638` = 0.1, `dbl_591640` = 0.2.
pub const R642_DBL_591638: f64 = f64::from_bits(0x3FB9_9999_9999_999A);
pub const R642_DBL_591640: f64 = f64::from_bits(0x3FC9_9999_9999_999A);
/// Gate constant from the `cmp dword [eax+0x80], 0x3f666666` (0.9f).
pub const R642_40E340_GATE_80: i32 = 0x3F66_6666;

/// Observed result of the `sub_40E340` body: the two rebuilt world vectors
/// and the auxiliary fields it leaves in the racer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R64240e340Out {
    pub world_velocity: [f32; 3],
    pub world_angular: [f32; 3],
    pub aux: [f32; 5],
    pub flags: [u8; 5],
}

/// `sub_40E340` body (verified by Round642 dump-code oracle, 48/48 gate-open
/// racer states bit exact at FPCW 0x027F; the 8 dialog racers fail the gate
/// because `i32[+0x80] < 0.9f`, so the function returns without writing).
///
/// Order from the decompiled function and the 0x40E340 disassembly:
/// clear +0x510/+0x514/+0x4E4/+0x500/+0x464, bytes +0x450/+0x454/+0x455
/// (and set +0x451=0xFF), OR 2 into byte +0x4EC; damp forward by 0.98 when
/// `planar_speed(+0x19C) >= 22.3515` else 0.95, right by 0.85 and the local
/// angular up component(+0x444) by 0.5; outside the [-10,5] forward band set
/// +0x514=|forward|*0.1, inside halve the forward; |+0x444|>0.2 adds to
/// +0x514; when |forward|<|right| set +0x510=+0x514=|right| and right*=0.2;
/// finally world velocity(+0x14..) = local(+0x434/+0x438/+0x43C) * basis and
/// world angular(+0x58..) = local angular(+0x440/+0x444/+0x448) * basis.
/// `basis` rows are the vehicle right/up/forward at +0x34/+0x40/+0x4C.
pub fn r642_40e340_apply(
    gate_word_1a4: u16,
    gate_i32_80: i32,
    planar_speed: f32,
    local_velocity: &mut [f32; 3],
    local_angular: &mut [f32; 3],
    basis: &[[f32; 3]; 3],
    aux: &mut [f32; 5],
    flags: &mut [u8; 5],
) -> Option<R64240e340Out> {
    if gate_word_1a4 != 0 || gate_i32_80 < R642_40E340_GATE_80 {
        return None;
    }
    *aux = [0.0; 5];
    flags[0] = 0;
    flags[1] = 0xFF;
    flags[2] = 0;
    flags[3] = 0;
    flags[4] |= 2;

    let factor = if f64::from(planar_speed) >= R642_DBL_591600 {
        R642_DBL_591610
    } else {
        R642_DBL_591608
    };
    local_velocity[2] = (f64::from(local_velocity[2]) * factor) as f32;
    local_velocity[0] = (f64::from(local_velocity[0]) * R642_DBL_591618) as f32;
    local_angular[1] = (f64::from(local_angular[1]) * R642_DBL_591620) as f32;

    let fwd = local_velocity[2];
    if fwd >= 5.0 || fwd <= -10.0 {
        aux[1] = (f64::from(fwd.abs()) * R642_DBL_591638) as f32;
    } else {
        local_velocity[2] = (f64::from(fwd) * R642_DBL_591620) as f32;
    }
    if f64::from(local_angular[1].abs()) > R642_DBL_591640 {
        aux[1] = (f64::from(local_angular[1].abs()) + f64::from(aux[1])) as f32;
    }
    let right = local_velocity[0];
    if f64::from(local_velocity[2].abs()) < f64::from(right.abs()) {
        let r = right.abs();
        aux[0] = r;
        aux[1] = r;
        local_velocity[0] = (f64::from(right) * R642_DBL_591640) as f32;
    }

    let mut world_velocity = [0.0f32; 3];
    let mut world_angular = [0.0f32; 3];
    for comp in 0..3 {
        let mut v = f64::from(local_velocity[0]) * f64::from(basis[0][comp]);
        v += f64::from(local_velocity[1]) * f64::from(basis[1][comp]);
        v += f64::from(local_velocity[2]) * f64::from(basis[2][comp]);
        world_velocity[comp] = v as f32;
        let mut w = f64::from(local_angular[0]) * f64::from(basis[0][comp]);
        w += f64::from(local_angular[1]) * f64::from(basis[1][comp]);
        w += f64::from(local_angular[2]) * f64::from(basis[2][comp]);
        world_angular[comp] = w as f32;
    }
    Some(R64240e340Out {
        world_velocity,
        world_angular,
        aux: *aux,
        flags: *flags,
    })
}

/// `sub_44E070`: velocity projected onto the road frame forward vector, the
/// value `sub_44E150` writes to racer+0x820 (`speed_signed`, then fabs at
/// +0x824).
///
/// Round 642: the disassembly (0x44E07C..0x44E0B2) does *not* use the z,y,x
/// f32 dot of [`r591_dot3`].  It stores every partial sum to an f32 local:
/// `s = f32(vx * fx)`, `s = f32(vy * fy + s)`, `s = f32(vz * fz + s)`.  The
/// multiplication/addition are evaluated by x87 at the Windows default
/// precision (FPCW 0x027F, 53-bit significand) before the f32 store, so the
/// middle two steps are rounded in f64 first and then cast to f32.  This
/// reproduces all 56 (7 dumps x 8 racers) dump-code oracle outputs bit
/// exactly; the old `r591_dot3` z,y,x ordering differs by 1 ulp on 5 of them.
pub fn r591_road_forward_speed(velocity: [f32; 3], road_forward: [f32; 3]) -> f32 {
    let s = velocity[0] * road_forward[0];
    let s = (f64::from(velocity[1]) * f64::from(road_forward[1]) + f64::from(s)) as f32;
    (f64::from(velocity[2]) * f64::from(road_forward[2]) + f64::from(s)) as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn pairfinal() -> Value {
        serde_json::from_str(include_str!("../../../docs/data/pairfinal_state.json")).unwrap()
    }

    fn gstate() -> Value {
        serde_json::from_str(include_str!(
            "../../../docs/data/gstate_frame1435_state.json"
        ))
        .unwrap()
    }

    fn racers(state: &Value) -> &[Value] {
        state["instances"]["racers"].as_array().unwrap()
    }

    fn racer_info(state: &Value) -> &[Value] {
        state["instances"]["racer_info"].as_array().unwrap()
    }

    fn scalar(state: &Value, key: &str) -> i64 {
        state["scalars"][key].as_i64().unwrap()
    }

    fn f(value: &Value, key: &str) -> f32 {
        value[key].as_f64().unwrap() as f32
    }

    fn i(value: &Value, key: &str) -> i64 {
        value[key].as_i64().unwrap()
    }

    fn u(value: &Value, key: &str) -> u64 {
        value[key].as_u64().unwrap()
    }

    fn v3(value: &Value, key: &str) -> [f32; 3] {
        let a = value[key].as_array().unwrap();
        [
            a[0].as_f64().unwrap() as f32,
            a[1].as_f64().unwrap() as f32,
            a[2].as_f64().unwrap() as f32,
        ]
    }

    /// The round638 road-height JSON stores raw f32 bits for the three
    /// gameplay dumps (see tools/research/round638_p4_road_height.py).
    fn bits3(value: &Value, key: &str) -> [f32; 3] {
        let a = value[key].as_array().unwrap();
        [
            f32::from_bits(a[0].as_u64().unwrap() as u32),
            f32::from_bits(a[1].as_u64().unwrap() as u32),
            f32::from_bits(a[2].as_u64().unwrap() as u32),
        ]
    }

    fn extents(r: &Value) -> [f32; 3] {
        [
            f(r, "body_extent_x"),
            f(r, "body_extent_y"),
            f(r, "body_extent_z"),
        ]
    }

    fn lookup() -> [f32; 24] {
        let mut out = [0.0f32; 24];
        for (slot, bits) in R591_LANE_LOOKUP_BITS.iter().enumerate() {
            out[slot] = f32::from_bits(*bits);
        }
        out
    }

    /// Walk both dumps; sums into `checked` (driver values) and returns.
    fn for_both(mut f: impl FnMut(&str, &Value)) {
        for (name, state) in [("pairfinal", pairfinal()), ("gstate", gstate())] {
            f(name, &state);
        }
    }

    #[test]
    fn rigid_body_init_matches_both_dumps_all_eight_racers() {
        let mut checked = 0usize;
        for_both(|name, state| {
            let rs = racers(state);
            let infos = racer_info(state);
            for (idx, r) in rs.iter().enumerate() {
                let mass = f(r, "mass");
                let inv_mass = f(r, "inverse_mass");
                assert_eq!(
                    inv_mass.to_bits(),
                    (1.0f32 / mass).to_bits(),
                    "{name} racer {idx}: sub_4F4A20 inverse mass"
                );
                let ext = extents(r);
                assert_eq!(
                    r591_vec3_length(ext).to_bits(),
                    f(r, "bounding_radius").to_bits(),
                    "{name} racer {idx}: sub_547600 radius"
                );
                let inertia = r591_box_inertia(mass, ext);
                for (slot, key) in ["inertia_xx", "inertia_yy", "inertia_zz"]
                    .iter()
                    .enumerate()
                {
                    let want = f(r, key);
                    let got = inertia[slot];
                    // f32 x87 rounding: at most one ULP (8.7e-8 relative).
                    assert!(
                        (got - want).abs() <= want.abs() * 2e-7 + 1e-4,
                        "{name} racer {idx} {key}: {got} vs {want}"
                    );
                }
                for (inv_key, inertia_key) in [
                    ("inverse_inertia_xx", "inertia_xx"),
                    ("inverse_inertia_yy", "inertia_yy"),
                    ("inverse_inertia_zz", "inertia_zz"),
                ] {
                    let want = f(r, inv_key);
                    let got = 1.0f32 / f(r, inertia_key);
                    assert_eq!(
                        got.to_bits(),
                        want.to_bits(),
                        "{name} racer {idx}: {inv_key}"
                    );
                }
                let info = &infos[idx];
                assert_eq!(
                    ext,
                    [
                        f(info, "body_extent_x"),
                        f(info, "body_extent_y"),
                        f(info, "body_extent_z")
                    ],
                    "{name} racer {idx}: sub_4448D0 passes RacerInfo extents"
                );
                assert_eq!(i(r, "body_shape_type"), 1);
                checked += 1;
            }
        });
        assert_eq!(checked, 16, "8 racers x 2 dumps");
    }

    #[test]
    fn heading_q10_rounds_atan2_turns_in_gstate_and_even_pairfinal_racers() {
        let g = gstate();
        for (idx, r) in racers(&g).iter().enumerate() {
            let hf = v3(r, "handling_frame_forward");
            assert_eq!(
                r591_heading_q10(hf[0], hf[2]),
                i(r, "heading_q10") as i32,
                "gstate racer {idx}: sub_44E150 heading (sub_547250 atan2 turns)"
            );
        }

        // pairfinal tick 559 is one update out of phase for the odd racers:
        // their handling_frame_forward is one tick newer than heading_q10.
        let p = pairfinal();
        let mut exact = 0;
        for (idx, r) in racers(&p).iter().enumerate() {
            let hf = v3(r, "handling_frame_forward");
            let got = r591_heading_q10(hf[0], hf[2]);
            let want = i(r, "heading_q10") as i32;
            if got == want {
                exact += 1;
                assert_eq!(idx % 2, 0);
            } else {
                assert_eq!(idx % 2, 1);
                assert!(
                    (got - want).abs() <= 2,
                    "pairfinal racer {idx}: got {got} want {want}"
                );
            }
        }
        assert_eq!(exact, 4);
    }

    #[test]
    fn road_heading_q10_matches_the_vroad_refpoint_deltas_in_both_dumps() {
        let mut checked = 0usize;
        for_both(|name, state| {
            for (idx, r) in racers(state).iter().enumerate() {
                let row = r591_road_row(i(r, "road_node") as i32)
                    .unwrap_or_else(|| panic!("{name} racer {idx}: road row"));
                assert_eq!(
                    r591_heading_q10(row.next_dx, row.next_dz),
                    i(r, "road_heading_q10") as i32,
                    "{name} racer {idx}: sub_4F3C90"
                );
                checked += 1;
            }
        });
        assert_eq!(checked, 16);
    }

    #[test]
    fn lateral_offset_matches_gstate_exactly_and_pairfinal_with_lag() {
        let g = gstate();
        for (idx, r) in racers(&g).iter().enumerate() {
            let row = r591_road_row(i(r, "road_node") as i32).unwrap();
            let got =
                r591_lateral_offset(v3(r, "position"), row.refpoint, v3(r, "road_frame_right"));
            let want = f(r, "lateral_offset");
            assert_eq!(
                got.to_bits(),
                want.to_bits(),
                "gstate racer {idx}: sub_4F67D0 lateral offset"
            );
        }

        let p = pairfinal();
        let mut exact = 0;
        let mut max_diff = 0.0f32;
        for r in racers(&p) {
            let row = r591_road_row(i(r, "road_node") as i32).unwrap();
            let got =
                r591_lateral_offset(v3(r, "position"), row.refpoint, v3(r, "road_frame_right"));
            let d = (got - f(r, "lateral_offset")).abs();
            if d < 1e-4 {
                exact += 1;
            }
            max_diff = max_diff.max(d);
        }
        assert_eq!(exact, 1, "only the stationary racer0 is in phase");
        assert!(max_diff <= 0.0085, "pairfinal lateral lag {max_diff}");
    }

    #[test]
    fn lane_index_center_and_both_extents_match_both_dumps() {
        let table = lookup();
        let mut checked = 0usize;
        for_both(|name, state| {
            for (idx, r) in racers(state).iter().enumerate() {
                let node = i(r, "road_node") as i32;
                let row = r591_road_row(node).unwrap();
                let width = |offset: f32| {
                    if offset >= 0.0 {
                        row.lane_width_right
                    } else {
                        row.lane_width_left
                    }
                };
                let lat = f(r, "lateral_offset");
                let support = f(r, "support_radius");
                let center = r591_lane_index(lat, width(lat), &table);
                let left_arg = lat - support + R591_DBL_591FB0 as f32;
                let right_arg = lat + support + R591_DBL_591FB8 as f32;
                let left = r591_lane_index(left_arg, width(left_arg), &table);
                let right = r591_lane_index(right_arg, width(right_arg), &table);
                assert_eq!(
                    center,
                    i(r, "road_lane_index") as i32,
                    "{name} {idx} center"
                );
                assert_eq!(
                    left,
                    i(r, "road_lane_index_left_extent") as i32,
                    "{name} {idx} left extent"
                );
                assert_eq!(
                    right,
                    i(r, "road_lane_index_right_extent") as i32,
                    "{name} {idx} right extent"
                );
                checked += 3;
            }
        });
        assert_eq!(checked, 48);
    }

    #[test]
    fn road_order_grid_progress_and_lap_start_match_both_dumps() {
        let mut checked = 0usize;
        for_both(|name, state| {
            let rs = racers(state);
            let nodes: Vec<i32> = rs.iter().map(|r| i(r, "road_node") as i32).collect();
            let order = r591_road_order(&nodes);
            assert_eq!(order, (0..8).collect::<Vec<_>>(), "{name}: grid order");
            for (slot, &racer_index) in order.iter().enumerate() {
                assert_eq!(
                    i(&rs[racer_index], "road_order_index") as usize,
                    slot,
                    "{name}: sub_44EE00 writes field500 from the sorted slot"
                );
            }
            let start_tick = scalar(state, "race.start_tick");
            let node_count = scalar(state, "track.node_count") as i32;
            assert_eq!(node_count, 1087);
            for (idx, r) in rs.iter().enumerate() {
                assert_eq!(
                    i(r, "progress_nodes"),
                    i64::from(r591_grid_progress(i(r, "road_node") as i32, node_count)),
                    "{name} racer {idx}: sub_52B400 grid progress"
                );
                assert_eq!(i(r, "lap_start_tick"), start_tick, "{name} racer {idx}");
                assert_eq!(i(r, "laps_completed"), 0);
                assert_eq!(i(r, "last_node_tick"), 0);
                checked += 1;
            }
        });
        assert_eq!(checked, 16);
    }

    #[test]
    fn local_road_normal_matches_pairfinal_and_is_still_init_in_gstate() {
        let p = pairfinal();
        for (idx, r) in racers(&p).iter().enumerate() {
            let got = r591_local_road_normal(
                v3(r, "road_frame_normal"),
                v3(r, "right"),
                v3(r, "up"),
                v3(r, "forward"),
            );
            let want = v3(r, "local_road_normal");
            for k in 0..3 {
                assert!(
                    (got[k] - want[k]).abs() < 1e-6,
                    "pairfinal racer {idx} local_road_normal[{k}]: {} vs {}",
                    got[k],
                    want[k]
                );
            }
        }
        // gstate has not run sub_4F3640 yet: the fields still hold the
        // sub_4F4590 initial value (0,1,0).
        let g = gstate();
        for (idx, r) in racers(&g).iter().enumerate() {
            assert_eq!(
                v3(r, "local_road_normal"),
                [0.0, 1.0, 0.0],
                "gstate racer {idx} still at sub_4F4590 init"
            );
        }
    }

    #[test]
    fn surface_code_and_road_block_pointer_match_both_dumps() {
        let mut checked = 0usize;
        for_both(|name, state| {
            for (idx, r) in racers(state).iter().enumerate() {
                let raw = u(r, "road_surface_raw") as u32;
                let code = u(r, "road_surface_code") as u32;
                assert_eq!(
                    r591_surface_code(raw),
                    code,
                    "{name} racer {idx}: sub_4F4310 surface code"
                );
                let node = u(r, "road_node") as u32;
                let block = u(r, "road_query_block_index") as u32;
                assert_eq!(
                    r591_road_block_index(node),
                    block,
                    "{name} racer {idx}: sub_439FE0 block index"
                );
                assert_eq!(
                    r591_road_block_ptr(block),
                    u(r, "road_block_ptr"),
                    "{name} racer {idx}: sub_439FE0 block pointer"
                );
                checked += 1;
            }
        });
        assert_eq!(checked, 16);
    }

    #[test]
    fn camera_road_context_and_basis_equal_racer0_in_both_dumps() {
        const SHARED: [&str; 18] = [
            "forward",
            "right",
            "up",
            "road_block_ptr",
            "road_hit_forward",
            "road_hit_normal",
            "road_hit_vertex_0_ptr",
            "road_hit_vertex_1_ptr",
            "road_hit_vertex_2_ptr",
            "road_hit_vertex_3_ptr",
            "road_node",
            "road_node_changed_flag",
            "road_polygon_changed_flag",
            "road_polygon_indices_ptr",
            "road_polygon_ptr",
            "road_query_block_index",
            "road_query_fallback_code",
            "road_query_point",
        ];
        let mut compared = 0usize;
        for_both(|name, state| {
            let cam = &state["instances"]["camera_pose"][0];
            let r0 = &racers(state)[0];
            for key in SHARED {
                assert_eq!(
                    cam[key], r0[key],
                    "{name}: camera.{key} != racer0.{key} (sub_43AEA0 0x50-byte copy)"
                );
                compared += 1;
            }
            // Dump state: the later camera update moved the rig position away from
            // racer0.  Round642 oracle below shows sub_43A990 itself copies
            // racer.position into camera_pose+0x14 when it is called.
            assert_ne!(cam["position"], r0["position"], "{name}: camera rig offset");
        });
        assert_eq!(compared, 36);
    }

    #[test]
    fn last_road_position_is_the_position_copy_in_gstate_and_lags_in_pairfinal() {
        let g = gstate();
        for (idx, r) in racers(&g).iter().enumerate() {
            assert_eq!(
                r["last_road_position"], r["position"],
                "gstate racer {idx}: sub_4F3BF0 copy"
            );
        }
        let p = pairfinal();
        let mut max_diff = 0.0f32;
        for r in racers(&p) {
            let a = v3(r, "last_road_position");
            let b = v3(r, "position");
            for k in 0..3 {
                max_diff = max_diff.max((a[k] - b[k]).abs());
            }
        }
        assert!(max_diff > 0.0, "pairfinal snapshot is mid-update");
        assert!(
            max_diff <= 0.081,
            "pairfinal last_road_position lag {max_diff}"
        );
    }

    #[test]
    fn speed_mps_is_exactly_abs_speed_signed_in_both_dumps() {
        let mut checked = 0usize;
        for_both(|_name, state| {
            for r in racers(state) {
                assert_eq!(
                    f(r, "speed_mps").to_bits(),
                    f(r, "speed_signed").abs().to_bits(),
                    "sub_44E150 / sub_403430 fabs copy"
                );
                checked += 1;
            }
        });
        assert_eq!(checked, 16);
    }

    #[test]
    fn support_radius_matches_gstate_with_the_right_direction_and_lags_in_pairfinal() {
        let g = gstate();
        let mut exact = 0usize;
        for (idx, r) in racers(&g).iter().enumerate() {
            let dir = v3(r, "right");
            let got = r591_support_radius(
                dir,
                v3(r, "right"),
                v3(r, "up"),
                v3(r, "forward"),
                extents(r),
            );
            let want = f(r, "support_radius");
            assert!(
                (got - want).abs() < 1e-6,
                "gstate racer {idx}: sub_44DFD0 {got} vs {want}"
            );
            exact += 1;
        }
        assert_eq!(exact, 8);

        // pairfinal: only 3/8 are in phase when the road_frame_right direction
        // is used; the rest are bounded by the documented lag.
        let p = pairfinal();
        let mut in_phase = 0usize;
        let mut max_diff = 0.0f32;
        for r in racers(&p) {
            let dir = v3(r, "road_frame_right");
            let got = r591_support_radius(
                dir,
                v3(r, "right"),
                v3(r, "up"),
                v3(r, "forward"),
                extents(r),
            );
            let d = (got - f(r, "support_radius")).abs();
            if d < 1e-5 {
                in_phase += 1;
            }
            max_diff = max_diff.max(d);
        }
        assert_eq!(in_phase, 3);
        assert!(max_diff <= 0.0134, "pairfinal support lag {max_diff}");
    }

    #[test]
    fn partial_road_height_planar_speed_steering_and_local_velocity_are_bounded() {
        let mut max_height_diff = 0.0f32;
        let mut max_planar_diff = 0.0f32;
        let mut max_forward_speed_diff = 0.0f32;
        for_both(|name, state| {
            for (idx, r) in racers(state).iter().enumerate() {
                let height = r591_road_height(
                    v3(r, "road_frame_origin"),
                    v3(r, "road_frame_right"),
                    v3(r, "road_frame_forward"),
                    v3(r, "position"),
                );
                max_height_diff = max_height_diff.max((height - f(r, "road_height")).abs());

                let planar = r591_planar_speed(v3(r, "velocity"));
                max_planar_diff = max_planar_diff.max((planar - f(r, "planar_speed")).abs());

                let fspeed =
                    r591_road_forward_speed(v3(r, "velocity"), v3(r, "road_frame_forward"));
                max_forward_speed_diff =
                    max_forward_speed_diff.max((fspeed - f(r, "speed_signed")).abs());

                let local = r591_local_velocity(
                    v3(r, "velocity"),
                    v3(r, "handling_frame_right"),
                    v3(r, "handling_frame_up"),
                    v3(r, "handling_frame_forward"),
                );
                let want = [
                    f(r, "local_velocity_right"),
                    f(r, "local_velocity_up"),
                    f(r, "local_velocity_forward"),
                ];
                let bound: f32 = if name == "pairfinal" && idx != 0 {
                    0.4
                } else {
                    1e-5
                };
                for k in 0..3 {
                    assert!(
                        (local[k] - want[k]).abs() <= bound,
                        "{name} racer {idx} local_velocity[{k}]: {} vs {}",
                        local[k],
                        want[k]
                    );
                }

                let steer = r591_steering_magnitude(i(r, "smoothed_steering") as i32);
                if idx == 0 {
                    assert_eq!(
                        steer.to_bits(),
                        f(r, "steering_magnitude").to_bits(),
                        "{name} racer0 steering_magnitude"
                    );
                }
            }
        });
        assert!(
            max_height_diff <= 0.011,
            "road_height partial bound {max_height_diff}"
        );
        assert!(
            max_planar_diff <= 0.341,
            "planar_speed partial bound {max_planar_diff}"
        );
        assert!(
            max_forward_speed_diff <= 0.32,
            "road forward speed partial bound {max_forward_speed_diff}"
        );
    }

    /// Round638: the road-height value at racer+0xD8 is the exact output of
    /// `sub_4F3DD0` -> `sub_4E9A50` for all 8 racers in the three gameplay
    /// dumps (pairfinal, inputlive, inputlive2), when the position argument is
    /// the query-time copy that `sub_4F3BF0` preserved at racer+0xE4
    /// (`last_road_position`).  The current racer+0x08 position has already
    /// been moved further by position integration, which is why the older
    /// position-based test only bounded the residual.
    #[test]
    fn road_height_is_bit_exact_from_last_road_position_in_three_gameplay_dumps() {
        let data: Value = serde_json::from_str(include_str!(
            "../../../docs/data/round638_p4_road_height_state.json"
        ))
        .unwrap();
        let mut exact = 0usize;
        for name in ["pairfinal", "inputlive", "inputlive2"] {
            let racers = data["dumps"][name].as_array().unwrap();
            assert_eq!(racers.len(), 8, "{name}");
            for r in racers {
                let idx = r["racer"].as_u64().unwrap();
                let normal_y_bits = r["road_frame_normal_y_bits"].as_u64().unwrap() as u32;
                assert!(
                    (normal_y_bits as i32) > R591_ROAD_NORMAL_THRESHOLD_BITS as i32,
                    "{name} racer {idx}: normal.y {normal_y_bits:#x} takes the sub_4E9A50 branch"
                );
                let got = r591_road_height(
                    bits3(r, "road_frame_origin_bits"),
                    bits3(r, "road_frame_right_bits"),
                    bits3(r, "road_frame_forward_bits"),
                    bits3(r, "last_road_position_bits"),
                );
                let want = r["road_height_bits"].as_u64().unwrap() as u32;
                assert_eq!(got.to_bits(), want, "{name} racer {idx}");
                exact += 1;
            }
        }
        assert_eq!(exact, 24);
    }

    /// Round 642: the full `sub_4F64E0` and `sub_44E070` bodies were executed
    /// on all seven dumps' own memory (Unicorn, FPCW=0x027F, 56 racer states).
    /// All 56 calls completed.  For `sub_44E070` the 56 returned x87 values
    /// equal [`r591_road_forward_speed`] bit for bit (this is why the helper
    /// now uses the x/y/z order and the f32 partial stores from the asm).
    /// For `sub_4F64E0` the 32 racers with zero velocity leave +0x19C at 0
    /// without reaching `fsqrt`; the 24 gameplay racers (pairfinal, inputlive,
    /// inputlive2) reach 0x4F659B and the hooked f32 operands at racer+0x14 /
    /// +0x1C satisfy `sqrt(vx^2 + vz^2) == [racer+0x19C]` bit for bit.  Note
    /// that the *stored* +0x19C in the dumps is the value from before the
    /// last velocity update (that lag is why this row was partial); the
    /// oracle writes the recomputed value, which is exactly the formula.
    #[test]
    fn r642_t0_planar_and_road_forward_speed_oracles_match_dump_state() {
        let data: Value = serde_json::from_str(include_str!(
            "../../../docs/data/round642_velocity_oracle.json"
        ))
        .unwrap();
        let mut checked = 0usize;
        let mut sqrt_cases = 0usize;
        for name in [
            "pairfinal",
            "gstatecheck",
            "gstatecheck2",
            "inputlive",
            "inputlive2",
            "dialog",
            "pause",
        ] {
            let rows = data["dumps"][name].as_array().unwrap();
            assert_eq!(rows.len(), 8, "{name}");
            for r in rows {
                let velocity = bits3(r, "velocity_bits");
                let road_forward = bits3(r, "road_forward_bits");
                assert_eq!(
                    r591_road_forward_speed(velocity, road_forward).to_bits(),
                    r["oracle_44e070_bits"].as_u64().unwrap() as u32,
                    "{name} racer {}: sub_44E070 x87 return",
                    r["racer"]
                );
                let planar = r["oracle_4f64e0_planar_bits"].as_u64().unwrap() as u32;
                if let Some(vx) = r.get("sqrt_input_vx_bits") {
                    let vx = f32::from_bits(vx.as_u64().unwrap() as u32);
                    let vz = f32::from_bits(r["sqrt_input_vz_bits"].as_u64().unwrap() as u32);
                    assert_eq!(
                        r591_planar_speed([vx, 0.0, vz]).to_bits(),
                        planar,
                        "{name} racer {}: sub_4F64E0 fsqrt operands",
                        r["racer"]
                    );
                    sqrt_cases += 1;
                } else {
                    // Zero-velocity dumps never reach 0x4F659B (the function
                    // early-returns); the stored dump field already is 0.
                    assert_eq!(planar, 0, "{name} racer {}", r["racer"]);
                }
                checked += 1;
            }
        }
        assert_eq!(checked, 56);
        assert_eq!(sqrt_cases, 24);
        assert_eq!(data["fpcw"].as_u64(), Some(0x027F));
    }

    /// Round 642: `sub_40E340` executed on the seven dumps' own racer records
    /// (Unicorn, FPCW=0x027F).  The gate `word[+0x1A4]==0 && i32[+0x80]>=0.9f`
    /// passes for 48/56 racers; the eight dialog racers (i32[+0x80]==0) return
    /// without any write.  For the 48 gate-open states the verified model
    /// [`r642_40e340_apply`] reproduces every observed output: world velocity
    /// +0x14/+0x18/+0x1C, world angular velocity +0x58/+0x5C/+0x60, the damped
    /// local values +0x434/+0x438/+0x43C and +0x440/+0x444/+0x448, the
    /// +0x510/+0x514/+0x4E4/+0x500/+0x464 clears, byte +0x451=0xFF and the
    /// +0x4EC |= 2 flag — 48/48 bit exact, 8/8 skipped states unchanged.
    #[test]
    fn r642_t0_40e340_velocity_from_local_damping_oracle() {
        let data: Value = serde_json::from_str(include_str!(
            "../../../docs/data/round642_40e340_oracle.json"
        ))
        .unwrap();
        let mut ran = 0usize;
        let mut skipped = 0usize;
        for name in [
            "pairfinal",
            "gstatecheck",
            "gstatecheck2",
            "inputlive",
            "inputlive2",
            "dialog",
            "pause",
        ] {
            let rows = data["dumps"][name].as_array().unwrap();
            assert_eq!(rows.len(), 8, "{name}");
            for r in rows {
                let bits = |key: &str| -> Vec<u32> {
                    r[key]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|v| v.as_u64().unwrap() as u32)
                        .collect()
                };
                let mut local_velocity = bits3(r, "local_velocity_bits_in");
                let mut local_angular = bits3(r, "local_angular_bits_in");
                let bb = bits("basis_bits");
                let mut basis = [[0.0f32; 3]; 3];
                for (i, b) in bb.iter().enumerate() {
                    basis[i / 3][i % 3] = f32::from_bits(*b);
                }
                let mut aux = [0.0f32; 5];
                for (i, b) in bits("aux_bits_in").iter().enumerate() {
                    aux[i] = f32::from_bits(*b);
                }
                let mut flags = [0u8; 5];
                for (i, f) in r["flags_in"].as_array().unwrap().iter().enumerate() {
                    flags[i] = f.as_u64().unwrap() as u8;
                }
                let gate_word = r["gate_word_1a4"].as_u64().unwrap() as u16;
                let gate_80 = r["gate_i32_80"].as_i64().unwrap() as i32;
                let planar = f32::from_bits(r["planar_bits"].as_u64().unwrap() as u32);
                let out = r642_40e340_apply(
                    gate_word,
                    gate_80,
                    planar,
                    &mut local_velocity,
                    &mut local_angular,
                    &basis,
                    &mut aux,
                    &mut flags,
                );
                match out {
                    None => {
                        assert!(!r["ran"].as_bool().unwrap(), "{name} racer {}", r["racer"]);
                        assert_eq!(
                            local_velocity.map(f32::to_bits).to_vec(),
                            bits("local_velocity_bits_in"),
                            "{name} skipped local_velocity"
                        );
                        assert_eq!(
                            local_angular.map(f32::to_bits).to_vec(),
                            bits("local_angular_bits_in"),
                            "{name} skipped local_angular"
                        );
                        assert_eq!(
                            aux.map(f32::to_bits).to_vec(),
                            bits("aux_bits_in"),
                            "{name} skipped aux"
                        );
                        assert_eq!(
                            flags.to_vec(),
                            r["flags_in"]
                                .as_array()
                                .unwrap()
                                .iter()
                                .map(|f| f.as_u64().unwrap() as u8)
                                .collect::<Vec<_>>(),
                            "{name} skipped flags"
                        );
                        skipped += 1;
                    }
                    Some(o) => {
                        assert!(r["ran"].as_bool().unwrap(), "{name} racer {}", r["racer"]);
                        assert_eq!(
                            o.world_velocity.map(f32::to_bits).to_vec(),
                            bits("velocity_bits_out"),
                            "{name} racer {} world velocity",
                            r["racer"]
                        );
                        assert_eq!(
                            o.world_angular.map(f32::to_bits).to_vec(),
                            bits("angular_bits_out"),
                            "{name} racer {} world angular",
                            r["racer"]
                        );
                        assert_eq!(
                            local_velocity.map(f32::to_bits).to_vec(),
                            bits("local_velocity_bits_out"),
                            "{name} racer {} damped local velocity",
                            r["racer"]
                        );
                        assert_eq!(
                            local_angular.map(f32::to_bits).to_vec(),
                            bits("local_angular_bits_out"),
                            "{name} racer {} damped local angular",
                            r["racer"]
                        );
                        assert_eq!(
                            o.aux.map(f32::to_bits).to_vec(),
                            bits("aux_bits_out"),
                            "{name} racer {} aux",
                            r["racer"]
                        );
                        assert_eq!(
                            o.flags.to_vec(),
                            r["flags_out"]
                                .as_array()
                                .unwrap()
                                .iter()
                                .map(|f| f.as_u64().unwrap() as u8)
                                .collect::<Vec<_>>(),
                            "{name} racer {} flags",
                            r["racer"]
                        );
                        ran += 1;
                    }
                }
            }
        }
        assert_eq!(ran, 48);
        assert_eq!(skipped, 8);
    }

    /// Round 642: `sub_43A990` (the camera target switch) executed on the seven
    /// dumps' own memory with EAX=0 (AL=0, 7C4BEC!=1 so v14=0) and EDX=a2 for
    /// all 8 racers.  On the six race dumps 0x661A60=8, so every a2 passes the
    /// entry gate: the function returns 0, writes dword_661A60 target fields
    /// (660F78=a2, 660F70=1, 661D08=racer[a2], *(racer[a2]+0x1F0)=0) and
    /// copies the target racer's position (+0x08..+0x10) and 0x24-byte basis
    /// (+0x34..+0x58) into every live camera pose slot of 0x660DF0[2*i].
    /// For 31 live slots per race dump the basis copy is exact 31/31 and the
    /// position copy is exact for 30/31 (the remaining slot VA 0x65b350 has
    /// its basis copied, then its position is advanced by the trailing
    /// sub_42E790/sub_43DB90/sub_43DC80 camera pass).  The 0x661950 pose
    /// (0x65B030) gets both position and basis from the new target in 48/48
    /// runs — e.g. pairfinal a2=3 position bits c2442cb7 40571a0f 420ed820.
    /// Dialog has 0x661A60=0, 0x661950=0 and 0 live slots: it returns a2 and
    /// leaves 660F70/660F78/661D08 untouched (8/8).
    #[test]
    fn r642_t0_43a990_target_switch_copies_racer_pose_into_camera_slots() {
        let data: Value = serde_json::from_str(include_str!(
            "../../../docs/data/round642_43a990_oracle.json"
        ))
        .unwrap();
        let mut found = 0usize;
        let mut writes = 0usize;
        let mut skips = 0usize;
        for name in [
            "pairfinal",
            "gstatecheck",
            "gstatecheck2",
            "inputlive",
            "inputlive2",
            "dialog",
            "pause",
        ] {
            let d = &data["dumps"][name];
            let rows = d["rows"].as_array().unwrap();
            assert_eq!(rows.len(), 8, "{name}");
            let slots = d["slot_count"].as_u64().unwrap();
            if name == "dialog" {
                assert_eq!(slots, 0);
                assert_eq!(d["and60"].as_u64(), Some(0));
                assert_eq!(d["posepointer"].as_u64(), Some(0));
            } else {
                assert_eq!(slots, 31);
                assert_eq!(d["and60"].as_u64(), Some(8));
                assert_eq!(d["posepointer"].as_u64(), Some(0x65B0_30));
            }
            for r in rows {
                let a2 = r["racer"].as_u64().unwrap();
                if r["writes"].as_bool().unwrap() {
                    assert_ne!(name, "dialog");
                    assert_eq!(r["ret"].as_u64(), Some(0));
                    assert_eq!(r["f70_after"].as_u64(), Some(1));
                    assert_eq!(r["f78_after"].as_u64(), Some(a2));
                    assert_eq!(r["d08_after"].as_u64(), Some(0x661D98 + a2 * 0xAD4));
                    assert_eq!(r["d08_496_after"].as_u64(), Some(0));
                    assert_eq!(r["basis_match_count"].as_u64(), Some(31));
                    assert_eq!(r["pos_match_count"].as_u64(), Some(30));
                    assert_eq!(r["first_pose_pos_matches"].as_bool(), Some(true));
                    assert_eq!(r["first_pose_basis_matches"].as_bool(), Some(true));
                    writes += 1;
                } else {
                    assert_eq!(name, "dialog");
                    assert_eq!(r["ret"].as_u64(), Some(a2));
                    assert_eq!(r["f70_after"].as_u64(), Some(0));
                    assert_eq!(r["f78_after"].as_u64(), Some(0));
                    assert_eq!(r["d08_after"].as_u64(), Some(0));
                    skips += 1;
                }
            }
            found += 1;
        }
        assert_eq!(found, 7);
        assert_eq!(writes, 48);
        assert_eq!(skips, 8);
        // Concrete pairfinal a2=3: the live 0x661950 pose has the target's
        // position after the call (bits are stored little-endian u32 words).
        let example = &data["dumps"]["pairfinal"]["rows"][3]["first_pose_pos_bits"];
        let ex = example.as_array().unwrap();
        assert_eq!(ex[0].as_u64(), Some(0xC244_2CB7));
        assert_eq!(ex[1].as_u64(), Some(0x4057_1A0F));
        assert_eq!(ex[2].as_u64(), Some(0x420E_D820));
    }
}
