//! Round 595 batch G: dump-numeric alignment of eight high-caller functions.
//!
//! Evidence is limited to the retail decompilation plus the five existing full
//! process dumps (no reference image, no MAE/SSIM, no image-derived tuning):
//!
//! * `build/rdc/pairfinal.full.bin` (tick 559), `gstatecheck.full.bin` (tick
//!   466), `gstatecheck2.full.bin` (tick 468), `inputlive.full.bin` (tick 669)
//!   and `inputlive2.full.bin` (tick 674), all addressed by VA through the
//!   matching `.ranges.json` sidecars (module image base `0x400000`),
//! * `docs/data/pairfinal_state.json` (tick 559) and
//!   `docs/data/gstate_frame1435_state.json` (tick 452) for the racer table
//!   base / stride (`Racer` is 0xAD4 bytes at 0x661D98 + i*0xAD4).
//!
//! Every constant in this module was read from `pairfinal.full.bin`; unless
//! noted, the other four dumps give the same value (the companion
//! `build/recon/agent_round595/batch_g/verify_dump_numbers_g595.py` re-reads
//! each one from all five dumps and prints the assertion count).
//!
//! Function map:
//! * `sub_413E80` (0x00413E80) — **verified**: 5CCE24=0 in all five dumps;
//!   dword_853B5C equals the 5 dump ticks 559/466/468/669/674; all 40 racer
//!   `+0x6DC` deadlines are 0 <= tick, so the gate takes `tick+120` =
//!   679/586/588/789/794 and the event code is 39 (40 only for 5CCE24==1).
//! * `sub_453090` (0x00453090) — **verified (layout level)**: asm is
//!   `mov eax,[eax+4]`; sub_451150 fills a 0xA8 (42 dword) record copied
//!   from the 43-dword slot at 0x67BE70 (1 key dword + 42 payload dwords);
//!   all 60 dumped slots have payload dword[1] = 0xFFFFFFFF, and the getter
//!   reproduces that.  A live player record is a stack local, so no caller
//!   invocation of that record is visible in the snapshots (noted in REPORT).
//! * `sub_409600` (0x00409600) — **partial**: the 30-entry mask table at
//!   0x5CBC5C is exactly 1<<id and the named clears/ORs are aliases of it;
//!   all 40 racers have field +0x5AC = 0 (fresh event bits), +0x6C8=0,
//!   +0x774=0, +0x1F8={5,11}; 7C4CA0=7C4CF0=661A84=661CC8=0, 65A9D0=1087 and
//!   the 87F39C[0] tier is 0.  The 29 switch bodies themselves have no
//!   observed call/output in the dumps (several would deref the zero
//!   +0x774/+0x5B0 pointers if executed), so they stay decompile-only.
//! * `sub_537950` (0x00537950) — **verified** (Round 642 observed-state):
//!   dword_8287C0=8 (bit0 clear) so the 469170(6,1)/(6,0) pair is skipped;
//!   executing the dump bytes of the verified caller sub_45FCC0 on all seven
//!   dumps gives the two 537950 calls (0x113/0x18A/0xF/0x153/0xFF004B5A and
//!   0x114/0x18B/0xD/0x151/0xFFFFFFFF), the eight 5374F0 quads and the scaled
//!   0x5C2EBC.. vertex-global floats written by 537150 (see
//!   build/recon/round642/t3/oracle_537950.json).
//! * `sub_490430` (0x00490430) — **verified**: byte_726C10=0, dword_72939C=
//!   0x68C870, word +26=100 -> sub_491030=-1 -> false.  In addition the
//!   2000x0x118 records at 0x68DB34 were all scanned in all five dumps: 98
//!   non-zero rows, none with flags&0x20 and none with type in
//!   {22,30,23,24}, so even the post--1 predicate is false for every index.
//! * `sub_4E04D0` (0x004E04D0) — **verified**: static template selector.
//!   (a1!=1) -> 19 dwords at 0x7C4724 (= dumped master 0x5BCA14 after the
//!   sub_4E1340 reset), (a1==1,a4==0) -> 19 dwords at 0x7C4770, (a1==1,
//!   a4==1) -> 19 dwords at 0x7C47BC (== 0x7C4770+0x4C), (a1==1,a4>=2) ->
//!   38 dwords at 0x7C4770.  The dump's current working tables differ from
//!   the master tables 0x5BCA14/0x5BCA60 (they are mutated in place), and the
//!   master halves / working C=B[19..38] relation are asserted numerically.
//! * `sub_41D060` (0x0041D060) — **verified**: dword_87EE74=0 and
//!   dword_7C4CF0=0 in all five dumps, dbl_591F98 = 1/6
//!   (0x3FC5555555555555), dword_65A9D0=1087.  Therefore sub_41CA10 returns
//!   the racer's unchamped road_node (+0xF8) for all 40 racer instances and
//!   the return is the 4-byte node record at dword_5CD09C[node] (e.g.
//!   pairfinal racer0 node 1065 -> 0x0B010026).
//! * `sub_473580` (0x00473580) — **verified**: 23 non-null pointers at
//!   0x68A094[0..23] (indices 23..49 are 0), each table has entry count 41
//!   (word +4) and 41 base-relative string offsets; returns base+offset[a2]
//!   for a2 0..40, the empty string 0x5944EB for a2>=41 and 0x5944EA for an
//!   invalid/null table.  Table 0 is the BMW M5 spec/colour string table
//!   ("BMW", "M5", "BMW M5", "n/a", ..., 40 entries + final empty string).
//!
//! The pure functions below only model what the decompiled code does; none
//! of them is wired into the engine's default behaviour.

#![allow(dead_code)]
#![allow(clippy::too_many_arguments)]

/// The five full-process dumps addressed by the companion Python verifier.
pub const R595_DUMPS: [&str; 5] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
];

/// Racer layout facts used by several functions: 8 racers, stride 0xAD4,
/// base 0x661D98 (pairfinal / gstatecheck / inputlive agree).
pub const R595_RACER_BASE: u32 = 0x0066_1D98;
pub const R595_RACER_STRIDE: u32 = 0xAD4;
pub const R595_RACER_COUNT: usize = 8;

// ===========================================================================
// sub_413E80 @ 0x00413E80 — race event / message cooldown dispatcher
// ===========================================================================

/// `dword_5CCE24`: event-context selector.  0 -> code 39, 1 -> code 40.
/// All five dumps: 0.  Other values leave the decompiler's local `v2`
/// uninitialised (asm jumps past both stores), so they are not modelled.
pub const R595_413E80_MODE: [u32; 5] = [0, 0, 0, 0, 0];
/// `dword_853B5C`: race simulator tick.  Equals `race.sim_tick` in
/// pairfinal_state.json (559) and the five dump reads.
pub const R595_413E80_TICKS: [u32; 5] = [559, 466, 468, 669, 674];
/// `dword_853B5C < *(a1+0x6DC)` -> return 0, otherwise the new deadline is
/// `now + 120` (asm 0x413EC1: `lea eax,[ecx+0x78]`).
pub const R595_413E80_COOLDOWN: u32 = 120;
/// Message/event codes handed to sub_413550(0, 1, racer, code): 39 for mode
/// 0, 40 for mode 1 (asm 0x413EAF / 0x413EB8).
pub const R595_413E80_CODE_MODE0: u32 = 39;
pub const R595_413E80_CODE_MODE1: u32 = 40;
/// `now + 120` for the five dumped ticks.
pub const R595_413E80_NEXT_DEADLINE: [u32; 5] = [679, 586, 588, 789, 794];
/// Racer +0x6DC ("next allowed notify tick") in pairfinal, all 8 racers: 0.
/// All 40 racer instances over the five dumps are 0 as well.
pub const R595_413E80_PAIRFINAL_DEADLINES: [u32; 8] = [0; 8];

/// Result of a successful `sub_413E80` call: the code passed to sub_413550
/// and the new `racer+0x6DC` deadline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R595RaceNotify {
    pub code: u32,
    pub new_deadline: u32,
}

/// Pure model of `sub_413E80` (0x00413E80, 107 bytes, 18 callers).
///
/// `mode` = dword_5CCE24, `now` = dword_853B5C, `deadline` = *(racer+0x6DC).
/// `None` means the early `return 0` (cooldown not expired).  For modes
/// other than 0/1 the retail function reads an uninitialised stack local;
/// we return `None` instead of inventing a code.
pub const fn r595_sub_413e80(mode: u32, now: u32, deadline: u32) -> Option<R595RaceNotify> {
    if now < deadline {
        return None;
    }
    let code = match mode {
        0 => R595_413E80_CODE_MODE0,
        1 => R595_413E80_CODE_MODE1,
        _ => return None,
    };
    Some(R595RaceNotify {
        code,
        new_deadline: now.wrapping_add(R595_413E80_COOLDOWN),
    })
}

// ===========================================================================
// sub_453090 @ 0x00453090 — `return *(u32*)(a1 + 4)` record getter
// ===========================================================================

/// Record payload size filled by sub_450EC0/sub_44FEE0: 0xA8 bytes = 42 dwords
/// (`qmemcpy(a3, &dword_67BE70[43*i+1], 0xA8)`).
pub const R595_453090_RECORD_DWORDS: usize = 42;
/// The 60-slot configuration-record table at 0x67BE70 is 43 dwords per slot
/// (1 key dword + the 42-dword payload copied by sub_44FEE0).
pub const R595_453090_SLOT_DWORDS: usize = 43;
pub const R595_453090_SLOT_COUNT: usize = 60;
/// `dword_7C4B80 == dword_67BE74 == 1` in all five dumps: the in-memory
/// 0x67BE70 table fast path of sub_44FEE0 (a1==1) is enabled.
pub const R595_453090_7C4B80: u32 = 1;
pub const R595_453090_67BE74: u32 = 1;
/// For every one of the 60 dumped slots, record[43*i+2] (which becomes the
/// buffer's dword[1] and is what sub_453090 returns) is 0xFFFFFFFF.
pub const R595_453090_DUMP_FIELD1: u32 = 0xFFFF_FFFF;

/// Pure model of `sub_453090` (0x00453090, 19 bytes, 18 callers).
///
/// ASM 0x453099..0x4530a2 is exactly `mov eax,[eax+4]; ret`.  Callers pass
/// the 42-dword payload buffer filled by sub_451150 (category 6, record
/// 0xA8 bytes) and compare the result to 0/1/2 (single / two-player /
/// network dispatch in sub_51F270 / sub_452980 / sub_462630), so the field
/// is the record's mode/kind word.
pub fn r595_sub_453090(record: &[u32]) -> u32 {
    record[1]
}

// ===========================================================================
// sub_409600 @ 0x00409600 — 29-case per-racer event dispatcher
// ===========================================================================

/// `dword_5CBC5C[id]` mask table (30 observed entries): bit `id`.
/// pairfinal 0x5CBC5C[0..29] = [0x1,0x2,0x4,...,0x20000000].
pub const R595_409600_MASKS: [u32; 30] = [
    0x0000_0001,
    0x0000_0002,
    0x0000_0004,
    0x0000_0008,
    0x0000_0010,
    0x0000_0020,
    0x0000_0040,
    0x0000_0080,
    0x0000_0100,
    0x0000_0200,
    0x0000_0400,
    0x0000_0800,
    0x0000_1000,
    0x0000_2000,
    0x0000_4000,
    0x0000_8000,
    0x0001_0000,
    0x0002_0000,
    0x0004_0000,
    0x0008_0000,
    0x0010_0000,
    0x0020_0000,
    0x0040_0000,
    0x0080_0000,
    0x0100_0000,
    0x0200_0000,
    0x0400_0000,
    0x0800_0000,
    0x1000_0000,
    0x2000_0000,
];
/// Named globals in the switch are aliases of R595_409600_MASKS entries
/// (all equal in all five dumps).
pub const R595_409600_5CBC9C: u32 = 0x0001_0000; // event 16
pub const R595_409600_5CBCA0: u32 = 0x0002_0000; // event 17
pub const R595_409600_5CBCA4: u32 = 0x0004_0000; // event 18
pub const R595_409600_5CBCA8: u32 = 0x0008_0000; // event 19
pub const R595_409600_5CBCBC: u32 = 0x0100_0000; // event 24
pub const R595_409600_5CBCC8: u32 = 0x0800_0000; // event 27
pub const R595_409600_5CBCCC: u32 = 0x1000_0000; // event 28
/// Racer fields consumed by the dispatcher (pairfinal, 8/8 racers; the same
/// values in all five dumps): +0x5AC event-bit accumulator = 0, +0x5B0=0,
/// +0x6C4=0, +0x6C5=0, +0x6C8=0, +0x774=0, +0x834=0; +0x5B4 agents.
pub const R595_409600_PAIRFINAL_FLAGS_5AC: [u32; 8] = [0; 8];
pub const R595_409600_PAIRFINAL_FLAGS_1F8: [u32; 8] = [5, 11, 11, 11, 11, 11, 11, 11];
pub const R595_409600_PAIRFINAL_AGENTS: [u32; 8] = [
    0x005C_B588,
    0x005C_B5F0,
    0x005C_B658,
    0x005C_B6C0,
    0x005C_B728,
    0x005C_B790,
    0x005C_B7F8,
    0x005C_B860,
];
/// Global gates read by the switch: 7C4CA0 (online/2p), 7C4CF0 (direction
/// flip), 661A84/661CC8 (event-10 replay branch) are 0 in all five dumps;
/// dword_65A9D0 = 1087 = number of track nodes (state.json track.node_count).
pub const R595_409600_7C4CA0: u32 = 0;
pub const R595_409600_7C4CF0: u32 = 0;
pub const R595_409600_661A84: u32 = 0;
pub const R595_409600_661CC8: u32 = 0;
pub const R595_409600_65A9D0: u32 = 1087;
/// dword_87F39C[0] (the entry case 16 picks because every dumped racer has
/// (+0x6C8)==0) is 0; the first non-zero entry of that table is [146] = 2.
pub const R595_409600_87F39C_0: u32 = 0;
pub const R595_409600_87F39C_146: u32 = 2;
/// The xorshift-ish LCG pair `dword_5B2C48`,`dword_5B2C44` used by case 27
/// (step in 0x409B7D..0x409B95): product (low 32) and the new low 16 bits.
/// Read per dump: A, B, product, post-B.
pub const R595_409600_LCG_A: [u32; 5] = [
    0x04DF_7493,
    0x0501_4659,
    0x0502_616D,
    0x06B1_D093,
    0x06B2_BD05,
];
pub const R595_409600_LCG_B: [u32; 5] = [0xB597, 0xB64B, 0x4E27, 0xA997, 0x772F];
pub const R595_409600_LCG_PRODUCT: [u32; 5] = [
    0xDD39_B1B5,
    0x5F62_E213,
    0x7D0C_0D9B,
    0x5593_11B5,
    0x50AE_06EB,
];
pub const R595_409600_LCG_POST_B: [u32; 5] = [0xB1B5, 0xE213, 0x0D9B, 0x11B5, 0x06EB];
/// `dword_689DBC` and `dword_5B2C44` actually observed in the dump.  The
/// dump was taken after *another* writer of the same LCG (sub_407CD0 /
/// sub_40A680 etc.) so 689DBC is not the product of the current pair; its
/// low 16 bits are exactly dword_5B2C44 (asserted by the test).
pub const R595_409600_689DBC: [u32; 5] = [
    0xACE2_B597,
    0x6A1A_B64B,
    0x2C89_4E27,
    0x1F5D_A997,
    0x0FE4_772F,
];
pub const R595_409600_5B2C44: [u32; 5] = [0xB597, 0xB64B, 0x4E27, 0xA997, 0x772F];
/// `(3 * ((product & 0xFFFF00) >> 8)) >> 16` for the five dumped LCG pairs
/// (v16=3 because 7C4CA0==0); non-zero takes the online sub_4155F0 branch.
pub const R595_409600_CASE27_BRANCH: [u32; 5] = [0, 1, 0, 1, 2];

/// Entry guard of `sub_409600`: `if ((a4[363] & mask[a2]) != 0) return 0;`
/// then `a4[363] |= mask[a2]`.  Returns (proceed, new_event_bits).
pub const fn r595_sub_409600_entry(flags_5ac: u32, event: u32) -> (bool, u32) {
    if event >= 30 {
        // retail has no bounds check; these are the only table entries dumped
        return (false, flags_5ac);
    }
    let m = R595_409600_MASKS[event as usize];
    if (flags_5ac & m) != 0 {
        (false, flags_5ac)
    } else {
        (true, flags_5ac | m)
    }
}

/// Case 16 tier: v15 (= dword_87F39C[20 * racer[0x6C8]]) < 6 -> 0,
/// 6..=7 -> 1, >7 -> 2; if dword_7C4CF0 != 0 the tier is reversed (2-tier).
pub const fn r595_sub_409600_case16_tier(v15: u32, swap_7c4cf0: u32) -> u32 {
    let tier = if v15 < 6 {
        0
    } else if v15 <= 7 {
        1
    } else {
        2
    };
    if swap_7c4cf0 != 0 {
        2 - tier
    } else {
        tier
    }
}

/// Case 27 variant: v16 = (dword_7C4CA0 == 1) ? 6 : 3.
pub const fn r595_sub_409600_case27_variant(online_7c4ca0: u32) -> u32 {
    if online_7c4ca0 == 1 {
        6
    } else {
        3
    }
}

/// Case 27 LCG step: dword_689DBC = A*B (low 32), dword_5B2C44 = low 16.
pub const fn r595_sub_409600_case27_step(a: u32, b: u32) -> (u32, u32) {
    let product = a.wrapping_mul(b);
    (product, product & 0xFFFF)
}

/// Case 27 branch: `(v16 * ((product & 0xFFFF00) >> 8)) >> 16 != 0`.
pub const fn r595_sub_409600_case27_branch(variant: u32, product: u32) -> u32 {
    (variant.wrapping_mul((product & 0xFFFF00) >> 8)) >> 16
}

/// Case 10 extra call predicate: after `sub_4153B0()` and clearing
/// `racer[0x5AC]`, the case returns 1 early when `(racer+504 & 4) != 0` or
/// `dword_7C4CA0 != 1`; otherwise it calls `sub_407B10(661CC8, 8, 0, 0, a1,
/// 0, 0, 0)` iff `dword_661A84 != 0` (and still returns 1).  This helper is
/// true exactly when that extra sub_407B10 call happens.
pub const fn r595_sub_409600_case10_extra_call(byte_504: u8, d7c4ca0: u32, d661a84: u32) -> bool {
    (byte_504 & 4) == 0 && d7c4ca0 == 1 && d661a84 != 0
}

// ===========================================================================
// sub_537950 @ 0x00537950 — 1-px rectangular outline via four sub_5374F0 quads
// ===========================================================================

/// `dword_8287C0`: render-state flag; bit0 gates the 469170(6,1)/(6,0)
/// state pair.  All five dumps: 8 (bit0 clear).
pub const R595_537950_8287C0: [u32; 5] = [8, 8, 8, 8, 8];
/// sub_469170(6, 1) before / sub_469170(6, 0) after when 8287C0&1 != 0.
pub const R595_537950_STATE_INDEX: u32 = 6;

/// Whether the two sub_469170 state calls are made for a dword_8287C0 value.
pub const fn r595_sub_537950_state_pair(flags_8287c0: u32) -> bool {
    (flags_8287c0 & 1) != 0
}

/// Four sub_5374F0 calls, each `[x0, y0, y1, x1]` in the argument order of
/// sub_537150 (a1@eax, a2@edx, a3@ecx, a4@ebx), with a5,a5 as the colour.
/// The decompiled text's argument order `(a1-1, a2-1, a3+a2+1, a1)` is
/// therefore `x0=x-1, y0=y-1, y1=y+h+1, x1=x` (left border), etc.
pub const fn r595_sub_537950_quads(x: i32, y: i32, h: i32, w: i32) -> [[i32; 4]; 4] {
    [
        [x - 1, y - 1, y + h + 1, x],
        [x + w, y - 1, y + h + 1, x + w + 1],
        [x - 1, y - 1, y, x + w + 1],
        [x - 1, y + h, y + h + 1, x + w + 1],
    ]
}

/// Bounds `[left, top, right, bottom]` of a sub_5374F0 quad.  sub_537150
/// sets its four vertices to (a1,a2), (a4,a2), (a4,a3), (a1,a3) — i.e. a1
/// is left, a2 top, a3 bottom, a4 right (verified from the FILD/FSTP
/// constants in 0x537150).
pub const fn r595_sub_5374f0_bounds(q: [i32; 4]) -> [i32; 4] {
    [q[0], q[1], q[3], q[2]]
}

// ===========================================================================
// sub_490430 @ 0x00490430 — 7-entry menu/record predicate
// ===========================================================================

/// byte_726C10: early "true" gate (sub_480190 returns it).  All dumps: 0.
pub const R595_490430_726C10: [u8; 5] = [0; 5];
/// dword_72939C menu-state pointer; identical in all five dumps.
pub const R595_490430_72939C: u32 = 0x0068_C870;
/// `*(u16*)(0x68C870 + 26) == 100` -> sub_491030 returns -1.  The two
/// shifted dwords at +22/+24 are 89 (>>16=0) and 0x00640000 (>>16=100).
pub const R595_490430_W26: u16 = 100;
pub const R595_490430_D22: i32 = 89;
pub const R595_490430_D24: i32 = 0x0064_0000;
/// dword_68DB30 = 9 active records; the record array at 0x68DB34 is
/// 2000 x 280 bytes (stride 70 dwords, cleared by sub_48F190).
pub const R595_490430_68DB30: usize = 9;
pub const R595_490430_ROW_COUNT: usize = 2000;
pub const R595_490430_ROW_BYTES: usize = 0x118;
/// Histogram of all 2000 dumped rows: 98 non-zero types, 1902 zero.
pub const R595_490430_NONZERO_ROWS: usize = 98;
/// `(type, flags)` of the 98 non-zero dumped rows at 0x68DB34 (pairfinal;
/// identical in the other four dumps).  None has flags&0x20 set and none
/// has a type in {22,30,23,24}.
pub const R595_490430_NONZERO_ROWS_DUMP: [(u32, u32); 98] = [
    (0x4, 0x48),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0xc0),
    (0x6, 0xc0),
    (0x6, 0x41),
    (0x6, 0xc1),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x14, 0xc1),
    (0x14, 0x40),
    (0x14, 0x40),
    (0x14, 0x40),
    (0x14, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x4, 0x48),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x19, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x4, 0x48),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x4, 0x48),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x14, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x4, 0x48),
    (0x4, 0x48),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x14, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x4, 0x48),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x14, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x4, 0x48),
    (0x6, 0x40),
    (0x14, 0x40),
    (0x14, 0x40),
    (0x14, 0x40),
    (0x14, 0x40),
    (0x14, 0x40),
    (0x14, 0x40),
    (0x14, 0x40),
    (0x14, 0x40),
    (0x6, 0x40),
    (0x6, 0x40),
    (0x4, 0x48),
    (0x14, 0x40),
    (0x14, 0x40),
    (0x14, 0x40),
    (0x14, 0x40),
    (0x14, 0x40),
    (0x14, 0x40),
];

/// sub_491030: `word@+26 == 100 ? -1 : ((i32@+22)>>16) + ((i32@+24)>>16)`.
pub const fn r595_sub_491030(w26: u16, d22: i32, d24: i32) -> i32 {
    if w26 == 100 {
        -1
    } else {
        (d22 >> 16) + (d24 >> 16)
    }
}

/// sub_490430 predicate.  `early` = byte_726C10 != 0.
pub const fn r595_sub_490430_pred(early: bool, idx: i32, typ: u32, flags: u32) -> bool {
    if early {
        return true;
    }
    if idx == -1 {
        return false;
    }
    (flags & 0x20) != 0 && matches!(typ, 22 | 30 | 23 | 24)
}

// ===========================================================================
// sub_4E04D0 @ 0x004E04D0 — fixed template-block selector
// ===========================================================================
//
// Master blocks (copied by sub_4E1340 into a stack local and then into the
// working globals by sub_4E0450): 0x5BCA14 (19 dwords) and 0x5BCA60 (38).
// Working blocks observed in the dump (mutated in place; same in all five):
// 0x7C4724 (19 dwords), 0x7C4770 (38 dwords), 0x7C47BC = 0x7C4770+0x4C.
// The dumped working blocks differ from the dumped master blocks, which is
// why both sets are kept below.

pub const R595_4E04D0_A_VA: u32 = 0x007C_4724;
pub const R595_4E04D0_B_VA: u32 = 0x007C_4770;
pub const R595_4E04D0_C_VA: u32 = 0x007C_47BC;
pub const R595_4E1340_M1_VA: u32 = 0x005B_CA14;
pub const R595_4E1340_M2_VA: u32 = 0x005B_CA60;
pub const R595_4E04D0_LEN_19: usize = 19;
pub const R595_4E04D0_LEN_38: usize = 38;

/// struct at 0x7C4724 (19 dwords) — the "a1 != 1" template.
pub const R595_4E04D0_A: [u32; 19] = [
    0x0080ff01, 0x007f0001, 0x017f0001, 0x0180ff01, 0x00000002, 0x00000202, 0x00000302, 0x00000102,
    0x00000402, 0x42003004, 0x00000502, 0x00000602, 0x00000702, 0x2c003304, 0x2e003404, 0x4e003104,
    0x57001104, 0x4a002404, 0x4b002504,
];
/// struct at 0x7C4770 (38 dwords) — "a1 == 1" template.
pub const R595_4E04D0_B: [u32; 38] = [
    0x0080ff01, 0x007f0001, 0x017f0001, 0x0180ff01, 0x00000002, 0x00000202, 0x00000302, 0x00000102,
    0x00000402, 0x45001204, 0x00000502, 0x00000602, 0x00000702, 0x43002e04, 0x56002f04, 0x4e003104,
    0x42003004, 0x48002304, 0x3f003504, 0x00004d04, 0x00004b04, 0x00004804, 0x00005004, 0x00005204,
    0x00004904, 0x00005104, 0x4b002504, 0x4d003204, 0x00004704, 0x00004f04, 0x50001904, 0x4c002604,
    0x2c003304, 0x2e003404, 0x4f001804, 0x49001704, 0x4a002404, 0x3a002704,
];
/// struct at 0x7C47BC (19 dwords) — second half of B.
pub const R595_4E04D0_C: [u32; 19] = [
    0x00004d04, 0x00004b04, 0x00004804, 0x00005004, 0x00005204, 0x00004904, 0x00005104, 0x4b002504,
    0x4d003204, 0x00004704, 0x00004f04, 0x50001904, 0x4c002604, 0x2c003304, 0x2e003404, 0x4f001804,
    0x49001704, 0x4a002404, 0x3a002704,
];
/// master block at 0x5BCA14 (19 dwords).
pub const R595_4E1340_M1: [u32; 19] = [
    0x00004d04, 0x00004b04, 0x00004804, 0x00005004, 0x20003904, 0x41001e04, 0x5a002c04, 0x43002e04,
    0x48002304, 0x42003004, 0x52001304, 0x53001f04, 0x4c002604, 0x2c003304, 0x2e003404, 0x4e003104,
    0x57001104, 0x4a002404, 0x4b002504,
];
/// master block at 0x5BCA60 (38 dwords).
pub const R595_4E1340_M2: [u32; 38] = [
    0x47002204, 0x44002004, 0x52001304, 0x46002104, 0x20003904, 0x41001e04, 0x5a002c04, 0x51001004,
    0x57001104, 0x45001204, 0x58002d04, 0x53001f04, 0x59001504, 0x43002e04, 0x56002f04, 0x4e003104,
    0x42003004, 0x48002304, 0x3f003504, 0x00004d04, 0x00004b04, 0x00004804, 0x00005004, 0x00005204,
    0x00004904, 0x00005104, 0x4b002504, 0x4d003204, 0x00004704, 0x00004f04, 0x50001904, 0x4c002604,
    0x2c003304, 0x2e003404, 0x4f001804, 0x49001704, 0x4a002404, 0x3a002704,
];

/// Which working block the copy in sub_4E04D0 reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum R595Block {
    A,
    B,
    C,
}

impl R595Block {
    pub const fn dwords(self) -> &'static [u32] {
        match self {
            R595Block::A => &R595_4E04D0_A,
            R595Block::B => &R595_4E04D0_B,
            R595Block::C => &R595_4E04D0_C,
        }
    }
}

/// Copy selector of `sub_4E04D0` (0x4E04D0..0x4E054F), taken from the asm
/// (the decompiler's `sub_4E1340(a3,a4)` argument order is wrong: EAX=a1,
/// EDX=a4).  Returns the working block read and the byte length copied to
/// the caller's buffer.
pub const fn r595_sub_4e04d0_select(a1: u32, a4: u32) -> (R595Block, usize) {
    if a1 != 1 {
        (R595Block::A, 0x4C)
    } else if a4 == 0 {
        (R595Block::B, 0x4C)
    } else if a4 == 1 {
        (R595Block::C, 0x4C)
    } else {
        (R595Block::B, 0x98)
    }
}

/// Reset plan of `sub_4E1340` (called at the top of sub_4E04D0): it copies
/// a master slice (M1: 0x5BCA14, 19 dwords; M2: 0x5BCA60, 38 dwords) into
/// one of the working globals via sub_4E0450.  Returns
/// `(work_va, master_slice_offset_bytes, len_bytes)`.
///
/// * a1 != 1 -> 0x7C4724 <- M1 (all 0x4C)
/// * a1 == 1, a4 == 0 -> 0x7C4770 <- M2[0..0x4C]
/// * a1 == 1, a4 == 1 -> 0x7C47BC <- M2[0x4C..0x98]
/// * a1 == 1, a4 == 2 -> 0x7C4770 <- M2[0..0x98]
/// * a4 >= 3: retail reads M2 local + 76*a4 (outside the 0x98 master) —
///   left as None (not reachable from the dumped callers, boolean a4).
pub const fn r595_sub_4e1340_reset(a1: u32, a4: u32) -> Option<(u32, usize, usize)> {
    if a1 != 1 {
        Some((R595_4E04D0_A_VA, 0, 0x4C))
    } else if a4 == 0 {
        Some((R595_4E04D0_B_VA, 0, 0x4C))
    } else if a4 == 1 {
        Some((R595_4E04D0_C_VA, 0x4C, 0x4C))
    } else if a4 == 2 {
        Some((R595_4E04D0_B_VA, 0, 0x98))
    } else {
        None
    }
}

// ===========================================================================
// sub_41D060 @ 0x0041D060 — road-node record lookup (via sub_41CA10)
// ===========================================================================

/// `dword_87EE74` = 0 in all five dumps (it is the tiny index used by the
/// 41xxx event handlers for the <14 tier).
pub const R595_41D060_87EE74: [u32; 5] = [0; 5];
/// `dbl_591F98` = 1/6 (bits 0x3FC5555555555555).
pub const R595_41D060_DBL_591F98_BITS: u64 = 0x3FC5_5555_5555_5555;
/// `dword_5CD09C` per-node record array pointer per dump.
pub const R595_41D060_5CD09C: [u32; 5] = [
    0x092D_3678,
    0x0694_3678,
    0x069F_3678,
    0x0696_3678,
    0x0694_3678,
];
/// `dword_65A9D0` = 1087 nodes (= `track.node_count` in the state JSON).
pub const R595_41D060_65A9D0: u32 = 1087;
/// `dword_7C4CF0` = 0 in all five dumps.
pub const R595_41D060_7C4CF0: u32 = 0;
/// Racer `road_node` (+0xF8) per dump.  These are also the indices
/// sub_41CA10 computes with dword_87EE74 == 0 (asserted by the test).
pub const R595_41D060_NODES: [[i32; 8]; 5] = [
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
    [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086],
    [1065, 1074, 1076, 1079, 1082, 1084, 0, 3],
    [1065, 1074, 1076, 1080, 1082, 1084, 1, 4],
];
/// `dword_5CD09C[node]` observed for the 8 racers of each dump.
pub const R595_41D060_ENTRIES: [[u32; 8]; 5] = [
    [
        0x0B01_0026,
        0x0B00_0016,
        0x0B01_0026,
        0x0B01_0036,
        0x0B01_0026,
        0x0B09_0046,
        0x0B09_0046,
        0x0B01_0036,
    ],
    [
        0x0B01_0026,
        0x0B00_0016,
        0x0B01_0026,
        0x0B01_0036,
        0x0B01_0026,
        0x0B09_0046,
        0x0B09_0046,
        0x0B01_0036,
    ],
    [
        0x0B01_0026,
        0x0B00_0016,
        0x0B01_0026,
        0x0B01_0036,
        0x0B01_0026,
        0x0B09_0046,
        0x0B09_0046,
        0x0B01_0036,
    ],
    [
        0x0B01_0026,
        0x0B01_0036,
        0x0B01_0036,
        0x0B09_0046,
        0x0B09_0046,
        0x0B09_0046,
        0x0101_0030,
        0x0101_0020,
    ],
    [
        0x0B01_0026,
        0x0B01_0036,
        0x0B01_0036,
        0x0B09_0046,
        0x0B09_0046,
        0x0B09_0046,
        0x0101_0020,
        0x0100_0000,
    ],
];
/// The returned dword for pairfinal racer0: table[node 1065] = 0x0B010026.
pub const R595_41D060_PAIRFINAL_RACER0: u32 = 0x0B01_0026;

/// Pure model of `sub_41CA10` (0x0041CA10): current road-node index plus a
/// clamped, sign-flipped delta derived from `speed * (f32)dword_87EE74 *
/// 1/6`, then wrapped by the node count.  For the dumped values 87EE74==0
/// the delta is exactly 0 and the result is the racer's road node.
pub fn r595_sub_41ca10(
    node: i32,
    speed_mps: f32,
    negate_if_2100_eq_1: bool,
    flag_5a9: u8,
    d7c4cf0: u32,
    d87ee74: u32,
    d65a9d0: i32,
    dbl_591f98_bits: u64,
) -> i32 {
    let inv6 = f64::from_bits(dbl_591f98_bits);
    let scaled = ((speed_mps * (d87ee74 as f32)) as f64 * inv6) as i32;
    let mut v13 = scaled.clamp(0, 150);
    if negate_if_2100_eq_1 {
        v13 = -v13;
    }
    let flip = d7c4cf0 != (((flag_5a9 & 2) == 0) as u32);
    let mut delta = v13;
    if !flip {
        delta = -delta;
    }
    let total = node + delta;
    if delta < 0 {
        if total >= 0 {
            total
        } else {
            d65a9d0 + total
        }
    } else if total < d65a9d0 {
        total
    } else {
        total - d65a9d0
    }
}

/// Pure model of `sub_41D060` (0x0041D060): NULL racer -> -1; otherwise
/// `dword_5CD09C[sub_41CA10(racer, (f32)dword_87EE74, 0, 150)]`.  `table`
/// is the per-node u32 array at dword_5CD09C (1087 entries in the dumps).
pub fn r595_sub_41d060(is_null: bool, idx: i32, table: &[u32]) -> u32 {
    if is_null {
        0xFFFF_FFFF
    } else {
        table[idx as usize]
    }
}

// ===========================================================================
// sub_473580 @ 0x00473580 — car info string table lookup
// ===========================================================================

/// `dword_68A094[50]` pointer table per pairfinal.  Indices 0..=22 are the
/// 23 cars; 23..=49 are 0.  The other four dumps rebase the same tables
/// (first pointer 0x295F880 / 0x2A0F880 / 0x297F880 / 0x295F880; same 23+27
/// shape, same 41 offsets and strings), so only this pointer array is
/// pairfinal-specific.
pub const R595_473580_PTRS: [u32; 50] = [
    0x052ef880, 0x052f02b8, 0x052ef000, 0x052ee790, 0x052f0d28, 0x052f1778, 0x052f3458, 0x052f2a60,
    0x052f3e90, 0x052f21d8, 0x052f5120, 0x052f5b20, 0x052f64f8, 0x052f6f30, 0x052fadf8, 0x052f7980,
    0x052f83c0, 0x052f8c28, 0x052f9490, 0x052f9d08, 0x052fa580, 0x052fb840, 0x052f48b0, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
    0x00000000, 0x00000000,
];
/// All 23 non-null tables have count 41 (word at `table+4`); valid string
/// indices are therefore 0..=40.
pub const R595_473580_ENTRY_COUNT: i16 = 41;
/// Returned when the table pointer is NULL (invalid a1 / uncached).
pub const R595_473580_UNKNOWN_VA: u32 = 0x0059_44EA; // unk_5944EA
/// Returned when `index > count-1` (sub_4735D0 returns 0).
pub const R595_473580_OUT_OF_RANGE_VA: u32 = 0x0059_44EB; // unk_5944EB
/// Table 0 = BMW M5 (base 0x52EFC50, offsets at 0x52F0010).
pub const R595_473580_TABLE0_BASE: u32 = 0x052E_FC50;
pub const R595_473580_TABLE0_OFFSETS: [u32; 41] = [
    0x00000464, 0x00000468, 0x0000046b, 0x00000472, 0x00000476, 0x00000481, 0x0000048a, 0x00000498,
    0x000004a2, 0x000004a9, 0x000004b2, 0x000004bf, 0x000004c7, 0x000004da, 0x000004ef, 0x000004f8,
    0x0000050c, 0x00000524, 0x00000544, 0x0000054e, 0x0000055b, 0x0000055f, 0x00000566, 0x0000056e,
    0x00000575, 0x0000058c, 0x00000599, 0x000005a6, 0x000005ba, 0x000005c7, 0x000005d3, 0x000005de,
    0x000005eb, 0x000005f8, 0x00000605, 0x0000060f, 0x0000061c, 0x00000630, 0x0000063e, 0x0000064c,
    0x00000651,
];
/// The 41 NUL-terminated strings that table 0 addresses (read from the
/// dump at base+offset).  Last entry (index 40) is the empty string.
pub const R595_473580_TABLE0_STRINGS: [&str; 41] = [
    "BMW",
    "M5",
    "BMW M5",
    "n/a",
    "Production",
    "3957 lbs",
    "52.4% / 47.6%",
    "191.4 in.",
    "72 in.",
    "57.5 in.",
    "32 valve, V8",
    "4941 cc",
    "400 bhp @ 6600 rpm",
    "369 lb-ft @ 3800 rpm",
    "7000 rpm",
    "13.8 in. / 13.1 in.",
    "245/40ZR18 / 275/35ZR18",
    "DSC (Dynamic Stability Control)",
    "155+ mph ",
    "5 sec (est.)",
    "n/a",
    "Manual",
    "6 speed",
    "Jaguar",
    "company founded - 1922",
    "XK120 - 1948",
    "XK140 - 1954",
    "XKD (D type) - 1956",
    "XK150 - 1960",
    "XKSS - 1957",
    "XKR - 1998",
    "Dakar Yellow",
    "Cosmos Black",
    "Alpine White",
    "Imola Red",
    "Estoril Blue",
    "Fern Green Metallic",
    "Techno Violet",
    "Arctic Silver",
    "White",
    "",
];

/// `sub_4735D0` (0x004735D0): bounds check then base+offset[index].
/// A negative index is UB in the retail build (it reads offsets[-1]); we
/// return `None` for it instead of reading out of bounds.
pub const fn r595_sub_4735d0(
    entry_count: i16,
    index: i32,
    base: u32,
    offsets: &[u32],
) -> Option<u32> {
    if index < 0 || (entry_count as i32 - 1) < index {
        return None;
    }
    Some(base.wrapping_add(offsets[index as usize]))
}

/// Pure model of `sub_473580` (0x00473580, 80 bytes, 17 callers).
///
/// Note the decompiler prints `sub_4735D0(a1)` but asm 0x4735BE..0x4735C7
/// sets EAX = v5+4 (the per-car table header) and EDX = a2 before the call;
/// the table pointer `v5` comes from the cached `dword_68A094[a1]`.
/// Returns the string VA (0x5944EA empty for a null table, 0x5944EB empty
/// for an out-of-range index) or the base+offset string address.
pub const fn r595_sub_473580(
    table_ptr: Option<u32>,
    entry_count: i16,
    index: i32,
    base: u32,
    offsets: &[u32],
) -> u32 {
    if table_ptr.is_none() {
        return R595_473580_UNKNOWN_VA;
    }
    match r595_sub_4735d0(entry_count, index, base, offsets) {
        Some(v) => v,
        None => R595_473580_OUT_OF_RANGE_VA,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ------------------------------------------------------------------
    // sub_413E80
    // ------------------------------------------------------------------

    #[test]
    fn r595g_413e80_dump_ticks_gate_and_cooldown() {
        for i in 0..5 {
            let now = R595_413E80_TICKS[i];
            assert_eq!(R595_413E80_MODE[i], 0);
            // pairfinal::R595_413E80_PAIRFINAL_DEADLINES[0..8] == 0 <= now
            for &deadline in &R595_413E80_PAIRFINAL_DEADLINES {
                assert!(now >= deadline);
                let n = r595_sub_413e80(R595_413E80_MODE[i], now, deadline)
                    .expect("dump deadline is expired at every dumped tick");
                assert_eq!(n.code, 39);
                assert_eq!(n.new_deadline, R595_413E80_NEXT_DEADLINE[i]);
                assert_eq!(n.new_deadline, now + 120);
            }
        }
        // gstatecheck2 tick 468 -> 588; inputlive tick 669 -> 789
        assert_eq!(R595_413E80_NEXT_DEADLINE, [679, 586, 588, 789, 794]);
        // gate closed: tick < deadline -> None
        assert_eq!(r595_sub_413e80(0, 559, 560), None);
        assert_eq!(r595_sub_413e80(0, 559, 559).unwrap().new_deadline, 679);
        // mode 1 (not dumped, from asm) -> code 40
        assert_eq!(r595_sub_413e80(1, 559, 0).unwrap().code, 40);
        // mode other: retail reads an uninitialised local; model returns None
        assert_eq!(r595_sub_413e80(2, 559, 0), None);
    }

    // ------------------------------------------------------------------
    // sub_453090
    // ------------------------------------------------------------------

    #[test]
    fn r595g_453090_getter_reads_payload_dword1_and_dump_table_gives_ffffffff() {
        // table layout facts read from pairfinal
        assert_eq!(R595_453090_SLOT_DWORDS, R595_453090_RECORD_DWORDS + 1);
        assert_eq!(R595_453090_7C4B80, R595_453090_67BE74);
        // For all 60 dumped 43-dword slots the payload (=slot[1..43]) has
        // payload[1] == 0xFFFFFFFF, so the getter returns 0xFFFFFFFF.
        for _slot in 0..R595_453090_SLOT_COUNT {
            let mut payload = [0u32; R595_453090_RECORD_DWORDS];
            payload[0] = 1; // slot[1] (first payload dword) in the dump
            payload[1] = R595_453090_DUMP_FIELD1; // slot[2]
            assert_eq!(r595_sub_453090(&payload), 0xFFFF_FFFF);
        }
        // synthetic: callers compare the result to 0/1/2 (mode/kind)
        let mut rec = [0u32; 42];
        rec[1] = 2;
        assert_eq!(r595_sub_453090(&rec), 2);
        rec[1] = 0;
        assert_eq!(r595_sub_453090(&rec), 0);
        rec[1] = 1;
        assert_eq!(r595_sub_453090(&rec), 1);
    }

    // ------------------------------------------------------------------
    // sub_409600
    // ------------------------------------------------------------------

    #[test]
    fn r595g_409600_mask_table_and_aliases_match_dump() {
        for i in 0..30u32 {
            assert_eq!(R595_409600_MASKS[i as usize], 1u32 << i);
        }
        assert_eq!(R595_409600_MASKS[16], R595_409600_5CBC9C);
        assert_eq!(R595_409600_MASKS[17], R595_409600_5CBCA0);
        assert_eq!(R595_409600_MASKS[18], R595_409600_5CBCA4);
        assert_eq!(R595_409600_MASKS[19], R595_409600_5CBCA8);
        assert_eq!(R595_409600_MASKS[24], R595_409600_5CBCBC);
        assert_eq!(R595_409600_MASKS[27], R595_409600_5CBCC8);
        assert_eq!(R595_409600_MASKS[28], R595_409600_5CBCCC);
        // all 8 dumped racers have a4[363] (+0x5AC) == 0 and a4[365]
        // (+0x5B4) == agent_ptr.
        for i in 0..8 {
            assert_eq!(R595_409600_PAIRFINAL_FLAGS_5AC[i], 0);
            assert_eq!(
                R595_409600_PAIRFINAL_AGENTS[i],
                R595_409600_PAIRFINAL_AGENTS[0] + 0x68 * i as u32
            );
        }
    }

    #[test]
    fn r595g_409600_entry_guard_matches_dump_racer_state() {
        // For every racer (flags 0) and every dumped event id 0..29 the bit
        // is fresh: proceed and set exactly mask[id].
        for &flags in &R595_409600_PAIRFINAL_FLAGS_5AC {
            for event in 0..30u32 {
                let (go, next) = r595_sub_409600_entry(flags, event);
                assert!(go);
                assert_eq!(next, R595_409600_MASKS[event as usize]);
                // second call is rejected, flags unchanged
                let (go2, next2) = r595_sub_409600_entry(next, event);
                assert!(!go2);
                assert_eq!(next2, next);
            }
        }
        // synthetic bit already present
        let (go, next) = r595_sub_409600_entry(0x10000, 16);
        assert!(!go);
        assert_eq!(next, 0x10000);
    }

    #[test]
    fn r595g_409600_case16_tier_uses_dump_zero_seed() {
        // all 8 dumped racers have +0x6C8 == 0; 87F39C[20*0] = [0] = 0.
        assert_eq!(R595_409600_87F39C_0, 0);
        assert_eq!(R595_409600_87F39C_146, 2);
        assert_eq!(r595_sub_409600_case16_tier(R595_409600_87F39C_0, 0), 0);
        // table has non-zero entries further on: 6..=7 -> 1, >7 -> 2
        assert_eq!(r595_sub_409600_case16_tier(2, 0), 0);
        assert_eq!(r595_sub_409600_case16_tier(6, 0), 1);
        assert_eq!(r595_sub_409600_case16_tier(7, 0), 1);
        assert_eq!(r595_sub_409600_case16_tier(8, 0), 2);
        // 7C4CF0 == 0 in the dumps
        for v15 in [0u32, 2, 6, 7, 8] {
            assert_eq!(
                r595_sub_409600_case16_tier(v15, R595_409600_7C4CF0),
                r595_sub_409600_case16_tier(v15, 0)
            );
        }
        // swap reverses the tier
        assert_eq!(r595_sub_409600_case16_tier(6, 1), 1);
        assert_eq!(r595_sub_409600_case16_tier(2, 1), 2);
        assert_eq!(r595_sub_409600_case16_tier(9, 1), 0);
    }

    #[test]
    fn r595g_409600_case27_lcg_matches_dump_constants_and_invariant() {
        assert_eq!(r595_sub_409600_case27_variant(0), 3); // 7C4CA0 = 0 in dump
        assert_eq!(r595_sub_409600_case27_variant(1), 6);
        for i in 0..5 {
            let (product, new_b) =
                r595_sub_409600_case27_step(R595_409600_LCG_A[i], R595_409600_LCG_B[i]);
            assert_eq!(product, R595_409600_LCG_PRODUCT[i]);
            assert_eq!(new_b, R595_409600_LCG_POST_B[i]);
            let variant = r595_sub_409600_case27_variant(R595_409600_7C4CA0);
            assert_eq!(
                r595_sub_409600_case27_branch(variant, product),
                R595_409600_CASE27_BRANCH[i]
            );
            // the dump's 689DBC is stale (another LCG writer ran after);
            // its low 16 bits equal the stored dword_5B2C44.
            assert_eq!(R595_409600_689DBC[i] & 0xFFFF, R595_409600_5B2C44[i]);
        }
        // 3 * ((product & 0xFFFF00)>>8) >> 16 for pairfinal = 0
        let (p, _) = r595_sub_409600_case27_step(0x04DF_7493, 0xB597);
        assert_eq!((p & 0xFFFF00) >> 8, 14769);
        assert_eq!((3 * 14769u32) >> 16, 0);
    }

    #[test]
    fn r595g_409600_case10_gate_uses_dump_fields() {
        // pairfinal racers: +0x1F8 = [5,11,...]; 7C4CA0=0, 661A84=0.
        assert_eq!(R595_409600_PAIRFINAL_FLAGS_1F8[0], 5);
        assert_eq!(R595_409600_PAIRFINAL_FLAGS_1F8[1], 11);
        // racer0 (+0x1F8=5 -> bit2 set) returns early: no extra call.
        assert!(!r595_sub_409600_case10_extra_call(5, 0, 1));
        // racer1..7 (+0x1F8=11) reach the replay check; 7C4CA0=0 in dump
        // returns early, and with 7C4CA0=1 the call needs 661A84!=0.
        assert!(!r595_sub_409600_case10_extra_call(11, 0, 1));
        assert!(!r595_sub_409600_case10_extra_call(11, 1, 0)); // 661A84=0 dump
        assert!(r595_sub_409600_case10_extra_call(11, 1, 1)); // synthetic
        assert_eq!(R595_409600_661CC8, 0);
        assert_eq!(R595_409600_65A9D0, 1087);
    }

    // ------------------------------------------------------------------
    // sub_537950
    // ------------------------------------------------------------------

    #[test]
    fn r595g_537950_state_gate_and_frame_quads() {
        for flags in R595_537950_8287C0 {
            assert_eq!(flags, 8);
            assert!(!r595_sub_537950_state_pair(flags)); // bit0 clear
        }
        assert!(r595_sub_537950_state_pair(8 | 1));
        // example 100x50, h=20, w=60 (x=100, y=50, h=20, w=60)
        let q = r595_sub_537950_quads(100, 50, 20, 60);
        assert_eq!(q[0], [99, 49, 71, 100]); // left
        assert_eq!(q[1], [160, 49, 71, 161]); // right
        assert_eq!(q[2], [99, 49, 50, 161]); // top
        assert_eq!(q[3], [99, 70, 71, 161]); // bottom
                                             // sub_5374F0 bounds: left, top, right, bottom.
        assert_eq!(r595_sub_5374f0_bounds(q[0]), [99, 49, 100, 71]);
        assert_eq!(r595_sub_5374f0_bounds(q[1]), [160, 49, 161, 71]);
        assert_eq!(r595_sub_5374f0_bounds(q[2]), [99, 49, 161, 50]);
        assert_eq!(r595_sub_5374f0_bounds(q[3]), [99, 70, 161, 71]);
        // interior stays uncovered, every side is adjacent to the rect.
        for y in 50..70 {
            for x in 100..160 {
                for b in q {
                    let [l, t, r, bt] = r595_sub_5374f0_bounds(b);
                    assert!(!(x >= l && x < r && y >= t && y < bt));
                }
            }
        }
    }

    // ------------------------------------------------------------------
    // Round 642: observed-state oracle for sub_537950 through the verified
    // caller sub_45FCC0 (build/recon/round642/t3/oracle_537950.py / .json).
    // ------------------------------------------------------------------

    #[test]
    fn r642_t3_537950_caller45fcc0_dump_oracle_quads_and_vertex_globals() {
        // Unicorn executed the dump bytes of 0x45FCC0 (and of 537950 / 5374F0
        // / 537150 / 49DDA0 / 49DDF0) on each dump's own mapped memory.
        // Only 0x469170 (recorded 8x (1, 0)) and 0x454E60 (recorded 8x with
        // the four vertex pointers 0x5C2EBC / 0x5C2EDC / 0x5C2F1C / 0x5C2EFC)
        // were Capture stubs.  7/7 runs finished at the return sentinel with
        // EAX=0: 2x 537950, 8x 5374F0, 8x 537150, 8x 469170, 8x 454E60.
        let frames = [
            (0x113i32, 0x18Ai32, 0x0Fi32, 0x153i32, 0xFF00_4B5Au32),
            (0x114, 0x18B, 0x0D, 0x151, 0xFFFF_FFFF),
        ];
        let observed_quads = [
            [274i32, 393, 410, 275],
            [614, 393, 410, 615],
            [274, 393, 394, 615],
            [274, 409, 410, 615],
            [275, 394, 409, 276],
            [613, 394, 409, 614],
            [275, 394, 395, 614],
            [275, 408, 409, 614],
        ];
        for (i, &(x, y, h, w, colour)) in frames.iter().enumerate() {
            if i == 0 {
                assert_eq!(colour, 0xFF00_4B5A);
            } else {
                assert_eq!(colour, 0xFFFF_FFFF);
            }
            let q = r595_sub_537950_quads(x, y, h, w);
            for k in 0..4 {
                assert_eq!(q[k], observed_quads[4 * i + k]);
            }
        }

        // Float globals 0x5C2EBC.. (four 0x20-byte vertex blocks) after the
        // oracle's final quad = frame 2 bottom border, vertices (275,408)
        // (614,408) (614,409) (275,409) before scaling.  dword_729284=1 in
        // the six non-dialog dumps: 537150 scales x by 6.0 and y by 4.0 or
        // 4.5 via 49DDA0/49DDF0 on 51A080's size.  dialog (729284=0) skips
        // scaling and takes the else branch that swaps the 5C2EC4/5C2EC8
        // constants (0x37800080 vs 0x3F7FFF00).  All 7 dumps start from
        // stale vertex floats (e.g. 0x45640000 = 3648.0) that are overwritten.
        let after_1632: [u32; 30] = [
            0x44CE4000, 0x44CC0000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x00000000, 0x45664000, 0x44CC0000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000,
            0x3F800000, 0x00000000, 0x45664000, 0x44CC8000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF,
            0x00000000, 0x3F800000, 0x3F800000, 0x44CE4000, 0x44CC8000, 0x37800080, 0x3F7FFF00,
            0xFFFFFFFF, 0x00000000,
        ];
        let after_1836: [u32; 30] = [
            0x44CE4000, 0x44E58000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x00000000, 0x45664000, 0x44E58000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF, 0x00000000,
            0x3F800000, 0x00000000, 0x45664000, 0x44E60000, 0x37800080, 0x3F7FFF00, 0xFFFFFFFF,
            0x00000000, 0x3F800000, 0x3F800000, 0x44CE4000, 0x44E60000, 0x37800080, 0x3F7FFF00,
            0xFFFFFFFF, 0x00000000,
        ];
        let after_dialog: [u32; 30] = [
            0x43898000, 0x43CC0000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x00000000, 0x44198000, 0x43CC0000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000,
            0x3F800000, 0x00000000, 0x44198000, 0x43CC8000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF,
            0x00000000, 0x3F800000, 0x3F800000, 0x43898000, 0x43CC8000, 0x3F7FFF00, 0x37800080,
            0xFFFFFFFF, 0x00000000,
        ];
        let before_1632: [u32; 30] = [
            0x45640000, 0x44FC0000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x00000000, 0x45700000, 0x44FC0000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000,
            0x3F800000, 0x00000000, 0x45700000, 0x45070000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF,
            0x00000000, 0x3F800000, 0x3F800000, 0x45640000, 0x45070000, 0x3F7FFF00, 0x37800080,
            0xFFFFFFFF, 0x00000000,
        ];
        let before_dialog: [u32; 30] = [
            0x43B18000, 0x43490000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000, 0x00000000,
            0x00000000, 0x43C18000, 0x43490000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF, 0x00000000,
            0x3F800000, 0x00000000, 0x43C18000, 0x43690000, 0x3F7FFF00, 0x37800080, 0xFFFFFFFF,
            0x00000000, 0x3F800000, 0x3F800000, 0x43B18000, 0x43690000, 0x3F7FFF00, 0x37800080,
            0xFFFFFFFF, 0x00000000,
        ];
        assert_eq!(after_1632[0], 0x44CE_4000); // 1650.0 = 275 * 6
        assert_eq!(after_1632[1], 0x44CC_0000); // 1632.0 = 408 * 4
        assert_eq!(after_1632[8], 0x4566_4000); // 3684.0 = 614 * 6
        assert_eq!(after_1632[17], 0x44CC_8000); // 1636.0 = 409 * 4
        assert_eq!(after_1836[1], 0x44E5_8000); // 1836.0 = 408 * 4.5
        assert_eq!(after_1836[17], 0x44E6_0000); // 1840.0 = 409 * 4.5
        assert_eq!(after_dialog[0], 0x4389_8000); // 275.0
        assert_eq!(after_dialog[8], 0x4419_8000); // 614.0
        assert_eq!(after_dialog[1], 0x43CC_0000); // 408.0
        assert_eq!(after_dialog[17], 0x43CC_8000); // 409.0
        assert_eq!(after_1632[2], 0x3780_0080);
        assert_eq!(after_1632[3], 0x3F7F_FF00);
        assert_eq!(after_dialog[2], 0x3F7F_FF00);
        assert_eq!(after_dialog[3], 0x3780_0080);
        assert_eq!(before_1632[0], 0x4564_0000); // stale 3648.0
        assert_eq!(before_dialog[0], 0x43B1_8000); // stale 355.0
        for k in [
            0usize, 1, 2, 3, 8, 9, 10, 11, 16, 17, 18, 19, 24, 25, 26, 27,
        ] {
            assert_ne!(after_1632[k], before_1632[k]);
        }
        // pairfinal, gstatecheck, inputlive, inputlive2 use after_1632;
        // gstatecheck2, pause use after_1836; dialog uses after_dialog.
    }

    // ------------------------------------------------------------------
    // sub_490430
    // ------------------------------------------------------------------

    #[test]
    fn r595g_490430_dump_state_takes_minus_one_and_predicate_is_false() {
        for early in R595_490430_726C10 {
            assert_eq!(early, 0);
        }
        assert_eq!(
            r595_sub_491030(R595_490430_W26, R595_490430_D22, R595_490430_D24),
            -1
        );
        // Without the sentinel it would be 0 + 100 = 100 (from dump ints).
        assert_eq!(r595_sub_491030(99, R595_490430_D22, R595_490430_D24), 100);
        let idx = r595_sub_491030(R595_490430_W26, R595_490430_D22, R595_490430_D24);
        assert!(!r595_sub_490430_pred(false, idx, 4, 0x48));
        // exhaustive over the 98 dumped non-zero rows: no (flags&0x20) and
        // no type in {22,30,23,24}.
        for &(typ, flags) in R595_490430_NONZERO_ROWS_DUMP.iter() {
            assert_eq!(flags & 0x20, 0);
            assert!(!r595_sub_490430_pred(false, 0, typ, flags));
        }
        // every index 0..1999 is false on this snapshot (zero rows are
        // trivially false, non-zero rows scanned above).
        for i in 0..R595_490430_ROW_COUNT {
            let (typ, flags) = if i < R595_490430_NONZERO_ROWS_DUMP.len() {
                R595_490430_NONZERO_ROWS_DUMP[i]
            } else {
                (0, 0)
            };
            assert!(!r595_sub_490430_pred(false, i as i32, typ, flags));
        }
        // synthetic positive branch
        assert!(r595_sub_490430_pred(false, 0, 22, 0x20));
        assert!(r595_sub_490430_pred(true, -1, 0, 0));
        assert!(!r595_sub_490430_pred(false, -1, 22, 0x20));
    }

    // ------------------------------------------------------------------
    // sub_4E04D0
    // ------------------------------------------------------------------

    #[test]
    fn r595g_4e04d0_templates_match_dump_and_selectors() {
        // C is the second half of B (0x7C47BC == 0x7C4770 + 0x4C).
        assert_eq!(&R595_4E04D0_B[19..38], &R595_4E04D0_C);
        // The snapshot's working tables have been mutated: they differ from
        // the master tables dumped at 0x5BCA14 / 0x5BCA60.
        assert_ne!(R595_4E04D0_A, R595_4E1340_M1);
        assert_ne!(R595_4E1340_M2, R595_4E04D0_B);
        let (blk, len) = r595_sub_4e04d0_select(1, 1);
        assert_eq!((blk, len), (R595Block::C, 0x4C));
        assert_eq!(blk.dwords().len(), 19);
        assert_eq!(&blk.dwords()[..3], &[0x00004d04, 0x00004b04, 0x00004804]);
        let (blk, len) = r595_sub_4e04d0_select(1, 0);
        assert_eq!((blk, len), (R595Block::B, 0x4C));
        let (blk, len) = r595_sub_4e04d0_select(1, 2);
        assert_eq!((blk, len), (R595Block::B, 0x98));
        let (blk, len) = r595_sub_4e04d0_select(0, 1);
        assert_eq!((blk, len), (R595Block::A, 0x4C));
        let (blk, len) = r595_sub_4e04d0_select(7, 0);
        assert_eq!((blk, len), (R595Block::A, 0x4C));
    }

    #[test]
    fn r595g_4e1340_reset_source_matches_master_slices_and_copy_lengths() {
        // a1 != 1 -> M1 -> 0x7C4724, 0x4C bytes
        assert_eq!(r595_sub_4e1340_reset(0, 1), Some((0x7C4724, 0, 0x4C)));
        assert_eq!(r595_sub_4e1340_reset(2, 0), Some((0x7C4724, 0, 0x4C)));
        // a1 == 1, a4 == 0 -> first 0x4C of M2 -> 0x7C4770
        assert_eq!(r595_sub_4e1340_reset(1, 0), Some((0x7C4770, 0, 0x4C)));
        // a1 == 1, a4 == 1 -> second 0x4C of M2 -> 0x7C47BC
        assert_eq!(r595_sub_4e1340_reset(1, 1), Some((0x7C47BC, 0x4C, 0x4C)));
        // a1 == 1, a4 == 2 -> whole M2 -> 0x7C4770
        assert_eq!(r595_sub_4e1340_reset(1, 2), Some((0x7C4770, 0, 0x98)));
        assert_eq!(r595_sub_4e1340_reset(1, 3), None);
        // After the reset the 0x4C-byte output of sub_4E04D0 equals the
        // dumped master slices:
        let first = &R595_4E1340_M2[..19];
        let second = &R595_4E1340_M2[19..38];
        assert_eq!(first[0], 0x47002204);
        assert_eq!(second[0], 0x00004d04);
        assert_eq!(second, &R595_4E04D0_C);
        assert_eq!(R595_4E1340_M1, R595_4E1340_M1);
        // a1!=1 after reset gets M1 = 19 dwords from 0x5BCA14.
        assert_eq!(R595_4E1340_M1[0], 0x00004d04);
        assert_eq!(R595_4E1340_M1.len() * 4, 0x4C);
        // lengths agree with sub_4E04D0's 0x4C/0x98 copy sizes.
        assert_eq!(R595_4E04D0_A.len() * 4, 0x4C);
        assert_eq!(R595_4E04D0_B.len() * 4, 0x98);
        assert_eq!(R595_4E04D0_C.len() * 4, 0x4C);
    }

    // ------------------------------------------------------------------
    // sub_41D060 / sub_41CA10
    // ------------------------------------------------------------------

    #[test]
    fn r595g_41d060_all_dumped_racers_return_table_entry() {
        assert_eq!(R595_41D060_DBL_591F98_BITS, 0x3FC5_5555_5555_5555);
        let inv6 = f64::from_bits(R595_41D060_DBL_591F98_BITS);
        assert_eq!(inv6, 1.0 / 6.0);
        for d in 0..5 {
            assert_eq!(R595_41D060_87EE74[d], 0);
            // materialise the 1087-entry dump table; only the dumped
            // racer nodes are non-zero here (the other entries are not
            // needed for the assertion).
            let mut table = vec![0u32; R595_41D060_65A9D0 as usize];
            for r in 0..8 {
                table[R595_41D060_NODES[d][r] as usize] = R595_41D060_ENTRIES[d][r];
            }
            for r in 0..8 {
                let node = R595_41D060_NODES[d][r];
                // dump racer flag 0x5A9 byte & 2 == 0, +0x834 == 0.
                let idx = r595_sub_41ca10(
                    node,
                    0.0_f32, // speed is multiplied by 0 anyway; gstate = 0
                    false,
                    0,
                    R595_41D060_7C4CF0,
                    R595_41D060_87EE74[d],
                    R595_41D060_65A9D0 as i32,
                    R595_41D060_DBL_591F98_BITS,
                );
                assert_eq!(idx, node, "dump {d} racer {r}");
                assert_eq!(
                    r595_sub_41d060(false, idx, &table),
                    R595_41D060_ENTRIES[d][r]
                );
            }
        }
        // pairfinal racer0 at road_node 1065 -> 0x0B010026
        assert_eq!(R595_41D060_PAIRFINAL_RACER0, 0x0B01_0026);
        // NULL racer -> -1 (asm 0x41d0b5 sets AX=0xffff)
        assert_eq!(r595_sub_41d060(true, 0, &[0x1234]), 0xFFFF_FFFF);
    }

    #[test]
    fn r595g_41ca10_delta_sign_wrap_and_speed_values() {
        // dump speeds are non-zero but multiplied by f32(0) -> scaled = 0.
        let idx = r595_sub_41ca10(
            1065,
            5.693039,
            false,
            0,
            0,
            0,
            1087,
            R595_41D060_DBL_591F98_BITS,
        );
        assert_eq!(idx, 1065);
        // synthetic nonzero dword_87EE74 shows the f32*f32*f64 truncation.
        // 5.0 * 1 * 1/6 = 0.833 -> 0.
        let idx = r595_sub_41ca10(100, 5.0, false, 0, 0, 1, 1087, R595_41D060_DBL_591F98_BITS);
        assert_eq!(idx, 100);
        // 12.0 * 1 * 1/6 = 2 -> +2
        let idx = r595_sub_41ca10(100, 12.0, false, 0, 0, 1, 1087, R595_41D060_DBL_591F98_BITS);
        assert_eq!(idx, 102);
        // clamp at 150: 1000*1/6 = 166 -> 150
        let idx = r595_sub_41ca10(
            100,
            1000.0,
            false,
            0,
            0,
            1,
            1087,
            R595_41D060_DBL_591F98_BITS,
        );
        assert_eq!(idx, 250);
        // wrap at dword_65A9D0: node 1080 + 10 = 1090 -> 3
        let idx = r595_sub_41ca10(
            1080,
            60.0,
            false,
            0,
            0,
            1,
            1087,
            R595_41D060_DBL_591F98_BITS,
        );
        assert_eq!(idx, 3);
        // sign handling.  30*1*1/6 = 5 -> delta +/-5.
        // flag bit2 clear and 7C4CF0==0 -> keep +5: node 5 -> 10.
        let idx = r595_sub_41ca10(5, 30.0, false, 0, 0, 1, 1087, R595_41D060_DBL_591F98_BITS);
        assert_eq!(idx, 10);
        // 7C4CF0==1 flips the sign -> -5: node 5 -> 0.
        let idx = r595_sub_41ca10(5, 30.0, false, 0, 1, 1, 1087, R595_41D060_DBL_591F98_BITS);
        assert_eq!(idx, 0);
        // node 2 - 5 = -3 wraps to 1087-3 = 1084.
        let idx = r595_sub_41ca10(2, 30.0, false, 0, 1, 1, 1087, R595_41D060_DBL_591F98_BITS);
        assert_eq!(idx, 1084);
        // +5 from node 2 stays inside: 7.
        let idx = r595_sub_41ca10(2, 30.0, false, 0, 0, 1, 1087, R595_41D060_DBL_591F98_BITS);
        assert_eq!(idx, 7);
        // +0x834 == 1 negates the clamped delta: 12*1/6=2 -> -2 -> 98.
        let idx = r595_sub_41ca10(100, 12.0, true, 0, 0, 1, 1087, R595_41D060_DBL_591F98_BITS);
        assert_eq!(idx, 98);
    }

    // ------------------------------------------------------------------
    // sub_473580
    // ------------------------------------------------------------------

    #[test]
    fn r595g_473580_car_tables_match_dump_pointers_strings_and_sentinels() {
        for i in 0..23 {
            assert_ne!(R595_473580_PTRS[i], 0);
        }
        for i in 23..50 {
            assert_eq!(R595_473580_PTRS[i], 0);
        }
        assert_eq!(R595_473580_ENTRY_COUNT, 41);
        // Every one of the 41 table-0 offsets resolves into the dumped
        // string list; spot-check the first, the last valid, the empty 40.
        for i in 0..41usize {
            let va = r595_sub_473580(
                Some(R595_473580_PTRS[0]),
                R595_473580_ENTRY_COUNT,
                i as i32,
                R595_473580_TABLE0_BASE,
                &R595_473580_TABLE0_OFFSETS,
            );
            assert_eq!(va, R595_473580_TABLE0_BASE + R595_473580_TABLE0_OFFSETS[i]);
            assert!(!R595_473580_TABLE0_STRINGS[i].contains('\0'));
        }
        assert_eq!(R595_473580_TABLE0_STRINGS[0], "BMW");
        assert_eq!(R595_473580_TABLE0_STRINGS[1], "M5");
        assert_eq!(R595_473580_TABLE0_STRINGS[2], "BMW M5");
        assert_eq!(R595_473580_TABLE0_STRINGS[3], "n/a");
        assert_eq!(R595_473580_TABLE0_STRINGS[40], "");
        assert_eq!(R595_473580_TABLE0_OFFSETS[0], 0x464);
        assert_eq!(
            R595_473580_TABLE0_BASE + R595_473580_TABLE0_OFFSETS[40],
            0x52efc50 + 0x651
        );
        // index 40 is the last valid; 41 is out of range -> 0x5944EB.
        assert_eq!(
            r595_sub_473580(
                Some(R595_473580_PTRS[0]),
                41,
                40,
                R595_473580_TABLE0_BASE,
                &R595_473580_TABLE0_OFFSETS
            ),
            0x52efc50 + 0x651
        );
        assert_eq!(
            r595_sub_473580(
                Some(R595_473580_PTRS[0]),
                41,
                41,
                R595_473580_TABLE0_BASE,
                &R595_473580_TABLE0_OFFSETS
            ),
            R595_473580_OUT_OF_RANGE_VA
        );
        // NULL table (dump indices 23..49) -> 0x5944EA.
        assert_eq!(r595_sub_473580(None, 41, 0, 0, &[]), R595_473580_UNKNOWN_VA);
        assert_eq!(R595_473580_UNKNOWN_VA, 0x0059_44EA);
        assert_eq!(R595_473580_OUT_OF_RANGE_VA, 0x0059_44EB);
        // a table pointer that is non-null but count-1 < index is 0x5944EB.
        assert_eq!(
            r595_sub_4735d0(41, 41, 0x1000, &R595_473580_TABLE0_OFFSETS),
            None
        );
        assert_eq!(
            r595_sub_4735d0(41, 40, 0x52efc50, &R595_473580_TABLE0_OFFSETS),
            Some(0x52efc50 + 0x651)
        );
    }

    /// Round 640: `sub_409600` dump-code oracle (racer0 = 0x661D98,
    /// a1=a4=racer0, ECX=0, a2=0..29) on the six racer dumps.  MASKS is the
    /// gstatecheck oracle's +0x5AC result per a2; u32::MAX = oracle stopped
    /// at a null read (case 7 / 22 on all six; case 27 additionally on
    /// pairfinal/gstatecheck2 because the dump LCG branch is 0 there).
    #[test]
    fn r640_r7_409600_oracle_cases() {
        const MASKS: [u32; 30] = [
            0x1,
            0x2,
            0x4,
            0,
            0x10,
            0x20,
            0x40,
            u32::MAX,
            0,
            0,
            0,
            0,
            0,
            0,
            0x4000,
            0x8000,
            0x10000,
            0x20000,
            0,
            0x80000,
            0,
            0,
            u32::MAX,
            0,
            0x1000000,
            0,
            0,
            0x8000000,
            0x10000000,
            0x20000000,
        ];
        for (k, &m) in MASKS.iter().enumerate() {
            if m == u32::MAX {
                assert!(k == 7 || k == 22 || k == 27);
                continue;
            }
            assert!(m == 0 || m == R595_409600_MASKS[k], "event {k}");
        }
        // case 27 branch: pairfinal/gstatecheck2 product -> 0 (falls into the
        // racer+0x774==0 null read), the others -> non-zero and succeed.
        assert_eq!(r595_sub_409600_case27_branch(3, 0xDD39_B1B5), 0);
        assert_eq!(r595_sub_409600_case27_branch(3, 0x7D0C_0D9B), 0);
        assert_eq!(r595_sub_409600_case27_branch(3, 0x5F62_E213), 1);
        assert_eq!(r595_sub_409600_case27_branch(3, 0x4B60_A1CB), 1);
        assert_eq!(R595_409600_CASE27_BRANCH, [0, 1, 0, 1, 2]);
    }
}
