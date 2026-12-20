//! Round 64: complete retail model for `sub_54FED0` (`0x0054FED0`).
//!
//! The routine is the primary-surface creation path of the renderer setup
//! state at `dword_9ED650`.  It walks every branch of the native function:
//! the `sub_54FE30` teardown first, the `vtable+0x2C` capability descriptor,
//! the page-count validation, the flags/mode word, the two creation attempts
//! with the `+0x6A & 0x20` retry gate, the optional `sub_550E30` second
//! surface, the `-1`/`-2` queue entries (`sub_56A9E0`) and both 277
//! fallbacks (`sub_551970` copy of 14 dwords, or the skipped path).
//!
//! Every external call is injected through [`Sub54fed0Ops`]; the tests use a
//! recording implementation that observes all register/stack arguments and
//! the exact call order.

#![allow(dead_code, clippy::too_many_arguments)]

pub const STATE_LEN: usize = 0x468;
pub const DESCRIPTOR_LEN: usize = 0x16C;
pub const SURFACE_CAPS_LEN: usize = 0x6C;
pub const MISC_COPY_LEN: usize = 0x38;
/// `dword_5C5A24` receives the static message buffer `unk_5AA118` on every
/// error path (both `mov eax, offset a...; test eax, eax` literals are never
/// null, so the selected pointer is always `0x005AA118`).
pub const ERROR_MESSAGE_POINTER: u32 = 0x005A_A118;
pub const OBJECT_OFF: usize = 0x000;
pub const FIELD1_OFF: usize = 0x004;
pub const FIELD3_OFF: usize = 0x00C;
pub const DEVICE_OFF: usize = 0x024;
pub const BUFFER_OFF: usize = 0x030;
pub const PAGE_COUNT_OFF: usize = 0x437;
pub const OWNER_274_OFF: usize = 0x448;
pub const OWNER_275_OFF: usize = 0x44C;
pub const OWNER_276_OFF: usize = 0x450;
pub const OWNER_277_OFF: usize = 0x454;
pub const WINDOW_MODE_OFF: usize = 0x460;
pub const DEVICE_CREATED_OFF: usize = 0x461;
pub const FLAG_1122_OFF: usize = 0x462;
pub const SURFACE_OK_OFF: usize = 0x463;
pub const FLAG_1124_OFF: usize = 0x464;
pub const FLAG_1126_OFF: usize = 0x466;
pub const FLAG_1127_OFF: usize = 0x467;

fn rd_u32(mem: &[u8], off: usize) -> u32 {
    u32::from_le_bytes(mem[off..off + 4].try_into().expect("4 bytes"))
}

fn wr_u32(mem: &mut [u8], off: usize, v: u32) {
    mem[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

fn wr_u16(mem: &mut [u8], off: usize, v: u16) {
    mem[off..off + 2].copy_from_slice(&v.to_le_bytes());
}

/// One externally visible step of `sub_54FED0`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sub54fed0Event {
    Lock,
    CleanupVtable28(u32),
    FreeQueue(u32),
    ReleaseSurface(u32),
    Descriptor {
        obj: u32,
        descriptor_word: u32,
        scratch_word: u32,
    },
    CreateSurface {
        mode: u32,
        result: u32,
    },
    SurfaceCaps {
        surface: u32,
        size_word: u32,
        header_word: u32,
        v23: u32,
        tag_bit: bool,
    },
    FinishSurface {
        state3: u32,
        ecx: u32,
    },
    TrySurface {
        a4: u32,
        a5: u32,
        a6: u32,
        a7: u32,
        edx: u32,
        ebx: u32,
        ecx: u32,
    },
    MakePage2(u32),
    Queue {
        regs: [u32; 4],
        index: i32,
        surface: u32,
        v23: u32,
        result: u32,
    },
    MiscTable {
        regs: [u32; 4],
        result: u32,
    },
    Vtable70 {
        surface: u32,
        arg: u32,
    },
    Vtable18 {
        obj: u32,
        a: u32,
        b: u32,
        len: u32,
    },
    Vtable14 {
        obj: u32,
        size: u32,
        zero: u32,
    },
    Unlock,
    Notify,
}

/// External effects used by the retail state machine.  The register/stack
/// argument order matches the native `__usercall`/`__userpurge` conventions.
pub trait Sub54fed0Ops {
    fn lock(&mut self);
    /// `vtable+0x28` on `*state[0]`, called from `sub_54FE30` when 274 is set.
    fn cleanup_vtable28(&mut self, obj: u32);
    /// `sub_56AB20(ptr)` for 277/276 during the initial teardown.
    fn release_queue(&mut self, ptr: u32);
    /// `sub_551040(state, ptr)` for 275/274 during the teardown / retry.
    fn release_surface(&mut self, state: &mut [u8; STATE_LEN], ptr: u32);
    /// `vtable+0x2C(obj0, &descriptor, &scratch)` with both size words 0x16C.
    fn descriptor(
        &mut self,
        obj: u32,
        descriptor: &mut [u8; DESCRIPTOR_LEN],
        scratch: &mut [u8; DESCRIPTOR_LEN],
    );
    /// `sub_54F3F0(state, mode)`.
    fn create_surface(&mut self, state: &mut [u8; STATE_LEN], mode: u32) -> u32;
    /// `vtable+0x58(surface, &v21)`; `v21[0]` is 108.
    fn surface_caps(&mut self, surface: u32, caps: &mut [u8; SURFACE_CAPS_LEN]);
    /// `sub_54F6F0(state, state[3], 1, &v21)`.
    fn finish_surface(
        &mut self,
        state: &mut [u8; STATE_LEN],
        ecx: u32,
        caps: &mut [u8; SURFACE_CAPS_LEN],
    );
    /// `sub_551080(surface)`.
    fn make_page2(&mut self, surface: u32) -> u32;
    /// `sub_550E30` with register args eax=state, edx=state[0x14],
    /// ebx=state[0x18], ecx=state[0x1C] and its four stack arguments.
    fn try_surface(
        &mut self,
        state: &mut [u8; STATE_LEN],
        a4: u32,
        a5: u32,
        a6: u32,
        a7: u32,
    ) -> u32;
    /// `sub_551970` with eax=state[5], edx=state[6], ecx=state[8],
    /// ebx=byte[0x460]; returns the source pointer and its 14 dwords.
    fn misc_table(&mut self, regs: [u32; 4], out: &mut [u8; MISC_COPY_LEN]) -> u32;
    /// `sub_56A9E0` with eax=state[5], edx=state[6], ecx=byte[0x460],
    /// ebx=state[5] and stack arguments (index, v21[0x24], surface).
    fn queue(&mut self, regs: [u32; 4], index: i32, surface: u32, v23: u32) -> u32;
    /// `vtable+0x70(surface, state[1])`.
    fn vtable70(&mut self, surface: u32, arg: u32);
    /// `vtable+0x18(device, 0, 0, 0x100, &state[0x30])`.
    fn vtable18(&mut self, obj: u32, a: u32, b: u32, len: u32, buf: &mut [u8]);
    /// `vtable+0x14(obj0, 0x44, &state[0x30], &state[0x24], 0)`; returns the
    /// dword the method writes through the `state+0x24` out pointer.
    fn vtable14(&mut self, obj: u32, size: u32, buf: &mut [u8], zero: u32) -> u32;
    fn unlock(&mut self);
    fn global_notify(&mut self);
}

/// Complete model of `sub_54FED0`.  Returns the native `eax` (0/1), writes
/// the error message pointer into `global_message` and the 14-dword copy
/// into `global_copy`.
pub fn run_sub54fed0(
    state: &mut [u8; STATE_LEN],
    default_instance: bool,
    global_message: &mut u32,
    global_copy: &mut [u8; MISC_COPY_LEN],
    global_notify_present: bool,
    ops: &mut impl Sub54fed0Ops,
) -> u32 {
    ops.lock();

    // 0x54FE30: tear down the previous device objects in this exact order.
    if rd_u32(state, OWNER_274_OFF) != 0 {
        let obj0 = rd_u32(state, OBJECT_OFF);
        if obj0 != 0 {
            ops.cleanup_vtable28(obj0);
        }
    }
    let p277 = rd_u32(state, OWNER_277_OFF);
    if p277 != 0 {
        ops.release_queue(p277);
    }
    let p276 = rd_u32(state, OWNER_276_OFF);
    if p276 != 0 {
        ops.release_queue(p276);
    }
    wr_u32(state, OWNER_276_OFF, 0);
    let p275 = rd_u32(state, OWNER_275_OFF);
    wr_u32(state, OWNER_277_OFF, 0);
    if p275 != 0 {
        ops.release_surface(state, p275);
    }
    if rd_u32(state, OWNER_274_OFF) != 0 {
        ops.release_surface(state, rd_u32(state, OWNER_274_OFF));
    }
    wr_u32(state, OWNER_274_OFF, 0);
    wr_u32(state, OWNER_275_OFF, 0);

    // ecx stays 0x16C across sub_54FE30 (callee preserves ecx); both local
    // buffers start with that word.
    let mut descriptor = [0u8; DESCRIPTOR_LEN];
    let mut scratch = [0u8; DESCRIPTOR_LEN];
    wr_u32(&mut descriptor, 0, DESCRIPTOR_LEN as u32);
    wr_u32(&mut scratch, 0, DESCRIPTOR_LEN as u32);
    let obj0 = rd_u32(state, OBJECT_OFF);
    ops.descriptor(obj0, &mut descriptor, &mut scratch);

    match state[PAGE_COUNT_OFF] {
        0 => state[PAGE_COUNT_OFF] = 1,
        1 | 2 => {}
        _ => {
            *global_message = ERROR_MESSAGE_POINTER;
            ops.unlock();
            return 0;
        }
    }

    state[FLAG_1124_OFF] = u8::from(descriptor[0x84] & 0x10 != 0);
    state[FLAG_1126_OFF] = u8::from(descriptor[0x07] & 0x08 != 0);

    let mut bh = 0u8;
    if state[FLAG_1122_OFF] != 0 {
        state[0x436] = 0;
        state[0x435] = 1;
        state[PAGE_COUNT_OFF] = 2;
        bh |= 0x2A;
        state[FLAG_1127_OFF] = 1;
    } else if state[0x436] != 0 {
        state[0x434] = 1;
        state[0x435] = 1;
    }
    if default_instance {
        bh |= 0x02;
    }
    if state[FLAG_1127_OFF] > 1 {
        let v7 = state[0x435] != 0 || state[0x434] != 0;
        let prefer_40 = (state[FLAG_1124_OFF] != 0 || state[FLAG_1126_OFF] == 0)
            && (state[FLAG_1122_OFF] != 0 || !v7);
        if prefer_40 {
            bh |= 0x40;
        } else {
            bh |= 0x08;
        }
    }
    let mode = u32::from(bh) << 8;

    wr_u16(state, 0x430, 0);
    wr_u16(state, 0x432, 0xFF);
    state[SURFACE_OK_OFF] = 0;

    let device = rd_u32(state, DEVICE_OFF);
    if device != 0 {
        // eax is the device, then stack args 0, 0, 0x100, state+0x30.
        ops.vtable18(
            device,
            0,
            0,
            0x100,
            &mut state[BUFFER_OFF..BUFFER_OFF + 0x100],
        );
    } else {
        // ecx=*obj0, stack args: obj0, 0x44, state+0x30, state+0x24, 0.
        let written = ops.vtable14(obj0, 0x44, &mut state[BUFFER_OFF..BUFFER_OFF + 0x100], 0);
        wr_u32(state, DEVICE_OFF, written);
    }

    let mut caps = [0u8; SURFACE_CAPS_LEN];
    let mut surface = ops.create_surface(state, mode);
    if surface == 0 {
        // First creation failed: mark 463, force page count 2 and retry.
        state[SURFACE_OK_OFF] = 1;
        state[PAGE_COUNT_OFF] = 2;
        state[FLAG_1127_OFF] = 2;
        surface = ops.create_surface(state, mode);
        if surface == 0 {
            *global_message = ERROR_MESSAGE_POINTER;
            ops.unlock();
            return 0;
        }
    } else {
        // First creation succeeded: query vtable+0x58 and require bit 0x20
        // of byte +0x6A to be clear.  Set means the surface is rejected,
        // released through sub_551040 and creation is retried.
        wr_u32(&mut caps, 0, 108);
        ops.surface_caps(surface, &mut caps);
        if caps[0x6A] & 0x20 == 0 {
            state[SURFACE_OK_OFF] = 0;
        } else {
            state[SURFACE_OK_OFF] = 1;
            state[PAGE_COUNT_OFF] = 2;
            state[FLAG_1127_OFF] = 2;
            ops.release_surface(state, surface);
            surface = ops.create_surface(state, mode);
            if surface == 0 {
                *global_message = ERROR_MESSAGE_POINTER;
                ops.unlock();
                return 0;
            }
        }
    }

    // 0x550171: optional window/handle registration followed by the
    // vtable+0x58 descriptor and sub_54F6F0.
    let field1 = rd_u32(state, FIELD1_OFF);
    if field1 != 0 && state[DEVICE_CREATED_OFF] == 0 {
        ops.vtable70(surface, field1);
    }
    wr_u32(&mut caps, 0, 108);
    ops.surface_caps(surface, &mut caps);
    ops.finish_surface(state, 1, &mut caps);
    wr_u32(state, OWNER_274_OFF, surface);

    if state[FLAG_1127_OFF] <= 1 {
        let skip = state[0x436] != 0
            || state[PAGE_COUNT_OFF] <= 1
            || state[0x435] != 0
            || state[0x434] != 0;
        if !skip {
            let first = ops.try_surface(state, 0, 0, 0x4040, 0);
            wr_u32(state, OWNER_275_OFF, first);
            if first == 0 {
                let second = ops.try_surface(state, 0, 0, 0x840, 0);
                wr_u32(state, OWNER_275_OFF, second);
            }
        }
    } else {
        let page2 = ops.make_page2(surface);
        wr_u32(state, OWNER_275_OFF, page2);
    }

    if rd_u32(state, OWNER_274_OFF) != 0 {
        wr_u32(&mut caps, 0, 108);
        wr_u32(&mut caps, 0x10, rd_u32(state, 0x14));
        let owner = rd_u32(state, OWNER_274_OFF);
        ops.surface_caps(owner, &mut caps);
        let v23 = rd_u32(&caps, 0x24);
        let regs = [
            rd_u32(state, 0x14),
            rd_u32(state, 0x18),
            u32::from(state[WINDOW_MODE_OFF]),
            rd_u32(state, 0x14),
        ];
        let result = ops.queue(regs, -1, owner, v23);
        wr_u32(state, OWNER_276_OFF, result);
    }
    if rd_u32(state, OWNER_275_OFF) != 0 {
        wr_u32(&mut caps, 0, 108);
        wr_u32(&mut caps, 0x10, rd_u32(state, 0x14));
        let owner = rd_u32(state, OWNER_275_OFF);
        ops.surface_caps(owner, &mut caps);
        let v23 = rd_u32(&caps, 0x24);
        let regs = [
            rd_u32(state, 0x14),
            rd_u32(state, 0x18),
            u32::from(state[WINDOW_MODE_OFF]),
            rd_u32(state, 0x14),
        ];
        let result = ops.queue(regs, -2, owner, v23);
        wr_u32(state, OWNER_277_OFF, result);
    } else if state[PAGE_COUNT_OFF] > 1 {
        let regs = [
            rd_u32(state, 0x14),
            rd_u32(state, 0x18),
            rd_u32(state, 0x20),
            u32::from(state[WINDOW_MODE_OFF]),
        ];
        let mut blob = [0u8; MISC_COPY_LEN];
        let ptr = ops.misc_table(regs, &mut blob);
        wr_u32(state, OWNER_277_OFF, ptr);
        *global_copy = blob;
    }

    ops.unlock();
    if global_notify_present {
        ops.global_notify();
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug)]
    struct RecordingOps {
        events: Vec<Sub54fed0Event>,
        descriptor_struct: [u8; DESCRIPTOR_LEN],
        descriptor_scratch: [u8; DESCRIPTOR_LEN],
        create_results: Vec<u32>,
        surface_fill: [u8; SURFACE_CAPS_LEN],
        try_results: Vec<u32>,
        page2_result: u32,
        misc_ptr: u32,
        misc_blob: [u8; MISC_COPY_LEN],
        queue_results: Vec<u32>,
        vtable14_result: u32,
    }

    impl Default for RecordingOps {
        fn default() -> Self {
            Self {
                events: Vec::new(),
                descriptor_struct: [0u8; DESCRIPTOR_LEN],
                descriptor_scratch: [0u8; DESCRIPTOR_LEN],
                create_results: Vec::new(),
                surface_fill: [0u8; SURFACE_CAPS_LEN],
                try_results: Vec::new(),
                page2_result: 0,
                misc_ptr: 0,
                misc_blob: [0u8; MISC_COPY_LEN],
                queue_results: Vec::new(),
                vtable14_result: 0,
            }
        }
    }

    impl Sub54fed0Ops for RecordingOps {
        fn lock(&mut self) {
            self.events.push(Sub54fed0Event::Lock);
        }
        fn cleanup_vtable28(&mut self, obj: u32) {
            self.events.push(Sub54fed0Event::CleanupVtable28(obj));
        }
        fn release_queue(&mut self, ptr: u32) {
            self.events.push(Sub54fed0Event::FreeQueue(ptr));
        }
        fn release_surface(&mut self, _state: &mut [u8; STATE_LEN], ptr: u32) {
            self.events.push(Sub54fed0Event::ReleaseSurface(ptr));
        }
        fn descriptor(
            &mut self,
            obj: u32,
            descriptor: &mut [u8; DESCRIPTOR_LEN],
            scratch: &mut [u8; DESCRIPTOR_LEN],
        ) {
            self.events.push(Sub54fed0Event::Descriptor {
                obj,
                descriptor_word: rd_u32(descriptor, 0),
                scratch_word: rd_u32(scratch, 0),
            });
            *descriptor = self.descriptor_struct;
            *scratch = self.descriptor_scratch;
        }
        fn create_surface(&mut self, _state: &mut [u8; STATE_LEN], mode: u32) -> u32 {
            let result = if self.create_results.is_empty() {
                0
            } else {
                self.create_results.remove(0)
            };
            self.events
                .push(Sub54fed0Event::CreateSurface { mode, result });
            result
        }
        fn surface_caps(&mut self, surface: u32, caps: &mut [u8; SURFACE_CAPS_LEN]) {
            let size_word = rd_u32(caps, 0);
            let header_word = rd_u32(caps, 0x10);
            *caps = self.surface_fill;
            wr_u32(caps, 0, size_word);
            self.events.push(Sub54fed0Event::SurfaceCaps {
                surface,
                size_word,
                header_word,
                v23: rd_u32(caps, 0x24),
                tag_bit: caps[0x6A] & 0x20 != 0,
            });
        }
        fn finish_surface(
            &mut self,
            state: &mut [u8; STATE_LEN],
            ecx: u32,
            _caps: &mut [u8; SURFACE_CAPS_LEN],
        ) {
            self.events.push(Sub54fed0Event::FinishSurface {
                state3: rd_u32(state, FIELD3_OFF),
                ecx,
            });
        }
        fn make_page2(&mut self, surface: u32) -> u32 {
            self.events.push(Sub54fed0Event::MakePage2(surface));
            self.page2_result
        }
        fn try_surface(
            &mut self,
            state: &mut [u8; STATE_LEN],
            a4: u32,
            a5: u32,
            a6: u32,
            a7: u32,
        ) -> u32 {
            self.events.push(Sub54fed0Event::TrySurface {
                a4,
                a5,
                a6,
                a7,
                edx: rd_u32(state, 0x14),
                ebx: rd_u32(state, 0x18),
                ecx: rd_u32(state, 0x1C),
            });
            if self.try_results.is_empty() {
                0
            } else {
                self.try_results.remove(0)
            }
        }
        fn misc_table(&mut self, regs: [u32; 4], out: &mut [u8; MISC_COPY_LEN]) -> u32 {
            *out = self.misc_blob;
            self.events.push(Sub54fed0Event::MiscTable {
                regs,
                result: self.misc_ptr,
            });
            self.misc_ptr
        }
        fn queue(&mut self, regs: [u32; 4], index: i32, surface: u32, v23: u32) -> u32 {
            let result = if self.queue_results.is_empty() {
                0
            } else {
                self.queue_results.remove(0)
            };
            self.events.push(Sub54fed0Event::Queue {
                regs,
                index,
                surface,
                v23,
                result,
            });
            result
        }
        fn vtable70(&mut self, surface: u32, arg: u32) {
            self.events.push(Sub54fed0Event::Vtable70 { surface, arg });
        }
        fn vtable18(&mut self, obj: u32, a: u32, b: u32, len: u32, buf: &mut [u8]) {
            assert_eq!(buf.len(), 0x100);
            self.events
                .push(Sub54fed0Event::Vtable18 { obj, a, b, len });
        }
        fn vtable14(&mut self, obj: u32, size: u32, buf: &mut [u8], zero: u32) -> u32 {
            assert_eq!(buf.len(), 0x100);
            self.events
                .push(Sub54fed0Event::Vtable14 { obj, size, zero });
            self.vtable14_result
        }
        fn unlock(&mut self) {
            self.events.push(Sub54fed0Event::Unlock);
        }
        fn global_notify(&mut self) {
            self.events.push(Sub54fed0Event::Notify);
        }
    }

    fn base_state() -> [u8; STATE_LEN] {
        let mut state = [0u8; STATE_LEN];
        wr_u32(&mut state, OBJECT_OFF, 0x1000);
        wr_u32(&mut state, FIELD1_OFF, 0);
        wr_u32(&mut state, FIELD3_OFF, 0x0C0C);
        wr_u32(&mut state, 0x14, 0x0000_0014);
        wr_u32(&mut state, 0x18, 0x0000_0018);
        wr_u32(&mut state, 0x1C, 0x0000_001C);
        wr_u32(&mut state, 0x20, 0x0000_0020);
        wr_u32(&mut state, 0x24, 0);
        state[WINDOW_MODE_OFF] = 1;
        state[PAGE_COUNT_OFF] = 1;
        state
    }

    fn create_modes(events: &[Sub54fed0Event]) -> Vec<u32> {
        events
            .iter()
            .filter_map(|event| match event {
                Sub54fed0Event::CreateSurface { mode, .. } => Some(*mode),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn sub_54fed0_upgrade_cleanup_order_and_page_count_error() {
        let mut state = base_state();
        wr_u32(&mut state, OBJECT_OFF, 0x555);
        wr_u32(&mut state, OWNER_274_OFF, 0x111);
        wr_u32(&mut state, OWNER_275_OFF, 0x222);
        wr_u32(&mut state, OWNER_276_OFF, 0x333);
        wr_u32(&mut state, OWNER_277_OFF, 0x444);
        state[PAGE_COUNT_OFF] = 3;
        let mut ops = RecordingOps::default();
        let mut message = 0xDEAD_BEEF;
        let mut copy = [0xAAu8; MISC_COPY_LEN];
        let ret = run_sub54fed0(&mut state, true, &mut message, &mut copy, true, &mut ops);
        assert_eq!(ret, 0);
        assert_eq!(message, ERROR_MESSAGE_POINTER);
        assert_eq!(copy, [0xAAu8; MISC_COPY_LEN]);
        assert_eq!(
            ops.events,
            vec![
                Sub54fed0Event::Lock,
                Sub54fed0Event::CleanupVtable28(0x555),
                Sub54fed0Event::FreeQueue(0x444),
                Sub54fed0Event::FreeQueue(0x333),
                Sub54fed0Event::ReleaseSurface(0x222),
                Sub54fed0Event::ReleaseSurface(0x111),
                Sub54fed0Event::Descriptor {
                    obj: 0x555,
                    descriptor_word: DESCRIPTOR_LEN as u32,
                    scratch_word: DESCRIPTOR_LEN as u32,
                },
                Sub54fed0Event::Unlock,
            ]
        );
        for off in [OWNER_274_OFF, OWNER_275_OFF, OWNER_276_OFF, OWNER_277_OFF] {
            assert_eq!(rd_u32(&state, off), 0);
        }
        assert!(!ops
            .events
            .iter()
            .any(|e| matches!(e, Sub54fed0Event::CreateSurface { .. })));
    }

    #[test]
    fn sub_54fed0_upgrade_zero_page_count_is_promoted_to_one() {
        let mut state = base_state();
        state[PAGE_COUNT_OFF] = 0;
        let mut ops = RecordingOps::default();
        ops.create_results = vec![0, 0];
        let mut message = 0;
        let mut copy = [0u8; MISC_COPY_LEN];
        let ret = run_sub54fed0(&mut state, false, &mut message, &mut copy, false, &mut ops);
        assert_eq!(ret, 0);
        assert_eq!(message, ERROR_MESSAGE_POINTER);
        assert_eq!(state[PAGE_COUNT_OFF], 2);
        assert_eq!(create_modes(&ops.events), vec![0, 0]);
        assert_eq!(state[SURFACE_OK_OFF], 1);
    }

    #[test]
    fn sub_54fed0_upgrade_all_flag_branches_mode_truth_table() {
        // All 64 combinations of 434/435/436/462/464/466, plus the default
        // instance bit, are checked against the native flag algebra.
        for default_instance in [false, true] {
            for mask in 0u32..64 {
                let f434 = mask & 1 != 0;
                let f435 = mask & 2 != 0;
                let f436 = mask & 4 != 0;
                let f462 = mask & 8 != 0;
                let f464 = mask & 16 != 0;
                let f466 = mask & 32 != 0;
                let mut state = base_state();
                state[0x434] = u8::from(f434);
                state[0x435] = u8::from(f435);
                state[0x436] = u8::from(f436);
                state[FLAG_1122_OFF] = u8::from(f462);
                state[FLAG_1127_OFF] = 2;
                state[PAGE_COUNT_OFF] = 1;
                let mut ops = RecordingOps::default();
                if f464 {
                    ops.descriptor_struct[0x84] = 0x10;
                }
                if f466 {
                    ops.descriptor_struct[0x07] = 0x08;
                }
                ops.create_results = vec![0, 0];
                let mut message = 0;
                let mut copy = [0u8; MISC_COPY_LEN];
                let ret = run_sub54fed0(
                    &mut state,
                    default_instance,
                    &mut message,
                    &mut copy,
                    false,
                    &mut ops,
                );
                assert_eq!(ret, 0);
                assert_eq!(message, ERROR_MESSAGE_POINTER);
                assert_eq!(state[FLAG_1124_OFF], u8::from(f464));
                assert_eq!(state[FLAG_1126_OFF], u8::from(f466));
                let expected_mode = if f462 {
                    0x2A00
                } else {
                    let v7 = (f436 || f435 || f434) as u8 != 0;
                    let prefer_40 = (f464 || !f466) && !v7;
                    let bh = u8::from(prefer_40) * 0x40
                        | u8::from(!prefer_40) * 0x08
                        | u8::from(default_instance) * 0x02;
                    u32::from(bh) << 8
                };
                let modes = create_modes(&ops.events);
                assert_eq!(modes, vec![expected_mode, expected_mode], "mask={mask}");
            }
        }
    }

    #[test]
    fn sub_54fed0_upgrade_default_instance_bit_and_1122_transition() {
        let mut state = base_state();
        state[FLAG_1122_OFF] = 1;
        state[0x436] = 7;
        state[0x434] = 0;
        state[0x435] = 0;
        state[FLAG_1127_OFF] = 2;
        let mut ops = RecordingOps::default();
        ops.create_results = vec![0xABCD];
        let mut message = 0;
        let mut copy = [0u8; MISC_COPY_LEN];
        let ret = run_sub54fed0(&mut state, true, &mut message, &mut copy, false, &mut ops);
        assert_eq!(ret, 1);
        assert_eq!(state[0x436], 0);
        assert_eq!(state[0x435], 1);
        assert_eq!(state[PAGE_COUNT_OFF], 2);
        assert_eq!(state[FLAG_1127_OFF], 1);
        assert_eq!(create_modes(&ops.events), vec![0x2A00]);
        // The 1122 branch forced 467 to 1, so no 0x40/0x08 mode bit was
        // added and the mode stayed 0x2A00.
        assert!(!ops
            .events
            .iter()
            .any(|e| matches!(e, Sub54fed0Event::MakePage2(_))));
    }

    fn success_base(ops: &mut RecordingOps) -> [u8; STATE_LEN] {
        let mut state = base_state();
        state[PAGE_COUNT_OFF] = 1;
        state[FLAG_1127_OFF] = 2;
        ops.create_results = vec![0xABCD];
        ops.page2_result = 0x7777;
        ops.queue_results = vec![0x1111, 0x2222];
        ops.surface_fill[0x10] = 0x5A;
        wr_u32(&mut ops.surface_fill, 0x24, 0x2222);
        state
    }

    #[test]
    fn sub_54fed0_upgrade_surface_success_full_call_sequence() {
        let mut ops = RecordingOps::default();
        let mut state = success_base(&mut ops);
        wr_u32(&mut state, FIELD1_OFF, 0x77);
        state[WINDOW_MODE_OFF] = 1;
        let mut message = 0x1234;
        let mut copy = [0u8; MISC_COPY_LEN];
        let ret = run_sub54fed0(&mut state, false, &mut message, &mut copy, true, &mut ops);
        assert_eq!(ret, 1);
        assert_eq!(message, 0x1234);
        assert_eq!(copy, [0u8; MISC_COPY_LEN]);
        assert_eq!(rd_u32(&state, OWNER_274_OFF), 0xABCD);
        assert_eq!(rd_u32(&state, OWNER_275_OFF), 0x7777);
        assert_eq!(rd_u32(&state, OWNER_276_OFF), 0x1111);
        assert_eq!(rd_u32(&state, OWNER_277_OFF), 0x2222);
        assert_eq!(state[SURFACE_OK_OFF], 0);
        assert_eq!(state[PAGE_COUNT_OFF], 1);
        assert_eq!(state[FLAG_1127_OFF], 2);
        assert_eq!(&state[0x430..0x434], &[0u8, 0, 0xFF, 0]);
        let expected_mode = 0x4000;
        let expected_regs = [0x14, 0x18, 1, 0x14];
        assert_eq!(
            ops.events,
            vec![
                Sub54fed0Event::Lock,
                Sub54fed0Event::Descriptor {
                    obj: 0x1000,
                    descriptor_word: DESCRIPTOR_LEN as u32,
                    scratch_word: DESCRIPTOR_LEN as u32,
                },
                Sub54fed0Event::Vtable14 {
                    obj: 0x1000,
                    size: 0x44,
                    zero: 0,
                },
                Sub54fed0Event::CreateSurface {
                    mode: expected_mode,
                    result: 0xABCD,
                },
                Sub54fed0Event::SurfaceCaps {
                    surface: 0xABCD,
                    size_word: 108,
                    header_word: 0,
                    v23: 0x2222,
                    tag_bit: false,
                },
                Sub54fed0Event::Vtable70 {
                    surface: 0xABCD,
                    arg: 0x77,
                },
                Sub54fed0Event::SurfaceCaps {
                    surface: 0xABCD,
                    size_word: 108,
                    header_word: 0x5A,
                    v23: 0x2222,
                    tag_bit: false,
                },
                Sub54fed0Event::FinishSurface {
                    state3: 0x0C0C,
                    ecx: 1,
                },
                Sub54fed0Event::MakePage2(0xABCD),
                Sub54fed0Event::SurfaceCaps {
                    surface: 0xABCD,
                    size_word: 108,
                    header_word: 0x14,
                    v23: 0x2222,
                    tag_bit: false,
                },
                Sub54fed0Event::Queue {
                    regs: expected_regs,
                    index: -1,
                    surface: 0xABCD,
                    v23: 0x2222,
                    result: 0x1111,
                },
                Sub54fed0Event::SurfaceCaps {
                    surface: 0x7777,
                    size_word: 108,
                    header_word: 0x14,
                    v23: 0x2222,
                    tag_bit: false,
                },
                Sub54fed0Event::Queue {
                    regs: expected_regs,
                    index: -2,
                    surface: 0x7777,
                    v23: 0x2222,
                    result: 0x2222,
                },
                Sub54fed0Event::Unlock,
                Sub54fed0Event::Notify,
            ]
        );
    }

    #[test]
    fn sub_54fed0_upgrade_rejected_first_surface_is_released_and_retried() {
        let mut ops = RecordingOps::default();
        let mut state = success_base(&mut ops);
        ops.create_results = vec![0xABCD, 0x9999];
        ops.surface_fill[0x6A] = 0x20;
        let mut message = 0;
        let mut copy = [0u8; MISC_COPY_LEN];
        let ret = run_sub54fed0(&mut state, false, &mut message, &mut copy, true, &mut ops);
        assert_eq!(ret, 1);
        assert_eq!(state[SURFACE_OK_OFF], 1);
        assert_eq!(state[PAGE_COUNT_OFF], 2);
        assert_eq!(state[FLAG_1127_OFF], 2);
        assert_eq!(rd_u32(&state, OWNER_274_OFF), 0x9999);
        assert_eq!(rd_u32(&state, OWNER_275_OFF), 0x7777);
        assert!(ops.events.contains(&Sub54fed0Event::ReleaseSurface(0xABCD)));
        assert_eq!(create_modes(&ops.events), vec![0x4000, 0x4000]);
        let caps: Vec<_> = ops
            .events
            .iter()
            .filter_map(|e| match e {
                Sub54fed0Event::SurfaceCaps {
                    surface, tag_bit, ..
                } => Some((*surface, *tag_bit)),
                _ => None,
            })
            .collect();
        // Rejected first caps plus the three success-path caps.
        assert_eq!(
            caps,
            vec![
                (0xABCD, true),
                (0x9999, true),
                (0x9999, true),
                (0x7777, true),
            ]
        );
        let create_positions: Vec<_> = ops
            .events
            .iter()
            .enumerate()
            .filter(|(_, e)| matches!(e, Sub54fed0Event::CreateSurface { .. }))
            .map(|(i, _)| i)
            .collect();
        assert_eq!(create_positions.len(), 2);
        let release_pos = ops
            .events
            .iter()
            .position(|e| matches!(e, Sub54fed0Event::ReleaseSurface(0xABCD)))
            .unwrap();
        assert!(create_positions[0] < release_pos && release_pos < create_positions[1]);
    }

    #[test]
    fn sub_54fed0_upgrade_first_zero_then_retry_success_skips_caps_probe() {
        let mut ops = RecordingOps::default();
        let mut state = success_base(&mut ops);
        ops.create_results = vec![0, 0x9999];
        ops.surface_fill[0x6A] = 0x20;
        let mut message = 0;
        let mut copy = [0u8; MISC_COPY_LEN];
        let ret = run_sub54fed0(&mut state, false, &mut message, &mut copy, false, &mut ops);
        assert_eq!(ret, 1);
        assert_eq!(state[SURFACE_OK_OFF], 1);
        assert_eq!(state[PAGE_COUNT_OFF], 2);
        assert_eq!(state[FLAG_1127_OFF], 2);
        assert_eq!(rd_u32(&state, OWNER_274_OFF), 0x9999);
        assert_eq!(create_modes(&ops.events), vec![0x4000, 0x4000]);
        let caps: Vec<_> = ops
            .events
            .iter()
            .filter_map(|e| match e {
                Sub54fed0Event::SurfaceCaps {
                    surface,
                    header_word,
                    ..
                } => Some((*surface, *header_word)),
                _ => None,
            })
            .collect();
        assert_eq!(caps, vec![(0x9999, 0), (0x9999, 0x14), (0x7777, 0x14)]);
        assert!(!ops
            .events
            .iter()
            .any(|e| matches!(e, Sub54fed0Event::ReleaseSurface(_))));
    }

    #[test]
    fn sub_54fed0_upgrade_both_creations_fail_reports_error() {
        for first in [0u32, 0xABCD] {
            let mut ops = RecordingOps::default();
            let mut state = success_base(&mut ops);
            ops.create_results = vec![first, 0];
            ops.surface_fill[0x6A] = 0x20;
            let mut message = 0;
            let mut copy = [0u8; MISC_COPY_LEN];
            let ret = run_sub54fed0(&mut state, false, &mut message, &mut copy, true, &mut ops);
            assert_eq!(ret, 0);
            assert_eq!(message, ERROR_MESSAGE_POINTER);
            assert_eq!(state[SURFACE_OK_OFF], 1);
            assert_eq!(state[PAGE_COUNT_OFF], 2);
            assert_eq!(state[FLAG_1127_OFF], 2);
            assert_eq!(create_modes(&ops.events), vec![0x4000, 0x4000]);
            assert_eq!(ops.events.last(), Some(&Sub54fed0Event::Unlock));
            assert!(!ops.events.contains(&Sub54fed0Event::Notify));
            assert!(!ops
                .events
                .iter()
                .any(|e| matches!(e, Sub54fed0Event::FinishSurface { .. })));
            if first == 0 {
                assert!(!ops
                    .events
                    .iter()
                    .any(|e| matches!(e, Sub54fed0Event::ReleaseSurface(_))));
            } else {
                assert!(ops.events.contains(&Sub54fed0Event::ReleaseSurface(0xABCD)));
            }
        }
    }

    #[test]
    fn sub_54fed0_upgrade_try_surface_sequence_and_second_queue() {
        let mut ops = RecordingOps::default();
        let mut state = success_base(&mut ops);
        state[PAGE_COUNT_OFF] = 2;
        state[FLAG_1127_OFF] = 1;
        ops.try_results = vec![0, 0x6666];
        let mut message = 0;
        let mut copy = [0u8; MISC_COPY_LEN];
        let ret = run_sub54fed0(&mut state, false, &mut message, &mut copy, false, &mut ops);
        assert_eq!(ret, 1);
        assert_eq!(rd_u32(&state, OWNER_274_OFF), 0xABCD);
        assert_eq!(rd_u32(&state, OWNER_275_OFF), 0x6666);
        assert_eq!(rd_u32(&state, OWNER_276_OFF), 0x1111);
        assert_eq!(rd_u32(&state, OWNER_277_OFF), 0x2222);
        let tries: Vec<_> = ops
            .events
            .iter()
            .filter_map(|e| match e {
                Sub54fed0Event::TrySurface {
                    a4,
                    a5,
                    a6,
                    a7,
                    edx,
                    ebx,
                    ecx,
                } => Some((*a4, *a5, *a6, *a7, *edx, *ebx, *ecx)),
                _ => None,
            })
            .collect();
        assert_eq!(
            tries,
            vec![
                (0, 0, 0x4040, 0, 0x14, 0x18, 0x1C),
                (0, 0, 0x840, 0, 0x14, 0x18, 0x1C),
            ]
        );
        assert!(!ops
            .events
            .iter()
            .any(|e| matches!(e, Sub54fed0Event::MakePage2(_))));
        assert_eq!(create_modes(&ops.events), vec![0]);
    }

    #[test]
    fn sub_54fed0_upgrade_try_surface_first_success_skips_second_call() {
        let mut ops = RecordingOps::default();
        let mut state = success_base(&mut ops);
        state[PAGE_COUNT_OFF] = 2;
        state[FLAG_1127_OFF] = 1;
        ops.try_results = vec![0x6666, 0x7777];
        let mut message = 0;
        let mut copy = [0u8; MISC_COPY_LEN];
        let ret = run_sub54fed0(&mut state, false, &mut message, &mut copy, false, &mut ops);
        assert_eq!(ret, 1);
        assert_eq!(rd_u32(&state, OWNER_275_OFF), 0x6666);
        let tries: Vec<_> = ops
            .events
            .iter()
            .filter_map(|e| match e {
                Sub54fed0Event::TrySurface { a6, .. } => Some(*a6),
                _ => None,
            })
            .collect();
        assert_eq!(tries, vec![0x4040]);
    }

    #[test]
    fn sub_54fed0_upgrade_try_surface_skip_and_misc_table_copy() {
        // 437>1, 467<=1, 436 set: try_surface skipped, 44C stays zero, then
        // the 277 fallback runs sub_551970 and copies 14 dwords.
        let mut ops = RecordingOps::default();
        let mut state = success_base(&mut ops);
        state[PAGE_COUNT_OFF] = 2;
        state[FLAG_1127_OFF] = 1;
        state[0x436] = 1;
        ops.misc_ptr = 0x8888;
        for (i, b) in ops.misc_blob.iter_mut().enumerate() {
            *b = i as u8;
        }
        let mut message = 0;
        let mut copy = [0xEEu8; MISC_COPY_LEN];
        let ret = run_sub54fed0(&mut state, false, &mut message, &mut copy, false, &mut ops);
        assert_eq!(ret, 1);
        assert_eq!(rd_u32(&state, OWNER_275_OFF), 0);
        assert_eq!(rd_u32(&state, OWNER_277_OFF), 0x8888);
        assert_eq!(copy, ops.misc_blob);
        assert_eq!(state[0x434], 1);
        assert_eq!(state[0x435], 1);
        assert!(!ops
            .events
            .iter()
            .any(|e| matches!(e, Sub54fed0Event::TrySurface { .. })));
        assert!(ops.events.contains(&Sub54fed0Event::MiscTable {
            regs: [0x14, 0x18, 0x20, 1],
            result: 0x8888,
        }));
    }

    #[test]
    fn sub_54fed0_upgrade_misc_table_skipped_when_page_count_is_one() {
        let mut ops = RecordingOps::default();
        let mut state = success_base(&mut ops);
        state[PAGE_COUNT_OFF] = 1;
        state[FLAG_1127_OFF] = 1;
        ops.misc_ptr = 0x8888;
        ops.misc_blob = [0x55u8; MISC_COPY_LEN];
        let mut message = 0;
        let mut copy = [0xEEu8; MISC_COPY_LEN];
        let ret = run_sub54fed0(&mut state, false, &mut message, &mut copy, false, &mut ops);
        assert_eq!(ret, 1);
        assert_eq!(rd_u32(&state, OWNER_275_OFF), 0);
        assert_eq!(rd_u32(&state, OWNER_277_OFF), 0);
        assert_eq!(copy, [0xEEu8; MISC_COPY_LEN]);
        assert!(!ops
            .events
            .iter()
            .any(|e| matches!(e, Sub54fed0Event::MiscTable { .. })));
        assert!(!ops
            .events
            .iter()
            .any(|e| matches!(e, Sub54fed0Event::TrySurface { .. })));
    }

    #[test]
    fn sub_54fed0_upgrade_device_branch_and_vtable14_out_pointer() {
        // state[0x24] nonzero: vtable+0x18(device, 0, 0, 0x100, state+0x30).
        let mut ops = RecordingOps::default();
        let mut state = success_base(&mut ops);
        state[PAGE_COUNT_OFF] = 1;
        state[FLAG_1127_OFF] = 1;
        wr_u32(&mut state, DEVICE_OFF, 0x5555);
        let mut message = 0;
        let mut copy = [0u8; MISC_COPY_LEN];
        let ret = run_sub54fed0(&mut state, false, &mut message, &mut copy, false, &mut ops);
        assert_eq!(ret, 1);
        assert!(ops.events.contains(&Sub54fed0Event::Vtable18 {
            obj: 0x5555,
            a: 0,
            b: 0,
            len: 0x100,
        }));
        assert!(!ops
            .events
            .iter()
            .any(|e| matches!(e, Sub54fed0Event::Vtable14 { .. })));

        // state[0x24] zero: vtable+0x14(*obj0, 0x44, state+0x30, &state+0x24, 0)
        // and the returned dword becomes the new state[0x24].
        let mut ops = RecordingOps::default();
        let mut state = success_base(&mut ops);
        state[PAGE_COUNT_OFF] = 1;
        state[FLAG_1127_OFF] = 1;
        ops.vtable14_result = 0x7777;
        let mut message = 0;
        let mut copy = [0u8; MISC_COPY_LEN];
        let ret = run_sub54fed0(&mut state, false, &mut message, &mut copy, false, &mut ops);
        assert_eq!(ret, 1);
        assert_eq!(rd_u32(&state, DEVICE_OFF), 0x7777);
        assert!(ops.events.contains(&Sub54fed0Event::Vtable14 {
            obj: 0x1000,
            size: 0x44,
            zero: 0,
        }));
        assert!(!ops
            .events
            .iter()
            .any(|e| matches!(e, Sub54fed0Event::Vtable18 { .. })));
    }
}
