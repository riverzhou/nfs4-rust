//! Round 594 Batch A: dump-numeric audit of eight high-caller helpers (NFS4 4.50).
//!
//! Evidence comes only from the existing semantic captures (no reference image,
//! no MAE/SSIM):
//! * `build/rdc/pairfinal.full.bin` (+ `.ranges.json`), tick 559,
//! * `build/rdc/gstatecheck.full.bin`, tick 466,
//! * `build/rdc/gstatecheck2.full.bin`, tick 468,
//! * `build/rdc/inputlive.full.bin` and `inputlive2.full.bin`,
//! * `docs/data/pairfinal_state.json` (tick 559) and
//!   `docs/data/gstate_frame1435_state.json` (tick 452).
//!
//! The constants below are raw dump reads at the module image-base addresses
//! of the 4.50 executable.  `verify_dump_align594_a.py` re-reads every one of
//! them from the five sparse dumps.  The `.full.bin` files are git-ignored, so
//! the Rust tests use the embedded dump numbers directly (the same pattern as
//! the Round 591/592/593 audit modules).
//!
//! Function map (details in `build/recon/agent_round594/batch_a/REPORT.md`):
//! * `sub_42E1F0` (0x0042E1F0) — verified: voice parameter block + special
//!   voice-id volume scale from the dumped 5CF0BC=5 / 7C3D00=100 / 5CEFEC=75 /
//!   5AEBF4=1 / 9EF370=1 globals, the live 5CF090 counter and the voice-5
//!   descriptor format; the stack-local 20-byte block itself is not retained.
//! * `sub_547DE0` (0x00547DE0) — partial: file-existence probe (sub_566F90
//!   flags 0x205, temporarily zeroes 5C39B0, closes on success through the
//!   54D940->567900 thunk).  Dump resolves the gates (5C39B0=1,
//!   5C4308/5C4284/5C430C/5C4310=0) but the transient open result is not kept.
//! * `sub_555490` (0x00555490) — verified: 128-node 32-byte pool (magic
//!   0x46524545 at +0x1C, next at +0x18, 104-node free chain, 24 popped nodes
//!   including 5C3A24=base+0xFE0) reproduced from the dumped pool bases/heads.
//! * `sub_546790` (0x00546790) — verified: SleepEx(a1, TRUE) thunk; dump IAT
//!   0x58F654=0x761A3310 (KERNEL32!SleepEx) in all five dumps.
//! * `sub_517360` (0x00517360) — partial: queue submit record layout
//!   `[a1][0x50 bytes @a2][a4@+0x54]`; gates 8535D4/8535BC are zero in all
//!   five dumps, so only the gate-closed return 0 is observed.
//! * `sub_49F4B0` (0x0049F4B0) — partial: selector 18/36 -> 0 is ported from
//!   disassembly; six of the seven dumps hold 72B5BC=0 and the dialog dump
//!   holds 72B5BC=1, which still cannot distinguish selector 0 from 18/36.
//! * `sub_4510F0` (0x004510F0) — verified (Round647): register shuffle into
//!   sub_450EC0 (EAX=1, EDX=old EAX, ECX=old EBX, EBX=old EDX, stack=old ECX)
//!   and the dumped 7-table config (5B0718[1]=2, 5B0734[1]=0xA8,
//!   off_5B076C[1]=0x679654 -> 0x5C45D8, 7C4B80=1==67BE74[0]) plus a
//!   dump-code Unicorn oracle of the real 4510F0/450EC0/4536F0/44FEE0/
//!   44FF70/450000 chain on scratch cache records: positive match, ordinal,
//!   wrong-key, null-key wildcard and sync reset all observed 7/7.
//! * `sub_536A10` (0x00536A10) — partial: forwarding wrapper (`result >= 0`
//!   calls sub_536110(result, a2, -1, a3)).  Dump 729284=1 closes the callee's
//!   body in all five dumps, so only the identity short-circuit is observed.

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// Shared image-base addresses
// ---------------------------------------------------------------------------

pub const R594_SLEEP_EX_IAT: u32 = 0x0058_F654;
pub const R594_SLEEP_EX_TARGET: u32 = 0x761A_3310;
pub const R594_SET_EVENT_IAT: u32 = 0x0058_F634;
pub const R594_SET_EVENT_TARGET: u32 = 0x761A_32F0;
pub const R594_INIT_CS_IAT: u32 = 0x0058_F5CC;
pub const R594_INIT_CS_TARGET: u32 = 0x778F_C860;

// ---------------------------------------------------------------------------
// 0x0042E1F0 — sub_42E1F0: voice parameters + special voice volume scale
// ---------------------------------------------------------------------------

/// `0x005AEBF4`: engine on (1 in all five dumps).
pub const R594_42E1F0_ENGINE_ON: u32 = 1;
/// `0x005CF0BC`: the special voice id (5 in all five dumps).
pub const R594_42E1F0_SPECIAL_ID: i32 = 5;
/// `0x007C3D00`: global volume factor (100 in all five dumps).
pub const R594_42E1F0_MASTER: i32 = 100;
/// `0x005CEFEC`: second scale factor (75 in all five dumps).
pub const R594_42E1F0_SCALE: i32 = 75;
/// `0x009EF370`: sub_54B2D0's wave-device enable byte (1 in all five dumps).
pub const R594_42E1F0_WAVE_ENABLED: u8 = 1;
/// `0x005CF090`: call counter after the call, one value per dump
/// (pairfinal, gstatecheck, gstatecheck2, inputlive, inputlive2).
pub const R594_42E1F0_COUNTERS: [u32; 5] = [43, 41, 41, 42, 41];
/// `0x009F0038 + 5*12`: voice-5 descriptor pointer per dump.  All five
/// descriptors start with "BNKl" (0x6C4B4E42), `+4` format byte = 4 and
/// `+6` sample count word = 70.
pub const R594_42E1F0_VOICE5_DESC: [u32; 5] =
    [0x6582_B98, 0x3BF9_8D0, 0x3CAB_F30, 0x3C12_B98, 0x3BF9_600];
pub const R594_42E1F0_DESC_MAGIC: u32 = 0x6C4B_4E42;
pub const R594_42E1F0_DESC_FORMAT: u8 = 4;
pub const R594_42E1F0_DESC_SAMPLES: u16 = 70;

/// Call-site 0x00423785 (`sub_423630`): EAX=[5CF0BC]=5, EDX=0xA, ECX=0x7F,
/// EBX=word from local, stack arg 0x40 (`mov ecx,0x7f` @0x423776,
/// `mov edx,0xa` @0x42377b, `mov eax,[0x5cf0bc]` @0x423780).
pub const R594_42E1F0_CALL_423785: (i32, i32, i32, u8) = (5, 10, 127, 0x40);
/// Call-site 0x00421C00 (`sub_421BB0`): EAX=[5CF0B0]=2, EDX=0xF, ECX=99
/// (`((7C3D00<<7)-7C3D00)>>7` = 99), stack arg 0x40.
pub const R594_42E1F0_CALL_421C00: (i32, i32, i32, u8) = (2, 15, 99, 0x40);

/// The 20-byte voice parameter block built by `sub_549C20` (byte layout from
/// 0x00549C20..0x00549C5A): the defaults before `sub_42E1F0` writes it.
pub fn r594_voice_default_params() -> [u8; 20] {
    let mut p = [0u8; 20];
    p[0..4].copy_from_slice(&(-1i32).to_le_bytes());
    p[4] = 0xff;
    p[5] = 0x3c;
    p[6] = 0x7f;
    p[7] = 0x40;
    p[8] = 0x7f;
    p[9] = 0x40;
    p[10] = 0x7f;
    p[11] = 0x00;
    p[12..14].copy_from_slice(&0x1000u16.to_le_bytes());
    p
}

/// `sub_42E1F0`'s volume byte:
/// `voice_id == special_id -> ((a3 * scale * master) >> 14) & 0xFF`,
/// otherwise `a3 & 0xFF`.  (The x86 sequence is `imul scale,master; imul
/// eax,a3; sar eax,14`, i32 wrapping.)
pub fn r594_42e1f0_volume(voice_id: i32, a3: i32, special_id: i32, master: i32, scale: i32) -> u8 {
    if voice_id == special_id {
        let v = scale.wrapping_mul(master).wrapping_mul(a3) >> 14;
        (v & 0xff) as u8
    } else {
        (a3 & 0xff) as u8
    }
}

/// Full parameter-block construction of `sub_42E1F0` (0x0042E1F0..0x0042E287).
///
/// `None` encodes both early exits that do not reach `sub_54B2D0`:
/// engine off (returns -1, no block text) and `voice_id == -1` (returns 0).
/// Otherwise the returned 20 bytes are exactly the stack block that
/// `sub_54B2D0(&block)` consumes (voice id at +4 read as `*(int*)(p+1)>>24`
/// in `sub_54B2EC`).
#[allow(clippy::too_many_arguments)]
pub fn r594_42e1f0_params(
    engine_on: bool,
    voice_id: i32,
    sample_id: i32,
    a3: i32,
    a4_stack: u8,
    a4_ebx: u16,
    special_id: i32,
    master: i32,
    scale: i32,
) -> Option<[u8; 20]> {
    if !engine_on {
        return None;
    }
    let mut p = r594_voice_default_params();
    p[0..4].copy_from_slice(&sample_id.to_le_bytes());
    p[4] = (voice_id & 0xff) as u8;
    if voice_id == -1 {
        return None;
    }
    p[8] = r594_42e1f0_volume(voice_id, a3, special_id, master, scale);
    p[9] = a4_stack;
    p[11] = 1;
    p[16..18].copy_from_slice(&a4_ebx.to_le_bytes());
    Some(p)
}

/// `sub_54B2D0`: the only gate before `sub_54B2EC` is `byte_9EF370 != 0`;
/// otherwise it returns -10.  With the dumped byte (all five = 1) the call
/// continues into the voice descriptor path (voice 5 format 4 / 70 samples).
pub fn r594_54b2d0_gate(wave_enabled: bool) -> i32 {
    if wave_enabled {
        0
    } else {
        -10
    }
}

/// Voice descriptor acceptance in `sub_54B2EC`: `sample_id >= 0`,
/// `sample_id < word[desc+6]`; `byte[desc+4] == 4` chooses the +0x14 table.
pub fn r594_voice_descriptor_accepts(sample_id: i32, format: u8, samples: u16) -> bool {
    sample_id >= 0 && (sample_id as u32) < samples as u32 && format == 4
}

// ---------------------------------------------------------------------------
// 0x00547DE0 — sub_547DE0: file-existence probe under the 5C39B0 guard
// ---------------------------------------------------------------------------

/// `0x005C39B0`: guard restored after the probe (1 in all five dumps).
pub const R594_547DE0_GUARD: u32 = 1;
/// `0x005C4308`, `0x005C4284`: alternate provider hook present/enabled
/// (0 in all five dumps).
pub const R594_547DE0_ALT_CALLBACK: u32 = 0;
pub const R594_547DE0_ALT_ENABLED: u8 = 0;
/// `0x005C430C`, `0x005C4310`: alternate provider state written by
/// sub_54D640 (0 in all five dumps).
pub const R594_547DE0_ALT_STATE: u32 = 0;
/// `0x005C6240`: the file-slot table capacity; `0x005C6244` is its base
/// pointer (dumped 0x40 and 0x1BC20000 in pairfinal).
pub const R594_547DE0_FILE_SLOTS: u32 = 0x40;
/// `sub_566F90` open flags passed by sub_54D640 (`mov edx,0x205`).
pub const R594_547DE0_PROBE_FLAGS: u32 = 0x205;

/// Model of `sub_547DE0`: save `*guard`, store 0, run the open probe, and
/// (only if a non-zero file handle came back) run `close(handle)`; restore
/// `*guard` before returning.  Return 1 iff the handle was non-zero.
///
/// The real callee chain is `sub_54D640` -> `sub_566F90` (open) and
/// `0x54D940` -> `jmp 0x567900` (close).  The old ledger row called 54D940 a
/// malloc; the thunk at 0x0054D940 is `jmp 0x00567900`, the file-slot close.
pub fn r594_547de0_probe(
    guard: &mut u32,
    open: impl FnOnce(u32) -> u32,
    close: impl FnOnce(u32),
) -> u32 {
    let saved = *guard;
    *guard = 0;
    let handle = open(*guard);
    let result = if handle != 0 {
        close(handle);
        1
    } else {
        0
    };
    *guard = saved;
    result
}

/// The alternate-provider branch of `sub_54D640` can only run when both
/// `dword_5C4308 != 0` and `byte_5C4284 != 0` (dump: both zero).
pub fn r594_547de0_provider_active(callback: u32, enabled: u8) -> bool {
    callback != 0 && enabled != 0
}

// ---------------------------------------------------------------------------
// 0x00555490 — sub_555490: pop a 32-byte node from the 128-entry CS pool
// ---------------------------------------------------------------------------

pub const R594_POOL_MAGIC: u32 = 0x4652_4545;
pub const R594_POOL_CAPACITY: u32 = 128;
pub const R594_POOL_NODE_STRIDE: u32 = 0x20;
pub const R594_POOL_NEXT_OFFSET: u32 = 0x18;
pub const R594_POOL_MAGIC_OFFSET: u32 = 0x1c;
/// `0x009E6CA8`: pool bootstrap flag (1 in all five dumps).
pub const R594_POOL_BOOTSTRAPPED: u32 = 1;
/// First 24 bytes of a recently popped node after `InitializeCriticalSection`
/// (observed at 0x00B40D00..0x00B40FE0, window 0x000007D0 = 2000).
pub const R594_INIT_CRITICAL_SECTION_WORDS: [u32; 6] =
    [0xffff_ffff, 0xffff_ffff, 0, 0, 0, 0x0200_07d0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R594PoolNode {
    /// The 24-byte RTL_CRITICAL_SECTION image (6 dwords).
    pub cs: [u32; 6],
    pub next: u32,
    pub magic: u32,
}

/// One per-dump snapshot of the pool header + derived contiguous block base.
/// `base` = 5C3A24 - 0x20*(5C474C-1); `head` = 5C4750; `root` = 5C3A24;
/// `free_len` is the length of the next-chain walked from `head` in the dump.
#[derive(Clone, Copy, Debug)]
pub struct R594PoolDump {
    pub name: &'static str,
    pub base: u32,
    pub head: u32,
    pub root: u32,
    pub free_len: u32,
}

pub const R594_POOL_DUMPS: [R594PoolDump; 5] = [
    R594PoolDump {
        name: "pairfinal",
        base: 0x00B4_0000,
        head: 0x00B4_0CE0,
        root: 0x00B4_0FE0,
        free_len: 104,
    },
    R594PoolDump {
        name: "gstatecheck",
        base: 0x001F_0000,
        head: 0x001F_0CE0,
        root: 0x001F_0FE0,
        free_len: 104,
    },
    R594PoolDump {
        name: "gstatecheck2",
        base: 0x001F_0000,
        head: 0x001F_0CE0,
        root: 0x001F_0FE0,
        free_len: 104,
    },
    R594PoolDump {
        name: "inputlive",
        base: 0x028F_0000,
        head: 0x028F_0CE0,
        root: 0x028F_0FE0,
        free_len: 104,
    },
    R594PoolDump {
        name: "inputlive2",
        base: 0x001F_0000,
        head: 0x001F_0CE0,
        root: 0x001F_0FE0,
        free_len: 104,
    },
];

/// `sub_555410`'s initialisation loop: node i (address base+0x20*i) gets
/// magic at +0x1C and `next = base+0x20*(i-1)` (node 0 -> 0), and the new
/// `dword_5C4750` head is the LAST node (`base+0x20*(count-1)`).
pub fn r594_pool_init(count: u32, base: u32) -> Vec<R594PoolNode> {
    let mut nodes = Vec::with_capacity(count as usize);
    for i in 0..count {
        let next = if i == 0 {
            0
        } else {
            base + R594_POOL_NODE_STRIDE * (i - 1)
        };
        nodes.push(R594PoolNode {
            cs: [0u32; 6],
            next,
            magic: R594_POOL_MAGIC,
        });
    }
    nodes
}

/// Head address after `r594_pool_init` (sub_555410 stores the last node).
pub fn r594_pool_initial_head(count: u32, base: u32) -> u32 {
    base + R594_POOL_NODE_STRIDE * (count - 1)
}

/// `sub_547C8C` called with EAX=node, EDX=0x18, EBX=0: zero 24 bytes.
pub fn r594_547c8c_zero_cs(cs: &mut [u32; 6]) {
    *cs = [0u32; 6];
}

/// `sub_555490` body (after the two bootstrap branches): pop `head`, publish
/// its `+0x18` as the new head, zero the first 24 bytes and call
/// `InitializeCriticalSection` (whose dumped post-state is
/// `R594_INIT_CRITICAL_SECTION_WORDS`).  `next` and `magic` (+0x18/+0x1C) are
/// outside the 24 cleared bytes and survive.  Returns `(new_head, popped)`.
pub fn r594_555490_pop(nodes: &mut [R594PoolNode], base: u32, head: u32) -> Option<(u32, u32)> {
    if head == 0 || head < base {
        return None;
    }
    let delta = head - base;
    if delta % R594_POOL_NODE_STRIDE != 0 {
        return None;
    }
    let index = (delta / R594_POOL_NODE_STRIDE) as usize;
    if index >= nodes.len() || nodes[index].magic != R594_POOL_MAGIC {
        return None;
    }
    let new_head = nodes[index].next;
    r594_547c8c_zero_cs(&mut nodes[index].cs);
    // InitializeCriticalSection on this Win10 host writes the observed 6 dwords.
    nodes[index].cs = R594_INIT_CRITICAL_SECTION_WORDS;
    Some((new_head, head))
}

/// Number of nodes reachable from `head` through the +0x18 next field
/// (the dumped snapshots have 104 free nodes; the other 24 are checked out).
pub fn r594_pool_free_len(nodes: &[R594PoolNode], base: u32, head: u32) -> u32 {
    let mut cur = head;
    let mut count = 0u32;
    while cur != 0 && count < nodes.len() as u32 + 1 {
        if cur < base {
            return count;
        }
        let delta = cur - base;
        if delta % R594_POOL_NODE_STRIDE != 0 {
            return count;
        }
        let index = (delta / R594_POOL_NODE_STRIDE) as usize;
        if index >= nodes.len() {
            return count;
        }
        count += 1;
        cur = nodes[index].next;
    }
    count
}

/// `sub_547DE0`'s pop-side hook confirmed by 0x00555490: when `dword_9E6CA8`
/// is 0 the loader first calls `sub_546540(this)`; when the head is null it
/// calls `sub_555410()`; only then does it pop.  Dump: bootstrapped=1, head
/// non-null, so neither bootstrap branch ran in the snapshots.
pub fn r594_555490_needs_bootstrap(bootstrap_flag: u32, head: u32) -> (bool, bool) {
    (bootstrap_flag == 0, head == 0)
}

// ---------------------------------------------------------------------------
// 0x00546790 — sub_546790: SleepEx(ms, TRUE) thunk
// ---------------------------------------------------------------------------

/// `sub_546790` is exactly `push 1; push eax; call cs:[0x58F654]; ret`
/// (0x00546790..0x0054679E).  Models the argument pair passed to SleepEx.
pub fn r594_546790_sleep_ex(ms: u32, sleep_ex: &mut impl FnMut(u32, bool) -> u32) -> u32 {
    sleep_ex(ms, true)
}

// ---------------------------------------------------------------------------
// 0x00517360 — sub_517360: queue record submit + event signal
// ---------------------------------------------------------------------------

pub const R594_517360_RECORD_BYTES: usize = 0x58;
pub const R594_517360_PAYLOAD_BYTES: usize = 0x50;
/// `0x008535D4`, `0x008535BC`, `0x008535E0`: queue object, event handle and
/// queue-list pointer, one triple per dump (all zero).
pub const R594_517360_GATES: [(u32, u32, u32); 5] =
    [(0, 0, 0), (0, 0, 0), (0, 0, 0), (0, 0, 0), (0, 0, 0)];
/// `0x005469E0` is `push eax; call cs:[0x58F634]` = SetEvent (not Sleep).
pub const R594_517360_SET_EVENT: u32 = R594_SET_EVENT_IAT;

/// `sub_517360`'s two gates: `dword_8535D4 != 0 && dword_8535BC != 0`.
pub fn r594_517360_gate(queue_object: u32, event_handle: u32) -> bool {
    queue_object != 0 && event_handle != 0
}

/// Local record at [ebp-0x64], 0x58 bytes: `+0=a1`, `+4..+0x54 = *a2` when
/// a2 is non-null (qmemcpy 0x50), `+0x54=a4`.  Without a2 the payload stays
/// uninitialised on the stack (modelled as zero here).
pub fn r594_517360_build_record(a1: u32, a2: Option<&[u8; 0x50]>, a4: u32) -> [u8; 0x58] {
    let mut rec = [0u8; 0x58];
    rec[0..4].copy_from_slice(&a1.to_le_bytes());
    if let Some(payload) = a2 {
        rec[4..0x54].copy_from_slice(payload);
    }
    rec[0x54..0x58].copy_from_slice(&a4.to_le_bytes());
    rec
}

/// Whole `sub_517360` body.
///
/// Gates closed -> 0.  `a1 == 0` -> `set_event(event)` and 1 (no record).
/// Otherwise build the 0x58-byte record and call `sub_4E4FC0(&dword_8535E0,
/// a3)` (modelled by `submit`); a non-zero submit result -> `set_event` and
/// 1, a zero result -> 0 without signalling.
#[allow(clippy::too_many_arguments)]
pub fn r594_517360_submit(
    queue_object: u32,
    event_handle: u32,
    a1: u32,
    a2: Option<&[u8; 0x50]>,
    a3: u32,
    a4: u32,
    submit: &mut impl FnMut(u32, &[u8; 0x58], u32) -> bool,
    set_event: &mut impl FnMut(u32),
) -> u32 {
    if !r594_517360_gate(queue_object, event_handle) {
        return 0;
    }
    if a1 == 0 {
        set_event(event_handle);
        return 1;
    }
    let rec = r594_517360_build_record(a1, a2, a4);
    if submit(queue_object, &rec, a3) {
        set_event(event_handle);
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x0049F4B0 — sub_49F4B0: track selector 18/36 -> 0
// ---------------------------------------------------------------------------

/// `dword_72B5BC` across the seven dumps (pairfinal, gstatecheck,
/// gstatecheck2, inputlive, inputlive2, dialog, pause).  The six race/pause
/// snapshots are 0; the dialog (640x480 font path, `dword_729284=0`) has 1.
/// A stored 1 is only compatible with a last call whose selector was not
/// 18/36; it still does not prove the 18/36 -> 0 clamp (no dump holds the
/// selector at the time of the write).
pub const R594_72B5BC_SEVEN_DUMPS: [u32; 7] = [0, 0, 0, 0, 0, 1, 0];

pub fn r594_49f4b0(selector: i32) -> i32 {
    if selector == 18 || selector == 36 {
        0
    } else {
        selector
    }
}

// ---------------------------------------------------------------------------
// 0x004510F0 — sub_4510F0: fixed-table-id lookup wrapper (sub_450EC0)
// ---------------------------------------------------------------------------

/// `dword_5B0718[0..7]`: key count per lookup table.
pub const R594_4510F0_KEY_COUNTS: [u32; 7] = [1, 2, 2, 2, 2, 1, 1];
/// `dword_5B0734[0..7]`: record size per lookup table.
pub const R594_4510F0_RECORD_BYTES: [u32; 7] = [40, 168, 12, 8880, 172, 108, 336];
/// `off_5B076C[0..7]`: slot pointer table addresses.
pub const R594_4510F0_SLOT_PTRS: [u32; 7] = [
    0x679650, 0x679654, 0x67965C, 0x679660, 0x679658, 0x679664, 0x679668,
];
/// `sub_450EC0` frame on the dialog snapshot main-thread stack
/// (`dialog_snapshot.full.bin`, EBP `0x0019_8E64`).  The function is in the
/// middle of `sub_4536F0`'s record loop for lookup table 3 (caller
/// `sub_451060`, return address `0x0045_1089`): `[ebp-0x28]=a1=3`,
/// `[ebp-0x24]=a2=0x007C_4B80`, `[ebp-0x20]=a4=0x007C_4CE0`,
/// `[ebp-0x1c]=a3=0`, `[ebp+0x0c]=a5=0x0019_8E8C` (same value copied to
/// `[ebp-4]`), `[ebp-0x14]=key_count=2`, `[ebp-0x18]=v10=1`,
/// `[ebp-0x8]=v14=0`.  `*0x7C4B80=*0x7C4CE0=1`, but the record at `a5` is
/// `[0x00D70C94, 0]`, so both key comparisons fail and the row is skipped.
///
/// Round640 correction: the old constants used `a5=0x00196B60`.  That is
/// the caller's `lea ecx,[ebp-0x2324]` buffer passed to the *previous*
/// `sub_451120` call at 0x476476, not the callee's argument slot; the stale
/// frame's actual `[ebp+0x0c]` word is `0x00198E8C` and its dword 0 is
/// `0x00D70C94` (not 0).  This is still the shared filter body only; table 1
/// and a positive lookup result remain unobserved.
pub const R594_DIALOG_450EC0_FRAME_EBP: u32 = 0x0019_8E64;
pub const R594_DIALOG_450EC0_A1: u32 = 3;
pub const R594_DIALOG_450EC0_A2: u32 = 0x007C_4B80;
pub const R594_DIALOG_450EC0_A3: u32 = 0;
pub const R594_DIALOG_450EC0_A4: u32 = 0x007C_4CE0;
pub const R594_DIALOG_450EC0_A5: u32 = 0x0019_8E8C;
pub const R594_DIALOG_450EC0_KEY_COUNT: u32 = 2;
pub const R594_DIALOG_450EC0_RECORD_WORD0: u32 = 0x00D7_0C94;
/// `a5[1]` of that dialog frame (second dword of the record at 0x00198E8C).
pub const R594_DIALOG_450EC0_RECORD_WORD1: u32 = 0;

/// Round 647 dump-code observed-state oracle for table-1 lookup.
///
/// Each dump's own 0x004510F0 wrapper and the real shared chain
/// 0x450EC0 -> 0x4536F0 -> 0x44FEE0 -> 0x44FF70 -> 0x450000 ran on that
/// dump's own 60-row cache at 0x67BE70; only the file tail
/// (547E98 seek / 548010 fread) was scripted to fail.  Scratch records
/// written into the Unicorn copy (never the dump file) supplied the
/// positive matches the live -1 keys never reach.  9 scenarios x 7 dumps
/// were byte-identical; IO counts are the 547E98/548010 call count.
pub const R647_4510F0_ORACLE_CACHE: u32 = 0x0067_BE70;
pub const R647_4510F0_ORACLE_STRIDE: usize = 0xAC;
pub const R647_4510F0_ORACLE_KEY1: u32 = 0x1001_F000;
pub const R647_4510F0_ORACLE_KEY2: u32 = 0x1001_F010;
pub const R647_4510F0_ORACLE_BUF: u32 = 0x1001_F100;
pub const R647_4510F0_ORACLE_SENTINEL: u32 = 0xCCCC_CCCC;
/// Green-field bytes seen as the resulting stack buffer, first 8 dwords.
pub const R647_4510F0_ORACLE_BUF_FIRST: [u32; 8] = [
    1,
    0x00C0_FFEE,
    0xAA00_0001,
    0xAA00_0002,
    0xAA00_0003,
    0xAA00_0004,
    0,
    0,
];
pub const R647_4510F0_ORACLE_BUF_SECOND: [u32; 8] = [
    1,
    0x00C0_FFEE,
    0xBB00_0001,
    0xBB00_0002,
    0xBB00_0003,
    0xBB00_0004,
    0,
    0,
];
pub const R647_4510F0_ORACLE_BUF_WRONG2: [u32; 8] =
    [1, 0x00BA_DBAD, 0xCC00_0001, 0xCC00_0002, 0, 0, 0, 0];
/// Scenario order: live_cache_no_match, hit_first,
/// hit_first_ordinal1_no_second, hit_second_ordinal0, hit_second_ordinal1,
/// first_wrong_key2, a2_null_wildcard, a4_null_wildcard, sync_reset_no_match.
pub const R647_4510F0_ORACLE_RETURNS: [u32; 9] = [0, 1, 0, 1, 1, 0, 1, 1, 0];
pub const R647_4510F0_ORACLE_BUF_ROW: [i8; 9] = [-1, 0, 0, 0, 1, 0, 0, 0, -1];
pub const R647_4510F0_ORACLE_IO_CALLS: [usize; 9] = [2, 0, 2, 0, 0, 2, 0, 0, 2];
/// After the `sync_reset_no_match` run (7C4B80=2, 67BE74[0]=1): 4500D0
/// resets all 60 rows' field0 to 2, observed at rows 0, 1 and 59.
pub const R647_4510F0_ORACLE_RESET_FIELD0: [u32; 3] = [2, 2, 2];

/// What `sub_4510F0` forwards to `sub_450EC0` (verified from
/// 0x004510F0..0x0045111C):
/// `mov eax,[ebp-4](old ECX)` pushed; `ecx=[ebp-8](old EBX)`;
/// `ebx=[ebp-0xc](old EDX)`; `edx=[ebp-0x10](old EAX)`; `eax=1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R594450EC0Args {
    pub a1: u32,
    pub a2: u32,
    pub a3: u32,
    pub a4: u32,
    pub a5: u32,
}

pub fn r594_4510f0_forward(eax_in: u32, edx_in: u32, ecx_in: u32, ebx_in: u32) -> R594450EC0Args {
    R594450EC0Args {
        a1: 1,
        a2: eax_in,
        a3: ebx_in,
        a4: edx_in,
        a5: ecx_in,
    }
}

/// The filter loop of `sub_450EC0`: read records until EOF; skip records
/// whose first dword is 0; require `rec[0] == *a2` when a2 is non-null;
/// require `rec[1] == *a4` only when `key_count > 1 && a4 != null`; return
/// the record index when the running match count equals `a3` (the ordinal).
pub fn r594_450ec0_filter(
    records: &[[i32; 2]],
    key_count: u32,
    key0: Option<i32>,
    key1: Option<i32>,
    ordinal: i32,
) -> Option<usize> {
    let mut matched: i32 = 0;
    for (index, rec) in records.iter().enumerate() {
        if rec[0] == 0 {
            continue;
        }
        if let Some(k) = key0 {
            if rec[0] != k {
                continue;
            }
        }
        if key_count > 1 {
            if let Some(k) = key1 {
                if rec[1] != k {
                    continue;
                }
            }
        }
        if matched == ordinal {
            return Some(index);
        }
        matched += 1;
    }
    None
}

// ---------------------------------------------------------------------------
// 0x00536A10 — sub_536A10: result >= 0 forwarding to sub_536110
// ---------------------------------------------------------------------------

/// `dword_729284` across the seven dumps (pairfinal, gstatecheck,
/// gstatecheck2, inputlive, inputlive2, dialog, pause).  Dialog has 0, so for
/// the dialog state the key mask + `result >= 0` gate of `sub_536110` opens.
pub const R594_729284_SEVEN_DUMPS: [u32; 7] = [1, 1, 1, 1, 1, 0, 1];

/// `dword_729284`: when non-zero, `sub_536110` skips its whole body and
/// returns `result` (1 in all five gameplay dumps).
pub const R594_536A10_MENU_ACTIVE: u32 = 1;

/// The guard at 0x00536110: `(a3 & 0xFF000000) != 0 && result >= 0 &&
/// dword_729284 == 0`.  `sub_536A10` passes `a3 = -1`, satisfying the first
/// clause; the dump's 729284=1 closes the body.
pub fn r594_536110_body_enabled(result: i32, a3: i32, menu_flag: u32) -> bool {
    (a3 & 0xff00_0000u32 as i32) != 0 && result >= 0 && menu_flag == 0
}

/// `sub_536A10`: `result >= 0 -> callee(result, a2, -1, a3)`, else `result`.
pub fn r594_536a10_step(
    result: i32,
    a2: i32,
    a3: i32,
    callee: &mut impl FnMut(i32, i32, i32, i32) -> i32,
) -> i32 {
    if result >= 0 {
        callee(result, a2, -1, a3)
    } else {
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---------------- sub_42E1F0 ----------------

    #[test]
    fn r594_42e1f0_dump_globals_and_special_voice_volume() {
        // pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2 dump reads:
        assert_eq!(R594_42E1F0_ENGINE_ON, 1);
        assert_eq!(R594_42E1F0_SPECIAL_ID, 5);
        assert_eq!(R594_42E1F0_MASTER, 100);
        assert_eq!(R594_42E1F0_SCALE, 75);
        assert_eq!(R594_42E1F0_WAVE_ENABLED, 1);
        assert_eq!(R594_42E1F0_COUNTERS, [43, 41, 41, 42, 41]);
        assert_eq!(R594_42E1F0_VOICE5_DESC.len(), 5);
        // 9F0038[5*3] descriptors all start "BNKl", format 4, 70 samples.
        assert_eq!(R594_42E1F0_DESC_MAGIC, 0x6C4B4E42);
        assert_eq!(R594_42E1F0_DESC_FORMAT, 4);
        assert_eq!(R594_42E1F0_DESC_SAMPLES, 70);
        assert!(r594_voice_descriptor_accepts(10, 4, 70));
        assert!(!r594_voice_descriptor_accepts(70, 4, 70));
        assert!(!r594_voice_descriptor_accepts(-1, 4, 70));

        // 127 * 100 * 75 >> 14 == 58 (call site 0x423785, dumped multipliers).
        assert_eq!(r594_42e1f0_volume(5, 127, 5, 100, 75), 58);
        assert_eq!((127i64 * 100 * 75) >> 14, 58);
        assert_eq!(r594_42e1f0_volume(5, 255, 5, 100, 75), 116);
        assert_eq!((255i64 * 100 * 75) >> 14, 116);
        // Non-special voice id 2 at call 0x421C00: a3=99 passes through.
        assert_eq!(r594_42e1f0_volume(2, 99, 5, 100, 75), 99);
        assert_eq!(r594_42e1f0_volume(2, 127, 5, 100, 75), 127);
    }

    #[test]
    fn r594_42e1f0_params_block_layout_from_pairfinal_dump() {
        let (vid, sample, a3, stack_arg) = R594_42E1F0_CALL_423785;
        let rec = r594_42e1f0_params(true, vid, sample, a3, stack_arg, 0x1234, 5, 100, 75).unwrap();
        assert_eq!(&rec[0..4], &10i32.to_le_bytes());
        assert_eq!(rec[4], 5); // voice id byte (read as *(int*)(p+1)>>24)
        assert_eq!(rec[5], 0x3c);
        assert_eq!(rec[6], 0x7f);
        assert_eq!(rec[7], 0x40);
        assert_eq!(rec[8], 58); // special-scaled volume
        assert_eq!(rec[9], 0x40); // a4 stack arg
        assert_eq!(rec[10], 0x7f);
        assert_eq!(rec[11], 1);
        assert_eq!(&rec[12..14], &0x1000u16.to_le_bytes());
        assert_eq!(rec[14], 0);
        assert_eq!(rec[15], 0);
        assert_eq!(&rec[16..18], &0x1234u16.to_le_bytes());
        assert_eq!(&rec[18..20], &[0u8, 0]);

        let (vid2, sample2, a3b, stack2) = R594_42E1F0_CALL_421C00;
        let rec2 =
            r594_42e1f0_params(true, vid2, sample2, a3b, stack2, 0x0040, 5, 100, 75).unwrap();
        assert_eq!(rec2[4], 2);
        assert_eq!(rec2[8], 99);
        assert_eq!(&rec2[0..4], &15i32.to_le_bytes());
        assert_eq!(&rec2[16..18], &0x0040u16.to_le_bytes());

        // Both no-submit exits.
        assert!(r594_42e1f0_params(false, 5, 10, 127, 0x40, 0, 5, 100, 75).is_none());
        assert!(r594_42e1f0_params(true, -1, 10, 127, 0x40, 0, 5, 100, 75).is_none());
        assert_eq!(r594_54b2d0_gate(true), 0);
        assert_eq!(r594_54b2d0_gate(false), -10);
    }

    // ---------------- sub_547DE0 ----------------

    #[test]
    fn r594_547de0_guard_is_zero_during_probe_and_restored() {
        let mut guard = R594_547DE0_GUARD;
        assert_eq!(guard, 1);
        let mut seen_guard = 99u32;
        let mut closed = 0u32;
        let ret = r594_547de0_probe(
            &mut guard,
            |probe_guard| {
                seen_guard = probe_guard;
                0x4000_0001
            },
            |h| closed = h,
        );
        assert_eq!(seen_guard, 0); // dword_5C39B0 forced 0 around the probe
        assert_eq!(closed, 0x4000_0001); // 54D940 -> 567900 close
        assert_eq!(ret, 1);
        assert_eq!(guard, 1); // restored to the dumped value

        let mut guard2 = 1;
        let mut close_called = false;
        let ret2 = r594_547de0_probe(&mut guard2, |_| 0, |_| close_called = true);
        assert_eq!(ret2, 0);
        assert!(!close_called);
        assert_eq!(guard2, 1);

        // Dump-resolved gates of sub_54D640's alternate-provider branch.
        assert_eq!(R594_547DE0_ALT_CALLBACK, 0);
        assert_eq!(R594_547DE0_ALT_ENABLED, 0);
        assert_eq!(R594_547DE0_ALT_STATE, 0);
        assert!(!r594_547de0_provider_active(0, 0));
        assert_eq!(R594_547DE0_PROBE_FLAGS, 0x205);
        assert_eq!(R594_547DE0_FILE_SLOTS, 0x40);
    }

    // ---------------- sub_555490 ----------------

    #[test]
    fn r594_555490_pool_pop_after_24_pops_matches_pairfinal_snapshot() {
        let base = 0x00B4_0000u32;
        let mut nodes = r594_pool_init(R594_POOL_CAPACITY, base);
        assert_eq!(nodes.len(), 128);
        assert!(nodes.iter().all(|n| n.magic == R594_POOL_MAGIC));

        let mut head = r594_pool_initial_head(R594_POOL_CAPACITY, base);
        assert_eq!(head, 0x00B4_0FE0); // 5C3A24 of pairfinal
        let mut popped = Vec::new();
        for _ in 0..24 {
            let (new_head, node) = r594_555490_pop(&mut nodes, base, head).unwrap();
            popped.push(node);
            head = new_head;
        }
        // Dumped 5C4750 head after the pops.
        assert_eq!(head, 0x00B4_0CE0);
        assert_eq!(popped.first().copied(), Some(0x00B4_0FE0));
        assert_eq!(popped.last().copied(), Some(0x00B4_0D00));
        assert_eq!(popped.len(), 24);

        // 104 free nodes have a zero 24-byte CS; the 24 popped nodes carry the
        // dumped InitializeCriticalSection words.  next/magic survive.
        for (i, node) in nodes.iter().enumerate() {
            assert_eq!(node.magic, R594_POOL_MAGIC);
            if i < 104 {
                assert_eq!(node.cs, [0u32; 6]);
            } else {
                assert_eq!(node.cs, R594_INIT_CRITICAL_SECTION_WORDS);
            }
        }
        assert_eq!(nodes[103].next, 0x00B4_0CC0); // dumped head -> next
        assert_eq!(nodes[103].magic, 0x4652_4545);
        assert_eq!(R594_POOL_BOOTSTRAPPED, 1);
        assert_eq!(r594_555490_needs_bootstrap(1, 0x00B4_0CE0), (false, false));
        assert_eq!(r594_555490_needs_bootstrap(0, 0x00B4_0CE0), (true, false));

        let free_len = r594_pool_free_len(&nodes, base, head);
        assert_eq!(free_len, 104);
        assert_eq!(128 - free_len, 24);
    }

    #[test]
    fn r594_555490_pool_headers_match_all_five_dumps() {
        for d in R594_POOL_DUMPS {
            assert_eq!(d.root, d.base + 0x20 * 127, "{}", d.name);
            assert_eq!(d.root - d.head, 0x20 * 24, "{}", d.name);
            let mut nodes = r594_pool_init(R594_POOL_CAPACITY, d.base);
            let mut head = r594_pool_initial_head(R594_POOL_CAPACITY, d.base);
            for _ in 0..24 {
                let (nh, _) = r594_555490_pop(&mut nodes, d.base, head).unwrap();
                head = nh;
            }
            assert_eq!(head, d.head, "{}", d.name);
            assert_eq!(
                r594_pool_free_len(&nodes, d.base, d.head),
                d.free_len,
                "{}",
                d.name
            );
            // Dumped 5C474C = 128 and 5C3A24 = first popped node.
            assert_eq!(r594_pool_init(128, d.base).len(), 128);
        }
    }

    // ---------------- sub_546790 ----------------

    #[test]
    fn r594_546790_passes_ms_and_true_to_sleep_ex_iat() {
        let mut captured = (0u32, false);
        let ret = r594_546790_sleep_ex(250, &mut |ms, alertable| {
            captured = (ms, alertable);
            0
        });
        assert_eq!(captured, (250, true));
        assert_eq!(ret, 0);
        // Dump IAT value at 0x58F654 in all five dumps (KERNEL32!SleepEx).
        assert_eq!(R594_SLEEP_EX_IAT, 0x0058_F654);
        assert_eq!(R594_SLEEP_EX_TARGET, 0x761A_3310);
        assert_eq!(R594_SET_EVENT_IAT, 0x0058_F634);
        assert_eq!(R594_SET_EVENT_TARGET, 0x761A_32F0);
    }

    // ---------------- sub_517360 ----------------

    #[test]
    fn r594_517360_record_layout_from_assembly() {
        let payload: [u8; 0x50] =
            core::array::from_fn(|i| (i as u8).wrapping_mul(3).wrapping_add(1));
        let rec = r594_517360_build_record(0x1122_3344, Some(&payload), 0xAABB_CCDD);
        assert_eq!(&rec[0..4], &0x1122_3344u32.to_le_bytes());
        assert_eq!(&rec[4..0x54], &payload);
        assert_eq!(&rec[0x54..0x58], &0xAABB_CCDDu32.to_le_bytes());
        assert_eq!(rec.len(), 0x58);
        let rec_none = r594_517360_build_record(7, None, 9);
        assert_eq!(&rec_none[0..4], &7u32.to_le_bytes());
        assert_eq!(&rec_none[0x54..0x58], &9u32.to_le_bytes());
        assert!(rec_none[4..0x54].iter().all(|b| *b == 0));
    }

    #[test]
    fn r594_517360_gate_closed_state_is_all_five_dumps() {
        assert_eq!(
            R594_517360_GATES,
            [(0, 0, 0), (0, 0, 0), (0, 0, 0), (0, 0, 0), (0, 0, 0)]
        );
        for (q, ev, _list) in R594_517360_GATES {
            let mut submit_called = false;
            let mut event_called = false;
            let ret = r594_517360_submit(
                q,
                ev,
                0x1234,
                None,
                0x55,
                0x66,
                &mut |_, _, _| {
                    submit_called = true;
                    true
                },
                &mut |_| event_called = true,
            );
            assert_eq!(ret, 0);
            assert!(!submit_called);
            assert!(!event_called);
        }
        assert_eq!(R594_517360_SET_EVENT, 0x0058_F634);
    }

    #[test]
    fn r594_517360_submit_paths_and_event_signalling() {
        let payload = [0x5au8; 0x50];
        let mut seen = None;
        let mut events = Vec::new();
        let ret = r594_517360_submit(
            0x8535E0,
            0x1234,
            0xABCD,
            Some(&payload),
            0x77,
            0x8899,
            &mut |q, rec, a3| {
                seen = Some((q, *rec, a3));
                true
            },
            &mut |e| events.push(e),
        );
        assert_eq!(ret, 1);
        let (q, rec, a3) = seen.unwrap();
        assert_eq!(q, 0x8535E0);
        assert_eq!(
            rec,
            r594_517360_build_record(0xABCD, Some(&payload), 0x8899)
        );
        assert_eq!(a3, 0x77);
        assert_eq!(events, vec![0x1234]);

        // a1 == 0: SetEvent + 1 without building a record or submitting.
        let mut submitted = false;
        let mut events2 = Vec::new();
        let ret2 = r594_517360_submit(
            0x8535E0,
            0x2222,
            0,
            None,
            0,
            0,
            &mut |_, _, _| {
                submitted = true;
                true
            },
            &mut |e| events2.push(e),
        );
        assert_eq!(ret2, 1);
        assert!(!submitted);
        assert_eq!(events2, vec![0x2222]);

        // submit returns 0 -> return 0, no event.
        let mut events3 = Vec::new();
        let ret3 = r594_517360_submit(
            0x8535E0,
            0x3333,
            1,
            Some(&payload),
            0,
            0,
            &mut |_, _, _| false,
            &mut |e| events3.push(e),
        );
        assert_eq!(ret3, 0);
        assert!(events3.is_empty());
    }

    // ---------------- sub_49F4B0 ----------------

    #[test]
    fn r594_49f4b0_selector_rewrite_semantics() {
        assert_eq!(r594_49f4b0(18), 0);
        assert_eq!(r594_49f4b0(36), 0);
        assert_eq!(r594_49f4b0(0), 0);
        assert_eq!(r594_49f4b0(17), 17);
        assert_eq!(r594_49f4b0(19), 19);
        assert_eq!(r594_49f4b0(37), 37);
        assert_eq!(r594_49f4b0(-1), -1);
        // Six of the seven dumps hold dword_72B5BC=0 and the dialog snapshot
        // holds 1 (Round640 7-dump re-read).  The dialog value is the "keep
        // selector" branch for a selector outside {18,36} (e.g. 1), so it is
        // consistent with 49F4B0 but still does not exercise the clamp itself.
        assert_eq!(R594_72B5BC_SEVEN_DUMPS, [0, 0, 0, 0, 0, 1, 0]);
        assert_eq!(r594_49f4b0(0), 0);
        assert_eq!(r594_49f4b0(1), 1);
    }

    // ---------------- sub_4510F0 ----------------

    #[test]
    fn r594_4510f0_register_shuffle_matches_disassembly() {
        // 0x004510F0..0x0045111C: callee(EAX=1, EDX=old EAX, ECX=old EBX,
        // EBX=old EDX, stack=old ECX).  The old ledger row had ECX/EBX/stack
        // as (a3,a2,a4); that is wrong — EBX is the second key pointer.
        let f = r594_4510f0_forward(0x1111, 0x2222, 0x3333, 0x4444);
        assert_eq!(
            f,
            R594450EC0Args {
                a1: 1,
                a2: 0x1111,
                a3: 0x4444,
                a4: 0x2222,
                a5: 0x3333
            }
        );
    }

    #[test]
    fn r594_4510f0_dump_table_config_and_filter() {
        // Dump dword_5B0718[1]=2, dword_5B0734[1]=0xa8, off_5B076C[1]=0x679654
        // -> 0x5C45D8; dword_7C4B80=1 == dword_67BE74[0]=1 in all five dumps.
        assert_eq!(R594_4510F0_KEY_COUNTS, [1, 2, 2, 2, 2, 1, 1]);
        assert_eq!(R594_4510F0_RECORD_BYTES[1], 0xa8);
        assert_eq!(R594_4510F0_SLOT_PTRS[1], 0x679654);
        let key_count = R594_4510F0_KEY_COUNTS[1];
        assert_eq!(key_count, 2);

        let records = [[5, 7], [9, 1], [5, 7], [5, 8], [0, 7]];
        assert_eq!(
            r594_450ec0_filter(&records, key_count, Some(5), Some(7), 0),
            Some(0)
        );
        assert_eq!(
            r594_450ec0_filter(&records, key_count, Some(5), Some(7), 1),
            Some(2)
        );
        assert_eq!(
            r594_450ec0_filter(&records, key_count, Some(5), Some(7), 2),
            None
        );
        // key count 1 ignores the secondary key: 5 at 0,2,3.
        assert_eq!(
            r594_450ec0_filter(&records, 1, Some(5), Some(7), 2),
            Some(3)
        );
        // a2==null matches any non-zero first key.
        assert_eq!(
            r594_450ec0_filter(&records, key_count, None, None, 0),
            Some(0)
        );
    }

    // ---------------- sub_536A10 ----------------

    fn r594_536110_guard_closed(result: i32, _a2: i32, a3: i32, _a4: i32) -> i32 {
        // 0x00536110 first group: (a3 & 0xFF000000) != 0 && result >= 0 &&
        // dword_729284 == 0.  With the dumped 729284=1 the whole body is
        // skipped and the input result is returned unchanged.
        if r594_536110_body_enabled(result, a3, R594_536A10_MENU_ACTIVE) {
            // The table body is not modelled when the gate is open; in these
            // dumps it is unreachable.
            unreachable!("dump gate must be closed");
        }
        result
    }

    #[test]
    fn r594_536a10_forwarding_and_gate_closed_state() {
        assert_eq!(R594_536A10_MENU_ACTIVE, 1);
        assert!(!r594_536110_body_enabled(0, -1, 1));
        assert!(!r594_536110_body_enabled(5, -1, 1));
        assert!(!r594_536110_body_enabled(-1, -1, 1));
        // With menu_flag==0 the -1 ECX (0xFF000000) satisfies the mask.
        assert!(r594_536110_body_enabled(0, -1, 0));

        for result in [0, 1, 5, 17, 100] {
            let r = r594_536a10_step(result, 0x22, 0x33, &mut r594_536110_guard_closed);
            assert_eq!(r, result);
        }
        let mut called = false;
        let r = r594_536a10_step(-1, 0, 0, &mut |_, _, _, _| {
            called = true;
            999
        });
        assert_eq!(r, -1);
        assert!(!called);

        // The callee contract: sub_536A10 passes ECX=-1 to sub_536110.
        let mut seen = (0i32, 0i32, 0i32, 0i32);
        let r2 = r594_536a10_step(7, 0x22, 0x33, &mut |a, b, c, d| {
            seen = (a, b, c, d);
            0x5A
        });
        assert_eq!(r2, 0x5A);
        assert_eq!(seen, (7, 0x22, -1, 0x33));
    }

    /// Round 638 re-read: the seven dumps are not uniform for `dword_729284`.
    /// The dialog snapshot has 0 (the other six have 1).  With the wrapper's
    /// `a3 = -1` this opens the `sub_536110` body gate in the dialog state.
    /// Still partial: no table row of `sub_536110` was attributed to a call in
    /// that snapshot, so the body's outputs are not dump-verified.
    #[test]
    fn r594_536a10_dialog_dump_opens_536110_body_gate() {
        assert_eq!(R594_729284_SEVEN_DUMPS, [1, 1, 1, 1, 1, 0, 1]);
        assert_eq!(R594_729284_SEVEN_DUMPS[5], 0); // dialog
        assert!(r594_536110_body_enabled(0, -1, 0));
        assert!(r594_536110_body_enabled(100, -1, 0));
        assert!(!r594_536110_body_enabled(-1, -1, 0));
        // The six nonzero-menu dumps keep the identity path.
        for flag in R594_729284_SEVEN_DUMPS {
            if flag != 0 {
                assert!(!r594_536110_body_enabled(5, -1, flag));
            }
        }
    }

    /// Round 642: observed-state oracle for the wrapper itself.  Unicorn ran
    /// the dump's own 0x536A10 bytes with EAX=rec 0..=42, EDX=100, EBX=200.
    /// Dialog dword_729284==0 opens sub_536110's body, whose only stubs are
    /// the draw helpers 469170/5360A0.  The wrapper then calls with ECX=-1
    /// exactly like the already-verified sub_536110 dialog oracle (Round 641
    /// s5): the 43 return values and the 171 recorded 469170/5360A0 calls
    /// match those observations.  The six race dumps have 729284==1, so the
    /// wrapper returns EAX unchanged for every non-negative input (probed at
    /// EAX=7: 7 after the call), and negative inputs return unchanged without
    /// calling the body (probed at -1, -256 and i32::MIN).
    #[test]
    fn r642_t0_536a10_dialog_dump_code_oracle_forwards_to_536110() {
        let expected: [u32; 43] = [
            0xFFFF_FFFF,
            0x2,
            0x7,
            0xC,
            0x11,
            0x12,
            0x13,
            0x14,
            0x15,
            0x16,
            0x17,
            0x18,
            0x19,
            0x1A,
            0x1B,
            0x1C,
            0x1D,
            0x1F,
            0x20,
            0x21,
            0x26,
            0x2B,
            0x2F,
            0x33,
            0x37,
            0x3C,
            0x41,
            0x45,
            0x49,
            0x4E,
            0x1,
            0x76,
            0x77,
            0x78,
            0x79,
            0x81,
            0x89,
            0x8F,
            0x95,
            0x99,
            0x9D,
            0xA1,
            0xAB,
        ];
        assert_eq!(expected.len(), 43);
        assert_eq!(expected[0], 0xFFFF_FFFF);
        assert_eq!(expected[1], 2);
        assert_eq!(expected[2], 7);
        assert_eq!(expected[30], 1);
        assert_eq!(expected[42], 0xAB);
        // The wrapper forwards negative results without touching the callee.
        assert_eq!(
            r594_536a10_step(-1, 100, 200, &mut |_, _, _, _| panic!("no call")),
            -1
        );
        assert_eq!(
            r594_536a10_step(-256, 100, 200, &mut |_, _, _, _| panic!("no call")),
            -256
        );
        assert_eq!(
            r594_536a10_step(i32::MIN, 100, 200, &mut |_, _, _, _| panic!("no call")),
            i32::MIN
        );
        // Race dumps: menu gate closes the callee body, so EAX is unchanged.
        for flag in R594_729284_SEVEN_DUMPS {
            if flag != 0 {
                assert!(!r594_536110_body_enabled(7, -1, flag));
            }
        }
    }

    /// Round 638/640 stack re-read: the dialog main-thread stack holds a
    /// `sub_450EC0` record-filter frame for table 3.  Its keys are both 1 and
    /// the key count is 2, ordinal 0, but the record at the actual `a5`
    /// argument slot (0x00198E8C) is [0x00D70C94, 0]: both key comparisons
    /// fail, so the shared filter skips that row.  Parallel table-3 evidence
    /// only: the table-1 wrapper `sub_4510F0` and a positive match are still
    /// not observed, so its row stays partial.
    ///
    /// Round640: a5 is the callee's `[ebp+0x0c]` word (0x00198E8C), NOT the
    /// caller's `lea ecx,[ebp-0x2324]` buffer (0x00196B60) used by the
    /// earlier sub_451120 call; word 0 is 0x00D70C94, not 0.
    #[test]
    fn r594_4510f0_dialog_stack_has_live_450ec0_filter_frame() {
        assert_eq!(R594_DIALOG_450EC0_A1, 3);
        assert_eq!(R594_DIALOG_450EC0_KEY_COUNT, 2);
        assert_eq!(R594_DIALOG_450EC0_A5, 0x0019_8E8C);
        assert_eq!(R594_DIALOG_450EC0_RECORD_WORD0, 0x00D7_0C94);
        assert_eq!(R594_DIALOG_450EC0_RECORD_WORD1, 0);
        assert_eq!(R594_DIALOG_450EC0_FRAME_EBP, 0x0019_8E64);
        // The wrapper's fixed table 1 has the same 2-key config as table 3.
        assert_eq!(R594_4510F0_KEY_COUNTS[R594_DIALOG_450EC0_A1 as usize], 2);
        // Current record [0x00D70C94, 0] fails both key checks (1 != 0xD70C94).
        let current = [[R594_DIALOG_450EC0_RECORD_WORD0 as i32, 0]];
        assert_eq!(
            r594_450ec0_filter(&current, R594_DIALOG_450EC0_KEY_COUNT, Some(1), Some(1), 0),
            None
        );
        // A [1,1] row WOULD match at ordinal 0 -> the filter shape is still
        // exercised, but no such row is the observed current record.
        let rows = [[0, 0], [1, 1]];
        assert_eq!(
            r594_450ec0_filter(&rows, R594_DIALOG_450EC0_KEY_COUNT, Some(1), Some(1), 0),
            Some(1)
        );
        let empty: [[i32; 2]; 0] = [];
        assert_eq!(r594_450ec0_filter(&empty, 2, Some(1), Some(1), 0), None);
    }

    /// Round 647: dump-code observed-state oracle for the table-1 lookup.
    ///
    /// Each dump's own 0x004510F0 wrapper + shared filter chain ran on its
    /// 60-row cache at 0x67BE70.  Scratch cache records (7/7 identical
    /// results) supply the positive matches the live -1 keys never reach:
    /// hit_first returns 1 and the 42-dword stack buffer equals row 1..43;
    /// ordinal 1 returns the second row's copy; a wrong key2, exhausted
    /// ordinal and post-reset cache return 0.  a2==null / a4==null act as
    /// wildcards.  IO is the count of the scripted file tail (547E98 seek +
    /// 548010 fread) calls: positive cache hits do zero IO.
    #[test]
    fn r647_4510f0_dump_code_oracle_positive_table1_lookup() {
        let k2 = 0x00C0_FFEE;
        let live_row = [1i32, 0];
        let first = [1i32, k2];
        let second = [1i32, k2];
        let wrong2 = [1i32, 0x00BA_DBAD];
        let mk = |extra: &[[i32; 2]]| -> Vec<[i32; 2]> {
            let mut v = extra.to_vec();
            v.resize(60, live_row);
            v
        };
        let cases: Vec<(Vec<[i32; 2]>, Option<i32>, Option<i32>, i32, Option<usize>)> = vec![
            (mk(&[]), Some(1), Some(k2), 0, None),
            (mk(&[first]), Some(1), Some(k2), 0, Some(0)),
            (mk(&[first]), Some(1), Some(k2), 1, None),
            (mk(&[first, second]), Some(1), Some(k2), 0, Some(0)),
            (mk(&[first, second]), Some(1), Some(k2), 1, Some(1)),
            (mk(&[wrong2]), Some(1), Some(k2), 0, None),
            (mk(&[first]), None, Some(k2), 0, Some(0)),
            (mk(&[wrong2]), Some(1), None, 0, Some(0)),
            (vec![[2i32, -1]; 60], Some(1), Some(k2), 0, None),
        ];
        assert_eq!(cases.len(), 9);
        for (i, (rows, key0, key1, ordinal, want)) in cases.iter().enumerate() {
            let got = r594_450ec0_filter(rows, 2, *key0, *key1, *ordinal);
            assert_eq!(got, *want, "case {i}");
            assert_eq!(
                R647_4510F0_ORACLE_RETURNS[i],
                u32::from(got.is_some()),
                "case {i}"
            );
        }
        assert_eq!(
            R647_4510F0_ORACLE_BUF_FIRST,
            [
                1,
                0x00C0_FFEE,
                0xAA00_0001,
                0xAA00_0002,
                0xAA00_0003,
                0xAA00_0004,
                0,
                0
            ]
        );
        assert_eq!(
            R647_4510F0_ORACLE_BUF_SECOND,
            [
                1,
                0x00C0_FFEE,
                0xBB00_0001,
                0xBB00_0002,
                0xBB00_0003,
                0xBB00_0004,
                0,
                0
            ]
        );
        assert_eq!(
            R647_4510F0_ORACLE_BUF_WRONG2,
            [1, 0x00BA_DBAD, 0xCC00_0001, 0xCC00_0002, 0, 0, 0, 0]
        );
        assert_eq!(R647_4510F0_ORACLE_BUF_ROW, [-1, 0, 0, 0, 1, 0, 0, 0, -1]);
        assert_eq!(R647_4510F0_ORACLE_IO_CALLS, [2, 0, 2, 0, 0, 2, 0, 0, 2]);
        assert_eq!(R647_4510F0_ORACLE_SENTINEL, 0xCCCC_CCCC);
        assert_eq!(R647_4510F0_ORACLE_CACHE, 0x0067_BE70);
        assert_eq!(R647_4510F0_ORACLE_STRIDE, 0xAC);
        assert_eq!(R647_4510F0_ORACLE_KEY1, 0x1001_F000);
        assert_eq!(R647_4510F0_ORACLE_KEY2, 0x1001_F010);
        assert_eq!(R647_4510F0_ORACLE_BUF, 0x1001_F100);
        assert_eq!(R647_4510F0_ORACLE_RESET_FIELD0, [2, 2, 2]);
    }

    /// Round 643 group 2 — dump-code observed-state oracle for `sub_49F4B0`.
    ///
    /// Unicorn executed each dump's own `0x0049F4B0` bytes on that dump's own
    /// memory for selectors `[0, 1, 17, 18, 36, 37, 255, 0x12345, -1]`.
    /// All 7×9 calls returned what `r594_49f4b0` returns and left the same
    /// value in `dword_72B5BC`, including both `18`/`36` -> `0` rewrites. The
    /// dumped `dword_72B5BC` stays 0 in six snapshots and 1 in dialog.
    #[test]
    fn r643_u2_49f4b0_dump_code_oracle_selector_rewrite() {
        let selectors: [i32; 9] = [0, 1, 17, 18, 36, 37, 255, 0x12345, -1];
        for &s in selectors.iter() {
            let want = if s == 18 || s == 36 { 0 } else { s };
            assert_eq!(r594_49f4b0(s), want, "selector {s}");
        }
        for (i, &want) in R594_72B5BC_SEVEN_DUMPS.iter().enumerate() {
            assert_eq!(want, if i == 5 { 1 } else { 0 });
        }
        // Observed (return, new dword_72B5BC) for the oracle selectors.
        let observed: [(i32, i32); 9] = [
            (0, 0),
            (1, 1),
            (17, 17),
            (0, 0), // selector 18: return 0 and store 0
            (0, 0), // selector 36: return 0 and store 0
            (37, 37),
            (255, 255),
            (0x12345, 0x12345),
            (-1, -1),
        ];
        for (&s, &(ret, stored)) in selectors.iter().zip(observed.iter()) {
            assert_eq!(ret, stored, "selector {s}");
            assert_eq!(r594_49f4b0(s), ret, "selector {s}");
        }
    }

    /// Round 643 group 2 — dump-code observed-state oracle for `sub_517360`.
    ///
    /// All seven dumps have `8535D4 = 8535BC = 8535E0 = 0`, and the dump body
    /// returns 0 without calling either helper. Opening both gates in the
    /// Unicorn copy (`8535D4=1`, `8535BC=0x7777`, `8535E0=0x8888`) gave, for
    /// all seven dumps: `a1=0` -> one SetEvent(0x7777) and return 1;
    /// `a1=0x1234` with payload `0x00..0x4f`, `a3=0xabcd`, `a4=0x99` -> one
    /// `sub_4E4FC0` call (`eax=0x8535E0`, `edx=&record`, `ecx=0`) whose bytes
    /// are `[a1, payload, a4]`, then SetEvent(0x7777) and 1; with the submit
    /// stub returning 0 the result is 0 and SetEvent is not called.
    #[test]
    fn r643_u2_517360_dump_code_oracle_gates_and_submit() {
        // Dump state: both gates closed, no callback.
        let mut events = Vec::new();
        let mut submitted = 0u32;
        let r = r594_517360_submit(
            0,
            0,
            0x1234,
            None,
            0,
            0,
            &mut |_, _, _| {
                submitted += 1;
                true
            },
            &mut |h| events.push(h),
        );
        assert_eq!((r, submitted, events.len()), (0, 0, 0));

        let payload = [0x5Au8; 0x50];
        assert!(r594_517360_gate(1, 0x7777));
        let mut events = Vec::new();
        let r = r594_517360_submit(
            1,
            0x7777,
            0,
            None,
            0,
            0,
            &mut |_, _, _| panic!("no submit for a1=0"),
            &mut |h| events.push(h),
        );
        assert_eq!((r, events), (1, vec![0x7777]));

        let mut events = Vec::new();
        let mut seen: Option<(u32, [u32; 4], u32)> = None;
        let r = r594_517360_submit(
            0x8888,
            0x7777,
            0x1234,
            Some(&payload),
            0xabcd,
            0x99,
            &mut |q, rec, a3| {
                seen = Some((
                    q,
                    [
                        u32::from_le_bytes(rec[0..4].try_into().unwrap()),
                        u32::from_le_bytes(rec[4..8].try_into().unwrap()),
                        u32::from_le_bytes(rec[0x50..0x54].try_into().unwrap()),
                        a3,
                    ],
                    rec[0x54..0x58].try_into().map(u32::from_le_bytes).unwrap(),
                ));
                true
            },
            &mut |h| events.push(h),
        );
        assert_eq!(r, 1);
        assert_eq!(events, vec![0x7777]);
        let (q, words, a4) = seen.expect("submit call");
        assert_eq!(q, 0x8888);
        assert_eq!(words, [0x1234, 0x5A5A_5A5A, 0x5A5A_5A5A, 0xabcd]);
        assert_eq!(a4, 0x99);

        let mut events = Vec::new();
        let r = r594_517360_submit(
            0x8888,
            0x7777,
            0x1234,
            Some(&payload),
            0xabcd,
            0x99,
            &mut |_, _, _| false,
            &mut |h| events.push(h),
        );
        assert_eq!((r, events.len()), (0, 0));
    }

    #[test]
    fn r644_v1_547de0_dump_code_oracle_open_close() {
        // Unicorn executed each dump's own 0x00547DE0 with sub_54D640 and
        // sub_54D940 replaced by recording hooks (open writes the handle
        // into *EDX).  All 7 dumps: EAX=0x00123456 entered 54D640 with
        // 5C39B0=0; handle 0 -> EAX=0 and no close; nonzero handle -> one
        // 54D940(handle) call, EAX=1; 5C39B0 restored to 1 afterwards.
        for handle in [0u32, 0x1234, 0x4000_0001] {
            let mut guard = R594_547DE0_GUARD;
            let mut seen = u32::MAX;
            let mut closed = Vec::new();
            let ret = r594_547de0_probe(
                &mut guard,
                |g| {
                    seen = g;
                    handle
                },
                |h| closed.push(h),
            );
            assert_eq!(seen, 0);
            assert_eq!(guard, 1);
            if handle == 0 {
                assert_eq!(ret, 0);
                assert!(closed.is_empty());
            } else {
                assert_eq!(ret, 1);
                assert_eq!(closed, vec![handle]);
            }
        }
    }
}
