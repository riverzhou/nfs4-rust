//! Round 628 Batch JD -- dump-numeric alignment of 12 functions (261..265 B, callers=2).
//!
//! Evidence is limited to the decompiled bodies, capstone disassembly of the exact
//! pinned byte ranges, and the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`, never raw
//! VA indexing). Every one of the 12 code ranges is byte-identical in 7/7 dumps (total
//! 3155 bytes: 261 + 4x262 + 3x263 + 3x264 + 265).
//!
//! The module is a compact const-table + table-driven-test translation of the
//! decompiled arithmetic. Globals observed in the dumps are stored next to the logic
//! they feed, and small pure state machines (list index, A/V mode predicate, packet
//! dispatch, spare-object selection, race mode, hud98 mode, rank counter, vector
//! scaling, reset field set, channel crossfade) are executable so branch order and
//! arithmetic can be checked without the retail binary.

#![allow(dead_code)]

pub const R628JD_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R628JdFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R628JD_FUNCS: [R628JdFn; 12] = [
    R628JdFn {
        name: "sub_553D10",
        ea: 0x0055_3D10,
        size: 261,
        sha256: "29b4eaad3993ac944a476ba0f736dbcaf07f8d041cfdbc8beb8dd68aca8ae765",
        fnv64: 0xAE52_844C_0BDD_C33B,
        semantic: "async reader init: 9E9510!=0 -> 553E20; 545990('asyncreader', 80*a1+140); self ptr +0x14; four 56DE80 at +0x1C/+0x38/+0x54/+0x70; 2*a1 x 56DF30 entries at +0x8C stride 40; 54A6A0(553C90,4,3); 5465A0(5544A0,0,1,9E9514); wait 546790 while [9E9510]==0",
        test: "r628jd_553d10_async_reader_layout",
    },
    R628JdFn {
        name: "sub_4191E0",
        ea: 0x0041_91E0,
        size: 262,
        sha256: "2175261999eadf44215f851f2172fd191e81ebd1b05553451f9835e4c9034fa3",
        fnv64: 0xCE6E_7465_D9EA_2457,
        semantic: "3-slot decay: i!=1 && 5CCE44[i]!=0 -> v2=(f32(a1+152)+f32(v5+152)+5.0)*13/60, -limit<=int(v2) -> -18 to 5CCEF8[i]; v4==0 -> +5 to 5CCEEC[i]; count<3 -> -6 (byte+504&0x20 -> -24), halved when word 5CCE5C[i]==0",
        test: "r628jd_4191e0_slot_decay",
    },
    R628JdFn {
        name: "sub_4A2910",
        ea: 0x004A_2910,
        size: 262,
        sha256: "2465af6706293c0f2d61fd377116eca0b2fb748998b63b40a81e97906c25574e",
        fnv64: 0xBC24_39B5_3C54_14B7,
        semantic: "4738B0 -> 0 ('%d is bonus'); 472EA0 -> 0 ('%d is Pursuit'); else switch 72B818: 0/1 -> 1, 2 -> 473030(a1)==0, 3 -> ==1, 4 -> ==2, 5 -> ==3, default 0",
        test: "r628jd_4a2910_mode_predicate",
    },
    R628JdFn {
        name: "sub_523E90",
        ea: 0x0052_3E90,
        size: 262,
        sha256: "183475d6464ee7fa70b452a5c7ae972f090183dc13137a95128af2111716619f",
        fnv64: 0x38B4_2AFA_C16F_DD08,
        semantic: "if word 82650C!=0 && dword 82651C!=2: for i=1..<high16(826566), i!=byte[a1+1]: 4FB400(826524[i],a1,a2,a3); idx=byte[a1+1], p=661A88[idx]; p+684=3, p+544=[a1+2], p+540=7C4CEC*65A9D0, p+560=[a1+6], byte p+1135=1",
        test: "r628jd_523e90_packet_dispatch",
    },
    R628JdFn {
        name: "sub_558360",
        ea: 0x0055_8360,
        size: 262,
        sha256: "27aec41e4555c3f36cdcb61b5398fd660bad38a95d1d488cae95f0d0af5cb846",
        fnv64: 0x02A3_4828_7F18_6162,
        semantic: "9ED3A8!=0 -> return it; s=5580A0(&9ED3B4,a1) == -1 -> return; 9ED3B0=arg; net16 header 0x0200@+0xE, 0xBE08@+0x10, 0x0100@+0x4E; 48-byte copy +0x12; 3 dwords +0x42/+0x46/+0x4A; 9ED3A4=0; CS 5C3A24; 5465A0(558190,0,1,9ED390); spin 546790(1) until 9ED3A8|9ED3A4; closesocket if done",
        test: "r628jd_558360_net_header",
    },
    R628JdFn {
        name: "sub_40C0A0",
        ea: 0x0040_C0A0,
        size: 263,
        sha256: "21b43e8cd885ea1394fcc06446913c0e3b6861c738739432ae6666bbabd4ea0a",
        fnv64: 0xBE69_B889_3661_4400,
        semantic: "scan 661AC8[0..661A64]: skip if (byte+504&1) and state==3 or 4; pick argmin dword+676 (init 10000, best -1); if 853B64+640 < 853B5C and best>=0: [a1+248] = (car[best]+248)-1, wrapping by +65A9D0 if negative; return 448FC0(a2, 6)",
        test: "r628jd_40c0a0_spare_selection",
    },
    R628JdFn {
        name: "sub_438610",
        ea: 0x0043_8610,
        size: 263,
        sha256: "cd8c141b8f29ff7cab29c59fb1b03081ee20ed84bd822061b3e83c3f1d67d0b1",
        fnv64: 0x5036_CE23_7E3A_9581,
        semantic: "655A48=0x1234; 438B30; if 82581C==0: 438590(0x5928E3) -> 41E760; if still 0: 438BD0, two 438C30 (7C4BEC==1 ? (1,0x10)+(2,0x20) : (0,0x10)+(3,0x10)), 437E80(0), 438250, 438B00; 64F3C0 = 0 if 7C4CE4==10 && (7C4CFC|7C4CF8), 1 if 7C4CE4 in {4,12,16,9}, else 2; tail 432F00/43DB00/439C10/4BFC50",
        test: "r628jd_438610_race_init",
    },
    R628JdFn {
        name: "sub_4CE9B0",
        ea: 0x004C_E9B0,
        size: 263,
        sha256: "f03852f57835e0d1be84ce264c06d89b86fbdbecd12488062539c0eb2842b6f4",
        fnv64: 0xD57C_4B9A_D85B_B1EC,
        semantic: "sprintf('%shud98.qfs', 4FC9D0()); 553B30(buf,0x10) -> v6; if 0 return; 4F7340; 5334F0(3,'1555',0x20,7CB09C,v6); 5334F0(3,'Cop5',0x20,7CB0A8,v6); 4F7340; 4CEB30(v6); 4F7340; 5334F0(8287C0&1 ? 3 : 7,'4444',0x100,7CB090,v6); 4F7340; if v6 545B30(v6), v6=0; 4F7340",
        test: "r628jd_4ce9b0_hud98_load",
    },
    R628JdFn {
        name: "sub_41A180",
        ea: 0x0041_A180,
        size: 264,
        sha256: "d5570b8e5110f578b4657f6712343e251c746d9032d85880dd5a8c9c5724defa",
        fnv64: 0x7E28_3503_801A_5C10,
        semantic: "v3=[a1+0x5C4]; special: byte[a1+0x1F8]&1 && 7C4CF0==0 && 7C4CE4==16 && 294 < [a1+0xF8] < 361 -> 5CCE8C-=40; else if 7-cur[+68] > v3 || cur[+72]+6 < v3: entry=64F1A4+84*[a1+0xF8], if 7-entry[+68] <= v3 <= entry[+72]+6 -> v3>=7 ? 5CCE8C+=40 : 5CCE94+=40",
        test: "r628jd_41a180_rank_counter",
    },
    R628JdFn {
        name: "sub_502CA0",
        ea: 0x0050_2CA0,
        size: 264,
        sha256: "1abe9b7da753f97b453abef02e94f9572333d5d7bce5eca72a3f272cf054810b",
        fnv64: 0xCC79_7F5F_5960_00E7,
        semantic: "if word[a1+0x1A4]==0 && u8[+0x450]<0x20 && u8[+0x451]<0x20: scale vectors [a1+0x14..+0x1C] and [a1+0x58..+0x60] by f32 0.8 when (|f32[+0x43C]| in (0,4) && byte[+0x453]==0) || (|x| < 5.0 && byte[+0x453] > 1)",
        test: "r628jd_502ca0_vector_scale",
    },
    R628JdFn {
        name: "sub_51BA30",
        ea: 0x0051_BA30,
        size: 264,
        sha256: "f32111a443a3876bc54c846cdfc7a4fa7ece0d974803ff7a28d752495b4f214c",
        fnv64: 0x60D5_6948_8C11_55C7,
        semantic: "if 853B14!=0 -> 4DE980, 853B14=0; zero 853B24/2C/30/34/28/58/5C and 853B1C; 7C4D28=7C4D24; 7C4D2C=1; if 7C4BE4==0 -> 7C4BE8=0; 46F5E0(7C4BF0); 26 init calls; 853B68=81A9B8; return 81A9B8",
        test: "r628jd_51ba30_reset_sequence",
    },
    R628JdFn {
        name: "sub_47A730",
        ea: 0x0047_A730,
        size: 265,
        sha256: "c7ef6edf8153203f79a17bb18f719a3870737c20359586090d45fc54726d20dc",
        fnv64: 0x4F97_0CE9_2249_E2BB,
        semantic: "pure integer crossfade: v9=a1/2; v6=clamp(a6,0,a2); *a3=255-255*v6/a2; lo=v9-v9**a3/255; hi=v9+v9**a3/255; clamp a5 to [lo,hi]; *a4=255-255*(v7-lo)/(hi-lo), or 128 when hi==lo",
        test: "r628jd_47a730_crossfade",
    },
];

pub const R628JD_TOTAL_BYTES: u32 = 3155;

// ---------------------------------------------------------------------------
// 553D10 -- async reader layout
// ---------------------------------------------------------------------------
pub const R628JD_553D10_HEADER_BYTES: u32 = 0x8C;
pub const R628JD_553D10_ENTRY_BYTES: u32 = 0x28;
pub const R628JD_553D10_SELF_OFF: u32 = 0x14;
pub const R628JD_553D10_SUB_OFFS: [u32; 4] = [0x1C, 0x38, 0x54, 0x70];
pub const R628JD_553D10_ENTRIES_OFF: u32 = 0x8C;
pub const R628JD_553D10_NAME_VA: u32 = 0x005A_A250;
pub const R628JD_553D10_NAME: &[u8] = b"asyncreader\0";
pub const R628JD_553D10_HANDLER: [u32; 4] = [0x0055_3C90, 4, 3, 0xFFFF_FFFF];
pub const R628JD_553D10_PUMP: [u32; 4] = [0x0055_44A0, 0, 1, 0x009E_9514];
pub const R628JD_553D10_9E9510: [u32; 7] = [
    86958256, 43376816, 44097712, 43507888, 43376816, 43376816, 42852528,
];
pub const R628JD_553D10_9E9514: [u32; 7] = [2964, 2808, 2808, 2808, 2808, 2752, 2760];

pub fn r628jd_553d10_alloc_bytes(a1: u32) -> u32 {
    // 2*a1 entries, 80 bytes per a1 plus the 140-byte header.
    80 * a1 + R628JD_553D10_HEADER_BYTES
}

pub fn r628jd_553d10_entry_offsets(a1: u32) -> Vec<u32> {
    (0..2 * a1)
        .map(|i| R628JD_553D10_ENTRIES_OFF + i * R628JD_553D10_ENTRY_BYTES)
        .collect()
}

// ---------------------------------------------------------------------------
// 4191E0 -- three per-entry counters
// ---------------------------------------------------------------------------
pub const R628JD_4191E0_FLT591EC8_BITS: u32 = 0x40A0_0000; // 5.0
pub const R628JD_4191E0_DBL591ED0_BITS: u64 = 0x3FCB_BBBB_BBBB_BBBC; // 13/60
pub const R628JD_4191E0_EDGE: f32 = 5.0;
pub const R628JD_4191E0_RATE: f64 = 13.0 / 60.0;

#[derive(Clone, Copy, Debug)]
pub struct R628Jd4191Slot {
    pub v4: u32,
    pub v5: u32,
    pub v4_152: f32,
    pub v5_152: f32,
    pub flag20: bool,
    pub limit: i32,
    pub count: u32,
    pub word: u16,
    pub acc: i32,
    pub idle: i32,
}

// pairfinal snapshot (the other six dumps differ; see probe output in REPORT.md)
pub const R628JD_4191E0_PAIRFINAL: [R628Jd4191Slot; 3] = [
    R628Jd4191Slot {
        v4: 0x0066_5E90,
        v5: 0x0066_48E8,
        v4_152: 2.234_999_9,
        v5_152: 2.285_895_8,
        flag20: true,
        limit: -3,
        count: 3,
        word: 1,
        acc: -6,
        idle: 0,
    },
    R628Jd4191Slot {
        v4: 0x0066_6964,
        v5: 0x0066_3E14,
        v4_152: 2.274_059_8,
        v5_152: 2.234_999_9,
        flag20: true,
        limit: -6,
        count: 6,
        word: 1,
        acc: -6,
        idle: 0,
    },
    R628Jd4191Slot {
        v4: 0,
        v5: 0,
        v4_152: 0.0,
        v5_152: 0.0,
        flag20: false,
        limit: -10,
        count: 10,
        word: 0,
        acc: 0,
        idle: 5,
    },
];

/// Returns (counter, delta): 0 = dword_5CCEF8, 1 = dword_5CCEEC, 2 = none.
pub fn r628jd_4191e0_delta(
    i: usize,
    v4: u32,
    v5: u32,
    x1: f32,
    x5: f32,
    limit: i32,
    count: u32,
    flag20: bool,
    word: u16,
) -> (u8, i32) {
    if i != 1 && v5 != 0 {
        let v2 =
            (f64::from(x1) + f64::from(x5) + f64::from(R628JD_4191E0_EDGE)) * R628JD_4191E0_RATE;
        if -i64::from(limit) <= v2 as i64 {
            return (0, -18);
        }
    }
    if v4 == 0 {
        return (1, 5);
    }
    if count < 3 {
        let mut v6 = if flag20 { -24 } else { -6 };
        if word == 0 {
            v6 /= 2;
        }
        return (0, v6);
    }
    (2, 0)
}

// ---------------------------------------------------------------------------
// 4A2910 -- race mode predicate
// ---------------------------------------------------------------------------
pub const R628JD_4A2910_MODE_VA: u32 = 0x0072_B818;
pub const R628JD_4A2910_MODE_DUMPS: [u32; 7] = [0; 7];
pub const R628JD_4A2910_JUMPTABLE_VA: u32 = 0x004A_28EC;
pub const R628JD_4A2910_JT: [u32; 6] = [
    0x004A_2983,
    0x004A_2983,
    0x004A_2992,
    0x004A_29B2,
    0x004A_29CC,
    0x004A_29ED,
];
pub const R628JD_4A2910_FMT_BONUS_VA: u32 = 0x0059_7CAD;
pub const R628JD_4A2910_FMT_PURSUIT_VA: u32 = 0x0059_7CBA;
pub const R628JD_4A2910_FMT_BONUS: &[u8] = b"%d is bonus\n\0";
pub const R628JD_4A2910_FMT_PURSUIT: &[u8] = b"%d is Pursuit\n\0";
pub const R628JD_4A2910_LOG_SITE: [u32; 2] = [14, 1];

pub fn r628jd_4a2910_predicate(mode: u32, bonus: bool, pursuit: bool, query: u32) -> u32 {
    if bonus || pursuit {
        return 0;
    }
    match mode {
        0 | 1 => 1,
        2 => u32::from(query == 0),
        3 => u32::from(query == 1),
        4 => u32::from(query == 2),
        5 => u32::from(query == 3),
        _ => 0,
    }
}

// ---------------------------------------------------------------------------
// 523E90 -- event packet write into racer table
// ---------------------------------------------------------------------------
pub const R628JD_523E90_82650C: u16 = 1;
pub const R628JD_523E90_82651C: u32 = 0;
pub const R628JD_523E90_826566: u32 = 0x0001_0000;
pub const R628JD_523E90_LOOP_BOUND: u32 = 0x0001;
pub const R628JD_523E90_7C4CEC: u32 = 2;
pub const R628JD_523E90_65A9D0: [u32; 7] = [1087, 1087, 1087, 1087, 1087, 0, 1087];
pub const R628JD_523E90_STAMP: u32 = 2 * 1087;
pub const R628JD_523E90_661A88: [u32; 2] = [6692248, 6695020];
pub const R628JD_523E90_FIELD_STATE: u32 = 0x2AC;
pub const R628JD_523E90_FIELD_A: u32 = 0x220;
pub const R628JD_523E90_FIELD_STAMP: u32 = 0x21C;
pub const R628JD_523E90_FIELD_B: u32 = 0x230;
pub const R628JD_523E90_FIELD_FLAG: u32 = 0x46F;
pub const R628JD_523E90_STATE: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R628Jd523Out {
    pub state: u32,
    pub a: u32,
    pub stamp: u32,
    pub b: u32,
    pub flag: u8,
}

pub fn r628jd_523e90_loop_count(
    word_82650c: u16,
    dword_82651c: u32,
    dword_826566: u32,
    class: u8,
) -> u32 {
    if word_82650c == 0 || dword_82651c == 2 {
        return 0;
    }
    let bound = dword_826566 >> 16;
    let total = bound.saturating_sub(1);
    if u32::from(class) >= 1 && u32::from(class) < bound {
        total - 1
    } else {
        total
    }
}

pub fn r628jd_523e90_apply(
    packet: &[u8],
    table: &[u32; 2],
    word_82650c: u16,
    dword_82651c: u32,
    dword_826566: u32,
    burst: u32,
    period: u32,
) -> Option<R628Jd523Out> {
    let class = packet[1] as usize;
    let base = *table.get(class)?;
    if base == 0 {
        return None;
    }
    // The real table has bound = 1 in every dump, so the 4FB400 loop is empty; the
    // loop_count helper still models the general branch order and guard.
    let _ = r628jd_523e90_loop_count(word_82650c, dword_82651c, dword_826566, packet[1]);
    let state = 3;
    let a = u32::from_le_bytes([packet[2], packet[3], packet[4], packet[5]]);
    let b = u32::from_le_bytes([packet[6], packet[7], packet[8], packet[9]]);
    Some(R628Jd523Out {
        state,
        a,
        stamp: burst * period,
        b,
        flag: 1,
    })
}

// ---------------------------------------------------------------------------
// 558360 -- async network request header
// ---------------------------------------------------------------------------
pub const R628JD_558360_STATE_ADDR: u32 = 0x009E_D3A8;
pub const R628JD_558360_DONE_ADDR: u32 = 0x009E_D3A4;
pub const R628JD_558360_FD_ADDR: u32 = 0x009E_D3B0;
pub const R628JD_558360_SEM_ADDR: u32 = 0x009E_D390;
pub const R628JD_558360_HDR_ADDR: u32 = 0x009E_D3B4;
pub const R628JD_558360_STATE: [u32; 7] = [0; 7];
pub const R628JD_558360_DONE: [u32; 7] = [0; 7];
pub const R628JD_558360_FD: [u32; 7] = [0; 7];
pub const R628JD_558360_SEM: [u32; 7] = [0; 7];
pub const R628JD_558360_CS_PTR: [u32; 7] = [
    11800544, 2035680, 2035680, 42930144, 2035680, 11014112, 2035680,
];
pub const R628JD_558360_NET_WORDS: [(u32, u16); 3] =
    [(0x0E, 0x0200), (0x10, 0xBE08), (0x4E, 0x0100)];
pub const R628JD_558360_STR_OFF: u32 = 0x12;
pub const R628JD_558360_STR_LEN: u32 = 48;
pub const R628JD_558360_WORDS_OFF: [u32; 3] = [0x42, 0x46, 0x4A];
pub const R628JD_558360_POLL_ARG: u32 = 1;

pub fn r628jd_558360_net16(v: u16) -> u16 {
    v.swap_bytes()
}

// ---------------------------------------------------------------------------
// 40C0A0 -- spare object selection + rewind gate
// ---------------------------------------------------------------------------
pub const R628JD_40C0A0_COUNT: [u32; 7] = [8, 8, 8, 8, 8, 0, 8];
pub const R628JD_40C0A0_853B64: [u32; 7] = [512, 512, 512, 512, 512, 0, 512];
pub const R628JD_40C0A0_853B5C: [u32; 7] = [559, 466, 468, 669, 674, 0, 470];
pub const R628JD_40C0A0_WINDOW: u32 = 640;
pub const R628JD_40C0A0_BEST_INIT: u32 = 10000;
pub const R628JD_40C0A0_OBJECT_FLAGS: [u8; 8] = [0x05, 0x0B, 0x0B, 0x0B, 0x0B, 0x0B, 0x0B, 0x0B];
pub const R628JD_40C0A0_OBJECT_STATES: [u32; 8] = [0; 8];
pub const R628JD_40C0A0_OBJECT_VALUES: [u32; 8] = [8, 7, 6, 5, 4, 3, 2, 1];
pub const R628JD_40C0A0_CHOSEN: [i32; 7] = [7, 7, 7, 7, 7, -1, 7];
pub const R628JD_40C0A0_FIELD_FLAGS: u32 = 0x1F8;
pub const R628JD_40C0A0_FIELD_STATE: u32 = 0x2AC;
pub const R628JD_40C0A0_FIELD_VALUE: u32 = 0x2A4;
pub const R628JD_40C0A0_FIELD_LAP: u32 = 0xF8;

pub fn r628jd_40c0a0_choose(flags: &[u8], states: &[u32], values: &[u32]) -> Option<usize> {
    let mut best = R628JD_40C0A0_BEST_INIT;
    let mut chosen = None;
    for i in 0..flags.len().min(states.len()).min(values.len()) {
        let skip = (flags[i] & 1) != 0 && (states[i] == 3 || states[i] == 4);
        if !skip && values[i] < best {
            best = values[i];
            chosen = Some(i);
        }
    }
    chosen
}

pub fn r628jd_40c0a0_rewind_gate(frame: u32, check: u32, chosen: Option<usize>) -> bool {
    frame + R628JD_40C0A0_WINDOW < check && chosen.is_some()
}

// ---------------------------------------------------------------------------
// 438610 -- race state init / 64F3C0 mode
// ---------------------------------------------------------------------------
pub const R628JD_438610_655A48: [u32; 7] = [4660, 4660, 4660, 4660, 4660, 0, 4660];
pub const R628JD_438610_82581C: [u32; 7] = [0; 7];
pub const R628JD_438610_7C4CE4: [u32; 7] = [0; 7];
pub const R628JD_438610_7C4CF8: [u32; 7] = [0; 7];
pub const R628JD_438610_7C4CFC: [u32; 7] = [0; 7];
pub const R628JD_438610_7C4BEC: [u32; 7] = [0; 7];
pub const R628JD_438610_64F3C0: [u32; 7] = [2, 2, 2, 2, 2, 0, 2];
pub const R628JD_438610_STR_VA: u32 = 0x0059_28E3;
pub const R628JD_438610_STR: &[u8] = b"\0<nonmirrored>\0<mirrored>\0";
pub const R628JD_438610_MODE_ONE: [u32; 4] = [4, 12, 16, 9];
pub const R628JD_438610_MODE_ZERO_RACE: u32 = 10;
pub const R628JD_438610_TAIL: [u32; 4] = [0x0043_2F00, 0x0043_DB00, 0x0043_9C10, 0x004B_FC50];

pub fn r628jd_438610_mode(race: u32, cf8: u32, cfc: u32) -> u32 {
    if race == R628JD_438610_MODE_ZERO_RACE && (cfc != 0 || cf8 != 0) {
        0
    } else if R628JD_438610_MODE_ONE.contains(&race) {
        1
    } else {
        2
    }
}

// ---------------------------------------------------------------------------
// 4CE9B0 -- hud98.qfs loader
// ---------------------------------------------------------------------------
pub const R628JD_4CE9B0_FMT_VA: u32 = 0x0059_96B3;
pub const R628JD_4CE9B0_FMT: &[u8] = b"%shud98.qfs\0";
pub const R628JD_4CE9B0_NAMES: [(u32, &[u8]); 4] = [
    (0x0059_96BF, b"1555\0"),
    (0x0059_96C4, b"Cop5\0"),
    (0x0059_96C9, b"4444\0"),
    (0x0059_96CE, b"4444\0"),
];
pub const R628JD_4CE9B0_SIZES: [u32; 3] = [0x20, 0x20, 0x100];
pub const R628JD_4CE9B0_DSTS: [u32; 3] = [0x007C_B09C, 0x007C_B0A8, 0x007C_B090];
pub const R628JD_4CE9B0_FIRST_MODES: [u32; 2] = [3, 3];
pub const R628JD_4CE9B0_LAST_MODES: [u32; 2] = [3, 7];
pub const R628JD_4CE9B0_8287C0: [u32; 7] = [8; 7];
pub const R628JD_4CE9B0_OPEN_ARG: u32 = 0x10;

pub fn r628jd_4ce9b0_mode(flag_8287c0: u32) -> u32 {
    if flag_8287c0 & 1 != 0 {
        3
    } else {
        7
    }
}

// ---------------------------------------------------------------------------
// 41A180 -- rank interval counter
// ---------------------------------------------------------------------------
pub const R628JD_41A180_FIELD_5C4: u32 = 0x5C4;
pub const R628JD_41A180_FIELD_F8: u32 = 0xF8;
pub const R628JD_41A180_FIELD_FLAG: u32 = 0x1F8;
pub const R628JD_41A180_LAP_LO: i32 = 294; // 0x126
pub const R628JD_41A180_LAP_HI: i32 = 361; // 0x169
pub const R628JD_41A180_RACE: u32 = 16;
pub const R628JD_41A180_COUNTERS: [u32; 2] = [0x005C_CE8C, 0x005C_CE94];
pub const R628JD_41A180_7C4CF0: [u32; 7] = [0; 7];
pub const R628JD_41A180_7C4CE4: [u32; 7] = [0; 7];
pub const R628JD_41A180_5CCE8C: [u32; 7] = [0; 7];
pub const R628JD_41A180_5CCE94: [u32; 7] = [0; 7];
pub const R628JD_41A180_64F1A4: [u32; 7] = [
    96694316, 53112876, 53833772, 53243948, 53112876, 0, 52588588,
];
pub const R628JD_41A180_STRIDE: u32 = 84;
pub const R628JD_41A180_FIELD_A: u32 = 68;
pub const R628JD_41A180_FIELD_B: u32 = 72;
pub const R628JD_41A180_TABLE_ENTRY_A: i32 = 1;
pub const R628JD_41A180_TABLE_ENTRY_B: i32 = 1;
pub const R628JD_41A180_STEP: u32 = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R628Jd41a180Action {
    None,
    Dec8c,
    Inc8c,
    Inc94,
}

pub fn r628jd_41a180_action(
    flag: bool,
    race: u32,
    cf0: u32,
    lap: i32,
    v3: i32,
    cur: (i32, i32),
    target: (i32, i32),
) -> R628Jd41a180Action {
    if flag
        && cf0 == 0
        && race == R628JD_41A180_RACE
        && lap > R628JD_41A180_LAP_LO
        && lap < R628JD_41A180_LAP_HI
    {
        return R628Jd41a180Action::Dec8c;
    }
    if 7 - cur.0 > v3 || cur.1 + 6 < v3 {
        if 7 - target.0 <= v3 && target.1 + 6 >= v3 {
            return if v3 >= 7 {
                R628Jd41a180Action::Inc8c
            } else {
                R628Jd41a180Action::Inc94
            };
        }
    }
    R628Jd41a180Action::None
}

// ---------------------------------------------------------------------------
// 502CA0 -- conditional 3-float vector scaling
// ---------------------------------------------------------------------------
pub const R628JD_502CA0_GATE_WORD: u32 = 0x1A4;
pub const R628JD_502CA0_GATE_BYTES: [u32; 2] = [0x450, 0x451];
pub const R628JD_502CA0_LIMIT_BYTE: u32 = 0x453;
pub const R628JD_502CA0_GATE_LIMIT: u8 = 0x20;
pub const R628JD_502CA0_VALUE: u32 = 0x43C;
pub const R628JD_502CA0_VEC1: u32 = 0x14;
pub const R628JD_502CA0_VEC2: u32 = 0x58;
pub const R628JD_502CA0_SMALL: f32 = 4.0;
pub const R628JD_502CA0_BIG: f32 = 5.0;
pub const R628JD_502CA0_SMALL_BITS: u32 = 0x4080_0000;
pub const R628JD_502CA0_BIG_BITS: u32 = 0x40A0_0000;
pub const R628JD_502CA0_SCALE: f32 = 0.8;
pub const R628JD_502CA0_SCALE_BITS: u32 = 0x3F4C_CCCD;

pub fn r628jd_502ca0_should_scale(
    gate_word: u16,
    byte450: u8,
    byte451: u8,
    value: f32,
    byte453: u8,
) -> bool {
    if gate_word != 0 || byte450 >= R628JD_502CA0_GATE_LIMIT || byte451 >= R628JD_502CA0_GATE_LIMIT
    {
        return false;
    }
    let x = value.abs();
    let small = x > 0.0 && x < R628JD_502CA0_SMALL && byte453 == 0;
    let big = x < R628JD_502CA0_BIG && byte453 > 1;
    small || big
}

pub fn r628jd_502ca0_scale_vec(v: [f32; 3]) -> [f32; 3] {
    [
        v[0] * R628JD_502CA0_SCALE,
        v[1] * R628JD_502CA0_SCALE,
        v[2] * R628JD_502CA0_SCALE,
    ]
}

// ---------------------------------------------------------------------------
// 51BA30 -- reset globals and re-init subsystems
// ---------------------------------------------------------------------------
pub const R628JD_51BA30_853B14: [u32; 7] = [0; 7];
pub const R628JD_51BA30_ZERO_FIELDS: [u32; 8] = [
    0x0085_3B24,
    0x0085_3B2C,
    0x0085_3B30,
    0x0085_3B34,
    0x0085_3B28,
    0x0085_3B58,
    0x0085_3B5C,
    0x0085_3B1C,
];
pub const R628JD_51BA30_7C4D2C: [u32; 7] = [1; 7];
pub const R628JD_51BA30_7C4D28: [u32; 7] = [0; 7];
pub const R628JD_51BA30_7C4D24: [u32; 7] = [0; 7];
pub const R628JD_51BA30_7C4BE4: [u32; 7] = [0; 7];
pub const R628JD_51BA30_7C4BE8: [u32; 7] = [558, 0, 0, 668, 673, 0, 0];
pub const R628JD_51BA30_7C4BF0: [u32; 7] = [
    81753234, 83969625, 84042093, 112316562, 112377093, 177661046, 179530453,
];
pub const R628JD_51BA30_81A9B8: [u32; 7] = [291, 269, 269, 410, 410, 0, 310];
pub const R628JD_51BA30_853B68: [u32; 7] = [291, 269, 270, 410, 411, 0, 310];
pub const R628JD_51BA30_853B58: [u32; 7] = [1, 0, 0, 1, 1, 0, 0];
pub const R628JD_51BA30_853B24: [u32; 7] = [0, 0, 0, 0, 0, 0, 1];
pub const R628JD_51BA30_853B28: [u32; 7] = [0, 0, 0, 0, 0, 0, 253];
pub const R628JD_51BA30_853B30: [u32; 7] = [558, 465, 467, 668, 673, 0, 471];
pub const R628JD_51BA30_853B34: [u32; 7] = [559, 466, 468, 669, 674, 0, 470];
pub const R628JD_51BA30_853B5C: [u32; 7] = [559, 466, 468, 669, 674, 0, 470];
pub const R628JD_51BA30_CALLS: [u32; 26] = [
    0x0046_F5E0,
    0x0050_8B80,
    0x0044_EFE0,
    0x0046_0CA0,
    0x0052_23F0,
    0x0043_1730,
    0x0041_D3B0,
    0x0040_12F0,
    0x0041_94B0,
    0x0041_82F0,
    0x0040_13B0,
    0x0040_5630,
    0x0041_0270,
    0x0040_B1E0,
    0x0040_A1A0,
    0x0040_8400,
    0x0041_4590,
    0x0041_68D0,
    0x0040_CD20,
    0x0043_92C0,
    0x004E_4D70,
    0x0052_6AF0,
    0x0051_15C0,
    0x0052_ADF0,
    0x0042_75D0,
    0x004C_0170,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R628Jd51BaState {
    pub b24: u32,
    pub b28: u32,
    pub b2c: u32,
    pub b30: u32,
    pub b34: u32,
    pub b58: u32,
    pub b5c: u32,
    pub b1c: u32,
    pub d28: u32,
    pub d2c: u32,
    pub b68: u32,
}

pub fn r628jd_51ba30_after_reset(d24: u32, a9b8: u32) -> R628Jd51BaState {
    R628Jd51BaState {
        b24: 0,
        b28: 0,
        b2c: 0,
        b30: 0,
        b34: 0,
        b58: 0,
        b5c: 0,
        b1c: 0,
        d28: d24,
        d2c: 1,
        b68: a9b8,
    }
}

// ---------------------------------------------------------------------------
// 47A730 -- pure integer crossfade helper
// ---------------------------------------------------------------------------
pub const R628JD_47A730_MAX: i32 = 255;
pub const R628JD_47A730_MID: i32 = 128;
pub const R628JD_47A730_HALF: i32 = 2;

pub fn r628jd_47a730_model(a1: i32, a2: i32, a5: i32, a6: i32) -> (i32, i32) {
    let v9 = a1 / R628JD_47A730_HALF;
    let v6 = if a6 < 0 {
        0
    } else if a6 > a2 {
        a2
    } else {
        a6
    };
    let a3 = R628JD_47A730_MAX - R628JD_47A730_MAX * v6 / a2;
    let lo = v9 - v9 * a3 / R628JD_47A730_MAX;
    let hi = v9 * a3 / R628JD_47A730_MAX + v9;
    let span = hi - lo;
    let v7 = if a5 < lo {
        lo
    } else if a5 > hi {
        hi
    } else {
        a5
    };
    if span == 0 {
        (a3, R628JD_47A730_MID)
    } else {
        let result = R628JD_47A730_MAX * (v7 - lo) / span;
        (a3, R628JD_47A730_MAX - result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r628jd_code_pins_and_specs() {
        assert_eq!(
            R628JD_DUMPS,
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
        assert_eq!(R628JD_FUNCS.len(), 12);
        assert_eq!(R628JD_TOTAL_BYTES, 3155);
        let total: u32 = R628JD_FUNCS.iter().map(|f| u32::from(f.size)).sum();
        assert_eq!(total, R628JD_TOTAL_BYTES);
        assert_eq!(
            R628JD_FUNCS
                .iter()
                .map(|f| u32::from(f.size))
                .collect::<Vec<_>>(),
            vec![261, 262, 262, 262, 262, 263, 263, 263, 264, 264, 264, 265]
        );
        let mut names: Vec<&str> = R628JD_FUNCS.iter().map(|f| f.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 12);
        let mut shas: Vec<&str> = R628JD_FUNCS.iter().map(|f| f.sha256).collect();
        shas.sort_unstable();
        shas.dedup();
        assert_eq!(shas.len(), 12);
        let mut fnvs: Vec<u64> = R628JD_FUNCS.iter().map(|f| f.fnv64).collect();
        fnvs.sort_unstable();
        fnvs.dedup();
        assert_eq!(fnvs.len(), 12);
        for f in R628JD_FUNCS.iter() {
            assert_eq!(f.sha256.len(), 64);
            assert!(f
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
            assert_ne!(f.fnv64, 0);
            assert_eq!(f.name, format!("sub_{:06X}", f.ea & 0x00FF_FFFF));
            assert!(f.test.starts_with("r628jd_"));
            assert!(!f.semantic.is_empty());
        }
        assert_eq!(
            R628JD_FUNCS[0].sha256,
            "29b4eaad3993ac944a476ba0f736dbcaf07f8d041cfdbc8beb8dd68aca8ae765"
        );
        assert_eq!(R628JD_FUNCS[0].fnv64, 0xAE52_844C_0BDD_C33B);
        assert_eq!(
            R628JD_FUNCS[11].sha256,
            "c7ef6edf8153203f79a17bb18f719a3870737c20359586090d45fc54726d20dc"
        );
        assert_eq!(R628JD_FUNCS[11].fnv64, 0x4F97_0CE9_2249_E2BB);
    }

    #[test]
    fn r628jd_553d10_async_reader_layout() {
        assert_eq!(R628JD_553D10_HEADER_BYTES, 140);
        assert_eq!(R628JD_553D10_ENTRY_BYTES, 40);
        assert_eq!(R628JD_553D10_SELF_OFF, 20);
        assert_eq!(R628JD_553D10_SUB_OFFS, [0x1C, 0x38, 0x54, 0x70]);
        assert_eq!(R628JD_553D10_ENTRIES_OFF, R628JD_553D10_HEADER_BYTES);
        assert_eq!(R628JD_553D10_NAME, b"asyncreader\0");
        assert_eq!(R628JD_553D10_NAME_VA, 0x005A_A250);
        for (i, &v) in R628JD_553D10_9E9510.iter().enumerate() {
            assert_ne!(v, 0, "9E9510[{i}]");
        }
        assert_eq!(
            R628JD_553D10_9E9514,
            [2964, 2808, 2808, 2808, 2808, 2752, 2760]
        );
        for a1 in 0u32..=4 {
            let bytes = r628jd_553d10_alloc_bytes(a1);
            assert_eq!(bytes, 0x8C + 0x28 * 2 * a1);
            let offs = r628jd_553d10_entry_offsets(a1);
            assert_eq!(offs.len(), 2 * a1 as usize);
            assert_eq!(
                offs.last().copied().unwrap_or(0x8C),
                0x8C + 40 * (2 * a1).saturating_sub(1)
            );
        }
        assert_eq!(r628jd_553d10_entry_offsets(1), vec![0x8C, 0xB4]);
        assert_eq!(R628JD_553D10_HANDLER[0], 0x0055_3C90);
        assert_eq!(R628JD_553D10_HANDLER[1..], [4, 3, 0xFFFF_FFFF]);
        assert_eq!(R628JD_553D10_PUMP, [0x0055_44A0, 0, 1, 0x009E_9514]);
    }

    #[test]
    fn r628jd_4191e0_slot_decay() {
        assert_eq!(R628JD_4191E0_FLT591EC8_BITS, 0x40A0_0000);
        assert_eq!(R628JD_4191E0_EDGE.to_bits(), R628JD_4191E0_FLT591EC8_BITS);
        assert_eq!(R628JD_4191E0_DBL591ED0_BITS, 0x3FCB_BBBB_BBBB_BBBC);
        assert_eq!(R628JD_4191E0_RATE.to_bits(), R628JD_4191E0_DBL591ED0_BITS);
        // pairfinal snapshot drives the model to the observed deltas
        for (i, s) in R628JD_4191E0_PAIRFINAL.iter().enumerate() {
            let (counter, delta) = r628jd_4191e0_delta(
                i, s.v4, s.v5, s.v4_152, s.v5_152, s.limit, s.count, s.flag20, s.word,
            );
            match i {
                0 | 1 => assert_eq!((counter, delta), (2, 0), "slot {i}"),
                _ => assert_eq!((counter, delta), (1, 5)),
            }
        }
        // first branch: v2=(x1+x5+5)*13/60; -limit<=v2 -> -18
        let (c, d) = r628jd_4191e0_delta(0, 0x1000, 0x2000, 3.0, 2.3, -2, 5, true, 1);
        assert_eq!((c, d), (0, -18));
        assert!(r628jd_4191e0_delta(1, 0x1000, 0x2000, 30.0, 30.0, -2, 5, true, 1).1 != -18);
        // count<3 path: -6 / -24, halved when word==0
        assert_eq!(
            r628jd_4191e0_delta(0, 0x1000, 0, 0.0, 0.0, -99, 2, false, 1),
            (0, -6)
        );
        assert_eq!(
            r628jd_4191e0_delta(0, 0x1000, 0, 0.0, 0.0, -99, 2, true, 1),
            (0, -24)
        );
        assert_eq!(
            r628jd_4191e0_delta(0, 0x1000, 0, 0.0, 0.0, -99, 2, true, 0),
            (0, -12)
        );
        assert_eq!(
            r628jd_4191e0_delta(0, 0x1000, 0, 0.0, 0.0, -99, 2, false, 0),
            (0, -3)
        );
    }

    #[test]
    fn r628jd_4a2910_mode_predicate() {
        assert_eq!(R628JD_4A2910_MODE_VA, 0x0072_B818);
        assert_eq!(R628JD_4A2910_MODE_DUMPS, [0; 7]);
        assert_eq!(
            R628JD_4A2910_JT,
            [0x4A2983, 0x4A2983, 0x4A2992, 0x4A29B2, 0x4A29CC, 0x4A29ED]
        );
        assert_eq!(R628JD_4A2910_FMT_BONUS, b"%d is bonus\n\0");
        assert_eq!(R628JD_4A2910_FMT_PURSUIT, b"%d is Pursuit\n\0");
        assert_eq!(R628JD_4A2910_LOG_SITE, [14, 1]);
        for mode in 0..=6u32 {
            for q in 0..=4u32 {
                let want = match mode {
                    0 | 1 => 1,
                    2 => u32::from(q == 0),
                    3 => u32::from(q == 1),
                    4 => u32::from(q == 2),
                    5 => u32::from(q == 3),
                    _ => 0,
                };
                assert_eq!(r628jd_4a2910_predicate(mode, false, false, q), want);
                assert_eq!(r628jd_4a2910_predicate(mode, true, false, q), 0);
                assert_eq!(r628jd_4a2910_predicate(mode, false, true, q), 0);
            }
        }
        // dump mode 0 with neither special flag always yields 1
        for &mode in R628JD_4A2910_MODE_DUMPS.iter() {
            assert_eq!(r628jd_4a2910_predicate(mode, false, false, 7), 1);
        }
    }

    #[test]
    fn r628jd_523e90_packet_dispatch() {
        assert_eq!(R628JD_523E90_82650C, 1);
        assert_eq!(R628JD_523E90_82651C, 0);
        assert_eq!(R628JD_523E90_826566, 0x0001_0000);
        assert_eq!(R628JD_523E90_826566 >> 16, R628JD_523E90_LOOP_BOUND);
        assert_eq!(R628JD_523E90_STAMP, 2174);
        assert_eq!(
            R628JD_523E90_STAMP,
            R628JD_523E90_7C4CEC * R628JD_523E90_65A9D0[0]
        );
        assert_eq!(
            R628JD_523E90_65A9D0,
            [1087, 1087, 1087, 1087, 1087, 0, 1087]
        );
        assert_eq!(R628JD_523E90_661A88, [6692248, 6695020]);
        // the guard is true yet the dumped table bound is 1, so the 4FB400 loop is empty
        for class in 0..=3u8 {
            assert_eq!(
                r628jd_523e90_loop_count(
                    R628JD_523E90_82650C,
                    R628JD_523E90_82651C,
                    R628JD_523E90_826566,
                    class
                ),
                0
            );
        }
        assert!(R628JD_523E90_82651C != 2);
        let packet: [u8; 10] = [0, 1, 0x11, 0, 0, 0, 0x22, 0, 0, 0];
        let out = r628jd_523e90_apply(
            &packet,
            &R628JD_523E90_661A88,
            R628JD_523E90_82650C,
            R628JD_523E90_82651C,
            R628JD_523E90_826566,
            R628JD_523E90_7C4CEC,
            R628JD_523E90_65A9D0[0],
        )
        .unwrap();
        assert_eq!(
            out,
            R628Jd523Out {
                state: 3,
                a: 0x11,
                stamp: 2174,
                b: 0x22,
                flag: 1
            }
        );
        assert_eq!(
            [
                R628JD_523E90_FIELD_STATE,
                R628JD_523E90_FIELD_A,
                R628JD_523E90_FIELD_STAMP,
                R628JD_523E90_FIELD_B,
                R628JD_523E90_FIELD_FLAG
            ],
            [684, 544, 540, 560, 1135]
        );
    }

    #[test]
    fn r628jd_558360_net_header() {
        assert_eq!(R628JD_558360_STATE, [0; 7]);
        assert_eq!(R628JD_558360_DONE, [0; 7]);
        assert_eq!(R628JD_558360_FD, [0; 7]);
        assert_eq!(R628JD_558360_SEM, [0; 7]);
        assert_eq!(
            R628JD_558360_CS_PTR,
            [11800544, 2035680, 2035680, 42930144, 2035680, 11014112, 2035680]
        );
        assert_eq!(r628jd_558360_net16(2), 0x0200);
        assert_eq!(r628jd_558360_net16(0x08BE), 0xBE08);
        assert_eq!(r628jd_558360_net16(1), 0x0100);
        let base = R628JD_558360_HDR_ADDR;
        for (off, word) in R628JD_558360_NET_WORDS {
            assert_eq!(
                base + off,
                match off {
                    0x0E => 0x009E_D3C2,
                    0x10 => 0x009E_D3C4,
                    _ => 0x009E_D402,
                }
            );
            assert_eq!(
                r628jd_558360_net16(match off {
                    0x0E => 2,
                    0x10 => 0x08BE,
                    _ => 1,
                }),
                word
            );
        }
        assert_eq!(R628JD_558360_STR_OFF + R628JD_558360_STR_LEN, 0x42);
        assert_eq!(R628JD_558360_WORDS_OFF, [0x42, 0x46, 0x4A]);
        assert_eq!(R628JD_558360_WORDS_OFF[2] + 4, 0x4E);
        assert_eq!(R628JD_558360_POLL_ARG, 1);
    }

    #[test]
    fn r628jd_40c0a0_spare_selection() {
        assert_eq!(R628JD_40C0A0_COUNT, [8, 8, 8, 8, 8, 0, 8]);
        assert_eq!(R628JD_40C0A0_CHOSEN, [7, 7, 7, 7, 7, -1, 7]);
        assert_eq!(R628JD_40C0A0_BEST_INIT, 10000);
        assert_eq!(R628JD_40C0A0_WINDOW, 640);
        assert_eq!(
            r628jd_40c0a0_choose(
                &R628JD_40C0A0_OBJECT_FLAGS,
                &R628JD_40C0A0_OBJECT_STATES,
                &R628JD_40C0A0_OBJECT_VALUES
            ),
            Some(7)
        );
        assert_eq!(r628jd_40c0a0_choose(&[], &[], &[]), None);
        for i in 0..7usize {
            let chosen = if i == 5 { None } else { Some(7) };
            assert_eq!(
                r628jd_40c0a0_rewind_gate(R628JD_40C0A0_853B64[i], R628JD_40C0A0_853B5C[i], chosen),
                false,
                "dump {i}"
            );
        }
        assert!(!r628jd_40c0a0_rewind_gate(100, 740, Some(2))); // 100+640 == 740
        assert!(r628jd_40c0a0_rewind_gate(100, 741, Some(2)));
        assert!(!r628jd_40c0a0_rewind_gate(100, 741, None));
        // state 3/4 only skipped when flag bit0 is set
        assert_eq!(r628jd_40c0a0_choose(&[1, 1], &[3, 4], &[1, 2]), None);
        assert_eq!(r628jd_40c0a0_choose(&[0, 0], &[3, 4], &[1, 2]), Some(0));
        assert_eq!(r628jd_40c0a0_choose(&[1, 0], &[3, 4], &[8, 2]), Some(1));
    }

    #[test]
    fn r628jd_438610_race_init() {
        assert_eq!(
            R628JD_438610_655A48,
            [4660, 4660, 4660, 4660, 4660, 0, 4660]
        );
        assert_eq!(R628JD_438610_82581C, [0; 7]);
        assert_eq!(R628JD_438610_7C4CE4, [0; 7]);
        assert_eq!(R628JD_438610_7C4CF8, [0; 7]);
        assert_eq!(R628JD_438610_7C4CFC, [0; 7]);
        assert_eq!(R628JD_438610_7C4BEC, [0; 7]);
        assert_eq!(R628JD_438610_64F3C0, [2, 2, 2, 2, 2, 0, 2]);
        assert!(R628JD_438610_STR.starts_with(b"\0<nonmirrored>\0<mirrored>\0"));
        for i in [0usize, 1, 2, 3, 4, 6] {
            assert_eq!(R628JD_438610_64F3C0[i], 2);
            assert_eq!(
                r628jd_438610_mode(
                    R628JD_438610_7C4CE4[i],
                    R628JD_438610_7C4CF8[i],
                    R628JD_438610_7C4CFC[i]
                ),
                2
            );
        }
        assert_eq!(r628jd_438610_mode(10, 0, 0), 2);
        assert_eq!(r628jd_438610_mode(10, 1, 0), 0);
        assert_eq!(r628jd_438610_mode(10, 0, 1), 0);
        for r in [4u32, 12, 16, 9] {
            assert_eq!(r628jd_438610_mode(r, 0, 0), 1);
        }
        assert_eq!(
            R628JD_438610_TAIL,
            [0x0043_2F00, 0x0043_DB00, 0x0043_9C10, 0x004B_FC50]
        );
    }

    #[test]
    fn r628jd_4ce9b0_hud98_load() {
        assert_eq!(R628JD_4CE9B0_FMT, b"%shud98.qfs\0");
        assert_eq!(R628JD_4CE9B0_NAMES[0].1, b"1555\0");
        assert_eq!(R628JD_4CE9B0_NAMES[1].1, b"Cop5\0");
        assert_eq!(R628JD_4CE9B0_NAMES[2].1, b"4444\0");
        assert_eq!(R628JD_4CE9B0_NAMES[3].1, b"4444\0");
        assert_eq!(R628JD_4CE9B0_SIZES, [0x20, 0x20, 0x100]);
        assert_eq!(R628JD_4CE9B0_DSTS, [0x007C_B09C, 0x007C_B0A8, 0x007C_B090]);
        assert_eq!(R628JD_4CE9B0_8287C0, [8; 7]);
        assert_eq!(R628JD_4CE9B0_OPEN_ARG, 0x10);
        for &flag in R628JD_4CE9B0_8287C0.iter() {
            assert_eq!(flag & 1, 0);
            assert_eq!(r628jd_4ce9b0_mode(flag), 7);
        }
        assert_eq!(r628jd_4ce9b0_mode(9), 3);
        assert_eq!(R628JD_4CE9B0_FIRST_MODES, [3, 3]);
        assert_eq!(R628JD_4CE9B0_LAST_MODES, [3, 7]);
    }

    #[test]
    fn r628jd_41a180_rank_counter() {
        assert_eq!(R628JD_41A180_LAP_LO, 294);
        assert_eq!(R628JD_41A180_LAP_HI, 361);
        assert_eq!(R628JD_41A180_RACE, 16);
        assert_eq!(R628JD_41A180_STRIDE, 84);
        assert_eq!(R628JD_41A180_FIELD_A, 68);
        assert_eq!(R628JD_41A180_FIELD_B, 72);
        assert_eq!(R628JD_41A180_STEP, 40);
        assert_eq!(R628JD_41A180_COUNTERS, [0x005C_CE8C, 0x005C_CE94]);
        assert_eq!(R628JD_41A180_7C4CF0, [0; 7]);
        assert_eq!(R628JD_41A180_7C4CE4, [0; 7]);
        assert_eq!(R628JD_41A180_5CCE8C, [0; 7]);
        assert_eq!(R628JD_41A180_5CCE94, [0; 7]);
        assert_ne!(R628JD_41A180_64F1A4[0], 0);
        assert_eq!(R628JD_41A180_64F1A4[5], 0);
        let one = (R628JD_41A180_TABLE_ENTRY_A, R628JD_41A180_TABLE_ENTRY_B);
        assert_eq!(one, (1, 1));
        // special window: flag bit0, 7C4CF0==0, race 16, lap in (294,361)
        assert_eq!(
            r628jd_41a180_action(true, 16, 0, 300, 5, one, one),
            R628Jd41a180Action::Dec8c
        );
        assert_eq!(
            r628jd_41a180_action(true, 16, 0, 294, 5, one, one),
            R628Jd41a180Action::None
        );
        assert_eq!(
            r628jd_41a180_action(true, 16, 0, 361, 5, one, one),
            R628Jd41a180Action::None
        );
        assert_eq!(
            r628jd_41a180_action(true, 16, 1, 300, 5, one, one),
            R628Jd41a180Action::None
        );
        // dump tables hold (1,1), so the normal branch never fires for cur/target (1,1)
        for v3 in -4..=20 {
            assert_eq!(
                r628jd_41a180_action(false, 0, 0, 0, v3, one, one),
                R628Jd41a180Action::None
            );
        }
        // cur range [4,10] -> v3=12 enters; target range [7,16] -> inc8c
        assert_eq!(
            r628jd_41a180_action(false, 0, 0, 0, 12, (3, 4), (0, 10)),
            R628Jd41a180Action::Inc8c
        );
        // cur range [4,10]; v3=3 enters, target range [3,16] -> inc94
        assert_eq!(
            r628jd_41a180_action(false, 0, 0, 0, 3, (3, 4), (4, 10)),
            R628Jd41a180Action::Inc94
        );
        // v3=7 boundary chooses the 5CCE8C counter
        assert_eq!(
            r628jd_41a180_action(false, 0, 0, 0, 7, (10, 0), (7, 1)),
            R628Jd41a180Action::Inc8c
        );
    }

    #[test]
    fn r628jd_502ca0_vector_scale() {
        assert_eq!(R628JD_502CA0_SMALL.to_bits(), R628JD_502CA0_SMALL_BITS);
        assert_eq!(R628JD_502CA0_BIG.to_bits(), R628JD_502CA0_BIG_BITS);
        assert_eq!(R628JD_502CA0_SCALE.to_bits(), R628JD_502CA0_SCALE_BITS);
        assert_eq!(R628JD_502CA0_SMALL_BITS, 0x4080_0000);
        assert_eq!(R628JD_502CA0_BIG_BITS, 0x40A0_0000);
        assert_eq!(R628JD_502CA0_SCALE_BITS, 0x3F4C_CCCD);
        assert_eq!(R628JD_502CA0_VEC2 - R628JD_502CA0_VEC1, 0x44);
        assert!(r628jd_502ca0_should_scale(0, 0, 0, 1.0, 0));
        assert!(r628jd_502ca0_should_scale(0, 0, 0, -3.99, 0));
        assert!(!r628jd_502ca0_should_scale(0, 0, 0, 0.0, 0));
        assert!(r628jd_502ca0_should_scale(0, 0, 0, 0.0, 2));
        assert!(!r628jd_502ca0_should_scale(0, 0, 0, 4.0, 0));
        assert!(!r628jd_502ca0_should_scale(0, 0, 0, 4.9, 0));
        assert!(r628jd_502ca0_should_scale(0, 0, 0, 4.9, 2));
        assert!(!r628jd_502ca0_should_scale(0, 0, 0, 5.0, 2));
        assert!(!r628jd_502ca0_should_scale(0, 0, 0, 1.0, 1));
        assert!(!r628jd_502ca0_should_scale(1, 0, 0, 1.0, 0));
        assert!(!r628jd_502ca0_should_scale(0, 0x20, 0, 1.0, 0));
        assert!(!r628jd_502ca0_should_scale(0, 0, 0x20, 1.0, 0));
        assert!(r628jd_502ca0_should_scale(0, 0x1F, 0x1F, 1.0, 0));
        let scaled = r628jd_502ca0_scale_vec([1.0, 2.0, 3.0]);
        assert_eq!(scaled[0].to_bits(), 0x3F4C_CCCD);
        assert_eq!(scaled[1], 2.0 * R628JD_502CA0_SCALE);
        assert_eq!(scaled[2], 3.0 * R628JD_502CA0_SCALE);
    }

    #[test]
    fn r628jd_51ba30_reset_sequence() {
        assert_eq!(R628JD_51BA30_853B14, [0; 7]);
        assert_eq!(
            R628JD_51BA30_ZERO_FIELDS,
            [
                0x0085_3B24,
                0x0085_3B2C,
                0x0085_3B30,
                0x0085_3B34,
                0x0085_3B28,
                0x0085_3B58,
                0x0085_3B5C,
                0x0085_3B1C
            ]
        );
        assert_eq!(R628JD_51BA30_7C4D2C, [1; 7]);
        assert_eq!(R628JD_51BA30_7C4D28, [0; 7]);
        assert_eq!(R628JD_51BA30_7C4D24, [0; 7]);
        assert_eq!(R628JD_51BA30_7C4BE4, [0; 7]);
        assert_eq!(R628JD_51BA30_7C4BE8, [558, 0, 0, 668, 673, 0, 0]);
        assert_eq!(R628JD_51BA30_81A9B8, [291, 269, 269, 410, 410, 0, 310]);
        assert_eq!(R628JD_51BA30_853B68, [291, 269, 270, 410, 411, 0, 310]);
        assert_eq!(R628JD_51BA30_CALLS.len(), 26);
        assert_eq!(R628JD_51BA30_CALLS[0], 0x0046_F5E0);
        assert_eq!(R628JD_51BA30_CALLS[25], 0x004C_0170);
        let mut sorted = R628JD_51BA30_CALLS.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), 26);
        let mut equal = 0;
        for i in 0..7 {
            let st = r628jd_51ba30_after_reset(R628JD_51BA30_7C4D24[i], R628JD_51BA30_81A9B8[i]);
            assert_eq!(st.b68, R628JD_51BA30_81A9B8[i]);
            assert_eq!(st.d2c, 1);
            assert_eq!(st.d28, R628JD_51BA30_7C4D24[i]);
            assert_eq!(
                [st.b24, st.b28, st.b2c, st.b30, st.b34, st.b58, st.b5c, st.b1c],
                [0; 8]
            );
            if R628JD_51BA30_853B68[i] == R628JD_51BA30_81A9B8[i] {
                equal += 1;
            } else {
                assert_eq!(
                    (R628JD_51BA30_853B68[i] as i64 - R628JD_51BA30_81A9B8[i] as i64).abs(),
                    1
                );
            }
        }
        assert_eq!(equal, 5);
    }

    #[test]
    fn r628jd_47a730_crossfade() {
        assert_eq!(R628JD_47A730_MAX, 255);
        assert_eq!(R628JD_47A730_MID, 128);
        assert_eq!(r628jd_47a730_model(200, 100, 80, 50), (128, 179));
        assert_eq!(r628jd_47a730_model(200, 100, 50, -1), (255, 192));
        assert_eq!(r628jd_47a730_model(200, 100, 80, 100), (0, 128));
        assert_eq!(r628jd_47a730_model(200, 100, 80, 150), (0, 128));
        assert_eq!(r628jd_47a730_model(200, 100, 300, 50), (128, 0));
        assert_eq!(r628jd_47a730_model(200, 100, -5, 50), (128, 255));
        assert_eq!(r628jd_47a730_model(200, 100, 80, 200), (0, 128));
        assert_eq!(r628jd_47a730_model(201, 100, 80, 50), (128, 179));
        assert_eq!(r628jd_47a730_model(1, 1, 0, 1), (0, 128));
        for a6 in 0..=10i32 {
            for a5 in [0, 10, 50, 99, 100] {
                let (a3, a4) = r628jd_47a730_model(100, 100, a5, a6);
                assert!((0..=255).contains(&a3));
                assert!((0..=255).contains(&a4));
            }
        }
    }
}
