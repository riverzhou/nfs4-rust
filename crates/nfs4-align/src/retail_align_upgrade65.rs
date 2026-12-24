//! Round 65, group F: full control-flow model of `sub_570AC0`
//! (0x00570AC0, 2413 bytes) from `re/decompiled/all/00570AC0_sub_570AC0.c`
//! cross-checked against the original x86 instruction stream.
//!
//! The retail routine is the protocol dispatcher for the session object
//! `a1` (`v5`), the reply pointer `a2` (`v42`) and the request bytes `a3`
//! (`v43`). `a4` selects the operation. `*(a1 + 16)` is the context `v6`.
//! Registers are `__usercall`, so this module keeps the context/session
//! layouts, the record table layout and the order of observable callbacks
//! explicit; `Sub570ac0Host` is the boundary for the callees whose bodies are
//! separate functions (`sub_5572A0`, `sub_5707C0`, the vtable+0x50 dispatch,
//! the stored callbacks and `sub_5709C0`/`sub_570A40` validation).
//!
//! Only the decompiled + disassembled behaviour is asserted below; no
//! previous simplified `action`/`bswap`/`ack` helpers are reused.

#![allow(clippy::too_many_arguments)]

/// Simulated request pointer (kept deterministic for the few places where the
/// original returns `AL` of a pointer-valued expression).
pub const SUB_570AC0_REQUEST_ADDR: u32 = 0x0100_0000;
/// Simulated reply buffer pointer; `a2` itself is passed as `EDX`.
pub const SUB_570AC0_REPLY_ADDR: u32 = 0x0200_0000;
/// Address of the 120-byte local header buffer `v33`.
pub const SUB_570AC0_HEADER_ADDR: u32 = 0x0300_0000;
/// `a1` (session) / `v6` (context) addresses are only used as opaque values.
pub const SUB_570AC0_SESSION_ADDR: u32 = 0x0400_0000;
pub const SUB_570AC0_CONTEXT_ADDR: u32 = 0x0500_0000;

/// Wrapper around the x86 stores `_byteswap_ulong` loads: on a little-endian
/// host these turn network (big-endian) dwords into host dwords.
#[inline]
pub fn sub_570ac0_be32(bytes: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]]).swap_bytes()
}

#[inline]
fn le32(bytes: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
}

#[inline]
fn low8(v: u32) -> u8 {
    v as u8
}

/// One 100-byte record in `record_table + 136 + 100 * index`.
/// `record[23]` is the timestamp slot (`*(rec + 0x5c)`), `record[24]` the
/// record index. The body copies 0x5c bytes (23 dwords) into `record[0..23]`.
pub type Sub570ac0Record = [u32; 25];

/// `*(v6 + 28)` record table. Offsets are those used by the dispatcher.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub570ac0RecordTable {
    /// +4: opaque object passed as `a1` to `sub_5572A0` in `sub_5709C0`.
    pub base: u32,
    /// +8: non-zero makes opcode 0x6A return immediately (AL of table ptr).
    pub field8: u32,
    /// +12..+44: 32-byte name compared by opcode 0x77 (`strncmp_`).
    pub name12: [u8; 32],
    /// +60..+76: 16-byte name checked by opcode 0x6A before allocating.
    pub name60: [u8; 16],
    /// +76: optional callback; called as `cb(ctx, req+40, 0, new_index+1)`.
    pub callback76: Option<u32>,
    /// +80: bitmask of allocated records (`dword [table + 0x50]`).
    pub bitmask: u32,
    /// +132: record slot count (`dword [table + 0x84]`); loops use `count-1`.
    pub count: u32,
    /// Simulated address of the table; record pointers are `address + 136 +
    /// 100*i` and feed the low-byte returns of lookup_record.
    pub address: u32,
    pub records: Vec<Sub570ac0Record>,
}

impl Sub570ac0RecordTable {
    pub fn record_pointer(&self, index: u32) -> u32 {
        self.address
            .wrapping_add(136)
            .wrapping_add(index.wrapping_mul(100))
    }

    pub fn new(count: u32) -> Self {
        Self {
            base: 0,
            field8: 0,
            name12: [0; 32],
            name60: [0; 16],
            callback76: None,
            bitmask: 0,
            count,
            address: 0x0600_0000,
            records: vec![[0u32; 25]; count as usize],
        }
    }
}

/// `a1` (`v5`) session object fields touched by the dispatcher.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub570ac0Session {
    /// +0: expected token/id (`*(v5)`).
    pub id: u32,
    /// +4: state (`*(v5+4)`), set to 1 on ACK/0x64/0x70.
    pub state: u32,
    /// +8: `bswap(request[27])` from opcode 0x64.
    pub data: u32,
    /// +20: data-header callback from opcode 0x64 (calling convention holder).
    pub callback20: Option<u32>,
    /// +24: token/callback from opcodes 0x3F/0x70.
    pub callback24: Option<u32>,
    /// +28..+60: 32-byte `strncpy_` copy of request+40 from opcode 0x64.
    pub name: [u8; 32],
    /// +60..+64: request bytes 72..76.
    pub record60: [u8; 4],
    /// +64..+68: request bytes 76..80.
    pub record64: [u8; 4],
    /// +68..+80: `bswap(request[20..23])`.
    pub record68: [u32; 3],
}

impl Default for Sub570ac0Session {
    fn default() -> Self {
        Self {
            id: 0,
            state: 0,
            data: 0,
            callback20: None,
            callback24: None,
            name: [0; 32],
            record60: [0; 4],
            record64: [0; 4],
            record68: [0; 3],
        }
    }
}

/// `v6 = *(a1 + 16)`: the context object.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub570ac0Context {
    /// vtable pointer at +12; only its +0x50 and +0x40 slots are used here.
    pub vtable: u32,
    /// +16: `EAX` passed to every `[vtable + 0x50]` call.
    pub glue16: u32,
    /// +20: callback used by opcode 0x71 (`call dword [v6+0x14]`).
    pub callback20: Option<u32>,
    /// +24: callback used by opcode 0x3C (`call dword [v6+0x18]`).
    pub callback24: Option<u32>,
    /// +28: record table pointer (null when absent).
    pub record_table: Option<Sub570ac0RecordTable>,
    /// +36..+56: five dwords written by ACK(state==1); also emitted by 0x2A.
    pub fields36: [u32; 5],
    /// +56..+148: 23-dword inline record buffer used by 0x67 when id == -1.
    pub inline56: [u32; 23],
    /// The 0x6A path reads the function-local 20-byte `v34` (and, on several
    /// paths, `v36[0]`) without writing them. Those bytes are the previous
    /// contents of the stack; this field makes that input explicit for the
    /// model. Order: `v34[0..5]` then `v36[0]`.
    pub stale_header_words: [u32; 6],
    /// +168: status/timer slot (`dword [v6 + 0xA8]`).
    pub field168: u32,
    /// +172: status/timer slot (`dword [v6 + 0xAC]`).
    pub field172: u32,
    /// Snapshot of the two engine globals read by this function.
    pub global_5c5774: u32,
    pub global_5c5778: u32,
}

impl Default for Sub570ac0Context {
    fn default() -> Self {
        Self {
            vtable: 0,
            glue16: 0,
            callback20: None,
            callback24: None,
            record_table: None,
            fields36: [0; 5],
            inline56: [0; 23],
            stale_header_words: [0; 6],
            field168: 0,
            field172: 0,
            global_5c5774: 0x5774_0000,
            global_5c5778: 0x5778_0000,
        }
    }
}

/// Which of the `sub_5572A0` call sites is being validated. The original
/// passes different register payloads; the logical distinction is preserved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub570ac0ValidateSite {
    /// Top-level call from 0x2A/0x3D/0x3F/0x61/0x64/0x70/0x4B/0x62.
    TopLevel,
    /// `sub_5709C0` probing record `index` at simulated `record_ptr`.
    Record { index: u32, record_ptr: u32 },
}

/// Observable `[vtable + 0x50]` invocation. Registers are recorded verbatim:
/// `eax` is `ctx.glue16`, `edx` the reply pointer, `ebx` the tag (`0x21` /
/// `0x2A` / `0x61` / `0x70` / `0x3F` / `0x00`), `ecx` either 0 or the local
/// header pointer (its 30 dwords are in `header`, `None` when ECX is null).
/// `stack` is the pushed length argument.
#[derive(Clone, Debug, PartialEq)]
pub struct Sub570ac0EmitCall {
    pub eax: u32,
    pub ebx: u32,
    pub ecx: u32,
    pub edx: u32,
    pub stack: u32,
    pub header: Option<Vec<u32>>,
}

/// Boundary for the calls made by `sub_570AC0`. Defaults are chosen by the
/// test host; the production model only defines the call order and arguments.
pub trait Sub570ac0Host {
    /// Wrapper `sub_5572A0(ctx)` -> `[vtable+0x40]`.
    fn validate(&mut self, ctx: &mut Sub570ac0Context, site: Sub570ac0ValidateSite) -> i32;
    /// Wrapper `sub_5707C0(table, reply, arg)` used by opcodes 0x72/0x77.
    fn handle_5707c0(
        &mut self,
        table: &mut Sub570ac0RecordTable,
        reply: &mut [u8],
        arg: u32,
    ) -> i32;
    /// `[vtable + 0x50]` dispatch (the only exit for most reply paths).
    fn emit(
        &mut self,
        session: &mut Sub570ac0Session,
        context: &mut Sub570ac0Context,
        reply: &mut [u8],
        call: Sub570ac0EmitCall,
    ) -> i32;
    /// `call dword [v6 + 0x14]` (opcode 0x71).
    fn callback_ctx20(&mut self, context: &mut Sub570ac0Context) -> i32;
    /// `call dword [v6 + 0x18]` (opcode 0x3C) with `ebx = a5`.
    fn callback_ctx24(&mut self, context: &mut Sub570ac0Context, request: &[u8], a5: u32) -> i32;
    /// `call dword [v5 + 0x14]` (opcode 0x64). `ebx = popcount(raw)+1`,
    /// `edx = &session.name`, `ecx = reply`.
    fn callback_session_data(
        &mut self,
        session: &mut Sub570ac0Session,
        context: &mut Sub570ac0Context,
        reply: &mut [u8],
        arg: u32,
    ) -> i32;
    /// `call dword [v5 + 0x18]` (opcode 0x70). `ecx = (sixth == -1)`,
    /// `edx = request + 28`, `ebx = bswap(sixth) + 1`.
    fn callback_session_token(
        &mut self,
        session: &mut Sub570ac0Session,
        sixth_is_minus_one: bool,
        payload: &[u8],
        arg: u32,
    ) -> i32;
    /// `call dword [table + 0x4c]` from opcode 0x6A.
    /// Registers: `ecx = 0`, `edx = request+40`, `ebx = index + 1`.
    fn callback_table76(
        &mut self,
        table: &mut Sub570ac0RecordTable,
        request40: &mut [u8],
        arg: u32,
    ) -> i32;
}

/// Read one of the request dwords exactly like the x86 `mov` from `a3`.
fn req_u32(request: &[u8], index: usize) -> u32 {
    le32(request, index * 4)
}

/// `sub_5709C0` (0x005709C0): look up the first allocated record that also
/// validates. Returns the simulated record pointer. On success the original
/// writes `dword_5C5774` into `record[23]` (`*(rec + 0x5c)`).
fn sub_5709c0_lookup(
    ctx: &mut Sub570ac0Context,
    host: &mut impl Sub570ac0Host,
) -> Option<(usize, u32)> {
    let g5774 = ctx.global_5c5774;
    let (limit, bitmask, base_address) = {
        let table = ctx.record_table.as_ref()?;
        (table.count.wrapping_sub(1), table.bitmask, table.address)
    };
    let mut index = 0u32;
    while index < limit {
        let bit = 1u32.wrapping_shl(index % 32);
        if bitmask & bit != 0 {
            let ptr = base_address
                .wrapping_add(136)
                .wrapping_add(index.wrapping_mul(100));
            if host.validate(
                ctx,
                Sub570ac0ValidateSite::Record {
                    index,
                    record_ptr: ptr,
                },
            ) != 0
            {
                let table = ctx.record_table.as_mut()?;
                table.records[index as usize][23] = g5774;
                return Some((index as usize, ptr));
            }
        }
        index += 1;
    }
    None
}

/// `sub_570A40` (0x00570A40): allocate the first free record slot, copy 0x5c
/// bytes from `request+40`, and write `record[23] = dword_5C5774`,
/// `record[24] = index`. Returns 0 when no slot is available (as the retail
/// code does).
fn sub_570a40_allocate(ctx: &mut Sub570ac0Context, request: &[u8]) -> u32 {
    let g5774 = ctx.global_5c5774;
    let Some(table) = ctx.record_table.as_mut() else {
        return 0;
    };
    let limit = table.count.wrapping_sub(1);
    let mut index = 0u32;
    while index < limit {
        let bit = 1u32.wrapping_shl(index % 32);
        if table.bitmask & bit == 0 {
            table.bitmask |= bit;
            let record = &mut table.records[index as usize];
            let mut word = 0usize;
            while word < 23 {
                record[word] = le32(request, 40 + word * 4);
                word += 1;
            }
            record[23] = g5774;
            record[24] = index;
            return index;
        }
        index += 1;
    }
    0
}

/// Emulates `strncmp_(a, b, 32)` exactly: byte difference or zero at a NUL.
fn sub_570ac0_strncmp(a: &[u8], b: &[u8], n: usize) -> i32 {
    let mut i = 0usize;
    while i < n {
        if a[i] != b[i] {
            return a[i] as i32 - b[i] as i32;
        }
        if a[i] == 0 {
            break;
        }
        i += 1;
    }
    0
}

/// `strncpy_(dst, src, 32)` from `sub_54D020`.
fn strncpy32(dst: &mut [u8; 32], src: &[u8]) {
    let mut i = 0usize;
    while i < 32 {
        if src[i] == 0 {
            break;
        }
        dst[i] = src[i];
        i += 1;
    }
    while i < 32 {
        dst[i] = 0;
        i += 1;
    }
}

/// The complete `sub_570AC0` dispatcher. `a4` is the operation byte (`bl`),
/// `request` is `a3`, `reply` is `a2`, and `a5` is the caller stack argument
/// consumed by opcode 0x3C. Returns the `AL` value of every exit path.
pub fn sub_570ac0_upgrade(
    session: &mut Sub570ac0Session,
    context: &mut Sub570ac0Context,
    op: u8,
    request: &mut [u8],
    reply: &mut [u8],
    a5: u32,
    host: &mut impl Sub570ac0Host,
) -> u8 {
    // Prologue: `mov al, bl` then `mov ebp, [eax+0x10]`.
    let token = sub_570ac0_be32(request, 0);
    match op {
        // 0x2A: open session / lookup existing record.
        0x2A => {
            if context.record_table.is_some() {
                if let Some((_i, ptr)) = sub_5709c0_lookup(context, host) {
                    return low8(ptr);
                }
                return 0;
            }
            if context.field172 == 0 || context.field168 == 0 {
                return 0x2A;
            }
            if host.validate(context, Sub570ac0ValidateSite::TopLevel) == 0 {
                return 0;
            }
            context.field172 = context.global_5c5774;
            let mut header = vec![0u32; 5];
            header.copy_from_slice(&context.fields36);
            let call = Sub570ac0EmitCall {
                eax: context.glue16,
                ebx: 0x2A,
                ecx: 0,
                edx: SUB_570AC0_CONTEXT_ADDR.wrapping_add(36),
                stack: 0,
                header: Some(header),
            };
            return low8(host.emit(session, context, reply, call) as u32);
        }
        // 0x3C: close callback (`[v6 + 0x18]`, or AL=0x3C without one).
        0x3C => {
            if context.callback24.is_none() {
                return 0x3C;
            }
            let r = host.callback_ctx24(context, request, a5);
            return low8(r as u32);
        }
        // 0x3D: lookup record, or validate then update timer.
        0x3D => {
            if context.record_table.is_some() {
                if let Some((_i, ptr)) = sub_5709c0_lookup(context, host) {
                    return low8(ptr);
                }
                return 0;
            }
            let v = host.validate(context, Sub570ac0ValidateSite::TopLevel);
            if v == 0 {
                return 0;
            }
            if context.field168 == 0 {
                return low8(v as u32);
            }
            context.field168 = context.global_5c5778;
            return low8(context.global_5c5778);
        }
        // 0x3F (connect) and 0x70 (poll): shared validate/token path.
        0x3F | 0x70 => {
            if host.validate(context, Sub570ac0ValidateSite::TopLevel) == 0 {
                return 0;
            }
            if context.field168 != 0 {
                context.field168 = context.global_5c5778;
            }
            if session.callback24.is_none() {
                return low8(token);
            }
            if token != session.id {
                return low8(token);
            }
            let eax = if op == 0x70 {
                let sixth = sub_570ac0_be32(request, 24);
                let r = host.callback_session_token(
                    session,
                    sixth == 0xFFFF_FFFF,
                    &request[28..],
                    sixth.wrapping_add(1),
                );
                if r == 0 {
                    session.callback24 = None;
                }
                r as u32
            } else {
                token
            };
            session.id = 0;
            session.state = 1;
            low8(eax)
        }
        // 0x4B / 0x62: reset/close session state.
        0x4B | 0x62 => {
            if context.record_table.is_none() {
                context.field172 = 0;
                context.field168 = 0;
                return op;
            }
            let Some((index, _ptr)) = sub_5709c0_lookup(context, host) else {
                return 0;
            };
            let table = context.record_table.as_mut().expect("checked above");
            let bit = 1u32.wrapping_shl((index as u32) % 32);
            table.bitmask &= !bit;
            table.records[index][23] = 0;
            low8(!bit)
        }
        // 0x61: ACK; copies five request dwords into the context.
        0x61 => {
            if host.validate(context, Sub570ac0ValidateSite::TopLevel) == 0 {
                return 0;
            }
            if token != session.id {
                return low8(token);
            }
            let state = sub_570ac0_be32(request, 24);
            session.state = state;
            session.id = 0;
            if state != 1 {
                return low8(state);
            }
            let mut i = 0usize;
            while i < 5 {
                context.fields36[i] = req_u32(request, 1 + i);
                i += 1;
            }
            context.field172 = context.global_5c5774;
            context.field168 = context.global_5c5778;
            low8(context.global_5c5778)
        }
        // 0x64: data header; fills the session metadata and invokes cb+0x14.
        0x64 => {
            let v7 = sub_570ac0_be32(request, 0);
            let first = v7 == 0 && session.id == 0 && session.callback20.is_some();
            let second = if first {
                false
            } else if session.callback20.is_some() {
                false
            } else if session.id != 0 && v7 == session.id {
                host.validate(context, Sub570ac0ValidateSite::TopLevel) != 0
            } else {
                false
            };
            if !first && !second {
                return 0;
            }
            if context.field168 != 0 && session.callback20.is_none() {
                context.field168 = context.global_5c5778;
            }
            session.record60 = [request[0x48], request[0x49], request[0x4a], request[0x4b]];
            session.record64 = [request[0x4c], request[0x4d], request[0x4e], request[0x4f]];
            session.record68[0] = sub_570ac0_be32(request, 0x50);
            session.record68[1] = sub_570ac0_be32(request, 0x54);
            session.record68[2] = sub_570ac0_be32(request, 0x58);
            let mut name = [0u8; 32];
            strncpy32(&mut name, &request[40..]);
            session.name = name;
            let data = sub_570ac0_be32(request, 0x6c);
            session.state = 1;
            session.data = data;
            match session.callback20 {
                None => low8(data),
                Some(_) => {
                    let raw = le32(request, 0x6c);
                    let arg = raw.count_ones().wrapping_add(1);
                    let r = host.callback_session_data(session, context, reply, arg);
                    if r == 0 {
                        session.callback20 = None;
                        return 0;
                    }
                    low8(r as u32)
                }
            }
        }
        // 0x67: build a 120-byte (or 28-byte) record reply header.
        0x67 => {
            let req_addr = SUB_570AC0_REQUEST_ADDR;
            let Some(table) = context.record_table.as_ref() else {
                return low8(req_addr.wrapping_add(24));
            };
            let mut header = vec![0u32; 30];
            header[0] = req_u32(request, 0);
            let mut w = 0usize;
            while w < 5 {
                header[1 + w] = req_u32(request, 1 + w);
                w += 1;
            }
            header[6] = req_u32(request, 6);
            let id = sub_570ac0_be32(request, 24);
            let (len, tag) = if id == 0xFFFF_FFFF {
                for (k, v) in context.inline56.iter().enumerate() {
                    header[7 + k] = *v;
                }
                (120u32, 0x70u32)
            } else {
                let bit = 1u32.wrapping_shl(id % 32);
                if table.bitmask & bit == 0 {
                    (28u32, 0x3Fu32)
                } else {
                    if let Some(record) = table.records.get(id as usize) {
                        header[7..30].copy_from_slice(&record[..23]);
                    }
                    (120u32, 0x70u32)
                }
            };
            let call = Sub570ac0EmitCall {
                eax: context.glue16,
                ebx: tag,
                ecx: SUB_570AC0_HEADER_ADDR,
                edx: SUB_570AC0_REPLY_ADDR,
                stack: len,
                header: Some(if len == 28 {
                    header[..7].to_vec()
                } else {
                    header
                }),
            };
            low8(host.emit(session, context, reply, call) as u32)
        }
        // 0x6A: list/allocate record.
        0x6A => {
            let Some(table) = context.record_table.as_mut() else {
                return low8(SUB_570AC0_REQUEST_ADDR.wrapping_add(24));
            };
            if table.field8 != 0 {
                return low8(table.address);
            }
            // v33 = request[0], v34[0..5] = stale stack, v35 and v36[0]
            // are populated per branch below (0x570fa3..0x570fac shows that
            // only [esp] and [esp+0x18] are initialised; v34 is not written
            // on the 0x6A path because the 0x67 block at 0x570eab is skipped
            // by the `ja 0x570f6d` at 0x570e9b).
            let mut header = vec![0u32; 8];
            header[0] = req_u32(request, 0);
            header[1..6].copy_from_slice(&context.stale_header_words[..5]);
            header[7] = context.stale_header_words[5];
            header[6] = 0;
            let found = sub_5709c0_lookup(context, host);
            let mut tag = 0x61u32;
            let mut len = 32u32;
            if let Some((index, _ptr)) = found {
                header[6] = 0x0100_0000;
                header[7] = (index as u32).swap_bytes();
            } else {
                let table = context.record_table.as_mut().expect("table exists");
                let pop = table.bitmask.count_ones();
                if pop >= table.count.wrapping_sub(1) {
                    header[6] = 0xFEFF_FFFF;
                } else if table.name60[0] == 0
                    || sub_570ac0_strncmp(&table.name60, &request[24..40], 16) == 0
                {
                    let allocated = sub_570a40_allocate(context, request);
                    // Copy five reply dwords into request+40 (movsd x5).
                    let mut q = 0usize;
                    while q < 5 {
                        let v = le32(reply, q * 4);
                        request[40 + q * 4..44 + q * 4].copy_from_slice(&v.to_le_bytes());
                        q += 1;
                    }
                    let table = context.record_table.as_mut().expect("table exists");
                    if table.callback76.is_some() {
                        let r = {
                            let r = host.callback_table76(
                                table,
                                &mut request[40..],
                                allocated.wrapping_add(1),
                            );
                            r
                        };
                        if r == 0 {
                            let table = context.record_table.as_mut().expect("table exists");
                            table.bitmask &= !(1u32.wrapping_shl(allocated % 32));
                            header[6] = 0xFDFF_FFFF;
                        } else {
                            header[6] = 0x0100_0000;
                            header[7] = allocated.swap_bytes();
                            header[1..6].copy_from_slice(&[
                                req_u32(request, 1),
                                req_u32(request, 2),
                                req_u32(request, 3),
                                req_u32(request, 4),
                                req_u32(request, 5),
                            ]);
                        }
                    } else {
                        header[6] = 0x0100_0000;
                        header[7] = allocated.swap_bytes();
                        // Shared success block at 0x5712f3..0x57131e:
                        // sub_548660(request+4, &v34, 0x14) refreshes v34.
                        header[1..6].copy_from_slice(&[
                            req_u32(request, 1),
                            req_u32(request, 2),
                            req_u32(request, 3),
                            req_u32(request, 4),
                            req_u32(request, 5),
                        ]);
                    }
                } else {
                    header[6] = 0xFFFF_FFFF;
                }
            }
            let _ = (&mut tag, &mut len);
            let call = Sub570ac0EmitCall {
                eax: context.glue16,
                ebx: tag,
                ecx: SUB_570AC0_HEADER_ADDR,
                edx: SUB_570AC0_REPLY_ADDR,
                stack: len,
                header: Some(header),
            };
            low8(host.emit(session, context, reply, call) as u32)
        }
        // 0x71: poll callback [v6+0x14]; if it returns 0 emit empty 0x21.
        0x71 => {
            if context.callback20.is_none() {
                return 0x71;
            }
            let r = host.callback_ctx20(context);
            if r != 0 {
                return low8(r as u32);
            }
            let call = Sub570ac0EmitCall {
                eax: context.glue16,
                ebx: 0x21,
                ecx: 0,
                edx: SUB_570AC0_REPLY_ADDR,
                stack: 0,
                header: None,
            };
            low8(host.emit(session, context, reply, call) as u32)
        }
        // 0x72: record operation with bswap(request[0]).
        0x72 => {
            let Some(table) = context.record_table.as_mut() else {
                return 0x72;
            };
            let r = host.handle_5707c0(table, reply, token);
            low8(r as u32)
        }
        // 0x77: compare 32-byte record name, then record operation with 0.
        0x77 => {
            let Some(table) = context.record_table.as_mut() else {
                return 0x77;
            };
            let cmp = sub_570ac0_strncmp(&table.name12, &request[..32], 32);
            if cmp != 0 {
                return low8(cmp as u32);
            }
            let r = host.handle_5707c0(table, reply, 0);
            low8(r as u32)
        }
        _ => op,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct RecordingHost {
        validate_results: std::collections::VecDeque<i32>,
        validate_sites: Vec<Sub570ac0ValidateSite>,
        validate_default: i32,
        emit_results: std::collections::VecDeque<i32>,
        emit_default: i32,
        emits: Vec<Sub570ac0EmitCall>,
        handle72_results: std::collections::VecDeque<i32>,
        handle72_calls: Vec<(u32, u32)>,
        cb_ctx20_results: std::collections::VecDeque<i32>,
        ctx20_calls: usize,
        cb_ctx24_result: i32,
        ctx24_calls: Vec<(Vec<u8>, u32)>,
        cb_data_result: i32,
        data_calls: Vec<(u32, Vec<u8>)>,
        cb_token_result: i32,
        token_calls: Vec<(bool, u32, u32)>,
        cb_table76_result: i32,
        table76_calls: Vec<(u32, u32)>,
    }

    impl Sub570ac0Host for RecordingHost {
        fn validate(&mut self, _ctx: &mut Sub570ac0Context, site: Sub570ac0ValidateSite) -> i32 {
            self.validate_sites.push(site);
            self.validate_results
                .pop_front()
                .unwrap_or(self.validate_default)
        }
        fn handle_5707c0(
            &mut self,
            _table: &mut Sub570ac0RecordTable,
            _reply: &mut [u8],
            arg: u32,
        ) -> i32 {
            self.handle72_calls.push((arg, 0));
            self.handle72_results.pop_front().unwrap_or(1)
        }
        fn emit(
            &mut self,
            _session: &mut Sub570ac0Session,
            _context: &mut Sub570ac0Context,
            _reply: &mut [u8],
            call: Sub570ac0EmitCall,
        ) -> i32 {
            let r = self.emit_results.pop_front().unwrap_or(self.emit_default);
            self.emits.push(call);
            r
        }
        fn callback_ctx20(&mut self, _context: &mut Sub570ac0Context) -> i32 {
            self.ctx20_calls += 1;
            self.cb_ctx20_results.pop_front().unwrap_or(0)
        }
        fn callback_ctx24(
            &mut self,
            _context: &mut Sub570ac0Context,
            request: &[u8],
            a5: u32,
        ) -> i32 {
            self.ctx24_calls.push((request[..8].to_vec(), a5));
            self.cb_ctx24_result
        }
        fn callback_session_data(
            &mut self,
            _session: &mut Sub570ac0Session,
            _context: &mut Sub570ac0Context,
            _reply: &mut [u8],
            arg: u32,
        ) -> i32 {
            self.data_calls.push((arg, Vec::new()));
            self.cb_data_result
        }
        fn callback_session_token(
            &mut self,
            _session: &mut Sub570ac0Session,
            sixth_is_minus_one: bool,
            payload: &[u8],
            arg: u32,
        ) -> i32 {
            self.token_calls
                .push((sixth_is_minus_one, payload[0] as u32, arg));
            self.cb_token_result
        }
        fn callback_table76(
            &mut self,
            _table: &mut Sub570ac0RecordTable,
            _request40: &mut [u8],
            arg: u32,
        ) -> i32 {
            self.table76_calls.push((arg, 0));
            self.cb_table76_result
        }
    }

    fn request() -> Vec<u8> {
        // Deterministic bytes; network dwords read through bswap.
        let mut r = vec![0u8; 256];
        for (i, b) in r.iter_mut().enumerate() {
            *b = (i as u8).wrapping_mul(7).wrapping_add(3);
        }
        r
    }

    fn run(
        ctx: &mut Sub570ac0Context,
        session: &mut Sub570ac0Session,
        op: u8,
        req: &mut [u8],
        host: &mut RecordingHost,
    ) -> u8 {
        let mut reply = vec![0u8; 128];
        sub_570ac0_upgrade(session, ctx, op, req, &mut reply, 0x1234_5678, host)
    }

    #[test]
    fn sub_570ac0_upgrade_opcode_2a_3d_4b_62_record_paths() {
        let mut s = Sub570ac0Session::default();
        let mut c = Sub570ac0Context::default();
        let mut h = RecordingHost::default();
        let mut r = request();

        // No table, field172 == 0 -> AL = opcode.
        assert_eq!(run(&mut c, &mut s, 0x2A, &mut r, &mut h), 0x2A);
        // 0x3D without a table validates; a zero validate result returns 0.
        assert_eq!(run(&mut c, &mut s, 0x3D, &mut r, &mut h), 0);
        h.validate_default = 1;
        assert_eq!(run(&mut c, &mut s, 0x3D, &mut r, &mut h), 1);
        c.field168 = 7;
        assert_eq!(
            run(&mut c, &mut s, 0x3D, &mut r, &mut h),
            low8(c.global_5c5778)
        );
        assert_eq!(c.field168, c.global_5c5778);
        c.field168 = 0;
        h.validate_default = 0;
        // 0x62 with no table clears both timer slots and returns AL=0x62.
        c.field168 = 9;
        c.field172 = 8;
        assert_eq!(run(&mut c, &mut s, 0x62, &mut r, &mut h), 0x62);
        assert_eq!((c.field168, c.field172), (0, 0));
        c.field168 = 9;
        c.field172 = 8;
        assert_eq!(run(&mut c, &mut s, 0x4B, &mut r, &mut h), 0x4B);
        assert_eq!((c.field168, c.field172), (0, 0));

        // 0x3D with table and no allocated record returns 0 without validating.
        c.record_table = Some(Sub570ac0RecordTable::new(3));
        h.validate_sites.clear();
        assert_eq!(run(&mut c, &mut s, 0x3D, &mut r, &mut h), 0);
        assert!(h.validate_sites.is_empty());
        assert_eq!(run(&mut c, &mut s, 0x2A, &mut r, &mut h), 0);

        // Allocated record + validating callback -> record pointer low byte.
        let t = c.record_table.as_mut().unwrap();
        t.bitmask = 1;
        t.records[0][23] = 0;
        h.validate_default = 1;
        let ptr = t.record_pointer(0);
        assert_eq!(run(&mut c, &mut s, 0x3D, &mut r, &mut h), low8(ptr));
        assert_eq!(
            c.record_table.as_ref().unwrap().records[0][23],
            c.global_5c5774
        );
        assert_eq!(
            h.validate_sites.last().copied(),
            Some(Sub570ac0ValidateSite::Record {
                index: 0,
                record_ptr: ptr
            })
        );

        // 0x4B clears the found record bit and returns low8(!(1<<index)).
        h.validate_default = 1;
        assert_eq!(run(&mut c, &mut s, 0x4B, &mut r, &mut h), low8(!1u32));
        assert_eq!(c.record_table.as_ref().unwrap().bitmask, 0);
        assert_eq!(c.record_table.as_ref().unwrap().records[0][23], 0);

        // 0x62 with table but lookup returning none -> 0.
        h.validate_default = 0;
        assert_eq!(run(&mut c, &mut s, 0x62, &mut r, &mut h), 0);

        // 0x2A without table but both timer slots and validate==1 -> emit.
        let mut c = Sub570ac0Context::default();
        let mut s = Sub570ac0Session::default();
        c.field168 = 3;
        c.field172 = 4;
        c.fields36 = [11, 22, 33, 44, 55];
        h.validate_default = 1;
        h.emit_results.push_back(0x7A);
        assert_eq!(run(&mut c, &mut s, 0x2A, &mut r, &mut h), 0x7A);
        assert_eq!(c.field172, c.global_5c5774);
        let e = h.emits.last().unwrap();
        assert_eq!((e.eax, e.ebx, e.ecx, e.stack), (c.glue16, 0x2A, 0, 0));
        assert_eq!(e.header.as_deref(), Some(&[11u32, 22, 33, 44, 55][..]));
        // validate==0 -> AL=0 and no emit.
        let n = h.emits.len();
        h.validate_default = 0;
        c.field168 = 3;
        c.field172 = 4;
        assert_eq!(run(&mut c, &mut s, 0x2A, &mut r, &mut h), 0);
        assert_eq!(h.emits.len(), n);
    }

    #[test]
    fn sub_570ac0_upgrade_3f_70_token_callback_and_state() {
        let mut c = Sub570ac0Context::default();
        let mut s = Sub570ac0Session::default();
        let mut h = RecordingHost::default();
        let mut r = request();
        let token = sub_570ac0_be32(&r, 0);

        h.validate_default = 1;
        s.id = token;
        s.callback24 = Some(0);
        c.field168 = 5;
        // 0x3F: clears id, state=1, returns token; timer updated.
        assert_eq!(run(&mut c, &mut s, 0x3F, &mut r, &mut h), low8(token));
        assert_eq!((s.id, s.state, c.field168), (0, 1, c.global_5c5778));
        assert_eq!(h.token_calls.len(), 0);

        // 0x3F without callback returns token and does not touch state.
        s.id = token;
        s.state = 0;
        s.callback24 = None;
        assert_eq!(run(&mut c, &mut s, 0x3F, &mut r, &mut h), low8(token));
        assert_eq!((s.id, s.state), (token, 0));

        // Wrong token -> token returned, id/state unchanged.
        s.callback24 = Some(0);
        s.id = token ^ 1;
        assert_eq!(run(&mut c, &mut s, 0x3F, &mut r, &mut h), low8(token));
        assert_eq!((s.id, s.state), (token ^ 1, 0));

        // 0x70: callback gets (sixth==-1, request+28, bswap(sixth)+1);
        // non-zero return leaves callback installed and clears id.
        s.id = token;
        s.state = 0;
        let sixth = sub_570ac0_be32(&r, 24);
        h.cb_token_result = 0x55;
        assert_eq!(run(&mut c, &mut s, 0x70, &mut r, &mut h), 0x55);
        assert_eq!((s.id, s.state), (0, 1));
        assert_eq!(
            h.token_calls.last().copied(),
            Some((sixth == 0xFFFF_FFFF, r[28] as u32, sixth.wrapping_add(1)))
        );
        assert_eq!(s.callback24, Some(0));

        // 0x70 returning 0 clears the callback and returns 0.
        s.id = token;
        s.callback24 = Some(0);
        h.cb_token_result = 0;
        assert_eq!(run(&mut c, &mut s, 0x70, &mut r, &mut h), 0);
        assert_eq!(s.callback24, None);
        assert_eq!((s.id, s.state), (0, 1));

        // validate==0 -> 0 and no callback.
        h.validate_default = 0;
        let n = h.token_calls.len();
        s.id = token;
        s.callback24 = Some(0);
        assert_eq!(run(&mut c, &mut s, 0x70, &mut r, &mut h), 0);
        assert_eq!(h.token_calls.len(), n);
    }

    #[test]
    fn sub_570ac0_upgrade_61_ack_copies_fields_and_returns_state() {
        let mut c = Sub570ac0Context::default();
        let mut s = Sub570ac0Session::default();
        let mut h = RecordingHost::default();
        let mut r = request();
        let token = sub_570ac0_be32(&r, 0);

        // validate 0 -> 0.
        h.validate_default = 0;
        assert_eq!(run(&mut c, &mut s, 0x61, &mut r, &mut h), 0);

        // Token mismatch -> low8(token), state untouched.
        h.validate_default = 1;
        s.id = token ^ 0x10;
        s.state = 7;
        assert_eq!(run(&mut c, &mut s, 0x61, &mut r, &mut h), low8(token));
        assert_eq!(s.state, 7);

        // state != 1: stores state, clears id, returns state.
        s.id = token;
        s.state = 0;
        let mut r2 = request();
        r2[24..28].copy_from_slice(&0x0000_0002u32.to_be_bytes());
        assert_eq!(run(&mut c, &mut s, 0x61, &mut r2, &mut h), 2);
        assert_eq!((s.id, s.state), (0, 2));
        assert_eq!(c.fields36, [0; 5]);

        // state == 1: copies request dwords 1..5, sets both timers,
        // returns low8(global_5c5778).
        s.id = token;
        s.state = 0;
        let mut r3 = request();
        r3[24..28].copy_from_slice(&1u32.to_be_bytes());
        c.field168 = 0xAA;
        c.field172 = 0xBB;
        assert_eq!(
            run(&mut c, &mut s, 0x61, &mut r3, &mut h),
            low8(c.global_5c5778)
        );
        assert_eq!(s.state, 1);
        assert_eq!(s.id, 0);
        for i in 0..5 {
            assert_eq!(c.fields36[i], req_u32(&r3, 1 + i));
        }
        assert_eq!((c.field172, c.field168), (c.global_5c5774, c.global_5c5778));
    }

    #[test]
    fn sub_570ac0_upgrade_64_data_header_and_callback() {
        let mut c = Sub570ac0Context::default();
        let mut s = Sub570ac0Session::default();
        let mut h = RecordingHost::default();
        let mut r = request();
        let token = sub_570ac0_be32(&r, 0);

        // Empty session, no callback: v7 must be 0, id 0, callback present.
        assert_eq!(run(&mut c, &mut s, 0x64, &mut r, &mut h), 0);
        // Make bswap(request[0]) == 0.
        let mut r0 = r.clone();
        r0[0..4].copy_from_slice(&[0, 0, 0, 0]);
        s.callback20 = Some(0);
        c.field168 = 5;
        h.cb_data_result = 0x33;
        assert_eq!(run(&mut c, &mut s, 0x64, &mut r0, &mut h), 0x33);
        assert_eq!(s.state, 1);
        assert_eq!(s.data, sub_570ac0_be32(&r0, 0x6c));
        assert_eq!(&s.record60, &r0[0x48..0x4c]);
        assert_eq!(&s.record64, &r0[0x4c..0x50]);
        assert_eq!(s.record68[0], sub_570ac0_be32(&r0, 0x50));
        assert_eq!(s.record68[1], sub_570ac0_be32(&r0, 0x54));
        assert_eq!(s.record68[2], sub_570ac0_be32(&r0, 0x58));
        assert_eq!(&s.name[..], &r0[40..72]);
        // Callback present: the timer slot is not rewritten.
        assert_eq!(c.field168, 5);
        let raw = le32(&r0, 0x6c);
        assert_eq!(h.data_calls.last().unwrap().0, raw.count_ones() + 1);

        // Callback returning 0 clears callback20 and returns 0.
        s.callback20 = Some(0);
        h.cb_data_result = 0;
        let mut r1 = r.clone();
        r1[0..4].copy_from_slice(&[0, 0, 0, 0]);
        assert_eq!(run(&mut c, &mut s, 0x64, &mut r1, &mut h), 0);
        assert_eq!(s.callback20, None);

        // No callback: second branch needs id != 0, v7 == id and validate!=0;
        // then it returns low8(data) and fills the metadata.
        let mut r2 = r.clone();
        s.callback20 = None;
        s.id = token;
        c.field168 = 5;
        h.validate_default = 1;
        assert_eq!(
            run(&mut c, &mut s, 0x64, &mut r2, &mut h),
            low8(sub_570ac0_be32(&r2, 0x6c))
        );
        assert_eq!(c.field168, c.global_5c5778);

        // Second branch: callback absent, id != 0, token matches, validate.
        s.callback20 = None;
        s.id = token;
        c.field168 = 0x42;
        h.validate_default = 1;
        let mut r3 = r.clone();
        assert_eq!(
            run(&mut c, &mut s, 0x64, &mut r3, &mut h),
            low8(sub_570ac0_be32(&r3, 0x6c))
        );
        assert_eq!(c.field168, c.global_5c5778);

        // v7!=0 with id==v7 but callback present -> no second branch, returns 0.
        s.callback20 = Some(0);
        s.id = token;
        let n = h.data_calls.len();
        assert_eq!(run(&mut c, &mut s, 0x64, &mut r3, &mut h), 0);
        assert_eq!(h.data_calls.len(), n);
    }

    #[test]
    fn sub_570ac0_upgrade_67_builds_120_or_28_byte_headers() {
        let mut c = Sub570ac0Context::default();
        let mut s = Sub570ac0Session::default();
        let mut h = RecordingHost::default();
        let mut r = request();

        // No table -> low8(request address + 24).
        assert_eq!(
            run(&mut c, &mut s, 0x67, &mut r, &mut h),
            low8(SUB_570AC0_REQUEST_ADDR + 24)
        );

        let mut t = Sub570ac0RecordTable::new(3);
        t.bitmask = 0b101;
        for i in 0..3 {
            for k in 0..25 {
                t.records[i][k] = (i as u32 + 1) * 100 + k as u32;
            }
        }
        c.record_table = Some(t);
        c.inline56 = [7u32; 23];
        h.emit_default = 0x99;

        // id == -1 -> inline56, 120 bytes, tag 0x70.
        let mut r1 = r.clone();
        r1[24..28].copy_from_slice(&0xFFFF_FFFFu32.to_be_bytes());
        assert_eq!(run(&mut c, &mut s, 0x67, &mut r1, &mut h), 0x99);
        let e = h.emits.last().unwrap();
        assert_eq!(
            (e.ebx, e.ecx, e.edx, e.stack),
            (0x70, SUB_570AC0_HEADER_ADDR, SUB_570AC0_REPLY_ADDR, 120)
        );
        let hd = e.header.as_ref().unwrap();
        assert_eq!(hd.len(), 30);
        assert_eq!(hd[0], le32(&r1, 0));
        assert_eq!(
            &hd[1..6],
            &[
                le32(&r1, 4),
                le32(&r1, 8),
                le32(&r1, 12),
                le32(&r1, 16),
                le32(&r1, 20)
            ]
        );
        assert_eq!(hd[6], le32(&r1, 24));
        assert_eq!(&hd[7..30], &[7u32; 23]);

        // id = 2 (bit set) -> record[2], 120 bytes.
        let mut r2 = r.clone();
        r2[24..28].copy_from_slice(&2u32.to_be_bytes());
        assert_eq!(run(&mut c, &mut s, 0x67, &mut r2, &mut h), 0x99);
        let e = h.emits.last().unwrap();
        assert_eq!((e.ebx, e.stack), (0x70, 120));
        let hd = e.header.as_ref().unwrap();
        assert_eq!(
            &hd[7..30],
            &c.record_table.as_ref().unwrap().records[2][..23]
        );

        // id = 1 (bit clear) -> 28 bytes, tag 0x3F, only the 7 header words.
        let mut r3 = r.clone();
        r3[24..28].copy_from_slice(&1u32.to_be_bytes());
        assert_eq!(run(&mut c, &mut s, 0x67, &mut r3, &mut h), 0x99);
        let e = h.emits.last().unwrap();
        assert_eq!((e.ebx, e.stack), (0x3F, 28));
        assert_eq!(e.header.as_ref().unwrap().len(), 7);
    }

    #[test]
    fn sub_570ac0_upgrade_6a_lookup_allocate_and_callback() {
        let mut c = Sub570ac0Context::default();
        let mut s = Sub570ac0Session::default();
        let mut h = RecordingHost::default();
        let mut r = request();

        // No table -> AL = low8(request+24).
        assert_eq!(
            run(&mut c, &mut s, 0x6A, &mut r, &mut h),
            low8(SUB_570AC0_REQUEST_ADDR + 24)
        );

        let mut t = Sub570ac0RecordTable::new(4);
        t.field8 = 1;
        let addr = t.address;
        c.record_table = Some(t);
        // field8 != 0 -> low8(table address), no emit.
        assert_eq!(run(&mut c, &mut s, 0x6A, &mut r, &mut h), low8(addr));
        assert!(h.emits.is_empty());

        // field8 == 0, a valid allocated record -> 32-byte header: tag 0x61,
        // w[6]=0x01000000, w[7]=bswap(index).
        c.record_table.as_mut().unwrap().field8 = 0;
        c.stale_header_words = [0xD1, 0xD2, 0xD3, 0xD4, 0xD5, 0xD6];
        {
            let t = c.record_table.as_mut().unwrap();
            t.bitmask = 0b10;
            for k in 0..23 {
                t.records[1][k] = 0xA000 + k as u32;
            }
        }
        h.validate_default = 1;
        h.emit_default = 0x44;
        assert_eq!(run(&mut c, &mut s, 0x6A, &mut r, &mut h), 0x44);
        let e = h.emits.last().unwrap();
        assert_eq!((e.ebx, e.ecx, e.stack), (0x61, SUB_570AC0_HEADER_ADDR, 32));
        let hd = e.header.as_ref().unwrap();
        assert_eq!(&hd[1..6], &[0xD1u32, 0xD2, 0xD3, 0xD4, 0xD5]);
        assert_eq!(hd[6], 0x0100_0000);
        assert_eq!(hd[7], 1u32.swap_bytes());
        assert_eq!(
            c.record_table.as_ref().unwrap().records[1][23],
            c.global_5c5774
        );

        // No free record (popcount == count-1) -> header[6] = 0xFEFFFFFF.
        c.record_table.as_mut().unwrap().bitmask = 0b111;
        h.validate_default = 0;
        c.stale_header_words = [0xD1, 0xD2, 0xD3, 0xD4, 0xD5, 0xD6];
        assert_eq!(run(&mut c, &mut s, 0x6A, &mut r, &mut h), 0x44);
        let hd = h.emits.last().unwrap().header.as_ref().unwrap();
        assert_eq!(hd[6], 0xFEFF_FFFF);
        // The full-slot branch does not write v36[0] either.
        assert_eq!(hd[7], 0xD6);
        assert_eq!(&hd[1..6], &[0xD1u32, 0xD2, 0xD3, 0xD4, 0xD5]);

        // Free slot and matching name: allocate, copy reply 5 dwords into
        // request+40, callback76 gets (new_index+1) and success sets header.
        let mut c2 = Sub570ac0Context::default();
        c2.record_table = Some(Sub570ac0RecordTable::new(4));
        c2.stale_header_words = [0xE1, 0xE2, 0xE3, 0xE4, 0xE5, 0xE6];
        let t = c2.record_table.as_mut().unwrap();
        t.bitmask = 0b001;
        t.name60 = [0u8; 16];
        c2.record_table.as_mut().unwrap().callback76 = Some(0);
        let mut r2 = request();
        let orig_r2 = r2.clone();
        let mut reply = vec![0u8; 128];
        for i in 0..5 {
            reply[i * 4..i * 4 + 4].copy_from_slice(&(0x1111_0000u32 + i as u32).to_le_bytes());
        }
        let mut h2 = RecordingHost::default();
        h2.emit_default = 0x77;
        h2.cb_table76_result = 1;
        let ret = sub_570ac0_upgrade(&mut s, &mut c2, 0x6A, &mut r2, &mut reply, 0, &mut h2);
        assert_eq!(ret, 0x77);
        assert_eq!(h2.table76_calls, vec![(2, 0)]); // index 1 -> ebx = 2
        let rec = &c2.record_table.as_ref().unwrap().records[1];
        assert_eq!(rec[24], 1);
        for k in 0..5 {
            // sub_570A40 copied the pre-overwrite request+40 into the record;
            // the reply dwords are then written into request+40..60.
            assert_eq!(rec[k], le32(&orig_r2, 40 + k * 4));
            assert_eq!(le32(&r2, 40 + k * 4), le32(&reply, k * 4));
        }
        let hd = h2.emits.last().unwrap().header.as_ref().unwrap();
        // Allocation success copies request+4..24 over v34 (0x571310).
        assert_eq!(
            &hd[1..6],
            &[
                req_u32(&r2, 1),
                req_u32(&r2, 2),
                req_u32(&r2, 3),
                req_u32(&r2, 4),
                req_u32(&r2, 5)
            ]
        );
        assert_eq!(hd[6], 0x0100_0000);
        assert_eq!(hd[7], 1u32.swap_bytes());
        assert_eq!(c2.record_table.as_ref().unwrap().bitmask & 0b10, 0b10);

        // callback76 returning 0 clears the newly allocated bit and uses
        // header[6] = 0xFDFFFFFF.
        let mut c3 = Sub570ac0Context::default();
        c3.record_table = Some(Sub570ac0RecordTable::new(4));
        c3.stale_header_words = [0xF1, 0xF2, 0xF3, 0xF4, 0xF5, 0xF6];
        c3.record_table.as_mut().unwrap().callback76 = Some(0);
        let mut h3 = RecordingHost::default();
        h3.emit_default = 0x78;
        h3.cb_table76_result = 0;
        let mut r3 = request();
        let ret = sub_570ac0_upgrade(&mut s, &mut c3, 0x6A, &mut r3, &mut reply, 0, &mut h3);
        assert_eq!(ret, 0x78);
        assert_eq!(c3.record_table.as_ref().unwrap().bitmask & 1, 0);
        let hd = h3.emits.last().unwrap().header.as_ref().unwrap();
        assert_eq!(hd[6], 0xFDFF_FFFF);
        assert_eq!(hd[7], 0xF6);
        assert_eq!(&hd[1..6], &[0xF1u32, 0xF2, 0xF3, 0xF4, 0xF5]);

        // Name mismatch -> header[6] = 0xFFFFFFFF, no allocation callback.
        let mut c4 = Sub570ac0Context::default();
        c4.stale_header_words = [0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0xA6];
        let mut t = Sub570ac0RecordTable::new(4);
        t.name60 = [0x41; 16];
        c4.record_table = Some(t);
        let mut h4 = RecordingHost::default();
        h4.emit_default = 0x79;
        let mut r4 = request();
        let ret = sub_570ac0_upgrade(
            &mut s,
            &mut c4,
            0x6A,
            &mut r4,
            &mut vec![0u8; 128],
            0,
            &mut h4,
        );
        assert_eq!(ret, 0x79);
        let hd = h4.emits.last().unwrap().header.as_ref().unwrap();
        assert_eq!(hd[6], 0xFFFF_FFFF);
        assert_eq!(hd[7], 0xA6);
        assert_eq!(&hd[1..6], &[0xA1u32, 0xA2, 0xA3, 0xA4, 0xA5]);
        assert!(h4.table76_calls.is_empty());
    }

    #[test]
    fn sub_570ac0_upgrade_71_72_77_3c_and_unknown() {
        let mut c = Sub570ac0Context::default();
        let mut s = Sub570ac0Session::default();
        let mut h = RecordingHost::default();
        let mut r = request();
        let token = sub_570ac0_be32(&r, 0);

        // 0x71 with no callback -> 0x71; with callback returning 5 -> 5;
        // returning 0 -> emit tag 0x21, len 0.
        assert_eq!(run(&mut c, &mut s, 0x71, &mut r, &mut h), 0x71);
        c.callback20 = Some(0);
        h.cb_ctx20_results.push_back(5);
        assert_eq!(run(&mut c, &mut s, 0x71, &mut r, &mut h), 5);
        h.cb_ctx20_results.push_back(0);
        h.emit_default = 0x66;
        assert_eq!(run(&mut c, &mut s, 0x71, &mut r, &mut h), 0x66);
        let e = h.emits.last().unwrap();
        assert_eq!(
            (e.ebx, e.ecx, e.edx, e.stack),
            (0x21, 0, SUB_570AC0_REPLY_ADDR, 0)
        );

        // 0x3C without callback -> 0x3C; with callback -> result and (req,a5).
        assert_eq!(run(&mut c, &mut s, 0x3C, &mut r, &mut h), 0x3C);
        c.callback24 = Some(0);
        h.cb_ctx24_result = 0x12;
        assert_eq!(run(&mut c, &mut s, 0x3C, &mut r, &mut h), 0x12);
        assert_eq!(h.ctx24_calls.last().unwrap().1, 0x1234_5678);
        assert_eq!(h.ctx24_calls.last().unwrap().0, r[..8].to_vec());

        // 0x72 with a table calls sub_5707C0 with bswap(request[0]).
        let mut t = Sub570ac0RecordTable::new(2);
        t.name12 = [0x41; 32];
        let taddr = t.address;
        c.record_table = Some(t);
        h.handle72_results.push_back(0xAB);
        assert_eq!(run(&mut c, &mut s, 0x72, &mut r, &mut h), 0xAB);
        assert_eq!(h.handle72_calls.last().unwrap().0, token);

        // 0x77 compares name12 (32) with request: mismatch returns diff.
        let mut r2 = r.clone();
        r2[0] = 0x42;
        // strncmp_ returns (u8)a - (u8)b = 0x41 - 0x42 = -1 -> AL = 0xFF.
        let expected = 0x41i32 - 0x42i32;
        assert_eq!(
            run(&mut c, &mut s, 0x77, &mut r2, &mut h),
            low8(expected as u32)
        );
        // Matching 32 bytes -> handle_5707C0 with arg 0.
        let mut rmatch = vec![0x41u8; 256];
        h.handle72_results.push_back(0xCD);
        assert_eq!(run(&mut c, &mut s, 0x77, &mut rmatch, &mut h), 0xCD);
        assert_eq!(h.handle72_calls.last().unwrap().0, 0);

        // Unknown opcodes return AL = opcode without touching anything.
        let n = h.emits.len();
        assert_eq!(run(&mut c, &mut s, 0x00, &mut r, &mut h), 0x00);
        assert_eq!(run(&mut c, &mut s, 0x99, &mut r, &mut h), 0x99);
        assert_eq!(h.emits.len(), n);
        let _ = taddr;
    }
}
