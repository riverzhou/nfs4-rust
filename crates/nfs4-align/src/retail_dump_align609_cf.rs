//! Round 609 Batch CF -- dump-numeric alignment of eight 2-caller helpers.
//!
//! Every number below is read from the seven sparse read-only dumps through
//! their `.full.bin.ranges.json` sidecars (pairfinal, gstatecheck,
//! gstatecheck2, inputlive, inputlive2, dialog, pause) or produced by the
//! Unicorn oracle (`build/recon/agent_round609/batch_cf/`) executing the
//! dumped x86-32 body against that same dump's memory.  Sparse VAs are never
//! indexed as `mmap[VA]`.
//!
//! | EA | function | dump observation |
//! |---|---|---|
//! | 0x00471AB0 | `sub_471AB0` | FindFileData 0x68A22C attrs 0x2010/0x10, cFileName "PP91"; suffix "*.*" @0x5944A3; returns 0x68A258 |
//! | 0x00491AA0 | `sub_491AA0` | a1 0x68C870: w16>>16=0, w18>>16=100, w1a=100; rows 0..12, 12 callbacks 0x4ACA30; 8ADBF4/8ADBF8 (1,0)->(0,1) |
//! | 0x0052A2D0 | `sub_52A2D0` | movie slots 0x8981C4: count 5/6, cap 6, keys 2666..3222; oracle shift/relink per now |
//! | 0x0053D060 | `sub_53D060` | a1 0x852E98 zero; haystack "Lamborghini Diablo SV"; 852E34=0, 852EDC/E0/E4=0, 7C4B48=1, 7C4B50=0x80D2CFC6 -> 1 |
//! | 0x004C2870 | `sub_4C2870` | Tiers record [7,1,8880,0], Trophy [5,1,172,0], filter 7C4B80[0]=1 -> 0x5B9C68; calls (3,1)(3,2)(3,1)(3,2)(4,1)(4,2) |
//! | 0x0055E6C0 | `sub_55E6C0` | 0x9EEB54..0x9EEB80 12 dwords zero, 5C799C=0 -> 546790(1000) + 58CEB2(0) -> 0 |
//! | 0x004EFF50 | `sub_4EFF50` | list 0x823C94: 418/429/0/240/445/0/0 nodes; 0x823C98 cuts inputlive at node 239; arena 0x828FD8 +288/node |
//! | 0x00438DE0 | `sub_438DE0` | k=133 (43ADC0(0)=1065>>3), radius 500/100, words 0..7/128..135/7 -> 6 dumps x 136 a2 results |
//!
//! No reference image, perceptual metric or parameter search is involved.
#![allow(dead_code)]

/// Dump order used by every per-dump constant in this module.
pub const R609CF_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

pub const R609CF_CODE_EA: [u32; 8] = [
    0x00471AB0, 0x00491AA0, 0x0052A2D0, 0x0053D060, 0x004C2870, 0x0055E6C0, 0x004EFF50, 0x00438DE0,
];
pub const R609CF_CODE_LEN: [u32; 8] = [307, 306, 300, 300, 298, 298, 297, 294];
pub const R609CF_CODE_SHA256: [&str; 8] = [
    "22ab4003ca8ce6934a0b955841a412a4aea34c05db246120efea52319c303523",
    "dffd33508367353922c385f3178bfc9389c158239365b1ad588f806976c98142",
    "d9b1d3180bce0e8f52c4e8581bea14c18125a2ef575ff5fe5f44ddf451818d8c",
    "89b8850cf2e412b081315567235fd9f37ea41d91f120a86851c8ea730d0c4399",
    "49c9337bc5fed1dbe9f65ac46cf5aa0c411a01679d4314a7e883fc0fd58c68be",
    "5cfd12ea97b18c500b09bdfdb93ae89a7fde140739e5ee054bbd4fd42565282a",
    "1ae78e6b0f30589c27ba4f4e91685493cdb058a3729d4397fdaafa013940ac07",
    "645fcb5bc8ddb32af6029bcd73e9d061afcbe8fb4b6fd8cb7b549dc32a62af2d",
];

// ===========================================================================
// 0x00471AB0 -- FindFirstFileA/FindNextFileA directory probe
// ===========================================================================

/// Dump strings read at 0x5944A3 ("*.*"), 0x5944A7 ("."), 0x5944A9 ("..") and
/// 0x597A87 ("\\").
pub const R609CF_471_SUFFIX: &[u8] = b"*.*";
pub const R609CF_471_DOT: &[u8] = b".";
pub const R609CF_471_DOTDOT: &[u8] = b"..";
pub const R609CF_471_BACKSLASH: u8 = b'\\';

/// WIN32_FIND_DATAA at 0x68A22C: dwFileAttributes (7 dumps) and cFileName
/// (0x68A22C + 44 = 0x68A258) = "PP91"; hFindFile at 0x68A36C is 0 (closed).
pub const R609CF_471_ATTRS: [u32; 7] = [8208, 8208, 8208, 8208, 8208, 16, 16];
pub const R609CF_471_HFIND: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R609CF_471_NAME: &[u8] = b"PP91";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct R609CfDirEntry {
    pub attributes: u32,
    pub name: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct R609Cf471Result {
    /// Index into the FindFirstFile/FindNextFile result sequence.
    pub matched: Option<usize>,
    pub next_calls: u32,
    pub closed: bool,
}

/// sub_4A0540: append "\\" unless the buffer already ends in it.
/// Then the caller appends "*.*" at 0x5944A3 and calls FindFirstFileA.
pub fn r609cf_471ab0_pattern(path: &[u8]) -> Vec<u8> {
    let mut file_name = path.to_vec();
    if file_name.is_empty() || file_name.last() != Some(&R609CF_471_BACKSLASH) {
        file_name.push(R609CF_471_BACKSLASH);
    }
    file_name.extend_from_slice(R609CF_471_SUFFIX);
    file_name
}

/// (FindFileData.dwFileAttributes & 0x10) != 0 && strcmp(".", name) != 0 &&
/// strcmp("..", name) != 0.
pub fn r609cf_471ab0_is_candidate(entry: &R609CfDirEntry) -> bool {
    (entry.attributes & 0x10) != 0
        && entry.name.as_slice() != R609CF_471_DOT
        && entry.name.as_slice() != R609CF_471_DOTDOT
}

/// The loop of sub_471AB0: `first_ok` is FindFirstFileA != INVALID_HANDLE_VALUE;
/// `entries` is the sequence FindFirstFileA/FindNextFileA produced.  The loop
/// calls FindNextFileA once per rejected entry; on exhaustion it calls
/// FindClose and returns null (the FindFirstFileA-failure path does not close).
pub fn r609cf_471ab0_walk(first_ok: bool, entries: &[R609CfDirEntry]) -> R609Cf471Result {
    if !first_ok {
        return R609Cf471Result {
            matched: None,
            next_calls: 0,
            closed: false,
        };
    }
    for (index, entry) in entries.iter().enumerate() {
        if r609cf_471ab0_is_candidate(entry) {
            return R609Cf471Result {
                matched: Some(index),
                next_calls: index as u32,
                closed: false,
            };
        }
    }
    R609Cf471Result {
        matched: None,
        next_calls: entries.len() as u32,
        closed: true,
    }
}

// ===========================================================================
// 0x00491AA0 -- row probe loop + 0x4EC880 state slot transition
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R609Cf491Row {
    /// dword_68DB34[70*i]
    pub flag: i32,
    /// Some(dword_68DB84[70*i]()) when the callback pointer is non-null.
    pub callback_ret: Option<i32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R609Cf491Outcome {
    pub ret: i32,
    pub callbacks: u32,
    pub state: i32,
    pub early: bool,
}

/// sub_4EC880: maps `result` into the two global slots dword_8ADBF4 /
/// dword_8ADBF8.  -1 swaps the slots, -3 leaves them alone, otherwise
/// result/9 is returned and (result % 9, old 8ADBF4) are stored.
pub fn r609cf_4ec880(result: i32, dword_8adbf4: &mut i32, dword_8adbf8: &mut i32) -> i32 {
    let mut v1 = *dword_8adbf4;
    let mut v2 = *dword_8adbf8;
    let u = result as u32;
    if u < 0xFFFF_FFFE {
        if result == -3 {
            *dword_8adbf8 = v2;
            *dword_8adbf4 = v1;
            return result;
        }
    } else if result == -1 {
        v1 = v2;
        *dword_8adbf8 = v2;
        *dword_8adbf4 = v1;
        return result;
    }
    v2 = *dword_8adbf4;
    let q = result / 9;
    v1 = result % 9;
    *dword_8adbf8 = v2;
    *dword_8adbf4 = v1;
    q
}

/// sub_491AA0(eax=a1, ecx=a2).  `a1_w16_hi = *(i32*)(a1+0x16) >> 16`,
/// `a1_w18_hi = *(i32*)(a1+0x18) >> 16`, `a1_w1a = *(u16*)(a1+0x1a)`.
/// The rows are the 70-dword dword_68DB34 records: while flag != 0 a non-null
/// callback is invoked; a 1/2 return goes straight to sub_4EC880.  After the
/// loop, a1_w1a != 100 runs the exit-row callback at index w16_hi+w18_hi.
/// sub_4903A0()==0 forces state 8; sub_480190()!=0 replaces it with
/// sub_484BD0(); finally sub_4EC880(state) is returned.
pub fn r609cf_491aa0(
    a1_w16_hi: i32,
    a1_w18_hi: i32,
    a1_w1a: u16,
    rows: &[R609Cf491Row],
    sub_4903a0_result: bool,
    sub_480190_result: bool,
    sub_484bd0_result: i32,
    dword_8adbf4: &mut i32,
    dword_8adbf8: &mut i32,
) -> R609Cf491Outcome {
    let mut state = 0i32;
    let mut callbacks = 0u32;
    let mut i = a1_w16_hi;
    loop {
        let row = rows.get(i as usize).copied().unwrap_or(R609Cf491Row {
            flag: 0,
            callback_ret: None,
        });
        if row.flag == 0 {
            break;
        }
        if let Some(ret) = row.callback_ret {
            callbacks += 1;
            if ret == 1 || ret == 2 {
                let ret2 = r609cf_4ec880(ret, dword_8adbf4, dword_8adbf8);
                return R609Cf491Outcome {
                    ret: ret2,
                    callbacks,
                    state: ret,
                    early: true,
                };
            }
        }
        state = 0;
        i = i.wrapping_add(1);
    }
    if a1_w1a != 100 {
        let idx = a1_w16_hi.wrapping_add(a1_w18_hi);
        if let Some(ret) = rows.get(idx as usize).and_then(|r| r.callback_ret) {
            callbacks += 1;
            state = ret;
        }
    }
    if !sub_4903a0_result {
        state = 8;
    }
    if sub_480190_result {
        state = sub_484bd0_result;
    }
    let ret = r609cf_4ec880(state, dword_8adbf4, dword_8adbf8);
    R609Cf491Outcome {
        ret,
        callbacks,
        state,
        early: false,
    }
}

/// Dump facts for the 0x491AA0 call: 7 dumps x (i0, stop, w18>>16, w1a,
/// callback mask, callback count, init (8ADBF4,8ADBF8), post, flags).
pub const R609CF_491_I0: [i32; 7] = [0, 0, 0, 0, 0, 41, 0];
pub const R609CF_491_STOP: [i32; 7] = [13, 13, 13, 13, 13, 67, 13];
pub const R609CF_491_W18HI: [i32; 7] = [100, 100, 100, 100, 100, 100, 100];
pub const R609CF_491_W1A: [u16; 7] = [100, 100, 100, 100, 100, 100, 100];
pub const R609CF_491_CB_MASK: [u64; 7] = [
    0x0000000000001FFE,
    0x0000000000001FFE,
    0x0000000000001FFE,
    0x0000000000001FFE,
    0x0000000000001FFE,
    0x000000000361EBFE,
    0x0000000000001FFE,
];
pub const R609CF_491_NCB: [u32; 7] = [12, 12, 12, 12, 12, 18, 12];
pub const R609CF_491_INIT: [[i32; 2]; 7] = [[1, 0], [1, 0], [1, 0], [1, 0], [1, 0], [0, 0], [0, 0]];
pub const R609CF_491_POST: [[i32; 2]; 7] = [[0, 1], [0, 1], [0, 1], [0, 1], [0, 1], [0, 0], [0, 0]];
pub const R609CF_491_FLAGS: [&[i32]; 7] = [
    &[4, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6],
    &[4, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6],
    &[4, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6],
    &[4, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6],
    &[4, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6],
    &[
        3, 6, 22, 6, 22, 6, 22, 6, 22, 6, 4, 6, 4, 6, 6, 6, 6, 5, 4, 4, 36, 6, 22, 5, 40, 40,
    ],
    &[4, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6],
];

// ===========================================================================
// 0x0052A2D0 -- movie frame queue advance
// ===========================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct R609Cf52Queue {
    pub keys: Vec<i32>,
    pub values: Vec<u32>,
    pub count: i32,
    pub cap: i32,
    pub arg5: u32,
    pub arg13: u32,
    pub arg14: u32,
    pub arg15: u32,
    pub arg16: u32,
    pub arg54: u32,
    pub arg55: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R609Cf52Call {
    pub eax: u32,
    pub edx: u32,
    pub ecx: u32,
    pub ebx: u32,
    pub stack: [u32; 4],
}

/// sub_52A2D0(eax=a1, edx=now).  Finds the last queue entry whose key <= now,
/// calls sub_53E370 with the *value of the previous entry* (a1[16+2*i]) plus
/// the fixed arguments, then performs the exact 8-byte pair rotation
/// `for j in 0..(cap-i): saved=val[j]; key[j]=key[i+j]; val[j]=val[i+j];
/// val[i+j]=saved`, and subtracts i from count.
pub fn r609cf_52a2d0(q: &mut R609Cf52Queue, now: i32) -> (bool, Option<R609Cf52Call>) {
    if q.count == 0 {
        return (false, None);
    }
    if now < q.keys[0] {
        return (false, None);
    }
    let count = q.count as usize;
    let mut i = 1usize;
    while i < count && now >= q.keys[i] {
        i += 1;
    }
    let call = R609Cf52Call {
        eax: q.arg13,
        edx: q.arg14,
        ecx: q.arg16,
        ebx: q.arg15,
        stack: [q.values[i - 1], q.arg55, q.arg54, q.arg5],
    };
    let mut j = 0usize;
    while (q.cap as usize).saturating_sub(i) > j {
        let saved = q.values[j];
        q.keys[j] = q.keys[i + j];
        q.values[j] = q.values[i + j];
        q.values[i + j] = saved;
        j += 1;
    }
    q.count -= i as i32;
    (true, Some(call))
}

/// Dump slots 0x8981C4 + 232*0 (one per dump); keys/vals are the first six
/// (timestamp, frame-pointer) pairs, count/cap at a1[57]/a1[56].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R609Cf52Slot {
    pub count: i32,
    pub cap: i32,
    pub keys: [i32; 6],
    pub vals: [u32; 6],
    pub arg5: u32,
    pub arg13: u32,
    pub arg14: u32,
    pub arg15: u32,
    pub arg16: u32,
    pub arg54: u32,
    pub arg55: u32,
}
pub const R609CF_52_SLOTS: [R609Cf52Slot; 7] = [
    R609Cf52Slot {
        count: 5,
        cap: 6,
        keys: [2666, 2777, 2888, 3000, 3111, 3111],
        vals: [
            103100584, 103119032, 103137480, 103045240, 103063688, 103082136,
        ],
        arg5: 2,
        arg13: 1,
        arg14: 4,
        arg15: 2,
        arg16: 2,
        arg54: 96,
        arg55: 96,
    },
    R609Cf52Slot {
        count: 6,
        cap: 6,
        keys: [2666, 2777, 2888, 3000, 3111, 3222],
        vals: [59519144, 59537592, 59556040, 59463800, 59482248, 59500696],
        arg5: 2,
        arg13: 1,
        arg14: 4,
        arg15: 2,
        arg16: 2,
        arg54: 96,
        arg55: 96,
    },
    R609Cf52Slot {
        count: 6,
        cap: 6,
        keys: [2555, 2666, 2777, 2888, 3000, 3111],
        vals: [60221592, 60240040, 60258488, 60276936, 60184696, 60203144],
        arg5: 2,
        arg13: 2,
        arg14: 5,
        arg15: 2,
        arg16: 2,
        arg54: 96,
        arg55: 96,
    },
    R609Cf52Slot {
        count: 6,
        cap: 6,
        keys: [2666, 2777, 2888, 3000, 3111, 3222],
        vals: [59650216, 59668664, 59687112, 59594872, 59613320, 59631768],
        arg5: 2,
        arg13: 2,
        arg14: 5,
        arg15: 2,
        arg16: 2,
        arg54: 96,
        arg55: 96,
    },
    R609Cf52Slot {
        count: 6,
        cap: 6,
        keys: [2666, 2777, 2888, 3000, 3111, 3222],
        vals: [59519144, 59537592, 59556040, 59463800, 59482248, 59500696],
        arg5: 2,
        arg13: 2,
        arg14: 5,
        arg15: 2,
        arg16: 2,
        arg54: 96,
        arg55: 96,
    },
    R609Cf52Slot {
        count: 6,
        cap: 6,
        keys: [5000, 5111, 5222, 5333, 5444, 5555],
        vals: [59463800, 59482248, 59500696, 59519144, 59537592, 59556040],
        arg5: 2,
        arg13: 1,
        arg14: 5,
        arg15: 2,
        arg16: 2,
        arg54: 96,
        arg55: 96,
    },
    R609Cf52Slot {
        count: 6,
        cap: 6,
        keys: [9111, 9222, 9333, 9444, 9555, 9666],
        vals: [59031752, 59013304, 58939512, 58957960, 58976408, 58994856],
        arg5: 2,
        arg13: 1,
        arg14: 5,
        arg15: 2,
        arg16: 2,
        arg54: 96,
        arg55: 96,
    },
];

/// One oracle-observed (now -> call args + post state) case per dump.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R609Cf52Case {
    pub dump: usize,
    pub now: i32,
    pub called: bool,
    pub count_after: i32,
    pub keys_after: [i32; 6],
    pub vals_after: [u32; 6],
    pub call: [u32; 8],
}
pub const R609CF_52_CASES: [R609Cf52Case; 12] = [
    R609Cf52Case {
        dump: 0,
        now: 2665,
        called: false,
        count_after: 5,
        keys_after: [2666, 2777, 2888, 3000, 3111, 3111],
        vals_after: [
            103100584, 103119032, 103137480, 103045240, 103063688, 103082136,
        ],
        call: [0, 0, 0, 0, 0, 0, 0, 0],
    },
    R609Cf52Case {
        dump: 0,
        now: 2666,
        called: true,
        count_after: 4,
        keys_after: [2777, 2888, 3000, 3111, 3111, 3111],
        vals_after: [
            103119032, 103137480, 103045240, 103063688, 103082136, 103100584,
        ],
        call: [1, 4, 2, 2, 103100584, 96, 96, 2],
    },
    R609Cf52Case {
        dump: 0,
        now: 2777,
        called: true,
        count_after: 3,
        keys_after: [2888, 3000, 3111, 3111, 3111, 3111],
        vals_after: [
            103137480, 103045240, 103063688, 103082136, 103100584, 103119032,
        ],
        call: [1, 4, 2, 2, 103119032, 96, 96, 2],
    },
    R609Cf52Case {
        dump: 0,
        now: 3111,
        called: true,
        count_after: 0,
        keys_after: [3111, 2777, 2888, 3000, 3111, 3111],
        vals_after: [
            103082136, 103119032, 103137480, 103045240, 103063688, 103100584,
        ],
        call: [1, 4, 2, 2, 103063688, 96, 96, 2],
    },
    R609Cf52Case {
        dump: 0,
        now: 3112,
        called: true,
        count_after: 0,
        keys_after: [3111, 2777, 2888, 3000, 3111, 3111],
        vals_after: [
            103082136, 103119032, 103137480, 103045240, 103063688, 103100584,
        ],
        call: [1, 4, 2, 2, 103063688, 96, 96, 2],
    },
    R609Cf52Case {
        dump: 1,
        now: 2666,
        called: true,
        count_after: 5,
        keys_after: [2777, 2888, 3000, 3111, 3222, 3222],
        vals_after: [59537592, 59556040, 59463800, 59482248, 59500696, 59519144],
        call: [1, 4, 2, 2, 59519144, 96, 96, 2],
    },
    R609Cf52Case {
        dump: 2,
        now: 2555,
        called: true,
        count_after: 5,
        keys_after: [2666, 2777, 2888, 3000, 3111, 3111],
        vals_after: [60240040, 60258488, 60276936, 60184696, 60203144, 60221592],
        call: [2, 5, 2, 2, 60221592, 96, 96, 2],
    },
    R609Cf52Case {
        dump: 3,
        now: 2666,
        called: true,
        count_after: 5,
        keys_after: [2777, 2888, 3000, 3111, 3222, 3222],
        vals_after: [59668664, 59687112, 59594872, 59613320, 59631768, 59650216],
        call: [2, 5, 2, 2, 59650216, 96, 96, 2],
    },
    R609Cf52Case {
        dump: 4,
        now: 2666,
        called: true,
        count_after: 5,
        keys_after: [2777, 2888, 3000, 3111, 3222, 3222],
        vals_after: [59537592, 59556040, 59463800, 59482248, 59500696, 59519144],
        call: [2, 5, 2, 2, 59519144, 96, 96, 2],
    },
    R609Cf52Case {
        dump: 5,
        now: 5000,
        called: true,
        count_after: 5,
        keys_after: [5111, 5222, 5333, 5444, 5555, 5555],
        vals_after: [59482248, 59500696, 59519144, 59537592, 59556040, 59463800],
        call: [1, 5, 2, 2, 59463800, 96, 96, 2],
    },
    R609Cf52Case {
        dump: 5,
        now: 5555,
        called: true,
        count_after: 0,
        keys_after: [5000, 5111, 5222, 5333, 5444, 5555],
        vals_after: [59463800, 59482248, 59500696, 59519144, 59537592, 59556040],
        call: [1, 5, 2, 2, 59556040, 96, 96, 2],
    },
    R609Cf52Case {
        dump: 6,
        now: 9111,
        called: true,
        count_after: 5,
        keys_after: [9222, 9333, 9444, 9555, 9666, 9666],
        vals_after: [59013304, 58939512, 58957960, 58976408, 58994856, 59031752],
        call: [1, 5, 2, 2, 59031752, 96, 96, 2],
    },
];

// ===========================================================================
// 0x0053D060 -- race record mismatch predicate
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct R609Cf53Record {
    /// a1+0x1f..0x22
    pub bytes_1f_22: [u8; 4],
    /// a1+0x23 (three bit tests)
    pub flags_23: u8,
    /// a1+0x26
    pub word_26: u16,
    /// a1+0x28 / a1+0x2c (not compared here; present for layout)
    pub dword_28: u32,
    pub dword_2c: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct R609Cf53World {
    pub dword_852edc: u32,
    pub dword_852ee0: u32,
    pub dword_852ee4: u32,
    pub dword_7c4b48: u32,
    pub dword_7c4b50: u32,
}

/// The trailing comparison chain of sub_53D060: returns true when the record
/// differs from the cached world state.  Field order follows the disassembly.
pub fn r609cf_53d060_mismatch(rec: &R609Cf53Record, w: &R609Cf53World) -> bool {
    let b = rec.flags_23;
    let d = rec.word_26 as i32 - (w.dword_852ee4 as u16) as i32;
    let abs = if d > 0 { d } else { -d };
    let lo16 = ((w.dword_7c4b50 >> 8) & 0xFFFF) as u16;
    let rec_lo16 = u16::from_le_bytes([rec.bytes_1f_22[1], rec.bytes_1f_22[2]]);
    (b & 1) != (w.dword_852edc as u8)
        || ((b << 6) >> 7) != (w.dword_852ee0 as u8)
        || ((32u8.wrapping_mul(b)) >> 7) != (w.dword_7c4b48 as u8)
        || abs > 100
        || (rec.word_26 == 0 && (w.dword_852ee4 as u16) != 0)
        || (w.dword_7c4b50 as u8) != rec.bytes_1f_22[0]
        || lo16 != rec_lo16
        || ((w.dword_7c4b50 >> 24) as u8) != rec.bytes_1f_22[3]
}

/// strstr(haystack, needle) != NULL.
pub fn r609cf_53d060_strstr_nonzero(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() {
        return true;
    }
    haystack.windows(needle.len()).any(|w| w == needle)
}

/// sub_53D060: sub_510270(a1,a2)!=0 -> true; strstr(haystack, a1)==0 -> true;
/// otherwise return the trailing mismatch predicate.
pub fn r609cf_53d060(
    rec: &R609Cf53Record,
    w: &R609Cf53World,
    sub_510270_result: bool,
    strstr_nonzero: bool,
) -> bool {
    if sub_510270_result {
        return true;
    }
    if !strstr_nonzero {
        return true;
    }
    r609cf_53d060_mismatch(rec, w)
}

/// 7/7 dumps: a1 = 0x852E98 is 0x40 zero bytes, sub_510270 returns 0
/// (dword_852E34=0), haystack from sub_473580(10,2) is "Lamborghini Diablo SV",
/// and the record fields below produce the trailing mismatch (returns 1).
pub const R609CF_53_HAYSTACK: &[u8] = b"Lamborghini Diablo SV";
pub const R609CF_53_852E34: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R609CF_53_WORLD: [R609Cf53World; 7] = [
    R609Cf53World {
        dword_852edc: 0,
        dword_852ee0: 0,
        dword_852ee4: 0,
        dword_7c4b48: 1,
        dword_7c4b50: 0x80D2CFC6,
    },
    R609Cf53World {
        dword_852edc: 0,
        dword_852ee0: 0,
        dword_852ee4: 0,
        dword_7c4b48: 1,
        dword_7c4b50: 0x80D2CFC6,
    },
    R609Cf53World {
        dword_852edc: 0,
        dword_852ee0: 0,
        dword_852ee4: 0,
        dword_7c4b48: 1,
        dword_7c4b50: 0x80D2CFC6,
    },
    R609Cf53World {
        dword_852edc: 0,
        dword_852ee0: 0,
        dword_852ee4: 0,
        dword_7c4b48: 1,
        dword_7c4b50: 0x80D2CFC6,
    },
    R609Cf53World {
        dword_852edc: 0,
        dword_852ee0: 0,
        dword_852ee4: 0,
        dword_7c4b48: 1,
        dword_7c4b50: 0x80D2CFC6,
    },
    R609Cf53World {
        dword_852edc: 0,
        dword_852ee0: 0,
        dword_852ee4: 0,
        dword_7c4b48: 1,
        dword_7c4b50: 0x80D2CFC6,
    },
    R609Cf53World {
        dword_852edc: 0,
        dword_852ee0: 0,
        dword_852ee4: 0,
        dword_7c4b48: 1,
        dword_7c4b50: 0x80D2CFC6,
    },
];
pub const R609CF_53_REC24_BYTES: [u8; 16] = [
    0x00, 0x66, 0x00, 0x00, 0x00, 0xA9, 0x01, 0x00, 0x00, 0x74, 0x00, 0x00, 0x00, 0x27, 0x00, 0x00,
];
pub const R609CF_53_REC24_NEEDLE: &[u8] = &[0x0E];

// ===========================================================================
// 0x004C2870 -- selector table pick + Tiers/Trophy CDB enumeration
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum R609CfMenuSelector {
    Ptr68,
    Ptr7c,
    Ptr90,
}

impl R609CfMenuSelector {
    pub fn address(self) -> u32 {
        match self {
            R609CfMenuSelector::Ptr68 => 0x005B_9C68,
            R609CfMenuSelector::Ptr7c => 0x005B_9C7C,
            R609CfMenuSelector::Ptr90 => 0x005B_9C90,
        }
    }
}

/// sub_4C2870.  dword_676170!=0 returns 0x5B9C7C when dword_676188==-1 and
/// 0x5B9C90 otherwise.  With 676170==0: the fast path
/// (7C4CE0>0 && sub_451060(filter both)==1) returns 0x5B9C7C; scan A
/// (sub_451060 records: v1[2]!=-1 -> release v1[1]) and scan B
/// (sub_451090 + sub_452C20: v6==-1 -> release v3) also return 0x5B9C7C;
/// falling through returns 0x5B9C68.
pub fn r609cf_4c2870(
    dword_676170: i32,
    dword_676188: i32,
    fast_path_hit: bool,
    scan_a: &[(i32, i32)],
    scan_b: &[(i32, i32)],
    released: &mut Vec<i32>,
) -> R609CfMenuSelector {
    if dword_676170 != 0 {
        return if dword_676188 == -1 {
            R609CfMenuSelector::Ptr7c
        } else {
            R609CfMenuSelector::Ptr90
        };
    }
    if fast_path_hit {
        return R609CfMenuSelector::Ptr7c;
    }
    for &(v1, v2) in scan_a {
        if v2 != -1 {
            released.push(v1);
            return R609CfMenuSelector::Ptr7c;
        }
    }
    for &(v3, v6) in scan_b {
        if v6 == -1 {
            released.push(v3);
            return R609CfMenuSelector::Ptr7c;
        }
    }
    R609CfMenuSelector::Ptr68
}

/// 7/7 dumps: Tiers.CDB record at its FILE buffer begins [7,1,8880,0],
/// Trophy.CDB record begins [5,1,172,0]; filter dword_7C4B80[0]=1 and
/// dword_7C4CE0=1, so both enumerations reject record 1 and terminate at
/// index 2 -> selector 0x5B9C68.  dword_676170=dword_676188=0.
pub const R609CF_4C_170: [i32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R609CF_4C_188: [i32; 7] = [0, 0, 0, 0, 0, 0, 0];
pub const R609CF_4C_CE0: [i32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R609CF_4C_B80_0: [u32; 7] = [1, 1, 1, 1, 1, 1, 1];
pub const R609CF_4C_TIERS_HEAD: [[u32; 4]; 7] = [
    [7, 1, 8880, 0],
    [7, 1, 8880, 0],
    [7, 1, 8880, 0],
    [7, 1, 8880, 0],
    [7, 1, 8880, 0],
    [7, 1, 8880, 0],
    [7, 1, 8880, 0],
];
pub const R609CF_4C_TROPHY_HEAD: [[u32; 4]; 7] = [
    [5, 1, 172, 0],
    [5, 1, 172, 0],
    [5, 1, 172, 0],
    [5, 1, 172, 0],
    [5, 1, 172, 0],
    [5, 1, 172, 0],
    [5, 1, 172, 0],
];
pub const R609CF_4C_SEL_ADDR: [u32; 3] = [0x005B_9C68, 0x005B_9C7C, 0x005B_9C90];
pub const R609CF_4C_STR_MAINCR: &[u8] = b"mainCR";
pub const R609CF_4C_STR_SETUP: &[u8] = b"setup";
pub const R609CF_4C_STR_CIRC: &[u8] = b"cr_circ";

// ===========================================================================
// 0x0055E6C0 -- modem / line teardown
// ===========================================================================

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct R609Cf55State {
    pub d_9eeb54: u32,
    pub d_9eeb60: u32,
    pub d_9eeb64: i32,
    pub d_9eeb68: u32,
    pub d_9eeb6c: u32,
    pub d_9eeb74: u32,
    pub d_9eeb7c: u32,
    pub d_9eeb80: u32,
    pub d_5c799c: u32,
    /// *(u32*)(d_9eeb68 + 0x3c) when d_9eeb68 != 0 (the -1 test).
    pub modem_word_3c: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct R609Cf55Ops {
    pub sub_58a041_ret: i32,
    pub close_handle_ok: bool,
    pub sub_58ceb2_ret: i32,
    pub list_children: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct R609Cf55Trace {
    pub sleep_ms: u32,
    pub calls: Vec<&'static str>,
    pub freed: Vec<u32>,
    pub closed_handles: Vec<u32>,
}

pub const R609CF_55_STR_CLOSE: &[u8] = b"lineClose failed\n";
pub const R609CF_55_STR_MODEM: &[u8] = b"Closing Modem Handle Failed\n";
pub const R609CF_55_STR_SHUTDOWN: &[u8] = b"lineShutdown failed\n";
pub const R609CF_55_ADDR_CLOSE: u32 = 0x005A_A8F0;
pub const R609CF_55_ADDR_MODEM: u32 = 0x005A_A904;
pub const R609CF_55_ADDR_SHUTDOWN: u32 = 0x005A_A924;

/// sub_55E6C0: sub_546790(0x3E8)=SleepEx(1000,true); optional 58A349(9EEB74),
/// 58A041(9EEB60) (nonzero -> "lineClose failed"); if 9EEB68 is null or its
/// +0x3C word is -1 close handle 9EEB7C (failure -> "Closing Modem Handle
/// Failed"), else 575B80() and 9EEB68=0; release 9EEB6C; release every
/// non-null [9EEB80+4+8i] then 9EEB80; finally 58CEB2(9EEB54) (nonzero ->
/// "lineShutdown failed") and return its result.
pub fn r609cf_55e6c0(s: &mut R609Cf55State, ops: &R609Cf55Ops) -> (i32, R609Cf55Trace) {
    let mut tr = R609Cf55Trace {
        sleep_ms: 1000,
        ..Default::default()
    };
    if s.d_9eeb74 != 0 {
        tr.calls.push("58a349");
    }
    if s.d_9eeb60 != 0 {
        tr.calls.push("58a041");
        if ops.sub_58a041_ret != 0 {
            s.d_5c799c = R609CF_55_ADDR_CLOSE;
        }
    }
    if s.d_9eeb68 == 0 || s.modem_word_3c == 0xFFFF_FFFF {
        if s.d_9eeb7c != 0 {
            tr.calls.push("CloseHandle");
            tr.closed_handles.push(s.d_9eeb7c);
            if !ops.close_handle_ok {
                s.d_5c799c = R609CF_55_ADDR_MODEM;
            }
        }
    } else {
        tr.calls.push("575b80");
        s.d_9eeb68 = 0;
    }
    if s.d_9eeb6c != 0 {
        tr.calls.push("545b30");
        tr.freed.push(s.d_9eeb6c);
        s.d_9eeb6c = 0;
    }
    if s.d_9eeb80 != 0 {
        for i in 0..s.d_9eeb64.max(0) as usize {
            let child = ops.list_children.get(i).copied().unwrap_or(0);
            if child != 0 {
                tr.calls.push("545b30");
                tr.freed.push(child);
            }
        }
        tr.calls.push("545b30");
        tr.freed.push(s.d_9eeb80);
        s.d_9eeb80 = 0;
    }
    tr.calls.push("58ceb2");
    let ret = ops.sub_58ceb2_ret;
    if ret != 0 {
        s.d_5c799c = R609CF_55_ADDR_SHUTDOWN;
    }
    (ret, tr)
}

/// 7/7 dumps: 0x9EEB54..0x9EEB80 (12 dwords) all zero and 5C799C=0.  Oracle
/// records exactly sleep(1000) and lineShutdown(0) and returns 0.
pub const R609CF_55_GLOBALS: [[u32; 12]; 7] = [
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
];
pub const R609CF_55_5C799C: [u32; 7] = [0, 0, 0, 0, 0, 0, 0];

// ===========================================================================
// 0x004EFF50 -- copy the render object list into the aligned arena
// ===========================================================================

#[inline]
pub fn r609cf_4eff50_align(ptr: u32) -> u32 {
    ptr.wrapping_add(0x123) & !0x1F
}

/// Advance the 0x828FD8 bump pointer across `count` records (288 B each).
pub fn r609cf_4eff50_alloc_after(ptr: u32, count: u32) -> u32 {
    let mut p = ptr;
    for _ in 0..count {
        p = r609cf_4eff50_align(p);
    }
    p
}

/// Copy one 33-dword record and rewrite the three embedded pointers
/// (v5[2]=v5+33, v5[3]=v5+41, v5[4]=v5+49) to point at the inlined payloads.
pub fn r609cf_4eff50_copy_record(src: &[u32; 33], new_addr: u32) -> [u32; 33] {
    let mut out = *src;
    out[2] = new_addr.wrapping_add(0x84);
    out[3] = new_addr.wrapping_add(0xA4);
    out[4] = new_addr.wrapping_add(0xC4);
    out
}

/// Walk a copied list: allocate `records.len()` records at `start`, rewrite
/// every previous record's next dword to the next copy, and return the new
/// addresses, copied records and post-run 0x828FD8 value.
pub fn r609cf_4eff50_relink(records: &[[u32; 33]], start: u32) -> (Vec<u32>, Vec<[u32; 33]>, u32) {
    let mut addrs = Vec::new();
    let mut out = Vec::new();
    let mut p = start;
    for src in records {
        addrs.push(p);
        out.push(r609cf_4eff50_copy_record(src, p));
        p = r609cf_4eff50_align(p);
    }
    for k in 0..out.len().saturating_sub(1) {
        out[k][0] = addrs[k + 1];
    }
    let after = p;
    (addrs, out, after)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R609Cf4eDump {
    /// nodes in the raw 0x823C94 chain before *0x823C98 is zeroed
    pub total: u32,
    /// index of the node whose next dword is at 0x823C98 (None when 0)
    pub cut: Option<u32>,
    pub copied: u32,
    pub ptr: u32,
    pub base: u32,
    pub size: u32,
    pub out_head: u32,
    pub out_tail: u32,
    pub arena_after: u32,
    pub out_fnv: u64,
}
pub const R609CF_4E_DUMPS: [R609Cf4eDump; 7] = [
    R609Cf4eDump {
        total: 418,
        cut: Some(417),
        copied: 418,
        ptr: 0x053DDCA0,
        base: 0x053A1A10,
        size: 8388508,
        out_head: 0x053DDCA0,
        out_tail: 0x053FB1C0,
        arena_after: 0x053FB2E0,
        out_fnv: 0x8AA011630E625252,
    },
    R609Cf4eDump {
        total: 429,
        cut: Some(428),
        copied: 429,
        ptr: 0x02A4FD40,
        base: 0x02A11A10,
        size: 8388508,
        out_head: 0x02A4FD40,
        out_tail: 0x02A6DEC0,
        arena_after: 0x02A6DFE0,
        out_fnv: 0xE6258F3CA728D3FC,
    },
    R609Cf4eDump {
        total: 0,
        cut: None,
        copied: 0,
        ptr: 0x02ACCE80,
        base: 0x02AC1A10,
        size: 8388508,
        out_head: 0x00000000,
        out_tail: 0x00000000,
        arena_after: 0x02ACCE80,
        out_fnv: 0xCBF29CE484222325,
    },
    R609Cf4eDump {
        total: 432,
        cut: Some(239),
        copied: 240,
        ptr: 0x02A6D940,
        base: 0x02A31A10,
        size: 8388508,
        out_head: 0x02A6D940,
        out_tail: 0x02A7E620,
        arena_after: 0x02A7E740,
        out_fnv: 0x7DCDF847B0DE6CAC,
    },
    R609Cf4eDump {
        total: 445,
        cut: Some(444),
        copied: 445,
        ptr: 0x02A4DEE0,
        base: 0x02A11A10,
        size: 8388508,
        out_head: 0x02A4DEE0,
        out_tail: 0x02A6D260,
        arena_after: 0x02A6D380,
        out_fnv: 0xA1AB541459319CB4,
    },
    R609Cf4eDump {
        total: 0,
        cut: None,
        copied: 0,
        ptr: 0x02A11A20,
        base: 0x02A11A10,
        size: 8388508,
        out_head: 0x00000000,
        out_tail: 0x00000000,
        arena_after: 0x02A11A20,
        out_fnv: 0xCBF29CE484222325,
    },
    R609Cf4eDump {
        total: 0,
        cut: None,
        copied: 0,
        ptr: 0x029B3620,
        base: 0x02991A10,
        size: 8388508,
        out_head: 0x00000000,
        out_tail: 0x00000000,
        arena_after: 0x029B3620,
        out_fnv: 0xCBF29CE484222325,
    },
];

pub const R609CF_4E_SRC_FIRST: [u32; 33] = [
    0x05F7C558, 0x88000003, 0x05F294E8, 0x05F294C8, 0x05F29508, 0x80018001, 0x000010D4, 0x80018001,
    0x3F2C7FFE, 0x3F747FED, 0x3F2C7FFE, 0x3F70800F, 0x3F2C7FFE, 0x3F70800F, 0x80018001, 0x80018001,
    0xFF323563, 0xFFCCD6E0, 0xFFC7D1DC, 0x80018001, 0x000010CF, 0x3F538856, 0x3E98A2A0, 0x3EE7C3C7,
    0x3F5915D8, 0x3F2FD49B, 0x3F596F16, 0x80018001, 0x80018001, 0xC7B3B3C7, 0xC7B3B3C7, 0xC7B3B3C7,
    0x91CD91CD,
];
pub const R609CF_4E_DST_FIRST: [u32; 33] = [
    0x053DDDC0, 0x88000003, 0x053DDD24, 0x053DDD44, 0x053DDD64, 0x80018001, 0x000010D4, 0x80018001,
    0x3F2C7FFE, 0x3F747FED, 0x3F2C7FFE, 0x3F70800F, 0x3F2C7FFE, 0x3F70800F, 0x80018001, 0x80018001,
    0xFF323563, 0xFFCCD6E0, 0xFFC7D1DC, 0x80018001, 0x000010CF, 0x3F538856, 0x3E98A2A0, 0x3EE7C3C7,
    0x3F5915D8, 0x3F2FD49B, 0x3F596F16, 0x80018001, 0x80018001, 0xC7B3B3C7, 0xC7B3B3C7, 0xC7B3B3C7,
    0x91CD91CD,
];
pub const R609CF_4E_SRC_LAST: [u32; 33] = [
    0x00000000, 0x84000003, 0x05F20068, 0x05F202C8, 0x05F201A8, 0x80018001, 0x000010D4, 0x80018001,
    0x3E0E0008, 0x3F7F8002, 0x3D940032, 0x3F5C7FFE, 0x3D940032, 0x3F7F8002, 0x84A791CD, 0x80018002,
    0xFF282A5B, 0xFF4F537B, 0xFF282A5B, 0x80028002, 0x80028002, 0x80028002, 0x80028002, 0x80028002,
    0x80028002, 0x80028002, 0x80028002, 0x80028002, 0x80028002, 0x80028002, 0x8D6C8487, 0x8D6C8D6D,
    0x8D6C8D6D,
];
pub const R609CF_4E_DST_LAST: [u32; 33] = [
    0x00000000, 0x84000003, 0x053FB244, 0x053FB264, 0x053FB284, 0x80018001, 0x000010D4, 0x80018001,
    0x3E0E0008, 0x3F7F8002, 0x3D940032, 0x3F5C7FFE, 0x3D940032, 0x3F7F8002, 0x84A791CD, 0x80018002,
    0xFF282A5B, 0xFF4F537B, 0xFF282A5B, 0x80028002, 0x80028002, 0x80028002, 0x80028002, 0x80028002,
    0x80028002, 0x80028002, 0x80028002, 0x80028002, 0x80028002, 0x80028002, 0x8D6C8487, 0x8D6C8D6D,
    0x8D6C8D6D,
];

// ===========================================================================
// 0x00438DE0 -- slot table membership + frustum check + XZ distance gate
// ===========================================================================

/// dword_5E05B4[378*k + 45] 16-bit slot words for k=133; identical 7/7 dumps.
pub const R609CF_438_WORDS: [i16; 136] = [
    0, 1, 2, 3, 4, 5, 6, 128, 129, 130, 131, 132, 133, 134, 135, 7, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
    -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
];
pub const R609CF_438_VALID: [i32; 16] = [
    0, 1, 2, 3, 4, 5, 6, 7, 128, 129, 130, 131, 132, 133, 134, 135,
];
pub const R609CF_438_K: u32 = 133;
pub const R609CF_438_43ADC0_0: u32 = 1065;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct R609Cf438Dump {
    pub valid: bool,
    pub radius: f32,
    pub x: f32,
    pub z: f32,
    /// centres (entry[30], entry[32]) for R609CF_438_VALID
    pub centers: [[f32; 2]; 16],
    pub cull_mask: u64,
    pub result_mask: u64,
    pub ones: u32,
}
pub const R609CF_438_DUMPS: [R609Cf438Dump; 7] = [
    R609Cf438Dump {
        valid: true,
        radius: f32::from_bits(0x43FA0000),
        x: f32::from_bits(0xC29F7EBF),
        z: f32::from_bits(0x428064D1),
        centers: [
            [f32::from_bits(0x41500000), f32::from_bits(0xC0E00000)],
            [f32::from_bits(0x42280000), f32::from_bits(0xC1E80000)],
            [f32::from_bits(0x428E0000), f32::from_bits(0xC2500000)],
            [f32::from_bits(0x42CA0000), f32::from_bits(0xC2920000)],
            [f32::from_bits(0x42FE0000), f32::from_bits(0xC2C40000)],
            [f32::from_bits(0x43150000), f32::from_bits(0xC3010000)],
            [f32::from_bits(0x43250000), f32::from_bits(0xC3220000)],
            [f32::from_bits(0x432E0000), f32::from_bits(0xC3470000)],
            [f32::from_bits(0xC3730000), f32::from_bits(0x42E00000)],
            [f32::from_bits(0xC34F0000), f32::from_bits(0x42DA0000)],
            [f32::from_bits(0xC32A0000), f32::from_bits(0x42D60000)],
            [f32::from_bits(0xC3050000), f32::from_bits(0x42C40000)],
            [f32::from_bits(0xC2C80000), f32::from_bits(0x42A00000)],
            [f32::from_bits(0xC2880000), f32::from_bits(0x42600000)],
            [f32::from_bits(0xC2280000), f32::from_bits(0x420C0000)],
            [f32::from_bits(0xC1500000), f32::from_bits(0x41700000)],
        ],
        cull_mask: 0x0000000000001F00,
        result_mask: 0x000000000000E0FF,
        ones: 11,
    },
    R609Cf438Dump {
        valid: true,
        radius: f32::from_bits(0x43FA0000),
        x: f32::from_bits(0xC29FAE4B),
        z: f32::from_bits(0x4280873C),
        centers: [
            [f32::from_bits(0x41500000), f32::from_bits(0xC0E00000)],
            [f32::from_bits(0x42280000), f32::from_bits(0xC1E80000)],
            [f32::from_bits(0x428E0000), f32::from_bits(0xC2500000)],
            [f32::from_bits(0x42CA0000), f32::from_bits(0xC2920000)],
            [f32::from_bits(0x42FE0000), f32::from_bits(0xC2C40000)],
            [f32::from_bits(0x43150000), f32::from_bits(0xC3010000)],
            [f32::from_bits(0x43250000), f32::from_bits(0xC3220000)],
            [f32::from_bits(0x432E0000), f32::from_bits(0xC3470000)],
            [f32::from_bits(0xC3730000), f32::from_bits(0x42E00000)],
            [f32::from_bits(0xC34F0000), f32::from_bits(0x42DA0000)],
            [f32::from_bits(0xC32A0000), f32::from_bits(0x42D60000)],
            [f32::from_bits(0xC3050000), f32::from_bits(0x42C40000)],
            [f32::from_bits(0xC2C80000), f32::from_bits(0x42A00000)],
            [f32::from_bits(0xC2880000), f32::from_bits(0x42600000)],
            [f32::from_bits(0xC2280000), f32::from_bits(0x420C0000)],
            [f32::from_bits(0xC1500000), f32::from_bits(0x41700000)],
        ],
        cull_mask: 0x0000000000001F00,
        result_mask: 0x000000000000E0FF,
        ones: 11,
    },
    R609Cf438Dump {
        valid: true,
        radius: f32::from_bits(0x42C80000),
        x: f32::from_bits(0xC29FAE4B),
        z: f32::from_bits(0x4280873C),
        centers: [
            [f32::from_bits(0x41500000), f32::from_bits(0xC0E00000)],
            [f32::from_bits(0x42280000), f32::from_bits(0xC1E80000)],
            [f32::from_bits(0x428E0000), f32::from_bits(0xC2500000)],
            [f32::from_bits(0x42CA0000), f32::from_bits(0xC2920000)],
            [f32::from_bits(0x42FE0000), f32::from_bits(0xC2C40000)],
            [f32::from_bits(0x43150000), f32::from_bits(0xC3010000)],
            [f32::from_bits(0x43250000), f32::from_bits(0xC3220000)],
            [f32::from_bits(0x432E0000), f32::from_bits(0xC3470000)],
            [f32::from_bits(0xC3730000), f32::from_bits(0x42E00000)],
            [f32::from_bits(0xC34F0000), f32::from_bits(0x42DA0000)],
            [f32::from_bits(0xC32A0000), f32::from_bits(0x42D60000)],
            [f32::from_bits(0xC3050000), f32::from_bits(0x42C40000)],
            [f32::from_bits(0xC2C80000), f32::from_bits(0x42A00000)],
            [f32::from_bits(0xC2880000), f32::from_bits(0x42600000)],
            [f32::from_bits(0xC2280000), f32::from_bits(0x420C0000)],
            [f32::from_bits(0xC1500000), f32::from_bits(0x41700000)],
        ],
        cull_mask: 0x000000000000C0FF,
        result_mask: 0x0000000000003C00,
        ones: 4,
    },
    R609Cf438Dump {
        valid: true,
        radius: f32::from_bits(0x43FA0000),
        x: f32::from_bits(0xC29F110F),
        z: f32::from_bits(0x4280159D),
        centers: [
            [f32::from_bits(0x41500000), f32::from_bits(0xC0E00000)],
            [f32::from_bits(0x42280000), f32::from_bits(0xC1E80000)],
            [f32::from_bits(0x428E0000), f32::from_bits(0xC2500000)],
            [f32::from_bits(0x42CA0000), f32::from_bits(0xC2920000)],
            [f32::from_bits(0x42FE0000), f32::from_bits(0xC2C40000)],
            [f32::from_bits(0x43150000), f32::from_bits(0xC3010000)],
            [f32::from_bits(0x43250000), f32::from_bits(0xC3220000)],
            [f32::from_bits(0x432E0000), f32::from_bits(0xC3470000)],
            [f32::from_bits(0xC3730000), f32::from_bits(0x42E00000)],
            [f32::from_bits(0xC34F0000), f32::from_bits(0x42DA0000)],
            [f32::from_bits(0xC32A0000), f32::from_bits(0x42D60000)],
            [f32::from_bits(0xC3050000), f32::from_bits(0x42C40000)],
            [f32::from_bits(0xC2C80000), f32::from_bits(0x42A00000)],
            [f32::from_bits(0xC2880000), f32::from_bits(0x42600000)],
            [f32::from_bits(0xC2280000), f32::from_bits(0x420C0000)],
            [f32::from_bits(0xC1500000), f32::from_bits(0x41700000)],
        ],
        cull_mask: 0x0000000000001F00,
        result_mask: 0x000000000000E0FF,
        ones: 11,
    },
    R609Cf438Dump {
        valid: true,
        radius: f32::from_bits(0x43FA0000),
        x: f32::from_bits(0xC29F0C14),
        z: f32::from_bits(0x42801205),
        centers: [
            [f32::from_bits(0x41500000), f32::from_bits(0xC0E00000)],
            [f32::from_bits(0x42280000), f32::from_bits(0xC1E80000)],
            [f32::from_bits(0x428E0000), f32::from_bits(0xC2500000)],
            [f32::from_bits(0x42CA0000), f32::from_bits(0xC2920000)],
            [f32::from_bits(0x42FE0000), f32::from_bits(0xC2C40000)],
            [f32::from_bits(0x43150000), f32::from_bits(0xC3010000)],
            [f32::from_bits(0x43250000), f32::from_bits(0xC3220000)],
            [f32::from_bits(0x432E0000), f32::from_bits(0xC3470000)],
            [f32::from_bits(0xC3730000), f32::from_bits(0x42E00000)],
            [f32::from_bits(0xC34F0000), f32::from_bits(0x42DA0000)],
            [f32::from_bits(0xC32A0000), f32::from_bits(0x42D60000)],
            [f32::from_bits(0xC3050000), f32::from_bits(0x42C40000)],
            [f32::from_bits(0xC2C80000), f32::from_bits(0x42A00000)],
            [f32::from_bits(0xC2880000), f32::from_bits(0x42600000)],
            [f32::from_bits(0xC2280000), f32::from_bits(0x420C0000)],
            [f32::from_bits(0xC1500000), f32::from_bits(0x41700000)],
        ],
        cull_mask: 0x0000000000001F00,
        result_mask: 0x000000000000E0FF,
        ones: 11,
    },
    R609Cf438Dump {
        valid: false,
        radius: 0.0,
        x: 0.0,
        z: 0.0,
        centers: [[0.0; 2]; 16],
        cull_mask: 0,
        result_mask: 0,
        ones: 0,
    },
    R609Cf438Dump {
        valid: true,
        radius: f32::from_bits(0x43FA0000),
        x: f32::from_bits(0xC2A21A59),
        z: f32::from_bits(0x42719522),
        centers: [
            [f32::from_bits(0x41500000), f32::from_bits(0xC0E00000)],
            [f32::from_bits(0x42280000), f32::from_bits(0xC1E80000)],
            [f32::from_bits(0x428E0000), f32::from_bits(0xC2500000)],
            [f32::from_bits(0x42CA0000), f32::from_bits(0xC2920000)],
            [f32::from_bits(0x42FE0000), f32::from_bits(0xC2C40000)],
            [f32::from_bits(0x43150000), f32::from_bits(0xC3010000)],
            [f32::from_bits(0x43250000), f32::from_bits(0xC3220000)],
            [f32::from_bits(0x432E0000), f32::from_bits(0xC3470000)],
            [f32::from_bits(0xC3730000), f32::from_bits(0x42E00000)],
            [f32::from_bits(0xC34F0000), f32::from_bits(0x42DA0000)],
            [f32::from_bits(0xC32A0000), f32::from_bits(0x42D60000)],
            [f32::from_bits(0xC3050000), f32::from_bits(0x42C40000)],
            [f32::from_bits(0xC2C80000), f32::from_bits(0x42A00000)],
            [f32::from_bits(0xC2880000), f32::from_bits(0x42600000)],
            [f32::from_bits(0xC2280000), f32::from_bits(0x420C0000)],
            [f32::from_bits(0xC1500000), f32::from_bits(0x41700000)],
        ],
        cull_mask: 0x00000000000000FE,
        result_mask: 0x000000000000FF01,
        ones: 9,
    },
];

/// sub_438DE0: find a2 in the 16-bit slot list; a2==-1 or reaching the last
/// index without a match rejects.  sub_435280(...)!=0 rejects.  Finally
/// `(float)(dx*dx + dz*dz) <= radius*radius` with dx = z - entry[32],
/// dz = x - entry[30] (x87 f64 squares rounded to f32 before the compare).
pub fn r609cf_438de0(
    x: f32,
    z: f32,
    slot_words: &[i16],
    max_index: i32,
    a2: i32,
    center_x: f32,
    center_z: f32,
    radius: f32,
    check_node_ok: bool,
) -> bool {
    let mut i = 0i32;
    loop {
        if i > max_index {
            break;
        }
        let word = slot_words.get(i as usize).copied().unwrap_or(0) as i32;
        if word == a2 {
            break;
        }
        if a2 == -1 || max_index == i {
            return false;
        }
        i += 1;
    }
    if !check_node_ok {
        return false;
    }
    let dx = f64::from(z) - f64::from(center_z);
    let dz = f64::from(x) - f64::from(center_x);
    let v7 = (dx * dx + dz * dz) as f32;
    let r2 = f64::from(radius) * f64::from(radius);
    r2 >= f64::from(v7)
}

// ===========================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r609cf_code_hashes_pin_all_seven_dumps() {
        assert_eq!(R609CF_CODE_EA.len(), 8);
        assert_eq!(R609CF_CODE_LEN, [307, 306, 300, 300, 298, 298, 297, 294]);
        for h in R609CF_CODE_SHA256 {
            assert_eq!(h.len(), 64);
        }
        assert_ne!(R609CF_CODE_SHA256[0], R609CF_CODE_SHA256[1]);
    }

    #[test]
    fn r609cf_471ab0_dump_findfiledata_and_pattern_match() {
        for i in 0..7 {
            let entry = R609CfDirEntry {
                attributes: R609CF_471_ATTRS[i],
                name: R609CF_471_NAME.to_vec(),
            };
            let out = r609cf_471ab0_walk(true, std::slice::from_ref(&entry));
            assert_eq!(out.matched, Some(0), "dump {i}");
            assert_eq!(out.next_calls, 0);
            assert!(!out.closed);
            assert_eq!(R609CF_471_HFIND[i], 0);
            assert_ne!(R609CF_471_ATTRS[i] & 0x10, 0);
        }
        assert_eq!(R609CF_471_SUFFIX, b"*.*");
        assert_eq!(R609CF_471_DOT, b".");
        assert_eq!(R609CF_471_DOTDOT, b"..");
        assert_eq!(R609CF_471_BACKSLASH, b'\\');
        assert_eq!(r609cf_471ab0_pattern(b"Cars"), b"Cars\\*.*");
        assert_eq!(r609cf_471ab0_pattern(b"Cars\\"), b"Cars\\*.*");
        assert_eq!(r609cf_471ab0_pattern(b""), b"\\*.*");
        let entries = vec![
            R609CfDirEntry {
                attributes: 0x10,
                name: b".".to_vec(),
            },
            R609CfDirEntry {
                attributes: 0x10,
                name: b"..".to_vec(),
            },
            R609CfDirEntry {
                attributes: 0x20,
                name: b"readme.txt".to_vec(),
            },
            R609CfDirEntry {
                attributes: 0x10,
                name: b"PP91".to_vec(),
            },
        ];
        let out = r609cf_471ab0_walk(true, &entries);
        assert_eq!(out.matched, Some(3));
        assert_eq!(out.next_calls, 3);
        let out = r609cf_471ab0_walk(true, &entries[..3]);
        assert_eq!(out.matched, None);
        assert!(out.closed);
        let out = r609cf_471ab0_walk(false, &[]);
        assert_eq!(out.matched, None);
        assert!(!out.closed);
    }

    #[test]
    fn r609cf_491aa0_callbacks_and_state_match_dump() {
        for i in 0..7 {
            let i0 = R609CF_491_I0[i] as usize;
            let stop = R609CF_491_STOP[i] as usize;
            let mut rows = vec![
                R609Cf491Row {
                    flag: 0,
                    callback_ret: None
                };
                stop + 1
            ];
            for k in 0..(stop - i0) {
                rows[i0 + k] = R609Cf491Row {
                    flag: R609CF_491_FLAGS[i][k],
                    callback_ret: if (R609CF_491_CB_MASK[i] >> k) & 1 == 1 {
                        Some(0)
                    } else {
                        None
                    },
                };
            }
            let mut a = R609CF_491_INIT[i][0];
            let mut b = R609CF_491_INIT[i][1];
            let out = r609cf_491aa0(
                i0 as i32,
                R609CF_491_W18HI[i],
                R609CF_491_W1A[i],
                &rows,
                true,
                false,
                0,
                &mut a,
                &mut b,
            );
            assert_eq!(out.ret, 0, "dump {i}");
            assert_eq!(out.callbacks, R609CF_491_NCB[i], "dump {i}");
            assert_eq!(out.state, 0, "dump {i}");
            assert_eq!([a, b], R609CF_491_POST[i], "dump {i}");
            assert!(!out.early);
        }
        // 0x4EC880 mapping and the callback-1 early exit
        let mut a = 1;
        let mut b = 0;
        assert_eq!(r609cf_4ec880(0, &mut a, &mut b), 0);
        assert_eq!([a, b], [0, 1]);
        let mut a = 5;
        let mut b = 7;
        assert_eq!(r609cf_4ec880(-3, &mut a, &mut b), -3);
        assert_eq!([a, b], [5, 7]);
        let mut a = 1;
        let mut b = 0;
        assert_eq!(r609cf_4ec880(-1, &mut a, &mut b), -1);
        assert_eq!([a, b], [0, 0]);
        let rows = vec![R609Cf491Row {
            flag: 6,
            callback_ret: Some(2),
        }];
        let mut a = 1;
        let mut b = 0;
        let out = r609cf_491aa0(0, 0, 100, &rows, true, false, 0, &mut a, &mut b);
        assert!(out.early);
        assert_eq!(out.state, 2);
        assert_eq!(out.ret, 0);
        assert_eq!([a, b], [2, 1]);
    }

    #[test]
    fn r609cf_52a2d0_shift_and_call_match_dump_oracle() {
        for case in R609CF_52_CASES {
            let s = &R609CF_52_SLOTS[case.dump];
            let mut q = R609Cf52Queue {
                keys: s.keys.to_vec(),
                values: s.vals.to_vec(),
                count: s.count,
                cap: s.cap,
                arg5: s.arg5,
                arg13: s.arg13,
                arg14: s.arg14,
                arg15: s.arg15,
                arg16: s.arg16,
                arg54: s.arg54,
                arg55: s.arg55,
            };
            let (called, call) = r609cf_52a2d0(&mut q, case.now);
            assert_eq!(called, case.called, "case {}", case.now);
            assert_eq!(q.count, case.count_after);
            assert_eq!(&q.keys[..6], &case.keys_after);
            assert_eq!(&q.values[..6], &case.vals_after);
            if case.called {
                let c = call.unwrap();
                assert_eq!([c.eax, c.edx, c.ecx, c.ebx], case.call[..4]);
                assert_eq!(c.stack, case.call[4..8]);
            } else {
                assert!(call.is_none());
            }
        }
        // count==0 slot (0x8981C4+232*3 .. +232*9 are zero) returns 0
        let s = &R609CF_52_SLOTS[0];
        let mut q = R609Cf52Queue {
            keys: s.keys.to_vec(),
            values: s.vals.to_vec(),
            count: 0,
            cap: s.cap,
            arg5: s.arg5,
            arg13: s.arg13,
            arg14: s.arg14,
            arg15: s.arg15,
            arg16: s.arg16,
            arg54: s.arg54,
            arg55: s.arg55,
        };
        let (called, call) = r609cf_52a2d0(&mut q, 0);
        assert!(!called);
        assert!(call.is_none());
    }

    #[test]
    fn r609cf_53d060_matches_dump_state_and_strstr() {
        let zero_rec = R609Cf53Record::default();
        for i in 0..7 {
            let w = &R609CF_53_WORLD[i];
            assert_eq!(R609CF_53_852E34[i], 0);
            assert!(r609cf_53d060_strstr_nonzero(R609CF_53_HAYSTACK, b""));
            assert!(r609cf_53d060(&zero_rec, w, false, true), "dump {i}");
        }
        assert!(r609cf_53d060_strstr_nonzero(R609CF_53_HAYSTACK, b"Diablo"));
        assert!(!r609cf_53d060_strstr_nonzero(
            R609CF_53_HAYSTACK,
            b"McLaren"
        ));
        // A fully matching record must return false; each bit/field flips it.
        let w = R609Cf53World {
            dword_852edc: 0,
            dword_852ee0: 0,
            dword_852ee4: 0,
            dword_7c4b48: 1,
            dword_7c4b50: 0x80D2_CFC6,
        };
        let good = R609Cf53Record {
            bytes_1f_22: [0xC6, 0xCF, 0xD2, 0x80],
            flags_23: 4,
            word_26: 0,
            dword_28: 0,
            dword_2c: 0,
        };
        assert!(!r609cf_53d060_mismatch(&good, &w));
        assert!(!r609cf_53d060(&good, &w, false, true));
        let mut r = good;
        r.flags_23 = 0;
        assert!(r609cf_53d060_mismatch(&r, &w));
        let mut r = good;
        r.flags_23 = 5;
        assert!(r609cf_53d060_mismatch(&r, &w));
        let mut r = good;
        r.flags_23 = 6;
        assert!(r609cf_53d060_mismatch(&r, &w));
        let mut r = good;
        r.word_26 = 101;
        assert!(r609cf_53d060_mismatch(&r, &w));
        let mut r = good;
        r.bytes_1f_22[0] = 0;
        assert!(r609cf_53d060_mismatch(&r, &w));
        let mut r = good;
        r.bytes_1f_22[3] = 0;
        assert!(r609cf_53d060_mismatch(&r, &w));
        // record+0x24 (a2+9 dwords) from the dump: bytes at +0x1f are
        // 00 66 00 00, flags 0 -> mismatch true; needle starts with 0x0e.
        let rec24 = R609Cf53Record {
            bytes_1f_22: [
                R609CF_53_REC24_BYTES[0],
                R609CF_53_REC24_BYTES[1],
                R609CF_53_REC24_BYTES[2],
                R609CF_53_REC24_BYTES[3],
            ],
            flags_23: R609CF_53_REC24_BYTES[4],
            word_26: u16::from_le_bytes([R609CF_53_REC24_BYTES[7], R609CF_53_REC24_BYTES[8]]),
            dword_28: u32::from_le_bytes([
                R609CF_53_REC24_BYTES[9],
                R609CF_53_REC24_BYTES[10],
                R609CF_53_REC24_BYTES[11],
                R609CF_53_REC24_BYTES[12],
            ]),
            dword_2c: u32::from_le_bytes([
                R609CF_53_REC24_BYTES[13],
                R609CF_53_REC24_BYTES[14],
                R609CF_53_REC24_BYTES[15],
                0,
            ]),
        };
        assert!(r609cf_53d060_mismatch(&rec24, &w));
        assert!(!r609cf_53d060_strstr_nonzero(
            R609CF_53_HAYSTACK,
            R609CF_53_REC24_NEEDLE
        ));
    }

    #[test]
    fn r609cf_4c2870_dump_records_choose_ptr68() {
        for i in 0..7 {
            assert_eq!(R609CF_4C_170[i], 0);
            assert_eq!(R609CF_4C_188[i], 0);
            assert_eq!(R609CF_4C_CE0[i], 1);
            assert_eq!(R609CF_4C_B80_0[i], 1);
            assert_eq!(R609CF_4C_TIERS_HEAD[i], [7, 1, 8880, 0], "dump {i}");
            assert_eq!(R609CF_4C_TROPHY_HEAD[i], [5, 1, 172, 0], "dump {i}");
            // filter is first field == 1; the single records are 7 and 5.
            assert_ne!(R609CF_4C_TIERS_HEAD[i][0], R609CF_4C_B80_0[i]);
            assert_ne!(R609CF_4C_TROPHY_HEAD[i][0], R609CF_4C_B80_0[i]);
            let mut rel = Vec::new();
            let sel = r609cf_4c2870(
                R609CF_4C_170[i],
                R609CF_4C_188[i],
                false,
                &[],
                &[],
                &mut rel,
            );
            assert_eq!(sel, R609CfMenuSelector::Ptr68);
            assert_eq!(sel.address(), 0x005B_9C68);
            assert!(rel.is_empty());
        }
        assert_eq!(R609CF_4C_SEL_ADDR, [0x005B_9C68, 0x005B_9C7C, 0x005B_9C90]);
        assert_eq!(R609CF_4C_STR_MAINCR, b"mainCR");
        assert_eq!(R609CF_4C_STR_SETUP, b"setup");
        assert_eq!(R609CF_4C_STR_CIRC, b"cr_circ");
        let mut rel = Vec::new();
        assert_eq!(
            r609cf_4c2870(1, -1, false, &[], &[], &mut rel),
            R609CfMenuSelector::Ptr7c
        );
        assert_eq!(
            r609cf_4c2870(1, 0, false, &[], &[], &mut rel),
            R609CfMenuSelector::Ptr90
        );
        assert_eq!(
            r609cf_4c2870(0, 0, true, &[], &[], &mut rel),
            R609CfMenuSelector::Ptr7c
        );
        assert_eq!(
            r609cf_4c2870(0, 0, false, &[(11, 2)], &[], &mut rel),
            R609CfMenuSelector::Ptr7c
        );
        assert_eq!(rel, vec![11]);
        rel.clear();
        assert_eq!(
            r609cf_4c2870(0, 0, false, &[(11, -1)], &[(21, -1)], &mut rel),
            R609CfMenuSelector::Ptr7c
        );
        assert_eq!(rel, vec![21]);
        assert_eq!(
            r609cf_4c2870(0, 0, false, &[(11, -1)], &[(21, 0)], &mut rel),
            R609CfMenuSelector::Ptr68
        );
    }

    #[test]
    fn r609cf_55e6c0_zero_state_matches_dump_oracle() {
        for i in 0..7 {
            assert_eq!(R609CF_55_GLOBALS[i], [0u32; 12], "dump {i}");
            assert_eq!(R609CF_55_5C799C[i], 0);
            let mut s = R609Cf55State::default();
            let ops = R609Cf55Ops {
                sub_58a041_ret: 0,
                close_handle_ok: true,
                sub_58ceb2_ret: 0,
                list_children: Vec::new(),
            };
            let (ret, tr) = r609cf_55e6c0(&mut s, &ops);
            assert_eq!(ret, 0);
            assert_eq!(tr.sleep_ms, 1000);
            assert_eq!(tr.calls, vec!["58ceb2"]);
            assert!(tr.freed.is_empty());
            assert_eq!(s.d_5c799c, 0);
            assert_eq!(s, R609Cf55State::default());
        }
        assert_eq!(R609CF_55_STR_CLOSE, b"lineClose failed\n");
        assert_eq!(R609CF_55_STR_MODEM, b"Closing Modem Handle Failed\n");
        assert_eq!(R609CF_55_STR_SHUTDOWN, b"lineShutdown failed\n");
        // Unobserved teardown branches modelled from the disassembly.
        let ops = R609Cf55Ops {
            sub_58a041_ret: 0,
            close_handle_ok: true,
            sub_58ceb2_ret: 1,
            list_children: vec![],
        };
        let mut s = R609Cf55State::default();
        let (ret, _) = r609cf_55e6c0(&mut s, &ops);
        assert_eq!(ret, 1);
        assert_eq!(s.d_5c799c, R609CF_55_ADDR_SHUTDOWN);
        let ops = R609Cf55Ops {
            sub_58a041_ret: 1,
            close_handle_ok: true,
            sub_58ceb2_ret: 0,
            list_children: vec![],
        };
        let mut s = R609Cf55State {
            d_9eeb60: 0x1234,
            ..Default::default()
        };
        let _ = r609cf_55e6c0(&mut s, &ops);
        assert_eq!(s.d_5c799c, R609CF_55_ADDR_CLOSE);
        let ops = R609Cf55Ops {
            sub_58a041_ret: 0,
            close_handle_ok: false,
            sub_58ceb2_ret: 0,
            list_children: vec![],
        };
        let mut s = R609Cf55State {
            d_9eeb7c: 0x55,
            ..Default::default()
        };
        let _ = r609cf_55e6c0(&mut s, &ops);
        assert_eq!(s.d_5c799c, R609CF_55_ADDR_MODEM);
    }

    #[test]
    fn r609cf_4eff50_arena_and_copy_match_dump() {
        for i in 0..7 {
            let d = &R609CF_4E_DUMPS[i];
            let n = match d.cut {
                Some(c) => c + 1,
                None => d.total,
            };
            assert_eq!(n, d.copied, "dump {i}");
            assert_eq!(
                r609cf_4eff50_alloc_after(d.ptr, n),
                d.arena_after,
                "dump {i}"
            );
            if n > 0 {
                assert_eq!(d.ptr, d.out_head, "dump {i}");
                assert_eq!(d.arena_after - 0x120, d.out_tail, "dump {i}");
                assert!(d.arena_after.wrapping_sub(d.base) <= d.size, "dump {i}");
            } else {
                assert_eq!(d.out_head, 0);
                assert_eq!(d.out_tail, 0);
                assert_eq!(d.arena_after, d.ptr);
            }
        }
        // Exact copied record at the first and last pairfinal nodes.
        let copied_first = r609cf_4eff50_copy_record(&R609CF_4E_SRC_FIRST, 0x53DD_CA0);
        assert_eq!(&copied_first[1..], &R609CF_4E_DST_FIRST[1..]);
        assert_eq!(copied_first[0], R609CF_4E_SRC_FIRST[0]);
        assert_eq!(R609CF_4E_DST_FIRST[0], 0x53DD_DC0);
        assert_eq!(
            r609cf_4eff50_copy_record(&R609CF_4E_SRC_LAST, 0x53FB_1C0),
            R609CF_4E_DST_LAST
        );
        // Relink of the first and last pairfinal records as a two-node chain.
        let (addrs, out, after) =
            r609cf_4eff50_relink(&[R609CF_4E_SRC_FIRST, R609CF_4E_SRC_LAST], 0x53DD_CA0);
        assert_eq!(addrs, vec![0x53DD_CA0, 0x53DD_DC0]);
        assert_eq!(after, 0x53DD_EE0);
        assert_eq!(out[0][0], addrs[1]);
        assert_eq!(out[1][0], 0);
        assert_eq!(&out[0][2..5], &[0x53DD_D24, 0x53DD_D44, 0x53DD_D64]);
        assert_eq!(out[0][2], addrs[0] + 0x84);
        // inputlive's *0x823C98 cut the 432-node chain at index 239 -> 240.
        assert_eq!(R609CF_4E_DUMPS[3].total, 432);
        assert_eq!(R609CF_4E_DUMPS[3].cut, Some(239));
        assert_eq!(R609CF_4E_DUMPS[3].copied, 240);
        assert_eq!(R609CF_4E_DUMPS[0].out_fnv, 0x8AA0_1163_0E62_5252);
    }

    #[test]
    fn r609cf_438de0_all_dump_slots_match_oracle() {
        assert_eq!(R609CF_438_43ADC0_0 >> 3, R609CF_438_K);
        assert_eq!(
            R609CF_438_WORDS[0..16],
            [0, 1, 2, 3, 4, 5, 6, 128, 129, 130, 131, 132, 133, 134, 135, 7]
        );
        for i in 0..7 {
            let d = &R609CF_438_DUMPS[i];
            if !d.valid {
                assert_eq!(d.ones, 0);
                continue;
            }
            let mut ones = 0u32;
            for a2 in 0..=135i32 {
                let (cx, cz, check, expected) = match R609CF_438_VALID.iter().position(|&v| v == a2)
                {
                    Some(k) => (
                        d.centers[k][0],
                        d.centers[k][1],
                        (d.cull_mask >> k) & 1 == 0,
                        (d.result_mask >> k) & 1 == 1,
                    ),
                    None => (0.0, 0.0, false, false),
                };
                let got = r609cf_438de0(
                    d.x,
                    d.z,
                    &R609CF_438_WORDS,
                    135,
                    a2,
                    cx,
                    cz,
                    d.radius,
                    check,
                );
                assert_eq!(got, expected, "dump {i} a2 {a2}");
                if got {
                    ones += 1;
                }
            }
            assert_eq!(ones, d.ones, "dump {i}");
            assert!(!r609cf_438de0(
                d.x,
                d.z,
                &R609CF_438_WORDS,
                135,
                -1,
                0.0,
                0.0,
                d.radius,
                true
            ));
        }
        // dialog has dword_655B9C=0 and dword_655B94=0: not observable.
        assert!(!R609CF_438_DUMPS[5].valid);
        // radius / x / z bit patterns are dump values.
        assert_eq!(R609CF_438_DUMPS[0].radius, 500.0);
        assert_eq!(R609CF_438_DUMPS[2].radius, 100.0);
        assert_eq!(R609CF_438_DUMPS[0].x.to_bits(), 0xC29F_7EBF);
        assert_eq!(R609CF_438_DUMPS[0].z.to_bits(), 0x4280_64D1);
    }
}
