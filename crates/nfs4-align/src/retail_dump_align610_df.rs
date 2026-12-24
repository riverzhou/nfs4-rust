//! Round 610 Batch DF — dump-numeric alignment of 28 tiny functions (1–64 B).
//!
//! Every constant here is read through `tools/research/dump_align_kit.py` from the seven
//! sparse read-only process dumps (pairfinal, gstatecheck, gstatecheck2, inputlive,
//! inputlive2, dialog, pause), addressed via each dump's `.full.bin.ranges.json`.
//! The bodies were checked against the Hex-Rays exports and the raw 32-bit instructions
//! at the listed EAs (all code pins are identical in 7/7 dumps).  Behaviour is expressed
//! as small pure Rust models with call-back hooks for unmodelled callees; no game data
//! is embedded, only the observed scalar values needed as numerical witnesses.
#![allow(dead_code)]

pub const R610DF_DUMPS: [&str; 7] = crate::common::DUMPS;

/// (name, EA, byte length, sha256 seen in 7/7 dumps)
pub const R610DF_CODE: [(&str, u32, u32, &str); 28] = [
    (
        "sub_576F20",
        0x00576F20,
        58,
        "79c09e0d2fd6c8d568476a0e6a5b14385f73989a2aaec4f6b8005d67848c8226",
    ),
    (
        "sub_47D4C0",
        0x0047D4C0,
        59,
        "1276de0ee5b7fa148efc41a5aeeef7c6de111910eb99acb544666b74dec0ed87",
    ),
    (
        "sub_4898D0",
        0x004898D0,
        59,
        "6a2a32a9299f6223c8f817566cc60ee982239ca557588a412e48b8957fe19439",
    ),
    (
        "sub_48F150",
        0x0048F150,
        59,
        "e09e788938d1bc1a41226c1abe70c1733bcb630275526170ab53d5bfb6bddfd4",
    ),
    (
        "sub_4C00B0",
        0x004C00B0,
        59,
        "61fcb551a13e414e561d5cbcd27bafd866b96479299041b04a8ebf7041589fb2",
    ),
    (
        "sub_4C0130",
        0x004C0130,
        59,
        "5cd5d287ebe748efc461c57a75bc91ae29dbf0d54efe33c45d51bfcc68c3c109",
    ),
    (
        "sub_4FB840",
        0x004FB840,
        59,
        "957f76cec9a333b95abf4c8805a510d9f3ff7796d9364965c5129762cf34b7c4",
    ),
    (
        "sub_510B20",
        0x00510B20,
        59,
        "eae53fa587670fd71b61b6e1260d96413f47ec0b030f005160528383d6adc0cf",
    ),
    (
        "sub_5467A0",
        0x005467A0,
        59,
        "c0f77ffbd3fb577df0f10b579b83fad8ce18f4dab44fd26c7b41481a9887be24",
    ),
    (
        "sub_519FF0",
        0x00519FF0,
        60,
        "0977651af62310de15cac33903231e79afcc523d1915844d3380ed911e3ad902",
    ),
    (
        "sub_52A0E0",
        0x0052A0E0,
        60,
        "48b873017d8c9985ca1928004aa542476cf03c8159b9ed0e543858232ff50acc",
    ),
    (
        "sub_476E60",
        0x00476E60,
        61,
        "54e39f475d3dfb717046133da738d9d85ee9e7293e66f9092cc24f333c5e21df",
    ),
    (
        "sub_4730E0",
        0x004730E0,
        62,
        "1bd6995bbaa4b7a968d2bc21119f414377086b4725b819004f726ba8d52b8d5c",
    ),
    (
        "sub_489280",
        0x00489280,
        62,
        "4a5099cf5ce198fd052fbe23647761bd5ea3222034452fd0a74fe5472fe02244",
    ),
    (
        "sub_4CD670",
        0x004CD670,
        62,
        "ecbb1ee04c87d9105ba0a990fa17c588e18c0c81345e1aa648966388e11599dc",
    ),
    (
        "sub_55B000",
        0x0055B000,
        63,
        "3d5fd41e2d8bc5258c5b4590c3a98cf778131ae35505b0a40a93e42b357b3405",
    ),
    (
        "sub_43DE60",
        0x0043DE60,
        64,
        "12b8a78f5d30b47c64f2b66bfe92f06e1da82c9925a61e7a8178fb7691d51e8a",
    ),
    (
        "sub_496720",
        0x00496720,
        64,
        "2ca9487b2f64fcd9b630aa07735c6394f3f5c68012b1549a3c8a0daf5838e8cb",
    ),
    (
        "sub_4967A0",
        0x004967A0,
        64,
        "779ee5aafb632340719f62ff406a7b74dbb973eed820d302b109ad80b63a0f3a",
    ),
    (
        "sub_4AD630",
        0x004AD630,
        64,
        "5699177833891543f045b62a2407224cf3df1c31008d4b1dde9b41cee41cf4f8",
    ),
    (
        "sub_53D4B0",
        0x0053D4B0,
        64,
        "4a110a6b8997e1284de83c103a4513777a017e133c6e285f83258135fe015339",
    ),
    (
        "sub_54933C",
        0x0054933C,
        64,
        "b6a9f40747a8282e10144e8fcd4904bc622e8fae1332af80dd285341d9f22c2d",
    ),
    (
        "sub_56E2A0",
        0x0056E2A0,
        64,
        "f58730c84bc0eb1bae436004d0d3b41e2fc0f75c41430b34d9405ef1744ead18",
    ),
    (
        "nullsub_2",
        0x0054937C,
        1,
        "ae3f4619b0413d70d3004b9131c3752153074e45725be13b9a148978895e359e",
    ),
    (
        "nullsub_4",
        0x00563790,
        1,
        "ae3f4619b0413d70d3004b9131c3752153074e45725be13b9a148978895e359e",
    ),
    (
        "nullsub_8",
        0x005727C0,
        1,
        "ae3f4619b0413d70d3004b9131c3752153074e45725be13b9a148978895e359e",
    ),
    (
        "nullsub_9",
        0x00579250,
        1,
        "ae3f4619b0413d70d3004b9131c3752153074e45725be13b9a148978895e359e",
    ),
    (
        "nullsub_10",
        0x00586E90,
        1,
        "ae3f4619b0413d70d3004b9131c3752153074e45725be13b9a148978895e359e",
    ),
];

// ===========================================================================
// 0x00576F20 — queued-object teardown gated by sub_56E120
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R610Df576Call {
    /// (*(a1[1] + 4))(object)
    AuxVtable4,
    /// (*(object_vtable + 0x1c))(object)
    ObjectVtable1c,
    /// sub_56DF30(&0x9EC358)
    Queue56df30,
}

pub const R610DF_576_MANAGER: [u32; 7] = [0; 7]; // 0x9EC374
pub const R610DF_576_QUEUE: [u32; 7] = [0; 7]; // 0x9EC358

/// sub_576F20: if sub_56E120(&0x9EC374, *a1, a2)!=0, zero (*a1)[10] (byte +0x28),
/// call the aux vtable +4 with eax=*a1, call (*a1)->vtable[7] (byte +0x1c), then
/// call sub_56DF30(&0x9EC358).  Returns whether the gate was taken.
pub fn r610df_576f20(
    field28: &mut u32,
    gate: bool,
    mut on_call: impl FnMut(R610Df576Call),
) -> bool {
    if !gate {
        return false;
    }
    *field28 = 0;
    on_call(R610Df576Call::AuxVtable4);
    on_call(R610Df576Call::ObjectVtable1c);
    on_call(R610Df576Call::Queue56df30);
    true
}

// ===========================================================================
// 0x0047D4C0 — dword_68C810 and return value from dword_5B3884[index]
// ===========================================================================

pub const R610DF_47_INDEX: [u32; 7] = [0; 7]; // 0x7C4BF4
pub const R610DF_47_TABLE: [i32; 4] = [0, 5, 2, 1]; // 0x5B3884..0x5B3890
pub const R610DF_47_DELTA: [i32; 7] = [0; 7]; // 0x7C4C9C
pub const R610DF_47_ACC: [i32; 7] = [0; 7]; // 0x68C810

/// For index 1 or 2: sum = dword_5B3884[index] + dword_7C4C9C, stored to
/// dword_68C810 and returned in eax.  Otherwise: dword_68C810 = table[index] and
/// eax still holds `index` (so index 0 returns 0).
pub fn r610df_47d4c0(index: u32, table: &[i32; 4], delta: i32, acc: &mut i32) -> i32 {
    let value = table[index as usize];
    if index == 1 || index == 2 {
        let sum = delta.wrapping_add(value);
        *acc = sum;
        sum
    } else {
        *acc = value;
        index as i32
    }
}

// ===========================================================================
// 0x004898D0 — lookup wrapper that writes v4[3] = a3
// ===========================================================================

/// Calls sub_4884E0(a1, a2); if it returns null return 0, else store a3 at
/// `found[3]` (byte +0xC) and return 1.  `found` is the Some(&mut slot) form.
pub fn r610df_4898d0(found: Option<&mut i32>, a3: i32) -> bool {
    match found {
        Some(slot) => {
            *slot = a3;
            true
        }
        None => false,
    }
}

// ===========================================================================
// 0x0048F150 — bit-1 gate, optional callback, clear bit 1 in byte +0x1E
// ===========================================================================

/// result = ((i16)(word<<14)) >> 15 (i.e. bit 1 of the word).  If non-zero:
/// call *(a1+4) when non-null, clear bit 1 of byte a1+0x1E, return a1.
/// Otherwise return 0 (low AX).  The bool is true for the non-zero/return-a1 path.
pub fn r610df_48f150(word: &mut u16, callback: Option<&mut dyn FnMut()>) -> bool {
    let result = ((*word << 14) as i16) >> 15;
    if result != 0 {
        if let Some(cb) = callback {
            cb();
        }
        *word &= !2;
        true
    } else {
        false
    }
}

// ===========================================================================
// 0x004C00B0 / 0x004C0130 — identical active-index tick helpers
// ===========================================================================

pub const R610DF_4C_INDEX: [i32; 7] = [-1; 7]; // dword_741CC4
pub const R610DF_4C_D0_FIRST: [i32; 7] = [0; 7]; // dword_741CD0[0]
pub const R610DF_4C_D4_FIRST: [i32; 7] = [-1; 7]; // dword_741CD4[0]

fn r610df_4c00_common(
    index: i32,
    d0: &[i32],
    d4: &[i32],
    tick: &mut impl FnMut(i32) -> i32,
) -> Option<i32> {
    if index == -1 {
        return None;
    }
    let i = index as usize;
    tick(d4[2 * i] >> 16);
    Some(tick(d0[2 * i] >> 16))
}

/// sub_4C00B0: if dword_741CC4 == -1 nothing happens (returns caller eax).
/// Otherwise sub_4C0410(), then tick(high word of dword_741CD4[2*idx]), then
/// return tick(high word of dword_741CD0[2*idx]).
pub fn r610df_4c00b0(
    index: i32,
    d0: &[i32],
    d4: &[i32],
    mut tick: impl FnMut(i32) -> i32,
) -> Option<i32> {
    r610df_4c00_common(index, d0, d4, &mut tick)
}

/// sub_4C0130 has the same 59-byte body as sub_4C00B0 with its own relative calls.
pub fn r610df_4c0130(
    index: i32,
    d0: &[i32],
    d4: &[i32],
    mut tick: impl FnMut(i32) -> i32,
) -> Option<i32> {
    r610df_4c00_common(index, d0, d4, &mut tick)
}

// ===========================================================================
// 0x004FB840 — install four vtable slots, preserving the caller's pointer
// ===========================================================================

pub const R610DF_4FB_SLOT6: u32 = 0x004FB960;
pub const R610DF_4FB_SLOT7: u32 = 0x004FB8E0;
pub const R610DF_4FB_SLOT8: u32 = 0;
pub const R610DF_4FB_SLOT9: u32 = 0x004FB880;
/// First dword of each target function in 7/7 dumps.
pub const R610DF_4FB_TARGET_HEADS: [u32; 3] = [0xE5895552, 0xE5895551, 0xE5895551];

/// result[6]=0x4FB960, result[7]=0x4FB8E0, result[9]=0x4FB880, result[8]=0.
/// Returns false for a null argument (caller's pointer was returned unchanged).
pub fn r610df_4fb840(slots: Option<&mut [u32; 10]>) -> bool {
    if let Some(s) = slots {
        s[6] = R610DF_4FB_SLOT6;
        s[7] = R610DF_4FB_SLOT7;
        s[9] = R610DF_4FB_SLOT9;
        s[8] = 0;
        true
    } else {
        false
    }
}

// ===========================================================================
// 0x00510B20 — append to global singly-linked list (0x828FE0 head / E4 tail-next)
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct R610Df510List {
    pub head: u32,
    pub tail: u32,
}

/// Dump order pairfinal..pause.
pub const R610DF_510_HEADS: [u32; 7] = [0x053A48A0, 0x02A148A0, 0, 0x02A348A0, 0x02A148A0, 0, 0];
pub const R610DF_510_TAILS: [u32; 7] = [0x053A48A0, 0x02A148A0, 0, 0x02A348A0, 0x02A148A0, 0, 0];

/// if a1==0 || a2==0: no store (return value is the untouched caller eax).
/// Otherwise: if head==0 head=a1 else *tail=a1; tail=a2; return a2.
/// `previous_next` is the memory cell currently addressed by `list.tail`.
pub fn r610df_510b20(
    list: &mut R610Df510List,
    previous_next: &mut u32,
    a1: u32,
    a2: u32,
) -> Option<u32> {
    if a1 == 0 || a2 == 0 {
        return None;
    }
    if list.head != 0 {
        *previous_next = a1;
    } else {
        list.head = a1;
    }
    list.tail = a2;
    Some(a2)
}

// ===========================================================================
// 0x005467A0 — SleepEx(1000*a1 / (dword_5C397C or 100), true)
// ===========================================================================

pub const R610DF_546_RATE: [i32; 7] = [128; 7]; // 0x5C397C
pub const R610DF_546_FALLBACK: i32 = 100;

/// Grew 1000*a1 with shifts (shl 2, sub, shl 3, add, shl 3, ... + shl2 = 1000*a),
/// signed idiv by dword_5C397C (or 100 when zero), then SleepEx(ms, true).
/// Returns the timeout argument in milliseconds; SleepEx's own return is the
/// OS-level APC flag and is deliberately not conflated with the timeout.
pub fn r610df_5467a0_timeout_ms(a1: i32, divisor: i32) -> u32 {
    let d = if divisor == 0 {
        R610DF_546_FALLBACK
    } else {
        divisor
    };
    (1000i64 * a1 as i64 / d as i64) as u32
}

// ===========================================================================
// 0x00519FF0 — store four rectangle fields on object 0x853A10
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct R610Df519Quad {
    pub f10: i32,
    pub f14: i32,
    pub f18: i32,
    pub f1c: i32,
}

/// Fields +0x10,+0x14,+0x18,+0x1C of object 0x853A10 in dump order.
pub const R610DF_519_DUMP_FIELDS: [[i32; 4]; 7] = [
    [0, 120, 3840, 1920],
    [0, 120, 3840, 1920],
    [0, 120, 3840, 1920],
    [0, 120, 3840, 1920],
    [0, 120, 3840, 1920],
    [0, 0, 640, 480],
    [0, 120, 3840, 1920],
];

/// a1[4]=a2, a1[5]=a4, a1[6]=a3, a1[7]=a5; return a5 (the last stored value).
pub fn r610df_519ff0(q: &mut R610Df519Quad, a2: i32, a3: i32, a4: i32, a5: i32) -> i32 {
    q.f10 = a2;
    q.f14 = a4;
    q.f18 = a3;
    q.f1c = a5;
    a5
}

// ===========================================================================
// 0x0052A0E0 — movie-slot query: count at +0xE4, cap at +0xE0, entries at +0x48
// ===========================================================================

pub const R610DF_52_CAP: [u32; 7] = [6, 6, 6, 6, 6, 6, 6];
pub const R610DF_52_COUNT0: [u32; 7] = [5, 6, 6, 6, 6, 6, 6];
pub const R610DF_52_SLOT0_PAIRFINAL_RETS: [u32; 3] = [0x0624E898, 0x06281FA8, 0x062B56B8];
pub const R610DF_52_INACTIVE_COUNT: u32 = 0;
pub const R610DF_52_SLOTS: usize = 10;
pub const R610DF_52_SLOT_DWORDS: usize = 58;

/// if count == cap return 0, else return dword at (a1 + 0x48 + 8*count).
pub fn r610df_52a0e0(cap: u32, count: u32, entries: &[[u32; 2]; 6]) -> u32 {
    if count == cap {
        0
    } else {
        entries.get(count as usize).map(|e| e[0]).unwrap_or(0)
    }
}

// ===========================================================================
// 0x00476E60 — count the 200 bytes [0x68BFD8 + 4*i] not equal to 0xFF
// ===========================================================================

pub const R610DF_476_SLOT_COUNT: usize = 0xC8;
pub const R610DF_476_DUMP_COUNTS: [u32; 7] = [200; 7];

/// `slot_bytes[i]` is the byte observed at 0x68BFD8 + 4*i.
pub fn r610df_476e60(slot_bytes: &[u8; 200]) -> u32 {
    slot_bytes.iter().filter(|&&b| b != 0xFF).count() as u32
}

// ===========================================================================
// 0x004730E0 — 16-bit field of record returned by sub_4734F0
// ===========================================================================

pub const R610DF_473_RECORD_BASES: [u32; 7] = [
    0x052F5120, 0x02965120, 0x02A15120, 0x02985120, 0x02965120, 0x02965120, 0x028E5120,
];
pub const R610DF_473_FIELD_OFFSET: usize = 0x322;

/// v4 = sub_4734F0(a1); if a2 > 1 return 0; else return (*(i32*)(v4+0x322+2*a2)) >> 16.
/// `record` is the resolved v4 memory; dump observation: all seven records have
/// zero at 0x322..0x326 and the base pointers above.
pub fn r610df_4730e0(record: &[u8], a2: u32) -> i32 {
    if a2 > 1 {
        return 0;
    }
    let off = R610DF_473_FIELD_OFFSET + 2 * a2 as usize;
    let raw = i32::from_le_bytes(record[off..off + 4].try_into().unwrap());
    raw >> 16
}

// ===========================================================================
// 0x00489280 — vsprintf_ into a 0x404-byte stack buffer, then sub_489200
// ===========================================================================

pub const R610DF_489_BUFSIZE: usize = 0x404;

/// Number of characters in the 0x404-byte stack allocation: [ebp-0x404] is the
/// formatting buffer, the trailing dword at [ebp-4] is the `va_list` cursor that
/// 0x489280 stores before calling vsprintf_ (0x545E64 -> 0x5611B0).
pub const R610DF_489_TEXT_CAP: usize = 0x400;

/// This is the thin variadic wrapper: format into the stack buffer via
/// vsprintf_ (format at stack arg 4, va_list at arg 5), then tail-call
/// sub_489200(a1, a2, buf, a3).  The sink's register ABI is measured on the
/// dumps: EAX=a1, EDX=a2, ECX=buf, EBX=a3.  `formatted` is the already-rendered
/// text; the formatter writes only text + NUL and has no destination bound
/// (a 0x400-byte text overwrites the va_list cursor, a longer one the saved
/// frame), so the model accepts only `formatted.len() < R610DF_489_TEXT_CAP`.
/// It zero-fills the rest for determinism; the real vsprintf_ leaves the bytes
/// after the NUL untouched.
pub fn r610df_489280(
    a1: i32,
    a2: i32,
    a3: i32,
    formatted: &[u8],
    sink: impl FnOnce(i32, i32, &[u8; R610DF_489_BUFSIZE], i32) -> i32,
) -> i32 {
    assert!(
        formatted.len() < R610DF_489_TEXT_CAP,
        "vsprintf_ has no destination bound; >= 0x400 bytes overflow the buffer"
    );
    let mut buf = [0u8; R610DF_489_BUFSIZE];
    buf[..formatted.len()].copy_from_slice(formatted);
    sink(a1, a2, &buf, a3)
}

// ===========================================================================
// 0x004CD670 — clear three globals and two static buffers
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct R610Df4cdReset {
    pub c60: u32,
    pub c_a4: u32,
    pub c_a8: u32,
}

pub const R610DF_4CD_ARENA0: u32 = 0x007C5AE8;
pub const R610DF_4CD_SIZE0: usize = 0x528; // 1320
pub const R610DF_4CD_ARENA1: u32 = 0x007C6010;
pub const R610DF_4CD_SIZE1: usize = 0x90; // 144
pub const R610DF_4CD_DUMP_C60: [u32; 7] = [0; 7];
pub const R610DF_4CD_DUMP_A4: [u32; 7] = [
    0x342F4D35, 0x3412230D, 0x3412C39D, 0x3451CC25, 0x34535D8D, 0, 0x3413642D,
];
pub const R610DF_4CD_DUMP_A8: [u32; 7] = [
    0x3F56A830, 0x3F32F1DA, 0x3F33B676, 0x3B449BA6, 0x3C2C0832, 0, 0x3F347B12,
];

/// Calls first (sub_4E6B50), zeroes 7C85C0/7C85A4/7C85A8, then zero-fills
/// 1320 bytes at 0x7C5AE8 and 144 bytes at 0x7C6010 (sub_547C8C is memset with
/// value zero).  The hook models the first call's side effects outside these ranges.
pub fn r610df_4cd670(
    reset: &mut R610Df4cdReset,
    arena0: &mut [u8],
    arena1: &mut [u8],
    mut first: impl FnMut(),
) {
    first();
    reset.c60 = 0;
    reset.c_a4 = 0;
    reset.c_a8 = 0;
    arena0[..R610DF_4CD_SIZE0].fill(0);
    arena1[..R610DF_4CD_SIZE1].fill(0);
}

// ===========================================================================
// 0x0055B000 — runtime-present flag gate and three-call / fallback dispatch
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R610Df55Call {
    Save568ff0,
    Update54ca30,
    Restore569020,
    Fallback550cd0,
}

pub const R610DF_55_FLAG: [u32; 7] = [0; 7]; // 0x5C44A4
pub const R610DF_55_PTR: [u32; 7] = [0x00574090; 7]; // 0x5C6864
pub const R610DF_55_FALLBACK_OBJ: u32 = 0x009ED650;

/// sub_55B000: flag==0 -> return 1; ptr!=0 -> 568FF0, 54CA30, 569020 -> 1;
/// else return 550CD0(&0x9ED650).
pub fn r610df_55b000(flag: u32, ptr: u32, mut call: impl FnMut(R610Df55Call) -> i32) -> i32 {
    if flag == 0 {
        return 1;
    }
    if ptr != 0 {
        call(R610Df55Call::Save568ff0);
        call(R610Df55Call::Update54ca30);
        call(R610Df55Call::Restore569020);
        1
    } else {
        call(R610Df55Call::Fallback550cd0)
    }
}

// ===========================================================================
// 0x0043DE60 — membership in dword_660EF0[0..32]
// ===========================================================================

/// pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2
pub const R610DF_43_TABLE_MAIN: [u32; 32] = [
    1, 6, 1, 2, 1, 1, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
];
pub const R610DF_43_TABLE_DIALOG: [u32; 32] = [0; 32];
pub const R610DF_43_TABLE_PAUSE: [u32; 32] = [
    2, 2, 6, 1, 2, 2, 3, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
];

/// Returns 1 if any of the 32 dwords equals a1, else 0 (the loop does not break).
pub fn r610df_43de60(a1: u32, table: &[u32; 32]) -> i32 {
    i32::from(table.contains(&a1))
}

// ===========================================================================
// 0x00496720 / 0x004967A0 / 0x004AD630 — UI-state field writers
// ===========================================================================

/// The tiny writers only touch word indices 6,7,19,20,21,22 (bytes 0xC..0x2E)
/// and the float at byte +0x5C.  The fixture below is object 0x6BB28C read from
/// all seven dumps (five globals 0x5B83B4/3D0/3EC/408/424 all point to it).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct R610DfUiState {
    pub words: [u16; 24],
    pub field_5c: f32,
}

pub const R610DF_UI_POINTER_GLOBALS: [u32; 5] =
    [0x005B83B4, 0x005B83D0, 0x005B83EC, 0x005B8408, 0x005B8424];
pub const R610DF_UI_WORD6: [u16; 7] = [0x104; 7];
pub const R610DF_UI_WORD7: [u16; 7] = [0x46; 7];
pub const R610DF_UI_FIELD5C_BITS: [u32; 7] = [0x3F333333; 7];

pub fn r610df_ui_dump_fixture() -> R610DfUiState {
    let mut st = R610DfUiState {
        words: [0; 24],
        field_5c: f32::from_bits(R610DF_UI_FIELD5C_BITS[0]),
    };
    st.words[6] = R610DF_UI_WORD6[0];
    st.words[7] = R610DF_UI_WORD7[0];
    st
}

/// sub_496720: compare the raw f32 bits as i32 with 0x3F800000 -> clamp to 1.0;
/// then if a2 < 0.0 (x86 fldz/fcomp, unordered leaves it untouched) clamp to 0.0;
/// store at a1+0x5C (byte +92); return 1.
pub fn r610df_496720(ui: &mut R610DfUiState, a2: f32) -> i32 {
    let mut v = a2;
    if (v.to_bits() as i32) > 0x3F80_0000 {
        v = 1.0;
    }
    if v < 0.0 {
        v = 0.0;
    }
    ui.field_5c = v;
    1
}

/// sub_4967A0: a1[20]=a2, a1[19]=a4, a1[21]=a3, a1[22]=a5 (words); return a5.
pub fn r610df_4967a0(ui: &mut R610DfUiState, a2: u16, a3: u16, a4: u16, a5: i32) -> i32 {
    ui.words[20] = a2;
    ui.words[19] = a4;
    ui.words[21] = a3;
    ui.words[22] = a5 as u16;
    a5
}

/// sub_4AD630: result[20]=result[6]-10, result[19]=result[7],
/// result[22]=27, result[21]=30; returns the same pointer in eax.
pub fn r610df_4ad630(ui: &mut R610DfUiState) -> &mut R610DfUiState {
    ui.words[20] = ui.words[6].wrapping_sub(10);
    ui.words[19] = ui.words[7];
    ui.words[22] = 27;
    ui.words[21] = 30;
    ui
}

// ===========================================================================
// 0x0053D4B0 — byte store into one of two 36-byte-stride tables
// ===========================================================================

pub const R610DF_53_BASE0: u32 = 0x008B0068;
pub const R610DF_53_BASE1: u32 = 0x008B0770;
pub const R610DF_53_STRIDE: usize = 36;
pub const R610DF_53_SLOTS: usize = 50;
/// Both tables start with dword_8B0068/0x8B0770 = 1,6,0x3F800000,0,0x3F800000 (7/7).
pub const R610DF_53_HEAD_WORDS: [u32; 5] = [1, 6, 0x3F80_0000, 0, 0x3F80_0000];

/// base = (a1==1) ? 0x8B0770 : 0x8B0068; base[36*a2] = a3 (byte); return a3 in al.
pub fn r610df_53d4b0(
    selector: u32,
    default_table: &mut [u8],
    special_table: &mut [u8],
    a2: usize,
    a3: u8,
) -> u8 {
    let table = if selector == 1 {
        special_table
    } else {
        default_table
    };
    table[a2 * R610DF_53_STRIDE] = a3;
    a3
}

// ===========================================================================
// 0x0054933C — probe / poll loop / conditional teardown / 549068
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R610Df549State {
    pub flag60: u8,
    pub flag61: u8,
    pub flag62: u8,
    pub flag63: u8,
    pub d68: u32,
    pub d5c39c4: u32,
}

/// 7/7 dump snapshot: bytes 60..63 = 1,1,1,1; dword 9E6D68=0; 5C39C4=0x548DAC.
pub const R610DF_549_DUMP_SNAPSHOT: R610Df549State = R610Df549State {
    flag60: 1,
    flag61: 1,
    flag62: 1,
    flag63: 1,
    d68: 0,
    d5c39c4: 0x00548DAC,
};
pub const R610DF_549_PROBE_ARGS: [u32; 4] = [0x8200, 1, 0, 0];
/// The IDA function split ends at the epilogue RET 0x0054937C, but the poll
/// loop body 0x0054937D..0x005493BD (65 B) is reachable by `je 0x54937D` from
/// the entry chunk.  Pin both chunks so the model's loop is covered.
pub const R610DF_54933C_TAIL_EA: u32 = 0x0054937D;
pub const R610DF_54933C_TAIL_LEN: usize = 65;
pub const R610DF_54933C_TAIL_SHA256: &str =
    "32babf62ca697fe3b1515e196a64dbfd9f03ebd7edaa9081e1217a35f3b262e9";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R610Df549Call {
    /// sub_546790(0)
    Delay546790,
    /// sub_5487C0(nullptr)
    Shutdown5487c0,
    /// sub_54DCB0()
    Stop54dcb0,
    /// sub_549068()
    Cleanup549068,
}

/// Models sub_54933C (reachable body 129 B = 64 B entry chunk + 65 B loop
/// tail at 0x0054937D; the 1-byte RET at 0x0054937C is the shared epilogue):
///   byte_9E6D63 = 0;
///   if sub_54DC20(0x8200,1,0,0) != 0: while (!byte_9E6D63) sub_546790(0);
///   else: if (flag60) { flag60=0; 5487C0(null); }
///         if (flag61) { 54DCB0(); flag61=0; } dword_9E6D68=0;
///   sub_549068(); dword_5C39C4=0; return dword_9E6D68.
/// `delay_sets_flag` is called after each 546790 and returns whether the callback
/// set byte_9E6D63.  The unmodelled subcall return values are the partial gap.
pub fn r610df_54933c(
    state: &mut R610Df549State,
    probe_ok: bool,
    mut delay_sets_flag: impl FnMut() -> bool,
    mut on_call: impl FnMut(R610Df549Call),
) -> u32 {
    state.flag63 = 0;
    if probe_ok {
        while state.flag63 == 0 {
            on_call(R610Df549Call::Delay546790);
            if delay_sets_flag() {
                state.flag63 = 1;
            }
        }
    } else {
        if state.flag60 != 0 {
            state.flag60 = 0;
            on_call(R610Df549Call::Shutdown5487c0);
        }
        if state.flag61 != 0 {
            on_call(R610Df549Call::Stop54dcb0);
            state.flag61 = 0;
        }
        state.d68 = 0;
    }
    on_call(R610Df549Call::Cleanup549068);
    state.d5c39c4 = 0;
    state.d68
}

// ===========================================================================
// 0x0056E2A0 — critical-section-protected list search with optional predicate
// ===========================================================================

/// EnterCriticalSection(*(a1+24)); item=*(a1+8); while item!=null:
///   if predicate==null break; if predicate(item, ebx_arg)!=0 break; item=*item;
/// LeaveCriticalSection(*(a1+24)); return item.
/// `next[i]` is the 4-byte link of node i (None terminates the chain).
pub fn r610df_56e2a0(
    head: Option<usize>,
    next: &[Option<usize>],
    mut predicate: Option<&mut dyn FnMut(usize) -> bool>,
) -> Option<usize> {
    let mut item = head;
    if let Some(pred) = predicate.as_deref_mut() {
        while let Some(i) = item {
            if pred(i) {
                break;
            }
            item = next.get(i).copied().flatten();
        }
    }
    item
}

// ===========================================================================
// nullsub_2 / 4 / 8 / 9 / 10 — single RET (0xC3) bytes
// ===========================================================================

pub const R610DF_NULLSUB_EAS: [u32; 5] =
    [0x0054937C, 0x00563790, 0x005727C0, 0x00579250, 0x00586E90];
pub const R610DF_NULLSUB_BYTES: [u8; 5] = [0xC3; 5];

// ===========================================================================
// Round 647 y0: live audio handshake state behind sub_54933C (7 dumps)
// ===========================================================================

/// 7/7: the 29-entry `sub_54DB30` message table at `0x009E90B0`
/// (`dword_5C431C=29`, sorted by key) contains `(0x8200, 0x00549118)` at
/// index 28 — the handler registered by `sub_5492B8`
/// (`sub_54DB30(33280, sub_549118)`), so the 0x8200 handshake is live.
pub const R610DF_647_MSG_TABLE_LEN: [u32; 7] = [29; 7];
pub const R610DF_647_MSG_8200_INDEX: [u32; 7] = [28; 7];
pub const R610DF_647_MSG_8200_KEY: u32 = 0x0000_8200;
pub const R610DF_647_MSG_8200_HANDLER: u32 = 0x0054_9118;

/// 7/7: `hModule` (0x009E6FC0) is still the `LoadLibraryA("eacsnd.dll")` handle
/// → `sub_549068` (`FreeLibrary; hModule=0`) never ran, and `dword_5C39C4`
/// is still the 0x00548DAC value that `sub_548E2C`'s caller `sub_5492B8` stored.
pub const R610DF_647_HMODULE: [u32; 7] = [
    0x1BEF_0000,
    0x1BE2_0000,
    0x1BE2_0000,
    0x1BE3_0000,
    0x1BE1_0000,
    0x1C0B_0000,
    0x1926_0000,
];
pub const R610DF_647_5C39C4: [u32; 7] = [0x0054_8DAC; 7];

/// 7/7: `byte_9E6D63` is 1.  The only writer of 1 is the 0x8200 handler
/// `sub_549118` (`sub_5492B8` and `sub_54933C` only store 0), so the handler
/// has run at least once.  Its init branch also leaves the live
/// `dword_9E6D0C=0x005490F0` callback, the `dword_9E6D30 != 0` wait handle,
/// `dword_9E6D64=0x808` and flags 60/61 = 1 seen in the snapshot.
pub const R610DF_647_FLAG63: [u8; 7] = [1; 7];
pub const R610DF_647_D0C: [u32; 7] = [0x0054_90F0; 7];
pub const R610DF_647_D30: [u32; 7] = [0x0DA8, 0x0D0C, 0x0D0C, 0x0D0C, 0x0D0C, 0x0CE0, 0x0D30];
pub const R610DF_647_HWND: [u32; 7] = [
    0x0026_0594,
    0x00ED_0200,
    0x004F_068A,
    0x08F1_05FE,
    0x03AE_074C,
    0x027F_0CEE,
    0x0CEB_0750,
];

// ---- Round 649 a3: 12-case seven-dump observed-state oracle (0x54933C) ----

/// Round 649 a3: dump-code observed-state oracle for `sub_54933C`.
/// For every dump the oracle executed the dump's own `0x0054933C` entry and
/// its loop tail `0x0054937D..0x005493BD` in Unicorn on that dump's memory.
/// Real code: `0x54933C`, `0x54DC20` (PostMessageA probe), `0x546790`
/// (SleepEx wrapper), `0x54DCB0` (global callback store).  Scripted host
/// boundaries: IAT `PostMessageA` (`0x58F7D0`), `GetLastError` (`0x58F570`),
/// `SleepEx` (`0x58F654`) record their args and set EAX; `5487C0` / `549068`
/// are recorded stubs (`xor eax,eax; ret`) because they do OS/file work.
/// Case order (12): live_probe_ok, live_flag63_cleared_sleep2,
/// probe_ok_sleep2 / d68 / sleep3, probe_fail_err5, probe_postfail_err0,
/// probe_hwnd_zero, fail_flag60_0_flag61_1, fail_flag60_1_flag61_0,
/// fail_bothflags_0_d68, probe_ok_flags_d68.
/// All seven dumps agree on every array (per-dump HWND only in post args).
pub const R610DF_649_54933C_ORACLE_CASES: usize = 12;
pub const R610DF_649_54933C_ORACLE_RET: [u32; 12] =
    [0, 0, 0, 0x1234_5678, 0, 0, 0, 0, 0, 0, 0, 0xDEAD_BEEF];
pub const R610DF_649_54933C_ORACLE_FLAGS: [[u8; 4]; 12] = [
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [1, 1, 1, 1],
    [0, 0, 1, 0],
    [1, 1, 1, 1],
    [0, 0, 1, 0],
    [0, 0, 1, 0],
    [0, 0, 1, 0],
    [0, 0, 1, 0],
    [1, 1, 1, 1],
];
pub const R610DF_649_54933C_ORACLE_D68: [u32; 12] =
    [0, 0, 0, 0x1234_5678, 0, 0, 0, 0, 0, 0, 0, 0xDEAD_BEEF];
pub const R610DF_649_54933C_ORACLE_SLEEP_CALLS: [u8; 12] = [1, 2, 2, 1, 3, 0, 1, 0, 0, 0, 0, 1];
pub const R610DF_649_54933C_ORACLE_SHUTDOWN_CALLS: [u8; 12] = [0, 0, 0, 0, 0, 1, 0, 1, 0, 1, 0, 0];
pub const R610DF_649_54933C_ORACLE_STOP_CALLS: [u8; 12] = [0, 0, 0, 0, 0, 1, 0, 1, 1, 0, 0, 0];
/// `549068` (Cleanup549068) is called exactly once in all 12 cases; PostMessageA
/// is skipped only when the HWND is zero.
pub const R610DF_649_54933C_ORACLE_CLEANUP_CALLS: [u8; 12] = [1; 12];
pub const R610DF_649_54933C_ORACLE_POST_CALLS: [u8; 12] = [1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1];
pub const R610DF_649_54933C_ORACLE_GETLASTERROR_CALLS: [u8; 12] =
    [0, 0, 0, 0, 0, 1, 1, 0, 1, 1, 1, 0];
/// `dword_5C39C4` is cleared to 0 on both the probe-loop and teardown paths
/// (the oracle started with the live value 0x00548DAC).
pub const R610DF_649_54933C_ORACLE_5C39C4: [u32; 12] = [0; 12];
/// PostMessageA(hwnd = each dump's 0x9EDAA8, msg=0x8200, wParam=0, lParam=1):
/// the recorded hwnd column equals `R610DF_647_HWND` 7/7.
pub const R610DF_649_POSTMSG_ARGS_TAIL: [u32; 3] = [0x0000_8200, 0, 1];
/// SleepEx(dwMilliseconds=0, bAlertable=1) from `sub_546790(eax=0)`.
pub const R610DF_649_SLEEPEX_ARGS: [u32; 2] = [0, 1];
/// Live 7/7: `dword_5C4348 = 0x00548DD8`, the non-NULL callback that the
/// 0x8200 handler installs (`549118`: `mov eax,0x548DD8; call 54DCB0`),
/// while 54933C's stop branch (`54DCB0` with eax=0) would zero it.  It is
/// still 0x00548DD8 in all seven dumps -> the stop branch never ran live.
pub const R610DF_649_LIVE_5C4348: [u32; 7] = [0x0054_8DD8; 7];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r610df_code_pins_are_the_dump_table() {
        assert_eq!(R610DF_CODE.len(), 28);
        assert_eq!(R610DF_CODE[0].1, 0x00576F20);
        assert_eq!(R610DF_CODE[23].2, 1);
        assert_eq!(R610DF_CODE[27].0, "nullsub_10");
        assert!(R610DF_CODE.iter().all(|x| x.3.len() == 64));
        assert!(R610DF_DUMPS.len() == 7);
    }

    #[test]
    fn r610df_576f20_gate_calls_and_dump_zeros() {
        assert!(R610DF_576_MANAGER.iter().all(|&x| x == 0));
        assert!(R610DF_576_QUEUE.iter().all(|&x| x == 0));
        let mut field = 0x55AA_1234u32;
        let mut log = Vec::new();
        assert!(!r610df_576f20(&mut field, false, |c| log.push(c)));
        assert_eq!(field, 0x55AA_1234);
        assert!(log.is_empty());
        assert!(r610df_576f20(&mut field, true, |c| log.push(c)));
        assert_eq!(field, 0);
        assert_eq!(
            log,
            [
                R610Df576Call::AuxVtable4,
                R610Df576Call::ObjectVtable1c,
                R610Df576Call::Queue56df30
            ]
        );
    }

    #[test]
    fn r610df_47d4c0_dump_index_zero_and_branches() {
        for i in 0..7 {
            assert_eq!(R610DF_47_INDEX[i], 0);
            assert_eq!(R610DF_47_DELTA[i], 0);
            let mut acc = R610DF_47_ACC[i];
            assert_eq!(
                r610df_47d4c0(
                    R610DF_47_INDEX[i],
                    &R610DF_47_TABLE,
                    R610DF_47_DELTA[i],
                    &mut acc
                ),
                0
            );
            assert_eq!(acc, 0);
        }
        let mut acc = 0;
        assert_eq!(r610df_47d4c0(1, &R610DF_47_TABLE, 0x100, &mut acc), 0x105);
        assert_eq!(acc, 0x105);
        assert_eq!(r610df_47d4c0(2, &R610DF_47_TABLE, 0x100, &mut acc), 0x102);
        assert_eq!(r610df_47d4c0(3, &R610DF_47_TABLE, 0x100, &mut acc), 3);
        assert_eq!(acc, 1);
    }

    #[test]
    fn r610df_4898d0_found_writes_slot_or_missing() {
        let mut slot = 0;
        assert!(!r610df_4898d0(None, 0x77));
        assert!(r610df_4898d0(Some(&mut slot), 0x1234_5678));
        assert_eq!(slot, 0x1234_5678);
        assert!(r610df_4898d0(Some(&mut slot), -5));
        assert_eq!(slot, -5);
    }

    #[test]
    fn r610df_48f150_bit1_gate_callback_and_clear() {
        use std::cell::Cell;
        let calls = Cell::new(0u32);
        let mut cb = || calls.set(calls.get() + 1);
        let mut w = 2u16;
        assert!(r610df_48f150(&mut w, Some(&mut cb)));
        assert_eq!((w, calls.get()), (0, 1));
        let mut w = 0xFFFFu16;
        assert!(r610df_48f150(&mut w, None));
        assert_eq!(w, 0xFFFD);
        let mut w = 0u16;
        assert!(!r610df_48f150(&mut w, Some(&mut cb)));
        assert_eq!((w, calls.get()), (0, 1));
        let mut w = 1u16;
        assert!(!r610df_48f150(&mut w, None));
    }

    #[test]
    fn r610df_4c00b0_dump_inactive_and_active_branch() {
        assert!(R610DF_4C_INDEX.iter().all(|&i| i == -1));
        assert!(R610DF_4C_D0_FIRST.iter().all(|&x| x == 0));
        assert!(R610DF_4C_D4_FIRST.iter().all(|&x| x == -1));
        let mut log = Vec::new();
        let r = r610df_4c00b0(-1, &[0], &[-1], |x| {
            log.push(x);
            7
        });
        assert_eq!((r, log.len()), (None, 0));
        let d0 = [0x0003_0000i32, 0];
        let d4 = [0xFFFF_0000u32 as i32, 0];
        let mut ret = 0;
        let r = r610df_4c00b0(0, &d0, &d4, |x| {
            log.push(x);
            ret += x;
            10 + x
        });
        assert_eq!(r, Some(13));
        assert_eq!(log, [-1, 3]);
        assert_eq!(ret, 2);
    }

    #[test]
    fn r610df_4c0130_dump_inactive_and_active_branch() {
        let mut log = Vec::new();
        assert_eq!(
            r610df_4c0130(-1, &[0], &[-1], |x| {
                log.push(x);
                1
            }),
            None
        );
        assert!(log.is_empty());
        let r = r610df_4c0130(0, &[0x0003_0000], &[0xFFFF_0000u32 as i32], |x| {
            log.push(x);
            40
        });
        assert_eq!(r, Some(40));
        assert_eq!(log, [-1, 3]);
    }

    #[test]
    fn r610df_4fb840_dump_slots_and_null() {
        assert!(!r610df_4fb840(None));
        let mut s = [0xDEAD_BEEFu32; 10];
        assert!(r610df_4fb840(Some(&mut s)));
        assert_eq!(
            [s[6], s[7], s[8], s[9]],
            [0x004FB960, 0x004FB8E0, 0, 0x004FB880]
        );
        assert_eq!(s[0], 0xDEAD_BEEF);
        assert_eq!(
            R610DF_4FB_TARGET_HEADS,
            [0xE5895552, 0xE5895551, 0xE5895551]
        );
    }

    #[test]
    fn r610df_510b20_dump_list_state_and_append() {
        for i in 0..7 {
            assert_eq!(R610DF_510_HEADS[i], R610DF_510_TAILS[i]);
            let mut list = R610Df510List {
                head: R610DF_510_HEADS[i],
                tail: R610DF_510_TAILS[i],
            };
            let mut next = 0u32;
            assert_eq!(r610df_510b20(&mut list, &mut next, 0, 0x99), None);
            assert_eq!(r610df_510b20(&mut list, &mut next, 0x88, 0), None);
            let r = r610df_510b20(&mut list, &mut next, 0x1111_2222, 0x3333_4444);
            assert_eq!(r, Some(0x3333_4444));
            assert_eq!(list.tail, 0x3333_4444);
            if R610DF_510_HEADS[i] == 0 {
                assert_eq!((list.head, next), (0x1111_2222, 0));
            } else {
                assert_eq!((list.head, next), (R610DF_510_HEADS[i], 0x1111_2222));
            }
            list.head = 0;
            next = 0xAAAA_0000;
            assert_eq!(r610df_510b20(&mut list, &mut next, 0x55, 0x66), Some(0x66));
            assert_eq!((list.head, list.tail), (0x55, 0x66));
            assert_eq!(next, 0xAAAA_0000);
        }
    }

    #[test]
    fn r610df_5467a0_dump_rate_128_and_timeout() {
        assert!(R610DF_546_RATE.iter().all(|&x| x == 128));
        assert_eq!(R610DF_546_RATE[0], 128);
        assert_eq!(r610df_5467a0_timeout_ms(0, 128), 0);
        assert_eq!(r610df_5467a0_timeout_ms(1, 128), 7);
        assert_eq!(r610df_5467a0_timeout_ms(128, 128), 1000);
        assert_eq!(r610df_5467a0_timeout_ms(1000, 128), 7812);
        assert_eq!(r610df_5467a0_timeout_ms(10, 0), 100);
    }

    #[test]
    fn r610df_519ff0_dump_rect_fields_and_store() {
        for d in R610DF_519_DUMP_FIELDS {
            let mut q = R610Df519Quad {
                f10: d[0],
                f14: d[1],
                f18: d[2],
                f1c: d[3],
            };
            assert_eq!(q.f10, 0);
            assert_eq!(r610df_519ff0(&mut q, 0x11, 0x33, 0x22, 0x44), 0x44);
            assert_eq!([q.f10, q.f14, q.f18, q.f1c], [0x11, 0x22, 0x33, 0x44]);
        }
        assert_eq!(R610DF_519_DUMP_FIELDS[0], [0, 0x78, 0xF00, 0x780]);
        assert_eq!(R610DF_519_DUMP_FIELDS[5], [0, 0, 0x280, 0x1E0]);
    }

    #[test]
    fn r610df_52a0e0_dump_movie_slots() {
        assert_eq!(R610DF_52_SLOT_DWORDS * 4, 232);
        for i in 0..7 {
            assert_eq!(R610DF_52_CAP[i], 6);
            let entries = [
                [0u32, 0],
                [0, 0],
                [0, 0],
                [0, 0],
                [0, 0],
                [R610DF_52_SLOT0_PAIRFINAL_RETS[0], 0],
            ];
            let got = r610df_52a0e0(R610DF_52_CAP[i], R610DF_52_COUNT0[i], &entries);
            if i == 0 {
                assert_eq!(got, 0x0624_E898);
            } else {
                assert_eq!(got, 0);
            }
            assert_eq!(r610df_52a0e0(0, R610DF_52_INACTIVE_COUNT, &entries), 0);
        }
        let mut entries = [[0u32; 2]; 6];
        for r in R610DF_52_SLOT0_PAIRFINAL_RETS {
            entries[5] = [r, 0];
            assert_eq!(r610df_52a0e0(6, 5, &entries), r);
        }
    }

    #[test]
    fn r610df_476e60_dump_slots_count_200() {
        let zeros = [0u8; 200];
        for &c in &R610DF_476_DUMP_COUNTS {
            assert_eq!(r610df_476e60(&zeros), c);
        }
        let mut slots = [0xFFu8; 200];
        assert_eq!(r610df_476e60(&slots), 0);
        for s in slots.iter_mut().step_by(7) {
            *s = 3;
        }
        let expected = (0..200).step_by(7).count() as u32;
        assert_eq!(r610df_476e60(&slots), expected);
        assert_eq!(R610DF_476_SLOT_COUNT, 200);
    }

    #[test]
    fn r610df_4730e0_dump_records_zero_and_extract() {
        let zeros = [0u8; 0x330];
        for &base in &R610DF_473_RECORD_BASES {
            assert_ne!(base, 0);
            assert_eq!(r610df_4730e0(&zeros, 0), 0);
            assert_eq!(r610df_4730e0(&zeros, 1), 0);
        }
        let mut rec0 = zeros;
        rec0[0x322..0x326].copy_from_slice(&0x0007_0000i32.to_le_bytes());
        let mut rec1 = zeros;
        rec1[0x324..0x328].copy_from_slice(&0x0009_0000i32.to_le_bytes());
        assert_eq!(r610df_4730e0(&rec0, 0), 7);
        assert_eq!(r610df_4730e0(&rec1, 1), 9);
        assert_eq!(r610df_4730e0(&rec0, 2), 0);
        assert_eq!(R610DF_473_FIELD_OFFSET, 0x322);
    }

    #[test]
    fn r610df_489280_stack_buffer_and_dispatch() {
        assert_eq!(R610DF_489_BUFSIZE, 1028);
        assert_eq!(R610DF_489_TEXT_CAP, 1024);
        let ret = r610df_489280(11, 22, 33, b"7.", |a1, a2, buf, a3| {
            assert_eq!((a1, a2, a3), (11, 22, 33));
            assert_eq!(buf[0], b'7');
            assert_eq!(buf[1], b'.');
            assert_eq!(buf[2], 0);
            assert!(buf[3..].iter().all(|&b| b == 0));
            77
        });
        assert_eq!(ret, 77);
        // 0x3FF text bytes + its NUL fill the 0x400-byte text area.
        let long = vec![b'x'; R610DF_489_TEXT_CAP - 1];
        let r = r610df_489280(0, 0, 0, &long, |_, _, buf, _| {
            assert_eq!(buf[1023], 0);
            assert_eq!(buf[1022], b'x');
            1
        });
        assert_eq!(r, 1);
        // 0x400 text bytes already overwrite [ebp-4] (the va_list cursor)
        // in the observed-state oracle; the model treats that as a contract
        // violation instead of emulating the stack overflow.
        assert!(std::panic::catch_unwind(|| {
            r610df_489280(0, 0, 0, &[b'x'; R610DF_489_TEXT_CAP], |_, _, _, _| 0)
        })
        .is_err());
    }

    #[test]
    fn r646_x6_489280_dump_code_oracle_outputs() {
        // Round 646 observed-state oracle: Unicorn 2.1 executed the dump's own
        // 0x489280 body on all 7 dump images; 0x545E64 -> 0x5611B0 was the
        // dump's real formatter.  Only 0x489200 was a capture sink:
        // EAX=a1=0, EDX=a2=0, ECX=&buf (0x10017bec), EBX=a3=0 in 7/7.
        // Dump format strings: 0x593C4F="%d.", 0x593C53="%s".
        //   "%d." with -42 / 0 / 123456789 -> "-42." / "0." / "123456789."
        //   "%s" with 0x596368 ("rp4")       -> "rp4"
        // NUL index 4 / 2 / 10 / 3; bytes after the NUL are untouched.
        // [ebp-4] (buf+0x400) ends as the va_list cursor 0x10018018
        // (vararg address + 4 after one consumed argument).
        let rendered: [&[u8]; 4] = [b"-42.", b"0.", b"123456789.", b"rp4"];
        for text in rendered {
            let ret = r610df_489280(0, 0, 0, text, |a1, a2, buf, a3| {
                assert_eq!((a1, a2, a3), (0, 0, 0));
                assert_eq!(&buf[..text.len()], text);
                assert_eq!(buf[text.len()], 0);
                0x1357
            });
            assert_eq!(ret, 0x1357);
        }
    }

    #[test]
    fn r610df_4cd670_dump_zero_reset() {
        assert_eq!(R610DF_4CD_SIZE0, 1320);
        assert_eq!(R610DF_4CD_SIZE1, 144);
        for i in 0..7 {
            let mut reset = R610Df4cdReset {
                c60: R610DF_4CD_DUMP_C60[i],
                c_a4: R610DF_4CD_DUMP_A4[i],
                c_a8: R610DF_4CD_DUMP_A8[i],
            };
            let mut a0 = [0xAAu8; 1320];
            let mut a1 = [0xBBu8; 144];
            let mut calls = 0;
            r610df_4cd670(&mut reset, &mut a0, &mut a1, || calls += 1);
            assert_eq!(calls, 1);
            assert_eq!(reset, R610Df4cdReset::default());
            assert!(a0.iter().all(|&x| x == 0));
            assert!(a1.iter().all(|&x| x == 0));
        }
        assert_eq!(R610DF_4CD_DUMP_A4[5], 0);
        assert_eq!(R610DF_4CD_DUMP_A8[5], 0);
        assert_eq!(R610DF_4CD_DUMP_A4[0], 0x342F4D35);
    }

    #[test]
    fn r610df_55b000_dump_early_one_and_branches() {
        assert!(R610DF_55_FLAG.iter().all(|&x| x == 0));
        assert!(R610DF_55_PTR.iter().all(|&x| x == 0x00574090));
        let mut log = Vec::new();
        assert_eq!(
            r610df_55b000(0, 0x574090, |c| {
                log.push(c);
                9
            }),
            1
        );
        assert!(log.is_empty());
        assert_eq!(
            r610df_55b000(1, 0x574090, |c| {
                log.push(c);
                9
            }),
            1
        );
        assert_eq!(
            log,
            [
                R610Df55Call::Save568ff0,
                R610Df55Call::Update54ca30,
                R610Df55Call::Restore569020
            ]
        );
        log.clear();
        assert_eq!(
            r610df_55b000(1, 0, |c| {
                log.push(c);
                42
            }),
            42
        );
        assert_eq!(log, [R610Df55Call::Fallback550cd0]);
        assert_eq!(R610DF_55_FALLBACK_OBJ, 0x009ED650);
    }

    #[test]
    fn r610df_43de60_dump_tables_membership() {
        for &v in &R610DF_43_TABLE_MAIN {
            assert_eq!(r610df_43de60(v, &R610DF_43_TABLE_MAIN), 1);
        }
        assert_eq!(r610df_43de60(0, &R610DF_43_TABLE_MAIN), 0);
        assert_eq!(r610df_43de60(7, &R610DF_43_TABLE_MAIN), 0);
        assert_eq!(r610df_43de60(6, &R610DF_43_TABLE_MAIN), 1);
        assert_eq!(r610df_43de60(0, &R610DF_43_TABLE_DIALOG), 1);
        assert_eq!(r610df_43de60(1, &R610DF_43_TABLE_DIALOG), 0);
        assert_eq!(r610df_43de60(2, &R610DF_43_TABLE_PAUSE), 1);
        assert_eq!(r610df_43de60(6, &R610DF_43_TABLE_PAUSE), 1);
        assert_eq!(r610df_43de60(0, &R610DF_43_TABLE_PAUSE), 0);
        assert_eq!(R610DF_43_TABLE_MAIN.len(), 32);
        assert_eq!(R610DF_43_TABLE_PAUSE[2], 6);
    }

    #[test]
    fn r610df_496720_dump_field_clamp() {
        assert_eq!(R610DF_UI_POINTER_GLOBALS.len(), 5);
        for i in 0..7 {
            assert_eq!(R610DF_UI_WORD6[i], 0x104);
            assert_eq!(R610DF_UI_WORD7[i], 0x46);
            let mut ui = r610df_ui_dump_fixture();
            assert_eq!(ui.field_5c.to_bits(), 0x3F333333);
            assert_eq!(r610df_496720(&mut ui, 0.7), 1);
            assert_eq!(ui.field_5c.to_bits(), R610DF_UI_FIELD5C_BITS[i]);
        }
        let mut ui = r610df_ui_dump_fixture();
        assert_eq!(r610df_496720(&mut ui, 1.5), 1);
        assert_eq!(ui.field_5c.to_bits(), 0x3F80_0000);
        assert_eq!(r610df_496720(&mut ui, -0.25), 1);
        assert_eq!(ui.field_5c.to_bits(), 0);
        assert_eq!(r610df_496720(&mut ui, -0.0), 1);
        assert_eq!(ui.field_5c.to_bits(), 0x8000_0000);
        assert_eq!(r610df_496720(&mut ui, f32::from_bits(0x7FC0_0000)), 1);
        assert_eq!(ui.field_5c.to_bits(), 0x3F80_0000);
    }

    #[test]
    fn r610df_4967a0_dump_fixture_words() {
        let mut ui = r610df_ui_dump_fixture();
        assert_eq!((ui.words[6], ui.words[7]), (0x104, 0x46));
        assert!(ui.words[19..=22].iter().all(|&x| x == 0));
        assert_eq!(r610df_4967a0(&mut ui, 0x0100, 0x0200, 0x0300, 13), 13);
        assert_eq!(ui.words[20], 0x0100);
        assert_eq!(ui.words[19], 0x0300);
        assert_eq!(ui.words[21], 0x0200);
        assert_eq!(ui.words[22], 13);
        assert_eq!(ui.words[6], 0x104);
        assert_eq!(ui.field_5c.to_bits(), 0x3F333333);
    }

    #[test]
    fn r610df_4ad630_dump_fixture_layout() {
        let mut ui = r610df_ui_dump_fixture();
        let p = r610df_4ad630(&mut ui);
        assert_eq!(
            (p.words[20], p.words[19], p.words[22], p.words[21]),
            (0xFA, 0x46, 27, 30)
        );
        assert_eq!(p.words[22], 27);
        assert_eq!(p.words[21], 30);
        let mut wrap = r610df_ui_dump_fixture();
        wrap.words[6] = 3;
        wrap.words[7] = 0xBEEF;
        r610df_4ad630(&mut wrap);
        assert_eq!((wrap.words[20], wrap.words[19]), (0xFFF9, 0xBEEF));
        assert_eq!((wrap.words[22], wrap.words[21]), (27, 30));
    }

    #[test]
    fn r610df_53d4b0_dump_tables_and_selector() {
        assert_eq!(R610DF_53_BASE1 - R610DF_53_BASE0, 0x708);
        assert_eq!(R610DF_53_SLOTS * R610DF_53_STRIDE, 0x708);
        let mut d = vec![0u8; R610DF_53_SLOTS * R610DF_53_STRIDE];
        let mut s = vec![0u8; R610DF_53_SLOTS * R610DF_53_STRIDE];
        assert_eq!(r610df_53d4b0(0, &mut d, &mut s, 2, 0x41), 0x41);
        assert_eq!((d[72], s[72]), (0x41, 0));
        assert_eq!(r610df_53d4b0(1, &mut d, &mut s, 49, 0x7E), 0x7E);
        assert_eq!((d[36 * 49], s[36 * 49]), (0, 0x7E));
        assert_eq!(r610df_53d4b0(7, &mut d, &mut s, 0, 0x5A), 0x5A);
        assert_eq!((d[0], s[0]), (0x5A, 0));
        assert_eq!(R610DF_53_HEAD_WORDS, [1, 6, 0x3F80_0000, 0, 0x3F80_0000]);
    }

    #[test]
    fn r610df_54933c_dump_snapshot_paths() {
        let snap = R610DF_549_DUMP_SNAPSHOT;
        assert_eq!(
            (snap.flag60, snap.flag61, snap.flag62, snap.flag63),
            (1, 1, 1, 1)
        );
        assert_eq!((snap.d68, snap.d5c39c4), (0, 0x00548DAC));
        assert_eq!(R610DF_549_PROBE_ARGS, [0x8200, 1, 0, 0]);
        assert_eq!(R610DF_54933C_TAIL_EA, 0x0054937D);
        assert_eq!(R610DF_54933C_TAIL_LEN, 65);
        assert_eq!(
            R610DF_54933C_TAIL_SHA256,
            "32babf62ca697fe3b1515e196a64dbfd9f03ebd7edaa9081e1217a35f3b262e9"
        );
        let mut st = snap;
        let mut log = Vec::new();
        let ret = r610df_54933c(&mut st, true, || true, |c| log.push(c));
        assert_eq!(ret, 0);
        assert_eq!(
            log,
            [R610Df549Call::Delay546790, R610Df549Call::Cleanup549068]
        );
        assert_eq!((st.flag60, st.flag61, st.flag62, st.flag63), (1, 1, 1, 1));
        assert_eq!(st.d5c39c4, 0);
        let mut st = snap;
        let mut log = Vec::new();
        let ret = r610df_54933c(&mut st, false, || false, |c| log.push(c));
        assert_eq!(ret, 0);
        assert_eq!(
            log,
            [
                R610Df549Call::Shutdown5487c0,
                R610Df549Call::Stop54dcb0,
                R610Df549Call::Cleanup549068
            ]
        );
        assert_eq!(
            (st.flag60, st.flag61, st.flag63, st.d68, st.d5c39c4),
            (0, 0, 0, 0, 0)
        );
        let mut st0 = R610Df549State {
            flag60: 0,
            flag61: 0,
            flag62: 0,
            flag63: 0,
            d68: 9,
            d5c39c4: 0x548DAC,
        };
        let mut log = Vec::new();
        assert_eq!(r610df_54933c(&mut st0, false, || false, |c| log.push(c)), 0);
        assert_eq!(log, [R610Df549Call::Cleanup549068]);
    }

    #[test]
    fn r610df_56e2a0_list_predicate_paths() {
        let next = [Some(1usize), Some(2usize), None];
        assert_eq!(r610df_56e2a0(Some(0), &next, None), Some(0));
        let mut visited = Vec::new();
        let mut pred = |i: usize| {
            visited.push(i);
            i == 2
        };
        assert_eq!(r610df_56e2a0(Some(0), &next, Some(&mut pred)), Some(2));
        assert_eq!(visited, [0, 1, 2]);
        let mut never = |_i: usize| false;
        assert_eq!(r610df_56e2a0(Some(0), &next, Some(&mut never)), None);
        let mut called = false;
        let mut pred = |_i: usize| {
            called = true;
            true
        };
        assert_eq!(r610df_56e2a0(None, &next, Some(&mut pred)), None);
        assert!(!called);
    }

    #[test]
    fn r610df_nullsubs_are_ret_bytes() {
        assert_eq!(R610DF_NULLSUB_EAS.len(), 5);
        assert_eq!(R610DF_NULLSUB_EAS[0], 0x0054937C);
        assert_eq!(R610DF_NULLSUB_EAS[4], 0x00586E90);
        for &b in &R610DF_NULLSUB_BYTES {
            assert_eq!(b, 0xC3);
        }
        assert_eq!(
            R610DF_CODE[23].2
                + R610DF_CODE[24].2
                + R610DF_CODE[25].2
                + R610DF_CODE[26].2
                + R610DF_CODE[27].2,
            5
        );
    }

    #[test]
    fn r647_y0_54933c_live_8200_handler_registration_and_unfreed_module() {
        let snap = R610DF_549_DUMP_SNAPSHOT;
        assert_eq!(R610DF_647_FLAG63, [1; 7]);
        assert_eq!(snap.flag63, 1);
        for di in 0..7 {
            assert_eq!(R610DF_647_MSG_TABLE_LEN[di], 29);
            assert_eq!(R610DF_647_MSG_8200_INDEX[di], 28);
            assert_eq!(R610DF_647_MSG_8200_KEY, 33280);
            assert_eq!(R610DF_647_MSG_8200_HANDLER, 0x0054_9118);
            assert_ne!(R610DF_647_HMODULE[di], 0);
            assert_eq!(R610DF_647_5C39C4[di], snap.d5c39c4);
            assert_eq!(R610DF_647_D0C[di], 0x0054_90F0);
            assert_ne!(R610DF_647_D30[di], 0);
            assert_ne!(R610DF_647_HWND[di], 0);
        }
        // The teardown entry clears byte_9E6D63 but the live module handle
        // (non-zero 7/7) and 5C39C4 (0x548DAC 7/7) prove its tail never ran.
        let mut st = snap;
        let mut log = Vec::new();
        let ret = r610df_54933c(&mut st, true, || true, |c| log.push(c));
        assert_eq!(ret, 0);
        assert_eq!(st.d5c39c4, 0);
        assert_eq!(st.d68, 0);
        assert_eq!(
            log,
            [R610Df549Call::Delay546790, R610Df549Call::Cleanup549068]
        );
    }

    /// Round 649 a3: seven-dump observed-state oracle for `sub_54933C`.
    /// The oracle's real probe (54DC20 + IAT PostMessageA/GetLastError),
    /// poll (546790 + IAT SleepEx) and stop-store (54DCB0) results agree
    /// with the pure model for all 12 scenarios on all seven dumps.
    #[test]
    fn r649_a3_54933c_seven_dump_oracle_probe_poll_teardown() {
        assert_eq!(R610DF_649_54933C_ORACLE_CASES, 12);
        assert_eq!(R610DF_649_54933C_ORACLE_RET.len(), 12);
        assert_eq!(R610DF_649_POSTMSG_ARGS_TAIL, [0x0000_8200, 0, 1]);
        assert_eq!(R610DF_649_SLEEPEX_ARGS, [0, 1]);
        assert_eq!(R610DF_649_54933C_ORACLE_5C39C4, [0; 12]);
        for di in 0..7 {
            assert_eq!(R610DF_649_LIVE_5C4348[di], 0x0054_8DD8);
        }
        // (probe_ok, flag60, flag61, flag63, d68, sleep_sets_at)
        let defs: [(bool, u8, u8, u8, u32, u8); 12] = [
            (true, 1, 1, 1, 0, 1),            // live_probe_ok
            (true, 1, 1, 1, 0, 2),            // live_flag63_cleared_sleep2
            (true, 1, 1, 0, 0, 2),            // probe_ok_sleep2
            (true, 1, 1, 1, 0x1234_5678, 1),  // probe_ok_d68
            (true, 1, 1, 1, 0, 3),            // probe_ok_sleep3
            (false, 1, 1, 1, 0, 1),           // probe_fail_err5
            (true, 1, 1, 1, 0, 1),            // probe_postfail_err0
            (false, 1, 1, 1, 0, 1),           // probe_hwnd_zero
            (false, 0, 1, 1, 0, 1),           // fail_flag60_0_flag61_1
            (false, 1, 0, 1, 0, 1),           // fail_flag60_1_flag61_0
            (false, 0, 0, 1, 0x7777_7777, 1), // fail_bothflags_0_d68
            (true, 1, 1, 1, 0xDEAD_BEEF, 1),  // probe_ok_flags_d68
        ];
        for (i, &(probe, f60, f61, f63, d68, sleep_at)) in defs.iter().enumerate() {
            let mut st = R610Df549State {
                flag60: f60,
                flag61: f61,
                flag62: 1,
                flag63: f63,
                d68,
                d5c39c4: 0x0054_8DAC,
            };
            let mut sleeps = 0u8;
            let mut shut = 0u8;
            let mut stop = 0u8;
            let mut clean = 0u8;
            let ret = r610df_54933c(
                &mut st,
                probe,
                || {
                    sleeps += 1;
                    sleeps >= sleep_at
                },
                |c| match c {
                    R610Df549Call::Delay546790 => {}
                    R610Df549Call::Shutdown5487c0 => shut += 1,
                    R610Df549Call::Stop54dcb0 => stop += 1,
                    R610Df549Call::Cleanup549068 => clean += 1,
                },
            );
            assert_eq!(ret, R610DF_649_54933C_ORACLE_RET[i], "ret case {i}");
            assert_eq!(
                [st.flag60, st.flag61, st.flag62, st.flag63],
                R610DF_649_54933C_ORACLE_FLAGS[i],
                "flags case {i}"
            );
            assert_eq!(st.d68, R610DF_649_54933C_ORACLE_D68[i], "d68 case {i}");
            assert_eq!(
                sleeps, R610DF_649_54933C_ORACLE_SLEEP_CALLS[i],
                "sleep calls case {i}"
            );
            assert_eq!(shut, R610DF_649_54933C_ORACLE_SHUTDOWN_CALLS[i]);
            assert_eq!(stop, R610DF_649_54933C_ORACLE_STOP_CALLS[i]);
            assert_eq!(clean, R610DF_649_54933C_ORACLE_CLEANUP_CALLS[i]);
            assert_eq!(st.d5c39c4, R610DF_649_54933C_ORACLE_5C39C4[i]);
        }
        // Boundary-stub call counts (oracle-side; model has no such fields).
        assert_eq!(R610DF_649_54933C_ORACLE_POST_CALLS.iter().sum::<u8>(), 11);
        assert_eq!(
            R610DF_649_54933C_ORACLE_GETLASTERROR_CALLS
                .iter()
                .sum::<u8>(),
            5
        );
    }
}
