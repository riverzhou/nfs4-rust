//! Round 592 wave-1-F — dump-driven numeric alignment for `sub_509BE0`
//! @ 0x00509BE0 (1985 bytes, 3 callers: `sub_461320`, `sub_50DD60`,
//! `sub_522A70`).  No image metric is used anywhere in this module.
//!
//! Decompilation: `re/decompiled/all/00509BE0_sub_509BE0.c`, with the
//! callees `sub_5099C0` (corner set-up), `sub_509AB0`, `sub_5092F0` (mesh /
//! material quad writer), `sub_510A70` (descriptor list link) and the
//! descriptor consumer `sub_46AFA0` (0x0046AFA0, reached via
//! `sub_46C900` → `dword_687B98`, which `sub_46C820` selects with
//! `dword_8287C0 = 8`).
//!
//! Evidence sources (read-only, `build/` is git-ignored, so the observed
//! numbers are embedded below as constants with their address / field):
//! * `build/rdc/pairfinal.full.bin` + `.ranges.json` (tick 559, 877,256,704
//!   bytes, image base 0x400000).  VA→file offset = `offset + va - start`.
//!   Globals read there: 0x5B0950/0x5B0954 (projection h/v), 0x680F98/9C
//!   (screen centre), 0x680F78..0x680F84 (guard band), 0x680F94 (1.0f bits
//!   used as the `rhw_bits >= 0x3F800000` depth-clip threshold), 0x5BEC68
//!   (shadow colour), 0x5BEE58 (second-corner-set y shift), 0x5B0830/34
//!   (descriptor handler z linearisation), 0x59E21F (30.0 double), 0x8287C0
//!   (8), 0x8287C8 (1), 0x828FE8..0x829050 (view matrix + translation),
//!   0x661A60/0x661A88 (8 racers), racer+0x908 (distance), 0x661958[0]=0,
//!   0x661950[0]=0x65B030, *(float*)(0x65B030+84)=0.0.
//! * `docs/data/pairfinal_state.json` — `instances.racers[i].position`,
//!   `.body_extent_x/y/z` (same tick, same process as the full dump).
//! * `build/recon/agent_round311/journals/pairfinal/stream.bin` (frame 1455,
//!   7404 draws / 25404 Rvx) — draws 1706, 2274, 3042, 3976, 4804 are the
//!   five shadow quads (4 vertices, 6 indices, `stream.bin` layout
//!   `x,y,z,rhw,color,specular,u,v` little-endian).
//! * the pairfinal full dump's render arena
//!   (`dword_828FD0` = 0x053A1A10, `dword_828FD4` = 0x007FFF9C,
//!   `dword_828FD8` = 0x053DDCA0) contains the five *processed* descriptors
//!   + vertex blocks of the same tick at 0x053DD3C0/5A0/780/960/B40.
//!
//! What is verified here: the "quad/fallback shadow" branch of
//! `sub_509BE0` — the 30.0 distance gate, the box-corner view transform +
//! perspective projection (h/v, screen centre), the shadow colour, the
//! clip-flag byte and the descriptor handler's z linearisation / standard
//! uv fill.  Not verified here: the mesh token list, the material table
//! `dword_5E05B4[378*a4]`, and `sub_5092F0`'s own 3-quad projected-uv
//! shadow strips (journal draws 5636..5638, 6280..6282).  Those remain
//! `partial`.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// Constants read from build/rdc/pairfinal.full.bin (VA = file-mapped VA)
// ---------------------------------------------------------------------------

/// `flt_5B0950` = 0x44B4DA6E = 1446.825927734375 (also
/// `docs/data/pairfinal_state.json` `scalars["projection.h"]`).
pub const R592F_PROJ_H: f32 = f32::from_bits(0x44B4_DA6E);
/// `flt_5B0954` = 0xC4B4DA6E = -1446.825927734375 (`projection.v`).
pub const R592F_PROJ_V: f32 = f32::from_bits(0xC4B4_DA6E);
/// `flt_680F98` = 0x44F00000 = 1920.0 (screen centre x).
pub const R592F_SCREEN_CX: f32 = f32::from_bits(0x44F0_0000);
/// `flt_680F9C` = 0x447F0000 = 1020.0 (screen centre y).
pub const R592F_SCREEN_CY: f32 = f32::from_bits(0x447F_0000);
/// `dword_680F78` bits (0.0): guard-band min x.
pub const R592F_GUARD_X0_BITS: u32 = 0x0000_0000;
/// `dword_680F7C` bits (3840.0): guard-band max x.
pub const R592F_GUARD_X1_BITS: u32 = 0x4570_0000;
/// `dword_680F80` bits (120.0): guard-band min y.
pub const R592F_GUARD_Y0_BITS: u32 = 0x42F0_0000;
/// `dword_680F84` bits (2040.0): guard-band max y.
pub const R592F_GUARD_Y1_BITS: u32 = 0x44FF_0000;
/// `dword_680F94` = 0x3F800000 (1.0f): the depth-clip test is an integer
/// compare of the raw rhw bit pattern against this value.
pub const R592F_GUARD_INV_Z_BITS: u32 = 0x3F80_0000;
/// `dword_5BEC68` = 0x6FFFFFFF: every one of the four vertices gets this
/// diffuse colour at +16.
pub const R592F_SHADOW_COLOR: u32 = 0x6FFF_FFFF;
/// `flt_5BEE58` = 0x3D99999A = 0.07500000298023224: added to the y of the
/// second corner copy before the view transform (`sub_509BE0` line 83).
pub const R592F_Y_SHIFT: f32 = f32::from_bits(0x3D99_999A);
/// `flt_5B0830` = 0x3F4CCCCD = 0.8 (descriptor handler `z = a*(1-rhw)+b`).
pub const R592F_FADE_SCALE: f32 = f32::from_bits(0x3F4C_CCCD);
/// `flt_5B0834` = 0x3E4CCCCD = 0.2.
pub const R592F_FADE_BIAS: f32 = f32::from_bits(0x3E4C_CCCD);
/// `dbl_59E21F` = 30.0 (0x403E000000000000) — the distance gate multiplier.
pub const R592F_LOD_DISTANCE: f64 = 30.0;
/// Replacement for a zero camera-space z (`931135616` = 0x37800080 =
/// 1.5259022e-05), from the `sub_509BE0` asm at line 166 / sub_5092F0:158.
pub const R592F_Z_FLOOR_BITS: u32 = 0x3780_0080;
/// Location of the double in the binary (for the reader).
pub const R592F_DBL_59E21F_VA: u32 = 0x0059_E21F;

/// `dword_8287C0` (dump value 8 → bit 0 clear → the `sub_43C150` compare
/// path is taken, not the immediate `LABEL_23`).
pub const R592F_DWORD_8287C0: u32 = 8;
/// `dword_8287C8` (dump value 1 → `sub_510D30` dispatches via `sub_46C970` →
/// `sub_46C900` → descriptor table `dword_687B98`).
pub const R592F_DWORD_8287C8: u32 = 1;
/// `*(u32*)0x828FE8` = 0: `*a2 != 1`, so the compare decides the branch.
pub const R592F_CTX_MODE: u32 = 0;
/// `dword_661958[0]` in the pairfinal dump.
pub const R592F_DWORD_661958_0: u32 = 0;
/// `dword_661950[0]` in the pairfinal dump (fallback table entry).
pub const R592F_DWORD_661950_0: u32 = 0x0065_B030;
/// `*(float*)(0x65B030 + 84)` = 0.0 → `sub_43C150` returns 1.0.
pub const R592F_FLOAT_65B084: f32 = f32::from_bits(0);
/// `dword_661A60` = 8 racers in the pairfinal dump.
pub const R592F_RACER_COUNT_661A60: u32 = 8;
/// The descriptor flag word `*(u16*)(rec+6)` written by `sub_509BE0` (128 =
/// 0x80): the handler then fills the standard uv rectangle because bits 2
/// and 4 are clear.  `sub_5092F0` uses 130 = 0x82 (keeps its computed uv).
pub const R592F_QUAD_DESCRIPTOR_WORD: u16 = 128;
/// `sub_5092F0`'s descriptor flag word.
pub const R592F_MESH_DESCRIPTOR_WORD: u16 = 130;
/// `a5` parameter of `sub_509BE0` in `sub_50DD60` (`&unk_8AA360`).
pub const R592F_SHADOW_STATE_PTR: u32 = 0x008A_A360;

/// `dword_828FD0` — start of the per-frame render arena.
pub const R592F_ARENA_BASE: usize = 0x053A_1A10;
/// `dword_828FD4` — arena limit (bytes).
pub const R592F_ARENA_LIMIT: usize = 0x007F_FF9C;
/// `dword_828FD8` — arena cursor at the pairfinal snapshot.
pub const R592F_ARENA_CURSOR: usize = 0x053D_DCA0;
/// First (`racer 7`) shadow vertex block in the arena.
pub const R592F_ARENA_FIRST_VERTEX: usize = 0x053D_D340;
/// Dword at record+4 for the five shadow descriptors: low word 0 (quad
/// primitive) | 128 << 16 (descriptor word at +6).
pub const R592F_ARENA_QUAD_WORD4: u32 = 0x0080_0000;
/// Dword at record+24 for the five shadow descriptors (= `&unk_8AA360`).
pub const R592F_ARENA_QUAD_STATE_PTR: u32 = 0x008A_A360;
/// Dword at record+0 (next pointer) and record+28 for the five descriptors.
pub const R592F_ARENA_QUAD_NEXT: u32 = 0;

// ---------------------------------------------------------------------------
// Data read from docs/data/pairfinal_state.json (same tick as the dump)
// ---------------------------------------------------------------------------

/// `instances.racers[i].body_extent_x` (f32 bits from the JSON).
pub const R592F_RACER_EXTENT_X: [f32; 8] = [
    f32::from_bits(0x3F7F_FFFF),
    f32::from_bits(0x3F73_3332),
    f32::from_bits(0x3F80_1ED4),
    f32::from_bits(0x3F7F_FFFF),
    f32::from_bits(0x3F73_3333),
    f32::from_bits(0x3F66_6666),
    f32::from_bits(0x3F7F_FFFF),
    f32::from_bits(0x3F80_1ED4),
];
/// `instances.racers[i].body_extent_y`.
pub const R592F_RACER_EXTENT_Y: [f32; 8] = [
    f32::from_bits(0x3F21_0C51),
    f32::from_bits(0x3F0C_CCCD),
    f32::from_bits(0x3F22_8F5C),
    f32::from_bits(0x3F21_0C51),
    f32::from_bits(0x3F26_6666),
    f32::from_bits(0x3F35_2D5A),
    f32::from_bits(0x3F21_0C51),
    f32::from_bits(0x3F22_8F5C),
];
/// `instances.racers[i].body_extent_z`.
pub const R592F_RACER_EXTENT_Z: [f32; 8] = [
    f32::from_bits(0x400F_0A3D),
    f32::from_bits(0x4016_004B),
    f32::from_bits(0x4011_8A32),
    f32::from_bits(0x400F_0A3D),
    f32::from_bits(0x4012_4C1E),
    f32::from_bits(0x4018_F5C3),
    f32::from_bits(0x400F_0A3D),
    f32::from_bits(0x4011_8A32),
];
/// `instances.racers[i].position`.
pub const R592F_RACER_POSITION: [[f32; 3]; 8] = [
    [
        f32::from_bits(0xC2A1_9404),
        f32::from_bits(0x4104_9BF5),
        f32::from_bits(0x4281_E6C1),
    ],
    [
        f32::from_bits(0xC28E_250D),
        f32::from_bits(0x40CA_6F5E),
        f32::from_bits(0x424F_348E),
    ],
    [
        f32::from_bits(0xC265_9A62),
        f32::from_bits(0x409A_E14F),
        f32::from_bits(0x423F_8271),
    ],
    [
        f32::from_bits(0xC244_2CB7),
        f32::from_bits(0x4057_1A0F),
        f32::from_bits(0x420E_D820),
    ],
    [
        f32::from_bits(0xC20B_E6BD),
        f32::from_bits(0x4011_496F),
        f32::from_bits(0x41FB_3BBD),
    ],
    [
        f32::from_bits(0xC1DA_7B90),
        f32::from_bits(0x3FCE_13D7),
        f32::from_bits(0x419A_F0D3),
    ],
    [
        f32::from_bits(0xC154_0F74),
        f32::from_bits(0x3F77_04F0),
        f32::from_bits(0x416B_5DF9),
    ],
    [
        f32::from_bits(0xC0A7_D2C7),
        f32::from_bits(0x3F19_A3F4),
        f32::from_bits(0x3FF4_4257),
    ],
];

/// `*(float*)(racer[i] + 0x908)` = `v90[578]` of `sub_509BE0` /
/// `v60[578]` of `sub_50DD60`.  Read from pairfinal.full.bin through
/// `dword_661A88[i]`; it is the camera distance used by the 30.0 gate.
pub const R592F_PAIRFINAL_DISTANCE_578: [f32; 8] = [
    f32::from_bits(0x0000_0000),
    f32::from_bits(0x4167_87FB),
    f32::from_bits(0x41DF_69A7),
    f32::from_bits(0x4227_9E2C),
    f32::from_bits(0x425F_6878),
    f32::from_bits(0x428A_309F),
    f32::from_bits(0x42A6_5C6C),
    f32::from_bits(0x42C2_375A),
];

/// View translation `ctx[14..17]` at VA 0x828FE8 (the `v95 + 14` floats that
/// `sub_509BE0` adds after the 3x3 multiply).
pub const R592F_VIEW_T: [f32; 3] = [
    f32::from_bits(0x40A8_04F3),
    f32::from_bits(0x408A_BE6D),
    f32::from_bits(0x42CD_041D),
];

/// View rotation `ctx[17..26]` at VA 0x828FE8 (row-vector * this matrix,
/// as in `sub_509BE0` asm lines 109-147: out0 = x*m0 + y*m3 + z*m6 …).
pub const R592F_VIEW_M: [f32; 9] = [
    f32::from_bits(0xBF16_1377),
    f32::from_bits(0x3DD1_4000),
    f32::from_bits(0x3F4D_B800),
    f32::from_bits(0x34C8_0000),
    f32::from_bits(0x3F7D_F200),
    f32::from_bits(0xBE01_3000),
    f32::from_bits(0xBF4F_5E14),
    f32::from_bits(0xBD97_7000),
    f32::from_bits(0xBF14_E200),
];

// ---------------------------------------------------------------------------
// Observed vertices (raw 32-byte Rvx words; little-endian)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R592fVertex {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub rhw: f32,
    pub color: u32,
    pub specular: u32,
    pub u: f32,
    pub v: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R592fQuad {
    /// draw index in `build/recon/agent_round311/journals/pairfinal/stream.bin`
    pub draw: u32,
    /// racer index (0..7) that the unprojected footprint matches
    pub racer: u32,
    pub vertices: [R592fVertex; 4],
}

/// Five white quads of `pairfinal` journal frame 1455.  All four vertices
/// carry `color = 0x6fffffff`, `specular & 0xff == 0` (clip flag) and the
/// standard (0,0)(1,0)(1,1)(0,1) uv set written by the descriptor handler.
/// Vertices are **post-handler** (z already linearised from rhw).
pub const R592F_PAIRFINAL_SHADOW_QUADS: [R592fQuad; 5] = [
    // pairfinal journal stream.bin draw 1706 -> racer 7
    R592fQuad {
        draw: 1706,
        racer: 7,
        vertices: [
            R592fVertex {
                x: f32::from_bits(0x44FAE3E1),
                y: f32::from_bits(0x4470EBCF),
                z: f32::from_bits(0x3F7DEB25),
                rhw: f32::from_bits(0x3C26848F),
                color: 0x6FFFFFFF,
                specular: 0x053DCE00,
                u: f32::from_bits(0x00000000),
                v: f32::from_bits(0x00000000),
            },
            R592fVertex {
                x: f32::from_bits(0x44FE93F9),
                y: f32::from_bits(0x4470F263),
                z: f32::from_bits(0x3F7DEAB3),
                rhw: f32::from_bits(0x3C26A7EE),
                color: 0x6FFFFFFF,
                specular: 0x3F800000,
                u: f32::from_bits(0x3F800000),
                v: f32::from_bits(0x00000000),
            },
            R592fVertex {
                x: f32::from_bits(0x44FEEB62),
                y: f32::from_bits(0x447248FE),
                z: f32::from_bits(0x3F7DD10A),
                rhw: f32::from_bits(0x3C2EACFC),
                color: 0x6FFFFFFF,
                specular: 0x053DCE00,
                u: f32::from_bits(0x3F800000),
                v: f32::from_bits(0x3F800000),
            },
            R592fVertex {
                x: f32::from_bits(0x44FB0DD3),
                y: f32::from_bits(0x447241CC),
                z: f32::from_bits(0x3F7DD186),
                rhw: f32::from_bits(0x3C2E8622),
                color: 0x6FFFFFFF,
                specular: 0x3F800000,
                u: f32::from_bits(0x00000000),
                v: f32::from_bits(0x3F800000),
            },
        ],
    },
    // pairfinal journal stream.bin draw 2274 -> racer 6
    R592fQuad {
        draw: 2274,
        racer: 6,
        vertices: [
            R592fVertex {
                x: f32::from_bits(0x44F03A5B),
                y: f32::from_bits(0x4474CCEB),
                z: f32::from_bits(0x3F7D9076),
                rhw: f32::from_bits(0x3C42DB47),
                color: 0x6FFFFFFF,
                specular: 0x3F800000,
                u: f32::from_bits(0x00000000),
                v: f32::from_bits(0x00000000),
            },
            R592fVertex {
                x: f32::from_bits(0x44F487A5),
                y: f32::from_bits(0x4474D546),
                z: f32::from_bits(0x3F7D8FE4),
                rhw: f32::from_bits(0x3C4308D6),
                color: 0x6FFFFFFF,
                specular: 0x053DD000,
                u: f32::from_bits(0x3F800000),
                v: f32::from_bits(0x00000000),
            },
            R592fVertex {
                x: f32::from_bits(0x44F463EA),
                y: f32::from_bits(0x447631E2),
                z: f32::from_bits(0x3F7D6D03),
                rhw: f32::from_bits(0x3C4DEEFF),
                color: 0x6FFFFFFF,
                specular: 0x3F800000,
                u: f32::from_bits(0x3F800000),
                v: f32::from_bits(0x3F800000),
            },
            R592fVertex {
                x: f32::from_bits(0x44EFD92D),
                y: f32::from_bits(0x447628B9),
                z: f32::from_bits(0x3F7D6DA6),
                rhw: f32::from_bits(0x3C4DBC37),
                color: 0x6FFFFFFF,
                specular: 0x053DD000,
                u: f32::from_bits(0x00000000),
                v: f32::from_bits(0x3F800000),
            },
        ],
    },
    // pairfinal journal stream.bin draw 3042 -> racer 5
    R592fQuad {
        draw: 3042,
        racer: 5,
        vertices: [
            R592fVertex {
                x: f32::from_bits(0x44FC308A),
                y: f32::from_bits(0x4479168A),
                z: f32::from_bits(0x3F7D15C2),
                rhw: f32::from_bits(0x3C693364),
                color: 0x6FFFFFFF,
                specular: 0x3F800000,
                u: f32::from_bits(0x00000000),
                v: f32::from_bits(0x00000000),
            },
            R592fVertex {
                x: f32::from_bits(0x45006A74),
                y: f32::from_bits(0x44791D35),
                z: f32::from_bits(0x3F7D1546),
                rhw: f32::from_bits(0x3C695A31),
                color: 0x6FFFFFFF,
                specular: 0x053DD200,
                u: f32::from_bits(0x3F800000),
                v: f32::from_bits(0x00000000),
            },
            R592fVertex {
                x: f32::from_bits(0x4500DC2A),
                y: f32::from_bits(0x447A9EF3),
                z: f32::from_bits(0x3F7CDEE7),
                rhw: f32::from_bits(0x3C7A57BE),
                color: 0x6FFFFFFF,
                specular: 0x3F800000,
                u: f32::from_bits(0x3F800000),
                v: f32::from_bits(0x3F800000),
            },
            R592fVertex {
                x: f32::from_bits(0x44FCBD57),
                y: f32::from_bits(0x447A9787),
                z: f32::from_bits(0x3F7CDF76),
                rhw: f32::from_bits(0x3C7A2B15),
                color: 0x6FFFFFFF,
                specular: 0x053DD300,
                u: f32::from_bits(0x00000000),
                v: f32::from_bits(0x3F800000),
            },
        ],
    },
    // pairfinal journal stream.bin draw 3976 -> racer 4
    R592fQuad {
        draw: 3976,
        racer: 4,
        vertices: [
            R592fVertex {
                x: f32::from_bits(0x44EDDA21),
                y: f32::from_bits(0x447E197F),
                z: f32::from_bits(0x3F7C5F1F),
                rhw: f32::from_bits(0x3C91231C),
                color: 0x6FFFFFFF,
                specular: 0x3F800000,
                u: f32::from_bits(0x00000000),
                v: f32::from_bits(0x00000000),
            },
            R592fVertex {
                x: f32::from_bits(0x44F3F0A7),
                y: f32::from_bits(0x447E2020),
                z: f32::from_bits(0x3F7C5EB4),
                rhw: f32::from_bits(0x3C9133EC),
                color: 0x6FFFFFFF,
                specular: 0x053DD200,
                u: f32::from_bits(0x3F800000),
                v: f32::from_bits(0x00000000),
            },
            R592fVertex {
                x: f32::from_bits(0x44F4122F),
                y: f32::from_bits(0x447FC095),
                z: f32::from_bits(0x3F7C0CE6),
                rhw: f32::from_bits(0x3C9DFBFB),
                color: 0x6FFFFFFF,
                specular: 0x3F800000,
                u: f32::from_bits(0x3F800000),
                v: f32::from_bits(0x3F800000),
            },
            R592fVertex {
                x: f32::from_bits(0x44ED7286),
                y: f32::from_bits(0x447FB92A),
                z: f32::from_bits(0x3F7C0D66),
                rhw: f32::from_bits(0x3C9DE815),
                color: 0x6FFFFFFF,
                specular: 0x053DD500,
                u: f32::from_bits(0x00000000),
                v: f32::from_bits(0x3F800000),
            },
        ],
    },
    // pairfinal journal stream.bin draw 4804 -> racer 3
    R592fQuad {
        draw: 4804,
        racer: 3,
        vertices: [
            R592fVertex {
                x: f32::from_bits(0x4500CB8A),
                y: f32::from_bits(0x4481C53F),
                z: f32::from_bits(0x3F7B2EEE),
                rhw: f32::from_bits(0x3CC0AADE),
                color: 0x6FFFFFFF,
                specular: 0x3FF9EF00,
                u: f32::from_bits(0x00000000),
                v: f32::from_bits(0x00000000),
            },
            R592fVertex {
                x: f32::from_bits(0x45050C82),
                y: f32::from_bits(0x4481C5FA),
                z: f32::from_bits(0x3F7B2ED5),
                rhw: f32::from_bits(0x3CC0AEC1),
                color: 0x6FFFFFFF,
                specular: 0xC10A8800,
                u: f32::from_bits(0x3F800000),
                v: f32::from_bits(0x00000000),
            },
            R592fVertex {
                x: f32::from_bits(0x4506901C),
                y: f32::from_bits(0x4482C1F8),
                z: f32::from_bits(0x3F7A9E0E),
                rhw: f32::from_bits(0x3CD74DE8),
                color: 0x6FFFFFFF,
                specular: 0x3FF9EF00,
                u: f32::from_bits(0x3F800000),
                v: f32::from_bits(0x3F800000),
            },
            R592fVertex {
                x: f32::from_bits(0x4501CF45),
                y: f32::from_bits(0x4482C121),
                z: f32::from_bits(0x3F7A9E2D),
                rhw: f32::from_bits(0x3CD7490B),
                color: 0x6FFFFFFF,
                specular: 0x053DD700,
                u: f32::from_bits(0x00000000),
                v: f32::from_bits(0x3F800000),
            },
        ],
    },
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R592fArenaQuad {
    /// descriptor address in `build/rdc/pairfinal.full.bin`
    pub record_va: u32,
    /// first vertex address (record is at vertex + 0x80)
    pub vertex_va: u32,
    pub racer: u32,
    pub vertices: [R592fVertex; 4],
}

/// Five descriptors + vertex blocks found in the pairfinal render arena.
/// Each record is `[next=0, low16=0 (quad), high16=128, v0..v3,
/// state=0x8AA360, 0]`; its vertices are already processed by `sub_46AFA0`
/// (z linearised, standard uv filled).
pub const R592F_ARENA_SHADOW_QUADS: [R592fArenaQuad; 5] = [
    // pairfinal.full.bin arena record 0x053DD3C0 -> vertices 0x053DD340..
    R592fArenaQuad {
        record_va: 0x053DD3C0,
        vertex_va: 0x053DD340,
        racer: 7,
        vertices: [
            R592fVertex {
                x: f32::from_bits(0x44FA1C17),
                y: f32::from_bits(0x44709469),
                z: f32::from_bits(0x3F7DF0C7),
                rhw: f32::from_bits(0x3C24C1CD),
                color: 0x6FFFFFFF,
                specular: 0x053DD000,
                u: f32::from_bits(0x00000000),
                v: f32::from_bits(0x00000000),
            },
            R592fVertex {
                x: f32::from_bits(0x44FDB4E0),
                y: f32::from_bits(0x4470879A),
                z: f32::from_bits(0x3F7DF1CA),
                rhw: f32::from_bits(0x3C2470ED),
                color: 0x6FFFFFFF,
                specular: 0x3F800000,
                u: f32::from_bits(0x3F800000),
                v: f32::from_bits(0x00000000),
            },
            R592fVertex {
                x: f32::from_bits(0x44FF2F3C),
                y: f32::from_bits(0x4471D344),
                z: f32::from_bits(0x3F7DD8EB),
                rhw: f32::from_bits(0x3C2C3693),
                color: 0x6FFFFFFF,
                specular: 0x053DD200,
                u: f32::from_bits(0x3F800000),
                v: f32::from_bits(0x3F800000),
            },
            R592fVertex {
                x: f32::from_bits(0x44FB6B9A),
                y: f32::from_bits(0x4471E15A),
                z: f32::from_bits(0x3F7DD7CF),
                rhw: f32::from_bits(0x3C2C8F48),
                color: 0x6FFFFFFF,
                specular: 0x3F800000,
                u: f32::from_bits(0x00000000),
                v: f32::from_bits(0x3F800000),
            },
        ],
    },
    // pairfinal.full.bin arena record 0x053DD5A0 -> vertices 0x053DD520..
    R592fArenaQuad {
        record_va: 0x053DD5A0,
        vertex_va: 0x053DD520,
        racer: 6,
        vertices: [
            R592fVertex {
                x: f32::from_bits(0x44F08883),
                y: f32::from_bits(0x44744F49),
                z: f32::from_bits(0x3F7D9BE9),
                rhw: f32::from_bits(0x3C3F474C),
                color: 0x6FFFFFFF,
                specular: 0x053DD400,
                u: f32::from_bits(0x00000000),
                v: f32::from_bits(0x00000000),
            },
            R592fVertex {
                x: f32::from_bits(0x44F4C106),
                y: f32::from_bits(0x44745AA9),
                z: f32::from_bits(0x3F7D9B08),
                rhw: f32::from_bits(0x3C3F8D8D),
                color: 0x6FFFFFFF,
                specular: 0x0050A300,
                u: f32::from_bits(0x3F800000),
                v: f32::from_bits(0x00000000),
            },
            R592fVertex {
                x: f32::from_bits(0x44F46623),
                y: f32::from_bits(0x4475A96E),
                z: f32::from_bits(0x3F7D7976),
                rhw: f32::from_bits(0x3C4A0B05),
                color: 0x6FFFFFFF,
                specular: 0xC1017300,
                u: f32::from_bits(0x3F800000),
                v: f32::from_bits(0x3F800000),
            },
            R592fVertex {
                x: f32::from_bits(0x44EFF2AD),
                y: f32::from_bits(0x44759CED),
                z: f32::from_bits(0x3F7D7A71),
                rhw: f32::from_bits(0x3C49BCDF),
                color: 0x6FFFFFFF,
                specular: 0x3FDE0400,
                u: f32::from_bits(0x00000000),
                v: f32::from_bits(0x3F800000),
            },
        ],
    },
    // pairfinal.full.bin arena record 0x053DD780 -> vertices 0x053DD700..
    R592fArenaQuad {
        record_va: 0x053DD780,
        vertex_va: 0x053DD700,
        racer: 5,
        vertices: [
            R592fVertex {
                x: f32::from_bits(0x44FB271E),
                y: f32::from_bits(0x4478AC9F),
                z: f32::from_bits(0x3F7D232D),
                rhw: f32::from_bits(0x3C65021D),
                color: 0x6FFFFFFF,
                specular: 0x053DD600,
                u: f32::from_bits(0x00000000),
                v: f32::from_bits(0x00000000),
            },
            R592fVertex {
                x: f32::from_bits(0x44FFA170),
                y: f32::from_bits(0x4478A14B),
                z: f32::from_bits(0x3F7D2536),
                rhw: f32::from_bits(0x3C645F33),
                color: 0x6FFFFFFF,
                specular: 0x0050A300,
                u: f32::from_bits(0x3F800000),
                v: f32::from_bits(0x00000000),
            },
            R592fVertex {
                x: f32::from_bits(0x450114C7),
                y: f32::from_bits(0x447A104F),
                z: f32::from_bits(0x3F7CF18B),
                rhw: f32::from_bits(0x3C74848C),
                color: 0x6FFFFFFF,
                specular: 0xC1809700,
                u: f32::from_bits(0x3F800000),
                v: f32::from_bits(0x3F800000),
            },
            R592fVertex {
                x: f32::from_bits(0x44FD5FE2),
                y: f32::from_bits(0x447A1D89),
                z: f32::from_bits(0x3F7CEF36),
                rhw: f32::from_bits(0x3C753F5A),
                color: 0x6FFFFFFF,
                specular: 0x41671000,
                u: f32::from_bits(0x00000000),
                v: f32::from_bits(0x3F800000),
            },
        ],
    },
    // pairfinal.full.bin arena record 0x053DD960 -> vertices 0x053DD8E0..
    R592fArenaQuad {
        record_va: 0x053DD960,
        vertex_va: 0x053DD8E0,
        racer: 4,
        vertices: [
            R592fVertex {
                x: f32::from_bits(0x44EE6835),
                y: f32::from_bits(0x447D7409),
                z: f32::from_bits(0x3F7C7E02),
                rhw: f32::from_bits(0x3C8C4FB1),
                color: 0x6FFFFFFF,
                specular: 0x053DD800,
                u: f32::from_bits(0x00000000),
                v: f32::from_bits(0x00000000),
            },
            R592fVertex {
                x: f32::from_bits(0x44F44A88),
                y: f32::from_bits(0x447D7FB9),
                z: f32::from_bits(0x3F7C7C92),
                rhw: f32::from_bits(0x3C8C893F),
                color: 0x6FFFFFFF,
                specular: 0x0050A300,
                u: f32::from_bits(0x3F800000),
                v: f32::from_bits(0x00000000),
            },
            R592fVertex {
                x: f32::from_bits(0x44F3E63F),
                y: f32::from_bits(0x447F0328),
                z: f32::from_bits(0x3F7C3040),
                rhw: f32::from_bits(0x3C987605),
                color: 0x6FFFFFFF,
                specular: 0xC1F23D00,
                u: f32::from_bits(0x3F800000),
                v: f32::from_bits(0x3F800000),
            },
            R592fVertex {
                x: f32::from_bits(0x44ED8481),
                y: f32::from_bits(0x447EF5CE),
                z: f32::from_bits(0x3F7C31F2),
                rhw: f32::from_bits(0x3C98324A),
                color: 0x6FFFFFFF,
                specular: 0x41992900,
                u: f32::from_bits(0x00000000),
                v: f32::from_bits(0x3F800000),
            },
        ],
    },
    // pairfinal.full.bin arena record 0x053DDB40 -> vertices 0x053DDAC0..
    R592fArenaQuad {
        record_va: 0x053DDB40,
        vertex_va: 0x053DDAC0,
        racer: 3,
        vertices: [
            R592fVertex {
                x: f32::from_bits(0x44FF4E44),
                y: f32::from_bits(0x4481739A),
                z: f32::from_bits(0x3F7B5BEE),
                rhw: f32::from_bits(0x3CB9A2B2),
                color: 0x6FFFFFFF,
                specular: 0x053DD900,
                u: f32::from_bits(0x00000000),
                v: f32::from_bits(0x00000000),
            },
            R592fVertex {
                x: f32::from_bits(0x45039E1D),
                y: f32::from_bits(0x44816551),
                z: f32::from_bits(0x3F7B6450),
                rhw: f32::from_bits(0x3CB8538F),
                color: 0x6FFFFFFF,
                specular: 0x0050A300,
                u: f32::from_bits(0x3F800000),
                v: f32::from_bits(0x00000000),
            },
            R592fVertex {
                x: f32::from_bits(0x450677C1),
                y: f32::from_bits(0x44824765),
                z: f32::from_bits(0x3F7AE249),
                rhw: f32::from_bits(0x3CCCA4A3),
                color: 0x6FFFFFFF,
                specular: 0xC217C800,
                u: f32::from_bits(0x3F800000),
                v: f32::from_bits(0x3F800000),
            },
            R592fVertex {
                x: f32::from_bits(0x450215C6),
                y: f32::from_bits(0x4482590D),
                z: f32::from_bits(0x3F7AD7F3),
                rhw: f32::from_bits(0x3CCE420C),
                color: 0x6FFFFFFF,
                specular: 0x41F99D00,
                u: f32::from_bits(0x00000000),
                v: f32::from_bits(0x3F800000),
            },
        ],
    },
];

// ---------------------------------------------------------------------------
// Pure functions mirroring 0x00509BE0 / 0x0043C150 / 0x0046AFA0
// ---------------------------------------------------------------------------

/// `sub_43C150(a2)` in the gate at `sub_509BE0` lines 60-68.
///
/// `mode` is `a2[0]`; when non-zero the function returns 1.0.  Otherwise the
/// second dword indexes `dword_661958` (primary) and `dword_661950`
/// (fallback); the float at `+84` is returned unless its absolute bits are
/// zero, in which case the function returns 1.0 as well.
///
/// pairfinal: mode=0, index=0, primary=0 (so fallback 0x65B030 is used),
/// `*(float*)(0x65B030+84) = 0.0` → returns 1.0.
pub fn r592f_camera_scale(mode: u32, primary: Option<f32>, fallback: Option<f32>) -> f32 {
    if mode != 0 {
        return 1.0;
    }
    match primary.or(fallback) {
        Some(v) if (v.to_bits() & 0x7fff_ffff) != 0 => v,
        _ => 1.0,
    }
}

/// The `LABEL_23` (quad / shadow) block is entered when
/// `arg0 >= 30.0 * sub_43C150(a2)` (or `a2[0] == 1`, false in the dump).
/// `p578` is `[racer + 0x908]`.
pub fn r592f_take_quad_path(p578: f32, camera_scale: f32) -> bool {
    (p578 as f64) >= R592F_LOD_DISTANCE * (camera_scale as f64)
}

/// Clip / guard flag byte written at vertex+20 (`sub_509BE0` lines 204-232).
///
/// The three comparisons are integer compares of the float bit patterns:
/// `rhw_bits` against `dword_680F94` (0x3F800000), `y` bits against
/// `dword_680F80/84`, `x` bits against `dword_680F78/7C`.  Returns OR of
/// 1 (x below), 2 (x above), 4 (y above), 8 (y below), 16 (depth).
pub fn r592f_clip_flag(x: f32, y: f32, rhw_bits: u32) -> u8 {
    let rhw_i = rhw_bits as i32;
    if rhw_i < 0 || rhw_i >= R592F_GUARD_INV_Z_BITS as i32 {
        return 16;
    }
    let mut flag = 0u8;
    let y_i = y.to_bits() as i32;
    if y_i < 0 || y_i < R592F_GUARD_Y0_BITS as i32 {
        flag = 8;
    } else if y_i > R592F_GUARD_Y1_BITS as i32 {
        flag = 4;
    }
    let x_i = x.to_bits() as i32;
    if x_i < 0 || x_i < R592F_GUARD_X0_BITS as i32 {
        flag |= 1;
    } else if x_i > R592F_GUARD_X1_BITS as i32 {
        flag |= 2;
    }
    flag
}

/// View transform of one corner: `cam = world(row) * M + T`, matching the
/// x87 order of `sub_509BE0` lines 109-165 (out0 = x*m0 + y*m3 + z*m6 + t0).
pub fn r592f_view_transform(m: &[f32; 9], t: &[f32; 3], p: [f32; 3]) -> [f32; 3] {
    [
        (p[0] * m[0] + p[1] * m[3] + p[2] * m[6]) + t[0],
        (p[0] * m[1] + p[1] * m[4] + p[2] * m[7]) + t[1],
        (p[0] * m[2] + p[1] * m[5] + p[2] * m[8]) + t[2],
    ]
}

/// One projected raw vertex as written by the loop at lines 166-203:
/// `x = h*rhw*xcam + 1920`, `y = v*rhw*ycam + 1020`, `z = zcam`,
/// `rhw = 1/zcam`; a zero camera-space z becomes `0x37800080`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R592fProjected {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub rhw: f32,
}

pub fn r592f_project(cam: [f32; 3], h: f32, v: f32, cx: f32, cy: f32) -> R592fProjected {
    let z = if cam[2].to_bits() & 0x7fff_ffff == 0 {
        f32::from_bits(R592F_Z_FLOOR_BITS)
    } else {
        cam[2]
    };
    let rhw = 1.0 / z;
    R592fProjected {
        x: h * rhw * cam[0] + cx,
        y: v * rhw * cam[1] + cy,
        z,
        rhw,
    }
}

/// Inverse of [`r592f_view_transform`] + [`r592f_project`] for a finite
/// non-zero rhw.  Used only to unproject the dump-observed screen vertices
/// back to world space.
///
/// The dumped basis is not exactly orthonormal (vector norms
/// 0.999909 / 0.999960 / 0.999950, determinant 0.9998183), so simply
/// transposing it leaves a ~1e-4 relative error (observed forward round
/// trip up to 0.11 px).  Solving the 3x3 system exactly with the cofactor
/// inverse makes the round trip numerical only.
pub fn r592f_unproject(sx: f32, sy: f32, rhw: f32, m: &[f32; 9], t: &[f32; 3]) -> [f32; 3] {
    let zcam = 1.0 / rhw as f64;
    let cam = [
        (sx as f64 - R592F_SCREEN_CX as f64) * zcam / R592F_PROJ_H as f64,
        (sy as f64 - R592F_SCREEN_CY as f64) * zcam / R592F_PROJ_V as f64,
        zcam,
    ];
    let d = [
        cam[0] - t[0] as f64,
        cam[1] - t[1] as f64,
        cam[2] - t[2] as f64,
    ];
    // cam_i = sum_j A[i][j] * world_j; the rows of A are the basis vectors.
    let a = [
        [m[0] as f64, m[3] as f64, m[6] as f64],
        [m[1] as f64, m[4] as f64, m[7] as f64],
        [m[2] as f64, m[5] as f64, m[8] as f64],
    ];
    let c00 = a[1][1] * a[2][2] - a[1][2] * a[2][1];
    let c01 = -(a[1][0] * a[2][2] - a[1][2] * a[2][0]);
    let c02 = a[1][0] * a[2][1] - a[1][1] * a[2][0];
    let c10 = -(a[0][1] * a[2][2] - a[0][2] * a[2][1]);
    let c11 = a[0][0] * a[2][2] - a[0][2] * a[2][0];
    let c12 = -(a[0][0] * a[2][1] - a[0][1] * a[2][0]);
    let c20 = a[0][1] * a[1][2] - a[0][2] * a[1][1];
    let c21 = -(a[0][0] * a[1][2] - a[0][2] * a[1][0]);
    let c22 = a[0][0] * a[1][1] - a[0][1] * a[1][0];
    let det = a[0][0] * c00 + a[0][1] * c01 + a[0][2] * c02;
    [
        ((c00 * d[0] + c10 * d[1] + c20 * d[2]) / det) as f32,
        ((c01 * d[0] + c11 * d[1] + c21 * d[2]) / det) as f32,
        ((c02 * d[0] + c12 * d[1] + c22 * d[2]) / det) as f32,
    ]
}

/// Descriptor handler `sub_46AFA0` lines 132-146: the vertex z field is
/// rewritten as `(1.0 - rhw) * 0.8 + 0.2` before the draw.  The journal and
/// the arena both contain the rewritten value.
pub fn r592f_linearise_z(rhw: f32) -> f32 {
    (1.0 - rhw) * R592F_FADE_SCALE + R592F_FADE_BIAS
}

/// `sub_46AFA0` lines 93-103: with descriptor word 128 (bit 4 and bit 2
/// clear) the handler overwrites the stale uv bytes with the standard
/// rectangle.  With word 130 (bit 2 set, `sub_5092F0`) it keeps the values
/// computed by the emitter.
pub fn r592f_standard_uv_applies(descriptor_word: u16) -> bool {
    (descriptor_word & 4) == 0 && (descriptor_word & 2) == 0
}

/// The standard uv rectangle, in the order the descriptor stores the four
/// vertex pointers (v10[8..15] = u0,v0,u1,v1,...).
pub fn r592f_standard_uv() -> [[f32; 2]; 4] {
    [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]
}

/// Copy of the four world corners with `flt_5BEE58` (0.075) added to every
/// y — the second corner set built by `sub_509BE0` lines 78-88 and the one
/// fed to the view transform.
pub fn r592f_shift_quad_y(corners: &[[f32; 3]; 4], dy: f32) -> [[f32; 3]; 4] {
    let mut out = *corners;
    for c in out.iter_mut() {
        c[1] += dy;
    }
    out
}

/// The two bump-allocations of `sub_509BE0` lines 89-96: first
/// `align32(cursor + 159)` for the four vertices, then
/// `align32(first + 163)` for the descriptor.  Both must stay within
/// `base + limit` (unsigned difference, as in the asm); failure returns
/// `None` (the `sub_4010E0` error path).
pub fn r592f_reserve_next(cursor: usize, base: usize, limit: usize) -> Option<usize> {
    let first = cursor.wrapping_add(159) & !0x1f;
    if first.wrapping_sub(base) > limit {
        return None;
    }
    let second = first.wrapping_add(163) & !0x1f;
    if second.wrapping_sub(base) > limit {
        return None;
    }
    Some(second)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dist(a: [f32; 3], b: [f32; 3]) -> f64 {
        let dx = a[0] as f64 - b[0] as f64;
        let dy = a[1] as f64 - b[1] as f64;
        let dz = a[2] as f64 - b[2] as f64;
        (dx * dx + dy * dy + dz * dz).sqrt()
    }

    fn dot(a: [f32; 3], b: [f32; 3]) -> f64 {
        a[0] as f64 * b[0] as f64 + a[1] as f64 * b[1] as f64 + a[2] as f64 * b[2] as f64
    }

    fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
    }

    /// Unproject a quad's four dumped vertices and return world corners.
    fn world_corners(vs: &[R592fVertex; 4]) -> [[f32; 3]; 4] {
        let mut out = [[0.0f32; 3]; 4];
        for (k, v) in vs.iter().enumerate() {
            out[k] = r592f_unproject(v.x, v.y, v.rhw, &R592F_VIEW_M, &R592F_VIEW_T);
        }
        out
    }

    fn check_footprint(q: &[R592fVertex; 4], racer: u32) -> [[f32; 3]; 4] {
        let w = world_corners(q);
        let e01 = dist(w[0], w[1]);
        let e23 = dist(w[2], w[3]);
        let e03 = dist(w[0], w[3]);
        let e12 = dist(w[1], w[2]);
        let i = racer as usize;
        let ex = 2.0 * R592F_RACER_EXTENT_X[i] as f64;
        let ez = 2.0 * R592F_RACER_EXTENT_Z[i] as f64;
        assert!(
            (e01 - ex).abs() < 2e-3,
            "racer {racer}: width {e01} vs 2*body_extent_x {ex}"
        );
        assert!((e23 - ex).abs() < 2e-3);
        assert!(
            (e03 - ez).abs() < 2e-3,
            "racer {racer}: length {e03} vs 2*body_extent_z {ez}"
        );
        assert!((e12 - ez).abs() < 2e-3);
        // the footprint is a rectangle
        assert!(dot(sub(w[1], w[0]), sub(w[3], w[0])).abs() < 0.05);
        assert!(dot(sub(w[2], w[1]), sub(w[0], w[1])).abs() < 0.05);
        w
    }

    fn centre(w: &[[f32; 3]; 4]) -> [f32; 3] {
        let mut c = [0.0f32; 3];
        for p in w.iter() {
            for k in 0..3 {
                c[k] += p[k] / 4.0;
            }
        }
        c
    }

    #[test]
    fn round592f_sub_509be0_gate_selects_five_shadow_quads_from_pairfinal_state() {
        assert_eq!(R592F_DWORD_8287C0, 8);
        assert_eq!(R592F_DWORD_8287C0 & 1, 0);
        assert_eq!(R592F_DWORD_8287C8, 1);
        assert_eq!(R592F_CTX_MODE, 0);
        assert_eq!(R592F_DWORD_661958_0, 0);
        assert_eq!(R592F_DWORD_661950_0, 0x0065_B030);
        assert_eq!(R592F_FLOAT_65B084.to_bits(), 0);
        assert_eq!(R592F_RACER_COUNT_661A60, 8);
        assert_eq!(R592F_DBL_59E21F_VA, 0x0059_E21F);

        // sub_43C150: mode 0 → index 0 → primary 0 so fallback 0x65B030 →
        // *(float*)(0x65B030+84)==0.0 → 1.0.  Threshold = 30.0.
        let scale = r592f_camera_scale(R592F_CTX_MODE, None, Some(R592F_FLOAT_65B084));
        assert_eq!(scale, 1.0);
        let threshold = R592F_LOD_DISTANCE * scale as f64;
        assert_eq!(threshold, 30.0);

        let selected: Vec<u32> = R592F_PAIRFINAL_DISTANCE_578
            .iter()
            .enumerate()
            .filter(|(_, d)| r592f_take_quad_path(**d, scale))
            .map(|(i, _)| i as u32)
            .collect();
        assert_eq!(selected, vec![3, 4, 5, 6, 7]);
        assert_eq!(selected.len(), 5);

        // the journal has exactly five such quad draws; they are issued in
        // reverse distance order (racers 7,6,5,4,3).
        let journal_racers: Vec<u32> = R592F_PAIRFINAL_SHADOW_QUADS
            .iter()
            .map(|q| q.racer)
            .collect();
        let mut rev = selected.clone();
        rev.reverse();
        assert_eq!(journal_racers, rev);
        assert_eq!(R592F_PAIRFINAL_SHADOW_QUADS.len(), 5);

        // the three near racers (0,1,2) take the 3D / material branch.
        assert_eq!(
            R592F_PAIRFINAL_DISTANCE_578
                .iter()
                .filter(|d| !r592f_take_quad_path(**d, scale))
                .count(),
            3
        );
        assert!(R592F_PAIRFINAL_DISTANCE_578[2] < 30.0);
        assert!(R592F_PAIRFINAL_DISTANCE_578[3] >= 30.0);
    }

    #[test]
    fn round592f_sub_509be0_projection_reproduces_five_journal_shadow_quads() {
        let standard = r592f_standard_uv();
        for q in R592F_PAIRFINAL_SHADOW_QUADS.iter() {
            for (k, v) in q.vertices.iter().enumerate() {
                assert_eq!(v.color, R592F_SHADOW_COLOR, "draw {} v{k}", q.draw);
                // only the low byte of specular is the clip flag; the upper
                // bytes are stale arena data.  All four flags are 0.
                assert_eq!(v.specular & 0xff, 0);
                assert_eq!(r592f_clip_flag(v.x, v.y, v.rhw.to_bits()), 0);
                assert_eq!(v.u, standard[k][0]);
                assert_eq!(v.v, standard[k][1]);
                // post-handler z = (1-rhw)*0.8 + 0.2
                let zl = r592f_linearise_z(v.rhw);
                assert!(
                    (zl - v.z).abs() < 1e-6,
                    "draw {} v{k}: {zl} vs {}",
                    q.draw,
                    v.z
                );
            }
            let w = check_footprint(&q.vertices, q.racer);
            // forward round trip: view transform + projection returns the
            // dumped screen vertex (and raw z = 1/rhw before the handler).
            for (k, v) in q.vertices.iter().enumerate() {
                let cam = r592f_view_transform(&R592F_VIEW_M, &R592F_VIEW_T, w[k]);
                let p = r592f_project(
                    cam,
                    R592F_PROJ_H,
                    R592F_PROJ_V,
                    R592F_SCREEN_CX,
                    R592F_SCREEN_CY,
                );
                assert!((p.x - v.x).abs() < 2e-3, "draw {} v{k} x", q.draw);
                assert!((p.y - v.y).abs() < 2e-3, "draw {} v{k} y", q.draw);
                assert!((p.rhw - v.rhw).abs() < 1e-6, "draw {} v{k} rhw", q.draw);
                assert!(
                    (p.z - 1.0 / v.rhw).abs() < 1e-3,
                    "draw {} v{k} raw z",
                    q.draw
                );
            }
            // the quad centre still tracks the racer; the journal frame is
            // ~1.1-1.8 m later in simulation than the tick-559 state JSON.
            let c = centre(&w);
            let pos = R592F_RACER_POSITION[q.racer as usize];
            let dxz = ((c[0] - pos[0]) as f64).hypot((c[2] - pos[2]) as f64);
            assert!(dxz < 2.0, "racer {} centre offset {dxz}", q.racer);
        }
    }

    #[test]
    fn round592f_sub_509be0_arena_records_are_the_five_shadow_quads() {
        assert_eq!(R592F_ARENA_BASE, 0x053A_1A10);
        assert_eq!(R592F_ARENA_LIMIT, 0x007F_FF9C);
        assert_eq!(R592F_ARENA_CURSOR, 0x053D_DCA0);
        assert_eq!(R592F_ARENA_QUAD_WORD4, 0x0080_0000);
        assert_eq!(R592F_ARENA_QUAD_STATE_PTR, 0x008A_A360);
        assert_eq!(R592F_ARENA_QUAD_NEXT, 0);
        assert_eq!(R592F_ARENA_SHADOW_QUADS.len(), 5);
        let standard = r592f_standard_uv();
        for q in R592F_ARENA_SHADOW_QUADS.iter() {
            // sub_509BE0 reserves vertices at cursor, then the descriptor at
            // align32(cursor + 159) = cursor + 0x80 for a 32-byte aligned
            // cursor.
            assert_eq!(q.record_va - q.vertex_va, 0x80);
            assert_eq!(q.vertex_va % 32, 0);
            assert_eq!(q.record_va % 32, 0);
            assert!(q.record_va + 0x20 <= R592F_ARENA_CURSOR as u32);
            assert_eq!(
                r592f_reserve_next(q.vertex_va as usize, R592F_ARENA_BASE, R592F_ARENA_LIMIT),
                Some((q.vertex_va + 0x120) as usize)
            );
            assert!(q.vertex_va as usize + 0x120 <= R592F_ARENA_CURSOR);
            for (k, v) in q.vertices.iter().enumerate() {
                assert_eq!(v.color, R592F_SHADOW_COLOR);
                assert_eq!(v.specular & 0xff, 0);
                assert_eq!(r592f_clip_flag(v.x, v.y, v.rhw.to_bits()), 0);
                assert_eq!(v.u, standard[k][0]);
                assert_eq!(v.v, standard[k][1]);
                let zl = r592f_linearise_z(v.rhw);
                assert!((zl - v.z).abs() < 1e-6, "arena racer {} v{k}", q.racer);
            }
            let w = check_footprint(&q.vertices, q.racer);
            let c = centre(&w);
            let pos = R592F_RACER_POSITION[q.racer as usize];
            // same tick as the state JSON: the footprint centre is within
            // 0.14 m horizontally of the racer position (a fixed offset).
            let dxz = ((c[0] - pos[0]) as f64).hypot((c[2] - pos[2]) as f64);
            assert!(dxz < 0.2, "racer {} arena centre offset {dxz}", q.racer);
            // mean corner height after removing flt_5BEE58 (0.075) equals
            // the racer's bottom (position.y - body_extent_y) within 3 cm.
            let mean_y: f64 = w.iter().map(|p| p[1] as f64).sum::<f64>() / 4.0;
            let bottom =
                R592F_RACER_POSITION[q.racer as usize][1] - R592F_RACER_EXTENT_Y[q.racer as usize];
            assert!(
                ((mean_y - R592F_Y_SHIFT as f64) - bottom as f64).abs() < 0.03,
                "racer {} ground height {} vs bottom {}",
                q.racer,
                mean_y - R592F_Y_SHIFT as f64,
                bottom
            );
        }
    }

    #[test]
    fn round592f_sub_509be0_clip_flags_color_and_descriptor_handler_match_dump() {
        assert_eq!(R592F_SHADOW_COLOR, 0x6FFF_FFFF);
        assert_eq!(R592F_PROJ_H.to_bits(), 0x44B4_DA6E);
        assert_eq!(R592F_PROJ_V.to_bits(), 0xC4B4_DA6E);
        assert_eq!(R592F_SCREEN_CX.to_bits(), 0x44F0_0000);
        assert_eq!(R592F_SCREEN_CY.to_bits(), 0x447F_0000);
        assert_eq!(R592F_GUARD_X0_BITS, 0x0000_0000);
        assert_eq!(R592F_GUARD_X1_BITS, 0x4570_0000);
        assert_eq!(R592F_GUARD_Y0_BITS, 0x42F0_0000);
        assert_eq!(R592F_GUARD_Y1_BITS, 0x44FF_0000);
        assert_eq!(R592F_GUARD_INV_Z_BITS, 0x3F80_0000);
        assert_eq!(R592F_FADE_SCALE.to_bits(), 0x3F4C_CCCD);
        assert_eq!(R592F_FADE_BIAS.to_bits(), 0x3E4C_CCCD);
        assert_eq!(R592F_Y_SHIFT.to_bits(), 0x3D99_999A);
        assert_eq!(R592F_SHADOW_STATE_PTR, 0x008A_A360);

        // descriptor words: sub_509BE0 writes 128 (0x80) → the handler fills
        // the standard uv rectangle; sub_5092F0 writes 130 (0x82) → keeps
        // the uv bytes that the emitter computed.
        assert_eq!(R592F_QUAD_DESCRIPTOR_WORD, 128);
        assert_eq!(R592F_MESH_DESCRIPTOR_WORD, 130);
        assert!(r592f_standard_uv_applies(R592F_QUAD_DESCRIPTOR_WORD));
        assert!(!r592f_standard_uv_applies(R592F_MESH_DESCRIPTOR_WORD));

        // every one of the 40 dumped vertices (20 journal + 20 arena).
        let mut n = 0;
        for v in R592F_PAIRFINAL_SHADOW_QUADS
            .iter()
            .flat_map(|q| q.vertices.iter())
            .chain(
                R592F_ARENA_SHADOW_QUADS
                    .iter()
                    .flat_map(|q| q.vertices.iter()),
            )
        {
            n += 1;
            assert_eq!(v.color, R592F_SHADOW_COLOR);
            assert_eq!(v.specular & 0xff, 0);
            assert_eq!(r592f_clip_flag(v.x, v.y, v.rhw.to_bits()), 0);
            assert!((r592f_linearise_z(v.rhw) - v.z).abs() < 1e-6);
            assert!((v.z - (0.8 * (1.0 - v.rhw) + 0.2)).abs() < 1e-6);
        }
        assert_eq!(n, 40);

        // guard-band boundary codes using the dumped thresholds.
        let rhw_bits = 0x3C23_D70A; // 0.01, inside [0, 1)
        assert_eq!(r592f_clip_flag(-1.0, 500.0, rhw_bits), 1);
        assert_eq!(r592f_clip_flag(3841.0, 500.0, rhw_bits), 2);
        assert_eq!(r592f_clip_flag(1900.0, 100.0, rhw_bits), 8);
        assert_eq!(r592f_clip_flag(1900.0, 2041.0, rhw_bits), 4);
        assert_eq!(r592f_clip_flag(-1.0, 2041.0, rhw_bits), 1 | 4);
        assert_eq!(r592f_clip_flag(1900.0, 500.0, 0x3F80_0000), 16);
        assert_eq!(r592f_clip_flag(1900.0, 500.0, 0xBF80_0000), 16);
        assert_eq!(r592f_clip_flag(0.0, 120.0, rhw_bits), 0);
        assert_eq!(r592f_clip_flag(3840.0, 2040.0, rhw_bits), 0);

        // zero camera-space z is replaced by 0x37800080 = 931135616.
        let p = r592f_project(
            [3.0, 4.0, 0.0],
            R592F_PROJ_H,
            R592F_PROJ_V,
            R592F_SCREEN_CX,
            R592F_SCREEN_CY,
        );
        assert_eq!(p.z.to_bits(), R592F_Z_FLOOR_BITS);
        assert_eq!(p.z.to_bits(), 0x3780_0080);
        assert_eq!(p.z.to_bits(), 931135616u32);
    }

    #[test]
    fn round592f_sub_509be0_reserve_and_y_shift_use_dump_constants() {
        // first 32-byte aligned cursor of the five arena vertex blocks.
        let vertices: [usize; 5] = [
            R592F_ARENA_FIRST_VERTEX,
            0x053D_D520,
            0x053D_D700,
            0x053D_D8E0,
            0x053D_DAC0,
        ];
        for v in vertices {
            // align32(v+159) == v + 0x80; align32(first+163) == v + 0x120.
            assert_eq!(
                r592f_reserve_next(v, R592F_ARENA_BASE, R592F_ARENA_LIMIT),
                Some(v + 0x120)
            );
            assert_eq!(v + 0x120 <= R592F_ARENA_CURSOR, true);
        }
        // the second reservation already exceeds a 0x100 limit → error path.
        assert_eq!(
            r592f_reserve_next(R592F_ARENA_FIRST_VERTEX, R592F_ARENA_BASE, 0x100),
            None
        );
        // limit is a size relative to `base` (dword_828FD4 = 0x7FFF9C).
        let v = R592F_ARENA_FIRST_VERTEX;
        let first = (v + 159) & !0x1f;
        let second = (first + 163) & !0x1f;
        assert_eq!(first, v + 0x80);
        assert_eq!(second, v + 0x120);
        assert_eq!(
            r592f_reserve_next(v, R592F_ARENA_BASE, first - R592F_ARENA_BASE - 1),
            None
        );
        // passes the first reservation, fails the second.
        assert_eq!(
            r592f_reserve_next(v, R592F_ARENA_BASE, first - R592F_ARENA_BASE),
            None
        );
        // exactly at the second boundary succeeds.
        assert_eq!(
            r592f_reserve_next(v, R592F_ARENA_BASE, second - R592F_ARENA_BASE),
            Some(second)
        );

        // second corner copy: y += flt_5BEE58 = 0.075, x/z untouched.
        let first = [
            [1.0f32, 2.0, 3.0],
            [4.0, 5.0, 6.0],
            [7.0, 8.0, 9.0],
            [10.0, 11.0, 12.0],
        ];
        let second = r592f_shift_quad_y(&first, R592F_Y_SHIFT);
        for k in 0..4 {
            assert_eq!(second[k][0], first[k][0]);
            assert_eq!(second[k][1], first[k][1] + R592F_Y_SHIFT);
            assert_eq!(second[k][2], first[k][2]);
        }
        assert_eq!(first[0][1], 2.0);
    }
}
