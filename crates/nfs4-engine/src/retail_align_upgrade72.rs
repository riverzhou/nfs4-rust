//! Round 72: full instruction-level models for `sub_470590` and `fptc`.
//!
//! Both routines were re-derived from the complete retail instruction stream
//! (`0x00470590..0x00470647`, 183 bytes / 48 instructions / 13 basic blocks;
//! `0x00548850..0x0054894D`, 253 bytes / 69 instructions / 13 basic blocks)
//! and cross-checked against the Hex-Rays exports.
//!
//! `sub_470590` is the shared tail of the five audio-option toggles at
//! `0x00470650`, `0x004706E0`, `0x00470760`, `0x00470820` and `0x004708E0`.
//! The decompiler prints `sub_54AE20(a1)` and hides the `this` argument of
//! `sub_470C80`; the machine code is authoritative:
//!
//! * `sub_54AE20` is entered with `eax=dword_689DF8`, `edx=5`, `ebx=-1` (the
//!   callee reads its first argument from `eax`), and
//! * `sub_470C80` is `__thiscall`, receiving the still untouched incoming
//!   `ecx` as `this` when `dword_689DEC != 0`.
//!
//! `fptc` is the WINMM callback that advances the 16.16 timer fraction,
//! reschedules `timeSetEvent` and wakes the two `delay_` (that is, `SetEvent`)
//! handles plus the handle checked inline by `sub_5563D0`.

pub const SUB_470590_START: u32 = 0x0047_0590;
pub const SUB_470590_END: u32 = 0x0047_0647;
pub const SUB_470590_SIZE: u32 = 183;
pub const SUB_470590_INSTRUCTION_COUNT: usize = 48;
pub const SUB_470590_BASIC_BLOCK_COUNT: usize = 13;

pub const FPTC_START: u32 = 0x0054_8850;
pub const FPTC_END: u32 = 0x0054_894D;
pub const FPTC_SIZE: u32 = 253;
pub const FPTC_INSTRUCTION_COUNT: usize = 69;
pub const FPTC_BASIC_BLOCK_COUNT: usize = 13;

// ---------------------------------------------------------------------------
// 0x00470590 — shared audio-option tail
// ---------------------------------------------------------------------------

/// Retail globals read and written by `sub_470590`.
///
/// `dword_689DD8`, `dword_689DD4`, `dword_689DDC`, `dword_689DE0` and
/// `dword_689DE4` are the five option latches written by the five callers
/// (`0x00470650..0x004708E0`). `dword_689DD0` is the one-shot flag of the
/// option notification, `dword_689DF8` is the handle passed to
/// `sub_54AE20`, `dword_689DEC` gates the `sub_470C80` cleanup call and
/// `dword_729284` is the global audio mute gate.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub470590State {
    pub dword_689dd8: u32,
    pub dword_689dd4: u32,
    pub dword_689ddc: u32,
    pub dword_689de0: u32,
    pub dword_689de4: u32,
    pub dword_689dec: u32,
    pub dword_689dd0: u32,
    pub dword_689df8: u32,
    pub dword_729284: u32,
    pub dword_7c3cf0: u32,
}

/// External callees of `sub_470590`, with the register inputs from the
/// instruction stream.
pub trait Sub470590Host {
    /// `sub_470C80` (`__thiscall`): `this` is the incoming `ECX`.
    fn sub_470c80(&mut self, ecx_this: u32);
    /// `sub_41F4C0`: enters with `eax=10`, `edx=dword_7C3CF0`, `ecx=1`.
    fn sub_41f4c0(&mut self, eax: u32, edx: u32, ecx: u32);
    /// `sub_54AE20`: enters with `eax=dword_689DF8`, `edx=5`, `ebx=-1`.
    fn sub_54ae20(&mut self, eax: u32, edx: u32, ebx: i32);
    /// `sub_4BC880`: enters with the original `eax` and `edx`; its EAX is
    /// returned unchanged by `sub_470590`.
    fn sub_4bc880(&mut self, eax: u32, edx: u32) -> i32;
}

/// `sub_470590` (`0x00470590`): shared audio-option gate and tail.
///
/// If any of the five option latches is non-zero, the cleanup branch runs:
/// `sub_470C80` is called when `dword_689DEC != 0` and `dword_689DD0` is
/// cleared. Otherwise, when `dword_729284 == 0`, the first enable sets
/// `dword_689DD0 = 1` and calls `sub_41F4C0(10, dword_7C3CF0, 1)`, then every
/// enable calls `sub_54AE20` with the current `dword_689DF8` and clears that
/// handle. All paths end in `sub_4BC880(eax, edx)` and return its value.
///
/// The third user-call input (`ecx`) is only observable as the `this`
/// argument of `sub_470C80`; it is never forwarded to `sub_4BC880`.
pub fn sub_470590_upgrade(
    state: &mut Sub470590State,
    host: &mut impl Sub470590Host,
    eax: u32,
    edx: u32,
    ecx: u32,
) -> i32 {
    let latch_set = state.dword_689dd8 != 0
        || state.dword_689dd4 != 0
        || state.dword_689ddc != 0
        || state.dword_689de0 != 0
        || state.dword_689de4 != 0;
    if latch_set {
        if state.dword_689dec != 0 {
            host.sub_470c80(ecx);
        }
        state.dword_689dd0 = 0;
    } else if state.dword_729284 == 0 {
        if state.dword_689dd0 == 0 {
            state.dword_689dd0 = 1;
            host.sub_41f4c0(10, state.dword_7c3cf0, 1);
        }
        host.sub_54ae20(state.dword_689df8, 5, -1);
        state.dword_689df8 = 0;
    }
    host.sub_4bc880(eax, edx)
}

// ---------------------------------------------------------------------------
// 0x00548850 — WINMM timer callback
// ---------------------------------------------------------------------------

/// Retail globals read and written by `fptc`.
///
/// `dword_9E6D2C` is the low 16-bit fraction of the millisecond timer,
/// `dword_9E6D00` its increment, `dword_9E6D08` the deadline and
/// `dword_9E6D34` the running flag. `dword_9E6D10`/`dword_5C3A8C` guard the
/// first `SetEvent` wake, `dword_9E6D30` is the second wake handle,
/// `dword_5C397C` mirrors the timer state, `dword_5C3A88` counts missed
/// deadlines and `dword_5C4880` is the `sub_5563D0` wake handle.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FptcState {
    pub dword_9e6d2c: u32,
    pub dword_9e6d00: u32,
    pub dword_9e6d08: u32,
    pub dword_9e6d34: u32,
    pub dword_9e6d10: u32,
    pub dword_5c3a8c: u32,
    pub dword_9e6d30: u32,
    pub dword_5c397c: u32,
    pub dword_5c3a88: u32,
    pub u_period: u32,
    pub u_timer_id: u32,
    pub dword_5c4880: u32,
}

/// External callees of `fptc`.
pub trait FptcHost {
    /// `GetTickCount`: read once for the normal delay and a second time only
    /// when the deadline is more than 1000 ms in the past.
    fn get_tick_count(&mut self) -> u32;
    /// `timeSetEvent(delay, period, fptc, 0, 0)`: returns the timer handle.
    fn time_set_event(&mut self, delay: u32, period: u32) -> u32;
    /// `timeEndPeriod(period)`: called only when `timeSetEvent` returns zero.
    fn time_end_period(&mut self, period: u32);
    /// `delay_` = `SetEvent(handle)`.
    fn set_event(&mut self, handle: u32);
}

/// `fptc` (`0x00548850`): `void __stdcall fptc(uTimerID, uMsg, dwUser, dw1,
/// dw2)`; none of the five stack arguments is read and `retn 14h` only pops
/// them. The body is reproduced here without them.
///
/// The first half advances the 16.16 fraction using an arithmetic `sar 16h`
/// carry and adds that carry to the deadline. While `dword_9E6D34 != 0`,
/// `deadline - GetTickCount() - 1` is scheduled with `timeSetEvent`; delays
/// below 1 are clamped to 1, and delays below -1000 first re-read
/// `GetTickCount`, reset the deadline to the second reading plus one and bump
/// `dword_5C3A88`. A zero timer handle clears `dword_5C397C` and
/// `dword_9E6D34` and calls `timeEndPeriod`. Finally `SetEvent` is called for
/// `dword_9E6D10` (only while `dword_5C3A8C == 0`), for `dword_9E6D30`, and
/// for `dword_5C4880` as inlined from `sub_5563D0`.
pub fn fptc_upgrade(state: &mut FptcState, host: &mut impl FptcHost) {
    let total = state.dword_9e6d2c.wrapping_add(state.dword_9e6d00);
    let carry = (total as i32 >> 16) as u32;
    state.dword_9e6d2c = total & 0xFFFF;
    state.dword_9e6d08 = state.dword_9e6d08.wrapping_add(carry);
    if state.dword_9e6d34 != 0 {
        let now = host.get_tick_count();
        let mut delay = state.dword_9e6d08.wrapping_sub(now).wrapping_sub(1) as i32;
        if delay < 1 {
            if delay < -1000 {
                let second_now = host.get_tick_count();
                state.dword_9e6d08 = second_now.wrapping_add(1);
                state.dword_5c3a88 = state.dword_5c3a88.wrapping_add(1);
            }
            delay = 1;
        }
        let handle = host.time_set_event(delay as u32, state.u_period);
        state.u_timer_id = handle;
        if handle == 0 {
            state.dword_5c397c = 0;
            state.dword_9e6d34 = 0;
            host.time_end_period(state.u_period);
        }
    }
    if state.dword_9e6d10 != 0 && state.dword_5c3a8c == 0 {
        host.set_event(state.dword_9e6d10);
    }
    if state.dword_9e6d30 != 0 {
        host.set_event(state.dword_9e6d30);
    }
    if state.dword_5c4880 != 0 {
        host.set_event(state.dword_5c4880);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // -- sub_470590 ---------------------------------------------------------

    struct Host470590 {
        log: Vec<String>,
        result: i32,
    }

    impl Host470590 {
        fn new(result: i32) -> Self {
            Self {
                log: Vec::new(),
                result,
            }
        }
    }

    impl Sub470590Host for Host470590 {
        fn sub_470c80(&mut self, ecx_this: u32) {
            self.log.push(format!("470c80(ecx={ecx_this:#x})"));
        }

        fn sub_41f4c0(&mut self, eax: u32, edx: u32, ecx: u32) {
            self.log
                .push(format!("41f4c0(eax={eax},edx={edx},ecx={ecx})"));
        }

        fn sub_54ae20(&mut self, eax: u32, edx: u32, ebx: i32) {
            self.log
                .push(format!("54ae20(eax={eax:#x},edx={edx},ebx={ebx})"));
        }

        fn sub_4bc880(&mut self, eax: u32, edx: u32) -> i32 {
            self.log.push(format!("4bc880(eax={eax:#x},edx={edx:#x})"));
            self.result
        }
    }

    fn set_latch(state: &mut Sub470590State, index: usize) {
        match index {
            0 => state.dword_689dd8 = 1,
            1 => state.dword_689dd4 = 1,
            2 => state.dword_689ddc = 1,
            3 => state.dword_689de0 = 1,
            _ => state.dword_689de4 = 1,
        }
    }

    #[test]
    fn retail_align_upgrade72_sub_470590_latch_gates_and_cleanup() {
        // Every one of the five latches selects the cleanup branch, even when
        // the mute gate and all one-shot state say otherwise.
        for index in 0..5 {
            let mut state = Sub470590State {
                dword_689dd0: 1,
                dword_689df8: 0x1234_5678,
                dword_729284: 0,
                ..Default::default()
            };
            set_latch(&mut state, index);
            let mut host = Host470590::new(0x0BAD_F00D_u32 as i32);
            let result =
                sub_470590_upgrade(&mut state, &mut host, 0x1111_2222, 0x3333_4444, 0xCAFE_BABE);
            assert_eq!(result, 0x0BAD_F00D_u32 as i32);
            assert_eq!(state.dword_689dd0, 0);
            assert_eq!(state.dword_689df8, 0x1234_5678);
            assert_eq!(host.log, vec!["4bc880(eax=0x11112222,edx=0x33334444)"]);
        }

        // With dword_689DEC set, the cleanup first calls the thiscall helper
        // with the incoming ECX, then clears the one-shot flag and returns
        // the tail result.
        let mut state = Sub470590State {
            dword_689dd0: 1,
            dword_689dec: 1,
            dword_689df8: 0x1234_5678,
            ..Default::default()
        };
        set_latch(&mut state, 4);
        let mut host = Host470590::new(-7);
        let result = sub_470590_upgrade(&mut state, &mut host, 1, 2, 0xC0DE_C0DE);
        assert_eq!(result, -7);
        assert_eq!(state.dword_689dd0, 0);
        assert_eq!(state.dword_689df8, 0x1234_5678);
        assert_eq!(
            host.log,
            vec!["470c80(ecx=0xc0dec0de)", "4bc880(eax=0x1,edx=0x2)"]
        );
    }

    #[test]
    fn retail_align_upgrade72_sub_470590_enable_sequence() {
        // Gate clear: the first enable writes the one-shot flag before the
        // sub_41F4C0 call, then uses the old handle for sub_54AE20 and clears
        // it. ECX and the cleanup-only dword_689DEC have no effect here.
        let mut state = Sub470590State {
            dword_689dd0: 0,
            dword_689df8: 0x1234_5678,
            dword_7c3cf0: 100,
            dword_689dec: 1,
            ..Default::default()
        };
        let mut host = Host470590::new(0x55AA);
        let result =
            sub_470590_upgrade(&mut state, &mut host, 0x1111_2222, 0x3333_4444, 0xDEAD_BEEF);
        assert_eq!(result, 0x55AA);
        assert_eq!(state.dword_689dd0, 1);
        assert_eq!(state.dword_689df8, 0);
        assert_eq!(state.dword_7c3cf0, 100);
        assert_eq!(state.dword_689dec, 1);
        assert_eq!(
            host.log,
            vec![
                "41f4c0(eax=10,edx=100,ecx=1)",
                "54ae20(eax=0x12345678,edx=5,ebx=-1)",
                "4bc880(eax=0x11112222,edx=0x33334444)",
            ]
        );

        // dword_689DD0 stays set after the first enable: the next call skips
        // sub_41F4C0 but still passes the current dword_689DF8 to
        // sub_54AE20 and clears it afterwards.
        state.dword_689df8 = 0xABCD;
        let mut host = Host470590::new(0);
        let result = sub_470590_upgrade(&mut state, &mut host, 0x1111_2222, 0x3333_4444, 0);
        assert_eq!(result, 0);
        assert_eq!(state.dword_689dd0, 1);
        assert_eq!(state.dword_689df8, 0);
        assert_eq!(
            host.log,
            vec![
                "54ae20(eax=0xabcd,edx=5,ebx=-1)",
                "4bc880(eax=0x11112222,edx=0x33334444)",
            ]
        );
    }

    #[test]
    fn retail_align_upgrade72_sub_470590_high_gate_and_return() {
        // Mute gate set and no latch: only the final tail call runs; state is
        // untouched and the callee's return value is forwarded unchanged.
        let mut state = Sub470590State {
            dword_729284: 0x8000_0000,
            dword_689dd0: 7,
            dword_689df8: 9,
            dword_7c3cf0: 100,
            dword_689dec: 0xFFFF_FFFF,
            ..Default::default()
        };
        let mut host = Host470590::new(0x0BAD_F00D_u32 as i32);
        let result =
            sub_470590_upgrade(&mut state, &mut host, 0xA5A5_A5A5, 0x5A5A_5A5A, 0xC0DE_C0DE);
        assert_eq!(result, 0x0BAD_F00D_u32 as i32);
        assert_eq!(host.log, vec!["4bc880(eax=0xa5a5a5a5,edx=0x5a5a5a5a)"]);
        assert_eq!(state.dword_689dd0, 7);
        assert_eq!(state.dword_689df8, 9);

        // A latch takes priority over the mute gate; dword_689DEC decides
        // whether sub_470C80 runs and dword_689DD0 is cleared either way.
        state.dword_689dd8 = 0x8000_0000;
        let mut host = Host470590::new(-1);
        let result =
            sub_470590_upgrade(&mut state, &mut host, 0xA5A5_A5A5, 0x5A5A_5A5A, 0xC0DE_C0DE);
        assert_eq!(result, -1);
        assert_eq!(
            host.log,
            vec![
                "470c80(ecx=0xc0dec0de)",
                "4bc880(eax=0xa5a5a5a5,edx=0x5a5a5a5a)",
            ]
        );
        assert_eq!(state.dword_689dd0, 0);

        // dword_689DEC == 0 skips sub_470C80 but still clears the flag.
        let mut state = Sub470590State {
            dword_689de4: 1,
            dword_689dd0: 5,
            ..Default::default()
        };
        let mut host = Host470590::new(3);
        assert_eq!(sub_470590_upgrade(&mut state, &mut host, 1, 2, 3), 3);
        assert_eq!(host.log, vec!["4bc880(eax=0x1,edx=0x2)"]);
        assert_eq!(state.dword_689dd0, 0);

        // dword_689DEC is only consulted on the cleanup branch: an enable
        // with no latch never calls sub_470C80.
        let mut state = Sub470590State {
            dword_689dec: 1,
            ..Default::default()
        };
        let mut host = Host470590::new(0);
        sub_470590_upgrade(&mut state, &mut host, 1, 2, 3);
        assert_eq!(state.dword_689dd0, 1);
        assert!(host.log.iter().all(|entry| !entry.starts_with("470c80")));
    }

    // -- fptc ---------------------------------------------------------------

    struct HostFptc {
        ticks: Vec<u32>,
        next_tick: usize,
        handle: u32,
        log: Vec<String>,
    }

    impl HostFptc {
        fn new(ticks: &[u32], handle: u32) -> Self {
            Self {
                ticks: ticks.to_vec(),
                next_tick: 0,
                handle,
                log: Vec::new(),
            }
        }
    }

    impl FptcHost for HostFptc {
        fn get_tick_count(&mut self) -> u32 {
            let index = self.next_tick;
            self.next_tick += 1;
            let tick = *self
                .ticks
                .get(index)
                .expect("GetTickCount called more often than scripted");
            self.log.push(format!("tick({tick})"));
            tick
        }

        fn time_set_event(&mut self, delay: u32, period: u32) -> u32 {
            self.log
                .push(format!("timeSetEvent(delay={delay},period={period})"));
            self.handle
        }

        fn time_end_period(&mut self, period: u32) {
            self.log.push(format!("timeEndPeriod(period={period})"));
        }

        fn set_event(&mut self, handle: u32) {
            self.log.push(format!("setEvent(handle={handle:#x})"));
        }
    }

    #[test]
    fn retail_align_upgrade72_fptc_carry_and_schedule() {
        let mut state = FptcState {
            dword_9e6d2c: 0x7000,
            dword_9e6d00: 0x7D000,
            dword_9e6d08: 81_780_757,
            dword_9e6d34: 1,
            u_period: 5,
            ..Default::default()
        };
        let mut host = HostFptc::new(&[81_780_757], 0x1234);
        fptc_upgrade(&mut state, &mut host);
        assert_eq!(state.dword_9e6d2c, 0x4000);
        assert_eq!(state.dword_9e6d08, 81_780_765);
        assert_eq!(state.dword_9e6d34, 1);
        assert_eq!(state.dword_5c397c, 0);
        assert_eq!(state.dword_5c3a88, 0);
        assert_eq!(state.u_timer_id, 0x1234);
        assert_eq!(host.next_tick, 1);
        assert_eq!(
            host.log,
            vec!["tick(81780757)", "timeSetEvent(delay=7,period=5)"]
        );

        // The carry is applied to the deadline before GetTickCount is read:
        // 0xFFFF + 1 carries 1, so 1000 - 999 - 1 becomes 1.
        let mut state = FptcState {
            dword_9e6d2c: 0xFFFF,
            dword_9e6d00: 1,
            dword_9e6d08: 1000,
            dword_9e6d34: 1,
            u_period: 5,
            ..Default::default()
        };
        let mut host = HostFptc::new(&[999], 0x10);
        fptc_upgrade(&mut state, &mut host);
        assert_eq!(state.dword_9e6d2c, 0);
        assert_eq!(state.dword_9e6d08, 1001);
        assert_eq!(state.u_timer_id, 0x10);
        assert_eq!(
            host.log,
            vec!["tick(999)", "timeSetEvent(delay=1,period=5)"]
        );
    }

    #[test]
    fn retail_align_upgrade72_fptc_signed_carry_and_wrap() {
        // 0x80000000 sar 16h is -32768, not +32768: the carry is signed.
        let mut state = FptcState {
            dword_9e6d00: 0x8000_0000,
            dword_9e6d08: 100,
            ..Default::default()
        };
        let mut host = HostFptc::new(&[], 0);
        fptc_upgrade(&mut state, &mut host);
        assert_eq!(state.dword_9e6d2c, 0);
        assert_eq!(state.dword_9e6d08, 0xFFFF_8064);
        assert_eq!(host.next_tick, 0);
        assert_eq!(host.log, Vec::<String>::new());

        // 0xFFFF0000 sar 16h is -1, so the deadline moves from 0 to
        // 0xFFFFFFFF instead of gaining 0xFFFF.
        let mut state = FptcState {
            dword_9e6d00: 0xFFFF_0000,
            dword_9e6d08: 0,
            ..Default::default()
        };
        let mut host = HostFptc::new(&[], 0);
        fptc_upgrade(&mut state, &mut host);
        assert_eq!(state.dword_9e6d2c, 0);
        assert_eq!(state.dword_9e6d08, 0xFFFF_FFFF);
        assert_eq!(host.log, Vec::<String>::new());

        // Low-16-bit fraction wraps and the 32-bit sum carries normally.
        let mut state = FptcState {
            dword_9e6d2c: 0xFFFF,
            dword_9e6d00: 1,
            ..Default::default()
        };
        let mut host = HostFptc::new(&[], 0);
        fptc_upgrade(&mut state, &mut host);
        assert_eq!((state.dword_9e6d2c, state.dword_9e6d08), (0, 1));
        assert_eq!(host.log, Vec::<String>::new());
    }

    #[test]
    fn retail_align_upgrade72_fptc_delay_boundaries() {
        let run = |due: u32, ticks: &[u32], handle: u32| {
            let mut state = FptcState {
                dword_9e6d08: due,
                dword_9e6d34: 1,
                u_period: 5,
                ..Default::default()
            };
            let mut host = HostFptc::new(ticks, handle);
            fptc_upgrade(&mut state, &mut host);
            (state, host)
        };

        // delay == 1: one GetTickCount call, schedule 1 ms directly.
        let (state, host) = run(102, &[100], 0x11);
        assert_eq!(
            host.log,
            vec!["tick(100)", "timeSetEvent(delay=1,period=5)"]
        );
        assert_eq!(state.dword_9e6d08, 102);

        // delay == 0 falls into the "delay < 1" clamp without a reset.
        let (state, host) = run(101, &[100], 0x11);
        assert_eq!(
            host.log,
            vec!["tick(100)", "timeSetEvent(delay=1,period=5)"]
        );
        assert_eq!(state.dword_9e6d08, 101);
        assert_eq!(state.dword_5c3a88, 0);

        // delay == -1000 is exactly on the reset boundary (cmp/jge -1000).
        let (state, host) = run(4001, &[5000], 0x11);
        assert_eq!(
            host.log,
            vec!["tick(5000)", "timeSetEvent(delay=1,period=5)"]
        );
        assert_eq!(state.dword_9e6d08, 4001);
        assert_eq!(state.dword_5c3a88, 0);

        // delay == -1001 reads GetTickCount a second time and resets the
        // deadline to that second reading plus one, bumping dword_5C3A88.
        let (state, host) = run(4000, &[5000, 7777], 0x11);
        assert_eq!(
            host.log,
            vec!["tick(5000)", "tick(7777)", "timeSetEvent(delay=1,period=5)"]
        );
        assert_eq!(state.dword_9e6d08, 7778);
        assert_eq!(state.dword_5c3a88, 1);

        // The same reset through a wrapped (negative) difference.
        let (state, host) = run(0, &[1000, 2000], 0x11);
        assert_eq!(
            host.log,
            vec!["tick(1000)", "tick(2000)", "timeSetEvent(delay=1,period=5)"]
        );
        assert_eq!(state.dword_9e6d08, 2001);
        assert_eq!(state.dword_5c3a88, 1);

        // A positive delay larger than 1 is scheduled unchanged.
        let (state, host) = run(10_000, &[1000], 0x11);
        assert_eq!(
            host.log,
            vec!["tick(1000)", "timeSetEvent(delay=8999,period=5)"]
        );
        assert_eq!(state.dword_9e6d08, 10_000);
    }

    #[test]
    fn retail_align_upgrade72_fptc_timer_failure_and_wakes() {
        // timeSetEvent returns zero: clear 5C397C and 9E6D34, end the timer
        // period, then still run all three wake paths.
        let mut state = FptcState {
            dword_9e6d08: 1002,
            dword_9e6d34: 1,
            u_period: 5,
            dword_5c397c: 0xDEAD,
            dword_9e6d10: 0x1111_0001,
            dword_5c3a8c: 0,
            dword_9e6d30: 0x2222_0002,
            dword_5c4880: 0x3333_0003,
            ..Default::default()
        };
        let mut host = HostFptc::new(&[1000], 0);
        fptc_upgrade(&mut state, &mut host);
        assert_eq!(state.u_timer_id, 0);
        assert_eq!(state.dword_5c397c, 0);
        assert_eq!(state.dword_9e6d34, 0);
        assert_eq!(
            host.log,
            vec![
                "tick(1000)",
                "timeSetEvent(delay=1,period=5)",
                "timeEndPeriod(period=5)",
                "setEvent(handle=0x11110001)",
                "setEvent(handle=0x22220002)",
                "setEvent(handle=0x33330003)",
            ]
        );

        // A successful reschedule keeps the running flag and the old 5C397C;
        // dword_5C3A8C only suppresses the first wake handle.
        let mut state = FptcState {
            dword_9e6d08: 1100,
            dword_9e6d34: 1,
            u_period: 5,
            dword_5c397c: 0xDEAD,
            dword_9e6d10: 0x1111_0001,
            dword_5c3a8c: 1,
            dword_9e6d30: 0x2222_0002,
            ..Default::default()
        };
        let mut host = HostFptc::new(&[1000], 0x7777);
        fptc_upgrade(&mut state, &mut host);
        assert_eq!(state.u_timer_id, 0x7777);
        assert_eq!(state.dword_5c397c, 0xDEAD);
        assert_eq!(state.dword_9e6d34, 1);
        assert_eq!(
            host.log,
            vec![
                "tick(1000)",
                "timeSetEvent(delay=99,period=5)",
                "setEvent(handle=0x22220002)",
            ]
        );
    }

    #[test]
    fn retail_align_upgrade72_fptc_idle_and_wake_order() {
        // Not running: no GetTickCount and no timeSetEvent, but the fraction
        // still advances and all three wake paths run in disassembly order
        // (9E6D10, then 9E6D30, then sub_5563D0's 5C4880 target).
        let mut state = FptcState {
            dword_9e6d34: 0,
            dword_9e6d2c: 0xFFFF,
            dword_9e6d00: 1,
            dword_9e6d10: 0x1111_0001,
            dword_5c3a8c: 0,
            dword_9e6d30: 0x2222_0002,
            dword_5c4880: 0x3333_0003,
            u_timer_id: 0xBEEF,
            dword_5c397c: 0xCAFE,
            ..Default::default()
        };
        let mut host = HostFptc::new(&[], 0);
        fptc_upgrade(&mut state, &mut host);
        assert_eq!(state.dword_9e6d2c, 0);
        assert_eq!(state.dword_9e6d08, 1);
        assert_eq!(state.u_timer_id, 0xBEEF);
        assert_eq!(state.dword_5c397c, 0xCAFE);
        assert_eq!(host.next_tick, 0);
        assert_eq!(
            host.log,
            vec![
                "setEvent(handle=0x11110001)",
                "setEvent(handle=0x22220002)",
                "setEvent(handle=0x33330003)",
            ]
        );

        // dword_5C3A8C suppresses only the 9E6D10 wake; 9E6D30 is observed
        // before 5C4880.
        let mut state = FptcState {
            dword_9e6d10: 0x1111_0001,
            dword_5c3a8c: 1,
            dword_9e6d30: 0x2222_0002,
            dword_5c4880: 0x3333_0003,
            ..Default::default()
        };
        let mut host = HostFptc::new(&[], 0);
        fptc_upgrade(&mut state, &mut host);
        assert_eq!(
            host.log,
            vec!["setEvent(handle=0x22220002)", "setEvent(handle=0x33330003)",]
        );

        // Zero handles: sub_5563D0's check of dword_5C4880 == 0 calls nothing.
        let mut state = FptcState::default();
        let mut host = HostFptc::new(&[], 0);
        fptc_upgrade(&mut state, &mut host);
        assert!(host.log.is_empty());
    }
}
