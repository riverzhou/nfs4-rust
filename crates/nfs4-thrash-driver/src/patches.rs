//! Retail vulkana.dll's exe-side patches (THRASH_about -> sub_1001D960).
//!
//! With `[Display] Widescreen=1` retail copies three 4:3 filters in nfs4.exe
//! out of the way and NOPs the VRAM resolution limit so 16:9 / 4K modes are
//! offered in the Screen Size menu:
//!   0x51A4AF  menu dropdown 4:3 check: jz target -> jmp target + nop
//!   0x51A677  mode lookup 4:3 check:   jz target -> jmp target + nop
//!   0x51A4DA  VRAM resolution limit:   jg target -> six nops
//!
//! The retail driver also clears the Z-buffer/headlights disabled bits and
//! installs config-mode tie-breakers; those patches are tracked separately.

#![cfg(all(windows, target_arch = "x86"))]

use std::sync::OnceLock;

const IMAGE_BASE: usize = 0x0040_0000;

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> isize;
    fn GetCurrentProcess() -> isize;
    fn VirtualProtect(addr: *mut u8, size: usize, new: u32, old: *mut u32) -> i32;
    fn FlushInstructionCache(process: isize, addr: *const u8, size: usize) -> i32;
    fn GetTickCount() -> u32;
    fn Sleep(ms: u32);
    fn EnterCriticalSection(cs: *mut core::ffi::c_void);
    fn LeaveCriticalSection(cs: *mut core::ffi::c_void);
}

fn game_base() -> usize {
    static BASE: OnceLock<usize> = OnceLock::new();
    *BASE.get_or_init(|| unsafe {
        let name: Vec<u16> = "nfs4.exe\0".encode_utf16().collect();
        let h = GetModuleHandleW(name.as_ptr());
        if h == 0 {
            0
        } else {
            h as usize
        }
    })
}

/// True only inside nfs4.exe (module base resolved).  Host ABI smoke tests
/// and CPU-only callers must not touch game memory/hooks.
pub fn game_loaded() -> bool {
    game_base() != 0
}

/// Raw game-heap reads/writes (camera object slots etc); guarded so host/CPU
/// runs without nfs4.exe never dereference invalid addresses.
pub fn game_read_u32_addr(addr: usize) -> Option<u32> {
    if !game_loaded() || addr < 0x10000 {
        return None;
    }
    Some(unsafe { std::ptr::read_unaligned(addr as *const u32) })
}

pub fn game_write_u32_addr(addr: usize, value: u32) -> bool {
    if !game_loaded() || addr < 0x10000 {
        return false;
    }
    unsafe {
        std::ptr::write_unaligned(addr as *mut u32, value);
    }
    true
}

/// Expose the loaded nfs4.exe base to the HUD hook installer.
pub fn game_module_base() -> usize {
    game_base()
}

unsafe fn patch(name: &str, va: usize, expected: &[u8], bytes: &[u8]) -> bool {
    if game_base() == 0 {
        return false;
    }
    let addr = (game_base() + va - IMAGE_BASE) as *mut u8;
    let current = std::slice::from_raw_parts(addr, expected.len());
    if current == bytes {
        crate::log_line(format!("retail-patch: {name} already active"));
        return true;
    }
    if current != expected {
        crate::log_line(format!(
            "retail-patch: {name} unexpected bytes {:02x?}",
            current
        ));
        return false;
    }
    let mut old = 0u32;
    if VirtualProtect(addr, bytes.len(), 0x40, &mut old) == 0 {
        crate::log_line(format!("retail-patch: {name} VirtualProtect failed"));
        return false;
    }
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), addr, bytes.len());
    FlushInstructionCache(GetCurrentProcess(), addr, bytes.len());
    let mut ignored = 0u32;
    let _ = VirtualProtect(addr, bytes.len(), old, &mut ignored);
    crate::log_line(format!("retail-patch: {name} at {addr:p}"));
    true
}

pub fn apply_skip_render_bypass() {
    if game_base() == 0 {
        return;
    }
    unsafe {
        // Retail 0x1001B4A0 (UncappedFPS!=0): 0x51C9B4
        //   3B 35 34 3B 85 00 7D 12  cmp esi,[0x853B34]; jge loc_51C9CE
        // -> E9 15 00 00 00 90 90 90 jmp loc_51C9CE (skip dword_853B7C=1)
        patch(
            "bypass skip-render limiter",
            0x51C9B4,
            &[0x3B, 0x35, 0x34, 0x3B, 0x85, 0x00, 0x7D, 0x12],
            &[0xE9, 0x15, 0x00, 0x00, 0x00, 0x90, 0x90, 0x90],
        );
    }
}

pub fn apply_widescreen() {
    if game_base() == 0 {
        return;
    }
    unsafe {
        // 0x51A4AF: 0F 84 05 FF FF FF (jz 51A3BA) -> E9 06 FF FF FF 90 (jmp 51A3BA)
        patch(
            "menu dropdown 4:3 aspect check",
            0x51A4AF,
            &[0x0F, 0x84, 0x05, 0xFF, 0xFF, 0xFF],
            &[0xE9, 0x06, 0xFF, 0xFF, 0xFF, 0x90],
        );
        // 0x51A677: 0F 84 F6 FE FF FF (jz 51A573) -> E9 F7 FE FF FF 90 (jmp 51A573)
        patch(
            "mode lookup 4:3 aspect check",
            0x51A677,
            &[0x0F, 0x84, 0xF6, 0xFE, 0xFF, 0xFF],
            &[0xE9, 0xF7, 0xFE, 0xFF, 0xFF, 0x90],
        );
        // 0x51A4DA: 0F 8F 08 FF FF FF (jg 51A3E8) -> six nops
        patch(
            "VRAM resolution limit",
            0x51A4DA,
            &[0x0F, 0x8F, 0x08, 0xFF, 0xFF, 0xFF],
            &[0x90, 0x90, 0x90, 0x90, 0x90, 0x90],
        );
    }
}

/// Retail sub_1001D960 unconditionally clears the Z-buffer/headlights graphics
/// disabled-bit checks (5 seven-byte template patches from vulkana.dll).
pub fn apply_graphics_bits() {
    if game_base() == 0 {
        return;
    }
    unsafe {
        let expected = [0x83, 0x3D, 0xCC, 0x87, 0x82, 0x00, 0x00];
        let jump7 = [0xEB, 0x07, 0x90, 0x90, 0x90, 0x90, 0x90];
        let jump10 = [0xEB, 0x10, 0x90, 0x90, 0x90, 0x90, 0x90];
        patch(
            "clear Z Buffer graphics disabled bit",
            0x496364,
            &expected,
            &jump7,
        );
        patch(
            "clear Headlights graphics disabled bit",
            0x49638D,
            &expected,
            &jump7,
        );
        patch(
            "clear Headlights child disabled bit",
            0x4963CA,
            &expected,
            &jump10,
        );
        patch(
            "clear Z Buffer disabled bit after refresh",
            0x487AB2,
            &expected,
            &jump10,
        );
        patch(
            "clear Headlights disabled bit after refresh",
            0x487AD1,
            &expected,
            &jump10,
        );
    }
}

/// Retail sub_1001B430: neutralise the two Perspective availability callbacks
/// (4-byte `or byte ptr [eax+8], imm8` -> NOPs; templates in vulkana.dll at
/// 0x10078F40/0x10078F88 -> 0x10078F84).  The separate 0x1001B3C0
/// Perspective/Lens-Flare unlock hook is ported as apply_perspective_unlock().
pub fn apply_perspective_availability() {
    if game_base() == 0 {
        return;
    }
    unsafe {
        patch(
            "GRAPH_PERSP availability callback",
            0x487645,
            &[0x80, 0x48, 0x08, 0x01],
            &[0x90, 0x90, 0x90, 0x90],
        );
        patch(
            "GRAPH_PERSP_CASCADE availability callback",
            0x487665,
            &[0x80, 0x48, 0x08, 0x80],
            &[0x90, 0x90, 0x90, 0x90],
        );
    }
}

/// Retail sub_1001B3C0 (called from about and 0x1001B4A0): replace the
/// 6-byte instruction sequence at 0x4962E1 with a call to this stub.  The
/// stub clears the disabled bit on the game's Perspective and
/// Perspective-Cascade option objects, then executes the overwritten
/// `cmp dword ptr [0x8287D4], 0` and jumps back to 0x4962EC.
/// Emit the Perspective/Lens-Flare unlock hook trampoline (retail
/// `0x1001B3C0`).  It runs at game site 0x4962E1, looks up the two options via
/// `0x47EE80(menu, "GRAPH_PERSP" / "GRAPH_PERSP_CASCADE")` using the game's
/// EAX/EDX usercall registers, clears bit 0 of their `+8` flags, then
/// executes the overwritten `cmp dword ptr [0x8287D4], 0` and jumps back.
fn perspective_unlock_stub() -> Option<usize> {
    static STUB: OnceLock<usize> = OnceLock::new();
    let addr = *STUB.get_or_init(|| {
        crate::x86code::alloc_code(|_base| {
            let mut c: Vec<u8> = Vec::with_capacity(96);
            c.extend_from_slice(&[0x51, 0x52, 0x50, 0x56, 0x57]); // push ecx,edx,eax,esi,edi
            for option in [0x597549u32, 0x597555] {
                c.extend_from_slice(&[0x8B, 0x45, 0xF8]); // mov eax,[ebp-8]
                c.extend_from_slice(&[0xBA]); // mov edx, option-name
                c.extend_from_slice(&option.to_le_bytes());
                c.extend_from_slice(&[0xB9]); // mov ecx, 0x47EE80 (find menu option)
                c.extend_from_slice(&0x47EE80u32.to_le_bytes());
                c.extend_from_slice(&[0xFF, 0xD1]); // call ecx
                c.extend_from_slice(&[0x85, 0xC0]); // test eax,eax
                c.extend_from_slice(&[0x74, 0x04]); // jz skip the flag clear
                c.extend_from_slice(&[0x80, 0x60, 0x08, 0xFE]); // and byte ptr [eax+8],0xFE
            }
            c.extend_from_slice(&[0x5F, 0x5E, 0x58, 0x5A, 0x59]); // pop edi,esi,eax,edx,ecx
            c.extend_from_slice(&[0x83, 0x3D]); // cmp dword ptr [0x8287D4], 0
            c.extend_from_slice(&0x0082_87D4u32.to_le_bytes());
            c.push(0x00);
            c.push(0x68); // push 0x4962EC
            c.extend_from_slice(&0x0049_62ECu32.to_le_bytes());
            c.push(0xC3); // ret
            c
        })
        .unwrap_or(0)
    });
    (addr != 0).then_some(addr)
}

/// Install the Perspective/Lens-Flare option unlock hook (retail 0x1001B3C0).
pub fn apply_perspective_unlock() {
    if game_base() == 0 {
        return;
    }
    unsafe {
        let expected = [0x80u8, 0x48, 0x08, 0x01, 0x83, 0x3D];
        let target = (game_base() + 0x4962E1 - IMAGE_BASE) as *mut u8;
        let cur = std::slice::from_raw_parts(target, 6);
        let Some(hook) = perspective_unlock_stub() else {
            crate::log_line("retail-patch: Perspective/Lens Flare unlock skipped (no trampoline).");
            return;
        };
        let rel = hook as isize - (target as usize as isize + 5);
        let mut bytes = [0u8; 6];
        // Retail 0x1001B3C0 writes E9 (jmp rel32) + NOP (v1=-23, v3=-112).
        bytes[0] = 0xE9;
        bytes[1..5].copy_from_slice(&(rel as i32).to_le_bytes());
        bytes[5] = 0x90;
        if cur == expected || cur == bytes {
            patch("Perspective/Lens Flare unlock", 0x4962E1, &expected, &bytes);
        } else {
            crate::log_line(format!(
                "retail-patch: Perspective/Lens Flare unlock skipped (unexpected bytes {:02x?})",
                cur
            ));
        }
    }
}

/// Read a game global by absolute VA (relative to nfs4.exe image base 0x400000).
/// Retail 0x10017AC0 reads `MEMORY[0x7C3D54]` (triple-buffer option) and
/// 0x100179D0 reads `MEMORY[0x7C3D58]` (perspective config) directly.
pub fn game_global_u32(va: usize) -> Option<u32> {
    let base = game_base();
    if base == 0 {
        return None;
    }
    Some(unsafe { read_u32(base + va - IMAGE_BASE) })
}

/// Retail 0x1001EF50 (THRASH_init) sets MEMORY[0x8287D4] = 1 before applying
/// the widescreen/perspective patches.  The game's 0x496260 options setup
/// tests this global for the fog option; mirror it during our about/init path.
pub fn set_game_fog_support() {
    game_set_u32(0x8287D4, 1);
}

/// Write a game global by absolute VA (used by THRASH_setvideomode to mirror
/// retail sub_1001EE60's resolution persistence state).
pub fn game_set_u32(va: usize, value: u32) {
    let base = game_base();
    if base == 0 {
        return;
    }
    unsafe {
        *((base + va - IMAGE_BASE) as *mut u32) = value;
    }
}

/// Write a game word in a potentially read-only page (HUD constants such as
/// 0x599953/0x5998CB/0x59F8D6 use VirtualProtect in the retail driver).
pub fn game_set_u32_protected(va: usize, value: u32) -> bool {
    let base = game_base();
    if base == 0 {
        return false;
    }
    unsafe {
        let addr = (base + va - IMAGE_BASE) as *mut u8;
        let mut old = 0u32;
        if VirtualProtect(addr, 4, 0x40, &mut old) == 0 {
            return false;
        }
        *(addr as *mut u32) = value;
        let mut ignored = 0u32;
        let _ = VirtualProtect(addr, 4, old, &mut ignored);
    }
    true
}

// ---------------------------------------------------------------------------
// Resolution restore tie-breaker (retail 0x1001D960 -> sub_10001510)
//
// Retail hooks three `call 0x51A530` sites (0x4C2617, 0x4C2BB5, 0x5049A5)
// with a wrapper that calls the original game lookup (EAX/EDX arguments),
// then calls sub_10001420(result, saved_eax, saved_edx) to restore the saved
// mode index when the saved width/bpp still match the mode table.
// ---------------------------------------------------------------------------

extern "C" fn resolution_tiebreak(a1: u32, a2: u32, a3: u32) -> u32 {
    unsafe {
        let base = game_base() - IMAGE_BASE;
        if read_u32(base + 0x7C3D24) != a2 || read_u32(base + 0x7C3D28) != a3 {
            return a1;
        }
        let index = read_u32(base + 0x7C3D20);
        if index > 0x2B {
            return a1;
        }
        let v3 = index + 1;
        let d = &*crate::descriptor();
        if v3 < d.mode_count {
            let m = &*(d.modes as *const crate::Mode).add(v3 as usize);
            if m.width == a2 && m.bits == a3 {
                return v3;
            }
        }
        a1
    }
}

/// Emit the resolution lookup wrapper (retail `sub_10001510`): call the
/// game's `0x51A530` with its EAX/EDX arguments, then call our
/// `resolution_tiebreak(result, saved_eax, saved_edx)` and return its value.
fn resolution_tiebreak_stub() -> Option<usize> {
    static STUB: OnceLock<usize> = OnceLock::new();
    let addr = *STUB.get_or_init(|| {
        crate::x86code::alloc_code(|base| {
            let mut c: Vec<u8> = Vec::with_capacity(48);
            c.extend_from_slice(&[0x52, 0x50]); // push edx ; push eax
            c.extend_from_slice(&[0xB9]); // mov ecx, 0x51A530
            c.extend_from_slice(&0x0051_A530u32.to_le_bytes());
            c.extend_from_slice(&[0xFF, 0xD1]); // call ecx
            c.push(0x50); // push eax (result)
            for _ in 0..3 {
                c.extend_from_slice(&[0xFF, 0x74, 0x24, 0x08]); // push dword ptr [esp+8]
            }
            crate::x86code::call_rel32(&mut c, base, resolution_tiebreak as *const () as usize);
            c.extend_from_slice(&[0x83, 0xC4, 0x0C]); // add esp,12
            c.extend_from_slice(&[0x83, 0xC4, 0x0C]); // add esp,12
            c.push(0xC3); // ret
            c
        })
        .unwrap_or(0)
    });
    (addr != 0).then_some(addr)
}

/// Install the three resolution lookup wrappers (retail 0x1001D960).
pub fn apply_resolution_tiebreak() {
    if game_base() == 0 {
        return;
    }
    let sites: [(usize, [u8; 5], &str); 3] = [
        (
            0x4C2617,
            [0xE8, 0x14, 0x7F, 0x05, 0x00],
            "config resolution lookup (reset)",
        ),
        (
            0x4C2BB5,
            [0xE8, 0x76, 0x79, 0x05, 0x00],
            "config resolution lookup (load)",
        ),
        (
            0x5049A5,
            [0xE8, 0x86, 0x5B, 0x01, 0x00],
            "config resolution lookup (startup)",
        ),
    ];
    unsafe {
        let Some(hook) = resolution_tiebreak_stub() else {
            crate::log_line(
                "retail-patch: resolution restore tie-breaker skipped (no trampoline).",
            );
            return;
        };
        for (va, expected, name) in sites {
            let target = (game_base() + va - IMAGE_BASE) as *mut u8;
            let cur = std::slice::from_raw_parts(target, 5);
            let rel = hook as isize - (target as usize as isize + 5);
            let mut bytes = [0u8; 5];
            bytes[0] = 0xE8;
            bytes[1..].copy_from_slice(&(rel as i32).to_le_bytes());
            if cur == expected || cur == bytes {
                if !patch(name, va, &expected, &bytes) {
                    crate::log_line(format!("retail-patch: {name} install failed"));
                }
            } else {
                crate::log_line(format!(
                    "retail-patch: {name} skipped (unexpected bytes {:02x?})",
                    cur
                ));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// MAD stream lifecycle guards (retail 0x1001EF50 with [Misc] MovieFixes=1)
//
// Retail injects three 5-byte E8 stubs into the game's STREAM_get/release:
//   0x52E127 -> sub_1001FD60 (EOF transition guard)
//   0x52E13B -> sub_1001FDF0 (chunk transition guard)
//   0x52E263 -> sub_1001FF10 (release transition guard)
// The guards operate on the game's EBP frame and jump back to game
// continuations; the assembly wrappers below pass EBP (and EAX for EOF) to
// Rust helpers and jump through EDX returned as the high dword of u64.
// ---------------------------------------------------------------------------

unsafe fn rd32(addr: u32) -> u32 {
    if addr == 0 {
        return 0;
    }
    (addr as *const u32).read_unaligned()
}

unsafe fn wr32(addr: u32, value: u32) {
    if addr != 0 {
        (addr as *mut u32).write_unaligned(value);
    }
}

static STREAM_SAFE_COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static STREAM_SCAN_COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static STREAM_WAIT_COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static STREAM_WAIT_ACTIVE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
static STREAM_WAIT_STATE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static STREAM_WAIT_CHUNK: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static STREAM_WAIT_TICK: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static STREAM_RELEASE_DUP: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

unsafe fn stream_clear(state: u32, chunk: u32) {
    let cs = rd32(state.wrapping_add(4));
    if cs != 0 {
        EnterCriticalSection(cs as *mut core::ffi::c_void);
    }
    wr32(chunk.wrapping_add(8), 0);
    wr32(state.wrapping_add(40), 0);
    if cs != 0 {
        LeaveCriticalSection(cs as *mut core::ffi::c_void);
    }
}

unsafe fn stream_get_safe(state: u32, chunk: u32, caller: u32) -> u32 {
    use std::sync::atomic::Ordering;
    if state == 0 || chunk == 0 {
        return 0;
    }
    let remaining = rd32(chunk.wrapping_add(8));
    let expected_marker = rd32(chunk.wrapping_add(4)) << 24;
    let current = rd32(chunk.wrapping_add(12));
    if remaining == 0 {
        stream_clear(state, chunk);
        let n = STREAM_SAFE_COUNT.fetch_add(1, Ordering::Relaxed) + 1;
        if n <= 8 {
            crate::log_line(format!(
                "[NFS4_MOVIE][STREAM_GET_SAFE {n}] caller=0x{caller:08X} reason=eof-state remaining=0 length=0."
            ));
        }
        return 0;
    }
    if current == 0 {
        stream_clear(state, chunk);
        let n = STREAM_SAFE_COUNT.fetch_add(1, Ordering::Relaxed) + 1;
        if n <= 8 {
            crate::log_line(format!(
                "[NFS4_MOVIE][STREAM_GET_SAFE {n}] caller=0x{caller:08X} reason=detached-current remaining={remaining} length=0."
            ));
        }
        return 0;
    }
    let len = rd32(current.wrapping_add(4)) & 0x00FF_FFFF;
    if len == 0 {
        stream_clear(state, chunk);
        let n = STREAM_SAFE_COUNT.fetch_add(1, Ordering::Relaxed) + 1;
        if n <= 8 {
            crate::log_line(format!(
                "[NFS4_MOVIE][STREAM_GET_SAFE {n}] caller=0x{caller:08X} reason=invalid-current-length remaining={remaining} length=0."
            ));
        }
        return 0;
    }
    wr32(current.wrapping_add(4), len);
    if len > remaining {
        let start = GetTickCount();
        loop {
            if GetTickCount().wrapping_sub(start) >= 2000 {
                return 0;
            }
            Sleep(1);
            let cur = rd32(chunk.wrapping_add(12));
            if cur != 0 {
                let l = rd32(cur.wrapping_add(4)) & 0x00FF_FFFF;
                if l != 0 && remaining >= l {
                    break;
                }
            }
        }
        return stream_get_safe(state, chunk, caller);
    }
    let cs = rd32(state.wrapping_add(4));
    if cs != 0 {
        EnterCriticalSection(cs as *mut core::ffi::c_void);
    }
    let new_remaining = remaining - len;
    wr32(chunk.wrapping_add(8), new_remaining);
    if cs != 0 {
        LeaveCriticalSection(cs as *mut core::ffi::c_void);
    }
    if new_remaining == 0 {
        return current;
    }
    let mut ptr = current.wrapping_add(len);
    let mut scans = 0u32;
    let mut loops = 0u32;
    let mut found = false;
    let mut broken = false;
    let start = GetTickCount();
    while loops < 0x4000 {
        scans += 1;
        let w1 = rd32(ptr.wrapping_add(4));
        if (w1 & 0xFF00_0000) == expected_marker {
            found = true;
            wr32(chunk.wrapping_add(12), ptr);
            break;
        }
        if rd32(ptr) == 0xFFFF_FFFF {
            let next = rd32(state.wrapping_add(32));
            if next == 0 {
                broken = true;
                break;
            }
            ptr = next;
        } else {
            let step = w1 & 0x00FF_FFFF;
            if step == 0 {
                broken = true;
                break;
            }
            ptr = ptr.wrapping_add(step);
        }
        loops += 1;
    }
    if !found {
        stream_clear(state, chunk);
        let reason = if broken {
            "broken-chain"
        } else {
            "chunk-scan-limit"
        };
        let n = STREAM_SAFE_COUNT.fetch_add(1, Ordering::Relaxed) + 1;
        if n <= 8 {
            crate::log_line(format!(
                "[NFS4_MOVIE][STREAM_GET_SAFE {n}] caller=0x{caller:08X} reason={reason} remaining={new_remaining} length={len}."
            ));
        }
    }
    if scans >= 0x100 || GetTickCount().wrapping_sub(start) >= 2 {
        let n = STREAM_SCAN_COUNT.fetch_add(1, Ordering::Relaxed) + 1;
        if n <= 32 {
            crate::log_line(format!(
                "[NFS4_MOVIE][STREAM_SCAN {n}] caller=0x{caller:08X} scans={scans} elapsed={}ms found={} broken={} remaining={} length={len}.",
                GetTickCount().wrapping_sub(start),
                found as u8,
                broken as u8,
                new_remaining
            ));
        }
    }
    current
}

unsafe fn stream_wait_start(state: u32, chunk: u32, caller: u32) {
    use std::sync::atomic::Ordering;
    if state == 0 || chunk == 0 {
        return;
    }
    if STREAM_WAIT_COUNT.load(Ordering::Relaxed) >= 16 {
        return;
    }
    let prev = STREAM_WAIT_ACTIVE.load(Ordering::Relaxed);
    if prev
        && STREAM_WAIT_STATE.load(Ordering::Relaxed) == state
        && STREAM_WAIT_CHUNK.load(Ordering::Relaxed) == chunk
    {
        return;
    }
    let status = rd32(state.wrapping_add(40));
    let remaining = rd32(chunk.wrapping_add(8));
    let cur = rd32(chunk.wrapping_add(12));
    STREAM_WAIT_ACTIVE.store(true, Ordering::Relaxed);
    STREAM_WAIT_STATE.store(state, Ordering::Relaxed);
    STREAM_WAIT_CHUNK.store(chunk, Ordering::Relaxed);
    STREAM_WAIT_TICK.store(GetTickCount(), Ordering::Relaxed);
    let n = STREAM_WAIT_COUNT.fetch_add(1, Ordering::Relaxed) + 1;
    crate::log_line(format!(
        "[NFS4_MOVIE][STREAM_WAIT {n}/16] empty-start caller=0x{caller:08X} status={status} remaining={remaining} current=0x{cur:08X}."
    ));
}

unsafe fn stream_wait_end(state: u32, chunk: u32, caller: u32) {
    use std::sync::atomic::Ordering;
    if !STREAM_WAIT_ACTIVE.load(Ordering::Relaxed)
        || STREAM_WAIT_STATE.load(Ordering::Relaxed) != state
        || STREAM_WAIT_CHUNK.load(Ordering::Relaxed) != chunk
    {
        return;
    }
    let status = rd32(state.wrapping_add(40));
    let remaining = rd32(chunk.wrapping_add(8));
    let cur = rd32(chunk.wrapping_add(12));
    let elapsed = GetTickCount().wrapping_sub(STREAM_WAIT_TICK.load(Ordering::Relaxed));
    crate::log_line(format!(
        "[NFS4_MOVIE][STREAM_WAIT] empty-end caller=0x{caller:08X} elapsed={elapsed}ms status={status} remaining={remaining} current=0x{cur:08X}."
    ));
    STREAM_WAIT_ACTIVE.store(false, Ordering::Relaxed);
}

unsafe fn stream_wait(state: u32, chunk: u32, caller: u32) {
    if (caller == 0x4E8E32 || caller == 0x4E8E62) && state != 0 && chunk != 0 {
        let start = GetTickCount();
        while rd32(chunk.wrapping_add(8)) == 0 && GetTickCount().wrapping_sub(start) < 2000 {
            Sleep(1);
        }
    } else {
        Sleep(1);
    }
}

static STREAM_PACK_MUTEX: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[inline]
fn pack_cont(cont: u32, eax: u32) -> u64 {
    ((cont as u64) << 32) | eax as u64
}

extern "C" fn stream_guard_eof(eax: u32, ebp: u32) -> u64 {
    let _guard = STREAM_PACK_MUTEX.lock();
    unsafe {
        let ret = rd32(ebp.wrapping_add(0x18));
        let state = rd32(ebp.wrapping_sub(0x20));
        let chunk = rd32(ebp.wrapping_sub(0x1C));
        let known = matches!(ret, 0x4E8E32 | 0x4E8E62 | 0x52A242 | 0x52A272);
        let nonempty = rd32(eax.wrapping_add(8)) != 0;
        if known {
            if !nonempty {
                stream_wait_start(state, chunk, ret);
                stream_wait(state, chunk, ret);
                if rd32(chunk.wrapping_add(8)) == 0 {
                    return pack_cont(0x52E12F, 0);
                }
            }
        } else if !nonempty {
            return pack_cont(0x52E12F, 0);
        }
        stream_wait_end(state, chunk, ret);
        pack_cont(0x52E138, 0)
    }
}

extern "C" fn stream_guard_chunk(ebp: u32) -> u64 {
    let _guard = STREAM_PACK_MUTEX.lock();
    unsafe {
        let ret = rd32(ebp.wrapping_add(0x18));
        let state = rd32(ebp.wrapping_sub(0x20));
        let chunk = rd32(ebp.wrapping_sub(0x1C));
        let known = matches!(ret, 0x4E8E32 | 0x4E8E62 | 0x52A242 | 0x52A272);
        if known {
            let v = stream_get_safe(state, chunk, ret);
            wr32(ebp.wrapping_sub(0x18), v);
            pack_cont(0x52E1F0, v)
        } else {
            let cur = rd32(chunk.wrapping_add(12));
            if cur == 0 {
                return pack_cont(0x52E12F, 0);
            }
            wr32(ebp.wrapping_sub(0x18), cur);
            wr32(
                ebp.wrapping_sub(0x10),
                rd32(cur.wrapping_add(4)) & 0x00FF_FFFF,
            );
            pack_cont(0x52E14F, 0)
        }
    }
}

extern "C" fn stream_guard_release(ebp: u32) -> u64 {
    let _guard = STREAM_PACK_MUTEX.lock();
    unsafe {
        let chunk = rd32(ebp.wrapping_sub(0x14));
        if chunk == 0 {
            return pack_cont(0x52E2F0, 0);
        }
        let ret = rd32(ebp.wrapping_add(0x10));
        let known = matches!(
            ret,
            0x4E8E46 | 0x4E8EA5 | 0x52A256 | 0x52A2AF | 0x4E9113 | 0x4E9259 | 0x4E92B5 | 0x4E93D4
        );
        let marker = rd32(chunk);
        if known {
            if marker == 0xFFFF_FFFE {
                return pack_cont(0x52E2F0, 0);
            }
            return pack_cont(0x52E27C, chunk);
        }
        if marker == 0xFFFF_FFFE {
            use std::sync::atomic::Ordering;
            let n = STREAM_RELEASE_DUP.fetch_add(1, Ordering::Relaxed) + 1;
            if n <= 8 {
                crate::log_line(format!(
                    "[NFS4_MOVIE][STREAM_RELEASE_DUP {n}] caller=0x{ret:08X} chunk=0x{chunk:08X} marker=0x{marker:08X}; preserving native abort."
                ));
            }
            return pack_cont(0x52E268, chunk);
        }
        pack_cont(0x52E27C, chunk)
    }
}

/// Build the MAD stream EOF guard (retail `0x1001EF50` MovieFixes): the
/// callback returns `(continuation << 32) | eax` in EDX:EAX and the stub
/// jumps to the continuation with EAX set.
fn movie_eof_guard_stub() -> Option<usize> {
    static STUB: OnceLock<usize> = OnceLock::new();
    let addr = *STUB.get_or_init(|| {
        crate::x86code::alloc_code(|base| {
            let mut c: Vec<u8> = Vec::with_capacity(24);
            c.extend_from_slice(&[0x55, 0x50]); // push ebp ; push eax
            crate::x86code::call_rel32(&mut c, base, stream_guard_eof as *const () as usize);
            c.extend_from_slice(&[0x83, 0xC4, 0x08]); // add esp,8
            c.extend_from_slice(&[0xFF, 0xE2]); // jmp edx
            c
        })
        .unwrap_or(0)
    });
    (addr != 0).then_some(addr)
}

fn movie_chunk_guard_stub() -> Option<usize> {
    static STUB: OnceLock<usize> = OnceLock::new();
    let addr = *STUB.get_or_init(|| {
        crate::x86code::alloc_code(|base| {
            let mut c: Vec<u8> = Vec::with_capacity(24);
            c.push(0x55); // push ebp
            crate::x86code::call_rel32(&mut c, base, stream_guard_chunk as *const () as usize);
            c.extend_from_slice(&[0x83, 0xC4, 0x04]); // add esp,4
            c.extend_from_slice(&[0xFF, 0xE2]); // jmp edx
            c
        })
        .unwrap_or(0)
    });
    (addr != 0).then_some(addr)
}

fn movie_release_guard_stub() -> Option<usize> {
    static STUB: OnceLock<usize> = OnceLock::new();
    let addr = *STUB.get_or_init(|| {
        crate::x86code::alloc_code(|base| {
            let mut c: Vec<u8> = Vec::with_capacity(24);
            c.push(0x55); // push ebp
            crate::x86code::call_rel32(&mut c, base, stream_guard_release as *const () as usize);
            c.extend_from_slice(&[0x83, 0xC4, 0x04]); // add esp,4
            c.extend_from_slice(&[0xFF, 0xE2]); // jmp edx
            c
        })
        .unwrap_or(0)
    });
    (addr != 0).then_some(addr)
}

/// Install the three MOVIE stream guards (retail 0x1001EF50, MovieFixes=1).
pub fn apply_movie_stream_guards() {
    if game_base() == 0 {
        return;
    }
    unsafe {
        let (Some(eof), Some(chunk), Some(release)) = (
            movie_eof_guard_stub(),
            movie_chunk_guard_stub(),
            movie_release_guard_stub(),
        ) else {
            crate::log_line("retail-patch: movie stream guards skipped (no trampoline).");
            return;
        };
        let sites: [(usize, [u8; 5], usize, &str); 3] = [
            (
                0x52E127,
                [0x83, 0x78, 0x08, 0x00, 0x75],
                eof,
                "guard MAD stream EOF transition",
            ),
            (
                0x52E13B,
                [0x8B, 0x40, 0x0C, 0x89, 0x45],
                chunk,
                "guard MAD stream chunk transition",
            ),
            (
                0x52E263,
                [0x83, 0x38, 0xFE, 0x75, 0x14],
                release,
                "guard MAD stream release transition",
            ),
        ];
        for (va, expected, stub, name) in sites {
            let target = (game_base() + va - IMAGE_BASE) as *mut u8;
            let rel = stub as isize - (target as usize as isize + 5);
            let mut bytes = [0u8; 5];
            // Retail 0x1001EF50 patches with E9 (jmp rel32), not E8 (call):
            // the guard stubs jump to the game continuations via EDX without
            // expecting a return address on the stack.
            bytes[0] = 0xE9;
            bytes[1..].copy_from_slice(&(rel as i32).to_le_bytes());
            patch(name, va, &expected, &bytes);
        }
    }
}

// ---------------------------------------------------------------------------
// LOD redirects (retail [Misc] FixedCarLOD / FixedTrackLOD, sub_1001B4A0)
//
// Retail rewrites the game's LOD-selection calls with a 5-byte `E8 rel32` that
// points at driver-side functions (sub_1001AF80 for track objects, sub_1001B070
// for the visible car model).  Those wrappers call the original function and
// then clamp the result to the highest detail level (sub_1001AEC0), which is
// what stops the roadside models/textures from popping between LODs.
//
// We do the same: signature-verified patch, redirection into a small stub that
// calls the original and clamps via `lod_clamp`.
// ---------------------------------------------------------------------------

static LOD_ORIG_TRACK: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static LOD_ORIG_CAR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Game globals used by retail's LOD decision:
///   0x7C3D2C = "Car Detail" setting (0..2), 0x7C3D3C = "View Distance" (0..3).
const GAME_CAR_DETAIL: usize = 0x7C3D2C;
const GAME_VIEW_DISTANCE: usize = 0x7C3D3C;

unsafe fn read_u32(addr: usize) -> u32 {
    std::ptr::read_volatile(addr as *const u32)
}

/// Port of retail `sub_1001AC90`: walks the model's 64-byte name table and
/// decides whether this part is a real body (not an LOD variant).
unsafe fn lod_model_predicate(model: *const u32) -> bool {
    if model.is_null() {
        return false;
    }
    // `*(this + 275)` is a dword at byte offset 1100.
    let table = read_u32(model as usize + 275 * 4) as usize;
    if table == 0 {
        return false;
    }
    let count = read_u32(table + 284) as i32;
    if !(1..=0x40).contains(&count) {
        return false;
    }
    // Retail rejects a model table whose 3624-byte header + count*64 bytes
    // would wrap the 32-bit address space.
    let total = 3624u32 + (count as u32) * 64;
    if (table as u32).checked_add(total).is_none() {
        return false;
    }
    let has_nul =
        |entry: *const u8| -> bool { (0..64).any(|k| std::ptr::read_volatile(entry.add(k)) == 0) };
    let (mut has_body, mut has_main, mut has_tail) = (false, false, false);
    let (mut has_lmain, mut has_ltail) = (false, false);
    for i in 0..count {
        let entry = (table + 3624 + (i as usize) * 64) as *const u8;
        let token = std::ptr::read_volatile(entry);
        let name = std::slice::from_raw_parts(entry, 7);
        match token {
            b':' => {
                if name == b":Lmain " {
                    has_lmain = true;
                } else if name == b":Ltail " {
                    has_ltail = true;
                } else if !has_nul(entry) {
                    return false;
                }
            }
            b'b' => {
                if name[..5] == *b"body " {
                    has_body = true;
                } else if !has_nul(entry) {
                    return false;
                }
            }
            b'm' => {
                if name[..5] == *b"main " {
                    has_main = true;
                } else if !has_nul(entry) {
                    return false;
                }
            }
            b't' => {
                if name[..5] == *b"tail " {
                    has_tail = true;
                } else if !has_nul(entry) {
                    return false;
                }
            }
            _ => {
                // Retail sub_10047220(entry, 0, 64) is memchr(..., 0, 64):
                // entries without a NUL byte in 64 bytes are invalid.
                if !has_nul(entry) {
                    return false;
                }
            }
        }
    }
    has_body && (!has_lmain || has_main) && (!has_ltail || has_tail)
}

static CAR_LOD_ENABLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static TRACK_LOD_ENABLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

static LOD_DEBUG: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static LOD_TRACK_LOGS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static LOD_CAR_LOGS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub fn set_lod_debug(on: bool) {
    LOD_DEBUG.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Port of retail `sub_1001AFB0` (car model detail).
static LOD_TRACK_CALLS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static LOD_CAR_CALLS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Port of retail `sub_1001AFB0` (car model detail).
extern "C" fn lod_adjust_car(result: u32, a1: u32) -> u32 {
    LOD_CAR_CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    unsafe {
        if LOD_DEBUG.load(std::sync::atomic::Ordering::Relaxed) {
            let n = LOD_CAR_LOGS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if n < 24 {
                let detail = read_u32(game_base() + GAME_CAR_DETAIL - IMAGE_BASE);
                crate::log_line(format!(
                    "lod-car #{n}: result={result} arg={a1:#x} *arg={:#x} detail={detail}",
                    read_u32(a1 as usize)
                ));
            }
        }
        if result > 3 || a1 == 0 {
            return result;
        }
        if !CAR_LOD_ENABLED.load(std::sync::atomic::Ordering::Relaxed) {
            return result;
        }
        if read_u32(a1 as usize) > 1 {
            return result;
        }
        let detail = read_u32(game_base() + GAME_CAR_DETAIL - IMAGE_BASE);
        if detail <= 2 {
            return detail;
        }
        result
    }
}

/// Port of retail `sub_1001AEC0` (track object detail).
extern "C" fn lod_adjust_track(result: u32, a1: u32, a2: u32) -> u32 {
    LOD_TRACK_CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    unsafe {
        if LOD_DEBUG.load(std::sync::atomic::Ordering::Relaxed) {
            let n = LOD_TRACK_LOGS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if n < 24 {
                let vd = read_u32(game_base() + GAME_VIEW_DISTANCE - IMAGE_BASE);
                let arg0 = if a1 != 0 { read_u32(a1 as usize) } else { 0 };
                crate::log_line(format!(
                    "lod-track #{n}: result={result} arg1={a1:#x} *arg1={arg0:#x} arg2={a2:#x} viewdist={vd}"
                ));
            }
        }
        if !TRACK_LOD_ENABLED.load(std::sync::atomic::Ordering::Relaxed) {
            return result;
        }
        if result != 2 || a1 == 0 || a2 == 0 {
            return result;
        }
        let view_distance = read_u32(game_base() + GAME_VIEW_DISTANCE - IMAGE_BASE);
        if view_distance != 0 {
            return 2;
        }
        if read_u32(a1 as usize) > 1 {
            return 2;
        }
        if lod_model_predicate(a2 as *const u32) {
            1
        } else {
            2
        }
    }
}

/// FixedTrackLOD wrapper: call the original `sub_50EF80`, then
/// `lod_adjust_track(result, arg1, arg2)`, keeping EFLAGS and all registers
/// around the Rust callback (the retail 0x1001AFB0 wrapper shape).
fn lod_track_stub() -> Option<usize> {
    static STUB: OnceLock<usize> = OnceLock::new();
    let addr = *STUB.get_or_init(|| {
        crate::x86code::alloc_code(|base| {
            let mut c: Vec<u8> = Vec::with_capacity(64);
            c.extend_from_slice(&[0x50, 0x52]); // push eax ; push edx
            crate::x86code::call_slot(&mut c, std::ptr::addr_of!(LOD_ORIG_TRACK) as usize);
            c.extend_from_slice(&[0x9C, 0x60]); // pushfd ; pushad
            c.extend_from_slice(&[0x8B, 0x4C, 0x24, 0x28]); // mov ecx,[esp+40] (saved EAX)
            c.extend_from_slice(&[0x8B, 0x54, 0x24, 0x24]); // mov edx,[esp+36] (saved EDX)
            c.extend_from_slice(&[0x52, 0x51, 0x50]); // push edx ; push ecx ; push eax
            crate::x86code::call_rel32(&mut c, base, lod_adjust_track as *const () as usize);
            c.extend_from_slice(&[0x83, 0xC4, 0x0C]); // add esp,12
            c.extend_from_slice(&[0x89, 0x44, 0x24, 0x1C]); // mov [esp+28],eax
            c.extend_from_slice(&[0x61, 0x9D]); // popad ; popfd
            c.extend_from_slice(&[0x8D, 0x64, 0x24, 0x08]); // lea esp,[esp+8] (keeps EFLAGS)
            c.push(0xC3); // ret
            c
        })
        .unwrap_or(0)
    });
    (addr != 0).then_some(addr)
}

/// FixedCarLOD wrapper: call the original `sub_50F5F0`, then
/// `lod_adjust_car(result, arg1)`.
fn lod_car_stub() -> Option<usize> {
    static STUB: OnceLock<usize> = OnceLock::new();
    let addr = *STUB.get_or_init(|| {
        crate::x86code::alloc_code(|base| {
            let mut c: Vec<u8> = Vec::with_capacity(56);
            c.push(0x50); // push eax
            crate::x86code::call_slot(&mut c, std::ptr::addr_of!(LOD_ORIG_CAR) as usize);
            c.extend_from_slice(&[0x9C, 0x60]); // pushfd ; pushad
            c.extend_from_slice(&[0x8B, 0x4C, 0x24, 0x24]); // mov ecx,[esp+36] (saved EAX)
            c.extend_from_slice(&[0x51, 0x50]); // push ecx ; push eax
            crate::x86code::call_rel32(&mut c, base, lod_adjust_car as *const () as usize);
            c.extend_from_slice(&[0x83, 0xC4, 0x08]); // add esp,8
            c.extend_from_slice(&[0x89, 0x44, 0x24, 0x1C]); // mov [esp+28],eax
            c.extend_from_slice(&[0x61, 0x9D]); // popad ; popfd
            c.extend_from_slice(&[0x8D, 0x64, 0x24, 0x04]); // lea esp,[esp+4]
            c.push(0xC3); // ret
            c
        })
        .unwrap_or(0)
    });
    (addr != 0).then_some(addr)
}

/// FixedCarLOD auxiliary wrapper at 0x50D158: replace the game's
/// `jmp ds:50CE24[eax*4]` jump table dispatch with a call to
/// `lod_adjust_car(eax, [ebp+0x5E], 0)` and then the original dispatch.
fn lod_aux_stub() -> Option<usize> {
    static STUB: OnceLock<usize> = OnceLock::new();
    let addr = *STUB.get_or_init(|| {
        crate::x86code::alloc_code(|base| {
            let mut c: Vec<u8> = Vec::with_capacity(48);
            c.extend_from_slice(&[0x9C, 0x60]); // pushfd ; pushad
            c.extend_from_slice(&[0x8B, 0x4D, 0x5E]); // mov ecx,[ebp+0x5E]
            c.extend_from_slice(&[0x6A, 0x00]); // push 0
            c.push(0x51); // push ecx
            c.push(0x50); // push eax
            crate::x86code::call_rel32(&mut c, base, lod_adjust_car as *const () as usize);
            c.extend_from_slice(&[0x83, 0xC4, 0x0C]); // add esp,12
            c.extend_from_slice(&[0x89, 0x44, 0x24, 0x1C]); // mov [esp+28],eax
            c.extend_from_slice(&[0x61, 0x9D]); // popad ; popfd
            c.extend_from_slice(&[0xFF, 0x24, 0x85]); // jmp dword ptr [eax*4+0x50CE24]
            c.extend_from_slice(&0x0050_CE24u32.to_le_bytes());
            c
        })
        .unwrap_or(0)
    });
    (addr != 0).then_some(addr)
}

/// Rewrite a 5-byte `E8 rel32` call so it targets `hook` instead.
unsafe fn redirect_call(name: &str, va: usize, expected: [u8; 5], hook: usize) -> bool {
    let base = game_base();
    if base == 0 {
        return false;
    }
    let target = (base + va - IMAGE_BASE) as *mut u8;
    let cur = std::slice::from_raw_parts(target, 5);
    if cur[0] == 0xE8 {
        let rel = i32::from_le_bytes([cur[1], cur[2], cur[3], cur[4]]);
        let dest = (va as isize + 5 + rel as isize) as usize;
        let want = (expected[0] as isize
            + 5
            + i32::from_le_bytes([expected[1], expected[2], expected[3], expected[4]]) as isize)
            as usize;
        if dest != want && dest == hook {
            crate::log_line(format!("retail-patch: {name} already redirected"));
            return true;
        }
    }
    if cur != expected {
        crate::log_line(format!(
            "retail-patch: {name} skipped (unexpected bytes {:02x?})",
            cur
        ));
        return false;
    }
    let rel = hook as isize - (va as isize + 5);
    if rel < i32::MIN as isize || rel > i32::MAX as isize {
        crate::log_line(format!("retail-patch: {name} skipped (hook out of range)"));
        return false;
    }
    let mut bytes = [0u8; 5];
    bytes[0] = 0xE8;
    bytes[1..].copy_from_slice(&(rel as i32).to_le_bytes());
    if !patch(name, va, &expected, &bytes) {
        return false;
    }
    true
}

/// Install the LOD redirects honouring the retail ini switches.
pub fn apply_lod_fixes(track: bool, car: bool) {
    if game_base() == 0 {
        return;
    }
    CAR_LOD_ENABLED.store(car, std::sync::atomic::Ordering::Relaxed);
    TRACK_LOD_ENABLED.store(track, std::sync::atomic::Ordering::Relaxed);
    unsafe {
        if track {
            // call sub_50EF80 (visible object model detail)
            LOD_ORIG_TRACK.store(
                game_base() + 0x50EF80 - IMAGE_BASE,
                std::sync::atomic::Ordering::Relaxed,
            );
            let Some(track_hook) = lod_track_stub() else {
                crate::log_line("retail-patch: FixedTrackLOD skipped (no trampoline).");
                return;
            };
            let ok = redirect_call(
                "FixedTrackLOD",
                0x50F43B,
                [0xE8, 0x40, 0xFB, 0xFF, 0xFF],
                track_hook,
            );
            crate::log_line(format!("retail-patch: FixedTrackLOD applied={ok}"));
        }
        if car {
            // call sub_50F5F0 (visible vehicle model detail)
            LOD_ORIG_CAR.store(
                game_base() + 0x50F5F0 - IMAGE_BASE,
                std::sync::atomic::Ordering::Relaxed,
            );
            let Some(car_hook) = lod_car_stub() else {
                crate::log_line("retail-patch: FixedCarLOD skipped (no trampoline).");
                return;
            };
            let ok = redirect_call(
                "FixedCarLOD",
                0x50FC97,
                [0xE8, 0x54, 0xF9, 0xFF, 0xFF],
                car_hook,
            );
            crate::log_line(format!("retail-patch: FixedCarLOD applied={ok}"));
            if ok {
                // Retail's second car-detail hook replaces the 7-byte
                // `jmp ds:50CE24h[eax*4]` at 0x50D158 with
                // `jmp sub_1001B150` + two NOPs (sub_1001B4A0).
                let va = 0x50D158usize;
                let expected = [0xFFu8, 0x24, 0x85, 0x24, 0xCE, 0x50, 0x00];
                let target = (game_base() + va - IMAGE_BASE) as *mut u8;
                let cur = std::slice::from_raw_parts(target, 7);
                let Some(hook) = lod_aux_stub() else {
                    crate::log_line("retail-patch: FixedCarLOD auxiliary skipped (no trampoline).");
                    return;
                };
                let rel = hook as isize - (target as usize as isize + 5);
                let mut bytes = [0u8; 7];
                // Retail 0x1001B4A0 auxiliary car detail uses E9 (jmp rel32)
                // + two NOPs (v86[0]=-23, v87=0x9090).
                bytes[0] = 0xE9;
                bytes[1..5].copy_from_slice(&(rel as i32).to_le_bytes());
                bytes[5] = 0x90;
                bytes[6] = 0x90;
                let aux_ok = if cur == expected || cur == bytes {
                    patch("FixedCarLOD auxiliary", va, &expected, &bytes)
                } else {
                    crate::log_line(format!(
                        "retail-patch: FixedCarLOD auxiliary skipped (unexpected bytes {:02x?})",
                        cur
                    ));
                    false
                };
                crate::log_line(format!(
                    "retail-patch: FixedCarLOD auxiliary applied={aux_ok}"
                ));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Smooth main-loop clock (retail [Performance] SmoothMainLoopClock, default 1)
//
// Retail patches the game's "read simulation tick" instruction at 0x51C7F4
// (`mov eax, ds:dword_853B30`, 5 bytes) with a `jmp` into sub_1001A740 ->
// sub_1001A6E0 -> sub_1001A150, which replaces the raw frame counter with a
// QPC-derived 64 Hz tick: it predicts the tick from elapsed QPC time, keeps the
// game's native tick when the deviation stays within +/-8 ticks and re-anchors
// otherwise (sub_1001A150).
// ---------------------------------------------------------------------------

static SMOOTH_RET: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static SMOOTH_ENABLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// SmoothMainLoopClock tick hook: all registers and EFLAGS are preserved
/// around `smooth_tick_rust()`, whose return value replaces the EAX that the
/// replaced `mov eax, ds:dword_853B30` would have loaded, then continue at
/// the instruction after the patch site.
fn smooth_tick_stub() -> Option<usize> {
    static STUB: OnceLock<usize> = OnceLock::new();
    let addr = *STUB.get_or_init(|| {
        crate::x86code::alloc_code(|base| {
            let mut c: Vec<u8> = Vec::with_capacity(32);
            c.extend_from_slice(&[0x9C, 0x60]); // pushfd ; pushad
            crate::x86code::call_rel32(&mut c, base, smooth_tick_rust as *const () as usize);
            c.extend_from_slice(&[0x89, 0x44, 0x24, 0x1C]); // mov [esp+28],eax
            c.extend_from_slice(&[0x61, 0x9D]); // popad ; popfd
            crate::x86code::jmp_slot(&mut c, std::ptr::addr_of!(SMOOTH_RET) as usize);
            c
        })
        .unwrap_or(0)
    });
    (addr != 0).then_some(addr)
}

#[link(name = "kernel32")]
extern "system" {
    fn QueryPerformanceCounter(out: *mut i64) -> i32;
    fn QueryPerformanceFrequency(out: *mut i64) -> i32;
}

struct SmoothState {
    last_qpc: i64,
    last_tick: u32,
    anchored: bool,
    resyncs: u32,
    last_mode: u32,
    last_native: u32,
    last_native_qpc: i64,
    hold: bool,
}

static SMOOTH_STATE: std::sync::Mutex<SmoothState> = std::sync::Mutex::new(SmoothState {
    last_qpc: 0,
    last_tick: 0,
    anchored: false,
    resyncs: 0,
    last_mode: u32::MAX,
    last_native: 0,
    last_native_qpc: 0,
    hold: false,
});

static INPUT_GATE_ENABLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
static INPUT_GATE_HITS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Port of retail `sub_1001A020`: keeps the simulation tick from running ahead
/// of the analog input queue (or behind it) before it is published.
unsafe fn input_queue_gate(tick: u32) -> u32 {
    if !INPUT_GATE_ENABLED.load(std::sync::atomic::Ordering::Relaxed) {
        return tick;
    }
    let base = game_base() - IMAGE_BASE;
    if read_u32(base + 0x7C4BEC) > 1 || read_u32(base + 0x7C4D48) != 1 {
        return tick;
    }
    let g = read_u32(base + 0x8290A0);
    if g == 2 || g == 3 {
        return tick;
    }
    let analog = read_u32(base + 0x853B34);
    let mut v1 = analog.wrapping_add(1);
    if analog & 1 == 0 {
        v1 = analog;
    }
    if (tick as i64 - v1 as i64) < 0 {
        return tick;
    }
    let d4 = read_u32(base + 0x8574D4);
    let d0 = read_u32(base + 0x8574D0);
    let v3 = d4.wrapping_sub(d0) as i32;
    if v3 > 0 && v3 as u32 >= ((tick - v1) >> 1) + 1 {
        return tick;
    }
    let n = INPUT_GATE_HITS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if n < 8 || n % 512 == 0 {
        crate::log_line(format!("input-gate: adjusted tick #{n} (queue={v3})"));
    }
    if v3 > 0 {
        v1.wrapping_add((2 * v3 - 1) as u32)
    } else if v1 != 0 {
        v1 - 1
    } else {
        0
    }
}

pub fn set_input_queue_gate(enabled: bool) {
    INPUT_GATE_ENABLED.store(enabled, std::sync::atomic::Ordering::Relaxed);
}

/// 64 Hz tick predicted from QPC, with retail's +/-8 tick acceptance window.
/// Retail (`sub_1001A740`) also writes the smoothed value back into the game's
/// tick global before jumping back, so every later read sees the same clock.
extern "C" fn smooth_tick_rust() -> u32 {
    unsafe {
        let tick_addr = game_base() + 0x853B30 - IMAGE_BASE;
        let native = read_u32(tick_addr);
        if !SMOOTH_ENABLED.load(std::sync::atomic::Ordering::Relaxed) {
            return native;
        }
        macro_rules! publish {
            ($v:expr) => {{
                let v = $v;
                std::ptr::write_volatile(tick_addr as *mut u32, v);
                // Retail 0x1001A740 writes the predicted tick to 0x853B30
                // but returns the native snapshot (dword_110990E0) in EAX.
                return native;
            }};
        }
        let mut freq = 0i64;
        if QueryPerformanceFrequency(&mut freq) == 0 || freq <= 0 {
            return native;
        }
        let mut qpc = 0i64;
        if QueryPerformanceCounter(&mut qpc) == 0 {
            return native;
        }
        {
            // Periodic LOD/track-object snapshot (THRASH_LOD_DEBUG=1).
            if std::env::var_os("THRASH_LOD_DEBUG").is_some() {
                static SNAP: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
                let n = SNAP.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if n % 600 == 0 {
                    crate::log_line(format!(
                        "lod-snapshot: trackCalls={} carCalls={} objects={} viewdist={} detail={}",
                        LOD_TRACK_CALLS.load(std::sync::atomic::Ordering::Relaxed),
                        LOD_CAR_CALLS.load(std::sync::atomic::Ordering::Relaxed),
                        read_u32(game_base() + 0x681DD8 - IMAGE_BASE),
                        read_u32(game_base() + 0x7C3D3C - IMAGE_BASE),
                        read_u32(game_base() + 0x7C3D2C - IMAGE_BASE),
                    ));
                }
            }
        }
        let mut st = match SMOOTH_STATE.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        // Retail sub_1001A150: mode > 1 (0x7C4BEC) resets every anchor and
        // publishes the native target.  A mode change also resets the timing
        // state (sub_1000A1B0).  A nonzero pause flag (0x853B24) enters the
        // hold state; when it clears, the boundary anchors follow QPC/native
        // before prediction resumes.
        let base = game_base() - IMAGE_BASE;
        let mode = read_u32(base + 0x7C4BEC);
        let pause = read_u32(base + 0x853B24);
        if mode > 1 {
            st.last_qpc = qpc;
            st.last_tick = native;
            st.anchored = true;
            st.last_mode = mode;
            st.last_native = native;
            st.last_native_qpc = qpc;
            st.hold = false;
            publish!(native);
        }
        if mode != st.last_mode {
            st.last_mode = mode;
            st.last_qpc = qpc;
            st.last_tick = native;
            st.anchored = true;
            st.last_native = native;
            st.last_native_qpc = qpc;
            st.hold = false;
            publish!(native);
        }
        if pause != 0 {
            st.hold = true;
            st.last_qpc = qpc;
            st.last_tick = native;
            st.last_native = native;
            st.last_native_qpc = qpc;
            publish!(native);
        } else if st.hold {
            st.hold = false;
            st.last_qpc = qpc;
            st.last_tick = native;
            st.last_native = native;
            st.last_native_qpc = qpc;
            publish!(native);
        }
        if !st.anchored {
            st.last_qpc = qpc;
            st.last_tick = native;
            st.anchored = true;
            st.last_native = native;
            st.last_native_qpc = qpc;
            publish!(native);
        }
        let elapsed = qpc - st.last_qpc;
        if elapsed < 0 {
            st.last_qpc = qpc;
            st.last_tick = native;
            st.last_native = native;
            st.last_native_qpc = qpc;
            publish!(native);
        }
        // 64 Hz: predicted = last_tick + elapsed * 64 / freq.
        let predicted = st.last_tick as i64 + (elapsed as i128 * 64 / freq as i128) as i64;
        let delta = native as i64 - predicted;
        // Retail v21 tracks the time since the native source tick last
        // changed (qword_11098448/dword_110B3848): if it has been stalled for
        // more than QPC_freq/8, accept a prediction lagging native below -8.
        let source_gap = if native != st.last_native {
            st.last_native = native;
            st.last_native_qpc = qpc;
            false
        } else {
            qpc - st.last_native_qpc > freq / 8
        };
        if delta <= 8 && (delta >= -8 || source_gap) {
            let gated = input_queue_gate(predicted as u32);
            publish!(gated);
        } else {
            st.resyncs = st.resyncs.wrapping_add(1);
            if st.resyncs <= 8 || st.resyncs % 256 == 0 {
                crate::log_line(format!(
                    "smooth-clock: resync #{ns} native={native} predicted={predicted}",
                    ns = st.resyncs
                ));
            }
            st.last_qpc = qpc;
            st.last_tick = native;
            st.last_native = native;
            st.last_native_qpc = qpc;
            publish!(native);
        }
    }
}

/// Install the smooth tick hook; returns whether the patch was applied.
pub fn install_smooth_clock() -> bool {
    if game_base() == 0 {
        return false;
    }
    unsafe {
        let mut freq = 0i64;
        if QueryPerformanceFrequency(&mut freq) == 0 || freq <= 0 {
            return false;
        }
        let base = game_base();
        SMOOTH_RET.store(
            base + 0x51C7F9 - IMAGE_BASE,
            std::sync::atomic::Ordering::Relaxed,
        );
        // mov eax, ds:dword_853B30  ->  jmp <stub>
        let expected = [0xA1, 0x30, 0x3B, 0x85, 0x00];
        let Some(hook) = smooth_tick_stub() else {
            return false;
        };
        let rel = hook as isize - (0x51C7F4isize + 5);
        if rel < i32::MIN as isize || rel > i32::MAX as isize {
            return false;
        }
        let mut bytes = [0u8; 5];
        bytes[0] = 0xE9;
        bytes[1..].copy_from_slice(&(rel as i32).to_le_bytes());
        let ok = patch("SmoothMainLoopClock", 0x51C7F4, &expected, &bytes);
        if ok {
            SMOOTH_ENABLED.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        ok
    }
}

// ---------------------------------------------------------------------------
// Analog input alignment (retail [Performance] SmoothInputQueueAlignment,
// default 0).
//
// Retail redirects the game's `call sub_521520` at 0x51C9FF (the analog input
// slot consumer) to sub_1001A840 -> sub_1001A760, which steps the slot index
// back by one when the simulation has not yet consumed the current 32 Hz slot:
//
//   v1 = slot & 0x7F;
//   if (MEM[0x7C4BEC] > 1 || MEM[0x7C4D48] != 1
//       || MEM[4*v1 + 0x8564D0] != 0 || v1 != (MEM[0x8574D4] & 0x7F))
//       return slot & 0x7F;
//   ++counter;
//   return (MEM[0x8574D4] - 1) & 0x7F;
// ---------------------------------------------------------------------------

static INPUT_ALIGN_ENABLED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
static INPUT_ALIGN_COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static INPUT_ALIGN_ORIG: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

extern "C" fn analog_align(slot: u32) -> u32 {
    unsafe {
        if !INPUT_ALIGN_ENABLED.load(std::sync::atomic::Ordering::Relaxed) {
            return slot & 0x7F;
        }
        let base = game_base() - IMAGE_BASE;
        let v1 = (slot & 0x7F) as usize;
        let mode = read_u32(base + 0x7C4BEC);
        let flag = read_u32(base + 0x7C4D48);
        let slot_written = read_u32(base + 0x8564D0 + 4 * v1);
        let current = read_u32(base + 0x8574D4);
        if mode > 1 || flag != 1 || slot_written != 0 || v1 as u32 != (current & 0x7F) {
            return slot & 0x7F;
        }
        let n = INPUT_ALIGN_COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if n < 8 || n % 512 == 0 {
            crate::log_line(format!(
                "input-align: adjusted slot #{n} (current={current})"
            ));
        }
        (current.wrapping_sub(1)) & 0x7F
    }
}

/// SmoothInputQueueAlignment hook: replace the input slot with our adjusted
/// value (EAX), preserve everything else, then tail-jump to the original
/// analog consumer `0x521520`.
fn input_align_stub() -> Option<usize> {
    static STUB: OnceLock<usize> = OnceLock::new();
    let addr = *STUB.get_or_init(|| {
        crate::x86code::alloc_code(|base| {
            let mut c: Vec<u8> = Vec::with_capacity(32);
            c.extend_from_slice(&[0x9C, 0x60]); // pushfd ; pushad
            c.push(0x50); // push eax (slot)
            crate::x86code::call_rel32(&mut c, base, analog_align as *const () as usize);
            c.extend_from_slice(&[0x83, 0xC4, 0x04]); // add esp,4
            c.extend_from_slice(&[0x89, 0x44, 0x24, 0x1C]); // mov [esp+28],eax
            c.extend_from_slice(&[0x61, 0x9D]); // popad ; popfd
            crate::x86code::jmp_slot(&mut c, std::ptr::addr_of!(INPUT_ALIGN_ORIG) as usize);
            c
        })
        .unwrap_or(0)
    });
    (addr != 0).then_some(addr)
}

/// Install the analog input alignment hook; returns whether it was applied.
pub fn install_input_alignment() -> bool {
    if game_base() == 0 {
        return false;
    }
    unsafe {
        INPUT_ALIGN_ORIG.store(
            game_base() + 0x521_520 - IMAGE_BASE,
            std::sync::atomic::Ordering::Relaxed,
        );
        let expected = [0xE8, 0x1C, 0x4B, 0x00, 0x00];
        let Some(hook) = input_align_stub() else {
            return false;
        };
        let rel = hook as isize - (0x51C9FFisize + 5);
        if rel < i32::MIN as isize || rel > i32::MAX as isize {
            return false;
        }
        let mut bytes = [0u8; 5];
        bytes[0] = 0xE8;
        bytes[1..].copy_from_slice(&(rel as i32).to_le_bytes());
        let ok = patch("SmoothInputQueueAlignment", 0x51C9FF, &expected, &bytes);
        if ok {
            INPUT_ALIGN_ENABLED.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        ok
    }
}

// ---------------------------------------------------------------------------
// Camera interpolation hook scaffold (retail [Performance] CameraInterpolation,
// default 0).
//
// Retail patches the game's `call sub_441A00` at 0x51CB5A with a jump to
// sub_1000F800, which calls the original and then sub_1000F650 -> sub_1000EB60
// to maintain a 12-frame camera pose ring (see docs/THRASH_API.md 11.8).
//
// This installs the same hook point with a pass-through body: the original game
// function is called and all registers are restored, so behaviour is identical
// to native.  The interpolation math can then be added inside the stub without
// touching the patch plumbing again.
// ---------------------------------------------------------------------------

static CAMERA_ORIG: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static CAMERA_HOOK_CALLS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Camera interpolation scaffold: call the original `sub_441A00`, then
/// `camera_sample_thunk()` with registers/EFLAGS preserved.
fn camera_hook_stub() -> Option<usize> {
    static STUB: OnceLock<usize> = OnceLock::new();
    let addr = *STUB.get_or_init(|| {
        crate::x86code::alloc_code(|base| {
            let mut c: Vec<u8> = Vec::with_capacity(32);
            crate::x86code::call_slot(&mut c, std::ptr::addr_of!(CAMERA_ORIG) as usize);
            c.extend_from_slice(&[0x9C, 0x60]); // pushfd ; pushad
            crate::x86code::call_rel32(&mut c, base, camera_sample_thunk as *const () as usize);
            c.extend_from_slice(&[0x61, 0x9D]); // popad ; popfd
            c.push(0xC3); // ret
            c
        })
        .unwrap_or(0)
    });
    (addr != 0).then_some(addr)
}

/// Called from the hook stub; keeps the ABI simple (no arguments, no return).

extern "C" fn camera_sample_thunk() {
    static CALLS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if n < 5 || n % 600 == 0 {
        crate::log_line(format!(
            "camera-hook: call #{n} sampling={}",
            CAMERA_SAMPLE_ON.load(std::sync::atomic::Ordering::Relaxed)
        ));
    }
    if CAMERA_SAMPLE_ON.load(std::sync::atomic::Ordering::Relaxed) {
        crate::pose_runtime::on_pause_camera_sample();
    }
}

static CAMERA_SAMPLE_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn enable_camera_sampling(on: bool) {
    CAMERA_SAMPLE_ON.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Install the pause-camera hook scaffold; returns whether the patch applied.
pub fn install_camera_hook() -> bool {
    if game_base() == 0 {
        return false;
    }
    unsafe {
        let base = game_base();
        CAMERA_ORIG.store(
            base + 0x441A00 - IMAGE_BASE,
            std::sync::atomic::Ordering::Relaxed,
        );
        let expected = [0xE8, 0xA1, 0x4E, 0xF2, 0xFF];
        let Some(hook) = camera_hook_stub() else {
            return false;
        };
        let rel = hook as isize - (0x51CB5Aisize + 5);
        if rel < i32::MIN as isize || rel > i32::MAX as isize {
            return false;
        }
        let mut bytes = [0u8; 5];
        bytes[0] = 0xE8;
        bytes[1..].copy_from_slice(&(rel as i32).to_le_bytes());
        let ok = patch("CameraInterpolation", 0x51CB5A, &expected, &bytes);
        if ok {
            CAMERA_HOOK_CALLS.store(0, std::sync::atomic::Ordering::Relaxed);
        }
        ok
    }
}

// ---------------------------------------------------------------------------
// Camera pose sampling (read-only).
//
// Ports the two game accessors retail uses for its camera interpolation:
//   sub_1000C9E0(int **pose, int *id)   -> picks the active camera pose slot
//   sub_10008E80(int pose, int *out)    -> copies 48 bytes of pose state
// Both are pure reads of game memory, so this is safe to run every frame.
// ---------------------------------------------------------------------------

static CAMERA_SAMPLES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

unsafe fn camera_pose_slot() -> Option<(usize, u32)> {
    let base = game_base() - IMAGE_BASE;
    let mode = read_u32(base + 0x7C4BEC);
    let mut v4 = read_u32(base + 0x828FEC) & 1;
    if mode != 1 {
        v4 = 0;
    }
    let mut v5 = read_u32(base + 0x661950 + 4 * v4 as usize) as usize;
    let v6 = read_u32(base + 0x661958 + 4 * v4 as usize);
    if v6 != 0 {
        v5 = read_u32(base + 0x661958 + 4 * v4 as usize) as usize;
    }
    if v5 == 0 {
        return None;
    }
    let mut id = read_u32(v5);
    if id > 0x1F {
        return None;
    }
    if v6 == 0 && id == 19 {
        let v8 = read_u32(base + 0x660E88 + 4 * v4 as usize);
        if v8 == 0 {
            return None;
        }
        let v9 = read_u32(v8 as usize + 368);
        if v9 > 0x1F {
            return None;
        }
        let idx = (v4 + 2 * (v9 + 836_030)) as usize;
        v5 = read_u32(base + 4 * idx) as usize;
        if v5 == 0 {
            return None;
        }
        id = read_u32(v5);
        if id > 0x1F {
            return None;
        }
    }
    Some((v5, id))
}

/// Sample the active camera pose; logs the first few frames for verification.
pub fn sample_camera_pose() {
    unsafe {
        let Some((pose, id)) = camera_pose_slot() else {
            return;
        };
        // sub_10008E80 layout: +0 (8 bytes), +8 (4), +12 (16), +28 (16), +44 (4).
        let mut buf = [0u8; 48];
        let src = pose + 20;
        std::ptr::copy_nonoverlapping(src as *const u8, buf.as_mut_ptr(), 8);
        std::ptr::copy_nonoverlapping((src + 8) as *const u8, buf.as_mut_ptr().add(8), 4);
        std::ptr::copy_nonoverlapping((src + 24) as *const u8, buf.as_mut_ptr().add(12), 16);
        std::ptr::copy_nonoverlapping((src + 40) as *const u8, buf.as_mut_ptr().add(28), 16);
        std::ptr::copy_nonoverlapping((src + 56) as *const u8, buf.as_mut_ptr().add(44), 4);
        let n = CAMERA_SAMPLES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if n < 8 || n % 600 == 0 {
            let f = |i: usize| f32::from_le_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]);
            crate::log_line(format!(
                "camera-sample #{n} id={id} pos=({:.2},{:.2},{:.3}) f={:.3},{:.3},{:.3},{:.3}",
                f(0),
                f(4),
                f(8),
                f(12),
                f(16),
                f(20),
                f(24)
            ));
        }
    }
}
