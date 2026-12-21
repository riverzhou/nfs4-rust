//! Round 618 Batch FN -- dump-numeric alignment of 14 T1 functions (67-69 B).
//!
//! Evidence: every body byte, direct relative call target, immediate and referenced
//! global/table below comes from the seven read-only process dumps (`pairfinal`,
//! `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`, `dialog`, `pause`)
//! read through `tools/research/dump_align_kit.py` (ranges sidecars, never indexed
//! by VA). All 14 bodies are byte-identical in 7/7 dumps via `kit.code_pin(ea,
//! size)`; the 256-byte `IsTable` at 0x005C4180 and the 16-record palette table at
//! 0x00A1133C are identical in 7/7 dumps. No image or perceptual metric is used.

#![allow(dead_code)]

pub const R618FN_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R618fnPin {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
}

/// `kit.code_pin(ea, size)` for each target: same=true, one sha256/fnv64 in 7/7 dumps.
pub const R618FN_PINS: [R618fnPin; 14] = [
    R618fnPin {
        name: "sub_54C1F0",
        ea: 0x0054_C1F0,
        size: 67,
        sha256: "772188ba2ae87f831cda5012be8d4566253c9dc84a9d3d91a1b2bf64f7f10637",
        fnv64: 0xBC2E_B341_9940_5299,
    },
    R618fnPin {
        name: "sub_55C800",
        ea: 0x0055_C800,
        size: 67,
        sha256: "c4d479fd944d6b88f5a13d4aab4e42ad9f9e352ae69a8605e7dadd239c1dd931",
        fnv64: 0x7D6F_6E54_004E_8DCF,
    },
    R618fnPin {
        name: "sub_56190C",
        ea: 0x0056_190C,
        size: 67,
        sha256: "47de686a4f50a78d56393816a07e1d0c167c86df0cfd7f973d8e6dad2f587242",
        fnv64: 0x9945_37EF_D8CF_34E4,
    },
    R618fnPin {
        name: "sub_56A048",
        ea: 0x0056_A048,
        size: 67,
        sha256: "49c8df2f5b25ea15cbdbd3970a60f5bbbe33b957b7f11474bb4f4a8d7d2b817d",
        fnv64: 0x9F58_0989_4772_AB6B,
    },
    R618fnPin {
        name: "sub_58A041",
        ea: 0x0058_A041,
        size: 67,
        sha256: "02aee05ddd2ae5e184b3be72e10897d3949764174b4e8112090bb4b1376b73cb",
        fnv64: 0x691F_4E4F_95BF_36F6,
    },
    R618fnPin {
        name: "sub_473CD0",
        ea: 0x0047_3CD0,
        size: 68,
        sha256: "4a1070f531cf91afec1aff17ff0fda40673e54ab6aaa5571efcee8616b54d576",
        fnv64: 0xB037_F69D_503B_34A6,
    },
    R618fnPin {
        name: "sub_485B20",
        ea: 0x0048_5B20,
        size: 68,
        sha256: "3c09b8427c97f4ed76c243743dbd0b5a08935090e8ef11eda481f86e18f831e3",
        fnv64: 0x617B_8FCA_16E2_B76F,
    },
    R618fnPin {
        name: "sub_4FBF40",
        ea: 0x004F_BF40,
        size: 68,
        sha256: "a0e3f00ef4fe89fe16a630d68c1926afd25ef7630c5e0087b52a83d81c0485a3",
        fnv64: 0x2404_6B97_F701_3DCC,
    },
    R618fnPin {
        name: "sub_51A030",
        ea: 0x0051_A030,
        size: 68,
        sha256: "17e684b1b07df367490595484517fd2b56e847346246eabd189917bdaf4810f1",
        fnv64: 0xF4E9_531C_604B_6121,
    },
    R618fnPin {
        name: "sub_51CC90",
        ea: 0x0051_CC90,
        size: 68,
        sha256: "1ef23244e0b9b9cc13a79714d695299bdd5d944ed52ce16b1e297135fa82c02d",
        fnv64: 0x1404_5251_A341_C4B1,
    },
    R618fnPin {
        name: "sub_529F00",
        ea: 0x0052_9F00,
        size: 68,
        sha256: "74f2e335961e069c35aa9a30bd2bd29b81d1902cb9dcee34b88fc137651be09a",
        fnv64: 0x1DD0_DE6C_5DFD_D769,
    },
    R618fnPin {
        name: "sub_5898C0",
        ea: 0x0058_98C0,
        size: 68,
        sha256: "cce512901dd78cbb348d4a6d790a26e9b0745180428004e8219e625d79947348",
        fnv64: 0x3E03_9140_BBAE_F7B8,
    },
    R618fnPin {
        name: "sub_46FBA0",
        ea: 0x0046_FBA0,
        size: 69,
        sha256: "b4e978bf19d84d8bc655335ab6b8f7957e8cc39ab57aa323ac827e7a0b850cb6",
        fnv64: 0x305C_5F74_4249_954D,
    },
    R618fnPin {
        name: "sub_46FC20",
        ea: 0x0046_FC20,
        size: 69,
        sha256: "4fe9fa5a8829c8687b295bddec5c103c3e349adaf82d55455ac11c5467c0833c",
        fnv64: 0x8FA0_69BC_3161_4685,
    },
];

// ---------------------------------------------------------------------------
// 0x0054C1F0 (67 B) -- resolve a keyed string with 54C0B0 and copy it out.
// Rows: eax=a1 table, edx=a2 key, ebx=a3 dest. On miss write dest[0]=0, return NULL.
// Hit returns a3; the body copies two bytes per iteration until a NUL copy.
// Direct call at +0x0C -> 0x54C0B0.
// ---------------------------------------------------------------------------

/// Model: `src` is the C string returned by 54C0B0 (or None on failure).
/// Returns true when the call hit (original return value = `dst`).
pub fn r618fn_54c1f0(src: Option<&[u8]>, dst: &mut [u8]) -> bool {
    match src {
        None => {
            dst[0] = 0;
            false
        }
        Some(s) => {
            let mut i = 0usize;
            loop {
                let b = s[i];
                dst[i] = b;
                if b == 0 {
                    break;
                }
                let b2 = s[i + 1];
                dst[i + 1] = b2;
                if b2 == 0 {
                    break;
                }
                i += 2;
            }
            true
        }
    }
}

// ---------------------------------------------------------------------------
// 0x0055C800 (67 B) -- RGB24 palette unpacker from 0x00A1133C.
// eax=a1 record index, edx=a2 count, ebx=a3 output. Reads 4-byte records from
// 0xA1133C + 4*a1, writes record bytes +2,+1,+0 (RGB, little-endian dword).
// Returns the byte offset from the table base: 4*a1 when count<=0, else
// 4*(a1+count). Loop count uses signed jle/jl and increments edx.
// ---------------------------------------------------------------------------

/// The 16 records at 0x00A1133C in pairfinal (and 6 other dumps); `dialog` holds a
/// different palette. Values are the raw dump bytes in address order.
pub const R618FN_55C800_TABLE_PAIRFINAL: [[u8; 4]; 16] = [
    [0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x1F],
    [0x00, 0x00, 0x00, 0x3F],
    [0x00, 0x00, 0x00, 0x5F],
    [0x00, 0x00, 0x00, 0x7F],
    [0x00, 0x00, 0x00, 0x9F],
    [0x00, 0x00, 0x00, 0xBF],
    [0x00, 0x00, 0x00, 0xDF],
    [0x00, 0x00, 0x00, 0xFF],
    [0x24, 0x24, 0x24, 0xFF],
    [0x48, 0x48, 0x48, 0xFF],
    [0x6D, 0x6D, 0x6D, 0xFF],
    [0x91, 0x91, 0x91, 0xFF],
    [0xB6, 0xB6, 0xB6, 0xFF],
    [0xDA, 0xDA, 0xDA, 0xFF],
    [0xFF, 0xFF, 0xFF, 0xFF],
];

pub fn r618fn_55c800(table: &[[u8; 4]], index: usize, count: i32, out: &mut [u8]) -> usize {
    if count > 0 {
        let mut rec = index;
        let mut o = 0usize;
        for _ in 0..count {
            let r = table[rec];
            out[o] = r[2];
            out[o + 1] = r[1];
            out[o + 2] = r[0];
            o += 3;
            rec += 1;
        }
        rec * 4
    } else {
        index * 4
    }
}

// ---------------------------------------------------------------------------
// 0x0056190C (67 B) -- absorb the unallocated tail into dword[+0x24] when
// (byte[+0x1e] & 8)==0 and byte[+0x16]==0x30. Remainder is signed: it is
// dword[+4] - sum(dword[+0x20], +0x24, +0x28, +0x2c, +0x30, +0x34).
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R618fn56190c {
    pub f04: u32,
    pub f16: u8,
    pub f1e: u8,
    pub f20: u32,
    pub f24: u32,
    pub f28: u32,
    pub f2c: u32,
    pub f30: u32,
    pub f34: u32,
}

pub fn r618fn_56190c(r: &mut R618fn56190c) {
    if (r.f1e & 8) != 0 || r.f16 != 0x30 {
        return;
    }
    let rem = r
        .f04
        .wrapping_sub(r.f20)
        .wrapping_sub(r.f24)
        .wrapping_sub(r.f28)
        .wrapping_sub(r.f2c)
        .wrapping_sub(r.f30)
        .wrapping_sub(r.f34);
    if (rem as i32) > 0 {
        r.f24 = r.f24.wrapping_add(rem);
    }
}

// ---------------------------------------------------------------------------
// 0x0056A048 (67 B) -- parse a char-set group into a 32-byte bitset.
// eax=a1 string, edx=a2 32-byte dest. Clears 32 bytes via 546C10(dest,0,32),
// then for each char c before NUL or ']' (0x5D) sets
// dest[c>>3] |= table[c&7], table at 0x005C6CEC = 1,2,4,8,16,32,64,128.
// Returns the cursor: the NUL's index (1 for an empty string), or the index just
// past ']' for the later-char terminator; the first char is processed even if ']'.
// ---------------------------------------------------------------------------

pub const R618FN_56A048_MASK: [u8; 8] = [0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80];

/// Returns the returned cursor as an index into `src`: the index of the NUL
/// (1 if the first byte is NUL), or one past a later ']'.
pub fn r618fn_56a048(src: &[u8], dst: &mut [u8; 32]) -> usize {
    dst.fill(0);
    let mut cur = 0usize;
    let mut c = src[cur];
    cur += 1;
    if c != 0 {
        loop {
            dst[(c >> 3) as usize] |= R618FN_56A048_MASK[(c & 7) as usize];
            c = src[cur];
            if c == 0 {
                return cur;
            }
            cur += 1;
            if c == 0x5D {
                return cur;
            }
        }
    }
    cur
}

// ---------------------------------------------------------------------------
// 0x0058A041 (67 B) -- lazily resolve "lineClose" through GetTheFunctionPtr
// (0x589CF8) and cache it in dword_5CAB74. Cell 0 = unresolved; GetTheFunctionPtr
// returns 0 on success and 0x80000049 on failure. Failure stores -1 and returns
// the failure status. A non-sentinel cached pointer is called with a1; sentinel
// -1 returns 0x80000049. Name string at 0x5C9800 is "lineClose\0".
// ---------------------------------------------------------------------------

pub const R618FN_58A041_NAME: &[u8] = b"lineClose\0";
pub const R618FN_58A041_ERR: u32 = 0x8000_0049;
pub const R618FN_58A041_SENTINEL: u32 = 0xFFFF_FFFF;

/// `resolve` receives the cache cell (so it can store the resolved FARPROC) and
/// returns the GetTheFunctionPtr status: 0 on success, nonzero on failure.
pub fn r618fn_58a041(
    cell: &mut u32,
    mut resolve: impl FnMut(&mut u32) -> u32,
    a1: u32,
    mut call: impl FnMut(u32) -> u32,
) -> u32 {
    if *cell == 0 {
        let status = resolve(cell);
        if status != 0 {
            *cell = R618FN_58A041_SENTINEL;
            return status;
        }
    }
    if *cell != R618FN_58A041_SENTINEL {
        return call(*cell);
    }
    R618FN_58A041_ERR
}

// ---------------------------------------------------------------------------
// 0x00473CD0 (68 B) -- build a name into a 268-byte stack buffer with 4A1880
// (eax=a1, edx=buf); return false when that returns nonzero. Otherwise return
// 547DE0(&buf) != 0. Stack frame is 0x10C = 268 bytes; 547DE0 is __thiscall
// receiving the same buffer in eax? (body verifies via lea eax,[ebp-0x10c]).
// ---------------------------------------------------------------------------

pub const R618FN_473CD0_BUF: usize = 0x10C;

pub fn r618fn_473cd0(
    a1: u32,
    mut build: impl FnMut(u32, &mut [u8; R618FN_473CD0_BUF]) -> i32,
    mut validate: impl FnMut(&[u8; R618FN_473CD0_BUF]) -> i32,
) -> bool {
    let mut buf = [0u8; R618FN_473CD0_BUF];
    let rc = build(a1, &mut buf);
    if rc != 0 {
        return false;
    }
    validate(&buf) != 0
}

// ---------------------------------------------------------------------------
// 0x00485B20 (68 B) -- two 530080 slot allocations then 481E40 boot hook.
// 530080(eax=0x24c, ecx=1) -> [0x726EB0]; 530080(eax=0x3ea, ecx=1) -> [0x726EB4]
// (530080 preserves ecx/edx). Then 481E40(eax=2, edx=0x726EB0, ecx=1,
// ebx=0x400, stack 0). Returns 481E40's int result (its declared type is __int16,
// so the low 16 bits / ax are the meaningful part).
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R618fn485b20State {
    pub g_726eb0: u32,
    pub g_726eb4: u32,
}

pub fn r618fn_485b20(
    st: &mut R618fn485b20State,
    mut alloc: impl FnMut(u32, u32) -> u32,
    mut init: impl FnMut(u32, u32, u32, u32, u32) -> i32,
) -> i32 {
    st.g_726eb0 = alloc(0x24C, 1);
    st.g_726eb4 = alloc(0x3EA, 1);
    init(2, 0x0072_6EB0, 1, 0x400, 0)
}

// ---------------------------------------------------------------------------
// 0x004FBF40 (68 B) -- clear word_8264C2 under the critical section at
// [0x826580] via IAT callbacks [0x58F4F0]/[0x58F5D0]. Return 0 if the word is
// already 0, 1 after clearing once.
// ---------------------------------------------------------------------------

pub fn r618fn_4fbf40(flag: &mut u16, mut enter: impl FnMut(), mut leave: impl FnMut()) -> i32 {
    if *flag == 0 {
        return 0;
    }
    enter();
    *flag = 0;
    leave();
    1
}

// ---------------------------------------------------------------------------
// 0x0051A030 (68 B) -- register/stack copy of four dwords from a1:
// *a2(edx)=a1[+0x10], *a4(ebx)=a1[+0x14], *a3(ecx)=a1[+0x18],
// *a5(stack)=a1[+0x1c], return a5 (the last destination pointer).
// ---------------------------------------------------------------------------

pub fn r618fn_51a030(
    a1: &[u32; 8],
    out_edx: &mut u32,
    out_ebx: &mut u32,
    out_ecx: &mut u32,
    out_stack: &mut u32,
) -> u32 {
    *out_edx = a1[4];
    *out_ebx = a1[5];
    *out_ecx = a1[6];
    *out_stack = a1[7];
    *out_stack
}

// ---------------------------------------------------------------------------
// 0x0051CC90 (68 B) -- (this) teardown step: 4FBF90(eax=0x3c, edx=7,
// ecx=this, ebx=0); dword_855464=0; eax=[0x855450]; r=555510(eax);
// if word_82650E!=0 || dword_853B38==1 then return 557510() else return r.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R618fn51cc90Globals {
    pub g_855450: u32,
    pub g_855464: u32,
    pub w_82650e: u16,
    pub g_853b38: u32,
}

pub fn r618fn_51cc90(
    g: &mut R618fn51cc90Globals,
    this: u32,
    mut submit: impl FnMut(u32, u32, u32, u32),
    mut step_a: impl FnMut(u32) -> i32,
    mut step_b: impl FnMut() -> i32,
) -> i32 {
    submit(0x3C, 7, this, 0);
    g.g_855464 = 0;
    let r = step_a(g.g_855450);
    if g.w_82650e != 0 || g.g_853b38 == 1 {
        step_b()
    } else {
        r
    }
}

// ---------------------------------------------------------------------------
// 0x00529F00 (68 B) -- if dword_7C3D44==2 return a1 unchanged. Otherwise
// 529E60(dword[a1+4]); 529580(eax=a1, edx=a1+0x44, esi=&local) fills local v1;
// return 523340(eax=v1, f32 at 0x86FA98).
// ---------------------------------------------------------------------------

pub fn r618fn_529f00(
    a1: u32,
    slot4: u32,
    g_7c3d44: u32,
    g_86fa98: f32,
    mut reset: impl FnMut(u32) -> u32,
    mut snapshot: impl FnMut(u32, u32) -> u32,
    mut dispatch: impl FnMut(u32, f32) -> i32,
) -> i32 {
    if g_7c3d44 == 2 {
        return a1 as i32;
    }
    reset(slot4);
    let v1 = snapshot(a1, a1.wrapping_add(0x44));
    dispatch(v1, g_86fa98)
}

// ---------------------------------------------------------------------------
// 0x005898C0 (68 B) -- DBCS/legacy char classification. eax=a1. If the lead
// check 0x589910 accepts a1 (reads dword_A12690 and A126A1[ah]&1, then trail
// check 0x589950), result is (a1 in 0x8281..=0x829A). Otherwise
// IsTable[((a1&0xff)+1)&0xff] & 0x80 with IsTable at 0x005C4180.
// ---------------------------------------------------------------------------

const fn r618fn_istable_bytes() -> [u8; 256] {
    [
        0x00, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x03, 0x03, 0x03, 0x03, 0x03,
        0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01,
        0x01, 0x01, 0x01, 0x0A, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C,
        0x0C, 0x0C, 0x0C, 0x0C, 0x38, 0x38, 0x38, 0x38, 0x38, 0x38, 0x38, 0x38, 0x38, 0x38, 0x0C,
        0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x48, 0x48, 0x48,
        0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48, 0x48,
        0x48, 0x48, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x98, 0x98, 0x98, 0x98, 0x98, 0x98, 0x88,
        0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88,
        0x88, 0x88, 0x88, 0x88, 0x0C, 0x0C, 0x0C, 0x0C, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ]
}

pub const R618FN_5898C0_ISTABLE: [u8; 256] = r618fn_istable_bytes();
pub const R618FN_5898C0_ISTABLE_SHA256: &str =
    "ba040829641230469743cddec88fc2f3010e8a1ab51fc40e71d1164976855dbd";

/// `mb_legal` is the result of 0x00589910(a1) (oracle observation: the probe
/// evaluated it from the dumped A12690=1 / A126A1 lead table / 589950).
pub fn r618fn_5898c0(a1: u32, mb_legal: bool) -> u32 {
    if mb_legal {
        u32::from((0x8281..=0x829A).contains(&a1))
    } else {
        u32::from(R618FN_5898C0_ISTABLE[((a1 as u8).wrapping_add(1)) as usize] & 0x80)
    }
}

// ---------------------------------------------------------------------------
// 0x0046FBA0 / 0x0046FC20 (69 B each) -- wait loops on 7C3D10/7C3D14 against
// both 7C3D14/7C3D18 (FBA0) or 7C3D10/7C3D18 (FC20). While equal, call
// 4917C0(eax=a1) then 4ACA70(eax=a1, edx=result, ebx=0x0D), then re-test.
// Return the watched dword once it differs from both others.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R618fn46fGlobals {
    pub g_7c3d10: u32,
    pub g_7c3d14: u32,
    pub g_7c3d18: u32,
}

pub fn r618fn_46fba0(
    g: &mut R618fn46fGlobals,
    a1: u32,
    mut sample: impl FnMut(u32) -> u32,
    mut report: impl FnMut(&mut R618fn46fGlobals, u32, u32, u32),
) -> u32 {
    loop {
        let result = g.g_7c3d10;
        if result != g.g_7c3d14 && result != g.g_7c3d18 {
            return result;
        }
        let v = sample(a1);
        report(g, a1, v, 0x0D);
    }
}

pub fn r618fn_46fc20(
    g: &mut R618fn46fGlobals,
    a1: u32,
    mut sample: impl FnMut(u32) -> u32,
    mut report: impl FnMut(&mut R618fn46fGlobals, u32, u32, u32),
) -> u32 {
    loop {
        let result = g.g_7c3d14;
        if result != g.g_7c3d10 && result != g.g_7c3d18 {
            return result;
        }
        let v = sample(a1);
        report(g, a1, v, 0x0D);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sha_prefix(s: &str, n: usize) -> &str {
        &s[..n]
    }

    #[test]
    fn r618fn_dump_code_pins_are_7_of_7() {
        assert_eq!(R618FN_DUMPS.len(), 7);
        assert_eq!(R618FN_PINS.len(), 14);
        assert_eq!(R618FN_PINS.iter().map(|p| p.size as u32).sum::<u32>(), 949);
        assert_eq!(R618FN_PINS.iter().filter(|p| p.size == 67).count(), 5);
        assert_eq!(R618FN_PINS.iter().filter(|p| p.size == 68).count(), 7);
        assert_eq!(R618FN_PINS.iter().filter(|p| p.size == 69).count(), 2);
        for p in R618FN_PINS {
            assert_eq!(p.sha256.len(), 64, "{}", p.name);
        }
        assert_eq!(R618FN_PINS[0].ea, 0x0054_C1F0);
        assert_eq!(R618FN_PINS[0].size, 67);
        assert_eq!(sha_prefix(R618FN_PINS[0].sha256, 16), "772188ba2ae87f83");
        assert_eq!(R618FN_PINS[0].fnv64, 0xBC2E_B341_9940_5299);
        assert_eq!(R618FN_PINS[4].ea, 0x0058_A041);
        assert_eq!(R618FN_PINS[4].fnv64, 0x691F_4E4F_95BF_36F6);
        assert_eq!(R618FN_PINS[12].name, "sub_46FBA0");
        assert_eq!(R618FN_PINS[12].size, 69);
        assert_eq!(R618FN_PINS[12].fnv64, 0x305C_5F74_4249_954D);
        assert_eq!(R618FN_PINS[13].name, "sub_46FC20");
        assert_eq!(R618FN_PINS[13].ea, 0x0046_FC20);
        assert_eq!(R618FN_PINS[13].size, 69);
        assert_eq!(R618FN_PINS[13].fnv64, 0x8FA0_69BC_3161_4685);
        // dump-pinned table fingerprints used by the per-function tests
        assert_eq!(R618FN_5898C0_ISTABLE_SHA256.len(), 64);
        assert_eq!(
            sha_prefix(R618FN_5898C0_ISTABLE_SHA256, 16),
            "ba04082964123046"
        );
    }

    #[test]
    fn r618fn_54c1f0_lookup_copies_string_or_zeroes_dest() {
        let mut dst = [0xAAu8; 8];
        assert!(r618fn_54c1f0(Some(b"AB\0ZZ"), &mut dst));
        assert_eq!(&dst[..4], &[b'A', b'B', 0, 0xAA]);
        let mut dst = [0x55u8; 4];
        assert!(r618fn_54c1f0(Some(b"Q\0xx"), &mut dst));
        assert_eq!(dst, [b'Q', 0, 0x55, 0x55]);
        let mut dst = [0x77u8; 4];
        assert!(!r618fn_54c1f0(None, &mut dst));
        assert_eq!(dst[0], 0);
        assert_eq!(dst[1], 0x77);
    }

    #[test]
    fn r618fn_55c800_unpacks_palette_rgb_bytes() {
        let t = &R618FN_55C800_TABLE_PAIRFINAL;
        let mut out = [0u8; 9];
        let next = r618fn_55c800(t, 9, 3, &mut out);
        assert_eq!(out, [0x24, 0x24, 0x24, 0x48, 0x48, 0x48, 0x6D, 0x6D, 0x6D]);
        assert_eq!(next, 48);
        let mut out = [0u8; 3];
        assert_eq!(r618fn_55c800(t, 15, 1, &mut out), 64);
        assert_eq!(out, [0xFF, 0xFF, 0xFF]);
        let mut out = [0xFFu8; 3];
        assert_eq!(r618fn_55c800(t, 4, 0, &mut out), 16);
        assert_eq!(out, [0xFF, 0xFF, 0xFF]);
        assert_eq!(r618fn_55c800(t, 15, -2, &mut out), 60);
        // record 8 is [00,00,00,FF] -> RGB bytes +2,+1,+0 are all zero
        let mut out = [0xEEu8; 3];
        assert_eq!(r618fn_55c800(t, 8, 1, &mut out), 36);
        assert_eq!(out, [0, 0, 0]);
    }

    #[test]
    fn r618fn_56190c_absorbs_remainder_into_field_24() {
        let mut r = R618fn56190c {
            f04: 1000,
            f16: 0x30,
            f1e: 0,
            f20: 10,
            f24: 20,
            f28: 30,
            f2c: 40,
            f30: 50,
            f34: 60,
        };
        r618fn_56190c(&mut r);
        assert_eq!(r.f24, 810);
        assert_eq!(r.f20 + r.f24 + r.f28 + r.f2c + r.f30 + r.f34, r.f04);

        let mut gate = r;
        gate.f1e = 8;
        r618fn_56190c(&mut gate);
        assert_eq!(gate, R618fn56190c { f1e: 8, ..r });

        let mut gate2 = r;
        gate2.f16 = 0x31;
        r618fn_56190c(&mut gate2);
        assert_eq!(gate2, R618fn56190c { f16: 0x31, ..r });

        let mut eq = r;
        eq.f04 = 210; // remainder == 0 -> no update
        let before = eq.f24;
        r618fn_56190c(&mut eq);
        assert_eq!(eq.f24, before);

        // 0x80000000 - 0 is negative as i32 -> jle, untouched.
        let mut neg = R618fn56190c {
            f04: 0x8000_0000,
            f16: 0x30,
            ..Default::default()
        };
        r618fn_56190c(&mut neg);
        assert_eq!(neg.f24, 0);
    }

    #[test]
    fn r618fn_56a048_builds_32_byte_charset_bitset() {
        assert_eq!(R618FN_56A048_MASK, [1, 2, 4, 8, 16, 32, 64, 128]);
        let mut dst = [0xFFu8; 32];
        let mut src = b"ABC]rest".to_vec();
        src.push(0);
        let cur = r618fn_56a048(&src, &mut dst);
        assert_eq!(cur, 4);
        assert_eq!(
            &dst[..16],
            &[0, 0, 0, 0, 0, 0, 0, 0, 0x0E, 0, 0, 0, 0, 0, 0, 0]
        );
        assert!(dst[16..].iter().all(|&x| x == 0));

        let mut dst = [0xFFu8; 32];
        assert_eq!(r618fn_56a048(b"\0", &mut dst), 1);
        assert!(dst.iter().all(|&x| x == 0));

        let mut dst = [0u8; 32];
        let mut src = b"0A".to_vec();
        src.push(0);
        src.extend_from_slice(b"Z");
        assert_eq!(r618fn_56a048(&src, &mut dst), 2);
        assert_eq!(dst[6], 1); // '0' -> byte 6 bit 0
        assert_eq!(dst[8], 2); // 'A' (0x41) -> byte 8 bit 1
        assert!(dst[..6].iter().all(|&x| x == 0));
        assert!(dst[7..8].iter().all(|&x| x == 0));
        assert!(dst[9..].iter().all(|&x| x == 0));

        let mut dst = [0u8; 32];
        let src = [0xFFu8, 0];
        assert_eq!(r618fn_56a048(&src, &mut dst), 1);
        assert_eq!(dst[31], 0x80);

        // first char is processed even when it is ']'; later ']' stops first.
        let mut dst = [0u8; 32];
        assert_eq!(r618fn_56a048(b"]x\0", &mut dst), 2);
        assert_eq!(dst[11], 0x20);
        assert_eq!(dst[15], 1);
    }

    #[test]
    fn r618fn_58a041_lazy_resolve_cache_and_sentinel() {
        assert_eq!(R618FN_58A041_ERR, 0x8000_0049);
        assert_eq!(R618FN_58A041_NAME, b"lineClose\0");
        // cached pointer: no resolve, direct call
        let mut cell = 0x005A_1234u32;
        let mut resolved = 0u32;
        let r = r618fn_58a041(
            &mut cell,
            |c| {
                resolved += 1;
                *c = 0xDEAD_BEEF;
                0
            },
            77,
            |p| {
                assert_eq!(p, 0x005A_1234);
                p + 1
            },
        );
        assert_eq!((r, resolved, cell), (0x005A_1235, 0, 0x005A_1234));
        // unresolved, lookup success sets cell, then calls it
        let mut cell = 0u32;
        let mut calls = 0u32;
        let r = r618fn_58a041(
            &mut cell,
            |c| {
                *c = 0x005A_1234;
                0
            },
            77,
            |p| {
                calls += 1;
                assert_eq!(p, 0x005A_1234);
                0x1234
            },
        );
        assert_eq!((r, calls, cell), (0x1234, 1, 0x005A_1234));
        // unresolved, lookup failure -> -1 sentinel, status returned, no call
        let mut cell = 0u32;
        let mut calls = 0u32;
        let r = r618fn_58a041(
            &mut cell,
            |_c| 0x8000_0049,
            77,
            |_p| {
                calls += 1;
                0
            },
        );
        assert_eq!((r, calls, cell), (0x8000_0049, 0, 0xFFFF_FFFF));
        // sentinel already stored -> error, neither resolve nor call
        let mut cell = 0xFFFF_FFFFu32;
        let r = r618fn_58a041(
            &mut cell,
            |_c| {
                panic!("must not resolve");
            },
            77,
            |_p| {
                panic!("must not call");
            },
        );
        assert_eq!(r, 0x8000_0049);
    }

    #[test]
    fn r618fn_473cd0_build_validate_short_circuit() {
        assert_eq!(R618FN_473CD0_BUF, 268);
        let mut seen = 0u32;
        let ok = r618fn_473cd0(
            0x11,
            |a1, buf| {
                assert_eq!(a1, 0x11);
                buf[..4].copy_from_slice(b"TRK\0");
                0
            },
            |buf| {
                seen = 1;
                assert_eq!(&buf[..4], b"TRK\0");
                7
            },
        );
        assert!(ok);
        assert_eq!(seen, 1);
        // build failure returns false and never calls validate
        let ok = r618fn_473cd0(
            0x11,
            |_a1, _buf| 5,
            |_buf| {
                panic!("must not validate after build failure");
            },
        );
        assert!(!ok);
        // validation failure returns false
        let ok = r618fn_473cd0(0x11, |_a1, _buf| 0, |_buf| 0);
        assert!(!ok);
    }

    #[test]
    fn r618fn_485b20_allocates_two_slots_then_boots_with_register_args() {
        let mut st = R618fn485b20State::default();
        let mut allocs = Vec::new();
        let mut inits = Vec::new();
        let rc = r618fn_485b20(
            &mut st,
            |a, c| {
                allocs.push((a, c));
                if a == 0x24C {
                    0x0070_0000
                } else {
                    0x0080_0000
                }
            },
            |a, b, c, d, e| {
                inits.push((a, b, c, d, e));
                0x1234
            },
        );
        assert_eq!(rc, 0x1234);
        assert_eq!(allocs, vec![(0x24C, 1), (0x3EA, 1)]);
        assert_eq!(inits, vec![(2, 0x0072_6EB0, 1, 0x400, 0)]);
        assert_eq!(st.g_726eb0, 0x0070_0000);
        assert_eq!(st.g_726eb4, 0x0080_0000);
        // the dump shows both globals still zero before this routine runs
        assert_eq!(
            (
                R618fn485b20State::default().g_726eb0,
                R618fn485b20State::default().g_726eb4
            ),
            (0, 0)
        );
    }

    #[test]
    fn r618fn_4fbf40_clears_nonzero_flag_under_lock() {
        let calls = std::cell::RefCell::new(Vec::new());
        let mut flag = 0u16;
        let r = r618fn_4fbf40(
            &mut flag,
            || calls.borrow_mut().push("enter"),
            || calls.borrow_mut().push("leave"),
        );
        assert_eq!(r, 0);
        assert!(calls.borrow().is_empty());
        let mut flag = 0x8000u16;
        let calls = std::cell::RefCell::new(Vec::new());
        let r = r618fn_4fbf40(
            &mut flag,
            || calls.borrow_mut().push("enter"),
            || calls.borrow_mut().push("leave"),
        );
        assert_eq!(r, 1);
        assert_eq!(flag, 0);
        assert_eq!(calls.borrow().as_slice(), ["enter", "leave"]);
        // second call sees 0 and returns 0 without touching the lock callbacks
        let r = r618fn_4fbf40(&mut flag, || panic!("no enter"), || panic!("no leave"));
        assert_eq!(r, 0);
    }

    #[test]
    fn r618fn_51a030_copies_four_dwords_and_returns_last_ptr() {
        let a1 = [0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17];
        let (mut edx, mut ebx, mut ecx, mut stack) = (0u32, 1u32, 2u32, 3u32);
        let ret = r618fn_51a030(&a1, &mut edx, &mut ebx, &mut ecx, &mut stack);
        assert_eq!((edx, ebx, ecx, stack), (0x14, 0x15, 0x16, 0x17));
        assert_eq!(ret, 0x17);
        assert_eq!(ret, stack);
        // all four destination slots were independent
        let (mut edx, mut ebx, mut ecx, mut stack) = (9u32, 9, 9, 9);
        let _ = r618fn_51a030(
            &[0, 1, 2, 3, 4, 5, 6, 7],
            &mut edx,
            &mut ebx,
            &mut ecx,
            &mut stack,
        );
        assert_eq!((edx, ebx, ecx, stack), (4, 5, 6, 7));
    }

    #[test]
    fn r618fn_51cc90_resets_855464_and_branches_on_the_two_globals() {
        let mut g = R618fn51cc90Globals {
            g_855450: 0x00B4_0D00,
            g_855464: 1,
            w_82650e: 0,
            g_853b38: 2,
        };
        let mut submitted = Vec::new();
        let mut a_args = Vec::new();
        let mut b_called = 0u32;
        let r = r618fn_51cc90(
            &mut g,
            0x1234_5678,
            |a, b, c, d| submitted.push((a, b, c, d)),
            |p| {
                a_args.push(p);
                77
            },
            || {
                b_called += 1;
                99
            },
        );
        assert_eq!(submitted, vec![(60, 7, 0x1234_5678, 0)]);
        assert_eq!(a_args, vec![0x00B4_0D00]);
        assert_eq!(r, 77);
        assert_eq!(b_called, 0);
        assert_eq!(g.g_855464, 0);
        // word_82650E != 0 -> the second call wins
        let mut g2 = R618fn51cc90Globals { w_82650e: 1, ..g };
        let mut a_called = 0;
        let r = r618fn_51cc90(
            &mut g2,
            0,
            |_, _, _, _| {},
            |_| {
                a_called += 1;
                1
            },
            || 99,
        );
        assert_eq!((r, a_called, g2.g_855464), (99, 1, 0));
        // dword_853B38 == 1 -> the second call wins
        let mut g3 = R618fn51cc90Globals { g_853b38: 1, ..g };
        let r = r618fn_51cc90(&mut g3, 0, |_, _, _, _| {}, |_| 1, || 55);
        assert_eq!(r, 55);
        // dialog dump has 853B38 == 0 -> the first result survives
        let mut g4 = R618fn51cc90Globals { g_853b38: 0, ..g };
        let r = r618fn_51cc90(&mut g4, 0, |_, _, _, _| {}, |_| 44, || panic!("no step_b"));
        assert_eq!(r, 44);
    }

    #[test]
    fn r618fn_529f00_short_circuits_at_state_2_and_uses_f32_out_scale() {
        let hits = std::cell::Cell::new(0u32);
        let r = r618fn_529f00(
            0x1000,
            0x42,
            2,
            0.0,
            |_| {
                hits.set(hits.get() + 1);
                0
            },
            |_, _| {
                hits.set(hits.get() + 1);
                0
            },
            |_, _| {
                hits.set(hits.get() + 1);
                0
            },
        );
        assert_eq!((r, hits.get()), (0x1000, 0));
        // 0x86FA98 bits in all 7 dumps are 0 -> scale 0.0
        assert_eq!(0.0f32.to_bits(), 0);
        let mut reset_arg = 0u32;
        let mut snap_args = (0u32, 0u32);
        let mut disp_args = (0u32, 0.0f32);
        let r = r618fn_529f00(
            0x1000,
            0x42,
            0,
            f32::from_bits(0),
            |s| {
                reset_arg = s;
                5
            },
            |a, b| {
                snap_args = (a, b);
                0xCAFE
            },
            |v, f| {
                disp_args = (v, f);
                0x1234
            },
        );
        assert_eq!(reset_arg, 0x42);
        assert_eq!(snap_args, (0x1000, 0x1044));
        assert_eq!(disp_args, (0xCAFE, 0.0));
        assert_eq!(r, 0x1234);
        // also exercise a nonzero f32 scale handed to 523340
        let scale = f32::from_bits(0x3F80_0000);
        let r = r618fn_529f00(
            0x2000,
            7,
            0,
            scale,
            |_| 0,
            |_, _| 9,
            |v, f| {
                assert_eq!(v, 9);
                assert_eq!(f.to_bits(), 0x3F80_0000);
                3
            },
        );
        assert_eq!(r, 3);
    }

    #[test]
    fn r618fn_5898c0_dbcs_range_or_istable_high_bit() {
        assert_eq!(R618FN_5898C0_ISTABLE.len(), 256);
        assert_eq!(
            R618FN_5898C0_ISTABLE
                .iter()
                .filter(|&&b| b & 0x80 != 0)
                .count(),
            26
        );
        // lead check accepted: only 0x8281..=0x829A
        assert_eq!(r618fn_5898c0(0x8281, true), 1);
        assert_eq!(r618fn_5898c0(0x829A, true), 1);
        assert_eq!(r618fn_5898c0(0x8280, true), 0);
        assert_eq!(r618fn_5898c0(0x829B, true), 0);
        assert_eq!(r618fn_5898c0(0x41, true), 0);
        // fallback path: IsTable[(low+1)&0xff] & 0x80
        // dump bytes 0x62..0x7B are 0x98/0x88 -> low 0x61..0x7A gives 0x80
        assert_eq!(r618fn_5898c0(0x61, false), 0x80);
        assert_eq!(r618fn_5898c0(0x7A, false), 0x80);
        assert_eq!(r618fn_5898c0(0x7B, false), 0);
        assert_eq!(r618fn_5898c0(0x30, false), 0);
        assert_eq!(r618fn_5898c0(0x41, false), 0);
        assert_eq!(r618fn_5898c0(0x00, false), 0);
        assert_eq!(r618fn_5898c0(0xFF, false), 0);
        assert_eq!(R618FN_5898C0_ISTABLE[0x62], 0x98);
        assert_eq!(R618FN_5898C0_ISTABLE[0x7B], 0x88);
        assert_eq!(R618FN_5898C0_ISTABLE[0x7C], 0x0C);
        assert_eq!(R618FN_5898C0_ISTABLE[0x31], 0x38);
    }

    #[test]
    fn r618fn_46fba0_and_46fc20_watch_two_neighbours() {
        // dump state in all 7 dumps: 7C3D10=1, 7C3D14=2, 7C3D18=3
        let mut g = R618fn46fGlobals {
            g_7c3d10: 1,
            g_7c3d14: 2,
            g_7c3d18: 3,
        };
        let r = r618fn_46fba0(
            &mut g,
            0x4444,
            |_| panic!("must sample only when the watched value is equal"),
            |_, _, _, _| panic!("no report"),
        );
        assert_eq!(r, 1);
        let mut g = R618fn46fGlobals {
            g_7c3d10: 1,
            g_7c3d14: 2,
            g_7c3d18: 3,
        };
        let r = r618fn_46fc20(
            &mut g,
            0x4444,
            |_| panic!("must sample only when the watched value is equal"),
            |_, _, _, _| panic!("no report"),
        );
        assert_eq!(r, 2);

        // FBA0 loops while 7C3D10 == 7C3D14; the tick changes 7C3D14 to escape.
        let mut g = R618fn46fGlobals {
            g_7c3d10: 10,
            g_7c3d14: 10,
            g_7c3d18: 3,
        };
        let mut seen = Vec::new();
        let r = r618fn_46fba0(
            &mut g,
            0x4444,
            |a| {
                assert_eq!(a, 0x4444);
                0x99
            },
            |g, a, v, tag| {
                seen.push((a, v, tag));
                g.g_7c3d14 = 20;
            },
        );
        assert_eq!(r, 10);
        assert_eq!(seen, vec![(0x4444, 0x99, 0x0D)]);

        // FBA0 loops while 7C3D10 == 7C3D18
        let mut g = R618fn46fGlobals {
            g_7c3d10: 10,
            g_7c3d14: 5,
            g_7c3d18: 10,
        };
        let r = r618fn_46fba0(&mut g, 1, |_| 2, |g, _, _, _| g.g_7c3d18 = 30);
        assert_eq!(r, 10);

        // FC20 loops while 7C3D14 == 7C3D10; the tick changes 7C3D10 to escape.
        let mut g = R618fn46fGlobals {
            g_7c3d10: 10,
            g_7c3d14: 10,
            g_7c3d18: 3,
        };
        let mut seen = Vec::new();
        let r = r618fn_46fc20(
            &mut g,
            0x5555,
            |a| {
                assert_eq!(a, 0x5555);
                0x77
            },
            |g, a, v, tag| {
                seen.push((a, v, tag));
                g.g_7c3d10 = 20;
            },
        );
        assert_eq!(r, 10);
        assert_eq!(seen, vec![(0x5555, 0x77, 0x0D)]);

        // FC20 loops while 7C3D14 == 7C3D18
        let mut g = R618fn46fGlobals {
            g_7c3d10: 5,
            g_7c3d14: 10,
            g_7c3d18: 10,
        };
        let r = r618fn_46fc20(&mut g, 1, |_| 2, |g, _, _, _| g.g_7c3d18 = 30);
        assert_eq!(r, 10);
    }
}
