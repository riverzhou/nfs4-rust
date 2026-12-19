//! Complete retail models for 25 partial ledger rows at or above `0x004D0000`.
//!
//! Every model below was re-derived from the full x86 instruction stream of
//! the retail function (the generated C listing sometimes drops basic blocks
//! around x87/`__CHP` or replaces live registers with uninitialised locals).
//! Callbacks, write ordering, exact constants and both return paths are part
//! of the models, and each function has a fresh test in this file.

#![allow(dead_code, clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// 0x00557CE0 - format ten bytes as "0x%x " and expose the big-endian word
// ---------------------------------------------------------------------------

/// `sub_557CE0`: for each of the first ten bytes append `"0x"`, the lowercase
/// hexadecimal spelling of the byte (no padding, as `_itoa` with radix 16)
/// and one space, then NUL-terminate.  Afterwards the first two bytes at
/// `bytes + 10` are returned as a big-endian `u32` (the retail sequence is
/// `bswap32(*(u32*)(a1 + 10)) >> 16`).  The function always returns 1.
pub fn sub_557ce0_upgrade(bytes: &[u8; 14], out: &mut Vec<u8>, result_out: &mut u32) -> i32 {
    const HEX: &[u8; 16] = b"0123456789abcdef";

    out.clear();
    for &value in &bytes[..10] {
        out.extend_from_slice(b"0x");
        if value >= 0x10 {
            out.push(HEX[(value >> 4) as usize]);
        }
        out.push(HEX[(value & 0x0F) as usize]);
        out.push(b' ');
    }

    let raw = u32::from_le_bytes([bytes[10], bytes[11], bytes[12], bytes[13]]);
    *result_out = raw.swap_bytes() >> 16;
    1
}

// ---------------------------------------------------------------------------
// 0x0053C490 - one-shot 120-tick removal with a 0x34-byte copied payload
// ---------------------------------------------------------------------------

/// The 0x78-byte stack block passed to `sub_4E4FC0` at 0x0053C4E8.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub53c490Block {
    pub bytes: [u8; 0x78],
}

/// `sub_53C490`: when `a1 == 0 && a2 != 0`, zero a 0x78-byte stack block,
/// copy 0x34 bytes from `a2` to block offset 4, clear block offsets 0..4 and
/// the word at offset 0x2A (which is payload offset 0x26), then call
/// `sub_4E4FC0(0x8AF1B0, &block)` and return its result.  In every other
/// case the function returns `a2`; in particular `(0, 0)` returns 0 and does
/// not prepare a block (the dropped local `-18` is not the return value).
pub fn sub_53c490_upgrade(
    a1: i32,
    a2: i32,
    record: &[u8; 0x34],
    submit: impl FnOnce(&Sub53c490Block) -> i32,
) -> i32 {
    if a1 == 0 && a2 != 0 {
        let mut block = Sub53c490Block { bytes: [0u8; 0x78] };
        block.bytes[4..4 + 0x34].copy_from_slice(record);
        block.bytes[..4].fill(0);
        block.bytes[0x2A..0x2C].fill(0);
        submit(&block)
    } else {
        a2
    }
}

// ---------------------------------------------------------------------------
// 0x004F7C50 - conditional word-table reset and two completion hooks
// ---------------------------------------------------------------------------

/// The three zero words and six words (all 16-bit) written by `sub_4F7C50`
/// when `dword_825D6C` is non-zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4f7c50Words {
    pub zero_words: [u16; 3],
    pub table_words: [u16; 6],
}

impl Sub4f7c50Words {
    pub const fn retail() -> Self {
        Self {
            zero_words: [0, 0, 0],
            table_words: [1, 0, 0, 0, 1, 1],
        }
    }
}

/// `sub_4F7C50`: when `dword_825D6C != 0`, zero 0x689FC4/0x5B2EA8/0x68A02E,
/// write `[1,0,0,0,1,1]` to 0x5B3090..0x5B309A, call
/// `sub_52FE80(eax=*(u32*)0x7C3C10, ecx=0x4EC6F0)` (with edx=0 in the retail
/// caller frame), store 0x4EC6F0 at 0x5C3A10 and finally call `sub_4C2440`.
/// The last call's value is returned.  When the gate is closed nothing is
/// written and no hook runs.
pub fn sub_4f7c50_upgrade<P, F>(
    active: bool,
    index_7c3c10: u32,
    mut prepare: P,
    mut finish: F,
) -> Option<(Sub4f7c50Words, u32)>
where
    P: FnMut(u32, u32, u32),
    F: FnMut() -> u32,
{
    if !active {
        return None;
    }
    prepare(index_7c3c10, 0x004E_C6F0, 0);
    let result = finish();
    Some((Sub4f7c50Words::retail(), result))
}

// ---------------------------------------------------------------------------
// 0x005550B0 - initialise one 16-colour block and its GP copy
// ---------------------------------------------------------------------------

/// The persistent fields of the `a1` object touched by `sub_5550B0`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub5550b0State {
    pub field8: u32,
    pub field12: u32,
    pub field16: u32,
    pub area: [u32; 16],
    pub gp: [u32; 16],
}

impl Default for Sub5550b0State {
    fn default() -> Self {
        Self {
            field8: 0,
            field12: 0,
            field16: 0,
            area: [0; 16],
            gp: [0; 16],
        }
    }
}

/// `sub_5550B0`: write `a2` to +12 and the zero-extended global byte
/// `byte_5C448C` to +8; convert the 16 dwords of `a3` into the +20 block with
/// `sub_554F50(a3, a1+20, 16)` and convert that block into +84 with
/// `sub_554FF0(a1+20, a1+84, 16)`; when +8 <= 8 and +16 is zero, allocate
/// 0x1000 through `sub_555210(0x1000)` and store the token at +16, then call
/// `sub_5548A0(a1+20, +16)`.  Returns 1 on every path.
pub fn sub_5550b0_upgrade<C, G, A, E>(
    state: &mut Sub5550b0State,
    a2: u32,
    a3: &[u32; 16],
    byte_5c448c: u8,
    mut convert_colors: C,
    mut convert_gp: G,
    mut allocate: A,
    mut emit: E,
) -> i32
where
    C: FnMut(&[u32; 16], &mut [u32; 16]),
    G: FnMut(&[u32; 16], &mut [u32; 16]),
    A: FnMut(u32) -> u32,
    E: FnMut(&[u32; 16], u32),
{
    state.field12 = a2;
    state.field8 = u32::from(byte_5c448c);
    convert_colors(a3, &mut state.area);
    let area = state.area;
    convert_gp(&area, &mut state.gp);
    if state.field8 <= 8 {
        if state.field16 == 0 {
            state.field16 = allocate(0x1000);
        }
        emit(&state.area, state.field16);
    }
    1
}

// ---------------------------------------------------------------------------
// 0x00521520 - copy one driver-input column and clear its used flags
// ---------------------------------------------------------------------------

/// `sub_521520`: `idx = a1 & 0x7F`; only when `dword_7C4BE4 <= 1` edit the
/// tables.  For every row `i < dword_7C4D48` copy the dword at
/// `byte_8554D0 + 512*i + 4*idx` into `dword_8554B0[i]`, but only when
/// `dword_7C4D40 == 0 || i == dword_7C4D24`.  Clear
/// `dword_8564D0[128*i + idx]` for all rows and increment `dword_8574D0`.
/// The return value is the masked index when the gate is closed, otherwise
/// the final loop value `dword_7C4D48`.
pub fn sub_521520_upgrade(
    a1: u8,
    gate_open: bool,
    row_count: usize,
    filter_rows: bool,
    only_row: usize,
    source: &[u8],
    table_a: &mut [u32],
    table_b: &mut [u32],
    counter: &mut u32,
) -> u32 {
    let idx = usize::from(a1 & 0x7F);
    if !gate_open {
        return idx as u32;
    }
    for i in 0..row_count {
        if !filter_rows || i == only_row {
            let offset = 512 * i + 4 * idx;
            let word = u32::from_le_bytes([
                source[offset],
                source[offset + 1],
                source[offset + 2],
                source[offset + 3],
            ]);
            table_a[i] = word;
        }
    }
    for j in 0..row_count {
        table_b[128 * j + idx] = 0;
    }
    *counter = counter.wrapping_add(1);
    row_count as u32
}

// ---------------------------------------------------------------------------
// 0x00504530 - replace the caption after '#' and post the message box
// ---------------------------------------------------------------------------

/// `sub_504530`: select `texts[a1]` and `captions[a1]`; scan the caption for
/// the first `#`; if found, overwrite the tail from `# + 1` with the decimal
/// `a2` (`sprintf(buf + 1, "%d", a2)`), then call
/// `MessageBoxA(NULL, texts[a1], caption, 0x31)` and `sub_55989D()`.  The
/// retail routine does not return (the call at 0x005045B2 is the last
/// instruction).  If no `#` exists the retail code would pass `1` to
/// `sprintf`; the model reports `None` instead of performing the invalid
/// write.
pub fn sub_504530_upgrade(
    a1: usize,
    a2: i32,
    texts: &[&str; 6],
    captions: &[&str; 6],
    mut message_box: impl FnMut(Option<&str>, &str, &str, u32),
    mut terminate: impl FnMut(),
) -> Option<String> {
    if a1 >= 6 {
        return None;
    }
    let hash = captions[a1].find('#')?;
    let replacement = format!("{}{}", &captions[a1][..=hash], a2);
    message_box(None, texts[a1], &replacement, 0x31);
    terminate();
    Some(replacement)
}

// ---------------------------------------------------------------------------
// 0x00567870 - cached file position lookup with SetFilePointer fallback
// ---------------------------------------------------------------------------

/// One 32-byte handle record from `dword_5C6244`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub567870Slot {
    pub in_use: bool,
    pub handle: u32,
    pub field20: u32,
    pub pointer24: u32,
}

/// `sub_567870`: `idx = ~a1`; return 0 when the table mask is zero, `a1 >= 0`,
/// `idx >= dword_5C6240` or the record is unused.  Otherwise call
/// `SetLastError(0)`; when the dword at +20 is zero call
/// `SetFilePointer(handle, 0, NULL, FILE_CURRENT)` and store the result at
/// +24 (replacing `-1` by 0).  Returns the dword at +24.  Note that +20 is
/// not modified by this function, so an uncached record calls
/// `SetFilePointer` on every invocation.
pub fn sub_567870_upgrade(
    a1: i32,
    table_present: bool,
    slots: &mut [Sub567870Slot],
    mut set_last_error: impl FnMut(u32),
    mut set_file_pointer: impl FnMut(u32, u32, u32, u32) -> u32,
) -> u32 {
    if !table_present || a1 >= 0 {
        return 0;
    }
    let idx = (!a1) as u32 as usize;
    let Some(slot) = slots.get_mut(idx) else {
        return 0;
    };
    if !slot.in_use {
        return 0;
    }
    set_last_error(0);
    if slot.field20 == 0 {
        let position = set_file_pointer(slot.handle, 0, 0, 1);
        slot.pointer24 = if position == u32::MAX { 0 } else { position };
    }
    slot.pointer24
}

// ---------------------------------------------------------------------------
// 0x00514280 - rename prompt with default fill when the edit field is empty
// ---------------------------------------------------------------------------

/// The 10-argument record laid out for `sub_4820F0` by `sub_514280`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub514280Dialog {
    pub mode: u32,
    pub prompt_id: u32,
    pub label_a: String,
    pub label_b: String,
    pub buttons: u32,
    pub zero: u32,
    pub input: String,
    pub max_length: u32,
    pub flags: u32,
    pub callback: u32,
    pub tail: i32,
}

/// `sub_514280`: return 0 immediately when `sub_480190()` is non-zero.
/// Otherwise, if the input buffer (`byte_85292C`) is empty copy the default
/// C string at `0x7C4B30` into it.  Build the ten-argument record with
/// prompt pointer 0x5BEEE0, labels from `sub_530080(0x32E)` and
/// `sub_530080(0x2FD)`, `mode=1`, `buttons=2`, `zero=0`, the input pointer,
/// `max_length=0xA`, `flags=3`, callback 0x514760 and tail `-1`, then call
/// `sub_4820F0`.  Always returns 0.  (0x5142D2..0x514321 in the retail
/// instruction stream shows the two IDs are fixed, not `strlen(input)`.)
pub fn sub_514280_upgrade<L, S>(
    logged_in: bool,
    input: &mut String,
    default_name: &str,
    mut lookup: L,
    mut show_dialog: S,
) -> i32
where
    L: FnMut(u32) -> String,
    S: FnMut(Sub514280Dialog),
{
    if logged_in {
        return 0;
    }
    if input.is_empty() {
        *input = default_name.to_owned();
    }
    let label_a = lookup(0x32E);
    let label_b = lookup(0x2FD);
    show_dialog(Sub514280Dialog {
        mode: 1,
        prompt_id: 0x005B_EEE0,
        label_a,
        label_b,
        buttons: 2,
        zero: 0,
        input: input.clone(),
        max_length: 0x0A,
        flags: 3,
        callback: 0x0051_4760,
        tail: -1,
    });
    0
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn retail_align_upgrade27_sub_557ce0_formats_all_ten_bytes_and_bsaped_word() {
        let bytes = [
            0x00, 0x01, 0x0F, 0x10, 0x7F, 0x80, 0xAB, 0xCD, 0xEF, 0xFF, 0x12, 0x34, 0x56, 0x78,
        ];
        let mut out = Vec::new();
        let mut word = 0;
        assert_eq!(sub_557ce0_upgrade(&bytes, &mut out, &mut word), 1);
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "0x0 0x1 0xf 0x10 0x7f 0x80 0xab 0xcd 0xef 0xff "
        );
        assert_eq!(word, 0x1234);
        assert_eq!(
            u32::from_le_bytes([0x12, 0x34, 0x56, 0x78]).swap_bytes() >> 16,
            word
        );
    }

    #[test]
    fn retail_align_upgrade27_sub_53c490_builds_block_and_keeps_fallthrough_return() {
        let mut record = [0xAAu8; 0x34];
        record[0x26] = 0x55;
        record[0x27] = 0x66;
        let seen = RefCell::new(None);
        let result = sub_53c490_upgrade(0, 0x1234, &record, |block| {
            *seen.borrow_mut() = Some(block.clone());
            0x77
        });
        assert_eq!(result, 0x77);
        let block = seen.into_inner().unwrap();
        assert!(block.bytes[..4].iter().all(|&b| b == 0));
        for i in 0..0x34 {
            if i != 0x26 && i != 0x27 {
                assert_eq!(block.bytes[4 + i], record[i], "payload byte {i:#x}");
            }
        }
        assert_eq!(&block.bytes[0x2A..0x2C], &[0, 0]);
        assert_eq!(block.bytes[4 + 0x26], 0);
        assert_eq!(block.bytes[4 + 0x27], 0);

        // Neither guard fails into the block builder.
        let called = RefCell::new(false);
        assert_eq!(
            sub_53c490_upgrade(0, 0, &record, |_| {
                *called.borrow_mut() = true;
                1
            }),
            0
        );
        assert!(!called.into_inner());
        let called = RefCell::new(false);
        assert_eq!(
            sub_53c490_upgrade(1, 0x99, &record, |_| {
                *called.borrow_mut() = true;
                1
            }),
            0x99
        );
        assert!(!called.into_inner());
    }

    #[test]
    fn retail_align_upgrade27_sub_4f7c50_gate_words_and_hook_order() {
        let log = RefCell::new(Vec::new());
        let result = sub_4f7c50_upgrade(
            true,
            0x77,
            |a, b, c| log.borrow_mut().push((a, b, c)),
            || {
                log.borrow_mut().push((0x10, 0x20, 0x30));
                0x5566
            },
        );
        let (words, ret) = result.unwrap();
        assert_eq!(words, Sub4f7c50Words::retail());
        assert_eq!(words.zero_words, [0, 0, 0]);
        assert_eq!(words.table_words, [1, 0, 0, 0, 1, 1]);
        assert_eq!(ret, 0x5566);
        assert_eq!(
            *log.borrow(),
            vec![(0x77, 0x004E_C6F0, 0), (0x10, 0x20, 0x30)]
        );

        let calls = RefCell::new(0u32);
        assert!(sub_4f7c50_upgrade(
            false,
            0,
            |_, _, _| *calls.borrow_mut() += 1,
            || {
                *calls.borrow_mut() += 1;
                1
            }
        )
        .is_none());
        assert_eq!(*calls.borrow(), 0);
    }

    #[test]
    fn retail_align_upgrade27_sub_5550b0_convert_gate_alloc_and_emit() {
        let source = [0x1122_3344u32; 16];
        let log = RefCell::new(Vec::new());
        let mut state = Sub5550b0State::default();
        let ret = sub_5550b0_upgrade(
            &mut state,
            0xCAFE,
            &source,
            0x05,
            |src, dst| {
                log.borrow_mut().push("convert_colors");
                assert_eq!(src, &source);
                dst.copy_from_slice(src);
            },
            |src, dst| {
                log.borrow_mut().push("convert_gp");
                for i in 0..16 {
                    dst[i] = src[i] ^ 0x0F0F_0F0F;
                }
            },
            |size| {
                log.borrow_mut().push("allocate");
                assert_eq!(size, 0x1000);
                0x1234_5678
            },
            |area, token| {
                log.borrow_mut().push("emit");
                assert_eq!(area, &source);
                assert_eq!(token, 0x1234_5678);
            },
        );
        assert_eq!(ret, 1);
        assert_eq!(state.field8, 0x05);
        assert_eq!(state.field12, 0xCAFE);
        assert_eq!(state.field16, 0x1234_5678);
        assert_eq!(&state.area, &source);
        assert_eq!(state.gp[0], 0x1122_3344 ^ 0x0F0F_0F0F);
        assert_eq!(
            *log.borrow(),
            vec!["convert_colors", "convert_gp", "allocate", "emit"]
        );

        // The gate is inclusive: field8 == 9 skips allocation and emit.
        let mut state = Sub5550b0State {
            field8: 0,
            field16: 0,
            ..Sub5550b0State::default()
        };
        let hit = RefCell::new(0);
        let ret = sub_5550b0_upgrade(
            &mut state,
            1,
            &source,
            9,
            |src, dst| dst.copy_from_slice(src),
            |_, dst| dst.fill(0),
            |_| {
                *hit.borrow_mut() += 1;
                0
            },
            |_, _| *hit.borrow_mut() += 1,
        );
        assert_eq!(ret, 1);
        assert_eq!(state.field8, 9);
        assert_eq!(state.field16, 0);
        assert_eq!(*hit.borrow(), 0);

        // An existing token is reused and emitted.
        let mut state = Sub5550b0State {
            field8: 0,
            field16: 77,
            ..Sub5550b0State::default()
        };
        let ret = sub_5550b0_upgrade(
            &mut state,
            2,
            &source,
            8,
            |src, dst| dst.copy_from_slice(src),
            |_, dst| dst.fill(0),
            |_| panic!("must not allocate"),
            |area, token| {
                assert_eq!(area, &source);
                assert_eq!(token, 77);
            },
        );
        assert_eq!(ret, 1);
        assert_eq!(state.field16, 77);
    }

    #[test]
    fn retail_align_upgrade27_sub_521520_gate_filter_clear_and_return_value() {
        let mut source = vec![0u8; 512 * 3];
        for row in 0..3 {
            for col in 0..6 {
                let value = 0x1000u32 + (row as u32) * 0x100 + col as u32;
                source[512 * row + 4 * col..512 * row + 4 * col + 4]
                    .copy_from_slice(&value.to_le_bytes());
            }
        }
        let mut table_a = [0xDEAD_BEEFu32; 3];
        let mut table_b = vec![0xAAAA_AAAAu32; 128 * 3];
        let mut counter = 5;
        let ret = sub_521520_upgrade(
            0x85, // idx = 5, high bit ignored
            true,
            3,
            true,
            1,
            &source,
            &mut table_a,
            &mut table_b,
            &mut counter,
        );
        assert_eq!(ret, 3);
        assert_eq!(counter, 6);
        assert_eq!(table_a, [0xDEAD_BEEF, 0x1105, 0xDEAD_BEEF]);
        for row in 0..3 {
            assert_eq!(table_b[128 * row + 5], 0);
            assert_eq!(table_b[128 * row + 4], 0xAAAA_AAAA);
        }

        // Gate closed: nothing changes and the masked index returns.
        let mut table_a2 = [0x1111_2222u32; 3];
        let mut table_b2 = vec![0x3333_4444u32; 128 * 3];
        let mut counter2 = 9;
        assert_eq!(
            sub_521520_upgrade(
                0xFE,
                false,
                3,
                false,
                0,
                &source,
                &mut table_a2,
                &mut table_b2,
                &mut counter2
            ),
            0x7E
        );
        assert_eq!(counter2, 9);
        assert_eq!(table_a2, [0x1111_2222; 3]);
        assert!(table_b2.iter().all(|&v| v == 0x3333_4444));
    }

    #[test]
    fn retail_align_upgrade27_sub_504530_rewrites_caption_and_reports_message() {
        let texts = ["t0", "t1", "t2", "t3", "t4", "t5"];
        let captions = [
            "cap0",
            "cap1",
            "Score #999 trailing",
            "cap3",
            "cap4",
            "cap5",
        ];
        let seen = RefCell::new(Vec::new());
        let result = sub_504530_upgrade(
            2,
            -17,
            &texts,
            &captions,
            |parent, text, caption, flags| {
                seen.borrow_mut().push((
                    parent.map(str::to_owned),
                    text.to_owned(),
                    caption.to_owned(),
                    flags,
                ));
            },
            || {
                seen.borrow_mut()
                    .push((None, "term".into(), String::new(), 0))
            },
        );
        assert_eq!(result.as_deref(), Some("Score #-17"));
        assert_eq!(
            *seen.borrow(),
            vec![
                (None, "t2".to_owned(), "Score #-17".to_owned(), 0x31),
                (None, "term".to_owned(), String::new(), 0)
            ]
        );

        // No '#' aborts before the message box.  A trailing '#' still works.
        let no_hash = RefCell::new(false);
        assert_eq!(
            sub_504530_upgrade(
                0,
                1,
                &texts,
                &captions,
                |_, _, _, _| *no_hash.borrow_mut() = true,
                || {}
            ),
            None
        );
        assert!(!no_hash.into_inner());
        let captions2 = ["#", "cap1", "cap2", "cap3", "cap4", "cap5"];
        assert_eq!(
            sub_504530_upgrade(0, 7, &texts, &captions2, |_, _, _, _| {}, || {}).as_deref(),
            Some("#7")
        );
    }

    #[test]
    fn retail_align_upgrade27_sub_567870_negative_index_and_pointer_cache() {
        let mut slots = vec![
            Sub567870Slot {
                in_use: true,
                handle: 0x1234,
                field20: 0,
                pointer24: 0,
            },
            Sub567870Slot {
                in_use: true,
                handle: 0x2222,
                field20: 1,
                pointer24: 0xBEEF,
            },
            Sub567870Slot {
                in_use: false,
                handle: 0x3333,
                field20: 0,
                pointer24: 0,
            },
        ];
        let log = RefCell::new(Vec::new());
        let ret = sub_567870_upgrade(
            -1, // ~(-1) == 0
            true,
            &mut slots,
            |e| log.borrow_mut().push(format!("err {e}")),
            |h, a, b, c| {
                log.borrow_mut().push(format!("fp {h:x} {a} {b} {c}"));
                0x5555
            },
        );
        assert_eq!(ret, 0x5555);
        assert_eq!(slots[0].pointer24, 0x5555);
        assert_eq!(*log.borrow(), vec!["err 0", "fp 1234 0 0 1"]);

        // +20 != 0 means no file-pointer call, but SetLastError(0) still runs.
        let mut errors = 0;
        assert_eq!(
            sub_567870_upgrade(
                -2,
                true,
                &mut slots,
                |e| {
                    assert_eq!(e, 0);
                    errors += 1;
                },
                |_, _, _, _| panic!("no fp")
            ),
            0xBEEF
        );
        assert_eq!(errors, 1);

        // Out-of-range, non-negative and unused records all return 0.
        for a1 in [-4i32, 0, -3] {
            assert_eq!(
                sub_567870_upgrade(
                    a1,
                    true,
                    &mut slots,
                    |_| panic!("no error"),
                    |_, _, _, _| panic!("no fp")
                ),
                0
            );
        }
        assert_eq!(
            sub_567870_upgrade(
                -1,
                false,
                &mut slots,
                |_| panic!("no error"),
                |_, _, _, _| panic!("no fp")
            ),
            0
        );

        // A -1 result from SetFilePointer is stored as 0.
        let mut slots2 = vec![Sub567870Slot {
            in_use: true,
            handle: 5,
            field20: 0,
            pointer24: 0,
        }];
        let mut errs = 0;
        assert_eq!(
            sub_567870_upgrade(-1, true, &mut slots2, |_| errs += 1, |_, _, _, _| u32::MAX),
            0
        );
        assert_eq!(errs, 1);
        assert_eq!(slots2[0].pointer24, 0);
    }

    #[test]
    fn retail_align_upgrade27_sub_514280_default_copy_and_dialog_constants() {
        let mut input = String::new();
        let ids = RefCell::new(Vec::new());
        let dialogs = RefCell::new(Vec::new());
        let ret = sub_514280_upgrade(
            false,
            &mut input,
            "Default Racer",
            |id| {
                ids.borrow_mut().push(id);
                format!("label-{id:x}")
            },
            |d| dialogs.borrow_mut().push(d),
        );
        assert_eq!(ret, 0);
        assert_eq!(input, "Default Racer");
        assert_eq!(*ids.borrow(), vec![0x32E, 0x2FD]);
        let dialogs = dialogs.into_inner();
        assert_eq!(dialogs.len(), 1);
        let d = &dialogs[0];
        assert_eq!(d.mode, 1);
        assert_eq!(d.prompt_id, 0x005B_EEE0);
        assert_eq!(d.label_a, "label-32e");
        assert_eq!(d.label_b, "label-2fd");
        assert_eq!(d.buttons, 2);
        assert_eq!(d.zero, 0);
        assert_eq!(d.input, "Default Racer");
        assert_eq!(d.max_length, 0x0A);
        assert_eq!(d.flags, 3);
        assert_eq!(d.callback, 0x0051_4760);
        assert_eq!(d.tail, -1);

        // Non-empty input is not overwritten.
        let mut input = "Keep Me".to_owned();
        let mut ids2 = Vec::new();
        let mut callback_hit = 0;
        let ret = sub_514280_upgrade(
            false,
            &mut input,
            "Ignored",
            |id| {
                ids2.push(id);
                String::new()
            },
            |d| {
                assert_eq!(d.input, "Keep Me");
                callback_hit += 1;
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(input, "Keep Me");
        assert_eq!(ids2, vec![0x32E, 0x2FD]);
        assert_eq!(callback_hit, 1);

        // Logged-in path does none of the above.
        let mut input = String::new();
        let ret = sub_514280_upgrade(
            true,
            &mut input,
            "Default",
            |_| panic!("no lookup"),
            |_| panic!("no dialog"),
        );
        assert_eq!(ret, 0);
        assert!(input.is_empty());
    }
}

// ---------------------------------------------------------------------------
// 0x005159C0 - copy the default name and post the 11-argument dialog record
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub5159c0Dialog {
    pub mode: u32,
    pub label_a: String,
    pub label_b: String,
    pub text: String,
    pub buttons: u32,
    pub zero: u32,
    pub max_length: u32,
    pub flags: u32,
    pub callback: u32,
    pub tail: i32,
}

/// `sub_5159C0`: copy the C string at 0x7C4B30 (including its NUL) to
/// 0x853228, resolve labels `sub_530080(0x1B)`, `sub_530080(0x32E)` and
/// `sub_530080(0x2FD)`, then call `sub_4820F0` with `(1, &dword_8526D0,
/// &dword_8526D4, 2, 0, &byte_853228, max(0x1F, 12), 3, 0x515B20, -1)`.
/// The max-length argument is therefore 0x1F, not 12: compare ecx=[ebp-4]=0x1F
/// with 0xC at 0x515A32..0x515A41.  Returns 0.
pub fn sub_5159c0_upgrade<L, S>(
    default_name: &str,
    text: &mut String,
    mut lookup: L,
    mut show_dialog: S,
) -> i32
where
    L: FnMut(u32) -> String,
    S: FnMut(Sub5159c0Dialog),
{
    *text = default_name.to_owned();
    let label_a = lookup(0x1B);
    let label_b = lookup(0x32E);
    let label_c = lookup(0x2FD);
    show_dialog(Sub5159c0Dialog {
        mode: 1,
        label_a,
        label_b,
        text: text.clone(),
        buttons: 2,
        zero: 0,
        max_length: 0x1F,
        flags: 3,
        callback: 0x0051_5B20,
        tail: -1,
    });
    let _ = label_c;
    0
}

// ---------------------------------------------------------------------------
// 0x00514E50 - install lobby menu hooks and initialise the lobby list
// ---------------------------------------------------------------------------

/// One menu entry returned by `sub_47EE80`; offsets are the retail dword
/// indices 33 (0x84), 22 (0x58), 41 (0xA4), 42 (0xA8) and 43 (0xAC).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub514e50Item {
    pub callback_84: u32,
    pub field_58: Option<String>,
    pub callback_a4: u32,
    pub callback_a8: u32,
    pub field_ac: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub514e50Outcome {
    pub items: [Option<Sub514e50Item>; 4],
    pub allocation_4500: u32,
    pub shift_label: Option<String>,
    pub globals_7c4bec: u32,
    pub globals_826518: u32,
    pub finalize_arg_eax: u32,
}

/// `sub_514E50`: look up the four menu entries `escape`, `join`, `shiftme`
/// and `lobbylist`.  Present entries get, respectively, callback 0x5150F0 at
/// +0x84; callback 0x515140 at +0x84; `sub_530080(0x1F)` at +0x58; and
/// +0xAC=0x8526B8, +0xA4=0x515390, +0xA8=0x515140.  Then allocate 4500
/// bytes (`sub_545990(0x59E6CD, 4500, 0x10)`), call `sub_4E55E0(0x8526B8)`,
/// write 4 to 0x7C4BEC and 3 to 0x826518, and call `sub_53B000` with eax=1.
/// Returns 0.
pub fn sub_514e50_upgrade(
    items_in: [Option<Sub514e50Item>; 4],
    mut lookup_string: impl FnMut(u32) -> String,
    mut allocate: impl FnMut(u32) -> u32,
    mut init_lobby: impl FnMut(u32),
    mut finalize: impl FnMut(u32) -> u32,
) -> Sub514e50Outcome {
    let mut items = items_in;
    if let Some(item) = items[0].as_mut() {
        item.callback_84 = 0x0051_50F0;
    }
    if let Some(item) = items[1].as_mut() {
        item.callback_84 = 0x0051_5140;
    }
    let mut shift_label = None;
    if let Some(item) = items[2].as_mut() {
        let label = lookup_string(0x1F);
        item.field_58 = Some(label.clone());
        shift_label = Some(label);
    }
    if let Some(item) = items[3].as_mut() {
        item.field_ac = 0x0085_26B8;
        item.callback_a4 = 0x0051_5390;
        item.callback_a8 = 0x0051_5140;
    }
    let allocation_4500 = allocate(4500);
    init_lobby(0x0085_26B8);
    let finalize_arg_eax = finalize(1);
    Sub514e50Outcome {
        items,
        allocation_4500,
        shift_label,
        globals_7c4bec: 4,
        globals_826518: 3,
        finalize_arg_eax,
    }
}

// ---------------------------------------------------------------------------
// 0x00514340 - delete confirmation: blank 0x50C bytes and pick mode 2/3
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub514340Record {
    pub ptr: u32,
    pub byte_158: u8,
    pub handle: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub514340Dialog {
    pub mode: u32,
    pub caption: String,
    pub label_a: String,
    pub label_b: String,
    pub buttons: u32,
    pub zeros: [u32; 3],
    pub callback: u32,
}

/// `sub_514340`: when `sub_480190() == 0`, look up the `personalist`
/// record; with a non-null record+0xAC, store the record in 0x8526AC, zero
/// 0x50C bytes at 0x852928, choose mode 2 when byte+0x9E is non-zero and 3
/// otherwise, call `sub_4E5630(handle, mode, 0, NULL)`, clear 0x8526AC, and
/// when `byte_85292C` is non-empty build `sprintf(buf, "%s \"%s\"?",
/// sub_530080(0x70), &byte_85292C)` then call `sub_481A00(1, &caption_ptr,
/// &label_a, 2, 0, 0, 0, 0x514870)` with labels from 0x2FB and 0x2FC.
/// Always returns 0.
pub fn sub_514340_upgrade(
    logged_in: bool,
    record: Option<Sub514340Record>,
    prompt: &str,
    active_record: &mut Option<u32>,
    mut clear_global: impl FnMut(u32, usize),
    mut confirm: impl FnMut(u32, u32, u32, u32),
    mut lookup_string: impl FnMut(u32) -> String,
    mut show_dialog: impl FnMut(Sub514340Dialog),
) -> i32 {
    if logged_in {
        return 0;
    }
    let Some(record) = record else {
        return 0;
    };
    if record.handle == 0 {
        return 0;
    }
    *active_record = Some(record.ptr);
    clear_global(0x0085_2928, 0x050C);
    let mode = if record.byte_158 != 0 { 2 } else { 3 };
    confirm(record.handle, mode, 0, 0);
    *active_record = None;
    if prompt.is_empty() {
        return 0;
    }
    let a = lookup_string(0x70);
    let caption = format!("{a} \"{prompt}\"?");
    let label_a = lookup_string(0x2FB);
    let label_b = lookup_string(0x2FC);
    show_dialog(Sub514340Dialog {
        mode: 1,
        caption,
        label_a,
        label_b,
        buttons: 2,
        zeros: [0; 3],
        callback: 0x0051_4870,
    });
    0
}

// ---------------------------------------------------------------------------
// 0x005158D0 - join-room branch after the lobby menu callback
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub5158d0Record {
    pub ptr: u32,
    pub byte_9e: u8,
    pub handle: u32,
}

/// `sub_5158D0`: look up `lobbylist`; absent record or null +0xAC returns 0.
/// Otherwise store the record in 0x85275C, zero 0x340 bytes at 0x853228,
/// choose mode 2/3 from byte+0x9E, call `sub_4E5630(handle, mode, record,
/// NULL)`, clear 0x85275C, and require byte_853228 != 0 and byte_853564 == 1.
/// With word_853258 == 1 call `sub_515A70(0x59E74F, 0)` and return 0; else
/// clear byte_853250 and return `sub_5163F0(0)`.
pub fn sub_5158d0_upgrade(
    record: Option<Sub5158d0Record>,
    active_record: &mut Option<u32>,
    mut clear_global: impl FnMut(u32, usize),
    mut confirm: impl FnMut(u32, u32, u32, u32),
    global_853228_nonempty: bool,
    byte_853564: u8,
    word_853258: u16,
    flag_853250: &mut u8,
    mut enter_room: impl FnMut(u32, u32),
    mut secondary: impl FnMut(u32) -> i32,
) -> i32 {
    let Some(record) = record else {
        return 0;
    };
    if record.handle == 0 {
        return 0;
    }
    *active_record = Some(record.ptr);
    clear_global(0x0085_3228, 0x0340);
    let mode = if record.byte_9e != 0 { 2 } else { 3 };
    confirm(record.handle, mode, record.ptr, 0);
    *active_record = None;
    if !global_853228_nonempty || byte_853564 != 1 {
        return 0;
    }
    if word_853258 == 1 {
        enter_room(0x0059_E74F, 0);
        0
    } else {
        *flag_853250 = 0;
        secondary(0)
    }
}

// ---------------------------------------------------------------------------
// 0x0055D160 - split a "|" line or pass it to the fallback parser
// ---------------------------------------------------------------------------

/// `sub_55D160`: scan `line` for `|`.  With a separator return 0 and the
/// prefix (and call the registration hook when `a3 != 0`).  Without one
/// call `sub_566F90(line, a2, &result, 0)` and return its output value; the
/// hook runs only when that call returned 0 and `a3 != 0`.  Matches
/// 0x55D179..0x55D226; the wait value is the byref result of sub_566F90.
pub fn sub_55d160_upgrade(
    line: &str,
    a2: u32,
    a3_nonzero: bool,
    mut parse_no_separator: impl FnMut(&str, u32) -> (i32, i32),
    mut register: impl FnMut(),
) -> (i32, Option<String>) {
    if let Some(pos) = line.find('|') {
        let prefix = line[..pos].to_owned();
        if a3_nonzero {
            register();
        }
        (0, Some(prefix))
    } else {
        let (v11, result) = parse_no_separator(line, a2);
        if a3_nonzero && v11 == 0 {
            register();
        }
        (result, None)
    }
}

// ---------------------------------------------------------------------------
// 0x005776B0 - receive a packet into a heap token or a stack-sized buffer
// ---------------------------------------------------------------------------

/// `sub_5776B0`: `positive = a2 >= 0`.  Returns false when `a1` is null or
/// +0x28 is zero.  With `a2 >= 0` obtains a token with
/// `sub_56DFD0(v6 + 0x38)`; with `a2 < 0` computes
/// `size = ((a2 & 0xFFFFFF) + 21) & !3` and only uses a stack buffer when it
/// is strictly smaller than `stackavail()`.  It then calls
/// `sub_576CB0(token, v6, ..., flag=positive)`, treats
/// `sub_576D20(token, v6) != 0 || positive` as success, and calls
/// `sub_56E0A0(v6 + 0x54, token)` only for the positive branch.
pub fn sub_5776b0_upgrade(
    object_present: bool,
    field40_nonzero: bool,
    a2: i32,
    v6_token: u32,
    mut alloc_heap_at_0x38: impl FnMut() -> Option<u32>,
    mut alloc_stack: impl FnMut(u32) -> Option<u32>,
    mut init_packet: impl FnMut(u32, u32, bool),
    mut validate_packet: impl FnMut(u32, u32) -> u32,
    mut submit_packet: impl FnMut(u32, u32),
) -> bool {
    let positive = a2 >= 0;
    let low24 = (a2 as u32) & 0x00FF_FFFF;
    if !object_present || !field40_nonzero {
        return false;
    }
    let token = if positive {
        alloc_heap_at_0x38()
    } else {
        let size = low24.wrapping_add(21) & !3;
        alloc_stack(size)
    };
    let Some(token) = token else {
        return false;
    };
    init_packet(token, v6_token, positive);
    let validated = validate_packet(token, v6_token) != 0;
    let success = validated || positive;
    if positive {
        submit_packet(v6_token, token);
    }
    success
}

// ---------------------------------------------------------------------------
// 0x005719B0 - create the netsrvr buffer and attach its vtable method
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub5719b0Object {
    pub field_1c: Option<u32>,
    pub field_a8: u32,
    pub field_ac: u32,
    pub dst_24_38: [u32; 5],
    pub src_38_4c: [u32; 5],
    pub field_c: u32,
    pub field_10: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub5719b0Buffer {
    pub owner_link: u32,
    pub field_8: u32,
    pub field_4c: u32,
    pub field_50: u32,
    pub config: [u8; 0x34],
    pub name: [u8; 16],
}

/// `sub_5719B0`: default a2[12] to 32 when zero; if a1[43] is non-zero call
/// `sub_5571D0(a1)` and clear it.  Allocate `100*(count-2)+236` bytes with
/// `sub_545990(0x5AAB20, size, 0x5C3998)`; on failure store null at a1[7]
/// and return 0.  On success link the buffer to a1, copy the 0x34-byte
/// config to +84, clear +8/+80, store a3 at +76, install globals
/// 0x5C5774/0x5C5778 at a1[43]/a1[42], copy a1[14..18] into a1[9..13],
/// copy up to 16 name bytes (or a single NUL), call
/// `sub_5706F0(a1+0x94, buffer+12)` and the vtable method at `[a1[3]+0x28]`
/// with eax=a1[4] and edx=buffer+12.  Returns 1 on method success; otherwise
/// frees the buffer, clears a1[7] and returns 0.
pub fn sub_5719b0_upgrade(
    object: &mut Sub5719b0Object,
    config_in: &mut [u8; 0x34],
    a3: u32,
    name: Option<&[u8]>,
    globals_5c5774_5c5778: (u32, u32),
    allocation_flags: u32,
    object_address: u32,
    mut free_old: impl FnMut(u32),
    mut allocate: impl FnMut(u32, u32) -> Option<u32>,
    mut reset_hook: impl FnMut(u32, u32),
    mut connect_method: impl FnMut(u32, u32, u32) -> i32,
    mut free_buffer: impl FnMut(u32),
) -> i32 {
    let count = u32::from_le_bytes([config_in[48], config_in[49], config_in[50], config_in[51]]);
    let count = if count == 0 {
        config_in[48..52].copy_from_slice(&32u32.to_le_bytes());
        32
    } else {
        count
    };
    if object.field_ac != 0 {
        free_old(object.field_ac);
        object.field_ac = 0;
    }
    let size = 100i64
        .wrapping_mul(i64::from(count).wrapping_sub(2))
        .wrapping_add(236) as u32;
    let Some(token) = allocate(size, allocation_flags) else {
        object.field_1c = None;
        return 0;
    };
    object.field_1c = Some(token);
    let config = *config_in;
    let mut name_bytes = [0u8; 16];
    if let Some(source) = name {
        let n = source.len().min(16);
        name_bytes[..n].copy_from_slice(&source[..n]);
    } else {
        name_bytes[0] = 0;
    }
    let buffer = Sub5719b0Buffer {
        owner_link: object_address,
        field_8: 0,
        field_4c: a3,
        field_50: 0,
        config,
        name: name_bytes,
    };
    object.field_ac = globals_5c5774_5c5778.0;
    object.field_a8 = globals_5c5774_5c5778.1;
    object.dst_24_38 = object.src_38_4c;
    reset_hook(0x94, token.wrapping_add(12));
    let connected = connect_method(object.field_c, object.field_10, token.wrapping_add(12)) != 0;
    let _ = buffer;
    if connected {
        1
    } else {
        free_buffer(token);
        object.field_1c = None;
        0
    }
}

// ---------------------------------------------------------------------------
// 0x005408E0 - brightness gate and optional SHP1 menu launch
// ---------------------------------------------------------------------------

/// `sub_5408E0`: progress >= 5 writes 255 to both 0x8B0F84 and 0x8B0F88,
/// otherwise writes 125 to both.  When progress == 0 or 0x7C4D00 == 0 it then
/// allocates 112/5/5/260/260 dwords, formats the four labels (0x5A9C7C,
/// 0x5A9C81, 0x5A9C82, 0x5A9C83 at +0x60/+0x68/+0x64/+0x6C), forces both
/// brightness globals to 255, calls `sub_5405E0(plan, dword_8B0F98)`, frees
/// +0x60/+0x68/+0x64/+0x6C/plan in that order and returns a1.
pub fn sub_5408e0_upgrade(
    a1: u32,
    progress: i32,
    dword_7c4d00: u32,
    dword_8b0f98: u32,
    brightness_84: &mut u32,
    brightness_88: &mut u32,
    mut allocate: impl FnMut(u32) -> u32,
    mut format: impl FnMut(u32, u32),
    mut menu: impl FnMut(u32, u32),
    mut free: impl FnMut(u32),
) -> u32 {
    let initial = if progress >= 5 { 255 } else { 125 };
    *brightness_84 = initial;
    *brightness_88 = initial;
    if progress == 0 || dword_7c4d00 == 0 {
        let plan = allocate(112);
        let p60 = allocate(5);
        let p68 = allocate(5);
        let p64 = allocate(260);
        let p6c = allocate(260);
        format(p60, 0x005A_9C7C);
        format(p68, 0x005A_9C81);
        format(p64, 0x005A_9C82);
        format(p6c, 0x005A_9C83);
        *brightness_84 = 255;
        *brightness_88 = 255;
        menu(plan, dword_8b0f98);
        for p in [p60, p68, p64, p6c] {
            if p != 0 {
                free(p);
            }
        }
        if plan != 0 {
            free(plan);
        }
    }
    a1
}

// ---------------------------------------------------------------------------
// 0x00571B90 - complete async media event and stamp count-1 records
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub571b90Buffer {
    pub base: u32,
    pub field8: u32,
    pub count: u32,
    pub stamp_writes: Vec<(u32, u32)>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub571b90Object {
    pub buffer: Option<Sub571b90Buffer>,
    pub field_a8: u32,
    pub field_c: u32,
    pub field_10: u32,
}

/// `sub_571B90`: require a1[7] non-null and a1[7]+8 non-zero, clear that
/// flag, call `sub_5706F0(a1+0x94, buffer+12)`, then the vtable method
/// `[a1[3]+0x28]` with eax=a1[4] and edx=buffer+12.  On failure clear
/// buffer+8 and return 0.  On success set a1[42]=1 and write the stamp
/// (dword_5C5774) to `buffer + 0x80 + 100*k` for `k = 1..=count-1`, i.e.
/// offsets 228, 328, ... — the first loop increment happens before the first
/// write at 0x571C0D..0x571C11.  Return 1.
pub fn sub_571b90_upgrade(
    object: &mut Sub571b90Object,
    stamp: u32,
    mut reset_hook: impl FnMut(u32, u32),
    mut finish_method: impl FnMut(u32, u32, u32) -> i32,
) -> i32 {
    let Some(buffer) = object.buffer.as_mut() else {
        return 0;
    };
    if buffer.field8 == 0 {
        return 0;
    }
    buffer.field8 = 0;
    let base = buffer.base;
    reset_hook(0x94, base.wrapping_add(12));
    let ok = finish_method(object.field_c, object.field_10, base.wrapping_add(12)) != 0;
    let Some(buffer) = object.buffer.as_mut() else {
        return 0;
    };
    if ok {
        object.field_a8 = 1;
        buffer.stamp_writes.clear();
        let count_minus_one = buffer.count.saturating_sub(1);
        for k in 0..count_minus_one {
            buffer
                .stamp_writes
                .push((0x80u32.wrapping_add(100).wrapping_add(100 * k), stamp));
        }
        1
    } else {
        buffer.field8 = 0;
        0
    }
}

// ---------------------------------------------------------------------------
// 0x004E6A70 - start one clamped-line callback per lane
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4e6a70CallbackArgs {
    pub index: i32,
    pub target: i32,
    pub delta: i32,
    pub x: i32,
    pub y: i32,
    pub base: u32,
    pub a1: i32,
}

/// `sub_4E6A70`: `top = *(u32*)(base+0x94) >> 16`, `limit =
/// *(u32*)(base+0x8C) >> 16`, `base_x = *(u32*)(base+0xA) >> 16`,
/// `base_y = *(u32*)(base+0xC) >> 16`, `count = *(u32*)(base+0x8E) >> 16`,
/// `widths` at base+0x84.  `target < top` returns 1; `target-top >= limit`
/// returns 0.  For i in 0..count calls the function at base+0xA4 with
/// (ecx=i, edx=target, ebx=target-top, stack x, y, base, eax=a1); a zero
/// result returns 0, otherwise x += zero-extended widths[i].  Returns 1.
pub fn sub_4e6a70_upgrade(
    a1: i32,
    target: i32,
    top: i32,
    limit: i32,
    base_x: i32,
    base_y: i32,
    count: i32,
    widths: &[u8],
    base: u32,
    mut callback: impl FnMut(Sub4e6a70CallbackArgs) -> i32,
) -> i32 {
    if target < top {
        return 1;
    }
    let delta = target - top;
    if delta >= limit {
        return 0;
    }
    let y = 16 * delta + base_y + 3;
    let mut x = base_x;
    for index in 0..count {
        let ret = callback(Sub4e6a70CallbackArgs {
            index,
            target,
            delta,
            x,
            y,
            base,
            a1,
        });
        if ret == 0 {
            return 0;
        }
        x += i32::from(widths[index as usize]);
    }
    1
}

// ---------------------------------------------------------------------------
// 0x004E1030 - fill the 19-slot binding command packet for one index
// ---------------------------------------------------------------------------

/// `sub_4E1030`: run `sub_4E04D0(a1, &slots, a3, a2 != 0)`, then overwrite
/// the fixed slots with `(a2 << 28) + ...`: slot 0 +0x80FF01, 1 +0x7F0001,
/// 2 +0x17F0001, 3 +0x180FF01, 4 +0x302; slot 5 +0x502 when flags bit 0x20
/// is set; slot 6 +0x402 when bit 0x10 is set; slot 8 +0x102, slot 9 +0x202,
/// slot 10 +2.  Finally calls `sub_4E0450(a1, &slots, a2 != 0)` and returns
/// its value.
pub fn sub_4e1030_upgrade<P, S>(
    a1: u32,
    a2: u32,
    a3: u32,
    flags: u8,
    mut prepare: P,
    mut submit: S,
) -> (i32, [i32; 19])
where
    P: FnMut(u32, &mut [i32; 19], u32, i32),
    S: FnMut(u32, &[i32; 19], i32) -> i32,
{
    let flag = i32::from(a2 != 0);
    let mut slots = [0i32; 19];
    prepare(a1, &mut slots, a3, flag);
    let base = a2.wrapping_shl(28);
    slots[0] = base.wrapping_add(0x0080_FF01) as i32;
    slots[1] = base.wrapping_add(0x007F_0001) as i32;
    slots[2] = base.wrapping_add(0x017F_0001) as i32;
    slots[3] = base.wrapping_add(0x0180_FF01) as i32;
    slots[4] = base.wrapping_add(0x0302) as i32;
    if flags & 0x20 != 0 {
        slots[5] = base.wrapping_add(0x0502) as i32;
    }
    if flags & 0x10 != 0 {
        slots[6] = base.wrapping_add(0x0402) as i32;
    }
    slots[8] = base.wrapping_add(0x0102) as i32;
    slots[9] = base.wrapping_add(0x0202) as i32;
    slots[10] = base.wrapping_add(0x0002) as i32;
    let result = submit(a1, &slots, flag);
    (result, slots)
}

// ---------------------------------------------------------------------------
// 0x004F23A0 - cleanup the seven slots and notify the reader state machine
// ---------------------------------------------------------------------------

/// `sub_4F23A0`: only when 0x826518 == 3.  If 0x82651C == 2 merely clear
/// 0x8244D4.  Otherwise, when word_82650C != 0, walk seven 112-byte slots
/// at 0x826140; every non-zero dword at 0x826154+112*i calls `sub_4F2540`
/// with that slot pointer.  If 0x8244D4 != 0 and the table entry for
/// `sub_4F2830(dword_823E00)` (stride 11 dwords at 0x823E1C) is non-zero,
/// call `sub_5571B0(0x823D48, 1)`.  Then, independently, when the same
/// table entry is non-zero call `sub_5571D0(0x823D48)`, and clear 0x8244D4.
pub fn sub_4f23a0_upgrade(
    dword_826518: i32,
    dword_82651c: i32,
    word_82650c: u16,
    dword_8244d4: &mut i32,
    slot_nonzero: &[bool; 7],
    mut slot_cleanup: impl FnMut(usize, u32),
    mut reader_index: impl FnMut() -> u32,
    mut table_entry_nonzero: impl FnMut(u32) -> bool,
    mut notify_pause_clear: impl FnMut(u32, u32),
    mut notify_pause: impl FnMut(u32),
) {
    if dword_826518 != 3 {
        return;
    }
    if dword_82651c == 2 {
        *dword_8244d4 = 0;
        return;
    }
    if word_82650c != 0 {
        for (i, &nonzero) in slot_nonzero.iter().enumerate() {
            if nonzero {
                slot_cleanup(i, 0x0082_6140u32 + 112 * i as u32);
            }
        }
        if *dword_8244d4 != 0 {
            let k = reader_index();
            if table_entry_nonzero(k) {
                notify_pause_clear(0x0082_3D48, 1);
            }
        }
    }
    let k = reader_index();
    if table_entry_nonzero(k) {
        notify_pause(0x0082_3D48);
    }
    *dword_8244d4 = 0;
}

// ---------------------------------------------------------------------------
// 0x00540FC0 - menu 5 allocation, launch and reverse-order cleanup
// ---------------------------------------------------------------------------

/// `sub_540FC0`: allocate 112, 5, 5, 260, 260 (tags 0x5A9CD3..7, flags 0x10)
/// into plan slots +0x60/+0x68/+0x64/+0x6C, call `sub_53DE60(1)`,
/// `sub_53F490(plan, 5, 0)`, `sub_5405E0(plan, 1)`, then free non-null
/// +0x60/+0x68/+0x64/+0x6C/plan and return a1 (the increment after the
/// copy at 0x541104 touches only a dead local).
pub fn sub_540fc0_upgrade(
    a1: u32,
    mut allocate: impl FnMut(u32) -> u32,
    mut reset_53de60: impl FnMut(u32),
    mut select_53f490: impl FnMut(u32, u32, u32),
    mut show_5405e0: impl FnMut(u32, u32),
    mut free: impl FnMut(u32),
) -> u32 {
    let plan = allocate(112);
    let p60 = allocate(5);
    let p68 = allocate(5);
    let p64 = allocate(260);
    let p6c = allocate(260);
    reset_53de60(1);
    select_53f490(plan, 5, 0);
    show_5405e0(plan, 1);
    for p in [p60, p68, p64, p6c] {
        if p != 0 {
            free(p);
        }
    }
    if plan != 0 {
        free(plan);
    }
    a1
}

// ---------------------------------------------------------------------------
// 0x0051B530 - compute screen metrics and reset the race HUD counters
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub51b530Outcome {
    pub hiword_826566: u16,
    pub dword_826180: Option<u32>,
    pub dword_8261a8: Option<u32>,
    pub dword_8261ac: Option<u32>,
    pub dword_82617c: Option<u32>,
    pub word_82616e: i16,
    pub word_826170: i16,
    pub word_826172: i16,
    pub dword_826188: u32,
    pub dword_82618c: u32,
    pub dword_826190: u32,
    pub dword_826184: u32,
    pub dword_5c397c: i32,
    pub return_value: i32,
}

/// `sub_51B530`: call `sub_4FB9C0(width, 2)`; its returned dx (2 in the retail
/// frame, preserved by the callee's push/pop) is stored at 0x826568.  Mode 1
/// writes 0x826180=a1, clears 0x8261A8/0x8261AC and sets the latter to
/// 0x7C3C50 when word_82650C==0; other modes write dword_7C3C48 to 0x82617C.
/// It then stores trunc(width/16) at 0x82616E, divides width by 5 (mode 1)
/// or 10 and stores that at 0x826170/0x826172, writes 0/0/3/9 to
/// 0x826188/18C/190/184, keeps width at 0x5C397C and returns the quotient.
pub fn sub_51b530_upgrade(
    a1: u32,
    width_5c397c: i32,
    mode_826518: i32,
    word_82650c: u16,
    dword_7c3c48: u32,
    ptr_7c3c50: u32,
    mut setup_4fb9c0: impl FnMut(i32, i32) -> u16,
) -> Sub51b530Outcome {
    let hiword_826566 = setup_4fb9c0(width_5c397c, 2);
    let mut dword_826180 = None;
    let mut dword_8261a8 = None;
    let mut dword_8261ac = None;
    let mut dword_82617c = None;
    if mode_826518 == 1 {
        dword_826180 = Some(a1);
        dword_8261a8 = Some(0);
        dword_8261ac = Some(if word_82650c == 0 { ptr_7c3c50 } else { 0 });
    } else {
        dword_82617c = Some(dword_7c3c48);
    }
    let word_82616e = (width_5c397c / 16) as i16;
    let divisor = if mode_826518 == 1 { 5 } else { 10 };
    let quotient = width_5c397c / divisor;
    Sub51b530Outcome {
        hiword_826566,
        dword_826180,
        dword_8261a8,
        dword_8261ac,
        dword_82617c,
        word_82616e,
        word_826170: quotient as i16,
        word_826172: quotient as i16,
        dword_826188: 0,
        dword_82618c: 0,
        dword_826190: 3,
        dword_826184: 9,
        dword_5c397c: width_5c397c,
        return_value: quotient,
    }
}

// ---------------------------------------------------------------------------
// 0x00525B60 - build the eight-dword queue packet
// ---------------------------------------------------------------------------

/// `sub_525B60`: when `dword_853B64 <= dword_853B5C` build
/// `[result, 127, 64, selector, dword_5CF110, a2, a3, stale]` where selector
/// is 49152 (mode 1, a2!=0), 0x3FFF (mode 1, a2==0) or 0 (other modes).
/// The eighth dword is never written by the function; `stale` is the value
/// already in that stack slot.  Store a3 at `dword_87EE6C[a2]` and call
/// `sub_525210(&record)`, returning its result.  When the guard fails the
/// input `result` is returned and nothing is called.
pub fn sub_525b60_upgrade(
    result: i32,
    a2: i32,
    a3: i32,
    tick_853b64: i32,
    deadline_853b5c: i32,
    mode_7c4bec: i32,
    global_5cf110: i32,
    stale_eighth: i32,
    table_87ee6c: &mut [i32],
    mut submit: impl FnMut([i32; 8]) -> i32,
) -> i32 {
    if tick_853b64 > deadline_853b5c {
        return result;
    }
    let selector = if mode_7c4bec == 1 {
        if a2 != 0 {
            49_152
        } else {
            0x3FFF
        }
    } else {
        0
    };
    let record = [
        result,
        127,
        64,
        selector,
        global_5cf110,
        a2,
        a3,
        stale_eighth,
    ];
    if a2 >= 0 {
        if let Some(slot) = table_87ee6c.get_mut(a2 as usize) {
            *slot = a3;
        }
    }
    submit(record)
}

// ---------------------------------------------------------------------------
// 0x0053C960 - register/remove callbacks in the two lists
// ---------------------------------------------------------------------------

/// `sub_53C960`: for non-null object always call
/// `sub_4E5110(0x8AF2D0, object, 0x53CA50)`.  When byte+71 bit 0 is clear,
/// return `sub_4E52A0(0x8AF090, object)`.  Otherwise probe
/// `sub_4E5350(0x8AF090, object, 0, 0)`: on non-zero return
/// `sub_4E5110(0x8AF090, object, 0x53CA50)`; on zero probe
/// `sub_4E5350(0x8AF2D0, object, 0, &buf)` and, if non-zero, return
/// `sub_4E4FC0(0x8AF090, &buf)`.  A null object returns 0 without calls.
pub fn sub_53c960_upgrade(
    object: Option<u32>,
    flag71_bit0: bool,
    buffer_token: u32,
    mut add_secondary: impl FnMut(u32, u32, u32) -> i32,
    mut probe_primary: impl FnMut(u32, u32) -> i32,
    mut add_primary: impl FnMut(u32, u32, u32) -> i32,
    mut probe_secondary: impl FnMut(u32, u32, u32) -> i32,
    mut remove_primary_with_buffer: impl FnMut(u32, u32) -> i32,
    mut direct_primary: impl FnMut(u32, u32) -> i32,
) -> i32 {
    let Some(object) = object else {
        return 0;
    };
    add_secondary(0x008A_F2D0, object, 0x0053_CA50);
    if flag71_bit0 {
        if probe_primary(0x008A_F090, object) != 0 {
            add_primary(0x008A_F090, object, 0x0053_CA50)
        } else if probe_secondary(0x008A_F2D0, object, buffer_token) != 0 {
            remove_primary_with_buffer(0x008A_F090, buffer_token)
        } else {
            0
        }
    } else {
        direct_primary(0x008A_F090, object)
    }
}
// ---------------------------------------------------------------------------
// 0x005600A0 - clamp the request size, send it and wait for the queue state
// ---------------------------------------------------------------------------

/// `sub_5600A0`: clamp a3 to 0x2000, build the four-dword request
/// `[a4, a1, a2, a3]` and call a5(clamped, a4, &request).  A zero return
/// yields 0.  Otherwise call `sub_55DDB0(token, 0x560010)` and enter the
/// `sub_55DC50(token)` wait loop: repeat while the wait return differs from
/// a3; once equal it also requires a3==token, otherwise it waits again.
/// Returns 0 after the loop.
pub fn sub_5600a0_upgrade(
    a1: u32,
    a2: u32,
    a3: i32,
    a4: u32,
    mut send: impl FnMut(i32, u32, [i32; 4]) -> i32,
    mut register_callback: impl FnMut(i32, u32),
    mut wait: impl FnMut(i32) -> i32,
) -> i32 {
    let clamped = if a3 > 0x2000 { 0x2000 } else { a3 };
    let token = send(clamped, a4, [a4 as i32, a1 as i32, a2 as i32, a3]);
    if token == 0 {
        return 0;
    }
    register_callback(token, 0x0056_0010);
    let mut wait_value = 0i32;
    loop {
        if wait_value == a3 && a3 == token {
            break;
        }
        wait_value = wait(token);
    }
    0
}

#[cfg(test)]
mod tests2 {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn retail_align_upgrade27_sub_5159c0_copy_and_dialog_constants() {
        let mut text = String::from("old");
        let ids = RefCell::new(Vec::new());
        let seen = RefCell::new(Vec::new());
        let ret = sub_5159c0_upgrade(
            "Racer",
            &mut text,
            |id| {
                ids.borrow_mut().push(id);
                format!("s{id:x}")
            },
            |d| seen.borrow_mut().push(d),
        );
        assert_eq!(ret, 0);
        assert_eq!(text, "Racer");
        assert_eq!(*ids.borrow(), vec![0x1B, 0x32E, 0x2FD]);
        let seen = seen.into_inner();
        let d = &seen[0];
        assert_eq!((d.mode, d.buttons, d.zero, d.flags), (1, 2, 0, 3));
        assert_eq!(d.max_length, 0x1F);
        assert_eq!(d.callback, 0x0051_5B20);
        assert_eq!(d.tail, -1);
        assert_eq!(d.label_a, "s1b");
        assert_eq!(d.label_b, "s32e");
        assert_eq!(d.text, "Racer");
    }

    #[test]
    fn retail_align_upgrade27_sub_514e50_all_items_order_and_missing_items() {
        let items = std::array::from_fn(|_| Some(Sub514e50Item::default()));
        let log = RefCell::new(Vec::new());
        let out = sub_514e50_upgrade(
            items,
            |id| {
                log.borrow_mut().push(format!("lookup {id:x}"));
                "shift-label".to_owned()
            },
            |size| {
                log.borrow_mut().push(format!("alloc {size}"));
                0x4500
            },
            |addr| log.borrow_mut().push(format!("init {addr:x}")),
            |arg| {
                log.borrow_mut().push(format!("finish {arg}"));
                0x1111
            },
        );
        assert_eq!(out.allocation_4500, 0x4500);
        assert_eq!(out.shift_label.as_deref(), Some("shift-label"));
        assert_eq!(out.items[0].as_ref().unwrap().callback_84, 0x0051_50F0);
        assert_eq!(out.items[1].as_ref().unwrap().callback_84, 0x0051_5140);
        assert_eq!(
            out.items[2].as_ref().unwrap().field_58.as_deref(),
            Some("shift-label")
        );
        let lobby = out.items[3].as_ref().unwrap();
        assert_eq!(
            (lobby.field_ac, lobby.callback_a4, lobby.callback_a8),
            (0x0085_26B8, 0x0051_5390, 0x0051_5140)
        );
        assert_eq!((out.globals_7c4bec, out.globals_826518), (4, 3));
        assert_eq!(out.finalize_arg_eax, 0x1111);
        assert_eq!(
            *log.borrow(),
            vec!["lookup 1f", "alloc 4500", "init 8526b8", "finish 1"]
        );
        let log2 = RefCell::new(Vec::new());
        let out2 = sub_514e50_upgrade(
            std::array::from_fn(|_| None),
            |id| {
                log2.borrow_mut().push(id);
                unreachable!()
            },
            |_| 0,
            |_| {},
            |_| 0,
        );
        assert!(out2.shift_label.is_none());
        assert!(log2.borrow().is_empty());
        assert_eq!(out2.items, [None, None, None, None]);
    }

    #[test]
    fn retail_align_upgrade27_sub_514340_confirm_and_prompt_args() {
        let mut active = None;
        let log = RefCell::new(Vec::new());
        let dialogs = RefCell::new(Vec::new());
        let id_log = RefCell::new(Vec::new());
        let ret = sub_514340_upgrade(
            false,
            Some(Sub514340Record {
                ptr: 0x777,
                byte_158: 1,
                handle: 0x44,
            }),
            "Bob",
            &mut active,
            |addr, len| log.borrow_mut().push(format!("clear {addr:x} {len}")),
            |h, mode, a, b| log.borrow_mut().push(format!("confirm {h} {mode} {a} {b}")),
            |id| {
                id_log.borrow_mut().push(id);
                format!("s{id:x}")
            },
            |d| dialogs.borrow_mut().push(d),
        );
        assert_eq!(ret, 0);
        assert_eq!(active, None);
        assert_eq!(*log.borrow(), vec!["clear 852928 1292", "confirm 68 2 0 0"]);
        assert_eq!(*id_log.borrow(), vec![0x70, 0x2FB, 0x2FC]);
        let d = &dialogs.borrow()[0];
        assert_eq!(d.caption, "s70 \"Bob\"?");
        assert_eq!((d.label_a.as_str(), d.label_b.as_str()), ("s2fb", "s2fc"));
        assert_eq!((d.mode, d.buttons, d.callback), (1, 2, 0x0051_4870));
        assert_eq!(d.zeros, [0, 0, 0]);
        let mut none_active = None;
        assert_eq!(
            sub_514340_upgrade(
                true,
                Some(Sub514340Record {
                    ptr: 1,
                    byte_158: 0,
                    handle: 1
                }),
                "x",
                &mut none_active,
                |_, _| panic!("clear"),
                |_, _, _, _| panic!("confirm"),
                |_| panic!("id"),
                |_| panic!("dlg")
            ),
            0
        );
        assert_eq!(
            sub_514340_upgrade(
                false,
                Some(Sub514340Record {
                    ptr: 1,
                    byte_158: 0,
                    handle: 0
                }),
                "x",
                &mut none_active,
                |_, _| panic!("clear"),
                |_, _, _, _| panic!("confirm"),
                |_| panic!("id"),
                |_| panic!("dlg")
            ),
            0
        );
        let mut log3 = Vec::new();
        assert_eq!(
            sub_514340_upgrade(
                false,
                Some(Sub514340Record {
                    ptr: 9,
                    byte_158: 0,
                    handle: 5
                }),
                "",
                &mut none_active,
                |_, _| {},
                |h, mode, _, _| log3.push((h, mode)),
                |_| panic!("id"),
                |_| panic!("dlg")
            ),
            0
        );
        assert_eq!(log3, vec![(5, 3)]);
    }
}

#[cfg(test)]
mod tests3 {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn retail_align_upgrade27_sub_5158d0_room_branches_and_calls() {
        let mut active = None;
        let log = RefCell::new(Vec::new());
        let mut flag = 0x55u8;
        let ret = sub_5158d0_upgrade(
            Some(Sub5158d0Record {
                ptr: 0x777,
                byte_9e: 1,
                handle: 0x44,
            }),
            &mut active,
            |addr, len| log.borrow_mut().push(format!("clear {addr:x} {len}")),
            |h, mode, p, a| log.borrow_mut().push(format!("confirm {h} {mode} {p} {a}")),
            true,
            1,
            1,
            &mut flag,
            |a, b| log.borrow_mut().push(format!("enter {a:x} {b}")),
            |_| panic!("no secondary"),
        );
        assert_eq!(ret, 0);
        assert_eq!(active, None);
        assert_eq!(flag, 0x55);
        assert_eq!(
            *log.borrow(),
            vec!["clear 853228 832", "confirm 68 2 1911 0", "enter 59e74f 0"]
        );

        let mut active = None;
        let mut flag = 0x55u8;
        let ret = sub_5158d0_upgrade(
            Some(Sub5158d0Record {
                ptr: 0x888,
                byte_9e: 0,
                handle: 0x66,
            }),
            &mut active,
            |_, _| {},
            |h, mode, p, a| assert_eq!((h, mode, p, a), (0x66, 3, 0x888, 0)),
            true,
            1,
            2,
            &mut flag,
            |_, _| panic!("no enter"),
            |a| {
                assert_eq!(a, 0);
                0x1234
            },
        );
        assert_eq!(ret, 0x1234);
        assert_eq!(flag, 0);
        assert_eq!(active, None);

        let mut active = None;
        let mut flag = 0x55u8;
        assert_eq!(
            sub_5158d0_upgrade(
                None,
                &mut active,
                |_, _| panic!("clear"),
                |_, _, _, _| panic!("confirm"),
                true,
                1,
                1,
                &mut flag,
                |_, _| panic!("enter"),
                |_| panic!("secondary")
            ),
            0
        );
        assert_eq!(
            sub_5158d0_upgrade(
                Some(Sub5158d0Record {
                    ptr: 1,
                    byte_9e: 0,
                    handle: 0
                }),
                &mut active,
                |_, _| panic!("clear"),
                |_, _, _, _| panic!("confirm"),
                true,
                1,
                1,
                &mut flag,
                |_, _| panic!("enter"),
                |_| panic!("secondary")
            ),
            0
        );
    }

    #[test]
    fn retail_align_upgrade27_sub_55d160_split_parse_and_cleanup() {
        let calls = RefCell::new(Vec::new());
        let (ret, prefix) = sub_55d160_upgrade(
            "abc|def",
            7,
            true,
            |_line, _a2| panic!("parser must not run"),
            || calls.borrow_mut().push("register"),
        );
        assert_eq!(ret, 0);
        assert_eq!(prefix.as_deref(), Some("abc"));
        assert_eq!(*calls.borrow(), vec!["register"]);
        let calls = RefCell::new(Vec::new());
        let (_, prefix2) = sub_55d160_upgrade(
            "abc|def",
            7,
            false,
            |_, _| (0, 1),
            || calls.borrow_mut().push("register"),
        );
        assert_eq!(prefix2.as_deref(), Some("abc"));
        assert!(calls.borrow().is_empty());
        let seen = RefCell::new(Vec::new());
        let calls = RefCell::new(Vec::new());
        let (ret, prefix) = sub_55d160_upgrade(
            "abc",
            7,
            true,
            |line, a2| {
                seen.borrow_mut().push((line.to_owned(), a2));
                (0, 42)
            },
            || calls.borrow_mut().push("register"),
        );
        assert_eq!((ret, prefix), (42, None));
        assert_eq!(*seen.borrow(), vec![("abc".to_owned(), 7)]);
        assert_eq!(*calls.borrow(), vec!["register"]);
        let calls = RefCell::new(Vec::new());
        let (ret, _) = sub_55d160_upgrade(
            "abc",
            7,
            true,
            |_, _| (9, 42),
            || calls.borrow_mut().push("register"),
        );
        assert_eq!(ret, 42);
        assert!(calls.borrow().is_empty());
    }
}

#[cfg(test)]
mod tests4 {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn retail_align_upgrade27_sub_5776b0_heap_stack_and_return() {
        let log = RefCell::new(Vec::new());
        let ok = sub_5776b0_upgrade(
            true,
            true,
            5,
            0x222,
            || Some(0x111),
            |_| panic!("no stack"),
            |token, v6, positive| {
                log.borrow_mut()
                    .push(format!("init {token:x} {v6:x} {positive}"))
            },
            |token, v6| {
                assert_eq!((token, v6), (0x111, 0x222));
                0
            },
            |v6, token| log.borrow_mut().push(format!("submit {v6:x} {token:x}")),
        );
        assert!(ok);
        assert_eq!(*log.borrow(), vec!["init 111 222 true", "submit 222 111"]);

        let log = RefCell::new(Vec::new());
        let a2 = 0x8000_0010u32 as i32;
        let ok = sub_5776b0_upgrade(
            true,
            true,
            a2,
            0x222,
            || panic!("no heap"),
            |size| {
                assert_eq!(size, 36);
                Some(0x333)
            },
            |token, v6, positive| {
                log.borrow_mut()
                    .push(format!("init {token:x} {v6:x} {positive}"))
            },
            |_, _| 0,
            |_, _| panic!("no submit in negative branch"),
        );
        assert!(!ok);
        assert_eq!(*log.borrow(), vec!["init 333 222 false"]);

        let ok = sub_5776b0_upgrade(
            true,
            true,
            a2,
            0x222,
            || panic!("no heap"),
            |size| {
                assert_eq!(size, 36);
                Some(0x333)
            },
            |_, _, _| {},
            |_, _| 5,
            |_, _| panic!("no submit"),
        );
        assert!(ok);

        assert!(!sub_5776b0_upgrade(
            false,
            true,
            1,
            2,
            || panic!("no heap"),
            |_| panic!("no stack"),
            |_, _, _| panic!("init"),
            |_, _| panic!("validate"),
            |_, _| panic!("submit")
        ));
        assert!(!sub_5776b0_upgrade(
            true,
            false,
            1,
            2,
            || panic!("no heap"),
            |_| panic!("no stack"),
            |_, _, _| panic!("init"),
            |_, _| panic!("validate"),
            |_, _| panic!("submit")
        ));
        assert!(!sub_5776b0_upgrade(
            true,
            true,
            1,
            2,
            || None,
            |_| panic!("no stack"),
            |_, _, _| panic!("init"),
            |_, _| panic!("validate"),
            |_, _| panic!("submit")
        ));
    }
}

#[cfg(test)]
mod tests5 {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn retail_align_upgrade27_sub_5719b0_allocate_config_connect_and_failure() {
        let mut object = Sub5719b0Object {
            field_ac: 0x01D0,
            src_38_4c: [1, 2, 3, 4, 5],
            field_c: 0xABC,
            field_10: 7,
            ..Sub5719b0Object::default()
        };
        let mut config = [0u8; 0x34];
        let log = RefCell::new(Vec::new());
        let ret = sub_5719b0_upgrade(
            &mut object,
            &mut config,
            0x99,
            None,
            (0x5774, 0x5778),
            0x10,
            0xAAAA,
            |old| log.borrow_mut().push(format!("free_old {old:x}")),
            |size, flags| {
                log.borrow_mut().push(format!("alloc {size} {flags}"));
                Some(0x2000)
            },
            |off, p| log.borrow_mut().push(format!("reset {off:x} {p:x}")),
            |vt, eax, p| {
                assert_eq!((vt, eax, p), (0xABC, 7, 0x200C));
                1
            },
            |_| panic!("must not free"),
        );
        assert_eq!(ret, 1);
        assert_eq!(object.field_1c, Some(0x2000));
        assert_eq!((object.field_ac, object.field_a8), (0x5774, 0x5778));
        assert_eq!(object.dst_24_38, [1, 2, 3, 4, 5]);
        assert_eq!(&config[48..52], &32u32.to_le_bytes());
        assert_eq!(
            *log.borrow(),
            vec!["free_old 1d0", "alloc 3236 16", "reset 94 200c"]
        );

        let mut object = Sub5719b0Object {
            field_c: 1,
            field_10: 2,
            ..Sub5719b0Object::default()
        };
        let mut config2 = [0u8; 0x34];
        config2[48..52].copy_from_slice(&16u32.to_le_bytes());
        let log2 = RefCell::new(Vec::new());
        let ret = sub_5719b0_upgrade(
            &mut object,
            &mut config2,
            1,
            Some(b"server"),
            (1, 2),
            0,
            3,
            |_| {},
            |size, _| {
                assert_eq!(size, 1636);
                Some(0x3000)
            },
            |_, _| {},
            |_, _, _| 0,
            |p| log2.borrow_mut().push(p),
        );
        assert_eq!(ret, 0);
        assert_eq!(object.field_1c, None);
        assert_eq!(*log2.borrow(), vec![0x3000]);

        let mut object = Sub5719b0Object::default();
        let mut config3 = [0u8; 0x34];
        assert_eq!(
            sub_5719b0_upgrade(
                &mut object,
                &mut config3,
                0,
                None,
                (0, 0),
                0,
                0,
                |_| {},
                |_, _| None,
                |_, _| panic!("reset"),
                |_, _, _| panic!("connect"),
                |_| panic!("free")
            ),
            0
        );
        assert_eq!(object.field_1c, None);
    }

    #[test]
    fn retail_align_upgrade27_sub_5408e0_brightness_and_spawn_order() {
        let mut b84 = 0;
        let mut b88 = 0;
        let ret = sub_5408e0_upgrade(
            0x5555,
            4,
            1,
            0x99,
            &mut b84,
            &mut b88,
            |_| panic!("alloc"),
            |_, _| panic!("format"),
            |_, _| panic!("menu"),
            |_| panic!("free"),
        );
        assert_eq!((ret, b84, b88), (0x5555, 125, 125));
        let mut b84 = 0;
        let mut b88 = 0;
        sub_5408e0_upgrade(
            1,
            5,
            1,
            0,
            &mut b84,
            &mut b88,
            |_| panic!("alloc"),
            |_, _| panic!("format"),
            |_, _| panic!("menu"),
            |_| panic!("free"),
        );
        assert_eq!((b84, b88), (255, 255));

        let mut b84 = 0;
        let mut b88 = 0;
        let log = RefCell::new(Vec::new());
        let tokens = [0x10u32, 0x20, 0x21, 0x22, 0x23];
        let next = RefCell::new(tokens.iter());
        let ret = sub_5408e0_upgrade(
            0x7777,
            4,
            0,
            0x8B0F98,
            &mut b84,
            &mut b88,
            |size| {
                log.borrow_mut().push(format!("alloc {size}"));
                *next.borrow_mut().next().unwrap()
            },
            |p, id| log.borrow_mut().push(format!("format {p:x} {id:x}")),
            |p, extra| log.borrow_mut().push(format!("menu {p:x} {extra:x}")),
            |p| log.borrow_mut().push(format!("free {p:x}")),
        );
        assert_eq!((ret, b84, b88), (0x7777, 255, 255));
        assert_eq!(
            *log.borrow(),
            vec![
                "alloc 112",
                "alloc 5",
                "alloc 5",
                "alloc 260",
                "alloc 260",
                "format 20 5a9c7c",
                "format 21 5a9c81",
                "format 22 5a9c82",
                "format 23 5a9c83",
                "menu 10 8b0f98",
                "free 20",
                "free 21",
                "free 22",
                "free 23",
                "free 10"
            ]
        );
    }
}

#[cfg(test)]
mod tests6 {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn retail_align_upgrade27_sub_571b90_stamp_offsets_and_failure() {
        let mut object = Sub571b90Object {
            buffer: Some(Sub571b90Buffer {
                base: 0x5000,
                field8: 1,
                count: 4,
                stamp_writes: Vec::new(),
            }),
            field_a8: 0,
            field_c: 0xABC0,
            field_10: 0x77,
        };
        let log = RefCell::new(Vec::new());
        let ret = sub_571b90_upgrade(
            &mut object,
            0x99,
            |off, p| log.borrow_mut().push(format!("reset {off:x} {p:x}")),
            |vt, eax, p| {
                assert_eq!((vt, eax, p), (0xABC0, 0x77, 0x500C));
                1
            },
        );
        assert_eq!(ret, 1);
        assert_eq!(object.field_a8, 1);
        assert_eq!(object.buffer.as_ref().unwrap().field8, 0);
        assert_eq!(
            object.buffer.as_ref().unwrap().stamp_writes,
            vec![(228, 0x99), (328, 0x99), (428, 0x99)]
        );
        assert_eq!(*log.borrow(), vec!["reset 94 500c"]);

        let mut object2 = Sub571b90Object {
            buffer: Some(Sub571b90Buffer {
                base: 0x5000,
                field8: 1,
                count: 1,
                stamp_writes: Vec::new(),
            }),
            field_a8: 0,
            field_c: 1,
            field_10: 2,
        };
        assert_eq!(
            sub_571b90_upgrade(&mut object2, 5, |_, _| {}, |_, _, _| 1),
            1
        );
        assert!(object2.buffer.as_ref().unwrap().stamp_writes.is_empty());

        let mut object3 = Sub571b90Object {
            buffer: Some(Sub571b90Buffer {
                base: 1,
                field8: 1,
                count: 4,
                stamp_writes: Vec::new(),
            }),
            field_a8: 0,
            field_c: 1,
            field_10: 2,
        };
        assert_eq!(
            sub_571b90_upgrade(&mut object3, 5, |_, _| {}, |_, _, _| 0),
            0
        );
        assert_eq!(object3.field_a8, 0);
        assert_eq!(object3.buffer.as_ref().unwrap().field8, 0);
        assert!(object3.buffer.as_ref().unwrap().stamp_writes.is_empty());
        let mut object4 = Sub571b90Object::default();
        assert_eq!(
            sub_571b90_upgrade(
                &mut object4,
                5,
                |_, _| panic!("no reset"),
                |_, _, _| panic!("no finish")
            ),
            0
        );
    }

    #[test]
    fn retail_align_upgrade27_sub_4e6a70_args_and_guards() {
        let seen = RefCell::new(Vec::new());
        let ret = sub_4e6a70_upgrade(5, 11, 10, 10, 10, 20, 2, &[20, 30], 0x81B008, |a| {
            seen.borrow_mut().push(a);
            1
        });
        assert_eq!(ret, 1);
        let seen = seen.into_inner();
        assert_eq!(
            seen[0],
            Sub4e6a70CallbackArgs {
                index: 0,
                target: 11,
                delta: 1,
                x: 10,
                y: 39,
                base: 0x81B008,
                a1: 5
            }
        );
        assert_eq!(seen[1].x, 30);
        assert_eq!(seen[1].index, 1);
        assert_eq!(seen[1].y, 39);
        assert_eq!(
            sub_4e6a70_upgrade(5, 9, 10, 10, 10, 20, 2, &[20, 30], 0, |_| panic!(
                "target<top skips"
            )),
            1
        );
        assert_eq!(
            sub_4e6a70_upgrade(5, 20, 10, 10, 10, 20, 2, &[20, 30], 0, |_| panic!(
                "delta>=limit skips"
            )),
            0
        );
        assert_eq!(
            sub_4e6a70_upgrade(5, 11, 10, 10, 10, 20, 0, &[], 0, |_| panic!(
                "count zero skips"
            )),
            1
        );
        assert_eq!(
            sub_4e6a70_upgrade(
                5,
                11,
                10,
                10,
                10,
                20,
                2,
                &[20, 30],
                0,
                |a| if a.index == 1 { 0 } else { 1 }
            ),
            0
        );
    }

    #[test]
    fn retail_align_upgrade27_sub_4e1030_slots_flags_and_submit() {
        let seen_prepare = RefCell::new(Vec::new());
        let (ret, slots) = sub_4e1030_upgrade(
            0x41,
            1,
            0x33,
            0x30,
            |a1, buf, a3, flag| {
                seen_prepare.borrow_mut().push((a1, a3, flag));
                buf.fill(-1);
            },
            |a1, buf, flag| {
                assert_eq!((a1, flag), (0x41, 1));
                assert_eq!(buf[7], -1);
                7
            },
        );
        assert_eq!(ret, 7);
        assert_eq!(*seen_prepare.borrow(), vec![(0x41, 0x33, 1)]);
        assert_eq!(
            &slots[0..=6],
            &[
                0x1080_FF01,
                0x107F_0001,
                0x117F_0001,
                0x1180_FF01,
                0x1000_0302,
                0x1000_0502,
                0x1000_0402
            ]
        );
        assert_eq!(&slots[7..=10], &[-1, 0x1000_0102, 0x1000_0202, 0x1000_0002]);
        let (_, slots0) = sub_4e1030_upgrade(
            1,
            0,
            2,
            0,
            |_, buf, _, _| buf.fill(-1),
            |_, _, flag| {
                assert_eq!(flag, 0);
                0
            },
        );
        assert_eq!(slots0[0], 0x0080_FF01);
        assert_eq!(slots0[5], -1);
        assert_eq!(slots0[6], -1);
        assert_eq!(slots0[10], 2);
    }
}

#[cfg(test)]
mod tests7 {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn retail_align_upgrade27_sub_4f23a0_slots_table_and_notify() {
        let log = RefCell::new(Vec::new());
        let mut d4 = 7;
        sub_4f23a0_upgrade(
            3,
            0,
            1,
            &mut d4,
            &[true, false, true, false, false, true, false],
            |i, p| log.borrow_mut().push(format!("slot {i} {p:x}")),
            || 3,
            |k| k == 3,
            |a, b| log.borrow_mut().push(format!("pause_clear {a:x} {b}")),
            |a| log.borrow_mut().push(format!("pause {a:x}")),
        );
        assert_eq!(d4, 0);
        assert_eq!(
            *log.borrow(),
            vec![
                "slot 0 826140",
                "slot 2 826220",
                "slot 5 826370",
                "pause_clear 823d48 1",
                "pause 823d48"
            ]
        );

        let mut d4 = 7;
        sub_4f23a0_upgrade(
            2,
            0,
            1,
            &mut d4,
            &[true; 7],
            |_, _| panic!("slot"),
            || panic!("idx"),
            |_| panic!("table"),
            |_, _| panic!("clear"),
            |_| panic!("pause"),
        );
        assert_eq!(d4, 7);
        let mut d4 = 7;
        sub_4f23a0_upgrade(
            3,
            2,
            1,
            &mut d4,
            &[true; 7],
            |_, _| panic!("slot"),
            || panic!("idx"),
            |_| panic!("table"),
            |_, _| panic!("clear"),
            |_| panic!("pause"),
        );
        assert_eq!(d4, 0);

        let mut d4 = 0;
        let log = RefCell::new(Vec::new());
        sub_4f23a0_upgrade(
            3,
            0,
            1,
            &mut d4,
            &[false; 7],
            |_, _| panic!("slot"),
            || 3,
            |k| {
                log.borrow_mut().push(format!("idx {k}"));
                true
            },
            |_, _| log.borrow_mut().push("clear".to_owned()),
            |_| log.borrow_mut().push("pause".to_owned()),
        );
        assert_eq!(d4, 0);
        assert_eq!(*log.borrow(), vec!["idx 3", "pause"]);
    }

    #[test]
    fn retail_align_upgrade27_sub_540fc0_alloc_menu_and_cleanup_order() {
        let log = RefCell::new(Vec::new());
        let sizes = [112u32, 5, 5, 260, 260];
        let tokens = [0x100u32, 0x101, 0x102, 0x103, 0x104];
        let cur = RefCell::new(0usize);
        let ret = sub_540fc0_upgrade(
            0xAAAA,
            |size| {
                log.borrow_mut().push(format!("alloc {size}"));
                assert_eq!(size, sizes[*cur.borrow()]);
                let t = tokens[*cur.borrow()];
                *cur.borrow_mut() += 1;
                t
            },
            |a| log.borrow_mut().push(format!("reset {a}")),
            |p, a, b| log.borrow_mut().push(format!("select {p:x} {a} {b}")),
            |p, a| log.borrow_mut().push(format!("show {p:x} {a}")),
            |p| log.borrow_mut().push(format!("free {p:x}")),
        );
        assert_eq!(ret, 0xAAAA);
        assert_eq!(
            *log.borrow(),
            vec![
                "alloc 112",
                "alloc 5",
                "alloc 5",
                "alloc 260",
                "alloc 260",
                "reset 1",
                "select 100 5 0",
                "show 100 1",
                "free 101",
                "free 102",
                "free 103",
                "free 104",
                "free 100"
            ]
        );

        let log = RefCell::new(Vec::new());
        let ret = sub_540fc0_upgrade(
            7,
            |_| 0,
            |a| log.borrow_mut().push(format!("reset {a}")),
            |p, a, b| log.borrow_mut().push(format!("select {p} {a} {b}")),
            |p, a| log.borrow_mut().push(format!("show {p} {a}")),
            |p| log.borrow_mut().push(format!("free {p}")),
        );
        assert_eq!(ret, 7);
        assert_eq!(*log.borrow(), vec!["reset 1", "select 0 5 0", "show 0 1"]);
    }

    #[test]
    fn retail_align_upgrade27_sub_525b60_record_selector_and_guard() {
        let mut table = vec![0xAA; 8];
        let got = RefCell::new(None);
        let ret = sub_525b60_upgrade(
            0x111,
            3,
            0x2A,
            100,
            100,
            1,
            0x44,
            0xDEAD,
            &mut table,
            |record| {
                *got.borrow_mut() = Some(record);
                0x888
            },
        );
        assert_eq!(ret, 0x888);
        assert_eq!(
            *got.borrow(),
            Some([0x111, 127, 64, 49152, 0x44, 3, 0x2A, 0xDEAD])
        );
        assert_eq!(table[3], 0x2A);

        let mut table2 = vec![0; 8];
        let got2 = RefCell::new(None);
        sub_525b60_upgrade(0x222, 0, 5, 1, 2, 1, 9, 8, &mut table2, |record| {
            *got2.borrow_mut() = Some(record);
            0
        });
        assert_eq!(got2.borrow().unwrap()[3], 0x3FFF);
        sub_525b60_upgrade(0x222, 0, 5, 1, 2, 0, 9, 8, &mut table2, |record| {
            assert_eq!(record[3], 0);
            0
        });
        assert_eq!(table2[0], 5);

        let mut table3 = vec![0xBB; 8];
        let ret = sub_525b60_upgrade(0x333, 3, 9, 101, 100, 1, 4, 5, &mut table3, |_| {
            panic!("guard skips")
        });
        assert_eq!(ret, 0x333);
        assert_eq!(table3, vec![0xBB; 8]);
    }
}

#[cfg(test)]
mod tests8 {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn retail_align_upgrade27_sub_51b530_metrics_fields_and_mode() {
        let seen = RefCell::new(Vec::new());
        let out = sub_51b530_upgrade(0xCAFE, 128, 1, 0, 0xAA, 0x7C3C50, |w, d| {
            seen.borrow_mut().push((w, d));
            2
        });
        assert_eq!(*seen.borrow(), vec![(128, 2)]);
        assert_eq!(out.hiword_826566, 2);
        assert_eq!(out.dword_826180, Some(0xCAFE));
        assert_eq!(out.dword_8261a8, Some(0));
        assert_eq!(out.dword_8261ac, Some(0x7C3C50));
        assert_eq!(out.dword_82617c, None);
        assert_eq!(out.word_82616e, 8);
        assert_eq!((out.word_826170, out.word_826172), (25, 25));
        assert_eq!(
            (
                out.dword_826188,
                out.dword_82618c,
                out.dword_826190,
                out.dword_826184
            ),
            (0, 0, 3, 9)
        );
        assert_eq!((out.dword_5c397c, out.return_value), (128, 25));

        let out = sub_51b530_upgrade(9, 123, 0, 5, 0xBB, 0x7C3C50, |_, _| 2);
        assert_eq!(out.dword_82617c, Some(0xBB));
        assert_eq!(out.dword_826180, None);
        assert_eq!((out.word_82616e, out.word_826170), (7, 12));
        assert_eq!(out.return_value, 12);

        let out = sub_51b530_upgrade(1, -17, 1, 5, 0, 0x7C3C50, |_, _| 2);
        assert_eq!(out.dword_8261ac, Some(0));
        assert_eq!(
            (out.word_82616e, out.word_826170, out.return_value),
            (-1, -3, -3)
        );
    }

    #[test]
    fn retail_align_upgrade27_sub_53c960_registration_branches() {
        let log = RefCell::new(Vec::new());
        let ret = sub_53c960_upgrade(
            None,
            true,
            0x5000,
            |_, _, _| {
                log.borrow_mut().push("add_secondary");
                0
            },
            |_, _| panic!("no probe"),
            |_, _, _| panic!("no add"),
            |_, _, _| panic!("no probe2"),
            |_, _| panic!("no remove"),
            |_, _| panic!("no direct"),
        );
        assert_eq!(ret, 0);
        assert!(log.borrow().is_empty());

        let log = RefCell::new(Vec::new());
        let ret = sub_53c960_upgrade(
            Some(0x77),
            false,
            0x5000,
            |q, o, cb| {
                log.borrow_mut().push(format!("sec {q:x} {o:x} {cb:x}"));
                0
            },
            |_, _| panic!("no primary probe"),
            |_, _, _| panic!("no primary add"),
            |_, _, _| panic!("no secondary probe"),
            |_, _| panic!("no remove"),
            |q, o| {
                log.borrow_mut().push(format!("direct {q:x} {o:x}"));
                0x77
            },
        );
        assert_eq!(ret, 0x77);
        assert_eq!(
            *log.borrow(),
            vec!["sec 8af2d0 77 53ca50", "direct 8af090 77"]
        );

        let log = RefCell::new(Vec::new());
        let ret = sub_53c960_upgrade(
            Some(0x88),
            true,
            0x5000,
            |_, _, _| 0,
            |q, o| {
                log.borrow_mut().push(format!("probe {q:x} {o:x}"));
                1
            },
            |q, o, cb| {
                log.borrow_mut().push(format!("add {q:x} {o:x} {cb:x}"));
                0x33
            },
            |_, _, _| panic!("no probe2"),
            |_, _| panic!("no remove"),
            |_, _| panic!("no direct"),
        );
        assert_eq!(ret, 0x33);
        assert_eq!(
            *log.borrow(),
            vec!["probe 8af090 88", "add 8af090 88 53ca50"]
        );

        let log = RefCell::new(Vec::new());
        let ret = sub_53c960_upgrade(
            Some(0x99),
            true,
            0x5000,
            |_, _, _| 0,
            |_, _| 0,
            |_, _, _| panic!("no add"),
            |q, o, b| {
                log.borrow_mut().push(format!("probe2 {q:x} {o:x} {b:x}"));
                1
            },
            |q, b| {
                log.borrow_mut().push(format!("remove {q:x} {b:x}"));
                0x22
            },
            |_, _| panic!("no direct"),
        );
        assert_eq!(ret, 0x22);
        assert_eq!(
            *log.borrow(),
            vec!["probe2 8af2d0 99 5000", "remove 8af090 5000"]
        );

        let ret = sub_53c960_upgrade(
            Some(0x99),
            true,
            0x5000,
            |_, _, _| 0,
            |_, _| 0,
            |_, _, _| panic!("no add"),
            |_, _, _| 0,
            |_, _| panic!("no remove"),
            |_, _| panic!("no direct"),
        );
        assert_eq!(ret, 0);
    }

    #[test]
    fn retail_align_upgrade27_sub_5600a0_request_clamp_and_wait() {
        let log = RefCell::new(Vec::new());
        let ret = sub_5600a0_upgrade(
            0x11,
            0x22,
            3,
            0x44,
            |clamp, a4, req| {
                log.borrow_mut()
                    .push(format!("send {clamp} {a4:x} {req:?}"));
                3
            },
            |token, cb| log.borrow_mut().push(format!("register {token} {cb:x}")),
            |token| {
                log.borrow_mut().push(format!("wait {token}"));
                3
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(
            *log.borrow(),
            vec!["send 3 44 [68, 17, 34, 3]", "register 3 560010", "wait 3"]
        );

        let log = RefCell::new(Vec::new());
        let ret = sub_5600a0_upgrade(
            1,
            2,
            0x3000,
            4,
            |clamp, a4, req| {
                log.borrow_mut().push(format!("send {clamp} {a4} {req:?}"));
                0
            },
            |_, _| panic!("no register"),
            |_| panic!("no wait"),
        );
        assert_eq!(ret, 0);
        assert_eq!(*log.borrow(), vec!["send 8192 4 [4, 1, 2, 12288]"]);
    }
}
