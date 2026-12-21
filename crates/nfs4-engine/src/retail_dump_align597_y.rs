//! Round 597 Batch Y -- dump-numeric alignment of eight high-caller helpers.
//!
//! Evidence is limited to Hex-Rays decompilation
//! (`re/decompiled/all/...`), the matching x86-32 disassembly of
//! `re/ida/bin/nfs4.exe` (image base `0x400000`), the five sparse full-process
//! dumps `build/rdc/{pairfinal,gstatecheck,gstatecheck2,inputlive,inputlive2}.full.bin`,
//! the two extra full-process dumps
//! (`build/recon/agent_round594/capture_A/attempt6/dialog_snapshot.full.bin`,
//! `build/recon/agent_round595/capture_C/pause_snapshot.full.bin`) and
//! `docs/data/pairfinal_state.json`.  No reference image, MAE or SSIM input is
//! used.
//!
//! All VAs are translated through each dump's `*.full.bin.ranges.json`
//! sidecar; the sparse full-process dumps are *not* mmap-indexed by VA.
//!
//! | function | status | dump observation |
//! |---|---|---|
//! | `sub_4690D0` | verified | `dword_9E8008` = vulkana base + `_THRASH_talloc@20` RVA (`0x71A60/0x721D0/0x717D0`), code matches the exported wrapper (`ret 0x14`); `dword_9E8004` is `_THRASH_tupdate@12` (`0x71BB0/0x72320/0x71920`); all seven dumps contain the same 44-byte body that pushes `[ebp+0x18]..[ebp+8]` and calls `[0x9E8008]` |
//! | `sub_538150` | verified | all seven dumps: `dword_8287C0=8` (bit0=0 -> `sub_5344E0` branch), `dword_8287C8=1`, `dword_9E7FDC` = vulkana base + `_THRASH_window@4` RVA, `dword_9E8010` = vulkana base + `_THRASH_clearwindow@0` RVA |
//! | `sub_548640` | verified | all seven dumps: `dword_5C39B0=1` (the value the wrapper saves/restores) and `dword_5C3958=1`; the 30-byte body references `0x5C39B0` three times; all 8 direct call sites set `EDX=0x10` |
//! | `sub_5663E4` | verified | `dword_A11230[0]` = parent `dword_9E6FC4[0]` object `+0x3C0`; `dword_A11230[1..31]=0`; entry `+0x14` (`608/1156/692/912/480/1100/724`) and callback `+0x20=0x549D80` in all seven dumps; `+0x18` points back to the entry, `+0x1C=0x549D64` |
//! | `sub_5469D0` | verified | all seven dumps: IAT `0x58F634` = `KERNEL32!SetEvent` (`0x761A32F0` in the five RDC dumps, `0x767332F0` in dialog/pause); pool event handles `*(u32*)*(u32*)0x9E9510 = 0xBA0/0xB04/0xACC/0xAD4`; timer event handles `dword_6813C0 = 0xDB8/0xD1C/0xCF0/0xD40`; `dword_5C6210=0` |
//! | `sub_5699A0` | verified | all seven dumps: the 7 code bytes are `52 89 C2 FF 12 5A C3` (`push edx; mov edx,eax; call [edx]; pop edx; ret`); `vsscanf_` (`0x54D9F0`) loads `cget_string_=0x54D9C0` and `uncget_string_=0x54D9EC` as the first two fields of the 0x14-byte scan source; `cget_string_` reads the next byte via `[eax+8]` and sets flag bit 1 (0x02) at `+16` at EOF |
//! | `sub_54F8C0` | verified | all seven dumps: `dword_9EDAA8` (`hWnd` symbol, 4 bytes, `.bss`) is nonzero and differs per process: `0x00260594/0x00ED0200/0x004F068A/0x08F105FE/0x03AE074C/0x027F0CEE/0x0CEB0750`; the 6 code bytes are `A1 A8 DA 9E 00 C3` and `sub_54EAD0` stores `hWnd` after `sub_54E920` |
//! | `sub_545940` | verified | all seven dumps: the `dword_9E6FC4[0]` stream object is preceded by the 16-byte header `[0x424D, 0x3329C, ...]` (magic 16973 from `sub_545560`, size = requested allocation `0x3329C = 209564`), so `*(u32*)(ptr-12)=0x3329C` for all seven dumps and `+0x3C0` later holds `dword_A11230[0]` |
//!
//! Python re-reader: `build/recon/agent_round597/batch_y/verify_dump_align597_y.py`.
//! The unit tests inline the dump-observed words; the sparse full-process
//! dumps are not part of the repository/CI.

#![allow(dead_code)]

/// The seven dumps used by the per-dump constant arrays, in array order:
/// five `build/rdc/*.full.bin` dumps followed by the dialog and pause captures.
pub const R597_DUMP_NAMES: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog594",
    "pause595",
];

// ===========================================================================
// Shared THRASH driver facts (used by sub_4690D0 and sub_538150)
// ===========================================================================
//
// `sub_55A580` resolves the driver exports once with GetProcAddress:
//   0x9E8008 <- "_THRASH_talloc@20"   (5 args, 20 bytes)
//   0x9E8004 <- "_THRASH_tupdate@12"  (3 args, 12 bytes)
//   0x9E7FDC <- "_THRASH_window@4"    (1 arg,   4 bytes)
//   0x9E8010 <- "_THRASH_clearwindow@0"
// `sub_573950` restores the same globals from the 35-dword driver slot table
// (`dword_5C3D3C`/`dword_5C3D40`/`dword_5C3D48`).
//
// All seven dumps load a `vulkana.dll` built from the same source: for the
// `0x11D000` image size import (`gstatecheck` etc.) the dump pointers are
// exactly `base + export RVA` of the local `build/game_test/drivers/vulkan/vulkana.dll`.
// The `0x11C000` (pairfinal) and `0x115000` (dialog594/pause595) builds shift
// the export RVAs, but the code at the pointer has the same 22-byte wrapper
// prefix, the same argument-load sequence and the same `ret 0x14`/`ret 4`
// epilogue as the exported functions (checked by the Python verifier across
// every dump).  There is one talloc/tupdate/window slot per process, so these
// are the only possible targets of the indirect calls.

/// `vulkana.dll` module base in each dump (`*.full.modules.json`).
pub const R597_VULKANA_BASES: [u32; 7] = [
    0x7122_0000,
    0x7347_0000,
    0x7347_0000,
    0x7347_0000,
    0x7347_0000,
    0x7319_0000,
    0x7319_0000,
];

/// `vulkana.dll` SizeOfImage in each dump (`*.full.modules.json`).
pub const R597_VULKANA_IMAGE_SIZES: [u32; 7] = [
    0x0011_C000,
    0x0011_D000,
    0x0011_D000,
    0x0011_D000,
    0x0011_D000,
    0x0011_5000,
    0x0011_5000,
];

/// `dword_9E8008`, the talloc function pointer.
pub const R597_9E8008_VA: u32 = 0x009E_8008;
/// `dword_9E8004`, the tupdate function pointer.
pub const R597_9E8004_VA: u32 = 0x009E_8004;
/// `dword_9E7FDC`, the window function pointer.
pub const R597_9E7FDC_VA: u32 = 0x009E_7FDC;
/// `dword_9E8010`, the clearwindow function pointer.
pub const R597_9E8010_VA: u32 = 0x009E_8010;
/// `dword_8287C0`, bit 0 selects whether `sub_538150` falls through to `sub_5344E0`.
pub const R597_8287C0_VA: u32 = 0x0082_87C0;
/// `dword_8287C8`, the argument `sub_5344E0` passes to `sub_469170(4, arg)`.
pub const R597_8287C8_VA: u32 = 0x0082_87C8;

/// `dword_9E8008` values in the seven dumps (raw reads).
pub const R597_TALLOC_PTRS: [u32; 7] = [
    0x7129_1A60,
    0x734E_21D0,
    0x734E_21D0,
    0x734E_21D0,
    0x734E_21D0,
    0x7320_17D0,
    0x7320_17D0,
];

/// `dword_9E8004` values in the seven dumps.
pub const R597_TUPDATE_PTRS: [u32; 7] = [
    0x7129_1BB0,
    0x734E_2320,
    0x734E_2320,
    0x734E_2320,
    0x734E_2320,
    0x7320_1920,
    0x7320_1920,
];

/// `dword_9E7FDC` values in the seven dumps.
pub const R597_WINDOW_PTRS: [u32; 7] = [
    0x7129_1CB0,
    0x734E_2420,
    0x734E_2420,
    0x734E_2420,
    0x734E_2420,
    0x7320_1A20,
    0x7320_1A20,
];

/// `dword_9E8010` values in the seven dumps.
pub const R597_CLEARWINDOW_PTRS: [u32; 7] = [
    0x7122_11D0,
    0x7347_11D0,
    0x7347_11D0,
    0x7347_11D0,
    0x7347_11D0,
    0x7319_11D0,
    0x7319_11D0,
];

/// The talloc pointer minus the vulkana base, i.e. the per-build export RVA.
pub const R597_TALLOC_RVAS: [u32; 7] = [
    0x0007_1A60,
    0x0007_21D0,
    0x0007_21D0,
    0x0007_21D0,
    0x0007_21D0,
    0x0007_17D0,
    0x0007_17D0,
];

/// The tupdate pointer minus the vulkana base.
pub const R597_TUPDATE_RVAS: [u32; 7] = [
    0x0007_1BB0,
    0x0007_2320,
    0x0007_2320,
    0x0007_2320,
    0x0007_2320,
    0x0007_1920,
    0x0007_1920,
];

/// The window pointer minus the vulkana base.
pub const R597_WINDOW_RVAS: [u32; 7] = [
    0x0007_1CB0,
    0x0007_2420,
    0x0007_2420,
    0x0007_2420,
    0x0007_2420,
    0x0007_1A20,
    0x0007_1A20,
];

/// The clearwindow pointer minus the vulkana base.
pub const R597_CLEARWINDOW_RVAS: [u32; 7] = [0x0000_11D0; 7];

/// Export RVAs in the locally available `0x11D000`-image vulkana build
/// (`build/game_test/drivers/vulkan/vulkana.dll`).  The Python verifier reads
/// the PE export directory and checks these numbers against the real names.
pub const R597_KNOWN_TALLOC_EXPORT_RVA: u32 = 0x0007_21D0;
pub const R597_KNOWN_TUPDATE_EXPORT_RVA: u32 = 0x0007_2320;
pub const R597_KNOWN_WINDOW_EXPORT_RVA: u32 = 0x0007_2420;
pub const R597_KNOWN_CLEARWINDOW_EXPORT_RVA: u32 = 0x0000_11D0;

/// The 22 fixed bytes of the `_THRASH_talloc@20` / `_THRASH_window@4` wrappers
/// (SEH frame prologue shared by both; the next dword is a relocated handler).
pub const R597_THRASH_WRAPPER_PREFIX: [u8; 22] = [
    0x55, 0x89, 0xE5, 0x53, 0x57, 0x56, 0x83, 0xEC, 0x10, 0x89, 0x65, 0xE4, 0xC7, 0x45, 0xF0, 0xFF,
    0xFF, 0xFF, 0xFF, 0xC7, 0x45, 0xEC,
];
/// talloc wrapper argument loads at wrapper offset 26..35: `[ebp+8]`, `[ebp+0xC]`, `[ebp+0x10]`.
pub const R597_TALLOC_WRAPPER_ARGS: [u8; 9] =
    [0x8B, 0x45, 0x08, 0x8B, 0x4D, 0x0C, 0x8B, 0x55, 0x10];
/// window wrapper argument load at wrapper offset 26..32: `[ebp+8]` then `lea ecx,[ebp-0x18]`.
pub const R597_WINDOW_WRAPPER_ARGS: [u8; 6] = [0x8B, 0x45, 0x08, 0x8D, 0x4D, 0xE8];
/// tupdate wrapper argument loads at wrapper offset 26..35: `eax=[ebp+8]`,
/// `edx=[ebp+0x10]`, `ecx=[ebp+0x0C]` (different load order from talloc).
pub const R597_TUPDATE_WRAPPER_ARGS: [u8; 9] =
    [0x8B, 0x45, 0x08, 0x8B, 0x55, 0x10, 0x8B, 0x4D, 0x0C];
/// `ret 0x14` at talloc wrapper offset `0x5D` (pops the five stdcall arguments).
pub const R597_TALLOC_RET_OFFSET: usize = 0x5D;
pub const R597_TALLOC_RET_BYTES: [u8; 3] = [0xC2, 0x14, 0x00];
/// `ret 4` at window wrapper offset `0x56` (pops the single stdcall argument).
pub const R597_WINDOW_RET_OFFSET: usize = 0x56;
pub const R597_WINDOW_RET_BYTES: [u8; 3] = [0xC2, 0x04, 0x00];
/// `ret 0xC` at tupdate wrapper offset `0x5A` (pops the three stdcall arguments).
pub const R597_TUPDATE_RET_OFFSET: usize = 0x5A;
pub const R597_TUPDATE_RET_BYTES: [u8; 3] = [0xC2, 0x0C, 0x00];

/// `dword_8287C0` in all seven dumps: `8`, so bit 0 is clear and `sub_538150`
/// calls `sub_5344E0` (and returns its EAX), discarding the `window(2)` result.
pub const R597_8287C0_VALUES: [u32; 7] = [8; 7];
/// `dword_8287C8` in all seven dumps: `1`.
pub const R597_8287C8_VALUES: [u32; 7] = [1; 7];

// ===========================================================================
// 1. sub_4690D0 @ 0x004690D0 -- five-argument stdcall thunk to _THRASH_talloc
// ===========================================================================
//
// Entire body (44 bytes, 0x004690D0..0x004690FC):
//   push ebp; mov ebp,esp; sub esp,4
//   push [ebp+0x18]; push [ebp+0x14]; push [ebp+0x10]; push [ebp+0x0C]; push [ebp+0x08]
//   call dword ptr [0x9E8008]
//   mov [ebp-4],eax; mov eax,[ebp-4]; mov esp,ebp; pop ebp; ret 0x14
// so the five caller arguments are passed through in the same order and EAX is
// returned through a stack temporary.  Hex-Rays prints `return dword_9E8008(...)`.
//
// The indirect slot is `_THRASH_talloc@20` -> `(width, height, format, palette, state)`
// per docs/THRASH_API.md.  Direct call sites and their stack argument patterns
// (all resolved from the `E8 rel32` operands, validated by linear disassembly):
//   0x4D1883  (w, h, 2, 4, 0)      0x4E8276  (64, 64, 4, 0, 0)
//   0x533457  (w, h, 2, 4, 0)      0x5334A3  (w, h, dynamic_fmt, 0, 0)
//   0x53395C  (u16 w, u16 h, 7, 0, 0)   0x5339B3 (u16 w, u16 h, 2, 4, 0)
//   0x534ABC  (side, side, struct_fmt, 0, 0)
//   0x534B5D  (w, h, dynamic_fmt, 0, 0)
//   0x53536F  (w, w, dynamic_fmt, 0, 0)
//   0x53E6B0  (32, 32, dynamic_fmt, 0, 0)
// Every successfully created handle is subsequently passed to `dword_9E8004`
// = `_THRASH_tupdate@12` (three args), confirming the talloc identity.

/// `dword_9E8008` in all seven dumps resolves to the talloc wrapper.
pub fn r597_4690d0(
    width: u32,
    height: u32,
    format: u32,
    palette: u32,
    state: u32,
    mut talloc: impl FnMut(u32, u32, u32, u32, u32) -> u32,
) -> u32 {
    talloc(width, height, format, palette, state)
}

/// Exact 44-byte `sub_4690D0` body, identical in all seven dumps.
pub const R597_4690D0_CODE: [u8; 44] = [
    0x55, 0x89, 0xE5, 0x83, 0xEC, 0x04, 0x8B, 0x45, 0x18, 0x50, 0x8B, 0x45, 0x14, 0x50, 0x8B, 0x45,
    0x10, 0x50, 0x8B, 0x45, 0x0C, 0x50, 0x8B, 0x45, 0x08, 0x50, 0xFF, 0x15, 0x08, 0x80, 0x9E, 0x00,
    0x89, 0x45, 0xFC, 0x8B, 0x45, 0xFC, 0x89, 0xEC, 0x5D, 0xC2, 0x14, 0x00,
];

/// The talloc slot immediate inside `R597_4690D0_CODE` (`FF 15 <disp32>` at 26..32).
pub const R597_4690D0_SLOT_IMMEDIATE_OFFSET: usize = 28;
/// Concrete arguments of the `sub_4E80D0` call site at `0x004E8276` (64x64, format 4).
pub const R597_4690D0_TILE_CALL_ARGS: [u32; 5] = [64, 64, 4, 0, 0];
/// Concrete arguments of the `sub_53E520` call site at `0x0053E6B0` (32x32; the
/// format is the dynamic `v17` value, here shown as 0 only for the pure thunk test).
pub const R597_4690D0_32X32_CALL_ARGS: [u32; 5] = [32, 32, 0, 0, 0];

// ===========================================================================
// 2. sub_538150 @ 0x00538150 -- window(2), then clear/reset when flag bit 0 is clear
// ===========================================================================
//
// asm 0x00538150..0x0053816F (31 bytes):
//   push ecx; push edx; push ebp; mov ebp,esp
//   push 2; call dword ptr [0x9E7FDC]            ; EAX = window(2)
//   test byte ptr [0x8287C0], 1
//   jne 0x53816B                                ; bit 0 set -> keep window(2) result
//   call 0x5344E0
//   0x53816B: pop ebp; pop edx; pop ecx; ret
//
// Hex-Rays: `result = dword_9E7FDC(2); if ((dword_8287C0 & 1)==0) return sub_5344E0(); return result;`
// `sub_5344E0` is the reset path: `sub_469170(4, dword_8287C8); dword_9E8010();
// return sub_469170(4, 0);` i.e. set state 4/1, clearwindow, state 4/0.
// All seven dumps have 0x8287C0=8 and 0x8287C8=1, so the taken branch calls
// `sub_5344E0`: window(2) is still called first (its EAX gets overwritten by
// the reset path's return), and the function returns sub_5344E0's result.
// The 12 direct call sites (8 distinct caller functions) are all argumentless.

/// `sub_538150`: call `window(2)`; when bit 0 of `dword_8287C0` is clear, call
/// `reset` and return its value, otherwise return the `window(2)` value.
pub fn r597_538150(
    flag_8287c0: u32,
    mut window: impl FnMut(u32) -> u32,
    mut reset: impl FnMut() -> u32,
) -> u32 {
    let result = window(2);
    if (flag_8287c0 & 1) == 0 {
        return reset();
    }
    result
}

/// Exact 31-byte `sub_538150` body, identical in all seven dumps.
pub const R597_538150_CODE: [u8; 31] = [
    0x51, 0x52, 0x55, 0x89, 0xE5, 0x6A, 0x02, 0xFF, 0x15, 0xDC, 0x7F, 0x9E, 0x00, 0xF6, 0x05, 0xC0,
    0x87, 0x82, 0x00, 0x01, 0x75, 0x05, 0xE8, 0x75, 0xC3, 0xFF, 0xFF, 0x5D, 0x5A, 0x59, 0xC3,
];
/// `window` slot immediate inside `R597_538150_CODE` (`FF 15 <disp32>` at 7..13).
pub const R597_538150_SLOT_IMMEDIATE_OFFSET: usize = 9;
/// `jne +5` skip offset and the `call sub_5344E0` right after it.
pub const R597_538150_JNE_OFFSET: usize = 20;
pub const R597_538150_CALL_OFFSET: usize = 22;
/// `test byte ptr [0x8287C0],1` begins at code offset 13.
pub const R597_538150_TEST_OFFSET: usize = 13;

// ===========================================================================
// 3. sub_548640 @ 0x00548640 -- save/zero/restore dword_5C39B0 around sub_548540
// ===========================================================================
//
// asm 0x00548640..0x0054865E (30 bytes):
//   push ebx; push ecx
//   xor ebx,ebx
//   mov ecx, dword ptr [0x5C39B0]        ; saved value (Hex-Rays loses this into v3)
//   mov dword ptr [0x5C39B0], ebx        ; zero while sub_548540 runs
//   call 0x548540                        ; EAX=a1 (path), EDX=a2 (flags)
//   mov dword ptr [0x5C39B0], ecx        ; restore saved value
//   pop ecx; pop ebx; ret                ; EAX still the callee's result
//
// Hex-Rays prints `dword_5C39B0 = 0; result = sub_548540(a1,a2); dword_5C39B0 = v3;`
// where `v3` is the pre-call value held in ECX.  `sub_548540` looks up a file's
// size/date via sub_564690 and allocates/loads with sub_545990(path, size, a2);
// the flag is read as the "retry/second-chance" bit by 551970/sub_5517B0 (a4)
// and causes a failed allocation to increment dword_5C39A4 only when nonzero.
// Therefore this wrapper marks the inner lookup as the primary attempt.
//
// Direct call-site scan: 8 calls in 8 functions, and all 8 set EDX=0x10 before
// the call: 0x43DB25, 0x484E56, 0x484FD3, 0x485123, 0x485294, 0x4854D3,
// 0x485744, 0x53DB34.  The dumps are at rest with dword_5C39B0=1 (saved and
// restored by the wrapper) and dword_5C3958=1.

/// `dword_5C39B0`, the primary/retry-load flag saved and restored by sub_548640.
pub const R597_5C39B0_VA: u32 = 0x005C_39B0;
/// `dword_5C3958`, read by `sub_548660`/`sub_551B00`; also 1 in every dump.
pub const R597_5C3958_VA: u32 = 0x005C_3958;
/// `dword_5C39B0` in all seven dumps: the value the wrapper must restore.
pub const R597_5C39B0_VALUES: [u32; 7] = [1; 7];
/// `dword_5C3958` in all seven dumps.
pub const R597_5C3958_VALUES: [u32; 7] = [1; 7];

/// EDX at every direct `sub_548640` call site.
pub const R597_548640_CALLER_EDX: u32 = 0x10;
/// Number of direct call instructions to `sub_548640` (8 distinct caller functions).
pub const R597_548640_CALLSITE_COUNT: usize = 8;

/// `sub_548640`: save `retry_flag`, zero it for the duration of
/// `lookup(flags, flag_during_call)`, restore it, and return the lookup's EAX.
pub fn r597_548640(
    retry_flag: &mut u32,
    flags: u32,
    mut lookup: impl FnMut(u32, u32) -> u32,
) -> u32 {
    let saved = *retry_flag;
    *retry_flag = 0;
    let result = lookup(flags, *retry_flag);
    *retry_flag = saved;
    result
}

/// Exact 30-byte `sub_548640` body, identical in all seven dumps.
pub const R597_548640_CODE: [u8; 30] = [
    0x53, 0x51, 0x31, 0xDB, 0x8B, 0x0D, 0xB0, 0x39, 0x5C, 0x00, 0x89, 0x1D, 0xB0, 0x39, 0x5C, 0x00,
    0xE8, 0xEB, 0xFE, 0xFF, 0xFF, 0x89, 0x0D, 0xB0, 0x39, 0x5C, 0x00, 0x59, 0x5B, 0xC3,
];
/// `mov ecx,[0x5C39B0]` disp32 at code offset 6..10.
pub const R597_548640_SAVE_IMM_OFFSET: usize = 6;
/// `mov [0x5C39B0],ebx` disp32 at code offset 12..16.
pub const R597_548640_ZERO_IMM_OFFSET: usize = 12;
/// `mov [0x5C39B0],ecx` disp32 at code offset 23..27.
pub const R597_548640_RESTORE_IMM_OFFSET: usize = 23;

// ===========================================================================
// 4. sub_5663E4 @ 0x005663E4 -- decrement stream count and optional callback
// ===========================================================================
//
// asm 0x005663E4..0x005663FC (24 bytes):
//   push ecx
//   mov ecx, dword ptr [eax*4 + 0xA11230]    ; entry = table[index]
//   sub dword ptr [ecx+0x14], edx             ; entry.pending -= amount (wrapping u32)
//   cmp dword ptr [ecx+0x20], 0
//   jne 0x5663F7
//   pop ecx; ret                              ; return EAX (== index)
// 0x5663F7:
//   call dword ptr [ecx+0x20]                 ; no stack arguments pushed
//   pop ecx; ret                              ; EAX = callback result
//
// Important Hex-Rays correction: Hex-Rays prints
// `return (*(int (__cdecl **)(int))(v3 + 32))(a3);` with `a3` (the ECX argument of
// sub_5663E4) passed on the stack.  The machine code has NO push before the call:
// the callback is an `__usercall` and sees EAX=index, EDX=amount, ECX=entry.
// The observed callback `0x549D80` is declared `void __usercall sub_549D80(int
// a1@<eax>, unsigned int a2@<edx>)` and indeed reads EAX as index / EDX as amount
// (it looks up dword_9E6FC4[byte_at_9E7041_plus_index>>24], then returns amount
// to the ring queue).  `0x549D64` at entry+0x1C is the other callback (called by
// sub_566348 with a3).
//
// Table layout from sub_565E18: 32 slots; it also sets +24=parent EAX (`v17`),
// +28=a4, +32=a3, +8=u16 entry count, +0 first word, and sub_565EC4 clears
// +4/+10/+14/+16/+20 and stores +36=*a2.  In all seven dumps slot 0 is the only
// non-null slot, and slot0 is *inside* the 0x3329C-byte stream object at
// dword_9E6FC4[0] (delta exactly 0x3C0); entry+0x18 points back to itself,
// entry+0x14 equals the observed pending counter, entry+0x20=0x549D80.

/// `dword_A11230[0..32]`, the 32-slot stream entry table.
pub const R597_A11230_VA: u32 = 0x00A1_1230;
/// `dword_9E6FC4[0]`, the owning 0x3329C-byte stream object.
pub const R597_9E6FC4_VA: u32 = 0x009E_6FC4;
/// `sub_5663E4(index, amount, a3)`: the per-entry decremented field at +0x14.
pub const R597_5663E4_PENDING_OFFSET: u32 = 0x14;
/// The non-null callback invoked when this dword is nonzero.
pub const R597_5663E4_CALLBACK20_OFFSET: u32 = 0x20;
/// The sibling callback pointer at entry+0x1C (`sub_549D64`).
pub const R597_5663E4_CALLBACK1C_OFFSET: u32 = 0x1C;
/// The entry's back-pointer to itself at +0x18.
pub const R597_5663E4_SELF_OFFSET: u32 = 0x18;
/// Slot table size used by `sub_565E18`/`sub_587EC0` (`v8 >= 32 -> -9`).
pub const R597_5663E4_TABLE_SLOTS: usize = 32;
/// Only slot 0 is populated in every dump.
pub const R597_5663E4_NONZERO_SLOTS: usize = 1;

/// `dword_A11230[0]` in the seven dumps (the only non-null entry).
pub const R597_5663E4_ENTRY0_PTRS: [u32; 7] = [
    0x0536_EB20,
    0x029D_EB20,
    0x02A8_EB20,
    0x029F_EB20,
    0x029D_EB20,
    0x029D_EB20,
    0x0295_EB20,
];
/// `dword_9E6FC4[0]` in the seven dumps (parent object of the slot-0 entry).
pub const R597_5663E4_OBJECT_PTRS: [u32; 7] = [
    0x0536_E760,
    0x029D_E760,
    0x02A8_E760,
    0x029F_E760,
    0x029D_E760,
    0x029D_E760,
    0x0295_E760,
];
/// `entry - object` in all seven dumps.
pub const R597_5663E4_ENTRY_DELTA: u32 = 0x3C0;
/// `*(u32*)(object+12)` in all seven dumps: the stream index passed by callers.
pub const R597_5663E4_STREAM_INDEX: [u32; 7] = [0; 7];
/// Entry +0x14 pending counters in the seven dumps.
pub const R597_5663E4_PENDING14: [u32; 7] = [608, 1156, 692, 912, 480, 1100, 724];
/// Entry +0x20 callback pointers in the seven dumps (`sub_549D80`).
pub const R597_5663E4_CALLBACK20: [u32; 7] = [0x0054_9D80; 7];
/// Entry +0x1C callback pointers in the seven dumps (`sub_549D64`).
pub const R597_5663E4_CALLBACK1C: [u32; 7] = [0x0054_9D64; 7];
/// Entry +0x10 (bytes read/progress) in the seven dumps.
pub const R597_5663E4_PROGRESS16: [u32; 7] =
    [176400, 176400, 176400, 177884, 177884, 173460, 174944];
/// Entry +0x08..+0x0E u16 words in the seven dumps: (max, read_idx, cur_idx, pending_entries).
pub const R597_5663E4_INDEX_WORDS: [[u16; 4]; 7] = [
    [300, 136, 135, 120],
    [300, 126, 125, 120],
    [300, 126, 125, 120],
    [300, 192, 191, 121],
    [300, 192, 191, 121],
    [300, 241, 240, 118],
    [300, 142, 141, 119],
];
/// Entry +0x00 dwords in the seven dumps.
pub const R597_5663E4_HEAD0: [u32; 7] = [1255, 1255, 1288, 1255, 1255, 65, 1453];

/// `sub_5663E4`: if the entry has a callback, invoke it with `(index, amount)`
/// (the callback's EAX is returned); otherwise `index` is returned.  The entry's
/// u32 at +0x14 is always decremented by `amount` with wrapping arithmetic.
pub fn r597_5663e4(
    entry: &mut R597StreamEntry,
    index: u32,
    amount: u32,
    mut callback: impl FnMut(u32, u32) -> u32,
) -> u32 {
    entry.count_at_14 = entry.count_at_14.wrapping_sub(amount);
    if entry.callback_at_20 != 0 {
        callback(index, amount)
    } else {
        index
    }
}

/// The two fields of a `dword_A11230` entry that `sub_5663E4` touches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R597StreamEntry {
    pub count_at_14: u32,
    pub callback_at_20: u32,
}

/// Exact 24-byte `sub_5663E4` body, identical in all seven dumps.
pub const R597_5663E4_CODE: [u8; 24] = [
    0x51, 0x8B, 0x0C, 0x85, 0x30, 0x12, 0xA1, 0x00, 0x29, 0x51, 0x14, 0x83, 0x79, 0x20, 0x00, 0x75,
    0x02, 0x59, 0xC3, 0xFF, 0x51, 0x20, 0x59, 0xC3,
];
/// `sub dword ptr [ecx+0x14],edx` begins at code offset 8.
pub const R597_5663E4_SUB_OFFSET: usize = 8;
/// `cmp dword ptr [ecx+0x20],0` begins at code offset 11.
pub const R597_5663E4_CMP_OFFSET: usize = 11;
/// `call dword ptr [ecx+0x20]` begins at code offset 19.
pub const R597_5663E4_CALL_OFFSET: usize = 19;

// ===========================================================================
// 5. sub_5469D0 @ 0x005469D0 -- SetEvent(EDX) with ECX/EDX preserved
// ===========================================================================
//
// asm 0x005469D0..0x005469ED (29 bytes):
//   mov eax,edx; lea eax,[eax+0]; lea edx,[edx+0]; mov eax,eax   ; nop padding
//   push ecx; push edx; push eax   ; EAX=EDX=handle; the extra pushes restore ECX/EDX
//   call dword ptr cs:[0x58F634]   ; KERNEL32!SetEvent(stdcall, 1 arg)
//   pop edx; pop ecx; ret          ; EAX = SetEvent BOOL
//
// Hex-Rays names this `return delay_();` because it cannot model the
// `__usercall` EDX argument/void prototype; the IAT entry 0x58F634 is the
// KERNEL32 `SetEvent` import (checked in the PE import table).  Three caller
// groups pass the EDX handle:
//   * 0x553C40/0x553FB0/0x554080/0x554150/0x554240: `EDX = **(u32**)0x9E9510`
//     (the pool's event handle, created by CreateEventA in sub_5469B0);
//   * 0x459DF0/0x459E10: `EDX = dword_6813C0` (timer event created by 0x459DD0);
//   * 0x564590: `EDX = dword_5C6210` (only after event creation; the dump is at rest
//     with 0x5C6210=0 and 0x5C6208=0, so that path is not active in the dumps).
// The remaining direct call sites (0x553C67, 0x55405D, 0x55412B, 0x5541D4,
// 0x5542C3) are the pool ones.  All seven dumps show the same IAT value per
// group and nonzero pool/timer handles.

/// `dword_58F634` (IAT slot for KERNEL32!SetEvent).
pub const R597_SETEVENT_IAT_VA: u32 = 0x0058_F634;
/// IAT slot values in the seven dumps: two ASLR loads of KERNEL32!SetEvent.
pub const R597_SETEVENT_IAT_VALUES: [u32; 7] = [
    0x761A_32F0,
    0x761A_32F0,
    0x761A_32F0,
    0x761A_32F0,
    0x761A_32F0,
    0x7673_32F0,
    0x7673_32F0,
];
/// `dword_9E9510`, the pool pointer in the seven dumps.
pub const R597_9E9510_POOL_PTRS: [u32; 7] = [
    0x052E_E0B0,
    0x0295_E0B0,
    0x02A0_E0B0,
    0x0297_E0B0,
    0x0295_E0B0,
    0x0295_E0B0,
    0x028D_E0B0,
];
/// `**(u32**)0x9E9510`: the pool event handle passed in EDX from five call sites.
pub const R597_SETEVENT_POOL_HANDLES: [u32; 7] =
    [0x0BA0, 0x0B04, 0x0B04, 0x0B04, 0x0B04, 0x0ACC, 0x0AD4];
/// `dword_6813C0`: the timer event handle passed in EDX by 0x459DF0/0x459E10.
pub const R597_6813C0_TIMER_HANDLES: [u32; 7] =
    [0x0DB8, 0x0D1C, 0x0D1C, 0x0D1C, 0x0D1C, 0x0CF0, 0x0D40];
/// `dword_5C6210` / `dword_5C6208` in all seven dumps: no event yet allocated.
pub const R597_5C6210_VALUES: [u32; 7] = [0; 7];
pub const R597_5C6208_VALUES: [u32; 7] = [0; 7];
/// Direct call count of `sub_5469D0` (two 0x459xxx + five pool + two 0x564xxx).
pub const R597_5469D0_CALLSITE_COUNT: usize = 9;

/// `sub_5469D0`: forward EDX (here the explicit handle) to `SetEvent` and
/// return its BOOL result.
pub fn r597_5469d0(handle: u32, mut set_event: impl FnMut(u32) -> u32) -> u32 {
    set_event(handle)
}

/// Exact 29-byte `sub_5469D0` body, identical in all seven dumps.  (The ledger's
/// old "16 B" annotation only counted the `mov/lea` nop padding; the function
/// actually ends with `ret` at 0x005469EC.)
pub const R597_5469D0_CODE: [u8; 29] = [
    0x89, 0xD0, 0x8D, 0x80, 0x00, 0x00, 0x00, 0x00, 0x8D, 0x92, 0x00, 0x00, 0x00, 0x00, 0x8B, 0xC0,
    0x51, 0x52, 0x50, 0x2E, 0xFF, 0x15, 0x34, 0xF6, 0x58, 0x00, 0x5A, 0x59, 0xC3,
];
/// IAT disp32 inside the `call dword ptr cs:[0x58F634]` at code offset 22..27.
pub const R597_5469D0_IAT_IMM_OFFSET: usize = 22;

// ===========================================================================
// 6. sub_5699A0 @ 0x005699A0 -- indirect "get next character" thunk
// ===========================================================================
//
// asm 0x005699A0..0x005699A7 (7 bytes):
//   push edx; mov edx,eax; call dword ptr [edx]; pop edx; ret
// so it calls the function pointer stored at the object's first dword
// (`(*a1)()`), with EAX still the object pointer, EDX redirected to the same
// pointer, and restores the caller's EDX before returning the callback's EAX.
//
// Callers are the scanf engine sub_5699B0..:

/// `scan_source->getc()` (field +0).  The callback is `cget_string_`.
pub fn r597_5699a0(mut getc: impl FnMut() -> i32) -> i32 {
    getc()
}

/// Exact 7-byte `sub_5699A0` body, identical in all seven dumps.
pub const R597_5699A0_CODE: [u8; 7] = [0x52, 0x89, 0xC2, 0xFF, 0x12, 0x5A, 0xC3];
/// `sub_5699B0` call count (11 direct call sites in 8 distinct caller functions:
/// 5699B0, 569D68, 569DA8, 569E90, 56A08C, 56A178, 56A450, 56A898).
pub const R597_5699A0_CALLSITE_COUNT: usize = 11;
/// `vsscanf_ @ 0x54D9F0` builds a 0x14-byte scan source on the stack.
pub const R597_VSSCANF_EA: u32 = 0x0054_D9F0;
/// `sscanf_ @ 0x54DA18` forwards to `vsscanf_`.
pub const R597_SSCANF_EA: u32 = 0x0054_DA18;
/// The getc callback stored by `vsscanf_` at scan-source +0.
pub const R597_CGET_STRING_EA: u32 = 0x0054_D9C0;
/// The unget callback stored by `vsscanf_` at scan-source +4.
pub const R597_UNCGET_STRING_EA: u32 = 0x0054_D9EC;
/// `cget_string_` returns the byte and advances `[eax+8]`; at NUL it sets flag
/// bit 1 (0x02) at `[eax+16]` and returns -1.
pub const R597_5699A0_NEXT_OFFSET: u32 = 8;
pub const R597_5699A0_FLAGS_OFFSET: u32 = 16;
/// `vsscanf_` prologue bytes observed in all seven dumps (up to its `ret 0`).
pub const R597_VSSCANF_PROLOGUE: [u8; 39] = [
    0x51, 0x56, 0x83, 0xEC, 0x14, 0xB9, 0xC0, 0xD9, 0x54, 0x00, 0xBE, 0xEC, 0xD9, 0x54, 0x00, 0x89,
    0x44, 0x24, 0x08, 0x89, 0xE0, 0x89, 0x0C, 0x24, 0x89, 0x74, 0x24, 0x04, 0xE8, 0x9F, 0xBF, 0x01,
    0x00, 0x83, 0xC4, 0x14, 0x5E, 0x59, 0xC3,
];

// ===========================================================================
// 7. sub_54F8C0 @ 0x0054F8C0 -- return hWnd (global window handle)
// ===========================================================================
//
// asm 0x0054F8C0..0x0054F8C6 (6 bytes): `mov eax, dword ptr [0x9EDAA8]; ret`.
// The symbol is `hWnd` (`re/decompiled/globals.csv`: `0x9edaa8,hWnd,4,.bss`);
// sub_54EAD0 stores the result of sub_54E920 into it (`hWnd = v0`), and the
// window APIs (ClientToScreen, SendNotifyMessageA/PostMessageA) consume it.
// All seven dumps have a different nonzero HWND, so the read is observable.

/// `hWnd` global at 0x9EDAA8 (4 bytes, `.bss`).
pub const R597_HWND_VA: u32 = 0x009E_DAA8;
/// `hWnd` values in the seven dumps.
pub const R597_HWND_VALUES: [u32; 7] = [
    0x0026_0594,
    0x00ED_0200,
    0x004F_068A,
    0x08F1_05FE,
    0x03AE_074C,
    0x027F_0CEE,
    0x0CEB_0750,
];
/// Direct call count of `sub_54F8C0` (11 sites in 8 distinct caller functions).
pub const R597_54F8C0_CALLSITE_COUNT: usize = 11;

/// `sub_54F8C0`: return the global HWND value unchanged.
pub fn r597_54f8c0(hwnd: u32) -> u32 {
    hwnd
}

/// Exact 6-byte `sub_54F8C0` body, identical in all seven dumps.
pub const R597_54F8C0_CODE: [u8; 6] = [0xA1, 0xA8, 0xDA, 0x9E, 0x00, 0xC3];
/// `mov eax, ds:[0x9EDAA8]` absolute disp32 at code offset 1..5.
pub const R597_54F8C0_ABS_OFFSET: usize = 1;
/// The instruction that stores `hWnd` in `sub_54EAD0` (0x54EBC3):
/// `89 2D A8 DA 9E 00` = `mov dword ptr [0x9EDAA8], ebp`.
pub const R597_HWND_WRITER_EA: u32 = 0x0054_EBC3;
pub const R597_HWND_WRITER_BYTES: [u8; 6] = [0x89, 0x2D, 0xA8, 0xDA, 0x9E, 0x00];

// ===========================================================================
// 8. sub_545940 @ 0x00545940 -- allocation size from the 16-byte heap header
// ===========================================================================
//
// asm 0x00545940..0x00545944 (4 bytes): `mov eax, dword ptr [eax-0xC]; ret`.
// sub_545990 returns `v4 = v11 + 4` where v11 is the 16-byte header start; the
// returned pointer is therefore header+16 and `[ptr-0xC]` is header word 1 at
// header+4.  sub_545560 initializes the header:
//   * (u16*)(base+0) = 16973 = 0x424D (magic word)
//   * (u32*)(base+4) = a4 (the requested size)
//   * (u32*)(base+8) = a7, (u32*)(base+12) = a6 (links)
// so sub_545940 returns the requested allocation size.
// The first live stream object at dword_9E6FC4[0] is one such allocation in
// all seven dumps: its header at ptr-16 is [0x424D, 0x3329C, ...], i.e.
// *(u32*)(ptr-12) = 0x3329C = 209564.  Callers use it as the buffer length
// (`*(buf + size - 1) = 0` in sub_4D0310, CRC trailer `size-12` in 55E280,
// copy length in 553B30).

/// Number of bytes between the allocation pointer and the header's size word.
pub const R597_545940_SIZE_DELTA: i32 = -12;
/// The header magic written by sub_545560 (`*(u16*)base = 16973`).
pub const R597_ALLOC_HEADER_MAGIC: u16 = 0x424D;
/// The allocation size observed for `dword_9E6FC4[0]` in all seven dumps.
pub const R597_ALLOC_SIZE_9E6FC4_0: u32 = 0x0003_329C;
/// Decimal form of the same value (kept for grep-friendly checks).
pub const R597_ALLOC_SIZE_9E6FC4_0_DEC: u32 = 209564;
/// `dword_9E6FC4[0]` pointers in the seven dumps.
pub const R597_9E6FC4_OBJECT_PTRS: [u32; 7] = [
    0x0536_E760,
    0x029D_E760,
    0x02A8_E760,
    0x029F_E760,
    0x029D_E760,
    0x029D_E760,
    0x0295_E760,
];
/// The four dwords of the 16-byte header at `ptr-16` in the seven dumps:
/// `[magic|flags, size, next_link, prev_link]`.
pub const R597_ALLOC_HEADERS: [[u32; 4]; 7] = [
    [0x424D, 0x3329C, 0x053A_1A00, 0x052F_C0B0],
    [0x424D, 0x3329C, 0x02A1_1A00, 0x0296_C0B0],
    [0x424D, 0x3329C, 0x02AC_1A00, 0x02A1_C0B0],
    [0x424D, 0x3329C, 0x02A3_1A00, 0x0298_C0B0],
    [0x424D, 0x3329C, 0x02A1_1A00, 0x0296_C0B0],
    [0x424D, 0x3329C, 0x02A1_1A00, 0x0296_C0B0],
    [0x424D, 0x3329C, 0x0299_1A00, 0x028E_C0B0],
];
/// Direct call count of `sub_545940` (11 sites in 8 distinct caller functions).
pub const R597_545940_CALLSITE_COUNT: usize = 11;

/// `sub_545940`: read a u32 through `read_u32` at `ptr - 12` and return it.
pub fn r597_545940(ptr: u32, mut read_u32: impl FnMut(u32) -> u32) -> u32 {
    read_u32(ptr.wrapping_add(R597_545940_SIZE_DELTA as u32))
}

/// Exact 4-byte `sub_545940` body, identical in all seven dumps.
pub const R597_545940_CODE: [u8; 4] = [0x8B, 0x40, 0xF4, 0xC3];

// ===========================================================================
// Shared little-endian helper + tests
// ===========================================================================

/// Little-endian u32 at `offset` (used by tests to decode inlined dump code).
pub fn r597_le_u32(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn pairfinal() -> Value {
        serde_json::from_str(include_str!("../../../docs/data/pairfinal_state.json")).unwrap()
    }

    fn scalar_i(v: &Value, k: &str) -> i64 {
        v["scalars"][k].as_i64().unwrap()
    }

    // -----------------------------------------------------------------
    // Shared: dump code words and pointer-slot relations
    // -----------------------------------------------------------------

    #[test]
    fn r597_dumped_code_words_have_independent_lengths() {
        // The ledger's rough "bytes" column differs from the true function
        // lengths for a few rows; these are the byte lengths verified in all
        // seven dumps (function boundaries from linear disassembly).
        assert_eq!(R597_4690D0_CODE.len(), 44);
        assert_eq!(R597_538150_CODE.len(), 31);
        assert_eq!(R597_548640_CODE.len(), 30);
        assert_eq!(R597_5663E4_CODE.len(), 24);
        assert_eq!(R597_5469D0_CODE.len(), 29);
        assert_eq!(R597_5699A0_CODE.len(), 7);
        assert_eq!(R597_54F8C0_CODE.len(), 6);
        assert_eq!(R597_545940_CODE.len(), 4);

        // Opcode/immediate anchors for the tiny thunks.
        assert_eq!(
            r597_le_u32(&R597_4690D0_CODE, R597_4690D0_SLOT_IMMEDIATE_OFFSET),
            R597_9E8008_VA
        );
        assert_eq!(
            r597_le_u32(&R597_538150_CODE, R597_538150_SLOT_IMMEDIATE_OFFSET),
            R597_9E7FDC_VA
        );
        assert_eq!(
            r597_le_u32(&R597_548640_CODE, R597_548640_SAVE_IMM_OFFSET),
            R597_5C39B0_VA
        );
        assert_eq!(
            r597_le_u32(&R597_548640_CODE, R597_548640_ZERO_IMM_OFFSET),
            R597_5C39B0_VA
        );
        assert_eq!(
            r597_le_u32(&R597_548640_CODE, R597_548640_RESTORE_IMM_OFFSET),
            R597_5C39B0_VA
        );
        assert_eq!(R597_5469D0_CODE[R597_5469D0_IAT_IMM_OFFSET], 0x34);
        assert_eq!(
            r597_le_u32(&R597_5469D0_CODE, R597_5469D0_IAT_IMM_OFFSET),
            R597_SETEVENT_IAT_VA
        );
        assert_eq!(
            r597_le_u32(&R597_54F8C0_CODE, R597_54F8C0_ABS_OFFSET),
            R597_HWND_VA
        );
        assert_eq!(R597_HWND_WRITER_BYTES[2..6], [0xA8, 0xDA, 0x9E, 0x00]);
        assert_eq!(r597_le_u32(&R597_HWND_WRITER_BYTES, 2), R597_HWND_VA);
        assert_eq!(R597_545940_CODE, [0x8B, 0x40, 0xF4, 0xC3]);
        assert_eq!(R597_5699A0_CODE, [0x52, 0x89, 0xC2, 0xFF, 0x12, 0x5A, 0xC3]);

        // sub_5663E4 field offsets are encoded directly in its bytes.
        assert_eq!(R597_5663E4_CODE[R597_5663E4_SUB_OFFSET], 0x29);
        assert_eq!(R597_5663E4_CODE[R597_5663E4_SUB_OFFSET + 1], 0x51);
        assert_eq!(R597_5663E4_CODE[R597_5663E4_SUB_OFFSET + 2], 0x14);
        assert_eq!(R597_5663E4_CODE[R597_5663E4_CMP_OFFSET + 2], 0x20);
        assert_eq!(R597_5663E4_CODE[R597_5663E4_CALL_OFFSET + 2], 0x20);

        // vsscanf_ immediate source fields.
        assert_eq!(r597_le_u32(&R597_VSSCANF_PROLOGUE, 6), R597_CGET_STRING_EA);
        assert_eq!(
            r597_le_u32(&R597_VSSCANF_PROLOGUE, 11),
            R597_UNCGET_STRING_EA
        );
        assert_eq!(R597_VSSCANF_PROLOGUE.len(), 39);
    }

    #[test]
    fn r597_thrash_slots_resolve_through_each_dump_module_base() {
        for i in 0..7 {
            assert_eq!(
                R597_TALLOC_PTRS[i],
                R597_VULKANA_BASES[i].wrapping_add(R597_TALLOC_RVAS[i])
            );
            assert_eq!(
                R597_TUPDATE_PTRS[i],
                R597_VULKANA_BASES[i].wrapping_add(R597_TUPDATE_RVAS[i])
            );
            assert_eq!(
                R597_WINDOW_PTRS[i],
                R597_VULKANA_BASES[i].wrapping_add(R597_WINDOW_RVAS[i])
            );
            assert_eq!(
                R597_CLEARWINDOW_PTRS[i],
                R597_VULKANA_BASES[i].wrapping_add(R597_CLEARWINDOW_RVAS[i])
            );
            assert!(R597_TALLOC_PTRS[i] >= R597_VULKANA_BASES[i]);
            assert!(
                R597_TALLOC_PTRS[i]
                    < R597_VULKANA_BASES[i].wrapping_add(R597_VULKANA_IMAGE_SIZES[i])
            );
        }
        // The locally available 0x11D000 build (dumps 1..=4) has these export RVAs.
        assert_eq!(R597_TALLOC_RVAS[1], R597_KNOWN_TALLOC_EXPORT_RVA);
        assert_eq!(R597_TUPDATE_RVAS[1], R597_KNOWN_TUPDATE_EXPORT_RVA);
        assert_eq!(R597_WINDOW_RVAS[1], R597_KNOWN_WINDOW_EXPORT_RVA);
        assert_eq!(R597_CLEARWINDOW_RVAS[1], R597_KNOWN_CLEARWINDOW_EXPORT_RVA);
        assert_eq!(R597_TALLOC_RVAS[0], 0x71A60);
        assert_eq!(R597_TALLOC_RVAS[4], 0x721D0);
        assert_eq!(R597_TALLOC_RVAS[6], 0x717D0);
    }

    // -----------------------------------------------------------------
    // 1. sub_4690D0
    // -----------------------------------------------------------------

    #[test]
    fn r597_4690d0_dump_talloc_pointer_and_five_arg_forwarding() {
        // Dump pointer slot -> talloc wrapper.  The 22-byte SEH prologue, the
        // argument-load sequence and the `ret 0x14` epilogue are identical in
        // all seven dumps (the Python verifier reads them at the pointers).
        for i in 0..7 {
            assert_eq!(R597_THRASH_WRAPPER_PREFIX.len(), 22);
            assert_eq!(R597_TALLOC_WRAPPER_ARGS[0..3], [0x8B, 0x45, 0x08]);
            assert_eq!(R597_TALLOC_RET_BYTES, [0xC2, 0x14, 0x00]);
            assert_eq!(
                R597_TALLOC_WRAPPER_ARGS[3..9],
                [0x8B, 0x4D, 0x0C, 0x8B, 0x55, 0x10]
            );
            assert!(R597_TALLOC_RVAS[i] != 0);
        }
        assert_eq!(R597_KNOWN_TALLOC_EXPORT_RVA, 0x721D0);
        assert_eq!(R597_KNOWN_TUPDATE_EXPORT_RVA, 0x72320);
        assert_eq!(R597_9E8008_VA, 0x009E_8008);
        assert_eq!(R597_9E8004_VA, 0x009E_8004);
        assert_eq!(
            r597_le_u32(&R597_4690D0_CODE, R597_4690D0_SLOT_IMMEDIATE_OFFSET),
            R597_9E8008_VA
        );
        // `ret 0x14` = pops five arguments.
        assert_eq!(&R597_4690D0_CODE[41..44], &[0xC2, 0x14, 0x00]);

        // The 64x64 format-4 caller fixture at 0x004E8276 and the 32x32 one at
        // 0x0053E6B0 pass all five arguments in order and return the handle.
        let mut seen = Vec::new();
        let handle = r597_4690d0(64, 64, 4, 0, 0, |w, h, f, p, s| {
            seen.push((w, h, f, p, s));
            0x0000_1234
        });
        assert_eq!(handle, 0x0000_1234);
        assert_eq!(seen, vec![(64, 64, 4, 0, 0)]);
        assert_eq!(
            seen[0],
            (
                R597_4690D0_TILE_CALL_ARGS[0],
                R597_4690D0_TILE_CALL_ARGS[1],
                R597_4690D0_TILE_CALL_ARGS[2],
                R597_4690D0_TILE_CALL_ARGS[3],
                R597_4690D0_TILE_CALL_ARGS[4]
            )
        );

        let mut seen2 = Vec::new();
        let handle2 = r597_4690d0(32, 32, 0, 0, 0, |w, h, f, p, s| {
            seen2.push((w, h, f, p, s));
            0x0000_5678
        });
        assert_eq!(handle2, 0x0000_5678);
        assert_eq!(seen2, vec![(32, 32, 0, 0, 0)]);
        assert_eq!(
            seen2[0],
            (
                R597_4690D0_32X32_CALL_ARGS[0],
                R597_4690D0_32X32_CALL_ARGS[1],
                R597_4690D0_32X32_CALL_ARGS[2],
                R597_4690D0_32X32_CALL_ARGS[3],
                R597_4690D0_32X32_CALL_ARGS[4]
            )
        );

        // `sub_4690D0` has 10 direct call sites in 8 caller functions; the
        // two fully immediate fixtures above are enough to pin argument order.
        assert_eq!(R597_4690D0_TILE_CALL_ARGS, [64, 64, 4, 0, 0]);
        assert_eq!(R597_4690D0_32X32_CALL_ARGS, [32, 32, 0, 0, 0]);
    }

    // -----------------------------------------------------------------
    // 2. sub_538150
    // -----------------------------------------------------------------

    #[test]
    fn r597_538150_dump_flag8_selects_reset_after_window2() {
        for i in 0..7 {
            assert_eq!(R597_8287C0_VALUES[i], 8);
            assert_eq!(R597_8287C8_VALUES[i], 1);
            assert_eq!(R597_8287C0_VALUES[i] & 1, 0);
            assert_eq!(R597_CLEARWINDOW_RVAS[i], 0x11D0);
            assert!(R597_WINDOW_RVAS[i] != 0);
        }
        assert_eq!(R597_8287C0_VA, 0x0082_87C0);
        assert_eq!(R597_8287C8_VA, 0x0082_87C8);
        assert_eq!(R597_9E7FDC_VA, 0x009E_7FDC);
        assert_eq!(R597_9E8010_VA, 0x009E_8010);
        assert_eq!(R597_538150_CODE[R597_538150_JNE_OFFSET], 0x75);
        assert_eq!(R597_538150_CODE[R597_538150_CALL_OFFSET], 0xE8);
        assert_eq!(
            &R597_538150_CODE[R597_538150_TEST_OFFSET..R597_538150_TEST_OFFSET + 7],
            &[0xF6, 0x05, 0xC0, 0x87, 0x82, 0x00, 0x01]
        );

        // Dump state 8287C0=8 -> both window(2) and reset are called; EAX is
        // the reset return value (window's result is discarded).
        let mut window_args = Vec::new();
        let mut reset_calls = 0u32;
        let r = r597_538150(
            8,
            |arg| {
                window_args.push(arg);
                0xAAAA
            },
            || {
                reset_calls += 1;
                0x5344
            },
        );
        assert_eq!(window_args, vec![2]);
        assert_eq!(reset_calls, 1);
        assert_eq!(r, 0x5344);

        // If bit 0 were set (not observed in any dump), reset is skipped and
        // the window(2) result is returned.
        let mut window_args2 = Vec::new();
        let mut reset_calls2 = 0u32;
        let r2 = r597_538150(
            9,
            |arg| {
                window_args2.push(arg);
                0xBBBB
            },
            || {
                reset_calls2 += 1;
                0x1
            },
        );
        assert_eq!(window_args2, vec![2]);
        assert_eq!(reset_calls2, 0);
        assert_eq!(r2, 0xBBBB);

        // flag 0 also takes the reset branch, with 8287C8=1.
        let r3 = r597_538150(0, |_| 0, || 0x5344);
        assert_eq!(r3, 0x5344);
        assert_eq!(R597_KNOWN_WINDOW_EXPORT_RVA, 0x72420);
        assert_eq!(R597_KNOWN_CLEARWINDOW_EXPORT_RVA, 0x11D0);
    }

    // -----------------------------------------------------------------
    // 3. sub_548640
    // -----------------------------------------------------------------

    #[test]
    fn r597_548640_dump_retry_flag_saved_across_lookup_with_edx_0x10() {
        assert_eq!(R597_5C39B0_VA, 0x005C_39B0);
        assert_eq!(R597_5C3958_VA, 0x005C_3958);
        assert_eq!(R597_548640_CALLER_EDX, 0x10);
        assert_eq!(R597_548640_CALLSITE_COUNT, 8);
        for i in 0..7 {
            assert_eq!(R597_5C39B0_VALUES[i], 1);
            assert_eq!(R597_5C3958_VALUES[i], 1);
            let mut flag = R597_5C39B0_VALUES[i];
            let mut saw_flag = u32::MAX;
            let mut saw_edx = u32::MAX;
            let result = r597_548640(&mut flag, R597_548640_CALLER_EDX, |edx, flag_during| {
                saw_flag = flag_during;
                saw_edx = edx;
                0x484F_B0 + i as u32
            });
            assert_eq!(saw_flag, 0, "sub_548540 must run with dword_5C39B0 cleared");
            assert_eq!(saw_edx, 0x10);
            assert_eq!(flag, 1, "the saved value must be restored");
            assert_eq!(result, 0x484F_B0 + i as u32);
        }
        // Saved value 0 stays 0 (no artificial write of another constant).
        let mut zero = 0u32;
        assert_eq!(r597_548640(&mut zero, 0x10, |_, _| 7), 7);
        assert_eq!(zero, 0);
        // Code anchors: save/zero/restore all name the 0x5C39B0 global.
        assert_eq!(R597_548640_SAVE_IMM_OFFSET, 6);
        assert_eq!(R597_548640_ZERO_IMM_OFFSET, 12);
        assert_eq!(R597_548640_RESTORE_IMM_OFFSET, 23);
        assert_eq!(&R597_548640_CODE[0..4], &[0x53, 0x51, 0x31, 0xDB]);
        assert_eq!(R597_548640_CODE[29], 0xC3);
    }

    // -----------------------------------------------------------------
    // 4. sub_5663E4
    // -----------------------------------------------------------------

    #[test]
    fn r597_5663e4_dump_entry_pending_callback_and_subtract() {
        assert_eq!(R597_5663E4_TABLE_SLOTS, 32);
        assert_eq!(R597_5663E4_NONZERO_SLOTS, 1);
        assert_eq!(R597_5663E4_ENTRY_DELTA, 0x3C0);
        assert_eq!(R597_5663E4_PENDING_OFFSET, 0x14);
        assert_eq!(R597_5663E4_CALLBACK20_OFFSET, 0x20);
        assert_eq!(R597_5663E4_CALLBACK1C_OFFSET, 0x1C);
        assert_eq!(R597_5663E4_SELF_OFFSET, 0x18);

        for i in 0..7 {
            assert_eq!(
                R597_5663E4_ENTRY0_PTRS[i],
                R597_5663E4_OBJECT_PTRS[i].wrapping_add(R597_5663E4_ENTRY_DELTA)
            );
            // object+12 holds the stream index 0 that callers pass as EAX.
            assert_eq!(R597_5663E4_STREAM_INDEX[i], 0);
            assert_eq!(R597_5663E4_CALLBACK20[i], 0x0054_9D80);
            assert_eq!(R597_5663E4_CALLBACK1C[i], 0x0054_9D64);
            assert_eq!(R597_5663E4_INDEX_WORDS[i][0], 300);
            assert_eq!(
                R597_5663E4_INDEX_WORDS[i][1] as u32 - R597_5663E4_INDEX_WORDS[i][2] as u32,
                1
            );

            // Use the dump-observed pending counter as both the initial field
            // and the amount: the field becomes 0 and the callback receives
            // (index=0, amount=pending) in EAX/EDX, not a stack argument.
            let mut entry = R597StreamEntry {
                count_at_14: R597_5663E4_PENDING14[i],
                callback_at_20: R597_5663E4_CALLBACK20[i],
            };
            let mut calls = Vec::new();
            let ret = r597_5663e4(
                &mut entry,
                R597_5663E4_STREAM_INDEX[i],
                R597_5663E4_PENDING14[i],
                |idx, amt| {
                    calls.push((idx, amt));
                    0x100 + i as u32
                },
            );
            assert_eq!(entry.count_at_14, 0);
            assert_eq!(calls, vec![(0, R597_5663E4_PENDING14[i])]);
            assert_eq!(ret, 0x100 + i as u32);
        }
        assert_eq!(R597_5663E4_PENDING14, [608, 1156, 692, 912, 480, 1100, 724]);

        // Partial decrement that stays positive.
        let mut partial = R597StreamEntry {
            count_at_14: 608,
            callback_at_20: 0x0054_9D80,
        };
        let mut seen = Vec::new();
        let ret = r597_5663e4(&mut partial, 0, 256, |idx, amt| {
            seen.push((idx, amt));
            9
        });
        assert_eq!(partial.count_at_14, 352);
        assert_eq!(seen, vec![(0, 256)]);
        assert_eq!(ret, 9);

        // u32 wrapping decrement: 608 - 609 == u32::MAX.
        let mut wrap = R597StreamEntry {
            count_at_14: 608,
            callback_at_20: 0x0054_9D80,
        };
        let _ = r597_5663e4(&mut wrap, 0, 609, |_, _| 0);
        assert_eq!(wrap.count_at_14, u32::MAX);

        // No callback (callback_at_20 == 0): the function returns the index.
        let mut no_cb = R597StreamEntry {
            count_at_14: 480,
            callback_at_20: 0,
        };
        assert_eq!(r597_5663e4(&mut no_cb, 7, 10, |_, _| 0xDEAD), 7);
        assert_eq!(no_cb.count_at_14, 470);
        // The observed entry values are not the index or the entry address.
        assert_ne!(R597_5663E4_CALLBACK20[0], R597_5663E4_ENTRY0_PTRS[0]);
        assert_eq!(
            R597_5663E4_PROGRESS16,
            [176400, 176400, 176400, 177884, 177884, 173460, 174944]
        );
        assert_eq!(R597_5663E4_HEAD0, [1255, 1255, 1288, 1255, 1255, 65, 1453]);
    }

    // -----------------------------------------------------------------
    // 5. sub_5469D0
    // -----------------------------------------------------------------

    #[test]
    fn r597_5469d0_dump_setevent_iat_and_handles() {
        assert_eq!(R597_SETEVENT_IAT_VA, 0x0058_F634);
        assert_eq!(R597_SETEVENT_IAT_VALUES[0], 0x761A_32F0);
        assert_eq!(R597_SETEVENT_IAT_VALUES[4], 0x761A_32F0);
        assert_eq!(R597_SETEVENT_IAT_VALUES[5], 0x7673_32F0);
        assert_eq!(R597_5469D0_CALLSITE_COUNT, 9);
        assert_eq!(R597_5469D0_CODE.len(), 29);
        assert_eq!(R597_5469D0_CODE[16..19], [0x51, 0x52, 0x50]);
        assert_eq!(R597_5469D0_CODE[19], 0x2E);
        assert_eq!(R597_5469D0_CODE[20], 0xFF);
        assert_eq!(R597_5469D0_CODE[21], 0x15);
        assert_eq!(R597_5469D0_CODE[26..29], [0x5A, 0x59, 0xC3]);

        for i in 0..7 {
            assert_ne!(R597_SETEVENT_IAT_VALUES[i], 0);
            assert_ne!(R597_SETEVENT_POOL_HANDLES[i], 0);
            assert_ne!(R597_6813C0_TIMER_HANDLES[i], 0);
            assert_eq!(R597_5C6210_VALUES[i], 0);
            assert_eq!(R597_5C6208_VALUES[i], 0);
            assert_ne!(R597_9E9510_POOL_PTRS[i], 0);

            // Pool event passed as EDX from 553C40/553FB0/554080/554150/5542C0.
            let mut seen = u32::MAX;
            let ret = r597_5469d0(R597_SETEVENT_POOL_HANDLES[i], |handle| {
                seen = handle;
                1
            });
            assert_eq!(seen, R597_SETEVENT_POOL_HANDLES[i]);
            assert_eq!(ret, 1);

            // Timer event passed as EDX from 459DF0/459E10.
            let mut seen = u32::MAX;
            let ret = r597_5469d0(R597_6813C0_TIMER_HANDLES[i], |handle| {
                seen = handle;
                1
            });
            assert_eq!(seen, R597_6813C0_TIMER_HANDLES[i]);
            assert_eq!(ret, 1);
        }
        // A NULL handle (the observed dword_5C6210=0 value) returns SetEvent's 0.
        assert_eq!(r597_5469d0(0, |_| 0), 0);
        assert_eq!(R597_SETEVENT_POOL_HANDLES[0], 0x0BA0);
        assert_eq!(R597_6813C0_TIMER_HANDLES[0], 0x0DB8);
    }

    // -----------------------------------------------------------------
    // 6. sub_5699A0
    // -----------------------------------------------------------------

    #[test]
    fn r597_5699a0_dump_code_bytes_and_cget_pointer_setup() {
        assert_eq!(R597_5699A0_CODE, [0x52, 0x89, 0xC2, 0xFF, 0x12, 0x5A, 0xC3]);
        assert_eq!(R597_5699A0_CALLSITE_COUNT, 11);
        assert_eq!(R597_CGET_STRING_EA, 0x0054_D9C0);
        assert_eq!(R597_UNCGET_STRING_EA, 0x0054_D9EC);
        assert_eq!(r597_le_u32(&R597_VSSCANF_PROLOGUE, 6), R597_CGET_STRING_EA);
        assert_eq!(
            r597_le_u32(&R597_VSSCANF_PROLOGUE, 11),
            R597_UNCGET_STRING_EA
        );
        assert_eq!(
            &R597_VSSCANF_PROLOGUE[0..5],
            &[0x51, 0x56, 0x83, 0xEC, 0x14]
        );
        assert_eq!(R597_VSSCANF_PROLOGUE[38], 0xC3);
        assert_eq!(R597_5699A0_NEXT_OFFSET, 8);
        assert_eq!(R597_5699A0_FLAGS_OFFSET, 16);

        // The thunk returns the callback's EAX untouched (cget_string_ returns
        // the next byte as an unsigned value, or -1 at NUL).
        let mut seq = [b'%' as i32, b'd' as i32, -1].into_iter();
        assert_eq!(r597_5699a0(|| seq.next().unwrap()), b'%' as i32);
        assert_eq!(r597_5699a0(|| seq.next().unwrap()), b'd' as i32);
        assert_eq!(r597_5699a0(|| seq.next().unwrap()), -1);
        // No-argument call: EAX is only touched by the callback; EDX is restored
        // (the assembly push/pop pair is exactly 52/5A).
        assert_eq!(R597_5699A0_CODE[0], 0x52);
        assert_eq!(R597_5699A0_CODE[5], 0x5A);
    }

    // -----------------------------------------------------------------
    // 7. sub_54F8C0
    // -----------------------------------------------------------------

    #[test]
    fn r597_54f8c0_dump_hwnd_global_across_seven_dumps() {
        assert_eq!(R597_HWND_VA, 0x009E_DAA8);
        assert_eq!(R597_54F8C0_CODE, [0xA1, 0xA8, 0xDA, 0x9E, 0x00, 0xC3]);
        assert_eq!(
            r597_le_u32(&R597_54F8C0_CODE, R597_54F8C0_ABS_OFFSET),
            R597_HWND_VA
        );
        assert_eq!(R597_54F8C0_CALLSITE_COUNT, 11);
        for i in 0..7 {
            assert_ne!(R597_HWND_VALUES[i], 0);
            assert_eq!(r597_54f8c0(R597_HWND_VALUES[i]), R597_HWND_VALUES[i]);
        }
        // All seven processes got distinct HWND values: a constant synthetic
        // value could not produce this table.
        for i in 0..7 {
            for j in (i + 1)..7 {
                assert_ne!(R597_HWND_VALUES[i], R597_HWND_VALUES[j]);
            }
        }
        assert_eq!(R597_HWND_VALUES[0], 0x0026_0594);
        assert_eq!(R597_HWND_VALUES[5], 0x027F_0CEE);
        // The writer in sub_54EAD0 stores EBP into the same global.
        assert_eq!(R597_HWND_WRITER_EA, 0x0054_EBC3);
        assert_eq!(R597_HWND_WRITER_BYTES, [0x89, 0x2D, 0xA8, 0xDA, 0x9E, 0x00]);
    }

    // -----------------------------------------------------------------
    // 8. sub_545940
    // -----------------------------------------------------------------

    #[test]
    fn r597_545940_dump_alloc_header_size_0x3329c() {
        assert_eq!(R597_545940_SIZE_DELTA, -12);
        assert_eq!(R597_ALLOC_HEADER_MAGIC, 0x424D);
        assert_eq!(R597_ALLOC_HEADER_MAGIC, 16973);
        assert_eq!(R597_ALLOC_SIZE_9E6FC4_0, 0x0003_329C);
        assert_eq!(R597_ALLOC_SIZE_9E6FC4_0_DEC, 209564);
        assert_eq!(R597_ALLOC_SIZE_9E6FC4_0, R597_ALLOC_SIZE_9E6FC4_0_DEC);
        assert_eq!(R597_545940_CALLSITE_COUNT, 11);
        assert_eq!(R597_545940_CODE, [0x8B, 0x40, 0xF4, 0xC3]);

        for i in 0..7 {
            let ptr = R597_9E6FC4_OBJECT_PTRS[i];
            let base = ptr.wrapping_sub(16);
            let header = R597_ALLOC_HEADERS[i];
            assert_eq!(header[0], 0x424D, "header magic in dump {i}");
            assert_eq!(header[1], 0x0003_329C, "size word in dump {i}");
            let got = r597_545940(ptr, |addr| {
                let off = addr.wrapping_sub(base) as usize;
                assert!(
                    off % 4 == 0 && off + 4 <= 16,
                    "read outside the 16-byte header"
                );
                header[off / 4]
            });
            assert_eq!(got, 0x0003_329C);
            assert_eq!(got, 209564);
            // `ptr - 12 == base + 4`, so the returned word is header[1].
            assert_eq!(ptr.wrapping_sub(12), base.wrapping_add(4));
        }
        // The dump's stream entry lives 0x3C0 bytes into the same 0x3329C block.
        for i in 0..7 {
            assert_eq!(
                R597_5663E4_ENTRY0_PTRS[i],
                R597_9E6FC4_OBJECT_PTRS[i].wrapping_add(0x3C0)
            );
            assert!(0x3C0 < R597_ALLOC_SIZE_9E6FC4_0);
        }
        // pairfinal state JSON still identifies the capture at tick 559.
        let p = pairfinal();
        assert_eq!(scalar_i(&p, "race.sim_tick"), 559);
    }
}
