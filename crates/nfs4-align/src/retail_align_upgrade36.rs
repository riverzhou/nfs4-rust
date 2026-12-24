//! Complete retail models for partial ledger rows in `0x00400000..0x00430000`.
//!
//! Each model was re-derived from the x86 instruction stream of its retail
//! function and from the decompiled C listing.  The random producer
//! (`sub_5474D8`) returns a 64-bit value in `edx:eax`; callers either divide
//! it by a modulus already placed in `ecx`, or consume the low bits.  The
//! closures below take the modulus (`0` means "call and discard the result")
//! and return the remainder, so the exact draw order of every branch stays
//! observable in the tests.

#![allow(dead_code, clippy::too_many_arguments)]

fn read_u16(bytes: &[u8], off: usize) -> u16 {
    bytes
        .get(off..off + 2)
        .and_then(|s| s.try_into().ok())
        .map(u16::from_le_bytes)
        .unwrap_or(0)
}

fn read_u32(bytes: &[u8], off: usize) -> u32 {
    bytes
        .get(off..off + 4)
        .and_then(|s| s.try_into().ok())
        .map(u32::from_le_bytes)
        .unwrap_or(0)
}

/// One 28-byte sound-slot record at `unk_5CEBC0 + 28 * slot_index`.
///
/// Field offsets follow the decompiled accesses: `+0` count, `+4` timer word,
/// `+5` reload word, `+12` kind byte, `+13` symbol byte, `+14` fallback byte
/// and `+4 dword` (the imported MIXER value written by the mode-1 branch).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CueSlot {
    pub count: i32,
    pub timer: u16,
    pub reload: u16,
    pub kind: u8,
    pub symbol: u8,
    pub fallback: u8,
    pub value: u32,
}

/// `sub_423630` — road-position cue emitter.
///
/// Draws `rng() % 8000` in the two long banks (235..=485, 580..=850), in the
/// short 65..85 bank with divisor 5000 and in the final 935..940 bank (only
/// when `laps > 10`).  Above the threshold it draws a 7-bit symbol, a
/// duration and (outside mode 1) one extra advertiser draw before calling
/// `sub_42E1F0`.  Every branch that emits returns the emitter's value.
pub fn sub_423630_upgrade(
    this: u32,
    node: i32,
    laps: i32,
    mode1: bool,
    rng: &mut dyn FnMut(u32) -> u32,
    emit: &mut dyn FnMut(u32) -> i32,
) -> u32 {
    if (235..=485).contains(&node) || (580..=850).contains(&node) {
        if rng(0x1F40) > 0x1E78 {
            let symbol = rng(0) & 0x7F;
            let _duration = rng(0x64) + 28;
            if !mode1 {
                rng(0);
            }
            rng(0);
            emit(symbol);
        }
    }
    if node > 65 && node < 85 && rng(0x1388) > 0x137E {
        emit(64);
    }
    if node > 935 && node < 940 && laps > 10 {
        if rng(0x1388) > 0x1374 {
            rng(0);
            return emit(64) as u32;
        }
    }
    this
}

/// `sub_423AF0` — timed slot cue in road banks 920..=1066.
///
/// A live slot decrements its timer and, on reaching zero, emits its symbol,
/// reloads from `reload`, advances the symbol by four (clamped to 127) and
/// decrements the count.  The random gate then either emits an immediate
/// 64..127 symbol or allocates a fresh slot with a count (1..=7 when the
/// reload class is not 11..=12, otherwise class 13), reload
/// `8*(class-11) + (roll & 15) + 8`, mode-1 value or `rng() % 0xFFFF`,
/// symbol `(roll & 63)+64` and fallback `(roll & 63)+58`.
pub fn sub_423af0_upgrade(
    this: u32,
    slot_ptr: u32,
    node: i32,
    slot: &mut CueSlot,
    mode1: bool,
    a3: bool,
    rng: &mut dyn FnMut(u32) -> u32,
    emit: &mut dyn FnMut(u32) -> i32,
) -> u32 {
    let mode_value = if a3 { 49152 } else { 0x3FFF };
    if !(920..=1066).contains(&node) {
        return this;
    }
    if slot.count != 0 {
        slot.timer = slot.timer.wrapping_sub(1);
        if slot.timer == 0 {
            emit(slot.symbol as u32);
            slot.timer = slot.reload;
            slot.symbol = slot.symbol.wrapping_add(4);
            if slot.symbol > 0x7F {
                slot.symbol = 127;
            }
            slot.count -= 1;
        }
    }
    if rng(0x1F40) > 0x1EDC {
        let class = (rng(5) + 11) as u8;
        if class < 13 || slot.count != 0 {
            let symbol = (rng(0) & 0x3F) + 64;
            let _duration = rng(0x30) + 48;
            if !mode1 {
                rng(0);
            }
            return emit(symbol) as u32;
        }
        slot.count = (rng(7) + 1) as i32;
        slot.reload = (8 * (u32::from(class) - 11) + (rng(0) & 0xF) + 8) as u16;
        slot.timer = slot.reload;
        slot.kind = class;
        slot.value = if mode1 { mode_value } else { rng(0xFFFF) };
        slot.symbol = ((rng(0) & 0x3F) + 64) as u8;
        slot.fallback = ((rng(0) & 0x3F) + 58) as u8;
        return slot_ptr;
    }
    this
}

/// `sub_424B40` — two-bank road cue plus the outer 73..177 / 1219+ bank.
pub fn sub_424b40_upgrade(
    this: u32,
    node: i32,
    mode1: bool,
    rng: &mut dyn FnMut(u32) -> u32,
    emit: &mut dyn FnMut(u32) -> i32,
) -> u32 {
    if (980..=1115).contains(&node) {
        if rng(0x1F40) > 0x1F27 {
            let symbol = rng(0) & 0x7F;
            let _duration = rng(0x28) + 50;
            if !mode1 {
                rng(0);
            }
            emit(symbol);
        }
        if rng(0x1F40) > 0x1EDC {
            let symbol = (rng(0) & 0x1F) + 64;
            let _duration = rng(0x28) + 50;
            if !mode1 {
                rng(0);
            }
            emit(symbol);
        }
    }
    if node > 1218 || node < 73 || (node > 126 && node < 177) {
        if rng(0x1F40) > 0x1E14 {
            if !mode1 {
                rng(0);
            }
            let symbol = (rng(0) & 0x1F) + 64;
            rng(0);
            emit(symbol);
        }
        if rng(0x1F40) > 0x1F2C {
            if !mode1 {
                rng(0);
            }
            rng(0);
            return emit(64) as u32;
        }
    }
    this
}

/// `sub_4266B0` — local 25/26 cue, five middle banks and the outer fallback.
pub fn sub_4266b0_upgrade(
    this: u32,
    node: i32,
    laps: i32,
    word320: i32,
    mode1: bool,
    a3: bool,
    blocker: bool,
    rng: &mut dyn FnMut(u32) -> u32,
    emit: &mut dyn FnMut(u32) -> i32,
) -> u32 {
    let mode_value = if a3 { 49152 } else { 0x3FFF };
    if (node == 25 || node == 26) && (1..=3).contains(&laps) && word320 != 0 {
        emit(64);
    }
    let middle = (120..=145).contains(&node)
        || (455..=500).contains(&node)
        || (570..=615).contains(&node)
        || (670..=705).contains(&node)
        || (810..=920).contains(&node);
    if middle {
        if rng(0x1F40) > 0x1F22 && !blocker {
            let symbol = rng(0) & 0x7F;
            let _duration = rng(0x46) + 28;
            let _value = if mode1 { mode_value } else { rng(0xFFFF) };
            rng(0);
            return emit(symbol) as u32;
        }
    } else if rng(0x1F40) > 0x1F22 && !blocker {
        let symbol = rng(0) & 0x7F;
        let _duration = rng(0x46) + 28;
        if !mode1 {
            rng(0);
        }
        rng(0);
        rng(0);
        return emit(symbol) as u32;
    }
    this
}

/// `sub_425B60` — five gated road cues with the 2000-wide narrow banks.
pub fn sub_425b60_upgrade(
    this: u32,
    node: i32,
    laps: i32,
    mode1: bool,
    rng: &mut dyn FnMut(u32) -> u32,
    emit: &mut dyn FnMut(u32) -> i32,
) -> u32 {
    if (510..=560).contains(&node) {
        if !mode1 {
            rng(0);
        }
        if rng(0x1F40) > 0x1EDC {
            let symbol = rng(0) & 0x7F;
            let raw = rng(0);
            rng((raw % 0x3C) + 25);
            emit(symbol);
        }
    }
    if node <= 250 || (300..=500).contains(&node) {
        if rng(0x1F40) > 0x1EDC {
            let symbol = rng(0) & 0x7F;
            let _duration = rng(0x3C) + 28;
            if !mode1 {
                rng(0);
            }
            rng(0);
            emit(symbol);
        }
    }
    if (682..=700).contains(&node) && laps <= 5 {
        if rng(0x7D0) > 0x7C6 {
            if !mode1 {
                rng(0);
            }
            let symbol = rng(0) & 0x7F;
            rng(0);
            emit(symbol);
        }
    }
    if (643..=649).contains(&node) && laps >= 8 {
        if rng(0x7D0) > 0x7C6 {
            if !mode1 {
                rng(0);
            }
            let symbol = rng(0) & 0x7F;
            rng(0);
            return emit(symbol) as u32;
        }
    }
    this
}

/// `sub_426960` — 811..831 / <16 bank, 280..296 and 477..488 banks, blocker
/// tail at 7950.
pub fn sub_426960_upgrade(
    this: u32,
    node: i32,
    mode1: bool,
    blocker: bool,
    rng: &mut dyn FnMut(u32) -> u32,
    emit: &mut dyn FnMut(u32) -> i32,
) -> u32 {
    if (811..=831).contains(&node) || node < 0x10 {
        if rng(0x1F40) > 0x1EAA {
            let symbol = rng(0) & 0x7F;
            let _duration = rng(0x64) + 28;
            if !mode1 {
                rng(0);
            }
            rng(0);
            emit(symbol);
        }
    } else if (280..=296).contains(&node) || (477..=488).contains(&node) {
        if !mode1 {
            rng(0);
        }
        if rng(0x1F40) > 0x1EC3 {
            let symbol = rng(0) & 0x7F;
            let raw = rng(0);
            rng((raw % 0x64) + 28);
            emit(symbol);
        }
    }
    if !blocker && rng(0x1F40) > 0x1F0E {
        let symbol = rng(0) & 0x7F;
        let _duration = rng(0x46) + 28;
        if !mode1 {
            rng(0);
        }
        rng(0);
        return emit(symbol) as u32;
    }
    this
}

/// `sub_424750` — slot cue in 752..=990 and the ambient 200-wide banks.
pub fn sub_424750_upgrade(
    this: u32,
    slot_ptr: u32,
    node: i32,
    slot: &mut CueSlot,
    mode1: bool,
    a3: bool,
    mix_flag: bool,
    blocker: bool,
    rng: &mut dyn FnMut(u32) -> u32,
    emit: &mut dyn FnMut(u32) -> i32,
) -> u32 {
    let mode_value = if a3 { 49152 } else { 0x3FFF };
    if (752..=990).contains(&node) {
        if slot.count != 0 {
            slot.timer = slot.timer.wrapping_sub(1);
            if slot.timer == 0 {
                emit(slot.symbol as u32);
                slot.timer = slot.reload;
                slot.count -= 1;
            }
        } else if rng(0x1F40) > 0x1EF5 {
            let class_roll = rng(3);
            let class = (class_roll + 17) as u8;
            if class_roll == 2 {
                rng(0);
                slot.count = 1;
            } else {
                slot.count = (rng(5) + 3) as i32;
            }
            slot.reload = ((rng(0) & 0xF) + 16) as u16;
            slot.timer = slot.reload;
            slot.kind = class;
            slot.symbol = ((rng(0) & 0x3F) + 64) as u8;
            slot.fallback = ((rng(0) & 0x3F) + 64) as u8;
            slot.value = if mode1 {
                mode_value
            } else if mix_flag {
                (rng(0) & 0x3FFF) + 49152
            } else {
                (rng(0) & 0x3FFF) + 0x2000
            };
        }
    }
    if !blocker
        && ((node > 223 && node < 317) || (node > 355 && node < 420) || (node > 785 && node < 850))
        && rng(0xC8) > 0xBE
    {
        if !mode1 {
            rng(0);
        }
        let symbol = rng(0) & 0x7F;
        rng(0);
        return emit(symbol) as u32;
    }
    this
}

/// `sub_426390` — four overlapping road-event banks.
pub fn sub_426390_upgrade(
    this: u32,
    node: i32,
    mode1: bool,
    rng: &mut dyn FnMut(u32) -> u32,
    emit: &mut dyn FnMut(u32) -> i32,
) -> u32 {
    if (90..=150).contains(&node) || (190..=220).contains(&node) || (260..=290).contains(&node) {
        if !mode1 {
            rng(0);
        }
        if rng(0x1F40) > 0x1F0E {
            let symbol = rng(0) & 0x7F;
            let raw = rng(0);
            rng((raw % 0x64) + 28);
            emit(symbol);
        }
    }
    if (90..=290).contains(&node) {
        if !mode1 {
            rng(0);
        }
        if rng(0x1F40) > 0x1F0E {
            let symbol = rng(0) & 0x7F;
            rng(0);
            emit(symbol);
        }
    }
    if node <= 0x5A || (350..=425).contains(&node) || (600..=850).contains(&node) {
        if rng(0x1F40) > 0x1EDC {
            let symbol = rng(0) & 0x7F;
            let _duration = rng(0x46) + 28;
            if !mode1 {
                rng(0);
            }
            rng(0);
            emit(symbol);
        }
    }
    if (475..=555).contains(&node) && rng(0x1F40) > 0x1F0E {
        let symbol = rng(0) & 0x7F;
        let _duration = rng(0x50) + 28;
        if !mode1 {
            rng(0);
        }
        rng(0);
        return emit(symbol) as u32;
    }
    this
}

/// `sub_426FE0` — 930..951 bank, several 7850/7875 banks and the 7950 tail.
pub fn sub_426fe0_upgrade(
    this: u32,
    node: i32,
    mode1: bool,
    blocker: bool,
    rng: &mut dyn FnMut(u32) -> u32,
    emit: &mut dyn FnMut(u32) -> i32,
) -> u32 {
    let first_bank = (930..=951).contains(&node) || node < 0x24 || (371..=381).contains(&node);
    if first_bank {
        if rng(0x1F40) > 0x1EAA {
            let symbol = rng(0) & 0x7F;
            let raw = rng(0);
            rng((raw % 0x64) + 28);
            emit(symbol);
        }
    } else {
        let narrow =
            (25..=35).contains(&node) || (601..=605).contains(&node) || (882..=893).contains(&node);
        if narrow {
            if !mode1 {
                rng(0);
            }
            if rng(0x1F40) > 0x1EC3 {
                let symbol = rng(0) & 0x7F;
                emit(symbol);
            }
        } else if (745..=757).contains(&node) {
            if !mode1 {
                rng(0);
            }
            if rng(0x1F40) > 0x1EC3 {
                let symbol = rng(0) & 0x7F;
                let raw = rng(0);
                rng((raw % 0x64) + 28);
                emit(symbol);
            }
        }
    }
    if !blocker && rng(0x1F40) > 0x1F0E {
        let symbol = rng(0) & 0x7F;
        let _duration = rng(0x46) + 28;
        if !mode1 {
            rng(0);
        }
        rng(0);
        return emit(symbol) as u32;
    }
    this
}

/// `sub_426C70` — 49..63 bank, 578..598 bank, wide 7850 banks and 7950 tail.
pub fn sub_426c70_upgrade(
    this: u32,
    node: i32,
    mode1: bool,
    blocker: bool,
    rng: &mut dyn FnMut(u32) -> u32,
    emit: &mut dyn FnMut(u32) -> i32,
) -> u32 {
    if (49..=63).contains(&node) {
        if rng(0x1F40) > 0x1EC3 {
            let symbol = rng(0) & 0x7F;
            let _duration = rng(0x64) + 28;
            if !mode1 {
                rng(0);
            }
            rng(0);
            emit(symbol);
        }
    } else if (578..=598).contains(&node) {
        if !mode1 {
            rng(0);
        }
        if rng(0x1F40) > 0x1EC3 {
            let symbol = rng(0) & 0x7F;
            let raw = rng(0);
            rng((raw % 0x64) + 28);
            emit(symbol);
        }
    } else if (864..=879).contains(&node)
        || node <= 0x0E
        || (387..=406).contains(&node)
        || (763..=766).contains(&node)
        || (778..=782).contains(&node)
    {
        if !mode1 {
            rng(0);
        }
        if rng(0x1F40) > 0x1EAA {
            let symbol = rng(0) & 0x7F;
            let raw = rng(0);
            rng((raw % 0x64) + 28);
            emit(symbol);
        }
    }
    if !blocker && rng(0x1F40) > 0x1F0E {
        let symbol = rng(0) & 0x7F;
        let _duration = rng(0x46) + 28;
        if !mode1 {
            rng(0);
        }
        rng(0);
        return emit(symbol) as u32;
    }
    this
}

/// `sub_425770` — 125..135 (two events), 157..165, 500..510, outer bank and
/// the 2000-wide lap-gated bank 73..148.
pub fn sub_425770_upgrade(
    this: u32,
    node: i32,
    laps: i32,
    mode1: bool,
    a3: bool,
    rng: &mut dyn FnMut(u32) -> u32,
    emit: &mut dyn FnMut(u32) -> i32,
) -> u32 {
    let mode_value = if a3 { 49152 } else { 0x3FFF };
    if (125..=135).contains(&node) && rng(0x1F40) > 0x1EDC {
        let first = rng(0) & 0x7F;
        let _duration = rng(0x50) + 28;
        if !mode1 {
            rng(0);
        }
        emit(first);
        if rng(0x64) > 0x32 {
            let second = rng(0) & 0x7F;
            let _duration = rng(0x50) + 28;
            if !mode1 {
                rng(0);
            }
            emit(second);
        }
    }
    if (157..=165).contains(&node) && rng(0x1F40) > 0x1EDC {
        let symbol = rng(0) & 0x7F;
        let _duration = rng(0x5A) + 28;
        let _value = if mode1 { mode_value } else { rng(0xFFFF) };
        rng(0);
        emit(symbol);
    }
    if (500..=510).contains(&node) {
        if !mode1 {
            rng(0);
        }
        if rng(0x1F40) > 0x1EDC {
            let symbol = rng(0) & 0x7F;
            let raw = rng(0);
            rng((raw % 0x50) + 28);
            emit(symbol);
        }
    }
    if node < 0x24 || (205..=972).contains(&node) {
        if rng(0x1F40) > 0x1EDC {
            let symbol = rng(0) & 0x7F;
            let _duration = rng(0x46) + 28;
            if !mode1 {
                rng(0);
            }
            rng(0);
            emit(symbol);
        }
    }
    if ((73..=75).contains(&node) || (121..=124).contains(&node) || (146..=148).contains(&node))
        && laps <= 5
        && rng(0x7D0) > 0x7C6
    {
        if !mode1 {
            rng(0);
        }
        let symbol = rng(0) & 0x7F;
        let raw = rng(0);
        rng((raw & 0x3F) + 64);
        return emit(symbol) as u32;
    }
    this
}

/// `sub_4252B0` — eight overlapping road banks with 7850/7875/7900/7950 gates.
pub fn sub_4252b0_upgrade(
    this: u32,
    node: i32,
    laps: i32,
    mode1: bool,
    rng: &mut dyn FnMut(u32) -> u32,
    emit: &mut dyn FnMut(u32) -> i32,
) -> u32 {
    if (550..=575).contains(&node) {
        if !mode1 {
            rng(0);
        }
        if rng(0x1F40) > 0x1F0E {
            let symbol = rng(0) & 0x7F;
            let raw = rng(0);
            rng((raw % 0x28) + 35);
            emit(symbol);
        }
    }
    if (30..=50).contains(&node) {
        if !mode1 {
            rng(0);
        }
        if rng(0x1F40) > 0x1F0E {
            let symbol = rng(0) & 0x7F;
            let raw = rng(0);
            rng((raw % 0x5A) + 28);
            emit(symbol);
        }
    }
    if (3..=10).contains(&node) && laps <= 5 {
        if !mode1 {
            rng(0);
        }
        if rng(0x1F40) > 0x1E78 {
            let symbol = rng(0) & 0x7F;
            let raw = rng(0);
            rng((raw % 0x64) + 28);
            emit(symbol);
        }
    }
    if (890..=893).contains(&node) {
        if laps <= 4 {
            if !mode1 {
                rng(0);
            }
            if rng(0x1F40) > 0x1F0E {
                let symbol = rng(0) & 0x7F;
                let raw = rng(0);
                rng((raw % 0x64) + 28);
                emit(symbol);
            }
        }
        if laps >= 9 {
            if !mode1 {
                rng(0);
            }
            if rng(0x1F40) > 0x1F0E {
                let symbol = rng(0) & 0x7F;
                let raw = rng(0);
                rng((raw % 0x64) + 28);
                emit(symbol);
            }
        }
    }
    if (60..=150).contains(&node)
        || (350..=535).contains(&node)
        || (580..=670).contains(&node)
        || (760..=870).contains(&node)
        || (915..=1070).contains(&node)
    {
        if rng(0x1F40) > 0x1EDC {
            let symbol = rng(0) & 0x7F;
            let _duration = rng(0x32) + 28;
            if !mode1 {
                rng(0);
            }
            rng(0);
            return emit(symbol) as u32;
        }
    }
    this
}

/// `sub_425E60` — blocker-free near banks, wide road banks, lap-gated narrow
/// banks and the 2000-wide 19..23 closing bank.
pub fn sub_425e60_upgrade(
    this: u32,
    node: i32,
    laps: i32,
    mode1: bool,
    a3: bool,
    blocker: bool,
    rng: &mut dyn FnMut(u32) -> u32,
    emit: &mut dyn FnMut(u32) -> i32,
) -> u32 {
    let mode_value = if a3 { 49152 } else { 0x3FFF };
    if !blocker
        && ((node > 840 && node < 1020) || (node > 60 && node < 232) || (260..320).contains(&node))
        && rng(0xC8) > 0xC3
    {
        if !mode1 {
            rng(0);
        }
        let window = if (node <= 145 || node >= 156) && (node <= 168 || node >= 194) {
            40
        } else {
            16
        };
        let symbol = rng(0) & 0x7F;
        let raw = rng(0);
        rng((raw % window) + 34);
        emit(symbol);
    }
    if ((1040..=1074).contains(&node) || node <= 0x15) && rng(0x1F40) > 0x1E78 {
        let symbol = rng(0) & 0x7F;
        let _duration = rng(0x64) + 28;
        let _value = if mode1 { mode_value } else { rng(0xFFFF) };
        rng(0);
        emit(symbol);
    }
    if ((630..=805).contains(&node) || (335..=570).contains(&node)) && rng(0x1F40) > 0x1EDC {
        let symbol = rng(0) & 0x7F;
        let _duration = rng(0x46) + 28;
        if !mode1 {
            rng(0);
        }
        rng(0);
        emit(symbol);
    }
    if (613..=618).contains(&node) && laps >= 9 && rng(0xC8) > 0xBE {
        if !mode1 {
            rng(0);
        }
        let symbol = rng(0) & 0x7F;
        let raw = rng(0);
        rng((raw & 0x3F) + 64);
        emit(symbol);
    }
    if (1036..=1042).contains(&node) && laps >= 8 && rng(0xC8) > 0xC3 {
        if !mode1 {
            rng(0);
        }
        let symbol = rng(0) & 0x7F;
        let raw = rng(0);
        rng((raw & 0x3F) + 64);
        emit(symbol);
    }
    if (19..=23).contains(&node) && laps >= 8 && rng(0x7D0) > 0x7CB {
        if !mode1 {
            rng(0);
        }
        let symbol = rng(0) & 0x7F;
        rng(0);
        return emit(symbol) as u32;
    }
    this
}

/// `sub_423830` — 1033..1100 one-off, 7850/7875/7950 banks and 11/12 low bank.
pub fn sub_423830_upgrade(
    this: u32,
    node: i32,
    laps: i32,
    word320: i32,
    field472: i32,
    mode1: bool,
    rng: &mut dyn FnMut(u32) -> u32,
    emit: &mut dyn FnMut(u32) -> i32,
) -> u32 {
    if (node == 166 || node == 167) && field472 == 10 && word320 != 0 {
        emit(64);
    }
    if (1033..=1100).contains(&node) && rng(0xFA0) > 0xF96 {
        if !mode1 {
            rng(0);
        }
        let symbol = (rng(0) & 0x1F) + 64;
        rng(0);
        emit(symbol);
    }
    if node > 200 && node < 315 && rng(0x1388) > 0x1356 {
        if !mode1 {
            rng(0);
        }
        emit(64);
    }
    if ((node > 360 && node < 445) || (node > 853 && node < 950)) && rng(0x1388) > 0x137E {
        if !mode1 {
            rng(0);
        }
        emit(64);
    }
    if (node == 11 || node == 12) && laps <= 4 && rng(0x1388) > 0x1324 {
        let value = rng(0);
        return emit(value % 0x50) as u32;
    }
    this
}

/// `sub_429FF0` — mode/current-dependent local symbol selection.
///
/// In mode 1 the branch uses `(roll % 100) <= 50`; otherwise the current
/// driver (`sub_52B0C0`) selects the 18/28/16..22 family and the final
/// `current == a1` branch may return 28 when the roll exceeds 50 and mode < 1.
pub fn sub_429ff0_upgrade(
    a1: u32,
    mode: i32,
    current: u32,
    rng: &mut dyn FnMut(u32) -> u32,
) -> i32 {
    if mode == 1 {
        if a1 == 1 {
            return if rng(0x64) <= 0x32 { 33 } else { 32 };
        }
        if current == a1 {
            return if rng(0x64) <= 0x32 {
                (a1 + 32) as i32
            } else {
                41
            };
        }
        return (a1 + 32) as i32;
    }
    if current == 2 {
        return if a1 == 1 { 18 } else { 28 };
    }
    let v14 = if a1 < 2 {
        if a1 == 1 {
            rng(3) as i32 + 16
        } else {
            a1 as i32 + 19
        }
    } else if a1 <= 2 {
        (rng(0) & 1) as i32 + 19
    } else if a1 == 3 {
        (rng(0) & 1) as i32 + 21
    } else {
        a1 as i32 + 19
    };
    if current != a1 {
        return v14;
    }
    if rng(0x64) > 0x32 && mode < 1 {
        return 28;
    }
    if a1 < 2 {
        a1 as i32 + 19
    } else if a1 <= 2 {
        19
    } else if a1 == 3 {
        21
    } else {
        a1 as i32 + 19
    }
}

/// Mutable racer fields read by `sub_402400`.
#[derive(Clone, Debug)]
pub struct Sub402400State {
    pub parent_present: bool,
    pub entry_present: bool,
    pub entry_flag: i32,
    pub entry_due: i32,
    pub parent_flag504: u8,
    pub parent_field1672: i32,
    pub parent_field2084: f32,
    pub parent_field1104: u8,
    pub word420: u16,
    pub field128: f32,
    pub flag1732: u8,
    pub cooldown_until: i32,
    pub tick: i32,
    pub threshold_5cbc08: f32,
}

/// `sub_402400` — close/weak-distance decision.
///
/// The early true result needs `entry flag == 2`, either flag504 bit 2 clear
/// or `field1672 == 6`, and `distance < 16.0`.  The cooldown branch writes
/// `entry_flag = 2`, `entry_due = tick + 320` once `tick > cooldown`, while
/// `tick <= cooldown` may pull the cooldown back by two for flag504 bit 2 and
/// `field1104 < 12`.  When the distance/weakness gate fails the 0x40 state
/// bit is cleared and the second return expression is evaluated.
pub fn sub_402400_upgrade(
    state: &mut Sub402400State,
    distance: f64,
    hook_4017a0: &mut dyn FnMut(),
) -> bool {
    if !state.parent_present || !state.entry_present {
        return false;
    }
    if state.entry_flag == 2 {
        let passes = state.parent_flag504 & 4 == 0 || state.parent_field1672 == 6;
        if passes && distance < 16.0 {
            return true;
        }
    }
    let weak =
        distance < 20.0 && f64::from(state.parent_field2084) <= f64::from(state.threshold_5cbc08);
    if !weak || state.word420 != 0 || f64::from(state.field128) <= 0.2 {
        state.flag1732 &= !0x40;
        return state.entry_flag == 2
            && state.parent_field1672 == 6
            && state.tick > state.entry_due;
    }
    if state.flag1732 & 0x40 != 0 {
        if state.tick <= state.cooldown_until {
            if state.parent_flag504 & 4 != 0 && state.parent_field1104 < 12 {
                state.cooldown_until -= 2;
            }
        } else {
            state.entry_flag = 2;
            state.entry_due = state.tick.wrapping_add(320);
            if state.parent_field1672 == 6 {
                return true;
            }
        }
        return false;
    }
    hook_4017a0();
    state.cooldown_until = state.tick.wrapping_add(192);
    state.flag1732 |= 0x40;
    false
}

/// Mutable racer fields read by `sub_4026B0`.
#[derive(Clone, Debug)]
pub struct Sub4026b0State {
    pub parent_present: bool,
    pub mode: i32,
    pub counter: i32,
    pub flag_5cb424: bool,
    pub field2052: f32,
    pub byte2055: u8,
    pub byte1449: u8,
    pub parent_field2080: f32,
    pub parent_field2084: f32,
    pub parent_field128: f32,
    pub parent_word420: u16,
    pub is_5cce48: bool,
    pub is_5cce44: bool,
    pub is_5cce4c: bool,
    pub global_7c4cf0: bool,
    pub a2_nonzero: bool,
    pub sub401630: f32,
}

/// First no-argument sub_40CF60 call site in `sub_4026B0` (`mode == 1`,
/// `flag_5cb424 == 0`) passes `(1, 1)`; the other site (flag set) is a plain
/// call with no arguments.
pub type Sub4026b0Hook = fn(Option<(u32, u32)>);

/// `sub_4026B0` — top-speed approach limiter.
///
/// Recovered float constants: `dbl_59107F = 4.0`, `dbl_591087 = 0.08`,
/// `dbl_59108F = 0.2`, `dbl_591097 = 3.0`, `flt_59109F = 0.1`,
/// `dbl_5910A7 = 5.81139`, `dbl_5910AF = 0.95`; the two immediate stores are
/// `0x41411df1` and `0x3ee2a53c`.  The low byte of the second result word is
/// toggled by bit 0x80 for the 0x7C4CF0 flag and again for field1449 bit 1.
pub fn sub_4026b0_upgrade(
    state: &mut Sub4026b0State,
    hook_40cf60: &mut dyn FnMut(Option<(u32, u32)>),
) {
    if !state.parent_present {
        return;
    }
    if state.mode == 1 {
        if state.flag_5cb424 {
            state.field2052 = (f64::from(state.counter) * 4.0) as f32;
        } else {
            let factor = (f64::from(state.counter) * 0.08 + 1.0) as f32;
            state.field2052 = state.parent_field2080 * factor;
            hook_40cf60(Some((1, 1)));
        }
    } else if f64::from(state.parent_field128) >= 0.2
        || state.parent_word420 != 0
        || state.counter >= 2
    {
        if state.flag_5cb424 {
            state.field2052 = if state.is_5cce48 {
                (f64::from(state.parent_field2084) * 0.2) as f32
            } else {
                f32::from_bits(0x4141_1df1)
            };
            if f64::from(state.parent_field2084) < 3.0 {
                let abs_counter = state.counter.abs();
                if abs_counter < 5 && (state.is_5cce44 || state.is_5cce48 || state.is_5cce4c) {
                    hook_40cf60(None);
                    state.field2052 = f32::from_bits(0x3ee2_a53c);
                }
            }
        } else {
            let v9 = state.sub401630;
            if state.counter > 10 || state.parent_field2084 > v9 {
                state.field2052 = v9;
            } else if !state.a2_nonzero {
                state.field2052 = (f64::from(state.parent_field2084) * 0.95) as f32;
                if state.field2052 > v9 {
                    state.field2052 = v9;
                }
            } else {
                state.field2052 =
                    (f64::from(v9 - state.parent_field2084) * f64::from(state.counter)) as f32;
                state.field2052 *= 0.1;
                let v5 = (f64::from(state.parent_field2084) + 5.81139 + f64::from(state.field2052))
                    as f32;
                state.field2052 = v5;
                if state.field2052 > v9 {
                    state.field2052 = v9;
                }
            }
        }
    } else {
        state.field2052 = (f64::from(state.parent_field2084) * 0.2) as f32;
    }
    if state.global_7c4cf0 {
        state.byte2055 ^= 0x80;
    }
    if state.byte1449 & 2 != 0 {
        state.byte2055 ^= 0x80;
    }
}

/// Mutable racer fields read by `sub_411470` (candidate `a1` plus global
/// `dword_5CCE30`, `dword_5CCE3C`, `dword_5ABC90[8*i]`, `dword_5ABC8C[8*i]`).
#[derive(Clone, Debug)]
pub struct Sub411470State {
    pub candidate_present: bool,
    pub candidate_ptr: u32,
    pub candidate_flag504: u8,
    pub candidate_field152: f32,
    pub candidate_field2080: f32,
    pub candidate_field2084: f32,
    pub racer_field152: f32,
    pub racer_field2080: f32,
    pub racer_field2084: f32,
    pub racer_field2052: f32,
    pub racer_field1680: i32,
    pub racer_field1456: u32,
    pub racer_field536_index: i32,
    pub limit_5cce3c: i32,
    pub class_table: Vec<i32>,
    pub kind_table: Vec<i32>,
}

/// `sub_411470` — velocity approach toward the current HUD/slip candidate.
///
/// `__CHP` is `rint` (ties to even), as confirmed from `sub_546C28`: the two
/// rounded thresholds use `rint((f152_a + f152_b) * 0.21666666666666667)` and
/// `rint((f152_a + f152_b + 2.5) * 0.21666666666666667)`.  The comparison at
/// `0x411581` reuses `edx` from `dword_5CCE3C`, so it is
/// `limit > rounded_threshold` (not an uninitialised register).  Classes
/// 0/1/2 map to distances 32/24/20, classes 3..5 to 12, and the kind table
/// multiplies the weight by 0.75 for kind 1 and 8.0000019 for kind 0.
pub fn sub_411470_upgrade(state: &mut Sub411470State) {
    if !state.candidate_present
        || state.candidate_flag504 & 0x20 != 0
        || (state.racer_field1680 != 0
            && state.racer_field1456 != 0
            && state.racer_field1456 != state.candidate_ptr)
        || ((state.racer_field2080 < 0.0) != (state.candidate_field2080 < 0.0))
    {
        return;
    }
    let v2 = f64::from(state.racer_field152 + state.candidate_field152) * 0.21666666666666667;
    let v4 = (v2.round_ties_even() as i32).max(1);
    if v4 > state.limit_5cce3c {
        return;
    }
    let v18 = state.racer_field2084 - state.candidate_field2084;
    let v5 = f64::from(state.racer_field152 + state.candidate_field152 + 2.5) * 0.21666666666666667;
    let v6 = state.limit_5cce3c;
    let idx = state.racer_field536_index.max(0) as usize;
    let class = state.class_table.get(8 * idx).copied().unwrap_or(0);
    let kind = state.kind_table.get(8 * idx).copied().unwrap_or(0);
    if v6 <= v5.round_ties_even() as i32 {
        if state.candidate_flag504 & 2 != 0 {
            state.racer_field2052 = state.candidate_field2080 * 0.9;
            return;
        }
        if class < 5 {
            state.racer_field2052 = if class < 3 {
                state.candidate_field2080 * 0.9
            } else {
                state.candidate_field2080
            };
            return;
        }
    }
    if v18 <= 0.0 {
        return;
    }
    let base = match class {
        0 => 32.0,
        1 => 24.0,
        2 => 20.0,
        3..=5 => 12.0,
        _ => 20.0,
    };
    let v11 = f64::from(state.limit_5cce3c) * 6.0;
    let v13 = base + f64::from(v18);
    if v11 > v13 {
        return;
    }
    let mut weight = 1.0 - v11 / v13;
    if kind == 1 {
        weight *= 0.75;
    }
    if kind == 0 {
        weight *= 8.0000019;
    }
    let v15 = f64::from(v18) * weight;
    if state.racer_field2052 > 0.0 {
        state.racer_field2052 = (f64::from(state.racer_field2052) - v15) as f32;
    } else {
        state.racer_field2052 = (f64::from(state.racer_field2052) + v15) as f32;
    }
}

/// Input bundle for `sub_4118C0`.
#[derive(Clone, Debug)]
pub struct Sub4118c0Input {
    pub gate_7c4d10: bool,
    pub dd20_zero: bool,
    pub sum_zero: bool,
    pub flag1450_bit0: bool,
    pub slot_index: u32,
    pub lap_global: i32,
    pub last_lap: i32,
    pub measured: f64,
    pub measured_lap: i32,
    pub target: f32,
    pub byte1449: u8,
}

/// `sub_4118C0` — lap-band speed flag (0x80) setter.
///
/// `slot_index` is the racer's `+0xf8` value (the lost `v2`/`ecx` argument in
/// the C listing is this local, loaded with `mov eax,[ebp-0x1c]` before the
/// call in the disassembly).  `v4 = lap_global - last_lap + 1`; the band
/// condition requires either `measured <= target && v4 != 2` or
/// `measured >= target && v4 != 0`, and `measured_lap == lap_global`.
pub fn sub_4118c0_upgrade(
    input: &Sub4118c0Input,
    lookup: &mut dyn FnMut(u32, bool) -> f64,
    convert: &mut dyn FnMut(f64) -> i32,
) -> u8 {
    let v4 = input.lap_global - input.last_lap + 1;
    let mut byte1449 = input.byte1449 & !0x80;
    if input.gate_7c4d10 && input.dd20_zero && input.byte1449 & 2 == 0 && input.sum_zero {
        let measured = lookup(input.slot_index, input.flag1450_bit0);
        if convert(measured) == input.lap_global
            && ((measured <= f64::from(input.target) && v4 != 2)
                || (measured >= f64::from(input.target) && v4 != 0))
        {
            byte1449 |= 0x80;
        }
    }
    byte1449
}

/// State used by `sub_4043A0` (racer `+477` lap-list record, `+369` lane
/// position and the `dword_7C4CF0` reversal flag).
#[derive(Clone, Debug)]
pub struct Sub4043a0State {
    pub entries: Vec<i32>,
    /// First entry value stored at `v16 + 4`.
    pub base: i32,
    pub self_ptr: i32,
    pub dword_7c4cf0: i32,
    pub wrap: i32,
    pub field_369: i32,
    pub flag_1448: u32,
    /// `7 - *(v11 + 68)` and `*(v11 + 72) + 6` for the current road node.
    pub lane_left: i32,
    pub lane_right: i32,
    /// Racer fields passed to `sub_4E9D20`: `[a1 + 0xd4]` and `[a1 + 0x208]`.
    pub field_d4: i32,
    pub field_208: i32,
}

/// Result of `sub_4043A0`: the two words written at `+2` and `+4` and the
/// boolean returned to the caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub4043a0Result {
    pub word2: u16,
    pub word4: u16,
    pub accepted: bool,
}

/// `sub_4043A0` — lap-list neighbour selection and 175..270 lane acceptance.
///
/// The `v2/v3/v4/v6/v7/v8/v9` sign copies in the C listing all evaluate to the
/// same multiplier (`-1` when `dword_7C4CF0 != 0`, else `1`).  For a list with
/// more than one entry the matching index is multiplied by four and wrapped
/// modulo `dword_65A9D0` into the 16-bit word at `+2`; `+4` is always 3.
/// After `sub_404360` succeeds, the disassembly at `0x404589..0x4045d5`
/// shows the real two-argument shape of `sub_4E9D20(eax, edx)`: a mismatching
/// `7C4CF0` first calls it with `([a1+0xd4], 0xfffffe00)` and uses that result
/// as the probe seed, otherwise the seed is `[a1+0xd4]`; the signed probe
/// `sub_4E9D20(seed, [a1+0x208])` is then called a second time for the
/// positive or negated value used by the 175..270 band (three calls on the
/// mismatching path, two on the matching path).
pub fn sub_4043a0_upgrade(
    state: &Sub4043a0State,
    a2: i32,
    hook_404360: &mut dyn FnMut(i32) -> bool,
    hook_4e9d20: &mut dyn FnMut(i32, i32) -> i32,
) -> Sub4043a0Result {
    let v15: i32 = if state.entries.len() <= 1 {
        state.base
    } else if let Some(i) = state.entries.iter().position(|p| *p == state.self_ptr) {
        let dir = if state.dword_7c4cf0 != 0 { -1i64 } else { 1i64 };
        let modulus = i64::from(state.wrap.max(1));
        let raw = i64::from(state.base) + 4 * i as i64 * dir;
        raw.rem_euclid(modulus) as i32
    } else {
        0
    };
    let call_a2 = if state.entries.len() > 1 { 0 } else { a2 };
    if !hook_404360(call_a2) {
        return Sub4043a0Result {
            word2: v15 as u16,
            word4: 3,
            accepted: false,
        };
    }
    let seed = if state.dword_7c4cf0 != (state.flag_1448 & 0x200) as i32 {
        hook_4e9d20(state.field_d4, -0x200)
    } else {
        state.field_d4
    };
    let probe = hook_4e9d20(seed, state.field_208);
    let v10 = if probe > 0 {
        hook_4e9d20(seed, state.field_208)
    } else {
        -hook_4e9d20(seed, state.field_208)
    };
    let accepted = v10 > 175
        && v10 < 270
        && state.lane_left <= state.field_369
        && state.lane_right >= state.field_369;
    Sub4043a0Result {
        word2: v15 as u16,
        word4: 3,
        accepted,
    }
}

/// `sub_4153D0` — mode-dependent sound cue/level roll sequence.
///
/// `mode == 1` uses level 7, everything else 8.  Recovered from the
/// disassembly at `0x41549a..0x4154a3`: the divisor in `ecx` is the constant
/// `100` loaded at `0x415490` (not an uninitialised value), so the second roll
/// is `rng() % 100 > 50` and `sub_413330` receives `(0, 2, 100, 0)`.
pub fn sub_4153d0_upgrade(
    this: u32,
    mode: i32,
    level: i32,
    rng: &mut dyn FnMut(u32) -> u32,
    hook: &mut dyn FnMut(u32, &[i32]) -> i32,
    sub_41d060: &mut dyn FnMut() -> i32,
) -> u32 {
    let v9 = if mode == 1 { 7 } else { 8 };
    let result = hook(0x4132E0, &[0]);
    if result != 0 {
        return result as u32;
    }
    if level + 4 < 14 {
        hook(0x413550, &[0, 0, 0, 5]);
        let v3 = if rng(0x64) <= 0x32 { 6 } else { v9 };
        hook(0x413550, &[0, 0, 0, v3]);
        hook(0x413550, &[0, 0, 0, 77]);
        let v8 = sub_41d060();
        hook(0x413F90, &[0, v8, 0]);
        hook(0x413420, &[101]);
        if rng(0x64) > 0x32 {
            hook(0x413420, &[82]);
        }
        hook(0x413330, &[0, 2, 100, 0]);
    }
    this
}

/// `sub_415E70` — mode-coded sensor cue and two-sided 0x87EE74 guard.
///
/// The mode-0 block writes 79 and mode-1 writes 78; the `mode > 1` path falls
/// straight into the level check with an uninitialised stack value, so the
/// caller supplies that stale `code` explicitly.  The sensor value from
/// `sub_41D060` is sign-extended from its low word, and values in `16..32`
/// have 16 subtracted from that word.  The first-return path returns
/// `level + 3`.
pub fn sub_415e70_upgrade(
    this: u32,
    a2: i32,
    mode: i32,
    code: i32,
    level: i32,
    extra: i32,
    rng: &mut dyn FnMut(u32) -> u32,
    hook: &mut dyn FnMut(u32, &[i32]) -> i32,
    sub_41d060: &mut dyn FnMut() -> i32,
) -> u32 {
    let v12 = match mode {
        0 => 79,
        1 => 78,
        _ => code,
    };
    if level + 3 >= 14 {
        return (level + 3) as u32;
    }
    hook(0x413420, &[v12]);
    if hook(0x4132E0, &[1]) != 0 || rng(0x64) > 0x32 {
        hook(0x413420, &[88]);
    } else {
        let v5 = if rng(0x64) <= 0x32 { 134 } else { 136 };
        hook(0x413A80, &[0, 2, 0, v5, extra]);
    }
    let mut v11 = sub_41d060();
    let signed = v11 as i16 as i32;
    if signed > 15 && signed < 32 {
        v11 = (v11 & !0xFFFF) | ((v11 - 16) & 0xFFFF);
    }
    hook(0x413F90, &[2, v11, a2]);
    hook(0x413330, &[0, 2]);
    if level + 2 >= 14 || hook(0x4132E0, &[0]) != 0 {
        hook(0x413DA0, &[0, 1]);
    } else {
        hook(0x413EF0, &[0]);
        hook(0x413550, &[0, 0, 0, 75]);
        hook(0x413F90, &[0, v11, 0]);
    }
    hook(0x413330, &[0, 0]) as u32
}

/// One MIXERCONTROLA record as consumed by `sub_41F540`/`sub_41F730`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub41f540Control {
    pub control_id: u32,
    pub flags: u32,
    pub multiple_items: u32,
}

/// `MIXERCONTROLDETAILS` fields that the two mixer helpers fill in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sub41f540Details {
    pub control_id: u32,
    pub channels: u32,
    pub multiple_items: u32,
    pub cb_details: u32,
    pub bytes: u32,
    pub ptr: u32,
    pub value: u32,
}

/// Platform boundary for the winmm mixer calls of `sub_41F540`/`sub_41F730`.
/// Each method returns `true` when the corresponding API returned success 0
/// (except `num_devs`/`alloc`, which mirror their return values).
pub trait Sub41f540Host {
    fn num_devs(&mut self) -> u32;
    fn alloc(&mut self, bytes: u32) -> Option<u32>;
    fn free(&mut self, ptr: u32);
    fn get_line_info(&mut self, dev: u32) -> bool;
    fn get_line_controls(&mut self, dev: u32, out: &mut Sub41f540Control) -> bool;
    fn get_control_details(&mut self, dev: u32, detail: &mut Sub41f540Details) -> bool;
    fn set_control_details(&mut self, dev: u32, detail: &mut Sub41f540Details) -> bool;
}

fn sub_41f540_fill_details(control: &Sub41f540Control, bytes: u32, ptr: u32) -> Sub41f540Details {
    let multiple_items = if control.flags & 2 != 0 {
        control.multiple_items
    } else {
        0
    };
    Sub41f540Details {
        control_id: control.control_id,
        channels: 1,
        multiple_items,
        cb_details: 4,
        bytes,
        ptr,
        value: 0,
    }
}

/// `sub_41F540` — enumerate every wave-out mixer (component type 4101,
/// control `0x50030001`) and write `(0xFFFF * a1) / 127` to its 4-byte
/// detail buffer.  Returns the device count on success, or 0 when there are
/// no devices / the 48-byte enumeration allocation fails.
pub fn sub_41f540_upgrade(a1: u32, host: &mut dyn Sub41f540Host) -> u32 {
    let num_devs = host.num_devs();
    if num_devs == 0 || host.alloc(48 * num_devs).is_none() {
        return 0;
    }
    for dev in 0..num_devs {
        if !host.get_line_info(dev) {
            continue;
        }
        let mut control = Sub41f540Control::default();
        if !host.get_line_controls(dev, &mut control) {
            continue;
        }
        let bytes = if control.flags & 2 != 0 {
            4 * control.multiple_items * 1
        } else {
            4
        };
        let ptr = host.alloc(bytes).unwrap_or(0);
        let mut details = sub_41f540_fill_details(&control, bytes, ptr);
        if host.get_control_details(dev, &mut details) {
            details.value = (0xFFFFu32 * a1) / 127;
            host.set_control_details(dev, &mut details);
        }
        if details.ptr != 0 {
            host.free(details.ptr);
        }
    }
    num_devs
}

/// `sub_41F730` — same mixer enumeration, but store back the raw detail read
/// from the device shifted right by 9 (a 0..127 volume value).  `None` means
/// no detail read succeeded, matching the never-assigned local in the retail
/// stack frame.
pub fn sub_41f730_upgrade(host: &mut dyn Sub41f540Host) -> Option<u32> {
    let num_devs = host.num_devs();
    if num_devs == 0 || host.alloc(48 * num_devs).is_none() {
        return None;
    }
    let mut result = None;
    for dev in 0..num_devs {
        if !host.get_line_info(dev) {
            continue;
        }
        let mut control = Sub41f540Control::default();
        if !host.get_line_controls(dev, &mut control) {
            continue;
        }
        let bytes = if control.flags & 2 != 0 {
            4 * control.multiple_items * 1
        } else {
            4
        };
        let ptr = host.alloc(bytes).unwrap_or(0);
        let mut details = sub_41f540_fill_details(&control, bytes, ptr);
        if host.get_control_details(dev, &mut details) {
            result = Some(details.value >> 9);
            host.set_control_details(dev, &mut details);
        }
        if details.ptr != 0 {
            host.free(details.ptr);
        }
    }
    result
}

/// One racer row scanned by `sub_429650`.
#[derive(Clone, Debug)]
pub struct Sub429650Candidate {
    pub ptr: u32,
    pub flag_504: u8,
    pub flag_1448: u8,
    pub alive_4: u8,
    pub distance: i32,
}

/// One stored top-distance record (`ptr`, distance, squared distance, rank).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub429650Entry {
    pub ptr: u32,
    pub distance: i32,
    pub squared: i32,
    pub rank: i32,
}

/// `sub_429650` — pick up to `a2` closest eligible racers within distance 75.
///
/// The filter is `((flag504 & 4) == 0 || (mode_flag > 1 && ptr != current))
/// && (flag1448 & 1) == 0 && alive_4 != 0`.  Distances are inserted into an
/// ascending list of `a2` slots; the output stores distance squared and the
/// slot index.  Empty slots call `sub_42E8A0()` and, when it is non-zero,
/// `sub_42ED40()`.  The function's eax return is the final loop index `a2`.
pub fn sub_429650_upgrade(
    a2: i32,
    candidates: &[Sub429650Candidate],
    current: u32,
    mode_flag: i32,
    distance_hook: &mut dyn FnMut(u32, i32, i32) -> i32,
    sub_42e8a0: &mut dyn FnMut() -> bool,
    sub_42ed40: &mut dyn FnMut(),
) -> (i32, Vec<Option<Sub429650Entry>>) {
    let slots = a2.max(0) as usize;
    let mut best: Vec<(u32, i32)> = vec![(0, 100000); slots];
    for (index, cand) in candidates.iter().enumerate() {
        let eligible = ((cand.flag_504 & 4 == 0) || (mode_flag > 1 && cand.ptr != current))
            && (cand.flag_1448 & 1) == 0
            && cand.alive_4 != 0;
        if !eligible {
            continue;
        }
        let distance = distance_hook(cand.ptr, index as i32, cand.distance);
        if distance < 75 {
            for j in 0..slots {
                if distance < best[j].1 {
                    for k in (j + 1..slots).rev() {
                        best[k] = best[k - 1];
                    }
                    best[j] = (cand.ptr, distance);
                    break;
                }
            }
        }
    }
    let mut out = Vec::with_capacity(slots);
    for (i, (ptr, distance)) in best.iter().enumerate() {
        if *ptr != 0 {
            out.push(Some(Sub429650Entry {
                ptr: *ptr,
                distance: *distance,
                squared: distance * distance,
                rank: i as i32,
            }));
        } else {
            if sub_42e8a0() {
                sub_42ed40();
            }
            out.push(None);
        }
    }
    (if a2 < 0 { 0 } else { a2 }, out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    /// Deterministic replacement for `sub_5474D8`.  Each entry is one raw
    /// 32-bit draw; `next(m)` returns it modulo `m`, or unchanged for `m == 0`.
    struct Rolls {
        values: VecDeque<u32>,
        moduli: Vec<u32>,
    }

    impl Rolls {
        fn new(values: &[u32]) -> Self {
            Self {
                values: values.iter().copied().collect(),
                moduli: Vec::new(),
            }
        }

        fn next(&mut self, modulus: u32) -> u32 {
            let raw = self.values.pop_front().expect("rng draw exhausted");
            self.moduli.push(modulus);
            if modulus == 0 {
                raw
            } else {
                raw % modulus
            }
        }

        fn left(&self) -> usize {
            self.values.len()
        }
    }

    #[test]
    fn retail_align_upgrade36_sub_423630_banks() {
        let mut rolls = Rolls::new(&[7801, 0x7F, 5, 7, 4991, 4981, 8]);
        let mut out = Vec::new();
        let mut emit = |out: &mut Vec<u32>, v: u32| {
            out.push(v);
            0x55
        };
        let r = sub_423630_upgrade(0x1234, 300, 0, true, &mut |m| rolls.next(m), &mut |v| {
            emit(&mut out, v)
        });
        assert_eq!(r, 0x1234);
        assert_eq!(out, vec![0x7F]);
        let r = sub_423630_upgrade(0x1234, 80, 0, true, &mut |m| rolls.next(m), &mut |v| {
            emit(&mut out, v)
        });
        assert_eq!(r, 0x1234);
        let r = sub_423630_upgrade(0x1234, 937, 11, true, &mut |m| rolls.next(m), &mut |v| {
            emit(&mut out, v)
        });
        assert_eq!(r, 0x55);
        assert_eq!(out, vec![0x7F, 64, 64]);
        assert_eq!(rolls.left(), 0);
        let mut rolls = Rolls::new(&[7800]);
        let mut none = Vec::new();
        let r = sub_423630_upgrade(0xABCD, 300, 0, true, &mut |m| rolls.next(m), &mut |v| {
            none.push(v);
            0
        });
        assert_eq!(r, 0xABCD);
        assert!(none.is_empty());
        assert_eq!(rolls.left(), 0);
    }

    #[test]
    fn retail_align_upgrade36_sub_423af0_slot_and_emission() {
        let mut slot = CueSlot::default();
        let mut rolls = Rolls::new(&[7901, 0, 0x41, 5]);
        let mut out = Vec::new();
        let r = sub_423af0_upgrade(
            0x10,
            0x20,
            1000,
            &mut slot,
            true,
            true,
            &mut |m| rolls.next(m),
            &mut |v| {
                out.push(v);
                0x77
            },
        );
        assert_eq!(r, 0x77);
        assert_eq!(out, vec![65]);
        assert_eq!(slot.count, 0);

        let mut active = CueSlot {
            count: 1,
            timer: 1,
            reload: 3,
            symbol: 120,
            ..Default::default()
        };
        let mut rolls = Rolls::new(&[7900]);
        let mut out = Vec::new();
        let r = sub_423af0_upgrade(
            0x10,
            0x20,
            1000,
            &mut active,
            true,
            true,
            &mut |m| rolls.next(m),
            &mut |v| {
                out.push(v);
                0
            },
        );
        assert_eq!(r, 0x10);
        assert_eq!(out, vec![120]);
        assert_eq!(active.timer, 3);
        assert_eq!(active.symbol, 124);
        assert_eq!(active.count, 0);
        assert!(rolls.values.is_empty());

        let mut alloc = CueSlot::default();
        let mut rolls = Rolls::new(&[7901, 3, 0, 5, 0x10, 0x10]);
        let mut out = Vec::new();
        let r = sub_423af0_upgrade(
            0x10,
            0x9999,
            1000,
            &mut alloc,
            true,
            true,
            &mut |m| rolls.next(m),
            &mut |v| {
                out.push(v);
                0
            },
        );
        assert_eq!(r, 0x9999);
        assert_eq!(alloc.count, 1);
        assert_eq!(alloc.reload, 37);
        assert_eq!(alloc.timer, 37);
        assert_eq!(alloc.kind, 14);
        assert_eq!(alloc.value, 49152);
        assert_eq!(alloc.symbol, 80);
        assert_eq!(alloc.fallback, 74);
        assert!(out.is_empty());
    }

    #[test]
    fn retail_align_upgrade36_sub_424b40_two_rolls_and_outer_bank() {
        let mut rolls = Rolls::new(&[7976, 0x11, 4, 7901, 0x21, 4, 7701, 5, 9, 7981, 8]);
        let mut out = Vec::new();
        let mut emit = |out: &mut Vec<u32>, v: u32| {
            out.push(v);
            0x55
        };
        let r = sub_424b40_upgrade(0x11, 1000, true, &mut |m| rolls.next(m), &mut |v| {
            emit(&mut out, v)
        });
        assert_eq!(r, 0x11);
        assert_eq!(out, vec![17, 65]);
        let r = sub_424b40_upgrade(0x11, 50, true, &mut |m| rolls.next(m), &mut |v| {
            emit(&mut out, v)
        });
        assert_eq!(r, 0x55);
        assert_eq!(out, vec![17, 65, 69, 64]);
        assert_eq!(rolls.left(), 0);
    }

    #[test]
    fn retail_align_upgrade36_sub_4266b0_local_and_middle_banks() {
        let mut rolls = Rolls::new(&[7971, 0x22, 6, 0x1234, 9, 4]);
        let mut out = Vec::new();
        let mut emit = |v: u32| {
            out.push(v);
            0x55
        };
        let r = sub_4266b0_upgrade(
            0x12,
            25,
            2,
            1,
            false,
            false,
            false,
            &mut |m| rolls.next(m),
            &mut emit,
        );
        assert_eq!(r, 0x55);
        assert_eq!(out, vec![64, 34]);
        assert!(rolls.values.is_empty());

        let mut rolls = Rolls::new(&[7971]);
        let mut out = Vec::new();
        let r = sub_4266b0_upgrade(
            0x12,
            130,
            0,
            0,
            true,
            true,
            true,
            &mut |m| rolls.next(m),
            &mut |v| {
                out.push(v);
                0
            },
        );
        assert_eq!(r, 0x12);
        assert!(out.is_empty());
        assert_eq!(rolls.left(), 0);
    }

    #[test]
    fn retail_align_upgrade36_sub_425b60_narrow_lap_banks() {
        let mut rolls = Rolls::new(&[7901, 5, 10, 11, 1991, 7, 12, 1991, 0xFF, 13]);
        let mut out = Vec::new();
        let mut emit = |v: u32| {
            out.push(v);
            0x55
        };
        let r = sub_425b60_upgrade(1, 520, 0, true, &mut |m| rolls.next(m), &mut emit);
        assert_eq!(r, 1);
        let r = sub_425b60_upgrade(1, 690, 5, true, &mut |m| rolls.next(m), &mut emit);
        assert_eq!(r, 1);
        let r = sub_425b60_upgrade(1, 646, 8, true, &mut |m| rolls.next(m), &mut emit);
        assert_eq!(r, 0x55);
        assert_eq!(out, vec![5, 7, 127]);
        assert!(rolls.values.is_empty());
    }

    #[test]
    fn retail_align_upgrade36_sub_426960_three_gate_groups() {
        let mut rolls = Rolls::new(&[7851, 5, 7, 11, 7951, 9, 8, 12, 7876, 0x11, 6, 0, 7950]);
        let mut out = Vec::new();
        let mut emit = |out: &mut Vec<u32>, v: u32| {
            out.push(v);
            0x99
        };
        let r = sub_426960_upgrade(0x42, 820, true, false, &mut |m| rolls.next(m), &mut |v| {
            emit(&mut out, v)
        });
        assert_eq!(r, 0x99);
        assert_eq!(out, vec![5, 9]);
        let r = sub_426960_upgrade(0x42, 290, true, false, &mut |m| rolls.next(m), &mut |v| {
            emit(&mut out, v)
        });
        assert_eq!(r, 0x42);
        assert_eq!(out, vec![5, 9, 17]);
        assert!(rolls.values.is_empty());
    }

    #[test]
    fn retail_align_upgrade36_sub_424750_slot_and_ambient() {
        let mut slot = CueSlot::default();
        let mut rolls = Rolls::new(&[7926, 2, 3, 5, 0x41, 0x43, 191, 0x0F, 4]);
        let mut out = Vec::new();
        let r = sub_424750_upgrade(
            0x30,
            0x40,
            800,
            &mut slot,
            true,
            true,
            false,
            false,
            &mut |m| rolls.next(m),
            &mut |v| {
                out.push(v);
                0x66
            },
        );
        assert_eq!(r, 0x66);
        assert_eq!(slot.count, 1);
        assert_eq!(slot.reload, 21);
        assert_eq!(slot.timer, 21);
        assert_eq!(slot.kind, 19);
        assert_eq!(slot.symbol, 65);
        assert_eq!(slot.fallback, 67);
        assert_eq!(slot.value, 49152);
        assert_eq!(out, vec![15]);
        assert_eq!(rolls.left(), 0);

        let mut active = CueSlot {
            count: 1,
            timer: 1,
            reload: 5,
            symbol: 70,
            ..Default::default()
        };
        let mut rolls = Rolls::new(&[190]);
        let mut out = Vec::new();
        let r = sub_424750_upgrade(
            0x30,
            0x40,
            800,
            &mut active,
            true,
            false,
            false,
            false,
            &mut |m| rolls.next(m),
            &mut |v| {
                out.push(v);
                0
            },
        );
        assert_eq!(r, 0x30);
        assert_eq!(out, vec![70]);
        assert_eq!(active.timer, 5);
        assert_eq!(active.count, 0);
        assert!(rolls.values.is_empty());
    }

    #[test]
    fn retail_align_upgrade36_sub_426390_four_banks() {
        let mut rolls = Rolls::new(&[7951, 2, 4, 0, 7951, 3, 0, 7901, 4, 6, 0, 7951, 6, 8, 9]);
        let mut out = Vec::new();
        let mut emit = |v: u32| {
            out.push(v);
            0x77
        };
        let r = sub_426390_upgrade(0x1, 100, true, &mut |m| rolls.next(m), &mut emit);
        assert_eq!(r, 0x1);
        let r = sub_426390_upgrade(0x1, 50, true, &mut |m| rolls.next(m), &mut emit);
        assert_eq!(r, 0x1);
        let r = sub_426390_upgrade(0x1, 500, true, &mut |m| rolls.next(m), &mut emit);
        assert_eq!(r, 0x77);
        assert_eq!(out, vec![2, 3, 4, 6]);
        assert!(rolls.values.is_empty());
    }

    #[test]
    fn retail_align_upgrade36_sub_426fe0_first_narrow_and_tail() {
        let mut rolls = Rolls::new(&[7851, 5, 9, 0, 7951, 6, 2, 0]);
        let mut out = Vec::new();
        let mut emit = |out: &mut Vec<u32>, v: u32| {
            out.push(v);
            0x88
        };
        let r = sub_426fe0_upgrade(0x2, 940, true, false, &mut |m| rolls.next(m), &mut |v| {
            emit(&mut out, v)
        });
        assert_eq!(r, 0x88);
        assert_eq!(out, vec![5, 6]);
        assert!(rolls.values.is_empty());

        let mut rolls = Rolls::new(&[7876, 7, 7950]);
        let r = sub_426fe0_upgrade(0x2, 602, true, false, &mut |m| rolls.next(m), &mut |v| {
            emit(&mut out, v)
        });
        assert_eq!(r, 0x2);
        assert_eq!(out, vec![5, 6, 7]);
        assert!(rolls.values.is_empty());

        let mut rolls = Rolls::new(&[7951, 12, 4, 0]);
        let r = sub_426fe0_upgrade(0x2, 40, true, false, &mut |m| rolls.next(m), &mut |v| {
            emit(&mut out, v)
        });
        assert_eq!(r, 0x88);
        assert_eq!(out, vec![5, 6, 7, 12]);
        assert!(rolls.values.is_empty());
    }

    #[test]
    fn retail_align_upgrade36_sub_426c70_banks() {
        let mut rolls = Rolls::new(&[7876, 8, 2, 0, 7951, 9, 3, 0]);
        let mut out = Vec::new();
        let mut emit = |out: &mut Vec<u32>, v: u32| {
            out.push(v);
            0x66
        };
        let r = sub_426c70_upgrade(0x3, 55, true, false, &mut |m| rolls.next(m), &mut |v| {
            emit(&mut out, v)
        });
        assert_eq!(r, 0x66);
        assert_eq!(out, vec![8, 9]);
        assert!(rolls.values.is_empty());

        let mut rolls = Rolls::new(&[7876, 0x11, 5, 0, 7951, 9, 3, 0]);
        let r = sub_426c70_upgrade(0x3, 580, true, false, &mut |m| rolls.next(m), &mut |v| {
            emit(&mut out, v)
        });
        assert_eq!(r, 0x66);
        assert_eq!(out, vec![8, 9, 17, 9]);
        assert!(rolls.values.is_empty());
    }

    #[test]
    fn retail_align_upgrade36_sub_425770_two_event_bank_and_lap_bank() {
        let mut rolls = Rolls::new(&[7901, 10, 4, 51, 11, 4, 7901, 12, 5, 6, 1991, 13, 5, 69]);
        let mut out = Vec::new();
        let mut emit = |v: u32| {
            out.push(v);
            0x55
        };
        let r = sub_425770_upgrade(4, 130, 0, true, true, &mut |m| rolls.next(m), &mut emit);
        assert_eq!(r, 4);
        let r = sub_425770_upgrade(4, 30, 0, true, true, &mut |m| rolls.next(m), &mut emit);
        assert_eq!(r, 4);
        let r = sub_425770_upgrade(4, 74, 4, true, true, &mut |m| rolls.next(m), &mut emit);
        assert_eq!(r, 0x55);
        assert_eq!(out, vec![10, 11, 12, 13]);
        assert!(rolls.values.is_empty());
    }

    #[test]
    fn retail_align_upgrade36_sub_4252b0_raw_derived_modulus() {
        let mut rolls = Rolls::new(&[
            7951, 2, 7, 0, 7951, 3, 100, 0, 7851, 4, 6, 0, 7951, 5, 8, 0, 7951, 6, 9, 0, 7901, 7,
            11, 5,
        ]);
        let mut out = Vec::new();
        let mut emit = |v: u32| {
            out.push(v);
            0x33
        };
        let r = sub_4252b0_upgrade(9, 560, 0, true, &mut |m| rolls.next(m), &mut emit);
        assert_eq!(r, 9);
        let r = sub_4252b0_upgrade(9, 40, 0, true, &mut |m| rolls.next(m), &mut emit);
        assert_eq!(r, 9);
        let r = sub_4252b0_upgrade(9, 5, 3, true, &mut |m| rolls.next(m), &mut emit);
        assert_eq!(r, 9);
        let r = sub_4252b0_upgrade(9, 891, 4, true, &mut |m| rolls.next(m), &mut emit);
        assert_eq!(r, 9);
        let r = sub_4252b0_upgrade(9, 891, 9, true, &mut |m| rolls.next(m), &mut emit);
        assert_eq!(r, 9);
        let r = sub_4252b0_upgrade(9, 100, 0, true, &mut |m| rolls.next(m), &mut emit);
        assert_eq!(r, 0x33);
        assert_eq!(out, vec![2, 3, 4, 5, 6, 7]);
        assert!(rolls.values.is_empty());
    }

    #[test]
    fn retail_align_upgrade36_sub_425e60_blocker_windows_and_tail() {
        let mut rolls = Rolls::new(&[
            196, 5, 7, 0, 7851, 6, 0, 0, 7901, 7, 0, 0, 191, 8, 0, 0, 1996, 1996, 9, 0,
        ]);
        let mut out = Vec::new();
        let mut emit = |v: u32| {
            out.push(v);
            0x77
        };
        let r = sub_425e60_upgrade(
            8,
            200,
            0,
            true,
            true,
            false,
            &mut |m| rolls.next(m),
            &mut emit,
        );
        assert_eq!(r, 8);
        let r = sub_425e60_upgrade(
            8,
            1050,
            0,
            true,
            true,
            false,
            &mut |m| rolls.next(m),
            &mut emit,
        );
        assert_eq!(r, 8);
        let r = sub_425e60_upgrade(
            8,
            700,
            0,
            true,
            true,
            false,
            &mut |m| rolls.next(m),
            &mut emit,
        );
        assert_eq!(r, 8);
        let r = sub_425e60_upgrade(
            8,
            615,
            9,
            true,
            true,
            false,
            &mut |m| rolls.next(m),
            &mut emit,
        );
        assert_eq!(r, 8);
        let r = sub_425e60_upgrade(
            8,
            20,
            8,
            true,
            true,
            false,
            &mut |m| rolls.next(m),
            &mut emit,
        );
        assert_eq!(r, 0x77);
        assert_eq!(out, vec![5, 6, 7, 8, 9]);
        assert!(rolls.values.is_empty());
    }

    #[test]
    fn retail_align_upgrade36_sub_423830_one_off_and_low_bank() {
        let mut rolls = Rolls::new(&[3991, 0x12, 3, 4951, 4991, 4901, 85]);
        let mut out = Vec::new();
        let mut emit = |v: u32| {
            out.push(v);
            0x44
        };
        let r = sub_423830_upgrade(1, 1040, 0, 0, 0, true, &mut |m| rolls.next(m), &mut emit);
        assert_eq!(r, 1);
        let r = sub_423830_upgrade(1, 166, 0, 1, 10, true, &mut |m| rolls.next(m), &mut emit);
        assert_eq!(r, 1);
        let r = sub_423830_upgrade(1, 250, 0, 0, 0, true, &mut |m| rolls.next(m), &mut emit);
        assert_eq!(r, 1);
        let r = sub_423830_upgrade(1, 400, 0, 0, 0, true, &mut |m| rolls.next(m), &mut emit);
        assert_eq!(r, 1);
        let r = sub_423830_upgrade(1, 11, 4, 0, 0, true, &mut |m| rolls.next(m), &mut emit);
        assert_eq!(r, 0x44);
        assert_eq!(out, vec![82, 64, 64, 64, 5]);
        assert!(rolls.values.is_empty());
    }

    #[test]
    fn retail_align_upgrade36_sub_429ff0_mode_current_matrix() {
        let mut rolls = Rolls::new(&[50, 51, 10, 60]);
        assert_eq!(sub_429ff0_upgrade(1, 1, 0, &mut |m| rolls.next(m)), 33);
        assert_eq!(sub_429ff0_upgrade(1, 1, 0, &mut |m| rolls.next(m)), 32);
        assert_eq!(sub_429ff0_upgrade(2, 1, 2, &mut |m| rolls.next(m)), 34);
        assert_eq!(sub_429ff0_upgrade(2, 1, 2, &mut |m| rolls.next(m)), 41);
        assert_eq!(sub_429ff0_upgrade(3, 1, 7, &mut |m| rolls.next(m)), 35);
        let mut rolls = Rolls::new(&[]);
        assert_eq!(sub_429ff0_upgrade(1, 0, 2, &mut |m| rolls.next(m)), 18);
        assert_eq!(sub_429ff0_upgrade(3, 0, 2, &mut |m| rolls.next(m)), 28);
        let mut rolls = Rolls::new(&[5, 60, 5, 10]);
        assert_eq!(sub_429ff0_upgrade(1, 0, 1, &mut |m| rolls.next(m)), 28);
        assert_eq!(sub_429ff0_upgrade(1, 0, 1, &mut |m| rolls.next(m)), 20);
        assert_eq!(sub_429ff0_upgrade(2, 0, 2, &mut |m| rolls.next(m)), 28);
        let mut rolls = Rolls::new(&[3]);
        assert_eq!(sub_429ff0_upgrade(2, 0, 7, &mut |m| rolls.next(m)), 20);
        let mut rolls = Rolls::new(&[4, 10]);
        assert_eq!(sub_429ff0_upgrade(3, 0, 3, &mut |m| rolls.next(m)), 21);
        let mut rolls = Rolls::new(&[60]);
        assert_eq!(sub_429ff0_upgrade(4, 0, 4, &mut |m| rolls.next(m)), 28);
        let mut rolls = Rolls::new(&[4]);
        assert_eq!(sub_429ff0_upgrade(1, 0, 5, &mut |m| rolls.next(m)), 17);
        assert_eq!(sub_429ff0_upgrade(0, 0, 5, &mut |m| rolls.next(m)), 19);
    }

    fn fresh_402400() -> Sub402400State {
        Sub402400State {
            parent_present: true,
            entry_present: true,
            entry_flag: 0,
            entry_due: 0,
            parent_flag504: 0,
            parent_field1672: 0,
            parent_field2084: 0.0,
            parent_field1104: 0,
            word420: 0,
            field128: 1.0,
            flag1732: 0,
            cooldown_until: 0,
            tick: 1000,
            threshold_5cbc08: 11.17575,
        }
    }

    #[test]
    fn retail_align_upgrade36_sub_402400_gate_cooldown_and_weak_return() {
        let mut s = fresh_402400();
        s.parent_present = false;
        let mut hooks = 0;
        assert!(!sub_402400_upgrade(&mut s, 1.0, &mut || hooks += 1));
        assert_eq!(hooks, 0);

        let mut s = fresh_402400();
        s.entry_flag = 2;
        s.parent_flag504 = 0;
        assert!(sub_402400_upgrade(&mut s, 15.9, &mut || hooks += 1));

        let mut s = fresh_402400();
        s.entry_flag = 2;
        s.parent_flag504 = 4;
        s.parent_field1672 = 5;
        s.parent_field2084 = 100.0;
        assert!(!sub_402400_upgrade(&mut s, 10.0, &mut || hooks += 1));
        assert_eq!(s.flag1732 & 0x40, 0);

        let mut s = fresh_402400();
        s.parent_field2084 = 5.0;
        s.tick = 100;
        assert!(!sub_402400_upgrade(&mut s, 10.0, &mut || hooks += 1));
        assert_eq!(hooks, 1);
        assert_eq!(s.cooldown_until, 292);
        assert_eq!(s.flag1732 & 0x40, 0x40);
        s.tick = 50;
        s.cooldown_until = 50;
        s.parent_flag504 = 4;
        s.parent_field1104 = 11;
        assert!(!sub_402400_upgrade(&mut s, 10.0, &mut || hooks += 1));
        assert_eq!(s.cooldown_until, 48);
        s.tick = 49;
        s.parent_field1672 = 5;
        assert!(!sub_402400_upgrade(&mut s, 10.0, &mut || hooks += 1));
        assert_eq!(s.entry_flag, 2);
        assert_eq!(s.entry_due, 369);
        s.entry_flag = 0;
        s.entry_due = 0;
        s.tick = 60;
        s.parent_field1672 = 6;
        assert!(sub_402400_upgrade(&mut s, 10.0, &mut || hooks += 1));

        let mut s = fresh_402400();
        s.entry_flag = 2;
        s.parent_field1672 = 6;
        s.entry_due = 500;
        s.tick = 601;
        s.flag1732 = 0x40;
        assert!(sub_402400_upgrade(&mut s, 25.0, &mut || hooks += 1));
        assert_eq!(s.flag1732 & 0x40, 0);
    }

    #[test]
    fn retail_align_upgrade36_sub_4026b0_speed_limiter() {
        let mut hooks = Vec::new();
        let mut s = Sub4026b0State {
            parent_present: true,
            mode: 1,
            counter: 10,
            flag_5cb424: false,
            field2052: 0.0,
            byte2055: 0,
            byte1449: 0,
            parent_field2080: 2.0,
            parent_field2084: 4.0,
            parent_field128: 1.0,
            parent_word420: 0,
            is_5cce48: false,
            is_5cce44: false,
            is_5cce4c: false,
            global_7c4cf0: false,
            a2_nonzero: false,
            sub401630: 5.0,
        };
        sub_4026b0_upgrade(&mut s, &mut |h| hooks.push(h));
        assert!((s.field2052 - 3.6).abs() < 1e-5);
        assert_eq!(hooks, vec![Some((1, 1))]);
        s.mode = 1;
        s.flag_5cb424 = true;
        sub_4026b0_upgrade(&mut s, &mut |h| hooks.push(h));
        assert_eq!(s.field2052, 40.0);
        assert_eq!(hooks.len(), 1);

        s.mode = 0;
        s.flag_5cb424 = false;
        s.counter = 1;
        s.parent_field2084 = 2.0;
        s.sub401630 = 5.0;
        sub_4026b0_upgrade(&mut s, &mut |h| hooks.push(h));
        assert!((s.field2052 - 1.9).abs() < 1e-5);
        s.a2_nonzero = true;
        sub_4026b0_upgrade(&mut s, &mut |h| hooks.push(h));
        assert_eq!(s.field2052, 5.0);
        s.counter = 11;
        s.a2_nonzero = false;
        s.sub401630 = 4.0;
        sub_4026b0_upgrade(&mut s, &mut |h| hooks.push(h));
        assert_eq!(s.field2052, 4.0);

        s.counter = 2;
        s.flag_5cb424 = true;
        s.is_5cce48 = true;
        s.is_5cce44 = true;
        s.parent_field2084 = 2.0;
        sub_4026b0_upgrade(&mut s, &mut |h| hooks.push(h));
        assert_eq!(hooks.last(), Some(&None));
        assert_eq!(s.field2052.to_bits(), 0x3ee2_a53c);
        s.is_5cce48 = false;
        s.counter = 1;
        s.parent_field2084 = 4.0;
        sub_4026b0_upgrade(&mut s, &mut |h| hooks.push(h));
        assert_eq!(s.field2052.to_bits(), 0x4141_1df1);

        s.flag_5cb424 = false;
        s.parent_field128 = 0.1;
        s.parent_word420 = 0;
        s.counter = 1;
        s.parent_field2084 = 2.0;
        sub_4026b0_upgrade(&mut s, &mut |h| hooks.push(h));
        assert!((s.field2052 - 0.4).abs() < 1e-6);
        s.byte2055 = 0;
        s.global_7c4cf0 = true;
        s.byte1449 = 2;
        s.parent_present = false;
        sub_4026b0_upgrade(&mut s, &mut |h| hooks.push(h));
        assert_eq!(s.byte2055, 0);
        s.parent_present = true;
        sub_4026b0_upgrade(&mut s, &mut |h| hooks.push(h));
        assert_eq!(s.byte2055, 0);
        s.byte1449 = 0;
        sub_4026b0_upgrade(&mut s, &mut |h| hooks.push(h));
        assert_eq!(s.byte2055, 0x80);
    }

    fn fresh_411470() -> Sub411470State {
        Sub411470State {
            candidate_present: true,
            candidate_ptr: 0xAAA,
            candidate_flag504: 0,
            candidate_field152: 2.0,
            candidate_field2080: 10.0,
            candidate_field2084: 3.0,
            racer_field152: 2.0,
            racer_field2080: 10.0,
            racer_field2084: 5.0,
            racer_field2052: 1.0,
            racer_field1680: 0,
            racer_field1456: 0,
            racer_field536_index: 0,
            limit_5cce3c: 1,
            class_table: vec![4],
            kind_table: vec![0],
        }
    }

    #[test]
    fn retail_align_upgrade36_sub_411470_weight_and_candidate_branches() {
        let mut s = fresh_411470();
        s.candidate_flag504 = 0x20;
        sub_411470_upgrade(&mut s);
        assert_eq!(s.racer_field2052, 1.0);
        let mut s = fresh_411470();
        s.racer_field1680 = 1;
        s.racer_field1456 = 0x111;
        sub_411470_upgrade(&mut s);
        assert_eq!(s.racer_field2052, 1.0);
        let mut s = fresh_411470();
        s.racer_field2080 = -1.0;
        sub_411470_upgrade(&mut s);
        assert_eq!(s.racer_field2052, 1.0);

        let mut s = fresh_411470();
        s.class_table = vec![4];
        sub_411470_upgrade(&mut s);
        assert!((s.racer_field2052 - 10.0).abs() < 1e-6);
        let mut s = fresh_411470();
        s.class_table = vec![1];
        sub_411470_upgrade(&mut s);
        assert!((s.racer_field2052 - 9.0).abs() < 1e-6);
        let mut s = fresh_411470();
        s.class_table = vec![4];
        s.candidate_flag504 = 2;
        sub_411470_upgrade(&mut s);
        assert!((s.racer_field2052 - 9.0).abs() < 1e-6);

        let mut s = fresh_411470();
        s.class_table = vec![1];
        s.kind_table = vec![1];
        s.limit_5cce3c = 3;
        s.racer_field2052 = 1.0;
        sub_411470_upgrade(&mut s);
        let expected = 1.0 - 2.0 * ((1.0 - 18.0 / 26.0) * 0.75);
        assert!(
            (s.racer_field2052 - expected as f32).abs() < 1e-5,
            "{} vs {}",
            s.racer_field2052,
            expected
        );

        let mut s = fresh_411470();
        s.class_table = vec![0];
        s.limit_5cce3c = 3;
        s.racer_field152 = 2.5;
        s.candidate_field152 = 2.5;
        s.racer_field2052 = 10.0;
        sub_411470_upgrade(&mut s);
        let expected = 10.0 - 2.0 * ((1.0 - 18.0 / 34.0) * 8.0000019);
        assert!(
            (s.racer_field2052 - expected as f32).abs() < 1e-4,
            "{} vs {}",
            s.racer_field2052,
            expected
        );

        let mut s = fresh_411470();
        s.class_table = vec![5];
        s.limit_5cce3c = 20;
        sub_411470_upgrade(&mut s);
        assert_eq!(s.racer_field2052, 1.0);

        let mut s = fresh_411470();
        s.limit_5cce3c = 0;
        sub_411470_upgrade(&mut s);
        assert_eq!(s.racer_field2052, 1.0);
    }

    fn fresh_4118c0() -> Sub4118c0Input {
        Sub4118c0Input {
            gate_7c4d10: true,
            dd20_zero: true,
            sum_zero: true,
            flag1450_bit0: false,
            slot_index: 3,
            lap_global: 6,
            last_lap: 1,
            measured: 5.0,
            measured_lap: 6,
            target: 5.0,
            byte1449: 0,
        }
    }

    #[test]
    fn retail_align_upgrade36_sub_4118c0_lap_band() {
        let mut lookups = Vec::new();
        let mut input = fresh_4118c0();
        let out = sub_4118c0_upgrade(
            &input,
            &mut |slot, flag| {
                lookups.push((slot, flag));
                5.0
            },
            &mut |_| 6,
        );
        assert_eq!(out, 0x80);
        assert_eq!(lookups, vec![(3, false)]);

        input.flag1450_bit0 = true;
        let mut lookups = Vec::new();
        assert_eq!(
            sub_4118c0_upgrade(
                &input,
                &mut |s, f| {
                    lookups.push((s, f));
                    5.0
                },
                &mut |_| 6
            ),
            0x80
        );
        assert_eq!(lookups, vec![(3, true)]);

        input.last_lap = 5;
        assert_eq!(sub_4118c0_upgrade(&input, &mut |_, _| 4.0, &mut |_| 6), 0);
        input.last_lap = 1;
        input.byte1449 = 0xC0;
        input.gate_7c4d10 = false;
        assert_eq!(
            sub_4118c0_upgrade(&input, &mut |_, _| 5.0, &mut |_| 6),
            0x40
        );
        input.gate_7c4d10 = true;
        input.byte1449 = 0x82;
        assert_eq!(
            sub_4118c0_upgrade(&input, &mut |_, _| 5.0, &mut |_| 6),
            0x02
        );
        input.byte1449 = 0;
        assert_eq!(sub_4118c0_upgrade(&input, &mut |_, _| 5.0, &mut |_| 5), 0);
        input.dd20_zero = false;
        assert_eq!(sub_4118c0_upgrade(&input, &mut |_, _| 5.0, &mut |_| 6), 0);
    }

    #[test]
    fn retail_align_upgrade36_sub_4153d0_mode_and_roll_sequence() {
        let mut rolls = Rolls::new(&[51, 51]);
        let mut calls: Vec<(u32, Vec<i32>)> = Vec::new();
        let mut hook = |t: u32, args: &[i32]| {
            calls.push((t, args.to_vec()));
            0
        };
        let r = sub_4153d0_upgrade(0x1234, 0, 5, &mut |m| rolls.next(m), &mut hook, &mut || {
            0x1234
        });
        assert_eq!(r, 0x1234);
        assert_eq!(
            calls,
            vec![
                (0x4132e0, vec![0]),
                (0x413550, vec![0, 0, 0, 5]),
                (0x413550, vec![0, 0, 0, 8]),
                (0x413550, vec![0, 0, 0, 77]),
                (0x413f90, vec![0, 0x1234, 0]),
                (0x413420, vec![101]),
                (0x413420, vec![82]),
                (0x413330, vec![0, 2, 100, 0]),
            ]
        );
        let mut rolls = Rolls::new(&[50, 50]);
        let mut calls: Vec<(u32, Vec<i32>)> = Vec::new();
        let mut hook = |t: u32, args: &[i32]| {
            calls.push((t, args.to_vec()));
            0
        };
        sub_4153d0_upgrade(1, 1, 5, &mut |m| rolls.next(m), &mut hook, &mut || 0);
        assert!(calls.contains(&(0x413550, vec![0, 0, 0, 6])));
        assert!(!calls.contains(&(0x413420, vec![82])));
        assert_eq!(calls.iter().filter(|c| c.0 == 0x413550).count(), 3);
        let mut rolls = Rolls::new(&[51, 51]);
        let mut calls = Vec::new();
        let mut hook = |t: u32, args: &[i32]| {
            calls.push((t, args.to_vec()));
            0
        };
        sub_4153d0_upgrade(1, 1, 5, &mut |m| rolls.next(m), &mut hook, &mut || 0);
        assert!(calls.contains(&(0x413550, vec![0, 0, 0, 7])));
        assert!(calls.contains(&(0x413420, vec![82])));
        let mut rolls = Rolls::new(&[]);
        let mut hook = |_t: u32, _args: &[i32]| 7;
        assert_eq!(
            sub_4153d0_upgrade(0x1234, 0, 5, &mut |m| rolls.next(m), &mut hook, &mut || 0),
            7
        );
    }

    #[test]
    fn retail_align_upgrade36_sub_415e70_mode_sensor_and_tail() {
        let mut rolls = Rolls::new(&[51]);
        let mut calls: Vec<(u32, Vec<i32>)> = Vec::new();
        let mut hook = |t: u32, args: &[i32]| {
            calls.push((t, args.to_vec()));
            if t == 0x413330 && args == [0, 0] {
                0x99
            } else {
                0
            }
        };
        let r = sub_415e70_upgrade(
            0x1234,
            0x55,
            0,
            0,
            5,
            0x488,
            &mut |m| rolls.next(m),
            &mut hook,
            &mut || 0x14,
        );
        assert_eq!(r, 0x99);
        assert_eq!(
            calls,
            vec![
                (0x413420, vec![79]),
                (0x4132e0, vec![1]),
                (0x413420, vec![88]),
                (0x413f90, vec![2, 4, 0x55]),
                (0x413330, vec![0, 2]),
                (0x4132e0, vec![0]),
                (0x413ef0, vec![0]),
                (0x413550, vec![0, 0, 0, 75]),
                (0x413f90, vec![0, 4, 0]),
                (0x413330, vec![0, 0]),
            ]
        );
        let mut rolls = Rolls::new(&[51]);
        let mut first = Vec::new();
        let mut hook = |t: u32, args: &[i32]| {
            if t == 0x413420 {
                first.push(args[0]);
            }
            if t == 0x413330 && args == [0, 0] {
                5
            } else {
                0
            }
        };
        sub_415e70_upgrade(
            1,
            0,
            1,
            0,
            5,
            0x488,
            &mut |m| rolls.next(m),
            &mut hook,
            &mut || 0x1F,
        );
        assert_eq!(first[0], 78);
        let mut rolls = Rolls::new(&[51]);
        let mut first = Vec::new();
        let mut hook = |t: u32, args: &[i32]| {
            if t == 0x413420 && first.is_empty() {
                first.push(args[0]);
            }
            0
        };
        sub_415e70_upgrade(
            1,
            0,
            7,
            123,
            5,
            0x488,
            &mut |m| rolls.next(m),
            &mut hook,
            &mut || 0x1F,
        );
        assert_eq!(first, vec![123]);

        let mut rolls = Rolls::new(&[]);
        let mut hook = |_t: u32, _args: &[i32]| 99;
        assert_eq!(
            sub_415e70_upgrade(
                0x1234,
                0,
                0,
                0,
                11,
                0x488,
                &mut |m| rolls.next(m),
                &mut hook,
                &mut || 0
            ),
            14
        );

        let mut rolls = Rolls::new(&[20, 20, 51]);
        let mut calls: Vec<(u32, Vec<i32>)> = Vec::new();
        let mut hook = |t: u32, args: &[i32]| {
            calls.push((t, args.to_vec()));
            0
        };
        sub_415e70_upgrade(
            1,
            7,
            0,
            0,
            5,
            0x488,
            &mut |m| rolls.next(m),
            &mut hook,
            &mut || 0x1F,
        );
        assert!(calls.contains(&(0x413a80, vec![0, 2, 0, 134, 0x488])));
        assert!(calls
            .iter()
            .any(|c| c.0 == 0x413f90 && c.1 == vec![2, 15, 7]));
        let mut rolls = Rolls::new(&[20, 51, 51]);
        let mut calls = Vec::new();
        let mut hook = |t: u32, args: &[i32]| {
            calls.push((t, args.to_vec()));
            if t == 0x4132e0 && args == [0] {
                1
            } else {
                0
            }
        };
        sub_415e70_upgrade(
            1,
            0,
            0,
            0,
            5,
            0x488,
            &mut |m| rolls.next(m),
            &mut hook,
            &mut || 0,
        );
        assert!(calls.contains(&(0x413a80, vec![0, 2, 0, 136, 0x488])));
        assert!(calls.contains(&(0x413da0, vec![0, 1])));
        assert!(!calls.contains(&(0x413ef0, vec![0])));
    }

    #[derive(Clone)]
    struct MockDev {
        line_ok: bool,
        control_ok: bool,
        detail_ok: bool,
        raw: u32,
        control: Sub41f540Control,
    }

    struct MockHost {
        devs: Vec<MockDev>,
        next_ptr: u32,
        alloc_sizes: Vec<u32>,
        freed: Vec<u32>,
        sets: Vec<(u32, u32, u32)>,
        details_log: Vec<Sub41f540Details>,
        fail_alloc: bool,
    }

    impl MockHost {
        fn new(devs: Vec<MockDev>) -> Self {
            Self {
                devs,
                next_ptr: 0x1000,
                alloc_sizes: Vec::new(),
                freed: Vec::new(),
                sets: Vec::new(),
                details_log: Vec::new(),
                fail_alloc: false,
            }
        }
    }

    impl Sub41f540Host for MockHost {
        fn num_devs(&mut self) -> u32 {
            self.devs.len() as u32
        }

        fn alloc(&mut self, bytes: u32) -> Option<u32> {
            if self.fail_alloc {
                return None;
            }
            let ptr = self.next_ptr;
            self.next_ptr += 0x100;
            self.alloc_sizes.push(bytes);
            Some(ptr)
        }

        fn free(&mut self, ptr: u32) {
            self.freed.push(ptr);
        }

        fn get_line_info(&mut self, dev: u32) -> bool {
            self.devs[dev as usize].line_ok
        }

        fn get_line_controls(&mut self, dev: u32, out: &mut Sub41f540Control) -> bool {
            let d = &self.devs[dev as usize];
            if !d.control_ok {
                return false;
            }
            out.control_id = d.control.control_id;
            out.flags = d.control.flags;
            out.multiple_items = d.control.multiple_items;
            true
        }

        fn get_control_details(&mut self, dev: u32, detail: &mut Sub41f540Details) -> bool {
            let d = &self.devs[dev as usize];
            self.details_log.push(detail.clone());
            if !d.detail_ok {
                return false;
            }
            detail.value = d.raw;
            true
        }

        fn set_control_details(&mut self, dev: u32, detail: &mut Sub41f540Details) -> bool {
            self.sets.push((dev, detail.value, detail.bytes));
            true
        }
    }

    fn mock_dev(line_ok: bool, detail_ok: bool, flags: u32, multiple: u32, raw: u32) -> MockDev {
        MockDev {
            line_ok,
            control_ok: true,
            detail_ok,
            raw,
            control: Sub41f540Control {
                control_id: 0x5003_0001,
                flags,
                multiple_items: multiple,
            },
        }
    }

    #[test]
    fn retail_align_upgrade36_sub_41f540_mixer_volume_write() {
        let mut host = MockHost::new(vec![
            mock_dev(false, true, 0, 0, 0),
            mock_dev(true, true, 0, 7, 0),
        ]);
        assert_eq!(sub_41f540_upgrade(64, &mut host), 2);
        assert_eq!(host.alloc_sizes, vec![96, 4]);
        assert_eq!(host.frees_len(), 1);
        assert_eq!(host.freed, vec![0x1100]);
        assert_eq!(host.sets, vec![(1, 33025, 4)]);
        let details = host.details_log.last().unwrap();
        assert_eq!(details.control_id, 0x5003_0001);
        assert_eq!(details.channels, 1);
        assert_eq!(details.multiple_items, 0);
        assert_eq!(details.cb_details, 4);
        assert_eq!(details.ptr, 0x1100);

        let mut host = MockHost::new(vec![mock_dev(true, true, 2, 3, 0)]);
        assert_eq!(sub_41f540_upgrade(127, &mut host), 1);
        assert_eq!(host.alloc_sizes, vec![48, 12]);
        assert_eq!(host.sets, vec![(0, 65535, 12)]);
        assert_eq!(host.details_log[0].multiple_items, 3);
        assert_eq!(host.details_log[0].bytes, 12);

        let mut host = MockHost::new(vec![mock_dev(true, false, 0, 0, 0)]);
        assert_eq!(sub_41f540_upgrade(64, &mut host), 1);
        assert!(host.sets.is_empty());
        assert_eq!(host.freed, vec![0x1100]);

        let mut host = MockHost::new(vec![mock_dev(true, true, 0, 0, 0)]);
        host.fail_alloc = true;
        assert_eq!(sub_41f540_upgrade(64, &mut host), 0);
        assert!(host.sets.is_empty());
        assert_eq!(MockHost::new(Vec::new()).num_devs(), 0);
    }

    impl MockHost {
        fn frees_len(&self) -> usize {
            self.freed.len()
        }
    }

    #[test]
    fn retail_align_upgrade36_sub_41f730_mixer_volume_read() {
        let mut host = MockHost::new(vec![mock_dev(true, true, 0, 0, 0xFE00)]);
        assert_eq!(sub_41f730_upgrade(&mut host), Some(127));
        assert_eq!(host.sets, vec![(0, 0xFE00, 4)]);
        let mut host = MockHost::new(vec![mock_dev(true, true, 2, 5, 0x0400)]);
        assert_eq!(sub_41f730_upgrade(&mut host), Some(2));
        assert_eq!(host.alloc_sizes, vec![48, 20]);
        assert_eq!(host.details_log[0].bytes, 20);
        assert_eq!(host.details_log[0].multiple_items, 5);
        let mut host = MockHost::new(vec![mock_dev(false, true, 0, 0, 9)]);
        assert_eq!(sub_41f730_upgrade(&mut host), None);
        let mut host = MockHost::new(vec![mock_dev(true, false, 0, 0, 9)]);
        assert_eq!(sub_41f730_upgrade(&mut host), None);
        let mut host = MockHost::new(Vec::new());
        assert_eq!(sub_41f730_upgrade(&mut host), None);
    }

    #[test]
    fn retail_align_upgrade36_sub_429650_candidate_insertion() {
        let cands = vec![
            Sub429650Candidate {
                ptr: 0x100,
                flag_504: 0,
                flag_1448: 0,
                alive_4: 1,
                distance: 10,
            },
            Sub429650Candidate {
                ptr: 0x200,
                flag_504: 4,
                flag_1448: 0,
                alive_4: 1,
                distance: 10,
            },
            Sub429650Candidate {
                ptr: 0x300,
                flag_504: 0,
                flag_1448: 1,
                alive_4: 1,
                distance: 10,
            },
            Sub429650Candidate {
                ptr: 0x400,
                flag_504: 0,
                flag_1448: 0,
                alive_4: 1,
                distance: 5,
            },
            Sub429650Candidate {
                ptr: 0x500,
                flag_504: 0,
                flag_1448: 0,
                alive_4: 0,
                distance: 5,
            },
            Sub429650Candidate {
                ptr: 0x600,
                flag_504: 0,
                flag_1448: 0,
                alive_4: 1,
                distance: 100,
            },
        ];
        let mut calls = Vec::new();
        let mut hook = |ptr: u32, index: i32, _orig: i32| {
            calls.push((ptr, index));
            match ptr {
                0x100 => 10,
                0x400 => 5,
                0x600 => 100,
                _ => 0,
            }
        };
        let mut e8 = 0;
        let (ret, out) = sub_429650_upgrade(
            2,
            &cands,
            0xC0,
            0,
            &mut hook,
            &mut || {
                e8 += 1;
                false
            },
            &mut || {},
        );
        assert_eq!(ret, 2);
        assert_eq!(calls, vec![(0x100, 0), (0x400, 3), (0x600, 5)]);
        assert_eq!(e8, 0);
        assert_eq!(
            out,
            vec![
                Some(Sub429650Entry {
                    ptr: 0x400,
                    distance: 5,
                    squared: 25,
                    rank: 0
                }),
                Some(Sub429650Entry {
                    ptr: 0x100,
                    distance: 10,
                    squared: 100,
                    rank: 1
                }),
            ]
        );

        let one = vec![cands[0].clone()];
        let mut aborts = 0;
        let (_, out) = sub_429650_upgrade(
            3,
            &one,
            0xC0,
            0,
            &mut |_, _, _| 10,
            &mut || true,
            &mut || aborts += 1,
        );
        assert_eq!(aborts, 2);
        assert!(out[0].is_some());
        assert!(out[1].is_none());
        assert!(out[2].is_none());

        let flagged = vec![cands[1].clone()];
        let mut calls = 0;
        let (_, out) = sub_429650_upgrade(
            1,
            &flagged,
            0x999,
            2,
            &mut |_, _, _| {
                calls += 1;
                10
            },
            &mut || false,
            &mut || {},
        );
        assert_eq!(calls, 1);
        assert_eq!(out[0].map(|e| e.ptr), Some(0x200));
        let (_, out) = sub_429650_upgrade(
            1,
            &flagged,
            0x200,
            2,
            &mut |_, _, _| 10,
            &mut || false,
            &mut || {},
        );
        assert_eq!(out[0], None);
    }

    fn fresh_4043a0() -> Sub4043a0State {
        Sub4043a0State {
            entries: vec![0x10, 0x20, 0x30],
            base: 1000,
            self_ptr: 0x30,
            dword_7c4cf0: 0,
            wrap: 1087,
            field_369: 200,
            flag_1448: 0,
            lane_left: 100,
            lane_right: 300,
            field_d4: 0x1000,
            field_208: 0x2000,
        }
    }

    #[test]
    fn retail_align_upgrade36_sub_4043a0_list_wrap_and_band() {
        let mut calls_a = Vec::new();
        let mut calls_b = Vec::new();
        let mut r = fresh_4043a0();
        let result = sub_4043a0_upgrade(
            &r,
            9,
            &mut |a2| {
                calls_a.push(a2);
                true
            },
            &mut |seed, other| {
                calls_b.push((seed, other));
                200
            },
        );
        assert_eq!(
            result,
            Sub4043a0Result {
                word2: 1008,
                word4: 3,
                accepted: true
            }
        );
        assert_eq!(calls_a, vec![0]);
        assert_eq!(calls_b, vec![(0x1000, 0x2000), (0x1000, 0x2000)]);

        r.dword_7c4cf0 = 1;
        r.self_ptr = 0x30;
        r.flag_1448 = 0x200;
        let mut seq = VecDeque::from(vec![999, 180, 180]);
        let mut calls_a2 = Vec::new();
        let mut calls_hook = Vec::new();
        let result = sub_4043a0_upgrade(
            &r,
            9,
            &mut |a2| {
                calls_a2.push(a2);
                true
            },
            &mut |seed, other| {
                calls_hook.push((seed, other));
                seq.pop_front().unwrap()
            },
        );
        assert_eq!(result.word2, (1000i32 - 8).rem_euclid(1087) as u16);
        assert_eq!(result.word4, 3);
        assert!(result.accepted);
        assert_eq!(calls_a2, vec![0]);
        assert_eq!(
            calls_hook,
            vec![(0x1000, -512), (999, 0x2000), (999, 0x2000)]
        );
        assert!(seq.is_empty());

        r.self_ptr = 0x10;
        r.flag_1448 = 0;
        r.dword_7c4cf0 = 0;
        r.field_369 = 400;
        let mut hook = |_a2: i32| true;
        let mut h = |_seed: i32, _other: i32| 200;
        let result = sub_4043a0_upgrade(&r, 9, &mut hook, &mut h);
        assert!(!result.accepted);
        assert_eq!(result.word2, 1000);

        r.entries.clear();
        r.base = 55;
        let mut seen = Vec::new();
        let result = sub_4043a0_upgrade(
            &r,
            9,
            &mut |a2| {
                seen.push(a2);
                false
            },
            &mut |_seed: i32, _other: i32| {
                panic!("must not be called");
            },
        );
        assert_eq!(seen, vec![9]);
        assert_eq!(result.word2, 55);
        assert_eq!(result.word4, 3);
        assert!(!result.accepted);
    }
}
