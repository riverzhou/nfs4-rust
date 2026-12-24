//! Round 631 Batch KB -- dump-numeric alignment of 12 functions (479..495 B, callers=2).
//!
//! Evidence is limited to the Hex-Rays body, the capstone disassembly of the exact
//! pinned ranges, and the seven sparse, ranges-mapped dumps loaded through
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`; never
//! raw VA indexing).  All twelve code ranges are byte-identical in 7/7 dumps (5839
//! bytes total).  `R631KB_U32_OBS` stores one observed dword per dump in
//! `R631KB_DUMPS` order; the const tables below are the dumped constants that drive
//! the models.  Tests are table-driven.

#![allow(dead_code)]

pub const R631KB_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R631KbFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R631KB_FUNCS: [R631KbFn; 12] = [
    R631KbFn {
        name: "sub_5408E0",
        ea: 0x0054_08E0,
        size: 479,
        sha256: "5eae2cc22284c6647a20d612259693f8324c343c130cad5599e7ad1843b017c7",
        fnv64: 0xCA88_9CA4_94C3_B795,
        semantic: "dword_7C4D04>=5 writes 255 to 0x8B0F84/88 else 125; when 7C4D04==0||7C4D00==0 allocate 112/5/5/260/260, sprintf shp1/empty/empty/empty into +60/+68/+64/+6C, force 255, call 5405E0(plan,dword_8B0F98), free +60/+68/+64/+6C/plan, return a1",
        test: "r631kb_5408e0_brightness_alloc",
    },
    R631KbFn {
        name: "sub_584A28",
        ea: 0x0058_4A28,
        size: 481,
        sha256: "388c78054ab0029ac847c6fecc110f8e6e1777778ef98b2e535dd90d54052de2",
        fnv64: 0x9EAD_1F85_87EB_60DF,
        semantic: "bit-window request a2 into decoder struct a1: avail word+36!=0 consumes via 5849C0; else slot+24+27>=cap+32 refills 28 via 587F00 (extra copy when +28%28!=0); else emits 15*slot/28 and slot+=28; tail ptr+=2*a2 and right-justifies negative a2 words; return 1",
        test: "r631kb_584a28_bit_window",
    },
    R631KbFn {
        name: "sub_48EF10",
        ea: 0x0048_EF10,
        size: 483,
        sha256: "c56afd3d31462a7934bb6fb9a47b8eb79e50648dd5ddc2b39e134bac984e2ae9",
        fnv64: 0x32E3_A388_87AD_F1A9,
        semantic: "fgets INI line: strip trailing CR/LF (10/13), skip empty and ';'(59), copy key until '=' (61) dropping spaces/tabs (32/9), reject empty key; missing '=' accepted only when the key ends with ']' (93); skip leading ws of the value; ++*a3 per fetched line; return 1",
        test: "r631kb_48ef10_ini_lines",
    },
    R631KbFn {
        name: "sub_4964F0",
        ea: 0x0049_64F0,
        size: 483,
        sha256: "e44ff060b34bc84e829022263ad8214d98cf55e63eae1fe96b66e0a0719f0a99",
        fnv64: 0x7F1B_64C8_53A2_837C,
        semantic: "flags&0x10 loads <base>compare.qfs and dgc2/bgc2/cabr, else pb03/pb02/pb01; always pb00->72ADAC and pb04 pair->72ADF8/72ADB0; flags&0x20 opens circuit.qfs, llb1/rlb1/glvb->72AD94/98/9C, cr_upgrd check==0 then gold pair overrides 72ADF8/72ADA4; 16 hi%02d -> 72ADB4[0..16]; return 15",
        test: "r631kb_4964f0_config_keys",
    },
    R631KbFn {
        name: "sub_44BB90",
        ea: 0x0044_BB90,
        size: 484,
        sha256: "a443aee032414a8ccf839adfc64e44bd8c077f7d229a4d66a66a87d1c61fff6d",
        fnv64: 0x5823_B63A_14DE_D733,
        semantic: "flag[1449]&1 increments count 2576 else clears 2572/2576; when word[420]==0 && f32[128]>0.9 && 2572!=0 && count<3: count==1 fires 448540 and each set bit of 2572 calls 5283A0(a2,0..3); per slot 0..3 clear byte 2560+i, word!=0||f32<0.9 -> 539950 + clear 2508+i/2492+4i else 44B9F0/44B820/44B500/44B3E0 and store f32; tail 44B0F0",
        test: "r631kb_44bb90_gate_slots",
    },
    R631KbFn {
        name: "sub_513C90",
        ea: 0x0051_3C90,
        size: 485,
        sha256: "78b45c7c6a766cc6a08c5a5357a68f97785e62fa43b02207138077ec546f27d9",
        fnv64: 0x2966_5AF7_0672_9AC2,
        semantic: "copy a1 -> 7C3C3C, 517240/530080/517920, poll 517360 until ready then drain 517470; copy 7C3C1C->85356C and 7C3C3C->85358C, 853568=0; 517360(&85356C); when drained and 514180!=0 -> 517980,*a2=1,return 5; other exits 517980+517680 return 0; 853568!=0 cleanup return 0",
        test: "r631kb_513c90_finish_paths",
    },
    R631KbFn {
        name: "sub_573950",
        ea: 0x0057_3950,
        size: 485,
        sha256: "4ed90eb3ff843c46000c0227951ff298f4d7adb3adccce08c8ec6f9f859204f3",
        fnv64: 0x9144_9685_54F1_0BFE,
        semantic: "index=(a1<0||a1>=8)?0:a1 stored to 5C3D1C; copy 34 dwords of row 5C3D20+140*index into 5C3D18 and 9E7Fxx globals (source +0x38 skipped); return row[+0x88]",
        test: "r631kb_573950_row_table",
    },
    R631KbFn {
        name: "sub_4C0440",
        ea: 0x004C_0440,
        size: 487,
        sha256: "390708791ed7904c582d0041e38ca9240a16c10f5c26867064d8de3921a422db",
        fnv64: 0xD009_9B13_333F_93E7,
        semantic: "v25=[a1+456]&0xEFFF0000; 4C14E0 gate; 546ED0/546FE0: stack vector - pos then transposed 3x3 basis; turns=atan2(x,-z)*0.159154958; add 2.0 when <0, clamp [0,2], deg=trunc(turns*180) clamp [0,360]; pressure=trunc(a5*70) clamp [400,1000]; height=1000*trunc(a5) clamp [5000,10000]; if v25!=0x10000 or [a1+412]&0x7FFFFFFF!=0 -> 4C1760 else return 1",
        test: "r631kb_4c0440_heading_limits",
    },
    R631KbFn {
        name: "sub_49ECA0",
        ea: 0x0049_ECA0,
        size: 489,
        sha256: "0206231cb9fcdf392c236adb1a02c04b38d11a7955a773e22edb05255c48ecd5",
        fnv64: 0xF42E_D190_FD1C_4A80,
        semantic: "copy leading token (or leading 32/9 run; CR copies 2 bytes; LF copies none), NUL at end; replace every TAB(9) with the 3-space string at 597995; return the pre-expansion prefix length",
        test: "r631kb_49eca0_tab_prefix",
    },
    R631KbFn {
        name: "sub_4EDD70",
        ea: 0x004E_DD70,
        size: 494,
        sha256: "22ab2e44bc0f009d88a2c6543ad00ace91c61ab14d991c10c17b488b50d55e64",
        fnv64: 0x17F2_A34A_AC17_5D6D,
        semantic: "sprintf %s.viv, open car.fce; missing -> 510850 + 44F140(9,1,%s(%d),mrc.c,676); else read u32@2080, 64B@2084 (16 four-byte samples), 12B@76, 510850; for i<min(a4,16): 4EE210 on 4 sample bytes, out[4i..4i+4]=v15[0],v15[4],v15[8],v15[12]; *a3=tag; return tag",
        test: "r631kb_4edd70_fce_channels",
    },
    R631KbFn {
        name: "sub_52CB10",
        ea: 0x0052_CB10,
        size: 494,
        sha256: "d566f4bdd370d9b49bf8ce4c3f063f47b1f4cf52838fadc16459e644fc1b95ed",
        fnv64: 0x0CA9_D632_AC0C_7B9E,
        semantic: "while end-pos>=8: size=[p+4], size&0xFF000000!=0 -> 4010E0 log, return 0; p+size>end -> 0; lookup=52CAA0; >=0 sets size|=lookup<<24, mode!=4 updates area[16*lookup-16]+8/=size, +12=p when old==0, pos+=size, total+=size, crossing +34 clears +38; <0 logs -2, sets *p=-2, pos+=size; mode4 returns 0; *p==[state+0x120] -> 1",
        test: "r631kb_52cb10_stream_chunk",
    },
    R631KbFn {
        name: "sub_4F25A0",
        ea: 0x004F_25A0,
        size: 495,
        sha256: "e6bd0122313175cebbee1221c13e70452b5f48729c7d9dd8c166b466295dd072",
        fnv64: 0x75E4_B631_5AE2_3C9B,
        semantic: "54A790; index=0; 556F40(a2,a1) fails -> 0; if 823E04: append entry 823DFC: +0x10=2, +0x00 name TCP (15-byte strncpy), +0x0E=0, +0x18 16B 5BD04C, +0x14=0, ++index; 4F2F80: append +0x10=3 name EA NPS; return 11*old index; on fail index=0",
        test: "r631kb_4f25a0_server_entries",
    },
];

pub const R631KB_TOTAL_BYTES: u32 = 5839;

pub type R631KbObs = (&'static str, u32, [u32; 7]);

/// Dump dwords in `R631KB_DUMPS` order (`kit.load()` ranges-mapped reads only).
pub const R631KB_U32_OBS: &[R631KbObs] = &[
    ("7C4D04", 0x007C_4D04, [2; 7]),
    ("7C4D00", 0x007C_4D00, [7; 7]),
    ("8B0F84", 0x008B_0F84, [0xFF; 7]),
    ("8B0F88", 0x008B_0F88, [0xFF; 7]),
    ("8B0F98", 0x008B_0F98, [1; 7]),
    ("728CF0", 0x0072_8CF0, [0; 7]),
    ("728CF0_LAST", 0x0072_91EE, [0; 7]),
    ("729290", 0x0072_9290, [0, 0, 0, 0, 0, 0x0321_D740, 0]),
    ("72ADA0", 0x0072_ADA0, [0; 7]),
    ("72ADF8", 0x0072_ADF8, [0; 7]),
    ("72ADB4_0", 0x0072_ADB4, [0; 7]),
    ("72ADB4_15", 0x0072_ADF0, [0; 7]),
    ("72AD94", 0x0072_AD94, [0; 7]),
    ("59328D_LO", 0x0059_328D, [0xCCCC_CCCD; 7]),
    ("59328D_HI", 0x0059_3291, [0x3FEC_CCCC; 7]),
    ("7C3C1C", 0x007C_3C1C, [0; 7]),
    ("7C3C3C", 0x007C_3C3C, [0; 7]),
    ("85356C", 0x0085_356C, [0; 7]),
    ("85358C", 0x0085_358C, [0; 7]),
    ("853568", 0x0085_3568, [0; 7]),
    ("5C3D1C", 0x005C_3D1C, [1; 7]),
    (
        "5C3D18",
        0x005C_3D18,
        [
            0x7122_0000,
            0x7347_0000,
            0x7347_0000,
            0x7347_0000,
            0x7347_0000,
            0x7319_0000,
            0x7319_0000,
        ],
    ),
    ("5C3D20", 0x005C_3D20, [0; 7]),
    ("5C3D58", 0x005C_3D58, [0; 7]),
    ("5C3DAC", 0x005C_3DAC, [0; 7]),
    (
        "9E7FA0",
        0x009E_7FA0,
        [
            0x7129_13B0,
            0x734E_1B10,
            0x734E_1B10,
            0x734E_1B10,
            0x734E_1B10,
            0x7320_1120,
            0x7320_1120,
        ],
    ),
    (
        "9E7FA4",
        0x009E_7FA4,
        [
            0x7129_1430,
            0x734E_1B90,
            0x734E_1B90,
            0x734E_1B90,
            0x734E_1B90,
            0x7320_11A0,
            0x7320_11A0,
        ],
    ),
    (
        "9E801C",
        0x009E_801C,
        [
            0x7129_1130,
            0x734E_1890,
            0x734E_1890,
            0x734E_1890,
            0x734E_1890,
            0x7320_0EA0,
            0x7320_0EA0,
        ],
    ),
    (
        "9E8020",
        0x009E_8020,
        [
            0x7129_16D0,
            0x734E_1E30,
            0x734E_1E30,
            0x734E_1E30,
            0x734E_1E30,
            0x7320_1440,
            0x7320_1440,
        ],
    ),
    ("598BF8", 0x0059_8BF8, [0x4000_0000; 7]),
    ("598BFC", 0x0059_8BFC, [0x4334_0000; 7]),
    ("598C00_LO", 0x0059_8C00, [0; 7]),
    ("598C00_HI", 0x0059_8C04, [0x4051_8000; 7]),
    ("5A9E78_LO", 0x005A_9E78, [0x8DCD_99B8; 7]),
    ("5A9E78_HI", 0x005A_9E7C, [0x3FC4_5F30; 7]),
    ("597995", 0x0059_7995, [0x0020_2020; 7]),
    ("59A2AC", 0x0059_A2AC, [0x762E_7325; 7]),
    ("59A2B3", 0x0059_A2B3, [0x2E72_6163; 7]),
    ("59A2BB", 0x0059_A2BB, [0x7366_6E5C; 7]),
    ("59A2CC", 0x0059_A2CC, [0x2528_7325; 7]),
    ("59F0B0", 0x0059_F0B0, [0x4552_5453; 7]),
    ("59F0DF", 0x0059_F0DF, [0x4552_5453; 7]),
    ("823DFC", 0x0082_3DFC, [0; 7]),
    ("823E04", 0x0082_3E04, [0; 7]),
    ("823E08", 0x0082_3E08, [0; 7]),
    ("823E16", 0x0082_3E16, [0; 7]),
    ("823E18", 0x0082_3E18, [0; 7]),
    ("823E1C", 0x0082_3E1C, [0; 7]),
    ("5BD04C", 0x005B_D04C, [0xF784_E080; 7]),
    ("5BD050", 0x005B_D050, [0x11D0_575D; 7]),
    ("5BD054", 0x005B_D054, [0xA000_569E; 7]),
    ("5BD058", 0x005B_D058, [0xB32B_CE24; 7]),
    ("59A38E", 0x0059_A38E, [0x0050_4354; 7]),
    ("59A392", 0x0059_A392, [0x4E20_4145; 7]),
];

// ---------------------------------------------------------------------------
// sub_5408E0 -- brightness gate + optional SHP1 menu plan
// ---------------------------------------------------------------------------

pub const R631KB_5408E0_LEVEL: i32 = 5;
pub const R631KB_5408E0_DIM: u32 = 125;
pub const R631KB_5408E0_BRIGHT: u32 = 255;
pub const R631KB_5408E0_PLAN_BYTES: u32 = 112;
pub const R631KB_5408E0_PLAN_ALIGN: u32 = 16;
pub const R631KB_5408E0_PLAN_NAME: &str = "";
/// `(plan field offset, sprintf text, buffer bytes, format-string VA)` in call order.
pub const R631KB_5408E0_ALLOCS: [(u32, &str, u32, u32); 4] = [
    (0x60, "shp1", 5, 0x005A_9C7C),
    (0x68, "", 5, 0x005A_9C81),
    (0x64, "", 260, 0x005A_9C82),
    (0x6C, "", 260, 0x005A_9C83),
];

/// Returns `(brightness_84, brightness_88, did_alloc)`.
pub fn r631kb_5408e0_brightness(progress: i32, gate_zero: bool) -> (u32, u32, bool) {
    let initial = if progress >= R631KB_5408E0_LEVEL {
        R631KB_5408E0_BRIGHT
    } else {
        R631KB_5408E0_DIM
    };
    let alloc = progress == 0 || gate_zero;
    if alloc {
        (R631KB_5408E0_BRIGHT, R631KB_5408E0_BRIGHT, true)
    } else {
        (initial, initial, false)
    }
}

pub const R631KB_5408E0_CASES: &[(i32, bool, u32, u32, bool)] = &[
    (-1, false, 125, 125, false),
    (2, false, 125, 125, false),
    (4, false, 125, 125, false),
    (5, false, 255, 255, false),
    (9, false, 255, 255, false),
    (0, false, 255, 255, true),
    (2, true, 255, 255, true),
    (5, true, 255, 255, true),
];

// ---------------------------------------------------------------------------
// sub_584A28 -- 15/28 bit-window refill schedule
// ---------------------------------------------------------------------------

pub const R631KB_584A28_FIELDS: &[(&str, u32)] = &[
    ("ptr", 12),
    ("slot", 24),
    ("stride", 28),
    ("cap", 32),
    ("cursor", 34),
    ("avail", 36),
    ("bits", 38),
    ("word4", 4),
    ("word6", 6),
    ("word148", 148),
    ("word150", 150),
];
pub const R631KB_584A28_STRIDE: u32 = 28;
pub const R631KB_584A28_PHASE_NUM: u32 = 15;
pub const R631KB_584A28_LOOKAHEAD: u32 = 27;

pub fn r631kb_584a28_phase(slot: u32) -> u32 {
    R631KB_584A28_PHASE_NUM * slot / R631KB_584A28_STRIDE
}

pub fn r631kb_584a28_need_refill(slot: u32, cap: u32) -> bool {
    slot.wrapping_add(R631KB_584A28_LOOKAHEAD) >= cap
}

/// `(temp_word_offset, avail_bits_after)` for `slot` after `+= 28`, split at `limit`.
pub fn r631kb_584a28_refill(slot: i32, limit: i32) -> (i32, i32) {
    let stride = R631KB_584A28_STRIDE as i32;
    let overflow = slot + stride - limit;
    (2 * (stride - overflow), 29 - overflow)
}

/// `sub_5849C0` consumes `min(avail, request)` bits from the window.
pub fn r631kb_584a28_consume(avail: u32, request: i32) -> (u32, i32) {
    let take = request.min(avail as i32).max(0);
    ((avail as i32 - take) as u32, request - take)
}

pub fn r631kb_584a28_tail_bytes(request: i32) -> i32 {
    2 * request
}

pub const R631KB_584A28_PHASE_CASES: &[(u32, u32)] =
    &[(0, 0), (1, 0), (27, 14), (28, 15), (56, 30), (92, 49)];

pub const R631KB_584A28_REFILL_CASES: &[(i32, i32, i32, i32)] = &[
    (0, 20, 40, 21),
    (27, 28, 2, 2),
    (0, 28, 56, 29),
    (28, 100, 144, 73),
];

pub const R631KB_584A28_NEED_CASES: &[(u32, u32, bool)] = &[
    (0, 28, false),
    (1, 28, true),
    (0, 27, true),
    (20, 50, false),
    (23, 50, true),
];

pub const R631KB_584A28_CONSUME_CASES: &[(u32, i32, u32, i32)] =
    &[(5, 3, 2, 0), (5, 8, 0, 3), (0, 4, 0, 4), (10, 0, 10, 0)];

// ---------------------------------------------------------------------------
// sub_48EF10 -- INI line parser
// ---------------------------------------------------------------------------

pub const R631KB_48EF10_TEMPLATE_BYTES: u32 = 1282;
pub const R631KB_48EF10_TEMPLATE_VA: u32 = 0x0072_8CF0;

pub fn r631kb_48ef10_parse_line(line: &str) -> Option<(String, String)> {
    let mut s = line;
    while s.ends_with('\n') || s.ends_with('\r') {
        s = &s[..s.len() - 1];
    }
    if s.is_empty() || s.as_bytes()[0] == b';' {
        return None;
    }
    let bytes = s.as_bytes();
    let mut key: Vec<u8> = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        let c = bytes[i];
        i += 1;
        if c == b'=' {
            break;
        }
        if c == b' ' || c == b'\t' {
            continue;
        }
        key.push(c);
    }
    if key.is_empty() {
        return None;
    }
    if !(i < bytes.len() || key.last() == Some(&b']')) {
        return None;
    }
    while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
        i += 1;
    }
    Some((
        String::from_utf8_lossy(&key).into_owned(),
        s[i..].to_string(),
    ))
}

/// `(fetched_line_count, first accepted key/value)`.
pub fn r631kb_48ef10_first(lines: &[&str]) -> (u32, Option<(String, String)>) {
    for (n, line) in lines.iter().enumerate() {
        if let Some(kv) = r631kb_48ef10_parse_line(line) {
            return (n as u32 + 1, Some(kv));
        }
    }
    (lines.len() as u32, None)
}

pub const R631KB_48EF10_CASES: &[(&str, Option<(&str, &str)>)] = &[
    ("", None),
    (";comment", None),
    ("   ", None),
    ("\n", None),
    ("key", None),
    ("=value", None),
    ("key=", None),
    ("key = value\n", Some(("key", "value"))),
    ("key=value\r\n", Some(("key", "value"))),
    ("key=\t", Some(("key", ""))),
    ("key] = v", Some(("key]", "v"))),
    ("key]\n", Some(("key]", ""))),
    ("a b\tc =d e", Some(("abc", "d e"))),
    ("\tkey\t=\t v \r\n", Some(("key", "v "))),
];

// ---------------------------------------------------------------------------
// sub_4964F0 -- option / high-score keys
// ---------------------------------------------------------------------------

pub const R631KB_4964F0_BASE_SELECT: [[(&str, u32, u32); 3]; 2] = [
    [
        ("pb03", 0x005B_81D8, 0x0072_ADA0),
        ("pb02", 0x005B_81E0, 0x0072_ADA4),
        ("pb01", 0x005B_81D0, 0x0072_ADA8),
    ],
    [
        ("dgc2", 0x0059_75C2, 0x0072_ADA0),
        ("bgc2", 0x0059_75C7, 0x0072_ADA4),
        ("cabr", 0x0059_75CC, 0x0072_ADA8),
    ],
];
pub const R631KB_4964F0_PB00: (&str, u32, u32) = ("pb00", 0x005B_81C0, 0x0072_ADAC);
pub const R631KB_4964F0_PB04: (&str, u32, u32) = ("pb04", 0x005B_81C8, 0x0072_ADB0);
pub const R631KB_4964F0_PB04_ALT: u32 = 0x0072_ADF8;
pub const R631KB_4964F0_CIRCUIT: [(&str, u32, u32); 3] = [
    ("llb1", 0x0059_75E2, 0x0072_AD94),
    ("rlb1", 0x0059_75E7, 0x0072_AD98),
    ("glvb", 0x0059_75EC, 0x0072_AD9C),
];
pub const R631KB_4964F0_CIRCUIT_PROBE: (&str, u32) = ("cr_upgrd", 0x0059_75F1);
pub const R631KB_4964F0_GOLD: (&str, u32) = ("gold", 0x0059_75FA);
pub const R631KB_4964F0_HIGH_FMT: &str = "hi%02d";
pub const R631KB_4964F0_HIGH_BASE: u32 = 0x0072_ADB4;
pub const R631KB_4964F0_HIGH_COUNT: usize = 16;
pub const R631KB_4964F0_RETURN: u32 = 15;
pub const R631KB_4964F0_MATCH_EDX: u32 = 0xFFEC_D92E;

pub fn r631kb_4964f0_base_keys(flags: u32) -> &'static [(&'static str, u32, u32); 3] {
    if flags & 0x10 != 0 {
        &R631KB_4964F0_BASE_SELECT[1]
    } else {
        &R631KB_4964F0_BASE_SELECT[0]
    }
}

/// Number of `sub_534620` key reads (`gold_taken` only matters with flag 0x20).
pub fn r631kb_4964f0_read_count(flags: u32, gold_taken: bool) -> u32 {
    let base = 3 + 2;
    let circuit = if flags & 0x20 != 0 {
        3 + u32::from(gold_taken)
    } else {
        0
    };
    base + circuit + R631KB_4964F0_HIGH_COUNT as u32
}

pub fn r631kb_4964f0_hi_key(index: usize) -> String {
    format!("hi{:02}", index + 1)
}

// ---------------------------------------------------------------------------
// sub_44BB90 -- steering-assist counters and per-slot enable
// ---------------------------------------------------------------------------

pub const R631KB_44BB90_LIMIT_BITS: u64 = 0x3FEC_CCCC_CCCC_CCCD;
pub const R631KB_44BB90_FLAG_OFF: u32 = 1449;
pub const R631KB_44BB90_WORD_OFF: u32 = 420;
pub const R631KB_44BB90_SPEED_OFF: u32 = 128;
pub const R631KB_44BB90_MASK_OFF: u32 = 2572;
pub const R631KB_44BB90_COUNT_OFF: u32 = 2576;
pub const R631KB_44BB90_ENABLED_OFF: u32 = 2560;
pub const R631KB_44BB90_CLEAR_OFF: u32 = 2508;
pub const R631KB_44BB90_MEASURE_OFF: u32 = 2492;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R631Kb44Out {
    pub mask: u32,
    pub count: u32,
    pub object_event: bool,
    pub action_bits: u32,
    pub enabled: bool,
    pub measures: [f32; 4],
}

pub fn r631kb_44bb90_step(
    flag: bool,
    mask: u32,
    count: u32,
    word420: u16,
    speed: f32,
) -> R631Kb44Out {
    let (mask, count) = if flag {
        (mask, count.wrapping_add(1))
    } else {
        (0, 0)
    };
    let limit = f64::from_bits(R631KB_44BB90_LIMIT_BITS);
    let mut object_event = false;
    let mut action_bits = 0u32;
    if word420 == 0 && f64::from(speed) > limit && mask != 0 && count < 3 {
        if count == 1 {
            object_event = true;
        }
        action_bits = mask & 0xF;
    }
    let enabled = word420 == 0 && f64::from(speed) >= limit;
    R631Kb44Out {
        mask,
        count,
        object_event,
        action_bits,
        enabled,
        measures: [if enabled { speed } else { 0.0 }; 4],
    }
}

#[derive(Clone, Copy, Debug)]
pub struct R631Kb44Case {
    pub flag: bool,
    pub mask: u32,
    pub count: u32,
    pub word420: u16,
    pub speed: f32,
    pub out_mask: u32,
    pub out_count: u32,
    pub object_event: bool,
    pub action_bits: u32,
    pub enabled: bool,
}

pub const R631KB_44BB90_CASES: &[R631Kb44Case] = &[
    R631Kb44Case {
        flag: true,
        mask: 0b0101,
        count: 0,
        word420: 0,
        speed: 1.0,
        out_mask: 0b0101,
        out_count: 1,
        object_event: true,
        action_bits: 0b0101,
        enabled: true,
    },
    R631Kb44Case {
        flag: true,
        mask: 5,
        count: 1,
        word420: 0,
        speed: 1.0,
        out_mask: 5,
        out_count: 2,
        object_event: false,
        action_bits: 5,
        enabled: true,
    },
    R631Kb44Case {
        flag: true,
        mask: 5,
        count: 2,
        word420: 0,
        speed: 1.0,
        out_mask: 5,
        out_count: 3,
        object_event: false,
        action_bits: 0,
        enabled: true,
    },
    R631Kb44Case {
        flag: true,
        mask: 5,
        count: 3,
        word420: 0,
        speed: 1.0,
        out_mask: 5,
        out_count: 4,
        object_event: false,
        action_bits: 0,
        enabled: true,
    },
    R631Kb44Case {
        flag: false,
        mask: 5,
        count: 1,
        word420: 0,
        speed: 1.0,
        out_mask: 0,
        out_count: 0,
        object_event: false,
        action_bits: 0,
        enabled: true,
    },
    R631Kb44Case {
        flag: true,
        mask: 15,
        count: 0,
        word420: 1,
        speed: 1.0,
        out_mask: 15,
        out_count: 1,
        object_event: false,
        action_bits: 0,
        enabled: false,
    },
    R631Kb44Case {
        flag: true,
        mask: 1,
        count: 0,
        word420: 0,
        speed: 0.5,
        out_mask: 1,
        out_count: 1,
        object_event: false,
        action_bits: 0,
        enabled: false,
    },
    R631Kb44Case {
        flag: true,
        mask: 8,
        count: 0,
        word420: 0,
        speed: 0.9,
        out_mask: 8,
        out_count: 1,
        object_event: false,
        action_bits: 0,
        enabled: false,
    },
    R631Kb44Case {
        flag: true,
        mask: 2,
        count: 0,
        word420: 0,
        speed: 0.95,
        out_mask: 2,
        out_count: 1,
        object_event: true,
        action_bits: 2,
        enabled: true,
    },
];

// ---------------------------------------------------------------------------
// sub_513C90 -- connection finish path
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R631Kb513Path {
    FirstPollFail,
    FirstDrainPollFail,
    SecondStartFail,
    DrainedFlagSet,
    DrainPollFail,
    FinalProbeFail,
    FinalSuccess,
}

/// Cleanup call bits in `R631KB_513C90_PATHS`: 1=517980, 2=517680, 4=517360.
pub const R631KB_513C90_CALL_517980: u8 = 1;
pub const R631KB_513C90_CALL_517680: u8 = 2;
pub const R631KB_513C90_CALL_517360: u8 = 4;

pub const R631KB_513C90_PATHS: &[(R631Kb513Path, u32, u32, u8)] = &[
    (R631Kb513Path::FirstPollFail, 0, 0, 1),
    (R631Kb513Path::FirstDrainPollFail, 0, 0, 0),
    (R631Kb513Path::SecondStartFail, 0, 0, 3),
    (R631Kb513Path::DrainedFlagSet, 0, 0, 3),
    (R631Kb513Path::DrainPollFail, 0, 0, 5),
    (R631Kb513Path::FinalProbeFail, 0, 0, 3),
    (R631Kb513Path::FinalSuccess, 5, 1, 1),
];

pub fn r631kb_513c90_outcome(path: R631Kb513Path) -> (u32, u32, u8) {
    match path {
        R631Kb513Path::FirstPollFail => (0, 0, 1),
        R631Kb513Path::FirstDrainPollFail => (0, 0, 0),
        R631Kb513Path::SecondStartFail => (0, 0, 3),
        R631Kb513Path::DrainedFlagSet => (0, 0, 3),
        R631Kb513Path::DrainPollFail => (0, 0, 5),
        R631Kb513Path::FinalProbeFail => (0, 0, 3),
        R631Kb513Path::FinalSuccess => (5, 1, 1),
    }
}

// ---------------------------------------------------------------------------
// sub_573950 -- select one of eight 35-dword driver rows
// ---------------------------------------------------------------------------

pub const R631KB_573950_ROWS: i32 = 8;
pub const R631KB_573950_STRIDE_DWORDS: u32 = 35;
pub const R631KB_573950_STRIDE_BYTES: u32 = 140;
pub const R631KB_573950_TABLE_BASE: u32 = 0x005C_3D20;
pub const R631KB_573950_FIRST_GLOBAL: u32 = 0x005C_3D18;
pub const R631KB_573950_INDEX_GLOBAL: u32 = 0x005C_3D1C;
pub const R631KB_573950_RETURN_SRC: u32 = 0x88;

/// `(source dword offset in the row, destination global)`; source +0x38 is skipped.
pub const R631KB_573950_FIELDS: &[(u32, u32)] = &[
    (0x00, 0x005C_3D18),
    (0x04, 0x009E_801C),
    (0x08, 0x009E_8020),
    (0x0C, 0x009E_8018),
    (0x10, 0x009E_7FD4),
    (0x14, 0x009E_7FE4),
    (0x18, 0x009E_7FF8),
    (0x1C, 0x009E_8008),
    (0x20, 0x009E_8004),
    (0x24, 0x009E_7FB8),
    (0x28, 0x009E_7FDC),
    (0x2C, 0x009E_8010),
    (0x30, 0x009E_7FF0),
    (0x34, 0x009E_7FE0),
    (0x3C, 0x009E_7FE8),
    (0x40, 0x009E_7FCC),
    (0x44, 0x009E_800C),
    (0x48, 0x009E_7FD8),
    (0x4C, 0x009E_7FF4),
    (0x50, 0x009E_7FFC),
    (0x54, 0x009E_7FC0),
    (0x58, 0x009E_7FB4),
    (0x5C, 0x009E_7FEC),
    (0x60, 0x009E_7FD0),
    (0x64, 0x009E_8014),
    (0x68, 0x009E_7FC4),
    (0x6C, 0x009E_7FBC),
    (0x70, 0x009E_8000),
    (0x74, 0x009E_7FC8),
    (0x78, 0x009E_7FAC),
    (0x7C, 0x009E_7FA8),
    (0x80, 0x009E_7FB0),
    (0x84, 0x009E_7FA0),
    (0x88, 0x009E_7FA4),
];

pub fn r631kb_573950_index(a1: i32) -> u32 {
    if a1 < 0 || a1 >= R631KB_573950_ROWS {
        0
    } else {
        a1 as u32
    }
}

pub fn r631kb_573950_row_base(index: u32) -> u32 {
    R631KB_573950_TABLE_BASE + R631KB_573950_STRIDE_BYTES * index
}

pub fn r631kb_573950_map_row(row: &[u32; 35]) -> [(u32, u32); 34] {
    let mut out = [(0u32, 0u32); 34];
    for (dst, &(src, target)) in out.iter_mut().zip(R631KB_573950_FIELDS.iter()) {
        *dst = (target, row[(src / 4) as usize]);
    }
    out
}

// ---------------------------------------------------------------------------
// sub_4C0440 -- heading / pressure / height
// ---------------------------------------------------------------------------

pub const R631KB_4C0440_TURN_ADD: f32 = 2.0; // flt_598BF8
pub const R631KB_4C0440_DEG_PER_TURN: f32 = 180.0; // flt_598BFC
pub const R631KB_4C0440_PRESSURE_SCALE: f64 = 70.0; // dbl_598C00
pub const R631KB_4C0440_PRESSURE_LO: i32 = 400;
pub const R631KB_4C0440_PRESSURE_HI: i32 = 1000;
pub const R631KB_4C0440_HEIGHT_LO: i32 = 5000;
pub const R631KB_4C0440_HEIGHT_HI: i32 = 10000;
pub const R631KB_4C0440_FLAG_MASK: u32 = 0xEFFF_0000;
pub const R631KB_4C0440_FLAG_WANT: u32 = 0x0001_0000;
pub const R631KB_4C0440_FIELD412_MASK: u32 = 0x7FFF_FFFF;
pub const R631KB_4C0440_TURN_SCALE: f32 = 0.159154958; // dbl_5A9E78 = 1/(2*pi)

/// Transposed-basis multiply: `x' = v0*m0 + v1*m3 + v2*m6`, etc.
pub fn r631kb_4c0440_rotate(v: [f32; 3], t: [f32; 9]) -> [f32; 3] {
    let x = v[0] * t[0] + v[1] * t[3] + v[2] * t[6];
    let y = v[0] * t[1] + v[1] * t[4] + v[2] * t[7];
    let z = v[0] * t[2] + v[1] * t[5] + v[2] * t[8];
    [x, y, z]
}

pub fn r631kb_4c0440_heading_deg(rot_x: f32, rot_z: f32) -> i32 {
    let mut turns = rot_x.atan2(-rot_z) * R631KB_4C0440_TURN_SCALE;
    if turns < 0.0 {
        turns += R631KB_4C0440_TURN_ADD;
    }
    turns = turns.clamp(0.0, R631KB_4C0440_TURN_ADD);
    let deg = (turns * R631KB_4C0440_DEG_PER_TURN) as i32;
    deg.clamp(0, 360)
}

pub fn r631kb_4c0440_pressure(a5: f32) -> i32 {
    let raw = (f64::from(a5) * R631KB_4C0440_PRESSURE_SCALE) as i32;
    raw.clamp(R631KB_4C0440_PRESSURE_LO, R631KB_4C0440_PRESSURE_HI)
}

pub fn r631kb_4c0440_height(a5: f32) -> i32 {
    let raw = 1000 * (a5 as i32);
    raw.clamp(R631KB_4C0440_HEIGHT_LO, R631KB_4C0440_HEIGHT_HI)
}

/// `true` when the tail calls `sub_4C1760` instead of returning the object.
pub fn r631kb_4c0440_tail_call(flags456: u32, field412: u32) -> bool {
    (flags456 & R631KB_4C0440_FLAG_MASK) != R631KB_4C0440_FLAG_WANT
        || (field412 & R631KB_4C0440_FIELD412_MASK) != 0
}

pub const R631KB_4C0440_HEADING_CASES: &[(f32, f32, i32)] = &[
    (0.0, -1.0, 0),
    (1.0, 0.0, 45),
    (0.0, 1.0, 90),
    (-1.0, 0.0, 315),
];

pub const R631KB_4C0440_PRESSURE_CASES: &[(f32, i32, i32)] = &[
    (5.0, 400, 5000),
    (6.0, 420, 6000),
    (10.0, 700, 10000),
    (20.0, 1000, 10000),
    (0.0, 400, 5000),
];

// ---------------------------------------------------------------------------
// sub_49ECA0 -- leading-token copy and TAB -> three spaces
// ---------------------------------------------------------------------------

pub const R631KB_49ECA0_REPLACEMENT: &str = "   ";
pub const R631KB_49ECA0_REPLACEMENT_VA: u32 = 0x0059_7995;

pub fn r631kb_49eca0(input: &str) -> (String, u32) {
    let all = input.as_bytes();
    let n = all.iter().position(|&b| b == 0).unwrap_or(all.len());
    let bytes = &all[..n];
    let mut out: Vec<u8> = Vec::new();
    let mut len = 0usize;
    if let Some(&first) = bytes.first() {
        if first == 13 {
            out.push(13);
            if bytes.len() > 1 {
                out.push(bytes[1]);
            }
            len = 2;
        } else if first == 10 {
            // LABEL_11 stops immediately on LF.
        } else if first == 32 || first == 9 {
            while len < bytes.len() && (bytes[len] == 32 || bytes[len] == 9) {
                out.push(bytes[len]);
                len += 1;
            }
        } else {
            while len < bytes.len() && !matches!(bytes[len], 0 | 32 | 9 | 13 | 10) {
                out.push(bytes[len]);
                len += 1;
            }
        }
    }
    let mut s = String::from_utf8_lossy(&out).into_owned();
    while let Some(pos) = s.find('\t') {
        s.replace_range(pos..pos + 1, R631KB_49ECA0_REPLACEMENT);
    }
    (s, len as u32)
}

pub const R631KB_49ECA0_CASES: &[(&str, &str, u32)] = &[
    ("", "", 0),
    ("\t", "   ", 1),
    ("\t\t", "      ", 2),
    (" \ta", "    ", 2),
    ("  abc", "  ", 2),
    ("abc def", "abc", 3),
    ("abc\tdef\tghi", "abc", 3),
    ("\nrest", "", 0),
    ("\r\nabc", "\r\n", 2),
    ("\rabc", "\ra", 2),
    ("\r\tabc", "\r   ", 2),
    ("\r", "\r", 2),
    ("123", "123", 3),
];

// ---------------------------------------------------------------------------
// sub_4EDD70 -- CARS.FCE colour-channel extraction
// ---------------------------------------------------------------------------

pub const R631KB_4EDD70_NAME_FMT: &str = "%s.viv";
pub const R631KB_4EDD70_FCE_NAME: &str = "car.fce";
pub const R631KB_4EDD70_MRC_FILE: &str = "\\nfs4\\game\\mrc.c";
pub const R631KB_4EDD70_ERR_FMT: &str = "%s(%d)\n";
pub const R631KB_4EDD70_ERR_LINE: u32 = 676;
pub const R631KB_4EDD70_TAG_OFF: u32 = 0x820;
pub const R631KB_4EDD70_SAMPLE_OFF: u32 = 0x824;
pub const R631KB_4EDD70_SAMPLE_COUNT: usize = 16;
pub const R631KB_4EDD70_SAMPLE_STRIDE: usize = 4;
pub const R631KB_4EDD70_EXTRA_OFF: u32 = 0x4C;
pub const R631KB_4EDD70_EXTRA_BYTES: u32 = 12;
pub const R631KB_4EDD70_OUT_COLS: [usize; 4] = [0, 4, 8, 12];

pub fn r631kb_4edd70_take(count: i32) -> usize {
    (count.max(0) as usize).min(R631KB_4EDD70_SAMPLE_COUNT)
}

/// Calls the shared `sub_4EE210` HSV model on one 4-byte sample and keeps the
/// low byte of each of its four output dwords (columns 0/4/8/12).
pub fn r631kb_4edd70_pack(sample: [u8; 4]) -> [u8; 4] {
    let mut out = [0i32; 4];
    crate::retail_align_batch221::sub_4ee210_hsv(
        [
            i32::from(sample[0]),
            i32::from(sample[1]),
            i32::from(sample[2]),
            i32::from(sample[3]),
        ],
        &mut out,
    );
    let _ = R631KB_4EDD70_OUT_COLS;
    [out[0] as u8, out[1] as u8, out[2] as u8, out[3] as u8]
}

pub const R631KB_4EDD70_PACK_CASES: &[([u8; 4], [u8; 4])] = &[
    ([0, 255, 255, 42], [255, 0, 0, 42]),
    ([85, 255, 255, 7], [2, 255, 0, 7]),
];

// ---------------------------------------------------------------------------
// sub_52CB10 -- stream chunk header step
// ---------------------------------------------------------------------------

pub const R631KB_52CB10_PTR: u32 = 0x44;
pub const R631KB_52CB10_END: u32 = 0x48;
pub const R631KB_52CB10_STATE_PTR: u32 = 0x50;
pub const R631KB_52CB10_AREA_BASE: u32 = 0x18;
pub const R631KB_52CB10_TOTAL: u32 = 0x3C;
pub const R631KB_52CB10_THRESHOLD: u32 = 0x34;
pub const R631KB_52CB10_PENDING: u32 = 0x38;
pub const R631KB_52CB10_STATE_TARGET: u32 = 0x120;
pub const R631KB_52CB10_HEADER: u32 = 8;
pub const R631KB_52CB10_SIZE_MASK: u32 = 0xFF00_0000;
pub const R631KB_52CB10_CANCEL_MODE: u32 = 4;
pub const R631KB_52CB10_MINUS_TWO: u32 = 0xFFFF_FFFE;
pub const R631KB_52CB10_MESSAGES: [&str; 2] = [
    "STREAM - invalid chunk file (chunk too large)\n",
    "STREAM - chunk received at abort tap\n",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R631Kb52Outcome {
    NeedMore,
    Blocked,
    Complete,
    Cancelled,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R631Kb52Input {
    pub available: u32,
    pub size: u32,
    pub lookup: i32,
    pub mode: u32,
    pub first_dword: u32,
    pub target: u32,
    pub total_before: u32,
    pub threshold: u32,
    pub pending_before: bool,
    pub area_accum_before: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R631Kb52Step {
    pub outcome: R631Kb52Outcome,
    pub consumed: u32,
    pub total: u32,
    pub area_accum: u32,
    pub area_ptr_set: bool,
    pub pending: bool,
    pub first_dword: u32,
    pub tagged_size: u32,
    pub logged_minus_two: bool,
}

pub fn r631kb_52cb10_area_index(lookup: u32, base: u32) -> u32 {
    16 * lookup - 16 + base
}

pub fn r631kb_52cb10_step(input: &R631Kb52Input) -> R631Kb52Step {
    let untouched = R631Kb52Step {
        outcome: R631Kb52Outcome::NeedMore,
        consumed: 0,
        total: input.total_before,
        area_accum: input.area_accum_before,
        area_ptr_set: false,
        pending: input.pending_before,
        first_dword: input.first_dword,
        tagged_size: input.size,
        logged_minus_two: false,
    };
    if input.available < R631KB_52CB10_HEADER {
        return untouched;
    }
    if input.size & R631KB_52CB10_SIZE_MASK != 0 {
        return R631Kb52Step {
            outcome: R631Kb52Outcome::Error,
            ..untouched
        };
    }
    if input.size > input.available {
        return R631Kb52Step {
            outcome: R631Kb52Outcome::Blocked,
            ..untouched
        };
    }
    let mut out = untouched;
    if input.lookup >= 0 {
        out.tagged_size = input.size | ((input.lookup as u32) << 24);
        if input.mode != R631KB_52CB10_CANCEL_MODE {
            out.area_accum = input.area_accum_before.wrapping_add(input.size);
            out.area_ptr_set = input.area_accum_before == 0;
            out.consumed = input.size;
            out.total = input.total_before.wrapping_add(input.size);
            if input.total_before < input.threshold && out.total >= input.threshold {
                out.pending = false;
            }
        }
        out.outcome = if input.mode == R631KB_52CB10_CANCEL_MODE {
            R631Kb52Outcome::Cancelled
        } else if input.first_dword == input.target {
            R631Kb52Outcome::Complete
        } else {
            R631Kb52Outcome::NeedMore
        };
    } else {
        out.logged_minus_two = input.lookup == -2;
        if input.mode != R631KB_52CB10_CANCEL_MODE {
            out.first_dword = R631KB_52CB10_MINUS_TWO;
            out.consumed = input.size;
        }
        out.outcome = if input.mode == R631KB_52CB10_CANCEL_MODE {
            R631Kb52Outcome::Cancelled
        } else if out.first_dword == input.target {
            R631Kb52Outcome::Complete
        } else {
            R631Kb52Outcome::NeedMore
        };
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R631Kb52Expected {
    pub outcome: R631Kb52Outcome,
    pub consumed: u32,
    pub total: u32,
    pub area_accum: u32,
    pub area_ptr_set: bool,
    pub pending: bool,
    pub first_dword: u32,
    pub tagged_size: u32,
    pub logged_minus_two: bool,
}

pub const R631KB_52CB10_CASES: &[(R631Kb52Input, R631Kb52Expected)] = &[
    (
        R631Kb52Input {
            available: 4,
            size: 16,
            lookup: 1,
            mode: 0,
            first_dword: 7,
            target: 9,
            total_before: 0,
            threshold: 10,
            pending_before: true,
            area_accum_before: 0,
        },
        R631Kb52Expected {
            outcome: R631Kb52Outcome::NeedMore,
            consumed: 0,
            total: 0,
            area_accum: 0,
            area_ptr_set: false,
            pending: true,
            first_dword: 7,
            tagged_size: 16,
            logged_minus_two: false,
        },
    ),
    (
        R631Kb52Input {
            available: 32,
            size: 0x0100_0000,
            lookup: 1,
            mode: 0,
            first_dword: 7,
            target: 9,
            total_before: 0,
            threshold: 10,
            pending_before: true,
            area_accum_before: 0,
        },
        R631Kb52Expected {
            outcome: R631Kb52Outcome::Error,
            consumed: 0,
            total: 0,
            area_accum: 0,
            area_ptr_set: false,
            pending: true,
            first_dword: 7,
            tagged_size: 0x0100_0000,
            logged_minus_two: false,
        },
    ),
    (
        R631Kb52Input {
            available: 8,
            size: 16,
            lookup: 1,
            mode: 0,
            first_dword: 7,
            target: 9,
            total_before: 0,
            threshold: 10,
            pending_before: true,
            area_accum_before: 0,
        },
        R631Kb52Expected {
            outcome: R631Kb52Outcome::Blocked,
            consumed: 0,
            total: 0,
            area_accum: 0,
            area_ptr_set: false,
            pending: true,
            first_dword: 7,
            tagged_size: 16,
            logged_minus_two: false,
        },
    ),
    (
        R631Kb52Input {
            available: 32,
            size: 16,
            lookup: 1,
            mode: 0,
            first_dword: 7,
            target: 9,
            total_before: 0,
            threshold: 10,
            pending_before: true,
            area_accum_before: 0,
        },
        R631Kb52Expected {
            outcome: R631Kb52Outcome::NeedMore,
            consumed: 16,
            total: 16,
            area_accum: 16,
            area_ptr_set: true,
            pending: false,
            first_dword: 7,
            tagged_size: 0x0100_0010,
            logged_minus_two: false,
        },
    ),
    (
        R631Kb52Input {
            available: 32,
            size: 16,
            lookup: 1,
            mode: 0,
            first_dword: 9,
            target: 9,
            total_before: 0,
            threshold: 10,
            pending_before: true,
            area_accum_before: 0,
        },
        R631Kb52Expected {
            outcome: R631Kb52Outcome::Complete,
            consumed: 16,
            total: 16,
            area_accum: 16,
            area_ptr_set: true,
            pending: false,
            first_dword: 9,
            tagged_size: 0x0100_0010,
            logged_minus_two: false,
        },
    ),
    (
        R631Kb52Input {
            available: 32,
            size: 16,
            lookup: 1,
            mode: 4,
            first_dword: 9,
            target: 9,
            total_before: 0,
            threshold: 10,
            pending_before: true,
            area_accum_before: 0,
        },
        R631Kb52Expected {
            outcome: R631Kb52Outcome::Cancelled,
            consumed: 0,
            total: 0,
            area_accum: 0,
            area_ptr_set: false,
            pending: true,
            first_dword: 9,
            tagged_size: 0x0100_0010,
            logged_minus_two: false,
        },
    ),
    (
        R631Kb52Input {
            available: 32,
            size: 16,
            lookup: -2,
            mode: 0,
            first_dword: 5,
            target: 0xFFFF_FFFE,
            total_before: 0,
            threshold: 10,
            pending_before: true,
            area_accum_before: 0,
        },
        R631Kb52Expected {
            outcome: R631Kb52Outcome::Complete,
            consumed: 16,
            total: 0,
            area_accum: 0,
            area_ptr_set: false,
            pending: true,
            first_dword: 0xFFFF_FFFE,
            tagged_size: 16,
            logged_minus_two: true,
        },
    ),
    (
        R631Kb52Input {
            available: 32,
            size: 16,
            lookup: -1,
            mode: 0,
            first_dword: 5,
            target: 9,
            total_before: 0,
            threshold: 10,
            pending_before: true,
            area_accum_before: 0,
        },
        R631Kb52Expected {
            outcome: R631Kb52Outcome::NeedMore,
            consumed: 16,
            total: 0,
            area_accum: 0,
            area_ptr_set: false,
            pending: true,
            first_dword: 0xFFFF_FFFE,
            tagged_size: 16,
            logged_minus_two: false,
        },
    ),
    (
        R631Kb52Input {
            available: 32,
            size: 16,
            lookup: -2,
            mode: 4,
            first_dword: 5,
            target: 0xFFFF_FFFE,
            total_before: 0,
            threshold: 10,
            pending_before: true,
            area_accum_before: 0,
        },
        R631Kb52Expected {
            outcome: R631Kb52Outcome::Cancelled,
            consumed: 0,
            total: 0,
            area_accum: 0,
            area_ptr_set: false,
            pending: true,
            first_dword: 5,
            tagged_size: 16,
            logged_minus_two: true,
        },
    ),
    (
        R631Kb52Input {
            available: 32,
            size: 16,
            lookup: 1,
            mode: 0,
            first_dword: 7,
            target: 9,
            total_before: 20,
            threshold: 10,
            pending_before: true,
            area_accum_before: 4,
        },
        R631Kb52Expected {
            outcome: R631Kb52Outcome::NeedMore,
            consumed: 16,
            total: 36,
            area_accum: 20,
            area_ptr_set: false,
            pending: true,
            first_dword: 7,
            tagged_size: 0x0100_0010,
            logged_minus_two: false,
        },
    ),
];

// ---------------------------------------------------------------------------
// sub_4F25A0 -- server list registration
// ---------------------------------------------------------------------------

pub const R631KB_4F25A0_COUNT: u32 = 0x0082_3DFC;
pub const R631KB_4F25A0_FEATURE: u32 = 0x0082_3E04;
pub const R631KB_4F25A0_ENTRY: u32 = 0x0082_3E08;
pub const R631KB_4F25A0_ENTRY_BYTES: u32 = 44;
pub const R631KB_4F25A0_NAME_END: u32 = 0x0082_3E16; // entry + 0x0E
pub const R631KB_4F25A0_KIND: u32 = 0x0082_3E18; // entry + 0x10
pub const R631KB_4F25A0_FIELD14: u32 = 0x0082_3E1C; // entry + 0x14
pub const R631KB_4F25A0_CONFIG: u32 = 0x005B_D04C;
pub const R631KB_4F25A0_CONFIG_OFFSET: u32 = 0x18;
pub const R631KB_4F25A0_CONFIG_BYTES: u32 = 16;
pub const R631KB_4F25A0_NAME_MAX: u32 = 15;
pub const R631KB_4F25A0_RET_MUL: u32 = 11;
pub const R631KB_4F25A0_TCP: (&str, u32) = ("TCP", 2);
pub const R631KB_4F25A0_EA_NPS: (&str, u32) = ("EA NPS", 3);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R631Kb4FSlot {
    pub index: u32,
    pub kind: u32,
    pub name: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R631Kb4FOut {
    pub entries: Vec<R631Kb4FSlot>,
    pub end_index: u32,
    pub ret: u32,
}

pub fn r631kb_4f25a0_register(opened: bool, feature: bool, second_ok: bool) -> R631Kb4FOut {
    let mut entries = Vec::new();
    let mut index = 0u32;
    if !opened {
        return R631Kb4FOut {
            entries,
            end_index: 0,
            ret: 0,
        };
    }
    if feature {
        entries.push(R631Kb4FSlot {
            index,
            kind: R631KB_4F25A0_TCP.1,
            name: R631KB_4F25A0_TCP.0,
        });
        index += 1;
    }
    if second_ok {
        let old = index;
        entries.push(R631Kb4FSlot {
            index: old,
            kind: R631KB_4F25A0_EA_NPS.1,
            name: R631KB_4F25A0_EA_NPS.0,
        });
        index += 1;
        return R631Kb4FOut {
            entries,
            end_index: index,
            ret: old * R631KB_4F25A0_RET_MUL,
        };
    }
    R631Kb4FOut {
        entries,
        end_index: 0,
        ret: 0,
    }
}

/// `(opened, feature, second_ok, entry_count, end_index, ret)`.
pub const R631KB_4F25A0_CASES: &[(bool, bool, bool, usize, u32, u32)] = &[
    (false, true, true, 0, 0, 0),
    (true, true, true, 2, 2, 11),
    (true, true, false, 1, 0, 0),
    (true, false, true, 1, 1, 0),
    (true, false, false, 0, 0, 0),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn obs(label: &str) -> [u32; 7] {
        R631KB_U32_OBS
            .iter()
            .find(|o| o.0 == label)
            .unwrap_or_else(|| panic!("missing obs {label}"))
            .2
    }

    #[test]
    fn r631kb_code_pins_total() {
        assert_eq!(R631KB_FUNCS.len(), 12);
        let mut total = 0u32;
        let mut shas = BTreeSet::new();
        let mut names = BTreeSet::new();
        for f in R631KB_FUNCS.iter() {
            assert!(f.size >= 479 && f.size <= 495);
            assert!(f.test.starts_with("r631kb_"));
            assert_eq!(f.sha256.len(), 64);
            assert!(shas.insert(f.sha256));
            assert!(names.insert(f.name));
            assert_ne!(f.fnv64, 0);
            total += u32::from(f.size);
        }
        assert_eq!(total, R631KB_TOTAL_BYTES);
        assert_eq!(R631KB_TOTAL_BYTES, 5839);
        let sizes: Vec<u16> = R631KB_FUNCS.iter().map(|f| f.size).collect();
        assert_eq!(
            sizes,
            vec![479, 481, 483, 483, 484, 485, 485, 487, 489, 494, 494, 495]
        );
        assert_eq!(
            R631KB_FUNCS[0].sha256,
            "5eae2cc22284c6647a20d612259693f8324c343c130cad5599e7ad1843b017c7"
        );
        assert_eq!(R631KB_FUNCS[0].fnv64, 0xCA88_9CA4_94C3_B795);
        assert_eq!(
            R631KB_FUNCS[11].sha256,
            "e6bd0122313175cebbee1221c13e70452b5f48729c7d9dd8c166b466295dd072"
        );
        assert_eq!(R631KB_FUNCS[11].fnv64, 0x75E4_B631_5AE2_3C9B);
        let mut labels = BTreeSet::new();
        for o in R631KB_U32_OBS.iter() {
            assert!(labels.insert(o.0), "duplicate obs {}", o.0);
        }
        assert!(R631KB_U32_OBS.len() >= 50);
    }

    #[test]
    fn r631kb_5408e0_brightness_alloc() {
        assert_eq!(obs("7C4D04"), [2; 7]);
        assert_eq!(obs("7C4D00"), [7; 7]);
        assert_eq!(obs("8B0F84"), [0xFF; 7]);
        assert_eq!(obs("8B0F88"), [0xFF; 7]);
        assert_eq!(obs("8B0F98"), [1; 7]);
        assert_eq!(R631KB_5408E0_PLAN_BYTES, 112);
        assert_eq!(R631KB_5408E0_PLAN_ALIGN, 16);
        assert_eq!(R631KB_5408E0_PLAN_NAME, "");
        let names: Vec<&str> = R631KB_5408E0_ALLOCS.iter().map(|a| a.1).collect();
        assert_eq!(names, vec!["shp1", "", "", ""]);
        let sizes: Vec<u32> = R631KB_5408E0_ALLOCS.iter().map(|a| a.2).collect();
        assert_eq!(sizes, vec![5, 5, 260, 260]);
        assert_eq!(sizes.iter().sum::<u32>(), 530);
        let fields: Vec<u32> = R631KB_5408E0_ALLOCS.iter().map(|a| a.0).collect();
        assert_eq!(fields, vec![0x60, 0x68, 0x64, 0x6C]);
        for &(progress, gate_zero, want84, want88, want_alloc) in R631KB_5408E0_CASES {
            let got = r631kb_5408e0_brightness(progress, gate_zero);
            assert_eq!(got, (want84, want88, want_alloc), "progress {progress}");
        }
    }

    #[test]
    fn r631kb_584a28_bit_window() {
        assert_eq!(obs("7C4D04"), [2; 7]); // shared snapshot dword set
        assert_eq!(R631KB_584A28_STRIDE, 28);
        assert_eq!(R631KB_584A28_PHASE_NUM, 15);
        assert_eq!(R631KB_584A28_LOOKAHEAD, 27);
        for &(name, off) in R631KB_584A28_FIELDS {
            assert!(matches!(
                (name, off),
                ("ptr", 12)
                    | ("slot", 24)
                    | ("stride", 28)
                    | ("cap", 32)
                    | ("cursor", 34)
                    | ("avail", 36)
                    | ("bits", 38)
                    | ("word4", 4)
                    | ("word6", 6)
                    | ("word148", 148)
                    | ("word150", 150)
            ));
        }
        for &(slot, want) in R631KB_584A28_PHASE_CASES {
            assert_eq!(r631kb_584a28_phase(slot), want, "slot {slot}");
        }
        for &(slot, limit, want_words, want_bits) in R631KB_584A28_REFILL_CASES {
            assert_eq!(r631kb_584a28_refill(slot, limit), (want_words, want_bits));
        }
        for &(slot, cap, want) in R631KB_584A28_NEED_CASES {
            assert_eq!(r631kb_584a28_need_refill(slot, cap), want);
        }
        for &(avail, req, want_avail, want_req) in R631KB_584A28_CONSUME_CASES {
            assert_eq!(r631kb_584a28_consume(avail, req), (want_avail, want_req));
        }
        for &(request, want) in &[(3, 6), (0, 0), (-2, -4)] {
            assert_eq!(r631kb_584a28_tail_bytes(request), want);
        }
    }

    #[test]
    fn r631kb_48ef10_ini_lines() {
        assert_eq!(obs("728CF0"), [0; 7]);
        assert_eq!(obs("728CF0_LAST"), [0; 7]);
        assert_eq!(R631KB_48EF10_TEMPLATE_BYTES, 1282);
        assert_eq!(R631KB_48EF10_TEMPLATE_VA, 0x0072_8CF0);
        for &(line, want) in R631KB_48EF10_CASES {
            let got = r631kb_48ef10_parse_line(line);
            match want {
                Some((k, v)) => {
                    assert_eq!(got, Some((k.to_string(), v.to_string())), "line {line:?}")
                }
                None => assert_eq!(got, None, "line {line:?}"),
            }
        }
        assert_eq!(
            r631kb_48ef10_first(&["; x", "", " key\t=\tvalue \r\n", "later=2"]),
            (3, Some(("key".to_string(), "value ".to_string())))
        );
        assert_eq!(
            r631kb_48ef10_first(&["k=v", "a=b"]),
            (1, Some(("k".into(), "v".into())))
        );
        assert_eq!(r631kb_48ef10_first(&[";only", "bad"]), (2, None));
        assert_eq!(r631kb_48ef10_first(&[]), (0, None));
    }

    #[test]
    fn r631kb_4964f0_config_keys() {
        assert_eq!(obs("729290"), [0, 0, 0, 0, 0, 0x0321_D740, 0]);
        assert_eq!(obs("72ADA0"), [0; 7]);
        assert_eq!(obs("72ADF8"), [0; 7]);
        assert_eq!(obs("72ADB4_0"), [0; 7]);
        assert_eq!(obs("72ADB4_15"), [0; 7]);
        assert_eq!(obs("72AD94"), [0; 7]);
        assert_eq!(
            r631kb_4964f0_base_keys(0)[0],
            ("pb03", 0x005B_81D8, 0x0072_ADA0)
        );
        assert_eq!(
            r631kb_4964f0_base_keys(0x10)[0],
            ("dgc2", 0x0059_75C2, 0x0072_ADA0)
        );
        assert_eq!(
            r631kb_4964f0_base_keys(0x10)[2],
            ("cabr", 0x0059_75CC, 0x0072_ADA8)
        );
        assert_eq!(R631KB_4964F0_PB00, ("pb00", 0x005B_81C0, 0x0072_ADAC));
        assert_eq!(R631KB_4964F0_PB04, ("pb04", 0x005B_81C8, 0x0072_ADB0));
        assert_eq!(R631KB_4964F0_PB04_ALT, 0x0072_ADF8);
        assert_eq!(R631KB_4964F0_CIRCUIT[0], ("llb1", 0x0059_75E2, 0x0072_AD94));
        assert_eq!(R631KB_4964F0_CIRCUIT[2], ("glvb", 0x0059_75EC, 0x0072_AD9C));
        assert_eq!(R631KB_4964F0_CIRCUIT_PROBE, ("cr_upgrd", 0x0059_75F1));
        assert_eq!(R631KB_4964F0_GOLD, ("gold", 0x0059_75FA));
        assert_eq!(R631KB_4964F0_HIGH_FMT, "hi%02d");
        assert_eq!(R631KB_4964F0_HIGH_BASE, 0x0072_ADB4);
        assert_eq!(R631KB_4964F0_HIGH_COUNT, 16);
        assert_eq!(R631KB_4964F0_RETURN, 15);
        assert_eq!(R631KB_4964F0_MATCH_EDX, 0xFFEC_D92E);
        assert_eq!(r631kb_4964f0_hi_key(0), "hi01");
        assert_eq!(r631kb_4964f0_hi_key(15), "hi16");
        assert_eq!(r631kb_4964f0_read_count(0, false), 21);
        assert_eq!(r631kb_4964f0_read_count(0x10, false), 21);
        assert_eq!(r631kb_4964f0_read_count(0x20, false), 24);
        assert_eq!(r631kb_4964f0_read_count(0x20, true), 25);
        assert_eq!(r631kb_4964f0_read_count(0x30, true), 25);
    }

    #[test]
    fn r631kb_44bb90_gate_slots() {
        assert_eq!(obs("59328D_LO"), [0xCCCC_CCCD; 7]);
        assert_eq!(obs("59328D_HI"), [0x3FEC_CCCC; 7]);
        assert_eq!(f64::from_bits(R631KB_44BB90_LIMIT_BITS), 0.9);
        for c in R631KB_44BB90_CASES {
            let got = r631kb_44bb90_step(c.flag, c.mask, c.count, c.word420, c.speed);
            assert_eq!(got.mask, c.out_mask);
            assert_eq!(got.count, c.out_count);
            assert_eq!(got.object_event, c.object_event);
            assert_eq!(got.action_bits, c.action_bits);
            assert_eq!(got.enabled, c.enabled);
            let want_measure = if c.enabled { c.speed } else { 0.0 };
            assert_eq!(got.measures, [want_measure; 4]);
        }
    }

    #[test]
    fn r631kb_513c90_finish_paths() {
        assert_eq!(obs("7C3C1C"), [0; 7]);
        assert_eq!(obs("7C3C3C"), [0; 7]);
        assert_eq!(obs("85356C"), [0; 7]);
        assert_eq!(obs("85358C"), [0; 7]);
        assert_eq!(obs("853568"), [0; 7]);
        for &(path, want_ret, want_flag, want_calls) in R631KB_513C90_PATHS {
            assert_eq!(
                r631kb_513c90_outcome(path),
                (want_ret, want_flag, want_calls)
            );
        }
        let success = r631kb_513c90_outcome(R631Kb513Path::FinalSuccess);
        assert_eq!(success.0, 5);
        assert_eq!(success.1, 1);
        assert_eq!(
            success.2 & R631KB_513C90_CALL_517980,
            R631KB_513C90_CALL_517980
        );
        assert_eq!(success.2 & R631KB_513C90_CALL_517680, 0);
        let drain_fail = r631kb_513c90_outcome(R631Kb513Path::DrainPollFail);
        assert_eq!(
            drain_fail.2,
            R631KB_513C90_CALL_517980 | R631KB_513C90_CALL_517360
        );
    }

    #[test]
    fn r631kb_573950_row_table() {
        assert_eq!(obs("5C3D1C"), [1; 7]);
        assert_eq!(obs("5C3D20"), [0; 7]);
        assert_eq!(obs("5C3D58"), [0; 7]);
        assert_eq!(obs("5C3DAC"), [0; 7]);
        assert_ne!(obs("9E7FA0")[0], 0);
        assert_eq!(R631KB_573950_ROWS, 8);
        assert_eq!(R631KB_573950_STRIDE_DWORDS, 35);
        assert_eq!(R631KB_573950_STRIDE_BYTES, 140);
        assert_eq!(
            R631KB_573950_TABLE_BASE + R631KB_573950_STRIDE_BYTES,
            0x005C_3DAC
        );
        for a1 in 0..8i32 {
            assert_eq!(r631kb_573950_index(a1), a1 as u32);
        }
        assert_eq!(r631kb_573950_index(-1), 0);
        assert_eq!(r631kb_573950_index(8), 0);
        assert_eq!(r631kb_573950_index(i32::MAX), 0);
        let mut srcs = BTreeSet::new();
        let mut dsts = BTreeSet::new();
        for &(src, dst) in R631KB_573950_FIELDS {
            assert_eq!(src % 4, 0);
            assert!(src < 35 * 4);
            assert!(srcs.insert(src));
            assert!(dsts.insert(dst));
        }
        assert_eq!(R631KB_573950_FIELDS.len(), 34);
        assert!(!srcs.contains(&0x38));
        assert_eq!(R631KB_573950_FIELDS[0], (0x00, 0x005C_3D18));
        assert_eq!(R631KB_573950_FIELDS[33], (0x88, 0x009E_7FA4));
        assert_eq!(R631KB_573950_FIELDS[0].1, R631KB_573950_FIRST_GLOBAL);
        let mut row = [0u32; 35];
        for (i, v) in row.iter_mut().enumerate() {
            *v = 0x1000 + i as u32;
        }
        let mapped = r631kb_573950_map_row(&row);
        for (i, &(src, dst)) in R631KB_573950_FIELDS.iter().enumerate() {
            assert_eq!(mapped[i], (dst, row[(src / 4) as usize]));
        }
        let ret_idx = (R631KB_573950_RETURN_SRC / 4) as usize;
        assert_eq!(row[ret_idx], 0x1000 + 34);
        assert_eq!(r631kb_573950_row_base(1), 0x005C_3DAC);
    }

    #[test]
    fn r631kb_4c0440_heading_limits() {
        assert_eq!(obs("598BF8"), [0x4000_0000; 7]);
        assert_eq!(obs("598BFC"), [0x4334_0000; 7]);
        assert_eq!(obs("598C00_LO"), [0; 7]);
        assert_eq!(obs("598C00_HI"), [0x4051_8000; 7]);
        assert_eq!(obs("5A9E78_LO"), [0x8DCD_99B8; 7]);
        assert_eq!(obs("5A9E78_HI"), [0x3FC4_5F30; 7]);
        assert_eq!(f32::from_bits(0x4000_0000), 2.0);
        assert_eq!(f32::from_bits(0x4334_0000), 180.0);
        assert_eq!(f64::from_bits(0x4051_8000_0000_0000), 70.0);
        assert_eq!(
            f64::from_bits(((0x3FC4_5F30u64) << 32) | 0x8DCD_99B8),
            0.159154958
        );
        assert_eq!(R631KB_4C0440_TURN_SCALE, 0.159154958);
        for &(x, z, want) in R631KB_4C0440_HEADING_CASES {
            assert_eq!(r631kb_4c0440_heading_deg(x, z), want, "x {x} z {z}");
        }
        for &(a5, want_pressure, want_height) in R631KB_4C0440_PRESSURE_CASES {
            assert_eq!(r631kb_4c0440_pressure(a5), want_pressure);
            assert_eq!(r631kb_4c0440_height(a5), want_height);
        }
        assert_eq!(
            r631kb_4c0440_rotate(
                [1.0, 2.0, 3.0],
                [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]
            ),
            [1.0, 2.0, 3.0]
        );
        assert_eq!(
            r631kb_4c0440_rotate(
                [1.0, 2.0, 3.0],
                [0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0]
            ),
            [3.0, 2.0, 1.0]
        );
        assert!(!r631kb_4c0440_tail_call(0x10000, 0));
        assert!(r631kb_4c0440_tail_call(0x20000, 0));
        assert!(!r631kb_4c0440_tail_call(0x10001, 0));
        assert!(r631kb_4c0440_tail_call(0x10000, 1));
        assert!(!r631kb_4c0440_tail_call(0x10000, 0x8000_0000));
    }

    #[test]
    fn r631kb_49eca0_tab_prefix() {
        assert_eq!(obs("597995"), [0x0020_2020; 7]);
        assert_eq!(R631KB_49ECA0_REPLACEMENT, "   ");
        assert_eq!(R631KB_49ECA0_REPLACEMENT.len(), 3);
        for &(input, want_out, want_len) in R631KB_49ECA0_CASES {
            let (out, len) = r631kb_49eca0(input);
            assert_eq!(out, want_out, "input {input:?}");
            assert_eq!(len, want_len, "input {input:?}");
        }
    }

    #[test]
    fn r631kb_4edd70_fce_channels() {
        assert_eq!(obs("59A2AC"), [0x762E_7325; 7]);
        assert_eq!(obs("59A2B3"), [0x2E72_6163; 7]);
        assert_eq!(obs("59A2BB"), [0x7366_6E5C; 7]);
        assert_eq!(obs("59A2CC"), [0x2528_7325; 7]);
        assert_eq!(R631KB_4EDD70_NAME_FMT, "%s.viv");
        assert_eq!(R631KB_4EDD70_FCE_NAME, "car.fce");
        assert_eq!(R631KB_4EDD70_MRC_FILE, "\\nfs4\\game\\mrc.c");
        assert_eq!(R631KB_4EDD70_ERR_FMT, "%s(%d)\n");
        assert_eq!(R631KB_4EDD70_ERR_LINE, 676);
        assert_eq!(R631KB_4EDD70_TAG_OFF, 2080);
        assert_eq!(R631KB_4EDD70_SAMPLE_OFF, 2084);
        assert_eq!(R631KB_4EDD70_SAMPLE_OFF - R631KB_4EDD70_TAG_OFF, 4);
        assert_eq!(R631KB_4EDD70_SAMPLE_COUNT * R631KB_4EDD70_SAMPLE_STRIDE, 64);
        assert_eq!(R631KB_4EDD70_EXTRA_OFF, 76);
        assert_eq!(R631KB_4EDD70_EXTRA_BYTES, 12);
        assert_eq!(R631KB_4EDD70_OUT_COLS, [0, 4, 8, 12]);
        assert_eq!(r631kb_4edd70_take(-1), 0);
        assert_eq!(r631kb_4edd70_take(0), 0);
        assert_eq!(r631kb_4edd70_take(1), 1);
        assert_eq!(r631kb_4edd70_take(16), 16);
        assert_eq!(r631kb_4edd70_take(17), 16);
        for &(sample, want) in R631KB_4EDD70_PACK_CASES {
            assert_eq!(r631kb_4edd70_pack(sample), want, "sample {sample:?}");
        }
    }

    #[test]
    fn r631kb_52cb10_stream_chunk() {
        assert_eq!(obs("59F0B0"), [0x4552_5453; 7]);
        assert_eq!(obs("59F0DF"), [0x4552_5453; 7]);
        assert_eq!(R631KB_52CB10_HEADER, 8);
        assert_eq!(R631KB_52CB10_SIZE_MASK, 0xFF00_0000);
        assert_eq!(R631KB_52CB10_CANCEL_MODE, 4);
        assert_eq!(r631kb_52cb10_area_index(1, 100), 100);
        assert_eq!(r631kb_52cb10_area_index(2, 100), 116);
        assert_eq!(r631kb_52cb10_area_index(4, 0), 48);
        assert_eq!(R631KB_52CB10_MESSAGES[0].len(), 46);
        assert_eq!(R631KB_52CB10_MESSAGES[1].len(), 37);
        for (i, &(input, want)) in R631KB_52CB10_CASES.iter().enumerate() {
            let got = r631kb_52cb10_step(&input);
            assert_eq!(got.outcome, want.outcome, "case {i}");
            assert_eq!(got.consumed, want.consumed, "case {i}");
            assert_eq!(got.total, want.total, "case {i}");
            assert_eq!(got.area_accum, want.area_accum, "case {i}");
            assert_eq!(got.area_ptr_set, want.area_ptr_set, "case {i}");
            assert_eq!(got.pending, want.pending, "case {i}");
            assert_eq!(got.first_dword, want.first_dword, "case {i}");
            assert_eq!(got.tagged_size, want.tagged_size, "case {i}");
            assert_eq!(got.logged_minus_two, want.logged_minus_two, "case {i}");
        }
    }

    #[test]
    fn r631kb_4f25a0_server_entries() {
        assert_eq!(obs("823DFC"), [0; 7]);
        assert_eq!(obs("823E04"), [0; 7]);
        assert_eq!(obs("823E08"), [0; 7]);
        assert_eq!(obs("823E16"), [0; 7]);
        assert_eq!(obs("823E18"), [0; 7]);
        assert_eq!(obs("823E1C"), [0; 7]);
        assert_eq!(obs("5BD04C"), [0xF784_E080; 7]);
        assert_eq!(obs("5BD050"), [0x11D0_575D; 7]);
        assert_eq!(obs("5BD054"), [0xA000_569E; 7]);
        assert_eq!(obs("5BD058"), [0xB32B_CE24; 7]);
        assert_eq!(obs("59A38E"), [0x0050_4354; 7]);
        assert_eq!(obs("59A392"), [0x4E20_4145; 7]);
        assert_eq!(R631KB_4F25A0_ENTRY_BYTES, 44);
        assert_eq!(R631KB_4F25A0_NAME_END - R631KB_4F25A0_ENTRY, 0x0E);
        assert_eq!(R631KB_4F25A0_KIND - R631KB_4F25A0_ENTRY, 0x10);
        assert_eq!(R631KB_4F25A0_FIELD14 - R631KB_4F25A0_ENTRY, 0x14);
        assert_eq!(R631KB_4F25A0_CONFIG_OFFSET, 0x18);
        assert_eq!(R631KB_4F25A0_CONFIG_BYTES, 16);
        assert_eq!(R631KB_4F25A0_NAME_MAX, 15);
        assert_eq!(R631KB_4F25A0_RET_MUL, 11);
        assert_eq!(R631KB_4F25A0_TCP, ("TCP", 2));
        assert_eq!(R631KB_4F25A0_EA_NPS, ("EA NPS", 3));
        assert!(R631KB_4F25A0_TCP.0.len() < R631KB_4F25A0_NAME_MAX as usize);
        assert!(R631KB_4F25A0_EA_NPS.0.len() < R631KB_4F25A0_NAME_MAX as usize);
        for &(opened, feature, second_ok, count, end_index, ret) in R631KB_4F25A0_CASES {
            let got = r631kb_4f25a0_register(opened, feature, second_ok);
            assert_eq!(got.entries.len(), count);
            assert_eq!(got.end_index, end_index);
            assert_eq!(got.ret, ret);
            for (i, e) in got.entries.iter().enumerate() {
                assert_eq!(e.index, i as u32);
            }
            if opened && feature {
                assert_eq!(got.entries[0].kind, 2);
                assert_eq!(got.entries[0].name, "TCP");
            }
            if opened && second_ok {
                let last = got.entries.last().expect("EA entry");
                assert_eq!(last.kind, 3);
                assert_eq!(last.name, "EA NPS");
            }
        }
    }
}
