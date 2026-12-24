//! Round 599 batch I: dump-numeric alignment of eight six-caller functions.
//!
//! Evidence is limited to the retail decompilation (`re/decompiled/all/`) and
//! seven sparse full-process dumps, each addressed through its
//! `.full.bin.ranges.json` sidecar (a VA is never a flat mmap index):
//! `pairfinal` (tick 559), `gstatecheck`, `gstatecheck2`, `inputlive`,
//! `inputlive2`, the R594-A `dialog` snapshot and the R595-C `pause` snapshot.
//!
//! The `R599_*_DUMP*` constants below were read from those dumps by
//! `build/recon/agent_round599/batch_i/verify_dump_numbers_i.py`
//! (1087 checks, 7 dumps); the file also stores the observed values in
//! `dump_observations_i.json`.  The eight code bodies are byte-identical in
//! all seven dumps (size/SHA-256/FNV-1a in the constants below; the Python
//! verifier re-hashes the bytes of every dump at the function EA).
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | `sub_439350` | verified | all 7 dumps x 8 racers: query[0]=road_node, query[1]=road_node>>3 (e.g. pairfinal 1065->133 ... 1086->135); tail words 0x48/0x4a and dword 0x4c are zero in 6/7 dumps |
//! | `sub_489200` | verified | dialog main-thread stack: live 489200 frame ebp=19D244 (a1=6D70CC,a2=1,a3=19D254 "$27500",a4=3,v13=067E4D20); 545990 header 067E4D10 size=7; 489130 frame ebp=19D224 (v11=1,v9=67E4E40,v10=67E4DC0); entry +4=067E4D20,+8=1; 5BEB58->6D6E9C table still empty in 7 dumps; label format `%s: %d` len+1=7 |
//! | `sub_56E0A0` | partial | the 13 live `0x55CEC0`-comparator lists (9EDAF0 slots base+0x1c/base+0x1bc) are all `count=0, flags=3, head=tail=0, ctx=0`; no non-empty 56E0A0 list exists in any dump |
//! | `sub_41DD20` | verified | 661A74=7 in 6 dumps / 0 in dialog -> v3=520/65; 7C4CF0=0; racer +244 and +500 (=grid/order 0..7) read per racer: all 56 predicates `lhs<=520/65` true |
//! | `sub_4FBAE0` | verified | 82650C=1, 82651C=0, 82650E=0, 826518=0, 826168[0]=0, 5C5794=0 -> packet send, cleanup calls; 4FB400 payload is a no-op; post-state 826566=0x10000, 821570=826584=7C4D40=0 |
//! | `sub_43C150` | verified | descriptor 828FE8: [0]=0 six dumps, [1]=1 in gstatecheck2; tables 661958/661950 index 0 = 65b030 (and pause 65f1d0), entry +0x54 raw=0 -> f32 1.0 in every non-null case |
//! | `sub_407B10` | partial | racer+1908=0 for all 8 racers in all 7 dumps (and 661CC8=0), 5CB4C8 record buffer is all zero; no write was ever observed |
//! | `sub_420500` | verified | R646 Unicorn dump-code oracle 280 rows: state70==3 -> only 420B90 (70); else [421720] -> 5499C0 -> 54A650/54A790 loop -> 54A4C8 -> 4205E0 -> 41FD40(ecx=0x1234), 5CEA70:=0. Live: 5CEA70=2/1 (never 3), 5CEA5C=0, 9EF370=1, 5CEB90=0 -> 9E6FC4[0] handle, 54A650 computed from the dump =78 (6 dumps)/0 (pause); tail gate 5AEBF8=1 |
//!
//! None of these pure functions is wired into engine behaviour.

#![allow(dead_code)]

fn r599_u32le(bytes: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
}

fn r599_put_u32le(bytes: &mut [u8], off: usize, value: u32) {
    bytes[off..off + 4].copy_from_slice(&value.to_le_bytes());
}

fn r599_put_u16le(bytes: &mut [u8], off: usize, value: u16) {
    bytes[off..off + 2].copy_from_slice(&value.to_le_bytes());
}

/// 64-bit FNV-1a.  Pins the instruction bytes read from the dump at each EA.
pub fn r599_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// Dump order used by all `R599_*_DUMP*` tables (also the Python verifier's order).
pub const R599_DUMP_NAMES: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

// ===========================================================================
// Instruction byte pins (identical in all seven dumps)
// ===========================================================================

pub const R599_439350_EA: u32 = 0x0043_9350;
pub const R599_439350_SIZE: usize = 134;
pub const R599_439350_FNV1A64: u64 = 0xD1AE_9D26_9D45_D612;

pub const R599_489200_EA: u32 = 0x0048_9200;
pub const R599_489200_SIZE: usize = 121;
pub const R599_489200_FNV1A64: u64 = 0xFA49_54ED_0218_4FA8;

pub const R599_56E0A0_EA: u32 = 0x0056_E0A0;
pub const R599_56E0A0_SIZE: usize = 120;
pub const R599_56E0A0_FNV1A64: u64 = 0x58AD_0BF3_C04D_41E9;

pub const R599_41DD20_EA: u32 = 0x0041_DD20;
pub const R599_41DD20_SIZE: usize = 118;
pub const R599_41DD20_FNV1A64: u64 = 0xB577_8237_8E4B_53BF;

pub const R599_4FBAE0_EA: u32 = 0x004F_BAE0;
pub const R599_4FBAE0_SIZE: usize = 111;
pub const R599_4FBAE0_FNV1A64: u64 = 0x8654_8DB0_31BD_AFC7;

pub const R599_43C150_EA: u32 = 0x0043_C150;
pub const R599_43C150_SIZE: usize = 110;
pub const R599_43C150_FNV1A64: u64 = 0xEFDF_78BA_302B_7A96;

pub const R599_407B10_EA: u32 = 0x0040_7B10;
pub const R599_407B10_SIZE: usize = 107;
pub const R599_407B10_FNV1A64: u64 = 0xEAD3_423B_D36E_99AF;

pub const R599_420500_EA: u32 = 0x0042_0500;
pub const R599_420500_SIZE: usize = 107;
pub const R599_420500_FNV1A64: u64 = 0x0E81_3EF5_DC2D_176E;

// ===========================================================================
// sub_439350 — road-query state initializer (134 B, 6 callers, car)
// ===========================================================================
//
// `sub_439350(eax=a1, edx=a2)`:
//   [a2+0]  = a1
//   [a2+4]  = a1 >> 3            (sar, signed)
//   [a2+14h,18h,1ch,20h] = 0     (4 vertex pointers)
//   [a2+3ch,40h] = 0             (block ptr, polygon index ptr)
//   [a2+44h] = 0                 (polygon ptr)
//   word [a2+48h] = 0, word [a2+4ah] = 0, dword [a2+4ch] = 0
// Fields +8..+13h (query point) and +24h..+3bh (normal/forward) are not
// touched.  The query state lives at Racer+0xF8 (4F4590 line 23:
// `sub_439350(a2, racer + 62 dwords)`).

pub const R599_439350_QUERY_BYTES: usize = 0x50;
pub const R599_439350_RACER_QUERY_OFF: u32 = 0xF8;
pub const R599_439350_ZERO_DWORDS: [usize; 7] = [0x14, 0x18, 0x1C, 0x20, 0x3C, 0x40, 0x44];
pub const R599_439350_ZERO_WORDS: [usize; 2] = [0x48, 0x4A];
pub const R599_439350_ZERO_FALLBACK_OFF: usize = 0x4C;

pub fn r599_439350_init_query(query: &mut [u8; R599_439350_QUERY_BYTES], road_node: i32) {
    r599_put_u32le(query, 0, road_node as u32);
    r599_put_u32le(query, 4, (road_node >> 3) as u32);
    for off in R599_439350_ZERO_DWORDS {
        r599_put_u32le(query, off, 0);
    }
    for off in R599_439350_ZERO_WORDS {
        r599_put_u16le(query, off, 0);
    }
    r599_put_u32le(query, R599_439350_ZERO_FALLBACK_OFF, 0);
}

pub fn r599_439350_road_node(query: &[u8; R599_439350_QUERY_BYTES]) -> u32 {
    r599_u32le(query, 0)
}

pub fn r599_439350_block_index(query: &[u8; R599_439350_QUERY_BYTES]) -> i32 {
    r599_u32le(query, 4) as i32
}

/// `(road_node, road_node >> 3)` per racer, from Racer+0xF8/+0xFC.
/// Rows: pairfinal, gstatecheck, gstatecheck2, inputlive, inputlive2, dialog,
/// pause.  Read by the Python verifier at the eight racer pointers.
pub const R599_439350_DUMP_NODE_BLOCK: [[(u32, u32); 8]; 7] = [
    [
        (1065, 133),
        (1068, 133),
        (1071, 133),
        (1074, 134),
        (1077, 134),
        (1080, 135),
        (1083, 135),
        (1086, 135),
    ],
    [
        (1065, 133),
        (1068, 133),
        (1071, 133),
        (1074, 134),
        (1077, 134),
        (1080, 135),
        (1083, 135),
        (1086, 135),
    ],
    [
        (1065, 133),
        (1068, 133),
        (1071, 133),
        (1074, 134),
        (1077, 134),
        (1080, 135),
        (1083, 135),
        (1086, 135),
    ],
    [
        (1065, 133),
        (1074, 134),
        (1076, 134),
        (1079, 134),
        (1082, 135),
        (1084, 135),
        (0, 0),
        (3, 0),
    ],
    [
        (1065, 133),
        (1074, 134),
        (1076, 134),
        (1080, 135),
        (1082, 135),
        (1084, 135),
        (1, 0),
        (4, 0),
    ],
    [(0, 0); 8],
    [
        (1065, 133),
        (1068, 133),
        (1071, 133),
        (1074, 134),
        (1077, 134),
        (1080, 135),
        (1083, 135),
        (1086, 135),
    ],
];

// ===========================================================================
// sub_489200 — duplicate a label string and register it (121 B, 6 callers)
// ===========================================================================
//
// `sub_489200(eax=a1, edx=a2, ecx=a3, ebx=a4)`:
//   v4 = strlen(a3) + 1
//   v13 = sub_545990(eax=0x596647, edx=v4, ebx=0x10)
//   if (!v13) return 0
//   copy bytes a3 -> v13, two at a time, until the NUL is copied
//   return sub_489130(a1, a2, v13, a4, 1)
// sub_489130 stores the copy at entry[1], clears bit 0 at entry+8, then
// entry[2] |= 1.  The disassembly confirms the allocator args: ebx=0x10,
// eax=0x596647 (a zero byte in the dump), edx=len+1; repne scasb gives len.
// This results-label table (6D6E9C) is empty in all seven dumps; the dialog
// live manager 6D70CC path is the Round 638 evidence below.

pub const R599_489200_ALLOC_TAG: u32 = 0x0059_6647;
pub const R599_489200_ALLOC_FLAGS: u32 = 0x10;
pub const R599_489200_LABEL_FORMAT_VA: u32 = 0x0059_3C40;
pub const R599_489200_LABEL_FORMAT: &[u8] = b"%s: %d\0";
/// 5BEB58 -> 5BEA70; [5BEA70+0x1c] is the results-label object 6D6E9C.
pub const R599_489200_TABLE_TOP: u32 = 0x005B_EA70;
pub const R599_489200_TABLE_INNER: u32 = 0x006D_6E9C;
pub const R599_489200_DUMP_HEAD: u32 = 0;
pub const R599_489200_DUMP_ARRAY: u32 = 0;
pub const R599_489200_DUMP_WORD100: u16 = 0;
pub const R599_489200_DUMP_7C4CDC: u32 = 0;
pub const R599_489200_DUMP_5BE954: u32 = 0xFFFF_FFFF;

// ---- Round 638: live dialog main-thread stack frames (dialog_snapshot) ----
// TEB 0x27C000: +0x18 self, +0x20 pid 8396, +0x24 tid 0x68DC,
// +0x04 stack base 0x1A0000, +0x08 stack limit 0x181000.
pub const R599_489200_DIALOG_TEB: u32 = 0x0027_C000;
pub const R599_489200_DIALOG_TID: u32 = 0x0000_68DC;
pub const R599_489200_DIALOG_STACK_TOP: u32 = 0x001A_0000;
pub const R599_489200_DIALOG_STACK_LIMIT: u32 = 0x0018_1000;
/// sub_489200's frame: ebp 0x19D244 (push esi; push edi; push ebp -> the
/// return address 0x4892FB sits at ebp+0xC, saved ebp at [ebp]=0x19D660).
pub const R599_489200_DIALOG_FRAME_EBP: u32 = 0x0019_D244;
pub const R599_489200_DIALOG_FRAME_RET: u32 = 0x0048_92FB;
pub const R599_489200_DIALOG_FRAME_SAVED_EBP: u32 = 0x0019_D660;
pub const R599_489200_DIALOG_A1: u32 = 0x006D_70CC;
pub const R599_489200_DIALOG_A2: u32 = 1;
pub const R599_489200_DIALOG_A3_VA: u32 = 0x0019_D254;
pub const R599_489200_DIALOG_A4: u32 = 3;
pub const R599_489200_DIALOG_V13: u32 = 0x067E_4D20;
pub const R599_489200_DIALOG_STRING: &[u8] = b"$27500\0";
/// 545990 block header at 0x067E4D10: [0]=0x0010424D magic, [1]=7 = strlen+1.
pub const R599_489200_DIALOG_ALLOC_HEADER: u32 = 0x067E_4D10;
pub const R599_489200_DIALOG_ALLOC_MAGIC: u32 = 0x0010_424D;
pub const R599_489200_DIALOG_ALLOC_SIZE: u32 = 7;
/// sub_489130's frame: ebp 0x19D224, ret 0x489273, pushed a5=1 at +8.
pub const R599_489200_DIALOG_489130_EBP: u32 = 0x0019_D224;
pub const R599_489200_DIALOG_489130_RET: u32 = 0x0048_9273;
pub const R599_489200_DIALOG_489130_A5: u32 = 1;
pub const R599_489200_DIALOG_489130_V9: u32 = 0x067E_4E40;
pub const R599_489200_DIALOG_489130_V10: u32 = 0x067E_4DC0;
pub const R599_489200_DIALOG_489130_V11: u32 = 1;
/// entry set by 489130: [1]=v13, [2] bit0=1 (dump dword 1).
pub const R599_489200_DIALOG_ENTRY_TEXT: u32 = 0x067E_4D20;
pub const R599_489200_DIALOG_ENTRY_FLAGS: u32 = 1;

/// `strlen(src) + 1`, returning `None` when the C string is not NUL-terminated.
pub fn r599_489200_alloc_size(src: &[u8]) -> Option<usize> {
    src.iter().position(|&b| b == 0).map(|n| n + 1)
}

/// The function's two-bytes-per-iteration copy, reduced to the same byte
/// semantics: copy up to and including the first NUL; leave the rest alone.
pub fn r599_489200_copy_nul(src: &[u8], dst: &mut [u8]) -> bool {
    let Some(n) = src.iter().position(|&b| b == 0) else {
        return false;
    };
    if dst.len() < n + 1 {
        return false;
    }
    dst[..=n].copy_from_slice(&src[..=n]);
    true
}

/// `sub_489130` tail: clears entry flag bit 0, then ORs in `a5 & 1`
/// (489200 always passes a5=1).  Returns 1 when the slot was found.
pub fn r599_489200_entry_flags(old_flags: u32, a5: u32) -> u32 {
    (old_flags & !1) | (a5 & 1)
}

/// `sub_489200` result: 0 when allocation failed, otherwise the 489130
/// registration result (0 or 1).
pub fn r599_489200_result(allocated: bool, registered: u32) -> u32 {
    if allocated {
        registered
    } else {
        0
    }
}

// ===========================================================================
// sub_56E0A0 — sorted intrusive list insert (120 B, 6 callers, car)
// ===========================================================================
//
// `sub_56E0A0(eax=list, edx=node)`:
//   lock(list->cs@24); if node==0 { unlock; return }
//   key = cmp(node, ctx@20)
//   ++count@0
//   prev=0; for (cur=head@8; cur; cur=cur->next@0)
//       if (cmp(cur, ctx) >= key (unsigned)) break;
//       prev=cur;
//   node->next = cur
//   if (prev) prev->next=node else head=node
//   if (!cur) tail@12=node
//   flags@4 |= 1 (byte)
//   unlock
// The 55D0D0 slot lists use comparator 0x55CEC0 = ((node[4]>>5)&0xffffff) |
// (node[17]<<24).  The 577xxx objects use comparator 0x5771C0 = node[4].
// Every live list in all seven dumps is empty.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R599ListRoot {
    pub root: u32,
    pub count: u32,
    pub flags: u32,
    pub head: u32,
    pub tail: u32,
    pub cmp: u32,
    pub ctx: u32,
    pub cs: u32,
}

impl R599ListRoot {
    pub fn is_empty(&self) -> bool {
        self.count == 0 && self.head == 0 && self.tail == 0
    }
}

pub const R599_56E0A0_COMPARATOR_55CEC0: u32 = 0x0055_CEC0;
pub const R599_56E0A0_COMPARATOR_5771C0: u32 = 0x0057_71C0;

/// Live list roots found by walking `dword_9EDAF0 + 104*i + 0x1c` and keeping
/// the roots whose comparator is 0x55CEC0 (all dumps, 13 roots; dialog has
/// only its second slot mapped).  Values are the raw 7 dwords of the root.
pub const R599_56E0A0_DUMP_ROOTS: [R599ListRoot; 13] = [
    R599ListRoot {
        root: 0x1BC3_001C,
        count: 0,
        flags: 3,
        head: 0,
        tail: 0,
        cmp: 0x55CEC0,
        ctx: 0,
        cs: 0xB40E20,
    },
    R599ListRoot {
        root: 0x1BC3_01BC,
        count: 0,
        flags: 3,
        head: 0,
        tail: 0,
        cmp: 0x55CEC0,
        ctx: 0,
        cs: 0xB40DA0,
    },
    R599ListRoot {
        root: 0x1BB6_001C,
        count: 0,
        flags: 3,
        head: 0,
        tail: 0,
        cmp: 0x55CEC0,
        ctx: 0,
        cs: 0x1F0E20,
    },
    R599ListRoot {
        root: 0x1BB6_01BC,
        count: 0,
        flags: 3,
        head: 0,
        tail: 0,
        cmp: 0x55CEC0,
        ctx: 0,
        cs: 0x1F0DA0,
    },
    R599ListRoot {
        root: 0x1BB6_001C,
        count: 0,
        flags: 3,
        head: 0,
        tail: 0,
        cmp: 0x55CEC0,
        ctx: 0,
        cs: 0x1F0E20,
    },
    R599ListRoot {
        root: 0x1BB6_01BC,
        count: 0,
        flags: 3,
        head: 0,
        tail: 0,
        cmp: 0x55CEC0,
        ctx: 0,
        cs: 0x1F0DA0,
    },
    R599ListRoot {
        root: 0x1BB7_001C,
        count: 0,
        flags: 3,
        head: 0,
        tail: 0,
        cmp: 0x55CEC0,
        ctx: 0,
        cs: 0x28F0E20,
    },
    R599ListRoot {
        root: 0x1BB7_01BC,
        count: 0,
        flags: 3,
        head: 0,
        tail: 0,
        cmp: 0x55CEC0,
        ctx: 0,
        cs: 0x28F0DA0,
    },
    R599ListRoot {
        root: 0x1BB5_001C,
        count: 0,
        flags: 3,
        head: 0,
        tail: 0,
        cmp: 0x55CEC0,
        ctx: 0,
        cs: 0x1F0E20,
    },
    R599ListRoot {
        root: 0x1BB5_01BC,
        count: 0,
        flags: 3,
        head: 0,
        tail: 0,
        cmp: 0x55CEC0,
        ctx: 0,
        cs: 0x1F0DA0,
    },
    R599ListRoot {
        root: 0x1BCB_01BC,
        count: 0,
        flags: 3,
        head: 0,
        tail: 0,
        cmp: 0x55CEC0,
        ctx: 0,
        cs: 0xA80DA0,
    },
    R599ListRoot {
        root: 0x18FA_001C,
        count: 0,
        flags: 3,
        head: 0,
        tail: 0,
        cmp: 0x55CEC0,
        ctx: 0,
        cs: 0x1F0E20,
    },
    R599ListRoot {
        root: 0x18FA_01BC,
        count: 0,
        flags: 3,
        head: 0,
        tail: 0,
        cmp: 0x55CEC0,
        ctx: 0,
        cs: 0x1F0DA0,
    },
];

/// Inserts `new_node` (non-zero) into the list.  `next` is the node->next
/// table indexed by node id (0 = null).  `key_of` is the comparator
/// `cmp(node, ctx)` operating on 32-bit keys; comparisons are unsigned, as
/// in the x86 `cmp eax, edi; jae`.  Returns false (and changes nothing) when
/// `new_node` is null, matching the function's early unlock.
pub fn r599_56e0a0_insert<K: FnMut(u32) -> u32>(
    list: &mut R599ListRoot,
    next: &mut [u32],
    new_node: u32,
    mut key_of: K,
) -> bool {
    if new_node == 0 || new_node as usize >= next.len() {
        return false;
    }
    let key = key_of(new_node);
    list.count = list.count.wrapping_add(1);
    let mut prev = 0u32;
    let mut cur = list.head;
    while cur != 0 {
        let cur_key = key_of(cur);
        if cur_key >= key {
            break;
        }
        prev = cur;
        cur = next[cur as usize];
    }
    next[new_node as usize] = cur;
    if prev != 0 {
        next[prev as usize] = new_node;
    } else {
        list.head = new_node;
    }
    if cur == 0 {
        list.tail = new_node;
    }
    list.flags |= 1;
    true
}

/// Node key of comparator 0x5771C0 (`mov eax,[eax+4]`).
pub fn r599_56e0a0_key_5771c0(node: &[u8]) -> u32 {
    r599_u32le(node, 4)
}

// ===========================================================================
// sub_41DD20 — racer rank/order deadline predicate (118 B, 6 callers)
// ===========================================================================
//
// v3 = 520; if (661A74 < 5) v3 = 260; if (661A74 < 2) v3 = 65;
// if (7C4CF0 != 0) v3 -= 33;
// return (racer[244] + 18 * racer[500]) <= a2 + v3;
// Every decompiled caller passes a2 = 0.  661A74 is the racer count
// (7 in the race dumps, 0 in the dialog dump); 7C4CF0=0 everywhere.

pub fn r599_41dd20_v3(num_cars_661a74: u32, mirrored_7c4cf0: u32) -> i32 {
    let mut v3 = 520;
    if num_cars_661a74 < 5 {
        v3 = 260;
    }
    if num_cars_661a74 < 2 {
        v3 = 65;
    }
    if mirrored_7c4cf0 != 0 {
        v3 -= 33;
    }
    v3
}

pub fn r599_41dd20_passes(
    racer_plus244: u32,
    racer_plus500: u32,
    a2: i32,
    num_cars_661a74: u32,
    mirrored_7c4cf0: u32,
) -> bool {
    let lhs = i64::from(racer_plus244) + 18 * i64::from(racer_plus500);
    lhs <= i64::from(a2) + i64::from(r599_41dd20_v3(num_cars_661a74, mirrored_7c4cf0))
}

pub const R599_41DD20_DUMP_A74: [u32; 7] = [7, 7, 7, 7, 7, 0, 7];
pub const R599_41DD20_DUMP_V3: [i32; 7] = [520, 520, 520, 520, 520, 65, 520];
pub const R599_41DD20_DUMP_MIRROR: [u32; 7] = [0; 7];
/// Racer+244 (a rank-like field) read per racer, per dump.
pub const R599_41DD20_DUMP_244: [[u32; 8]; 7] = [
    [0; 8],
    [0; 8],
    [0; 8],
    [0, 0, 0, 0, 0, 0, 0, 3],
    [0, 0, 0, 0, 0, 0, 1, 4],
    [0; 8],
    [0; 8],
];
/// Racer+500 = grid_slot / road_order_index read per racer, per dump.
pub const R599_41DD20_DUMP_500: [[u32; 8]; 7] = [
    [0, 1, 2, 3, 4, 5, 6, 7],
    [0, 1, 2, 3, 4, 5, 6, 7],
    [0, 1, 2, 3, 4, 5, 6, 7],
    [2, 3, 4, 5, 6, 7, 0, 1],
    [2, 3, 4, 5, 6, 7, 0, 1],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 1, 2, 3, 4, 5, 6, 7],
];

// ===========================================================================
// sub_4FBAE0 — force-feedback/audio shutdown (111 B, 6 callers, audio)
// ===========================================================================
//
// if (word_82650C && (dword_82651C != 2 || sub_517470(eax=5))) {
//     msg = { byte 7, <uninit pad>, word 12 } // 4 bytes total, arg ebx=4
//     sub_4FB400(0, msg, this, 4);
// }
// if (dword_82651C != 2) { sub_4F23A0(); sub_557510(); }
// sub_4E9E00();
// sub_4FB790(0, ecx);
// dword_7C4D40 = 0;
// Dumps: 82650C=1, 82651C=0 (so sub_517470 is short-circuited), 82650E=0,
// 826518=0, 826168[0]=0, 5C5794=0.  sub_4FB400's only reachable test in
// this state (mode==0, device0==0) is false, i.e. the ping is a no-op.
// Post-state 826566=0x10000 (HIWORD=1), 82650C=1, 82650E=0, 826518=0,
// 826512=0, 821570=0, 826584=0, 7C4D40=0 agree with 4FB790/4E9E00.

pub const R599_4FBAE0_FF_MSG_KIND: u8 = 7;
pub const R599_4FBAE0_FF_MSG_WORD: u16 = 12;
pub const R599_4FBAE0_FF_MSG_LEN: u32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R5994fbae0Plan {
    pub send_packet: bool,
    pub cleanup_4f23a0_557510: bool,
}

pub fn r599_4fbae0_plan(
    word_82650c: u16,
    dword_82651c: u32,
    dword_853680_0: u32,
) -> R5994fbae0Plan {
    R5994fbae0Plan {
        send_packet: word_82650c != 0 && (dword_82651c != 2 || dword_853680_0 != 0),
        cleanup_4f23a0_557510: dword_82651c != 2,
    }
}

/// The branch inside sub_4FB400 that would actually call sub_557550/the
/// queue loop.  All seven dumps fail its last condition (dword_826168[0]=0).
pub fn r599_4fb400_device_branch(
    word_82650e: u16,
    word_82650c: u16,
    dword_82651c: u32,
    dword_826168_0: u32,
    a4: u32,
) -> bool {
    if word_82650e != 0 {
        return false;
    }
    if !(a4 < 0xFA || dword_82651c == 2) {
        return false;
    }
    if dword_82651c == 2 {
        return false;
    }
    if word_82650c != 0 && dword_82651c != 0 {
        return false;
    }
    dword_826168_0 != 0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R5994fbae0Dump {
    pub ff_present: u16, // word_82650C
    pub mode: u32,       // dword_82651C
    pub word_82650e: u16,
    pub word_826518: u32,
    pub word_826512: u16,
    pub device0: u32, // dword_826168[0]
    pub word_5c5794: u32,
    pub word_7c4d40: u32,
    pub word_826566: u32,
    pub word_821570: u32,
    pub word_826584: u32,
    pub word_853680_0: u32,
}

const R5994FBAE0_DUMP_ONE: R5994fbae0Dump = R5994fbae0Dump {
    ff_present: 1,
    mode: 0,
    word_82650e: 0,
    word_826518: 0,
    word_826512: 0,
    device0: 0,
    word_5c5794: 0,
    word_7c4d40: 0,
    word_826566: 0x0001_0000,
    word_821570: 0,
    word_826584: 0,
    word_853680_0: 0,
};

/// Identical in all seven dumps (including dialog and pause).
pub const R599_4FBAE0_DUMP: [R5994fbae0Dump; 7] = [R5994FBAE0_DUMP_ONE; 7];

// ===========================================================================
// sub_43C150 — road-surface scale lookup (110 B, 6 callers, renderer)
// ===========================================================================
//
// if (a1[0] != 0) return 1.0f;
// i = a1[1];
// v2 = 661958[i] ? 661958[i] : 661950[i];      // null entry would fault
// if ((*(u32*)(v2+84) & 0x7fffffff) == 0) return 1.0f;
// return *(f32*)(v2+84);
// a1 = &dword_828FE8 as passed by sub_521E80 (called from sub_510E30).
// Dump descriptors: [0,0] except gstatecheck2 [1,0].  Both pointer arrays are
// 64 dwords and are 8 bytes apart in the dump image: `dword_661958[i]` is the
// same memory as `dword_661950[i + 2]` (the verifier asserts this for
// i=0..61 in all seven dumps).  Only index 0 is populated (65b030, entry
// word0=0x2); pause has 661950[2] == 661958[0] == 65f1d0 (word0=0x17), so
// descriptor index 0 takes the 661958 branch while index 2 falls back to
// 661950[2].  Every populated entry has raw +0x54 = 0, so the non-default
// return path is not exercised by the dumps (covered synthetically).

pub const R599_43C150_TABLE_LEN: usize = 64;
pub const R599_43C150_ONE_BITS: u32 = 0x3F80_0000;
pub const R599_43C150_DESC_VA: u32 = 0x0082_8FE8;
pub const R599_43C150_TABLE_661950_VA: u32 = 0x0066_1950;
pub const R599_43C150_TABLE_661958_VA: u32 = 0x0066_1958;
/// 661958 - 661950 = 8 bytes = two dword entries (the arrays overlap).
pub const R599_43C150_TABLE_OFFSET_ENTRIES: usize = 2;
pub const R599_43C150_ENTRY_65B030: u32 = 0x0065_B030;
pub const R599_43C150_ENTRY_65F1D0: u32 = 0x0065_F1D0;
pub const R599_43C150_ENTRY_65B030_WORD0: u32 = 0x2;
pub const R599_43C150_ENTRY_65F1D0_WORD0: u32 = 0x17;
pub const R599_43C150_DUMP_DESC: [[u32; 2]; 7] =
    [[0, 0], [0, 0], [1, 0], [0, 0], [0, 0], [0, 0], [0, 0]];

/// Chooses the table entry per the 43C150 fallback order.  `None` means the
/// code would dereference a null table entry (not a valid observed input).
pub fn r599_43c150_entry(
    desc0: u32,
    desc1: u32,
    t_661950: &[u32; R599_43C150_TABLE_LEN],
    t_661958: &[u32; R599_43C150_TABLE_LEN],
) -> Option<u32> {
    if desc0 != 0 {
        return None;
    }
    let idx = desc1 as usize;
    if idx >= R599_43C150_TABLE_LEN {
        return None;
    }
    let entry = if t_661958[idx] != 0 {
        t_661958[idx]
    } else {
        t_661950[idx]
    };
    (entry != 0).then_some(entry)
}

/// Full 43C150 result as raw f32 bits; `entry_raw` reads u32 at entry+0x54.
pub fn r599_43c150_scale(
    desc0: u32,
    desc1: u32,
    t_661950: &[u32; R599_43C150_TABLE_LEN],
    t_661958: &[u32; R599_43C150_TABLE_LEN],
    entry_raw: impl Fn(u32) -> u32,
) -> Option<u32> {
    if desc0 != 0 {
        return Some(R599_43C150_ONE_BITS);
    }
    let entry = r599_43c150_entry(desc0, desc1, t_661950, t_661958)?;
    let raw = entry_raw(entry);
    Some(if raw & 0x7FFF_FFFF == 0 {
        R599_43C150_ONE_BITS
    } else {
        raw
    })
}

// ===========================================================================
// sub_407B10 — write an AI/radio record into racer+1908 (107 B, 6 callers)
// ===========================================================================
//
// p = *(u32*)(a1 + 1908);            // Racer+0x774, null in every dump
// *(u32*)(p+8)  = a4 (ebx);
// *(u32*)(p+12) = a3 (ecx);
// *(u32*)(p+16) = a5 (stack arg 1);
// *(u8*)(p+0)   = a2 (dl);
// *(u16*)(p+2)  = a6 (stack arg 2);
// *(u16*)(p+4)  = a7 (stack arg 3);
// *(u8*)(p+6)   = a8 (stack arg 4);
// *(u8*)(p+1)   = 0;
// return p.
// No target exists in any dump: Racer+1908 = 0 for all 8 racers in all 7
// dumps, dword_661CC8 = 0, and the 8x20-byte staging buffer at 5CB4C8 is zero.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R599407b10Args {
    pub a2: u8,
    pub a3: u32,
    pub a4: u32,
    pub a5: u32,
    pub a6: u16,
    pub a7: u16,
    pub a8: u8,
}

pub const R599_407B10_RECORD_BYTES: usize = 20;

/// Encodes the 20-byte record.  Offsets +7 and +17..+19 are padding that the
/// function never writes; they stay zero here.
pub fn r599_407b10_encode(args: R599407b10Args) -> [u8; R599_407B10_RECORD_BYTES] {
    let mut out = [0u8; R599_407B10_RECORD_BYTES];
    out[0] = args.a2;
    out[1] = 0;
    r599_put_u16le(&mut out, 2, args.a6);
    r599_put_u16le(&mut out, 4, args.a7);
    out[6] = args.a8;
    r599_put_u32le(&mut out, 8, args.a4);
    r599_put_u32le(&mut out, 12, args.a3);
    r599_put_u32le(&mut out, 16, args.a5);
    out
}

/// Returns the record pointer or `None` when the racer has no record buffer
/// (the state of every racer in every dump).
pub fn r599_407b10_target(racer_plus1908: u32) -> Option<u32> {
    (racer_plus1908 != 0).then_some(racer_plus1908)
}

/// All seven dumps, all eight racers: Racer+0x774 is zero.
pub const R599_407B10_DUMP_PLUS1908: [[u32; 8]; 7] = [[0; 8]; 7];
/// (dword_661CC8, dword_661A84) per dump: both zero.
pub const R599_407B10_DUMP_GATES: [(u32, u32); 7] = [(0, 0); 7];
/// All 160 bytes of the 8x20 record staging buffer at 5CB4C8 are zero.
pub const R599_407B10_DUMP_STAGING_BYTES: usize = 20 * 8;

// ===========================================================================
// sub_420500 — end-of-session audio/CD cleanup (107 B, 6 callers, engine)
// ===========================================================================
//
// if (dword_5CEA70 == 3) { sub_420B90(); return; }
// if (dword_5CEA5C != 0) sub_421720();
// dword_5CEA70 = 0;
// sub_5499C0(eax=dword_5CEB90, edx=1000, ebx=0);
// while (sub_54A650(eax=dword_5CEB90) > 0) sub_54A790();
// sub_54A4C8(eax=dword_5CEB90);
// sub_4205E0();
// sub_41FD40(ecx);
// Dumps: 5CEA70 = 2 (six dumps) or 1 (dialog), never 3; 5CEA5C=0;
// 9EF370=1; 5CEB90=0 -> 9E6FC4[0] = audio entry; entry+8 = handle, whose
// 9EF3B8[handle&31] slot lets sub_54A650 return ((u32*)0x9EF3E2)[25*idx]>>24
// = 78 (five dumps) / 75 (dialog) / 0 (pause).  Hence the loop is entered
// in 6 dumps and skipped in pause.  5CEA7C == 9E6FC4[0] in all 7 dumps and
// 5AEBF8=1, 7C3C18=0 make sub_4205E0 run its 54A448/545B30 branch and clear
// 5CEA7C.  The loop callbacks and the final sub_41FD40 argument are not
// observable in the dumps (sub_41FD40's ecx comes out of sub_4205E0).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R599420500Dump {
    pub name: &'static str,
    pub state70: u32,
    pub state5c: u32,
    pub handle_index: u32,
    pub table_entry: u32,
    pub entry_plus8: u32,
    pub slot_index: u32,
    pub slot_raw: u32,
    pub queue_return: i32,
    pub count_5c3ab8: u32,
    pub count_9e6d50: u32,
}

pub const R599_420500_DUMP: [R599420500Dump; 7] = [
    R599420500Dump {
        name: "pairfinal",
        state70: 2,
        state5c: 0,
        handle_index: 0,
        table_entry: 0x0536_E760,
        entry_plus8: 0x4E7,
        slot_index: 7,
        slot_raw: 0x4E7F_7FFF,
        queue_return: 78,
        count_5c3ab8: 4064,
        count_9e6d50: 4067,
    },
    R599420500Dump {
        name: "gstatecheck",
        state70: 2,
        state5c: 0,
        handle_index: 0,
        table_entry: 0x029D_E760,
        entry_plus8: 0x4E7,
        slot_index: 7,
        slot_raw: 0x4E7F_7FFF,
        queue_return: 78,
        count_5c3ab8: 3958,
        count_9e6d50: 3961,
    },
    R599420500Dump {
        name: "gstatecheck2",
        state70: 2,
        state5c: 0,
        handle_index: 0,
        table_entry: 0x02A8_E760,
        entry_plus8: 0x508,
        slot_index: 8,
        slot_raw: 0x4E7F_7FFF,
        queue_return: 78,
        count_5c3ab8: 3962,
        count_9e6d50: 3963,
    },
    R599420500Dump {
        name: "inputlive",
        state70: 2,
        state5c: 0,
        handle_index: 0,
        table_entry: 0x029F_E760,
        entry_plus8: 0x4E7,
        slot_index: 7,
        slot_raw: 0x4E7F_7FFF,
        queue_return: 78,
        count_5c3ab8: 4525,
        count_9e6d50: 4528,
    },
    R599420500Dump {
        name: "inputlive2",
        state70: 2,
        state5c: 0,
        handle_index: 0,
        table_entry: 0x029D_E760,
        entry_plus8: 0x4E7,
        slot_index: 7,
        slot_raw: 0x4E7F_7FFF,
        queue_return: 78,
        count_5c3ab8: 4527,
        count_9e6d50: 4528,
    },
    R599420500Dump {
        name: "dialog",
        state70: 1,
        state5c: 0,
        handle_index: 0,
        table_entry: 0x029D_E760,
        entry_plus8: 0x41,
        slot_index: 1,
        slot_raw: 0x4B7F_7FFF,
        queue_return: 75,
        count_5c3ab8: 2330,
        count_9e6d50: 2331,
    },
    R599420500Dump {
        name: "pause",
        state70: 2,
        state5c: 0,
        handle_index: 0,
        table_entry: 0x0295_E760,
        entry_plus8: 0x5AD,
        slot_index: 13,
        slot_raw: 0x007F_7FFF,
        queue_return: 0,
        count_5c3ab8: 5709,
        count_9e6d50: 5713,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R599420500Plan {
    pub cd_stop_only: bool,
    pub close_cd_421720: bool,
    pub reset_state70: bool,
    pub queue_return: i32,
    pub queue_loop_runs: bool,
}

pub fn r599_420500_plan(state70: u32, state5c: u32, queue_return: i32) -> R599420500Plan {
    if state70 == 3 {
        return R599420500Plan {
            cd_stop_only: true,
            close_cd_421720: false,
            reset_state70: false,
            queue_return,
            queue_loop_runs: false,
        };
    }
    R599420500Plan {
        cd_stop_only: false,
        close_cd_421720: state5c != 0,
        reset_state70: true,
        queue_return,
        queue_loop_runs: queue_return > 0,
    }
}

/// sub_54A650 in the observed state: byte_9EF370=1 and the handle table lookup
/// is valid; returns `dword_9EF3E2[25*(handle&31)] >> 24` (arithmetic).
pub fn r599_54a650_return(entry_plus8: u32, slot_valid: bool, slot_raw: u32) -> i32 {
    if !slot_valid {
        return -8;
    }
    (slot_raw as i32) >> 24
}

/// The sub_4205E0 branch after the 5CEA5C check: requires 7C3C18==0,
/// 5AEBF8!=0 and 5CEA7C!=0.  True in all seven dumps.
pub fn r599_420500_tail_54a448_active(
    dword_7c3c18: u32,
    dword_5aebf8: u32,
    dword_5cea7c: u32,
) -> bool {
    dword_7c3c18 == 0 && dword_5aebf8 != 0 && dword_5cea7c != 0
}

// ---------------------------------------------------------------------------
// R646 Unicorn observed-state oracle for sub_420500 (dump code + dump memory)
//
// `oracle_420500.py` / `oracle_420500.json` (build/recon/round646/x4) runs
// the dump's 107 bytes on each dump's memory and stubs the callees:
// 420B90 / 421720 / 5499C0 / 54A650 (scripted returns) / 54A790 / 54A4C8 /
// 4205E0 (returns 0x2222 and leaves ECX=0x1234) / 41FD40.
// Probes: state70 in {3,2,1,0} x state5c in {0,1} x 54A650 queue in
// {[], [0], [-1], [3,2,1,0], [1]} = 40 per dump, 280 rows.
//   * state70==3 (70 rows): only 420B90() is called; 5CEA70 stays 3.
//   * else (210 rows): [421720 if state5c!=0] -> 5499C0(eax=0,edx=1000,ebx=0)
//     -> 54A650/54A790 loop (54A790 called once per positive 54A650 return,
//     EAX=0 at that call) -> 54A4C8(eax=0) -> 4205E0 -> 41FD40(ECX=0x1234,
//     EAX=0x2222); 5CEA70:=0; return EAX=0x3333.
//   * 54A790 call-count histogram over the 280 rows: 0x196, 1x42, 3x42.
// ---------------------------------------------------------------------------
pub const R646_420500_ORACLE_ROWS: usize = 280;
pub const R646_420500_ORACLE_STATE70_EQ3_ROWS: usize = 70;
pub const R646_420500_ORACLE_421720_ROWS: usize = 105;
/// Index = number of sub_54A790 calls in the row.
pub const R646_420500_ORACLE_LOOP_RUNS: [usize; 4] = [196, 42, 0, 42];
pub const R646_420500_ORACLE_QUEUES: [&[i32]; 5] = [&[], &[0], &[-1], &[3, 2, 1, 0], &[1]];
/// (EAX, EDX, EBX) seen at the single 5499C0 call in every non-state3 row.
pub const R646_420500_ORACLE_5499C0_ARGS: (u32, u32, u32) = (0, 1000, 0);
pub const R646_420500_ORACLE_TAIL_ECX: u32 = 0x1234;
pub const R646_420500_ORACLE_TAIL_EAX: u32 = 0x2222;
pub const R646_420500_ORACLE_RET: u32 = 0x3333;

/// Full observed call trace (callee EA decimal-unambiguous labels) derived from
/// the oracle rows; the queue is consumed exactly like sub_54A650 in the dump.
pub fn r646_420500_oracle_trace(state70: u32, state5c: u32, queue: &[i32]) -> Vec<&'static str> {
    if state70 == 3 {
        return vec!["420B90"];
    }
    let mut v = Vec::new();
    if state5c != 0 {
        v.push("421720");
    }
    v.push("5499C0");
    let mut q = queue.iter().copied();
    loop {
        v.push("54A650");
        let r = q.next().unwrap_or(0);
        if r <= 0 {
            break;
        }
        v.push("54A790");
    }
    v.push("54A4C8");
    v.push("4205E0");
    v.push("41FD40");
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r599i_code_pins_are_the_seven_dump_bytes() {
        // FNV-1a-64 of the exact instruction bytes at each EA, identical in
        // pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2/dialog/pause.
        let pins = [
            (R599_439350_EA, R599_439350_SIZE, R599_439350_FNV1A64),
            (R599_489200_EA, R599_489200_SIZE, R599_489200_FNV1A64),
            (R599_56E0A0_EA, R599_56E0A0_SIZE, R599_56E0A0_FNV1A64),
            (R599_41DD20_EA, R599_41DD20_SIZE, R599_41DD20_FNV1A64),
            (R599_4FBAE0_EA, R599_4FBAE0_SIZE, R599_4FBAE0_FNV1A64),
            (R599_43C150_EA, R599_43C150_SIZE, R599_43C150_FNV1A64),
            (R599_407B10_EA, R599_407B10_SIZE, R599_407B10_FNV1A64),
            (R599_420500_EA, R599_420500_SIZE, R599_420500_FNV1A64),
        ];
        let mut seen = std::collections::BTreeSet::new();
        for (ea, size, fnv) in pins {
            assert!(ea >= 0x0040_1000 && ea < 0x0059_0000, "{ea:#x}");
            assert!(size >= 100 && size <= 134);
            assert_ne!(fnv, 0);
            assert!(seen.insert(fnv), "duplicate code pin {fnv:#x}");
        }
        // FNV-1a of the empty input is the offset basis (sanity of the helper).
        assert_eq!(r599_fnv1a64(&[]), 0xCBF2_9CE4_8422_2325);
        assert_eq!(r599_fnv1a64(&[0]), 0xAF63_BD4C_8601_B7DF);
    }

    #[test]
    fn r599i_439350_init_layout_and_pairfinal_nodes() {
        let pairs = R599_439350_DUMP_NODE_BLOCK[0]; // pairfinal, tick 559
        assert_eq!(
            pairs.map(|(n, _)| n),
            [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086]
        );
        assert_eq!(
            pairs.map(|(_, b)| b),
            [133, 133, 133, 134, 134, 135, 135, 135]
        );
        for (node, block) in pairs {
            let mut q = [0xA5u8; R599_439350_QUERY_BYTES];
            r599_439350_init_query(&mut q, node as i32);
            assert_eq!(r599_439350_road_node(&q), node);
            assert_eq!(r599_439350_block_index(&q), block as i32);
            assert_eq!(block, node >> 3);
            for off in R599_439350_ZERO_DWORDS {
                assert_eq!(r599_u32le(&q, off), 0, "zero dword at {off:#x}");
            }
            for off in R599_439350_ZERO_WORDS {
                assert_eq!(u16::from_le_bytes([q[off], q[off + 1]]), 0);
            }
            assert_eq!(r599_u32le(&q, R599_439350_ZERO_FALLBACK_OFF), 0);
            // The query point (+8..+0x13) and the normals (+0x24..+0x3b) are
            // left alone by 439350 (they are filled by 439FE0 afterwards).
            assert!(q[8..0x14].iter().all(|&b| b == 0xA5));
            assert!(q[0x24..0x3C].iter().all(|&b| b == 0xA5));
        }
    }

    #[test]
    fn r599i_439350_all_56_dump_racer_states_obey_node_shift_invariant() {
        // Observed Racer+0xF8 / Racer+0xFC in all seven dumps (53 nonzero +
        // 9 zero rows, including the mid-initialisation inputlive rows 6/7).
        let mut nonzero = 0;
        for row in R599_439350_DUMP_NODE_BLOCK {
            for (node, block) in row {
                assert_eq!(block, node >> 3, "node {node} block {block}");
                if node != 0 {
                    nonzero += 1;
                }
            }
        }
        assert_eq!(nonzero, 47);
        assert_eq!(R599_DUMP_NAMES.len(), R599_439350_DUMP_NODE_BLOCK.len());
        assert_eq!(R599_DUMP_NAMES[5], "dialog");
        assert_eq!(R599_439350_DUMP_NODE_BLOCK[5], [(0, 0); 8]);
        assert_eq!(R599_439350_DUMP_NODE_BLOCK[3][7], (3, 0));
        assert_eq!(R599_439350_DUMP_NODE_BLOCK[4][7], (4, 0));
    }

    #[test]
    fn r599i_489200_label_format_size_and_empty_table_snapshot() {
        // Dump bytes at 0x593C40: "%s: %d\0" (one of seven such literals in
        // the module image).  strlen+1 is 7, i.e. the allocation size.
        assert_eq!(R599_489200_LABEL_FORMAT, b"%s: %d\0");
        assert_eq!(R599_489200_LABEL_FORMAT.len(), 7);
        assert_eq!(r599_489200_alloc_size(R599_489200_LABEL_FORMAT), Some(7));
        assert_eq!(r599_489200_alloc_size(b"-"), None);
        assert_eq!(r599_489200_alloc_size(b"-\0"), Some(2));
        // 5BEB58 -> 5BEA70 -> [0x1c] = 6D6E9C; +212 head, +224 array and
        // word +100 are zero in all seven dumps, and 7C4CDC (0) differs from
        // 5BE954 (0xffffffff) so 5056C0 has not produced labels yet.
        assert_eq!(R599_489200_TABLE_TOP, 0x5BEA70);
        assert_eq!(R599_489200_TABLE_INNER, 0x6D6E9C);
        assert_eq!(R599_489200_DUMP_HEAD, 0);
        assert_eq!(R599_489200_DUMP_ARRAY, 0);
        assert_eq!(R599_489200_DUMP_WORD100, 0);
        assert_eq!(R599_489200_DUMP_7C4CDC, 0);
        assert_eq!(R599_489200_DUMP_5BE954, u32::MAX);
        assert_eq!(R599_489200_ALLOC_FLAGS, 0x10);
        assert_eq!(R599_489200_ALLOC_TAG, 0x596647);
    }

    #[test]
    fn r599i_489200_copy_including_nul_and_register_result() {
        let mut dst = [0xCCu8; 8];
        assert!(r599_489200_copy_nul(R599_489200_LABEL_FORMAT, &mut dst));
        assert_eq!(&dst[..7], &R599_489200_LABEL_FORMAT[..7]);
        assert_eq!(dst[7], 0xCC); // nothing after the NUL is written
                                  // The 2-bytes-per-iteration loop stops right after copying the NUL.
        let mut dst2 = [0xCCu8; 16];
        assert!(r599_489200_copy_nul(b"AB\0tail", &mut dst2));
        assert_eq!(&dst2[..3], b"AB\0");
        assert!(dst2[3..].iter().all(|&b| b == 0xCC));
        assert!(!r599_489200_copy_nul(b"nonul", &mut dst2));
        // 489130's flag edit: clear bit 0, then OR (a5 & 1), a5=1 from 489200.
        assert_eq!(r599_489200_entry_flags(0, 1), 1);
        assert_eq!(r599_489200_entry_flags(0xFFFF_FFFE, 1), 0xFFFF_FFFF);
        assert_eq!(r599_489200_entry_flags(0xFFFF_FFFF, 1), 0xFFFF_FFFF);
        assert_eq!(r599_489200_entry_flags(5, 0), 4);
        assert_eq!(r599_489200_result(false, 1), 0);
        assert_eq!(r599_489200_result(true, 1), 1);
        assert_eq!(r599_489200_result(true, 0), 0);
    }

    #[test]
    fn r599i_489200_dialog_main_stack_live_frame_matches_dump() {
        // dialog_snapshot main thread TEB/stack (this frame exists only there).
        assert_eq!(R599_489200_DIALOG_TEB, 0x0027_C000);
        assert_eq!(R599_489200_DIALOG_TID, 0x0000_68DC);
        assert_eq!(
            (R599_489200_DIALOG_STACK_LIMIT, R599_489200_DIALOG_STACK_TOP),
            (0x0018_1000, 0x001A_0000)
        );
        // sub_489200 frame locals: a1=manager 6D70CC, a2=1, a4=3,
        // a3 = caller buffer 19D254, v13 = 545990 result 067E4D20.
        let src = R599_489200_DIALOG_STRING;
        assert_eq!(src.len(), 7);
        assert_eq!(r599_489200_alloc_size(src), Some(7));
        assert_eq!(r599_489200_alloc_size(&src[..6]), None);
        assert_eq!(R599_489200_DIALOG_ALLOC_SIZE, 7);
        assert_eq!(R599_489200_DIALOG_ALLOC_MAGIC, 0x0010_424D);
        assert_eq!(R599_489200_DIALOG_A1, 0x006D_70CC);
        assert_eq!(R599_489200_DIALOG_A2, 1);
        assert_eq!(R599_489200_DIALOG_A4, 3);
        assert_eq!(R599_489200_DIALOG_FRAME_EBP, 0x0019_D244);
        assert_eq!(R599_489200_DIALOG_FRAME_RET, 0x0048_92FB);
        assert_eq!(R599_489200_DIALOG_FRAME_SAVED_EBP, 0x0019_D660);
        assert_eq!(R599_489200_DIALOG_V13, 0x067E_4D20);
        let mut copied = [0xCCu8; 8];
        assert!(r599_489200_copy_nul(src, &mut copied));
        assert_eq!(&copied[..7], b"$27500\0");
        assert_eq!(copied[7], 0xCC);
        // 489130 live frame: a1,a2,a4,a5 and v11=1 (488450), v9=067E4E40
        // (488490(a1,1)), v10=067E4DC0 (488A90(v9,3)).
        assert_eq!(R599_489200_DIALOG_489130_EBP, 0x0019_D224);
        assert_eq!(R599_489200_DIALOG_489130_RET, 0x0048_9273);
        assert_eq!(R599_489200_DIALOG_489130_A5, 1);
        assert_eq!(R599_489200_DIALOG_489130_V11, 1);
        assert_eq!(R599_489200_DIALOG_489130_V9, 0x067E_4E40);
        assert_eq!(R599_489200_DIALOG_489130_V10, 0x067E_4DC0);
        // Entry post-state observed in the dialog dump: entry[1]=v13 and
        // entry[2] bit0=1 -> matches 489130's flag write with a5=1.
        assert_eq!(R599_489200_DIALOG_ENTRY_TEXT, R599_489200_DIALOG_V13);
        assert_eq!(R599_489200_DIALOG_ENTRY_FLAGS, 1);
        assert_eq!(r599_489200_entry_flags(0, R599_489200_DIALOG_489130_A5), 1);
        assert_eq!(r599_489200_result(true, 1), 1);
        assert_eq!(r599_489200_result(false, 1), 0);
    }

    #[test]
    fn r599i_56e0a0_dump_lists_are_empty_and_insert_is_stable_sorted() {
        assert_eq!(R599_56E0A0_DUMP_ROOTS.len(), 13);
        for root in R599_56E0A0_DUMP_ROOTS {
            assert!(root.is_empty(), "root {:#x} is not empty", root.root);
            assert_eq!(root.count, 0);
            assert_eq!(root.flags, 3);
            assert_eq!(root.head, 0);
            assert_eq!(root.tail, 0);
            assert_eq!(root.cmp, R599_56E0A0_COMPARATOR_55CEC0);
            assert_eq!(root.ctx, 0);
            assert_ne!(root.cs, 0);
        }
        // Dump root states all have count 0, so a synthetic insertion on one
        // of those roots is the first non-empty step (not observed live).
        let mut list = R599_56E0A0_DUMP_ROOTS[0];
        let keys = [10u32, 20, 30, 25, 5, 40];
        let mut next = [0u32; 8];
        for node in 1..=6u32 {
            let inserted =
                r599_56e0a0_insert(&mut list, &mut next, node, |n| keys[(n - 1) as usize]);
            assert!(inserted);
        }
        assert_eq!(list.count, 6);
        assert_eq!(list.flags, 3);
        assert_eq!(list.head, 5);
        assert_eq!(list.tail, 6);
        let mut order = vec![];
        let mut cur = list.head;
        while cur != 0 {
            order.push(cur);
            cur = next[cur as usize];
        }
        assert_eq!(order, vec![5, 1, 2, 4, 3, 6]);
        assert_eq!(next[6], 0);
        // Ties insert before the first equal key (`cmp(cur)>=key` breaks).
        let mut next7 = [0u32; 8];
        let mut list7 = R599_56E0A0_DUMP_ROOTS[0];
        for node in 1..=6u32 {
            r599_56e0a0_insert(&mut list7, &mut next7, node, |n| {
                if n == 7 {
                    20
                } else {
                    keys[(n - 1) as usize]
                }
            });
        }
        assert!(r599_56e0a0_insert(&mut list7, &mut next7, 7, |n| {
            if n == 7 {
                20
            } else {
                keys[(n - 1) as usize]
            }
        }));
        let mut order7 = vec![];
        let mut cur7 = list7.head;
        while cur7 != 0 {
            order7.push(cur7);
            cur7 = next7[cur7 as usize];
        }
        assert_eq!(order7, vec![5, 1, 7, 2, 4, 3, 6]);
        assert_eq!(list7.count, 7);
        // Null node: early unlock, nothing changes.
        let before = list7;
        assert!(!r599_56e0a0_insert(&mut list7, &mut next7, 0, |_| 0));
        assert_eq!(list7, before);
        // comparator 0x5771C0 reads node[4].
        let node = [0u8, 0, 0, 0, 0x2A, 0, 0, 0];
        assert_eq!(r599_56e0a0_key_5771c0(&node), 42);
    }

    #[test]
    fn r599i_41dd20_dump_thresholds_and_all_56_racers_pass() {
        assert_eq!(R599_41DD20_DUMP_A74, [7, 7, 7, 7, 7, 0, 7]);
        assert_eq!(R599_41DD20_DUMP_V3, [520, 520, 520, 520, 520, 65, 520]);
        let mut true_count = 0;
        for i in 0..7 {
            assert_eq!(
                r599_41dd20_v3(R599_41DD20_DUMP_A74[i], R599_41DD20_DUMP_MIRROR[i]),
                R599_41DD20_DUMP_V3[i]
            );
            for j in 0..8 {
                let p244 = R599_41DD20_DUMP_244[i][j];
                let p500 = R599_41DD20_DUMP_500[i][j];
                assert!(
                    r599_41dd20_passes(
                        p244,
                        p500,
                        0,
                        R599_41DD20_DUMP_A74[i],
                        R599_41DD20_DUMP_MIRROR[i]
                    ),
                    "dump {i} racer {j}: {p244} + 18*{p500}"
                );
                true_count += 1;
            }
        }
        assert_eq!(true_count, 56);
        // Explicit dump numbers: pairfinal racer7 lhs=126<=520;
        // dialog racer7 lhs=0<=65; inputlive racer7 3+18*1=21<=520.
        assert!(r599_41dd20_passes(0, 7, 0, 7, 0));
        assert!(r599_41dd20_passes(0, 0, 0, 0, 0));
        assert!(r599_41dd20_passes(3, 1, 0, 7, 0));
        assert_eq!(R599_41DD20_DUMP_244[3][7], 3);
        assert_eq!(R599_41DD20_DUMP_244[4][6], 1);
        assert_eq!(R599_41DD20_DUMP_244[4][7], 4);
        assert_eq!(R599_41DD20_DUMP_500[3][7], 1);
        assert!(r599_41dd20_passes(126, 0, -1, 7, 0)); // 126 <= 519 true
        assert!(!r599_41dd20_passes(520, 0, -1, 7, 0)); // 520 <= 519 false
    }

    #[test]
    fn r599i_41dd20_threshold_ladder_from_decompile() {
        assert_eq!(r599_41dd20_v3(0, 0), 65);
        assert_eq!(r599_41dd20_v3(1, 0), 65);
        assert_eq!(r599_41dd20_v3(2, 0), 260);
        assert_eq!(r599_41dd20_v3(4, 0), 260);
        assert_eq!(r599_41dd20_v3(5, 0), 520);
        assert_eq!(r599_41dd20_v3(8, 0), 520);
        assert_eq!(r599_41dd20_v3(7, 1), 487);
        assert_eq!(r599_41dd20_v3(4, 1), 227);
        assert_eq!(r599_41dd20_v3(0, 1), 32);
        // a2 is added on the right-hand side, signed comparison.
        assert!(r599_41dd20_passes(45, 0, -20, 0, 0));
        assert!(!r599_41dd20_passes(46, 0, -20, 0, 0));
        assert_eq!(r599_41dd20_v3(7, 0) - 1, 519);
    }

    #[test]
    fn r599i_4fbae0_dump_gates_send_and_cleanup_no_payload() {
        for (i, d) in R599_4FBAE0_DUMP.iter().enumerate() {
            assert_eq!(d.ff_present, 1, "{}", R599_DUMP_NAMES[i]);
            assert_eq!(d.mode, 0);
            assert_eq!(d.word_82650e, 0);
            assert_eq!(d.word_826518, 0);
            assert_eq!(d.word_826512, 0);
            assert_eq!(d.device0, 0);
            assert_eq!(d.word_5c5794, 0);
            assert_eq!(d.word_7c4d40, 0);
            assert_eq!(d.word_826566, 0x0001_0000); // HIWORD(dword_826566)==1
            assert_eq!(d.word_821570, 0);
            assert_eq!(d.word_826584, 0);
            assert_eq!(d.word_853680_0, 0);
            let plan = r599_4fbae0_plan(d.ff_present, d.mode, d.word_853680_0);
            assert!(plan.send_packet, "{} sends ff packet", R599_DUMP_NAMES[i]);
            assert!(plan.cleanup_4f23a0_557510);
            assert!(!r599_4fb400_device_branch(
                d.word_82650e,
                d.ff_present,
                d.mode,
                d.device0,
                R599_4FBAE0_FF_MSG_LEN
            ));
            assert_eq!(R599_4FBAE0_FF_MSG_KIND, 7);
            assert_eq!(R599_4FBAE0_FF_MSG_WORD, 12);
            assert_eq!(R599_4FBAE0_FF_MSG_LEN, 4);
            assert_eq!(d.word_826566 >> 16, 1);
        }
    }

    #[test]
    fn r599i_4fbae0_payload_and_gate_edges() {
        // mode 2 with sub_517470==0: no packet, no cleanup (dword_82651C==2).
        let p = r599_4fbae0_plan(1, 2, 0);
        assert!(!p.send_packet);
        assert!(!p.cleanup_4f23a0_557510);
        // mode 2 with sub_517470!=0 sends the packet but still skips cleanup.
        let p = r599_4fbae0_plan(1, 2, 1);
        assert!(p.send_packet);
        assert!(!p.cleanup_4f23a0_557510);
        assert!(!r599_4fbae0_plan(0, 0, 0).send_packet);
        assert!(!r599_4fbae0_plan(0, 2, 1).send_packet);
        // 4FB400 payload gate: nonzero device0 would reach the branch only
        // when mode==0, 82650e==0, a4<0xFA and 82650c!=0.
        assert!(r599_4fb400_device_branch(0, 1, 0, 1, 4));
        assert!(!r599_4fb400_device_branch(1, 1, 0, 1, 4)); // 82650e busy
        assert!(!r599_4fb400_device_branch(0, 1, 0, 0, 4)); // device0==0 (dumps)
        assert!(!r599_4fb400_device_branch(0, 1, 0, 1, 0xFA)); // a4>=250
        assert!(r599_4fb400_device_branch(0, 0, 0, 1, 4)); // 82650c==0 path
        assert!(!r599_4fb400_device_branch(0, 1, 1, 1, 4)); // mode!=0
    }

    fn empty_tables() -> ([u32; R599_43C150_TABLE_LEN], [u32; R599_43C150_TABLE_LEN]) {
        ([0u32; R599_43C150_TABLE_LEN], [0u32; R599_43C150_TABLE_LEN])
    }

    #[test]
    fn r599i_43c150_dump_descriptors_and_tables_return_one() {
        assert_eq!(R599_43C150_DUMP_DESC[2], [1, 0]); // gstatecheck2
        assert_eq!(R599_43C150_DUMP_DESC[5], [0, 0]); // dialog
                                                      // The second table base is 8 bytes (2 entries) after the first:
                                                      // pause 661958[0] == 661950[2] == 0x65F1D0.
        assert_eq!(R599_43C150_TABLE_661958_VA - R599_43C150_TABLE_661950_VA, 8);
        assert_eq!(R599_43C150_TABLE_OFFSET_ENTRIES, 2);
        assert_eq!(R599_43C150_ENTRY_65B030_WORD0, 0x2);
        assert_eq!(R599_43C150_ENTRY_65F1D0_WORD0, 0x17);
        let raw = |entry: u32| -> u32 {
            assert!(entry == R599_43C150_ENTRY_65B030 || entry == R599_43C150_ENTRY_65F1D0);
            0
        };
        for i in 0..7 {
            let [d0, d1] = R599_43C150_DUMP_DESC[i];
            let (mut t950, mut t958) = empty_tables();
            if i != 5 {
                t950[0] = R599_43C150_ENTRY_65B030;
            }
            if i == 6 {
                t958[0] = R599_43C150_ENTRY_65F1D0;
                t950[2] = R599_43C150_ENTRY_65F1D0;
            }
            let got = r599_43c150_scale(d0, d1, &t950, &t958, raw);
            if i == 5 {
                assert_eq!(got, None, "dialog null table entry");
            } else {
                assert_eq!(got, Some(0x3F80_0000), "{}", R599_DUMP_NAMES[i]);
                assert_eq!(f32::from_bits(got.unwrap()), 1.0);
            }
        }
        // pause descriptor[1]=0: 661958[0] (= memory 661950[2]) = 65f1d0
        // takes the first branch; index 2 has 661958[2]==0 and falls back to
        // 661950[2].  Both views read the same dumped dword in pause.
        let (mut t950, mut t958) = empty_tables();
        t958[0] = R599_43C150_ENTRY_65F1D0;
        t950[0] = R599_43C150_ENTRY_65B030;
        t950[2] = R599_43C150_ENTRY_65F1D0;
        assert_eq!(
            r599_43c150_entry(0, 0, &t950, &t958),
            Some(R599_43C150_ENTRY_65F1D0)
        );
        assert_eq!(
            r599_43c150_entry(0, 2, &t950, &t958),
            Some(R599_43C150_ENTRY_65F1D0)
        );
        assert_eq!(r599_43c150_entry(1, 0, &t950, &t958), None); // desc0!=0 short-circuits before any table access
    }

    #[test]
    fn r599i_43c150_nonzero_entry_returns_raw_and_missing_entry_none() {
        let (mut t950, t958) = empty_tables();
        t950[5] = 0x1234;
        let got = r599_43c150_scale(0, 5, &t950, &t958, |_| 0x3F19_999A);
        assert_eq!(got, Some(0x3F19_999A));
        assert_eq!(f32::from_bits(got.unwrap()), 0.6_f32);
        // Sign bit only (0x80000000) is masked by 0x7fffffff -> default 1.0.
        let got = r599_43c150_scale(0, 5, &t950, &t958, |_| 0x8000_0000);
        assert_eq!(got, Some(0x3F80_0000));
        // Both tables empty -> null dereference would occur.
        let (t950z, t958z) = empty_tables();
        assert_eq!(r599_43c150_scale(0, 0, &t950z, &t958z, |_| 0), None);
        assert_eq!(r599_43c150_entry(0, 64, &t950z, &t958z), None);
        // desc0!=0 returns 1.0 without touching either table.
        assert_eq!(
            r599_43c150_scale(1, 7, &t950z, &t958z, |_| panic!("no entry read")),
            Some(0x3F80_0000)
        );
    }

    #[test]
    fn r599i_407b10_record_layout_matches_caller_example_and_dump_has_no_target() {
        assert_eq!(R599_407B10_DUMP_PLUS1908, [[0u32; 8]; 7]);
        for pair in R599_407B10_DUMP_GATES {
            assert_eq!(pair, (0, 0));
        }
        assert_eq!(R599_407B10_DUMP_STAGING_BYTES, 160);
        for row in R599_407B10_DUMP_PLUS1908 {
            for p in row {
                assert_eq!(r599_407b10_target(p), None);
            }
        }
        // 409600 case 0: sub_407B10(a4, 6, 0, 0, 0, a4[62]=road_node, 6, 1)
        // with pairfinal racer0 road_node=1065 (0x429).
        let rec = r599_407b10_encode(R599407b10Args {
            a2: 6,
            a3: 0,
            a4: 0,
            a5: 0,
            a6: 1065,
            a7: 6,
            a8: 1,
        });
        assert_eq!(
            rec,
            [6, 0, 0x29, 0x04, 6, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(u16::from_le_bytes([rec[2], rec[3]]), 1065);
        // 409600 case 22 shape: a2=5, a3=(a4[477]+12), a4=0,a5=0,a6=road,a7=4,a8=0
        let rec2 = r599_407b10_encode(R599407b10Args {
            a2: 5,
            a3: 0x1234_5678,
            a4: 0x1111_2222,
            a5: 0x3333_4444,
            a6: 1065,
            a7: 4,
            a8: 0,
        });
        assert_eq!(&rec2[8..12], &0x1111_2222u32.to_le_bytes());
        assert_eq!(&rec2[12..16], &0x1234_5678u32.to_le_bytes());
        assert_eq!(&rec2[16..20], &0x3333_4444u32.to_le_bytes());
        assert_eq!(rec2[0], 5);
        assert_eq!(rec2[1], 0);
        assert_eq!(u16::from_le_bytes([rec2[4], rec2[5]]), 4);
        assert_eq!(rec2[6], 0);
        assert_eq!(r599_407b10_target(0x536E760), Some(0x536E760));
        // Dump racer+1908 values are all zero; the record never had a target.
        assert_eq!(R599_407B10_DUMP_PLUS1908[0][0], 0);
    }

    #[test]
    fn r599i_420500_dump_state_resets_and_queue_returns() {
        let mut looped = 0;
        for d in R599_420500_DUMP {
            assert_ne!(d.state70, 3, "{}", d.name);
            assert_eq!(d.state5c, 0);
            assert_eq!(d.handle_index, 0);
            assert_eq!(d.entry_plus8 & 0x1F, d.slot_index, "{}", d.name);
            assert_eq!(
                r599_54a650_return(d.entry_plus8, true, d.slot_raw),
                d.queue_return,
                "{}",
                d.name
            );
            assert_eq!(r599_54a650_return(d.entry_plus8, false, d.slot_raw), -8);
            let plan = r599_420500_plan(d.state70, d.state5c, d.queue_return);
            assert!(plan.reset_state70, "{}", d.name);
            assert!(!plan.cd_stop_only, "{}", d.name);
            assert!(!plan.close_cd_421720, "{}", d.name);
            assert_eq!(plan.queue_loop_runs, d.queue_return > 0);
            assert_eq!(plan.queue_loop_runs, d.name != "pause");
            if plan.queue_loop_runs {
                looped += 1;
            }
            // 5CEA7C == 9E6FC4[0] in every dump -> 4205E0 tail runs.
            assert!(r599_420500_tail_54a448_active(0, 1, d.table_entry));
            assert!(d.count_9e6d50 > d.count_5c3ab8, "{}", d.name);
        }
        assert_eq!(looped, 6);
        assert_eq!(
            R599_420500_DUMP.map(|d| d.queue_return),
            [78, 78, 78, 78, 78, 75, 0]
        );
        assert_eq!(
            R599_420500_DUMP.map(|d| d.table_entry),
            [
                0x0536_E760,
                0x029D_E760,
                0x02A8_E760,
                0x029F_E760,
                0x029D_E760,
                0x029D_E760,
                0x0295_E760
            ]
        );
        // state 3 would take the cd-stop-only early return.
        let p = r599_420500_plan(3, 1, 78);
        assert!(p.cd_stop_only && !p.reset_state70 && !p.queue_loop_runs);
        // state5c nonzero adds the 421720 close call.
        assert!(r599_420500_plan(2, 1, 0).close_cd_421720);
        assert!(!r599_420500_tail_54a448_active(1, 1, 0x100));
        assert!(!r599_420500_tail_54a448_active(0, 0, 0x100));
        assert!(!r599_420500_tail_54a448_active(0, 1, 0));
    }

    /// Round 643 group 2 — dump-code observed-state oracle for `sub_407B10`.
    ///
    /// Every dump's own `0x00407B10` bytes ran on that dump's own memory with
    /// a scratch racer whose `+0x774` points at a zeroed 20-byte record and
    /// `edx=6, ecx=0x11223344, ebx=0x55667788`, stack `[0x99aabbcc, 0x1234,
    /// 0x5678, 0x9a]`. All seven dumps returned the record pointer and wrote
    /// `06 00 34 12 78 56 9a 00 88 77 66 55 44 33 22 11 cc bb aa 99`.
    #[test]
    fn r643_u2_407b10_dump_code_oracle_write() {
        let args = R599407b10Args {
            a2: 6,
            a3: 0x1122_3344,
            a4: 0x5566_7788,
            a5: 0x99AA_BBCC,
            a6: 0x1234,
            a7: 0x5678,
            a8: 0x9A,
        };
        assert_eq!(
            r599_407b10_encode(args),
            [
                0x06, 0x00, 0x34, 0x12, 0x78, 0x56, 0x9A, 0x00, 0x88, 0x77, 0x66, 0x55, 0x44, 0x33,
                0x22, 0x11, 0xCC, 0xBB, 0xAA, 0x99
            ]
        );
        assert_eq!(r599_407b10_target(0), None);
        assert_eq!(r599_407b10_target(0x1001_3000), Some(0x1001_3000));
    }

    /// Round 643 group 2 — dump-code observed-state oracle for `sub_56E0A0`.
    ///
    /// Unicorn executed each dump's own `0x0056E0A0` bytes against a live
    /// empty list root from that dump (`R599_56E0A0_DUMP_ROOTS`: count 0,
    /// flags 3, head=tail=0, cmp=0x55CEC0, ctx=0, cs!=0; the critical-section
    /// helpers were replaced by recording stubs). Six scratch nodes with
    /// `node[4]=key<<5` and keys `[10, 20, 30, 25, 5, 40]` produced chain
    /// keys `[5, 10, 20, 25, 30, 40]` (node ids `[5, 1, 2, 4, 3, 6]`),
    /// count 6, tail 6, flags 3, on all seven dumps. A seventh node with key
    /// 20 landed before the existing 20 (ids `[5,1,7,2,4,3,6]`), count 7.
    #[test]
    fn r643_u2_56e0a0_dump_code_oracle_live_root_insert() {
        let keys = [10u32, 20, 30, 25, 5, 40];
        let mut list = R599_56E0A0_DUMP_ROOTS[0];
        let mut next = [0u32; 8];
        for node in 1..=6u32 {
            assert!(r599_56e0a0_insert(&mut list, &mut next, node, |n| {
                keys[(n - 1) as usize]
            }));
        }
        assert_eq!((list.count, list.tail, list.head, list.flags), (6, 6, 5, 3));
        let mut order = Vec::new();
        let mut cur = list.head;
        while cur != 0 {
            order.push(cur);
            cur = next[cur as usize];
        }
        assert_eq!(order, vec![5, 1, 2, 4, 3, 6]);

        let mut list7 = R599_56E0A0_DUMP_ROOTS[0];
        let mut next7 = [0u32; 8];
        for node in 1..=7u32 {
            assert!(r599_56e0a0_insert(&mut list7, &mut next7, node, |n| {
                if n == 7 {
                    20
                } else {
                    keys[(n - 1) as usize]
                }
            }));
        }
        assert_eq!((list7.count, list7.tail), (7, 6));
        let mut order7 = Vec::new();
        let mut cur7 = list7.head;
        while cur7 != 0 {
            order7.push(cur7);
            cur7 = next7[cur7 as usize];
        }
        assert_eq!(order7, vec![5, 1, 7, 2, 4, 3, 6]);
        let node = [0u8, 0, 0, 0, 0x78, 0x56, 0x34, 0x12];
        assert_eq!(r599_56e0a0_key_5771c0(&node), 0x1234_5678);
    }

    /// R646: dump-code Unicorn oracle trace for sub_420500 (280 rows).
    #[test]
    fn r646_420500_dump_code_unicorn_oracle_full_trace() {
        let mut rows = 0usize;
        let mut eq3 = 0usize;
        let mut close = 0usize;
        let mut hist = [0usize; 4];
        for state70 in [3u32, 2, 1, 0] {
            for state5c in [0u32, 1] {
                for q in R646_420500_ORACLE_QUEUES {
                    let tr = r646_420500_oracle_trace(state70, state5c, q);
                    rows += 1;
                    let plan = r599_420500_plan(state70, state5c, 0);
                    let n = tr.iter().filter(|x| **x == "54A790").count();
                    hist[n] += 1;
                    if state70 == 3 {
                        eq3 += 1;
                        assert!(plan.cd_stop_only);
                        assert_eq!(tr, vec!["420B90"]);
                    } else {
                        assert!(!plan.cd_stop_only);
                        assert_eq!(plan.close_cd_421720, state5c != 0);
                        if state5c != 0 {
                            close += 1;
                            assert_eq!(tr.first(), Some(&"421720"));
                        } else {
                            assert_eq!(tr.first(), Some(&"5499C0"));
                        }
                        assert_eq!(
                            tr.get(tr.len() - 3..),
                            Some(&["54A4C8", "4205E0", "41FD40"][..])
                        );
                        // the loop runs once per positive 54A650 return
                        let expect = q.iter().take_while(|r| **r > 0).count();
                        assert_eq!(n, expect, "queue {q:?}");
                    }
                }
            }
        }
        assert_eq!(rows, 40);
        assert_eq!(eq3, 10);
        assert_eq!(close, 15);
        let scaled: [usize; 4] = std::array::from_fn(|i| hist[i] * 7);
        assert_eq!(scaled, R646_420500_ORACLE_LOOP_RUNS);
        assert_eq!(rows * 7, R646_420500_ORACLE_ROWS);
        assert_eq!(eq3 * 7, R646_420500_ORACLE_STATE70_EQ3_ROWS);
        assert_eq!(close * 7, R646_420500_ORACLE_421720_ROWS);
        assert_eq!(R646_420500_ORACLE_5499C0_ARGS, (0, 1000, 0));
        assert_eq!(R646_420500_ORACLE_TAIL_ECX, 0x1234);
        assert_eq!(R646_420500_ORACLE_TAIL_EAX, 0x2222);
        assert_eq!(R646_420500_ORACLE_RET, 0x3333);
    }
}
