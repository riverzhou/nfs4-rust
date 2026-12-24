//! Complete retail models for 25 partial ledger rows whose addresses are at
//! least `0x004D0000`. Each model was re-derived from `re/decompiled/all/*.c`
//! and the retail x86 instruction stream. The tests pin down branch conditions,
//! return values, side-effect order and callback arguments which the earlier
//! helpers omitted or took from lost registers.

#![allow(dead_code, clippy::too_many_arguments)]

// ---------------------------------------------------------------------------
// 0x00547DE0 - temporarily hide the global plan object while probing it
// ---------------------------------------------------------------------------

/// `sub_547DE0`: saves `dword_5C39B0`, zeroes it for the duration of the probe
/// (and the following allocation), restores it, and reports whether the probe
/// returned a non-zero size. The probe/allocation callbacks receive the live
/// global slot so tests can assert that its temporary value really is zero.
pub fn sub_547de0_upgrade(
    global_5c39b0: &mut u32,
    probe: impl FnOnce(&mut u32) -> u32,
    allocate: impl FnOnce(&mut u32, u32),
) -> i32 {
    let old = *global_5c39b0;
    *global_5c39b0 = 0;
    let size = probe(global_5c39b0);
    if size != 0 {
        allocate(global_5c39b0, size);
    }
    *global_5c39b0 = old;
    if size != 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x005484B0 - per-kind record write after the table probe
// ---------------------------------------------------------------------------

/// `sub_5484B0`: `dword_9F0038[3*a1]` is a record base; the kind byte is at
/// byte offset +4 of that base (not of the `a2` element). Kind 4 writes the
/// converted word at `base + 4*a2 + 20`, every other kind writes it at
/// `base + 4*a2 + 12`. The table values in this model are dword offsets into
/// the flat `records` memory (retail values are byte addresses).
pub fn sub_5484b0_upgrade(
    enabled: bool,
    a1: usize,
    a2: usize,
    table: &[u32],
    status: i32,
    converted_arg: u32,
    records: &mut [u32],
    convert: impl FnOnce(u32, u32) -> u32,
) -> (i32, Option<u32>) {
    if !enabled {
        return (-10, None);
    }
    if status < 0 {
        return (status, None);
    }
    let Some(&base) = table.get(3usize.wrapping_mul(a1)) else {
        return (status, None);
    };
    let base = base as usize;
    let Some(&kind_word) = records.get(base + 1) else {
        return (status, None);
    };
    let kind = (kind_word & 0xff) as u8;
    let record = base + a2;
    let field = if kind == 4 { 5 } else { 3 };
    let Some(slot) = records.get_mut(record + field) else {
        return (status, None);
    };
    let old = *slot;
    let new = convert(old, converted_arg);
    *slot = new;
    (0, Some(new))
}

// ---------------------------------------------------------------------------
// 0x0055D8D0 - locked slot lookup
// ---------------------------------------------------------------------------

/// Stride of the 32 connectivity slots in `dword_9EDAF0`.
pub const SUB_55D8D0_SLOT_STRIDE: usize = 104;

/// `104 * (a1 & 0x1F)` - the slot offset computed by `sub_55D8D0`.
pub fn sub_55d8d0_slot_offset(a1: u32) -> usize {
    (a1 & 0x1f) as usize * SUB_55D8D0_SLOT_STRIDE
}

/// `sub_55D8D0`: indexes the active flag with `a1 & 0x1F`, takes the slot lock
/// token only when the slot is active, performs the lookup (which receives
/// `a1` and `a2` and optionally yields a record), reads `record + 20`, then
/// releases the lock with the same token before returning.
pub fn sub_55d8d0_upgrade(
    a1: u32,
    a2: u32,
    active: &[bool; 32],
    mut lock: impl FnMut(usize) -> u32,
    lookup: impl FnOnce(usize, u32) -> Option<u32>,
    mut unlock: impl FnMut(usize, u32),
) -> u32 {
    let slot = (a1 & 0x1f) as usize;
    let is_active = active[slot];
    let token = if is_active { lock(slot) } else { 0 };
    let result = lookup(slot, a2).unwrap_or(0);
    if is_active {
        unlock(slot, token);
    }
    result
}

// ---------------------------------------------------------------------------
// 0x004F82A0 - close the download handle and dispatch by mode
// ---------------------------------------------------------------------------

/// URL literals loaded by `sub_4F82A0` for modes 1, 2 and 3.
pub const SUB_4F82A0_URLS: [u32; 3] = [0x59a669, 0x59a685, 0x59a6a2];

/// `sub_4F82A0`: always closes the current handle and clears `hObject`, then
/// modes 1..3 hand the fixed URL literals to `sub_431790`. Mode 4 calls
/// `sub_466DF0` once, `sub_466E00` twice, and passes the four arguments
/// `(1, second_e00, first_e00, df0)` to `spawnl_`. Other modes return the mode.
pub fn sub_4f82a0_upgrade(
    handle: &mut u32,
    mode: u32,
    mut close_handle: impl FnMut(u32),
    mut open_url: impl FnMut(u32) -> i32,
    mut ext_df0: impl FnMut() -> u32,
    mut ext_e00: impl FnMut() -> u32,
    mut spawn: impl FnMut(u32, u32, u32, u32) -> i32,
) -> i32 {
    let old_handle = *handle;
    close_handle(old_handle);
    *handle = 0;
    match mode {
        1 => open_url(SUB_4F82A0_URLS[0]),
        2 => open_url(SUB_4F82A0_URLS[1]),
        3 => open_url(SUB_4F82A0_URLS[2]),
        4 => {
            let first = ext_df0();
            let second = ext_e00();
            let third = ext_e00();
            spawn(1, third, second, first)
        }
        other => other as i32,
    }
}

// ---------------------------------------------------------------------------
// 0x005701E0 - take a queue node, fill it, enqueue and wait
// ---------------------------------------------------------------------------

/// Dword-sized view of the 0x2C-byte send-queue node built by `sub_5701E0`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub5701e0Node {
    pub words: [u32; 10],
    pub control_byte: u8,
}

/// `sub_5701E0`: allocates a node from `a1 + 0x8C`; on success writes
/// `node[9] = a5 + 1`, the control byte `a4` through `node[7]`, lets
/// `sub_548660(a3, node[8], node, a5)` fill the payload, sets
/// `node[6] = (a2 == null)` and copies the five header dwords from `a2` when it
/// is non-null. It then enqueues on `a1 + 0xC4`, calls
/// `sub_5469E0(*(a1 + 0x2C), a5)` and returns `a5` (the `edx` left after the
/// delay call). A failed allocation returns 0 without touching anything.
pub fn sub_5701e0_upgrade(
    a1: u32,
    a2: Option<&[u32; 5]>,
    a3: u32,
    a4: u8,
    a5: u32,
    a1_field_2c: u32,
    node: &mut Sub5701e0Node,
    node_addr: u32,
    mut allocate: impl FnMut(u32) -> bool,
    mut format_payload: impl FnMut(u32, u32, u32, u32),
    mut enqueue: impl FnMut(u32, u32),
    mut delay: impl FnMut(u32, u32),
) -> u32 {
    if !allocate(a1.wrapping_add(0x8c)) {
        return 0;
    }
    node.words[9] = a5.wrapping_add(1);
    node.control_byte = a4;
    format_payload(a3, node.words[8], node_addr, a5);
    node.words[6] = u32::from(a2.is_none());
    if let Some(header) = a2 {
        node.words[1..6].copy_from_slice(header);
    }
    enqueue(a1.wrapping_add(0xc4), node_addr);
    delay(a1_field_2c, a5);
    a5
}

// ---------------------------------------------------------------------------
// 0x004F7240 - write the five-byte "play" registry payload
// ---------------------------------------------------------------------------

/// Bytes copied by `sub_4F7240` from `0x5BD158`.
pub const SUB_4F7240_DATA: [u8; 5] = *b"play\0";
/// Subkey pointer `dword_5BD150` points at `0x59A6E4`.
pub const SUB_4F7240_SUBKEY: &str = "SOFTWARE\\Classes\\AudioCD\\shell";
/// `byte_59A5A5` is an empty (default-value) name: bytes at `0x59A5A5` are NUL.
pub const SUB_4F7240_VALUE_NAME: &str = "";

/// `sub_4F7240`: `sub_41F540(dword_825930)` always runs. Only when
/// `dword_5BD14C != 0` does it open HKLM under the AudioCD shell key
/// (`0xF003F` access), set the default value to REG_SZ `play\0` with cbData 5,
/// flush and close the key. The close status is returned; if the open fails
/// its non-zero status is returned and no write happens.
pub fn sub_4f7240_upgrade(
    enabled: bool,
    dword_825930: u32,
    mut prepare: impl FnMut(u32) -> i32,
    mut open: impl FnMut(u32, &str, u32, u32) -> Result<u32, i32>,
    mut set_value: impl FnMut(u32, &str, u32, u32, [u8; 5]) -> i32,
    mut flush: impl FnMut(u32) -> i32,
    mut close: impl FnMut(u32) -> i32,
) -> i32 {
    let mut result = prepare(dword_825930);
    if enabled {
        match open(0x8000_0002, SUB_4F7240_SUBKEY, 0, 0x000f_003f) {
            Ok(handle) => {
                set_value(handle, SUB_4F7240_VALUE_NAME, 0, 1, SUB_4F7240_DATA);
                flush(handle);
                result = close(handle);
            }
            Err(status) => {
                result = status;
            }
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x0055B0A0 - single-instance named mutex
// ---------------------------------------------------------------------------

/// Mutable part of the single-instance check (`lpWindowName` and the mutex
/// handle stored in `dword_9ED640`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub55b0a0State {
    pub window_name: Option<String>,
    pub mutex_handle: u32,
}

/// `sub_55B0A0`: fixes `lpWindowName` on first use (explicit argument, else
/// the default from `dword_9ED63C`), creates the named mutex with
/// `CreateMutexA(null, true, name)`, and returns 0 unless `GetLastError()` is
/// 183 (`ERROR_ALREADY_EXISTS`). On 183 it finds the existing window by name,
/// shows it with `SW_SHOWNORMAL` (9) and foregrounds it when found, calls
/// `sub_55989D` when `dword_5C5978 != 0`, and returns 1.
pub fn sub_55b0a0_upgrade(
    state: &mut Sub55b0a0State,
    a1: Option<&str>,
    default_name: &str,
    notify_registered: bool,
    mut create_mutex: impl FnMut(&str) -> u32,
    mut get_last_error: impl FnMut() -> u32,
    mut find_window: impl FnMut(&str) -> u32,
    mut show_window: impl FnMut(u32, u32),
    mut set_foreground: impl FnMut(u32),
    mut on_duplicate: impl FnMut(),
) -> i32 {
    if state.window_name.is_none() {
        let name = a1.unwrap_or(default_name).to_owned();
        state.window_name = Some(name);
    }
    let name = match a1 {
        Some(explicit) => explicit.to_owned(),
        None => state.window_name.clone().unwrap_or_default(),
    };
    state.mutex_handle = create_mutex(&name);
    if get_last_error() != 183 {
        return 0;
    }
    let window = find_window(state.window_name.as_deref().unwrap_or_default());
    if window != 0 {
        show_window(window, 9);
        set_foreground(window);
    }
    if notify_registered {
        on_duplicate();
    }
    1
}

// ---------------------------------------------------------------------------
// 0x004E4F10 - drain the intrusion list and mark it ready
// ---------------------------------------------------------------------------

/// Object layout touched by `sub_4E4F10` (names carry the retail offsets).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub4e4f10Object {
    pub dword_1c_count: u32,
    pub dword_20_lock: u32,
    pub dword_24_ready: u32,
    pub dword_28_head: u32,
    pub dword_2c_tail: u32,
}

/// `sub_4E4F10`: only when the object pointer is non-null: optionally enters
/// the lock at +0x20, walks the +0x28 list following the next field at
/// `node + 4`, frees each node through `sub_545B30`, then writes head=0,
/// tail=0, count=0, ready=1 and leaves the lock. Null input is a no-op.
pub fn sub_4e4f10_upgrade(
    object: Option<&mut Sub4e4f10Object>,
    mut next_node: impl FnMut(u32) -> u32,
    mut enter_lock: impl FnMut(),
    mut leave_lock: impl FnMut(),
    mut free_node: impl FnMut(u32),
) {
    let Some(obj) = object else {
        return;
    };
    let locked = obj.dword_20_lock != 0;
    if locked {
        enter_lock();
    }
    let mut node = obj.dword_28_head;
    while node != 0 {
        let next = next_node(node);
        free_node(node);
        node = next;
    }
    obj.dword_28_head = 0;
    obj.dword_2c_tail = 0;
    obj.dword_1c_count = 0;
    obj.dword_24_ready = 1;
    if locked {
        leave_lock();
    }
}

// ---------------------------------------------------------------------------
// 0x004F1E40 - two-state backend query
// ---------------------------------------------------------------------------

/// The ten-byte connection record copied from `0x8244F0`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub4f1e40Record {
    pub word_0: u32,
    pub word_1: u32,
    pub word_2_low16: u16,
}

/// Address of the connection slot for `sub_4F2830(2)`: asm multiplies the
/// returned index by 172 and adds `0x823E20` (`0x823E08 + 0x18`).
pub fn sub_4f1e40_slot_addr(index: i32) -> u32 {
    0x823e20u32.wrapping_add((index as u32).wrapping_mul(172))
}

/// `sub_4F1E40`: state 2 returns true immediately. Otherwise a non-zero old
/// state first calls `sub_557120` to tear the previous connection down, the
/// state becomes 0, `sub_4F2830(2)` picks the slot, and
/// `sub_556FD0(1030, &record, a1, index, slot)` is queried. A zero result
/// calls `sub_481FF0(0x2F9)` (761) and returns false; non-zero sets state 2.
pub fn sub_4f1e40_upgrade(
    state: &mut u32,
    record: &Sub4f1e40Record,
    a1: u32,
    mut cleanup: impl FnMut(),
    mut index_for: impl FnMut(u32) -> i32,
    mut query: impl FnMut(u32, &Sub4f1e40Record, u32, i32, u32) -> u32,
    mut fail: impl FnMut(u32),
) -> bool {
    if *state == 2 {
        return true;
    }
    if *state != 0 {
        cleanup();
    }
    *state = 0;
    let index = index_for(2);
    let slot = sub_4f1e40_slot_addr(index);
    if query(1030, record, a1, index, slot) != 0 {
        *state = 2;
        true
    } else {
        fail(0x2f9);
        false
    }
}

// ---------------------------------------------------------------------------
// 0x005063A0 - create the presentation object from six global floats
// ---------------------------------------------------------------------------

/// Object words written by `sub_5063A0` (retail object offsets +0x64, +0x68).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub5063a0Target {
    pub field_64: u32,
    pub field_68: u32,
}

/// `sub_5063A0`: `sub_41FE00()`; `sub_47EE80(a1, 0x59E0EC)` where
/// `0x59E0EC` is `PRESENTATION_3DCAR`; `sub_4481B0(object, 1)`; stores
/// `object[25] = 0x5BEB64` and `object[26] = 0`; copies the six floats from
/// `0x741B84..0x741B98` to `0x5BEB64..0x5BEB78`; finally calls
/// `sub_526230(dword_72B830, 0x32, dword_7C3C10)` and returns 0.
pub fn sub_5063a0_upgrade(
    a1: u32,
    source: [f32; 6],
    target: &mut Sub5063a0Target,
    dest: &mut [f32; 6],
    dword_72b830: u32,
    dword_7c3c10: u32,
    mut prelude: impl FnMut(),
    mut create: impl FnMut(u32, u32) -> u32,
    mut activate: impl FnMut(u32, u32),
    mut submit: impl FnMut(u32, u32, u32),
) -> i32 {
    prelude();
    let handle = create(a1, 0x59e0ec);
    activate(handle, 1);
    target.field_64 = 0x5beb64;
    target.field_68 = 0;
    dest.copy_from_slice(&source);
    submit(dword_72b830, 0x32, dword_7c3c10);
    0
}

// ---------------------------------------------------------------------------
// 0x00514760 - login-mode flag and account-name handoff
// ---------------------------------------------------------------------------

/// `sub_514760`: clears the output flag; mode 3 sets it. Mode 1 first returns
/// 0 with flag=1 when `sub_4819F0() == 1`; otherwise it needs a non-empty
/// account string and `sub_514810()` returning non-zero, copies the account
/// name verbatim, and returns `sub_514660(&flag)`.
pub fn sub_514760_upgrade(
    mode: i32,
    flag: &mut u8,
    copied_account: &mut String,
    mut state_4819f0: impl FnMut() -> i32,
    mut account_provider: impl FnMut() -> String,
    mut validate: impl FnMut(&str) -> bool,
    mut commit: impl FnMut(u32) -> i32,
) -> i32 {
    *flag = 0;
    if mode == 1 {
        if state_4819f0() == 1 {
            *flag = 1;
            return 0;
        }
        let account = account_provider();
        if account.is_empty() {
            return 0;
        }
        if !validate(&account) {
            return 0;
        }
        *copied_account = account;
        return commit(*flag as u32);
    }
    if mode == 3 {
        *flag = 1;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x0055BA70 - message pump wait loop
// ---------------------------------------------------------------------------

/// Mutable words of the `sub_55BA70` wait loop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub55ba70State {
    pub dword_5c5a20: i32,
    pub dword_5c5a24: u32,
}

impl Default for Sub55ba70State {
    fn default() -> Self {
        Self {
            dword_5c5a20: 0,
            dword_5c5a24: 0,
        }
    }
}

/// `sub_55BA70`: sets state=1 and `dword_5C5A24 = 0x5AA7C0`, calls
/// `sub_54CA30(a3, 1)`, then if the first `sub_54DC20(a1, a2, 0, 0)` returns
/// true loops while state != 0: sleep 1, poll(0) and on success
/// `sub_54A790`, and for a negative state sleep 100 and (when
/// `sub_55B040() != 0`) set state=1, foreground `dword_9EDAA8`, resend.
/// It returns `dword_5C5A24` (the address `0x5AA7C0`), not the loop state.
pub fn sub_55ba70_upgrade(
    a1: u32,
    a2: u32,
    a3: u32,
    hwnd_9edaa8: u32,
    state: &mut Sub55ba70State,
    mut begin: impl FnMut(u32, u32),
    mut send: impl FnMut(&mut Sub55ba70State, u32, u32) -> bool,
    mut sleep: impl FnMut(&mut Sub55ba70State, u32),
    mut pump: impl FnMut(&mut Sub55ba70State, u32),
    mut poll: impl FnMut(&mut Sub55ba70State, u32) -> bool,
    mut on_poll: impl FnMut(&mut Sub55ba70State),
    mut is_active: impl FnMut(&mut Sub55ba70State) -> bool,
    mut foreground: impl FnMut(u32),
) -> u32 {
    state.dword_5c5a20 = 1;
    state.dword_5c5a24 = 0x5aa7c0;
    begin(a3, 1);
    if send(state, a1, a2) {
        while state.dword_5c5a20 != 0 {
            sleep(state, 1);
            if poll(state, 0) {
                on_poll(state);
            }
            if state.dword_5c5a20 < 0 {
                sleep(state, 0x64);
                if is_active(state) {
                    state.dword_5c5a20 = 1;
                    foreground(hwnd_9edaa8);
                    send(state, a1, a2);
                }
            }
            pump(state, 1);
        }
    }
    state.dword_5c5a24
}

// ---------------------------------------------------------------------------
// 0x00553FB0 - allocate and enqueue an async-file record
// ---------------------------------------------------------------------------

/// Ten-dword record written by `sub_553FB0`; names follow the retail dword
/// offsets (`words[1]` is at object+4 and is also the returned id).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub553fb0Record {
    pub words: [u32; 10],
}

/// `sub_553FB0`: allocates on pool `0x9E9510 + 0x1C`; on success clears
/// words 2, 3, 4, 6, sets word 8 = 1, word 5 = setting (edx), word 9 = a2,
/// takes the old counter `dword_5C4518` as word 1 and increments it, allocates
/// `strlen(a1)+1` bytes with tag `"asyncfile"` (`0x5AA25C`), stores the pointer
/// in word 7, copies the NUL-terminated name, enqueues on pool+0x70, calls
/// `sub_5469D0` and returns the old counter. Allocation failure returns None.
pub fn sub_553fb0_upgrade(
    filename: &str,
    a2: u32,
    setting: u32,
    counter: &mut u32,
    record: &mut Sub553fb0Record,
    filename_buffer: &mut Vec<u8>,
    mut allocate_record: impl FnMut() -> bool,
    mut allocate_string: impl FnMut(usize, u32) -> u32,
    mut enqueue: impl FnMut(&Sub553fb0Record),
    mut notify: impl FnMut(),
) -> Option<u32> {
    if !allocate_record() {
        return None;
    }
    record.words[2] = 0;
    record.words[3] = 0;
    record.words[4] = 0;
    record.words[8] = 1;
    record.words[6] = 0;
    record.words[5] = setting;
    record.words[9] = a2;
    let old = *counter;
    record.words[1] = old;
    *counter = old.wrapping_add(1);
    let pointer = allocate_string(filename.len() + 1, 0x5aa25c);
    record.words[7] = pointer;
    filename_buffer.clear();
    filename_buffer.extend_from_slice(filename.as_bytes());
    filename_buffer.push(0);
    enqueue(record);
    notify();
    Some(old)
}

// ---------------------------------------------------------------------------
// 0x00515390 - draw an original or formatted HUD string
// ---------------------------------------------------------------------------

/// `sub_515390`: the font byte is read at `context[a3 + 0x84]` (the selector
/// is part of the address), the comparison word is `*(i32*)(context + 0x96)`
/// and its arithmetic `>> 16` selects white (-1) when equal to a4 or
/// `-13305387` (`0xFF34F9D5`) otherwise. Selector 0 draws the original text,
/// selector 1 formats `*(i32*)(object + 0x30) >> 16` with `"%d"`, every other
/// selector draws nothing. Draw arguments are `(text, a5 + font/2, 0, 5,
/// color, font)` and the lost `ebx` holds `a6`. Always returns 1.
pub fn sub_515390_upgrade(
    text: &str,
    selector: i32,
    number_raw: i32,
    a4: i32,
    a5: i32,
    a6: i32,
    context: &[u8],
    mut draw: impl FnMut(&str, i32, i32, i32, i32, u8, i32),
) -> i32 {
    let font = context.get(selector as usize + 0x84).copied().unwrap_or(0);
    let word = context
        .get(0x96..0x9a)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as i32)
        .unwrap_or(0);
    let color = if (word >> 16) == a4 { -1 } else { -13_305_387 };
    let x = a5.wrapping_add((font as i32) >> 1);
    if selector == 0 {
        draw(text, x, 0, 5, color, font, a6);
    } else if selector == 1 {
        let formatted = format!("{}", number_raw >> 16);
        draw(&formatted, x, 0, 5, color, font, a6);
    }
    1
}

// ---------------------------------------------------------------------------
// 0x0053FFC0 - load the HUD archive and select splb/scrb
// ---------------------------------------------------------------------------

/// Three globals used by `sub_53FFC0`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub53ffc0Globals {
    pub dword_729290: u32,
    pub dword_7c4bec: u32,
    pub dword_8b0fa4: u32,
}

/// `sub_53FFC0`: formats `"%shud.qfs"` using `sub_4FC9D0(11)`, acquires it
/// with `sub_54C4A0(path, 16)` under `dword_729290`, and picks `"splb"` only
/// when `dword_7C4BEC == 1`, else `"scrb"` (literals at `0x5A9B6A/0x5A9B6F`).
/// Calls `sub_53E520(v9, 0, 4, dword_8B0FA4, 4, a1)`, repeats with argument
/// tuple `(v9, 0, 4, 4, 4, 0)` when a1 == 0, releases the newly acquired
/// handle, restores `dword_729290` and returns the old value.
pub fn sub_53ffc0_upgrade(
    a1: u32,
    globals: &mut Sub53ffc0Globals,
    mut prefix: impl FnMut(u32) -> String,
    mut acquire: impl FnMut(&str, u32) -> u32,
    mut resolve_suffix: impl FnMut(&str) -> u32,
    mut upload: impl FnMut(u32, u32, u32, u32, u32, u32),
    mut release: impl FnMut(u32),
) -> u32 {
    let old = globals.dword_729290;
    let prefix = prefix(11);
    let path = format!("{prefix}hud.qfs");
    let handle = acquire(&path, 16);
    globals.dword_729290 = handle;
    let suffix = if globals.dword_7c4bec == 1 {
        "splb"
    } else {
        "scrb"
    };
    let archive = resolve_suffix(suffix);
    upload(archive, 0, 4, globals.dword_8b0fa4, 4, a1);
    if a1 == 0 {
        upload(archive, 0, 4, 4, 4, 0);
    }
    if globals.dword_729290 != 0 {
        release(globals.dword_729290);
    }
    globals.dword_729290 = old;
    old
}

// ---------------------------------------------------------------------------
// 0x00567900 - close one mapped file slot
// ---------------------------------------------------------------------------

/// One 32-byte file slot shared by `sub_567900`, `sub_566E30` and `sub_567A60`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SubFileSlot {
    pub active: bool,
    pub lock_index: u8,
    pub field_04_fd: i32,
    pub field_08: u32,
    pub field_0c: u32,
    pub field_10_map: i32,
    pub field_14_view: u32,
    pub field_18: u32,
    pub field_1c: u32,
}

/// `sub_567900`: non-negative id, out-of-range `~id`, or an inactive slot
/// returns 0 without any call. Otherwise locks `dword_A112B0[slot.byte1]`,
/// sets last error to 0, if map handle != -1 unmaps view (+20) and closes
/// map (+16), if fd (+4) != -1 closes fd, unlocks, clears the active byte and
/// returns 1.
pub fn sub_567900_upgrade(
    a1: i32,
    slots: &mut [SubFileSlot],
    criticals: &mut [u32; 32],
    mut enter: impl FnMut(u32),
    mut leave: impl FnMut(u32),
    mut set_last_error: impl FnMut(u32),
    mut unmap: impl FnMut(u32),
    mut close: impl FnMut(u32),
) -> i32 {
    if a1 >= 0 {
        return 0;
    }
    let index = (!a1) as u32 as usize;
    if index >= slots.len() || !slots[index].active {
        return 0;
    }
    let lock_index = slots[index].lock_index as usize;
    if lock_index >= 32 {
        return 0;
    }
    let token = criticals[lock_index];
    enter(token);
    set_last_error(0);
    let slot = &mut slots[index];
    if slot.field_10_map != -1 {
        unmap(slot.field_14_view);
        close(slot.field_10_map as u32);
    }
    if slot.field_04_fd != -1 {
        close(slot.field_04_fd as u32);
    }
    leave(token);
    slots[index].active = false;
    1
}

// ---------------------------------------------------------------------------
// 0x00566E30 - close every active file slot and release the lock pool
// ---------------------------------------------------------------------------

/// Globals torn down by `sub_566E30`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub566e30State {
    pub table_present: bool,
    pub global_critical: u32,
    pub slot_criticals: [u32; 32],
}

impl Default for Sub566e30State {
    fn default() -> Self {
        Self {
            table_present: false,
            global_critical: 0,
            slot_criticals: [0; 32],
        }
    }
}

/// `sub_566E30`: returns immediately when the table is null. Otherwise locks
/// the global critical section, closes every active slot via
/// `sub_567900(~i)`, calls `sub_56EE80(table)`, clears the table pointer,
/// releases each non-zero per-slot critical section and clears it, unlocks the
/// global section, releases the global critical section and clears it.
pub fn sub_566e30_upgrade(
    state: &mut Sub566e30State,
    slots: &mut [SubFileSlot],
    count: usize,
    mut enter_global: impl FnMut(u32),
    mut leave_global: impl FnMut(u32),
    mut close_slot: impl FnMut(i32),
    mut free_table: impl FnMut(),
    mut release_lock: impl FnMut(u32),
) {
    if !state.table_present {
        return;
    }
    enter_global(state.global_critical);
    let count = count.min(slots.len());
    for (index, slot) in slots.iter().enumerate().take(count) {
        if slot.active {
            close_slot(!(index as i32));
        }
    }
    free_table();
    state.table_present = false;
    for index in 0..32 {
        if state.slot_criticals[index] != 0 {
            release_lock(state.slot_criticals[index]);
            state.slot_criticals[index] = 0;
        }
    }
    leave_global(state.global_critical);
    let global = state.global_critical;
    release_lock(global);
    state.global_critical = 0;
}

// ---------------------------------------------------------------------------
// 0x00567A60 - open one file slot at ~index
// ---------------------------------------------------------------------------

/// `sub_567A60`: `sub_566EE0(a3)` chooses the slot; only a valid index
/// proceeds. If `dword_A112B0[a4]` is null it is created with
/// `sub_555490()`. The slot is initialised to `field_04 = -1`,
/// `field_08 = 0x800`, `lock_index = a4`, `field_10 = -1`, `field_18 = 0`,
/// `field_0c = a3` (or `0x4000` when a3 == 0), `field_14 = a1`,
/// `field_1c = a2`. The out-parameter finally holds `~index` and the function
/// returns true (1).
pub fn sub_567a60_upgrade(
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    slots: &mut [SubFileSlot],
    criticals: &mut [u32; 32],
    mut index_of: impl FnMut(u32) -> i32,
    mut alloc_lock: impl FnMut() -> u32,
    out_index: &mut i32,
) -> bool {
    let index = index_of(a3);
    if index < 0 || index as usize >= slots.len() {
        return false;
    }
    let lock_index = a4 as usize;
    if lock_index >= 32 {
        return false;
    }
    if criticals[lock_index] == 0 {
        criticals[lock_index] = alloc_lock();
    }
    let slot = &mut slots[index as usize];
    slot.field_04_fd = -1;
    slot.field_08 = 0x800;
    slot.lock_index = a4 as u8;
    slot.field_10_map = -1;
    slot.field_18 = 0;
    slot.field_0c = if a3 == 0 { 0x4000 } else { a3 };
    slot.field_14_view = a1;
    slot.field_1c = a2;
    *out_index = !(index as i32);
    true
}

// ---------------------------------------------------------------------------
// 0x0051B4B0 - collect up to 15 NUL-terminated strings
// ---------------------------------------------------------------------------

/// State block filled by `sub_51B4B0`: a count followed by 15 slots of 30
/// bytes, each slot at `4 + 30 * i`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sub51b4b0Store {
    pub count: u32,
    pub slots: [[u8; 30]; 15],
}

impl Default for Sub51b4b0Store {
    fn default() -> Self {
        Self {
            count: 0,
            slots: [[0u8; 30]; 15],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub51b4b0Outcome {
    NullInput,
    Exhausted,
    Full,
}

/// `sub_51B4B0`: null input returns null (here `NullInput`). Otherwise it
/// calls `sub_547C8C(a2, 456)` and fills slots while `count < 15`: each
/// `sub_55F400(count)` string is copied (including NUL) to `4 + 30*count` and
/// count increments. A null producer result returns null (outcome
/// `Exhausted`); reaching 15 returns the store pointer (`Full`).
pub fn sub_51b4b0_upgrade(
    a2: u32,
    store: Option<&mut Sub51b4b0Store>,
    mut tick: impl FnMut(u32, u32),
    mut producer: impl FnMut(u32) -> Option<[u8; 30]>,
) -> Sub51b4b0Outcome {
    let Some(store) = store else {
        return Sub51b4b0Outcome::NullInput;
    };
    tick(a2, 456);
    while store.count < 15 {
        let Some(bytes) = producer(store.count) else {
            return Sub51b4b0Outcome::Exhausted;
        };
        store.slots[store.count as usize] = bytes;
        store.count += 1;
    }
    Sub51b4b0Outcome::Full
}

// ---------------------------------------------------------------------------
// 0x005492B8 - subsystem start error priorities
// ---------------------------------------------------------------------------

/// Globals of the `sub_5492B8` startup path.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub5492b8State {
    pub dword_9e6d6c: u32,
    pub callback_5c39c4: u32,
    pub dword_5c397c: u32,
    pub byte_9e6d63: u8,
    pub dword_9e6d68: u32,
}

/// `sub_5492B8`: stores a1 and the `0x548DAC` callback; `sub_548E2C() < 0`
/// returns -1; a null `dword_5C397C` or `sub_54F8C0(a2) == 0` returns -16.
/// On success it registers `(0x8200, 0x549118)`, waits for the flag set by
/// `sub_54DC20(0x8200, 0, 0, 0)` (pumping `sub_546790(0)` while it is zero)
/// and returns `dword_9E6D68`.
pub fn sub_5492b8_upgrade(
    a1: u32,
    a2: u32,
    state: &mut Sub5492b8State,
    mut probe: impl FnMut() -> i32,
    mut acquire: impl FnMut(u32) -> bool,
    mut hook: impl FnMut(u32, u32),
    mut poll: impl FnMut(u32, &mut u8),
    mut pump: impl FnMut(u32, &mut u8),
) -> i32 {
    state.dword_9e6d6c = a1;
    state.callback_5c39c4 = 0x548dac;
    if probe() < 0 {
        return -1;
    }
    if state.dword_5c397c == 0 || !acquire(a2) {
        return -16;
    }
    hook(0x8200, 0x549118);
    state.byte_9e6d63 = 0;
    poll(0x8200, &mut state.byte_9e6d63);
    while state.byte_9e6d63 == 0 {
        pump(0, &mut state.byte_9e6d63);
    }
    state.dword_9e6d68 as i32
}

// ---------------------------------------------------------------------------
// 0x00517C50 - copy context text, call the VPN-style probe and callback
// ---------------------------------------------------------------------------

/// Size of the local zeroed buffer in `sub_517C50`.
pub const SUB_517C50_BUFFER_SIZE: usize = 0x50c;

/// `sub_517C50`: zeroes a 0x50C-byte buffer, copies the NUL-terminated string
/// at `a1 + 8` to buffer + 4, calls the pointer at `dword_825EB4` with
/// `(dword_8535E4, 0x59E9F5 "NFS High Stakes", buffer, 0, 0)`. If
/// `*(a1 + 0x54)` is non-null the callback runs with the probe result in EAX
/// and the buffer in EDX and its return value is returned; otherwise the
/// original a1 is returned.
pub fn sub_517c50_upgrade(
    a1: u32,
    text: &str,
    global_8535e4: u32,
    has_callback: bool,
    mut proxy: impl FnMut(u32, u32, &[u8; SUB_517C50_BUFFER_SIZE], u32, u32) -> u32,
    mut callback: impl FnMut(u32, &[u8; SUB_517C50_BUFFER_SIZE]) -> i32,
) -> i32 {
    let mut buffer = [0u8; SUB_517C50_BUFFER_SIZE];
    let bytes = text.as_bytes();
    let length = bytes.len().min(SUB_517C50_BUFFER_SIZE - 5);
    buffer[4..4 + length].copy_from_slice(&bytes[..length]);
    buffer[4 + length] = 0;
    let probe = proxy(global_8535e4, 0x59e9f5, &buffer, 0, 0);
    if has_callback {
        callback(probe, &buffer)
    } else {
        a1 as i32
    }
}

// ---------------------------------------------------------------------------
// 0x0055B8A0 - active-window state switch
// ---------------------------------------------------------------------------

/// Mutable words of the foreground-window switch.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub55b8a0State {
    pub dword_5c5a20: i32,
    pub dword_5c5a24: u32,
}

/// `sub_55B8A0`: clears the out-dword, substitutes `&dword_9ED650` when the
/// context is null, and returns 1. When `sub_55B040() != 0` (active): if the
/// chosen context's first dword is non-zero call `sub_550790`; if
/// `sub_54F940` and then `sub_54FC20` both return non-zero clear
/// `dword_5C5A24`; in all active cases clear `dword_5C5A20`. Otherwise
/// (inactive): when `context[278]` (offset 0x458) is non-zero show that window
/// with command 9 and foreground it, then set `dword_5C5A20 = -1`.
pub fn sub_55b8a0_upgrade(
    a1_is_null: bool,
    field_0_nonzero: bool,
    default_field_0_nonzero: bool,
    hwnd_458: u32,
    active: bool,
    out: &mut u32,
    state: &mut Sub55b8a0State,
    mut cleanup_550790: impl FnMut(),
    mut check_54f940: impl FnMut() -> bool,
    mut check_54fc20: impl FnMut() -> bool,
    mut show_window: impl FnMut(u32, u32),
    mut set_foreground: impl FnMut(u32),
) -> i32 {
    *out = 0;
    let first_dword_nonzero = if a1_is_null {
        default_field_0_nonzero
    } else {
        field_0_nonzero
    };
    if active {
        if first_dword_nonzero {
            cleanup_550790();
        }
        if check_54f940() && check_54fc20() {
            state.dword_5c5a24 = 0;
        }
        state.dword_5c5a20 = 0;
    } else {
        if hwnd_458 != 0 {
            show_window(hwnd_458, 9);
            set_foreground(hwnd_458);
        }
        state.dword_5c5a20 = -1;
    }
    1
}

// ---------------------------------------------------------------------------
// 0x00517360 - gate, 84-byte record submission and delay
// ---------------------------------------------------------------------------

/// `sub_517360`: returns 0 without any call when either gate
/// (`dword_8535D4` or `dword_8535BC`) is zero. For a1 == 0 it only delays and
/// returns 1. Otherwise it builds the 22-dword stack record: record[0] = a1,
/// record[1..21] copied from a2's 20 dwords when a2 is non-null, and
/// record[21] = a4 (offset 0x54, not 0x50). `sub_4E4FC0` receives the record;
/// a non-zero result delays and returns 1, a zero result returns 0.
pub fn sub_517360_upgrade(
    gate_8535d4: u32,
    gate_8535bc: u32,
    a1: u32,
    a2: Option<&[u32; 20]>,
    a4: u32,
    mut submit: impl FnMut(&[u32; 22]) -> i32,
    mut delay: impl FnMut(u32),
) -> i32 {
    if gate_8535d4 == 0 || gate_8535bc == 0 {
        return 0;
    }
    if a1 == 0 {
        delay(gate_8535bc);
        return 1;
    }
    let mut record = [0u32; 22];
    record[0] = a1;
    if let Some(payload) = a2 {
        record[1..21].copy_from_slice(payload);
    }
    record[21] = a4;
    let result = submit(&record);
    if result != 0 {
        delay(gate_8535bc);
        1
    } else {
        result
    }
}

// ---------------------------------------------------------------------------
// 0x00549A40 - sub-system initialisation state machine
// ---------------------------------------------------------------------------

/// Globals mutated by `sub_549A40`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub549a40State {
    pub byte_9ef370: u8,
    pub dword_9ef372_low: u8,
    pub dword_9ef384: u32,
    pub dword_9ef380: u32,
    pub dword_9ef378: u32,
    pub dword_9ef37c: u32,
    pub byte_9ef371: u8,
}

/// `sub_549A40`: if `byte_9EF370` is already set returns 0 with no writes.
/// Otherwise: defaults the low byte of `dword_9EF372` to 16 only when zero,
/// installs `0x54B760` into `dword_9EF384` only when zero, calls
/// `sub_555490()` for `dword_9EF380`, clears the two dwords and sets
/// `byte_9EF371 = 127`. Then `sub_549B64(a1, a2)` and
/// `sub_5492B8(result, a2)`: a non-negative value marks `byte_9EF370 = 1` and
/// returns 0; a negative value is handed to `sub_54933C` and its return value
/// becomes the result.
pub fn sub_549a40_upgrade(
    a1: u32,
    a2: u32,
    state: &mut Sub549a40State,
    mut get_critical: impl FnMut() -> u32,
    mut build: impl FnMut(u32, u32) -> u32,
    mut init_subsystem: impl FnMut(u32, u32) -> i32,
    mut finish_error: impl FnMut(i32) -> i32,
) -> i32 {
    if state.byte_9ef370 != 0 {
        return 0;
    }
    if state.dword_9ef372_low == 0 {
        state.dword_9ef372_low = 16;
    }
    if state.dword_9ef384 == 0 {
        state.dword_9ef384 = 0x54b760;
    }
    state.dword_9ef380 = get_critical();
    state.dword_9ef378 = 0;
    state.dword_9ef37c = 0;
    state.byte_9ef371 = 127;
    let built = build(a1, a2);
    let result = init_subsystem(built, a2);
    if result >= 0 {
        state.byte_9ef370 = 1;
    } else {
        return finish_error(result);
    }
    0
}

// ---------------------------------------------------------------------------
// 0x0055C450 - accept, clamp, message and release
// ---------------------------------------------------------------------------

/// Global state word read and cleared by `sub_55C450`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub55c450State {
    pub dword_5c3908: u32,
}

/// `sub_55C450`: when `sub_55BED0` accepts, clamps the index to `-1` if it is
/// negative or `>= dword_9ED658`, sends message `0x465` with that index, and
/// passes 1 to `sub_55BE30` when the message call returned 0 (else 0). It
/// returns 1 only when `dword_5C3908 == 7` and that flag was 1, otherwise 0.
/// A rejected call sets `dword_5C3908 = 0` and returns 0.
pub fn sub_55c450_upgrade(
    a1: i32,
    a2: u32,
    limit_9ed658: i32,
    state: &mut Sub55c450State,
    mut accepted: impl FnMut(&mut Sub55c450State, i32, u32) -> bool,
    mut message: impl FnMut(&mut Sub55c450State, u32, i32) -> i32,
    mut sync: impl FnMut(u32),
) -> i32 {
    if !accepted(state, a1, a2) {
        state.dword_5c3908 = 0;
        return 0;
    }
    let mut index = a1;
    if index < 0 || index >= limit_9ed658 {
        index = -1;
    }
    let message_result = message(state, 0x465, index);
    let flag = u32::from(message_result == 0);
    sync(flag);
    if state.dword_5c3908 == 7 && flag != 0 {
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn retail_align_upgrade25_sub_547de0_hides_global_for_probe_and_alloc() {
        let mut global = 0x1234u32;
        let mut probe_saw = None;
        let ret = sub_547de0_upgrade(
            &mut global,
            |slot| {
                probe_saw = Some(*slot);
                0x28
            },
            |slot, size| {
                assert_eq!(*slot, 0, "allocation also runs while the global is hidden");
                assert_eq!(size, 0x28);
            },
        );
        assert_eq!(ret, 1);
        assert_eq!(probe_saw, Some(0));
        assert_eq!(global, 0x1234);

        let mut global = 0x77u32;
        let mut allocated = 0u32;
        let ret = sub_547de0_upgrade(
            &mut global,
            |slot| {
                assert_eq!(*slot, 0);
                0
            },
            |_, _| allocated += 1,
        );
        assert_eq!(ret, 0);
        assert_eq!(allocated, 0);
        assert_eq!(global, 0x77);
    }

    #[test]
    fn retail_align_upgrade25_sub_5484b0_uses_3a1_table_and_kind_offsets() {
        let mut table = vec![0u32; 32];
        table[3 * 2] = 4; // record base at dword 4
        let mut records = vec![0u32; 32];
        records[4 + 1] = 4; // kind byte at base byte +4
        records[4 + 3 + 3] = 111; // wrong field must stay untouched
        records[4 + 3 + 5] = 77;
        let (status, written) =
            sub_5484b0_upgrade(true, 2, 3, &table, 0, 5, &mut records, |old, arg| {
                old * 2 + arg
            });
        assert_eq!(status, 0);
        assert_eq!(written, Some(159));
        assert_eq!(records[4 + 3 + 5], 159);
        assert_eq!(records[4 + 3 + 3], 111);

        let mut table = vec![0u32; 16];
        table[3] = 7;
        let mut records = vec![0u32; 32];
        records[8] = 2; // kind != 4 -> byte +12, dword offset +3
        records[7 + 1 + 3] = 55;
        let (status, written) =
            sub_5484b0_upgrade(true, 1, 1, &table, 0, 9, &mut records, |old, arg| old + arg);
        assert_eq!((status, written), (0, Some(64)));
        assert_eq!(records[7 + 1 + 3], 64);

        let called = Cell::new(false);
        let (status, written) =
            sub_5484b0_upgrade(true, 0, 0, &table, -7, 0, &mut records, |_, _| {
                called.set(true);
                0
            });
        assert_eq!((status, written), (-7, None));
        assert!(!called.get());
        let (status, written) =
            sub_5484b0_upgrade(false, 0, 0, &table, 0, 0, &mut records, |_, _| 0);
        assert_eq!((status, written), (-10, None));
    }

    #[test]
    fn retail_align_upgrade25_sub_55d8d0_lookup_lock_token_and_slots() {
        assert_eq!(sub_55d8d0_slot_offset(0), 0);
        assert_eq!(sub_55d8d0_slot_offset(33), 104);
        assert_eq!(sub_55d8d0_slot_offset(0xffff_fffe), 30 * 104);
        assert_eq!(sub_55d8d0_slot_offset(0xffff_ffff), 31 * 104);
        let mut active = [false; 32];
        active[1] = true;
        let events = RefCell::new(Vec::new());
        let result = sub_55d8d0_upgrade(
            33,
            0xabc,
            &active,
            |slot| {
                events.borrow_mut().push(format!("lock{slot}"));
                0x55
            },
            |slot, a2| {
                events.borrow_mut().push(format!("lookup{slot}:{a2:x}"));
                Some(0x1234)
            },
            |slot, token| events.borrow_mut().push(format!("unlock{slot}:{token:x}")),
        );
        assert_eq!(result, 0x1234);
        assert_eq!(
            events.borrow().clone(),
            vec!["lock1", "lookup1:abc", "unlock1:55"]
        );

        let events = RefCell::new(Vec::new());
        active[1] = false;
        let result = sub_55d8d0_upgrade(
            33,
            1,
            &active,
            |_| {
                events.borrow_mut().push("lock".to_string());
                1
            },
            |_, _| {
                events.borrow_mut().push("lookup".to_string());
                None
            },
            |_, _| events.borrow_mut().push("unlock".to_string()),
        );
        assert_eq!(result, 0);
        assert_eq!(events.borrow().clone(), vec!["lookup"]);
    }

    #[test]
    fn retail_align_upgrade25_sub_4f82a0_close_and_mode_dispatch() {
        let events = RefCell::new(Vec::new());
        let mut handle = 0x99u32;
        let ret = sub_4f82a0_upgrade(
            &mut handle,
            2,
            |h| events.borrow_mut().push(format!("close{h:x}")),
            |url| {
                events.borrow_mut().push(format!("url{url:x}"));
                -3
            },
            || 0,
            || 0,
            |_, _, _, _| 0,
        );
        assert_eq!(ret, -3);
        assert_eq!(handle, 0);
        assert_eq!(events.borrow().clone(), vec!["close99", "url59a685"]);

        for (mode, url) in [(1, 0x59a669u32), (3, 0x59a6a2)] {
            let mut handle = 0x12;
            let mut got = None;
            let ret = sub_4f82a0_upgrade(
                &mut handle,
                mode,
                |_| {},
                |u| {
                    got = Some(u);
                    11
                },
                || 0,
                || 0,
                |_, _, _, _| 0,
            );
            assert_eq!((ret, got, handle), (11, Some(url), 0));
        }

        let mut handle = 0x12;
        let events = RefCell::new(Vec::new());
        let e00_count = Cell::new(0u32);
        let ret = sub_4f82a0_upgrade(
            &mut handle,
            4,
            |_| events.borrow_mut().push("close".to_string()),
            |_| 0,
            || {
                events.borrow_mut().push("df0".to_string());
                0x111
            },
            || {
                let next = e00_count.get() + 1;
                e00_count.set(next);
                events.borrow_mut().push("e00".to_string());
                0x221 + next
            },
            |a, b, c, d| {
                events
                    .borrow_mut()
                    .push(format!("spawn{a}:{b:x}:{c:x}:{d:x}"));
                0x333
            },
        );
        assert_eq!(ret, 0x333);
        assert_eq!(
            events.borrow().clone(),
            vec!["close", "df0", "e00", "e00", "spawn1:223:222:111"]
        );
        let mut handle = 0x12;
        let ret = sub_4f82a0_upgrade(&mut handle, 9, |_| {}, |_| 0, || 0, || 0, |_, _, _, _| 0);
        assert_eq!((ret, handle), (9, 0));
    }

    #[test]
    fn retail_align_upgrade25_sub_5701e0_node_fields_order_and_delay() {
        let mut node = Sub5701e0Node::default();
        node.words[8] = 0x8000;
        let events = RefCell::new(Vec::new());
        let ret = sub_5701e0_upgrade(
            0x100,
            Some(&[1, 2, 3, 4, 5]),
            0xa3,
            0x42,
            6,
            0x77,
            &mut node,
            0x9000,
            |pool| {
                events.borrow_mut().push(format!("alloc{pool:x}"));
                true
            },
            |a3, ptr, node_addr, a5| {
                events
                    .borrow_mut()
                    .push(format!("fill{a3:x}:{ptr:x}:{node_addr:x}:{a5}"))
            },
            |queue, node_addr| {
                events
                    .borrow_mut()
                    .push(format!("enqueue{queue:x}:{node_addr:x}"))
            },
            |delay_arg, a5| events.borrow_mut().push(format!("delay{delay_arg:x}:{a5}")),
        );
        assert_eq!(ret, 6);
        assert_eq!(node.words[9], 7);
        assert_eq!(node.control_byte, 0x42);
        assert_eq!(node.words[6], 0);
        assert_eq!(&node.words[1..6], &[1, 2, 3, 4, 5]);
        assert_eq!(
            events.borrow().clone(),
            vec![
                "alloc18c",
                "filla3:8000:9000:6",
                "enqueue1c4:9000",
                "delay77:6"
            ]
        );

        let mut node = Sub5701e0Node::default();
        let events = RefCell::new(Vec::new());
        let ret = sub_5701e0_upgrade(
            0x100,
            None,
            1,
            2,
            0,
            0x77,
            &mut node,
            0x9000,
            |_| true,
            |_, _, _, _| {},
            |_, _| {},
            |a, b| events.borrow_mut().push((a, b)),
        );
        assert_eq!(ret, 0);
        assert_eq!(node.words[6], 1);
        assert_eq!(&node.words[1..6], &[0, 0, 0, 0, 0]);
        assert_eq!(events.borrow().clone(), vec![(0x77, 0)]);

        let mut node = Sub5701e0Node::default();
        let before = node.clone();
        let touched = Cell::new(false);
        let ret = sub_5701e0_upgrade(
            0x100,
            None,
            1,
            2,
            0,
            0x77,
            &mut node,
            0x9000,
            |_| false,
            |_, _, _, _| touched.set(true),
            |_, _| touched.set(true),
            |_, _| touched.set(true),
        );
        assert_eq!(ret, 0);
        assert!(!touched.get());
        assert_eq!(node, before);
    }

    #[test]
    fn retail_align_upgrade25_sub_4f7240_play_payload_and_registry_constants() {
        assert_eq!(SUB_4F7240_DATA, [b'p', b'l', b'a', b'y', 0]);
        assert_eq!(SUB_4F7240_VALUE_NAME, "");
        let events = RefCell::new(Vec::new());
        let ret = sub_4f7240_upgrade(
            true,
            0x930,
            |v| {
                events.borrow_mut().push(format!("prepare{v:x}"));
                5
            },
            |hive, subkey, reserved, access| {
                events
                    .borrow_mut()
                    .push(format!("open{hive:x}:{subkey}:{reserved}:{access:x}"));
                Ok(0x88)
            },
            |handle, name, reserved, kind, data| {
                events
                    .borrow_mut()
                    .push(format!("set{handle:x}:{name}:{reserved}:{kind}:{data:?}"));
                0
            },
            |handle| {
                events.borrow_mut().push(format!("flush{handle:x}"));
                0
            },
            |handle| {
                events.borrow_mut().push(format!("close{handle:x}"));
                9
            },
        );
        assert_eq!(ret, 9);
        assert_eq!(
            events.borrow().clone(),
            vec![
                "prepare930",
                "open80000002:SOFTWARE\\Classes\\AudioCD\\shell:0:f003f",
                "set88::0:1:[112, 108, 97, 121, 0]",
                "flush88",
                "close88"
            ]
        );

        let ret = sub_4f7240_upgrade(
            true,
            0,
            |_| 0,
            |_, _, _, _| Err(2),
            |_, _, _, _, _| unreachable!(),
            |_| unreachable!(),
            |_| unreachable!(),
        );
        assert_eq!(ret, 2);
        let ret = sub_4f7240_upgrade(
            false,
            0,
            |_| 7,
            |_, _, _, _| unreachable!(),
            |_, _, _, _, _| 0,
            |_| 0,
            |_| 0,
        );
        assert_eq!(ret, 7);
    }

    #[test]
    fn retail_align_upgrade25_sub_55b0a0_mutex_183_and_window_activation() {
        let events = RefCell::new(Vec::new());
        let mut state = Sub55b0a0State::default();
        let ret = sub_55b0a0_upgrade(
            &mut state,
            None,
            "NFS4_RUNNING_MUTEX",
            true,
            |name| {
                events.borrow_mut().push(format!("mutex:{name}"));
                0xaa
            },
            || 183,
            |name| {
                events.borrow_mut().push(format!("find:{name}"));
                0x77
            },
            |hwnd, cmd| events.borrow_mut().push(format!("show{hwnd:x}:{cmd}")),
            |hwnd| events.borrow_mut().push(format!("foreground{hwnd:x}")),
            || events.borrow_mut().push("duplicate".to_string()),
        );
        assert_eq!(ret, 1);
        assert_eq!(state.window_name.as_deref(), Some("NFS4_RUNNING_MUTEX"));
        assert_eq!(state.mutex_handle, 0xaa);
        assert_eq!(
            events.borrow().clone(),
            vec![
                "mutex:NFS4_RUNNING_MUTEX",
                "find:NFS4_RUNNING_MUTEX",
                "show77:9",
                "foreground77",
                "duplicate"
            ]
        );

        let events = RefCell::new(Vec::new());
        let mut state = Sub55b0a0State::default();
        let ret = sub_55b0a0_upgrade(
            &mut state,
            Some("NAMED"),
            "default",
            false,
            |name| {
                events.borrow_mut().push(format!("mutex:{name}"));
                1
            },
            || 5,
            |_| unreachable!(),
            |_, _| unreachable!(),
            |_| unreachable!(),
            || unreachable!(),
        );
        assert_eq!(ret, 0);
        assert_eq!(events.borrow().clone(), vec!["mutex:NAMED"]);
        assert_eq!(state.window_name.as_deref(), Some("NAMED"));
    }

    #[test]
    fn retail_align_upgrade25_sub_4e4f10_drains_list_under_lock() {
        let mut object = Sub4e4f10Object {
            dword_1c_count: 3,
            dword_20_lock: 0x99,
            dword_24_ready: 0,
            dword_28_head: 0x100,
            dword_2c_tail: 0x300,
        };
        let chain = [(0x100u32, 0x200u32), (0x200, 0x300), (0x300, 0)];
        let events = RefCell::new(Vec::new());
        sub_4e4f10_upgrade(
            Some(&mut object),
            |node| {
                events.borrow_mut().push(format!("next{node:x}"));
                chain.iter().find(|(n, _)| *n == node).unwrap().1
            },
            || events.borrow_mut().push("enter".to_string()),
            || events.borrow_mut().push("leave".to_string()),
            |node| events.borrow_mut().push(format!("free{node:x}")),
        );
        assert_eq!(
            events.borrow().clone(),
            vec![
                "enter", "next100", "free100", "next200", "free200", "next300", "free300", "leave"
            ]
        );
        assert_eq!(object.dword_28_head, 0);
        assert_eq!(object.dword_2c_tail, 0);
        assert_eq!(object.dword_1c_count, 0);
        assert_eq!(object.dword_24_ready, 1);
        assert_eq!(object.dword_20_lock, 0x99);

        let mut object = Sub4e4f10Object {
            dword_20_lock: 0,
            dword_28_head: 0,
            dword_24_ready: 0,
            ..Default::default()
        };
        let locked = Cell::new(false);
        sub_4e4f10_upgrade(
            Some(&mut object),
            |_| unreachable!(),
            || locked.set(true),
            || locked.set(true),
            |_| unreachable!(),
        );
        assert!(!locked.get());
        assert_eq!(object.dword_24_ready, 1);
        let touched = Cell::new(false);
        sub_4e4f10_upgrade(
            None,
            |_| 0,
            || touched.set(true),
            || touched.set(true),
            |_| touched.set(true),
        );
        assert!(!touched.get());
    }

    #[test]
    fn retail_align_upgrade25_sub_4f1e40_state_and_slot_address() {
        assert_eq!(sub_4f1e40_slot_addr(0), 0x823e20);
        assert_eq!(sub_4f1e40_slot_addr(3), 0x824024);
        let record = Sub4f1e40Record {
            word_0: 0x11,
            word_1: 0x22,
            word_2_low16: 0x33,
        };
        let mut state = 2;
        let called = Cell::new(false);
        assert!(sub_4f1e40_upgrade(
            &mut state,
            &record,
            0x44,
            || called.set(true),
            |_| {
                called.set(true);
                0
            },
            |_, _, _, _, _| {
                called.set(true);
                0
            },
            |_| called.set(true),
        ));
        assert!(!called.get());

        let mut state = 1u32;
        let events = RefCell::new(Vec::new());
        let ok = sub_4f1e40_upgrade(
            &mut state,
            &record,
            0x44,
            || events.borrow_mut().push("cleanup".to_string()),
            |arg| {
                events.borrow_mut().push(format!("index{arg}"));
                3
            },
            |code, rec, a1, index, slot| {
                events
                    .borrow_mut()
                    .push(format!("query{code}:{a1}:{index}:{slot:x}"));
                assert_eq!(rec, &record);
                0
            },
            |code| events.borrow_mut().push(format!("fail{code}")),
        );
        assert!(!ok);
        assert_eq!(state, 0);
        assert_eq!(
            events.borrow().clone(),
            vec!["cleanup", "index2", "query1030:68:3:824024", "fail761"]
        );

        let mut state = 0;
        let mut cleaned = false;
        let ok = sub_4f1e40_upgrade(
            &mut state,
            &record,
            1,
            || cleaned = true,
            |_| 5,
            |_, _, _, _, slot| {
                assert_eq!(slot, 0x823e20 + 860);
                7
            },
            |_| unreachable!(),
        );
        assert!(ok);
        assert_eq!(state, 2);
        assert!(!cleaned);
    }

    #[test]
    fn retail_align_upgrade25_sub_5063a0_copies_floats_and_registers() {
        let source = [1.5f32, -2.25, 0.0, -0.0, 1e-30, 123.5];
        let mut target = Sub5063a0Target::default();
        let mut dest = [9.0f32; 6];
        let events = RefCell::new(Vec::new());
        let ret = sub_5063a0_upgrade(
            0x44,
            source,
            &mut target,
            &mut dest,
            0x1111,
            0x2222,
            || events.borrow_mut().push("prelude".to_string()),
            |a1, name_ptr| {
                events
                    .borrow_mut()
                    .push(format!("create{a1:x}:{name_ptr:x}"));
                0x77
            },
            |handle, arg| {
                events
                    .borrow_mut()
                    .push(format!("activate{handle:x}:{arg}"))
            },
            |eax_arg, edx_arg, ebx_arg| {
                events
                    .borrow_mut()
                    .push(format!("submit{eax_arg:x}:{edx_arg:x}:{ebx_arg:x}"))
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(
            events.borrow().clone(),
            vec![
                "prelude",
                "create44:59e0ec",
                "activate77:1",
                "submit1111:32:2222"
            ]
        );
        assert_eq!(target.field_64, 0x5beb64);
        assert_eq!(target.field_68, 0);
        for (got, want) in dest.iter().zip(source.iter()) {
            assert_eq!(got.to_bits(), want.to_bits());
        }
    }

    #[test]
    fn retail_align_upgrade25_sub_514760_login_mode_account_copy() {
        let mut flag = 9u8;
        let mut account = String::new();
        let called = Cell::new(false);
        let mut ret = sub_514760_upgrade(
            3,
            &mut flag,
            &mut account,
            || {
                called.set(true);
                0
            },
            || {
                called.set(true);
                String::new()
            },
            |_| {
                called.set(true);
                false
            },
            |_| {
                called.set(true);
                0
            },
        );
        assert_eq!((ret, flag), (0, 1));
        assert!(!called.get());

        let mut flag = 9u8;
        let mut account = String::new();
        let ret = sub_514760_upgrade(
            1,
            &mut flag,
            &mut account,
            || 1,
            || unreachable!(),
            |_| unreachable!(),
            |_| unreachable!(),
        );
        assert_eq!((ret, flag), (0, 1));

        let mut flag = 9u8;
        let mut account = String::new();
        let ret = sub_514760_upgrade(
            1,
            &mut flag,
            &mut account,
            || 0,
            || "RIVER".to_string(),
            |name| {
                assert_eq!(name, "RIVER");
                true
            },
            |seen| {
                assert_eq!(seen, 0);
                7
            },
        );
        assert_eq!((ret, flag, account.as_str()), (7, 0, "RIVER"));

        let mut flag = 9u8;
        let mut account = String::new();
        let mut validator_called = false;
        let ret = sub_514760_upgrade(
            1,
            &mut flag,
            &mut account,
            || 0,
            || String::new(),
            |_| {
                validator_called = true;
                true
            },
            |_| unreachable!(),
        );
        assert_eq!((ret, flag), (0, 0));
        assert!(!validator_called);
        let mut flag = 9u8;
        let mut account = String::new();
        let ret = sub_514760_upgrade(
            1,
            &mut flag,
            &mut account,
            || 0,
            || "x".to_string(),
            |_| false,
            |_| unreachable!(),
        );
        assert_eq!((ret, flag, account.len()), (0, 0, 0));
        let mut flag = 9u8;
        let mut account = String::new();
        let ret = sub_514760_upgrade(
            0,
            &mut flag,
            &mut account,
            || unreachable!(),
            || unreachable!(),
            |_| unreachable!(),
            |_| unreachable!(),
        );
        assert_eq!((ret, flag), (0, 0));
    }

    #[test]
    fn retail_align_upgrade25_sub_55ba70_wait_loop_and_negative_retry() {
        let mut state = Sub55ba70State::default();
        let mut begin = Vec::new();
        let ret = sub_55ba70_upgrade(
            0x10,
            0x20,
            0x30,
            0x40,
            &mut state,
            |a, b| begin.push((a, b)),
            |_, _, _| false,
            |_, _| unreachable!(),
            |_, _| unreachable!(),
            |_, _| unreachable!(),
            |_| unreachable!(),
            |_| unreachable!(),
            |_| unreachable!(),
        );
        assert_eq!(ret, 0x5aa7c0);
        assert_eq!(begin, vec![(0x30, 1)]);
        assert_eq!(state.dword_5c5a20, 1);

        let mut state = Sub55ba70State::default();
        let mut sleeps = Vec::new();
        let mut pumps = 0;
        let mut polled = 0;
        let ret = sub_55ba70_upgrade(
            0x10,
            0x20,
            0x30,
            0x40,
            &mut state,
            |_, _| {},
            |_, _, _| true,
            |st, ms| {
                sleeps.push(ms);
                if sleeps.len() == 2 {
                    st.dword_5c5a20 = 0;
                }
            },
            |_, arg| {
                assert_eq!(arg, 1);
                pumps += 1;
            },
            |_, arg| {
                assert_eq!(arg, 0);
                polled += 1;
                true
            },
            |_| {},
            |_| unreachable!(),
            |_| unreachable!(),
        );
        assert_eq!(ret, 0x5aa7c0);
        assert_eq!(sleeps, vec![1, 1]);
        assert_eq!((pumps, polled), (2, 2));

        let mut state = Sub55ba70State::default();
        let mut sleeps = Vec::new();
        let mut foregrounds = Vec::new();
        let mut sends = 0;
        let ret = sub_55ba70_upgrade(
            0x10,
            0x20,
            0x30,
            0x40,
            &mut state,
            |_, _| {},
            |st, _, _| {
                sends += 1;
                if sends == 1 {
                    st.dword_5c5a20 = -1;
                } else {
                    st.dword_5c5a20 = 0;
                }
                true
            },
            |_, ms| sleeps.push(ms),
            |_, _| {},
            |_, _| false,
            |_| {},
            |_| true,
            |hwnd| foregrounds.push(hwnd),
        );
        assert_eq!(ret, 0x5aa7c0);
        assert_eq!(sleeps, vec![1, 100]);
        assert_eq!(foregrounds, vec![0x40]);
        assert_eq!(sends, 2);
    }

    #[test]
    fn retail_align_upgrade25_sub_553fb0_async_record_fields_and_alloc_tag() {
        let mut counter = 7u32;
        let mut record = Sub553fb0Record::default();
        let mut buffer = Vec::new();
        let events = RefCell::new(Vec::new());
        let ret = sub_553fb0_upgrade(
            "abc",
            0x44,
            0x55,
            &mut counter,
            &mut record,
            &mut buffer,
            || {
                events.borrow_mut().push("alloc".to_string());
                true
            },
            |len, tag| {
                events.borrow_mut().push(format!("string{len}:{tag:x}"));
                0x7000
            },
            |rec| {
                events
                    .borrow_mut()
                    .push(format!("enqueue{:x}", rec.words[1]));
                assert_eq!(rec.words[7], 0x7000);
            },
            || events.borrow_mut().push("notify".to_string()),
        );
        assert_eq!(ret, Some(7));
        assert_eq!(counter, 8);
        assert_eq!(record.words, [0, 7, 0, 0, 0, 0x55, 0, 0x7000, 1, 0x44]);
        assert_eq!(buffer, b"abc\0");
        assert_eq!(
            events.borrow().clone(),
            vec!["alloc", "string4:5aa25c", "enqueue7", "notify"]
        );

        let mut counter = 2u32;
        let mut record = Sub553fb0Record::default();
        let mut buffer = Vec::new();
        let ret = sub_553fb0_upgrade(
            "x",
            0,
            0,
            &mut counter,
            &mut record,
            &mut buffer,
            || false,
            |_, _| unreachable!(),
            |_| unreachable!(),
            || unreachable!(),
        );
        assert_eq!(ret, None);
        assert_eq!(counter, 2);
        assert_eq!(record, Sub553fb0Record::default());
        assert!(buffer.is_empty());
    }

    #[test]
    fn retail_align_upgrade25_sub_515390_draw_selector_colour_and_font() {
        let mut context = vec![0u8; 0xa0];
        context[0x84] = 20;
        context[0x85] = 44;
        context[0x87] = 45;
        let word = (7u32 << 16) | 0x1234;
        context[0x96..0x9a].copy_from_slice(&word.to_le_bytes());
        let calls = RefCell::new(Vec::new());
        let mut draw = |text: &str, x: i32, y: i32, z: i32, color: i32, font: u8, ebx: i32| {
            calls
                .borrow_mut()
                .push((text.to_string(), x, y, z, color, font, ebx));
        };
        assert_eq!(
            sub_515390_upgrade("hello", 0, 0, 7, 100, 0xbeef, &context, &mut draw),
            1
        );
        assert_eq!(
            calls.borrow().clone(),
            vec![("hello".to_string(), 110, 0, 5, -1, 20, 0xbeef)]
        );
        calls.borrow_mut().clear();
        assert_eq!(
            sub_515390_upgrade(
                "ignored",
                1,
                0x0009_0000,
                8,
                100,
                0xbeef,
                &context,
                &mut draw
            ),
            1
        );
        assert_eq!(
            calls.borrow().clone(),
            vec![("9".to_string(), 122, 0, 5, -13_305_387, 44, 0xbeef)]
        );
        calls.borrow_mut().clear();
        assert_eq!(
            sub_515390_upgrade("ignored", 3, 0, 8, 100, 55, &context, &mut draw),
            1
        );
        assert!(calls.borrow().is_empty());
        calls.borrow_mut().clear();
        assert_eq!(
            sub_515390_upgrade("nothing", 2, 0, 7, 100, 0, &context, &mut draw),
            1
        );
        assert!(calls.borrow().is_empty());
    }

    #[test]
    fn retail_align_upgrade25_sub_53ffc0_hud_suffix_upload_and_restore() {
        let mut globals = Sub53ffc0Globals {
            dword_729290: 0x1234,
            dword_7c4bec: 1,
            dword_8b0fa4: 0xabcd,
        };
        let events = RefCell::new(Vec::new());
        let ret = sub_53ffc0_upgrade(
            0x55,
            &mut globals,
            |arg| {
                events.borrow_mut().push(format!("prefix{arg}"));
                "E:".to_string()
            },
            |path, align| {
                events.borrow_mut().push(format!("acquire{path}:{align}"));
                0x900
            },
            |suffix| {
                events.borrow_mut().push(format!("resolve{suffix}"));
                0x77
            },
            |a, b, c, d, e, f| {
                events
                    .borrow_mut()
                    .push(format!("upload{a:x}:{b}:{c}:{d:x}:{e}:{f:x}"))
            },
            |handle| events.borrow_mut().push(format!("release{handle:x}")),
        );
        assert_eq!(ret, 0x1234);
        assert_eq!(globals.dword_729290, 0x1234);
        assert_eq!(
            events.borrow().clone(),
            vec![
                "prefix11",
                "acquireE:hud.qfs:16",
                "resolvesplb",
                "upload77:0:4:abcd:4:55",
                "release900"
            ]
        );

        let mut globals = Sub53ffc0Globals {
            dword_729290: 0x2222,
            dword_7c4bec: 0,
            dword_8b0fa4: 0x11,
        };
        let events = RefCell::new(Vec::new());
        let ret = sub_53ffc0_upgrade(
            0,
            &mut globals,
            |_| String::new(),
            |_, _| 0,
            |suffix| {
                events.borrow_mut().push(format!("resolve{suffix}"));
                0x88
            },
            |a, b, c, d, e, f| {
                events
                    .borrow_mut()
                    .push(format!("upload{a:x}:{b}:{c}:{d:x}:{e}:{f:x}"))
            },
            |_| unreachable!(),
        );
        assert_eq!(ret, 0x2222);
        assert_eq!(
            events.borrow().clone(),
            vec!["resolvescrb", "upload88:0:4:11:4:0", "upload88:0:4:4:4:0"]
        );
        assert_eq!(globals.dword_729290, 0x2222);
    }

    #[test]
    fn retail_align_upgrade25_sub_567900_close_slot_order_and_inactive_inputs() {
        let mut slots = vec![SubFileSlot::default(); 4];
        slots[1] = SubFileSlot {
            active: true,
            lock_index: 3,
            field_04_fd: 0x44,
            field_10_map: 0x511,
            field_14_view: 0x522,
            ..Default::default()
        };
        let mut criticals = [0u32; 32];
        criticals[3] = 0x9000;
        let events = RefCell::new(Vec::new());
        let ret = sub_567900_upgrade(
            -2,
            &mut slots,
            &mut criticals,
            |token| events.borrow_mut().push(format!("enter{token:x}")),
            |token| events.borrow_mut().push(format!("leave{token:x}")),
            |err| events.borrow_mut().push(format!("seterr{err}")),
            |view| events.borrow_mut().push(format!("unmap{view:x}")),
            |handle| events.borrow_mut().push(format!("close{handle:x}")),
        );
        assert_eq!(ret, 1);
        assert!(!slots[1].active);
        assert_eq!(
            events.borrow().clone(),
            vec![
                "enter9000",
                "seterr0",
                "unmap522",
                "close511",
                "close44",
                "leave9000"
            ]
        );

        let mut slots = vec![SubFileSlot::default(); 4];
        slots[1] = SubFileSlot {
            active: true,
            lock_index: 2,
            field_04_fd: -1,
            field_10_map: -1,
            ..Default::default()
        };
        let mut criticals = [0u32; 32];
        criticals[2] = 0x700;
        let events = RefCell::new(Vec::new());
        let ret = sub_567900_upgrade(
            -2,
            &mut slots,
            &mut criticals,
            |_| events.borrow_mut().push("enter".to_string()),
            |_| events.borrow_mut().push("leave".to_string()),
            |_| events.borrow_mut().push("seterr".to_string()),
            |_| unreachable!(),
            |_| unreachable!(),
        );
        assert_eq!(ret, 1);
        assert_eq!(events.borrow().clone(), vec!["enter", "seterr", "leave"]);
        assert!(!slots[1].active);

        let mut slots = vec![SubFileSlot::default(); 4];
        slots[0].active = true;
        let mut criticals = [0u32; 32];
        let touched = Cell::new(false);
        for invalid in [0, -9, -5] {
            let ret = sub_567900_upgrade(
                invalid,
                &mut slots,
                &mut criticals,
                |_| touched.set(true),
                |_| touched.set(true),
                |_| touched.set(true),
                |_| touched.set(true),
                |_| touched.set(true),
            );
            assert_eq!(ret, 0);
        }
        assert!(!touched.get());
    }

    #[test]
    fn retail_align_upgrade25_sub_566e30_teardown_clears_all_slots() {
        let mut state = Sub566e30State {
            table_present: true,
            global_critical: 0x9000,
            slot_criticals: [0; 32],
        };
        state.slot_criticals[0] = 0x11;
        state.slot_criticals[2] = 0x22;
        let mut slots = vec![SubFileSlot::default(); 4];
        slots[0].active = true;
        slots[2].active = true;
        slots[3].active = true;
        let events = RefCell::new(Vec::new());
        sub_566e30_upgrade(
            &mut state,
            &mut slots,
            4,
            |token| events.borrow_mut().push(format!("enter{token:x}")),
            |token| events.borrow_mut().push(format!("leave{token:x}")),
            |index| events.borrow_mut().push(format!("close{index}")),
            || events.borrow_mut().push("free".to_string()),
            |token| events.borrow_mut().push(format!("release{token:x}")),
        );
        assert!(!state.table_present);
        assert_eq!(state.global_critical, 0);
        assert!(state.slot_criticals.iter().all(|&v| v == 0));
        assert_eq!(
            events.borrow().clone(),
            vec![
                "enter9000",
                "close-1",
                "close-3",
                "close-4",
                "free",
                "release11",
                "release22",
                "leave9000",
                "release9000"
            ]
        );

        let mut state = Sub566e30State::default();
        let mut slots = vec![SubFileSlot::default(); 1];
        let touched = Cell::new(false);
        sub_566e30_upgrade(
            &mut state,
            &mut slots,
            1,
            |_| touched.set(true),
            |_| touched.set(true),
            |_| touched.set(true),
            || touched.set(true),
            |_| touched.set(true),
        );
        assert!(!touched.get());
    }

    #[test]
    fn retail_align_upgrade25_sub_567a60_initialises_slot_fields_and_complements_index() {
        let mut slots = vec![SubFileSlot::default(); 8];
        let mut criticals = [0u32; 32];
        let mut out = 0x5555i32;
        let mut index_arg = None;
        let ret = sub_567a60_upgrade(
            0x11,
            0x22,
            0x77,
            3,
            &mut slots,
            &mut criticals,
            |a3| {
                index_arg = Some(a3);
                5
            },
            || 0x9000,
            &mut out,
        );
        assert!(ret);
        assert_eq!(index_arg, Some(0x77));
        assert_eq!(criticals[3], 0x9000);
        assert_eq!(out, !5);
        let slot = &slots[5];
        assert_eq!(slot.field_04_fd, -1);
        assert_eq!(slot.field_08, 0x800);
        assert_eq!(slot.lock_index, 3);
        assert_eq!(slot.field_10_map, -1);
        assert_eq!(slot.field_18, 0);
        assert_eq!(slot.field_0c, 0x77);
        assert_eq!(slot.field_14_view, 0x11);
        assert_eq!(slot.field_1c, 0x22);

        let mut out = 0x7777i32;
        let mut alloc_called = false;
        let ret = sub_567a60_upgrade(
            1,
            2,
            0,
            3,
            &mut slots,
            &mut criticals,
            |_| 6,
            || {
                alloc_called = true;
                1
            },
            &mut out,
        );
        assert!(ret);
        assert!(!alloc_called);
        assert_eq!(out, !6);
        assert_eq!(slots[6].field_0c, 0x4000);

        let mut out = 0x3333i32;
        let ret = sub_567a60_upgrade(
            1,
            2,
            3,
            0,
            &mut slots,
            &mut criticals,
            |_| -1,
            || unreachable!(),
            &mut out,
        );
        assert!(!ret);
        assert_eq!(out, 0x3333);
        let ret = sub_567a60_upgrade(
            1,
            2,
            3,
            0,
            &mut slots,
            &mut criticals,
            |_| 8,
            || unreachable!(),
            &mut out,
        );
        assert!(!ret);
        assert_eq!(out, 0x3333);
    }

    #[test]
    fn retail_align_upgrade25_sub_51b4b0_collects_fifteen_strings() {
        let mut store = Sub51b4b0Store::default();
        let mut tick = None;
        let mut seen_counts = Vec::new();
        let outcome = sub_51b4b0_upgrade(
            0x99,
            Some(&mut store),
            |a2, ms| tick = Some((a2, ms)),
            |count| {
                seen_counts.push(count);
                let mut buf = [0u8; 30];
                let text = format!("s{count}");
                buf[..text.len()].copy_from_slice(text.as_bytes());
                Some(buf)
            },
        );
        assert_eq!(outcome, Sub51b4b0Outcome::Full);
        assert_eq!(tick, Some((0x99, 456)));
        assert_eq!(store.count, 15);
        assert_eq!(seen_counts, (0..15).collect::<Vec<u32>>());
        assert_eq!(&store.slots[0][..3], b"s0\0");
        assert_eq!(&store.slots[14][..4], b"s14\0");

        let mut store = Sub51b4b0Store::default();
        let outcome = sub_51b4b0_upgrade(
            1,
            Some(&mut store),
            |_, _| {},
            |count| {
                if count == 2 {
                    None
                } else {
                    let mut buf = [0u8; 30];
                    buf[0] = b'a' + count as u8;
                    Some(buf)
                }
            },
        );
        assert_eq!(outcome, Sub51b4b0Outcome::Exhausted);
        assert_eq!(store.count, 2);
        assert_eq!(store.slots[1][0], b'b');
        let outcome = sub_51b4b0_upgrade(1, None, |_, _| unreachable!(), |_| unreachable!());
        assert_eq!(outcome, Sub51b4b0Outcome::NullInput);
    }

    #[test]
    fn retail_align_upgrade25_sub_5492b8_error_priorities_and_wait_loop() {
        let mut state = Sub5492b8State::default();
        let touched = Cell::new(false);
        let ret = sub_5492b8_upgrade(
            0x42,
            0x43,
            &mut state,
            || -1,
            |_| {
                touched.set(true);
                true
            },
            |_, _| touched.set(true),
            |_, _| touched.set(true),
            |_, _| touched.set(true),
        );
        assert_eq!(ret, -1);
        assert_eq!(state.dword_9e6d6c, 0x42);
        assert_eq!(state.callback_5c39c4, 0x548dac);
        assert!(!touched.get());

        let mut state = Sub5492b8State::default();
        let ret = sub_5492b8_upgrade(
            1,
            0x43,
            &mut state,
            || 0,
            |_| unreachable!(),
            |_, _| unreachable!(),
            |_, _| unreachable!(),
            |_, _| unreachable!(),
        );
        assert_eq!(ret, -16);

        let mut state = Sub5492b8State::default();
        state.dword_5c397c = 1;
        let mut acquired = None;
        let ret = sub_5492b8_upgrade(
            1,
            0x43,
            &mut state,
            || 0,
            |a2| {
                acquired = Some(a2);
                false
            },
            |_, _| unreachable!(),
            |_, _| unreachable!(),
            |_, _| unreachable!(),
        );
        assert_eq!(ret, -16);
        assert_eq!(acquired, Some(0x43));

        let mut state = Sub5492b8State::default();
        state.dword_5c397c = 1;
        state.dword_9e6d68 = 0x7777;
        let events = RefCell::new(Vec::new());
        let ret = sub_5492b8_upgrade(
            1,
            0x43,
            &mut state,
            || 0,
            |a2| {
                events.borrow_mut().push(format!("acquire{a2:x}"));
                true
            },
            |a, b| events.borrow_mut().push(format!("hook{a:x}:{b:x}")),
            |arg, flag| {
                events.borrow_mut().push(format!("poll{arg:x}"));
                *flag = 1;
            },
            |_, _| unreachable!(),
        );
        assert_eq!(ret, 0x7777);
        assert_eq!(
            events.borrow().clone(),
            vec!["acquire43", "hook8200:549118", "poll8200"]
        );

        let mut state = Sub5492b8State::default();
        state.dword_5c397c = 1;
        state.dword_9e6d68 = 0x88;
        let mut pumps = 0;
        let ret = sub_5492b8_upgrade(
            1,
            0x43,
            &mut state,
            || 0,
            |_| true,
            |_, _| {},
            |_, _| {},
            |arg, flag| {
                assert_eq!(arg, 0);
                pumps += 1;
                if pumps == 3 {
                    *flag = 1;
                }
            },
        );
        assert_eq!(ret, 0x88);
        assert_eq!(pumps, 3);
    }

    #[test]
    fn retail_align_upgrade25_sub_517c50_zeroed_buffer_proxy_and_callback() {
        let mut proxy_args = None;
        let mut captured = None;
        let ret = sub_517c50_upgrade(
            0x1234,
            "NFS High Stakes",
            0x55,
            true,
            |handle, name_ptr, buf, a, b| {
                proxy_args = Some((handle, name_ptr, a, b, buf[4..4 + 15].to_vec()));
                assert_eq!(&buf[4 + 15..], &[0u8; SUB_517C50_BUFFER_SIZE - 4 - 15][..]);
                assert!(buf[..4].iter().all(|&v| v == 0));
                captured = Some(*buf);
                0x2222
            },
            |probe, buf| {
                assert_eq!(probe, 0x2222);
                assert_eq!(&buf[4..4 + 15], b"NFS High Stakes");
                7
            },
        );
        assert_eq!(ret, 7);
        assert_eq!(
            proxy_args,
            Some((0x55, 0x59e9f5, 0, 0, b"NFS High Stakes".to_vec()))
        );
        assert_eq!(
            captured.unwrap()[4..4 + 15].to_vec(),
            b"NFS High Stakes".to_vec()
        );

        let ret = sub_517c50_upgrade(
            0x1234,
            "abc",
            1,
            false,
            |_, _, _, _, _| 9,
            |_, _| -> i32 { unreachable!() },
        );
        assert_eq!(ret, 0x1234);
    }

    #[test]
    fn retail_align_upgrade25_sub_55b8a0_active_inactive_and_short_circuit() {
        let mut out = 9u32;
        let mut state = Sub55b8a0State::default();
        let events = RefCell::new(Vec::new());
        let ret = sub_55b8a0_upgrade(
            false,
            true,
            false,
            0x777,
            true,
            &mut out,
            &mut state,
            || events.borrow_mut().push("cleanup".to_string()),
            || {
                events.borrow_mut().push("check1".to_string());
                true
            },
            || {
                events.borrow_mut().push("check2".to_string());
                true
            },
            |_, _| unreachable!(),
            |_| unreachable!(),
        );
        assert_eq!(ret, 1);
        assert_eq!(out, 0);
        assert_eq!((state.dword_5c5a20, state.dword_5c5a24), (0, 0));
        assert_eq!(events.borrow().clone(), vec!["cleanup", "check1", "check2"]);

        let mut out = 9;
        let mut state = Sub55b8a0State {
            dword_5c5a20: 5,
            dword_5c5a24: 5,
        };
        let events = RefCell::new(Vec::new());
        let ret = sub_55b8a0_upgrade(
            false,
            false,
            false,
            0x777,
            true,
            &mut out,
            &mut state,
            || unreachable!(),
            || {
                events.borrow_mut().push("check1".to_string());
                false
            },
            || {
                events.borrow_mut().push("check2".to_string());
                true
            },
            |_, _| unreachable!(),
            |_| unreachable!(),
        );
        assert_eq!(ret, 1);
        assert_eq!(out, 0);
        assert_eq!((state.dword_5c5a20, state.dword_5c5a24), (0, 5));
        assert_eq!(events.borrow().clone(), vec!["check1"]);

        let mut out = 9;
        let mut state = Sub55b8a0State::default();
        let events = RefCell::new(Vec::new());
        let ret = sub_55b8a0_upgrade(
            true,
            false,
            true,
            0x777,
            true,
            &mut out,
            &mut state,
            || events.borrow_mut().push("cleanup-default".to_string()),
            || {
                events.borrow_mut().push("check1".to_string());
                true
            },
            || {
                events.borrow_mut().push("check2".to_string());
                true
            },
            |_, _| unreachable!(),
            |_| unreachable!(),
        );
        assert_eq!(ret, 1);
        assert_eq!(
            events.borrow().clone(),
            vec!["cleanup-default", "check1", "check2"]
        );

        let mut out = 9;
        let mut state = Sub55b8a0State::default();
        let events = RefCell::new(Vec::new());
        let ret = sub_55b8a0_upgrade(
            false,
            false,
            false,
            0x777,
            false,
            &mut out,
            &mut state,
            || unreachable!(),
            || unreachable!(),
            || unreachable!(),
            |hwnd, cmd| events.borrow_mut().push(format!("show{hwnd:x}:{cmd}")),
            |hwnd| events.borrow_mut().push(format!("foreground{hwnd:x}")),
        );
        assert_eq!(ret, 1);
        assert_eq!(out, 0);
        assert_eq!(state.dword_5c5a20, -1);
        assert_eq!(events.borrow().clone(), vec!["show777:9", "foreground777"]);
    }

    #[test]
    fn retail_align_upgrade25_sub_517360_record_layout_gates_and_delay() {
        let events = RefCell::new(Vec::new());
        let ret = sub_517360_upgrade(
            0,
            1,
            5,
            None,
            9,
            |_| 7,
            |_| events.borrow_mut().push("delay".to_string()),
        );
        assert_eq!(ret, 0);
        assert!(events.borrow().is_empty());
        let ret = sub_517360_upgrade(
            1,
            0,
            5,
            None,
            9,
            |_| 7,
            |_| events.borrow_mut().push("delay".to_string()),
        );
        assert_eq!(ret, 0);
        assert!(events.borrow().is_empty());

        let events = RefCell::new(Vec::new());
        let ret = sub_517360_upgrade(
            1,
            2,
            0,
            None,
            9,
            |_| unreachable!(),
            |d| events.borrow_mut().push(format!("delay{d}")),
        );
        assert_eq!(ret, 1);
        assert_eq!(events.borrow().clone(), vec!["delay2"]);

        let payload: [u32; 20] = core::array::from_fn(|i| 0x100 + i as u32);
        let events = RefCell::new(Vec::new());
        let ret = sub_517360_upgrade(
            1,
            2,
            0x55,
            Some(&payload),
            0x33,
            |record| {
                assert_eq!(record[0], 0x55);
                assert_eq!(&record[1..21], &payload);
                assert_eq!(record[21], 0x33);
                events.borrow_mut().push("submit".to_string());
                7
            },
            |d| events.borrow_mut().push(format!("delay{d}")),
        );
        assert_eq!(ret, 1);
        assert_eq!(events.borrow().clone(), vec!["submit", "delay2"]);

        let events = RefCell::new(Vec::new());
        let ret = sub_517360_upgrade(
            1,
            2,
            0x55,
            None,
            0x33,
            |record| {
                assert_eq!(record[0], 0x55);
                assert_eq!(record[21], 0x33);
                assert!(record[1..21].iter().all(|&v| v == 0));
                events.borrow_mut().push("submit0".to_string());
                0
            },
            |_| events.borrow_mut().push("delay".to_string()),
        );
        assert_eq!(ret, 0);
        assert_eq!(events.borrow().clone(), vec!["submit0"]);
    }

    #[test]
    fn retail_align_upgrade25_sub_549a40_initialisation_state_machine() {
        let mut state = Sub549a40State::default();
        let events = RefCell::new(Vec::new());
        let ret = sub_549a40_upgrade(
            0x11,
            0x22,
            &mut state,
            || {
                events.borrow_mut().push("critical".to_string());
                0x9000
            },
            |a1, a2| {
                events.borrow_mut().push(format!("build{a1:x}:{a2:x}"));
                0x33
            },
            |built, a2| {
                events.borrow_mut().push(format!("init{built:x}:{a2:x}"));
                0
            },
            |code| {
                events.borrow_mut().push(format!("finish{code}"));
                -77
            },
        );
        assert_eq!(ret, 0);
        assert_eq!(state.byte_9ef370, 1);
        assert_eq!(state.dword_9ef372_low, 16);
        assert_eq!(state.dword_9ef384, 0x54b760);
        assert_eq!(state.dword_9ef380, 0x9000);
        assert_eq!((state.dword_9ef378, state.dword_9ef37c), (0, 0));
        assert_eq!(state.byte_9ef371, 127);
        assert_eq!(
            events.borrow().clone(),
            vec!["critical", "build11:22", "init33:22"]
        );

        let mut state = Sub549a40State {
            byte_9ef370: 1,
            dword_9ef372_low: 5,
            dword_9ef384: 0x1234,
            ..Default::default()
        };
        let before = state.clone();
        let ret = sub_549a40_upgrade(
            1,
            2,
            &mut state,
            || unreachable!(),
            |_, _| unreachable!(),
            |_, _| unreachable!(),
            |_| unreachable!(),
        );
        assert_eq!(ret, 0);
        assert_eq!(state, before);

        let mut state = Sub549a40State {
            dword_9ef372_low: 5,
            dword_9ef384: 0x1234,
            ..Default::default()
        };
        let ret = sub_549a40_upgrade(
            1,
            2,
            &mut state,
            || 0x10,
            |_, _| 0x20,
            |_, _| -16,
            |code| {
                assert_eq!(code, -16);
                -99
            },
        );
        assert_eq!(ret, -99);
        assert_eq!(state.byte_9ef370, 0);
        assert_eq!(state.dword_9ef372_low, 5);
        assert_eq!(state.dword_9ef384, 0x1234);
        assert_eq!(state.dword_9ef380, 0x10);
        assert_eq!(state.byte_9ef371, 127);
    }

    #[test]
    fn retail_align_upgrade25_sub_55c450_accept_clamp_message_and_state7() {
        let mut state = Sub55c450State::default();
        let events = RefCell::new(Vec::new());
        let ret = sub_55c450_upgrade(
            3,
            0x10,
            10,
            &mut state,
            |_, a1, a2| {
                events.borrow_mut().push(format!("accept{a1}:{a2}"));
                false
            },
            |_, _, _| unreachable!(),
            |_| unreachable!(),
        );
        assert_eq!(ret, 0);
        assert_eq!(state.dword_5c3908, 0);
        assert_eq!(events.borrow().clone(), vec!["accept3:16"]);

        let mut state = Sub55c450State { dword_5c3908: 3 };
        let events = RefCell::new(Vec::new());
        let ret = sub_55c450_upgrade(
            3,
            0x10,
            10,
            &mut state,
            |_, _, _| true,
            |st, msg, idx| {
                events.borrow_mut().push(format!("msg{msg:x}:{idx}"));
                st.dword_5c3908 = 7;
                0
            },
            |flag| events.borrow_mut().push(format!("sync{flag}")),
        );
        assert_eq!(ret, 1);
        assert_eq!(state.dword_5c3908, 7);
        assert_eq!(events.borrow().clone(), vec!["msg465:3", "sync1"]);

        for (input, limit, expected) in [(-1, 10, -1), (10, 10, -1), (9, 10, 9)] {
            let mut state = Sub55c450State::default();
            let mut got = None;
            let ret = sub_55c450_upgrade(
                input,
                1,
                limit,
                &mut state,
                |_, _, _| true,
                |st, msg, idx| {
                    got = Some((msg, idx));
                    st.dword_5c3908 = 7;
                    0
                },
                |_| {},
            );
            assert_eq!(ret, 1);
            assert_eq!(got, Some((0x465, expected)));
        }

        let mut state = Sub55c450State { dword_5c3908: 7 };
        let mut flags = Vec::new();
        let ret = sub_55c450_upgrade(
            1,
            0,
            10,
            &mut state,
            |_, _, _| true,
            |_, _, _| 5,
            |flag| flags.push(flag),
        );
        assert_eq!(ret, 0);
        assert_eq!(flags, vec![0]);
        assert_eq!(state.dword_5c3908, 7);
    }
}
