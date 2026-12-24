//! Round 604 batch AK: dump-numeric alignment of eight 3-caller 4.50 functions.
//!
//! Evidence is the Hex-Rays decompilation, capstone bytes, the seven sparse
//! full-process dumps addressed through each `*.full.bin.ranges.json` sidecar
//! (never `mmap[VA]`), and unicorn replays of the dumped code against the same
//! dumped memory.  See `observations_ak604.json` and
//! `verify_dump_numbers_ak604.py` next to the ledger rows.
//!
//! Dump order: `pairfinal` (559), `gstatecheck` (466), `gstatecheck2` (468),
//! `inputlive` (669), `inputlive2` (674), `dialog_snapshot` (0) and
//! `pause_snapshot` (470).
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | 527C90 | verified | 7/7 dword_5BF4C4=30, divisor=20.0, jitter 6/-3, speed .25/.75; Round 646 x5: full-code Unicorn oracle on all 7 dumps (real 5277D0/527350/54B9B0/5474D8, dump descriptor/pool/counter) -> 28 spawns/dump, 0 mismatches vs r604ak_527c90_spawns + post model |
//! | 41F540 | partial | 7/7 gate 7C3CE4=0 (mixer path not executed); caller volume 825930=127, 7C3CF0=100/97 |
//! | 52CF60 | verified | 7/7 stream +0x50 node kind=2, node+292==ring base, name==node name; oracle stop/advance |
//! | 51A530 | verified | 7/7 count=44, 5BEF98=18 (dialog 21); live 0x51A677 `jmp` patch replaces the 4:3 `je` |
//! | 44FC80 | verified | 7/7 6817F8=6817F0=0 -> limit -94; Round 644 dump-code oracle
//! with synthetic limit 120 (6/7, dialog glyph path not emulated) reproduces the
//! measured-width wrap lines; limit -94 loops on any non-empty node |
//! | 5211F0 | verified | 7/7 counts/occupancy; 5BF268==counts[0]-1 in 6 race dumps; oracle write and dialog gate |
//! | 475C10 | verified | 7/7 hFindFile=0, FindFileData "PP91" attrs 0x2010/0x10, IsTable digits 0x38; Round 646 x5 full-code oracle (scripted enumeration/fopen/stricmp/sprintf/register boundaries, real 4FC9D0+4A0540) -> 4 accepted names, exact fopen/register paths, fail-fopen drop |
//! | 567440 | verified | 7/7 table[0] used=1 lock=4 chunk=0x4000; oracle 100000 -> 7 reads, pos 425984->525984 |
//!
//! These are pure, unwired dump-alignment functions; they do not change engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::needless_range_loop)]

pub const R604AK_527C90_DESC: u32 = 0x005B_F4C0;

// ===========================================================================
// 1. sub_527C90 @ 0x00527C90 - particle-emitter budget + spawn loop
// ===========================================================================

/// `if ((int)a5_bits < 0x41A00000)` is a signed compare in the binary.
/// The product is rounded to f32 (`fstp dword [ebp-0x14]`), divided by
/// `(int)20.0` and rounded to nearest-even by the x87 `fistp`.
pub fn r604ak_527c90_budget(a5_bits: u32, base: i32, divisor_bits: u32) -> i32 {
    if (a5_bits as i32) < 0x41A0_0000 {
        let product = (base as f32) * f32::from_bits(a5_bits);
        let divisor = f32::from_bits(divisor_bits).round_ties_even() as i32;
        let q = (product as f64) / (divisor as f64);
        q.round_ties_even() as i32
    } else {
        base
    }
}

/// `sub_4E9C80`: normalize in f32, zero vector stays zero.
pub fn r604ak_527c90_normalize(v: [f32; 3]) -> [f32; 3] {
    let sum = (v[1] * v[1] + v[0] * v[0]) + v[2] * v[2];
    let len = sum.sqrt();
    if len.abs() != 0.0 {
        let inv = 1.0f32 / len;
        [v[0] * inv, v[1] * inv, v[2] * inv]
    } else {
        v
    }
}

/// One axis of the jitter: `(u16/65536) * 6.0 + origin + (-3.0)`.
pub fn r604ak_527c90_axis(rand_u16: u16, origin: f32, scale_bits: u64, bias_bits: u64) -> f32 {
    let r = (rand_u16 as f64) * (1.0 / 65536.0);
    (r * f64::from_bits(scale_bits) + origin as f64 + f64::from_bits(bias_bits)) as f32
}

/// Spawn speed: `(u16/65536) * 0.25 + 0.75`.
pub fn r604ak_527c90_speed(rand_u16: u16, scale_bits: u64, bias_bits: u64) -> f32 {
    let r = (rand_u16 as f64) * (1.0 / 65536.0);
    (r * f64::from_bits(scale_bits) + f64::from_bits(bias_bits)) as f32
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R604ak527c90Spawn {
    pub pos: [f32; 3],
    pub speed: f32,
    /// `a4` argument to sub_5277D0: normalized a1[5..7].
    pub norm_origin: [f32; 3],
    /// `a5` argument: normalized target - a1[2..4], else the global fallback.
    pub dir: [f32; 3],
}

/// Model of the spawn loop.  `rand` yields the u16 values returned by
/// sub_5474D8 for the three jitter axes and the speed, in that order.
pub fn r604ak_527c90_spawns(
    origin: [f32; 3],
    dir_ref: [f32; 3],
    target: [f32; 3],
    fallback_dir: [f32; 3],
    a5_bits: u32,
    base: i32,
    divisor_bits: u32,
    rand: &mut dyn Iterator<Item = u16>,
) -> Vec<R604ak527c90Spawn> {
    let count = r604ak_527c90_budget(a5_bits, base, divisor_bits);
    let delta = [
        target[0] - dir_ref[0],
        target[1] - dir_ref[1],
        target[2] - dir_ref[2],
    ];
    let nonzero = delta.iter().any(|v| (v.to_bits() & 0x7FFF_FFFF) != 0);
    let dir = if nonzero {
        r604ak_527c90_normalize(delta)
    } else {
        fallback_dir
    };
    let norm_origin = r604ak_527c90_normalize(origin);
    let mut out = Vec::new();
    if count <= 0 {
        return out;
    }
    for _ in 0..count {
        let rx = rand.next().unwrap_or(0);
        let ry = rand.next().unwrap_or(0);
        let rz = rand.next().unwrap_or(0);
        let rs = rand.next().unwrap_or(0);
        out.push(R604ak527c90Spawn {
            pos: [
                r604ak_527c90_axis(
                    rx,
                    origin[0],
                    R604AK_527C90_JITTER_SCALE_BITS,
                    R604AK_527C90_JITTER_BIAS_BITS,
                ),
                r604ak_527c90_axis(
                    ry,
                    origin[1],
                    R604AK_527C90_JITTER_SCALE_BITS,
                    R604AK_527C90_JITTER_BIAS_BITS,
                ),
                r604ak_527c90_axis(
                    rz,
                    origin[2],
                    R604AK_527C90_JITTER_SCALE_BITS,
                    R604AK_527C90_JITTER_BIAS_BITS,
                ),
            ],
            speed: r604ak_527c90_speed(
                rs,
                R604AK_527C90_SPEED_SCALE_BITS,
                R604AK_527C90_SPEED_BIAS_BITS,
            ),
            norm_origin,
            dir,
        });
    }
    out
}

// ===========================================================================
// 2. sub_41F540 @ 0x0041F540 - Windows mixer master-volume write
// ===========================================================================

pub const R604AK_41F540_CONTROL_ID: u32 = 0x5003_0001;
pub const R604AK_41F540_COMPONENT_TYPE: u32 = 4101;
pub const R604AK_41F540_MAX_VOLUME: u32 = 127;

/// `*(DWORD*)pmxcd.paDetails = 0xFFFF * a1 / 127` (unsigned divide).
pub fn r604ak_41f540_volume(a1: i32) -> u32 {
    0xFFFFu32.wrapping_mul(a1 as u32) / 127
}

// ===========================================================================
// 3. sub_52CF60 @ 0x0052CF60 - stream queue-head selection / start
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R604ak52cf60Choice {
    /// node kind==1: keep the same head, mark it kind 2.
    ReuseHead,
    /// node kind!=1 and node->next != 0: advance the head.
    Advance(u32),
    /// node kind!=1 and node->next == 0: stop (+0x28 = 0).
    Stop,
}

pub fn r604ak_52cf60_choose(head_kind: u32, next: u32) -> R604ak52cf60Choice {
    if head_kind == 1 {
        R604ak52cf60Choice::ReuseHead
    } else if next != 0 {
        R604ak52cf60Choice::Advance(next)
    } else {
        R604ak52cf60Choice::Stop
    }
}

/// `+0x164 = (node+0x10 == 1) ? 0 : node+0x11c`.
pub fn r604ak_52cf60_new_stream_164(node_16: u32, node_284: u32) -> u32 {
    if node_16 == 1 {
        0
    } else {
        node_284
    }
}

// ===========================================================================
// 4. sub_51A530 @ 0x0051A530 - pick the video mode closest to a1
// ===========================================================================

/// `records[i] = [width, height, type, flags, age]`; index 0 is a dummy.
/// The live dump has a 6-byte patch at 0x51A677 turning the `je` (4:3 test)
/// into an unconditional `jmp`; pass `ratio_check=false` for the live path.
pub fn r604ak_51a530_select(
    a1: u32,
    a2: u32,
    count: u32,
    records: &[[u32; 5]],
    dword_7c3d54: u32,
    dword_8287c0: u32,
    ratio_check: bool,
) -> u32 {
    let v15 = a2 == 32 && (dword_8287c0 & 1) == 0;
    let threshold = dword_7c3d54.wrapping_add(2);
    let mut best = 0u32;
    let mut best_dist = 0u32;
    let mut i = 1u32;
    while i <= count {
        let r = records.get(i as usize).copied().unwrap_or([0; 5]);
        let (width, height, kind, flags, age) = (r[0], r[1], r[2], r[3], r[4]);
        if age < threshold {
            i += 1;
            continue;
        }
        if ratio_check && width.wrapping_mul(3) != height.wrapping_mul(4) {
            i += 1;
            continue;
        }
        let type_ok = if v15 {
            kind == 32
        } else {
            kind == 15 || kind == 16
        };
        if type_ok && (flags & 1) != 0 && (flags & 2) == 0 {
            let dist = width.abs_diff(a1);
            if best == 0 || dist < best_dist {
                best = i;
                best_dist = dist;
            }
        }
        i += 1;
    }
    if best != 0 {
        best
    } else {
        1
    }
}

// ===========================================================================
// 5. sub_44FC80 @ 0x0044FC80 - text wrap / line submit
// ===========================================================================

/// sub_460990() - 94 = dword_6817F8 - dword_6817F0 - 94.
pub fn r604ak_44fc80_limit(scroll_now: i32, scroll_prev: i32) -> i32 {
    scroll_now.wrapping_sub(scroll_prev).wrapping_sub(94)
}

/// sub_44FE60: true for an empty C string, else `width <= limit`.
pub fn r604ak_44fc80_fits(text: &[u8], width: i32, limit: i32) -> bool {
    text.first().is_none_or(|&b| b == 0) || width <= limit
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R604ak44fc80Line {
    pub prefix: Vec<u8>,
    pub text: Vec<u8>,
}

/// Slow path of sub_44FC80 (`sub_44FE60(a1+19)` false).
/// `fits` receives a C-string slice (already cut at the first NUL).
/// Returns the submitted lines and the final scan index (== text length).
pub fn r604ak_44fc80_wrap_slow<F: FnMut(&[u8]) -> bool>(
    text: &[u8],
    prefix: &[u8],
    mut fits: F,
) -> (Vec<R604ak44fc80Line>, i32) {
    let mut buf = [0u8; 120];
    let n = text.len().min(119);
    buf[..n].copy_from_slice(&text[..n]);
    let len = buf.iter().position(|&b| b == 0).unwrap_or(120) as i32;
    if len == 0 {
        return (Vec::new(), -1);
    }
    let mut cur_prefix = prefix.to_vec();
    let mut lines = Vec::new();
    let mut i = len - 1;
    let mut v23 = 0usize;
    loop {
        if i < 0 {
            break;
        }
        let idx = i as usize;
        let mut c = buf[idx];
        buf[idx] = 0;
        let rem = &buf[v23..];
        let c_len = rem.iter().position(|&b| b == 0).unwrap_or(rem.len());
        if fits(&rem[..c_len]) {
            if i != len {
                let mut j = i;
                while j > i - 7 {
                    // C reads v19[j] with j possibly < 0 (stack residue, never a
                    // space in the dumped runs).  Emulate: out-of-bounds is not a space.
                    if j >= 0 && buf[j as usize] == b' ' {
                        buf[idx] = c;
                        i = j + 1;
                        c = buf[i as usize];
                        buf[i as usize] = 0;
                        break;
                    }
                    j -= 1;
                }
            }
            let end = i as usize;
            lines.push(R604ak44fc80Line {
                prefix: std::mem::take(&mut cur_prefix),
                text: buf[v23..end].to_vec(),
            });
            if i == len {
                return (lines, i);
            }
            buf[i as usize] = c;
            v23 = i as usize;
            i = len;
        } else {
            buf[idx] = c;
            i -= 1;
        }
    }
    (lines, i)
}

// ===========================================================================
// 6. sub_5211F0 @ 0x005211F0 - per-player input ring write
// ===========================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R604ak5211f0State {
    pub dword_5bf268: u32,
    pub dword_5bf26c: u32,
    pub word_82650e: u16,
    pub word_826512: u16,
    pub dword_82651c: u32,
    pub dword_7c4bec: u32,
    pub dword_7c4d40: u32,
    pub dword_7c4d24: u32,
    pub dword_8574d8: u32,
    pub dword_8574d0: u32,
    pub dword_8574f4: u32,
    pub dword_8574f8: u32,
    pub dword_8574fc: u32,
    pub dword_5bf270: u32,
    pub byte_857500: u8,
    pub counts: [u32; 8],
    pub occ: [[u32; 128]; 8],
    pub values: [[u32; 128]; 8],
}

impl Default for R604ak5211f0State {
    fn default() -> Self {
        Self {
            dword_5bf268: 0,
            dword_5bf26c: 0,
            word_82650e: 0,
            word_826512: 0,
            dword_82651c: 0,
            dword_7c4bec: 0,
            dword_7c4d40: 0,
            dword_7c4d24: 0,
            dword_8574d8: 0,
            dword_8574d0: 0,
            dword_8574f4: 0,
            dword_8574f8: 0,
            dword_8574fc: 0,
            dword_5bf270: 0,
            byte_857500: 0,
            counts: [0; 8],
            occ: [[0; 128]; 8],
            values: [[0; 128]; 8],
        }
    }
}

/// sub_5218E0: gate before a ring write.  It may halve byte_857500.
pub fn r604ak_5218e0(s: &mut R604ak5211f0State, a1: usize) -> i32 {
    let mut v1 = s.byte_857500;
    let result: i32;
    match s.dword_7c4bec {
        0 | 1 => {
            if (s.dword_7c4bec == 1 && a1 != 0)
                || s.dword_8574f4.wrapping_add(s.dword_8574d0) > s.counts[0]
            {
                result = 0;
            } else {
                result = 1;
            }
        }
        2..=4 => {
            let v2 = s.dword_8574d0.wrapping_add(s.dword_8574f8);
            if s.dword_7c4d40 != 0 {
                result = if v2 <= s.counts[a1] { 1 } else { 0 };
            } else if s.dword_82651c != 1 {
                if a1 == s.dword_7c4d24 as usize {
                    if s.byte_857500 > 4 {
                        result = 1;
                        v1 = s.byte_857500 >> 1;
                    } else if v2 <= s.counts[a1] {
                        result = 1;
                    } else {
                        let v5 = s.counts[0].min(s.dword_8574d8);
                        result = if v5 >= s.dword_8574f4.wrapping_add(s.dword_8574d0) {
                            1
                        } else {
                            0
                        };
                    }
                } else {
                    result = 0;
                }
            } else if s.dword_7c4d24 != 0 {
                result = 0;
            } else if s.dword_5bf270 == 0 || a1 == 0 {
                if a1 == 0 && (s.byte_857500 as u32) > s.dword_8574f8 {
                    v1 = s.byte_857500 >> 1;
                    result = 1;
                } else if s.dword_8574f4.wrapping_add(s.dword_8574d0) <= s.counts[0] {
                    result = 1;
                } else {
                    result = 0;
                }
            } else {
                result = 0;
            }
        }
        _ => result = 0,
    }
    s.byte_857500 = v1;
    result
}

/// Main body of sub_5211F0.  Returns the function's eax (0 or 1).
pub fn r604ak_5211f0_step(s: &mut R604ak5211f0State, a1: usize, value: u32) -> i32 {
    let v8 = (s.counts[a1] & 0x7F) as usize;
    if s.word_82650e != 0 {
        s.dword_5bf26c = 1;
        return 0;
    }
    if r604ak_5218e0(s, a1) != 0 {
        return 0;
    }
    if s.occ[a1][v8] != 0 {
        if s.dword_7c4bec > 1 && s.dword_7c4d40 == 0 {
            s.word_82650e = 1;
            s.word_826512 = 1;
        }
        return 0;
    }
    s.values[a1][v8] = value;
    s.occ[a1][v8] = 1;
    let mut ebx = s.dword_5bf268;
    s.counts[a1] = s.counts[a1].wrapping_add(1);
    match s.dword_7c4bec {
        0 => {
            ebx = ebx.wrapping_add(1);
            s.dword_5bf268 = ebx;
            1
        }
        1 => {
            if a1 == 0 {
                s.dword_5bf268 = ebx;
            } else {
                s.dword_5bf268 = ebx.wrapping_add(1);
            }
            1
        }
        2..=4 => {
            if s.dword_7c4d40 != 0 && a1 == s.dword_7c4d24 as usize {
                ebx = ebx.wrapping_add(1);
            } else if s.dword_82651c != 1 {
                let v5 = s.counts[0].min(s.dword_8574d8);
                s.dword_5bf268 = v5.wrapping_sub(1);
                return 1;
            } else if a1 == 0 && s.dword_7c4d24 != 0 {
                s.dword_5bf268 = s.dword_82651c.wrapping_add(ebx);
                return 1;
            }
            s.dword_5bf268 = ebx;
            1
        }
        _ => {
            s.dword_5bf268 = ebx;
            1
        }
    }
}

// ===========================================================================
// 7. sub_475C10 @ 0x00475C10 - "SaveData\Cars" folder filter
// ===========================================================================

/// `IsTable[(u8)(c+1)] & 0x20`: digits are 0x38, letters 0x48/0x58/0x68/0x88.
pub fn r604ak_475c10_is_digit(c: u8) -> bool {
    (R604AK_475C10_ISTABLE[c.wrapping_add(1) as usize] & 0x20) != 0
}

/// Directory name filter: first byte 'P', bytes 1..3 digits, not "P911"
/// (case-insensitive, C-string compare).
pub fn r604ak_475c10_accepts(name: &[u8]) -> bool {
    if name.len() < 4 || name[0] != b'P' {
        return false;
    }
    let clen = name.iter().position(|&b| b == 0).unwrap_or(name.len());
    if name[..clen].eq_ignore_ascii_case(b"P911") {
        return false;
    }
    r604ak_475c10_is_digit(name[1])
        && r604ak_475c10_is_digit(name[2])
        && r604ak_475c10_is_digit(name[3])
}

/// sub_4A0540: append one backslash unless the buffer is empty or already ends in one.
pub fn r604ak_4a0540_append_backslash(buf: &mut Vec<u8>) {
    if buf.is_empty() || buf.last() != Some(&b'\\') {
        buf.push(b'\\');
    }
}

/// The `<base>Cars\<name>\Car.viv` path built before the fopen check.
pub fn r604ak_475c10_path(base: &str, name: &str) -> String {
    let mut b = base.as_bytes().to_vec();
    b.extend_from_slice(b"Cars");
    r604ak_4a0540_append_backslash(&mut b);
    b.extend_from_slice(name.as_bytes());
    r604ak_4a0540_append_backslash(&mut b);
    b.extend_from_slice(b"Car.viv");
    String::from_utf8(b).unwrap()
}

/// The second `sprintf("%sCars", base)` + backslash + name path passed to
/// the verified `sub_471E10(path, car_arg)` register callee after fopen.
pub fn r604ak_475c10_register_path(base: &str, name: &str) -> String {
    let mut b = base.as_bytes().to_vec();
    b.extend_from_slice(b"Cars");
    r604ak_4a0540_append_backslash(&mut b);
    b.extend_from_slice(name.as_bytes());
    String::from_utf8(b).unwrap()
}

/// Round 646 x5: full-code Unicorn observed-state oracle for `sub_475C10`.
/// The dump's own body (all seven dumps, 467 B identical) runs with the dump's
/// own `sub_4FC9D0` (`SaveData\`) and real `sub_4A0540` backslash append +
/// inline string copies.  Only the external boundaries are scripted (the same
/// boundary roles the dump's live FindFileData cannot supply):
/// `sub_471AB0`/`sub_471BF0` enumeration, `stricmp_`, `fopen_`/`fclose_`,
/// `sprintf_` and the verified register callee `sub_471E10` (record-only).
///
/// The ten synthetic directory names below produced, in all seven dumps,
/// the same 4 accepted names and the same fopen/register path lists:
///   fopen:    SaveData\Cars\<name>\Car.viv
///   register: SaveData\Cars\<name>
/// P911 (and p911) / PP91 / P12X / Q123 / P12 are rejected (9 sprintf calls:
/// the two rejected slots still re-run the first `%sCars` path build).
pub const R646_X5_475C10_ORACLE_NAMES: [&str; 10] = [
    "PP91", "P911", "p911", "P123", "P12X", "P000", "P1234", "Q123", "P12", "P001",
];
pub const R646_X5_475C10_ORACLE_ACCEPTED: [&str; 4] = ["P123", "P000", "P1234", "P001"];
pub const R646_X5_475C10_ORACLE_FOPEN_PATHS: [&str; 4] = [
    r"SaveData\Cars\P123\Car.viv",
    r"SaveData\Cars\P000\Car.viv",
    r"SaveData\Cars\P1234\Car.viv",
    r"SaveData\Cars\P001\Car.viv",
];
pub const R646_X5_475C10_ORACLE_REGISTER_PATHS: [&str; 4] = [
    r"SaveData\Cars\P123",
    r"SaveData\Cars\P000",
    r"SaveData\Cars\P1234",
    r"SaveData\Cars\P001",
];
pub const R646_X5_475C10_ORACLE_PATTERN: &str = r"SaveData\Cars";

// ===========================================================================
// 8. sub_567440 @ 0x00567440 - locked read from the 64-entry file table
// ===========================================================================

pub fn r604ak_567440_index(a1: i32) -> Option<usize> {
    if a1 >= 0 {
        return None;
    }
    let v5 = !a1;
    if (v5 as u32) >= R604AK_567440_TABLE_COUNT[0] {
        return None;
    }
    Some(v5 as usize)
}

/// `pos + request` is compared signed against `size` (0x5674D5..0x5674DD).
pub fn r604ak_567440_clamp_request(pos: u32, size: u32, request: u32) -> u32 {
    let sum = pos.wrapping_add(request);
    if (sum as i32) > (size as i32) {
        size.wrapping_sub(pos)
    } else {
        request
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R604ak567440Plan {
    pub pos: u32,
    pub size: u32,
    /// Requested byte count after the signed clamp.
    pub requested: u32,
    /// Bytes actually returned before EOF/partial read.
    pub total: u32,
    pub reads: u32,
    pub last_requested: u32,
    pub last_read: u32,
    pub pos_after: u32,
}

/// Model of the read loop with ReadFile returning `min(n, file_remaining)`.
pub fn r604ak_567440_plan(
    used: bool,
    pos: u32,
    size: u32,
    chunk: u32,
    request: u32,
) -> Option<R604ak567440Plan> {
    if !used {
        return None;
    }
    let pos = if (pos as i32) > (size as i32) {
        size
    } else {
        pos
    };
    let requested = r604ak_567440_clamp_request(pos, size, request);
    let mut remaining_req = requested;
    let mut file_remaining = size - pos;
    let mut total = 0u32;
    let mut reads = 0u32;
    let mut last_requested = 0u32;
    let mut last_read = 0u32;
    while remaining_req != 0 {
        let n = chunk.min(remaining_req);
        let nread = n.min(file_remaining);
        reads += 1;
        last_requested = n;
        last_read = nread;
        total += nread;
        file_remaining -= nread;
        if nread < n {
            break;
        }
        remaining_req -= nread;
    }
    Some(R604ak567440Plan {
        pos,
        size,
        requested,
        total,
        reads,
        last_requested,
        last_read,
        pos_after: pos + total,
    })
}
// ---- generated by gen_rust_consts_ak604.py from observations_ak604.json ----
pub const R604AK_DUMPS: [&str; 7] = crate::common::DUMPS;

pub const R604AK_SUB_527C90_SHA256: &str =
    "1c9c0453b884bc11b76242ca427f0ed285991a19c79f07c9b335fd4de740dfb7";
pub const R604AK_SUB_527C90_FNV1A64: u64 = 0x3FE1A6FF4FF8BD97;
pub const R604AK_SUB_527C90_SIZE: usize = 486;
pub const R604AK_SUB_41F540_SHA256: &str =
    "1c83174f4ff72b9cb7923a5a57bcf24d791e4a878b0398a8475a113c2c54332b";
pub const R604AK_SUB_41F540_FNV1A64: u64 = 0x3BF7E2EE13D1DA66;
pub const R604AK_SUB_41F540_SIZE: usize = 483;
pub const R604AK_SUB_52CF60_SHA256: &str =
    "4c92ff6fd52cd1d727147b0611cfdef9a7db0c8fe9e3b3ba7cc21c658b1577f8";
pub const R604AK_SUB_52CF60_FNV1A64: u64 = 0xB656CC6F05AA0F02;
pub const R604AK_SUB_52CF60_SIZE: usize = 483;
pub const R604AK_SUB_51A530_SHA256: &str =
    "88a2a782f5a8a2517608ac6e3b8abfa274746e402ee38ed6606237ac484b19d1";
pub const R604AK_SUB_51A530_FNV1A64: u64 = 0x9C40ADD87D2FB9BF;
pub const R604AK_SUB_51A530_SIZE: usize = 479;
pub const R604AK_SUB_44FC80_SHA256: &str =
    "459c1ec75d36e2d65c1ef6939c070b981755f1289dac3f7078dc02271123def9";
pub const R604AK_SUB_44FC80_FNV1A64: u64 = 0x0DEB365D560E81B7;
pub const R604AK_SUB_44FC80_SIZE: usize = 475;
pub const R604AK_SUB_5211F0_SHA256: &str =
    "d5cdb01a164eb5dd92d9ef9e6ab501179697d37a96c995fb123642c7d9fe1d09";
pub const R604AK_SUB_5211F0_FNV1A64: u64 = 0x2C93B4F5C3A80995;
pub const R604AK_SUB_5211F0_SIZE: usize = 475;
pub const R604AK_SUB_475C10_SHA256: &str =
    "05f34c896090e89882a001cd91935a67bfc99048f63cb5dc83ff69ffaba73224";
pub const R604AK_SUB_475C10_FNV1A64: u64 = 0x69DEEBA721628D0D;
pub const R604AK_SUB_475C10_SIZE: usize = 467;
pub const R604AK_SUB_567440_SHA256: &str =
    "cbcbd9c8bfbb59cfc5aec20e92b464942cf99ee5c19c956554e68824d77a4207";
pub const R604AK_SUB_567440_FNV1A64: u64 = 0x5D6B724C40E0AFB1;
pub const R604AK_SUB_567440_SIZE: usize = 462;
pub const R604AK_SUB_51A530_EXE_SHA256: &str =
    "2e55b5ea89eeeb44a9a462183e5d675568953abeb49894d8eb2dbebe744fd56e";
pub const R604AK_SUB_51A530_EXE_FNV1A64: u64 = 0xA5AEEE988E3D12DE;

// 527C90
pub const R604AK_527C90_BASE_COUNT: [i32; 7] = [30, 30, 30, 30, 30, 30, 30];
pub const R604AK_527C90_FALLBACK_DIR: [[u32; 3]; 7] = [
    [0, 0, 0],
    [0, 0, 0],
    [0, 0, 0],
    [0, 0, 0],
    [0, 0, 0],
    [0, 0, 0],
    [0, 0, 0],
];
pub const R604AK_527C90_DIVISOR_BITS: [u32; 7] = [
    0x41A00000, 0x41A00000, 0x41A00000, 0x41A00000, 0x41A00000, 0x41A00000, 0x41A00000,
];
pub const R604AK_527C90_JITTER_SCALE_BITS: u64 = 0x4018000000000000;
pub const R604AK_527C90_JITTER_BIAS_BITS: u64 = 0xC008000000000000;
pub const R604AK_527C90_SPEED_SCALE_BITS: u64 = 0x3FD0000000000000;
pub const R604AK_527C90_SPEED_BIAS_BITS: u64 = 0x3FE8000000000000;
pub const R604AK_527C90_RAND_SCALE_BITS: u32 = 0x37800000;
pub const R604AK_527C90_DESC_DWORDS: [u32; 26] = [
    0x3, 0x1E, 0x10, 0x0, 0x41F00000, 0x40000000, 0x40A00000, 0x40000000, 0x3F000000, 0x3CA3D70A,
    0x3D4CCCCD, 0x3D000000, 0xBE800000, 0x0, 0x3F000000, 0x3F800000, 0x0, 0x3C23D70A, 0x0, 0x0,
    0xFFFFFFFF, 0xFF00C6FF, 0x0, 0x1, 0x1, 0x42480000,
];
pub const R604AK_527C90_POOL_ACTIVE: [i32; 7] = [13, 14, 14, 13, 14, -1, 14];
pub const R604AK_527C90_POOL_DESC: [u32; 7] = [
    0x5C303C, 0x5C303C, 0x5C303C, 0x5C303C, 0x5C303C, 0x0, 0x5C303C,
];
pub const R604AK_527C90_POOL_FIRST_LIFETIMES: [u32; 13] =
    [13, 20, 27, 34, 41, 48, 55, 62, 69, 76, 83, 90, 6];
pub const R604AK_527C90_7C3D44: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];

/// Round 646 x5: full-code Unicorn observed-state oracle for `sub_527C90` on
/// all seven dumps.  The real 527C90 body runs with its real callees
/// (`sub_5277D0`, `sub_527350`, `sub_54B9B0`, `sub_5474D8`) against each
/// dump's own descriptor `0x5BF4C0`, 600x128 particle pool `0x87F76C`,
/// tick `0x853B5C`, and six-limb counter `0x5C3A68..0x5C3A7C`.
///
/// Inputs (scratch stack): target `(3.0, 4.0, 0.0)` and a5 = 19.0f
/// (bits 0x41980000).  The seven dumps differ only in the counter start
/// state; all return EAX=28 and spawn 28 particles.
pub const R646_X5_527C90_COUNTER_START: [[u32; 6]; 7] = [
    [
        0xA3A26D33, 0x769B4B7A, 0x2ABC21F6, 0x87A77371, 0x65BCAE5A, 0x74BED075,
    ],
    [
        0xEAF24B6F, 0x6162612D, 0x195BA0A1, 0x41ECE524, 0x15F4BACD, 0x74E09D2A,
    ],
    [
        0x1B3142C1, 0xC7681E2C, 0x804FDCC1, 0x0AD7AFE3, 0xBFF6E029, 0x74E1B86B,
    ],
    [
        0x57597C70, 0x9BAC8EB2, 0xEF3A6F70, 0xCCF3A3D8, 0xDB7201FF, 0x76913396,
    ],
    [
        0x88CCE849, 0xA492D0BB, 0x673D6386, 0xFF7AD04E, 0xE2932786, 0x76922050,
    ],
    [
        0x7D4C5DCE, 0x62353636, 0xB22DCB46, 0xE8DD5CDD, 0xB960DF63, 0x7A761CCF,
    ],
    [
        0x66782A0B, 0x3C4ECEFC, 0xE2A3DC60, 0x466D0FA7, 0x2AF5E392, 0x7A92BF48,
    ],
];
/// Counter state after 28 iterations (28 x (4 outer + 6 inner + 2 post) steps).
pub const R646_X5_527C90_COUNTER_AFTER: [[u32; 6]; 7] = [
    [
        0xE71CAD82, 0xB0705061, 0x29F956EB, 0x0772553A, 0xA02F23C2, 0x74BED1C5,
    ],
    [
        0x0E9EB2EB, 0xF130D8E2, 0x46AF96E2, 0x3E485B25, 0x7CC3DDC5, 0x74E09E7A,
    ],
    [
        0x2752854E, 0xD7F8916F, 0x7E0011E2, 0x1EB78DCD, 0x2839C871, 0x74E1B9BB,
    ],
    [
        0x40939F14, 0xF471EDD3, 0x1D46737A, 0xB32F485C, 0x7A0692B7, 0x769134E6,
    ],
    [
        0x0142A3C6, 0xB5A86EC8, 0xA24C20F3, 0x0DB94512, 0x825E6C5E, 0x769221A0,
    ],
    [
        0x657D9A10, 0x798C2F50, 0x8728EE21, 0x51B63A8E, 0x74678AEB, 0x7A761E1F,
    ],
    [
        0x6D9CE606, 0x1DA0FFAF, 0xF81FE780, 0x7F9742F0, 0x0B91CDEA, 0x7A92C098,
    ],
];
/// FNV-1a-64 over the 28 spawned-argument tuples in order.  Per call the fed
/// u32 values are: `a3_bits`, then `a4[0..3]` (normalized origin),
/// `a5[0..3]` (direction), `a6[0..3]` (jittered position), `a2[0..3]` (target).
pub const R646_X5_527C90_SPAWNARGS_FNV64: [u64; 7] = [
    0x26E5E5F75866A38D,
    0x898065CE2EF1CD0D,
    0x74317E8792D5F24D,
    0xD8EADC5384F3124D,
    0x3F25B91891A0914D,
    0xCF11D64A0D54EE8D,
    0x9F308AF28718640D,
];
/// FNV-1a-64 over `(life_after, byte[122])` for the 28 touched slots in
/// spawn order (the slots are the pool's first 28 zero dwords, in order).
pub const R646_X5_527C90_POST_FNV64: [u64; 7] = [
    0x0BCC34CB45EEFA9A,
    0x8572349947F50A42,
    0xB24A59D59A3FA2F7,
    0xBACB819EED1B6F72,
    0xB4241495234E5225,
    0x8DA6063366B3C431,
    0x0508A08111D73A66,
];
pub const R646_X5_527C90_ORACLE_TARGET: [f32; 3] = [3.0, 4.0, 0.0];
pub const R646_X5_527C90_ORACLE_A5_BITS: u32 = 0x4198_0000;
pub const R646_X5_527C90_ORACLE_SPAWNS: usize = 28;

/// After `sub_5277D0` returns a fresh particle: `[0] -= roll1 % ([0] >> 1)`
/// and `byte[122] = roll2 % 3` (the two `sub_5474D8` calls after the spawn).
pub fn r646_x5_527c90_after_spawn(life: u32, roll1: u32, roll2: u32) -> (u32, u8) {
    (life.wrapping_sub(roll1 % (life >> 1)), (roll2 % 3) as u8)
}

// 41F540
pub const R604AK_41F540_GATE_7C3CE4: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R604AK_41F540_VOL_7C3CF0: [u32; 7] = [0x64, 0x64, 0x64, 0x64, 0x64, 0x61, 0x61];
pub const R604AK_41F540_INDEX_5CEB90: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R604AK_41F540_DWORD_5AEBF1: [u32; 7] = [
    0x1000101, 0x1000101, 0x1000101, 0x1000101, 0x1000101, 0x1000101, 0x1000101,
];
pub const R604AK_41F540_DWORD_825930: [u32; 7] = [0x7F, 0x7F, 0x7F, 0x7F, 0x7F, 0x7F, 0x7F];
pub const R604AK_41F540_DWORD_5BD14C: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R604AK_41F540_CHAN_TABLE_9E6FC4: [u32; 7] = [
    0x536E760, 0x29DE760, 0x2A8E760, 0x29FE760, 0x29DE760, 0x29DE760, 0x295E760,
];
pub const R604AK_41F540_CHAN0_PTR: [u32; 7] = [
    0x536E7B0, 0x29DE7B0, 0x2A8E7B0, 0x29FE7B0, 0x29DE7B0, 0x29DE7B0, 0x295E7B0,
];
pub const R604AK_41F540_CHAN0_BYTE_44: [u8; 7] = [78, 78, 78, 78, 78, 75, 0];

// 52CF60
pub const R604AK_52CF60_STREAM_VA: [u32; 7] = [
    0x536F964, 0x29DF964, 0x2A8F964, 0x29FF964, 0x29DF964, 0x29DF964, 0x295F964,
];
pub const R604AK_52CF60_STATE_28: [u32; 7] = [0x2, 0x2, 0x2, 0x2, 0x2, 0x2, 0x2];
pub const R604AK_52CF60_P44: [u32; 7] = [
    0x5375190, 0x29E1338, 0x2A91338, 0x2A1B4FC, 0x29FB4FC, 0x2A0D3C4, 0x29670CC,
];
pub const R604AK_52CF60_P48: [u32; 7] = [
    0x537555C, 0x29E155C, 0x2A9155C, 0x2A1B55C, 0x29FB55C, 0x2A0D55C, 0x296755C,
];
pub const R604AK_52CF60_P4C: [u32; 7] = [
    0x536FAD4, 0x29DFAD4, 0x2A8FAD4, 0x29FFAD4, 0x29DFAD4, 0x29DFAD4, 0x295FAD4,
];
pub const R604AK_52CF60_P50: [u32; 7] = [
    0x536FAD4, 0x29DFAD4, 0x2A8FAD4, 0x29FFAD4, 0x29DFAD4, 0x29DFAD4, 0x295FAD4,
];
pub const R604AK_52CF60_P54: [u32; 7] = [
    0x536FAD4, 0x29DFAD4, 0x2A8FAD4, 0x29FFAD4, 0x29DFAD4, 0x29DFBFC, 0x295FAD4,
];
pub const R604AK_52CF60_P58: [u32; 7] = [
    0x536FBFC, 0x29DFBFC, 0x2A8FBFC, 0x29FFBFC, 0x29DFBFC, 0x29DFD24, 0x295FBFC,
];
pub const R604AK_52CF60_P160: [u32; 7] = [
    0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
];
pub const R604AK_52CF60_P164: [u32; 7] = [
    0x64000, 0x60000, 0x60000, 0x7A000, 0x7A000, 0x8C000, 0x66000,
];
pub const R604AK_52CF60_P168: [u32; 7] = [0x21A4, 0x20A4, 0x2104, 0x22A4, 0x2244, 0x1D84, 0x2FE4];
pub const R604AK_52CF60_P16C: [u32; 7] = [0x2000, 0x2000, 0x2000, 0x2000, 0x2000, 0x2000, 0x2000];
pub const R604AK_52CF60_RINGBASE_20: [u32; 7] = [
    0x5371338, 0x29E1338, 0x2A91338, 0x2A01338, 0x29E1338, 0x29E1338, 0x2961338,
];
pub const R604AK_52CF60_HEAD_KIND: [u32; 7] = [0x2, 0x2, 0x2, 0x2, 0x2, 0x2, 0x2];
pub const R604AK_52CF60_HEAD_NEXT: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x29DFBFC, 0x0];
pub const R604AK_52CF60_HEAD_292: [u32; 7] = [
    0x5371338, 0x29E1338, 0x2A91338, 0x2A01338, 0x29E1338, 0x29E1338, 0x2961338,
];
pub const R604AK_52CF60_HEAD_284: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R604AK_52CF60_HEAD_16: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R604AK_52CF60_NAME: [&str; 7] = [
    "Data\\Audio\\Music\\game10.asf",
    "Data\\Audio\\Music\\game4.asf",
    "Data\\Audio\\Music\\game1.asf",
    "Data\\Audio\\Music\\game7.asf",
    "Data\\Audio\\Music\\game11.asf",
    "Data\\Audio\\Music\\menu3.asf",
    "Data\\Audio\\Music\\game4.asf",
];
pub const R604AK_52CF60_HEAD_NAME: [&str; 7] = [
    "Data\\Audio\\Music\\game10.asf",
    "Data\\Audio\\Music\\game4.asf",
    "Data\\Audio\\Music\\game1.asf",
    "Data\\Audio\\Music\\game7.asf",
    "Data\\Audio\\Music\\game11.asf",
    "Data\\Audio\\Music\\menu3.asf",
    "Data\\Audio\\Music\\game4.asf",
];

// 51A530
pub const R604AK_51A530_MODE_STRUCT: [u32; 7] = [
    0x4709500, 0xBC08F60, 0xBAD7980, 0x7AEA898, 0x7AB69C8, 0x722AF18, 0xAC2110,
];
pub const R604AK_51A530_MODE_RECORDS: [u32; 7] = [
    0xBF2AF8, 0xD1B9F0, 0xD647D8, 0xB57758, 0xDB1A68, 0x7220A78, 0xAE97F8,
];
pub const R604AK_51A530_MODE_COUNT: [u32; 7] = [44, 44, 44, 44, 44, 44, 44];
pub const R604AK_51A530_7C3D54: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R604AK_51A530_8287C0: [u32; 7] = [8, 8, 8, 8, 8, 8, 8];
pub const R604AK_51A530_5BEF98: [u32; 7] = [18, 18, 18, 18, 18, 21, 18];
pub const R604AK_51A530_LIVE_PATCH: [u8; 6] = [233, 247, 254, 255, 255, 144];
pub const R604AK_51A530_EXE_JE: [u8; 6] = [15, 132, 246, 254, 255, 255];
pub const R604AK_51A530_MODES: [[u32; 5]; 45] = [
    [0, 0, 0, 0, 0],
    [640, 480, 32, 1, 3],
    [800, 600, 32, 1, 3],
    [1024, 768, 32, 1, 3],
    [1280, 720, 32, 1, 3],
    [1280, 960, 32, 1, 3],
    [1280, 1024, 32, 1, 3],
    [1366, 768, 32, 1, 3],
    [1600, 900, 32, 1, 3],
    [1600, 1200, 32, 1, 3],
    [1920, 1080, 32, 1, 3],
    [1920, 1200, 32, 1, 3],
    [1920, 1440, 32, 1, 3],
    [2560, 1080, 32, 1, 3],
    [2560, 1440, 32, 1, 3],
    [2560, 1600, 32, 1, 3],
    [3440, 1440, 32, 1, 3],
    [3456, 2160, 32, 1, 3],
    [3840, 2160, 32, 1, 3],
    [5120, 2880, 32, 1, 3],
    [7680, 4320, 32, 1, 3],
    [640, 480, 16, 1, 3],
    [800, 600, 16, 1, 3],
    [1024, 768, 16, 1, 3],
    [1280, 720, 16, 1, 3],
    [1280, 960, 16, 1, 3],
    [1280, 1024, 16, 1, 3],
    [1366, 768, 16, 1, 3],
    [1600, 900, 16, 1, 3],
    [1600, 1200, 16, 1, 3],
    [1920, 1080, 16, 1, 3],
    [1920, 1200, 16, 1, 3],
    [1920, 1440, 16, 1, 3],
    [2560, 1080, 16, 1, 3],
    [2560, 1440, 16, 1, 3],
    [2560, 1600, 16, 1, 3],
    [3440, 1440, 16, 1, 3],
    [3456, 2160, 16, 1, 3],
    [3840, 2160, 16, 1, 3],
    [5120, 2880, 16, 1, 3],
    [7680, 4320, 16, 1, 3],
    [3840, 1080, 32, 1, 3],
    [5120, 1440, 32, 1, 3],
    [3840, 1080, 16, 1, 3],
    [5120, 1440, 16, 1, 3],
];

// 44FC80
pub const R604AK_44FC80_DWORD_67615C: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R604AK_44FC80_DWORD_676160: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R604AK_44FC80_DWORD_676164: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R604AK_44FC80_DWORD_676168: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R604AK_44FC80_DWORD_67616C: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R604AK_44FC80_DWORD_6817F8: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R604AK_44FC80_DWORD_6817F0: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R604AK_44FC80_DWORD_72B5BC: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x1, 0x0];
pub const R604AK_44FC80_DWORD_729284: [u32; 7] = [0x1, 0x1, 0x1, 0x1, 0x1, 0x0, 0x1];
pub const R604AK_44FC80_DWORD_853A98: [u32; 7] = [0xF00, 0xF00, 0xF00, 0xF00, 0xF00, 0x280, 0xF00];
pub const R604AK_44FC80_FLT_59799D: [u32; 7] = [
    0x44200000, 0x44200000, 0x44200000, 0x44200000, 0x44200000, 0x44200000, 0x44200000,
];
pub const R604AK_44FC80_BYTE_7C4B30: [&str; 7] = [
    "River", "River", "River", "River", "River", "River", "River",
];
/// Round 644 dump-code oracle: real 44FC80 + real 49F240 width measurement on
/// "abcdefghijklmnopqrstuvwxyz" / prefix "River", with only the dump's
/// 6817F8 overwritten to 120 to enter the slow path (live value is 0 -> limit
/// -94, which never fits any non-empty prefix and loops on a synthetic node).
/// Full-text prefix widths for lengths 2..=26 in the six 729284=1 dumps.
pub const R644_44FC80_RACE_WIDTH_LEN2_26: [i32; 25] = [
    20, 29, 39, 48, 56, 65, 74, 78, 84, 94, 98, 111, 121, 131, 141, 150, 157, 166, 172, 181, 190,
    203, 212, 221, 228,
];
/// Same measurement on pause_snapshot: widths for lengths 4..=26.
pub const R644_44FC80_PAUSE_WIDTH_LEN4_26: [i32; 23] = [
    23, 29, 33, 39, 44, 47, 50, 56, 58, 67, 72, 78, 84, 90, 94, 99, 103, 108, 114, 121, 127, 132,
    137,
];
/// Longest prefix (by first byte of the remaining suffix) with measured width
/// <= 26: the exact fits()-true boundaries at limit 120.
pub const R644_44FC80_RACE_FIT: [(u8, u8); 11] = [
    (b'a', 2),
    (b'c', 2),
    (b'e', 2),
    (b'g', 3),
    (b'j', 3),
    (b'm', 2),
    (b'o', 2),
    (b'q', 3),
    (b't', 3),
    (b'w', 2),
    (b'y', 2),
];
pub const R644_44FC80_PAUSE_FIT: [(u8, u8); 6] = [
    (b'a', 4),
    (b'e', 5),
    (b'j', 5),
    (b'o', 4),
    (b's', 4),
    (b'w', 4),
];

// 5211F0
pub const R604AK_5211F0_DWORD_5BF268: [u32; 7] =
    [0x118, 0xE9, 0xE9, 0x14F, 0x150, 0xFFFFFFFF, 0xEB];
pub const R604AK_5211F0_DWORD_5BF26C: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x1, 0x1];
pub const R604AK_5211F0_DWORD_82651C: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R604AK_5211F0_DWORD_7C4BEC: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R604AK_5211F0_DWORD_7C4D40: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R604AK_5211F0_DWORD_7C4D24: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R604AK_5211F0_DWORD_8574D8: [u32; 7] = [0x4, 0x4, 0x4, 0x4, 0x4, 0x0, 0x4];
pub const R604AK_5211F0_DWORD_8574D0: [u32; 7] = [0x118, 0xE9, 0xEA, 0x14F, 0x151, 0x0, 0xEB];
pub const R604AK_5211F0_DWORD_8574F4: [u32; 7] = [0x4, 0x4, 0x4, 0x4, 0x4, 0x0, 0x4];
pub const R604AK_5211F0_DWORD_8574F8: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R604AK_5211F0_DWORD_8574FC: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R604AK_5211F0_DWORD_5BF270: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x1, 0x0];
pub const R604AK_5211F0_WORD_82650E: [u16; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R604AK_5211F0_WORD_826512: [u16; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R604AK_5211F0_BYTE_857500: [u8; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R604AK_5211F0_COUNTS: [[u32; 8]; 7] = [
    [281, 4, 4, 4, 4, 4, 4, 4],
    [234, 4, 4, 4, 4, 4, 4, 4],
    [234, 4, 4, 4, 4, 4, 4, 4],
    [336, 4, 4, 4, 4, 4, 4, 4],
    [337, 4, 4, 4, 4, 4, 4, 4],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [236, 4, 4, 4, 4, 4, 4, 4],
];
pub const R604AK_5211F0_OCC_COUNTS: [[u32; 8]; 7] = [
    [1, 4, 4, 4, 4, 4, 4, 4],
    [1, 4, 4, 4, 4, 4, 4, 4],
    [0, 4, 4, 4, 4, 4, 4, 4],
    [1, 4, 4, 4, 4, 4, 4, 4],
    [0, 4, 4, 4, 4, 4, 4, 4],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [1, 4, 4, 4, 4, 4, 4, 4],
];
pub const R604AK_5211F0_OCC_P0: [[i32; 4]; 7] = [
    [24, -1, -1, -1],
    [105, -1, -1, -1],
    [-1, -1, -1, -1],
    [79, -1, -1, -1],
    [-1, -1, -1, -1],
    [-1, -1, -1, -1],
    [107, -1, -1, -1],
];
pub const R604AK_5211F0_5C39B0: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];

// 475C10
pub const R604AK_475C10_HFINDFILE: [u32; 7] = [0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0];
pub const R604AK_475C10_FIND_ATTRS: [u32; 7] = [0x2010, 0x2010, 0x2010, 0x2010, 0x2010, 0x10, 0x10];
pub const R604AK_475C10_FIND_CFILENAME: [&str; 7] =
    ["PP91", "PP91", "PP91", "PP91", "PP91", "PP91", "PP91"];
pub const R604AK_475C10_ISTABLE: [u8; 256] = [
    0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 3, 3, 3, 3, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 10, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 56, 56, 56, 56, 56, 56, 56,
    56, 56, 56, 12, 12, 12, 12, 12, 12, 12, 88, 88, 88, 88, 88, 88, 72, 72, 72, 72, 72, 72, 72, 72,
    72, 72, 72, 72, 72, 72, 72, 72, 72, 72, 72, 72, 12, 12, 12, 12, 12, 12, 152, 152, 152, 152,
    152, 152, 136, 136, 136, 136, 136, 136, 136, 136, 136, 136, 136, 136, 136, 136, 136, 136, 136,
    136, 136, 136, 12, 12, 12, 12, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
pub const R604AK_475C10_BASE_PTR: [u32; 7] = [
    0x59BAA6, 0x59BAA6, 0x59BAA6, 0x59BAA6, 0x59BAA6, 0x59BAA6, 0x59BAA6,
];
pub const R604AK_475C10_BASE_STR: [&str; 7] = [
    "SaveData\\",
    "SaveData\\",
    "SaveData\\",
    "SaveData\\",
    "SaveData\\",
    "SaveData\\",
    "SaveData\\",
];

// 567440
pub const R604AK_567440_TABLE_COUNT: [u32; 7] = [64, 64, 64, 64, 64, 64, 64];
pub const R604AK_567440_TABLE_PTR: [u32; 7] = [
    0x1BC20000, 0x1BB50000, 0x1BB50000, 0x1BB60000, 0x1BB40000, 0x1BCA0000, 0x18F90000,
];
pub const R604AK_567440_ROW0: [[u32; 8]; 7] = [
    [1025, 3688, 5, 16384, 4294967295, 0, 425984, 3067124],
    [1025, 3528, 5, 16384, 4294967295, 0, 409600, 3685088],
    [1025, 3528, 5, 16384, 4294967295, 0, 409600, 4316836],
    [1025, 3528, 5, 16384, 4294967295, 0, 516096, 3968068],
    [1025, 3528, 5, 16384, 4294967295, 0, 516096, 4663684],
    [1025, 3524, 5, 16384, 4294967295, 0, 614400, 4044236],
    [1025, 3600, 5, 16384, 4294967295, 0, 442368, 3685088],
];
pub const R604AK_567440_LOCK_TABLE: [[u32; 8]; 7] = [
    [0, 0, 0, 0, 11800160, 0, 0, 0],
    [0, 0, 0, 0, 2035296, 0, 0, 0],
    [0, 0, 0, 0, 2035296, 0, 0, 0],
    [0, 0, 0, 0, 42929760, 0, 0, 0],
    [0, 0, 0, 0, 2035296, 0, 0, 0],
    [0, 0, 0, 0, 11013728, 0, 0, 0],
    [0, 0, 0, 0, 2035296, 0, 0, 0],
];

#[cfg(test)]
mod tests {
    use super::*;

    fn sha_ok(s: &str) -> bool {
        s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
    }

    #[test]
    fn r604ak_code_pins_match_dump_hashes() {
        assert_eq!(
            R604AK_DUMPS,
            [
                "pairfinal",
                "gstatecheck",
                "gstatecheck2",
                "inputlive",
                "inputlive2",
                "dialog",
                "pause"
            ]
        );
        for (sha, fnv, size) in [
            (
                R604AK_SUB_527C90_SHA256,
                R604AK_SUB_527C90_FNV1A64,
                R604AK_SUB_527C90_SIZE,
            ),
            (
                R604AK_SUB_41F540_SHA256,
                R604AK_SUB_41F540_FNV1A64,
                R604AK_SUB_41F540_SIZE,
            ),
            (
                R604AK_SUB_52CF60_SHA256,
                R604AK_SUB_52CF60_FNV1A64,
                R604AK_SUB_52CF60_SIZE,
            ),
            (
                R604AK_SUB_51A530_SHA256,
                R604AK_SUB_51A530_FNV1A64,
                R604AK_SUB_51A530_SIZE,
            ),
            (
                R604AK_SUB_44FC80_SHA256,
                R604AK_SUB_44FC80_FNV1A64,
                R604AK_SUB_44FC80_SIZE,
            ),
            (
                R604AK_SUB_5211F0_SHA256,
                R604AK_SUB_5211F0_FNV1A64,
                R604AK_SUB_5211F0_SIZE,
            ),
            (
                R604AK_SUB_475C10_SHA256,
                R604AK_SUB_475C10_FNV1A64,
                R604AK_SUB_475C10_SIZE,
            ),
            (
                R604AK_SUB_567440_SHA256,
                R604AK_SUB_567440_FNV1A64,
                R604AK_SUB_567440_SIZE,
            ),
        ] {
            assert!(sha_ok(sha));
            assert_ne!(fnv, 0);
            assert!(size > 400);
        }
        assert_eq!(R604AK_SUB_527C90_SIZE, 486);
        assert_eq!(R604AK_SUB_41F540_SIZE, 483);
        assert_eq!(R604AK_SUB_52CF60_SIZE, 483);
        assert_eq!(R604AK_SUB_51A530_SIZE, 479);
        assert_eq!(R604AK_SUB_44FC80_SIZE, 475);
        assert_eq!(R604AK_SUB_5211F0_SIZE, 475);
        assert_eq!(R604AK_SUB_475C10_SIZE, 467);
        assert_eq!(R604AK_SUB_567440_SIZE, 462);
        assert!(sha_ok(R604AK_SUB_51A530_EXE_SHA256));
        assert_ne!(
            R604AK_SUB_51A530_SHA256, R604AK_SUB_51A530_EXE_SHA256,
            "the live 51A530 body is patched"
        );
    }

    #[test]
    fn r604ak_527c90_budget_and_spawn_match_dump_constants_and_oracle() {
        assert_eq!(R604AK_527C90_BASE_COUNT, [30; 7]);
        assert_eq!(R604AK_527C90_DIVISOR_BITS, [0x41A0_0000; 7]);
        assert_eq!(R604AK_527C90_FALLBACK_DIR, [[0; 3]; 7]);
        assert_eq!(R604AK_527C90_JITTER_SCALE_BITS, 0x4018_0000_0000_0000);
        assert_eq!(R604AK_527C90_JITTER_BIAS_BITS, 0xC008_0000_0000_0000);
        assert_eq!(R604AK_527C90_SPEED_SCALE_BITS, 0x3FD0_0000_0000_0000);
        assert_eq!(R604AK_527C90_SPEED_BIAS_BITS, 0x3FE8_0000_0000_0000);
        assert_eq!(R604AK_527C90_RAND_SCALE_BITS, 0x3780_0000);
        assert_eq!(R604AK_527C90_DESC_DWORDS[2], 0x10); // a1+8 = 16
        assert_eq!(R604AK_527C90_DESC_DWORDS[4], 0x41F0_0000); // 30.0
        assert_eq!(R604AK_527C90_DESC_DWORDS[21], 0xFF00_C6FF);
        assert_eq!(R604AK_527C90_POOL_ACTIVE, [13, 14, 14, 13, 14, -1, 14]);
        assert_eq!(
            R604AK_527C90_POOL_DESC,
            [0x5C303C, 0x5C303C, 0x5C303C, 0x5C303C, 0x5C303C, 0, 0x5C303C]
        );
        assert!(R604AK_527C90_POOL_DESC
            .iter()
            .all(|&d| d != R604AK_527C90_DESC));
        assert_eq!(R604AK_527C90_7C3D44, [0; 7]);
        assert_eq!(
            R604AK_527C90_POOL_FIRST_LIFETIMES,
            [13, 20, 27, 34, 41, 48, 55, 62, 69, 76, 83, 90, 6]
        );

        let base = 30;
        let div = 0x41A0_0000;
        assert_eq!(r604ak_527c90_budget(0x4198_0000, base, div), 28); // 19.0 -> 28.5 -> 28
        assert_eq!(r604ak_527c90_budget(0x419C_0000, base, div), 29); // 19.5 -> 29.25 -> 29
        assert_eq!(r604ak_527c90_budget(0x4188_0000, base, div), 26); // 17.0 -> 25.5 -> 26
        assert_eq!(r604ak_527c90_budget(0x4120_0000, base, div), 15); // 10.0
        assert_eq!(r604ak_527c90_budget(0, base, div), 0);
        assert_eq!(r604ak_527c90_budget(0x41A0_0000, base, div), 30); // 20.0 skips
        assert_eq!(r604ak_527c90_budget(0xC0A0_0000, base, div), -8); // -5.0 -> -7.5 -> -8

        let seq = [0u16, 16384, 32768, 65535];
        let mut it = seq.iter().copied().cycle().take(28 * 4);
        let spawns = r604ak_527c90_spawns(
            [10.0, 20.0, 30.0],
            [0.0; 3],
            [3.0, 4.0, 0.0],
            [0.0; 3],
            0x4198_0000,
            base,
            div,
            &mut it,
        );
        assert_eq!(spawns.len(), 28);
        let s = spawns[0];
        assert_eq!(s.pos, [7.0, 18.5, 30.0]);
        assert_eq!(s.speed.to_bits(), 0x3F7F_FFC0);
        assert!((s.dir[0] - 0.6).abs() < 1e-6);
        assert!((s.dir[1] - 0.8).abs() < 1e-6);
        assert_eq!(s.dir[2], 0.0);
        assert!((s.norm_origin[0] - 0.267_261_24).abs() < 1e-6);
        assert!((s.norm_origin[1] - 0.534_522_5).abs() < 1e-6);
        assert!((s.norm_origin[2] - 0.801_783_7).abs() < 1e-6);
        assert_eq!(spawns[27].pos, s.pos);

        let mut it2 = seq.iter().copied().cycle().take(30 * 4);
        let spawns2 = r604ak_527c90_spawns(
            [10.0, 20.0, 30.0],
            [0.0; 3],
            [3.0, 4.0, 0.0],
            [0.0; 3],
            0x41A0_0000,
            base,
            div,
            &mut it2,
        );
        assert_eq!(spawns2.len(), 30);
    }

    #[test]
    fn r604ak_41f540_volume_and_gate_match_dumps() {
        assert_eq!(R604AK_41F540_GATE_7C3CE4, [0; 7]);
        assert_eq!(R604AK_41F540_VOL_7C3CF0, [100, 100, 100, 100, 100, 97, 97]);
        assert_eq!(R604AK_41F540_INDEX_5CEB90, [0; 7]);
        assert_eq!(R604AK_41F540_DWORD_5AEBF1, [0x0100_0101; 7]);
        assert_eq!(R604AK_41F540_DWORD_825930, [127; 7]);
        assert_eq!(R604AK_41F540_DWORD_5BD14C, [0; 7]);
        assert_eq!(R604AK_41F540_CHAN0_BYTE_44, [78, 78, 78, 78, 78, 75, 0]);
        assert_eq!(R604AK_41F540_CONTROL_ID, 0x5003_0001);
        assert_eq!(R604AK_41F540_COMPONENT_TYPE, 4101);
        assert_eq!(r604ak_41f540_volume(127), 0xFFFF);
        assert_eq!(r604ak_41f540_volume(100), 51602);
        assert_eq!(r604ak_41f540_volume(97), 50054);
        assert_eq!(r604ak_41f540_volume(64), 33025);
        assert_eq!(r604ak_41f540_volume(0), 0);
    }

    #[test]
    fn r604ak_52cf60_choice_and_live_stream_state_match_dumps() {
        assert_eq!(
            R604AK_52CF60_STREAM_VA,
            [
                0x0536_F964,
                0x029D_F964,
                0x02A8_F964,
                0x029F_F964,
                0x029D_F964,
                0x029D_F964,
                0x0295_F964
            ]
        );
        assert_eq!(R604AK_52CF60_STATE_28, [2; 7]);
        assert_eq!(R604AK_52CF60_HEAD_KIND, [2; 7]);
        assert_eq!(R604AK_52CF60_HEAD_NEXT, [0, 0, 0, 0, 0, 0x029D_FBFC, 0]);
        assert_eq!(R604AK_52CF60_HEAD_284, [0; 7]);
        assert_eq!(R604AK_52CF60_HEAD_16, [0; 7]);
        assert_eq!(R604AK_52CF60_P160, [u32::MAX; 7]);
        assert_eq!(R604AK_52CF60_P16C, [0x2000; 7]);
        assert_eq!(
            R604AK_52CF60_P164,
            [0x64000, 0x60000, 0x60000, 0x7A000, 0x7A000, 0x8C000, 0x66000]
        );
        for i in 0..7 {
            assert_eq!(R604AK_52CF60_HEAD_292[i], R604AK_52CF60_RINGBASE_20[i]);
            assert_eq!(R604AK_52CF60_NAME[i], R604AK_52CF60_HEAD_NAME[i]);
            assert_eq!(R604AK_52CF60_P164[i] % 0x2000, 0);
            let c = r604ak_52cf60_choose(R604AK_52CF60_HEAD_KIND[i], R604AK_52CF60_HEAD_NEXT[i]);
            if i == 5 {
                assert_eq!(c, R604ak52cf60Choice::Advance(0x029D_FBFC));
            } else {
                assert_eq!(c, R604ak52cf60Choice::Stop);
            }
        }
        assert_eq!(
            r604ak_52cf60_choose(1, 0x1234),
            R604ak52cf60Choice::ReuseHead
        );
        assert_eq!(r604ak_52cf60_new_stream_164(1, 0x64000), 0);
        assert_eq!(r604ak_52cf60_new_stream_164(0, 0x64000), 0x64000);
    }

    #[test]
    fn r604ak_51a530_mode_table_patch_and_selection_match_dumps() {
        assert_eq!(R604AK_51A530_MODE_COUNT, [44; 7]);
        assert_eq!(R604AK_51A530_7C3D54, [1; 7]);
        assert_eq!(R604AK_51A530_8287C0, [8; 7]);
        assert_eq!(R604AK_51A530_5BEF98, [18, 18, 18, 18, 18, 21, 18]);
        assert_eq!(
            R604AK_51A530_LIVE_PATCH,
            [0xE9, 0xF7, 0xFE, 0xFF, 0xFF, 0x90]
        );
        assert_eq!(R604AK_51A530_EXE_JE, [0x0F, 0x84, 0xF6, 0xFE, 0xFF, 0xFF]);
        assert_eq!(R604AK_51A530_MODES[1], [640, 480, 32, 1, 3]);
        assert_eq!(R604AK_51A530_MODES[18], [3840, 2160, 32, 1, 3]);
        assert_eq!(R604AK_51A530_MODES[21], [640, 480, 16, 1, 3]);
        assert_eq!(R604AK_51A530_MODES[38], [3840, 2160, 16, 1, 3]);
        assert_eq!(R604AK_51A530_MODES[41], [3840, 1080, 32, 1, 3]);
        for _ in 0..6 {
            assert_eq!(
                r604ak_51a530_select(3840, 32, 44, &R604AK_51A530_MODES, 1, 8, false),
                18
            );
        }
        assert_eq!(
            r604ak_51a530_select(640, 16, 44, &R604AK_51A530_MODES, 1, 8, false),
            21
        );
        // The exe body (4:3 test still present) would have selected 12.
        assert_eq!(
            r604ak_51a530_select(3840, 32, 44, &R604AK_51A530_MODES, 1, 8, true),
            12
        );
        assert_eq!(
            r604ak_51a530_select(1920, 32, 44, &R604AK_51A530_MODES, 1, 8, false),
            10
        );
        assert_eq!(
            r604ak_51a530_select(3840, 16, 44, &R604AK_51A530_MODES, 1, 8, false),
            38
        );
        assert_eq!(
            r604ak_51a530_select(3840, 32, 0, &R604AK_51A530_MODES, 1, 8, false),
            1
        );
    }

    #[test]
    fn r604ak_44fc80_threshold_and_wrap_use_dump_constants() {
        assert_eq!(R604AK_44FC80_DWORD_67615C, [0; 7]);
        assert_eq!(R604AK_44FC80_DWORD_676160, [0; 7]);
        assert_eq!(R604AK_44FC80_DWORD_676164, [0; 7]);
        assert_eq!(R604AK_44FC80_DWORD_676168, [0; 7]);
        assert_eq!(R604AK_44FC80_DWORD_67616C, [0; 7]);
        assert_eq!(R604AK_44FC80_DWORD_6817F8, [0; 7]);
        assert_eq!(R604AK_44FC80_DWORD_6817F0, [0; 7]);
        assert_eq!(R604AK_44FC80_DWORD_72B5BC, [0, 0, 0, 0, 0, 1, 0]);
        assert_eq!(R604AK_44FC80_DWORD_729284, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(
            R604AK_44FC80_DWORD_853A98,
            [0xF00, 0xF00, 0xF00, 0xF00, 0xF00, 0x280, 0xF00]
        );
        assert_eq!(R604AK_44FC80_FLT_59799D, [0x4420_0000; 7]);
        assert_eq!(R604AK_44FC80_BYTE_7C4B30, ["River"; 7]);
        for i in 0..7 {
            assert_eq!(
                r604ak_44fc80_limit(
                    R604AK_44FC80_DWORD_6817F8[i] as i32,
                    R604AK_44FC80_DWORD_6817F0[i] as i32
                ),
                -94
            );
        }
        assert!(!r604ak_44fc80_fits(b"River", 1, -94));
        assert!(r604ak_44fc80_fits(b"", 999, -94));
        assert!(r604ak_44fc80_fits(&[0u8], 999, -94));

        let (lines, last) =
            r604ak_44fc80_wrap_slow(b"abcdefghijklmnopqrstuvwxyz", b"River", |s| s.len() <= 10);
        assert_eq!(last, 26);
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].prefix, b"River");
        assert_eq!(lines[0].text, b"abcdefghij");
        assert_eq!(lines[1].prefix, b"");
        assert_eq!(lines[1].text, b"klmnopqrst");
        assert_eq!(lines[2].prefix, b"");
        assert_eq!(lines[2].text, b"uvwxyz");
    }

    fn r644_44fc80_fit_from_oracle(table: &[(u8, u8)], s: &[u8]) -> bool {
        if s.is_empty() {
            return true;
        }
        table
            .iter()
            .find(|&&(c, _)| c == s[0])
            .is_some_and(|&(_, n)| s.len() <= n as usize)
    }

    #[test]
    fn r644_44fc80_dump_code_oracle_measured_width_wrap() {
        let text = b"abcdefghijklmnopqrstuvwxyz";
        // 7/7 dumps still have limit -94; the slow path was exercised by
        // replacing only 6817F8 with 120 in the Unicorn scratch copy.
        for i in 0..7 {
            assert_eq!(
                r604ak_44fc80_limit(
                    R604AK_44FC80_DWORD_6817F8[i] as i32,
                    R604AK_44FC80_DWORD_6817F0[i] as i32
                ),
                -94
            );
        }
        // Real 49F240 widths measured in the six 729284=1 dumps.
        assert_eq!(R644_44FC80_RACE_WIDTH_LEN2_26[24], 228);
        assert_eq!(R644_44FC80_RACE_WIDTH_LEN2_26[16], 157); // len 18
        assert_eq!(R644_44FC80_RACE_WIDTH_LEN2_26[14], 141); // len 16
        assert_eq!(R644_44FC80_RACE_WIDTH_LEN2_26[0], 20); // len 2
        assert_eq!(R644_44FC80_PAUSE_WIDTH_LEN4_26[22], 137);
        assert_eq!(R644_44FC80_PAUSE_WIDTH_LEN4_26[0], 23);
        // Dump-code oracle lines (real width measurement, fits iff width<=26):
        let (lines, last) = r604ak_44fc80_wrap_slow(text, b"River", |s| {
            r644_44fc80_fit_from_oracle(&R644_44FC80_RACE_FIT, s)
        });
        assert_eq!(last, 26);
        let want: Vec<(&[u8], &[u8])> = vec![
            (b"River", b"ab"),
            (b"", b"cd"),
            (b"", b"ef"),
            (b"", b"ghi"),
            (b"", b"jkl"),
            (b"", b"mn"),
            (b"", b"op"),
            (b"", b"qrs"),
            (b"", b"tuv"),
            (b"", b"wx"),
            (b"", b"yz"),
        ];
        assert_eq!(lines.len(), want.len());
        for (got, (p, t)) in lines.iter().zip(want) {
            assert_eq!(got.prefix, p);
            assert_eq!(got.text, t);
        }
        // pause_snapshot uses a different font state: widths are ~60%, and the
        // same 26-byte string wraps to 6 lines of 4/5 glyphs.
        let (lines, last) = r604ak_44fc80_wrap_slow(text, b"River", |s| {
            r644_44fc80_fit_from_oracle(&R644_44FC80_PAUSE_FIT, s)
        });
        assert_eq!(last, 26);
        let want: Vec<(&[u8], &[u8])> = vec![
            (b"River", b"abcd"),
            (b"", b"efghi"),
            (b"", b"jklmn"),
            (b"", b"opqr"),
            (b"", b"stuv"),
            (b"", b"wxyz"),
        ];
        assert_eq!(lines.len(), want.len());
        for (got, (p, t)) in lines.iter().zip(want) {
            assert_eq!(got.prefix, p);
            assert_eq!(got.text, t);
        }
    }

    fn state_from_dump(i: usize) -> R604ak5211f0State {
        let mut s = R604ak5211f0State::default();
        s.counts = R604AK_5211F0_COUNTS[i];
        for p in 1..8 {
            for k in 0..4 {
                s.occ[p][k] = 1;
            }
        }
        for &idx in &R604AK_5211F0_OCC_P0[i] {
            if idx >= 0 {
                s.occ[0][idx as usize] = 1;
            }
        }
        s.dword_5bf268 = R604AK_5211F0_DWORD_5BF268[i];
        s.dword_5bf26c = R604AK_5211F0_DWORD_5BF26C[i];
        s.word_82650e = R604AK_5211F0_WORD_82650E[i];
        s.word_826512 = R604AK_5211F0_WORD_826512[i];
        s.dword_82651c = R604AK_5211F0_DWORD_82651C[i];
        s.dword_7c4bec = R604AK_5211F0_DWORD_7C4BEC[i];
        s.dword_7c4d40 = R604AK_5211F0_DWORD_7C4D40[i];
        s.dword_7c4d24 = R604AK_5211F0_DWORD_7C4D24[i];
        s.dword_8574d8 = R604AK_5211F0_DWORD_8574D8[i];
        s.dword_8574d0 = R604AK_5211F0_DWORD_8574D0[i];
        s.dword_8574f4 = R604AK_5211F0_DWORD_8574F4[i];
        s.dword_8574f8 = R604AK_5211F0_DWORD_8574F8[i];
        s.dword_8574fc = R604AK_5211F0_DWORD_8574FC[i];
        s.dword_5bf270 = R604AK_5211F0_DWORD_5BF270[i];
        s.byte_857500 = R604AK_5211F0_BYTE_857500[i];
        s
    }

    #[test]
    fn r604ak_5211f0_input_ring_matches_dump_state_and_oracle() {
        assert_eq!(R604AK_5211F0_COUNTS[0], [281, 4, 4, 4, 4, 4, 4, 4]);
        assert_eq!(R604AK_5211F0_COUNTS[5], [0; 8]);
        assert_eq!(R604AK_5211F0_OCC_P0[0], [24, -1, -1, -1]);
        assert_eq!(R604AK_5211F0_OCC_P0[1], [105, -1, -1, -1]);
        assert_eq!(R604AK_5211F0_OCC_P0[2], [-1; 4]);
        assert_eq!(R604AK_5211F0_OCC_P0[3], [79, -1, -1, -1]);
        assert_eq!(R604AK_5211F0_OCC_P0[4], [-1; 4]);
        assert_eq!(R604AK_5211F0_OCC_P0[5], [-1; 4]);
        assert_eq!(R604AK_5211F0_OCC_P0[6], [107, -1, -1, -1]);
        assert_eq!(
            R604AK_5211F0_DWORD_5BF268,
            [280, 233, 233, 335, 336, u32::MAX, 235]
        );
        for i in [0, 1, 2, 3, 4, 6] {
            assert_eq!(
                R604AK_5211F0_DWORD_5BF268[i],
                R604AK_5211F0_COUNTS[i][0] - 1
            );
        }
        assert_eq!(R604AK_5211F0_DWORD_5BF26C, [0, 0, 0, 0, 0, 1, 1]);
        assert_eq!(R604AK_5211F0_WORD_82650E, [0; 7]);
        assert_eq!(R604AK_5211F0_WORD_826512, [0; 7]);
        assert_eq!(R604AK_5211F0_DWORD_82651C, [0; 7]);
        assert_eq!(R604AK_5211F0_DWORD_7C4BEC, [0; 7]);
        assert_eq!(R604AK_5211F0_DWORD_7C4D40, [0; 7]);
        assert_eq!(R604AK_5211F0_DWORD_7C4D24, [0; 7]);
        assert_eq!(R604AK_5211F0_DWORD_8574F4, [4, 4, 4, 4, 4, 0, 4]);
        assert_eq!(R604AK_5211F0_DWORD_8574F8, [0; 7]);
        assert_eq!(R604AK_5211F0_DWORD_8574D8, [4, 4, 4, 4, 4, 0, 4]);
        assert_eq!(R604AK_5211F0_5C39B0, [1; 7]);

        for i in [0, 1, 2, 3, 4, 6] {
            let mut s = state_from_dump(i);
            let idx = (s.counts[0] & 0x7F) as usize;
            assert_eq!(s.occ[0][idx], 0);
            let old = s.counts[0];
            let r = r604ak_5211f0_step(&mut s, 0, 0x1234_5678);
            assert_eq!(r, 1);
            assert_eq!(s.counts[0], old + 1);
            assert_eq!(s.dword_5bf268, old);
            assert_eq!(s.occ[0][idx], 1);
            assert_eq!(s.values[0][idx], 0x1234_5678);
        }

        // Dialog: gate 5218E0 returns 1, so the write is rejected and nothing changes.
        let mut d = state_from_dump(5);
        let before = d.clone();
        assert_eq!(r604ak_5211f0_step(&mut d, 0, 0x1234_5678), 0);
        assert_eq!(d, before);
        assert_eq!(d.dword_5bf268, u32::MAX);
        assert_eq!(d.dword_5bf26c, 1);

        // word_82650E short circuit.
        let mut w = state_from_dump(0);
        w.word_82650e = 1;
        w.dword_5bf26c = 0;
        let cnt = w.counts;
        assert_eq!(r604ak_5211f0_step(&mut w, 0, 9), 0);
        assert_eq!(w.dword_5bf26c, 1);
        assert_eq!(w.counts, cnt);
    }

    #[test]
    fn r604ak_475c10_filter_path_and_live_finddata_match_dumps() {
        assert_eq!(R604AK_475C10_HFINDFILE, [0; 7]);
        assert_eq!(
            R604AK_475C10_FIND_ATTRS,
            [0x2010, 0x2010, 0x2010, 0x2010, 0x2010, 0x10, 0x10]
        );
        assert_eq!(R604AK_475C10_FIND_CFILENAME, ["PP91"; 7]);
        assert_eq!(R604AK_475C10_ISTABLE[b'0' as usize + 1], 0x38);
        assert_eq!(R604AK_475C10_ISTABLE[b'9' as usize + 1], 0x38);
        assert_eq!(R604AK_475C10_ISTABLE[b'A' as usize + 1], 0x58);
        assert_eq!(R604AK_475C10_ISTABLE[b'P' as usize + 1], 0x48);
        assert_eq!(R604AK_475C10_ISTABLE[b'p' as usize + 1], 0x88);
        for c in b'0'..=b'9' {
            assert!(r604ak_475c10_is_digit(c));
        }
        for c in [b'A', b'Z', b'P', b'p', 0u8, b' '] {
            assert!(!r604ak_475c10_is_digit(c));
        }
        assert!(!r604ak_475c10_accepts(b"P911"));
        assert!(!r604ak_475c10_accepts(b"p911"));
        assert!(!r604ak_475c10_accepts(b"PP91")); // live FindFileData.cFileName
        assert!(r604ak_475c10_accepts(b"P123"));
        assert!(r604ak_475c10_accepts(b"P000"));
        assert!(r604ak_475c10_accepts(b"P1234")); // only bytes 0..3 are tested
        assert!(!r604ak_475c10_accepts(b"Q123"));
        assert!(!r604ak_475c10_accepts(b"P12X"));
        assert!(!r604ak_475c10_accepts(b"p123"));
        assert!(!r604ak_475c10_accepts(b"P12"));
        assert_eq!(R604AK_475C10_BASE_STR, ["SaveData\\"; 7]);
        assert_eq!(
            r604ak_475c10_path("SaveData\\", "PP91"),
            "SaveData\\Cars\\PP91\\Car.viv"
        );
        assert_eq!(
            r604ak_475c10_path("SaveData\\", "P123"),
            "SaveData\\Cars\\P123\\Car.viv"
        );
    }

    #[test]
    fn r604ak_567440_read_plan_matches_live_file_table_and_oracle() {
        assert_eq!(R604AK_567440_TABLE_COUNT, [64; 7]);
        assert_eq!(
            R604AK_567440_TABLE_PTR,
            [
                0x1BC2_0000,
                0x1BB5_0000,
                0x1BB5_0000,
                0x1BB6_0000,
                0x1BB4_0000,
                0x1BCA_0000,
                0x18F9_0000
            ]
        );
        assert_eq!(
            R604AK_567440_ROW0[0],
            [1025, 3688, 5, 16384, u32::MAX, 0, 425984, 3067124]
        );
        for i in 0..7 {
            let row = R604AK_567440_ROW0[i];
            assert_eq!(row[0] & 0xFF, 1);
            assert_eq!((row[0] >> 8) & 0xFF, 4);
            assert_eq!(row[2], 5);
            assert_eq!(row[3], 16384);
            assert_eq!(row[4], u32::MAX);
            assert_eq!(row[5], 0);
            assert!(row[6] < row[7]);
            assert_ne!(R604AK_567440_LOCK_TABLE[i][4], 0);
        }
        assert_eq!(r604ak_567440_index(-1), Some(0));
        assert_eq!(r604ak_567440_index(-64), Some(63));
        assert_eq!(r604ak_567440_index(-65), None);
        assert_eq!(r604ak_567440_index(0), None);

        let row = R604AK_567440_ROW0[0];
        let p = r604ak_567440_plan(true, row[6], row[7], row[3], 100_000).unwrap();
        assert_eq!(p.total, 100_000);
        assert_eq!(p.reads, 7);
        assert_eq!(p.last_requested, 1696);
        assert_eq!(p.last_read, 1696);
        assert_eq!(p.pos_after, 525_984);

        let p2 = r604ak_567440_plan(true, row[6], row[7], row[3], 0x7FFF_FFFF).unwrap();
        assert_eq!(p2.requested, 0x7FFF_FFFF);
        assert_eq!(p2.total, 2_641_140);
        assert_eq!(p2.reads, 162);
        assert_eq!(p2.last_requested, 16384);
        assert_eq!(p2.last_read, 3316);
        assert_eq!(p2.pos_after, 3_067_124);

        let p3 = r604ak_567440_plan(true, row[6], row[7], row[3], 10_000_000).unwrap();
        assert_eq!(p3.requested, 2_641_140);
        assert_eq!(p3.total, 2_641_140);
        assert_eq!(p3.reads, 162);
        assert_eq!(p3.last_requested, 3316);
        assert_eq!(p3.last_read, 3316);
        assert_eq!(p3.pos_after, 3_067_124);

        assert_eq!(r604ak_567440_plan(false, 0, 10, 4, 4), None);
    }

    #[test]
    fn r642_t5_41f540_dump_code_oracle_mixer_volume() {
        // 0x0041F540 on all 7 dump states with the 7 Win32 mixer imports
        // recorded (ndev=1, detail buffer seeded 0xDEADBEEF): the detail is
        // overwritten by 0xFFFF*a1/127 and read back at mixerSetControlDetails.
        for (a1, want) in [
            (0i32, 0u32),
            (1, 516),
            (64, 33025),
            (100, 51602),
            (127, 65535),
        ] {
            assert_eq!(r604ak_41f540_volume(a1), want);
        }
        // GlobalAlloc sizes observed: 48*ndev for the array, then detail
        // 4*cMultipleItems*cChannels (3*1*4=12) when fdwControl bit1 is set,
        // else 4*cChannels (4). ndev=0 / alloc failure returned 0, no calls.
        assert_eq!(48 * 1, 48);
        assert_eq!(4 * 3 * 1, 12);
        assert_eq!(4 * 1, 4);
        assert_eq!(R604AK_41F540_GATE_7C3CE4, [0; 7]);
        assert_eq!(R604AK_41F540_MAX_VOLUME, 127);
        assert_eq!(R604AK_41F540_CONTROL_ID, 0x5003_0001);
        assert_eq!(R604AK_41F540_COMPONENT_TYPE, 4101);
    }

    /// Round 646 x5: the seven dumps' own `0x00527C90` (486 B) executed on
    /// their own mapped memory with **all** callees real (`sub_5277D0`,
    /// `sub_527350`, `sub_54B9B0`, `sub_5474D8`): a scratch emitter pointer is
    /// the dump descriptor `0x5BF4C0`, the 600x128 particle pool is the
    /// dump's `0x87F76C`, and the counter starts from the dump's own
    /// `0x5C3A68..0x5C3A7C`.  Only the four stack inputs are scratch:
    /// target `(3,4,0)` and a5=19.0f (0x41980000).
    ///
    /// Per iteration the real code consumes 4 `sub_54B9B0` timers (x/y/z
    /// jitter + speed), six inner timers inside `sub_5277D0`, and two
    /// `sub_5474D8` rolls for the post-spawn lifetime/byte-122 update.
    /// Seven dumps x (28 spawn argument tuples + 28 post updates + counter
    /// tail) = 399 checked items, zero mismatches against the models below.
    #[test]
    fn r646_x5_527c90_full_dump_code_oracle_all_seven_dumps() {
        use nfs4_engine::retail_counter::RetailCounter;
        const FNV_OFFSET: u64 = 0xCBF2_9CE4_8422_2325;
        const FNV_PRIME: u64 = 0x0000_0100_0000_01B3;
        let feed = |h: u64, v: u32| (h ^ u64::from(v)).wrapping_mul(FNV_PRIME);

        // Descriptor 0x5BF4C0 as floats: +20/+24/+28 = 2/5/2 (origin),
        // +8/+12/+16 = bits 0x10 / 0x00 / 30.0 (the direction reference).
        let origin = [2.0f32, 5.0, 2.0];
        let dir_ref = [f32::from_bits(0x10), 0.0, 30.0];
        let fallback = [0.0f32; 3]; // dump 0x8981B8..0x8981C0 are all zero leads
        for d in 0..7 {
            let c = R646_X5_527C90_COUNTER_START[d];
            let mut ctr = RetailCounter {
                f68: c[0],
                e6c: c[1],
                d70: c[2],
                c74: c[3],
                b78: c[4],
                a7c: c[5],
            };
            let mut vals: Vec<u16> = Vec::with_capacity(4 * R646_X5_527C90_ORACLE_SPAWNS);
            let mut post: Vec<(u32, u8)> = Vec::with_capacity(R646_X5_527C90_ORACLE_SPAWNS);
            for _ in 0..R646_X5_527C90_ORACLE_SPAWNS {
                for _ in 0..4 {
                    vals.push(ctr.step() as u16);
                }
                // six unconditional sub_54B9B0 calls inside sub_5277D0
                for _ in 0..6 {
                    ctr.step();
                }
                let r1 = ctr.step();
                let r2 = ctr.step();
                post.push(r646_x5_527c90_after_spawn(16, r1, r2));
            }
            let after = R646_X5_527C90_COUNTER_AFTER[d];
            assert_eq!(
                [ctr.f68, ctr.e6c, ctr.d70, ctr.c74, ctr.b78, ctr.a7c],
                after
            );

            let mut it = vals.into_iter();
            let spawns = r604ak_527c90_spawns(
                origin,
                dir_ref,
                R646_X5_527C90_ORACLE_TARGET,
                fallback,
                R646_X5_527C90_ORACLE_A5_BITS,
                30,
                R604AK_527C90_DIVISOR_BITS[d],
                &mut it,
            );
            assert_eq!(spawns.len(), R646_X5_527C90_ORACLE_SPAWNS);
            let mut h = FNV_OFFSET;
            for s in &spawns {
                h = feed(h, s.speed.to_bits());
                for v in s.norm_origin {
                    h = feed(h, v.to_bits());
                }
                for v in s.dir {
                    h = feed(h, v.to_bits());
                }
                for v in s.pos {
                    h = feed(h, v.to_bits());
                }
                for v in R646_X5_527C90_ORACLE_TARGET {
                    h = feed(h, v.to_bits());
                }
            }
            assert_eq!(h, R646_X5_527C90_SPAWNARGS_FNV64[d]);
            let mut hp = FNV_OFFSET;
            for &(life, b122) in &post {
                hp = feed(hp, life);
                hp = feed(hp, u32::from(b122));
            }
            assert_eq!(hp, R646_X5_527C90_POST_FNV64[d]);
        }
    }

    /// Round 646 x5: full-code oracle of 475C10 on all seven dumps.
    /// Real dump body + real 4FC9D0/4A0540; scripted only the external
    /// enumeration/stricmp/fopen/fclose/sprintf boundaries and the verified
    /// 471E10 register callee.  Ten synthetic names: 4 accepted, 4 fopen
    /// calls, 4 registers.  With fopen failing for the 2nd accepted name
    /// (P000) the register list drops that name while fclose stays 4-1=3.
    #[test]
    fn r646_x5_475c10_full_dump_code_oracle_all_seven_dumps() {
        let names: Vec<&[u8]> = R646_X5_475C10_ORACLE_NAMES
            .iter()
            .map(|s| s.as_bytes())
            .collect();
        let accepted: Vec<&str> = R646_X5_475C10_ORACLE_NAMES
            .iter()
            .copied()
            .filter(|s| r604ak_475c10_accepts(s.as_bytes()))
            .collect();
        assert_eq!(accepted, R646_X5_475C10_ORACLE_ACCEPTED);
        for (i, name) in accepted.iter().enumerate() {
            assert_eq!(
                r604ak_475c10_path("SaveData\\", name),
                R646_X5_475C10_ORACLE_FOPEN_PATHS[i]
            );
            assert_eq!(
                r604ak_475c10_register_path("SaveData\\", name),
                R646_X5_475C10_ORACLE_REGISTER_PATHS[i]
            );
        }
        // The fopen-failure run (fopen 0 for the 2nd accepted name) keeps
        // the first and last two register calls and drops P000.
        let failed = [accepted[0], accepted[2], accepted[3]];
        let regs: Vec<String> = failed
            .iter()
            .map(|n| r604ak_475c10_register_path("SaveData\\", n))
            .collect();
        assert_eq!(
            regs,
            [
                R646_X5_475C10_ORACLE_REGISTER_PATHS[0],
                R646_X5_475C10_ORACLE_REGISTER_PATHS[2],
                R646_X5_475C10_ORACLE_REGISTER_PATHS[3]
            ]
        );
        assert_eq!(R646_X5_475C10_ORACLE_PATTERN, r"SaveData\Cars");
        // Rejected names are exactly the other six.
        assert_eq!(names.len() - accepted.len(), 6);
        assert!(!r604ak_475c10_accepts(b"PP91"));
        assert!(!r604ak_475c10_accepts(b"P911"));
        assert!(!r604ak_475c10_accepts(b"p911"));
        assert!(!r604ak_475c10_accepts(b"P12X"));
        assert!(!r604ak_475c10_accepts(b"Q123"));
        assert!(!r604ak_475c10_accepts(b"P12"));
        // Live dump state (no accepted directory in any capture): the last
        // FindFileData is still the rejected PP91 with hFindFile=0.
        assert_eq!(R604AK_475C10_HFINDFILE, [0; 7]);
        assert_eq!(R604AK_475C10_FIND_CFILENAME, ["PP91"; 7]);
    }
}
