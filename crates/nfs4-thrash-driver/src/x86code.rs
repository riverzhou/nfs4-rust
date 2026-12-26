//! Machine-code helpers for the 32-bit retail hooks.
//!
//! The retail executable calls the THRASH entry points with its own stack
//! conventions and a few of its instructions have to be redirected into the
//! driver.  Both need tiny x86 stubs.  Instead of assembly syntax this module
//! describes them as Rust byte buffers:
//!
//! * entry-point stubs are link-time `.text` constants made from a packed
//!   Rust struct (instruction bytes + one relocated slot address); they keep
//!   the caller's return address/stack accessible exactly like the former
//!   naked entry wrappers;
//! * hook trampolines are allocated with `VirtualAlloc` and filled with
//!   `copy_nonoverlapping`.
//!
//! This is deliberately not a general assembler: it contains just the
//! encodings the driver needs, each named after the instruction it stands
//! for.  The bytes are data, checked by the unit tests below.

#![cfg(all(windows, target_arch = "x86"))]

use std::sync::OnceLock;

#[link(name = "kernel32")]
extern "system" {
    fn VirtualAlloc(addr: *mut u8, size: usize, alloc_type: u32, protect: u32) -> *mut u8;
    fn VirtualFree(addr: *mut u8, size: usize, free_type: u32) -> i32;
    fn FlushInstructionCache(process: isize, addr: *const u8, size: usize) -> i32;
    fn GetCurrentProcess() -> isize;
}

/// A 32-bit pointer field inside a code blob.  Rust only emits such a field
/// as a link-time relocation when it is a pointer, not an integer; the
/// `Sync` impl is sound because the blob is immutable read-only data.
#[repr(transparent)]
pub struct Addr(pub *const ());
unsafe impl Sync for Addr {}

/// A link-time code stub: `pre` (instruction bytes up to the displacement),
/// the relocated slot address, `post` (the rest of the instruction stream).
/// `#[repr(C, packed)]` keeps the three fields byte-adjacent.
#[repr(C, packed)]
pub struct TextStub<A, B> {
    pub pre: A,
    pub slot: Addr,
    pub post: B,
}

/// Copy `code` into a new `PAGE_EXECUTE_READWRITE` page and return its
/// address.  `build` receives the final base address so directly relative
/// calls can be encoded for it.
pub fn alloc_code(build: impl FnOnce(usize) -> Vec<u8>) -> Option<usize> {
    unsafe {
        let mem = VirtualAlloc(std::ptr::null_mut(), 0x1000, 0x3000, 0x40);
        if mem.is_null() {
            return None;
        }
        let code = build(mem as usize);
        if code.is_empty() || code.len() > 0x1000 {
            let _ = VirtualFree(mem, 0, 0x8000);
            return None;
        }
        std::ptr::copy_nonoverlapping(code.as_ptr(), mem, code.len());
        let _ = FlushInstructionCache(GetCurrentProcess(), mem, code.len());
        Some(mem as usize)
    }
}

/// `E8 rel32` — call `target` from the instruction at `base + code.len()`.
pub fn call_rel32(code: &mut Vec<u8>, base: usize, target: usize) {
    code.push(0xE8);
    let next_ip = base + code.len() + 4;
    code.extend_from_slice(&(target.wrapping_sub(next_ip) as i32).to_le_bytes());
}

/// `FF 15 addr` — call the function pointer stored at absolute `slot`.
pub fn call_slot(code: &mut Vec<u8>, slot: usize) {
    code.extend_from_slice(&[0xFF, 0x15]);
    code.extend_from_slice(&(slot as u32).to_le_bytes());
}

/// `FF 25 addr` — jump through the function pointer stored at `slot`.
pub fn jmp_slot(code: &mut Vec<u8>, slot: usize) {
    code.extend_from_slice(&[0xFF, 0x25]);
    code.extend_from_slice(&(slot as u32).to_le_bytes());
}

/// `A1 addr` — `mov eax, [addr]`.
pub fn mov_eax_mem(code: &mut Vec<u8>, addr: usize) {
    code.push(0xA1);
    code.extend_from_slice(&(addr as u32).to_le_bytes());
}

/// Register state for a game "usercall" function: the retail code passes
/// arguments in arbitrary registers (EAX/ECX/EDX/EBX/EDI), not on the stack.
/// `target` is the function to call; `result` receives its EAX return value.
#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct CallRegs {
    pub eax: u32,
    pub ecx: u32,
    pub edx: u32,
    pub ebx: u32,
    pub edi: u32,
    pub target: u32,
    pub result: u32,
}

/// Call `regs.target` with the given register values and return its EAX.
///
/// The thunk saves EBX/EBP/ESI/EDI, loads the five argument registers plus a
/// pointer to `CallRegs` into ESI, calls `[esi+20]` and stores EAX back into
/// `[esi+24]`.  This is safe because all game functions follow the MSVC
/// callee-saved convention (ESI/EDI/EBX/EBP survive the call).
pub unsafe fn call_with_regs(regs: &mut CallRegs) -> u32 {
    static STUB: OnceLock<usize> = OnceLock::new();
    let stub = *STUB.get_or_init(|| {
        alloc_code(|_| {
            let mut c: Vec<u8> = Vec::with_capacity(48);
            c.extend_from_slice(&[0x53, 0x55, 0x56, 0x57]); // push ebx,ebp,esi,edi
            c.extend_from_slice(&[0x8B, 0x74, 0x24, 0x14]); // mov esi,[esp+20]
            c.extend_from_slice(&[0x8B, 0x06]); // mov eax,[esi]
            c.extend_from_slice(&[0x8B, 0x4E, 0x04]); // mov ecx,[esi+4]
            c.extend_from_slice(&[0x8B, 0x56, 0x08]); // mov edx,[esi+8]
            c.extend_from_slice(&[0x8B, 0x5E, 0x0C]); // mov ebx,[esi+12]
            c.extend_from_slice(&[0x8B, 0x7E, 0x10]); // mov edi,[esi+16]
            c.extend_from_slice(&[0xFF, 0x56, 0x14]); // call dword ptr [esi+20]
            c.extend_from_slice(&[0x89, 0x46, 0x18]); // mov [esi+24],eax
            c.extend_from_slice(&[0x5F, 0x5E, 0x5D, 0x5B]); // pop edi,esi,ebp,ebx
            c.push(0xC3); // ret
            c
        })
        .unwrap_or(0)
    });
    if stub == 0 {
        return regs.eax;
    }
    let f: unsafe extern "C" fn(*mut CallRegs) -> u32 = std::mem::transmute(stub);
    let result = f(regs);
    regs.result = result;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_call_uses_the_final_base() {
        // A call at base+0 to target base+0x100: the instruction ends at
        // base+5, so the displacement is 0xfb.
        let mut code = Vec::new();
        let base = 0x2000_0000usize;
        call_rel32(&mut code, base, base + 0x100);
        assert_eq!(code[0], 0xE8);
        assert_eq!(i32::from_le_bytes(code[1..5].try_into().unwrap()), 0xfb);
        // The encoding is modulo 2^32, so it wraps across the 4 GiB boundary.
        let mut wrap = Vec::new();
        call_rel32(&mut wrap, 0xFFFF_FFF0, 0x0000_0020);
        assert_eq!(
            i32::from_le_bytes(wrap[1..5].try_into().unwrap()),
            0x2Bu32 as i32
        );
    }

    #[test]
    fn memory_operands_are_absolute_32_bit_addresses() {
        let mut code = Vec::new();
        call_slot(&mut code, 0x1234_5678);
        assert_eq!(&code[..2], &[0xFF, 0x15]);
        assert_eq!(&code[2..6], &0x1234_5678u32.to_le_bytes());
        let mut jump = Vec::new();
        jmp_slot(&mut jump, 0x0102_0304);
        assert_eq!(&jump[..2], &[0xFF, 0x25]);
        let mut load = Vec::new();
        mov_eax_mem(&mut load, 0x8765_4321);
        assert_eq!(load[0], 0xA1);
        assert_eq!(&load[1..5], &0x8765_4321u32.to_le_bytes());
    }

    #[test]
    fn text_stub_fields_are_byte_adjacent() {
        // The layout contract the link-time entry stubs depend on.
        assert_eq!(std::mem::size_of::<Addr>(), 4);
        let stub = TextStub {
            pre: [0x8Bu8, 0x04, 0x24],
            slot: Addr(std::ptr::null()),
            post: [0xC3u8],
        };
        assert_eq!(std::mem::size_of_val(&stub), 8);
        assert_eq!(
            unsafe { std::ptr::read_unaligned(std::ptr::addr_of!(stub.slot) as *const u8) },
            0
        );
    }
}
