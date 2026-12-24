//! Round 603 batch AF — dump-numeric alignment of eight 4-caller
//! `analysis_only` functions.
//!
//! Evidence is limited to Hex-Rays decompilation, the matching x86-32
//! disassembly, and the seven sparse full-process dumps: `pairfinal`
//! (tick 559), `gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`,
//! R594-A `dialog_snapshot`, R595-C `pause_snapshot`.  Every VA below is
//! translated through the dump's own `*.full.bin.ranges.json` sidecar (the
//! sparse image is never indexed as `mmap[VA]`).  No reference image and no
//! image metric is involved.
//!
//! | function | dump observation |
//! |---|---|
//! | `sub_54CE60` | CreateDirectoryA wrapper: `call cs:[0x58F4C4]`, BOOL!=0 -> 0 else `__set_errno_nt_()`; 7/7 IAT inside KERNEL32, `c:\%02d`, `c:\T%02x`, `SaveData\DB\Trophy.CDB` |
//! | `sub_54AFF0` | 32-entry sweep, stride 0x64, end 0xC80; dump table keys/enabled predict 0×5, -8×2 (dialog/pause) |
//! | `sub_551790` | DeleteFileA wrapper: `call cs:[0x58F4E8]`; 7/7 IAT inside KERNEL32, thunk `54D430` jumps to it |
//! | `sub_54B2D0` | `byte_9EF370`=1 7/7 -> `sub_54B2EC(this,0)` (gate disabled would return -10) |
//! | `sub_42E8A0` | `dword_5CF348[a1]`: 7/7 six-dword table all zero; caller immediates 4/5 -> 0 |
//! | `sub_505380` | `dword_828798==4`: 7/7 value 0 -> false; caller `0x8B0F9C`=0 matches |
//! | `sub_54D970` | `sub_5677A0(a1,a2)` then `sub_567870(a1)`; file table 64 slots / 1 active, `~0`; caller 512E40 passes a1=0 -> 0 |
//! | `sub_5121A0` | `mov eax,1; ret` 7/7, 9 direct call sites in four callers |
//!
//! None of the pure functions is wired into engine behaviour.

#![allow(dead_code)]

include!("retail_dump_align603_af_consts.rs");

/// The seven dumps used by every per-dump constant array, in array order.
pub const R603AF_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog_snapshot",
    "pause_snapshot",
];

/// 64-bit FNV-1a used to pin the instruction bytes read from the dumps.
pub fn r603af_fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

// ===========================================================================
// sub_54CE60 / sub_551790 — Win32 file wrappers
// ===========================================================================
//
// 0x54CE60 (29 B):
//   push ecx; push edx; push 0; push eax; call cs:[0x58F4C4]
//   test eax,eax; jne ok
//   call 0x5690D4 (__set_errno_nt_)   -> eax = errno
//   pop edx; pop ecx; ret
// ok: xor eax,eax; pop edx; pop ecx; ret
//
// 0x551790 (27 B): the same with `call cs:[0x58F4E8]` (DeleteFileA).
// 0x5690D4 calls cs:[0x58F570] (GetLastError) and then 0x56906C, i.e. it maps
// the last Win32 error to an errno value.  The OS result itself is not stored
// in any dump, so the pure model takes it as a parameter.

/// `sub_54CE60`: `CreateDirectoryA(a1, NULL)` success -> 0, failure -> errno.
pub fn r603af_54ce60(create_directory_ok: bool, errno_after_failure: i32) -> i32 {
    if create_directory_ok {
        0
    } else {
        errno_after_failure
    }
}

/// `sub_551790`: `DeleteFileA(a1)` success -> 0, failure -> errno.
pub fn r603af_551790(delete_file_ok: bool, errno_after_failure: i32) -> i32 {
    if delete_file_ok {
        0
    } else {
        errno_after_failure
    }
}

// ===========================================================================
// sub_54AFF0 — sweep the 32 audio-slot records
// ===========================================================================
//
// 0x54AFF0 (27 B):
//   push edx; xor edx,edx
// loop:
//   mov eax,[edx + 0x9EF3B8]    ; key of the 100-byte record at offset edx
//   add edx,0x64                ; 100
//   call 0x54B010               ; EAX = key, EDX = 100*(i+1) (callee saves and
//                               ;   overwrites EDX at entry: mov edx,eax)
//   cmp edx,0xC80               ; 3200
//   jne loop
//   pop edx; ret                ; return value of the last call
//
// So this is 32 calls (i = 0..31), not 3200: the decompiler's
// `i != 3200; i+100` loop is an artefact of EDX stepping by 100.
//
// sub_54B010 (0x54B010, 154 B): if byte_9EF370==0 -> -10.  It then calls
// sub_54B904, then `sub_564F18(key)`:
//   - key < 0 -> -8; idx = key & 0x1f; entry = 0x9EF3B8 + 100*idx;
//   - byte[entry+0xc] == 0 -> -8; key != dword[entry] -> -8; else idx.
// With idx: group = byte[0x9EF3B8 + 100*idx + 0x37]; group != 0 scans all 32
// records (group match, +0xc==1, dword>=0 -> sub_5493C0(j)); group == 0 calls
// sub_5493C0(idx); both paths call sub_54B91C and return 0.  A failed lookup
// returns -8.  All 7×32 observed group bytes are 0, so only the else path is
// reachable from the dumps.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R603af54aff0Slot {
    /// dword at record +0x00
    pub key: u32,
    /// byte at record +0x0c
    pub enabled: u8,
    /// byte at record +0x37
    pub group: u8,
}

/// `sub_564F18`: validate the key against its `key & 0x1f` slot.
/// Returns the slot index or -8.
pub fn r603af_564f18_lookup(slots: &[R603af54aff0Slot; 32], a1: i32) -> i32 {
    if a1 < 0 {
        return -8;
    }
    let idx = (a1 as u32 & 0x1F) as usize;
    let s = &slots[idx];
    if s.enabled == 0 || s.key != a1 as u32 {
        -8
    } else {
        idx as i32
    }
}

/// `sub_54B010`: audio-slot key validation, returns 0 / -8 / -10.
pub fn r603af_54b010(gate_9ef370: u8, slots: &[R603af54aff0Slot; 32], a1: i32) -> i32 {
    if gate_9ef370 == 0 {
        return -10;
    }
    let idx = r603af_564f18_lookup(slots, a1);
    if idx < 0 {
        return -8;
    }
    let group = slots[idx as usize].group;
    if group != 0 {
        for (i, s) in slots.iter().enumerate() {
            if s.group == group && s.enabled == 1 && (s.key as i32) >= 0 {
                // sub_5493C0(i) — result ignored by sub_54B010
                let _ = i;
            }
        }
    } else {
        // sub_5493C0(idx) — result ignored
    }
    // sub_54B91C() then eax = 0
    0
}

/// `sub_54AFF0`: 32 calls, EAX = `slots[i].key`, EDX = 100*(i+1);
/// the last call's result is returned.
pub fn r603af_54aff0(slots: &[R603af54aff0Slot; 32], mut call: impl FnMut(u32, u32) -> i32) -> i32 {
    let mut edx: u32 = 0;
    let mut result = 0;
    loop {
        let eax = slots[(edx / 100) as usize].key;
        edx += 100;
        result = call(eax, edx);
        if edx == 0xC80 {
            break;
        }
    }
    result
}

// ===========================================================================
// sub_54B2D0 — audio-request gate
// ===========================================================================
//
// 0x54B2D0 (25 B):
//   cmp byte [0x9EF370],0; jne enabled
//   mov eax,0xfffffff6 (-10); ret
// enabled:
//   push edx; xor edx,edx; call 0x54B2EC; pop edx; ret
//
// The callee (`sub_54B2EC`, 105 B) reads `this` in EAX, validates the 20-byte
// request against the 0x9F0038 device table and calls sub_564154; its result
// depends on the stack-built request (not in the dumps).  byte_9EF370 is 1 in
// all seven dumps, so the non--10 path is the observed one.

pub fn r603af_54b2d0(gate_9ef370: u8, callee_result: i32) -> i32 {
    if gate_9ef370 != 0 {
        callee_result
    } else {
        -10
    }
}

// ===========================================================================
// sub_42E8A0 — six-entry table getter
// ===========================================================================
//
// 0x42E8A0 (23 B):
//   push ebp; mov ebp,esp; sub esp,4
//   mov [ebp-4],eax
//   mov eax,[ebp-4]
//   mov eax,[eax*4 + 0x5CF348]
//   mov esp,ebp; pop ebp; ret
//
// The table is six dwords: 0x5CF348..0x5CF35F, followed by dword_5CF360.
// Callers in sub_42E360 use the immediates 4 and 5; all six entries are 0 in
// all seven dumps.

pub const R603AF_42E8A0_TABLE_LEN: usize = 6;

pub fn r603af_42e8a0(table: &[u32; R603AF_42E8A0_TABLE_LEN], a1: usize) -> u32 {
    table[a1]
}

// ===========================================================================
// sub_505380 — renderer mode predicate
// ===========================================================================
//
// 0x505380 (23 B):
//   push ebp; mov ebp,esp
//   cmp dword [0x828798],4; jne no
//   mov eax,1; pop ebp; ret
// no: xor eax,eax; pop ebp; ret

pub fn r603af_505380(value_828798: u32) -> bool {
    value_828798 == 4
}

// ===========================================================================
// sub_54D970 — seek then report file position
// ===========================================================================
//
// 0x54D970 (23 B):
//   push ecx; mov ecx,eax             ; save a1
//   call 0x5677A0                     ; (EAX=a1, EDX=a2) -> result
//   test eax,eax; jne nonzero
//   pop ecx; ret                      ; return 0
// nonzero:
//   mov eax,ecx                       ; second call also gets a1 (not a2)
//   call 0x567870
//   pop ecx; ret
//
// sub_5677A0 (201 B) seeks in a 64-entry file table at dword_5C6244:
//   ~a1 = slot; reject if a1>=0, ~a1>=dword_5C6240, byte[slot]==0;
//   clamp a2 to [0, dword[slot+0x1c]], write +0x18, and if dword[slot+0x14]==0
//   call SetFilePointer(handle, +0x18, NULL, FILE_BEGIN) and return 1
//   (the +0x14!=0 path returns an uninitialised local; never observed).
// sub_567870 (0x567870) re-reads the position with SetFilePointer(..., 0, 1)
// and returns dword[slot+0x18] (or 0 when invalid).
//
// Dump state: dword_5C6240=64; dword_5C6244 points at a mapped 2048-byte
// table with exactly one active slot (index 0); its +0x14 is 0 and the size
// is dword[slot0+0x1c].  The call site at 0x512E40 calls sub_54D640 with the
// all-zero path buffer 0x852538; the alt-provider globals are zero, so the
// open fails, *a2=0 and sub_54D970(0, 0x28eac) returns 0 without the second
// call.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct R603afFileSlot {
    /// byte +0x00: in-use flag
    pub in_use: u8,
    /// byte +0x01: critical-section table index
    pub crit_index: u8,
    /// dword +0x04: HANDLE
    pub handle: u32,
    /// dword +0x08
    pub flags_8: u32,
    /// dword +0x0c
    pub size_hint_c: u32,
    /// dword +0x14: mapped-view cache pointer (0 in all seven dumps)
    pub cache_ptr_14: u32,
    /// dword +0x18: current file position
    pub position_18: i32,
    /// dword +0x1c: file size (clamp for the seek)
    pub size_1c: u32,
}

impl R603afFileSlot {
    pub const fn inactive() -> Self {
        Self {
            in_use: 0,
            crit_index: 0,
            handle: 0,
            flags_8: 0,
            size_hint_c: 0,
            cache_ptr_14: 0,
            position_18: 0,
            size_1c: 0,
        }
    }
}

/// `sub_5677A0`: `Some(new_position)` when the function returns nonzero
/// (1), `None` when it returns 0.  The `cache_ptr_14 != 0` branch returns an
/// uninitialised local in retail and is not observed in any dump (all 0).
pub fn r603af_5677a0_seek(a1: i32, a2: i32, slots: &[R603afFileSlot]) -> Option<u32> {
    if a1 >= 0 {
        return None;
    }
    let idx = !a1;
    if idx < 0 || idx as usize >= slots.len() {
        return None;
    }
    let s = &slots[idx as usize];
    if s.in_use == 0 || s.cache_ptr_14 != 0 {
        return None;
    }
    let mut pos = a2;
    let size = s.size_1c as i32;
    if pos > size {
        pos = size;
    }
    if pos < 0 {
        pos = 0;
    }
    Some(pos as u32)
}

/// `sub_54D970`: `sub_5677A0(a1,a2)`; on success returns `sub_567870(a1)`
/// which is the new file position (clamped `a2`).
pub fn r603af_54d970(a1: i32, a2: i32, slots: &[R603afFileSlot]) -> i32 {
    match r603af_5677a0_seek(a1, a2, slots) {
        None => 0,
        Some(pos) => pos as i32,
    }
}

// ===========================================================================
// sub_5121A0 — constant-one getter
// ===========================================================================
//
// 0x5121A0 (21 B):
//   push ebp; mov ebp,esp; sub esp,4
//   mov [ebp-4],eax
//   mov eax,[ebp-4]
//   mov eax,1
//   mov esp,ebp; pop ebp; ret
//
// No memory load, no branch: always 1.

pub fn r603af_5121a0() -> i32 {
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slots_from_dump(d: usize) -> [R603af54aff0Slot; 32] {
        let mut slots = [R603af54aff0Slot {
            key: 0,
            enabled: 0,
            group: 0,
        }; 32];
        for (i, s) in slots.iter_mut().enumerate() {
            s.key = R603AF_54AFF0_KEYS[d][i];
            s.enabled = R603AF_54AFF0_ENABLED[d][i];
            s.group = R603AF_54AFF0_GROUP[d][i];
        }
        slots
    }

    fn file_slots_from_dump(d: usize) -> Vec<R603afFileSlot> {
        let mut slots = vec![R603afFileSlot::inactive(); R603AF_DWORD_5C6240[d] as usize];
        slots[0] = R603afFileSlot {
            in_use: R603AF_SLOT0_IN_USE[d],
            crit_index: R603AF_SLOT0_CRIT[d],
            handle: R603AF_SLOT0_HANDLE[d],
            flags_8: R603AF_SLOT0_FLAGS8[d],
            size_hint_c: R603AF_SLOT0_SIZE_HINT_C[d],
            cache_ptr_14: R603AF_SLOT0_CACHE_PTR_14[d],
            position_18: R603AF_SLOT0_POSITION_18[d],
            size_1c: R603AF_SLOT0_SIZE_1C[d],
        };
        slots
    }

    #[test]
    fn r603af_code_hashes_pin_the_same_eight_bodies_in_all_seven_dumps() {
        assert_eq!(R603AF_SUB_54CE60_EA, 0x0054_CE60);
        assert_eq!(R603AF_SUB_54AFF0_EA, 0x0054_AFF0);
        assert_eq!(R603AF_SUB_551790_EA, 0x0055_1790);
        assert_eq!(R603AF_SUB_54B2D0_EA, 0x0054_B2D0);
        assert_eq!(R603AF_SUB_42E8A0_EA, 0x0042_E8A0);
        assert_eq!(R603AF_SUB_505380_EA, 0x0050_5380);
        assert_eq!(R603AF_SUB_54D970_EA, 0x0054_D970);
        assert_eq!(R603AF_SUB_5121A0_EA, 0x0051_21A0);

        assert_eq!(R603AF_SUB_54CE60_SIZE, 29);
        assert_eq!(R603AF_SUB_54AFF0_SIZE, 27);
        assert_eq!(R603AF_SUB_551790_SIZE, 27);
        assert_eq!(R603AF_SUB_54B2D0_SIZE, 25);
        assert_eq!(R603AF_SUB_42E8A0_SIZE, 23);
        assert_eq!(R603AF_SUB_505380_SIZE, 23);
        assert_eq!(R603AF_SUB_54D970_SIZE, 23);
        assert_eq!(R603AF_SUB_5121A0_SIZE, 21);

        assert_eq!(
            r603af_fnv1a64(&R603AF_SUB_54CE60_CODE),
            R603AF_SUB_54CE60_FNV1A64
        );
        assert_eq!(
            r603af_fnv1a64(&R603AF_SUB_54AFF0_CODE),
            R603AF_SUB_54AFF0_FNV1A64
        );
        assert_eq!(
            r603af_fnv1a64(&R603AF_SUB_551790_CODE),
            R603AF_SUB_551790_FNV1A64
        );
        assert_eq!(
            r603af_fnv1a64(&R603AF_SUB_54B2D0_CODE),
            R603AF_SUB_54B2D0_FNV1A64
        );
        assert_eq!(
            r603af_fnv1a64(&R603AF_SUB_42E8A0_CODE),
            R603AF_SUB_42E8A0_FNV1A64
        );
        assert_eq!(
            r603af_fnv1a64(&R603AF_SUB_505380_CODE),
            R603AF_SUB_505380_FNV1A64
        );
        assert_eq!(
            r603af_fnv1a64(&R603AF_SUB_54D970_CODE),
            R603AF_SUB_54D970_FNV1A64
        );
        assert_eq!(
            r603af_fnv1a64(&R603AF_SUB_5121A0_CODE),
            R603AF_SUB_5121A0_FNV1A64
        );

        // SHA-256 strings are produced by the Python collector from the same
        // seven dumps (collect_observations_af.py).  All are 64 hex chars.
        for s in [
            R603AF_SUB_54CE60_SHA256,
            R603AF_SUB_54AFF0_SHA256,
            R603AF_SUB_551790_SHA256,
            R603AF_SUB_54B2D0_SHA256,
            R603AF_SUB_42E8A0_SHA256,
            R603AF_SUB_505380_SHA256,
            R603AF_SUB_54D970_SHA256,
            R603AF_SUB_5121A0_SHA256,
        ] {
            assert_eq!(s.len(), 64);
            assert!(s.bytes().all(|b| b.is_ascii_hexdigit()));
        }

        // Structural opcodes that carry the semantics below.
        assert!(R603AF_SUB_54CE60_CODE
            .windows(7)
            .any(|w| w == [0x2E, 0xFF, 0x15, 0xC4, 0xF4, 0x58, 0x00]));
        assert!(R603AF_SUB_551790_CODE
            .windows(7)
            .any(|w| w == [0x2E, 0xFF, 0x15, 0xE8, 0xF4, 0x58, 0x00]));
        assert!(R603AF_SUB_54AFF0_CODE
            .windows(3)
            .any(|w| w == [0x83, 0xC2, 0x64]));
        assert!(R603AF_SUB_54AFF0_CODE
            .windows(6)
            .any(|w| w == [0x81, 0xFA, 0x80, 0x0C, 0x00, 0x00]));
        assert!(R603AF_SUB_54B2D0_CODE
            .windows(7)
            .any(|w| w == [0x80, 0x3D, 0x70, 0xF3, 0x9E, 0x00, 0x00]));
        assert!(R603AF_SUB_42E8A0_CODE
            .windows(7)
            .any(|w| w == [0x8B, 0x04, 0x85, 0x48, 0xF3, 0x5C, 0x00]));
        assert!(R603AF_SUB_505380_CODE
            .windows(7)
            .any(|w| w == [0x83, 0x3D, 0x98, 0x87, 0x82, 0x00, 0x04]));
        assert!(R603AF_SUB_54D970_CODE
            .windows(7)
            .any(|w| w == [0x89, 0xC1, 0xE8, 0x28, 0x9E, 0x01, 0x00]));
        assert!(R603AF_SUB_54D970_CODE
            .windows(7)
            .any(|w| w == [0x89, 0xC8, 0xE8, 0xEB, 0x9E, 0x01, 0x00]));
        assert!(R603AF_SUB_5121A0_CODE
            .windows(5)
            .any(|w| w == [0xB8, 0x01, 0x00, 0x00, 0x00]));
    }

    #[test]
    fn r603af_54ce60_dump_iat_and_strings_and_errno_mapping() {
        for d in 0..7 {
            let iat = R603AF_IAT_CREATE_DIRECTORY[d];
            let base = R603AF_KERNEL32_BASE[d];
            assert!(iat >= base && iat < base.wrapping_add(R603AF_KERNEL32_SIZE[d]));
            assert_eq!(R603AF_DWORD_7C4CE4[d], 0);
            assert_eq!(R603AF_FMT_C02D.as_slice(), b"c:\\%02d".as_slice());
            assert_eq!(R603AF_FMT_T02X.as_slice(), b"c:\\T%02x".as_slice());
            assert_eq!(
                R603AF_TROPHY_CDB.as_slice(),
                b"SaveData\\DB\\Trophy.CDB".as_slice()
            );
            for e in [0i32, 2, 13, 22] {
                assert_eq!(r603af_54ce60(true, e), 0);
                assert_eq!(r603af_54ce60(false, e), e);
            }
        }
        // Five dumps share KERNEL32 base 0x76180000, dialog/pause 0x76710000.
        assert_eq!(R603AF_KERNEL32_BASE[0], 0x7618_0000);
        assert_eq!(R603AF_KERNEL32_BASE[5], 0x7671_0000);
        assert_eq!(R603AF_KERNEL32_BASE[6], 0x7671_0000);
        // IAT values are distinct from DeleteFileA's slot value.
        assert_ne!(R603AF_IAT_CREATE_DIRECTORY[0], R603AF_IAT_DELETE_FILE[0]);
        assert_eq!(
            R603AF_IAT_DELETE_FILE[0].wrapping_sub(R603AF_IAT_CREATE_DIRECTORY[0]),
            0x60
        );
    }

    #[test]
    fn r603af_551790_dump_iat_thunk_and_errno_mapping() {
        assert_eq!(R603AF_THUNK_54D430, [0xE9, 0x5B, 0x43, 0x00, 0x00]);
        // rel32 at 0x54D430+1: target = 0x54D430 + 5 + 0x435B = 0x551790.
        let rel = i32::from_le_bytes([
            R603AF_THUNK_54D430[1],
            R603AF_THUNK_54D430[2],
            R603AF_THUNK_54D430[3],
            R603AF_THUNK_54D430[4],
        ]);
        assert_eq!(0x0054_D430i32 + 5 + rel, 0x0055_1790);
        assert_eq!(R603AF_EXT_596368, *b"rp4");
        assert_eq!(R603AF_EXT_59636C, *b"gst");
        assert_eq!(R603AF_EXT_596370, *b"kot");
        assert_eq!(R603AF_EXT_596374, *b"trn");
        for d in 0..7 {
            let iat = R603AF_IAT_DELETE_FILE[d];
            let base = R603AF_KERNEL32_BASE[d];
            assert!(iat >= base && iat < base.wrapping_add(R603AF_KERNEL32_SIZE[d]));
            assert_eq!(R603AF_DWORD_7273A0[d], 0);
            for e in [0i32, 5, 13, 22] {
                assert_eq!(r603af_551790(true, e), 0);
                assert_eq!(r603af_551790(false, e), e);
            }
        }
    }

    #[test]
    fn r603af_54aff0_dump_sweep_predicts_five_zero_and_two_minus_eight() {
        for d in 0..7 {
            assert_eq!(R603AF_GATE_9EF370[d], 1);
            assert!(R603AF_54AFF0_GROUP[d].iter().all(|&g| g == 0));
            let slots = slots_from_dump(d);

            // All non-zero keys hash to their own slot index; dialog's
            // zero-filled tail (17..31) and pause are the -8 cases.
            let mut seen = Vec::new();
            let mut zeros = 0u32;
            let last = r603af_54aff0(&slots, |key, arg2| {
                seen.push((key, arg2));
                let r = r603af_54b010(R603AF_GATE_9EF370[d], &slots, key as i32);
                if r == 0 {
                    zeros += 1;
                }
                r
            });
            assert_eq!(seen.len(), 32);
            assert_eq!(seen[0], (R603AF_54AFF0_KEYS[d][0], 100));
            assert_eq!(seen[1], (R603AF_54AFF0_KEYS[d][1], 200));
            assert_eq!(seen[31], (R603AF_54AFF0_KEYS[d][31], 3200));
            assert_eq!(zeros, R603AF_54AFF0_PREDICTED_ZERO_CALLS[d]);
            assert_eq!(last, R603AF_54AFF0_PREDICTED_FINAL[d]);
            assert_eq!(
                R603AF_54AFF0_KEYS[d]
                    .iter()
                    .enumerate()
                    .filter(|(i, &k)| (k & 0x1F) == *i as u32)
                    .count() as u32,
                R603AF_54AFF0_SELF_INDEX_OK[d]
            );
        }
        // Dialog (d=5) and pause (d=6) end on a non-resolving key -> -8.
        assert_eq!(R603AF_54AFF0_PREDICTED_FINAL, [0, 0, 0, 0, 0, -8, -8]);
        assert_eq!(R603AF_54AFF0_PREDICTED_ZERO_CALLS, [10, 9, 9, 8, 8, 2, 2]);
        // Gate disabled is -10 (synthetic, not observed: all gate bytes are 1).
        let slots = slots_from_dump(0);
        assert_eq!(
            r603af_54b010(0, &slots, R603AF_54AFF0_KEYS[0][0] as i32),
            -10
        );
    }

    #[test]
    fn r603af_54b2d0_dump_gate_enabled_and_request_counter() {
        for d in 0..7 {
            assert_eq!(R603AF_GATE_9EF370[d], 1);
            assert_eq!(R603AF_DWORD_5AEBF4[d], 1);
            assert!(R603AF_DWORD_5CF090[d] > 0);
            for callee in [0i32, -8, 5] {
                assert_eq!(r603af_54b2d0(R603AF_GATE_9EF370[d], callee), callee);
            }
        }
        assert_eq!(R603AF_DWORD_5CF090, [43, 41, 41, 42, 41, 16, 40]);
        assert_eq!(r603af_54b2d0(0, 5), -10);
        assert_eq!(r603af_54b2d0(0, -8), -10);
    }

    #[test]
    fn r603af_42e8a0_dump_table_is_zero_for_all_six_slots() {
        for d in 0..7 {
            assert_eq!(R603AF_5CF348[d], [0u32; 6]);
            assert_eq!(R603AF_5CF360[d], [0u32; 6]);
            assert_eq!(R603AF_5CF378[d], [0u32; 6]);
            let table = R603AF_5CF348[d];
            for i in 0..R603AF_42E8A0_TABLE_LEN {
                assert_eq!(r603af_42e8a0(&table, i), 0);
            }
            // sub_42E360's two immediate indices (mov eax,4 / mov eax,5).
            assert_eq!(r603af_42e8a0(&table, 4), 0);
            assert_eq!(r603af_42e8a0(&table, 5), 0);
        }
        let synthetic = [10u32, 20, 30, 40, 50, 60];
        assert_eq!(r603af_42e8a0(&synthetic, 1), 20);
        assert_eq!(r603af_42e8a0(&synthetic, 4), 50);
        assert_eq!(r603af_42e8a0(&synthetic, 5), 60);
    }

    #[test]
    fn r603af_505380_dump_predicate_false_and_caller_globals() {
        for d in 0..7 {
            assert_eq!(R603AF_828798[d], 0);
            assert!(!r603af_505380(R603AF_828798[d]));
            // sub_541920 stores its return value in dword_8B0F9C.
            assert_eq!(u32::from(r603af_505380(R603AF_828798[d])), R603AF_8B0F9C[d]);
            assert_eq!(R603AF_8B0F9C[d], 0);
            assert_eq!(R603AF_825DB4[d], 0);
            // sub_49EC60 would set dword_5B846C=24 on true; it stays 41.
            assert_eq!(R603AF_5B846C[d], 0x29);
            assert!(R603AF_5C3758[d] >= 1);
        }
        assert!(r603af_505380(4));
        for v in [0u32, 1, 2, 3, 5, 0xFFFF_FFFF] {
            assert!(!r603af_505380(v));
        }
        assert_eq!(R603AF_5C3758, [1, 1, 1, 1, 1, 2, 3]);
    }

    #[test]
    fn r603af_54d970_dump_handle_table_and_seek_paths() {
        for d in 0..7 {
            assert_eq!(R603AF_DWORD_5C6240[d], 64);
            assert_eq!(R603AF_ACTIVE_COUNT[d], 1);
            assert_eq!(R603AF_SLOT0_IN_USE[d], 1);
            assert_eq!(R603AF_SLOT0_CRIT[d], 4);
            assert_eq!(R603AF_SLOT0_CACHE_PTR_14[d], 0);
            assert_eq!(R603AF_5C4308[d], 0);
            assert_eq!(R603AF_BYTE_5C4284[d], 0);
            assert_eq!(R603AF_5C430C[d], 0);
            assert_eq!(R603AF_5C4310[d], 0);
            assert_eq!(R603AF_5C4304[d], 0);
            assert!(R603AF_ZERO_852538_16[d]);

            let slots = file_slots_from_dump(d);
            assert_eq!(slots.len(), 64);
            assert_eq!(slots.iter().filter(|s| s.in_use != 0).count(), 1);

            // 0x512E40: sub_54D640(&v11,&v10) leaves v10=0 (path buffer
            // 0x852538 is empty, provider globals are 0) -> a1=0, a2=0x28eac.
            // sub_5677A0 rejects a1>=0, so sub_54D970 returns 0.
            assert_eq!(r603af_54d970(0, 0x28EAC, &slots), 0);
            assert_eq!(r603af_5677a0_seek(0, 0x28EAC, &slots), None);

            // The only active slot is index 0, selected by a1 = ~0 = -1.
            let size = R603AF_SLOT0_SIZE_1C[d] as i32;
            assert_eq!(r603af_54d970(-1, 16, &slots), 16);
            assert_eq!(r603af_54d970(-1, 0x28EAC, &slots), 0x28EAC);
            assert_eq!(r603af_54d970(-1, size + 100, &slots), size);
            assert_eq!(r603af_54d970(-1, -5, &slots), 0);
            assert_eq!(r603af_54d970(-2, 16, &slots), 0);
            assert_eq!(r603af_5677a0_seek(-1, 16, &slots), Some(16));
            assert!(R603AF_SLOT0_SIZE_1C[d] > 0x28EAC);
        }
        assert_eq!(R603AF_DWORD_5C6240, [64; 7]);
        assert_eq!(R603AF_ACTIVE_COUNT, [1; 7]);
        assert_eq!(
            R603AF_SLOT0_POSITION_18,
            [425984, 409600, 409600, 516096, 516096, 614400, 442368]
        );
        assert_eq!(
            R603AF_SLOT0_SIZE_1C,
            [3067124, 3685088, 4316836, 3968068, 4663684, 4044236, 3685088]
        );
    }

    #[test]
    fn r603af_5121a0_dump_constant_one_and_call_sites() {
        assert_eq!(R603AF_5121A0_CALL_SITE_COUNT, 9);
        assert_eq!(r603af_5121a0(), 1);
        // No input, no branch: the dump bytes load 1 immediately before the
        // epilogue (mov eax,1 at 0x5121AC).
        assert_eq!(
            &R603AF_SUB_5121A0_CODE[0x0C..0x11],
            &[0xB8, 0x01, 0x00, 0x00, 0x00]
        );
        assert_eq!(&R603AF_SUB_5121A0_CODE[0x11..], &[0x89, 0xEC, 0x5D, 0xC3]);
        for d in 0..7 {
            assert_eq!(R603AF_8290AC[d], 0);
            assert_eq!(R603AF_8290C0[d], 0);
            assert_eq!(R603AF_8290C8[d], 0);
        }
    }
}
