//! Round 629 Batch JK -- dump-numeric alignment of 12 functions (311..316 B, callers=2).
//!
//! Evidence is limited to the Hex-Rays decompilations under `re/decompiled/all/`, capstone
//! disassembly of the pinned ranges (kept next to the ledger under
//! `build/recon/agent_round629/batch_jk/asm/`), and the seven sparse, ranges-mapped dumps
//! loaded through `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`;
//! never raw VA indexing). All 12 code ranges are byte-identical in 7/7 dumps:
//! 3750 bytes = 4*311 + 3*312 + 3*313 + 315 + 316.
//!
//! This batch spans registry probing, a resource load with a `.fce` -> `.art` retry, the
//! x87 saturating predicate of a HUD value, a four-descriptor packet append, a race-mode
//! gate, two 2D text layouts, radar bit flags, a state dispatch table, an item timing tick,
//! the fixed-point sine-table projection helper and the join-server handshake.
//! Globals observed in the dumps sit next to the logic they feed; the pure arithmetic is
//! executable so branch order and wrap/truncation can be checked without the retail binary.

#![allow(dead_code)]

pub const R629JK_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R629JkFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R629JK_FUNCS: [R629JkFn; 12] = [
    R629JkFn {
        name: "sub_4FAC70",
        ea: 0x004F_AC70,
        size: 311,
        sha256: "3449e219d8eb519a1f1cdebabb2543cc6ec7969addf0c2dd43c4ea6d9e519e0d",
        fnv64: 0x64BA_2EAB_D6F0_3FA3,
        semantic: "RegOpenKeyExA(HKLM, SOFTWARE\\Electronic Arts\\Network Play System\\DLL, 0xF003F): name=off_5BD1B0[a1] (12 entries); 4FAAF0()==1 -> copy name, append _DEVELOP, query; ==1 -> 1, else 4FABF0(hk,name); RegCloseKey",
        test: "r629jk_4fac70_registry_paths",
    },
    R629JkFn {
        name: "sub_508C30",
        ea: 0x0050_8C30,
        size: 311,
        sha256: "179b7c35aacac7bb5fd43d9dab14864bd20643acf1d655c3ecd69ea33cddf68a",
        fnv64: 0x0D42_B2DC_5F3D_0D88,
        semantic: "copy cop.fce; 54C0B0(&v18): v19==0||v18==0 -> 0; 545990(v18), 548660; 4EF280(obj)!=0 -> name=cop.art, 54C0B0 again, 4EF730(obj, v19+a1, 0, 32) -> obj; else 545B30 free -> 0",
        test: "r629jk_508c30_art_retry",
    },
    R629JkFn {
        name: "sub_50BA00",
        ea: 0x0050_BA00,
        size: 311,
        sha256: "706327a76982c4cd0d198c51e38868bcc824985cc49f9cd9cf53a87471c358e9",
        fnv64: 0xF24B_8BD9_52D8_1B7A,
        semantic: "v7=f32[a1+4*a2+0x9A4]; pred = dword[a1+80*a2+0x328]!=0 && (byte[*(dword[a1+80*a2+0x32C])+8]&0x1F) in 1..=13; pred ? clamp((word[a1+0x1A4]!=0 || f32[a1+0x80]<0.9) ? f32[a1+0x80]*-0.15 : v7, -0.15, 0) : 0",
        test: "r629jk_50ba00_predicate_and_clamp",
    },
    R629JkFn {
        name: "sub_513260",
        ea: 0x0051_3260,
        size: 311,
        sha256: "43d8d970000791937d48a4fe4cb28498807115e44b23ced2cf71767466c7b449",
        fnv64: 0x11D6_0BEE_C431_B863,
        semantic: "if signed(dword_829074 + 128) < 122880: four 32-byte descriptors at &a1/&a9/&a17/&a25 -> 511C30(&v37), append v37 bytes at 82AE98[counter], counter+=v37; return last v37. Else 82909C=853B5C, 8290A0=1, return 853B5C",
        test: "r629jk_513260_packet_append",
    },
    R629JkFn {
        name: "sub_43C490",
        ea: 0x0043_C490,
        size: 312,
        sha256: "067cf4763b0a379301a6d32838d084167c4e65330a3e12dc6adfc7fe3da8a6cb",
        fnv64: 0x567A_50F6_3F99_C6BF,
        semantic: "853B64-192<=853B5C; v2=(7C4BEC==1)?a1&1:0; 43C610 item (dates: byte+6!=0, byte+0x1F8&2==0); 7C4BE4!=2; 661968[v2] not 1/2/3; 828FCC==0; v3=43DED0(), override if 661950[v2]->*==19 ? 660E88[v2]+368; return v3 in 1..=6",
        test: "r629jk_43c490_gate_and_mode",
    },
    R629JkFn {
        name: "sub_468360",
        ea: 0x0046_8360,
        size: 312,
        sha256: "ac613a828ffd7ac180d20d92b287bb3fde2ce2164a30bdf41756e3452e31d749",
        fnv64: 0x5A9C_C2E4_3246_D56C,
        semantic: "w12=word[a1+12], w14=word[a1+14]; color = a2 ? -1 : 0xFF34F9D5; 49F990(0,color); v13=byte[a1+94] ? (i16)49F240(a1[0x58],0)+10 : 0; 537A20(ecx=10, edx=w14+5, eax=w12+v13 or w12+2, ebx=11); word[a1+92] && copy L'x'@594164 -> 49F990(0,-1,'x', edx=v13+w12+4, ebx=w14+1); return 0",
        test: "r629jk_468360_hud_glyph",
    },
    R629JkFn {
        name: "sub_4D3110",
        ea: 0x004D_3110,
        size: 312,
        sha256: "a691a72642130011429122349bab543a1e74700f399747e3a33ed2f47588ddd3",
        fnv64: 0xB493_24C3_99AD_04F1,
        semantic: "trunc: r19=4.5*8+a4[1], r20=a4[0]; 0xFF084AC6 + font 7CB074 -> 530080(0x145,r19,r20), 52F670('/%d',a2); r19=trunc(a4[3]-w('/%d')-4.5*4), 0xFF808080 52F670(r19,r20); 52F950(7CB06C) -> w, r19=trunc(r19-w); r20=trunc(r20-4.5*3); 0xFFC0C0C0 52F670(r19,r20)",
        test: "r629jk_4d3110_hud_layout",
    },
    R629JkFn {
        name: "sub_4668E0",
        ea: 0x0046_68E0,
        size: 313,
        sha256: "66fcf3d3b6c5863a652f70980c985146344d80f69f786883316bd719ac1ac258",
        fnv64: 0xA8EB_4ABC_6F55_9359,
        semantic: "dword_682B80=0; for idx in byte_6833C8 (while signed>=0): p=46DDA0(idx); p ? ((853B24!=0||7C4BE4>=2)&&682B80==0&&54CE50(15)==0 -> x<127:+4, x>381:+8, y<127:+1, y>127:+2, p[0x70]!=0:+0x10) : (547C8C(&table[idx],132); table[idx]+0x50..+8 dwords=127)",
        test: "r629jk_4668e0_radar_flags",
    },
    R629JkFn {
        name: "sub_467C40",
        ea: 0x0046_7C40,
        size: 313,
        sha256: "9163eaa55b4c99e6c5f48b9e6c4a3de49ae4d0d5ae6524f10df729608fc86f7a",
        fnv64: 0xCB5B_9B1F_FCEE_26E4,
        semantic: "cursor=HIDWORD(468620()) -> 684A50; for i=cursor..<684A44: entry=684A54+70*i, same=(684A48==i); state 4: byte[entry[22]]!=0 -> 4AAC80; 6 -> 467EE0 then same?684A48=684A50; 7 -> 468360; 0xE -> 468010; 37 -> 467D80; return i",
        test: "r629jk_467c40_state_dispatch",
    },
    R629JkFn {
        name: "sub_52CE20",
        ea: 0x0052_CE20,
        size: 313,
        sha256: "8193bcc3e8446d057c94ae2423a7ac3b9112388fec843e50bbe326b0723b4d38",
        fnv64: 0x15E0_1A13_716F_4D91,
        semantic: "v5=*(a2+0x50); v5[4]==1 ? (v6=a2[0x16C], v7=v6+a2[0x164]>=v5[0x11C]) : (v6=55DB00(a2[0x168]), v7=v6<a2[0x16C]); a2[0x164]+=v6, a2[0x48]+=v6; v8=52CB10(a2); v5[1]==4 -> 52CF60(a2,a2[0x30]); v7||v8!=0 -> CS(a2[4]) v5[1]=3 52CF60; else 52D150(a2,a2[0x30]); return a1",
        test: "r629jk_52ce20_item_tick",
    },
    R629JkFn {
        name: "sub_560350",
        ea: 0x0056_0350,
        size: 315,
        sha256: "195ed76d3135a4a52a6b44dbe6d77021619f09c69090e4f0f6d7c16699a8ae1c",
        fnv64: 0xFCBA_DA2D_C953_4CD5,
        semantic: "5C39C8=a4>>1, 5C39CC=a3>>1; 5C39D8=C8+D0, DC=CC+D4; signed-folded sin lookup T[0..=256]@5C6884: E0=T[a1fold]*C8/T[hi(a1)]; a2!=0: E4=-(T[a2fold]*CC)/T[hi(a2)]; else E4=-(5C39F4*E0>>16), F0=54AF00(E4,CC)",
        test: "r629jk_560350_projection_angles",
    },
    R629JkFn {
        name: "sub_51B610",
        ea: 0x0051_B610,
        size: 316,
        sha256: "0c4cbd3507365544c15d05b403bedbb78415ce85654b3249b5a1a07ce3e25460",
        fnv64: 0xFF3F_8F2D_A952_1236,
        semantic: "packet [0x0A, 9E6D54, 'River'] len 0x14 -> 4FB400; while 8264D4==0: 4FBAB0()!=0 or 82650E!=0 -> false; 9E6D54-start-(v10<<7)>0 -> resend, ++v10; then 8264D4=0; 826518==2: start vs 853AFC then 54A970(name,853B00): >0 -> 82650C=1,7C4D24=0; <0 -> 0,1; ==0 -> false; 82656A=word 7C4D24; true",
        test: "r629jk_51b610_join_handshake",
    },
];

pub const R629JK_TOTAL_BYTES: u32 = 3750;

// ---------------------------------------------------------------------------
// 4FAC70 -- HKLM network-system DLL name probe
// ---------------------------------------------------------------------------
pub const R629JK_4FAC70_KEY_VA: u32 = 0x0059_B848;
pub const R629JK_4FAC70_KEY: &[u8] = b"SOFTWARE\\Electronic Arts\\Network Play System\\DLL\0";
pub const R629JK_4FAC70_DEV_VA: u32 = 0x0059_B879;
pub const R629JK_4FAC70_DEV: &[u8] = b"_DEVELOP\0";
pub const R629JK_4FAC70_TABLE_VA: u32 = 0x005B_D1B0;
pub const R629JK_4FAC70_TABLE: [&[u8]; 12] = [
    b"NPSDLL\0",
    b"LoginClient\0",
    b"AnalyzeAPI\0",
    b"NPSClientDLL\0",
    b"NPSPush\0",
    b"Marimba\0",
    b"NPSDLL\0",
    b"LoginClient\0",
    b"AnalyzeAPI\0",
    b"NPSClientDLL\0",
    b"NPSPush\0",
    b"mrbupd\0",
];
pub const R629JK_4FAC70_NAME_VAS: [u32; 12] = [
    0x0059_B948,
    0x0059_B94F,
    0x0059_B95B,
    0x0059_B966,
    0x0059_B973,
    0x0059_B97B,
    0x0059_B983,
    0x0059_B98A,
    0x0059_B996,
    0x0059_B9A1,
    0x0059_B9AE,
    0x0059_B9B6,
];
pub const R629JK_4FAC70_ACCESS: u32 = 0x000F_003F;
pub const R629JK_4FAC70_HKEY: u32 = 0x8000_0002; // HKEY_LOCAL_MACHINE
pub const R629JK_4FAC70_VALUE_VA: u32 = 0x0082_60C0;
pub const R629JK_4FAC70_VALUE_BYTES: u32 = 128;

pub fn r629jk_4fac70_dev_name(name: &[u8]) -> Vec<u8> {
    let mut out = name.to_vec();
    if out.last() == Some(&0) {
        out.pop();
    }
    out.extend_from_slice(R629JK_4FAC70_DEV);
    out
}

/// The function returns 1 only when `4FAAF0()==1` and the `_DEVELOP` query equals 1;
/// otherwise it falls back to the base-name query result.
pub fn r629jk_4fac70_result(develop_probe: bool, dev_query: Option<u32>, base_query: u32) -> u32 {
    if develop_probe && dev_query == Some(1) {
        1
    } else {
        base_query
    }
}

// ---------------------------------------------------------------------------
// 508C30 -- cop.fce first, cop.art retry
// ---------------------------------------------------------------------------
pub const R629JK_508C30_FCE_VA: u32 = 0x0059_E1D1;
pub const R629JK_508C30_FCE: &[u8] = b"cop.fce\0";
pub const R629JK_508C30_ART_VA: u32 = 0x0059_E1DA;
pub const R629JK_508C30_ART: &[u8] = b"cop.art\0";
pub const R629JK_508C30_ART_FLAGS: [u32; 2] = [0, 32];

pub fn r629jk_508c30_result(
    first_lookup: bool,
    alloc_ok: bool,
    has_art: bool,
    art_lookup: bool,
) -> bool {
    first_lookup && alloc_ok && has_art && art_lookup
}

// ---------------------------------------------------------------------------
// 50BA00 -- x87 saturating HUD value
// ---------------------------------------------------------------------------
pub const R629JK_50BA00_FLOOR_BITS: u32 = 0xBE19_999A; // -0.15f
pub const R629JK_50BA00_LIMIT_BITS: u32 = 0x3F66_6666; // 0.9f == 1063675494
pub const R629JK_50BA00_FLOOR: f32 = f32::from_bits(R629JK_50BA00_FLOOR_BITS);
pub const R629JK_50BA00_LIMIT: f32 = f32::from_bits(R629JK_50BA00_LIMIT_BITS);
pub const R629JK_50BA00_MASK: u8 = 0x1F;
pub const R629JK_50BA00_EXCLUDED: u8 = 0x0E;
pub const R629JK_50BA00_HIGH_BYTE: u32 = 0x80;
pub const R629JK_50BA00_WORD420: u32 = 0x1A4;
pub const R629JK_50BA00_INDEX_STRIDE: u32 = 80;
pub const R629JK_50BA00_INDEX_BASE: u32 = 0x328;
pub const R629JK_50BA00_PTR_FIELD: u32 = 0x32C;
pub const R629JK_50BA00_FLOAT_STRIDE_BASE: u32 = 0x9A4;

pub fn r629jk_50ba00_accepts(flag_nonzero: bool, byte8: u8) -> bool {
    let kind = byte8 & R629JK_50BA00_MASK;
    flag_nonzero && kind != 0 && kind != R629JK_50BA00_EXCLUDED
}

pub fn r629jk_50ba00_value(
    flag_nonzero: bool,
    byte8: u8,
    word420: u16,
    f128: f32,
    v7: f32,
    v80: f32,
) -> f32 {
    if !r629jk_50ba00_accepts(flag_nonzero, byte8) {
        return 0.0;
    }
    let mut v8 = v7;
    if word420 != 0 || f128 < R629JK_50BA00_LIMIT {
        v8 = v80 * R629JK_50BA00_FLOOR;
    }
    if v8 < R629JK_50BA00_FLOOR {
        R629JK_50BA00_FLOOR
    } else if v8 > 0.0 {
        0.0
    } else {
        v8
    }
}

// ---------------------------------------------------------------------------
// 513260 -- four-descriptor packet append with 120 KiB cap
// ---------------------------------------------------------------------------
pub const R629JK_513260_COUNTER_VA: u32 = 0x0082_9074;
pub const R629JK_513260_BUF_VA: u32 = 0x0082_AE98;
pub const R629JK_513260_LIMIT: i32 = 122_880;
pub const R629JK_513260_HEADROOM: i32 = 128;
pub const R629JK_513260_STAMP_VA: u32 = 0x0085_3B5C;
pub const R629JK_513260_STAMP_ALT_VA: u32 = 0x0082_909C;
pub const R629JK_513260_STAMP_FLAG_VA: u32 = 0x0082_90A0;
pub const R629JK_513260_DESCRIPTOR_BYTES: u32 = 32;
pub const R629JK_513260_COUNTER_DUMPS: [u32; 7] = [64, 56, 56, 80, 84, 0, 56];
pub const R629JK_513260_STAMP_DUMPS: [u32; 7] = [559, 466, 468, 669, 674, 0, 470];

pub fn r629jk_513260_has_room(counter: i32) -> bool {
    counter.wrapping_add(R629JK_513260_HEADROOM) < R629JK_513260_LIMIT
}

/// `Ok((new_counter, return_value))` on the append path.  `Err(stamp)` is the
/// overflow branch (it also writes 82909C=stamp and 8290A0=1).
pub fn r629jk_513260_step(counter: i32, lens: [i32; 4], stamp: i32) -> Result<(i32, i32), i32> {
    if !r629jk_513260_has_room(counter) {
        return Err(stamp);
    }
    let mut c = counter;
    for l in lens {
        c = c.wrapping_add(l);
    }
    Ok((c, lens[3]))
}

// ---------------------------------------------------------------------------
// 43C490 -- race-mode gate
// ---------------------------------------------------------------------------
pub const R629JK_43C490_LOW_VA: u32 = 0x0085_3B64;
pub const R629JK_43C490_HIGH_VA: u32 = 0x0085_3B5C;
pub const R629JK_43C490_WINDOW: i32 = 192;
pub const R629JK_43C490_7C4BEC_VA: u32 = 0x007C_4BEC;
pub const R629JK_43C490_7C4BE4_VA: u32 = 0x007C_4BE4;
pub const R629JK_43C490_828FCC_VA: u32 = 0x0082_8FCC;
pub const R629JK_43C490_MODE_TABLE_VA: u32 = 0x0066_1968;
pub const R629JK_43C490_OVERRIDE_TABLE_VA: u32 = 0x0066_1950;
pub const R629JK_43C490_OBJ_TABLE_VA: u32 = 0x0066_0E88;
pub const R629JK_43C490_OBJ_OFFSET: u32 = 368;
pub const R629JK_43C490_JT_VA: u32 = 0x0043_C46C;
pub const R629JK_43C490_JT: [u32; 6] = [0x0043_C5B0; 6];
pub const R629JK_43C490_LOW_DUMPS: [u32; 7] = [512, 512, 512, 512, 512, 0, 512];
pub const R629JK_43C490_HIGH_DUMPS: [u32; 7] = [559, 466, 468, 669, 674, 0, 470];
pub const R629JK_43C490_7C4BEC_DUMPS: [u32; 7] = [0; 7];
pub const R629JK_43C490_7C4BE4_DUMPS: [u32; 7] = [0; 7];
pub const R629JK_43C490_828FCC_DUMPS: [u32; 7] = [0; 7];
pub const R629JK_43C490_MODE_DUMPS: [u32; 7] = [0; 7];
pub const R629JK_43C490_OVERRIDE_DUMPS: [u32; 7] = [
    0x0065_B030,
    0x0065_B030,
    0x0065_B030,
    0x0065_B030,
    0x0065_B030,
    0,
    0x0065_B030,
];
pub const R629JK_43C490_OVERRIDE_FIRST: [i32; 7] = [2, 2, 2, 2, 2, 0, 2];
pub const R629JK_43C490_OBJ_DUMPS: [u32; 7] = [
    0x0065_E550,
    0x0065_E550,
    0x0065_E550,
    0x0065_E550,
    0x0065_E550,
    0,
    0x0065_E550,
];
pub const R629JK_43C490_OBJ_368_DUMPS: [i32; 7] = [0; 7];

pub fn r629jk_43c490_index(race_mode: i32, arg: i32) -> usize {
    if race_mode == 1 {
        (arg & 1) as usize
    } else {
        0
    }
}

#[allow(clippy::too_many_arguments)]
pub fn r629jk_43c490_ready(
    counter_low: i32,
    counter_high: i32,
    item_ok: bool,
    item_present: bool,
    item_flag2: bool,
    mode_7c4be4: i32,
    table_state: i32,
    flag_828fcc: i32,
) -> bool {
    if counter_low.wrapping_sub(R629JK_43C490_WINDOW) > counter_high {
        return false;
    }
    if !item_ok || !item_present || item_flag2 {
        return false;
    }
    if mode_7c4be4 == 2 {
        return false;
    }
    if matches!(table_state, 1 | 2 | 3) {
        return false;
    }
    if flag_828fcc != 0 {
        return false;
    }
    true
}

pub fn r629jk_43c490_final(base_v3: i32, override_state: Option<i32>, override_value: i32) -> i32 {
    let v3 = if override_state == Some(19) {
        override_value
    } else {
        base_v3
    };
    i32::from((1..=6).contains(&v3))
}

// ---------------------------------------------------------------------------
// 468360 -- two-glyph HUD box
// ---------------------------------------------------------------------------
pub const R629JK_468360_COLOR_A: u32 = 0xFFFF_FFFF;
pub const R629JK_468360_COLOR_B: u32 = 0xFF34_F9D5;
pub const R629JK_468360_WX_VA: u32 = 0x0059_4160;
pub const R629JK_468360_WX_UTF16: [u16; 3] = [b'W' as u16, b'_' as u16, b'x' as u16];
pub const R629JK_468360_LABEL_VA: u32 = 0x0059_4164;
pub const R629JK_468360_LABEL_UTF16: [u16; 1] = [b'x' as u16];
pub const R629JK_468360_BOX_W: i32 = 10;
pub const R629JK_468360_BOX_H: i32 = 11;
pub const R629JK_468360_Y_DY: i32 = 5;
pub const R629JK_468360_EXTRA_ADD: i32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R629Jk468360Layout {
    pub color: u32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub label_x: i32,
    pub label_y: i32,
    pub has_label: bool,
}

pub fn r629jk_468360_layout(
    a2_nonzero: bool,
    w12: u16,
    w14: u16,
    extended: bool,
    extra: i32,
    has_label: bool,
) -> R629Jk468360Layout {
    let x12 = i32::from(w12 as i16);
    let y14 = i32::from(w14 as i16);
    let v13 = if extended {
        extra + R629JK_468360_EXTRA_ADD
    } else {
        0
    };
    let color = if a2_nonzero {
        R629JK_468360_COLOR_A
    } else {
        R629JK_468360_COLOR_B
    };
    let x = if extended { x12 + v13 } else { x12 + 2 };
    R629Jk468360Layout {
        color,
        x,
        y: y14 + R629JK_468360_Y_DY,
        w: R629JK_468360_BOX_W,
        h: R629JK_468360_BOX_H,
        label_x: v13 + x12 + 4,
        label_y: y14 + 1,
        has_label,
    }
}

// ---------------------------------------------------------------------------
// 4D3110 -- time/lap HUD text layout
// ---------------------------------------------------------------------------
pub const R629JK_4D3110_FONT_TITLE_VA: u32 = 0x007C_B074;
pub const R629JK_4D3110_FONT_VALUE_VA: u32 = 0x007C_B06C;
pub const R629JK_4D3110_SCALE_VA: u32 = 0x007C_B088;
pub const R629JK_4D3110_OFFSET_VA: u32 = 0x007C_B08C;
pub const R629JK_4D3110_FONT_TITLE_BITS: u32 = 0x402C_CCCD; // 2.7f
pub const R629JK_4D3110_FONT_VALUE_BITS: u32 = 0x4090_0000; // 4.5f
pub const R629JK_4D3110_SCALE_BITS: u32 = 0x4090_0000; // 4.5f
pub const R629JK_4D3110_OFFSET_BITS: u32 = 0x4090_0000; // 4.5f
pub const R629JK_4D3110_GAP_A_BITS: u32 = 0x4100_0000; // 8.0f
pub const R629JK_4D3110_GAP_B_BITS: u32 = 0x4080_0000; // 4.0f
pub const R629JK_4D3110_GAP_C_BITS: u32 = 0x4040_0000; // 3.0f
pub const R629JK_4D3110_COLORS: [u32; 3] = [0xFF08_4AC6, 0xFF80_8080, 0xFFC0_C0C0];
pub const R629JK_4D3110_FMT_COUNT: &[u8] = b"/%d\0";
pub const R629JK_4D3110_FMT_VALUE: &[u8] = b"%d\0";
pub const R629JK_4D3110_SCALE_DUMPS: [u32; 7] = [
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0x4090_0000,
    0,
    0x4090_0000,
];
pub const R629JK_4D3110_FONT_TITLE_DUMPS: [u32; 7] = [
    0x402C_CCCD,
    0x402C_CCCD,
    0x402C_CCCD,
    0x402C_CCCD,
    0x402C_CCCD,
    0,
    0x402C_CCCD,
];
pub const R629JK_4D3110_GAP_A_DUMPS: [u32; 7] = [0x4100_0000; 7];
pub const R629JK_4D3110_GAP_B_DUMPS: [u32; 7] = [0x4080_0000; 7];
pub const R629JK_4D3110_GAP_C_DUMPS: [u32; 7] = [0x4040_0000; 7];

/// Returns the (edx, ebx) pairs of the three `52F670` text calls, in order.
pub fn r629jk_4d3110_layout(p: [f32; 4], w_count: f32, w_value: f32) -> [[i32; 2]; 3] {
    let scale = f32::from_bits(R629JK_4D3110_SCALE_BITS);
    let offset = f32::from_bits(R629JK_4D3110_OFFSET_BITS);
    let gap_a = f32::from_bits(R629JK_4D3110_GAP_A_BITS);
    let gap_b = f32::from_bits(R629JK_4D3110_GAP_B_BITS);
    let gap_c = f32::from_bits(R629JK_4D3110_GAP_C_BITS);
    let y1 = (scale * gap_a + p[1]) as i32;
    let x0 = p[0] as i32;
    let x1 = (p[3] - w_count - scale * gap_b) as i32;
    let x2 = ((x1 as f32) - w_value) as i32;
    let y2 = ((x0 as f32) - offset * gap_c) as i32;
    [[y1, x0], [x1, x0], [x2, y2]]
}

// ---------------------------------------------------------------------------
// 4668E0 -- radar contact bit flags
// ---------------------------------------------------------------------------
pub const R629JK_4668E0_INDEX_VA: u32 = 0x0068_33C8;
pub const R629JK_4668E0_FLAG_VA: u32 = 0x0068_2B80;
pub const R629JK_4668E0_TABLE_VA: u32 = 0x0068_2B84;
pub const R629JK_4668E0_ENTRY_BYTES: u32 = 132;
pub const R629JK_4668E0_FILL_OFF: u32 = 0x50;
pub const R629JK_4668E0_FILL_COUNT: u32 = 8;
pub const R629JK_4668E0_FILL_VALUE: u32 = 127;
pub const R629JK_4668E0_NEAR: i32 = 127;
pub const R629JK_4668E0_FAR: i32 = 381;
pub const R629JK_4668E0_TAIL_OFF: u32 = 0x70;
pub const R629JK_4668E0_INDEX_DUMPS: [u8; 7] = [0; 7];
pub const R629JK_4668E0_NEXT_DUMPS: [u8; 7] = [255, 255, 255, 255, 255, 0, 255];
pub const R629JK_4668E0_FLAG_DUMPS: [u32; 7] = [0, 0, 0, 0, 0, 0, 10];
pub const R629JK_4668E0_853B24_DUMPS: [u32; 7] = [0, 0, 0, 0, 0, 0, 1];
pub const R629JK_4668E0_7C4BE4_DUMPS: [u32; 7] = [0; 7];

pub fn r629jk_4668e0_armed(
    flag_853b24: u32,
    mode_7c4be4: u32,
    flag_682b80: u32,
    active: bool,
) -> bool {
    (flag_853b24 != 0 || mode_7c4be4 >= 2) && flag_682b80 == 0 && !active
}

pub fn r629jk_4668e0_flags(x: i32, y: i32, flag70: bool) -> u32 {
    let mut f = 0u32;
    if x < R629JK_4668E0_NEAR {
        f |= 4;
    } else if x > R629JK_4668E0_FAR {
        f |= 8;
    }
    if y < R629JK_4668E0_NEAR {
        f |= 1;
    } else if y > R629JK_4668E0_NEAR {
        f |= 2;
    }
    if flag70 {
        f |= 0x10;
    }
    f
}

// ---------------------------------------------------------------------------
// 467C40 -- scripted object state dispatch
// ---------------------------------------------------------------------------
pub const R629JK_467C40_COUNT_VA: u32 = 0x0068_4A44;
pub const R629JK_467C40_SAME_VA: u32 = 0x0068_4A48;
pub const R629JK_467C40_CURSOR_VA: u32 = 0x0068_4A50;
pub const R629JK_467C40_TABLE_VA: u32 = 0x0068_4A54;
pub const R629JK_467C40_STRIDE: u32 = 70;
pub const R629JK_467C40_TARGET_OFF: u32 = 22;
pub const R629JK_467C40_COUNT_DUMPS: [u32; 7] = [0; 7];
pub const R629JK_467C40_SAME_DUMPS: [u32; 7] = [0; 7];
pub const R629JK_467C40_CURSOR_DUMPS: [u32; 7] = [0; 7];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R629Jk467c40Action {
    None,
    State4,
    State6,
    State7,
    State14,
    State37,
}

pub fn r629jk_467c40_action(state: u32, cond4: bool) -> R629Jk467c40Action {
    match state {
        4 if cond4 => R629Jk467c40Action::State4,
        6 => R629Jk467c40Action::State6,
        7 => R629Jk467c40Action::State7,
        14 => R629Jk467c40Action::State14,
        37 => R629Jk467c40Action::State37,
        _ => R629Jk467c40Action::None,
    }
}

/// Final cursor of `for (v4 = start; v4 < count; ++v4)` after the body's `++v4` step.
pub fn r629jk_467c40_end(start: u32, count: u32) -> u32 {
    core::cmp::max(start, count)
}

// ---------------------------------------------------------------------------
// 52CE20 -- item timing tick / critical-section state change
// ---------------------------------------------------------------------------
pub const R629JK_52CE20_ENTER_CS_IAT_VA: u32 = 0x0058_F4F0;
pub const R629JK_52CE20_LEAVE_CS_IAT_VA: u32 = 0x0058_F5D0;
pub const R629JK_52CE20_ENTER_CS_DUMPS: [u32; 7] = [
    0x778E_00C0,
    0x778E_00C0,
    0x778E_00C0,
    0x778E_00C0,
    0x778E_00C0,
    0x77B8_00C0,
    0x77B8_00C0,
];
pub const R629JK_52CE20_LEAVE_CS_DUMPS: [u32; 7] = [
    0x778D_E8C0,
    0x778D_E8C0,
    0x778D_E8C0,
    0x778D_E8C0,
    0x778D_E8C0,
    0x77B7_E8C0,
    0x77B7_E8C0,
];
pub const R629JK_52CE20_FIELDS: [u32; 9] = [0x4, 0x30, 0x48, 0x50, 0x164, 0x168, 0x16C, 0x11C, 0x0];

/// `(v6, v7)` before the two accumulator updates.
pub fn r629jk_52ce20_advance(v5_4: i32, e356: i32, e364: i32, e71: i32, now: i32) -> (i32, bool) {
    if v5_4 == 1 {
        (e364, e364.wrapping_add(e356) >= e71)
    } else {
        (now, now < e364)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R629Jk52ce20Path {
    Mode4,
    Wake,
    Tick,
}

pub fn r629jk_52ce20_path(v5_1: i32, v7: bool, v8: i32) -> R629Jk52ce20Path {
    if v5_1 == 4 {
        R629Jk52ce20Path::Mode4
    } else if v7 || v8 != 0 {
        R629Jk52ce20Path::Wake
    } else {
        R629Jk52ce20Path::Tick
    }
}

// ---------------------------------------------------------------------------
// 560350 -- fixed-point sine-table projection helper
// ---------------------------------------------------------------------------
pub const R629JK_560350_SIN_VA: u32 = 0x005C_6884;
pub const R629JK_560350_SIN_LEN: usize = 257;
pub const R629JK_560350_SIN_KEYS: [(usize, i32); 12] = [
    (0, 0),
    (1, 402),
    (68, 26557),
    (85, 32651),
    (106, 39682),
    (122, 44603),
    (134, 48015),
    (150, 52155),
    (171, 56822),
    (188, 59913),
    (255, 65534),
    (256, 65536),
];
pub const R629JK_560350_5C39D0_DUMPS: [i32; 7] = [0, 0, 1380, 0, 0, 0, 0];
pub const R629JK_560350_5C39D4_DUMPS: [i32; 7] = [-60, -60, -166, -60, -60, 0, -60];
pub const R629JK_560350_5C39C8_DUMPS: [i32; 7] = [1920, 1920, 432, 1920, 1920, 320, 1920];
pub const R629JK_560350_5C39CC_DUMPS: [i32; 7] = [1080, 1080, 270, 1080, 1080, 240, 1080];
pub const R629JK_560350_5C39D8_DUMPS: [i32; 7] = [1920, 1920, 1812, 1920, 1920, 320, 1920];
pub const R629JK_560350_5C39DC_DUMPS: [i32; 7] = [1020, 1020, 104, 1020, 1020, 240, 1020];
pub const R629JK_560350_5C39E0_DUMPS: [i32; 7] = [1460, 1460, 328, 1460, 1460, 556, 1460];
pub const R629JK_560350_5C39E4_DUMPS: [i32; 7] = [-1162, -1162, -290, -1162, -1162, -541, -1162];
pub const R629JK_560350_5C39EC_DUMPS: [i32; 7] = [150, 150, 150, 150, 150, 85, 150];
pub const R629JK_560350_5C39F0_DUMPS: [i32; 7] = [122, 122, 122, 122, 122, 68, 122];
pub const R629JK_560350_5C39F4_DUMPS: [i32; 7] = [65536; 7];

/// Folded sine-table index for the "v+0x100" lookup: the shifted-out `ch` bits
/// select a two's-complement fold of the low byte and a sign (used by the a1 angle).
pub fn r629jk_560350_lookup(v: u32, table: &[i32; 257]) -> i32 {
    let ch = (v.wrapping_add(0x100) >> 8) & 0xFF;
    let mask = if ch & 1 != 0 { u32::MAX } else { 0 };
    let idx = ((v ^ mask) & 0xFF).wrapping_sub(mask) as usize;
    let val = table[idx];
    if ch & 2 != 0 {
        val.wrapping_neg()
    } else {
        val
    }
}

/// The second ("high byte") lookup uses `ah << 7` only, so the mask comes from `v>>8`.
pub fn r629jk_560350_lookup_hi(v: u32, table: &[i32; 257]) -> i32 {
    let ch = (v >> 8) & 0xFF;
    let mask = if ch & 1 != 0 { u32::MAX } else { 0 };
    let idx = ((v ^ mask) & 0xFF).wrapping_sub(mask) as usize;
    let val = table[idx];
    if ch & 2 != 0 {
        val.wrapping_neg()
    } else {
        val
    }
}

/// `5C39E0 = (lookup(a1) * half_w) / lookup_hi(a1)` with a signed 64-bit product and
/// C-style truncating division.
pub fn r629jk_560350_e0(a1: u32, half_w: i32, table: &[i32; 257]) -> i32 {
    let num = i64::from(r629jk_560350_lookup(a1, table)) * i64::from(half_w);
    let den = i64::from(r629jk_560350_lookup_hi(a1, table));
    (num / den) as i32
}

/// `5C39E4 = -(lookup(a2) * half_h) / lookup_hi(a2)` (the `a2 != 0` branch).
pub fn r629jk_560350_e4(a2: u32, half_h: i32, table: &[i32; 257]) -> i32 {
    let num = -(i64::from(r629jk_560350_lookup(a2, table)) * i64::from(half_h));
    let den = i64::from(r629jk_560350_lookup_hi(a2, table));
    (num / den) as i32
}

/// The `a2 == 0` branch: `e4 = -((factor * e0) >> 16)`, then `5C39F0 = 54AF00(e4, half_h)`.
/// Returns `(e4, 54AF00 argument pair)`.
pub fn r629jk_560350_zero_a2(e0: i32, factor: i32, half_h: i32) -> (i32, [i32; 2]) {
    let product = i64::from(factor) * i64::from(e0);
    let e4 = (-(product >> 16)) as i32;
    (e4, [e4, half_h])
}

// ---------------------------------------------------------------------------
// 51B610 -- join-server handshake packet and verdict
// ---------------------------------------------------------------------------
pub const R629JK_51B610_PACKET_TAG: u8 = 0x0A;
pub const R629JK_51B610_PACKET_LEN: u32 = 0x14;
pub const R629JK_51B610_RETRY_STEP: i32 = 128;
pub const R629JK_51B610_POLL_ARG: u32 = 0x0F;
pub const R629JK_51B610_TICK_VA: u32 = 0x009E_6D54;
pub const R629JK_51B610_NAME_VA: u32 = 0x007C_4B30;
pub const R629JK_51B610_NAME: &[u8] = b"River\0";
pub const R629JK_51B610_NAME_BUF: usize = 20;
pub const R629JK_51B610_DONE_VA: u32 = 0x0082_64D4;
pub const R629JK_51B610_ABORT_VA: u32 = 0x0082_650E;
pub const R629JK_51B610_MODE_VA: u32 = 0x0082_6518;
pub const R629JK_51B610_LIMIT_VA: u32 = 0x0085_3AFC;
pub const R629JK_51B610_COMPARE_VA: u32 = 0x0085_3B00;
pub const R629JK_51B610_FLAG_VA: u32 = 0x0082_650C;
pub const R629JK_51B610_CHOICE_VA: u32 = 0x007C_4D24;
pub const R629JK_51B610_RESULT_VA: u32 = 0x0082_656A;
pub const R629JK_51B610_TICK_DUMPS: [u32; 7] = [4066, 3960, 3962, 4527, 4527, 2328, 5712];
pub const R629JK_51B610_DONE_DUMPS: [u32; 7] = [0; 7];
pub const R629JK_51B610_ABORT_DUMPS: [u32; 7] = [0; 7];
pub const R629JK_51B610_MODE_DUMPS: [u32; 7] = [0; 7];
pub const R629JK_51B610_LIMIT_DUMPS: [u32; 7] = [0; 7];
pub const R629JK_51B610_FLAG_DUMPS: [u32; 7] = [1; 7];
pub const R629JK_51B610_CHOICE_DUMPS: [u32; 7] = [0; 7];
pub const R629JK_51B610_RESULT_DUMPS: [u32; 7] = [0; 7];

pub fn r629jk_51b610_retry_elapsed(tick_now: i32, start: i32, attempt: i32) -> i32 {
    tick_now
        .wrapping_sub(start)
        .wrapping_sub(attempt.wrapping_shl(7))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R629Jk51b610Verdict {
    pub ret: bool,
    pub wrote: bool,
    pub word_50c: u16,
    pub choice: u32,
    pub word_56a: u16,
}

/// State after the `while (8264D4 == 0)` loop has seen the done word: compares the
/// snapshot tick against 853AFC and, on equality, the name against 853B00 (`cmp` is the
/// 54A970 strcmp result; ignored on a strict comparison).
pub fn r629jk_51b610_resolve(
    start: i32,
    limit_853afc: i32,
    mode_826518: u32,
    cmp: i32,
) -> R629Jk51b610Verdict {
    if mode_826518 != 2 {
        return R629Jk51b610Verdict {
            ret: true,
            wrote: false,
            word_50c: 1,
            choice: 0,
            word_56a: 0,
        };
    }
    if start > limit_853afc {
        return R629Jk51b610Verdict {
            ret: true,
            wrote: true,
            word_50c: 1,
            choice: 0,
            word_56a: 0,
        };
    }
    if start < limit_853afc {
        return R629Jk51b610Verdict {
            ret: true,
            wrote: true,
            word_50c: 0,
            choice: 1,
            word_56a: 1,
        };
    }
    if cmp < 0 {
        R629Jk51b610Verdict {
            ret: true,
            wrote: true,
            word_50c: 0,
            choice: 1,
            word_56a: 1,
        }
    } else if cmp > 0 {
        R629Jk51b610Verdict {
            ret: true,
            wrote: true,
            word_50c: 1,
            choice: 0,
            word_56a: 0,
        }
    } else {
        R629Jk51b610Verdict {
            ret: false,
            wrote: false,
            word_50c: 1,
            choice: 0,
            word_56a: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r629jk_code_pins_and_specs() {
        assert_eq!(
            R629JK_DUMPS,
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
        assert_eq!(R629JK_FUNCS.len(), 12);
        assert_eq!(R629JK_TOTAL_BYTES, 3750);
        let total: u32 = R629JK_FUNCS.iter().map(|f| u32::from(f.size)).sum();
        assert_eq!(total, R629JK_TOTAL_BYTES);
        assert_eq!(
            R629JK_FUNCS
                .iter()
                .map(|f| u32::from(f.size))
                .collect::<Vec<_>>(),
            vec![311, 311, 311, 311, 312, 312, 312, 313, 313, 313, 315, 316]
        );
        let mut names: Vec<&str> = R629JK_FUNCS.iter().map(|f| f.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 12);
        let mut shas: Vec<&str> = R629JK_FUNCS.iter().map(|f| f.sha256).collect();
        shas.sort_unstable();
        shas.dedup();
        assert_eq!(shas.len(), 12);
        let mut fnvs: Vec<u64> = R629JK_FUNCS.iter().map(|f| f.fnv64).collect();
        fnvs.sort_unstable();
        fnvs.dedup();
        assert_eq!(fnvs.len(), 12);
        for f in R629JK_FUNCS.iter() {
            assert_eq!(f.sha256.len(), 64);
            assert!(f
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
            assert_ne!(f.fnv64, 0);
            assert_eq!(f.name, format!("sub_{:06X}", f.ea & 0x00FF_FFFF));
            assert!(f.test.starts_with("r629jk_"));
            assert!(!f.semantic.is_empty());
        }
        assert_eq!(
            R629JK_FUNCS[0].sha256,
            "3449e219d8eb519a1f1cdebabb2543cc6ec7969addf0c2dd43c4ea6d9e519e0d"
        );
        assert_eq!(R629JK_FUNCS[0].fnv64, 0x64BA_2EAB_D6F0_3FA3);
        assert_eq!(
            R629JK_FUNCS[11].sha256,
            "0c4cbd3507365544c15d05b403bedbb78415ce85654b3249b5a1a07ce3e25460"
        );
        assert_eq!(R629JK_FUNCS[11].fnv64, 0xFF3F_8F2D_A952_1236);
    }

    #[test]
    fn r629jk_4fac70_registry_paths() {
        assert_eq!(R629JK_4FAC70_HKEY, 0x8000_0002);
        assert_eq!(R629JK_4FAC70_ACCESS, 0xF003F);
        assert_eq!(R629JK_4FAC70_KEY_VA, 0x59B848);
        assert!(R629JK_4FAC70_KEY.starts_with(b"SOFTWARE\\Electronic Arts\\"));
        assert!(R629JK_4FAC70_KEY.ends_with(b"Network Play System\\DLL\0"));
        assert_eq!(R629JK_4FAC70_DEV, b"_DEVELOP\0");
        assert_eq!(R629JK_4FAC70_TABLE_VA, 0x5BD1B0);
        assert_eq!(R629JK_4FAC70_TABLE.len(), 12);
        assert_eq!(R629JK_4FAC70_NAME_VAS.len(), 12);
        assert_eq!(R629JK_4FAC70_TABLE[0], b"NPSDLL\0");
        assert_eq!(R629JK_4FAC70_TABLE[1], b"LoginClient\0");
        assert_eq!(R629JK_4FAC70_TABLE[5], b"Marimba\0");
        assert_eq!(R629JK_4FAC70_TABLE[11], b"mrbupd\0");
        assert_eq!(R629JK_4FAC70_NAME_VAS[0], 0x59B948);
        assert_eq!(R629JK_4FAC70_NAME_VAS[5], 0x59B97B);
        assert_eq!(R629JK_4FAC70_NAME_VAS[11], 0x59B9B6);
        for i in 0..12usize {
            assert!(R629JK_4FAC70_NAME_VAS[i] >= 0x59B948);
            assert!(R629JK_4FAC70_NAME_VAS[i] < 0x59BA00);
        }
        assert_eq!(r629jk_4fac70_dev_name(b"NPSDLL\0"), b"NPSDLL_DEVELOP\0");
        assert_eq!(r629jk_4fac70_dev_name(b"mrbupd\0"), b"mrbupd_DEVELOP\0");
        assert_eq!(r629jk_4fac70_result(true, Some(1), 7), 1);
        assert_eq!(r629jk_4fac70_result(true, Some(0), 7), 7);
        assert_eq!(r629jk_4fac70_result(false, Some(1), 5), 5);
        assert_eq!(r629jk_4fac70_result(false, None, 0), 0);
    }

    #[test]
    fn r629jk_508c30_art_retry() {
        assert_eq!(R629JK_508C30_FCE_VA, 0x59E1D1);
        assert_eq!(R629JK_508C30_ART_VA, 0x59E1DA);
        assert_eq!(R629JK_508C30_FCE, b"cop.fce\0");
        assert_eq!(R629JK_508C30_ART, b"cop.art\0");
        assert_eq!(R629JK_508C30_ART_VA - R629JK_508C30_FCE_VA, 9);
        assert_eq!(R629JK_508C30_ART_FLAGS, [0, 32]);
        assert!(r629jk_508c30_result(true, true, true, true));
        assert!(!r629jk_508c30_result(false, true, true, true));
        assert!(!r629jk_508c30_result(true, false, true, true));
        assert!(!r629jk_508c30_result(true, true, false, true));
        assert!(!r629jk_508c30_result(true, true, true, false));
    }

    #[test]
    fn r629jk_50ba00_predicate_and_clamp() {
        assert_eq!(R629JK_50BA00_FLOOR_BITS, 0xBE19_999A);
        assert_eq!(R629JK_50BA00_LIMIT_BITS, 0x3F66_6666);
        assert_eq!(R629JK_50BA00_LIMIT_BITS, 1_063_675_494);
        assert_eq!(R629JK_50BA00_FLOOR, -0.15);
        assert_eq!(R629JK_50BA00_LIMIT, 0.9);
        assert_eq!(R629JK_50BA00_MASK, 0x1F);
        assert!(r629jk_50ba00_accepts(true, 0x1F));
        assert!(r629jk_50ba00_accepts(true, 0x21));
        assert!(!r629jk_50ba00_accepts(true, 0x0E));
        assert!(!r629jk_50ba00_accepts(true, 0x2E));
        assert!(!r629jk_50ba00_accepts(true, 0x20));
        assert!(!r629jk_50ba00_accepts(false, 0x1F));
        for kind in 0..=0x1Fu8 {
            let expected = kind != 0 && kind != 14;
            assert_eq!(r629jk_50ba00_accepts(true, kind), expected, "kind {kind}");
        }
        assert_eq!(r629jk_50ba00_value(true, 0x1F, 1, 0.95, -0.05, 1.0), -0.15);
        assert_eq!(r629jk_50ba00_value(true, 0x1F, 0, 0.89, -0.05, 1.0), -0.15);
        assert_eq!(r629jk_50ba00_value(true, 0x1F, 0, 0.95, -0.05, 1.0), -0.05);
        assert_eq!(r629jk_50ba00_value(true, 0x1F, 0, 0.95, 0.25, 1.0), 0.0);
        assert_eq!(r629jk_50ba00_value(true, 0x1F, 1, 0.0, 0.0, -2.0), 0.0);
        let small = r629jk_50ba00_value(true, 0x1F, 1, 0.0, 0.0, 0.5);
        assert!((small + 0.075).abs() < 1e-7);
        assert_eq!(r629jk_50ba00_value(false, 0x1F, 1, 0.0, 0.0, 1.0), 0.0);
        assert_eq!(r629jk_50ba00_value(true, 0x0E, 1, 0.0, 0.0, 1.0), 0.0);
    }

    #[test]
    fn r629jk_513260_packet_append() {
        assert_eq!(R629JK_513260_COUNTER_VA, 0x829074);
        assert_eq!(R629JK_513260_BUF_VA, 0x82AE98);
        assert_eq!(R629JK_513260_LIMIT, 122_880);
        assert_eq!(R629JK_513260_HEADROOM, 128);
        assert_eq!(R629JK_513260_COUNTER_DUMPS, [64, 56, 56, 80, 84, 0, 56]);
        assert_eq!(R629JK_513260_STAMP_DUMPS, [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(R629JK_513260_DESCRIPTOR_BYTES, 32);
        for &c in R629JK_513260_COUNTER_DUMPS.iter() {
            assert!(r629jk_513260_has_room(c as i32));
        }
        assert!(r629jk_513260_has_room(122_751));
        assert!(!r629jk_513260_has_room(122_752));
        assert!(!r629jk_513260_has_room(200_000));
        // signed comparison: a wrapped negative counter would still be "room"
        assert!(r629jk_513260_has_room(i32::MAX));
        let lens = [4, 8, 16, 12];
        assert_eq!(r629jk_513260_step(64, lens, 559), Ok((104, 12)));
        assert_eq!(r629jk_513260_step(0, [0; 4], 0), Ok((0, 0)));
        assert_eq!(r629jk_513260_step(122_752, lens, 559), Err(559));
        assert_eq!(R629JK_513260_STAMP_ALT_VA, 0x82909C);
        assert_eq!(R629JK_513260_STAMP_FLAG_VA, 0x8290A0);
    }

    #[test]
    fn r629jk_43c490_gate_and_mode() {
        assert_eq!(R629JK_43C490_LOW_DUMPS, [512, 512, 512, 512, 512, 0, 512]);
        assert_eq!(R629JK_43C490_HIGH_DUMPS, [559, 466, 468, 669, 674, 0, 470]);
        assert_eq!(R629JK_43C490_7C4BEC_DUMPS, [0; 7]);
        assert_eq!(R629JK_43C490_7C4BE4_DUMPS, [0; 7]);
        assert_eq!(R629JK_43C490_828FCC_DUMPS, [0; 7]);
        assert_eq!(R629JK_43C490_MODE_DUMPS, [0; 7]);
        assert_eq!(R629JK_43C490_JT, [0x43C5B0; 6]);
        assert_eq!(R629JK_43C490_OVERRIDE_DUMPS[0], 0x65B030);
        assert_eq!(R629JK_43C490_OVERRIDE_FIRST[0], 2);
        assert_eq!(R629JK_43C490_OBJ_DUMPS[0], 0x65E550);
        assert_eq!(R629JK_43C490_OBJ_368_DUMPS[0], 0);
        assert_ne!(R629JK_43C490_OVERRIDE_FIRST[0], 19);
        assert_eq!(r629jk_43c490_index(0, 1), 0);
        assert_eq!(r629jk_43c490_index(1, 1), 1);
        assert_eq!(r629jk_43c490_index(1, 2), 0);
        assert_eq!(r629jk_43c490_index(2, 1), 0);
        for i in [0usize, 1, 2, 3, 4, 6] {
            assert!(512 - 192 <= R629JK_43C490_HIGH_DUMPS[i] as i32);
        }
        // the dialog snapshot has 853B5C=0, so even the first window guard fails there
        assert_eq!(R629JK_43C490_HIGH_DUMPS[5], 0);
        assert!(!r629jk_43c490_ready(512, 0, true, true, false, 0, 0, 0));
        assert!(r629jk_43c490_ready(512, 559, true, true, false, 0, 0, 0));
        assert!(!r629jk_43c490_ready(512, 319, true, true, false, 0, 0, 0));
        assert!(!r629jk_43c490_ready(512, 320, false, true, false, 0, 0, 0));
        assert!(!r629jk_43c490_ready(512, 320, true, false, false, 0, 0, 0));
        assert!(!r629jk_43c490_ready(512, 320, true, true, true, 0, 0, 0));
        assert!(!r629jk_43c490_ready(512, 320, true, true, false, 2, 0, 0));
        for bad in [1i32, 2, 3] {
            assert!(!r629jk_43c490_ready(512, 320, true, true, false, 0, bad, 0));
        }
        assert!(r629jk_43c490_ready(512, 320, true, true, false, 0, 4, 0));
        assert!(!r629jk_43c490_ready(512, 320, true, true, false, 0, 0, 1));
        for v in -2..=10i32 {
            let want = i32::from((1..=6).contains(&v));
            assert_eq!(r629jk_43c490_final(v, None, 0), want);
        }
        assert_eq!(r629jk_43c490_final(0, Some(19), 4), 1);
        assert_eq!(r629jk_43c490_final(4, Some(19), 9), 0);
        assert_eq!(r629jk_43c490_final(4, Some(2), 9), 1);
    }

    #[test]
    fn r629jk_468360_hud_glyph() {
        assert_eq!(R629JK_468360_COLOR_B, 0xFF34_F9D5);
        assert_eq!(R629JK_468360_COLOR_B, (-13305387i32) as u32);
        assert_eq!(R629JK_468360_COLOR_A, u32::MAX);
        assert_eq!(R629JK_468360_WX_VA, 0x594160);
        assert_eq!(R629JK_468360_LABEL_VA, 0x594164);
        assert_eq!(R629JK_468360_WX_UTF16, [0x57, 0x5F, 0x78]);
        assert_eq!(R629JK_468360_LABEL_UTF16, [0x78]);
        assert_eq!(R629JK_468360_LABEL_VA, R629JK_468360_WX_VA + 4);
        let l = r629jk_468360_layout(false, 100, 200, false, 0, true);
        assert_eq!(l.color, 0xFF34_F9D5);
        assert_eq!((l.x, l.y, l.w, l.h), (102, 205, 10, 11));
        assert_eq!((l.label_x, l.label_y), (104, 201));
        assert!(l.has_label);
        let e = r629jk_468360_layout(true, 100, 200, true, 7, true);
        assert_eq!(e.color, 0xFFFF_FFFF);
        assert_eq!((e.x, e.y), (100 + 17, 205));
        assert_eq!((e.label_x, e.label_y), (117 + 4, 201));
        assert_eq!((e.w, e.h), (10, 11));
        let neg = r629jk_468360_layout(false, (-20i16) as u16, (-30i16) as u16, false, 0, false);
        assert_eq!((neg.x, neg.y), (-18, -25));
        assert_eq!((neg.label_x, neg.label_y), (-16, -29));
        assert!(!neg.has_label);
    }

    #[test]
    fn r629jk_4d3110_hud_layout() {
        assert_eq!(
            R629JK_4D3110_SCALE_DUMPS,
            [
                0x4090_0000,
                0x4090_0000,
                0x4090_0000,
                0x4090_0000,
                0x4090_0000,
                0,
                0x4090_0000
            ]
        );
        assert_eq!(R629JK_4D3110_FONT_TITLE_DUMPS[0], 0x402C_CCCD);
        assert_eq!(R629JK_4D3110_FONT_TITLE_DUMPS[5], 0);
        assert_eq!(f32::from_bits(R629JK_4D3110_SCALE_BITS), 4.5);
        assert_eq!(f32::from_bits(R629JK_4D3110_FONT_TITLE_BITS), 2.7);
        assert_eq!(R629JK_4D3110_GAP_A_DUMPS, [0x4100_0000; 7]);
        assert_eq!(R629JK_4D3110_GAP_B_DUMPS, [0x4080_0000; 7]);
        assert_eq!(R629JK_4D3110_GAP_C_DUMPS, [0x4040_0000; 7]);
        assert_eq!(
            R629JK_4D3110_COLORS,
            [0xFF08_4AC6, 0xFF80_8080, 0xFFC0_C0C0]
        );
        assert_eq!(R629JK_4D3110_FMT_COUNT, b"/%d\0");
        assert_eq!(R629JK_4D3110_FMT_VALUE, b"%d\0");
        assert_eq!(
            r629jk_4d3110_layout([10.0, 20.0, 0.0, 300.0], 30.0, 20.0),
            [[56, 10], [252, 10], [232, -3]]
        );
        // truncation toward zero, not floor: -13.5 -> -13
        assert_eq!(
            r629jk_4d3110_layout([0.0, 0.0, 0.0, 36.0], 0.0, 0.0),
            [[36, 0], [18, 0], [18, -13]]
        );
    }

    #[test]
    fn r629jk_4668e0_radar_flags() {
        assert_eq!(R629JK_4668E0_INDEX_VA, 0x6833C8);
        assert_eq!(R629JK_4668E0_FLAG_VA, 0x682B80);
        assert_eq!(R629JK_4668E0_TABLE_VA, 0x682B84);
        assert_eq!(R629JK_4668E0_INDEX_DUMPS, [0; 7]);
        assert_eq!(R629JK_4668E0_NEXT_DUMPS, [255, 255, 255, 255, 255, 0, 255]);
        assert_eq!(R629JK_4668E0_FLAG_DUMPS[6], 10);
        assert_eq!(R629JK_4668E0_FLAG_DUMPS[0], 0);
        assert_eq!(R629JK_4668E0_853B24_DUMPS[6], 1);
        assert_eq!(R629JK_4668E0_7C4BE4_DUMPS, [0; 7]);
        assert_eq!(R629JK_4668E0_ENTRY_BYTES, 132);
        assert_eq!(R629JK_4668E0_TABLE_VA - R629JK_4668E0_FLAG_VA, 4);
        assert_eq!(R629JK_4668E0_FILL_OFF, 0x50);
        assert_eq!(R629JK_4668E0_FILL_COUNT, 8);
        assert_eq!(R629JK_4668E0_FILL_VALUE, 127);
        assert_eq!(R629JK_4668E0_NEAR, 127);
        assert_eq!(R629JK_4668E0_FAR, 381);
        assert_eq!(R629JK_4668E0_TAIL_OFF, 0x70);
        assert!(r629jk_4668e0_armed(0, 2, 0, false));
        assert!(r629jk_4668e0_armed(1, 0, 0, false));
        assert!(!r629jk_4668e0_armed(0, 0, 0, false));
        assert!(!r629jk_4668e0_armed(1, 2, 0, true));
        assert!(!r629jk_4668e0_armed(1, 2, 1, false));
        assert!(!r629jk_4668e0_armed(0, 2, 0x10, false));
        assert_eq!(r629jk_4668e0_flags(0, 0, false), 5);
        assert_eq!(r629jk_4668e0_flags(126, 126, false), 5);
        assert_eq!(r629jk_4668e0_flags(127, 127, false), 0);
        assert_eq!(r629jk_4668e0_flags(381, 127, false), 0);
        assert_eq!(r629jk_4668e0_flags(382, 128, false), 10);
        assert_eq!(r629jk_4668e0_flags(100, 0, true), 0x15);
        assert_eq!(r629jk_4668e0_flags(127, 127, true), 0x10);
        assert_eq!(r629jk_4668e0_flags(-1, 500, true), 0x16);
    }

    #[test]
    fn r629jk_467c40_state_dispatch() {
        assert_eq!(R629JK_467C40_COUNT_DUMPS, [0; 7]);
        assert_eq!(R629JK_467C40_SAME_DUMPS, [0; 7]);
        assert_eq!(R629JK_467C40_CURSOR_DUMPS, [0; 7]);
        assert_eq!(R629JK_467C40_STRIDE, 70);
        assert_eq!(R629JK_467C40_TARGET_OFF, 22);
        assert_eq!(R629JK_467C40_COUNT_VA, 0x684A44);
        assert_eq!(R629JK_467C40_SAME_VA, 0x684A48);
        assert_eq!(R629JK_467C40_CURSOR_VA, 0x684A50);
        assert_eq!(R629JK_467C40_TABLE_VA, 0x684A54);
        assert_eq!(R629JK_467C40_TABLE_VA - R629JK_467C40_CURSOR_VA, 4);
        let table: [(u32, bool, R629Jk467c40Action); 12] = [
            (0, true, R629Jk467c40Action::None),
            (1, true, R629Jk467c40Action::None),
            (3, true, R629Jk467c40Action::None),
            (4, true, R629Jk467c40Action::State4),
            (4, false, R629Jk467c40Action::None),
            (5, true, R629Jk467c40Action::None),
            (6, false, R629Jk467c40Action::State6),
            (7, false, R629Jk467c40Action::State7),
            (8, true, R629Jk467c40Action::None),
            (13, true, R629Jk467c40Action::None),
            (14, false, R629Jk467c40Action::State14),
            (37, false, R629Jk467c40Action::State37),
        ];
        for (state, cond, want) in table {
            assert_eq!(r629jk_467c40_action(state, cond), want, "state {state}");
        }
        assert_eq!(r629jk_467c40_action(38, true), R629Jk467c40Action::None);
        assert_eq!(
            r629jk_467c40_action(0x25, false),
            R629Jk467c40Action::State37
        );
        for i in 0..7usize {
            assert_eq!(R629JK_467C40_COUNT_DUMPS[i], 0);
            assert_eq!(r629jk_467c40_end(0, R629JK_467C40_COUNT_DUMPS[i]), 0);
        }
        assert_eq!(r629jk_467c40_end(3, 9), 9);
        assert_eq!(r629jk_467c40_end(9, 3), 9);
        assert_eq!(r629jk_467c40_end(4, 4), 4);
    }

    #[test]
    fn r629jk_52ce20_item_tick() {
        assert_eq!(R629JK_52CE20_ENTER_CS_IAT_VA, 0x58F4F0);
        assert_eq!(R629JK_52CE20_LEAVE_CS_IAT_VA, 0x58F5D0);
        assert_eq!(R629JK_52CE20_ENTER_CS_DUMPS[0], 0x778E_00C0);
        assert_eq!(R629JK_52CE20_ENTER_CS_DUMPS[5], 0x77B8_00C0);
        assert_eq!(R629JK_52CE20_LEAVE_CS_DUMPS[0], 0x778D_E8C0);
        assert_eq!(R629JK_52CE20_LEAVE_CS_DUMPS[6], 0x77B7_E8C0);
        assert_eq!(
            R629JK_52CE20_FIELDS,
            [4, 0x30, 0x48, 0x50, 0x164, 0x168, 0x16C, 0x11C, 0]
        );
        assert_eq!(r629jk_52ce20_advance(1, 10, 20, 30, 99), (20, true));
        assert_eq!(r629jk_52ce20_advance(1, 10, 21, 30, 99), (21, true));
        assert_eq!(r629jk_52ce20_advance(1, 10, 19, 30, 99), (19, false));
        assert_eq!(r629jk_52ce20_advance(0, 10, 20, 30, 19), (19, true));
        assert_eq!(r629jk_52ce20_advance(0, 10, 20, 30, 20), (20, false));
        assert_eq!(r629jk_52ce20_advance(5, 0, 0, 0, 7), (7, false));
        assert_eq!(r629jk_52ce20_path(4, false, 0), R629Jk52ce20Path::Mode4);
        assert_eq!(r629jk_52ce20_path(3, false, 0), R629Jk52ce20Path::Tick);
        assert_eq!(r629jk_52ce20_path(1, true, 0), R629Jk52ce20Path::Wake);
        assert_eq!(r629jk_52ce20_path(1, false, 1), R629Jk52ce20Path::Wake);
        assert_eq!(r629jk_52ce20_path(0, false, 0), R629Jk52ce20Path::Tick);
    }

    #[test]
    fn r629jk_560350_projection_angles() {
        assert_eq!(R629JK_560350_SIN_VA, 0x5C6884);
        assert_eq!(R629JK_560350_SIN_LEN, 257);
        assert_eq!(
            R629JK_560350_5C39E0_DUMPS,
            [1460, 1460, 328, 1460, 1460, 556, 1460]
        );
        assert_eq!(
            R629JK_560350_5C39E4_DUMPS,
            [-1162, -1162, -290, -1162, -1162, -541, -1162]
        );
        assert_eq!(
            R629JK_560350_5C39EC_DUMPS,
            [150, 150, 150, 150, 150, 85, 150]
        );
        assert_eq!(
            R629JK_560350_5C39F0_DUMPS,
            [122, 122, 122, 122, 122, 68, 122]
        );
        assert_eq!(R629JK_560350_5C39F4_DUMPS, [65536; 7]);
        let mut table = [0i32; 257];
        for (i, v) in R629JK_560350_SIN_KEYS {
            table[i] = v;
        }
        assert_eq!(table[0], 0);
        assert_eq!(table[1], 402);
        assert_eq!(table[255], 65534);
        assert_eq!(table[256], 65536);
        assert_eq!(r629jk_560350_lookup(150, &table), 39682);
        assert_eq!(r629jk_560350_lookup_hi(150, &table), 52155);
        assert_eq!(r629jk_560350_lookup(0, &table), 65536);
        assert_eq!(r629jk_560350_lookup_hi(0, &table), 0);
        assert_eq!(r629jk_560350_e0(150, 1920, &table), 1460);
        assert_eq!(r629jk_560350_e4(122, 1080, &table), -1162);
        assert_eq!(r629jk_560350_lookup(85, &table), 56822);
        assert_eq!(r629jk_560350_lookup(68, &table), 59913);
        assert_eq!(r629jk_560350_e0(85, 320, &table), 556);
        assert_eq!(r629jk_560350_e4(68, 240, &table), -541);
        for i in 0..7usize {
            assert_eq!(
                R629JK_560350_5C39D8_DUMPS[i],
                R629JK_560350_5C39C8_DUMPS[i] + R629JK_560350_5C39D0_DUMPS[i]
            );
            assert_eq!(
                R629JK_560350_5C39DC_DUMPS[i],
                R629JK_560350_5C39CC_DUMPS[i] + R629JK_560350_5C39D4_DUMPS[i]
            );
        }
        assert_eq!(
            r629jk_560350_zero_a2(1460, 65536, 1080),
            (-1460, [-1460, 1080])
        );
        assert_eq!(r629jk_560350_zero_a2(556, 65536, 240), (-556, [-556, 240]));
    }

    #[test]
    fn r629jk_51b610_join_handshake() {
        assert_eq!(R629JK_51B610_PACKET_TAG, 0x0A);
        assert_eq!(R629JK_51B610_PACKET_LEN, 0x14);
        assert_eq!(R629JK_51B610_RETRY_STEP, 128);
        assert_eq!(R629JK_51B610_NAME_VA, 0x7C4B30);
        assert_eq!(R629JK_51B610_NAME_BUF, 20);
        assert_eq!(R629JK_51B610_NAME, b"River\0");
        assert_eq!(
            R629JK_51B610_TICK_DUMPS,
            [4066, 3960, 3962, 4527, 4527, 2328, 5712]
        );
        assert_eq!(R629JK_51B610_DONE_DUMPS, [0; 7]);
        assert_eq!(R629JK_51B610_ABORT_DUMPS, [0; 7]);
        assert_eq!(R629JK_51B610_MODE_DUMPS, [0; 7]);
        assert_eq!(R629JK_51B610_LIMIT_DUMPS, [0; 7]);
        assert_eq!(R629JK_51B610_FLAG_DUMPS, [1; 7]);
        assert_eq!(R629JK_51B610_CHOICE_DUMPS, [0; 7]);
        assert_eq!(R629JK_51B610_RESULT_DUMPS, [0; 7]);
        assert_eq!(R629JK_51B610_TICK_VA, 0x9E6D54);
        assert_eq!(r629jk_51b610_retry_elapsed(1000, 1000, 1), -128);
        assert_eq!(r629jk_51b610_retry_elapsed(1129, 1000, 1), 1);
        assert_eq!(r629jk_51b610_retry_elapsed(1128, 1000, 1), 0);
        assert_eq!(r629jk_51b610_retry_elapsed(1128, 1000, 2), -128);
        for &t in R629JK_51B610_TICK_DUMPS.iter() {
            assert!(r629jk_51b610_retry_elapsed(t as i32, t as i32, 1) <= 0);
        }
        let v = r629jk_51b610_resolve(0, 0, R629JK_51B610_MODE_DUMPS[0], 0);
        assert!(v.ret);
        assert!(!v.wrote);
        let table: [(i32, i32, i32, bool, bool, u16, u32, u16); 5] = [
            (5, 3, 0, true, true, 1, 0, 0),
            (2, 3, 0, true, true, 0, 1, 1),
            (3, 3, -1, true, true, 0, 1, 1),
            (3, 3, 1, true, true, 1, 0, 0),
            (3, 3, 0, false, false, 1, 0, 0),
        ];
        for (start, limit, cmp, ret, wrote, w50c, choice, w56a) in table {
            let v = r629jk_51b610_resolve(start, limit, 2, cmp);
            assert_eq!(
                (v.ret, v.wrote, v.word_50c, v.choice, v.word_56a),
                (ret, wrote, w50c, choice, w56a),
                "start {start} limit {limit} cmp {cmp}"
            );
            if wrote {
                assert_eq!(v.word_56a, v.choice as u16);
            }
        }
        let v = r629jk_51b610_resolve(3, 3, 3, 0);
        assert!(v.ret && !v.wrote);
    }
}
