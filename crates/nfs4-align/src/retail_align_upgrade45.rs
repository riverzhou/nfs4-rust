//! Round 45: completing partial ledger rows in `0x4EB5D0..=0x520B90`.
//!
//! Each model below was re-derived from the Hex-Rays body in
//! `re/decompiled/all/` and the x86 instruction stream of the retail binary.
//! External calls are represented by closures / traces so the caller can
//! observe the exact argument order, the branch guards and the true return
//! values. Every function has a fresh test in this module.

#![allow(dead_code, clippy::too_many_arguments)]

use nfs4_engine::retail_math::{
    retail_dot3, retail_mat3_mul, retail_rotation_x_inverse, retail_rotation_y_inverse,
};

// ---------------------------------------------------------------------------
// 0x004F02B0 - polar angles, two inverse rotations, multiply into 0x5BD018
// ---------------------------------------------------------------------------

/// `sub_4F02B0`: `yaw = sub_547250(x, z) + a2 - 0.5`,
/// `radius = sqrt(z^2 + x^2)`, `pitch = sub_547250(radius, y) - 0.25`;
/// then `sub_546CB0(yaw)` builds the inverse Y rotation, `sub_546C50(pitch)`
/// the inverse X rotation and `sub_54B9E0(0x5BD018, Ry_inv, Rx_inv)` stores
/// `Ry_inv * Rx_inv` at `0x5BD018` and returns that address.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub4f02b0Upgrade {
    pub yaw_turns: f32,
    pub pitch_turns: f32,
    pub radius: f32,
    pub matrix: [f32; 9],
    pub output_address: u32,
}

pub fn sub_4f02b0_upgrade(v: [f32; 3], a2: f64) -> Sub4f02b0Upgrade {
    let angles = crate::retail_align_batch195::sub_4f02b0(v, a2);
    let ry = retail_rotation_y_inverse(angles.yaw_turns);
    let rx = retail_rotation_x_inverse(angles.pitch_turns);
    Sub4f02b0Upgrade {
        yaw_turns: angles.yaw_turns,
        pitch_turns: angles.pitch_turns,
        radius: angles.radius,
        matrix: retail_mat3_mul(ry, rx),
        output_address: 0x005B_D018,
    }
}

// ---------------------------------------------------------------------------
// 0x00516BC0 - 40-byte configuration packet
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub516bc0Globals {
    pub dword_7c4d38: i32,
    pub dword_7c4c9c: i32,
    pub dword_7c4cf4: u32,
    pub dword_7c4cfc: u32,
    pub dword_7c4cf8: u32,
    pub dword_7c4cf0: u32,
    pub dword_7c4d3c: u32,
    pub dword_7c4bf4: u32,
    pub dword_7c4ce4: u32,
    pub dword_7c4cec: u32,
    pub dword_8527c4: u32,
    pub initial_byte1: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub516bc0Upgrade {
    pub buffer: [u8; 40],
    pub copied_853260: [u8; 40],
    pub dword_7c4d04: i32,
    pub dword_7c4d10: i32,
    pub dword_7c4d0c: i32,
    pub dword_7c4d00: i32,
    pub ret: i32,
}

pub fn sub_516bc0_upgrade(g: &Sub516bc0Globals) -> Sub516bc0Upgrade {
    let d04 = match g.dword_7c4d38 {
        1 => 2,
        2 => 3,
        3 => 4,
        _ => 1,
    };
    let v2 = g.dword_7c4c9c;
    let d10 = if v2 == 0 {
        0
    } else if v2 == 1 {
        1
    } else {
        2
    };
    let mut buffer = [0u8; 40];
    let mut b1 = g.initial_byte1 & 0x80;
    b1 |= ((g.dword_7c4cf4 & 1) as u8) << 1;
    b1 |= ((g.dword_7c4cfc & 1) as u8) << 2;
    b1 |= ((g.dword_7c4cf8 & 1) as u8) << 3;
    b1 |= ((g.dword_7c4cf0 & 1) as u8) << 4;
    b1 |= ((g.dword_7c4d3c & 1) as u8) << 5;
    b1 |= ((g.dword_8527c4 & 1) as u8) << 6;
    buffer[0] = 4;
    buffer[1] = b1;
    buffer[2] = g.dword_7c4bf4 as u8;
    buffer[3] = g.dword_7c4ce4 as u8;
    buffer[4] = g.dword_7c4d38 as u8;
    buffer[5] = g.dword_7c4cec as u8;
    buffer[6] = d04 as u8;
    buffer[8] = 7;
    buffer[16] = g.dword_7c4c9c as u8;
    Sub516bc0Upgrade {
        buffer,
        copied_853260: buffer,
        dword_7c4d04: d04,
        dword_7c4d10: d10,
        dword_7c4d0c: 0,
        dword_7c4d00: 7,
        ret: 40,
    }
}

// ---------------------------------------------------------------------------
// 0x004ED0E0 - collision vertex/face mark pass
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4ed0e0Vertex {
    pub n1: u32,
    pub n2: u32,
    pub n3: u32,
    pub flag_word: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4ed0e0Face {
    pub n1: u32,
    pub n2: u32,
    pub n3: u32,
    pub flag_word: u32,
    pub byte29: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub4ed0e0Racer {
    pub flags: u8,
    pub words: [u32; 6],
}

#[derive(Clone, Debug, Default)]
pub struct Sub4ed0e0Input {
    pub vertices: Vec<Sub4ed0e0Vertex>,
    pub selected: Vec<bool>,
    pub distance: Vec<f32>,
    pub faces: Vec<Sub4ed0e0Face>,
    pub racers: Vec<Sub4ed0e0Racer>,
}

/// `sub_4ED0E0`: first pass accumulates `v11` (neighbour bit0 OR and
/// `flag_word & 0x3E0`) and `v12` (same, plus `distance[n1] > dbl_59A26C`
/// where `dbl_59A26C = 0.5`). Second pass walks the 56-byte face table; its
/// `flag_word & 0x3E0` gate also accepts `flag_word & v11`. A newly marked
/// racer sets bit 0x10 (return bit 1) and clears/writes the six dwords
/// `[0, 0, 0, 1.0, 1.0, 1.0]`; the bit 0x20 case needs
/// `flag_word & v12`, face byte 29 bit 2 and adds return bit 4.
pub fn sub_4ed0e0_upgrade(input: &Sub4ed0e0Input) -> (u8, Vec<Sub4ed0e0Racer>) {
    let mut v11 = 0u32;
    let mut v12 = 0u32;
    for vertex in &input.vertices {
        let selected = |idx: u32| input.selected.get(idx as usize).copied().unwrap_or(false);
        if vertex.flag_word & 0x3E0 != 0
            && (selected(vertex.n1) || selected(vertex.n2) || selected(vertex.n3))
        {
            v11 |= vertex.flag_word & 0x3C0;
            if input
                .distance
                .get(vertex.n1 as usize)
                .copied()
                .unwrap_or(0.0)
                > 0.5
            {
                v12 |= vertex.flag_word & 0x3C0;
            }
        }
    }
    let mut v4 = 0u32;
    let mut racers = input.racers.clone();
    for (j, face) in input.faces.iter().enumerate() {
        let Some(racer) = racers.get_mut(j) else {
            break;
        };
        let selected = |idx: u32| input.selected.get(idx as usize).copied().unwrap_or(false);
        if face.flag_word & 0x3E0 != 0
            && ((selected(face.n1) || selected(face.n2) || selected(face.n3))
                || (face.flag_word & v11) != 0)
        {
            if racer.flags & 0x10 == 0 {
                v4 |= 1;
                racer.flags |= 0x10;
                racer.words = [0, 0, 0, 0x3F80_0000, 0x3F80_0000, 0x3F80_0000];
            }
            if (face.flag_word & v12) != 0 && face.byte29 & 4 != 0 && racer.flags & 0x20 == 0 {
                racer.flags |= 0x20;
                v4 |= 4;
            }
        }
    }
    (v4 as u8, racers)
}

// ---------------------------------------------------------------------------
// 0x004F4F90 - eight collision candidates + normal dot + accept callback
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default)]
pub struct Sub4f4f90Meta {
    pub present: bool,
    pub locked: bool,
    pub kind: u8,
    pub origin: [f32; 3],
    pub normal: [f32; 3],
    pub weight: f32,
}

#[derive(Clone, Debug)]
pub struct Sub4f4f90UpgradeInput {
    pub points: [[f32; 3]; 8],
    pub matrix: [f32; 22],
    pub meta: [Sub4f4f90Meta; 8],
}

/// `sub_4F4F90`: transforms the eight 45DC20 candidates with
/// `matrix[13..21]` + `matrix[2..4]`, keeps metadata that is present,
/// unlocked and has kind `& 0x1F` in `1..=13`, then requires
/// `dot(point - origin, normal) < 0` and the `sub_45B200` accept callback.
pub fn sub_4f4f90_upgrade(
    input: &Sub4f4f90UpgradeInput,
    mut accept: impl FnMut(usize, f32) -> bool,
) -> ([[f32; 3]; 8], Vec<usize>) {
    let mut out = [[0.0f32; 3]; 8];
    for (i, p) in input.points.iter().enumerate() {
        let m = &input.matrix;
        out[i] = [
            p[0] * m[13] + p[1] * m[16] + p[2] * m[19] + m[2],
            p[0] * m[14] + p[1] * m[17] + p[2] * m[20] + m[3],
            p[0] * m[15] + p[2] * m[21] + p[1] * m[18] + m[4],
        ];
    }
    let mut hits = Vec::new();
    for (i, meta) in input.meta.iter().enumerate() {
        let kind = if meta.present { meta.kind & 0x1F } else { 1 };
        if meta.present && !meta.locked && kind != 0 && kind != 14 {
            let p = out[i];
            let delta = [
                p[0] - meta.origin[0],
                p[1] - meta.origin[1],
                p[2] - meta.origin[2],
            ];
            if retail_dot3(delta, meta.normal) < 0.0 && accept(i, meta.weight) {
                hits.push(i);
            }
        }
    }
    (out, hits)
}

// ---------------------------------------------------------------------------
// 0x00508C30 - FCE / ART asset allocation gate
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub508c30Upgrade {
    pub success: bool,
    pub alloc_size: Option<i32>,
    pub alloc_ok: bool,
    pub art_offset: Option<i32>,
    pub decode: Option<(i32, i32, i32)>,
    pub freed: bool,
    pub log: Vec<&'static str>,
    pub lookups: Vec<String>,
}

/// `sub_508C30`: looks up `cop.fce`; both size and offset must be non-zero,
/// `base + offset` is passed as the file origin, allocation of `size` bytes
/// must succeed, the FCE header (`sub_4EF280`) must parse, then `cop.art`
/// must again have non-zero size and offset before `sub_4EF730(buf,
/// base+art_offset, 0, 32)`. A failed header frees the buffer.
pub fn sub_508c30_upgrade<L, A, I, H, D, F>(
    base: i32,
    mut lookup: L,
    mut alloc: A,
    mut init_header: I,
    mut header_ok: H,
    mut decode: D,
    mut free: F,
) -> Sub508c30Upgrade
where
    L: FnMut(&str) -> Option<(i32, i32)>,
    A: FnMut(i32) -> Option<i32>,
    I: FnMut(i32),
    H: FnMut(i32) -> bool,
    D: FnMut(i32, i32, i32, i32),
    F: FnMut(i32),
{
    let mut out = Sub508c30Upgrade::default();
    out.log.push("54C0B0:cop.fce");
    out.lookups.push("cop.fce".into());
    let Some((size, offset)) = lookup("cop.fce") else {
        return out;
    };
    if size == 0 || offset == 0 {
        return out;
    }
    let _asset_origin = base.wrapping_add(offset);
    let Some(buf) = alloc(size) else {
        return out;
    };
    out.alloc_size = Some(size);
    out.alloc_ok = true;
    init_header(buf);
    out.log.push("4EF280");
    if !header_ok(buf) {
        free(buf);
        out.freed = true;
        return out;
    }
    out.log.push("54C0B0:cop.art");
    out.lookups.push("cop.art".into());
    let Some((art_size, art_offset)) = lookup("cop.art") else {
        return out;
    };
    if art_size == 0 || art_offset == 0 {
        return out;
    }
    let absolute = base.wrapping_add(art_offset);
    out.art_offset = Some(absolute);
    out.log.push("4EF730");
    decode(buf, absolute, 0, 32);
    out.decode = Some((buf, absolute, 32));
    out.success = true;
    out
}

// ---------------------------------------------------------------------------
// 0x0051D7B0 - chunked table transfer
// ---------------------------------------------------------------------------

/// Initial `dword_85546C = &unk_7C4BE0`; the table ends at `0x7C54A4`,
/// i.e. a 0x8C4 = 2244-byte span when offline.
pub const SUB_51D7B0_SPAN: usize = 0x8C4;
pub const SUB_51D7B0_CHUNK: usize = 248;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub51d7b0Upgrade {
    pub chunks: Vec<usize>,
    pub send_args: Vec<i32>,
    pub allocate_sizes: Vec<i32>,
    pub audit_written: Vec<(usize, i32)>,
    pub audit_fields100: Vec<(usize, i32)>,
    pub freed: usize,
    pub events: Vec<&'static str>,
    pub result: i32,
    pub dword_7c4d24: i32,
    pub dword_7c4d28_0: i32,
    pub marked: Vec<usize>,
}

#[derive(Clone, Debug)]
pub struct Sub51d7b0Input {
    pub word_82650c: i32,
    pub audit: [(i32, i32); 16],
    pub dword_7c4d40: i32,
    pub dword_7c4d48: i32,
    pub shifted_826566: i32,
}

/// `sub_51D7B0`: event 3 with (60, 3) probe; online path copies the
/// `0x7C4BE0..0x7C54A4` span in 248-byte chunks (the tail keeps the
/// remainder), calling `sub_4FB400(0, {8}, 0, chunk+1)` for each. The offline
/// path allocates 1792 bytes for 16 x 112-byte entries, copies them, records
/// `field20 < 0x32` into `dword_7C4D78` and `field100` into `dword_7C4DC8`,
/// frees the copy, and finally sets `dword_7C4D24` / `dword_7C4D28[0]` while
/// flagging `dword_7C4D84[28*k] = 1` for every non-selected slot when
/// `dword_7C4D40 != 0`.
pub fn sub_51d7b0_upgrade(input: &Sub51d7b0Input) -> Sub51d7b0Upgrade {
    let mut out = Sub51d7b0Upgrade::default();
    out.events.push("4FBF90:60:3");
    if input.word_82650c != 0 {
        let mut remaining = SUB_51D7B0_SPAN;
        while remaining > 0 {
            let chunk = remaining.min(SUB_51D7B0_CHUNK);
            out.chunks.push(chunk);
            out.send_args.push(chunk as i32 + 1);
            remaining -= chunk;
        }
    } else {
        out.allocate_sizes.push(1792);
        for (i, &(field20, field100)) in input.audit.iter().enumerate() {
            if field20 < 0x32 {
                out.audit_written.push((i, field20));
            }
            out.audit_fields100.push((i, field100));
        }
        out.freed += 1;
    }
    out.events.push("4FBF90:60:4");
    out.result = input.shifted_826566;
    out.dword_7c4d24 = input.shifted_826566;
    out.dword_7c4d28_0 = input.shifted_826566;
    if input.dword_7c4d40 != 0 {
        for k in 0..input.dword_7c4d48.max(0) as usize {
            if k as i32 != input.shifted_826566 {
                out.marked.push(k);
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0051B210 - selector-driven connection mode and wait path
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub51b210State {
    pub dword_7c4bec: i32,
    pub dword_826518: i32,
    pub dword_82651c: i32,
    pub dword_7c4d40: i32,
    pub dword_5c3998: i32,
    pub dword_853af0: i32,
    pub dword_853af4: i32,
    pub word_82650e: i32,
    pub word_826512: i32,
    pub word_82650c: i32,
}

/// `sub_51B210`: selector 2 sets `826518 = 1`; selector 3 clears
/// `7C4D40`/`82651C` and sets `826518 = 2`. The global font size 5C3998 is
/// saved, set to 16, restored at the end. 530080 is called with 1 twice,
/// 481E40(2, ..., 333, 0), then 492760 fifteen times and 51B530 once. If
/// 826518 is 0 nothing else runs; 1 calls 420500 (when 82650C==0),
/// 55F360, and 4200A0 (when 82650C==0); 2 calls 55F580. A non-zero result
/// enters the critical section: 51B610 != 0 with 82650C != 0 leaves and
/// calls 4FBBF0; otherwise it polls 54A790 / 4FBAB0 / 557510 until
/// 8264C2 becomes non-zero, then stores 82657C into 82651C and leaves.
/// 51B610 == 0 sets 82650E=826512=1, calls 557510 and returns 0. A zero
/// result drains `byte_5C3AD1` and calls 481FF0 / 4FBAE0.
pub fn sub_51b210_upgrade(
    state: &mut Sub51b210State,
    mut probe: impl FnMut(&'static str, i32) -> i32,
) -> i32 {
    let saved = state.dword_5c3998;
    state.dword_5c3998 = 16;
    if state.dword_7c4bec >= 2 {
        if state.dword_7c4bec <= 2 {
            state.dword_826518 = 1;
        } else if state.dword_7c4bec == 3 {
            state.dword_7c4d40 = 0;
            state.dword_82651c = 0;
            state.dword_826518 = 2;
        }
    }
    state.dword_853af0 = probe("530080", 1);
    state.dword_853af4 = probe("530080", 0);
    let _ = probe("481E40", 2);
    for i in 0..15 {
        let _ = probe("492760", i);
    }
    let _ = probe("51B530", 0);
    let mut v7 = 0;
    if state.dword_826518 != 0 {
        if state.dword_826518 <= 1 {
            if state.word_82650c == 0 {
                let _ = probe("420500", 0);
            }
            v7 = probe("55F360", 0);
            if state.word_82650c == 0 {
                let _ = probe("4200A0", 1);
            }
        } else if state.dword_826518 == 2 {
            v7 = probe("55F580", 0);
        }
    }
    if v7 != 0 {
        let _ = probe("EnterCriticalSection", 0);
        if probe("51B610", 0) != 0 {
            if state.word_82650c != 0 {
                let _ = probe("LeaveCriticalSection", 0);
                let _ = probe("4FBBF0", 0);
            } else {
                while probe("read_8264c2", 0) == 0 {
                    let _ = probe("54A790", 0);
                    if probe("4FBAB0", 0) != 0 {
                        state.word_82650e = 1;
                        state.word_826512 = 1;
                        let _ = probe("557510", 0);
                        v7 = 0;
                        break;
                    }
                    if state.word_82650e != 0 {
                        let _ = probe("557510", 0);
                        v7 = 0;
                        break;
                    }
                }
                state.dword_82651c = probe("read_82657c", 0);
                let _ = probe("LeaveCriticalSection", 0);
            }
        } else {
            state.word_82650e = 1;
            state.word_826512 = 1;
            let _ = probe("557510", 0);
            let _ = probe("LeaveCriticalSection", 0);
            v7 = 0;
        }
    }
    if v7 == 0 {
        while probe("read_5c3ad1", 0) != 0 {
            let _ = probe("54A790", 0);
        }
        let _ = probe("481FF0", 0);
        let _ = probe("4FBAE0", 0);
    }
    state.dword_5c3998 = saved;
    v7
}

// ---------------------------------------------------------------------------
// 0x0050CC00 - following camera depth gate and light propagation
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct Sub50cc00Follower {
    /// `v14[20]` added to the player's y position at the end.
    pub add_y: f32,
    /// `-v14[21]`: the lower depth bound.
    pub floor: f32,
}

#[derive(Clone, Debug)]
pub struct Sub50cc00Input {
    pub mode: i32,
    pub player_pos: [f32; 3],
    pub cam_terms: [f32; 4],
    pub cam_target: [f32; 3],
    pub follower: Option<Sub50cc00Follower>,
    pub color_439880: i32,
    pub dword_7c4cf8_nonzero: bool,
    pub dword_7c3d34: i32,
    pub bit_8287c0: bool,
    pub dword_8287c8_zero: bool,
    pub flt_86fa94: f32,
    pub v11: [f32; 2],
    pub v15: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sub50cc00Outcome {
    pub depth: f32,
    pub v8_after: f32,
    pub color: i32,
    pub f02b0_input: [f32; 3],
    pub f02b0_a2: f32,
    pub v15: f32,
    pub v5: f32,
    pub events: Vec<&'static str>,
}

/// `sub_50CC00`: only when the mode byte is not 1 and the follower exists,
/// compute `depth = pos.x*19 + pos.y*22 + pos.z*25 + 16`. The float bit
/// pattern must be `<= 0x42C80000` (100.0) and `depth >= -v14[21]`.
/// Passing calls the lighting chain (4EFE80, 4F0080, 4F0190, optional
/// 50C580/50C200, 4F0240, 4F0260, 4F0370, 4F0350, 4F02B0, optional second
/// 4F0240/4F0370, 4F13E0, 4EFF00, optional 522F70, 4EFEA0).
pub fn sub_50cc00_upgrade(
    input: &Sub50cc00Input,
    mut color_call: impl FnMut(&'static str, i32) -> i32,
) -> Option<Sub50cc00Outcome> {
    if input.mode == 1 {
        return None;
    }
    let follower = input.follower?;
    let p = input.player_pos;
    let c = input.cam_terms;
    let depth = p[0] * c[0] + p[1] * c[1] + p[2] * c[2] + c[3];
    if depth.to_bits() > 100.0f32.to_bits() || depth < follower.floor {
        return None;
    }
    let mut events = Vec::new();
    events.push("4EFE80");
    events.push("4F0080");
    events.push("4F0190");
    let mut color = input.color_439880;
    if input.dword_7c4cf8_nonzero && input.mode != 1 {
        events.push("50C580");
        color = color_call("50C580", color);
        events.push("50C200");
        color = color_call("50C200", color);
    }
    let flag = if input.dword_7c3d34 != 0 { 1 } else { 0 };
    events.push("4F0240");
    events.push("4F0260");
    events.push("4F0370");
    events.push("4F0350");
    let f02b0_input = [
        input.cam_target[0] - p[0],
        input.cam_target[1] - p[1],
        input.cam_target[2] - p[2],
    ];
    events.push("4F02B0");
    if input.bit_8287c0 {
        events.push("4F0240:0");
        events.push("4F0370:-1");
    }
    let v8_after = p[1] + follower.add_y;
    events.push("4F13E0");
    events.push("4EFF00");
    if input.dword_8287c8_zero {
        events.push("522F70");
    }
    events.push("4EFEA0");
    Some(Sub50cc00Outcome {
        depth,
        v8_after,
        color,
        f02b0_input,
        f02b0_a2: f02b0_input[0],
        v15: input.v15,
        v5: depth - input.flt_86fa94,
        events,
    })
}

// ---------------------------------------------------------------------------
// 0x00514450 - lobby connection state machine
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub514450Outcome {
    pub ret: i32,
    pub mode: Option<i32>,
    pub log: Vec<&'static str>,
}

/// `sub_514450`: object with `[43] != 0`; mode = 2 when byte +158 is set,
/// else 3; `sub_4E5630(object[43], mode)`. After `byte_85292C != 0` and
/// `sub_480190() == 0`, the sequence is 517920; if 517470(a1) is true then
/// 517360(0); loop while 517470(); a true 517890 returns 0 after 517980.
/// Then 517360(&85356C), loop while !517470(): `dword_853568 != 0` returns
/// 0 after 517980/517680, a true 517890 returns 0 after 517360(0)/517980.
/// `sub_514FF0()==0` fails; otherwise `time_()` runs and returns 5.
pub fn sub_514450_upgrade(
    object_present: bool,
    object_43_nonzero: bool,
    object_158_nonzero: bool,
    byte_85292c_zero: bool,
    mut probe: impl FnMut(&'static str, i32) -> i32,
) -> Sub514450Outcome {
    let mut out = Sub514450Outcome::default();
    out.log.push("492550");
    let v1 = probe("492550", 0);
    out.log.push("47EE80");
    let present = object_present && probe("47EE80", v1) != 0;
    if !present || !object_43_nonzero {
        return out;
    }
    out.log.push("547C8C");
    let mode = if object_158_nonzero { 2 } else { 3 };
    out.mode = Some(mode);
    out.log.push("4E5630");
    if byte_85292c_zero || probe("480190", 0) != 0 {
        return out;
    }
    out.log.push("517920");
    if probe("517470", 0) != 0 {
        out.log.push("517360:0");
    }
    while probe("517470", 0) != 0 {
        if probe("517890", 0) != 0 {
            out.log.push("517980");
            return out;
        }
    }
    out.log.push("517360:85356C");
    while probe("517470", 0) == 0 {
        if probe("read_853568", 0) != 0 {
            out.log.push("517980");
            out.log.push("517680");
            return out;
        }
        if probe("517890", 0) != 0 {
            out.log.push("517360:0");
            out.log.push("517980");
            return out;
        }
    }
    if probe("514FF0", 0) == 0 {
        out.log.push("517980");
        out.log.push("517680");
        return out;
    }
    out.log.push("time");
    out.log.push("517980");
    out.ret = 5;
    out
}

// ---------------------------------------------------------------------------
// 0x004F8040 - main loop state machine
// ---------------------------------------------------------------------------

pub const SUB_4F8040_INITIAL_REGS: (i32, i32, i32) = (11, 0, 0);

/// `sub_4F8040`: after the setup sequence (4F7B90, 4FC9D8, 450590 or
/// 504530, 4F72D0, 4F7C50, 4F7CE0) the register triple is `(11, 0, 0)`.
/// Each iteration emits `49EA00(13)`; states 6 and 7 call
/// `4F77E0(v6, 0|1)`, then set `(v7, v6) = (0,2)` or `(1,2)`; state 11 calls
/// `4C29A0(v7)` and resets both to 0; state 12 calls `4C2C00()` and sets
/// `v6=1`; every other state falls back to 11. State 10 exits and runs the
/// fixed teardown sequence ending in `sub_4F72F0()`.
pub fn sub_4f8040_upgrade(
    mut probe: impl FnMut(&'static str, i32) -> i32,
    log: &mut Vec<&'static str>,
) -> i32 {
    let (mut v5, mut v6, mut v7) = SUB_4F8040_INITIAL_REGS;
    log.push("4F7B90");
    log.push("4FC9D8");
    if probe("450590", 0) == 0 {
        log.push("504530");
    }
    log.push("4F72D0");
    log.push("4F7C50");
    log.push("4F7CE0");
    let mut guard = 0;
    while v5 != 10 {
        guard += 1;
        if guard > 64 {
            break;
        }
        log.push("49EA00:13");
        match v5 {
            6 => {
                log.push("4F77E0:a2=0");
                v5 = probe("4F77E0:0", v6);
                v7 = 0;
                v6 = 2;
            }
            7 => {
                log.push("4F77E0:a2=1");
                v5 = probe("4F77E0:1", v6);
                v7 = 1;
                v6 = 2;
            }
            11 => {
                log.push("4C29A0");
                v5 = probe("4C29A0", v7);
                v7 = 0;
                v6 = 0;
            }
            12 => {
                log.push("4C2C00");
                v5 = probe("4C2C00", 0);
                v7 = 0;
                v6 = 1;
            }
            _ => v5 = 11,
        }
    }
    for name in [
        "450800", "475C10:0", "52FE50", "9E7FDC:2", "9E800C:3", "9E7FF0", "9E8010", "553E20",
        "473670",
    ] {
        log.push(name);
    }
    probe("4F72F0", 0)
}

// ---------------------------------------------------------------------------
// 0x0051B890 - race session establishment
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub51b890Upgrade {
    pub start_tick: i32,
    pub state: [i32; 14],
    pub allocs: Vec<(i32, i32)>,
    pub logs: Vec<&'static str>,
    pub ret: i32,
    pub consumed_setup: bool,
}

/// `sub_51B890`: clears the global race state (853B18=1, 853B1C/24/28/2C/
/// 30/34/3C/40/58/74 and 853B5C/14 = 0), copies 7C3C04 into 853B9C and sets
/// the start tick to 512 unless `dword_7C4BF4 == 3 && byte_7C4CB2 == 0`
/// (then 320). If `dword_82581C == 0` it allocates 519240(8, 798) and
/// 519240(_, 177), installs callback 44E150 via 519300 and runs the fixed
/// eight-step 4F7340 chain ending in `sub_511690()`; otherwise it returns
/// the first `sub_4F7340()` result without the setup chain.
pub fn sub_51b890_upgrade(
    d7c4bf4: i32,
    byte_7c4cb2_nonzero: bool,
    dword_82581c_nonzero: bool,
    mut probe: impl FnMut(&'static str, i32) -> i32,
) -> Sub51b890Upgrade {
    let mut out = Sub51b890Upgrade::default();
    out.state = [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    out.start_tick = if d7c4bf4 == 3 && !byte_7c4cb2_nonzero {
        320
    } else {
        512
    };
    out.logs.push("4F7340");
    let first = probe("4F7340", 0);
    if !dword_82581c_nonzero {
        out.logs.push("519240:8:798");
        out.allocs.push((8, 798));
        out.logs.push("519240:177");
        out.allocs.push((0, 177));
        out.logs.push("519300:44E150");
        for name in [
            "4F7340", "46F5E0", "4F7340", "445560", "4F7340", "461260", "4F7340", "5229A0",
            "4F7340", "431490", "4F7340", "4C03B0", "4F7340", "40A2C0", "40CD10", "41D3C0",
            "4194E0",
        ] {
            out.logs.push(name);
        }
        if d7c4bf4 == 3 {
            out.logs.push("414370");
        }
        out.logs.push("4168C0");
        for name in ["526AB0", "52ADF0", "429D50", "492E50", "439290"] {
            out.logs.push(name);
        }
        out.logs.push("511690");
        out.ret = probe("511690", 0);
        out.consumed_setup = true;
    } else {
        out.ret = first;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::retail_align_batch209::{
        sub_4f0e00, sub_4f1120, sub_4f60a0, sub_4f77e0, sub_4fd580, SteeringInput, SteeringParams,
        TimelineFlowInput, VelocityResponseInput,
    };
    use crate::retail_align_batch213::{
        sub_4eb5d0_paths, sub_4eb870_include_car, sub_4eb870_row_bases, sub_4ef520_descriptors,
        sub_4ef730_records, sub_4efb80_image_suffix, sub_4efb80_palette_color,
        sub_4f64e0_coast_velocity, sub_4f64e0_planar_distance, sub_4fe130_candidates,
        sub_4fe130_rpm_bands,
    };
    use crate::retail_align_batch223::{
        sub_4f5b20_first_gate, sub_4fcad0_copy_history, sub_4ffa20_reset_branch, Sub4ffa20State,
    };
    use crate::retail_align_batch244::{
        sub_508c30_alloc_possible, sub_508c30_asset_offset, sub_508c30_result,
        sub_511790_elapsed_slices, sub_511790_reset_row, sub_511790_short_window,
        sub_511790_should_fallback,
    };
    use crate::retail_align_batch245::{
        sub_5008c0_grip_loss, sub_5008c0_step_counter, sub_500ad0_magnitude,
        sub_500ad0_reduced_limit, sub_5014e0_lateral_scale, sub_5014e0_load_scale, sub_5029b0_damp,
        sub_5029b0_damping_applies, sub_5029b0_speed_gate, sub_50bdd0_integrate, sub_50bdd0_rate,
        sub_50bdd0_tighten, sub_50c200_pack_blend, sub_50c200_sample, sub_50c200_weight,
        sub_51b210_apply_selector, sub_51cf00_key_repeat, sub_51cf00_scan_action, Sub51cf00Repeat,
    };
    use crate::retail_align_batch250::sub_518ff0_launch;
    use crate::retail_align_batch252::sub_512770_load_replay_file;
    use crate::retail_align_batch254::{
        sub_4fb400_wait_send, sub_50ff60_update_capture, CaptureState, RetrySendOutcome,
    };
    use crate::retail_align_batch255::{
        sub_503480_apply, sub_504898_alloc_ok, sub_504898_defaults,
    };
    use crate::retail_align_batch257::{
        sub_508000_extents, sub_508000_name_len, sub_508000_place, sub_508d70_material_kind,
        sub_508d70_requires_direct, sub_50ef80_compare, sub_50ef80_proceed, sub_50ef80_safe_w,
        sub_50ef80_screen_xy, sub_510e30_mode, sub_510e30_needs_entry_reset,
        sub_510e30_needs_exit_reset, sub_5121d0_decrement_wrap4, sub_5121d0_increment_wrap4,
        sub_5121d0_mode_count, sub_51eea0_panel_offset, sub_51eea0_shift_x, sub_51f3d0_extra_rows,
        sub_51f3d0_marked_color, sub_51f3d0_primary_color, sub_51f3d0_row_y, sub_51f800_entry,
        sub_51f800_secondary_color, sub_51f800_state_color,
    };
    use std::cell::RefCell;

    #[test]
    fn retail_align_upgrade45_sub_4f02b0_full_matrix_output() {
        let out = sub_4f02b0_upgrade([-1.0, 0.0, 0.0], 0.0);
        assert_eq!(out.output_address, 0x005B_D018);
        assert_eq!(out.yaw_turns, -0.75);
        assert_eq!(out.radius, 1.0);
        assert_eq!(
            out.matrix,
            retail_mat3_mul(
                retail_rotation_y_inverse(-0.75),
                retail_rotation_x_inverse(out.pitch_turns)
            )
        );
        let tilted = sub_4f02b0_upgrade([0.0, 0.0, 2.0], 0.125);
        assert_eq!(tilted.yaw_turns, -0.375);
        assert_eq!(tilted.radius, 2.0);
        assert_eq!(tilted.matrix[0], retail_rotation_y_inverse(-0.375)[0] * 1.0);
    }

    #[test]
    fn retail_align_upgrade45_sub_516bc0_packet_bits_and_selectors() {
        let g = Sub516bc0Globals {
            dword_7c4d38: 4,
            dword_7c4c9c: 0,
            dword_7c4bf4: 2,
            dword_7c4ce4: 0,
            dword_7c4cec: 2,
            ..Default::default()
        };
        let out = sub_516bc0_upgrade(&g);
        assert_eq!(out.ret, 40);
        assert_eq!(out.buffer[0], 4);
        assert_eq!(out.buffer[1], 0);
        assert_eq!(out.buffer[4], 4);
        assert_eq!(out.buffer[5], 2);
        assert_eq!(out.buffer[6], 1);
        assert_eq!(out.buffer[8], 7);
        assert_eq!(out.buffer[16], 0);
        assert_eq!((out.dword_7c4d04, out.dword_7c4d10), (1, 0));
        assert_eq!(out.copied_853260, out.buffer);

        let all = Sub516bc0Globals {
            dword_7c4d38: 1,
            dword_7c4c9c: 2,
            dword_7c4cf4: 1,
            dword_7c4cfc: 1,
            dword_7c4cf8: 1,
            dword_7c4cf0: 1,
            dword_7c4d3c: 1,
            dword_7c4bf4: 7,
            dword_7c4ce4: 9,
            dword_7c4cec: 5,
            dword_8527c4: 1,
            initial_byte1: 0xFF,
        };
        let out = sub_516bc0_upgrade(&all);
        assert_eq!(out.buffer[1], 0xFE & 0x7F | 0x80);
        assert_eq!(out.buffer[2], 7);
        assert_eq!((out.dword_7c4d04, out.dword_7c4d10), (2, 2));
        let one = Sub516bc0Globals {
            dword_7c4c9c: 1,
            ..all
        };
        assert_eq!(sub_516bc0_upgrade(&one).dword_7c4d10, 1);
    }

    #[test]
    fn retail_align_upgrade45_sub_4ed0e0_two_pass_marks() {
        let input = Sub4ed0e0Input {
            vertices: vec![
                Sub4ed0e0Vertex {
                    n1: 1,
                    n2: 0,
                    n3: 0,
                    flag_word: 0x200,
                },
                Sub4ed0e0Vertex {
                    n1: 5,
                    n2: 0,
                    n3: 0,
                    flag_word: 0x200,
                },
            ],
            selected: vec![false, true, false, false, false, true],
            distance: vec![0.0, 0.5001, 0.0, 0.0, 0.0, 0.5],
            faces: vec![
                Sub4ed0e0Face {
                    n1: 2,
                    n2: 0,
                    n3: 0,
                    flag_word: 0x200,
                    byte29: 4,
                },
                Sub4ed0e0Face {
                    n1: 3,
                    n2: 0,
                    n3: 0,
                    flag_word: 0x80,
                    byte29: 4,
                },
            ],
            racers: vec![Sub4ed0e0Racer::default(), Sub4ed0e0Racer::default()],
        };
        let (mask, racers) = sub_4ed0e0_upgrade(&input);
        // Face 0 hits via its own selected neighbour and v12 (distance 0.5001).
        assert_eq!(mask, 1 | 4);
        assert_eq!(racers[0].flags, 0x30);
        assert_eq!(
            racers[0].words,
            [0, 0, 0, 0x3F80_0000, 0x3F80_0000, 0x3F80_0000]
        );
        // Face 1 has no selected neighbour, no v11 overlap and distance 0.5 is not > 0.5.
        assert_eq!(racers[1].flags, 0);
        assert_eq!(racers[1].words, [0; 6]);
        // Existing 0x10/0x20 flags are preserved and only return bit 1 is set.
        let mut second = input.clone();
        second.racers[0].flags = 0x30;
        second.faces.truncate(1);
        let (mask, racers) = sub_4ed0e0_upgrade(&second);
        assert_eq!(mask, 0);
        assert_eq!(racers[0].flags, 0x30);
    }

    #[test]
    fn retail_align_upgrade45_sub_4f4f90_normal_and_accept() {
        let mut matrix = [0.0f32; 22];
        matrix[13] = 1.0;
        matrix[17] = 1.0;
        matrix[21] = 1.0;
        matrix[2] = 10.0;
        matrix[3] = 20.0;
        matrix[4] = 30.0;
        let mut meta = [Sub4f4f90Meta::default(); 8];
        meta[0] = Sub4f4f90Meta {
            present: true,
            kind: 5,
            origin: [10.0, 20.0, 30.0],
            normal: [0.0, 0.0, -1.0],
            weight: 0.25,
            locked: false,
        };
        meta[1] = meta[0];
        meta[1].normal = [0.0, 0.0, 1.0];
        let input = Sub4f4f90UpgradeInput {
            points: [
                [1.0, 2.0, 3.0],
                [1.0, 2.0, 3.0],
                [0.0; 3],
                [0.0; 3],
                [0.0; 3],
                [0.0; 3],
                [0.0; 3],
                [0.0; 3],
            ],
            matrix,
            meta,
        };
        let mut seen = Vec::new();
        let (out, hits) = sub_4f4f90_upgrade(&input, |i, weight| {
            seen.push((i, weight));
            weight > 0.1
        });
        assert_eq!(out[0], [11.0, 22.0, 33.0]);
        // Point is +1 above the origin; normal -Z gives dot -1 (< 0).
        assert_eq!(hits, vec![0]);
        assert_eq!(seen, vec![(0, 0.25)]);
        // Reject callback excludes it.
        let (_, hits) = sub_4f4f90_upgrade(&input, |_, _| false);
        assert!(hits.is_empty());
    }

    #[test]
    fn retail_align_upgrade45_sub_508c30_asset_gates() {
        let mut events = RefCell::new(Vec::new());
        let out = sub_508c30_upgrade(
            1000,
            |name| {
                events.borrow_mut().push(name.to_string());
                match name {
                    "cop.fce" => Some((100, 20)),
                    _ => Some((30, 24)),
                }
            },
            |size| {
                events.borrow_mut().push(format!("alloc:{size}"));
                Some(7)
            },
            |_| events.borrow_mut().push("init".into()),
            |buf| buf == 7,
            |buf, at, a, b| {
                events
                    .borrow_mut()
                    .push(format!("decode:{buf}:{at}:{a}:{b}"));
            },
            |_| events.borrow_mut().push("free".into()),
        );
        assert!(out.success);
        assert_eq!(out.alloc_size, Some(100));
        assert_eq!(out.decode, Some((7, 1024, 32)));
        assert_eq!(out.art_offset, Some(1024));
        assert!(!out.freed);
        assert_eq!(
            out.lookups,
            vec!["cop.fce".to_string(), "cop.art".to_string()]
        );
        assert_eq!(
            events.borrow().clone(),
            vec![
                "cop.fce",
                "alloc:100",
                "init",
                "cop.art",
                "decode:7:1024:0:32"
            ]
        );
        // Zero offset rejects before allocation.
        let mut allocated = false;
        let out = sub_508c30_upgrade(
            1000,
            |_| Some((100, 0)),
            |_| {
                allocated = true;
                Some(1)
            },
            |_| {},
            |_| true,
            |_, _, _, _| {},
            |_| {},
        );
        assert!(!out.success);
        assert!(!allocated);
        // Failed header frees and never looks up the art file.
        let mut lookups = Vec::new();
        let out = sub_508c30_upgrade(
            1000,
            |name| {
                lookups.push(name.to_string());
                Some((10, 20))
            },
            |_| Some(3),
            |_| {},
            |_| false,
            |_, _, _, _| panic!("no decode"),
            |buf| assert_eq!(buf, 3),
        );
        assert!(!out.success);
        assert!(out.freed);
        assert_eq!(lookups, vec!["cop.fce".to_string()]);
    }

    #[test]
    fn retail_align_upgrade45_sub_51b210_selector_flow() {
        let mut state = Sub51b210State {
            dword_7c4bec: 2,
            dword_5c3998: 9,
            ..Default::default()
        };
        let mut events = Vec::new();
        let ret = sub_51b210_upgrade(&mut state, |name, arg| {
            events.push(format!("{name}:{arg}"));
            match name {
                "51B610" => 0,
                "55F360" => 0,
                _ => 0,
            }
        });
        assert_eq!(ret, 0);
        assert_eq!(state.dword_826518, 1);
        assert_eq!(state.dword_5c3998, 9);
        assert_eq!(
            events.iter().filter(|e| e.starts_with("492760:")).count(),
            15
        );
        assert!(events.contains(&"530080:1".to_string()));
        assert!(events.contains(&"51B530:0".to_string()));
        assert!(events.contains(&"4200A0:1".to_string()));
        assert!(events.contains(&"481FF0:0".to_string()));
        let mut state = Sub51b210State {
            dword_7c4bec: 3,
            dword_7c4d40: 9,
            dword_82651c: 9,
            dword_5c3998: 3,
            ..Default::default()
        };
        sub_51b210_upgrade(&mut state, |_, _| 0);
        assert_eq!(
            (state.dword_7c4d40, state.dword_82651c, state.dword_826518),
            (0, 0, 2)
        );
        assert_eq!(state.dword_5c3998, 3);
    }

    #[test]
    fn retail_align_upgrade45_sub_51d7b0_chunks_and_audit() {
        let online = sub_51d7b0_upgrade(&Sub51d7b0Input {
            word_82650c: 1,
            audit: [(0, 0); 16],
            dword_7c4d40: 0,
            dword_7c4d48: 0,
            shifted_826566: 7,
        });
        assert_eq!(
            online.chunks,
            vec![248, 248, 248, 248, 248, 248, 248, 248, 248, 12]
        );
        assert_eq!(online.chunks.iter().sum::<usize>(), 0x8C4);
        assert_eq!(online.send_args[0], 249);
        assert_eq!(online.send_args[9], 13);
        assert!(online.allocate_sizes.is_empty());
        assert_eq!(online.result, 7);
        let audit: [(i32, i32); 16] = std::array::from_fn(|i| (i as i32 * 5, i as i32 * 100));
        let offline = sub_51d7b0_upgrade(&Sub51d7b0Input {
            word_82650c: 0,
            audit,
            dword_7c4d40: 1,
            dword_7c4d48: 16,
            shifted_826566: 3,
        });
        assert_eq!(offline.allocate_sizes, vec![1792]);
        assert_eq!(offline.freed, 1);
        assert_eq!(offline.audit_written.len(), 10);
        assert_eq!(offline.audit_written.first(), Some(&(0, 0)));
        assert_eq!(offline.audit_written.last(), Some(&(9, 45)));
        assert_eq!(offline.audit_fields100[15], (15, 1500));
        assert_eq!(offline.marked.len(), 15);
        assert!(!offline.marked.contains(&3));
        assert_eq!((offline.dword_7c4d24, offline.dword_7c4d28_0), (3, 3));
    }

    #[test]
    fn retail_align_upgrade45_sub_50cc00_depth_gate_and_chain() {
        let input = Sub50cc00Input {
            mode: 2,
            player_pos: [1.0, 1.0, 1.0],
            cam_terms: [19.0, 22.0, 25.0, 16.0],
            cam_target: [11.0, 21.0, 31.0],
            follower: Some(Sub50cc00Follower {
                add_y: 0.5,
                floor: -6.0,
            }),
            color_439880: 0x10,
            dword_7c4cf8_nonzero: true,
            dword_7c3d34: 2,
            bit_8287c0: false,
            dword_8287c8_zero: true,
            flt_86fa94: 0.25,
            v11: [4.0, 5.0],
            v15: 0.75,
        };
        let out = sub_50cc00_upgrade(
            &input,
            |name, c| if name == "50C580" { c + 1 } else { c + 2 },
        )
        .unwrap();
        assert_eq!(out.depth, 1.0 * 19.0 + 1.0 * 22.0 + 1.0 * 25.0 + 16.0);
        assert_eq!(out.depth, 82.0);
        assert_eq!(out.f02b0_input, [10.0, 20.0, 30.0]);
        assert_eq!(out.f02b0_a2, 10.0);
        assert_eq!(out.v8_after, 1.5);
        assert_eq!(out.color, 0x13);
        assert_eq!(out.v5, 81.75);
        assert!(out.events.contains(&"522F70"));
        let mut shallow = input.clone();
        shallow.cam_terms[3] = 16.0 + 18.0;
        let shallow_out = sub_50cc00_upgrade(&shallow, |_, c| c).unwrap();
        assert_eq!(shallow_out.depth, 100.0);
        let mut beyond = input.clone();
        beyond.cam_terms[3] = 16.0 + 19.0;
        assert!(sub_50cc00_upgrade(&beyond, |_, c| c).is_none());
        let mut below = input.clone();
        below.player_pos = [0.0, 0.0, 0.0];
        below.cam_terms[3] = 16.0;
        below.follower = Some(Sub50cc00Follower {
            add_y: 0.0,
            floor: 20.0,
        });
        assert!(sub_50cc00_upgrade(&below, |_, c| c).is_none());
        let mut mode1 = input.clone();
        mode1.mode = 1;
        assert!(sub_50cc00_upgrade(&mode1, |_, c| c).is_none());
        let mut no_follower = input.clone();
        no_follower.follower = None;
        assert!(sub_50cc00_upgrade(&no_follower, |_, c| c).is_none());
    }

    #[test]
    fn retail_align_upgrade45_sub_514450_lobby_flow() {
        // 517470 script: first if = 1, wait loop = 0, second wait loop
        // enters with 0 and exits with 1; 514FF0 = 1 returns 5.
        let seq = std::cell::Cell::new(0usize);
        let results = [1, 0, 0, 1];
        let out = sub_514450_upgrade(true, true, true, false, |name, _| match name {
            "47EE80" => 1,
            "517470" => {
                let i = seq.get();
                seq.set(i + 1);
                results[i]
            }
            "514FF0" => 1,
            _ => 0,
        });
        assert_eq!(out.ret, 5);
        assert_eq!(out.mode, Some(2));
        assert_eq!(
            out.log,
            vec![
                "492550",
                "47EE80",
                "547C8C",
                "4E5630",
                "517920",
                "517360:0",
                "517360:85356C",
                "time",
                "517980"
            ]
        );
        let out = sub_514450_upgrade(true, true, false, false, |name, _| match name {
            "47EE80" => 1,
            "517470" => 1,
            "517890" => 1,
            _ => 0,
        });
        assert_eq!(out.ret, 0);
        assert_eq!(out.mode, Some(3));
        assert_eq!(out.log.last(), Some(&"517980"));
        let mut state = 0;
        let out = sub_514450_upgrade(true, true, false, false, |name, _| match name {
            "47EE80" => 1,
            "517470" => {
                state += 1;
                if state == 1 {
                    1
                } else if state == 2 {
                    0
                } else {
                    1
                }
            }
            "514FF0" => 0,
            _ => 0,
        });
        assert_eq!(out.ret, 0);
        assert!(out.log.ends_with(&["517980", "517680"]));
        assert_eq!(
            sub_514450_upgrade(true, false, false, false, |_, _| 0).ret,
            0
        );
        assert_eq!(sub_514450_upgrade(true, true, false, true, |_, _| 0).ret, 0);
    }

    #[test]
    fn retail_align_upgrade45_sub_4f8040_state_machine() {
        let mut log = Vec::new();
        let ret = sub_4f8040_upgrade(
            |name, arg| match name {
                "450590" => 0,
                "4C29A0" => {
                    assert_eq!(arg, 0);
                    12
                }
                "4C2C00" => 10,
                "4F72F0" => 77,
                _ => panic!("unexpected call {name}"),
            },
            &mut log,
        );
        assert_eq!(ret, 77);
        assert_eq!(SUB_4F8040_INITIAL_REGS, (11, 0, 0));
        assert_eq!(
            &log[..6],
            &["4F7B90", "4FC9D8", "504530", "4F72D0", "4F7C50", "4F7CE0"]
        );
        assert!(log.contains(&"49EA00:13"));
        assert!(log.contains(&"4C29A0"));
        assert!(log.contains(&"4C2C00"));
        assert!(log.contains(&"4F72F0") == false);
        // State 11 -> 6 enters the 4F77E0(v6, a2=0) branch.
        let mut log = Vec::new();
        let mut seen = Vec::new();
        let ret = sub_4f8040_upgrade(
            |name, arg| {
                seen.push((name, arg));
                match name {
                    "450590" => 1,
                    "4C29A0" => 6,
                    "4F77E0:0" => 10,
                    "4F72F0" => 5,
                    _ => panic!("unexpected {name}"),
                }
            },
            &mut log,
        );
        assert_eq!(ret, 5);
        assert!(seen.contains(&("4F77E0:0", 0)));
        // State 12 (with v7=1) then 7 calls 4F77E0(v6=2, a2=1).
        let mut log = Vec::new();
        let mut calls = 0;
        let ret = sub_4f8040_upgrade(
            |name, arg| match name {
                "450590" => 1,
                "4C29A0" => 12,
                "4C2C00" => 7,
                "4F77E0:1" => {
                    assert_eq!(arg, 1);
                    10
                }
                "4F72F0" => 9,
                _ => panic!("unexpected {name} {arg}"),
            },
            &mut log,
        );
        let _ = &mut calls;
        assert_eq!(ret, 9);
        assert!(log.contains(&"4F77E0:a2=1"));
    }

    #[test]
    fn retail_align_upgrade45_sub_51b890_session_setup() {
        let out = sub_51b890_upgrade(1, false, false, |name, _| match name {
            "4F7340" => 11,
            "511690" => 22,
            _ => 0,
        });
        assert_eq!(out.start_tick, 512);
        assert_eq!(out.ret, 22);
        assert_eq!(out.allocs, vec![(8, 798), (0, 177)]);
        assert_eq!(out.logs.iter().filter(|x| **x == "4F7340").count(), 8);
        assert!(out.logs.contains(&"519300:44E150"));
        assert!(out.logs.ends_with(&["511690"]));
        assert!(out.consumed_setup);
        let replay = sub_51b890_upgrade(3, false, false, |_, _| 0);
        assert_eq!(replay.start_tick, 320);
        let not_replay = sub_51b890_upgrade(3, true, false, |_, _| 0);
        assert_eq!(not_replay.start_tick, 512);
        let early = sub_51b890_upgrade(
            3,
            false,
            true,
            |name, _| if name == "4F7340" { 33 } else { 0 },
        );
        assert_eq!(early.ret, 33);
        assert!(!early.consumed_setup);
        assert_eq!(early.logs, vec!["4F7340"]);
    }

    #[test]
    fn retail_align_upgrade45_existing_full_wrappers() {
        // 518FF0: executable joins the base; WinExec always gets flag 4.
        let mut calls = Vec::new();
        let ret = sub_518ff0_launch(
            Some("app"),
            "\\Leave",
            "\\Join",
            "\\Create",
            || 0,
            || Ok("BASE".to_string()),
            |cmd, flags| {
                calls.push(format!("{cmd}:{flags}"));
                44
            },
        );
        assert_eq!(ret, 44);
        assert_eq!(calls, vec!["BASE\\Leave\\Joinapp:4".to_string()]);
        assert_eq!(
            sub_518ff0_launch(
                None,
                "L",
                "J",
                "C",
                || 7,
                || panic!("no query"),
                |_, _| panic!("no exec")
            ),
            7
        );

        // 512770: missing file returns 0 without touching free/alloc.
        let events = RefCell::new(Vec::new());
        let mut path = String::new();
        let ret = sub_512770_load_replay_file(
            None,
            "prof",
            &mut path,
            1,
            |_| None,
            || events.borrow_mut().push("free"),
            |_| events.borrow_mut().push("attach"),
            || events.borrow_mut().push("alloc"),
            || true,
            || true,
        );
        assert_eq!(ret, 0);
        assert!(events.borrow().is_empty());
        assert_eq!(path, "profreplay.rp4");

        // 50FF60: i16 truncation of a negative delta and mode gates.
        let mut state = CaptureState::default();
        let p = sub_50ff60_update_capture(&mut state, 2, 2, 0x1FFFF, 3).unwrap();
        assert_eq!((p.v14, p.v21, p.v24), (Some(3), Some(-1), Some(-1)));
        assert_eq!(sub_50ff60_update_capture(&mut state, 1, 3, 0, 0), None);
        assert_eq!(sub_50ff60_update_capture(&mut state, 0, 3, 0, 0), None);

        // 4FB400: a zero budget returns Completed before any probe.
        assert_eq!(
            sub_4fb400_wait_send(
                0,
                || panic!("no pending"),
                || panic!("no abort"),
                || {},
                || panic!("no send")
            ),
            RetrySendOutcome::Completed {
                attempts: 0,
                timeout: 0
            }
        );
        let mut tries = 0;
        let out = sub_4fb400_wait_send(
            2000,
            || true,
            || false,
            || {},
            || {
                tries += 1;
                if tries == 1 {
                    true
                } else {
                    false
                }
            },
        );
        assert_eq!(
            out,
            RetrySendOutcome::SendFailed {
                attempts: 1,
                timeout: 1940
            }
        );

        // 503480: absent slot kinds are left untouched and counted unmarked.
        let mut log = Vec::new();
        let (applied, unmarked) =
            sub_503480_apply(&[0, 9], &[(0, 1)], |s, k, o| log.push((s, k, o)));
        assert_eq!((applied, unmarked), (1, 1));
        assert_eq!(log, vec![(0, 0, 1)]);

        // 504898: bit scan, mask and allocation boundary.
        let (d, lowest, off, masked) = sub_504898_defaults(0x80, 0x1234_5678);
        assert_eq!(d.display, [640, 480, 16, 1]);
        assert_eq!((lowest, off, masked), (7, false, 0x1234_5078));
        assert!(!sub_504898_alloc_ok(27058175));
        assert!(sub_504898_alloc_ok(27058176));
    }

    #[test]
    fn retail_align_upgrade45_helper_boundaries_a() {
        // 4FEB60 control helpers.
        assert_eq!(nfs4_engine::control::approach_u8(0, 255, 16), 16);
        assert_eq!(nfs4_engine::control::approach_u8(240, 255, 16), 255);
        assert_eq!(nfs4_engine::control::approach_steering(0, 100, 16, 4), 16);
        assert_eq!(nfs4_engine::control::approach_steering(-10, 10, 16, 4), -6);
        assert_eq!(nfs4_engine::control::throttle_amount(255), 1.0);
        assert_eq!(nfs4_engine::control::steering_magnitude(-1), 0.0);
        assert_eq!(nfs4_engine::control::steering_magnitude(127), 1.0);

        // 4F60A0: speed gate threshold is strictly > 0.75 and > 0x41200000.
        let base = VelocityResponseInput {
            active: true,
            ptr1140_nonzero: true,
            flags504: 0,
            speed128: 0.75,
            field412: 11.0,
            drag1400: 0.2,
            ptr516: 1.0,
            v33: 0.0,
            flags505: 0,
            low_matrix: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            basis: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            word420: false,
            velocity: [0.0, 1.0, 0.0],
        };
        assert_eq!(sub_4f60a0(&base).velocity, [0.0, 1.0, 0.0]);
        let mut fast = base;
        fast.speed128 = 0.7501;
        fast.field412 = f32::from_bits(0x4120_0001);
        fast.drag1400 = 0.0;
        let out = sub_4f60a0(&fast);
        assert!(out.changed || out.v29 != 0.0);
        assert_eq!(out.v29, 1.0);

        // 4F1120 / 4F0E00: identity + translation and z output.
        let id = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        assert_eq!(
            sub_4f1120(
                [1.0, 2.0, 3.0],
                &id,
                [10.0, 20.0, 30.0],
                &id,
                [1.0, 1.0, 1.0]
            ),
            [12.0, 23.0, 34.0]
        );
        assert_eq!(
            sub_4f0e00(
                [1.0, 2.0, 3.0],
                &id,
                [10.0, 20.0, 30.0],
                &id,
                [1.0, 1.0, 1.0]
            ),
            [12.0, 23.0, 34.0]
        );
        assert_eq!(
            sub_4f1120([4.0, 5.0, 6.0], &[0.0; 9], [0.0; 3], &[0.0; 9], [0.0; 3]),
            [0.0, 0.0, 0.0]
        );

        // 4FD580: boundary at the 0.5/0.67/256 constants and flip wrap.
        let input = SteeringInput {
            heading1100: 0,
            heading1101: 0,
            field212: 100,
            field520: 100,
            field248: 0,
            field524: 0,
            field528: 256,
            field1128: 200,
            field1084: 7.0,
            field1248: 0,
            flip: false,
            track_pos: 10,
            track_speed: 7.0,
            gear_speed_gain: 1.0,
            params: SteeringParams::default(),
        };
        let out = sub_4fd580(&input);
        assert_eq!(
            (out.field524, out.field1128, out.wrapped_pos),
            (-11, 256, 7)
        );
        let mut wrap = input;
        wrap.flip = true;
        wrap.field248 = 1085;
        assert_eq!(sub_4fd580(&wrap).wrapped_pos, 1078);
    }

    #[test]
    fn retail_align_upgrade45_helper_boundaries_b() {
        // 4F77E0 timeline return codes and tail events.
        let base = TimelineFlowInput {
            a1: 0,
            a2: 0,
            f73b0_nonzero: false,
            d7c4bec: 0,
            d7c4bf4: 0,
            in_b38: 0,
            in_b40: 0,
            in_b18: 1,
            w82650e: 0,
            d826518: 0,
        };
        let out = sub_4f77e0(&base);
        assert_eq!(out.ret, 11);
        assert!(out.events.contains(&"sub_54753E"));
        let mut other = base.clone();
        other.d7c4bec = 2;
        other.d7c4bf4 = 4;
        other.in_b38 = 2;
        let out = sub_4f77e0(&other);
        assert_eq!(out.ret, 11);
        assert_eq!(out.out_b38, 2);
        let mut replay = base.clone();
        replay.f73b0_nonzero = true;
        replay.a1 = 1;
        assert_eq!(sub_4f77e0(&replay).ret, 12);
        let mut mode4 = base.clone();
        mode4.d7c4bf4 = 4;
        mode4.in_b38 = 1;
        assert_eq!(sub_4f77e0(&mode4).ret, 11);

        // 4EF520: count at +16, descriptor offsets relative to metadata start.
        let mut data = vec![0u8; 80];
        data[16..20].copy_from_slice(&2u32.to_le_bytes());
        data[20..24].copy_from_slice(&32u32.to_le_bytes());
        data[28..32].copy_from_slice(&32u32.to_le_bytes());
        data[36..38].copy_from_slice(&2u16.to_le_bytes());
        data[38..40].copy_from_slice(&3u16.to_le_bytes());
        let desc = sub_4ef520_descriptors(&data);
        assert_eq!(desc.len(), 2);
        let first = desc[0].as_ref().unwrap();
        assert_eq!((first.width, first.height, first.pixel_offset), (2, 3, 51));

        // 4EF730: 2x3 consumes 8 words after the 2 header words.
        let words = [2u32, 3, 0, 0, 0, 0, 0, 0, 3, 1];
        let rec = sub_4ef730_records(&words, 2);
        assert_eq!(rec[0].as_ref().unwrap().pixel_word_offset, 2);
        assert_eq!(rec[0].as_ref().unwrap().width, 2);
        assert_eq!(rec[1].as_ref().unwrap().pixel_word_offset, 10);
        assert_eq!(sub_4ef730_records(&[0, 0, 5, 5], 2)[0], None);

        // 4EFB80 suffix / palette modulo.
        assert_eq!(sub_4efb80_image_suffix(1, true, "img"), "img00.tga");
        assert_eq!(sub_4efb80_image_suffix(2, true, "img"), "img.art");
        let colors = [[1, 2, 3, 4], [5, 6, 7, 8], [9, 10, 11, 12]];
        assert_eq!(sub_4efb80_palette_color(&colors, 4), Some([5, 6, 7, 8]));
        assert_eq!(sub_4efb80_palette_color(&colors, -1), None);
        assert_eq!(sub_4efb80_palette_color(&[], 0), None);
    }

    #[test]
    fn retail_align_upgrade45_helper_boundaries_c() {
        // 4F64E0 planar distance, coast deltas.
        assert_eq!(sub_4f64e0_planar_distance(-3.0, -4.0), 5.0);
        assert_eq!(sub_4f64e0_planar_distance(0.0, 0.0), 0.0);
        assert_eq!(
            sub_4f64e0_coast_velocity(2.0, false),
            2.0 + f32::from_bits(0xbe9c_f5c3)
        );
        // 4EB5D0 path append and basename replace.
        let sep = char::from(92);
        let prefix = format!("D{sep}A{sep}");
        assert_eq!(
            sub_4eb5d0_paths(&prefix),
            Some((format!("{prefix}carp.txt"), format!("{prefix}car.VIV")))
        );
        assert!(sub_4eb5d0_paths("").is_none());
        // 4EB870 row bases and include predicate.
        assert_eq!(sub_4eb870_row_bases(0), (vec![], vec![]));
        assert!(sub_4eb870_include_car(0, 0, true));
        assert!(!sub_4eb870_include_car(0xffff, 0xffff, true));
        assert!(!sub_4eb870_include_car(4, 4, false));
        // 4FE130 rpm bands and shift candidates.
        assert_eq!(sub_4fe130_rpm_bands(6000), (5000, 5250));
        assert_eq!(sub_4fe130_rpm_bands(0), (0, 0));
        assert_eq!(sub_4fe130_candidates(1, 6, false), (2, 1, 1));
        assert_eq!(sub_4fe130_candidates(5, 6, false), (5, 4, 3));
        assert_eq!(sub_4fe130_candidates(5, 6, true), (5, 4, 3));
        // 4F5B20 first gate strict boundary.
        assert!(!sub_4f5b20_first_gate(-0.1, true, 1, 0.9722222));
        assert!(sub_4f5b20_first_gate(-0.1, true, 1, 1.0));
        assert!(!sub_4f5b20_first_gate(0.0, true, 1, 1.0));
        assert!(!sub_4f5b20_first_gate(-0.1, true, 0, 1.0));
        // 4FCAD0 history copy and guard.
        let mut arr = [0u32; 93];
        for (i, v) in arr.iter_mut().enumerate() {
            *v = i as u32;
        }
        assert!(sub_4fcad0_copy_history(&mut arr, true, false));
        assert_eq!(
            (arr[3], arr[91], arr[22], arr[54], arr[38]),
            (4, 92, 30, 62, 46)
        );
        let before = arr;
        assert!(!sub_4fcad0_copy_history(&mut arr, true, true));
        assert_eq!(arr, before);
        // 4FFA20 reset branch clamp and flags.
        let mut st = Sub4ffa20State {
            progress_1248: 50,
            flag_1252: 1,
            flag_1256: 1,
        };
        let out = sub_4ffa20_reset_branch(&mut st, 0, 1);
        assert_eq!(out, Some(0.0));
        assert_eq!((st.progress_1248, st.flag_1252, st.flag_1256), (0, 0, 0));
        let mut st = Sub4ffa20State {
            progress_1248: 100,
            flag_1252: 1,
            flag_1256: 1,
        };
        assert_eq!(sub_4ffa20_reset_branch(&mut st, 0, 0), None);
        assert_eq!((st.progress_1248, st.flag_1252), (100, 1));
    }

    #[test]
    fn retail_align_upgrade45_helper_boundaries_d() {
        // 511790 menu timing.
        assert_eq!(sub_511790_elapsed_slices(899, 900), 0);
        assert_eq!(sub_511790_elapsed_slices(1019, 900), 0);
        assert_eq!(sub_511790_elapsed_slices(1020, 900), 1);
        assert_eq!(sub_511790_elapsed_slices(0, 1), 0);
        assert!(sub_511790_short_window(599));
        assert!(!sub_511790_short_window(600));
        assert_eq!(sub_511790_reset_row(), [1; 32]);
        assert!(sub_511790_should_fallback(0, 0));
        assert!(sub_511790_should_fallback(1, 1));
        assert!(!sub_511790_should_fallback(1, 0));
        // 5008C0 counter wrap and grip floor.
        assert_eq!(sub_5008c0_step_counter(0, 0xFFFF_FFFF), 1);
        assert_eq!(sub_5008c0_step_counter(1, 5), 6);
        assert_eq!(sub_5008c0_grip_loss(0.0), 0.95);
        assert!((sub_5008c0_grip_loss(1.0) - 0.7).abs() < 1e-6);
        assert_eq!(sub_5008c0_grip_loss(2.0), 0.5);
        // 500AD0 magnitude/limit.
        assert_eq!(sub_500ad0_magnitude(0.0, 0.0), 0.0);
        assert_eq!(sub_500ad0_magnitude(-4.0, 3.0), 5.0);
        assert_eq!(sub_500ad0_reduced_limit(2.0, 0.0), 2.0);
        assert_eq!(sub_500ad0_reduced_limit(2.0, 1.0), 0.0);
        // 5014E0 load/lateral scales.
        assert_eq!(sub_5014e0_load_scale(100.0, 0.0), 100.0);
        assert_eq!(sub_5014e0_load_scale(100.0, 8.0), 0.0);
        assert_eq!(sub_5014e0_lateral_scale(0.0), 0.85);
        assert_eq!(sub_5014e0_lateral_scale(100.0), 0.55);
        assert!((sub_5014e0_lateral_scale(20.0) - (0.85 - 20.0 * 0.0056)).abs() < 1e-6);
        // 5029B0 speed/damping gates.
        assert!(sub_5029b0_speed_gate(0.5, 0.85));
        assert!(!sub_5029b0_speed_gate(0.4999, 0.85));
        assert!(!sub_5029b0_speed_gate(0.5, 0.8499));
        assert!(sub_5029b0_damping_applies(3.99, 0));
        assert!(!sub_5029b0_damping_applies(4.0, 0));
        assert!(!sub_5029b0_damping_applies(0.0, 1));
        assert_eq!(sub_5029b0_damp(100.0), 95.0);
    }

    #[test]
    fn retail_align_upgrade45_helper_boundaries_e() {
        // 50C200 weight/sample/pack.
        assert_eq!(sub_50c200_weight(-1.0), Some(69632));
        assert_eq!(sub_50c200_weight(0.0), Some(0x10000));
        assert_eq!(sub_50c200_weight(1.0), Some(0xF000));
        assert_eq!(sub_50c200_weight(16.0), None);
        assert_eq!(sub_50c200_sample(0x00FFFFFF, 0x10000), [0, 0, 0]);
        assert_eq!(sub_50c200_sample(0x00FF0000, 0x8000), [127, 0, 0]);
        assert_eq!(sub_50c200_pack_blend(0x80102030, [0, 0, 0], 0), 0x80102030);
        assert_eq!(
            sub_50c200_pack_blend(0x80102030, [255 * 4, 255 * 4, 255 * 4], 4),
            0xFFFF_FFFF
        );
        // 51CF00 repeat latch: key 0 clears, exact deadline swallowed, next tick accepted.
        let st = Sub51cf00Repeat {
            last_key: 9,
            deadline: 115,
        };
        assert_eq!(
            sub_51cf00_key_repeat(100, 0, st),
            (
                0,
                Sub51cf00Repeat {
                    last_key: 0,
                    deadline: 0
                }
            )
        );
        assert_eq!(
            sub_51cf00_key_repeat(115, 9, st),
            (
                0,
                Sub51cf00Repeat {
                    last_key: 0,
                    deadline: 0
                }
            )
        );
        assert_eq!(
            sub_51cf00_key_repeat(116, 9, st),
            (
                9,
                Sub51cf00Repeat {
                    last_key: 9,
                    deadline: 121
                }
            )
        );
        assert_eq!(
            sub_51cf00_key_repeat(100, 10, st),
            (
                10,
                Sub51cf00Repeat {
                    last_key: 10,
                    deadline: 115
                }
            )
        );
        assert_eq!(sub_51cf00_scan_action(9), Some(1));
        assert_eq!(sub_51cf00_scan_action(32), Some(4));
        assert_eq!(sub_51cf00_scan_action(0), None);
        // 50BDD0 rate/tighten/integrate and wrap.
        assert_eq!(sub_50bdd0_rate(15.0, 0), 0.5);
        assert_eq!(sub_50bdd0_rate(-15.0, 0), -0.5);
        assert_eq!(sub_50bdd0_tighten(0.2, true), 0.05);
        assert_eq!(sub_50bdd0_tighten(0.02, true), 0.02);
        assert_eq!(sub_50bdd0_tighten(-0.2, true), -0.05);
        assert!((sub_50bdd0_integrate(0.9, 0.5, 4) - 0.4).abs() < 1e-6);
        assert!((sub_50bdd0_integrate(-0.9, 1.0, 4) - 0.1).abs() < 1e-6);
        assert_eq!(sub_50bdd0_integrate(1.0, 0.25, 4), 0.25);
    }

    #[test]
    fn retail_align_upgrade45_helper_boundaries_f() {
        // 51EEA0 panel offsets.
        assert_eq!(sub_51eea0_panel_offset(0), 0);
        assert_eq!(sub_51eea0_panel_offset(-10), -80);
        assert_eq!(sub_51eea0_shift_x(100, 320, -80), 60);
        // 51F3D0 rows / colours / extra rows.
        assert_eq!(sub_51f3d0_row_y(0, 20, 0), 0);
        assert_eq!(sub_51f3d0_primary_color(1), -5_592_406);
        assert_eq!(sub_51f3d0_primary_color(0), -1);
        assert_eq!(sub_51f3d0_marked_color(true), -256);
        assert_eq!(sub_51f3d0_marked_color(false), -1);
        let rows = sub_51f3d0_extra_rows(100, 10, 5, 1, 2, &[true, false]);
        assert_eq!(rows, vec![(1, 110)]);
        // 51F800 filtering and colour columns.
        assert_eq!(sub_51f800_entry(4, 2, 4), None);
        assert_eq!(sub_51f800_entry(4, 2, 5), Some((-1, false)));
        assert_eq!(sub_51f800_entry(4, 1, 5), Some((-5_592_406, true)));
        assert_eq!(sub_51f800_secondary_color(2, false, false), -5_636_096);
        assert_eq!(sub_51f800_secondary_color(2, true, true), -256);
        assert_eq!(sub_51f800_state_color(2, false), -5_636_096);
        assert_eq!(sub_51f800_state_color(0, false), -1);
        // 50EF80 depth helpers.
        assert_eq!(sub_50ef80_safe_w(0.0), 0.000_015_259_022);
        assert_eq!(sub_50ef80_safe_w(-0.0), 0.000_015_259_022);
        let (x, y) = sub_50ef80_screen_xy(10.0, 20.0, 0.5, 100.0, 50.0, 320.0, 240.0);
        assert_eq!((x, y), (820.0, 740.0));
        assert!(sub_50ef80_proceed(&[1, 1, 1, 1, 0, 0, 0, 0]));
        assert!(!sub_50ef80_proceed(&[1; 8]));
        assert_eq!(sub_50ef80_compare(100.0, 120.0), 1);
        assert_eq!(sub_50ef80_compare(120.0, 120.0), 2);
        // 508D70 attach gates.
        assert!(!sub_508d70_requires_direct(49, true, false));
        assert!(sub_508d70_requires_direct(49, true, true));
        assert!(sub_508d70_requires_direct(49, false, false));
        assert!(!sub_508d70_requires_direct(50, false, false));
        assert!(!sub_508d70_requires_direct(50, true, true));
        assert_eq!(sub_508d70_material_kind(true, true), 2);
        assert_eq!(sub_508d70_material_kind(false, true), 1);
        assert_eq!(sub_508d70_material_kind(false, false), 0);
    }

    #[test]
    fn retail_align_upgrade45_helper_boundaries_g() {
        // 5121D0 selector step and wrap.
        assert_eq!(sub_5121d0_mode_count(1), 2);
        assert_eq!(sub_5121d0_mode_count(0), 1);
        assert_eq!(sub_5121d0_decrement_wrap4(0), 3);
        assert_eq!(sub_5121d0_decrement_wrap4(2), 1);
        assert_eq!(sub_5121d0_increment_wrap4(3), (0, 1));
        assert_eq!(sub_5121d0_increment_wrap4(1), (2, 0));
        // 508000 plate name length/extents/placement.
        assert_eq!(sub_508000_name_len(7), 7);
        assert_eq!(sub_508000_name_len(0), 0);
        assert_eq!(sub_508000_name_len(-5), 0);
        assert_eq!(
            sub_508000_extents(&[(true, 0, 0), (false, 16, 20)]),
            (21, 20)
        );
        assert_eq!(
            sub_508000_extents(&[(false, 40, 40), (false, 40, 40)]),
            (64, 32)
        );
        assert_eq!(sub_508000_place(0, 30, 10), (17, 11));
        assert_eq!(sub_508000_place(1, 70, 40), (64, 0));
        assert_eq!(sub_508000_place(2, 30, 10), (17, 43));
        assert_eq!(sub_508000_place(3, 15, 9), (89, 44));
        // 510E30 mode dispatch and reset gates.
        assert_eq!(sub_510e30_mode(0), 0);
        assert_eq!(sub_510e30_mode(1), 1);
        assert_eq!(sub_510e30_mode(-1), 2);
        assert_eq!(sub_510e30_mode(9), 2);
        assert!(sub_510e30_needs_entry_reset(0, 1));
        assert!(!sub_510e30_needs_entry_reset(0, 2));
        assert!(!sub_510e30_needs_entry_reset(1, 1));
        assert!(sub_510e30_needs_exit_reset(1));
        assert!(sub_510e30_needs_exit_reset(3));
        assert!(!sub_510e30_needs_exit_reset(2));
    }
}
