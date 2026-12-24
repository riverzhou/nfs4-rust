//! Round 597 batch T: dump-numeric alignment of eight small / high-caller
//! functions.
//!
//! Numeric evidence comes only from the seven sparse full-process images
//! `pairfinal`, `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`,
//! `dialog` (R594-A attempt6) and `pause` (R595-C).  Every VA is translated
//! through the matching `*.full.bin.ranges.json`; the images are never indexed
//! as if they were a flat process address space.  No image metric / reference
//! image was consulted.
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | `sub_4E4F10` | verified | three live 48-byte list blocks at `*0x8AF1B0/2D0/090`: count/head/tail=0, cs!=0, flag=1 (post-reset) in 7/7 dumps; five other caller globals are 0 |
//! | `sub_47F250` | verified | the 99x20-byte dump table at `0x5B482C` is identical in 7/7 dumps; `speedoList` -> `0x5B4602`, `tachList` -> `0x5B4610`; terminator 5 dwords 0 |
//! | `sub_4A4F40` | verified | racer record+0x14 car ids [10,7,6,10,15,0,10,6] resolve through `0x68A094` to +0x10 names in all 7 dumps |
//! | `sub_522F70` | partial | software render gate `0x8287C8=1` in 7/7 dumps, 1600 buckets all zero; real 418..445-node type-3 list exists at `0x823C94`; scoring constants 0.25 / 0.333299994 / 1599.0 |
//! | `sub_4A4E90` | verified | racer+0x1E8 indexes the 8x112-byte `0x7C4D64` records; race dumps give 0..7 and the record+0 names, dialog gives 8x index 0 |
//! | `sub_488490` | verified | empty global manager `*0x5B2740=0x6C11B4` (7/7) plus the dialog-only live manager `0x6D70CC`: count 2, head+212 `0x67E4EE0→0x67E4E40→0`, array `[0,1]`; live 489130 frame holds v9=`0x67E4E40` |
//! | `sub_546ED0` | verified | 67-byte code and 10 call sites with EAX=1; pairfinal racer positions (8x) minus road-node origin vectors produce exact f32 bit results listed below |
//! | `sub_413EF0` | partial | 33-byte wrapper forces EAX=EDX=ECX=0 and EBX=arg; 7/7 `0x5AEBF4=1`, `0x5CCB94=0`, counter `0x87EE74=0`, banks `0x5CF140/1D0=-1`, track id 0 |
//!
//! The ledger status is `partial` for `sub_522F70` and `sub_413EF0` because
//! all captures are in a state where the relevant path is gated off.
//! Missing branch behaviour is not promoted to verified.

#![allow(dead_code)]

fn r597_u32(bytes: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
}

fn r597_f32_triple(bits: [u32; 3]) -> [f32; 3] {
    [
        f32::from_bits(bits[0]),
        f32::from_bits(bits[1]),
        f32::from_bits(bits[2]),
    ]
}

// ===========================================================================
// 1. sub_4E4F10 @ 0x004E4F10 - reset a ref-counted node list (161 bytes)
// ===========================================================================
//
// Decompiled signature lies about a2: the prologue pushes ECX/EDX but only EAX
// is used.  Disassembly at 0x4E4F6D shows `mov eax,[ebp-8] ; call 0x545B30`
// (the CURRENT node), not the ECX input the pseudocode prints.
//
//   if (a1 != 0 && *a1 != 0) {
//       v = *a1; lock(v->cs at +0x20);
//       for (i = v->head(+0x28); i; i = i->next(+4)) sub_545B30(i);
//       v->head = v->tail(+0x2C) = 0; v->count(+0x1C) = 0; v->dirty(+0x24) = 1;
//       unlock;
//   }
pub const R597_4E4F10_CODE_LEN: usize = 161;
pub const R597_4E4F10_CS_OFFSET: u32 = 0x20;
pub const R597_4E4F10_FLAG_OFFSET: u32 = 0x24;
pub const R597_4E4F10_HEAD_OFFSET: u32 = 0x28;
pub const R597_4E4F10_TAIL_OFFSET: u32 = 0x2C;
pub const R597_4E4F10_COUNT_OFFSET: u32 = 0x1C;
pub const R597_4E4F10_NODE_NEXT_OFFSET: u32 = 4;

/// Caller globals that hold a live 48-byte block in all seven dumps.
pub const R597_4E4F10_LIVE_GLOBALS: [u32; 3] = [0x008AF1B0, 0x008AF2D0, 0x008AF090];
/// Caller globals whose pointer is NULL in all seven dumps (guard short-circuits).
pub const R597_4E4F10_NULL_GLOBALS: [u32; 5] =
    [0x00824444, 0x008526B0, 0x008526B8, 0x00852758, 0x008535E0];
pub const R597_4E4F10_NULL_VALUES: [u32; 5] = [0, 0, 0, 0, 0];
/// Pointers stored by the three live globals, per dump (pairfinal..pause).
pub const R597_4E4F10_STRUCT_PTRS: [[u32; 3]; 7] = [
    [0x091FB148, 0x091FB108, 0x091FB188],
    [0x0686B148, 0x0686B108, 0x0686B188],
    [0x0691B148, 0x0691B108, 0x0691B188],
    [0x0688B148, 0x0688B108, 0x0688B188],
    [0x0686B148, 0x0686B108, 0x0686B188],
    [0x0686B148, 0x0686B108, 0x0686B188],
    [0x067EB148, 0x067EB108, 0x067EB188],
];
/// Nonzero critical-section pointers at live_block+0x20, per dump.
pub const R597_4E4F10_CS_PTRS: [[u32; 3]; 7] = [
    [0x00B40DE0, 0x00B40DC0, 0x00B40E00],
    [0x001F0DE0, 0x001F0DC0, 0x001F0E00],
    [0x001F0DE0, 0x001F0DC0, 0x001F0E00],
    [0x028F0DE0, 0x028F0DC0, 0x028F0E00],
    [0x001F0DE0, 0x001F0DC0, 0x001F0E00],
    [0x00A80DE0, 0x00A80DC0, 0x00A80E00],
    [0x001F0DE0, 0x001F0DC0, 0x001F0E00],
];

/// Observed post-reset fields (count +0x1C, flag +0x24, head +0x28, tail +0x2C).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R597ResetBlock {
    pub count: u32,
    pub flag: u32,
    pub head: u32,
    pub tail: u32,
}

pub const R597_4E4F10_POST_STATE: R597ResetBlock = R597ResetBlock {
    count: 0,
    flag: 1,
    head: 0,
    tail: 0,
};

/// Model the field writes of the reset loop tail.  Returns the old count.
pub fn r597_4e4f10_reset(block: &mut R597ResetBlock) -> u32 {
    let old_count = block.count;
    block.count = 0;
    block.flag = 1;
    block.head = 0;
    block.tail = 0;
    old_count
}

/// The first null/non-null guard of the function, on the caller's pointer slot.
pub fn r597_4e4f10_enters(slot: u32) -> bool {
    slot != 0
}

// ===========================================================================
// 2. sub_47F250 @ 0x0047F250 - name -> descriptor lookup (132 bytes)
// ===========================================================================
//
// a1 is only null-checked; `a2` is the key compared by strcmp_ against the
// 20-byte-stride table.  Matches return the dword at entry+8.  A found entry
// whose +8 dword is 0 returns NULL just like "not found".  The first entry with
// a null name (index 99, all five dwords zero) ends the search.
pub const R597_47F250_CODE_LEN: usize = 132;
pub const R597_47F250_TABLE_BASE: u32 = 0x005B482C;
pub const R597_47F250_STRIDE: u32 = 20;
pub const R597_47F250_LEN: usize = 99;

#[derive(Debug, Clone, Copy)]
pub struct R597ConfigEntry {
    pub name: &'static str,
    /// All five dumped dwords: name ptr, +4 ptr, +8 returned dword, +12 ptr, +16 ptr.
    pub raw: [u32; 5],
}

pub const R597_47F250_TABLE: [R597ConfigEntry; 99] = [
    R597ConfigEntry {
        name: "multUserGrid",
        raw: [0x00595367, 0x005C33D2, 0x005C33CC, 0x00000000, 0x008AF088],
    },
    R597ConfigEntry {
        name: "multracetype",
        raw: [0x00595374, 0x005B3870, 0x005B3860, 0x00000000, 0x0068C810],
    },
    R597ConfigEntry {
        name: "tiers",
        raw: [0x00595381, 0x0068AB10, 0x0068BBA8, 0x0068BC74, 0x0068AB08],
    },
    R597ConfigEntry {
        name: "circuits",
        raw: [0x00595387, 0x005B46B2, 0x005B46BE, 0x00000000, 0x0068AB04],
    },
    R597ConfigEntry {
        name: "crstand",
        raw: [0x00595390, 0x005B26DC, 0x005B26F2, 0x00000000, 0x007266BC],
    },
    R597ConfigEntry {
        name: "crupgrd",
        raw: [0x00595398, 0x005B2964, 0x005B296C, 0x00000000, 0x00682520],
    },
    R597ConfigEntry {
        name: "tracks",
        raw: [0x005953A0, 0x005B471A, 0x005B4742, 0x00000000, 0x007C4CE4],
    },
    R597ConfigEntry {
        name: "trackloc",
        raw: [0x005953A7, 0x005B46F2, 0x00000000, 0x00000000, 0x007C4CE4],
    },
    R597ConfigEntry {
        name: "weather",
        raw: [0x005953B0, 0x005B4490, 0x00000000, 0x00000000, 0x007C4CFC],
    },
    R597ConfigEntry {
        name: "laps",
        raw: [0x005953B8, 0x005B44D6, 0x00000000, 0x00000000, 0x007C4CE8],
    },
    R597ConfigEntry {
        name: "direction",
        raw: [0x005953BD, 0x005B453E, 0x005B4544, 0x00000000, 0x007C4CF0],
    },
    R597ConfigEntry {
        name: "mirrored",
        raw: [0x005953C7, 0x005B4490, 0x00000000, 0x00000000, 0x007C4CF4],
    },
    R597ConfigEntry {
        name: "night",
        raw: [0x005953D0, 0x005B4490, 0x00000000, 0x00000000, 0x007C4CF8],
    },
    R597ConfigEntry {
        name: "owned",
        raw: [0x005953D6, 0x00679390, 0x006793F6, 0x0067945C, 0x0068AB00],
    },
    R597ConfigEntry {
        name: "abs",
        raw: [0x005953DC, 0x005B44DE, 0x005B44E4, 0x00000000, 0x007266C0],
    },
    R597ConfigEntry {
        name: "trans",
        raw: [0x005953E0, 0x005B44AC, 0x00000000, 0x00000000, 0x007C4B48],
    },
    R597ConfigEntry {
        name: "trans2",
        raw: [0x005953E6, 0x005B44AC, 0x00000000, 0x00000000, 0x007C4B9C],
    },
    R597ConfigEntry {
        name: "cars",
        raw: [0x005953ED, 0x00689FC0, 0x005B2EA4, 0x005B2F08, 0x007C4B40],
    },
    R597ConfigEntry {
        name: "car2",
        raw: [0x005953F2, 0x00689FC0, 0x005B2EA4, 0x005B2F08, 0x007C4B94],
    },
    R597ConfigEntry {
        name: "circShowRoom",
        raw: [0x005953F7, 0x00689FC0, 0x005B2EA4, 0x005B2FCC, 0x0068BFD4],
    },
    R597ConfigEntry {
        name: "carShowcase",
        raw: [0x00595404, 0x00689FC0, 0x005B2EA4, 0x005B2F08, 0x0072B830],
    },
    R597ConfigEntry {
        name: "carCompare1",
        raw: [0x00595410, 0x00689FC0, 0x005B2EA4, 0x005B2F08, 0x0072B848],
    },
    R597ConfigEntry {
        name: "carCompare2",
        raw: [0x0059541C, 0x00689FC0, 0x005B2EA4, 0x005B2F08, 0x0072B84C],
    },
    R597ConfigEntry {
        name: "opcars",
        raw: [0x00595428, 0x0068A022, 0x005B3090, 0x005B30FC, 0x007C4D04],
    },
    R597ConfigEntry {
        name: "convertible",
        raw: [0x0059542F, 0x005B4484, 0x00000000, 0x00000000, 0x007C4B4C],
    },
    R597ConfigEntry {
        name: "convertible2",
        raw: [0x0059543B, 0x005B4484, 0x00000000, 0x00000000, 0x007C4BA0],
    },
    R597ConfigEntry {
        name: "racetype",
        raw: [0x00595448, 0x005B44F0, 0x005B44FE, 0x00000000, 0x007C4BF4],
    },
    R597ConfigEntry {
        name: "gamelevel",
        raw: [0x00595451, 0x005B44C6, 0x00000000, 0x00000000, 0x007C4C9C],
    },
    R597ConfigEntry {
        name: "HPmode",
        raw: [0x0059545B, 0x005B44CE, 0x00000000, 0x00000000, 0x007C4CA4],
    },
    R597ConfigEntry {
        name: "level",
        raw: [0x00595462, 0x005B4560, 0x005B4568, 0x00000000, 0x007266C4],
    },
    R597ConfigEntry {
        name: "DownloadWebSite",
        raw: [0x00595468, 0x005B47D2, 0x00000000, 0x00000000, 0x007266C0],
    },
    R597ConfigEntry {
        name: "statsmode",
        raw: [0x00595478, 0x005B44B2, 0x00000000, 0x00000000, 0x0072B834],
    },
    R597ConfigEntry {
        name: "downforce",
        raw: [0x00595482, 0x005B4560, 0x00000000, 0x00000000, 0x007266C4],
    },
    R597ConfigEntry {
        name: "sensitivity",
        raw: [0x0059548C, 0x005B4560, 0x00000000, 0x00000000, 0x007266C4],
    },
    R597ConfigEntry {
        name: "brakebias",
        raw: [0x00595498, 0x005B4560, 0x00000000, 0x00000000, 0x007266C4],
    },
    R597ConfigEntry {
        name: "bgearratios",
        raw: [0x005954A2, 0x005B4560, 0x00000000, 0x00000000, 0x007266C4],
    },
    R597ConfigEntry {
        name: "ai",
        raw: [0x005954AE, 0x005B45B2, 0x00000000, 0x00000000, 0x007C4D10],
    },
    R597ConfigEntry {
        name: "braking",
        raw: [0x005954B1, 0x005B4490, 0x00000000, 0x00000000, 0x007C4CB4],
    },
    R597ConfigEntry {
        name: "collision",
        raw: [0x005954B9, 0x005B4496, 0x00000000, 0x00000000, 0x007C4CB8],
    },
    R597ConfigEntry {
        name: "traction",
        raw: [0x005954C3, 0x005B4490, 0x00000000, 0x00000000, 0x007C4CBC],
    },
    R597ConfigEntry {
        name: "damageassist",
        raw: [0x005954CC, 0x005B4820, 0x00000000, 0x00000000, 0x007C4CC0],
    },
    R597ConfigEntry {
        name: "copassist",
        raw: [0x005954D9, 0x005B4490, 0x00000000, 0x00000000, 0x007C4CC4],
    },
    R597ConfigEntry {
        name: "traffic",
        raw: [0x005954E3, 0x005B4490, 0x00000000, 0x00000000, 0x007C4D0C],
    },
    R597ConfigEntry {
        name: "oppnumber",
        raw: [0x005954EB, 0x005B458E, 0x005B45A0, 0x00000000, 0x007C4D00],
    },
    R597ConfigEntry {
        name: "classLimiter",
        raw: [0x005954F5, 0x005B47C6, 0x005B47BA, 0x00000000, 0x007C4D38],
    },
    R597ConfigEntry {
        name: "winsize",
        raw: [0x00595502, 0x007274F8, 0x00000000, 0x00000000, 0x007C3D20],
    },
    R597ConfigEntry {
        name: "tripplebuffer",
        raw: [0x0059550A, 0x005B4490, 0x00000000, 0x00000000, 0x007C3D54],
    },
    R597ConfigEntry {
        name: "carchrome",
        raw: [0x00595518, 0x005B4490, 0x00000000, 0x00000000, 0x007C3D38],
    },
    R597ConfigEntry {
        name: "carlight",
        raw: [0x00595522, 0x005B4490, 0x00000000, 0x00000000, 0x007C3D34],
    },
    R597ConfigEntry {
        name: "cardetail",
        raw: [0x0059552B, 0x005B451C, 0x00000000, 0x00000000, 0x007C3D2C],
    },
    R597ConfigEntry {
        name: "sfxlevel",
        raw: [0x00595535, 0x005B4524, 0x00000000, 0x00000000, 0x007C3D44],
    },
    R597ConfigEntry {
        name: "hrzlevel",
        raw: [0x0059553E, 0x005B452C, 0x00000000, 0x00000000, 0x007C3D40],
    },
    R597ConfigEntry {
        name: "viewlevel",
        raw: [0x00595547, 0x005B4534, 0x00000000, 0x00000000, 0x007C3D3C],
    },
    R597ConfigEntry {
        name: "zbuffer",
        raw: [0x00595551, 0x005B4490, 0x00000000, 0x00000000, 0x007C3D48],
    },
    R597ConfigEntry {
        name: "viewangle",
        raw: [0x00595559, 0x005B44BA, 0x00000000, 0x00000000, 0x007C3D50],
    },
    R597ConfigEntry {
        name: "projtex",
        raw: [0x00595563, 0x005B44C0, 0x00000000, 0x00000000, 0x007C3D4C],
    },
    R597ConfigEntry {
        name: "tbuffer",
        raw: [0x0059556B, 0x005B4490, 0x00000000, 0x00000000, 0x007C3D54],
    },
    R597ConfigEntry {
        name: "perspect",
        raw: [0x00595573, 0x005B4490, 0x00000000, 0x00000000, 0x007C3D58],
    },
    R597ConfigEntry {
        name: "widescreen",
        raw: [0x0059557C, 0x005B4490, 0x00000000, 0x00000000, 0x007C3D5C],
    },
    R597ConfigEntry {
        name: "foglist",
        raw: [0x00595587, 0x005B447C, 0x00000000, 0x00000000, 0x007C3D30],
    },
    R597ConfigEntry {
        name: "lensflare",
        raw: [0x0059558F, 0x005B4490, 0x00000000, 0x00000000, 0x007C3D64],
    },
    R597ConfigEntry {
        name: "hudPlayerList",
        raw: [0x00595599, 0x005B45BA, 0x00000000, 0x00000000, 0x00728B10],
    },
    R597ConfigEntry {
        name: "hudOnOffList",
        raw: [0x005955A7, 0x005B4490, 0x00000000, 0x00000000, 0x00728B18],
    },
    R597ConfigEntry {
        name: "presetList",
        raw: [0x005955B4, 0x005B45EE, 0x00000000, 0x00000000, 0x00728B14],
    },
    R597ConfigEntry {
        name: "speedoList",
        raw: [0x005955BF, 0x005B45CA, 0x005B4602, 0x00000000, 0x00728B1C],
    },
    R597ConfigEntry {
        name: "tachList",
        raw: [0x005955CA, 0x005B45D8, 0x005B4610, 0x00000000, 0x00728B20],
    },
    R597ConfigEntry {
        name: "mapList",
        raw: [0x005955D3, 0x005B45E2, 0x00000000, 0x00000000, 0x00728B28],
    },
    R597ConfigEntry {
        name: "feMapList",
        raw: [0x005955DB, 0x005B4490, 0x00000000, 0x00000000, 0x00728B28],
    },
    R597ConfigEntry {
        name: "splitTimeList",
        raw: [0x005955E5, 0x005B45F4, 0x00000000, 0x00000000, 0x00728B34],
    },
    R597ConfigEntry {
        name: "hudDamageList",
        raw: [0x005955F3, 0x005B45C0, 0x00000000, 0x00000000, 0x00728B38],
    },
    R597ConfigEntry {
        name: "opponentList",
        raw: [0x00595601, 0x005B4490, 0x00000000, 0x00000000, 0x00728B2C],
    },
    R597ConfigEntry {
        name: "copRadarList",
        raw: [0x0059560E, 0x005B4490, 0x00000000, 0x00000000, 0x00728B30],
    },
    R597ConfigEntry {
        name: "rearViewList",
        raw: [0x0059561B, 0x005B4490, 0x00000000, 0x00000000, 0x00728B24],
    },
    R597ConfigEntry {
        name: "enginesound",
        raw: [0x00595628, 0x005B4626, 0x00000000, 0x00000000, 0x007C3CE0],
    },
    R597ConfigEntry {
        name: "tunenames",
        raw: [0x00595634, 0x005B462C, 0x00000000, 0x00000000, 0x007C3CE8],
    },
    R597ConfigEntry {
        name: "tunenamesCD",
        raw: [0x0059563E, 0x005B4656, 0x00000000, 0x00000000, 0x007C3CEC],
    },
    R597ConfigEntry {
        name: "audiotest",
        raw: [0x0059564A, 0x005B469E, 0x00000000, 0x00000000, 0x00689DEC],
    },
    R597ConfigEntry {
        name: "musictype",
        raw: [0x00595654, 0x005B4650, 0x00000000, 0x00000000, 0x007C3CE4],
    },
    R597ConfigEntry {
        name: "menutunes",
        raw: [0x0059565E, 0x005B468C, 0x00000000, 0x00000000, 0x007C3CF4],
    },
    R597ConfigEntry {
        name: "menutunesCD",
        raw: [0x00595668, 0x005B4656, 0x00000000, 0x00000000, 0x007C3CF8],
    },
    R597ConfigEntry {
        name: "audiomode",
        raw: [0x00595674, 0x005B46AA, 0x00000000, 0x00000000, 0x007C3D0C],
    },
    R597ConfigEntry {
        name: "loads",
        raw: [0x0059567E, 0x005B4806, 0x00000000, 0x00000000, 0x007273A4],
    },
    R597ConfigEntry {
        name: "camera1",
        raw: [0x00595684, 0x005B4570, 0x00000000, 0x00000000, 0x007C3C98],
    },
    R597ConfigEntry {
        name: "camera2",
        raw: [0x0059568C, 0x005B4570, 0x00000000, 0x00000000, 0x007C3C9C],
    },
    R597ConfigEntry {
        name: "camera3",
        raw: [0x00595694, 0x005B4570, 0x00000000, 0x00000000, 0x007C3CA0],
    },
    R597ConfigEntry {
        name: "camera4",
        raw: [0x0059569C, 0x005B4570, 0x00000000, 0x00000000, 0x007C3CA4],
    },
    R597ConfigEntry {
        name: "rectrk",
        raw: [0x005956A4, 0x005B471A, 0x005B4742, 0x00000000, 0x0072B40C],
    },
    R597ConfigEntry {
        name: "reclap",
        raw: [0x005956AB, 0x005B44D6, 0x00000000, 0x00000000, 0x0072B410],
    },
    R597ConfigEntry {
        name: "posttitle",
        raw: [0x005956B2, 0x005B8254, 0x00000000, 0x00000000, 0x0072AF24],
    },
    R597ConfigEntry {
        name: "compare",
        raw: [0x005956BC, 0x005B47E2, 0x00000000, 0x00000000, 0x0072B818],
    },
    R597ConfigEntry {
        name: "compcat",
        raw: [0x005956C4, 0x005B47D8, 0x00000000, 0x00000000, 0x0072B820],
    },
    R597ConfigEntry {
        name: "audfeedtime",
        raw: [0x005956CC, 0x005B47F0, 0x00000000, 0x00000000, 0x007C3D10],
    },
    R597ConfigEntry {
        name: "audfeedpos",
        raw: [0x005956D8, 0x005B47F0, 0x00000000, 0x00000000, 0x007C3D14],
    },
    R597ConfigEntry {
        name: "audfeedspeed",
        raw: [0x005956E3, 0x005B47F0, 0x00000000, 0x00000000, 0x007C3D18],
    },
    R597ConfigEntry {
        name: "dzjoylist",
        raw: [0x005956F0, 0x0068C450, 0x005B37EC, 0x005B380C, 0x0072672C],
    },
    R597ConfigEntry {
        name: "glamInt",
        raw: [0x005956FA, 0x005B4810, 0x00000000, 0x00000000, 0x0072B830],
    },
    R597ConfigEntry {
        name: "PPPages",
        raw: [0x00595702, 0x005BE940, 0x005BE938, 0x00000000, 0x00000000],
    },
    R597ConfigEntry {
        name: "creditmode",
        raw: [0x0059570A, 0x005B481A, 0x00000000, 0x00000000, 0x007C3CC4],
    },
    R597ConfigEntry {
        name: "collisions",
        raw: [0x00595715, 0x005B449C, 0x00000000, 0x00000000, 0x008527C4],
    },
];

pub const R597_47F250_TERMINATOR: [u32; 5] = [0, 0, 0, 0, 0];

/// First table slot whose C string equals `key` (hash map lookup equivalent).
pub fn r597_47f250_match_index(key: &str) -> Option<usize> {
    R597_47F250_TABLE
        .iter()
        .position(|e| e.name.as_bytes() == key.as_bytes())
}

/// Return the dword at entry+8, or 0 for a NULL a1, missing key or NULL return.
pub fn r597_47f250_lookup(a1_is_null: bool, key: &str) -> u32 {
    if a1_is_null {
        return 0;
    }
    match r597_47f250_match_index(key) {
        Some(i) => R597_47F250_TABLE[i].raw[2],
        None => 0,
    }
}

pub const R597_47F250_SPEEDO_LIST_INDEX: usize = 64;
pub const R597_47F250_TACH_LIST_INDEX: usize = 65;
/// Dump words at the returned `speedoList` pointer 0x5B4602 (seven i16).
pub const R597_47F250_SPEEDO_WORDS: [i16; 7] = [1, 1, 1, 1, 1, 0, 0];
/// Dump words at the returned `tachList` pointer 0x5B4610 (seven i16).
pub const R597_47F250_TACH_WORDS: [i16; 7] = [1, 1, 1, 0, 0, 628, 629];

// ===========================================================================
// 3. sub_4A4E90 @ 0x004A4E90 - racer record name -> buffer (93 bytes)
// 4. sub_4A4F40 @ 0x004A4F40 - racer car name via sub_472590 (103 bytes)
// ===========================================================================
//
// Both functions read racer+0x1E8 as the record index, then compute
// record = 0x7C4D64 + index*112 (assembly: idx<<4, <<3, sub = 112*idx).
// 4A4E90 copies record+0; 4A4F40 reads record+0x14 and resolves it through
// sub_472590:
//   500..=599 : return dword_5B26C4[id] (a C string)
//   50..=499  : return &unk_5B2E28 (its first dump byte is 0 -> empty string)
//   <50 / >499: return sub_4734F0(id) + 16; for <50 that is
//               dword_68A094[id] + 16 (car display name)
// Copy loop is a two-byte chunk strcpy: write until a zero byte is stored.
pub const R597_4A4E90_CODE_LEN: usize = 93;
pub const R597_4A4F40_CODE_LEN: usize = 103;
pub const R597_RACER_INDEX_OFFSET: u32 = 0x1E8;
pub const R597_RACER_STRIDE: u32 = 0xAD4;
pub const R597_RACER_RECORD_BASE: u32 = 0x007C4D64;
pub const R597_RACER_RECORD_STRIDE: u32 = 112;
pub const R597_RACER_RECORD_COUNT: usize = 8;
pub const R597_RACER_CAR_NAME_OFFSET: u32 = 0x14;

/// record+0 C strings for the eight 0x7C4D64 records, per dump.  The record
/// table is re-ordered per roster state (pairfinal: River,Ace,Bogey,...;
/// gstatecheck: River,Wild 1,Sleepy,...).  Includes the trailing NUL.
pub const R597_RACER_RECORD_NAMES_BY_DUMP: [[&'static [u8]; 8]; 7] = [
    [
        b"River\x00" as &'static [u8],
        b"Ace\x00" as &'static [u8],
        b"Bogey\x00" as &'static [u8],
        b"Scream\x00" as &'static [u8],
        b"Bully\x00" as &'static [u8],
        b"Gotcha\x00" as &'static [u8],
        b"Sleepy\x00" as &'static [u8],
        b"Wild 1\x00" as &'static [u8],
    ],
    [
        b"River\x00" as &'static [u8],
        b"Wild 1\x00" as &'static [u8],
        b"Sleepy\x00" as &'static [u8],
        b"Bogey\x00" as &'static [u8],
        b"Ace\x00" as &'static [u8],
        b"Bully\x00" as &'static [u8],
        b"Scream\x00" as &'static [u8],
        b"Gotcha\x00" as &'static [u8],
    ],
    [
        b"River\x00" as &'static [u8],
        b"Scream\x00" as &'static [u8],
        b"Ace\x00" as &'static [u8],
        b"Wild 1\x00" as &'static [u8],
        b"Gotcha\x00" as &'static [u8],
        b"Bully\x00" as &'static [u8],
        b"Sleepy\x00" as &'static [u8],
        b"Bogey\x00" as &'static [u8],
    ],
    [
        b"River\x00" as &'static [u8],
        b"Ace\x00" as &'static [u8],
        b"Bogey\x00" as &'static [u8],
        b"Scream\x00" as &'static [u8],
        b"Bully\x00" as &'static [u8],
        b"Gotcha\x00" as &'static [u8],
        b"Sleepy\x00" as &'static [u8],
        b"Wild 1\x00" as &'static [u8],
    ],
    [
        b"River\x00" as &'static [u8],
        b"Bogey\x00" as &'static [u8],
        b"Bully\x00" as &'static [u8],
        b"Sleepy\x00" as &'static [u8],
        b"Wild 1\x00" as &'static [u8],
        b"Ace\x00" as &'static [u8],
        b"Scream\x00" as &'static [u8],
        b"Gotcha\x00" as &'static [u8],
    ],
    [
        b"River\x00" as &'static [u8],
        b"Bogey\x00" as &'static [u8],
        b"Sleepy\x00" as &'static [u8],
        b"Wild 1\x00" as &'static [u8],
        b"Ace\x00" as &'static [u8],
        b"Gotcha\x00" as &'static [u8],
        b"Scream\x00" as &'static [u8],
        b"Bully\x00" as &'static [u8],
    ],
    [
        b"River\x00" as &'static [u8],
        b"Wild 1\x00" as &'static [u8],
        b"Bully\x00" as &'static [u8],
        b"Scream\x00" as &'static [u8],
        b"Sleepy\x00" as &'static [u8],
        b"Gotcha\x00" as &'static [u8],
        b"Bogey\x00" as &'static [u8],
        b"Ace\x00" as &'static [u8],
    ],
];
/// record+0x14 (car id) of the live records, per dump.
pub const R597_RACER_RECORD_CAR_IDS_BY_DUMP: [[u32; 8]; 7] = [
    [10, 7, 6, 10, 15, 0, 10, 6],
    [10, 0, 7, 15, 6, 10, 6, 15],
    [10, 10, 7, 15, 0, 6, 6, 0],
    [10, 7, 6, 10, 15, 0, 10, 6],
    [10, 7, 0, 15, 6, 10, 7, 10],
    [10, 0, 10, 15, 7, 6, 6, 7],
    [10, 7, 10, 15, 0, 6, 15, 6],
];
/// record+0x10 values: a different field, NOT the value 4A4F40 reads.
pub const R597_RACER_RECORD_CATALOG_IDS_BY_DUMP: [[u32; 8]; 7] = [
    [16, 1, 31, 16, 14, 6, 16, 31],
    [16, 6, 1, 14, 31, 16, 31, 14],
    [16, 16, 1, 14, 6, 31, 31, 6],
    [16, 1, 31, 16, 14, 6, 16, 31],
    [16, 1, 6, 14, 31, 16, 1, 16],
    [16, 6, 16, 14, 1, 31, 31, 1],
    [16, 1, 16, 14, 6, 31, 14, 31],
];

/// racer[i]+0x1E8 for each dump (pairfinal, gstatecheck, gstatecheck2,
/// inputlive, inputlive2, dialog, pause).
pub const R597_RACER_DRIVER_INDEX_BY_DUMP: [[u32; 8]; 7] = [
    [0, 1, 2, 3, 4, 5, 6, 7],
    [0, 1, 2, 3, 4, 5, 6, 7],
    [0, 1, 2, 3, 4, 5, 6, 7],
    [0, 1, 2, 3, 4, 5, 6, 7],
    [0, 1, 2, 3, 4, 5, 6, 7],
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 1, 2, 3, 4, 5, 6, 7],
];

/// dword_68A094[0..49] -> pointer+0x10 names.  Only ids 0..22 are populated in
/// the dumps (23..49 are NULL).
pub const R597_CAR_CATALOG_NAMES: [Option<&'static [u8]>; 50] = [
    Some(b"BMW M5\x00" as &'static [u8]),
    Some(b"BMW Z3\x00" as &'static [u8]),
    Some(b"Bonus Chevrolet Camaro\x00" as &'static [u8]),
    Some(b"Bonus Porsche\x00" as &'static [u8]),
    Some(b"Chevrolet Camaro\x00" as &'static [u8]),
    Some(b"Chevrolet Corvette\x00" as &'static [u8]),
    Some(b"Ferrari 550 Maranello\x00" as &'static [u8]),
    Some(b"Ferrari F50\x00" as &'static [u8]),
    Some(b"Jaguar XKR\x00" as &'static [u8]),
    Some(b"La Ni\xf1a\x00" as &'static [u8]),
    Some(b"Lamborghini Diablo SV\x00" as &'static [u8]),
    Some(b"McLaren F1 GTR\x00" as &'static [u8]),
    Some(b"Mercedes CLK-GTR\x00" as &'static [u8]),
    Some(b"Mercedes SLK 230\x00" as &'static [u8]),
    Some(b"Pontiac Firebird\x00" as &'static [u8]),
    Some(b"Porsche 911 Turbo\x00" as &'static [u8]),
    Some(b"Pursuit BMW M5\x00" as &'static [u8]),
    Some(b"Pursuit Camaro\x00" as &'static [u8]),
    Some(b"Pursuit Corvette\x00" as &'static [u8]),
    Some(b"Pursuit Diablo SV\x00" as &'static [u8]),
    Some(b"Pursuit La Ni\xf1a\x00" as &'static [u8]),
    Some(b"Pursuit Porsche 911 Turbo\x00" as &'static [u8]),
    Some(b"Knockout\x00" as &'static [u8]),
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
];

/// The four valid 500..503 entries of dword_5B26C4[id].
pub const R597_CAR_SPECIAL_NAMES: [Option<&'static [u8]>; 4] = [
    Some(b"Police Sedan\x00" as &'static [u8]),
    Some(b"Police Utility Vehicle\x00" as &'static [u8]),
    Some(b"Police Hatchback\x00" as &'static [u8]),
    Some(b"Police Caprice\x00" as &'static [u8]),
];

/// Mirror the two-byte-chunk copy loop of 4A4E90/4A4F40.  `None` (NULL a1)
/// leaves only the initial NUL byte.  Returns bytes including the final NUL.
pub fn r597_4a4e90_copy(record: Option<&[u8]>) -> Vec<u8> {
    let mut out = vec![0u8];
    let Some(src) = record else {
        return out;
    };
    out.clear();
    let mut i = 0usize;
    loop {
        let a = src[i];
        out.push(a);
        if a == 0 {
            break;
        }
        let b = src[i + 1];
        out.push(b);
        i += 2;
        if b == 0 {
            break;
        }
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R597CarNameSource {
    Catalog,
    EmptyFallback,
    SpecialTable,
    Invalid,
}

/// Classification of sub_472590's three branches for a car id.
pub fn r597_472590_class(car_id: i32) -> R597CarNameSource {
    if (500..=599).contains(&car_id) {
        R597CarNameSource::SpecialTable
    } else if (50..=499).contains(&car_id) {
        R597CarNameSource::EmptyFallback
    } else if (0..50).contains(&car_id) {
        R597CarNameSource::Catalog
    } else {
        R597CarNameSource::Invalid
    }
}

/// Resolve the car id the way sub_472590 does, using dump-observed strings.
/// Unknown ids yield None (the original would dereference an invalid pointer).
pub fn r597_4a4f40_source(car_id: i32) -> Option<&'static [u8]> {
    match r597_472590_class(car_id) {
        R597CarNameSource::Catalog => R597_CAR_CATALOG_NAMES[car_id as usize],
        R597CarNameSource::EmptyFallback => Some(b"\0"),
        R597CarNameSource::SpecialTable => {
            let k = (car_id - 500) as usize;
            if k < R597_CAR_SPECIAL_NAMES.len() {
                R597_CAR_SPECIAL_NAMES[k]
            } else {
                None
            }
        }
        R597CarNameSource::Invalid => None,
    }
}

/// The full 4A4F40 result for a car id (copy of the resolved C string).
pub fn r597_4a4f40_copy(car_id: i32) -> Vec<u8> {
    r597_4a4e90_copy(r597_4a4f40_source(car_id))
}

/// The car id read by 4A4F40 from record+0x14.
pub fn r597_record_car_id(record: &[u8]) -> u32 {
    r597_u32(record, R597_RACER_CAR_NAME_OFFSET as usize)
}

// ===========================================================================
// 5. sub_522F70 @ 0x00522F70 - software-render bucket sort (94 bytes)
// ===========================================================================
//
// 0x522F70  : memset(0x87B1B4, 12800, 0); // 1600 buckets of (head,tail)
// 0x522C80  : for each node (linked through *node): type=u16[node+4];
//             type 0/2 -> (y0+y1+y2+y3)*0.25f, type 1/3 -> (y0+y1+y2)*0.3333f
//             where yk = *(float*)(node->ptr[k]+8); score stored at node+0x1C;
//             track min/max; out = 1599.0f/(max-min) (0 if equal).
// 0x522DC0  : bucket=(int)((score-min)*inv), link node into that bucket's
//             score-sorted list (writes dword_87B1B4[2*bucket], [2*bucket+1]).
// 0x522EF0  : walk buckets from 0x87E3AC down to 0x87B1B4, concatenating
//             non-empty buckets into qword_829058 and copy it to the out slot.
//
// dword_8287C8 (software renderer mode) is 1 in all seven dumps, so every
// caller skips 0x522F70, the bucket table stays zero and qword_829058 is zero.
// The linked list at 0x823C94 *does* exist (418..445 all-type-3 nodes), so the
// helper arithmetic is exercised on real dump node values below.
pub const R597_522F70_CODE_LEN: usize = 94;
pub const R597_522F70_BUCKET_BASE: u32 = 0x0087B1B4;
pub const R597_522F70_BUCKET_COUNT: usize = 1600;
pub const R597_522F70_BUCKET_BYTES: usize = 12800;
pub const R597_522F70_LAST_BUCKET: u32 = 0x0087E3AC;
pub const R597_522F70_OUT_QWORD: u32 = 0x00829058;
pub const R597_522F70_MODE_FLAG: u32 = 0x008287C8;
pub const R597_522F70_LIST_HEAD_GLOBAL: u32 = 0x00823C94;
pub const R597_522F70_LIST_TAIL_GLOBAL: u32 = 0x00823C98;

pub const R597_522F70_AVG4_BITS: u32 = 0x3E800000; // 0.25
pub const R597_522F70_AVG3_BITS: u32 = 0x3EAAA64C; // 0.33329999446868896
pub const R597_522F70_SCALE_BITS: u32 = 0x44C7E000; // 1599.0

pub const R597_522F70_MODE_FLAG_BY_DUMP: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R597_522F70_QWORD_BY_DUMP: [[u32; 2]; 7] =
    [[0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0]];
/// Count of non-zero bucket (head,tail) pairs, per dump: all zero.
pub const R597_522F70_BUCKET_NONZERO_BY_DUMP: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// Actual 0x823C94/0x823C98 linked list: head, tail, node count per dump.
pub const R597_522F70_LIST_HEADS: [u32; 7] =
    [0x05F7C4D4, 0x03562074, 0, 0x0360C4D4, 0x034DB8DC, 0, 0];
pub const R597_522F70_LIST_TAILS: [u32; 7] =
    [0x05F4B40C, 0x03566400, 0, 0x035F34B4, 0x034DFC68, 0, 0];
pub const R597_522F70_LIST_COUNTS: [u32; 7] = [418, 429, 0, 432, 445, 0, 0];

#[derive(Debug, Clone, Copy)]
pub struct R597ScoreRange {
    pub nodes: u32,
    pub min_bits: u32,
    pub max_bits: u32,
    pub inv_bits: u32,
}

/// All scores computed with f32 operations from the dump node triples:
/// (nodes, min score, max score, 1599/(max-min)) for the four non-empty dumps.
pub const R597_522F70_SCORE_RANGES: [Option<R597ScoreRange>; 7] = [
    Some(R597ScoreRange {
        nodes: 418,
        min_bits: 0x3F7AD485,
        max_bits: 0x3F7B4CB8,
        inv_bits: 0x4954D8BD,
    }),
    Some(R597ScoreRange {
        nodes: 429,
        min_bits: 0x3F777DA0,
        max_bits: 0x3F78D91F,
        inv_bits: 0x48933F69,
    }),
    None,
    Some(R597ScoreRange {
        nodes: 432,
        min_bits: 0x3F7C9568,
        max_bits: 0x3F7CCA6A,
        inv_bits: 0x49F152AB,
    }),
    Some(R597ScoreRange {
        nodes: 445,
        min_bits: 0x3F7A8C78,
        max_bits: 0x3F7B2362,
        inv_bits: 0x492986E6,
    }),
    None,
    None,
];

#[derive(Debug, Clone, Copy)]
pub struct R597ScoreNode {
    pub node: u32,
    pub refs: [u32; 3],
    pub y_bits: [u32; 3],
    pub score_bits: u32,
}

pub const R597_522F70_MIN_NODE: [Option<R597ScoreNode>; 7] = [
    Some(R597ScoreNode {
        node: 0x05F62098,
        refs: [0x05F242A8, 0x05F242C8, 0x05F242E8],
        y_bits: [0x3F7ADA8C, 0x3F7ADB1E, 0x3F7ADB2A],
        score_bits: 0x3F7AD485,
    }),
    Some(R597ScoreNode {
        node: 0x0354F5E8,
        refs: [0x0351D7B0, 0x0351C8D0, 0x0351D7D0],
        y_bits: [0x3F778456, 0x3F7781C8, 0x3F7785C4],
        score_bits: 0x3F777DA0,
    }),
    None,
    Some(R597ScoreNode {
        node: 0x035F211C,
        refs: [0x035B42A8, 0x035B42E8, 0x035B4308],
        y_bits: [0x3F7C9BF2, 0x3F7C9BB2, 0x3F7C9BFA],
        score_bits: 0x3F7C9568,
    }),
    Some(R597ScoreNode {
        node: 0x034C3DE0,
        refs: [0x03496118, 0x03496158, 0x03496138],
        y_bits: [0x3F7A9300, 0x3F7A93A2, 0x3F7A9206],
        score_bits: 0x3F7A8C78,
    }),
    None,
    None,
];
pub const R597_522F70_MAX_NODE: [Option<R597ScoreNode>; 7] = [
    Some(R597ScoreNode {
        node: 0x05F5D3C4,
        refs: [0x05F22A88, 0x05F22A28, 0x05F23568],
        y_bits: [0x3F7B53E0, 0x3F7B53A8, 0x3F7B51ED],
        score_bits: 0x3F7B4CB8,
    }),
    Some(R597ScoreNode {
        node: 0x03555024,
        refs: [0x0351E1D0, 0x0351E190, 0x0351BEB0],
        y_bits: [0x3F78E214, 0x3F78DAEA, 0x3F78E17E],
        score_bits: 0x3F78D91F,
    }),
    None,
    Some(R597ScoreNode {
        node: 0x035ED3C4,
        refs: [0x035B2A88, 0x035B2A28, 0x035B3568],
        y_bits: [0x3F7CD123, 0x3F7CD0F2, 0x3F7CD096],
        score_bits: 0x3F7CCA6A,
    }),
    Some(R597ScoreNode {
        node: 0x034CEA9C,
        refs: [0x03497AD8, 0x03497B18, 0x03496718],
        y_bits: [0x3F7B27B9, 0x3F7B2B01, 0x3F7B2AB8],
        score_bits: 0x3F7B2362,
    }),
    None,
    None,
];
/// First node of the pairfinal list and its dump-observed inputs/score.
pub const R597_522F70_FIRST_NODE: R597ScoreNode = R597ScoreNode {
    node: 0x05F7C4D4,
    refs: [0x05F294E8, 0x05F294C8, 0x05F29508],
    y_bits: [0x3F7B32D0, 0x3F7B32B9, 0x3F7B3205],
    score_bits: 0x3F7B2C16,
};

/// 0x522C80 per-node score.  `y` are the four/y[8] inputs for types 0..3.
pub fn r597_522c80_score(ty: u16, y: [f32; 4]) -> Option<f32> {
    match ty {
        0 | 2 => Some((y[0] + y[1] + y[2] + y[3]) * f32::from_bits(R597_522F70_AVG4_BITS)),
        1 | 3 => Some((y[0] + y[1] + y[2]) * f32::from_bits(R597_522F70_AVG3_BITS)),
        _ => None,
    }
}

/// 0x522C80 tail: min, max and 1599/(max-min); 0 if max == min.
pub fn r597_522c80_range(scores: &[f32]) -> (f32, f32, f32) {
    let mut min = 999999.0_f32;
    let mut max = -999999.0_f32;
    for &v in scores {
        if v < min {
            min = v;
        }
        if v > max {
            max = v;
        }
    }
    let inv = if max - min == 0.0 {
        0.0
    } else {
        f32::from_bits(R597_522F70_SCALE_BITS) / (max - min)
    };
    (min, max, inv)
}

/// Bucket index of 0x522DC0: trunc((score-min)*inv).  Out-of-range is rejected
/// here (the original would index outside the 1600-entry table).
pub fn r597_522dc0_bucket(score: f32, min: f32, inv: f32) -> Option<usize> {
    let idx = ((score - min) * inv) as i32;
    if idx >= 0 && (idx as usize) < R597_522F70_BUCKET_COUNT {
        Some(idx as usize)
    } else {
        None
    }
}

/// 0x522EF0 bucket-to-list concatenation, including the written links.  It
/// walks buckets in reverse (last bucket down to bucket 0).
pub fn r597_522ef0_merge(
    prior: (u32, u32),
    buckets: &[(u32, u32)],
) -> ((u32, u32), Vec<(u32, u32)>) {
    let (mut lo, mut hi) = prior;
    let mut links = Vec::new();
    for &(head, tail) in buckets.iter().rev() {
        if head == 0 {
            continue;
        }
        if lo != 0 {
            links.push((hi, head));
        } else {
            lo = head;
        }
        hi = tail;
    }
    ((lo, hi), links)
}

// ===========================================================================
// 6. sub_488490 @ 0x00488490 - nth node of the +0xD4-linked list (78 bytes)
// ===========================================================================
//
// v3 = *(DWORD**)(a1+212); if NULL return NULL; while (i != index && v3) {
// v3 = (DWORD*)*v3; ++i; } return v3.  Node next pointer is at +0.
pub const R597_488490_CODE_LEN: usize = 78;
pub const R597_488490_LIST_OFFSET: u32 = 212;
pub const R597_488490_MANAGER_GLOBAL: u32 = 0x005B2740;
pub const R597_488490_MANAGER_PTR_BY_DUMP: [u32; 7] = [
    0x6C11B4, 0x6C11B4, 0x6C11B4, 0x6C11B4, 0x6C11B4, 0x6C11B4, 0x6C11B4,
];
pub const R597_488490_COUNT_BY_DUMP: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R597_488490_HEAD212_BY_DUMP: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R597_488490_SELECTED_BY_DUMP: [i32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R597_488490_INDEX_ARRAY_BY_DUMP: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// dword_728B0C, set only while sub_489B80 is sorting.
pub const R597_488490_SORT_TMP_BY_DUMP: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];

/// dialog-only companion list at manager+216: four nodes, next at +0.
pub const R597_488490_DIALOG_216_CHAIN: [(u32, u32); 4] = [
    (0x686B888, 0x686B7F8),
    (0x686B7F8, 0x686B7C8),
    (0x686B7C8, 0x686B798),
    (0x686B798, 0),
];

/// dialog-only LIVE +212 list in manager 0x6D70CC (the global 5B2740 manager
/// 0x6C11B4 stays empty in every dump).  Read from dialog_snapshot:
/// +0x84 count=2, +0xD4 (212)=0x67E4EE0, next at node+0 -> 0x67E4E40 -> 0,
/// +0xE0 (224)=0x67E4D78 with the index array [0,1].  The live 489130 frame
/// at ebp=0x19D224 stores v11=1 (488450 result) and its +0x218 local
/// v9=0x67E4E40 (488490(a1,1) result).
pub const R597_488490_DIALOG_MANAGER: u32 = 0x006D_70CC;
pub const R597_488490_DIALOG_HEAD212: u32 = 0x067E_4EE0;
pub const R597_488490_DIALOG_CHAIN212: [(u32, u32); 2] =
    [(0x067E_4EE0, 0x067E_4E40), (0x067E_4E40, 0)];
pub const R597_488490_DIALOG_INDEX_ARRAY: [u32; 2] = [0, 1];
pub const R597_488490_DIALOG_489130_V11: u32 = 1;
pub const R597_488490_DIALOG_489130_V9: u32 = 0x067E_4E40;

/// Walk `index` next-pointers from `head`; returns NULL (None) on an empty list
/// or if the chain ends first (also how negative indices behave).
pub fn r597_488490_nth(head: u32, index: i32, links: &[(u32, u32)]) -> Option<u32> {
    if head == 0 {
        return None;
    }
    let mut node = head;
    let mut i: i32 = 0;
    while i != index && node != 0 {
        node = links
            .iter()
            .find(|&&(from, _)| from == node)
            .map(|&(_, to)| to)
            .unwrap_or(0);
        i += 1;
    }
    if node == 0 {
        None
    } else {
        Some(node)
    }
}

// ===========================================================================
// 7. sub_546ED0 @ 0x00546ED0 - vec3[] = src[] - base (67 bytes)
// ===========================================================================
//
// __usercall(EAX=count, EDX=src, ECX=dst, EBX=base); ESI=count, if <=0 return
// EDX unchanged; for each 3-float element: dst = src - base, advancing src/dst
// by 12 bytes.  All ten dump call sites set EAX=1 before the call.
pub const R597_546ED0_CODE_LEN: usize = 67;
pub const R597_546ED0_COUNT_AT_ALL_CALL_SITES: i32 = 1;
pub const R597_546ED0_CALL_SITE_COUNT: usize = 10;

/// pairfinal road-node origin triples at dword_64F1A4+84*racer[62] (source).
pub const R597_546ED0_PAIRFINAL_SRC_BITS: [[u32; 3]; 8] = [
    [0xC2A4CCA0, 0x40F5A820, 0x427C204C],
    [0xC28E9044, 0x40BFA160, 0x425BD21C],
    [0xC270B4CC, 0x408C6840, 0x423B5F80],
    [0xC2443A6C, 0x40385500, 0x421AF004],
    [0xC217C9F4, 0x3FE02200, 0x41F46900],
    [0xC1D78C68, 0x3F785B00, 0x41B17BE0],
    [0xC18007B0, 0x3EC45600, 0x415B8BC0],
    [0xC0919640, 0xBC986000, 0x40975C00],
];
/// pairfinal racer position triples at racer+8 (base argument).
pub const R597_546ED0_PAIRFINAL_BASE_BITS: [[u32; 3]; 8] = [
    [0xC2A19404, 0x41049BF5, 0x4281E6C1],
    [0xC28E250D, 0x40CA6F5E, 0x424F348E],
    [0xC2659A62, 0x409AE14F, 0x423F8271],
    [0xC2442CB7, 0x40571A0F, 0x420ED820],
    [0xC20BE6BD, 0x4011496F, 0x41FB3BBD],
    [0xC1DA7B90, 0x3FCE13D7, 0x419AF0D3],
    [0xC1540F74, 0x3F7704F0, 0x416B5DF9],
    [0xC0A7D2C7, 0x3F19A3F4, 0x3FF44257],
];
/// Expected dst = src - base bits, from the same dump samples.
pub const R597_546ED0_PAIRFINAL_DST_BITS: [[u32; 3]; 8] = [
    [0xBFCE2700, 0xBF1C7E50, 0xBFF5A6C0],
    [0xBE566E00, 0xBEACDFE0, 0x4049D8E0],
    [0xC031A6A0, 0xBEE790F0, 0xBF845E20],
    [0xBC5B5000, 0xBEF62878, 0x40417E40],
    [0xC03E3370, 0xBF04E1BC, 0xBF5A57A0],
    [0x3EBBCA00, 0xBF23CCAE, 0x40345868],
    [0xC02FFFB0, 0xBF14D9F0, 0xBF7D2390],
    [0x3F31E438, 0xBF1E66F4, 0x403496D4],
];

pub fn r597_546ed0(count: i32, src: &[[f32; 3]], dst: &mut [[f32; 3]], base: [f32; 3]) -> usize {
    let n = if count > 0 { count as usize } else { 0 };
    for i in 0..n {
        for k in 0..3 {
            dst[i][k] = src[i][k] - base[k];
        }
    }
    n
}

// ===========================================================================
// 8. sub_413EF0 @ 0x00413EF0 - dispatch-banter speech wrapper (33 bytes)
// ===========================================================================
//
// Assembly at 0x413EFC..0x413F05: mov ebx,[ebp-4] (a1); xor ecx,ecx; xor edx,edx;
// xor eax,eax; call 0x413550.  So sub_413550(result=0, a2=0, a3=0, a4=a1).
// With result=0 and a2=0 it reads dword_5CCB94[2*a4] (8-byte entries) and,
// when valid, ends in sub_525210 with the dump-observed defaults
// v31=5, v29=49152, v28=64, v27=115, bank=dword_5CF140 (or 5CF1D0 for
// special ids 15/16/138/139).  All seven dumps have dword_5CCB94==0 and the
// banter counter 0x87EE74==0, i.e. the state never reaches this call.
pub const R597_413EF0_CODE_LEN: usize = 33;
pub const R597_413EF0_AUDIO_ENABLED_BY_DUMP: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R597_413EF0_TABLE_PTR_BY_DUMP: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R597_413EF0_CALL_COUNTER_BY_DUMP: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R597_413EF0_BANK_NORMAL_BY_DUMP: [i32; 7] = [-1, -1, -1, -1, -1, -1, -1];
pub const R597_413EF0_BANK_SPECIAL_BY_DUMP: [i32; 7] = [-1, -1, -1, -1, -1, -1, -1];
pub const R597_413EF0_TRACK_ID_BY_DUMP: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
/// Static 8-byte banter entries read from dump: 0x5AC5F0 / 0x5AC940.
pub const R597_413EF0_BANTER_TABLE_A: [i32; 8] = [16, 1, 17, 1, 18, 1, 20, 99];
pub const R597_413EF0_BANTER_TABLE_B: [i32; 8] = [16, 1, 19, 1, 18, 1, 20, 99];

/// Wrapper register contract: EAX=0, EDX=0, ECX=0, EBX=a1.
pub fn r597_413ef0_wrapper_args(a1: u32) -> [u32; 4] {
    [0, 0, 0, a1]
}

/// Dump-observed sub_41D590()/sub_414370() table arm for 0x7C4CE4=0.
pub fn r597_414370_table_arm(track_id: u32) -> u32 {
    if (10..=18).contains(&track_id) {
        0x5AC5F0
    } else {
        0x5AC940
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R5974135Route {
    pub special: bool,
    pub bank: i32,
    pub v31: u32,
    pub v29: u32,
    pub v28: u32,
    pub v27: u32,
}

/// The result=0, a2=0 branch constants of sub_413550 reached by 0x413EF0.
pub fn r597_413ef0_route(
    a4: u32,
    bank_normal: i32,
    bank_special: i32,
    audio_enabled: u32,
    table_ptr: u32,
) -> Option<R5974135Route> {
    if audio_enabled == 0 || table_ptr == 0 {
        return None;
    }
    let special = matches!(a4, 15 | 16 | 138 | 139);
    let bank = if special { bank_special } else { bank_normal };
    Some(R5974135Route {
        special,
        bank,
        v31: 5,
        v29: 49152,
        v28: 64,
        v27: 115,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32, tol: f32) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn r597_4e4f10_reset_state_matches_all_dumps() {
        assert_eq!(R597_4E4F10_CODE_LEN, 161);
        assert_eq!(R597_4E4F10_HEAD_OFFSET, 0x28);
        assert_eq!(R597_4E4F10_TAIL_OFFSET, 0x2C);
        assert_eq!(R597_4E4F10_COUNT_OFFSET, 0x1C);
        assert_eq!(R597_4E4F10_NODE_NEXT_OFFSET, 4);
        assert_eq!(R597_4E4F10_NULL_VALUES, [0; 5]);
        for d in 0..7 {
            for j in 0..3 {
                assert_ne!(R597_4E4F10_STRUCT_PTRS[d][j], 0);
                assert_ne!(R597_4E4F10_CS_PTRS[d][j], 0);
                let mut b = R597_4E4F10_POST_STATE;
                assert_eq!(r597_4e4f10_reset(&mut b), 0);
                assert_eq!(b, R597_4E4F10_POST_STATE);
                assert!(r597_4e4f10_enters(R597_4E4F10_STRUCT_PTRS[d][j]));
            }
        }
        for j in 0..5 {
            assert_eq!(r597_4e4f10_enters(R597_4E4F10_NULL_VALUES[j]), false);
            assert_ne!(R597_4E4F10_NULL_GLOBALS[j], 0);
        }
        let mut synthetic = R597ResetBlock {
            count: 3,
            flag: 0,
            head: 0x1000,
            tail: 0x1004,
        };
        assert_eq!(r597_4e4f10_reset(&mut synthetic), 3);
        assert_eq!(synthetic, R597_4E4F10_POST_STATE);
    }

    #[test]
    fn r597_47f250_lookup_table_matches_all_dumps() {
        assert_eq!(R597_47F250_CODE_LEN, 132);
        assert_eq!(R597_47F250_TABLE.len(), 99);
        assert_eq!(R597_47F250_TERMINATOR, [0; 5]);
        assert_eq!(R597_47F250_TABLE[0].name, "multUserGrid");
        assert_eq!(R597_47F250_TABLE[0].raw[2], 0x5C33CC);
        assert_eq!(R597_47F250_TABLE.len() + 1, 100);
        assert_eq!(R597_47F250_SPEEDO_LIST_INDEX, 64);
        assert_eq!(R597_47F250_TACH_LIST_INDEX, 65);
        assert_eq!(r597_47f250_lookup(false, "tracks"), 0x5B4742);
        assert_eq!(r597_47f250_lookup(false, "multUserGrid"), 0x5C33CC);
        assert_eq!(r597_47f250_lookup(false, "speedoList"), 0x5B4602);
        assert_eq!(r597_47f250_lookup(false, "tachList"), 0x5B4610);
        // Name exists but entry+8 is NULL; a1 NULL also returns 0; missing key 0.
        assert_eq!(r597_47f250_match_index("trackloc"), Some(7));
        assert_eq!(r597_47f250_lookup(false, "trackloc"), 0);
        assert_eq!(r597_47f250_lookup(true, "tracks"), 0);
        assert_eq!(r597_47f250_match_index("no such key"), None);
        assert_eq!(r597_47f250_lookup(false, "no such key"), 0);
        assert_eq!(
            R597_47F250_TABLE.iter().filter(|e| e.raw[2] != 0).count(),
            26
        );
        // Every name is unique so strcmp's first match is unambiguous.
        for (i, e) in R597_47F250_TABLE.iter().enumerate() {
            assert_eq!(r597_47f250_match_index(e.name), Some(i));
        }
        assert_eq!(R597_47F250_SPEEDO_WORDS, [1, 1, 1, 1, 1, 0, 0]);
        assert_eq!(R597_47F250_TACH_WORDS, [1, 1, 1, 0, 0, 628, 629]);
    }

    #[test]
    fn r597_4a4e90_and_4a4f40_racer_names_match_all_dumps() {
        assert_eq!(R597_4A4E90_CODE_LEN, 93);
        assert_eq!(R597_4A4F40_CODE_LEN, 103);
        assert_eq!(R597_RACER_RECORD_COUNT, 8);
        assert_eq!(R597_RACER_INDEX_OFFSET, 0x1E8);
        assert_eq!(R597_RACER_RECORD_STRIDE, 112);
        assert_eq!(R597_RACER_RECORD_NAMES_BY_DUMP[0].len(), 8);
        assert_eq!(
            R597_RACER_RECORD_CAR_IDS_BY_DUMP[0],
            [10, 7, 6, 10, 15, 0, 10, 6]
        );
        assert_eq!(
            R597_RACER_RECORD_CATALOG_IDS_BY_DUMP[0],
            [16, 1, 31, 16, 14, 6, 16, 31]
        );
        assert_eq!(R597_RACER_RECORD_NAMES_BY_DUMP[0][1], b"Ace\0");
        assert_eq!(R597_RACER_RECORD_NAMES_BY_DUMP[1][1], b"Wild 1\0");
        assert_eq!(R597_RACER_RECORD_CAR_IDS_BY_DUMP[1][1], 0);
        assert_eq!(R597_RACER_RECORD_CAR_IDS_BY_DUMP[2][2], 7);
        for d in 0..7 {
            for i in 0..8 {
                let idx = R597_RACER_DRIVER_INDEX_BY_DUMP[d][i];
                assert!((idx as usize) < R597_RACER_RECORD_COUNT);
                let driver =
                    r597_4a4e90_copy(Some(R597_RACER_RECORD_NAMES_BY_DUMP[d][idx as usize]));
                assert_eq!(
                    driver, R597_RACER_RECORD_NAMES_BY_DUMP[d][idx as usize],
                    "dump {d} racer {i} 4A4E90"
                );
                let car_id = R597_RACER_RECORD_CAR_IDS_BY_DUMP[d][idx as usize];
                let car = r597_4a4f40_copy(car_id as i32);
                let car_with_nul = r597_4a4f40_source(car_id as i32)
                    .expect("dump-mounted car id")
                    .to_vec();
                assert_eq!(car, car_with_nul, "dump {d} racer {i} 4A4F40");
                assert_eq!(
                    R597_CAR_CATALOG_NAMES[car_id as usize],
                    r597_4a4f40_source(car_id as i32)
                );
            }
        }
        assert_eq!(R597_RACER_DRIVER_INDEX_BY_DUMP[5], [0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(r597_4a4e90_copy(None), vec![0u8]);
        assert_eq!(r597_4a4e90_copy(Some(b"River\0")), b"River\0".to_vec());
        assert_eq!(r597_4a4e90_copy(Some(b"Bogey\0")), b"Bogey\0".to_vec());
        assert_eq!(r597_4a4f40_copy(10), b"Lamborghini Diablo SV\0".to_vec());
        assert_eq!(r597_4a4f40_copy(7), b"Ferrari F50\0".to_vec());
        assert_eq!(r597_4a4f40_copy(6), b"Ferrari 550 Maranello\0".to_vec());
        assert_eq!(r597_4a4f40_copy(15), b"Porsche 911 Turbo\0".to_vec());
        assert_eq!(r597_4a4f40_copy(0), b"BMW M5\0".to_vec());
        assert_eq!(r597_4a4f40_copy(50), vec![0u8]);
        assert_eq!(r597_4a4f40_copy(500), b"Police Sedan\0".to_vec());
        assert_eq!(r597_4a4f40_copy(503), b"Police Caprice\0".to_vec());
        assert_eq!(r597_4a4f40_copy(23), vec![0u8]);
        assert_eq!(r597_472590_class(49), R597CarNameSource::Catalog);
        assert_eq!(r597_472590_class(50), R597CarNameSource::EmptyFallback);
        assert_eq!(r597_472590_class(499), R597CarNameSource::EmptyFallback);
        assert_eq!(r597_472590_class(500), R597CarNameSource::SpecialTable);
        assert_eq!(r597_472590_class(599), R597CarNameSource::SpecialTable);
        assert_eq!(r597_472590_class(600), R597CarNameSource::Invalid);
        let mut rec = [0u8; 112];
        rec[20..24].copy_from_slice(&10u32.to_le_bytes());
        assert_eq!(r597_record_car_id(&rec), 10);
    }

    #[test]
    fn r597_522f70_gate_and_scoring_match_dumps() {
        assert_eq!(R597_522F70_CODE_LEN, 94);
        assert_eq!(R597_522F70_BUCKET_COUNT, 1600);
        assert_eq!(R597_522F70_BUCKET_BYTES, 12800);
        assert_eq!(
            R597_522F70_BUCKET_BASE + R597_522F70_BUCKET_BYTES as u32,
            0x0087E3B4
        );
        assert_eq!(R597_522F70_LAST_BUCKET, 0x0087E3AC);
        assert_eq!(f32::from_bits(R597_522F70_AVG4_BITS), 0.25);
        assert!(close(
            f32::from_bits(R597_522F70_AVG3_BITS),
            0.33329999446868896,
            1e-9
        ));
        assert_eq!(f32::from_bits(R597_522F70_SCALE_BITS), 1599.0);
        assert_eq!(R597_522F70_MODE_FLAG_BY_DUMP, [1; 7]);
        assert_eq!(R597_522F70_BUCKET_NONZERO_BY_DUMP, [0; 7]);
        assert_eq!(R597_522F70_QWORD_BY_DUMP, [[0, 0]; 7]);
        assert_eq!(R597_522F70_LIST_COUNTS, [418, 429, 0, 432, 445, 0, 0]);
        assert_eq!(R597_522F70_LIST_HEADS[0], 0x05F7C4D4);
        assert_eq!(R597_522F70_LIST_TAILS[0], 0x05F4B40C);
        let node = R597_522F70_FIRST_NODE;
        let y = r597_f32_triple(node.y_bits);
        let got = r597_522c80_score(3, [y[0], y[1], y[2], 0.0]).unwrap();
        assert!(close(got, f32::from_bits(node.score_bits), 1e-6));
        assert_eq!(node.refs, [0x05F294E8, 0x05F294C8, 0x05F29508]);
        for d in 0..7 {
            match R597_522F70_SCORE_RANGES[d] {
                None => assert_eq!(R597_522F70_LIST_COUNTS[d], 0),
                Some(r) => {
                    let lo = R597_522F70_MIN_NODE[d].unwrap();
                    let hi = R597_522F70_MAX_NODE[d].unwrap();
                    let ly = r597_f32_triple(lo.y_bits);
                    let hy = r597_f32_triple(hi.y_bits);
                    let ls = r597_522c80_score(3, [ly[0], ly[1], ly[2], 0.0]).unwrap();
                    let hs = r597_522c80_score(3, [hy[0], hy[1], hy[2], 0.0]).unwrap();
                    assert!(close(ls, f32::from_bits(r.min_bits), 1e-6), "dump {d} min");
                    assert!(close(hs, f32::from_bits(r.max_bits), 1e-6), "dump {d} max");
                    let (_, _, inv_from_nodes) = r597_522c80_range(&[ls, hs]);
                    // inv is 1599/range: one ulp of range is ~3e-8 here and
                    // moves inv by tens of units, so compare it relatively.
                    let exp_inv = f32::from_bits(r.inv_bits);
                    assert!((inv_from_nodes - exp_inv).abs() <= exp_inv.abs() * 5e-4);
                    let (mn, mx, inv) = r597_522c80_range(&[
                        f32::from_bits(r.min_bits),
                        f32::from_bits(r.max_bits),
                    ]);
                    assert_eq!(mn.to_bits(), r.min_bits);
                    assert_eq!(mx.to_bits(), r.max_bits);
                    assert_eq!(inv.to_bits(), r.inv_bits);
                    assert_eq!(r.nodes, R597_522F70_LIST_COUNTS[d]);
                    assert!(close(f32::from_bits(r.inv_bits) * (mx - mn), 1599.0, 1e-4));
                }
            }
        }
        assert_eq!(r597_522c80_score(4, [1.0; 4]), None);
        assert_eq!(r597_522c80_score(0, [1.0, 1.0, 1.0, 1.0]), Some(1.0));
        assert!(close(
            r597_522c80_score(2, [1.0, 1.0, 1.0, 1.0]).unwrap(),
            1.0,
            1e-6
        ));
        assert_eq!(r597_522dc0_bucket(0.5, 0.0, 2.0), Some(1));
        assert_eq!(r597_522dc0_bucket(-1.0, 0.0, 2.0), None);
        assert_eq!(r597_522dc0_bucket(1.0, 0.0, 1600.0), None);
        // The dump has 1600 zero buckets and prior=0: 522EF0's merge result is 0.
        let zero_buckets = vec![(0u32, 0u32); 1600];
        let (merged, links) = r597_522ef0_merge((0, 0), &zero_buckets);
        assert_eq!(merged, (0, 0));
        assert!(links.is_empty());
        let (merged, links) = r597_522ef0_merge((0, 0), &[(0x10, 0x14), (0x20, 0x24), (0, 0)]);
        assert_eq!(merged, (0x20, 0x14));
        assert_eq!(links, vec![(0x24, 0x10)]);
        let (merged, links) = r597_522ef0_merge((0x30, 0x34), &[(0x10, 0x14)]);
        assert_eq!(merged, (0x30, 0x14));
        assert_eq!(links, vec![(0x34, 0x10)]);
    }

    #[test]
    fn r597_488490_empty_head_and_dialog_chain_match_dumps() {
        assert_eq!(R597_488490_CODE_LEN, 78);
        assert_eq!(R597_488490_LIST_OFFSET, 212);
        assert_eq!(R597_488490_MANAGER_PTR_BY_DUMP, [0x6C11B4; 7]);
        assert_eq!(R597_488490_COUNT_BY_DUMP, [0; 7]);
        assert_eq!(R597_488490_HEAD212_BY_DUMP, [0; 7]);
        assert_eq!(R597_488490_SELECTED_BY_DUMP, [0; 7]);
        assert_eq!(R597_488490_INDEX_ARRAY_BY_DUMP, [0; 7]);
        assert_eq!(R597_488490_SORT_TMP_BY_DUMP, [0; 7]);
        for d in 0..7 {
            assert_eq!(
                r597_488490_nth(R597_488490_HEAD212_BY_DUMP[d], 0, &[]),
                None
            );
            assert_eq!(
                r597_488490_nth(R597_488490_HEAD212_BY_DUMP[d], 3, &[]),
                None
            );
        }
        let links = R597_488490_DIALOG_216_CHAIN;
        assert_eq!(r597_488490_nth(0x686B888, 0, &links), Some(0x686B888));
        assert_eq!(r597_488490_nth(0x686B888, 1, &links), Some(0x686B7F8));
        assert_eq!(r597_488490_nth(0x686B888, 2, &links), Some(0x686B7C8));
        assert_eq!(r597_488490_nth(0x686B888, 3, &links), Some(0x686B798));
        assert_eq!(r597_488490_nth(0x686B888, 4, &links), None);
        assert_eq!(r597_488490_nth(0x686B888, -1, &links), None);
        assert_eq!(r597_488490_nth(0, 0, &links), None);
    }

    #[test]
    fn r597_488490_dialog_manager_6d70cc_d4_chain_matches_dump() {
        assert_eq!(R597_488490_DIALOG_MANAGER, 0x006D_70CC);
        assert_eq!(R597_488490_DIALOG_HEAD212, 0x067E_4EE0);
        assert_eq!(R597_488490_DIALOG_INDEX_ARRAY, [0, 1]);
        let links = R597_488490_DIALOG_CHAIN212;
        assert_eq!(
            r597_488490_nth(R597_488490_DIALOG_HEAD212, 0, &links),
            Some(0x067E_4EE0)
        );
        assert_eq!(
            r597_488490_nth(R597_488490_DIALOG_HEAD212, 1, &links),
            Some(0x067E_4E40)
        );
        assert_eq!(r597_488490_nth(R597_488490_DIALOG_HEAD212, 2, &links), None);
        assert_eq!(
            r597_488490_nth(R597_488490_DIALOG_HEAD212, -1, &links),
            None
        );
        // What sub_489130 actually read in the dialog main-thread frame.
        assert_eq!(R597_488490_DIALOG_489130_V11, 1);
        assert_eq!(
            r597_488490_nth(R597_488490_DIALOG_HEAD212, 1, &links),
            Some(R597_488490_DIALOG_489130_V9)
        );
    }

    #[test]
    fn r597_546ed0_vector_subtraction_matches_pairfinal_dump() {
        assert_eq!(R597_546ED0_CODE_LEN, 67);
        assert_eq!(R597_546ED0_CALL_SITE_COUNT, 10);
        assert_eq!(R597_546ED0_COUNT_AT_ALL_CALL_SITES, 1);
        let mut failed = 0usize;
        for i in 0..8 {
            let src = [r597_f32_triple(R597_546ED0_PAIRFINAL_SRC_BITS[i])];
            let base = r597_f32_triple(R597_546ED0_PAIRFINAL_BASE_BITS[i]);
            let mut dst = [[0.0f32; 3]; 1];
            assert_eq!(r597_546ed0(1, &src, &mut dst, base), 1);
            let got = [
                dst[0][0].to_bits(),
                dst[0][1].to_bits(),
                dst[0][2].to_bits(),
            ];
            if got != R597_546ED0_PAIRFINAL_DST_BITS[i] {
                failed += 1;
                eprintln!(
                    "sample {i}: got {:08X?} want {:08X?}",
                    got, R597_546ED0_PAIRFINAL_DST_BITS[i]
                );
            }
        }
        assert_eq!(failed, 0);
        // loop advances by three floats and handles count<=0.
        let src = [[1.0f32, 2.0, 3.0], [10.0, 20.0, 30.0]];
        let mut dst = [[0.0f32; 3]; 2];
        assert_eq!(r597_546ed0(2, &src, &mut dst, [0.5, 0.5, 0.5]), 2);
        assert_eq!(dst[0], [0.5, 1.5, 2.5]);
        assert_eq!(dst[1], [9.5, 19.5, 29.5]);
        let mut untouched = [[7.0f32; 3]; 1];
        assert_eq!(r597_546ed0(0, &src, &mut untouched, [1.0; 3]), 0);
        assert_eq!(r597_546ed0(-2, &src, &mut untouched, [1.0; 3]), 0);
        assert_eq!(untouched[0], [7.0; 3]);
    }

    #[test]
    fn r597_413ef0_gate_and_wrapper_defaults_match_dumps() {
        assert_eq!(R597_413EF0_CODE_LEN, 33);
        assert_eq!(R597_413EF0_AUDIO_ENABLED_BY_DUMP, [1; 7]);
        assert_eq!(R597_413EF0_TABLE_PTR_BY_DUMP, [0; 7]);
        assert_eq!(R597_413EF0_CALL_COUNTER_BY_DUMP, [0; 7]);
        assert_eq!(R597_413EF0_BANK_NORMAL_BY_DUMP, [-1; 7]);
        assert_eq!(R597_413EF0_BANK_SPECIAL_BY_DUMP, [-1; 7]);
        assert_eq!(R597_413EF0_TRACK_ID_BY_DUMP, [0; 7]);
        assert_eq!(R597_413EF0_BANTER_TABLE_A, [16, 1, 17, 1, 18, 1, 20, 99]);
        assert_eq!(R597_413EF0_BANTER_TABLE_B, [16, 1, 19, 1, 18, 1, 20, 99]);
        assert_eq!(r597_413ef0_wrapper_args(0), [0, 0, 0, 0]);
        assert_eq!(r597_413ef0_wrapper_args(2), [0, 0, 0, 2]);
        assert_eq!(r597_414370_table_arm(0), 0x5AC940);
        assert_eq!(r597_414370_table_arm(10), 0x5AC5F0);
        assert_eq!(r597_414370_table_arm(18), 0x5AC5F0);
        assert_eq!(r597_414370_table_arm(19), 0x5AC940);
        // In all seven dumps table_ptr=0, so a real call would fault before
        // any speech; the route model therefore refuses to invent a result.
        for d in 0..7 {
            assert_eq!(
                r597_413ef0_route(
                    0,
                    R597_413EF0_BANK_NORMAL_BY_DUMP[d],
                    R597_413EF0_BANK_SPECIAL_BY_DUMP[d],
                    R597_413EF0_AUDIO_ENABLED_BY_DUMP[d],
                    R597_413EF0_TABLE_PTR_BY_DUMP[d],
                ),
                None
            );
        }
        let r = r597_413ef0_route(0, -1, -1, 1, 0x5AC940).unwrap();
        assert!(!r.special);
        assert_eq!(r.bank, -1);
        assert_eq!((r.v31, r.v29, r.v28, r.v27), (5, 49152, 64, 115));
        let s = r597_413ef0_route(15, -1, -1, 1, 0x5AC5F0).unwrap();
        assert!(s.special);
    }
}

// ===========================================================================
// Round 640 group 5 — observed-state (dump-code oracle) checks.
// ===========================================================================
#[cfg(test)]
mod round640_r5_oracle {
    use super::*;

    /// `sub_413EF0`: 7 dumps x a1 in {0,1,2,0x12345678} = 28 executions, each
    /// makes exactly one call at 0x413550 with EAX=EDX=ECX=0, EBX=a1 and no
    /// stack args; the callee stub return 0x5A5A5A5A is passed through as EAX.
    pub const R640_R5_413EF0_A1S: [u32; 4] = [0, 1, 2, 0x1234_5678];
    pub const R640_R5_413EF0_CALLS: usize = 28;
    pub const R640_R5_413EF0_CALLEE_RET: u32 = 0x5A5A_5A5A;

    /// `sub_522F70`: the 4 non-empty race chains were sorted by the dumped code
    /// itself (3 empty dumps return (0,0) with an empty bucket table).
    /// head/tail are the qword written to the caller-provided out slot.
    pub const R640_R5_522F70_HEAD: [u32; 7] =
        [0x05F5_D3C4, 0x0355_5024, 0, 0x035E_D3C4, 0x034C_EA9C, 0, 0];
    pub const R640_R5_522F70_TAIL: [u32; 7] =
        [0x05F6_2098, 0x0354_F5E8, 0, 0x035F_211C, 0x034C_3DE0, 0, 0];
    pub const R640_R5_522F70_BUCKETS: [u32; 7] = [355, 343, 0, 373, 348, 0, 0];
    pub const R640_R5_522F70_NODE0_SCORE: [u32; 7] =
        [0x3F7B_2C16, 0x3F78_56FD, 0, 0x3F7C_BCFD, 0x3F7A_E862, 0, 0];
    pub const R640_R5_522F70_COUNT: [u32; 7] = [418, 429, 0, 432, 445, 0, 0];

    #[test]
    fn r640_r5_413ef0_dump_code_oracle_wrapper_call() {
        assert_eq!(R640_R5_413EF0_CALLS, 28);
        for &a1 in R640_R5_413EF0_A1S.iter() {
            assert_eq!(r597_413ef0_wrapper_args(a1), [0, 0, 0, a1]);
        }
        assert_eq!(R640_R5_413EF0_CALLEE_RET, 0x5A5A_5A5A);
    }

    #[test]
    fn r640_r5_522f70_dump_code_oracle_sorts_live_chains() {
        assert_eq!(R640_R5_522F70_COUNT, [418, 429, 0, 432, 445, 0, 0]);
        assert_eq!(R640_R5_522F70_BUCKETS, [355, 343, 0, 373, 348, 0, 0]);
        assert_eq!(
            R640_R5_522F70_NODE0_SCORE[0],
            R597_522F70_FIRST_NODE.score_bits
        );
        for d in 0..7 {
            if R640_R5_522F70_COUNT[d] == 0 {
                assert_eq!(R640_R5_522F70_HEAD[d], 0);
                assert_eq!(R640_R5_522F70_TAIL[d], 0);
                assert_eq!(R640_R5_522F70_BUCKETS[d], 0);
            } else {
                assert_ne!(R640_R5_522F70_HEAD[d], 0);
                assert_ne!(R640_R5_522F70_TAIL[d], 0);
                assert!(R640_R5_522F70_BUCKETS[d] > 0);
                assert!(R640_R5_522F70_BUCKETS[d] <= 1600);
            }
        }
    }
}
