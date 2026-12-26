//! Link-time `.text` entry stubs for the 32-bit `_THRASH_*@N` exports.
//!
//! The retail game calls these exports from its own code and the driver needs
//! the return address (and, for a few calls, the stack pointer) the game had
//! at the `call` instruction.  A plain Rust function cannot see that value:
//! its own prologue has already pushed a frame.  Each export is therefore a
//! small byte-level stub placed in `.text` as an ordinary Rust `static`:
//!
//! ```text
//! mov eax, [esp]        ; the game's return address
//! ...                   ; push callback arguments (caller first, cdecl)
//! call dword ptr [slot] ; absolute slot holding the Rust callback address
//! add esp, N
//! ret K                 ; stdcall cleanup of the K argument bytes
//! ```
//!
//! `slot` is the address of a `static` holding the callback pointer, so the
//! linker resolves both the byte displacement and the callback address; no
//! assembly syntax or runtime code generation is involved.
//!
//! On x86_64 the same exports are plain Rust functions (the old inline asm
//! wrappers only ever existed for the 32-bit retail ABI).

#![cfg(all(windows, target_arch = "x86"))]

use super::*;

macro_rules! entry_stub {
    ($slot:ident, $stub:ident, $export:literal, $callback:expr, $pre:expr, $post:expr) => {
        static $slot: crate::x86code::Addr = crate::x86code::Addr($callback as *const ());
        #[used]
        #[export_name = $export]
        #[link_section = ".text"]
        static $stub: crate::x86code::TextStub<[u8; $pre.len()], [u8; $post.len()]> =
            crate::x86code::TextStub {
                pre: $pre,
                slot: crate::x86code::Addr(&$slot as *const _ as *const ()),
                post: $post,
            };
    };
}

// mov eax,[esp] ; mov edx,esp ; push edx ; push eax ; call [slot]
const CAPTURE_CALLER_STACK: [u8; 9] = [0x8B, 0x04, 0x24, 0x89, 0xE2, 0x52, 0x50, 0xFF, 0x15];
// mov eax,[esp] ; push [esp+8] ; push [esp+8] ; push eax ; call [slot]
const CAPTURE_CALLER_2: [u8; 14] = [
    0x8B, 0x04, 0x24, 0xFF, 0x74, 0x24, 0x08, 0xFF, 0x74, 0x24, 0x08, 0x50, 0xFF, 0x15,
];
// mov eax,[esp] ; push [esp+0xC] x3 ; push eax ; call [slot]
const CAPTURE_CALLER_3: [u8; 18] = [
    0x8B, 0x04, 0x24, 0xFF, 0x74, 0x24, 0x0C, 0xFF, 0x74, 0x24, 0x0C, 0xFF, 0x74, 0x24, 0x0C, 0x50,
    0xFF, 0x15,
];
// mov eax,[esp] ; push [esp+0x10] x4 ; push eax ; call [slot]
const CAPTURE_CALLER_4: [u8; 22] = [
    0x8B, 0x04, 0x24, 0xFF, 0x74, 0x24, 0x10, 0xFF, 0x74, 0x24, 0x10, 0xFF, 0x74, 0x24, 0x10, 0xFF,
    0x74, 0x24, 0x10, 0x50, 0xFF, 0x15,
];
// mov eax,[esp] ; mov edx,ebp ; push [esp+0xC] x3 ; push edx ; push eax ; call [slot]
const CAPTURE_CALLER_EBP_3: [u8; 21] = [
    0x8B, 0x04, 0x24, 0x89, 0xEA, 0xFF, 0x74, 0x24, 0x0C, 0xFF, 0x74, 0x24, 0x0C, 0xFF, 0x74, 0x24,
    0x0C, 0x52, 0x50, 0xFF, 0x15,
];

entry_stub!(
    CLEARWINDOW_SLOT,
    CLEARWINDOW_STUB,
    "_THRASH_clearwindow@0",
    clearwindow_with_caller,
    CAPTURE_CALLER_STACK,
    [0x83, 0xC4, 0x08, 0xC2, 0x00, 0x00]
); // add esp,8 ; ret 0

entry_stub!(
    DRAWLINE_SLOT,
    DRAWLINE_STUB,
    "_THRASH_drawline@8",
    draw_line_with_caller,
    CAPTURE_CALLER_2,
    [0x83, 0xC4, 0x0C, 0xC2, 0x08, 0x00]
);

entry_stub!(
    DRAWLINESTRIP8_SLOT,
    DRAWLINESTRIP8_STUB,
    "_THRASH_drawlinestrip@8",
    draw_linestrip_with_caller,
    CAPTURE_CALLER_2,
    [0x83, 0xC4, 0x0C, 0xC2, 0x08, 0x00]
);

entry_stub!(
    DRAWLINESTRIP12_SLOT,
    DRAWLINESTRIP12_STUB,
    "_THRASH_drawlinestrip@12",
    draw_linestrip12_with_caller,
    CAPTURE_CALLER_2,
    [0x83, 0xC4, 0x0C, 0xC2, 0x0C, 0x00]
);

entry_stub!(
    DRAWTRI_SLOT,
    DRAWTRI_STUB,
    "_THRASH_drawtri@12",
    draw_tri_with_caller,
    CAPTURE_CALLER_3,
    [0x83, 0xC4, 0x10, 0xC2, 0x0C, 0x00]
);

entry_stub!(
    DRAWTRIFAN_SLOT,
    DRAWTRIFAN_STUB,
    "_THRASH_drawtrifan@8",
    draw_trifan_with_caller,
    CAPTURE_CALLER_2,
    [0x83, 0xC4, 0x0C, 0xC2, 0x08, 0x00]
);

entry_stub!(
    DRAWTRIMESH_SLOT,
    DRAWTRIMESH_STUB,
    "_THRASH_drawtrimesh@12",
    draw_trimesh_with_caller,
    CAPTURE_CALLER_3,
    [0x83, 0xC4, 0x10, 0xC2, 0x0C, 0x00]
);

entry_stub!(
    DRAWTRISTRIP_SLOT,
    DRAWTRISTRIP_STUB,
    "_THRASH_drawtristrip@8",
    draw_tristrip_with_caller,
    CAPTURE_CALLER_2,
    [0x83, 0xC4, 0x0C, 0xC2, 0x08, 0x00]
);

entry_stub!(
    DRAWLINEMESH_SLOT,
    DRAWLINEMESH_STUB,
    "_THRASH_drawlinemesh@12",
    draw_linemesh_with_caller,
    CAPTURE_CALLER_3,
    [0x83, 0xC4, 0x10, 0xC2, 0x0C, 0x00]
);

entry_stub!(
    DRAWSPRITE_SLOT,
    DRAWSPRITE_STUB,
    "_THRASH_drawsprite@8",
    drawsprite_with_caller,
    CAPTURE_CALLER_2,
    [0x83, 0xC4, 0x0C, 0xC2, 0x08, 0x00]
);

entry_stub!(
    DRAWSPRITEMESH_SLOT,
    DRAWSPRITEMESH_STUB,
    "_THRASH_drawspritemesh@12",
    drawspritemesh_with_caller,
    CAPTURE_CALLER_3,
    [0x83, 0xC4, 0x10, 0xC2, 0x0C, 0x00]
);

entry_stub!(
    DRAWQUAD_SLOT,
    DRAWQUAD_STUB,
    "_THRASH_drawquad@16",
    draw_quad_with_caller,
    CAPTURE_CALLER_4,
    [0x83, 0xC4, 0x14, 0xC2, 0x10, 0x00]
);

entry_stub!(
    DRAWQUADMESH_SLOT,
    DRAWQUADMESH_STUB,
    "_THRASH_drawquadmesh@12",
    draw_quadmesh_with_caller,
    CAPTURE_CALLER_EBP_3,
    [0x83, 0xC4, 0x14, 0xC2, 0x0C, 0x00]
);

// mov eax,[esp] ; mov edx,esp ; push edx ; push eax ; push value ; push key ; call [slot]
const CAPTURE_CALLER_STACK_2: [u8; 17] = [
    0x8B, 0x04, 0x24, 0x89, 0xE2, 0x52, 0x50, 0xFF, 0x74, 0x24, 0x10, 0xFF, 0x74, 0x24, 0x10, 0xFF,
    0x15,
];
entry_stub!(
    SETSTATE_SLOT,
    SETSTATE_STUB,
    "_THRASH_setstate@8",
    setstate_with_caller,
    CAPTURE_CALLER_STACK_2,
    [0x83, 0xC4, 0x10, 0xC2, 0x08, 0x00]
);

// mov eax,[esp] ; mov edx,esp ; push kind ; push edx ; push eax ; call [slot]
const CAPTURE_CALLER_STACK_1: [u8; 13] = [
    0x8B, 0x04, 0x24, 0x89, 0xE2, 0xFF, 0x74, 0x24, 0x04, 0x52, 0x50, 0xFF, 0x15,
];
entry_stub!(
    SYNC_SLOT,
    SYNC_STUB,
    "_THRASH_sync@4",
    sync_with_caller,
    CAPTURE_CALLER_STACK_1,
    [0x83, 0xC4, 0x0C, 0xC2, 0x04, 0x00]
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stubs_encode_the_documented_instruction_shapes() {
        assert_eq!(CAPTURE_CALLER_STACK.len(), 9);
        assert_eq!(&CAPTURE_CALLER_STACK[..3], &[0x8B, 0x04, 0x24]); // mov eax,[esp]
        assert_eq!(CAPTURE_CALLER_2.len(), 14);
        assert_eq!(CAPTURE_CALLER_3.len(), 18);
        assert_eq!(CAPTURE_CALLER_4.len(), 22);
        assert_eq!(CAPTURE_CALLER_EBP_3.len(), 21);
        assert_eq!(CAPTURE_CALLER_STACK_2.len(), 17);
        assert_eq!(CAPTURE_CALLER_STACK_1.len(), 13);
        // Every stub calls through an absolute slot.
        for (bytes, len) in [
            (&CAPTURE_CALLER_STACK[..], CAPTURE_CALLER_STACK.len()),
            (&CAPTURE_CALLER_2[..], CAPTURE_CALLER_2.len()),
            (&CAPTURE_CALLER_3[..], CAPTURE_CALLER_3.len()),
            (&CAPTURE_CALLER_4[..], CAPTURE_CALLER_4.len()),
            (&CAPTURE_CALLER_EBP_3[..], CAPTURE_CALLER_EBP_3.len()),
            (&CAPTURE_CALLER_STACK_2[..], CAPTURE_CALLER_STACK_2.len()),
            (&CAPTURE_CALLER_STACK_1[..], CAPTURE_CALLER_STACK_1.len()),
        ] {
            assert_eq!(&bytes[len - 2..], &[0xFF, 0x15]);
        }
    }

    #[test]
    fn entry_stub_layout_is_pre_slot_post() {
        // The export statics must expand to pre + 4-byte slot + post with no
        // padding; otherwise the call displacement would land mid-instruction.
        let stub = crate::x86code::TextStub {
            pre: CAPTURE_CALLER_STACK,
            slot: crate::x86code::Addr(std::ptr::null()),
            post: [0x83u8, 0xC4, 0x08, 0xC2, 0x00, 0x00],
        };
        assert_eq!(
            std::mem::size_of_val(&stub),
            CAPTURE_CALLER_STACK.len() + 4 + 6
        );
    }
}
