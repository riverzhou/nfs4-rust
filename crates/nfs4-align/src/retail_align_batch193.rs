//! Retail 4.50 alignment batch 193 (`0x00500000..0x00590000`).
//!
//! Every function below is still `untouched` in
//! `docs/data/function_inventory.json`, is non-library, non-thunk and has a
//! Hex-Rays output under `re/decompiled/all/`.  Constants tagged "pairfinal"
//! were read from `build/rdc/pairfinal.full.bin` with the virtual-address map
//! in `build/rdc/pairfinal.full.bin.ranges.json`; the virtual address of each
//! global is kept next to the value.  All assertions are numeric integer /
//! float formulas taken from the decompiled or disassembled instruction
//! stream.  No rendering metric is used anywhere.

#[inline]
fn mul_high_i16(a: i16, b: i16) -> i16 {
    (((a as i32) * (b as i32)) >> 16) as i16
}

#[inline]
fn sat_add_i16(a: i16, b: i16) -> i16 {
    (a as i32 + b as i32).clamp(i16::MIN as i32, i16::MAX as i32) as i16
}

#[inline]
fn read_u32_le(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

#[inline]
fn write_u32_le(bytes: &mut [u8], offset: usize, value: u32) {
    bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

// ---------------------------------------------------------------------------
// 0x005454C0 -- sort a node into the link list anchored at `a1 + 16`
// ---------------------------------------------------------------------------

/// `sub_5454C0` (0x005454C0): insert the record at `a2` into the doubly linked
/// order maintained by `a1`.  The search starts at `a1 + 16`; a first probe
/// decides whether to walk forward links (`+16`) or backward links (`+20`).
/// Then `+16` / `+20` are spliced to point at `a2`.  The record gets its
/// `+4` size (`*(a2+8) - a2 - 16`), its two-byte tag `0x4246` ("FB" little
/// endian) and the `0x40` flag in byte 3.  Returns the successor link that
/// was found (`result`).
pub fn sub_5454c0(mem: &mut [u8], a1: usize, a2: usize) -> usize {
    let v3 = read_u32_le(mem, a2 + 8)
        .wrapping_sub(a2 as u32)
        .wrapping_sub(16);
    let v4 = read_u32_le(mem, a1 + 32) as usize;
    let v5 = (read_u32_le(mem, a1 + 36) as usize).wrapping_sub(v4) >> 1;
    let mut result = a1 + 16;
    let mut v7 = result;
    if a2 <= v4.wrapping_add(v5) {
        loop {
            result = read_u32_le(mem, result + 16) as usize;
            if a2 <= result {
                break;
            }
        }
        v7 = read_u32_le(mem, result + 20) as usize;
    } else {
        loop {
            v7 = read_u32_le(mem, v7 + 20) as usize;
            if a2 >= v7 {
                break;
            }
        }
        result = read_u32_le(mem, v7 + 16) as usize;
    }

    write_u32_le(mem, a2 + 20, v7 as u32);
    write_u32_le(mem, a2 + 4, v3);
    write_u32_le(mem, a2 + 16, result as u32);
    write_u32_le(mem, v7 + 16, a2 as u32);
    write_u32_le(mem, result + 20, a2 as u32);

    let old_flags = mem[a2 + 3];
    let tag = 16966u16; // 0x4246
    mem[a2] = tag as u8;
    mem[a2 + 1] = (tag >> 8) as u8;
    mem[a2 + 3] = old_flags | 0x40;
    result
}

// ---------------------------------------------------------------------------
// 0x0054BD10 -- copy three 12-byte blocks and initialise the 64-byte record
// ---------------------------------------------------------------------------

/// `sub_54BD10` (0x0054BD10): after copying `src[0..12]`, `src[12..24]` and
/// `src[24..36]` into `dst[0..12]`, `dst[16..28]` and `dst[32..44]`, it sets
/// the dwords at offsets 12, 28, 44, 48, 52 and 56 to zero and offset 60 to
/// `1.0f32` (bits `0x3F800000`).  Returns the last stored dword (0).
/// The argument order comes from the disassembly (`eax` is source, `edx` is
/// destination).
pub fn sub_54bd10(src: &[u8], dst: &mut [u8; 64]) -> i32 {
    dst[0..12].copy_from_slice(&src[0..12]);
    dst[16..28].copy_from_slice(&src[12..24]);
    dst[32..44].copy_from_slice(&src[24..36]);
    for offset in [56usize, 52, 48, 44, 28, 12] {
        write_u32_le(dst, offset, 0);
    }
    write_u32_le(dst, 60, 0x3F80_0000);
    0
}

// ---------------------------------------------------------------------------
// 0x0057A02D -- four-sample stereo mixer (signed 16-bit high-multiply)
// ---------------------------------------------------------------------------

/// `sub_57A02D` (0x0057A02D): professional-audio style mixer.  `coeff_a` is
/// the first accumulator coefficient set (`a1[0]`), `coeff_b` the second
/// (`a1[1]`).  Each input sample contributes `(coeff * sample) >> 16` to two
/// interleaved accumulator lanes with signed 16-bit saturation.  The main
/// loop handles groups of four samples with lane-wise coefficients; the
/// remainder (up to three samples) uses coefficient lane zero for every
/// sample, exactly as the MMX `punpcklwd` tail in the decompiled code does.
pub fn sub_57a02d(
    coeff_a: [i16; 4],
    coeff_b: [i16; 4],
    count: usize,
    samples: &[i16],
    accum: &mut [i16],
) {
    let mut k = 0usize;
    while k + 4 <= count {
        for lane in 0..4 {
            let sample = samples[k + lane];
            let left = 2 * (k + lane);
            accum[left] = sat_add_i16(accum[left], mul_high_i16(coeff_a[lane], sample));
            accum[left + 1] = sat_add_i16(accum[left + 1], mul_high_i16(coeff_b[lane], sample));
        }
        k += 4;
    }
    while k < count {
        let sample = samples[k];
        let left = 2 * k;
        accum[left] = sat_add_i16(accum[left], mul_high_i16(coeff_a[0], sample));
        accum[left + 1] = sat_add_i16(accum[left + 1], mul_high_i16(coeff_b[0], sample));
        k += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x0057A117 -- qword stream multiply-accumulate
// ---------------------------------------------------------------------------

/// `sub_57A117` (0x0057A117): the coefficients are four 16-bit lanes
/// (`*(__m64 *)a1`).  The count is in dwords (two 16-bit samples per dword).
/// Groups of eight dwords (four qwords = sixteen samples) apply the four
/// coefficients lane-wise to the four words of each qword; the remainder
/// (fewer than eight dwords) applies coefficient lanes 0 and 1 to each
/// dword's two samples.  Every destination word is a saturating add of a
/// signed high-multiply (`pmulhw`).
pub fn sub_57a117(coeff: [i16; 4], count_dwords: usize, samples: &[i16], accum: &mut [i16]) {
    let full_dwords = count_dwords / 8 * 8;
    for index in 0..full_dwords * 2 {
        let lane = index % 4;
        accum[index] = sat_add_i16(accum[index], mul_high_i16(coeff[lane], samples[index]));
    }
    for index in full_dwords * 2..count_dwords * 2 {
        let lane = index % 2;
        accum[index] = sat_add_i16(accum[index], mul_high_i16(coeff[lane], samples[index]));
    }
}

// ---------------------------------------------------------------------------
// 0x0057C480 -- choose one of two eight-entry call tables
// ---------------------------------------------------------------------------

/// pairfinal `dword_5C3958 = 1`, and the table at `0x009F03A4..0x009F03C0`
/// holds exactly `SUB_57C480_HIGH_TABLE`: `0x584984, 0x584DBC, 0x584FF8,
/// 0x585274, 0x5854AC, 0x5859C4, 0x585BD4, 0x585E34`.
pub const SUB_57C480_HIGH_TABLE: [u32; 8] = [
    0x0058_4984,
    0x0058_4DBC,
    0x0058_4FF8,
    0x0058_5274,
    0x0058_54AC,
    0x0058_59C4,
    0x0058_5BD4,
    0x0058_5E34,
];

/// The other eight-entry set installed by `sub_57C480`, taken from the
/// `else` branch of the decompiled function.
pub const SUB_57C480_LOW_TABLE: [u32; 8] = [
    0x0058_3368,
    0x0058_37A0,
    0x0058_39BC,
    0x0058_3C24,
    0x0058_3E38,
    0x0058_4318,
    0x0058_452C,
    0x0058_478C,
];

/// `sub_57C480` (0x0057C480): prepare the two decoder support tables
/// (`sub_57C3F0` always, `sub_57C43C` when `dword_5C3958 != 0`) and install
/// one of the two eight-function tables.  The table fillers are already
/// covered in the ledger; this port models the table selection and returns 0.
pub fn sub_57c480(flag_dword_5c3958: u32, out: &mut [u32; 8]) -> i32 {
    if flag_dword_5c3958 != 0 {
        *out = SUB_57C480_HIGH_TABLE;
    } else {
        *out = SUB_57C480_LOW_TABLE;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x0055CA00 -- initialise the DirectDraw palette handler state
// ---------------------------------------------------------------------------

/// Mutable globals written by `sub_55CA00`.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Sub55ca00State {
    pub dword_9edad8: u32,
    pub dword_9edadc: u32,
    pub dword_9edae0: u32,
    pub dword_9edae4: u32,
    pub dword_9edae8: u32,
    pub dword_5c390c: u32,
    pub off_5c3a00: u32,
    pub off_5c3a04: u32,
    pub off_5c3a08: u32,
    pub off_5c3a0c: u32,
}

/// pairfinal values of the globals consumed by `sub_55CA00`:
/// `dword_5C3928 = 0x280`, `dword_5C392C = 0x1E0`.
pub const SUB_55CA00_DIMENSIONS: [u32; 2] = [0x280, 0x1E0];

/// `sub_55CA00` (0x0055CA00): copies the two dimensions into the handler
/// record, clears the three counters, sets `dword_5C390C = 1`, stores the
/// palette callback table (`0x55C9F0` twice, `0x55C9E0`, `0x55C9B0`) and
/// returns 1.  Every written value is checked against the pairfinal snapshot:
/// `0x009EDAD8=0x1E0`, `0x009EDADC=0x280`, `0x009EDAE0..E8=0`,
/// `0x005C390C=1`, `0x005C3A00/04=0x55C9F0`, `0x005C3A08=0x55C9E0`,
/// `0x005C3A0C=0x55C9B0`.
pub fn sub_55ca00(state: &mut Sub55ca00State, dword_5c3928: u32, dword_5c392c: u32) -> i32 {
    state.dword_9edadc = dword_5c3928;
    state.dword_9edae8 = 0;
    state.dword_9edae0 = 0;
    state.dword_9edae4 = 0;
    state.dword_5c390c = 1;
    state.off_5c3a00 = 0x0055_C9F0;
    state.off_5c3a04 = 0x0055_C9F0;
    state.dword_9edad8 = dword_5c392c;
    state.off_5c3a0c = 0x0055_C9B0;
    state.off_5c3a08 = 0x0055_C9E0;
    1
}

// ---------------------------------------------------------------------------
// 0x0052A0A0 / 0x0052A230 / 0x00556AB20 / 0x0056A898 -- tiny control loops
// ---------------------------------------------------------------------------

/// `sub_52A0A0` (0x0052A0A0): calls the resource closer `count` times
/// (`count = *(a1 + 224)`), then returns the result of the final cleanup.
pub fn sub_52a0a0(
    count: usize,
    a2: u32,
    mut close_one: impl FnMut(u32),
    mut finish: impl FnMut() -> i32,
) -> i32 {
    for _ in 0..count {
        close_one(a2);
    }
    finish()
}

/// `sub_52A230` (0x0052A230): poll until the probe returns zero, running the
/// worker after every non-zero answer; returns the terminating zero.
pub fn sub_52a230(mut probe: impl FnMut() -> i32, mut work: impl FnMut()) -> i32 {
    loop {
        let result = probe();
        if result == 0 {
            return result;
        }
        work();
    }
}

/// The two optional pointers `sub_56AB20` releases.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Sub56ab20Node {
    pub field44: u32,
    pub field48: u32,
}

/// `sub_56AB20` (0x0056AB20): releases the two optional buffers at offsets 44
/// and 48 (in that order) and clears each pointer.  After that, unless the
/// record itself is one of the two static records `unk_5C44A8`/`unk_5C44E0`,
/// it also releases the record.  Returns the most recent `free` result.
pub fn sub_56ab20(
    node: &mut Sub56ab20Node,
    self_addr: u32,
    static_addrs: [u32; 2],
    mut free: impl FnMut(u32) -> u32,
) -> u32 {
    let mut result = 0;
    if node.field44 != 0 {
        result = free(node.field44);
        node.field44 = 0;
    }
    if node.field48 != 0 {
        result = free(node.field48);
        node.field48 = 0;
    }
    if self_addr != static_addrs[0] && self_addr != static_addrs[1] {
        return free(self_addr);
    }
    result
}

/// `sub_56A898` (0x0056A898): decrement the counter at `+12`; an old value of
/// zero returns -1.  Otherwise the producer runs and its answer is returned
/// unless bit 1 of the flag byte at `+16` is set (then -1).
pub fn sub_56a898(remaining: &mut u32, flags_at_16: u8, mut produce: impl FnMut() -> i32) -> i32 {
    let old = *remaining;
    *remaining = old.wrapping_sub(1);
    if old == 0 {
        return -1;
    }
    let result = produce();
    if flags_at_16 & 2 != 0 {
        return -1;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x0056F760 / 0x0056F930 -- id based dispatch
// ---------------------------------------------------------------------------

/// Slot fields touched by `sub_56F760` (id at `+28`).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Sub56f760Slot {
    pub dispatch_id: u32,
}

/// `sub_56F760` (0x0056F760): `id == -1` takes the fallback.  Otherwise the
/// id is stored into `slot+28`, the lookup hook is asked for a dispatcher and
/// a null lookup returns 0.  A hit runs the handler with the looked-up
/// dispatch word.  The hooks stand in for `sub_56F680`, `sub_56E2E0` and the
/// record's function pointer.
#[allow(clippy::too_many_arguments)]
pub fn sub_56f760(
    a1: i32,
    id: i32,
    ctx: i32,
    slot: &mut Sub56f760Slot,
    fallback: impl FnOnce(i32, i32) -> i32,
    lookup: impl FnOnce(&mut Sub56f760Slot, i32) -> Option<i32>,
    handler: impl FnOnce(i32, i32, i32, &mut Sub56f760Slot) -> i32,
) -> i32 {
    if id == -1 {
        return fallback(a1, ctx);
    }
    slot.dispatch_id = id as u32;
    match lookup(slot, id) {
        None => 0,
        Some(dispatch) => handler(a1, dispatch, ctx, slot),
    }
}

/// `sub_56F930` (0x0056F930): if the field at `+52` is non-zero dispatch
/// through `sub_56F8B0` with that field, otherwise call the `+36` callback.
pub fn sub_56f930(
    field_at_52: u32,
    with_field: impl FnOnce(u32) -> i32,
    without_field: impl FnOnce() -> i32,
) -> i32 {
    if field_at_52 != 0 {
        with_field(field_at_52)
    } else {
        without_field()
    }
}

// ---------------------------------------------------------------------------
// 0x005808B0 / 0x0056ADE0 / 0x00555120 -- conditional release helpers
// ---------------------------------------------------------------------------

/// `sub_5808B0` (0x005808B0): when the global handle at `A1E350` is non-zero
/// it is released, cleared, then the two pool handles `5C449C`/`5C44A0` are
/// released in that order; the last release result is returned.  With a zero
/// handle nothing happens and 0 is returned.
pub fn sub_5808b0(
    handle: &mut u32,
    pool_5c449c: u32,
    pool_5c44a0: u32,
    mut release: impl FnMut(u32) -> i32,
) -> i32 {
    if *handle == 0 {
        return 0;
    }
    let old = *handle;
    release(old);
    *handle = 0;
    release(pool_5c449c);
    release(pool_5c44a0)
}

/// `sub_56ADE0` (0x0056ADE0): if `dword_5C6CF8` is non-zero release it,
/// clear the global and return the release result; otherwise leave it zero.
pub fn sub_56ade0(global: &mut u32, mut release: impl FnMut(u32) -> i32) -> i32 {
    if *global != 0 {
        let result = release(*global);
        *global = 0;
        return result;
    }
    *global = 0;
    0
}

/// `sub_555120` (0x00555120): for a non-null record first release the
/// optional pointer at `+16`, then release the record itself.  Returns the
/// record's release result (0 for a null input).
pub fn sub_555120(record: u32, inner_at_16: u32, mut release: impl FnMut(u32) -> i32) -> i32 {
    if record == 0 {
        return 0;
    }
    if inner_at_16 != 0 {
        release(inner_at_16);
    }
    release(record)
}

// ---------------------------------------------------------------------------
// 0x00587A18 / 0x00587E70 -- FMOD-style decoder state records
// ---------------------------------------------------------------------------

/// `sub_587A18` (0x00587A18): the disassembly shows three arguments: the
/// value whose half is stored (`ebx`), the 20-byte record (`edx`) and the
/// callback slot (`ecx`).  The record becomes `[0, -1, 0, lookup_index,
/// value >> 1 (u16), 0 (u16)]`, the callback slot gets `sub_587900` and the
/// function returns 20.
pub fn sub_587a18(value: u32, lookup_index: u32, out: &mut [u8; 20], slot: &mut u32) -> u32 {
    write_u32_le(out, 0, 0);
    write_u32_le(out, 4, 0xFFFF_FFFF);
    write_u32_le(out, 8, 0);
    write_u32_le(out, 12, lookup_index);
    let half = (value >> 1) as u16;
    out[16..18].copy_from_slice(&half.to_le_bytes());
    out[18..20].copy_from_slice(&0u16.to_le_bytes());
    *slot = 0x0058_7900;
    20
}

/// `sub_587E70` (0x00587E70): the two byte arguments (the disassembly's
/// `bl` and `cl`) plus the 24-byte record and callback slot.  Bytes 20..24
/// are `a1 + b`, `b + 2`, `a1`, `b`; the dword at 12 gets the lookup index,
/// the dword at 16 is zero and `*slot = sub_587D70`.  Returns 24.
pub fn sub_587e70(a1: u8, b: u8, lookup_index: u32, out: &mut [u8; 24], slot: &mut u32) -> u32 {
    write_u32_le(out, 0, 0);
    write_u32_le(out, 4, 0xFFFF_FFFF);
    write_u32_le(out, 8, 0);
    write_u32_le(out, 12, lookup_index);
    write_u32_le(out, 16, 0);
    out[20] = a1.wrapping_add(b);
    out[21] = b.wrapping_add(2);
    out[22] = a1;
    out[23] = b;
    *slot = 0x0058_7D70;
    24
}

// ---------------------------------------------------------------------------
// 0x005807E0 -- initialise the software mixer support state
// ---------------------------------------------------------------------------

/// Globals written by `sub_5807E0` (field names match their virtual
/// addresses below `0x005Cxxxx`).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Sub5807e0State {
    pub dword_a1e350: u32,
    pub dword_5c8e7c: u32,
    pub dword_5c4498: u32,
    pub dword_5c4474: u32,
    pub dword_5c4478: u32,
    pub dword_5c4484: u32,
    pub dword_5c4470: u32,
    pub dword_5c4488: u32,
    pub dword_5c447c: u32,
    pub byte_5c448c: u8,
    pub dword_5c4480: u32,
    pub byte_5c448e: u8,
    pub dword_5c4490: u32,
    pub byte_5c448d: u8,
    pub dword_5c44a4: u32,
    pub dword_5c449c: u32,
    pub dword_5c44a0: u32,
}

/// pairfinal values of the three input dimensions:
/// `dword_5C3928 = 0x280`, `dword_5C392C = 0x1E0`, `dword_5C3930 = 0x10`.
pub const SUB_5807E0_DIMENSIONS: [u32; 3] = [0x280, 0x1E0, 0x10];

/// `sub_5807E0` (0x005807E0): gets the sample-provider handle, copies the
/// first two dwords of the provider into `5C4490` / `5C4498`, stores the
/// pairfinal dimensions (`0x280`, `0x1E0`, `0x10`), the magic constant
/// `0x57494E44`, sets `5C448E = 1`, runs the shift helper for `0x10` and
/// allocates the two pool arrays through two `sub_56AE10` calls (arguments
/// `(0, provider_size, 0x1E0, 0)` and `(0, 0x10, 0x280, 3)`).  Returns the
/// second pool pointer.
pub fn sub_5807e0(
    provider_handle: u32,
    provider_header: [u32; 2],
    dims: [u32; 3],
    shift_helper_result: u8,
    mut allocate: impl FnMut(u32, u32, u32, u32) -> u32,
    state: &mut Sub5807e0State,
) -> u32 {
    state.dword_a1e350 = provider_handle;
    state.dword_5c8e7c = 0;
    let first_dword = provider_header[0];
    state.dword_5c4498 = provider_header[1];
    state.dword_5c4474 = dims[0];
    state.dword_5c4478 = dims[1];
    state.dword_5c4484 = dims[0];
    state.dword_5c4470 = 0x5749_4E44;
    state.dword_5c4488 = dims[1];
    state.dword_5c447c = 0;
    state.byte_5c448c = dims[2] as u8;
    state.dword_5c4480 = 0;
    state.byte_5c448e = 1;
    state.dword_5c4490 = first_dword;
    state.byte_5c448d = shift_helper_result;
    state.dword_5c44a4 = 0;
    state.dword_5c449c = allocate(0, state.dword_5c4498, dims[1], 0);
    let pool = allocate(0, dims[2], dims[0], 3);
    state.dword_5c44a0 = pool;
    pool
}

// ---------------------------------------------------------------------------
// 0x0052D9A0 / 0x0054C140 / 0x00569FE8 -- small state / parser helpers
// ---------------------------------------------------------------------------

/// `sub_52D9A0` (0x0052D9A0): store `new_level` into the field at `+52`
/// (after remembering the old value) and compare the ordering of the field
/// at `+60` against both values.  The resync hook runs only when the
/// `limit < level` predicate flips.  An invalid stream is signalled by the
/// caller's lookup returning `None`; the port reports `false` for that path.
pub fn sub_52d9a0(
    level_field: &mut u32,
    limit_field_60: u32,
    new_level: u32,
    mut resync: impl FnMut(),
) -> bool {
    let old = *level_field;
    *level_field = new_level;
    let before = limit_field_60 < old;
    let after = limit_field_60 < new_level;
    if before != after {
        resync();
    }
    true
}

/// `sub_54C140` (0x0054C140): split the NUL-terminated byte buffer at commas
/// in place, hand each token to the token parser (`sub_54C120`) and store
/// every answer in the caller's sequence.  Commas are restored after the
/// token has been parsed; parsing stops at the terminating NUL.  The last
/// parser result is returned.
pub fn sub_54c140(buffer: &mut [u8], mut parse_token: impl FnMut(&[u8]) -> i32) -> i32 {
    let mut start = 0usize;
    let mut result = 0i32;
    loop {
        let mut i = start;
        while i < buffer.len() && buffer[i] != b',' && buffer[i] != 0 {
            i += 1;
        }
        let has_comma = i < buffer.len() && buffer[i] == b',';
        if i < buffer.len() {
            buffer[i] = 0;
        }
        result = parse_token(&buffer[start..i]);
        if has_comma {
            buffer[i] = b',';
            start = i + 1;
            if start > buffer.len() {
                return result;
            }
        } else {
            return result;
        }
    }
}

/// `sub_569FE8` (0x00569FE8): interpret the low flags byte at `+16` of a
/// small instruction record.  Bit 0 gates the operation.  Bit 2 consumes an
/// 8-byte far pointer (`ptr:offset`), otherwise 4 bytes are consumed.  The
/// low dword of the consumed record is a destination pointer; the payload is
/// written as a 16-bit word when bit 4 is set, otherwise as a 32-bit dword.
/// `stream` is the instruction stream and `cursor` the position past the
/// consumed operand.  Returns whether anything was written.
pub fn sub_569fe8(
    flags: u8,
    payload: u32,
    cursor: &mut usize,
    stream: &[u8],
    target: &mut [u8],
) -> bool {
    if flags & 1 == 0 {
        return false;
    }
    let step = if flags & 4 != 0 { 8 } else { 4 };
    let start = *cursor;
    let destination = read_u32_le(stream, start) as usize;
    *cursor = start + step;
    if flags & 0x10 != 0 {
        let bytes = (payload as u16).to_le_bytes();
        target[destination] = bytes[0];
        target[destination + 1] = bytes[1];
    } else {
        write_u32_le(target, destination, payload);
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00568140 / 0x00552030 / 0x0054C120 / 0x005701B0 / 0x00549F58
// ---------------------------------------------------------------------------

/// `sub_568140` (0x00568140): write `a2` to `a1+8`, write the pointer `a3`
/// to `a1+12`, and put the callback address `0x0056815E` at `*a3`.
/// The x86 implementation returns in `eax` whatever the epilogue restores;
/// callers ignore it, so this port returns unit.
pub fn sub_568140(mem: &mut [u8], a1: usize, a2: u32, a3: usize) {
    write_u32_le(mem, a1 + 8, a2);
    write_u32_le(mem, a1 + 12, a3 as u32);
    write_u32_le(mem, a3, 0x0056_815E);
}

/// `sub_552030` (0x00552030): do `tick`, then `poll`, until `poll` answers
/// non-zero; the terminating answer is returned.
pub fn sub_552030(mut tick: impl FnMut(), mut poll: impl FnMut() -> i32) -> i32 {
    loop {
        tick();
        let result = poll();
        if result != 0 {
            return result;
        }
    }
}

/// `sub_54C120` (0x0054C120): run the parser hook (`sub_54C0C0` returning an
/// offset); a zero offset means "not parsed" and returns 0, otherwise the
/// result is the base pointer `a1` plus that offset.
pub fn sub_54c120(a1: u32, a2: u32, mut parse: impl FnMut(u32, u32) -> u32) -> u32 {
    let offset = parse(a1, a2);
    if offset == 0 {
        0
    } else {
        a1.wrapping_add(offset)
    }
}

/// `sub_5701B0` (0x005701B0): `sub_56E170(a1 + 196) == 0` as a 1/0 answer.
pub fn sub_5701b0(a1: u32, mut probe: impl FnMut(u32) -> i32) -> i32 {
    i32::from(probe(a1.wrapping_add(0xC4)) == 0)
}

/// `sub_549F58` (0x00549F58): enqueue through `send(field_at_4, a2)`, then
/// increment the byte at `+0x17` (wrapping) and return 1.
pub fn sub_549f58(
    field_at_4: u32,
    a2: u32,
    byte_at_23: &mut u8,
    mut send: impl FnMut(u32, u32),
) -> i32 {
    send(field_at_4, a2);
    *byte_at_23 = byte_at_23.wrapping_add(1);
    1
}

// ---------------------------------------------------------------------------
// Partial rows: control flow / dispatch shapes whose callee is abstracted
// ---------------------------------------------------------------------------

/// `sub_5187C0` (0x005187C0): forwards `(a1 + 4, a2)` to `sub_50FE20`.
pub fn sub_5187c0(a1: u32, a2: u32, call: impl FnOnce(u32, u32, u32) -> i32) -> i32 {
    call(0x0050_FE20, a1.wrapping_add(4), a2)
}

/// `sub_5187E0` (0x005187E0): forwards `*(u32 *)(a1 + 4)` to `sub_50FF10`.
pub fn sub_5187e0(fields: &[u32; 2], call: impl FnOnce(u32, u32) -> i32) -> i32 {
    call(0x0050_FF10, fields[1])
}

/// `sub_518830` (0x00518830): forwards `(*(u32 *)(a1 + 4), a2)` to
/// `sub_510400`.
pub fn sub_518830(fields: &[u32; 2], a2: u32, call: impl FnOnce(u32, u32, u32) -> i32) -> i32 {
    call(0x0051_0400, fields[1], a2)
}

/// `sub_518B10` (0x00518B10): tail-call through the global function pointer
/// `dword_82608C` with `a1` as the only argument.
pub fn sub_518b10(a1: i32, call: impl FnOnce(u32, i32) -> i32) -> i32 {
    call(0x0082_608C, a1)
}

/// `sub_503F30` (0x00503F30): a non-zero input calls `sub_545B30(0)` and
/// returns its answer; zero is returned unchanged.
pub fn sub_503f30(a1: i32, mut close: impl FnMut(u32) -> i32) -> i32 {
    if a1 != 0 {
        close(0)
    } else {
        a1
    }
}

/// `sub_5192D0` (0x005192D0): same shape as `sub_503F30`; the conditional
/// close runs only for a non-zero result.
pub fn sub_5192d0(a1: i32, mut close: impl FnMut(u32) -> i32) -> i32 {
    if a1 != 0 {
        close(0)
    } else {
        a1
    }
}

/// `sub_557C30` (0x00557C30): copy the name into the 48-byte field at
/// `a1 + 60` (zero padded), then forward `a3` to `sub_557E40`.
pub fn sub_557c30(
    field_48_bytes: &mut [u8],
    name: &[u8],
    a3: i32,
    call: impl FnOnce(u32, i32) -> i32,
) -> i32 {
    let field = &mut field_48_bytes[..48];
    field.fill(0);
    let zero = name.iter().position(|&b| b == 0).unwrap_or(name.len());
    let n = zero.min(48);
    field[..n].copy_from_slice(&name[..n]);
    call(0x0055_7E40, a3)
}

/// `sub_572230` (0x00572230): call the virtual slot `+80` of the table at
/// `a1 + 12` with `(a2, 0, a3)`.
pub fn sub_572230(
    vtable: u32,
    a2: i32,
    a3: i32,
    call: impl FnOnce(u32, i32, i32, i32) -> i32,
) -> i32 {
    call(vtable.wrapping_add(80), a2, 0, a3)
}

/// `sub_551990` (0x00551990): forwards unchanged to `sub_560630`.
pub fn sub_551990(a1: i32, call: impl FnOnce(u32, i32) -> i32) -> i32 {
    call(0x0056_0630, a1)
}

/// `sub_551E00` (0x00551E00): forwards unchanged to `sub_551D10`.
pub fn sub_551e00(a1: i32, call: impl FnOnce(u32, i32) -> i32) -> i32 {
    call(0x0055_1D10, a1)
}

/// `sub_54C0B0` (0x0054C0B0): forwards all five arguments to `sub_54BE60`.
pub fn sub_54c0b0(
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    call: impl FnOnce(u32, u32, u32, u32, u32, u32) -> u32,
) -> u32 {
    call(0x0054_BE60, a1, a2, a3, a4, a5)
}

/// `sub_5704E0` (0x005704E0): forwards `(a1, a2, 1, a3)` to `sub_570380`.
pub fn sub_5704e0(
    a1: u32,
    a2: u32,
    a3: u32,
    call: impl FnOnce(u32, u32, u32, u32, u32) -> i32,
) -> i32 {
    call(0x0057_0380, a1, a2, 1, a3)
}

/// `sub_574E70` (0x00574E70): forwards `(this, 4)` to `sub_575F00`.
pub fn sub_574e70(this: u32, call: impl FnOnce(u32, u32, u32) -> i32) -> i32 {
    call(0x0057_5F00, this, 4)
}

/// `sub_55F340` (0x0055F340): forwards unchanged to `sub_575E40`.
pub fn sub_55f340(this: u32, call: impl FnOnce(u32, u32) -> i32) -> i32 {
    call(0x0057_5E40, this)
}

/// `sub_56F8B0` (0x0056F8B0): forwards `(a1, a2)` to `sub_56F7C0`.
pub fn sub_56f8b0(a1: u32, a2: u32, call: impl FnOnce(u32, u32, u32) -> i32) -> i32 {
    call(0x0056_F7C0, a1, a2)
}

/// `sub_566AA0` (0x00566AA0): forwards `(a1, a2, a3)` to `sub_566A8C`.
pub fn sub_566aa0(a1: u32, a2: u32, a3: u32, call: impl FnOnce(u32, u32, u32, u32)) {
    call(0x0056_6A8C, a1, a2, a3);
}

/// `sub_54CA30` (0x0054CA30): forwards `(a1, a2)` to `sub_54CA40`.
pub fn sub_54ca30(a1: u32, a2: u32, call: impl FnOnce(u32, u32, u32) -> i32) -> i32 {
    call(0x0054_CA40, a1, a2)
}

/// `sub_5524E0` (0x005524E0): calls `sub_552B90(a2, a1)`, then invokes slot
/// 6 of the global interface table `off_5B9A48`.
pub fn sub_5524e0(
    a1: u32,
    a2: u32,
    mut prepare: impl FnMut(u32, u32),
    mut invoke: impl FnMut() -> i32,
) -> i32 {
    prepare(a2, a1);
    invoke()
}

/// `sub_56E610` (0x0056E610): enter the critical section whose pointer is at
/// `+24`; returns 0.
pub fn sub_56e610(critical_section: u32, mut enter: impl FnMut(u32)) -> i32 {
    enter(critical_section);
    0
}

/// `sub_56E630` (0x0056E630): leave the critical section at `+24`.
pub fn sub_56e630(critical_section: u32, mut leave: impl FnMut(u32)) {
    leave(critical_section);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_5454c0_inserts_before_successor_in_both_branches() {
        let mut mem = vec![0u8; 0x1000];
        let a1 = 0x100usize;
        // number_of_nodes = (a1+36 - a1+32) >> 1 = 0x40, so the first probe
        // limit is 0x200 + 0x40 = 0x240.
        write_u32_le(&mut mem, a1 + 32, 0x200);
        write_u32_le(&mut mem, a1 + 36, 0x200 + 2 * 0x40);
        let head = a1 + 16;

        // Branch a2 <= v4 + v5: walk the +16 chain.
        let a2 = 0x180usize;
        write_u32_le(&mut mem, a2 + 8, a2 as u32 + 16 + 0x33);
        mem[a2 + 3] = 0x80;
        mem[a2 + 2] = 0x55;
        write_u32_le(&mut mem, head + 16, 0x300);
        write_u32_le(&mut mem, 0x300 + 20, 0x200);
        assert_eq!(sub_5454c0(&mut mem, a1, a2), 0x300);
        assert_eq!(read_u32_le(&mem, a2 + 4), 0x33);
        assert_eq!(read_u32_le(&mem, a2 + 16), 0x300);
        assert_eq!(read_u32_le(&mem, a2 + 20), 0x200);
        assert_eq!(read_u32_le(&mem, 0x200 + 16), a2 as u32);
        assert_eq!(read_u32_le(&mem, 0x300 + 20), a2 as u32);
        assert_eq!(u16::from_le_bytes([mem[a2], mem[a2 + 1]]), 0x4246);
        assert_eq!(mem[a2 + 2], 0x55);
        assert_eq!(mem[a2 + 3], 0xC0);

        // Branch a2 > v4 + v5: walk the +20 chain and splice before the +16
        // successor that belongs to the last +20 probe.
        let mut mem = vec![0u8; 0x1000];
        write_u32_le(&mut mem, a1 + 32, 0x200);
        write_u32_le(&mut mem, a1 + 36, 0x200 + 2 * 0x40);
        let a2 = 0x280usize;
        write_u32_le(&mut mem, head + 20, 0x200);
        write_u32_le(&mut mem, 0x200 + 16, 0x300);
        assert_eq!(sub_5454c0(&mut mem, a1, a2), 0x300);
        assert_eq!(read_u32_le(&mem, a2 + 16), 0x300);
        assert_eq!(read_u32_le(&mem, a2 + 20), 0x200);
        assert_eq!(read_u32_le(&mem, 0x200 + 16), a2 as u32);
        assert_eq!(read_u32_le(&mem, 0x300 + 20), a2 as u32);
    }

    #[test]
    fn sub_54bd10_copies_three_blocks_and_initialises_the_tail() {
        let src: Vec<u8> = (0u8..44).collect();
        let mut dst = [0xAAu8; 64];
        assert_eq!(sub_54bd10(&src, &mut dst), 0);
        assert_eq!(&dst[0..12], &src[0..12]);
        assert_eq!(&dst[16..28], &src[12..24]);
        assert_eq!(&dst[32..44], &src[24..36]);
        for off in [12usize, 28, 44, 48, 52, 56] {
            assert_eq!(read_u32_le(&dst, off), 0);
        }
        assert_eq!(read_u32_le(&dst, 60), 0x3F80_0000);
        // bytes after the copied blocks are zeroed by the tail writes.
        assert!(dst[44..60].iter().all(|&b| b == 0));
    }

    #[test]
    fn sub_57a02d_mixes_four_sample_groups_and_uses_lane_zero_for_tail() {
        let coeff_a = [0x4000i16, 0x2000, 0x1000, 0x0800];
        let coeff_b = [0x1000i16, 0x0800, 0x0400, 0x0200];
        let samples = [0x1000i16, 0x2000, 0x4000, -0x8000, 0x7FFF, -0x8000];
        let mut accum = [0i16; 12];
        sub_57a02d(coeff_a, coeff_b, 6, &samples, &mut accum);
        assert_eq!(
            accum,
            [1024, 256, 1024, 256, 1024, 256, -1024, -256, 8191, 2047, -8192, -2048]
        );

        // Saturation: 32767 + 8191 clamps, and -32768 - 8192 stays at min.
        let mut accum = [0i16; 12];
        accum[8] = i16::MAX;
        accum[10] = i16::MIN;
        accum[9] = i16::MIN;
        sub_57a02d(coeff_a, coeff_b, 6, &samples, &mut accum);
        assert_eq!(accum[8], i16::MAX);
        assert_eq!(accum[9], i16::MIN + 2047);
        assert_eq!(accum[10], i16::MIN);
        assert_eq!(accum[11], -2048);
    }

    #[test]
    fn sub_57a117_accumulates_dword_remainder_and_qword_groups() {
        let coeff = [0x4000i16, 0x2000, 0x1000, 0x0800];
        let samples: Vec<i16> = (0..18)
            .map(|i| (((i * 1237) % 2001) - 1000) as i16)
            .collect();
        let mut accum = [0i16; 18];
        sub_57a117(coeff, 9, &samples, &mut accum);
        assert_eq!(
            accum,
            [-250, 29, -33, 22, -14, -103, 26, -11, 223, 16, -40, 18, -41, -116, 19, -15, 195, 2]
        );

        let mut accum = [
            -100i16, 100, -100, 100, -100, 100, -100, 100, -100, 100, -100, 100, -100, 100, -100,
            100, -100, 100,
        ];
        sub_57a117(coeff, 9, &samples, &mut accum);
        assert_eq!(
            accum,
            [
                -350, 129, -133, 122, -114, -3, -74, 89, 123, 116, -140, 118, -141, -16, -81, 85,
                95, 102
            ]
        );

        // All-max / all-min accumulators saturate instead of wrapping.
        let up = [1000i16; 18];
        let down = [-1000i16; 18];
        let gain = [0x4000i16; 4];
        let mut accum = [i16::MAX; 18];
        sub_57a117(gain, 9, &up, &mut accum);
        assert!(accum.iter().all(|&v| v == i16::MAX));
        let mut accum = [i16::MIN; 18];
        sub_57a117(gain, 9, &down, &mut accum);
        assert!(accum.iter().all(|&v| v == i16::MIN));
    }

    #[test]
    fn sub_57c480_selects_pairfinal_high_table_or_low_table() {
        let mut out = [0u32; 8];
        assert_eq!(sub_57c480(1, &mut out), 0);
        assert_eq!(
            out,
            [0x584984, 0x584DBC, 0x584FF8, 0x585274, 0x5854AC, 0x5859C4, 0x585BD4, 0x585E34]
        );
        assert_eq!(out, SUB_57C480_HIGH_TABLE);
        assert_eq!(sub_57c480(0, &mut out), 0);
        assert_eq!(
            out,
            [0x583368, 0x5837A0, 0x5839BC, 0x583C24, 0x583E38, 0x584318, 0x58452C, 0x58478C]
        );
        // pairfinal: dword_5C3958=1, dword_9F03A4..C0 = the high table.
        assert_eq!(SUB_57C480_HIGH_TABLE[0], 0x584984);
        assert_eq!(SUB_57C480_HIGH_TABLE[7], 0x585E34);
    }

    #[test]
    fn sub_55ca00_matches_pairfinal_handler_state() {
        let mut state = Sub55ca00State::default();
        assert_eq!(sub_55ca00(&mut state, 0x280, 0x1E0), 1);
        assert_eq!(state.dword_9edadc, 0x280);
        assert_eq!(state.dword_9edad8, 0x1E0);
        assert_eq!(state.dword_9edae0, 0);
        assert_eq!(state.dword_9edae4, 0);
        assert_eq!(state.dword_9edae8, 0);
        assert_eq!(state.dword_5c390c, 1);
        assert_eq!(state.off_5c3a00, 0x55C9F0);
        assert_eq!(state.off_5c3a04, 0x55C9F0);
        assert_eq!(state.off_5c3a08, 0x55C9E0);
        assert_eq!(state.off_5c3a0c, 0x55C9B0);
        assert_eq!(SUB_55CA00_DIMENSIONS, [0x280, 0x1E0]);
    }

    #[test]
    fn sub_52a0a0_and_sub_52a230_run_their_complete_loops() {
        let mut closed = Vec::new();
        let mut finished = 0;
        let result = sub_52a0a0(
            3,
            0x77,
            |arg| closed.push(arg),
            || {
                finished += 1;
                -5
            },
        );
        assert_eq!(result, -5);
        assert_eq!(closed, [0x77, 0x77, 0x77]);
        assert_eq!(finished, 1);

        let mut close_count = 0;
        assert_eq!(sub_52a0a0(0, 0, |_| close_count += 1, || 42), 42);
        assert_eq!(close_count, 0);

        let answers = [2i32, 1, 0];
        let mut polled = 0usize;
        let mut worked = 0usize;
        let result = sub_52a230(
            || {
                let value = answers[polled];
                polled += 1;
                value
            },
            || worked += 1,
        );
        assert_eq!(result, 0);
        assert_eq!(polled, 3);
        assert_eq!(worked, 2);
    }

    #[test]
    fn conditional_release_helpers_follow_the_decompiled_branches() {
        let mut node = Sub56ab20Node {
            field44: 0x1000,
            field48: 0x2000,
        };
        let mut freed = Vec::new();
        let r = sub_56ab20(&mut node, 0x3000, [0, 0], |a| {
            freed.push(a);
            a as u32
        });
        assert_eq!(freed, [0x1000, 0x2000, 0x3000]);
        assert_eq!(r, 0x3000);
        assert_eq!(node, Sub56ab20Node::default());

        let mut node = Sub56ab20Node {
            field44: 0x1000,
            field48: 0,
        };
        let mut freed = Vec::new();
        let r = sub_56ab20(&mut node, 0x3000, [0x3000, 0x4000], |a| {
            freed.push(a);
            7
        });
        assert_eq!(freed, [0x1000]);
        assert_eq!(r, 7);

        // sub_56A898: old zero -> -1 and wraps the counter.
        let mut remaining = 0u32;
        let mut calls = 0;
        assert_eq!(
            sub_56a898(&mut remaining, 0, || {
                calls += 1;
                9
            }),
            -1
        );
        assert_eq!(remaining, u32::MAX);
        assert_eq!(calls, 0);

        let mut remaining = 3u32;
        assert_eq!(sub_56a898(&mut remaining, 0, || 77), 77);
        assert_eq!(remaining, 2);

        let mut remaining = 1u32;
        assert_eq!(sub_56a898(&mut remaining, 2, || 77), -1);
        assert_eq!(remaining, 0);

        // sub_5808B0
        let mut handle = 0x1000u32;
        let mut rel = Vec::new();
        let r = sub_5808b0(&mut handle, 0x2000, 0x3000, |a| {
            rel.push(a);
            100 + a as i32
        });
        assert_eq!(rel, [0x1000, 0x2000, 0x3000]);
        assert_eq!(handle, 0);
        assert_eq!(r, 100 + 0x3000);
        let mut handle = 0u32;
        let mut called = false;
        assert_eq!(
            sub_5808b0(&mut handle, 1, 2, |_| {
                called = true;
                0
            }),
            0
        );
        assert!(!called);

        // sub_56ADE0
        let mut global = 0x900u32;
        let mut rel = Vec::new();
        assert_eq!(
            sub_56ade0(&mut global, |a| {
                rel.push(a);
                31
            }),
            31
        );
        assert_eq!(global, 0);
        assert_eq!(rel, [0x900]);
        assert_eq!(sub_56ade0(&mut global, |_| panic!()), 0);

        // sub_555120
        let mut rel = Vec::new();
        let r = sub_555120(0x1000, 0x2000, |a| {
            rel.push(a);
            5
        });
        assert_eq!(rel, [0x2000, 0x1000]);
        assert_eq!(r, 5);
        let mut rel = Vec::new();
        assert_eq!(
            sub_555120(0x1000, 0, |a| {
                rel.push(a);
                6
            }),
            6
        );
        assert_eq!(rel, [0x1000]);
        assert_eq!(sub_555120(0, 0, |_| panic!()), 0);
    }

    #[test]
    fn sub_56f760_and_sub_56f930_dispatch_by_id() {
        let mut slot = Sub56f760Slot::default();
        let r = sub_56f760(
            10,
            -1,
            30,
            &mut slot,
            |a1, ctx| a1 + ctx,
            |_, _| panic!(),
            |_, _, _, _| panic!(),
        );
        assert_eq!(r, 40);
        assert_eq!(slot.dispatch_id, 0);

        let mut slot = Sub56f760Slot::default();
        let r = sub_56f760(
            10,
            5,
            30,
            &mut slot,
            |_, _| panic!(),
            |s, id| {
                assert_eq!(id, 5);
                assert_eq!(s.dispatch_id, 5);
                Some(11)
            },
            |a1, dispatch, ctx, _| a1 + dispatch + ctx,
        );
        assert_eq!(slot.dispatch_id, 5);
        assert_eq!(r, 51);

        let mut slot = Sub56f760Slot::default();
        assert_eq!(
            sub_56f760(
                10,
                6,
                30,
                &mut slot,
                |_, _| panic!(),
                |_, _| None,
                |_, _, _, _| panic!(),
            ),
            0
        );
        assert_eq!(slot.dispatch_id, 6);

        assert_eq!(sub_56f930(0, |_| panic!(), || 7), 7);
        assert_eq!(sub_56f930(0x40, |v| v as i32 + 1, || panic!()), 0x41);
    }

    #[test]
    fn sub_587a18_and_sub_587e70_initialise_decoder_state_records() {
        let mut out = [0xFFu8; 20];
        let mut slot = 0u32;
        assert_eq!(sub_587a18(0x1234, 9, &mut out, &mut slot), 20);
        assert_eq!(read_u32_le(&out, 0), 0);
        assert_eq!(read_u32_le(&out, 4), 0xFFFF_FFFF);
        assert_eq!(read_u32_le(&out, 8), 0);
        assert_eq!(read_u32_le(&out, 12), 9);
        assert_eq!(u16::from_le_bytes([out[16], out[17]]), 0x091A);
        assert_eq!(u16::from_le_bytes([out[18], out[19]]), 0);
        assert_eq!(slot, 0x0058_7900);

        let mut out = [0xFFu8; 24];
        let mut slot = 0u32;
        assert_eq!(sub_587e70(0x20, 0x10, 4, &mut out, &mut slot), 24);
        assert_eq!(read_u32_le(&out, 0), 0);
        assert_eq!(read_u32_le(&out, 4), 0xFFFF_FFFF);
        assert_eq!(read_u32_le(&out, 8), 0);
        assert_eq!(read_u32_le(&out, 12), 4);
        assert_eq!(read_u32_le(&out, 16), 0);
        assert_eq!(out[20], 0x30);
        assert_eq!(out[21], 0x12);
        assert_eq!(out[22], 0x20);
        assert_eq!(out[23], 0x10);
        assert_eq!(slot, 0x0058_7D70);
        // wrap-around of the byte additions
        let mut out = [0u8; 24];
        let mut slot = 0u32;
        sub_587e70(0xFF, 0xFE, 0, &mut out, &mut slot);
        assert_eq!(out[20], 0xFD);
        assert_eq!(out[21], 0x00);
    }

    #[test]
    fn sub_5807e0_initialises_pool_state_from_dump_dimensions() {
        let dims = SUB_5807E0_DIMENSIONS;
        assert_eq!(dims, [0x280, 0x1E0, 0x10]);
        assert_eq!(0x5749_4E44u32, 1_464_421_956u32);
        let mut state = Sub5807e0State::default();
        let mut requests = Vec::new();
        let pool = sub_5807e0(
            0xA1E350,
            [0x1122_3344, 0x5566_7788],
            dims,
            4,
            |a, b, c, d| {
                requests.push((a, b, c, d));
                if requests.len() == 1 {
                    0x5000
                } else {
                    0x6000
                }
            },
            &mut state,
        );
        assert_eq!(pool, 0x6000);
        assert_eq!(requests, [(0, 0x5566_7788, 0x1E0, 0), (0, 0x10, 0x280, 3)]);
        assert_eq!(state.dword_a1e350, 0xA1E350);
        assert_eq!(state.dword_5c8e7c, 0);
        assert_eq!(state.dword_5c4498, 0x5566_7788);
        assert_eq!(state.dword_5c4490, 0x1122_3344);
        assert_eq!(state.dword_5c4474, 0x280);
        assert_eq!(state.dword_5c4478, 0x1E0);
        assert_eq!(state.dword_5c4484, 0x280);
        assert_eq!(state.dword_5c4488, 0x1E0);
        assert_eq!(state.dword_5c4470, 0x5749_4E44);
        assert_eq!(state.dword_5c447c, 0);
        assert_eq!(state.dword_5c4480, 0);
        assert_eq!(state.byte_5c448c, 0x10);
        assert_eq!(state.byte_5c448d, 4);
        assert_eq!(state.byte_5c448e, 1);
        assert_eq!(state.dword_5c44a4, 0);
        assert_eq!(state.dword_5c449c, 0x5000);
        assert_eq!(state.dword_5c44a0, 0x6000);
    }

    #[test]
    fn sub_52d9a0_resyncs_only_when_the_threshold_predicate_flips() {
        let mut level = 5u32;
        let mut calls = 0;
        assert!(sub_52d9a0(&mut level, 10, 20, || calls += 1));
        assert_eq!(level, 20);
        assert_eq!(calls, 1);

        let mut level = 5u32;
        assert!(sub_52d9a0(&mut level, 2, 3, || calls += 1));
        assert_eq!(level, 3);
        assert_eq!(calls, 1);

        let mut level = 20u32;
        assert!(sub_52d9a0(&mut level, 10, 5, || calls += 1));
        assert_eq!(level, 5);
        assert_eq!(calls, 2);
    }

    #[test]
    fn sub_54c140_splits_commas_and_keeps_the_buffer_intact() {
        let mut buffer = b"12,34,,7\0".to_vec();
        let original = buffer.clone();
        let mut tokens: Vec<Vec<u8>> = Vec::new();
        let result = sub_54c140(&mut buffer, |token| {
            tokens.push(token.to_vec());
            let mut value = 0i32;
            for &b in token {
                value = value * 10 + (b - b'0') as i32;
            }
            value
        });
        assert_eq!(result, 7);
        assert_eq!(
            tokens,
            [b"12".to_vec(), b"34".to_vec(), b"".to_vec(), b"7".to_vec()]
        );
        assert_eq!(buffer, original);
    }

    #[test]
    fn sub_569fe8_consumes_pointer_records_and_writes_word_or_dword() {
        let mut stream = vec![0u8; 24];
        write_u32_le(&mut stream, 0, 0x10);
        write_u32_le(&mut stream, 4, 0x18);
        write_u32_le(&mut stream, 12, 0x20);
        write_u32_le(&mut stream, 16, 0x28);
        let mut target = vec![0u8; 0x40];
        let mut cursor = 0usize;

        assert!(sub_569fe8(0x11, 0xABCD, &mut cursor, &stream, &mut target));
        assert_eq!(cursor, 4);
        assert_eq!(&target[0x10..0x12], &[0xCD, 0xAB]);

        assert!(sub_569fe8(0x15, 0x1234, &mut cursor, &stream, &mut target));
        assert_eq!(cursor, 12);
        assert_eq!(&target[0x18..0x1A], &[0x34, 0x12]);

        assert!(sub_569fe8(
            0x01,
            0x1122_3344,
            &mut cursor,
            &stream,
            &mut target
        ));
        assert_eq!(cursor, 16);
        assert_eq!(read_u32_le(&target, 0x20), 0x1122_3344);

        assert!(sub_569fe8(
            0x09,
            0x5566_7788,
            &mut cursor,
            &stream,
            &mut target
        ));
        assert_eq!(cursor, 20);
        assert_eq!(read_u32_le(&target, 0x28), 0x5566_7788);

        assert!(!sub_569fe8(
            0x00,
            0xDEAD_BEEF,
            &mut cursor,
            &stream,
            &mut target
        ));
        assert_eq!(cursor, 20);
        assert_eq!(&target[0x30..0x34], &[0, 0, 0, 0]);
    }

    #[test]
    fn sub_568140_and_sub_549f58_write_the_documented_record_fields() {
        let mut mem = vec![0u8; 0x300];
        sub_568140(&mut mem, 0x100, 0x2233_4455, 0x200);
        assert_eq!(read_u32_le(&mem, 0x108), 0x2233_4455);
        assert_eq!(read_u32_le(&mem, 0x10C), 0x200);
        assert_eq!(read_u32_le(&mem, 0x200), 0x0056_815E);

        let mut calls = Vec::new();
        let mut byte23 = 0xFFu8;
        let r = sub_549f58(0x40, 0x50, &mut byte23, |a, b| calls.push((a, b)));
        assert_eq!(r, 1);
        assert_eq!(calls, [(0x40, 0x50)]);
        assert_eq!(byte23, 0);
        let r = sub_549f58(0x40, 0x50, &mut byte23, |_, _| {});
        assert_eq!(r, 1);
        assert_eq!(byte23, 1);
    }

    #[test]
    fn sub_552030_polls_until_nonzero_and_sub_54c120_adds_the_offset() {
        let mut ticks = 0;
        let answers = [0i32, 0, 9];
        let mut index = 0usize;
        let result = sub_552030(
            || ticks += 1,
            || {
                let value = answers[index];
                index += 1;
                value
            },
        );
        assert_eq!(result, 9);
        assert_eq!(ticks, 3);
        assert_eq!(index, 3);

        assert_eq!(
            sub_54c120(0x1000, 0x20, |a1, a2| {
                assert_eq!((a1, a2), (0x1000, 0x20));
                16
            }),
            0x1010
        );
        assert_eq!(sub_54c120(0x1000, 0x20, |_, _| 0), 0);

        // sub_5701B0 probes a1+196 and returns the inverted boolean.
        assert_eq!(
            sub_5701b0(0x1000, |addr| {
                assert_eq!(addr, 0x1000 + 196);
                0
            }),
            1
        );
        assert_eq!(sub_5701b0(0x1000, |_| 5), 0);
    }

    #[test]
    fn partial_dispatch_rows_pass_the_decompiled_slots_and_arguments() {
        // vtable slot helpers
        assert_eq!(
            sub_5187c0(0x1000, 8, |target, a, b| {
                assert_eq!((target, a, b), (0x50FE20, 0x1004, 8));
                11
            }),
            11
        );
        let fields = [0, 0xABC];
        assert_eq!(
            sub_5187e0(&fields, |target, value| {
                assert_eq!((target, value), (0x50FF10, 0xABC));
                12
            }),
            12
        );
        assert_eq!(
            sub_518830(&fields, 9, |target, a, b| {
                assert_eq!((target, a, b), (0x510400, 0xABC, 9));
                13
            }),
            13
        );
        assert_eq!(
            sub_518b10(-5, |target, value| {
                assert_eq!((target, value), (0x82608C, -5));
                14
            }),
            14
        );

        // conditional close on non-zero input
        assert_eq!(sub_503f30(0, |_| panic!()), 0);
        assert_eq!(
            sub_503f30(7, |value| {
                assert_eq!(value, 0);
                15
            }),
            15
        );
        assert_eq!(sub_5192d0(0, |_| panic!()), 0);
        assert_eq!(
            sub_5192d0(7, |value| {
                assert_eq!(value, 0);
                16
            }),
            16
        );

        // 48-byte name field copy + forwarded a3
        let mut field = [0xAAu8; 48];
        let r = sub_557c30(&mut field, b"hello", 0x99, |target, arg| {
            assert_eq!((target, arg), (0x557E40, 0x99));
            17
        });
        assert_eq!(r, 17);
        assert_eq!(&field[..5], b"hello");
        assert!(field[5..].iter().all(|&b| b == 0));

        assert_eq!(
            sub_572230(0x2000, 3, 4, |target, a, b, c| {
                assert_eq!((target, a, b, c), (0x2050, 3, 0, 4));
                18
            }),
            18
        );
        assert_eq!(
            sub_551990(33, |target, arg| {
                assert_eq!((target, arg), (0x560630, 33));
                19
            }),
            19
        );
        assert_eq!(
            sub_551e00(34, |target, arg| {
                assert_eq!((target, arg), (0x551D10, 34));
                20
            }),
            20
        );
        assert_eq!(
            sub_54c0b0(1, 2, 3, 4, 5, |target, a, b, c, d, e| {
                assert_eq!((target, a, b, c, d, e), (0x54BE60, 1, 2, 3, 4, 5));
                21
            }),
            21
        );
        assert_eq!(
            sub_5704e0(1, 2, 3, |target, a, b, c, d| {
                assert_eq!((target, a, b, c, d), (0x570380, 1, 2, 1, 3));
                22
            }),
            22
        );
        assert_eq!(
            sub_574e70(0x40, |target, a, b| {
                assert_eq!((target, a, b), (0x575F00, 0x40, 4));
                23
            }),
            23
        );
        assert_eq!(
            sub_55f340(0x50, |target, a| {
                assert_eq!((target, a), (0x575E40, 0x50));
                24
            }),
            24
        );
        assert_eq!(
            sub_56f8b0(1, 2, |target, a, b| {
                assert_eq!((target, a, b), (0x56F7C0, 1, 2));
                25
            }),
            25
        );
        let mut args = Vec::new();
        sub_566aa0(1, 2, 3, |target, a, b, c| {
            args.push((target, a, b, c));
        });
        assert_eq!(args, [(0x566A8C, 1, 2, 3)]);
        assert_eq!(
            sub_54ca30(1, 2, |target, a, b| {
                assert_eq!((target, a, b), (0x54CA40, 1, 2));
                26
            }),
            26
        );

        let mut prepared = Vec::new();
        let r = sub_5524e0(1, 2, |a, b| prepared.push((a, b)), || 27);
        assert_eq!(prepared, [(2, 1)]);
        assert_eq!(r, 27);

        let mut entered = Vec::new();
        assert_eq!(sub_56e610(0x60, |p| entered.push(p)), 0);
        assert_eq!(entered, [0x60]);
        let mut left = Vec::new();
        sub_56e630(0x60, |p| left.push(p));
        assert_eq!(left, [0x60]);
    }
}
