//! Round 605 batch AV: dump-numeric alignment of eight 3-caller 4.50 functions.
//!
//! Evidence = Hex-Rays decompilation (`re/decompiled/all/*.c`) + the dumped
//! function bytes and live structures from seven sparse full-process dumps
//! (`pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`,
//! `dialog`, `pause`), each addressed through its own `*.full.bin.ranges.json`
//! sidecar (never `mmap[VA]`), plus Unicorn replays of the *dumped* function
//! bodies against that same dumped memory (`observations_av605.json`,
//! `collect_av605.py`).
//!
//! | function | EA | size | status | key dump observation |
//! |---|---|---|---|---|
//! | 43A8A0 | 0x0043A8A0 | 134 | verified | basis at 0x661D98+0x34 == camera_pose right/up/forward; sign flips on 0,1,2,6,7,8 |
//! | 52D8C0 | 0x0052D8C0 | 133 | verified (observed-state, R639) | 7/7 live STRM state=2 (loop gate false); tail calls (field1) and (-1,100), then *base=0 |
//! | 576DA0 | 0x00576DA0 | 133 | verified (observed-state, R650) | 7/7 dump-code oracle: real 576DA0 + 576C80/56E200/576C20/574A60 (CRC table 0x5C76A0) + caller 576E30, 14 direct + 5 caller scenarios on scratch voice/header; live 5C7A10=1, 9EC374=0 (no live voice) |
//! | 47F1C0 | 0x0047F1C0 | 132 | verified | 99-entry table at 0x5B482C, +0xC value, null terminator at 99 |
//! | 476DD0 | 0x00476DD0 | 129 | verified | 23 live records in 0x68A094, +896/+796/+800 accessor values, 12-case oracle |
//! | 477590 | 0x00477590 | 129 | verified | 7/7 flag 0x7C4BEC=0, limit 0x68C340=0, 19/38 low-byte arrays all nonzero -> 1 |
//! | 569624 | 0x00569624 | 129 | verified | 7/7 table 0x5C6CE0 count 11, slots 0..9 nonzero, slot 10 == 0 -> returns 10 |
//! | 44E0D0 | 0x0044E0D0 | 128 | verified | 48 racers: +0x200=1 -> +0xF4=0; inputlive 4 racers +0x200=0 -> +0xF8/+0x1FC formula |
//!
//! These are pure, unwired dump-alignment functions; they do not change engine behaviour.

#![allow(dead_code)]
#![allow(clippy::needless_range_loop)]
#![allow(clippy::too_many_arguments)]

pub const R605AV_DUMPS: [&str; 7] = crate::common::DUMPS;

/// (short, ea, size, sha256, fnv1a64); the body is byte-identical in 7/7 dumps.
pub const R605AV_CODE: [(&str, u32, usize, &str, u64); 8] = [
    (
        "43A8A0",
        0x0043A8A0,
        134,
        "ee579983da7ab81eefffcb0ac957e783041cc09fb73e1edc172554b09e60210a",
        0x630054C82D27C90A,
    ),
    (
        "52D8C0",
        0x0052D8C0,
        133,
        "d6758873720b84a18279a765879213a3463d66dbc1856edff7898052afe94ea8",
        0x960FBEF35093F676,
    ),
    (
        "576DA0",
        0x00576DA0,
        133,
        "13952b4aea68fa0adb76192065be6490257a4f518a2c3ec75fc9c24dc632af11",
        0xD6184AE8E1220A7F,
    ),
    (
        "47F1C0",
        0x0047F1C0,
        132,
        "96ea90426d2e030eb1e9ea34b8259d5181026e027cc51795fd7fef6ddfe6f1d0",
        0x777D51E0DAA58321,
    ),
    (
        "476DD0",
        0x00476DD0,
        129,
        "fd18ca89a12e7d9fe058e4fef85dd4c3d722aab440a98cbccaffcbb7b21c6542",
        0x3A25F364A2CB0945,
    ),
    (
        "477590",
        0x00477590,
        129,
        "9dd6b5fb3ff360ebfb723b8004415eb18d9587645f24f9f3a57855af6199f2ed",
        0x45EE82CDD8D82CA0,
    ),
    (
        "569624",
        0x00569624,
        129,
        "613eeeaaf1fa48532c810ac355c7355c8c70a3e9979d895453d22ed8d9ece165",
        0x1F5A9878366AC63E,
    ),
    (
        "44E0D0",
        0x0044E0D0,
        128,
        "b637ddb34f83f33f93598f61e820f5fa1a5b94b1c08a535a04eb1cb70f92b673",
        0xDE0EABC89A32DA56,
    ),
];

// ===================== sub_43A8A0 @ 0x0043A8A0 =====================
// 9-float orientation basis: a2[0..3] = -a1[0..3], a2[3..6] = a1[3..6],
// a2[6..9] = -a1[6..9] (`fchs` flips the sign bit).  Callers use it to mirror
// a racer basis for direction/mirror camera kinds (sub_43BE50:24, sub_43E5D0:55).

/// Raw f32 bits at `*(0x65B030+4)+0x34` = `0x661D98+0x34` (racer 0 right/up/forward);
/// identical in all six race dumps and equal to pairfinal_state.json camera_pose
/// right/up/forward (right = [-0.5862345, 3.7252903e-7, -0.8100293], up =
/// [0.10217285, 0.9919739, -0.07394409], forward = [0.80358887, -0.12615967, -0.5815735]).
pub const R605AV_43A8A0_SRC_BITS: [u32; 9] = [
    0xBF161377, 0x34C80000, 0xBF4F5E14, 0x3DD14000, 0x3F7DF200, 0xBD977000, 0x3F4DB800, 0xBE013000,
    0xBF14E200,
];

/// Output bits of the dumped sub_43A8A0 run on SRC_BITS (Unicorn oracle, 6/6 dumps).
pub const R605AV_43A8A0_ORACLE_BITS: [u32; 9] = [
    0x3F161377, 0xB4C80000, 0x3F4F5E14, 0x3DD14000, 0x3F7DF200, 0xBD977000, 0xBF4DB800, 0x3E013000,
    0x3F14E200,
];

pub fn r605av_43a8a0_bits(src: [u32; 9]) -> [u32; 9] {
    let mut out = src;
    for i in [0usize, 1, 2, 6, 7, 8] {
        out[i] ^= 0x8000_0000;
    }
    out
}

pub fn r605av_43a8a0(src: [f32; 9]) -> [f32; 9] {
    let bits: [u32; 9] = std::array::from_fn(|i| src[i].to_bits());
    let out = r605av_43a8a0_bits(bits);
    std::array::from_fn(|i| f32::from_bits(out[i]))
}

// ===================== sub_52D8C0 @ 0x0052D8C0 =====================
// Validates the STRM magic through sub_52C700(a1,&v1,&v2) (v1=*a1, v2=a1),
// calls sub_52DFB0(a1) (which maps state 2 -> 0), drains while v1[10]==1,
// then *v1=0, sub_555510(v1[1]), sub_5601C0(v1[0x160], 100).

/// One live STRM object per dump: (name, base, slot=base+0x19C4, state=*(base+0x28),
/// *(base+4), *(base+0x160)).  slot is the pointer slot whose value is `base`.
pub const R605AV_52D8C0_DUMPS: [(&str, u32, u32, i32, u32, u32); 7] = [
    (
        "pairfinal",
        0x0536F964,
        0x05371328,
        2,
        0x00B40D40,
        0xFFFFFFFF,
    ),
    (
        "gstatecheck",
        0x029DF964,
        0x029E1328,
        2,
        0x001F0D40,
        0xFFFFFFFF,
    ),
    (
        "gstatecheck2",
        0x02A8F964,
        0x02A91328,
        2,
        0x001F0D40,
        0xFFFFFFFF,
    ),
    (
        "inputlive",
        0x029FF964,
        0x02A01328,
        2,
        0x028F0D40,
        0xFFFFFFFF,
    ),
    (
        "inputlive2",
        0x029DF964,
        0x029E1328,
        2,
        0x001F0D40,
        0xFFFFFFFF,
    ),
    ("dialog", 0x029DF964, 0x029E1328, 2, 0x00A80E20, 0xFFFFFFFF),
    ("pause", 0x0295F964, 0x02961328, 2, 0x001F0D40, 0xFFFFFFFF),
];

pub const R605AV_52D8C0_MAGIC: u32 = 0x4D52_5453; // "STRM"
pub const R605AV_52D8C0_NOTIFY_ARG: u32 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R605av52d8c0Plan {
    /// The drain loop `while (v1[10] == 1)` is entered after sub_52DFB0.
    pub loop_while_state_one: bool,
    /// The tail store `*v1 = 0` (kills the magic).
    pub zero_magic: bool,
    /// Argument of sub_555510 (= v1[1]).
    pub cleanup_stream: u32,
    /// First argument of sub_5601C0 (= v1[0x160]); second is NOTIFY_ARG.
    pub notify_handle: u32,
    pub notify_arg: u32,
}

/// Mirror of sub_52D8C0's decision flow for a validated STRM handle.
/// `state` is v1[10] before the call.  sub_52DFB0 resets 2 -> 0, so the
/// `== 1` drain loop is only entered for state 1.  Invalid magic follows
/// sub_52C700's error branch (None).
pub fn r605av_52d8c0_plan(
    magic: u32,
    state: i32,
    stream_field1: u32,
    handle_160: u32,
) -> Option<R605av52d8c0Plan> {
    if magic != R605AV_52D8C0_MAGIC {
        return None;
    }
    let after_prep = if state == 2 { 0 } else { state };
    Some(R605av52d8c0Plan {
        loop_while_state_one: after_prep == 1,
        zero_magic: true,
        cleanup_stream: stream_field1,
        notify_handle: handle_160,
        notify_arg: R605AV_52D8C0_NOTIFY_ARG,
    })
}

// ===================== sub_576DA0 @ 0x00576DA0 =====================
// Builds the 6-byte message at header+12 (0xFE,0,value,sub_576C80(a1)&0xff,
// CRC hi,CRC lo from sub_576C20/sub_574A60), calls [*(a1+4)+0x18](*(a1),msg);
// returns result==6; header+8 = *(u16*)(*(a1)+0x30) when result==6 && value<=0x7F.

/// word_5C76A0[256]: the CRC table used by sub_574A60 (seed 64490 = 0xFC0A).
pub const R605AV_576DA0_CRC_TABLE: [u16; 256] = [
    0x0000, 0xC0C1, 0xC181, 0x0140, 0xC301, 0x03C0, 0x0280, 0xC241, 0xC601, 0x06C0, 0x0780, 0xC741,
    0x0500, 0xC5C1, 0xC481, 0x0440, 0xCC01, 0x0CC0, 0x0D80, 0xCD41, 0x0F00, 0xCFC1, 0xCE81, 0x0E40,
    0x0A00, 0xCAC1, 0xCB81, 0x0B40, 0xC901, 0x09C0, 0x0880, 0xC841, 0xD801, 0x18C0, 0x1980, 0xD941,
    0x1B00, 0xDBC1, 0xDA81, 0x1A40, 0x1E00, 0xDEC1, 0xDF81, 0x1F40, 0xDD01, 0x1DC0, 0x1C80, 0xDC41,
    0x1400, 0xD4C1, 0xD581, 0x1540, 0xD701, 0x17C0, 0x1680, 0xD641, 0xD201, 0x12C0, 0x1380, 0xD341,
    0x1100, 0xD1C1, 0xD081, 0x1040, 0xF001, 0x30C0, 0x3180, 0xF141, 0x3300, 0xF3C1, 0xF281, 0x3240,
    0x3600, 0xF6C1, 0xF781, 0x3740, 0xF501, 0x35C0, 0x3480, 0xF441, 0x3C00, 0xFCC1, 0xFD81, 0x3D40,
    0xFF01, 0x3FC0, 0x3E80, 0xFE41, 0xFA01, 0x3AC0, 0x3B80, 0xFB41, 0x3900, 0xF9C1, 0xF881, 0x3840,
    0x2800, 0xE8C1, 0xE981, 0x2940, 0xEB01, 0x2BC0, 0x2A80, 0xEA41, 0xEE01, 0x2EC0, 0x2F80, 0xEF41,
    0x2D00, 0xEDC1, 0xEC81, 0x2C40, 0xE401, 0x24C0, 0x2580, 0xE541, 0x2700, 0xE7C1, 0xE681, 0x2640,
    0x2200, 0xE2C1, 0xE381, 0x2340, 0xE101, 0x21C0, 0x2080, 0xE041, 0xA001, 0x60C0, 0x6180, 0xA141,
    0x6300, 0xA3C1, 0xA281, 0x6240, 0x6600, 0xA6C1, 0xA781, 0x6740, 0xA501, 0x65C0, 0x6480, 0xA441,
    0x6C00, 0xACC1, 0xAD81, 0x6D40, 0xAF01, 0x6FC0, 0x6E80, 0xAE41, 0xAA01, 0x6AC0, 0x6B80, 0xAB41,
    0x6900, 0xA9C1, 0xA881, 0x6840, 0x7800, 0xB8C1, 0xB981, 0x7940, 0xBB01, 0x7BC0, 0x7A80, 0xBA41,
    0xBE01, 0x7EC0, 0x7F80, 0xBF41, 0x7D00, 0xBDC1, 0xBC81, 0x7C40, 0xB401, 0x74C0, 0x7580, 0xB541,
    0x7700, 0xB7C1, 0xB681, 0x7640, 0x7200, 0xB2C1, 0xB381, 0x7340, 0xB101, 0x71C0, 0x7080, 0xB041,
    0x5000, 0x90C1, 0x9181, 0x5140, 0x9301, 0x53C0, 0x5280, 0x9241, 0x9601, 0x56C0, 0x5780, 0x9741,
    0x5500, 0x95C1, 0x9481, 0x5440, 0x9C01, 0x5CC0, 0x5D80, 0x9D41, 0x5F00, 0x9FC1, 0x9E81, 0x5E40,
    0x5A00, 0x9AC1, 0x9B81, 0x5B40, 0x9901, 0x59C0, 0x5880, 0x9841, 0x8801, 0x48C0, 0x4980, 0x8941,
    0x4B00, 0x8BC1, 0x8A81, 0x4A40, 0x4E00, 0x8EC1, 0x8F81, 0x4F40, 0x8D01, 0x4DC0, 0x4C80, 0x8C41,
    0x4400, 0x84C1, 0x8581, 0x4540, 0x8701, 0x47C0, 0x4680, 0x8641, 0x8201, 0x42C0, 0x4380, 0x8341,
    0x4100, 0x81C1, 0x8081, 0x4040,
];

pub const R605AV_576DA0_OK_LEN: i32 = 6;
pub const R605AV_576DA0_MAX_VALUE: u32 = 0x7F;

pub fn r605av_576da0_crc(data: &[u8], table: &[u16; 256]) -> u16 {
    let mut i: u32 = 64490;
    for &b in data {
        i = (table[((b as u32) ^ (i & 0xFF)) as usize] as u32) ^ (i >> 8);
    }
    (i & 0xFFFF) as u16
}

/// The six bytes written at header+12.  Bytes 4/5 are the CRC16 of the first
/// six bytes with 4/5 zeroed (sub_576C20 clears them before sub_574A60).
pub fn r605av_576da0_message(value: u32, v3: u8, table: &[u16; 256]) -> [u8; 6] {
    let mut msg = [0xFEu8, 0, (value & 0xFF) as u8, v3, 0, 0];
    let c = r605av_576da0_crc(&msg, table);
    msg[4] = (c >> 8) as u8;
    msg[5] = c as u8;
    msg
}

pub fn r605av_576da0_result(transport_result: i32) -> bool {
    transport_result == R605AV_576DA0_OK_LEN
}

pub fn r605av_576da0_header8(transport_result: i32, value: u32, sound_word: u16) -> u32 {
    if transport_result == R605AV_576DA0_OK_LEN && value <= R605AV_576DA0_MAX_VALUE {
        sound_word as u32
    } else {
        0
    }
}

/// The low byte returned by the verified helper sub_576C80 (0x576C80):
/// `(v - 1) & 0x7F`, with `v` = the 56E200 comparator result when the voice
/// list at voice+0x78 has a head, otherwise the voice+0x74 fallback.
/// Round650's oracle drives the real helper code instead of the old 0x2A stub.
pub fn r650_576da0_v3(list_cmp: Option<u32>, fallback: u32) -> u8 {
    let v = list_cmp.unwrap_or(fallback);
    (v.wrapping_sub(1) & 0x7F) as u8
}

/// (value, ret, header+8) for the 5 dump-code oracle runs; the voice was a
/// scratch structure (sub_576C80 stubbed to 0x2A) because 7/7 dumps have
/// dword_9EC374=dword_9EC358=0 and dword_5C7A10=1 (no live voice object).
pub const R605AV_576DA0_ORACLE_VALUES: [u32; 5] = [0x7F, 0x80, 0xFB, 0xFF, 0x00];
pub const R605AV_576DA0_ORACLE_MSG: [[u8; 6]; 5] = [
    [254, 0, 127, 42, 220, 222],
    [254, 0, 128, 42, 200, 238],
    [254, 0, 251, 42, 44, 246],
    [254, 0, 255, 42, 28, 247],
    [254, 0, 0, 42, 8, 199],
];
pub const R605AV_576DA0_ORACLE_W8: [u32; 5] = [0x43F, 0x0, 0x0, 0x0, 0x43F];
pub const R605AV_576DA0_ORACLE_RET: [i32; 5] = [1, 1, 1, 1, 1];

/// Transport returning 5: ret=0, header+8=0, message bytes still built.
pub const R605AV_576DA0_SHORT_VALUES: [u32; 2] = [0x7F, 0x80];
pub const R605AV_576DA0_SHORT_MSG: [[u8; 6]; 2] =
    [[254, 0, 127, 42, 220, 222], [254, 0, 128, 42, 200, 238]];
pub const R605AV_576DA0_SHORT_RET: [i32; 2] = [0, 0];

/// Code-byte constants read from the dump at 0x576DC4 / 0x576DEB / 0x576DFB.
pub const R605AV_576DA0_FE_BYTES: [u8; 4] = [0xC6, 0x41, 0x0C, 0xFE];
pub const R605AV_576DA0_CMP7F_BYTES: [u8; 4] = [0x83, 0x3C, 0x24, 0x7F];
pub const R605AV_576DA0_NO_VOICE_ID_COUNTER: u32 = 1;

// ---- Round 649: the voice ctor never ran in any of the seven dumps --------
/// 0x5C7A10 is 1 in the PE .data image (VA 0x5C7A10, file offset 0x1C6010)
/// and is only read + incremented by the voice ctor at 0x577471 / 0x57747A.
/// It is still 1 in 7/7 dumps, so sub_577360 was never called: the two lists
/// 0x9EC374 / 0x9EC358 and the whole 0x9EC340..0x9EC3A0 area are zero.
pub const R649_576DA0_VOICE_COUNTER: [u32; 7] = [1; 7];
pub const R649_576DA0_COUNTER_PE_INITIAL: u32 = 1;
pub const R649_576DA0_LIST_AREA_NONZERO_DWORDS: [u32; 7] = [0; 7];
/// Writable-memory references to the sound-descriptor class records
/// 0x5C7A14 / 0x5C79F8 (0x557390 stores the class pointer at [object+8])
/// and to 0x5C7A18: 0 / 0 / 0 in 7/7.  The three 0x5C7A14 hits in the whole
/// image are code immediates (0x55F3F5, 0x55F620, 0x572170) only.
pub const R649_576DA0_WRITABLE_CLASS_REFS: [[u32; 3]; 7] = [[0; 3]; 7];
/// Post-call return addresses 0x576E59 / 0x57782E / 0x5778A7 in the 304 TEB
/// stacks (19,695,720 bytes): 0 hits.
pub const R649_576DA0_STACK_RET_HITS: [u32; 7] = [0; 7];

// ---- Round 650 a3: 7-dump observed-state oracle with the REAL helpers ------
// 576DA0 + 576C80 + 56E200 + 576C20 + 574A60 (CRC) all execute from the
// dump bytes; only the IAT critical sections, the transport and the 56E200
// comparator are stubs.  cmp = -1 means the voice list head is NULL (then
// voice+0x74 fallback is used).  Name order == docs/data/round650_a3_oracle.json.
pub const R650_576DA0_HELPER_EA: [u32; 5] = [
    0x0057_6C80,
    0x0056_E200,
    0x0057_6C20,
    0x0057_4A60,
    0x0057_6E30,
];
pub const R650_576DA0_ORACLE_NAMES: [&str; 14] = [
    "empty_list_fallback_2b",
    "cmp_returns_01",
    "cmp_returns_81",
    "cmp_returns_80",
    "cmp_returns_00",
    "cmp_returns_100",
    "fallback_80",
    "value_80_ok_no_header8",
    "value_ff_ok_no_header8",
    "transport_5",
    "desc2e_zero",
    "desc2e_ffff",
    "value_17f",
    "value_180",
];
pub const R650_576DA0_ORACLE_VALUES: [u32; 14] = [
    0x7F, 0x10, 0x7F, 0x0, 0x7F, 0x7F, 0x7F, 0x80, 0xFF, 0x7F, 0x7F, 0x7F, 0x17F, 0x180,
];
pub const R650_576DA0_ORACLE_TRANSPORT: [i32; 14] = [6, 6, 6, 6, 6, 6, 6, 6, 6, 5, 6, 6, 6, 6];
/// Comparator return (56E200); -1 = empty list -> voice+0x74 fallback.
pub const R650_576DA0_ORACLE_CMP: [i32; 14] =
    [-1, 1, 129, 128, 0, 256, -1, -1, -1, -1, -1, -1, -1, -1];
pub const R650_576DA0_ORACLE_FALLBACK: [u32; 14] = [
    0x2B, 0x2B, 0x2B, 0x2B, 0x2B, 0x2B, 0x80, 0x2B, 0x2B, 0x2B, 0x2B, 0x2B, 0x2B, 0x2B,
];
pub const R650_576DA0_ORACLE_DESC2E: [u32; 14] = [
    0x1234, 0xAB, 0xCD, 0xEF, 0x1, 0x2, 0x3, 0x4, 0x5, 0x6, 0x0, 0xFFFF, 0x7, 0x8,
];
pub const R650_576DA0_ORACLE_DESC30: [u32; 14] = [
    0x43F, 0x1111, 0x2222, 0x3333, 0x4444, 0x5555, 0x6666, 0x7777, 0x8888, 0x9999, 0xAAAA, 0xBBBB,
    0xCCCC, 0xDDDD,
];
pub const R650_576DA0_ORACLE_V3: [u8; 14] = [
    0x2A, 0x00, 0x00, 0x7F, 0x7F, 0x7F, 0x7F, 0x2A, 0x2A, 0x2A, 0x2A, 0x2A, 0x2A, 0x2A,
];
pub const R650_576DA0_ORACLE_RET: [u32; 14] = [1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1];
pub const R650_576DA0_ORACLE_HEADER8: [u32; 14] = [
    0x43F, 0x1111, 0x2222, 0x3333, 0x4444, 0x5555, 0x6666, 0x0, 0x0, 0x0, 0xAAAA, 0xBBBB, 0x0, 0x0,
];
pub const R650_576DA0_ORACLE_VOICE28: [u32; 14] = [
    0x1234, 0xAB, 0xCD, 0xEF, 0x1, 0x2, 0x3, 0x4, 0x5, 0x6, 0x0, 0xFFFF, 0x7, 0x8,
];
pub const R650_576DA0_ORACLE_MSG: [[u8; 6]; 14] = [
    [254, 0, 127, 42, 220, 222],
    [254, 0, 16, 0, 0, 226],
    [254, 0, 127, 0, 20, 255],
    [254, 0, 0, 127, 24, 215],
    [254, 0, 127, 127, 204, 206],
    [254, 0, 127, 127, 204, 206],
    [254, 0, 127, 127, 204, 206],
    [254, 0, 128, 42, 200, 238],
    [254, 0, 255, 42, 28, 247],
    [254, 0, 127, 42, 220, 222],
    [254, 0, 127, 42, 220, 222],
    [254, 0, 127, 42, 220, 222],
    [254, 0, 127, 42, 220, 222],
    [254, 0, 128, 42, 200, 238],
];
/// Caller 576E30 (44 B, sha256 b97af193..): refcount write-back observed in the
/// same 7-dump oracle; 0xFFFFFFFF is old=0 minus 1.
pub const R650_576DA0_CALLER_NAMES: [&str; 5] = [
    "refcount0_sends",
    "refcount1_no_call",
    "refcount5_no_call",
    "refcount0_transport5",
    "null_request",
];
pub const R650_576DA0_CALLER_OLD: [u32; 5] = [0, 1, 5, 0, 0];
pub const R650_576DA0_CALLER_VALUE: [u32; 5] = [0x1234, 0x1234, 0x1234, 0x7F, 0x0];
pub const R650_576DA0_CALLER_RET: [u32; 5] = [1, 1, 1, 0, 1];
pub const R650_576DA0_CALLER_REQ8: [u32; 5] =
    [0xFFFFFFFF, 0x00000000, 0x00000004, 0xFFFFFFFF, 0x00000000];
pub const R650_576DA0_CALLER_HEADER8: [u32; 5] = [0x43F, 0x0, 0x0, 0x0, 0x0];
pub const R650_576DA0_CALLER_TRANSPORT_CALLS: [u32; 5] = [1, 0, 0, 1, 0];

// ===================== sub_47F1C0 @ 0x0047F1C0 =====================
// Name lookup in the 99-entry table at 0x5B482C (5 dwords/entry: name ptr,
// +4, +8, +0xC value, +0x10): linear strcmp scan, null name terminates;
// returns entry[+0xC] (0 when not found / a1==NULL).  a2 (ECX) is unused.

pub const R605AV_47F1C0_TABLE: [(&str, u32); 99] = [
    ("multUserGrid", 0x00000000),
    ("multracetype", 0x00000000),
    ("tiers", 0x0068BC74),
    ("circuits", 0x00000000),
    ("crstand", 0x00000000),
    ("crupgrd", 0x00000000),
    ("tracks", 0x00000000),
    ("trackloc", 0x00000000),
    ("weather", 0x00000000),
    ("laps", 0x00000000),
    ("direction", 0x00000000),
    ("mirrored", 0x00000000),
    ("night", 0x00000000),
    ("owned", 0x0067945C),
    ("abs", 0x00000000),
    ("trans", 0x00000000),
    ("trans2", 0x00000000),
    ("cars", 0x005B2F08),
    ("car2", 0x005B2F08),
    ("circShowRoom", 0x005B2FCC),
    ("carShowcase", 0x005B2F08),
    ("carCompare1", 0x005B2F08),
    ("carCompare2", 0x005B2F08),
    ("opcars", 0x005B30FC),
    ("convertible", 0x00000000),
    ("convertible2", 0x00000000),
    ("racetype", 0x00000000),
    ("gamelevel", 0x00000000),
    ("HPmode", 0x00000000),
    ("level", 0x00000000),
    ("DownloadWebSite", 0x00000000),
    ("statsmode", 0x00000000),
    ("downforce", 0x00000000),
    ("sensitivity", 0x00000000),
    ("brakebias", 0x00000000),
    ("bgearratios", 0x00000000),
    ("ai", 0x00000000),
    ("braking", 0x00000000),
    ("collision", 0x00000000),
    ("traction", 0x00000000),
    ("damageassist", 0x00000000),
    ("copassist", 0x00000000),
    ("traffic", 0x00000000),
    ("oppnumber", 0x00000000),
    ("classLimiter", 0x00000000),
    ("winsize", 0x00000000),
    ("tripplebuffer", 0x00000000),
    ("carchrome", 0x00000000),
    ("carlight", 0x00000000),
    ("cardetail", 0x00000000),
    ("sfxlevel", 0x00000000),
    ("hrzlevel", 0x00000000),
    ("viewlevel", 0x00000000),
    ("zbuffer", 0x00000000),
    ("viewangle", 0x00000000),
    ("projtex", 0x00000000),
    ("tbuffer", 0x00000000),
    ("perspect", 0x00000000),
    ("widescreen", 0x00000000),
    ("foglist", 0x00000000),
    ("lensflare", 0x00000000),
    ("hudPlayerList", 0x00000000),
    ("hudOnOffList", 0x00000000),
    ("presetList", 0x00000000),
    ("speedoList", 0x00000000),
    ("tachList", 0x00000000),
    ("mapList", 0x00000000),
    ("feMapList", 0x00000000),
    ("splitTimeList", 0x00000000),
    ("hudDamageList", 0x00000000),
    ("opponentList", 0x00000000),
    ("copRadarList", 0x00000000),
    ("rearViewList", 0x00000000),
    ("enginesound", 0x00000000),
    ("tunenames", 0x00000000),
    ("tunenamesCD", 0x00000000),
    ("audiotest", 0x00000000),
    ("musictype", 0x00000000),
    ("menutunes", 0x00000000),
    ("menutunesCD", 0x00000000),
    ("audiomode", 0x00000000),
    ("loads", 0x00000000),
    ("camera1", 0x00000000),
    ("camera2", 0x00000000),
    ("camera3", 0x00000000),
    ("camera4", 0x00000000),
    ("rectrk", 0x00000000),
    ("reclap", 0x00000000),
    ("posttitle", 0x00000000),
    ("compare", 0x00000000),
    ("compcat", 0x00000000),
    ("audfeedtime", 0x00000000),
    ("audfeedpos", 0x00000000),
    ("audfeedspeed", 0x00000000),
    ("dzjoylist", 0x005B380C),
    ("glamInt", 0x00000000),
    ("PPPages", 0x00000000),
    ("creditmode", 0x00000000),
    ("collisions", 0x00000000),
];

pub const R605AV_47F1C0_TERMINATOR_IDX: usize = 99;
pub const R605AV_47F1C0_TERMINATOR_PTR: u32 = 0;
/// First 8 dwords at the +0xC pointer of the `cars` entry (0x5B2F08): a colour
/// palette (0xFF alpha).  `tiers` (0x68BC74) and `owned` (0x67945C) point at
/// zero-initialised palettes in these dumps; all ten non-null values are
/// palette pointers, the other 89 entries return 0.
pub const R605AV_47F1C0_CARS_PALETTE: [u32; 8] = [
    0xFF1A7C6B, 0xFF1A7C6B, 0xFF908080, 0xFF908080, 0xFF1A7C6B, 0xFF1A7C6B, 0xFF1A7C6B, 0xFF1A7C6B,
];
pub const R605AV_47F1C0_TIERS_POINTER: u32 = 0x0068_BC74;
pub const R605AV_47F1C0_OWNED_POINTER: u32 = 0x0067_945C;

/// Mirror of sub_47F1C0: `name` is the EAX string argument, `table` is the
/// 99-entry slice (the null terminator follows the slice).
pub fn r605av_47f1c0(name: Option<&str>, table: &[(&str, u32)]) -> u32 {
    let Some(name) = name else { return 0 };
    let mut i = 0usize;
    while i < table.len() && table[i].0 != name {
        i += 1;
    }
    if i < table.len() {
        table[i].1
    } else {
        0
    }
}

// ===================== sub_476DD0 @ 0x00476DD0 =====================
// Filter predicate over a 0x20-byte condition record: op=*(a2+0x18),
// target=*(a2+0x1C); a1 is an index into the 50-entry record cache 0x68A094.
// op0: +896==target; op1: +896>=target; op3: +796==target; op4: +800==target;
// op6: always 0; op2/5/7+ (default): always 1.

/// (v896, v796, v800) for the 23 live records in dword_68A094[0..23] (7/7 dumps
/// identical: pairfinal and dialog oracle tables are equal).
pub const R605AV_476DD0_RECORDS: [(i32, i32, i32); 23] = [
    (1, 6, 7),
    (3, 3, 7),
    (2, 41, 9),
    (1, 42, 8),
    (2, 5, 9),
    (2, 19, 9),
    (1, 31, 0),
    (1, 1, 0),
    (2, 35, 6),
    (0, 39, -1),
    (1, 16, 1),
    (0, 2, 5),
    (0, 18, 3),
    (3, 4, 3),
    (2, 13, 10),
    (1, 14, 8),
    (1, 22, -1),
    (2, 20, -1),
    (2, 32, -1),
    (1, 36, -1),
    (0, 49, -1),
    (1, 12, -1),
    (255, 33, -1),
];

/// 12 oracle queries per record, from the dumped sub_476DD0 body:
/// (0,v896),(0,v896+1),(1,v896),(1,v896+1),(1,v896-1),(3,v796),(3,v796+1),
/// (4,v800),(4,v800+1),(6,0),(2,0),(7,0).  Result bytes.
pub const R605AV_476DD0_ORACLE: [[u8; 12]; 23] = [
    [1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1],
    [1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1],
    [1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1],
    [1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1],
    [1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1],
    [1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1],
    [1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1],
    [1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1],
    [1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1],
    [1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1],
    [1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1],
    [1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1],
    [1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1],
    [1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1],
    [1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1],
    [1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1],
    [1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1],
    [1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1],
    [1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1],
    [1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1],
    [1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1],
    [1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1],
    [1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1],
];

pub fn r605av_476dd0(op: i32, target: i32, v473030: i32, v472920: i32, v4728d0: i32) -> i32 {
    match op {
        0 => (v473030 == target) as i32,
        1 => (v473030 >= target) as i32,
        3 => (v472920 == target) as i32,
        4 => (v4728d0 == target) as i32,
        6 => 0,
        _ => 1,
    }
}

// ===================== sub_477590 @ 0x00477590 =====================
// if dword_7C4BEC==1: for i in 0..38, if low_byte(dword_7C4770[i])==0 && i<dword_68C340
//   return 0; else return 1.
// else: for j in 0..19, if low_byte(dword_7C4724[j])==0 return 0; else return 1.

pub const R605AV_477590_FLAG: [u32; 7] = [0; 7]; // dword_7C4BEC
pub const R605AV_477590_LIMIT: [u32; 7] = [0; 7]; // dword_68C340
pub const R605AV_477590_FLAGS19: [[u32; 19]; 7] = [
    [
        0x0080FF01, 0x007F0001, 0x017F0001, 0x0180FF01, 0x00000002, 0x00000202, 0x00000302,
        0x00000102, 0x00000402, 0x42003004, 0x00000502, 0x00000602, 0x00000702, 0x2C003304,
        0x2E003404, 0x4E003104, 0x57001104, 0x4A002404, 0x4B002504,
    ],
    [
        0x0080FF01, 0x007F0001, 0x017F0001, 0x0180FF01, 0x00000002, 0x00000202, 0x00000302,
        0x00000102, 0x00000402, 0x42003004, 0x00000502, 0x00000602, 0x00000702, 0x2C003304,
        0x2E003404, 0x4E003104, 0x57001104, 0x4A002404, 0x4B002504,
    ],
    [
        0x0080FF01, 0x007F0001, 0x017F0001, 0x0180FF01, 0x00000002, 0x00000202, 0x00000302,
        0x00000102, 0x00000402, 0x42003004, 0x00000502, 0x00000602, 0x00000702, 0x2C003304,
        0x2E003404, 0x4E003104, 0x57001104, 0x4A002404, 0x4B002504,
    ],
    [
        0x0080FF01, 0x007F0001, 0x017F0001, 0x0180FF01, 0x00000002, 0x00000202, 0x00000302,
        0x00000102, 0x00000402, 0x42003004, 0x00000502, 0x00000602, 0x00000702, 0x2C003304,
        0x2E003404, 0x4E003104, 0x57001104, 0x4A002404, 0x4B002504,
    ],
    [
        0x0080FF01, 0x007F0001, 0x017F0001, 0x0180FF01, 0x00000002, 0x00000202, 0x00000302,
        0x00000102, 0x00000402, 0x42003004, 0x00000502, 0x00000602, 0x00000702, 0x2C003304,
        0x2E003404, 0x4E003104, 0x57001104, 0x4A002404, 0x4B002504,
    ],
    [
        0x0080FF01, 0x007F0001, 0x017F0001, 0x0180FF01, 0x00000002, 0x00000202, 0x00000302,
        0x00000102, 0x00000402, 0x42003004, 0x00000502, 0x00000602, 0x00000702, 0x2C003304,
        0x2E003404, 0x4E003104, 0x57001104, 0x4A002404, 0x4B002504,
    ],
    [
        0x0080FF01, 0x007F0001, 0x017F0001, 0x0180FF01, 0x00000002, 0x00000202, 0x00000302,
        0x00000102, 0x00000402, 0x42003004, 0x00000502, 0x00000602, 0x00000702, 0x2C003304,
        0x2E003404, 0x4E003104, 0x57001104, 0x4A002404, 0x4B002504,
    ],
];
pub const R605AV_477590_FLAGS38: [[u32; 38]; 7] = [
    [
        0x0080FF01, 0x007F0001, 0x017F0001, 0x0180FF01, 0x00000002, 0x00000202, 0x00000302,
        0x00000102, 0x00000402, 0x45001204, 0x00000502, 0x00000602, 0x00000702, 0x43002E04,
        0x56002F04, 0x4E003104, 0x42003004, 0x48002304, 0x3F003504, 0x00004D04, 0x00004B04,
        0x00004804, 0x00005004, 0x00005204, 0x00004904, 0x00005104, 0x4B002504, 0x4D003204,
        0x00004704, 0x00004F04, 0x50001904, 0x4C002604, 0x2C003304, 0x2E003404, 0x4F001804,
        0x49001704, 0x4A002404, 0x3A002704,
    ],
    [
        0x0080FF01, 0x007F0001, 0x017F0001, 0x0180FF01, 0x00000002, 0x00000202, 0x00000302,
        0x00000102, 0x00000402, 0x45001204, 0x00000502, 0x00000602, 0x00000702, 0x43002E04,
        0x56002F04, 0x4E003104, 0x42003004, 0x48002304, 0x3F003504, 0x00004D04, 0x00004B04,
        0x00004804, 0x00005004, 0x00005204, 0x00004904, 0x00005104, 0x4B002504, 0x4D003204,
        0x00004704, 0x00004F04, 0x50001904, 0x4C002604, 0x2C003304, 0x2E003404, 0x4F001804,
        0x49001704, 0x4A002404, 0x3A002704,
    ],
    [
        0x0080FF01, 0x007F0001, 0x017F0001, 0x0180FF01, 0x00000002, 0x00000202, 0x00000302,
        0x00000102, 0x00000402, 0x45001204, 0x00000502, 0x00000602, 0x00000702, 0x43002E04,
        0x56002F04, 0x4E003104, 0x42003004, 0x48002304, 0x3F003504, 0x00004D04, 0x00004B04,
        0x00004804, 0x00005004, 0x00005204, 0x00004904, 0x00005104, 0x4B002504, 0x4D003204,
        0x00004704, 0x00004F04, 0x50001904, 0x4C002604, 0x2C003304, 0x2E003404, 0x4F001804,
        0x49001704, 0x4A002404, 0x3A002704,
    ],
    [
        0x0080FF01, 0x007F0001, 0x017F0001, 0x0180FF01, 0x00000002, 0x00000202, 0x00000302,
        0x00000102, 0x00000402, 0x45001204, 0x00000502, 0x00000602, 0x00000702, 0x43002E04,
        0x56002F04, 0x4E003104, 0x42003004, 0x48002304, 0x3F003504, 0x00004D04, 0x00004B04,
        0x00004804, 0x00005004, 0x00005204, 0x00004904, 0x00005104, 0x4B002504, 0x4D003204,
        0x00004704, 0x00004F04, 0x50001904, 0x4C002604, 0x2C003304, 0x2E003404, 0x4F001804,
        0x49001704, 0x4A002404, 0x3A002704,
    ],
    [
        0x0080FF01, 0x007F0001, 0x017F0001, 0x0180FF01, 0x00000002, 0x00000202, 0x00000302,
        0x00000102, 0x00000402, 0x45001204, 0x00000502, 0x00000602, 0x00000702, 0x43002E04,
        0x56002F04, 0x4E003104, 0x42003004, 0x48002304, 0x3F003504, 0x00004D04, 0x00004B04,
        0x00004804, 0x00005004, 0x00005204, 0x00004904, 0x00005104, 0x4B002504, 0x4D003204,
        0x00004704, 0x00004F04, 0x50001904, 0x4C002604, 0x2C003304, 0x2E003404, 0x4F001804,
        0x49001704, 0x4A002404, 0x3A002704,
    ],
    [
        0x0080FF01, 0x007F0001, 0x017F0001, 0x0180FF01, 0x00000002, 0x00000202, 0x00000302,
        0x00000102, 0x00000402, 0x45001204, 0x00000502, 0x00000602, 0x00000702, 0x43002E04,
        0x56002F04, 0x4E003104, 0x42003004, 0x48002304, 0x3F003504, 0x00004D04, 0x00004B04,
        0x00004804, 0x00005004, 0x00005204, 0x00004904, 0x00005104, 0x4B002504, 0x4D003204,
        0x00004704, 0x00004F04, 0x50001904, 0x4C002604, 0x2C003304, 0x2E003404, 0x4F001804,
        0x49001704, 0x4A002404, 0x3A002704,
    ],
    [
        0x0080FF01, 0x007F0001, 0x017F0001, 0x0180FF01, 0x00000002, 0x00000202, 0x00000302,
        0x00000102, 0x00000402, 0x45001204, 0x00000502, 0x00000602, 0x00000702, 0x43002E04,
        0x56002F04, 0x4E003104, 0x42003004, 0x48002304, 0x3F003504, 0x00004D04, 0x00004B04,
        0x00004804, 0x00005004, 0x00005204, 0x00004904, 0x00005104, 0x4B002504, 0x4D003204,
        0x00004704, 0x00004F04, 0x50001904, 0x4C002604, 0x2C003304, 0x2E003404, 0x4F001804,
        0x49001704, 0x4A002404, 0x3A002704,
    ],
];
pub const R605AV_477590_ORACLE: [i32; 7] = [1, 1, 1, 1, 1, 1, 1];

pub fn r605av_477590(flag: i32, flags38: &[u32; 38], limit: i32, flags19: &[u32; 19]) -> i32 {
    if flag == 1 {
        for i in 0..38 {
            if (flags38[i] & 0xFF) == 0 && (i as i32) < limit {
                return 0;
            }
        }
    } else {
        for j in 0..19 {
            if (flags19[j] & 0xFF) == 0 {
                return 0;
            }
        }
    }
    1
}

// ===================== __InitAccessH__0 @ 0x00569624 =====================
// Legacy handle-slot registration: lock ([0x5C5F80]=0x560B04 ret), scan the
// count (=dword_5C6CE4) slots at dword_5C6CE0 for the first zero, store the
// handle (EAX), unlock, return its index; if none, realloc((count+1)*4),
// store at [count], count+=1, return count-1.  The ESI argument is unused.

pub const R605AV_569624_COUNTS: [i32; 7] = [11; 7];
pub const R605AV_569624_PTRS: [u32; 7] = [
    0x001C7AA0, 0x001E7848, 0x001E7848, 0x001F7830, 0x001E7830, 0x001F7760, 0x001E7770,
];
pub const R605AV_569624_TABLES: [[u32; 11]; 7] = [
    [
        0x000003B8, 0x000003BC, 0x000003C0, 0x000003C8, 0x000003CC, 0x000003D0, 0x000003D4,
        0x000003D8, 0x000003DC, 0x000003E0, 0x00000000,
    ],
    [
        0x000000F8, 0x00000100, 0x00000104, 0x000001A0, 0x000001A4, 0x000001A8, 0x000001AC,
        0x000001B0, 0x000001B4, 0x000001B8, 0x00000000,
    ],
    [
        0x00000100, 0x00000108, 0x0000010C, 0x00000198, 0x0000019C, 0x000001A0, 0x000001A4,
        0x000001A8, 0x000001AC, 0x000001B0, 0x00000000,
    ],
    [
        0x00000190, 0x00000198, 0x0000019C, 0x000001A0, 0x000001A4, 0x000001A8, 0x000001AC,
        0x000001B0, 0x000001B4, 0x000001B8, 0x00000000,
    ],
    [
        0x00000198, 0x000001A0, 0x000001A4, 0x000001B4, 0x000001B8, 0x000001BC, 0x000001C0,
        0x000001C4, 0x000001C8, 0x000001CC, 0x00000000,
    ],
    [
        0x00000304, 0x000002E8, 0x00000314, 0x00000188, 0x0000018C, 0x00000190, 0x00000194,
        0x00000198, 0x0000019C, 0x000001A0, 0x00000000,
    ],
    [
        0x00000328, 0x00000344, 0x000002B8, 0x00000184, 0x00000188, 0x0000018C, 0x00000190,
        0x00000194, 0x00000198, 0x0000019C, 0x00000000,
    ],
];
pub const R605AV_569624_ORACLE_RET: [usize; 7] = [10; 7];
pub const R605AV_569624_TEST_HANDLE: u32 = 0xDEAD_BEEF;

/// Mirror of __InitAccessH__0: first zero slot is reused, else append.
pub fn r605av_569624_register(slots: &mut Vec<u32>, handle: u32) -> usize {
    if let Some(i) = slots.iter().position(|&x| x == 0) {
        slots[i] = handle;
        i
    } else {
        slots.push(handle);
        slots.len() - 1
    }
}

// ===================== sub_44E0D0 @ 0x0044E0D0 =====================
// if *(i32*)(r+0x200) > 0: *(i32*)(r+0xF4) = 0;
// else: v = (dword_7C4CF0 ? dword_65A9D0 - *(i32*)(r+0xF8) : *(i32*)(r+0xF8))
//             + dword_65A9D0 * *(i32*)(r+0x1FC);
//       *(i32*)(r+0xF4) = v;

pub const R605AV_44E0D0_TICK: i32 = 1087; // dword_65A9D0 = 0x43F in 6/6 race dumps
pub const R605AV_44E0D0_DIRECTION: i32 = 0; // dword_7C4CF0
/// (f200, f1fc, f1f8, pre_f4, post_f4) for the 48 live racers in the six race
/// dumps (8 racers each, dword_661A60=8, pointers dword_661A88[i]).
pub const R605AV_44E0D0_RACERS: [(i32, i32, i32, i32, i32); 48] = [
    (1, 0, 1065, 0, 0),
    (1, 0, 1068, 0, 0),
    (1, 0, 1071, 0, 0),
    (1, 0, 1074, 0, 0),
    (1, 0, 1077, 0, 0),
    (1, 0, 1080, 0, 0),
    (1, 0, 1083, 0, 0),
    (1, 0, 1086, 0, 0),
    (1, 0, 1065, 0, 0),
    (1, 0, 1068, 0, 0),
    (1, 0, 1071, 0, 0),
    (1, 0, 1074, 0, 0),
    (1, 0, 1077, 0, 0),
    (1, 0, 1080, 0, 0),
    (1, 0, 1083, 0, 0),
    (1, 0, 1086, 0, 0),
    (1, 0, 1065, 0, 0),
    (1, 0, 1068, 0, 0),
    (1, 0, 1071, 0, 0),
    (1, 0, 1074, 0, 0),
    (1, 0, 1077, 0, 0),
    (1, 0, 1080, 0, 0),
    (1, 0, 1083, 0, 0),
    (1, 0, 1086, 0, 0),
    (1, 0, 1065, 0, 0),
    (1, 0, 1074, 0, 0),
    (1, 0, 1076, 0, 0),
    (1, 0, 1079, 0, 0),
    (1, 0, 1082, 0, 0),
    (1, 0, 1084, 0, 0),
    (0, 0, 0, 0, 0),
    (0, 0, 3, 3, 3),
    (1, 0, 1065, 0, 0),
    (1, 0, 1074, 0, 0),
    (1, 0, 1076, 0, 0),
    (1, 0, 1080, 0, 0),
    (1, 0, 1082, 0, 0),
    (1, 0, 1084, 0, 0),
    (0, 0, 1, 1, 1),
    (0, 0, 4, 4, 4),
    (1, 0, 1065, 0, 0),
    (1, 0, 1068, 0, 0),
    (1, 0, 1071, 0, 0),
    (1, 0, 1074, 0, 0),
    (1, 0, 1077, 0, 0),
    (1, 0, 1080, 0, 0),
    (1, 0, 1083, 0, 0),
    (1, 0, 1086, 0, 0),
];

pub fn r605av_44e0d0(over: i32, field_1fc: i32, field_f8: i32, tick: i32, direction: i32) -> i32 {
    if over > 0 {
        0
    } else {
        let base = if direction != 0 {
            tick.wrapping_sub(field_f8)
        } else {
            field_f8
        };
        base.wrapping_add(tick.wrapping_mul(field_1fc))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r605av_code_hashes_pin_all_eight_bodies() {
        assert_eq!(R605AV_CODE.len(), 8);
        let mut hashes = std::collections::BTreeSet::new();
        for &(_, _, size, sha, fnv) in &R605AV_CODE {
            assert!(size > 0);
            assert_eq!(sha.len(), 64);
            assert_ne!(fnv, 0);
            hashes.insert(sha);
        }
        assert_eq!(hashes.len(), 8);
        assert_eq!(
            R605AV_CODE[0].3,
            "ee579983da7ab81eefffcb0ac957e783041cc09fb73e1edc172554b09e60210a"
        );
    }

    #[test]
    fn r605av_43a8a0_basis_bits_match_dump_oracle() {
        assert_eq!(
            r605av_43a8a0_bits(R605AV_43A8A0_SRC_BITS),
            R605AV_43A8A0_ORACLE_BITS
        );
        assert_eq!(
            &R605AV_43A8A0_ORACLE_BITS[3..6],
            &R605AV_43A8A0_SRC_BITS[3..6]
        );
        for i in [0usize, 1, 2, 6, 7, 8] {
            assert_eq!(
                R605AV_43A8A0_ORACLE_BITS[i],
                R605AV_43A8A0_SRC_BITS[i] ^ 0x8000_0000
            );
        }
        assert_eq!(R605AV_43A8A0_SRC_BITS[0], 0xBF16_1377);
        assert_eq!(R605AV_43A8A0_SRC_BITS[1], 0x34C8_0000);
        assert_eq!(R605AV_43A8A0_ORACLE_BITS[0], 0x3F16_1377);
        assert_eq!(R605AV_43A8A0_ORACLE_BITS[1], 0xB4C8_0000);
        // pairfinal_state.json camera_pose right/up/forward (f32 values printed as f64)
        let sj: [f32; 9] = [
            -0.5862345099449158,
            3.725290298461914e-07,
            -0.8100292682647705,
            0.1021728515625,
            0.991973876953125,
            -0.073944091796875,
            0.8035888671875,
            -0.12615966796875,
            -0.581573486328125,
        ];
        let sj_bits: [u32; 9] = std::array::from_fn(|i| sj[i].to_bits());
        assert_eq!(sj_bits, R605AV_43A8A0_SRC_BITS);
        let src: [f32; 9] = std::array::from_fn(|i| f32::from_bits(R605AV_43A8A0_SRC_BITS[i]));
        let out = r605av_43a8a0(src);
        let out_bits: [u32; 9] = std::array::from_fn(|i| out[i].to_bits());
        assert_eq!(out_bits, R605AV_43A8A0_ORACLE_BITS);
        assert_eq!(out[3], src[3]);
        assert_eq!(out[4], src[4]);
        assert_eq!(out[5], src[5]);
    }

    #[test]
    fn r605av_52d8c0_live_strm_state_two_takes_tail_only() {
        for &(name, base, slot, state, f1, f160) in &R605AV_52D8C0_DUMPS {
            assert_eq!(slot, base.wrapping_add(0x19C4), "{name}");
            assert_eq!(state, 2, "{name}");
            assert_eq!(f160, 0xFFFF_FFFF, "{name}");
            let plan = r605av_52d8c0_plan(R605AV_52D8C0_MAGIC, state, f1, f160).unwrap();
            assert!(!plan.loop_while_state_one, "{name}");
            assert!(plan.zero_magic, "{name}");
            assert_eq!(plan.cleanup_stream, f1, "{name}");
            assert_eq!(plan.notify_handle, f160, "{name}");
            assert_eq!(plan.notify_arg, 100, "{name}");
        }
        assert_eq!(R605AV_52D8C0_DUMPS[0].4, 0x00B4_0D40);
        assert_eq!(R605AV_52D8C0_DUMPS[5].4, 0x00A8_0E20);
        assert!(r605av_52d8c0_plan(0, 2, 0, 0).is_none());
        let p1 = r605av_52d8c0_plan(R605AV_52D8C0_MAGIC, 1, 0x00B4_0D40, 0xFFFF_FFFF).unwrap();
        assert!(p1.loop_while_state_one);
        let p3 = r605av_52d8c0_plan(R605AV_52D8C0_MAGIC, 3, 0, 0).unwrap();
        assert!(!p3.loop_while_state_one);
    }

    #[test]
    fn r605av_576da0_message_crc_and_header8_match_dump_oracle() {
        assert_eq!(R605AV_576DA0_CRC_TABLE[1], 0xC0C1);
        assert_eq!(R605AV_576DA0_CRC_TABLE[255], 0x4040);
        for j in 0..5 {
            let value = R605AV_576DA0_ORACLE_VALUES[j];
            let msg = r605av_576da0_message(value, 0x2A, &R605AV_576DA0_CRC_TABLE);
            assert_eq!(msg, R605AV_576DA0_ORACLE_MSG[j], "value {value:#x}");
            assert_eq!(msg[0], 0xFE);
            assert_eq!(msg[1], 0x00);
            assert_eq!(msg[2], (value & 0xFF) as u8);
            assert_eq!(msg[3], 0x2A);
            assert_eq!(R605AV_576DA0_ORACLE_RET[j], 1);
            assert!(r605av_576da0_result(6));
            assert_eq!(
                r605av_576da0_header8(6, value, 0x043F),
                R605AV_576DA0_ORACLE_W8[j]
            );
        }
        assert_eq!(R605AV_576DA0_ORACLE_W8, [0x43F, 0, 0, 0, 0x43F]);
        for j in 0..2 {
            let value = R605AV_576DA0_SHORT_VALUES[j];
            assert_eq!(
                r605av_576da0_message(value, 0x2A, &R605AV_576DA0_CRC_TABLE),
                R605AV_576DA0_SHORT_MSG[j]
            );
            assert_eq!(R605AV_576DA0_SHORT_RET[j], 0);
            assert!(!r605av_576da0_result(5));
            assert_eq!(r605av_576da0_header8(5, value, 0x043F), 0);
        }
        assert_eq!(R605AV_576DA0_FE_BYTES, [0xC6, 0x41, 0x0C, 0xFE]);
        assert_eq!(R605AV_576DA0_CMP7F_BYTES, [0x83, 0x3C, 0x24, 0x7F]);
    }

    /// Round 649 group a5: 0x5C7A10 == 1 is the PE .data initial value and the
    /// ctor is its only writer (read+inc at 0x577471/0x57747A), so sub_577360
    /// never ran in these seven process lifetimes.  The voice lists and the
    /// whole list area are zero, and no object carries a class pointer.
    /// Numbers: docs/data/round649_a5_probe.json (7/7 dumps).
    #[test]
    fn r649_a5_576da0_voice_ctor_never_ran_in_seven_dumps() {
        assert_eq!(R605AV_576DA0_NO_VOICE_ID_COUNTER, 1);
        assert_eq!(R649_576DA0_VOICE_COUNTER, [1; 7]);
        assert_eq!(R649_576DA0_COUNTER_PE_INITIAL, 1);
        assert_eq!(R649_576DA0_LIST_AREA_NONZERO_DWORDS, [0; 7]);
        assert_eq!(R649_576DA0_WRITABLE_CLASS_REFS, [[0; 3]; 7]);
        assert_eq!(R649_576DA0_STACK_RET_HITS, [0; 7]);
        // The statements the scratch-voice oracle pinned still hold.
        assert!(r605av_576da0_result(6));
        assert!(!r605av_576da0_result(5));
        assert_eq!(r605av_576da0_header8(6, 0x7F, 0x043F), 0x043F);
        assert_eq!(r605av_576da0_header8(6, 0x80, 0x043F), 0);
    }

    /// Round 650 group a3: 7/7 dumps ran their own 576DA0 with the REAL helper
    /// chain 576C80 -> 56E200 and 576C20 -> 574A60 (CRC table read from the dump
    /// at 0x5C76A0) and the real caller 576E30, on a scratch voice/descriptor/
    /// header.  14 direct cases + 5 caller cases are identical in all seven
    /// dumps; v3 is now produced by real code instead of the old 0x2A stub.
    /// Live state still has no voice (5C7A10=1, 9EC374=0).
    /// Numbers: docs/data/round650_a3_oracle.json.
    #[test]
    fn r650_a3_576da0_seven_dump_oracle_real_helpers_and_caller() {
        assert_eq!(R605AV_576DA0_CRC_TABLE[1], 0xC0C1);
        assert_eq!(R605AV_576DA0_CRC_TABLE[255], 0x4040);
        assert_eq!(R650_576DA0_ORACLE_NAMES.len(), 14);
        for i in 0..14 {
            let cmp = R650_576DA0_ORACLE_CMP[i];
            let v3 = r650_576da0_v3(
                if cmp == -1 { None } else { Some(cmp as u32) },
                R650_576DA0_ORACLE_FALLBACK[i],
            );
            assert_eq!(
                v3, R650_576DA0_ORACLE_V3[i],
                "{}",
                R650_576DA0_ORACLE_NAMES[i]
            );
            let msg =
                r605av_576da0_message(R650_576DA0_ORACLE_VALUES[i], v3, &R605AV_576DA0_CRC_TABLE);
            assert_eq!(
                msg, R650_576DA0_ORACLE_MSG[i],
                "{}",
                R650_576DA0_ORACLE_NAMES[i]
            );
            assert_eq!(
                r605av_576da0_result(R650_576DA0_ORACLE_TRANSPORT[i]),
                R650_576DA0_ORACLE_RET[i] != 0,
                "{}",
                R650_576DA0_ORACLE_NAMES[i]
            );
            assert_eq!(
                r605av_576da0_header8(
                    R650_576DA0_ORACLE_TRANSPORT[i],
                    R650_576DA0_ORACLE_VALUES[i],
                    R650_576DA0_ORACLE_DESC30[i] as u16
                ),
                R650_576DA0_ORACLE_HEADER8[i],
                "{}",
                R650_576DA0_ORACLE_NAMES[i]
            );
            // 576C80 also stores u16[desc+0x2e] into voice+0x28.
            assert_eq!(
                R650_576DA0_ORACLE_VOICE28[i],
                R650_576DA0_ORACLE_DESC2E[i] & 0xFFFF,
                "{}",
                R650_576DA0_ORACLE_NAMES[i]
            );
        }
        // Real 576C80 semantics: (v - 1) & 0x7F, v = comparator or fallback.
        assert_eq!(r650_576da0_v3(None, 0x2B), 0x2A);
        assert_eq!(r650_576da0_v3(Some(0), 0), 0x7F);
        assert_eq!(r650_576da0_v3(Some(0x80), 0), 0x7F);
        assert_eq!(r650_576da0_v3(Some(0x81), 0), 0x00);
        assert_eq!(r650_576da0_v3(None, 0x80), 0x7F);

        assert_eq!(R650_576DA0_CALLER_NAMES.len(), 5);
        for i in 0..5 {
            let null = R650_576DA0_CALLER_NAMES[i] == "null_request";
            let sends = !null && R650_576DA0_CALLER_OLD[i] == 0;
            assert_eq!(
                R650_576DA0_CALLER_TRANSPORT_CALLS[i] as usize,
                usize::from(sends),
                "{}",
                R650_576DA0_CALLER_NAMES[i]
            );
            assert_eq!(
                R650_576DA0_CALLER_REQ8[i],
                if null {
                    0
                } else {
                    R650_576DA0_CALLER_OLD[i].wrapping_sub(1)
                },
                "{}",
                R650_576DA0_CALLER_NAMES[i]
            );
        }
        assert_eq!(R650_576DA0_CALLER_REQ8[0], 0xFFFF_FFFF);
        assert_eq!(R650_576DA0_CALLER_HEADER8, [0x43F, 0, 0, 0, 0]);
        assert_eq!(R650_576DA0_CALLER_RET, [1, 1, 1, 0, 1]);
    }

    #[test]
    fn r605av_47f1c0_name_table_matches_dump_oracle() {
        let table = &R605AV_47F1C0_TABLE;
        assert_eq!(table.len(), 99);
        assert_eq!(R605AV_47F1C0_TERMINATOR_IDX, 99);
        assert_eq!(R605AV_47F1C0_TERMINATOR_PTR, 0);
        for &(name, value) in table {
            assert_eq!(r605av_47f1c0(Some(name), table), value, "{name}");
        }
        assert_eq!(r605av_47f1c0(Some("nosuchname"), table), 0);
        assert_eq!(r605av_47f1c0(None, table), 0);
        assert_eq!(table[0], ("multUserGrid", 0));
        assert_eq!(table[17], ("cars", 0x005B_2F08));
        assert_eq!(table[18], ("car2", 0x005B_2F08));
        assert_eq!(table[2], ("tiers", R605AV_47F1C0_TIERS_POINTER));
        assert_eq!(table[13], ("owned", R605AV_47F1C0_OWNED_POINTER));
        assert_eq!(
            R605AV_47F1C0_CARS_PALETTE,
            [
                0xFF1A_7C6B,
                0xFF1A_7C6B,
                0xFF90_8080,
                0xFF90_8080,
                0xFF1A_7C6B,
                0xFF1A_7C6B,
                0xFF1A_7C6B,
                0xFF1A_7C6B
            ]
        );
        assert_eq!(table.iter().filter(|&&(_, v)| v != 0).count(), 10);
        assert_eq!(table.iter().filter(|&&(_, v)| v == 0).count(), 89);
    }

    #[test]
    fn r605av_476dd0_23_records_match_12_case_oracle() {
        for (i, &(v896, v796, v800)) in R605AV_476DD0_RECORDS.iter().enumerate() {
            let qs = [
                (0, v896),
                (0, v896 + 1),
                (1, v896),
                (1, v896 + 1),
                (1, v896 - 1),
                (3, v796),
                (3, v796 + 1),
                (4, v800),
                (4, v800 + 1),
                (6, 0),
                (2, 0),
                (7, 0),
            ];
            for (j, &(op, target)) in qs.iter().enumerate() {
                let got = r605av_476dd0(op, target, v896, v796, v800);
                assert_eq!(
                    got as u8, R605AV_476DD0_ORACLE[i][j],
                    "rec {i} q {j} op {op} target {target}"
                );
            }
        }
        assert_eq!(R605AV_476DD0_RECORDS[0], (1, 6, 7));
        assert_eq!(R605AV_476DD0_RECORDS[9], (0, 39, -1));
        assert_eq!(R605AV_476DD0_RECORDS[22], (255, 33, -1));
        assert_eq!(
            R605AV_476DD0_ORACLE[0],
            [1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1]
        );
        assert_eq!(
            R605AV_476DD0_ORACLE[9],
            [1, 0, 1, 0, 1, 1, 0, 1, 0, 0, 1, 1]
        );
    }

    #[test]
    fn r605av_477590_dump_flag_arrays_return_one() {
        for d in 0..7 {
            assert_eq!(R605AV_477590_FLAG[d], 0);
            assert_eq!(R605AV_477590_LIMIT[d], 0);
            assert!(R605AV_477590_FLAGS19[d].iter().all(|v| (v & 0xFF) != 0));
            assert!(R605AV_477590_FLAGS38[d].iter().all(|v| (v & 0xFF) != 0));
            assert_eq!(
                r605av_477590(0, &R605AV_477590_FLAGS38[d], 0, &R605AV_477590_FLAGS19[d]),
                1
            );
            assert_eq!(
                r605av_477590(1, &R605AV_477590_FLAGS38[d], 0, &R605AV_477590_FLAGS19[d]),
                1
            );
            assert_eq!(R605AV_477590_ORACLE[d], 1);
        }
        assert_eq!(R605AV_477590_FLAGS19[0][0], 0x0080_FF01);
        assert_eq!(R605AV_477590_FLAGS19[0][9] & 0xFF, 4);
        let mut f19 = R605AV_477590_FLAGS19[0];
        f19[3] = 0x0080_FF00;
        assert_eq!(r605av_477590(0, &R605AV_477590_FLAGS38[0], 0, &f19), 0);
        let mut f38 = R605AV_477590_FLAGS38[0];
        f38[2] = 0x0000_0100;
        assert_eq!(r605av_477590(1, &f38, 2, &R605AV_477590_FLAGS19[0]), 1);
        assert_eq!(r605av_477590(1, &f38, 3, &R605AV_477590_FLAGS19[0]), 0);
    }

    #[test]
    fn r605av_569624_dump_tables_reuse_slot_ten() {
        for d in 0..7 {
            let table = &R605AV_569624_TABLES[d];
            assert_eq!(R605AV_569624_COUNTS[d], 11);
            assert!(table[..10].iter().all(|&x| x != 0));
            assert_eq!(table[10], 0);
            let mut slots = table.to_vec();
            let idx = r605av_569624_register(&mut slots, R605AV_569624_TEST_HANDLE);
            assert_eq!(idx, 10);
            assert_eq!(idx, R605AV_569624_ORACLE_RET[d]);
            assert_eq!(slots[10], R605AV_569624_TEST_HANDLE);
            assert_eq!(slots.len(), 11);
            assert_eq!(&slots[..10], &table[..10]);
        }
        assert_eq!(R605AV_569624_TABLES[0][0], 0x3B8);
        assert_eq!(R605AV_569624_TABLES[5][0], 0x304);
        // append branch (not observed in the 7/7 dumps: they all have slot 10 free)
        let mut full = vec![7u32, 9, 5];
        assert_eq!(r605av_569624_register(&mut full, 11), 3);
        assert_eq!(full, vec![7, 9, 5, 11]);
        let mut empty: Vec<u32> = Vec::new();
        assert_eq!(r605av_569624_register(&mut empty, 42), 0);
        assert_eq!(empty, vec![42]);
    }

    #[test]
    fn r605av_44e0d0_48_live_racers_match_dump_oracle() {
        assert_eq!(R605AV_44E0D0_RACERS.len(), 48);
        assert_eq!(R605AV_44E0D0_TICK, 1087);
        assert_eq!(R605AV_44E0D0_DIRECTION, 0);
        for &(f200, f1fc, f1f8, pre, post) in &R605AV_44E0D0_RACERS {
            let got = r605av_44e0d0(
                f200,
                f1fc,
                f1f8,
                R605AV_44E0D0_TICK,
                R605AV_44E0D0_DIRECTION,
            );
            assert_eq!(got, post);
            assert_eq!(pre, post);
            let want = if f200 > 0 { 0 } else { f1f8 + 1087 * f1fc };
            assert_eq!(got, want);
        }
        assert_eq!(R605AV_44E0D0_RACERS[0], (1, 0, 1065, 0, 0));
        assert_eq!(R605AV_44E0D0_RACERS[7], (1, 0, 1086, 0, 0));
        assert_eq!(R605AV_44E0D0_RACERS[30], (0, 0, 0, 0, 0));
        assert_eq!(R605AV_44E0D0_RACERS[31], (0, 0, 3, 3, 3));
        assert_eq!(R605AV_44E0D0_RACERS[38], (0, 0, 1, 1, 1));
        assert_eq!(R605AV_44E0D0_RACERS[39], (0, 0, 4, 4, 4));
        // direction != 0 branch: tick - f1f8 + tick*f1fc
        assert_eq!(r605av_44e0d0(0, 1, 10, 1087, 1), 2164);
        assert_eq!(r605av_44e0d0(0, 2, 100, 1087, 0), 2274);
    }
}
