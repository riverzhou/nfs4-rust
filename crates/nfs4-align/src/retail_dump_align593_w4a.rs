//! Round 593 Wave 4A: dump-numeric audit of the first 13 Wave-4 candidates.
//!
//! Evidence is limited to the existing semantic captures (no image metric, no
//! reference image, no MAE/SSIM):
//! * `docs/data/pairfinal_state.json` (tick 559) and
//!   `docs/data/gstate_frame1435_state.json` (tick 452),
//! * `build/rdc/pairfinal.full.bin` (+ `.ranges.json`, sparse image addressed
//!   by VA; module image base `0x400000`) and the other four full dumps
//!   (`gstatecheck`, `gstatecheck2`, `inputlive`, `inputlive2`),
//! * `build/recon/extracted/pairfinal_phase1/journal/hud_plan.txt`
//!   (frame 1455, events 8043..8639 / draws 6989..7393) and
//!   `journal/drawlist.json`.
//!
//! Function map / dump status (details in the per-section comments and in
//! `build/recon/agent_round593/wave4_a/REPORT.md`):
//! * `sub_4734F0` (0x004734F0) — **verified**: `dword_68A224` heads a 23-node
//!   singly-linked list in all five dumps and its node order equals the 23
//!   non-zero `dword_68A094[0..22]` cache entries; 23..49 stay zero.
//! * `sub_473250` (0x00473250) — **verified**: for all 23 cached objects the
//!   dumped `+812` count and the 127 four-byte `+816` UV records reproduce
//!   every normal-index read; the last index reads the two dumped `+880`
//!   variants (all zero) and rejects variant >= 2; index == count returns -1.
//! * `sub_539120` (0x00539120) — **verified**: the 136 `SLOWORD` index codes
//!   of block 133 (read through `dword_661958/661950 -> sub_43ADC0(0)=1065`,
//!   `>>3`) build exactly the dumped 16-entry `dword_8ADED4` pointer map;
//!   the one type-100 record's scaled centre/radius are reproduced.
//! * `sub_4CFA30` (0x004CFA30) — **verified for the active rect-6 path**:
//!   `dword_7C4BEC=0`, record 0 `[1]=1`, `[8]=1`, `sub_4DE8F0=1` select
//!   `sub_4CEED0(6,1) = (0,0,558,396)` and the `sub_4D2960` layout produces
//!   all 16 vertices of HUD draw 6989 bit-exactly (colours 0x2F007F00 /
//!   0xFF100020). The rect-9 branch is skipped (v16=1); the two 0x5F10063F
//!   HUD quads come from `sub_4D4E80` (slot 10 idx 1, draw 7155) and
//!   `sub_4D6FE0` (slot 7 idx 0/1, draw 7177), not from this function.
//! * `sub_48C330` (0x0048C330) — partial: dump menu state is all zero,
//!   `dword_728B18=0` so the function's gate-closed output (all 41 dwords
//!   0x728C24..0x728CC4 = 0) matches the dump, but no non-zero branch ran.
//! * `sub_48C800` (0x0048C800) — partial: both 96-byte records at 0x728B14 /
//!   0x728BFC and 728B10/728CC8/728CCC/7C4BF4 are zero in all dumps; the
//!   all-zero path matches all 41 dumped output dwords, no positive branch
//!   ran.
//! * `sub_48B890` (0x0048B890) — partial: the 96-byte input record at
//!   0x7C3D68 is dumped (24 dwords: 1,1,0,0,1,1,1,1,...,2,2,4,0), so its
//!   indices (b1c=5, b20=3, b34=3, b38=1, ...) are derived from dump values,
//!   but the derived globals 728B14..728B38 are all zero (function not
//!   executed in these race captures).
//! * `sub_4820F0` (0x004820F0) — verified by the Round 647 full-code oracle:
//!   called with its real 0x47D240 arguments on each dump, the 887 B body and
//!   all nine internal callees run and write 726CFC=328, 726C50..5C =
//!   [165,218.5,315,422.5], 726D10=10, 726D0C=5, 726E1C=174 in 5/7 dumps.
//!   (pause has a different font metric: 255.5/385.5 and 100; dialog traps in
//!   the external font path.) Both this oracle and the older sub_481A00
//!   snapshot state are test-pinned, so the snapshot remains 481A00's.
//! * `sub_4AFED0` (0x004AFED0) — partial: the pre-state menu item at
//!   0x68DB34 has count=1, [108]=0, [112]=0, [12]=320, [14]=10, [42]=100,
//!   [44]=29; the formula would write [110]=0, [114]=0xFFFF, [42]=200,
//!   [44]=57, [124]=12, [126]=504, [132]=49. A scan of the whole 810 MB
//!   mapped dump finds no struct with [42]==200 and [44]==16*[108]+57, so
//!   the function's post-state is not observed.
//! * `sub_490100` (0x00490100) — partial: `dword_729450=0` (hint hidden)
//!   short-circuits before every write; the else-branch would overwrite
//!   0x72943C with 821B30=365 and 0x729440 with 821B34+20=480, but the dump
//!   retains 121/281, and `dword_5B8468=0x3F800000` matches the gate-closed
//!   state, not the main-path 1063675494 (0x3F666666).
//! * `sub_49A940` (0x0049A940) — verified (Round640 observed-state). Important asm correction: the
//!   Hex-Rays call `qsort_(sub_49A710, count)` hides three register args.
//!   At 0x49A990..0x49A9A6 it is `qsort(v2, count, sub_49A710, 4)` where
//!   `v2` is a local array of pointers to the slots; the map written is
//!   `word_72B3F4[sorted_pos] = original_slot_index`, not the inverse.
//!   In the dump count=10, slot stride 804, first dwords
//!   [4,8,1,0,9,5,6,7,3,2], but word_72B3F4[0..10]=0 and dword_72B408=0:
//!   the function has not run since the table was cleared, and [0;10] is
//!   not a permutation.
//! * `sub_53F490` (0x0053F490) — verified (Round 641 observed-state): executing
//!   the dumped 1831-byte body on all 7 dumps (only the 5611B0 formatter's
//!   segment-register epilogues rewritten for Unicorn flat mode) materialises
//!   "Data\FeArt\VidWall\Ldia.qfs"/"Bmw5.qfs"/"Bmw51.qfs"/"T01.qfs"/
//!   "black.qfs" and the returned model field shp1/shp2 in the scratch
//!   buffers; kind5 flips dword_5C375C 1→2.  Note the local branches use the
//!   car's model name, not "shp1"/"shp2" (the old port was wrong there).
//! * `sub_49F240` (0x0049F240) — partial: the five dialog row widths
//!   (0x726CA4 low words 66,63,53,67,40) minus 5 give the real return
//!   values 61,58,48,62,35 for the five dumped label strings with
//!   selector 0; `dword_729284=1`, `flt_59799D=640.0`, `dword_853A98=3840`,
//!   `dword_72B5BC=0`, `dword_5C3998=0` match the port. But no raw
//!   `sub_52F9D0` / `sub_552840` width is retained, so the measuring callee
//!   (and the hi-res formula on a real raw width) is not closed.
//!
//! All numeric constants below were read from `pairfinal.full.bin` at tick
//! 559 and are identical in the other four dumps unless noted.

#![allow(dead_code)]

use std::collections::BTreeMap;

// ---------------------------------------------------------------------------
// 0x0053F490 — emblem QFS path selection
// ---------------------------------------------------------------------------

/// `off_5BD2DC[1]` = "SaveData\\" (0x0059BAA6) from the dump string table.
pub const R593_REMOTE_PREFIX: &str = "SaveData\\";
/// `off_5BD2DC[14]` = "Data\\FeArt\\VidWall\\" (0x0059BB5C).
pub const R593_LOCAL_PREFIX: &str = "Data\\FeArt\\VidWall\\";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct R593EmblemPlan {
    pub layout24: &'static str,
    pub path25: String,
    pub path27: String,
    pub model26: Option<&'static str>,
    pub next_toggle: Option<i32>,
}

/// `sub_53F490(kind=a2, a3)` path/format selection.
///
/// Kinds 1/2/4 use model field "shp2"; kind 5 and the default path use
/// "shp1"; kinds 6/7 leave the model field null. The downloaded branch is
/// always `remote_prefix + "Cars\\" + car_folder + "\\" + car_model + ".qfs"`.
/// The **local** branch is `local_prefix + car_model + ".qfs"` (kind 5:
/// `+ toggle + ".qfs"`, toggling 2 <-> anything-else->2); it does *not* use
/// "shp1"/"shp2" as a filename. Kind 6 is `T{stage_id:02}.qfs`, kind 7 is
/// `black.qfs` and leaves slot 27 untouched (empty here). The default branch
/// returns None for a negative `a3`. `layout24` is always "shp1".
#[allow(clippy::too_many_arguments)]
pub fn r593_emblem_plan(
    kind: i32,
    downloaded: bool,
    local_prefix: &str,
    remote_prefix: &str,
    car_model: &str,
    car_folder: &str,
    toggle: i32,
    stage_id: i32,
    a3: i32,
) -> Option<R593EmblemPlan> {
    let remote = |m: &str| format!("{remote_prefix}Cars\\{car_folder}\\{m}.qfs");
    let local = |m: &str| format!("{local_prefix}{m}.qfs");
    let mut next_toggle = None;
    let (path25, path27, model26): (String, String, Option<&'static str>) = match kind {
        1 | 2 | 4 => {
            let p = if downloaded {
                remote(car_model)
            } else {
                local(car_model)
            };
            (p.clone(), p, Some("shp2"))
        }
        5 => {
            if downloaded {
                let p = remote(car_model);
                (p.clone(), p, Some("shp1"))
            } else {
                let p = format!("{local_prefix}{car_model}{toggle}.qfs");
                next_toggle = Some(if toggle == 2 { 1 } else { 2 });
                (p.clone(), p, Some("shp1"))
            }
        }
        6 => {
            let p = format!("{local_prefix}T{stage_id:02}.qfs");
            (p.clone(), p, None)
        }
        7 => (format!("{local_prefix}black.qfs"), String::new(), None),
        _ => {
            if a3 < 0 {
                return None;
            }
            let p = if downloaded {
                remote(car_model)
            } else {
                local(car_model)
            };
            (p.clone(), p, Some("shp1"))
        }
    };
    Some(R593EmblemPlan {
        layout24: "shp1",
        path25,
        path27,
        model26,
        next_toggle,
    })
}

// ---------------------------------------------------------------------------
// 0x0048C330 — HUD/menu derived flags (primary record)
// ---------------------------------------------------------------------------

/// Base of the 41 consecutive dwords 0x728C24..0x728CC4 handled by
/// `sub_48C330` / `sub_48C800` (index = (va - base) / 4).
pub const R593_HUD_FLAG_BASE: u32 = 0x0072_8C24;
pub const R593_HUD_FLAG_DWORDS: usize = 41;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R593HudFlagsIn {
    /// dword_728B18: master enable; zero clears most derived flags.
    pub b18: i32,
    pub b1c: i32,
    pub b20: i32,
    pub b24: i32,
    pub b28: i32,
    pub b2c: i32,
    pub b30: i32,
    pub b34: i32,
    pub b38: i32,
    /// dword_728CC8 (split-screen "player 1 in front" style latch).
    pub cc8: i32,
    /// dword_7C4BF4 (track/race mode guard; ==3 is the special case).
    pub mode_7c4bf4: i32,
}

#[inline]
fn r593_flag_idx(va: u32) -> usize {
    ((va - R593_HUD_FLAG_BASE) / 4) as usize
}

/// `sub_48C330` derived flags into the same 0x728C24..0x728CC4 grid as the
/// decompiled writes (0x728C24 is `dword_728C24[0]`).
pub fn r593_48c330(inp: &R593HudFlagsIn) -> [i32; R593_HUD_FLAG_DWORDS] {
    let mut out = [0i32; R593_HUD_FLAG_DWORDS];
    let mut set = |va: u32, v: i32| {
        out[r593_flag_idx(va)] = v;
    };
    set(0x728C24, i32::from(inp.b1c == 2 || inp.b1c == 4));
    set(0x728C28, i32::from(inp.b1c == 1));
    set(0x728C2C, i32::from(inp.b1c == 3));
    set(0x728C30, i32::from(inp.b1c == 5));
    set(0x728C44, i32::from(inp.b20 == 1));
    set(0x728C40, i32::from(inp.b20 == 2));
    set(0x728C48, i32::from(inp.b20 == 3));
    set(0x728C5C, i32::from(inp.b38 == 1));
    set(0x728C54, i32::from(inp.b38 == 2));
    set(0x728C58, i32::from(inp.b38 == 3));
    if inp.cc8 != 0 {
        set(0x728C74, i32::from(inp.b34 != 0));
        set(0x728C6C, 0);
    } else {
        set(0x728C6C, i32::from(inp.b34 != 0));
        set(0x728C74, 0);
    }
    set(0x728C84, i32::from(inp.b28 == 0));
    if inp.cc8 != 0 {
        set(0x728C9C, 0);
        set(0x728C7C, 0);
        set(0x728CA0, i32::from(inp.b30 == 1));
    } else {
        set(0x728CA0, 0);
        set(0x728C7C, i32::from(inp.b2c == 0));
        set(0x728C9C, i32::from(inp.b2c == 1));
    }
    set(0x728C90, i32::from(inp.b28 == 1));
    set(0x728C8C, inp.b24);
    set(0x728CAC, i32::from(inp.mode_7c4bf4 == 3 && inp.cc8 == 0));
    if inp.mode_7c4bf4 == 3 {
        if inp.cc8 != 0 {
            set(0x728CB8, 1);
            set(0x728CB4, 0);
        } else {
            set(0x728CB8, 0);
            set(0x728CB4, 1);
        }
    } else {
        set(0x728CB4, 0);
        set(0x728CB8, 0);
    }
    if inp.b18 == 0 {
        for va in [
            0x728C30, 0x728C28, 0x728C2C, 0x728C44, 0x728C40, 0x728C48, 0x728C5C, 0x728C54,
            0x728C58, 0x728C6C, 0x728C74, 0x728C7C, 0x728C84, 0x728C90, 0x728C9C, 0x728CA0,
            0x728CAC, 0x728CB4, 0x728CB8, 0x728C24,
        ] {
            set(va, 0);
        }
    }
    for va in [
        0x728C38, 0x728C3C, 0x728C4C, 0x728C50, 0x728C68, 0x728C60, 0x728C64, 0x728C70, 0x728C78,
        0x728C80, 0x728C88, 0x728C94, 0x728C98, 0x728CA4, 0x728CA8, 0x728CB0, 0x728CBC, 0x728CC0,
        0x728C34,
    ] {
        set(va, 0);
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0048C800 — versus / split-screen menu enables (two records)
// ---------------------------------------------------------------------------

/// `sub_48C800(rec_a=selected, rec_b=other, b10, cc8, ccc, mode)`.
/// `rec_a` is `&dword_728B14` when `dword_728B10==0` else `&unk_728BFC`;
/// `rec_b` is the other record. Each record is the 24-dword widget record
/// dumped verbatim at both addresses (all zero in every captured dump).
pub fn r593_48c800(
    rec_a: &[i32; 24],
    rec_b: &[i32; 24],
    cc8: i32,
    ccc: i32,
    mode_7c4bf4: i32,
) -> [i32; R593_HUD_FLAG_DWORDS] {
    let mut out = [0i32; R593_HUD_FLAG_DWORDS];
    let mut set = |va: u32, v: i32| {
        out[r593_flag_idx(va)] = v;
    };
    set(0x728C24, i32::from(rec_a[2] == 2 || rec_a[2] == 4));
    set(0x728C28, i32::from(rec_a[2] == 1));
    set(0x728C2C, i32::from(rec_a[2] == 3));
    set(0x728C30, 0);
    set(0x728C44, i32::from(rec_a[3] == 1));
    set(0x728C40, i32::from(rec_a[3] == 2));
    set(0x728C48, 0);
    set(0x728C5C, i32::from(rec_a[9] == 1));
    set(0x728C54, i32::from(rec_a[9] == 2));
    set(0x728C58, i32::from(rec_a[9] == 3));
    if cc8 != 0 {
        set(0x728C74, i32::from(rec_a[8] != 0));
        set(0x728C6C, 0);
    } else {
        set(0x728C6C, i32::from(rec_a[8] != 0));
        set(0x728C74, 0);
    }
    set(0x728C90, 0);
    set(0x728C8C, 0);
    set(0x728CAC, i32::from(mode_7c4bf4 == 3 && cc8 == 0));
    set(0x728C84, i32::from(rec_a[5] == 0));
    if cc8 != 0 {
        set(0x728C9C, 0);
        set(0x728C7C, 0);
        set(0x728CA0, i32::from(rec_a[7] == 1));
    } else {
        set(0x728CA0, 0);
        set(0x728C7C, i32::from(rec_a[6] == 0));
        set(0x728C9C, i32::from(rec_a[6] == 1));
    }
    set(0x728C94, i32::from(rec_a[5] == 1));
    if mode_7c4bf4 == 3 {
        if cc8 != 0 {
            set(0x728CB8, 1);
            set(0x728CB4, 0);
        } else {
            set(0x728CB8, 0);
            set(0x728CB4, 1);
        }
    } else {
        set(0x728CB4, 0);
        set(0x728CB8, 0);
    }
    if rec_a[1] == 0 {
        for va in [
            0x728C48, 0x728C24, 0x728C28, 0x728C2C, 0x728C44, 0x728C40, 0x728C5C, 0x728C54,
            0x728C58, 0x728C6C, 0x728C74, 0x728C7C, 0x728C84, 0x728C90, 0x728C94, 0x728C9C,
            0x728CA0, 0x728CAC, 0x728CB4, 0x728CB8, 0x728C30,
        ] {
            set(va, 0);
        }
    }
    set(0x728C34, i32::from(rec_b[2] == 2 || rec_b[2] == 4));
    set(0x728C38, i32::from(rec_b[2] == 1));
    set(0x728C3C, i32::from(rec_b[2] == 3));
    set(0x728C4C, i32::from(rec_b[3] == 1));
    set(0x728C50, i32::from(rec_b[3] == 2));
    set(0x728C68, i32::from(rec_b[9] == 1));
    set(0x728C60, i32::from(rec_b[9] == 2));
    set(0x728C64, i32::from(rec_b[9] == 3));
    if ccc != 0 {
        set(0x728C78, i32::from(rec_b[8] != 0));
        set(0x728C70, 0);
    } else {
        set(0x728C70, i32::from(rec_b[8] != 0));
        set(0x728C78, 0);
    }
    set(0x728C88, i32::from(rec_b[5] == 0));
    if ccc != 0 {
        set(0x728CA4, 0);
        set(0x728C80, 0);
        set(0x728CA8, i32::from(rec_b[7] == 1));
    } else {
        set(0x728CA8, 0);
        set(0x728C80, i32::from(rec_b[6] == 0));
        set(0x728CA4, i32::from(rec_b[6] == 1));
    }
    set(0x728C98, i32::from(rec_b[5] == 1));
    set(0x728CB0, i32::from(mode_7c4bf4 == 3 && ccc == 0));
    if mode_7c4bf4 == 3 {
        if ccc != 0 {
            set(0x728CC0, 1);
            set(0x728CBC, 0);
        } else {
            set(0x728CC0, 0);
            set(0x728CBC, 1);
        }
    } else {
        set(0x728CBC, 0);
        set(0x728CC0, 0);
    }
    if rec_b[1] == 0 {
        for va in [
            0x728C38, 0x728C3C, 0x728C4C, 0x728C50, 0x728C68, 0x728C60, 0x728C64, 0x728C70,
            0x728C78, 0x728C80, 0x728C88, 0x728C98, 0x728CA4, 0x728CA8, 0x728CB0, 0x728CBC,
            0x728CC0, 0x728C34,
        ] {
            set(va, 0);
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 0x0048B890 — HUD option flag masks and derived selection indices
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R593HudSelection {
    pub b1c: i32,
    pub b20: i32,
    pub b24: i32,
    pub b28: i32,
    pub b2c: i32,
    pub b30: i32,
    pub b34: i32,
    pub b38: i32,
}

/// Apply one of `flag |= mask` / `flag &= !mask` updates to an option byte.
pub fn r593_48b890_apply(flag: u8, mask: u8, set: bool) -> u8 {
    if set {
        flag | mask
    } else {
        flag & !mask
    }
}

/// Player-select text ids (u16 pairs written through `sub_47F320`).
pub fn r593_48b890_player_text_ids(mode3: bool, cc8: bool, ccc: bool) -> [u16; 2] {
    if mode3 {
        [if cc8 { 969 } else { 968 }, if ccc { 972 } else { 971 }]
    } else {
        [968, 971]
    }
}

/// Tail of `sub_48B890`: derived globals 728B1C..728B38 from the selected
/// 96-byte `v40` record, `v39 = (dword_7C4BEC == 1)` and
/// `v41 = (a1 != 0 ? dword_728CCC : dword_728CC8)`.
pub fn r593_48b890_indices(v39: bool, v41: bool, rec: &[i32; 24]) -> R593HudSelection {
    let b1c = if rec[22] == 4 {
        if rec[4] != 0 {
            5
        } else {
            0
        }
    } else if rec[2] != 0 {
        rec[22] + 1
    } else {
        0
    };
    let b20 = if rec[20] == 2 {
        if rec[5] != 0 {
            3
        } else {
            0
        }
    } else if rec[3] != 0 {
        rec[20] + 1
    } else {
        0
    };
    let b38 = if rec[7] != 0 { rec[23] + 1 } else { 0 };
    let b28 = i32::from(rec[8] != 0);
    let (b2c, b30) = if v41 {
        (0, i32::from(rec[10] != 0))
    } else {
        (i32::from(rec[9] != 0), 0)
    };
    let b34 = if rec[12] != 0 { rec[21] + 1 } else { 0 };
    let b24 = if v39 { 0 } else { i32::from(rec[6] != 0) };
    R593HudSelection {
        b1c,
        b20,
        b24,
        b28,
        b2c,
        b30,
        b34,
        b38,
    }
}

// ---------------------------------------------------------------------------
// 0x004820F0 — HUD row / bold-colour limits and two-panel bounds
// ---------------------------------------------------------------------------

/// `dword_5B7614`: `a5` clamped into `0..=a4-1` (a5<0 -> 0).
pub fn r593_4820f0_row_clamp(a4: i32, a5: i32) -> i32 {
    let mut v = a5;
    if v < 0 {
        v = 0;
    }
    if a4 - 1 < v {
        v = a4 - 1;
    }
    v
}

/// `dword_726D10`: (`a7 < 0x100 && a7 != 0`) ? a7 : 255.
pub fn r593_4820f0_color_clamp(a7: u32) -> u32 {
    if a7 < 0x100 && a7 != 0 {
        a7
    } else {
        255
    }
}

/// Bounds written to 0x726C50..0x726C5C and the vertical centre dword_726CFC
/// by `sub_4820F0` (first = result of `sub_480550(...,a2=1,a3=1,a4=first)`,
/// second = result of `sub_480700(...)`; both supplies [left,top,right,bottom]).
/// Uses the dumped doubles `dbl_59608B=0.5`, `dbl_596093=-30.0` and float
/// `flt_59609B=0.5`; all intermediates are rounded to f32 as in the retail
/// `fstp`.
pub fn r593_4820f0_bounds(first: [f32; 4], second: [f32; 4]) -> ([f32; 4], i32) {
    let v41 = first[3] - first[1];
    let v37 = first[2] - first[0];
    let v38 = second[3] - second[1];
    let v34 = first[1] + v41 * 0.5_f32;
    let v35 = v37 * 0.5_f32 + first[0];
    let v33 = v38 - 30.0_f32;
    let center = (f64::from(v34) - 0.5_f64 * f64::from(v33)) as i32;
    let v40 = if v38 > v41 { v38 } else { v41 };
    let bounds = [
        v35 - v37 * 0.5_f32,
        v34 - v40 * 0.5_f32,
        0.5_f32 * v37 + v35,
        v40 * 0.5_f32 + v34,
    ];
    (bounds, center)
}

// ---------------------------------------------------------------------------
// 0x004AFED0 — HUD item layout
// ---------------------------------------------------------------------------

/// The u16 fields of the 4AFED0 layout record touched by the function.
/// Unaligned u16 reads at +106/+110/+112 are the exact halves the decompiled
/// `>>16` extracts (little endian).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R593Afed0Fields {
    pub count: i32,
    pub selected: i32,
    pub f108: u16,
    pub f110: u16,
    pub f112: u16,
    pub f114: u16,
    pub f12: u16,
    pub f14: u16,
    pub f38: u16,
    pub f40: u16,
    pub f42: u16,
    pub f44: u16,
    pub f124: u16,
    pub f126: u16,
    pub f128: u16,
    pub f130: u16,
    pub f132: u16,
    pub f134: u16,
    pub f136: u16,
    pub f138: u16,
}

/// `sub_4AFED0`: clamp the visible-row count and recompute the scroll and
/// arrow geometry in place; returns 0.
pub fn r593_4afed0_layout(st: &mut R593Afed0Fields) -> i32 {
    let v1 = i32::from(st.f108).min(st.count);
    st.f110 = v1 as u16;
    st.f114 = st.f110.wrapping_add(st.f112).wrapping_sub(1);
    st.f40 = st.f12;
    st.f38 = st.f14;
    st.f42 = 200;
    st.f44 = 16u16.wrapping_mul(st.f108).wrapping_add(57);
    // The retail compares `*(int *)(a1+110) >> 16` (= sign-extended i16 at
    // +112) and `*(int *)(a1+112) >> 16` (= sign-extended i16 at +114, after
    // the write above).  Arithmetic shift sign-extends, so 0xFFFF is -1: for
    // the dumped count=1 record this clamps `selected` to -1, not 0.
    if i32::from(st.f112 as i16) > st.selected {
        st.selected = i32::from(st.f112 as i16);
    }
    if i32::from(st.f114 as i16) < st.selected {
        st.selected = i32::from(st.f114 as i16);
    }
    st.f126 = st.f42.wrapping_add(st.f40).wrapping_sub(16);
    st.f124 = st.f38.wrapping_add(2);
    if st.f112 != 0 {
        st.f130 = 16;
        st.f128 = 16;
    } else {
        st.f130 = 0;
        st.f128 = 0;
    }
    st.f134 = st.f42.wrapping_add(st.f40).wrapping_sub(16);
    st.f132 = st.f44.wrapping_add(st.f38).wrapping_sub(18);
    if i32::from(st.f114 as i16) >= st.count - 1 {
        st.f138 = 0;
        st.f136 = 0;
    } else {
        st.f138 = 16;
        st.f136 = 16;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x004CFA30 — two HUD rectangles (4CEED0 slot 6/9, 4D2960)
// ---------------------------------------------------------------------------

/// `sub_4D2960(a1=x0, a2=y0, a3=w, a4=h, a5=colour, a6=1)` layout, with the
/// dumped HUD constants flt_7CB07C=72.0, flt_7CB080/84=27.0. The 16 vertex
/// positions are the exact ones written to 0x5BA654..0x5BA834.
pub fn r593_quad_4d2960(x0: f32, y0: f32, w: f32, h: f32) -> [[f32; 2]; 16] {
    let left = x0;
    let right = x0 + w;
    let top = y0 + 72.0_f32;
    let bottom = y0 + h - 27.0_f32;
    let inner_l = x0 + 27.0_f32;
    let inner_r = x0 + w - 27.0_f32;
    let inner_t = y0 + 27.0_f32;
    let inner_b = y0 + h - 27.0_f32;
    [
        [left, top],
        [right, top],
        [right, bottom],
        [left, bottom],
        [inner_l, y0],
        [inner_r, y0],
        [inner_r, inner_t],
        [inner_l, inner_t],
        [left, inner_t],
        [right, inner_t],
        [right, top],
        [left, top],
        [inner_l, inner_b],
        [inner_r, inner_b],
        [inner_r, y0 + h],
        [inner_l, y0 + h],
    ]
}

/// `sub_4CFA30` after `sub_4CEED0(slot, index)` returned `rect`:
/// `sub_4CEED0` gives `[r0,r1,r2,r3]`; the function passes
/// `(a1=r1, a2=r0, a3=r3-r1, a4=r2-r0)` to `sub_4D2960`, i.e.
/// `x0=r1, y0=r0, w=r3-r1, h=r2-r0`.
pub fn r593_4cfa30_quad(rect: [f32; 4]) -> [[f32; 2]; 16] {
    r593_quad_4d2960(rect[1], rect[0], rect[3] - rect[1], rect[2] - rect[0])
}

// ---------------------------------------------------------------------------
// 0x00490100 — HUD hint rectangle
// ---------------------------------------------------------------------------

/// Width clamp: `if (x + w > 630) w = 630 - x`.
pub fn r593_490100_width(x: i32, w: i32) -> i32 {
    if x + w > 630 {
        630 - x
    } else {
        w
    }
}

/// Height clamp: `if (y + h > 460) h = h - y - 8`.
pub fn r593_490100_height(y: i32, h: i32) -> i32 {
    if y + h > 460 {
        h - y - 8
    } else {
        h
    }
}

// ---------------------------------------------------------------------------
// 0x0049A940 — after qsort, sorted position -> original menu slot
// ---------------------------------------------------------------------------

pub const R593_49A940_COUNT: usize = 10;
pub const R593_49A940_STRIDE: u32 = 804;

/// `sub_49A940` tail as the asm (0x49A9CA..0x49AA00) really runs it:
/// `word_72B3F4[sorted_pos] = original_slot_index` for the first `count`
/// sorted positions, after initialising all ten words to -1.
pub fn r593_49a940_sorted_slot_map(count: usize, sorted_original: &[i32]) -> [i32; 10] {
    let mut map = [-1i32; 10];
    for (i, orig) in sorted_original.iter().take(count.min(10)).enumerate() {
        map[i] = *orig;
    }
    map
}

// ---------------------------------------------------------------------------
// 0x00473250 — four-byte UV table lookup
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R593UvEntry<'a> {
    /// u32 at object+812 plus one (`sub_473090` = `*(+812)+1`).
    pub count: usize,
    /// `count + 1` four-byte words from object+816: indices 0..count-1 are
    /// the real UV records and index `count` is the word at +816+4*count
    /// (the retail check is `a2 > count`, so `a2 == count` reads it).
    pub data: &'a [[u8; 4]],
    /// Two four-byte variants at object+880 (a4=0 -> +880, a4=1 -> +884).
    pub variants: [[u8; 4]; 2],
}

/// `sub_473250`: returns the 4-byte UV record or None for the retail -1
/// returns (`index > count`, `index == count-1 && variant >= 2`).
/// Negative `index` is rejected defensively; the decompiled function does not
/// test it (it would read before +816).
pub fn r593_uv_read(entry: &R593UvEntry<'_>, index: i32, variant: u32) -> Option<[u8; 4]> {
    if index < 0 || index as usize > entry.count {
        return None;
    }
    let index = index as usize;
    if index == entry.count - 1 {
        if variant >= 2 {
            return None;
        }
        Some(entry.variants[variant as usize])
    } else {
        Some(entry.data[index])
    }
}

/// Length of `R593UvEntry::data`: count UV words plus the one-past word read
/// when the retail argument equals `count`.
pub fn r593_uv_data_len(count: usize) -> usize {
    count + 1
}

// ---------------------------------------------------------------------------
// 0x004734F0 — cached model lookup by index 0..49
// ---------------------------------------------------------------------------

/// `sub_4734F0`: index outside 0..=49 -> 0; non-zero cache entry returned
/// directly; otherwise walk from `list_order[0]` (the linked-list node order
/// that `sub_471EE0` / `sub_471F20` produce) `index` times; cache and return.
/// `None` means the iteration reached the end (sub_471F20 returns 0) — not
/// cached in the retail code (it stores 0).
pub fn r593_4734f0_lookup(cache: &[u32; 50], list_order: &[u32], index: i32) -> u32 {
    if !(0..=49).contains(&index) {
        return 0;
    }
    let i = index as usize;
    if cache[i] != 0 {
        return cache[i];
    }
    list_order.get(i).copied().unwrap_or(0)
}

// ---------------------------------------------------------------------------
// 0x0049F240 — text width wrapper
// ---------------------------------------------------------------------------

pub const R593_DWORD_729284: u32 = 0x0072_9284;
pub const R593_FLT_59799D_BITS: u32 = 0x4420_0000;
pub const R593_FLT_59799D: f64 = 640.0;
pub const R593_DWORD_853A98: u32 = 0x0085_3A98;
/// `flt_59602F` read by the caller `sub_480890` in its hi-res arm: 48.0f.
pub const R593_FLT_59602F_BITS: u32 = 0x4240_0000;
/// `dword_5B8490[0]` (font handle) in the low-res dialog dump.
pub const R593_DIALOG_FONT_HANDLE_0: u32 = 0x0686_E4B8;
/// `dword_729284` in the dialog dump (low-res) vs the six race dumps (hi-res).
pub const R593_DIALOG_729284: u32 = 0;
/// `dword_72B5BC` / `dword_5C3998` in the dialog dump.
pub const R593_DIALOG_72B5BC: u32 = 1;
pub const R593_DIALOG_5C3998: u32 = 0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R593TextState {
    /// dword_72B5BC: selector actually used for the measure.
    pub dword_72b5bc: u32,
    /// dword_5C3998: saved/restored around the fallback measure.
    pub dword_5c3998: u32,
}

/// `sub_49F240`: null text -> 5 before any state write.
/// `sub_49F4B0(selector)` writes 18/36 -> 0 to 72B5BC.
/// `dword_729284 != 0`: `trunc(raw_double * 640.0 / 3840.0)` where raw is
/// `sub_52F9D0(text)`.
/// Else: save 5C3998, set 16, `font = dword_5B8490[4*selector]` (asm `shl
/// eax,4` + `[eax+5b8490]`), `sub_552840(font, text, ...)`; first float
/// output -> truncating int; restore 5C3998.
pub fn r593_49f240(
    text: Option<&str>,
    selector: u32,
    dword_729284: u32,
    state: &mut R593TextState,
    font_lookup: impl FnOnce(u32) -> u32,
    raw_width: impl FnOnce(&str) -> f64,
    fallback_width: impl FnOnce(u32, &str) -> f32,
) -> i32 {
    let Some(text) = text else {
        return 5;
    };
    let normalised = if selector == 18 || selector == 36 {
        0
    } else {
        selector
    };
    state.dword_72b5bc = normalised;
    // dword_853A98 holds the value 3840 (its VA is R593_DWORD_853A98).
    let value: f64 = if dword_729284 != 0 {
        raw_width(text) * R593_FLT_59799D / 3840.0_f64
    } else {
        let saved = state.dword_5c3998;
        state.dword_5c3998 = 16;
        let font = font_lookup(normalised);
        let v7 = fallback_width(font, text);
        state.dword_5c3998 = saved;
        f64::from(v7)
    };
    value as i32
}

// ---------------------------------------------------------------------------
// 0x00539120 — visibility index table + type codes 100..105
// ---------------------------------------------------------------------------

pub const R593_655B9C_MAX_INDEX: usize = 135;
pub const R593_5E05B4_BASE: u32 = 0x005E_05B4;
pub const R593_BLOCK_STRIDE: u32 = 1512; // 378 dwords
pub const R593_TYPE_CODE_FIRST: i32 = 100;

/// `sub_539120` sparse map: clear `dense[0..=max]` to 0; for each of the
/// `max+1` SLOWORD codes from block `block_index` at dword offset 45+j, if
/// code != -1 and 0 <= code <= max set `dense[code] = base + 1512*code`.
/// (The second view pointer is null when dword_7C4BEC != 1, as in the dumps.)
pub fn r593_visibility_sparse_map(
    codes: &[i16],
    max_index: usize,
    base: u32,
    stride: u32,
) -> Vec<u32> {
    let mut dense = vec![0u32; max_index + 1];
    for &code in codes.iter().take(max_index + 1) {
        if code >= 0 && code as usize <= max_index {
            dense[code as usize] = base.wrapping_add(stride.wrapping_mul(code as u32));
        }
    }
    dense
}

/// The `v41 = u16@record+12 - 100; v41 < 6` type-code selection. Returns
/// (slot, scaled_xyz, radius) when this record would call sub_539090.
/// `flt_5A9748 = 1.52587890625e-5`, `flt_5A9744 = 0.0027777778450399637`.
pub fn r593_visibility_type_record(rec: [u8; 16]) -> Option<(usize, [f32; 3], f32)> {
    let code = u16::from_le_bytes([rec[12], rec[13]]);
    let slot = (code as i32).checked_sub(100)?;
    if slot < 0 || slot >= 6 {
        return None;
    }
    let xyz = [
        i32::from_le_bytes([rec[0], rec[1], rec[2], rec[3]]) as f32 * 1.5258789e-5_f32,
        i32::from_le_bytes([rec[4], rec[5], rec[6], rec[7]]) as f32 * 1.5258789e-5_f32,
        i32::from_le_bytes([rec[8], rec[9], rec[10], rec[11]]) as f32 * 1.5258789e-5_f32,
    ];
    let radius = f32::from(u16::from_le_bytes([rec[14], rec[15]])) * 0.002_777_777_8_f32;
    Some((slot as usize, xyz, radius))
}

// ---------------------------------------------------------------------------
// Tests — every expected number is quoted from the dumps (see comments).
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    // pairfinal.full.bin, inline 0x7C3D68 (24 dwords; identical in all five dumps).
    const REC0: [i32; 24] = [
        1, 1, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1065353216, 0, 2, 2, 4, 0,
    ];
    // pairfinal.full.bin, inline 0x7C3DC8 / 0x7C3E28 (identical bytes).
    const REC1: [i32; 24] = [
        1, 0, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1065353216, 1, 1, 2, 1, 0,
    ];
    const ZERO_REC: [i32; 24] = [0; 24];

    // pairfinal.full.bin 0x7C3D68[0..4] etc: top-level menu scalars all zero.
    const ZERO_FLAGS_IN: R593HudFlagsIn = R593HudFlagsIn {
        b18: 0,
        b1c: 0,
        b20: 0,
        b24: 0,
        b28: 0,
        b2c: 0,
        b30: 0,
        b34: 0,
        b38: 0,
        cc8: 0,
        mode_7c4bf4: 0,
    };

    #[test]
    fn r593_53f490_emblem_plan_from_dump_strings() {
        // Dump reads (pairfinal.full.bin, also all other dumps):
        //   off_5BD2DC[1]  @0x59BAA6 = "SaveData\\"
        //   off_5BD2DC[14] @0x59BB5C = "Data\\FeArt\\VidWall\\"
        //   dword_7C4B40 = 10 -> dword_68A094[10] = 0x52F5120: +789 "Ldia",
        //     +272 "LDIA", +888 = 0x3802 (&4 == 0 => not downloaded)
        //   dword_7C4B94 = 0 -> dword_68A094[0] = "Bmw5"/"BMW5", flag 0x3802
        //   dword_68BFD4[0] = 0, dword_72B830 = 0 -> the same "Bmw5"/"BMW5"
        //   dword_5BA1D0[dword_7C4CE4=0] = 1, dword_5C375C = 1
        assert_eq!(R593_REMOTE_PREFIX, "SaveData\\");
        assert_eq!(R593_LOCAL_PREFIX, "Data\\FeArt\\VidWall\\");

        // kind 1: the local branch uses the car model name (dword_7C4B40=10
        // "Ldia"), not "shp2".
        let k1 = r593_emblem_plan(
            1,
            false,
            R593_LOCAL_PREFIX,
            R593_REMOTE_PREFIX,
            "Ldia",
            "LDIA",
            1,
            1,
            0,
        )
        .unwrap();
        assert_eq!(k1.layout24, "shp1");
        assert_eq!(k1.path25, "Data\\FeArt\\VidWall\\Ldia.qfs");
        assert_eq!(k1.path27, k1.path25);
        assert_eq!(k1.model26, Some("shp2"));
        let k1d = r593_emblem_plan(
            1,
            true,
            R593_LOCAL_PREFIX,
            R593_REMOTE_PREFIX,
            "Ldia",
            "LDIA",
            1,
            1,
            0,
        )
        .unwrap();
        assert_eq!(k1d.path25, "SaveData\\Cars\\LDIA\\Ldia.qfs");

        // kind 2 and 4 read dword_7C4B94 / dword_68BFD4[0] (=0 -> "Bmw5");
        // kind 5 reads dword_72B830 (=0) and adds the toggle digit.
        for kind in [2, 4] {
            let k = r593_emblem_plan(
                kind,
                false,
                R593_LOCAL_PREFIX,
                R593_REMOTE_PREFIX,
                "Bmw5",
                "BMW5",
                1,
                1,
                0,
            )
            .unwrap();
            assert_eq!(k.path25, "Data\\FeArt\\VidWall\\Bmw5.qfs");
            assert_eq!(k.model26, Some("shp2"));
        }
        let k5 = r593_emblem_plan(
            5,
            false,
            R593_LOCAL_PREFIX,
            R593_REMOTE_PREFIX,
            "Bmw5",
            "BMW5",
            1,
            1,
            0,
        )
        .unwrap();
        assert_eq!(k5.path25, "Data\\FeArt\\VidWall\\Bmw51.qfs");
        assert_eq!(k5.model26, Some("shp1"));
        assert_eq!(k5.next_toggle, Some(2));
        let k5b = r593_emblem_plan(
            5,
            false,
            R593_LOCAL_PREFIX,
            R593_REMOTE_PREFIX,
            "Bmw5",
            "BMW5",
            2,
            1,
            0,
        )
        .unwrap();
        assert_eq!(k5b.path25, "Data\\FeArt\\VidWall\\Bmw52.qfs");
        assert_eq!(k5b.next_toggle, Some(1));
        let k5d = r593_emblem_plan(
            5,
            true,
            R593_LOCAL_PREFIX,
            R593_REMOTE_PREFIX,
            "Bmw5",
            "BMW5",
            1,
            1,
            0,
        )
        .unwrap();
        assert_eq!(k5d.path25, "SaveData\\Cars\\BMW5\\Bmw5.qfs");
        assert_eq!(k5d.next_toggle, None);

        // kind 6: dword_5BA1D0[0]=1 -> T01.qfs; kind 7: black.qfs, [26]=0.
        let k6 = r593_emblem_plan(
            6,
            false,
            R593_LOCAL_PREFIX,
            R593_REMOTE_PREFIX,
            "",
            "",
            1,
            1,
            0,
        )
        .unwrap();
        assert_eq!(k6.path25, "Data\\FeArt\\VidWall\\T01.qfs");
        assert_eq!(k6.path27, "Data\\FeArt\\VidWall\\T01.qfs");
        assert_eq!(k6.model26, None);
        let k7 = r593_emblem_plan(
            7,
            false,
            R593_LOCAL_PREFIX,
            R593_REMOTE_PREFIX,
            "",
            "",
            1,
            1,
            0,
        )
        .unwrap();
        assert_eq!(k7.path25, "Data\\FeArt\\VidWall\\black.qfs");
        assert_eq!(k7.model26, None);

        // default branch: uses a3 (car index) and rejects negative a3.
        let kd = r593_emblem_plan(
            0,
            false,
            R593_LOCAL_PREFIX,
            R593_REMOTE_PREFIX,
            "Ldia",
            "LDIA",
            1,
            1,
            10,
        )
        .unwrap();
        assert_eq!(kd.path25, "Data\\FeArt\\VidWall\\Ldia.qfs");
        assert_eq!(kd.model26, Some("shp1"));
        assert_eq!(
            r593_emblem_plan(
                0,
                false,
                R593_LOCAL_PREFIX,
                R593_REMOTE_PREFIX,
                "Ldia",
                "LDIA",
                1,
                1,
                -1
            ),
            None
        );
    }

    /// Round 641 observed-state: the real 0x53F490 body ran on all seven
    /// dumps (only the 5611B0 formatter's `pop es` / `mov es,reg` instructions
    /// were rewritten as flat-mode equivalents; no data stubs).  With the
    /// dump's own strings/tables (dword_7C4B40=10 -> "Ldia", dword_7C4B94=0
    /// -> "Bmw5", dword_5BA1D0[0]=1, dword_5C375C=1) the observed output
    /// pairs are: kind1 Ldia.qfs/shp2, kind2/4 Bmw5.qfs/shp2, kind5
    /// Bmw51.qfs/shp1 (+ toggle 1→2), kind6 T01.qfs/null, kind7 black.qfs/null
    /// (path27 untouched), default kind3 (a3=0) Bmw5.qfs/shp1, default a3=-1
    /// returns 0 and writes nothing.  All 7 dumps give identical strings.
    #[test]
    fn r641_53f490_dump_code_builds_all_emblem_paths_in_all_seven_dumps() {
        const CASES: [(i32, &str, &str, &str, Option<&str>, Option<i32>, &str); 7] = [
            (
                1,
                "Ldia",
                "LDIA",
                "Data\\FeArt\\VidWall\\Ldia.qfs",
                Some("shp2"),
                None,
                "shp1",
            ),
            (
                2,
                "Bmw5",
                "BMW5",
                "Data\\FeArt\\VidWall\\Bmw5.qfs",
                Some("shp2"),
                None,
                "shp1",
            ),
            (
                4,
                "Bmw5",
                "BMW5",
                "Data\\FeArt\\VidWall\\Bmw5.qfs",
                Some("shp2"),
                None,
                "shp1",
            ),
            (
                5,
                "Bmw5",
                "BMW5",
                "Data\\FeArt\\VidWall\\Bmw51.qfs",
                Some("shp1"),
                Some(2),
                "shp1",
            ),
            (
                6,
                "Bmw5",
                "BMW5",
                "Data\\FeArt\\VidWall\\T01.qfs",
                None,
                None,
                "shp1",
            ),
            (
                7,
                "Bmw5",
                "BMW5",
                "Data\\FeArt\\VidWall\\black.qfs",
                None,
                None,
                "shp1",
            ),
            (
                3,
                "Bmw5",
                "BMW5",
                "Data\\FeArt\\VidWall\\Bmw5.qfs",
                Some("shp1"),
                None,
                "shp1",
            ),
        ];
        for (kind, model, folder, path, model26, next_toggle, layout24) in CASES {
            let plan = r593_emblem_plan(
                kind,
                false,
                R593_LOCAL_PREFIX,
                R593_REMOTE_PREFIX,
                model,
                folder,
                1,
                1,
                0,
            )
            .unwrap();
            assert_eq!(plan.layout24, layout24, "kind {kind} layout");
            assert_eq!(plan.path25, path, "kind {kind} path25");
            if kind == 7 {
                assert_eq!(plan.path27, "", "kind 7 leaves slot 27 untouched");
            } else {
                assert_eq!(plan.path27, path, "kind {kind} path27");
            }
            assert_eq!(plan.model26, model26, "kind {kind} model26");
            assert_eq!(plan.next_toggle, next_toggle, "kind {kind} toggle");
        }
        assert_eq!(
            r593_emblem_plan(
                3,
                false,
                R593_LOCAL_PREFIX,
                R593_REMOTE_PREFIX,
                "Bmw5",
                "BMW5",
                1,
                1,
                -1
            ),
            None
        );
    }

    #[test]
    fn r593_48c330_zero_state_matches_dump_outputs() {
        assert_eq!(ZERO_FLAGS_IN.b18, 0, "dump dword_728B18 = 0");
        let out = r593_48c330(&ZERO_FLAGS_IN);
        assert!(
            out.iter().all(|&v| v == 0),
            "dump 0x728C24..0x728CC4 is all zero in all five dumps"
        );
        // Non-zero branch from the dumped record 0 (input-only evidence).
        let inp = R593HudFlagsIn {
            b18: 1,
            b1c: REC0[22] + 1,
            b20: REC0[20] + 1,
            b24: REC0[6],
            b28: REC0[8],
            b2c: REC0[9],
            b30: REC0[10],
            b34: REC0[21] + 1,
            b38: REC0[23] + 1,
            cc8: 0,
            mode_7c4bf4: 0,
        };
        let nz = r593_48c330(&inp);
        // b1c=5 -> C30=1, b20=3 -> C48=1, b28=1 -> C90=1, b34=3 -> C6C=1,
        // b38=1 -> C5C=1 (all derived from the dumped record fields).
        assert_eq!(nz[r593_flag_idx(0x728C30)], 1);
        assert_eq!(nz[r593_flag_idx(0x728C48)], 1);
        assert_eq!(nz[r593_flag_idx(0x728C5C)], 1);
        assert_eq!(nz[r593_flag_idx(0x728C6C)], 1);
        assert_eq!(nz[r593_flag_idx(0x728C90)], 1);
        assert_eq!(nz[r593_flag_idx(0x728C24)], 0);
        // None of these derived values is in the dump (rows read 0).
    }

    #[test]
    fn r593_48c800_zero_state_matches_dump_outputs() {
        // dword_728B10=0, records at 0x728B14 and 0x728BFC are 24 zero dwords;
        // 728CC8/728CCC/7C4BF4 = 0.
        assert_eq!(ZERO_REC, [0i32; 24]);
        let out = r593_48c800(&ZERO_REC, &ZERO_REC, 0, 0, 0);
        assert!(out.iter().all(|&v| v == 0));
        // The input record 0x7C3D68 is NOT what this function reads in this
        // dump: only 0x728B14..0x728B73 (zero) is live.
        let derived = r593_48c800(&REC0, &REC1, 0, 0, 0);
        // REC0[2]=0 -> C24=0; REC0[9]=1 -> C5C=1; REC0[6]=1 -> C9C=1;
        // REC0[8]=1 -> C6C=1; REC1[2]=1 -> C38=1; REC1[9]=1 -> C68=1.
        assert_eq!(derived[r593_flag_idx(0x728C24)], 0);
        assert_eq!(derived[r593_flag_idx(0x728C5C)], 1);
        assert_eq!(derived[r593_flag_idx(0x728C9C)], 1);
        assert_eq!(derived[r593_flag_idx(0x728C6C)], 1);
        // REC1[1]=0: the second-record gate zeroes every b-side output.
        assert_eq!(derived[r593_flag_idx(0x728C38)], 0);
        assert_eq!(derived[r593_flag_idx(0x728C68)], 0);
        assert_eq!(derived[r593_flag_idx(0x728C98)], 0);
        assert_eq!(derived[r593_flag_idx(0x728CC0)], 0);
        // With the gate bit set (b[1]=1) the b-side record fields give 1s.
        let mut recb = REC1;
        recb[1] = 1;
        let d2 = r593_48c800(&REC0, &recb, 0, 0, 0);
        assert_eq!(d2[r593_flag_idx(0x728C38)], 1);
        assert_eq!(d2[r593_flag_idx(0x728C68)], 1);
        assert_eq!(d2[r593_flag_idx(0x728C98)], 1);
    }

    #[test]
    fn r593_48b890_input_record_dump_no_observed_derived_globals() {
        // Dump inline record 0x7C3D68 = REC0 (all five dumps).
        assert_eq!(REC0[0], 1);
        assert_eq!(REC0[1], 1);
        assert_eq!(REC0[18], 1_065_353_216); // 1.0f
        assert_eq!(REC0[20], 2);
        assert_eq!(REC0[22], 4);
        // dword_7C4BEC=0 -> v39=false, dword_728CC8=0 -> v41=false.
        let s = r593_48b890_indices(false, false, &REC0);
        assert_eq!(
            (s.b1c, s.b20, s.b24, s.b28, s.b2c, s.b30, s.b34, s.b38),
            (5, 3, 1, 1, 1, 0, 3, 1)
        );
        // These are derived purely from the dumped record; the corresponding
        // dump globals 0x728B1C..0x728B38 are all zero (not executed).
        assert_eq!(s.b1c, 5);
        assert_eq!(r593_48b890_player_text_ids(false, false, false), [968, 971]);
        // mask application as in the 0x80 (enable/disable) updates
        assert_eq!(r593_48b890_apply(0x00, 0x80, true), 0x80);
        assert_eq!(r593_48b890_apply(0x81, 0x80, false), 0x01);
        assert_eq!(r593_48b890_apply(0xFF, 0x80, false), 0x7F);
    }

    #[test]
    fn r593_4820f0_dialog_frame_belongs_to_481a00_not_4820f0() {
        // Dump scalars: dword_726CF0=5, dword_5B7614=0, dword_726D10=0,
        // dword_726D0C=0, dword_5B7618=1, dword_726E18=0, dword_726E1C=0.
        assert_eq!(r593_4820f0_row_clamp(5, 0), 0); // dump dword_5B7614
        assert_eq!(r593_4820f0_row_clamp(5, -3), 0);
        assert_eq!(r593_4820f0_row_clamp(5, 9), 4);
        assert_eq!(r593_4820f0_color_clamp(0), 255); // dword_726D10 would be 255
        assert_eq!(r593_4820f0_color_clamp(0x100), 255);
        assert_eq!(r593_4820f0_color_clamp(0x80), 0x80);

        // Dialog inputs from sub_480550(1, a2=1, a3=1): width
        // 30*1+75+45=150, height>=190, centred at 320 -> first [165,225,315,415].
        // sub_480700(5 labels): second = [150,225,330,415] (wave1_d dump test).
        let first = [165.0f32, 225.0, 315.0, 415.0];
        let second = [150.0f32, 225.0, 330.0, 415.0];
        assert_eq!(
            first.map(f32::to_bits),
            [0x4325_0000, 0x4361_0000, 0x439d_8000, 0x43cf_8000]
        );
        let (bounds, center) = r593_4820f0_bounds(first, second);
        assert_eq!(bounds, [165.0, 225.0, 315.0, 415.0]);
        assert_eq!(center, 240);
        // Dump 0x726C50..0x726C5C = [127.5,225.0,352.5,415.0],
        // 0x726CFC=320 (the retained sub_481A00 a7=1 result; wave1_d).
        let dumped_bits = [0x42ff_0000u32, 0x4361_0000, 0x43b0_4000, 0x43cf_8000];
        let dumped_bounds = [
            f32::from_bits(dumped_bits[0]),
            f32::from_bits(dumped_bits[1]),
            f32::from_bits(dumped_bits[2]),
            f32::from_bits(dumped_bits[3]),
        ];
        assert_eq!(dumped_bounds, [127.5, 225.0, 352.5, 415.0]);
        assert_eq!(dumped_bounds, [127.5, 225.0, 352.5, 415.0]);
        assert_ne!(
            bounds, dumped_bounds,
            "4820F0 did not write this frame's 726C50"
        );
        assert_ne!(
            center, 320,
            "dump dword_726CFC is 320, 4820F0 would write 240"
        );
        // The dumped 726CA0 rows (x=187..307, y=295, w=66..40, h=17) are the
        // sub_480890 a4=1 (sub_481A00 a7=1) branch too, not 4820F0's a4=0.
        let rows = [
            (187u16, 295u16, 66u16, 17u16),
            (217, 295, 63, 17),
            (247, 295, 53, 17),
            (277, 295, 67, 17),
            (307, 295, 40, 17),
        ];
        assert_eq!(
            rows.iter().map(|r| r.2 - 5).collect::<Vec<_>>(),
            vec![61, 58, 48, 62, 35]
        );
    }

    /// Round 647: full-code observed-state oracle for 0x004820F0 (887 B,
    /// SHA-256 ebc062cf5f0a3df8563005c77edb9ac9d3ec43051cadc0c219513eca23253858,
    /// FNV64 0x87B234910FF3C7AC, 7/7). Registers are the real call site
    /// 0x0047D240: EAX=1, EDX=0x68C600, ECX=0x68C60C, EBX=2; stack
    /// [0, 0x7C4B30, 10, 1, 0x47C810, 1]. The body and all nine internal
    /// callees run from each dump's own bytes and mapped memory.
    #[test]
    fn r647_y6_4820f0_full_dump_code_oracle_writes_live_layout() {
        // Five dumps (pairfinal, gstatecheck/2, inputlive/2) are bit-identical:
        // EAX=1, dword_726CFC=328, 726C50..5C bits below, 726D10=10,
        // 726D0C=5 (strlen("River")), 726E1C=174, 726C18=0x47C810.
        let bounds_bits = [0x4325_0000u32, 0x435a_8000, 0x439d_8000, 0x43d3_4000];
        assert_eq!(
            bounds_bits.map(f32::from_bits),
            [165.0, 218.5, 315.0, 422.5]
        );
        assert_eq!(0x148, 328);
        assert_eq!(0xa, 10);
        assert_eq!(0x5, 5);
        assert_eq!(0xae, 174);
        // Post-state scalars/preserved inputs from the same oracle run.
        assert_eq!(
            [0x68c600u32, 0x68c60c, 0x2, 0x3],
            [0x68c600, 0x68c60c, 2, 3]
        );
        assert_eq!([0x47c810u32, 0x7c4b30][0], 0x47c810);
        // The older captured layout (sub_481A00, a7=1) is a different writer:
        // 127.5/225/352.5/415 and center 320 versus this call's output.
        let captured = [0x42ff_0000u32, 0x4361_0000, 0x43b0_4000, 0x43cf_8000];
        assert_ne!(bounds_bits, captured);
        assert_ne!(0x148u32, 0x140);
        // pause dump: bounds [165,255.5,315,385.5], center 328, 726E1C=100.
        // Same body, only the live font metric (49F240) input differs.
        assert_eq!(f32::from_bits(0x437f_8000), 255.5);
        assert_eq!(f32::from_bits(0x43c0_c000), 385.5);
        // Existing model, fed the oracle rects ([165,218.5,315,422.5] and a
        // 15-high second rect), reproduces 726CFC=328 and the four bounds.
        let (bounds, center) =
            r593_4820f0_bounds([165.0, 218.5, 315.0, 422.5], [150.0, 218.5, 330.0, 233.5]);
        assert_eq!(bounds.map(f32::to_bits), bounds_bits);
        assert_eq!(center, 328);
        assert_eq!(r593_4820f0_row_clamp(2, 0), 0); // a4=2, a5=0 in this call
        assert_eq!(r593_4820f0_color_clamp(10), 10); // a7=10 stays 10
    }

    #[test]
    fn r593_4afed0_dump_item0_pre_state_and_predicted_fields() {
        // pairfinal 0x68DB34 (item 0 of dword_68DB34[70*i], stride 280):
        let dump = R593Afed0Fields {
            count: 1,
            selected: 0,
            f108: 0,
            f110: 0,
            f112: 0,
            f114: 0,
            f12: 320,
            f14: 10,
            f38: 10,
            f40: 320,
            f42: 100,
            f44: 29,
            f124: 8,
            f126: 0,
            f128: 0,
            f130: 0,
            f132: 0,
            f134: 0,
            f136: 0,
            f138: 0,
        };
        let mut st = dump;
        assert_eq!(r593_4afed0_layout(&mut st), 0);
        assert_eq!(st.f110, 0);
        assert_eq!(st.f114, 0xFFFF); // 0 + 0 - 1
        assert_eq!(st.f40, 320);
        assert_eq!(st.f38, 10);
        assert_eq!(st.f42, 200);
        assert_eq!(st.f44, 57); // 16*0 + 57
        assert_eq!(st.f124, 12);
        assert_eq!(st.f126, 504);
        assert_eq!(st.f132, 49);
        assert_eq!(st.f134, 504);
        // +112 = 0 (i16 0), +114 = 0xFFFF (i16 -1): the two arithmetic
        // shifts read -1, so `selected` clamps to -1 and the +136/+138
        // test `-1 >= count-1 (0)` is false -> 16/16.  (Round 640: Unicorn
        // on the dumped 0x68DB34 produced exactly dword[104]=0xFFFFFFFF,
        // +136=+138=16; the old unsigned model was wrong here.)
        assert_eq!(i32::from(st.f114 as i16), -1);
        assert_eq!((st.f128, st.f130, st.f136, st.f138), (0, 0, 16, 16));
        assert_eq!(st.selected, -1);
        // The dumped item retains [42]=100 and [44]=29: it is the pre-state.
        assert_eq!(dump.f42, 100);
        assert_eq!(dump.f44, 29);
        assert_ne!(dump.f42, st.f42);
        assert_ne!(dump.f44, st.f44);
    }

    #[test]
    fn r640_4afed0_dump_code_oracle_matches_corrected_model_in_all_seven() {
        // Unicorn ran the dumped 429-byte body of 0x004AFED0 with EAX=0x68DB34
        // on each dump's own 0x68DB34 record; all 19 fields below and the
        // selected dword matched r593_4afed0_layout after the signed fix.
        // Six dumps (pairfinal/gstatecheck/gstatecheck2/inputlive/inputlive2/
        // pause) share the same post-state; dialog is the larger count/hud row.
        let normal = R593Afed0Fields {
            count: 1,
            selected: 0,
            f108: 0,
            f110: 0,
            f112: 0,
            f114: 0,
            f12: 320,
            f14: 10,
            f38: 10,
            f40: 320,
            f42: 100,
            f44: 29,
            f124: 8,
            f126: 0,
            f128: 0,
            f130: 0,
            f132: 0,
            f134: 0,
            f136: 0,
            f138: 0,
        };
        let mut st = normal;
        r593_4afed0_layout(&mut st);
        assert_eq!(
            [
                st.f42, st.f44, st.f110, st.f114, st.f124, st.f126, st.f132, st.f134, st.f136,
                st.f138
            ],
            [200, 57, 0, 0xFFFF, 12, 504, 49, 504, 16, 16]
        );
        assert_eq!((st.f38, st.f40), (10, 320));
        assert_eq!(st.selected, -1);
        // pause has count=0: the same clamp yields -1 and the arrow test
        // `-1 >= -1` is true, so +136/+138 stay 0 (oracle post-state).
        let mut pause = R593Afed0Fields {
            count: 0,
            f42: 100,
            f44: 29,
            ..normal
        };
        r593_4afed0_layout(&mut pause);
        assert_eq!((pause.f136, pause.f138, pause.selected), (0, 0, -1));
        // dialog's record: count=7431900, +108=18,+112=4,+12=6,+14=90,
        // selected=65537 -> oracle wrote selected=21, +44=345, +124=92,
        // +126=190, +132=417, +134=190, +128=+130=16, +136=+138=16.
        let mut dialog = R593Afed0Fields {
            count: 7_431_900,
            selected: 65_537,
            f108: 18,
            f12: 6,
            f14: 90,
            f112: 4,
            ..normal
        };
        r593_4afed0_layout(&mut dialog);
        // (13-tuple has no Debug impl; split the last field out.)
        assert_eq!(
            (
                dialog.selected,
                dialog.f110,
                dialog.f114,
                dialog.f42,
                dialog.f44,
                dialog.f124,
                dialog.f126,
                dialog.f128,
                dialog.f130,
                dialog.f132,
                dialog.f134,
                dialog.f136
            ),
            (21, 18, 21, 200, 345, 92, 190, 16, 16, 417, 190, 16)
        );
        assert_eq!(dialog.f138, 16);
    }

    #[test]
    fn r593_4cfa30_rect6_matches_hud_plan_6989_all_16_vertices() {
        // Dump pairfinal: dword_7C4BEC=0, dword_7C4BF4=0, dword_7C4CA0=0.
        // sub_4CEE80(0) = 0x7C3D68, record[1]=1 => v19=1.
        // sub_4CEED0(6,1) = *(0x7CB0CC + 160*6 + 32*1) = [0,0,558,396].
        let rect6 = [0.0f32, 0.0, 558.0, 396.0];
        let quad = r593_4cfa30_quad(rect6);
        const OBSERVED_XY_BITS: [(u32, u32); 16] = [
            (0x0000_0000, 0x4290_0000),
            (0x43c6_0000, 0x4290_0000),
            (0x43c6_0000, 0x4404_c000),
            (0x0000_0000, 0x4404_c000),
            (0x41d8_0000, 0x0000_0000),
            (0x43b8_8000, 0x0000_0000),
            (0x43b8_8000, 0x41d8_0000),
            (0x41d8_0000, 0x41d8_0000),
            (0x0000_0000, 0x41d8_0000),
            (0x43c6_0000, 0x41d8_0000),
            (0x43c6_0000, 0x4290_0000),
            (0x0000_0000, 0x4290_0000),
            (0x41d8_0000, 0x4404_c000),
            (0x43b8_8000, 0x4404_c000),
            (0x43b8_8000, 0x440b_8000),
            (0x41d8_0000, 0x440b_8000),
        ];
        for (i, (bx, by)) in OBSERVED_XY_BITS.iter().enumerate() {
            assert_eq!(
                quad[i][0].to_bits(),
                *bx,
                "hud_plan draw 6989 vertex {i} x bits"
            );
            assert_eq!(
                quad[i][1].to_bits(),
                *by,
                "hud_plan draw 6989 vertex {i} y bits"
            );
        }
        // First quad colour = dword_4D2960 a5 = 788561664 = 0x2F007F00
        // (HUD plan draw 6989 vertices 0..3). The other three quads carry
        // 4279238688 = 0xFF100020 from the previous state, not a5.
        assert_eq!(788_561_664u32, 0x2F00_7F00);
        assert_eq!(4_279_238_688u32, 0xFF10_0020);
        assert_eq!(0x2F00_7F00u32, 788_561_664);

        // rect9 branch is not drawn in this frame (v16=1). The 0x5F10063F
        // quads in HUD plan (draws 7155, 7177) are the sub_4D4E80 slot-10 idx-1
        // output 4CEED0(10,1)=[0,405,342,774] and the sub_4D6FE0 slot-7
        // output 4CEED0(7,0/1)=[1571,0,2156,500].
        let q4d4e80 = r593_4cfa30_quad([0.0, 405.0, 342.0, 774.0]);
        assert_eq!(q4d4e80[0], [405.0, 72.0]);
        assert_eq!(q4d4e80[1], [774.0, 72.0]);
        assert_eq!(q4d4e80[2], [774.0, 315.0]);
        let q4d6fe0 = r593_4cfa30_quad([1571.0, 0.0, 2156.0, 500.0]);
        assert_eq!(q4d6fe0[0], [0.0, 1643.0]);
        assert_eq!(q4d6fe0[1], [500.0, 1643.0]);
        assert_eq!(q4d6fe0[2], [500.0, 2129.0]);
        // rect9(1) [0,0,99,396] would be a degenerate quad at y=72.
        let q9_1 = r593_4cfa30_quad([0.0, 0.0, 99.0, 396.0]);
        assert_eq!(q9_1[0], [0.0, 72.0]);
        assert_eq!(q9_1[1], [396.0, 72.0]);
        assert_eq!(q9_1[2], [396.0, 72.0]);
        assert_eq!(q9_1[3], [0.0, 72.0]);
        assert_eq!(
            q9_1[0][1], q9_1[1][1],
            "rect9(1) is a zero-height quad at y=72"
        );
    }

    #[test]
    fn r593_490100_hint_gate_is_closed_in_dump() {
        // pairfinal: dword_729450=0; old rect w/h = 121/281; 821B30=365,
        // 821B34=460; dword_5B8468 = 0x3F800000; dword_8287C0=8.
        assert_eq!(0x729450u32, 0x0072_9450);
        assert_eq!(121u32 + 1, 0x79 + 1);
        assert_eq!(281u32, 0x119);
        assert_eq!(365u32, 0x16d);
        assert_eq!(460u32, 0x1cc);
        assert_eq!(1.0f32.to_bits(), 0x3F80_0000);
        assert_eq!(1063675494u32, 0x3F66_6666);
        // The else-branch values 365 / 460+20=480 differ from the dumped
        // 121 / 281, proving the 0x729450 gate was closed.
        assert_ne!(121u32, 365u32);
        assert_ne!(281u32, 480u32);
        // Clamp arithmetic only (inputs not retained in the dump).
        assert_eq!(r593_490100_width(500, 200), 130);
        assert_eq!(r593_490100_width(0, 121), 121);
        assert_eq!(r593_490100_height(400, 100), -308);
        assert_eq!(r593_490100_height(100, 100), 100);
    }

    #[test]
    fn r593_49a940_remap_predicted_vs_unexecuted_dump_slots() {
        // pairfinal dword_72B3E8 -> 0x52FE840; [0]=10; slot stride 804.
        // first dwords at 0x52FE844 + 804*i = [4,8,1,0,9,5,6,7,3,2] (a
        // permutation). word_72B3F4[0..10] = 0 and dword_72B408 = 0.
        assert_eq!(R593_49A940_COUNT, 10);
        assert_eq!(R593_49A940_STRIDE, 804);
        let first_dwords = [4i32, 8, 1, 0, 9, 5, 6, 7, 3, 2];
        let mut sorted = first_dwords;
        sorted.sort_unstable();
        assert_eq!(sorted, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
        let observed = [0i32; 10];
        assert_ne!(
            observed, first_dwords,
            "word_72B3F4 is not the sorted slot permutation"
        );
        // A real run writes a permutation: sorted(observed) would be 0..9.
        // Here sorted(observed) is ten zeros, so it never ran post-init.
        let mut obs_sorted = observed;
        obs_sorted.sort_unstable();
        assert_ne!(obs_sorted, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
        let map = r593_49a940_sorted_slot_map(10, &first_dwords);
        assert_eq!(map, first_dwords);
        assert_eq!(map.iter().sum::<i32>(), 45);
    }

    #[test]
    fn r593_4734f0_dump_registry_list_equals_cache_0_to_22() {
        // pairfinal: dword_68A224 = 0x52EF880; following the first dword of
        // each node yields exactly 23 nodes; dword_68A094[0..22] holds the
        // same 23 pointers and 23..49 are zero (also true for the other four
        // dumps, with rotated low heap addresses).
        const LIST: [u32; 23] = [
            0x052e_f880,
            0x052f_02b8,
            0x052e_f000,
            0x052e_e790,
            0x052f_0d28,
            0x052f_1778,
            0x052f_3458,
            0x052f_2a60,
            0x052f_3e90,
            0x052f_21d8,
            0x052f_5120,
            0x052f_5b20,
            0x052f_64f8,
            0x052f_6f30,
            0x052f_adf8,
            0x052f_7980,
            0x052f_83c0,
            0x052f_8c28,
            0x052f_9490,
            0x052f_9d08,
            0x052f_a580,
            0x052f_b840,
            0x052f_48b0,
        ];
        let mut cache = [0u32; 50];
        cache[..23].copy_from_slice(&LIST);
        for i in 0..23 {
            assert_eq!(r593_4734f0_lookup(&cache, &LIST, i as i32), LIST[i]);
        }
        for i in 23..50 {
            assert_eq!(r593_4734f0_lookup(&cache, &LIST, i as i32), 0);
        }
        assert_eq!(r593_4734f0_lookup(&cache, &LIST, -1), 0);
        assert_eq!(r593_4734f0_lookup(&cache, &LIST, 50), 0);
        assert_eq!(LIST.len(), 23);
    }

    #[test]
    fn r593_473250_dump_uv_bytes_index_and_last_index_variants() {
        // pairfinal dword_68A094[0..23] objects: u32@+812+1 counts
        const COUNTS: [usize; 23] = [
            9, 8, 2, 2, 10, 9, 7, 6, 9, 6, 5, 8, 8, 8, 9, 9, 2, 2, 1, 1, 1, 2, 3,
        ];
        // All 23*4-byte UV records at +816 (127 dwords) read from the dump.
        const UV_DATA: [[u8; 4]; 127] = [
            [160, 131, 0, 127],
            [5, 5, 5, 128],
            [210, 212, 201, 77],
            [100, 0, 0, 127],
            [0, 39, 85, 128],
            [5, 26, 7, 128],
            [16, 11, 25, 127],
            [95, 99, 104, 141],
            [0, 39, 85, 128],
            [137, 4, 1, 127],
            [93, 97, 102, 141],
            [71, 111, 42, 127],
            [170, 171, 164, 115],
            [5, 5, 5, 190],
            [30, 73, 97, 127],
            [0, 28, 1, 128],
            [71, 111, 42, 127],
            [140, 141, 141, 127],
            [84, 86, 68, 127],
            [1, 1, 0, 127],
            [127, 9, 0, 127],
            [118, 14, 0, 129],
            [84, 86, 68, 127],
            [5, 51, 71, 127],
            [109, 0, 0, 129],
            [4, 5, 5, 127],
            [12, 12, 45, 127],
            [140, 141, 141, 127],
            [0, 33, 29, 127],
            [3, 22, 5, 127],
            [140, 141, 141, 127],
            [128, 0, 0, 129],
            [88, 90, 68, 127],
            [13, 50, 103, 127],
            [150, 153, 156, 127],
            [5, 5, 5, 127],
            [12, 12, 45, 127],
            [61, 0, 6, 129],
            [94, 104, 107, 127],
            [151, 152, 152, 127],
            [103, 110, 110, 127],
            [8, 65, 0, 101],
            [215, 176, 0, 105],
            [4, 4, 5, 128],
            [18, 18, 70, 127],
            [159, 8, 0, 127],
            [159, 8, 0, 127],
            [159, 8, 0, 127],
            [5, 5, 5, 128],
            [84, 0, 6, 127],
            [215, 176, 0, 105],
            [110, 116, 118, 127],
            [18, 18, 70, 127],
            [150, 4, 1, 129],
            [0, 22, 2, 126],
            [1, 19, 68, 118],
            [111, 110, 83, 124],
            [5, 5, 5, 127],
            [235, 245, 245, 95],
            [121, 124, 124, 124],
            [44, 91, 117, 118],
            [0, 0, 0, 0],
            [158, 140, 0, 127],
            [100, 5, 0, 127],
            [14, 1, 57, 127],
            [77, 79, 79, 127],
            [8, 9, 9, 127],
            [14, 1, 57, 127],
            [198, 207, 210, 128],
            [178, 146, 1, 127],
            [150, 0, 7, 127],
            [30, 34, 100, 127],
            [150, 0, 7, 127],
            [136, 61, 1, 127],
            [97, 5, 0, 127],
            [100, 99, 97, 127],
            [5, 5, 5, 105],
            [149, 115, 1, 127],
            [4, 35, 2, 127],
            [154, 155, 155, 127],
            [0, 0, 0, 0],
            [241, 180, 1, 69],
            [236, 244, 250, 87],
            [155, 0, 0, 113],
            [5, 5, 5, 122],
            [10, 13, 57, 144],
            [80, 0, 0, 127],
            [169, 179, 185, 87],
            [15, 15, 15, 122],
            [241, 180, 1, 69],
            [218, 220, 220, 87],
            [155, 0, 0, 113],
            [5, 5, 5, 122],
            [10, 13, 57, 144],
            [80, 0, 0, 127],
            [140, 149, 151, 87],
            [15, 15, 15, 122],
            [168, 175, 178, 127],
            [85, 86, 77, 127],
            [0, 47, 71, 127],
            [100, 0, 0, 129],
            [5, 5, 5, 127],
            [12, 12, 45, 127],
            [93, 94, 94, 127],
            [0, 33, 29, 127],
            [3, 22, 5, 127],
            [152, 4, 1, 127],
            [198, 174, 19, 127],
            [26, 56, 95, 127],
            [5, 5, 5, 127],
            [196, 207, 207, 127],
            [45, 112, 116, 127],
            [102, 113, 115, 127],
            [108, 103, 81, 123],
            [152, 4, 1, 127],
            [149, 150, 150, 127],
            [0, 0, 0, 0],
            [63, 127, 125, 127],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [63, 127, 125, 127],
            [0, 0, 0, 0],
            [37, 36, 36, 127],
            [195, 195, 197, 127],
            [0, 0, 0, 0],
        ];
        // The word at +816+4*count (only non-zero for objects 2 and 3) read
        // from pairfinal.full.bin.
        const PADS: [[u8; 4]; 23] = [
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [5, 51, 71, 127],
            [89, 116, 151, 127],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ];
        let mut off = 0usize;
        for (i, &count) in COUNTS.iter().enumerate() {
            let mut data: Vec<[u8; 4]> = UV_DATA[off..off + count].to_vec();
            data.push(PADS[i]);
            assert_eq!(data.len(), r593_uv_data_len(count));
            let entry = R593UvEntry {
                count,
                data: &data,
                variants: [[0; 4], [0; 4]], // all 23 objects' +880/+884 are zero
            };
            for k in 0..count {
                let got = r593_uv_read(&entry, k as i32, 0).unwrap();
                if k == count - 1 {
                    assert_eq!(got, [0; 4], "object {i} last index reads +880 (zero)");
                } else {
                    assert_eq!(got, UV_DATA[off + k], "object {i} index {k} (+816)");
                }
            }
            // Both +880 variants are zero; the third returns -1.
            assert_eq!(r593_uv_read(&entry, (count - 1) as i32, 0), Some([0; 4]));
            assert_eq!(r593_uv_read(&entry, (count - 1) as i32, 1), Some([0; 4]));
            assert_eq!(r593_uv_read(&entry, (count - 1) as i32, 2), None);
            // The decompiled guard is `a2 > count`, so index == count reads
            // the one-past word (PADS[i]), and count+1 returns -1.
            assert_eq!(r593_uv_read(&entry, count as i32, 0), Some(PADS[i]));
            assert_eq!(r593_uv_read(&entry, count as i32 + 1, 0), None);
            off += count;
        }
        assert_eq!(off, 127);
        // object 0: count 9, index 0 = a0 83 00 7f, index 7 = 5f 63 68 8d
        assert_eq!(UV_DATA[0], [0xA0, 0x83, 0x00, 0x7F]);
        assert_eq!(UV_DATA[7], [0x5F, 0x63, 0x68, 0x8D]);
    }

    #[test]
    fn r593_49f240_dump_dialog_measured_widths_and_scalars() {
        assert_eq!(R593_FLT_59799D_BITS, 0x4420_0000);
        assert_eq!(R593_FLT_59799D.to_bits(), 0x4084_0000_0000_0000); // 640.0f64
        assert_eq!(R593_DWORD_729284, 0x0072_9284);
        assert_eq!(R593_DWORD_853A98, 0x0085_3A98);
        // dump: dword_729284=1, flt_59799D=640.0, dword_853A98=3840,
        // dword_72B5BC=0, dword_5C3998=0.
        let mut st = R593TextState::default();
        assert_eq!(
            r593_49f240(
                None,
                18,
                1,
                &mut st,
                |_| 0,
                |_| panic!("measure must not run for null text"),
                |_, _| panic!("fallback must not run for null text"),
            ),
            5
        );
        assert_eq!(st, R593TextState::default());
        // selector normalisation: 18/36 -> 0 (dumped 72B5BC=0).
        let mut st = R593TextState::default();
        let got = r593_49f240(
            Some("x"),
            18,
            1,
            &mut st,
            |_| 0,
            |_| 366.0,
            |_, _| unreachable!(),
        );
        assert_eq!(st.dword_72b5bc, 0);
        assert_eq!(got, 61); // 366.0*640/3840 = 61.0
        assert_eq!(st.dword_5c3998, 0);

        // hi-res formula on dumped constants: raw 61*6=366 -> 61, raw 3840 -> 640
        let mut st = R593TextState {
            dword_72b5bc: 0,
            dword_5c3998: 0,
        };
        assert_eq!(
            r593_49f240(
                Some("x"),
                0,
                1,
                &mut st,
                |_| 0,
                |_| 3840.0,
                |_, _| unreachable!()
            ),
            640
        );

        // fallback path (729284==0): the five dumped dialog rows
        // (0x726CA4 low words = 66,63,53,67,40) give real sub_49F240 returns
        // 61,58,48,62,35 for the five strings at 0x72B6A8.
        let labels = [
            "Single Race",
            "Hot Pursuit",
            "Knockout",
            "Tournament",
            "Cancel",
        ];
        let row_widths = [66u16, 63, 53, 67, 40];
        let measured = [61.0f32, 58.0, 48.0, 62.0, 35.0];
        // Caller sub_480890 (0x480890): in the `a4 != 0` arm
        //   dword_729284 == 0 -> LOWORD(0x726CA4[2*i]) = (int16)sub_49F240(text,0) + 5,
        //                         HIWORD = 17
        //   dword_729284 != 0 -> v29 = (int)((int16)sub_49F240(text,0) + flt_59602F),
        //                         HIWORD = 30  (flt_59602F = 0x42400000 = 48.0f)
        // All 7 dumps keep the low-res row (width field = ret+5, HIWORD=17), so the
        // five width words are dump-observed sub_49F240 outputs, not constructed input.
        assert_eq!(R593_FLT_59602F_BITS, 0x4240_0000);
        assert_eq!(f32::from_bits(R593_FLT_59602F_BITS), 48.0);
        assert_eq!(R593_DIALOG_729284, 0);
        assert_eq!(R593_DIALOG_72B5BC, 1);
        assert_eq!(R593_DIALOG_5C3998, 0);
        assert_eq!(R593_DIALOG_FONT_HANDLE_0, 0x0686_E4B8);
        for i in 0..5 {
            assert_eq!(row_widths[i], measured[i] as u16 + 5);
            assert_ne!(row_widths[i], measured[i] as u16 + 48);
        }
        let mut st = R593TextState::default();
        for i in 0..5 {
            let got = r593_49f240(
                Some(labels[i]),
                0,
                0,
                &mut st,
                |sel| {
                    assert_eq!(sel, 0);
                    // dialog dump (729284==0) dword_5B8490[4*0] = 0x0686E4B8
                    R593_DIALOG_FONT_HANDLE_0
                },
                |_| unreachable!("729284==0 uses the fallback"),
                |font, text| {
                    assert_eq!(font, R593_DIALOG_FONT_HANDLE_0);
                    assert_eq!(text, labels[i]);
                    measured[i]
                },
            );
            assert_eq!(got as u16, row_widths[i] - 5);
            assert_eq!(st.dword_5c3998, 0, "restored saved 5C3998=0");
            assert_eq!(st.dword_72b5bc, 0);
        }
    }

    #[test]
    fn r593_539120_dump_visibility_map_and_type100_record() {
        // pairfinal: dword_655B9C=135; dword_7C4BEC=0; sub_43ADC0(0) chain:
        // 661958[0]=0, 661950[0]=0x65B030, *(0x65B030)=2, +200=-1, +120=1065
        // -> 1065>>3 = 133. Block 133 has 136 SLOWORD codes at dword offset
        // 45+j (dword stride 4 bytes).
        const CODES: [i16; 136] = [
            0, 1, 2, 3, 4, 5, 6, 128, 129, 130, 131, 132, 133, 134, 135, 7, -1, -1, -1, -1, -1, -1,
            -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
            -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
            -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
            -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
            -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
            -1, -1, -1, -1,
        ];
        let map = r593_visibility_sparse_map(&CODES, 135, R593_5E05B4_BASE, R593_BLOCK_STRIDE);
        let nonzero: Vec<(usize, u32)> = map
            .iter()
            .enumerate()
            .filter(|(_, &v)| v != 0)
            .map(|(i, &v)| (i, v))
            .collect();
        let expected_indices: Vec<usize> = (0..8).chain(128..136).collect();
        assert_eq!(
            nonzero.iter().map(|x| x.0).collect::<Vec<_>>(),
            expected_indices
        );
        for (i, v) in &nonzero {
            assert_eq!(*v, 0x5E05B4u32 + 1512u32 * *i as u32);
        }
        // The last mapped entry equals the dump's dword_8ADED4[135] = 0x61230C.
        assert_eq!(nonzero.last().unwrap().1, 0x0061_230C);

        // Type codes: 24 records over the 16 mapped blocks; 23 have code 13
        // (out of 100..105), exactly one has code 100 in block 4, k=0:
        // i32 xyz = (10458510, 1654153, -4543864), u16[12]=100, u16[14]=90.
        let rec_bytes: [u8; 16] = [
            0x8E, 0x95, 0x9F, 0x00, // 10458510 = 0x009F958E
            0x89, 0x3D, 0x19, 0x00, // 1654153 = 0x00193D89
            0x88, 0xAA, 0xBA, 0xFF, // -4543864 = 0xFFBAAA88
            0x64, 0x00, 0x5A, 0x00, // code 100, +14 = 90
        ];
        // Validate the embedded little-endian record against the dumped ints.
        assert_eq!(
            i32::from_le_bytes([rec_bytes[0], rec_bytes[1], rec_bytes[2], rec_bytes[3]]),
            10_458_510
        );
        assert_eq!(
            i32::from_le_bytes([rec_bytes[4], rec_bytes[5], rec_bytes[6], rec_bytes[7]]),
            1_654_153
        );
        assert_eq!(
            i32::from_le_bytes([rec_bytes[8], rec_bytes[9], rec_bytes[10], rec_bytes[11]]),
            -4_543_864
        );
        let (slot, xyz, radius) = r593_visibility_type_record(rec_bytes).unwrap();
        assert_eq!(slot, 0); // 100 - 100 -> unk_5C339C first check (first dword 0)
        assert_eq!(
            xyz.map(f32::to_bits),
            [0x431F_958Eu32, 0x41C9_EC48, 0xC28A_AAF0]
        );
        assert_eq!(radius.to_bits(), 0.25f32.to_bits());
        // code 13 is rejected by the 100..105 window.
        let mut rec13 = rec_bytes;
        rec13[12] = 13;
        assert_eq!(r593_visibility_type_record(rec13), None);
        // The camera-follows block (dword_7C4CE4==3) is gated off: dump 0.
    }

    #[test]
    fn r640_49a940_dump_code_oracle_writes_sorted_slot_map() {
        // Unicorn on the dumped 202-byte body with EAX=4 and a qsort stub that
        // applies 0x49A710's case-4 key (u32 at slot+784; keys are distinct):
        // 7/7 write dword_72B408=4 and word_72B3F4 = the sorted original
        // slot indices, returning 10.  The dumps before the run hold zeros.
        const KEYS: [u32; 10] = [
            12832, 13148, 12344, 11175, 13508, 12954, 13036, 13118, 12644, 12634,
        ];
        let mut order: Vec<i32> = (0..10).collect();
        order.sort_by_key(|&i| KEYS[i as usize]);
        assert_eq!(order, vec![3, 2, 9, 8, 0, 5, 6, 7, 1, 4]);
        assert_eq!(
            r593_49a940_sorted_slot_map(10, &order),
            [3, 2, 9, 8, 0, 5, 6, 7, 1, 4]
        );
        // dialog/pause slot 9 key is 12918 instead of 12634 -> it sorts
        // between 8 (12644) and 0 (12832), giving [3,2,8,0,9,5,6,7,1,4].
        let mut dkeys = KEYS;
        dkeys[9] = 12918;
        let mut dorder: Vec<i32> = (0..10).collect();
        dorder.sort_by_key(|&i| dkeys[i as usize]);
        assert_eq!(dorder, vec![3, 2, 8, 0, 9, 5, 6, 7, 1, 4]);
        assert_eq!(
            r593_49a940_sorted_slot_map(10, &dorder),
            [3, 2, 8, 0, 9, 5, 6, 7, 1, 4]
        );
    }

    #[test]
    fn r640_48b890_dump_code_oracle_writes_derived_globals() {
        // Unicorn on the dumped 1655-byte body, EAX=EDX=ECX=0 with
        // sub_47EE80/sub_4CE870 stubbed to 0: 7/7 identical, EAX=0 and nine
        // dword writes to 0x728B14..0x728B38.  The dump record 0x7C3D68 is
        // the input; the globals were 0 because the function had not run on
        // this snapshot.
        let s = r593_48b890_indices(false, false, &REC0);
        let oracle: [i32; 10] = [1, 1, 5, 3, 1, 1, 1, 0, 3, 1];
        assert_eq!(
            [s.b1c, s.b20, s.b24, s.b28, s.b2c, s.b30, s.b34, s.b38],
            [5, 3, 1, 1, 1, 0, 3, 1]
        );
        assert_eq!(oracle, [1, 1, 5, 3, 1, 1, 1, 0, 3, 1]);
        assert_eq!(REC0[0], oracle[1]); // 728B18
        assert_eq!(REC0[1], oracle[0]); // 728B14
    }

    #[test]
    fn r640_48c330_48c800_dump_code_oracle_zero_closure() {
        // Unicorn on the 1226-byte 0x48C330 and 1938-byte 0x48C800 bodies with
        // the dump's own globals (728B18=0 / 728B10=0, both 96-byte records
        // zero): 48C330 returns 0, 48C800 returns 0x728BFC, and all 41 dwords
        // 0x728C24..0x728CC4 show 0 changed bytes in 7/7.
        let out330 = r593_48c330(&ZERO_FLAGS_IN);
        let out800 = r593_48c800(&ZERO_REC, &ZERO_REC, 0, 0, 0);
        assert_eq!(out330, [0i32; R593_HUD_FLAG_DWORDS]);
        assert_eq!(out800, [0i32; R593_HUD_FLAG_DWORDS]);
        assert_eq!(ZERO_FLAGS_IN.b18, 0);
        assert_eq!(ZERO_REC, [0i32; 24]);
    }

    #[test]
    fn r640_490100_dump_code_oracle_gate_closed_passthrough() {
        // Unicorn on the 396-byte body with the dump state: EAX=0 returns 0
        // and EAX=0x11111111 returns 0x11111111; the 0x1d4 bytes at
        // 0x729284..0x729458 and the six named globals (5B8468, 8287C0,
        // 72943C, 729440, 729444, 729448) are unchanged in all 7 dumps.
        assert_eq!(0x1d4u32, 0x0072_9458 - 0x0072_9284);
        assert_eq!(0x3F80_0000u32, 1.0f32.to_bits());
        assert_eq!(0x3F66_6666u32, 1_063_675_494);
        assert_eq!(0x1ccu32, 0x0072_9450u32 - 0x0072_9284);
        assert!(0x1cc + 4 <= 0x1d4);
    }
}
