//! Round 627 Batch IN -- dump-numeric alignment of 26 functions (239..255 B).
//!
//! Evidence is limited to the decompiled bodies, the disassembly of the exact
//! pinned byte ranges, and the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`,
//! never raw VA indexing). Every one of the 26 code ranges is byte-identical in
//! 7/7 dumps (total 6434 bytes). All targets have `callers=0`, so the models
//! below are driven by the dumped globals/immediates and by synthetic inputs;
//! external callees are represented by closures / logs.
//!
//! Shape: one `FnMeta` table for the 26 pinned ranges, then one compact test
//! per function with the numeric dump observations that select its branches.

#![allow(dead_code)]

pub const R627IN_DUMPS: [&str; 7] = crate::common::DUMPS;

#[derive(Clone, Copy)]
pub struct FnMeta {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
}

pub const R627IN_FUNCS: [FnMeta; 26] = [
    FnMeta {
        name: "sub_4714C0",
        ea: 0x004714C0,
        size: 239,
        sha256: "4925ceb5d8e066427c0591d81c2713d09e1295fc1b31a37ccebd164f1d794421",
        fnv64: 0xc2613ba902bdcabe,
    },
    FnMeta {
        name: "sub_56D3B0",
        ea: 0x0056D3B0,
        size: 239,
        sha256: "15bfcefc387997c5e4749392da662acb9e2e67f2e40b9df74fa5a53cdbe9b51e",
        fnv64: 0x37d07ccb52c35440,
    },
    FnMeta {
        name: "sub_5381F0",
        ea: 0x005381F0,
        size: 240,
        sha256: "9a0257f1277802583bb85c06178200b2402d6882fa0eaf467dcf3cbd976b74a6",
        fnv64: 0x9ec8097f0e19df6f,
    },
    FnMeta {
        name: "sub_44FB80",
        ea: 0x0044FB80,
        size: 241,
        sha256: "f6848f4b74fa8997fc49ed26b9d2caf23df2495fad9a708396ec7287c0efbeb8",
        fnv64: 0x70b4b870fb5f6c1a,
    },
    FnMeta {
        name: "sub_571810",
        ea: 0x00571810,
        size: 241,
        sha256: "05a69efa3c000d7b393326f6f6af54d47eef620f88d49e114adf5292e45df00a",
        fnv64: 0xdbbf5a069f5018e5,
    },
    FnMeta {
        name: "sub_442D10",
        ea: 0x00442D10,
        size: 242,
        sha256: "92a115c56f9fd87048f7fcb378edaebe6d4f6506179cf03814860ab9d418a9d4",
        fnv64: 0xc6ca2989b3aa014f,
    },
    FnMeta {
        name: "sub_5877E0",
        ea: 0x005877E0,
        size: 242,
        sha256: "25511b99a36430264c723333bda017fc3c789fc4aaa17c8cf1c8a71bd224607b",
        fnv64: 0x8935270e7beec7af,
    },
    FnMeta {
        name: "sub_48AF50",
        ea: 0x0048AF50,
        size: 244,
        sha256: "0f759dd35f673e26f73373a5d998bbdebea4a92fd92edb56b699fa69b7323963",
        fnv64: 0xfc22663816fdcc04,
    },
    FnMeta {
        name: "sub_4BF300",
        ea: 0x004BF300,
        size: 246,
        sha256: "62950edbbce4a3cb317004d6532e543d3242fe003530d8b42c9ebc2505e0fae1",
        fnv64: 0x258b863655f8ba86,
    },
    FnMeta {
        name: "sub_506620",
        ea: 0x00506620,
        size: 246,
        sha256: "50b853d53e4672a70cf6c6a0827f871f04e9981b9bfd8217baf5435a93944d7b",
        fnv64: 0xd276bc187e5164b0,
    },
    FnMeta {
        name: "sub_46F960",
        ea: 0x0046F960,
        size: 247,
        sha256: "d0f2671bc2f8924844560223907c6f27227cc3cfee81800c36bc277f2751eb8e",
        fnv64: 0xe4cc7b09c3921770,
    },
    FnMeta {
        name: "sub_4761B0",
        ea: 0x004761B0,
        size: 247,
        sha256: "5293cbe6e18798d56c4c7453d3ad9cd2a551b1bf09364ce1833955050c003943",
        fnv64: 0x6f01fefdf8e3734b,
    },
    FnMeta {
        name: "sub_5576B0",
        ea: 0x005576B0,
        size: 247,
        sha256: "d78de4283d2f319c373eff7e995bade53f13ae9f4ade44dc1ef4207307572211",
        fnv64: 0x35da242406369889,
    },
    FnMeta {
        name: "sub_4E1030",
        ea: 0x004E1030,
        size: 248,
        sha256: "a7ffc06cb631315c4143836e9a22f37a750c0449a22634fc604931d14f7b1f57",
        fnv64: 0x9ef2242d2b0973d4,
    },
    FnMeta {
        name: "sub_47D140",
        ea: 0x0047D140,
        size: 250,
        sha256: "21f2627ce7feadddad0f4c2218a432beb2c904b0863cb161c8e12d2eb0de5c58",
        fnv64: 0x9f3f3c67f6a0102f,
    },
    FnMeta {
        name: "sub_4E0790",
        ea: 0x004E0790,
        size: 250,
        sha256: "6d5632acbc29d9e65b3b2723190b627e23e58ecf3349f189b5eceb0a02025d69",
        fnv64: 0xcda6bb16cd97c338,
    },
    FnMeta {
        name: "sub_4E0A90",
        ea: 0x004E0A90,
        size: 250,
        sha256: "b447fb1acc7272aeb5377c5224cbba9ae73a6b37a459ac89935f1f1d6979ccdd",
        fnv64: 0x101f80bceb0cf85,
    },
    FnMeta {
        name: "sub_4E0B90",
        ea: 0x004E0B90,
        size: 250,
        sha256: "56b2a63acbc798bd5f26f5df1e18d29a41792a1c0a9ed19972a125869ff8f91d",
        fnv64: 0x5a707f2be4986576,
    },
    FnMeta {
        name: "sub_4E0E40",
        ea: 0x004E0E40,
        size: 250,
        sha256: "1b6ceafa1769ae7ae0716aa414b3de9bcce0f5be2b867a4c6675c70ee8034fb0",
        fnv64: 0xc410407849bffc93,
    },
    FnMeta {
        name: "sub_55EFE0",
        ea: 0x0055EFE0,
        size: 251,
        sha256: "63351678da8f4a22bdd817ed4b18a4d20c4c52569d15c9e42bb0b9c8170a9af7",
        fnv64: 0x8c1ecf1bd5101854,
    },
    FnMeta {
        name: "sub_4651A0",
        ea: 0x004651A0,
        size: 252,
        sha256: "6128ea25836cb63bdb9e534fcd9809d305b360fbdc9188ce6b76d349b89ec4b7",
        fnv64: 0x679aa0f7646b743b,
    },
    FnMeta {
        name: "sub_587D70",
        ea: 0x00587D70,
        size: 253,
        sha256: "4eb3389d71a0172b5be106c6a61b349378c3512ac4489348a32643032db11478",
        fnv64: 0xddfe5a75631a1692,
    },
    FnMeta {
        name: "sub_513F70",
        ea: 0x00513F70,
        size: 254,
        sha256: "b8db5adf0957bc9fc5fdcc69beec676208a178ab2d9e918e56eaa3a88b936468",
        fnv64: 0x2d909804ef63a377,
    },
    FnMeta {
        name: "sub_4799A0",
        ea: 0x004799A0,
        size: 255,
        sha256: "c4eb17f79a847dac67b0dbbe0a18b2cd565702a08954b0d3b5c9b04186f0d71d",
        fnv64: 0x6962e8707c65ce33,
    },
    FnMeta {
        name: "sub_493FB0",
        ea: 0x00493FB0,
        size: 255,
        sha256: "4a8fc812b0242322bef655b2e05fa69fcefc9556facf9b3bf6b0e1c7bcac9a95",
        fnv64: 0x1b9a5fa4add4e4a2,
    },
    FnMeta {
        name: "sub_56BFD0",
        ea: 0x0056BFD0,
        size: 255,
        sha256: "8343fb38baefe4abdf4fd3b5082d4f77193b95c6d141b1ba37d61b52b1a18f53",
        fnv64: 0x877e36847c0c615f,
    },
];

fn meta(name: &str) -> &'static FnMeta {
    R627IN_FUNCS.iter().find(|f| f.name == name).unwrap()
}

#[test]
fn r627in_meta_table_pins() {
    assert_eq!(R627IN_FUNCS.len(), 26);
    assert_eq!(
        R627IN_FUNCS.iter().map(|f| f.size as u32).sum::<u32>(),
        6434
    );
    for w in R627IN_FUNCS.windows(2) {
        assert!(w[0].size <= w[1].size);
    }
    for f in R627IN_FUNCS {
        assert_eq!(f.sha256.len(), 64);
        assert!(f.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
        assert_ne!(f.fnv64, 0);
        assert!(f.size >= 239 && f.size <= 255);
    }
    assert_eq!(meta("sub_4714C0").ea, 0x004714C0);
    assert_eq!(meta("sub_56BFD0").ea, 0x0056BFD0);
    assert_eq!(R627IN_DUMPS.len(), 7);
}

// ---------------------------------------------------------------------------
// sub_4714C0: allocate 3 objects unless any two of the four globals are equal
// and non-zero. Captured {98,9C,A0,A4} = {2,3,5,1} / {1,3,5,2} -> return 3.
// ---------------------------------------------------------------------------

fn model_4714c0(g: [u32; 4]) -> (u32, Option<[u32; 3]>) {
    for i in 0..4 {
        for j in i + 1..4 {
            if g[i] != 0 && g[i] == g[j] {
                return (2, Some([0x3FD, 0x32E, 0x2FD]));
            }
        }
    }
    (3, None)
}

#[test]
fn r627in_4714c0_allocation_gate() {
    let m = meta("sub_4714C0");
    assert_eq!((m.ea, m.size), (0x004714C0, 239));
    assert_eq!(m.fnv64, 0xc2613ba902bdcabe);
    const G98: [u32; 7] = [2, 2, 2, 2, 2, 1, 1];
    const G9C: [u32; 7] = [3; 7];
    const GA0: [u32; 7] = [5; 7];
    const GA4: [u32; 7] = [1, 1, 1, 1, 1, 2, 2];
    for d in 0..7 {
        assert_eq!(model_4714c0([G98[d], G9C[d], GA0[d], GA4[d]]), (3, None));
    }
    // All four dumped global pairs are distinct and non-zero -> return 3;
    // 689E74/689E6C/689E70 stay 0 in 7/7 dumps.
    assert_eq!(model_4714c0([7, 7, 5, 1]), (2, Some([0x3FD, 0x32E, 0x2FD])));
    assert_eq!(model_4714c0([0, 0, 0, 0]), (3, None));
    assert_eq!(model_4714c0([0, 0, 3, 3]), (2, Some([0x3FD, 0x32E, 0x2FD])));
    assert_eq!(model_4714c0([1, 0, 0, 1]), (2, Some([0x3FD, 0x32E, 0x2FD])));
}

// ---------------------------------------------------------------------------
// sub_56D3B0: two-nibble-per-byte blit over a2..a2+a7 rows, columns 0,2,..<a6.
// Row pointer = a4 + 16 + a5*a8 + a3/2 + (row-a2)*a8. Nibbles index the
// 0x5C70D4 pointer table (16 dwords, all zero in 7/7 dumps); 57CD30 only for
// non-zero nibbles. Return value is a8 (or the incoming eax when a7<=0).
// ---------------------------------------------------------------------------

fn model_56d3b0(
    result: u32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    a7: i32,
    a8: i32,
    mem: &[u8],
    table: &[u32; 16],
    log: &mut Vec<[u32; 3]>,
) -> u32 {
    let mut ret = result;
    if a7 > 0 {
        let mut row_base = a4 + 16 + a5 * a8 + a3 / 2;
        let mut row = a2;
        while row < a2 + a7 {
            let mut col = 0;
            while col < a6 {
                let b = mem[(row_base + col / 2) as usize];
                let hi = (b >> 4) as usize;
                let lo = (b & 15) as usize;
                if hi != 0 {
                    log.push([ret + col as u32, row as u32, table[hi]]);
                }
                if lo != 0 {
                    log.push([ret + col as u32 + 1, row as u32, table[lo]]);
                }
                col += 2;
            }
            row_base += a8;
            row += 1;
        }
        ret = a8 as u32;
    }
    ret
}

#[test]
fn r627in_56d3b0_nibble_blit_rows() {
    let m = meta("sub_56D3B0");
    assert_eq!((m.ea, m.size), (0x0056D3B0, 239));
    // dump: 0x5C70D4 16 dwords == 0 in 7/7 captures.
    const TBL_DUMP: [u32; 16] = [0; 16];
    assert_eq!(TBL_DUMP, [0; 16]);
    let mut table = [0u32; 16];
    for i in 0..16 {
        table[i] = 0x1000 + i as u32;
    }
    let (a2, a3, a4, a5, a6, a7, a8) = (10i32, 4i32, 0x40i32, 2i32, 4i32, 3i32, 8i32);
    let base = a4 + 16 + a5 * a8 + a3 / 2;
    let mut mem = vec![0u8; 0x200];
    mem[base as usize] = 0x12;
    mem[(base + a8) as usize] = 0x30;
    mem[(base + a8 + 1) as usize] = 0x04;
    mem[(base + 2 * a8 + 1) as usize] = 0xA5;
    let mut log = Vec::new();
    let r = model_56d3b0(0x1000, a2, a3, a4, a5, a6, a7, a8, &mem, &table, &mut log);
    assert_eq!(r, 8);
    assert_eq!(
        log,
        vec![
            [0x1000, 10, table[1]],
            [0x1001, 10, table[2]],
            [0x1000, 11, table[3]],
            [0x1003, 11, table[4]],
            [0x1002, 12, table[10]],
            [0x1003, 12, table[5]],
        ]
    );
    let mut log = Vec::new();
    assert_eq!(
        model_56d3b0(0x7777, a2, a3, a4, a5, a6, 0, a8, &mem, &table, &mut log),
        0x7777
    );
    assert!(log.is_empty());
    // odd a3 uses trunc(a3/2) and a6 odd stops at col<a6.
    let mut log = Vec::new();
    assert_eq!(
        model_56d3b0(0, 0, 5, 0, 0, 1, 1, 8, &mem, &table, &mut log),
        8
    );
}

// ---------------------------------------------------------------------------
// sub_5381F0: per-channel scale by a2/256 (alpha untouched). a2==256 is the
// identity; the a2==64 fast path ((c&0xFC)>>2) equals floor(c/4) for all c.
// ---------------------------------------------------------------------------

fn model_5381f0(color: u32, scale: u32) -> u32 {
    if scale == 256 {
        return color;
    }
    if scale == 64 {
        let r = (color & 0xFC) >> 2;
        let g = (color & 0xFC00) >> 2;
        let b = (color & 0xFC0000) >> 2;
        return (color & 0xFF00_0000) + b + g + r;
    }
    let b = (scale * (color & 0xFF)) >> 8;
    let g = (scale * ((color >> 8) & 0xFF)) >> 8;
    let r = (scale * ((color >> 16) & 0xFF)) >> 8;
    (color & 0xFF00_0000) | ((r & 0xFF) << 16) | ((g & 0xFF) << 8) | (b & 0xFF)
}

fn model_5381f0_general(color: u32, scale: u32) -> u32 {
    let b = (scale * (color & 0xFF)) >> 8;
    let g = (scale * ((color >> 8) & 0xFF)) >> 8;
    let r = (scale * ((color >> 16) & 0xFF)) >> 8;
    (color & 0xFF00_0000) | ((r & 0xFF) << 16) | ((g & 0xFF) << 8) | (b & 0xFF)
}

#[test]
fn r627in_5381f0_channel_scale() {
    let m = meta("sub_5381F0");
    assert_eq!((m.ea, m.size), (0x005381F0, 240));
    for c in 0..=255u32 {
        let x = 0xFF00_0000 | (c << 16) | ((255 - c) << 8) | ((c * 7) & 0xFF);
        assert_eq!(model_5381f0(x, 256), x);
        let fast64 = model_5381f0(x, 64);
        let r = ((x >> 16) & 0xFF) >> 2;
        let g = ((x >> 8) & 0xFF) >> 2;
        let b = (x & 0xFF) >> 2;
        assert_eq!(fast64, 0xFF00_0000 | (r << 16) | (g << 8) | b);
        // 64 is exactly the general scale for every channel value.
        assert_eq!(fast64, model_5381f0_general(x, 64));
    }
    assert_eq!(model_5381f0(0xFFFFFFFF, 128), 0xFF7F7F7F);
    assert_eq!(model_5381f0(0xFF80_4020, 1), 0xFF00_0000);
    assert_eq!(model_5381f0(0xFF80_4020, 0), 0xFF00_0000);
    assert_eq!(model_5381f0(0xFF80_4020, 255), 0xFF7F_3F1F);
}

// ---------------------------------------------------------------------------
// sub_44FB80: 9-row hit strip. If a2 < [676168] -> 1; if a2 >= [676168]+9 -> 0;
// otherwise switch (a1+4) picks two ARGB colours, optional 49F4F0 when
// byte[a1+8]!=0, then 49F990, cursor 676164 += 13, return 1.
// ---------------------------------------------------------------------------

const R627IN_44FB80_JT: [u32; 5] = [0x0044FBF7, 0x0044FBCD, 0x0044FBCD, 0x0044FBDD, 0x0044FBEA];

fn model_44fb80(
    a2: u32,
    base: u32,
    cursor: &mut u32,
    kind: u32,
    flag: bool,
    log: &mut Vec<&'static str>,
) -> u32 {
    if a2 < base {
        return 1;
    }
    if base + 9 <= a2 {
        return 0;
    }
    let (v4, v3): (u32, u32) = match kind {
        1 | 2 => (0xFF73_C8FF, 0xFF00_FADA),
        3 => (0xFF90_8080, 0xFF90_8080),
        4 => (0xFFC0_0000, 0xFFC0_0000),
        _ => (0xFF73_C8FF, 0xFF3C_9BF0),
    };
    assert_ne!(v4, 0);
    assert_ne!(v3, 0);
    if flag {
        log.push("49f4f0(3,v4,0x5a)");
    }
    log.push("49f990(0,v3,0x12)");
    *cursor += 13;
    1
}

#[test]
fn r627in_44fb80_hit_strip_switch() {
    let m = meta("sub_44FB80");
    assert_eq!((m.ea, m.size), (0x0044FB80, 241));
    assert_eq!(
        R627IN_44FB80_JT,
        [0x44FBF7, 0x44FBCD, 0x44FBCD, 0x44FBDD, 0x44FBEA]
    );
    // dump: 676168=0, 676164=0, 676160=0 in 7/7 captures.
    let (mut cursor, mut log) = (0u32, Vec::new());
    assert_eq!(model_44fb80(0, 0, &mut cursor, 1, true, &mut log), 1);
    assert_eq!(cursor, 13);
    assert_eq!(log, vec!["49f4f0(3,v4,0x5a)", "49f990(0,v3,0x12)"]);
    let mut cursor = 0;
    let mut log = Vec::new();
    assert_eq!(model_44fb80(9, 0, &mut cursor, 1, true, &mut log), 0);
    assert_eq!(cursor, 0);
    assert!(log.is_empty());
    for kind in 0..=5u32 {
        let mut cursor = 0;
        let mut log = Vec::new();
        assert_eq!(model_44fb80(4, 0, &mut cursor, kind, false, &mut log), 1);
        assert_eq!(cursor, 13);
        assert_eq!(log, vec!["49f990(0,v3,0x12)"]);
    }
}

// ---------------------------------------------------------------------------
// sub_571810: if a1[43]!=0 release/query path (5572A0 -> 1 on failure, else
// 5571D0 and a1[43]=0); copy 23 dwords a1+0x38.. -> v8+16; copy 5 dwords a2 ->
// v7[1..5] and a1[9..13]; a3 ? strncpy(v8,a3,16) : byte[a1[7]+60]=0; call
// 5708F0(a1,v9,v7,ebx=0x6A,stack=[0x88, 2*0x5C397C]); return v9[1].
// ---------------------------------------------------------------------------

struct S571810 {
    obj: [u32; 48],
    v8: [u8; 148],
    v7: [u32; 6],
    v9: [u32; 20],
    cleared_3c: bool,
}

impl S571810 {
    fn new() -> Self {
        S571810 {
            obj: [0; 48],
            v8: [0; 148],
            v7: [0; 6],
            v9: [0; 20],
            cleared_3c: false,
        }
    }
}

fn model_571810(
    s: &mut S571810,
    a2: &[u32; 5],
    a3: Option<&[u8; 16]>,
    tbl: &[u32; 20],
    g5c397c: u32,
    reject_release: bool,
    callee_v9_1: u32,
    log: &mut Vec<String>,
) -> u32 {
    s.v9 = *tbl;
    if s.obj[43] != 0 {
        if reject_release {
            return 1;
        }
        log.push("5571d0".into());
        s.obj[43] = 0;
    }
    for i in 0..92 {
        s.v8[16 + i] = ((s.obj[14 + i / 4] >> (8 * (i % 4))) & 0xFF) as u8;
    }
    s.v7[1..6].copy_from_slice(a2);
    s.obj[9..14].copy_from_slice(a2);
    if let Some(src) = a3 {
        s.v8[0..16].copy_from_slice(src);
    } else {
        s.cleared_3c = true;
    }
    log.push(format!("5708f0(ebx=0x6a,0x88,{})", 2 * g5c397c));
    s.v9[1] = callee_v9_1;
    s.v9[1]
}

#[test]
fn r627in_571810_copy_and_register() {
    let m = meta("sub_571810");
    assert_eq!((m.ea, m.size), (0x00571810, 241));
    // dump: 0x5705B0 20 dwords == 0 in 7/7; 0x5C397C == 128 in 7/7.
    let tbl = [0u32; 20];
    let g5c397c = 128u32;
    let mut s = S571810::new();
    s.obj[14] = 0xA1B2_C3D4;
    let a2 = [1u32, 2, 3, 4, 5];
    let mut log = Vec::new();
    let r = model_571810(
        &mut s,
        &a2,
        None,
        &tbl,
        g5c397c,
        false,
        0xFEED_0001,
        &mut log,
    );
    assert_eq!(r, 0xFEED_0001);
    assert_eq!(&s.obj[9..14], &a2);
    assert_eq!(&s.v7[1..6], &a2);
    assert!(s.cleared_3c);
    assert_eq!(s.v8[16..20], [0xD4, 0xC3, 0xB2, 0xA1]);
    assert_eq!(log, vec!["5708f0(ebx=0x6a,0x88,256)".to_string()]);
    assert_eq!(2 * g5c397c, 256);

    let mut s = S571810::new();
    s.obj[43] = 1;
    let mut log = Vec::new();
    assert_eq!(
        model_571810(
            &mut s,
            &a2,
            Some(&[7u8; 16]),
            &tbl,
            g5c397c,
            true,
            0,
            &mut log
        ),
        1
    );
    assert_eq!(s.obj[43], 1);
    assert!(log.is_empty());

    let mut s = S571810::new();
    s.obj[43] = 1;
    let mut log = Vec::new();
    let r = model_571810(
        &mut s,
        &a2,
        Some(&[7u8; 16]),
        &tbl,
        g5c397c,
        false,
        9,
        &mut log,
    );
    assert_eq!(r, 9);
    assert_eq!(s.obj[43], 0);
    assert_eq!(log[0], "5571d0");
    assert_eq!(&s.v8[0..16], &[7u8; 16]);
}

// ---------------------------------------------------------------------------
// sub_442D10: 5B04E4 = 7C4D04 if in 1..=4 else 0; 442960(a1); lookups
// TRAFFIC_BUTTON / TRAFFIC_CASCADE -> 4429F0; OPPONENT_3DOBJ -> 4481B0,
// 442AB0(a1, [v10+0xE4]-5), [v10+0x10C]=0x541690; OPPONENT_OPPCARS/OPPNUM/
// OPPNUM_CASCADE -> [ptr+0x58]=0x5408E0; return 0.
// ---------------------------------------------------------------------------

fn model_442d10(
    raw: u32,
    e4: u32,
    lookup: impl Fn(&str) -> u32,
    log: &mut Vec<String>,
) -> (u32, u32) {
    let stored = if (1..5).contains(&raw) { raw } else { 0 };
    log.push("442960".into());
    let b = lookup("TRAFFIC_BUTTON");
    let c = lookup("TRAFFIC_CASCADE");
    log.push(format!("4429f0({b},{c})"));
    let o = lookup("OPPONENT_3DOBJ");
    log.push("4481b0".into());
    log.push(format!("442ab0({})", e4.wrapping_sub(5)));
    log.push(format!("[+10c]=0x541690 on {o:#x}"));
    for name in ["OPPONENT_OPPCARS", "OPPNUM", "OPPNUM_CASCADE"] {
        let p = lookup(name);
        log.push(format!("[+58]=0x5408e0 on {p:#x}"));
    }
    (0, stored)
}

#[test]
fn r627in_442d10_scene_callbacks() {
    let m = meta("sub_442D10");
    assert_eq!((m.ea, m.size), (0x00442D10, 242));
    // dump: 7C4D04=2 x7, 5B04E4=0xFFFFFFFF x7 -> after call 5B04E4=2.
    assert_eq!(model_442d10(2, 0xE4, |_| 1, &mut Vec::new()).1, 2);
    assert_eq!(model_442d10(5, 0xE4, |_| 1, &mut Vec::new()).1, 0);
    assert_eq!(model_442d10(0, 0xE4, |_| 1, &mut Vec::new()).1, 0);
    assert_eq!(model_442d10(4, 0xE4, |_| 1, &mut Vec::new()).1, 4);
    let mut log = Vec::new();
    let (r, stored) = model_442d10(
        2,
        0x10,
        |name| {
            if name == "OPPONENT_3DOBJ" {
                0x100
            } else {
                0x200
            }
        },
        &mut log,
    );
    assert_eq!((r, stored), (0, 2));
    assert_eq!(log[0], "442960");
    assert_eq!(log[1], "4429f0(512,512)");
    assert_eq!(log[2], "4481b0");
    assert_eq!(log[3], "442ab0(11)");
    assert_eq!(log[4], "[+10c]=0x541690 on 0x100");
    assert_eq!(log.len(), 8);
}

// ---------------------------------------------------------------------------
// sub_5877E0: stream read. *a1==0 -> -1. While a2>0: when pos>=size call the
// [0x5C8F8C] refill; refill!=0 or *a1==0 -> zero-fill a2<<shift bytes, reset
// pos/size, return 1; else pos=0. Copy min(size-pos,a2)<<shift bytes from
// *a1+(pos<<shift); pos+=v4; a2-=v4; a3+=v4<<shift. Return 1.
// ---------------------------------------------------------------------------

struct S5877E0 {
    ptr: bool,
    size: u32,
    pos: u32,
    shift: u8,
    data: Vec<u8>,
}

fn model_5877e0(
    s: &mut S5877E0,
    mut a2: u32,
    out: &mut Vec<u8>,
    refill: &mut dyn FnMut(&mut S5877E0) -> bool,
) -> i32 {
    if !s.ptr {
        return -1;
    }
    while a2 > 0 {
        if s.pos >= s.size {
            let r = refill(s);
            if r || !s.ptr {
                out.extend(std::iter::repeat(0u8).take((a2 << s.shift) as usize));
                s.pos = 0;
                s.size = 0;
                return 1;
            }
            s.pos = 0;
        }
        let mut v4 = s.size - s.pos;
        if v4 > a2 {
            v4 = a2;
        }
        let start = (s.pos << s.shift) as usize;
        let n = (v4 << s.shift) as usize;
        out.extend_from_slice(&s.data[start..start + n]);
        s.pos += v4;
        a2 -= v4;
    }
    1
}

#[test]
fn r627in_5877e0_stream_read_zero_fill() {
    let m = meta("sub_5877E0");
    assert_eq!((m.ea, m.size), (0x005877E0, 242));
    // dump: 0x5C8F8C (refill pointer) == 0 in 7/7 captures.
    let mut s = S5877E0 {
        ptr: false,
        size: 0,
        pos: 0,
        shift: 2,
        data: vec![],
    };
    assert_eq!(
        model_5877e0(&mut s, 3, &mut Vec::new(), &mut |_| panic!()),
        -1
    );

    let mut s = S5877E0 {
        ptr: true,
        size: 3,
        pos: 0,
        shift: 2,
        data: (0..12).collect(),
    };
    let mut out = Vec::new();
    let mut calls = 0;
    let r = model_5877e0(&mut s, 5, &mut out, &mut |s| {
        calls += 1;
        s.data = (100..108).collect();
        s.size = 2;
        false
    });
    assert_eq!(r, 1);
    assert_eq!(calls, 1);
    assert_eq!(out.len(), 20);
    assert_eq!(&out[..12], &(0..12).collect::<Vec<u8>>()[..]);
    assert_eq!(&out[12..], &(100..108).collect::<Vec<u8>>()[..]);
    assert_eq!((s.pos, s.size), (2, 2));

    // refill true -> zero-fill all remaining units, reset pos/size.
    let mut s = S5877E0 {
        ptr: true,
        size: 0,
        pos: 0,
        shift: 2,
        data: vec![],
    };
    let mut out = Vec::new();
    assert_eq!(model_5877e0(&mut s, 3, &mut out, &mut |_| true), 1);
    assert_eq!(out, vec![0u8; 12]);
    assert_eq!((s.pos, s.size), (0, 0));

    // refill clears the pointer -> zero-fill.
    let mut s = S5877E0 {
        ptr: true,
        size: 0,
        pos: 0,
        shift: 0,
        data: vec![],
    };
    let mut out = Vec::new();
    assert_eq!(
        model_5877e0(&mut s, 4, &mut out, &mut |s| {
            s.ptr = false;
            false
        }),
        1
    );
    assert_eq!(out, vec![0u8; 4]);

    // a2==0 returns 1 immediately; nothing read.
    let mut s = S5877E0 {
        ptr: true,
        size: 3,
        pos: 0,
        shift: 2,
        data: vec![1; 12],
    };
    let mut out = Vec::new();
    assert_eq!(model_5877e0(&mut s, 0, &mut out, &mut |_| panic!()), 1);
    assert!(out.is_empty());
}

// ---------------------------------------------------------------------------
// sub_48AF50: default a struct. word[+0x64]=word[+0x62]=0; zero word[+0x60]->3,
// word[+0x58]->280; zero dword[+0xA0]->18, [+0xA4]->-1, [+0xAC]->1;
// 487C70==0 -> 489460; (byte[+0xB]&2)==0 -> 489690(1); 489620(1);
// (byte[+0xB]&0x80) -> 489620(0); 4887E0; return 488190(a1,0).
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Default)]
struct S48AF50 {
    w62: u16,
    w64: u16,
    w60: u16,
    w58: u16,
    d_a0: i32,
    d_a4: i32,
    d_ac: i32,
    b11: u8,
}

fn model_48af50(s: &mut S48AF50, r487c70: u32, ret488190: i32, log: &mut Vec<&'static str>) -> i32 {
    s.w64 = 0;
    s.w62 = 0;
    if s.w60 == 0 {
        s.w60 = 3;
    }
    if s.w58 == 0 {
        s.w58 = 280;
    }
    if s.d_a0 == 0 {
        s.d_a0 = 18;
    }
    if s.d_a4 == 0 {
        s.d_a4 = -1;
    }
    if s.d_ac == 0 {
        s.d_ac = 1;
    }
    if r487c70 == 0 {
        log.push("489460");
    }
    if s.b11 & 2 == 0 {
        log.push("489690(1)");
    }
    log.push("489620(1)");
    if s.b11 & 0x80 != 0 {
        log.push("489620(0)");
    }
    log.push("4887e0");
    log.push("488190(0)");
    ret488190
}

#[test]
fn r627in_48af50_defaults_and_calls() {
    let m = meta("sub_48AF50");
    assert_eq!((m.ea, m.size), (0x0048AF50, 244));
    let mut s = S48AF50::default();
    let mut log = Vec::new();
    let r = model_48af50(&mut s, 1, 0x1234, &mut log);
    assert_eq!(r, 0x1234);
    assert_eq!((s.w60, s.w58, s.d_a0, s.d_a4, s.d_ac), (3, 280, 18, -1, 1));
    assert_eq!((s.w62, s.w64), (0, 0));
    assert_eq!(log, vec!["489690(1)", "489620(1)", "4887e0", "488190(0)"]);

    // Existing values are preserved; flags select the extra calls.
    let mut s = S48AF50 {
        w60: 9,
        w58: 7,
        d_a0: 5,
        d_a4: 6,
        d_ac: 7,
        b11: 0x82,
        ..Default::default()
    };
    let mut log = Vec::new();
    let r = model_48af50(&mut s, 0, 0, &mut log);
    assert_eq!(r, 0);
    assert_eq!((s.w60, s.w58, s.d_a0, s.d_a4, s.d_ac), (9, 7, 5, 6, 7));
    assert_eq!(
        log,
        vec!["489460", "489620(1)", "489620(0)", "4887e0", "488190(0)"]
    );
    // b11 bit 1 suppresses 489690; 0x80 adds 489620(0).
    let mut s = S48AF50 {
        b11: 0x02,
        ..Default::default()
    };
    let mut log = Vec::new();
    model_48af50(&mut s, 1, 0, &mut log);
    assert_eq!(log, vec!["489620(1)", "4887e0", "488190(0)"]);
}

// ---------------------------------------------------------------------------
// sub_4BF300: seven 534620(string) calls -> word fields +0xDA/0xDC/0xE2/0xDE/
// 0xE0/0xE4/0xE6 (strings 0x598BAC.. "uda1","dda1","dda3","uda2","dda2",
// "bdn1","bup1"); +0xEA=+0xE8=0; +0x58=0; dword[+0x74]=0x4BEB20; if
// word[+0xEE]==0: [+0xEE]=word[+0xC], [+0xEC]=0; return a1.
// ---------------------------------------------------------------------------

struct S4BF300 {
    w: [u16; 128],
    d116: u32,
    w12: u16,
}

fn model_4bf300(
    s: &mut S4BF300,
    mut get: impl FnMut(&str) -> u16,
    log: &mut Vec<&'static str>,
) -> u32 {
    let names = ["uda1", "dda1", "dda3", "uda2", "dda2", "bdn1", "bup1"];
    let offs = [
        0xDA / 2,
        0xDC / 2,
        0xE2 / 2,
        0xDE / 2,
        0xE0 / 2,
        0xE4 / 2,
        0xE6 / 2,
    ];
    for (i, n) in names.iter().enumerate() {
        log.push(n);
        s.w[offs[i]] = get(n);
    }
    s.w[0xEA / 2] = 0;
    s.w[0xE8 / 2] = 0;
    s.w[0x58 / 2] = 0;
    s.d116 = 0x4BEB20;
    if s.w[0xEE / 2] == 0 {
        s.w[0xEE / 2] = s.w12;
        s.w[0xEC / 2] = 0;
    }
    0x4000_0000
}

#[test]
fn r627in_4bf300_axis_strings() {
    let m = meta("sub_4BF300");
    assert_eq!((m.ea, m.size), (0x004BF300, 246));
    let mut s = S4BF300 {
        w: [0; 128],
        d116: 0,
        w12: 0x55AA,
    };
    let mut log = Vec::new();
    let r = model_4bf300(
        &mut s,
        |n| match n {
            "uda1" => 1,
            "dda1" => 2,
            "dda3" => 3,
            "uda2" => 4,
            "dda2" => 5,
            "bdn1" => 6,
            "bup1" => 7,
            _ => 0,
        },
        &mut log,
    );
    assert_eq!(r, 0x4000_0000);
    assert_eq!(
        log,
        vec!["uda1", "dda1", "dda3", "uda2", "dda2", "bdn1", "bup1"]
    );
    assert_eq!(s.w[0xDA / 2], 1);
    assert_eq!(s.w[0xDC / 2], 2);
    assert_eq!(s.w[0xE2 / 2], 3);
    assert_eq!(s.w[0xDE / 2], 4);
    assert_eq!(s.w[0xE0 / 2], 5);
    assert_eq!(s.w[0xE4 / 2], 6);
    assert_eq!(s.w[0xE6 / 2], 7);
    assert_eq!(s.w[0xEA / 2], 0);
    assert_eq!(s.w[0xE8 / 2], 0);
    assert_eq!(s.w[0x58 / 2], 0);
    assert_eq!(s.d116, 0x4BEB20);
    assert_eq!(s.w[0xEE / 2], 0x55AA);
    assert_eq!(s.w[0xEC / 2], 0);
    // Non-zero +0xEE is left untouched.
    let mut s = S4BF300 {
        w: [0; 128],
        d116: 0,
        w12: 0x55AA,
    };
    s.w[0xEE / 2] = 0x77;
    s.w[0xEC / 2] = 0x88;
    model_4bf300(&mut s, |_| 0, &mut Vec::new());
    assert_eq!((s.w[0xEE / 2], s.w[0xEC / 2]), (0x77, 0x88));
}

// ---------------------------------------------------------------------------
// sub_506620: 4 x i16 blend. w=0x10000-a4; out[i] = ( (0x10000-a4)*s1[i] +
// a4*s2[i] + 0x8000 ) >> 16 (arithmetic); returns the a4*s2[3] term only.
// ---------------------------------------------------------------------------

fn r627in_round16(p: i64) -> i32 {
    ((p + 0x8000) >> 16) as i32
}

fn model_506620(s1: [i16; 4], s2: [i16; 4], a4: u32) -> ([i16; 4], i32) {
    let w = a4 as i64;
    let inv = 0x10000 - w;
    let mut out = [0i16; 4];
    for i in 0..4 {
        out[i] = r627in_round16(inv * s1[i] as i64 + w * s2[i] as i64) as i16;
    }
    (out, r627in_round16(w * s2[3] as i64))
}

#[test]
fn r627in_506620_blend_round() {
    let m = meta("sub_506620");
    assert_eq!((m.ea, m.size), (0x00506620, 246));
    let s1 = [1000i16, -2000, 3000, -4000];
    let s2 = [-500i16, 700, -900, 1100];
    assert_eq!(model_506620(s1, s2, 0), (s1, 0));
    assert_eq!(model_506620(s1, s2, 0x10000), (s2, 1100));
    // half-up rounding at w=0x8000: +0.5 -> 1, -0.5 -> 0.
    assert_eq!(model_506620([0; 4], [1; 4], 0x8000), ([1; 4], 1));
    assert_eq!(model_506620([-1; 4], [0; 4], 0x8000), ([0; 4], 0));
    assert_eq!(model_506620([0; 4], [-1; 4], 0x8000), ([0; 4], 0));
    // general weighted sum with rounding: inv=0x4000, w=0xC000.
    let (o, r) = model_506620([4, 4, 4, 4], [8, 8, 8, 8], 0xC000);
    assert_eq!(o, [7, 7, 7, 7]);
    assert_eq!(r, 6);
    let (o, _) = model_506620([0x7FFF; 4], [0x7FFF; 4], 0x10000);
    assert_eq!(o, [0x7FFF; 4]);
}

// ---------------------------------------------------------------------------
// sub_46F960: if (byte[+0xB]&0x80)==0 && dword[+0x58]!=0:
// idx=[+0x74]; while *a2 > 1.0f/[+0x78] { ++idx; *a2 -= 1.0f/[+0x78] }
// idx %= [+0x58]; if wrap (old>new || old==n-1&&old!=new) && (b11&0x40):
//   b11&0x20 ? idx=n-1 : idx=0; if b11&0x10: byte[+8]|=0x80. return 0.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Default)]
struct S46F960 {
    b8: u8,
    b11: u8,
    n: i32,
    idx: i32,
    rate: f32,
}

fn model_46f960(s: &mut S46F960, a2: &mut f32) -> i32 {
    if s.b11 & 0x80 == 0 && s.n != 0 {
        let old = s.idx;
        let step = 1.0f32 / s.rate;
        while *a2 > step {
            s.idx = s.idx.wrapping_add(1);
            *a2 -= step;
        }
        s.idx %= s.n;
        if (old > s.idx || (s.n - 1 == old && old != s.idx)) && (s.b11 & 0x40) != 0 {
            if s.b11 & 0x20 != 0 {
                s.idx = s.n - 1;
            } else {
                s.idx = 0;
            }
            if s.b11 & 0x10 != 0 {
                s.b8 |= 0x80;
            }
        }
    }
    0
}

#[test]
fn r627in_46f960_advance_phase() {
    let m = meta("sub_46F960");
    assert_eq!((m.ea, m.size), (0x0046F960, 247));
    // rate 4.0 -> step 0.25 exactly; 1.0 -> 3 iterations, a2 ends at 0.25.
    let mut s = S46F960 {
        b8: 0,
        b11: 0,
        n: 5,
        idx: 1,
        rate: 4.0,
    };
    let mut a2 = 1.0f32;
    assert_eq!(model_46f960(&mut s, &mut a2), 0);
    assert_eq!(s.idx, 4);
    assert_eq!(a2, 0.25);
    // Wrap from last slot with b11=0x40 -> idx=0.
    let mut s = S46F960 {
        b8: 0,
        b11: 0x40,
        n: 5,
        idx: 4,
        rate: 4.0,
    };
    let mut a2 = 1.25f32;
    assert_eq!(model_46f960(&mut s, &mut a2), 0);
    assert_eq!(s.idx, 0);
    assert_eq!(a2, 0.25);
    assert_eq!(s.b8, 0);
    // b11=0x60 -> clamp to n-1; b11=0x70 also sets byte[+8]|=0x80.
    let mut s = S46F960 {
        b8: 0,
        b11: 0x60,
        n: 5,
        idx: 4,
        rate: 4.0,
    };
    let mut a2 = 1.25f32;
    model_46f960(&mut s, &mut a2);
    assert_eq!((s.idx, s.b8), (4, 0));
    let mut s = S46F960 {
        b8: 0,
        b11: 0x70,
        n: 5,
        idx: 4,
        rate: 4.0,
    };
    let mut a2 = 1.25f32;
    model_46f960(&mut s, &mut a2);
    assert_eq!((s.idx, s.b8), (4, 0x80));
    // bit 0x80 or n==0: no change at all.
    let mut s = S46F960 {
        b8: 0,
        b11: 0x80,
        n: 5,
        idx: 4,
        rate: 4.0,
    };
    let mut a2 = 1.25f32;
    model_46f960(&mut s, &mut a2);
    assert_eq!((s.idx, a2), (4, 1.25));
    let mut s = S46F960 {
        b8: 0,
        b11: 0x40,
        n: 0,
        idx: 4,
        rate: 4.0,
    };
    let mut a2 = 1.25f32;
    model_46f960(&mut s, &mut a2);
    assert_eq!((s.idx, a2), (4, 1.25));
}

// ---------------------------------------------------------------------------
// sub_4761B0: 5B3240=0; 7C4BF4=4; 475ED0(eax=[5B3694]); clear bit0 at
// [5B373C/5B3758/5B3774/5B3790]+8 (all four pointers == 0x68FF4C in dumps);
// if [676170]!=0: 451120(&7C4CE0,0,&v4), 451150(&v4[676174+13],0,&v3),
// 453090(&v3), 526480([5B2484+4*idx]), 452980(7C4B80,7C4CE0,676174) and if
// v7!=-1 && v7<3 -> 5265A0(eax=0x1c,edx=0); 452880(); return 0.
// ---------------------------------------------------------------------------

struct S4761B0 {
    g5b3240: u8,
    g7c4bf4: u32,
    g5b3694: u32,
    obj8: u8,
    g676170: u32,
    g676174: u32,
    g7c4ce0: u32,
    g7c4b80: u32,
    g5b2484: [u32; 8],
}

fn model_4761b0(s: &mut S4761B0, idx453090: u32, v7: i32, log: &mut Vec<String>) -> i32 {
    s.g5b3240 = 0;
    s.g7c4bf4 = 4;
    log.push(format!("475ed0({:#x})", s.g5b3694));
    s.obj8 &= !1;
    if s.g676170 != 0 {
        log.push(format!("451120({:#x},0)", s.g7c4ce0));
        log.push(format!("451150(+{},0)", s.g676174));
        log.push("453090".into());
        log.push(format!(
            "526480({:#x})",
            s.g5b2484[(idx453090 & 7) as usize]
        ));
        log.push(format!(
            "452980({:#x},{:#x},{})",
            s.g7c4b80, s.g7c4ce0, s.g676174
        ));
        if v7 != -1 && v7 < 3 {
            log.push("5265a0(0x1c,0)".into());
        }
    }
    log.push("452880".into());
    0
}

#[test]
fn r627in_4761b0_reset_and_load() {
    let m = meta("sub_4761B0");
    assert_eq!((m.ea, m.size), (0x004761B0, 247));
    // dump: 5B3240=0, 7C4BF4=0, 5B3694=0x68EDCC, four pointer globals=0x68FF4C,
    // 676170=0, 676174=0, 7C4CE0=1, 7C4B80=1 in 7/7 captures.
    let mut s = S4761B0 {
        g5b3240: 7,
        g7c4bf4: 0,
        g5b3694: 0x68EDCC,
        obj8: 0xFF,
        g676170: 0,
        g676174: 0,
        g7c4ce0: 1,
        g7c4b80: 1,
        g5b2484: [0; 8],
    };
    let mut log = Vec::new();
    assert_eq!(model_4761b0(&mut s, 0, 0, &mut log), 0);
    assert_eq!(s.g5b3240, 0);
    assert_eq!(s.g7c4bf4, 4);
    assert_eq!(s.obj8, 0xFE);
    assert_eq!(log, vec!["475ed0(0x68edcc)", "452880"]);

    let mut s = S4761B0 {
        g5b3240: 0,
        g7c4bf4: 0,
        g5b3694: 0x68EDCC,
        obj8: 0xFF,
        g676170: 1,
        g676174: 2,
        g7c4ce0: 1,
        g7c4b80: 1,
        g5b2484: [0xA, 0xB, 0xC, 0xD, 0, 0, 0, 0],
    };
    let mut log = Vec::new();
    model_4761b0(&mut s, 1, 2, &mut log);
    assert_eq!(log[0], "475ed0(0x68edcc)");
    assert_eq!(log[1], "451120(0x1,0)");
    assert_eq!(log[2], "451150(+2,0)");
    assert_eq!(log[4], "526480(0xb)");
    assert_eq!(log[5], "452980(0x1,0x1,2)");
    assert!(log.contains(&"5265a0(0x1c,0)".to_string()));
    assert_eq!(log.last().unwrap(), "452880");
    // v7 == 3 or -1 skips 5265A0.
    let mut log = Vec::new();
    model_4761b0(&mut s, 1, 3, &mut log);
    assert!(!log.contains(&"5265a0(0x1c,0)".to_string()));
    let mut log = Vec::new();
    model_4761b0(&mut s, 1, -1, &mut log);
    assert!(!log.contains(&"5265a0(0x1c,0)".to_string()));
}

// ---------------------------------------------------------------------------
// sub_5576B0: if [5C579C]!=0: EnterCS; v3=557650(a1); if v3>=0 call
// ([9EC390+32*v3]+0xC)(); LeaveCS. result=a1[8]; if [result+0x40]!=0 && v3<0:
// loop: v9=copy20(a2); v9[19]=0x3D; v7=[a1+0xC]->+0x54(v8,v9,0xAC) with
// eax=[a1+0x10]; if v7!=0 || v9[19]!=0: result=[a1+8]->+0x40(v8,v9,v7,0x3D,
// &v10); while v7!=0. return result.
// ---------------------------------------------------------------------------

fn model_5576b0(
    g5c579c: u32,
    lookup_ret: i32,
    handler: Option<u32>,
    a1_8: u32,
    res40: u32,
    vt54: &mut dyn FnMut(&mut [u8; 20]) -> u32,
    vt40: &mut dyn FnMut(u32, u8) -> u32,
    log: &mut Vec<String>,
) -> u32 {
    let mut v3 = -1i32;
    if g5c579c != 0 {
        log.push("entercs".into());
        v3 = lookup_ret;
        if v3 >= 0 {
            if let Some(h) = handler {
                log.push(format!("handler({h:#x})"));
            }
        }
        log.push("leavecs".into());
    }
    let mut result = a1_8;
    if res40 != 0 && v3 < 0 {
        loop {
            let mut v9 = [0u8; 20];
            v9[19] = 0x3D;
            let v7 = vt54(&mut v9);
            result = v7;
            if v7 != 0 || v9[19] != 0 {
                result = vt40(v7, v9[19]);
            }
            if v7 == 0 {
                break;
            }
        }
    }
    result
}

#[test]
fn r627in_5576b0_critsec_vtable_loop() {
    let m = meta("sub_5576B0");
    assert_eq!((m.ea, m.size), (0x005576B0, 247));
    // dump: 5C579C=0, 9EC390=0 in 7/7 captures -> v3 stays -1.
    let mut log = Vec::new();
    let r = model_5576b0(
        0,
        0,
        None,
        0x68FF4C,
        0,
        &mut |_| panic!(),
        &mut |_, _| panic!(),
        &mut log,
    );
    assert_eq!(r, 0x68FF4C);
    assert!(log.is_empty());

    // res40 != 0, v3<0: two vt54 iterations (1 then 0), vt40 runs both times.
    let mut log = Vec::new();
    let mut seq = vec![1u32, 0];
    let mut calls = 0;
    let r = model_5576b0(
        0,
        0,
        None,
        0x100,
        1,
        &mut |v9| {
            assert_eq!(v9[19], 0x3D);
            seq.remove(0)
        },
        &mut |v7, b| {
            calls += 1;
            assert_eq!(b, 0x3D);
            assert!(v7 == 0 || v7 == 1);
            0
        },
        &mut log,
    );
    assert_eq!(r, 0);
    assert_eq!(calls, 2);

    // Lock path: v3>=0 -> handler called, loop skipped even when res40!=0.
    let mut log = Vec::new();
    let r = model_5576b0(
        1,
        2,
        Some(0x9EC390),
        0x100,
        1,
        &mut |_| panic!("no loop when v3>=0"),
        &mut |_, _| panic!(),
        &mut log,
    );
    assert_eq!(r, 0x100);
    assert_eq!(log, vec!["entercs", "handler(0x9ec390)", "leavecs"]);
}

// ---------------------------------------------------------------------------
// sub_4E1030 / 4E0790 / 4E0A90 / 4E0B90 / 4E0E40: fill a 19-dword descriptor
// with (v6<<28) + immediates, then 4E0450(a1, &v5, v6!=0). 4E04D0 runs first
// and 4E0450 last; entries left zero here are that callee's state.
// 4E1030 additionally tests byte 7C3EC0[136*v6] for 0x20 (v5[5]=0x502) and
// 0x10 (v5[6]=0x402).
// ---------------------------------------------------------------------------

pub struct Table4E {
    pub name: &'static str,
    pub ea: u32,
    pub imm: [u32; 19],
}

pub const R627IN_4E_TABLES: [Table4E; 5] = [
    Table4E {
        name: "sub_4E1030",
        ea: 0x004E1030,
        imm: [
            0x80FF01, 0x7F0001, 0x17F0001, 0x180FF01, 0x302, 0, 0, 0, 0x102, 0x202, 2, 0, 0, 0, 0,
            0, 0, 0, 0,
        ],
    },
    Table4E {
        name: "sub_4E0790",
        ea: 0x004E0790,
        imm: [
            0x80FF01, 0x7F0001, 2, 0x102, 0x902, 0x202, 0x302, 0, 0x602, 0x503, 0x402, 0, 0x502,
            0x703, 0x303, 0, 0, 0, 0,
        ],
    },
    Table4E {
        name: "sub_4E0A90",
        ea: 0x004E0A90,
        imm: [
            0x80FF01, 0x7F0001, 2, 0x202, 0, 0x402, 0x502, 0, 0x302, 0x503, 0x102, 0x602, 0x103,
            0x703, 0x303, 0, 0, 0, 0,
        ],
    },
    Table4E {
        name: "sub_4E0B90",
        ea: 0x004E0B90,
        imm: [
            0x80FF01, 0x7F0001, 0x27F0001, 0x280FF01, 2, 0x102, 0x302, 0x202, 0x802, 0x402, 0x702,
            0x602, 0x502, 0, 0, 0, 0, 0, 0,
        ],
    },
    Table4E {
        name: "sub_4E0E40",
        ea: 0x004E0E40,
        imm: [
            0x80FF01, 0x7F0001, 2, 0x302, 0x202, 0x402, 0x702, 0, 0x502, 0x503, 0x102, 0x602, 0,
            0x703, 0x303, 0, 0, 0, 0,
        ],
    },
];

fn model_4e_table(t: &Table4E, v6: u32, flags_byte: u8) -> [u32; 19] {
    let mut out = [0xDEAD_BEEFu32; 19];
    let base = v6 << 28;
    for i in 0..19 {
        if t.imm[i] != 0 {
            out[i] = base + t.imm[i];
        }
    }
    if t.ea == 0x004E1030 {
        if flags_byte & 0x20 != 0 {
            out[5] = base + 0x502;
        }
        if flags_byte & 0x10 != 0 {
            out[6] = base + 0x402;
        }
    }
    out
}

#[test]
fn r627in_4e1030_conditional_table() {
    let m = meta("sub_4E1030");
    assert_eq!((m.ea, m.size), (0x004E1030, 248));
    // dump: first byte of 7C3EC0+136*v6 == 0xFF (v6=0), 0x00 (v6=1..3) x7.
    const FLAGS: [[u8; 4]; 7] = [[0xFF, 0, 0, 0]; 7];
    let t = &R627IN_4E_TABLES[0];
    for d in 0..7 {
        let out0 = model_4e_table(t, 0, FLAGS[d][0]);
        assert_eq!(out0[5], 0x502);
        assert_eq!(out0[6], 0x402);
        for v in 1..4u32 {
            let out = model_4e_table(t, v, FLAGS[d][v as usize]);
            assert_eq!(out[5], 0xDEAD_BEEF);
            assert_eq!(out[6], 0xDEAD_BEEF);
            assert_eq!(out[2], (v << 28) + 25100289);
            assert_eq!(out[3], (v << 28) + 25231105);
            assert_eq!(out[4], (v << 28) + 770);
            assert_eq!(out[8], (v << 28) + 258);
            assert_eq!(out[9], (v << 28) + 514);
            assert_eq!(out[10], (v << 28) + 2);
        }
    }
    assert_eq!(model_4e_table(t, 1, 0x20)[5], 0x1000_0502);
    assert_eq!(model_4e_table(t, 1, 0x10)[6], 0x1000_0402);
    assert_eq!(model_4e_table(t, 1, 0x00)[5], 0xDEAD_BEEF);
}

#[test]
fn r627in_4e0790_4e0e40_variant_tables() {
    let names = ["sub_4E0790", "sub_4E0A90", "sub_4E0B90", "sub_4E0E40"];
    let sizes = [250u16; 4];
    for i in 0..4 {
        let m = meta(names[i]);
        assert_eq!((m.ea, m.size), (R627IN_4E_TABLES[i + 1].ea, sizes[i]));
        let t = &R627IN_4E_TABLES[i + 1];
        assert_eq!(t.name, names[i]);
        for v in 0..4u32 {
            let out = model_4e_table(t, v, 0);
            let base = v << 28;
            for j in 0..19 {
                if t.imm[j] == 0 {
                    assert_eq!(out[j], 0xDEAD_BEEF, "{}[{}]", t.name, j);
                } else {
                    assert_eq!(out[j], base + t.imm[j]);
                }
            }
            // shared prefix of all five descriptors
            assert_eq!(out[0], base + 0x80FF01);
            assert_eq!(out[1], base + 0x7F0001);
        }
    }
    assert_eq!(0x27F0001, 41877505);
    assert_eq!(0x280FF01, 42008321);
    assert_eq!(0x902, 2306);
    assert_eq!(0x802, 2050);
    assert_eq!(0x702, 1794);
    assert_eq!(0x703, 1795);
    assert_eq!(0x503, 1283);
    assert_eq!(0x303, 771);
    assert_eq!(0x103, 259);
}

// ---------------------------------------------------------------------------
// sub_47D140: if [7C3C4C]>=[68C63C] reset 7C3C4C=0; 68C5F8=530080(0x21C);
// if 68C63C<=1: 68C624/28/2C = 530080(0x223/0x224/0x2FD), ebx=3; else
// 68C624=47C720(), 68C628/2C/30=530080(0x223/0x224/0x2FD), ebx=4;
// 481A00(eax=1,ebx,edx=&68C5F8,ecx=&68C624, stack [0,1,0,0x47CD70]); return 0.
// ---------------------------------------------------------------------------

fn model_47d140(g7c3c4c: &mut u32, g68c63c: u32, log: &mut Vec<String>) -> u32 {
    if *g7c3c4c >= g68c63c {
        *g7c3c4c = 0;
    }
    log.push("530080(0x21c)->68c5f8".into());
    let n;
    if g68c63c <= 1 {
        log.push("530080(0x223)->68c624".into());
        log.push("530080(0x224)->68c628".into());
        log.push("530080(0x2fd)->68c62c".into());
        n = 3;
    } else {
        log.push("47c720->68c624".into());
        log.push("530080(0x223)->68c628".into());
        log.push("530080(0x224)->68c62c".into());
        log.push("530080(0x2fd)->68c630".into());
        n = 4;
    }
    log.push(format!(
        "481a00(eax=1,ebx={n},edx=68c5f8,ecx=68c624,[0,1,0,0x47cd70])"
    ));
    0
}

#[test]
fn r627in_47d140_alloc_count() {
    let m = meta("sub_47D140");
    assert_eq!((m.ea, m.size), (0x0047D140, 250));
    // dump: 7C3C4C=0, 68C63C=0 in 7/7 captures -> <=1 branch (3 allocations).
    let mut g = 0u32;
    let mut log = Vec::new();
    assert_eq!(model_47d140(&mut g, 0, &mut log), 0);
    assert_eq!(g, 0);
    assert_eq!(log.len(), 5);
    assert_eq!(log[3], "530080(0x2fd)->68c62c");
    assert_eq!(
        log[4],
        "481a00(eax=1,ebx=3,edx=68c5f8,ecx=68c624,[0,1,0,0x47cd70])"
    );

    let mut g = 0u32;
    let mut log = Vec::new();
    model_47d140(&mut g, 2, &mut log);
    assert_eq!(log.len(), 6);
    assert_eq!(log[0], "530080(0x21c)->68c5f8");
    assert_eq!(log[1], "47c720->68c624");
    assert_eq!(log[4], "530080(0x2fd)->68c630");
    assert!(log[5].contains("ebx=4"));

    // Cursor reset happens only when 7C3C4C >= 68C63C.
    let mut g = 5u32;
    model_47d140(&mut g, 2, &mut Vec::new());
    assert_eq!(g, 0);
    let mut g = 1u32;
    model_47d140(&mut g, 2, &mut Vec::new());
    assert_eq!(g, 1);
    let mut g = 3u32;
    model_47d140(&mut g, 3, &mut Vec::new());
    assert_eq!(g, 0);
}

// ---------------------------------------------------------------------------
// sub_55EFE0: r=55E8F0([9EEB68]+0x40,this); if r==0 { 9EEB88=0x80000002;
// 9EEB68=0; return r; } 9EEB88=55E7F0([9EEB68]+0x6C==0); if ==0 {
// 9EEB88=2; v3 = ([+0x6C]==0 || 55EDD0([+0x6C])!=0) ? 1 : 0; [+0x38]=v3;
// 9EEB84=0; delay(5C5ED0); while [+0x38]!=0 { GetMessageA ? Translate +
// Dispatch : 546790(1) } 55EFB0(); } return 55E6C0().
// ---------------------------------------------------------------------------

struct S55EFE0 {
    entry: u32,
    g9eeb88: i32,
    g9eeb84: u32,
    f40: u32,
    f6c: u32,
    f38: u32,
}

fn model_55efe0(
    s: &mut S55EFE0,
    f55e8f0: &mut dyn FnMut(u32) -> u32,
    f55e7f0: &mut dyn FnMut(bool) -> u32,
    f55edd0: &mut dyn FnMut(u32) -> u32,
    delay: &mut dyn FnMut(u32),
    getmsg: &mut dyn FnMut(&mut S55EFE0) -> bool,
    dispatch: &mut dyn FnMut(&mut S55EFE0),
    f546790: &mut dyn FnMut(u32),
    f55efb0: &mut dyn FnMut(),
    f55e6c0: &mut dyn FnMut() -> u32,
    log: &mut Vec<&'static str>,
) -> u32 {
    let r = f55e8f0(s.f40);
    if r == 0 {
        s.g9eeb88 = -2147483646;
        s.entry = 0;
        return r;
    }
    s.g9eeb88 = f55e7f0(s.f6c == 0) as i32;
    if s.g9eeb88 == 0 {
        s.g9eeb88 = 2;
        let v3 = if s.f6c == 0 || f55edd0(s.f6c) != 0 {
            1
        } else {
            0
        };
        s.f38 = v3;
        s.g9eeb84 = 0;
        delay(0);
        log.push("delay");
        while s.f38 != 0 {
            if getmsg(s) {
                dispatch(s);
                log.push("dispatch");
            } else {
                f546790(1);
                log.push("546790");
            }
        }
        f55efb0();
        log.push("55efb0");
    }
    f55e6c0()
}

#[test]
fn r627in_55efe0_message_loop() {
    let m = meta("sub_55EFE0");
    assert_eq!((m.ea, m.size), (0x0055EFE0, 251));
    // dump: 9EEB68=0, 9EEB88=0, 9EEB84=0, 5C5ED0=0 in 7/7 captures.
    // With entry==0 the retail [entry+0x40] read is a null dereference, so the
    // captured process never reaches the body; the model is driven synthetically.
    let mut s = S55EFE0 {
        entry: 0,
        g9eeb88: 0,
        g9eeb84: 0,
        f40: 0,
        f6c: 0,
        f38: 0,
    };
    let mut log = Vec::new();
    let r = model_55efe0(
        &mut s,
        &mut |_| 0,
        &mut |_| panic!("not reached"),
        &mut |_| panic!("not reached"),
        &mut |_| panic!("not reached"),
        &mut |_| panic!("not reached"),
        &mut |_| panic!("not reached"),
        &mut |_| panic!("not reached"),
        &mut || panic!("not reached"),
        &mut || panic!("not reached"),
        &mut log,
    );
    assert_eq!(r, 0);
    assert_eq!(s.g9eeb88, -2147483646);
    assert_eq!(s.entry, 0);
    assert!(log.is_empty());

    // success, f55e7f0 -> 0, entry6c==0 -> v3=1, one message dispatch ends it.
    let mut s = S55EFE0 {
        entry: 0x100,
        g9eeb88: 0,
        g9eeb84: 9,
        f40: 0x40,
        f6c: 0,
        f38: 0,
    };
    let mut log = Vec::new();
    let mut n = 0;
    let r = model_55efe0(
        &mut s,
        &mut |a| {
            assert_eq!(a, 0x40);
            1
        },
        &mut |b| {
            assert!(b);
            0
        },
        &mut |_| panic!("short-circuit"),
        &mut |d| assert_eq!(d, 0),
        &mut |s| {
            n += 1;
            s.f38 = 0;
            true
        },
        &mut |s| assert_eq!(s.f38, 0),
        &mut |_| panic!(),
        &mut || {},
        &mut || 7,
        &mut log,
    );
    assert_eq!(r, 7);
    assert_eq!(n, 1);
    assert_eq!(s.g9eeb88, 2);
    assert_eq!(s.g9eeb84, 0);
    assert_eq!(log, vec!["delay", "dispatch", "55efb0"]);

    // entry6c!=0 and 55EDD0 returns 0 -> v3=0, loop skipped, 55EFB0 still runs.
    let mut s = S55EFE0 {
        entry: 0x100,
        g9eeb88: 0,
        g9eeb84: 9,
        f40: 0x40,
        f6c: 5,
        f38: 0,
    };
    let mut log = Vec::new();
    let r = model_55efe0(
        &mut s,
        &mut |_| 1,
        &mut |b| {
            assert!(!b);
            0
        },
        &mut |a| {
            assert_eq!(a, 5);
            0
        },
        &mut |_| {},
        &mut |_| panic!("no loop"),
        &mut |_| panic!("no loop"),
        &mut |_| panic!("no loop"),
        &mut || {},
        &mut || 3,
        &mut log,
    );
    assert_eq!(r, 3);
    assert_eq!(s.f38, 0);
    assert_eq!(log, vec!["delay", "55efb0"]);

    // 55E7F0 != 0 -> skip the inner block entirely, still return 55E6C0().
    let mut s = S55EFE0 {
        entry: 0x100,
        g9eeb88: 0,
        g9eeb84: 9,
        f40: 0x40,
        f6c: 0,
        f38: 0,
    };
    let mut log = Vec::new();
    let r = model_55efe0(
        &mut s,
        &mut |_| 1,
        &mut |_| 4,
        &mut |_| panic!(),
        &mut |_| panic!(),
        &mut |_| panic!(),
        &mut |_| panic!(),
        &mut |_| panic!(),
        &mut || panic!(),
        &mut || 11,
        &mut log,
    );
    assert_eq!(r, 11);
    assert_eq!(s.g9eeb88, 4);
    assert!(log.is_empty());

    // GetMessageA false -> 546790(1) and the loop can still terminate.
    let mut s = S55EFE0 {
        entry: 0x100,
        g9eeb88: 0,
        g9eeb84: 0,
        f40: 0x40,
        f6c: 0,
        f38: 0,
    };
    let mut log = Vec::new();
    let r = model_55efe0(
        &mut s,
        &mut |_| 1,
        &mut |_| 0,
        &mut |_| 0,
        &mut |_| {},
        &mut |s| {
            s.f38 = 0;
            false
        },
        &mut |_| panic!(),
        &mut |a| assert_eq!(a, 1),
        &mut || {},
        &mut || 5,
        &mut log,
    );
    assert_eq!(r, 5);
    assert_eq!(log, vec!["delay", "546790", "55efb0"]);
}

// ---------------------------------------------------------------------------
// sub_4651A0: 464BB0(&v5,&v8); v6=464BF0(&v5,v8); v9=v6[3]; v10=4530B0(&v5)
// (-1 -> 0); for i in 1..v9 (signed compare): word[5B26DC+2i]=i+697,
// word[5B26F2+2i]=(i-1<v10); terminator at the loop variable i=max(v9,1):
// both 0; if 453090(v6)==1
// write word[5B26DE]=0 (edx was zeroed at 0x46523B and 453090 does not touch
// edx); word[5B2778+0x76]=0; 465110(0,-1,0); 464C40([5B2740],-1,0); return 0.
// 5B26DE == 5B26DC[1] (the i=1 slot written by the loop).  v10 raw -1 is the
// only value mapped to 0; the 453090(v6)==1 branch zeroes that same slot.
// Round652 c1 oracle: 7/7 dump own 252 B + own memory, six callee boundary
// stubs, 76 scenarios (v9/v10_raw/mode/v8 injected) -> 532 runs,
// docs/data/round652_c1_4651a0_probe.json.
// ---------------------------------------------------------------------------

fn model_4651a0(
    v9: u32,
    v10: i32,
    mode: i32,
    words: &mut [u16; 16],
    flags: &mut [u16; 16],
    log: &mut Vec<String>,
) -> u32 {
    let mut i = 1u32;
    while (i as i32) < (v9 as i32) {
        words[i as usize] = (i + 697) as u16;
        flags[i as usize] = ((i as i32 - 1) < v10) as u16;
        i += 1;
    }
    // The terminator uses the loop variable i *after* the loop: i starts at 1
    // and is only incremented by the body, so for v9 in {0, 1} it is still 1
    // (0x465238 reads [ebp-0x14], not v9).  For v9 >= 2 it is exactly v9.
    let term = v9.max(1) as usize;
    words[term] = 0;
    flags[term] = 0;
    log.push("[5b2778+0x76]=0".into());
    log.push("465110(0,-1,0)".into());
    log.push("464c40(0x6c11b4,-1,0)".into());
    // 0x46525D `mov word ptr [0x5B26DE], dx` stores ZERO: edx was cleared at
    // 0x46523B (`xor edx,edx`) and 453090 (0x453090) only modifies eax, so
    // dx is still 0 when the `if (453090(v6) == 1)` store executes.  The
    // decompiler's `word_5B26DE = v2` has no assigned v2 and is wrong.
    if mode == 1 {
        words[1] = 0;
    }
    0
}

#[test]
fn r627in_4651a0_build_menu_table() {
    let m = meta("sub_4651A0");
    assert_eq!((m.ea, m.size), (0x004651A0, 252));
    // dump: 5B26DC = [376,698,0,..], 5B26F2 = [1,0,..], 5B26DE=698,
    // 5B2778=0x6C109C, 5B2740=0x6C11B4 in 7/7 captures.
    // Round651 b1: these equal nfs4.exe .data's static initial image, so they
    // are only a snapshot-consistency check, NOT proof that a call happened.
    // This is the state produced by v9=2, v10=0, mode=0 from prior [376]/[1].
    let mut words = [0u16; 16];
    let mut flags = [0u16; 16];
    words[0] = 376;
    flags[0] = 1;
    let mut log = Vec::new();
    assert_eq!(model_4651a0(2, 0, 0, &mut words, &mut flags, &mut log), 0);
    assert_eq!(&words[..3], &[376, 698, 0]);
    assert_eq!(&flags[..3], &[1, 0, 0]);
    assert_eq!(words[1], 698); // 5B26DE
    assert_eq!(
        log,
        vec!["[5b2778+0x76]=0", "465110(0,-1,0)", "464c40(0x6c11b4,-1,0)"]
    );

    // i-1 < v10 marks the first v10 entries; the loop always ends with 0.
    let mut words = [0u16; 16];
    let mut flags = [0u16; 16];
    model_4651a0(5, 3, 0, &mut words, &mut flags, &mut Vec::new());
    assert_eq!(&words[1..6], &[698, 699, 700, 701, 0]);
    assert_eq!(&flags[1..6], &[1, 1, 1, 0, 0]);
    // v9==1 writes only the terminator at index 1.
    let mut words = [9u16; 16];
    let mut flags = [9u16; 16];
    model_4651a0(1, 7, 0, &mut words, &mut flags, &mut Vec::new());
    assert_eq!(words[1], 0);
    assert_eq!(flags[1], 0);
    assert_eq!(words[0], 9);
    // v9==0: the loop is skipped with i still 1, so the terminator lands at 1
    // (not 0) -- 0x465238 loads [ebp-0x14].
    let mut words = [9u16; 16];
    let mut flags = [9u16; 16];
    model_4651a0(0, 7, 0, &mut words, &mut flags, &mut Vec::new());
    assert_eq!(words[0], 9);
    assert_eq!(words[1], 0);
    assert_eq!(flags[0], 9);
    assert_eq!(flags[1], 0);

    // Round652 c1: 453090(v6)==1 takes the 0x46525D store, which writes the
    // zero dx (NOT a copy of v2) into 5B26DE == words[1]; flags are untouched.
    let mut words = [0u16; 16];
    let mut flags = [0u16; 16];
    model_4651a0(5, 3, 1, &mut words, &mut flags, &mut Vec::new());
    assert_eq!(&words[..6], &[0, 0, 699, 700, 701, 0]);
    assert_eq!(&flags[1..6], &[1, 1, 1, 0, 0]);
    // only the exact value 1 selects the store (mode 0 / 2 do nothing).
    let mut words = [0u16; 16];
    let mut flags = [0u16; 16];
    model_4651a0(5, 3, 2, &mut words, &mut flags, &mut Vec::new());
    assert_eq!(words[1], 698);
}

/// Round 652 c1: full-body dump-code observed-state oracle for `sub_4651A0`.
///
/// `docs/data/round652_c1_4651a0_probe.json` is produced by
/// `build/recon/round652/oracle_4651a0_round652.py`: for each of the seven
/// dumps its own 252 bytes at 0x004651A0 run on that dump's own memory
/// (Unicorn, FPCW=0x027F).  All six callees are boundary stubs that record
/// their usercall arguments and return scenario values:
///   464BB0(eax=&v5, edx=&v8) -> writes v8, returns v8
///   464BF0(eax=&v5, edx=v8)  -> returns a scratch v6 with [3]=v9, [1]=mode
///   4530B0(eax=&v5)          -> raw v10 (-1 means "no selection")
///   453090(eax=&v6)          -> real 4-byte body, returns *(v6+4) = mode
///   465110(0,-1,0)           -> returns 0 and preserves edx/ebx
///   464C40([5B2740],-1,0)    -> returns 0
/// The dump's own 5B26DC / 5B26F2 / 5B2778 / 5B2740 are the pre-image;
/// 5B2778+0x76 is pre-seeded to 0x1357 in private memory to observe the store.
/// 76 scenarios = 7 dumps x {v9 in 0,1,2,5,10} x {v10_raw in -2,-1,0,1,3,7,100}
/// x {mode 0,1}, plus v8-propagation and mode=2 cases = 532 runs.
/// Scope note: the snapshot-state chain (real 464BB0/464BF0 on the current
/// Tiers CDB) gives v9=0 and would zero 5B26DC[1]; so the [376,698] snapshot
/// is the static initial image, and this oracle is an equivalence test of the
/// whole 252-byte body over injected boundary values, not live-entry proof.
#[test]
fn r652_c1_4651a0_full_body_dump_code_oracle() {
    let probe: serde_json::Value = serde_json::from_str(include_str!(
        "../../../docs/data/round652_c1_4651a0_probe.json"
    ))
    .expect("probe json");
    let dumps = probe["dumps"].as_array().unwrap();
    assert_eq!(dumps.len(), 7);
    let scenarios = probe["scenarios"].as_array().unwrap();
    assert_eq!(scenarios.len(), 76);
    assert_eq!(probe["summary"]["runs"].as_u64().unwrap(), 532);
    assert_eq!(probe["summary"]["bad"].as_u64().unwrap(), 0);
    let mut runs = 0usize;
    let mut loop_runs = 0usize;
    let mut zeroed_de = 0usize;
    for dn in dumps {
        let name = dn.as_str().unwrap();
        let view = &probe["views"][name];
        assert_eq!(view["p5b2778"].as_u64().unwrap(), 0x6c109c);
        assert_eq!(view["p5b2740"].as_u64().unwrap(), 0x6c11b4);
        let dc0: Vec<u16> = view["dc"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_u64().unwrap() as u16)
            .collect();
        let f20: Vec<u16> = view["f2"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_u64().unwrap() as u16)
            .collect();
        assert_eq!(dc0.len(), 11);
        assert_eq!(f20.len(), 11);
        assert_eq!(&dc0[..2], &[376, 698]);
        assert_eq!(&f20[..2], &[1, 0]);
        let rows = probe["results"][name].as_object().unwrap();
        assert_eq!(rows.len(), scenarios.len());
        for s in scenarios {
            let sid = s["id"].as_str().unwrap();
            let row = &rows[sid];
            let v9 = s["v9"].as_u64().unwrap() as u32;
            let v10_raw = s["v10_raw"].as_i64().unwrap() as i32;
            let mode = s["mode"].as_i64().unwrap() as i32;
            let v8 = s["v8"].as_u64().unwrap() as u32;
            let v10 = if v10_raw == -1 { 0 } else { v10_raw };
            assert_eq!(
                row["v10_norm"].as_i64().unwrap() as i32,
                v10,
                "{name}/{sid}"
            );
            let mut words = [0u16; 16];
            let mut flags = [0u16; 16];
            words[..11].copy_from_slice(&dc0);
            flags[..11].copy_from_slice(&f20);
            let mut log = Vec::new();
            let ret = model_4651a0(v9, v10, mode, &mut words, &mut flags, &mut log);
            assert_eq!(ret, 0, "{name}/{sid}");
            let exp_dc: Vec<u16> = row["dc"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| x.as_u64().unwrap() as u16)
                .collect();
            let exp_f2: Vec<u16> = row["f2"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| x.as_u64().unwrap() as u16)
                .collect();
            assert_eq!(&words[..11], exp_dc.as_slice(), "{name}/{sid}");
            assert_eq!(&flags[..11], exp_f2.as_slice(), "{name}/{sid}");
            assert_eq!(row["w76"].as_u64().unwrap(), 0, "{name}/{sid}");
            assert_eq!(
                row["w2740"].as_u64().unwrap(),
                view["p5b2740"].as_u64().unwrap(),
                "{name}/{sid}"
            );
            let calls = row["calls"].as_array().unwrap();
            assert_eq!(calls.len(), 6, "{name}/{sid}");
            for (k, a) in [
                0x464bb0u64,
                0x464bf0,
                0x4530b0,
                0x453090,
                0x465110,
                0x464c40,
            ]
            .iter()
            .enumerate()
            {
                assert_eq!(calls[k][0].as_u64().unwrap(), *a, "{name}/{sid}");
            }
            // 464BB0 / 464BF0 / 4530B0 all receive the same &v5 (the 0x22CC-byte
            // local frame); 464BF0's edx is the v8 written by 464BB0.
            let p_v5 = calls[0][1].as_u64().unwrap();
            assert_ne!(p_v5, 0);
            assert_ne!(calls[0][2].as_u64().unwrap(), p_v5);
            assert_eq!(calls[1][1].as_u64().unwrap(), p_v5);
            assert_eq!(calls[2][1].as_u64().unwrap(), p_v5);
            assert_eq!(calls[1][2].as_u64().unwrap(), v8 as u64);
            // 453090 receives the scratch v6; 465110 gets (0,-1,0).
            assert_eq!(calls[3][1].as_u64().unwrap(), 0x1002a000);
            assert_eq!(calls[4][1].as_u64().unwrap(), 0);
            assert_eq!(calls[4][2].as_u64().unwrap(), 0xffffffff);
            assert_eq!(calls[4][4].as_u64().unwrap(), 0);
            // 464C40 receives [5B2740] in eax, -1 in edx (restored by the
            // 465110 epilogue `pop edx`), and 0 in ebx.
            assert_eq!(
                calls[5][1].as_u64().unwrap(),
                view["p5b2740"].as_u64().unwrap()
            );
            assert_eq!(calls[5][2].as_u64().unwrap(), 0xffffffff);
            assert_eq!(calls[5][4].as_u64().unwrap(), 0);
            if v9 > 1 {
                loop_runs += 1;
                if mode == 1 {
                    zeroed_de += 1;
                }
            }
            runs += 1;
        }
    }
    assert_eq!(runs, 532);
    assert_eq!(loop_runs, 47 * 7);
    assert_eq!(zeroed_de, 21 * 7);
}

// ---------------------------------------------------------------------------
// sub_587D70: if total!=0: 5663E4(handle,total,a1); total=0. while a2>0:
// if pos>=size: v11=566348(handle,&v13,a1); buf=v11; if v11==0: if total!=0
// memset(a3,0,a2<<byte[+0x15]); return total; pos=0; size=v13[0].
// v8=min(size-pos,a2); if byte[+0x16]: 565A20(v8<<byte[+0x17], buf+(pos<<
// byte[+0x14]), a3) else 5659A0(...); a2-=v8; total+=v8; pos+=v8;
// a3 += v8<<byte[+0x15]. return total.
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct S587D70 {
    buf: Vec<u8>,
    size: u32,
    pos: u32,
    handle: u32,
    total: u32,
    src_shift: u8,
    unit_shift: u8,
    dst_shift: u8,
    signed: bool,
}

fn model_587d70(
    s: &mut S587D70,
    mut a2: u32,
    refill: &mut dyn FnMut(&mut S587D70) -> (bool, u32),
    log: &mut Vec<String>,
) -> u32 {
    if s.total != 0 {
        log.push(format!("5663e4({:#x},{})", s.handle, s.total));
        s.total = 0;
    }
    while a2 > 0 {
        if s.pos >= s.size {
            let (ok, new_size) = refill(s);
            if !ok {
                if s.total != 0 {
                    log.push(format!("memset0({})", a2 << s.unit_shift));
                }
                return s.total;
            }
            s.pos = 0;
            s.size = new_size;
        }
        let mut v8 = s.size - s.pos;
        if a2 < v8 {
            v8 = a2;
        }
        let src_start = (s.pos << s.src_shift) as usize;
        let len = v8 << s.dst_shift;
        log.push(format!(
            "{} len={} src={}",
            if s.signed { "565a20" } else { "5659a0" },
            len,
            src_start
        ));
        a2 -= v8;
        s.total += v8;
        s.pos += v8;
    }
    s.total
}

#[test]
fn r627in_587d70_typed_stream_copy() {
    let m = meta("sub_587D70");
    assert_eq!((m.ea, m.size), (0x00587D70, 253));
    let base = S587D70 {
        buf: (0..12).collect(),
        size: 3,
        pos: 0,
        handle: 0x55,
        total: 0,
        src_shift: 2,
        unit_shift: 2,
        dst_shift: 2,
        signed: true,
    };
    // 3 units copied, then EOF with total!=0 -> zero-fill the 1 remaining unit.
    let mut s = S587D70 {
        buf: base.buf.clone(),
        ..base.clone()
    };
    let mut log = Vec::new();
    let r = model_587d70(&mut s, 4, &mut |_| (false, 0), &mut log);
    assert_eq!(r, 3);
    assert_eq!(s.total, 3);
    assert_eq!(s.pos, 3);
    assert_eq!(log, vec!["565a20 len=12 src=0", "memset0(4)"]);

    // signed flag false selects 5659A0; a refill that resets size to 2 units.
    let mut s = S587D70 {
        signed: false,
        size: 0,
        ..base.clone()
    };
    let mut log = Vec::new();
    let mut calls = 0;
    let r = model_587d70(
        &mut s,
        2,
        &mut |s| {
            calls += 1;
            s.buf = (100..108).collect();
            (true, 2)
        },
        &mut log,
    );
    assert_eq!(r, 2);
    assert_eq!(calls, 1);
    assert_eq!(log, vec!["5659a0 len=8 src=0"]);

    // total flush at entry: 5663E4(handle,total) then total=0; a2==0 returns 0.
    let mut s = S587D70 {
        total: 2,
        ..base.clone()
    };
    let mut log = Vec::new();
    assert_eq!(model_587d70(&mut s, 0, &mut |_| panic!(), &mut log), 0);
    assert_eq!(log, vec!["5663e4(0x55,2)"]);
    assert_eq!(s.total, 0);

    // EOF with total==0 does not zero-fill.
    let mut s = S587D70 {
        size: 0,
        ..base.clone()
    };
    let mut log = Vec::new();
    assert_eq!(model_587d70(&mut s, 2, &mut |_| (false, 0), &mut log), 0);
    assert!(log.is_empty());
}

// ---------------------------------------------------------------------------
// sub_513F70: 7C4BEC=0; 82651C=2; 4FB9C0(2); lookups by name:
// escape/create/select/delete -> [node+0x84] = 514230/514280/514450/514340;
// personalist -> [node+0xAC]=0x8526B0, [+0xA4]=0x514C90, [+0xA8]=0x514450;
// 4E55E0(0x8526B0); return 0.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Node513 {
    h84: u32,
    ac: u32,
    a4: u32,
    a8: u32,
}

fn model_513f70(
    nodes: &mut [Option<Node513>; 5],
    g7c4bec: &mut u32,
    g82651c: &mut u32,
    log: &mut Vec<String>,
) -> u32 {
    *g7c4bec = 0;
    *g82651c = 2;
    log.push("4fb9c0(2)".into());
    let handlers = [0x514230u32, 0x514280, 0x514450, 0x514340];
    for i in 0..4 {
        if let Some(n) = nodes[i].as_mut() {
            n.h84 = handlers[i];
        }
    }
    if let Some(n) = nodes[4].as_mut() {
        n.ac = 0x8526B0;
        n.a4 = 0x514C90;
        n.a8 = 0x514450;
    }
    log.push("4e55e0(0x8526b0)".into());
    0
}

#[test]
fn r627in_513f70_bind_handlers() {
    let m = meta("sub_513F70");
    assert_eq!((m.ea, m.size), (0x00513F70, 254));
    // dump: 7C4BEC=0 x7, 82651C=0 x7 (written to 2), 8526B0 32 bytes = 0 x7;
    // strings at 0x59E597..: "escape","create","select","delete","personalist".
    let mut g7c4bec = 9u32;
    let mut g82651c = 9u32;
    let mut nodes = [Some(Node513::default()); 5];
    let mut log = Vec::new();
    assert_eq!(
        model_513f70(&mut nodes, &mut g7c4bec, &mut g82651c, &mut log),
        0
    );
    assert_eq!((g7c4bec, g82651c), (0, 2));
    assert_eq!(nodes[0].unwrap().h84, 0x514230);
    assert_eq!(nodes[1].unwrap().h84, 0x514280);
    assert_eq!(nodes[2].unwrap().h84, 0x514450);
    assert_eq!(nodes[3].unwrap().h84, 0x514340);
    assert_eq!(
        nodes[4].unwrap(),
        Node513 {
            h84: 0,
            ac: 0x8526B0,
            a4: 0x514C90,
            a8: 0x514450
        }
    );
    assert_eq!(log, vec!["4fb9c0(2)", "4e55e0(0x8526b0)"]);

    // Null lookups skip the writes but 4E55E0 still runs.
    let mut nodes = [None; 5];
    let mut log = Vec::new();
    model_513f70(&mut nodes, &mut g7c4bec, &mut g82651c, &mut log);
    assert_eq!(nodes, [None; 5]);
    assert_eq!(log, vec!["4fb9c0(2)", "4e55e0(0x8526b0)"]);
}

// ---------------------------------------------------------------------------
// sub_4799A0: if a1==0 return 0. 68C3F4=0; cancel node [+0x48]=0x479820;
// 4E0330([7C4BEC],0x68C344,0x98); 548660(); CTRL1_FORCEFEED: if
// ([7C3E88]&8)==0 set bit0 at +8; CTRL1_DEADZONE: if [7C3E88]==0 set bit0;
// CTRL1_AUDIOFEED: [7C4BEC]==1 ? set : clear bit0; reset node [+0x84]=0x4798D0;
// return 0.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Node4799 {
    b8: u8,
    h84: u32,
    h48: u32,
}

fn model_4799a0(
    a1: u32,
    nodes: &mut [Option<Node4799>; 5],
    g7c3e88: u32,
    g7c4bec: u32,
    g68c3f4: &mut u32,
    log: &mut Vec<String>,
) -> u32 {
    if a1 == 0 {
        return 0;
    }
    *g68c3f4 = 0;
    if let Some(n) = nodes[0].as_mut() {
        n.h48 = 0x479820;
    }
    log.push(format!("4e0330({},{:#x},0x98)", g7c4bec, 0x68C344));
    log.push("548660".into());
    if g7c3e88 & 8 == 0 {
        if let Some(n) = nodes[1].as_mut() {
            n.b8 |= 1;
        }
    }
    if g7c3e88 == 0 {
        if let Some(n) = nodes[2].as_mut() {
            n.b8 |= 1;
        }
    }
    if let Some(n) = nodes[3].as_mut() {
        if g7c4bec == 1 {
            n.b8 |= 1;
        } else {
            n.b8 &= !1;
        }
    }
    if let Some(n) = nodes[4].as_mut() {
        n.h84 = 0x4798D0;
    }
    0
}

#[test]
fn r627in_4799a0_bind_control_options() {
    let m = meta("sub_4799A0");
    assert_eq!((m.ea, m.size), (0x004799A0, 255));
    // dump: 68C3F4=0, 7C3E88=1, 7C4BEC=0 in 7/7 captures; strings at 0x594797..
    // "cancel","CTRL1_FORCEFEED","CTRL1_DEADZONE","CTRL1_AUDIOFEED","reset".
    let mut g68c3f4 = 5u32;
    let mut nodes = [Some(Node4799 {
        b8: 0,
        h84: 0,
        h48: 0,
    }); 5];
    nodes[3].as_mut().unwrap().b8 = 1;
    let mut log = Vec::new();
    assert_eq!(model_4799a0(1, &mut nodes, 1, 0, &mut g68c3f4, &mut log), 0);
    assert_eq!(g68c3f4, 0);
    assert_eq!(nodes[0].unwrap().h48, 0x479820);
    assert_eq!(nodes[1].unwrap().b8 & 1, 1); // 1 & 8 == 0 -> set
    assert_eq!(nodes[2].unwrap().b8 & 1, 0); // 1 != 0 -> untouched
    assert_eq!(nodes[3].unwrap().b8 & 1, 0); // 7C4BEC != 1 -> clear
    assert_eq!(nodes[4].unwrap().h84, 0x4798D0);
    assert_eq!(log, vec!["4e0330(0,0x68c344,0x98)", "548660"]);

    // 7C3E88==0 sets DEADZONE too; 7C4BEC==1 sets AUDIOFEED.
    let mut g68c3f4 = 5u32;
    let mut nodes = [Some(Node4799::default()); 5];
    model_4799a0(1, &mut nodes, 0, 1, &mut g68c3f4, &mut Vec::new());
    assert_eq!(nodes[2].unwrap().b8 & 1, 1);
    assert_eq!(nodes[3].unwrap().b8 & 1, 1);
    // a1==0 returns 0 before touching anything.
    let mut g68c3f4 = 5u32;
    let mut nodes = [Some(Node4799::default()); 5];
    assert_eq!(
        model_4799a0(0, &mut nodes, 0, 0, &mut g68c3f4, &mut Vec::new()),
        0
    );
    assert_eq!(g68c3f4, 5);
    assert_eq!(nodes[0].unwrap().h48, 0);
    assert_eq!(nodes[4].unwrap().h84, 0);
}

// ---------------------------------------------------------------------------
// sub_493FB0: if a2==0 && [a1+0x78]!=0: word[+0x1A]=word[+0x1C]=100.
// if (byte[a1+8]&0x80)==0: v = ((byte[a1+8]&1) || 490430()!=0) ? 0x66 : 0xFF;
// word[+0x58]==1 -> 5061F0(a1,a2,ebx=v); ==2 -> 45F990(a1,a2,ebx=v);
// if word[+0x68]==0 || word[*[+0x7C]]!=0 || dword[*[+0x84]]!=0:
//   4915B0([a1+0x78], a2, v, 0.99998474f32, 0.000015259022f32, a2);
// 490100(); return 0.
// ---------------------------------------------------------------------------

struct S493FB0 {
    b8: u8,
    w58: u16,
    w68: u16,
    p7c_word: u16,
    p84_dword: u32,
    has_p78: bool,
    p78_1a: u16,
    p78_1c: u16,
}

fn model_493fb0(s: &mut S493FB0, a2: u32, f490430: bool, log: &mut Vec<String>) -> u32 {
    if a2 == 0 && s.has_p78 {
        s.p78_1a = 100;
        s.p78_1c = 100;
    }
    if s.b8 & 0x80 != 0 {
        return 0;
    }
    let mut v = 0xFFu32;
    if s.b8 & 1 != 0 || f490430 {
        v = 0x66;
    }
    if s.w58 == 1 {
        log.push(format!("5061f0(v={v})"));
    } else if s.w58 == 2 {
        log.push(format!("45f990(v={v})"));
    }
    if s.w68 == 0 || s.p7c_word != 0 || s.p84_dword != 0 {
        log.push(format!("4915b0(p78,{a2},{v},0.99998474,0.000015259022)"));
    }
    log.push("490100".into());
    0
}

#[test]
fn r627in_493fb0_frame_update() {
    let m = meta("sub_493FB0");
    assert_eq!((m.ea, m.size), (0x00493FB0, 255));
    // immediates from the pinned range: 100, 0x66, 0xFF and the two f32 bit
    // patterns 0x3F7FFF00 / 0x37800080.
    assert_eq!(f32::from_bits(0x3F7FFF00), 0.99998474f32);
    assert_eq!(f32::from_bits(0x37800080), 0.000015259022f32);

    let mut s = S493FB0 {
        b8: 0,
        w58: 0,
        w68: 0,
        p7c_word: 0,
        p84_dword: 0,
        has_p78: true,
        p78_1a: 7,
        p78_1c: 8,
    };
    let mut log = Vec::new();
    assert_eq!(model_493fb0(&mut s, 0, false, &mut log), 0);
    assert_eq!((s.p78_1a, s.p78_1c), (100, 100));
    assert_eq!(
        log,
        vec!["4915b0(p78,0,255,0.99998474,0.000015259022)", "490100"]
    );
    // a2!=0 does not write the 100/100 pair; 490430()!=0 -> v=0x66.
    let mut s = S493FB0 {
        b8: 0,
        w58: 1,
        w68: 0,
        p7c_word: 0,
        p84_dword: 0,
        has_p78: true,
        p78_1a: 7,
        p78_1c: 8,
    };
    let mut log = Vec::new();
    model_493fb0(&mut s, 5, true, &mut log);
    assert_eq!((s.p78_1a, s.p78_1c), (7, 8));
    assert_eq!(log[0], "5061f0(v=102)");
    assert_eq!(log[1], "4915b0(p78,5,102,0.99998474,0.000015259022)");
    // b8 bit0 alone selects 0x66 and state 2 -> 45F990.
    let mut s = S493FB0 {
        b8: 1,
        w58: 2,
        w68: 1,
        p7c_word: 1,
        p84_dword: 0,
        has_p78: false,
        p78_1a: 0,
        p78_1c: 0,
    };
    let mut log = Vec::new();
    model_493fb0(&mut s, 1, false, &mut log);
    assert_eq!(log[0], "45f990(v=102)");
    assert!(log[1].starts_with("4915b0("));
    // w68!=0 with both pointed words 0 -> 4915B0 skipped.
    let mut s = S493FB0 {
        b8: 0,
        w58: 0,
        w68: 1,
        p7c_word: 0,
        p84_dword: 0,
        has_p78: false,
        p78_1a: 0,
        p78_1c: 0,
    };
    let mut log = Vec::new();
    model_493fb0(&mut s, 1, false, &mut log);
    assert_eq!(log, vec!["490100"]);
    // dword[*[+0x84]]!=0 alone also calls 4915B0.
    s.p84_dword = 1;
    let mut log = Vec::new();
    model_493fb0(&mut s, 1, false, &mut log);
    assert_eq!(log.len(), 2);
    // bit 0x80 returns before any call or write.
    let mut s = S493FB0 {
        b8: 0x80,
        w58: 1,
        w68: 0,
        p7c_word: 0,
        p84_dword: 0,
        has_p78: true,
        p78_1a: 7,
        p78_1c: 8,
    };
    let mut log = Vec::new();
    assert_eq!(model_493fb0(&mut s, 1, true, &mut log), 0);
    assert_eq!((s.p78_1a, s.p78_1c), (7, 8));
    assert!(log.is_empty());
    // the a2==0 write precedes the 0x80 test, so it still happens.
    let mut log = Vec::new();
    assert_eq!(model_493fb0(&mut s, 0, true, &mut log), 0);
    assert_eq!((s.p78_1a, s.p78_1c), (100, 100));
    assert!(log.is_empty());
}

// ---------------------------------------------------------------------------
// sub_56BFD0: v1=5553A0(a1); null -> 56B800(0xA1133C, out, 0x100), return out.
// tag=byte[v1]; v5=v1+0x10; tag==0x29 -> return v5. len=(dword[v1+2]>>16) =
// word[v1+4]; word[out+510]=0; switch tag:
//   '$' 577AE0(len,v5,tmp) then 56B800(tmp,out,len)
//   ',' 56B7D0(v5,out,len)
//   '.' 56B7D0(v5,tmp,len) then 568D33(tmp,out,len)
//   '-' 568D33(v5,out,len)
//   '*' 56B800(v5,out,len)
//   '"' 5779E0(len,v5,tmp) then 56B800(tmp,out,len)
//   '#' 568EC4(v5,out,len)
//   default: return out
// ---------------------------------------------------------------------------

fn model_56bfd0(tag: Option<u8>, len: u16, out: &mut [u8; 512], log: &mut Vec<String>) -> usize {
    let Some(tag) = tag else {
        log.push("56b800(0xa1133c,out,0x100)".into());
        return 0;
    };
    if tag == 0x29 {
        return 16;
    }
    out[510] = 0;
    out[511] = 0;
    match tag {
        0x24 => {
            log.push(format!("577ae0(len={len},data,tmp)"));
            log.push(format!("56b800(tmp,out,{len})"));
        }
        0x2c => log.push(format!("56b7d0(data,out,{len})")),
        0x2e => {
            log.push(format!("56b7d0(data,tmp,{len})"));
            log.push(format!("568d33(tmp,out,{len})"));
        }
        0x2d => log.push(format!("568d33(data,out,{len})")),
        0x2a => log.push(format!("56b800(data,out,{len})")),
        0x22 => {
            log.push(format!("5779e0(len={len},data,tmp)"));
            log.push(format!("56b800(tmp,out,{len})"));
        }
        0x23 => log.push(format!("568ec4(data,out,{len})")),
        _ => {}
    }
    0
}

#[test]
fn r627in_56bfd0_string_dispatch() {
    let m = meta("sub_56BFD0");
    assert_eq!((m.ea, m.size), (0x0056BFD0, 255));
    // dump: 0xA1133C first 8 bytes: six captures 00 00 00 00 00 00 00 1F,
    // dialog capture FF FF FF 00 FF FF FF 11 (the 0x100-entry LUT).
    const LUT_HEAD: [[u8; 8]; 7] = [
        [0, 0, 0, 0, 0, 0, 0, 0x1F],
        [0, 0, 0, 0, 0, 0, 0, 0x1F],
        [0, 0, 0, 0, 0, 0, 0, 0x1F],
        [0, 0, 0, 0, 0, 0, 0, 0x1F],
        [0, 0, 0, 0, 0, 0, 0, 0x1F],
        [0xFF, 0xFF, 0xFF, 0x00, 0xFF, 0xFF, 0xFF, 0x11],
        [0, 0, 0, 0, 0, 0, 0, 0x1F],
    ];
    for h in LUT_HEAD {
        assert_eq!(h[0], h[1]);
    }
    let mut out = [0xAAu8; 512];
    let mut log = Vec::new();
    assert_eq!(model_56bfd0(None, 0, &mut out, &mut log), 0);
    assert_eq!(log, vec!["56b800(0xa1133c,out,0x100)"]);
    assert_eq!(out, [0xAAu8; 512]);

    // 0x29 returns v5 = v1+0x10 without touching out.
    let mut out = [0xAAu8; 512];
    let mut log = Vec::new();
    assert_eq!(model_56bfd0(Some(0x29), 9, &mut out, &mut log), 16);
    assert!(log.is_empty());
    assert_eq!(out, [0xAAu8; 512]);

    let cases: [(u8, &str, Option<&str>); 7] = [
        (0x24, "577ae0(len=7,data,tmp)", Some("56b800(tmp,out,7)")),
        (0x2c, "56b7d0(data,out,7)", None),
        (0x2e, "56b7d0(data,tmp,7)", Some("568d33(tmp,out,7)")),
        (0x2d, "568d33(data,out,7)", None),
        (0x2a, "56b800(data,out,7)", None),
        (0x22, "5779e0(len=7,data,tmp)", Some("56b800(tmp,out,7)")),
        (0x23, "568ec4(data,out,7)", None),
    ];
    for (tag, first, second) in cases {
        let mut out = [0xAAu8; 512];
        let mut log = Vec::new();
        assert_eq!(model_56bfd0(Some(tag), 7, &mut out, &mut log), 0);
        assert_eq!(out[510], 0);
        assert_eq!(out[511], 0);
        assert_eq!(log[0], first);
        assert_eq!(log.len(), if second.is_some() { 2 } else { 1 });
        if let Some(s) = second {
            assert_eq!(log[1], s);
        }
    }
    // unknown tag: only the 510 terminator is written.
    let mut out = [0xAAu8; 512];
    let mut log = Vec::new();
    assert_eq!(model_56bfd0(Some(0x00), 7, &mut out, &mut log), 0);
    assert!(log.is_empty());
    assert_eq!(out[510], 0);
    assert_eq!(out[511], 0);
}
