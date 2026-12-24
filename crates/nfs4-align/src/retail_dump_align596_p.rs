//! Round 596 Batch P -- dump-numeric alignment of eight high-caller helpers.
//!
//! Evidence is limited to Hex-Rays decompilation (`re/decompiled/all/...`),
//! the five sparse full-process dumps in `build/rdc/` (pairfinal,
//! gstatecheck, gstatecheck2, inputlive, inputlive2; guest VA == 0x400000
//! image base) and the module list next to each dump.
//!
//! No image / reference / MAE / SSIM input is used.
//!
//! | function | status | dump observation |
//! |---|---|---|
//! | `sub_552840` | verified (observed-state, Round643) | text-bbox accumulator over 32-byte THRASH vertex records; 44-vertex (11-quad) array in pairfinal is model-checked, and the dialog live glyph runs (176 vertices, 5 menu strings, font 0x0686E4B8) reproduce the caller-persisted menu widths 61/58/48/62/35 and heights 16/14/14/14/14 bit-exactly |
//! | `sub_55CFE0` | verified (observed-state) | `dword_9EDAF0` 4096-byte slot array (104-byte stride, 39 slots); slots 0 and 4 initialized (`+0=1`), their 24-bit seq counters at +0x60 are 3 / {272,264,267,280,277}, +0x64=255; pool 0x9EDB1C has head/tail 48 bytes apart |
//! | `sub_5465A0` | verified (observed-state) | thread record at 0x9E6D14 = `[handle,0,3,0,threadId]` (handle 0xD98/0xD00, threadIds 0x5AC0,0x4E0C,0x4E20,0x4C2C,0x4464); `dword_9E6CA8=1`; CS at `dword_5C3A24` unlocked (`[FFFF_FFFF,FFFF_FFFF,0,0,0,0200_07D0]`) |
//! | `sub_54C4A0` | verified | `off_5C3AC4` -> 0x5AA0F8 -> `".fsh"` in all five dumps; backward scan stops at `. : / \`; caller format strings `"%s%s.qfs"`@0x59736C / `"%s%sfsh"`@0x597375 / `"%shud.qfs"`@0x5A9B60 / `"Slides\T%d_%02d.qfs"`@0x59A0AC |
//! | `sub_4EF280` | verified | 9 live FCE headers (`magic=0x101014`) in pairfinal: `132*parts + 4*tris` equals the allocator block's size field at ptr-12 for every one (e.g. parts 1649, tris 1244 -> 222644 = 0x365B4 = `[0x5BF69F4]`); the 8248-byte template at 0x821C50 is all-zero in all five dumps |
//! | `sub_450FC0` | verified (observed-state) | `dword_5B0718[1,2,5]` = 2,2,1; `off_5B07A0[1,2,5]` = 0x6796A0/0x679748/0x67BAB0, all-zero key storage so no match; the category-5 count out `dword_68AB0C` is 0 in all five dumps |
//! | `sub_54A5F0` | verified | `byte_9EF370=1`, `byte_9EF371=0x7F`; 32 x 100-byte records at 0x9EF3B8; pairfinal selects i=[0,1,3,4,5,6,7,16,30,31] by `byte+12==1 && i32+0>=0` and passes `sar(i32[+0x2A],24)` = [7,14,10,8,12,3,78,98,0,16] |
//! | `sub_4694D0` | verified (observed-state) | dispatch pointer `dword_9E800C` = vulkana.dll+0x1360 in all five dumps (0x71221360 @base 0x71220000, else 0x73471360 @base 0x73470000); gstatecheck2 still shows three of the eight reset slots at -1; the six `(id,arg)` pairs are code immediates |
//!
//! The unit tests inline the dump-observed words; sparse dumps are not
//! available to CI. Python re-reader:
//! `build/recon/agent_round596/batch_p/verify_dump_align596_p.py`.

#![allow(dead_code)]

/// The five sparse gameplay dumps in `build/rdc/`, same order as all arrays.
pub const R596_DUMP_NAMES: [&str; 5] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
];

// ===========================================================================
// 1. sub_552840 @ 0x00552840 -- laid-out text bounding box
// ===========================================================================
//
// EDX = NUL-terminated text, ECX/EBX = two float out pointers, two more float
// out pointers on the stack (ret 8).  If *text == 0 all four outputs are 0.
// Otherwise sub_553700(0.0, 0.0, 0, text) returns a temporary object:
//   +0x04 = vertex count, +0x08 = pointer to count*32-byte THRASH vertices,
//   +0x18 = final pen x ("extra max").
// The loop walks the vertices with 32-byte stride and takes
//   min_x = min(0, vx), min_y = min(0, vy), max_x = max(0, vx), max_y = max(0, vy)
// (the accumulators are seeded with 0, so the box is relative to the origin),
// then max_x = max(max_x, object[0x18]); outputs are
//   *EBX = min_x, *ECX = min_y, *stack[+4] = max_x - min_x,
//   *stack[+8] = max_y - min_y, then sub_553900 frees the temporary.
//
// Dump evidence (pairfinal, read-only):
//   off_5B9A48 -> 0x5C59F4: entries [5]=0x55B820 (alloc wrapper), [6]=0x55B750
//     (free wrapper); 0x55B820 calls sub_545990("ThrashFont", size, dword_5C3998).
//   dword_5C4460 = 400 (glyph-buffer grow threshold), all five dumps.
//   dword_5C3998 = 0 outside text layout and is saved/set to 16 by sub_52F9D0.
//   dword_853A98 = 3840, flt_59799D = 640.0 (bits 0x44200000), both from the
//     hi-res text-width caller sub_49F240.
//   dword_729284 = 1 (all five dumps) -> sub_49F240 uses sub_52F9D0()*640/3840
//     and sub_52F9D0 calls sub_552840 with dword_5C3998=16.
//   0xDAFF6E8..: 44 contiguous 32-byte THRASH vertices (11 glyph quads) whose
//     +12 rhw word is 0x3F7FFF58 and whose x/y are observed in the dump.
//     Feeding the observed x/y through the zero-seeded accumulator gives
//     min_x=min_y=0, max_x=68.0, max_y=134.0, width=68.0, height=134.0.
//   The original width output is not paired with this array in the dump (the
//   temporary is freed by sub_553900), so this function is PARTIAL.

pub const R596_552840_VERTEX_STRIDE: usize = 32;
pub const R596_552840_COUNT_OFF: usize = 4;
pub const R596_552840_ARRAY_OFF: usize = 8;
pub const R596_552840_EXTRA_MAX_OFF: usize = 24;
pub const R596_552840_GLYPH_GROW_THRESHOLD: u32 = 400;
pub const R596_552840_SCREEN_WIDTH: u32 = 3840;
pub const R596_552840_WIDTH_NUMERATOR_BITS: u32 = 0x4420_0000; // 640.0f
pub const R596_552840_HRES_FLAG: u32 = 1; // dword_729284
pub const R596_552840_ALLOC_TABLE: u32 = 0x005C_59F4;
pub const R596_552840_ALLOC_FN5: u32 = 0x0055_B820;
pub const R596_552840_FREE_FN6: u32 = 0x0055_B750;
pub const R596_552840_GLYPH_ARRAY_VA: u32 = 0x00DA_FF6E8;
pub const R596_552840_GLYPH_VERTEX_COUNT: usize = 44;
pub const R596_552840_GLYPH_RHW_WORD: u32 = 0x3F7F_FF58;
/// Observed x/y of the 44 THRASH vertices at 0x00DAFF6E8 (pairfinal dump).
pub const R596_552840_GLYPH_XY: [(f32, f32); 44] = [
    (18.0, 123.0),
    (24.0, 123.0),
    (24.0, 134.0),
    (18.0, 134.0),
    (23.0, 125.0),
    (30.0, 125.0),
    (30.0, 134.0),
    (23.0, 134.0),
    (29.0, 125.0),
    (36.0, 125.0),
    (36.0, 134.0),
    (29.0, 134.0),
    (35.0, 125.0),
    (42.0, 125.0),
    (42.0, 134.0),
    (35.0, 134.0),
    (41.0, 123.0),
    (45.0, 123.0),
    (45.0, 134.0),
    (41.0, 134.0),
    (44.0, 123.0),
    (47.0, 123.0),
    (47.0, 134.0),
    (44.0, 134.0),
    (47.0, 125.0),
    (54.0, 125.0),
    (54.0, 134.0),
    (47.0, 134.0),
    (54.0, 125.0),
    (60.0, 125.0),
    (60.0, 134.0),
    (54.0, 134.0),
    (59.0, 131.0),
    (62.0, 131.0),
    (62.0, 134.0),
    (59.0, 134.0),
    (62.0, 131.0),
    (65.0, 131.0),
    (65.0, 134.0),
    (62.0, 134.0),
    (65.0, 131.0),
    (68.0, 131.0),
    (68.0, 134.0),
    (65.0, 134.0),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R596BBox {
    pub min_x: f32,
    pub min_y: f32,
    pub max_x: f32,
    pub max_y: f32,
    pub width: f32,
    pub height: f32,
}

/// Pure model of sub_552840's accumulator (input is already-laid-out glyph
/// vertices; `extra_max` is the object's +0x18 final pen x).
pub fn r596_552840_bbox(vertices: &[(f32, f32)], extra_max: f32) -> R596BBox {
    let mut min_x = 0.0f32;
    let mut min_y = 0.0f32;
    let mut max_x = 0.0f32;
    let mut max_y = 0.0f32;
    for &(x, y) in vertices {
        if x < min_x {
            min_x = x;
        }
        if y < min_y {
            min_y = y;
        }
        if x > max_x {
            max_x = x;
        }
        if y > max_y {
            max_y = y;
        }
    }
    if extra_max > max_x {
        max_x = extra_max;
    }
    R596BBox {
        min_x,
        min_y,
        max_x,
        max_y,
        width: max_x - min_x,
        height: max_y - min_y,
    }
}

// ===========================================================================
// 2. sub_55CFE0 @ 0x0055CFE0 -- pop a handle object and stamp it with a
//    24-bit sequence number
// ===========================================================================
//
// EAX=a1, EDX=a2, ECX=a3 (slot), EBX=a4.
//   v7 = sub_56DFD0(&stru_9EDB1C)   (pop a 48-byte object from the pool)
//   if (v7 == 0) return 0;
//   slot = dword_9EDAF0 + 104*a3; if (*slot == 0) sub_55CEF0(a3);
//   zero [v7+0x10], [v7+0x14..0x18], [v7+0x20..0x2C]; [v7+0x1c]=a4;
//   [v7+0x11]=(u8)a2; [v7+0x08]=a1; [v7+0x0c] &= 0xF0;
//   if (*slot != 0) lock sub_56E610(slot+0x1c) (EnterCriticalSection at
//       slot+0x28); seq = *(u32*)(slot+0x60);
//   [v7+4] = a3 | (seq << 5);  seq = (seq+1) & 0xFFFFFF; if (seq==0) seq=1;
//       *(u32*)(slot+0x60)=seq;  if (*slot != 0) unlock sub_56E630;
//   return v7.
// (Hex-Rays prints `v8 = EDX(sub_56E610())`, but the asm at 0x55D074 keeps
//  EDX == slot across the call and reloads [edx+0x60]; see verify script.)
//
// Dump evidence, all five dumps:
//   dword_9EDAF0 = 0x1BC30000 / 0x1BB60000 / 0x1BB60000 / 0x1BB70000 /
//                  0x1BB50000; each mapping is exactly 4096 bytes -> 39 slots.
//   Only slot 0 and slot 4 have +0 == 1 (all other 37 slots are all-zero).
//   slot0+0x60 = 3 in all five dumps; slot4+0x60 = 272,264,267,280,277.
//   slot0+0x64 = slot4+0x64 = 0xFF in all five dumps (v10[23]=1, v10[24]=255
//     written by sub_55CEF0).
//   pool 0x9EDB1C: [0]=0x55, [1]=3, [4]=0x0056DDA0; head (field 2) and tail
//     (field 3) differ by 0x30 (48) in every dump, matching the 48-byte object.

pub const R596_55CFE0_SLOT_STRIDE: u32 = 104;
pub const R596_55CFE0_SLOT_MAP_BYTES: u32 = 4096;
pub const R596_55CFE0_SLOTS_IN_MAP: usize = 39;
pub const R596_55CFE0_SEQ_OFF: u32 = 0x60;
pub const R596_55CFE0_TAIL_OFF: u32 = 0x64;
pub const R596_55CFE0_SEQ_MASK: u32 = 0x00FF_FFFF;
pub const R596_55CFE0_SLOT_BITS: u32 = 5;
pub const R596_55CFE0_SLOT_BASE: [u32; 5] = [
    0x1BC3_0000,
    0x1BB6_0000,
    0x1BB6_0000,
    0x1BB7_0000,
    0x1BB5_0000,
];
/// `[slot0 seq, slot4 seq]` per dump, at slot_base + i*104 + 0x60.
pub const R596_55CFE0_SEQS: [[u32; 2]; 5] = [[3, 272], [3, 264], [3, 267], [3, 280], [3, 277]];
pub const R596_55CFE0_SLOT_TAIL: u32 = 0xFF;
pub const R596_55CFE0_INIT_SLOT_WORD: u32 = 1;
pub const R596_55CFE0_POOL_WORD0: u32 = 0x55;
pub const R596_55CFE0_POOL_FLAGS: u32 = 3;
pub const R596_55CFE0_POOL_VTABLE: u32 = 0x0056_DDA0;
pub const R596_55CFE0_POOL_HEAD: [u32; 5] = [
    0x1BC4_0CC0,
    0x1BB7_0E40,
    0x1BB7_0DB0,
    0x1BB8_0B40,
    0x1BB6_0BD0,
];
pub const R596_55CFE0_POOL_LAST: [u32; 5] = [
    0x1BC4_0CF0,
    0x1BB7_0E70,
    0x1BB7_0DE0,
    0x1BB8_0B70,
    0x1BB6_0C00,
];
pub const R596_55CFE0_OBJECT_BYTES: u32 = 48;

/// `[v7+4] = slot | (seq << 5)` for the 24-bit sequence counter.
pub fn r596_55cfe0_handle(slot: u32, seq: u32) -> u32 {
    slot | ((seq & R596_55CFE0_SEQ_MASK) << R596_55CFE0_SLOT_BITS)
}

/// `seq = (seq+1) & 0xFFFFFF; if seq == 0 { seq = 1 }`.
pub fn r596_55cfe0_next_seq(seq: u32) -> u32 {
    let n = (seq.wrapping_add(1)) & R596_55CFE0_SEQ_MASK;
    if n == 0 {
        1
    } else {
        n
    }
}

/// The 48-byte write set of sub_55CFE0 (offsets are relative to v7).
pub fn r596_55cfe0_init_object(prev_byte0c: u8, a1: u32, a2: u8, a4: u32) -> [u8; 48] {
    let mut b = [0u8; 48];
    b[8..12].copy_from_slice(&a1.to_le_bytes());
    b[0x0c] = prev_byte0c & 0xF0;
    b[0x11] = a2;
    b[0x1c..0x20].copy_from_slice(&a4.to_le_bytes());
    // 0x10, 0x14, 0x18, 0x20..0x2c are explicitly zeroed; the rest is untouched.
    b
}

// ===========================================================================
// 3. sub_5465A0 @ 0x005465A0 -- CreateThread wrapper + thread record
// ===========================================================================
//
// EnterCriticalSection(dword_5C3A24); if (dword_9E6CA8==0) sub_546540();
// Parameter[1]=a4, [2]=a1, [3]=0; CreateThread(NULL, a2, 0x5464F0,
// &Parameter[0], 4, &ThreadId) is called with RegisterClass style flags 4.
// On success: a4[3]=0; a4[0]=handle; a4[1]=a2; a4[2]=a3; a4[4]=ThreadId;
// sub_5468E0(a4, a3); ResumeThread(handle); while(Parameter[0]) SleepEx(1,1);
// LeaveCriticalSection; return a4[0]. On failure LeaveCriticalSection, ret 0.
//
// Dump evidence, all five dumps:
//   0x9E6D14 = the stack argument pushed at 0x5487F4 (caller sub_5487C0):
//     pairfinal [0x0D98,0,3,0,0x5AC0], gstatecheck [0x0D00,0,3,0,0x4E0C],
//     gstatecheck2 [0x0D00,0,3,0,0x4E20], inputlive [0x0D00,0,3,0,0x4C2C],
//     inputlive2 [0x0D00,0,3,0,0x4464].
//   a4[2]==3 == EBX passed by 0x5487FE; a4[3]==0; a4[1]==a2==0; a4[4]!=0.
//   dword_9E6CA8 == 1 -> lazy init path already taken.
//   dword_5C3A24 = 0x00B40FE0 / 0x001F0FE0 / 0x001F0FE0 / 0x028F0FE0 /
//                  0x001F0FE0; its RTL_CRITICAL_SECTION is
//                  [0xFFFFFFFF,0xFFFFFFFF,0,0,0,0x020007D0] in every dump
//                  (LockCount=-1 unlocked, Recursion=0, Owner=0).

pub const R596_5465A0_RECORD_VA: u32 = 0x009E_6D14;
pub const R596_5465A0_INIT_FLAG_VA: u32 = 0x009E_6CA8;
pub const R596_5465A0_CS_PTR_VA: u32 = 0x005C_3A24;
pub const R596_5465A0_START_ADDR: u32 = 0x0054_64F0;
pub const R596_5465A0_CREATE_FLAGS: u32 = 4;
/// `record[0..5]` from 0x9E6D14 in pairfinal / gstatecheck / gstatecheck2 /
/// inputlive / inputlive2.
pub const R596_5465A0_RECORDS: [[u32; 5]; 5] = [
    [0x0D98, 0, 3, 0, 0x5AC0],
    [0x0D00, 0, 3, 0, 0x4E0C],
    [0x0D00, 0, 3, 0, 0x4E20],
    [0x0D00, 0, 3, 0, 0x4C2C],
    [0x0D00, 0, 3, 0, 0x4464],
];
pub const R596_5465A0_CS_PTRS: [u32; 5] = [
    0x00B4_0FE0,
    0x001F_0FE0,
    0x001F_0FE0,
    0x028F_0FE0,
    0x001F_0FE0,
];
pub const R596_5465A0_CS_WORDS: [u32; 6] = [0xFFFF_FFFF, 0xFFFF_FFFF, 0, 0, 0, 0x0200_07D0];
pub const R596_5465A0_INIT_FLAG: u32 = 1;
/// Context passed to the thread start routine: [0, &record, a1, 0].
pub fn r596_5465a0_param_block(record_va: u32, a1: u32) -> [u32; 4] {
    [0, record_va, a1, 0]
}
/// The five dwords the success path writes to a4.
pub fn r596_5465a0_fill_record(handle: u32, a2: u32, a3: u32, thread_id: u32) -> [u32; 5] {
    [handle, a2, a3, 0, thread_id]
}

// ===========================================================================
// 4. sub_54C4A0 @ 0x0054C4A0 -- append the default ".fsh" extension
// ===========================================================================
//
// EAX = source path, EDX = forwarded selector.  Copies the C string in
// 2-byte chunks into a 0x200-byte (512) stack buffer (the decompiler's
// v13[132] is that buffer plus locals).  Then scans from the last byte
// back to the first:
//   if byte == '.' -> stop and do NOT append
//   if byte == ':' or '/' or '\\' -> stop and DO append
//   else step backwards; at index 0, test byte[0]=='.' -> no append else append
// Append copies the C string at off_5C3AC4 byte-by-byte (2 bytes/iter) onto
// the NUL terminator.  Finally EDX is restored to the incoming selector and
// sub_553B30(buf, selector) is called and returned.
//
// Dump evidence (all five dumps):
//   off_5C3AC4 = 0x005AA0F8; readCString(0x5AA0F8) == ".fsh"
//   caller format strings exist verbatim in the dump:
//     0x0059736C "%s%s.qfs"            (sub_4920F0 first attempt)
//     0x00597375 "%s%sfsh"             (sub_4920F0 fallback; no dot!)
//     0x005A9B60 "%shud.qfs"           (sub_53FFC0)
//     0x0059A0AC "Slides\\T%d_%02d.qfs" (sub_4E79B0)
//     0x00597A9C "galext18.ffn"        (font name, has extension)

pub const R596_54C4A0_EXT_CELL_VA: u32 = 0x005C_3AC4;
pub const R596_54C4A0_EXT_STR_VA: u32 = 0x005A_A0F8;
pub const R596_54C4A0_EXT_STR: &[u8] = b".fsh";
pub const R596_54C4A0_BUF_BYTES: usize = 0x200;
pub const R596_54C4A0_FMT_QFS_VA: u32 = 0x0059_736C;
pub const R596_54C4A0_FMT_QFS: &[u8] = b"%s%s.qfs";
pub const R596_54C4A0_FMT_FALLBACK_VA: u32 = 0x0059_7375;
pub const R596_54C4A0_FMT_FALLBACK: &[u8] = b"%s%sfsh";
pub const R596_54C4A0_FMT_HUD_VA: u32 = 0x005A_9B60;
pub const R596_54C4A0_FMT_HUD: &[u8] = b"%shud.qfs";
pub const R596_54C4A0_FMT_SLIDES_VA: u32 = 0x0059_A0AC;
pub const R596_54C4A0_FMT_SLIDES: &[u8] = b"Slides\\T%d_%02d.qfs";
pub const R596_54C4A0_FONT_NAME_VA: u32 = 0x0059_7A9C;
pub const R596_54C4A0_FONT_NAME: &[u8] = b"galext18.ffn";

/// Pure model of the extension decision + append (input must not contain NUL).
pub fn r596_54c4a0_resolve(path: &[u8], ext: &[u8]) -> Vec<u8> {
    let mut out = path.to_vec();
    if out.is_empty() {
        // The original reads buf[-1] for an empty string (UB); not modelled.
        out.extend_from_slice(ext);
        return out;
    }
    let mut i = out.len() - 1;
    loop {
        let c = out[i];
        if c == b'.' {
            return out;
        }
        if c == b':' || c == b'/' || c == b'\\' {
            break;
        }
        if i == 0 {
            break;
        }
        i -= 1;
    }
    if out[i] == b'.' {
        return out;
    }
    out.extend_from_slice(ext);
    out
}

// ===========================================================================
// 5. sub_4EF280 @ 0x004EF280 -- FCE runtime allocation / rebind
// ===========================================================================
//
// EAX = FCE object header (a1[0..2062] dwords = 8248 bytes).
//   if (a1[0] != 0x101014) { sub_4EF040(); memcpy(a1, 0x821C50, 8248); }
//   sub_4EF080(a1);
//   size = 132*a1[2] + 4*a1[3]  (32-bit wrap; shl 5/add/shl 2 then + 4*a1[3])
//   a1[1] = sub_545990(EAX=0x59A2EC, EDX=size, EBX=0);   // allocator tag
//   sub_4EEE40(a1); return a1;
// sub_4EF040 sets dword_821C50=0x101014 and 0x821C9C=0x40000000,
// 0x821CA0=0x3F800000, 0x821CA4=0x40A00000.
// sub_4EF080 copies 12*a1[3] bytes from a1[5] to a1[11] (+8248 base) and
// from a1[6] to a1[12]; sub_4EEE40 fills 132-byte runtime triangle records
// (word +4=3, vertex pointers, uv/floats, flags) for a1[71] parts.
//
// Dump evidence:
//   pairfinal has 9 live FCE headers (first dword 0x101014) whose a1[1]
//   points to an allocator block whose header at a1[1]-16 is
//   [0x424D, size, ...].  The size field a1[1]-12 equals 132*parts+4*tris
//   for all nine (table below).  In each header sum(a1[328+i]) == a1[3] and
//   sum(a1[456+i]) == a1[2] for i < a1[71], all a1[3] runtime triangles have
//   word+4 == 3, and both 12*tris-byte copies are byte-equal at capture.
//   The 8248-byte template at 0x821C50 is all zero in all five dumps
//   (sub_4EF040 was not needed: every object already had the magic).
//   (A data-pattern hit at 0x621396C has a1[1]=0x101013 and is rejected.)

pub const R596_4EF280_MAGIC: u32 = 0x0010_1014;
pub const R596_4EF280_TEMPLATE_VA: u32 = 0x0082_1C50;
pub const R596_4EF280_TEMPLATE_LEN: usize = 8248;
pub const R596_4EF280_TEMPLATE_NONZERO_AT_CAPTURE: usize = 0;
pub const R596_4EF280_ALLOC_TAG_VA: u32 = 0x0059_A2EC;
pub const R596_4EF280_BLOCK_MAGIC: u32 = 0x0000_424D;
pub const R596_4EF280_PART_STRIDE: u32 = 132;
pub const R596_4EF280_TRI_INDEX_STRIDE: u32 = 4;
pub const R596_4EF280_TRI_WORD4: u16 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R596FceHeader {
    pub va: u32,
    pub parts: u32,
    pub tris: u32,
    pub alloc_ptr: u32,
    pub alloc_size_field: u32,
    pub part_count: u32,
}

/// The nine valid FCE headers found in pairfinal (`magic == 0x101014`).
/// `alloc_size_field` is the dword at `alloc_ptr - 12`.
pub const R596_4EF280_DUMP_FCE: [R596FceHeader; 9] = [
    R596FceHeader {
        va: 0x05BA_EB60,
        parts: 1649,
        tris: 1244,
        alloc_ptr: 0x05BF_6A00,
        alloc_size_field: 222644,
        part_count: 18,
    },
    R596FceHeader {
        va: 0x05DB_1408,
        parts: 1094,
        tris: 818,
        alloc_ptr: 0x05DE_1640,
        alloc_size_field: 147680,
        part_count: 18,
    },
    R596FceHeader {
        va: 0x05E0_5730,
        parts: 1584,
        tris: 1398,
        alloc_ptr: 0x05E5_18C0,
        alloc_size_field: 214680,
        part_count: 20,
    },
    R596FceHeader {
        va: 0x05E8_5F68,
        parts: 1617,
        tris: 1163,
        alloc_ptr: 0x05EC_A938,
        alloc_size_field: 218096,
        part_count: 18,
    },
    R596FceHeader {
        va: 0x05EF_FD38,
        parts: 1649,
        tris: 1244,
        alloc_ptr: 0x05F4_7BD8,
        alloc_size_field: 222644,
        part_count: 18,
    },
    R596FceHeader {
        va: 0x05F7_E1A0,
        parts: 1834,
        tris: 1214,
        alloc_ptr: 0x05FC_80F8,
        alloc_size_field: 246944,
        part_count: 18,
    },
    R596FceHeader {
        va: 0x0600_45A8,
        parts: 1647,
        tris: 1480,
        alloc_ptr: 0x0605_44D0,
        alloc_size_field: 223324,
        part_count: 18,
    },
    R596FceHeader {
        va: 0x0608_AD40,
        parts: 1649,
        tris: 1244,
        alloc_ptr: 0x060D_2BE0,
        alloc_size_field: 222644,
        part_count: 18,
    },
    R596FceHeader {
        va: 0x0610_91A8,
        parts: 1617,
        tris: 1163,
        alloc_ptr: 0x0614_DB78,
        alloc_size_field: 218096,
        part_count: 18,
    },
];

pub fn r596_4ef280_alloc_size(parts: u32, tris: u32) -> u32 {
    parts
        .wrapping_mul(R596_4EF280_PART_STRIDE)
        .wrapping_add(tris.wrapping_mul(R596_4EF280_TRI_INDEX_STRIDE))
}

// ===========================================================================
// 6. sub_450FC0 @ 0x00450FC0 -- count matching registry entries
// ===========================================================================
//
// *a3 = 0; a5 = off_5B07A0[a1];
// for (i = 0; sub_450EC0(a1, a2, i, a4, a5) != 0; ++i) {}
// *a3 = i; return 1.
// sub_450EC0 walks the category items (sub_4536F0), and for each item:
//   if (*a5 != 0) { v12 = a2==0 || *a5 == *a2;
//                   v13 = (dword_5B0718[a1] <= 1 || a4==0) ? true : a5[1] == *a4;
//                   if (v12 && v13) { if(a1==1 && dword_7C4B80 != dword_67BE74[0])
//                                       sub_4500D0(); sub_44FF70(a1,i,a5);
//                                     if (v14==a3) return 1; ++v14; } }
// so the sub_450FC0 return is 1 and i is the number of matching entries.
//
// Dump evidence (all five dumps identical):
//   dword_5B0718[0..7] = [1,2,2,2,2,1,1,40] -> arities 1=2, 2=2, 5=1.
//   off_5B07A0[0..6] = [0x679678,0x6796A0,0x679748,0x679754,0x67BA04,0x67BAB0,0x67BB1C].
//   All 32 bytes at 0x679678/0x6796A0/0x679748/0x679754/0x67BA04/0x67BAB0/
//   0x67BB1C are 0 in all five dumps -> `*a5 == 0` -> no candidate matches.
//   dword_7C4B80 = 1 = dword_67BE74[0] -> the sub_4500D0 branch is not taken.
//   dword_68AB0C (the a3 of four category-5 calls, sub_476730) = 0 in all
//   five dumps, matching the zero-match result (return 1, count 0).

pub const R596_450FC0_TABLE_VA: u32 = 0x005B_07A0;
pub const R596_450FC0_ARITY_VA: u32 = 0x005B_0718;
pub const R596_450FC0_TABLE: [u32; 7] = [
    0x0067_9678,
    0x0067_96A0,
    0x0067_9748,
    0x0067_9754,
    0x0067_BA04,
    0x0067_BAB0,
    0x0067_BB1C,
];
pub const R596_450FC0_ARITY: [u32; 7] = [1, 2, 2, 2, 2, 1, 1];
pub const R596_450FC0_KEY_STORAGE_ZERO_WORD: u32 = 0;
pub const R596_450FC0_GLOBAL_KEY: u32 = 1; // dword_7C4B80
pub const R596_450FC0_GLOBAL_KEY_COMPARE: u32 = 1; // dword_67BE74[0]
pub const R596_450FC0_CAT5_COUNT_VA: u32 = 0x0068_AB0C;
pub const R596_450FC0_CAT5_COUNT_AT_CAPTURE: u32 = 0;

/// `sub_450EC0`'s match predicate for one registry item.  `a5` is the two
/// dwords off_5B07A0[a1] points at (only a5[0] is read when arity <= 1).
pub fn r596_450ec0_matches(arity: u32, a2: Option<u32>, a4: Option<u32>, a5: [u32; 2]) -> bool {
    if a5[0] == 0 {
        return false;
    }
    let v12 = match a2 {
        Some(k) => a5[0] == k,
        None => true,
    };
    let v13 = match (arity > 1, a4) {
        (true, Some(k)) => a5[1] == k,
        _ => true,
    };
    v12 && v13
}

/// Pure model of sub_450FC0: count while `step(i)` is non-zero, return
/// `(return_value=1, count)`.
pub fn r596_450fc0_count<F: FnMut(i32) -> bool>(mut step: F) -> (i32, i32) {
    let mut i = 0i32;
    while step(i) {
        i += 1;
    }
    (1, i)
}

// ===========================================================================
// 7. sub_54A5F0 @ 0x0054A5F0 -- gate + 32 audio-record refresh
// ===========================================================================
//
// EAX=a1 (its low byte is stored to byte_9EF371).
//   if (byte_9EF370 == 0) return -10;
//   sub_54B904(); byte_9EF371 = low8(a1);
//   for (i=0; i<32; i++) { rec = 0x9EF3B8 + 100*i;
//     if (rec.byte[0x0c] == 1 && *(i32*)rec >= 0) {
//        sub_566670(i); sub_566710(i, (*(i32*)(rec+0x2A)) >> 24); } }
//   sub_54B91C(); return 0;
//
// Dump evidence (all five dumps):
//   byte_9EF370 = 1 (enabled), byte_9EF371 = 0x7F (last a1 & 0xFF).
//   32 records of 100 bytes at 0x9EF3B8.  For pairfinal the selected indices
//   are [0,1,3,4,5,6,7,16,30,31] and the top bytes of i32[+0x2A] for them are
//   [7,14,10,8,12,3,78,98,0,16]; the other dumps are listed in
//   R596_54A5F0_RECORDS_* / R596_54A5F0_SELECTED.

pub const R596_54A5F0_ENABLED_VA: u32 = 0x009E_F370;
pub const R596_54A5F0_FLAG_VA: u32 = 0x009E_F371;
pub const R596_54A5F0_RECORDS_VA: u32 = 0x009E_F3B8;
pub const R596_54A5F0_RECORD_STRIDE: usize = 100;
pub const R596_54A5F0_RECORD_COUNT: usize = 32;
pub const R596_54A5F0_KIND_OFF: usize = 0x0C;
pub const R596_54A5F0_TAIL_OFF: usize = 0x2A;
pub const R596_54A5F0_ENABLED: u8 = 1;
pub const R596_54A5F0_FLAG: u8 = 0x7F;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R596AudioRec {
    pub field0: i32,
    pub kind: u8,
    /// Full little-endian dword at rec+0x2A (first byte is the top byte).
    pub tail: u32,
}

impl R596AudioRec {
    /// `sar edx, 24` on the dword read at rec+0x2A.
    pub fn volume_shift(&self) -> i32 {
        (self.tail as i32) >> 24
    }
}

pub const R596_54A5F0_RECORDS_PAIRFINAL: [R596AudioRec; 32] = [
    R596AudioRec {
        field0: 1184,
        kind: 1,
        tail: 0x0728_7FFF,
    },
    R596AudioRec {
        field0: 1057,
        kind: 1,
        tail: 0x0E7F_7FFF,
    },
    R596AudioRec {
        field0: 98,
        kind: 0,
        tail: 0x007F_7FFF,
    },
    R596AudioRec {
        field0: 1091,
        kind: 1,
        tail: 0x0A7F_7FFF,
    },
    R596AudioRec {
        field0: 1124,
        kind: 1,
        tail: 0x087F_7FFF,
    },
    R596AudioRec {
        field0: 1157,
        kind: 1,
        tail: 0x0C50_7FFF,
    },
    R596AudioRec {
        field0: 1222,
        kind: 1,
        tail: 0x033C_7FFF,
    },
    R596AudioRec {
        field0: 1255,
        kind: 1,
        tail: 0x4E7F_7FFF,
    },
    R596AudioRec {
        field0: 1288,
        kind: 0,
        tail: 0x0C3C_7FFF,
    },
    R596AudioRec {
        field0: 1321,
        kind: 0,
        tail: 0x0D3C_7FFF,
    },
    R596AudioRec {
        field0: 1354,
        kind: 0,
        tail: 0x103C_7FFF,
    },
    R596AudioRec {
        field0: 1387,
        kind: 0,
        tail: 0x0C3C_7FFF,
    },
    R596AudioRec {
        field0: 1420,
        kind: 0,
        tail: 0x627F_7FFF,
    },
    R596AudioRec {
        field0: 1453,
        kind: 0,
        tail: 0x093C_7FFF,
    },
    R596AudioRec {
        field0: 1486,
        kind: 0,
        tail: 0x627F_7FFF,
    },
    R596AudioRec {
        field0: 1519,
        kind: 0,
        tail: 0x627F_7FFF,
    },
    R596AudioRec {
        field0: 1552,
        kind: 1,
        tail: 0x627F_7FFF,
    },
    R596AudioRec {
        field0: 1585,
        kind: 0,
        tail: 0x007F_7FFF,
    },
    R596AudioRec {
        field0: 626,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 659,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 692,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 725,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 758,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 791,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 824,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 857,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 890,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 923,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 956,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 989,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 1022,
        kind: 1,
        tail: 0x007F_7FFF,
    },
    R596AudioRec {
        field0: 1055,
        kind: 1,
        tail: 0x107F_7FFF,
    },
];

pub const R596_54A5F0_RECORDS_GSTATECHECK: [R596AudioRec; 32] = [
    R596AudioRec {
        field0: 1184,
        kind: 1,
        tail: 0x0728_7FFF,
    },
    R596AudioRec {
        field0: 65,
        kind: 0,
        tail: 0x007F_7FFF,
    },
    R596AudioRec {
        field0: 1058,
        kind: 1,
        tail: 0x157F_7FFF,
    },
    R596AudioRec {
        field0: 1091,
        kind: 1,
        tail: 0x117F_7FFF,
    },
    R596AudioRec {
        field0: 1124,
        kind: 1,
        tail: 0x097F_7FFF,
    },
    R596AudioRec {
        field0: 1157,
        kind: 1,
        tail: 0x0C50_7FFF,
    },
    R596AudioRec {
        field0: 1222,
        kind: 1,
        tail: 0x033C_7FFF,
    },
    R596AudioRec {
        field0: 1255,
        kind: 1,
        tail: 0x4E7F_7FFF,
    },
    R596AudioRec {
        field0: 1288,
        kind: 0,
        tail: 0x083C_7FFF,
    },
    R596AudioRec {
        field0: 1321,
        kind: 0,
        tail: 0x0E3C_7FFF,
    },
    R596AudioRec {
        field0: 1354,
        kind: 0,
        tail: 0x0B3C_7FFF,
    },
    R596AudioRec {
        field0: 1387,
        kind: 0,
        tail: 0x627F_7FFF,
    },
    R596AudioRec {
        field0: 1420,
        kind: 0,
        tail: 0x627F_7FFF,
    },
    R596AudioRec {
        field0: 1453,
        kind: 0,
        tail: 0x0A3C_7FFF,
    },
    R596AudioRec {
        field0: 1486,
        kind: 0,
        tail: 0x627F_7FFF,
    },
    R596AudioRec {
        field0: 527,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 560,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 593,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 626,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 659,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 692,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 725,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 758,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 791,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 824,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 857,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 890,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 923,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 956,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 989,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 1022,
        kind: 1,
        tail: 0x007F_7FFF,
    },
    R596AudioRec {
        field0: 1055,
        kind: 1,
        tail: 0x177F_7FFF,
    },
];

pub const R596_54A5F0_RECORDS_GSTATECHECK2: [R596AudioRec; 32] = [
    R596AudioRec {
        field0: 1184,
        kind: 1,
        tail: 0x0C50_7FFF,
    },
    R596AudioRec {
        field0: 65,
        kind: 0,
        tail: 0x007F_7FFF,
    },
    R596AudioRec {
        field0: 1058,
        kind: 1,
        tail: 0x247F_7FFF,
    },
    R596AudioRec {
        field0: 1091,
        kind: 1,
        tail: 0x247F_7FFF,
    },
    R596AudioRec {
        field0: 1124,
        kind: 1,
        tail: 0x0B7F_7FFF,
    },
    R596AudioRec {
        field0: 1157,
        kind: 0,
        tail: 0x0A3C_7FFF,
    },
    R596AudioRec {
        field0: 1222,
        kind: 1,
        tail: 0x0728_7FFF,
    },
    R596AudioRec {
        field0: 1255,
        kind: 1,
        tail: 0x033C_7FFF,
    },
    R596AudioRec {
        field0: 1288,
        kind: 1,
        tail: 0x4E7F_7FFF,
    },
    R596AudioRec {
        field0: 1321,
        kind: 0,
        tail: 0x0F3C_7FFF,
    },
    R596AudioRec {
        field0: 1354,
        kind: 0,
        tail: 0x0A3C_7FFF,
    },
    R596AudioRec {
        field0: 1387,
        kind: 0,
        tail: 0x0F3C_7FFF,
    },
    R596AudioRec {
        field0: 1420,
        kind: 0,
        tail: 0x627F_7FFF,
    },
    R596AudioRec {
        field0: 1453,
        kind: 0,
        tail: 0x627F_7FFF,
    },
    R596AudioRec {
        field0: 1486,
        kind: 0,
        tail: 0x627F_7FFF,
    },
    R596AudioRec {
        field0: 527,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 560,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 593,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 626,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 659,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 692,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 725,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 758,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 791,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 824,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 857,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 890,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 923,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 956,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 989,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 1022,
        kind: 1,
        tail: 0x007F_7FFF,
    },
    R596AudioRec {
        field0: 1055,
        kind: 1,
        tail: 0x1D7F_7FFF,
    },
];

pub const R596_54A5F0_RECORDS_INPUTLIVE: [R596AudioRec; 32] = [
    R596AudioRec {
        field0: 1184,
        kind: 1,
        tail: 0x0728_7FFF,
    },
    R596AudioRec {
        field0: 1057,
        kind: 1,
        tail: 0x167F_7FFF,
    },
    R596AudioRec {
        field0: 98,
        kind: 0,
        tail: 0x007F_7FFF,
    },
    R596AudioRec {
        field0: 1091,
        kind: 1,
        tail: 0x097F_7FFF,
    },
    R596AudioRec {
        field0: 1124,
        kind: 0,
        tail: 0x007F_7FFF,
    },
    R596AudioRec {
        field0: 1157,
        kind: 1,
        tail: 0x0C50_7FFF,
    },
    R596AudioRec {
        field0: 1222,
        kind: 1,
        tail: 0x033C_7FFF,
    },
    R596AudioRec {
        field0: 1255,
        kind: 1,
        tail: 0x4E7F_7FFF,
    },
    R596AudioRec {
        field0: 1288,
        kind: 0,
        tail: 0x0B3C_7FFF,
    },
    R596AudioRec {
        field0: 1321,
        kind: 0,
        tail: 0x0B3C_7FFF,
    },
    R596AudioRec {
        field0: 1354,
        kind: 0,
        tail: 0x627F_7FFF,
    },
    R596AudioRec {
        field0: 1387,
        kind: 0,
        tail: 0x627F_7FFF,
    },
    R596AudioRec {
        field0: 1420,
        kind: 0,
        tail: 0x0F3C_7FFF,
    },
    R596AudioRec {
        field0: 1453,
        kind: 0,
        tail: 0x627F_7FFF,
    },
    R596AudioRec {
        field0: 1486,
        kind: 0,
        tail: 0x093C_7FFF,
    },
    R596AudioRec {
        field0: 1519,
        kind: 0,
        tail: 0x627F_7FFF,
    },
    R596AudioRec {
        field0: 1552,
        kind: 0,
        tail: 0x007F_7FFF,
    },
    R596AudioRec {
        field0: 1585,
        kind: 0,
        tail: 0x0B3C_7FFF,
    },
    R596AudioRec {
        field0: 626,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 659,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 692,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 725,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 758,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 791,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 824,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 857,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 890,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 923,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 956,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 989,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 1022,
        kind: 1,
        tail: 0x007F_7FFF,
    },
    R596AudioRec {
        field0: 1055,
        kind: 1,
        tail: 0x1D7F_7FFF,
    },
];

pub const R596_54A5F0_RECORDS_INPUTLIVE2: [R596AudioRec; 32] = [
    R596AudioRec {
        field0: 1184,
        kind: 1,
        tail: 0x0728_7FFF,
    },
    R596AudioRec {
        field0: 1057,
        kind: 1,
        tail: 0x187F_7FFF,
    },
    R596AudioRec {
        field0: 98,
        kind: 0,
        tail: 0x007F_7FFF,
    },
    R596AudioRec {
        field0: 1091,
        kind: 1,
        tail: 0x097F_7FFF,
    },
    R596AudioRec {
        field0: 1124,
        kind: 0,
        tail: 0x007F_7FFF,
    },
    R596AudioRec {
        field0: 1157,
        kind: 1,
        tail: 0x0C50_7FFF,
    },
    R596AudioRec {
        field0: 1222,
        kind: 1,
        tail: 0x033C_7FFF,
    },
    R596AudioRec {
        field0: 1255,
        kind: 1,
        tail: 0x4E7F_7FFF,
    },
    R596AudioRec {
        field0: 1288,
        kind: 0,
        tail: 0x627F_7FFF,
    },
    R596AudioRec {
        field0: 1321,
        kind: 0,
        tail: 0x063C_7FFF,
    },
    R596AudioRec {
        field0: 1354,
        kind: 0,
        tail: 0x0D3C_7FFF,
    },
    R596AudioRec {
        field0: 1387,
        kind: 0,
        tail: 0x627F_7FFF,
    },
    R596AudioRec {
        field0: 1420,
        kind: 0,
        tail: 0x0A3C_7FFF,
    },
    R596AudioRec {
        field0: 1453,
        kind: 0,
        tail: 0x627F_7FFF,
    },
    R596AudioRec {
        field0: 1486,
        kind: 0,
        tail: 0x627F_7FFF,
    },
    R596AudioRec {
        field0: 1519,
        kind: 0,
        tail: 0x007F_7FFF,
    },
    R596AudioRec {
        field0: 1552,
        kind: 0,
        tail: 0x0A3C_7FFF,
    },
    R596AudioRec {
        field0: 593,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 626,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 659,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 692,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 725,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 758,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 791,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 824,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 857,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 890,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 923,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 956,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 989,
        kind: 0,
        tail: 0x267F_7FFF,
    },
    R596AudioRec {
        field0: 1022,
        kind: 1,
        tail: 0x007F_7FFF,
    },
    R596AudioRec {
        field0: 1055,
        kind: 1,
        tail: 0x1D7F_7FFF,
    },
];

/// Selected indices (and volume-shift args) that the sweep emits, per dump.
pub const R596_54A5F0_SELECTED: [[usize; 10]; 5] = [
    [0, 1, 3, 4, 5, 6, 7, 16, 30, 31],
    [0, 2, 3, 4, 5, 6, 7, 30, 31, usize::MAX],
    [0, 2, 3, 4, 6, 7, 8, 30, 31, usize::MAX],
    [0, 1, 3, 5, 6, 7, 30, 31, usize::MAX, usize::MAX],
    [0, 1, 3, 5, 6, 7, 30, 31, usize::MAX, usize::MAX],
];

/// Pure model of the per-record filter: `kind==1 && field0>=0` -> emit
/// `(index, (tail as i32) >> 24)` in order.  Disabled gate returns -10.
pub fn r596_54a5f0_scan(enabled: bool, records: &[R596AudioRec]) -> (i32, Vec<(usize, i32)>) {
    if !enabled {
        return (-10, Vec::new());
    }
    let mut emits = Vec::new();
    for (i, r) in records.iter().take(R596_54A5F0_RECORD_COUNT).enumerate() {
        if r.kind == 1 && r.field0 >= 0 {
            emits.push((i, r.volume_shift()));
        }
    }
    (0, emits)
}

// ===========================================================================
// 8. sub_4694D0 @ 0x004694D0 -- reset the state cache and push six settings
// ===========================================================================
//
// sub_469130() sets the eight dwords 0x5B2B90..0x5B2BAC to -1.
// Then sub_469170(a1, a2) is called with
//   (0x0D,0), (0x15,0), (0x68,0), (2,0), (4,0), (0x2C2,1)
// and the last return value is returned.
// sub_469170 is a caching wrapper around `dword_9E800C(a1,a2)`:
//   special ids: 1 -> dword_5B2B90, 4 -> dword_5B2BA0, 13 -> dword_5B2B9C,
//   14 -> dword_5B2BA4, 15 -> dword_5B2BA8, 21 -> dword_5B2B98,
//   104 -> dword_5B2B94, 106 -> dword_5B2BAC (only if dword_5B2BA0 > 0).
//   a1==1 re-emits when a2==0 even if the cached value is 0.
//   All other ids call the driver unconditionally.
//
// Dump evidence (all five dumps):
//   dword_9E800C = 0x71221360 (pairfinal) / 0x73471360 (other four);
//   vulkana.dll base = 0x71220000 / 0x73470000 -> offset 0x1360 identically.
//   gstatecheck2 cache snapshot = [0xFFFFFFFF,0,1,0,1,0xFFFFFFFF,0xFFFFFFFF,1]:
//   three slots still hold the -1 written by sub_469130; the others were
//   rewritten by later sub_469170 calls (so the capture is mid-sequence).
//   pairfinal/gstatecheck/inputlive/inputlive2 cache snapshots are in
//   R596_4694D0_CACHE_SNAPSHOT.

pub const R596_4694D0_CACHE_VA: u32 = 0x005B_2B90;
pub const R596_4694D0_DISPATCH_CELL_VA: u32 = 0x009E_800C;
pub const R596_4694D0_VULKANA_OFFSET: u32 = 0x1360;
pub const R596_4694D0_DISPATCH_PTR: [u32; 5] = [
    0x7122_1360,
    0x7347_1360,
    0x7347_1360,
    0x7347_1360,
    0x7347_1360,
];
pub const R596_4694D0_VULKANA_BASE: [u32; 5] = [
    0x7122_0000,
    0x7347_0000,
    0x7347_0000,
    0x7347_0000,
    0x7347_0000,
];
/// Snapshot of the eight cache dwords 0x5B2B90..0x5B2BAC, per dump.
pub const R596_4694D0_CACHE_SNAPSHOT: [[u32; 8]; 5] = [
    [0x10D6, 0, 1, 0, 1, 0xFF, 0xFF96_96C8, 1],
    [0x10D5, 0, 1, 0, 1, 0xFF, 0xFF96_96C8, 1],
    [0xFFFF_FFFF, 0, 1, 0, 1, 0xFFFF_FFFF, 0xFFFF_FFFF, 1],
    [0x10D7, 0, 1, 0, 1, 0xFF, 0xFF96_96C8, 1],
    [0x10D4, 0, 1, 0, 1, 0xFF, 0xFF96_96C8, 1],
];

/// `(id, arg)` calls made by sub_4694D0 after sub_469130 reset.
pub const R596_4694D0_CALLS: [(u32, i32); 6] =
    [(0x0D, 0), (0x15, 0), (0x68, 0), (2, 0), (4, 0), (0x2C2, 1)];

/// Apply sub_469170's caching wrapper to the eight dwords.  Returns the id
/// pair forwarded to `dword_9E800C` when a driver call happens.
pub fn r596_469170_dispatch(caches: &mut [i32; 8], a1: u32, a2: i32) -> Option<(u32, i32)> {
    let emit = |caches: &mut [i32; 8], idx: usize, id: u32| -> Option<(u32, i32)> {
        caches[idx] = a2;
        Some((id, a2))
    };
    match a1 {
        1 => {
            if a2 != caches[0] || a2 == 0 {
                emit(caches, 0, 1)
            } else {
                None
            }
        }
        4 => {
            if a2 != caches[4] {
                emit(caches, 4, 4)
            } else {
                None
            }
        }
        13 => {
            if a2 != caches[3] {
                emit(caches, 3, 13)
            } else {
                None
            }
        }
        14 => {
            if a2 != caches[5] {
                emit(caches, 5, 14)
            } else {
                None
            }
        }
        15 => {
            if a2 != caches[6] {
                emit(caches, 6, 15)
            } else {
                None
            }
        }
        21 => {
            if a2 != caches[2] {
                emit(caches, 2, 21)
            } else {
                None
            }
        }
        104 => {
            if a2 != caches[1] {
                emit(caches, 1, 104)
            } else {
                None
            }
        }
        106 => {
            if a2 == caches[7] || caches[4] <= 0 {
                None
            } else {
                emit(caches, 7, 106)
            }
        }
        _ => Some((a1, a2)),
    }
}

/// sub_4694D0: reset all eight caches to -1, then run the six calls.
pub fn r596_4694d0_run() -> ([i32; 8], Vec<(u32, i32)>) {
    let mut caches = [-1i32; 8];
    let mut emitted = Vec::new();
    for &(a1, a2) in R596_4694D0_CALLS.iter() {
        if let Some(pair) = r596_469170_dispatch(&mut caches, a1, a2) {
            emitted.push(pair);
        }
    }
    (caches, emitted)
}

#[cfg(test)]
mod tests {
    use super::*;

    // ------------------------------------------------------------ 552840
    #[test]
    fn r596_552840_bbox_of_dump_glyph_run_matches_zero_seeded_extents() {
        let xs: Vec<f32> = R596_552840_GLYPH_XY.iter().map(|p| p.0).collect();
        let ys: Vec<f32> = R596_552840_GLYPH_XY.iter().map(|p| p.1).collect();
        let raw_min_x = xs.iter().cloned().fold(f32::INFINITY, f32::min);
        let raw_max_x = xs.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
        let raw_min_y = ys.iter().cloned().fold(f32::INFINITY, f32::min);
        let raw_max_y = ys.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
        assert_eq!(raw_min_x, 18.0);
        assert_eq!(raw_max_x, 68.0);
        assert_eq!(raw_min_y, 123.0);
        assert_eq!(raw_max_y, 134.0);
        assert_eq!(R596_552840_GLYPH_XY.len(), 44);
        assert_eq!(44 / 4, 11); // 11 glyph quads
        let b = r596_552840_bbox(&R596_552840_GLYPH_XY, 0.0);
        // Accumulators are seeded with 0 -> the box is relative to the origin.
        assert_eq!(b.min_x, 0.0);
        assert_eq!(b.min_y, 0.0);
        assert_eq!(b.max_x, 68.0);
        assert_eq!(b.max_y, 134.0);
        assert_eq!(b.width, 68.0);
        assert_eq!(b.height, 134.0);
        // object[0x18] "extra max" only ever grows max_x.
        let b2 = r596_552840_bbox(&R596_552840_GLYPH_XY, 80.0);
        assert_eq!(b2.max_x, 80.0);
        assert_eq!(b2.width, 80.0);
        let b3 = r596_552840_bbox(&R596_552840_GLYPH_XY, 40.0);
        assert_eq!(b3.width, 68.0);
    }

    #[test]
    fn r596_552840_empty_text_and_negative_extents() {
        let e = r596_552840_bbox(&[], 0.0);
        assert_eq!(
            (e.min_x, e.min_y, e.max_x, e.max_y, e.width, e.height),
            (0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        );
        let n = r596_552840_bbox(&[(-3.0, -6.0), (8.0, 10.0)], 0.0);
        assert_eq!(
            (n.min_x, n.min_y, n.max_x, n.max_y),
            (-3.0, -6.0, 8.0, 10.0)
        );
        assert_eq!((n.width, n.height), (11.0, 16.0));
    }

    #[test]
    fn r596_552840_dump_globals_are_the_measured_constants() {
        assert_eq!(R596_552840_GLYPH_GROW_THRESHOLD, 400);
        assert_eq!(R596_552840_SCREEN_WIDTH, 3840);
        assert_eq!(f32::from_bits(R596_552840_WIDTH_NUMERATOR_BITS), 640.0f32);
        assert_eq!(R596_552840_VERTEX_STRIDE, 32);
        assert_eq!(R596_552840_EXTRA_MAX_OFF, 24);
        assert_eq!(R596_552840_COUNT_OFF, 4);
        assert_eq!(R596_552840_ARRAY_OFF, 8);
        assert_eq!(R596_552840_HRES_FLAG, 1);
        assert_eq!(R596_552840_ALLOC_TABLE, 0x005C_59F4);
        assert_eq!(R596_552840_ALLOC_FN5, 0x0055_B820);
        assert_eq!(R596_552840_FREE_FN6, 0x0055_B750);
        assert_eq!(R596_552840_GLYPH_RHW_WORD, 0x3F7F_FF58);
    }

    // Round643: dialog live state. sub_480890 writes menu width = sub_49F240(text,0) + 5;
    // sub_49F240's dialog fallback returns sub_552840's a4 float truncation.  The five
    // dialog rows at 0x726CA0 + 8*i store w = 66/63/53/67/40, i.e. live widths
    // 61/58/48/62/35.  Re-running the dump's own 0x552840 on the dump's font handle
    // dword_5B8490[0]=0x0686E4B8 and the five live text pointers captures these glyph
    // runs at 0x5528A5 (the 553700 return temp) before 553900 frees them.  Feeding the
    // captured 176 live vertices + object+0x18 extra_max back through the pure model
    // reproduces the live width and height bit patterns exactly.
    #[test]
    fn r643_552840_dialog_live_glyph_runs_match_caller_persisted_menu_widths() {
        // (text, live glyph quads' v0 xy pairs, object+0x18 extra_max, live width, live height, glyph count)
        const RUNS: [(&str, &[(f32, f32)], f32, f32, f32, usize); 5] = [
            (
                "Single Race",
                &[
                    (0.0, 3.0),
                    (8.0, 3.0),
                    (8.0, 14.0),
                    (0.0, 14.0),
                    (7.0, 3.0),
                    (10.0, 3.0),
                    (10.0, 14.0),
                    (7.0, 14.0),
                    (11.0, 5.0),
                    (17.0, 5.0),
                    (17.0, 14.0),
                    (11.0, 14.0),
                    (16.0, 5.0),
                    (23.0, 5.0),
                    (23.0, 16.0),
                    (16.0, 16.0),
                    (22.0, 3.0),
                    (25.0, 3.0),
                    (25.0, 14.0),
                    (22.0, 14.0),
                    (25.0, 5.0),
                    (32.0, 5.0),
                    (32.0, 14.0),
                    (25.0, 14.0),
                    (35.0, 3.0),
                    (43.0, 3.0),
                    (43.0, 14.0),
                    (35.0, 14.0),
                    (42.0, 5.0),
                    (49.0, 5.0),
                    (49.0, 14.0),
                    (42.0, 14.0),
                    (48.0, 5.0),
                    (55.0, 5.0),
                    (55.0, 14.0),
                    (48.0, 14.0),
                    (54.0, 5.0),
                    (61.0, 5.0),
                    (61.0, 14.0),
                    (54.0, 14.0),
                ],
                60.0,
                61.0,
                16.0,
                40,
            ),
            (
                "Hot Pursuit",
                &[
                    (1.0, 3.0),
                    (8.0, 3.0),
                    (8.0, 14.0),
                    (1.0, 14.0),
                    (8.0, 5.0),
                    (15.0, 5.0),
                    (15.0, 14.0),
                    (8.0, 14.0),
                    (14.0, 3.0),
                    (18.0, 3.0),
                    (18.0, 14.0),
                    (14.0, 14.0),
                    (20.0, 3.0),
                    (28.0, 3.0),
                    (28.0, 14.0),
                    (20.0, 14.0),
                    (28.0, 6.0),
                    (34.0, 6.0),
                    (34.0, 14.0),
                    (28.0, 14.0),
                    (34.0, 5.0),
                    (40.0, 5.0),
                    (40.0, 14.0),
                    (34.0, 14.0),
                    (39.0, 5.0),
                    (46.0, 5.0),
                    (46.0, 14.0),
                    (39.0, 14.0),
                    (46.0, 6.0),
                    (52.0, 6.0),
                    (52.0, 14.0),
                    (46.0, 14.0),
                    (51.0, 3.0),
                    (54.0, 3.0),
                    (54.0, 14.0),
                    (51.0, 14.0),
                    (54.0, 3.0),
                    (58.0, 3.0),
                    (58.0, 14.0),
                    (54.0, 14.0),
                ],
                57.0,
                58.0,
                14.0,
                40,
            ),
            (
                "Knockout",
                &[
                    (1.0, 3.0),
                    (9.0, 3.0),
                    (9.0, 14.0),
                    (1.0, 14.0),
                    (9.0, 5.0),
                    (15.0, 5.0),
                    (15.0, 14.0),
                    (9.0, 14.0),
                    (14.0, 5.0),
                    (21.0, 5.0),
                    (21.0, 14.0),
                    (14.0, 14.0),
                    (20.0, 5.0),
                    (27.0, 5.0),
                    (27.0, 14.0),
                    (20.0, 14.0),
                    (27.0, 3.0),
                    (33.0, 3.0),
                    (33.0, 14.0),
                    (27.0, 14.0),
                    (32.0, 5.0),
                    (39.0, 5.0),
                    (39.0, 14.0),
                    (32.0, 14.0),
                    (39.0, 6.0),
                    (45.0, 6.0),
                    (45.0, 14.0),
                    (39.0, 14.0),
                    (44.0, 3.0),
                    (48.0, 3.0),
                    (48.0, 14.0),
                    (44.0, 14.0),
                ],
                47.0,
                48.0,
                14.0,
                32,
            ),
            (
                "Tournament",
                &[
                    (0.0, 3.0),
                    (7.0, 3.0),
                    (7.0, 14.0),
                    (0.0, 14.0),
                    (6.0, 5.0),
                    (13.0, 5.0),
                    (13.0, 14.0),
                    (6.0, 14.0),
                    (13.0, 6.0),
                    (19.0, 6.0),
                    (19.0, 14.0),
                    (13.0, 14.0),
                    (19.0, 5.0),
                    (25.0, 5.0),
                    (25.0, 14.0),
                    (19.0, 14.0),
                    (25.0, 5.0),
                    (31.0, 5.0),
                    (31.0, 14.0),
                    (25.0, 14.0),
                    (30.0, 5.0),
                    (37.0, 5.0),
                    (37.0, 14.0),
                    (30.0, 14.0),
                    (37.0, 5.0),
                    (46.0, 5.0),
                    (46.0, 14.0),
                    (37.0, 14.0),
                    (46.0, 5.0),
                    (53.0, 5.0),
                    (53.0, 14.0),
                    (46.0, 14.0),
                    (53.0, 5.0),
                    (59.0, 5.0),
                    (59.0, 14.0),
                    (53.0, 14.0),
                    (58.0, 3.0),
                    (62.0, 3.0),
                    (62.0, 14.0),
                    (58.0, 14.0),
                ],
                61.0,
                62.0,
                14.0,
                40,
            ),
            (
                "Cancel",
                &[
                    (1.0, 3.0),
                    (8.0, 3.0),
                    (8.0, 14.0),
                    (1.0, 14.0),
                    (8.0, 5.0),
                    (15.0, 5.0),
                    (15.0, 14.0),
                    (8.0, 14.0),
                    (15.0, 5.0),
                    (21.0, 5.0),
                    (21.0, 14.0),
                    (15.0, 14.0),
                    (20.0, 5.0),
                    (27.0, 5.0),
                    (27.0, 14.0),
                    (20.0, 14.0),
                    (26.0, 5.0),
                    (33.0, 5.0),
                    (33.0, 14.0),
                    (26.0, 14.0),
                    (32.0, 3.0),
                    (35.0, 3.0),
                    (35.0, 14.0),
                    (32.0, 14.0),
                ],
                35.0,
                35.0,
                14.0,
                24,
            ),
        ];
        const MENU_ROW_W: [u16; 5] = [66, 63, 53, 67, 40];
        const LIVE_WIDTH_BITS: [u32; 5] = [
            0x4274_0000,
            0x4268_0000,
            0x4240_0000,
            0x4278_0000,
            0x420C_0000,
        ];
        const LIVE_HEIGHT_BITS: [u32; 5] = [
            0x4180_0000,
            0x4160_0000,
            0x4160_0000,
            0x4160_0000,
            0x4160_0000,
        ];
        for (i, &(name, vertices, extra_max, live_w, live_h, count)) in RUNS.iter().enumerate() {
            assert_eq!(vertices.len(), count, "{name}");
            let b = r596_552840_bbox(vertices, extra_max);
            assert_eq!(b.width.to_bits(), LIVE_WIDTH_BITS[i], "{name}");
            assert_eq!(b.height.to_bits(), LIVE_HEIGHT_BITS[i], "{name}");
            assert_eq!(b.width, live_w, "{name}");
            assert_eq!(b.height, live_h, "{name}");
            assert_eq!(b.min_x, 0.0, "{name}");
            assert_eq!(b.min_y, 0.0, "{name}");
            assert_eq!(b.width as i32, live_w as i32, "{name}");
            assert_eq!((b.width as i32 + 5) as u16, MENU_ROW_W[i], "{name}");
        }
        assert_eq!(RUNS.iter().map(|r| r.5).sum::<usize>(), 176);
    }

    // ------------------------------------------------------------ 55CFE0
    #[test]
    fn r596_55cfe0_seq_counters_and_slot_handles_match_dumps() {
        for i in 0..5 {
            let [s0, s4] = R596_55CFE0_SEQS[i];
            assert_eq!(s0, 3);
            assert!(s4 >= 264 && s4 <= 280);
            for (slot, seq) in [(0u32, s0), (4u32, s4)] {
                assert!(seq >= 1 && seq <= R596_55CFE0_SEQ_MASK);
                let h = r596_55cfe0_handle(slot, seq);
                assert_eq!(h & 0x1F, slot);
                assert_eq!(h >> 5, seq);
                assert_eq!(r596_55cfe0_next_seq(seq), seq + 1);
            }
            assert_eq!(R596_55CFE0_POOL_LAST[i] - R596_55CFE0_POOL_HEAD[i], 0x30);
            assert_eq!(48, R596_55CFE0_OBJECT_BYTES);
            assert_eq!(R596_55CFE0_SLOT_BASE[i] % 4, 0);
        }
        assert_eq!(R596_55CFE0_SLOTS_IN_MAP, 39);
        assert_eq!(
            R596_55CFE0_SLOTS_IN_MAP as u32 * R596_55CFE0_SLOT_STRIDE,
            4056
        );
        assert_eq!(R596_55CFE0_SLOT_MAP_BYTES, 4096);
        assert_eq!(r596_55cfe0_handle(0, 3), 0x60);
        assert_eq!(r596_55cfe0_handle(4, 272), 0x2204);
        assert_eq!(r596_55cfe0_next_seq(0xFF_FFFF), 1);
        assert_eq!(r596_55cfe0_next_seq(0), 1);
        assert_eq!(R596_55CFE0_POOL_WORD0, 0x55);
        assert_eq!(R596_55CFE0_POOL_FLAGS, 3);
        assert_eq!(R596_55CFE0_POOL_VTABLE, 0x0056_DDA0);
        assert_eq!(R596_55CFE0_SLOT_TAIL, 255);
    }

    #[test]
    fn r596_55cfe0_init_object_writes_the_dump_fields() {
        let b = r596_55cfe0_init_object(0xAB, 0x1122_3344, 0x56, 0x7788_99AA);
        assert_eq!(&b[8..12], &0x1122_3344u32.to_le_bytes());
        assert_eq!(b[0x0c], 0xA0);
        assert_eq!(b[0x11], 0x56);
        assert_eq!(&b[0x1c..0x20], &0x7788_99AAu32.to_le_bytes());
        assert_eq!(b[0x10], 0);
        assert!(b[0x14..0x1c].iter().all(|&x| x == 0));
        assert!(b[0x20..0x30].iter().all(|&x| x == 0));
        assert_eq!(b.len(), 48);
    }

    // ------------------------------------------------------------ 5465A0
    #[test]
    fn r596_5465a0_thread_records_match_all_five_dumps() {
        for i in 0..5 {
            let r = R596_5465A0_RECORDS[i];
            assert_ne!(r[0], 0);
            assert_eq!(r[0] & 3, 0, "Windows thread handle is 4-aligned");
            assert_eq!(r[1], 0);
            assert_eq!(r[2], 3);
            assert_eq!(r[3], 0);
            assert_ne!(r[4], 0);
            let rebuilt = r596_5465a0_fill_record(r[0], r[1], r[2], r[4]);
            assert_eq!(rebuilt, r);
            assert_eq!(R596_5465A0_CS_WORDS[1], 0xFFFF_FFFF); // LockCount=-1 unlocked
            assert_eq!(R596_5465A0_CS_WORDS[2], 0);
            assert_eq!(R596_5465A0_CS_WORDS[3], 0);
        }
        assert_eq!(R596_5465A0_RECORDS[0][0], 0x0D98);
        assert_eq!(R596_5465A0_RECORDS[0][4], 0x5AC0);
        assert_eq!(R596_5465A0_RECORDS[2][4], 0x4E20);
        assert_eq!(R596_5465A0_RECORDS[4][4], 0x4464);
        assert_eq!(R596_5465A0_INIT_FLAG, 1);
        assert_eq!(R596_5465A0_START_ADDR, 0x0054_64F0);
        assert_eq!(R596_5465A0_CREATE_FLAGS, 4);
        assert_eq!(R596_5465A0_RECORD_VA, 0x009E_6D14);
    }

    #[test]
    fn r596_5465a0_create_thread_parameter_block_layout() {
        let p = r596_5465a0_param_block(0x009E_6D14, 0x0054_8770);
        assert_eq!(p, [0, 0x009E_6D14, 0x0054_8770, 0]);
        assert_eq!(R596_5465A0_CS_PTRS[0], 0x00B4_0FE0);
        assert_eq!(R596_5465A0_CS_PTRS[3], 0x028F_0FE0);
        assert_eq!(R596_5465A0_CS_WORDS[5], 0x0200_07D0);
    }

    // ------------------------------------------------------------ 54C4A0
    #[test]
    fn r596_54c4a0_default_extension_string_and_callers_match_dump() {
        assert_eq!(R596_54C4A0_EXT_STR, b".fsh");
        assert_eq!(R596_54C4A0_EXT_STR_VA, 0x005A_A0F8);
        assert_eq!(R596_54C4A0_EXT_CELL_VA, 0x005C_3AC4);
        assert_eq!(R596_54C4A0_BUF_BYTES, 512);
        assert_eq!(R596_54C4A0_FMT_QFS, b"%s%s.qfs");
        assert_eq!(R596_54C4A0_FMT_FALLBACK, b"%s%sfsh");
        assert_eq!(R596_54C4A0_FMT_HUD, b"%shud.qfs");
        assert_eq!(R596_54C4A0_FMT_SLIDES, b"Slides\\T%d_%02d.qfs");
        assert_eq!(R596_54C4A0_FONT_NAME, b"galext18.ffn");
        assert_eq!(R596_54C4A0_FMT_QFS_VA, 0x0059_736C);
        assert_eq!(R596_54C4A0_FMT_FALLBACK_VA, 0x0059_7375);
        assert_eq!(R596_54C4A0_FMT_HUD_VA, 0x005A_9B60);
        assert_eq!(R596_54C4A0_FMT_SLIDES_VA, 0x0059_A0AC);
        assert_eq!(R596_54C4A0_FONT_NAME_VA, 0x0059_7A9C);
    }

    #[test]
    fn r596_54c4a0_extension_scan_uses_dot_colon_slash_backslash() {
        let e = R596_54C4A0_EXT_STR;
        let cases: &[(&[u8], &[u8])] = &[
            (b"galext18.ffn", b"galext18.ffn"),
            (b".fsh", b".fsh"),
            (b"hud.qfs", b"hud.qfs"),
            (b"Slides\\T1_02.qfs", b"Slides\\T1_02.qfs"),
            (b"track", b"track.fsh"),
            (b"C:track", b"C:track.fsh"),
            (b"dir.v1/track", b"dir.v1/track.fsh"),
            (b"a:b.c", b"a:b.c"),
            (b"a.b:c", b"a.b:c.fsh"),
            (b".hidden:x", b".hidden:x.fsh"),
            (b"%s%sfsh", b"%s%sfsh.fsh"),
            (b"..", b".."),
        ];
        for (input, expect) in cases {
            assert_eq!(&r596_54c4a0_resolve(input, e), expect, "input {:?}", input);
        }
    }

    // ------------------------------------------------------------ 4EF280
    #[test]
    fn r596_4ef280_alloc_size_matches_all_dump_fce_headers() {
        assert_eq!(R596_4EF280_DUMP_FCE.len(), 9);
        for h in R596_4EF280_DUMP_FCE.iter() {
            assert_eq!(r596_4ef280_alloc_size(h.parts, h.tris), h.alloc_size_field);
            assert_eq!(h.alloc_size_field, h.alloc_size_field & 0xFFFF_FFFF);
            assert_eq!(h.alloc_ptr & 3, 0);
            assert!(h.parts > 1000 && h.tris > 800);
        }
        let h0 = R596_4EF280_DUMP_FCE[0];
        assert_eq!(r596_4ef280_alloc_size(1649, 1244), 222644);
        assert_eq!(h0.alloc_size_field, 0x0003_65B4);
        assert_eq!(r596_4ef280_alloc_size(1094, 818), 147680);
        assert_eq!(r596_4ef280_alloc_size(1584, 1398), 214680);
        assert_eq!(r596_4ef280_alloc_size(1834, 1214), 246944);
        assert_eq!(r596_4ef280_alloc_size(1647, 1480), 223324);
        assert_eq!(R596_4EF280_DUMP_FCE[2].part_count, 20);
        assert_eq!(R596_4EF280_DUMP_FCE[0].part_count, 18);
        assert_eq!(R596_4EF280_MAGIC, 0x0010_1014);
        assert_eq!(R596_4EF280_TEMPLATE_VA, 0x0082_1C50);
        assert_eq!(R596_4EF280_TEMPLATE_LEN, 8248);
        assert_eq!(R596_4EF280_TEMPLATE_NONZERO_AT_CAPTURE, 0);
        assert_eq!(R596_4EF280_BLOCK_MAGIC, 0x0000_424D);
        assert_eq!(R596_4EF280_PART_STRIDE, 132);
        assert_eq!(R596_4EF280_TRI_INDEX_STRIDE, 4);
        assert_eq!(R596_4EF280_TRI_WORD4, 3);
        assert_eq!(R596_4EF280_ALLOC_TAG_VA, 0x0059_A2EC);
    }

    #[test]
    fn r596_4ef280_size_wraps_like_32bit_shifts() {
        assert_eq!(r596_4ef280_alloc_size(0, 0), 0);
        assert_eq!(r596_4ef280_alloc_size(1, 1), 136);
        // 132*0x20000000 = 0x...80000000 -> wraps to 0x80000000 (shl/add/shl are 32-bit)
        assert_eq!(r596_4ef280_alloc_size(0x2000_0000, 0), 0x8000_0000);
    }

    // ------------------------------------------------------------ 450FC0
    #[test]
    fn r596_450fc0_arity_and_key_storage_match_dumps() {
        assert_eq!(R596_450FC0_TABLE.len(), 7);
        assert_eq!(R596_450FC0_TABLE[1], 0x0067_96A0);
        assert_eq!(R596_450FC0_TABLE[2], 0x0067_9748);
        assert_eq!(R596_450FC0_TABLE[5], 0x0067_BAB0);
        assert_eq!(R596_450FC0_ARITY[1], 2);
        assert_eq!(R596_450FC0_ARITY[2], 2);
        assert_eq!(R596_450FC0_ARITY[5], 1);
        assert_eq!(R596_450FC0_KEY_STORAGE_ZERO_WORD, 0);
        assert_eq!(R596_450FC0_GLOBAL_KEY, 1);
        assert_eq!(R596_450FC0_GLOBAL_KEY_COMPARE, 1);
        assert_eq!(R596_450FC0_CAT5_COUNT_AT_CAPTURE, 0);
        assert_eq!(R596_450FC0_CAT5_COUNT_VA, 0x0068_AB0C);
        // the observed key storage is all zero -> sub_450EC0's `*a5 != 0` fails.
        let cat5 = [0u32, 0];
        assert!(!r596_450ec0_matches(1, None, None, cat5));
        let cat1 = [0u32, 0];
        assert!(!r596_450ec0_matches(2, Some(1), None, cat1));
        // synthetic: primary key matches, secondary must match when arity>1
        assert!(r596_450ec0_matches(
            2,
            Some(0x1122_3344),
            Some(0x5566_7788),
            [0x1122_3344, 0x5566_7788]
        ));
        assert!(!r596_450ec0_matches(
            2,
            Some(0x1122_3344),
            Some(0x5566_7789),
            [0x1122_3344, 0x5566_7788]
        ));
        assert!(r596_450ec0_matches(
            1,
            Some(0x1122_3344),
            Some(0xFFFF),
            [0x1122_3344, 0x5566_7788]
        ));
        assert!(!r596_450ec0_matches(
            2,
            Some(0x1122_3345),
            None,
            [0x1122_3344, 0x5566_7788]
        ));
    }

    #[test]
    fn r596_450fc0_counts_until_step_fails_and_dump_count_is_zero() {
        assert_eq!(r596_450fc0_count(|i| i < 5), (1, 5));
        assert_eq!(r596_450fc0_count(|_| false), (1, 0));
        assert_eq!(r596_450fc0_count(|i| i < 100), (1, 100));
        let mut calls = Vec::new();
        let r = r596_450fc0_count(|i| {
            calls.push(i);
            i < 3
        });
        assert_eq!(r, (1, 3));
        assert_eq!(calls, vec![0, 1, 2, 3]);
        // Observed state: category 5 has arity 1, no a2 key, a5=0, so every
        // iteration returns 0 -> count 0 = dword_68AB0C in all five dumps.
        let mut n = 0;
        let arity = R596_450FC0_ARITY[5];
        let (ret, count) = r596_450fc0_count(|_| {
            n += 1;
            r596_450ec0_matches(arity, None, None, [0, 0])
        });
        assert_eq!((ret, count), (1, 0));
        assert_eq!(count, R596_450FC0_CAT5_COUNT_AT_CAPTURE as i32);
        assert_eq!(n, 1);
    }

    // ------------------------------------------------------------ 54A5F0
    #[test]
    fn r596_54a5f0_scan_of_all_five_record_tables_matches_dump() {
        let tables: [&[R596AudioRec; 32]; 5] = [
            &R596_54A5F0_RECORDS_PAIRFINAL,
            &R596_54A5F0_RECORDS_GSTATECHECK,
            &R596_54A5F0_RECORDS_GSTATECHECK2,
            &R596_54A5F0_RECORDS_INPUTLIVE,
            &R596_54A5F0_RECORDS_INPUTLIVE2,
        ];
        for d in 0..5 {
            let (ret, emits) = r596_54a5f0_scan(true, tables[d]);
            assert_eq!(ret, 0);
            let expected: Vec<usize> = R596_54A5F0_SELECTED[d]
                .iter()
                .copied()
                .filter(|&i| i != usize::MAX)
                .collect();
            let got: Vec<usize> = emits.iter().map(|&(i, _)| i).collect();
            assert_eq!(got, expected, "dump {}", R596_DUMP_NAMES[d]);
            for &(i, arg) in &emits {
                assert_eq!(arg, tables[d][i].volume_shift());
                assert_eq!(tables[d][i].kind, 1);
                assert!(tables[d][i].field0 >= 0);
            }
        }
        // pairfinal: explicit values from the dump bytes
        let (_, e) = r596_54a5f0_scan(true, &R596_54A5F0_RECORDS_PAIRFINAL);
        assert_eq!(
            e,
            vec![
                (0, 7),
                (1, 14),
                (3, 10),
                (4, 8),
                (5, 12),
                (6, 3),
                (7, 78),
                (16, 98),
                (30, 0),
                (31, 16),
            ]
        );
        assert_eq!(R596_54A5F0_FLAG, 0x7F);
        assert_eq!(R596_54A5F0_ENABLED, 1);
        assert_eq!(R596_54A5F0_RECORD_STRIDE, 100);
        assert_eq!(R596_54A5F0_RECORD_COUNT, 32);
        assert_eq!(R596_54A5F0_RECORDS_VA, 0x009E_F3B8);
    }

    #[test]
    fn r596_54a5f0_gate_and_signed_field0() {
        let recs = R596_54A5F0_RECORDS_PAIRFINAL;
        assert_eq!(r596_54a5f0_scan(false, &recs), (-10, vec![]));
        // a negative field0 is skipped even when kind==1.
        let mut r = recs;
        r[0].field0 = -1;
        let (ret, e) = r596_54a5f0_scan(true, &r);
        assert_eq!(ret, 0);
        assert!(!e.iter().any(|&(i, _)| i == 0));
        // `sar edx,24` is arithmetic: a negative dword gives a negative arg.
        let neg = R596AudioRec {
            field0: 1,
            kind: 1,
            tail: 0xFF00_0000,
        };
        assert_eq!(neg.volume_shift(), -1);
        assert_eq!(
            R596AudioRec {
                field0: 1,
                kind: 1,
                tail: 0x0728_7FFF
            }
            .volume_shift(),
            7
        );
    }

    // ------------------------------------------------------------ 4694D0
    #[test]
    fn r596_4694d0_six_calls_and_final_caches_match_dp_model() {
        let (caches, emitted) = r596_4694d0_run();
        assert_eq!(
            emitted,
            vec![(0x0D, 0), (0x15, 0), (0x68, 0), (2, 0), (4, 0), (0x2C2, 1)]
        );
        assert_eq!(caches, [-1, 0, 0, 0, 0, -1, -1, -1]);
        // second helper call (without the reset) only re-emits uncached ids
        let mut c = caches;
        let mut again = Vec::new();
        for &(a1, a2) in R596_4694D0_CALLS.iter() {
            if let Some(p) = r596_469170_dispatch(&mut c, a1, a2) {
                again.push(p);
            }
        }
        assert_eq!(again, vec![(2, 0), (0x2C2, 1)]);
        assert_eq!(R596_4694D0_CALLS.len(), 6);
    }

    #[test]
    fn r596_4694d0_dispatch_pointer_is_vulkana_plus_0x1360() {
        for i in 0..5 {
            assert_eq!(
                R596_4694D0_DISPATCH_PTR[i] - R596_4694D0_VULKANA_BASE[i],
                R596_4694D0_VULKANA_OFFSET
            );
            assert_eq!(R596_4694D0_VULKANA_OFFSET, 0x1360);
        }
        assert_eq!(R596_4694D0_DISPATCH_PTR[0], 0x7122_1360);
        assert_eq!(R596_4694D0_DISPATCH_PTR[1], 0x7347_1360);
        // gstatecheck2 still has three -1 slots from the sub_469130 reset
        let g = R596_4694D0_CACHE_SNAPSHOT[2];
        assert_eq!(g[0], 0xFFFF_FFFF);
        assert_eq!(g[5], 0xFFFF_FFFF);
        assert_eq!(g[6], 0xFFFF_FFFF);
        assert_eq!(g[1], 0);
        assert_eq!(g[3], 0);
    }

    #[test]
    fn r596_4694d0_caching_rules_for_special_ids() {
        let mut c = [-1i32; 8];
        // id 1: equal cache still re-emits when a2 == 0
        assert_eq!(r596_469170_dispatch(&mut c, 1, 0), Some((1, 0)));
        assert_eq!(r596_469170_dispatch(&mut c, 1, 0), Some((1, 0)));
        assert_eq!(r596_469170_dispatch(&mut c, 1, 5), Some((1, 5)));
        assert_eq!(r596_469170_dispatch(&mut c, 1, 5), None);
        // id 106 is gated on cache[4] > 0
        let mut d = [-1i32; 8];
        assert_eq!(r596_469170_dispatch(&mut d, 106, 5), None);
        assert_eq!(r596_469170_dispatch(&mut d, 4, 1), Some((4, 1)));
        assert_eq!(r596_469170_dispatch(&mut d, 106, 5), Some((106, 5)));
        assert_eq!(r596_469170_dispatch(&mut d, 106, 5), None);
        // generic ids always emit, do not touch the caches
        let mut e = [-1i32; 8];
        assert_eq!(r596_469170_dispatch(&mut e, 2, 0), Some((2, 0)));
        assert_eq!(r596_469170_dispatch(&mut e, 0x2C2, 1), Some((0x2C2, 1)));
        assert_eq!(e, [-1i32; 8]);
        // ids 14 and 15 map to cache slots 5 and 6
        let mut f = [-1i32; 8];
        assert_eq!(r596_469170_dispatch(&mut f, 14, 3), Some((14, 3)));
        assert_eq!(r596_469170_dispatch(&mut f, 15, 4), Some((15, 4)));
        assert_eq!(r596_469170_dispatch(&mut f, 14, 3), None);
        assert_eq!(f[5], 3);
        assert_eq!(f[6], 4);
    }
}
