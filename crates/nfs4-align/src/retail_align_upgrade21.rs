//! Complete retail models for the partial ledger rows upgraded in
//! `build/recon/ledger_upgrades/p2-upgrade21.md`.
//!
//! Every row covered here has a retail address at least `0x004D0000`.  The
//! models were re-derived from the Hex-Rays bodies in `re/decompiled/all/*.c`
//! and the actual x86 instruction stream of the retail image (image base
//! `0x400000`).  Where the earlier partial rows only kept the arithmetic that
//! was visible in the C output, these models pin down the register-only
//! arguments, real `EAX` return values, side-effect ordering, constant
//! operands and callback contracts that were missing.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 0x004FAA80 - LoadLibraryA wrapper
// ---------------------------------------------------------------------------

/// Literal format used by `sub_4FAA80` (address `0x0059B7DE`).
pub const SUB_4FAA80_ERROR_FORMAT: &str = "Error %d on LoadLibrary %s\n";

/// `sub_4FAA80` @ `0x004FAA80`.
///
/// Disassembly: `call [cs:LoadLibraryA]`; a non-null handle goes through
/// `sub_4F8610(EAX=a2, EDX=handle)` and the replacement handle is returned.
/// A null handle runs `sprintf` with `[0, lpLibFileName]`, passes the produced
/// string to `OutputDebugStringA`, and returns the null handle.
pub fn sub_4faa80_upgrade(
    name: &str,
    a2: u32,
    mut load_library: impl FnMut(&str) -> u32,
    mut attach: impl FnMut(u32, u32) -> u32,
    mut output_debug_string: impl FnMut(&str),
) -> u32 {
    let library = load_library(name);
    if library != 0 {
        attach(a2, library)
    } else {
        output_debug_string(&format!("Error 0 on LoadLibrary {name}\n"));
        0
    }
}

// ---------------------------------------------------------------------------
// 0x004F3D60 - token transform + completion result
// ---------------------------------------------------------------------------

/// Fields of the object read and written by `sub_4F3D60`.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub4f3d60State {
    /// `byte +4`: the transform gate.
    pub gate: u8,
    /// `dword +0xF8`: token passed to both callees.
    pub token: u32,
    /// Three floats at `+0xA4`.
    pub point: [f32; 3],
    /// Three dwords written at `+0xC8`, `+0xCC`, `+0xD0`.
    pub out: [u32; 3],
    /// Dword written at `+0xD4`.
    pub done: u32,
}

/// `sub_4F3D60` @ `0x004F3D60`.
///
/// When `gate == 0` the function returns its incoming object pointer unchanged.
/// Otherwise EAX=`&token`, EDX=`&point`, ESI=`out[3]` are passed to
/// `sub_4395F0`, the three returned dwords are copied to `+0xC8..+0xD4`, and
/// `sub_4F3C90(token)` writes `+0xD4` and becomes the real EAX return.
pub fn sub_4f3d60_upgrade(
    self_ptr: u32,
    state: &mut Sub4f3d60State,
    mut transform: impl FnMut(u32, [f32; 3]) -> [u32; 3],
    mut complete: impl FnMut(u32) -> u32,
) -> u32 {
    if state.gate == 0 {
        return self_ptr;
    }
    state.out = transform(state.token, state.point);
    state.done = complete(state.token);
    state.done
}

// ---------------------------------------------------------------------------
// 0x004ED7F0 - float array serialisation
// ---------------------------------------------------------------------------

/// Serialised words and allocation size produced by `sub_4ED7F0`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub4ed7f0Packet {
    pub size: u32,
    pub words: Vec<u32>,
}

/// `sub_4ED7F0` @ `0x004ED7F0`.
///
/// `a1[3]` is the count and `a1[0]` the tag.  The source floats live at
/// `a1 + 0x2038 + *(u32*)(a1 + 0x3C)`.  Size is `4*count+12`.  The indirect
/// allocator call at `0x004ED83A` is invoked with EAX=`0x0059A275`,
/// EDX=size, EBX=0; the allocated buffer starts with the three dword header
/// `[0, tag, count]` followed by the copied float bits.
pub fn sub_4ed7f0_upgrade(
    header_tag: u32,
    count: u32,
    source: &[f32],
    mut allocate: impl FnMut(u32, u32) -> Vec<u32>,
) -> Sub4ed7f0Packet {
    let size = count.wrapping_mul(4).wrapping_add(12);
    let mut words = allocate(0x0059_A275, size);
    words.resize(3 + count as usize, 0);
    words[0] = 0;
    words[1] = header_tag;
    words[2] = count;
    for (index, value) in source.iter().take(count as usize).enumerate() {
        words[3 + index] = value.to_bits();
    }
    Sub4ed7f0Packet { size, words }
}

// ---------------------------------------------------------------------------
// 0x004E7AD0 - scale four quads from two PRNG output slots
// ---------------------------------------------------------------------------

/// `sub_4E7AD0` @ `0x004E7AD0`.
///
/// `sub_519FA0(EAX=0x853A90, EDX=&slot0, ECX=&slot2, EBX=&slot1, stack=&slot3)`
/// fills four i32 slots.  The X scale is `slot2 * f32(0x3ACCCCCD)` and the Y
/// scale is `slot3 * f32(0x3B088889)`; each uses a double intermediate before
/// being narrowed to f32.  The quads are scaled in the order `a1, a2, a4, a3`
/// and the `a3` pointer is returned in EAX.
pub fn sub_4e7ad0_upgrade<'a>(
    a1: &'a mut [f32; 2],
    a2: &'a mut [f32; 2],
    a3: &'a mut [f32; 2],
    a4: &'a mut [f32; 2],
    mut random_slots: impl FnMut(&mut [i32; 4]),
) -> &'a mut [f32; 2] {
    let mut slots = [0i32; 4];
    random_slots(&mut slots);
    let x = ((slots[2] as f64) * f64::from(f32::from_bits(0x3ACC_CCCD))) as f32;
    let y = ((slots[3] as f64) * f64::from(f32::from_bits(0x3B08_8889))) as f32;
    for quad in [&mut *a1, &mut *a2, &mut *a4, &mut *a3] {
        quad[0] *= x;
        quad[1] *= y;
    }
    a3
}

// ---------------------------------------------------------------------------
// 0x005189F0 - zero buffer, enabled lookup and optional callback
// ---------------------------------------------------------------------------

/// Return values of `sub_5189F0` per control-flow path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub5189f0Return {
    /// `dword_853688 == 0`: EAX still holds the buffer pointer from memset.
    Buffer(u32),
    /// lookup enabled without callback: EAX holds the object pointer.
    Object(u32),
    /// lookup enabled with callback: EAX is the callback result.
    Callback(u32),
}

/// `sub_5189F0` @ `0x005189F0`.
///
/// EAX=buffer, EBX=0xC0 calls `sub_546C10` (a 192-byte clear).  With
/// `dword_853688 != 0`, `dword_825F80(EDX=*(object+4), stack=buffer)` runs and
/// its return value is kept in `v4`; then `buffer[0] = *(object+4)`.  If
/// `*(object+0x54) != 0`, the indirect callback receives EAX=v4, EDX=&buffer,
/// ECX=object and its EAX result is the function result.  Without a callback
/// EAX is the object pointer.  Without the global gate EAX remains the memset
/// buffer pointer.
pub fn sub_5189f0_upgrade(
    object_ptr: u32,
    object_field_4: u32,
    buffer_ptr: u32,
    lookup_enabled: bool,
    has_callback: bool,
    buffer: &mut [u8; 0xC0],
    mut lookup: impl FnMut(u32, &mut [u8; 0xC0]) -> u32,
    mut callback: impl FnMut(u32, &mut [u8; 0xC0], u32) -> u32,
) -> Sub5189f0Return {
    buffer.fill(0);
    if !lookup_enabled {
        return Sub5189f0Return::Buffer(buffer_ptr);
    }
    let lookup_result = lookup(object_field_4, buffer);
    buffer[0..4].copy_from_slice(&object_field_4.to_le_bytes());
    if has_callback {
        Sub5189f0Return::Callback(callback(lookup_result, buffer, object_ptr))
    } else {
        Sub5189f0Return::Object(object_ptr)
    }
}

// ---------------------------------------------------------------------------
// 0x00526160 - audio archive path builder and loader
// ---------------------------------------------------------------------------

/// `sub_526160` @ `0x00526160`.
///
/// `*(u32*)(0x005BA1D0 + 4*a2)` is the two-digit track number and
/// `*(u32*)(0x005BF2B8 + 4*a1)` selects the kind string.  The root is obtained
/// by `sub_4FC9D0(EAX=12)`.  `sprintf` receives the literal format
/// `"%sAudio\%s\%s%02d"` together with root, kind, the literal `"Track"` at
/// `0x0059EDEC` and the number.  The result is passed to `sub_525EB0`; a
/// non-zero return sets `dword_87F340 = 1`, and that same value is returned.
pub fn sub_526160_upgrade(
    kind_index: usize,
    track_index: usize,
    kinds: &[&str],
    track_numbers: &[i32],
    mut root_4fc9d0: impl FnMut(i32) -> String,
    mut load_525eb0: impl FnMut(&str) -> i32,
    flag_87f340: &mut i32,
) -> i32 {
    let number = track_numbers[track_index];
    let kind = kinds[kind_index];
    let root = root_4fc9d0(12);
    let path = format!("{root}Audio\\{kind}\\Track{number:02}");
    let result = load_525eb0(&path);
    if result != 0 {
        *flag_87f340 = 1;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00537B20 - fill + four two-colour strips
// ---------------------------------------------------------------------------

/// Register and stack arguments of one `sub_537F30` call made by `sub_537B20`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub537b20Call {
    pub eax: i32,
    pub edx: i32,
    pub ecx: i32,
    pub ebx: i32,
    /// First stack argument (the colour pushed last).
    pub arg1: u32,
    /// Second stack argument.
    pub arg2: u32,
}

/// `sub_537B20` @ `0x00537B20`.
///
/// If `dword_729284 != 0` the function returns its incoming EAX untouched.
/// Otherwise `sub_537150` receives EAX=a1, EDX=a2, ECX=a2+a3, EBX=a1+a4 and
/// the four stack arguments a5..a8.  Four `sub_537F30` strips follow with the
/// exact register tuples below.  The EAX result of the fourth strip is the
/// function's return value.
pub fn sub_537b20_upgrade(
    gate_729284: i32,
    incoming_eax: i32,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: u32,
    a6: u32,
    a7: u32,
    a8: u32,
    mut fill_537150: impl FnMut(i32, i32, i32, i32, u32, u32, u32, u32),
    mut strip_537f30: impl FnMut(Sub537b20Call) -> i32,
) -> i32 {
    if gate_729284 != 0 {
        return incoming_eax;
    }
    fill_537150(
        a1,
        a2,
        a2.wrapping_add(a3),
        a1.wrapping_add(a4),
        a5,
        a6,
        a7,
        a8,
    );
    let calls = [
        Sub537b20Call {
            eax: a1,
            edx: a2.wrapping_sub(1),
            ecx: a2.wrapping_add(a3),
            ebx: a1,
            arg1: 0xFF72_7EB3,
            arg2: 0xFF00_0000,
        },
        Sub537b20Call {
            eax: a1.wrapping_add(a4),
            edx: a2.wrapping_sub(1),
            ecx: a2.wrapping_add(a3),
            ebx: a1.wrapping_add(a4),
            arg1: 0xFF72_7EB3,
            arg2: 0xFF00_0000,
        },
        Sub537b20Call {
            eax: a1,
            edx: a2.wrapping_sub(1),
            ecx: a2.wrapping_sub(1),
            ebx: a1.wrapping_add(a4),
            arg1: 0xFF72_7EB3,
            arg2: 0xFF72_7EB3,
        },
        Sub537b20Call {
            eax: a1,
            edx: a2.wrapping_add(a4),
            ecx: a2.wrapping_add(a3),
            ebx: a1.wrapping_add(a4),
            arg1: 0xFF00_0000,
            arg2: 0xFF00_0000,
        },
    ];
    let mut result = 0;
    for call in calls {
        result = strip_537f30(call);
    }
    result
}

// ---------------------------------------------------------------------------
// 0x00539E60 - height from odd sized source, two setup calls, projection
// ---------------------------------------------------------------------------

/// Values forwarded by `sub_539E60` to `sub_453F10`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub539e60Projection {
    pub a1: f32,
    pub a2: f32,
    pub a3: f32,
    pub a4: f32,
    pub half_a5: f32,
    pub height: f32,
    pub a6: i32,
}

/// `sub_539E60` @ `0x00539E60`.
///
/// `half = a5 / 2` and `height = (13*half)/16` (both truncating toward zero).
/// The first call is `sub_560320(EAX=a1, EDX=a2, ECX=a3, EBX=a4)`, the second
/// is `sub_560490(EAX=half, EDX=height, ECX=a3, EBX=a4)`.  Then `sub_453F10`
/// receives the six converted floats plus a6 and its EAX result is returned.
pub fn sub_539e60_upgrade(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    mut prepare_560320: impl FnMut(i32, i32, i32, i32),
    mut size_560490: impl FnMut(i32, i32, i32, i32),
    mut project_453f10: impl FnMut(Sub539e60Projection) -> i32,
) -> i32 {
    let half = a5 / 2;
    let height = (13 * half) / 16;
    prepare_560320(a1, a2, a3, a4);
    size_560490(half, height, a3, a4);
    project_453f10(Sub539e60Projection {
        a1: a1 as f32,
        a2: a2 as f32,
        a3: a3 as f32,
        a4: a4 as f32,
        half_a5: half as f32,
        height: height as f32,
        a6,
    })
}

// ---------------------------------------------------------------------------
// 0x005045C0 - low-resource warning report gate
// ---------------------------------------------------------------------------

/// `sub_5045C0` @ `0x005045C0`.
///
/// `call [0x009E801C]` returns a context pointer; the dword at `+0x70` is the
/// value tested against `0x200000`.  Below that bound the two six-entry label
/// tables at `0x005BE870` (message) and `0x005BE888` (severity) are selected
/// by EAX=a1 and the formatted report is emitted through `sub_555240` with
/// format `"%s: At %ld %s\n\n"` and arguments (severity[a1], value,
/// message[a1]); its EAX becomes the return value.  At or above the bound the
/// function returns the value itself without reporting.
pub fn sub_5045c0_upgrade(
    index: usize,
    mut read_field_112: impl FnMut() -> u32,
    messages: &[&str; 6],
    severities: &[&str; 6],
    mut report: impl FnMut(&str, i32, &str) -> i32,
) -> i32 {
    let value = read_field_112();
    if value < 0x0020_0000 {
        report(severities[index], value as i32, messages[index])
    } else {
        value as i32
    }
}

// ---------------------------------------------------------------------------
// 0x00505610 - reset globals, walk table, restore and tail call
// ---------------------------------------------------------------------------

/// Globals written by `sub_505610`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub505610Globals {
    pub dword_5be94c: i32,
    pub dword_5be950: i32,
    pub dword_5be954: i32,
    pub word_5be930: u16,
}

/// `sub_505610` @ `0x00505610`.
///
/// Saves `*(object+0x2C)` in `v4`, sets the three dwords at `0x005BE94C..54`
/// to -1 and `word_5BE930 = (sub_4AA4C0(0x82) - 181) as u16`.  It then walks
/// the null-terminated table at `0x005BEB50`; for every entry different from
/// the saved value it stores the entry at `+0x2C` and calls `sub_4EBB60`.
/// Finally it restores the saved value at `+0x2C`, calls
/// `sub_505530(object, dword_8288C8)`, and returns 0.
pub fn sub_505610_upgrade(
    field_2c: &mut u32,
    table: &[u32],
    mut version_4aa4c0: impl FnMut(i32) -> u32,
    mut on_swap_4ebb60: impl FnMut(u32),
    mut tail_505530: impl FnMut(u32, u32),
    dword_8288c8: u32,
    globals: &mut Sub505610Globals,
) -> i32 {
    let saved = *field_2c;
    globals.dword_5be94c = -1;
    globals.dword_5be950 = -1;
    globals.dword_5be954 = -1;
    globals.word_5be930 = version_4aa4c0(0x82).wrapping_sub(181) as u16;
    for &entry in table {
        if saved != entry {
            *field_2c = entry;
            on_swap_4ebb60(entry);
        }
    }
    *field_2c = saved;
    tail_505530(saved, dword_8288c8);
    0
}

// ---------------------------------------------------------------------------
// 0x0054F1C0 - Win32 window rectangle setup and client-origin capture
// ---------------------------------------------------------------------------

/// Win32 `RECT` in the field order used by `sub_54F1C0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WinRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// Globals written by `sub_54F1C0`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sub54f1c0Globals {
    pub dword_9ed664: i32,
    pub dword_9edab8: i32,
    pub dword_9edabc: i32,
    pub dword_9ed668: i32,
}

/// `sub_54F1C0` @ `0x0054F1C0`.
///
/// Builds RECT(left=a1, top=a2, right=a1+a4, bottom=a2+a3), reads the window
/// style with `GetWindowLongA(hwnd, -16)`, calls `AdjustWindowRect(rect,
/// style, false)` and `SetWindowPos(hwnd, null, left, top, width, height,
/// 0x14)`.  It then reads `GetClientRect`, converts the left/top point and
/// then the right/bottom point with two separate `ClientToScreen` calls,
/// stores width/left/top/height in `0x009ED664`, `0x009EDAB8`, `0x009EDABC`,
/// `0x009ED668`, and returns the height.
pub fn sub_54f1c0_upgrade(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    mut get_window_long: impl FnMut(u32, i32) -> u32,
    mut adjust_window_rect: impl FnMut(&mut WinRect, u32, bool),
    mut set_window_pos: impl FnMut(u32, u32, i32, i32, i32, i32, u32),
    mut get_client_rect: impl FnMut(u32, &mut WinRect),
    mut client_to_screen: impl FnMut(u32, &mut i32, &mut i32),
    globals: &mut Sub54f1c0Globals,
) -> i32 {
    const HWND: u32 = 0x009E_DAA8;
    let mut rect = WinRect {
        left: a1,
        top: a2,
        right: a1.wrapping_add(a4),
        bottom: a2.wrapping_add(a3),
    };
    let style = get_window_long(HWND, -16);
    adjust_window_rect(&mut rect, style, false);
    set_window_pos(
        HWND,
        0,
        rect.left,
        rect.top,
        rect.right.wrapping_sub(rect.left),
        rect.bottom.wrapping_sub(rect.top),
        0x14,
    );
    get_client_rect(HWND, &mut rect);
    client_to_screen(HWND, &mut rect.left, &mut rect.top);
    client_to_screen(HWND, &mut rect.right, &mut rect.bottom);
    let width = rect.right.wrapping_sub(rect.left);
    let height = rect.bottom.wrapping_sub(rect.top);
    globals.dword_9ed664 = width;
    globals.dword_9edab8 = rect.left;
    globals.dword_9edabc = rect.top;
    globals.dword_9ed668 = height;
    height
}

// ---------------------------------------------------------------------------
// 0x0056ABB0 - create, extract, build, release-on-failure
// ---------------------------------------------------------------------------

/// Register and stack arguments of the `sub_550E30` creation call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub56abb0CreateCall {
    pub eax_global: u32,
    pub edx_a1: u32,
    pub ebx_a2: u32,
    pub ecx_incoming_ebx: u32,
    pub stack: [u32; 4],
}

/// Outputs of `sub_551130` forwarded into `sub_56A9E0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub56abb0Extracted {
    pub v11: u32,
    pub v12: u32,
    pub v13_0: u32,
    pub v10: i32,
    pub v9: i32,
}

/// `sub_56ABB0` @ `0x0056ABB0`.
///
/// `sub_550E30` is called with EAX=`0x009ED650`, EDX=a1, EBX=a2, ECX=incoming
/// EBX, and stack `[0, 0, a4, 0]`.  A null handle returns null immediately.
/// Otherwise `sub_551130(handle)` fills the five values, `sub_56A9E0(v11,
/// v12, v13[0], v10, ECX=a3, v9, handle)` tries to build the result, and a
/// zero result triggers `sub_551040(EAX=0x009ED650, EDX=handle)` before
/// returning null.  The built result is returned on success.
pub fn sub_56abb0_upgrade(
    a1: u32,
    a2: u32,
    a3: u32,
    incoming_ebx: u32,
    stack_a4: u32,
    mut create_550e30: impl FnMut(Sub56abb0CreateCall) -> u32,
    mut extract_551130: impl FnMut(u32) -> Sub56abb0Extracted,
    mut make_56a9e0: impl FnMut(Sub56abb0Extracted, u32, u32) -> u32,
    mut release_551040: impl FnMut(u32, u32),
) -> u32 {
    let handle = create_550e30(Sub56abb0CreateCall {
        eax_global: 0x009E_D650,
        edx_a1: a1,
        ebx_a2: a2,
        ecx_incoming_ebx: incoming_ebx,
        stack: [0, 0, stack_a4, 0],
    });
    if handle == 0 {
        return 0;
    }
    let extracted = extract_551130(handle);
    let built = make_56a9e0(extracted, a3, handle);
    if built != 0 {
        return built;
    }
    release_551040(0x009E_D650, handle);
    0
}

// ---------------------------------------------------------------------------
// 0x00575AC0 - serial modem-status query
// ---------------------------------------------------------------------------

/// `sub_575AC0` @ `0x00575AC0`.
///
/// Calls `SetLastError(0)`, creates the global lock through `sub_555490` when
/// absent, enters it, and only for a valid device runs
/// `GetCommModemStatus(*(table[a1]+4), &status)`.  The result is bit 7 of the
/// low status byte (`SLOBYTE(status) < 0`), not a general non-zero test.  The
/// lock is always left and the global lock is reused when already present.
pub fn sub_575ac0_upgrade(
    device_index: u32,
    lock: &mut Option<u32>,
    mut create_lock: impl FnMut() -> u32,
    mut enter_lock: impl FnMut(u32),
    mut leave_lock: impl FnMut(u32),
    mut set_last_error: impl FnMut(u32),
    mut valid_device: impl FnMut(u32) -> bool,
    handles: &[u32],
    mut get_comm_modem_status: impl FnMut(u32) -> u32,
) -> bool {
    set_last_error(0);
    let id = match *lock {
        Some(existing) => existing,
        None => {
            let created = create_lock();
            *lock = Some(created);
            created
        }
    };
    enter_lock(id);
    let mut result = false;
    if valid_device(device_index) {
        let status = get_comm_modem_status(handles[device_index as usize]);
        result = (status as u8 & 0x80) != 0;
    }
    leave_lock(id);
    result
}

// ---------------------------------------------------------------------------
// 0x00571910 - XOR gate, setup copy, template dispatch, 52-byte extraction
// ---------------------------------------------------------------------------

/// Register and stack arguments of the `sub_5708F0` dispatch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub571910DispatchArgs {
    pub a1_ptr: u32,
    pub ebx: u32,
    pub stack0: u32,
    pub stack1: u32,
}

/// `sub_571910` @ `0x00571910`.
///
/// The 80-byte template is copied from `0x00570600`, then dispatch runs only
/// when exactly one of (a2 non-null) and (`state[43] != 0`) holds.  In the
/// setup-present/flag-clear case `a2[0..5]` is copied to `state[9..14]`.  The
/// dispatch call has EAX=a1, EDX=&template, ECX=&scratch, EBX=0x72 and stack
/// `[0xAC, 2*dword_5C397C]`.  Afterwards 13 dwords from `template[7..20]` are
/// copied to the output and the boolean `template[1] != 0` is returned.
pub fn sub_571910_upgrade(
    a1_ptr: u32,
    state_flag_ac: &mut u32,
    state_setup: &mut [u32; 5],
    setup: Option<[u32; 5]>,
    template: &mut [u32; 20],
    scratch: &mut [u32; 43],
    out: &mut [u32; 13],
    dword_5c397c: u32,
    mut dispatch_5708f0: impl FnMut(Sub571910DispatchArgs, &mut [u32; 20], &mut [u32; 43]),
) -> bool {
    let run = match (setup.is_some(), *state_flag_ac != 0) {
        (true, false) => {
            *state_setup = setup.unwrap_or([0; 5]);
            true
        }
        (false, true) => true,
        _ => false,
    };
    if !run {
        return false;
    }
    dispatch_5708f0(
        Sub571910DispatchArgs {
            a1_ptr,
            ebx: 0x72,
            stack0: 0xAC,
            stack1: dword_5c397c.wrapping_mul(2),
        },
        template,
        scratch,
    );
    out.copy_from_slice(&template[7..20]);
    template[1] != 0
}

// ---------------------------------------------------------------------------
// 0x004FBAE0 - conditional packet send, cleanup, reset and return
// ---------------------------------------------------------------------------

/// Mutable globals used by `sub_4FBAE0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4fbae0State {
    pub word_82650c: u16,
    pub dword_82651c: i32,
    pub dword_7c4d40: i32,
}

/// `sub_4FBAE0` @ `0x004FBAE0`.
///
/// Sends when `word_82650C != 0` and mode is not 2 or `sub_517470(5)` is
/// non-zero.  The send call is `sub_4FB400(EAX=0, EDX=&[7,0,12,0], EBX=4)`.
/// Cleanups `sub_4F23A0` then `sub_557510` run only when mode != 2; then
/// `sub_4E9E00` runs, `sub_4FB790(EAX=0, EBX=0)` provides the EAX return, and
/// `dword_7C4D40` is cleared to 0.
pub fn sub_4fbae0_upgrade(
    state: &mut Sub4fbae0State,
    mut host_check_517470: impl FnMut(i32) -> i32,
    mut send_4fb400: impl FnMut(u32, [u8; 4], u32),
    mut cleanup_a_4f23a0: impl FnMut(),
    mut cleanup_b_557510: impl FnMut(),
    mut step_4e9e00: impl FnMut(),
    mut finalize_4fb790: impl FnMut(i32, i32) -> i32,
) -> i32 {
    if state.word_82650c != 0 && (state.dword_82651c != 2 || host_check_517470(5) != 0) {
        send_4fb400(0, [7, 0, 12, 0], 4);
    }
    if state.dword_82651c != 2 {
        cleanup_a_4f23a0();
        cleanup_b_557510();
    }
    step_4e9e00();
    let result = finalize_4fb790(0, 0);
    state.dword_7c4d40 = 0;
    result
}

// ---------------------------------------------------------------------------
// 0x00522AD0 - handle resolve, terrain lookup, stored height, low trigger
// ---------------------------------------------------------------------------

/// Object fields read and written by `sub_522AD0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub522ad0Object {
    pub field_274: u32,
    pub field_1f0: f32,
    pub field_dc: f32,
    pub field_300: u32,
    pub field_8: f32,
    pub field_34: f32,
}

/// Second object fields consumed by `sub_522AD0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub522ad0Other {
    pub field_38: f32,
    pub field_44: f32,
}

/// Six values forwarded to `sub_4F13E0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub522ad0Compute {
    pub eax_field_300: u32,
    pub edx_field_34: f32,
    pub ecx_other_44: f32,
    pub ebx_field_8: f32,
    pub stack0_other_38: f32,
    pub stack1_zero: u32,
}

/// `sub_522AD0` @ `0x00522AD0`.
///
/// `sub_439880(EAX=a1+0xF8, EDX=1)` becomes `+0x274` and is fed to
/// `sub_50D6B0`.  `sub_4F13E0` receives EAX=`+0x300`, EDX=`+0x34`, ECX=`a2+17
/// dwords`, EBX=`+8`, stack=`a2+14 dwords` and 0; its float EAX is stored at
/// `+0x1F0`.  The final `sub_522A70` call (`EAX=a1, EDX=a2`) happens only
/// when the strict comparison `*(float*)(a1+0xDC) < 15.0` holds.
pub fn sub_522ad0_upgrade(
    object: &mut Sub522ad0Object,
    other: &Sub522ad0Other,
    mut resolve_439880: impl FnMut(u32) -> u32,
    mut notify_50d6b0: impl FnMut(u32),
    mut compute_4f13e0: impl FnMut(Sub522ad0Compute) -> f32,
    mut followup_522a70: impl FnMut(),
) {
    object.field_274 = resolve_439880(1);
    notify_50d6b0(object.field_274);
    object.field_1f0 = compute_4f13e0(Sub522ad0Compute {
        eax_field_300: object.field_300,
        edx_field_34: object.field_34,
        ecx_other_44: other.field_44,
        ebx_field_8: object.field_8,
        stack0_other_38: other.field_38,
        stack1_zero: 0,
    });
    if f64::from(object.field_dc) < 15.0 {
        followup_522a70();
    }
}

// ---------------------------------------------------------------------------
// 0x005715B0 - asynchronous media event begin
// ---------------------------------------------------------------------------

/// Mutable media-event state touched by `sub_5715B0`.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub5715b0State {
    /// `a1[4]` at `+0x10`: acquire result.
    pub ready_result: i32,
    /// `a1[41]` at `+0xA4`: armed flag.
    pub armed_flag: i32,
    /// 16 bytes at `+0x38`.
    pub header_38: [u8; 16],
    /// 16 bytes at `+0x94` copied from a2.
    pub header_94: [u8; 16],
    /// 51 bytes at `+0x4C`.
    pub name51: [u8; 51],
    /// 19 bytes at `+0x80`.
    pub other19: [u8; 19],
    /// Vtable pointer at `a1[3]`.
    pub vtable: u32,
}

impl Default for Sub5715b0State {
    fn default() -> Self {
        Self {
            ready_result: 0,
            armed_flag: 0,
            header_38: [0; 16],
            header_94: [0; 16],
            name51: [0; 51],
            other19: [0; 19],
            vtable: 0,
        }
    }
}

fn copy_padded(dst: &mut [u8], src: &str) {
    let bytes = src.as_bytes();
    let n = dst.len().min(bytes.len());
    dst[..n].copy_from_slice(&bytes[..n]);
    dst[n..].fill(0);
}

/// `sub_5715B0` @ `0x005715B0`.
///
/// Increments the global counter; only 0->1 runs `[vtable+0x14]` (with
/// EAX=vtable); a zero result returns 0.  On success the global critical
/// section is entered, `sub_5562A0(EAX=0x571590)` runs, and it is left again.
/// `[vtable+0x1C]` is then called with EAX=the incoming ECX, EDX=a1,
/// ECX=vtable, EBX=0x5576B0; its result is stored at `+0x10` and returned if
/// zero.  On success `[vtable+0x44]` gets EDX=&+0x38, EBX=0x10, the armed
/// flag becomes 1, a2's 16 bytes are copied to `+0x94`, the 51-byte and
/// 19-byte strings are copied to `+0x4C` and `+0x80`, and 250 is returned.
pub fn sub_5715b0_upgrade(
    counter: &mut i32,
    state: &mut Sub5715b0State,
    a2: [u8; 16],
    name: &str,
    other: &str,
    acquire_param: u32,
    mut init_vtable14: impl FnMut(u32) -> i32,
    mut lock_enter: impl FnMut(),
    mut register_5562a0: impl FnMut(u32),
    mut lock_leave: impl FnMut(),
    mut acquire_vtable1c: impl FnMut(u32, u32, u32) -> i32,
    mut fill_vtable44: impl FnMut(i32, &mut [u8; 16], u32),
) -> i32 {
    *counter += 1;
    if *counter == 1 {
        if init_vtable14(state.vtable) == 0 {
            return 0;
        }
        lock_enter();
        register_5562a0(0x0057_1590);
        lock_leave();
    }
    let result = acquire_vtable1c(acquire_param, state.vtable, 0x0055_76B0);
    state.ready_result = result;
    if result == 0 {
        return 0;
    }
    fill_vtable44(result, &mut state.header_38, 0x10);
    state.armed_flag = 1;
    state.header_94 = a2;
    copy_padded(&mut state.name51, name);
    copy_padded(&mut state.other19, other);
    250
}

// ---------------------------------------------------------------------------
// 0x00572180 - template attach, dispatch, report hook and classification
// ---------------------------------------------------------------------------

/// Mutable state used by `sub_572180`.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub572180State {
    /// `a1[8]` at `+0x20`: currently attached template.
    pub active_template: Option<[u32; 20]>,
    /// `a1[44]` at `+0xB0`: report suppression flag.
    pub field_44: i32,
    /// `a1[4]` at `+0x10`: EAX value for the report call.
    pub field_10: u32,
    /// `a1[3]` at `+0x0C`: vtable pointer.
    pub vtable: u32,
}

/// Hidden-register arguments of the `sub_570AC0` dispatch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub572180Dispatch {
    pub edx_a2: u32,
    pub ecx_a3: u32,
    pub ebx_a4: u8,
    pub stack_a5: u32,
}

/// Hidden-register arguments of the `[vtable+0x58]` report call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub572180Report {
    pub eax_field_10: u32,
    pub ebx: u32,
    pub ecx: u32,
    pub edx: u32,
    pub vtable: u32,
}

/// `sub_572180` @ `0x00572180`.
///
/// Copies the 20-dword template from `0x005706A0`, writes the object pointer
/// into template[4], and attaches it only when `a1[8] == 0`.  Dispatch always
/// runs on `a1[8]` with EAX=that pointer, EDX=a2, ECX=a3, EBX=a4, stack=a5.
/// If the attached buffer was the local one it is cleared.  When
/// `a1[44] == 0` the vtable `+0x58` callback gets EAX=`a1[4]`, EBX=0x3D,
/// ECX=0, EDX=0.  Finally `out = (a4 != 33)` and the return is `a4 == 61`.
/// In the pre-attached case the return still reads template[1] from the
/// freshly copied local template, not the pre-existing buffer.
pub fn sub_572180_upgrade(
    state: &mut Sub572180State,
    a1_ptr: u32,
    mut local_template: [u32; 20],
    a2: u32,
    a3: u32,
    a4: u8,
    a5: u32,
    out: &mut i32,
    mut dispatch_570ac0: impl FnMut(&mut [u32; 20], Sub572180Dispatch),
    mut report_vtable58: impl FnMut(Sub572180Report),
) -> bool {
    local_template[4] = a1_ptr;
    let attached = state.active_template.is_none();
    if attached {
        state.active_template = Some(local_template);
    }
    if let Some(active) = state.active_template.as_mut() {
        dispatch_570ac0(
            active,
            Sub572180Dispatch {
                edx_a2: a2,
                ecx_a3: a3,
                ebx_a4: a4,
                stack_a5: a5,
            },
        );
    }
    let returned_true = if attached {
        state.active_template.as_ref().map_or(false, |t| t[1] != 0)
    } else {
        local_template[1] != 0
    };
    if attached {
        state.active_template = None;
    }
    if state.field_44 == 0 {
        report_vtable58(Sub572180Report {
            eax_field_10: state.field_10,
            ebx: 0x3D,
            ecx: 0,
            edx: 0,
            vtable: state.vtable,
        });
    }
    *out = if a4 != 33 { 1 } else { 0 };
    returned_true
}

// ---------------------------------------------------------------------------
// 0x00557E40 - four-byte UDP probe send under the global socket lock
// ---------------------------------------------------------------------------

/// One recorded `sendto` request issued by `sub_557E40`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub557e40Send {
    pub socket: u32,
    pub payload: [u8; 4],
    pub flags: i32,
    pub addr: [u8; 14],
    pub addr_len: usize,
}

/// `sub_557E40` @ `0x00557E40`.
///
/// Builds sockaddr: family 6, four 0xFF bytes at +2, six 0xFF bytes at +6,
/// and `htons(0x452)` at +12.  Two calls to `sub_547C96(EAX=dest, EDX=count,
/// EBX=0xFF)` produce those ten bytes.  The payload is `[0x00,0x01,0x08,0xBE]`
/// (`htons(1)` and `htons(0x8BE)`).  The global lock is entered before
/// `sendto(socket, buf, 4, 0, &addr, 14)` and left afterwards; the result is
/// `sendto_result != -1`.
pub fn sub_557e40_upgrade(
    socket: u32,
    mut enter_lock: impl FnMut(),
    mut leave_lock: impl FnMut(),
    mut sendto: impl FnMut(Sub557e40Send) -> i32,
) -> bool {
    let mut addr = [0u8; 14];
    addr[0..2].copy_from_slice(&6u16.to_le_bytes());
    addr[2..6].fill(0xFF);
    addr[6..12].fill(0xFF);
    addr[12..14].copy_from_slice(&0x0452u16.to_be_bytes());
    let payload = [0x00, 0x01, 0x08, 0xBE];
    enter_lock();
    let sent = sendto(Sub557e40Send {
        socket,
        payload,
        flags: 0,
        addr,
        addr_len: 14,
    });
    leave_lock();
    sent != -1
}

// ---------------------------------------------------------------------------
// 0x0056FBB0 - receive gate and address capture
// ---------------------------------------------------------------------------

/// Peer buffer fields used by `sub_56FBB0`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub56fbb0Peer {
    /// Bytes at `a2+4..a2+0x1C`.
    pub after4: [u8; 24],
    /// Byte reachable through the pointer at `a2+0x1C`.
    pub slot_byte: u8,
    /// Dword at `a2+0x24`.
    pub received_len: i32,
    /// 282 bytes at `a2+0x28`.
    pub data: [u8; 282],
}

/// Object fields used by `sub_56FBB0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub56fbb0Object {
    pub socket: u32,
    /// Dword at `+0x30`.
    pub mode_30: i32,
    /// Byte at `+0x3C`.
    pub flag_3c: u8,
    /// Dword at `+0x34`.
    pub expected_addr_len: u32,
}

/// `sub_56FBB0` @ `0x0056FBB0`.
///
/// `fromlen` starts at 16; `recvfrom(socket, a2+0x28, 282, 0, &from,
/// &fromlen)` writes its return to `a2+0x24`.  Non-positive counts fail; when
/// `a1[30] == 1` and `a1[0x3C] != 0`, `sub_557F00(a1, &from, count, data)`
/// must return zero.  A zero slot byte or `fromlen != a1[0x34]` clears the
/// slot byte and the count and fails.  Success calls `sub_56FA60(a1, &from,
/// a2+4)` and returns 1.
pub fn sub_56fbb0_upgrade(
    object: &Sub56fbb0Object,
    peer: &mut Sub56fbb0Peer,
    mut recvfrom: impl FnMut(u32, &mut [u8; 282], &mut [u8; 16], &mut i32) -> i32,
    mut filter_557f00: impl FnMut(&Sub56fbb0Object, &[u8; 16], i32, &[u8; 282]) -> i32,
    mut accept_56fa60: impl FnMut(&Sub56fbb0Object, &[u8; 16], &mut [u8; 24]),
) -> bool {
    let mut from = [0u8; 16];
    let mut fromlen = 16i32;
    let received = recvfrom(object.socket, &mut peer.data, &mut from, &mut fromlen);
    peer.received_len = received;
    if received <= 0 {
        return false;
    }
    if object.mode_30 == 1
        && object.flag_3c != 0
        && filter_557f00(object, &from, received, &peer.data) != 0
    {
        return false;
    }
    if peer.slot_byte == 0 || fromlen != object.expected_addr_len as i32 {
        peer.slot_byte = 0;
        peer.received_len = 0;
        return false;
    }
    accept_56fa60(object, &from, &mut peer.after4);
    true
}

// ---------------------------------------------------------------------------
// 0x0056FB30 - IPv4/IPv6 header builder
// ---------------------------------------------------------------------------

/// `sub_56FB30` @ `0x0056FB30`.
///
/// Reads the family selector from `*(u32*)(a1+0x30)`.  Selector 0 writes the
/// little-endian family 2, the byte-swapped port, `-1`, then clears eight
/// bytes at `out+8`; the resulting EAX is the fill helper's end pointer
/// (`out+16` for an 8-aligned base).  Selector 1 writes family 6, fills
/// `out+2..6` with zero, `out+6..12` with 0xFF, writes the byte-swapped port
/// at `out+12`, and returns the fill end pointer (`out+12` for an 8-aligned
/// base).  Other selectors return the incoming EAX unchanged.
pub fn sub_56fb30_upgrade(
    incoming_eax: u32,
    mode_30: u32,
    port: u16,
    out_ptr: u32,
    out: &mut [u8; 32],
) -> u32 {
    let port_bytes = port.to_be_bytes();
    match mode_30 {
        0 => {
            out[0..2].copy_from_slice(&2u16.to_le_bytes());
            out[2..4].copy_from_slice(&port_bytes);
            out[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
            out[8..16].fill(0);
            out_ptr.wrapping_add(16)
        }
        1 => {
            out[0..2].copy_from_slice(&6u16.to_le_bytes());
            out[2..6].fill(0);
            out[6..12].fill(0xFF);
            out[12..14].copy_from_slice(&port_bytes);
            out_ptr.wrapping_add(12)
        }
        _ => incoming_eax,
    }
}

// ---------------------------------------------------------------------------
// 0x00515A70 - four resource lookups and one fixed 10-argument callback
// ---------------------------------------------------------------------------

/// Resource ids written by `sub_515A70`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub515a70Globals {
    pub dword_8526dc: u32,
    pub dword_8526e0: u32,
    pub dword_8526e4: u32,
    pub dword_8526e8: u32,
}

/// Complete argument tuple of the `sub_4820F0` call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub515a70Dispatch {
    pub eax_mode: u32,
    pub edx_slot: usize,
    pub ecx_slot: usize,
    pub ebx_two: u32,
    pub stack: [u32; 6],
    pub globals: [u32; 4],
}

/// `sub_515A70` @ `0x00515A70`.
///
/// `sub_530080` is called with EAX=`0x1C, 0x82, 0x32E, 0x2FD` in that order
/// and the four results go to `dword_8526DC, E0, E4, E8`.  The mode is 2 when
/// a2 != 0 else 1.  `sub_4820F0` then gets EAX=mode, EDX=`&dword_8526DC`,
/// ECX=`&dword_8526E4`, EBX=2 and stack `[0, a1, 7, 2, 0x515CC0, -1]`.  Its
/// EAX return is returned.  The ECX value on entry is never read.
pub fn sub_515a70_upgrade(
    a1: u32,
    a2: u32,
    globals: &mut Sub515a70Globals,
    mut lookup_530080: impl FnMut(u32) -> u32,
    mut dispatch_4820f0: impl FnMut(Sub515a70Dispatch) -> i32,
) -> i32 {
    let mode = if a2 != 0 { 2 } else { 1 };
    globals.dword_8526dc = lookup_530080(0x1C);
    globals.dword_8526e0 = lookup_530080(0x82);
    globals.dword_8526e4 = lookup_530080(0x32E);
    globals.dword_8526e8 = lookup_530080(0x2FD);
    dispatch_4820f0(Sub515a70Dispatch {
        eax_mode: mode,
        edx_slot: 0,
        ecx_slot: 2,
        ebx_two: 2,
        stack: [0, a1, 7, 2, 0x0005_15CC, 0xFFFF_FFFF],
        globals: [
            globals.dword_8526dc,
            globals.dword_8526e0,
            globals.dword_8526e4,
            globals.dword_8526e8,
        ],
    })
}

// ---------------------------------------------------------------------------
// 0x00522FF0 - time bucket clamp and two-pair bucket update
// ---------------------------------------------------------------------------

/// Number of buckets at `0x008702B4` (each bucket is two dwords).
pub const SUB_522FF0_BUCKET_COUNT: usize = 4000;

/// `sub_522FF0` @ `0x00522FF0`.
///
/// If `dword_8287C8 != 0` nothing is done and the incoming EAX is returned.
/// Otherwise `index = trunc((a3 + offset_86FAB0) * 8.0)` is clamped to
/// `0..=0x139F`.  `sub_510AB0` is called through ESI=&result with the old
/// bucket pair and the two input dwords (EAX/EDX stack inputs), the returned
/// pair is written back to the bucket, and the clamped index is returned in
/// EAX.
pub fn sub_522ff0_upgrade(
    gate_8287c8: i32,
    incoming_eax: i32,
    input_pair: [u32; 2],
    a3: f32,
    offset_86fab0: f32,
    buckets: &mut [[u32; 2]; SUB_522FF0_BUCKET_COUNT],
    mut update_510ab0: impl FnMut([u32; 2], [u32; 2]) -> [u32; 2],
) -> i32 {
    if gate_8287c8 != 0 {
        return incoming_eax;
    }
    let mut index = ((a3 + offset_86fab0) * 8.0) as i32;
    if index < 0 {
        index = 0;
    } else if index > 0xF9F {
        index = 0xF9F;
    }
    let bucket = index as usize;
    let old = buckets[bucket];
    buckets[bucket] = update_510ab0(old, input_pair);
    index
}

// ---------------------------------------------------------------------------
// 0x004D5A60 - gauge colour threshold plus text metric and draw sequence
// ---------------------------------------------------------------------------

/// Mutable globals read by `sub_4D5A60`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sub4d5a60Globals {
    pub dword_7c4bec: i32,
    pub dword_853a98: i32,
    pub dword_853a9c: i32,
    pub flt_7cb08c: f32,
    pub flt_599a67: f32,
    pub flt_7cb070: f32,
    pub dword_5c09a0: u32,
}

/// `sub_4D5A60` @ `0x004D5A60`.
///
/// Reads `value = *(u32*)(a2+0xA08)`; below 64 nothing happens.  The colour
/// is `0x9FFAFA00` when `value >= 148` or `value & 0x1F >= 0x10`, otherwise
/// `0x9FFA0000`.  Then `sub_52F950(EAX=flt_7CB070)` runs, the colour is
/// stored at `0x005C09A0`, `sub_530080(EAX=0x381)` returns the text handle,
/// and `sub_52FA80(handle)` returns a float that `__CHP` truncates to y.  The
/// X coordinate is `(dword_853A98 - y) / 2`.  A second y is
/// `trunc(dword_853A9C - flt_7CB08C * flt_599A67)`, and when
/// `dword_7C4BEC == 1` and a1 == 0, `dword_853A9C / 2` is subtracted.  The
/// final call is `sub_52F670(EAX=handle, EDX=x, EBX=y)`.
pub fn sub_4d5a60_upgrade(
    a1: i32,
    value_a2_0xa08: i32,
    globals: &mut Sub4d5a60Globals,
    mut text_measure_52f950: impl FnMut(f32),
    mut lookup_530080: impl FnMut(i32) -> u32,
    mut text_offset_52fa80: impl FnMut(u32) -> f32,
    mut draw_52f670: impl FnMut(u32, i32, i32),
) {
    let special = globals.dword_7c4bec == 1;
    if value_a2_0xa08 < 64 {
        return;
    }
    let colour = if value_a2_0xa08 >= 148 || (value_a2_0xa08 & 0x1F) >= 0x10 {
        0x9FFA_FA00
    } else {
        0x9FFA_0000
    };
    text_measure_52f950(globals.flt_7cb070);
    globals.dword_5c09a0 = colour;
    let handle = lookup_530080(0x381);
    let base_y = text_offset_52fa80(handle);
    let y = base_y.trunc() as i32;
    let x = (globals.dword_853a98 - y) / 2;
    let mut draw_y = (globals.dword_853a9c as f64
        - globals.flt_7cb08c as f64 * globals.flt_599a67 as f64)
        .trunc() as i32;
    if special && a1 == 0 {
        draw_y -= globals.dword_853a9c / 2;
    }
    draw_52f670(handle, x, draw_y);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn upgrade21_sub_4faa80_attach_and_debug_format() {
        assert_eq!(SUB_4FAA80_ERROR_FORMAT, "Error %d on LoadLibrary %s\n");
        let mut loaded = Vec::new();
        let mut attached = Vec::new();
        let mut debug = Vec::new();
        let result = sub_4faa80_upgrade(
            "thrash.dll",
            0x77,
            |name| {
                loaded.push(name.to_string());
                0x1234
            },
            |a2, handle| {
                attached.push((a2, handle));
                0x5555
            },
            |line| debug.push(line.to_string()),
        );
        assert_eq!(result, 0x5555);
        assert_eq!(loaded, vec!["thrash.dll".to_string()]);
        assert_eq!(attached, vec![(0x77, 0x1234)]);
        assert!(debug.is_empty());
        let mut attach_calls = 0;
        let mut lines = Vec::new();
        let result = sub_4faa80_upgrade(
            "missing.dll",
            0x99,
            |_| 0,
            |_, _| {
                attach_calls += 1;
                1
            },
            |line| lines.push(line.to_string()),
        );
        assert_eq!(result, 0);
        assert_eq!(attach_calls, 0);
        assert_eq!(
            lines,
            vec!["Error 0 on LoadLibrary missing.dll\n".to_string()]
        );
    }

    #[test]
    fn upgrade21_sub_4f3d60_gate_pointer_return_and_callback_order() {
        let mut state = Sub4f3d60State {
            gate: 0,
            token: 0xABC,
            point: [1.5, 2.5, 3.5],
            out: [1, 2, 3],
            done: 9,
        };
        let calls = Cell::new(0);
        let result = sub_4f3d60_upgrade(
            0x1000,
            &mut state,
            |_, _| {
                calls.set(calls.get() + 1);
                [9, 9, 9]
            },
            |_| {
                calls.set(calls.get() + 1);
                77
            },
        );
        assert_eq!(result, 0x1000);
        assert_eq!(calls.get(), 0);
        assert_eq!(state.out, [1, 2, 3]);
        assert_eq!(state.done, 9);

        state.gate = 1;
        let log = RefCell::new(Vec::new());
        let mut seen_point = [0.0f32; 3];
        let result = sub_4f3d60_upgrade(
            0x1000,
            &mut state,
            |token, point| {
                log.borrow_mut().push(format!("transform {token}"));
                seen_point = point;
                [0xAA, 0xBB, 0xCC]
            },
            |token| {
                log.borrow_mut().push(format!("complete {token}"));
                0xDEAD_BEEF
            },
        );
        assert_eq!(result, 0xDEAD_BEEF);
        assert_eq!(state.out, [0xAA, 0xBB, 0xCC]);
        assert_eq!(state.done, 0xDEAD_BEEF);
        assert_eq!(seen_point, [1.5, 2.5, 3.5]);
        assert_eq!(
            log.borrow().clone(),
            vec!["transform 2748".to_string(), "complete 2748".to_string()]
        );
    }

    #[test]
    fn upgrade21_sub_4ed7f0_allocator_args_and_float_bits() {
        let mut allocs = Vec::new();
        let source = [1.5f32, -2.25, 0.125];
        let packet = sub_4ed7f0_upgrade(0x1122_3344, 3, &source, |site, size| {
            allocs.push((site, size));
            vec![0xEE; (size / 4) as usize]
        });
        assert_eq!(allocs, vec![(0x0059_A275, 24)]);
        assert_eq!(packet.size, 24);
        assert_eq!(packet.words.len(), 6);
        assert_eq!(&packet.words[0..3], &[0, 0x1122_3344, 3]);
        assert_eq!(&packet.words[3..6], &source.map(f32::to_bits));

        let mut allocs2 = Vec::new();
        let zero = sub_4ed7f0_upgrade(7, 0, &[], |site, size| {
            allocs2.push((site, size));
            vec![0; (size / 4) as usize]
        });
        assert_eq!(zero.size, 12);
        assert_eq!(zero.words, vec![0, 7, 0]);
        assert_eq!(allocs2, vec![(0x0059_A275, 12)]);
    }

    #[test]
    fn upgrade21_sub_4e7ad0_uses_prng_slots_two_and_three() {
        let x = ((30i32 as f64) * f64::from(f32::from_bits(0x3ACC_CCCD))) as f32;
        let y = ((40i32 as f64) * f64::from(f32::from_bits(0x3B08_8889))) as f32;
        let mut fill_calls = 0;
        let mut q1 = [4.0f32, 8.0];
        let mut q2 = [2.0, 16.0];
        let mut q3 = [1.0, 32.0];
        let mut q4 = [8.0, 4.0];
        let returned = sub_4e7ad0_upgrade(&mut q1, &mut q2, &mut q3, &mut q4, |slots| {
            fill_calls += 1;
            *slots = [11, 22, 30, 40];
        });
        let returned_bits = [returned[0].to_bits(), returned[1].to_bits()];
        assert_eq!(fill_calls, 1);
        assert_eq!(q1[0].to_bits(), (4.0 * x).to_bits());
        assert_eq!(q1[1].to_bits(), (8.0 * y).to_bits());
        assert_eq!(q2[0].to_bits(), (2.0 * x).to_bits());
        assert_eq!(q2[1].to_bits(), (16.0 * y).to_bits());
        assert_eq!(q4[0].to_bits(), (8.0 * x).to_bits());
        assert_eq!(q4[1].to_bits(), (4.0 * y).to_bits());
        assert_eq!(q3[0].to_bits(), (1.0 * x).to_bits());
        assert_eq!(q3[1].to_bits(), (32.0 * y).to_bits());
        assert_eq!(
            returned_bits,
            [(1.0f32 * x).to_bits(), (32.0f32 * y).to_bits()]
        );

        let mut r1 = [1.0f32, 1.0];
        let mut r2 = [1.0, 1.0];
        let mut r3 = [1.0, 1.0];
        let mut r4 = [1.0, 1.0];
        let _ = sub_4e7ad0_upgrade(&mut r1, &mut r2, &mut r3, &mut r4, |slots| {
            *slots = [-9, -8, 30, 40];
        });
        assert_eq!(r1[0].to_bits(), (1.0 * x).to_bits());
        assert_eq!(r1[1].to_bits(), (1.0 * y).to_bits());
        assert_eq!(r3[0].to_bits(), x.to_bits());
    }

    #[test]
    fn upgrade21_sub_5189f0_return_paths_and_hidden_callback_args() {
        let mut buffer = [0xAAu8; 0xC0];
        let calls = Cell::new(0);
        let result = sub_5189f0_upgrade(
            0x5000,
            0x1122_3344,
            0x6000,
            false,
            true,
            &mut buffer,
            |_, _| {
                calls.set(calls.get() + 1);
                1
            },
            |_, _, _| {
                calls.set(calls.get() + 1);
                1
            },
        );
        assert_eq!(result, Sub5189f0Return::Buffer(0x6000));
        assert_eq!(calls.get(), 0);
        assert!(buffer.iter().all(|&byte| byte == 0));

        let mut buffer = [0x55u8; 0xC0];
        let mut seen_field = 0;
        let result = sub_5189f0_upgrade(
            0x5000,
            0x1122_3344,
            0x6000,
            true,
            false,
            &mut buffer,
            |field, buf| {
                assert!(buf.iter().all(|&byte| byte == 0));
                seen_field = field;
                0x99
            },
            |_, _, _| 7,
        );
        assert_eq!(result, Sub5189f0Return::Object(0x5000));
        assert_eq!(seen_field, 0x1122_3344);
        assert_eq!(&buffer[..4], &0x1122_3344u32.to_le_bytes());
        assert!(buffer[4..].iter().all(|&byte| byte == 0));

        let mut buffer = [0u8; 0xC0];
        let result = sub_5189f0_upgrade(
            0x5000,
            0xAABB_CCDD,
            0x6000,
            true,
            true,
            &mut buffer,
            |_, _| 0x77,
            |lookup, buf, object| {
                assert_eq!(lookup, 0x77);
                assert_eq!(&buf[..4], &0xAABB_CCDDu32.to_le_bytes());
                assert_eq!(object, 0x5000);
                0x1234_5678
            },
        );
        assert_eq!(result, Sub5189f0Return::Callback(0x1234_5678));
    }

    #[test]
    fn upgrade21_sub_526160_root_argument_and_load_flag() {
        let kinds = ["Music", "Speech", "Ambience"];
        let numbers = [3i32, 12, -7, 100];
        let mut root_arg = 0;
        let mut seen_path = String::new();
        let mut flag = 5;
        let result = sub_526160_upgrade(
            0,
            0,
            &kinds,
            &numbers,
            |id| {
                root_arg = id;
                "D:\\NFS4\\".to_string()
            },
            |path| {
                seen_path = path.to_string();
                0
            },
            &mut flag,
        );
        assert_eq!(root_arg, 12);
        assert_eq!(result, 0);
        assert_eq!(flag, 5);
        assert_eq!(seen_path, "D:\\NFS4\\Audio\\Music\\Track03");

        let mut flag = 5;
        let result = sub_526160_upgrade(
            1,
            2,
            &kinds,
            &numbers,
            |id| {
                assert_eq!(id, 12);
                "X:\\".to_string()
            },
            |path| {
                assert_eq!(path, "X:\\Audio\\Speech\\Track-7");
                9
            },
            &mut flag,
        );
        assert_eq!(result, 9);
        assert_eq!(flag, 1);

        let mut flag = 0;
        let result = sub_526160_upgrade(
            2,
            1,
            &kinds,
            &numbers,
            |_| "R".to_string(),
            |path| {
                assert_eq!(path, "RAudio\\Ambience\\Track12");
                0
            },
            &mut flag,
        );
        assert_eq!(result, 0);
        assert_eq!(flag, 0);
    }

    #[test]
    fn upgrade21_sub_537b20_all_strip_tuples_and_last_return() {
        let mut fills = Vec::new();
        let result = sub_537b20_upgrade(
            1,
            0x1234,
            100,
            200,
            30,
            40,
            5,
            6,
            7,
            8,
            |a, b, c, d, e, f, g, h| fills.push((a, b, c, d, e, f, g, h)),
            |_| panic!("strips must not run when gated"),
        );
        assert_eq!(result, 0x1234);
        assert!(fills.is_empty());

        let mut fills = Vec::new();
        let mut strips = Vec::new();
        let result = sub_537b20_upgrade(
            0,
            0x1234,
            100,
            200,
            30,
            40,
            5,
            6,
            7,
            8,
            |a, b, c, d, e, f, g, h| fills.push((a, b, c, d, e, f, g, h)),
            |call| {
                strips.push(call);
                match strips.len() {
                    1 => 0x11,
                    2 => 0x22,
                    3 => 0x33,
                    _ => 0x44,
                }
            },
        );
        assert_eq!(result, 0x44);
        assert_eq!(fills, vec![(100, 200, 230, 140, 5, 6, 7, 8)]);
        assert_eq!(strips.len(), 4);
        assert_eq!(
            strips[0],
            Sub537b20Call {
                eax: 100,
                edx: 199,
                ecx: 230,
                ebx: 100,
                arg1: 0xFF72_7EB3,
                arg2: 0xFF00_0000,
            }
        );
        assert_eq!(
            strips[1],
            Sub537b20Call {
                eax: 140,
                edx: 199,
                ecx: 230,
                ebx: 140,
                arg1: 0xFF72_7EB3,
                arg2: 0xFF00_0000,
            }
        );
        assert_eq!(
            strips[2],
            Sub537b20Call {
                eax: 100,
                edx: 199,
                ecx: 199,
                ebx: 140,
                arg1: 0xFF72_7EB3,
                arg2: 0xFF72_7EB3,
            }
        );
        assert_eq!(
            strips[3],
            Sub537b20Call {
                eax: 100,
                edx: 240,
                ecx: 230,
                ebx: 140,
                arg1: 0xFF00_0000,
                arg2: 0xFF00_0000,
            }
        );
    }

    #[test]
    fn upgrade21_sub_539e60_setup_calls_and_float_projection() {
        let mut first = Vec::new();
        let mut second = Vec::new();
        let mut projection = None;
        let result = sub_539e60_upgrade(
            100,
            200,
            300,
            400,
            100,
            7,
            |a, b, c, d| first.push((a, b, c, d)),
            |a, b, c, d| second.push((a, b, c, d)),
            |projected| {
                projection = Some(projected);
                0x555
            },
        );
        assert_eq!(result, 0x555);
        assert_eq!(first, vec![(100, 200, 300, 400)]);
        assert_eq!(second, vec![(50, 40, 300, 400)]);
        let projected = projection.unwrap();
        assert_eq!(
            (
                projected.a1,
                projected.a2,
                projected.a3,
                projected.a4,
                projected.half_a5,
                projected.height,
                projected.a6
            ),
            (100.0, 200.0, 300.0, 400.0, 50.0, 40.0, 7)
        );

        let mut second2 = Vec::new();
        let mut projection2 = None;
        let _ = sub_539e60_upgrade(
            1,
            2,
            3,
            4,
            5,
            6,
            |_, _, _, _| {},
            |a, b, c, d| second2.push((a, b, c, d)),
            |projected| {
                projection2 = Some(projected);
                0
            },
        );
        assert_eq!(second2, vec![(2, 1, 3, 4)]);
        let projected = projection2.unwrap();
        assert_eq!((projected.half_a5, projected.height), (2.0, 1.0));
    }

    #[test]
    fn upgrade21_sub_5045c0_report_tuple_and_return() {
        let messages = ["msg0", "msg1", "msg2", "msg3", "msg4", "msg5"];
        let severities = ["sev0", "sev1", "sev2", "sev3", "sev4", "sev5"];
        let mut seen = None;
        let result = sub_5045c0_upgrade(
            2,
            || 0x1F_FFFF,
            &messages,
            &severities,
            |severity, value, message| {
                seen = Some((severity.to_string(), value, message.to_string()));
                77
            },
        );
        assert_eq!(result, 77);
        assert_eq!(
            seen,
            Some(("sev2".to_string(), 0x1F_FFFF, "msg2".to_string()))
        );
        let mut called = false;
        let result = sub_5045c0_upgrade(
            4,
            || 0x20_0000,
            &messages,
            &severities,
            |_, _, _| {
                called = true;
                1
            },
        );
        assert_eq!(result, 0x20_0000);
        assert!(!called);
    }

    #[test]
    fn upgrade21_sub_505610_global_words_and_restore_order() {
        let mut field = 5u32;
        let mut globals = Sub505610Globals {
            dword_5be94c: 0,
            dword_5be950: 0,
            dword_5be954: 0,
            word_5be930: 0,
        };
        let mut version_args = Vec::new();
        let mut swaps = Vec::new();
        let mut tails = Vec::new();
        let result = sub_505610_upgrade(
            &mut field,
            &[7, 5, 9, 5],
            |value| {
                version_args.push(value);
                100
            },
            |entry| swaps.push(entry),
            |saved, other| tails.push((saved, other)),
            0xABCD,
            &mut globals,
        );
        assert_eq!(result, 0);
        assert_eq!(field, 5);
        assert_eq!(version_args, vec![0x82]);
        assert_eq!(swaps, vec![7, 9]);
        assert_eq!(tails, vec![(5, 0xABCD)]);
        assert_eq!(
            globals,
            Sub505610Globals {
                dword_5be94c: -1,
                dword_5be950: -1,
                dword_5be954: -1,
                word_5be930: 0xFFAF,
            }
        );

        let mut field = 7u32;
        let mut globals = Sub505610Globals {
            dword_5be94c: 0,
            dword_5be950: 0,
            dword_5be954: 0,
            word_5be930: 0,
        };
        let mut swaps = Vec::new();
        let _ = sub_505610_upgrade(
            &mut field,
            &[7, 9],
            |_| 181,
            |entry| swaps.push(entry),
            |_, _| {},
            0,
            &mut globals,
        );
        assert_eq!(swaps, vec![9]);
        assert_eq!(field, 7);
        assert_eq!(globals.word_5be930, 0);
    }

    #[test]
    fn upgrade21_sub_54f1c0_window_sequence_and_returned_height() {
        let log = RefCell::new(Vec::new());
        let mut globals = Sub54f1c0Globals::default();
        let result = sub_54f1c0_upgrade(
            10,
            20,
            300,
            400,
            |hwnd, index| {
                log.borrow_mut().push(format!("style {hwnd:x} {index}"));
                0x00CF_0000
            },
            |rect, style, menu| {
                log.borrow_mut()
                    .push(format!("adjust {style:x} {menu} {:?}", rect));
                rect.left -= 8;
                rect.top -= 30;
                rect.right += 8;
                rect.bottom += 30;
            },
            |hwnd, after, x, y, width, height, flags| {
                log.borrow_mut().push(format!(
                    "setpos {hwnd:x} {after} {x} {y} {width} {height} {flags}"
                ));
            },
            |hwnd, rect| {
                log.borrow_mut().push(format!("client {hwnd:x}"));
                *rect = WinRect {
                    left: 30,
                    top: 40,
                    right: 830,
                    bottom: 640,
                };
            },
            |hwnd, x, y| {
                log.borrow_mut().push(format!("to_screen {hwnd:x} {x} {y}"));
                *x += 100;
                *y += 200;
            },
            &mut globals,
        );
        assert_eq!(result, 600);
        assert_eq!(
            globals,
            Sub54f1c0Globals {
                dword_9ed664: 800,
                dword_9edab8: 130,
                dword_9edabc: 240,
                dword_9ed668: 600,
            }
        );
        let log = log.into_inner();
        assert_eq!(log.len(), 6);
        assert_eq!(log[0], "style 9edaa8 -16");
        assert_eq!(
            log[1],
            "adjust cf0000 false WinRect { left: 10, top: 20, right: 410, bottom: 320 }"
        );
        assert_eq!(log[2], "setpos 9edaa8 0 2 -10 416 360 20");
        assert_eq!(log[3], "client 9edaa8");
        assert_eq!(log[4], "to_screen 9edaa8 30 40");
        assert_eq!(log[5], "to_screen 9edaa8 830 640");
    }

    #[test]
    fn upgrade21_sub_56abb0_create_extract_make_and_release_paths() {
        let mut create_calls = Vec::new();
        let mut extract_calls = Vec::new();
        let mut make_calls: Vec<(Sub56abb0Extracted, u32, u32)> = Vec::new();
        let mut release_calls: Vec<(u32, u32)> = Vec::new();
        let result = sub_56abb0_upgrade(
            0x11,
            0x22,
            0x33,
            0x44,
            0x55,
            |call| {
                create_calls.push(call);
                0
            },
            |handle| {
                extract_calls.push(handle);
                Sub56abb0Extracted {
                    v11: 0,
                    v12: 0,
                    v13_0: 0,
                    v10: 0,
                    v9: 0,
                }
            },
            |_, _, _| 1,
            |_, _| {},
        );
        assert_eq!(result, 0);
        assert_eq!(
            create_calls,
            vec![Sub56abb0CreateCall {
                eax_global: 0x009E_D650,
                edx_a1: 0x11,
                ebx_a2: 0x22,
                ecx_incoming_ebx: 0x44,
                stack: [0, 0, 0x55, 0],
            }]
        );
        assert!(extract_calls.is_empty());
        assert!(make_calls.is_empty());
        assert!(release_calls.is_empty());

        let extracted = Sub56abb0Extracted {
            v11: 0xA1,
            v12: 0xB2,
            v13_0: 0xC3,
            v10: -4,
            v9: 0x55,
        };
        let mut make_calls = Vec::new();
        let mut release_calls = Vec::new();
        let result = sub_56abb0_upgrade(
            1,
            2,
            3,
            4,
            5,
            |_| 0x100,
            |handle| {
                assert_eq!(handle, 0x100);
                extracted
            },
            |values, a3, handle| {
                make_calls.push((values, a3, handle));
                0x9000
            },
            |global, handle| release_calls.push((global, handle)),
        );
        assert_eq!(result, 0x9000);
        assert_eq!(make_calls, vec![(extracted, 3, 0x100)]);
        assert!(release_calls.is_empty());

        let result = sub_56abb0_upgrade(
            1,
            2,
            3,
            4,
            5,
            |_| 0x200,
            |_| extracted,
            |values, a3, handle| {
                make_calls.push((values, a3, handle));
                0
            },
            |global, handle| release_calls.push((global, handle)),
        );
        assert_eq!(result, 0);
        assert_eq!(release_calls, vec![(0x009E_D650, 0x200)]);
    }

    #[test]
    fn upgrade21_sub_575ac0_status_bit_and_lock_lifecycle() {
        let log = RefCell::new(Vec::new());
        let mut lock = None;
        let handles = [0x111u32, 0x777];
        let result = sub_575ac0_upgrade(
            1,
            &mut lock,
            || {
                log.borrow_mut().push("create".to_string());
                0xCAFE
            },
            |id| log.borrow_mut().push(format!("enter {id:x}")),
            |id| log.borrow_mut().push(format!("leave {id:x}")),
            |value| log.borrow_mut().push(format!("sle {value}")),
            |index| {
                log.borrow_mut().push(format!("valid {index}"));
                true
            },
            &handles,
            |handle| {
                log.borrow_mut().push(format!("status {handle:x}"));
                0x180
            },
        );
        assert!(result);
        assert_eq!(lock, Some(0xCAFE));
        assert_eq!(
            log.into_inner(),
            vec![
                "sle 0".to_string(),
                "create".to_string(),
                "enter cafe".to_string(),
                "valid 1".to_string(),
                "status 777".to_string(),
                "leave cafe".to_string(),
            ]
        );

        let mut created = 0;
        let result = sub_575ac0_upgrade(
            1,
            &mut lock,
            || {
                created += 1;
                1
            },
            |_| {},
            |_| {},
            |_| {},
            |_| true,
            &handles,
            |handle| {
                assert_eq!(handle, 0x777);
                0x100
            },
        );
        assert!(!result);
        assert_eq!(created, 0);

        let result = sub_575ac0_upgrade(
            1,
            &mut lock,
            || {
                created += 1;
                1
            },
            |_| {},
            |_| {},
            |_| {},
            |_| true,
            &handles,
            |_| 0x80,
        );
        assert!(result);
        let result = sub_575ac0_upgrade(
            0,
            &mut lock,
            || {
                created += 1;
                1
            },
            |_| {},
            |_| {},
            |_| {},
            |_| false,
            &handles,
            |_| panic!("invalid devices must not query the modem status"),
        );
        assert!(!result);
        assert_eq!(created, 0);
    }

    #[test]
    fn upgrade21_sub_571910_dispatch_args_and_post_dispatch_copy() {
        let mut flag_ac = 0u32;
        let mut setup_store = [0u32; 5];
        let mut template = [0u32; 20];
        for (index, word) in template.iter_mut().enumerate() {
            *word = 0x100 + index as u32;
        }
        let mut scratch = [0u32; 43];
        let mut out = [0u32; 13];
        let mut calls = Vec::new();
        let result = sub_571910_upgrade(
            0xAAA0,
            &mut flag_ac,
            &mut setup_store,
            Some([10, 20, 30, 40, 50]),
            &mut template,
            &mut scratch,
            &mut out,
            0x1234,
            |args, template, scratch| {
                calls.push(args);
                template[7] = 0xAAAA;
                template[1] = 1;
                scratch[0] = 99;
            },
        );
        assert!(result);
        assert_eq!(setup_store, [10, 20, 30, 40, 50]);
        assert_eq!(
            calls,
            vec![Sub571910DispatchArgs {
                a1_ptr: 0xAAA0,
                ebx: 0x72,
                stack0: 0xAC,
                stack1: 0x2468,
            }]
        );
        assert_eq!(template[7], 0xAAAA);
        assert_eq!(scratch[0], 99);
        assert_eq!(out[0], 0xAAAA);
        assert_eq!(out[1], 0x108);
        assert_eq!(out[12], 0x113);

        let mut flag_ac = 0u32;
        let mut setup_store = [0u32; 5];
        let mut template = [0u32; 20];
        let mut scratch = [0u32; 43];
        let mut out = [0u32; 13];
        let mut called = false;
        let result = sub_571910_upgrade(
            1,
            &mut flag_ac,
            &mut setup_store,
            None,
            &mut template,
            &mut scratch,
            &mut out,
            1,
            |_, _, _| called = true,
        );
        assert!(!result);
        assert!(!called);

        let mut flag_ac = 1u32;
        let mut setup_store = [9u32; 5];
        let mut template = [0u32; 20];
        template[1] = 1;
        let mut scratch = [0u32; 43];
        let mut out = [0u32; 13];
        let mut called = false;
        let result = sub_571910_upgrade(
            1,
            &mut flag_ac,
            &mut setup_store,
            None,
            &mut template,
            &mut scratch,
            &mut out,
            0x10,
            |args, template, _| {
                assert_eq!(args.stack1, 0x20);
                called = true;
                template[1] = 0;
            },
        );
        assert!(!result);
        assert!(called);
        assert_eq!(setup_store, [9u32; 5]);
        assert_eq!(out[0], 0);

        let mut flag_ac = 1u32;
        let mut setup_store = [9u32; 5];
        let mut template = [0u32; 20];
        let mut scratch = [0u32; 43];
        let mut out = [0u32; 13];
        let mut called = false;
        let result = sub_571910_upgrade(
            1,
            &mut flag_ac,
            &mut setup_store,
            Some([1, 2, 3, 4, 5]),
            &mut template,
            &mut scratch,
            &mut out,
            1,
            |_, _, _| called = true,
        );
        assert!(!result);
        assert!(!called);
        assert_eq!(setup_store, [9u32; 5]);
    }

    #[test]
    fn upgrade21_sub_4fbae0_send_payload_cleanup_and_return() {
        let log = RefCell::new(Vec::new());
        let mut state = Sub4fbae0State {
            word_82650c: 0,
            dword_82651c: 1,
            dword_7c4d40: 9,
        };
        let result = sub_4fbae0_upgrade(
            &mut state,
            |arg| {
                log.borrow_mut().push(format!("host {arg}"));
                0
            },
            |eax, buf, len| {
                log.borrow_mut().push(format!("send {eax} {buf:?} {len}"));
            },
            || log.borrow_mut().push("cleanup_a".to_string()),
            || log.borrow_mut().push("cleanup_b".to_string()),
            || log.borrow_mut().push("step".to_string()),
            |eax, ebx| {
                log.borrow_mut().push(format!("finalize {eax} {ebx}"));
                0x77
            },
        );
        assert_eq!(result, 0x77);
        assert_eq!(state.dword_7c4d40, 0);
        assert_eq!(
            log.borrow().clone(),
            vec![
                "cleanup_a".to_string(),
                "cleanup_b".to_string(),
                "step".to_string(),
                "finalize 0 0".to_string(),
            ]
        );
        log.borrow_mut().clear();

        let mut state2 = Sub4fbae0State {
            word_82650c: 1,
            dword_82651c: 2,
            dword_7c4d40: 3,
        };
        let result = sub_4fbae0_upgrade(
            &mut state2,
            |arg| {
                log.borrow_mut().push(format!("host {arg}"));
                0
            },
            |_, _, _| log.borrow_mut().push("send".to_string()),
            || log.borrow_mut().push("cleanup_a".to_string()),
            || log.borrow_mut().push("cleanup_b".to_string()),
            || log.borrow_mut().push("step".to_string()),
            |_, _| {
                log.borrow_mut().push("finalize".to_string());
                5
            },
        );
        assert_eq!(result, 5);
        assert_eq!(state2.dword_7c4d40, 0);
        assert_eq!(
            log.borrow().clone(),
            vec![
                "host 5".to_string(),
                "step".to_string(),
                "finalize".to_string(),
            ]
        );
        log.borrow_mut().clear();

        let mut state3 = Sub4fbae0State {
            word_82650c: 1,
            dword_82651c: 2,
            dword_7c4d40: 4,
        };
        let result = sub_4fbae0_upgrade(
            &mut state3,
            |_| 1,
            |eax, buf, len| {
                log.borrow_mut().push(format!("send {eax} {buf:?} {len}"));
            },
            || log.borrow_mut().push("cleanup_a".to_string()),
            || log.borrow_mut().push("cleanup_b".to_string()),
            || log.borrow_mut().push("step".to_string()),
            |_, _| 6,
        );
        assert_eq!(result, 6);
        assert_eq!(
            log.borrow().clone(),
            vec!["send 0 [7, 0, 12, 0] 4".to_string(), "step".to_string(),]
        );
        log.borrow_mut().clear();

        let mut state4 = Sub4fbae0State {
            word_82650c: 1,
            dword_82651c: 1,
            dword_7c4d40: 5,
        };
        let result = sub_4fbae0_upgrade(
            &mut state4,
            |_| panic!("mode 1 must not consult the host check"),
            |eax, buf, len| {
                log.borrow_mut().push(format!("send {eax} {buf:?} {len}"));
            },
            || log.borrow_mut().push("cleanup_a".to_string()),
            || log.borrow_mut().push("cleanup_b".to_string()),
            || log.borrow_mut().push("step".to_string()),
            |_, _| 7,
        );
        assert_eq!(result, 7);
        assert_eq!(
            log.borrow().clone(),
            vec![
                "send 0 [7, 0, 12, 0] 4".to_string(),
                "cleanup_a".to_string(),
                "cleanup_b".to_string(),
                "step".to_string(),
            ]
        );
    }

    #[test]
    fn upgrade21_sub_522ad0_handle_and_compute_argument_flow() {
        let mut object = Sub522ad0Object {
            field_274: 0,
            field_1f0: 0.0,
            field_dc: 14.5,
            field_300: 0xAA,
            field_8: 1.5,
            field_34: 2.5,
        };
        let other = Sub522ad0Other {
            field_38: 3.5,
            field_44: 4.5,
        };
        let log = RefCell::new(Vec::new());
        let mut compute_seen = None;
        let mut followups = 0;
        sub_522ad0_upgrade(
            &mut object,
            &other,
            |edx| {
                log.borrow_mut().push(format!("resolve {edx}"));
                0x777
            },
            |handle| log.borrow_mut().push(format!("notify {handle:x}")),
            |args| {
                compute_seen = Some(args);
                log.borrow_mut().push("compute".to_string());
                9.25
            },
            || {
                followups += 1;
                log.borrow_mut().push("followup".to_string());
            },
        );
        assert_eq!(object.field_274, 0x777);
        assert_eq!(object.field_1f0, 9.25);
        assert_eq!(
            compute_seen,
            Some(Sub522ad0Compute {
                eax_field_300: 0xAA,
                edx_field_34: 2.5,
                ecx_other_44: 4.5,
                ebx_field_8: 1.5,
                stack0_other_38: 3.5,
                stack1_zero: 0,
            })
        );
        assert_eq!(followups, 1);
        assert_eq!(
            log.borrow().clone(),
            vec![
                "resolve 1".to_string(),
                "notify 777".to_string(),
                "compute".to_string(),
                "followup".to_string(),
            ]
        );

        let mut boundary = Sub522ad0Object {
            field_dc: 15.0,
            ..object
        };
        let mut followups = 0;
        sub_522ad0_upgrade(
            &mut boundary,
            &other,
            |_| 1,
            |_| {},
            |_| 2.0,
            || followups += 1,
        );
        assert_eq!(boundary.field_1f0, 2.0);
        assert_eq!(followups, 0);
    }

    #[test]
    fn upgrade21_sub_5715b0_vtable_arguments_and_one_time_init() {
        let mut counter = 0;
        let mut state = Sub5715b0State {
            vtable: 0x9000,
            ..Default::default()
        };
        let log = RefCell::new(Vec::new());
        let mut init_calls = Vec::new();
        let mut register_calls = Vec::new();
        let mut acquire_calls = Vec::new();
        let mut fill_calls = Vec::new();
        let result = sub_5715b0_upgrade(
            &mut counter,
            &mut state,
            [0x11u8; 16],
            "speed",
            "track",
            0xAAAA,
            |vtable| {
                init_calls.push(vtable);
                1
            },
            || log.borrow_mut().push("enter".to_string()),
            |callback| {
                log.borrow_mut().push("register".to_string());
                register_calls.push(callback);
            },
            || log.borrow_mut().push("leave".to_string()),
            |param, vtable, ebx| {
                acquire_calls.push((param, vtable, ebx));
                5
            },
            |ready, header, length| {
                fill_calls.push((ready, length));
                header.fill(0x22);
            },
        );
        assert_eq!(result, 250);
        assert_eq!(counter, 1);
        assert_eq!(init_calls, vec![0x9000]);
        assert_eq!(register_calls, vec![0x0057_1590]);
        assert_eq!(
            log.borrow().clone(),
            vec![
                "enter".to_string(),
                "register".to_string(),
                "leave".to_string()
            ]
        );
        assert_eq!(acquire_calls, vec![(0xAAAA, 0x9000, 0x0055_76B0)]);
        assert_eq!(fill_calls, vec![(5, 0x10)]);
        assert_eq!(state.ready_result, 5);
        assert_eq!(state.armed_flag, 1);
        assert_eq!(state.header_38, [0x22; 16]);
        assert_eq!(state.header_94, [0x11; 16]);
        assert_eq!(&state.name51[..5], b"speed");
        assert!(state.name51[5..].iter().all(|&byte| byte == 0));
        assert_eq!(&state.other19[..5], b"track");
        assert!(state.other19[5..].iter().all(|&byte| byte == 0));

        let long_name = "name-that-is-definitely-longer-than-fifty-one-bytes-0123456789";
        let mut acquire_calls2 = Vec::new();
        let result = sub_5715b0_upgrade(
            &mut counter,
            &mut state,
            [0x33u8; 16],
            long_name,
            "z",
            0xBBBB,
            |_| panic!("init must run only once"),
            || panic!("lock enter must not repeat"),
            |_| panic!("register must not repeat"),
            || panic!("lock leave must not repeat"),
            |param, vtable, ebx| {
                acquire_calls2.push((param, vtable, ebx));
                9
            },
            |_, _, _| {},
        );
        assert_eq!(result, 250);
        assert_eq!(counter, 2);
        assert_eq!(acquire_calls2, vec![(0xBBBB, 0x9000, 0x0055_76B0)]);
        assert_eq!(state.ready_result, 9);
        assert_eq!(state.header_94, [0x33; 16]);
        assert_eq!(state.name51[..51], long_name.as_bytes()[..51]);
        assert_eq!(state.other19[0], b'z');
        assert!(state.other19[1..].iter().all(|&byte| byte == 0));

        let mut counter2 = 0;
        let mut failed_state = Sub5715b0State {
            vtable: 0x7000,
            ..Default::default()
        };
        let result = sub_5715b0_upgrade(
            &mut counter2,
            &mut failed_state,
            [0u8; 16],
            "",
            "",
            0,
            |_| 0,
            || panic!("lock must not be entered"),
            |_| panic!("register must not run"),
            || panic!("lock leave must not run"),
            |_, _, _| panic!("acquire must not run"),
            |_, _, _| panic!("fill must not run"),
        );
        assert_eq!(result, 0);
        assert_eq!(counter2, 1);
        assert_eq!(failed_state.armed_flag, 0);
        let result = sub_5715b0_upgrade(
            &mut counter2,
            &mut failed_state,
            [0u8; 16],
            "x",
            "y",
            0x10,
            |_| panic!("init is skipped after the first call"),
            || panic!("lock must not repeat"),
            |_| panic!("register must not repeat"),
            || panic!("lock leave must not repeat"),
            |param, vtable, ebx| {
                assert_eq!((param, vtable, ebx), (0x10, 0x7000, 0x0055_76B0));
                0
            },
            |_, _, _| panic!("fill must not run for a zero acquire result"),
        );
        assert_eq!(result, 0);
        assert_eq!(counter2, 2);
        assert_eq!(failed_state.ready_result, 0);
        assert_eq!(failed_state.armed_flag, 0);
        assert!(failed_state.name51.iter().all(|&byte| byte == 0));
    }

    #[test]
    fn upgrade21_sub_572180_attach_dispatch_return_and_report() {
        let a1_ptr = 0x1234_5678;
        let mut state = Sub572180State {
            active_template: None,
            field_44: 0,
            field_10: 0x777,
            vtable: 0x888,
        };
        let mut local_template = [0u32; 20];
        local_template[4] = 0xDEAD_BEEF;
        local_template[7] = 0x55;
        let mut out = -1;
        let mut dispatch_calls = Vec::new();
        let mut seen_template = [0u32; 20];
        let mut report_calls = Vec::new();
        let result = sub_572180_upgrade(
            &mut state,
            a1_ptr,
            local_template,
            0x11,
            0x22,
            0x21,
            0x44,
            &mut out,
            |active, args| {
                dispatch_calls.push(args);
                seen_template = *active;
                active[1] = 5;
                active[0] = 0x999;
            },
            |report| report_calls.push(report),
        );
        assert!(result);
        assert_eq!(out, 0);
        assert!(state.active_template.is_none());
        assert_eq!(seen_template[4], a1_ptr);
        assert_eq!(seen_template[7], 0x55);
        assert_eq!(
            dispatch_calls,
            vec![Sub572180Dispatch {
                edx_a2: 0x11,
                ecx_a3: 0x22,
                ebx_a4: 0x21,
                stack_a5: 0x44,
            }]
        );
        assert_eq!(
            report_calls,
            vec![Sub572180Report {
                eax_field_10: 0x777,
                ebx: 0x3D,
                ecx: 0,
                edx: 0,
                vtable: 0x888,
            }]
        );

        let preexisting = [0xABCu32; 20];
        let mut state2 = Sub572180State {
            active_template: Some(preexisting),
            field_44: 1,
            field_10: 0x111,
            vtable: 0x222,
        };
        let local_template2 = [0u32; 20];
        let mut out2 = -1;
        let mut dispatch_calls2 = Vec::new();
        let mut report_calls2 = Vec::new();
        let result = sub_572180_upgrade(
            &mut state2,
            a1_ptr,
            local_template2,
            1,
            2,
            61,
            3,
            &mut out2,
            |active, args| {
                dispatch_calls2.push(args);
                active[1] = 1;
            },
            |report| report_calls2.push(report),
        );
        assert!(!result);
        assert_eq!(out2, 1);
        assert!(report_calls2.is_empty());
        assert_eq!(
            dispatch_calls2,
            vec![Sub572180Dispatch {
                edx_a2: 1,
                ecx_a3: 2,
                ebx_a4: 61,
                stack_a5: 3,
            }]
        );
        assert_eq!(state2.active_template.as_ref().unwrap()[1], 1);
        assert_eq!(state2.active_template.as_ref().unwrap()[4], 0xABC);

        let mut state3 = Sub572180State {
            active_template: None,
            field_44: 1,
            field_10: 0,
            vtable: 0,
        };
        let mut out3 = -1;
        let mut report_calls3 = Vec::new();
        let result = sub_572180_upgrade(
            &mut state3,
            a1_ptr,
            [0u32; 20],
            0,
            0,
            44,
            0,
            &mut out3,
            |_, _| {},
            |report| report_calls3.push(report),
        );
        assert!(!result);
        assert_eq!(out3, 1);
        assert!(report_calls3.is_empty());
        assert!(state3.active_template.is_none());
    }

    #[test]
    fn upgrade21_sub_557e40_probe_payload_sockaddr_and_lock_order() {
        let log = RefCell::new(Vec::new());
        let mut sends = Vec::new();
        let result = sub_557e40_upgrade(
            0x44,
            || log.borrow_mut().push("enter".to_string()),
            || log.borrow_mut().push("leave".to_string()),
            |send| {
                log.borrow_mut().push("send".to_string());
                sends.push(send);
                4
            },
        );
        assert!(result);
        assert_eq!(
            log.borrow().clone(),
            vec!["enter".to_string(), "send".to_string(), "leave".to_string()]
        );
        assert_eq!(sends.len(), 1);
        let send = sends[0];
        assert_eq!(send.socket, 0x44);
        assert_eq!(send.payload, [0x00, 0x01, 0x08, 0xBE]);
        assert_eq!(send.flags, 0);
        assert_eq!(send.addr_len, 14);
        assert_eq!(
            send.addr,
            [0x06, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x04, 0x52]
        );
        assert!(!sub_557e40_upgrade(0x44, || {}, || {}, |_| -1));
        assert!(sub_557e40_upgrade(0x44, || {}, || {}, |_| 0));
    }

    #[test]
    fn upgrade21_sub_56fbb0_receive_gate_and_address_accept() {
        let object = Sub56fbb0Object {
            socket: 0x50,
            mode_30: 1,
            flag_3c: 1,
            expected_addr_len: 14,
        };
        let mut peer = Sub56fbb0Peer {
            after4: [0; 24],
            slot_byte: 1,
            received_len: 0,
            data: [0; 282],
        };
        let mut recv_calls = Vec::new();
        let mut filter_calls = 0;
        let mut accept_calls = Vec::new();
        let result = sub_56fbb0_upgrade(
            &object,
            &mut peer,
            |socket, data, from, fromlen| {
                recv_calls.push((socket, *fromlen));
                data[0] = 1;
                data[1] = 2;
                from[0] = 9;
                *fromlen = 14;
                5
            },
            |_, _, length, data| {
                assert_eq!(length, 5);
                assert_eq!(data[0], 1);
                filter_calls += 1;
                0
            },
            |_, from, after| {
                accept_calls.push((from[0], after[0]));
                after[0] = 0x77;
            },
        );
        assert!(result);
        assert_eq!(recv_calls, vec![(0x50, 16)]);
        assert_eq!(filter_calls, 1);
        assert_eq!(peer.received_len, 5);
        assert_eq!(peer.slot_byte, 1);
        assert_eq!(peer.after4[0], 0x77);
        assert_eq!(accept_calls, vec![(9, 0)]);

        let mut peer_zero = Sub56fbb0Peer {
            after4: [0; 24],
            slot_byte: 1,
            received_len: 0,
            data: [0; 282],
        };
        let mut filter_called = false;
        let result = sub_56fbb0_upgrade(
            &object,
            &mut peer_zero,
            |_, _, _, _| 0,
            |_, _, _, _| {
                filter_called = true;
                0
            },
            |_, _, _| panic!("accept must not run for a zero byte count"),
        );
        assert!(!result);
        assert!(!filter_called);
        assert_eq!(peer_zero.received_len, 0);

        let mut peer_filtered = Sub56fbb0Peer {
            after4: [0; 24],
            slot_byte: 1,
            received_len: 0,
            data: [0; 282],
        };
        let result = sub_56fbb0_upgrade(
            &object,
            &mut peer_filtered,
            |_, _, _, fromlen| {
                *fromlen = 14;
                5
            },
            |_, _, _, _| 1,
            |_, _, _| panic!("accept must not run for filtered packets"),
        );
        assert!(!result);
        assert_eq!(peer_filtered.received_len, 5);
        assert_eq!(peer_filtered.slot_byte, 1);

        let mut peer_len = Sub56fbb0Peer {
            after4: [0; 24],
            slot_byte: 1,
            received_len: 0,
            data: [0; 282],
        };
        let result = sub_56fbb0_upgrade(
            &object,
            &mut peer_len,
            |_, _, _, fromlen| {
                *fromlen = 13;
                5
            },
            |_, _, _, _| 0,
            |_, _, _| panic!("accept must not run with a wrong address length"),
        );
        assert!(!result);
        assert_eq!(peer_len.received_len, 0);
        assert_eq!(peer_len.slot_byte, 0);

        let mut peer_slot = Sub56fbb0Peer {
            after4: [0; 24],
            slot_byte: 0,
            received_len: 0,
            data: [0; 282],
        };
        let result = sub_56fbb0_upgrade(
            &object,
            &mut peer_slot,
            |_, _, _, fromlen| {
                *fromlen = 14;
                5
            },
            |_, _, _, _| 0,
            |_, _, _| panic!("accept must not run with a zero slot"),
        );
        assert!(!result);
        assert_eq!(peer_slot.received_len, 0);
        assert_eq!(peer_slot.slot_byte, 0);

        let object_no_filter = Sub56fbb0Object {
            mode_30: 0,
            ..object
        };
        let mut peer_no_filter = Sub56fbb0Peer {
            after4: [0; 24],
            slot_byte: 1,
            received_len: 0,
            data: [0; 282],
        };
        let mut accepted = false;
        let result = sub_56fbb0_upgrade(
            &object_no_filter,
            &mut peer_no_filter,
            |_, _, _, fromlen| {
                *fromlen = 14;
                3
            },
            |_, _, _, _| panic!("mode 0 must bypass the filter"),
            |_, _, _| accepted = true,
        );
        assert!(result);
        assert!(accepted);
    }

    #[test]
    fn upgrade21_sub_56fb30_header_bytes_and_fill_end_return() {
        let mut out = [0xEEu8; 32];
        let result = sub_56fb30_upgrade(0x1234, 0, 0x1234, 0x1000, &mut out);
        assert_eq!(result, 0x1010);
        assert_eq!(
            &out[..16],
            &[0x02, 0x00, 0x12, 0x34, 0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        assert!(out[16..].iter().all(|&byte| byte == 0xEE));

        let mut out = [0xEEu8; 32];
        let result = sub_56fb30_upgrade(0x1234, 1, 0x0452, 0x1000, &mut out);
        assert_eq!(result, 0x100C);
        assert_eq!(
            &out[..14],
            &[0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x04, 0x52]
        );
        assert!(out[14..].iter().all(|&byte| byte == 0xEE));

        let mut out = [0xEEu8; 32];
        let result = sub_56fb30_upgrade(0xABCD, 2, 0x1234, 0x1000, &mut out);
        assert_eq!(result, 0xABCD);
        assert!(out.iter().all(|&byte| byte == 0xEE));
    }

    #[test]
    fn upgrade21_sub_515a70_resource_ids_and_dispatch_tuple() {
        let mut globals = Sub515a70Globals {
            dword_8526dc: 0,
            dword_8526e0: 0,
            dword_8526e4: 0,
            dword_8526e8: 0,
        };
        let mut lookups = Vec::new();
        let mut dispatches = Vec::new();
        let result = sub_515a70_upgrade(
            0x1111,
            0,
            &mut globals,
            |id| {
                lookups.push(id);
                match id {
                    0x1C => 0xA0,
                    0x82 => 0xB0,
                    0x32E => 0xC0,
                    0x2FD => 0xD0,
                    _ => 0,
                }
            },
            |dispatch| {
                dispatches.push(dispatch);
                0x4242
            },
        );
        assert_eq!(result, 0x4242);
        assert_eq!(lookups, vec![0x1C, 0x82, 0x32E, 0x2FD]);
        assert_eq!(
            globals,
            Sub515a70Globals {
                dword_8526dc: 0xA0,
                dword_8526e0: 0xB0,
                dword_8526e4: 0xC0,
                dword_8526e8: 0xD0,
            }
        );
        assert_eq!(
            dispatches,
            vec![Sub515a70Dispatch {
                eax_mode: 1,
                edx_slot: 0,
                ecx_slot: 2,
                ebx_two: 2,
                stack: [0, 0x1111, 7, 2, 0x0005_15CC, 0xFFFF_FFFF],
                globals: [0xA0, 0xB0, 0xC0, 0xD0],
            }]
        );

        let mut globals2 = Sub515a70Globals {
            dword_8526dc: 0,
            dword_8526e0: 0,
            dword_8526e4: 0,
            dword_8526e8: 0,
        };
        let mut dispatches2 = Vec::new();
        let result = sub_515a70_upgrade(
            0x2222,
            1,
            &mut globals2,
            |_| 0x55,
            |dispatch| {
                dispatches2.push(dispatch);
                0x99
            },
        );
        assert_eq!(result, 0x99);
        assert_eq!(dispatches2[0].eax_mode, 2);
        assert_eq!(dispatches2[0].globals, [0x55; 4]);
        assert_eq!(
            dispatches2[0].stack,
            [0, 0x2222, 7, 2, 0x0005_15CC, 0xFFFF_FFFF]
        );
    }

    #[test]
    fn upgrade21_sub_522ff0_bucket_update_and_return_index() {
        assert_eq!(SUB_522FF0_BUCKET_COUNT, 0xF9F + 1);
        let mut buckets = [[0u32; 2]; SUB_522FF0_BUCKET_COUNT];
        buckets[52] = [0xAAAA, 0xBBBB];
        let mut calls = Vec::new();
        let result = sub_522ff0_upgrade(0, 0x1234, [1, 2], 0.5, 6.0, &mut buckets, |old, input| {
            calls.push((old, input));
            [7, 8]
        });
        assert_eq!(result, 52);
        assert_eq!(calls, vec![([0xAAAA, 0xBBBB], [1, 2])]);
        assert_eq!(buckets[52], [7, 8]);
        let result = sub_522ff0_upgrade(1, 0x5678, [1, 2], 0.5, 6.0, &mut buckets, |_, _| {
            panic!("a set gate must skip the update")
        });
        assert_eq!(result, 0x5678);
        assert_eq!(buckets[52], [7, 8]);

        let mut buckets2 = [[0u32; 2]; SUB_522FF0_BUCKET_COUNT];
        let result = sub_522ff0_upgrade(0, 0, [9, 9], -100.0, 6.0, &mut buckets2, |_, _| [1, 1]);
        assert_eq!(result, 0);
        assert_eq!(buckets2[0], [1, 1]);
        let result = sub_522ff0_upgrade(0, 0, [9, 9], 10000.0, 6.0, &mut buckets2, |old, input| {
            assert_eq!(old, [0, 0]);
            assert_eq!(input, [9, 9]);
            [2, 2]
        });
        assert_eq!(result, 0xF9F);
        assert_eq!(buckets2[0xF9F], [2, 2]);
    }

    #[test]
    fn upgrade21_sub_4d5a60_colour_metric_draw_and_flag_branch() {
        fn run_case(
            a1: i32,
            value: i32,
            globals: &mut Sub4d5a60Globals,
        ) -> (Vec<String>, Vec<(u32, i32, i32)>) {
            let log = RefCell::new(Vec::new());
            let mut draws = Vec::new();
            sub_4d5a60_upgrade(
                a1,
                value,
                globals,
                |value| log.borrow_mut().push(format!("measure {value}")),
                |id| {
                    log.borrow_mut().push(format!("lookup {id}"));
                    9
                },
                |id| {
                    log.borrow_mut().push(format!("offset {id}"));
                    10.9
                },
                |id, x, y| {
                    log.borrow_mut().push(format!("draw {id} {x} {y}"));
                    draws.push((id, x, y));
                },
            );
            (log.into_inner(), draws)
        }

        let mut globals = Sub4d5a60Globals {
            dword_7c4bec: 0,
            dword_853a98: 1001,
            dword_853a9c: 100,
            flt_7cb08c: 0.5,
            flt_599a67: 24.0,
            flt_7cb070: 0.75,
            dword_5c09a0: 0,
        };
        let (log, draws) = run_case(1, 63, &mut globals);
        assert!(log.is_empty());
        assert!(draws.is_empty());
        assert_eq!(globals.dword_5c09a0, 0);

        let (log, draws) = run_case(1, 64, &mut globals);
        assert_eq!(globals.dword_5c09a0, 0x9FFA_0000);
        assert_eq!(draws, vec![(9, 495, 88)]);
        assert_eq!(
            log,
            vec![
                "measure 0.75".to_string(),
                "lookup 897".to_string(),
                "offset 9".to_string(),
                "draw 9 495 88".to_string(),
            ]
        );

        let (_, draws) = run_case(1, 80, &mut globals);
        assert_eq!(globals.dword_5c09a0, 0x9FFA_FA00);
        assert_eq!(draws, vec![(9, 495, 88)]);
        let (_, draws) = run_case(1, 148, &mut globals);
        assert_eq!(globals.dword_5c09a0, 0x9FFA_FA00);
        assert_eq!(draws, vec![(9, 495, 88)]);

        globals.dword_7c4bec = 1;
        let (_, draws) = run_case(0, 64, &mut globals);
        assert_eq!(draws, vec![(9, 495, 38)]);
        let (_, draws) = run_case(1, 64, &mut globals);
        assert_eq!(draws, vec![(9, 495, 88)]);
    }
}
