//! Round 71: complete control-flow models for three text/bitstream partials.
//!
//! * `sub_5619B4` (0x005619B4) — one conversion of the in-house printf
//!   formatter, including its 32/64-bit argument fetch, sign handling, alt
//!   prefixes, pointer/string/wchar branches, float helper `sub_561808` and
//!   the width recomputation in `sub_56190C`.
//! * `sub_56C3A0` (0x0056C3A0) — format conversion chain: `0x80` packed copy
//!   and unshp, `sub_5553A0` descriptor lookup, `sub_56BE80`/`sub_57CC40`
//!   tables, palette conversion callbacks, row callback loop, header/magic
//!   write, alloc/free and the last-destination return value.
//! * `sub_57CE90` (0x0057CE90) — complete 5 KB bitstream decoder: header,
//!   canonical length/symbol tables, symbol-set assignment, fast/slow
//!   literal decode, run length copies, escape control bytes and the
//!   13051/13563 prefix-sum post passes.

#![allow(clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// 0x005619B4 — in-house printf conversion
// ---------------------------------------------------------------------------

/// State block addressed by the retail formatter (`a3`/`ecx`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub5619b4State {
    /// `+0x04`: field width.
    pub width: i32,
    /// `+0x08`: precision (`-1` means absent).
    pub precision: i32,
    /// `+0x15`: conversion character.
    pub conversion: u8,
    /// `+0x16`: padding character (`'0'` enables `sub_56190C`).
    pub pad_char: u8,
    /// `+0x1E`: flags (`0x80` far ptr, `0x40` near ptr, `0x20` wide/long,
    /// `0x10` short/float, `0x08` left adjust, `0x04` plus, `0x02` space,
    /// `0x01` alternate form).
    pub flags: u8,
    /// `+0x1F`: bit 0 selects the two-word (64-bit) integer argument.
    pub flag64: u8,
    /// `+0x20`: current output position.
    pub out_pos: i32,
    /// `+0x24`: padding count.
    pub pad: i32,
    /// `+0x28`: converted number/string length.
    pub number_len: i32,
    /// `+0x2C`, `+0x30`, `+0x34`: extra length slots consumed by
    /// `sub_56190C`.
    pub extra44: i32,
    pub extra48: i32,
    pub extra52: i32,
}

impl Sub5619b4State {
    pub fn new(width: i32, precision: i32, conversion: u8, flags: u8, flag64: u8) -> Self {
        Self {
            width,
            precision,
            conversion,
            pad_char: b' ',
            flags,
            flag64,
            out_pos: 0,
            pad: 0,
            number_len: 0,
            extra44: 0,
            extra48: 0,
            extra52: 0,
        }
    }
}

/// Sequential 32-bit word reader standing in for `int **a2`.
#[derive(Clone, Debug)]
pub struct Sub5619b4Args<'a> {
    pub words: &'a [u32],
    pub cursor: usize,
}

impl<'a> Sub5619b4Args<'a> {
    pub fn new(words: &'a [u32]) -> Self {
        Self { words, cursor: 0 }
    }

    fn fetch(&mut self) -> u32 {
        let value = self.words.get(self.cursor).copied().unwrap_or(0);
        self.cursor += 1;
        value
    }
}

fn rd_u8(mem: &[u8], addr: u32) -> u8 {
    mem.get(addr as usize).copied().unwrap_or(0)
}

fn wr_u8(mem: &mut [u8], addr: u32, value: u8) {
    if let Some(slot) = mem.get_mut(addr as usize) {
        *slot = value;
    }
}

fn rd_u16(mem: &[u8], addr: u32) -> u16 {
    let lo = rd_u8(mem, addr) as u16;
    let hi = rd_u8(mem, addr.wrapping_add(1)) as u16;
    lo | (hi << 8)
}

/// Two's-complement negation of a 64-bit magnitude held in two dwords.
pub fn sub_5619b4_negate_pair(lo: u32, hi: u32) -> (u32, u32) {
    let new_lo = lo.wrapping_neg();
    let new_hi = if lo != 0 { !hi } else { hi.wrapping_neg() };
    (new_lo, new_hi)
}

/// `sub_561714`: `strlen` with a caller limit.
pub fn sub_5619b4_strlen(memory: &[u8], ptr: u32, limit: i32) -> i32 {
    let mut result = 0i32;
    loop {
        let ch = rd_u8(memory, ptr.wrapping_add(result as u32));
        if ch == 0 || result == limit {
            break;
        }
        result += 1;
    }
    result
}

/// `sub_561738`: measure a UTF-16 string in bytes using `wctomb`.
pub fn sub_5619b4_wide_strlen(
    memory: &[u8],
    ptr: u32,
    limit: i32,
    wctomb: &mut dyn FnMut(u16) -> Option<Vec<u8>>,
) -> i32 {
    let mut total = 0i32;
    if limit == -1 {
        let mut p = ptr;
        loop {
            let w = rd_u16(memory, p);
            if w == 0 {
                break;
            }
            p = p.wrapping_add(2);
            if let Some(bytes) = wctomb(w) {
                total += bytes.len() as i32;
            }
        }
        return total;
    }
    let mut p = ptr;
    loop {
        let w = rd_u16(memory, p);
        if w == 0 || total > limit {
            break;
        }
        p = p.wrapping_add(2);
        if let Some(bytes) = wctomb(w) {
            total += bytes.len() as i32;
        }
    }
    if total <= limit {
        total
    } else {
        limit
    }
}

/// `sub_5617A4`: lowercase hex padded to exactly `digits` columns.
pub fn sub_5619b4_hex_padded(memory: &mut [u8], dest: u32, digits: i32, value: u32) {
    let mut text = format!("{:x}", value).into_bytes();
    let width = digits.max(0) as usize;
    if text.len() > width {
        let start = text.len() - width;
        text = text[start..].to_vec();
    }
    let pad = width.saturating_sub(text.len());
    for i in 0..width {
        let byte = if i < pad { b'0' } else { text[i - pad] };
        wr_u8(memory, dest.wrapping_add(i as u32), byte);
    }
    wr_u8(memory, dest.wrapping_add(width as u32), 0);
}

/// `sub_561FBC`: `toupper` over the NUL-terminated byte string.
pub fn sub_5619b4_upper(memory: &mut [u8], addr: u32) {
    let mut p = addr;
    loop {
        let b = rd_u8(memory, p);
        if b == 0 {
            break;
        }
        if b.is_ascii_lowercase() {
            wr_u8(memory, p, b.to_ascii_uppercase());
        }
        p = p.wrapping_add(1);
    }
}

/// `sub_56190C`: recompute zero padding when flags bit 3 is clear and the
/// pad character is `'0'`.
pub fn sub_5619b4_recalc_pad(state: &mut Sub5619b4State) {
    if state.flags & 0x08 == 0 && state.pad_char == b'0' {
        let spare = state
            .width
            .wrapping_sub(state.out_pos)
            .wrapping_sub(state.pad)
            .wrapping_sub(state.number_len)
            .wrapping_sub(state.extra44)
            .wrapping_sub(state.extra48)
            .wrapping_sub(state.extra52);
        if spare > 0 {
            state.pad = state.pad.wrapping_add(spare);
        }
    }
}

fn vec_get(s: &[u8], i: usize) -> u8 {
    s.get(i).copied().unwrap_or(0)
}

fn vec_set(s: &mut Vec<u8>, i: usize, b: u8) {
    if i >= s.len() {
        s.resize(i + 1, 0);
    }
    s[i] = b;
}

/// `sub_561808`: fixed-point decimal formatter (16.16 input in `bits`).
/// Integer part = high word, fraction digits come from repeated *10 on the
/// low word, precision `-1` defaults to 4.  Rounding tests bit 15 of the
/// remaining fractional word and carries through the decimal point.
pub fn sub_561808_fixed(memory: &mut [u8], dest: u32, bits: u32, state: &mut Sub5619b4State) {
    let value = bits as i32;
    let neg = value < 0;
    let magnitude = if neg { value.wrapping_neg() } else { value } as u32;
    let mut s: Vec<u8> = Vec::new();
    if neg {
        s.push(b'-');
    }
    let integer_start = s.len();
    let integer = ((magnitude >> 16) & 0xFFFF) as u32;
    s.extend_from_slice(integer.to_string().as_bytes());
    if state.precision == -1 {
        state.precision = 4;
    }
    let mut frac = (magnitude & 0xFFFF) as u32;
    let digits = state.precision;
    if digits != 0 {
        s.push(b'.');
        if digits > 0 {
            for _ in 0..digits {
                let product = frac.wrapping_mul(10);
                let digit = ((product >> 16) & 0xFF) as u8;
                s.push(b'0' + digit);
                frac = product & 0xFFFF;
            }
        }
    }
    if frac & 0x8000 != 0 {
        let mut ecx = s.len();
        let ebx = integer_start;
        loop {
            if ecx == ebx {
                ecx = ebx + 1;
                vec_set(&mut s, ebx, b'1');
                while vec_get(&s, ecx) == b'0' {
                    ecx += 1;
                }
                if vec_get(&s, ecx) == b'.' {
                    vec_set(&mut s, ecx, b'0');
                    ecx += 1;
                    vec_set(&mut s, ecx, b'.');
                    let dl = vec_get(&s, ecx + 1);
                    ecx += 1;
                    if dl == b'0' {
                        loop {
                            let dh = vec_get(&s, ecx + 1);
                            ecx += 1;
                            if dh != b'0' {
                                break;
                            }
                        }
                    }
                }
                vec_set(&mut s, ecx, b'0');
                ecx += 1;
                s.truncate(ecx);
                break;
            }
            ecx -= 1;
            let d = vec_get(&s, ecx);
            let mut idx = ecx;
            if d == b'.' {
                idx -= 1;
            }
            ecx = idx;
            let digit = vec_get(&s, idx);
            if digit != b'9' {
                vec_set(&mut s, idx, digit + 1);
                break;
            }
            vec_set(&mut s, idx, b'0');
        }
    }
    if let Some(nul) = s.iter().position(|&b| b == 0) {
        s.truncate(nul);
    }
    for (i, byte) in s.iter().enumerate() {
        wr_u8(memory, dest.wrapping_add(i as u32), *byte);
    }
    wr_u8(memory, dest.wrapping_add(s.len() as u32), 0);
}

fn push_digit(digits: &mut Vec<u8>, value: u64, base: u32) {
    let alphabet = b"0123456789abcdef";
    let mut buf = Vec::new();
    let mut v = value;
    if v == 0 {
        buf.push(b'0');
    }
    while v != 0 {
        let d = (v % base as u64) as usize;
        buf.push(alphabet[d]);
        v /= base as u64;
    }
    buf.reverse();
    digits.extend_from_slice(&buf);
}

/// Complete model of `sub_5619B4`, returning the retail EAX value.
pub fn sub_5619b4_upgrade(
    memory: &mut [u8],
    buffer: u32,
    state: &mut Sub5619b4State,
    args: &mut Sub5619b4Args<'_>,
    wctomb: &mut dyn FnMut(u16) -> Option<Vec<u8>>,
    locale_mbcs: bool,
    mbcs_lead: &mut dyn FnMut(u8) -> bool,
    unsupported_float: &mut dyn FnMut(),
) -> u32 {
    state.out_pos = 0;
    state.pad = 0;
    state.number_len = 0;
    state.extra44 = 0;
    state.extra48 = 0;
    state.extra52 = 0;

    let conv = state.conversion;
    let is_signed = matches!(conv, b'd' | b'i');
    let is_unsigned = matches!(conv, b'u' | b'o' | b'x' | b'X');
    let mut lo = 0u32;
    let mut hi = 0u32;
    let mut v18 = 0u32;

    if is_signed || is_unsigned {
        if state.flag64 & 1 != 0 {
            lo = args.fetch();
            hi = args.fetch();
        } else if state.flags & 0x20 != 0 {
            v18 = args.fetch();
        } else {
            v18 = args.fetch();
            if state.flags & 0x10 != 0 {
                if is_signed {
                    v18 = (v18 as u16 as i16 as i32) as u32;
                } else {
                    v18 &= 0xFFFF;
                }
            }
        }
        if is_signed {
            let negative = if state.flag64 & 1 != 0 {
                hi & 0x8000_0000 != 0
            } else {
                (v18 as i32) < 0
            };
            if negative {
                wr_u8(memory, buffer.wrapping_add(state.out_pos as u32), b'-');
                state.out_pos += 1;
                if state.flag64 & 1 != 0 {
                    let (nl, nh) = sub_5619b4_negate_pair(lo, hi);
                    lo = nl;
                    hi = nh;
                } else {
                    v18 = v18.wrapping_neg();
                }
            } else if state.flags & 0x04 != 0 {
                wr_u8(memory, buffer.wrapping_add(state.out_pos as u32), b'+');
                state.out_pos += 1;
            } else if state.flags & 0x02 != 0 {
                wr_u8(memory, buffer.wrapping_add(state.out_pos as u32), b' ');
                state.out_pos += 1;
            }
        }
    }

    let emit_number = |state: &mut Sub5619b4State,
                       memory: &mut [u8],
                       base: u32,
                       lo: u32,
                       hi: u32,
                       v18: u32|
     -> u32 {
        let dest = buffer.wrapping_add(state.out_pos as u32);
        let is64 = state.flag64 & 1 != 0;
        let zero = if is64 { lo == 0 && hi == 0 } else { v18 == 0 };
        let mut digits: Vec<u8> = Vec::new();
        if !(state.precision == 0 && zero) {
            if is64 {
                let value = (lo as u64) | ((hi as u64) << 32);
                push_digit(&mut digits, value, base);
            } else {
                push_digit(&mut digits, v18 as u64, base);
            }
            if conv == b'X' {
                for d in digits.iter_mut() {
                    if d.is_ascii_lowercase() {
                        *d = d.to_ascii_uppercase();
                    }
                }
            }
            for (i, b) in digits.iter().enumerate() {
                wr_u8(memory, dest.wrapping_add(i as u32), *b);
            }
        }
        wr_u8(memory, dest.wrapping_add(digits.len() as u32), 0);
        state.number_len = digits.len() as i32;
        if state.number_len < state.precision {
            state.pad = state.precision - state.number_len;
        }
        if state.precision == -1 {
            sub_5619b4_recalc_pad(state);
        }
        dest
    };

    match conv {
        b'd' | b'i' | b'u' | b'o' | b'x' | b'X' => {
            let is64 = state.flag64 & 1 != 0;
            let nonzero = if is64 { lo != 0 || hi != 0 } else { v18 != 0 };
            if conv == b'o' {
                if state.flags & 1 != 0 {
                    wr_u8(memory, buffer.wrapping_add(state.out_pos as u32), b'0');
                    state.out_pos += 1;
                }
            } else if conv == b'x' || conv == b'X' {
                if state.flags & 1 != 0 && nonzero {
                    wr_u8(memory, buffer.wrapping_add(state.out_pos as u32), b'0');
                    state.out_pos += 1;
                    wr_u8(memory, buffer.wrapping_add(state.out_pos as u32), conv);
                    state.out_pos += 1;
                }
            }
            let base = match conv {
                b'o' => 8,
                b'x' | b'X' => 16,
                _ => 10,
            };
            emit_number(state, memory, base, lo, hi, v18)
        }
        b'p' | b'P' => {
            if state.width == 0 {
                state.width = if state.flags & 0x80 != 0 { 13 } else { 8 };
            }
            state.flags &= 0xF9;
            let offset = args.fetch();
            if state.flags & 0x80 != 0 {
                let segment = args.fetch() & 0xFFFF;
                sub_5619b4_hex_padded(memory, buffer, 4, segment);
                wr_u8(memory, buffer.wrapping_add(4), b':');
                sub_5619b4_hex_padded(memory, buffer.wrapping_add(5), 8, offset);
            } else {
                sub_5619b4_hex_padded(memory, buffer, 8, offset);
            }
            if conv == b'P' {
                sub_5619b4_upper(memory, buffer);
            }
            let len = sub_5619b4_strlen(memory, buffer, -1);
            state.out_pos = len;
            buffer
        }
        b's' | b'S' => {
            wr_u8(memory, buffer, 0);
            let mut ptr = 0u32;
            let mut nonnull = false;
            if state.flags & 0x80 != 0 {
                let off = args.fetch();
                let seg = args.fetch() as u16;
                if off != 0 || seg != 0 {
                    ptr = off;
                    nonnull = true;
                }
            } else {
                let a = args.fetch();
                if a != 0 {
                    ptr = a;
                    nonnull = true;
                }
            }
            let wide = (conv == b'S' && state.flags & 0x10 == 0)
                || (conv == b's' && state.flags & 0x20 != 0);
            let src = if nonnull { ptr } else { buffer };
            let len = if wide {
                sub_5619b4_wide_strlen(memory, src, state.precision, wctomb)
            } else {
                sub_5619b4_strlen(memory, src, state.precision)
            };
            state.number_len = len;
            if state.precision >= 0 && len > state.precision {
                state.number_len = state.precision;
            }
            if nonnull {
                ptr
            } else {
                buffer
            }
        }
        b'c' => {
            state.out_pos = 1;
            if state.flags & 0x20 != 0 {
                let w = (args.fetch() & 0xFFFF) as u16;
                if let Some(bytes) = wctomb(w) {
                    if !bytes.is_empty() {
                        wr_u8(memory, buffer, bytes[0]);
                        if locale_mbcs && mbcs_lead(bytes[0]) && bytes.len() >= 2 {
                            wr_u8(memory, buffer.wrapping_add(1), bytes[1]);
                            state.out_pos += 1;
                        }
                    }
                }
            } else {
                let v = args.fetch();
                wr_u8(memory, buffer, (v & 0xFF) as u8);
            }
            buffer
        }
        b'C' => {
            let w = (args.fetch() & 0xFFFF) as u16;
            if let Some(bytes) = wctomb(w) {
                for (i, b) in bytes.iter().enumerate() {
                    wr_u8(memory, buffer.wrapping_add(i as u32), *b);
                }
                state.out_pos = bytes.len() as i32;
            } else {
                state.out_pos = 0;
            }
            buffer
        }
        b'f' | b'F' if state.flags & 0x10 != 0 => {
            let bits = args.fetch();
            sub_561808_fixed(memory, buffer, bits, state);
            state.number_len = sub_5619b4_strlen(memory, buffer, -1);
            buffer
        }
        b'f' | b'F' | b'e' | b'g' | b'G' | b'E' => {
            unsupported_float();
            sub_5619b4_recalc_pad(state);
            buffer.wrapping_add(1)
        }
        _ => {
            state.width = 0;
            wr_u8(memory, buffer, conv);
            state.out_pos = 1;
            buffer
        }
    }
}

// ---------------------------------------------------------------------------
// 0x0056C3A0 — image format conversion chain
// ---------------------------------------------------------------------------

/// Opaque allocation/descriptor handle in the host model.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Sub56c3a0Token(pub usize);

/// Image descriptor fields at `+0,+2,+4,+8,+10,+12`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sub56c3a0Header {
    /// First dword; low byte is the format code, bits 8..31 the chain delta.
    pub format_word: u32,
    /// `+2`: bits 16..31 are packed width.
    pub width_word: u32,
    /// `+4`: bits 16..31 are packed height.
    pub height_word: u32,
    pub field8: u16,
    pub field10: u16,
    pub field12: u32,
}

/// Palette conversion call selected inside the low-to-high bpp block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub56c3a0PaletteOp {
    B700,
    B800,
    B760,
    B860,
    B8C0,
}

/// Host operations and global tables used by `sub_56C3A0`.
pub trait Sub56c3a0Host {
    /// Low byte of the descriptor's first dword.
    fn type_byte(&self, token: Sub56c3a0Token) -> u8;
    /// Header of the descriptor at `token`.
    fn header(&self, token: Sub56c3a0Token) -> Sub56c3a0Header;
    /// `sub_5553A0`: follow relative chain to a known descriptor kind.
    fn find_descriptor(&mut self, token: Sub56c3a0Token) -> Option<Sub56c3a0Token>;
    /// `sub_56BE80`: format byte -> class 0..7 or -1.
    fn format_class(&self, byte: u8) -> i32;
    /// `off_5C6D8C` (selector != 0) / `off_5C6E8C` lookup.
    fn callback_entry(&self, selector_nonzero: bool, index: i32) -> usize;
    /// `word_5C6F8C[index] & 0xff`.
    fn mid_format(&self, index: i32) -> u8;
    /// `byte_5C6CFC[format & 0x7f]`.
    fn format_size(&self, format: u8) -> i32;
    /// `sub_57CC40` source row stride.
    fn source_stride(&self, token: Sub56c3a0Token) -> i32;
    /// `sub_545990`.
    fn allocate(&mut self, name: &[u8], size: i32) -> Sub56c3a0Token;
    /// `sub_545B30`.
    fn free(&mut self, token: Sub56c3a0Token);
    /// `sub_548660`.
    fn copy_bytes(&mut self, src: Sub56c3a0Token, dst: Sub56c3a0Token, len: i32);
    /// `sub_57CCA0`.
    fn unshp(&mut self, packed: Sub56c3a0Token) -> Sub56c3a0Token;
    /// Available dword in a fresh allocation before header writes.
    fn initial_dword_at(&self, token: Sub56c3a0Token, byte_offset: usize) -> u32;
    /// `sub_56BEE0` / built-in palette setup.
    fn setup_palette(&mut self, from_global: bool, chain: Option<Sub56c3a0Token>, count: i32);
    /// One of the palette/image conversion loops.
    fn palette_convert(&mut self, op: Sub56c3a0PaletteOp, callback: usize, count: i32);
    /// Write the 16-byte destination descriptor.
    fn write_header(
        &mut self,
        token: Sub56c3a0Token,
        format_byte: u8,
        width: u16,
        height: u16,
        field8: u16,
        field10: u16,
        merged_dword12: u32,
    );
    /// Row callback invocation with payload offsets (+16 header included).
    fn invoke_row(
        &mut self,
        callback: usize,
        src: Sub56c3a0Token,
        src_offset: usize,
        dst: Sub56c3a0Token,
        dst_offset: usize,
        width: i32,
    );
    /// Store `magic` at payload+offset and return the read-back dword.
    fn store_magic_and_read(&mut self, token: Sub56c3a0Token, offset: usize, magic: u32) -> u32;
}

/// `sub_56C3A0` complete conversion chain.
///
/// EAX=`image`, EDX=`target`, ECX=`selector_nonzero`, EBX=`wide_dest_flag`.
/// Returns the last destination descriptor token.
pub fn sub_56c3a0_upgrade<H: Sub56c3a0Host>(
    host: &mut H,
    mut image: Sub56c3a0Token,
    target: u8,
    selector_nonzero: bool,
    mut wide_dest_flag: bool,
) -> Sub56c3a0Token {
    let mut previous_alloc: Option<Sub56c3a0Token> = None;
    let mut remaining = 10i32;

    if host.type_byte(image) & 0x80 != 0 {
        let header = host.header(image);
        let packed_size = host.format_size((header.format_word & 0xFF) as u8)
            * ((header.width_word as i32) >> 16)
            * ((header.height_word as i32) >> 16)
            + 20;
        let packed = host.allocate(b"packed", packed_size);
        host.copy_bytes(image, packed, packed_size);
        let unpacked = host.unshp(packed);
        previous_alloc = Some(packed);
        image = unpacked;
    }

    let last = loop {
        let chain_found = host.find_descriptor(image);
        let raw_type = host.type_byte(image);
        let src_class = host.format_class(raw_type);
        let dst_class = host.format_class(target);
        let table_index = src_class * 8 + dst_class;
        let callback = host.callback_entry(selector_nonzero, table_index);
        let mid_byte = host.mid_format(table_index);
        let src_size_code = host.format_size(raw_type & 0x7F);
        let mid_size_code = host.format_size(mid_byte & 0x7F);
        let width = (host.header(image).width_word as i32) >> 16;
        let height = (host.header(image).height_word as i32) >> 16;
        let src_stride = host.source_stride(image);
        let dst_bpp = ((mid_size_code + 1) & 0xFE) as i32;
        let dst_stride = ((width.wrapping_mul(dst_bpp).wrapping_add(7)) & !7) >> 3;

        if src_size_code <= 8 && mid_size_code > 8 {
            let count = 1i32 << src_size_code;
            if wide_dest_flag {
                host.setup_palette(true, None, count);
            } else {
                host.setup_palette(false, chain_found, count);
            }
            let op = if target == b'm' {
                Some(Sub56c3a0PaletteOp::B8C0)
            } else if selector_nonzero {
                match mid_size_code {
                    15 => Some(Sub56c3a0PaletteOp::B700),
                    16 => Some(Sub56c3a0PaletteOp::B800),
                    _ => None,
                }
            } else {
                match mid_size_code {
                    15 => Some(Sub56c3a0PaletteOp::B760),
                    16 => Some(Sub56c3a0PaletteOp::B860),
                    _ => None,
                }
            };
            if let Some(op) = op {
                host.palette_convert(op, callback, count);
            }
            wide_dest_flag = false;
        }

        let name = format!("{}to{}", src_size_code, mid_size_code);
        let dst_size = dst_stride.wrapping_mul(height).wrapping_add(20);
        let dst = host.allocate(name.as_bytes(), dst_size);

        let header = host.header(image);
        let old12 = host.initial_dword_at(dst, 12);
        let merged12 = (old12 & 0xF000_F000) | (header.field12 & 0x0FFF_0FFF);
        host.write_header(
            dst,
            mid_byte,
            width as u16,
            height as u16,
            header.field8,
            header.field10,
            merged12,
        );

        for row in 0..height.max(0) {
            let src_offset = 16usize + (row as usize) * (src_stride.max(0) as usize);
            let dst_offset = 16usize + (row as usize) * (dst_stride.max(0) as usize);
            host.invoke_row(callback, image, src_offset, dst, dst_offset, width);
        }

        let magic_offset = 16usize + (height.max(0) as usize) * (dst_stride.max(0) as usize);
        let _trailer = host.store_magic_and_read(dst, magic_offset, 0x5048_5343);

        if let Some(prev) = previous_alloc {
            host.free(prev);
        }
        previous_alloc = Some(dst);

        if host.type_byte(dst) == target {
            break dst;
        }
        remaining -= 1;
        if remaining == 0 {
            break dst;
        }
        image = dst;
    };
    let _ = remaining;
    last
}

// ---------------------------------------------------------------------------
// 0x0057CE90 — complete bitstream decoder
// ---------------------------------------------------------------------------

const SUB57CE90_MAX_LEN: usize = 32;

/// Canonical Huffman tables built by `sub_57CE90` when ECX != 0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub57ce90Tables {
    pub special: u8,
    pub symbols: Vec<u8>,
    pub counts: [i32; SUB57CE90_MAX_LEN + 1],
    pub first_code: [i32; SUB57CE90_MAX_LEN + 1],
    pub base: [i32; SUB57CE90_MAX_LEN + 1],
    pub max_len: usize,
    pub fast_len: [u8; 256],
    pub fast_symbol: [u8; 256],
    pub special_len: usize,
}

struct Sub57ce90Bits<'a> {
    data: &'a [u8],
    bit: usize,
}

impl<'a> Sub57ce90Bits<'a> {
    fn peek(&self, n: usize) -> u64 {
        let mut v = 0u64;
        let n = n.min(32);
        for i in 0..n {
            let idx = self.bit + i;
            let byte = self.data.get(idx >> 3).copied().unwrap_or(0);
            let b = (byte >> (7 - (idx & 7))) & 1;
            v = (v << 1) | b as u64;
        }
        v
    }

    fn read(&mut self, n: usize) -> u64 {
        let v = self.peek(n);
        self.bit += n.min(32);
        v
    }
}

/// Universal integer code read at several points of `sub_57CE90`.
fn sub_57ce90_read_value(bits: &mut Sub57ce90Bits<'_>) -> u32 {
    if bits.peek(1) == 1 {
        return bits.read(3) as u32;
    }
    let mut zeros = 0u32;
    loop {
        let b = bits.read(1);
        if b == 1 {
            break;
        }
        zeros += 1;
        if zeros > 30 {
            return 4;
        }
    }
    let k = zeros + 2;
    let x = bits.read(k as usize) as u32;
    (1u32 << k).wrapping_add(x)
}

fn sub_57ce90_build_tables(bits: &mut Sub57ce90Bits<'_>) -> Option<Sub57ce90Tables> {
    let special = bits.read(8) as u8;
    let mut counts = [0i32; SUB57CE90_MAX_LEN + 1];
    let mut first_code = [0i32; SUB57CE90_MAX_LEN + 1];
    let mut base = [0i32; SUB57CE90_MAX_LEN + 1];
    let mut total = 0i32;
    let mut next_code = 0i32;
    let mut len = 1usize;
    let mut shift = 15i32;
    let final_len;
    loop {
        if len > SUB57CE90_MAX_LEN {
            return None;
        }
        let doubled = next_code.wrapping_mul(2);
        base[len] = doubled - total;
        let raw = sub_57ce90_read_value(bits) as i32;
        let count = raw - 4;
        if count < 0 {
            return None;
        }
        counts[len] = count;
        let after = doubled + count;
        let fc = if count != 0 {
            (after.wrapping_shl((shift & 31) as u32)) & 0xFFFF
        } else {
            0
        };
        first_code[len] = fc;
        next_code = after;
        total += count;
        shift -= 1;
        len += 1;
        if !(count == 0 || fc != 0) {
            final_len = len - 1;
            break;
        }
    }
    first_code[final_len] = -1;
    if !(0..=256).contains(&total) {
        return None;
    }
    let mut used = [false; 256];
    let mut scan = 0usize;
    let mut symbols = Vec::with_capacity(total as usize);
    for _ in 0..total {
        let raw = sub_57ce90_read_value(bits) as i32;
        let mut need = raw - 3;
        if need <= 0 {
            return None;
        }
        loop {
            if scan >= 256 {
                return None;
            }
            if !used[scan] {
                need -= 1;
                if need == 0 {
                    used[scan] = true;
                    symbols.push(scan as u8);
                    scan += 1;
                    break;
                }
            }
            scan += 1;
        }
    }
    let mut tables = Sub57ce90Tables {
        special,
        symbols,
        counts,
        first_code,
        base,
        max_len: final_len,
        fast_len: [64u8; 256],
        fast_symbol: [0u8; 256],
        special_len: 0,
    };
    sub_57ce90_fill_fast_tables(&mut tables);
    Some(tables)
}

fn sub_57ce90_fill_fast_tables(tables: &mut Sub57ce90Tables) {
    let mut fill = 0usize;
    let mut si = 0usize;
    for l in 1..=tables.max_len.min(8) {
        let repeat = 1usize << (8 - l);
        for _ in 0..tables.counts[l].max(0) as usize {
            let Some(&sym) = tables.symbols.get(si) else {
                return;
            };
            si += 1;
            let stored = if sym == tables.special {
                tables.special_len = l;
                96u8
            } else {
                l as u8
            };
            for _ in 0..repeat {
                if fill >= 256 {
                    return;
                }
                tables.fast_symbol[fill] = sym;
                tables.fast_len[fill] = stored;
                fill += 1;
            }
        }
    }
}

/// Build a table set from explicit canonical counts and symbol order (used
/// by the `a3 == 0` branch and by tests; the normal path derives the same
/// values from the bitstream in `sub_57ce90_build_tables`).
pub fn sub_57ce90_tables_from_parts(
    special: u8,
    counts: &[i32],
    symbols: &[u8],
) -> Option<Sub57ce90Tables> {
    let mut c = [0i32; SUB57CE90_MAX_LEN + 1];
    let mut max_len = 0usize;
    for (l, &v) in counts.iter().take(SUB57CE90_MAX_LEN + 1).enumerate() {
        c[l] = v;
        if v != 0 {
            max_len = l;
        }
    }
    let total: i32 = c.iter().sum();
    if total != symbols.len() as i32 {
        return None;
    }
    let mut first_code = [0i32; SUB57CE90_MAX_LEN + 1];
    let mut base = [0i32; SUB57CE90_MAX_LEN + 1];
    let mut next_code = 0i32;
    let mut seen = 0i32;
    for l in 1..=max_len {
        let doubled = next_code.wrapping_mul(2);
        base[l] = doubled - seen;
        let after = doubled + c[l];
        first_code[l] = (after.wrapping_shl((16 - l) as u32)) & 0xFFFF;
        next_code = after;
        seen += c[l];
    }
    if max_len > 0 {
        first_code[max_len] = -1;
    }
    let mut t = Sub57ce90Tables {
        special,
        symbols: symbols.to_vec(),
        counts: c,
        first_code,
        base,
        max_len,
        fast_len: [64u8; 256],
        fast_symbol: [0u8; 256],
        special_len: 0,
    };
    sub_57ce90_fill_fast_tables(&mut t);
    Some(t)
}

fn sub_57ce90_decode_symbol(bits: &mut Sub57ce90Bits<'_>, tables: &Sub57ce90Tables) -> u8 {
    let top8 = bits.peek(8) as usize;
    let l = tables.fast_len[top8];
    if l == 96 {
        bits.read(tables.special_len);
        return tables.special;
    }
    if l != 64 {
        bits.read(l as usize);
        return tables.fast_symbol[top8];
    }
    let top16 = bits.peek(16) as i32;
    let mut l = 9usize;
    while l <= tables.max_len && top16 >= tables.first_code[l] {
        l += 1;
    }
    if l > tables.max_len {
        l = tables.max_len;
    }
    let code = bits.peek(l) as i32;
    let idx = (code - tables.base[l]) as usize;
    let sym = tables.symbols.get(idx).copied().unwrap_or(0);
    bits.read(l);
    sym
}

/// `sub_57CE90`: decode `src` (EAX) into `dst` (EDX).
///
/// ECX (`build_tables`) is non-zero for the real caller (`sub_56DC70` sets
/// EBX=1).  For the otherwise unreachable ECX==0 path the caller must pass
/// the pre-existing stack tables.  A null source returns 0.
pub fn sub_57ce90_upgrade(
    src: Option<&[u8]>,
    dst: &mut [u8],
    build_tables: bool,
    prebuilt: Option<&Sub57ce90Tables>,
) -> usize {
    let Some(src) = src else {
        return 0;
    };
    if src.len() < 5 {
        return 0;
    }
    let tag = ((src[0] as u32) << 8) | src[1] as u32;
    let long_header = src[0] & 1 != 0;
    let (out_len, stream_start) = if long_header {
        if src.len() < 8 {
            return 0;
        }
        (
            ((src[5] as usize) << 16) | ((src[6] as usize) << 8) | src[7] as usize,
            8usize,
        )
    } else {
        (
            ((src[2] as usize) << 16) | ((src[3] as usize) << 8) | src[4] as usize,
            5usize,
        )
    };
    let mut reader = Sub57ce90Bits {
        data: src,
        bit: stream_start * 8,
    };
    let owned;
    let tables: &Sub57ce90Tables = if build_tables {
        let Some(t) = sub_57ce90_build_tables(&mut reader) else {
            return 0;
        };
        owned = t;
        &owned
    } else {
        match prebuilt {
            Some(t) => t,
            None => return 0,
        }
    };

    let mut out: Vec<u8> = Vec::with_capacity(out_len);
    let bit_limit = src.len() * 8 + 64;
    loop {
        if reader.bit > bit_limit {
            break;
        }
        let sym = sub_57ce90_decode_symbol(&mut reader, tables);
        if sym != tables.special {
            if out.len() < out_len {
                out.push(sym);
            }
            continue;
        }
        let raw = sub_57ce90_read_value(&mut reader);
        let run = raw as i64 - 4;
        if run <= 0 {
            let term = reader.read(1);
            if term != 0 {
                break;
            }
            let lit = reader.read(8) as u8;
            if out.len() < out_len {
                out.push(lit);
            }
            continue;
        }
        let last = out.last().copied().unwrap_or(0);
        if out.len() < out_len {
            let take = (run as usize).min(out_len - out.len());
            out.resize(out.len() + take, last);
        }
    }

    let n = out_len.min(dst.len());
    for (i, byte) in dst.iter_mut().enumerate().take(n) {
        *byte = if i < out.len() { out[i] } else { 0 };
    }
    let data = &mut dst[..n];
    if tag == 13051 {
        let mut running = 0u8;
        for byte in data.iter_mut() {
            running = running.wrapping_add(*byte);
            *byte = running;
        }
    } else if tag == 13563 {
        let mut running = 0u8;
        let mut total = 0u8;
        for byte in data.iter_mut() {
            running = running.wrapping_add(*byte);
            total = total.wrapping_add(running);
            *byte = total;
        }
    }
    out_len
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn put32(mem: &mut [u8], addr: u32, v: u32) {
        mem[addr as usize..addr as usize + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn put16(mem: &mut [u8], addr: u32, v: u16) {
        mem[addr as usize..addr as usize + 2].copy_from_slice(&v.to_le_bytes());
    }
    fn text(mem: &[u8], addr: u32) -> String {
        let mut s = Vec::new();
        let mut p = addr as usize;
        while mem[p] != 0 {
            s.push(mem[p]);
            p += 1;
        }
        String::from_utf8_lossy(&s).into_owned()
    }
    fn ascii_wctomb(w: u16) -> Option<Vec<u8>> {
        if w < 128 {
            Some(vec![w as u8])
        } else {
            Some(vec![0x81, (w & 0x7F) as u8])
        }
    }

    #[test]
    fn retail_align_upgrade71_sub_5619b4_integer_and_64bit_paths() {
        let mut mem = vec![0u8; 0x4000];
        let buf = 0x1000u32;
        let mut w = ascii_wctomb;
        let mut lead = |b: u8| b == 0x81;
        let mut no_float = || panic!("unexpected unsupported float");

        let mut st = Sub5619b4State::new(0, -1, b'd', 0, 0);
        let words = [(-42i32) as u32];
        let mut a = Sub5619b4Args::new(&words);
        let r = sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            false,
            &mut lead,
            &mut no_float,
        );
        assert_eq!(text(&mem, buf), "-42");
        assert_eq!((r, st.out_pos, st.number_len), (buf + 1, 1, 2));

        let mut st = Sub5619b4State::new(0, -1, b'i', 0x04, 0);
        let words = [7];
        let mut a = Sub5619b4Args::new(&words);
        sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            false,
            &mut lead,
            &mut no_float,
        );
        assert_eq!(text(&mem, buf), "+7");
        let mut st = Sub5619b4State::new(0, -1, b'd', 0x02, 0);
        let words = [7];
        let mut a = Sub5619b4Args::new(&words);
        sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            false,
            &mut lead,
            &mut no_float,
        );
        assert_eq!(text(&mem, buf), " 7");

        // 0x10 short modifier: signed sign-extends low word, unsigned zero-extends.
        let mut st = Sub5619b4State::new(0, -1, b'd', 0x10, 0);
        let words = [0x1234_FFFF];
        let mut a = Sub5619b4Args::new(&words);
        sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            false,
            &mut lead,
            &mut no_float,
        );
        assert_eq!(text(&mem, buf), "-1");
        let mut st = Sub5619b4State::new(0, -1, b'u', 0x10, 0);
        let words = [0x1234_FFFF];
        let mut a = Sub5619b4Args::new(&words);
        sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            false,
            &mut lead,
            &mut no_float,
        );
        assert_eq!(text(&mem, buf), "65535");

        // 64-bit fetch: low word first, then high word; two's-complement negate.
        let mut st = Sub5619b4State::new(0, -1, b'd', 0, 1);
        let words = [0xFFFF_FFFF, 0];
        let mut a = Sub5619b4Args::new(&words);
        sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            false,
            &mut lead,
            &mut no_float,
        );
        assert_eq!(text(&mem, buf), "4294967295");
        let mut st = Sub5619b4State::new(0, -1, b'd', 0, 1);
        let words = [0, 0x8000_0000];
        let mut a = Sub5619b4Args::new(&words);
        sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            false,
            &mut lead,
            &mut no_float,
        );
        assert_eq!(text(&mem, buf), "-9223372036854775808");

        // alternate prefixes, uppercase, octal, precision zero.
        let mut st = Sub5619b4State::new(0, -1, b'X', 0, 0);
        let words = [0xABCD_EF];
        let mut a = Sub5619b4Args::new(&words);
        sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            false,
            &mut lead,
            &mut no_float,
        );
        assert_eq!(text(&mem, buf), "ABCDEF");
        let mut st = Sub5619b4State::new(0, -1, b'o', 0x01, 0);
        let words = [8];
        let mut a = Sub5619b4Args::new(&words);
        sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            false,
            &mut lead,
            &mut no_float,
        );
        assert_eq!(text(&mem, buf), "010");
        let mut st = Sub5619b4State::new(0, 0, b'u', 0, 0);
        let words = [0];
        let mut a = Sub5619b4Args::new(&words);
        let r = sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            false,
            &mut lead,
            &mut no_float,
        );
        assert_eq!((text(&mem, buf), st.number_len, r), (String::new(), 0, buf));
        let mut st = Sub5619b4State::new(8, -1, b'x', 0x01, 0);
        st.pad_char = b'0';
        let words = [0xAB];
        let mut a = Sub5619b4Args::new(&words);
        let r = sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            false,
            &mut lead,
            &mut no_float,
        );
        assert_eq!(text(&mem, buf), "0xab");
        assert_eq!((st.out_pos, st.number_len, st.pad, r), (2, 2, 4, buf + 2));
        assert!(sub_5619b4_negate_pair(1, 0) == (0xFFFF_FFFF, 0xFFFF_FFFF));
        assert!(sub_5619b4_negate_pair(0, 5) == (0, 0xFFFF_FFFB));
    }

    #[test]
    fn retail_align_upgrade71_sub_5619b4_pointer_string_char_float() {
        let mut mem = vec![0u8; 0x8000];
        let buf = 0x1000u32;
        let mut w = ascii_wctomb;
        let mut lead = |b: u8| b == 0x81;
        let mut no_float = || panic!("unexpected unsupported float");

        // near pointer, default width 8, P uppercase.
        let mut st = Sub5619b4State::new(0, -1, b'p', 0, 0);
        let words = [0x1234_ABCD];
        let mut a = Sub5619b4Args::new(&words);
        let r = sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            false,
            &mut lead,
            &mut no_float,
        );
        assert_eq!(
            (text(&mem, buf), st.width, st.out_pos, r),
            ("1234abcd".into(), 8, 8, buf)
        );
        let mut st = Sub5619b4State::new(0, -1, b'P', 0, 0);
        let words = [0xDEAD_BEEF];
        let mut a = Sub5619b4Args::new(&words);
        sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            false,
            &mut lead,
            &mut no_float,
        );
        assert_eq!(text(&mem, buf), "DEADBEEF");
        // far pointer: segment (masked to 16 bits) then offset, "SSSS:LLLLLLLL".
        let mut st = Sub5619b4State::new(0, -1, b'p', 0x80, 0);
        let words = [0x1234_5678, 0xFFFF_ABCD];
        let mut a = Sub5619b4Args::new(&words);
        let r = sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            false,
            &mut lead,
            &mut no_float,
        );
        assert_eq!(text(&mem, buf), "abcd:12345678");
        assert_eq!((st.width, st.out_pos, r), (13, 13, buf));

        // narrow string truncation: only length is measured, buffer keeps its NUL.
        let saddr = 0x2000u32;
        mem[saddr as usize..saddr as usize + 6].copy_from_slice(b"hello\0");
        let mut st = Sub5619b4State::new(0, 3, b's', 0, 0);
        let words = [saddr];
        let mut a = Sub5619b4Args::new(&words);
        let r = sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            false,
            &mut lead,
            &mut no_float,
        );
        assert_eq!((r, st.number_len), (saddr, 3));
        let mut st = Sub5619b4State::new(0, 10, b's', 0, 0);
        let words = [saddr];
        let mut a = Sub5619b4Args::new(&words);
        sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            false,
            &mut lead,
            &mut no_float,
        );
        assert_eq!(st.number_len, 5);
        let mut st = Sub5619b4State::new(0, -1, b's', 0, 0);
        let words = [0];
        let mut a = Sub5619b4Args::new(&words);
        let r = sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            false,
            &mut lead,
            &mut no_float,
        );
        assert_eq!((r, st.number_len), (buf, 0));

        // wide string and %s + 0x20 wide mode; wctomb byte counts.
        let waddr = 0x3000u32;
        put16(&mut mem, waddr, b'A' as u16);
        put16(&mut mem, waddr + 2, 0x1234);
        put16(&mut mem, waddr + 4, b'B' as u16);
        put16(&mut mem, waddr + 6, 0);
        let mut st = Sub5619b4State::new(0, -1, b'S', 0, 0);
        let words = [waddr];
        let mut a = Sub5619b4Args::new(&words);
        let r = sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            false,
            &mut lead,
            &mut no_float,
        );
        assert_eq!((r, st.number_len), (waddr, 4)); // A + two-byte 0x1234 + B
        let mut st = Sub5619b4State::new(0, 3, b'S', 0, 0);
        let words = [waddr];
        let mut a = Sub5619b4Args::new(&words);
        sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            false,
            &mut lead,
            &mut no_float,
        );
        assert_eq!(st.number_len, 3); // clamped to precision
        let mut st = Sub5619b4State::new(0, -1, b's', 0x20, 0);
        let words = [waddr];
        let mut a = Sub5619b4Args::new(&words);
        sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            false,
            &mut lead,
            &mut no_float,
        );
        assert_eq!(st.number_len, 4);

        // %c narrow, wide MBCS lead byte and %C return the wctomb byte count.
        let mut st = Sub5619b4State::new(0, -1, b'c', 0, 0);
        let words = [0x1234_5641];
        let mut a = Sub5619b4Args::new(&words);
        let r = sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            false,
            &mut lead,
            &mut no_float,
        );
        assert_eq!((mem[buf as usize], st.out_pos, r), (b'A', 1, buf));
        let mut st = Sub5619b4State::new(0, -1, b'c', 0x20, 0);
        let words = [0x1234];
        let mut a = Sub5619b4Args::new(&words);
        sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            true,
            &mut lead,
            &mut no_float,
        );
        assert_eq!(
            (mem[buf as usize], mem[buf as usize + 1], st.out_pos),
            (0x81, 0x34, 2)
        );
        let mut st = Sub5619b4State::new(0, -1, b'C', 0, 0);
        let words = [0x1234];
        let mut a = Sub5619b4Args::new(&words);
        sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            true,
            &mut lead,
            &mut no_float,
        );
        assert_eq!(
            (mem[buf as usize], mem[buf as usize + 1], st.out_pos),
            (0x81, 0x34, 2)
        );

        // float helper: fixed 16.16, default precision 4, carry rounding.
        let mut st = Sub5619b4State::new(0, -1, b'f', 0x10, 0);
        let words = [((7u32 << 16) | 0x8000)];
        let mut a = Sub5619b4Args::new(&words);
        let r = sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            false,
            &mut lead,
            &mut no_float,
        );
        assert_eq!(text(&mem, buf), "7.5000");
        assert_eq!((st.precision, st.number_len, r), (4, 6, buf));
        let mut st = Sub5619b4State::new(0, 0, b'f', 0x10, 0);
        let words = [((9u32 << 16) | 0x8000)];
        let mut a = Sub5619b4Args::new(&words);
        sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            false,
            &mut lead,
            &mut no_float,
        );
        assert_eq!(text(&mem, buf), "10");
        let neg = (-((123i32 << 16) | 0x4000)) as u32;
        let mut st = Sub5619b4State::new(0, -1, b'f', 0x10, 0);
        let words = [neg];
        let mut a = Sub5619b4Args::new(&words);
        sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            false,
            &mut lead,
            &mut no_float,
        );
        assert_eq!(text(&mem, buf), "-123.2500");

        let mut calls = 0usize;
        let mut cb = || calls += 1;
        let mut st = Sub5619b4State::new(5, -1, b'g', 0x10, 0);
        st.pad_char = b'0';
        let mut a = Sub5619b4Args::new(&[]);
        let r = sub_5619b4_upgrade(
            &mut mem, buf, &mut st, &mut a, &mut w, false, &mut lead, &mut cb,
        );
        assert_eq!((calls, r, st.pad), (1, buf + 1, 5));
        let mut st = Sub5619b4State::new(3, -1, b'z', 0, 0);
        let mut a = Sub5619b4Args::new(&[]);
        let r = sub_5619b4_upgrade(
            &mut mem,
            buf,
            &mut st,
            &mut a,
            &mut w,
            false,
            &mut lead,
            &mut no_float,
        );
        assert_eq!(
            (mem[buf as usize], st.out_pos, st.width, r),
            (b'z', 1, 0, buf)
        );
    }

    #[derive(Clone)]
    struct RecHost {
        types: HashMap<usize, u8>,
        headers: HashMap<usize, Sub56c3a0Header>,
        next: usize,
        allocs: Vec<(usize, Vec<u8>, i32)>,
        frees: Vec<usize>,
        copies: Vec<(usize, usize, i32)>,
        unshp_log: Vec<(usize, usize)>,
        unshp_map: HashMap<usize, usize>,
        setup: Vec<(bool, Option<usize>, i32)>,
        palops: Vec<(Sub56c3a0PaletteOp, usize, i32)>,
        written_headers: Vec<(usize, u8, u16, u16, u16, u16, u32)>,
        rows: Vec<(usize, usize, usize, usize, usize, i32)>,
        magics: Vec<(usize, usize, u32)>,
        lut: [i32; 128],
        mid: Vec<u8>,
        cb_a: Vec<usize>,
        cb_b: Vec<usize>,
        classes: HashMap<u8, i32>,
        strides: HashMap<usize, i32>,
        init12: HashMap<usize, u32>,
    }
    impl RecHost {
        fn new() -> Self {
            Self {
                types: HashMap::new(),
                headers: HashMap::new(),
                next: 1,
                allocs: Vec::new(),
                frees: Vec::new(),
                copies: Vec::new(),
                unshp_log: Vec::new(),
                unshp_map: HashMap::new(),
                setup: Vec::new(),
                palops: Vec::new(),
                written_headers: Vec::new(),
                rows: Vec::new(),
                magics: Vec::new(),
                lut: [1; 128],
                mid: vec![0; 64],
                cb_a: vec![0; 64],
                cb_b: vec![0; 64],
                classes: HashMap::new(),
                strides: HashMap::new(),
                init12: HashMap::new(),
            }
        }
    }
    impl Sub56c3a0Host for RecHost {
        fn type_byte(&self, t: Sub56c3a0Token) -> u8 {
            *self.types.get(&t.0).unwrap_or(&0)
        }
        fn header(&self, t: Sub56c3a0Token) -> Sub56c3a0Header {
            *self.headers.get(&t.0).unwrap_or(&Default::default())
        }
        fn find_descriptor(&mut self, t: Sub56c3a0Token) -> Option<Sub56c3a0Token> {
            Some(t)
        }
        fn format_class(&self, b: u8) -> i32 {
            *self.classes.get(&b).unwrap_or(&-1)
        }
        fn callback_entry(&self, sel: bool, index: i32) -> usize {
            let table = if sel { &self.cb_a } else { &self.cb_b };
            table.get(index.max(0) as usize).copied().unwrap_or(0)
        }
        fn mid_format(&self, index: i32) -> u8 {
            self.mid.get(index.max(0) as usize).copied().unwrap_or(0)
        }
        fn format_size(&self, b: u8) -> i32 {
            self.lut[(b & 0x7F) as usize]
        }
        fn source_stride(&self, t: Sub56c3a0Token) -> i32 {
            *self.strides.get(&t.0).unwrap_or(&0)
        }
        fn allocate(&mut self, name: &[u8], size: i32) -> Sub56c3a0Token {
            self.next += 1;
            self.allocs.push((self.next, name.to_vec(), size));
            self.types.insert(self.next, 0);
            Sub56c3a0Token(self.next)
        }
        fn free(&mut self, t: Sub56c3a0Token) {
            self.frees.push(t.0);
        }
        fn copy_bytes(&mut self, s: Sub56c3a0Token, d: Sub56c3a0Token, n: i32) {
            self.copies.push((s.0, d.0, n));
        }
        fn unshp(&mut self, p: Sub56c3a0Token) -> Sub56c3a0Token {
            let out = *self.unshp_map.get(&p.0).unwrap_or(&p.0);
            self.next = self.next.max(out);
            self.unshp_log.push((p.0, out));
            Sub56c3a0Token(out)
        }
        fn initial_dword_at(&self, t: Sub56c3a0Token, off: usize) -> u32 {
            if off == 12 {
                *self.init12.get(&t.0).unwrap_or(&0)
            } else {
                0
            }
        }
        fn setup_palette(&mut self, g: bool, c: Option<Sub56c3a0Token>, n: i32) {
            self.setup.push((g, c.map(|x| x.0), n));
        }
        fn palette_convert(&mut self, op: Sub56c3a0PaletteOp, cb: usize, n: i32) {
            self.palops.push((op, cb, n));
        }
        fn write_header(
            &mut self,
            t: Sub56c3a0Token,
            b: u8,
            w: u16,
            h: u16,
            f8: u16,
            f10: u16,
            d12: u32,
        ) {
            self.types.insert(t.0, b);
            self.headers.insert(
                t.0,
                Sub56c3a0Header {
                    format_word: b as u32,
                    width_word: (w as u32) << 16,
                    height_word: (h as u32) << 16,
                    field8: f8,
                    field10: f10,
                    field12: d12,
                },
            );
            self.written_headers.push((t.0, b, w, h, f8, f10, d12));
        }
        fn invoke_row(
            &mut self,
            cb: usize,
            s: Sub56c3a0Token,
            so: usize,
            d: Sub56c3a0Token,
            doff: usize,
            w: i32,
        ) {
            self.rows.push((cb, s.0, so, d.0, doff, w));
        }
        fn store_magic_and_read(&mut self, t: Sub56c3a0Token, off: usize, m: u32) -> u32 {
            self.magics.push((t.0, off, m));
            m.swap_bytes()
        }
    }

    #[test]
    fn retail_align_upgrade71_sub_56c3a0_chain_palette_rows_header() {
        let mut h = RecHost::new();
        h.classes.insert(0x41, 0);
        h.classes.insert(0x42, 1);
        h.lut[0x41] = 1;
        h.lut[0x42] = 16;
        h.mid[1] = 0x42;
        h.cb_a[1] = 101;
        h.types.insert(1, 0x41);
        h.headers.insert(
            1,
            Sub56c3a0Header {
                format_word: 0x41,
                width_word: 4 << 16,
                height_word: 3 << 16,
                field8: 0x1234,
                field10: 0x5678,
                field12: 0x0123_4567,
            },
        );
        h.strides.insert(1, 8);
        h.init12.insert(2, 0xABCD_EF12);
        let dst = sub_56c3a0_upgrade(&mut h, Sub56c3a0Token(1), b'B', true, true);
        assert_eq!(dst, Sub56c3a0Token(2));
        assert_eq!(h.allocs, vec![(2, b"1to16".to_vec(), 44)]);
        assert_eq!(h.palops, vec![(Sub56c3a0PaletteOp::B800, 101, 2)]);
        assert_eq!(h.setup, vec![(true, None, 2)]);
        assert_eq!(
            h.written_headers,
            vec![(2, 0x42, 4, 3, 0x1234, 0x5678, 0xA123_E567)]
        );
        assert_eq!(h.frees, Vec::<usize>::new());
        assert_eq!(
            h.rows,
            vec![
                (101, 1, 16, 2, 16, 4),
                (101, 1, 24, 2, 24, 4),
                (101, 1, 32, 2, 32, 4),
            ]
        );
        assert_eq!(h.magics, vec![(2, 40, 0x5048_5343)]);
    }

    #[test]
    fn retail_align_upgrade71_sub_56c3a0_all_palette_ops_and_chain() {
        for (mid_size, sel, want) in [
            (15, true, Sub56c3a0PaletteOp::B700),
            (16, true, Sub56c3a0PaletteOp::B800),
            (15, false, Sub56c3a0PaletteOp::B760),
            (16, false, Sub56c3a0PaletteOp::B860),
        ] {
            let mut h = RecHost::new();
            h.classes.insert(0x41, 0);
            h.classes.insert(0x42, 1);
            h.lut[0x41] = 1;
            h.lut[0x42] = mid_size;
            h.mid[1] = 0x42;
            h.cb_a[1] = 7;
            h.cb_b[1] = 9;
            h.types.insert(1, 0x41);
            h.headers.insert(
                1,
                Sub56c3a0Header {
                    format_word: 0x41,
                    width_word: 2 << 16,
                    height_word: 1 << 16,
                    ..Default::default()
                },
            );
            sub_56c3a0_upgrade(&mut h, Sub56c3a0Token(1), b'B', sel, false);
            assert_eq!(h.palops, vec![(want, if sel { 7 } else { 9 }, 2)]);
            assert_eq!(h.setup, vec![(false, Some(1), 2)]);
        }
        // target 'm' selects B8C0 regardless of the selector.
        let mut h = RecHost::new();
        h.classes.insert(0x41, 0);
        h.classes.insert(b'm', 1);
        h.lut[0x41] = 1;
        h.lut[b'm' as usize & 0x7F] = 16;
        h.mid[1] = b'm';
        h.cb_a[1] = 13;
        h.types.insert(1, 0x41);
        h.headers.insert(
            1,
            Sub56c3a0Header {
                format_word: 0x41,
                width_word: 1 << 16,
                height_word: 1 << 16,
                ..Default::default()
            },
        );
        let dst = sub_56c3a0_upgrade(&mut h, Sub56c3a0Token(1), b'm', true, true);
        assert_eq!(h.palops, vec![(Sub56c3a0PaletteOp::B8C0, 13, 2)]);
        assert_eq!(dst, Sub56c3a0Token(2));
    }

    #[test]
    fn retail_align_upgrade71_sub_56c3a0_packed_copy_free_limit_return() {
        let mut h = RecHost::new();
        // packed 0x80 source: LUT[1]=2, 4x3 -> copy 2*4*3+20=44 bytes, unshp -> token 3.
        h.types.insert(1, 0x81);
        h.headers.insert(
            1,
            Sub56c3a0Header {
                format_word: 0x81,
                width_word: 4 << 16,
                height_word: 3 << 16,
                ..Default::default()
            },
        );
        h.unshp_map.insert(2, 3);
        h.types.insert(3, 0x41);
        h.headers.insert(
            3,
            Sub56c3a0Header {
                format_word: 0x41,
                width_word: 2 << 16,
                height_word: 1 << 16,
                ..Default::default()
            },
        );
        h.strides.insert(1, 4);
        h.strides.insert(3, 4);
        h.classes.insert(0x41, 0);
        h.classes.insert(0x43, 0);
        h.classes.insert(0x5A, 1);
        h.lut[1] = 2;
        h.lut[0x41] = 1;
        h.lut[0x43] = 4;
        h.mid[1] = 0x43;
        h.cb_a[1] = 55;
        let dst = sub_56c3a0_upgrade(&mut h, Sub56c3a0Token(1), 0x5A, true, false);
        assert_eq!(dst, Sub56c3a0Token(13));
        assert_eq!(h.unshp_log, vec![(2, 3)]);
        assert_eq!(h.copies, vec![(1, 2, 44)]);
        assert_eq!(h.allocs[0], (2, b"packed".to_vec(), 44));
        assert_eq!(h.allocs.len(), 11); // packed + 10 destinations
        assert_eq!(h.allocs[1], (4, b"1to4".to_vec(), 21));
        assert_eq!(h.allocs[2], (5, b"4to4".to_vec(), 21));
        assert_eq!(h.allocs[10].0, 13);
        assert_eq!(h.frees, vec![2, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
        assert_eq!(h.rows.len(), 10);
        assert!(h
            .rows
            .iter()
            .all(|r| r.0 == 55 && r.5 == 2 && r.2 == 16 && r.4 == 16));
        assert!(h.magics.iter().all(|m| m.1 == 17 && m.2 == 0x5048_5343));
    }

    struct BitW {
        bits: Vec<u8>,
    }
    impl BitW {
        fn new() -> Self {
            Self { bits: Vec::new() }
        }
        fn bit(&mut self, b: u32) {
            self.bits.push((b & 1) as u8);
        }
        fn push(&mut self, v: u32, n: usize) {
            for i in (0..n).rev() {
                self.bit((v >> i) & 1);
            }
        }
        fn universal(&mut self, raw: u32) {
            if raw < 8 {
                self.push(raw, 3);
                return;
            }
            let k = 31 - raw.leading_zeros();
            let z = k - 2;
            for _ in 0..z {
                self.bit(0);
            }
            self.bit(1);
            self.push(raw - (1u32 << k), k as usize);
        }
        fn bytes(&self) -> Vec<u8> {
            let mut out = vec![0u8; (self.bits.len() + 7) / 8];
            for (i, b) in self.bits.iter().enumerate() {
                if *b != 0 {
                    out[i >> 3] |= 0x80 >> (i & 7);
                }
            }
            out
        }
    }
    fn codes_for(counts: &[i32; 33], symbols: &[u8]) -> HashMap<u8, (u32, usize)> {
        let mut map = HashMap::new();
        let mut next = 0i32;
        let mut si = 0usize;
        for l in 1..=32 {
            let first = next.wrapping_mul(2);
            for j in 0..counts[l] {
                if let Some(&sym) = symbols.get(si) {
                    map.insert(sym, ((first + j) as u32, l));
                }
                si += 1;
            }
            next = first + counts[l];
        }
        map
    }
    fn write_table(bw: &mut BitW, special: u8, counts: &[i32; 33], symbols: &[u8]) {
        bw.push(special as u32, 8);
        let max_len = (1..=32).rev().find(|&l| counts[l] != 0).unwrap_or(0);
        let mut next = 0i32;
        for l in 1..=max_len {
            let doubled = next.wrapping_mul(2);
            let cnt = counts[l];
            let after = doubled + cnt;
            let fc = if cnt != 0 {
                after.wrapping_shl((16 - l) as u32) & 0xFFFF
            } else {
                0
            };
            bw.universal((cnt + 4) as u32);
            next = after;
            if cnt != 0 && fc == 0 {
                break;
            }
        }
        let mut scan = 0usize;
        for &sym in symbols {
            assert!(sym as usize >= scan);
            let need = sym as usize - scan + 1;
            bw.universal(need as u32 + 3);
            scan = sym as usize + 1;
        }
    }
    fn emit(bw: &mut BitW, map: &HashMap<u8, (u32, usize)>, sym: u8) {
        let &(code, len) = map.get(&sym).expect("symbol missing from table");
        bw.push(code, len);
    }
    fn short_stream(tag: u16, len: usize, body: &[u8]) -> Vec<u8> {
        let mut v = vec![
            (tag >> 8) as u8,
            tag as u8,
            (len >> 16) as u8,
            (len >> 8) as u8,
            len as u8,
        ];
        v.extend_from_slice(body);
        v
    }
    fn long_stream(tag: u16, len: usize, body: &[u8]) -> Vec<u8> {
        let mut v = vec![
            (tag >> 8) as u8,
            tag as u8,
            0xA5,
            0x5A,
            0xC3,
            (len >> 16) as u8,
            (len >> 8) as u8,
            len as u8,
        ];
        v.extend_from_slice(body);
        v
    }
    fn tbl4() -> ([i32; 33], Vec<u8>) {
        let mut c = [0i32; 33];
        c[2] = 4;
        (c, vec![0x41, 0x42, 0x43, 0x7F])
    }
    fn literal_program(bw: &mut BitW, special: u8, counts: &[i32; 33], syms: &[u8], lits: &[u8]) {
        write_table(bw, special, counts, syms);
        let map = codes_for(counts, syms);
        for &s in lits {
            emit(bw, &map, s);
        }
        emit(bw, &map, special);
        bw.universal(4);
        bw.bit(1);
    }

    #[test]
    fn retail_align_upgrade71_sub_57ce90_literals_run_tail_and_prefix() {
        let (counts, syms) = tbl4();
        let mut bw = BitW::new();
        literal_program(&mut bw, 0x7F, &counts, &syms, &[0x41, 0x42, 0x43]);
        let src = short_stream(0x1234, 3, &bw.bytes());
        let mut dst = vec![0u8; 3];
        assert_eq!(sub_57ce90_upgrade(Some(&src), &mut dst, true, None), 3);
        assert_eq!(dst, b"ABC");

        // literal followed by run-length copy bytes.
        let map = codes_for(&counts, &syms);
        let mut bw = BitW::new();
        write_table(&mut bw, 0x7F, &counts, &syms);
        emit(&mut bw, &map, b'A');
        emit(&mut bw, &map, 0x7F);
        bw.universal(7); // length = 7 - 4 = 3 copies of the last byte
        emit(&mut bw, &map, 0x7F);
        bw.universal(4);
        bw.bit(1);
        let src = short_stream(0x1234, 4, &bw.bytes());
        let mut dst = vec![0u8; 4];
        assert_eq!(sub_57ce90_upgrade(Some(&src), &mut dst, true, None), 4);
        assert_eq!(dst, b"AAAA");

        // length-zero escape + control bit 0 emits one raw byte; then literals resume.
        let mut bw = BitW::new();
        write_table(&mut bw, 0x7F, &counts, &syms);
        emit(&mut bw, &map, b'A');
        emit(&mut bw, &map, 0x7F);
        bw.universal(4);
        bw.bit(0);
        bw.push(b'B' as u32, 8);
        emit(&mut bw, &map, b'C');
        emit(&mut bw, &map, 0x7F);
        bw.universal(4);
        bw.bit(1);
        let src = short_stream(0x1234, 3, &bw.bytes());
        let mut dst = vec![0u8; 3];
        sub_57ce90_upgrade(Some(&src), &mut dst, true, None);
        assert_eq!(dst, b"ABC");

        // long header: length lives at bytes 5..7, stream starts at byte 8.
        let mut bw = BitW::new();
        literal_program(&mut bw, 0x7F, &counts, &syms, &[0x41, 0x42, 0x43]);
        let src = long_stream(0x33FB, 3, &bw.bytes());
        let mut dst = vec![0u8; 3];
        assert_eq!(sub_57ce90_upgrade(Some(&src), &mut dst, true, None), 3);
        assert_eq!(dst, b"ABC");

        // 13051 and 13563 post passes.
        for (tag, want) in [
            (0x32FBu16, vec![65u8, 131, 198]),
            (0x34FBu16, vec![65u8, 196, 138]),
        ] {
            let mut bw = BitW::new();
            literal_program(&mut bw, 0x7F, &counts, &syms, &[0x41, 0x42, 0x43]);
            let src = short_stream(tag, 3, &bw.bytes());
            let mut dst = vec![0u8; 3];
            sub_57ce90_upgrade(Some(&src), &mut dst, true, None);
            assert_eq!(dst, want);
        }
        assert_eq!(sub_57ce90_upgrade(None, &mut [0u8; 4], true, None), 0);
    }

    #[test]
    fn retail_align_upgrade71_sub_57ce90_long_codes_and_prebuilt_tables() {
        // Complete tree: 1 code of length 1, 1 of length 2, 128 of length 9.
        let mut counts = [0i32; 33];
        counts[1] = 1;
        counts[2] = 1;
        counts[9] = 128;
        let syms: Vec<u8> = (0u8..130).collect();
        let special = 127u8;
        let map = codes_for(&counts, &syms);
        let mut bw = BitW::new();
        write_table(&mut bw, special, &counts, &syms);
        emit(&mut bw, &map, 2);
        emit(&mut bw, &map, 3);
        emit(&mut bw, &map, special);
        bw.universal(4);
        bw.bit(1);
        let src = short_stream(0x1234, 2, &bw.bytes());
        let mut dst = vec![0u8; 2];
        assert_eq!(sub_57ce90_upgrade(Some(&src), &mut dst, true, None), 2);
        assert_eq!(dst, vec![2, 3]);

        // ECX==0 path uses the caller-provided table; the bitstream starts at
        // byte 5 and has no `special` byte or serialized table header.
        let (c4, s4) = tbl4();
        let tables = sub_57ce90_tables_from_parts(0x7F, &c4, &s4).unwrap();
        let map4 = codes_for(&c4, &s4);
        let mut bw = BitW::new();
        for s in [b'A', b'B', b'C', 0x7F] {
            emit(&mut bw, &map4, s);
        }
        bw.universal(4);
        bw.bit(1);
        let src = short_stream(0x1234, 3, &bw.bytes());
        let mut dst = vec![0u8; 3];
        assert_eq!(
            sub_57ce90_upgrade(Some(&src), &mut dst, false, Some(&tables)),
            3
        );
        assert_eq!(dst, b"ABC");
    }
}
