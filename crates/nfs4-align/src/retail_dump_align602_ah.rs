//! Round 602 batch AH: dump-numeric alignment of eight 4-caller functions.
//!
//! Evidence = decompilation (`re/decompiled/all/<EA>_*.c`) + disassembly of
//! the instruction bytes embedded below, read from seven sparse full-process
//! memory dumps through each dump's `*.full.bin.ranges.json` sidecar (never
//! `mmap[VA]`): pairfinal (tick 559), gstatecheck, gstatecheck2, inputlive,
//! inputlive2, R594-A dialog_snapshot (tick 0) and R595-C pause_snapshot
//! (tick 470).
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | 49DDA0 | verified | 853A08=3840 (6 dumps) / 640 (dialog): 100 -> 600 / 100 |
//! | 49DDF0 | verified | 853A0C=1920/2160/480: 100 -> 400/450/100 |
//! | 471F20 | verified | 23-node 0x68A224 list; pop walks every node to 0 |
//! | 5499C0 | verified | byte_9EF370=1, 9E6FC4[0] handle, +0x44 = 120/75/0 |
//! | 4892C0 | verified | 7C3C10=0 -> "$%0.0f"; eight constants pinned |
//! | 555810 | verified | memmove of 24 dump bytes, forward/backward/prefix |
//! | 444880 | verified | 48 racers: 40+80 zeroed, FCE copy/mask post-state |
//! | 54909C | verified | 9EF384=0x54B760, DLL caps cache 0x3E0F -> 0x13E0F |
//!
//! None of these pure functions is wired into engine behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

include!("retail_dump_align602_ah_consts.rs");

/// 64-bit FNV-1a, pinning the instruction bytes embedded below.
pub fn r602ah_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

// ===========================================================================
// sub_49DDA0 / sub_49DDF0: 640x480 -> current rect scale via sub_51A080.
// ===========================================================================

/// sub_49DDA0 @ 0x0049DDA0. sub_51A080 fills four locals from
/// 0x853A00..0x853A0C (x, y, width, height); the function uses the third
/// (0x853A08, width) and returns `width * v / 640` with x86 signed `idiv`
/// truncation (`0x280`). The decompiler's `v3` is that width local
/// ([ebp-0x10], written through ebx by sub_51A080).
pub fn r602ah_49dda0_scale(width: i32, v: i32) -> i32 {
    v.wrapping_mul(width) / 640
}

/// sub_49DDF0 @ 0x0049DDF0: same sub_51A080 call, fourth dword (0x853A0C,
/// height), `height * v / 480` (`0x1E0`).
pub fn r602ah_49ddf0_scale(height: i32, v: i32) -> i32 {
    v.wrapping_mul(height) / 480
}

// ===========================================================================
// sub_471F20: singly-linked-list iterator advance.
// ===========================================================================

/// sub_471F20 @ 0x00471F20. `*head` is both input and output (the iterator
/// cell at `a1`). A zero cell returns 0 without a read; otherwise
/// `*head = *(u32*)(*head)` and the new head (or 0) is returned. `read_next`
/// models the dump read of `*(u32*)node` (first dword of the node).
pub fn r602ah_471f20_pop(head: &mut u32, read_next: impl Fn(u32) -> u32) -> u32 {
    if *head == 0 {
        return 0;
    }
    *head = read_next(*head);
    *head
}

// ===========================================================================
// sub_5499C0: audio channel level byte + ramp request.
// ===========================================================================

/// sub_549CC4 @ 0x00549CC4: table lookup, `slot >= 32` or a zero entry -> 0.
pub fn r602ah_5499c0_lookup(table: &[u32; 32], slot: u32) -> Option<u32> {
    if slot < 32 {
        let p = table[slot as usize];
        if p != 0 {
            return Some(p);
        }
    }
    None
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct R602ah5499c0Apply {
    pub entry: u32,
    pub ramp: i32,
    pub level: u8,
}

/// sub_5499C0 @ 0x005499C0. Register inputs from the disassembly: eax = slot
/// index, bl = level byte, edx = ramp frames (the decompiler's `a3@<esi>` is
/// wrong: `mov esi, 0xA` sets the divisor and the dividend is edx).
/// byte_9EF370 == 0 -> -10; lookup miss -> -8; otherwise
/// `*(u8*)(entry+0x44) = level` and sub_54AE20(*(u32*)(entry+8), frames/10,
/// level). Returns the success plan or the negative error code.
pub fn r602ah_5499c0_select(
    gate_open: bool,
    table: &[u32; 32],
    slot: u32,
    level: u8,
    frames: i32,
) -> Result<R602ah5499c0Apply, i32> {
    if !gate_open {
        return Err(-10);
    }
    match r602ah_5499c0_lookup(table, slot) {
        None => Err(-8),
        Some(entry) => Ok(R602ah5499c0Apply {
            entry,
            ramp: frames / 10,
            level,
        }),
    }
}

// ===========================================================================
// sub_4892C0: currency string formatting through sub_49F820 / sub_489200.
// ===========================================================================

/// sub_4892C0 @ 0x004892C0. Builds the string with sub_49F820(currency mode
/// dword_7C3C10, amount) into the 1024-byte local buffer at [ebp-0x40c] and
/// then calls sub_489200(a1, a2, buffer, a3). The eight constants below are
/// the dump-observed doubles/floats used by the switch in sub_49F820.
/// `pesos_enabled` models sub_505320() != 0 for mode 3. Returns None for a
/// mode outside 0..=6 (the retail default returns the mode int and writes
/// nothing).
pub fn r602ah_4892c0_format(mode: i32, amount: f32, pesos_enabled: bool) -> Option<String> {
    let a = f64::from(amount);
    let s = match mode {
        0 => format!("${:.0}", a),
        1 => format!("{:.0} DM", a * f64::from_bits(R602AH_597A2D_BITS)),
        2 => format!("{:.0} F", a * f64::from_bits(R602AH_597A35_BITS)),
        3 => {
            if pesos_enabled {
                format!("{:.0} pesos", a * f64::from_bits(R602AH_597A3D_BITS))
            } else {
                format!("{:.0} C", a)
            }
        }
        4 => format!("{:.0} L", a * f64::from(f32::from_bits(R602AH_597A45_BITS))),
        5 => {
            let v4 = a * f64::from_bits(R602AH_597A4D_BITS) * f64::from_bits(R602AH_597A55_BITS);
            if v4 <= 1.0 {
                format!(
                    "{:.0} SEK",
                    v4 * f64::from(f32::from_bits(R602AH_597A5D_BITS))
                )
            } else {
                format!("{:.1} mil SEK", v4)
            }
        }
        6 => format!("${:.0} Y", a * f64::from_bits(R602AH_597A65_BITS)),
        _ => return None,
    };
    Some(s)
}

// ===========================================================================
// sub_555810: memmove (MSVC CRT style) with a forward/backward split.
// ===========================================================================

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct R602ah555810Out {
    pub ret: usize,
    pub forward: bool,
    pub prefix: usize,
}

/// sub_555810 @ 0x00555810: `memmove(src=eax, dst=edx, count=ebx)`.
/// count >= 4 and (dst <= src || dst >= src + count) -> sub_5556F0(src, dst,
/// (4 - (src & 3)) & 3, count), whose EAX at return is dst + count; otherwise
/// the backward byte loop returns src. The bytes copied are the usual
/// memmove result. `buf` holds both source and destination.
pub fn r602ah_555810_memmove(
    buf: &mut [u8],
    src: usize,
    dst: usize,
    count: usize,
) -> R602ah555810Out {
    assert!(src + count <= buf.len() && dst + count <= buf.len());
    let forward = count >= 4 && (dst <= src || dst >= src + count);
    let prefix = (4 - (src & 3)) & 3;
    if forward {
        for i in 0..count {
            buf[dst + i] = buf[src + i];
        }
        R602ah555810Out {
            ret: dst + count,
            forward: true,
            prefix,
        }
    } else {
        let mut i = count;
        while i > 0 {
            i -= 1;
            buf[dst + i] = buf[src + i];
        }
        R602ah555810Out {
            ret: src,
            forward: false,
            prefix,
        }
    }
}

// ===========================================================================
// sub_444880: reset two racer codec blocks, then finalize the FCE object.
// ===========================================================================

/// sub_444880 @ 0x00444880: sub_547C8C(this+0x558, 40) and
/// sub_547C8C(this+0xa74, 80). sub_547C8C is the 10-byte memset thunk
/// (`xor ebx,ebx; call 0x547CA1; pop ebx; ret`), so both blocks become zero.
/// Then sub_4EF160(*(u32*)(this+0xa18)) runs. The return value here is the
/// FCE pointer handed to sub_4EF160; the retail function returns
/// sub_4EF160's result, which is not modelled.
pub fn r602ah_444880_reset(
    block_558: &mut [u8; 40],
    block_a74: &mut [u8; 80],
    fce_ptr: u32,
) -> u32 {
    block_558.fill(0);
    block_a74.fill(0);
    fce_ptr
}

/// sub_4EF160 @ 0x004EF160 for a1[3] = n != 0: with base = a1 + 8248,
/// copy 12*n bytes from base+o11 to base+o5 and base+o12 to base+o6, then
/// clear bit 0 in each of the n dwords at base+o16 and call sub_4EEE40(a1).
/// Returns false (no-op) when n == 0.
pub fn r602ah_4ef160_finish(
    base: &mut [u8],
    n: usize,
    o5: usize,
    o11: usize,
    o6: usize,
    o12: usize,
    o16: usize,
) -> bool {
    if n == 0 {
        return false;
    }
    let len = 12 * n;
    base.copy_within(o11..o11 + len, o5);
    base.copy_within(o12..o12 + len, o6);
    for i in 0..n {
        base[o16 + 4 * i] &= !1;
    }
    true
}

// ===========================================================================
// sub_54909C: install the audio tick callback and query eacsnd caps.
// ===========================================================================

/// sub_54909C @ 0x0054909C. If dword_9EF384 == 0 it writes 0x54B760 (the
/// sub_54B760 tick callback). Then sub_548E2C(): hModule != 0 -> 0, otherwise
/// it loads eacsnd.dll and checks version 0x120005 (negative -> -1). Then
/// hWnd = sub_54F8C0(), caps = dword_9E6D78(hWnd); caps > 0 ->
/// caps | 0x10000, else caps unchanged. `hook` is dword_9EF384, `init_result`
/// is sub_548E2C()'s return, `caps` is the result of the DLL caps call.
pub fn r602ah_54909c_apply(hook: &mut u32, init_result: i32, caps: i32) -> i32 {
    if *hook == 0 {
        *hook = 0x0054_B760;
    }
    if init_result < 0 {
        return -1;
    }
    if caps > 0 {
        caps | 0x10000
    } else {
        caps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r602ah_code_hashes_pin_the_same_eight_bodies_in_all_seven_dumps() {
        assert_eq!(r602ah_fnv1a64(&R602AH_49DDA0_CODE), R602AH_49DDA0_FNV1A64);
        assert_eq!(r602ah_fnv1a64(&R602AH_49DDF0_CODE), R602AH_49DDF0_FNV1A64);
        assert_eq!(r602ah_fnv1a64(&R602AH_471F20_CODE), R602AH_471F20_FNV1A64);
        assert_eq!(r602ah_fnv1a64(&R602AH_5499C0_CODE), R602AH_5499C0_FNV1A64);
        assert_eq!(r602ah_fnv1a64(&R602AH_4892C0_CODE), R602AH_4892C0_FNV1A64);
        assert_eq!(r602ah_fnv1a64(&R602AH_555810_CODE), R602AH_555810_FNV1A64);
        assert_eq!(r602ah_fnv1a64(&R602AH_444880_CODE), R602AH_444880_FNV1A64);
        assert_eq!(r602ah_fnv1a64(&R602AH_54909C_CODE), R602AH_54909C_FNV1A64);
        // Instruction signatures read directly from the dumps.
        assert_eq!(&R602AH_49DDA0_CODE[..4], &[0x53, 0x51, 0x52, 0x55]);
        assert_eq!(&R602AH_49DDF0_CODE[..4], &[0x53, 0x51, 0x52, 0x55]);
        assert_eq!(&R602AH_471F20_CODE[..4], &[0x52, 0x55, 0x89, 0xE5]);
        assert_eq!(&R602AH_5499C0_CODE[..4], &[0x51, 0x80, 0x3D, 0x70]);
        assert_eq!(&R602AH_4892C0_CODE[..4], &[0x51, 0x55, 0x89, 0xE5]);
        assert_eq!(&R602AH_555810_CODE[..4], &[0x51, 0x56, 0x89, 0xC1]);
        assert_eq!(&R602AH_444880_CODE[..4], &[0x52, 0x55, 0x89, 0xE5]);
        assert_eq!(&R602AH_54909C_CODE[..4], &[0x83, 0x3D, 0x84, 0xF3]);
    }

    #[test]
    fn r602ah_49dda0_49ddf0_scale_rect_from_dump_globals() {
        for i in 0..7 {
            let r = R602AH_RECT_853A00[i];
            let width = r[2] as i32;
            let height = r[3] as i32;
            assert_eq!(r602ah_49dda0_scale(width, 100), width * 100 / 640);
            assert_eq!(r602ah_49ddf0_scale(height, 100), height * 100 / 480);
        }
        // pairfinal / gstatecheck / inputlive / inputlive2: 3840x1920 rect
        assert_eq!(R602AH_RECT_853A00[0], [0, 120, 3840, 1920]);
        assert_eq!(r602ah_49dda0_scale(3840, 100), 600);
        assert_eq!(r602ah_49ddf0_scale(1920, 100), 400);
        // gstatecheck2 / pause: 3840x2160 rect
        assert_eq!(R602AH_RECT_853A00[2], [0, 0, 3840, 2160]);
        assert_eq!(r602ah_49dda0_scale(3840, 100), 600);
        assert_eq!(r602ah_49ddf0_scale(2160, 100), 450);
        // dialog: 640x480 rect -> identity scaling
        assert_eq!(R602AH_RECT_853A00[5], [0, 0, 640, 480]);
        assert_eq!(r602ah_49dda0_scale(640, 100), 100);
        assert_eq!(r602ah_49ddf0_scale(480, 100), 100);
        // x86 idiv truncates toward zero: 101*2160/480 = 454.5 -> 454
        assert_eq!(r602ah_49ddf0_scale(2160, 101), 454);
        assert_eq!(r602ah_49dda0_scale(3840, -100), -600);
        assert_eq!(r602ah_49ddf0_scale(2160, -101), -454);
    }

    #[test]
    fn r602ah_471f20_walks_all_23_dumped_list_nodes_and_position_cache() {
        assert_eq!(R602AH_471F20_PLUS4, 0x29);
        assert!(R602AH_471F20_CACHE_POSITION_OK.iter().all(|&b| b));
        assert!(R602AH_471F20_CACHE_TAIL_ZERO.iter().all(|&b| b));
        for (di, &head) in R602AH_471F20_HEADS.iter().enumerate() {
            let nodes: Vec<u32> = R602AH_471F20_OFFSETS
                .iter()
                .map(|&o| (i64::from(head) + i64::from(o)) as u32)
                .collect();
            let next_of = |p: u32| -> u32 {
                let i = nodes.iter().position(|&x| x == p).expect("dump node");
                if i + 1 < nodes.len() {
                    nodes[i + 1]
                } else {
                    0
                }
            };
            let mut state = head;
            let mut visited = Vec::new();
            loop {
                let r = r602ah_471f20_pop(&mut state, next_of);
                if r == 0 {
                    break;
                }
                visited.push(r);
            }
            assert_eq!(state, 0);
            assert_eq!(visited.len(), 22);
            assert_eq!(&visited[..], &nodes[1..]);
            assert_eq!(R602AH_471F20_DWORD_68A090[di], 23);
        }
        assert_eq!(R602AH_471F20_NAMES[0], "BMW M5");
        assert_eq!(R602AH_471F20_NAMES[9], "La Niña");
        assert_eq!(R602AH_471F20_NAMES[22], "Knockout");
        assert_eq!(R602AH_471F20_IDXS[0], 6);
        assert_eq!(R602AH_471F20_IDXS[22], 33);
        let mut seen = [false; 50];
        for &idx in &R602AH_471F20_IDXS {
            assert!((idx as usize) < 50);
            assert!(!seen[idx as usize]);
            seen[idx as usize] = true;
        }
        assert_eq!(seen.iter().filter(|&&b| b).count(), 23);
        // head == 0 -> 0 without any read; tail node -> 0.
        let mut zero = 0u32;
        assert_eq!(r602ah_471f20_pop(&mut zero, |_| panic!("no read")), 0);
        let mut tail = R602AH_471F20_HEADS[0].wrapping_add(R602AH_471F20_OFFSETS[22] as u32);
        assert_eq!(r602ah_471f20_pop(&mut tail, |_| 0), 0);
        assert_eq!(tail, 0);
    }

    #[test]
    fn r602ah_5499c0_audio_gate_slot_and_level_from_dump() {
        for i in 0..7 {
            assert_eq!(R602AH_5499C0_GATE_9EF370[i], 1);
            assert_eq!(R602AH_5499C0_NONZERO_COUNT[i], 1);
            assert_eq!(R602AH_5499C0_DWORD_5CEB90[i], 0);
            let entry = R602AH_5499C0_SLOT0_ENTRY[i];
            let mut table = [0u32; 32];
            table[0] = entry;
            assert_eq!(r602ah_5499c0_lookup(&table, 0), Some(entry));
            assert_eq!(r602ah_5499c0_lookup(&table, 1), None);
            assert_eq!(r602ah_5499c0_lookup(&table, 31), None);
            assert_eq!(r602ah_5499c0_lookup(&table, 32), None);
            let level = R602AH_5499C0_LEVEL[i];
            let got = r602ah_5499c0_select(true, &table, 0, level, 1000).unwrap();
            assert_eq!(got.entry, entry);
            assert_eq!(got.level, level);
            assert_eq!(got.ramp, 100);
            let handle = R602AH_5499C0_HANDLE[i];
            assert_eq!(handle & 0x1F, R602AH_5499C0_HANDLE_INDEX[i]);
            assert!(R602AH_5499C0_HANDLE_ACTIVE[i]);
        }
        assert_eq!(
            R602AH_5499C0_LEVEL,
            [0x4E, 0x4E, 0x4E, 0x4E, 0x4E, 0x4B, 0x00]
        );
        let table = [0u32; 32];
        assert_eq!(r602ah_5499c0_select(false, &table, 0, 1, 10), Err(-10));
        assert_eq!(r602ah_5499c0_select(true, &table, 0, 1, 10), Err(-8));
        let mut t = [0u32; 32];
        t[3] = 0x1234;
        assert_eq!(r602ah_5499c0_select(true, &t, 32, 1, 10), Err(-8));
        let got = r602ah_5499c0_select(true, &t, 3, 0x7F, -1000).unwrap();
        assert_eq!(got.entry, 0x1234);
        assert_eq!(got.ramp, -100);
        assert_eq!(got.level, 0x7F);
    }

    #[test]
    fn r602ah_4892c0_currency_mode_and_constants_from_dump() {
        for &m in &R602AH_4892C0_MODE_7C3C10 {
            assert_eq!(m, 0);
            assert_eq!(
                r602ah_4892c0_format(m as i32, 1234.0, false).as_deref(),
                Some("$1234")
            );
            assert_eq!(
                r602ah_4892c0_format(m as i32, 0.0, false).as_deref(),
                Some("$0")
            );
        }
        assert_eq!(f64::from_bits(R602AH_597A2D_BITS), 1.75);
        assert_eq!(f64::from_bits(R602AH_597A35_BITS), 5.68);
        assert_eq!(f64::from_bits(R602AH_597A3D_BITS), 9.2);
        assert_eq!(f32::from_bits(R602AH_597A45_BITS), 1852.0);
        assert_eq!(f64::from_bits(R602AH_597A4D_BITS), 7.5);
        assert_eq!(f64::from_bits(R602AH_597A55_BITS), 1e-6);
        assert_eq!(f32::from_bits(R602AH_597A5D_BITS), 1_000_000.0);
        assert_eq!(f64::from_bits(R602AH_597A65_BITS), 119.3);
        assert_eq!(
            r602ah_4892c0_format(1, 10.0, false).as_deref(),
            Some("18 DM")
        );
        assert_eq!(
            r602ah_4892c0_format(2, 10.0, false).as_deref(),
            Some("57 F")
        );
        assert_eq!(
            r602ah_4892c0_format(3, 10.0, false).as_deref(),
            Some("10 C")
        );
        assert_eq!(
            r602ah_4892c0_format(3, 10.0, true).as_deref(),
            Some("92 pesos")
        );
        assert_eq!(
            r602ah_4892c0_format(4, 10.0, false).as_deref(),
            Some("18520 L")
        );
        assert_eq!(
            r602ah_4892c0_format(5, 2_000_000.0, false).as_deref(),
            Some("15.0 mil SEK")
        );
        assert_eq!(
            r602ah_4892c0_format(5, 2.0, false).as_deref(),
            Some("15 SEK")
        );
        assert_eq!(
            r602ah_4892c0_format(6, 10.0, false).as_deref(),
            Some("$1193 Y")
        );
        assert_eq!(r602ah_4892c0_format(7, 10.0, false), None);
        assert_eq!(r602ah_4892c0_format(-1, 10.0, false), None);
        // sub_4892C0's local buffer at [ebp-0x40c] is 1024 bytes.
        for m in 0..=6 {
            let s = r602ah_4892c0_format(m, 123456789.0, true).unwrap();
            assert!(s.len() < 1024);
        }
    }

    #[test]
    fn r602ah_555810_memmove_copies_dump_bytes_in_both_directions() {
        let s = R602AH_555810_SOURCE_24;
        assert_eq!(f64::from_le_bytes(s[0..8].try_into().unwrap()), 1.75);
        assert_eq!(f64::from_le_bytes(s[8..16].try_into().unwrap()), 5.68);
        assert_eq!(f64::from_le_bytes(s[16..24].try_into().unwrap()), 9.2);

        // forward, non-overlapping (dst >= src + count)
        let mut buf = [0xAAu8; 64];
        buf[..24].copy_from_slice(&s);
        let o = r602ah_555810_memmove(&mut buf, 0, 32, 24);
        assert!(o.forward);
        assert_eq!(o.prefix, 0);
        assert_eq!(o.ret, 56);
        assert_eq!(&buf[32..56], &s);
        assert_eq!(&buf[..24], &s);

        // backward: dst > src and dst < src + count
        let mut buf = [0xAAu8; 64];
        buf[..24].copy_from_slice(&s);
        let o = r602ah_555810_memmove(&mut buf, 0, 4, 20);
        assert!(!o.forward);
        assert_eq!(o.prefix, 0);
        assert_eq!(o.ret, 0);
        assert_eq!(&buf[4..24], &s[..20]);
        assert_eq!(&buf[..4], &s[..4]);

        // forward when dst <= src
        let mut buf = [0xAAu8; 64];
        buf[..24].copy_from_slice(&s);
        let o = r602ah_555810_memmove(&mut buf, 8, 0, 16);
        assert!(o.forward);
        assert_eq!(o.prefix, 0);
        assert_eq!(o.ret, 16);
        assert_eq!(&buf[..16], &s[8..24]);
        assert_eq!(&buf[16..24], &s[16..24]);

        // forward with the (4 - (src & 3)) & 3 alignment prefix
        let mut buf = [0xAAu8; 64];
        buf[..24].copy_from_slice(&s);
        let o = r602ah_555810_memmove(&mut buf, 1, 32, 16);
        assert!(o.forward);
        assert_eq!(o.prefix, 3);
        assert_eq!(o.ret, 48);
        assert_eq!(&buf[32..48], &s[1..17]);

        // count < 4 always takes the backward byte loop
        let mut buf = [0xAAu8; 64];
        buf[..24].copy_from_slice(&s);
        let o = r602ah_555810_memmove(&mut buf, 0, 4, 3);
        assert!(!o.forward);
        assert_eq!(o.ret, 0);
        assert_eq!(&buf[4..7], &s[..3]);
        assert_eq!(buf[7], s[7]);
        assert_eq!(buf[3], s[3]);

        // count == 0 returns src, copies nothing
        let mut buf = [0xAAu8; 64];
        buf[..24].copy_from_slice(&s);
        let o = r602ah_555810_memmove(&mut buf, 2, 40, 0);
        assert!(!o.forward);
        assert_eq!(o.ret, 2);
        assert_eq!(&buf[..24], &s);
        assert_eq!(&buf[24..], &[0xAA; 40]);

        // boundary dst == src + count is forward; dst == src is forward
        let mut buf = [0xAAu8; 64];
        buf[..24].copy_from_slice(&s);
        let o = r602ah_555810_memmove(&mut buf, 0, 24, 24);
        assert!(o.forward);
        assert_eq!(o.ret, 48);
        assert_eq!(&buf[24..48], &s);
        let mut buf = [0xAAu8; 64];
        buf[..24].copy_from_slice(&s);
        let o = r602ah_555810_memmove(&mut buf, 4, 4, 12);
        assert!(o.forward);
        assert_eq!(o.ret, 16);
        assert_eq!(&buf[4..16], &s[4..16]);
    }

    #[test]
    fn r602ah_444880_zeroes_and_fce_finalize_postconditions_from_dump() {
        let mut b558 = [0xFFu8; 40];
        let mut ba74 = [0xFFu8; 80];
        let fce = r602ah_444880_reset(&mut b558, &mut ba74, R602AH_444880_PAIRFINAL_RACER0_FCE);
        assert_eq!(fce, 0x5BAEB60);
        assert!(b558.iter().all(|&x| x == 0));
        assert!(ba74.iter().all(|&x| x == 0));

        assert_eq!(R602AH_444880_RACER_COUNT, [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(R602AH_444880_COPY_EQUAL_RACERS, 48);
        assert_eq!(R602AH_444880_MASK_BIT0_SET_TOTAL, 0);
        assert_eq!(R602AH_444880_ZERO_558_RACERS, 48);
        assert_eq!(R602AH_444880_ZERO_A74_RACERS, 48);
        assert_eq!(R602AH_444880_FCE_N[0][0], 1244);
        assert_eq!(
            R602AH_444880_PAIRFINAL_RACER0_OFFSETS,
            [0, 14928, 191864, 206792, 256552]
        );
        assert_eq!(R602AH_444880_PAIRFINAL_RACER0_FCE, 0x5BAEB60);
        assert_eq!(R602AH_444880_PAIRFINAL_RACER0_RACER, 0x661D98);
        let f = R602AH_444880_PAIRFINAL_RACER0_FNV;
        assert_eq!(f[0], f[1]);
        assert_eq!(f[2], f[3]);
        assert_ne!(f[0], f[2]);
        let mut total = 0usize;
        for arr in &R602AH_444880_FCE_N {
            for &n in arr {
                assert!(n > 0);
                total += 1;
            }
        }
        assert_eq!(total, 48);

        // Model of sub_4EF160 on synthetic arrays with the dump offsets.
        let n = 8usize;
        let (o5, o11, o6, o12, o16) = (0usize, 128usize, 256usize, 384usize, 512usize);
        let mut base = [0u8; 1024];
        for i in 0..12 * n {
            base[o11 + i] = (i as u8).wrapping_mul(3).wrapping_add(1);
            base[o12 + i] = (i as u8).wrapping_mul(5).wrapping_add(2);
        }
        for i in 0..n {
            base[o16 + 4 * i..o16 + 4 * i + 4].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        }
        assert!(r602ah_4ef160_finish(&mut base, n, o5, o11, o6, o12, o16));
        assert_eq!(&base[o5..o5 + 12 * n], &base[o11..o11 + 12 * n]);
        assert_eq!(&base[o6..o6 + 12 * n], &base[o12..o12 + 12 * n]);
        for i in 0..n {
            let w = u32::from_le_bytes(base[o16 + 4 * i..o16 + 4 * i + 4].try_into().unwrap());
            assert_eq!(w, 0xFFFF_FFFE);
        }
        // n == 0 (sub_4EF160's a1[3] == 0 path) leaves the base untouched.
        let mut empty = [0x5Au8; 1024];
        assert!(!r602ah_4ef160_finish(&mut empty, 0, o5, o11, o6, o12, o16));
        assert!(empty.iter().all(|&x| x == 0x5A));
    }

    #[test]
    fn r602ah_54909c_reads_dll_caps_cache_and_sets_ready_bit() {
        for i in 0..7 {
            assert_eq!(R602AH_54909C_DWORD_9EF384[i], 0x54B760);
            assert_eq!(
                R602AH_54909C_FN_9E6D78[i],
                R602AH_54909C_HMODULE[i].wrapping_add(R602AH_54909C_CAPS_FN_RVA)
            );
            assert_ne!(R602AH_54909C_HMODULE[i], 0);
            assert_ne!(R602AH_54909C_HWND[i], 0);
            assert_eq!(R602AH_54909C_DLL_CAPS_CACHE[i], 15887);
            assert_eq!(R602AH_54909C_DLL_CAPS_CACHE[i], 0x3E0F);
            let mut hook = R602AH_54909C_DWORD_9EF384[i];
            let r = r602ah_54909c_apply(&mut hook, 0, R602AH_54909C_DLL_CAPS_CACHE[i]);
            assert_eq!(hook, 0x54B760);
            assert_eq!(r, 0x13E0F);
            assert_eq!(r, 15887 | 0x10000);
            // caller sub_41F3C0 tests this bit; it is clear for 0x13E0F.
            assert_eq!(r & 0x20000, 0);
        }
        // Synthetic branches of sub_54909C / sub_548E2C.
        let mut hook = 0u32;
        assert_eq!(r602ah_54909c_apply(&mut hook, 0, 0), 0);
        assert_eq!(hook, 0x54B760);
        let mut hook = 0x54B760u32;
        assert_eq!(r602ah_54909c_apply(&mut hook, -1, 5), -1);
        assert_eq!(r602ah_54909c_apply(&mut hook, 0, 0), 0);
        assert_eq!(r602ah_54909c_apply(&mut hook, 0, -3), -3);
        assert_eq!(r602ah_54909c_apply(&mut hook, 0, 1), 0x10001);
    }
}
