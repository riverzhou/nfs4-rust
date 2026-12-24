//! Round 596 Batch O -- dump-numeric alignment of eight high-caller helpers.
//!
//! Everything here is derived only from Hex-Rays decompilation
//! (`re/decompiled/all/...`) plus the read-only memory captures:
//!
//! * `build/rdc/pairfinal.full.bin` (+ the four companion sparse dumps
//!   `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`) read through the
//!   Round 593 `dumpread.py` helper (image base 0x400000 == guest VA),
//! * `docs/data/pairfinal_state.json` (tick 559) / `gstate_frame1435_state.json`,
//! * the R593-A dialog snapshot and the R593-C pause snapshot used only to
//!   confirm that the empty input buffer / disabled speech tables are not a
//!   pairfinal artefact.
//!
//! No image / reference / MAE / SSIM signal is used.
//!
//! | function | status | key dump observation |
//! |---|---|---|
//! | `sub_4EFE50` | verified | live FCE object 0x005DB1408 = `[0x00101014, 0x005DE1640, 0x446, 0x332]`; `dword_7CBAD0` points at it |
//! | `sub_54C0B0` | verified | BIGF archive @0x08D24BF8: count 28, `car2.fce` -> offset 326332/size 306456 |
//! | `sub_551970` | verified | 640x480x16 caller @0x4A2478; WIND @0x005C44A8/0x005C44E0: 640/480, format byte 16, code byte 120, pitch 1280 |
//! | `sub_5572A0` | verified | 12 code bytes `51 8B 48 0C 8B 40 10 FF 51 40 59 C3`; [obj+0xC]/[obj+0x10]/slot +0x40 |
//! | `sub_4820E0` | verified | code `B8 18 6D 72 00`; returned buffer 0x00726D18 is 64 zero bytes in all five dumps, len 0x00726D0C = 0 |
//! | `sub_4D2960` | verified | 48-vertex buffer @0x005BA654 with args (0,1571,500,585,0x5F10063F,raised); thresholds 0x7CB0B8=0, 0x8287C0=8 |
//! | `sub_5277D0` | verified | tick 559 gate (`279%7=6` -> NULL); 14 live pool slots @0x0087F76C point at 0x005C303C, life 96, invlen 0x3C2AAAAB |
//! | `sub_413A80` | verified | live gate globals remain zero-bank; Round646 dump-code oracle (7/7 dumps) covers 24 scratch-table request probes; unsigned `div ebx` fixed |
//!
//! Python re-reader: `build/recon/agent_round596/batch_o/verify_dump_align596_o.py`.
//! The unit tests inline the dump-observed words because the sparse images are
//! not available to CI.

#![allow(dead_code)]

/// The five sparse gameplay dumps in `build/rdc/`, in the order used below.
pub const R596_DUMP_NAMES: [&str; 5] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
];

#[inline]
const fn r596_f32(bits: u32) -> f32 {
    f32::from_bits(bits)
}

// ===========================================================================
// 1. sub_4EFE50 @ 0x004EFE50 -- destroy an FCE runtime object
// ===========================================================================
//
// 47 bytes (pairfinal.full.bin @0x4EFE50, identical in the other four dumps):
//   if (eax == 0) return 0;                       ; no free, returns 0
//   if (*(u32*)(eax + 4) != 0) sub_545B30(*(u32*)(eax + 4));
//   return sub_545B30(eax);                       ; sub_545B30(0) == 1
//
// The object is the runtime FCE header produced by sub_4EF280: [0] ==
// 0x00101014 (magic), [1] == sub_545990(...) pixel/block scratch buffer,
// [2]/[3] are the FCE counts. The live renderer pointer dword_7CBAD0 in
// pairfinal is 0x005DB1408; its [1] is 0x005DE1640 (allocator header
// [0x424D, 0x240E0, 0x5E05720, 0x5DB13F8] at 0x5DE1640-16), so both frees are
// actually exercised by the captured state.

pub const R596_4EFE50_CODE: [u8; 47] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x89, 0x45, 0xFC, 0x83, 0x7D, 0xFC, 0x00, 0x74, 0x1C, 0x8B,
    0x45, 0xFC, 0x83, 0x78, 0x04, 0x00, 0x74, 0x0B, 0x8B, 0x45, 0xFC, 0x8B, 0x40, 0x04, 0xE8, 0xBD,
    0x5C, 0x05, 0x00, 0x8B, 0x45, 0xFC, 0xE8, 0xB5, 0x5C, 0x05, 0x00, 0x89, 0xEC, 0x5D, 0xC3,
];
pub const R596_4EFE50_FIELD4_OFFSET: u32 = 4;
pub const R596_4EFE50_CALLEE: u32 = 0x0054_5B30;
pub const R596_4EFE50_FCE_MAGIC: u32 = 0x0010_1014;
pub const R596_4EFE50_LIVE_FCE_OBJ: u32 = 0x005D_B1408;
pub const R596_4EFE50_LIVE_FCE_FIELD4: u32 = 0x005D_E1640;
pub const R596_4EFE50_LIVE_FCE_COUNTS: [u32; 2] = [0x446, 0x332];
pub const R596_4EFE50_LIVE_RENDER_PTR_7CBAD0: u32 = 0x005D_B1408;
pub const R596_4EFE50_LIVE_RENDER_FLAG_7CBACC: u32 = 1;
pub const R596_4EFE50_BLOCK_TAG: u32 = 0x424D;

/// Model of sub_4EFE50. `field4_at` reads `[a1 + 4]`; `free` records the
/// sub_545B30 call (which returns 1 for both NULL and non-NULL).
pub fn r596_4efe50_destroy(
    a1: u32,
    field4_at: impl Fn(u32) -> u32,
    free: &mut impl FnMut(u32),
) -> i32 {
    if a1 == 0 {
        return 0;
    }
    let nested = field4_at(a1 + R596_4EFE50_FIELD4_OFFSET);
    if nested != 0 {
        free(nested);
    }
    free(a1);
    1
}

// ===========================================================================
// 2. sub_54C0B0 @ 0x0054C0B0 -- name/index lookup in a BIGF archive table
// ===========================================================================
//
// 15 bytes: push esi; mov esi,[esp+8] (5th arg); push esi; call 0x54BE60;
// pop esi; ret 4. It forwards eax/edx/ecx/ebx unchanged and supplies a5.
//
// sub_54BE60 recognises a1 through sub_54BDA0:
//   * byteswapped first dword == 0x42494746 ("BIGF") -> v7 == 2,
//   * then v11 = a1 + 16, entries are {u32 offset_be, u32 size_be, char name[]}
//     walked as `v11 = v11 + 8 + strlen(name) + 1`.
//   * name lookup is case-insensitive (stricmp); a2 == NULL selects a4-th entry.
//   * outputs *a3 = bswap(entry[0]) (offset), *a5 = bswap(entry[1]) (size);
//     return = entry + 8 (the name pointer). Miss writes 0/0 and returns NULL.
//
// pairfinal has two BIGF images in the heap: 0x08D24BF8 (28 entries) and
// 0x08D7DBB8 (27 entries). The table below is the first one decoded from
// dump memory; the raw header words at 0x08D24BF8 are
// [0x46474942, 0xFC644D00, 0x1C000000, 0x14020000], i.e. big-endian
// count 28, size 5_072_124, first offset 532, first size 4834.

pub const R596_54C0B0_CODE: [u8; 15] = [
    0x56, 0x8B, 0x74, 0x24, 0x08, 0x56, 0xE8, 0xA5, 0xFD, 0xFF, 0xFF, 0x5E, 0xC2, 0x04, 0x00,
];
pub const R596_54C0B0_ARCHIVE_VA: u32 = 0x08D2_4BF8;
pub const R596_54C0B0_ARCHIVE_HEADER: [u32; 4] =
    [0x4647_4942, 0xFC64_4D00, 0x1C00_0000, 0x1402_0000];
pub const R596_54C0B0_ARCHIVE_COUNT: u32 = 28;
pub const R596_54C0B0_ARCHIVE_SIZE: u32 = 5_072_124;
pub const R596_54C0B0_BIGF_MAGIC: u32 = 0x4249_4746;
pub const R596_54C0B0_8D7DBB8_VA: u32 = 0x08D7_DBB8;
pub const R596_54C0B0_8D7DBB8_COUNT: u32 = 27;
/// car2.fce as seen in the second archive (different from the first!).
pub const R596_54C0B0_8D7DBB8_CAR2: (u32, u32) = (19_872, 289_812);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R596BigfEntry {
    pub offset: u32,
    pub size: u32,
    pub name_va: u32,
    pub name: &'static str,
}

pub const R596_54C0B0_ENTRIES_8D24BF8: [R596BigfEntry; 28] = [
    R596BigfEntry {
        offset: 532,
        size: 4834,
        name_va: 0x08D24C10,
        name: "carp.txt",
    },
    R596BigfEntry {
        offset: 5368,
        size: 4834,
        name_va: 0x08D24C21,
        name: "carp1.txt",
    },
    R596BigfEntry {
        offset: 10204,
        size: 4834,
        name_va: 0x08D24C33,
        name: "carp2.txt",
    },
    R596BigfEntry {
        offset: 15040,
        size: 4834,
        name_va: 0x08D24C45,
        name: "carp3.txt",
    },
    R596BigfEntry {
        offset: 19876,
        size: 306456,
        name_va: 0x08D24C57,
        name: "car3.fce",
    },
    R596BigfEntry {
        offset: 326332,
        size: 306456,
        name_va: 0x08D24C68,
        name: "car2.fce",
    },
    R596BigfEntry {
        offset: 632788,
        size: 301864,
        name_va: 0x08D24C79,
        name: "car1.fce",
    },
    R596BigfEntry {
        offset: 934652,
        size: 265044,
        name_va: 0x08D24C8A,
        name: "dash.fce",
    },
    R596BigfEntry {
        offset: 1199696,
        size: 311680,
        name_va: 0x08D24C9B,
        name: "car.fce",
    },
    R596BigfEntry {
        offset: 1511376,
        size: 262188,
        name_va: 0x08D24CAB,
        name: "car00.tga",
    },
    R596BigfEntry {
        offset: 1773564,
        size: 262188,
        name_va: 0x08D24CBD,
        name: "dash00.tga",
    },
    R596BigfEntry {
        offset: 2035752,
        size: 262188,
        name_va: 0x08D24CD0,
        name: "car200.tga",
    },
    R596BigfEntry {
        offset: 2297940,
        size: 262188,
        name_va: 0x08D24CE3,
        name: "car100.tga",
    },
    R596BigfEntry {
        offset: 2560128,
        size: 262188,
        name_va: 0x08D24CF6,
        name: "car300.tga",
    },
    R596BigfEntry {
        offset: 2822316,
        size: 262188,
        name_va: 0x08D24D09,
        name: "dash.tga",
    },
    R596BigfEntry {
        offset: 3084504,
        size: 1562,
        name_va: 0x08D24D1A,
        name: "fedata.swe",
    },
    R596BigfEntry {
        offset: 3086068,
        size: 1316,
        name_va: 0x08D24D2D,
        name: "fedata.bri",
    },
    R596BigfEntry {
        offset: 3087384,
        size: 1535,
        name_va: 0x08D24D40,
        name: "fedata.ita",
    },
    R596BigfEntry {
        offset: 3088920,
        size: 1547,
        name_va: 0x08D24D53,
        name: "fedata.ger",
    },
    R596BigfEntry {
        offset: 3090468,
        size: 1555,
        name_va: 0x08D24D66,
        name: "fedata.eng",
    },
    R596BigfEntry {
        offset: 3092024,
        size: 1559,
        name_va: 0x08D24D79,
        name: "fedata.spa",
    },
    R596BigfEntry {
        offset: 3093584,
        size: 1468,
        name_va: 0x08D24D8C,
        name: "fedata.fre",
    },
    R596BigfEntry {
        offset: 3095052,
        size: 69992,
        name_va: 0x08D24D9F,
        name: "ocareng.bnk",
    },
    R596BigfEntry {
        offset: 3165044,
        size: 8552,
        name_va: 0x08D24DB3,
        name: "careng.ctb",
    },
    R596BigfEntry {
        offset: 3173596,
        size: 1089392,
        name_va: 0x08D24DC6,
        name: "careng.bnk",
    },
    R596BigfEntry {
        offset: 4262988,
        size: 8552,
        name_va: 0x08D24DD9,
        name: "careng.ltb",
    },
    R596BigfEntry {
        offset: 4271540,
        size: 733968,
        name_va: 0x08D24DEC,
        name: "scareng.bnk",
    },
    R596BigfEntry {
        offset: 5005508,
        size: 66616,
        name_va: 0x08D24E00,
        name: "dash.fsh",
    },
];
/// Lookup model of sub_54C0B0 (BIGF branch, v7 == 2). Returns
/// `(entry_index, offset, size)`; miss is `None` and mirrors the zeroed out
/// values. `name_va` of the hit is `entries[i].name_va` (the returned pointer).
pub fn r596_54c0b0_lookup(
    entries: &[R596BigfEntry],
    name: Option<&str>,
    index: u32,
) -> Option<(usize, u32, u32)> {
    match name {
        Some(name) => entries
            .iter()
            .enumerate()
            .find(|(_, e)| e.name.eq_ignore_ascii_case(name))
            .map(|(i, e)| (i, e.offset, e.size)),
        None => entries
            .get(index as usize)
            .map(|e| (index as usize, e.offset, e.size)),
    }
}

// ===========================================================================
// 3. sub_551970 @ 0x00551970 -- THRASH window/surface constructor wrapper
// ===========================================================================
//
// 15 bytes: push esi; mov esi,[0x5C39B0]; push esi; call 0x5517B0; pop esi; ret.
// The real routine is sub_5517B0(width=eax, height=edx, fmt=ebx, a4=stack):
//   fmt = fmt ? fmt : dword_5C3930 (16 in all dumps); fmt == 0 -> 8;
//   bpp = (fmt == 15) ? 16 : fmt;
//   reject width < 0 || width > 0x4000 || height < 0 || height > 0x2000;
//   format_code = sub_56AD10(fmt): 1->121, 4->122, 8->123, 15->126,
//                                  16->120, 24->127, 32->125, else 0 (fail);
//   pitch = ((align8(width*bpp) / bpp) * bpp) >> 3
//         == width*bpp/8 for the 16/24/32-bit formats here;
//   allocates 0x48+size bytes named "%dx%dx%d", zeroes them and writes WIND:
//     +0 0x57494E44, +4/+20 width, +8/+24 height, +28 fmt byte,
//     +29 format_code byte, +32 (own +0x38 format-info pointer),
//     +40 pitch, +44/+48 sub_56AE10() buffers, +52 extra;
//   if dword_5C6CF8 == 0 -> free + NULL; if either buffer is 0 -> free + NULL.
//   On allocation failure a4 != 0 increments dword_5C39A4.
//
// Dump proof: caller 0x4A2478 sets eax=0x280, edx=0x1E0, ecx=ebx=0x10 before
// `call 0x551970`; WIND records at 0x005C44A8 and 0x005C44E0 carry
// 640/480, format byte 16, code byte 120, pitch 1280 (0x500), and their two
// sub_56AE10 buffers live in the 0x052E00A0 arena (dword_5C6CF8=0x052E00A0).
// Same 640x480 fields in all five dumps (buffer pointers differ per capture).

pub const R596_551970_CODE: [u8; 15] = [
    0x56, 0x8B, 0x35, 0xB0, 0x39, 0x5C, 0x00, 0x56, 0xE8, 0x33, 0xFE, 0xFF, 0xFF, 0x5E, 0xC3,
];
pub const R596_551970_FLAG_VA: u32 = 0x005C_39B0;
pub const R596_551970_FLAG_VALUE: u32 = 1;
pub const R596_551970_DEFAULT_FORMAT_VA: u32 = 0x005C_3930;
pub const R596_551970_DEFAULT_FORMAT_VALUE: u32 = 0x10;
pub const R596_551970_FAIL_COUNTER_VA: u32 = 0x005C_39A4;
pub const R596_551970_ARENA_GLOBAL_VA: u32 = 0x005C_6CF8;
pub const R596_551970_ARENA_GLOBAL_PAIRFINAL: u32 = 0x052E_00A0;
pub const R596_551970_WIND_MAGIC: u32 = 0x5749_4E44;
pub const R596_551970_WIND_FLAG_BYTES: [u32; 2] = [0x0001_7810, 0x0002_7810];
pub const R596_551970_CALLSITE_4A2478: [u32; 4] = [0x280, 0x1E0, 0x10, 0x10];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R596WindSurface {
    pub va: u32,
    /// dword at +0x1c: byte 28 = format, byte 29 = sub_56AD10 code.
    pub format_tag: u32,
    pub width: u32,
    pub height: u32,
    pub pitch: u32,
    pub memory_a: u32,
    pub memory_b: u32,
}

pub const R596_551970_WIND_SURFACES: [R596WindSurface; 2] = [
    R596WindSurface {
        va: 0x005C_44A8,
        format_tag: 0x0001_7810,
        width: 640,
        height: 480,
        pitch: 1280,
        memory_a: 0x052E_00A8,
        memory_b: 0x052E_0830,
    },
    R596WindSurface {
        va: 0x005C_44E0,
        format_tag: 0x0002_7810,
        width: 640,
        height: 480,
        pitch: 1280,
        memory_a: 0x052E_00A8,
        memory_b: 0x052E_0830,
    },
];

/// sub_56AD10: format enum -> internal format code (0 = unsupported).
pub fn r596_56ad10_format_code(format: u32) -> u32 {
    match format {
        1 => 121,
        4 => 122,
        8 => 123,
        15 => 126,
        16 => 120,
        24 => 127,
        32 => 125,
        _ => 0,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R596SurfacePlan {
    pub effective_format: u32,
    pub bpp: u32,
    pub format_code: u32,
    pub pitch: u32,
}

/// Pure model of the validation/format/pitch prologue of sub_5517B0.
/// `default_format` is dword_5C3930 (16 in every capture).
pub fn r596_5517b0_plan(
    width: i32,
    height: i32,
    format_arg: u32,
    default_format: u32,
) -> Option<R596SurfacePlan> {
    let mut format = if format_arg == 0 {
        default_format
    } else {
        format_arg
    };
    if format == 0 {
        format = 8; // 0x5517CC: mov dword [esp+1c], 8
    }
    let bpp = if format == 15 { 16 } else { format };
    if !(0..=0x4000).contains(&width) || !(0..=0x2000).contains(&height) {
        return None;
    }
    let code = r596_56ad10_format_code(format);
    if code == 0 {
        return None;
    }
    let mut v = (width as u32).wrapping_mul(bpp).wrapping_add(7);
    v = (v & !0xFF) | ((v & 0xFF) & 0xF8); // and al, 0xF8
    let pitch = ((v / bpp).wrapping_mul(bpp)) >> 3;
    Some(R596SurfacePlan {
        effective_format: format,
        bpp,
        format_code: code,
        pitch,
    })
}

// ===========================================================================
// 4. sub_5572A0 @ 0x005572A0 -- virtual-dispatch thunk on dword object wrapper
// ===========================================================================
//
// 12 bytes (all five dumps):
//   push ecx                    ; saved a2 becomes the callee stack argument
//   mov ecx,[eax+0x0C]          ; ECX = vtable/interface pointer
//   mov eax,[eax+0x10]          ; EAX = extra argument
//   call dword ptr [ecx+0x40]   ; slot 16 of that interface
//   pop ecx                     ; restore a2
//   ret
//
// The decompiler prints `(*(int (__cdecl **)(int))(*(_DWORD *)(a1 + 12) + 64))(a2)`:
// it sees the stack argument (a2) and the slot, but not the EAX/ECX values.
// The 12 code bytes pin those down exactly. No live instance is registered in
// the captures: dword_5C57A0 == 0, dword_9EC394[0..4] == 0 and dword_5C5794 == 0
// in all five dumps (the registration routine sub_5577B0 increments 5C57A0),
// so the test uses the code words + a mock dispatch.

pub const R596_5572A0_CODE: [u8; 12] = [
    0x51, 0x8B, 0x48, 0x0C, 0x8B, 0x40, 0x10, 0xFF, 0x51, 0x40, 0x59, 0xC3,
];
pub const R596_5572A0_OBJ_VTABLE_OFFSET: u32 = 0x0C;
pub const R596_5572A0_OBJ_ARG_OFFSET: u32 = 0x10;
pub const R596_5572A0_VTABLE_SLOT_OFFSET: u32 = 0x40;
pub const R596_5572A0_NET_REGISTRY_COUNT_VA: u32 = 0x005C_57A0;
pub const R596_5572A0_NET_REGISTRY_COUNT: u32 = 0;
pub const R596_5572A0_NET_REGISTRY_TABLE_VA: u32 = 0x009E_C394;
pub const R596_5572A0_NET_REGISTRY_TABLE_FIRST: [u32; 4] = [0, 0, 0, 0];
pub const R596_5572A0_NET_INIT_FLAG_VA: u32 = 0x005C_5794;
pub const R596_5572A0_NET_INIT_FLAG: u32 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R596Vcall {
    /// ECX at the callee: `[obj + 0x0C]` (interface pointer / this).
    pub ecx_this: u32,
    /// EAX at the callee: `[obj + 0x10]` (extra argument loaded by the thunk).
    pub eax_arg: u32,
    /// The saved ECX (a2) pushed before the call; first stack argument.
    pub stack_arg: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R596VcallObject {
    pub vtable_ptr: u32,
    pub context_arg: u32,
}

/// Model of the 12-byte thunk. `dispatch_target` is the code pointer read
/// from `[vtable_ptr + 0x40]`; `invoke` models calling it with the three
/// register/stack inputs observed above.
pub fn r596_5572a0_dispatch(
    obj: R596VcallObject,
    a2: i32,
    dispatch_target: impl Fn(u32) -> u32,
    invoke: &mut impl FnMut(u32, R596Vcall) -> i32,
) -> i32 {
    let target = dispatch_target(obj.vtable_ptr.wrapping_add(R596_5572A0_VTABLE_SLOT_OFFSET));
    invoke(
        target,
        R596Vcall {
            ecx_this: obj.vtable_ptr,
            eax_arg: obj.context_arg,
            stack_arg: a2,
        },
    )
}

// ===========================================================================
// 5. sub_4820E0 @ 0x004820E0 -- return the shared text-input buffer address
// ===========================================================================
//
// 10 bytes: push ebp; mov ebp,esp; mov eax,0x00726D18; pop ebp; ret.
// It returns the address of the 0x00726D18 text buffer; dword_726D0C is its
// length (sub_483F80 maintains it) and sub_481530 masks the buffer with '*'
// while dword_5B7618==2. The buffer is zero-filled and the length is 0 in all
// five gameplay dumps, plus the dialog and pause snapshots.

pub const R596_4820E0_CODE: [u8; 10] = [0x55, 0x89, 0xE5, 0xB8, 0x18, 0x6D, 0x72, 0x00, 0x5D, 0xC3];
pub const R596_4820E0_BUFFER_VA: u32 = 0x0072_6D18;
pub const R596_4820E0_LEN_GLOBAL_VA: u32 = 0x0072_6D0C;
pub const R596_4820E0_LEN_GLOBAL_VALUE: u32 = 0;
pub const R596_4820E0_BUFFER_FIRST_64_ZERO: [u8; 64] = [0u8; 64];

/// Returns the immediate embedded at code bytes 4..8 (little endian).
pub fn r596_4820e0_returns_va() -> u32 {
    u32::from_le_bytes([
        R596_4820E0_CODE[4],
        R596_4820E0_CODE[5],
        R596_4820E0_CODE[6],
        R596_4820E0_CODE[7],
    ])
}

// ===========================================================================
// 6. sub_4D2960 @ 0x004D2960 -- three 4-quad batches for a bevelled panel
// ===========================================================================
//
// Args (stdcall): x0=+0x10, y0=+0x14, w=+0x18, h=+0x1C, color=+0x20,
// raised=+0x24. If dword_7CB0B8 != 0 || (dword_8287C0 & 1) != 0 it tail-calls
// sub_4D2F10(x0,y0,w,h,color,raised); in every capture 7CB0B8=0 and 8287C0=8,
// so the custom path below is the live one.
//
// Local insets: v10 = raised ? 72.0 : 27.0; v11=27.0; v8=27.0; v9=27.0.
// Writes 48 x/y pairs (three 16-vertex blocks at 0x5BA654, 0x5BA854, 0x5BAA54;
// 32-byte THRASH vertices) and calls _THRASH_drawquad(4, block, table) three
// times (dword_9E7FD0 import -> 0x71221280 in pairfinal). Only the first four
// color slots (0x5BA664..0x5BA6C4) are written, with `color`; the remaining
// 44 color dwords are stale from earlier buffer users (0xFF100020 at 4..15,
// 0xFFFFFFFF at 16..47 in pairfinal) -- not part of this function's writes.
//
// Dump: all five dumps hold the same 48 vertices of
//   x0=0.0, y0=1571.0, w=500.0, h=585.0, color=0x5F10063F, raised=true.

pub const R596_4D2960_DUMP_XY_BITS: [[u32; 2]; 48] = [
    [0x00000000, 0x44CD6000],
    [0x43FA0000, 0x44CD6000],
    [0x43FA0000, 0x45051000],
    [0x00000000, 0x45051000],
    [0x41D80000, 0x44C46000],
    [0x43EC8000, 0x44C46000],
    [0x43EC8000, 0x44C7C000],
    [0x41D80000, 0x44C7C000],
    [0x00000000, 0x44C7C000],
    [0x43FA0000, 0x44C7C000],
    [0x43FA0000, 0x44CD6000],
    [0x00000000, 0x44CD6000],
    [0x41D80000, 0x45051000],
    [0x43EC8000, 0x45051000],
    [0x43EC8000, 0x4506C000],
    [0x41D80000, 0x4506C000],
    [0x00000000, 0x44C46000],
    [0x41D80000, 0x44C46000],
    [0x41D80000, 0x44C7C000],
    [0x00000000, 0x44C7C000],
    [0x43EC8000, 0x44C46000],
    [0x43FA0000, 0x44C46000],
    [0x43FA0000, 0x44C7C000],
    [0x43EC8000, 0x44C7C000],
    [0x43EC8000, 0x45051000],
    [0x43FA0000, 0x45051000],
    [0x43FA0000, 0x4506C000],
    [0x43EC8000, 0x4506C000],
    [0x00000000, 0x45051000],
    [0x41D80000, 0x45051000],
    [0x41D80000, 0x4506C000],
    [0x00000000, 0x4506C000],
    [0x41D80000, 0x44C46000],
    [0x43EC8000, 0x44C46000],
    [0x43EC8000, 0x44C7C000],
    [0x41D80000, 0x44C7C000],
    [0x41D80000, 0x45051000],
    [0x43EC8000, 0x45051000],
    [0x43EC8000, 0x4506C000],
    [0x41D80000, 0x4506C000],
    [0x00000000, 0x44C7C000],
    [0x41D80000, 0x44C7C000],
    [0x41D80000, 0x45051000],
    [0x00000000, 0x45051000],
    [0x43EC8000, 0x44C7C000],
    [0x43FA0000, 0x44C7C000],
    [0x43FA0000, 0x45051000],
    [0x43EC8000, 0x45051000],
];
pub const R596_4D2960_FLAG_B8_VA: u32 = 0x007C_B0B8;
pub const R596_4D2960_FLAG_B8_VALUE: u32 = 0;
pub const R596_4D2960_MODE_8287C0_VA: u32 = 0x0082_87C0;
pub const R596_4D2960_MODE_8287C0_VALUE: u32 = 8;
pub const R596_4D2960_RAISED_7CB07C_BITS: u32 = 0x4290_0000; // 72.0
pub const R596_4D2960_INSET_7CB080_BITS: u32 = 0x41D8_0000; // 27.0
pub const R596_4D2960_INSET_7CB084_BITS: u32 = 0x41D8_0000; // 27.0
pub const R596_4D2960_SECOND_COLOR_7CB094: u32 = 0x0000_10DC;
pub const R596_4D2960_VERTEX_VA: u32 = 0x005B_A654;
pub const R596_4D2960_INDEX_VA: u32 = 0x005B_AC54;
pub const R596_4D2960_DUMP_X0: f32 = 0.0;
pub const R596_4D2960_DUMP_Y0: f32 = 1571.0;
pub const R596_4D2960_DUMP_W: f32 = 500.0;
pub const R596_4D2960_DUMP_H: f32 = 585.0;
pub const R596_4D2960_DUMP_FILL_COLOR: u32 = 0x5F10_063F;
/// Stale (untouched) vertex color slots in pairfinal: vertices 4..15.
pub const R596_4D2960_DUMP_STALE_COLOR_4_15: u32 = 0xFF10_0020;
/// Stale color slots of blocks 2/3 (vertices 16..47).
pub const R596_4D2960_DUMP_STALE_COLOR_16_47: u32 = 0xFFFF_FFFF;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R596RectArgs {
    pub x0: f32,
    pub y0: f32,
    pub w: f32,
    pub h: f32,
    pub fill_color: u32,
    pub raised: bool,
}

/// True when sub_4D2960 delegates to sub_4D2F10 instead of drawing.
pub fn r596_4d2960_uses_delegate(flag_b8: u32, mode_8287c0: u32) -> bool {
    flag_b8 != 0 || (mode_8287c0 & 1) != 0
}

/// Pure model of the custom-path geometry: the 48 (x,y) pairs in memory
/// order (block 1: inner/top/hband/bottom, block 2: 4 corners,
/// block 3: top/bottom/left/right borders).
#[allow(clippy::too_many_arguments)]
pub fn r596_4d2960_quads(
    x0: f32,
    y0: f32,
    w: f32,
    h: f32,
    raised: bool,
    raised_border_bits: u32,
    inset80_bits: u32,
    inset84_bits: u32,
) -> [[f32; 2]; 48] {
    let v10 = r596_f32(if raised {
        raised_border_bits
    } else {
        inset80_bits
    });
    let v11 = r596_f32(inset80_bits);
    let v8 = r596_f32(inset84_bits);
    let v9 = v11;
    let mut v = [[0.0f32; 2]; 48];
    // Block 1 (0x5BA654..0x5BA854): four quads.
    v[0] = [x0, y0 + v10];
    v[1] = [x0 + w, y0 + v10];
    v[2] = [x0 + w, y0 + h - v11];
    v[3] = [x0, y0 + h - v11];
    v[4] = [x0 + v8, y0];
    v[5] = [x0 + w - v8, y0];
    v[6] = [x0 + w - v8, y0 + v9];
    v[7] = [x0 + v8, y0 + v9];
    v[8] = [x0, y0 + v9];
    v[9] = [x0 + w, y0 + v9];
    v[10] = [x0 + w, y0 + v10];
    v[11] = [x0, y0 + v10];
    v[12] = [x0 + v8, y0 + h - v11];
    v[13] = [x0 + w - v8, y0 + h - v11];
    v[14] = [x0 + w - v8, y0 + h];
    v[15] = [x0 + v8, y0 + h];
    // Block 2 (0x5BA854..0x5BAA54): four corner quads.
    v[16] = [x0, y0];
    v[17] = [x0 + v8, y0];
    v[18] = [x0 + v8, y0 + v9];
    v[19] = [x0, y0 + v9];
    v[20] = [x0 + w - v8, y0];
    v[21] = [x0 + w, y0];
    v[22] = [x0 + w, y0 + v9];
    v[23] = [x0 + w - v8, y0 + v9];
    v[24] = [x0 + w - v8, y0 + h - v9];
    v[25] = [x0 + w, y0 + h - v9];
    v[26] = [x0 + w, y0 + h];
    v[27] = [x0 + w - v8, y0 + h];
    v[28] = [x0, y0 + h - v9];
    v[29] = [x0 + v8, y0 + h - v9];
    v[30] = [x0 + v8, y0 + h];
    v[31] = [x0, y0 + h];
    // Block 3 (0x5BAA54..0x5BAC54): top, bottom, left, right border quads.
    v[32] = [x0 + v8, y0];
    v[33] = [x0 + w - v8, y0];
    v[34] = [x0 + w - v8, y0 + v9];
    v[35] = [x0 + v8, y0 + v9];
    v[36] = [x0 + v8, y0 + h - v9];
    v[37] = [x0 + w - v8, y0 + h - v9];
    v[38] = [x0 + w - v8, y0 + h];
    v[39] = [x0 + v8, y0 + h];
    v[40] = [x0, y0 + v9];
    v[41] = [x0 + v8, y0 + v9];
    v[42] = [x0 + v8, y0 + h - v9];
    v[43] = [x0, y0 + h - v9];
    v[44] = [x0 + w - v8, y0 + v9];
    v[45] = [x0 + w, y0 + v9];
    v[46] = [x0 + w, y0 + h - v9];
    v[47] = [x0 + w - v8, y0 + h - v9];
    v
}

// ===========================================================================
// 7. sub_5277D0 @ 0x005277D0 -- particle spawn from an emitter config
// ===========================================================================
//
// Layout of a1 (offsets read from the decompiled function):
//   +8  initial lifetime (dword), +12 v9 (modulus count),
//   +20/+24/+28 direction scale, +32 jitter scale,
//   +36/+40/+44 copied to slot +68/+72/+76,
//   +52 spin scale, +56 third-direction scale, +60 per-update drag (0.98),
//   +64 angular-flip flag, +68 arrow base, +72 arrow size, +76 arrow jitter,
//   +80 color dword (bytes 80..83), +88..91 color fade rates, +96 slot flag.
//
// Gate (dword_853B5C = tick, dword_7C3D44 = mode):
//   v10 = ((tick>>1) % (2*v9+2)) == 0;
//   if (mode==2 || (mode==1 && v10)) return NULL;
//   if ((tick>>1) % (v9+1) != 0) return NULL;
//   slot = sub_527350() -> first zero/first minimum in 600*128 pool @0x87F76C.
//
// Slot writes: [0]=[1]=a1+8; [2]=1.0/(double)[1]; byte 121=v10;
//   [3..5]=a2[0..2]; velocity [6..8] from v14/v15/v16 and a3/a4/a5;
//   [9]=a1+68 + rand*(a1+68*a1+76); [10]=[9]; [11]=a1+72*a3;
//   [12]=rand(); [13]=a1+52*a3; [14]=cos([12]*2pi); [15]=sin(...);
//   [16]=rand(); [17..19]=a1+36/40/44; byte122=0; [20]=a1+80 then byte-wise
//   subtract trunc(rand*byte(88..91)); byte120=a1+96; bytes116..119=0;
//   [31]=a1; if velocities all == +-0 -> [0]=0.
//
// Dump: tick 559, mode 0, config 0x005C303C (+8=96, +12=6). 279%7=6 -> this
// tick emits nothing. 14 live slots (0x87F76C + i*128, i=0..13) all point at
// 0x5C303C, carry [1]=96, [2]=0x3C2AAAAB (1/96), lifetimes
// 13,20,27,...,90,0,6 and byte121 alternating 1/0. Their field 36 obeys the
// update law  f36 = f44*((96-(life+1))/96) + f40  (all 14, |d|<1e-5), which
// pins the slot layout and the config field semantics to captured numbers.

pub const R596_5277D0_TICK_VA: u32 = 0x0085_3B5C;
pub const R596_5277D0_TICK: u32 = 559;
pub const R596_5277D0_MODE_VA: u32 = 0x007C_3D44;
pub const R596_5277D0_MODE: u32 = 0;
pub const R596_5277D0_CONFIG_VA: u32 = 0x005C_303C;
pub const R596_5277D0_POOL_VA: u32 = 0x0087_F76C;
pub const R596_5277D0_POOL_STRIDE: u32 = 128;
pub const R596_5277D0_LIVE_COUNT: usize = 14;
pub const R596_5277D0_LIFETIME: u32 = 96;
pub const R596_5277D0_INV_LIFETIME_BITS: u32 = 0x3C2A_AAAB;
pub const R596_5277D0_V9: u32 = 6;
pub const R596_5277D0_TWO_PI_BITS: u32 = 0x40C9_0FDB;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R596Emitter {
    /// VA of the emitter config (stored in slot dword 31).
    pub va: u32,
    /// +8: initial lifetime (dword).
    pub lifetime_08: u32,
    /// +12: v9 modulus count.
    pub v9_0c: u32,
    /// +20/+24/+28 direction scale (f32).
    pub f20: f32,
    pub f24: f32,
    pub f28: f32,
    /// +32 jitter scale.
    pub f32_: f32,
    /// +36/+40/+44 copied to slot +68/+72/+76.
    pub f36: f32,
    pub f40: f32,
    pub f44: f32,
    pub f52: f32,
    pub f56: f32,
    pub f60: f32,
    pub f64: u32,
    pub f68: f32,
    pub f72: f32,
    pub f76: f32,
    pub color_80: u32,
    pub fade_88_91: [u8; 4],
    pub byte_96: u8,
}

/// 0x005C303C as captured in pairfinal (all values are exact dump bits).
pub const R596_5277D0_CONFIG: R596Emitter = R596Emitter {
    va: R596_5277D0_CONFIG_VA,
    lifetime_08: 96,
    v9_0c: 6,
    f20: 0.0,
    f24: 3.0,
    f28: 0.0,
    f32_: 0.5,
    f36: 0.0,
    f40: 0.0,
    f44: 0.0,
    f52: r596_f32(0x3CA3_D70A), // 0.02
    f56: 0.0,
    f60: r596_f32(0x3F7A_E148), // 0.98
    f64: 0,
    f68: 0.5,
    f72: 4.0,
    f76: 0.5,
    color_80: 0x7FFF_FFFF,
    fade_88_91: [0, 0, 0, 0],
    byte_96: 0,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R596SpawnGate {
    pub emit: bool,
    /// byte 121 of the slot (`v10`).
    pub blink: bool,
}

/// Gate at the top of sub_5277D0 (before the slot allocator).
pub fn r596_5277d0_gate(tick: u32, v9: u32, mode: u32) -> R596SpawnGate {
    let half = (tick as i32) >> 1;
    let period = 2 * (v9 as i32) + 2;
    let blink = half % period == 0;
    if mode == 2 || (mode == 1 && blink) {
        return R596SpawnGate { emit: false, blink };
    }
    if half % (v9 as i32 + 1) != 0 {
        return R596SpawnGate { emit: false, blink };
    }
    R596SpawnGate { emit: true, blink }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R596Particle {
    /// The full 128-byte pool slot as 32 little-endian dwords.
    pub dwords: [u32; 32],
}

#[inline]
fn r596_bits(v: f32) -> u32 {
    v.to_bits()
}

/// Pure model of the spawn branch of sub_5277D0 (the sub_527350 pool
/// allocator is represented by returning a fresh zeroed 128-byte slot).
/// `rng` yields values in [0,1) as sub_54B9B0 does.
#[allow(clippy::too_many_arguments)]
pub fn r596_5277d0_spawn(
    cfg: &R596Emitter,
    a2: [u32; 3],
    a3: f32,
    a4: [f32; 3],
    a5: [f32; 3],
    a6: [f32; 3],
    tick: u32,
    mode: u32,
    rng: &mut dyn FnMut() -> f32,
) -> Option<R596Particle> {
    let gate = r596_5277d0_gate(tick, cfg.v9_0c, mode);
    if !gate.emit {
        return None;
    }
    let mut w = [0u32; 32];
    w[0] = cfg.lifetime_08;
    w[1] = cfg.lifetime_08;
    w[2] = ((1.0f64 / cfg.lifetime_08 as f64) as f32).to_bits();
    w[3] = a2[0];
    w[4] = a2[1];
    w[5] = a2[2];
    let r1 = rng() as f64;
    let r2 = rng() as f64;
    let r3 = rng() as f64;
    let v14 = (((r1 - 0.5) * cfg.f32_ as f64 + 1.0) * cfg.f20 as f64) as f32;
    let v15 = (((r2 - 0.5) * cfg.f32_ as f64 + 1.0) * cfg.f24 as f64) as f32;
    let v16 = (((r3 - 0.5) * cfg.f32_ as f64 + 1.0) * cfg.f28 as f64) as f32;
    let mut vx = v16 * a3 * a5[0];
    let mut vy = v16 * a3 * a5[1];
    let mut vz = v16 * a3 * a5[2];
    vy += v14 * a3;
    vx += v15 * a3 * a4[0];
    vy += v15 * a3 * a4[1];
    vz += v15 * a3 * a4[2];
    vx += cfg.f56 * a6[0];
    vy += cfg.f56 * a6[1];
    vz += cfg.f56 * a6[2];
    w[6] = r596_bits(vx);
    w[7] = r596_bits(vy);
    w[8] = r596_bits(vz);
    let r4 = rng() as f64;
    let arrow = (cfg.f68 as f64 + r4 * (cfg.f68 * cfg.f76) as f64) as f32;
    w[9] = r596_bits(arrow);
    w[10] = w[9];
    w[11] = r596_bits(cfg.f72 * a3);
    let r5 = rng();
    w[12] = r596_bits(r5);
    w[13] = r596_bits(cfg.f52 * a3);
    let v7 = f64::from(r5) * f64::from(r596_f32(R596_5277D0_TWO_PI_BITS));
    w[14] = r596_bits(v7.cos() as f32);
    w[15] = r596_bits(v7.sin() as f32);
    let r6 = rng();
    w[16] = r596_bits(r6);
    w[17] = r596_bits(cfg.f36);
    w[18] = r596_bits(cfg.f40);
    w[19] = r596_bits(cfg.f44);
    w[20] = cfg.color_80;
    if cfg.fade_88_91.iter().any(|&b| b != 0) {
        let mut bytes = w[20].to_le_bytes();
        for k in 0..4 {
            let r = rng();
            let sub = (r as f64 * cfg.fade_88_91[k] as f64) as u8;
            bytes[3 - k] = bytes[3 - k].wrapping_sub(sub);
        }
        w[20] = u32::from_le_bytes(bytes);
    }
    // bytes 120..123
    w[30] = (cfg.byte_96 as u32) | ((gate.blink as u32) << 8);
    // bytes 116..119 are zero (already), byte 122 zero (already)
    w[31] = cfg.va;
    if (w[6] & 0x7FFF_FFFF) == 0 && (w[7] & 0x7FFF_FFFF) == 0 && (w[8] & 0x7FFF_FFFF) == 0 {
        w[0] = 0;
    }
    Some(R596Particle { dwords: w })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R596LiveParticle {
    pub lifetime: u32,
    pub f36_bits: u32,
    pub f40_bits: u32,
    pub f44_bits: u32,
    pub f48_bits: u32,
    pub f56_bits: u32,
    pub f60_bits: u32,
    pub blink_121: u8,
    pub color_bits: u32,
}

pub const R596_5277D0_LIVE_SLOTS: [R596LiveParticle; 14] = [
    R596LiveParticle {
        lifetime: 13,
        f36_bits: 0x408342DE,
        f40_bits: 0x3F2F6C40,
        f44_bits: 0x40800000,
        f48_bits: 0x3FA24EFD,
        f56_bits: 0xBDE7959A,
        f60_bits: 0x3F7E5BA8,
        blink_121: 1,
        color_bits: 0x14A1BBC9,
    },
    R596LiveParticle {
        lifetime: 20,
        f36_bits: 0x406C1080,
        f40_bits: 0x3F104200,
        f44_bits: 0x40800000,
        f48_bits: 0x3F4F54A6,
        f56_bits: 0x3EBC2315,
        f60_bits: 0xBF6E172F,
        blink_121: 0,
        color_bits: 0x1DA9C1CE,
    },
    R596LiveParticle {
        lifetime: 27,
        f36_bits: 0x40594296,
        f40_bits: 0x3F0FB500,
        f44_bits: 0x40800000,
        f48_bits: 0x3FB3D848,
        f56_bits: 0xBF53C453,
        f60_bits: 0x3F0FD7C9,
        blink_121: 1,
        color_bits: 0x26B1C7D2,
    },
    R596LiveParticle {
        lifetime: 34,
        f36_bits: 0x4043767B,
        f40_bits: 0x3F032F40,
        f44_bits: 0x40800000,
        f48_bits: 0x3F6EC7CA,
        f56_bits: 0x3F6979AB,
        f60_bits: 0xBED200BD,
        blink_121: 0,
        color_bits: 0x30B9CDD7,
    },
    R596LiveParticle {
        lifetime: 41,
        f36_bits: 0x4035F020,
        f40_bits: 0x3F17C080,
        f44_bits: 0x40800000,
        f48_bits: 0x3F9A6D6A,
        f56_bits: 0x3E8A508D,
        f60_bits: 0x3F767B56,
        blink_121: 1,
        color_bits: 0x39C1D3DC,
    },
    R596LiveParticle {
        lifetime: 48,
        f36_bits: 0x401DED96,
        f40_bits: 0x3F026100,
        f44_bits: 0x40800000,
        f48_bits: 0x3F879BDC,
        f56_bits: 0x3F6E59BE,
        f60_bits: 0x3EBAD0CA,
        blink_121: 0,
        color_bits: 0x42C9D9E0,
    },
    R596LiveParticle {
        lifetime: 55,
        f36_bits: 0x4016765B,
        f40_bits: 0x3F2F2EC0,
        f44_bits: 0x40800000,
        f48_bits: 0x3FA0E8E2,
        f56_bits: 0xBD36D84B,
        f60_bits: 0x3F7FBEAC,
        blink_121: 1,
        color_bits: 0x4BD1DFE5,
    },
    R596LiveParticle {
        lifetime: 62,
        f36_bits: 0x3FFA2640,
        f40_bits: 0x3F144C80,
        f44_bits: 0x40800000,
        f48_bits: 0x3FB17232,
        f56_bits: 0xBF4166FA,
        f60_bits: 0x3F27B985,
        blink_121: 0,
        color_bits: 0x55DAE4EA,
    },
    R596LiveParticle {
        lifetime: 69,
        f36_bits: 0x3FE322CB,
        f40_bits: 0x3F30F040,
        f44_bits: 0x40800000,
        f48_bits: 0x3F5D8477,
        f56_bits: 0x3F29A91B,
        f60_bits: 0xBF3FB4CD,
        blink_121: 1,
        color_bits: 0x5EE2EAEE,
    },
    R596LiveParticle {
        lifetime: 76,
        f36_bits: 0x3FAA3E56,
        f40_bits: 0x3F09D200,
        f44_bits: 0x40800000,
        f48_bits: 0x3ED69D4F,
        f56_bits: 0xBF5FAFFE,
        f60_bits: 0x3EF8FF51,
        blink_121: 0,
        color_bits: 0x67EAF0F3,
    },
    R596LiveParticle {
        lifetime: 83,
        f36_bits: 0x3F8B7920,
        f40_bits: 0x3F16F240,
        f44_bits: 0x40800000,
        f48_bits: 0x3F380459,
        f56_bits: 0xBE475A7F,
        f60_bits: 0xBF7B1A12,
        blink_121: 1,
        color_bits: 0x70F2F6F8,
    },
    R596LiveParticle {
        lifetime: 90,
        f36_bits: 0x3F3AEED6,
        f40_bits: 0x3F059980,
        f44_bits: 0x40800000,
        f48_bits: 0x3E9790DE,
        f56_bits: 0xBE920377,
        f60_bits: 0x3F755E80,
        blink_121: 0,
        color_bits: 0x7AFAFCFC,
    },
    R596LiveParticle {
        lifetime: 0,
        f36_bits: 0x4092668B,
        f40_bits: 0x3F1DDF00,
        f44_bits: 0x40800000,
        f48_bits: 0x3F74792A,
        f56_bits: 0x3F75D2CD,
        f60_bits: 0xBE8EEC9F,
        blink_121: 1,
        color_bits: 0x0190B0C0,
    },
    R596LiveParticle {
        lifetime: 6,
        f36_bits: 0x408BFD63,
        f40_bits: 0x3F2A95C0,
        f44_bits: 0x40800000,
        f48_bits: 0x3FA25AEC,
        f56_bits: 0xBDEC3D80,
        f60_bits: 0x3F7E4A87,
        blink_121: 0,
        color_bits: 0x0B98B6C4,
    },
];

// ===========================================================================
// 8. sub_413A80 @ 0x00413A80 -- AI-radio speech request selector (verified by Round646 oracle)
// ===========================================================================
//
// Registers: EAX=a1 (request field [5]), EDX=a2 (variant), ECX=a3 (context,
// phase dword at +0x6C8 = 1736), EBX=a4 (bank index), stack [ebp+8]=a5 (car).
//   handle = dword_5CF098[3 * dword_5CCB98[9*a5]]
//   if dword_5AEBF4 == 0 -> return handle
//   if *(u32*)(dword_5CCB94 + 8*a4) == -1 -> return handle
//   base = bank.first + rand % bank.count;
//   switch on a2: 0->kind5, priority115, vol64, pan0xC000, id = special? specialTable : base;
//                 2->kind6, priority127, vol64, pan0, id=base;
//                 else kind5, priority127, pan0x3FFF, vol64/80 and id/base+16/+32
//                 by (phase % 8) and entry.second == 98 (special-car table).
//   if handle < 0 -> generic error log; then fills the 8-dword request at
//   ebp-0x38 and calls sub_525210(&request).
//
// The jump table at 0x413A5C (read from pairfinal) is
// [0x413BA7, 0x413BD8, 0x413C0C, 0x413C40, 0x413C71, 0x413CA5, 0x413CD6,
//  0x413D04] and is reproduced by `r596_413a80_variant`'s 8-way switch.
//
// PARTIAL: in all five gameplay dumps dword_5AEBF4 == 1 while dword_5CCB94 is
// NULL and dword_5CCB98[0..9] are all 0; therefore handle = dword_5CF098[0] =
// 0 (>=0, no error path) and the next read at dword_5CCB94 + 8*a4 = 8*a4 is an
// unmapped page-0 read. The selector cannot be exercised in these captures
// (the dialog / pause snapshots also keep 5CCB94=0). The switch above is
// verified only against decompilation and synthetic tables in the test.

pub const R596_413A80_ENABLED_VA: u32 = 0x005A_EBF4;
pub const R596_413A80_ENABLED_VALUE: u32 = 1;
pub const R596_413A80_BANK_PTR_VA: u32 = 0x005C_CB94;
pub const R596_413A80_BANK_PTR_VALUE: u32 = 0;
pub const R596_413A80_CAR_TABLE_VA: u32 = 0x005C_CB98;
pub const R596_413A80_CAR_TABLE_FIRST_9: [u32; 9] = [0; 9];
pub const R596_413A80_BANK_LOOKUP_VA: u32 = 0x005C_F098;
pub const R596_413A80_BANK_LOOKUP_FIRST: i32 = 0;
pub const R596_413A80_PHASE_OFFSET: u32 = 0x6C8;
pub const R596_413A80_JUMP_TABLE: [u32; 8] = [
    0x0041_3BA7,
    0x0041_3BD8,
    0x0041_3C0C,
    0x0041_3C40,
    0x0041_3C71,
    0x0041_3CA5,
    0x0041_3CD6,
    0x0041_3D04,
];
pub const R596_413A80_ERROR_STRING_VA: u32 = 0x0059_1D38;
pub const R596_413A80_LOWEST_MAPPED_VA: u32 = 0x0001_0000;

// Round646 dump-code observed-state oracle on all seven dumps (scratch bank
// tables: first=5000, count=100 except the special-car entry count=98, a5=3,
// a4=2, handle=77, a1=0x12345678, a3=ctx).  The seven dword-request heads
// below are the bytes the dumped code hands to 0x525210; only [4]/[5]/[7]
// (handle / a1 / ctx) are not part of `r596_413a80_variant`.
pub const R646_413A80_ORACLE_BASE: i32 = 5000;
pub const R646_413A80_ORACLE_RAND: u32 = 42;
pub const R646_413A80_ORACLE_HANDLE: i32 = 77;
pub const R646_413A80_ORACLE_A1: u32 = 0x1234_5678;
/// `[id, priority, volume, pan, handle, a1, kind]` for a2=0 base, a2=0
/// special(98), a2=2 base.
pub const R646_413A80_ORACLE_REQ_HEAD: [[i32; 7]; 3] = [
    [5042, 115, 64, 0xC000, 77, 0x1234_5678, 5],
    [111, 115, 64, 0xC000, 77, 0x1234_5678, 5],
    [5042, 127, 64, 0, 77, 0x1234_5678, 6],
];
pub const R646_413A80_ORACLE_PHASE_IDS_BASE: [i32; 8] =
    [5042, 5074, 5058, 5042, 5074, 5058, 5042, 5058];
pub const R646_413A80_ORACLE_PHASE_IDS_SPECIAL: [i32; 8] = [222, 444, 333, 222, 444, 333, 222, 333];
pub const R646_413A80_ORACLE_PHASE_VOLUME: [u32; 8] = [64, 64, 64, 80, 80, 80, 64, 64];
/// Unsigned `div ebx` in the retail body: 0xFFFFFFFF % 100 = 95, not -1.
/// The pre-fix Rust model treated `rand` as i32 and returned bank_base - 1.
pub const R646_413A80_ORACLE_UNSIGNED_MOD: [(u32, i32); 3] = [
    (0xFFFF_FFFF, 5095),
    (0x8000_0000, 5048),
    (0x8000_002A, 5090),
];
pub const R646_413A80_ORACLE_DISABLED_RET: i32 = 0x12345;
pub const R646_413A80_ORACLE_ENTRY_MINUS_ONE_RET: i32 = 0x12345;
pub const R646_413A80_ORACLE_NEG_HANDLE: i32 = -5;
pub const R646_413A80_ORACLE_LOG_STACK: [u32; 5] = [0x0059_1D38, 15, 0x0059_1D19, 1263, 3];
pub const R646_413A80_ORACLE_LOG_STACK_FALLBACK: [u32; 5] = [0x0059_1D38, 15, 0x0059_1D23, 1263, 3];

/// `dword_5CF098[3 * dword_5CCB98[9*a5]]` (the pre-condition handle).
pub fn r596_413a80_handle(car_tables: &[u32], lookup: &[i32], a5: u32) -> Option<i32> {
    let idx = *car_tables.get(9 * a5 as usize)? as usize;
    lookup.get(idx * 3).copied()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R596SpeechFirstStep {
    Return(i32),
    UnmappedRead { addr: u32 },
    Ready,
}

/// First decision after computing the handle. `read_i32` reads the bank
/// table entry at `addr` (None models an unmapped page).
pub fn r596_413a80_first_step(
    handle: i32,
    enabled: u32,
    bank_ptr: u32,
    a4: u32,
    read_i32: &mut dyn FnMut(u32) -> Option<i32>,
) -> R596SpeechFirstStep {
    if enabled == 0 {
        return R596SpeechFirstStep::Return(handle);
    }
    let addr = bank_ptr.wrapping_add(8 * a4);
    match read_i32(addr) {
        None => R596SpeechFirstStep::UnmappedRead { addr },
        Some(-1) => R596SpeechFirstStep::Return(handle),
        Some(_) => R596SpeechFirstStep::Ready,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R596SpeechRequest {
    pub id: i32,
    pub priority: i32,
    pub volume: u32,
    pub pan: u32,
    pub kind: i32,
}

#[allow(clippy::too_many_arguments)]
pub fn r596_413a80_variant(
    a2: u32,
    phase: u32,
    entry_second: u32,
    a5: u32,
    rand: u32,
    bank_base: i32,
    bank_count: i32,
    t_9c: &[u32],
    t_a4: &[u32],
    t_ac: &[u32],
    t_b4: &[u32],
) -> R596SpeechRequest {
    // 0x413ae8: xor edx,edx ; div ebx -- UNSIGNED remainder.  The old
    // `(rand as i32) % bank_count` was wrong for rand >= 0x80000000.
    let base = bank_base + (rand % bank_count as u32) as i32;
    let special = entry_second == 98;
    let get = |t: &[u32]| *t.get(9 * a5 as usize).unwrap_or(&0) as i32;
    if a2 == 0 {
        let id = if special { get(t_9c) } else { base };
        return R596SpeechRequest {
            id,
            priority: 115,
            volume: 64,
            pan: 0xC000,
            kind: 5,
        };
    }
    if a2 == 2 {
        return R596SpeechRequest {
            id: base,
            priority: 127,
            volume: 64,
            pan: 0,
            kind: 6,
        };
    }
    let (id, volume) = match phase % 8 {
        0 => (if special { get(t_a4) } else { base }, 64),
        1 => (if special { get(t_b4) } else { base + 32 }, 64),
        2 => (if special { get(t_ac) } else { base + 16 }, 64),
        3 => (if special { get(t_a4) } else { base }, 80),
        4 => (if special { get(t_b4) } else { base + 32 }, 80),
        5 => (if special { get(t_ac) } else { base + 16 }, 80),
        6 => (if special { get(t_a4) } else { base }, 64),
        7 => (if special { get(t_ac) } else { base + 16 }, 64),
        _ => unreachable!(),
    };
    R596SpeechRequest {
        id,
        priority: 127,
        volume,
        pan: 0x3FFF,
        kind: 5,
    }
}

// ===========================================================================
// Tests -- every expected number is a dump observation inlined above.
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r596_4efe50_dump_fce_destructor_order() {
        // Code shape: null check, [eax+4] non-null check, two calls to 0x545B30.
        assert_eq!(R596_4EFE50_CODE.len(), 47);
        assert_eq!(&R596_4EFE50_CODE[18..22], &[0x83, 0x78, 0x04, 0x00]);
        let rel1 = u32::from_le_bytes([
            R596_4EFE50_CODE[31],
            R596_4EFE50_CODE[32],
            R596_4EFE50_CODE[33],
            R596_4EFE50_CODE[34],
        ]);
        assert_eq!(0x004E_FE50u32 + 30 + 5 + rel1, R596_4EFE50_CALLEE);
        let rel2 = u32::from_le_bytes([
            R596_4EFE50_CODE[39],
            R596_4EFE50_CODE[40],
            R596_4EFE50_CODE[41],
            R596_4EFE50_CODE[42],
        ]);
        assert_eq!(0x004E_FE50u32 + 38 + 5 + rel2, R596_4EFE50_CALLEE);

        let mut frees = Vec::new();
        let obj = R596_4EFE50_LIVE_FCE_OBJ;
        let nested = R596_4EFE50_LIVE_FCE_FIELD4;
        let ret = r596_4efe50_destroy(obj, |va| if va == obj + 4 { nested } else { 0 }, &mut |p| {
            frees.push(p)
        });
        assert_eq!(ret, 1);
        assert_eq!(frees, vec![nested, obj]);
        assert_ne!(nested, 0);
        assert_eq!(R596_4EFE50_LIVE_RENDER_PTR_7CBAD0, obj);
        assert_eq!(R596_4EFE50_LIVE_RENDER_FLAG_7CBACC, 1);
        assert_eq!(R596_4EFE50_LIVE_FCE_COUNTS, [0x446, 0x332]);
        assert_eq!(R596_4EFE50_FCE_MAGIC, 0x0010_1014);
        assert_eq!(R596_4EFE50_BLOCK_TAG, 0x424D);

        // NULL input: returns 0 and never calls the deallocator.
        let mut none = Vec::new();
        assert_eq!(r596_4efe50_destroy(0, |_| 1, &mut |p| none.push(p)), 0);
        assert!(none.is_empty());

        // Object with empty nested field: only the object itself is freed.
        let mut only_self = Vec::new();
        assert_eq!(
            r596_4efe50_destroy(0x1234, |_| 0, &mut |p| only_self.push(p)),
            1
        );
        assert_eq!(only_self, vec![0x1234]);
    }

    #[test]
    fn r596_54c0b0_dump_bigf_name_and_index_lookup() {
        // Header: BIGF (big endian), 28 entries, 5_072_124 bytes.
        let mut bytes = [0u8; 16];
        for (i, w) in R596_54C0B0_ARCHIVE_HEADER.iter().enumerate() {
            bytes[i * 4..i * 4 + 4].copy_from_slice(&w.to_le_bytes());
        }
        assert_eq!(&bytes[0..4], b"BIGF");
        assert_eq!(
            u32::from_be_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]),
            R596_54C0B0_ARCHIVE_SIZE
        );
        assert_eq!(
            u32::from_be_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]),
            R596_54C0B0_ARCHIVE_COUNT
        );
        assert_eq!(
            u32::from_be_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]),
            532
        );
        assert_eq!(
            u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
            0x4647_4942
        );
        assert_eq!(R596_54C0B0_BIGF_MAGIC, 0x4249_4746);
        assert_eq!(R596_54C0B0_ENTRIES_8D24BF8.len(), 28);
        assert_eq!(R596_54C0B0_ENTRIES_8D24BF8[0].name, "carp.txt");
        assert_eq!(R596_54C0B0_ENTRIES_8D24BF8[0].offset, 532);

        // Name lookup is case-insensitive and returns the 6th entry.
        let hit = r596_54c0b0_lookup(&R596_54C0B0_ENTRIES_8D24BF8, Some("car2.fce"), 0).unwrap();
        assert_eq!(hit, (5, 326_332, 306_456));
        assert_eq!(R596_54C0B0_ENTRIES_8D24BF8[hit.0].name_va, 0x08D2_4C68);
        assert_eq!(
            r596_54c0b0_lookup(&R596_54C0B0_ENTRIES_8D24BF8, Some("CAR2.FCE"), 0),
            Some(hit)
        );
        // a2 == NULL: a4-th entry.
        assert_eq!(
            r596_54c0b0_lookup(&R596_54C0B0_ENTRIES_8D24BF8, None, 4),
            Some((4, 19_876, 306_456))
        );
        assert_eq!(
            r596_54c0b0_lookup(&R596_54C0B0_ENTRIES_8D24BF8, None, 0),
            Some((0, 532, 4834))
        );
        assert_eq!(
            r596_54c0b0_lookup(&R596_54C0B0_ENTRIES_8D24BF8, Some("no-such-file"), 0),
            None
        );
        assert_eq!(
            r596_54c0b0_lookup(&R596_54C0B0_ENTRIES_8D24BF8, None, 28),
            None
        );
        // The second archive has different entry values for the same name.
        assert_eq!(R596_54C0B0_8D7DBB8_CAR2, (19_872, 289_812));
        assert_eq!(R596_54C0B0_8D7DBB8_COUNT, 27);
    }

    #[test]
    fn r596_551970_dump_wind_surface_plan_and_layout() {
        // Format code table.
        assert_eq!(r596_56ad10_format_code(1), 121);
        assert_eq!(r596_56ad10_format_code(4), 122);
        assert_eq!(r596_56ad10_format_code(8), 123);
        assert_eq!(r596_56ad10_format_code(15), 126);
        assert_eq!(r596_56ad10_format_code(16), 120);
        assert_eq!(r596_56ad10_format_code(24), 127);
        assert_eq!(r596_56ad10_format_code(32), 125);
        assert_eq!(r596_56ad10_format_code(7), 0);

        // Caller 0x4A2478: eax=640, edx=480, ecx=ebx=16, plus wrapper flag 1.
        assert_eq!(R596_551970_CALLSITE_4A2478, [640, 480, 16, 16]);
        assert_eq!(R596_551970_FLAG_VALUE, 1);
        assert_eq!(R596_551970_DEFAULT_FORMAT_VALUE, 16);

        let plan = r596_5517b0_plan(640, 480, 16, 16).unwrap();
        assert_eq!(plan.effective_format, 16);
        assert_eq!(plan.bpp, 16);
        assert_eq!(plan.format_code, 120);
        assert_eq!(plan.pitch, 1280);
        assert_eq!(plan, r596_5517b0_plan(640, 480, 0, 16).unwrap());

        // WIND records @0x5C44A8 / 0x5C44E0 in all five dumps.
        for (i, w) in R596_551970_WIND_SURFACES.iter().enumerate() {
            assert_eq!(w.format_tag, R596_551970_WIND_FLAG_BYTES[i]);
            assert_eq!(w.format_tag & 0xFF, plan.effective_format);
            assert_eq!((w.format_tag >> 8) & 0xFF, plan.format_code);
            assert_eq!(w.width, 640);
            assert_eq!(w.height, 480);
            assert_eq!(w.pitch, plan.pitch);
            assert_eq!(w.pitch, w.width * plan.bpp / 8);
            assert_ne!(w.memory_a, 0);
            assert_ne!(w.memory_b, 0);
        }
        assert_eq!(R596_551970_WIND_SURFACES[0].va, 0x005C_44A8);
        assert_eq!(R596_551970_WIND_SURFACES[1].va, 0x005C_44E0);
        assert_eq!(R596_551970_ARENA_GLOBAL_PAIRFINAL, 0x052E_00A0);

        // Format 15 -> 16 bpp, code 126; 24 -> code 127, pitch 1920.
        let p15 = r596_5517b0_plan(640, 480, 15, 16).unwrap();
        assert_eq!(
            (p15.effective_format, p15.bpp, p15.format_code, p15.pitch),
            (15, 16, 126, 1280)
        );
        let p24 = r596_5517b0_plan(640, 480, 24, 16).unwrap();
        assert_eq!((p24.bpp, p24.format_code, p24.pitch), (24, 127, 1920));
        // Bounds and unsupported formats.
        assert!(r596_5517b0_plan(0x4000, 0x2000, 16, 16).is_some());
        assert!(r596_5517b0_plan(0x4001, 480, 16, 16).is_none());
        assert!(r596_5517b0_plan(640, 0x2001, 16, 16).is_none());
        assert!(r596_5517b0_plan(-1, 480, 16, 16).is_none());
        assert!(r596_5517b0_plan(640, -1, 16, 16).is_none());
        assert!(r596_5517b0_plan(640, 480, 7, 16).is_none());
        // Default format 0 falls back to format 8 (bpp 8, code 123).
        let p8 = r596_5517b0_plan(8, 8, 0, 0).unwrap();
        assert_eq!(
            (p8.effective_format, p8.bpp, p8.format_code, p8.pitch),
            (8, 8, 123, 8)
        );
        // Huge dimensions must not overflow the pitch computation before rejection.
        assert!(r596_5517b0_plan(i32::MAX, 480, 16, 16).is_none());
    }

    #[test]
    fn r596_5572a0_dump_dispatch_register_mapping() {
        // 12 code bytes pin the offsets and the indirect call slot.
        assert_eq!(R596_5572A0_CODE.len(), 12);
        assert_eq!(R596_5572A0_CODE[3], 0x0C);
        assert_eq!(R596_5572A0_CODE[6], 0x10);
        assert_eq!(R596_5572A0_CODE[9], 0x40);
        assert_eq!(&R596_5572A0_CODE[7..11], &[0xFF, 0x51, 0x40, 0x59]);
        assert_eq!(R596_5572A0_CODE[0], 0x51); // push ecx = the saved a2
        assert_eq!(R596_5572A0_CODE[11], 0xC3);
        assert_eq!(R596_5572A0_OBJ_VTABLE_OFFSET, 0x0C);
        assert_eq!(R596_5572A0_OBJ_ARG_OFFSET, 0x10);
        assert_eq!(R596_5572A0_VTABLE_SLOT_OFFSET, 0x40);

        // No live instance captured: registration count and table are zero.
        assert_eq!(R596_5572A0_NET_REGISTRY_COUNT, 0);
        assert_eq!(R596_5572A0_NET_REGISTRY_TABLE_FIRST, [0, 0, 0, 0]);
        assert_eq!(R596_5572A0_NET_INIT_FLAG, 0);

        // Mock dispatch: ECX=[obj+0xC], EAX=[obj+0x10], stack arg = a2.
        let obj = R596VcallObject {
            vtable_ptr: 0x5000_1000,
            context_arg: 0x1234_5678,
        };
        let mut seen = None;
        let result = r596_5572a0_dispatch(
            obj,
            -7,
            |slot_va| {
                assert_eq!(slot_va, 0x5000_1040);
                0x0042_0000
            },
            &mut |target, call| {
                assert_eq!(target, 0x0042_0000);
                seen = Some(call);
                0x99
            },
        );
        assert_eq!(result, 0x99);
        assert_eq!(
            seen,
            Some(R596Vcall {
                ecx_this: 0x5000_1000,
                eax_arg: 0x1234_5678,
                stack_arg: -7
            })
        );
    }

    #[test]
    fn r596_4820e0_dump_text_buffer_return() {
        assert_eq!(R596_4820E0_CODE.len(), 10);
        assert_eq!(&R596_4820E0_CODE[0..3], &[0x55, 0x89, 0xE5]);
        assert_eq!(R596_4820E0_CODE[3], 0xB8);
        assert_eq!(r596_4820e0_returns_va(), 0x0072_6D18);
        assert_eq!(r596_4820e0_returns_va(), R596_4820E0_BUFFER_VA);
        assert_eq!(&R596_4820E0_CODE[8..10], &[0x5D, 0xC3]);
        // Empty buffer / zero length in all five dumps (and dialog/pause).
        assert_eq!(R596_4820E0_BUFFER_FIRST_64_ZERO, [0u8; 64]);
        assert_eq!(R596_4820E0_LEN_GLOBAL_VALUE, 0);
        assert_eq!(R596_4820E0_LEN_GLOBAL_VA, 0x0072_6D0C);
    }

    #[test]
    fn r596_4d2960_dump_panel_vertices_and_dispatch() {
        // Branch condition: 0x7CB0B8=0, 0x8287C0=8 -> bit0 clear -> custom path.
        assert_eq!(R596_4D2960_FLAG_B8_VALUE, 0);
        assert_eq!(R596_4D2960_MODE_8287C0_VALUE, 8);
        assert!(!r596_4d2960_uses_delegate(
            R596_4D2960_FLAG_B8_VALUE,
            R596_4D2960_MODE_8287C0_VALUE
        ));
        assert!(r596_4d2960_uses_delegate(1, 8));
        assert!(r596_4d2960_uses_delegate(0, 9));
        // Inset constants.
        assert_eq!(r596_f32(R596_4D2960_RAISED_7CB07C_BITS), 72.0);
        assert_eq!(r596_f32(R596_4D2960_INSET_7CB080_BITS), 27.0);
        assert_eq!(r596_f32(R596_4D2960_INSET_7CB084_BITS), 27.0);
        assert_eq!(R596_4D2960_SECOND_COLOR_7CB094, 0x10DC);

        let v = r596_4d2960_quads(
            R596_4D2960_DUMP_X0,
            R596_4D2960_DUMP_Y0,
            R596_4D2960_DUMP_W,
            R596_4D2960_DUMP_H,
            true,
            R596_4D2960_RAISED_7CB07C_BITS,
            R596_4D2960_INSET_7CB080_BITS,
            R596_4D2960_INSET_7CB084_BITS,
        );
        for i in 0..48 {
            assert_eq!(v[i][0].to_bits(), R596_4D2960_DUMP_XY_BITS[i][0], "x[{i}]");
            assert_eq!(v[i][1].to_bits(), R596_4D2960_DUMP_XY_BITS[i][1], "y[{i}]");
        }
        // Spot checks for the quad semantic: inner, top strip, corners, edges.
        assert_eq!(v[0], [0.0, 1571.0 + 72.0]);
        assert_eq!(v[3], [0.0, 1571.0 + 585.0 - 27.0]);
        assert_eq!(v[16], [0.0, 1571.0]);
        assert_eq!(v[21], [500.0, 1571.0]);
        assert_eq!(v[32], [27.0, 1571.0]);
        assert_eq!(v[47], [473.0, 2129.0]);

        // raised=false uses 27 instead of 72 for v10.
        let flat = r596_4d2960_quads(
            0.0,
            0.0,
            100.0,
            100.0,
            false,
            R596_4D2960_RAISED_7CB07C_BITS,
            R596_4D2960_INSET_7CB080_BITS,
            R596_4D2960_INSET_7CB084_BITS,
        );
        assert_eq!(flat[0], [0.0, 27.0]);
        assert_eq!(flat[2], [100.0, 73.0]);
        // Only the first four vertex colors belong to this function's writes.
        assert_eq!(R596_4D2960_DUMP_FILL_COLOR, 0x5F10_063F);
        assert_ne!(
            R596_4D2960_DUMP_STALE_COLOR_4_15,
            R596_4D2960_DUMP_FILL_COLOR
        );
        assert_eq!(R596_4D2960_DUMP_STALE_COLOR_4_15, 0xFF10_0020);
        assert_eq!(R596_4D2960_DUMP_STALE_COLOR_16_47, 0xFFFF_FFFF);
    }

    #[test]
    fn r596_5277d0_dump_emitter_gate_and_live_pool() {
        // Tick 559: half=279; 279 % 14 = 13 -> blink false; 279 % 7 = 6 -> no emit.
        assert_eq!(R596_5277D0_TICK, 559);
        assert_eq!(R596_5277D0_V9, 6);
        let g = r596_5277d0_gate(R596_5277D0_TICK, R596_5277D0_V9, R596_5277D0_MODE);
        assert!(!g.emit);
        assert!(!g.blink);
        assert_eq!(279 % 14, 13);
        assert_eq!(279 % 7, 6);
        // Next qualifying half-tick: 560 -> 280; blink true, emit true.
        let g560 = r596_5277d0_gate(560, 6, 0);
        assert_eq!(
            g560,
            R596SpawnGate {
                emit: true,
                blink: true
            }
        );
        // 546 -> half 273: emit true, blink false.
        let g546 = r596_5277d0_gate(546, 6, 0);
        assert_eq!(
            g546,
            R596SpawnGate {
                emit: true,
                blink: false
            }
        );
        // mode 2 always blocks; mode 1 blocks when blink is true.
        assert!(!r596_5277d0_gate(560, 6, 2).emit);
        assert!(!r596_5277d0_gate(560, 6, 1).emit);
        assert!(r596_5277d0_gate(546, 6, 1).emit);

        // Config bits were read from 0x005C303C.
        assert_eq!(R596_5277D0_CONFIG.lifetime_08, 96);
        assert_eq!(R596_5277D0_CONFIG.f60.to_bits(), 0x3F7A_E148);
        assert_eq!(R596_5277D0_CONFIG.f52.to_bits(), 0x3CA3_D70A);
        assert_eq!(R596_5277D0_CONFIG.f72.to_bits(), 0x4080_0000);
        assert_eq!(R596_5277D0_CONFIG.color_80, 0x7FFF_FFFF);

        // Live pool: 14 slots, same config pointer, same [1]/[2], alternating blink.
        assert_eq!(R596_5277D0_LIVE_SLOTS.len(), R596_5277D0_LIVE_COUNT);
        let mut lives: Vec<u32> = R596_5277D0_LIVE_SLOTS.iter().map(|s| s.lifetime).collect();
        lives.sort_unstable();
        assert_eq!(
            lives,
            vec![0, 6, 13, 20, 27, 34, 41, 48, 55, 62, 69, 76, 83, 90]
        );
        for (i, s) in R596_5277D0_LIVE_SLOTS.iter().enumerate() {
            assert_eq!(s.blink_121 as u32, if i % 2 == 0 { 1 } else { 0 });
            assert_eq!(s.f44_bits, 0x4080_0000);
            let f36 = r596_f32(s.f36_bits);
            let f40 = r596_f32(s.f40_bits);
            let f44 = r596_f32(s.f44_bits);
            let age = (96.0 - (s.lifetime as f32 + 1.0)) / 96.0;
            let calc = f44 * age + f40;
            assert!((f36 - calc).abs() < 1e-4, "slot {i}: {f36} vs {calc}");
            let angle = r596_f32(s.f48_bits) * r596_f32(R596_5277D0_TWO_PI_BITS);
            assert!((r596_f32(s.f56_bits) - angle.cos()).abs() < 2e-5);
            assert!((r596_f32(s.f60_bits) - angle.sin()).abs() < 2e-5);
        }
        assert_eq!(R596_5277D0_LIFETIME, 96);
        assert_eq!(R596_5277D0_INV_LIFETIME_BITS, 0x3C2A_AAAB);
        assert_eq!(
            f32::from_bits(R596_5277D0_INV_LIFETIME_BITS),
            (1.0f64 / 96.0) as f32
        );

        // Spawn at tick 560 with the dump config; rng constant 0.5.
        let mut rng = || 0.5f32;
        let p = r596_5277d0_spawn(
            &R596_5277D0_CONFIG,
            [0x431F_958E, 0x41FE_CBB2, 0xC282_D56E],
            1.0,
            [0.0, 1.0, 0.0],
            [0.0; 3],
            [0.0; 3],
            560,
            0,
            &mut rng,
        )
        .unwrap();
        assert_eq!(p.dwords[0], 96);
        assert_eq!(p.dwords[1], 96);
        assert_eq!(p.dwords[2], 0x3C2A_AAAB);
        assert_eq!(p.dwords[3..6], [0x431F_958E, 0x41FE_CBB2, 0xC282_D56E]);
        assert_eq!(p.dwords[9], r596_bits(0.5 + 0.5 * (0.5 * 0.5)));
        assert_eq!(p.dwords[11], 4.0f32.to_bits());
        assert_eq!(p.dwords[13], 0x3CA3_D70A);
        assert_eq!(p.dwords[16], 0.5f32.to_bits());
        assert_eq!(p.dwords[17..20], [0, 0, 0]);
        assert_eq!(p.dwords[20], 0x7FFF_FFFF);
        assert_eq!(p.dwords[30], 0x0000_0100); // byte120=0, byte121=1
        assert_eq!(p.dwords[31], 0x005C_303C);
        assert_eq!(R596_5277D0_TICK, 559);
        // Same input at the captured tick 559 emits nothing.
        let mut rng2 = || 0.5f32;
        assert!(r596_5277d0_spawn(
            &R596_5277D0_CONFIG,
            [0; 3],
            1.0,
            [0.0; 3],
            [0.0; 3],
            [0.0; 3],
            559,
            0,
            &mut rng2
        )
        .is_none());
    }

    #[test]
    fn r596_413a80_dump_zero_speech_bank_and_selector() {
        // Dump state: enabled but bank pointer NULL and all per-car lookups 0.
        assert_eq!(R596_413A80_ENABLED_VALUE, 1);
        assert_eq!(R596_413A80_BANK_PTR_VALUE, 0);
        assert_eq!(R596_413A80_CAR_TABLE_FIRST_9, [0; 9]);
        assert_eq!(R596_413A80_BANK_LOOKUP_FIRST, 0);
        let handle = r596_413a80_handle(&R596_413A80_CAR_TABLE_FIRST_9, &[0], 0).unwrap();
        assert_eq!(handle, 0);
        assert!(handle >= 0);
        let mut read = |addr: u32| {
            if addr < R596_413A80_LOWEST_MAPPED_VA {
                None
            } else {
                Some(1)
            }
        };
        assert_eq!(
            r596_413a80_first_step(
                handle,
                R596_413A80_ENABLED_VALUE,
                R596_413A80_BANK_PTR_VALUE,
                0,
                &mut read
            ),
            R596SpeechFirstStep::UnmappedRead { addr: 0 }
        );
        // Jump table observed at 0x413A5C.
        assert_eq!(
            R596_413A80_JUMP_TABLE,
            [0x413BA7, 0x413BD8, 0x413C0C, 0x413C40, 0x413C71, 0x413CA5, 0x413CD6, 0x413D04]
        );

        // Synthetic table state to exercise the selection switch itself.
        let mut t9c = vec![0u32; 72];
        let mut ta4 = vec![0u32; 72];
        let mut tac = vec![0u32; 72];
        let mut tb4 = vec![0u32; 72];
        let a5 = 3usize;
        t9c[9 * a5] = 111;
        ta4[9 * a5] = 222;
        tac[9 * a5] = 333;
        tb4[9 * a5] = 444;
        let base = 5000 + 42; // rand 42 % count 100
        assert_eq!(
            r596_413a80_variant(0, 0, 0, 3, 42, 5000, 100, &t9c, &ta4, &tac, &tb4),
            R596SpeechRequest {
                id: 5042,
                priority: 115,
                volume: 64,
                pan: 0xC000,
                kind: 5
            }
        );
        assert_eq!(
            r596_413a80_variant(0, 0, 98, 3, 42, 5000, 100, &t9c, &ta4, &tac, &tb4),
            R596SpeechRequest {
                id: 111,
                priority: 115,
                volume: 64,
                pan: 0xC000,
                kind: 5
            }
        );
        assert_eq!(
            r596_413a80_variant(2, 0, 0, 3, 42, 5000, 100, &t9c, &ta4, &tac, &tb4),
            R596SpeechRequest {
                id: 5042,
                priority: 127,
                volume: 64,
                pan: 0,
                kind: 6
            }
        );
        let expected_vol = [64, 64, 64, 80, 80, 80, 64, 64];
        let expected_off = [0, 32, 16, 0, 32, 16, 0, 16];
        for phase in 0..8u32 {
            let r = r596_413a80_variant(1, phase, 0, 3, 42, 5000, 100, &t9c, &ta4, &tac, &tb4);
            assert_eq!(r.id, base + expected_off[phase as usize], "phase {phase}");
            assert_eq!(r.volume, expected_vol[phase as usize]);
            assert_eq!((r.priority, r.pan, r.kind), (127, 0x3FFF, 5));
            let s = r596_413a80_variant(1, phase, 98, 3, 42, 5000, 100, &t9c, &ta4, &tac, &tb4);
            let special_id = match phase {
                0 | 3 | 6 => 222,
                1 | 4 => 444,
                _ => 333,
            };
            assert_eq!(s.id, special_id, "special phase {phase}");
            assert_eq!(s.volume, expected_vol[phase as usize]);
        }
    }

    #[test]
    fn r646_413a80_dump_code_oracle_request_fields_and_unsigned_mod() {
        let a5 = 3usize;
        let mut t9c = vec![0u32; 72];
        let mut ta4 = vec![0u32; 72];
        let mut tac = vec![0u32; 72];
        let mut tb4 = vec![0u32; 72];
        t9c[9 * a5] = 111;
        ta4[9 * a5] = 222;
        tac[9 * a5] = 333;
        tb4[9 * a5] = 444;

        let chk = |m: R596SpeechRequest, o: &[i32; 7], tag: &str| {
            assert_eq!(m.id, o[0], "{tag} id");
            assert_eq!(m.priority, o[1], "{tag} priority");
            assert_eq!(m.volume as i32, o[2], "{tag} volume");
            assert_eq!(m.pan as i32, o[3], "{tag} pan");
            assert_eq!(o[4], R646_413A80_ORACLE_HANDLE, "{tag} handle");
            assert_eq!(o[5] as u32, R646_413A80_ORACLE_A1, "{tag} a1");
            assert_eq!(m.kind, o[6], "{tag} kind");
        };

        chk(
            r596_413a80_variant(0, 0, 0, 3, 42, 5000, 100, &t9c, &ta4, &tac, &tb4),
            &R646_413A80_ORACLE_REQ_HEAD[0],
            "a2=0 base",
        );
        chk(
            r596_413a80_variant(0, 0, 98, 3, 42, 5000, 98, &t9c, &ta4, &tac, &tb4),
            &R646_413A80_ORACLE_REQ_HEAD[1],
            "a2=0 special",
        );
        chk(
            r596_413a80_variant(2, 0, 0, 3, 42, 5000, 100, &t9c, &ta4, &tac, &tb4),
            &R646_413A80_ORACLE_REQ_HEAD[2],
            "a2=2 base",
        );

        for phase in 0..8u32 {
            let p = phase as usize;
            let r = r596_413a80_variant(1, phase, 0, 3, 42, 5000, 100, &t9c, &ta4, &tac, &tb4);
            assert_eq!(
                r.id, R646_413A80_ORACLE_PHASE_IDS_BASE[p],
                "phase {phase} id"
            );
            assert_eq!(
                r.volume, R646_413A80_ORACLE_PHASE_VOLUME[p],
                "phase {phase} vol"
            );
            assert_eq!((r.priority, r.pan, r.kind), (127, 0x3FFF, 5));

            let s = r596_413a80_variant(1, phase, 98, 3, 42, 5000, 98, &t9c, &ta4, &tac, &tb4);
            assert_eq!(
                s.id, R646_413A80_ORACLE_PHASE_IDS_SPECIAL[p],
                "special phase {phase} id"
            );
            assert_eq!(
                s.volume, R646_413A80_ORACLE_PHASE_VOLUME[p],
                "special phase {phase} vol"
            );
        }

        // The 0x413ae8 `div ebx` is unsigned: keep the high-bit rand probes.
        for &(rand, id) in R646_413A80_ORACLE_UNSIGNED_MOD.iter() {
            let r = r596_413a80_variant(0, 0, 0, 3, rand, 5000, 100, &t9c, &ta4, &tac, &tb4);
            assert_eq!(r.id, id, "unsigned mod rand {rand:#x}");
        }

        assert_eq!(
            r596_413a80_first_step(R646_413A80_ORACLE_DISABLED_RET, 0, 0, 2, &mut |_| panic!(
                "disabled path must not read the bank"
            )),
            R596SpeechFirstStep::Return(R646_413A80_ORACLE_DISABLED_RET)
        );
        assert_eq!(
            r596_413a80_first_step(
                R646_413A80_ORACLE_ENTRY_MINUS_ONE_RET,
                1,
                0x1003_1010,
                2,
                &mut |addr| {
                    assert_eq!(addr, 0x1003_1010 + 16);
                    Some(-1)
                }
            ),
            R596SpeechFirstStep::Return(R646_413A80_ORACLE_ENTRY_MINUS_ONE_RET)
        );
        assert_eq!(R646_413A80_ORACLE_NEG_HANDLE, -5);
        assert_eq!(R646_413A80_ORACLE_LOG_STACK[0], R596_413A80_ERROR_STRING_VA);
        assert_eq!(R646_413A80_ORACLE_LOG_STACK_FALLBACK[2], 0x0059_1D23);
    }
}
