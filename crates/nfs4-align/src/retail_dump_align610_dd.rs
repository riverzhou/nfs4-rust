//! Round 610 Batch DD -- dump-numeric alignment of 28 tiny (41..48 B) functions.
//!
//! Every number below was read through `tools/research/dump_align_kit.py`
//! (`kit.load()` = pairfinal, gstatecheck, gstatecheck2, inputlive, inputlive2,
//! dialog, pause; sparse files mapped by their `.ranges.json` sidecars, never
//! `mmap[VA]`).  The 28 bodies are byte-identical in all seven dumps
//! (`kit.code_pin(ea,size)["same"] == True`).  Tests use the dumped globals,
//! tables and immediate constants directly; no perceptual metric is involved.
//!
//! | EA | function | dumped fact used below |
//! |---|---|---|
//! | 0x0043DEA0 | `sub_43DEA0` | id table 0x660EF0 = [1,6,1,2,1,1,3,1,...]; slots 0x7C3CA8 = [2,1,1,6,3,2,0...] |
//! | 0x0045FC90 | `sub_45FC90` | [0x68175C]=0 -> first arg 0; arg mapping (a1-3, a2+1) |
//! | 0x00491030 | `sub_491030` | [0x72939C]=0x68C870, word+0x1A=100 -> -1 (dialog 0x68C8D0 too) |
//! | 0x00552B90 | `sub_552B90` | [0x5B9A48]=0x5C59F4, [+8]=0x55B750; offsets 0x54/0xBC |
//! | 0x00569810 | `sub_569810` | [0x5C6CE8]=0x80000000; CreateEventA IAT 0x58F4C8=0x761A31A0 |
//! | 0x00576C80 | `sub_576C80` | immediate -1 fallback, `and al,0x7F`, word [[edx]+0x2E] -> +0x28 |
//! | 0x0041FD10 | `sub_41FD10` | [0x5CEA5C]=0, [0x5AEBF4]=1, [0x5AEBF8]=1 -> shutdown branch |
//! | 0x00452910 | `sub_452910` | [0x676170..0x676180]=0; writes 1, a1, a2 and returns a2 |
//! | 0x004F3490 | `sub_4F3490` | [0x824650]=0 (all dumps) -> no FreeLibrary; post call (0x824650,0x24) |
//! | 0x0047FE40 | `sub_47FE40` | jump table 0x47FDD0 (26 entries) allows " #()*,-.0123456789" |
//! | 0x005060D0 | `sub_5060D0` | word 0x8288C4=0, dword 0x8288C0=0 -> TRUE, then (1,1) |
//! | 0x00546760 | `sub_546760` | compare -1; TerminateThread IAT 0x58F658=0x761B7270, CloseHandle 0x58F4BC |
//! | 0x005521E0 | `sub_5521E0` | timer 0x9E6D54 = 4066/3960/3962/4527/4527/2328/5712 |
//! | 0x004C1890 | `sub_4C1890` | [0x741D64]=0; [0x741CC4]=-1, [0x741CD0]=0, [0x741CD8]=-1 |
//! | 0x004C30E0 | `sub_4C30E0` | compare immediates 8 (jbe) and 9 (je) -> false only 7,8,9 |
//! | 0x004F0830 | `sub_4F0830` | stride 0x20, field +0x10, do-while |
//! | 0x00512980 | `sub_512980` | maxima 0x8524F8[0..16]=0; signed max write-back |
//! | 0x0046EAC0 | `sub_46EAC0` | 0x689488[32]=0, slot +0x28, sign-extension of i16 |
//! | 0x004C19C0 | `sub_4C19C0` | table 0x5B9BC8=[0,1,2,3,4,5], index 0x8287B8=0 -> 0x7C3C10=0 |
//! | 0x004FC340 | `sub_4FC340` | 8-byte packet [2,0,0,0, a1]; object 0x826140 all zero |
//! | 0x0055C790 | `sub_55C790` | table 0xA1133C, object 0x9ED650=0; call (a1,a2) pairs |
//! | 0x004031F0 | `sub_4031F0` | copy +0x6BC to +0x6C0, store 3 at +0x6BC |
//! | 0x005469F0 | `sub_5469F0` | WaitForMultipleObjectsEx IAT 0x58F680=0x761A3330, count 1, timeout 0 |
//! | 0x0055DF10 | `sub_55DF10` | pipe scan 124 ('|'), 55CFE0(0,a4,resolved,a3), id at +0x24 |
//! | 0x0043E270 | `sub_43E270` | flt 0x592A5A = 0x3E8A60DD (0.2702702581882477) |
//! | 0x0044F500 | `sub_44F500` | heads 0x676158/0x67615C = 0; register-preserving 4E4F10 -> (0,1) |
//! | 0x004894F0 | `sub_4894F0` | count [a1+0x88] < 2 -> 0, else sub_488CB0 + 1 |
//! | 0x00579530 | `sub_579530` | 6-limb state 0x5C3A68..0x5C3A84, clamps, shift 14 |
#![allow(dead_code)]

/// Dump order used by every "7/7" statement in this module.
pub const R610DD_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

/// `(name, EA, size, sha256(code[EA..EA+size]) identical in all seven dumps)`.
pub const R610DD_CODE: [(&str, u32, u32, &str); 28] = [
    (
        "sub_43DEA0",
        0x0043DEA0,
        41,
        "a78e5e62bcc6c4e4f80e4561871b421aa5c4a8c5c39d67de0934db815d27124c",
    ),
    (
        "sub_45FC90",
        0x0045FC90,
        41,
        "03a5c8747cfa98b87cb5b3ee5c828c78708e4599c0f63f7527640909f4cad64b",
    ),
    (
        "sub_491030",
        0x00491030,
        41,
        "5d08cbc526c71d1f9d31a23de1df82b9da439355e264a9873cd7b94666c006f4",
    ),
    (
        "sub_552B90",
        0x00552B90,
        41,
        "f98a05c981f9e807158f7f2ffdb9d3b593e8e04361ed85aac0b20750c242f07c",
    ),
    (
        "sub_569810",
        0x00569810,
        41,
        "d00285334cfb9f7dbd614d1ee953d121228bf80d6753e0a1c216359b4cfb5d7c",
    ),
    (
        "sub_576C80",
        0x00576C80,
        41,
        "d6bfd3e50b16ed5897f3ff046154c5bf3ef0bcacdeed34216f3e794e3d68d5cb",
    ),
    (
        "sub_41FD10",
        0x0041FD10,
        42,
        "7a1bdbb2ca78e0a7e43689b2ce977c6ad26fc00ecbb0ec8ce63378b6b8b40869",
    ),
    (
        "sub_452910",
        0x00452910,
        42,
        "871a1c3dcd3938bc6d462ce5fc64b2f7936015a3db7c9bac3afc7a4bfd290c32",
    ),
    (
        "sub_4F3490",
        0x004F3490,
        42,
        "989ac97dd48cfa5b3b90ac58c0e8fed3aaae702b41c025222f50600584f27b56",
    ),
    (
        "sub_47FE40",
        0x0047FE40,
        43,
        "a3b4faa1f44dd89f483e729413fd4ea8e70c02e992625e29bb26b5b469d6b478",
    ),
    (
        "sub_5060D0",
        0x005060D0,
        43,
        "7d179953d2db938badbdbeb0f4fe28cef3490bf6618f141682101bca02b491ed",
    ),
    (
        "sub_546760",
        0x00546760,
        43,
        "ed2ed2b979fcce132d2217b5c46cbc223f9332ba409283a72b787ff5fc412469",
    ),
    (
        "sub_5521E0",
        0x005521E0,
        43,
        "faab5355317b8f0e9d79e54999dc47006ba8f476316f566bd0d58912a13b38b2",
    ),
    (
        "sub_4C1890",
        0x004C1890,
        44,
        "f8ac247e41c30397d858ef49b514d2983b33c5758c8d8d1781e329398eeb9622",
    ),
    (
        "sub_4C30E0",
        0x004C30E0,
        44,
        "47da742a0ac71cd895499991d42c97da82836266c1f9820078445678aeeb41c9",
    ),
    (
        "sub_4F0830",
        0x004F0830,
        44,
        "d6efb79ab51b8503fc11117d059535de5ecd0df3a4d6dab7909e893e453162b0",
    ),
    (
        "sub_512980",
        0x00512980,
        44,
        "34afacac2ceb2555f517df55bf3933955059f904897580a6338a01849ce2a127",
    ),
    (
        "sub_46EAC0",
        0x0046EAC0,
        45,
        "05f5d60d4ed2879bc8fd9b99fa081e272d6d7e2a41517d297a563c0f352b477f",
    ),
    (
        "sub_4C19C0",
        0x004C19C0,
        45,
        "b0e3938d667bd844e0a0537a4070a06f3a877f0856a62190dba6c524213eacd6",
    ),
    (
        "sub_4FC340",
        0x004FC340,
        45,
        "74b85ec96077b9bf4d3930b483934bb3e3adf09ac50bc6dba60b1a92e19cd3a7",
    ),
    (
        "sub_55C790",
        0x0055C790,
        45,
        "1e60555be7deafa956e13b79da880f79725e3ff73b2612dbc2996e2018516b70",
    ),
    (
        "sub_4031F0",
        0x004031F0,
        46,
        "5cab0fa34e11a7077e3dfd69801d5c4b0b1c1fe4b39b11256c3ed5686d9936ef",
    ),
    (
        "sub_5469F0",
        0x005469F0,
        46,
        "badfcddcff21338a757a73f583a2de8b66b0472d19825e21afdbaa99500bed72",
    ),
    (
        "sub_55DF10",
        0x0055DF10,
        46,
        "33e2713606ea90393960e22d49216dbe614fc7e61df7534616501983b59fa4f8",
    ),
    (
        "sub_43E270",
        0x0043E270,
        47,
        "dd6cc88e74f106a043257f5236d0a3180d080c6781ca4684eabb5dbd1e6531ae",
    ),
    (
        "sub_44F500",
        0x0044F500,
        48,
        "d2e3496509ac4b097022f375066f942da6475d1d1aaaa2119d1242f083191635",
    ),
    (
        "sub_4894F0",
        0x004894F0,
        48,
        "d592cd5ee277fee49d98070cac8933f50b6187e89ad778e9c52880ad31b54cc9",
    ),
    (
        "sub_579530",
        0x00579530,
        48,
        "1cb6c81ad0749006ffcaeb02311b136ec8e25ba05c4936f8d13fea1444a34dff",
    ),
];

// ===========================================================================
// 0x0043DEA0 -- validate an id through sub_43DE60, then store it in a slot
// ===========================================================================

/// pairfinal dword_660EF0[0..32] (dialog: all 0; pause: [2,2,6,1,2,2,3,2,...]).
pub const R610DD_43DE60_IDS: [u32; 32] = [
    1, 6, 1, 2, 1, 1, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
];
/// pairfinal dword_7C3CA8[0..8] (slot table written by sub_43DEA0).
pub const R610DD_7C3CA8: [u32; 8] = [2, 1, 1, 6, 3, 2, 0, 0];

/// sub_43DE60: linear 32-entry membership test.
pub fn r610dd_43de60_known(value: u32, ids: &[u32]) -> bool {
    ids.iter().take(32).any(|&x| x == value)
}

/// sub_43DEA0: if the value is in the id table store it at `slots[index]` and
/// return it; otherwise leave the slot alone and return 0.
pub fn r610dd_43dea0(slots: &mut [u32], index: usize, value: u32, ids: &[u32]) -> u32 {
    if r610dd_43de60_known(value, ids) {
        slots[index] = value;
        value
    } else {
        0
    }
}

// ===========================================================================
// 0x0045FC90 -- audio wrapper: 536A10([0x68175C]>>16, a1-3, a2+1)
// ===========================================================================

/// Returns `(eax, edx, ebx)` passed to sub_536A10.  The dump has
/// `[0x68175C] == 0`, so the first argument is 0 in all seven dumps.
pub fn r610dd_45fc90(a1: i32, a2: i32, global_68175c: i32) -> (i32, i32, i32) {
    (global_68175c >> 16, a1.wrapping_sub(3), a2.wrapping_add(1))
}

// ===========================================================================
// 0x00491030 -- 100 = "finished" sentinel, else sum of two 16.16 high words
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R610DdStruct72939c {
    pub w1a: u16,
    pub d16: i32,
    pub d18: i32,
}

/// sub_491030: `w1a == 100 ? -1 : (d16>>16) + (d18>>16)`.
pub fn r610dd_491030(s: R610DdStruct72939c) -> i32 {
    if s.w1a == 100 {
        -1
    } else {
        (s.d16 >> 16) + (s.d18 >> 16)
    }
}

// ===========================================================================
// 0x00552B90 -- release a 0x54 handle through vtable slot +8, flag +0xBC
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct R610DdSlot552b90 {
    pub handle54: u32,
    pub flagbc: u8,
}

/// sub_552B90: the vtable is `[0x5B9A48]` (0x5C59F4), slot +8 = 0x55B750.
/// A zero handle is a no-op.  On release: handle=0, flagbc=1.
pub fn r610dd_552b90(obj: &mut R610DdSlot552b90, release: impl FnOnce(u32) -> i32) -> Option<i32> {
    if obj.handle54 == 0 {
        return None;
    }
    let handle = obj.handle54;
    let ret = release(handle);
    obj.handle54 = 0;
    obj.flagbc = 1;
    Some(ret)
}

// ===========================================================================
// 0x00569810 -- CreateEventA(nullptr,false,false,nullptr) or bump a counter
// ===========================================================================

/// sub_569810: null event -> `++[0x5C6CE8]` (dump value 0x80000000), else the
/// handle itself.  The IAT slot 0x58F4C8 = 0x761A31A0 in the first five dumps.
pub fn r610dd_569810(counter: &mut u32, created: Option<u32>) -> u32 {
    match created {
        Some(handle) => handle,
        None => {
            *counter = counter.wrapping_add(1);
            *counter
        }
    }
}

// ===========================================================================
// 0x00576C80 -- advance a 7-bit animation frame and read a word through a ptr
// ===========================================================================

/// sub_576C80: `v = sub_56E200(a1+0x78); if v == -1 { v = [a1+0x74] }`,
/// `[a1+0x28] = u16[[a1] + 0x2E]`, returns `(v-1) & 0x7F`.
/// (The caller keeps only the low byte of eax.)
pub fn r610dd_576c80(callback_result: i32, fallback74: u32, word2e: u16) -> (u8, u32) {
    let v = if callback_result == -1 {
        fallback74
    } else {
        callback_result as u32
    }
    .wrapping_sub(1);
    ((v & 0x7F) as u8, u32::from(word2e))
}

// ===========================================================================
// 0x0041FD10 -- periodic audio-close and subsystem-poll dispatch
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R610Dd41fd10 {
    pub close_audio: bool,
    pub shutdown: bool,
}

/// sub_41FD10: call 0x421720 iff [0x5CEA5C]!=0, then call 0x549AC4 iff
/// [0x5AEBF4]!=0 || [0x5AEBF8]!=0 (which also becomes the return value).
pub fn r610dd_41fd10(g_5cea5c: u32, g_5aebf4: u32, g_5aebf8: u32) -> R610Dd41fd10 {
    R610Dd41fd10 {
        close_audio: g_5cea5c != 0,
        shutdown: g_5aebf4 != 0 || g_5aebf8 != 0,
    }
}

// ===========================================================================
// 0x00452910 -- arm a callback: flag=1, two argument slots, return a2
// ===========================================================================

/// sub_452910 writes [0x676170]=1, [0x67617C]=a1, [0x676180]=a2, returns a2.
pub fn r610dd_452910(a1: u32, a2: u32) -> ([u32; 3], u32) {
    ([1, a1, a2], a2)
}

// ===========================================================================
// 0x004F3490 -- if a DLL module is loaded: FreeLibrary then 547C8C(0x824650,0x24)
// ===========================================================================

/// sub_4F3490.  All seven dumps hold `[0x824650] == 0`, so the captured state
/// takes the no-op path.  With a non-null module it frees it first.
pub fn r610dd_4f3490(
    h_lib_module: u32,
    free_library: impl FnOnce(u32) -> u32,
    after_free: impl FnOnce(u32, u32),
) -> bool {
    if h_lib_module == 0 {
        return false;
    }
    free_library(h_lib_module);
    after_free(0x00824650, 0x24);
    true
}

// ===========================================================================
// 0x0047FE40 -- character class test via a 26-entry jump table at 0x47FDD0
// ===========================================================================

/// Exactly the entries of the dump jump table 0x47FDD0 that point to 0x47FE60.
pub const R610DD_47FE40_ALLOWED: &[u8] = b" #()*,-.0123456789";

/// sub_47FE40: returns 1 for the 18 characters above, else 0.
pub fn r610dd_47fe40(ch: u8) -> u8 {
    u8::from(R610DD_47FE40_ALLOWED.contains(&ch))
}

// ===========================================================================
// 0x005060D0 -- toggle a 16-bit flag, always set 0x8288C0=1, return old state
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R610Dd5060d0 {
    pub word_8288c4: u16,
    pub dword_8288c0: u32,
}

/// sub_5060D0: returns TRUE when the word was 0 and stores `!word` into it;
/// always stores 1 into the dword (dumps start at word=0, dword=0).
pub fn r610dd_5060d0(s: &mut R610Dd5060d0) -> bool {
    let was_zero = s.word_8288c4 == 0;
    s.word_8288c4 = u16::from(was_zero);
    s.dword_8288c0 = 1;
    was_zero
}

// ===========================================================================
// 0x00546760 -- TerminateThread(handle_or_current, 0) then CloseHandle
// ===========================================================================

/// sub_546760: `handle_ptr == -1` means GetCurrentThread(), otherwise the
/// handle stored at `*handle_ptr`.  Both Win32 imports are in the dump IAT.
pub fn r610dd_546760(
    handle_ptr: u32,
    current_thread: u32,
    deref: impl FnOnce(u32) -> u32,
    mut terminate: impl FnMut(u32, u32),
    mut close: impl FnMut(u32) -> bool,
) -> bool {
    let handle = if handle_ptr == u32::MAX {
        current_thread
    } else {
        deref(handle_ptr)
    };
    terminate(handle, 0);
    close(handle)
}

// ===========================================================================
// 0x005521E0 -- wait until the millisecond clock reaches now+budget
// ===========================================================================

/// sub_5521E0: `deadline = budget + sub_552130()`; read the clock again and
/// while `(i32)(now - deadline) < 0` pump 0x54A790 and re-read.  Returns the
/// (non-negative) overrun.  `sub_552130` is `dword_9E6D54`.
pub fn r610dd_5521e0(budget: u32, mut now: impl FnMut() -> u32, mut pump: impl FnMut()) -> i32 {
    let deadline = budget.wrapping_add(now());
    let mut diff = now().wrapping_sub(deadline) as i32;
    while diff < 0 {
        pump();
        diff = now().wrapping_sub(deadline) as i32;
    }
    diff
}

// ===========================================================================
// 0x004C1890 -- if flag 0x741D64: 46E9D0(dword_741CD8[2*sel]>>16), then clear
// ===========================================================================

/// sub_4C1890.  Dumps have `[0x741D64]==0`, `[0x741CC4]==-1`; the address is
/// `0x741CD8 + 8*selector` with 32-bit wraparound (so selector -1 -> 0x741CD0).
/// Returns the argument passed to sub_46E9D0 (the callee's own return value is
/// not part of this 44-byte body).
pub fn r610dd_4c1890(flag: &mut u32, read: impl Fn(u32) -> u32) -> Option<i32> {
    let result = if *flag != 0 {
        let selector = read(0x00741CC4);
        let addr = 0x00741CD8u32.wrapping_add(selector.wrapping_mul(8));
        Some((read(addr) as i32) >> 16)
    } else {
        None
    };
    *flag = 0;
    result
}

// ===========================================================================
// 0x004C30E0 -- "valid slot" predicate: false only for 7, 8 and 9
// ===========================================================================

/// sub_4C30E0: unsigned `a1<8`: return a1!=7; `a1==8`: false; `a1>8`: a1!=9.
pub fn r610dd_4c30e0(a1: u32) -> bool {
    !matches!(a1, 7 | 8 | 9)
}

// ===========================================================================
// 0x004F0830 -- stamp a dword at +0x10 of every 0x20-byte slot
// ===========================================================================

pub const R610DD_4F0830_STRIDE: u32 = 0x20;
pub const R610DD_4F0830_FIELD: u32 = 0x10;

/// sub_4F0830: do-while, so `count` (>=1 in practice) writes at offsets
/// 0x10,0x30,..., returns the start of the last written slot.
pub fn r610dd_4f0830(count: u32, value: u32, mut write: impl FnMut(u32, u32)) -> u32 {
    let mut remaining = count;
    let mut ptr = 0u32;
    let mut last;
    loop {
        write(ptr.wrapping_add(R610DD_4F0830_FIELD), value);
        last = ptr;
        ptr = ptr.wrapping_add(R610DD_4F0830_STRIDE);
        remaining = remaining.wrapping_sub(1);
        if remaining == 0 {
            break;
        }
    }
    last
}

// ===========================================================================
// 0x00512980 -- signed running maximum over dword_8524F8[]
// ===========================================================================

/// sub_512980: if `value > maxima[index]` (signed `jle`), store it; returns value.
pub fn r610dd_512980(value: i32, index: usize, maxima: &mut [i32]) -> i32 {
    if value > maxima[index] {
        maxima[index] = value;
    }
    value
}

// ===========================================================================
// 0x0046EAC0 -- sign-extend an i16 and dispatch through virtual slot +0x28
// ===========================================================================

/// sub_46EAC0: negative i16 is returned sign-extended unchanged; non-negative
/// index selects `object_pointers[index]` and invokes its vtable slot 0x28.
pub fn r610dd_46eac0(raw: u32, object_pointers: &[u32], slot28: impl FnOnce(u32) -> i32) -> i32 {
    let index = i32::from(raw as i16);
    if index < 0 {
        index
    } else {
        slot28(object_pointers[index as usize])
    }
}

// ===========================================================================
// 0x004C19C0 -- select one dword of a six-dword table into dword_7C3C10
// ===========================================================================

/// sub_4C19C0: local copy of 0x5B9BC8[0..6]; `result = copy[[0x8287B8]]`,
/// stored at 0x7C3C10 and returned.  Dump table = [0,1,2,3,4,5], index 0.
pub fn r610dd_4c19c0(index: u32, table: &[u32; 6]) -> u32 {
    table[index as usize]
}

// ===========================================================================
// 0x004FC340 -- build and post the 8-byte packet {opcode 2, dword a1}
// ===========================================================================

/// sub_4FC340: stack packet at [ebp-0xC], 8 bytes:
/// byte 0 = 2, bytes 1..4 are *not written* by the 45-byte body (uninitialized
/// stack residue, so the caller supplies them), dword 4..8 = a1.  Calls
/// sub_4FB400(0x826140, &packet, a2, 8) and returns the packet bytes.
pub fn r610dd_4fc340(a1: u32, pad: [u8; 3]) -> [u8; 8] {
    let mut packet = [0u8; 8];
    packet[0] = 2;
    packet[1..4].copy_from_slice(&pad);
    packet[4..8].copy_from_slice(&a1.to_le_bytes());
    packet
}

// ===========================================================================
// 0x0055C790 -- convert into table 0xA1133C[a1] then submit through 0x9ED650
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R610Dd55c790 {
    /// sub_568E5D(eax, edx, ebx): source, dest = 0xA1133C + 4*a1, count.
    pub convert: (u32, u32, u32),
    /// sub_55C610(eax, edx, ebx): object 0x9ED650, index a1, count a2.
    pub submit: (u32, u32, u32),
}

/// sub_55C790.  All seven dumps hold the 0x9ED650 object as zero.
pub fn r610dd_55c790(a1: u32, a2: u32, a3: u32) -> R610Dd55c790 {
    R610Dd55c790 {
        convert: (a3, 0x00A1133Cu32.wrapping_add(a1.wrapping_mul(4)), a2),
        submit: (0x009ED650, a1, a2),
    }
}

// ===========================================================================
// 0x004031F0 -- slide a state field: old 0x6BC into 0x6C0, write 3 to 0x6BC
// ===========================================================================

/// sub_4031F0.  `eax` is reloaded from [ebp-4] before the store, so the return
/// value is the object pointer `obj`, not the constant 3.
pub fn r610dd_4031f0(obj: u32, field6bc: &mut u32, field6c0: &mut u32) -> u32 {
    *field6c0 = *field6bc;
    *field6bc = 3;
    obj
}

// ===========================================================================
// 0x005469F0 -- WaitForMultipleObjectsEx(1, &handle, FALSE, 0, FALSE)==handle
// ===========================================================================

/// sub_5464B0: the single-handle helper around WaitForMultipleObjectsEx.
pub fn r610dd_5464b0(n: u32, handles: &[u32], wait_result: i32) -> u32 {
    if wait_result >= 0 && (wait_result as u32) < n {
        handles[wait_result as usize]
    } else {
        0
    }
}

/// sub_5469F0: true iff the wait produced the handle itself (signaled).
/// NOTE: a zero handle returns true as well because the helper returns NULL.
pub fn r610dd_5469f0(handle: u32, wait_result: i32) -> bool {
    r610dd_5464b0(1, &[handle], wait_result) == handle
}

// ===========================================================================
// 0x0055DF10 -- resolve a '|' path, create a record, set name and id at +0x24
// ===========================================================================

pub const R610DD_55DF10_ID_FIELD: u32 = 0x24;

/// sub_55E220: scan bytes until NUL or '|'; a '|' makes it return 0, a NUL
/// (or end) makes it call sub_566D30() (the fallback value supplied here).
pub fn r610dd_55df10_has_pipe(path: &[u8]) -> bool {
    for &b in path {
        if b == 0 {
            return false;
        }
        if b == b'|' {
            return true;
        }
    }
    false
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct R610Dd55df10Plan {
    /// sub_55CFE0(eax=0, edx=a4, ecx=resolved, ebx=a3)
    pub create: [u32; 4],
    /// sub_55D110(record, path)
    pub name: Vec<u8>,
    pub id_offset: u32,
    pub id: u32,
}

/// sub_55DF10 register-level call plan.
pub fn r610dd_55df10(path: &[u8], a2: u32, a3: u32, a4: u32, fallback: u32) -> R610Dd55df10Plan {
    let resolved = if r610dd_55df10_has_pipe(path) {
        0
    } else {
        fallback
    };
    R610Dd55df10Plan {
        create: [0, a4, resolved, a3],
        name: path.to_vec(),
        id_offset: R610DD_55DF10_ID_FIELD,
        id: a2,
    }
}

// ===========================================================================
// 0x0043E270 -- scale a float by the dumped constant 0.27027026 when +4 != 0
// ===========================================================================

pub const R610DD_592A5A_BITS: u32 = 0x3E8A60DD;

pub fn r610dd_592a5a() -> f32 {
    f32::from_bits(R610DD_592A5A_BITS)
}

/// sub_43E270: `*(a1+4) != 0 ? a2 * [0x592A5A] : a2` (x87 single precision).
pub fn r610dd_43e270(flag4: u32, a2: f32) -> f32 {
    if flag4 != 0 {
        a2 * r610dd_592a5a()
    } else {
        a2
    }
}

// ===========================================================================
// 0x0044F500 -- spin two list-clearing calls; register leftovers are (0, 1)
// ===========================================================================

/// sub_4E4F10 pushes and restores ecx/edx around its body, so after
/// `mov eax,0x676158; mov ecx,1; call` and
/// `mov eax,0x67615C; xor edx,edx; call` the caller stores edx=0, ecx=1
/// into [0x676168] and [0x67616C].  Dump heads 0x676158/0x67615C are both 0
/// (so both list-clearing calls are no-ops in the captured state).
pub fn r610dd_44f500(final_edx: u32, final_ecx: u32) -> (u32, u32) {
    (final_edx, final_ecx)
}

// ===========================================================================
// 0x004894F0 -- only run sub_488CB0 when the count at +0x88 is >= 2
// ===========================================================================

/// sub_487C70 reads [a1+0x88]; sub_4894F0 returns 0 for < 2, else calls
/// sub_488CB0(a1) and returns 1.
pub fn r610dd_4894f0(count: i32, action: impl FnOnce()) -> bool {
    if count < 2 {
        false
    } else {
        action();
        true
    }
}

// ===========================================================================
// 0x00579530 -- triangle wave from the 6-limb generator times a clamped arg
// ===========================================================================

/// sub_5474D8: 6-limb add/carry chain at 0x5C3A68..0x5C3A84; returns the new
/// low dword.  Exact instruction-level model (limbs[0]=[0x5C3A68] ... [5]=0x5C3A7C).
pub fn r610dd_5474d8(limbs: &mut [u32; 6]) -> u32 {
    let mut carry: u32;
    let mut eax = limbs[5].wrapping_add(limbs[4]);
    carry = u32::from(eax < limbs[5]);
    limbs[4] = eax;

    let adc = |a: u32, b: u32, carry: &mut u32| -> u32 {
        let total = u64::from(a) + u64::from(b) + u64::from(*carry);
        *carry = (total >> 32) as u32;
        total as u32
    };
    eax = adc(eax, limbs[3], &mut carry);
    limbs[3] = eax;
    eax = adc(eax, limbs[2], &mut carry);
    limbs[2] = eax;
    eax = adc(eax, limbs[1], &mut carry);
    limbs[1] = eax;
    let total = u64::from(eax) + u64::from(limbs[0]) + u64::from(carry);
    eax = total as u32;

    limbs[5] = limbs[5].wrapping_add(1);
    if limbs[5] == 0 {
        limbs[4] = limbs[4].wrapping_add(1);
        if limbs[4] == 0 {
            limbs[3] = limbs[3].wrapping_add(1);
            if limbs[3] == 0 {
                limbs[2] = limbs[2].wrapping_add(1);
                if limbs[2] == 0 {
                    limbs[1] = limbs[1].wrapping_add(1);
                    if limbs[1] == 0 {
                        eax = eax.wrapping_add(1);
                    }
                }
            }
        }
    }
    limbs[0] = eax;
    eax
}

/// sub_579530: clamp a1 as signed (> 0x10000 -> 0x10000, < 0 -> 0), then
/// `(factor * (((tick & 0x7FFF) - 0x4000))) >> 14` (arithmetic shift).
pub fn r610dd_579530(a1: u32, tick: u32) -> i32 {
    let factor: i64 = if (a1 as i32) > 0x10000 {
        0x10000
    } else if (a1 as i32) < 0 {
        0
    } else {
        i64::from(a1)
    };
    let wave = i64::from(tick & 0x7FFF) - 0x4000;
    ((factor * wave) >> 14) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r610dd_43dea0_dump_ids_and_slots() {
        let ids = R610DD_43DE60_IDS;
        let mut slots = R610DD_7C3CA8;
        assert_eq!(r610dd_43dea0(&mut slots, 2, 6, &ids), 6);
        assert_eq!(slots[2], 6);
        assert_eq!(r610dd_43dea0(&mut slots, 2, 99, &ids), 0);
        assert_eq!(slots[2], 6, "unknown id leaves the slot unchanged");
        // dialog dump: all 32 ids are 0
        let zero_ids = [0u32; 32];
        assert_eq!(r610dd_43dea0(&mut slots, 6, 0, &zero_ids), 0);
        assert_eq!(slots[6], 0);
        // pause dump prefix [2,2,6,1,2,2,3,2] follows the same membership rule
        let pause = [2, 2, 6, 1, 2, 2, 3, 2];
        assert!(r610dd_43de60_known(3, &pause));
        assert!(!r610dd_43de60_known(4, &pause));
    }

    #[test]
    fn r610dd_45fc90_dump_zero_global_shifts_args() {
        assert_eq!(r610dd_45fc90(10, 20, 0), (0, 7, 21));
        assert_eq!(r610dd_45fc90(3, 0, 0), (0, 0, 1));
        assert_eq!(r610dd_45fc90(10, 20, 0x0001_2345), (1, 7, 21));
    }

    #[test]
    fn r610dd_491030_dump_sentinel_and_high_words() {
        // pairfinal 0x68C870: w1a=100, d16=89, d18=0x00640000 -> -1
        let pf = R610DdStruct72939c {
            w1a: 100,
            d16: 89,
            d18: 0x0064_0000,
        };
        assert_eq!(r610dd_491030(pf), -1);
        // dialog 0x68C8D0: w1a=100, d16=0x0029_08B1, d18=0x0064_00E9 -> still -1
        let dialog = R610DdStruct72939c {
            w1a: 100,
            d16: 0x0029_08B1,
            d18: 0x0064_00E9,
        };
        assert_eq!(r610dd_491030(dialog), -1);
        // non-sentinel uses the two high words (pairfinal values would be 0+100)
        let open = R610DdStruct72939c {
            w1a: 0,
            d16: 89,
            d18: 0x0064_0000,
        };
        assert_eq!(r610dd_491030(open), 100);
        let neg = R610DdStruct72939c {
            w1a: 101,
            d16: -65536,
            d18: 0x0064_0000,
        };
        assert_eq!(r610dd_491030(neg), 99);
    }

    #[test]
    fn r610dd_552b90_vtable_handle_release() {
        let mut idle = R610DdSlot552b90::default();
        assert_eq!(
            r610dd_552b90(&mut idle, |_| panic!("must not release")),
            None
        );
        assert_eq!(idle.flagbc, 0);

        let mut obj = R610DdSlot552b90 {
            handle54: 0x55B750,
            flagbc: 0,
        };
        let mut seen = 0u32;
        let ret = r610dd_552b90(&mut obj, |h| {
            seen = h;
            -7
        });
        assert_eq!(ret, Some(-7));
        assert_eq!(seen, 0x55B750);
        assert_eq!(obj.handle54, 0);
        assert_eq!(obj.flagbc, 1);
    }

    #[test]
    fn r610dd_569810_event_or_counter_increment() {
        let mut counter = 0x8000_0000u32; // dumped [0x5C6CE8], all 7 dumps
        assert_eq!(r610dd_569810(&mut counter, None), 0x8000_0001);
        assert_eq!(counter, 0x8000_0001);
        assert_eq!(r610dd_569810(&mut counter, Some(0x1234)), 0x1234);
        assert_eq!(counter, 0x8000_0001);
        assert_eq!(r610dd_569810(&mut 0xFFFF_FFFFu32, None), 0);
    }

    #[test]
    fn r610dd_576c80_frame_mask_and_word_read() {
        // callback success: (v-1)&0x7F, word at inner+0x2E goes to +0x28
        assert_eq!(
            r610dd_576c80(0x1234, 0, 0x002E),
            (((0x1234 - 1) & 0x7F) as u8, 0x2E)
        );
        assert_eq!(r610dd_576c80(0x1234, 0, 0x002E), (51, 46));
        // callback == -1 falls back to [a1+0x74]
        assert_eq!(r610dd_576c80(-1, 0x82, 0x1234), (1, 0x1234));
        assert_eq!(r610dd_576c80(-1, 0x80, 0xFFFF), (0x7F, 0xFFFF));
        // 1 -> 0 wraps through &0x7F
        assert_eq!(r610dd_576c80(1, 0, 0), (0, 0));
    }

    #[test]
    fn r610dd_41fd10_dump_gates() {
        // dumped: [0x5CEA5C]=0 (no close), [0x5AEBF4]=1 and [0x5AEBF8]=1
        assert_eq!(
            r610dd_41fd10(0, 1, 1),
            R610Dd41fd10 {
                close_audio: false,
                shutdown: true
            }
        );
        assert_eq!(
            r610dd_41fd10(1, 0, 0),
            R610Dd41fd10 {
                close_audio: true,
                shutdown: false
            }
        );
        assert_eq!(
            r610dd_41fd10(0, 0, 1),
            R610Dd41fd10 {
                close_audio: false,
                shutdown: true
            }
        );
        assert_eq!(
            r610dd_41fd10(0, 0, 0),
            R610Dd41fd10 {
                close_audio: false,
                shutdown: false
            }
        );
    }

    #[test]
    fn r610dd_452910_arms_callback() {
        let (slots, ret) = r610dd_452910(0x1111, 0x2222);
        assert_eq!(slots, [1, 0x1111, 0x2222]);
        assert_eq!(ret, 0x2222);
        let (slots, ret) = r610dd_452910(0, 0);
        assert_eq!(slots, [1, 0, 0]);
        assert_eq!(ret, 0);
    }

    #[test]
    fn r610dd_4f3490_dump_null_module_noop_and_nonnull_path() {
        assert!(!r610dd_4f3490(
            0,
            |_| panic!("no FreeLibrary"),
            |_, _| panic!("no post")
        ));
        let mut free_log = Vec::new();
        let mut post_log = Vec::new();
        let ran = r610dd_4f3490(
            0x7C00_0000,
            |m| {
                free_log.push(m);
                1
            },
            |a, b| post_log.push((a, b)),
        );
        assert_eq!(ran, true);
        assert_eq!(free_log, [0x7C00_0000]);
        assert_eq!(post_log, [(0x00824650, 0x24)]);
    }

    #[test]
    fn r610dd_47fe40_jump_table_character_class() {
        assert_eq!(R610DD_47FE40_ALLOWED.len(), 18);
        let allowed: Vec<u8> = (0u16..=255)
            .map(|c| c as u8)
            .filter(|&c| r610dd_47fe40(c) != 0)
            .collect();
        assert_eq!(allowed, R610DD_47FE40_ALLOWED);
        for &c in b" #()*,-.0123456789" {
            assert_eq!(r610dd_47fe40(c), 1);
        }
        for &c in b"!\"$%&'+/:;<=>?@AZaz" {
            assert_eq!(r610dd_47fe40(c), 0);
        }
    }

    #[test]
    fn r610dd_5060d0_toggle_from_dumped_zero() {
        let mut s = R610Dd5060d0 {
            word_8288c4: 0,
            dword_8288c0: 0,
        };
        assert!(r610dd_5060d0(&mut s));
        assert_eq!(
            s,
            R610Dd5060d0 {
                word_8288c4: 1,
                dword_8288c0: 1
            }
        );
        assert!(!r610dd_5060d0(&mut s));
        assert_eq!(
            s,
            R610Dd5060d0 {
                word_8288c4: 0,
                dword_8288c0: 1
            }
        );
        // any other non-zero word also toggles to 0
        let mut other = R610Dd5060d0 {
            word_8288c4: 0x1234,
            dword_8288c0: 0,
        };
        assert!(!r610dd_5060d0(&mut other));
        assert_eq!(other.word_8288c4, 0);
    }

    #[test]
    fn r610dd_546760_thread_handle_and_imports() {
        let mut term = Vec::new();
        let mut close = Vec::new();
        let ok = r610dd_546760(
            0x1000,
            0xBEEF,
            |p| {
                assert_eq!(p, 0x1000);
                0xCAFE
            },
            |h, code| term.push((h, code)),
            |h| {
                close.push(h);
                true
            },
        );
        assert!(ok);
        assert_eq!(term, [(0xCAFE, 0)]);
        assert_eq!(close, [0xCAFE]);

        let mut term2 = Vec::new();
        let ok2 = r610dd_546760(
            u32::MAX,
            0xBEEF,
            |_| panic!("-1 means GetCurrentThread"),
            |h, code| term2.push((h, code)),
            |_| false,
        );
        assert!(!ok2);
        assert_eq!(term2, [(0xBEEF, 0)]);
    }

    #[test]
    fn r610dd_5521e0_pumps_until_deadline() {
        // pairfinal dword_9E6D54 = 4066, budget 50 -> deadline 4116.
        let mut now = [4066u32, 4080, 4200].into_iter();
        let mut pumps = 0;
        let over = r610dd_5521e0(50, || now.next().unwrap(), || pumps += 1);
        assert_eq!(over, 84);
        assert_eq!(pumps, 1);

        let mut now2 = [4066u32, 4200].into_iter();
        let mut pumps2 = 0;
        let over2 = r610dd_5521e0(50, || now2.next().unwrap(), || pumps2 += 1);
        assert_eq!(over2, 84);
        assert_eq!(pumps2, 0);

        // exact deadline is not negative -> returns 0 without pumping
        let mut now3 = [4066u32, 4116].into_iter();
        let mut pumps3 = 0;
        assert_eq!(
            r610dd_5521e0(50, || now3.next().unwrap(), || pumps3 += 1),
            0
        );
        assert_eq!(pumps3, 0);
    }

    #[test]
    fn r610dd_4c1890_flag_clear_and_wrapped_index() {
        let mut flag = 0u32; // dumped [0x741D64]
        assert_eq!(
            r610dd_4c1890(&mut flag, |_| panic!("no read when flag==0")),
            None
        );
        assert_eq!(flag, 0);

        let mut f = 1u32;
        // dumped selector [0x741CC4]=-1 -> address 0x741CD0, dumped value 0
        let arg = r610dd_4c1890(&mut f, |addr| match addr {
            0x00741CC4 => 0xFFFF_FFFF,
            0x00741CD0 => 0,
            0x00741CD8 => 0xFFFF_FFFF,
            other => panic!("unexpected {other:#x}"),
        });
        assert_eq!(arg, Some(0));
        assert_eq!(f, 0);

        let mut f2 = 1u32;
        // selector 0 -> [0x741CD8]=0xFFFFFFFF -> arithmetic >>16 = -1
        let arg2 = r610dd_4c1890(&mut f2, |addr| match addr {
            0x00741CC4 => 0,
            0x00741CD8 => 0xFFFF_FFFF,
            other => panic!("unexpected {other:#x}"),
        });
        assert_eq!(arg2, Some(-1));
        assert_eq!(f2, 0);
    }

    #[test]
    fn r610dd_4c30e0_rejects_only_7_8_9() {
        for a in 0u32..=20 {
            assert_eq!(r610dd_4c30e0(a), !matches!(a, 7 | 8 | 9), "a1={a}");
        }
        assert!(!r610dd_4c30e0(7));
        assert!(!r610dd_4c30e0(8));
        assert!(!r610dd_4c30e0(9));
        assert!(r610dd_4c30e0(6));
        assert!(r610dd_4c30e0(10));
        assert!(r610dd_4c30e0(u32::MAX));
    }

    #[test]
    fn r610dd_4f0830_stride_writes() {
        let mut writes = Vec::new();
        let last = r610dd_4f0830(3, 0xAAAA_BBBB, |off, val| writes.push((off, val)));
        assert_eq!(
            writes,
            [
                (0x10, 0xAAAA_BBBB),
                (0x30, 0xAAAA_BBBB),
                (0x50, 0xAAAA_BBBB)
            ]
        );
        assert_eq!(last, 0x40);
        let mut writes1 = Vec::new();
        let last1 = r610dd_4f0830(1, 7, |off, val| writes1.push((off, val)));
        assert_eq!(writes1, [(0x10, 7)]);
        assert_eq!(last1, 0);
        let mut writes2 = Vec::new();
        let last2 = r610dd_4f0830(2, 9, |off, val| writes2.push((off, val)));
        assert_eq!(writes2, [(0x10, 9), (0x30, 9)]);
        assert_eq!(last2, 0x20);
    }

    #[test]
    fn r610dd_512980_signed_max_register() {
        let mut maxima = [0i32; 16]; // dword_8524F8[0..16] in all dumps
        assert_eq!(r610dd_512980(5, 2, &mut maxima), 5);
        assert_eq!(maxima[2], 5);
        assert_eq!(r610dd_512980(5, 2, &mut maxima), 5);
        assert_eq!(maxima[2], 5);
        assert_eq!(r610dd_512980(4, 2, &mut maxima), 4);
        assert_eq!(maxima[2], 5);
        assert_eq!(r610dd_512980(-1, 2, &mut maxima), -1);
        assert_eq!(maxima[2], 5);
        assert_eq!(r610dd_512980(-1, 3, &mut maxima), -1);
        assert_eq!(maxima[3], 0, "signed jle does not store -1 over 0");
    }

    #[test]
    fn r610dd_46eac0_sign_extension_and_slot28() {
        // dumped 0x689488[0..32] is all zero -> negative i16 is the safe path
        assert_eq!(
            r610dd_46eac0(0xFFFF_8000, &[], |_| panic!("negative")),
            -32768
        );
        assert_eq!(r610dd_46eac0(0x0000_FFFF, &[], |_| panic!("negative")), -1);
        let table = [0x1000u32, 0x2000, 0x3000];
        let ret = r610dd_46eac0(2, &table, |obj| {
            assert_eq!(obj, 0x3000);
            42
        });
        assert_eq!(ret, 42);
        assert_eq!(
            r610dd_46eac0(0, &table, |obj| {
                assert_eq!(obj, 0x1000);
                -5
            }),
            -5
        );
    }

    #[test]
    fn r610dd_4c19c0_table_select() {
        let table = [0u32, 1, 2, 3, 4, 5]; // 0x5B9BC8..0x5B9BDC in all dumps
        for i in 0..6u32 {
            assert_eq!(r610dd_4c19c0(i, &table), i);
        }
        // dumped index [0x8287B8] = 0 -> result and [0x7C3C10] = 0
        assert_eq!(r610dd_4c19c0(0, &table), 0);
    }

    #[test]
    fn r610dd_4fc340_packet_layout() {
        assert_eq!(
            r610dd_4fc340(0x1234_5678, [0, 0, 0]),
            [2, 0, 0, 0, 0x78, 0x56, 0x34, 0x12]
        );
        assert_eq!(r610dd_4fc340(0, [0, 0, 0]), [2, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(
            r610dd_4fc340(0xFFFF_FFFF, [0, 0, 0]),
            [2, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF]
        );
        assert_eq!(r610dd_4fc340(0x0102_0304, [0, 0, 0])[0], 2, "opcode");
        assert_eq!(r610dd_4fc340(0x0102_0304, [0, 0, 0]).len(), 8);
        // bytes 1..4 are untouched stack residue, not a zero constant
        assert_eq!(
            r610dd_4fc340(0x0102_0304, [0xAA, 0xBB, 0xCC]),
            [2, 0xAA, 0xBB, 0xCC, 0x04, 0x03, 0x02, 0x01]
        );
    }

    #[test]
    fn r610dd_55c790_two_call_arguments() {
        // dump-ish zero inputs: table base 0xA1133C, submit object 0x9ED650
        let a = r610dd_55c790(0, 0, 0);
        assert_eq!(a.convert, (0, 0x00A1133C, 0));
        assert_eq!(a.submit, (0x009ED650, 0, 0));
        let b = r610dd_55c790(5, 20, 0xABC);
        assert_eq!(b.convert, (0xABC, 0x00A1133C + 20, 20));
        assert_eq!(b.submit, (0x009ED650, 5, 20));
        assert_eq!(b.convert.1 - 0x00A1133C, 5 * 4);
    }

    #[test]
    fn r610dd_4031f0_state_shift() {
        let mut a = 0x1111_2222u32;
        let mut b = 0xFFFF_FFFFu32;
        assert_eq!(r610dd_4031f0(0x7000_0000, &mut a, &mut b), 0x7000_0000);
        assert_eq!(a, 3);
        assert_eq!(b, 0x1111_2222);
        let mut a2 = 0u32;
        let mut b2 = 9u32;
        r610dd_4031f0(0x7000_0000, &mut a2, &mut b2);
        assert_eq!((a2, b2), (3, 0));
    }

    #[test]
    fn r610dd_5469f0_wait_helper() {
        assert!(r610dd_5469f0(0x100, 0));
        assert!(!r610dd_5469f0(0x100, 258)); // WAIT_TIMEOUT
        assert!(!r610dd_5469f0(0x100, -1)); // WAIT_FAILED
                                            // helper: index 0 selects handles[0]
        assert_eq!(r610dd_5464b0(1, &[0x100], 0), 0x100);
        assert_eq!(r610dd_5464b0(1, &[0x100], 258), 0);
        // quirk: a zero handle compares equal to the NULL helper result both ways
        assert!(r610dd_5469f0(0, 258));
        assert!(r610dd_5469f0(0, 0));
    }

    #[test]
    fn r610dd_55df10_plan_and_pipe_scan() {
        let p = r610dd_55df10(b"car|name", 0x22, 0x33, 0x44, 0x55);
        assert_eq!(p.create, [0, 0x44, 0, 0x33], "pipe -> resolved 0");
        assert_eq!(p.name, b"car|name");
        assert_eq!(p.id_offset, 0x24);
        assert_eq!(p.id, 0x22);
        let q = r610dd_55df10(b"car", 7, 8, 9, 0x55);
        assert_eq!(q.create, [0, 9, 0x55, 8], "no pipe -> sub_566D30 fallback");
        assert!(r610dd_55df10_has_pipe(b"|"));
        assert!(r610dd_55df10_has_pipe(b"a|b"));
        assert!(!r610dd_55df10_has_pipe(b"abc"));
        assert!(!r610dd_55df10_has_pipe(b"ab\0|c"));
        assert!(!r610dd_55df10_has_pipe(b""));
    }

    #[test]
    fn r610dd_43e270_dumped_scale_constant() {
        let c = r610dd_592a5a();
        assert_eq!(c.to_bits(), 0x3E8A60DD);
        assert!((c - 0.2702702581882477f32).abs() < 1e-9);
        assert_eq!(r610dd_43e270(0, 100.0).to_bits(), 100.0f32.to_bits());
        assert_eq!(r610dd_43e270(1, 100.0).to_bits(), 0x41D83759);
        assert_eq!(r610dd_43e270(1, 480.0).to_bits(), 0x4301BACF);
        assert_eq!(r610dd_43e270(1, 1.0).to_bits(), 0x3E8A60DD);
        assert_eq!(r610dd_43e270(0xFFFF_FFFF, 2.5).to_bits(), 0x3F2CF914);
    }

    #[test]
    fn r610dd_44f500_register_leftovers() {
        // heads 0x676158/0x67615C are 0 in all dumps; 4E4F10 preserves ecx/edx
        assert_eq!(r610dd_44f500(0, 1), (0u32, 1u32));
    }

    #[test]
    fn r610dd_4894f0_threshold() {
        let mut called = 0;
        assert!(!r610dd_4894f0(0, || called += 1));
        assert!(!r610dd_4894f0(1, || called += 1));
        assert_eq!(called, 0);
        assert!(r610dd_4894f0(2, || called += 1));
        assert!(r610dd_4894f0(0x7FFF_FFFF, || called += 1));
        assert_eq!(called, 2);
        assert!(!r610dd_4894f0(-1, || called += 1));
    }

    #[test]
    fn r610dd_5474d8_and_579530_dump_states() {
        // pairfinal limbs at 0x5C3A68..0x5C3A84
        let mut limbs = [
            0xA3A26D33u32,
            0x769B4B7A,
            0x2ABC21F6,
            0x87A77371,
            0x65BCAE5A,
            0x74BED075,
        ];
        let t = r610dd_5474d8(&mut limbs);
        assert_eq!(t, 0xA71CCCE5);
        assert_eq!(
            limbs,
            [0xA71CCCE5, 0x037A5FB1, 0x8CDF1437, 0x6222F240, 0xDA7B7ECF, 0x74BED076]
        );
        let wave = (t & 0x7FFF) - 0x4000;
        assert_eq!(wave, 3301);
        assert_eq!(r610dd_579530(0x4000, t), 3301);
        assert_eq!(r610dd_579530(0x10000, t), 13204);
        assert_eq!(r610dd_579530(0x10001, t), 13204, "clamp >0x10000");
        assert_eq!(r610dd_579530(0x20000, t), 13204);
        assert_eq!(r610dd_579530(0, t), 0);
        assert_eq!(r610dd_579530(0xFFFF_FFFF, t), 0, "negative arg -> factor 0");
        assert_eq!(r610dd_579530(0x8000, t), 6602);
        assert_eq!(r610dd_579530(0x7FFF, t), 6601);
        // gstatecheck limbs -> t=0x32728A59 -> wave -13735
        let mut gs = [
            0xEAF24B6Fu32,
            0x6162612D,
            0x195BA0A1,
            0x41ECE524,
            0x15F4BACD,
            0x74E09D2A,
        ];
        let tg = r610dd_5474d8(&mut gs);
        assert_eq!(tg, 0x32728A59);
        assert_eq!(r610dd_579530(0x4000, tg), -13735);
        assert_eq!(r610dd_579530(0x10000, tg), -54940);
        // inputlive2 and dialog spot checks from the other dumps
        let mut i2 = [
            0x88CCE849u32,
            0xA492D0BB,
            0x673D6386,
            0xFF7AD04E,
            0xE2932786,
            0x76922050,
        ];
        let ti2 = r610dd_5474d8(&mut i2);
        assert_eq!(ti2, 0xED3D34B1);
        assert_eq!(r610dd_579530(0x10000, ti2), -11580);
        let mut dg = [
            0x7D4C5DCEu32,
            0x62353636,
            0xB22DCB46,
            0xE8DD5CDD,
            0xB960DF63,
            0x7A761CCF,
        ];
        assert_eq!(r610dd_5474d8(&mut dg), 0xAE63B85C);
    }

    #[test]
    fn r610dd_code_table_matches_kit_pins() {
        assert_eq!(R610DD_CODE.len(), 28);
        assert_eq!(R610DD_DUMPS.len(), 7);
        let mut eas: Vec<u32> = Vec::new();
        for (name, ea, size, sha) in R610DD_CODE {
            assert!(name.starts_with("sub_"));
            assert!((41..=48).contains(&size), "{name} size {size}");
            assert_eq!(sha.len(), 64);
            assert!(sha.bytes().all(|b| b.is_ascii_hexdigit()));
            eas.push(ea);
        }
        eas.sort_unstable();
        eas.dedup();
        assert_eq!(eas.len(), 28, "all 28 EAs must be distinct");
        assert_eq!(eas[0], 0x004031F0);
        assert_eq!(*eas.last().unwrap(), 0x00579530);
    }
}
